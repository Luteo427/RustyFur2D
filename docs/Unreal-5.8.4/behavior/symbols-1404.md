# Записи 1403001–1404000

[По модулям](README.md) · [Предыдущий том](symbols-1403.md) · [Следующий том](symbols-1405.md)

<a id="sym-1403001"></a>

## Chaos::FPBDCollisionConstraint::GetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 477 · function

```
FReal Chaos::FPBDCollisionConstraint::GetStiffness() const
```

AST · строки 477–477

```
477 Возвращает Stiffness
```

<a id="sym-1403002"></a>

## Chaos::FPBDCollisionConstraint::SetRestitution

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 479 · function

```
void Chaos::FPBDCollisionConstraint::SetRestitution(const FReal InRestitution)
```

AST · строки 479–479

```
479 Записывает в Material.Restitution значение FRealSingle(InRestitution)
```

<a id="sym-1403003"></a>

## Chaos::FPBDCollisionConstraint::GetRestitution

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 480 · function

```
FReal Chaos::FPBDCollisionConstraint::GetRestitution() const
```

AST · строки 480–480

```
480 Возвращает Material.Restitution
```

<a id="sym-1403004"></a>

## Chaos::FPBDCollisionConstraint::SetRestitutionThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 482 · function

```
void Chaos::FPBDCollisionConstraint::SetRestitutionThreshold(const FReal InRestitutionThreshold)
```

AST · строки 482–482

```
482 Записывает в Material.RestitutionThreshold значение FRealSingle(InRestitutionThreshold)
```

<a id="sym-1403005"></a>

## Chaos::FPBDCollisionConstraint::GetRestitutionThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 483 · function

```
FReal Chaos::FPBDCollisionConstraint::GetRestitutionThreshold() const
```

AST · строки 483–483

```
483 Возвращает Material.RestitutionThreshold
```

<a id="sym-1403006"></a>

## Chaos::FPBDCollisionConstraint::SetStaticFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 485 · function

```
void Chaos::FPBDCollisionConstraint::SetStaticFriction(const FReal InStaticFriction)
```

AST · строки 485–485

```
485 Записывает в Material.StaticFriction значение FRealSingle(InStaticFriction)
```

<a id="sym-1403007"></a>

## Chaos::FPBDCollisionConstraint::GetStaticFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 486 · function

```
FReal Chaos::FPBDCollisionConstraint::GetStaticFriction() const
```

Возвращает результат FMath::Max с аргументами Material.StaticFriction, Material.DynamicFriction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–486

```
486 Возвращает FMath::Max(Material.StaticFriction, Material.DynamicFriction)
```

<a id="sym-1403008"></a>

## Chaos::FPBDCollisionConstraint::SetDynamicFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 488 · function

```
void Chaos::FPBDCollisionConstraint::SetDynamicFriction(const FReal InDynamicFriction)
```

AST · строки 488–488

```
488 Записывает в Material.DynamicFriction значение FRealSingle(InDynamicFriction)
```

<a id="sym-1403009"></a>

## Chaos::FPBDCollisionConstraint::GetDynamicFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 489 · function

```
FReal Chaos::FPBDCollisionConstraint::GetDynamicFriction() const
```

AST · строки 489–489

```
489 Возвращает Material.DynamicFriction
```

<a id="sym-1403010"></a>

## Chaos::FPBDCollisionConstraint::SetMinFrictionPushOut

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 491 · function

```
void Chaos::FPBDCollisionConstraint::SetMinFrictionPushOut(const FReal InMinFrictionPushOut)
```

AST · строки 491–491

```
491 Записывает в Material.BaseFrictionImpulse значение FRealSingle(InMinFrictionPushOut)
```

<a id="sym-1403011"></a>

## Chaos::FPBDCollisionConstraint::GetMinFrictionPushOut

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 492 · function

```
FReal Chaos::FPBDCollisionConstraint::GetMinFrictionPushOut() const
```

AST · строки 492–492

```
492 Возвращает Material.BaseFrictionImpulse
```

<a id="sym-1403012"></a>

## Chaos::FPBDCollisionConstraint::IsSoftContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 494 · function

```
bool Chaos::FPBDCollisionConstraint::IsSoftContact() const
```

AST · строки 494–494

```
494 Возвращает (Material.SoftSeparation != 0)
```

<a id="sym-1403013"></a>

## Chaos::FPBDCollisionConstraint::SetSoftSeparation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 496 · function

```
void Chaos::FPBDCollisionConstraint::SetSoftSeparation(const FReal InSoftSeparation)
```

AST · строки 496–496

```
496 Записывает в Material.SoftSeparation значение FRealSingle(InSoftSeparation)
```

<a id="sym-1403014"></a>

## Chaos::FPBDCollisionConstraint::GetSoftSeparation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 497 · function

```
FRealSingle Chaos::FPBDCollisionConstraint::GetSoftSeparation() const
```

AST · строки 497–497

```
497 Возвращает Material.SoftSeparation
```

<a id="sym-1403015"></a>

## Chaos::FPBDCollisionConstraint::GetShapesType

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 499 · function

```
EContactShapesType Chaos::FPBDCollisionConstraint::GetShapesType() const
```

AST · строки 499–499

```
499 Возвращает ShapesType
```

<a id="sym-1403016"></a>

## Chaos::FPBDCollisionConstraint::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 501 · prototype

```
FString Chaos::FPBDCollisionConstraint::ToString() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395265)

<a id="sym-1403017"></a>

## Chaos::FPBDCollisionConstraint::GetCullDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 503 · function

```
FReal Chaos::FPBDCollisionConstraint::GetCullDistance() const
```

AST · строки 503–503

```
503 Возвращает CullDistance
```

<a id="sym-1403018"></a>

## Chaos::FPBDCollisionConstraint::GetCullDistancef

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 504 · function

```
FRealSingle Chaos::FPBDCollisionConstraint::GetCullDistancef() const
```

AST · строки 504–504

```
504 Возвращает CullDistance
```

<a id="sym-1403019"></a>

## Chaos::FPBDCollisionConstraint::SetCullDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 505 · function

```
void Chaos::FPBDCollisionConstraint::SetCullDistance(FReal InCullDistance)
```

AST · строки 505–505

```
505 Записывает в CullDistance значение FRealSingle(InCullDistance)
```

<a id="sym-1403020"></a>

## Chaos::FPBDCollisionConstraint::GetRelativeMovement

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 507 · function

```
FVec3f Chaos::FPBDCollisionConstraint::GetRelativeMovement() const
```

AST · строки 507–507

```
507 Возвращает RelativeMovement
```

<a id="sym-1403021"></a>

## Chaos::FPBDCollisionConstraint::SetRelativeMovement

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 508 · function

```
void Chaos::FPBDCollisionConstraint::SetRelativeMovement(const FVec3f & InDelta)
```

Выполняет присваивание RelativeMovement из InDelta. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 508–508

```
508 Записывает в RelativeMovement значение InDelta
```

<a id="sym-1403022"></a>

## Chaos::FPBDCollisionConstraint::GetUseManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 511 · function

```
bool Chaos::FPBDCollisionConstraint::GetUseManifold() const
```

AST · строки 511–511

```
511 Возвращает Flags.bUseManifold
```

<a id="sym-1403023"></a>

## Chaos::FPBDCollisionConstraint::GetUseIncrementalManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 514 · function

```
bool Chaos::FPBDCollisionConstraint::GetUseIncrementalManifold() const
```

AST · строки 514–514

```
514 Возвращает Flags.bUseIncrementalManifold
```

<a id="sym-1403024"></a>

## Chaos::FPBDCollisionConstraint::GetUseIncrementalCollisionDetection

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 518 · function

```
bool Chaos::FPBDCollisionConstraint::GetUseIncrementalCollisionDetection() const
```

AST · строки 518–518

```
518 Возвращает !Flags.bUseManifold || Flags.bUseIncrementalManifold
```

<a id="sym-1403025"></a>

## Chaos::FPBDCollisionConstraint::GetInitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 521 · function

```
FRealSingle Chaos::FPBDCollisionConstraint::GetInitialOverlapDepenetrationVelocity() const
```

AST · строки 521–521

```
521 Возвращает InitialOverlapDepenetrationVelocity
```

<a id="sym-1403026"></a>

## Chaos::FPBDCollisionConstraint::ResetModifications

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 526 · function

```
void Chaos::FPBDCollisionConstraint::ResetModifications()
```

AST · строки 526–539

```
528 Если (Flags.bModifierApplied)
531   Вызывает ClearMaterialProperties()
532   Вызывает UpdateMaterialProperties()
535   Записывает в Flags.bIsProbe значение BoundsTestFlags.bIsProbe
537   Записывает в Flags.bModifierApplied значение false
```

<a id="sym-1403027"></a>

## Chaos::FPBDCollisionConstraint::ResetManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 544 · prototype

```
void Chaos::FPBDCollisionConstraint::ResetManifold()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395292)

Комментарий исходника

```
@brief Clear the current and previous manifolds
```

<a id="sym-1403028"></a>

## Chaos::FPBDCollisionConstraint::GetManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 547 · function

```
TArrayView<FManifoldPoint> Chaos::FPBDCollisionConstraint::GetManifoldPoints()
```

Возвращает результат MakeArrayView с аргументами ManifoldPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–547

```
547 Возвращает MakeArrayView(ManifoldPoints)
```

<a id="sym-1403029"></a>

## Chaos::FPBDCollisionConstraint::GetManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 548 · function

```
TArrayView<const FManifoldPoint> Chaos::FPBDCollisionConstraint::GetManifoldPoints() const
```

Возвращает результат MakeArrayView с аргументами ManifoldPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает MakeArrayView(ManifoldPoints)
```

<a id="sym-1403030"></a>

## Chaos::FPBDCollisionConstraint::NumManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 550 · function

```
int32 Chaos::FPBDCollisionConstraint::NumManifoldPoints() const
```

Возвращает результат ManifoldPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–550

```
550 Возвращает ManifoldPoints.Num()
```

<a id="sym-1403031"></a>

## Chaos::FPBDCollisionConstraint::GetManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 551 · function

```
FManifoldPoint & Chaos::FPBDCollisionConstraint::GetManifoldPoint(const int32 PointIndex)
```

Возвращает результат индексирования ManifoldPoints значением PointIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ManifoldPoints.

Границы Ctags · строки 551–551

```
551 Возвращает ManifoldPoints[PointIndex]
```

<a id="sym-1403032"></a>

## Chaos::FPBDCollisionConstraint::GetManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 552 · function

```
const FManifoldPoint & Chaos::FPBDCollisionConstraint::GetManifoldPoint(const int32 PointIndex) const
```

Возвращает результат индексирования ManifoldPoints значением PointIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ManifoldPoints.

Границы Ctags · строки 552–552

```
552 Возвращает ManifoldPoints[PointIndex]
```

<a id="sym-1403033"></a>

## Chaos::FPBDCollisionConstraint::GetClosestManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 553 · function

```
const FManifoldPoint * Chaos::FPBDCollisionConstraint::GetClosestManifoldPoint() const
```

AST · строки 553–553

```
553 Возвращает (ClosestManifoldPointIndex != INDEX_NONE) ? &ManifoldPoints[ClosestManifoldPointIndex] : nullptr
```

<a id="sym-1403034"></a>

## Chaos::FPBDCollisionConstraint::IsManifoldPointActive

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 554 · function

```
bool Chaos::FPBDCollisionConstraint::IsManifoldPointActive(const int32 PointIndex) const
```

AST · строки 554–554

```
554 Возвращает IsEnabled() && (PointIndex < NumManifoldPoints()) && !ManifoldPoints[PointIndex].Flags.bDisabled
```

<a id="sym-1403035"></a>

## Chaos::FPBDCollisionConstraint::GetManifoldPointResult

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 556 · function

```
const FManifoldPointResult & Chaos::FPBDCollisionConstraint::GetManifoldPointResult(const int32 PointIndex) const
```

Границы Ctags · строки 556–569

```
562 Вызывает check(PointIndex < NumManifoldPoints())
563 Если (PointIndex >= ManifoldPointResults.Num())
565   Объявляет — static FManifoldPointResult ZeroResult;
566   Возвращает ZeroResult
568 Возвращает ManifoldPointResults[PointIndex]
```

<a id="sym-1403036"></a>

## Chaos::FPBDCollisionConstraint::NumEnabledManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 571 · function

```
int32 Chaos::FPBDCollisionConstraint::NumEnabledManifoldPoints() const
```

AST · строки 571–585

```
573 Объявляет — int32 NumEnabled = 0;
574 Если (IsEnabled())
576   Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < NumManifoldPoints(); ++ManifoldPointIndex)
578     Если (!ManifoldPoints[ManifoldPointIndex].Flags.bDisabled)
580       Операция — ++NumEnabled
584 Возвращает NumEnabled
```

<a id="sym-1403037"></a>

## Chaos::FPBDCollisionConstraint::DisableManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 587 · function

```
void Chaos::FPBDCollisionConstraint::DisableManifoldPoint(const int32 DisabledManifoldPointIndex)
```

AST · строки 587–594

```
589 Записывает в ManifoldPoints[DisabledManifoldPointIndex].Flags.bDisabled значение true
590 Если (NumEnabledManifoldPoints() == 0)
592   Вызывает SetDisabled(true)
```

<a id="sym-1403038"></a>

## Chaos::FPBDCollisionConstraint::SetManifoldPointPositionSolveEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 596 · function

```
void Chaos::FPBDCollisionConstraint::SetManifoldPointPositionSolveEnabled(const int32 ManifoldPointIndex,bool bInEnabled)
```

AST · строки 596–599

```
598 Записывает в ManifoldPoints[ManifoldPointIndex].Flags.bDisablePositionSolve значение !bInEnabled
```

<a id="sym-1403039"></a>

## Chaos::FPBDCollisionConstraint::SetManifoldPointVelocitySolveEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 601 · function

```
void Chaos::FPBDCollisionConstraint::SetManifoldPointVelocitySolveEnabled(const int32 ManifoldPointIndex,bool bInEnabled)
```

AST · строки 601–604

```
603 Записывает в ManifoldPoints[ManifoldPointIndex].Flags.bDisableVelocitySolve значение !bInEnabled
```

<a id="sym-1403040"></a>

## Chaos::FPBDCollisionConstraint::SetManifoldPointFrictionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 606 · function

```
void Chaos::FPBDCollisionConstraint::SetManifoldPointFrictionEnabled(const int32 ManifoldPointIndex,bool bInEnabled)
```

AST · строки 606–609

```
608 Записывает в ManifoldPoints[ManifoldPointIndex].Flags.bDisableFriction значение !bInEnabled
```

<a id="sym-1403041"></a>

## Chaos::FPBDCollisionConstraint::AddIncrementalManifoldContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 611 · prototype

```
void Chaos::FPBDCollisionConstraint::AddIncrementalManifoldContact(const FContactPoint & ContactPoint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395291)

<a id="sym-1403042"></a>

## Chaos::FPBDCollisionConstraint::AddOneshotManifoldContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 614 · function

```
void Chaos::FPBDCollisionConstraint::AddOneshotManifoldContact(const FContactPointf & ContactPoint)
```

AST · строки 614–624

```
616 Если (ContactPoint.IsSet())
618   Объявляет — int32 ManifoldPointIndex = AddManifoldPoint(ContactPoint);
619   Если (ManifoldPoints[ManifoldPointIndex].ContactPoint.Phi < GetPhi())
621     Записывает в ClosestManifoldPointIndex значение ManifoldPointIndex
```

<a id="sym-1403043"></a>

## Chaos::FPBDCollisionConstraint::SetOneShotManifoldContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 632 · function

```
void Chaos::FPBDCollisionConstraint::SetOneShotManifoldContacts(const TArrayView<const FContactPoint> & ContactPoints)
```

AST · строки 632–676

```
634 Вызывает ResetActiveManifoldContacts()
636 Объявляет — FReal MinPhi = TNumericLimits<FReal>::Max();
638 Объявляет — int32 NumContacts = ContactPoints.Num();
642 Объявляет — const int32 MaxManifoldPoints = Chaos_Collision_MaxManifoldPoints;
643 Если ((MaxManifoldPoints >= 0) && (NumContacts > MaxManifoldPoints))
645   Записывает в NumContacts значение MaxManifoldPoints
646   Вызывает LogOneShotManifoldError(MaxManifoldPoints, ContactPoints)
649 Вызывает ManifoldPoints.Reserve(NumContacts)
651 Цикл — for (int32 ContactIndex = 0; ContactIndex < NumContacts; ++ContactIndex)
653   Объявляет — const FContactPoint& ContactPoint = ContactPoints[ContactIndex];
654   Если (ContactPoint.Phi < CullDistance)
656     Объявляет — int32 ManifoldPointIndex = AddManifoldPoint(ContactPoint);
657     Если (ContactPoint.Phi < MinPhi)
659       Записывает в ClosestManifoldPointIndex значение ManifoldPointIndex
660       Записывает в MinPhi значение ContactPoint.Phi
667 Если (NumManifoldPoints() > 0)
669   Если (ManifoldPoints[0].ContactPoint.FaceIndex != Material.FaceIndex)
671     Записывает в Material.FaceIndex значение ManifoldPoints[0].ContactPoint.FaceIndex
672     Записывает в Flags.bMaterialSet значение false
```

<a id="sym-1403044"></a>

## Chaos::FPBDCollisionConstraint::CorrectManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 680 · prototype

```
void Chaos::FPBDCollisionConstraint::CorrectManifoldPoints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395289)

Комментарий исходника

```
Fix the contact points when we move the particle after collision detection so that
the contact points on each body are aligned along the normal (required for static friction tracking)
```

<a id="sym-1403045"></a>

## Chaos::FPBDCollisionConstraint::UpdateManifoldContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 682 · prototype

```
void Chaos::FPBDCollisionConstraint::UpdateManifoldContacts()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395290)

<a id="sym-1403046"></a>

## Chaos::FPBDCollisionConstraint::GetShapeRelativeTransform0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 685 · function

```
const FRigidTransform3 & Chaos::FPBDCollisionConstraint::GetShapeRelativeTransform0() const
```

Возвращает результат индексирования ImplicitTransform значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ImplicitTransform.

Границы Ctags · строки 685–685

```
685 Возвращает ImplicitTransform[0]
```

<a id="sym-1403047"></a>

## Chaos::FPBDCollisionConstraint::GetShapeRelativeTransform1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 686 · function

```
const FRigidTransform3 & Chaos::FPBDCollisionConstraint::GetShapeRelativeTransform1() const
```

Возвращает результат индексирования ImplicitTransform значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа ImplicitTransform.

Границы Ctags · строки 686–686

```
686 Возвращает ImplicitTransform[1]
```

<a id="sym-1403048"></a>

## Chaos::FPBDCollisionConstraint::GetShapeRelativeTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 687 · function

```
const FRigidTransform3 & Chaos::FPBDCollisionConstraint::GetShapeRelativeTransform(const int32 ParticleIndex) const
```

Границы Ctags · строки 687–687

```
687 Вызывает check((ParticleIndex >= 0) && (ParticleIndex < 2))
687 Возвращает ImplicitTransform[ParticleIndex]
```

<a id="sym-1403049"></a>

## Chaos::FPBDCollisionConstraint::GetShapeWorldTransform0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 689 · function

```
const FRigidTransform3 & Chaos::FPBDCollisionConstraint::GetShapeWorldTransform0() const
```

Возвращает результат индексирования ShapeWorldTransforms значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ShapeWorldTransforms.

Границы Ctags · строки 689–689

```
689 Возвращает ShapeWorldTransforms[0]
```

<a id="sym-1403050"></a>

## Chaos::FPBDCollisionConstraint::GetShapeWorldTransform1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 690 · function

```
const FRigidTransform3 & Chaos::FPBDCollisionConstraint::GetShapeWorldTransform1() const
```

Возвращает результат индексирования ShapeWorldTransforms значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа ShapeWorldTransforms.

Границы Ctags · строки 690–690

```
690 Возвращает ShapeWorldTransforms[1]
```

<a id="sym-1403051"></a>

## Chaos::FPBDCollisionConstraint::GetShapeWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 691 · function

```
const FRigidTransform3 & Chaos::FPBDCollisionConstraint::GetShapeWorldTransform(const int32 ParticleIndex) const
```

Границы Ctags · строки 691–691

```
691 Вызывает check((ParticleIndex >= 0) && (ParticleIndex < 2))
691 Возвращает ShapeWorldTransforms[ParticleIndex]
```

<a id="sym-1403052"></a>

## Chaos::FPBDCollisionConstraint::SetShapeWorldTransforms

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 693 · function

```
void Chaos::FPBDCollisionConstraint::SetShapeWorldTransforms(const FRigidTransform3 & InShapeWorldTransform0,const FRigidTransform3 & InShapeWorldTransform1)
```

AST · строки 693–697

```
695 Записывает в ShapeWorldTransforms[0] значение InShapeWorldTransform0
696 Записывает в ShapeWorldTransforms[1] значение InShapeWorldTransform1
```

<a id="sym-1403053"></a>

## Chaos::FPBDCollisionConstraint::SetLastShapeWorldTransforms

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 701 · function

```
void Chaos::FPBDCollisionConstraint::SetLastShapeWorldTransforms(const FRigidTransform3 & InShapeWorldTransform0,const FRigidTransform3 & InShapeWorldTransform1)
```

AST · строки 701–708

```
703 Записывает в LastShapeWorldPositionDelta значение InShapeWorldTransform0.GetTranslation() - InShapeWorldTransform1.GetTranslation()
704 Записывает в LastShapeWorldRotationDelta значение InShapeWorldTransform0.GetRotation().Inverse() * InShapeWorldTransform1.GetRotation()
707 Записывает в Flags.bCanRestoreManifold значение BoundsTestFlags.bEnableManifoldUpdate
```

<a id="sym-1403054"></a>

## Chaos::FPBDCollisionConstraint::GetCanRestoreManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 710 · function

```
bool Chaos::FPBDCollisionConstraint::GetCanRestoreManifold() const
```

AST · строки 710–710

```
710 Возвращает Flags.bCanRestoreManifold
```

<a id="sym-1403055"></a>

## Chaos::FPBDCollisionConstraint::TryRestoreManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 711 · prototype

```
bool Chaos::FPBDCollisionConstraint::TryRestoreManifold()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395294)

<a id="sym-1403056"></a>

## Chaos::FPBDCollisionConstraint::ResetActiveManifoldContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 712 · prototype

```
void Chaos::FPBDCollisionConstraint::ResetActiveManifoldContacts()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395293)

<a id="sym-1403057"></a>

## Chaos::FPBDCollisionConstraint::TryAddManifoldContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 713 · prototype

```
bool Chaos::FPBDCollisionConstraint::TryAddManifoldContact(const FContactPoint & ContactPoint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395295)

<a id="sym-1403058"></a>

## Chaos::FPBDCollisionConstraint::TryInsertManifoldContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 714 · prototype

```
bool Chaos::FPBDCollisionConstraint::TryInsertManifoldContact(const FContactPoint & ContactPoint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395296)

<a id="sym-1403059"></a>

## Chaos::FPBDCollisionConstraint::GetGJKWarmStartData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 717 · function

```
FGJKSimplexData & Chaos::FPBDCollisionConstraint::GetGJKWarmStartData()
```

Границы Ctags · строки 717–717

```
717 Возвращает GJKWarmStartData
```

<a id="sym-1403060"></a>

## Chaos::FPBDCollisionConstraint::GetSolverBody0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 719 · function

```
const FSolverBody * Chaos::FPBDCollisionConstraint::GetSolverBody0() const
```

Возвращает результат индексирования SolverBodies значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа SolverBodies.

AST · строки 719–719

```
719 Возвращает SolverBodies[0]
```

<a id="sym-1403061"></a>

## Chaos::FPBDCollisionConstraint::GetSolverBody1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 720 · function

```
const FSolverBody * Chaos::FPBDCollisionConstraint::GetSolverBody1() const
```

Возвращает результат индексирования SolverBodies значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа SolverBodies.

AST · строки 720–720

```
720 Возвращает SolverBodies[1]
```

<a id="sym-1403062"></a>

## Chaos::FPBDCollisionConstraint::SetSolverBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 722 · function

```
void Chaos::FPBDCollisionConstraint::SetSolverBodies(const FSolverBody * InSolverBody0,const FSolverBody * InSolverBody1)
```

AST · строки 722–726

```
724 Записывает в SolverBodies[0] значение InSolverBody0
725 Записывает в SolverBodies[1] значение InSolverBody1
```

<a id="sym-1403063"></a>

## Chaos::FPBDCollisionConstraint::WasManifoldRestored

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 731 · function

```
bool Chaos::FPBDCollisionConstraint::WasManifoldRestored() const
```

AST · строки 731–731

```
731 Возвращает Flags.bWasManifoldRestored
```

<a id="sym-1403064"></a>

## Chaos::FPBDCollisionConstraint::GetConstraintDirection

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 737 · prototype

```
ECollisionConstraintDirection Chaos::FPBDCollisionConstraint::GetConstraintDirection(const FReal Dt) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395301)

Комментарий исходника

```
Determine the constraint direction based on Normal and Phi.
This function assumes that the constraint is update-to-date.
```

<a id="sym-1403065"></a>

## Chaos::FPBDCollisionConstraint::ResetSavedManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 742 · function

```
void Chaos::FPBDCollisionConstraint::ResetSavedManifoldPoints()
```

Передаёт управление SavedManifoldPoints.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 742–745

```
744 Вызывает SavedManifoldPoints.Reset()
```

<a id="sym-1403066"></a>

## Chaos::FPBDCollisionConstraint::NumSavedManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 747 · function

```
int32 Chaos::FPBDCollisionConstraint::NumSavedManifoldPoints() const
```

Возвращает результат SavedManifoldPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает SavedManifoldPoints.Num()
```

<a id="sym-1403067"></a>

## Chaos::FPBDCollisionConstraint::GetSavedManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 752 · function

```
const FSavedManifoldPoint & Chaos::FPBDCollisionConstraint::GetSavedManifoldPoint(const int32 PointIndex) const
```

Возвращает результат индексирования SavedManifoldPoints значением PointIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SavedManifoldPoints.

Границы Ctags · строки 752–755

```
754 Возвращает SavedManifoldPoints[PointIndex]
```

<a id="sym-1403068"></a>

## Chaos::FPBDCollisionConstraint::GetCCDTimeOfImpact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 760 · function

```
FReal Chaos::FPBDCollisionConstraint::GetCCDTimeOfImpact() const
```

AST · строки 760–760

```
760 Возвращает CCDTimeOfImpact
```

<a id="sym-1403069"></a>

## Chaos::FPBDCollisionConstraint::SetCCDTimeOfImpact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 765 · function

```
void Chaos::FPBDCollisionConstraint::SetCCDTimeOfImpact(const FReal TOI)
```

AST · строки 765–765

```
765 Вызывает check(TOI <= FReal(MaxTOI))
765 Записывает в CCDTimeOfImpact значение FRealSingle(TOI)
```

<a id="sym-1403070"></a>

## Chaos::FPBDCollisionConstraint::ResetCCDTimeOfImpact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 770 · function

```
void Chaos::FPBDCollisionConstraint::ResetCCDTimeOfImpact()
```

Выполняет присваивание CCDTimeOfImpact из MaxTOI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 770–770

```
770 Записывает в CCDTimeOfImpact значение MaxTOI
```

<a id="sym-1403071"></a>

## Chaos::FPBDCollisionConstraint::SetCCDResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 775 · function

```
void Chaos::FPBDCollisionConstraint::SetCCDResults(const FVec3 & InNetImpulse)
```

AST · строки 775–778

```
777 Обновляет AccumulatedImpulse операцией += с FVec3f(InNetImpulse)
```

<a id="sym-1403072"></a>

## Chaos::FPBDCollisionConstraint::ResetSolverResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 780 · function

```
void Chaos::FPBDCollisionConstraint::ResetSolverResults()
```

AST · строки 780–787

```
784 Вызывает SavedManifoldPoints.Reset(ManifoldPoints.Num())
785 Вызывает ManifoldPointResults.SetNum(ManifoldPoints.Num())
786 Записывает в MinInitialPhi значение 0
```

<a id="sym-1403073"></a>

## Chaos::FPBDCollisionConstraint::SetSolverResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 792 · function

```
void Chaos::FPBDCollisionConstraint::SetSolverResults(const int32 ManifoldPointIndex,const FVec3f & NetPushOut,const FVec3f & NetImpulse,const FRealSingle StaticFrictionRatio,const FRealSingle Dt)
```

AST · строки 792–849

```
799 Объявляет — const FManifoldPoint& ManifoldPoint = ManifoldPoints[ManifoldPointIndex];
800 Объявляет — FManifoldPointResult& ManifoldPointResult = ManifoldPointResults[ManifoldPointIndex];
803 Объявляет — bool bInsideStaticFrictionCone = false;
804 Если (StaticFrictionRatio >= FRealSingle(1.0f - UE_KINDA_SMALL_NUMBER))
807   Вызывает SavedManifoldPoints.Emplace( ManifoldPoint.ShapeAnchorPoints[0], ManifoldPoint.ShapeAnchorPoints[1], ManifoldPoint.InitialPhi )
812   Записывает в bInsideStaticFrictionCone значение true
814 Иначе
814   Если (StaticFrictionRatio < FRealSingle(UE_KINDA_SMALL_NUMBER))
820     Объявляет — const int32 SmallNumManifoldPoints = 8;
821     Если (ManifoldPoints.Num() < SmallNumManifoldPoints)
823       Вызывает SavedManifoldPoints.Emplace( ManifoldPoint.ContactPoint.ShapeContactPoints[0], ManifoldPoint.ContactPoint.ShapeContactPoints[1], ManifoldPoint.InitialPhi )
830   Иначе
834     Вызывает SavedManifoldPoints.Emplace( FVec3f::Lerp(ManifoldPoint.ContactPoint.ShapeContactPoints[0], ManifoldPoint.ShapeAnchorPoints[0], StaticFrictionRatio), FVec3f::Lerp(ManifoldPoint.ContactPoint.ShapeContactPoints[1], ManifoldPoint.ShapeAnchorPoints[1], StaticFrictionRatio), ManifoldPoint.InitialPhi )
841 Обновляет AccumulatedImpulse операцией += с NetImpulse + (NetPushOut / Dt)
843 Записывает в ManifoldPointResult.NetPushOut значение NetPushOut
844 Записывает в ManifoldPointResult.NetImpulse значение NetImpulse
845 Записывает в ManifoldPointResult.bIsValid значение true
846 Записывает в ManifoldPointResult.bInsideStaticFrictionCone значение bInsideStaticFrictionCone
848 Записывает в MinInitialPhi значение FMath::Min(MinInitialPhi, ManifoldPoint.InitialPhi)
```

<a id="sym-1403074"></a>

## Chaos::FPBDCollisionConstraint::GetParticlePairKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 854 · function

```
Private::FCollisionParticlePairKey Chaos::FPBDCollisionConstraint::GetParticlePairKey() const
```

AST · строки 854–857

```
856 Возвращает Private::FCollisionParticlePairKey(GetParticle0(), GetParticle1())
```

<a id="sym-1403075"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionSortKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 862 · function

```
Private::FCollisionSortKey Chaos::FPBDCollisionConstraint::GetCollisionSortKey() const
```

AST · строки 862–865

```
864 Возвращает CollisionSortKey
```

<a id="sym-1403076"></a>

## Chaos::FPBDCollisionConstraint::SetCollisionSortKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 867 · function

```
void Chaos::FPBDCollisionConstraint::SetCollisionSortKey(const Private::FCollisionSortKey & InCollisionSortKey)
```

Выполняет присваивание CollisionSortKey из InCollisionSortKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 867–870

```
869 Записывает в CollisionSortKey значение InCollisionSortKey
```

<a id="sym-1403077"></a>

## Chaos::FPBDCollisionConstraint::GetBoundsTestFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 872 · function

```
Private::FImplicitBoundsTestFlags Chaos::FPBDCollisionConstraint::GetBoundsTestFlags() const
```

AST · строки 872–875

```
874 Возвращает BoundsTestFlags
```

<a id="sym-1403078"></a>

## Chaos::FPBDCollisionConstraint::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 878 · function

```
const FPBDCollisionConstraintHandle * Chaos::FPBDCollisionConstraint::GetConstraintHandle() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 878–878

```
878 Возвращает this
```

<a id="sym-1403079"></a>

## Chaos::FPBDCollisionConstraint::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 879 · function

```
FPBDCollisionConstraintHandle * Chaos::FPBDCollisionConstraint::GetConstraintHandle()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 879–879

```
879 Возвращает this
```

<a id="sym-1403080"></a>

## Chaos::FPBDCollisionConstraint::UpdateAndTryRestoreManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 883 · function

```
bool Chaos::FPBDCollisionConstraint::UpdateAndTryRestoreManifold()
```

Возвращает результат TryRestoreManifold без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–883

```
883 Возвращает TryRestoreManifold()
```

<a id="sym-1403081"></a>

## Chaos::FPBDCollisionConstraint::FPBDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 887 · prototype

```
Chaos::FPBDCollisionConstraint::FPBDCollisionConstraint(FGeometryParticleHandle * Particle0,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,const FBVHParticles * Simplicial0,FGeometryParticleHandle * Particle1,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,const FBVHParticles * Simplicial1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395272)

<a id="sym-1403082"></a>

## Chaos::FPBDCollisionConstraint::Setup

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 898 · prototype

```
void Chaos::FPBDCollisionConstraint::Setup(const ECollisionCCDType InCCDType,const EContactShapesType InShapesType,const FRigidTransform3 & InImplicitTransform0,const FRigidTransform3 & InImplicitTransform1,const FReal InCullDistance,const bool bInUseManifold)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395274)

Комментарий исходника

```
Set all the data not initialized in the constructor
```

<a id="sym-1403083"></a>

## Chaos::FPBDCollisionConstraint::GetContainerCookie

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 907 · function

```
const FPBDCollisionConstraintContainerCookie & Chaos::FPBDCollisionConstraint::GetContainerCookie() const
```

Границы Ctags · строки 907–907

```
907 Возвращает ContainerCookie
```

<a id="sym-1403084"></a>

## Chaos::FPBDCollisionConstraint::GetContainerCookie

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 908 · function

```
FPBDCollisionConstraintContainerCookie & Chaos::FPBDCollisionConstraint::GetContainerCookie()
```

Границы Ctags · строки 908–908

```
908 Возвращает ContainerCookie
```

<a id="sym-1403085"></a>

## Chaos::FPBDCollisionConstraint::AreMatchingContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 910 · prototype

```
bool Chaos::FPBDCollisionConstraint::AreMatchingContactPoints(const FContactPoint & A,const FContactPoint & B,FReal & OutScore) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395286)

<a id="sym-1403086"></a>

## Chaos::FPBDCollisionConstraint::FindManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 911 · prototype

```
int32 Chaos::FPBDCollisionConstraint::FindManifoldPoint(const FContactPoint & ContactPoint) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395287)

<a id="sym-1403087"></a>

## Chaos::FPBDCollisionConstraint::FindSimpleSavedManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 913 · prototype

```
int32 Chaos::FPBDCollisionConstraint::FindSimpleSavedManifoldPoint(const int32 ManifoldPointIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395298)

<a id="sym-1403088"></a>

## Chaos::FPBDCollisionConstraint::FindSavedManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 914 · prototype

```
int32 Chaos::FPBDCollisionConstraint::FindSavedManifoldPoint(const int32 ManifoldPointIndex,int32 * InOutAllowedSavedPointIndices,int32 & InOutNumAllowedSavedPoints) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395299)

<a id="sym-1403089"></a>

## Chaos::FPBDCollisionConstraint::AssignSavedManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 915 · prototype

```
void Chaos::FPBDCollisionConstraint::AssignSavedManifoldPoints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395300)

<a id="sym-1403090"></a>

## Chaos::FPBDCollisionConstraint::InitManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 917 · function

```
void Chaos::FPBDCollisionConstraint::InitManifoldPoint(const int32 ManifoldPointIndex,const FContactPointf & ContactPoint)
```

AST · строки 917–928

```
919 Объявляет — FManifoldPoint& ManifoldPoint = ManifoldPoints[ManifoldPointIndex];
920 Записывает в ManifoldPoint.ContactPoint значение ContactPoint
921 Записывает в ManifoldPoint.ShapeAnchorPoints[0] значение ContactPoint.ShapeContactPoints[0]
922 Записывает в ManifoldPoint.ShapeAnchorPoints[1] значение ContactPoint.ShapeContactPoints[1]
923 Записывает в ManifoldPoint.InitialShapeContactPoints[0] значение ContactPoint.ShapeContactPoints[0]
924 Записывает в ManifoldPoint.InitialShapeContactPoints[1] значение ContactPoint.ShapeContactPoints[1]
925 Записывает в ManifoldPoint.TargetPhi значение FRealSingle(0)
926 Записывает в ManifoldPoint.InitialPhi значение FRealSingle(0)
927 Вызывает ManifoldPoint.Flags.Reset()
```

<a id="sym-1403091"></a>

## Chaos::FPBDCollisionConstraint::AddManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 930 · function

```
int32 Chaos::FPBDCollisionConstraint::AddManifoldPoint(const FContactPointf & ContactPoint)
```

AST · строки 930–935

```
932 Объявляет — int32 ManifoldPointIndex = ManifoldPoints.AddUninitialized();
933 Вызывает InitManifoldPoint(ManifoldPointIndex, ContactPoint)
934 Возвращает ManifoldPointIndex
```

<a id="sym-1403092"></a>

## Chaos::FPBDCollisionConstraint::UpdateManifoldPointPhi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 939 · prototype

```
void Chaos::FPBDCollisionConstraint::UpdateManifoldPointPhi(const int32 ManifoldPointIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395288)

Комментарий исходника

```
Update the store Phi for the manifold point based on current world-space shape transforms
@todo(chaos): Only intended for use by the legacy solvers - remove it
```

<a id="sym-1403093"></a>

## Chaos::FPBDCollisionConstraint::InitMarginsAndTolerances

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 941 · prototype

```
void Chaos::FPBDCollisionConstraint::InitMarginsAndTolerances(const EImplicitObjectType ImplicitType0,const EImplicitObjectType ImplicitType1,const FRealSingle Margin0,const FRealSingle Margin1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395275)

<a id="sym-1403094"></a>

## Chaos::FPBDCollisionConstraint::InitCCDThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 943 · prototype

```
void Chaos::FPBDCollisionConstraint::InitCCDThreshold()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395276)

<a id="sym-1403095"></a>

## Chaos::FPBDCollisionConstraint::UpdateMaterialPropertiesImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 945 · prototype

```
void Chaos::FPBDCollisionConstraint::UpdateMaterialPropertiesImpl()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395278)

<a id="sym-1403096"></a>

## Chaos::FPBDCollisionConstraint::UpdateMassScales

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 947 · prototype

```
void Chaos::FPBDCollisionConstraint::UpdateMassScales()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395279)

<a id="sym-1403097"></a>

## Chaos::FPBDCollisionConstraint::CalculateSavedManifoldPointDistanceSq

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 950 · prototype

```
FRealSingle Chaos::FPBDCollisionConstraint::CalculateSavedManifoldPointDistanceSq(const FSavedManifoldPoint & SavedManifoldPoint,const FManifoldPoint & ManifoldPoint) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395297)

<a id="sym-1403098"></a>

## Chaos::FPBDCollisionConstraint::LogOneShotManifoldError

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 952 · prototype

```
void Chaos::FPBDCollisionConstraint::LogOneShotManifoldError(const int32 MaxManifoldPoints,const TArrayView<const FContactPoint> & ContactPoints)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395302)

<a id="sym-1403099"></a>

## Chaos::FPBDCollisionConstraint::FFlags::FFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 956 · function

```
Chaos::FPBDCollisionConstraint::FFlags::FFlags()
```

AST · строки 956–956

```
956 Инициализирует — : Bits(0)
956 Пустое тело функции.
```

<a id="sym-1403100"></a>

## Chaos::FPBDCollisionConstraintHandle::FPBDCollisionConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 56 · function

```
Chaos::FPBDCollisionConstraintHandle::FPBDCollisionConstraintHandle()
```

AST · строки 56–59

```
57 Инициализирует — : TIntrusiveConstraintHandle<FPBDCollisionConstraint>()
58 Пустое тело функции.
```

<a id="sym-1403101"></a>

## Chaos::FPBDCollisionConstraintHandle::GetContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 61 · prototype

```
const FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetContact() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408055)

<a id="sym-1403102"></a>

## Chaos::FPBDCollisionConstraintHandle::GetContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 62 · prototype

```
FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetContact()
```

[Разбор связанной реализации](symbols-1409.md#sym-1408056)

<a id="sym-1403103"></a>

## Chaos::FPBDCollisionConstraintHandle::GetPointContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 65 · function

```
const FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetPointContact() const
```

Возвращает результат GetContact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–65

```
65 Возвращает GetContact()
```

<a id="sym-1403104"></a>

## Chaos::FPBDCollisionConstraintHandle::GetPointContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 68 · function

```
FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetPointContact()
```

Возвращает результат GetContact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–68

```
68 Возвращает GetContact()
```

<a id="sym-1403105"></a>

## Chaos::FPBDCollisionConstraintHandle::GetSweptPointContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 71 · function

```
const FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetSweptPointContact() const
```

Возвращает результат GetContact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает GetContact()
```

<a id="sym-1403106"></a>

## Chaos::FPBDCollisionConstraintHandle::GetSweptPointContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 74 · function

```
FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetSweptPointContact()
```

Возвращает результат GetContact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–74

```
74 Возвращает GetContact()
```

<a id="sym-1403107"></a>

## Chaos::FPBDCollisionConstraintHandle::GetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 76 · prototype

```
bool Chaos::FPBDCollisionConstraintHandle::GetCCDEnabled() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408057)

<a id="sym-1403108"></a>

## Chaos::FPBDCollisionConstraintHandle::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 78 · prototype

```
void Chaos::FPBDCollisionConstraintHandle::SetEnabled(bool InEnabled)
```

[Разбор связанной реализации](symbols-1409.md#sym-1408058)

<a id="sym-1403109"></a>

## Chaos::FPBDCollisionConstraintHandle::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 80 · prototype

```
bool Chaos::FPBDCollisionConstraintHandle::IsEnabled() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408059)

<a id="sym-1403110"></a>

## Chaos::FPBDCollisionConstraintHandle::IsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 82 · prototype

```
bool Chaos::FPBDCollisionConstraintHandle::IsProbe() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408060)

<a id="sym-1403111"></a>

## Chaos::FPBDCollisionConstraintHandle::GetAccumulatedImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 84 · prototype

```
FVec3 Chaos::FPBDCollisionConstraintHandle::GetAccumulatedImpulse() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408061)

<a id="sym-1403112"></a>

## Chaos::FPBDCollisionConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 87 · prototype

```
FParticlePair Chaos::FPBDCollisionConstraintHandle::GetConstrainedParticles() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408062)

Комментарий исходника

```
Declared final so that TPBDConstraintGraphRuleImpl::AddToGraph() does not need to hit vtable
```

<a id="sym-1403113"></a>

## Chaos::FPBDCollisionConstraintHandle::ConcreteContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 89 · prototype

```
const FPBDCollisionConstraints * Chaos::FPBDCollisionConstraintHandle::ConcreteContainer() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408053)

<a id="sym-1403114"></a>

## Chaos::FPBDCollisionConstraintHandle::ConcreteContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 90 · prototype

```
FPBDCollisionConstraints * Chaos::FPBDCollisionConstraintHandle::ConcreteContainer()
```

[Разбор связанной реализации](symbols-1409.md#sym-1408054)

<a id="sym-1403115"></a>

## Chaos::FPBDCollisionConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraintHandle.h, строка 92 · prototype

```
const FConstraintHandleTypeID & Chaos::FPBDCollisionConstraintHandle::StaticType()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395303)

<a id="sym-1403116"></a>

## Chaos::FPBDCollisionContainerSolver::UE_NONCOPYABLE

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 25 · prototype

```
Chaos::FPBDCollisionContainerSolver::UE_NONCOPYABLE(FPBDCollisionContainerSolver)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1403117"></a>

## Chaos::FPBDCollisionContainerSolver::FPBDCollisionContainerSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 27 · prototype

```
Chaos::FPBDCollisionContainerSolver::FPBDCollisionContainerSolver(const FPBDCollisionConstraints & InConstraintContainer,const int32 InPriority)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395308)

<a id="sym-1403118"></a>

## Chaos::FPBDCollisionContainerSolver::~FPBDCollisionContainerSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 28 · prototype

```
Chaos::FPBDCollisionContainerSolver::~FPBDCollisionContainerSolver()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395309)

<a id="sym-1403119"></a>

## Chaos::FPBDCollisionContainerSolver::NumSolvers

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 30 · function

```
int32 Chaos::FPBDCollisionContainerSolver::NumSolvers() const
```

AST · строки 30–30

```
30 Возвращает NumCollisionSolvers
```

<a id="sym-1403120"></a>

## Chaos::FPBDCollisionContainerSolver::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 32 · function

```
int32 Chaos::FPBDCollisionContainerSolver::GetNumConstraints() const
```

Возвращает результат CollisionConstraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает CollisionConstraints.Num()
```

<a id="sym-1403121"></a>

## Chaos::FPBDCollisionContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 37 · prototype

```
void Chaos::FPBDCollisionContainerSolver::AddConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395314)

Комментарий исходника

```

IslandGroup API
```

<a id="sym-1403122"></a>

## Chaos::FPBDCollisionContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 38 · prototype

```
void Chaos::FPBDCollisionContainerSolver::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & ConstraintHandles)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395315)

<a id="sym-1403123"></a>

## Chaos::FPBDCollisionContainerSolver::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 39 · prototype

```
void Chaos::FPBDCollisionContainerSolver::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395319)

<a id="sym-1403124"></a>

## Chaos::FPBDCollisionContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 40 · prototype

```
void Chaos::FPBDCollisionContainerSolver::GatherInput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395320)

<a id="sym-1403125"></a>

## Chaos::FPBDCollisionContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 41 · prototype

```
void Chaos::FPBDCollisionContainerSolver::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395322)

<a id="sym-1403126"></a>

## Chaos::FPBDCollisionContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 42 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395323)

<a id="sym-1403127"></a>

## Chaos::FPBDCollisionContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 43 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395324)

<a id="sym-1403128"></a>

## Chaos::FPBDCollisionContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 44 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395325)

<a id="sym-1403129"></a>

## Chaos::FPBDCollisionContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 45 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395326)

<a id="sym-1403130"></a>

## Chaos::FPBDCollisionContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 46 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395327)

<a id="sym-1403131"></a>

## Chaos::FPBDCollisionContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 47 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395328)

<a id="sym-1403132"></a>

## Chaos::FPBDCollisionContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 48 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395329)

<a id="sym-1403133"></a>

## Chaos::FPBDCollisionContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 49 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395330)

<a id="sym-1403134"></a>

## Chaos::FPBDCollisionContainerSolver::GetConstraintSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 52 · function

```
const Private::FPBDCollisionSolver & Chaos::FPBDCollisionContainerSolver::GetConstraintSolver(const int32 ConstraintIndex) const
```

Возвращает результат GetSolver с аргументами ConstraintIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–52

```
52 Возвращает GetSolver(ConstraintIndex)
```

<a id="sym-1403135"></a>

## Chaos::FPBDCollisionContainerSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 55 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ResetImpl(const int32 InMaxCollisions)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395310)

<a id="sym-1403136"></a>

## Chaos::FPBDCollisionContainerSolver::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 56 · function

```
bool Chaos::FPBDCollisionContainerSolver::SupportsPartitioning() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1403137"></a>

## Chaos::FPBDCollisionContainerSolver::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 57 · prototype

```
bool Chaos::FPBDCollisionContainerSolver::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395317)

<a id="sym-1403138"></a>

## Chaos::FPBDCollisionContainerSolver::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 58 · prototype

```
void Chaos::FPBDCollisionContainerSolver::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395318)

<a id="sym-1403139"></a>

## Chaos::FPBDCollisionContainerSolver::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 60 · function

```
FPBDCollisionConstraint * Chaos::FPBDCollisionContainerSolver::GetConstraint(const int32 Index)
```

Возвращает результат индексирования CollisionConstraints значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа CollisionConstraints.

AST · строки 60–60

```
60 Возвращает CollisionConstraints[Index]
```

<a id="sym-1403140"></a>

## Chaos::FPBDCollisionContainerSolver::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 61 · function

```
const FPBDCollisionConstraint * Chaos::FPBDCollisionContainerSolver::GetConstraint(const int32 Index) const
```

Возвращает результат индексирования CollisionConstraints значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа CollisionConstraints.

AST · строки 61–61

```
61 Возвращает CollisionConstraints[Index]
```

<a id="sym-1403141"></a>

## Chaos::FPBDCollisionContainerSolver::GetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 62 · function

```
Private::FPBDCollisionSolver & Chaos::FPBDCollisionContainerSolver::GetSolver(const int32 Index)
```

Границы Ctags · строки 62–62

```
62 Вызывает check(Index < NumSolvers())
62 Возвращает CollisionSolvers[Index]
```

<a id="sym-1403142"></a>

## Chaos::FPBDCollisionContainerSolver::GetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 63 · function

```
const Private::FPBDCollisionSolver & Chaos::FPBDCollisionContainerSolver::GetSolver(const int32 Index) const
```

Границы Ctags · строки 63–63

```
63 Вызывает check(Index < NumSolvers())
63 Возвращает CollisionSolvers[Index]
```

<a id="sym-1403143"></a>

## Chaos::FPBDCollisionContainerSolver::CachePrefetchSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 65 · prototype

```
void Chaos::FPBDCollisionContainerSolver::CachePrefetchSolver(const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395321)

<a id="sym-1403144"></a>

## Chaos::FPBDCollisionContainerSolver::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 66 · prototype

```
void Chaos::FPBDCollisionContainerSolver::AddConstraint(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395316)

<a id="sym-1403145"></a>

## Chaos::FPBDCollisionContainerSolver::CalculateCollisionBufferSize

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 67 · prototype

```
size_t Chaos::FPBDCollisionContainerSolver::CalculateCollisionBufferSize(const size_t InTightFittingNum,const size_t InCurrentBufferNum) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395311)

<a id="sym-1403146"></a>

## Chaos::FPBDCollisionContainerSolver::CalculateConstraintMaxManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 68 · prototype

```
int32 Chaos::FPBDCollisionContainerSolver::CalculateConstraintMaxManifoldPoints(const FPBDCollisionConstraint * Constraint) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395312)

<a id="sym-1403147"></a>

## Chaos::FPBDCollisionContainerSolver::PrepareSolverBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 69 · prototype

```
void Chaos::FPBDCollisionContainerSolver::PrepareSolverBuffer()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395313)

<a id="sym-1403148"></a>

## Chaos::FPBDCollisionContainerSolver::UpdatePositionShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 70 · prototype

```
void Chaos::FPBDCollisionContainerSolver::UpdatePositionShockPropagation(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395332)

<a id="sym-1403149"></a>

## Chaos::FPBDCollisionContainerSolver::UpdateVelocityShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 71 · prototype

```
void Chaos::FPBDCollisionContainerSolver::UpdateVelocityShockPropagation(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395333)

<a id="sym-1403150"></a>

## Chaos::FPBDCollisionContainerSolver::ApplyShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 72 · prototype

```
void Chaos::FPBDCollisionContainerSolver::ApplyShockPropagation(const FSolverReal ShockPropagation,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395331)

<a id="sym-1403151"></a>

## Chaos::FPBDCollisionContainerSolver::SolvePositionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 73 · prototype

```
void Chaos::FPBDCollisionContainerSolver::SolvePositionImpl(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395334)

<a id="sym-1403152"></a>

## Chaos::FPBDCollisionContainerSolver::SolveVelocityImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 74 · prototype

```
void Chaos::FPBDCollisionContainerSolver::SolveVelocityImpl(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395335)

<a id="sym-1403153"></a>

## Chaos::FPBDCollisionContainerSolver::UpdateCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolver.h, строка 75 · prototype

```
void Chaos::FPBDCollisionContainerSolver::UpdateCollisions(const FReal InDt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395336)

<a id="sym-1403154"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::UE_NONCOPYABLE

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 28 · prototype

```
Chaos::Private::FPBDCollisionContainerSolverJacobi::UE_NONCOPYABLE(FPBDCollisionContainerSolverJacobi)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1403155"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::FPBDCollisionContainerSolverJacobi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 30 · prototype

```
Chaos::Private::FPBDCollisionContainerSolverJacobi::FPBDCollisionContainerSolverJacobi(const FPBDCollisionConstraints & InConstraintContainer,const int32 InPriority)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395341)

<a id="sym-1403156"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::~FPBDCollisionContainerSolverJacobi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 31 · prototype

```
Chaos::Private::FPBDCollisionContainerSolverJacobi::~FPBDCollisionContainerSolverJacobi()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395342)

<a id="sym-1403157"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::NumSolvers

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 33 · function

```
int32 Chaos::Private::FPBDCollisionContainerSolverJacobi::NumSolvers() const
```

Возвращает результат CollisionConstraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает CollisionConstraints.Num()
```

<a id="sym-1403158"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 35 · function

```
int32 Chaos::Private::FPBDCollisionContainerSolverJacobi::GetNumConstraints() const
```

Возвращает результат NumSolvers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает NumSolvers()
```

<a id="sym-1403159"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 40 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::AddConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395344)

Комментарий исходника

```

IslandGroup API
```

<a id="sym-1403160"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 41 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & ConstraintHandles)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395345)

<a id="sym-1403161"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 42 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395349)

<a id="sym-1403162"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 43 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::GatherInput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395350)

<a id="sym-1403163"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 44 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395352)

<a id="sym-1403164"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 45 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395353)

<a id="sym-1403165"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 46 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395354)

<a id="sym-1403166"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 47 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395355)

<a id="sym-1403167"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 48 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395356)

<a id="sym-1403168"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 49 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395357)

<a id="sym-1403169"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 50 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395358)

<a id="sym-1403170"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 51 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395359)

<a id="sym-1403171"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 52 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395360)

<a id="sym-1403172"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 55 · function

```
bool Chaos::Private::FPBDCollisionContainerSolverJacobi::SupportsPartitioning() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1403173"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 56 · prototype

```
bool Chaos::Private::FPBDCollisionContainerSolverJacobi::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395347)

<a id="sym-1403174"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 57 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395348)

<a id="sym-1403175"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 59 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::ResetImpl(const int32 InMaxCollisions)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395343)

<a id="sym-1403176"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::CachePrefetchSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 60 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::CachePrefetchSolver(const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395351)

<a id="sym-1403177"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 61 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::AddConstraint(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395346)

<a id="sym-1403178"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::UpdatePositionShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 62 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::UpdatePositionShockPropagation(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395361)

<a id="sym-1403179"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::UpdateVelocityShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 63 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::UpdateVelocityShockPropagation(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395362)

<a id="sym-1403180"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::SolvePositionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 64 · prototype

```
bool Chaos::Private::FPBDCollisionContainerSolverJacobi::SolvePositionImpl(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395363)

<a id="sym-1403181"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::SolveVelocityImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 65 · prototype

```
bool Chaos::Private::FPBDCollisionContainerSolverJacobi::SolveVelocityImpl(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395364)

<a id="sym-1403182"></a>

## Chaos::Private::FPBDCollisionContainerSolverJacobi::UpdateCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverJacobi.h, строка 66 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverJacobi::UpdateCollisions(const FReal InDt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395365)

<a id="sym-1403183"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::UE_NONCOPYABLE

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 31 · prototype

```
Chaos::Private::FPBDCollisionContainerSolverSimd::UE_NONCOPYABLE(FPBDCollisionContainerSolverSimd)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1403184"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::FPBDCollisionContainerSolverSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 33 · prototype

```
Chaos::Private::FPBDCollisionContainerSolverSimd::FPBDCollisionContainerSolverSimd(const FPBDCollisionConstraints & InConstraintContainer,const int32 InPriority)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395370)

<a id="sym-1403185"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::~FPBDCollisionContainerSolverSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 34 · prototype

```
Chaos::Private::FPBDCollisionContainerSolverSimd::~FPBDCollisionContainerSolverSimd()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395371)

<a id="sym-1403186"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 36 · function

```
int32 Chaos::Private::FPBDCollisionContainerSolverSimd::GetNumConstraints() const
```

AST · строки 36–36

```
36 Возвращает NumConstraints
```

<a id="sym-1403187"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 41 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::AddConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395373)

Комментарий исходника

```

IslandGroup API
```

<a id="sym-1403188"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 42 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & ConstraintHandles)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395374)

<a id="sym-1403189"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 43 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395378)

<a id="sym-1403190"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 44 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::GatherInput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395379)

<a id="sym-1403191"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 45 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395380)

<a id="sym-1403192"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 46 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395381)

<a id="sym-1403193"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 47 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395382)

<a id="sym-1403194"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 48 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395383)

<a id="sym-1403195"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 49 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395384)

<a id="sym-1403196"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 50 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395385)

<a id="sym-1403197"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 51 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395386)

<a id="sym-1403198"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 52 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395387)

<a id="sym-1403199"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 53 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395388)

<a id="sym-1403200"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GetConstraintSolverId

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 79 · function

```
const FConstraintSolverId & Chaos::Private::FPBDCollisionContainerSolverSimd::GetConstraintSolverId(const int32 ConstraintIndex) const
```

Возвращает результат индексирования ConstraintSolverIds значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ConstraintSolverIds.

Границы Ctags · строки 79–79

```
79 Возвращает ConstraintSolverIds[ConstraintIndex]
```

<a id="sym-1403201"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GetConstraintSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 80 · function

```
const TPBDCollisionSolverSimd<4> & Chaos::Private::FPBDCollisionContainerSolverSimd::GetConstraintSolver(const int32 SolverIndex) const
```

Возвращает результат индексирования SimdData.SimdSolvers значением SolverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SimdData.SimdSolvers.

Границы Ctags · строки 80–80

```
80 Возвращает SimdData.SimdSolvers[SolverIndex]
```

<a id="sym-1403202"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GetManifoldPointBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 81 · function

```
TArrayView<const TPBDCollisionSolverManifoldPointsSimd<4>> Chaos::Private::FPBDCollisionContainerSolverSimd::GetManifoldPointBuffer() const
```

Возвращает результат MakeArrayView с аргументами SimdData.SimdManifoldPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает MakeArrayView(SimdData.SimdManifoldPoints)
```

<a id="sym-1403203"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 84 · function

```
bool Chaos::Private::FPBDCollisionContainerSolverSimd::SupportsPartitioning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-1403204"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 85 · prototype

```
bool Chaos::Private::FPBDCollisionContainerSolverSimd::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395375)

<a id="sym-1403205"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 86 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395376)

<a id="sym-1403206"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 88 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ResetImpl(const int32 InMaxCollisions)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395372)

<a id="sym-1403207"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::GetNumLanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 89 · function

```
int32 Chaos::Private::FPBDCollisionContainerSolverSimd::GetNumLanes() const
```

AST · строки 89–89

```
89 Возвращает 4
```

<a id="sym-1403208"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::CreateSolvers

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 90 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::CreateSolvers()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395377)

<a id="sym-1403209"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::UpdatePositionShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 91 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::UpdatePositionShockPropagation(const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395390)

<a id="sym-1403210"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::UpdateVelocityShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 92 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::UpdateVelocityShockPropagation(const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex,const FPBDCollisionSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395391)

<a id="sym-1403211"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 93 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::ApplyShockPropagation(const FSolverReal ShockPropagation,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395389)

<a id="sym-1403212"></a>

## Chaos::Private::FPBDCollisionContainerSolverSimd::UpdateCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionContainerSolverSimd.h, строка 94 · prototype

```
void Chaos::Private::FPBDCollisionContainerSolverSimd::UpdateCollisions(const FSolverReal InDt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395392)

<a id="sym-1403213"></a>

## Chaos::Private::FPBDCollisionSolver::MakeInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 112 · function

```
FPBDCollisionSolver Chaos::Private::FPBDCollisionSolver::MakeInitialized()
```

AST · строки 112–117

```
114 Объявляет — FPBDCollisionSolver Solver;
115 Вызывает Solver.State.Init()
116 Возвращает Solver
```

<a id="sym-1403214"></a>

## Chaos::Private::FPBDCollisionSolver::MakeUninitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 120 · function

```
FPBDCollisionSolver Chaos::Private::FPBDCollisionSolver::MakeUninitialized()
```

Возвращает результат FPBDCollisionSolver без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FPBDCollisionSolver()
```

<a id="sym-1403215"></a>

## Chaos::Private::FPBDCollisionSolver::FPBDCollisionSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 126 · function

```
Chaos::Private::FPBDCollisionSolver::FPBDCollisionSolver()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1403216"></a>

## Chaos::Private::FPBDCollisionSolver::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 129 · function

```
void Chaos::Private::FPBDCollisionSolver::Reset(FPBDCollisionSolverManifoldPoint * InManifoldPoints,const int32 InMaxManifoldPoints)
```

AST · строки 129–136

```
131 Вызывает State.SolverBodies[0].Reset()
132 Вызывает State.SolverBodies[1].Reset()
133 Записывает в State.ManifoldPoints значение InManifoldPoints
134 Записывает в State.NumManifoldPoints значение 0
135 Записывает в State.MaxManifoldPoints значение InMaxManifoldPoints
```

<a id="sym-1403217"></a>

## Chaos::Private::FPBDCollisionSolver::ResetManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 138 · function

```
void Chaos::Private::FPBDCollisionSolver::ResetManifold()
```

Выполняет присваивание State.NumManifoldPoints из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в State.NumManifoldPoints значение 0
```

<a id="sym-1403218"></a>

## Chaos::Private::FPBDCollisionSolver::GetStaticFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 143 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolver::GetStaticFriction() const
```

AST · строки 143–143

```
143 Возвращает State.StaticFriction
```

<a id="sym-1403219"></a>

## Chaos::Private::FPBDCollisionSolver::GetDynamicFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 144 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolver::GetDynamicFriction() const
```

AST · строки 144–144

```
144 Возвращает State.DynamicFriction
```

<a id="sym-1403220"></a>

## Chaos::Private::FPBDCollisionSolver::GetVelocityFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 145 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolver::GetVelocityFriction() const
```

AST · строки 145–145

```
145 Возвращает State.VelocityFriction
```

<a id="sym-1403221"></a>

## Chaos::Private::FPBDCollisionSolver::SetFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 147 · function

```
void Chaos::Private::FPBDCollisionSolver::SetFriction(const FSolverReal InStaticFriction,const FSolverReal InDynamicFriction,const FSolverReal InVelocityFriction,const FSolverReal InMinMaxFrictionPushOut)
```

AST · строки 147–153

```
149 Записывает в State.StaticFriction значение InStaticFriction
150 Записывает в State.DynamicFriction значение InDynamicFriction
151 Записывает в State.VelocityFriction значение InVelocityFriction
152 Записывает в State.MinMaxFrictionPushout значение InMinMaxFrictionPushOut
```

<a id="sym-1403222"></a>

## Chaos::Private::FPBDCollisionSolver::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 155 · function

```
void Chaos::Private::FPBDCollisionSolver::SetStiffness(const FSolverReal InStiffness)
```

Выполняет присваивание State.Stiffness из InStiffness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в State.Stiffness значение InStiffness
```

<a id="sym-1403223"></a>

## Chaos::Private::FPBDCollisionSolver::SetHardContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 160 · function

```
void Chaos::Private::FPBDCollisionSolver::SetHardContact()
```

Выполняет присваивание State.SoftPhi из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в State.SoftPhi значение 0
```

<a id="sym-1403224"></a>

## Chaos::Private::FPBDCollisionSolver::SetSoftContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 165 · function

```
void Chaos::Private::FPBDCollisionSolver::SetSoftContact(const FSolverReal SoftPhi)
```

Выполняет присваивание State.SoftPhi из SoftPhi. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в State.SoftPhi значение SoftPhi
```

<a id="sym-1403225"></a>

## Chaos::Private::FPBDCollisionSolver::SetSolverBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 170 · function

```
void Chaos::Private::FPBDCollisionSolver::SetSolverBodies(FSolverBody & SolverBody0,FSolverBody & SolverBody1)
```

AST · строки 170–174

```
172 Вызывает State.SolverBodies[0].SetSolverBody(SolverBody0)
173 Вызывает State.SolverBodies[1].SetSolverBody(SolverBody1)
```

<a id="sym-1403226"></a>

## Chaos::Private::FPBDCollisionSolver::NumManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 176 · function

```
int32 Chaos::Private::FPBDCollisionSolver::NumManifoldPoints() const
```

AST · строки 176–179

```
178 Возвращает State.NumManifoldPoints
```

<a id="sym-1403227"></a>

## Chaos::Private::FPBDCollisionSolver::MaxManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 181 · function

```
int32 Chaos::Private::FPBDCollisionSolver::MaxManifoldPoints() const
```

AST · строки 181–184

```
183 Возвращает State.MaxManifoldPoints
```

<a id="sym-1403228"></a>

## Chaos::Private::FPBDCollisionSolver::AddManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 186 · function

```
int32 Chaos::Private::FPBDCollisionSolver::AddManifoldPoint()
```

AST · строки 186–193

```
188 Если (State.NumManifoldPoints < State.MaxManifoldPoints)
190   Возвращает State.NumManifoldPoints++
192 Возвращает INDEX_NONE
```

<a id="sym-1403229"></a>

## Chaos::Private::FPBDCollisionSolver::GetManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 195 · function

```
const FPBDCollisionSolverManifoldPoint & Chaos::Private::FPBDCollisionSolver::GetManifoldPoint(const int32 ManifoldPointIndex) const
```

Границы Ctags · строки 195–201

```
197 Вызывает check(State.ManifoldPoints != nullptr)
198 Вызывает check(ManifoldPointIndex < NumManifoldPoints())
200 Возвращает State.ManifoldPoints[ManifoldPointIndex]
```

<a id="sym-1403230"></a>

## Chaos::Private::FPBDCollisionSolver::InitManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 206 · prototype

```
void Chaos::Private::FPBDCollisionSolver::InitManifoldPoint(const int32 PointIndex,const FSolverReal Dt,const FSolverVec3 & InRelativeContactPosition0,const FSolverVec3 & InRelativeContactPosition1,const FSolverVec3 & InWorldContactNormal,const FSolverVec3 & InWorldContactTangentU,const FSolverVec3 & InWorldContactTangentV,const FSolverReal InWorldContactDeltaNormal,const FSolverReal InWorldContactDeltaTangentU,const FSolverReal InWorldContactDeltaTangentV,const FSolverReal InWorldContactVelocityTargetNormal,const FSolverReal InSplitImpulseAlpha=0.0f,const bool bDisablePositionSolve=false,const bool bDisableVelocitySolve=false,const bool bDisableFriction=false)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403274)

Комментарий исходника

```
Set up a manifold point (except mass properties. @see UpdateMass())
```

<a id="sym-1403231"></a>

## Chaos::Private::FPBDCollisionSolver::FinalizeManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 226 · prototype

```
void Chaos::Private::FPBDCollisionSolver::FinalizeManifold()
```

[Разбор связанной реализации](symbols-1404.md#sym-1403275)

Комментарий исходника

```
Call once all manifold points have been initialized. Calculate mass properties etc.
```

<a id="sym-1403232"></a>

## Chaos::Private::FPBDCollisionSolver::SolverBody0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 232 · function

```
FConstraintSolverBody & Chaos::Private::FPBDCollisionSolver::SolverBody0()
```

Возвращает результат индексирования State.SolverBodies значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 232–232

```
232 Возвращает State.SolverBodies[0]
```

<a id="sym-1403233"></a>

## Chaos::Private::FPBDCollisionSolver::SolverBody0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 233 · function

```
const FConstraintSolverBody & Chaos::Private::FPBDCollisionSolver::SolverBody0() const
```

Возвращает результат индексирования State.SolverBodies значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 233–233

```
233 Возвращает State.SolverBodies[0]
```

<a id="sym-1403234"></a>

## Chaos::Private::FPBDCollisionSolver::SolverBody1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 240 · function

```
FConstraintSolverBody & Chaos::Private::FPBDCollisionSolver::SolverBody1()
```

Возвращает результат индексирования State.SolverBodies значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 240–240

```
240 Возвращает State.SolverBodies[1]
```

<a id="sym-1403235"></a>

## Chaos::Private::FPBDCollisionSolver::SolverBody1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 241 · function

```
const FConstraintSolverBody & Chaos::Private::FPBDCollisionSolver::SolverBody1() const
```

Возвращает результат индексирования State.SolverBodies значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 241–241

```
241 Возвращает State.SolverBodies[1]
```

<a id="sym-1403236"></a>

## Chaos::Private::FPBDCollisionSolver::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 248 · prototype

```
void Chaos::Private::FPBDCollisionSolver::SolvePositionNoFriction(const FSolverReal Dt,const FSolverReal MaxPushOut)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403277)

Комментарий исходника

```
@brief Calculate and apply the position correction for this iteration
@return true if we need to run more iterations, false if we did not apply any correction
```

<a id="sym-1403237"></a>

## Chaos::Private::FPBDCollisionSolver::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 252 · prototype

```
void Chaos::Private::FPBDCollisionSolver::SolvePositionWithFriction(const FSolverReal Dt,const FSolverReal MaxPushOut)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403276)

<a id="sym-1403238"></a>

## Chaos::Private::FPBDCollisionSolver::SolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 260 · prototype

```
void Chaos::Private::FPBDCollisionSolver::SolveVelocity(const FSolverReal Dt,const bool bApplyDynamicFriction)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403278)

Комментарий исходника

```
@brief Calculate and apply the velocity correction for this iteration
@return true if we need to run more iterations, false if we did not apply any correction
```

<a id="sym-1403239"></a>

## Chaos::Private::FPBDCollisionSolver::UpdateMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 264 · prototype

```
void Chaos::Private::FPBDCollisionSolver::UpdateMass()
```

[Разбор связанной реализации](symbols-1404.md#sym-1403267)

<a id="sym-1403240"></a>

## Chaos::Private::FPBDCollisionSolver::UpdateMassNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 266 · prototype

```
void Chaos::Private::FPBDCollisionSolver::UpdateMassNormal()
```

[Разбор связанной реализации](symbols-1404.md#sym-1403268)

<a id="sym-1403241"></a>

## Chaos::Private::FPBDCollisionSolver::GetDynamicMassProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 270 · function

```
void Chaos::Private::FPBDCollisionSolver::GetDynamicMassProperties(FSolverReal & OutInvM0,FSolverMatrix33 & OutInvI0,FSolverReal & OutInvM1,FSolverMatrix33 & OutInvI1)
```

AST · строки 270–292

```
276 Записывает в OutInvM0 значение 0
277 Записывает в OutInvM1 значение 0
279 Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
280 Если (Body0.IsDynamic())
282   Записывает в OutInvM0 значение Body0.InvM()
283   Записывает в OutInvI0 значение Body0.InvI()
286 Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
287 Если (Body1.IsDynamic())
289   Записывает в OutInvM1 значение Body1.InvM()
290   Записывает в OutInvI1 значение Body1.InvI()
```

<a id="sym-1403242"></a>

## Chaos::Private::FPBDCollisionSolver::IsDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 294 · function

```
bool Chaos::Private::FPBDCollisionSolver::IsDynamic(const int32 BodyIndex) const
```

AST · строки 294–297

```
296 Возвращает (State.InvMs[BodyIndex] > FSolverBody::ZeroMassThreshold())
```

<a id="sym-1403243"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactPositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 299 · prototype

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactPositionCorrectionNormal(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,const FSolverReal MaxPushOut,FSolverReal & OutContactDeltaNormal) const
```

[Разбор связанной реализации](symbols-1404.md#sym-1403269)

<a id="sym-1403244"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactPositionErrorTangential

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 304 · prototype

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactPositionErrorTangential(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,FSolverReal & OutContactDeltaTangentU,FSolverReal & OutContactDeltaTangentV) const
```

[Разбор связанной реализации](symbols-1404.md#sym-1403270)

<a id="sym-1403245"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityError

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 309 · prototype

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityError(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,const FSolverReal DynamicFriction,const FSolverReal Dt,FSolverReal & OutContactVelocityDeltaNormal,FSolverReal & OutContactVelocityDeltaTangent0,FSolverReal & OutContactVelocityDeltaTangent1) const
```

[Разбор связанной реализации](symbols-1404.md#sym-1403271)

<a id="sym-1403246"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityErrorNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 317 · prototype

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityErrorNormal(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,FSolverReal & OutContactVelocityDeltaNormal) const
```

[Разбор связанной реализации](symbols-1404.md#sym-1403272)

<a id="sym-1403247"></a>

## Chaos::Private::FPBDCollisionSolver::ShouldSolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 321 · prototype

```
bool Chaos::Private::FPBDCollisionSolver::ShouldSolveVelocity(const FPBDCollisionSolverManifoldPoint & ManifoldPoint) const
```

[Разбор связанной реализации](symbols-1404.md#sym-1403273)

<a id="sym-1403248"></a>

## Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 324 · prototype

```
void Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactDeltaNormal,const FSolverReal ContactMassNormal,const FSolverReal NetPushOutNormal,FSolverReal & OutPushOutNormal)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403259)

<a id="sym-1403249"></a>

## Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionTangent

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 331 · prototype

```
void Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionTangent(const FSolverReal Stiffness,const FSolverReal ContactDeltaTangent,const FSolverReal ContactMassTangent,const FSolverReal NetPushOutTangent,FSolverReal & OutPushOutTangent)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403260)

<a id="sym-1403250"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyFrictionCone

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 338 · prototype

```
void Chaos::Private::FPBDCollisionSolver::ApplyFrictionCone(const FSolverReal StaticFriction,const FSolverReal DynamicFriction,const FSolverReal MaxFrictionPushOut,FSolverReal & InOutPushOutTangentU,FSolverReal & InOutPushOutTangentV,FSolverReal & InOutNetPushOutTangentU,FSolverReal & InOutNetPushOutTangentV,FSolverReal & OutStaticFrictionRatio)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403261)

<a id="sym-1403251"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionTangential

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 348 · prototype

```
void Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionTangential(const FSolverReal Stiffness,const FSolverReal StaticFriction,const FSolverReal DynamicFriction,const FSolverReal MaxFrictionPushOut,const FSolverReal ContactDeltaTangentU,const FSolverReal ContactDeltaTangentV,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403262)

<a id="sym-1403252"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 357 · prototype

```
void Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactDeltaNormal,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403263)

<a id="sym-1403253"></a>

## Chaos::Private::FPBDCollisionSolver::ApplySoftPositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 362 · prototype

```
void Chaos::Private::FPBDCollisionSolver::ApplySoftPositionCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactDeltaNormal,const FSolverReal ContactVelocityNormalDt,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403264)

<a id="sym-1403254"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrection

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 368 · prototype

```
void Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrection(const FSolverReal Stiffness,const FSolverReal Dt,const FSolverReal DynamicFriction,const FSolverReal ContactVelocityDeltaNormal,const FSolverReal ContactVelocityDeltaTangent0,const FSolverReal ContactVelocityDeltaTangent1,const FSolverReal MinImpulseNormal,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403265)

<a id="sym-1403255"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 378 · prototype

```
void Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactVelocityDeltaNormal,const FSolverReal MinImpulseNormal,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

[Разбор связанной реализации](symbols-1404.md#sym-1403266)

<a id="sym-1403256"></a>

## Chaos::Private::FPBDCollisionSolver::SolveVelocityAverage

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 390 · prototype

```
void Chaos::Private::FPBDCollisionSolver::SolveVelocityAverage(const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395393)

Комментарий исходника

```
@brief Run a velocity solve on the average point from all the points that received a position impulse
This is used to enforce Restitution constraints without introducing rotation artefacts without
adding more velocity iterations.
This will only perform work if there is more than one active contact.
```

<a id="sym-1403257"></a>

## Chaos::Private::FPBDCollisionSolver::FState::FState

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 394 · function

```
Chaos::Private::FPBDCollisionSolver::FState::FState()
```

AST · строки 394–396

```
395 Пустое тело функции.
```

<a id="sym-1403258"></a>

## Chaos::Private::FPBDCollisionSolver::FState::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 398 · function

```
void Chaos::Private::FPBDCollisionSolver::FState::Init()
```

AST · строки 398–411

```
400 Записывает в StaticFriction значение 0
401 Записывает в DynamicFriction значение 0
402 Записывает в VelocityFriction значение 0
403 Записывает в Stiffness значение 1
404 Вызывает SolverBodies[0].Reset()
405 Вызывает SolverBodies[1].Reset()
406 Записывает в ManifoldPoints значение nullptr
407 Записывает в NumManifoldPoints значение 0
408 Записывает в MaxManifoldPoints значение 0
409 Записывает в SoftPhi значение 0
410 Записывает в MinMaxFrictionPushout значение 0
```

<a id="sym-1403259"></a>

## Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 452 · function

```
void Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactDeltaNormal,const FSolverReal ContactMassNormal,const FSolverReal NetPushOutNormal,FSolverReal & OutPushOutNormal)
```

AST · строки 452–471

```
459 Объявляет — const FSolverReal PushOutNormal = -Stiffness * ContactDeltaNormal * ContactMassNormal;
463 Если ((NetPushOutNormal + PushOutNormal) > FSolverReal(0))
465   Записывает в OutPushOutNormal значение PushOutNormal
467 Иначе
469   Записывает в OutPushOutNormal значение -NetPushOutNormal
```

<a id="sym-1403260"></a>

## Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionTangent

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 473 · function

```
void Chaos::Private::FPBDCollisionSolver::CalculatePositionCorrectionTangent(const FSolverReal Stiffness,const FSolverReal ContactDeltaTangent,const FSolverReal ContactMassTangent,const FSolverReal NetPushOutTangent,FSolverReal & OutPushOutTangent)
```

AST · строки 473–482

```
481 Записывает в OutPushOutTangent значение -Stiffness * ContactMassTangent * ContactDeltaTangent
```

<a id="sym-1403261"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyFrictionCone

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 484 · function

```
void Chaos::Private::FPBDCollisionSolver::ApplyFrictionCone(const FSolverReal StaticFriction,const FSolverReal DynamicFriction,const FSolverReal MaxFrictionPushOut,FSolverReal & InOutPushOutTangentU,FSolverReal & InOutPushOutTangentV,FSolverReal & InOutNetPushOutTangentU,FSolverReal & InOutNetPushOutTangentV,FSolverReal & OutStaticFrictionRatio)
```

AST · строки 484–530

```
494 Объявляет — FSolverReal ClampedPushOutTangentU = InOutPushOutTangentU;
495 Объявляет — FSolverReal ClampedPushOutTangentV = InOutPushOutTangentV;
496 Объявляет — FSolverReal ClampedNetPushOutTangentU = InOutNetPushOutTangentU + InOutPushOutTangentU;
497 Объявляет — FSolverReal ClampedNetPushOutTangentV = InOutNetPushOutTangentV + InOutPushOutTangentV;
498 Объявляет — FSolverReal ClampedStaticFrictionRatio = FSolverReal(1);
500 Если (MaxFrictionPushOut < FSolverReal(UE_KINDA_SMALL_NUMBER))
502   Записывает в ClampedPushOutTangentU значение -InOutNetPushOutTangentU
503   Записывает в ClampedPushOutTangentV значение -InOutNetPushOutTangentV
504   Записывает в ClampedNetPushOutTangentU значение FSolverReal(0)
505   Записывает в ClampedNetPushOutTangentV значение FSolverReal(0)
506   Записывает в ClampedStaticFrictionRatio значение FSolverReal(0)
508 Иначе
511   Объявляет — const FSolverReal MaxStaticPushOutTangentSq = FMath::Square(StaticFriction * MaxFrictionPushOut);
512   Объявляет — const FSolverReal NetPushOutTangentSq = FMath::Square(ClampedNetPushOutTangentU) + FMath::Square(ClampedNetPushOutTangentV);
513   Если (NetPushOutTangentSq > MaxStaticPushOutTangentSq)
515     Объявляет — const FSolverReal MaxDynamicPushOutTangent = DynamicFriction * MaxFrictionPushOut;
516     Объявляет — const FSolverReal FrictionMultiplier = MaxDynamicPushOutTangent * FMath::InvSqrt(NetPushOutTangentSq);
517     Записывает в ClampedNetPushOutTangentU значение FrictionMultiplier * ClampedNetPushOutTangentU
518     Записывает в ClampedNetPushOutTangentV значение FrictionMultiplier * ClampedNetPushOutTangentV
519     Записывает в ClampedPushOutTangentU значение ClampedNetPushOutTangentU - InOutNetPushOutTangentU
520     Записывает в ClampedPushOutTangentV значение ClampedNetPushOutTangentV - InOutNetPushOutTangentV
521     Записывает в ClampedStaticFrictionRatio значение FrictionMultiplier
525 Записывает в InOutPushOutTangentU значение ClampedPushOutTangentU
526 Записывает в InOutPushOutTangentV значение ClampedPushOutTangentV
527 Записывает в InOutNetPushOutTangentU значение ClampedNetPushOutTangentU
528 Записывает в InOutNetPushOutTangentV значение ClampedNetPushOutTangentV
529 Записывает в OutStaticFrictionRatio значение ClampedStaticFrictionRatio
```

<a id="sym-1403262"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionTangential

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 532 · function

```
void Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionTangential(const FSolverReal Stiffness,const FSolverReal StaticFriction,const FSolverReal DynamicFriction,const FSolverReal MaxFrictionPushOut,const FSolverReal ContactDeltaTangentU,const FSolverReal ContactDeltaTangentV,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

AST · строки 532–591

```
541 Объявляет — FSolverReal PushOutTangentU = FSolverReal(0);
542 Объявляет — FSolverReal PushOutTangentV = FSolverReal(0);
544 Вызывает CalculatePositionCorrectionTangent( Stiffness, ContactDeltaTangentU, ManifoldPoint.ContactMassTangentU, ManifoldPoint.NetPushOutTangentU, PushOutTangentU)
551 Вызывает CalculatePositionCorrectionTangent( Stiffness, ContactDeltaTangentV, ManifoldPoint.ContactMassTangentV, ManifoldPoint.NetPushOutTangentV, PushOutTangentV)
559 Вызывает ApplyFrictionCone( StaticFriction, DynamicFriction, MaxFrictionPushOut, PushOutTangentU, // InOut PushOutTangentV, // InOut ManifoldPoint.NetPushOutTangentU, // InOut ManifoldPoint.NetPushOutTangentV, // InOut ManifoldPoint.StaticFrictionRatio)
570 Объявляет — const FVec3 PushOut = PushOutTangentU * ManifoldPoint.ContactTangentU + PushOutTangentV * ManifoldPoint.ContactTangentV;
571 Если (IsDynamic(0))
573   Объявляет — const FSolverVec3 DX0 = State.InvMs[0] * PushOut;
574   Объявляет — const FSolverVec3 DR0 = ManifoldPoint.ContactTangentUAngular0 * PushOutTangentU + ManifoldPoint.ContactTangentVAngular0 * PushOutTangentV;
575   Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
578   Вызывает Body0.ApplyPositionDelta(DX0)
579   Вызывает Body0.ApplyRotationDelta(DR0)
581 Если (IsDynamic(1))
583   Объявляет — const FSolverVec3 DX1 = -State.InvMs[1] * PushOut;
584   Объявляет — const FSolverVec3 DR1 = ManifoldPoint.ContactTangentUAngular1 * -PushOutTangentU + ManifoldPoint.ContactTangentVAngular1 * -PushOutTangentV;
585   Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
588   Вызывает Body1.ApplyPositionDelta(DX1)
589   Вызывает Body1.ApplyRotationDelta(DR1)
```

<a id="sym-1403263"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 593 · function

```
void Chaos::Private::FPBDCollisionSolver::ApplyPositionCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactDeltaNormal,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

AST · строки 593–650

```
598 Объявляет — FSolverReal PushOutNormal = FSolverReal(0);
602 Объявляет — FSolverReal SplitAlpha = ManifoldPoint.SplitImpulseAlpha;
603 Объявляет — FSolverReal SplitAlphaInv = FSolverReal(1) - ManifoldPoint.SplitImpulseAlpha;
605 Вызывает CalculatePositionCorrectionNormal( Stiffness, ContactDeltaNormal, ManifoldPoint.ContactMassNormal, ManifoldPoint.NetPushOutNormal, PushOutNormal)
613 Обновляет ManifoldPoint.NetPushOutNormal операцией += с SplitAlphaInv * PushOutNormal
616 Если (IsDynamic(0))
618   Объявляет — const FSolverVec3 DX0 = (State.InvMs[0] * PushOutNormal) * ManifoldPoint.ContactNormal;
619   Объявляет — const FSolverVec3 DR0 = ManifoldPoint.ContactNormalAngular0 * PushOutNormal;
620   Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
621   Если (SplitAlpha > 0)
623     Вызывает Body0.ApplyPositionCorrectionDelta(SplitAlpha * DX0)
624     Вызывает Body0.ApplyRotationCorrectionDelta(SplitAlpha * DR0)
627   Если (SplitAlphaInv > 0)
629     Вызывает Body0.ApplyPositionDelta(SplitAlphaInv * DX0)
630     Вызывает Body0.ApplyRotationDelta(SplitAlphaInv * DR0)
633 Если (IsDynamic(1))
635   Объявляет — const FSolverVec3 DX1 = (State.InvMs[1] * -PushOutNormal) * ManifoldPoint.ContactNormal;
636   Объявляет — const FSolverVec3 DR1 = ManifoldPoint.ContactNormalAngular1 * -PushOutNormal;
637   Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
638   Если (SplitAlpha > 0)
640     Вызывает Body1.ApplyPositionCorrectionDelta(SplitAlpha * DX1)
641     Вызывает Body1.ApplyRotationCorrectionDelta(SplitAlpha * DR1)
644   Если (SplitAlphaInv > 0)
646     Вызывает Body1.ApplyPositionDelta(SplitAlphaInv * DX1)
647     Вызывает Body1.ApplyRotationDelta(SplitAlphaInv * DR1)
```

<a id="sym-1403264"></a>

## Chaos::Private::FPBDCollisionSolver::ApplySoftPositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 652 · function

```
void Chaos::Private::FPBDCollisionSolver::ApplySoftPositionCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactDeltaNormal,const FSolverReal ContactVelocityNormalDt,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

AST · строки 652–659

```
657 Пустое тело функции.
```

<a id="sym-1403265"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrection

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 661 · function

```
void Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrection(const FSolverReal Stiffness,const FSolverReal Dt,const FSolverReal DynamicFriction,const FSolverReal ContactVelocityDeltaNormal,const FSolverReal ContactVelocityDeltaTangent0,const FSolverReal ContactVelocityDeltaTangent1,const FSolverReal MinImpulseNormal,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

AST · строки 661–736

```
671 Объявляет — FSolverReal ImpulseNormal = -Stiffness * ManifoldPoint.ContactMassNormal * ContactVelocityDeltaNormal;
675 Если ((ManifoldPoint.NetImpulseNormal + ImpulseNormal) < MinImpulseNormal)
679   Записывает в ImpulseNormal значение MinImpulseNormal - ManifoldPoint.NetImpulseNormal
682 Обновляет ManifoldPoint.NetImpulseNormal операцией += с ImpulseNormal
684 Объявляет — FSolverVec3 Impulse = ImpulseNormal * ManifoldPoint.ContactNormal;
687 Объявляет — FSolverReal ImpulseTangentU = 0;
688 Объявляет — FSolverReal ImpulseTangentV = 0;
689 Если ((DynamicFriction > 0) && (Dt > 0))
691   Объявляет — const FSolverReal FrictionStiffness = Stiffness * CVars::Chaos_PBDCollisionSolver_Velocity_StaticFrictionStiffness;
692   Записывает в ImpulseTangentU значение -FrictionStiffness * ManifoldPoint.ContactMassTangentU * ContactVelocityDeltaTangent0
693   Записывает в ImpulseTangentV значение -FrictionStiffness * ManifoldPoint.ContactMassTangentV * ContactVelocityDeltaTangent1
695   Объявляет — const FSolverReal TotalImpulseNormal = ManifoldPoint.NetImpulseNormal + (ManifoldPoint.NetSoftPushOutNormal + ManifoldPoint.NetPushOutNormal) / Dt;
701   Объявляет — const FSolverReal MinMaxFrictionImpulse = State.MinMaxFrictionPushout / Dt;
702   Объявляет — const FSolverReal MaxImpulseTangent = DynamicFriction * FMath::Max(MinMaxFrictionImpulse, TotalImpulseNormal);
703   Объявляет — const FSolverReal MaxImpulseTangentSq = FMath::Square(MaxImpulseTangent);
704   Объявляет — const FSolverReal NetImpulseTangentU = ManifoldPoint.NetImpulseTangentU + ManifoldPoint.NetPushOutTangentU / Dt;
705   Объявляет — const FSolverReal NetImpulseTangentV = ManifoldPoint.NetImpulseTangentV + ManifoldPoint.NetPushOutTangentV / Dt;
706   Объявляет — const FSolverReal NetImpulseTangentSq = FMath::Square(NetImpulseTangentU + ImpulseTangentU) + FMath::Square(NetImpulseTangentV + ImpulseTangentV);
707   Если (NetImpulseTangentSq > (MaxImpulseTangentSq + UE_SMALL_NUMBER))
709     Объявляет — const FSolverReal ImpulseTangentScale = MaxImpulseTangent * FMath::InvSqrt(NetImpulseTangentSq);
710     Записывает в ImpulseTangentU значение (NetImpulseTangentU + ImpulseTangentU) * ImpulseTangentScale - NetImpulseTangentU
711     Записывает в ImpulseTangentV значение (NetImpulseTangentV + ImpulseTangentV) * ImpulseTangentScale - NetImpulseTangentV
712     Записывает в ManifoldPoint.StaticFrictionRatio значение ImpulseTangentScale
715   Обновляет ManifoldPoint.NetImpulseTangentU операцией += с ImpulseTangentU
716   Обновляет ManifoldPoint.NetImpulseTangentV операцией += с ImpulseTangentV
718   Обновляет Impulse операцией += с ImpulseTangentU * ManifoldPoint.ContactTangentU + ImpulseTangentV * ManifoldPoint.ContactTangentV
722 Если (IsDynamic(0))
724   Объявляет — const FSolverVec3 DV0 = State.InvMs[0] * Impulse;
725   Объявляет — const FSolverVec3 DW0 = ManifoldPoint.ContactNormalAngular0 * ImpulseNormal + ManifoldPoint.ContactTangentUAngular0 * ImpulseTangentU + ManifoldPoint.ContactTangentVAngular0 * ImpulseTangentV;
726   Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
727   Вызывает Body0.ApplyVelocityDelta(DV0, DW0)
729 Если (IsDynamic(1))
731   Объявляет — const FSolverVec3 DV1 = -State.InvMs[1] * Impulse;
732   Объявляет — const FSolverVec3 DW1 = ManifoldPoint.ContactNormalAngular1 * -ImpulseNormal + ManifoldPoint.ContactTangentUAngular1 * -ImpulseTangentU + ManifoldPoint.ContactTangentVAngular1 * -ImpulseTangentV;
733   Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
734   Вызывает Body1.ApplyVelocityDelta(DV1, DW1)
```

<a id="sym-1403266"></a>

## Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 738 · function

```
void Chaos::Private::FPBDCollisionSolver::ApplyVelocityCorrectionNormal(const FSolverReal Stiffness,const FSolverReal ContactVelocityDeltaNormal,const FSolverReal MinImpulseNormal,FPBDCollisionSolverManifoldPoint & ManifoldPoint)
```

AST · строки 738–770

```
744 Объявляет — FSolverReal ImpulseNormal = -(Stiffness * ManifoldPoint.ContactMassNormal) * ContactVelocityDeltaNormal;
747 Если (ManifoldPoint.NetImpulseNormal + ImpulseNormal < MinImpulseNormal)
749   Записывает в ImpulseNormal значение MinImpulseNormal - ManifoldPoint.NetImpulseNormal
752 Обновляет ManifoldPoint.NetImpulseNormal операцией += с ImpulseNormal
755 Объявляет — FSolverVec3 Impulse = ImpulseNormal * ManifoldPoint.ContactNormal;
756 Если (IsDynamic(0))
758   Объявляет — const FSolverVec3 DV0 = State.InvMs[0] * Impulse;
759   Объявляет — const FSolverVec3 DW0 = ManifoldPoint.ContactNormalAngular0 * ImpulseNormal;
760   Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
761   Вызывает Body0.ApplyVelocityDelta(DV0, DW0)
763 Если (IsDynamic(1))
765   Объявляет — const FSolverVec3 DV1 = -State.InvMs[1] * Impulse;
766   Объявляет — const FSolverVec3 DW1 = ManifoldPoint.ContactNormalAngular1 * -ImpulseNormal;
767   Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
768   Вызывает Body1.ApplyVelocityDelta(DV1, DW1)
```

<a id="sym-1403267"></a>

## Chaos::Private::FPBDCollisionSolver::UpdateMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 772 · function

```
void Chaos::Private::FPBDCollisionSolver::UpdateMass()
```

AST · строки 772–833

```
774 Объявляет — const FConstraintSolverBody& Body0 = SolverBody0();
775 Объявляет — const FConstraintSolverBody& Body1 = SolverBody1();
777 Объявляет — FSolverReal InvM0, InvM1;
778 Объявляет — FSolverMatrix33 InvI0, InvI1;
779 Вызывает GetDynamicMassProperties(InvM0, InvI0, InvM1, InvI1)
781 Записывает в State.InvMs[0] значение InvM0
782 Записывает в State.InvMs[1] значение InvM1
784 Цикл — for (int32 PointIndex = 0; PointIndex < NumManifoldPoints(); ++PointIndex)
786   Объявляет — FPBDCollisionSolverManifoldPoint& ManifoldPoint = State.ManifoldPoints[PointIndex];
788   Объявляет — FSolverReal ContactMassInvNormal = FSolverReal(0);
789   Объявляет — FSolverReal ContactMassInvTangentU = FSolverReal(0);
790   Объявляет — FSolverReal ContactMassInvTangentV = FSolverReal(0);
800   Если (IsDynamic(0))
802     Объявляет — const FSolverVec3& R0xN = ManifoldPoint.ContactRxNormal0;
803     Объявляет — const FSolverVec3& R0xU = ManifoldPoint.ContactRxTangentU0;
804     Объявляет — const FSolverVec3& R0xV = ManifoldPoint.ContactRxTangentV0;
806     Записывает в ManifoldPoint.ContactNormalAngular0 значение InvI0 * R0xN
807     Записывает в ManifoldPoint.ContactTangentUAngular0 значение InvI0 * R0xU
808     Записывает в ManifoldPoint.ContactTangentVAngular0 значение InvI0 * R0xV
810     Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R0xN, ManifoldPoint.ContactNormalAngular0) + InvM0
811     Обновляет ContactMassInvTangentU операцией += с FSolverVec3::DotProduct(R0xU, ManifoldPoint.ContactTangentUAngular0) + InvM0
812     Обновляет ContactMassInvTangentV операцией += с FSolverVec3::DotProduct(R0xV, ManifoldPoint.ContactTangentVAngular0) + InvM0
814   Если (IsDynamic(1))
816     Объявляет — const FSolverVec3& R1xN = ManifoldPoint.ContactRxNormal1;
817     Объявляет — const FSolverVec3& R1xU = ManifoldPoint.ContactRxTangentU1;
818     Объявляет — const FSolverVec3& R1xV = ManifoldPoint.ContactRxTangentV1;
820     Записывает в ManifoldPoint.ContactNormalAngular1 значение InvI1 * R1xN
821     Записывает в ManifoldPoint.ContactTangentUAngular1 значение InvI1 * R1xU
822     Записывает в ManifoldPoint.ContactTangentVAngular1 значение InvI1 * R1xV
824     Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R1xN, ManifoldPoint.ContactNormalAngular1) + InvM1
825     Обновляет ContactMassInvTangentU операцией += с FSolverVec3::DotProduct(R1xU, ManifoldPoint.ContactTangentUAngular1) + InvM1
826     Обновляет ContactMassInvTangentV операцией += с FSolverVec3::DotProduct(R1xV, ManifoldPoint.ContactTangentVAngular1) + InvM1
829   Записывает в ManifoldPoint.ContactMassNormal значение (ContactMassInvNormal > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvNormal : FSolverReal(0)
830   Записывает в ManifoldPoint.ContactMassTangentU значение (ContactMassInvTangentU > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvTangentU : FSolverReal(0)
831   Записывает в ManifoldPoint.ContactMassTangentV значение (ContactMassInvTangentV > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvTangentV : FSolverReal(0)
```

<a id="sym-1403268"></a>

## Chaos::Private::FPBDCollisionSolver::UpdateMassNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 835 · function

```
void Chaos::Private::FPBDCollisionSolver::UpdateMassNormal()
```

AST · строки 835–866

```
837 Объявляет — const FConstraintSolverBody& Body0 = SolverBody0();
838 Объявляет — const FConstraintSolverBody& Body1 = SolverBody1();
840 Объявляет — FSolverReal InvM0, InvM1;
841 Объявляет — FSolverMatrix33 InvI0, InvI1;
842 Вызывает GetDynamicMassProperties(InvM0, InvI0, InvM1, InvI1)
844 Записывает в State.InvMs[0] значение InvM0
845 Записывает в State.InvMs[1] значение InvM1
847 Цикл — for (int32 PointIndex = 0; PointIndex < NumManifoldPoints(); ++PointIndex)
849   Объявляет — FPBDCollisionSolverManifoldPoint& ManifoldPoint = State.ManifoldPoints[PointIndex];
851   Объявляет — FSolverReal ContactMassInvNormal = FSolverReal(0);
852   Если (IsDynamic(0))
854     Объявляет — const FSolverVec3& R0xN = ManifoldPoint.ContactRxNormal0;
855     Записывает в ManifoldPoint.ContactNormalAngular0 значение InvI0 * R0xN
856     Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R0xN, ManifoldPoint.ContactNormalAngular0) + InvM0
858   Если (IsDynamic(1))
860     Объявляет — const FSolverVec3& R1xN = ManifoldPoint.ContactRxNormal1;
861     Записывает в ManifoldPoint.ContactNormalAngular1 значение InvI1 * R1xN
862     Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R1xN, ManifoldPoint.ContactNormalAngular1) + InvM1
864   Записывает в ManifoldPoint.ContactMassNormal значение (ContactMassInvNormal > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvNormal : FSolverReal(0)
```

<a id="sym-1403269"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactPositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 868 · function

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactPositionCorrectionNormal(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,const FSolverReal MaxPushOut,FSolverReal & OutContactDeltaNormal) const
```

AST · строки 868–903

```
873 Объявляет — const FConstraintSolverBody& Body0 = SolverBody0();
874 Объявляет — const FConstraintSolverBody& Body1 = SolverBody1();
877 Объявляет — FSolverReal ContactDelta = 0;
878 Если (IsDynamic(0) && IsDynamic(1))
880   Обновляет ContactDelta операцией += с FSolverVec3::DotProduct(Body0.DP() - Body1.DP(), ManifoldPoint.ContactNormal)
881   Обновляет ContactDelta операцией += с FSolverVec3::DotProduct(Body0.DQ(), ManifoldPoint.ContactRxNormal0)
882   Обновляет ContactDelta операцией -= с FSolverVec3::DotProduct(Body1.DQ(), ManifoldPoint.ContactRxNormal1)
884 Иначе
884   Если (IsDynamic(0))
886     Обновляет ContactDelta операцией += с FSolverVec3::DotProduct(Body0.DQ(), ManifoldPoint.ContactRxNormal0)
887     Обновляет ContactDelta операцией += с FSolverVec3::DotProduct(Body0.DP(), ManifoldPoint.ContactNormal)
889   Иначе
889     Если (IsDynamic(1))
891       Обновляет ContactDelta операцией -= с FSolverVec3::DotProduct(Body1.DQ(), ManifoldPoint.ContactRxNormal1)
892       Обновляет ContactDelta операцией -= с FSolverVec3::DotProduct(Body1.DP(), ManifoldPoint.ContactNormal)
897 Если ((MaxPushOut > 0) && (ContactDelta < -MaxPushOut))
899   Записывает в ContactDelta значение -MaxPushOut
902 Записывает в OutContactDeltaNormal значение ContactDelta
```

<a id="sym-1403270"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactPositionErrorTangential

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 905 · function

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactPositionErrorTangential(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,FSolverReal & OutContactDeltaTangentU,FSolverReal & OutContactDeltaTangentV) const
```

AST · строки 905–945

```
910 Объявляет — const FConstraintSolverBody& Body0 = SolverBody0();
911 Объявляет — const FConstraintSolverBody& Body1 = SolverBody1();
914 Объявляет — FSolverReal ContactDeltaU = ManifoldPoint.ContactDeltaTangentU;
915 Объявляет — FSolverReal ContactDeltaV = ManifoldPoint.ContactDeltaTangentV;
916 Если (IsDynamic(0) && IsDynamic(1))
918   Обновляет ContactDeltaU операцией += с FSolverVec3::DotProduct(Body0.DP() - Body1.DP(), ManifoldPoint.ContactTangentU)
919   Обновляет ContactDeltaU операцией += с FSolverVec3::DotProduct(Body0.DQ(), ManifoldPoint.ContactRxTangentU0)
920   Обновляет ContactDeltaU операцией -= с FSolverVec3::DotProduct(Body1.DQ(), ManifoldPoint.ContactRxTangentU1)
922   Обновляет ContactDeltaV операцией += с FSolverVec3::DotProduct(Body0.DP() - Body1.DP(), ManifoldPoint.ContactTangentV)
923   Обновляет ContactDeltaV операцией += с FSolverVec3::DotProduct(Body0.DQ(), ManifoldPoint.ContactRxTangentV0)
924   Обновляет ContactDeltaV операцией -= с FSolverVec3::DotProduct(Body1.DQ(), ManifoldPoint.ContactRxTangentV1)
926 Иначе
926   Если (IsDynamic(0))
928     Обновляет ContactDeltaU операцией += с FSolverVec3::DotProduct(Body0.DP(), ManifoldPoint.ContactTangentU)
929     Обновляет ContactDeltaU операцией += с FSolverVec3::DotProduct(Body0.DQ(), ManifoldPoint.ContactRxTangentU0)
931     Обновляет ContactDeltaV операцией += с FSolverVec3::DotProduct(Body0.DP(), ManifoldPoint.ContactTangentV)
932     Обновляет ContactDeltaV операцией += с FSolverVec3::DotProduct(Body0.DQ(), ManifoldPoint.ContactRxTangentV0)
934   Иначе
934     Если (IsDynamic(1))
936       Обновляет ContactDeltaU операцией -= с FSolverVec3::DotProduct(Body1.DP(), ManifoldPoint.ContactTangentU)
937       Обновляет ContactDeltaU операцией -= с FSolverVec3::DotProduct(Body1.DQ(), ManifoldPoint.ContactRxTangentU1)
939       Обновляет ContactDeltaV операцией -= с FSolverVec3::DotProduct(Body1.DP(), ManifoldPoint.ContactTangentV)
940       Обновляет ContactDeltaV операцией -= с FSolverVec3::DotProduct(Body1.DQ(), ManifoldPoint.ContactRxTangentV1)
943 Записывает в OutContactDeltaTangentU значение ContactDeltaU
944 Записывает в OutContactDeltaTangentV значение ContactDeltaV
```

<a id="sym-1403271"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityError

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 947 · function

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityError(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,const FSolverReal DynamicFriction,const FSolverReal Dt,FSolverReal & OutContactVelocityDeltaNormal,FSolverReal & OutContactVelocityDeltaTangentU,FSolverReal & OutContactVelocityDeltaTangentV) const
```

AST · строки 947–978

```
955 Объявляет — const FConstraintSolverBody& Body0 = SolverBody0();
956 Объявляет — const FConstraintSolverBody& Body1 = SolverBody1();
958 Объявляет — FSolverReal ContactVelN = -ManifoldPoint.ContactTargetVelocityNormal;
959 Объявляет — FSolverReal ContactVelU = FSolverReal(0);
960 Объявляет — FSolverReal ContactVelV = FSolverReal(0);
963 Обновляет ContactVelN операцией += с FSolverVec3::DotProduct(Body0.V() - Body1.V(), ManifoldPoint.ContactNormal)
964 Обновляет ContactVelN операцией += с FSolverVec3::DotProduct(Body0.W(), ManifoldPoint.ContactRxNormal0)
965 Обновляет ContactVelN операцией -= с FSolverVec3::DotProduct(Body1.W(), ManifoldPoint.ContactRxNormal1)
967 Обновляет ContactVelU операцией += с FSolverVec3::DotProduct(Body0.V() - Body1.V(), ManifoldPoint.ContactTangentU)
968 Обновляет ContactVelU операцией += с FSolverVec3::DotProduct(Body0.W(), ManifoldPoint.ContactRxTangentU0)
969 Обновляет ContactVelU операцией -= с FSolverVec3::DotProduct(Body1.W(), ManifoldPoint.ContactRxTangentU1)
971 Обновляет ContactVelV операцией += с FSolverVec3::DotProduct(Body0.V() - Body1.V(), ManifoldPoint.ContactTangentV)
972 Обновляет ContactVelV операцией += с FSolverVec3::DotProduct(Body0.W(), ManifoldPoint.ContactRxTangentV0)
973 Обновляет ContactVelV операцией -= с FSolverVec3::DotProduct(Body1.W(), ManifoldPoint.ContactRxTangentV1)
975 Записывает в OutContactVelocityDeltaNormal значение ContactVelN
976 Записывает в OutContactVelocityDeltaTangentU значение ContactVelU
977 Записывает в OutContactVelocityDeltaTangentV значение ContactVelV
```

<a id="sym-1403272"></a>

## Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityErrorNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 980 · function

```
void Chaos::Private::FPBDCollisionSolver::CalculateContactVelocityErrorNormal(const FPBDCollisionSolverManifoldPoint & ManifoldPoint,FSolverReal & OutContactVelocityDeltaNormal) const
```

AST · строки 980–993

```
984 Объявляет — const FConstraintSolverBody& Body0 = SolverBody0();
985 Объявляет — const FConstraintSolverBody& Body1 = SolverBody1();
987 Объявляет — FSolverReal ContactVelN = -ManifoldPoint.ContactTargetVelocityNormal;
988 Обновляет ContactVelN операцией += с FSolverVec3::DotProduct(Body0.V() - Body1.V(), ManifoldPoint.ContactNormal)
989 Обновляет ContactVelN операцией += с FSolverVec3::DotProduct(Body0.W(), ManifoldPoint.ContactRxNormal0)
990 Обновляет ContactVelN операцией -= с FSolverVec3::DotProduct(Body1.W(), ManifoldPoint.ContactRxNormal1)
992 Записывает в OutContactVelocityDeltaNormal значение ContactVelN
```

<a id="sym-1403273"></a>

## Chaos::Private::FPBDCollisionSolver::ShouldSolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 995 · function

```
bool Chaos::Private::FPBDCollisionSolver::ShouldSolveVelocity(const FPBDCollisionSolverManifoldPoint & ManifoldPoint) const
```

AST · строки 995–1000

```
999 Возвращает (ManifoldPoint.NetPushOutNormal > FSolverReal(0)) || (ManifoldPoint.NetSoftPushOutNormal > FSolverReal(0)) || (ManifoldPoint.ContactDeltaNormal < State.SoftPhi)
```

<a id="sym-1403274"></a>

## Chaos::Private::FPBDCollisionSolver::InitManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 1002 · function

```
void Chaos::Private::FPBDCollisionSolver::InitManifoldPoint(const int32 PointIndex,const FSolverReal Dt,const FSolverVec3 & InRelativeContactPosition0,const FSolverVec3 & InRelativeContactPosition1,const FSolverVec3 & InWorldContactNormal,const FSolverVec3 & InWorldContactTangentU,const FSolverVec3 & InWorldContactTangentV,const FSolverReal InWorldContactDeltaNormal,const FSolverReal InWorldContactDeltaTangentU,const FSolverReal InWorldContactDeltaTangentV,const FSolverReal InWorldContactVelocityTargetNormal,const FSolverReal InSplitImpulseAlpha,const bool bDisablePositionSolve,const bool bDisableVelocitySolve,const bool bDisableFriction)
```

AST · строки 1002–1060

```
1020 Вызывает check(State.ManifoldPoints != nullptr)
1021 Вызывает check(PointIndex >= 0)
1022 Вызывает check(PointIndex < State.NumManifoldPoints)
1023 Вызывает check(InSplitImpulseAlpha >= 0.0f)
1024 Вызывает check(InSplitImpulseAlpha <= 1.0f)
1026 Объявляет — FPBDCollisionSolverManifoldPoint& ManifoldPoint = State.ManifoldPoints[PointIndex];
1028 Записывает в ManifoldPoint.RelativeContactPoints[0] значение InRelativeContactPosition0
1029 Записывает в ManifoldPoint.RelativeContactPoints[1] значение InRelativeContactPosition1
1031 Записывает в ManifoldPoint.ContactNormal значение InWorldContactNormal
1032 Записывает в ManifoldPoint.ContactTangentU значение InWorldContactTangentU
1033 Записывает в ManifoldPoint.ContactTangentV значение InWorldContactTangentV
1034 Записывает в ManifoldPoint.ContactDeltaNormal значение InWorldContactDeltaNormal
1035 Записывает в ManifoldPoint.ContactDeltaTangentU значение InWorldContactDeltaTangentU
1036 Записывает в ManifoldPoint.ContactDeltaTangentV значение InWorldContactDeltaTangentV
1037 Записывает в ManifoldPoint.ContactTargetVelocityNormal значение InWorldContactVelocityTargetNormal
1038 Записывает в ManifoldPoint.SplitImpulseAlpha значение InSplitImpulseAlpha
1040 Записывает в ManifoldPoint.ContactRxNormal0 значение FSolverVec3::CrossProduct(InRelativeContactPosition0, InWorldContactNormal)
1041 Записывает в ManifoldPoint.ContactRxTangentU0 значение FSolverVec3::CrossProduct(InRelativeContactPosition0, InWorldContactTangentU)
1042 Записывает в ManifoldPoint.ContactRxTangentV0 значение FSolverVec3::CrossProduct(InRelativeContactPosition0, InWorldContactTangentV)
1043 Записывает в ManifoldPoint.ContactRxNormal1 значение FSolverVec3::CrossProduct(InRelativeContactPosition1, InWorldContactNormal)
1044 Записывает в ManifoldPoint.ContactRxTangentU1 значение FSolverVec3::CrossProduct(InRelativeContactPosition1, InWorldContactTangentU)
1045 Записывает в ManifoldPoint.ContactRxTangentV1 значение FSolverVec3::CrossProduct(InRelativeContactPosition1, InWorldContactTangentV)
1047 Записывает в ManifoldPoint.NetPushOutNormal значение FSolverReal(0)
1048 Записывает в ManifoldPoint.NetPushOutTangentU значение FSolverReal(0)
1049 Записывает в ManifoldPoint.NetPushOutTangentV значение FSolverReal(0)
1050 Записывает в ManifoldPoint.NetImpulseNormal значение FSolverReal(0)
1051 Записывает в ManifoldPoint.NetImpulseTangentU значение FSolverReal(0)
1052 Записывает в ManifoldPoint.NetImpulseTangentV значение FSolverReal(0)
1053 Записывает в ManifoldPoint.NetSoftPushOutNormal значение FSolverReal(0)
1054 Записывает в ManifoldPoint.StaticFrictionRatio значение FSolverReal(0)
1056 Записывает в ManifoldPoint.Flags.Bits значение 0
1057 Записывает в ManifoldPoint.Flags.bDisablePositionSolve значение bDisablePositionSolve
1058 Записывает в ManifoldPoint.Flags.bDisableVelocitySolve значение bDisableVelocitySolve
1059 Записывает в ManifoldPoint.Flags.bDisableFriction значение bDisableFriction
```

<a id="sym-1403275"></a>

## Chaos::Private::FPBDCollisionSolver::FinalizeManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 1062 · function

```
void Chaos::Private::FPBDCollisionSolver::FinalizeManifold()
```

Передаёт управление UpdateMass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1062–1065

```
1064 Вызывает UpdateMass()
```

<a id="sym-1403276"></a>

## Chaos::Private::FPBDCollisionSolver::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 1067 · function

```
void Chaos::Private::FPBDCollisionSolver::SolvePositionWithFriction(const FSolverReal Dt,const FSolverReal MaxPushOut)
```

AST · строки 1067–1111

```
1072 Вызывает SolvePositionNoFriction(Dt, MaxPushOut)
1075 Объявляет — const FSolverReal FrictionStiffness = State.Stiffness * CVars::Chaos_PBDCollisionSolver_Position_StaticFrictionStiffness;
1076 Если (FrictionStiffness > 0)
1078   Цикл — for (int32 PointIndex = 0; PointIndex < NumManifoldPoints(); ++PointIndex)
1080     Объявляет — FPBDCollisionSolverManifoldPoint& SolverManifoldPoint = State.ManifoldPoints[PointIndex];
1081     Объявляет — const bool bFrictionSolveDisabled = !!SolverManifoldPoint.Flags.bDisableFriction || !!SolverManifoldPoint.Flags.bDisablePositionSolve;
1082     Если (bFrictionSolveDisabled)
1084       Переходит к следующей итерации — continue;
1087     Объявляет — const FSolverReal TotalPushOutNormal = SolverManifoldPoint.NetPushOutNormal + SolverManifoldPoint.NetSoftPushOutNormal;
1091     Объявляет — const FSolverReal FrictionMaxPushOut = FMath::Max(State.MinMaxFrictionPushout, TotalPushOutNormal);
1093     Объявляет — const bool bApplyFriction = (FrictionMaxPushOut > 0) || (SolverManifoldPoint.NetPushOutTangentU != 0) || (SolverManifoldPoint.NetPushOutTangentV != 0);
1095     Если (bApplyFriction)
1097       Объявляет — FSolverReal ContactDeltaTangentU, ContactDeltaTangentV;
1098       Вызывает CalculateContactPositionErrorTangential(SolverManifoldPoint, ContactDeltaTangentU, ContactDeltaTangentV)
1100       Вызывает ApplyPositionCorrectionTangential( FrictionStiffness, State.StaticFriction, State.DynamicFriction, FrictionMaxPushOut, ContactDeltaTangentU, ContactDeltaTangentV, SolverManifoldPoint)
```

<a id="sym-1403277"></a>

## Chaos::Private::FPBDCollisionSolver::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 1113 · function

```
void Chaos::Private::FPBDCollisionSolver::SolvePositionNoFriction(const FSolverReal Dt,const FSolverReal MaxPushOut)
```

AST · строки 1113–1145

```
1118 Цикл — for (int32 PointIndex = 0; PointIndex < NumManifoldPoints(); ++PointIndex)
1120   Объявляет — FPBDCollisionSolverManifoldPoint& SolverManifoldPoint = State.ManifoldPoints[PointIndex];
1121   Если (!!SolverManifoldPoint.Flags.bDisablePositionSolve)
1123     Переходит к следующей итерации — continue;
1126   Объявляет — FSolverReal ContactCorrectionNormal;
1127   Вызывает CalculateContactPositionCorrectionNormal(SolverManifoldPoint, MaxPushOut, ContactCorrectionNormal)
1130   Объявляет — const FSolverReal HardContactErrorNormal = SolverManifoldPoint.ContactDeltaNormal + ContactCorrectionNormal - State.SoftPhi;
1132   Объявляет — const bool bProcessManifoldPoint = (HardContactErrorNormal < FSolverReal(0)) || (SolverManifoldPoint.NetPushOutNormal > FSolverReal(UE_SMALL_NUMBER));
1133   Если (bProcessManifoldPoint)
1135     Вызывает ApplyPositionCorrectionNormal( State.Stiffness, HardContactErrorNormal, SolverManifoldPoint)
```

<a id="sym-1403278"></a>

## Chaos::Private::FPBDCollisionSolver::SolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolver.h, строка 1151 · function

```
void Chaos::Private::FPBDCollisionSolver::SolveVelocity(const FSolverReal Dt,const bool bApplyDynamicFriction)
```

AST · строки 1151–1238

```
1158 Объявляет — const bool bSolveAverageContact = (NumManifoldPoints() > 1) && CVars::bChaos_PBDCollisionSolver_Velocity_AveragePointEnabled;
1159 Если (bSolveAverageContact)
1161   Вызывает SolveVelocityAverage(Dt)
1164 Объявляет — const FSolverReal DynamicFriction = (bApplyDynamicFriction && (Dt > 0) && CVars::bChaos_PBDCollisionSolver_Velocity_FrictionEnabled) ? State.VelocityFriction : FSolverReal(0);
1166 Цикл — for (int32 PointIndex = 0; PointIndex < NumManifoldPoints(); ++PointIndex)
1168   Объявляет — FPBDCollisionSolverManifoldPoint& SolverManifoldPoint = State.ManifoldPoints[PointIndex];
1169   Если (!!SolverManifoldPoint.Flags.bDisableVelocitySolve)
1171     Переходит к следующей итерации — continue;
1178   Объявляет — const bool bShouldSolveNormalVelocity = (SolverManifoldPoint.NetPushOutNormal > FSolverReal(0)) || !!SolverManifoldPoint.Flags.bDisablePositionSolve || ((SolverManifoldPoint.SplitImpulseAlpha > 0) && (SolverManifoldPoint.ContactDeltaNormal < 0.0f));
1185   Объявляет — const bool bShouldSolveTangentVelocity = (DynamicFriction > 0) && ( bShouldSolveNormalVelocity || (SolverManifoldPoint.ContactDeltaNormal < State.SoftPhi) || (SolverManifoldPoint.NetSoftPushOutNormal > FSolverReal(0)) ) && !SolverManifoldPoint.Flags.bDisableFriction;
1194   Если (bShouldSolveNormalVelocity || bShouldSolveTangentVelocity)
1196     Объявляет — const FSolverReal MinImpulseNormal = FMath::Min(FSolverReal(0), -(SolverManifoldPoint.NetPushOutNormal + SolverManifoldPoint.NetSoftPushOutNormal) / Dt);
1199     Если (bShouldSolveTangentVelocity)
1201       Объявляет — FSolverReal ContactVelocityDeltaNormal, ContactVelocityDeltaTangentU, ContactVelocityDeltaTangentV;
1202       Вызывает CalculateContactVelocityError(SolverManifoldPoint, DynamicFriction, Dt, ContactVelocityDeltaNormal, ContactVelocityDeltaTangentU, ContactVelocityDeltaTangentV)
1205       Если (CVars::bChaos_PBDCollisionSolver_Use1DFriction)
1207         Записывает в ContactVelocityDeltaTangentV значение FSolverReal(0)
1210       Если (!bShouldSolveNormalVelocity)
1212         Записывает в ContactVelocityDeltaNormal значение 0
1215       Вызывает ApplyVelocityCorrection( State.Stiffness, Dt, DynamicFriction, ContactVelocityDeltaNormal, ContactVelocityDeltaTangentU, ContactVelocityDeltaTangentV, MinImpulseNormal, SolverManifoldPoint)
1225     Иначе
1225       Если (bShouldSolveNormalVelocity)
1227         Объявляет — FSolverReal ContactVelocityDeltaNormal;
1228         Вызывает CalculateContactVelocityErrorNormal(SolverManifoldPoint, ContactVelocityDeltaNormal)
1230         Вызывает ApplyVelocityCorrectionNormal( State.Stiffness, ContactVelocityDeltaNormal, MinImpulseNormal, SolverManifoldPoint)
```

<a id="sym-1403279"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 51 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::Reset()
```

Передаёт управление ManifoldPoints.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает ManifoldPoints.Reset()
```

<a id="sym-1403280"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::NumManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 56 · function

```
int32 Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::NumManifoldPoints() const
```

Возвращает результат ManifoldPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает ManifoldPoints.Num()
```

<a id="sym-1403281"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::AddManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 61 · function

```
int32 Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::AddManifoldPoint()
```

Возвращает результат ManifoldPoints.AddUninitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ManifoldPoints.AddUninitialized()
```

<a id="sym-1403282"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SetWorldContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 66 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SetWorldContact(const int32 ManifoldPointIndex,const FSolverVec3 & InRelativeContactPosition0,const FSolverVec3 & InRelativeContactPosition1,const FSolverVec3 & InWorldContactNormal,const FSolverVec3 & InWorldContactTangentU,const FSolverVec3 & InWorldContactTangentV,const FSolverReal InWorldContactDeltaNormal,const FSolverReal InWorldContactDeltaTangentU,const FSolverReal InWorldContactDeltaTangentV,const FSolverReal InWorldContactVelocityTargetNormal)
```

AST · строки 66–87

```
78 Записывает в ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0 значение InRelativeContactPosition0
79 Записывает в ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1 значение InRelativeContactPosition1
80 Записывает в ManifoldPoints[ManifoldPointIndex].ContactNormal значение InWorldContactNormal
81 Записывает в ManifoldPoints[ManifoldPointIndex].ContactTangentU значение InWorldContactTangentU
82 Записывает в ManifoldPoints[ManifoldPointIndex].ContactTangentV значение InWorldContactTangentV
83 Записывает в ManifoldPoints[ManifoldPointIndex].ContactDeltaNormal значение InWorldContactDeltaNormal
84 Записывает в ManifoldPoints[ManifoldPointIndex].ContactDeltaTangentU значение InWorldContactDeltaTangentU
85 Записывает в ManifoldPoints[ManifoldPointIndex].ContactDeltaTangentV значение InWorldContactDeltaTangentV
86 Записывает в ManifoldPoints[ManifoldPointIndex].ContactTargetVelocityNormal значение InWorldContactVelocityTargetNormal
```

<a id="sym-1403283"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::InitContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 92 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::InitContact(const int32 ManifoldPointIndex,const FConstraintSolverBody & Body0,const FConstraintSolverBody & Body1)
```

AST · строки 92–106

```
97 Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutNormal значение FSolverReal(0)
98 Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU значение FSolverReal(0)
99 Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV значение FSolverReal(0)
100 Записывает в ManifoldPoints[ManifoldPointIndex].NetImpulseNormal значение FSolverReal(0)
101 Записывает в ManifoldPoints[ManifoldPointIndex].NetImpulseTangentU значение FSolverReal(0)
102 Записывает в ManifoldPoints[ManifoldPointIndex].NetImpulseTangentV значение FSolverReal(0)
103 Записывает в ManifoldPoints[ManifoldPointIndex].StaticFrictionRatio значение FSolverReal(0)
105 Вызывает UpdateMass(ManifoldPointIndex, Body0, Body1)
```

<a id="sym-1403284"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::UpdateMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 111 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::UpdateMass(const int32 ManifoldPointIndex,const FConstraintSolverBody & Body0,const FConstraintSolverBody & Body1)
```

AST · строки 111–156

```
116 Объявляет — FSolverReal ContactMassInvNormal = FSolverReal(0);
117 Объявляет — FSolverReal ContactMassInvTangentU = FSolverReal(0);
118 Объявляет — FSolverReal ContactMassInvTangentV = FSolverReal(0);
120 Если (Body0.IsDynamic())
122   Объявляет — const FSolverVec3 R0xN = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0, ManifoldPoints[ManifoldPointIndex].ContactNormal);
123   Объявляет — const FSolverVec3 R0xU = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0, ManifoldPoints[ManifoldPointIndex].ContactTangentU);
124   Объявляет — const FSolverVec3 R0xV = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0, ManifoldPoints[ManifoldPointIndex].ContactTangentV);
126   Объявляет — const FSolverMatrix33 InvI0 = Body0.InvI();
128   Записывает в ManifoldPoints[ManifoldPointIndex].ContactNormalAngular0 значение InvI0 * R0xN
129   Записывает в ManifoldPoints[ManifoldPointIndex].ContactTangentUAngular0 значение InvI0 * R0xU
130   Записывает в ManifoldPoints[ManifoldPointIndex].ContactTangentVAngular0 значение InvI0 * R0xV
132   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R0xN, ManifoldPoints[ManifoldPointIndex].ContactNormalAngular0) + Body0.InvM()
133   Обновляет ContactMassInvTangentU операцией += с FSolverVec3::DotProduct(R0xU, ManifoldPoints[ManifoldPointIndex].ContactTangentUAngular0) + Body0.InvM()
134   Обновляет ContactMassInvTangentV операцией += с FSolverVec3::DotProduct(R0xV, ManifoldPoints[ManifoldPointIndex].ContactTangentVAngular0) + Body0.InvM()
136 Если (Body1.IsDynamic())
138   Объявляет — const FSolverVec3 R1xN = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1, ManifoldPoints[ManifoldPointIndex].ContactNormal);
139   Объявляет — const FSolverVec3 R1xU = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1, ManifoldPoints[ManifoldPointIndex].ContactTangentU);
140   Объявляет — const FSolverVec3 R1xV = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1, ManifoldPoints[ManifoldPointIndex].ContactTangentV);
142   Объявляет — const FSolverMatrix33 InvI1 = Body1.InvI();
144   Записывает в ManifoldPoints[ManifoldPointIndex].ContactNormalAngular1 значение InvI1 * R1xN
145   Записывает в ManifoldPoints[ManifoldPointIndex].ContactTangentUAngular1 значение InvI1 * R1xU
146   Записывает в ManifoldPoints[ManifoldPointIndex].ContactTangentVAngular1 значение InvI1 * R1xV
148   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R1xN, ManifoldPoints[ManifoldPointIndex].ContactNormalAngular1) + Body1.InvM()
149   Обновляет ContactMassInvTangentU операцией += с FSolverVec3::DotProduct(R1xU, ManifoldPoints[ManifoldPointIndex].ContactTangentUAngular1) + Body1.InvM()
150   Обновляет ContactMassInvTangentV операцией += с FSolverVec3::DotProduct(R1xV, ManifoldPoints[ManifoldPointIndex].ContactTangentVAngular1) + Body1.InvM()
153 Записывает в ManifoldPoints[ManifoldPointIndex].ContactMassNormal значение (ContactMassInvNormal > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvNormal : FSolverReal(0)
154 Записывает в ManifoldPoints[ManifoldPointIndex].ContactMassTangentU значение (ContactMassInvTangentU > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvTangentU : FSolverReal(0)
155 Записывает в ManifoldPoints[ManifoldPointIndex].ContactMassTangentV значение (ContactMassInvTangentV > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvTangentV : FSolverReal(0)
```

<a id="sym-1403285"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::UpdateMassNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 162 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::UpdateMassNormal(const int32 ManifoldPointIndex,const FConstraintSolverBody & Body0,const FConstraintSolverBody & Body1)
```

AST · строки 162–183

```
167 Объявляет — FSolverReal ContactMassInvNormal = FSolverReal(0);
168 Если (Body0.IsDynamic())
170   Объявляет — const FSolverVec3 R0xN = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0, ManifoldPoints[ManifoldPointIndex].ContactNormal);
171   Объявляет — const FSolverMatrix33 InvI0 = Body0.InvI();
172   Записывает в ManifoldPoints[ManifoldPointIndex].ContactNormalAngular0 значение InvI0 * R0xN
173   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R0xN, ManifoldPoints[ManifoldPointIndex].ContactNormalAngular0) + Body0.InvM()
175 Если (Body1.IsDynamic())
177   Объявляет — const FSolverVec3 R1xN = FSolverVec3::CrossProduct(ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1, ManifoldPoints[ManifoldPointIndex].ContactNormal);
178   Объявляет — const FSolverMatrix33 InvI1 = Body1.InvI();
179   Записывает в ManifoldPoints[ManifoldPointIndex].ContactNormalAngular1 значение InvI1 * R1xN
180   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R1xN, ManifoldPoints[ManifoldPointIndex].ContactNormalAngular1) + Body1.InvM()
182 Записывает в ManifoldPoints[ManifoldPointIndex].ContactMassNormal значение (ContactMassInvNormal > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvNormal : FSolverReal(0)
```

<a id="sym-1403286"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::GetNetPushOut

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 185 · function

```
FSolverVec3 Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::GetNetPushOut(const int32 ManifoldPointIndex) const
```

AST · строки 185–190

```
187 Возвращает ManifoldPoints[ManifoldPointIndex].NetPushOutNormal* ManifoldPoints[ManifoldPointIndex].ContactNormal + ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU * ManifoldPoints[ManifoldPointIndex].ContactTangentU + ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV * ManifoldPoints[ManifoldPointIndex].ContactTangentV
```

<a id="sym-1403287"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::GetNetImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 192 · function

```
FSolverVec3 Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::GetNetImpulse(const int32 ManifoldPointIndex) const
```

AST · строки 192–197

```
194 Возвращает ManifoldPoints[ManifoldPointIndex].NetImpulseNormal* ManifoldPoints[ManifoldPointIndex].ContactNormal + ManifoldPoints[ManifoldPointIndex].NetImpulseTangentU * ManifoldPoints[ManifoldPointIndex].ContactTangentU + ManifoldPoints[ManifoldPointIndex].NetImpulseTangentV * ManifoldPoints[ManifoldPointIndex].ContactTangentV
```

<a id="sym-1403288"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::GetStaticFrictionRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 199 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::GetStaticFrictionRatio(const int32 ManifoldPointIndex) const
```

AST · строки 199–202

```
201 Возвращает ManifoldPoints[ManifoldPointIndex].StaticFrictionRatio
```

<a id="sym-1403289"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactPositionErrorNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 208 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactPositionErrorNormal(const int32 ManifoldPointIndex,const FConstraintSolverBody & Body0,const FConstraintSolverBody & Body1,const FSolverReal MaxPushOut,FSolverReal & OutContactDeltaNormal) const
```

AST · строки 208–227

```
216 Объявляет — const FSolverVec3 ContactDelta0 = Body0.DP() + FSolverVec3::CrossProduct(Body0.DQ(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0);
217 Объявляет — const FSolverVec3 ContactDelta1 = Body1.DP() + FSolverVec3::CrossProduct(Body1.DQ(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1);
218 Объявляет — const FSolverVec3 ContactDelta = ContactDelta0 - ContactDelta1;
219 Записывает в OutContactDeltaNormal значение ManifoldPoints[ManifoldPointIndex].ContactDeltaNormal + FSolverVec3::DotProduct(ContactDelta, ManifoldPoints[ManifoldPointIndex].ContactNormal)
223 Если ((MaxPushOut > 0) && (OutContactDeltaNormal < -MaxPushOut))
225   Записывает в OutContactDeltaNormal значение -MaxPushOut
```

<a id="sym-1403290"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactPositionErrorTangential

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 229 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactPositionErrorTangential(const int32 ManifoldPointIndex,const FConstraintSolverBody & Body0,const FConstraintSolverBody & Body1,FSolverReal & OutContactDeltaTangentU,FSolverReal & OutContactDeltaTangentV) const
```

AST · строки 229–242

```
237 Объявляет — const FSolverVec3 ContactDelta0 = Body0.DP() + FSolverVec3::CrossProduct(Body0.DQ(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0);
238 Объявляет — const FSolverVec3 ContactDelta1 = Body1.DP() + FSolverVec3::CrossProduct(Body1.DQ(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1);
239 Объявляет — const FSolverVec3 ContactDelta = ContactDelta0 - ContactDelta1;
240 Записывает в OutContactDeltaTangentU значение ManifoldPoints[ManifoldPointIndex].ContactDeltaTangentU + FSolverVec3::DotProduct(ContactDelta, ManifoldPoints[ManifoldPointIndex].ContactTangentU)
241 Записывает в OutContactDeltaTangentV значение ManifoldPoints[ManifoldPointIndex].ContactDeltaTangentV + FSolverVec3::DotProduct(ContactDelta, ManifoldPoints[ManifoldPointIndex].ContactTangentV)
```

<a id="sym-1403291"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculatePositionCorrectionNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 244 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculatePositionCorrectionNormal(const int32 ManifoldPointIndex,const FSolverReal Stiffness,FSolverReal ContactDeltaNormal,FConstraintSolverBody & Body0,FConstraintSolverBody & Body1,FSolverVec3 & InOutDX0,FSolverVec3 & InOutDR0,FSolverVec3 & InOutDX1,FSolverVec3 & InOutDR1)
```

AST · строки 244–280

```
255 Объявляет — FSolverReal PushOutNormal = -Stiffness * ContactDeltaNormal * ManifoldPoints[ManifoldPointIndex].ContactMassNormal;
259 Если ((ManifoldPoints[ManifoldPointIndex].NetPushOutNormal + PushOutNormal) > FSolverReal(0))
261   Обновляет ManifoldPoints[ManifoldPointIndex].NetPushOutNormal операцией += с PushOutNormal
263 Иначе
265   Записывает в PushOutNormal значение -ManifoldPoints[ManifoldPointIndex].NetPushOutNormal
266   Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutNormal значение 0
270 Если (Body0.IsDynamic())
272   Обновляет InOutDX0 операцией += с (Body0.InvM() * PushOutNormal) * ManifoldPoints[ManifoldPointIndex].ContactNormal
273   Обновляет InOutDR0 операцией += с ManifoldPoints[ManifoldPointIndex].ContactNormalAngular0 * PushOutNormal
275 Если (Body1.IsDynamic())
277   Обновляет InOutDX1 операцией -= с (Body1.InvM() * PushOutNormal) * ManifoldPoints[ManifoldPointIndex].ContactNormal
278   Обновляет InOutDR1 операцией -= с ManifoldPoints[ManifoldPointIndex].ContactNormalAngular1 * PushOutNormal
```

<a id="sym-1403292"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::ApplyFrictionCone

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 282 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::ApplyFrictionCone(const int32 ManifoldPointIndex,const FSolverReal StaticFriction,const FSolverReal DynamicFriction,const FSolverReal MaxFrictionPushOut,FSolverReal & InOutPushOutTangentU,FSolverReal & InOutPushOutTangentV)
```

AST · строки 282–322

```
291 Записывает в ManifoldPoints[ManifoldPointIndex].StaticFrictionRatio значение FSolverReal(1)
293 Если (MaxFrictionPushOut < FSolverReal(UE_KINDA_SMALL_NUMBER))
298   Записывает в InOutPushOutTangentU значение -(ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU - InOutPushOutTangentU)
299   Записывает в InOutPushOutTangentV значение -(ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV - InOutPushOutTangentV)
300   Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU значение FSolverReal(0)
301   Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV значение FSolverReal(0)
302   Записывает в ManifoldPoints[ManifoldPointIndex].StaticFrictionRatio значение FSolverReal(0)
304 Иначе
307   Объявляет — const FSolverReal MaxStaticPushOutTangentSq = FMath::Square(StaticFriction * MaxFrictionPushOut);
308   Объявляет — const FSolverReal NetPushOutTangentSq = FMath::Square(ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU) + FMath::Square(ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV);
309   Если (NetPushOutTangentSq > MaxStaticPushOutTangentSq)
311     Объявляет — const FSolverReal MaxDynamicPushOutTangent = DynamicFriction * MaxFrictionPushOut;
312     Объявляет — const FSolverReal FrictionMultiplier = MaxDynamicPushOutTangent * FMath::InvSqrt(NetPushOutTangentSq);
313     Объявляет — const FSolverReal NetPushOutTangentU = FrictionMultiplier * ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU;
314     Объявляет — const FSolverReal NetPushOutTangentV = FrictionMultiplier * ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV;
315     Записывает в InOutPushOutTangentU значение NetPushOutTangentU - (ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU - InOutPushOutTangentU)
316     Записывает в InOutPushOutTangentV значение NetPushOutTangentV - (ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV - InOutPushOutTangentV)
317     Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU значение NetPushOutTangentU
318     Записывает в ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV значение NetPushOutTangentV
319     Записывает в ManifoldPoints[ManifoldPointIndex].StaticFrictionRatio значение FrictionMultiplier
```

<a id="sym-1403293"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 324 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SolvePositionNoFriction(const FSolverReal Stiffness,const FSolverReal MaxPushOut,FConstraintSolverBody & Body0,FConstraintSolverBody & Body1)
```

AST · строки 324–364

```
331 Объявляет — FSolverVec3 DX0 = FSolverVec3(0);
332 Объявляет — FSolverVec3 DX1 = FSolverVec3(0);
333 Объявляет — FSolverVec3 DR0 = FSolverVec3(0);
334 Объявляет — FSolverVec3 DR1 = FSolverVec3(0);
336 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < NumManifoldPoints(); ++ManifoldPointIndex)
338   Объявляет — FSolverReal ContactDeltaNormal;
339   Вызывает CalculateContactPositionErrorNormal(ManifoldPointIndex, Body0.SolverBody(), Body1.SolverBody(), MaxPushOut, ContactDeltaNormal)
341   Объявляет — const bool bProcessManifoldPoint = (ContactDeltaNormal < FSolverReal(0)) || (ManifoldPoints[ManifoldPointIndex].NetPushOutNormal > FSolverReal(UE_SMALL_NUMBER));
342   Если (bProcessManifoldPoint)
344     Вызывает CalculatePositionCorrectionNormal( ManifoldPointIndex, Stiffness, ContactDeltaNormal, Body0, Body1, DX0, DR0, DX1, DR1)
354 Если (Body0.IsDynamic())
356   Вызывает Body0.ApplyPositionDelta(DX0)
357   Вызывает Body0.ApplyRotationDelta(DR0)
359 Если (Body1.IsDynamic())
361   Вызывает Body1.ApplyPositionDelta(DX1)
362   Вызывает Body1.ApplyRotationDelta(DR1)
```

<a id="sym-1403294"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 366 · function

```
bool Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SolvePositionWithFriction(const FSolverReal Stiffness,const FSolverReal Dt,const FSolverReal StaticFriction,const FSolverReal DynamicFriction,const FSolverReal MaxPushOut,FConstraintSolverBody & Body0,FConstraintSolverBody & Body1)
```

AST · строки 366–474

```
376 Объявляет — bool bApplyFriction[MaxManifoldPoints] = { false, };
377 Объявляет — int32 NumFrictionContacts = 0;
378 Объявляет — FSolverReal TotalPushOutNormal = FSolverReal(0);
380 Объявляет — FSolverVec3 DX0 = FSolverVec3(0);
381 Объявляет — FSolverVec3 DX1 = FSolverVec3(0);
382 Объявляет — FSolverVec3 DR0 = FSolverVec3(0);
383 Объявляет — FSolverVec3 DR1 = FSolverVec3(0);
386 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < NumManifoldPoints(); ++ManifoldPointIndex)
388   Объявляет — FSolverReal ContactDeltaNormal;
389   Вызывает CalculateContactPositionErrorNormal(ManifoldPointIndex, Body0.SolverBody(), Body1.SolverBody(), MaxPushOut, ContactDeltaNormal)
392   Объявляет — const bool bProcessManifoldPoint = (ContactDeltaNormal < FSolverReal(0)) || (ManifoldPoints[ManifoldPointIndex].NetPushOutNormal > FSolverReal(UE_SMALL_NUMBER));
393   Если (bProcessManifoldPoint)
395     Вызывает CalculatePositionCorrectionNormal( ManifoldPointIndex, Stiffness, ContactDeltaNormal, Body0, Body1, DX0, DR0, DX1, DR1)
403     Обновляет TotalPushOutNormal операцией += с ManifoldPoints[ManifoldPointIndex].NetPushOutNormal
408   Если ((ManifoldPoints[ManifoldPointIndex].NetPushOutNormal != 0) || (ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU != 0) || (ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV != 0))
410     Записывает в bApplyFriction[ManifoldPointIndex] значение true
411     Операция — ++NumFrictionContacts
416 Если (NumFrictionContacts > 0)
421   Объявляет — const FSolverReal FrictionMaxPushOut = TotalPushOutNormal / FSolverReal(NumFrictionContacts);
422   Объявляет — const FSolverReal FrictionStiffness = Stiffness * CVars::Chaos_PBDCollisionSolver_Position_StaticFrictionStiffness;
424   Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < NumManifoldPoints(); ++ManifoldPointIndex)
426     Если (bApplyFriction[ManifoldPointIndex])
428       Объявляет — FSolverReal ContactDeltaTangentU, ContactDeltaTangentV;
429       Вызывает CalculateContactPositionErrorTangential(ManifoldPointIndex, Body0.SolverBody(), Body1.SolverBody(), ContactDeltaTangentU, ContactDeltaTangentV)
432       Объявляет — FSolverReal PushOutTangentU = -Stiffness * ManifoldPoints[ManifoldPointIndex].ContactMassTangentU * ContactDeltaTangentU;
433       Объявляет — FSolverReal PushOutTangentV = -Stiffness * ManifoldPoints[ManifoldPointIndex].ContactMassTangentV * ContactDeltaTangentV;
435       Обновляет ManifoldPoints[ManifoldPointIndex].NetPushOutTangentU операцией += с PushOutTangentU
436       Обновляет ManifoldPoints[ManifoldPointIndex].NetPushOutTangentV операцией += с PushOutTangentV
438       Вызывает ApplyFrictionCone( ManifoldPointIndex, StaticFriction, DynamicFriction, FrictionMaxPushOut, PushOutTangentU, // InOut PushOutTangentV)
447       Объявляет — const FSolverVec3 PushOut = PushOutTangentU * ManifoldPoints[ManifoldPointIndex].ContactTangentU + PushOutTangentV * ManifoldPoints[ManifoldPointIndex].ContactTangentV;
448       Если (Body0.IsDynamic())
450         Обновляет DX0 операцией += с Body0.InvM() * PushOut
451         Обновляет DR0 операцией += с ManifoldPoints[ManifoldPointIndex].ContactTangentUAngular0 * PushOutTangentU + ManifoldPoints[ManifoldPointIndex].ContactTangentVAngular0 * PushOutTangentV
453       Если (Body1.IsDynamic())
455         Обновляет DX1 операцией -= с Body1.InvM() * PushOut
456         Обновляет DR1 операцией -= с ManifoldPoints[ManifoldPointIndex].ContactTangentUAngular1 * PushOutTangentU + ManifoldPoints[ManifoldPointIndex].ContactTangentVAngular1 * PushOutTangentV
461   Если (Body0.IsDynamic())
463     Вызывает Body0.ApplyPositionDelta(DX0)
464     Вызывает Body0.ApplyRotationDelta(DR0)
466   Если (Body1.IsDynamic())
468     Вызывает Body1.ApplyPositionDelta(DX1)
469     Вызывает Body1.ApplyRotationDelta(DR1)
473 Возвращает false
```

<a id="sym-1403295"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactVelocityErrorNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 479 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactVelocityErrorNormal(const int32 ManifoldPointIndex,const FConstraintSolverBody & Body0,const FConstraintSolverBody & Body1,FSolverReal & OutContactVelocityDeltaNormal) const
```

AST · строки 479–492

```
485 Объявляет — const FSolverVec3 ContactVelocity0 = Body0.V() + FSolverVec3::CrossProduct(Body0.W(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0);
486 Объявляет — const FSolverVec3 ContactVelocity1 = Body1.V() + FSolverVec3::CrossProduct(Body1.W(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1);
487 Объявляет — const FSolverVec3 ContactVelocity = ContactVelocity0 - ContactVelocity1;
488 Объявляет — const FSolverReal ContactVelocityNormal = FSolverVec3::DotProduct(ContactVelocity, ManifoldPoints[ManifoldPointIndex].ContactNormal);
491 Записывает в OutContactVelocityDeltaNormal значение (ContactVelocityNormal - ManifoldPoints[ManifoldPointIndex].ContactTargetVelocityNormal)
```

<a id="sym-1403296"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactVelocityError

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 494 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::CalculateContactVelocityError(const int32 ManifoldPointIndex,const FConstraintSolverBody & Body0,const FConstraintSolverBody & Body1,const FSolverReal DynamicFriction,const FSolverReal Dt,FSolverReal & OutContactVelocityDeltaNormal,FSolverReal & OutContactVelocityDeltaTangent0,FSolverReal & OutContactVelocityDeltaTangent1) const
```

AST · строки 494–514

```
504 Объявляет — const FSolverVec3 ContactVelocity0 = Body0.V() + FSolverVec3::CrossProduct(Body0.W(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition0);
505 Объявляет — const FSolverVec3 ContactVelocity1 = Body1.V() + FSolverVec3::CrossProduct(Body1.W(), ManifoldPoints[ManifoldPointIndex].RelativeContactPosition1);
506 Объявляет — const FSolverVec3 ContactVelocity = ContactVelocity0 - ContactVelocity1;
507 Объявляет — const FSolverReal ContactVelocityNormal = FSolverVec3::DotProduct(ContactVelocity, ManifoldPoints[ManifoldPointIndex].ContactNormal);
508 Объявляет — const FSolverReal ContactVelocityTangent0 = FSolverVec3::DotProduct(ContactVelocity, ManifoldPoints[ManifoldPointIndex].ContactTangentU);
509 Объявляет — const FSolverReal ContactVelocityTangent1 = FSolverVec3::DotProduct(ContactVelocity, ManifoldPoints[ManifoldPointIndex].ContactTangentV);
511 Записывает в OutContactVelocityDeltaNormal значение (ContactVelocityNormal - ManifoldPoints[ManifoldPointIndex].ContactTargetVelocityNormal)
512 Записывает в OutContactVelocityDeltaTangent0 значение ContactVelocityTangent0
513 Записывает в OutContactVelocityDeltaTangent1 значение ContactVelocityTangent1
```

<a id="sym-1403297"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 517 · function

```
void Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::SolveVelocity(const FSolverReal Stiffness,const FSolverReal Dt,const bool bApplyDynamicFriction,FConstraintSolverBody & Body0,FConstraintSolverBody & Body1)
```

AST · строки 517–570

```
524 Объявляет — FSolverVec3 DV0 = FSolverVec3(0);
525 Объявляет — FSolverVec3 DV1 = FSolverVec3(0);
526 Объявляет — FSolverVec3 DW0 = FSolverVec3(0);
527 Объявляет — FSolverVec3 DW1 = FSolverVec3(0);
529 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < NumManifoldPoints(); ++ManifoldPointIndex)
531   Если (ShouldSolveVelocity(ManifoldPointIndex))
533     Объявляет — const FSolverReal MinImpulseNormal = FMath::Min(FSolverReal(0), -ManifoldPoints[ManifoldPointIndex].NetPushOutNormal / Dt);
535     Объявляет — FSolverReal ContactVelocityDeltaNormal;
536     Вызывает CalculateContactVelocityErrorNormal(ManifoldPointIndex, Body0, Body1, ContactVelocityDeltaNormal)
538     Объявляет — FSolverReal ImpulseNormal = -(Stiffness * ManifoldPoints[ManifoldPointIndex].ContactMassNormal) * ContactVelocityDeltaNormal;
540     Объявляет — const FSolverReal NetImpulseNormal = ManifoldPoints[ManifoldPointIndex].NetImpulseNormal + ImpulseNormal;
541     Если (NetImpulseNormal < MinImpulseNormal)
543       Записывает в ImpulseNormal значение ImpulseNormal - NetImpulseNormal + MinImpulseNormal
546     Обновляет ManifoldPoints[ManifoldPointIndex].NetImpulseNormal операцией += с ImpulseNormal
548     Объявляет — FSolverVec3 Impulse = ImpulseNormal * ManifoldPoints[ManifoldPointIndex].ContactNormal;
549     Если (Body0.IsDynamic())
551       Обновляет DV0 операцией += с Body0.InvM() * Impulse
552       Обновляет DW0 операцией += с ManifoldPoints[ManifoldPointIndex].ContactNormalAngular0 * ImpulseNormal
554     Если (Body1.IsDynamic())
556       Обновляет DV1 операцией -= с Body1.InvM() * Impulse
557       Обновляет DW1 операцией -= с ManifoldPoints[ManifoldPointIndex].ContactNormalAngular1 * ImpulseNormal
562 Если (Body0.IsDynamic())
564   Вызывает Body0.ApplyVelocityDelta(DV0, DW0)
566 Если (Body1.IsDynamic())
568   Вызывает Body1.ApplyVelocityDelta(DV1, DW1)
```

<a id="sym-1403298"></a>

## Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::ShouldSolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 579 · function

```
bool Chaos::Private::FPBDCollisionSolverJacobiManifoldPoints::ShouldSolveVelocity(const int32 ManifoldPointIndex) const
```

AST · строки 579–583

```
582 Возвращает (ManifoldPoints[ManifoldPointIndex].NetPushOutNormal > FSolverReal(0)) || (ManifoldPoints[ManifoldPointIndex].ContactDeltaNormal < FSolverReal(0))
```

<a id="sym-1403299"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::MakeInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 657 · function

```
FPBDCollisionSolverJacobi Chaos::Private::FPBDCollisionSolverJacobi::MakeInitialized()
```

AST · строки 657–662

```
659 Объявляет — FPBDCollisionSolverJacobi Solver;
660 Вызывает Solver.State.Init()
661 Возвращает Solver
```

<a id="sym-1403300"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::MakeUninitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 665 · function

```
FPBDCollisionSolverJacobi Chaos::Private::FPBDCollisionSolverJacobi::MakeUninitialized()
```

Возвращает результат FPBDCollisionSolverJacobi без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает FPBDCollisionSolverJacobi()
```

<a id="sym-1403301"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::FPBDCollisionSolverJacobi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 671 · function

```
Chaos::Private::FPBDCollisionSolverJacobi::FPBDCollisionSolverJacobi()
```

AST · строки 671–671

```
671 Пустое тело функции.
```

<a id="sym-1403302"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 674 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::Reset()
```

AST · строки 674–679

```
676 Вызывает State.SolverBodies[0].Reset()
677 Вызывает State.SolverBodies[1].Reset()
678 Вызывает ResetManifold()
```

<a id="sym-1403303"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::ResetManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 681 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::ResetManifold()
```

Передаёт управление State.ManifoldPoints.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает State.ManifoldPoints.Reset()
```

<a id="sym-1403304"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::AddManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 686 · function

```
int32 Chaos::Private::FPBDCollisionSolverJacobi::AddManifoldPoint()
```

Возвращает результат State.ManifoldPoints.AddManifoldPoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает State.ManifoldPoints.AddManifoldPoint()
```

<a id="sym-1403305"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::StaticFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 691 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolverJacobi::StaticFriction() const
```

AST · строки 691–694

```
693 Возвращает State.StaticFriction
```

<a id="sym-1403306"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::DynamicFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 696 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolverJacobi::DynamicFriction() const
```

AST · строки 696–699

```
698 Возвращает State.DynamicFriction
```

<a id="sym-1403307"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::VelocityFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 701 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolverJacobi::VelocityFriction() const
```

AST · строки 701–704

```
703 Возвращает State.VelocityFriction
```

<a id="sym-1403308"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SetFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 706 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::SetFriction(const FSolverReal InStaticFriction,const FSolverReal InDynamicFriction,const FSolverReal InVelocityFriction)
```

AST · строки 706–711

```
708 Записывает в State.StaticFriction значение InStaticFriction
709 Записывает в State.DynamicFriction значение InDynamicFriction
710 Записывает в State.VelocityFriction значение InVelocityFriction
```

<a id="sym-1403309"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 713 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::SetStiffness(const FSolverReal InStiffness)
```

Выполняет присваивание State.Stiffness из InStiffness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 713–716

```
715 Записывает в State.Stiffness значение InStiffness
```

<a id="sym-1403310"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SetSolverBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 718 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::SetSolverBodies(FSolverBody & SolverBody0,FSolverBody & SolverBody1)
```

AST · строки 718–722

```
720 Вызывает State.SolverBodies[0].SetSolverBody(SolverBody0)
721 Вызывает State.SolverBodies[1].SetSolverBody(SolverBody1)
```

<a id="sym-1403311"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::NumManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 724 · function

```
int32 Chaos::Private::FPBDCollisionSolverJacobi::NumManifoldPoints() const
```

Возвращает результат State.ManifoldPoints.NumManifoldPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает State.ManifoldPoints.NumManifoldPoints()
```

<a id="sym-1403312"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::GetNetPushOut

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 729 · function

```
FSolverVec3 Chaos::Private::FPBDCollisionSolverJacobi::GetNetPushOut(const int32 ManifoldPointIndex) const
```

Возвращает результат State.ManifoldPoints.GetNetPushOut с аргументами ManifoldPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает State.ManifoldPoints.GetNetPushOut(ManifoldPointIndex)
```

<a id="sym-1403313"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::GetNetImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 734 · function

```
FSolverVec3 Chaos::Private::FPBDCollisionSolverJacobi::GetNetImpulse(const int32 ManifoldPointIndex) const
```

Возвращает результат State.ManifoldPoints.GetNetImpulse с аргументами ManifoldPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает State.ManifoldPoints.GetNetImpulse(ManifoldPointIndex)
```

<a id="sym-1403314"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::GetStaticFrictionRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 739 · function

```
FSolverReal Chaos::Private::FPBDCollisionSolverJacobi::GetStaticFrictionRatio(const int32 ManifoldPointIndex) const
```

Возвращает результат State.ManifoldPoints.GetStaticFrictionRatio с аргументами ManifoldPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает State.ManifoldPoints.GetStaticFrictionRatio(ManifoldPointIndex)
```

<a id="sym-1403315"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SetManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 747 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::SetManifoldPoint(const int32 ManifoldPointIndex,const FSolverVec3 & InRelativeContactPosition0,const FSolverVec3 & InRelativeContactPosition1,const FSolverVec3 & InWorldContactNormal,const FSolverVec3 & InWorldContactTangentU,const FSolverVec3 & InWorldContactTangentV,const FSolverReal InWorldContactDeltaNormal,const FSolverReal InWorldContactDeltaTangentU,const FSolverReal InWorldContactDeltaTangentV,const FSolverReal InWorldContactVelocityTargetNormal)
```

AST · строки 747–772

```
759 Вызывает InitManifoldPoint( ManifoldPointIndex, InRelativeContactPosition0, InRelativeContactPosition1, InWorldContactNormal, InWorldContactTangentU, InWorldContactTangentV, InWorldContactDeltaNormal, InWorldContactDeltaTangentU, InWorldContactDeltaTangentV, InWorldContactVelocityTargetNormal)
771 Вызывает FinalizeManifoldPoint(ManifoldPointIndex)
```

<a id="sym-1403316"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::InitManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 774 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::InitManifoldPoint(const int32 ManifoldPointIndex,const FSolverVec3 & InRelativeContactPosition0,const FSolverVec3 & InRelativeContactPosition1,const FSolverVec3 & InWorldContactNormal,const FSolverVec3 & InWorldContactTangentU,const FSolverVec3 & InWorldContactTangentV,const FSolverReal InWorldContactDeltaNormal,const FSolverReal InWorldContactDeltaTangentU,const FSolverReal InWorldContactDeltaTangentV,const FSolverReal InWorldContactVelocityTargetNormal)
```

Передаёт управление State.ManifoldPoints.SetWorldContact с аргументами  ManifoldPointIndex, InRelativeContactPosition0, InRelativeContactPosition1, InWorldContactNormal, InWorldContactTangentU, InWorldContactTangentV, InWorldContactDeltaNormal, InWorldContactDeltaTangentU, InWorldContactDeltaTangentV, InWorldContactVelocityTargetNormal . Сам вызов записан как отдельная инструкция.

AST · строки 774–798

```
786 Вызывает State.ManifoldPoints.SetWorldContact( ManifoldPointIndex, InRelativeContactPosition0, InRelativeContactPosition1, InWorldContactNormal, InWorldContactTangentU, InWorldContactTangentV, InWorldContactDeltaNormal, InWorldContactDeltaTangentU, InWorldContactDeltaTangentV, InWorldContactVelocityTargetNormal )
```

<a id="sym-1403317"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::FinalizeManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 804 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::FinalizeManifoldPoint(const int32 ManifoldPointIndex)
```

Передаёт управление State.ManifoldPoints.InitContact с аргументами  ManifoldPointIndex, State.SolverBodies[0], State.SolverBodies[1]. Сам вызов записан как отдельная инструкция.

AST · строки 804–810

```
806 Вызывает State.ManifoldPoints.InitContact( ManifoldPointIndex, State.SolverBodies[0], State.SolverBodies[1])
```

<a id="sym-1403318"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SolverBody0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 816 · function

```
FConstraintSolverBody & Chaos::Private::FPBDCollisionSolverJacobi::SolverBody0()
```

Возвращает результат индексирования State.SolverBodies значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 816–816

```
816 Возвращает State.SolverBodies[0]
```

<a id="sym-1403319"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SolverBody0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 817 · function

```
const FConstraintSolverBody & Chaos::Private::FPBDCollisionSolverJacobi::SolverBody0() const
```

Возвращает результат индексирования State.SolverBodies значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 817–817

```
817 Возвращает State.SolverBodies[0]
```

<a id="sym-1403320"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SolverBody1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 823 · function

```
FConstraintSolverBody & Chaos::Private::FPBDCollisionSolverJacobi::SolverBody1()
```

Возвращает результат индексирования State.SolverBodies значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 823–823

```
823 Возвращает State.SolverBodies[1]
```

<a id="sym-1403321"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SolverBody1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 824 · function

```
const FConstraintSolverBody & Chaos::Private::FPBDCollisionSolverJacobi::SolverBody1() const
```

Возвращает результат индексирования State.SolverBodies значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа State.SolverBodies.

Границы Ctags · строки 824–824

```
824 Возвращает State.SolverBodies[1]
```

<a id="sym-1403322"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::EnablePositionShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 829 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobi::EnablePositionShockPropagation()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395394)

Комментарий исходника

```
@brief Set up the mass scaling for shock propagation, using the position-phase mass scale
```

<a id="sym-1403323"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::EnableVelocityShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 834 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobi::EnableVelocityShockPropagation()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395395)

Комментарий исходника

```
@brief Set up the mass scaling for shock propagation, using the velocity-phase mass scale
```

<a id="sym-1403324"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::DisableShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 839 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobi::DisableShockPropagation()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395396)

Комментарий исходника

```
@brief Disable mass scaling
```

<a id="sym-1403325"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 845 · function

```
bool Chaos::Private::FPBDCollisionSolverJacobi::SolvePositionNoFriction(const FSolverReal Dt,const FSolverReal MaxPushOut)
```

AST · строки 845–860

```
848 Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
849 Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
851 Объявляет — const FSolverReal Stiffness = CVars::Chaos_PBDCollisionSolver_JacobiStiffness * State.Stiffness;
853 Вызывает State.ManifoldPoints.SolvePositionNoFriction( Stiffness, MaxPushOut, Body0, Body1)
859 Возвращает false
```

<a id="sym-1403326"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 862 · function

```
bool Chaos::Private::FPBDCollisionSolverJacobi::SolvePositionWithFriction(const FSolverReal Dt,const FSolverReal MaxPushOut)
```

AST · строки 862–880

```
865 Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
866 Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
868 Объявляет — const FSolverReal Stiffness = CVars::Chaos_PBDCollisionSolver_JacobiStiffness * State.Stiffness;
870 Вызывает State.ManifoldPoints.SolvePositionWithFriction( Stiffness, Dt, State.StaticFriction, State.DynamicFriction, MaxPushOut, Body0, Body1)
879 Возвращает false
```

<a id="sym-1403327"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 887 · function

```
bool Chaos::Private::FPBDCollisionSolverJacobi::SolveVelocity(const FSolverReal Dt,const bool bApplyDynamicFriction)
```

AST · строки 887–902

```
889 Объявляет — FConstraintSolverBody& Body0 = SolverBody0();
890 Объявляет — FConstraintSolverBody& Body1 = SolverBody1();
892 Объявляет — const FSolverReal Stiffness = CVars::Chaos_PBDCollisionSolver_JacobiStiffness * State.Stiffness;
894 Вызывает State.ManifoldPoints.SolveVelocity( Stiffness, Dt, bApplyDynamicFriction, Body0, Body1)
901 Возвращает false
```

<a id="sym-1403328"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::SetShockPropagationInvMassScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 909 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobi::SetShockPropagationInvMassScale(const FSolverReal InvMassScale)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395397)

Комментарий исходника

```
@brief Apply the inverse mass scale the body with the lower level
@param InvMassScale
```

<a id="sym-1403329"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::FState::FState

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 913 · function

```
Chaos::Private::FPBDCollisionSolverJacobi::FState::FState()
```

AST · строки 913–915

```
914 Пустое тело функции.
```

<a id="sym-1403330"></a>

## Chaos::Private::FPBDCollisionSolverJacobi::FState::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 917 · function

```
void Chaos::Private::FPBDCollisionSolverJacobi::FState::Init()
```

AST · строки 917–926

```
919 Вызывает SolverBodies[0].Init()
920 Вызывает SolverBodies[1].Init()
921 Записывает в StaticFriction значение 0
922 Записывает в DynamicFriction значение 0
923 Записывает в VelocityFriction значение 0
924 Записывает в Stiffness значение 1
925 Вызывает ManifoldPoints.Reset()
```

<a id="sym-1403331"></a>

## Chaos::Private::FPBDCollisionSolverJacobiHelper::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 961 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobiHelper::SolvePositionNoFriction(const TArrayView<FPBDCollisionSolverJacobi> & CollisionSolvers,const FSolverReal Dt,const FSolverReal MaxPushOut)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395398)

<a id="sym-1403332"></a>

## Chaos::Private::FPBDCollisionSolverJacobiHelper::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 962 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobiHelper::SolvePositionWithFriction(const TArrayView<FPBDCollisionSolverJacobi> & CollisionSolvers,const FSolverReal Dt,const FSolverReal MaxPushOut)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395399)

<a id="sym-1403333"></a>

## Chaos::Private::FPBDCollisionSolverJacobiHelper::SolveVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 963 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobiHelper::SolveVelocity(const TArrayView<FPBDCollisionSolverJacobi> & CollisionSolvers,const FSolverReal Dt,const bool bApplyDynamicFriction)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395400)

<a id="sym-1403334"></a>

## Chaos::Private::FPBDCollisionSolverJacobiHelper::CheckISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverJacobi.h, строка 965 · prototype

```
void Chaos::Private::FPBDCollisionSolverJacobiHelper::CheckISPC()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395401)

<a id="sym-1403335"></a>

## Chaos::FPBDCollisionSolverSettings::FPBDCollisionSolverSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSettings.h, строка 14 · function

```
Chaos::FPBDCollisionSolverSettings::FPBDCollisionSolverSettings()
```

AST · строки 14–23

```
15 Инициализирует — : MaxPushOutVelocity(0) , DepenetrationVelocity(0) , NumPositionFrictionIterations(4) , NumVelocityFrictionIterations(1) , NumPositionShockPropagationIterations(3) , NumVelocityShockPropagationIterations(2) , bUseSplitImpulse(false)
22 Пустое тело функции.
```

<a id="sym-1403336"></a>

## Chaos::Private::GatherBodyPositionCorrections

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 35 · function

```
void Chaos::Private::GatherBodyPositionCorrections(const TSolverBodyPtrSimd<4> & Body0,const TSolverBodyPtrSimd<4> & Body1,TSimdVec3f<4> & DP0,TSimdVec3f<4> & DQ0,TSimdVec3f<4> & DP1,TSimdVec3f<4> & DQ1)
```

AST · строки 35–92

```
43 Ветка препроцессора — #if !CHAOS_SIMDCOLLISIONSOLVER_USEDUMMYSOLVERBODY
45   Цикл — for (int32 LaneIndex = 0; LaneIndex < 4; ++LaneIndex)
47     Объявляет — const FSolverBody* LaneBody0 = Body0.GetValue(LaneIndex);
48     Объявляет — const FSolverBody* LaneBody1 = Body1.GetValue(LaneIndex);
49     Если (LaneBody0 != nullptr)
51       Вызывает DP0.SetValue(LaneIndex, LaneBody0->DP())
52       Вызывает DQ0.SetValue(LaneIndex, LaneBody0->DQ())
54     Если (LaneBody1 != nullptr)
56       Вызывает DP1.SetValue(LaneIndex, LaneBody1->DP())
57       Вызывает DQ1.SetValue(LaneIndex, LaneBody1->DQ())
60   Ветка препроцессора — #else
62     Объявляет — const FSolverBody* Body00 = Body0.GetValue(0);
63     Объявляет — const FSolverBody* Body01 = Body0.GetValue(1);
64     Объявляет — const FSolverBody* Body02 = Body0.GetValue(2);
65     Объявляет — const FSolverBody* Body03 = Body0.GetValue(3);
66     Записывает в DP0 значение SimdGatherAligned( Body00->DP(), Body01->DP(), Body02->DP(), Body03->DP())
71     Записывает в DQ0 значение SimdGatherAligned( Body00->DQ(), Body01->DQ(), Body02->DQ(), Body03->DQ())
77     Объявляет — const FSolverBody* Body10 = Body1.GetValue(0);
78     Объявляет — const FSolverBody* Body11 = Body1.GetValue(1);
79     Объявляет — const FSolverBody* Body12 = Body1.GetValue(2);
80     Объявляет — const FSolverBody* Body13 = Body1.GetValue(3);
81     Записывает в DP1 значение SimdGatherAligned( Body10->DP(), Body11->DP(), Body12->DP(), Body13->DP())
86     Записывает в DQ1 значение SimdGatherAligned( Body10->DQ(), Body11->DQ(), Body12->DQ(), Body13->DQ())
```

<a id="sym-1403337"></a>

## Chaos::Private::ScatterBodyPositionCorrections

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 94 · function

```
void Chaos::Private::ScatterBodyPositionCorrections(const TSimdVec3f<4> & DP0,const TSimdVec3f<4> & DQ0,const TSimdVec3f<4> & DP1,const TSimdVec3f<4> & DQ1,const TSolverBodyPtrSimd<4> & Body0,const TSolverBodyPtrSimd<4> & Body1)
```

AST · строки 94–117

```
102 Цикл — for (int32 LaneIndex = 0; LaneIndex < 4; ++LaneIndex)
104   Объявляет — FSolverBody* LaneBody0 = Body0.GetValue(LaneIndex);
105   Объявляет — FSolverBody* LaneBody1 = Body1.GetValue(LaneIndex);
106   Если (LaneBody0 != nullptr)
108     Вызывает LaneBody0->SetDP(DP0.GetValue(LaneIndex))
109     Вызывает LaneBody0->SetDQ(DQ0.GetValue(LaneIndex))
111   Если (LaneBody1 != nullptr)
113     Вызывает LaneBody1->SetDP(DP1.GetValue(LaneIndex))
114     Вызывает LaneBody1->SetDQ(DQ1.GetValue(LaneIndex))
```

<a id="sym-1403338"></a>

## Chaos::Private::GatherBodyVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 120 · function

```
void Chaos::Private::GatherBodyVelocities(const TSolverBodyPtrSimd<4> & Body0,const TSolverBodyPtrSimd<4> & Body1,TSimdVec3f<4> & V0,TSimdVec3f<4> & W0,TSimdVec3f<4> & V1,TSimdVec3f<4> & W1)
```

AST · строки 120–143

```
128 Цикл — for (int32 LaneIndex = 0; LaneIndex < 4; ++LaneIndex)
130   Объявляет — const FSolverBody* LaneBody0 = Body0.GetValue(LaneIndex);
131   Объявляет — const FSolverBody* LaneBody1 = Body1.GetValue(LaneIndex);
132   Если (LaneBody0 != nullptr)
134     Вызывает V0.SetValue(LaneIndex, LaneBody0->V())
135     Вызывает W0.SetValue(LaneIndex, LaneBody0->W())
137   Если (LaneBody1 != nullptr)
139     Вызывает V1.SetValue(LaneIndex, LaneBody1->V())
140     Вызывает W1.SetValue(LaneIndex, LaneBody1->W())
```

<a id="sym-1403339"></a>

## Chaos::Private::ScatterBodyVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 145 · function

```
void Chaos::Private::ScatterBodyVelocities(const TSimdVec3f<4> & V0,const TSimdVec3f<4> & W0,const TSimdVec3f<4> & V1,const TSimdVec3f<4> & W1,const TSolverBodyPtrSimd<4> & Body0,const TSolverBodyPtrSimd<4> & Body1)
```

AST · строки 145–168

```
153 Цикл — for (int32 LaneIndex = 0; LaneIndex < 4; ++LaneIndex)
155   Объявляет — FSolverBody* LaneBody0 = Body0.GetValue(LaneIndex);
156   Объявляет — FSolverBody* LaneBody1 = Body1.GetValue(LaneIndex);
157   Если (LaneBody0 != nullptr)
159     Вызывает LaneBody0->SetV(V0.GetValue(LaneIndex))
160     Вызывает LaneBody0->SetW(W0.GetValue(LaneIndex))
162   Если (LaneBody0 != nullptr)
164     Вызывает LaneBody1->SetV(V1.GetValue(LaneIndex))
165     Вызывает LaneBody1->SetW(W1.GetValue(LaneIndex))
```

<a id="sym-1403340"></a>

## Chaos::Private::TPBDCollisionSolverSimd::MakeInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 245 · function

```
TPBDCollisionSolverSimd<TNumLanes> Chaos::Private::TPBDCollisionSolverSimd::MakeInitialized()
```

AST · строки 245–250

```
247 Объявляет — TPBDCollisionSolverSimd<TNumLanes> Solver;
248 Вызывает Solver.Init()
249 Возвращает Solver
```

<a id="sym-1403341"></a>

## Chaos::Private::TPBDCollisionSolverSimd::MakeUninitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 253 · function

```
TPBDCollisionSolverSimd<TNumLanes> Chaos::Private::TPBDCollisionSolverSimd::MakeUninitialized()
```

AST · строки 253–256

```
255 Возвращает TPBDCollisionSolverSimd<TNumLanes>()
```

<a id="sym-1403342"></a>

## Chaos::Private::TPBDCollisionSolverSimd::TPBDCollisionSolverSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 259 · function

```
Chaos::Private::TPBDCollisionSolverSimd::TPBDCollisionSolverSimd()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1403343"></a>

## Chaos::Private::TPBDCollisionSolverSimd::NumManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 261 · function

```
FSimdInt32 Chaos::Private::TPBDCollisionSolverSimd::NumManifoldPoints() const
```

AST · строки 261–264

```
263 Возвращает SimdNumManifoldPoints
```

<a id="sym-1403344"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SetNumManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 266 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SetNumManifoldPoints(const FSimdInt32 & InNum)
```

Выполняет присваивание SimdNumManifoldPoints из InNum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в SimdNumManifoldPoints значение InNum
```

<a id="sym-1403345"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SetManifoldPointsBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 271 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SetManifoldPointsBuffer(const int32 InBeginIndex,const int32 InMax)
```

AST · строки 271–276

```
273 Записывает в ManifoldPointBeginIndex значение InBeginIndex
274 Записывает в MaxManifoldPoints значение InMax
275 Записывает в SimdNumManifoldPoints значение FSimdInt32::Zero()
```

<a id="sym-1403346"></a>

## Chaos::Private::TPBDCollisionSolverSimd::GetMaxManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 278 · function

```
int32 Chaos::Private::TPBDCollisionSolverSimd::GetMaxManifoldPoints() const
```

AST · строки 278–281

```
280 Возвращает MaxManifoldPoints
```

<a id="sym-1403347"></a>

## Chaos::Private::TPBDCollisionSolverSimd::GetManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 283 · function

```
const FSimdManifoldPoint & Chaos::Private::TPBDCollisionSolverSimd::GetManifoldPoint(const int32 ManifoldPointIndex,const TArrayView<const FSimdManifoldPoint> & ManifoldPointsBuffer) const
```

Границы Ctags · строки 283–288

```
287 Возвращает ManifoldPointsBuffer[GetBufferIndex(ManifoldPointIndex)]
```

<a id="sym-1403348"></a>

## Chaos::Private::TPBDCollisionSolverSimd::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 291 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::Reset()
```

AST · строки 291–296

```
293 Записывает в ManifoldPointBeginIndex значение 0
294 Записывает в MaxManifoldPoints значение 0
295 Записывает в SimdNumManifoldPoints значение FSimdInt32::Zero()
```

<a id="sym-1403349"></a>

## Chaos::Private::TPBDCollisionSolverSimd::ResetManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 298 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::ResetManifold()
```

AST · строки 298–301

```
300 Записывает в SimdNumManifoldPoints значение FSimdInt32::Zero()
```

<a id="sym-1403350"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SetFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 303 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SetFriction(const FSimdRealf InStaticFriction,const FSimdRealf InDynamicFriction,const FSimdRealf InVelocityFriction)
```

AST · строки 303–308

```
305 Записывает в SimdStaticFriction значение InStaticFriction
306 Записывает в SimdDynamicFriction значение InDynamicFriction
307 Записывает в SimdVelocityFriction значение InVelocityFriction
```

<a id="sym-1403351"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 310 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SetStiffness(const FSimdRealf InStiffness)
```

Выполняет присваивание SimdStiffness из InStiffness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–313

```
312 Записывает в SimdStiffness значение InStiffness
```

<a id="sym-1403352"></a>

## Chaos::Private::TPBDCollisionSolverSimd::InitManifoldPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 315 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::InitManifoldPoints(const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer)
```

AST · строки 315–319

```
316 Пустое тело функции.
```

<a id="sym-1403353"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SetManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 324 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SetManifoldPoint(const int32 ManifoldPointIndex,const int32 LaneIndex,const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSolverVec3 & InRelativeContactPosition0,const FSolverVec3 & InRelativeContactPosition1,const FSolverVec3 & InWorldContactNormal,const FSolverVec3 & InWorldContactTangentU,const FSolverVec3 & InWorldContactTangentV,const FSolverReal InWorldContactDeltaNormal,const FSolverReal InWorldContactDeltaTangentU,const FSolverReal InWorldContactDeltaTangentV,const FSolverReal InWorldContactVelocityTargetNormal,const FSolverBody & Body0,const FSolverBody & Body1,const FSolverReal InvMScale0,const FSolverReal InvIScale0,const FSolverReal InvMScale1,const FSolverReal InvIScale1)
```

AST · строки 324–369

```
344 Объявляет — const int32 BufferIndex = GetBufferIndex(ManifoldPointIndex);
345 Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[BufferIndex];
347 Вызывает ManifoldPoint.IsValid.SetValue(LaneIndex, true)
349 Вызывает ManifoldPoint.SimdRelativeContactPoint0.SetValue(LaneIndex, InRelativeContactPosition0)
350 Вызывает ManifoldPoint.SimdRelativeContactPoint1.SetValue(LaneIndex, InRelativeContactPosition1)
351 Вызывает ManifoldPoint.SimdContactNormal.SetValue(LaneIndex, InWorldContactNormal)
352 Вызывает ManifoldPoint.SimdContactTangentU.SetValue(LaneIndex, InWorldContactTangentU)
353 Вызывает ManifoldPoint.SimdContactTangentV.SetValue(LaneIndex, InWorldContactTangentV)
354 Вызывает ManifoldPoint.SimdContactDeltaNormal.SetValue(LaneIndex, InWorldContactDeltaNormal)
355 Вызывает ManifoldPoint.SimdContactDeltaTangentU.SetValue(LaneIndex, InWorldContactDeltaTangentU)
356 Вызывает ManifoldPoint.SimdContactDeltaTangentV.SetValue(LaneIndex, InWorldContactDeltaTangentV)
357 Вызывает ManifoldPoint.SimdContactTargetVelocityNormal.SetValue(LaneIndex, InWorldContactVelocityTargetNormal)
359 Вызывает UpdateManifoldPointMass( ManifoldPointIndex, LaneIndex, ManifoldPointsBuffer, Body0, Body1, InvMScale0, InvIScale0, InvMScale1, InvIScale1)
```

<a id="sym-1403354"></a>

## Chaos::Private::TPBDCollisionSolverSimd::UpdateManifoldPointMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 374 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::UpdateManifoldPointMass(const int32 ManifoldPointIndex,const int32 LaneIndex,const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSolverBody & Body0,const FSolverBody & Body1,const FSolverReal InvMScale0,const FSolverReal InvIScale0,const FSolverReal InvMScale1,const FSolverReal InvIScale1)
```

AST · строки 374–460

```
385 Объявляет — const int32 BufferIndex = GetBufferIndex(ManifoldPointIndex);
386 Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[BufferIndex];
388 Если (!ManifoldPoint.IsValid.GetValue(LaneIndex))
390   Завершает вызов без значения
393 Объявляет — FSolverReal ContactMassInvNormal = FSolverReal(0);
394 Объявляет — FSolverReal ContactMassInvTangentU = FSolverReal(0);
395 Объявляет — FSolverReal ContactMassInvTangentV = FSolverReal(0);
397 Вызывает SimdInvM0.SetValue(LaneIndex, 0)
398 Вызывает SimdInvM1.SetValue(LaneIndex, 0)
399 Вызывает ManifoldPoint.SimdContactNormalAngular0.SetValue(LaneIndex, FVec3f(0))
400 Вызывает ManifoldPoint.SimdContactTangentUAngular0.SetValue(LaneIndex, FVec3f(0))
401 Вызывает ManifoldPoint.SimdContactTangentVAngular0.SetValue(LaneIndex, FVec3f(0))
402 Вызывает ManifoldPoint.SimdContactNormalAngular1.SetValue(LaneIndex, FVec3f(0))
403 Вызывает ManifoldPoint.SimdContactTangentUAngular1.SetValue(LaneIndex, FVec3f(0))
404 Вызывает ManifoldPoint.SimdContactTangentVAngular1.SetValue(LaneIndex, FVec3f(0))
406 Объявляет — const FVec3f ContactNormal = ManifoldPoint.SimdContactNormal.GetValue(LaneIndex);
407 Объявляет — const FVec3f ContactTangentU = ManifoldPoint.SimdContactTangentU.GetValue(LaneIndex);
408 Объявляет — const FVec3f ContactTangentV = ManifoldPoint.SimdContactTangentV.GetValue(LaneIndex);
410 Объявляет — const FSolverReal InvM0 = InvMScale0 * Body0.InvM();
411 Объявляет — const FSolverReal InvM1 = InvMScale1 * Body1.InvM();
412 Если (InvM0 > 0)
414   Объявляет — const FSolverMatrix33 InvI0 = InvIScale0 * Body0.InvI();
416   Объявляет — const FVec3f RelativeContactPoint0 = ManifoldPoint.SimdRelativeContactPoint0.GetValue(LaneIndex);
417   Объявляет — const FSolverVec3 R0xN = FSolverVec3::CrossProduct(RelativeContactPoint0, ContactNormal);
418   Объявляет — const FSolverVec3 R0xU = FSolverVec3::CrossProduct(RelativeContactPoint0, ContactTangentU);
419   Объявляет — const FSolverVec3 R0xV = FSolverVec3::CrossProduct(RelativeContactPoint0, ContactTangentV);
420   Объявляет — const FSolverVec3 IR0xN = InvI0 * R0xN;
421   Объявляет — const FSolverVec3 IR0xU = InvI0 * R0xU;
422   Объявляет — const FSolverVec3 IR0xV = InvI0 * R0xV;
424   Вызывает SimdInvM0.SetValue(LaneIndex, InvM0)
426   Вызывает ManifoldPoint.SimdContactNormalAngular0.SetValue(LaneIndex, IR0xN)
427   Вызывает ManifoldPoint.SimdContactTangentUAngular0.SetValue(LaneIndex, IR0xU)
428   Вызывает ManifoldPoint.SimdContactTangentVAngular0.SetValue(LaneIndex, IR0xV)
430   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R0xN, IR0xN) + InvM0
431   Обновляет ContactMassInvTangentU операцией += с FSolverVec3::DotProduct(R0xU, IR0xU) + InvM0
432   Обновляет ContactMassInvTangentV операцией += с FSolverVec3::DotProduct(R0xV, IR0xV) + InvM0
434 Если (InvM1 > 0)
436   Объявляет — const FSolverMatrix33 InvI1 = InvIScale1 * Body1.InvI();
438   Объявляет — const FVec3f RelativeContactPoint1 = ManifoldPoint.SimdRelativeContactPoint1.GetValue(LaneIndex);
439   Объявляет — const FSolverVec3 R1xN = FSolverVec3::CrossProduct(RelativeContactPoint1, ContactNormal);
440   Объявляет — const FSolverVec3 R1xU = FSolverVec3::CrossProduct(RelativeContactPoint1, ContactTangentU);
441   Объявляет — const FSolverVec3 R1xV = FSolverVec3::CrossProduct(RelativeContactPoint1, ContactTangentV);
442   Объявляет — const FSolverVec3 IR1xN = InvI1 * R1xN;
443   Объявляет — const FSolverVec3 IR1xU = InvI1 * R1xU;
444   Объявляет — const FSolverVec3 IR1xV = InvI1 * R1xV;
446   Вызывает SimdInvM1.SetValue(LaneIndex, InvM1)
448   Вызывает ManifoldPoint.SimdContactNormalAngular1.SetValue(LaneIndex, IR1xN)
449   Вызывает ManifoldPoint.SimdContactTangentUAngular1.SetValue(LaneIndex, IR1xU)
450   Вызывает ManifoldPoint.SimdContactTangentVAngular1.SetValue(LaneIndex, IR1xV)
452   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R1xN, IR1xN) + InvM1
453   Обновляет ContactMassInvTangentU операцией += с FSolverVec3::DotProduct(R1xU, IR1xU) + InvM1
454   Обновляет ContactMassInvTangentV операцией += с FSolverVec3::DotProduct(R1xV, IR1xV) + InvM1
457 Вызывает ManifoldPoint.SimdContactMassNormal.SetValue(LaneIndex, (ContactMassInvNormal > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvNormal : FSolverReal(0))
458 Вызывает ManifoldPoint.SimdContactMassTangentU.SetValue(LaneIndex, (ContactMassInvTangentU > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvTangentU : FSolverReal(0))
459 Вызывает ManifoldPoint.SimdContactMassTangentV.SetValue(LaneIndex, (ContactMassInvTangentV > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvTangentV : FSolverReal(0))
```

<a id="sym-1403355"></a>

## Chaos::Private::TPBDCollisionSolverSimd::UpdateManifoldPointMassNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 462 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::UpdateManifoldPointMassNormal(const int32 ManifoldPointIndex,const int32 LaneIndex,const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSolverBody & Body0,const FSolverBody & Body1,const FSolverReal InvMScale0,const FSolverReal InvIScale0,const FSolverReal InvMScale1,const FSolverReal InvIScale1)
```

AST · строки 462–523

```
473 Объявляет — const int32 BufferIndex = GetBufferIndex(ManifoldPointIndex);
474 Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[BufferIndex];
476 Если (!ManifoldPoint.IsValid.GetValue(LaneIndex))
478   Завершает вызов без значения
481 Объявляет — FSolverReal ContactMassInvNormal = FSolverReal(0);
483 Вызывает SimdInvM0.SetValue(LaneIndex, 0)
484 Вызывает SimdInvM1.SetValue(LaneIndex, 0)
485 Вызывает ManifoldPoint.SimdContactNormalAngular0.SetValue(LaneIndex, FVec3f(0))
486 Вызывает ManifoldPoint.SimdContactNormalAngular1.SetValue(LaneIndex, FVec3f(0))
488 Объявляет — const FVec3f ContactNormal = ManifoldPoint.SimdContactNormal.GetValue(LaneIndex);
490 Объявляет — const FSolverReal InvM0 = InvMScale0 * Body0.InvM();
491 Объявляет — const FSolverReal InvM1 = InvMScale1 * Body1.InvM();
492 Если (InvM0 > 0)
494   Объявляет — const FSolverMatrix33 InvI0 = InvIScale0 * Body0.InvI();
496   Объявляет — const FVec3f RelativeContactPoint0 = ManifoldPoint.SimdRelativeContactPoint0.GetValue(LaneIndex);
497   Объявляет — const FSolverVec3 R0xN = FSolverVec3::CrossProduct(RelativeContactPoint0, ContactNormal);
498   Объявляет — const FSolverVec3 IR0xN = InvI0 * R0xN;
500   Вызывает SimdInvM0.SetValue(LaneIndex, InvM0)
502   Вызывает ManifoldPoint.SimdContactNormalAngular0.SetValue(LaneIndex, IR0xN)
504   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R0xN, IR0xN) + InvM0
506 Если (InvM1 > 0)
508   Объявляет — const FSolverMatrix33 InvI1 = InvIScale1 * Body1.InvI();
510   Объявляет — const FVec3f RelativeContactPoint1 = ManifoldPoint.SimdRelativeContactPoint1.GetValue(LaneIndex);
511   Объявляет — const FSolverVec3 R1xN = FSolverVec3::CrossProduct(RelativeContactPoint1, ContactNormal);
512   Объявляет — const FSolverVec3 IR1xN = InvI1 * R1xN;
514   Вызывает SimdInvM1.SetValue(LaneIndex, InvM1)
516   Вызывает ManifoldPoint.SimdContactNormalAngular1.SetValue(LaneIndex, IR1xN)
518   Обновляет ContactMassInvNormal операцией += с FSolverVec3::DotProduct(R1xN, IR1xN) + InvM1
521 Объявляет — const FSolverReal ContactMassNormal = (ContactMassInvNormal > FSolverReal(UE_SMALL_NUMBER)) ? FSolverReal(1) / ContactMassInvNormal : FSolverReal(0);
522 Вызывает ManifoldPoint.SimdContactMassNormal.SetValue(LaneIndex, ContactMassNormal)
```

<a id="sym-1403356"></a>

## Chaos::Private::TPBDCollisionSolverSimd::UpdateMassNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 525 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::UpdateMassNormal(const int32 LaneIndex,const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSolverBody & Body0,const FSolverBody & Body1,const FSolverReal InvMScale0,const FSolverReal InvIScale0,const FSolverReal InvMScale1,const FSolverReal InvIScale1)
```

AST · строки 525–549

```
535 Объявляет — const int32 NumManifoldPoints = SimdNumManifoldPoints.GetValue(LaneIndex);
536 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < NumManifoldPoints; ++ManifoldPointIndex)
538   Вызывает UpdateManifoldPointMassNormal( ManifoldPointIndex, LaneIndex, ManifoldPointsBuffer, Body0, Body1, InvMScale0, InvIScale0, InvMScale1, InvIScale1)
```

<a id="sym-1403357"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 551 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SolvePositionNoFriction(const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSimdSolverBodyPtr & Body0,const FSimdSolverBodyPtr & Body1,const FSimdRealf & MaxPushOut)
```

AST · строки 551–626

```
559 Объявляет — FSimdVec3f DP0, DQ0, DP1, DQ1;
560 Вызывает GatherBodyPositionCorrections(Body0, Body1, DP0, DQ0, DP1, DQ1)
562 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < MaxManifoldPoints; ++ManifoldPointIndex)
564   Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[GetBufferIndex(ManifoldPointIndex)];
573   Объявляет — const FSimdVec3f DQ0xR0 = SimdCrossProduct(DQ0, ManifoldPoint.SimdRelativeContactPoint0);
574   Объявляет — const FSimdVec3f DQ1xR1 = SimdCrossProduct(DQ1, ManifoldPoint.SimdRelativeContactPoint1);
575   Объявляет — const FSimdVec3f ContactDelta0 = SimdAdd(DP0, DQ0xR0);
576   Объявляет — const FSimdVec3f ContactDelta1 = SimdAdd(DP1, DQ1xR1);
577   Объявляет — const FSimdVec3f ContactDelta = SimdSubtract(ContactDelta0, ContactDelta1);
578   Объявляет — FSimdRealf ContactErrorNormal = SimdAdd(ManifoldPoint.SimdContactDeltaNormal, SimdDotProduct(ContactDelta, ManifoldPoint.SimdContactNormal));
582   Объявляет — const FSimdRealf NegMaxPushOut = SimdNegate(MaxPushOut);
583   Объявляет — const FSimdSelector ShouldClampError = SimdAnd(SimdLess(NegMaxPushOut, FSimdRealf::Zero()), SimdLess(ContactErrorNormal, NegMaxPushOut));
584   Записывает в ContactErrorNormal значение SimdSelect(ShouldClampError, NegMaxPushOut, ContactErrorNormal)
587   Объявляет — const FSimdSelector IsErrorNegative = SimdLess(ContactErrorNormal, FSimdRealf::Zero());
588   Объявляет — const FSimdSelector IsNetPushOutPositive = SimdGreater(ManifoldPoint.SimdNetPushOutNormal, FSimdRealf::Zero());
589   Объявляет — const FSimdSelector ShouldProcess = SimdAnd(ManifoldPoint.IsValid, SimdOr(IsErrorNegative, IsNetPushOutPositive));
598   Записывает в ContactErrorNormal значение SimdSelect(ShouldProcess, ContactErrorNormal, FSimdRealf::Zero())
600   Объявляет — FSimdRealf PushOutNormal = SimdNegate(SimdMultiply(ContactErrorNormal, SimdMultiply(SimdStiffness, ManifoldPoint.SimdContactMassNormal)));
605   Объявляет — const FSimdSelector IsPositive = SimdGreater(SimdAdd(ManifoldPoint.SimdNetPushOutNormal, PushOutNormal), FSimdRealf::Zero());
606   Записывает в PushOutNormal значение SimdSelect(IsPositive, PushOutNormal, SimdNegate(ManifoldPoint.SimdNetPushOutNormal))
609   Записывает в ManifoldPoint.SimdNetPushOutNormal значение SimdAdd(PushOutNormal, ManifoldPoint.SimdNetPushOutNormal)
613   Объявляет — const FSimdVec3f DDP0 = SimdMultiply(ManifoldPoint.SimdContactNormal, SimdMultiply(SimdInvM0, PushOutNormal));
614   Объявляет — const FSimdVec3f DDQ0 = SimdMultiply(ManifoldPoint.SimdContactNormalAngular0, PushOutNormal);
615   Объявляет — const FSimdVec3f DDP1 = SimdMultiply(ManifoldPoint.SimdContactNormal, SimdMultiply(SimdInvM1, PushOutNormal));
616   Объявляет — const FSimdVec3f DDQ1 = SimdMultiply(ManifoldPoint.SimdContactNormalAngular1, PushOutNormal);
617   Записывает в DP0 значение SimdAdd(DP0, DDP0)
618   Записывает в DQ0 значение SimdAdd(DQ0, DDQ0)
619   Записывает в DP1 значение SimdSubtract(DP1, DDP1)
620   Записывает в DQ1 значение SimdSubtract(DQ1, DDQ1)
625 Вызывает ScatterBodyPositionCorrections(DP0, DQ0, DP1, DQ1, Body0, Body1)
```

<a id="sym-1403358"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 628 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SolvePositionWithFriction(const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSimdSolverBodyPtr & Body0,const FSimdSolverBodyPtr & Body1,const FSimd4Realf & MaxPushOut,const FSimd4Realf & FrictionStiffnessScale)
```

AST · строки 628–828

```
637 Объявляет — FSimdVec3f DP0, DQ0, DP1, DQ1;
638 Вызывает GatherBodyPositionCorrections(Body0, Body1, DP0, DQ0, DP1, DQ1)
640 Объявляет — const FSimdRealf Zero = FSimdRealf::Zero();
641 Объявляет — const FSimdRealf One = FSimdRealf::One();
643 Объявляет — FSimdRealf NumFrictionPoints = Zero;
644 Объявляет — FSimdRealf MaxFrictionPushOut = Zero;
647 Объявляет — const FSimdRealf PushOutNormalTolerance = FSimdRealf::Make(UE_SMALL_NUMBER);
648 Объявляет — const FSimdRealf MaxFrictionPushOutTolerance = FSimdRealf::Make(UE_KINDA_SMALL_NUMBER);
651 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < MaxManifoldPoints; ++ManifoldPointIndex)
653   Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[GetBufferIndex(ManifoldPointIndex)];
662   Объявляет — const FSimdVec3f DQ0xR0 = SimdCrossProduct(DQ0, ManifoldPoint.SimdRelativeContactPoint0);
663   Объявляет — const FSimdVec3f DQ1xR1 = SimdCrossProduct(DQ1, ManifoldPoint.SimdRelativeContactPoint1);
664   Объявляет — const FSimdVec3f ContactDelta0 = SimdAdd(DP0, DQ0xR0);
665   Объявляет — const FSimdVec3f ContactDelta1 = SimdAdd(DP1, DQ1xR1);
666   Объявляет — const FSimdVec3f ContactDelta = SimdSubtract(ContactDelta0, ContactDelta1);
667   Объявляет — FSimdRealf ContactErrorNormal = SimdAdd(ManifoldPoint.SimdContactDeltaNormal, SimdDotProduct(ContactDelta, ManifoldPoint.SimdContactNormal));
671   Объявляет — const FSimdRealf NegMaxPushOut = SimdNegate(MaxPushOut);
672   Объявляет — const FSimdSelector ShouldClampError = SimdAnd(SimdLess(NegMaxPushOut, Zero), SimdLess(ContactErrorNormal, NegMaxPushOut));
673   Записывает в ContactErrorNormal значение SimdSelect(ShouldClampError, NegMaxPushOut, ContactErrorNormal)
676   Объявляет — const FSimdSelector IsErrorNegative = SimdLess(ContactErrorNormal, Zero);
677   Объявляет — const FSimdSelector IsNetPushOutPositive = SimdGreater(ManifoldPoint.SimdNetPushOutNormal, PushOutNormalTolerance);
678   Объявляет — const FSimdSelector ProcessManifoldPoint = SimdAnd(ManifoldPoint.IsValid, SimdOr(IsErrorNegative, IsNetPushOutPositive));
687   Записывает в ContactErrorNormal значение SimdSelect(ProcessManifoldPoint, ContactErrorNormal, Zero)
689   Объявляет — FSimdRealf PushOutNormal = SimdNegate(SimdMultiply(ContactErrorNormal, SimdMultiply(SimdStiffness, ManifoldPoint.SimdContactMassNormal)));
694   Объявляет — const FSimdSelector IsPositive = SimdGreater(SimdAdd(ManifoldPoint.SimdNetPushOutNormal, PushOutNormal), Zero);
695   Записывает в PushOutNormal значение SimdSelect(IsPositive, PushOutNormal, SimdNegate(ManifoldPoint.SimdNetPushOutNormal))
698   Записывает в ManifoldPoint.SimdNetPushOutNormal значение SimdAdd(PushOutNormal, ManifoldPoint.SimdNetPushOutNormal)
702   Объявляет — const FSimdVec3f DDP0 = SimdMultiply(ManifoldPoint.SimdContactNormal, SimdMultiply(SimdInvM0, PushOutNormal));
703   Объявляет — const FSimdVec3f DDQ0 = SimdMultiply(ManifoldPoint.SimdContactNormalAngular0, PushOutNormal);
704   Объявляет — const FSimdVec3f DDP1 = SimdMultiply(ManifoldPoint.SimdContactNormal, SimdMultiply(SimdInvM1, PushOutNormal));
705   Объявляет — const FSimdVec3f DDQ1 = SimdMultiply(ManifoldPoint.SimdContactNormalAngular1, PushOutNormal);
706   Записывает в DP0 значение SimdAdd(DP0, DDP0)
707   Записывает в DQ0 значение SimdAdd(DQ0, DDQ0)
708   Записывает в DP1 значение SimdSubtract(DP1, DDP1)
709   Записывает в DQ1 значение SimdSubtract(DQ1, DDQ1)
711   Записывает в MaxFrictionPushOut значение SimdSelect(IsPositive, SimdAdd(MaxFrictionPushOut, ManifoldPoint.SimdNetPushOutNormal), MaxFrictionPushOut)
712   Записывает в NumFrictionPoints значение SimdSelect(IsPositive, SimdAdd(NumFrictionPoints, One), NumFrictionPoints)
715 Записывает в MaxFrictionPushOut значение SimdSelect(SimdGreater(NumFrictionPoints, Zero), SimdDivide(MaxFrictionPushOut, NumFrictionPoints), Zero)
717 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < MaxManifoldPoints; ++ManifoldPointIndex)
719   Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[GetBufferIndex(ManifoldPointIndex)];
728   Объявляет — const FSimdVec3f DQ0xR0 = SimdCrossProduct(DQ0, ManifoldPoint.SimdRelativeContactPoint0);
729   Объявляет — const FSimdVec3f DQ1xR1 = SimdCrossProduct(DQ1, ManifoldPoint.SimdRelativeContactPoint1);
730   Объявляет — const FSimdVec3f ContactDelta0 = SimdAdd(DP0, DQ0xR0);
731   Объявляет — const FSimdVec3f ContactDelta1 = SimdAdd(DP1, DQ1xR1);
732   Объявляет — const FSimdVec3f ContactDelta = SimdSubtract(ContactDelta0, ContactDelta1);
736   Объявляет — const FSimdSelector HasFriction = SimdGreater(SimdStaticFriction, Zero);
737   Объявляет — const FSimdSelector HasNormalPushout = SimdGreater(ManifoldPoint.SimdNetPushOutNormal, Zero);
738   Объявляет — const FSimdSelector HasTangentUPushout = SimdNotEqual(ManifoldPoint.SimdNetPushOutTangentU, Zero);
739   Объявляет — const FSimdSelector HasTangentVPushout = SimdNotEqual(ManifoldPoint.SimdNetPushOutTangentV, Zero);
740   Объявляет — const FSimdSelector ApplyPointFriction = SimdAnd(HasFriction, SimdOr(HasNormalPushout, SimdOr(HasTangentUPushout, HasTangentVPushout)));
744   Объявляет — const FSimdRealf ContactErrorTangentU = SimdAdd(ManifoldPoint.SimdContactDeltaTangentU, SimdDotProduct(ContactDelta, ManifoldPoint.SimdContactTangentU));
745   Объявляет — const FSimdRealf ContactErrorTangentV = SimdAdd(ManifoldPoint.SimdContactDeltaTangentV, SimdDotProduct(ContactDelta, ManifoldPoint.SimdContactTangentV));
748   Объявляет — const FSimdRealf FrictionStiffness = SimdMultiply(FrictionStiffnessScale, SimdStiffness);
751   Объявляет — FSimdRealf PushOutTangentU = SimdNegate(SimdMultiply(FrictionStiffness, SimdMultiply(ContactErrorTangentU, ManifoldPoint.SimdContactMassTangentU)));
752   Объявляет — FSimdRealf PushOutTangentV = SimdNegate(SimdMultiply(FrictionStiffness, SimdMultiply(ContactErrorTangentV, ManifoldPoint.SimdContactMassTangentV)));
755   Объявляет — FSimdRealf NetPushOutTangentU = SimdAdd(ManifoldPoint.SimdNetPushOutTangentU, PushOutTangentU);
756   Объявляет — FSimdRealf NetPushOutTangentV = SimdAdd(ManifoldPoint.SimdNetPushOutTangentV, PushOutTangentV);
757   Объявляет — FSimdRealf StaticFrictionRatio = One;
760   Объявляет — const FSimdSelector ApplyFrictionCone = SimdGreaterEqual(MaxFrictionPushOut, MaxFrictionPushOutTolerance);
766   Объявляет — const FSimdRealf MaxStaticPushOutTangentSq = SimdSquare(SimdMultiply(SimdStaticFriction, MaxFrictionPushOut));
767   Объявляет — const FSimdRealf NetPushOutTangentSq = SimdAdd(SimdSquare(NetPushOutTangentU), SimdSquare(NetPushOutTangentV));
768   Объявляет — const FSimdSelector ExceededFrictionCone = SimdAnd(ApplyFrictionCone, SimdGreater(NetPushOutTangentSq, MaxStaticPushOutTangentSq));
771   Объявляет — const FSimdRealf MaxDynamicPushOutTangent = SimdMultiply(SimdDynamicFriction, MaxFrictionPushOut);
772   Объявляет — const FSimdRealf FrictionMultiplier = SimdMultiply(MaxDynamicPushOutTangent, SimdInvSqrt(NetPushOutTangentSq));
773   Объявляет — const FSimdRealf ClampedNetPushOutTangentU = SimdMultiply(FrictionMultiplier, NetPushOutTangentU);
774   Объявляет — const FSimdRealf ClampedNetPushOutTangentV = SimdMultiply(FrictionMultiplier, NetPushOutTangentV);
775   Объявляет — const FSimdRealf ClampedPushOutTangentU = SimdSubtract(ClampedNetPushOutTangentU, ManifoldPoint.SimdNetPushOutTangentU);
776   Объявляет — const FSimdRealf ClampedPushOutTangentV = SimdSubtract(ClampedNetPushOutTangentV, ManifoldPoint.SimdNetPushOutTangentV);
778   Записывает в PushOutTangentU значение SimdSelect(ExceededFrictionCone, ClampedPushOutTangentU, PushOutTangentU)
779   Записывает в PushOutTangentV значение SimdSelect(ExceededFrictionCone, ClampedPushOutTangentV, PushOutTangentV)
780   Записывает в NetPushOutTangentU значение SimdSelect(ExceededFrictionCone, ClampedNetPushOutTangentU, NetPushOutTangentU)
781   Записывает в NetPushOutTangentV значение SimdSelect(ExceededFrictionCone, ClampedNetPushOutTangentV, NetPushOutTangentV)
782   Записывает в StaticFrictionRatio значение SimdSelect(ExceededFrictionCone, FrictionMultiplier, StaticFrictionRatio)
789   Записывает в PushOutTangentU значение SimdSelect(ApplyFrictionCone, PushOutTangentU, SimdNegate(ManifoldPoint.SimdNetPushOutTangentU))
790   Записывает в PushOutTangentV значение SimdSelect(ApplyFrictionCone, PushOutTangentV, SimdNegate(ManifoldPoint.SimdNetPushOutTangentV))
791   Записывает в NetPushOutTangentU значение SimdSelect(ApplyFrictionCone, NetPushOutTangentU, Zero)
792   Записывает в NetPushOutTangentV значение SimdSelect(ApplyFrictionCone, NetPushOutTangentV, Zero)
793   Записывает в StaticFrictionRatio значение SimdSelect(ApplyFrictionCone, StaticFrictionRatio, Zero)
799   Записывает в PushOutTangentU значение SimdSelect(ApplyPointFriction, PushOutTangentU, Zero)
800   Записывает в PushOutTangentV значение SimdSelect(ApplyPointFriction, PushOutTangentV, Zero)
801   Записывает в NetPushOutTangentU значение SimdSelect(ApplyPointFriction, NetPushOutTangentU, ManifoldPoint.SimdNetPushOutTangentU)
802   Записывает в NetPushOutTangentV значение SimdSelect(ApplyPointFriction, NetPushOutTangentV, ManifoldPoint.SimdNetPushOutTangentV)
803   Записывает в StaticFrictionRatio значение SimdSelect(ApplyPointFriction, StaticFrictionRatio, One)
806   Записывает в ManifoldPoint.SimdNetPushOutTangentU значение NetPushOutTangentU
807   Записывает в ManifoldPoint.SimdNetPushOutTangentV значение NetPushOutTangentV
808   Записывает в ManifoldPoint.SimdStaticFrictionRatio значение StaticFrictionRatio
813   Объявляет — const FSimdVec3f PushOut = SimdAdd(SimdMultiply(PushOutTangentU, ManifoldPoint.SimdContactTangentU), SimdMultiply(PushOutTangentV, ManifoldPoint.SimdContactTangentV));
814   Объявляет — const FSimdVec3f DDP0 = SimdMultiply(SimdInvM0, PushOut);
815   Объявляет — const FSimdVec3f DDP1 = SimdMultiply(SimdInvM1, PushOut);
816   Объявляет — const FSimdVec3f DDQ0 = SimdAdd(SimdMultiply(ManifoldPoint.SimdContactTangentUAngular0, PushOutTangentU), SimdMultiply(ManifoldPoint.SimdContactTangentVAngular0, PushOutTangentV));
817   Объявляет — const FSimdVec3f DDQ1 = SimdAdd(SimdMultiply(ManifoldPoint.SimdContactTangentUAngular1, PushOutTangentU), SimdMultiply(ManifoldPoint.SimdContactTangentVAngular1, PushOutTangentV));
818   Записывает в DP0 значение SimdAdd(DP0, DDP0)
819   Записывает в DQ0 значение SimdAdd(DQ0, DDQ0)
820   Записывает в DP1 значение SimdSubtract(DP1, DDP1)
821   Записывает в DQ1 значение SimdSubtract(DQ1, DDQ1)
827 Вызывает ScatterBodyPositionCorrections(DP0, DQ0, DP1, DQ1, Body0, Body1)
```

<a id="sym-1403359"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SolveVelocityNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 830 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SolveVelocityNoFriction(const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSimdSolverBodyPtr & Body0,const FSimdSolverBodyPtr & Body1,const FSimdRealf & Dt)
```

AST · строки 830–895

```
837 Объявляет — FSimdVec3f V0, W0, V1, W1;
838 Вызывает GatherBodyVelocities(Body0, Body1, V0, W0, V1, W1)
840 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < MaxManifoldPoints; ++ManifoldPointIndex)
842   Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[GetBufferIndex(ManifoldPointIndex)];
851   Объявляет — FSimdSelector ShouldSolveVelocity = SimdOr(SimdGreater(ManifoldPoint.SimdNetPushOutNormal, FSimdRealf::Zero()), SimdLess(ManifoldPoint.SimdContactDeltaNormal, FSimdRealf::Zero()));
852   Записывает в ShouldSolveVelocity значение SimdAnd(ManifoldPoint.IsValid, ShouldSolveVelocity)
859   Объявляет — const FSimdVec3f ContactVelocity0 = SimdAdd(V0, SimdCrossProduct(W0, ManifoldPoint.SimdRelativeContactPoint0));
860   Объявляет — const FSimdVec3f ContactVelocity1 = SimdAdd(V1, SimdCrossProduct(W1, ManifoldPoint.SimdRelativeContactPoint1));
861   Объявляет — const FSimdVec3f ContactVelocity = SimdSubtract(ContactVelocity0, ContactVelocity1);
862   Объявляет — const FSimdRealf ContactVelocityNormal = SimdDotProduct(ContactVelocity, ManifoldPoint.SimdContactNormal);
863   Объявляет — FSimdRealf ContactVelocityErrorNormal = SimdSubtract(ContactVelocityNormal, ManifoldPoint.SimdContactTargetVelocityNormal);
866   Объявляет — FSimdRealf ImpulseNormal = SimdNegate(SimdMultiply(SimdMultiply(SimdStiffness, ManifoldPoint.SimdContactMassNormal), ContactVelocityErrorNormal));
872   Объявляет — const FSimdRealf MinImpulseNormal = SimdMin(SimdDivide(SimdNegate(ManifoldPoint.SimdNetPushOutNormal), Dt), FSimdRealf::Zero());
873   Объявляет — const FSimdSelector ShouldClampImpulse = SimdLess(SimdAdd(ManifoldPoint.SimdNetImpulseNormal, ImpulseNormal), MinImpulseNormal);
874   Объявляет — const FSimdRealf ClampedImpulseNormal = SimdSubtract(MinImpulseNormal, ManifoldPoint.SimdNetImpulseNormal);
875   Записывает в ImpulseNormal значение SimdSelect(ShouldClampImpulse, ClampedImpulseNormal, ImpulseNormal)
878   Записывает в ImpulseNormal значение SimdSelect(ShouldSolveVelocity, ImpulseNormal, FSimdRealf::Zero())
880   Записывает в ManifoldPoint.SimdNetImpulseNormal значение SimdAdd(ManifoldPoint.SimdNetImpulseNormal, ImpulseNormal)
883   Объявляет — const FSimdVec3f Impulse = SimdMultiply(ImpulseNormal, ManifoldPoint.SimdContactNormal);
884   Объявляет — const FSimdVec3f DV0 = SimdMultiply(Impulse, SimdInvM0);
885   Объявляет — const FSimdVec3f DV1 = SimdMultiply(Impulse, SimdInvM1);
886   Объявляет — const FSimdVec3f DW0 = SimdMultiply(ImpulseNormal, ManifoldPoint.SimdContactNormalAngular0);
887   Объявляет — const FSimdVec3f DW1 = SimdMultiply(ImpulseNormal, ManifoldPoint.SimdContactNormalAngular1);
888   Записывает в V0 значение SimdAdd(V0, DV0)
889   Записывает в W0 значение SimdAdd(W0, DW0)
890   Записывает в V1 значение SimdSubtract(V1, DV1)
891   Записывает в W1 значение SimdSubtract(W1, DW1)
894 Вызывает ScatterBodyVelocities(V0, W0, V1, W1, Body0, Body1)
```

<a id="sym-1403360"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SolveVelocityWithFrictionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 897 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SolveVelocityWithFrictionImpl(const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSimdSolverBodyPtr & Body0,const FSimdSolverBodyPtr & Body1,const FSimdRealf & Dt,const FSimd4Realf & FrictionStiffnessScale)
```

AST · строки 897–990

```
905 Объявляет — FSimdVec3f V0, W0, V1, W1;
906 Вызывает GatherBodyVelocities(Body0, Body1, V0, W0, V1, W1)
908 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < MaxManifoldPoints; ++ManifoldPointIndex)
910   Объявляет — FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[GetBufferIndex(ManifoldPointIndex)];
919   Объявляет — FSimdSelector ShouldSolveVelocity = SimdOr(SimdGreater(ManifoldPoint.SimdNetPushOutNormal, FSimdRealf::Zero()), SimdLess(ManifoldPoint.SimdContactDeltaNormal, FSimdRealf::Zero()));
920   Записывает в ShouldSolveVelocity значение SimdAnd(ManifoldPoint.IsValid, ShouldSolveVelocity)
927   Объявляет — const FSimdVec3f ContactVelocity0 = SimdAdd(V0, SimdCrossProduct(W0, ManifoldPoint.SimdRelativeContactPoint0));
928   Объявляет — const FSimdVec3f ContactVelocity1 = SimdAdd(V1, SimdCrossProduct(W1, ManifoldPoint.SimdRelativeContactPoint1));
929   Объявляет — const FSimdVec3f ContactVelocity = SimdSubtract(ContactVelocity0, ContactVelocity1);
930   Объявляет — FSimdRealf ContactVelocityErrorNormal = SimdSubtract(SimdDotProduct(ContactVelocity, ManifoldPoint.SimdContactNormal), ManifoldPoint.SimdContactTargetVelocityNormal);
931   Объявляет — FSimdRealf ContactVelocityErrorTangentU = SimdDotProduct(ContactVelocity, ManifoldPoint.SimdContactTangentU);
932   Объявляет — FSimdRealf ContactVelocityErrorTangentV = SimdDotProduct(ContactVelocity, ManifoldPoint.SimdContactTangentV);
935   Объявляет — const FSimdRealf FrictionStiffness = SimdMultiply(FrictionStiffnessScale, SimdStiffness);
938   Объявляет — FSimdRealf ImpulseNormal = SimdNegate(SimdMultiply(SimdMultiply(SimdStiffness, ManifoldPoint.SimdContactMassNormal), ContactVelocityErrorNormal));
939   Объявляет — FSimdRealf ImpulseTangentU = SimdNegate(SimdMultiply(SimdMultiply(FrictionStiffness, ManifoldPoint.SimdContactMassTangentU), ContactVelocityErrorTangentU));
940   Объявляет — FSimdRealf ImpulseTangentV = SimdNegate(SimdMultiply(SimdMultiply(FrictionStiffness, ManifoldPoint.SimdContactMassTangentV), ContactVelocityErrorTangentV));
943   Объявляет — const FSimdSelector HasFriction = SimdAnd(ShouldSolveVelocity, SimdGreater(SimdVelocityFriction, FSimdRealf::Zero()));
944   Записывает в ImpulseTangentU значение SimdSelect(HasFriction, ImpulseTangentU, FSimdRealf::Zero())
945   Записывает в ImpulseTangentV значение SimdSelect(HasFriction, ImpulseTangentV, FSimdRealf::Zero())
951   Объявляет — const FSimdRealf MinImpulseNormal = SimdMin(SimdNegate(SimdDivide(ManifoldPoint.SimdNetPushOutNormal, Dt)), FSimdRealf::Zero());
952   Объявляет — const FSimdSelector ShouldClampImpulse = SimdLess(SimdAdd(ManifoldPoint.SimdNetImpulseNormal, ImpulseNormal), MinImpulseNormal);
953   Объявляет — const FSimdRealf ClampedImpulseNormal = SimdSubtract(MinImpulseNormal, ManifoldPoint.SimdNetImpulseNormal);
954   Записывает в ImpulseNormal значение SimdSelect(ShouldClampImpulse, ClampedImpulseNormal, ImpulseNormal)
957   Объявляет — const FSimdRealf MaxNetImpulseAndPushOutTangent = SimdAdd(ManifoldPoint.SimdNetImpulseNormal, SimdAdd(ImpulseNormal, SimdDivide(ManifoldPoint.SimdNetPushOutNormal, Dt)));
958   Объявляет — const FSimdRealf MaxImpulseTangent = SimdMax(FSimdRealf::Zero(), SimdMultiply(SimdVelocityFriction, MaxNetImpulseAndPushOutTangent));
959   Объявляет — const FSimdRealf MaxImpulseTangentSq = SimdSquare(MaxImpulseTangent);
960   Объявляет — const FSimdRealf ImpulseTangentSq = SimdAdd(SimdSquare(ImpulseTangentU), SimdSquare(ImpulseTangentV));
961   Объявляет — const FSimdRealf ImpulseTangentScale = SimdMultiply(MaxImpulseTangent, SimdInvSqrt(ImpulseTangentSq));
964   Объявляет — const FSimdSelector ExceededFrictionCone = SimdGreater(ImpulseTangentSq, SimdAdd(MaxImpulseTangentSq, FSimdRealf::Make(UE_SMALL_NUMBER)));
965   Записывает в ImpulseTangentU значение SimdSelect(ExceededFrictionCone, SimdMultiply(ImpulseTangentScale, ImpulseTangentU), ImpulseTangentU)
966   Записывает в ImpulseTangentV значение SimdSelect(ExceededFrictionCone, SimdMultiply(ImpulseTangentScale, ImpulseTangentV), ImpulseTangentV)
969   Записывает в ImpulseNormal значение SimdSelect(ShouldSolveVelocity, ImpulseNormal, FSimdRealf::Zero())
970   Записывает в ImpulseTangentU значение SimdSelect(ShouldSolveVelocity, ImpulseTangentU, FSimdRealf::Zero())
971   Записывает в ImpulseTangentV значение SimdSelect(ShouldSolveVelocity, ImpulseTangentV, FSimdRealf::Zero())
973   Записывает в ManifoldPoint.SimdNetImpulseNormal значение SimdAdd(ManifoldPoint.SimdNetImpulseNormal, ImpulseNormal)
974   Записывает в ManifoldPoint.SimdNetImpulseTangentU значение SimdAdd(ManifoldPoint.SimdNetImpulseTangentU, ImpulseTangentU)
975   Записывает в ManifoldPoint.SimdNetImpulseTangentV значение SimdAdd(ManifoldPoint.SimdNetImpulseTangentU, ImpulseTangentV)
978   Объявляет — const FSimdVec3f Impulse = SimdAdd(SimdMultiply(ImpulseNormal, ManifoldPoint.SimdContactNormal), SimdAdd(SimdMultiply(ImpulseTangentU, ManifoldPoint.SimdContactTangentU), SimdMultiply(ImpulseTangentV, ManifoldPoint.SimdContactTangentV)));
979   Объявляет — const FSimdVec3f DV0 = SimdMultiply(Impulse, SimdInvM0);
980   Объявляет — const FSimdVec3f DV1 = SimdMultiply(Impulse, SimdInvM1);
981   Объявляет — const FSimdVec3f DW0 = SimdAdd(SimdMultiply(ImpulseNormal, ManifoldPoint.SimdContactNormalAngular0), SimdAdd(SimdMultiply(ImpulseTangentU, ManifoldPoint.SimdContactTangentUAngular0), SimdMultiply(ImpulseTangentV, ManifoldPoint.SimdContactTangentVAngular0)));
982   Объявляет — const FSimdVec3f DW1 = SimdAdd(SimdMultiply(ImpulseNormal, ManifoldPoint.SimdContactNormalAngular1), SimdAdd(SimdMultiply(ImpulseTangentU, ManifoldPoint.SimdContactTangentUAngular1), SimdMultiply(ImpulseTangentV, ManifoldPoint.SimdContactTangentVAngular1)));
983   Записывает в V0 значение SimdAdd(V0, DV0)
984   Записывает в W0 значение SimdAdd(W0, DW0)
985   Записывает в V1 значение SimdSubtract(V1, DV1)
986   Записывает в W1 значение SimdSubtract(W1, DW1)
989 Вызывает ScatterBodyVelocities(V0, W0, V1, W1, Body0, Body1)
```

<a id="sym-1403361"></a>

## Chaos::Private::TPBDCollisionSolverSimd::SolveVelocityWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 992 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::SolveVelocityWithFriction(const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer,const FSimdSolverBodyPtr & Body0,const FSimdSolverBodyPtr & Body1,const FSimdRealf & Dt,const FSimd4Realf & FrictionStiffnessScale)
```

AST · строки 992–1009

```
1001 Объявляет — const FSimdSelector HasNonZeroFriction = SimdGreater(SimdVelocityFriction, FSimdRealf::Zero());
1002 Если (!SimdAnyTrue(HasNonZeroFriction))
1004   Вызывает SolveVelocityNoFriction(ManifoldPointsBuffer, Body0, Body1, Dt)
1005   Завершает вызов без значения
1008 Вызывает SolveVelocityWithFrictionImpl(ManifoldPointsBuffer, Body0, Body1, Dt, FrictionStiffnessScale)
```

<a id="sym-1403362"></a>

## Chaos::Private::TPBDCollisionSolverSimd::GetNetPushOut

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1011 · function

```
FSolverVec3 Chaos::Private::TPBDCollisionSolverSimd::GetNetPushOut(const int32 ManifoldPointIndex,const int32 LaneIndex,const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer) const
```

AST · строки 1011–1022

```
1016 Объявляет — const int32 BufferIndex = GetBufferIndex(ManifoldPointIndex);
1017 Объявляет — const FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[BufferIndex];
1019 Возвращает ManifoldPoint.SimdNetPushOutNormal.GetValue(LaneIndex) * ManifoldPoint.SimdContactNormal.GetValue(LaneIndex) + ManifoldPoint.SimdNetPushOutTangentU.GetValue(LaneIndex) * ManifoldPoint.SimdContactTangentU.GetValue(LaneIndex) + ManifoldPoint.SimdNetPushOutTangentV.GetValue(LaneIndex) * ManifoldPoint.SimdContactTangentV.GetValue(LaneIndex)
```

<a id="sym-1403363"></a>

## Chaos::Private::TPBDCollisionSolverSimd::GetNetImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1024 · function

```
FSolverVec3 Chaos::Private::TPBDCollisionSolverSimd::GetNetImpulse(const int32 ManifoldPointIndex,const int32 LaneIndex,const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer) const
```

AST · строки 1024–1035

```
1029 Объявляет — const int32 BufferIndex = GetBufferIndex(ManifoldPointIndex);
1030 Объявляет — const FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[BufferIndex];
1032 Возвращает ManifoldPoint.SimdNetImpulseNormal.GetValue(LaneIndex) * ManifoldPoint.SimdContactNormal.GetValue(LaneIndex) + ManifoldPoint.SimdNetImpulseTangentU.GetValue(LaneIndex) * ManifoldPoint.SimdContactTangentU.GetValue(LaneIndex) + ManifoldPoint.SimdNetImpulseTangentV.GetValue(LaneIndex) * ManifoldPoint.SimdContactTangentV.GetValue(LaneIndex)
```

<a id="sym-1403364"></a>

## Chaos::Private::TPBDCollisionSolverSimd::GetStaticFrictionRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1037 · function

```
FSolverReal Chaos::Private::TPBDCollisionSolverSimd::GetStaticFrictionRatio(const int32 ManifoldPointIndex,const int32 LaneIndex,const TArrayView<FSimdManifoldPoint> & ManifoldPointsBuffer) const
```

AST · строки 1037–1046

```
1042 Объявляет — const int32 BufferIndex = GetBufferIndex(ManifoldPointIndex);
1043 Объявляет — const FSimdManifoldPoint& ManifoldPoint = ManifoldPointsBuffer[BufferIndex];
1045 Возвращает ManifoldPoint.SimdStaticFrictionRatio.GetValue(LaneIndex)
```

<a id="sym-1403365"></a>

## Chaos::Private::TPBDCollisionSolverSimd::GetBufferIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1049 · function

```
int32 Chaos::Private::TPBDCollisionSolverSimd::GetBufferIndex(const int32 ManifoldPointIndex) const
```

AST · строки 1049–1052

```
1051 Возвращает ManifoldPointBeginIndex + ManifoldPointIndex
```

<a id="sym-1403366"></a>

## Chaos::Private::TPBDCollisionSolverSimd::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1054 · function

```
void Chaos::Private::TPBDCollisionSolverSimd::Init()
```

AST · строки 1054–1065

```
1056 Записывает в MaxManifoldPoints значение 0
1057 Записывает в ManifoldPointBeginIndex значение INDEX_NONE
1058 Вызывает SimdNumManifoldPoints.SetValues(0)
1059 Вызывает SimdStaticFriction.SetValues(0)
1060 Вызывает SimdDynamicFriction.SetValues(0)
1061 Вызывает SimdVelocityFriction.SetValues(0)
1062 Вызывает SimdStiffness.SetValues(1)
1063 Вызывает SimdInvM0.SetValues(0)
1064 Вызывает SimdInvM1.SetValues(0)
```

<a id="sym-1403367"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1095 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionNoFriction(const TArrayView<TPBDCollisionSolverSimd<TNumLanes>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<TNumLanes>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<TNumLanes>> & SolverBodies,const FSolverReal Dt,const FSolverReal MaxPushOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403368"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1103 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionWithFriction(const TArrayView<TPBDCollisionSolverSimd<TNumLanes>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<TNumLanes>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<TNumLanes>> & SolverBodies,const FSolverReal Dt,const FSolverReal MaxPushOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403369"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1111 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityNoFriction(const TArrayView<TPBDCollisionSolverSimd<TNumLanes>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<TNumLanes>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<TNumLanes>> & SolverBodies,const FSolverReal Dt)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 174](symbols-1396.md#sym-1395408)

<a id="sym-1403370"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1118 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityWithFriction(const TArrayView<TPBDCollisionSolverSimd<TNumLanes>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<TNumLanes>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<TNumLanes>> & SolverBodies,const FSolverReal Dt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403371"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::CheckISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1124 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::CheckISPC()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395409)

<a id="sym-1403372"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1128 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionNoFriction(const TArrayView<TPBDCollisionSolverSimd<4>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<4>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<4>> & SolverBodies,const FSolverReal Dt,const FSolverReal MaxPushOut)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395405)

<a id="sym-1403373"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1136 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolvePositionWithFriction(const TArrayView<TPBDCollisionSolverSimd<4>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<4>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<4>> & SolverBodies,const FSolverReal Dt,const FSolverReal MaxPushOut)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395406)

<a id="sym-1403374"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1144 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityNoFriction(const TArrayView<TPBDCollisionSolverSimd<4>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<4>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<4>> & SolverBodies,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395407)

<a id="sym-1403375"></a>

## Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverSimd.h, строка 1151 · prototype

```
void Chaos::Private::FPBDCollisionSolverHelperSimd::SolveVelocityWithFriction(const TArrayView<TPBDCollisionSolverSimd<4>> & Solvers,const TArrayView<TPBDCollisionSolverManifoldPointsSimd<4>> & ManifoldPoints,const TArrayView<TSolverBodyPtrPairSimd<4>> & SolverBodies,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395408)

<a id="sym-1403376"></a>

## Chaos::Private::CalculateBodyShockPropagation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionSolverUtilities.h, строка 14 · function

```
bool Chaos::Private::CalculateBodyShockPropagation(const FSolverBody & Body0,const FSolverBody & Body1,const FSolverReal ShockPropagation,FSolverReal & OutShockPropagation0,FSolverReal & OutShockPropagation1)
```

AST · строки 14–43

```
21 Записывает в OutShockPropagation0 значение FSolverReal(1)
22 Записывает в OutShockPropagation1 значение FSolverReal(1)
28 Если (Body0.IsDynamic() && Body1.IsDynamic() && (Body0.Level() != Body1.Level()))
31   Если (Body0.Level() < Body1.Level())
33     Записывает в OutShockPropagation0 значение ShockPropagation
35   Иначе
37     Записывает в OutShockPropagation1 значение ShockPropagation
39   Возвращает true
42 Возвращает false
```

<a id="sym-1403377"></a>

## Chaos::FParticleCollisions::FParticleCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 32 · prototype

```
Chaos::FParticleCollisions::FParticleCollisions()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395410)

<a id="sym-1403378"></a>

## Chaos::FParticleCollisions::~FParticleCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 33 · prototype

```
Chaos::FParticleCollisions::~FParticleCollisions()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395411)

<a id="sym-1403379"></a>

## Chaos::FParticleCollisions::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 35 · function

```
int32 Chaos::FParticleCollisions::Num() const
```

Возвращает результат MidPhases.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MidPhases.Num()
```

<a id="sym-1403380"></a>

## Chaos::FParticleCollisions::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 43 · function

```
void Chaos::FParticleCollisions::Reset()
```

Передаёт управление MidPhases.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает MidPhases.Reset()
```

<a id="sym-1403381"></a>

## Chaos::FParticleCollisions::AddMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 54 · prototype

```
void Chaos::FParticleCollisions::AddMidPhase(FGeometryParticleHandle * InParticle,FParticlePairMidPhase * InMidPhase)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395412)

Комментарий исходника

```
@brief Add a mid phase to the list
We are passing the particle and midphase here rather than just the key because we store a cookie
on the midphase that we want to retrieve, and it has one cookie per particle. 
This could probably be cleaned up a bit...
```

<a id="sym-1403382"></a>

## Chaos::FParticleCollisions::RemoveMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 59 · prototype

```
void Chaos::FParticleCollisions::RemoveMidPhase(FGeometryParticleHandle * InParticle,FParticlePairMidPhase * InMidPhase)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395413)

Комментарий исходника

```
@brief Remove a mid phase
```

<a id="sym-1403383"></a>

## Chaos::FParticleCollisions::GetMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 64 · function

```
FParticlePairMidPhase * Chaos::FParticleCollisions::GetMidPhase(const int32 InIndex)
```

AST · строки 64–71

```
66 Если (MidPhases.IsValidIndex(InIndex))
68   Возвращает MidPhases[InIndex].Value
70 Возвращает nullptr
```

<a id="sym-1403384"></a>

## Chaos::FParticleCollisions::FindMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 78 · function

```
FParticlePairMidPhase * Chaos::FParticleCollisions::FindMidPhase(const uint64 InKey)
```

AST · строки 78–88

```
80 Цикл — for (int32 Index = 0; Index < MidPhases.Num(); ++Index)
82   Если (MidPhases[Index].Key == InKey)
84     Возвращает MidPhases[Index].Value
87 Возвращает nullptr
```

<a id="sym-1403385"></a>

## Chaos::FParticleCollisions::VisitMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 97 · prototype

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitMidPhases(const TLambda & Lambda)
```

[Разбор связанной реализации](symbols-1403.md#sym-1402653)

Комментарий исходника

```
@brief Visit all of the midphases on the particle and call the specified function
@tparam TLambda visitor type with signature ECollisionVisitorResult(FParticlePairMidPhase&)

@note Do not call RemoveMidPhase from the visitor
```

<a id="sym-1403386"></a>

## Chaos::FParticleCollisions::VisitConstMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 106 · prototype

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitConstMidPhases(const TLambda & Lambda) const
```

[Разбор связанной реализации](symbols-1403.md#sym-1402654)

Комментарий исходника

```
@brief Visit all of the midphases on the particle and call the specified function
@tparam TLambda visitor type with signature void(const FParticlePairMidPhase&)

@note Do not call RemoveMidPhase from the visitor
```

<a id="sym-1403387"></a>

## Chaos::FParticleCollisions::VisitCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 115 · prototype

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags=ECollisionVisitorFlags::VisitDefault)
```

[Разбор связанной реализации](symbols-1403.md#sym-1402655)

Комментарий исходника

```
@brief Visit all the collisions on this particle
@tparam TLambda visitor type with signature void(FPBDCollisionConstraint&)

@note do not delete constraint from the lambda. You may disable them though.
```

<a id="sym-1403388"></a>

## Chaos::FParticleCollisions::VisitConstCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticleCollisions.h, строка 124 · prototype

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitConstCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags=ECollisionVisitorFlags::VisitDefault) const
```

[Разбор связанной реализации](symbols-1403.md#sym-1402657)

Комментарий исходника

```
@brief Visit all the collisions on this particle
@tparam TLambda visitor type with signature void(const FPBDCollisionConstraint&)

@note do not delete constraint from the lambda. You may disable them though.
```

<a id="sym-1403389"></a>

## Chaos::FSingleShapePairCollisionDetector::FSingleShapePairCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 54 · prototype

```
Chaos::FSingleShapePairCollisionDetector::FSingleShapePairCollisionDetector(FGeometryParticleHandle * InParticle0,const FPerShapeData * InShape0,FGeometryParticleHandle * InParticle1,const FPerShapeData * InShape1,const Private::FCollisionSortKey & InCollisionSortKey,const EContactShapesType InShapePairType,FParticlePairMidPhase & MidPhase)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395432)

<a id="sym-1403390"></a>

## Chaos::FSingleShapePairCollisionDetector::FSingleShapePairCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 62 · prototype

```
Chaos::FSingleShapePairCollisionDetector::FSingleShapePairCollisionDetector(FSingleShapePairCollisionDetector && R)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395433)

<a id="sym-1403391"></a>

## Chaos::FSingleShapePairCollisionDetector::FSingleShapePairCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 63 · prototype

```
Chaos::FSingleShapePairCollisionDetector::FSingleShapePairCollisionDetector(const FSingleShapePairCollisionDetector & R)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1403392"></a>

## Chaos::FSingleShapePairCollisionDetector::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 64 · prototype

```
FSingleShapePairCollisionDetector & Chaos::FSingleShapePairCollisionDetector::operator =(const FSingleShapePairCollisionDetector & R)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1403393"></a>

## Chaos::FSingleShapePairCollisionDetector::~FSingleShapePairCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 65 · prototype

```
Chaos::FSingleShapePairCollisionDetector::~FSingleShapePairCollisionDetector()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395434)

<a id="sym-1403394"></a>

## Chaos::FSingleShapePairCollisionDetector::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 67 · function

```
const FPBDCollisionConstraint * Chaos::FSingleShapePairCollisionDetector::GetConstraint() const
```

Возвращает результат Constraint.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает Constraint.Get()
```

<a id="sym-1403395"></a>

## Chaos::FSingleShapePairCollisionDetector::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 68 · function

```
FPBDCollisionConstraint * Chaos::FSingleShapePairCollisionDetector::GetConstraint()
```

Возвращает результат Constraint.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает Constraint.Get()
```

<a id="sym-1403396"></a>

## Chaos::FSingleShapePairCollisionDetector::GetParticle0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 69 · function

```
const FGeometryParticleHandle * Chaos::FSingleShapePairCollisionDetector::GetParticle0() const
```

AST · строки 69–69

```
69 Возвращает Particle0
```

<a id="sym-1403397"></a>

## Chaos::FSingleShapePairCollisionDetector::GetParticle0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 70 · function

```
FGeometryParticleHandle * Chaos::FSingleShapePairCollisionDetector::GetParticle0()
```

AST · строки 70–70

```
70 Возвращает Particle0
```

<a id="sym-1403398"></a>

## Chaos::FSingleShapePairCollisionDetector::GetParticle1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 71 · function

```
const FGeometryParticleHandle * Chaos::FSingleShapePairCollisionDetector::GetParticle1() const
```

AST · строки 71–71

```
71 Возвращает Particle1
```

<a id="sym-1403399"></a>

## Chaos::FSingleShapePairCollisionDetector::GetParticle1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 72 · function

```
FGeometryParticleHandle * Chaos::FSingleShapePairCollisionDetector::GetParticle1()
```

AST · строки 72–72

```
72 Возвращает Particle1
```

<a id="sym-1403400"></a>

## Chaos::FSingleShapePairCollisionDetector::GetShape0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 73 · function

```
const FPerShapeData * Chaos::FSingleShapePairCollisionDetector::GetShape0() const
```

AST · строки 73–73

```
73 Возвращает Shape0
```

<a id="sym-1403401"></a>

## Chaos::FSingleShapePairCollisionDetector::GetShape1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 74 · function

```
const FPerShapeData * Chaos::FSingleShapePairCollisionDetector::GetShape1() const
```

AST · строки 74–74

```
74 Возвращает Shape1
```

<a id="sym-1403402"></a>

## Chaos::FSingleShapePairCollisionDetector::IsUsedSince

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 79 · function

```
bool Chaos::FSingleShapePairCollisionDetector::IsUsedSince(const int32 Epoch) const
```

AST · строки 79–82

```
81 Возвращает Constraint.IsValid() && (LastUsedEpoch >= Epoch)
```

<a id="sym-1403403"></a>

## Chaos::FSingleShapePairCollisionDetector::GenerateCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 89 · function

```
int32 Chaos::FSingleShapePairCollisionDetector::GenerateCollision(const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

AST · строки 89–89

```
89 Возвращает GenerateCollision(FRealSingle(Dt), FRealSingle(CullDistance), FVec3f(0), Context)
```

<a id="sym-1403404"></a>

## Chaos::FSingleShapePairCollisionDetector::GenerateCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 91 · prototype

```
int32 Chaos::FSingleShapePairCollisionDetector::GenerateCollision(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395436)

<a id="sym-1403405"></a>

## Chaos::FSingleShapePairCollisionDetector::GenerateCollisionCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 102 · function

```
int32 Chaos::FSingleShapePairCollisionDetector::GenerateCollisionCCD(const bool bEnableCCDSweep,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

AST · строки 102–102

```
102 Возвращает GenerateCollisionCCD(FRealSingle(Dt), FRealSingle(CullDistance), FVec3f(0), bEnableCCDSweep, Context)
```

<a id="sym-1403406"></a>

## Chaos::FSingleShapePairCollisionDetector::GenerateCollisionCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 104 · prototype

```
int32 Chaos::FSingleShapePairCollisionDetector::GenerateCollisionCCD(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const bool bEnableCCDSweep,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395437)

<a id="sym-1403407"></a>

## Chaos::FSingleShapePairCollisionDetector::WakeCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 116 · prototype

```
void Chaos::FSingleShapePairCollisionDetector::WakeCollision(const int32 SleepEpoch,const int32 CurrentEpoch)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395442)

Комментарий исходника

```
@brief Reactivate the constraint
@parame SleepEpoch The tick on which the particle went to sleep.
Only constraints that were active when the particle went to sleep should be reactivated.
```

<a id="sym-1403408"></a>

## Chaos::FSingleShapePairCollisionDetector::SetCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 124 · prototype

```
void Chaos::FSingleShapePairCollisionDetector::SetCollision(const FPBDCollisionConstraint & Constraint,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395443)

Комментарий исходника

```
@brief Set the collision from the parameter and activate it
This is used by the Resim restore functionality
```

<a id="sym-1403409"></a>

## Chaos::FSingleShapePairCollisionDetector::GenerateCollisionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 129 · prototype

```
int32 Chaos::FSingleShapePairCollisionDetector::GenerateCollisionImpl(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395439)

<a id="sym-1403410"></a>

## Chaos::FSingleShapePairCollisionDetector::GenerateCollisionCCDImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 135 · prototype

```
int32 Chaos::FSingleShapePairCollisionDetector::GenerateCollisionCCDImpl(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const bool bEnableCCDSweep,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395440)

<a id="sym-1403411"></a>

## Chaos::FSingleShapePairCollisionDetector::GenerateCollisionProbeImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 142 · prototype

```
int32 Chaos::FSingleShapePairCollisionDetector::GenerateCollisionProbeImpl(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395441)

<a id="sym-1403412"></a>

## Chaos::FSingleShapePairCollisionDetector::DoBoundsOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 152 · prototype

```
bool Chaos::FSingleShapePairCollisionDetector::DoBoundsOverlap(const FRealSingle CullDistance,const FVec3f & RelativeMovement,const int32 CurrentEpoch)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395435)

Комментарий исходника

```
@brief Whether the two shapes are separated by less than CullDistance (i.e., we should run the narrow phase).
Also returns true if bounds checking is disabled (globally or for this pair)
```

<a id="sym-1403413"></a>

## Chaos::FSingleShapePairCollisionDetector::CreateConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 160 · prototype

```
void Chaos::FSingleShapePairCollisionDetector::CreateConstraint(const FReal CullDistance,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395438)

Комментарий исходника

```
@brief Create a constraint
```

<a id="sym-1403414"></a>

## Chaos::FParticlePairMidPhase::CalculateMidPhaseType

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 194 · prototype

```
EParticlePairMidPhaseType Chaos::FParticlePairMidPhase::CalculateMidPhaseType(FGeometryParticleHandle * InParticle0,FGeometryParticleHandle * InParticle1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395446)

<a id="sym-1403415"></a>

## Chaos::FParticlePairMidPhase::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 195 · prototype

```
FParticlePairMidPhase * Chaos::FParticlePairMidPhase::Make(FGeometryParticleHandle * InParticle0,FGeometryParticleHandle * InParticle1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395447)

<a id="sym-1403416"></a>

## Chaos::FParticlePairMidPhase::UE_NONCOPYABLE

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 197 · prototype

```
Chaos::FParticlePairMidPhase::UE_NONCOPYABLE(FParticlePairMidPhase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1403417"></a>

## Chaos::FParticlePairMidPhase::FParticlePairMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 199 · prototype

```
Chaos::FParticlePairMidPhase::FParticlePairMidPhase(const EParticlePairMidPhaseType InMidPhaseType)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395444)

<a id="sym-1403418"></a>

## Chaos::FParticlePairMidPhase::~FParticlePairMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 200 · prototype

```
Chaos::FParticlePairMidPhase::~FParticlePairMidPhase()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395445)

<a id="sym-1403419"></a>

## Chaos::FParticlePairMidPhase::GetMidPhaseType

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 202 · function

```
EParticlePairMidPhaseType Chaos::FParticlePairMidPhase::GetMidPhaseType() const
```

AST · строки 202–205

```
204 Возвращает MidPhaseType
```

<a id="sym-1403420"></a>

## Chaos::FParticlePairMidPhase::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 213 · prototype

```
void Chaos::FParticlePairMidPhase::Init(FGeometryParticleHandle * InParticle0,FGeometryParticleHandle * InParticle1,const Private::FCollisionParticlePairKey & InKey,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395451)

Комментарий исходника

```
@brief Set up the midphase based on the ShapesArrays of the two particles
Only intended to be called once right after constructor. We don't do this work in
the constructor so that we can reduce the time that the lock is held when allocating
new MidPhases.
```

<a id="sym-1403421"></a>

## Chaos::FParticlePairMidPhase::GetParticle0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 219 · function

```
FGeometryParticleHandle * Chaos::FParticlePairMidPhase::GetParticle0() const
```

AST · строки 219–219

```
219 Возвращает Particle0
```

<a id="sym-1403422"></a>

## Chaos::FParticlePairMidPhase::GetParticle1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 221 · function

```
FGeometryParticleHandle * Chaos::FParticlePairMidPhase::GetParticle1() const
```

AST · строки 221–221

```
221 Возвращает Particle1
```

<a id="sym-1403423"></a>

## Chaos::FParticlePairMidPhase::GetKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 223 · function

```
const Private::FCollisionParticlePairKey & Chaos::FParticlePairMidPhase::GetKey() const
```

Границы Ctags · строки 223–223

```
223 Возвращает ParticlePairKey
```

<a id="sym-1403424"></a>

## Chaos::FParticlePairMidPhase::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 225 · function

```
bool Chaos::FParticlePairMidPhase::IsValid() const
```

AST · строки 225–225

```
225 Возвращает (Particle0 != nullptr) && (Particle1 != nullptr)
```

<a id="sym-1403425"></a>

## Chaos::FParticlePairMidPhase::CachePrefetch

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 228 · function

```
void Chaos::FParticlePairMidPhase::CachePrefetch()
```

AST · строки 228–231

```
230 Вызывает FPlatformMisc::PrefetchBlock(this, sizeof(*this))
```

<a id="sym-1403426"></a>

## Chaos::FParticlePairMidPhase::IsUsedSince

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 236 · function

```
bool Chaos::FParticlePairMidPhase::IsUsedSince(const int32 Epoch) const
```

AST · строки 236–239

```
238 Возвращает (LastUsedEpoch >= Epoch)
```

<a id="sym-1403427"></a>

## Chaos::FParticlePairMidPhase::IsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 245 · function

```
bool Chaos::FParticlePairMidPhase::IsSleeping() const
```

AST · строки 245–245

```
245 Возвращает Flags.bIsSleeping
```

<a id="sym-1403428"></a>

## Chaos::FParticlePairMidPhase::SetIsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 252 · prototype

```
void Chaos::FParticlePairMidPhase::SetIsSleeping(const bool bInIsSleeping,const int32 CurrentEpoch)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395456)

Комментарий исходника

```
@brief Update the sleeping state
If this switches the state to Awake, it will reactivate any collisions between the particle pair that
were active when they went to sleep.
```

<a id="sym-1403429"></a>

## Chaos::FParticlePairMidPhase::IsInConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 254 · prototype

```
bool Chaos::FParticlePairMidPhase::IsInConstraintGraph() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395457)

<a id="sym-1403430"></a>

## Chaos::FParticlePairMidPhase::DetachParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 261 · prototype

```
void Chaos::FParticlePairMidPhase::DetachParticle(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395448)

Комментарий исходника

```
@brief Destroy all collisions and prevent this midphasae from being used any more. Called when one of its particles is destoyed.
It will be culled at the next Prune in the CollisionConstraintAllocator. We don't delete it immediately so that we don't
have to remove it from either Particle's ParticleCollisions array (which is O(N) and unnecessary when the particles are being destroyed)
```

<a id="sym-1403431"></a>

## Chaos::FParticlePairMidPhase::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 266 · prototype

```
void Chaos::FParticlePairMidPhase::Reset()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395449)

Комментарий исходника

```
@brief Delete all cached data and collisions. Should be called when a particle changes its shapes
```

<a id="sym-1403432"></a>

## Chaos::FParticlePairMidPhase::ResetModifications

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 271 · prototype

```
void Chaos::FParticlePairMidPhase::ResetModifications()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395450)

<a id="sym-1403433"></a>

## Chaos::FParticlePairMidPhase::GenerateCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 276 · prototype

```
void Chaos::FParticlePairMidPhase::GenerateCollisions(const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395454)

Комментарий исходника

```
@brief Create collision constraints for all colliding shape pairs
```

<a id="sym-1403434"></a>

## Chaos::FParticlePairMidPhase::InjectCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 286 · prototype

```
void Chaos::FParticlePairMidPhase::InjectCollision(const FPBDCollisionConstraint & Constraint,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395455)

Комментарий исходника

```
@brief Copy a collision and activate it
This is used by the Resim system to restore saved colisions. If there is already a matching constraint
it will be overwritten, otherwise a new constraint will be added.
```

<a id="sym-1403435"></a>

## Chaos::FParticlePairMidPhase::VisitCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 295 · prototype

```
ECollisionVisitorResult Chaos::FParticlePairMidPhase::VisitCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags=ECollisionVisitorFlags::VisitDefault)
```

[Разбор связанной реализации](symbols-1403.md#sym-1402651)

Комментарий исходника

```
@brief Call a lambda on each active collision constraint
This includes sleeping constraints, but skips constraints that are were not used on the last awake tick
but are still kept around as an optimization.
@param Visitor functor with signature ECollisionVisitorResult(FPBDCollisionConstraint& Constraint)
```

<a id="sym-1403436"></a>

## Chaos::FParticlePairMidPhase::VisitConstCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 303 · prototype

```
ECollisionVisitorResult Chaos::FParticlePairMidPhase::VisitConstCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags=ECollisionVisitorFlags::VisitDefault) const
```

[Разбор связанной реализации](symbols-1403.md#sym-1402652)

Комментарий исходника

```
@brief Call a lambda on each active collision constraint
@param Visitor functor with signature ECollisionVisitorResult(const FPBDCollisionConstraint& Constraint)
```

<a id="sym-1403437"></a>

## Chaos::FParticlePairMidPhase::GetParticleCollisionsIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 308 · function

```
int32 Chaos::FParticlePairMidPhase::GetParticleCollisionsIndex(FGeometryParticleHandle * InParticle) const
```

AST · строки 308–319

```
310 Вызывает check((InParticle == Particle0) || (InParticle == Particle1))
311 Если (InParticle == Particle0)
313   Возвращает ParticleCollisionsIndex0
315 Иначе
317   Возвращает ParticleCollisionsIndex1
```

<a id="sym-1403438"></a>

## Chaos::FParticlePairMidPhase::SetParticleCollisionsIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 324 · function

```
void Chaos::FParticlePairMidPhase::SetParticleCollisionsIndex(FGeometryParticleHandle * InParticle,const int32 InIndex)
```

AST · строки 324–335

```
326 Вызывает check((InParticle == Particle0) || (InParticle == Particle1))
327 Если (InParticle == Particle0)
329   Записывает в ParticleCollisionsIndex0 значение InIndex
331 Иначе
333   Записывает в ParticleCollisionsIndex1 значение InIndex
```

<a id="sym-1403439"></a>

## Chaos::FParticlePairMidPhase::SetIsActive

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 341 · function

```
void Chaos::FParticlePairMidPhase::SetIsActive(bool bIsActive)
```

AST · строки 341–345

```
343 Записывает в Flags.bIsModified значение true
344 Записывает в Flags.bIsActive значение bIsActive
```

<a id="sym-1403440"></a>

## Chaos::FParticlePairMidPhase::SetCCDIsActive

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 350 · function

```
void Chaos::FParticlePairMidPhase::SetCCDIsActive(bool bCCDIsActive)
```

AST · строки 350–354

```
352 Записывает в Flags.bIsModified значение true
353 Записывает в Flags.bIsCCDActive значение bCCDIsActive
```

<a id="sym-1403441"></a>

## Chaos::FParticlePairMidPhase::SetConvexOptimizationIsActive

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 357 · function

```
void Chaos::FParticlePairMidPhase::SetConvexOptimizationIsActive(bool bSetConvexOptimizationIsActive)
```

AST · строки 357–360

```
359 Вызывает SetConvexOptimizationIsActive(bSetConvexOptimizationIsActive, [](FPBDCollisionConstraint*) {})
```

<a id="sym-1403442"></a>

## Chaos::FParticlePairMidPhase::SetConvexOptimizationIsActive::__anon816633790102

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 359 · function

```
Chaos::FParticlePairMidPhase::SetConvexOptimizationIsActive::__anon816633790102(FPBDCollisionConstraint*)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — []
359 Пустое тело функции.
```

<a id="sym-1403443"></a>

## Chaos::FParticlePairMidPhase::SetConvexOptimizationIsActive

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 368 · function

```
void Chaos::FParticlePairMidPhase::SetConvexOptimizationIsActive(bool bSetConvexOptimizationIsActive,TFunctionRef<void (FPBDCollisionConstraint *)> OnDestroyingCollision)
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1403444"></a>

## Chaos::FParticlePairMidPhase::IsCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 373 · function

```
bool Chaos::FParticlePairMidPhase::IsCCD() const
```

AST · строки 373–376

```
375 Возвращает Flags.bIsCCD
```

<a id="sym-1403445"></a>

## Chaos::FParticlePairMidPhase::IsCCDActive

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 381 · function

```
bool Chaos::FParticlePairMidPhase::IsCCDActive() const
```

AST · строки 381–384

```
383 Возвращает Flags.bIsCCDActive
```

<a id="sym-1403446"></a>

## Chaos::FParticlePairMidPhase::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 388 · prototype

```
void Chaos::FParticlePairMidPhase::ResetImpl()
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403447"></a>

## Chaos::FParticlePairMidPhase::BuildDetectorsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 394 · prototype

```
void Chaos::FParticlePairMidPhase::BuildDetectorsImpl()
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403448"></a>

## Chaos::FParticlePairMidPhase::GenerateCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 396 · prototype

```
int32 Chaos::FParticlePairMidPhase::GenerateCollisionsImpl(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const FCollisionContext & Context)
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403449"></a>

## Chaos::FParticlePairMidPhase::WakeCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 402 · prototype

```
void Chaos::FParticlePairMidPhase::WakeCollisionsImpl(const int32 CurrentEpoch)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403450"></a>

## Chaos::FParticlePairMidPhase::InjectCollisionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 404 · prototype

```
void Chaos::FParticlePairMidPhase::InjectCollisionImpl(const FPBDCollisionConstraint & Constraint,const FCollisionContext & Context)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403451"></a>

## Chaos::FParticlePairMidPhase::ShouldEnableCCDSweep

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 411 · prototype

```
bool Chaos::FParticlePairMidPhase::ShouldEnableCCDSweep(const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395452)

Комментарий исходника

```
@brief Decide whether we should have CCD enabled on this constraint
@return true if CCD is enabled this tick, false otherwise
This may return false, even for collisions on CCD-enabled bodies when the bodies are moving slowly
```

<a id="sym-1403452"></a>

## Chaos::FParticlePairMidPhase::InitThresholds

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 413 · prototype

```
void Chaos::FParticlePairMidPhase::InitThresholds()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395453)

<a id="sym-1403453"></a>

## Chaos::FParticlePairMidPhase::FFlags::FFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 418 · function

```
Chaos::FParticlePairMidPhase::FFlags::FFlags()
```

AST · строки 418–418

```
418 Инициализирует — : Bits(0)
418 Пустое тело функции.
```

<a id="sym-1403454"></a>

## Chaos::FShapePairParticlePairMidPhase::FShapePairParticlePairMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 467 · prototype

```
Chaos::FShapePairParticlePairMidPhase::FShapePairParticlePairMidPhase()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395459)

<a id="sym-1403455"></a>

## Chaos::FShapePairParticlePairMidPhase::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 469 · prototype

```
void Chaos::FShapePairParticlePairMidPhase::ResetImpl()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395460)

<a id="sym-1403456"></a>

## Chaos::FShapePairParticlePairMidPhase::BuildDetectorsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 470 · prototype

```
void Chaos::FShapePairParticlePairMidPhase::BuildDetectorsImpl()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395461)

<a id="sym-1403457"></a>

## Chaos::FShapePairParticlePairMidPhase::GenerateCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 473 · prototype

```
int32 Chaos::FShapePairParticlePairMidPhase::GenerateCollisionsImpl(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395463)

<a id="sym-1403458"></a>

## Chaos::FShapePairParticlePairMidPhase::WakeCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 479 · prototype

```
void Chaos::FShapePairParticlePairMidPhase::WakeCollisionsImpl(const int32 CurrentEpoch)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395464)

<a id="sym-1403459"></a>

## Chaos::FShapePairParticlePairMidPhase::InjectCollisionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 481 · prototype

```
void Chaos::FShapePairParticlePairMidPhase::InjectCollisionImpl(const FPBDCollisionConstraint & Constraint,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395465)

<a id="sym-1403460"></a>

## Chaos::FShapePairParticlePairMidPhase::TryAddShapePair

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 484 · prototype

```
void Chaos::FShapePairParticlePairMidPhase::TryAddShapePair(const FPerShapeData * Shape0,const int32 ShapeIndex0,const FPerShapeData * Shape1,const int32 ShapeIndex1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395462)

<a id="sym-1403461"></a>

## Chaos::FGenericParticlePairMidPhase::FGenericParticlePairMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 511 · prototype

```
Chaos::FGenericParticlePairMidPhase::FGenericParticlePairMidPhase()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395466)

<a id="sym-1403462"></a>

## Chaos::FGenericParticlePairMidPhase::~FGenericParticlePairMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 512 · prototype

```
Chaos::FGenericParticlePairMidPhase::~FGenericParticlePairMidPhase()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395467)

<a id="sym-1403463"></a>

## Chaos::FGenericParticlePairMidPhase::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 514 · prototype

```
void Chaos::FGenericParticlePairMidPhase::ResetImpl()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395468)

<a id="sym-1403464"></a>

## Chaos::FGenericParticlePairMidPhase::BuildDetectorsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 515 · prototype

```
void Chaos::FGenericParticlePairMidPhase::BuildDetectorsImpl()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395470)

<a id="sym-1403465"></a>

## Chaos::FGenericParticlePairMidPhase::GenerateCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 518 · prototype

```
int32 Chaos::FGenericParticlePairMidPhase::GenerateCollisionsImpl(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395471)

<a id="sym-1403466"></a>

## Chaos::FGenericParticlePairMidPhase::WakeCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 524 · prototype

```
void Chaos::FGenericParticlePairMidPhase::WakeCollisionsImpl(const int32 CurrentEpoch)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395494)

<a id="sym-1403467"></a>

## Chaos::FGenericParticlePairMidPhase::InjectCollisionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 526 · prototype

```
void Chaos::FGenericParticlePairMidPhase::InjectCollisionImpl(const FPBDCollisionConstraint & Constraint,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395495)

<a id="sym-1403468"></a>

## Chaos::FGenericParticlePairMidPhase::GenerateCollisionsBVHBVH

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 530 · prototype

```
void Chaos::FGenericParticlePairMidPhase::GenerateCollisionsBVHBVH(FGeometryParticleHandle * ParticleA,const Private::FImplicitBVH * BVHA,FGeometryParticleHandle * ParticleB,const Private::FImplicitBVH * BVHB,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395472)

Комментарий исходника

```
BVH on ParticleA versus BVH on ParticleB
```

<a id="sym-1403469"></a>

## Chaos::FGenericParticlePairMidPhase::GenerateCollisionsBVHImplicitHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 536 · prototype

```
void Chaos::FGenericParticlePairMidPhase::GenerateCollisionsBVHImplicitHierarchy(FGeometryParticleHandle * ParticleA,const Private::FImplicitBVH * BVHA,FGeometryParticleHandle * ParticleB,const FImplicitObject * RootImplicitB,const Private::FConvexOptimizer * ConvexOptimizerB,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395476)

Комментарий исходника

```
BVH on ParticleA versus implicit hierarchy of ParticleB
```

<a id="sym-1403470"></a>

## Chaos::FGenericParticlePairMidPhase::GenerateCollisionsImplicitHierarchyImplicitHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 542 · prototype

```
void Chaos::FGenericParticlePairMidPhase::GenerateCollisionsImplicitHierarchyImplicitHierarchy(FGeometryParticleHandle * ParticleA,const FImplicitObject * RootImplicitA,const Private::FConvexOptimizer * ConvexOptimizerA,FGeometryParticleHandle * ParticleB,const FImplicitObject * RootImplicitB,const Private::FConvexOptimizer * ConvexOptimizerB,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395478)

Комментарий исходника

```
Implicit hierarchy of particle A versus implicit hierarchy of ParticleB (used when no BVH present on either)
```

<a id="sym-1403471"></a>

## Chaos::FGenericParticlePairMidPhase::GenerateCollisionsBVHImplicitLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 548 · prototype

```
void Chaos::FGenericParticlePairMidPhase::GenerateCollisionsBVHImplicitLeaf(FGeometryParticleHandle * ParticleA,const Private::FImplicitBVH * BVHA,FGeometryParticleHandle * ParticleB,const FImplicitObject * ImplicitB,const FShapeInstance * ShapeInstanceB,const FRigidTransform3 & RelativeTransformB,const int32 LeafObjectIndexB,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395481)

Комментарий исходника

```
BVH on particle A versus a Leaf Implicit of ParticleB
```

<a id="sym-1403472"></a>

## Chaos::FGenericParticlePairMidPhase::GenerateCollisionsImplicitLeafImplicitLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 554 · prototype

```
void Chaos::FGenericParticlePairMidPhase::GenerateCollisionsImplicitLeafImplicitLeaf(FGeometryParticleHandle * ParticleA,const FImplicitObject * ImplicitA,const FShapeInstance * ShapeInstanceA,const FRigidTransform3 ParticleWorldTransformA,const FRigidTransform3 & RelativeTransformA,const int32 LeafObjectIndexA,FGeometryParticleHandle * ParticleB,const FImplicitObject * ImplicitB,const FShapeInstance * ShapeInstanceB,const FRigidTransform3 ParticleWorldTransformB,const FRigidTransform3 & RelativeTransformB,const int32 LeafObjectIndexB,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395484)

Комментарий исходника

```
Leaf Implicit on ParticleA versus Leaf Implicit of ParticleB
```

<a id="sym-1403473"></a>

## Chaos::FGenericParticlePairMidPhase::DoBoundsOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 560 · prototype

```
bool Chaos::FGenericParticlePairMidPhase::DoBoundsOverlap(const FImplicitObject * ImplicitA,const FRigidTransform3 & ParticleWorldTransformA,const FRigidTransform3 & ShapeRelativeTransformA,const FImplicitObject * ImplicitB,const FRigidTransform3 & ParticleWorldTransformB,const FRigidTransform3 & ShapeRelativeTransformB,const Private::FImplicitBoundsTestFlags BoundsTestFlags,const FRealSingle DistanceCheckSize,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395485)

Комментарий исходника

```
A bounds check between two implicits
```

<a id="sym-1403474"></a>

## Chaos::FGenericParticlePairMidPhase::FindOrCreateConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 565 · prototype

```
FPBDCollisionConstraint * Chaos::FGenericParticlePairMidPhase::FindOrCreateConstraint(FGeometryParticleHandle * InParticle0,const FImplicitObject * InImplicit0,const int32 InImplicitId0,const FShapeInstance * InShape0,const FBVHParticles * InBVHParticles0,const FRigidTransform3 & InShapeRelativeTransform0,FGeometryParticleHandle * InParticle1,const FImplicitObject * InImplicit1,const int32 InImplicitId1,const FShapeInstance * InShape1,const FBVHParticles * InBVHParticles1,const FRigidTransform3 & InShapeRelativeTransform1,const FReal CullDistance,const EContactShapesType ShapePairType,const bool bUseManifold,const bool bEnableSweep,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395486)

<a id="sym-1403475"></a>

## Chaos::FGenericParticlePairMidPhase::FindConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 570 · prototype

```
FPBDCollisionConstraint * Chaos::FGenericParticlePairMidPhase::FindConstraint(const FParticlePairMidPhaseCollisionKey & CollisionKey)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395487)

<a id="sym-1403476"></a>

## Chaos::FGenericParticlePairMidPhase::CreateConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 572 · prototype

```
FPBDCollisionConstraint * Chaos::FGenericParticlePairMidPhase::CreateConstraint(FGeometryParticleHandle * Particle0,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,const FBVHParticles * BVHParticles0,const FRigidTransform3 & ShapeRelativeTransform0,FGeometryParticleHandle * Particle1,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,const FBVHParticles * BVHParticles1,const FRigidTransform3 & ShapeRelativeTransform1,const FParticlePairMidPhaseCollisionKey & CollisionKey,const Private::FCollisionSortKey & CollisionSortKey,const FReal CullDistance,const EContactShapesType ShapePairType,const bool bInUseManifold,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395488)

<a id="sym-1403477"></a>

## Chaos::FGenericParticlePairMidPhase::ProcessNewConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 578 · prototype

```
int32 Chaos::FGenericParticlePairMidPhase::ProcessNewConstraints(const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395490)

<a id="sym-1403478"></a>

## Chaos::FGenericParticlePairMidPhase::PruneConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 580 · prototype

```
void Chaos::FGenericParticlePairMidPhase::PruneConstraints(const int32 CurrentEpoch)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395493)

<a id="sym-1403479"></a>

## Chaos::FGenericParticlePairMidPhase::UpdateCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 582 · prototype

```
bool Chaos::FGenericParticlePairMidPhase::UpdateCollision(FPBDCollisionConstraint * Constraint,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395491)

<a id="sym-1403480"></a>

## Chaos::FGenericParticlePairMidPhase::UpdateCollisionCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 584 · prototype

```
bool Chaos::FGenericParticlePairMidPhase::UpdateCollisionCCD(FPBDCollisionConstraint * Constraint,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395492)

<a id="sym-1403481"></a>

## Chaos::FGenericParticlePairMidPhase::SetConvexOptimizationIsActive

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 586 · prototype

```
void Chaos::FGenericParticlePairMidPhase::SetConvexOptimizationIsActive(bool bSetConvexOptimizationIsActive,TFunctionRef<void (FPBDCollisionConstraint *)> OnDestroyingCollision)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395469)

<a id="sym-1403482"></a>

## Chaos::FSphereApproximationParticlePairMidPhase::FSphereApproximationParticlePairMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 600 · prototype

```
Chaos::FSphereApproximationParticlePairMidPhase::FSphereApproximationParticlePairMidPhase()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395496)

<a id="sym-1403483"></a>

## Chaos::FSphereApproximationParticlePairMidPhase::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 602 · prototype

```
void Chaos::FSphereApproximationParticlePairMidPhase::ResetImpl()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395497)

<a id="sym-1403484"></a>

## Chaos::FSphereApproximationParticlePairMidPhase::BuildDetectorsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 603 · prototype

```
void Chaos::FSphereApproximationParticlePairMidPhase::BuildDetectorsImpl()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395498)

<a id="sym-1403485"></a>

## Chaos::FSphereApproximationParticlePairMidPhase::GenerateCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 606 · prototype

```
int32 Chaos::FSphereApproximationParticlePairMidPhase::GenerateCollisionsImpl(const FRealSingle Dt,const FRealSingle CullDistance,const FVec3f & RelativeMovement,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395500)

<a id="sym-1403486"></a>

## Chaos::FSphereApproximationParticlePairMidPhase::WakeCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 612 · prototype

```
void Chaos::FSphereApproximationParticlePairMidPhase::WakeCollisionsImpl(const int32 CurrentEpoch)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395501)

<a id="sym-1403487"></a>

## Chaos::FSphereApproximationParticlePairMidPhase::InjectCollisionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 614 · prototype

```
void Chaos::FSphereApproximationParticlePairMidPhase::InjectCollisionImpl(const FPBDCollisionConstraint & Constraint,const FCollisionContext & Context)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395502)

<a id="sym-1403488"></a>

## Chaos::FSphereApproximationParticlePairMidPhase::InitSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ParticlePairMidPhase.h, строка 616 · prototype

```
void Chaos::FSphereApproximationParticlePairMidPhase::InitSphere(const FGeometryParticleHandle * InParticle,FImplicitSphere3 & OutSphere)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395499)

<a id="sym-1403489"></a>

## Chaos::Private::SATConvexTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SATConvexTriangle.h, строка 16 · function

```
bool Chaos::Private::SATConvexTriangle(const ConvexType & Convex,const FTriangle & Triangle,const FVec3 & TriangleNormal,const FReal CullDistanceSq,Private::FConvexContactPoint & OutContactPoint)
```

AST · строки 16–280

```
19 Объявляет — const FReal NormalTolerance = FReal(1.e-8);
20 Объявляет — const FReal NormalToleranceSq = NormalTolerance * NormalTolerance;
21 Объявляет — const FReal InvalidPhi = FReal(-1.e10);
24 Объявляет — const FVec3& TriN = TriangleNormal;
25 Объявляет — const FVec3 TriC = Triangle.GetCentroid();
32 Объявляет — FMemMark Mark(FMemStack::Get());
33 Объявляет — TArray<FReal, TMemStackAllocator<alignof(FReal)>> ConvexVertexDs;
34 Вызывает ConvexVertexDs.SetNum(Convex.NumVertices())
35 Объявляет — TArrayView<FReal> ConvexVertexDsView = MakeArrayView(ConvexVertexDs);
38 Объявляет — FReal TriPlaneDMin, TriPlaneDMax;
39 Объявляет — int32 ConvexVertexIndexMin, ConvexVertexIndexMax;
40 Вызывает Private::ProjectOntoAxis(Convex, TriN, TriC, TriPlaneDMin, TriPlaneDMax, ConvexVertexIndexMin, ConvexVertexIndexMax, &ConvexVertexDsView)
43 Если (Utilities::SignedSquare(TriPlaneDMin) > CullDistanceSq)
46   Возвращает false
48 Если (TriPlaneDMax < FReal(0))
51   Возвращает false
60 Объявляет — FVec3 ConvexPlaneN = FVec3(0);
61 Объявляет — FVec3 ConvexPlaneX = FVec3(0);
62 Объявляет — FReal ConvexPlaneDMin = InvalidPhi;
63 Объявляет — int32 ConvexPlaneIndexMin = INDEX_NONE;
64 Объявляет — int32 ConvexPlaneTriangleIndexMin = INDEX_NONE;
65 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < Convex.NumPlanes(); ++PlaneIndex)
67   Объявляет — FVec3 ConN, ConX;
68   Вызывает Convex.GetPlaneNX(PlaneIndex, ConN, ConX)
70   Объявляет — FReal DMin, DMax;
71   Объявляет — int32 IndexMin, IndexMax;
72   Вызывает Private::ProjectOntoAxis(Triangle, ConN, ConX, DMin, DMax, IndexMin, IndexMax)
84   Если (Utilities::SignedSquare(DMin) > CullDistanceSq)
87     Возвращает false
90   Если (DMin > ConvexPlaneDMin)
92     Записывает в ConvexPlaneN значение ConN
93     Записывает в ConvexPlaneX значение ConX
94     Записывает в ConvexPlaneDMin значение DMin
95     Записывает в ConvexPlaneIndexMin значение PlaneIndex
96     Записывает в ConvexPlaneTriangleIndexMin значение IndexMin
105 Объявляет — FReal TriVertexConvexDMin0 = FVec3::DotProduct(Triangle.GetVertex(0) - ConvexPlaneX, ConvexPlaneN);
106 Объявляет — FReal TriVertexConvexDMin1 = FVec3::DotProduct(Triangle.GetVertex(1) - ConvexPlaneX, ConvexPlaneN);
107 Объявляет — FReal TriVertexConvexDMin2 = FVec3::DotProduct(Triangle.GetVertex(2) - ConvexPlaneX, ConvexPlaneN);
108 Объявляет — FReal TriEdgeConvexDMin[3] = { FMath::Min(TriVertexConvexDMin2, TriVertexConvexDMin0), FMath::Min(TriVertexConvexDMin0, TriVertexConvexDMin1), FMath::Min(TriVertexConvexDMin1, TriVertexConvexDMin2), };
115 Объявляет — FReal ConvexWinding = Convex.GetWindingOrder();
116 Объявляет — FVec3 EdgeEdgeN = FVec3(0);
117 Объявляет — FReal EdgeEdgeDMin = InvalidPhi;
118 Объявляет — int32 ConvexEdgeIndexMin = INDEX_NONE;
119 Объявляет — int32 TriEdgeIndexMin = INDEX_NONE;
120 Цикл — for (int32 ConvexEdgeLoopIndex = 0; ConvexEdgeLoopIndex < Convex.NumEdges(); ++ConvexEdgeLoopIndex)
123   Объявляет — const int32 ConvexEdgeIndex = (ConvexWinding >= 0) ? ConvexEdgeLoopIndex : Convex.NumEdges() - ConvexEdgeLoopIndex - 1;
124   Объявляет — const int32 ConvexEdgeVIndex0 = (ConvexWinding >= 0) ? 0 : 1;
125   Объявляет — const int32 ConvexEdgeVIndex1 = (ConvexWinding >= 0) ? 1 : 0;
128   Объявляет — const int32 ConvexEdgeVertexIndex0 = Convex.GetEdgeVertex(ConvexEdgeIndex, ConvexEdgeVIndex0);
129   Объявляет — const int32 ConvexEdgeVertexIndex1 = Convex.GetEdgeVertex(ConvexEdgeIndex, ConvexEdgeVIndex1);
130   Объявляет — const FReal FaceConvexD0 = ConvexVertexDs[ConvexEdgeVertexIndex0];
131   Объявляет — const FReal FaceConvexD1 = ConvexVertexDs[ConvexEdgeVertexIndex1];
132   Если ((Utilities::SignedSquare(FaceConvexD0) > CullDistanceSq) && (Utilities::SignedSquare(FaceConvexD1) > CullDistanceSq))
134     Переходит к следующей итерации — continue;
138   Объявляет — const FVec3 ConvexEdgeV0 = Convex.GetVertex(ConvexEdgeVertexIndex0);
139   Объявляет — const FVec3 ConvexEdgeV1 = Convex.GetVertex(ConvexEdgeVertexIndex1);
142   Объявляет — const int32 ConvexEdgePlaneIndexA = Convex.GetEdgePlane(ConvexEdgeIndex, 0);
143   Объявляет — const int32 ConvexEdgePlaneIndexB = Convex.GetEdgePlane(ConvexEdgeIndex, 1);
144   Объявляет — const FVec3 ConvexEdgePlaneNormalA = Convex.GetPlane(ConvexEdgePlaneIndexA).Normal();
145   Объявляет — const FVec3 ConvexEdgePlaneNormalB = Convex.GetPlane(ConvexEdgePlaneIndexB).Normal();
147   Цикл — for (int32 TriEdgeIndex = 0; TriEdgeIndex < 3; ++TriEdgeIndex)
150     Если (Utilities::SignedSquare(TriEdgeConvexDMin[TriEdgeIndex]) > CullDistanceSq)
152       Переходит к следующей итерации — continue;
156     Объявляет — const FVec3& TriEdgeV0 = Triangle.GetVertex(TriEdgeIndex);
157     Объявляет — const FVec3& TriEdgeV1 = (TriEdgeIndex == 2) ? Triangle.GetVertex(0) : Triangle.GetVertex(TriEdgeIndex + 1);
163     Если (!IsOnMinkowskiSumConvexTriangle(ConvexEdgePlaneNormalA, ConvexEdgePlaneNormalB, ConvexEdgeV1 - ConvexEdgeV0, -TriN, TriEdgeV1 - TriEdgeV0))
165       Переходит к следующей итерации — continue;
171     Объявляет — FVec3 Axis = FVec3::CrossProduct(ConvexEdgeV1 - ConvexEdgeV0, TriEdgeV1 - TriEdgeV0);
172     Объявляет — const FReal AxisLenSq = Axis.SizeSquared();
175     Объявляет — const FReal Sign = FVec3::DotProduct(TriEdgeV0 - TriC, Axis);
176     Если (Sign < FReal(0))
178       Записывает в Axis значение -Axis
188     Объявляет — const FReal ScaledSeparation = FVec3::DotProduct(ConvexEdgeV0 - TriEdgeV0, Axis);
192     Объявляет — const FReal ScaledSeparationSq = ScaledSeparation * FMath::Abs(ScaledSeparation);
193     Объявляет — const FReal ScaledCullDistanceSq = CullDistanceSq * AxisLenSq;
194     Если (ScaledSeparationSq > ScaledCullDistanceSq)
196       Возвращает false
200     Объявляет — const FReal ScaledEdgeEdgeDMinSq = EdgeEdgeDMin * FMath::Abs(EdgeEdgeDMin) * AxisLenSq;
201     Если (ScaledSeparationSq > ScaledEdgeEdgeDMinSq)
204       Объявляет — const FReal AxisInvLen = FMath::InvSqrt(AxisLenSq);
205       Записывает в EdgeEdgeDMin значение ScaledSeparation * AxisInvLen
206       Записывает в EdgeEdgeN значение Axis * AxisInvLen
207       Записывает в ConvexEdgeIndexMin значение ConvexEdgeIndex
208       Записывает в TriEdgeIndexMin значение TriEdgeIndex
216 Объявляет — const FReal TriFaceBias = FReal(1.e-2);
217 Если ((TriPlaneDMin != InvalidPhi) && (TriPlaneDMin + TriFaceBias > ConvexPlaneDMin) && (TriPlaneDMin + TriFaceBias > EdgeEdgeDMin))
220   Объявляет — const FReal SeparatingDistance = TriPlaneDMin;
221   Объявляет — FVec3 SeparatingAxis = TriN;
223   Объявляет — const FVec3 ConvexContactPoint = Convex.GetVertex(ConvexVertexIndexMin);
224   Объявляет — const FVec3 TriangleContactPoint = ConvexContactPoint - SeparatingAxis * SeparatingDistance;
225   Записывает в OutContactPoint.ShapeContactPoints[0] значение ConvexContactPoint
226   Записывает в OutContactPoint.ShapeContactPoints[1] значение TriangleContactPoint
227   Записывает в OutContactPoint.ShapeContactNormal значение SeparatingAxis
228   Записывает в OutContactPoint.Phi значение SeparatingDistance
229   Возвращает true
232 Если ((ConvexPlaneDMin != InvalidPhi) && (ConvexPlaneDMin > EdgeEdgeDMin))
235   Объявляет — const FReal SeparatingDistance = ConvexPlaneDMin;
236   Объявляет — FVec3 SeparatingAxis = -ConvexPlaneN;
238   Объявляет — const FVec3 TriangleContactPoint = Triangle.GetVertex(ConvexPlaneTriangleIndexMin);
239   Объявляет — const FVec3 ConvexContactPoint = TriangleContactPoint + SeparatingAxis * SeparatingDistance;
240   Записывает в OutContactPoint.ShapeContactPoints[0] значение ConvexContactPoint
241   Записывает в OutContactPoint.ShapeContactPoints[1] значение TriangleContactPoint
242   Записывает в OutContactPoint.ShapeContactNormal значение SeparatingAxis
243   Записывает в OutContactPoint.Phi значение SeparatingDistance
244   Возвращает true
247 Если (EdgeEdgeDMin != InvalidPhi)
251   Объявляет — const FReal SeparatingDistance = EdgeEdgeDMin;
252   Объявляет — FVec3 SeparatingAxis = EdgeEdgeN;
255   Объявляет — const int32 ConvexEdgeVIndex0 = (ConvexWinding >= 0) ? 0 : 1;
256   Объявляет — const int32 ConvexEdgeVIndex1 = (ConvexWinding >= 0) ? 1 : 0;
257   Объявляет — const int32 ConvexEdgeVertexIndex0 = Convex.GetEdgeVertex(ConvexEdgeIndexMin, ConvexEdgeVIndex0);
258   Объявляет — const int32 ConvexEdgeVertexIndex1 = Convex.GetEdgeVertex(ConvexEdgeIndexMin, ConvexEdgeVIndex1);
259   Объявляет — const FVec3 ConvexEdgeV0 = Convex.GetVertex(ConvexEdgeVertexIndex0);
260   Объявляет — const FVec3 ConvexEdgeV1 = Convex.GetVertex(ConvexEdgeVertexIndex1);
263   Объявляет — const FVec3& TriEdgeV0 = Triangle.GetVertex(TriEdgeIndexMin);
264   Объявляет — const FVec3& TriEdgeV1 = (TriEdgeIndexMin == 2) ? Triangle.GetVertex(0) : Triangle.GetVertex(TriEdgeIndexMin + 1);
266   Объявляет — FReal ConvexEdgeT, TriEdgeT;
267   Объявляет — FVec3 ConvexContactPoint, TriangleContactPoint;
268   Вызывает Utilities::NearestPointsOnLineSegments(ConvexEdgeV0, ConvexEdgeV1, TriEdgeV0, TriEdgeV1, ConvexEdgeT, TriEdgeT, ConvexContactPoint, TriangleContactPoint)
270   Записывает в OutContactPoint.ShapeContactPoints[0] значение ConvexContactPoint
271   Записывает в OutContactPoint.ShapeContactPoints[1] значение TriangleContactPoint
272   Записывает в OutContactPoint.ShapeContactNormal значение SeparatingAxis
273   Записывает в OutContactPoint.Phi значение SeparatingDistance
274   Возвращает true
278 Вызывает ensureMsgf(false, TEXT("SATConvexTriangle failed to select a feature"))
279 Возвращает false
```

<a id="sym-1403490"></a>

## Chaos::Private::FSimQueryDataParticleFilter::FSimQueryDataParticleFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 37 · prototype

```
Chaos::Private::FSimQueryDataParticleFilter::FSimQueryDataParticleFilter(const Filter::FQueryFilterData & InFilterData)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395504)

<a id="sym-1403491"></a>

## Chaos::Private::FSimQueryDataParticleFilter::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 39 · function

```
bool Chaos::Private::FSimQueryDataParticleFilter::operator ()(const FGeometryParticleHandle * InParticleHandle) const
```

Возвращает результат ApplyFilter с аргументами InParticleHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает ApplyFilter(InParticleHandle)
```

<a id="sym-1403492"></a>

## Chaos::Private::FSimQueryDataParticleFilter::ApplyFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 45 · prototype

```
bool Chaos::Private::FSimQueryDataParticleFilter::ApplyFilter(const FGeometryParticleHandle * InParticleHandle) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395505)

<a id="sym-1403493"></a>

## Chaos::Private::FSimQueryDataShapeFilter::FSimQueryDataShapeFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 56 · prototype

```
Chaos::Private::FSimQueryDataShapeFilter::FSimQueryDataShapeFilter(const Filter::FQueryFilterData & InFilterData,bool bInDetectSimple,bool bInDetectComplex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395506)

<a id="sym-1403494"></a>

## Chaos::Private::FSimQueryDataShapeFilter::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 58 · function

```
bool Chaos::Private::FSimQueryDataShapeFilter::operator ()(const FPerShapeData * InShape,const FImplicitObject * InImplicit) const
```

Возвращает результат ApplyFilter с аргументами InShape, InImplicit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает ApplyFilter(InShape, InImplicit)
```

<a id="sym-1403495"></a>

## Chaos::Private::FSimQueryDataShapeFilter::ApplyFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 64 · prototype

```
bool Chaos::Private::FSimQueryDataShapeFilter::ApplyFilter(const FPerShapeData * InShape,const FImplicitObject * InImplicit) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395507)

<a id="sym-1403496"></a>

## Chaos::Private::FSimQueryDataShapeFilter::FFlags::FFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 68 · function

```
Chaos::Private::FSimQueryDataShapeFilter::FFlags::FFlags()
```

AST · строки 68–68

```
68 Инициализирует — : Bits(0)
68 Пустое тело функции.
```

<a id="sym-1403497"></a>

## Chaos::Private::SimRaycastImplicit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 89 · prototype

```
bool Chaos::Private::SimRaycastImplicit(const FSimRaycastRay & InRay,const FImplicitObject * InImplicit,const FRigidTransform3 & InImplicitTransform,FSimRaycastHit & InOutHit)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395503)

Комментарий исходника

```
Cast a ray against an implicit object with the specified transform.
@param InRay The ray info
@param InImplicit The implicit object to raycast against
@param InImplicitTransform The world space transform of the implicit object
@param InOutHit The raycast output. If InOutHit alreday contains a valid hit, then it will be left unchanged if the new hit is not before it
@return true if the ray hits the implicit object, false otherwise
```

<a id="sym-1403498"></a>

## Chaos::Private::SimRaycastBatchFirstHits

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimRaycast.h, строка 105 · prototype

```
bool Chaos::Private::SimRaycastBatchFirstHits(ISpatialAcceleration<FAccelerationStructureHandle,FReal,3> * SpatialAcceleration,const TArrayView<const Private::FSimRaycastRay> & InRays,const Filter::FQueryFilterData & QueryFilterData,const bool bDetectSimple,const bool bDetectComplex,const TArrayView<Private::FSimRaycastHit> & OutHits)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395508)

Комментарий исходника

```
Cast a set of rays. This is intended to be used as an example - see the implementation for
how to write your own raycasts. This version only visits the SpatialAcceleration once
using the aggregate bounds of all of the rays in InRays. It is well suited to running
multiple closely located short raycasts, but will likely underperform for long off-axis raycasts
because of the way it collects objects in the raycast bounds.

@param InRays The batch of rays to cast. They should be fairly close together with a "reasonable" bounds for perf reasons.
@param QueryFilterData The filter to reject shapes.
@param bDetectSimple Whether to detect simple collision shapes.
@param bDetectComplex Whether to detect complex collision shapes.
@param OutHits The results of the raycasts. Must contain one and only one entry per input ray.
@return true is any of the rays hit something, false otherwise.
```

<a id="sym-1403499"></a>

## Chaos::Private::FSimSweepParticleHit::FSimSweepParticleHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 20 · function

```
Chaos::Private::FSimSweepParticleHit::FSimSweepParticleHit()
```

AST · строки 20–23

```
21 Инициализирует — : HitParticle(nullptr)
22 Пустое тело функции.
```

<a id="sym-1403500"></a>

## Chaos::Private::FSimSweepParticleHit::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 25 · function

```
void Chaos::Private::FSimSweepParticleHit::Init()
```

Выполняет присваивание HitParticle из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в HitParticle значение nullptr
```

<a id="sym-1403501"></a>

## Chaos::Private::FSimSweepParticleHit::IsHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 30 · function

```
bool Chaos::Private::FSimSweepParticleHit::IsHit() const
```

Результат определяет оператор != для левого операнда HitParticle и правого операнда nullptr.

AST · строки 30–33

```
32 Возвращает HitParticle != nullptr
```

<a id="sym-1403502"></a>

## Chaos::Private::FSimOverlapParticleShape::FSimOverlapParticleShape

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 69 · function

```
Chaos::Private::FSimOverlapParticleShape::FSimOverlapParticleShape()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1403503"></a>

## Chaos::Private::TSimSweepSQVisitor::TSimSweepSQVisitor

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 92 · function

```
Chaos::Private::TSimSweepSQVisitor::TSimSweepSQVisitor(const TVisitor & InVisitor)
```

AST · строки 92–95

```
93 Инициализирует — : Visitor(InVisitor)
94 Пустое тело функции.
```

<a id="sym-1403504"></a>

## Chaos::Private::TSimSweepSQVisitor::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 97 · function

```
bool Chaos::Private::TSimSweepSQVisitor::Overlap(const FVisitorData & Instance)
```

Возвращает результат CallVisitor с аргументами Instance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает CallVisitor(Instance)
```

<a id="sym-1403505"></a>

## Chaos::Private::TSimSweepSQVisitor::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 102 · function

```
bool Chaos::Private::TSimSweepSQVisitor::Sweep(const FVisitorData & Instance,FQueryFastData & CurData)
```

Возвращает результат CallVisitor с аргументами Instance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает CallVisitor(Instance)
```

<a id="sym-1403506"></a>

## Chaos::Private::TSimSweepSQVisitor::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 107 · function

```
bool Chaos::Private::TSimSweepSQVisitor::Raycast(const FVisitorData & Instance,FQueryFastData & CurData)
```

Возвращает результат CallVisitor с аргументами Instance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает CallVisitor(Instance)
```

<a id="sym-1403507"></a>

## Chaos::Private::TSimSweepSQVisitor::CallVisitor

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 112 · function

```
bool Chaos::Private::TSimSweepSQVisitor::CallVisitor(const FVisitorData & Instance)
```

AST · строки 112–117

```
114 Объявляет — FGeometryParticleHandle* Particle = Instance.Payload.GetGeometryParticleHandle_PhysicsThread();
115 Вызывает Visitor(Particle)
116 Возвращает true
```

<a id="sym-1403508"></a>

## Chaos::Private::SimOverlapBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 132 · function

```
void Chaos::Private::SimOverlapBounds(ISpatialAcceleration<FAccelerationStructureHandle,FReal,3> * SpatialAcceleration,const FAABB3 & QueryBounds,TParticleFilter & ParticleFilter,TShapeFilter & ShapeFilter,TOverlapCollector & OverlapCollector)
```

AST · строки 132–189

```
139 Объявляет — FImplicitBox3 QueryBox(QueryBounds.Min(), QueryBounds.Max());
142 Объявляет — const auto& ProcessParticle = [&QueryBox, &ParticleFilter, &ShapeFilter, &OverlapCollector] (const FGeometryParticleHandle* OtherParticle) -> void { // Check the particle filter to see if we should process this particle pair if (ParticleFilter(OtherParticle)) { // The particle transform const FRigidTransform3 OtherWorldTransform = OtherParticle->GetTransformXR(); for (const TUniquePtr<FPerShapeData>& OtherShape : OtherParticle->ShapesArray()) { const FImplicitObject* OtherImplicit = OtherShape->GetLeafGeometry(); // Check the filter to see if we want to process this shape pair const bool bOverlapShape = ShapeFilter(OtherShape.Get(), OtherImplicit); if (bOverlapShape) { const FRigidTransform3 OtherShapeWorldTransform = FRigidTransform3(OtherShape->GetLeafRelativeTransform()) * OtherWorldTransform; const bool bOverlapHit = OverlapQuery( *OtherImplicit, OtherShapeWorldTransform, QueryBox, FRigidTransform3::Identity, 0/*Thickness*/, nullptr); // If we have a hit, pass it to the collector if (bOverlapHit) { FSimOverlapParticleShape Overlap; Overlap.HitParticle = OtherParticle; Overlap.HitShape = OtherShape.Get(); Overlap.ShapeWorldTransform = OtherShapeWorldTransform; OverlapCollector(Overlap); } } } } };
187 Объявляет — TSimSweepSQVisitor SpatialAcclerationVisitor(ProcessParticle);
188 Вызывает SpatialAcceleration->Overlap(QueryBounds, SpatialAcclerationVisitor)
```

<a id="sym-1403509"></a>

## Chaos::Private::SimOverlapBounds::__anond035c59b0102

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 146 · function

```
void Chaos::Private::SimOverlapBounds::__anond035c59b0102(const FGeometryParticleHandle* OtherParticle)
```

Лямбда AST · строки 146–184

```
143 Захват лямбды — [&QueryBox, &ParticleFilter, &ShapeFilter, &OverlapCollector]
148 Если (ParticleFilter(OtherParticle))
151   Объявляет — const FRigidTransform3 OtherWorldTransform = OtherParticle->GetTransformXR();
152   Перебор — for (const TUniquePtr<FPerShapeData>& OtherShape : OtherParticle->ShapesArray())
154     Объявляет — const FImplicitObject* OtherImplicit = OtherShape->GetLeafGeometry();
157     Объявляет — const bool bOverlapShape = ShapeFilter(OtherShape.Get(), OtherImplicit);
159     Если (bOverlapShape)
161       Объявляет — const FRigidTransform3 OtherShapeWorldTransform = FRigidTransform3(OtherShape->GetLeafRelativeTransform()) * OtherWorldTransform;
163       Объявляет — const bool bOverlapHit = OverlapQuery( *OtherImplicit, OtherShapeWorldTransform, QueryBox, FRigidTransform3::Identity, 0/*Thickness*/, nullptr);
172       Если (bOverlapHit)
174         Объявляет — FSimOverlapParticleShape Overlap;
175         Записывает в Overlap.HitParticle значение OtherParticle
176         Записывает в Overlap.HitShape значение OtherShape.Get()
177         Записывает в Overlap.ShapeWorldTransform значение OtherShapeWorldTransform
179         Вызывает OverlapCollector(Overlap)
```

<a id="sym-1403510"></a>

## Chaos::Private::SimSweepParticlePair

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 215 · function

```
void Chaos::Private::SimSweepParticlePair(const FGeometryParticleHandle * SweptParticle,const FGeometryParticleHandle * OtherParticle,const FVec3 & StartPos,const FRotation3 & Rot,const FVec3 & Dir,const FReal Length,TShapeFilter & ShapeFilter,THitCollector & HitCollector)
```

AST · строки 215–276

```
226 Объявляет — const FRigidTransform3 SweptWorldTransform = FRigidTransform3(StartPos, Rot);
227 Объявляет — const FRigidTransform3 OtherWorldTransform = OtherParticle->GetTransformXR();
230 Объявляет — FSimSweepParticleHit Hit;
231 Записывает в Hit.HitParticle значение OtherParticle
234 Перебор — for (const TUniquePtr<FPerShapeData>& SweptShape : SweptParticle->ShapesArray())
236   Объявляет — const FImplicitObject* SweptImplicit = SweptShape->GetLeafGeometry();
237   Объявляет — const FRigidTransform3 SweptShapeWorldTransform = FRigidTransform3(SweptShape->GetLeafRelativeTransform()) * SweptWorldTransform;
239   Перебор — for (const TUniquePtr<FPerShapeData>& OtherShape : OtherParticle->ShapesArray())
241     Объявляет — const FImplicitObject* OtherImplicit = OtherShape->GetLeafGeometry();
244     Объявляет — const bool bSweepShape = ShapeFilter(SweptShape.Get(), SweptImplicit, OtherShape.Get(), OtherImplicit);
246     Если (bSweepShape)
248       Объявляет — const FRigidTransform3 OtherShapeWorldTransform = FRigidTransform3(OtherShape->GetLeafRelativeTransform()) * OtherWorldTransform;
250       Объявляет — const bool bSweepHit = SweepQuery( *OtherImplicit, OtherShapeWorldTransform, *SweptImplicit, SweptShapeWorldTransform, Dir, Length, Hit.HitDistance, Hit.HitPosition, Hit.HitNormal, Hit.HitFaceIndex, Hit.HitFaceNormal, 0/*Thickness*/, true/*bComputeMTD*/);
266       Если (bSweepHit)
269         Записывает в Hit.HitTOI значение (Hit.HitDistance > 0) ? (Hit.HitDistance / Length) : 0
271         Вызывает HitCollector(Dir, Length, Hit)
```

<a id="sym-1403511"></a>

## Chaos::Private::SimSweepParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 305 · function

```
void Chaos::Private::SimSweepParticle(ISpatialAcceleration<FAccelerationStructureHandle,FReal,3> * SpatialAcceleration,const FGeometryParticleHandle * SweptParticle,const FVec3 & StartPos,const FRotation3 & Rot,const FVec3 & Dir,const FReal Length,TParticleFilter & ParticleFilter,TShapeFilter & ShapeFilter,THitCollector & HitCollector)
```

AST · строки 305–357

```
317 Если (!SweptParticle->HasBounds())
319   Завершает вызов без значения
323 Если (Length < UE_SMALL_NUMBER)
325   Завершает вызов без значения
330 Объявляет — const auto& ProcessParticlePair = [SweptParticle, &StartPos, &Dir, &Length, &Rot, &ParticleFilter, &ShapeFilter, &HitCollector] (const FGeometryParticleHandle* OtherParticle) -> void { // We cannot hit ourself if (OtherParticle != SweptParticle) { // Check the particle filter to see if we should process this particle pair if (ParticleFilter(SweptParticle, OtherParticle)) { // Do the sweep SimSweepParticlePair(SweptParticle, OtherParticle, StartPos, Rot, Dir, Length, ShapeFilter, HitCollector); } } };
349 Объявляет — const FAABB3 TransformedParticleBounds = SweptParticle->GetGeometry()->CalculateTransformedBounds(FRigidTransform3(StartPos, Rot));
350 Объявляет — const FVec3 BoundsExtents = FReal(0.5) * TransformedParticleBounds.Extents();
351 Объявляет — const FVec3 BoundsStartPos = TransformedParticleBounds.Center();
355 Объявляет — TSimSweepSQVisitor SpatialAcclerationVisitor(ProcessParticlePair);
356 Вызывает SpatialAcceleration->Sweep(BoundsStartPos, Dir, Length, BoundsExtents, SpatialAcclerationVisitor)
```

<a id="sym-1403512"></a>

## Chaos::Private::SimSweepParticle::__anond035c59b0202

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 334 · function

```
void Chaos::Private::SimSweepParticle::__anond035c59b0202(const FGeometryParticleHandle* OtherParticle)
```

Лямбда AST · строки 334–345

```
331 Захват лямбды — [SweptParticle, &StartPos, &Dir, &Length, &Rot, &ParticleFilter, &ShapeFilter, &HitCollector]
336 Если (OtherParticle != SweptParticle)
339   Если (ParticleFilter(SweptParticle, OtherParticle))
342     Вызывает SimSweepParticlePair(SweptParticle, OtherParticle, StartPos, Rot, Dir, Length, ShapeFilter, HitCollector)
```

<a id="sym-1403513"></a>

## Chaos::Private::FSimSweepParticleFilterBroadPhase::FSimSweepParticleFilterBroadPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 367 · function

```
Chaos::Private::FSimSweepParticleFilterBroadPhase::FSimSweepParticleFilterBroadPhase(FIgnoreCollisionManager * InIgnoreCollisionManager)
```

AST · строки 367–370

```
368 Инициализирует — : IgnoreCollisionManager(InIgnoreCollisionManager)
369 Пустое тело функции.
```

<a id="sym-1403514"></a>

## Chaos::Private::FSimSweepParticleFilterBroadPhase::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 372 · function

```
bool Chaos::Private::FSimSweepParticleFilterBroadPhase::operator ()(const FGeometryParticleHandle * SweptParticle,const FGeometryParticleHandle * OtherParticle)
```

Возвращает результат ParticlePairBroadPhaseFilter с аргументами SweptParticle, OtherParticle, IgnoreCollisionManager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает ParticlePairBroadPhaseFilter(SweptParticle, OtherParticle, IgnoreCollisionManager)
```

<a id="sym-1403515"></a>

## Chaos::Private::FSimSweepShapeFilterNarrowPhase::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 388 · function

```
bool Chaos::Private::FSimSweepShapeFilterNarrowPhase::operator ()(const FPerShapeData * SweptShape,const FImplicitObject * SweptImplicit,const FPerShapeData * OtherShape,const FImplicitObject * OtherImplicit)
```

AST · строки 388–394

```
390 Объявляет — const EImplicitObjectType SweptImplicitType = SweptImplicit ? GetInnerType(SweptImplicit->GetType()) : ImplicitObjectType::Unknown;
391 Объявляет — const EImplicitObjectType OtherImplicitType = OtherImplicit ? GetInnerType(OtherImplicit->GetType()) : ImplicitObjectType::Unknown;
393 Возвращает ShapePairNarrowPhaseFilter(SweptImplicitType, SweptShape, OtherImplicitType, OtherShape)
```

<a id="sym-1403516"></a>

## Chaos::Private::FSimSweepCollectorFirstHit::FSimSweepCollectorFirstHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 411 · function

```
Chaos::Private::FSimSweepCollectorFirstHit::FSimSweepCollectorFirstHit(const FReal InHitDistanceEqualTolerance,FSimSweepParticleHit & OutFirstHit)
```

AST · строки 411–416

```
412 Инициализирует — : FirstHit(OutFirstHit) , HitDistanceEqualTolerance(InHitDistanceEqualTolerance)
415 Вызывает Init()
```

<a id="sym-1403517"></a>

## Chaos::Private::FSimSweepCollectorFirstHit::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 421 · function

```
bool Chaos::Private::FSimSweepCollectorFirstHit::operator ()(const FVec3 & Dir,const FReal Length,const FSimSweepParticleHit & InHit)
```

AST · строки 421–425

```
423 Вызывает ProcessHit(Dir, Length, InHit)
424 Возвращает true
```

<a id="sym-1403518"></a>

## Chaos::Private::FSimSweepCollectorFirstHit::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 427 · function

```
void Chaos::Private::FSimSweepCollectorFirstHit::Init()
```

Передаёт управление FirstHit.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает FirstHit.Init()
```

<a id="sym-1403519"></a>

## Chaos::Private::FSimSweepCollectorFirstHit::IsHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 432 · function

```
bool Chaos::Private::FSimSweepCollectorFirstHit::IsHit() const
```

Возвращает результат FirstHit.IsHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает FirstHit.IsHit()
```

<a id="sym-1403520"></a>

## Chaos::Private::FSimSweepCollectorFirstHit::GetFirstHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 437 · function

```
const FSimSweepParticleHit & Chaos::Private::FSimSweepCollectorFirstHit::GetFirstHit() const
```

Границы Ctags · строки 437–441

```
439 Вызывает check(IsHit())
440 Возвращает FirstHit
```

<a id="sym-1403521"></a>

## Chaos::Private::FSimSweepCollectorFirstHit::ProcessHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 444 · function

```
void Chaos::Private::FSimSweepCollectorFirstHit::ProcessHit(const FVec3 & Dir,const FReal Length,const FSimSweepParticleHit & InHit)
```

AST · строки 444–468

```
446 Если (!FirstHit.IsHit() || (InHit.HitDistance < FirstHit.HitDistance + HitDistanceEqualTolerance))
449   Если (FirstHit.IsHit() && FMath::IsNearlyEqual(InHit.HitDistance, FirstHit.HitDistance))
451     Объявляет — const FReal ExistingDotNormal = FVec3::DotProduct(Dir, FirstHit.HitNormal);
452     Объявляет — const FReal NewDotNormal = FVec3::DotProduct(Dir, InHit.HitNormal);
453     Если (NewDotNormal < ExistingDotNormal)
455       Записывает в FirstHit значение InHit
457     Завершает вызов без значения
462   Если ((InHit.HitDistance > 0) || (FVec3::DotProduct(InHit.HitNormal, Dir) < 0))
464     Записывает в FirstHit значение InHit
465     Завершает вызов без значения
```

<a id="sym-1403522"></a>

## Chaos::Private::SimSweepParticleFirstHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 494 · prototype

```
bool Chaos::Private::SimSweepParticleFirstHit(ISpatialAcceleration<FAccelerationStructureHandle,FReal,3> * SpatialAcceleration,FIgnoreCollisionManager * IgnoreCollisionManager,const FGeometryParticleHandle * SweptParticle,const FVec3 & StartPos,const FRotation3 & Rot,const FVec3 & Dir,const FReal Length,FSimSweepParticleHit & OutHit,const FReal InHitDistanceEqualTolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395511)

Комментарий исходника

```
Sweep a particle to find the first impact with another particle that the particle would normally collide with 
according to the sim filter data on the particles.

@param SpatialAcceleration The spatial acceleration structure used in the broadphase
@param IgnoreCollisionManager The ignore collision manager used in the main broadphase (or null)
@param SweptParticle The particle to be swept
@param StartPos The start position of the particle to be swept
@param Rot The rotation to use for the sweep
@param Dir The direction of the sweep (must be normalized)
@param Length The sweep length
@param OutHit Output set to the first hit if there was one, otherwise invalidated.

@return true if there was a hit, otherwise false

@note This call SimSweepParticle with the FSimSweepParticleFilterCollidable and FSimSweepShapeFilterCollidable filter policies,
and the FSimSweepCollectorFirstHit hit collector. If these policies are not what you want, you can create your own policies 
and/or collector (e.g., to collect all hits) and use SimSweepParticle directly.
```

<a id="sym-1403523"></a>

## Chaos::Private::SimOverlapBoundsAll

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SimSweep.h, строка 509 · prototype

```
bool Chaos::Private::SimOverlapBoundsAll(ISpatialAcceleration<FAccelerationStructureHandle,FReal,3> * SpatialAcceleration,const FAABB3 & QueryBounds,TArray<FSimOverlapParticleShape> & Overlaps)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395512)

Комментарий исходника

```
Collect all the shapes that overlap a bounding box.
@todo(chaos): Add a few more options like Complex vs Simple collection
```

<a id="sym-1403524"></a>

## Chaos::Private::ParticlePairCollisionAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 44 · function

```
bool Chaos::Private::ParticlePairCollisionAllowed(const FGeometryParticleHandle * Particle1,const FGeometryParticleHandle * Particle2,const FIgnoreCollisionManager & IgnoreCollisionManager,const bool bIsResimming,bool & bOutSwapOrder)
```

AST · строки 44–178

```
51 Записывает в bOutSwapOrder значение false
53 Если (!ParticlePairBroadPhaseFilter(Particle1, Particle2, &IgnoreCollisionManager))
55   Возвращает false
58 Объявляет — bool bIsMovingKinematic1 = false;
59 Объявляет — bool bIsDynamicAwake1 = false;
60 Объявляет — bool bIsDynamicAsleep1 = false;
61 Объявляет — const FPBDRigidParticleHandle* Rigid1 = Particle1->CastToRigidParticle();
62 Если (Rigid1 != nullptr)
64   Записывает в bIsMovingKinematic1 значение Rigid1->IsMovingKinematic()
65   Записывает в bIsDynamicAsleep1 значение Rigid1->IsDynamic() && Rigid1->IsSleeping()
66   Записывает в bIsDynamicAwake1 значение Rigid1->IsDynamic() && !Rigid1->IsSleeping()
66   Операция — ;
69 Объявляет — bool bIsMovingKinematic2 = false;
70 Объявляет — bool bIsDynamicAwake2 = false;
71 Объявляет — bool bIsDynamicAsleep2 = false;
72 Объявляет — const FPBDRigidParticleHandle* Rigid2 = Particle2->CastToRigidParticle();
73 Если (Rigid2 != nullptr)
75   Записывает в bIsMovingKinematic2 значение Rigid2->IsMovingKinematic()
76   Записывает в bIsDynamicAsleep2 значение Rigid2->IsDynamic() && Rigid2->IsSleeping()
77   Записывает в bIsDynamicAwake2 значение Rigid2->IsDynamic() && !Rigid2->IsSleeping()
81 Объявляет — const bool bIsParticle1Preferred = AreParticlesInPreferredOrder(Particle1, Particle2);
83 Объявляет — bool bAcceptParticlePair = false;
84 Если (!bIsResimming)
95   Если (bIsDynamicAwake1)
97     Если (bIsDynamicAwake2)
99       Записывает в bAcceptParticlePair значение bIsParticle1Preferred
101     Иначе
103       Записывает в bAcceptParticlePair значение true
111   Иначе
111     Если (bIsDynamicAsleep1)
113       Записывает в bAcceptParticlePair значение bIsMovingKinematic2
119     Иначе
119       Если (bIsMovingKinematic1)
121         Записывает в bAcceptParticlePair значение bIsDynamicAsleep2
125       Иначе
129 Иначе
139   Объявляет — const bool bIsParticle2Desynced = bIsResimming && (Particle2->SyncState() == ESyncState::HardDesync);
140   Объявляет — const bool bIsKinematic1 = !bIsDynamicAwake1 && !bIsDynamicAsleep1;
141   Объявляет — const bool bIsKinematic2 = !bIsDynamicAwake2 && !bIsDynamicAsleep2;
144   Если ((bIsDynamicAwake1 && !bIsDynamicAwake2) || (bIsDynamicAsleep1 && bIsKinematic2))
146     Записывает в bAcceptParticlePair значение true
152   Если (!bIsDynamicAwake1 && bIsDynamicAwake2)
154     Записывает в bAcceptParticlePair значение !bIsParticle2Desynced
158   Иначе
158     Если (bIsDynamicAwake1 && bIsDynamicAwake2)
160       Записывает в bAcceptParticlePair значение bIsParticle1Preferred || !bIsParticle2Desynced
163     Иначе
163       Если (bIsKinematic1 && bIsDynamicAsleep2)
165         Записывает в bAcceptParticlePair значение !bIsParticle2Desynced
172 Если (bAcceptParticlePair)
174   Записывает в bOutSwapOrder значение ShouldSwapParticleOrder((bIsDynamicAwake1 || bIsDynamicAsleep1), (bIsDynamicAwake2 || bIsDynamicAsleep2), bIsParticle1Preferred)
177 Возвращает bAcceptParticlePair
```

<a id="sym-1403525"></a>

## Chaos::Private::FBroadPhaseOverlap::FBroadPhaseOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 186 · function

```
Chaos::Private::FBroadPhaseOverlap::FBroadPhaseOverlap()
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-1403526"></a>

## Chaos::Private::FBroadPhaseOverlap::FBroadPhaseOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 190 · function

```
Chaos::Private::FBroadPhaseOverlap::FBroadPhaseOverlap(FGeometryParticleHandle * Particle0,FGeometryParticleHandle * Particle1,const int32 InSearchParticleIndex)
```

AST · строки 190–195

```
191 Инициализирует — : Particles{ Particle0, Particle1 } , SearchParticleIndex(InSearchParticleIndex) , bCollisionsEnabled(true)
194 Пустое тело функции.
```

<a id="sym-1403527"></a>

## Chaos::Private::FBroadPhaseOverlap::ApplyFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 197 · function

```
void Chaos::Private::FBroadPhaseOverlap::ApplyFilter(const FIgnoreCollisionManager & IgnoreCollisionManager,const bool bIsResimming)
```

AST · строки 197–208

```
199 Объявляет — bool bSwapOrder = false;
201 Записывает в bCollisionsEnabled значение Private::ParticlePairCollisionAllowed(Particles[0], Particles[1], IgnoreCollisionManager, bIsResimming, bSwapOrder)
203 Если (bSwapOrder)
205   Вызывает Swap(Particles[0], Particles[1])
206   Записывает в SearchParticleIndex значение 1 - SearchParticleIndex
```

<a id="sym-1403528"></a>

## Chaos::Private::FBroadPhaseContext::FBroadPhaseContext

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 221 · function

```
Chaos::Private::FBroadPhaseContext::FBroadPhaseContext()
```

AST · строки 221–223

```
222 Пустое тело функции.
```

<a id="sym-1403529"></a>

## Chaos::Private::FBroadPhaseContext::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 225 · function

```
void Chaos::Private::FBroadPhaseContext::Reset()
```

AST · строки 225–230

```
227 Вызывает Overlaps.Reset()
228 Вызывает MidPhases.Reset()
229 Вызывает CollisionContext.Reset()
```

<a id="sym-1403530"></a>

## Chaos::Private::FSimOverlapVisitor::FSimOverlapVisitor

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 242 · function

```
Chaos::Private::FSimOverlapVisitor::FSimOverlapVisitor(FGeometryParticleHandle * ParticleHandle,Private::FBroadPhaseContext & InContext)
```

AST · строки 242–247

```
243 Инициализирует — : Context(InContext) , ParticleUniqueIdx(ParticleHandle ? ParticleHandle->UniqueIdx() : FUniqueIdx(0)) , AccelerationHandle(ParticleHandle)
246 Пустое тело функции.
```

<a id="sym-1403531"></a>

## Chaos::Private::FSimOverlapVisitor::FSimOverlapVisitor

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 250 · function

```
Chaos::Private::FSimOverlapVisitor::FSimOverlapVisitor(FGeometryParticleHandle * ParticleHandle,const FCollisionFilterData & InSimFilterData,Private::FBroadPhaseContext & InContext)
```

AST · строки 250–253

```
251 Инициализирует — : FSimOverlapVisitor(ParticleHandle, InContext)
252 Пустое тело функции.
```

<a id="sym-1403532"></a>

## Chaos::Private::FSimOverlapVisitor::VisitOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 255 · function

```
bool Chaos::Private::FSimOverlapVisitor::VisitOverlap(const TSpatialVisitorData<FAccelerationStructureHandle> & Instance)
```

AST · строки 255–263

```
257 Объявляет — FGeometryParticleHandle* Particle1 = AccelerationHandle.GetGeometryParticleHandle_PhysicsThread();
258 Объявляет — FGeometryParticleHandle* Particle2 = Instance.Payload.GetGeometryParticleHandle_PhysicsThread();
260 Вызывает Context.Overlaps.Emplace(Particle1, Particle2, 0)
262 Возвращает true
```

<a id="sym-1403533"></a>

## Chaos::Private::FSimOverlapVisitor::VisitSweep

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 265 · function

```
bool Chaos::Private::FSimOverlapVisitor::VisitSweep(TSpatialVisitorData<FAccelerationStructureHandle>,FQueryFastData & CurData)
```

AST · строки 265–269

```
267 Вызывает check(false)
268 Возвращает false
```

<a id="sym-1403534"></a>

## Chaos::Private::FSimOverlapVisitor::VisitRaycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 271 · function

```
bool Chaos::Private::FSimOverlapVisitor::VisitRaycast(TSpatialVisitorData<FAccelerationStructureHandle>,FQueryFastData & CurData)
```

AST · строки 271–275

```
273 Вызывает check(false)
274 Возвращает false
```

<a id="sym-1403535"></a>

## Chaos::Private::FSimOverlapVisitor::GetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 278 · function

```
const void * Chaos::Private::FSimOverlapVisitor::GetQueryData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 278–278

```
278 Возвращает nullptr
```

<a id="sym-1403536"></a>

## Chaos::Private::FSimOverlapVisitor::GetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 281 · function

```
const void * Chaos::Private::FSimOverlapVisitor::GetSimData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 281–281

```
281 Возвращает nullptr
```

<a id="sym-1403537"></a>

## Chaos::Private::FSimOverlapVisitor::ShouldIgnore

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 283 · function

```
bool Chaos::Private::FSimOverlapVisitor::ShouldIgnore(const TSpatialVisitorData<FAccelerationStructureHandle> & Instance) const
```

AST · строки 283–286

```
285 Возвращает Instance.Payload.UniqueIdx() == ParticleUniqueIdx
```

<a id="sym-1403538"></a>

## Chaos::Private::FSimOverlapVisitor::GetQueryPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 288 · function

```
const void * Chaos::Private::FSimOverlapVisitor::GetQueryPayload() const
```

Применяет унарный оператор & к AccelerationHandle и возвращает результат.

AST · строки 288–291

```
290 Возвращает &AccelerationHandle
```

<a id="sym-1403539"></a>

## Chaos::Private::FSimOverlapVisitor::HasBlockingHit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 293 · function

```
bool Chaos::Private::FSimOverlapVisitor::HasBlockingHit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 293–296

```
295 Возвращает false
```

<a id="sym-1403540"></a>

## Chaos::Private::FSimOverlapVisitor::PrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 298 · function

```
bool Chaos::Private::FSimOverlapVisitor::PrePreFilter(const FAccelerationStructureHandle & Payload) const
```

AST · строки 298–305

```
300 Если (ShouldIgnore(Payload))
302   Возвращает true
304 Возвращает Payload.PrePreFilter(AccelerationHandle)
```

<a id="sym-1403541"></a>

## Chaos::FSpatialAccelerationBroadPhase::FSpatialAccelerationBroadPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 325 · function

```
Chaos::FSpatialAccelerationBroadPhase::FSpatialAccelerationBroadPhase(const FPBDRigidsSOAs & InParticles)
```

AST · строки 325–331

```
326 Инициализирует — : Particles(InParticles) , SpatialAcceleration(nullptr) , NumActiveBroadphaseContexts(0) , bNeedsResim(false)
330 Пустое тело функции.
```

<a id="sym-1403542"></a>

## Chaos::FSpatialAccelerationBroadPhase::GetBroadToNarrowTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 333 · prototype

```
const TArray<UE::Tasks::FTask> & Chaos::FSpatialAccelerationBroadPhase::GetBroadToNarrowTasks() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395516)

<a id="sym-1403543"></a>

## Chaos::FSpatialAccelerationBroadPhase::SetSpatialAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 335 · function

```
void Chaos::FSpatialAccelerationBroadPhase::SetSpatialAcceleration(const FAccelerationStructure * InSpatialAcceleration)
```

Выполняет присваивание SpatialAcceleration из InSpatialAcceleration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в SpatialAcceleration значение InSpatialAcceleration
```

<a id="sym-1403544"></a>

## Chaos::FSpatialAccelerationBroadPhase::ProduceOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 343 · prototype

```
void Chaos::FSpatialAccelerationBroadPhase::ProduceOverlaps(FReal Dt,Private::FCollisionConstraintAllocator * Allocator,const FCollisionDetectorSettings & Settings,IResimCacheBase * ResimCache)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395517)

Комментарий исходника

```
Generate all overlapping pairs and spawn a midphase object to handle collisions for each of them
```

<a id="sym-1403545"></a>

## Chaos::FSpatialAccelerationBroadPhase::ProduceCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 352 · prototype

```
void Chaos::FSpatialAccelerationBroadPhase::ProduceCollisions(FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395519)

Комментарий исходника

```
Generate all the collision constraints for the set of overlapping objects produced by the broad phase
```

<a id="sym-1403546"></a>

## Chaos::FSpatialAccelerationBroadPhase::GatherConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 354 · function

```
void Chaos::FSpatialAccelerationBroadPhase::GatherConstraints(bool bIsDeterministic)
```

AST · строки 354–514

```
356 Если (bSingleWorkerPhysics)
358   Если (bIsDeterministic)
360     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SortConstraint)
361     Вызывает BroadphaseContexts[0].CollisionContext.Allocator->NewActiveConstraints.Sort( [](const FPBDCollisionConstraintHandle& L, const FPBDCollisionConstraintHandle& R) { return L.GetContact().GetCollisionSortKey() < R.GetContact().GetCollisionSortKey(); })
368 Иначе
373   Объявляет — auto MergeLambda = [this, bIsDeterministic](int32 SmallIndexToMerge, int32 BigIndexToMerge) { QUICK_SCOPE_CYCLE_COUNTER(STAT_MergeConstraints); Private::FBroadPhaseContext& Context = BroadphaseContexts[SmallIndexToMerge]; Private::FBroadPhaseContext& OtherContext = BroadphaseContexts[BigIndexToMerge]; TArray<FPBDCollisionConstraint*>& ThisArray = Context.CollisionContext.Allocator->NewActiveConstraints; TArray<FPBDCollisionConstraint*>& OtherArray = OtherContext.CollisionContext.Allocator->NewActiveConstraints; if (bIsDeterministic) { TArray<FPBDCollisionConstraint*> ResultArray; const int32 NumThis = ThisArray.Num(); const int32 NumOther = OtherArray.Num(); ResultArray.Reserve(NumThis + NumOther); int32 ThisIndex = 0; int32 OtherIndex = 0; while (ThisIndex < NumThis || OtherIndex < NumOther) { if (ThisIndex < NumThis && (OtherIndex >= NumOther || ThisArray[ThisIndex]->GetContact().GetCollisionSortKey() < OtherArray[OtherIndex]->GetContact().GetCollisionSortKey())) { ResultArray.Add(ThisArray[ThisIndex++]); } else { check(OtherIndex < NumOther); ResultArray.Add(OtherArray[OtherIndex++]); } } ThisArray = MoveTemp(ResultArray); } else { ThisArray.Append(OtherArray); } OtherArray.Reset(); };
418   Объявляет — std::atomic<int32> NextBatchToMerge = INDEX_NONE;
419   Если (bIsDeterministic)
421     Объявляет — TArray<UE::Tasks::FTask> ProcessSorting;
422     Цикл — for (int32 ContextIndex = 0; ContextIndex < PendingTasks.Num(); ContextIndex++)
424       Объявляет — int32 CurrentIndex = ContextsWithConstraints[ContextIndex];
425       Объявляет — Private::FBroadPhaseContext& BroadphaseContext = BroadphaseContexts[CurrentIndex];
426       Объявляет — UE::Tasks::FTask SortConstraintTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &BroadphaseContext, CurrentIndex, &NextBatchToMerge, MergeLambda]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_SortConstraintBatch); BroadphaseContext.CollisionContext.Allocator->NewActiveConstraints.Sort( [](const FPBDCollisionConstraintHandle& L, const FPBDCollisionConstraintHandle& R) { return L.GetContact().GetCollisionSortKey() < R.GetContact().GetCollisionSortKey(); }); int32 NextIndexToMerge = CurrentIndex; while (true) { int32 NextExpected = NextBatchToMerge.load(std::memory_order_relaxed); // If there is a sorted batch ready to be merged, lets merge it if (NextExpected != INDEX_NONE) { // Make sure the value hasn't been overwritten by another thread otherwise, retry if (NextBatchToMerge.compare_exchange_weak(NextExpected, INDEX_NONE, std::memory_order_relaxed)) { int32 SmallIndexToMerge = FMath::Min(NextIndexToMerge, NextExpected); int32 BigIndexToMerge = FMath::Max(NextIndexToMerge, NextExpected); check(SmallIndexToMerge != BigIndexToMerge); MergeLambda(SmallIndexToMerge, BigIndexToMerge); NextIndexToMerge = SmallIndexToMerge; } } else // Otherwise if no batch are available set the current one as the next available for merging { int32 IndexNone = INDEX_NONE; // Make sure there is no available one, otherwise retry if (NextBatchToMerge.compare_exchange_weak(IndexNone, NextIndexToMerge, std::memory_order_relaxed)) { break; } } } }, PendingTasks[ContextIndex]);
462       Вызывает ProcessSorting.Add(SortConstraintTask)
464     Записывает в PendingTasks значение MoveTemp(ProcessSorting)
466   Иначе
469     Объявляет — int32 NeighborStep = 1;
470     Цикл с условием — while (PendingTasks.Num() >= 2)
472       Объявляет — int32 NumProcessSorting = PendingTasks.Num();
473       Объявляет — TArray<UE::Tasks::FTask> ProcessMerging;
475       Цикл — for (int32 ProcessIndex = 0, ContextIndex = 0; ProcessIndex < NumProcessSorting - 1; ProcessIndex += 2, ContextIndex += 2 * NeighborStep)
477         Объявляет — TArray<UE::Tasks::FTask> Preriq{ PendingTasks[ProcessIndex], PendingTasks[ProcessIndex + 1] };
478         Объявляет — int32 SmallIndexToMerge = ContextsWithConstraints[ContextIndex];
479         Объявляет — int32 BigIndexToMerge = ContextsWithConstraints[ContextIndex + NeighborStep];
480         Объявляет — UE::Tasks::FTask MergeConstraintTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [SmallIndexToMerge, BigIndexToMerge, MergeLambda]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_MergeConstraints); MergeLambda(SmallIndexToMerge, BigIndexToMerge); }, Preriq);
486         Вызывает ProcessMerging.Add(MergeConstraintTask)
489       Если (NumProcessSorting % 2 == 1)
491         Вызывает ProcessMerging.Add(PendingTasks[NumProcessSorting - 1])
493       Записывает в PendingTasks значение MoveTemp(ProcessMerging)
494       Обновляет NeighborStep операцией *= с 2
496     Вызывает ensure(PendingTasks.Num() <= 1)
498   Вызывает UE::Tasks::Wait(PendingTasks)
502 Если (!ContextsWithConstraints.IsEmpty() && ContextsWithConstraints[0] != 0)
504   Записывает в BroadphaseContexts[0].CollisionContext.Allocator->NewActiveConstraints значение MoveTemp(BroadphaseContexts[ContextsWithConstraints[0]].CollisionContext.Allocator->NewActiveConstraints)
509 Цикл — for (int32 ContextIndex = 0; ContextIndex < NumActiveBroadphaseContexts; ++ContextIndex)
511   Обновляет NumBroadPhasePairs операцией += с BroadphaseContexts[ContextIndex].Overlaps.Num()
512   Обновляет NumMidPhases операцией += с BroadphaseContexts[ContextIndex].MidPhases.Num()
```

<a id="sym-1403547"></a>

## Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0102

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 363 · function

```
Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0102(const FPBDCollisionConstraintHandle& L, const FPBDCollisionConstraintHandle& R)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Возвращает L.GetContact().GetCollisionSortKey() < R.GetContact().GetCollisionSortKey()
```

<a id="sym-1403548"></a>

## Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0202

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 374 · function

```
Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0202(int32 SmallIndexToMerge, int32 BigIndexToMerge)
```

Лямбда AST · строки 374–412

```
373 Захват лямбды — [this, bIsDeterministic]
375 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_MergeConstraints)
376 Объявляет — Private::FBroadPhaseContext& Context = BroadphaseContexts[SmallIndexToMerge];
377 Объявляет — Private::FBroadPhaseContext& OtherContext = BroadphaseContexts[BigIndexToMerge];
379 Объявляет — TArray<FPBDCollisionConstraint*>& ThisArray = Context.CollisionContext.Allocator->NewActiveConstraints;
380 Объявляет — TArray<FPBDCollisionConstraint*>& OtherArray = OtherContext.CollisionContext.Allocator->NewActiveConstraints;
382 Если (bIsDeterministic)
384   Объявляет — TArray<FPBDCollisionConstraint*> ResultArray;
385   Объявляет — const int32 NumThis = ThisArray.Num();
386   Объявляет — const int32 NumOther = OtherArray.Num();
387   Вызывает ResultArray.Reserve(NumThis + NumOther)
389   Объявляет — int32 ThisIndex = 0;
390   Объявляет — int32 OtherIndex = 0;
392   Цикл с условием — while (ThisIndex < NumThis || OtherIndex < NumOther)
394     Если (ThisIndex < NumThis && (OtherIndex >= NumOther || ThisArray[ThisIndex]->GetContact().GetCollisionSortKey() < OtherArray[OtherIndex]->GetContact().GetCollisionSortKey()))
397       Вызывает ResultArray.Add(ThisArray[ThisIndex++])
399     Иначе
401       Вызывает check(OtherIndex < NumOther)
402       Вызывает ResultArray.Add(OtherArray[OtherIndex++])
405   Записывает в ThisArray значение MoveTemp(ResultArray)
407 Иначе
409   Вызывает ThisArray.Append(OtherArray)
411 Вызывает OtherArray.Reset()
```

<a id="sym-1403549"></a>

## Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0302

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 427 · function

```
Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0302()
```

Лямбда AST · строки 427–461

```
426 Захват лямбды — [this, &BroadphaseContext, CurrentIndex, &NextBatchToMerge, MergeLambda]
428 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SortConstraintBatch)
429 Вызывает BroadphaseContext.CollisionContext.Allocator->NewActiveConstraints.Sort( [](const FPBDCollisionConstraintHandle& L, const FPBDCollisionConstraintHandle& R) { return L.GetContact().GetCollisionSortKey() < R.GetContact().GetCollisionSortKey(); })
434 Объявляет — int32 NextIndexToMerge = CurrentIndex;
435 Цикл с условием — while (true)
437   Объявляет — int32 NextExpected = NextBatchToMerge.load(std::memory_order_relaxed);
439   Если (NextExpected != INDEX_NONE)
442     Если (NextBatchToMerge.compare_exchange_weak(NextExpected, INDEX_NONE, std::memory_order_relaxed))
444       Объявляет — int32 SmallIndexToMerge = FMath::Min(NextIndexToMerge, NextExpected);
445       Объявляет — int32 BigIndexToMerge = FMath::Max(NextIndexToMerge, NextExpected);
446       Вызывает check(SmallIndexToMerge != BigIndexToMerge)
447       Вызывает MergeLambda(SmallIndexToMerge, BigIndexToMerge)
448       Записывает в NextIndexToMerge значение SmallIndexToMerge
451   Иначе
453     Объявляет — int32 IndexNone = INDEX_NONE;
455     Если (NextBatchToMerge.compare_exchange_weak(IndexNone, NextIndexToMerge, std::memory_order_relaxed))
457       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1403550"></a>

## Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0302::__anon761e4d5f0402

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 431 · function

```
Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0302::__anon761e4d5f0402(const FPBDCollisionConstraintHandle& L, const FPBDCollisionConstraintHandle& R)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — []
432 Возвращает L.GetContact().GetCollisionSortKey() < R.GetContact().GetCollisionSortKey()
```

<a id="sym-1403551"></a>

## Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0502

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 481 · function

```
Chaos::FSpatialAccelerationBroadPhase::GatherConstraints::__anon761e4d5f0502()
```

Лямбда AST · строки 481–485

```
480 Захват лямбды — [SmallIndexToMerge, BigIndexToMerge, MergeLambda]
482 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_MergeConstraints)
483 Вызывает MergeLambda(SmallIndexToMerge, BigIndexToMerge)
```

<a id="sym-1403552"></a>

## Chaos::FSpatialAccelerationBroadPhase::ComputeParticlesOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 524 · function

```
void Chaos::FSpatialAccelerationBroadPhase::ComputeParticlesOverlaps(ViewType & OverlapView,FReal Dt,const SpatialAccelerationType & InSpatialAcceleration,Private::FCollisionConstraintAllocator * Allocator,const FCollisionDetectorSettings & Settings)
```

AST · строки 524–598

```
532 Перебор — for (Private::FBroadPhaseContext& BroadphaseContext : BroadphaseContexts)
534   Вызывает BroadphaseContext.Reset()
538 Записывает в NumActiveBroadphaseContexts значение bSingleWorkerPhysics ? 1 : FMath::Max(FMath::Min(Chaos::CVars::NumWorkerCollisionFactor * FTaskGraphInterface::Get().GetNumWorkerThreads(), Chaos::MaxNumWorkers), 1)
540 Вызывает BroadphaseContexts.SetNum(NumActiveBroadphaseContexts)
541 Вызывает Allocator->SetMaxContexts(NumActiveBroadphaseContexts)
543 Цикл — for (int32 Index = 0; Index < NumActiveBroadphaseContexts; Index++)
545   Объявляет — Private::FCollisionContextAllocator* ContextAllocator = Allocator->GetContextAllocator(Index);
546   Вызывает BroadphaseContexts[Index].CollisionContext.SetSettings(Settings)
547   Вызывает BroadphaseContexts[Index].CollisionContext.SetAllocator(ContextAllocator)
550 Операция — using TSOA = typename ViewType::TSOA;
551 Операция — using THandle = typename TSOA::THandleType;
552 Операция — using THandleBase = typename THandle::THandleBase;
553 Вызывает PendingTasks.Reset()
555 Объявляет — int32 ContextIndex = 0;
557 Цикл — for (int32 ViewIndex = 0; ViewIndex < OverlapView.SOAViews.Num(); ++ViewIndex)
559   Объявляет — const TSOAView<TSOA>& SOAView = OverlapView.SOAViews[ViewIndex];
560   Объявляет — const int32 NumParticles = SOAView.Size();
561   Если (NumParticles == 0)
563     Переходит к следующей итерации — continue;
566   Если (const TArray<THandle*>* CurHandlesArray = SOAView.HandlesArray)
568     Объявляет — auto ReturnHandle = [CurHandlesArray](int32 Index) -> THandleBase { THandle* HandlePtr = (*CurHandlesArray)[Index]; return THandleBase(HandlePtr->GeometryParticles, HandlePtr->ParticleIdx); };
573     Операция — using LambdaType = decltype(ReturnHandle);
574     Объявляет — const int32 NumHandles = CurHandlesArray->Num();
575     Если (bSingleWorkerPhysics)
577       Вызывает ProduceParticleOverlapsSingleThreaded<bOnlyRigid, SpatialAccelerationType, THandle, LambdaType>(ContextIndex, NumHandles, InSpatialAcceleration, Dt, ReturnHandle)
579     Иначе
581       Вызывает DispatchTasks<bOnlyRigid, SpatialAccelerationType, THandle, LambdaType>(ContextIndex, NumHandles, InSpatialAcceleration, Dt, ReturnHandle)
584   Иначе
584     Если (TSOA* Soa = SOAView.SOA)
586       Объявляет — auto ReturnHandle = [Soa](int32 Index) { return THandleBase(Soa, Index); };
587       Операция — using LambdaType = decltype(ReturnHandle);
588       Если (bSingleWorkerPhysics)
590         Вызывает ProduceParticleOverlapsSingleThreaded<bOnlyRigid, SpatialAccelerationType, THandle, LambdaType>(ContextIndex, NumParticles, InSpatialAcceleration, Dt, ReturnHandle)
592       Иначе
594         Вызывает DispatchTasks<bOnlyRigid, SpatialAccelerationType, THandle, LambdaType>(ContextIndex, NumParticles, InSpatialAcceleration, Dt, ReturnHandle)
```

<a id="sym-1403553"></a>

## Chaos::FSpatialAccelerationBroadPhase::ComputeParticlesOverlaps::__anon761e4d5f0602

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 569 · function

```
THandleBase Chaos::FSpatialAccelerationBroadPhase::ComputeParticlesOverlaps::__anon761e4d5f0602(int32 Index)
```

Лямбда AST · строки 569–572

```
568 Захват лямбды — [CurHandlesArray]
570 Объявляет — THandle* HandlePtr = (*CurHandlesArray)[Index];
571 Возвращает THandleBase(HandlePtr->GeometryParticles, HandlePtr->ParticleIdx)
```

<a id="sym-1403554"></a>

## Chaos::FSpatialAccelerationBroadPhase::ComputeParticlesOverlaps::__anon761e4d5f0702

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 586 · function

```
Chaos::FSpatialAccelerationBroadPhase::ComputeParticlesOverlaps::__anon761e4d5f0702(int32 Index)
```

Лямбда AST · строки 586–586

```
586 Захват лямбды — [Soa]
586 Возвращает THandleBase(Soa, Index)
```

<a id="sym-1403555"></a>

## Chaos::FSpatialAccelerationBroadPhase::ProduceOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 601 · function

```
void Chaos::FSpatialAccelerationBroadPhase::ProduceOverlaps(FReal Dt,const T_SPATIALACCELERATION & InSpatialAcceleration,Private::FCollisionConstraintAllocator * Allocator,const FCollisionDetectorSettings & Settings,IResimCacheBase * ResimCache)
```

AST · строки 601–637

```
613 Объявляет — const bool bDisableParallelFor = bDisableCollisionParallelFor;
614 Если (!bNeedsResim)
616   Объявляет — const TParticleView<TPBDRigidParticles<FReal, 3>>& DynamicSleepingView = Particles.GetNonDisabledDynamicView();
617   Объявляет — const TParticleView<TPBDRigidParticles<FReal, 3>>& DynamicMovingKinematicView = Particles.GetActiveDynamicMovingKinematicParticlesView();
622   Если (DynamicSleepingView.Num() < DynamicMovingKinematicView.Num())
624     Вызывает ComputeParticlesOverlaps<true>(DynamicSleepingView, Dt, InSpatialAcceleration, Allocator, Settings)
626   Иначе
628     Вызывает ComputeParticlesOverlaps<false>(DynamicMovingKinematicView, Dt, InSpatialAcceleration, Allocator, Settings)
631 Иначе
633   Объявляет — const TParticleView<TGeometryParticles<FReal, 3>>& DesyncedView = ResimCache->GetDesyncedView();
635   Вызывает ComputeParticlesOverlaps<false>(DesyncedView, Dt, InSpatialAcceleration, Allocator, Settings)
```

<a id="sym-1403556"></a>

## Chaos::FSpatialAccelerationBroadPhase::GetIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 639 · function

```
FIgnoreCollisionManager & Chaos::FSpatialAccelerationBroadPhase::GetIgnoreCollisionManager()
```

Границы Ctags · строки 639–639

```
639 Возвращает IgnoreCollisionManager
```

<a id="sym-1403557"></a>

## Chaos::FSpatialAccelerationBroadPhase::GetNumBroadPhasePairs

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 642 · function

```
int32 Chaos::FSpatialAccelerationBroadPhase::GetNumBroadPhasePairs() const
```

AST · строки 642–645

```
644 Возвращает NumBroadPhasePairs
```

<a id="sym-1403558"></a>

## Chaos::FSpatialAccelerationBroadPhase::GetNumMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 647 · function

```
int32 Chaos::FSpatialAccelerationBroadPhase::GetNumMidPhases() const
```

AST · строки 647–650

```
649 Возвращает NumMidPhases
```

<a id="sym-1403559"></a>

## Chaos::FSpatialAccelerationBroadPhase::DispatchTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 654 · function

```
void Chaos::FSpatialAccelerationBroadPhase::DispatchTasks(int32 & ContextIndex,int32 NumParticles,const SpatialAccelerationType & InSpatialAcceleration,FReal Dt,LambdaType ReturnHandle)
```

AST · строки 654–714

```
656 Операция — using THandleBase = typename THandle::THandleBase;
657 Операция — using TTransientHandle = typename THandle::TTransientHandle;
659 Объявляет — const int32 ParticleByContext = FMath::Max(FMath::DivideAndRoundUp(NumParticles, NumActiveBroadphaseContexts), CollisionSmallBatchSize);
660 Объявляет — const int32 NumBatch = FMath::DivideAndRoundUp(NumParticles, ParticleByContext);
662 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatch; ContextIndex++, BatchIndex++)
664   Если (ContextIndex >= NumActiveBroadphaseContexts)
666     Записывает в ContextIndex значение 0
669   Объявляет — int32 EndIndex = (BatchIndex + 1) * ParticleByContext;
670   Записывает в EndIndex значение BatchIndex == NumBatch - 1 ? FMath::Min(NumParticles, EndIndex) : EndIndex
672   Если (ContextIndex >= PendingTasks.Num())
674     Объявляет — Private::FBroadPhaseContext& BroadPhaseContext = BroadphaseContexts[ContextIndex];
675     Объявляет — const int32 StartIndex = BatchIndex * ParticleByContext;
676     Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &BroadPhaseContext, &InSpatialAcceleration, Dt, ReturnHandle, StartIndex, EndIndex]() { SCOPE_CYCLE_COUNTER(STAT_Collisions_ParticlePairBroadPhase); for (int32 Index = StartIndex; Index < EndIndex; Index++) { THandleBase Handle = ReturnHandle(Index); TTransientHandle& TransientHandle = static_cast<TTransientHandle&>(Handle); if (!TransientHandle.LightWeightDisabled()) { ProduceParticleOverlaps<bOnlyRigid>(Dt, TransientHandle.Handle(), InSpatialAcceleration, BroadPhaseContext); } } }, UE::Tasks::ETaskPriority::High);
689     Вызывает PendingTasks.Add(PendingTask)
691   Иначе
695     Объявляет — Private::FBroadPhaseContext& BroadPhaseContext = BroadphaseContexts[ContextIndex];
696     Объявляет — const int32 StartIndex = BatchIndex * ParticleByContext;
697     Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &BroadPhaseContext, &InSpatialAcceleration, Dt, ReturnHandle, StartIndex, EndIndex]() { SCOPE_CYCLE_COUNTER(STAT_Collisions_ParticlePairBroadPhase); for (int32 Index = StartIndex; Index < EndIndex; Index++) { THandleBase Handle = ReturnHandle(Index); TTransientHandle& TransientHandle = static_cast<TTransientHandle&>(Handle); if (!TransientHandle.LightWeightDisabled()) { ProduceParticleOverlaps<bOnlyRigid>(Dt, TransientHandle.Handle(), InSpatialAcceleration, BroadPhaseContext); } } }, PendingTasks[ContextIndex]);
711     Записывает в PendingTasks[ContextIndex] значение PendingTask
```

<a id="sym-1403560"></a>

## Chaos::FSpatialAccelerationBroadPhase::DispatchTasks::__anon761e4d5f0802

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 677 · function

```
Chaos::FSpatialAccelerationBroadPhase::DispatchTasks::__anon761e4d5f0802()
```

Лямбда AST · строки 677–688

```
676 Захват лямбды — [this, &BroadPhaseContext, &InSpatialAcceleration, Dt, ReturnHandle, StartIndex, EndIndex]
678 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collisions_ParticlePairBroadPhase)
679 Цикл — for (int32 Index = StartIndex; Index < EndIndex; Index++)
681   Объявляет — THandleBase Handle = ReturnHandle(Index);
682   Объявляет — TTransientHandle& TransientHandle = static_cast<TTransientHandle&>(Handle);
683   Если (!TransientHandle.LightWeightDisabled())
685     Вызывает ProduceParticleOverlaps<bOnlyRigid>(Dt, TransientHandle.Handle(), InSpatialAcceleration, BroadPhaseContext)
```

<a id="sym-1403561"></a>

## Chaos::FSpatialAccelerationBroadPhase::DispatchTasks::__anon761e4d5f0902

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 698 · function

```
Chaos::FSpatialAccelerationBroadPhase::DispatchTasks::__anon761e4d5f0902()
```

Лямбда AST · строки 698–709

```
697 Захват лямбды — [this, &BroadPhaseContext, &InSpatialAcceleration, Dt, ReturnHandle, StartIndex, EndIndex]
699 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collisions_ParticlePairBroadPhase)
700 Цикл — for (int32 Index = StartIndex; Index < EndIndex; Index++)
702   Объявляет — THandleBase Handle = ReturnHandle(Index);
703   Объявляет — TTransientHandle& TransientHandle = static_cast<TTransientHandle&>(Handle);
704   Если (!TransientHandle.LightWeightDisabled())
706     Вызывает ProduceParticleOverlaps<bOnlyRigid>(Dt, TransientHandle.Handle(), InSpatialAcceleration, BroadPhaseContext)
```

<a id="sym-1403562"></a>

## Chaos::FSpatialAccelerationBroadPhase::ProduceParticleOverlapsSingleThreaded

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 717 · function

```
void Chaos::FSpatialAccelerationBroadPhase::ProduceParticleOverlapsSingleThreaded(int32 & ContextIndex,int32 NumParticles,const SpatialAccelerationType & InSpatialAcceleration,FReal Dt,LambdaType ReturnHandle)
```

AST · строки 717–732

```
719 Операция — using THandleBase = typename THandle::THandleBase;
720 Операция — using TTransientHandle = typename THandle::TTransientHandle;
722 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collisions_ParticlePairBroadPhase)
723 Цикл — for (int32 Index = 0; Index < NumParticles; Index++)
725   Объявляет — THandleBase Handle = ReturnHandle(Index);
726   Объявляет — TTransientHandle& TransientHandle = static_cast<TTransientHandle&>(Handle);
727   Если (!TransientHandle.LightWeightDisabled())
729     Вызывает ProduceParticleOverlaps<bOnlyRigid>(Dt, TransientHandle.Handle(), InSpatialAcceleration, BroadphaseContexts[ContextIndex])
```

<a id="sym-1403563"></a>

## Chaos::FSpatialAccelerationBroadPhase::ProduceParticleOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 736 · function

```
void Chaos::FSpatialAccelerationBroadPhase::ProduceParticleOverlaps(FReal Dt,FGeometryParticleHandle * Particle1,const T_SPATIALACCELERATION & InSpatialAcceleration,Private::FBroadPhaseContext & Context)
```

AST · строки 736–794

```
743 Объявляет — bool bIsKinematic1 = true;
744 Объявляет — bool bIsDynamicAwake1 = false;
745 Объявляет — bool bIsDynamicAsleep1 = false;
746 Объявляет — bool bDisabled1 = false;
747 Объявляет — const FPBDRigidParticleHandle* Rigid1 = Particle1->CastToRigidParticle();
748 Если (Rigid1 != nullptr)
750   Записывает в bIsKinematic1 значение Rigid1->IsKinematic()
751   Записывает в bIsDynamicAsleep1 значение !bIsKinematic1 && Rigid1->IsSleeping()
752   Записывает в bIsDynamicAwake1 значение !bIsKinematic1 && !bIsDynamicAsleep1
753   Записывает в bDisabled1 значение Rigid1->Disabled()
758 Если (bDisabled1)
760   Завершает вызов без значения
764 Объявляет — const bool bHasValidState = bOnlyRigid ? (bIsDynamicAwake1 || bIsDynamicAsleep1) : (bIsDynamicAwake1 || bIsKinematic1);
765 Если (!bHasValidState && !bNeedsResim)
767   Завершает вызов без значения
770 Объявляет — const bool bBody1Bounded = Particle1->HasBounds();
771 Если (bBody1Bounded)
773   Объявляет — const FAABB3 Box1 = Particle1->WorldSpaceInflatedBounds();
776   Вызывает PHYSICS_CSV_SCOPED_EXPENSIVE(PhysicsVerbose, DetectCollisions_BroadPhase)
777   Объявляет — Private::FSimOverlapVisitor OverlapVisitor(Particle1, Context);
778   Вызывает InSpatialAcceleration.Overlap(Box1, OverlapVisitor)
781 Иначе
783   Объявляет — const auto& GlobalElems = InSpatialAcceleration.GlobalObjects();
784   Вызывает Context.Overlaps.Reserve(GlobalElems.Num())
786   Перебор — for (auto& Elem : GlobalElems)
788     Если (Particle1 != Elem.Payload.GetGeometryParticleHandle_PhysicsThread())
790       Вызывает Context.Overlaps.Emplace(Particle1, Elem.Payload.GetGeometryParticleHandle_PhysicsThread(), 1)
```

<a id="sym-1403564"></a>

## Chaos::FSpatialAccelerationBroadPhase::RedistributeMidPhasesInContexts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 797 · prototype

```
void Chaos::FSpatialAccelerationBroadPhase::RedistributeMidPhasesInContexts()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395521)

Комментарий исходника

```
Redistribute the midphases among the contexts to even out the per-core work a bit
```

<a id="sym-1403565"></a>

## Chaos::FSpatialAccelerationBroadPhase::AssignMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 801 · prototype

```
void Chaos::FSpatialAccelerationBroadPhase::AssignMidPhases(Private::FBroadPhaseContext & BroadphaseContext)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395522)

Комментарий исходника

```
Find or assign midphases to each of the overlapping particle pairs
@todo(chaos): optimize
```

<a id="sym-1403566"></a>

## Chaos::FSpatialAccelerationBroadPhase::ProcessMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 804 · prototype

```
void Chaos::FSpatialAccelerationBroadPhase::ProcessMidPhases(const FReal Dt,const Private::FBroadPhaseContext & BroadphaseContext)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395523)

Комментарий исходника

```
Process all the midphases: generate constraints and execute the narrowphase
```

<a id="sym-1403567"></a>

## Chaos::FSpatialAccelerationBroadPhase::CheckOverlapResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationBroadPhase.h, строка 805 · prototype

```
void Chaos::FSpatialAccelerationBroadPhase::CheckOverlapResults()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395524)

<a id="sym-1403568"></a>

## Chaos::FSpatialAccelerationCollisionDetector::FSpatialAccelerationCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationCollisionDetector.h, строка 16 · function

```
Chaos::FSpatialAccelerationCollisionDetector::FSpatialAccelerationCollisionDetector(FSpatialAccelerationBroadPhase & InBroadPhase,FPBDCollisionConstraints & InCollisionContainer)
```

AST · строки 16–20

```
17 Инициализирует — : FCollisionDetector(InCollisionContainer) , BroadPhase(InBroadPhase)
19 Пустое тело функции.
```

<a id="sym-1403569"></a>

## Chaos::FSpatialAccelerationCollisionDetector::GetBroadPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationCollisionDetector.h, строка 22 · function

```
FSpatialAccelerationBroadPhase & Chaos::FSpatialAccelerationCollisionDetector::GetBroadPhase()
```

Границы Ctags · строки 22–25

```
24 Возвращает BroadPhase
```

<a id="sym-1403570"></a>

## Chaos::FSpatialAccelerationCollisionDetector::RunBroadPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationCollisionDetector.h, строка 27 · function

```
void Chaos::FSpatialAccelerationCollisionDetector::RunBroadPhase(const FReal Dt,FEvolutionResimCache * ResimCache)
```

AST · строки 27–38

```
29 Если (!GetCollisionContainer().GetCollisionsEnabled())
31   Завершает вызов без значения
34 Вызывает GetCollisionContainer().BeginDetectCollisions()
37 Вызывает BroadPhase.ProduceOverlaps(Dt, &GetCollisionContainer().GetConstraintAllocator(), GetCollisionContainer().GetDetectorSettings(), ResimCache)
```

<a id="sym-1403571"></a>

## Chaos::FSpatialAccelerationCollisionDetector::RunNarrowPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationCollisionDetector.h, строка 40 · function

```
void Chaos::FSpatialAccelerationCollisionDetector::RunNarrowPhase(const FReal Dt,FEvolutionResimCache * ResimCache)
```

AST · строки 40–70

```
42 Если (!GetCollisionContainer().GetCollisionsEnabled())
44   Завершает вызов без значения
49 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collisions_NarrowPhase)
50 Вызывает CSV_SCOPED_TIMING_STAT(PhysicsVerbose, DetectCollisions_NarrowPhase)
51 Вызывает BroadPhase.ProduceCollisions(Dt)
52 Вызывает BroadPhase.GatherConstraints(GetCollisionContainer().GetIsDeterministic())
54 Вызывает GetCollisionContainer().EndDetectCollisions()
57 Если (ResimCache)
60   Вызывает GetCollisionContainer().GetConstraintAllocator().SetMaxContexts(1)
62   Объявляет — FCollisionContext Context;
63   Вызывает Context.SetSettings(GetCollisionContainer().GetDetectorSettings())
64   Вызывает Context.SetAllocator(GetCollisionContainer().GetConstraintAllocator().GetContextAllocator(0))
66   Вызывает GetCollisionContainer().GetConstraintAllocator().AddResimConstraints(ResimCache->GetAndSanitizeConstraints(), Context)
68   Вызывает ResimCache->SaveConstraints(GetCollisionContainer().GetConstraints())
```

<a id="sym-1403572"></a>

## Chaos::FSpatialAccelerationCollisionDetector::DetectCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SpatialAccelerationCollisionDetector.h, строка 72 · function

```
void Chaos::FSpatialAccelerationCollisionDetector::DetectCollisions(const FReal Dt,FEvolutionResimCache * ResimCache)
```

AST · строки 72–80

```
74 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collisions_Detect)
75 Вызывает CHAOS_SCOPED_TIMER(DetectCollisions)
76 Вызывает CSV_SCOPED_TIMING_STAT(Chaos, DetectCollisions)
78 Вызывает RunBroadPhase(Dt, ResimCache)
79 Вызывает RunNarrowPhase(Dt, ResimCache)
```

<a id="sym-1403573"></a>

## Chaos::SphereConvexContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SphereConvexContactPoint.h, строка 11 · prototype

```
FContactPoint Chaos::SphereConvexContactPoint(const FImplicitSphere3 & Sphere,const FRigidTransform3 & SphereTransform,const FImplicitObject & Convex,const FRigidTransform3 & ConvexTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395528)

<a id="sym-1403574"></a>

## Chaos::SphereConvexContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SphereConvexContactPoint.h, строка 12 · prototype

```
FContactPoint Chaos::SphereConvexContactPoint(const FImplicitSphere3 & Sphere,const FImplicitObject & Convex,const FRigidTransform3 & SphereToConvexTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395527)

<a id="sym-1403575"></a>

## Chaos::ConstructSphereTriangleOneShotManifold

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/SphereTriangleContactPoint.h, строка 9 · prototype

```
void Chaos::ConstructSphereTriangleOneShotManifold(const FImplicitSphere3 & Sphere,const FTriangle & Triangle,const FReal CullDistance,FContactPointManifold & OutContactPoints)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395529)

<a id="sym-1403576"></a>

## Chaos::CollisionStats::FStatHelper::FStatHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 29 · function

```
Chaos::CollisionStats::FStatHelper::FStatHelper()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1403577"></a>

## Chaos::CollisionStats::FStatHelper::Record

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 30 · function

```
void Chaos::CollisionStats::FStatHelper::Record(int32 Count)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1403578"></a>

## Chaos::CollisionStats::FStatHelper::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 31 · function

```
FString Chaos::CollisionStats::FStatHelper::ToString() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("")
```

<a id="sym-1403579"></a>

## Chaos::CollisionStats::FStatHelper::FStatHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 40 · function

```
Chaos::CollisionStats::FStatHelper::FStatHelper()
```

AST · строки 40–44

```
42 Вызывает FMemory::Memset(BucketCount, 0, sizeof(BucketCount))
43 Записывает в MaxCount значение 0
```

<a id="sym-1403580"></a>

## Chaos::CollisionStats::FStatHelper::Record

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 46 · function

```
void Chaos::CollisionStats::FStatHelper::Record(int32 Count)
```

AST · строки 46–60

```
48 Цикл — for (int32 BucketIdx = 1; BucketIdx < UE_ARRAY_COUNT(BucketSizes2); ++BucketIdx)
50   Если (Count >= BucketSizes2[BucketIdx - 1] && Count < BucketSizes2[BucketIdx])
52     Операция — ++BucketCount[BucketIdx]
56 Если (Count > MaxCount)
58   Записывает в MaxCount значение Count
```

<a id="sym-1403581"></a>

## Chaos::CollisionStats::FStatHelper::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 62 · function

```
FString Chaos::CollisionStats::FStatHelper::ToString() const
```

AST · строки 62–94

```
64 Объявляет — FString OutLog;
65 Объявляет — int32 MaxBucketCount = 0;
66 Перебор — for (int32 Count : BucketCount)
68   Если (Count > MaxBucketCount)
70     Записывает в MaxBucketCount значение Count
74 Объявляет — const float CountPerChar = static_cast<float>(MaxBucketCount) / 20.f;
75 Цикл — for (int32 Idx = 1; Idx < UE_ARRAY_COUNT(BucketSizes2); ++Idx)
77   Объявляет — int32 NumChars = static_cast<int32>(static_cast<float>(BucketCount[Idx]) / CountPerChar);
78   Если (Idx < UE_ARRAY_COUNT(BucketSizes2) - 1)
80     Обновляет OutLog операцией += с FString::Printf(TEXT("\t[%4d - %4d) (%4d) |"), BucketSizes2[Idx - 1], BucketSizes2[Idx], BucketCount[Idx])
82   Иначе
84     Обновляет OutLog операцией += с FString::Printf(TEXT("\t[%4d -  inf) (%4d) |"), BucketSizes2[Idx - 1], BucketCount[Idx])
86   Цикл — for (int32 Count = 0; Count < NumChars; ++Count)
88     Обновляет OutLog операцией += с TEXT("-")
90   Обновляет OutLog операцией += с TEXT("\n")
93 Возвращает OutLog
```

<a id="sym-1403582"></a>

## Chaos::CollisionStats::FStatDataImp::FStatDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 99 · function

```
Chaos::CollisionStats::FStatDataImp::FStatDataImp()
```

AST · строки 99–99

```
99 Инициализирует — : CountNP(0), RejectedNP(0), SimulatedParticles(0), NumPotentials(0)
99 Пустое тело функции.
```

<a id="sym-1403583"></a>

## Chaos::CollisionStats::FStatDataImp::IncrementSimulatedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 102 · function

```
void Chaos::CollisionStats::FStatDataImp::IncrementSimulatedParticles()
```

AST · строки 102–105

```
104 Операция — ++SimulatedParticles
```

<a id="sym-1403584"></a>

## Chaos::CollisionStats::FStatDataImp::RecordBoundsData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 107 · function

```
void Chaos::CollisionStats::FStatDataImp::RecordBoundsData(const FAABB3 & Box1)
```

AST · строки 107–110

```
109 Вызывает BoundsDistribution.Record(static_cast<int32>(Box1.Extents().GetMax()))
```

<a id="sym-1403585"></a>

## Chaos::CollisionStats::FStatDataImp::RecordBroadphasePotentials

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 112 · function

```
void Chaos::CollisionStats::FStatDataImp::RecordBroadphasePotentials(int32 Num)
```

AST · строки 112–116

```
114 Записывает в NumPotentials значение Num
115 Вызывает BroadphasePotentials.Record(Num)
```

<a id="sym-1403586"></a>

## Chaos::CollisionStats::FStatDataImp::IncrementCountNP

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 118 · function

```
void Chaos::CollisionStats::FStatDataImp::IncrementCountNP(int32 Count=1)
```

AST · строки 118–121

```
120 Обновляет CountNP операцией += с Count
```

<a id="sym-1403587"></a>

## Chaos::CollisionStats::FStatDataImp::IncrementRejectedNP

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 123 · function

```
void Chaos::CollisionStats::FStatDataImp::IncrementRejectedNP()
```

AST · строки 123–126

```
125 Операция — ++RejectedNP
```

<a id="sym-1403588"></a>

## Chaos::CollisionStats::FStatDataImp::FinalizeData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 128 · function

```
void Chaos::CollisionStats::FStatDataImp::FinalizeData()
```

AST · строки 128–134

```
130 Вызывает NarrowPhasePerformed.Record(CountNP)
131 Объявляет — const int32 NPSkipped = NumPotentials - CountNP;
132 Вызывает NarrowPhaseSkipped.Record(NPSkipped)
133 Вызывает NarrowPhaseRejected.Record(RejectedNP)
```

<a id="sym-1403589"></a>

## Chaos::CollisionStats::FStatDataImp::Print

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 136 · function

```
void Chaos::CollisionStats::FStatDataImp::Print()
```

AST с фрагментами · строки 136–179

```
138 Объявляет — FString OutLog;
139 Ветка препроцессора — #if CHAOS_PARTICLEHANDLE_TODO
140   Объявляет — const float NumParticles = InParticles.Size();
141   Записывает в OutLog значение FString::Printf(TEXT("ComputeConstraints stats:\n" "Total Particles:%d\nSimulated Particles:%d (%.2f%%)\n" "Max candidates per instance:%d (%.2f%%)\n" "Max candidates skipped per instance (NP skipped):%d (%.2f%%)\n" "Max narrow phase tests per instance:%d (%.2f%%)\n" "Max narrow phase rejected per instance (NP rejected):%d (%.2f%%)\n" "Constraints generated:%d\n" ), InParticles.Size(), SimulatedParticles, SimulatedParticles / NumParticles * 100.f, BroadphasePotentials.MaxCount, BroadphasePotentials.MaxCount / NumParticles * 100.f, NarrowPhaseSkipped.MaxCount, NarrowPhaseSkipped.MaxCount / NumParticles * 100.f, NarrowPhasePerformed.MaxCount, NarrowPhasePerformed.MaxCount / NumParticles * 100.f, NarrowPhaseRejected.MaxCount, NarrowPhaseRejected.MaxCount / NumParticles * 100.f, Constraints.Num() )
158   Обновляет OutLog операцией += с FString::Printf(TEXT("Potentials per instance distribution:\n"))
159   Обновляет OutLog операцией += с BroadphasePotentials.ToString()
162   Обновляет OutLog операцией += с FString::Printf(TEXT("\nCandidates skipped per instance (NP skipped) distribution:\n"))
163   Обновляет OutLog операцией += с NarrowPhaseSkipped.ToString()
165   Обновляет OutLog операцией += с FString::Printf(TEXT("\nNarrow phase performed per instance distribution:\n"))
166   Обновляет OutLog операцией += с NarrowPhasePerformed.ToString()
168   Обновляет OutLog операцией += с FString::Printf(TEXT("\nNarrow phase candidates rejected per instance distribution:\n"))
169   Обновляет OutLog операцией += с NarrowPhaseRejected.ToString()
171   Обновляет OutLog операцией += с FString::Printf(TEXT("\nBounds distribution:\n"))
172   Обновляет OutLog операцией += с BoundsDistribution.ToString()
174   Вызывает UE_LOGF(LogChaos, Warning, "%ls", *OutLog)
176   Объявляет — CHAOS_API extern bool bPendingHierarchyDump;
177   Записывает в bPendingHierarchyDump значение false
```

<a id="sym-1403590"></a>

## Chaos::CollisionStats::FStatData::FStatData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 194 · function

```
Chaos::CollisionStats::FStatData::FStatData(bool bGatherStats)
```

AST · строки 194–198

```
195 Инициализирует — : StatImp(nullptr)
197 Вызывает CHAOS_COLLISION_STAT({ if (bGatherStats) { StatImp = new FStatDataImp(); } })
```

<a id="sym-1403591"></a>

## Chaos::CollisionStats::FStatData::~FStatData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 200 · function

```
Chaos::CollisionStats::FStatData::~FStatData()
```

AST · строки 200–203

```
202 Вызывает CHAOS_COLLISION_STAT({ if (IsEnabled()) { delete StatImp; } })
```

<a id="sym-1403592"></a>

## Chaos::CollisionStats::FStatData::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 205 · function

```
bool Chaos::CollisionStats::FStatData::IsEnabled() const
```

Текст тела в диапазоне Ctags · строки 205–209

```
207 Строка реализации — CHAOS_COLLISION_STAT({ return StatImp != nullptr; })
208 Строка реализации — CHAOS_COLLISION_STAT_DISABLED({ return false; })
```

<a id="sym-1403593"></a>

## Chaos::CollisionStats::FStatData::IncrementSimulatedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 211 · function

```
void Chaos::CollisionStats::FStatData::IncrementSimulatedParticles()
```

AST · строки 211–214

```
213 Вызывает CHAOS_COLLISION_STAT({ if (IsEnabled()) { StatImp->IncrementSimulatedParticles(); } })
```

<a id="sym-1403594"></a>

## Chaos::CollisionStats::FStatData::RecordBoundsData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 216 · function

```
void Chaos::CollisionStats::FStatData::RecordBoundsData(const FAABB3 & Box1)
```

AST · строки 216–219

```
218 Вызывает CHAOS_COLLISION_STAT({ if (IsEnabled()) { StatImp->RecordBoundsData(Box1); } })
```

<a id="sym-1403595"></a>

## Chaos::CollisionStats::FStatData::RecordBroadphasePotentials

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 221 · function

```
void Chaos::CollisionStats::FStatData::RecordBroadphasePotentials(int32 Num)
```

AST · строки 221–224

```
223 Вызывает CHAOS_COLLISION_STAT({ if (IsEnabled()) { StatImp->RecordBroadphasePotentials(Num); } })
```

<a id="sym-1403596"></a>

## Chaos::CollisionStats::FStatData::IncrementCountNP

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 226 · function

```
void Chaos::CollisionStats::FStatData::IncrementCountNP(int32 Count=1)
```

Текст тела в диапазоне Ctags · строки 226–229

```
228 Строка реализации — CHAOS_COLLISION_STAT({ if (IsEnabled()) { StatImp->IncrementCountNP(Count); } })
```

<a id="sym-1403597"></a>

## Chaos::CollisionStats::FStatData::IncrementRejectedNP

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 231 · function

```
void Chaos::CollisionStats::FStatData::IncrementRejectedNP()
```

AST · строки 231–234

```
233 Вызывает CHAOS_COLLISION_STAT({ if (IsEnabled()) { StatImp->IncrementRejectedNP(); } })
```

<a id="sym-1403598"></a>

## Chaos::CollisionStats::FStatData::FinalizeData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 236 · function

```
void Chaos::CollisionStats::FStatData::FinalizeData()
```

AST · строки 236–239

```
238 Вызывает CHAOS_COLLISION_STAT({ if (IsEnabled()) { StatImp->FinalizeData(); } })
```

<a id="sym-1403599"></a>

## Chaos::CollisionStats::FStatData::Print

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/StatsData.h, строка 241 · function

```
void Chaos::CollisionStats::FStatData::Print()
```

AST · строки 241–244

```
243 Вызывает CHAOS_COLLISION_STAT({ if (IsEnabled()) { StatImp->Print(); } })
```

<a id="sym-1403600"></a>

## Chaos::TriQuadPrismInflation

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 31 · function

```
FRealSingle Chaos::TriQuadPrismInflation()
```

AST · строки 31–31

```
31 Возвращает 0.1f
```

<a id="sym-1403601"></a>

## Chaos::DefaultHorizonEpsilon

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 32 · function

```
FRealSingle Chaos::DefaultHorizonEpsilon()
```

AST · строки 32–32

```
32 Возвращает 0.1f
```

<a id="sym-1403602"></a>

## Chaos::FConvexBuilder::Params::Params

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 54 · function

```
Chaos::FConvexBuilder::Params::Params()
```

AST · строки 54–56

```
55 Инициализирует — : HorizonEpsilon(DefaultHorizonEpsilon())
56 Пустое тело функции.
```

<a id="sym-1403603"></a>

## Chaos::FConvexBuilder::SuggestEpsilon

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 61 · function

```
FRealType Chaos::FConvexBuilder::SuggestEpsilon(const TArray<FVec3Type> & InVertices)
```

AST · строки 61–91

```
63 Если (ComputeHorizonEpsilonFromMeshExtends == 0)
66   Возвращает DefaultHorizonEpsilon()
73 Объявляет — FVec3Type MaxAxes(TNumericLimits<FRealType>::Lowest());
74 Объявляет — const int32 NumVertices = InVertices.Num();
76 Если (NumVertices <= 1)
78   Возвращает FLT_EPSILON
81 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
83   Объявляет — FVec3Type PositionAbs = InVertices[Index].GetAbs();
85   Записывает в MaxAxes[0] значение FMath::Max(MaxAxes[0], PositionAbs[0])
86   Записывает в MaxAxes[1] значение FMath::Max(MaxAxes[1], PositionAbs[1])
87   Записывает в MaxAxes[2] значение FMath::Max(MaxAxes[2], PositionAbs[2])
90 Возвращает 3.0f * (MaxAxes[0] + MaxAxes[1] + MaxAxes[2]) * FLT_EPSILON
```

<a id="sym-1403604"></a>

## Chaos::FConvexBuilder::IsValidTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 93 · function

```
bool Chaos::FConvexBuilder::IsValidTriangle(const FVec3Type & A,const FVec3Type & B,const FVec3Type & C,FVec3Type & OutNormal)
```

AST · строки 93–100

```
95 Объявляет — const FVec3Type BA = B - A;
96 Объявляет — const FVec3Type CA = C - A;
97 Объявляет — const FVec3Type Cross = FVec3Type::CrossProduct(BA, CA);
98 Записывает в OutNormal значение Cross.GetUnsafeNormal()
99 Возвращает Cross.Size() > 1e-4
```

<a id="sym-1403605"></a>

## Chaos::FConvexBuilder::IsValidTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 102 · function

```
bool Chaos::FConvexBuilder::IsValidTriangle(const FVec3Type & A,const FVec3Type & B,const FVec3Type & C)
```

AST · строки 102–106

```
104 Объявляет — FVec3Type Normal(0);
105 Возвращает IsValidTriangle(A, B, C, Normal)
```

<a id="sym-1403606"></a>

## Chaos::FConvexBuilder::IsValidQuad

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 108 · function

```
bool Chaos::FConvexBuilder::IsValidQuad(const FVec3Type & A,const FVec3Type & B,const FVec3Type & C,const FVec3Type & D,FVec3Type & OutNormal)
```

AST · строки 108–114

```
110 Объявляет — const UE::Math::TPlane<FRealType> TriPlane(A, B, C);
111 Объявляет — const FRealType DPointDistance = FMath::Abs(TriPlane.PlaneDot(D));
112 Записывает в OutNormal значение FVec3Type(TriPlane.X, TriPlane.Y, TriPlane.Z)
113 Возвращает FMath::IsNearlyEqual(DPointDistance, FRealType(0), FRealType(UE_KINDA_SMALL_NUMBER))
```

<a id="sym-1403607"></a>

## Chaos::FConvexBuilder::IsPlanarShape

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 116 · function

```
bool Chaos::FConvexBuilder::IsPlanarShape(const TArray<FVec3Type> & InVertices,FVec3Type & OutNormal)
```

AST · строки 116–142

```
118 Объявляет — bool bResult = false;
119 Объявляет — const int32 NumVertices = InVertices.Num();
121 Если (NumVertices <= 3)
124   Возвращает false
126 Иначе
128   Объявляет — const UE::Math::TPlane<FRealType> TriPlane(InVertices[0], InVertices[1], InVertices[2]);
129   Записывает в OutNormal значение FVec3Type(TriPlane.X, TriPlane.Y, TriPlane.Z)
131   Цикл — for (int32 Index = 3; Index < NumVertices; ++Index)
133     Объявляет — const FRealType PointPlaneDot = FMath::Abs(TriPlane.PlaneDot(InVertices[Index]));
134     Если (!FMath::IsNearlyEqual(PointPlaneDot, FRealType(0), FRealType(UE_KINDA_SMALL_NUMBER)))
136       Возвращает false
141 Возвращает true
```

<a id="sym-1403608"></a>

## Chaos::FConvexBuilder::FConvexFace::FConvexFace

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 157 · function

```
Chaos::FConvexBuilder::FConvexFace::FConvexFace(int32 InPoolIdx,const FPlaneType & FacePlane)
```

AST · строки 157–161

```
158 Инициализирует — : PoolIdx(InPoolIdx)
160 Вызывает Reset(FacePlane)
```

<a id="sym-1403609"></a>

## Chaos::FConvexBuilder::FConvexFace::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 163 · function

```
void Chaos::FConvexBuilder::FConvexFace::Reset(const FPlaneType & FacePlane)
```

AST · строки 163–167

```
165 Записывает в ConflictList значение nullptr
166 Записывает в Plane значение FacePlane
```

<a id="sym-1403610"></a>

## Chaos::FConvexBuilder::FConvexFace::FConvexFace

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 170 · prototype

```
Chaos::FConvexBuilder::FConvexFace::FConvexFace()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403611"></a>

## Chaos::FConvexBuilder::FConvexFace::~FConvexFace

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 171 · prototype

```
Chaos::FConvexBuilder::FConvexFace::~FConvexFace()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403612"></a>

## Chaos::FConvexBuilder::FHalfEdge::FHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 187 · function

```
Chaos::FConvexBuilder::FHalfEdge::FHalfEdge(int32 InPoolIdx,int32 InVertex)
```

AST · строки 187–191

```
188 Инициализирует — : PoolIdx(InPoolIdx)
190 Вызывает Reset(InVertex)
```

<a id="sym-1403613"></a>

## Chaos::FConvexBuilder::FHalfEdge::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 193 · function

```
void Chaos::FConvexBuilder::FHalfEdge::Reset(int32 InVertex)
```

Выполняет присваивание Vertex из InVertex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в Vertex значение InVertex
```

<a id="sym-1403614"></a>

## Chaos::FConvexBuilder::FHalfEdge::FHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 199 · prototype

```
Chaos::FConvexBuilder::FHalfEdge::FHalfEdge()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403615"></a>

## Chaos::FConvexBuilder::FHalfEdge::~FHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 200 · prototype

```
Chaos::FConvexBuilder::FHalfEdge::~FHalfEdge()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403616"></a>

## Chaos::FConvexBuilder::FMemPool::AllocHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 209 · function

```
FHalfEdge * Chaos::FConvexBuilder::FMemPool::AllocHalfEdge(int32 InVertex=-1)
```

AST · строки 209–224

```
211 Если (HalfEdgesFreeIndices.Num())
213   Объявляет — const uint32 Idx = HalfEdgesFreeIndices.Pop(EAllowShrinking::No);
214   Объявляет — FHalfEdge* FreeHalfEdge = &HalfEdges[Idx];
215   Вызывает FreeHalfEdge->Reset(InVertex)
216   Вызывает ensure(FreeHalfEdge->PoolIdx == Idx)
217   Возвращает FreeHalfEdge
219 Иначе
221   Объявляет — int32 Idx = HalfEdges.AddElement(FHalfEdge(HalfEdges.Num(), InVertex));
222   Возвращает &HalfEdges[Idx]
```

<a id="sym-1403617"></a>

## Chaos::FConvexBuilder::FMemPool::AllocConvexFace

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 226 · function

```
FConvexFace * Chaos::FConvexBuilder::FMemPool::AllocConvexFace(const FPlaneType & FacePlane)
```

AST · строки 226–241

```
228 Если (FacesFreeIndices.Num())
230   Объявляет — const uint32 Idx = FacesFreeIndices.Pop(EAllowShrinking::No);
231   Объявляет — FConvexFace* FreeFace = &Faces[Idx];
232   Вызывает FreeFace->Reset(FacePlane)
233   Вызывает ensure(FreeFace->PoolIdx == Idx)
234   Возвращает FreeFace
236 Иначе
238   Объявляет — int32 Idx = Faces.AddElement(FConvexFace(Faces.Num(), FacePlane));
239   Возвращает &Faces[Idx]
```

<a id="sym-1403618"></a>

## Chaos::FConvexBuilder::FMemPool::FreeHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 243 · function

```
void Chaos::FConvexBuilder::FMemPool::FreeHalfEdge(FHalfEdge * HalfEdge)
```

Передаёт управление HalfEdgesFreeIndices.Add с аргументами HalfEdge->PoolIdx. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает HalfEdgesFreeIndices.Add(HalfEdge->PoolIdx)
```

<a id="sym-1403619"></a>

## Chaos::FConvexBuilder::FMemPool::FreeConvexFace

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 248 · function

```
void Chaos::FConvexBuilder::FMemPool::FreeConvexFace(FConvexFace * Face)
```

Передаёт управление FacesFreeIndices.Add с аргументами Face->PoolIdx. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает FacesFreeIndices.Add(Face->PoolIdx)
```

<a id="sym-1403620"></a>

## Chaos::FConvexBuilder::Build

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 263 · prototype

```
void Chaos::FConvexBuilder::Build(const TArray<FVec3Type> & InVertices,TArray<FPlaneType> & OutPlanes,TArray<TArray<int32>> & OutFaceIndices,TArray<FVec3Type> & OutVertices,FAABB3Type & OutLocalBounds,EBuildMethod BuildMethod=EBuildMethod::Default)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395568)

<a id="sym-1403621"></a>

## Chaos::FConvexBuilder::UseConvexHull3

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 265 · prototype

```
bool Chaos::FConvexBuilder::UseConvexHull3(EBuildMethod BuildMethod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403622"></a>

## Chaos::FConvexBuilder::UseConvexHull3Simplifier

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 267 · prototype

```
bool Chaos::FConvexBuilder::UseConvexHull3Simplifier(EBuildMethod BuildMethod)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395565)

<a id="sym-1403623"></a>

## Chaos::FConvexBuilder::BuildIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 269 · prototype

```
void Chaos::FConvexBuilder::BuildIndices(const TArray<FVec3Type> & InVertices,TArray<int32> & OutResultIndexData,EBuildMethod BuildMethod=EBuildMethod::Default)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395566)

<a id="sym-1403624"></a>

## Chaos::FConvexBuilder::BuildConvexHull

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 271 · function

```
void Chaos::FConvexBuilder::BuildConvexHull(const TArray<FVec3Type> & InVertices,TArray<TVec3<int32>> & OutIndices,const Params & InParams=Params ())
```

AST · строки 271–342

```
273 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chaos::BuildConvexHull)
275 Вызывает OutIndices.Reset()
276 Объявляет — FMemPool Pool;
277 Объявляет — FConvexFace* Faces = BuildInitialHull(Pool, InVertices);
278 Если (Faces == nullptr)
280   Завершает вызов без значения
283 Ветка препроцессора — #if DEBUG_HULL_GENERATION
284   Объявляет — FString InitialFacesString("Generated Initial Hull: ");
285   Объявляет — FConvexFace* Current = Faces;
286   Цикл с условием — while(Current)
288     Обновляет InitialFacesString операцией += с FString::Printf(TEXT("(%d %d %d) "), Current->FirstEdge->Vertex, Current->FirstEdge->Next->Vertex, Current->FirstEdge->Prev->Vertex)
289     Записывает в Current значение Current->Next
291   Вызывает UE_LOGF(LogChaos, VeryVerbose, "%ls", *InitialFacesString)
294 Объявляет — FConvexFace* DummyFace = Pool.AllocConvexFace(Faces->Plane);
295 Записывает в DummyFace->Prev значение nullptr
296 Записывает в DummyFace->Next значение Faces
297 Записывает в Faces->Prev значение DummyFace
299 Объявляет — FHalfEdge* ConflictV = FindConflictVertex(InVertices, DummyFace->Next);
300 Цикл с условием — while(ConflictV)
303   Ветка препроцессора — #if DEBUG_HULL_GENERATION
304     Ветка препроцессора — #if DEBUG_HULL_GENERATION_HULLSTEPS_TO_OBJ
305       Вызывает UE_LOGF(LogChaos, VeryVerbose, "# ======================================================")
306       Объявляет — const FVec3Type ConflictPos = InVertices[ConflictV->Vertex];
307       Вызывает UE_LOGF(LogChaos, VeryVerbose, "# GENERATED HULL before adding Vtx %d (%f %f %f)", ConflictV->Vertex, ConflictPos.X, ConflictPos.Y, ConflictPos.Z)
308       Вызывает UE_LOGF(LogChaos, VeryVerbose, "# ------------------------------------------------------")
309       Объявляет — FConvexFace* Face = DummyFace->Next;
310       Цикл с условием — while (Face)
312         Объявляет — const FVector P1 = InVertices[Face->FirstEdge->Prev->Vertex];
313         Объявляет — const FVector P2 = InVertices[Face->FirstEdge->Next->Vertex];
314         Объявляет — const FVector P3 = InVertices[Face->FirstEdge->Vertex];
315         Вызывает UE_LOGF(LogChaos, VeryVerbose, "v %f %f %f", P1.X, P1.Y, P1.Z)
316         Вызывает UE_LOGF(LogChaos, VeryVerbose, "v %f %f %f", P2.X, P2.Y, P2.Z)
317         Вызывает UE_LOGF(LogChaos, VeryVerbose, "v %f %f %f", P3.X, P3.Y, P3.Z)
318         Вызывает UE_LOGF(LogChaos, VeryVerbose, "f -3 -2 -1")
319         Записывает в Face значение Face->Next
324   Если (!AddVertex(Pool, InVertices, ConflictV, InParams))
329     Завершает вызов без значения
331   Записывает в ConflictV значение FindConflictVertex(InVertices, DummyFace->Next)
334 Объявляет — FConvexFace* Cur = DummyFace->Next;
335 Цикл с условием — while(Cur)
338   Вызывает OutIndices.Add(TVec3<int32>(Cur->FirstEdge->Vertex, Cur->FirstEdge->Next->Vertex, Cur->FirstEdge->Next->Next->Vertex))
339   Объявляет — FConvexFace* Next = Cur->Next;
340   Записывает в Cur значение Next
```

<a id="sym-1403625"></a>

## Chaos::FConvexBuilder::BuildConvexHullTriMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 344 · function

```
FTriangleMesh Chaos::FConvexBuilder::BuildConvexHullTriMesh(const TArray<FVec3Type> & InVertices)
```

AST · строки 344–349

```
346 Объявляет — TArray<TVec3<int32>> Indices;
347 Вызывает BuildConvexHull(InVertices, Indices)
348 Возвращает FTriangleMesh(MoveTemp(Indices))
```

<a id="sym-1403626"></a>

## Chaos::FConvexBuilder::IsPerformanceWarning

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 351 · function

```
bool Chaos::FConvexBuilder::IsPerformanceWarning(int32 NumPlanes,int32 NumVertices)
```

AST · строки 351–359

```
353 Если (!PerformGeometryCheck)
355   Возвращает false
358 Возвращает (NumVertices > VerticesThreshold)
```

<a id="sym-1403627"></a>

## Chaos::FConvexBuilder::IsGeometryReductionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 361 · function

```
bool Chaos::FConvexBuilder::IsGeometryReductionEnabled()
```

AST · строки 361–364

```
363 Возвращает (PerformGeometryReduction>0)?true:false
```

<a id="sym-1403628"></a>

## Chaos::FConvexBuilder::PerformanceWarningString

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 366 · function

```
FString Chaos::FConvexBuilder::PerformanceWarningString(int32 NumPlanes,int32 NumVertices)
```

AST · строки 366–369

```
368 Возвращает FString::Printf(TEXT("Planes %d, Vertices %d"), NumPlanes, NumVertices)
```

<a id="sym-1403629"></a>

## Chaos::FConvexBuilder::Simplify

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 371 · function

```
void Chaos::FConvexBuilder::Simplify(TArray<FPlaneType> & InOutPlanes,TArray<TArray<int32>> & InOutFaces,TArray<FVec3Type> & InOutVertices,FAABB3Type & InOutLocalBounds)
```

AST · строки 371–440

```
373 Операция — struct TPair { TPair() : A(-1), B(-1) {} uint32 A; uint32 B; }
380 Объявляет — uint32 NumberOfVerticesRequired = VerticesThreshold;
381 Объявляет — uint32 NumberOfVerticesWeHave = InOutVertices.Num();
382 Объявляет — int32 NumToDelete = NumberOfVerticesWeHave - NumberOfVerticesRequired;
384 Объявляет — int32 Size = InOutVertices.Num();
385 Объявляет — TArray<FVec3Type> Vertices(InOutVertices);
387 Объявляет — TArray<bool> IsDeleted;
388 Вызывает IsDeleted.Reset()
389 Вызывает IsDeleted.Init(false, Size)
391 Если (NumToDelete > 0)
393   Цикл — for (uint32 Iteration = 0; Iteration < (uint32)NumToDelete; Iteration++)
395     Объявляет — TPair ClosestPair;
396     Объявляет — FRealType ClosestDistSqr = FLT_MAX;
398     Цикл — for (int32 A = 0; A < (Size - 1); A++)
400       Если (!IsDeleted[A])
402         Цикл — for (int32 B = A + 1; B < Size; B++)
404           Если (!IsDeleted[B])
406             Объявляет — FVec3Type Vec = Vertices[A] - Vertices[B];
407             Объявляет — FRealType LengthSqr = Vec.SizeSquared();
408             Если (LengthSqr < ClosestDistSqr)
410               Записывает в ClosestDistSqr значение LengthSqr
411               Записывает в ClosestPair.A значение A
412               Записывает в ClosestPair.B значение B
419     Если (ClosestPair.A != -1)
422       Записывает в Vertices[ClosestPair.A] значение Vertices[ClosestPair.A] + (Vertices[ClosestPair.B] - Vertices[ClosestPair.A]) * 0.5f
423       Записывает в IsDeleted[ClosestPair.B] значение true
428 Объявляет — TArray<FVec3Type> TmpVertices;
429 Цикл — for (int Idx = 0; Idx < Vertices.Num(); Idx++)
432   Если (!IsDeleted[Idx])
434     Вызывает TmpVertices.Add(Vertices[Idx])
438 Вызывает Build(TmpVertices, InOutPlanes, InOutFaces, InOutVertices, InOutLocalBounds)
439 Вызывает check(InOutVertices.Num() > 3)
```

<a id="sym-1403630"></a>

## Chaos::FConvexBuilder::Simplify::TPair::TPair

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 375 · function

```
Chaos::FConvexBuilder::Simplify::TPair::TPair()
```

AST · строки 375–375

```
375 Инициализирует — : A(-1), B(-1)
375 Пустое тело функции.
```

<a id="sym-1403631"></a>

## Chaos::FConvexBuilder::IsFaceOutlineConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 442 · function

```
bool Chaos::FConvexBuilder::IsFaceOutlineConvex(const FPlaneType & Plane,const TArray<int32> & Indices,const TArray<FVec3Type> & Vertices)
```

AST · строки 442–485

```
444 Объявляет — TArray<int8> Signs;
445 Вызывает Signs.SetNum(Indices.Num())
447 Если (Indices.Num() < 4)
449   Возвращает true
452 Цикл — for (int32 PointIndex = 0; PointIndex < Indices.Num(); PointIndex++)
454   Объявляет — const int32 Index0 = Indices[PointIndex];
455   Объявляет — const int32 Index1 = Indices[(PointIndex + 1) % Indices.Num()];
456   Объявляет — const int32 Index2 = Indices[(PointIndex + 2) % Indices.Num()];
458   Объявляет — const FVec3Type Point0 = Vertices[Index0];
459   Объявляет — const FVec3Type Point1 = Vertices[Index1];
460   Объявляет — const FVec3Type Point2 = Vertices[Index2];
462   Объявляет — const FVec3Type Segment0(Point1 - Point0);
463   Объявляет — const FVec3Type Segment1(Point2 - Point1);
465   Объявляет — const FVec3Type Cross = FVec3Type::CrossProduct(Segment0, Segment1);
466   Объявляет — const FRealType Dot = FVec3Type::DotProduct(Cross, Plane.Normal());
468   Записывает в Signs[PointIndex] значение static_cast<int8>(FMath::Sign(Dot))
471 Объявляет — int8 RefSign = 0;
472 Перебор — for (const int8 Sign : Signs)
474   Если (RefSign == 0)
476     Записывает в RefSign значение Sign
478   Если (Sign != 0 && RefSign != Sign)
480     Возвращает false
484 Возвращает true
```

<a id="sym-1403632"></a>

## Chaos::FConvexBuilder::RemoveInvalidFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 488 · function

```
void Chaos::FConvexBuilder::RemoveInvalidFaces(TArray<FPlaneType> & InOutPlanes,TArray<TArray<int32>> & InOutFaceVertexIndices)
```

AST · строки 488–503

```
490 Объявляет — int32 PlaneIndex = 0;
491 Цикл с условием — while (PlaneIndex < InOutPlanes.Num())
493   Если (InOutFaceVertexIndices[PlaneIndex].Num() < 3)
495     Вызывает InOutFaceVertexIndices.RemoveAtSwap(PlaneIndex)
496     Вызывает InOutPlanes.RemoveAtSwap(PlaneIndex)
498   Иначе
500     Операция — ++PlaneIndex
```

<a id="sym-1403633"></a>

## Chaos::FConvexBuilder::MergeFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 506 · function

```
void Chaos::FConvexBuilder::MergeFaces(TArray<FPlaneType> & InOutPlanes,TArray<TArray<int32>> & InOutFaceVertexIndices,const TArray<FVec3Type> & Vertices,FRealType DistanceThreshold)
```

AST · строки 506–578

```
508 Объявляет — const FRealType NormalThreshold = 1.e-4f;
511 Цикл — for (int32 PlaneIndex0 = 0; PlaneIndex0 < InOutPlanes.Num(); ++PlaneIndex0)
513   Объявляет — const FPlaneType& Plane0 = InOutPlanes[PlaneIndex0];
514   Объявляет — TArray<int32>& Vertices0 = InOutFaceVertexIndices[PlaneIndex0];
516   Цикл — for (int32 PlaneIndex1 = PlaneIndex0 + 1; PlaneIndex1 < InOutPlanes.Num(); ++PlaneIndex1)
518     Объявляет — const FPlaneType& Plane1 = InOutPlanes[PlaneIndex1];
519     Объявляет — const TArray<int32>& Vertices1 = InOutFaceVertexIndices[PlaneIndex1];
522     Объявляет — const FRealType PlaneNormalDot = FVec3Type::DotProduct(Plane0.Normal(), Plane1.Normal());
523     Если (PlaneNormalDot > 1.0f - NormalThreshold)
526       Объявляет — bool bWithinDistanceThreshold = true;
527       Перебор — for (int32 Plane0VertexIndex : Vertices0)
529         Объявляет — const FVec3Type Plane0Vertex = Vertices[Plane0VertexIndex];
530         Объявляет — const FRealType Plane0VertexDistance = FMath::Abs(FVec3Type::DotProduct(Plane1.X() - Plane0Vertex, Plane1.Normal()));
531         Если (Plane0VertexDistance > DistanceThreshold)
533           Записывает в bWithinDistanceThreshold значение false
534           Выходит из ближайшего цикла или switch — break;
537       Если (bWithinDistanceThreshold)
539         Перебор — for (int32 Plane1VertexIndex : Vertices1)
541           Объявляет — const FVec3Type Plane1Vertex = Vertices[Plane1VertexIndex];
542           Объявляет — const FRealType Plane1VertexDistance = FMath::Abs(FVec3Type::DotProduct(Plane0.X() - Plane1Vertex, Plane0.Normal()));
543           Если (Plane1VertexDistance > DistanceThreshold)
545             Записывает в bWithinDistanceThreshold значение false
546             Выходит из ближайшего цикла или switch — break;
551       Если (bWithinDistanceThreshold)
554         Цикл — for (int32 VertexIndex1 = 0; VertexIndex1 < Vertices1.Num(); ++VertexIndex1)
556           Вызывает Vertices0.AddUnique(Vertices1[VertexIndex1])
560         Вызывает InOutPlanes.RemoveAtSwap(PlaneIndex1, EAllowShrinking::No)
561         Вызывает InOutFaceVertexIndices.RemoveAtSwap(PlaneIndex1, EAllowShrinking::No)
562         Операция — --PlaneIndex1
569 Цикл — for (int32 PlaneIndex0 = 0; PlaneIndex0 < InOutPlanes.Num(); ++PlaneIndex0)
571   Вызывает FinalizeFaces(InOutPlanes[PlaneIndex0], InOutFaceVertexIndices[PlaneIndex0], Vertices)
572   Ветка препроцессора — #if DEBUG_HULL_GENERATION
573     Вызывает ensure(IsFaceOutlineConvex(InOutPlanes[PlaneIndex0], InOutFaceVertexIndices[PlaneIndex0], Vertices))
577 Вызывает RemoveInvalidFaces(InOutPlanes, InOutFaceVertexIndices)
```

<a id="sym-1403634"></a>

## Chaos::FConvexBuilder::MergeColinearEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 584 · function

```
void Chaos::FConvexBuilder::MergeColinearEdges(TArray<FPlaneType> & InOutPlanes,TArray<TArray<int32>> & InOutFaceVertexIndices,TArray<FVec3Type> & InOutVertices,FRealType AngleToleranceCos)
```

AST · строки 584–676

```
586 Вызывает check(InOutPlanes.Num() == InOutFaceVertexIndices.Num())
589 Объявляет — TArray<int32> VertexIndexMap;
590 Вызывает VertexIndexMap.SetNum(InOutVertices.Num())
591 Перебор — for (int32& VertexIndex : VertexIndexMap)
593   Записывает в VertexIndex значение INDEX_NONE
600 Цикл — for (int32 PlaneIndex0 = 0; PlaneIndex0 < InOutFaceVertexIndices.Num(); ++PlaneIndex0)
602   Объявляет — TArray<int32>& FaceVertexIndices = InOutFaceVertexIndices[PlaneIndex0];
603   Если (FaceVertexIndices.Num() > 2)
606     Объявляет — int32 VertexIndex0 = FaceVertexIndices[FaceVertexIndices.Num() - 2];
607     Объявляет — int32 VertexIndex1 = FaceVertexIndices[FaceVertexIndices.Num() - 1];
608     Цикл — for (int32 FaceVertexIndex = 0; FaceVertexIndex < FaceVertexIndices.Num(); ++FaceVertexIndex)
610       Объявляет — int32 VertexIndex2 = FaceVertexIndices[FaceVertexIndex];
613       Объявляет — const FVec3 Edge0 = (InOutVertices[VertexIndex1] - InOutVertices[VertexIndex0]).GetSafeNormal();
614       Объявляет — const FVec3 Edge1 = (InOutVertices[VertexIndex2] - InOutVertices[VertexIndex1]).GetSafeNormal();
615       Объявляет — const FReal CosAngle = FVec3::DotProduct(Edge0, Edge1);
618       Если (CosAngle < (FReal(1) - AngleToleranceCos))
620         Записывает в VertexIndexMap[VertexIndex1] значение VertexIndex1
624       Записывает в VertexIndex0 значение VertexIndex1
625       Записывает в VertexIndex1 значение VertexIndex2
631 Объявляет — int32 NumVerticesRemoved = 0;
632 Цикл — for (int32 VertexIndex = 0; VertexIndex < InOutVertices.Num(); ++VertexIndex)
634   Если (VertexIndexMap[VertexIndex] == INDEX_NONE)
638     Цикл — for (int32 PlaneIndex0 = InOutFaceVertexIndices.Num() - 1; PlaneIndex0 >= 0; --PlaneIndex0)
640       Вызывает InOutFaceVertexIndices[PlaneIndex0].Remove(VertexIndex)
641       Если (InOutFaceVertexIndices[PlaneIndex0].Num() < 3)
643         Вызывает InOutFaceVertexIndices.RemoveAt(PlaneIndex0)
644         Вызывает InOutPlanes.RemoveAt(PlaneIndex0)
647     Операция — ++NumVerticesRemoved
649   Иначе
651     Записывает в VertexIndexMap[VertexIndex] значение VertexIndex - NumVerticesRemoved
655 Если (NumVerticesRemoved > 0)
658   Цикл — for (int32 VertexIndex = InOutVertices.Num() - 1; VertexIndex >= 0; --VertexIndex)
660     Если (VertexIndexMap[VertexIndex] == INDEX_NONE)
662       Вызывает InOutVertices.RemoveAt(VertexIndex)
667   Цикл — for (int32 PlaneIndex0 = 0; PlaneIndex0 < InOutFaceVertexIndices.Num(); ++PlaneIndex0)
669     Объявляет — TArray<int32>& FaceVertexIndices = InOutFaceVertexIndices[PlaneIndex0];
670     Цикл — for (int32 FaceVertexIndex = FaceVertexIndices.Num() - 1; FaceVertexIndex >= 0; --FaceVertexIndex)
672       Записывает в FaceVertexIndices[FaceVertexIndex] значение VertexIndexMap[FaceVertexIndices[FaceVertexIndex]]
```

<a id="sym-1403635"></a>

## Chaos::FConvexBuilder::RemoveInsideFaceVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 679 · function

```
void Chaos::FConvexBuilder::RemoveInsideFaceVertices(const FPlaneType & Face,TArray<int32> & InOutFaceVertexIndices,const TArray<FVec3Type> & Vertices,const FVec3Type & Centroid)
```

AST · строки 679–750

```
682 Если (InOutFaceVertexIndices.Num() < 3)
684   Завершает вызов без значения
687 Объявляет — int32 StartIndex = 0;
688 Объявляет — FRealType FurthestSquaredDistance = TNumericLimits<FRealType>::Lowest();
689 Цикл — for (int32 Index = 0; Index < InOutFaceVertexIndices.Num(); ++Index)
691   Объявляет — const FRealType SquaredDistance = (Vertices[InOutFaceVertexIndices[Index]] - Centroid).SquaredLength();
692   Если (SquaredDistance > FurthestSquaredDistance)
694     Записывает в StartIndex значение Index
695     Записывает в FurthestSquaredDistance значение SquaredDistance
699 Объявляет — const int32 VtxCount = InOutFaceVertexIndices.Num();
701 Операция — struct FPointSegment { int32 VtxIndex; FVec3Type Segment; }
707 Объявляет — const int32 VtxStartIndex = InOutFaceVertexIndices[StartIndex];
708 Объявляет — int32 VtxIndex0 = VtxStartIndex;
709 Объявляет — int32 VtxIndex1 = InOutFaceVertexIndices[(StartIndex + 1) % VtxCount];
711 Объявляет — TArray<FPointSegment> Stack;
712 Вызывает Stack.Push({ VtxIndex0, FVec3Type{0} })
713 Вызывает Stack.Push({ VtxIndex1, Vertices[VtxIndex1] - Vertices[VtxIndex0] })
715 Объявляет — int32 Step = 2;
716 Цикл с условием — while (Step <= VtxCount)
718   Объявляет — const int32 NextIndex = (StartIndex + Step) % VtxCount;
720   Объявляет — const FPointSegment& LastOnStack = Stack.Last();
721   Записывает в VtxIndex0 значение LastOnStack.VtxIndex
722   Записывает в VtxIndex1 значение InOutFaceVertexIndices[NextIndex]
723   Объявляет — const FVec3Type Segment = Vertices[VtxIndex1] - Vertices[VtxIndex0];
725   Объявляет — const FVec3 Cross = FVec3Type::CrossProduct(LastOnStack.Segment, Segment);
726   Если (FVec3Type::DotProduct(Cross, Face.Normal()) >= 0)
728     Если (VtxIndex1 != VtxStartIndex)
730       Вызывает Stack.Push({ VtxIndex1, Segment })
732     Операция — Step++
734   Иначе
736     Вызывает Stack.Pop()
742 Вызывает InOutFaceVertexIndices.Reset()
743 Если (Stack.Num() >= 3)
745   Перебор — for (const FPointSegment& PointSegment : Stack)
747     Вызывает InOutFaceVertexIndices.Add(PointSegment.VtxIndex)
```

<a id="sym-1403636"></a>

## Chaos::FConvexBuilder::SortFaceVerticesCCW

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 753 · function

```
void Chaos::FConvexBuilder::SortFaceVerticesCCW(const FPlaneType & Face,TArray<int32> & InOutFaceVertexIndices,const TArray<FVec3Type> & Vertices,const FVec3Type & Centroid)
```

AST · строки 753–773

```
755 Объявляет — const FMatrix33 FaceMatrix = (FMatrix44f)FRotationMatrix::MakeFromZ(FVector(Face.Normal()));
758 Объявляет — auto VertexScore = [&Centroid, &FaceMatrix, &Vertices](int32 VertexIndex) { const FVec3Type CentroidOffsetDir = (Vertices[VertexIndex] - Centroid).GetSafeNormal(); const FRealType DotX = FVec3Type::DotProduct(CentroidOffsetDir, FaceMatrix.GetAxis(0)); const FRealType DotY = FVec3Type::DotProduct(CentroidOffsetDir, FaceMatrix.GetAxis(1)); const FRealType Score = (DotX >= 0.0f) ? 1.0f + DotY : -1.0f - DotY; return Score; };
767 Объявляет — auto VertexSortPredicate = [&VertexScore](int32 LIndex, int32 RIndex) { return VertexScore(LIndex) < VertexScore(RIndex); };
772 Вызывает InOutFaceVertexIndices.Sort(VertexSortPredicate)
```

<a id="sym-1403637"></a>

## Chaos::FConvexBuilder::SortFaceVerticesCCW::__anon1e4c609f0102

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 759 · function

```
Chaos::FConvexBuilder::SortFaceVerticesCCW::__anon1e4c609f0102(int32 VertexIndex)
```

Лямбда AST · строки 759–765

```
758 Захват лямбды — [&Centroid, &FaceMatrix, &Vertices]
760 Объявляет — const FVec3Type CentroidOffsetDir = (Vertices[VertexIndex] - Centroid).GetSafeNormal();
761 Объявляет — const FRealType DotX = FVec3Type::DotProduct(CentroidOffsetDir, FaceMatrix.GetAxis(0));
762 Объявляет — const FRealType DotY = FVec3Type::DotProduct(CentroidOffsetDir, FaceMatrix.GetAxis(1));
763 Объявляет — const FRealType Score = (DotX >= 0.0f) ? 1.0f + DotY : -1.0f - DotY;
764 Возвращает Score
```

<a id="sym-1403638"></a>

## Chaos::FConvexBuilder::SortFaceVerticesCCW::__anon1e4c609f0202

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 768 · function

```
Chaos::FConvexBuilder::SortFaceVerticesCCW::__anon1e4c609f0202(int32 LIndex, int32 RIndex)
```

Лямбда AST · строки 768–770

```
767 Захват лямбды — [&VertexScore]
769 Возвращает VertexScore(LIndex) < VertexScore(RIndex)
```

<a id="sym-1403639"></a>

## Chaos::FConvexBuilder::FinalizeFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 776 · function

```
void Chaos::FConvexBuilder::FinalizeFaces(const FPlaneType & Face,TArray<int32> & InOutFaceVertexIndices,const TArray<FVec3Type> & Vertices)
```

AST · строки 776–789

```
779 Объявляет — FVec3Type Centroid(0);
780 Цикл — for (int32 VertexIndex = 0; VertexIndex < InOutFaceVertexIndices.Num(); ++VertexIndex)
782   Обновляет Centroid операцией += с Vertices[InOutFaceVertexIndices[VertexIndex]]
784 Обновляет Centroid операцией /= с FRealType(InOutFaceVertexIndices.Num())
786 Вызывает SortFaceVerticesCCW(Face, InOutFaceVertexIndices, Vertices, Centroid)
788 Вызывает RemoveInsideFaceVertices(Face, InOutFaceVertexIndices, Vertices, Centroid)
```

<a id="sym-1403640"></a>

## Chaos::FConvexBuilder::BuildPlaneVertexIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 792 · function

```
void Chaos::FConvexBuilder::BuildPlaneVertexIndices(TArray<FPlaneType> & InPlanes,const TArray<FVec3Type> & Vertices,TArray<TArray<int32>> & OutFaceVertexIndices,const FRealType DistanceTolerance=1.e-3f)
```

AST · строки 792–809

```
794 Вызывает OutFaceVertexIndices.Reset(InPlanes.Num())
795 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InPlanes.Num(); ++PlaneIndex)
797   Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex)
799     Объявляет — const FRealType PlaneVertexDistance = FVec3Type::DotProduct(InPlanes[PlaneIndex].Normal(), Vertices[VertexIndex] - InPlanes[PlaneIndex].X());
800     Если (FMath::Abs(PlaneVertexDistance) < DistanceTolerance)
802       Вызывает OutFaceVertexIndices[PlaneIndex].Add(VertexIndex)
806   Вызывает FinalizeFaces(InPlanes[PlaneIndex], OutFaceVertexIndices[PlaneIndex], Vertices)
808 Вызывает RemoveInvalidFaces(InPlanes, OutFaceVertexIndices)
```

<a id="sym-1403641"></a>

## Chaos::FConvexBuilder::ComputeFaceNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 821 · function

```
FVec3Type Chaos::FConvexBuilder::ComputeFaceNormal(const FVec3Type & A,const FVec3Type & B,const FVec3Type & C)
```

AST · строки 821–824

```
823 Возвращает FVec3Type::CrossProduct((B - A), (C - A))
```

<a id="sym-1403642"></a>

## Chaos::FConvexBuilder::CreateFace

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 826 · function

```
FConvexFace * Chaos::FConvexBuilder::CreateFace(FMemPool & Pool,const TArray<FVec3Type> & InVertices,FHalfEdge * RS,FHalfEdge * ST,FHalfEdge * TR)
```

AST · строки 826–851

```
828 Записывает в RS->Prev значение TR
829 Записывает в RS->Next значение ST
830 Записывает в ST->Prev значение RS
831 Записывает в ST->Next значение TR
832 Записывает в TR->Prev значение ST
833 Записывает в TR->Next значение RS
834 Объявляет — FVec3Type RSTNormal = ComputeFaceNormal(InVertices[RS->Vertex], InVertices[ST->Vertex], InVertices[TR->Vertex]);
835 Объявляет — const FRealType RSTNormalSize = RSTNormal.Size();
836 Если (RSTNormalSize > 0)
838   Записывает в RSTNormal значение RSTNormal * (1 / RSTNormalSize)
840 Иначе
843   Записывает в RSTNormal значение RS->Twin->Face->Plane.Normal()
845 Объявляет — FConvexFace* RST = Pool.AllocConvexFace(FPlaneType(InVertices[RS->Vertex], RSTNormal));
846 Записывает в RST->FirstEdge значение RS
847 Записывает в RS->Face значение RST
848 Записывает в ST->Face значение RST
849 Записывает в TR->Face значение RST
850 Возвращает RST
```

<a id="sym-1403643"></a>

## Chaos::FConvexBuilder::StealConflictList

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 853 · function

```
void Chaos::FConvexBuilder::StealConflictList(FMemPool & Pool,const TArray<FVec3Type> & InVertices,FHalfEdge * OldList,FConvexFace ** Faces,int32 NumFaces)
```

AST · строки 853–910

```
855 Объявляет — FHalfEdge* Cur = OldList;
856 Цикл с условием — while(Cur)
858   Объявляет — FRealType MaxD = 1e-4f;
859   Объявляет — int32 MaxIdx = -1;
860   Цикл — for(int32 Idx = 0; Idx < NumFaces; ++Idx)
862     Объявляет — FRealType Distance = Faces[Idx]->Plane.SignedDistance(InVertices[Cur->Vertex]);
863     Если (Distance > MaxD)
865       Записывает в MaxD значение Distance
866       Записывает в MaxIdx значение Idx
870   Объявляет — bool bDeleteVertex = MaxIdx == -1;
871   Если (!bDeleteVertex)
874     Объявляет — auto PretendNormal = [&InVertices](FHalfEdge* A, FHalfEdge* B, FHalfEdge* C) { return FVec3Type::CrossProduct(InVertices[B->Vertex] - InVertices[A->Vertex], InVertices[C->Vertex] - InVertices[A->Vertex]).SizeSquared(); };
877     Объявляет — FHalfEdge* Edge = Faces[MaxIdx]->FirstEdge;
878     Тело цикла — do
880       Если (PretendNormal(Edge->Prev, Edge, Cur) < 1e-4)
882         Записывает в bDeleteVertex значение true
883         Выходит из ближайшего цикла или switch — break;
885       Записывает в Edge значение Edge->Next
878     Условие продолжения — (Edge != Faces[MaxIdx]->FirstEdge)
889   Если (!bDeleteVertex)
891     Объявляет — FHalfEdge* Next = Cur->Next;
892     Объявляет — FHalfEdge*& ConflictList = Faces[MaxIdx]->ConflictList;
893     Если (ConflictList)
895       Записывает в ConflictList->Prev значение Cur
897     Записывает в Cur->Next значение ConflictList
898     Записывает в ConflictList значение Cur
899     Записывает в Cur->Prev значение nullptr
900     Записывает в Cur значение Next
902   Иначе
905     Объявляет — FHalfEdge* Next = Cur->Next;
906     Вызывает Pool.FreeHalfEdge(Cur)
907     Записывает в Cur значение Next
```

<a id="sym-1403644"></a>

## Chaos::FConvexBuilder::StealConflictList::__anon1e4c609f0302

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 874 · function

```
Chaos::FConvexBuilder::StealConflictList::__anon1e4c609f0302(FHalfEdge* A, FHalfEdge* B, FHalfEdge* C)
```

Лямбда AST · строки 874–876

```
874 Захват лямбды — [&InVertices]
875 Возвращает FVec3Type::CrossProduct(InVertices[B->Vertex] - InVertices[A->Vertex], InVertices[C->Vertex] - InVertices[A->Vertex]).SizeSquared()
```

<a id="sym-1403645"></a>

## Chaos::FConvexBuilder::BuildInitialHull

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 912 · function

```
FConvexFace * Chaos::FConvexBuilder::BuildInitialHull(FMemPool & Pool,const TArray<FVec3Type> & InVertices)
```

AST · строки 912–1081

```
914 Если (InVertices.Num() < 4)
916   Возвращает nullptr
919 Объявляет — constexpr FRealType Epsilon = 1e-4f;
921 Объявляет — const int32 NumVertices = InVertices.Num();
925 Объявляет — FRealType MinX = TNumericLimits<FRealType>::Max();
926 Объявляет — FRealType MaxX = TNumericLimits<FRealType>::Lowest();
927 Объявляет — FHalfEdge* A = nullptr;
928 Объявляет — FHalfEdge* B = nullptr;
929 Объявляет — FHalfEdge* DummyHalfEdge = Pool.AllocHalfEdge(-1);
930 Записывает в DummyHalfEdge->Prev значение nullptr
931 Записывает в DummyHalfEdge->Next значение nullptr
932 Объявляет — FHalfEdge* Prev = DummyHalfEdge;
934 Цикл — for (int32 i = 0; i < NumVertices; ++i)
936   Объявляет — FHalfEdge* VHalf = Pool.AllocHalfEdge(i);
937   Записывает в Prev->Next значение VHalf
938   Записывает в VHalf->Prev значение Prev
939   Записывает в VHalf->Next значение nullptr
940   Объявляет — const FVec3Type& V = InVertices[i];
942   Если (V[0] < MinX)
944     Записывает в MinX значение V[0]
945     Записывает в A значение VHalf
947   Если (V[0] > MaxX)
949     Записывает в MaxX значение V[0]
950     Записывает в B значение VHalf
953   Записывает в Prev значение VHalf
956 Вызывает check(A && B)
957 Если (A == B || (InVertices[A->Vertex] - InVertices[B->Vertex]).SizeSquared() < Epsilon)
959   Возвращает nullptr
963 Записывает в A->Prev->Next значение A->Next
964 Если (A->Next)
966   Записывает в A->Next->Prev значение A->Prev
968 Записывает в B->Prev->Next значение B->Next
969 Если (B->Next)
971   Записывает в B->Next->Prev значение B->Prev
975 Объявляет — FRealType MaxTriSize = Epsilon;
976 Объявляет — const FVec3Type AToB = InVertices[B->Vertex] - InVertices[A->Vertex];
977 Объявляет — FHalfEdge* C = nullptr;
978 Цикл — for(FHalfEdge* V = DummyHalfEdge->Next; V; V = V->Next)
980   Объявляет — FRealType TriSize = FVec3Type::CrossProduct(AToB, InVertices[V->Vertex] - InVertices[A->Vertex]).SizeSquared();
981   Если (TriSize > MaxTriSize)
983     Записывает в MaxTriSize значение TriSize
984     Записывает в C значение V
988 Если (C == nullptr)
990   Возвращает nullptr
994 Записывает в C->Prev->Next значение C->Next
995 Если (C->Next)
997   Записывает в C->Next->Prev значение C->Prev
1001 Объявляет — const FVec3Type AToC = InVertices[C->Vertex] - InVertices[A->Vertex];
1002 Объявляет — const FVec3Type Normal = FVec3Type::CrossProduct(AToB, AToC).GetSafeNormal();
1004 Объявляет — FRealType MaxPosDistance = Epsilon;
1005 Объявляет — FRealType MaxNegDistance = Epsilon;
1006 Объявляет — FHalfEdge* PosD = nullptr;
1007 Объявляет — FHalfEdge* NegD = nullptr;
1008 Цикл — for(FHalfEdge* V = DummyHalfEdge->Next; V; V = V->Next)
1010   Объявляет — FRealType Dot = FVec3Type::DotProduct(InVertices[V->Vertex] - InVertices[A->Vertex], Normal);
1011   Если (Dot > MaxPosDistance)
1013     Записывает в MaxPosDistance значение Dot
1014     Записывает в PosD значение V
1016   Если (-Dot > MaxNegDistance)
1018     Записывает в MaxNegDistance значение -Dot
1019     Записывает в NegD значение V
1023 Если (MaxNegDistance == Epsilon && MaxPosDistance == Epsilon)
1025   Возвращает nullptr
1028 Объявляет — const bool bPositive = MaxNegDistance < MaxPosDistance;
1029 Объявляет — FHalfEdge* D = bPositive ? PosD : NegD;
1030 Вызывает check(D)
1033 Записывает в D->Prev->Next значение D->Next
1034 Если (D->Next)
1036   Записывает в D->Next->Prev значение D->Prev
1041 Объявляет — FHalfEdge* Edges[4] = {A, B, C, D};
1044 Если (bPositive)
1047   Объявляет — FHalfEdge* Tmp = Edges[0];
1048   Записывает в Edges[0] значение Edges[1]
1049   Записывает в Edges[1] значение Tmp
1052 Объявляет — FConvexFace* Faces[4];
1053 Записывает в Faces[0] значение CreateFace(Pool, InVertices, Edges[0], Edges[1], Edges[2])
1054 Записывает в Faces[1] значение CreateFace(Pool, InVertices, Pool.AllocHalfEdge(Edges[1]->Vertex), Pool.AllocHalfEdge(Edges[0]->Vertex), Edges[3])
1055 Записывает в Faces[2] значение CreateFace(Pool, InVertices, Pool.AllocHalfEdge(Edges[0]->Vertex), Pool.AllocHalfEdge(Edges[2]->Vertex), Pool.AllocHalfEdge(Edges[3]->Vertex))
1056 Записывает в Faces[3] значение CreateFace(Pool, InVertices, Pool.AllocHalfEdge(Edges[2]->Vertex), Pool.AllocHalfEdge(Edges[1]->Vertex), Pool.AllocHalfEdge(Edges[3]->Vertex))
1058 Объявляет — auto MakeTwins = [](FHalfEdge* E1, FHalfEdge* E2) { E1->Twin = E2; E2->Twin = E1; };
1063 Вызывает MakeTwins(Edges[0], Faces[1]->FirstEdge)
1064 Вызывает MakeTwins(Edges[1], Faces[3]->FirstEdge)
1065 Вызывает MakeTwins(Edges[2], Faces[2]->FirstEdge)
1066 Вызывает MakeTwins(Faces[1]->FirstEdge->Next, Faces[2]->FirstEdge->Prev)
1067 Вызывает MakeTwins(Faces[1]->FirstEdge->Prev, Faces[3]->FirstEdge->Next)
1068 Вызывает MakeTwins(Faces[2]->FirstEdge->Next, Faces[3]->FirstEdge->Prev)
1070 Записывает в Faces[0]->Prev значение nullptr
1071 Цикл — for(int i = 1; i < 4; ++i)
1073   Записывает в Faces[i - 1]->Next значение Faces[i]
1074   Записывает в Faces[i]->Prev значение Faces[i - 1]
1076 Записывает в Faces[3]->Next значение nullptr
1079 Вызывает StealConflictList(Pool, InVertices, DummyHalfEdge->Next, Faces, 4)
1080 Возвращает Faces[0]
```

<a id="sym-1403646"></a>

## Chaos::FConvexBuilder::BuildInitialHull::__anon1e4c609f0402

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 1058 · function

```
Chaos::FConvexBuilder::BuildInitialHull::__anon1e4c609f0402(FHalfEdge* E1, FHalfEdge* E2)
```

Лямбда AST · строки 1058–1061

```
1058 Захват лямбды — []
1059 Записывает в E1->Twin значение E2
1060 Записывает в E2->Twin значение E1
```

<a id="sym-1403647"></a>

## Chaos::FConvexBuilder::FindConflictVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 1083 · function

```
FHalfEdge * Chaos::FConvexBuilder::FindConflictVertex(const TArray<FVec3Type> & InVertices,FConvexFace * FaceList)
```

AST · строки 1083–1128

```
1085 Вызывает UE_CLOGF(DEBUG_HULL_GENERATION, LogChaos, VeryVerbose, "Finding conflict vertex")
1087 Цикл — for(FConvexFace* CurFace = FaceList; CurFace; CurFace = CurFace->Next)
1089   Вызывает UE_CLOGF(DEBUG_HULL_GENERATION, LogChaos, VeryVerbose, "\tTesting Face (%d %d %d)", CurFace->FirstEdge->Vertex, CurFace->FirstEdge->Next->Vertex, CurFace->FirstEdge->Prev->Vertex)
1091   Объявляет — FRealType MaxD = TNumericLimits<FRealType>::Lowest();
1092   Объявляет — FHalfEdge* MaxV = nullptr;
1093   Цикл — for(FHalfEdge* CurFaceVertex = CurFace->ConflictList; CurFaceVertex; CurFaceVertex = CurFaceVertex->Next)
1096     Объявляет — FRealType Dist = FVec3Type::DotProduct(InVertices[CurFaceVertex->Vertex], CurFace->Plane.Normal());
1097     Если (Dist > MaxD)
1099       Записывает в MaxD значение Dist
1100       Записывает в MaxV значение CurFaceVertex
1104   Вызывает UE_CLOGF((DEBUG_HULL_GENERATION && !MaxV), LogChaos, VeryVerbose, "\t\tNo Conflict List")
1105   Вызывает UE_CLOGF((DEBUG_HULL_GENERATION && MaxV), LogChaos, VeryVerbose, "\t\tFound %d at distance %f", MaxV->Vertex, MaxD)
1107   Вызывает check(CurFace->ConflictList == nullptr || MaxV)
1108   Если (MaxV)
1110     Если (MaxV->Prev)
1112       Записывает в MaxV->Prev->Next значение MaxV->Next
1114     Если (MaxV->Next)
1116       Записывает в MaxV->Next->Prev значение MaxV->Prev
1118     Если (MaxV == CurFace->ConflictList)
1120       Записывает в CurFace->ConflictList значение MaxV->Next
1122     Записывает в MaxV->Face значение CurFace
1123     Возвращает MaxV
1127 Возвращает nullptr
```

<a id="sym-1403648"></a>

## Chaos::FConvexBuilder::BuildHorizon

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 1130 · function

```
void Chaos::FConvexBuilder::BuildHorizon(const TArray<FVec3Type> & InVertices,FHalfEdge * ConflictV,TArray<FHalfEdge * > & HorizonEdges,TArray<FConvexFace * > & FacesToDelete,const Params & InParams)
```

AST · строки 1130–1235

```
1132 Ветка препроцессора — #if DEBUG_HULL_GENERATION
1133   Вызывает UE_LOGF(LogChaos, VeryVerbose, "Generate horizon - START")
1138 Объявляет — const FRealType Epsilon = InParams.HorizonEpsilon;
1139 Объявляет — const FVec3Type V = InVertices[ConflictV->Vertex];
1140 Объявляет — TSet<FConvexFace*> Processed;
1141 Объявляет — TArray<FHalfEdge*> Queue;
1142 Вызывает check(ConflictV->Face)
1143 Вызывает Queue.Add(ConflictV->Face->FirstEdge->Prev)
1144 Вызывает Queue.Add(ConflictV->Face->FirstEdge->Next)
1145 Вызывает Queue.Add(ConflictV->Face->FirstEdge)
1146 Вызывает FacesToDelete.Add(ConflictV->Face)
1147 Цикл с условием — while(Queue.Num())
1149   Ветка препроцессора — #if DEBUG_HULL_GENERATION
1150     Объявляет — FString QueueString("\t Queue (");
1151     Перебор — for (const FHalfEdge* QueuedEdge : Queue)
1153       Обновляет QueueString операцией += с FString::Printf(TEXT(" [%d - %d] "), QueuedEdge->Vertex, QueuedEdge->Next->Vertex)
1155     Обновляет QueueString операцией += с TEXT(")")
1156     Вызывает UE_LOGF(LogChaos, VeryVerbose, "%ls", *QueueString)
1159   Объявляет — FHalfEdge* Edge = Queue.Pop(EAllowShrinking::No);
1160   Вызывает Processed.Add(Edge->Face)
1161   Объявляет — FHalfEdge* Twin = Edge->Twin;
1162   Объявляет — FConvexFace* NextFace = Twin->Face;
1164   Ветка препроцессора — #if DEBUG_HULL_GENERATION
1165     Вызывает UE_LOGF(LogChaos, VeryVerbose, "\tPop edge [%d - %d] from queue", Edge->Vertex, Edge->Next->Vertex)
1168   Если (Processed.Contains(NextFace))
1170     Ветка препроцессора — #if DEBUG_HULL_GENERATION
1171       Вызывает UE_LOGF(LogChaos, VeryVerbose, "\tTwin Face [%d] already processed - skip", NextFace)
1173     Переходит к следующей итерации — continue;
1175   Объявляет — const FRealType Distance = NextFace->Plane.SignedDistance(V);
1176   Если (Distance > Epsilon)
1178     Ветка препроцессора — #if DEBUG_HULL_GENERATION
1179       Вызывает UE_LOGF(LogChaos, VeryVerbose, "\tDistance [%f] > Epsilon [%f] - add to queue", Distance, Epsilon)
1181     Вызывает Queue.Add(Twin->Prev)
1182     Вызывает Queue.Add(Twin->Next)
1183     Вызывает FacesToDelete.Add(NextFace)
1185   Иначе
1187     Ветка препроцессора — #if DEBUG_HULL_GENERATION
1188       Вызывает UE_LOGF(LogChaos, VeryVerbose, "\tAdd [%d - %d] to horizon ", Edge->Vertex, Edge->Next->Vertex)
1192     Если (HorizonEdges.Num() == 0 || Edge->Vertex == HorizonEdges[HorizonEdges.Num()-1]->Next->Vertex)
1194       Вызывает HorizonEdges.Add(Edge)
1196     Иначе
1198       Ветка препроцессора — #if DEBUG_HULL_GENERATION
1199         Вызывает UE_LOGF(LogChaos, VeryVerbose, "\tNON VALID EDGE LOOP - internal horizon edge detected [%d - %d] - skipping ", Edge->Vertex, Edge->Next->Vertex)
1205 Ветка препроцессора — #if DEBUG_HULL_GENERATION
1206   Ветка препроцессора — #if DEBUG_HULL_GENERATION_BUILDHORIZON_TO_OBJ
1207     Вызывает UE_LOGF(LogChaos, VeryVerbose, "# ======================================================")
1208     Объявляет — const FVec3Type ConflictPos = InVertices[ConflictV->Vertex];
1209     Вызывает UE_LOGF(LogChaos, VeryVerbose, "# BUILD_HORIZON - Conflict Vertex = %d (%f %f %f)", ConflictV->Vertex, ConflictPos.X, ConflictPos.Y, ConflictPos.Z)
1210     Вызывает UE_LOGF(LogChaos, VeryVerbose, "# ------------------------------------------------------")
1211     Цикл — for (TSet<FConvexFace*>::TConstIterator SetIt(Processed); SetIt; ++SetIt)
1213       Объявляет — const FConvexFace* Face = *SetIt;
1214       Объявляет — const FVector P1 = InVertices[Face->FirstEdge->Prev->Vertex];
1215       Объявляет — const FVector P2 = InVertices[Face->FirstEdge->Next->Vertex];
1216       Объявляет — const FVector P3 = InVertices[Face->FirstEdge->Vertex];
1217       Вызывает UE_LOGF(LogChaos, VeryVerbose, "v %f %f %f", P1.X, P1.Y, P1.Z)
1218       Вызывает UE_LOGF(LogChaos, VeryVerbose, "v %f %f %f", P2.X, P2.Y, P2.Z)
1219       Вызывает UE_LOGF(LogChaos, VeryVerbose, "v %f %f %f", P3.X, P3.Y, P3.Z)
1220       Вызывает UE_LOGF(LogChaos, VeryVerbose, "f -3 -2 -1")
1224   Объявляет — FString HorizonString("> Final Horizon: (");
1225   Перебор — for (const FHalfEdge* HorizonEdge : HorizonEdges)
1227     Обновляет HorizonString операцией += с FString::Printf(TEXT("%d (%d)"), HorizonEdge->Vertex, HorizonEdge->Next->Vertex)
1229   Обновляет HorizonString операцией += с TEXT(")")
1230   Вызывает UE_LOGF(LogChaos, VeryVerbose, "%ls", *HorizonString)
1232   Вызывает UE_LOGF(LogChaos, VeryVerbose, "Generate horizon - END")
```

<a id="sym-1403649"></a>

## Chaos::FConvexBuilder::BuildFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 1237 · function

```
bool Chaos::FConvexBuilder::BuildFaces(FMemPool & Pool,const TArray<FVec3Type> & InVertices,const FHalfEdge * ConflictV,const TArray<FHalfEdge * > & HorizonEdges,const TArray<FConvexFace * > & OldFaces,TArray<FConvexFace * > & NewFaces)
```

AST · строки 1237–1308

```
1240 Если (!(HorizonEdges.Num() >= 3))
1242   Возвращает false
1244 Вызывает NewFaces.Reserve(HorizonEdges.Num())
1245 Объявляет — FHalfEdge* PrevEdge = nullptr;
1246 Цикл — for(int32 HorizonIdx = 0; HorizonIdx < HorizonEdges.Num(); ++HorizonIdx)
1248   Объявляет — FHalfEdge* OriginalEdge = HorizonEdges[HorizonIdx];
1249   Объявляет — FHalfEdge* NewHorizonEdge = Pool.AllocHalfEdge(OriginalEdge->Vertex);
1250   Записывает в NewHorizonEdge->Twin значение OriginalEdge->Twin
1251   Записывает в NewHorizonEdge->Twin->Twin значение NewHorizonEdge
1252   Объявляет — FHalfEdge* HorizonNext = Pool.AllocHalfEdge(OriginalEdge->Next->Vertex);
1254   Если (!(HorizonNext->Vertex == HorizonEdges[(HorizonIdx + 1) % HorizonEdges.Num()]->Vertex))
1256     Возвращает false
1258   Объявляет — FHalfEdge* V = Pool.AllocHalfEdge(ConflictV->Vertex);
1259   Записывает в V->Twin значение PrevEdge
1260   Если (PrevEdge)
1262     Записывает в PrevEdge->Twin значение V
1264   Записывает в PrevEdge значение HorizonNext
1267   Объявляет — FConvexFace* NewFace = CreateFace(Pool, InVertices, NewHorizonEdge, HorizonNext, V);
1268   Если (NewFaces.Num() > 0)
1270     Записывает в NewFace->Prev значение NewFaces[NewFaces.Num() - 1]
1271     Записывает в NewFaces[NewFaces.Num() - 1]->Next значение NewFace
1273   Иначе
1275     Записывает в NewFace->Prev значение nullptr
1277   Вызывает NewFaces.Add(NewFace)
1281 Если (!PrevEdge)
1283   Возвращает false
1285 Записывает в NewFaces[0]->FirstEdge->Prev->Twin значение PrevEdge
1286 Записывает в PrevEdge->Twin значение NewFaces[0]->FirstEdge->Prev
1287 Записывает в NewFaces[NewFaces.Num() - 1]->Next значение nullptr
1290 Перебор — for(FConvexFace* OldFace : OldFaces)
1292   Вызывает StealConflictList(Pool, InVertices, OldFace->ConflictList, &NewFaces[0], NewFaces.Num())
1296 Объявляет — FConvexFace* OldFace = ConflictV->Face;
1297 Объявляет — FConvexFace* StartFace = NewFaces[0];
1298 Объявляет — FConvexFace* EndFace = NewFaces[NewFaces.Num() - 1];
1299 Если (OldFace->Next)
1301   Записывает в OldFace->Next->Prev значение EndFace
1303 Записывает в EndFace->Next значение OldFace->Next
1304 Записывает в OldFace->Next значение StartFace
1305 Записывает в StartFace->Prev значение OldFace
1307 Возвращает true
```

<a id="sym-1403650"></a>

## Chaos::FConvexBuilder::AddVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionConvexMesh.h, строка 1310 · function

```
bool Chaos::FConvexBuilder::AddVertex(FMemPool & Pool,const TArray<FVec3Type> & InVertices,FHalfEdge * ConflictV,const Params & InParams)
```

AST · строки 1310–1364

```
1312 Вызывает UE_CLOGF(DEBUG_HULL_GENERATION, LogChaos, VeryVerbose, "Adding Vertex %d", ConflictV->Vertex)
1314 Объявляет — TArray<FHalfEdge*> HorizonEdges;
1315 Объявляет — TArray<FConvexFace*> FacesToDelete;
1316 Вызывает BuildHorizon(InVertices, ConflictV, HorizonEdges, FacesToDelete, InParams)
1318 Объявляет — TArray<FConvexFace*> NewFaces;
1319 Если (!ensure(BuildFaces(Pool, InVertices, ConflictV, HorizonEdges, FacesToDelete, NewFaces)))
1321   Возвращает false
1324 Ветка препроцессора — #if DEBUG_HULL_GENERATION
1325   Объявляет — FString NewFaceString("\tNew Faces: ");
1326   Перебор — for(const FConvexFace* Face : NewFaces)
1328     Обновляет NewFaceString операцией += с FString::Printf(TEXT("(%d %d %d) "), Face->FirstEdge->Vertex, Face->FirstEdge->Next->Vertex, Face->FirstEdge->Prev->Vertex)
1330   Вызывает UE_LOGF(LogChaos, VeryVerbose, "%ls", *NewFaceString)
1332   Объявляет — FString DeleteFaceString("\tDelete Faces: ");
1333   Перебор — for(const FConvexFace* Face : FacesToDelete)
1335     Обновляет DeleteFaceString операцией += с FString::Printf(TEXT("(%d %d %d) "), Face->FirstEdge->Vertex, Face->FirstEdge->Next->Vertex, Face->FirstEdge->Prev->Vertex)
1337   Вызывает UE_LOGF(LogChaos, VeryVerbose, "%ls", *DeleteFaceString)
1340 Перебор — for(FConvexFace* Face : FacesToDelete)
1342   Объявляет — FHalfEdge* Edge = Face->FirstEdge;
1343   Тело цикла — do
1345     Объявляет — FHalfEdge* Next = Edge->Next;
1346     Вызывает Pool.FreeHalfEdge(Next)
1347     Записывает в Edge значение Next
1343   Условие продолжения — (Edge != Face->FirstEdge)
1349   Если (Face->Prev)
1351     Записывает в Face->Prev->Next значение Face->Next
1353   Если (Face->Next)
1355     Записывает в Face->Next->Prev значение Face->Prev
1357   Вызывает Pool.FreeConvexFace(Face)
1363 Возвращает true
```

<a id="sym-1403651"></a>

## Chaos::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 25 · prototype

```
Chaos::ENUM_CLASS_FLAGS(EFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1403652"></a>

## Chaos::LexToString

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 27 · function

```
const TCHAR * Chaos::LexToString(EFilterFlags FilterFlag)
```

AST · строки 27–42

```
29 Выбор ветви — switch (FilterFlag)
31   Ветка EFilterFlags::None
31     Возвращает TEXT("None")
32   Ветка EFilterFlags::SimpleCollision
32     Возвращает TEXT("SimpleCollision")
33   Ветка EFilterFlags::ComplexCollision
33     Возвращает TEXT("ComplexCollision")
34   Ветка EFilterFlags::CCD
34     Возвращает TEXT("CCD")
35   Ветка EFilterFlags::ContactNotify
35     Возвращает TEXT("ContactNotify")
36   Ветка EFilterFlags::StaticShape
36     Возвращает TEXT("StaticShape")
37   Ветка EFilterFlags::ModifyContacts
37     Возвращает TEXT("ModifyContacts")
38   Ветка EFilterFlags::KinematicKinematicPairs
38     Возвращает TEXT("KinematicKinematicPairs")
39   Ветка EFilterFlags::All
39     Возвращает TEXT("All")
40   Ветка default
40     Возвращает TEXT("Invalid")
```

<a id="sym-1403653"></a>

## FCollisionFilterData::FCollisionFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 52 · function

```
FCollisionFilterData::FCollisionFilterData()
```

AST · строки 52–55

```
54 Записывает в Word0 значение Word1 = Word2 = Word3 = 0
```

<a id="sym-1403654"></a>

## FCollisionFilterData::HasFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 57 · function

```
bool FCollisionFilterData::HasFlag(Chaos::EFilterFlags InFlag) const
```

AST · строки 57–61

```
59 Объявляет — const uint32 FilterFlags = (Word3 & 0xFFFFFF);
60 Возвращает FilterFlags & static_cast<uint32>(InFlag)
```

<a id="sym-1403655"></a>

## operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 63 · function

```
bool operator !=(const FCollisionFilterData & A,const FCollisionFilterData & B)
```

AST · строки 63–66

```
65 Возвращает A.Word0!=B.Word0 || A.Word1!=B.Word1 || A.Word2!=B.Word2 || A.Word3!=B.Word3
```

<a id="sym-1403656"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 69 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,FCollisionFilterData & Filter)
```

Границы Ctags · строки 69–73

```
71 Операция — Ar << Filter.Word0 << Filter.Word1 << Filter.Word2 << Filter.Word3
72 Возвращает Ar
```

<a id="sym-1403657"></a>

## Chaos::Filter::FInstanceData::FInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 96 · prototype

```
Chaos::Filter::FInstanceData::FInstanceData()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403658"></a>

## Chaos::Filter::FInstanceData::FInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 97 · prototype

```
Chaos::Filter::FInstanceData::FInstanceData(const uint32 InOwnerId,const uint32 ComponentId)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395585)

<a id="sym-1403659"></a>

## Chaos::Filter::FInstanceData::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 99 · prototype

```
bool Chaos::Filter::FInstanceData::operator ==(const FInstanceData &) const
```

Явное объявление · строки 99–99

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403660"></a>

## Chaos::Filter::FInstanceData::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 100 · prototype

```
bool Chaos::Filter::FInstanceData::operator !=(const FInstanceData &) const
```

Явное объявление · строки 100–100

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403661"></a>

## Chaos::Filter::FInstanceData::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 102 · prototype

```
bool Chaos::Filter::FInstanceData::IsValid() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395586)

<a id="sym-1403662"></a>

## Chaos::Filter::FInstanceData::GetActorId

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 104 · prototype

```
uint32 Chaos::Filter::FInstanceData::GetActorId() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395587)

<a id="sym-1403663"></a>

## Chaos::Filter::FInstanceData::SetActorId

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 105 · prototype

```
void Chaos::Filter::FInstanceData::SetActorId(const uint32 InActorId)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395588)

<a id="sym-1403664"></a>

## Chaos::Filter::FInstanceData::GetOwnerId

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 106 · prototype

```
uint32 Chaos::Filter::FInstanceData::GetOwnerId() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395589)

<a id="sym-1403665"></a>

## Chaos::Filter::FInstanceData::SetOwnerId

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 107 · prototype

```
void Chaos::Filter::FInstanceData::SetOwnerId(const uint32 InOwnerId)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395590)

<a id="sym-1403666"></a>

## Chaos::Filter::FInstanceData::GetComponentId

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 109 · prototype

```
UE_INTERNAL uint32 Chaos::Filter::FInstanceData::GetComponentId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1403667"></a>

## Chaos::Filter::FInstanceData::SetComponentId

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 110 · prototype

```
UE_INTERNAL void Chaos::Filter::FInstanceData::SetComponentId(const uint32 InComponentId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403668"></a>

## Chaos::Filter::FInstanceData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 112 · prototype

```
void Chaos::Filter::FInstanceData::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395593)

<a id="sym-1403669"></a>

## Chaos::Filter::FInstanceData::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 113 · prototype

```
FString Chaos::Filter::FInstanceData::ToString() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395594)

<a id="sym-1403670"></a>

## Chaos::Filter::FShapeFilterData::FShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 125 · prototype

```
Chaos::Filter::FShapeFilterData::FShapeFilterData()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403671"></a>

## Chaos::Filter::FShapeFilterData::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 127 · prototype

```
bool Chaos::Filter::FShapeFilterData::operator ==(const FShapeFilterData &) const
```

Явное объявление · строки 127–127

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403672"></a>

## Chaos::Filter::FShapeFilterData::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 128 · prototype

```
bool Chaos::Filter::FShapeFilterData::operator !=(const FShapeFilterData &) const
```

Явное объявление · строки 128–128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403673"></a>

## Chaos::Filter::FShapeFilterData::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 130 · prototype

```
bool Chaos::Filter::FShapeFilterData::IsValid() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395595)

<a id="sym-1403674"></a>

## Chaos::Filter::FShapeFilterData::IsSimValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 131 · prototype

```
bool Chaos::Filter::FShapeFilterData::IsSimValid() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395596)

<a id="sym-1403675"></a>

## Chaos::Filter::FShapeFilterData::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 133 · prototype

```
EFilterFlags Chaos::Filter::FShapeFilterData::GetFlags() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395597)

<a id="sym-1403676"></a>

## Chaos::Filter::FShapeFilterData::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 134 · prototype

```
void Chaos::Filter::FShapeFilterData::SetFlags(EFilterFlags InFlags)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395598)

<a id="sym-1403677"></a>

## Chaos::Filter::FShapeFilterData::HasFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 135 · prototype

```
bool Chaos::Filter::FShapeFilterData::HasFlag(EFilterFlags InFlag) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395599)

<a id="sym-1403678"></a>

## Chaos::Filter::FShapeFilterData::GetMaskFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 137 · prototype

```
uint8 Chaos::Filter::FShapeFilterData::GetMaskFilter() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395600)

<a id="sym-1403679"></a>

## Chaos::Filter::FShapeFilterData::SetMaskFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 138 · prototype

```
void Chaos::Filter::FShapeFilterData::SetMaskFilter(uint8 MaskFilter)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395601)

<a id="sym-1403680"></a>

## Chaos::Filter::FShapeFilterData::GetCollisionChannelIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 140 · prototype

```
uint8 Chaos::Filter::FShapeFilterData::GetCollisionChannelIndex() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395602)

<a id="sym-1403681"></a>

## Chaos::Filter::FShapeFilterData::GetCollisionChannelMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 141 · prototype

```
uint64 Chaos::Filter::FShapeFilterData::GetCollisionChannelMask() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395603)

<a id="sym-1403682"></a>

## Chaos::Filter::FShapeFilterData::IsCollisionChannelSet

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 142 · prototype

```
bool Chaos::Filter::FShapeFilterData::IsCollisionChannelSet(const uint32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395604)

<a id="sym-1403683"></a>

## Chaos::Filter::FShapeFilterData::GetBlockChannels

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 144 · prototype

```
uint64 Chaos::Filter::FShapeFilterData::GetBlockChannels() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395605)

<a id="sym-1403684"></a>

## Chaos::Filter::FShapeFilterData::GetOverlapChannels

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 145 · prototype

```
uint64 Chaos::Filter::FShapeFilterData::GetOverlapChannels() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395606)

<a id="sym-1403685"></a>

## Chaos::Filter::FShapeFilterData::GetQueryBlockChannels

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 147 · prototype

```
uint64 Chaos::Filter::FShapeFilterData::GetQueryBlockChannels() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395607)

<a id="sym-1403686"></a>

## Chaos::Filter::FShapeFilterData::GetQueryOverlapChannels

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 149 · prototype

```
uint64 Chaos::Filter::FShapeFilterData::GetQueryOverlapChannels() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395608)

<a id="sym-1403687"></a>

## Chaos::Filter::FShapeFilterData::GetSimBlockChannels

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 151 · prototype

```
uint64 Chaos::Filter::FShapeFilterData::GetSimBlockChannels() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395609)

<a id="sym-1403688"></a>

## Chaos::Filter::FShapeFilterData::NarrowFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 154 · prototype

```
ENarrowFilterResult Chaos::Filter::FShapeFilterData::NarrowFilter(const FShapeFilterData & OtherShape) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395610)

Комментарий исходника

```
Filter API
```

<a id="sym-1403689"></a>

## Chaos::Filter::FShapeFilterData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 156 · prototype

```
void Chaos::Filter::FShapeFilterData::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395611)

<a id="sym-1403690"></a>

## Chaos::Filter::FShapeFilterData::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 157 · prototype

```
FString Chaos::Filter::FShapeFilterData::ToString() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395612)

<a id="sym-1403691"></a>

## Chaos::Filter::FShapeFilterData::GetLegacyWord3

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 159 · prototype

```
UE_INTERNAL uint32 Chaos::Filter::FShapeFilterData::GetLegacyWord3() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1403692"></a>

## Chaos::Filter::FShapeFilterData::Store

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 161 · prototype

```
UE_INTERNAL void Chaos::Filter::FShapeFilterData::Store(FCollisionFilterData & QueryData,FCollisionFilterData & SimData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1403693"></a>

## Chaos::Filter::FShapeFilterData::Load

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 162 · prototype

```
UE_INTERNAL void Chaos::Filter::FShapeFilterData::Load(const FCollisionFilterData & QueryData,const FCollisionFilterData & SimData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403694"></a>

## Chaos::Filter::FShapeUnionFilterData::FShapeUnionFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 177 · prototype

```
Chaos::Filter::FShapeUnionFilterData::FShapeUnionFilterData()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403695"></a>

## Chaos::Filter::FShapeUnionFilterData::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 179 · prototype

```
bool Chaos::Filter::FShapeUnionFilterData::operator ==(const FShapeUnionFilterData &) const
```

Явное объявление · строки 179–179

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403696"></a>

## Chaos::Filter::FShapeUnionFilterData::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 180 · prototype

```
bool Chaos::Filter::FShapeUnionFilterData::operator !=(const FShapeUnionFilterData &) const
```

Явное объявление · строки 180–180

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403697"></a>

## Chaos::Filter::FShapeUnionFilterData::Combine

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 182 · prototype

```
void Chaos::Filter::FShapeUnionFilterData::Combine(const FShapeFilterData & ShapeFilter,bool bQueryEnabled=true,bool bSimEnabled=true)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395616)

<a id="sym-1403698"></a>

## Chaos::Filter::FShapeUnionFilterData::BroadFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 185 · prototype

```
EBroadFilterResult Chaos::Filter::FShapeUnionFilterData::BroadFilter(const FShapeUnionFilterData & OtherFilter) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395617)

Комментарий исходника

```
Filter API
```

<a id="sym-1403699"></a>

## Chaos::Filter::FShapeUnionFilterData::BroadFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 186 · prototype

```
EBroadFilterResult Chaos::Filter::FShapeUnionFilterData::BroadFilter(const FQueryFilterData & QueryFilter) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395618)

<a id="sym-1403700"></a>

## Chaos::Filter::FQueryFilterData::FQueryFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 204 · prototype

```
Chaos::Filter::FQueryFilterData::FQueryFilterData()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403701"></a>

## Chaos::Filter::FQueryFilterData::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 206 · prototype

```
bool Chaos::Filter::FQueryFilterData::operator ==(const FQueryFilterData &) const
```

Явное объявление · строки 206–206

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403702"></a>

## Chaos::Filter::FQueryFilterData::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 207 · prototype

```
bool Chaos::Filter::FQueryFilterData::operator !=(const FQueryFilterData &) const
```

Явное объявление · строки 207–207

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403703"></a>

## Chaos::Filter::FQueryFilterData::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 209 · prototype

```
bool Chaos::Filter::FQueryFilterData::IsValid() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395619)

<a id="sym-1403704"></a>

## Chaos::Filter::FQueryFilterData::GetQueryType

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 211 · prototype

```
EQueryType Chaos::Filter::FQueryFilterData::GetQueryType() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395620)

<a id="sym-1403705"></a>

## Chaos::Filter::FQueryFilterData::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 213 · prototype

```
EFilterFlags Chaos::Filter::FQueryFilterData::GetFlags() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395621)

<a id="sym-1403706"></a>

## Chaos::Filter::FQueryFilterData::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 214 · prototype

```
void Chaos::Filter::FQueryFilterData::SetFlags(EFilterFlags InFlags)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395622)

<a id="sym-1403707"></a>

## Chaos::Filter::FQueryFilterData::HasFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 215 · prototype

```
bool Chaos::Filter::FQueryFilterData::HasFlag(EFilterFlags InFlag) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395623)

<a id="sym-1403708"></a>

## Chaos::Filter::FQueryFilterData::GetIgnoreMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 217 · prototype

```
uint8 Chaos::Filter::FQueryFilterData::GetIgnoreMask() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395624)

<a id="sym-1403709"></a>

## Chaos::Filter::FQueryFilterData::GetCollisionChannelIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 220 · prototype

```
uint8 Chaos::Filter::FQueryFilterData::GetCollisionChannelIndex() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395625)

Комментарий исходника

```
Channel API
```

<a id="sym-1403710"></a>

## Chaos::Filter::FQueryFilterData::GetCollisionChannelMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 221 · prototype

```
uint64 Chaos::Filter::FQueryFilterData::GetCollisionChannelMask() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395626)

<a id="sym-1403711"></a>

## Chaos::Filter::FQueryFilterData::IsCollisionChannelSet

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 222 · prototype

```
bool Chaos::Filter::FQueryFilterData::IsCollisionChannelSet(const uint32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395627)

<a id="sym-1403712"></a>

## Chaos::Filter::FQueryFilterData::GetBlockChannels

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 223 · prototype

```
uint64 Chaos::Filter::FQueryFilterData::GetBlockChannels() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395628)

<a id="sym-1403713"></a>

## Chaos::Filter::FQueryFilterData::GetOverlapChannels

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 224 · prototype

```
uint64 Chaos::Filter::FQueryFilterData::GetOverlapChannels() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395629)

<a id="sym-1403714"></a>

## Chaos::Filter::FQueryFilterData::GetObjectTypesToQueryMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 227 · prototype

```
uint64 Chaos::Filter::FQueryFilterData::GetObjectTypesToQueryMask() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395630)

Комментарий исходника

```
ObjectType API
```

<a id="sym-1403715"></a>

## Chaos::Filter::FQueryFilterData::IsMultiQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 228 · prototype

```
bool Chaos::Filter::FQueryFilterData::IsMultiQuery() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395631)

<a id="sym-1403716"></a>

## Chaos::Filter::FQueryFilterData::NarrowFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 231 · prototype

```
ENarrowFilterResult Chaos::Filter::FQueryFilterData::NarrowFilter(const FShapeFilterData & ShapeFilter) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395632)

Комментарий исходника

```
Filter API
```

<a id="sym-1403717"></a>

## Chaos::Filter::FQueryFilterData::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 233 · prototype

```
FString Chaos::Filter::FQueryFilterData::ToString() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395633)

<a id="sym-1403718"></a>

## Chaos::Filter::FQueryFilterData::ChannelTypeNarrowFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 240 · prototype

```
ENarrowFilterResult Chaos::Filter::FQueryFilterData::ChannelTypeNarrowFilter(const FShapeFilterData & ShapeFilter) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395634)

<a id="sym-1403719"></a>

## Chaos::Filter::FQueryFilterData::ObjectTypeNarrowFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 241 · prototype

```
ENarrowFilterResult Chaos::Filter::FQueryFilterData::ObjectTypeNarrowFilter(const FShapeFilterData & ShapeFilter) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395635)

<a id="sym-1403720"></a>

## Chaos::Filter::FCombinedShapeFilterData::FCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 252 · prototype

```
Chaos::Filter::FCombinedShapeFilterData::FCombinedShapeFilterData()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403721"></a>

## Chaos::Filter::FCombinedShapeFilterData::FCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 253 · prototype

```
Chaos::Filter::FCombinedShapeFilterData::FCombinedShapeFilterData(const FShapeFilterData & InShapeFilter,const FInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395636)

<a id="sym-1403722"></a>

## Chaos::Filter::FCombinedShapeFilterData::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 255 · prototype

```
bool Chaos::Filter::FCombinedShapeFilterData::operator ==(const FCombinedShapeFilterData &) const
```

Явное объявление · строки 255–255

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403723"></a>

## Chaos::Filter::FCombinedShapeFilterData::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 256 · prototype

```
bool Chaos::Filter::FCombinedShapeFilterData::operator !=(const FCombinedShapeFilterData &) const
```

Явное объявление · строки 256–256

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1403724"></a>

## Chaos::Filter::FCombinedShapeFilterData::GetInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 258 · prototype

```
const FInstanceData & Chaos::Filter::FCombinedShapeFilterData::GetInstanceData() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395637)

<a id="sym-1403725"></a>

## Chaos::Filter::FCombinedShapeFilterData::SetInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 259 · prototype

```
void Chaos::Filter::FCombinedShapeFilterData::SetInstanceData(const FInstanceData & InData)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395638)

<a id="sym-1403726"></a>

## Chaos::Filter::FCombinedShapeFilterData::GetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 261 · prototype

```
const FShapeFilterData & Chaos::Filter::FCombinedShapeFilterData::GetShapeFilterData() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395639)

<a id="sym-1403727"></a>

## Chaos::Filter::FCombinedShapeFilterData::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 262 · prototype

```
void Chaos::Filter::FCombinedShapeFilterData::SetShapeFilterData(const FShapeFilterData & InData)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395640)

<a id="sym-1403728"></a>

## Chaos::Filter::FCombinedShapeFilterData::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 264 · prototype

```
bool Chaos::Filter::FCombinedShapeFilterData::IsValid() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395641)

<a id="sym-1403729"></a>

## Chaos::Filter::FCombinedShapeFilterData::IsSimValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 265 · prototype

```
UE_INTERNAL bool Chaos::Filter::FCombinedShapeFilterData::IsSimValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1403730"></a>

## Chaos::Filter::FShapeFilterBuilder::FShapeFilterBuilder

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 276 · prototype

```
Chaos::Filter::FShapeFilterBuilder::FShapeFilterBuilder()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1403731"></a>

## Chaos::Filter::FShapeFilterBuilder::FShapeFilterBuilder

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 277 · prototype

```
Chaos::Filter::FShapeFilterBuilder::FShapeFilterBuilder(const FShapeFilterData & InFilterData)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395643)

<a id="sym-1403732"></a>

## Chaos::Filter::FShapeFilterBuilder::SetCollisionChannelIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 280 · prototype

```
FShapeFilterBuilder & Chaos::Filter::FShapeFilterBuilder::SetCollisionChannelIndex(const uint8 ChannelIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395644)

Комментарий исходника

```
TODO @ JoshD: Eventually deprecated and replace with SetChannelMask
```

<a id="sym-1403733"></a>

## Chaos::Filter::FShapeFilterBuilder::SetBlockChannelMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 281 · prototype

```
FShapeFilterBuilder & Chaos::Filter::FShapeFilterBuilder::SetBlockChannelMask(const uint64 BlockMask)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395645)

<a id="sym-1403734"></a>

## Chaos::Filter::FShapeFilterBuilder::SetOverlapChannelMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 282 · prototype

```
FShapeFilterBuilder & Chaos::Filter::FShapeFilterBuilder::SetOverlapChannelMask(const uint64 OverlapMask)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395646)

<a id="sym-1403735"></a>

## Chaos::Filter::FShapeFilterBuilder::SetMaskFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 283 · prototype

```
FShapeFilterBuilder & Chaos::Filter::FShapeFilterBuilder::SetMaskFilter(const uint8 InMaskFilter)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395647)

<a id="sym-1403736"></a>

## Chaos::Filter::FShapeFilterBuilder::SetFilterFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 284 · prototype

```
FShapeFilterBuilder & Chaos::Filter::FShapeFilterBuilder::SetFilterFlags(const EFilterFlags InFilterFlags)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395648)

<a id="sym-1403737"></a>

## Chaos::Filter::FShapeFilterBuilder::SetFilterFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 285 · prototype

```
FShapeFilterBuilder & Chaos::Filter::FShapeFilterBuilder::SetFilterFlags(const EFilterFlags InFilterFlags,bool bEnabled)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395649)

<a id="sym-1403738"></a>

## Chaos::Filter::FShapeFilterBuilder::Build

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 287 · prototype

```
FShapeFilterData Chaos::Filter::FShapeFilterBuilder::Build() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395650)

<a id="sym-1403739"></a>

## Chaos::Filter::FShapeFilterBuilder::BuildBlockAll

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 288 · prototype

```
FShapeFilterData Chaos::Filter::FShapeFilterBuilder::BuildBlockAll(const EFilterFlags InFilterFlags=EFilterFlags::None)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395651)

<a id="sym-1403740"></a>

## Chaos::Filter::FShapeFilterBuilder::BuildFromLegacySimFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 290 · prototype

```
UE_INTERNAL FShapeFilterData Chaos::Filter::FShapeFilterBuilder::BuildFromLegacySimFilter(const FCollisionFilterData & SimFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403741"></a>

## Chaos::Filter::FShapeFilterBuilder::BuildFromLegacyShapeFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 291 · prototype

```
UE_INTERNAL FCombinedShapeFilterData Chaos::Filter::FShapeFilterBuilder::BuildFromLegacyShapeFilter(const FCollisionFilterData & QueryFilterData,const FCollisionFilterData & SimFilterData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 651](symbols-1396.md#sym-1395654) · [строка 659](symbols-1396.md#sym-1395655)

<a id="sym-1403742"></a>

## Chaos::Filter::FShapeFilterBuilder::SetLegacyShapeQueryFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 293 · prototype

```
UE_INTERNAL void Chaos::Filter::FShapeFilterBuilder::SetLegacyShapeQueryFilter(FCombinedShapeFilterData & CombinedShapeFilterData,const FCollisionFilterData & QueryFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403743"></a>

## Chaos::Filter::FShapeFilterBuilder::SetLegacyShapeSimFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 294 · prototype

```
UE_INTERNAL void Chaos::Filter::FShapeFilterBuilder::SetLegacyShapeSimFilter(FCombinedShapeFilterData & CombinedShapeFilterData,const FCollisionFilterData & SimFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403744"></a>

## Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 296 · prototype

```
UE_INTERNAL void Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeFilter(const FCombinedShapeFilterData & CombinedShapeFilterData,FCollisionFilterData & OutQueryFilterData,FCollisionFilterData & OutSimFilterData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 680](symbols-1396.md#sym-1395657) · [строка 687](symbols-1396.md#sym-1395658) · [строка 847](symbols-1410.md#sym-1409887)

<a id="sym-1403745"></a>

## Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeQueryFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 297 · prototype

```
UE_INTERNAL FCollisionFilterData Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeQueryFilter(const FCombinedShapeFilterData & CombinedShapeFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403746"></a>

## Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeSimFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 298 · prototype

```
UE_INTERNAL FCollisionFilterData Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeSimFilter(const FCombinedShapeFilterData & CombinedShapeFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403747"></a>

## Chaos::Filter::FShapeFilterBuilder::GetWord3FromNewSimFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 300 · prototype

```
UE_INTERNAL uint32 Chaos::Filter::FShapeFilterBuilder::GetWord3FromNewSimFilter(const uint32 SimWord3,const uint32 QueryWord3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403748"></a>

## Chaos::Filter::FShapeFilterBuilder::GetWord3FromNewQueryFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 301 · prototype

```
UE_INTERNAL uint32 Chaos::Filter::FShapeFilterBuilder::GetWord3FromNewQueryFilter(const uint32 QueryWord3,const uint32 SimWord3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403749"></a>

## Chaos::Filter::FShapeFilterBuilder::LoadFromLegacySerialization

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 303 · prototype

```
UE_INTERNAL FCombinedShapeFilterData Chaos::Filter::FShapeFilterBuilder::LoadFromLegacySerialization(const FCollisionFilterData & QueryFilterData,const FCollisionFilterData & SimFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403750"></a>

## Chaos::Filter::FShapeFilterBuilder::BuildFromLegacyShapeFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 306 · prototype

```
void Chaos::Filter::FShapeFilterBuilder::BuildFromLegacyShapeFilter(const FCollisionFilterData & QueryFilterData,const FCollisionFilterData & SimFilterData,const uint32 BlockChannels,const uint32 Word3,FCombinedShapeFilterData & OutCombinedShapeFilterData)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395662)

<a id="sym-1403751"></a>

## Chaos::Filter::FQueryFilterBuilder::BuildFromLegacyQueryFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 314 · prototype

```
UE_INTERNAL FQueryFilterData Chaos::Filter::FQueryFilterBuilder::BuildFromLegacyQueryFilter(const FCollisionFilterData & QueryFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403752"></a>

## Chaos::Filter::FQueryFilterBuilder::GetLegacyQueryFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 315 · prototype

```
UE_INTERNAL FCollisionFilterData Chaos::Filter::FQueryFilterBuilder::GetLegacyQueryFilter(const FQueryFilterData & QueryFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1403753"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::FQueryObjectFilterBuilder

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 322 · prototype

```
Chaos::Filter::FQueryObjectFilterBuilder::FQueryObjectFilterBuilder()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395665)

<a id="sym-1403754"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::FQueryObjectFilterBuilder

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 323 · prototype

```
Chaos::Filter::FQueryObjectFilterBuilder::FQueryObjectFilterBuilder(const FQueryFilterData & InFilter)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395666)

<a id="sym-1403755"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::SetObjectTypes

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 325 · prototype

```
FQueryObjectFilterBuilder & Chaos::Filter::FQueryObjectFilterBuilder::SetObjectTypes(uint64 ObjectTypes)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395667)

<a id="sym-1403756"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::SetMultiQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 326 · prototype

```
FQueryObjectFilterBuilder & Chaos::Filter::FQueryObjectFilterBuilder::SetMultiQuery(bool bMultiQuery)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395668)

<a id="sym-1403757"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::SetMaskFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 327 · prototype

```
FQueryObjectFilterBuilder & Chaos::Filter::FQueryObjectFilterBuilder::SetMaskFilter(const uint8 InMaskFilter)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395669)

<a id="sym-1403758"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::SetFilterFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 328 · prototype

```
FQueryObjectFilterBuilder & Chaos::Filter::FQueryObjectFilterBuilder::SetFilterFlags(const EFilterFlags InFilterFlags)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395670)

<a id="sym-1403759"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::SetFilterFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 329 · prototype

```
FQueryObjectFilterBuilder & Chaos::Filter::FQueryObjectFilterBuilder::SetFilterFlags(const EFilterFlags InFilterFlags,bool bEnabled)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395671)

<a id="sym-1403760"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::Build

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 331 · prototype

```
FQueryFilterData Chaos::Filter::FQueryObjectFilterBuilder::Build() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395672)

<a id="sym-1403761"></a>

## Chaos::Filter::FQueryObjectFilterBuilder::BuildBlockAll

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 332 · prototype

```
FQueryFilterData Chaos::Filter::FQueryObjectFilterBuilder::BuildBlockAll()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395673)

<a id="sym-1403762"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::FQueryTraceFilterBuilder

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 341 · prototype

```
Chaos::Filter::FQueryTraceFilterBuilder::FQueryTraceFilterBuilder()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395674)

<a id="sym-1403763"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::FQueryTraceFilterBuilder

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 342 · prototype

```
Chaos::Filter::FQueryTraceFilterBuilder::FQueryTraceFilterBuilder(const FQueryFilterData & InFilter)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395675)

<a id="sym-1403764"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::SetCollisionChannelIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 345 · prototype

```
FQueryTraceFilterBuilder & Chaos::Filter::FQueryTraceFilterBuilder::SetCollisionChannelIndex(const uint8 CollisionChannelIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395676)

Комментарий исходника

```
TODO @ JoshD: Eventually deprecated and replace with SetChannelMask
```

<a id="sym-1403765"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::SetBlockChannelMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 346 · prototype

```
FQueryTraceFilterBuilder & Chaos::Filter::FQueryTraceFilterBuilder::SetBlockChannelMask(const uint64 BlockChannelMask)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395677)

<a id="sym-1403766"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::SetOverlapChannelMask

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 347 · prototype

```
FQueryTraceFilterBuilder & Chaos::Filter::FQueryTraceFilterBuilder::SetOverlapChannelMask(const uint64 OverlapChannelMask)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395678)

<a id="sym-1403767"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::SetMaskFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 348 · prototype

```
FQueryTraceFilterBuilder & Chaos::Filter::FQueryTraceFilterBuilder::SetMaskFilter(const uint8 InMaskFilter)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395679)

<a id="sym-1403768"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::SetFilterFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 349 · prototype

```
FQueryTraceFilterBuilder & Chaos::Filter::FQueryTraceFilterBuilder::SetFilterFlags(const EFilterFlags InFilterFlags)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395680)

<a id="sym-1403769"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::SetFilterFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 350 · prototype

```
FQueryTraceFilterBuilder & Chaos::Filter::FQueryTraceFilterBuilder::SetFilterFlags(const EFilterFlags InFilterFlags,bool bEnabled)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395681)

<a id="sym-1403770"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::Build

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 352 · prototype

```
FQueryFilterData Chaos::Filter::FQueryTraceFilterBuilder::Build() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395682)

<a id="sym-1403771"></a>

## Chaos::Filter::FQueryTraceFilterBuilder::BuildOverlapAll

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 353 · prototype

```
FQueryFilterData Chaos::Filter::FQueryTraceFilterBuilder::BuildOverlapAll(const EFilterFlags InFilterFlags=EFilterFlags::None)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395683)

<a id="sym-1403772"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 360 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,Chaos::Filter::FInstanceData & Data)
```

Границы Ctags · строки 360–364

```
362 Вызывает Data.Serialize(Ar)
363 Возвращает Ar
```

<a id="sym-1403773"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionFilterData.h, строка 366 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,Chaos::Filter::FShapeFilterData & Data)
```

Границы Ctags · строки 366–370

```
368 Вызывает Data.Serialize(Ar)
369 Возвращает Ar
```

<a id="sym-1403774"></a>

## Chaos::Collisions::UpdateConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 42 · prototype

```
void Chaos::Collisions::UpdateConstraint(FPBDCollisionConstraint & Constraint,const FRigidTransform3 & ShapeWorldTransform0,const FRigidTransform3 & ShapeWorldTransform1,const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395820)

Комментарий исходника

```
@brief Update the contact manifold on the constraint
@note Transforms are shape world-space transforms (not particle transforms)
```

<a id="sym-1403775"></a>

## Chaos::Collisions::UpdateConstraintSwept

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 48 · prototype

```
bool Chaos::Collisions::UpdateConstraintSwept(FPBDCollisionConstraint & Constraint,const FRigidTransform3 & ShapeStartWorldTransform0,const FRigidTransform3 & ShapeStartWorldTransform1,const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395821)

Комментарий исходника

```
@brief Update the contact manifold on the constraint
@note Transforms are shape world-space transforms (not particle transforms) at the start of the sweep. The end of the sweep are the transforms stored in the constraint as ShapeWorldTransform0/1
```

<a id="sym-1403776"></a>

## Chaos::Collisions::CalculateShapePairType

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 53 · prototype

```
EContactShapesType Chaos::Collisions::CalculateShapePairType(const FGeometryParticleHandle * Particle0,const FImplicitObject * Implicit0,const FGeometryParticleHandle * Particle1,const FImplicitObject * Implicit1,bool & bOutSwap)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395822)

Комментарий исходника

```
@brief Determine the shape pair type for use in UpdateConstraints
```

<a id="sym-1403777"></a>

## Chaos::Collisions::ShouldUseCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 58 · prototype

```
bool Chaos::Collisions::ShouldUseCCD(const FGeometryParticleHandle * Particle0,const FVec3 & DeltaX0,const FGeometryParticleHandle * Particle1,const FVec3 & DeltaX1,FVec3 & Dir,FReal & Length)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395774)

Комментарий исходника

```
@brief Whether CCD should be enabled for a contact given the current particle velocities etc
```

<a id="sym-1403778"></a>

## Chaos::Collisions::UpdateLevelsetLevelsetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 61 · prototype

```
void Chaos::Collisions::UpdateLevelsetLevelsetConstraint(const FRigidTransform3 & WorldTransform0,const FRigidTransform3 & WorldTransform1,const FReal Dt,FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395817)

Комментарий исходника

```
@todo(chaos): this should not be exposed but is currently used in tests
```

<a id="sym-1403779"></a>

## Chaos::Collisions::GetImplicitCollisionType

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 70 · prototype

```
EImplicitObjectType Chaos::Collisions::GetImplicitCollisionType(const FGeometryParticleHandle * Particle,const FImplicitObject * Implicit)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395823)

<a id="sym-1403780"></a>

## Chaos::Collisions::ResetChaosCollisionCounters

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 73 · function

```
void Chaos::Collisions::ResetChaosCollisionCounters()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1403781"></a>

## Chaos::Collisions::ConstructConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 76 · function

```
void Chaos::Collisions::ConstructConstraints(TGeometryParticleHandle<FReal,3> * Particle0,TGeometryParticleHandle<FReal,3> * Particle1,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,const FBVHParticles * Simplicial0,const int32 ImplicitID0,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,const FBVHParticles * Simplicial1,const int32 ImplicitID1,const FRigidTransform3 & ParticleWorldTransform0,const FRigidTransform3 & Transform0,const FRigidTransform3 & ParticleWorldTransform1,const FRigidTransform3 & Transform1,const FReal CullDistance,const FReal Dt,const bool bEnableSweep,const FCollisionContext & Context)
```

AST · строки 76–94

```
94 Пустое тело функции.
```

<a id="sym-1403782"></a>

## Chaos::Collisions::ConstructConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 97 · function

```
void Chaos::Collisions::ConstructConstraints(TGeometryParticleHandle<FReal,3> * Particle0,TGeometryParticleHandle<FReal,3> * Particle1,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,const FBVHParticles * Simplicial0,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,const FBVHParticles * Simplicial1,const FRigidTransform3 & ParticleWorldTransform0,const FRigidTransform3 & Transform0,const FRigidTransform3 & ParticleWorldTransform1,const FRigidTransform3 & Transform1,const FReal CullDistance,const FReal Dt,const bool bEnableSweep,const FCollisionContext & Context)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1403783"></a>

## Chaos::Collisions::ConstructConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 101 · function

```
void Chaos::Collisions::ConstructConstraints(TGeometryParticleHandle<FReal,3> * Particle0,TGeometryParticleHandle<FReal,3> * Particle1,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,const FBVHParticles * Simplicial0,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,const FBVHParticles * Simplicial1,const FRigidTransform3 & ParticleWorldTransform0,const FRigidTransform3 & Transform0,const FRigidTransform3 & ParticleWorldTransform1,const FRigidTransform3 & Transform1,const FReal CullDistance,const FReal Dt,const FCollisionContext & Context)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1403784"></a>

## Chaos::Collisions::UpdateConstraintFromGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolution.h, строка 105 · prototype

```
void Chaos::Collisions::UpdateConstraintFromGeometry(FPBDCollisionConstraint & Constraint,const FRigidTransform3 & ParticleTransform0,const FRigidTransform3 & ParticleTransform1,const FReal Dt)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395824)

<a id="sym-1403785"></a>

## Chaos::Collisions::GetTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 21 · prototype

```
FRigidTransform3 Chaos::Collisions::GetTransform(const TGeometryParticleHandle<FReal,3> * Particle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395827)

<a id="sym-1403786"></a>

## Chaos::Collisions::ComputeFactorMatrix3

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 24 · function

```
TMatrix33<TRealType> Chaos::Collisions::ComputeFactorMatrix3(const TVec3<TRealType> & V,const TMatrix33<TRealType> & M,const TRealType Im)
```

AST · строки 24–36

```
28 Вызывает check(Im > FLT_MIN)
29 Возвращает TMatrix33<TRealType>( -V[2] * (-V[2] * M.M[1][1] + V[1] * M.M[2][1]) + V[1] * (-V[2] * M.M[2][1] + V[1] * M.M[2][2]) + Im, V[2] * (-V[2] * M.M[1][0] + V[1] * M.M[2][0]) - V[0] * (-V[2] * M.M[2][1] + V[1] * M.M[2][2]), -V[1] * (-V[2] * M.M[1][0] + V[1] * M.M[2][0]) + V[0] * (-V[2] * M.M[1][1] + V[1] * M.M[2][1]), V[2] * (V[2] * M.M[0][0] - V[0] * M.M[2][0]) - V[0] * (V[2] * M.M[2][0] - V[0] * M.M[2][2]) + Im, -V[1] * (V[2] * M.M[0][0] - V[0] * M.M[2][0]) + V[0] * (V[2] * M.M[1][0] - V[0] * M.M[2][1]), -V[1] * (-V[1] * M.M[0][0] + V[0] * M.M[1][0]) + V[0] * (-V[1] * M.M[1][0] + V[0] * M.M[1][1]) + Im)
```

<a id="sym-1403787"></a>

## Chaos::Collisions::ComputeFactorDiagonal3

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 44 · function

```
TVec3<TRealType> Chaos::Collisions::ComputeFactorDiagonal3(const TVec3<TRealType> & V,const TMatrix33<TRealType> & M,const TRealType Im)
```

AST · строки 44–53

```
48 Вызывает check(Im > FLT_MIN)
49 Возвращает TVec3<TRealType>( -V[2] * (-V[2] * M.M[1][1] + V[1] * M.M[2][1]) + V[1] * (-V[2] * M.M[2][1] + V[1] * M.M[2][2]) + Im, V[2] * ( V[2] * M.M[0][0] - V[0] * M.M[2][0]) - V[0] * ( V[2] * M.M[2][0] - V[0] * M.M[2][2]) + Im, -V[1] * (-V[1] * M.M[0][0] + V[0] * M.M[1][0]) + V[0] * (-V[1] * M.M[1][0] + V[0] * M.M[1][1]) + Im)
```

<a id="sym-1403788"></a>

## Chaos::Collisions::GetEnergyClampedImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 56 · prototype

```
FVec3 Chaos::Collisions::GetEnergyClampedImpulse(const TPBDRigidParticleHandle<FReal,3> * PBDRigid0,const TPBDRigidParticleHandle<FReal,3> * PBDRigid1,const FVec3 & Impulse,const FVec3 & VectorToPoint1,const FVec3 & VectorToPoint2,const FVec3 & Velocity1,const FVec3 & Velocity2)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395828)

<a id="sym-1403789"></a>

## Chaos::Collisions::GetEnergyClampedImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 58 · prototype

```
FVec3 Chaos::Collisions::GetEnergyClampedImpulse(const FVec3 & Impulse,FReal InvM0,const FMatrix33 & InvI0,FReal InvM1,const FMatrix33 & InvI1,const FRotation3 & Q0,const FVec3 & V0,const FVec3 & W0,const FRotation3 & Q1,const FVec3 & V1,const FVec3 & W1,const FVec3 & ContactOffset0,const FVec3 & ContactOffset1,const FVec3 & ContactVelocity0,const FVec3 & ContactVelocity1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395829)

<a id="sym-1403790"></a>

## Chaos::Collisions::SampleObjectNoNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 76 · prototype

```
bool Chaos::Collisions::SampleObjectNoNormal(const FImplicitObject & Object,const FRigidTransform3 & ObjectTransform,const FRigidTransform3 & SampleToObjectTransform,const FVec3 & SampleParticle,FReal Thickness,FContactPoint & ContactPoint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395830)

<a id="sym-1403791"></a>

## Chaos::Collisions::SampleObjectNormalAverageHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 79 · prototype

```
bool Chaos::Collisions::SampleObjectNormalAverageHelper(const FImplicitObject & Object,const FRigidTransform3 & ObjectTransform,const FRigidTransform3 & SampleToObjectTransform,const FVec3 & SampleParticle,FReal Thickness,FReal & TotalThickness,FContactPoint & ContactPoint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395831)

<a id="sym-1403792"></a>

## Chaos::Collisions::SampleObject

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 83 · prototype

```
FContactPoint Chaos::Collisions::SampleObject(const FImplicitObject & Object,const FRigidTransform3 & ObjectTransform,const FBVHParticles & SampleParticles,const FRigidTransform3 & SampleParticlesTransform,FReal Thickness)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1396.md#sym-1395832) · [вариант 2](symbols-1396.md#sym-1395833)

<a id="sym-1403793"></a>

## Chaos::Collisions::FindRelevantShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/CollisionResolutionUtil.h, строка 86 · prototype

```
TArray<Pair<const FImplicitObject *,FRigidTransform3>> Chaos::Collisions::FindRelevantShapes(const FImplicitObject * ParticleObj,const FRigidTransform3 & ParticlesTM,const FImplicitObject & LevelsetObj,const FRigidTransform3 & LevelsetTM,const FReal Thickness)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395834)

<a id="sym-1403794"></a>

## Chaos::FComplex::FComplex

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 11 · function

```
Chaos::FComplex::FComplex()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1403795"></a>

## Chaos::FComplex::FComplex

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 12 · function

```
Chaos::FComplex::FComplex(const FReal Real,const FReal Imaginary)
```

AST · строки 12–13

```
13 Инициализирует — : MReal(Real), MImaginary(Imaginary)
13 Пустое тело функции.
```

<a id="sym-1403796"></a>

## Chaos::FComplex::Conjugated

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 14 · function

```
FComplex Chaos::FComplex::Conjugated()
```

Возвращает результат FComplex с аргументами MReal, -MImaginary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает FComplex(MReal, -MImaginary)
```

<a id="sym-1403797"></a>

## Chaos::FComplex::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 15 · function

```
FComplex Chaos::FComplex::operator *(const FReal Other) const
```

Возвращает результат FComplex с аргументами MReal * Other, MImaginary * Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FComplex(MReal * Other, MImaginary * Other)
```

<a id="sym-1403798"></a>

## Chaos::FComplex::operator +

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 16 · function

```
FComplex Chaos::FComplex::operator +(const FComplex Other) const
```

Возвращает результат FComplex с аргументами MReal + Other.MReal, MImaginary + Other.MImaginary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FComplex(MReal + Other.MReal, MImaginary + Other.MImaginary)
```

<a id="sym-1403799"></a>

## Chaos::FComplex::operator -=

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 17 · function

```
FComplex & Chaos::FComplex::operator -=(const FComplex Other)
```

Границы Ctags · строки 17–22

```
19 Обновляет MReal операцией -= с Other.MReal
20 Обновляет MImaginary операцией -= с Other.MImaginary
21 Возвращает *this
```

<a id="sym-1403800"></a>

## Chaos::FComplex::MakeReal

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 23 · function

```
void Chaos::FComplex::MakeReal()
```

Выполняет присваивание MImaginary из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в MImaginary значение 0
```

<a id="sym-1403801"></a>

## Chaos::FComplex::Real

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 24 · function

```
const FReal Chaos::FComplex::Real() const
```

AST · строки 24–24

```
24 Возвращает MReal
```

<a id="sym-1403802"></a>

## Chaos::FComplex::Imaginary

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 25 · function

```
const FReal Chaos::FComplex::Imaginary() const
```

AST · строки 25–25

```
25 Возвращает MImaginary
```

<a id="sym-1403803"></a>

## Chaos::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/Complex.h, строка 32 · function

```
FComplex Chaos::operator *(const FReal Other,const FComplex Complex)
```

AST · строки 32–35

```
34 Возвращает Complex * Other
```

<a id="sym-1403804"></a>

## Chaos::FConstraintHandleTypeID::FConstraintHandleTypeID

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 51 · function

```
Chaos::FConstraintHandleTypeID::FConstraintHandleTypeID(const FName & InName,const FConstraintHandleTypeID * InBaseType=nullptr)
```

AST · строки 51–55

```
52 Инициализирует — : TypeName(InName) , BaseType(InBaseType)
54 Пустое тело функции.
```

<a id="sym-1403805"></a>

## Chaos::FConstraintHandleTypeID::InvalidTypeID

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 60 · function

```
const FConstraintHandleTypeID Chaos::FConstraintHandleTypeID::InvalidTypeID()
```

Возвращает результат FConstraintHandleTypeID с аргументами NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FConstraintHandleTypeID(NAME_None)
```

<a id="sym-1403806"></a>

## Chaos::FConstraintHandleTypeID::IsA

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 68 · function

```
bool Chaos::FConstraintHandleTypeID::IsA(const FConstraintHandleTypeID & TypeID) const
```

AST · строки 68–79

```
70 Если (TypeID.TypeName == TypeName)
72   Возвращает true
74 Если (BaseType != nullptr)
76   Возвращает BaseType->IsA(TypeID)
78 Возвращает false
```

<a id="sym-1403807"></a>

## Chaos::FConstraintHandleTypeID::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 81 · function

```
FString Chaos::FConstraintHandleTypeID::ToString() const
```

Возвращает результат TypeName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает TypeName.ToString()
```

<a id="sym-1403808"></a>

## Chaos::FConstraintHandle::FConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 106 · function

```
Chaos::FConstraintHandle::FConstraintHandle()
```

AST · строки 106–110

```
107 Инициализирует — : ConstraintContainer(nullptr) , GraphEdge(nullptr)
109 Пустое тело функции.
```

<a id="sym-1403809"></a>

## Chaos::FConstraintHandle::FConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 112 · function

```
Chaos::FConstraintHandle::FConstraintHandle(FPBDConstraintContainer * InContainer)
```

AST · строки 112–116

```
113 Инициализирует — : ConstraintContainer(InContainer) , GraphEdge(nullptr)
115 Пустое тело функции.
```

<a id="sym-1403810"></a>

## Chaos::FConstraintHandle::~FConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 118 · function

```
Chaos::FConstraintHandle::~FConstraintHandle()
```

Передаёт управление check с аргументами GraphEdge == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 118–122

```
121 Вызывает check(GraphEdge == nullptr)
```

<a id="sym-1403811"></a>

## Chaos::FConstraintHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 124 · function

```
bool Chaos::FConstraintHandle::IsValid() const
```

AST · строки 124–127

```
126 Возвращает (ConstraintContainer != nullptr)
```

<a id="sym-1403812"></a>

## Chaos::FConstraintHandle::GetContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 129 · function

```
FPBDConstraintContainer * Chaos::FConstraintHandle::GetContainer()
```

AST · строки 129–132

```
131 Возвращает ConstraintContainer
```

<a id="sym-1403813"></a>

## Chaos::FConstraintHandle::GetContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 134 · function

```
const FPBDConstraintContainer * Chaos::FConstraintHandle::GetContainer() const
```

AST · строки 134–137

```
136 Возвращает ConstraintContainer
```

<a id="sym-1403814"></a>

## Chaos::FConstraintHandle::IsInConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 139 · function

```
bool Chaos::FConstraintHandle::IsInConstraintGraph() const
```

AST · строки 139–142

```
141 Возвращает (GraphEdge != nullptr)
```

<a id="sym-1403815"></a>

## Chaos::FConstraintHandle::GetConstraintGraphEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 144 · function

```
Private::FPBDIslandConstraint * Chaos::FConstraintHandle::GetConstraintGraphEdge() const
```

AST · строки 144–147

```
146 Возвращает GraphEdge
```

<a id="sym-1403816"></a>

## Chaos::FConstraintHandle::SetConstraintGraphEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 150 · function

```
void Chaos::FConstraintHandle::SetConstraintGraphEdge(Private::FPBDIslandConstraint * InEdge)
```

AST · строки 150–156

```
153 Вызывает check((InEdge == nullptr) || (GraphEdge == nullptr))
155 Записывает в GraphEdge значение InEdge
```

<a id="sym-1403817"></a>

## Chaos::FConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 158 · prototype

```
TVec2<FGeometryParticleHandle * > Chaos::FConstraintHandle::GetConstrainedParticles() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403818"></a>

## Chaos::FConstraintHandle::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 160 · prototype

```
void Chaos::FConstraintHandle::SetEnabled(bool InEnabled)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403819"></a>

## Chaos::FConstraintHandle::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 162 · prototype

```
bool Chaos::FConstraintHandle::IsEnabled() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1403820"></a>

## Chaos::FConstraintHandle::IsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 164 · function

```
bool Chaos::FConstraintHandle::IsProbe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–164

```
164 Возвращает false
```

<a id="sym-1403821"></a>

## Chaos::FConstraintHandle::SupportsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 167 · function

```
bool Chaos::FConstraintHandle::SupportsSleeping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-1403822"></a>

## Chaos::FConstraintHandle::SupportsPartialIslandSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 170 · function

```
bool Chaos::FConstraintHandle::SupportsPartialIslandSleeping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–170

```
170 Возвращает false
```

<a id="sym-1403823"></a>

## Chaos::FConstraintHandle::IsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 172 · function

```
bool Chaos::FConstraintHandle::IsSleeping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–172

```
172 Возвращает false
```

<a id="sym-1403824"></a>

## Chaos::FConstraintHandle::SetIsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 173 · function

```
void Chaos::FConstraintHandle::SetIsSleeping(const bool bInIsSleeping)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1403825"></a>

## Chaos::FConstraintHandle::GetNetLinearImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 176 · function

```
FVec3f Chaos::FConstraintHandle::GetNetLinearImpulse() const
```

Возвращает результат FVec3f с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает FVec3f(0)
```

<a id="sym-1403826"></a>

## Chaos::FConstraintHandle::WasAwakened

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 178 · function

```
bool Chaos::FConstraintHandle::WasAwakened() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–178

```
178 Возвращает false
```

<a id="sym-1403827"></a>

## Chaos::FConstraintHandle::SetWasAwakened

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 179 · function

```
void Chaos::FConstraintHandle::SetWasAwakened(const bool bInWasAwakened)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1403828"></a>

## Chaos::FConstraintHandle::GetContainerId

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 182 · prototype

```
int32 Chaos::FConstraintHandle::GetContainerId() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408156)

Комментарий исходника

```
Implemented in ConstraintContainer.h
```

<a id="sym-1403829"></a>

## Chaos::FConstraintHandle::As

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 185 · prototype

```
T * Chaos::FConstraintHandle::As()
```

[Разбор связанной реализации](symbols-1409.md#sym-1408158)

Комментарий исходника

```
Implemented in ConstraintContainer.h
```

<a id="sym-1403830"></a>

## Chaos::FConstraintHandle::As

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 186 · prototype

```
const T * Chaos::FConstraintHandle::As() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408159)

Комментарий исходника

```
Implemented in ConstraintContainer.h
```

<a id="sym-1403831"></a>

## Chaos::FConstraintHandle::AsUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 189 · function

```
T * Chaos::FConstraintHandle::AsUnsafe()
```

AST · строки 189–189

```
189 Вызывает check(As<T>() != nullptr)
189 Возвращает static_cast<T*>(this)
```

<a id="sym-1403832"></a>

## Chaos::FConstraintHandle::AsUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 190 · function

```
const T * Chaos::FConstraintHandle::AsUnsafe() const
```

AST · строки 190–190

```
190 Вызывает check(As<T>() != nullptr)
190 Возвращает static_cast<const T*>(this)
```

<a id="sym-1403833"></a>

## Chaos::FConstraintHandle::GetType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 192 · prototype

```
const FConstraintHandleTypeID & Chaos::FConstraintHandle::GetType() const
```

[Разбор связанной реализации](symbols-1409.md#sym-1408157)

<a id="sym-1403834"></a>

## Chaos::FConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 194 · function

```
const FConstraintHandleTypeID & Chaos::FConstraintHandle::StaticType()
```

Границы Ctags · строки 194–198

```
196 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FConstraintHandle"), nullptr);
197 Возвращает STypeID
```

<a id="sym-1403835"></a>

## Chaos::FConstraintHandle::InvalidType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 200 · function

```
const FConstraintHandleTypeID & Chaos::FConstraintHandle::InvalidType()
```

Границы Ctags · строки 200–204

```
202 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("InvalidConstraintHandle"), nullptr);
203 Возвращает STypeID
```

<a id="sym-1403836"></a>

## Chaos::FConstraintHandle::GetConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 207 · function

```
int32 Chaos::FConstraintHandle::GetConstraintGraphIndex() const
```

AST · строки 207–207

```
207 Возвращает INDEX_NONE
```

<a id="sym-1403837"></a>

## Chaos::FConstraintHandle::SetConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 208 · function

```
void Chaos::FConstraintHandle::SetConstraintGraphIndex(const int32 InIndex) const
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1403838"></a>

## Chaos::FIntrusiveConstraintHandle::FIntrusiveConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 229 · function

```
Chaos::FIntrusiveConstraintHandle::FIntrusiveConstraintHandle()
```

AST · строки 229–232

```
230 Инициализирует — : FConstraintHandle()
231 Пустое тело функции.
```

<a id="sym-1403839"></a>

## Chaos::FIntrusiveConstraintHandle::SetContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 234 · function

```
void Chaos::FIntrusiveConstraintHandle::SetContainer(FPBDConstraintContainer * InContainer)
```

Выполняет присваивание ConstraintContainer из InContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в ConstraintContainer значение InContainer
```

<a id="sym-1403840"></a>

## Chaos::FIntrusiveConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 239 · function

```
const FConstraintHandleTypeID & Chaos::FIntrusiveConstraintHandle::StaticType()
```

Границы Ctags · строки 239–243

```
241 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FIntrusiveConstraintHandle"), &FConstraintHandle::StaticType());
242 Возвращает STypeID
```

<a id="sym-1403841"></a>

## Chaos::TIntrusiveConstraintHandle::TIntrusiveConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 260 · function

```
Chaos::TIntrusiveConstraintHandle::TIntrusiveConstraintHandle()
```

AST · строки 260–263

```
261 Инициализирует — : FIntrusiveConstraintHandle()
262 Пустое тело функции.
```

<a id="sym-1403842"></a>

## Chaos::TIntrusiveConstraintHandle::SetContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 265 · function

```
void Chaos::TIntrusiveConstraintHandle::SetContainer(FPBDConstraintContainer * InContainer)
```

Выполняет присваивание ConstraintContainer из InContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–268

```
267 Записывает в ConstraintContainer значение InContainer
```

<a id="sym-1403843"></a>

## Chaos::TIntrusiveConstraintHandle::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 270 · function

```
FConstraint * Chaos::TIntrusiveConstraintHandle::GetConstraint()
```

AST · строки 270–273

```
272 Возвращает static_cast<FConstraint*>(this)
```

<a id="sym-1403844"></a>

## Chaos::TIntrusiveConstraintHandle::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 275 · function

```
const FConstraint * Chaos::TIntrusiveConstraintHandle::GetConstraint() const
```

AST · строки 275–278

```
277 Возвращает static_cast<const FConstraint*>(this)
```

<a id="sym-1403845"></a>

## Chaos::TConstraintHandleAllocator::AllocHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 295 · function

```
FConstraintContainerHandle * Chaos::TConstraintHandleAllocator::AllocHandle(FConstraintContainer * ConstraintContainer,int32 ConstraintIndex)
```

AST · строки 295–295

```
295 Возвращает new FConstraintContainerHandle(ConstraintContainer, ConstraintIndex)
```

<a id="sym-1403846"></a>

## Chaos::TConstraintHandleAllocator::FreeHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 297 · function

```
void Chaos::TConstraintHandleAllocator::FreeHandle(FConstraintContainerHandle * Handle)
```

AST · строки 297–297

```
297 Операция — delete Handle
```

<a id="sym-1403847"></a>

## Chaos::FConstraintHandleHolder::FConstraintHandleHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 309 · function

```
Chaos::FConstraintHandleHolder::FConstraintHandleHolder()
```

AST · строки 309–315

```
310 Инициализирует — : Handle(nullptr)
312 Ветка препроцессора — #if CHAOS_CONSTRAINTHANDLE_DEBUG_ENABLED
313   Вызывает InitDebugData()
```

<a id="sym-1403848"></a>

## Chaos::FConstraintHandleHolder::FConstraintHandleHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 317 · function

```
Chaos::FConstraintHandleHolder::FConstraintHandleHolder(FConstraintHandle * InHandle)
```

AST · строки 317–323

```
318 Инициализирует — : Handle(InHandle)
320 Ветка препроцессора — #if CHAOS_CONSTRAINTHANDLE_DEBUG_ENABLED
321   Вызывает InitDebugData()
```

<a id="sym-1403849"></a>

## Chaos::FConstraintHandleHolder::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 325 · function

```
FConstraintHandle * Chaos::FConstraintHandleHolder::operator ->() const
```

AST · строки 325–325

```
325 Возвращает Handle
```

<a id="sym-1403850"></a>

## Chaos::FConstraintHandleHolder::operator FConstraintHandle*

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 326 · function

```
Chaos::FConstraintHandleHolder::operator FConstraintHandle*() const
```

Границы Ctags · строки 326–326

```
326 Возвращает Handle
```

<a id="sym-1403851"></a>

## Chaos::FConstraintHandleHolder::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 327 · function

```
FConstraintHandle * Chaos::FConstraintHandleHolder::Get() const
```

AST · строки 327–327

```
327 Возвращает Handle
```

<a id="sym-1403852"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 329 · function

```
uint32 Chaos::GetTypeHash(const FConstraintHandleHolder & V)
```

AST · строки 329–332

```
331 Возвращает ::GetTypeHash(V.Handle)
```

<a id="sym-1403853"></a>

## Chaos::FConstraintHandleHolder::GetParticle0

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 339 · function

```
const FGeometryParticleHandle * Chaos::FConstraintHandleHolder::GetParticle0() const
```

Возвращает результат индексирования Particles значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Particles.

AST · строки 339–339

```
339 Возвращает Particles[0]
```

<a id="sym-1403854"></a>

## Chaos::FConstraintHandleHolder::GetParticle1

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 340 · function

```
const FGeometryParticleHandle * Chaos::FConstraintHandleHolder::GetParticle1() const
```

Возвращает результат индексирования Particles значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Particles.

AST · строки 340–340

```
340 Возвращает Particles[1]
```

<a id="sym-1403855"></a>

## Chaos::FConstraintHandleHolder::InitDebugData

Source/Runtime/Experimental/Chaos/Public/Chaos/ConstraintHandle.h, строка 343 · prototype

```
void Chaos::FConstraintHandleHolder::InitDebugData()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395837)

<a id="sym-1403856"></a>

## Chaos::FContactPairModifier::FContactPairModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 32 · function

```
Chaos::FContactPairModifier::FContactPairModifier()
```

AST · строки 32–35

```
33 Инициализирует — : Constraint(nullptr) , Modifier(nullptr)
35 Пустое тело функции.
```

<a id="sym-1403857"></a>

## Chaos::FContactPairModifier::FContactPairModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 37 · function

```
Chaos::FContactPairModifier::FContactPairModifier(FPBDCollisionConstraint * InConstraint,FCollisionContactModifier & InModifier)
```

AST · строки 37–40

```
38 Инициализирует — : Constraint(InConstraint) , Modifier(&InModifier)
40 Пустое тело функции.
```

<a id="sym-1403858"></a>

## Chaos::FContactPairModifier::Disable

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 45 · prototype

```
void Chaos::FContactPairModifier::Disable()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395838)

Комментарий исходника

```
Disable all contact points for this pair of bodies.
```

<a id="sym-1403859"></a>

## Chaos::FContactPairModifier::Enable

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 50 · prototype

```
void Chaos::FContactPairModifier::Enable()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395839)

Комментарий исходника

```
Enables all contact points for this pair of bodies. This does nothing unless Disable() was previously called.
```

<a id="sym-1403860"></a>

## Chaos::FContactPairModifier::ConvertToProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 57 · prototype

```
void Chaos::FContactPairModifier::ConvertToProbe()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395840)

Комментарий исходника

```
Convert the constraint between this pair of bodies into a probe. Collision callbacks will still occur if the
bodies collide (a contact occurring in contact modification does not mean a contact actually has occurred
yet, but that it may)
```

<a id="sym-1403861"></a>

## Chaos::FContactPairModifier::ConvertToNonProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 62 · prototype

```
void Chaos::FContactPairModifier::ConvertToNonProbe()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395841)

Комментарий исходника

```
Convert the constraint from probe to a regular physical collision
```

<a id="sym-1403862"></a>

## Chaos::FContactPairModifier::GetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 67 · prototype

```
bool Chaos::FContactPairModifier::GetIsProbe() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395842)

Комментарий исходника

```
Return true if this constraint is a probe type
```

<a id="sym-1403863"></a>

## Chaos::FContactPairModifier::GetNumContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 72 · prototype

```
int32 Chaos::FContactPairModifier::GetNumContacts() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395843)

Комментарий исходника

```
@return Number of contact points in constraint pair. ContactPointIdx must be below number of contacts.
```

<a id="sym-1403864"></a>

## Chaos::FContactPairModifier::GetDeepestContactIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 77 · prototype

```
int32 Chaos::FContactPairModifier::GetDeepestContactIndex() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395844)

Комментарий исходника

```
@return Contact point index of point in manifold penetrating the deepest.
```

<a id="sym-1403865"></a>

## Chaos::FContactPairModifier::GetIsInitialContact

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 82 · prototype

```
bool Chaos::FContactPairModifier::GetIsInitialContact() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395845)

Комментарий исходника

```
@return true if this contact is an initial contact, i.e., the pair of shapes in the contact were not touching last frame.
```

<a id="sym-1403866"></a>

## Chaos::FContactPairModifier::SetIsInitialContact

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 88 · prototype

```
void Chaos::FContactPairModifier::SetIsInitialContact(bool bIsInitialContact) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395846)

Комментарий исходника

```
Set whether this contact is considered an initial contact. This controls how the contact behaves with regard to the initial
overlap depenetration system.
```

<a id="sym-1403867"></a>

## Chaos::FContactPairModifier::GetContactGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 93 · prototype

```
const FImplicitObject * Chaos::FContactPairModifier::GetContactGeometry(int32 ParticleIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395847)

Комментарий исходника

```
@return Geometry of specified particle in contact pair.
```

<a id="sym-1403868"></a>

## Chaos::FContactPairModifier::GetShapeToWorld

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 98 · prototype

```
FRigidTransform3 Chaos::FContactPairModifier::GetShapeToWorld(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395848)

Комментарий исходника

```
@return Transformation from geometry to world.
```

<a id="sym-1403869"></a>

## Chaos::FContactPairModifier::GetSeparation

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 103 · prototype

```
FReal Chaos::FContactPairModifier::GetSeparation(int32 ContactPointIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395849)

Комментарий исходника

```
@return separation of contact locations in direction of normal.
```

<a id="sym-1403870"></a>

## Chaos::FContactPairModifier::GetTargetSeparation

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 108 · prototype

```
FReal Chaos::FContactPairModifier::GetTargetSeparation(int32 ContactPointIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395850)

Комментарий исходника

```
@return desired separation of contact locations in direction of normal.
```

<a id="sym-1403871"></a>

## Chaos::FContactPairModifier::ModifyTargetSeparation

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 113 · prototype

```
void Chaos::FContactPairModifier::ModifyTargetSeparation(FReal TargetSeparation,int32 ContactPointIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395851)

Комментарий исходника

```
Set the desired separation at the contact point (negative for penetration).
```

<a id="sym-1403872"></a>

## Chaos::FContactPairModifier::GetWorldNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 122 · prototype

```
FVec3 Chaos::FContactPairModifier::GetWorldNormal(int32 ContactPointIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395852)

Комментарий исходника

```
@brief Get the world-space contact normal.
@note The contact normal always points away from the second body.
E.g., a sphere lying on a flat ground could return a WorldNormal pointing up or down, depending on whether the
sphere is the first or second body in the constraint.
@return Normal of contact in world space.
```

<a id="sym-1403873"></a>

## Chaos::FContactPairModifier::ModifyWorldNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 128 · prototype

```
void Chaos::FContactPairModifier::ModifyWorldNormal(const FVec3 & Normal,int32 ContactPointIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395853)

Комментарий исходника

```
Modify contact normal in world space. If modifying separation and normal, order of operations should be considered.
@note The contact normal should always point away from the second body.
```

<a id="sym-1403874"></a>

## Chaos::FContactPairModifier::GetWorldContactLocations

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 133 · prototype

```
void Chaos::FContactPairModifier::GetWorldContactLocations(int32 ContactPointIdx,FVec3 & OutLocation0,FVec3 & OutLocation1) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395854)

Комментарий исходника

```
Get contact location on each body in world space.
```

<a id="sym-1403875"></a>

## Chaos::FContactPairModifier::GetWorldContactLocation

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 138 · prototype

```
FVec3 Chaos::FContactPairModifier::GetWorldContactLocation(int32 ContactPointIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395855)

Комментарий исходника

```
@return Contact location. This is midpoint of each body's contact location.
```

<a id="sym-1403876"></a>

## Chaos::FContactPairModifier::ModifyWorldContactLocations

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 143 · prototype

```
void Chaos::FContactPairModifier::ModifyWorldContactLocations(const FVec3 & Location0,const FVec3 & Location1,int32 ContactPointIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395856)

Комментарий исходника

```
Modify contact location of each body in world space. If modifying locations and separation, order of operations should be considered.
```

<a id="sym-1403877"></a>

## Chaos::FContactPairModifier::ModifyEnablePositionSolve

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 145 · prototype

```
void Chaos::FContactPairModifier::ModifyEnablePositionSolve(bool bEnable,int32 ContactPointIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395857)

<a id="sym-1403878"></a>

## Chaos::FContactPairModifier::ModifyEnableVelocitySolve

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 146 · prototype

```
void Chaos::FContactPairModifier::ModifyEnableVelocitySolve(bool bEnable,int32 ContactPointIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395858)

<a id="sym-1403879"></a>

## Chaos::FContactPairModifier::ModifyEnableFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 147 · prototype

```
void Chaos::FContactPairModifier::ModifyEnableFriction(bool bEnable,int32 ContactPointIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395859)

<a id="sym-1403880"></a>

## Chaos::FContactPairModifier::GetRestitution

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 152 · prototype

```
FReal Chaos::FContactPairModifier::GetRestitution() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395860)

Комментарий исходника

```
@return Restitution of contact.
```

<a id="sym-1403881"></a>

## Chaos::FContactPairModifier::ModifyRestitution

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 157 · prototype

```
void Chaos::FContactPairModifier::ModifyRestitution(FReal Restitution)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395861)

Комментарий исходника

```
Modify restitution of contact. If object is moving slowly, RestitutionThreshold may need to be lowered if restitution is desired.
```

<a id="sym-1403882"></a>

## Chaos::FContactPairModifier::GetRestitutionThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 162 · prototype

```
FReal Chaos::FContactPairModifier::GetRestitutionThreshold() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395862)

Комментарий исходника

```
@return Restitution threshold of contact. If velocity of object is below this threshold, no restitution is applied.
```

<a id="sym-1403883"></a>

## Chaos::FContactPairModifier::ModifyRestitutionThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 167 · prototype

```
void Chaos::FContactPairModifier::ModifyRestitutionThreshold(FReal Restitution)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395863)

Комментарий исходника

```
Modify restitution threshold of contact. If velocity of object is below this threshold, no restitution is applied.
```

<a id="sym-1403884"></a>

## Chaos::FContactPairModifier::GetDynamicFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 172 · prototype

```
FReal Chaos::FContactPairModifier::GetDynamicFriction() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395864)

Комментарий исходника

```
@return Dynamic friction coefficient of contact.
```

<a id="sym-1403885"></a>

## Chaos::FContactPairModifier::ModifyDynamicFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 177 · prototype

```
void Chaos::FContactPairModifier::ModifyDynamicFriction(FReal DynamicFriction)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395865)

Комментарий исходника

```
Modify dynamic friction coefficient of contact.
```

<a id="sym-1403886"></a>

## Chaos::FContactPairModifier::GetStaticFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 182 · prototype

```
FReal Chaos::FContactPairModifier::GetStaticFriction() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395866)

Комментарий исходника

```
@return Static friction coefficient of contact.
```

<a id="sym-1403887"></a>

## Chaos::FContactPairModifier::ModifyStaticFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 187 · prototype

```
void Chaos::FContactPairModifier::ModifyStaticFriction(FReal StaticFriction)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395867)

Комментарий исходника

```
Modify static friction coefficient of contact.
```

<a id="sym-1403888"></a>

## Chaos::FContactPairModifier::GetParticleVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 192 · prototype

```
FVec3 Chaos::FContactPairModifier::GetParticleVelocity(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395868)

Комментарий исходника

```
@return Linear velocity of particle.
```

<a id="sym-1403889"></a>

## Chaos::FContactPairModifier::ModifyParticleVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 197 · prototype

```
void Chaos::FContactPairModifier::ModifyParticleVelocity(FVec3 Velocity,int32 ParticleIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395869)

Комментарий исходника

```
Modify linear velocity. For simulated objects: Previous frame's position is modified to maintain PBD implicit velocity.
```

<a id="sym-1403890"></a>

## Chaos::FContactPairModifier::GetParticleAngularVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 202 · prototype

```
FVec3 Chaos::FContactPairModifier::GetParticleAngularVelocity(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395870)

Комментарий исходника

```
@return Angular velocity of particle.
```

<a id="sym-1403891"></a>

## Chaos::FContactPairModifier::ModifyParticleAngularVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 207 · prototype

```
void Chaos::FContactPairModifier::ModifyParticleAngularVelocity(FVec3 AngularVelocity,int32 ParticleIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395871)

Комментарий исходника

```
Modify angular velocity. For simulated objects: Previous frame's rotation is modified to maintain PBD implicit velocity.
```

<a id="sym-1403892"></a>

## Chaos::FContactPairModifier::GetParticlePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 212 · prototype

```
FVec3 Chaos::FContactPairModifier::GetParticlePosition(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395872)

Комментарий исходника

```
@return Position of particle. For simulated objects: this is PBD predicted position and not previous position before integrating movement.
```

<a id="sym-1403893"></a>

## Chaos::FContactPairModifier::ModifyParticlePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 218 · prototype

```
void Chaos::FContactPairModifier::ModifyParticlePosition(FVec3 Position,bool bMaintainVelocity,int32 ParticleIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395874)

Комментарий исходника

```
For simulated objects: this sets PBD predicted position and not position before integrating movement.
@param bMaintainVelocity - if true, simulated object will update previous position to maintain implicit velocity. Otherwise changing position will change velocity.
```

<a id="sym-1403894"></a>

## Chaos::FContactPairModifier::GetParticleRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 223 · prototype

```
FRotation3 Chaos::FContactPairModifier::GetParticleRotation(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395875)

Комментарий исходника

```
@return Rotation of particle. For simulated objects: this is PBD predicted rotation and not previous rotation before integrating movement.
```

<a id="sym-1403895"></a>

## Chaos::FContactPairModifier::ModifyParticleRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 229 · prototype

```
void Chaos::FContactPairModifier::ModifyParticleRotation(FRotation3 Rotation,bool bMaintainVelocity,int32 ParticleIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395876)

Комментарий исходника

```
For simulated objects: this sets PBD predicted rotation and not rotation before integrating movement.
@param bMaintainVelocity - if true, simulated object will update previous rotation to maintain implicit velocity. Otherwise changing rotation will change angular velocity.
```

<a id="sym-1403896"></a>

## Chaos::FContactPairModifier::GetInvInertiaScale

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 234 · prototype

```
FReal Chaos::FContactPairModifier::GetInvInertiaScale(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395877)

Комментарий исходника

```
@return InvInertiaScale of particle.
```

<a id="sym-1403897"></a>

## Chaos::FContactPairModifier::ModifyInvInertiaScale

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 239 · prototype

```
void Chaos::FContactPairModifier::ModifyInvInertiaScale(FReal InvInertiaScale,int32 ParticleIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395878)

Комментарий исходника

```
Modify InvInertiaScale of particle. 0 prevents all rotation of particle due to collision, values > 1 decrease rotational inertia.
```

<a id="sym-1403898"></a>

## Chaos::FContactPairModifier::GetInvMassScale

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 244 · prototype

```
FReal Chaos::FContactPairModifier::GetInvMassScale(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395879)

Комментарий исходника

```
@return InvMassScale of particle.
```

<a id="sym-1403899"></a>

## Chaos::FContactPairModifier::ModifyInvMassScale

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 249 · prototype

```
void Chaos::FContactPairModifier::ModifyInvMassScale(FReal InvMassScale,int32 ParticleIdx)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395880)

Комментарий исходника

```
Modify InvMassScale of particle. 0 gives particle infinite mass during collision, values > 1 decrease mass during collision.
```

<a id="sym-1403900"></a>

## Chaos::FContactPairModifier::GetOtherParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 255 · prototype

```
FGeometryParticleHandle * Chaos::FContactPairModifier::GetOtherParticle(FGeometryParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395881)

Комментарий исходника

```
Get the other particle in the constraint - if the input particle isn't in the constraint,
get null
```

<a id="sym-1403901"></a>

## Chaos::FContactPairModifier::GetParticlePair

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 260 · prototype

```
TVec2<FGeometryParticleHandle * > Chaos::FContactPairModifier::GetParticlePair() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395882)

Комментарий исходника

```
Retrieve physics handles for particles in contact pair.
```

<a id="sym-1403902"></a>

## Chaos::FContactPairModifier::GetShapePair

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 265 · prototype

```
TVec2<const FPerShapeData * > Chaos::FContactPairModifier::GetShapePair() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395883)

Комментарий исходника

```
Get shape pair from constraint.
```

<a id="sym-1403903"></a>

## Chaos::FContactPairModifier::GetShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 270 · prototype

```
const FShapeInstance * Chaos::FContactPairModifier::GetShape(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395884)

Комментарий исходника

```
Get one of the particle's shapes.
```

<a id="sym-1403904"></a>

## Chaos::FContactPairModifier::GetImplicit

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 275 · prototype

```
const FConstImplicitObjectRef Chaos::FContactPairModifier::GetImplicit(int32 ParticleIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395885)

Комментарий исходника

```
Get one of the particle's implicit objects.
```

<a id="sym-1403905"></a>

## Chaos::FContactPairModifier::GetIsCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 282 · prototype

```
bool Chaos::FContactPairModifier::GetIsCCD() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395886)

Комментарий исходника

```
Whether this contact was generated from a CCD hit. Even if CCD is enabled for the bodies,
the hit may be a non-CCD contact if they are moving slowly.
NOTE: You can disable CCD in a MidPhase Modifier, but it is too late to do that here.
```

<a id="sym-1403906"></a>

## Chaos::FContactPairModifier::IsEdgeContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 287 · prototype

```
bool Chaos::FContactPairModifier::IsEdgeContactPoint(int32 ContactPointIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395887)

Комментарий исходника

```
Check to see if a contact point index is an edge contact.
```

<a id="sym-1403907"></a>

## Chaos::FContactPairModifier::IsContactPointDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 292 · prototype

```
bool Chaos::FContactPairModifier::IsContactPointDisabled(int32 ContactPointIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395888)

Комментарий исходника

```
Check to see if a contact point index is disabled.
```

<a id="sym-1403908"></a>

## Chaos::FContactPairModifier::SetContactPointDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 297 · prototype

```
void Chaos::FContactPairModifier::SetContactPointDisabled(int32 ContactPointIdx) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395889)

Комментарий исходника

```
Set a contact point disabled.
```

<a id="sym-1403909"></a>

## Chaos::FContactPairModifier::AddContact

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 305 · prototype

```
int32 Chaos::FContactPairModifier::AddContact(const FVec3 & WorldPos0,const FVec3 & WorldPos1,const FVec3 & WorldNormal) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395890)

Комментарий исходника

```
Add a new contact point. WorldPos0 and WorldPos1 are the world-space contact positions on each particle.
WorldNormal is the contact normal. The contact separation is implicitly (WorldPos0 - WorldPos1).WorldNormal.
If WorldPos0 and WorldPos1 are not aligned along WorldNormal, then friction will be applied to attempt to 
correct the tangential separation.
```

<a id="sym-1403910"></a>

## Chaos::FContactPairModifier::GetConstraintContainerCookie

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 312 · prototype

```
const FPBDCollisionConstraintContainerCookie & Chaos::FContactPairModifier::GetConstraintContainerCookie() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395891)

Комментарий исходника

```
Get direct const access to the index of this constraint container cookie
```

<a id="sym-1403911"></a>

## Chaos::FContactPairModifier::UpdateConstraintShapeTransforms

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 317 · prototype

```
void Chaos::FContactPairModifier::UpdateConstraintShapeTransforms()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395873)

Комментарий исходника

```
@brief Update cached shape transforms in the constraint after modifying particle positions
```

<a id="sym-1403912"></a>

## Chaos::FContactPairModifierIterator::FContactPairModifierIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 328 · function

```
Chaos::FContactPairModifierIterator::FContactPairModifierIterator()
```

Передаёт управление SetToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 328–328

```
328 Вызывает SetToEnd()
```

<a id="sym-1403913"></a>

## Chaos::FContactPairModifierIterator::FContactPairModifierIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 330 · function

```
Chaos::FContactPairModifierIterator::FContactPairModifierIterator(FCollisionContactModifier & InModifier)
```

AST · строки 330–337

```
331 Инициализирует — : ConstraintIdx(0) , Modifier(&InModifier) , PairModifier()
336 Вызывает SeekValidContact()
```

<a id="sym-1403914"></a>

## Chaos::FContactPairModifierIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 339 · function

```
FContactPairModifier & Chaos::FContactPairModifierIterator::operator *()
```

Границы Ctags · строки 339–345

```
342 Вызывает EnsureValid()
344 Возвращает PairModifier
```

<a id="sym-1403915"></a>

## Chaos::FContactPairModifierIterator::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 347 · function

```
FContactPairModifier * Chaos::FContactPairModifierIterator::operator ->()
```

AST · строки 347–353

```
350 Вызывает EnsureValid()
352 Возвращает &PairModifier
```

<a id="sym-1403916"></a>

## Chaos::FContactPairModifierIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 355 · function

```
FContactPairModifierIterator & Chaos::FContactPairModifierIterator::operator ++()
```

Границы Ctags · строки 355–360

```
357 Операция — ++ConstraintIdx
358 Вызывает SeekValidContact()
359 Возвращает *this
```

<a id="sym-1403917"></a>

## Chaos::FContactPairModifierIterator::operator bool

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 362 · function

```
Chaos::FContactPairModifierIterator::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 362–365

```
364 Возвращает IsValid()
```

<a id="sym-1403918"></a>

## Chaos::FContactPairModifierIterator::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 367 · function

```
bool Chaos::FContactPairModifierIterator::operator ==(const FContactPairModifierIterator & Value) const
```

Результат определяет оператор == для левого операнда ConstraintIdx и правого операнда Value.ConstraintIdx.

AST · строки 367–371

```
370 Возвращает ConstraintIdx == Value.ConstraintIdx
```

<a id="sym-1403919"></a>

## Chaos::FContactPairModifierIterator::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 373 · function

```
bool Chaos::FContactPairModifierIterator::operator !=(const FContactPairModifierIterator & Value) const
```

AST · строки 373–376

```
375 Возвращает !(*this == Value)
```

<a id="sym-1403920"></a>

## Chaos::FContactPairModifierIterator::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 378 · function

```
bool Chaos::FContactPairModifierIterator::IsValid() const
```

Результат определяет оператор != для левого операнда ConstraintIdx и правого операнда INDEX_NONE.

AST · строки 378–381

```
380 Возвращает ConstraintIdx != INDEX_NONE
```

<a id="sym-1403921"></a>

## Chaos::FContactPairModifierIterator::SetToEnd

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 385 · function

```
void Chaos::FContactPairModifierIterator::SetToEnd()
```

AST · строки 385–389

```
387 Записывает в ConstraintIdx значение INDEX_NONE
388 Записывает в Modifier значение nullptr
```

<a id="sym-1403922"></a>

## Chaos::FContactPairModifierIterator::EnsureValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 391 · function

```
void Chaos::FContactPairModifierIterator::EnsureValid() const
```

AST · строки 391–394

```
393 Вызывает ensure(IsValid())
```

<a id="sym-1403923"></a>

## Chaos::FContactPairModifierIterator::SeekValidContact

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 397 · prototype

```
void Chaos::FContactPairModifierIterator::SeekValidContact()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395892)

Комментарий исходника

```
Moves to constraint at ConstraintIdx, or finds next valid constraint. Moves to end if no remaining valid constraints.
```

<a id="sym-1403924"></a>

## Chaos::FContactPairModifierParticleRangeIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 411 · function

```
FContactPairModifier & Chaos::FContactPairModifierParticleRangeIterator::operator *()
```

Границы Ctags · строки 411–414

```
413 Возвращает PairModifier
```

<a id="sym-1403925"></a>

## Chaos::FContactPairModifierParticleRangeIterator::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 416 · function

```
FContactPairModifier * Chaos::FContactPairModifierParticleRangeIterator::operator ->()
```

Применяет унарный оператор & к PairModifier и возвращает результат.

AST · строки 416–419

```
418 Возвращает &PairModifier
```

<a id="sym-1403926"></a>

## Chaos::FContactPairModifierParticleRangeIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 421 · function

```
FContactPairModifierParticleRangeIterator & Chaos::FContactPairModifierParticleRangeIterator::operator ++()
```

Границы Ctags · строки 421–431

```
423 Операция — ++Index
425 Записывает в PairModifier значение IsValid() ? FContactPairModifier(Constraints[Index], *Modifier) : FContactPairModifier()
430 Возвращает *this
```

<a id="sym-1403927"></a>

## Chaos::FContactPairModifierParticleRangeIterator::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 433 · function

```
bool Chaos::FContactPairModifierParticleRangeIterator::operator ==(const FContactPairModifierParticleRangeIterator & Other)
```

AST · строки 433–438

```
435 Возвращает &Constraints == &Other.Constraints && Index == Other.Index
```

<a id="sym-1403928"></a>

## Chaos::FContactPairModifierParticleRangeIterator::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 440 · function

```
bool Chaos::FContactPairModifierParticleRangeIterator::operator !=(const FContactPairModifierParticleRangeIterator & Other)
```

AST · строки 440–443

```
442 Возвращает !(*this == Other)
```

<a id="sym-1403929"></a>

## Chaos::FContactPairModifierParticleRangeIterator::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 445 · function

```
bool Chaos::FContactPairModifierParticleRangeIterator::IsValid() const
```

AST · строки 445–448

```
447 Возвращает 0 <= Index && Index < Constraints.Num()
```

<a id="sym-1403930"></a>

## Chaos::FContactPairModifierParticleRangeIterator::FContactPairModifierParticleRangeIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 451 · function

```
Chaos::FContactPairModifierParticleRangeIterator::FContactPairModifierParticleRangeIterator(FCollisionContactModifier * InModifier,TArray<FPBDCollisionConstraint *,TInlineAllocator<ParticleContactsStackSize>> & InConstraints,int32 InIndex)
```

AST · строки 451–460

```
452 Инициализирует — : Modifier(InModifier) , Constraints(InConstraints) , Index(InIndex)
456 Записывает в PairModifier значение IsValid() ? FContactPairModifier(Constraints[Index], *Modifier) : FContactPairModifier()
```

<a id="sym-1403931"></a>

## Chaos::FContactPairModifierParticleRange::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 478 · prototype

```
FContactPairModifierParticleRangeIterator Chaos::FContactPairModifierParticleRange::begin()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395893)

<a id="sym-1403932"></a>

## Chaos::FContactPairModifierParticleRange::end

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 479 · prototype

```
FContactPairModifierParticleRangeIterator Chaos::FContactPairModifierParticleRange::end()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395894)

<a id="sym-1403933"></a>

## Chaos::FContactPairModifierParticleRange::FContactPairModifierParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 481 · function

```
Chaos::FContactPairModifierParticleRange::FContactPairModifierParticleRange(FContactPairModifierParticleRange && Other)
```

AST · строки 481–485

```
482 Инициализирует — : Modifier(Other.Modifier) , Particle(Other.Particle) , Constraints(MoveTemp(Other.Constraints))
485 Пустое тело функции.
```

<a id="sym-1403934"></a>

## Chaos::FContactPairModifierParticleRange::FContactPairModifierParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 488 · prototype

```
Chaos::FContactPairModifierParticleRange::FContactPairModifierParticleRange(FCollisionContactModifier * InModifier,FGeometryParticleHandle * InParticle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395895)

<a id="sym-1403935"></a>

## Chaos::FVisitedContactPairsTracker::Visit

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 505 · prototype

```
bool Chaos::FVisitedContactPairsTracker::Visit(const FContactPairModifier & ContactPair)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395897)

Комментарий исходника

```
If a contact pair was not already visited, mark it visited and return true. Otherwise return false.
```

<a id="sym-1403936"></a>

## Chaos::FVisitedContactPairsTracker::FVisitedContactPairsTracker

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 508 · function

```
Chaos::FVisitedContactPairsTracker::FVisitedContactPairsTracker(const TArrayView<FPBDCollisionConstraint * const> & InConstraints)
```

AST · строки 508–511

```
509 Инициализирует — : Constraints(InConstraints) , VisitedContacts(false, Constraints.Num())
511 Пустое тело функции.
```

<a id="sym-1403937"></a>

## Chaos::FCollisionContactModifier::FCollisionContactModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 531 · function

```
Chaos::FCollisionContactModifier::FCollisionContactModifier(const TArrayView<FPBDCollisionConstraint * const> & InConstraints,FReal InDt)
```

AST · строки 531–534

```
532 Инициализирует — : Constraints(InConstraints) , Dt(InDt)
534 Пустое тело функции.
```

<a id="sym-1403938"></a>

## Chaos::FCollisionContactModifier::Begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 536 · function

```
FContactPairModifierIterator Chaos::FCollisionContactModifier::Begin()
```

Возвращает результат FContactPairModifierIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–536

```
536 Возвращает FContactPairModifierIterator(*this)
```

<a id="sym-1403939"></a>

## Chaos::FCollisionContactModifier::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 537 · function

```
FContactPairModifierIterator Chaos::FCollisionContactModifier::begin()
```

Возвращает результат FContactPairModifierIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает FContactPairModifierIterator(*this)
```

<a id="sym-1403940"></a>

## Chaos::FCollisionContactModifier::End

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 539 · function

```
FContactPairModifierIterator Chaos::FCollisionContactModifier::End() const
```

Возвращает результат FContactPairModifierIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–539

```
539 Возвращает FContactPairModifierIterator()
```

<a id="sym-1403941"></a>

## Chaos::FCollisionContactModifier::end

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 540 · function

```
FContactPairModifierIterator Chaos::FCollisionContactModifier::end() const
```

Возвращает результат FContactPairModifierIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–540

```
540 Возвращает FContactPairModifierIterator()
```

<a id="sym-1403942"></a>

## Chaos::FCollisionContactModifier::GetContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 542 · prototype

```
FContactPairModifierParticleRange Chaos::FCollisionContactModifier::GetContacts(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395898)

<a id="sym-1403943"></a>

## Chaos::FCollisionContactModifier::MakeVisitedContactPairsTracker

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 544 · prototype

```
FVisitedContactPairsTracker Chaos::FCollisionContactModifier::MakeVisitedContactPairsTracker() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395899)

<a id="sym-1403944"></a>

## Chaos::FCollisionContactModifier::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 547 · prototype

```
TArrayView<FPBDCollisionConstraint * const> & Chaos::FCollisionContactModifier::GetConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395900)

<a id="sym-1403945"></a>

## Chaos::FCollisionContactModifier::DisableConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 548 · prototype

```
void Chaos::FCollisionContactModifier::DisableConstraint(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395901)

<a id="sym-1403946"></a>

## Chaos::FCollisionContactModifier::EnableConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 549 · prototype

```
void Chaos::FCollisionContactModifier::EnableConstraint(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395902)

<a id="sym-1403947"></a>

## Chaos::FCollisionContactModifier::ConvertToProbeConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 553 · prototype

```
void Chaos::FCollisionContactModifier::ConvertToProbeConstraint(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395903)

Комментарий исходника

```
Turn this constraint into a probe. It will still generate hit events,
but will not produce impulses
```

<a id="sym-1403948"></a>

## Chaos::FCollisionContactModifier::ConvertToNonProbeConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 556 · prototype

```
void Chaos::FCollisionContactModifier::ConvertToNonProbeConstraint(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395904)

Комментарий исходника

```
Turn this constraint from a probe into a regular constraint
```

<a id="sym-1403949"></a>

## Chaos::FCollisionContactModifier::MarkConstraintForManifoldUpdate

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 558 · prototype

```
void Chaos::FCollisionContactModifier::MarkConstraintForManifoldUpdate(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395905)

<a id="sym-1403950"></a>

## Chaos::FCollisionContactModifier::UpdateConstraintManifolds

Source/Runtime/Experimental/Chaos/Public/Chaos/ContactModification.h, строка 561 · prototype

```
void Chaos::FCollisionContactModifier::UpdateConstraintManifolds()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395906)

Комментарий исходника

```
Update manifolds of modified constraints.
```

<a id="sym-1403951"></a>

## Chaos::FConvex::FConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 38 · function

```
Chaos::FConvex::FConvex()
```

AST · строки 38–44

```
39 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Convex) , Volume(0.f) , CenterOfMass(FVec3Type(0.f)) , UnitMassInertiaTensor(1., 1., 1.) , RotationOfMass(FRotation3::Identity)
44 Пустое тело функции.
```

<a id="sym-1403952"></a>

## Chaos::FConvex::FConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 45 · function

```
Chaos::FConvex::FConvex(FConvex && Other)
```

AST · строки 45–55

```
46 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Convex) , Planes(MoveTemp(Other.Planes)) , Vertices(MoveTemp(Other.Vertices)) , LocalBoundingBox(MoveTemp(Other.LocalBoundingBox)) , StructureData(MoveTemp(Other.StructureData)) , Volume(MoveTemp(Other.Volume)) , CenterOfMass(MoveTemp(Other.CenterOfMass)) , UnitMassInertiaTensor(MoveTemp(Other.UnitMassInertiaTensor)) , RotationOfMass(MoveTemp(Other.RotationOfMass))
55 Пустое тело функции.
```

<a id="sym-1403953"></a>

## Chaos::FConvex::FConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 64 · function

```
Chaos::FConvex::FConvex(TArray<FPlaneType> && InPlanes,TArray<FVec3Type> && InVertices)
```

AST · строки 64–79

```
65 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Convex) , Planes(MoveTemp(InPlanes)) , Vertices(MoveTemp(InVertices))
69 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < Vertices.Num(); ++ParticleIndex)
71   Вызывает LocalBoundingBox.GrowToInclude(Vertices[ParticleIndex])
75 Записывает в CenterOfMass значение LocalBoundingBox.GetCenterOfMass()
76 Записывает в Volume значение LocalBoundingBox.GetVolume()
78 Вызывает ComputeUnitMassInertiaTensorAndRotationOfMass(Volume)
```

<a id="sym-1403954"></a>

## Chaos::FConvex::FConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 81 · function

```
Chaos::FConvex::FConvex(TArray<FPlaneType> && InPlanes,TArray<TArray<int32>> && InFaceIndices,TArray<FVec3Type> && InVertices)
```

AST · строки 81–98

```
82 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Convex) , Planes(MoveTemp(InPlanes)) , Vertices(MoveTemp(InVertices))
86 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < Vertices.Num(); ++ParticleIndex)
88   Вызывает LocalBoundingBox.GrowToInclude(Vertices[ParticleIndex])
92 Записывает в CenterOfMass значение LocalBoundingBox.GetCenterOfMass()
93 Записывает в Volume значение LocalBoundingBox.GetVolume()
95 Вызывает CreateStructureData(MoveTemp(InFaceIndices))
97 Вызывает ComputeUnitMassInertiaTensorAndRotationOfMass(Volume)
```

<a id="sym-1403955"></a>

## Chaos::FConvex::FConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 100 · function

```
Chaos::FConvex::FConvex(TArray<FPlaneType> && InPlanes,TArray<TArray<int32>> && InFaceIndices,TArray<FVec3Type> && InVertices,const FVec3Type & InMin,const FVec3Type & InMax,const FRealType InVolume,const FVec3Type InInertiaTensor,const FRotation3 & InRotationMatrix,const bool bRegularDatas)
```

AST · строки 100–114

```
102 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Convex) , Planes(MoveTemp(InPlanes)) , Vertices(MoveTemp(InVertices))
106 Записывает в LocalBoundingBox значение FAABB3Type(InMin, InMax)
107 Записывает в CenterOfMass значение LocalBoundingBox.GetCenterOfMass()
109 Записывает в Volume значение InVolume
110 Записывает в RotationOfMass значение InRotationMatrix
111 Записывает в UnitMassInertiaTensor значение InInertiaTensor
113 Вызывает CreateStructureData(MoveTemp(InFaceIndices), bRegularDatas)
```

<a id="sym-1403956"></a>

## Chaos::FConvex::FConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 116 · function

```
Chaos::FConvex::FConvex(const TArray<FVec3Type> & InVertices,const FReal InMargin,FConvexBuilder::EBuildMethod BuildMethod=FConvexBuilder::EBuildMethod::Default)
```

AST · строки 116–149

```
117 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Convex) , CenterOfMass(FVec3Type(0.f))
120 Объявляет — const int32 NumVertices = InVertices.Num();
121 Если (NumVertices == 0)
123   Завершает вызов без значения
126 Объявляет — TArray<TArray<int32>> FaceIndices;
127 Вызывает FConvexBuilder::Build(InVertices, Planes, FaceIndices, Vertices, LocalBoundingBox, BuildMethod)
128 Вызывает CHAOS_ENSURE(Planes.Num() == FaceIndices.Num())
131 Вызывает CalculateVolumeAndCenterOfMass(Vertices, FaceIndices, Volume, CenterOfMass)
133 Если (BuildMethod != FConvexBuilder::EBuildMethod::ConvexHull3Simplified)
137   Объявляет — const FRealType DistanceTolerance = 1.0f;
138   Объявляет — const FRealType AngleTolerance = 1.e-6f;
139   Вызывает FConvexBuilder::MergeFaces(Planes, FaceIndices, Vertices, DistanceTolerance)
140   Вызывает FConvexBuilder::MergeColinearEdges(Planes, FaceIndices, Vertices, AngleTolerance)
141   Вызывает CHAOS_ENSURE(Planes.Num() == FaceIndices.Num())
144 Вызывает CreateStructureData(MoveTemp(FaceIndices))
146 Вызывает ComputeUnitMassInertiaTensorAndRotationOfMass(Volume)
148 Вызывает SetMargin(InMargin)
```

<a id="sym-1403957"></a>

## Chaos::FConvex::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 151 · prototype

```
FConvex & Chaos::FConvex::operator =(const FConvex & Other)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1403958"></a>

## Chaos::FConvex::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 153 · function

```
FConvex & Chaos::FConvex::operator =(FConvex && Other)
```

Границы Ctags · строки 153–177

```
157 Записывает в Type значение Other.Type
158 Записывает в CollisionType значение Other.CollisionType
159 Записывает в Margin значение Other.Margin
160 Записывает в bIsConvex значение Other.bIsConvex
161 Записывает в bDoCollide значение Other.bDoCollide
162 Записывает в bHasBoundingBox значение Other.bHasBoundingBox
163 Ветка препроцессора — #if TRACK_CHAOS_GEOMETRY
164   Записывает в bIsTracked значение Other.bIsTracked
167 Записывает в Planes значение MoveTemp(Other.Planes)
168 Записывает в Vertices значение MoveTemp(Other.Vertices)
169 Записывает в LocalBoundingBox значение MoveTemp(Other.LocalBoundingBox)
170 Записывает в StructureData значение MoveTemp(Other.StructureData)
171 Записывает в Volume значение MoveTemp(Other.Volume)
172 Записывает в CenterOfMass значение MoveTemp(Other.CenterOfMass)
173 Записывает в UnitMassInertiaTensor значение MoveTemp(Other.UnitMassInertiaTensor)
174 Записывает в RotationOfMass значение MoveTemp(Other.RotationOfMass)
176 Возвращает *this
```

<a id="sym-1403959"></a>

## Chaos::FConvex::RawCopyAsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 179 · function

```
Chaos::FConvex * Chaos::FConvex::RawCopyAsConvex() const
```

AST · строки 179–182

```
181 Возвращает new Chaos::FConvex(*this)
```

<a id="sym-1403960"></a>

## Chaos::FConvex::CopyAsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 185 · function

```
TUniquePtr<FConvex> Chaos::FConvex::CopyAsConvex() const
```

AST · строки 185–189

```
187 Вызывает check(false)
188 Возвращает nullptr
```

<a id="sym-1403961"></a>

## Chaos::FConvex::CopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 191 · prototype

```
Chaos::FImplicitObjectPtr Chaos::FConvex::CopyGeometry() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395907)

<a id="sym-1403962"></a>

## Chaos::FConvex::CopyGeometryWithScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 192 · prototype

```
Chaos::FImplicitObjectPtr Chaos::FConvex::CopyGeometryWithScale(const FVec3 & Scale) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395908)

<a id="sym-1403963"></a>

## Chaos::FConvex::DeepCopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 193 · prototype

```
Chaos::FImplicitObjectPtr Chaos::FConvex::DeepCopyGeometry() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395909)

<a id="sym-1403964"></a>

## Chaos::FConvex::DeepCopyGeometryWithScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 194 · prototype

```
Chaos::FImplicitObjectPtr Chaos::FConvex::DeepCopyGeometryWithScale(const FVec3 & Scale) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395910)

<a id="sym-1403965"></a>

## Chaos::FConvex::MovePlanesAndRebuild

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 196 · prototype

```
void Chaos::FConvex::MovePlanesAndRebuild(FRealType InDelta)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395923)

<a id="sym-1403966"></a>

## Chaos::FConvex::CreateStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 199 · prototype

```
void Chaos::FConvex::CreateStructureData(TArray<TArray<int32>> && FaceIndices,const bool bRegularDatas=false)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395922)

<a id="sym-1403967"></a>

## Chaos::FConvex::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 202 · function

```
EImplicitObjectType Chaos::FConvex::StaticType()
```

AST · строки 202–205

```
204 Возвращает ImplicitObjectType::Convex
```

<a id="sym-1403968"></a>

## Chaos::FConvex::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 207 · function

```
FReal Chaos::FConvex::GetMargin() const
```

AST · строки 207–210

```
209 Возвращает Margin
```

<a id="sym-1403969"></a>

## Chaos::FConvex::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 212 · function

```
FReal Chaos::FConvex::GetRadius() const
```

AST · строки 212–215

```
214 Возвращает 0.0f
```

<a id="sym-1403970"></a>

## Chaos::FConvex::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 217 · function

```
const FAABB3 Chaos::FConvex::BoundingBox() const
```

AST · строки 217–221

```
220 Возвращает FAABB3(LocalBoundingBox.Min(), LocalBoundingBox.Max())
```

<a id="sym-1403971"></a>

## Chaos::FConvex::GetLocalBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 223 · function

```
FConvex::FAABB3Type Chaos::FConvex::GetLocalBoundingBox() const
```

AST · строки 223–226

```
225 Возвращает LocalBoundingBox
```

<a id="sym-1403972"></a>

## Chaos::FConvex::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 229 · function

```
FReal Chaos::FConvex::PhiWithNormal(const FVec3 & X,FVec3 & Normal) const
```

Возвращает результат PhiWithNormalInternal с аргументами X, Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает PhiWithNormalInternal(X, Normal)
```

<a id="sym-1403973"></a>

## Chaos::FConvex::PhiWithNormalScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 234 · function

```
FReal Chaos::FConvex::PhiWithNormalScaled(const FVec3 & X,const FVec3 & Scale,FVec3 & Normal) const
```

Возвращает результат PhiWithNormalScaledInternal с аргументами X, Scale, Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает PhiWithNormalScaledInternal(X, Scale, Normal)
```

<a id="sym-1403974"></a>

## Chaos::FConvex::PhiWithNormalInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 241 · function

```
FReal Chaos::FConvex::PhiWithNormalInternal(const FVec3 & X,FVec3 & Normal) const
```

AST · строки 241–301

```
243 Объявляет — const int32 NumPlanes = Planes.Num();
244 Если (NumPlanes == 0)
246   Возвращает FLT_MAX
248 Вызывает check(NumPlanes > 0)
250 Объявляет — FReal MaxPhi = TNumericLimits<FReal>::Lowest();
251 Объявляет — int32 MaxPlane = 0;
253 Цикл — for (int32 Idx = 0; Idx < NumPlanes; ++Idx)
255   Объявляет — const FReal Phi = Planes[Idx].SignedDistance(X);
256   Если (Phi > MaxPhi)
258     Записывает в MaxPhi значение Phi
259     Записывает в MaxPlane значение Idx
263 Объявляет — FReal Phi = Planes[MaxPlane].PhiWithNormal(X, Normal);
264 Если (Phi <= 0)
266   Возвращает Phi
270 Объявляет — const int32 PlaneVerticesNum = NumPlaneVertices(MaxPlane);
271 Объявляет — const FVec3 XOnPlane = X - Phi * Normal;
272 Объявляет — FReal ClosestDistance = TNumericLimits<FReal>::Max();
273 Объявляет — FVec3 ClosestPoint;
274 Цикл — for (int32 Index = 0; Index < PlaneVerticesNum - 2; Index++)
276   Объявляет — const FVec3 A(GetVertex(GetPlaneVertex(MaxPlane, 0)));
277   Объявляет — const FVec3 B(GetVertex(GetPlaneVertex(MaxPlane, Index + 1)));
278   Объявляет — const FVec3 C(GetVertex(GetPlaneVertex(MaxPlane, Index + 2)));
280   Объявляет — const FVec3 Point = FindClosestPointOnTriangle(XOnPlane, A, B, C, X);
281   Если (XOnPlane == X)
283     Возвращает Phi
286   Объявляет — const FReal Distance = (Point - XOnPlane).Size();
287   Если (Distance < ClosestDistance)
289     Записывает в ClosestDistance значение Distance
290     Записывает в ClosestPoint значение Point
294 Объявляет — const TVector<FReal, 3> Difference = X - ClosestPoint;
295 Записывает в Phi значение Difference.Size()
296 Если (Phi > UE_SMALL_NUMBER)
298   Записывает в Normal значение (Difference) / Phi
300 Возвращает Phi
```

<a id="sym-1403975"></a>

## Chaos::FConvex::PhiWithNormalScaledInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 305 · function

```
FReal Chaos::FConvex::PhiWithNormalScaledInternal(const FVec3 & X,const FVec3 & Scale,FVec3 & Normal) const
```

AST · строки 305–370

```
307 Объявляет — const int32 NumPlanes = Planes.Num();
308 Если (NumPlanes == 0)
310   Возвращает FLT_MAX
312 Вызывает check(NumPlanes > 0)
314 Объявляет — FReal MaxPhi = TNumericLimits<FReal>::Lowest();
315 Объявляет — FVec3 MaxNormal = FVec3(0,0,1);
316 Объявляет — int32 MaxPlane = 0;
317 Цикл — for (int32 Idx = 0; Idx < NumPlanes; ++Idx)
319   Объявляет — FVec3 PlaneNormal = (Planes[Idx].Normal() / Scale).GetUnsafeNormal();
320   Объявляет — FVec3 PlanePos = Planes[Idx].X() * Scale;
321   Объявляет — FReal PlaneDistance = FVec3::DotProduct(X - PlanePos, PlaneNormal);
322   Если (PlaneDistance > MaxPhi)
324     Записывает в MaxPhi значение PlaneDistance
325     Записывает в MaxNormal значение PlaneNormal
326     Записывает в MaxPlane значение Idx
330 Записывает в Normal значение MaxNormal
332 Если (MaxPhi < 0)
334   Возвращает MaxPhi
338 Объявляет — const int32 PlaneVerticesNum = NumPlaneVertices(MaxPlane);
339 Объявляет — const FVec3 XOnPlane = X - MaxPhi * Normal;
340 Объявляет — FReal ClosestDistance = TNumericLimits<FReal>::Max();
341 Объявляет — FVec3 ClosestPoint;
342 Цикл — for (int32 Index = 0; Index < PlaneVerticesNum - 2; Index++)
344   Объявляет — const FVec3 A(Scale * GetVertex(GetPlaneVertex(MaxPlane, 0)));
345   Объявляет — const FVec3 B(Scale * GetVertex(GetPlaneVertex(MaxPlane, Index + 1)));
346   Объявляет — const FVec3 C(Scale * GetVertex(GetPlaneVertex(MaxPlane, Index + 2)));
348   Объявляет — const FVec3 Point = FindClosestPointOnTriangle(XOnPlane, A, B, C, X);
349   Если (XOnPlane == X)
351     Возвращает MaxPhi
354   Объявляет — const FReal Distance = (Point - XOnPlane).Size();
355   Если (Distance < ClosestDistance)
357     Записывает в ClosestDistance значение Distance
358     Записывает в ClosestPoint значение Point
362 Объявляет — const FVec3 Difference = X - ClosestPoint;
363 Объявляет — const FReal DifferenceLen = Difference.Size();
364 Если (DifferenceLen > UE_SMALL_NUMBER)
366   Записывает в Normal значение Difference / DifferenceLen
367   Записывает в MaxPhi значение DifferenceLen
369 Возвращает MaxPhi
```

<a id="sym-1403976"></a>

## Chaos::FConvex::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 379 · prototype

```
bool Chaos::FConvex::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395911)

Комментарий исходника

```
Calls \c GJKRaycast(), which may return \c true but 0 for \c OutTime, 
which means the bodies are touching, but not by enough to determine \c OutPosition 
and \c OutNormal should be.  The burden for detecting this case is deferred to the
caller.
```

<a id="sym-1403977"></a>

## Chaos::FConvex::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 380 · prototype

```
bool Chaos::FConvex::RaycastFast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395912)

<a id="sym-1403978"></a>

## Chaos::FConvex::FindClosestIntersectionImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 382 · function

```
Pair<FVec3,bool> Chaos::FConvex::FindClosestIntersectionImp(const FVec3 & StartPoint,const FVec3 & EndPoint,const FReal Thickness) const
```

AST · строки 382–407

```
384 Объявляет — const int32 NumPlanes = Planes.Num();
385 Объявляет — TArray<Pair<FReal, FVec3>> Intersections;
386 Вызывает Intersections.Reserve(FMath::Min(static_cast<int32>(NumPlanes*.1), 16))
387 Цикл — for (int32 Idx = 0; Idx < NumPlanes; ++Idx)
390   Объявляет — const Pair<FVec3, bool> PlaneIntersection = Thickness > 0 ? FPlaneType(Planes[Idx].X() + Thickness * Planes[Idx].Normal(), Planes[Idx].Normal()).FindClosestIntersection(StartPoint, EndPoint, 0) : Planes[Idx].FindClosestIntersection(StartPoint, EndPoint, 0);
393   Если (PlaneIntersection.Second)
395     Вызывает Intersections.Add(MakePair((FReal)(PlaneIntersection.First - StartPoint).SizeSquared(), PlaneIntersection.First))
398 Вызывает Intersections.Sort([](const Pair<FReal, FVec3>& Elem1, const Pair<FReal, FVec3>& Elem2) { return Elem1.First < Elem2.First; })
399 Перебор — for (const Pair<FReal, FVec3>& Elem : Intersections)
401   Если (this->SignedDistance(Elem.Second) < (Thickness + 1e-4))
403     Возвращает MakePair(Elem.Second, true)
406 Возвращает MakePair(FVec3(0), false)
```

<a id="sym-1403979"></a>

## Chaos::FConvex::FindClosestIntersectionImp::__anon84a3c0a60102

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 398 · function

```
Chaos::FConvex::FindClosestIntersectionImp::__anon84a3c0a60102(const Pair<FReal, FVec3>& Elem1, const Pair<FReal, FVec3>& Elem2)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Возвращает Elem1.First < Elem2.First
```

<a id="sym-1403980"></a>

## Chaos::FConvex::HasStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 410 · function

```
bool Chaos::FConvex::HasStructureData() const
```

Возвращает результат StructureData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает StructureData.IsValid()
```

<a id="sym-1403981"></a>

## Chaos::FConvex::GetStructureData

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 413 · function

```
const FConvexStructureData & Chaos::FConvex::GetStructureData() const
```

Границы Ctags · строки 413–413

```
413 Возвращает StructureData
```

<a id="sym-1403982"></a>

## Chaos::FConvex::GetMostOpposingPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 416 · prototype

```
int32 Chaos::FConvex::GetMostOpposingPlane(const FVec3 & Normal) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395916)

Комментарий исходника

```
Get the index of the plane that most opposes the normal
```

<a id="sym-1403983"></a>

## Chaos::FConvex::GetMostOpposingPlaneScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 419 · prototype

```
int32 Chaos::FConvex::GetMostOpposingPlaneScaled(const FVec3 & Normal,const FVec3 & Scale) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395917)

Комментарий исходника

```
Get the index of the plane that most opposes the normal
```

<a id="sym-1403984"></a>

## Chaos::FConvex::GetClosestEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 423 · prototype

```
FVec3 Chaos::FConvex::GetClosestEdge(int32 PlaneIndexHint,const FVec3 & Position,FVec3 & OutEdgePos0,FVec3 & OutEdgePos1) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395918)

Комментарий исходника

```
Get the nearest point on an edge and the edge vertices
Used for manifold generation
```

<a id="sym-1403985"></a>

## Chaos::FConvex::GetClosestEdgePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 426 · function

```
FVec3 Chaos::FConvex::GetClosestEdgePosition(int32 PlaneIndex,const FVec3 & Position) const
```

AST · строки 426–430

```
428 Объявляет — FVec3 Unused0, Unused1;
429 Возвращает GetClosestEdge(PlaneIndex, Position, Unused0, Unused1)
```

<a id="sym-1403986"></a>

## Chaos::FConvex::GetClosestEdgeVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 432 · prototype

```
bool Chaos::FConvex::GetClosestEdgeVertices(int32 PlaneIndex,const FVec3 & Position,int32 & OutVertexIndex0,int32 & OutVertexIndex1) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395919)

<a id="sym-1403987"></a>

## Chaos::FConvex::FindVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 436 · prototype

```
int32 Chaos::FConvex::FindVertexPlanes(int32 VertexIndex,int32 * OutVertexPlanes,int32 MaxVertexPlanes) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395920)

Комментарий исходника

```
Get an array of all the plane indices that belong to a vertex (up to MaxVertexPlanes).
Returns the number of planes found.
```

<a id="sym-1403988"></a>

## Chaos::FConvex::GetVertexPlanes3

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 438 · prototype

```
int32 Chaos::FConvex::GetVertexPlanes3(int32 VertexIndex,int32 & PlaneIndex0,int32 & PlaneIndex1,int32 & PlaneIndex2) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395921)

<a id="sym-1403989"></a>

## Chaos::FConvex::NumPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 441 · function

```
int32 Chaos::FConvex::NumPlaneVertices(int32 PlaneIndex) const
```

AST · строки 441–448

```
443 Если (StructureData.IsValid())
445   Возвращает StructureData.NumPlaneVertices(PlaneIndex)
447 Возвращает 0
```

<a id="sym-1403990"></a>

## Chaos::FConvex::GetPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 451 · function

```
int32 Chaos::FConvex::GetPlaneVertex(int32 PlaneIndex,int32 PlaneVertexIndex) const
```

AST · строки 451–458

```
453 Если (StructureData.IsValid())
455   Возвращает StructureData.GetPlaneVertex(PlaneIndex, PlaneVertexIndex)
457 Возвращает INDEX_NONE
```

<a id="sym-1403991"></a>

## Chaos::FConvex::GetEdgeVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 461 · function

```
int32 Chaos::FConvex::GetEdgeVertex(int32 EdgeIndex,int32 EdgeVertexIndex) const
```

AST · строки 461–468

```
463 Если (StructureData.IsValid())
465   Возвращает StructureData.GetEdgeVertex(EdgeIndex, EdgeVertexIndex)
467 Возвращает INDEX_NONE
```

<a id="sym-1403992"></a>

## Chaos::FConvex::GetEdgePlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 471 · function

```
int32 Chaos::FConvex::GetEdgePlane(int32 EdgeIndex,int32 EdgePlaneIndex) const
```

AST · строки 471–478

```
473 Если (StructureData.IsValid())
475   Возвращает StructureData.GetEdgePlane(EdgeIndex, EdgePlaneIndex)
477 Возвращает INDEX_NONE
```

<a id="sym-1403993"></a>

## Chaos::FConvex::GetPlaneHalfEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 481 · function

```
int32 Chaos::FConvex::GetPlaneHalfEdge(int32 PlaneIndex,int32 PlaneEdgeIndex) const
```

AST · строки 481–488

```
483 Если (StructureData.IsValid())
485   Возвращает StructureData.GetPlaneHalfEdge(PlaneIndex, PlaneEdgeIndex)
487 Возвращает INDEX_NONE
```

<a id="sym-1403994"></a>

## Chaos::FConvex::GetHalfEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 491 · function

```
void Chaos::FConvex::GetHalfEdges(int32 EdgeIndex,int32 & OutHalfEdge0,int32 & OutHalfEdge1) const
```

AST · строки 491–502

```
493 Если (StructureData.IsValid())
495   Вызывает StructureData.GetHalfEdges(EdgeIndex, OutHalfEdge0, OutHalfEdge1)
496   Завершает вызов без значения
499 Записывает в OutHalfEdge0 значение INDEX_NONE
500 Записывает в OutHalfEdge1 значение INDEX_NONE
501 Завершает вызов без значения
```

<a id="sym-1403995"></a>

## Chaos::FConvex::NumPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 504 · function

```
int32 Chaos::FConvex::NumPlanes() const
```

Возвращает результат Planes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает Planes.Num()
```

<a id="sym-1403996"></a>

## Chaos::FConvex::NumEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 509 · function

```
int32 Chaos::FConvex::NumEdges() const
```

AST · строки 509–516

```
511 Если (StructureData.IsValid())
513   Возвращает StructureData.NumEdges()
515 Возвращает 0
```

<a id="sym-1403997"></a>

## Chaos::FConvex::NumVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 518 · function

```
int32 Chaos::FConvex::NumVertices() const
```

AST · строки 518–521

```
520 Возвращает (int32)Vertices.Num()
```

<a id="sym-1403998"></a>

## Chaos::FConvex::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 524 · function

```
const TPlaneConcrete<FReal,3> Chaos::FConvex::GetPlane(int32 FaceIndex) const
```

AST · строки 524–528

```
527 Возвращает TPlaneConcrete<FReal, 3>::MakeFrom(Planes[FaceIndex])
```

<a id="sym-1403999"></a>

## Chaos::FConvex::GetPlaneNX

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 530 · function

```
void Chaos::FConvex::GetPlaneNX(const int32 FaceIndex,FVec3 & OutN,FVec3 & OutX) const
```

AST · строки 530–534

```
532 Записывает в OutN значение FVec3(Planes[FaceIndex].Normal())
533 Записывает в OutX значение FVec3(Planes[FaceIndex].X())
```

<a id="sym-1404000"></a>

## Chaos::FConvex::GetPlaneRaw

Source/Runtime/Experimental/Chaos/Public/Chaos/Convex.h, строка 536 · function

```
const FPlaneType & Chaos::FConvex::GetPlaneRaw(int32 FaceIndex) const
```

Возвращает результат индексирования Planes значением FaceIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Planes.

Границы Ctags · строки 536–539

```
538 Возвращает Planes[FaceIndex]
```

