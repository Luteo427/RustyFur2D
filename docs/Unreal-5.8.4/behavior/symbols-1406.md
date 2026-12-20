# Записи 1405001–1406000

[По модулям](README.md) · [Предыдущий том](symbols-1405.md) · [Следующий том](symbols-1407.md)

<a id="sym-1405001"></a>

## Chaos::FSolverBody::CorrectedActorQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 325 · function

```
FRotation3 Chaos::FSolverBody::CorrectedActorQ() const
```

AST · строки 325–325

```
325 Возвращает CorrectedQ() * RoM().Inverse()
```

<a id="sym-1405002"></a>

## Chaos::FSolverBody::Level

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 330 · function

```
int32 Chaos::FSolverBody::Level() const
```

AST · строки 330–330

```
330 Возвращает State.Level
```

<a id="sym-1405003"></a>

## Chaos::FSolverBody::SetLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 331 · function

```
void Chaos::FSolverBody::SetLevel(int32 InLevel)
```

Выполняет присваивание State.Level из InLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–331

```
331 Записывает в State.Level значение InLevel
```

<a id="sym-1405004"></a>

## Chaos::FSolverBody::IsDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 337 · function

```
bool Chaos::FSolverBody::IsDynamic() const
```

AST · строки 337–337

```
337 Возвращает (State.InvM > FSolverBody::ZeroMassThreshold())
```

<a id="sym-1405005"></a>

## Chaos::FSolverBody::ApplyTransformDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 342 · function

```
void Chaos::FSolverBody::ApplyTransformDelta(const FSolverVec3 & DP,const FSolverVec3 & DR)
```

AST · строки 342–346

```
344 Вызывает ApplyPositionDelta(DP)
345 Вызывает ApplyRotationDelta(DR)
```

<a id="sym-1405006"></a>

## Chaos::FSolverBody::ApplyPositionDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 351 · function

```
void Chaos::FSolverBody::ApplyPositionDelta(const FSolverVec3 & DP)
```

AST · строки 351–355

```
353 Вызывает ChaosSolverCheckNaN(DP)
354 Обновляет State.DP операцией += с DP
```

<a id="sym-1405007"></a>

## Chaos::FSolverBody::ApplyRotationDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 360 · function

```
void Chaos::FSolverBody::ApplyRotationDelta(const FSolverVec3 & DR)
```

AST · строки 360–364

```
362 Вызывает ChaosSolverCheckNaN(DR)
363 Обновляет State.DQ операцией += с DR
```

<a id="sym-1405008"></a>

## Chaos::FSolverBody::ApplyPositionCorrectionDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 370 · function

```
void Chaos::FSolverBody::ApplyPositionCorrectionDelta(const FSolverVec3 & CP)
```

AST · строки 370–375

```
372 Вызывает ChaosSolverCheckNaN(CP)
373 Обновляет State.CP операцией += с CP
374 Обновляет State.DP операцией += с CP
```

<a id="sym-1405009"></a>

## Chaos::FSolverBody::ApplyRotationCorrectionDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 381 · function

```
void Chaos::FSolverBody::ApplyRotationCorrectionDelta(const FSolverVec3 & CR)
```

AST · строки 381–386

```
383 Вызывает ChaosSolverCheckNaN(CR)
384 Обновляет State.CQ операцией += с CR
385 Обновляет State.DQ операцией += с CR
```

<a id="sym-1405010"></a>

## Chaos::FSolverBody::ApplyVelocityDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 391 · function

```
void Chaos::FSolverBody::ApplyVelocityDelta(const FSolverVec3 & DV,const FSolverVec3 & DW)
```

AST · строки 391–395

```
393 Вызывает ApplyLinearVelocityDelta(DV)
394 Вызывает ApplyAngularVelocityDelta(DW)
```

<a id="sym-1405011"></a>

## Chaos::FSolverBody::ApplyLinearVelocityDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 400 · function

```
void Chaos::FSolverBody::ApplyLinearVelocityDelta(const FSolverVec3 & DV)
```

AST · строки 400–404

```
402 Вызывает ChaosSolverCheckNaN(DV)
403 Обновляет State.V операцией += с DV
```

<a id="sym-1405012"></a>

## Chaos::FSolverBody::ApplyAngularVelocityDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 409 · function

```
void Chaos::FSolverBody::ApplyAngularVelocityDelta(const FSolverVec3 & DW)
```

AST · строки 409–413

```
411 Вызывает ChaosSolverCheckNaN(DW)
412 Вызывает SetW(State.W + DW)
```

<a id="sym-1405013"></a>

## Chaos::FSolverBody::EnforceShortestRotationTo

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 419 · function

```
void Chaos::FSolverBody::EnforceShortestRotationTo(const FRotation3 & InQ)
```

Передаёт управление State.Q.EnforceShortestArcWith с аргументами InQ. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает State.Q.EnforceShortestArcWith(InQ)
```

<a id="sym-1405014"></a>

## Chaos::FSolverBody::UpdateRotationDependentState

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 427 · prototype

```
void Chaos::FSolverBody::UpdateRotationDependentState()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396373)

Комментарий исходника

```
@brief Update cached state that depends on rotation (i.e., world space inertia)
```

<a id="sym-1405015"></a>

## Chaos::FSolverBody::PrefetchPositionSolverData

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 431 · function

```
void Chaos::FSolverBody::PrefetchPositionSolverData() const
```

AST · строки 431–435

```
434 Вызывает FPlatformMisc::PrefetchBlock(&State.DP, 8 * sizeof(float))
```

<a id="sym-1405016"></a>

## Chaos::FSolverBody::PrefetchVelocitySolverData

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 437 · function

```
void Chaos::FSolverBody::PrefetchVelocitySolverData() const
```

AST · строки 437–441

```
440 Вызывает FPlatformMisc::PrefetchBlock(&State.V, 8 * sizeof(float))
```

<a id="sym-1405017"></a>

## Chaos::FSolverBody::FState::FState

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 449 · function

```
Chaos::FSolverBody::FState::FState()
```

AST · строки 449–450

```
450 Пустое тело функции.
```

<a id="sym-1405018"></a>

## Chaos::FSolverBody::FState::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 452 · function

```
void Chaos::FSolverBody::FState::Init()
```

AST · строки 452–470

```
454 Записывает в DP значение FSolverVec3(0)
455 Записывает в DQ значение FSolverVec3(0)
456 Записывает в V значение FSolverVec3(0)
457 Записывает в W значение FSolverVec3(0)
458 Записывает в InvI значение FSolverMatrix33(0)
459 Записывает в RoM значение FRotation3::FromIdentity()
460 Записывает в R значение FRotation3::FromIdentity()
461 Записывает в Q значение FRotation3::FromIdentity()
462 Записывает в CoM значение FVec3(0)
463 Записывает в X значение FVec3(0)
464 Записывает в P значение FVec3(0)
465 Записывает в InvILocal значение FSolverVec3(0)
466 Записывает в InvM значение 0
467 Записывает в CP значение FSolverVec3(0)
468 Записывает в CQ значение FSolverVec3(0)
469 Записывает в Level значение 0
```

<a id="sym-1405019"></a>

## Chaos::FConstraintSolverBody::FConstraintSolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 545 · function

```
Chaos::FConstraintSolverBody::FConstraintSolverBody()
```

AST · строки 545–548

```
546 Инициализирует — : Body(nullptr)
547 Пустое тело функции.
```

<a id="sym-1405020"></a>

## Chaos::FConstraintSolverBody::FConstraintSolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 550 · function

```
Chaos::FConstraintSolverBody::FConstraintSolverBody(FSolverBody & InBody)
```

AST · строки 550–553

```
551 Инициализирует — : Body(&InBody)
552 Пустое тело функции.
```

<a id="sym-1405021"></a>

## Chaos::FConstraintSolverBody::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 558 · function

```
bool Chaos::FConstraintSolverBody::IsValid() const
```

Результат определяет оператор != для левого операнда Body и правого операнда nullptr.

AST · строки 558–558

```
558 Возвращает Body != nullptr
```

<a id="sym-1405022"></a>

## Chaos::FConstraintSolverBody::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 563 · function

```
void Chaos::FConstraintSolverBody::Reset()
```

Выполняет присваивание Body из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 563–563

```
563 Записывает в Body значение nullptr
```

<a id="sym-1405023"></a>

## Chaos::FConstraintSolverBody::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 568 · function

```
void Chaos::FConstraintSolverBody::Init()
```

Передаёт управление State.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 568–568

```
568 Вызывает State.Init()
```

<a id="sym-1405024"></a>

## Chaos::FConstraintSolverBody::SetSolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 574 · function

```
void Chaos::FConstraintSolverBody::SetSolverBody(FSolverBody & InSolverBody)
```

AST · строки 574–577

```
576 Записывает в Body значение &InSolverBody
```

<a id="sym-1405025"></a>

## Chaos::FConstraintSolverBody::SolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 582 · function

```
FSolverBody & Chaos::FConstraintSolverBody::SolverBody()
```

Границы Ctags · строки 582–582

```
582 Вызывает check(IsValid())
582 Возвращает *Body
```

<a id="sym-1405026"></a>

## Chaos::FConstraintSolverBody::SolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 583 · function

```
const FSolverBody & Chaos::FConstraintSolverBody::SolverBody() const
```

Границы Ctags · строки 583–583

```
583 Вызывает check(IsValid())
583 Возвращает *Body
```

<a id="sym-1405027"></a>

## Chaos::FConstraintSolverBody::InvMScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 588 · function

```
FSolverReal Chaos::FConstraintSolverBody::InvMScale() const
```

AST · строки 588–588

```
588 Возвращает State.InvMScale
```

<a id="sym-1405028"></a>

## Chaos::FConstraintSolverBody::SetInvMScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 589 · function

```
void Chaos::FConstraintSolverBody::SetInvMScale(FReal InValue)
```

AST · строки 589–589

```
589 Записывает в State.InvMScale значение FSolverReal(InValue)
```

<a id="sym-1405029"></a>

## Chaos::FConstraintSolverBody::InvIScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 594 · function

```
FSolverReal Chaos::FConstraintSolverBody::InvIScale() const
```

AST · строки 594–594

```
594 Возвращает State.InvIScale
```

<a id="sym-1405030"></a>

## Chaos::FConstraintSolverBody::SetInvIScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 595 · function

```
void Chaos::FConstraintSolverBody::SetInvIScale(FReal InValue)
```

AST · строки 595–595

```
595 Записывает в State.InvIScale значение FSolverReal(InValue)
```

<a id="sym-1405031"></a>

## Chaos::FConstraintSolverBody::ShockPropagationScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 601 · function

```
FSolverReal Chaos::FConstraintSolverBody::ShockPropagationScale() const
```

AST · строки 601–601

```
601 Возвращает State.ShockPropagationScale
```

<a id="sym-1405032"></a>

## Chaos::FConstraintSolverBody::SetShockPropagationScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 602 · function

```
void Chaos::FConstraintSolverBody::SetShockPropagationScale(FReal InValue)
```

AST · строки 602–602

```
602 Записывает в State.ShockPropagationScale значение FSolverReal(InValue)
```

<a id="sym-1405033"></a>

## Chaos::FConstraintSolverBody::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 607 · function

```
FSolverReal Chaos::FConstraintSolverBody::InvM() const
```

AST · строки 607–607

```
607 Возвращает (State.ShockPropagationScale * State.InvMScale) * Body->InvM()
```

<a id="sym-1405034"></a>

## Chaos::FConstraintSolverBody::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 612 · function

```
FSolverMatrix33 Chaos::FConstraintSolverBody::InvI() const
```

AST · строки 612–612

```
612 Возвращает (State.ShockPropagationScale * State.InvIScale) * Body->InvI()
```

<a id="sym-1405035"></a>

## Chaos::FConstraintSolverBody::InvILocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 617 · function

```
FSolverVec3 Chaos::FConstraintSolverBody::InvILocal() const
```

AST · строки 617–617

```
617 Возвращает (State.ShockPropagationScale * State.InvIScale) * Body->InvILocal()
```

<a id="sym-1405036"></a>

## Chaos::FConstraintSolverBody::IsDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 622 · function

```
bool Chaos::FConstraintSolverBody::IsDynamic() const
```

AST · строки 622–622

```
622 Возвращает (InvM() > FSolverBody::ZeroMassThreshold())
```

<a id="sym-1405037"></a>

## Chaos::FConstraintSolverBody::SetImplicitVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 628 · function

```
void Chaos::FConstraintSolverBody::SetImplicitVelocity(FReal Dt)
```

Передаёт управление Body->SetImplicitVelocity с аргументами Dt. Сам вызов записан как отдельная инструкция.

AST · строки 628–628

```
628 Вызывает Body->SetImplicitVelocity(Dt)
```

<a id="sym-1405038"></a>

## Chaos::FConstraintSolverBody::CoMTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 629 · function

```
FRigidTransform3 Chaos::FConstraintSolverBody::CoMTransform() const
```

Возвращает результат Body->CoMTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–629

```
629 Возвращает Body->CoMTransform()
```

<a id="sym-1405039"></a>

## Chaos::FConstraintSolverBody::X

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 630 · function

```
const FVec3 & Chaos::FConstraintSolverBody::X() const
```

Возвращает результат Body->X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 630–630

```
630 Возвращает Body->X()
```

<a id="sym-1405040"></a>

## Chaos::FConstraintSolverBody::R

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 631 · function

```
const FRotation3 & Chaos::FConstraintSolverBody::R() const
```

Возвращает результат Body->R без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 631–631

```
631 Возвращает Body->R()
```

<a id="sym-1405041"></a>

## Chaos::FConstraintSolverBody::P

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 632 · function

```
const FVec3 & Chaos::FConstraintSolverBody::P() const
```

Возвращает результат Body->P без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 632–632

```
632 Возвращает Body->P()
```

<a id="sym-1405042"></a>

## Chaos::FConstraintSolverBody::Q

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 633 · function

```
const FRotation3 & Chaos::FConstraintSolverBody::Q() const
```

Возвращает результат Body->Q без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 633–633

```
633 Возвращает Body->Q()
```

<a id="sym-1405043"></a>

## Chaos::FConstraintSolverBody::ActorP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 634 · function

```
const FVec3 Chaos::FConstraintSolverBody::ActorP() const
```

Возвращает результат Body->ActorP без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–634

```
634 Возвращает Body->ActorP()
```

<a id="sym-1405044"></a>

## Chaos::FConstraintSolverBody::ActorQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 635 · function

```
const FRotation3 Chaos::FConstraintSolverBody::ActorQ() const
```

Возвращает результат Body->ActorQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–635

```
635 Возвращает Body->ActorQ()
```

<a id="sym-1405045"></a>

## Chaos::FConstraintSolverBody::CorrectedActorP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 636 · function

```
const FVec3 Chaos::FConstraintSolverBody::CorrectedActorP() const
```

Возвращает результат Body->CorrectedActorP без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–636

```
636 Возвращает Body->CorrectedActorP()
```

<a id="sym-1405046"></a>

## Chaos::FConstraintSolverBody::CorrectedActorQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 637 · function

```
const FRotation3 Chaos::FConstraintSolverBody::CorrectedActorQ() const
```

Возвращает результат Body->CorrectedActorQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–637

```
637 Возвращает Body->CorrectedActorQ()
```

<a id="sym-1405047"></a>

## Chaos::FConstraintSolverBody::V

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 638 · function

```
const FSolverVec3 & Chaos::FConstraintSolverBody::V() const
```

Возвращает результат Body->V без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 638–638

```
638 Возвращает Body->V()
```

<a id="sym-1405048"></a>

## Chaos::FConstraintSolverBody::W

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 639 · function

```
const FSolverVec3 & Chaos::FConstraintSolverBody::W() const
```

Возвращает результат Body->W без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 639–639

```
639 Возвращает Body->W()
```

<a id="sym-1405049"></a>

## Chaos::FConstraintSolverBody::Level

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 640 · function

```
int32 Chaos::FConstraintSolverBody::Level() const
```

Возвращает результат Body->Level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–640

```
640 Возвращает Body->Level()
```

<a id="sym-1405050"></a>

## Chaos::FConstraintSolverBody::DP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 641 · function

```
const FSolverVec3 & Chaos::FConstraintSolverBody::DP() const
```

Возвращает результат Body->DP без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 641–641

```
641 Возвращает Body->DP()
```

<a id="sym-1405051"></a>

## Chaos::FConstraintSolverBody::DQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 642 · function

```
const FSolverVec3 & Chaos::FConstraintSolverBody::DQ() const
```

Возвращает результат Body->DQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 642–642

```
642 Возвращает Body->DQ()
```

<a id="sym-1405052"></a>

## Chaos::FConstraintSolverBody::CP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 643 · function

```
const FSolverVec3 & Chaos::FConstraintSolverBody::CP() const
```

Возвращает результат Body->CP без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 643–643

```
643 Возвращает Body->CP()
```

<a id="sym-1405053"></a>

## Chaos::FConstraintSolverBody::CQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 644 · function

```
const FSolverVec3 & Chaos::FConstraintSolverBody::CQ() const
```

Возвращает результат Body->CQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 644–644

```
644 Возвращает Body->CQ()
```

<a id="sym-1405054"></a>

## Chaos::FConstraintSolverBody::CorrectedP

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 645 · function

```
FVec3 Chaos::FConstraintSolverBody::CorrectedP() const
```

Возвращает результат Body->CorrectedP без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–645

```
645 Возвращает Body->CorrectedP()
```

<a id="sym-1405055"></a>

## Chaos::FConstraintSolverBody::CorrectedQ

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 646 · function

```
FRotation3 Chaos::FConstraintSolverBody::CorrectedQ() const
```

Возвращает результат Body->CorrectedQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает Body->CorrectedQ()
```

<a id="sym-1405056"></a>

## Chaos::FConstraintSolverBody::ApplyTransformDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 648 · function

```
void Chaos::FConstraintSolverBody::ApplyTransformDelta(const FSolverVec3 & DP,const FSolverVec3 & DR)
```

Передаёт управление Body->ApplyTransformDelta с аргументами DP, DR. Сам вызов записан как отдельная инструкция.

AST · строки 648–648

```
648 Вызывает Body->ApplyTransformDelta(DP, DR)
```

<a id="sym-1405057"></a>

## Chaos::FConstraintSolverBody::ApplyPositionDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 649 · function

```
void Chaos::FConstraintSolverBody::ApplyPositionDelta(const FSolverVec3 & DP)
```

Передаёт управление Body->ApplyPositionDelta с аргументами DP. Сам вызов записан как отдельная инструкция.

AST · строки 649–649

```
649 Вызывает Body->ApplyPositionDelta(DP)
```

<a id="sym-1405058"></a>

## Chaos::FConstraintSolverBody::ApplyRotationDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 650 · function

```
void Chaos::FConstraintSolverBody::ApplyRotationDelta(const FSolverVec3 & DR)
```

Передаёт управление Body->ApplyRotationDelta с аргументами DR. Сам вызов записан как отдельная инструкция.

AST · строки 650–650

```
650 Вызывает Body->ApplyRotationDelta(DR)
```

<a id="sym-1405059"></a>

## Chaos::FConstraintSolverBody::ApplyPositionCorrectionDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 651 · function

```
void Chaos::FConstraintSolverBody::ApplyPositionCorrectionDelta(const FSolverVec3 & DP)
```

Передаёт управление Body->ApplyPositionCorrectionDelta с аргументами DP. Сам вызов записан как отдельная инструкция.

AST · строки 651–651

```
651 Вызывает Body->ApplyPositionCorrectionDelta(DP)
```

<a id="sym-1405060"></a>

## Chaos::FConstraintSolverBody::ApplyRotationCorrectionDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 652 · function

```
void Chaos::FConstraintSolverBody::ApplyRotationCorrectionDelta(const FSolverVec3 & DR)
```

Передаёт управление Body->ApplyRotationCorrectionDelta с аргументами DR. Сам вызов записан как отдельная инструкция.

AST · строки 652–652

```
652 Вызывает Body->ApplyRotationCorrectionDelta(DR)
```

<a id="sym-1405061"></a>

## Chaos::FConstraintSolverBody::ApplyVelocityDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 653 · function

```
void Chaos::FConstraintSolverBody::ApplyVelocityDelta(const FSolverVec3 & DV,const FSolverVec3 & DW)
```

Передаёт управление Body->ApplyVelocityDelta с аргументами DV, DW. Сам вызов записан как отдельная инструкция.

AST · строки 653–653

```
653 Вызывает Body->ApplyVelocityDelta(DV, DW)
```

<a id="sym-1405062"></a>

## Chaos::FConstraintSolverBody::ApplyLinearVelocityDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 654 · function

```
void Chaos::FConstraintSolverBody::ApplyLinearVelocityDelta(const FSolverVec3 & DV)
```

Передаёт управление Body->ApplyLinearVelocityDelta с аргументами DV. Сам вызов записан как отдельная инструкция.

AST · строки 654–654

```
654 Вызывает Body->ApplyLinearVelocityDelta(DV)
```

<a id="sym-1405063"></a>

## Chaos::FConstraintSolverBody::ApplyAngularVelocityDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 655 · function

```
void Chaos::FConstraintSolverBody::ApplyAngularVelocityDelta(const FSolverVec3 & DW)
```

Передаёт управление Body->ApplyAngularVelocityDelta с аргументами DW. Сам вызов записан как отдельная инструкция.

AST · строки 655–655

```
655 Вызывает Body->ApplyAngularVelocityDelta(DW)
```

<a id="sym-1405064"></a>

## Chaos::FConstraintSolverBody::EnforceShortestRotationTo

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 656 · function

```
void Chaos::FConstraintSolverBody::EnforceShortestRotationTo(const FRotation3 & InQ)
```

Передаёт управление Body->EnforceShortestRotationTo с аргументами InQ. Сам вызов записан как отдельная инструкция.

AST · строки 656–656

```
656 Вызывает Body->EnforceShortestRotationTo(InQ)
```

<a id="sym-1405065"></a>

## Chaos::FConstraintSolverBody::UpdateRotationDependentState

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 657 · function

```
void Chaos::FConstraintSolverBody::UpdateRotationDependentState()
```

Передаёт управление Body->UpdateRotationDependentState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–657

```
657 Вызывает Body->UpdateRotationDependentState()
```

<a id="sym-1405066"></a>

## Chaos::FConstraintSolverBody::FState::FState

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 663 · function

```
Chaos::FConstraintSolverBody::FState::FState()
```

AST · строки 663–665

```
664 Пустое тело функции.
```

<a id="sym-1405067"></a>

## Chaos::FConstraintSolverBody::FState::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBody.h, строка 667 · function

```
void Chaos::FConstraintSolverBody::FState::Init()
```

AST · строки 667–672

```
669 Записывает в InvMScale значение FSolverReal(1)
670 Записывает в InvIScale значение FSolverReal(1)
671 Записывает в ShockPropagationScale значение FSolverReal(1)
```

<a id="sym-1405068"></a>

## Chaos::FSolverBodyContainer::FSolverBodyContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 46 · function

```
Chaos::FSolverBodyContainer::FSolverBodyContainer()
```

AST · строки 46–49

```
47 Инициализирует — : bLocked(true)
48 Пустое тело функции.
```

<a id="sym-1405069"></a>

## Chaos::FSolverBodyContainer::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 53 · function

```
void Chaos::FSolverBodyContainer::Reset(int MaxBodies)
```

AST · строки 53–59

```
55 Вызывает SolverBodies.Reset()
56 Вызывает Particles.Reset(MaxBodies)
57 Вызывает ParticleToIndexMap.Reset()
58 Записывает в bLocked значение false
```

<a id="sym-1405070"></a>

## Chaos::FSolverBodyContainer::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 62 · function

```
int Chaos::FSolverBodyContainer::Num() const
```

Возвращает результат SolverBodies.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SolverBodies.Num()
```

<a id="sym-1405071"></a>

## Chaos::FSolverBodyContainer::Max

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 68 · function

```
int Chaos::FSolverBodyContainer::Max() const
```

AST · строки 68–71

```
70 Возвращает TNumericLimits<int32>::Max()
```

<a id="sym-1405072"></a>

## Chaos::FSolverBodyContainer::GetParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 74 · function

```
FGeometryParticleHandle * Chaos::FSolverBodyContainer::GetParticle(const int32 Index) const
```

Возвращает результат индексирования Particles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Particles.

AST · строки 74–77

```
76 Возвращает Particles[Index]
```

<a id="sym-1405073"></a>

## Chaos::FSolverBodyContainer::GetSolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 80 · function

```
const FSolverBody & Chaos::FSolverBodyContainer::GetSolverBody(const int32 Index) const
```

Возвращает результат индексирования SolverBodies значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа SolverBodies.

Границы Ctags · строки 80–83

```
82 Возвращает SolverBodies[Index]
```

<a id="sym-1405074"></a>

## Chaos::FSolverBodyContainer::GetSolverBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 86 · function

```
FSolverBody & Chaos::FSolverBodyContainer::GetSolverBody(const int32 Index)
```

Возвращает результат индексирования SolverBodies значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа SolverBodies.

Границы Ctags · строки 86–89

```
88 Возвращает SolverBodies[Index]
```

<a id="sym-1405075"></a>

## Chaos::FSolverBodyContainer::FindOrAdd

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 96 · prototype

```
FSolverBody * Chaos::FSolverBodyContainer::FindOrAdd(FGenericParticleHandle InParticle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396379)

Комментарий исходника

```
Add a solver body to represent the solver state of the particle
This should ideally be called in the order in which the bodies will be accessed
(or as close as we can get, given most constraints access 2 bodies so there is no perfect order)
NOTE: This does not populate the solver body with any data from the particle - we must also call
GatherInput for that to happen (GatherInput is highly parallizable but FindOrAdd is not)
```

<a id="sym-1405076"></a>

## Chaos::FSolverBodyContainer::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 99 · prototype

```
void Chaos::FSolverBodyContainer::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396380)

Комментарий исходника

```
Collect all the data we need from the particles represented by our SolverBodies
```

<a id="sym-1405077"></a>

## Chaos::FSolverBodyContainer::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 102 · prototype

```
void Chaos::FSolverBodyContainer::ScatterOutput(const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396381)

Комментарий исходника

```
Scatter the solver results back to the particles represented by our SolverBodies. Range version used for parallization.
```

<a id="sym-1405078"></a>

## Chaos::FSolverBodyContainer::SetImplicitVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 105 · prototype

```
void Chaos::FSolverBodyContainer::SetImplicitVelocities(FReal Dt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396382)

Комментарий исходника

```
Recalculate the velocities of all bodies based on their transform deltas
```

<a id="sym-1405079"></a>

## Chaos::FSolverBodyContainer::ApplyCorrections

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 108 · prototype

```
void Chaos::FSolverBodyContainer::ApplyCorrections()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396383)

Комментарий исходника

```
Apply accumulated transform deltas to the body transforms
```

<a id="sym-1405080"></a>

## Chaos::FSolverBodyContainer::UpdateRotationDependentState

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 111 · prototype

```
void Chaos::FSolverBodyContainer::UpdateRotationDependentState()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396384)

Комментарий исходника

```
Can be called after ApplyCorrections to update inertia to match the current transform
```

<a id="sym-1405081"></a>

## Chaos::FSolverBodyContainer::Lock

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 115 · function

```
void Chaos::FSolverBodyContainer::Lock()
```

Выполняет присваивание bLocked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в bLocked значение true
```

<a id="sym-1405082"></a>

## Chaos::FSolverBodyContainer::CopyTo

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 121 · function

```
void Chaos::FSolverBodyContainer::CopyTo(FSolverBodyContainer & Dest)
```

AST · строки 121–127

```
123 Записывает в Dest.SolverBodies значение SolverBodies
124 Записывает в Dest.Particles значение Particles
125 Записывает в Dest.ParticleToIndexMap значение ParticleToIndexMap
126 Записывает в Dest.bLocked значение bLocked
```

<a id="sym-1405083"></a>

## Chaos::FSolverBodyContainer::AddParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverBodyContainer.h, строка 130 · prototype

```
int32 Chaos::FSolverBodyContainer::AddParticle(FGenericParticleHandle InParticle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396378)

<a id="sym-1405084"></a>

## Chaos::FConstraintContainerSolver::FConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 38 · function

```
Chaos::FConstraintContainerSolver::FConstraintContainerSolver(const int32 InPriority)
```

AST · строки 38–42

```
39 Инициализирует — : Priority(InPriority) , SolverPartitionManager(nullptr)
41 Пустое тело функции.
```

<a id="sym-1405085"></a>

## Chaos::FConstraintContainerSolver::~FConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 44 · prototype

```
Chaos::FConstraintContainerSolver::~FConstraintContainerSolver()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405086"></a>

## Chaos::FConstraintContainerSolver::SetPriority

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 52 · function

```
void Chaos::FConstraintContainerSolver::SetPriority(const int32 InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в Priority значение InPriority
```

<a id="sym-1405087"></a>

## Chaos::FConstraintContainerSolver::GetPriority

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 60 · function

```
int32 Chaos::FConstraintContainerSolver::GetPriority() const
```

AST · строки 60–63

```
62 Возвращает Priority
```

<a id="sym-1405088"></a>

## Chaos::FConstraintContainerSolver::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 70 · function

```
void Chaos::FConstraintContainerSolver::Reset(const int32 MaxConstraints)
```

AST · строки 70–74

```
72 Вызывает ResetImpl(MaxConstraints)
73 Вызывает UpdateSolverPartitionManager()
```

<a id="sym-1405089"></a>

## Chaos::FConstraintContainerSolver::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 76 · prototype

```
int32 Chaos::FConstraintContainerSolver::GetNumConstraints() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405090"></a>

## Chaos::FConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 82 · prototype

```
void Chaos::FConstraintContainerSolver::AddConstraints()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405091"></a>

## Chaos::FConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 91 · prototype

```
void Chaos::FConstraintContainerSolver::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & Constraints)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405092"></a>

## Chaos::FConstraintContainerSolver::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 96 · prototype

```
void Chaos::FConstraintContainerSolver::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405093"></a>

## Chaos::FConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 98 · prototype

```
void Chaos::FConstraintContainerSolver::GatherInput(const FReal Dt)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405094"></a>

## Chaos::FConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 99 · prototype

```
void Chaos::FConstraintContainerSolver::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405095"></a>

## Chaos::FConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 100 · prototype

```
void Chaos::FConstraintContainerSolver::ScatterOutput(const FReal Dt)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405096"></a>

## Chaos::FConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 101 · prototype

```
void Chaos::FConstraintContainerSolver::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405097"></a>

## Chaos::FConstraintContainerSolver::PreApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 103 · function

```
void Chaos::FConstraintContainerSolver::PreApplyPositionConstraints(const FReal Dt)
```

AST · строки 103–103

```
103 Вызывает PreApplyPositionConstraints(Dt, 0, GetNumConstraints())
```

<a id="sym-1405098"></a>

## Chaos::FConstraintContainerSolver::PreApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 104 · function

```
void Chaos::FConstraintContainerSolver::PreApplyPositionConstraints(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1405099"></a>

## Chaos::FConstraintContainerSolver::PreApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 105 · function

```
void Chaos::FConstraintContainerSolver::PreApplyVelocityConstraints(const FReal Dt)
```

AST · строки 105–105

```
105 Вызывает PreApplyVelocityConstraints(Dt, 0, GetNumConstraints())
```

<a id="sym-1405100"></a>

## Chaos::FConstraintContainerSolver::PreApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 106 · function

```
void Chaos::FConstraintContainerSolver::PreApplyVelocityConstraints(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1405101"></a>

## Chaos::FConstraintContainerSolver::PreApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 107 · function

```
void Chaos::FConstraintContainerSolver::PreApplyProjectionConstraints(const FReal Dt)
```

AST · строки 107–107

```
107 Вызывает PreApplyProjectionConstraints(Dt, 0, GetNumConstraints())
```

<a id="sym-1405102"></a>

## Chaos::FConstraintContainerSolver::PreApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 108 · function

```
void Chaos::FConstraintContainerSolver::PreApplyProjectionConstraints(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1405103"></a>

## Chaos::FConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 113 · prototype

```
void Chaos::FConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405104"></a>

## Chaos::FConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 114 · prototype

```
void Chaos::FConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405105"></a>

## Chaos::FConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 119 · prototype

```
void Chaos::FConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405106"></a>

## Chaos::FConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 120 · prototype

```
void Chaos::FConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405107"></a>

## Chaos::FConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 125 · prototype

```
void Chaos::FConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405108"></a>

## Chaos::FConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 126 · prototype

```
void Chaos::FConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405109"></a>

## Chaos::FConstraintContainerSolver::PrepareSolverPartitions

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 132 · function

```
UE_INTERNAL int32 Chaos::FConstraintContainerSolver::PrepareSolverPartitions()
```

AST с фрагментами · строки 132–141

```
134 Если (SolverPartitionManager != nullptr)
136   Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS return SolverPartitionManager->PreparePartitions();
138   Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
140 Возвращает 0
```

<a id="sym-1405110"></a>

## Chaos::FConstraintContainerSolver::GetConstraintsBatchIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 148 · function

```
UE_INTERNAL const TArray<TArray<int32>> & Chaos::FConstraintContainerSolver::GetConstraintsBatchIndices() const
```

Границы Ctags с фрагментами · строки 148–158

```
150 Если (SolverPartitionManager != nullptr)
152   Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS return SolverPartitionManager->GetConstraintsBatchIndices();
154   Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
156 Объявляет — static const TArray<TArray<int32>> EmptyArray;
157 Возвращает EmptyArray
```

<a id="sym-1405111"></a>

## Chaos::FConstraintContainerSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 161 · prototype

```
void Chaos::FConstraintContainerSolver::ResetImpl(const int32 MaxConstraints)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405112"></a>

## Chaos::FConstraintContainerSolver::UpdateSolverPartitionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 163 · function

```
void Chaos::FConstraintContainerSolver::UpdateSolverPartitionManager()
```

AST · строки 163–178

```
165 Если (CVars::Chaos_SolverPartitionManager_Partitioning == 1 && SupportsPartitioning())
168   Если (!SolverPartitionManager.IsValid() || SolverPartitionManager->GetType(Private::FSolverPartitionManager::FPasskey()) != Private::ESolverPartitionManagerType::GreedyConstraintColoring)
170     Записывает в SolverPartitionManager значение TUniquePtr<Private::FGreedyConstraintColoring>(new Private::FGreedyConstraintColoring(*this, Private::FSolverPartitionManager::FPasskey()))
173 Иначе
176   Вызывает SolverPartitionManager.Reset()
```

<a id="sym-1405113"></a>

## Chaos::FConstraintContainerSolver::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 181 · prototype

```
bool Chaos::FConstraintContainerSolver::SupportsPartitioning() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405114"></a>

## Chaos::FConstraintContainerSolver::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 185 · prototype

```
bool Chaos::FConstraintContainerSolver::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405115"></a>

## Chaos::FConstraintContainerSolver::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 190 · prototype

```
void Chaos::FConstraintContainerSolver::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405116"></a>

## Chaos::TSimpleConstraintContainerSolver::TSimpleConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 213 · function

```
Chaos::TSimpleConstraintContainerSolver::TSimpleConstraintContainerSolver(FConstraintContainerType & InConstraintContainer,const int32 InPriority)
```

AST · строки 213–217

```
214 Инициализирует — : FConstraintContainerSolver(InPriority) , ConstraintContainer(InConstraintContainer)
216 Пустое тело функции.
```

<a id="sym-1405117"></a>

## Chaos::TSimpleConstraintContainerSolver::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 219 · function

```
int32 Chaos::TSimpleConstraintContainerSolver::GetNumConstraints() const
```

Возвращает результат ConstraintContainer.GetNumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает ConstraintContainer.GetNumConstraints()
```

<a id="sym-1405118"></a>

## Chaos::TSimpleConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 224 · function

```
void Chaos::TSimpleConstraintContainerSolver::AddConstraints()
```

AST · строки 224–227

```
225 Пустое тело функции.
```

<a id="sym-1405119"></a>

## Chaos::TSimpleConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 229 · function

```
void Chaos::TSimpleConstraintContainerSolver::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & Constraints)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 229–233

```
232 Вызывает ensure(false)
```

<a id="sym-1405120"></a>

## Chaos::TSimpleConstraintContainerSolver::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 235 · function

```
void Chaos::TSimpleConstraintContainerSolver::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

Передаёт управление ConstraintContainer.AddBodies с аргументами SolverBodyContainer. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает ConstraintContainer.AddBodies(SolverBodyContainer)
```

<a id="sym-1405121"></a>

## Chaos::TSimpleConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 240 · function

```
void Chaos::TSimpleConstraintContainerSolver::GatherInput(const FReal Dt)
```

Передаёт управление ConstraintContainer.GatherInput с аргументами Dt. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает ConstraintContainer.GatherInput(Dt)
```

<a id="sym-1405122"></a>

## Chaos::TSimpleConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 245 · function

```
void Chaos::TSimpleConstraintContainerSolver::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 245–249

```
248 Вызывает ensure(false)
```

<a id="sym-1405123"></a>

## Chaos::TSimpleConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 251 · function

```
void Chaos::TSimpleConstraintContainerSolver::ScatterOutput(const FReal Dt)
```

Передаёт управление ConstraintContainer.ScatterOutput с аргументами Dt. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает ConstraintContainer.ScatterOutput(Dt)
```

<a id="sym-1405124"></a>

## Chaos::TSimpleConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 256 · function

```
void Chaos::TSimpleConstraintContainerSolver::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 256–260

```
259 Вызывает ensure(false)
```

<a id="sym-1405125"></a>

## Chaos::TSimpleConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 262 · function

```
void Chaos::TSimpleConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Передаёт управление ConstraintContainer.ApplyPositionConstraints с аргументами Dt, It, NumIts. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает ConstraintContainer.ApplyPositionConstraints(Dt, It, NumIts)
```

<a id="sym-1405126"></a>

## Chaos::TSimpleConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 267 · function

```
void Chaos::TSimpleConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 267–271

```
270 Вызывает ensure(false)
```

<a id="sym-1405127"></a>

## Chaos::TSimpleConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 273 · function

```
void Chaos::TSimpleConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Передаёт управление ConstraintContainer.ApplyVelocityConstraints с аргументами Dt, It, NumIts. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает ConstraintContainer.ApplyVelocityConstraints(Dt, It, NumIts)
```

<a id="sym-1405128"></a>

## Chaos::TSimpleConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 278 · function

```
void Chaos::TSimpleConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 278–282

```
281 Вызывает ensure(false)
```

<a id="sym-1405129"></a>

## Chaos::TSimpleConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 284 · function

```
void Chaos::TSimpleConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

Передаёт управление ConstraintContainer.ApplyProjectionConstraints с аргументами Dt, It, NumIts. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает ConstraintContainer.ApplyProjectionConstraints(Dt, It, NumIts)
```

<a id="sym-1405130"></a>

## Chaos::TSimpleConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 289 · function

```
void Chaos::TSimpleConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 289–293

```
292 Вызывает ensure(false)
```

<a id="sym-1405131"></a>

## Chaos::TSimpleConstraintContainerSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 299 · function

```
void Chaos::TSimpleConstraintContainerSolver::ResetImpl(const int32 MaxConstraints)
```

AST · строки 299–301

```
300 Пустое тело функции.
```

<a id="sym-1405132"></a>

## Chaos::TSimpleConstraintContainerSolver::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 303 · function

```
bool Chaos::TSimpleConstraintContainerSolver::SupportsPartitioning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 303–303

```
303 Возвращает false
```

<a id="sym-1405133"></a>

## Chaos::TSimpleConstraintContainerSolver::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 305 · function

```
bool Chaos::TSimpleConstraintContainerSolver::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 305–309

```
308 Возвращает false
```

<a id="sym-1405134"></a>

## Chaos::TSimpleConstraintContainerSolver::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverConstraintContainer.h, строка 311 · function

```
void Chaos::TSimpleConstraintContainerSolver::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

Передаёт управление ParticleHandles.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–315

```
314 Вызывает ParticleHandles.Reset()
```

<a id="sym-1405135"></a>

## Chaos::Private::SortArrayByPartitionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 23 · function

```
void Chaos::Private::SortArrayByPartitionIndex(TArray<T> & Elements,const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

AST · строки 23–42

```
28 Объявляет — const int32 NumOfElements = Elements.Num();
29 Вызывает check(PartitionIndices.Num() == NumOfElements)
32 Объявляет — TArray<int32> WriteIdx = PrefixSum;
34 Объявляет — TArray<T> Sorted;
35 Вызывает Sorted.SetNumUninitialized(NumOfElements)
36 Цикл — for (int32 Index = 0; Index < NumOfElements; ++Index)
38   Записывает в Sorted[WriteIdx[PartitionIndices[Index]]++] значение Elements[Index]
41 Записывает в Elements значение MoveTemp(Sorted)
```

<a id="sym-1405136"></a>

## Chaos::Private::FSolverPartitionManager::FPasskey::FPasskey

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 52 · function

```
Chaos::Private::FSolverPartitionManager::FPasskey::FPasskey()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1405137"></a>

## Chaos::Private::FSolverPartitionManager::FSolverPartitionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 58 · prototype

```
Chaos::Private::FSolverPartitionManager::FSolverPartitionManager(Chaos::FConstraintContainerSolver & ContainerIn,FPasskey Passkey)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396385)

Комментарий исходника

```
Not publicly callable because of passkey with private constructor
```

<a id="sym-1405138"></a>

## Chaos::Private::FSolverPartitionManager::~FSolverPartitionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 59 · prototype

```
Chaos::Private::FSolverPartitionManager::~FSolverPartitionManager()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396386)

<a id="sym-1405139"></a>

## Chaos::Private::FSolverPartitionManager::GetType

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 64 · prototype

```
ESolverPartitionManagerType Chaos::Private::FSolverPartitionManager::GetType(FPasskey Passkey) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405140"></a>

## Chaos::Private::FSolverPartitionManager::GetConstraintsBatchIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 72 · prototype

```
UE_INTERNAL const TArray<TArray<int32>> & Chaos::Private::FSolverPartitionManager::GetConstraintsBatchIndices() const
```

Комментарий исходника

```
Global start indices into solver's constraint container.
Constraint indices in two separate inner arrays must be processed in series (e.g. ConstraintBatchIndices[i][0] and ConstraintBatchIndices[i+1][0]).
Constraint indices in the same inner array can be processed in parallel (e.g. ConstraintBatchIndices[i][j] and ConstraintBatchIndices[i][j+1]).
The constraint solver will launch batches from ConstraintBatchIndices[i][j] to ConstraintBatchIndices[i][j+1].
```

<a id="sym-1405141"></a>

## Chaos::Private::FSolverPartitionManager::PreparePartitions

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 79 · prototype

```
UE_INTERNAL int32 Chaos::Private::FSolverPartitionManager::PreparePartitions()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405142"></a>

## Chaos::Private::FGreedyConstraintColoring::FGreedyConstraintColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 89 · prototype

```
Chaos::Private::FGreedyConstraintColoring::FGreedyConstraintColoring(Chaos::FConstraintContainerSolver & ContainerIn,FPasskey Passkey)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396389)

<a id="sym-1405143"></a>

## Chaos::Private::FGreedyConstraintColoring::GetType

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 90 · function

```
ESolverPartitionManagerType Chaos::Private::FGreedyConstraintColoring::GetType(FPasskey Passkey) const
```

AST · строки 90–90

```
90 Возвращает ESolverPartitionManagerType::GreedyConstraintColoring
```

<a id="sym-1405144"></a>

## Chaos::Private::FGreedyConstraintColoring::PreparePartitions

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 92 · prototype

```
UE_INTERNAL int32 Chaos::Private::FGreedyConstraintColoring::PreparePartitions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1405145"></a>

## Chaos::Private::FGreedyConstraintColoring::ColorConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 100 · prototype

```
void Chaos::Private::FGreedyConstraintColoring::ColorConstraints()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396390)

Комментарий исходника

```
Apply greedy graph coloring to all constraints.
Stable sorts constraints according their color (if implemented for this solver).
The returned array indicates the indices where the color changes.
```

<a id="sym-1405146"></a>

## Chaos::Private::FGreedyConstraintColoring::AssignParallelBatchIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 106 · prototype

```
void Chaos::Private::FGreedyConstraintColoring::AssignParallelBatchIndices()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396391)

Комментарий исходника

```
Assigns ConstraintsBatchIndices to indicate which batches have to run in series (outer array) and which can run in parallel (inner array)
based on the number of worker threads available and minimum constraints per batch.
```

<a id="sym-1405147"></a>

## Chaos::Private::FGreedyConstraintColoring::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Evolution/SolverPartitionManager.h, строка 111 · prototype

```
void Chaos::Private::FGreedyConstraintColoring::Reset()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396392)

Комментарий исходника

```
Reset all class member variables
```

<a id="sym-1405148"></a>

## Chaos::FEvolutionResimCache::FEvolutionResimCache

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 16 · function

```
Chaos::FEvolutionResimCache::FEvolutionResimCache()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1405149"></a>

## Chaos::FEvolutionResimCache::~FEvolutionResimCache

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 17 · prototype

```
Chaos::FEvolutionResimCache::~FEvolutionResimCache()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405150"></a>

## Chaos::FEvolutionResimCache::ResetCache

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 18 · function

```
void Chaos::FEvolutionResimCache::ResetCache()
```

AST · строки 18–42

```
23 Объявляет — const int32 CurrentSize = ParticleToCachedSolve.Num();
24 Объявляет — const int32 SizeLeniency = FMath::CeilToInt(0.1f * static_cast<float>(CurrentSize));
25 Записывает в ParticleCacheAllocationSize значение FMath::Max(CurrentSize, ParticleCacheAllocationSize)
26 Объявляет — const int32 ReallocationLimit = FMath::Max(ParticleCacheAllocationSize - (SizeLeniency * 2), 0);
28 Если (CurrentSize < ReallocationLimit)
30   Объявляет — const int32 PreferredSize = CurrentSize + SizeLeniency;
32   Вызывает ParticleToCachedSolve.Empty(PreferredSize)
33   Записывает в ParticleCacheAllocationSize значение PreferredSize
35 Иначе
37   Вызывает ParticleToCachedSolve.Reset()
40 Вызывает SavedConstraints.Reset()
41 Вызывает WeakSinglePointConstraints.Reset()
```

<a id="sym-1405151"></a>

## Chaos::FEvolutionResimCache::SaveParticlePostSolve

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 44 · function

```
void Chaos::FEvolutionResimCache::SaveParticlePostSolve(const FPBDRigidParticleHandle & Particle)
```

AST · строки 44–51

```
46 Объявляет — FPBDSolveCache& Cache = ParticleToCachedSolve.FindOrAdd(Particle.UniqueIdx());
47 Записывает в Cache.P значение Particle.GetP()
48 Записывает в Cache.Q значение Particle.GetQ()
49 Записывает в Cache.V значение Particle.GetV()
50 Записывает в Cache.W значение Particle.GetW()
```

<a id="sym-1405152"></a>

## Chaos::FEvolutionResimCache::ReloadParticlePostSolve

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 53 · function

```
bool Chaos::FEvolutionResimCache::ReloadParticlePostSolve(FPBDRigidParticleHandle & Particle) const
```

AST · строки 53–66

```
56 Объявляет — const FPBDSolveCache* Cache = ParticleToCachedSolve.Find(Particle.UniqueIdx());
57 Если (Cache && (Particle.GetP() != Cache->P || Particle.GetQ() != Cache->Q || Particle.GetV() != Cache->V || Particle.GetW() != Cache->W))
59   Вызывает Particle.SetP(Cache->P)
60   Вызывает Particle.SetQ(Cache->Q)
61   Вызывает Particle.SetV(Cache->V)
62   Вызывает Particle.SetW(Cache->W)
63   Возвращает true
65 Возвращает false
```

<a id="sym-1405153"></a>

## Chaos::FEvolutionResimCache::SaveConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 68 · function

```
void Chaos::FEvolutionResimCache::SaveConstraints(TArrayView<const FPBDCollisionConstraint * const> CollisionsArray)
```

AST · строки 68–95

```
71 Вызывает SavedConstraints.Reset(CollisionsArray.Num())
72 Перебор — for (const FPBDCollisionConstraint* Collision : CollisionsArray)
74   Вызывает SavedConstraints.Emplace(FPBDCollisionConstraint::MakeCopy(*Collision))
78 Объявляет — auto SaveArrayHelper = [](auto& Constraints,auto& WeakPairs) { WeakPairs.Empty(Constraints.Num()); for(FPBDCollisionConstraint& Constraint : Constraints) { WeakPairs.Add(FWeakConstraintPair{Constraint.GetParticle0()->WeakParticleHandle(),Constraint.GetParticle1()->WeakParticleHandle()}); auto* A = Constraint.GetParticle0(); auto* B = Constraint.GetParticle1(); //Need to do this on save for any new constraints MarkSoftIfDesync(*A,*B); } check(Constraints.Num() == WeakPairs.Num()); };
94 Вызывает SaveArrayHelper(SavedConstraints,WeakSinglePointConstraints)
```

<a id="sym-1405154"></a>

## Chaos::FEvolutionResimCache::SaveConstraints::__anonc9b7016c0102

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 79 · function

```
Chaos::FEvolutionResimCache::SaveConstraints::__anonc9b7016c0102(auto& Constraints,auto& WeakPairs)
```

Лямбда AST · строки 79–92

```
78 Захват лямбды — []
80 Вызывает WeakPairs.Empty(Constraints.Num())
81 Перебор — for(FPBDCollisionConstraint& Constraint : Constraints)
83   Вызывает WeakPairs.Add(FWeakConstraintPair{Constraint.GetParticle0()->WeakParticleHandle(),Constraint.GetParticle1()->WeakParticleHandle()})
85   Объявляет — auto* A = Constraint.GetParticle0();
86   Объявляет — auto* B = Constraint.GetParticle1();
89   Вызывает MarkSoftIfDesync(*A,*B)
91 Вызывает check(Constraints.Num() == WeakPairs.Num())
```

<a id="sym-1405155"></a>

## Chaos::FEvolutionResimCache::GetAndSanitizeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 98 · function

```
const TArray<FPBDCollisionConstraint> & Chaos::FEvolutionResimCache::GetAndSanitizeConstraints()
```

Границы Ctags · строки 98–129

```
100 Объявляет — auto CleanupArrayHelper = [](auto& Constraints,auto& WeakPairs) { check(Constraints.Num() == WeakPairs.Num()); for(int32 Idx = Constraints.Num() - 1; Idx >= 0; --Idx) { FPBDCollisionConstraint& Constraint = Constraints[Idx]; FWeakConstraintPair& WeakPair = WeakPairs[Idx]; TGeometryParticleHandle<FReal,3>* A = WeakPair.A.GetHandleUnsafe(); TGeometryParticleHandle<FReal,3>* B = WeakPair.B.GetHandleUnsafe(); bool bValidConstraint = A != nullptr && B != nullptr; if(bValidConstraint) { //must do this on get in case particles are no longer constrained (means we won't see them during save above) bValidConstraint = !MarkSoftIfDesync(*A,*B); } if(!bValidConstraint) { Constraints.RemoveAtSwap(Idx); WeakPairs.RemoveAtSwap(Idx); } } };
126 Вызывает CleanupArrayHelper(SavedConstraints,WeakSinglePointConstraints)
128 Возвращает SavedConstraints
```

<a id="sym-1405156"></a>

## Chaos::FEvolutionResimCache::GetAndSanitizeConstraints::__anonc9b7016c0202

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 101 · function

```
Chaos::FEvolutionResimCache::GetAndSanitizeConstraints::__anonc9b7016c0202(auto& Constraints,auto& WeakPairs)
```

Лямбда AST · строки 101–124

```
100 Захват лямбды — []
102 Вызывает check(Constraints.Num() == WeakPairs.Num())
103 Цикл — for(int32 Idx = Constraints.Num() - 1; Idx >= 0; --Idx)
105   Объявляет — FPBDCollisionConstraint& Constraint = Constraints[Idx];
106   Объявляет — FWeakConstraintPair& WeakPair = WeakPairs[Idx];
108   Объявляет — TGeometryParticleHandle<FReal,3>* A = WeakPair.A.GetHandleUnsafe();
109   Объявляет — TGeometryParticleHandle<FReal,3>* B = WeakPair.B.GetHandleUnsafe();
111   Объявляет — bool bValidConstraint = A != nullptr && B != nullptr;
112   Если (bValidConstraint)
115     Записывает в bValidConstraint значение !MarkSoftIfDesync(*A,*B)
118   Если (!bValidConstraint)
120     Вызывает Constraints.RemoveAtSwap(Idx)
121     Вызывает WeakPairs.RemoveAtSwap(Idx)
```

<a id="sym-1405157"></a>

## Chaos::FEvolutionResimCache::MarkSoftIfDesync

Source/Runtime/Experimental/Chaos/Public/Chaos/EvolutionResimCache.h, строка 133 · function

```
bool Chaos::FEvolutionResimCache::MarkSoftIfDesync(TGeometryParticleHandle<FReal,3> & A,TGeometryParticleHandle<FReal,3> & B)
```

AST · строки 133–153

```
135 Если (A.SyncState() == ESyncState::HardDesync || B.SyncState() == ESyncState::HardDesync)
137   Если (A.SyncState() != ESyncState::HardDesync)
143   Если (B.SyncState() != ESyncState::HardDesync)
149   Возвращает true
152 Возвращает false
```

<a id="sym-1405158"></a>

## Chaos::FBaseEventFlag::FBaseEventFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 29 · function

```
Chaos::FBaseEventFlag::FBaseEventFlag()
```

AST · строки 29–29

```
29 Инициализирует — : EmitterFlag(OwnDispatcher)
29 Пустое тело функции.
```

<a id="sym-1405159"></a>

## Chaos::FBaseEventFlag::SetEmitterFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 31 · function

```
void Chaos::FBaseEventFlag::SetEmitterFlag(bool LocalEmitter,bool GlobalEmitter)
```

AST · строки 31–34

```
33 Записывает в EmitterFlag значение ComputeEmitterFlag(LocalEmitter, GlobalEmitter)
```

<a id="sym-1405160"></a>

## Chaos::FBaseEventFlag::ComputeEmitterFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 36 · function

```
EventEmitterFlag Chaos::FBaseEventFlag::ComputeEmitterFlag(bool LocalEmitter,bool GlobalEmitter)
```

AST · строки 36–48

```
38 Объявляет — EventEmitterFlag EmitterFlagOut = EventEmitterFlag::EmptyDispatcher;
39 Если (LocalEmitter)
41   Записывает в EmitterFlagOut значение EventEmitterFlag::OwnDispatcher
43 Если (GlobalEmitter)
45   Записывает в EmitterFlagOut значение EventEmitterFlag(EmitterFlagOut | EventEmitterFlag::GlobalDispatcher)
47 Возвращает EmitterFlagOut
```

<a id="sym-1405161"></a>

## Chaos::FCollidingData::FCollidingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 58 · function

```
Chaos::FCollidingData::FCollidingData()
```

AST · строки 58–79

```
59 Инициализирует — : Location(FVec3((FReal)0.0)) , AccumulatedImpulse(FVec3((FReal)0.0)) , Normal(FVec3((FReal)0.0)) , Velocity1(FVec3((FReal)0.0)) , Velocity2(FVec3((FReal)0.0)) , DeltaVelocity1(FVec3((FReal)0.0)) , DeltaVelocity2(FVec3((FReal)0.0)) , AngularVelocity1(FVec3((FReal)0.0)) , AngularVelocity2(FVec3((FReal)0.0)) , Mass1((FReal)0.0) , Mass2((FReal)0.0) , PenetrationDepth((FReal)0.0) , Mat1(FMaterialHandle()) , Mat2(FMaterialHandle()) , bProbe(false) , Proxy1(nullptr) , Proxy2(nullptr) , ShapeIndex1(INDEX_NONE) , ShapeIndex2(INDEX_NONE) , SolverTime((FReal)0.0)
79 Пустое тело функции.
```

<a id="sym-1405162"></a>

## Chaos::FCollidingData::FCollidingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 81 · function

```
Chaos::FCollidingData::FCollidingData(FVec3 InLocation,FVec3 InAccumulatedImpulse,FVec3 InNormal,FVec3 InVelocity1,FVec3 InVelocity2,FVec3 InDeltaVelocity1,FVec3 InDeltaVelocity2,FVec3 InAngularVelocity1,FVec3 InAngularVelocity2,FReal InMass1,FReal InMass2,FReal InPenetrationDepth,IPhysicsProxyBase * InProxy1,IPhysicsProxyBase * InProxy2,int32 InShapeIndex1,int32 InShapeIndex2,FReal InSolverTime)
```

AST · строки 81–104

```
84 Инициализирует — : Location(InLocation) , AccumulatedImpulse(InAccumulatedImpulse) , Normal(InNormal) , Velocity1(InVelocity1) , Velocity2(InVelocity2) , DeltaVelocity1(InDeltaVelocity1) , DeltaVelocity2(InDeltaVelocity2) , AngularVelocity1(InAngularVelocity1) , AngularVelocity2(InAngularVelocity2) , Mass1(InMass1) , Mass2(InMass2) , PenetrationDepth(InPenetrationDepth) , Mat1(FMaterialHandle()) , Mat2(FMaterialHandle()) , bProbe(false) , Proxy1(InProxy1) , Proxy2(InProxy2) , ShapeIndex1(InShapeIndex1) , ShapeIndex2(InShapeIndex2) , SolverTime(InSolverTime)
104 Пустое тело функции.
```

<a id="sym-1405163"></a>

## Chaos::FCollidingDataExt::FCollidingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 142 · function

```
Chaos::FCollidingDataExt::FCollidingDataExt()
```

AST · строки 142–157

```
143 Инициализирует — : Location(FVec3((FReal)0.0)) , AccumulatedImpulse(FVec3((FReal)0.0)) , Normal(FVec3((FReal)0.0)) , Velocity1(FVec3((FReal)0.0)) , Velocity2(FVec3((FReal)0.0)) , AngularVelocity1(FVec3((FReal)0.0)) , AngularVelocity2(FVec3((FReal)0.0)) , Mass1((FReal)0.0) , Mass2((FReal)0.0) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType1(-1) , SurfaceType2(-1)
157 Пустое тело функции.
```

<a id="sym-1405164"></a>

## Chaos::FCollidingDataExt::FCollidingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 159 · function

```
Chaos::FCollidingDataExt::FCollidingDataExt(FVec3 InLocation,FVec3 InAccumulatedImpulse,FVec3 InNormal,FVec3 InVelocity1,FVec3 InVelocity2,FVec3 InAngularVelocity1,FVec3 InAngularVelocity2,FReal InMass1,FReal InMass2,FReal InBoundingboxVolume,FReal InBoundingboxExtentMin,FReal InBoundingboxExtentMax,int32 InSurfaceType1,int32 InSurfaceType2)
```

AST · строки 159–177

```
163 Инициализирует — : Location(InLocation) , AccumulatedImpulse(InAccumulatedImpulse) , Normal(InNormal) , Velocity1(InVelocity1) , Velocity2(InVelocity2) , AngularVelocity1(InAngularVelocity1) , AngularVelocity2(InAngularVelocity2) , Mass1(InMass1) , Mass2(InMass2) , BoundingboxVolume(InBoundingboxVolume) , BoundingboxExtentMin(InBoundingboxExtentMin) , BoundingboxExtentMax(InBoundingboxExtentMax) , SurfaceType1(InSurfaceType1) , SurfaceType2(InSurfaceType2)
177 Пустое тело функции.
```

<a id="sym-1405165"></a>

## Chaos::FCollidingDataExt::FCollidingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 179 · function

```
Chaos::FCollidingDataExt::FCollidingDataExt(const FCollidingData & InCollisionData)
```

AST · строки 179–195

```
180 Инициализирует — : Location(InCollisionData.Location) , AccumulatedImpulse(InCollisionData.AccumulatedImpulse) , Normal(InCollisionData.Normal) , Velocity1(InCollisionData.Velocity1) , Velocity2(InCollisionData.Velocity2) , AngularVelocity1(InCollisionData.AngularVelocity1) , AngularVelocity2(InCollisionData.AngularVelocity2) , Mass1(InCollisionData.Mass1) , Mass2(InCollisionData.Mass2) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType1(-1) , SurfaceType2(-1)
194 Пустое тело функции.
```

<a id="sym-1405166"></a>

## Chaos::FBreakingData::FBreakingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 214 · function

```
Chaos::FBreakingData::FBreakingData()
```

AST · строки 214–225

```
215 Инициализирует — : FBaseEventFlag() , Proxy(nullptr) , Location(FVec3((FReal)0.0)) , Orientation(FRotation3::Identity) , Velocity(FVec3((FReal)0.0)) , AngularVelocity(FVec3((FReal)0.0)) , Mass((FReal)0.0) , BoundingBox(FAABB3(FVec3((FReal)0.0), FVec3((FReal)0.0))) , TransformGroupIndex(INDEX_NONE) , bFromCrumble(false)
225 Пустое тело функции.
```

<a id="sym-1405167"></a>

## Chaos::FCrumblingData::FCrumblingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 249 · function

```
Chaos::FCrumblingData::FCrumblingData()
```

AST · строки 249–258

```
250 Инициализирует — : FBaseEventFlag() , Proxy(nullptr) , Location(FVec3::ZeroVector) , Orientation(FRotation3::Identity) , LinearVelocity(FVec3::ZeroVector) , AngularVelocity(FVec3::ZeroVector) , Mass((FReal)0.0) , LocalBounds(FAABB3(FVec3((FReal)0.0), FVec3((FReal)0.0)))
258 Пустое тело функции.
```

<a id="sym-1405168"></a>

## Chaos::FBreakingDataExt::FBreakingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 282 · function

```
Chaos::FBreakingDataExt::FBreakingDataExt()
```

AST · строки 282–291

```
283 Инициализирует — : Location(FVec3((FReal)0.0)) , Velocity(FVec3((FReal)0.0)) , AngularVelocity(FVec3((FReal)0.0)) , Mass((FReal)0.0) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType(-1)
291 Пустое тело функции.
```

<a id="sym-1405169"></a>

## Chaos::FBreakingDataExt::FBreakingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 293 · function

```
Chaos::FBreakingDataExt::FBreakingDataExt(FVec3 InLocation,FVec3 InVelocity,FVec3 InAngularVelocity,FReal InMass,FGeometryParticleHandle * InParticle,FReal InBoundingboxVolume,FReal InBoundingboxExtentMin,FReal InBoundingboxExtentMax,int32 InSurfaceType)
```

AST · строки 293–310

```
302 Инициализирует — : Location(InLocation) , Velocity(InVelocity) , AngularVelocity(InAngularVelocity) , Mass(InMass) , BoundingboxVolume(InBoundingboxVolume) , BoundingboxExtentMin(InBoundingboxExtentMin) , BoundingboxExtentMax(InBoundingboxExtentMax) , SurfaceType(InSurfaceType)
310 Пустое тело функции.
```

<a id="sym-1405170"></a>

## Chaos::FBreakingDataExt::FBreakingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 312 · function

```
Chaos::FBreakingDataExt::FBreakingDataExt(const FBreakingData & InBreakingData)
```

AST · строки 312–322

```
313 Инициализирует — : Location(InBreakingData.Location) , Velocity(InBreakingData.Velocity) , AngularVelocity(InBreakingData.AngularVelocity) , Mass(InBreakingData.Mass) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType(-1)
321 Пустое тело функции.
```

<a id="sym-1405171"></a>

## Chaos::FTrailingData::FTrailingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 349 · function

```
Chaos::FTrailingData::FTrailingData()
```

AST · строки 349–358

```
350 Инициализирует — : Location(FVec3((FReal)0.0)) , Orientation(FRotation3::Identity) , Velocity(FVec3((FReal)0.0)) , AngularVelocity(FVec3((FReal)0.0)) , Mass((FReal)0.0) , Proxy(nullptr) , BoundingBox(FAABB3(FVec3((FReal)0.0), FVec3((FReal)0.0))) , TransformGroupIndex(INDEX_NONE)
358 Пустое тело функции.
```

<a id="sym-1405172"></a>

## Chaos::FTrailingData::FTrailingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 361 · function

```
Chaos::FTrailingData::FTrailingData(FVec3 InLocation,FVec3 InVelocity,FVec3 InAngularVelocity,FReal InMass,IPhysicsProxyBase * InProxy,Chaos::TAABB<FReal,3> & InBoundingBox)
```

AST · строки 361–370

```
363 Инициализирует — : Location(InLocation) , Velocity(InVelocity) , AngularVelocity(InAngularVelocity) , Mass(InMass) , Proxy(InProxy) , BoundingBox(InBoundingBox) , TransformGroupIndex(INDEX_NONE)
370 Пустое тело функции.
```

<a id="sym-1405173"></a>

## Chaos::FTrailingDataExt::FTrailingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 394 · function

```
Chaos::FTrailingDataExt::FTrailingDataExt()
```

AST · строки 394–403

```
395 Инициализирует — : Location(FVec3((FReal)0.0)) , Velocity(FVec3((FReal)0.0)) , AngularVelocity(FVec3((FReal)0.0)) , Mass((FReal)0.0) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType(-1)
403 Пустое тело функции.
```

<a id="sym-1405174"></a>

## Chaos::FTrailingDataExt::FTrailingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 405 · function

```
Chaos::FTrailingDataExt::FTrailingDataExt(FVec3 InLocation,FVec3 InVelocity,FVec3 InAngularVelocity,FReal InMass,FGeometryParticleHandle * InParticle,FReal InBoundingboxVolume,FReal InBoundingboxExtentMin,FReal InBoundingboxExtentMax,int32 InSurfaceType)
```

AST · строки 405–422

```
414 Инициализирует — : Location(InLocation) , Velocity(InVelocity) , AngularVelocity(InAngularVelocity) , Mass(InMass) , BoundingboxVolume(InBoundingboxVolume) , BoundingboxExtentMin(InBoundingboxExtentMin) , BoundingboxExtentMax(InBoundingboxExtentMax) , SurfaceType(InSurfaceType)
422 Пустое тело функции.
```

<a id="sym-1405175"></a>

## Chaos::FTrailingDataExt::FTrailingDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 424 · function

```
Chaos::FTrailingDataExt::FTrailingDataExt(const FTrailingData & InTrailingData)
```

AST · строки 424–433

```
425 Инициализирует — : Location(InTrailingData.Location) , Velocity(InTrailingData.Velocity) , AngularVelocity(InTrailingData.AngularVelocity) , Mass(InTrailingData.Mass) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType(-1)
433 Пустое тело функции.
```

<a id="sym-1405176"></a>

## Chaos::FSleepingData::FSleepingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 446 · function

```
Chaos::FSleepingData::FSleepingData()
```

AST · строки 446–449

```
447 Инициализирует — : Proxy(nullptr) , Sleeping(true)
449 Пустое тело функции.
```

<a id="sym-1405177"></a>

## Chaos::FSleepingData::FSleepingData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 451 · function

```
Chaos::FSleepingData::FSleepingData(IPhysicsProxyBase * InProxy,bool InSleeping)
```

AST · строки 451–454

```
452 Инициализирует — : Proxy(InProxy) , Sleeping(InSleeping)
454 Пустое тело функции.
```

<a id="sym-1405178"></a>

## Chaos::FRemovalData::FRemovalData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 471 · function

```
Chaos::FRemovalData::FRemovalData()
```

AST · строки 471–476

```
472 Инициализирует — : Location(FVec3((FReal)0.0)) , Mass((FReal)0.0) , Proxy(nullptr) , BoundingBox(FAABB3(FVec3((FReal)0.0), FVec3((FReal)0.0)))
476 Пустое тело функции.
```

<a id="sym-1405179"></a>

## Chaos::FRemovalData::FRemovalData

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 478 · function

```
Chaos::FRemovalData::FRemovalData(FVec3 InLocation,FReal InMass,IPhysicsProxyBase * InProxy,Chaos::TAABB<FReal,3> & InBoundingBox)
```

AST · строки 478–483

```
479 Инициализирует — : Location(InLocation) , Mass(InMass) , Proxy(InProxy) , BoundingBox(InBoundingBox)
483 Пустое тело функции.
```

<a id="sym-1405180"></a>

## Chaos::FRemovalDataExt::FRemovalDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 503 · function

```
Chaos::FRemovalDataExt::FRemovalDataExt()
```

AST · строки 503–510

```
504 Инициализирует — : Location(FVec3((FReal)0.0)) , Mass((FReal)0.0) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType(-1)
510 Пустое тело функции.
```

<a id="sym-1405181"></a>

## Chaos::FRemovalDataExt::FRemovalDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 512 · function

```
Chaos::FRemovalDataExt::FRemovalDataExt(FVec3 InLocation,FReal InMass,FGeometryParticleHandle * InParticle,FReal InBoundingboxVolume,FReal InBoundingboxExtentMin,FReal InBoundingboxExtentMax,int32 InSurfaceType)
```

AST · строки 512–525

```
519 Инициализирует — : Location(InLocation) , Mass(InMass) , BoundingboxVolume(InBoundingboxVolume) , BoundingboxExtentMin(InBoundingboxExtentMin) , BoundingboxExtentMax(InBoundingboxExtentMax) , SurfaceType(InSurfaceType)
525 Пустое тело функции.
```

<a id="sym-1405182"></a>

## Chaos::FRemovalDataExt::FRemovalDataExt

Source/Runtime/Experimental/Chaos/Public/Chaos/ExternalCollisionData.h, строка 527 · function

```
Chaos::FRemovalDataExt::FRemovalDataExt(const FRemovalData & InRemovalData)
```

AST · строки 527–534

```
528 Инициализирует — : Location(InRemovalData.Location) , Mass(InRemovalData.Mass) , BoundingboxVolume((FReal)-1.0) , BoundingboxExtentMin((FReal)-1.0) , BoundingboxExtentMax((FReal)-1.0) , SurfaceType(-1)
534 Пустое тело функции.
```

<a id="sym-1405183"></a>

## Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 13 · function

```
Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule()
```

AST · строки 13–16

```
14 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::ExtrudedTaperedCapsule)
15 Пустое тело функции.
```

<a id="sym-1405184"></a>

## Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 17 · function

```
Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule(const FVec3f & InOrigin,const FVec3f & InMajorAxis,const FVec3f & InMinorAxis,const FRealSingle InHalfLength,const FRealSingle InHalfWidth,const FRealSingle InRadius1,const FRealSingle InRadius2)
```

AST · строки 17–34

```
18 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::ExtrudedTaperedCapsule) , Origin(InOrigin) , MajorAxis(InMajorAxis.GetSafeNormal()) , MinorAxis((InMinorAxis -InMinorAxis.Dot(MajorAxis)*MajorAxis).GetSafeNormal()) , HalfLength(InHalfLength) , HalfWidth(InHalfWidth) , Radius1(InRadius1) , Radius2(InRadius2) , LocalBoundingBox(Origin,Origin)
28 Вызывает LocalBoundingBox.GrowToInclude(Origin + MajorAxis * HalfLength + MinorAxis * HalfWidth)
29 Вызывает LocalBoundingBox.GrowToInclude(Origin + MajorAxis * HalfLength - MinorAxis * HalfWidth)
30 Вызывает LocalBoundingBox.GrowToInclude(Origin - MajorAxis * HalfLength + MinorAxis * HalfWidth)
31 Вызывает LocalBoundingBox.GrowToInclude(Origin - MajorAxis * HalfLength - MinorAxis * HalfWidth)
32 Объявляет — const FRealSingle MaxRadius = FMath::Max(Radius1, Radius2);
33 Записывает в LocalBoundingBox значение FAABB3(LocalBoundingBox.Min() - FVec3(MaxRadius), LocalBoundingBox.Max() + FVec3(MaxRadius))
```

<a id="sym-1405185"></a>

## Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 35 · function

```
Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule(const FExtrudedTaperedCapsule & Other)
```

AST · строки 35–46

```
36 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::ExtrudedTaperedCapsule) , Origin(Other.Origin) , MajorAxis(Other.MajorAxis) , MinorAxis(Other.MinorAxis) , HalfLength(Other.HalfLength) , HalfWidth(Other.HalfWidth) , Radius1(Other.Radius1) , Radius2(Other.Radius2) , LocalBoundingBox(Other.LocalBoundingBox)
45 Пустое тело функции.
```

<a id="sym-1405186"></a>

## Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 47 · function

```
Chaos::FExtrudedTaperedCapsule::FExtrudedTaperedCapsule(FExtrudedTaperedCapsule && Other)
```

AST · строки 47–58

```
48 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::ExtrudedTaperedCapsule) , Origin(MoveTemp(Other.Origin)) , MajorAxis(MoveTemp(Other.MajorAxis)) , MinorAxis(MoveTemp(Other.MinorAxis)) , HalfLength(Other.HalfLength) , HalfWidth(Other.HalfWidth) , Radius1(Other.Radius1) , Radius2(Other.Radius2) , LocalBoundingBox(MoveTemp(Other.LocalBoundingBox))
57 Пустое тело функции.
```

<a id="sym-1405187"></a>

## Chaos::FExtrudedTaperedCapsule::~FExtrudedTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 60 · function

```
Chaos::FExtrudedTaperedCapsule::~FExtrudedTaperedCapsule()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1405188"></a>

## Chaos::FExtrudedTaperedCapsule::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 62 · function

```
EImplicitObjectType Chaos::FExtrudedTaperedCapsule::StaticType()
```

AST · строки 62–62

```
62 Возвращает ImplicitObjectType::ExtrudedTaperedCapsule
```

<a id="sym-1405189"></a>

## Chaos::FExtrudedTaperedCapsule::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 64 · function

```
const FAABB3 Chaos::FExtrudedTaperedCapsule::BoundingBox() const
```

AST · строки 64–64

```
64 Возвращает LocalBoundingBox
```

<a id="sym-1405190"></a>

## Chaos::FExtrudedTaperedCapsule::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 66 · function

```
FReal Chaos::FExtrudedTaperedCapsule::PhiWithNormal(const FVec3 & x,FVec3 & OutNormal) const
```

AST · строки 66–75

```
68 Объявляет — const FVec3f OriginToX = x - Origin;
69 Объявляет — const FRealSingle DistanceAlongMajorAxis = FMath::Clamp(FVec3f::DotProduct(OriginToX, MajorAxis), -HalfLength, HalfLength);
70 Объявляет — const FRealSingle DistanceAlongMinorAxis = FMath::Clamp(FVec3f::DotProduct(OriginToX, MinorAxis), -HalfWidth, HalfWidth);
71 Объявляет — const FVec3f ClosestPoint = Origin + MajorAxis * DistanceAlongMajorAxis + MinorAxis * DistanceAlongMinorAxis;
72 Объявляет — const FRealSingle Radius = (HalfLength > UE_SMALL_NUMBER) ? FMath::Lerp(Radius2, Radius1, .5f*(DistanceAlongMajorAxis / HalfLength) + .5f) : FMath::Max(Radius1, Radius2);
73 Записывает в OutNormal значение (x - ClosestPoint)
74 Возвращает OutNormal.SafeNormalize() - Radius
```

<a id="sym-1405191"></a>

## Chaos::FExtrudedTaperedCapsule::GetRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 78 · function

```
FRealSingle Chaos::FExtrudedTaperedCapsule::GetRadius1() const
```

AST · строки 78–78

```
78 Возвращает Radius1
```

<a id="sym-1405192"></a>

## Chaos::FExtrudedTaperedCapsule::GetRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 80 · function

```
FRealSingle Chaos::FExtrudedTaperedCapsule::GetRadius2() const
```

AST · строки 80–80

```
80 Возвращает Radius2
```

<a id="sym-1405193"></a>

## Chaos::FExtrudedTaperedCapsule::GetHalfLength

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 81 · function

```
FRealSingle Chaos::FExtrudedTaperedCapsule::GetHalfLength() const
```

AST · строки 81–81

```
81 Возвращает HalfLength
```

<a id="sym-1405194"></a>

## Chaos::FExtrudedTaperedCapsule::GetHalfWidth

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 82 · function

```
FRealSingle Chaos::FExtrudedTaperedCapsule::GetHalfWidth() const
```

AST · строки 82–82

```
82 Возвращает HalfWidth
```

<a id="sym-1405195"></a>

## Chaos::FExtrudedTaperedCapsule::GetOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 84 · function

```
const FVec3f & Chaos::FExtrudedTaperedCapsule::GetOrigin() const
```

Границы Ctags · строки 84–87

```
86 Возвращает Origin
```

<a id="sym-1405196"></a>

## Chaos::FExtrudedTaperedCapsule::GetOriginf

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 88 · function

```
const FVec3f & Chaos::FExtrudedTaperedCapsule::GetOriginf() const
```

Границы Ctags · строки 88–88

```
88 Возвращает Origin
```

<a id="sym-1405197"></a>

## Chaos::FExtrudedTaperedCapsule::GetMajorAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 90 · function

```
const FVec3f & Chaos::FExtrudedTaperedCapsule::GetMajorAxis() const
```

Границы Ctags · строки 90–90

```
90 Возвращает MajorAxis
```

<a id="sym-1405198"></a>

## Chaos::FExtrudedTaperedCapsule::GetMinorAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 92 · function

```
const FVec3f & Chaos::FExtrudedTaperedCapsule::GetMinorAxis() const
```

Границы Ctags · строки 92–92

```
92 Возвращает MinorAxis
```

<a id="sym-1405199"></a>

## Chaos::FExtrudedTaperedCapsule::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 94 · function

```
uint32 Chaos::FExtrudedTaperedCapsule::GetTypeHash() const
```

AST · строки 94–104

```
96 Объявляет — uint32 Result = UE::Math::GetTypeHash(Origin);
97 Записывает в Result значение HashCombine(Result, UE::Math::GetTypeHash(MajorAxis))
98 Записывает в Result значение HashCombine(Result, UE::Math::GetTypeHash(MinorAxis))
99 Записывает в Result значение HashCombine(Result, ::GetTypeHash(HalfLength))
100 Записывает в Result значение HashCombine(Result, ::GetTypeHash(HalfWidth))
101 Записывает в Result значение HashCombine(Result, ::GetTypeHash(Radius1))
102 Записывает в Result значение HashCombine(Result, ::GetTypeHash(Radius2))
103 Возвращает Result
```

<a id="sym-1405200"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 112 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfOrigin()
```

Возвращает результат offsetof с аргументами FExtrudedTaperedCapsule, Origin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает offsetof(FExtrudedTaperedCapsule, Origin)
```

<a id="sym-1405201"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 113 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfOrigin()
```

Возвращает результат sizeof с аргументами FExtrudedTaperedCapsule::Origin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает sizeof(FExtrudedTaperedCapsule::Origin)
```

<a id="sym-1405202"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfMajorAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 114 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfMajorAxis()
```

Возвращает результат offsetof с аргументами FExtrudedTaperedCapsule, MajorAxis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает offsetof(FExtrudedTaperedCapsule, MajorAxis)
```

<a id="sym-1405203"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfMajorAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 115 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfMajorAxis()
```

Возвращает результат sizeof с аргументами FExtrudedTaperedCapsule::MajorAxis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает sizeof(FExtrudedTaperedCapsule::MajorAxis)
```

<a id="sym-1405204"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfMinorAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 116 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfMinorAxis()
```

Возвращает результат offsetof с аргументами FExtrudedTaperedCapsule, MinorAxis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает offsetof(FExtrudedTaperedCapsule, MinorAxis)
```

<a id="sym-1405205"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfMinorAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 117 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfMinorAxis()
```

Возвращает результат sizeof с аргументами FExtrudedTaperedCapsule::MinorAxis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает sizeof(FExtrudedTaperedCapsule::MinorAxis)
```

<a id="sym-1405206"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfHalfLength

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 118 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfHalfLength()
```

Возвращает результат offsetof с аргументами FExtrudedTaperedCapsule, HalfLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает offsetof(FExtrudedTaperedCapsule, HalfLength)
```

<a id="sym-1405207"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfHalfLength

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 119 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfHalfLength()
```

Возвращает результат sizeof с аргументами FExtrudedTaperedCapsule::HalfLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает sizeof(FExtrudedTaperedCapsule::HalfLength)
```

<a id="sym-1405208"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfHalfWidth

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 120 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfHalfWidth()
```

Возвращает результат offsetof с аргументами FExtrudedTaperedCapsule, HalfWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает offsetof(FExtrudedTaperedCapsule, HalfWidth)
```

<a id="sym-1405209"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfHalfWidth

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 121 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfHalfWidth()
```

Возвращает результат sizeof с аргументами FExtrudedTaperedCapsule::HalfWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает sizeof(FExtrudedTaperedCapsule::HalfWidth)
```

<a id="sym-1405210"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 122 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfRadius1()
```

Возвращает результат offsetof с аргументами FExtrudedTaperedCapsule, Radius1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает offsetof(FExtrudedTaperedCapsule, Radius1)
```

<a id="sym-1405211"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 123 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfRadius1()
```

Возвращает результат sizeof с аргументами FExtrudedTaperedCapsule::Radius1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает sizeof(FExtrudedTaperedCapsule::Radius1)
```

<a id="sym-1405212"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 124 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::OffsetOfRadius2()
```

Возвращает результат offsetof с аргументами FExtrudedTaperedCapsule, Radius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает offsetof(FExtrudedTaperedCapsule, Radius2)
```

<a id="sym-1405213"></a>

## Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/ExtrudedTaperedCapsule.h, строка 125 · function

```
int32 Chaos::FExtrudedTaperedCapsule::FISPCDataVerifier::SizeOfRadius2()
```

Возвращает результат sizeof с аргументами FExtrudedTaperedCapsule::Radius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает sizeof(FExtrudedTaperedCapsule::Radius2)
```

<a id="sym-1405214"></a>

## Chaos::FFFT3::Transform

Source/Runtime/Experimental/Chaos/Public/Chaos/FFT.h, строка 18 · prototype

```
void Chaos::FFFT3::Transform(const FUniformGrid & Grid,const TArrayND<FVec3,3> & Velocity,FArrayNDOfComplex & u,FArrayNDOfComplex & v,FArrayNDOfComplex & w)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396401)

<a id="sym-1405215"></a>

## Chaos::FFFT3::InverseTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/FFT.h, строка 19 · prototype

```
void Chaos::FFFT3::InverseTransform(const FUniformGrid & Grid,TArrayND<FVec3,3> & Velocity,const FArrayNDOfComplex & u,const FArrayNDOfComplex & v,const FArrayNDOfComplex & w,const bool Normalize)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396399)

<a id="sym-1405216"></a>

## Chaos::FFFT3::MakeDivergenceFree

Source/Runtime/Experimental/Chaos/Public/Chaos/FFT.h, строка 20 · prototype

```
void Chaos::FFFT3::MakeDivergenceFree(const FUniformGrid & Grid,FArrayNDOfComplex & u,FArrayNDOfComplex & v,FArrayNDOfComplex & w)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396395)

<a id="sym-1405217"></a>

## Chaos::IsPowerOfTwo

Source/Runtime/Experimental/Chaos/Public/Chaos/FFTProjection.h, строка 12 · function

```
bool Chaos::IsPowerOfTwo(const TVector<int32,d> & Counts)
```

AST · строки 12–20

```
14 Цикл — for (int32 i = 0; i < d; ++i)
16   Если (Counts[i] & (Counts[i] - 1))
17     Возвращает false
19 Возвращает true
```

<a id="sym-1405218"></a>

## Chaos::FFFTProjection3::FFFTProjection3

Source/Runtime/Experimental/Chaos/Public/Chaos/FFTProjection.h, строка 25 · function

```
Chaos::FFFTProjection3::FFFTProjection3(const int32 NumIterations=1)
```

AST · строки 25–26

```
26 Инициализирует — : MNumIterations(NumIterations)
26 Пустое тело функции.
```

<a id="sym-1405219"></a>

## Chaos::FFFTProjection3::~FFFTProjection3

Source/Runtime/Experimental/Chaos/Public/Chaos/FFTProjection.h, строка 27 · prototype

```
Chaos::FFFTProjection3::~FFFTProjection3()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405220"></a>

## Chaos::FFFTProjection3::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/FFTProjection.h, строка 29 · function

```
void Chaos::FFFTProjection3::Apply(const TUniformGrid<FReal,3> & Grid,TArrayND<FVec3,3> & Velocity,const TArrayND<bool,3> & BoundaryConditions,const FReal dt)
```

AST · строки 29–47

```
31 Вызывает check(IsPowerOfTwo(Grid.Counts()))
32 Объявляет — int32 size = Grid.Counts().Product();
33 Объявляет — TVec3<int32> Counts = Grid.Counts();
34 Записывает в Counts[2] значение Counts[2] / 2 + 1
35 Объявляет — TArrayND<FComplex, 3> u(Counts), v(Counts), w(Counts);
36 Объявляет — TArrayND<FVec3, 3> VelocitySaved = Velocity.Copy();
37 Цикл — for (int32 iteration = 0; iteration < MNumIterations; ++iteration)
39   Вызывает FFFT3::Transform(Grid, Velocity, u, v, w)
40   Вызывает FFFT3::MakeDivergenceFree(Grid, u, v, w)
41   Вызывает FFFT3::InverseTransform(Grid, Velocity, u, v, w, true)
42   Цикл — for (int32 i = 0; i < size; ++i)
44     Записывает в Velocity[i] значение BoundaryConditions[i] ? VelocitySaved[i] : Velocity[i]
```

<a id="sym-1405221"></a>

## Chaos::MoveArrayItemsDown

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ArrayAlgorithm.h, строка 12 · function

```
void Chaos::MoveArrayItemsDown(TItemArray & Items,const int32 BeginIndex,const int32 EndIndex,const int32 DownShift)
```

AST · строки 12–26

```
14 Вызывает check(DownShift >= 0)
15 Вызывает check(BeginIndex - DownShift >= 0)
16 Вызывает check(EndIndex >= BeginIndex)
17 Вызывает check(EndIndex <= Items.Num())
19 Если (DownShift > 0)
21   Цикл — for (int32 SrcIndex = BeginIndex; SrcIndex < EndIndex; ++SrcIndex)
23     Записывает в Items[SrcIndex - DownShift] значение MoveTemp(Items[SrcIndex])
```

<a id="sym-1405222"></a>

## Chaos::RemoveArrayItemsAtSortedIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ArrayAlgorithm.h, строка 35 · function

```
void Chaos::RemoveArrayItemsAtSortedIndices(TItemArray & Items,const TArrayView<const int32> & SortedIndicesToRemove)
```

AST · строки 35–60

```
37 Если (SortedIndicesToRemove.IsEmpty())
39   Завершает вызов без значения
42 Объявляет — int32 DestShift = 1;
43 Объявляет — int32 IndexToRemove0 = SortedIndicesToRemove[0];
44 Цикл — for (int32 IndicesIndex = 1; IndicesIndex < SortedIndicesToRemove.Num(); ++IndicesIndex)
46   Объявляет — const int32 IndexToRemove1 = SortedIndicesToRemove[IndicesIndex];
48   Если (IndexToRemove1 != IndexToRemove0)
50     Вызывает MoveArrayItemsDown(Items, IndexToRemove0 + 1, IndexToRemove1, DestShift)
52     Записывает в IndexToRemove0 значение IndexToRemove1
53     Операция — DestShift++
57 Вызывает MoveArrayItemsDown(Items, IndexToRemove0 + 1, Items.Num(), DestShift)
59 Вызывает Items.SetNum(Items.Num() - DestShift, EAllowShrinking::No)
```

<a id="sym-1405223"></a>

## Chaos::TBufferedData::TBufferedData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 19 · function

```
Chaos::TBufferedData::TBufferedData()
```

AST · строки 19–25

```
20 Инициализирует — : SyncCounter(0) , BufferIndex(0)
23 Записывает в DataSyncCounts[0] значение 0
24 Записывает в DataSyncCounts[1] значение 0
```

<a id="sym-1405224"></a>

## Chaos::TBufferedData::Flip

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 30 · function

```
void Chaos::TBufferedData::Flip()
```

AST · строки 30–33

```
32 Вызывает BufferIndex.Store(GetGameDataIndex())
```

<a id="sym-1405225"></a>

## Chaos::TBufferedData::GetGameDataForRead

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 38 · function

```
const DataType & Chaos::TBufferedData::GetGameDataForRead() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Data[GetGameDataIndex()]
```

<a id="sym-1405226"></a>

## Chaos::TBufferedData::GetPhysicsDataForRead

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 46 · function

```
const DataType & Chaos::TBufferedData::GetPhysicsDataForRead() const
```

Границы Ctags · строки 46–49

```
48 Возвращает Data[GetPhysicsDataIndex()]
```

<a id="sym-1405227"></a>

## Chaos::TBufferedData::GetGameDataSyncCount

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 54 · function

```
int32 Chaos::TBufferedData::GetGameDataSyncCount() const
```

AST · строки 54–57

```
56 Возвращает DataSyncCounts[GetGameDataIndex()]
```

<a id="sym-1405228"></a>

## Chaos::TBufferedData::GetPhysicsDataSyncCount

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 62 · function

```
int32 Chaos::TBufferedData::GetPhysicsDataSyncCount() const
```

AST · строки 62–65

```
64 Возвращает DataSyncCounts[GetPhysicsDataIndex()]
```

<a id="sym-1405229"></a>

## Chaos::TBufferedData::GetGameDataForWrite

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 71 · function

```
DataType & Chaos::TBufferedData::GetGameDataForWrite()
```

Границы Ctags · строки 71–74

```
73 Возвращает Data[GetGameDataIndex()]
```

<a id="sym-1405230"></a>

## Chaos::TBufferedData::GetPhysicsDataForWrite

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 80 · function

```
DataType & Chaos::TBufferedData::GetPhysicsDataForWrite()
```

Границы Ctags · строки 80–85

```
82 Объявляет — int32 DataIndex = GetPhysicsDataIndex();
83 Записывает в DataSyncCounts[DataIndex] значение ++SyncCounter
84 Возвращает Data[DataIndex]
```

<a id="sym-1405231"></a>

## Chaos::TBufferedData::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 92 · function

```
DataType & Chaos::TBufferedData::Get(int32 InIndex)
```

Границы Ctags · строки 92–96

```
94 Вызывает checkSlow(InIndex == 0 || InIndex == 1)
95 Возвращает Data[InIndex]
```

<a id="sym-1405232"></a>

## Chaos::TBufferedData::GetPhysicsDataIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 100 · function

```
int32 Chaos::TBufferedData::GetPhysicsDataIndex() const
```

Возвращает результат BufferIndex.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает BufferIndex.Load()
```

<a id="sym-1405233"></a>

## Chaos::TBufferedData::GetGameDataIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 105 · function

```
int32 Chaos::TBufferedData::GetGameDataIndex() const
```

AST · строки 105–108

```
107 Возвращает GetPhysicsDataIndex() == 1 ? 0 : 1
```

<a id="sym-1405234"></a>

## Chaos::TChaosReadWriteResource::TChaosReadWriteResource

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 137 · function

```
Chaos::TChaosReadWriteResource::TChaosReadWriteResource(EInPlace,ArgTypes &&...Args)
```

AST · строки 137–141

```
138 Инициализирует — : ResourceLock() , Buffer{{Args...},{Forward<ArgTypes>(Args)...}} , ReadIndex(0)
141 Пустое тело функции.
```

<a id="sym-1405235"></a>

## Chaos::TChaosReadWriteResource::Swap

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 147 · function

```
void Chaos::TChaosReadWriteResource::Swap()
```

AST · строки 147–154

```
149 Вызывает ResourceLock.WriteLock()
151 Записывает в ReadIndex значение (ReadIndex + 1) % 2
153 Вызывает ResourceLock.WriteUnlock()
```

<a id="sym-1405236"></a>

## Chaos::TChaosReadWriteResource::GetRead

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 157 · function

```
const ResourceType & Chaos::TChaosReadWriteResource::GetRead() const
```

Границы Ctags · строки 157–161

```
159 Вызывает ResourceLock.ReadLock()
160 Возвращает Buffer[ReadIndex]
```

<a id="sym-1405237"></a>

## Chaos::TChaosReadWriteResource::ReleaseRead

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 164 · function

```
void Chaos::TChaosReadWriteResource::ReleaseRead() const
```

Передаёт управление ResourceLock.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает ResourceLock.ReadUnlock()
```

<a id="sym-1405238"></a>

## Chaos::TChaosReadWriteResource::GetWritable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 170 · function

```
ResourceType & Chaos::TChaosReadWriteResource::GetWritable()
```

Границы Ctags · строки 170–173

```
172 Возвращает Buffer[(ReadIndex + 1) % 2]
```

<a id="sym-1405239"></a>

## Chaos::TChaosReadWriteResource::GetReadable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/BufferedData.h, строка 175 · function

```
const ResourceType & Chaos::TChaosReadWriteResource::GetReadable() const
```

Границы Ctags · строки 175–178

```
177 Возвращает Buffer[(ReadIndex + 1) % 2]
```

<a id="sym-1405240"></a>

## Chaos::FChaosInterpolationResults::FChaosInterpolationResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 33 · function

```
Chaos::FChaosInterpolationResults::FChaosInterpolationResults()
```

AST · строки 33–37

```
34 Инициализирует — : Prev(nullptr) , Next(nullptr)
36 Пустое тело функции.
```

<a id="sym-1405241"></a>

## Chaos::FChaosInterpolationResults::FChaosInterpolationResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 39 · prototype

```
Chaos::FChaosInterpolationResults::FChaosInterpolationResults(const FChaosInterpolationResults & Other)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405242"></a>

## Chaos::FChaosInterpolationResults::FChaosInterpolationResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 40 · function

```
Chaos::FChaosInterpolationResults::FChaosInterpolationResults(FChaosInterpolationResults && Other)
```

AST · строки 40–50

```
41 Инициализирует — : RigidInterpolations(MoveTemp(Other.RigidInterpolations)) , GeometryCollectionInterpolations(MoveTemp(Other.GeometryCollectionInterpolations)) , ClusterUnionInterpolations(MoveTemp(Other.ClusterUnionInterpolations)) , Prev(Other.Prev) , Next(Other.Next) , Alpha(Other.Alpha)
48 Записывает в Other.Prev значение nullptr
49 Записывает в Other.Next значение nullptr
```

<a id="sym-1405243"></a>

## Chaos::FChaosInterpolationResults::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 52 · prototype

```
void Chaos::FChaosInterpolationResults::Reset()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396416)

<a id="sym-1405244"></a>

## Chaos::FChaosResultsManager::FChaosResultsManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 67 · prototype

```
Chaos::FChaosResultsManager::FChaosResultsManager(FChaosMarshallingManager & InMarshallingManager)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396424)

<a id="sym-1405245"></a>

## Chaos::FChaosResultsManager::FChaosResultsManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 68 · prototype

```
Chaos::FChaosResultsManager::FChaosResultsManager(const FChaosResultsManager & Other)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405246"></a>

## Chaos::FChaosResultsManager::FChaosResultsManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 69 · prototype

```
Chaos::FChaosResultsManager::FChaosResultsManager(FChaosResultsManager && Other)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405247"></a>

## Chaos::FChaosResultsManager::~FChaosResultsManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 71 · prototype

```
Chaos::FChaosResultsManager::~FChaosResultsManager()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396434)

<a id="sym-1405248"></a>

## Chaos::FChaosResultsManager::PullSyncPhysicsResults_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 73 · prototype

```
const FChaosInterpolationResults & Chaos::FChaosResultsManager::PullSyncPhysicsResults_External()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396421)

<a id="sym-1405249"></a>

## Chaos::FChaosResultsManager::PullAsyncPhysicsResults_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 74 · prototype

```
TArray<const FChaosInterpolationResults * > Chaos::FChaosResultsManager::PullAsyncPhysicsResults_External(const FReal ResultsTime)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396426)

<a id="sym-1405250"></a>

## Chaos::FChaosResultsManager::RemoveProxy_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 76 · prototype

```
void Chaos::FChaosResultsManager::RemoveProxy_External(FSingleParticlePhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396431)

<a id="sym-1405251"></a>

## Chaos::FChaosResultsManager::PopPullData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 82 · prototype

```
FPullPhysicsData * Chaos::FChaosResultsManager::PopPullData_External(int32 ChannelIdx)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396432)

<a id="sym-1405252"></a>

## Chaos::FChaosResultsManager::FreePullData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 83 · prototype

```
void Chaos::FChaosResultsManager::FreePullData_External(FPullPhysicsData * PullData,int32 ChannelIdx)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396433)

<a id="sym-1405253"></a>

## Chaos::FChaosResultsManager::FPullDataQueueInfo::FPullDataQueueInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 92 · function

```
Chaos::FChaosResultsManager::FPullDataQueueInfo::FPullDataQueueInfo(FPullPhysicsData * Data,int32 NumActiveChannels)
```

AST · строки 92–107

```
93 Инициализирует — : PullData(Data)
95 Цикл — for(int32 Idx = 0; Idx < NumActiveChannels; ++Idx)
97   Записывает в bHasPopped[Idx] значение false
98   Записывает в bPendingFree[Idx] значение false
102 Цикл — for (int32 Idx = NumActiveChannels; Idx < MaxNumChannels; ++Idx)
104   Записывает в bHasPopped[Idx] значение true
105   Записывает в bPendingFree[Idx] значение true
```

<a id="sym-1405254"></a>

## Chaos::FChaosResultsManager::FPullDataQueueInfo::FPullDataQueueInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 109 · prototype

```
Chaos::FChaosResultsManager::FPullDataQueueInfo::FPullDataQueueInfo(FPullDataQueueInfo & Other)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405255"></a>

## Chaos::FChaosResultsManager::FPullDataQueueInfo::FPullDataQueueInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChaosResultsManager.h, строка 110 · prototype

```
Chaos::FChaosResultsManager::FPullDataQueueInfo::FPullDataQueueInfo(FPullDataQueueInfo && Other)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405256"></a>

## Chaos::Private::TChaosChunkedArray::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ChunkedArray.h, строка 16 · function

```
void Chaos::Private::TChaosChunkedArray::Reset()
```

Выполняет присваивание this->NumElements из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в this->NumElements значение 0
```

<a id="sym-1405257"></a>

## Chaos::TConstContainerItemHandle::TConstContainerItemHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 27 · function

```
Chaos::TConstContainerItemHandle::TConstContainerItemHandle()
```

AST · строки 27–31

```
28 Инициализирует — : Container(nullptr) , Index(INDEX_NONE)
30 Пустое тело функции.
```

<a id="sym-1405258"></a>

## Chaos::TConstContainerItemHandle::TConstContainerItemHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 33 · function

```
Chaos::TConstContainerItemHandle::TConstContainerItemHandle(const T_CONTAINER & InContainer,int InIndex)
```

AST · строки 33–37

```
34 Инициализирует — : Container(&InContainer) , Index(InIndex)
36 Пустое тело функции.
```

<a id="sym-1405259"></a>

## Chaos::TConstContainerItemHandle::TryGet

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 39 · function

```
const FItem * Chaos::TConstContainerItemHandle::TryGet() const
```

AST · строки 39–46

```
41 Если (Container != nullptr)
43   Возвращает Container->TryGetItem(Index)
45 Возвращает nullptr
```

<a id="sym-1405260"></a>

## Chaos::TConstContainerItemHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 48 · function

```
const FItem & Chaos::TConstContainerItemHandle::Get() const
```

Границы Ctags · строки 48–52

```
50 Вызывает check(Container != nullptr)
51 Возвращает Container->GetItem(Index)
```

<a id="sym-1405261"></a>

## Chaos::TConstContainerItemHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 54 · function

```
const FItem * Chaos::TConstContainerItemHandle::operator ->() const
```

AST · строки 54–57

```
56 Возвращает &Get()
```

<a id="sym-1405262"></a>

## Chaos::TConstContainerItemHandle::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 59 · function

```
const FItem & Chaos::TConstContainerItemHandle::operator *() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–62

```
61 Возвращает Get()
```

<a id="sym-1405263"></a>

## Chaos::TConstContainerItemHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 64 · function

```
bool Chaos::TConstContainerItemHandle::IsValid() const
```

AST · строки 64–67

```
66 Возвращает (Container != nullptr) && Container->IsValid(Index)
```

<a id="sym-1405264"></a>

## Chaos::TConstContainerItemHandle::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 69 · function

```
void Chaos::TConstContainerItemHandle::Reset()
```

AST · строки 69–73

```
71 Записывает в Container значение nullptr
72 Записывает в Index значение INDEX_NONE
```

<a id="sym-1405265"></a>

## Chaos::TConstContainerItemHandle::GetContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 75 · function

```
const FContainer * Chaos::TConstContainerItemHandle::GetContainer() const
```

AST · строки 75–78

```
77 Возвращает Container
```

<a id="sym-1405266"></a>

## Chaos::TConstContainerItemHandle::GetIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 80 · function

```
int Chaos::TConstContainerItemHandle::GetIndex() const
```

AST · строки 80–83

```
82 Возвращает Index
```

<a id="sym-1405267"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 85 · function

```
bool Chaos::operator ==(const FHandle & L,const FHandle & R)
```

AST · строки 85–88

```
87 Возвращает (L.GetContainer() == R.GetContainer()) && (L.GetIndex() == R.GetIndex())
```

<a id="sym-1405268"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 90 · function

```
bool Chaos::operator !=(const FHandle & L,const FHandle & R)
```

AST · строки 90–93

```
92 Возвращает !(L == R)
```

<a id="sym-1405269"></a>

## Chaos::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 95 · function

```
bool Chaos::operator <(const FHandle & L,const FHandle & R)
```

AST · строки 95–100

```
97 Вызывает check(L.IsValid())
98 Вызывает check(R.IsValid())
99 Возвращает L.GetIndex() < R.GetIndex()
```

<a id="sym-1405270"></a>

## Chaos::TContainerItemHandle::TContainerItemHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 119 · function

```
Chaos::TContainerItemHandle::TContainerItemHandle()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1405271"></a>

## Chaos::TContainerItemHandle::TContainerItemHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 123 · function

```
Chaos::TContainerItemHandle::TContainerItemHandle(T_CONTAINER & InContainer,int InIndex)
```

AST · строки 123–126

```
124 Инициализирует — : Base(InContainer, InIndex)
125 Пустое тело функции.
```

<a id="sym-1405272"></a>

## Chaos::TContainerItemHandle::operator const TConstContainerItemHandle<T_CONTAINER,T_ITEM>&

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 129 · function

```
Chaos::TContainerItemHandle::operator const TConstContainerItemHandle<T_CONTAINER,T_ITEM>&() const
```

Границы Ctags · строки 129–132

```
131 Возвращает *reinterpret_cast<const TConstContainerItemHandle<T_CONTAINER, T_ITEM>*>(this)
```

<a id="sym-1405273"></a>

## Chaos::TContainerItemHandle::TryGet

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 134 · function

```
FItem * Chaos::TContainerItemHandle::TryGet() const
```

AST · строки 134–137

```
136 Возвращает const_cast<FItem*>(Base::TryGet())
```

<a id="sym-1405274"></a>

## Chaos::TContainerItemHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 139 · function

```
FItem & Chaos::TContainerItemHandle::Get() const
```

Границы Ctags · строки 139–142

```
141 Возвращает const_cast<FItem&>(Base::Get())
```

<a id="sym-1405275"></a>

## Chaos::TContainerItemHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 144 · function

```
FItem * Chaos::TContainerItemHandle::operator ->() const
```

AST · строки 144–147

```
146 Возвращает &const_cast<FItem&>(Base::Get())
```

<a id="sym-1405276"></a>

## Chaos::TContainerItemHandle::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 149 · function

```
FItem & Chaos::TContainerItemHandle::operator *() const
```

Границы Ctags · строки 149–152

```
151 Возвращает const_cast<FItem&>(Base::Get())
```

<a id="sym-1405277"></a>

## Chaos::TContainerItemHandle::GetContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 158 · function

```
FContainer * Chaos::TContainerItemHandle::GetContainer() const
```

AST · строки 158–161

```
160 Возвращает const_cast<FContainer*>(Base::GetContainer())
```

<a id="sym-1405278"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 165 · function

```
bool Chaos::operator ==(const FHandle & L,const FHandle & R)
```

AST · строки 165–168

```
167 Возвращает (L.GetContainer() == R.GetContainer()) && (L.GetIndex() == R.GetIndex())
```

<a id="sym-1405279"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 170 · function

```
bool Chaos::operator !=(const FHandle & L,const FHandle & R)
```

AST · строки 170–173

```
172 Возвращает !(L == R)
```

<a id="sym-1405280"></a>

## Chaos::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ContainerItemHandle.h, строка 175 · function

```
bool Chaos::operator <(const FHandle & L,const FHandle & R)
```

AST · строки 175–180

```
177 Вызывает check(L.IsValid())
178 Вызывает check(R.IsValid())
179 Возвращает L.GetIndex() < R.GetIndex()
```

<a id="sym-1405281"></a>

## Chaos::FDebugSubstep::FDebugSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 28 · prototype

```
Chaos::FDebugSubstep::FDebugSubstep()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396435)

<a id="sym-1405282"></a>

## Chaos::FDebugSubstep::~FDebugSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 29 · prototype

```
Chaos::FDebugSubstep::~FDebugSubstep()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396436)

<a id="sym-1405283"></a>

## Chaos::FDebugSubstep::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 32 · function

```
bool Chaos::FDebugSubstep::IsEnabled() const
```

AST · строки 32–32

```
32 Возвращает bIsEnabled
```

<a id="sym-1405284"></a>

## Chaos::FDebugSubstep::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 40 · function

```
void Chaos::FDebugSubstep::Add(const TCHAR * Label=nullptr) const
```

Передаёт управление Add с аргументами false, Label. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает Add(false, Label)
```

<a id="sym-1405285"></a>

## Chaos::FDebugSubstep::Enable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 43 · prototype

```
void Chaos::FDebugSubstep::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396441)

Комментарий исходника

```
Enable/disable substep pause points.
```

<a id="sym-1405286"></a>

## Chaos::FDebugSubstep::ProgressToSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 46 · prototype

```
void Chaos::FDebugSubstep::ProgressToSubstep()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396442)

Комментарий исходника

```
Allow progress to the next substep (only works once this object is enabled).
```

<a id="sym-1405287"></a>

## Chaos::FDebugSubstep::ProgressToStep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 49 · prototype

```
void Chaos::FDebugSubstep::ProgressToStep()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396443)

Комментарий исходника

```
Allow progress to the next step (only works once this object is enabled).
```

<a id="sym-1405288"></a>

## Chaos::FDebugSubstep::FDebugSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 52 · prototype

```
Chaos::FDebugSubstep::FDebugSubstep(const FDebugSubstep &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405289"></a>

## Chaos::FDebugSubstep::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 53 · prototype

```
FDebugSubstep & Chaos::FDebugSubstep::operator =(const FDebugSubstep &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1405290"></a>

## Chaos::FDebugSubstep::Initialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 56 · prototype

```
void Chaos::FDebugSubstep::Initialize()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396437)

Комментарий исходника

```
Initialize sync events.
```

<a id="sym-1405291"></a>

## Chaos::FDebugSubstep::Release

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 59 · prototype

```
void Chaos::FDebugSubstep::Release()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396438)

Комментарий исходника

```
Shutdown and release sync events. Once released the debug thread cannot be restarted unless Initialize is called first.
```

<a id="sym-1405292"></a>

## Chaos::FDebugSubstep::IsInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 62 · function

```
bool Chaos::FDebugSubstep::IsInitialized() const
```

AST · строки 62–62

```
62 Возвращает !!ProgressEvent && !!SubstepEvent
```

<a id="sym-1405293"></a>

## Chaos::FDebugSubstep::Shutdown

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 69 · prototype

```
void Chaos::FDebugSubstep::Shutdown()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396439)

Комментарий исходника

```
Disable and wait for the completion of the debug thread.
Not thread safe. Must be called from within the physics thread or with the physics thread locked.
Once shutdown, the debug thread can still be restarted when SyncAdvance is called.
```

<a id="sym-1405294"></a>

## Chaos::FDebugSubstep::AssumeThisThread

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 72 · prototype

```
void Chaos::FDebugSubstep::AssumeThisThread()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396440)

Комментарий исходника

```
Set the id of the thread the debug substepping will be running in.
```

<a id="sym-1405295"></a>

## Chaos::FDebugSubstep::SyncAdvance

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 80 · prototype

```
bool Chaos::FDebugSubstep::SyncAdvance(bool bIsSolverEnabled)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396444)

Комментарий исходника

```
Control substepping progress.
Start substepping, wait until the next substep is reached, or return straightaway if debugging is disabled.
@param bIsSolverEnabled The state of the solver. The substepping will stop when the solver is disabled and delay starting again until re-enabled.
@return Whether the debug thread needs running.
```

<a id="sym-1405296"></a>

## Chaos::FDebugSubstep::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 87 · prototype

```
void Chaos::FDebugSubstep::Add(bool bInStep,const TCHAR * Label) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396445)

Комментарий исходника

```
Add a new step or substep.
@param bInStep Add a step instead of a substep when this is true (for internal use only in the solver debug thread loop).
@param Label The reference (if any) that will be used in verbose logs when this point is reached, or nullptr otherwise.
```

<a id="sym-1405297"></a>

## Chaos::FDebugSubstep::Start

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 90 · prototype

```
void Chaos::FDebugSubstep::Start()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396446)

Комментарий исходника

```
Set sync events to start the substepping process.
```

<a id="sym-1405298"></a>

## Chaos::FDebugSubstep::Stop

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 93 · prototype

```
void Chaos::FDebugSubstep::Stop()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396447)

Комментарий исходника

```
Trigger/wait for sync events to stop the substepping process.
```

<a id="sym-1405299"></a>

## Chaos::FDebugSubstep::Substep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 96 · prototype

```
void Chaos::FDebugSubstep::Substep(bool bShouldStep)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396448)

Комментарий исходника

```
Trigger/wait for sync events to step/substep.
```

<a id="sym-1405300"></a>

## Chaos::FDebugSubstep::FDebugSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 123 · function

```
Chaos::FDebugSubstep::FDebugSubstep()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1405301"></a>

## Chaos::FDebugSubstep::~FDebugSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 124 · prototype

```
Chaos::FDebugSubstep::~FDebugSubstep()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396436)

<a id="sym-1405302"></a>

## Chaos::FDebugSubstep::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 126 · function

```
bool Chaos::FDebugSubstep::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-1405303"></a>

## Chaos::FDebugSubstep::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 128 · function

```
void Chaos::FDebugSubstep::Add(const TCHAR * =nullptr)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1405304"></a>

## Chaos::FDebugSubstep::Enable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 130 · function

```
void Chaos::FDebugSubstep::Enable(bool)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1405305"></a>

## Chaos::FDebugSubstep::ProgressToSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 132 · function

```
void Chaos::FDebugSubstep::ProgressToSubstep()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1405306"></a>

## Chaos::FDebugSubstep::ProgressToStep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 133 · function

```
void Chaos::FDebugSubstep::ProgressToStep()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1405307"></a>

## Chaos::FDebugSubstep::FDebugSubstep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 136 · prototype

```
Chaos::FDebugSubstep::FDebugSubstep(const FDebugSubstep &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405308"></a>

## Chaos::FDebugSubstep::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/DebugSubstep.h, строка 137 · prototype

```
FDebugSubstep & Chaos::FDebugSubstep::operator =(const FDebugSubstep &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1405309"></a>

## Chaos::Private::THashMappedArrayTraits::GetIDHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 17 · function

```
uint32 Chaos::Private::THashMappedArrayTraits::GetIDHash(const FIDType & ID)
```

Возвращает результат MurmurFinalize32 с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MurmurFinalize32(ID)
```

<a id="sym-1405310"></a>

## Chaos::Private::THashMappedArrayTraits::GetElementID

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 22 · function

```
FIDType Chaos::Private::THashMappedArrayTraits::GetElementID(const FElementType & Element)
```

Возвращает результат FIDType с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FIDType(Element)
```

<a id="sym-1405311"></a>

## Chaos::Private::THashMappedArray::THashMappedArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 59 · function

```
Chaos::Private::THashMappedArray::THashMappedArray(const int32 InHashSize)
```

AST · строки 59–62

```
60 Инициализирует — : HashTable(InHashSize)
61 Пустое тело функции.
```

<a id="sym-1405312"></a>

## Chaos::Private::THashMappedArray::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 65 · function

```
void Chaos::Private::THashMappedArray::Reset(const int32 InReserveElements)
```

AST · строки 65–78

```
67 Вызывает check(InReserveElements >= 0)
69 Вызывает HashTable.Clear()
72 Если ((uint32)InReserveElements > HashTable.GetIndexSize())
74   Вызывает HashTable.Resize(InReserveElements)
77 Вызывает Elements.Reset(InReserveElements)
```

<a id="sym-1405313"></a>

## Chaos::Private::THashMappedArray::TryAdd

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 82 · function

```
bool Chaos::Private::THashMappedArray::TryAdd(const FIDType ID,const FElementType & Element)
```

AST · строки 82–90

```
84 Если (Find(ID) == nullptr)
86   Вызывает Add(ID, Element)
87   Возвращает true
89 Возвращает false
```

<a id="sym-1405314"></a>

## Chaos::Private::THashMappedArray::TryEmplace

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 95 · function

```
bool Chaos::Private::THashMappedArray::TryEmplace(const FIDType ID,ArgsType &&...Args)
```

AST · строки 95–103

```
97 Если (Find(ID) == nullptr)
99   Вызывает Emplace(ID, Forward<ArgsType>(Args)...)
100   Возвращает true
102 Возвращает false
```

<a id="sym-1405315"></a>

## Chaos::Private::THashMappedArray::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 108 · function

```
FElementType & Chaos::Private::THashMappedArray::Add(const FIDType ID,const FElementType & Element)
```

Границы Ctags · строки 108–118

```
110 Вызывает checkSlow(Find(ID) == nullptr)
112 Объявляет — const int32 Index = Elements.Add(Element);
113 Объявляет — const FHashType Key = FTraits::GetIDHash(ID);
115 Вызывает HashTable.Add(Key, Index)
117 Возвращает Elements[Index]
```

<a id="sym-1405316"></a>

## Chaos::Private::THashMappedArray::Emplace

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 126 · function

```
FElementType & Chaos::Private::THashMappedArray::Emplace(const FIDType ID,ArgsType &&...Args)
```

Границы Ctags · строки 126–136

```
128 Вызывает checkSlow(Find(ID) == nullptr)
130 Объявляет — const int32 Index = Elements.Emplace(Forward<ArgsType>(Args)...);
131 Объявляет — const FHashType Key = FTraits::GetIDHash(ID);
133 Вызывает HashTable.Add(Key, Index)
135 Возвращает Elements[Index]
```

<a id="sym-1405317"></a>

## Chaos::Private::THashMappedArray::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 138 · function

```
void Chaos::Private::THashMappedArray::Remove(const FIDType ID)
```

AST · строки 138–177

```
140 Объявляет — const FHashType Key = FTraits::GetIDHash(ID);
141 Цикл — for (uint32 Index = HashTable.First(Key); HashTable.IsValid(Index); Index = HashTable.Next(Index))
143   Если (FTraits::GetElementID(Elements[Index]) == ID)
145     Объявляет — const uint32 LastElemIndex = Elements.Num() - 1;
148     Вызывает HashTable.Remove(Key, Index)
152     Если (Index == LastElemIndex)
154       Вызывает Elements.RemoveAt(Index)
159     Иначе
161       Объявляет — const FIDType LastElemID = FTraits::GetElementID(Elements[LastElemIndex]);
162       Объявляет — const FHashType LastElemKey = FTraits::GetIDHash(LastElemID);
165       Вызывает HashTable.Remove(LastElemKey, LastElemIndex)
168       Вызывает Elements.RemoveAtSwap(Index)
171       Вызывает HashTable.Add(LastElemKey, Index)
174     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1405318"></a>

## Chaos::Private::THashMappedArray::Find

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 180 · function

```
const FElementType * Chaos::Private::THashMappedArray::Find(const FIDType ID) const
```

AST · строки 180–183

```
182 Возвращает const_cast<FType*>(this)->Find(ID)
```

<a id="sym-1405319"></a>

## Chaos::Private::THashMappedArray::Find

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 186 · function

```
FElementType * Chaos::Private::THashMappedArray::Find(const FIDType ID)
```

AST · строки 186–197

```
188 Объявляет — const FHashType Key = FTraits::GetIDHash(ID);
189 Цикл — for (uint32 Index = HashTable.First(Key); HashTable.IsValid(Index); Index = HashTable.Next(Index))
191   Если (FTraits::GetElementID(Elements[Index]) == ID)
193     Возвращает &Elements[Index]
196 Возвращает nullptr
```

<a id="sym-1405320"></a>

## Chaos::Private::THashMappedArray::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 200 · function

```
int32 Chaos::Private::THashMappedArray::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Elements.Num()
```

<a id="sym-1405321"></a>

## Chaos::Private::THashMappedArray::At

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 206 · function

```
FElementType & Chaos::Private::THashMappedArray::At(const int32 ElementIndex)
```

Возвращает результат индексирования Elements значением ElementIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 206–209

```
208 Возвращает Elements[ElementIndex]
```

<a id="sym-1405322"></a>

## Chaos::Private::THashMappedArray::At

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 212 · function

```
const FElementType & Chaos::Private::THashMappedArray::At(const int32 ElementIndex) const
```

Возвращает результат индексирования Elements значением ElementIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 212–215

```
214 Возвращает Elements[ElementIndex]
```

<a id="sym-1405323"></a>

## Chaos::Private::THashMappedArray::ExtractElements

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/HashMappedArray.h, строка 218 · function

```
TArray<FElementType> Chaos::Private::THashMappedArray::ExtractElements()
```

AST · строки 218–222

```
220 Вызывает HashTable.Clear()
221 Возвращает MoveTemp(Elements)
```

<a id="sym-1405324"></a>

## Chaos::IBufferResource::~IBufferResource

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 22 · prototype

```
Chaos::IBufferResource::~IBufferResource()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405325"></a>

## Chaos::IBufferResource::GetBufferMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 24 · prototype

```
EMultiBufferMode Chaos::IBufferResource::GetBufferMode()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405326"></a>

## Chaos::IBufferResource::AccessProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 25 · prototype

```
ResourceType * Chaos::IBufferResource::AccessProducerBuffer()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405327"></a>

## Chaos::IBufferResource::GetConsumerBufferMutable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 28 · prototype

```
ResourceType * Chaos::IBufferResource::GetConsumerBufferMutable()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405328"></a>

## Chaos::IBufferResource::GetProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 30 · prototype

```
const ResourceType * Chaos::IBufferResource::GetProducerBuffer() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405329"></a>

## Chaos::IBufferResource::GetConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 31 · prototype

```
const ResourceType * Chaos::IBufferResource::GetConsumerBuffer() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405330"></a>

## Chaos::IBufferResource::FlipProducer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 32 · prototype

```
void Chaos::IBufferResource::FlipProducer()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405331"></a>

## Chaos::FSingleBuffer::FSingleBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 44 · function

```
Chaos::FSingleBuffer::FSingleBuffer()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1405332"></a>

## Chaos::FSingleBuffer::~FSingleBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 45 · prototype

```
Chaos::FSingleBuffer::~FSingleBuffer()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405333"></a>

## Chaos::FSingleBuffer::GetBufferMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 47 · function

```
EMultiBufferMode Chaos::FSingleBuffer::GetBufferMode()
```

AST · строки 47–47

```
47 Возвращает EMultiBufferMode::Single
```

<a id="sym-1405334"></a>

## Chaos::FSingleBuffer::AccessProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 48 · function

```
ResourceType * Chaos::FSingleBuffer::AccessProducerBuffer()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 48–48

```
48 Возвращает &Data
```

<a id="sym-1405335"></a>

## Chaos::FSingleBuffer::GetConsumerBufferMutable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 49 · function

```
ResourceType * Chaos::FSingleBuffer::GetConsumerBufferMutable()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 49–49

```
49 Возвращает &Data
```

<a id="sym-1405336"></a>

## Chaos::FSingleBuffer::GetProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 50 · function

```
const ResourceType * Chaos::FSingleBuffer::GetProducerBuffer() const
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 50–50

```
50 Возвращает &Data
```

<a id="sym-1405337"></a>

## Chaos::FSingleBuffer::GetConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 51 · function

```
const ResourceType * Chaos::FSingleBuffer::GetConsumerBuffer() const
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 51–51

```
51 Возвращает &Data
```

<a id="sym-1405338"></a>

## Chaos::FSingleBuffer::FlipProducer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 53 · function

```
void Chaos::FSingleBuffer::FlipProducer()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1405339"></a>

## Chaos::FDoubleBuffer::FDoubleBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 68 · function

```
Chaos::FDoubleBuffer::FDoubleBuffer()
```

AST · строки 68–71

```
69 Инициализирует — : Data_Producer(&Data1) , Data_Consumer(&Data2)
71 Пустое тело функции.
```

<a id="sym-1405340"></a>

## Chaos::FDoubleBuffer::~FDoubleBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 72 · prototype

```
Chaos::FDoubleBuffer::~FDoubleBuffer()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405341"></a>

## Chaos::FDoubleBuffer::GetBufferMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 74 · function

```
EMultiBufferMode Chaos::FDoubleBuffer::GetBufferMode()
```

AST · строки 74–74

```
74 Возвращает EMultiBufferMode::Double
```

<a id="sym-1405342"></a>

## Chaos::FDoubleBuffer::AccessProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 75 · function

```
ResourceType * Chaos::FDoubleBuffer::AccessProducerBuffer()
```

AST · строки 75–75

```
75 Возвращает Data_Producer
```

<a id="sym-1405343"></a>

## Chaos::FDoubleBuffer::GetConsumerBufferMutable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 76 · function

```
ResourceType * Chaos::FDoubleBuffer::GetConsumerBufferMutable()
```

AST · строки 76–76

```
76 Возвращает Data_Consumer
```

<a id="sym-1405344"></a>

## Chaos::FDoubleBuffer::GetProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 77 · function

```
const ResourceType * Chaos::FDoubleBuffer::GetProducerBuffer() const
```

AST · строки 77–77

```
77 Возвращает Data_Producer
```

<a id="sym-1405345"></a>

## Chaos::FDoubleBuffer::GetConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 78 · function

```
const ResourceType * Chaos::FDoubleBuffer::GetConsumerBuffer() const
```

AST · строки 78–78

```
78 Возвращает Data_Consumer
```

<a id="sym-1405346"></a>

## Chaos::FDoubleBuffer::FlipProducer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 80 · function

```
void Chaos::FDoubleBuffer::FlipProducer()
```

AST · строки 80–92

```
82 Если (Data_Producer == &Data1)
84   Записывает в Data_Producer значение &Data2
85   Записывает в Data_Consumer значение &Data1
87 Иначе
89   Записывает в Data_Producer значение &Data1
90   Записывает в Data_Consumer значение &Data2
```

<a id="sym-1405347"></a>

## Chaos::FTripleBuffer::FTripleBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 110 · function

```
Chaos::FTripleBuffer::FTripleBuffer()
```

AST · строки 110–114

```
111 Инициализирует — : WriteIndex(1) , ReadIndex(0)
113 Пустое тело функции.
```

<a id="sym-1405348"></a>

## Chaos::FTripleBuffer::~FTripleBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 115 · prototype

```
Chaos::FTripleBuffer::~FTripleBuffer()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405349"></a>

## Chaos::FTripleBuffer::GetBufferMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 117 · function

```
EMultiBufferMode Chaos::FTripleBuffer::GetBufferMode()
```

AST · строки 117–117

```
117 Возвращает EMultiBufferMode::Triple
```

<a id="sym-1405350"></a>

## Chaos::FTripleBuffer::AccessProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 118 · function

```
ResourceType * Chaos::FTripleBuffer::AccessProducerBuffer()
```

AST · строки 118–118

```
118 Возвращает &Data[GetWriteIndex()]
```

<a id="sym-1405351"></a>

## Chaos::FTripleBuffer::GetConsumerBufferMutable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 119 · function

```
ResourceType * Chaos::FTripleBuffer::GetConsumerBufferMutable()
```

AST · строки 119–119

```
119 Возвращает &Data[GetReadIndex()]
```

<a id="sym-1405352"></a>

## Chaos::FTripleBuffer::GetProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 121 · function

```
const ResourceType * Chaos::FTripleBuffer::GetProducerBuffer() const
```

AST · строки 121–121

```
121 Возвращает &Data[GetWriteIndex()]
```

<a id="sym-1405353"></a>

## Chaos::FTripleBuffer::GetConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 122 · function

```
const ResourceType * Chaos::FTripleBuffer::GetConsumerBuffer() const
```

AST · строки 122–122

```
122 Возвращает &Data[GetReadIndex()]
```

<a id="sym-1405354"></a>

## Chaos::FTripleBuffer::FlipProducer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 124 · function

```
void Chaos::FTripleBuffer::FlipProducer()
```

AST · строки 124–134

```
126 Объявляет — int32 CurrentReadIdx = GetReadIndex();
127 Объявляет — int32 CurrentWriteIdx = GetWriteIndex();
128 Объявляет — int32 FreeIdx = 3 - (CurrentReadIdx + CurrentWriteIdx);
130 Вызывает ReadIndex.Store(CurrentWriteIdx)
131 Вызывает WriteIndex.Store(FreeIdx)
133 Вызывает checkSlow(GetReadIndex() != GetWriteIndex())
```

<a id="sym-1405355"></a>

## Chaos::FTripleBuffer::GetWriteIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 137 · function

```
int32 Chaos::FTripleBuffer::GetWriteIndex() const
```

Возвращает результат WriteIndex.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает WriteIndex.Load()
```

<a id="sym-1405356"></a>

## Chaos::FTripleBuffer::GetReadIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 138 · function

```
int32 Chaos::FTripleBuffer::GetReadIndex() const
```

Возвращает результат ReadIndex.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает ReadIndex.Load()
```

<a id="sym-1405357"></a>

## Chaos::FGuardedTripleBuffer::FGuardedTripleBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 200 · function

```
Chaos::FGuardedTripleBuffer::FGuardedTripleBuffer()
```

AST · строки 200–204

```
201 Инициализирует — : ProducerThreadBuffer(&Buffers[0]) , ConsumerThreadBuffer(&Buffers[1]) , Interchange(&Buffers[2])
204 Пустое тело функции.
```

<a id="sym-1405358"></a>

## Chaos::FGuardedTripleBuffer::GetBufferMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 206 · function

```
EMultiBufferMode Chaos::FGuardedTripleBuffer::GetBufferMode()
```

AST · строки 206–206

```
206 Возвращает EMultiBufferMode::Triple
```

<a id="sym-1405359"></a>

## Chaos::FGuardedTripleBuffer::AccessProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 215 · function

```
ResourceType * Chaos::FGuardedTripleBuffer::AccessProducerBuffer()
```

Возвращает результат ProducerThreadBuffer->Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает ProducerThreadBuffer->Value.Get()
```

<a id="sym-1405360"></a>

## Chaos::FGuardedTripleBuffer::GetConsumerBufferMutable

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 220 · function

```
ResourceType * Chaos::FGuardedTripleBuffer::GetConsumerBufferMutable()
```

AST · строки 220–224

```
222 Вызывает check(false)
223 Возвращает nullptr
```

<a id="sym-1405361"></a>

## Chaos::FGuardedTripleBuffer::GetProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 233 · function

```
const ResourceType * Chaos::FGuardedTripleBuffer::GetProducerBuffer() const
```

Возвращает результат ProducerThreadBuffer->Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает ProducerThreadBuffer->Value.Get()
```

<a id="sym-1405362"></a>

## Chaos::FGuardedTripleBuffer::GetConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 246 · function

```
const ResourceType * Chaos::FGuardedTripleBuffer::GetConsumerBuffer() const
```

AST · строки 246–257

```
248 Записывает в ConsumerThreadBuffer значение Interchange.Exchange(ConsumerThreadBuffer)
250 Если (!ConsumerThreadBuffer->bValid)
252   Возвращает nullptr
255 Записывает в ConsumerThreadBuffer->bValid значение false
256 Возвращает ConsumerThreadBuffer->Value.Get()
```

<a id="sym-1405363"></a>

## Chaos::FGuardedTripleBuffer::PeekConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 263 · function

```
const ResourceType * Chaos::FGuardedTripleBuffer::PeekConsumerBuffer() const
```

Возвращает результат ConsumerThreadBuffer->Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает ConsumerThreadBuffer->Value.Get()
```

<a id="sym-1405364"></a>

## Chaos::FGuardedTripleBuffer::FlipProducer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 273 · function

```
void Chaos::FGuardedTripleBuffer::FlipProducer()
```

AST · строки 273–278

```
275 Записывает в ProducerThreadBuffer->bValid значение true
276 Записывает в ProducerThreadBuffer значение Interchange.Exchange(ProducerThreadBuffer)
277 Записывает в ProducerThreadBuffer->bValid значение false
```

<a id="sym-1405365"></a>

## Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::ResourceTypeWrapper

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 283 · function

```
Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::ResourceTypeWrapper()
```

AST · строки 283–286

```
284 Инициализирует — : Value(new ResourceType()) , bValid(false)
286 Пустое тело функции.
```

<a id="sym-1405366"></a>

## Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::ResourceTypeWrapper

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 287 · prototype

```
Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::ResourceTypeWrapper(const ResourceTypeWrapper &)
```

Явное объявление · строки 287–287

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405367"></a>

## Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::ResourceTypeWrapper

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 288 · function

```
Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::ResourceTypeWrapper(ResourceTypeWrapper && Other)
```

AST · строки 288–291

```
289 Инициализирует — : Value(MoveTemp(Other.Value)) , bValid(MoveTemp(Other.bValid))
291 Пустое тело функции.
```

<a id="sym-1405368"></a>

## Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 293 · prototype

```
void Chaos::FGuardedTripleBuffer::ResourceTypeWrapper::operator =(const ResourceTypeWrapper & Other)
```

Явное объявление · строки 293–293

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1405369"></a>

## Chaos::FMultiBufferFactory::CreateBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/MultiBufferResource.h, строка 311 · function

```
TUniquePtr<IBufferResource<ResourceType>> Chaos::FMultiBufferFactory::CreateBuffer(const EMultiBufferMode BufferMode)
```

AST · строки 311–346

```
313 Выбор ветви — switch (BufferMode)
315   Ветка EMultiBufferMode::Single
317     Возвращает MakeUnique<FSingleBuffer<ResourceType>>()
319     Выходит из ближайшего цикла или switch — break;
321   Ветка EMultiBufferMode::Double
323     Возвращает MakeUnique<FDoubleBuffer<ResourceType>>()
325     Выходит из ближайшего цикла или switch — break;
327   Ветка EMultiBufferMode::Triple
329     Возвращает MakeUnique<FTripleBuffer<ResourceType>>()
331     Выходит из ближайшего цикла или switch — break;
333   Ветка EMultiBufferMode::TripleGuarded
335     Возвращает MakeUnique<FGuardedTripleBuffer<ResourceType>>()
337     Выходит из ближайшего цикла или switch — break;
339   Ветка default
340     Вызывает checkf(false, TEXT("FMultiBufferFactory Unexpected buffer mode"))
341     Выходит из ближайшего цикла или switch — break;
345 Возвращает nullptr
```

<a id="sym-1405370"></a>

## Chaos::PhysicsParallelForRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/Parallel.h, строка 9 · prototype

```
void Chaos::PhysicsParallelForRange(int32 InNum,TFunctionRef<void (int32,int32)> InCallable,const int32 MinBatchSize,bool bForceSingleThreaded=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396453)

<a id="sym-1405371"></a>

## Chaos::PhysicsParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/Parallel.h, строка 10 · prototype

```
void Chaos::PhysicsParallelFor(int32 InNum,TFunctionRef<void (int32)> InCallable,bool bForceSingleThreaded=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396451)

<a id="sym-1405372"></a>

## Chaos::InnerPhysicsParallelForRange

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/Parallel.h, строка 11 · prototype

```
void Chaos::InnerPhysicsParallelForRange(int32 InNum,TFunctionRef<void (int32,int32)> InCallable,const int32 MinBatchSize,bool bForceSingleThreaded=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396450)

<a id="sym-1405373"></a>

## Chaos::InnerPhysicsParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/Parallel.h, строка 12 · prototype

```
void Chaos::InnerPhysicsParallelFor(int32 InNum,TFunctionRef<void (int32)> InCallable,bool bForceSingleThreaded=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396449)

<a id="sym-1405374"></a>

## Chaos::PhysicsParallelForWithContext

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/Parallel.h, строка 13 · prototype

```
void Chaos::PhysicsParallelForWithContext(int32 InNum,TFunctionRef<int32 (int32,int32)> InContextCreator,TFunctionRef<void (int32,int32)> InCallable,bool bForceSingleThreaded=false)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396455)

<a id="sym-1405375"></a>

## Chaos::ShouldExecuteTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/Parallel.h, строка 21 · prototype

```
bool Chaos::ShouldExecuteTasks(int32 InInstanceNum)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396457)

Комментарий исходника

```
Helper to call from task execution logic.
Returns true if the tasks should be run, or if it is better to stay on a single thread and not spawn tasks.
@param InInstanceNum The total number of instance that should be spread through the tasks.  It will be compared to GlobalSmallBatchSize.
```

<a id="sym-1405376"></a>

## TPhysicsProxy::TPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 53 · function

```
TPhysicsProxy::TPhysicsProxy()
```

AST · строки 53–56

```
54 Инициализирует — : IPhysicsProxyBase(ConcreteType(), nullptr, MakeShared<TProxyTimeStamp>())
55 Пустое тело функции.
```

<a id="sym-1405377"></a>

## TPhysicsProxy::TPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 58 · function

```
TPhysicsProxy::TPhysicsProxy(UObject * InOwner)
```

AST · строки 58–61

```
59 Инициализирует — : IPhysicsProxyBase(ConcreteType(), InOwner, MakeShared<TProxyTimeStamp>())
60 Пустое тело функции.
```

<a id="sym-1405378"></a>

## TPhysicsProxy::~TPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 64 · prototype

```
TPhysicsProxy::~TPhysicsProxy()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405379"></a>

## TPhysicsProxy::IsSimulating

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 72 · function

```
bool TPhysicsProxy::IsSimulating() const
```

AST · строки 72–72

```
72 Возвращает static_cast<const Concrete*>(this)->IsSimulating()
```

<a id="sym-1405380"></a>

## TPhysicsProxy::UpdateKinematicBodiesCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 73 · function

```
void TPhysicsProxy::UpdateKinematicBodiesCallback(const FParticlesType & InParticles,const float InDt,const float InTime,FKinematicProxy & InKinematicProxy)
```

AST · строки 73–73

```
73 Вызывает static_cast<Concrete*>(this)->UpdateKinematicBodiesCallback(InParticles, InDt, InTime, InKinematicProxy)
```

<a id="sym-1405381"></a>

## TPhysicsProxy::StartFrameCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 74 · function

```
void TPhysicsProxy::StartFrameCallback(const float InDt,const float InTime)
```

AST · строки 74–74

```
74 Вызывает static_cast<Concrete*>(this)->StartFrameCallback(InDt, InTime)
```

<a id="sym-1405382"></a>

## TPhysicsProxy::EndFrameCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 75 · function

```
void TPhysicsProxy::EndFrameCallback(const float InDt)
```

AST · строки 75–75

```
75 Вызывает static_cast<Concrete*>(this)->EndFrameCallback(InDt)
```

<a id="sym-1405383"></a>

## TPhysicsProxy::CreateRigidBodyCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 76 · function

```
void TPhysicsProxy::CreateRigidBodyCallback(FParticlesType & InOutParticles)
```

AST · строки 76–76

```
76 Вызывает static_cast<Concrete*>(this)->CreateRigidBodyCallback(InOutParticles)
```

<a id="sym-1405384"></a>

## TPhysicsProxy::DisableCollisionsCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 77 · function

```
void TPhysicsProxy::DisableCollisionsCallback(TSet<TTuple<int32,int32>> & InPairs)
```

AST · строки 77–77

```
77 Вызывает static_cast<Concrete*>(this)->DisableCollisionsCallback(InPairs)
```

<a id="sym-1405385"></a>

## TPhysicsProxy::AddForceCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 78 · function

```
void TPhysicsProxy::AddForceCallback(FParticlesType & InParticles,const float InDt,const int32 InIndex)
```

AST · строки 78–78

```
78 Вызывает static_cast<Concrete*>(this)->AddForceCallback(InParticles, InDt, InIndex)
```

<a id="sym-1405386"></a>

## TPhysicsProxy::BindParticleCallbackMapping

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 81 · function

```
void TPhysicsProxy::BindParticleCallbackMapping(Chaos::TArrayCollectionArray<PhysicsProxyWrapper> & PhysicsProxyReverseMap,Chaos::TArrayCollectionArray<int32> & ParticleIDReverseMap)
```

AST · строки 81–81

```
81 Вызывает static_cast<Concrete*>(this)->BindParticleCallbackMapping(PhysicsProxyReverseMap, ParticleIDReverseMap)
```

<a id="sym-1405387"></a>

## TPhysicsProxy::ConcreteType

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 84 · function

```
EPhysicsProxyType TPhysicsProxy::ConcreteType()
```

Возвращает результат Concrete::ConcreteType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает Concrete::ConcreteType()
```

<a id="sym-1405388"></a>

## TPhysicsProxy::ClearAccumulatedData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 108 · function

```
void TPhysicsProxy::ClearAccumulatedData()
```

AST · строки 108–108

```
108 Вызывает static_cast<Concrete*>(this)->ClearAccumulatedData()
```

<a id="sym-1405389"></a>

## TPhysicsProxy::SyncBeforeDestroy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 116 · function

```
void TPhysicsProxy::SyncBeforeDestroy()
```

AST · строки 116–116

```
116 Вызывает static_cast<Concrete*>(this)->SyncBeforeDestroy()
```

<a id="sym-1405390"></a>

## TPhysicsProxy::OnRemoveFromScene

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 125 · function

```
void TPhysicsProxy::OnRemoveFromScene()
```

AST · строки 125–125

```
125 Вызывает static_cast<Concrete*>(this)->OnRemoveFromScene()
```

<a id="sym-1405391"></a>

## TPhysicsProxy::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 127 · function

```
bool TPhysicsProxy::IsDirty()
```

AST · строки 127–127

```
127 Возвращает static_cast<Concrete*>(this)->IsDirty()
```

<a id="sym-1405392"></a>

## TPhysicsProxy::GetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 129 · function

```
void * TPhysicsProxy::GetUserData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 129–129

```
129 Возвращает nullptr
```

<a id="sym-1405393"></a>

## TPhysicsProxy::GetTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 131 · function

```
Chaos::FRigidTransform3 TPhysicsProxy::GetTransform() const
```

Возвращает результат Chaos::FRigidTransform3 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает Chaos::FRigidTransform3()
```

<a id="sym-1405394"></a>

## TPhysicsProxy::GetSyncTimestampTyped

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxy.h, строка 133 · function

```
TProxyTimeStamp & TPhysicsProxy::GetSyncTimestampTyped()
```

Границы Ctags · строки 133–136

```
135 Возвращает GetSyncTimestampAs<TProxyTimeStamp>()
```

<a id="sym-1405395"></a>

## TTimestampProperty::Set

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 64 · function

```
void TTimestampProperty::Set(int32 InTimestamp,const TPropertyType & InValue)
```

AST · строки 64–68

```
66 Записывает в Value значение InValue
67 Записывает в Timestamp значение InTimestamp
```

<a id="sym-1405396"></a>

## IPhysicsProxyBase::IPhysicsProxyBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 100 · function

```
IPhysicsProxyBase::IPhysicsProxyBase(EPhysicsProxyType InType,UObject * InOwner,TSharedPtr<FProxyTimestampBase,ESPMode::ThreadSafe> InProxyTimeStamp)
```

AST · строки 100–106

```
101 Инициализирует — : Solver(nullptr) , Owner(InOwner) , DirtyIdx(INDEX_NONE) , Type(InType) , SyncTimestamp(InProxyTimeStamp)
106 Пустое тело функции.
```

<a id="sym-1405397"></a>

## IPhysicsProxyBase::GetOwner

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 108 · function

```
UObject * IPhysicsProxyBase::GetOwner() const
```

AST · строки 108–108

```
108 Возвращает Owner
```

<a id="sym-1405398"></a>

## IPhysicsProxyBase::GetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 111 · function

```
SOLVER_TYPE * IPhysicsProxyBase::GetSolver() const
```

AST · строки 111–111

```
111 Возвращает static_cast<SOLVER_TYPE*>(Solver)
```

<a id="sym-1405399"></a>

## IPhysicsProxyBase::GetSolverBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 113 · function

```
Chaos::FPhysicsSolverBase * IPhysicsProxyBase::GetSolverBase() const
```

AST · строки 113–113

```
113 Возвращает Solver
```

<a id="sym-1405400"></a>

## IPhysicsProxyBase::SetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 117 · function

```
void IPhysicsProxyBase::SetSolver(SOLVER_TYPE * InSolver)
```

Выполняет присваивание Solver из InSolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в Solver значение InSolver
```

<a id="sym-1405401"></a>

## IPhysicsProxyBase::GetType

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 119 · function

```
EPhysicsProxyType IPhysicsProxyBase::GetType() const
```

AST · строки 119–119

```
119 Возвращает Type
```

<a id="sym-1405402"></a>

## IPhysicsProxyBase::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 122 · function

```
void * IPhysicsProxyBase::GetHandleUnsafe() const
```

AST · строки 122–122

```
122 Вызывает check(false)
122 Возвращает nullptr
```

<a id="sym-1405403"></a>

## IPhysicsProxyBase::GetDirtyIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 124 · function

```
int32 IPhysicsProxyBase::GetDirtyIdx() const
```

AST · строки 124–124

```
124 Возвращает DirtyIdx
```

<a id="sym-1405404"></a>

## IPhysicsProxyBase::SetDirtyIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 125 · function

```
void IPhysicsProxyBase::SetDirtyIdx(const int32 Idx)
```

Выполняет присваивание DirtyIdx из Idx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в DirtyIdx значение Idx
```

<a id="sym-1405405"></a>

## IPhysicsProxyBase::ResetDirtyIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 126 · function

```
void IPhysicsProxyBase::ResetDirtyIdx()
```

Выполняет присваивание DirtyIdx из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в DirtyIdx значение INDEX_NONE
```

<a id="sym-1405406"></a>

## IPhysicsProxyBase::MarkDeleted

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 128 · function

```
void IPhysicsProxyBase::MarkDeleted()
```

Выполняет присваивание SyncTimestamp->bDeleted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в SyncTimestamp->bDeleted значение true
```

<a id="sym-1405407"></a>

## IPhysicsProxyBase::GetMarkedDeleted

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 129 · function

```
bool IPhysicsProxyBase::GetMarkedDeleted() const
```

AST · строки 129–129

```
129 Возвращает SyncTimestamp->bDeleted
```

<a id="sym-1405408"></a>

## IPhysicsProxyBase::GetSyncTimestamp

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 131 · function

```
TSharedPtr<FProxyTimestampBase,ESPMode::ThreadSafe> IPhysicsProxyBase::GetSyncTimestamp() const
```

AST · строки 131–131

```
131 Возвращает SyncTimestamp
```

<a id="sym-1405409"></a>

## IPhysicsProxyBase::IsInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 133 · function

```
bool IPhysicsProxyBase::IsInitialized() const
```

Результат определяет оператор != для левого операнда InitializedOnStep и правого операнда INDEX_NONE.

AST · строки 133–133

```
133 Возвращает InitializedOnStep != INDEX_NONE
```

<a id="sym-1405410"></a>

## IPhysicsProxyBase::SetInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 134 · function

```
void IPhysicsProxyBase::SetInitialized(const int32 InitializeStep)
```

AST · строки 134–143

```
137 Если (InitializedOnStep != InitializeStep && InitializedOnStep != INDEX_NONE)
139   Записывает в IgnoreDataOnStep_Internal значение InitializedOnStep
142 Записывает в InitializedOnStep значение InitializeStep
```

<a id="sym-1405411"></a>

## IPhysicsProxyBase::GetInitializedStep

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 144 · function

```
int32 IPhysicsProxyBase::GetInitializedStep() const
```

AST · строки 144–144

```
144 Возвращает InitializedOnStep
```

<a id="sym-1405412"></a>

## IPhysicsProxyBase::GetIgnoreDataOnStep_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 146 · function

```
int32 IPhysicsProxyBase::GetIgnoreDataOnStep_Internal() const
```

AST · строки 146–146

```
146 Возвращает IgnoreDataOnStep_Internal
```

<a id="sym-1405413"></a>

## IPhysicsProxyBase::GetParentProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 148 · function

```
IPhysicsProxyBase * IPhysicsProxyBase::GetParentProxy() const
```

AST · строки 148–148

```
148 Возвращает ParentProxy
```

<a id="sym-1405414"></a>

## IPhysicsProxyBase::SetParentProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 149 · function

```
void IPhysicsProxyBase::SetParentProxy(IPhysicsProxyBase * InProxy)
```

Выполняет присваивание ParentProxy из InProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в ParentProxy значение InProxy
```

<a id="sym-1405415"></a>

## IPhysicsProxyBase::GetRenderInterpErrorCorrectionDuration

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 153 · function

```
float IPhysicsProxyBase::GetRenderInterpErrorCorrectionDuration()
```

AST · строки 153–156

```
155 Возвращает RenderInterpolationCVars::RenderInterpErrorCorrectionDuration
```

<a id="sym-1405416"></a>

## IPhysicsProxyBase::GetRenderInterpMaximumErrorCorrectionBeforeSnapping

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 158 · function

```
float IPhysicsProxyBase::GetRenderInterpMaximumErrorCorrectionBeforeSnapping()
```

AST · строки 158–161

```
160 Возвращает RenderInterpolationCVars::RenderInterpMaximumErrorCorrectionBeforeSnapping
```

<a id="sym-1405417"></a>

## IPhysicsProxyBase::GetRenderInterpErrorVelocitySmoothingDuration

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 163 · function

```
float IPhysicsProxyBase::GetRenderInterpErrorVelocitySmoothingDuration()
```

AST · строки 163–166

```
165 Возвращает RenderInterpolationCVars::RenderInterpErrorVelocitySmoothingDuration
```

<a id="sym-1405418"></a>

## IPhysicsProxyBase::GetRenderInterpDebugDraw

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 168 · function

```
bool IPhysicsProxyBase::GetRenderInterpDebugDraw()
```

AST · строки 168–171

```
170 Возвращает RenderInterpolationCVars::bRenderInterpDebugDraw
```

<a id="sym-1405419"></a>

## IPhysicsProxyBase::GetRenderInterpErrorDirectionalDecayMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 173 · function

```
float IPhysicsProxyBase::GetRenderInterpErrorDirectionalDecayMultiplier()
```

AST · строки 173–176

```
175 Возвращает RenderInterpolationCVars::RenderInterpErrorDirectionalDecayMultiplier
```

<a id="sym-1405420"></a>

## IPhysicsProxyBase::~IPhysicsProxyBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 181 · prototype

```
IPhysicsProxyBase::~IPhysicsProxyBase()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399585)

Комментарий исходника

```
Ensures that derived classes can successfully call this destructor
but no one can delete using a IPhysicsProxyBase*
```

<a id="sym-1405421"></a>

## IPhysicsProxyBase::GetSyncTimestampAs

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 184 · function

```
TProxyTimeStamp & IPhysicsProxyBase::GetSyncTimestampAs()
```

Границы Ctags · строки 184–187

```
186 Возвращает static_cast<TProxyTimeStamp&>(*GetSyncTimestamp())
```

<a id="sym-1405422"></a>

## IPhysicsProxyBase::GetSolverSyncTimestamp_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 205 · prototype

```
int32 IPhysicsProxyBase::GetSolverSyncTimestamp_External() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399586)

<a id="sym-1405423"></a>

## FErrorInterpolationSettings::FErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 216 · function

```
FErrorInterpolationSettings::FErrorInterpolationSettings()
```

AST · строки 216–226

```
217 Инициализирует — : ErrorCorrectionDuration(0.3f) , MaximumErrorCorrectionBeforeSnapping(250.0f) , MaximumErrorCorrectionDesyncTimeBeforeSnapping(0.6f) , ErrorDirectionalDecayMultiplier(0.0f) , bApplyExponentialDecay(false) , ExponentialDecayLinearHalfLife(0.06f) , ExponentialDecayAngularHalfLife(0.06f) , MinimumLinearThreshold(0.1f) , MinimumAngularThreshold(0.001f)
226 Пустое тело функции.
```

<a id="sym-1405424"></a>

## FErrorInterpolationSettings::~FErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 227 · prototype

```
FErrorInterpolationSettings::~FErrorInterpolationSettings()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405425"></a>

## FProxyInterpolationBase::FProxyInterpolationBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 260 · function

```
FProxyInterpolationBase::FProxyInterpolationBase(const int32 PullDataInterpIdx=INDEX_NONE,const int32 InterpChannel=0)
```

AST · строки 260–263

```
261 Инициализирует — : PullDataInterpIdx_External(PullDataInterpIdx) , InterpChannel_External(InterpChannel)
263 Пустое тело функции.
```

<a id="sym-1405426"></a>

## FProxyInterpolationBase::~FProxyInterpolationBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 264 · prototype

```
FProxyInterpolationBase::~FProxyInterpolationBase()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405427"></a>

## FProxyInterpolationBase::GetPullDataInterpIdx_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 266 · function

```
int32 FProxyInterpolationBase::GetPullDataInterpIdx_External() const
```

AST · строки 266–266

```
266 Возвращает PullDataInterpIdx_External
```

<a id="sym-1405428"></a>

## FProxyInterpolationBase::SetPullDataInterpIdx_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 267 · function

```
void FProxyInterpolationBase::SetPullDataInterpIdx_External(const int32 Idx)
```

Выполняет присваивание PullDataInterpIdx_External из Idx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–267

```
267 Записывает в PullDataInterpIdx_External значение Idx
```

<a id="sym-1405429"></a>

## FProxyInterpolationBase::GetInterpChannel_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 269 · function

```
int32 FProxyInterpolationBase::GetInterpChannel_External() const
```

AST · строки 269–269

```
269 Возвращает InterpChannel_External
```

<a id="sym-1405430"></a>

## FProxyInterpolationBase::SetInterpChannel_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 270 · function

```
void FProxyInterpolationBase::SetInterpChannel_External(const int32 Channel)
```

Выполняет присваивание InterpChannel_External из Channel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–270

```
270 Записывает в InterpChannel_External значение Channel
```

<a id="sym-1405431"></a>

## FProxyInterpolationBase::GetInterpolationType

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 283 · function

```
const EProxyInterpolationType FProxyInterpolationBase::GetInterpolationType() const
```

AST · строки 283–283

```
283 Возвращает FProxyInterpolationBase::InterpolationType
```

<a id="sym-1405432"></a>

## FProxyInterpolationBase::IsErrorSmoothing

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 286 · function

```
const bool FProxyInterpolationBase::IsErrorSmoothing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 286–286

```
286 Возвращает false
```

<a id="sym-1405433"></a>

## FProxyInterpolationBase::GetErrorX

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 289 · function

```
const Chaos::FVec3 FProxyInterpolationBase::GetErrorX(const Chaos::FRealSingle Alpha) const
```

AST · строки 289–289

```
289 Возвращает Chaos::FVec3::ZeroVector
```

<a id="sym-1405434"></a>

## FProxyInterpolationBase::GetErrorR

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 292 · function

```
const FQuat FProxyInterpolationBase::GetErrorR(const Chaos::FRealSingle Alpha) const
```

AST · строки 292–292

```
292 Возвращает FQuat::Identity
```

<a id="sym-1405435"></a>

## FProxyInterpolationBase::AccumulateErrorXR

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 295 · function

```
void FProxyInterpolationBase::AccumulateErrorXR(const Chaos::FVec3 X,const FQuat R,const int32 CurrentSimTick,const int32 ErrorSmoothDuration)
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1405436"></a>

## FProxyInterpolationBase::UpdateError

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 298 · function

```
const bool FProxyInterpolationBase::UpdateError(const int32 CurrentSimTick,const Chaos::FReal AsyncFixedTimeStep)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 298–298

```
298 Возвращает false
```

<a id="sym-1405437"></a>

## FProxyInterpolationBase::DirectionalDecay

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 302 · function

```
const bool FProxyInterpolationBase::DirectionalDecay(Chaos::FVec3 Direction)
```

Возвращает результат DirectionalDecay с аргументами Direction, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает DirectionalDecay(Direction, 0.0f)
```

<a id="sym-1405438"></a>

## FProxyInterpolationBase::DirectionalDecay

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 306 · function

```
const bool FProxyInterpolationBase::DirectionalDecay(Chaos::FVec3 Direction,const float ErrorDirectionalDecayMultiplier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 306–306

```
306 Возвращает false
```

<a id="sym-1405439"></a>

## FProxyInterpolationBase::IsErrorVelocitySmoothing

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 309 · function

```
const bool FProxyInterpolationBase::IsErrorVelocitySmoothing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 309–309

```
309 Возвращает false
```

<a id="sym-1405440"></a>

## FProxyInterpolationBase::GetErrorVelocitySmoothingAlpha

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 312 · function

```
const Chaos::FRealSingle FProxyInterpolationBase::GetErrorVelocitySmoothingAlpha(const int32 ErrorVelocitySmoothDuration) const
```

AST · строки 312–312

```
312 Возвращает 0
```

<a id="sym-1405441"></a>

## FProxyInterpolationBase::GetErrorVelocitySmoothingX

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 315 · function

```
const Chaos::FVec3 FProxyInterpolationBase::GetErrorVelocitySmoothingX(const Chaos::FRealSingle Alpha) const
```

AST · строки 315–315

```
315 Возвращает Chaos::FVec3::ZeroVector
```

<a id="sym-1405442"></a>

## FProxyInterpolationBase::SetVelocitySmoothing

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 318 · function

```
void FProxyInterpolationBase::SetVelocitySmoothing(const Chaos::FVec3 CurrV,const Chaos::FVec3 CurrX,const int32 ErrorVelocitySmoothDuration)
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1405443"></a>

## FProxyInterpolationBase::GetErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 321 · function

```
FErrorInterpolationSettings * FProxyInterpolationBase::GetErrorInterpolationSettings()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 321–321

```
321 Возвращает nullptr
```

<a id="sym-1405444"></a>

## FProxyInterpolationBase::GetErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 324 · function

```
const FErrorInterpolationSettings * FProxyInterpolationBase::GetErrorInterpolationSettings() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 324–324

```
324 Возвращает nullptr
```

<a id="sym-1405445"></a>

## FProxyInterpolationBase::ResetErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 327 · function

```
void FProxyInterpolationBase::ResetErrorInterpolationSettings()
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1405446"></a>

## FProxyInterpolationError::FProxyInterpolationError

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 335 · function

```
FProxyInterpolationError::FProxyInterpolationError(const int32 PullDataInterpIdx=INDEX_NONE,const int32 InterpChannel=0)
```

AST · строки 335–336

```
335 Инициализирует — : Super(PullDataInterpIdx, InterpChannel)
336 Пустое тело функции.
```

<a id="sym-1405447"></a>

## FProxyInterpolationError::~FProxyInterpolationError

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 337 · prototype

```
FProxyInterpolationError::~FProxyInterpolationError()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405448"></a>

## FProxyInterpolationError::GetInterpolationType

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 340 · function

```
const EProxyInterpolationType FProxyInterpolationError::GetInterpolationType() const
```

AST · строки 340–340

```
340 Возвращает FProxyInterpolationError::InterpolationType
```

<a id="sym-1405449"></a>

## FProxyInterpolationError::IsErrorSmoothing

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 342 · prototype

```
const bool FProxyInterpolationError::IsErrorSmoothing() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399587)

<a id="sym-1405450"></a>

## FProxyInterpolationError::GetErrorX

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 344 · function

```
const Chaos::FVec3 FProxyInterpolationError::GetErrorX(const Chaos::FRealSingle Alpha) const
```

Возвращает результат FMath::Lerp с аргументами ErrorXPrev, ErrorX, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает FMath::Lerp(ErrorXPrev, ErrorX, Alpha)
```

<a id="sym-1405451"></a>

## FProxyInterpolationError::GetErrorR

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 346 · function

```
const FQuat FProxyInterpolationError::GetErrorR(const Chaos::FRealSingle Alpha) const
```

Возвращает результат FQuat::Slerp с аргументами ErrorRPrev, ErrorR, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает FQuat::Slerp(ErrorRPrev, ErrorR, Alpha)
```

<a id="sym-1405452"></a>

## FProxyInterpolationError::AccumulateErrorXR

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 348 · prototype

```
void FProxyInterpolationError::AccumulateErrorXR(const Chaos::FVec3 X,const FQuat R,const int32 CurrentSimTick,const int32 ErrorSmoothDuration)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399588)

<a id="sym-1405453"></a>

## FProxyInterpolationError::UpdateError

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 350 · prototype

```
const bool FProxyInterpolationError::UpdateError(const int32 CurrentSimTick,const Chaos::FReal AsyncFixedTimeStep)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399589)

<a id="sym-1405454"></a>

## FProxyInterpolationError::DirectionalDecay

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 352 · prototype

```
const bool FProxyInterpolationError::DirectionalDecay(Chaos::FVec3 Direction,float ErrorDirectionalDecayMultiplier)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399590)

<a id="sym-1405455"></a>

## FProxyInterpolationError::DecayError

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 355 · prototype

```
const bool FProxyInterpolationError::DecayError(const Chaos::FReal AsyncFixedTimeStep)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399591)

<a id="sym-1405456"></a>

## FProxyInterpolationError::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 357 · function

```
void FProxyInterpolationError::Reset()
```

AST · строки 357–366

```
359 Записывает в ErrorX значение Chaos::FVec3::ZeroVector
360 Записывает в ErrorXPrev значение Chaos::FVec3::ZeroVector
361 Записывает в ErrorR значение FQuat::Identity
362 Записывает в ErrorRPrev значение FQuat::Identity
363 Записывает в EndDecayTick значение 0
364 Записывает в LastSimTick значение 0
365 Записывает в SimTicks значение 0
```

<a id="sym-1405457"></a>

## FProxyInterpolationError::GetOrCreateErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 370 · function

```
FErrorInterpolationSettings & FProxyInterpolationError::GetOrCreateErrorInterpolationSettings()
```

Границы Ctags · строки 370–377

```
372 Если (!ErrorInterpolationSettings.IsValid())
374   Записывает в ErrorInterpolationSettings значение MakeUnique<FErrorInterpolationSettings>()
376 Возвращает *ErrorInterpolationSettings.Get()
```

<a id="sym-1405458"></a>

## FProxyInterpolationError::GetErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 380 · function

```
FErrorInterpolationSettings * FProxyInterpolationError::GetErrorInterpolationSettings()
```

Возвращает результат ErrorInterpolationSettings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает ErrorInterpolationSettings.Get()
```

<a id="sym-1405459"></a>

## FProxyInterpolationError::GetErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 385 · function

```
const FErrorInterpolationSettings * FProxyInterpolationError::GetErrorInterpolationSettings() const
```

Возвращает результат ErrorInterpolationSettings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает ErrorInterpolationSettings.Get()
```

<a id="sym-1405460"></a>

## FProxyInterpolationError::ResetErrorInterpolationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 390 · function

```
void FProxyInterpolationError::ResetErrorInterpolationSettings()
```

Передаёт управление ErrorInterpolationSettings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает ErrorInterpolationSettings.Reset()
```

<a id="sym-1405461"></a>

## FProxyInterpolationErrorVelocity::FProxyInterpolationErrorVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 414 · function

```
FProxyInterpolationErrorVelocity::FProxyInterpolationErrorVelocity(const int32 PullDataInterpIdx=INDEX_NONE,const int32 InterpChannel=0)
```

AST · строки 414–415

```
414 Инициализирует — : Super(PullDataInterpIdx, InterpChannel)
415 Пустое тело функции.
```

<a id="sym-1405462"></a>

## FProxyInterpolationErrorVelocity::~FProxyInterpolationErrorVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 416 · prototype

```
FProxyInterpolationErrorVelocity::~FProxyInterpolationErrorVelocity()
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405463"></a>

## FProxyInterpolationErrorVelocity::GetInterpolationType

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 419 · function

```
const EProxyInterpolationType FProxyInterpolationErrorVelocity::GetInterpolationType() const
```

AST · строки 419–419

```
419 Возвращает FProxyInterpolationErrorVelocity::InterpolationType
```

<a id="sym-1405464"></a>

## FProxyInterpolationErrorVelocity::IsErrorVelocitySmoothing

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 421 · function

```
const bool FProxyInterpolationErrorVelocity::IsErrorVelocitySmoothing() const
```

Результат определяет оператор > для левого операнда ErrorVelocitySmoothingCount и правого операнда 0.

AST · строки 421–421

```
421 Возвращает ErrorVelocitySmoothingCount > 0
```

<a id="sym-1405465"></a>

## FProxyInterpolationErrorVelocity::GetErrorVelocitySmoothingAlpha

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 422 · function

```
const Chaos::FRealSingle FProxyInterpolationErrorVelocity::GetErrorVelocitySmoothingAlpha(const int32 ErrorVelocitySmoothDuration) const
```

AST · строки 422–422

```
422 Возвращает Chaos::FRealSingle(ErrorVelocitySmoothingCount) / Chaos::FRealSingle(ErrorVelocitySmoothDuration)
```

<a id="sym-1405466"></a>

## FProxyInterpolationErrorVelocity::GetErrorVelocitySmoothingX

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 423 · function

```
const Chaos::FVec3 FProxyInterpolationErrorVelocity::GetErrorVelocitySmoothingX(const Chaos::FRealSingle Alpha) const
```

Возвращает результат FMath::Lerp с аргументами ErrorVelocitySmoothingXPrev, ErrorVelocitySmoothingX, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–423

```
423 Возвращает FMath::Lerp(ErrorVelocitySmoothingXPrev, ErrorVelocitySmoothingX, Alpha)
```

<a id="sym-1405467"></a>

## FProxyInterpolationErrorVelocity::UpdateError

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 425 · function

```
const bool FProxyInterpolationErrorVelocity::UpdateError(const int32 CurrentSimTick,const Chaos::FReal AsyncFixedTimeStep)
```

AST · строки 425–433

```
427 Если (Super::UpdateError(CurrentSimTick, AsyncFixedTimeStep))
429   Вызывает StepErrorVelocitySmoothingData(AsyncFixedTimeStep)
430   Возвращает true
432 Возвращает false
```

<a id="sym-1405468"></a>

## FProxyInterpolationErrorVelocity::SetVelocitySmoothing

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 435 · function

```
void FProxyInterpolationErrorVelocity::SetVelocitySmoothing(const Chaos::FVec3 CurrV,const Chaos::FVec3 CurrX,const int32 ErrorVelocitySmoothDuration)
```

AST · строки 435–442

```
438 Записывает в ErrorVelocitySmoothingV значение CurrV
439 Записывает в ErrorVelocitySmoothingX значение CurrX
440 Записывает в ErrorVelocitySmoothingXPrev значение ErrorVelocitySmoothingX
441 Записывает в ErrorVelocitySmoothingCount значение ErrorVelocitySmoothDuration
```

<a id="sym-1405469"></a>

## FProxyInterpolationErrorVelocity::StepErrorVelocitySmoothingData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsProxyBase.h, строка 445 · function

```
void FProxyInterpolationErrorVelocity::StepErrorVelocitySmoothingData(const Chaos::FReal AsyncFixedTimeStep)
```

AST · строки 445–456

```
448 Если (IsErrorVelocitySmoothing())
450   Объявляет — const Chaos::FReal Time = AsyncFixedTimeStep * SimTicks;
451   Записывает в ErrorVelocitySmoothingXPrev значение ErrorVelocitySmoothingX
452   Обновляет ErrorVelocitySmoothingX операцией += с ErrorVelocitySmoothingV * Time
454   Записывает в ErrorVelocitySmoothingCount значение FMath::Max(ErrorVelocitySmoothingCount - SimTicks, 0)
```

<a id="sym-1405470"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FSolverPreAdvance,Chaos::FReal)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FSolverPreAdvance,Chaos::FReal). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1405471"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FSolverPreBuffer,Chaos::FReal)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FSolverPreBuffer,Chaos::FReal). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1405472"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 32 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FSolverPostAdvance,Chaos::FReal)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FSolverPostAdvance,Chaos::FReal). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1405473"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE(FSolverTeardown)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FSolverTeardown). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1405474"></a>

## Chaos::FSubStepInfo::FSubStepInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 64 · function

```
Chaos::FSubStepInfo::FSubStepInfo()
```

AST · строки 64–70

```
65 Инициализирует — : PseudoFraction(1.0) , Step(1) , NumSteps(1) , bSolverSubstepped(false)
69 Пустое тело функции.
```

<a id="sym-1405475"></a>

## Chaos::FSubStepInfo::FSubStepInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 72 · function

```
Chaos::FSubStepInfo::FSubStepInfo(const FReal InPseudoFraction,const int32 InStep,const int32 InNumSteps)
```

AST · строки 72–79

```
73 Инициализирует — : PseudoFraction(InPseudoFraction) , Step(InStep) , NumSteps(InNumSteps) , bSolverSubstepped(false)
77 Пустое тело функции.
```

<a id="sym-1405476"></a>

## Chaos::FSubStepInfo::FSubStepInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 81 · function

```
Chaos::FSubStepInfo::FSubStepInfo(const FReal InPseudoFraction,const int32 InStep,const int32 InNumSteps,bool bInSolverSubstepped)
```

AST · строки 81–88

```
82 Инициализирует — : PseudoFraction(InPseudoFraction) , Step(InStep) , NumSteps(InNumSteps) , bSolverSubstepped(bInSolverSubstepped)
86 Пустое тело функции.
```

<a id="sym-1405477"></a>

## Chaos::FPhysicsSolverProcessPushDataTask::FPhysicsSolverProcessPushDataTask

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 112 · function

```
Chaos::FPhysicsSolverProcessPushDataTask::FPhysicsSolverProcessPushDataTask(FPhysicsSolverBase & InSolver,FPushPhysicsData * InPushData)
```

AST · строки 112–114

```
113 Инициализирует — : Solver(InSolver) , PushData(InPushData)
114 Пустое тело функции.
```

<a id="sym-1405478"></a>

## Chaos::FPhysicsSolverProcessPushDataTask::GetStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 116 · function

```
TStatId Chaos::FPhysicsSolverProcessPushDataTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPhysicsSolverProcessPushDataTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPhysicsSolverProcessPushDataTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1405479"></a>

## Chaos::FPhysicsSolverProcessPushDataTask::GetDesiredThread

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 117 · prototype

```
ENamedThreads::Type Chaos::FPhysicsSolverProcessPushDataTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396477)

<a id="sym-1405480"></a>

## Chaos::FPhysicsSolverProcessPushDataTask::GetSubsequentsMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 118 · function

```
ESubsequentsMode::Type Chaos::FPhysicsSolverProcessPushDataTask::GetSubsequentsMode()
```

AST · строки 118–118

```
118 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1405481"></a>

## Chaos::FPhysicsSolverProcessPushDataTask::DoTask

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 119 · function

```
void Chaos::FPhysicsSolverProcessPushDataTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление ProcessPushData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает ProcessPushData()
```

<a id="sym-1405482"></a>

## Chaos::FPhysicsSolverProcessPushDataTask::ProcessPushData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 120 · prototype

```
void Chaos::FPhysicsSolverProcessPushDataTask::ProcessPushData()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396480)

<a id="sym-1405483"></a>

## Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::FPhysicsSolverFrozenGTPreSimCallbacks

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 135 · function

```
Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::FPhysicsSolverFrozenGTPreSimCallbacks(FPhysicsSolverBase & InSolver)
```

AST · строки 135–135

```
135 Инициализирует — : Solver(InSolver)
135 Пустое тело функции.
```

<a id="sym-1405484"></a>

## Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GetStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 137 · function

```
TStatId Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPhysicsSolverFrozenGTPreSimCallbacks, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPhysicsSolverFrozenGTPreSimCallbacks, STATGROUP_TaskGraphTasks)
```

<a id="sym-1405485"></a>

## Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GetDesiredThread

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 138 · function

```
ENamedThreads::Type Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GetDesiredThread()
```

Возвращает результат ENamedThreads::SetTaskPriority с аргументами ENamedThreads::GameThread, ENamedThreads::HighTaskPriority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает ENamedThreads::SetTaskPriority(ENamedThreads::GameThread, ENamedThreads::HighTaskPriority)
```

<a id="sym-1405486"></a>

## Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GetSubsequentsMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 139 · function

```
ESubsequentsMode::Type Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GetSubsequentsMode()
```

AST · строки 139–139

```
139 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1405487"></a>

## Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::DoTask

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 140 · function

```
void Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление GTPreSimCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–140

```
140 Вызывает GTPreSimCallbacks()
```

<a id="sym-1405488"></a>

## Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GTPreSimCallbacks

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 141 · prototype

```
void Chaos::FPhysicsSolverFrozenGTPreSimCallbacks::GTPreSimCallbacks()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396481)

<a id="sym-1405489"></a>

## Chaos::FPhysicsSolverAdvanceTask::FPhysicsSolverAdvanceTask

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 155 · prototype

```
Chaos::FPhysicsSolverAdvanceTask::FPhysicsSolverAdvanceTask(FPhysicsSolverBase & InSolver,FPushPhysicsData * InPushData)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396483)

<a id="sym-1405490"></a>

## Chaos::FPhysicsSolverAdvanceTask::GetStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 157 · function

```
TStatId Chaos::FPhysicsSolverAdvanceTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPhysicsSolverAdvanceTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 157–157

```
157 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPhysicsSolverAdvanceTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1405491"></a>

## Chaos::FPhysicsSolverAdvanceTask::GetDesiredThread

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 158 · prototype

```
ENamedThreads::Type Chaos::FPhysicsSolverAdvanceTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396478)

<a id="sym-1405492"></a>

## Chaos::FPhysicsSolverAdvanceTask::GetSubsequentsMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 159 · function

```
ESubsequentsMode::Type Chaos::FPhysicsSolverAdvanceTask::GetSubsequentsMode()
```

AST · строки 159–159

```
159 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1405493"></a>

## Chaos::FPhysicsSolverAdvanceTask::DoTask

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 160 · prototype

```
void Chaos::FPhysicsSolverAdvanceTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396484)

<a id="sym-1405494"></a>

## Chaos::FPhysicsSolverAdvanceTask::AdvanceSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 161 · prototype

```
void Chaos::FPhysicsSolverAdvanceTask::AdvanceSolver()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396485)

<a id="sym-1405495"></a>

## Chaos::FPhysicsSolverAdvanceTask::GetChaosVDContextData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 171 · function

```
FChaosVDContext & Chaos::FPhysicsSolverAdvanceTask::GetChaosVDContextData()
```

Границы Ctags · строки 171–174

```
173 Возвращает CVDContext
```

<a id="sym-1405496"></a>

## Chaos::FPhysicsSolverRewindTask::FPhysicsSolverRewindTask

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 186 · function

```
Chaos::FPhysicsSolverRewindTask::FPhysicsSolverRewindTask(FPhysicsSolverBase & InSolver,FPushPhysicsData * InPushData)
```

AST · строки 186–186

```
186 Инициализирует — : Solver(InSolver), PushData(InPushData)
186 Пустое тело функции.
```

<a id="sym-1405497"></a>

## Chaos::FPhysicsSolverRewindTask::GetStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 188 · function

```
TStatId Chaos::FPhysicsSolverRewindTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPhysicsSolverRewindTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 188–188

```
188 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPhysicsSolverRewindTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1405498"></a>

## Chaos::FPhysicsSolverRewindTask::GetDesiredThread

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 189 · prototype

```
ENamedThreads::Type Chaos::FPhysicsSolverRewindTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396479)

<a id="sym-1405499"></a>

## Chaos::FPhysicsSolverRewindTask::GetSubsequentsMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 190 · function

```
ESubsequentsMode::Type Chaos::FPhysicsSolverRewindTask::GetSubsequentsMode()
```

AST · строки 190–190

```
190 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1405500"></a>

## Chaos::FPhysicsSolverRewindTask::DoTask

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 191 · function

```
void Chaos::FPhysicsSolverRewindTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление RewindSolver без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает RewindSolver()
```

<a id="sym-1405501"></a>

## Chaos::FPhysicsSolverRewindTask::RewindSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 192 · prototype

```
void Chaos::FPhysicsSolverRewindTask::RewindSolver()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396482)

<a id="sym-1405502"></a>

## Chaos::FAllSolverTasks::FAllSolverTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 205 · function

```
Chaos::FAllSolverTasks::FAllSolverTasks(FPhysicsSolverBase & InSolver,FPushPhysicsData * PushData)
```

AST · строки 205–212

```
206 Инициализирует — : ProcessPushData(InSolver, PushData) , GTPreSimCallbacks(InSolver) , AdvanceTask(InSolver, PushData) , RewindTask(InSolver, PushData) , Solver(InSolver)
211 Пустое тело функции.
```

<a id="sym-1405503"></a>

## Chaos::FAllSolverTasks::AdvanceSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 219 · prototype

```
void Chaos::FAllSolverTasks::AdvanceSolver()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396506)

<a id="sym-1405504"></a>

## Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 231 · prototype

```
Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly()
```

Явное объявление · строки 231–231

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405505"></a>

## Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 232 · prototype

```
Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly(const FSolverTasksPTOnly &)
```

Явное объявление · строки 232–232

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405506"></a>

## Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 233 · prototype

```
Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly(FSolverTasksPTOnly &&)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405507"></a>

## Chaos::FSolverTasksPTOnly::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 234 · prototype

```
FSolverTasksPTOnly & Chaos::FSolverTasksPTOnly::operator =(const FSolverTasksPTOnly &)
```

Явное объявление · строки 234–234

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1405508"></a>

## Chaos::FSolverTasksPTOnly::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 235 · prototype

```
FSolverTasksPTOnly & Chaos::FSolverTasksPTOnly::operator =(FSolverTasksPTOnly &&)
```

Явное объявление · строки 235–235

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1405509"></a>

## Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 237 · function

```
Chaos::FSolverTasksPTOnly::FSolverTasksPTOnly(FPhysicsSolverBase & InSolver,FPushPhysicsData * InPushData)
```

AST · строки 237–242

```
238 Инициализирует — : ProcessPushData(InSolver, InPushData) , AdvanceTask(InSolver, InPushData) , RewindTask(InSolver, InPushData) , Solver(InSolver)
242 Пустое тело функции.
```

<a id="sym-1405510"></a>

## Chaos::FSolverTasksPTOnly::AdvanceSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 244 · prototype

```
void Chaos::FSolverTasksPTOnly::AdvanceSolver()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396507)

<a id="sym-1405511"></a>

## Chaos::FPhysicsSolverEvents::~FPhysicsSolverEvents

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 275 · function

```
Chaos::FPhysicsSolverEvents::~FPhysicsSolverEvents()
```

AST · строки 275–279

```
277 Вызывает EventTeardown.Broadcast()
278 Вызывает ClearCallbacks()
```

<a id="sym-1405512"></a>

## Chaos::FPhysicsSolverEvents::AddPreAdvanceCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 284 · prototype

```
FDelegateHandle Chaos::FPhysicsSolverEvents::AddPreAdvanceCallback(FSolverPreAdvance::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396469)

Комментарий исходника

```
Pre advance is called before any physics processing or simulation happens in a given physics update
```

<a id="sym-1405513"></a>

## Chaos::FPhysicsSolverEvents::RemovePreAdvanceCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 285 · prototype

```
bool Chaos::FPhysicsSolverEvents::RemovePreAdvanceCallback(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396470)

<a id="sym-1405514"></a>

## Chaos::FPhysicsSolverEvents::AddPreBufferCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 288 · prototype

```
FDelegateHandle Chaos::FPhysicsSolverEvents::AddPreBufferCallback(FSolverPreAdvance::FDelegate InDelegate)
```

Комментарий исходника

```
Pre buffer happens after the simulation has been advanced (particle positions etc. will have been updated) but GT results haven't been prepared yet
```

<a id="sym-1405515"></a>

## Chaos::FPhysicsSolverEvents::RemovePreBufferCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 289 · prototype

```
bool Chaos::FPhysicsSolverEvents::RemovePreBufferCallback(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396472)

<a id="sym-1405516"></a>

## Chaos::FPhysicsSolverEvents::AddPostAdvanceCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 292 · prototype

```
FDelegateHandle Chaos::FPhysicsSolverEvents::AddPostAdvanceCallback(FSolverPostAdvance::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396473)

Комментарий исходника

```
Post advance happens after all processing and results generation has been completed
```

<a id="sym-1405517"></a>

## Chaos::FPhysicsSolverEvents::RemovePostAdvanceCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 293 · prototype

```
bool Chaos::FPhysicsSolverEvents::RemovePostAdvanceCallback(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396474)

<a id="sym-1405518"></a>

## Chaos::FPhysicsSolverEvents::AddTeardownCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 296 · prototype

```
FDelegateHandle Chaos::FPhysicsSolverEvents::AddTeardownCallback(FSolverTeardown::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396475)

Комментарий исходника

```
Teardown happens as the solver is destroyed or streamed out
```

<a id="sym-1405519"></a>

## Chaos::FPhysicsSolverEvents::RemoveTeardownCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 297 · prototype

```
bool Chaos::FPhysicsSolverEvents::RemoveTeardownCallback(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396476)

<a id="sym-1405520"></a>

## Chaos::FPhysicsSolverEvents::ClearCallbacks

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 300 · function

```
void Chaos::FPhysicsSolverEvents::ClearCallbacks()
```

AST · строки 300–306

```
302 Вызывает EventPreSolve.Clear()
303 Вызывает EventPreBuffer.Clear()
304 Вызывает EventPostSolve.Clear()
305 Вызывает EventTeardown.Clear()
```

<a id="sym-1405521"></a>

## Chaos::FScopedTraceSolverCallback::FScopedTraceSolverCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 321 · function

```
Chaos::FScopedTraceSolverCallback::FScopedTraceSolverCallback(ISimCallbackObject * InCallback)
```

AST · строки 321–330

```
323 Если (InCallback)
325   Если (TStatId CallbackStatId = InCallback->GetStatId(); FThreadStats::IsCollectingData(CallbackStatId))
327     Вызывает Start(CallbackStatId)
```

<a id="sym-1405522"></a>

## Chaos::FScopedTraceSolverCallback::~FScopedTraceSolverCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 332 · function

```
Chaos::FScopedTraceSolverCallback::~FScopedTraceSolverCallback()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Stop()
```

<a id="sym-1405523"></a>

## Chaos::FScopedTraceSolverCallback::FScopedTraceSolverCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 341 · function

```
Chaos::FScopedTraceSolverCallback::FScopedTraceSolverCallback(ISimCallbackObject * InCallback)
```

AST · строки 341–342

```
342 Пустое тело функции.
```

<a id="sym-1405524"></a>

## Chaos::FPhysicsSolverBase::CastHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 351 · function

```
void Chaos::FPhysicsSolverBase::CastHelper(const Lambda & Func)
```

AST · строки 351–354

```
353 Вызывает Func((FPBDRigidsSolver&)*this)
```

<a id="sym-1405525"></a>

## Chaos::FPhysicsSolverBase::CastChecked

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 356 · function

```
FPBDRigidsSolver & Chaos::FPhysicsSolverBase::CastChecked()
```

Границы Ctags · строки 356–359

```
358 Возвращает (FPBDRigidsSolver&)(*this)
```

<a id="sym-1405526"></a>

## Chaos::FPhysicsSolverBase::ChangeBufferMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 361 · prototype

```
void Chaos::FPhysicsSolverBase::ChangeBufferMode(EMultiBufferMode InBufferMode)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396468)

<a id="sym-1405527"></a>

## Chaos::FPhysicsSolverBase::AddDirtyProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 363 · function

```
void Chaos::FPhysicsSolverBase::AddDirtyProxy(IPhysicsProxyBase * ProxyBaseIn)
```

AST · строки 363–367

```
365 Вызывает check(ProxyBaseIn->GetMarkedDeleted() == false)
366 Вызывает MarshallingManager.AddDirtyProxy(ProxyBaseIn)
```

<a id="sym-1405528"></a>

## Chaos::FPhysicsSolverBase::RemoveDirtyProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 368 · function

```
void Chaos::FPhysicsSolverBase::RemoveDirtyProxy(IPhysicsProxyBase * ProxyBaseIn)
```

Передаёт управление MarshallingManager.RemoveDirtyProxy с аргументами ProxyBaseIn. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает MarshallingManager.RemoveDirtyProxy(ProxyBaseIn)
```

<a id="sym-1405529"></a>

## Chaos::FPhysicsSolverBase::RemoveDirtyProxyFromHistory_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 373 · function

```
void Chaos::FPhysicsSolverBase::RemoveDirtyProxyFromHistory_Internal(IPhysicsProxyBase * ProxyBaseIn)
```

Передаёт управление MarshallingManager.RemoveDirtyProxyFromHistory_Internal с аргументами ProxyBaseIn. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает MarshallingManager.RemoveDirtyProxyFromHistory_Internal(ProxyBaseIn)
```

<a id="sym-1405530"></a>

## Chaos::FPhysicsSolverBase::RemoveDirtyProxyIfNoShapesAreDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 378 · function

```
void Chaos::FPhysicsSolverBase::RemoveDirtyProxyIfNoShapesAreDirty(IPhysicsProxyBase * ProxyBaseIn)
```

Передаёт управление MarshallingManager.RemoveDirtyProxyIfNoShapesAreDirty с аргументами ProxyBaseIn. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает MarshallingManager.RemoveDirtyProxyIfNoShapesAreDirty(ProxyBaseIn)
```

<a id="sym-1405531"></a>

## Chaos::FPhysicsSolverBase::GetDirtyProxyBucketInfo_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 383 · function

```
const FDirtyProxiesBucketInfo & Chaos::FPhysicsSolverBase::GetDirtyProxyBucketInfo_External()
```

Возвращает результат MarshallingManager.GetDirtyProxyBucketInfo_External без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 383–386

```
385 Возвращает MarshallingManager.GetDirtyProxyBucketInfo_External()
```

<a id="sym-1405532"></a>

## Chaos::FPhysicsSolverBase::GetDirtyProxyBucketInfoNum_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 388 · function

```
int32 Chaos::FPhysicsSolverBase::GetDirtyProxyBucketInfoNum_External(EPhysicsProxyType Type)
```

Возвращает результат MarshallingManager.GetDirtyProxyBucketInfoNum_External с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает MarshallingManager.GetDirtyProxyBucketInfoNum_External(Type)
```

<a id="sym-1405533"></a>

## Chaos::FPhysicsSolverBase::AddDirtyProxiesUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 395 · function

```
void Chaos::FPhysicsSolverBase::AddDirtyProxiesUnsafe(TProxiesArray & ProxiesArray)
```

Передаёт управление MarshallingManager.AddDirtyProxiesUnsafe с аргументами ProxiesArray. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает MarshallingManager.AddDirtyProxiesUnsafe(ProxiesArray)
```

<a id="sym-1405534"></a>

## Chaos::FPhysicsSolverBase::AddDirtyProxyShape

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 400 · function

```
void Chaos::FPhysicsSolverBase::AddDirtyProxyShape(IPhysicsProxyBase * ProxyBaseIn,int32 ShapeIdx)
```

Передаёт управление MarshallingManager.AddDirtyProxyShape с аргументами ProxyBaseIn, ShapeIdx. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает MarshallingManager.AddDirtyProxyShape(ProxyBaseIn, ShapeIdx)
```

<a id="sym-1405535"></a>

## Chaos::FPhysicsSolverBase::SetNumDirtyShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 405 · function

```
void Chaos::FPhysicsSolverBase::SetNumDirtyShapes(IPhysicsProxyBase * Proxy,int32 NumShapes)
```

Передаёт управление MarshallingManager.SetNumDirtyShapes с аргументами Proxy, NumShapes. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает MarshallingManager.SetNumDirtyShapes(Proxy, NumShapes)
```

<a id="sym-1405536"></a>

## Chaos::FPhysicsSolverBase::CreateAndRegisterSimCallbackObject_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 412 · function

```
TSimCallbackObjectType * Chaos::FPhysicsSolverBase::CreateAndRegisterSimCallbackObject_External(ConstructorArgTypes &&...ConstructorArgs)
```

AST · строки 412–427

```
414 Объявляет — auto NewCallbackObject = new TSimCallbackObjectType(Forward<ConstructorArgTypes>(ConstructorArgs)...);
419 Если (NewCallbackObject->HasOption(ESimCallbackOptions::RunOnFrozenGameThread))
421   Записывает в bSolverHasFrozenGameThreadCallbacks значение true
424 Вызывает RegisterSimCallbackObject_External(NewCallbackObject)
425 Вызывает NewCallbackObject->PostInitialize_External()
426 Возвращает NewCallbackObject
```

<a id="sym-1405537"></a>

## Chaos::FPhysicsSolverBase::CreateAndRegisterSimCallbackObject_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 431 · function

```
TSimCallbackObjectType * Chaos::FPhysicsSolverBase::CreateAndRegisterSimCallbackObject_External(bool bContactModification,bool bRegisterRewindCallback=false)
```

AST · строки 431–449

```
433 Объявляет — TSimCallbackObjectType* CallbackObject = CreateAndRegisterSimCallbackObject_External<TSimCallbackObjectType>();
434 Объявляет — ESimCallbackOptions& Options = CallbackObject->Options;
436 Если (bContactModification)
437   Обновляет Options операцией |= с ESimCallbackOptions::ContactModification
438 Иначе
439   Обновляет Options операцией &= с ~ESimCallbackOptions::ContactModification
442 Если (bRegisterRewindCallback)
443   Обновляет Options операцией |= с ESimCallbackOptions::Rewind
444 Иначе
445   Обновляет Options операцией &= с ~ESimCallbackOptions::Rewind
448 Возвращает CallbackObject
```

<a id="sym-1405538"></a>

## Chaos::FPhysicsSolverBase::EnqueueSimcallbackRewindRegisteration

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 451 · prototype

```
void Chaos::FPhysicsSolverBase::EnqueueSimcallbackRewindRegisteration(ISimCallbackObject * Callback)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396498)

<a id="sym-1405539"></a>

## Chaos::FPhysicsSolverBase::UnregisterAndFreeSimCallbackObject_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 453 · function

```
void Chaos::FPhysicsSolverBase::UnregisterAndFreeSimCallbackObject_External(ISimCallbackObject * SimCallbackObject)
```

AST · строки 453–466

```
455 Вызывает SimCallbackObject->PreShutdown_External()
456 Вызывает MarshallingManager.UnregisterSimCallbackObject_External(SimCallbackObject)
459 Цикл — for (int32 Idx = InjectInputsWatchers_External.Num() - 1; Idx >= 0; --Idx)
461   Если (InjectInputsWatchers_External[Idx]->bPendingDelete_External)
463     Вызывает InjectInputsWatchers_External.RemoveAtSwap(Idx, EAllowShrinking::No)
```

<a id="sym-1405540"></a>

## Chaos::FPhysicsSolverBase::RegisterSimOneShotCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 469 · function

```
void Chaos::FPhysicsSolverBase::RegisterSimOneShotCallback(Lambda && Func)
```

AST · строки 469–474

```
472 Объявляет — auto CommandObject = new FSimCallbackCommandObject(MoveTemp(Func));
473 Вызывает MarshallingManager.RegisterSimCommand_External(CommandObject)
```

<a id="sym-1405541"></a>

## Chaos::FPhysicsSolverBase::EnqueueCommandImmediate

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 477 · function

```
void Chaos::FPhysicsSolverBase::EnqueueCommandImmediate(Lambda && Func)
```

AST · строки 477–482

```
480 Вызывает check(Chaos::CVars::bEnableAsyncInitBody || IsInGameThread())
481 Вызывает RegisterSimOneShotCallback(MoveTemp(Func))
```

<a id="sym-1405542"></a>

## Chaos::FPhysicsSolverBase::EnqueueCommandScheduled_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 487 · function

```
void Chaos::FPhysicsSolverBase::EnqueueCommandScheduled_External(const int32 ExecuteOnStep,Lambda && Func)
```

AST · строки 487–491

```
489 Объявляет — FSimCallbackCommandObject* CommandObject = new FSimCallbackCommandObject(MoveTemp(Func), ExecuteOnStep);
490 Вызывает MarshallingManager.RegisterSimCommand_External(CommandObject)
```

<a id="sym-1405543"></a>

## Chaos::FPhysicsSolverBase::SetRewindCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 493 · prototype

```
void Chaos::FPhysicsSolverBase::SetRewindCallback(TUniquePtr<IRewindCallback> && RewindCallback)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396504)

<a id="sym-1405544"></a>

## Chaos::FPhysicsSolverBase::GetRewindData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 495 · function

```
FRewindData * Chaos::FPhysicsSolverBase::GetRewindData()
```

Возвращает результат MRewindData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает MRewindData.Get()
```

<a id="sym-1405545"></a>

## Chaos::FPhysicsSolverBase::GetRewindData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 500 · function

```
const FRewindData * Chaos::FPhysicsSolverBase::GetRewindData() const
```

Возвращает результат MRewindData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает MRewindData.Get()
```

<a id="sym-1405546"></a>

## Chaos::FPhysicsSolverBase::GetRewindCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 505 · function

```
IRewindCallback * Chaos::FPhysicsSolverBase::GetRewindCallback()
```

Возвращает результат MRewindCallback.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает MRewindCallback.Get()
```

<a id="sym-1405547"></a>

## Chaos::FPhysicsSolverBase::GetRewindCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 510 · function

```
const IRewindCallback * Chaos::FPhysicsSolverBase::GetRewindCallback() const
```

Возвращает результат MRewindCallback.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает MRewindCallback.Get()
```

<a id="sym-1405548"></a>

## Chaos::FPhysicsSolverBase::ShouldApplyRewindCallbacks

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 515 · function

```
bool Chaos::FPhysicsSolverBase::ShouldApplyRewindCallbacks()
```

AST · строки 515–518

```
517 Возвращает MRewindCallback.IsValid() && MRewindData.IsValid()
```

<a id="sym-1405549"></a>

## Chaos::FPhysicsSolverBase::SetUseCollisionResimCache

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 523 · function

```
void Chaos::FPhysicsSolverBase::SetUseCollisionResimCache(bool InUseCollisionResimCache)
```

Выполняет присваивание bUseCollisionResimCache из InUseCollisionResimCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 523–526

```
525 Записывает в bUseCollisionResimCache значение InUseCollisionResimCache
```

<a id="sym-1405550"></a>

## Chaos::FPhysicsSolverBase::GetUseCollisionResimCache

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 529 · function

```
bool Chaos::FPhysicsSolverBase::GetUseCollisionResimCache() const
```

AST · строки 529–532

```
531 Возвращает bUseCollisionResimCache
```

<a id="sym-1405551"></a>

## Chaos::FPhysicsSolverBase::SetPhysicsReplication_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 534 · function

```
void Chaos::FPhysicsSolverBase::SetPhysicsReplication_Internal(IPhysicsReplicationAsync * InPhysicsReplication)
```

Выполняет присваивание PhysicsReplicationAsync из InPhysicsReplication. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 534–537

```
536 Записывает в PhysicsReplicationAsync значение InPhysicsReplication
```

<a id="sym-1405552"></a>

## Chaos::FPhysicsSolverBase::GetPhysicsReplication_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 539 · function

```
IPhysicsReplicationAsync * Chaos::FPhysicsSolverBase::GetPhysicsReplication_Internal()
```

AST · строки 539–542

```
541 Возвращает PhysicsReplicationAsync
```

<a id="sym-1405553"></a>

## Chaos::FPhysicsSolverBase::GetPhysicsReplication_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 544 · function

```
const IPhysicsReplicationAsync * Chaos::FPhysicsSolverBase::GetPhysicsReplication_Internal() const
```

AST · строки 544–547

```
546 Возвращает PhysicsReplicationAsync
```

<a id="sym-1405554"></a>

## Chaos::FPhysicsSolverBase::SetPhysicsReplicationLOD_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 549 · function

```
void Chaos::FPhysicsSolverBase::SetPhysicsReplicationLOD_Internal(IPhysicsReplicationLODAsync * InPhysicsReplicationLOD)
```

Выполняет присваивание PhysicsReplicationLODAsync из InPhysicsReplicationLOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в PhysicsReplicationLODAsync значение InPhysicsReplicationLOD
```

<a id="sym-1405555"></a>

## Chaos::FPhysicsSolverBase::GetPhysicsReplicationLOD_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 554 · function

```
IPhysicsReplicationLODAsync * Chaos::FPhysicsSolverBase::GetPhysicsReplicationLOD_Internal()
```

AST · строки 554–557

```
556 Возвращает PhysicsReplicationLODAsync
```

<a id="sym-1405556"></a>

## Chaos::FPhysicsSolverBase::UniqueIdxToGTParticle_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 566 · function

```
FGeometryParticle * Chaos::FPhysicsSolverBase::UniqueIdxToGTParticle_External(const FUniqueIdx & UniqueIdx) const
```

AST · строки 566–575

```
568 Объявляет — FGeometryParticle* Result = nullptr;
569 Если (ensure(UniqueIdx.Idx < UniqueIdxToGTParticles.Num()))
571   Записывает в Result значение UniqueIdxToGTParticles[UniqueIdx.Idx]
574 Возвращает Result
```

<a id="sym-1405557"></a>

## Chaos::FPhysicsSolverBase::WaitOnPendingTasks_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 578 · function

```
void Chaos::FPhysicsSolverBase::WaitOnPendingTasks_External()
```

AST · строки 578–584

```
580 Если (PendingTasks && !PendingTasks->IsComplete())
582   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(PendingTasks)
```

<a id="sym-1405558"></a>

## Chaos::FPhysicsSolverBase::KillSafeAsyncTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 586 · function

```
void Chaos::FPhysicsSolverBase::KillSafeAsyncTasks()
```

AST · строки 586–588

```
587 Пустое тело функции.
```

<a id="sym-1405559"></a>

## Chaos::FPhysicsSolverBase::AreAnyTasksPending

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 590 · function

```
bool Chaos::FPhysicsSolverBase::AreAnyTasksPending() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 590–593

```
592 Возвращает false
```

<a id="sym-1405560"></a>

## Chaos::FPhysicsSolverBase::IsPendingTasksComplete

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 595 · function

```
bool Chaos::FPhysicsSolverBase::IsPendingTasksComplete() const
```

AST · строки 595–603

```
597 Если (PendingTasks && !PendingTasks->IsComplete())
599   Возвращает false
602 Возвращает true
```

<a id="sym-1405561"></a>

## Chaos::FPhysicsSolverBase::GetOwner

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 605 · function

```
const UObject * Chaos::FPhysicsSolverBase::GetOwner() const
```

AST · строки 605–608

```
607 Возвращает Owner
```

<a id="sym-1405562"></a>

## Chaos::FPhysicsSolverBase::SetOwner

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 610 · function

```
void Chaos::FPhysicsSolverBase::SetOwner(const UObject * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 610–613

```
612 Записывает в Owner значение InOwner
```

<a id="sym-1405563"></a>

## Chaos::FPhysicsSolverBase::SetThreadingMode_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 615 · function

```
void Chaos::FPhysicsSolverBase::SetThreadingMode_External(EThreadingModeTemp InThreadingMode)
```

AST · строки 615–627

```
617 Если (!!GSingleThreadedPhysics)
617   Записывает в InThreadingMode значение EThreadingModeTemp::SingleThread
619 Если (InThreadingMode != ThreadingMode)
621   Если (InThreadingMode == EThreadingModeTemp::SingleThread)
623     Вызывает WaitOnPendingTasks_External()
625   Записывает в ThreadingMode значение InThreadingMode
```

<a id="sym-1405564"></a>

## Chaos::FPhysicsSolverBase::MarkShuttingDown

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 629 · function

```
void Chaos::FPhysicsSolverBase::MarkShuttingDown()
```

Выполняет присваивание bIsShuttingDown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 629–632

```
631 Записывает в bIsShuttingDown значение true
```

<a id="sym-1405565"></a>

## Chaos::FPhysicsSolverBase::IsShuttingDown

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 634 · function

```
bool Chaos::FPhysicsSolverBase::IsShuttingDown() const
```

AST · строки 634–634

```
634 Возвращает bIsShuttingDown
```

<a id="sym-1405566"></a>

## Chaos::FPhysicsSolverBase::EnableAsyncMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 636 · prototype

```
void Chaos::FPhysicsSolverBase::EnableAsyncMode(FReal FixedDt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396491)

<a id="sym-1405567"></a>

## Chaos::FPhysicsSolverBase::GetAsyncDeltaTime

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 638 · function

```
FReal Chaos::FPhysicsSolverBase::GetAsyncDeltaTime() const
```

AST · строки 638–638

```
638 Возвращает AsyncDt
```

<a id="sym-1405568"></a>

## Chaos::FPhysicsSolverBase::SetAsyncDeltaTime

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 639 · function

```
void Chaos::FPhysicsSolverBase::SetAsyncDeltaTime(FReal InDt)
```

Выполняет присваивание AsyncDt из InDt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 639–639

```
639 Записывает в AsyncDt значение InDt
```

<a id="sym-1405569"></a>

## Chaos::FPhysicsSolverBase::DisableAsyncMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 641 · prototype

```
void Chaos::FPhysicsSolverBase::DisableAsyncMode()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396492)

<a id="sym-1405570"></a>

## Chaos::FPhysicsSolverBase::AddResimulationRequest_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 643 · prototype

```
void Chaos::FPhysicsSolverBase::AddResimulationRequest_Internal(FPushPhysicsData & PushData)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396495)

<a id="sym-1405571"></a>

## Chaos::FPhysicsSolverBase::ConditionalApplyRewind_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 644 · function

```
void Chaos::FPhysicsSolverBase::ConditionalApplyRewind_Internal()
```

AST · строки 644–644

```
644 Пустое тело функции.
```

<a id="sym-1405572"></a>

## Chaos::FPhysicsSolverBase::IsResimming

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 645 · function

```
bool Chaos::FPhysicsSolverBase::IsResimming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 645–645

```
645 Возвращает false
```

<a id="sym-1405573"></a>

## Chaos::FPhysicsSolverBase::GetCVDFrameNumber

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 648 · function

```
int32 Chaos::FPhysicsSolverBase::GetCVDFrameNumber() const
```

AST · строки 648–648

```
648 Возвращает INDEX_NONE
```

<a id="sym-1405574"></a>

## Chaos::FPhysicsSolverBase::GetMarshallingManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 651 · function

```
FChaosMarshallingManager & Chaos::FPhysicsSolverBase::GetMarshallingManager()
```

Границы Ctags · строки 651–651

```
651 Возвращает MarshallingManager
```

<a id="sym-1405575"></a>

## Chaos::FPhysicsSolverBase::GetResultsManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 652 · function

```
FChaosResultsManager & Chaos::FPhysicsSolverBase::GetResultsManager()
```

Границы Ctags · строки 652–652

```
652 Возвращает *PullResultsManager
```

<a id="sym-1405576"></a>

## Chaos::FPhysicsSolverBase::GetThreadingMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 654 · function

```
EThreadingModeTemp Chaos::FPhysicsSolverBase::GetThreadingMode() const
```

AST · строки 654–657

```
656 Возвращает ThreadingMode
```

<a id="sym-1405577"></a>

## Chaos::FPhysicsSolverBase::AdvanceAndDispatch_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 659 · prototype

```
FGraphEventRef Chaos::FPhysicsSolverBase::AdvanceAndDispatch_External(FReal InDt)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396505)

<a id="sym-1405578"></a>

## Chaos::FPhysicsSolverBase::SetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 662 · prototype

```
void Chaos::FPhysicsSolverBase::SetDebugName(const FName & Name)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396489)

<a id="sym-1405579"></a>

## Chaos::FPhysicsSolverBase::GetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 664 · prototype

```
FName Chaos::FPhysicsSolverBase::GetDebugName() const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396490)

<a id="sym-1405580"></a>

## Chaos::FPhysicsSolverBase::IsGameThreadFrozen

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 669 · function

```
bool Chaos::FPhysicsSolverBase::IsGameThreadFrozen() const
```

AST · строки 669–669

```
669 Возвращает bGameThreadFrozen
```

<a id="sym-1405581"></a>

## Chaos::FPhysicsSolverBase::SetGameThreadFrozen

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 671 · function

```
void Chaos::FPhysicsSolverBase::SetGameThreadFrozen(bool InGameThreadFrozen)
```

AST · строки 671–675

```
673 Вызывает check(IsInGameThread())
674 Записывает в bGameThreadFrozen значение InGameThreadFrozen
```

<a id="sym-1405582"></a>

## Chaos::FPhysicsSolverBase::ApplyCallbacks_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 677 · prototype

```
void Chaos::FPhysicsSolverBase::ApplyCallbacks_Internal()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396496)

<a id="sym-1405583"></a>

## Chaos::FPhysicsSolverBase::FinalizeCallbackData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 679 · function

```
void Chaos::FPhysicsSolverBase::FinalizeCallbackData_Internal()
```

AST · строки 679–686

```
681 Перебор — for (ISimCallbackObject* Callback : SimCallbackObjects)
683   Вызывает Callback->FinalizeOutputData_Internal()
684   Вызывает Callback->SetCurrentInput_Internal(nullptr)
```

<a id="sym-1405584"></a>

## Chaos::FPhysicsSolverBase::UpdateParticleInAccelerationStructure_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 688 · prototype

```
void Chaos::FPhysicsSolverBase::UpdateParticleInAccelerationStructure_External(FGeometryParticle * Particle,EPendingSpatialDataOperation InOperation)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396497)

<a id="sym-1405585"></a>

## Chaos::FPhysicsSolverBase::IsPaused_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 690 · function

```
bool Chaos::FPhysicsSolverBase::IsPaused_External() const
```

AST · строки 690–693

```
692 Возвращает bPaused_External
```

<a id="sym-1405586"></a>

## Chaos::FPhysicsSolverBase::SetIsPaused_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 695 · function

```
void Chaos::FPhysicsSolverBase::SetIsPaused_External(bool bShouldPause)
```

Выполняет присваивание bPaused_External из bShouldPause. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 695–698

```
697 Записывает в bPaused_External значение bShouldPause
```

<a id="sym-1405587"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 702 · prototype

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External(TDispatcher & Dispatcher)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411243)

Комментарий исходника

```
Used to update external thread data structures. Include PhysicsSolverBaseImpl.h to call this function
```

<a id="sym-1405588"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 706 · prototype

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External(const RigidLambda & RigidFunc,const ConstraintLambda & ConstraintFunc,const GeometryCollectionLambda & GeometryCollectionFunc)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411244)

<a id="sym-1405589"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 710 · prototype

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External(const RigidLambda & RigidFunc,const ConstraintLambda & ConstraintFunc)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411248)

<a id="sym-1405590"></a>

## Chaos::FPhysicsSolverBase::IsUsingAsyncResults

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 712 · function

```
bool Chaos::FPhysicsSolverBase::IsUsingAsyncResults() const
```

AST · строки 712–715

```
714 Возвращает !ForceDisableAsyncPhysics && AsyncDt >= 0
```

<a id="sym-1405591"></a>

## Chaos::FPhysicsSolverBase::IsUsingFixedDt

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 717 · function

```
bool Chaos::FPhysicsSolverBase::IsUsingFixedDt() const
```

AST · строки 717–720

```
719 Возвращает IsUsingAsyncResults() && UseAsyncInterpolation
```

<a id="sym-1405592"></a>

## Chaos::FPhysicsSolverBase::SetMaxDeltaTime_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 722 · function

```
void Chaos::FPhysicsSolverBase::SetMaxDeltaTime_External(float InMaxDeltaTime)
```

Выполняет присваивание MMaxDeltaTime из InMaxDeltaTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 722–725

```
724 Записывает в MMaxDeltaTime значение InMaxDeltaTime
```

<a id="sym-1405593"></a>

## Chaos::FPhysicsSolverBase::SetMinDeltaTime_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 727 · function

```
void Chaos::FPhysicsSolverBase::SetMinDeltaTime_External(float InMinDeltaTime)
```

AST · строки 727–731

```
730 Записывает в MMinDeltaTime значение FMath::Max(InMinDeltaTime, UE_SMALL_NUMBER)
```

<a id="sym-1405594"></a>

## Chaos::FPhysicsSolverBase::GetMaxDeltaTime_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 733 · function

```
float Chaos::FPhysicsSolverBase::GetMaxDeltaTime_External() const
```

AST · строки 733–736

```
735 Возвращает MMaxDeltaTime
```

<a id="sym-1405595"></a>

## Chaos::FPhysicsSolverBase::GetMinDeltaTime_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 738 · function

```
float Chaos::FPhysicsSolverBase::GetMinDeltaTime_External() const
```

AST · строки 738–741

```
740 Возвращает MMinDeltaTime
```

<a id="sym-1405596"></a>

## Chaos::FPhysicsSolverBase::SetMaxSubSteps_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 743 · function

```
void Chaos::FPhysicsSolverBase::SetMaxSubSteps_External(const int32 InMaxSubSteps)
```

Выполняет присваивание MMaxSubSteps из InMaxSubSteps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 743–746

```
745 Записывает в MMaxSubSteps значение InMaxSubSteps
```

<a id="sym-1405597"></a>

## Chaos::FPhysicsSolverBase::GetMaxSubSteps_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 748 · function

```
int32 Chaos::FPhysicsSolverBase::GetMaxSubSteps_External() const
```

AST · строки 748–751

```
750 Возвращает MMaxSubSteps
```

<a id="sym-1405598"></a>

## Chaos::FPhysicsSolverBase::SetSolverSubstep_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 753 · function

```
void Chaos::FPhysicsSolverBase::SetSolverSubstep_External(bool bInSubstepExternal)
```

Выполняет присваивание bSolverSubstep_External из bInSubstepExternal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 753–756

```
755 Записывает в bSolverSubstep_External значение bInSubstepExternal
```

<a id="sym-1405599"></a>

## Chaos::FPhysicsSolverBase::GetSolverSubstep_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 758 · function

```
bool Chaos::FPhysicsSolverBase::GetSolverSubstep_External() const
```

AST · строки 758–761

```
760 Возвращает bSolverSubstep_External
```

<a id="sym-1405600"></a>

## Chaos::FPhysicsSolverBase::GetAccumulatedTime

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 763 · function

```
FReal Chaos::FPhysicsSolverBase::GetAccumulatedTime() const
```

AST · строки 763–766

```
765 Возвращает AccumulatedTime
```

<a id="sym-1405601"></a>

## Chaos::FPhysicsSolverBase::GetPhysicsResultsTime_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 769 · function

```
FReal Chaos::FPhysicsSolverBase::GetPhysicsResultsTime_External() const
```

AST · строки 769–781

```
771 Объявляет — const FReal ExternalTime = MarshallingManager.GetExternalTime_External() + AccumulatedTime;
772 Если (IsUsingFixedDt())
775   Возвращает ExternalTime - AsyncDt * AsyncMultiplier
777 Иначе
779   Возвращает ExternalTime
```

<a id="sym-1405602"></a>

## Chaos::FPhysicsSolverBase::FlipEventManagerBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 783 · function

```
void Chaos::FPhysicsSolverBase::FlipEventManagerBuffer()
```

AST · строки 783–783

```
783 Пустое тело функции.
```

<a id="sym-1405603"></a>

## Chaos::FPhysicsSolverBase::SetSolverTime

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 786 · function

```
void Chaos::FPhysicsSolverBase::SetSolverTime(const FReal InTime)
```

Выполняет присваивание MTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 786–786

```
786 Записывает в MTime значение InTime
```

<a id="sym-1405604"></a>

## Chaos::FPhysicsSolverBase::GetSolverTime

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 787 · function

```
const FReal Chaos::FPhysicsSolverBase::GetSolverTime() const
```

AST · строки 787–787

```
787 Возвращает MTime
```

<a id="sym-1405605"></a>

## Chaos::FPhysicsSolverBase::GetLastDt

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 791 · function

```
FReal Chaos::FPhysicsSolverBase::GetLastDt() const
```

AST · строки 791–791

```
791 Возвращает MLastDt
```

<a id="sym-1405606"></a>

## Chaos::FPhysicsSolverBase::SetAsyncPhysicsBlockMode

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 800 · function

```
void Chaos::FPhysicsSolverBase::SetAsyncPhysicsBlockMode(EAsyncBlockMode InAsyncBlockMode)
```

Выполняет присваивание AsyncBlockMode из InAsyncBlockMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 800–800

```
800 Записывает в AsyncBlockMode значение InAsyncBlockMode
```

<a id="sym-1405607"></a>

## Chaos::FPhysicsSolverBase::SetAsyncInterpolationMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 805 · function

```
void Chaos::FPhysicsSolverBase::SetAsyncInterpolationMultiplier(FRealSingle InAsyncInterpolationMultiplier)
```

Выполняет присваивание AsyncMultiplier из InAsyncInterpolationMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 805–805

```
805 Записывает в AsyncMultiplier значение InAsyncInterpolationMultiplier
```

<a id="sym-1405608"></a>

## Chaos::FPhysicsSolverBase::GetAsyncInterpolationMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 807 · function

```
float Chaos::FPhysicsSolverBase::GetAsyncInterpolationMultiplier() const
```

AST · строки 807–807

```
807 Возвращает AsyncMultiplier
```

<a id="sym-1405609"></a>

## Chaos::FPhysicsSolverBase::CanDebugNetworkPhysicsPrediction

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 810 · prototype

```
bool Chaos::FPhysicsSolverBase::CanDebugNetworkPhysicsPrediction()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396466)

Комментарий исходника

```
Check if we can enable debugging informations for network physics
```

<a id="sym-1405610"></a>

## Chaos::FPhysicsSolverBase::IsNetworkPhysicsPredictionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 813 · function

```
bool Chaos::FPhysicsSolverBase::IsNetworkPhysicsPredictionEnabled()
```

AST · строки 813–817

```
815 Объявляет — const bool NetworkPhysicsEnabled = FChaosSolversModule::GetModule()->GetSettingsProvider().GetPhysicsPredictionEnabled();
816 Возвращает NetworkPhysicsEnabled
```

<a id="sym-1405611"></a>

## Chaos::FPhysicsSolverBase::GetPhysicsHistoryTimeLength

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 820 · function

```
float Chaos::FPhysicsSolverBase::GetPhysicsHistoryTimeLength()
```

AST · строки 820–824

```
822 Объявляет — const float PhysicsHistoryTimeLength = FChaosSolversModule::GetModule()->GetSettingsProvider().GetPhysicsHistoryTimeLength();
823 Возвращает PhysicsHistoryTimeLength
```

<a id="sym-1405612"></a>

## Chaos::FPhysicsSolverBase::GetPhysicsHistoryCount

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 827 · function

```
int32 Chaos::FPhysicsSolverBase::GetPhysicsHistoryCount()
```

AST · строки 827–831

```
829 Объявляет — const int32 PhysicsHistoryCount = FChaosSolversModule::GetModule()->GetSettingsProvider().GetPhysicsHistoryCount();
830 Возвращает PhysicsHistoryCount
```

<a id="sym-1405613"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorPositionThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 833 · function

```
bool Chaos::FPhysicsSolverBase::GetResimulationErrorPositionThresholdEnabled()
```

AST · строки 833–837

```
835 Объявляет — const bool ResimulationErrorPositionThresholdEnabled = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorPositionThresholdEnabled();
836 Возвращает ResimulationErrorPositionThresholdEnabled
```

<a id="sym-1405614"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorPositionThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 839 · function

```
float Chaos::FPhysicsSolverBase::GetResimulationErrorPositionThreshold()
```

AST · строки 839–843

```
841 Объявляет — const float ResimulationErrorPositionThreshold = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorPositionThreshold();
842 Возвращает ResimulationErrorPositionThreshold
```

<a id="sym-1405615"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorRotationThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 845 · function

```
bool Chaos::FPhysicsSolverBase::GetResimulationErrorRotationThresholdEnabled()
```

AST · строки 845–849

```
847 Объявляет — const bool ResimulationErrorRotationThresholdEnabled = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorRotationThresholdEnabled();
848 Возвращает ResimulationErrorRotationThresholdEnabled
```

<a id="sym-1405616"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorRotationThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 851 · function

```
float Chaos::FPhysicsSolverBase::GetResimulationErrorRotationThreshold()
```

AST · строки 851–855

```
853 Объявляет — const float ResimulationErrorRotationThreshold = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorRotationThreshold();
854 Возвращает ResimulationErrorRotationThreshold
```

<a id="sym-1405617"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorLinearVelocityThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 857 · function

```
bool Chaos::FPhysicsSolverBase::GetResimulationErrorLinearVelocityThresholdEnabled()
```

AST · строки 857–861

```
859 Объявляет — const bool ResimulationErrorLinearVelocityThresholdEnabled = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorLinearVelocityThresholdEnabled();
860 Возвращает ResimulationErrorLinearVelocityThresholdEnabled
```

<a id="sym-1405618"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorLinearVelocityThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 863 · function

```
float Chaos::FPhysicsSolverBase::GetResimulationErrorLinearVelocityThreshold()
```

AST · строки 863–867

```
865 Объявляет — const float ResimulationErrorLinearVelocityThreshold = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorLinearVelocityThreshold();
866 Возвращает ResimulationErrorLinearVelocityThreshold
```

<a id="sym-1405619"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorAngularVelocityThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 869 · function

```
bool Chaos::FPhysicsSolverBase::GetResimulationErrorAngularVelocityThresholdEnabled()
```

AST · строки 869–873

```
871 Объявляет — const bool ResimulationErrorAngularVelocityThresholdEnabled = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorAngularVelocityThresholdEnabled();
872 Возвращает ResimulationErrorAngularVelocityThresholdEnabled
```

<a id="sym-1405620"></a>

## Chaos::FPhysicsSolverBase::GetResimulationErrorAngularVelocityThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 875 · function

```
float Chaos::FPhysicsSolverBase::GetResimulationErrorAngularVelocityThreshold()
```

AST · строки 875–879

```
877 Объявляет — const float ResimulationErrorAngularVelocityThreshold = FChaosSolversModule::GetModule()->GetSettingsProvider().GetResimulationErrorAngularVelocityThreshold();
878 Возвращает ResimulationErrorAngularVelocityThreshold
```

<a id="sym-1405621"></a>

## Chaos::FPhysicsSolverBase::NetworkPhysicsInterpolationLerp

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 882 · prototype

```
float Chaos::FPhysicsSolverBase::NetworkPhysicsInterpolationLerp()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396467)

Комментарий исходника

```
Return the interpolation lerp in case the resim is off
```

<a id="sym-1405622"></a>

## Chaos::FPhysicsSolverBase::IsStandaloneSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 885 · function

```
bool Chaos::FPhysicsSolverBase::IsStandaloneSolver() const
```

AST · строки 885–885

```
885 Возвращает bIsStandaloneSolver
```

<a id="sym-1405623"></a>

## Chaos::FPhysicsSolverBase::SetStandaloneSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 888 · function

```
void Chaos::FPhysicsSolverBase::SetStandaloneSolver(const bool bStandaloneSolver)
```

Выполняет присваивание bIsStandaloneSolver из bStandaloneSolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 888–888

```
888 Записывает в bIsStandaloneSolver значение bStandaloneSolver
```

<a id="sym-1405624"></a>

## Chaos::FPhysicsSolverBase::FPhysicsSolverBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 901 · prototype

```
Chaos::FPhysicsSolverBase::FPhysicsSolverBase(const EMultiBufferMode BufferingModeIn,const EThreadingModeTemp InThreadingMode,UObject * InOwner,FReal AsyncDt)
```

Комментарий исходника

```
Protected construction so callers still have to go through the module to create new instances
```

<a id="sym-1405625"></a>

## Chaos::FPhysicsSolverBase::~FPhysicsSolverBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 904 · prototype

```
Chaos::FPhysicsSolverBase::~FPhysicsSolverBase()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396493)

Комментарий исходника

```
Only allow construction with valid parameters as well as restricting to module construction
```

<a id="sym-1405626"></a>

## Chaos::FPhysicsSolverBase::DestroySolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 906 · prototype

```
void Chaos::FPhysicsSolverBase::DestroySolver(FPhysicsSolverBase & InSolver)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396494)

<a id="sym-1405627"></a>

## Chaos::FPhysicsSolverBase::FPhysicsSolverBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 908 · prototype

```
Chaos::FPhysicsSolverBase::FPhysicsSolverBase()
```

Явное объявление · строки 908–908

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405628"></a>

## Chaos::FPhysicsSolverBase::FPhysicsSolverBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 909 · prototype

```
Chaos::FPhysicsSolverBase::FPhysicsSolverBase(const FPhysicsSolverBase & InCopy)
```

Явное объявление · строки 909–909

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405629"></a>

## Chaos::FPhysicsSolverBase::FPhysicsSolverBase

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 910 · prototype

```
Chaos::FPhysicsSolverBase::FPhysicsSolverBase(FPhysicsSolverBase && InSteal)
```

Явное объявление · строки 910–910

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405630"></a>

## Chaos::FPhysicsSolverBase::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 911 · prototype

```
FPhysicsSolverBase & Chaos::FPhysicsSolverBase::operator =(const FPhysicsSolverBase & InCopy)
```

Явное объявление · строки 911–911

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405631"></a>

## Chaos::FPhysicsSolverBase::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 912 · prototype

```
FPhysicsSolverBase & Chaos::FPhysicsSolverBase::operator =(FPhysicsSolverBase && InSteal)
```

Явное объявление · строки 912–912

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405632"></a>

## Chaos::FPhysicsSolverBase::PrepareAdvanceBy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 914 · prototype

```
void Chaos::FPhysicsSolverBase::PrepareAdvanceBy(const FReal Dt)
```

Явное объявление · строки 914–914

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405633"></a>

## Chaos::FPhysicsSolverBase::AdvanceSolverBy

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 915 · prototype

```
void Chaos::FPhysicsSolverBase::AdvanceSolverBy(const FSubStepInfo & SubStepInfo=FSubStepInfo ())
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405634"></a>

## Chaos::FPhysicsSolverBase::PushPhysicsState

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 916 · prototype

```
void Chaos::FPhysicsSolverBase::PushPhysicsState(const FReal Dt,const int32 NumSteps,const int32 NumExternalSteps)
```

Явное объявление · строки 916–916

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405635"></a>

## Chaos::FPhysicsSolverBase::ProcessPushedData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 917 · prototype

```
void Chaos::FPhysicsSolverBase::ProcessPushedData_Internal(FPushPhysicsData & PushDataArray)
```

Явное объявление · строки 917–917

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405636"></a>

## Chaos::FPhysicsSolverBase::SetExternalTimestampConsumed_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 918 · prototype

```
void Chaos::FPhysicsSolverBase::SetExternalTimestampConsumed_Internal(const int32 Timestamp)
```

Явное объявление · строки 918–918

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405637"></a>

## Chaos::FPhysicsSolverBase::OnDebugNameChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 921 · function

```
void Chaos::FPhysicsSolverBase::OnDebugNameChanged()
```

AST · строки 921–921

```
921 Пустое тело функции.
```

<a id="sym-1405638"></a>

## Chaos::FPhysicsSolverBase::RegisterSimCallbackObject_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 961 · function

```
void Chaos::FPhysicsSolverBase::RegisterSimCallbackObject_External(ISimCallbackObject * SimCallbackObject)
```

AST · строки 961–973

```
963 Вызывает ensure(SimCallbackObject->Solver == nullptr)
964 Вызывает SimCallbackObject->SetSolver_External(this)
967 Если (SimCallbackObject->HasOption(ESimCallbackOptions::InjectInputsExternal))
969   Вызывает InjectInputsWatchers_External.Add(SimCallbackObject)
972 Вызывает MarshallingManager.RegisterSimCallbackObject_External(SimCallbackObject)
```

<a id="sym-1405639"></a>

## Chaos::FPhysicsSolverBase::GetExternalDataLock_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1027 · function

```
FPhysSceneLock & Chaos::FPhysicsSolverBase::GetExternalDataLock_External() const
```

Границы Ctags · строки 1027–1027

```
1027 Возвращает *ExternalDataLock_External
```

<a id="sym-1405640"></a>

## Chaos::FPhysicsSolverBase::GetInternalDataLock

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1030 · function

```
UE_INTERNAL FPhysSceneLock & Chaos::FPhysicsSolverBase::GetInternalDataLock() const
```

Границы Ctags · строки 1030–1033

```
1032 Возвращает *InternalDataLock
```

<a id="sym-1405641"></a>

## Chaos::FPhysicsSolverBase::TrackGTParticle_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1038 · prototype

```
void Chaos::FPhysicsSolverBase::TrackGTParticle_External(FGeometryParticle & Particle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396502)

<a id="sym-1405642"></a>

## Chaos::FPhysicsSolverBase::ClearGTParticle_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1039 · prototype

```
void Chaos::FPhysicsSolverBase::ClearGTParticle_External(FGeometryParticle & Particle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396503)

<a id="sym-1405643"></a>

## Chaos::FPhysicsSolverBase::SetStealAdvanceTasks_ForTesting

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1049 · prototype

```
void Chaos::FPhysicsSolverBase::SetStealAdvanceTasks_ForTesting(bool bInStealAdvanceTasksForTesting)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396500)

<a id="sym-1405644"></a>

## Chaos::FPhysicsSolverBase::PopAndExecuteStolenAdvanceTask_ForTesting

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1050 · prototype

```
void Chaos::FPhysicsSolverBase::PopAndExecuteStolenAdvanceTask_ForTesting()
```

[Разбор связанной реализации](symbols-1397.md#sym-1396501)

<a id="sym-1405645"></a>

## Chaos::FPhysicsSolverBase::GetChaosVDContextData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1058 · function

```
FChaosVDContext & Chaos::FPhysicsSolverBase::GetChaosVDContextData()
```

Границы Ctags · строки 1058–1061

```
1060 Возвращает CVDContextData
```

<a id="sym-1405646"></a>

## Chaos::FPhysicsSolverBase::SetDebugDrawScene

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PhysicsSolverBase.h, строка 1066 · prototype

```
void Chaos::FPhysicsSolverBase::SetDebugDrawScene(const ChaosDD::Private::FChaosDDScenePtr & InCDDScene)
```

Явное объявление · строки 1066–1066

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1405647"></a>

## Chaos::Private::TPoolBackedItemAdapter::GetArrayIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 16 · function

```
int32 Chaos::Private::TPoolBackedItemAdapter::GetArrayIndex(const T & Item)
```

Возвращает результат Item.GetArrayIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает Item.GetArrayIndex()
```

<a id="sym-1405648"></a>

## Chaos::Private::TPoolBackedItemAdapter::SetArrayIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 17 · function

```
void Chaos::Private::TPoolBackedItemAdapter::SetArrayIndex(T & Item,const int32 Index)
```

Возвращает результат Item.SetArrayIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает Item.SetArrayIndex(Index)
```

<a id="sym-1405649"></a>

## Chaos::Private::TPoolBackedItemAdapter::TrashItem

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 21 · function

```
void Chaos::Private::TPoolBackedItemAdapter::TrashItem(T & Item)
```

Передаёт управление Item.Trash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Item.Trash()
```

<a id="sym-1405650"></a>

## Chaos::Private::TPoolBackedItemAdapter::ReuseItem

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 26 · function

```
void Chaos::Private::TPoolBackedItemAdapter::ReuseItem(T & Item,TArgs &&...Args)
```

AST · строки 26–26

```
26 Вызывает Item.Reuse(Forward<TArgs>(Args)...)
```

<a id="sym-1405651"></a>

## Chaos::Private::TPoolBackedArray::TPoolBackedArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 46 · function

```
Chaos::Private::TPoolBackedArray::TPoolBackedArray(const int32 NumItemsPerBlock)
```

AST · строки 46–49

```
47 Инициализирует — : Pool(NumItemsPerBlock)
48 Пустое тело функции.
```

<a id="sym-1405652"></a>

## Chaos::Private::TPoolBackedArray::Alloc

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 52 · function

```
FItemPtr Chaos::Private::TPoolBackedArray::Alloc(TArgs &&...Args)
```

AST · строки 52–72

```
54 Объявляет — FItemPtr Item = nullptr;
57 Если (!FreeItems.IsEmpty())
59   Записывает в Item значение FreeItems.Pop(EAllowShrinking::No)
60   Вызывает FItemAdapter::ReuseItem(*Item, Forward<TArgs>(Args)...)
62 Иначе
64   Записывает в Item значение Pool.Alloc(Forward<TArgs>(Args)...)
68 Объявляет — const int32 Index = Items.Add(Item);
69 Вызывает FItemAdapter::SetArrayIndex(*Item, Index)
71 Возвращает Item
```

<a id="sym-1405653"></a>

## Chaos::Private::TPoolBackedArray::Free

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 74 · function

```
void Chaos::Private::TPoolBackedArray::Free(FItemPtr Item)
```

AST · строки 74–94

```
76 Если (Item != nullptr)
79   Объявляет — const int32 Index = FItemAdapter::GetArrayIndex(*Item);
80   Вызывает check(Items[Index] == Item)
81   Вызывает Items.RemoveAtSwap(Index, EAllowShrinking::No)
82   Вызывает FItemAdapter::SetArrayIndex(*Item, INDEX_NONE)
85   Если (Index < Items.Num())
87     Вызывает FItemAdapter::SetArrayIndex(*Items[Index], Index)
91   Вызывает FItemAdapter::TrashItem(*Item)
92   Вызывает FreeItems.Add(Item)
```

<a id="sym-1405654"></a>

## Chaos::Private::TPoolBackedArray::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 96 · function

```
void Chaos::Private::TPoolBackedArray::Reset()
```

AST · строки 96–112

```
98 Цикл — for (int32 Index = Num() - 1; Index >= 0; --Index)
100   Вызывает Free(Items[Index])
104 Перебор — for (FItemPtr Item : FreeItems)
106   Вызывает Pool.Free(Item)
108 Вызывает FreeItems.Reset()
110 Вызывает check(Items.Num() == 0)
111 Вызывает check(Pool.GetNumAllocated() == 0)
```

<a id="sym-1405655"></a>

## Chaos::Private::TPoolBackedArray::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 114 · function

```
int32 Chaos::Private::TPoolBackedArray::Num() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Items.Num()
```

<a id="sym-1405656"></a>

## Chaos::Private::TPoolBackedArray::IsEmpty

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 119 · function

```
bool Chaos::Private::TPoolBackedArray::IsEmpty() const
```

AST · строки 119–122

```
121 Возвращает (Num() == 0)
```

<a id="sym-1405657"></a>

## Chaos::Private::TPoolBackedArray::Reserve

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 124 · function

```
void Chaos::Private::TPoolBackedArray::Reserve(const int32 Size)
```

AST · строки 124–129

```
126 Вызывает Items.Reserve(Size)
127 Вызывает FreeItems.Reserve(Size)
128 Вызывает Pool.ReserveItems(Size)
```

<a id="sym-1405658"></a>

## Chaos::Private::TPoolBackedArray::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 131 · function

```
FItemPtr Chaos::Private::TPoolBackedArray::operator [](const int32 Index)
```

Возвращает результат индексирования Items значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Items.

AST · строки 131–134

```
133 Возвращает Items[Index]
```

<a id="sym-1405659"></a>

## Chaos::Private::TPoolBackedArray::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 136 · function

```
const FItemPtr Chaos::Private::TPoolBackedArray::operator [](const int32 Index) const
```

Возвращает результат индексирования Items значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Items.

AST · строки 136–139

```
138 Возвращает Items[Index]
```

<a id="sym-1405660"></a>

## Chaos::Private::TPoolBackedArray::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 141 · function

```
FRangedForIterator Chaos::Private::TPoolBackedArray::begin()
```

Возвращает результат Items.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Items.begin()
```

<a id="sym-1405661"></a>

## Chaos::Private::TPoolBackedArray::end

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 146 · function

```
FRangedForIterator Chaos::Private::TPoolBackedArray::end()
```

Возвращает результат Items.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Items.end()
```

<a id="sym-1405662"></a>

## Chaos::Private::TPoolBackedArray::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 151 · function

```
FRangedForConstIterator Chaos::Private::TPoolBackedArray::begin() const
```

Возвращает результат Items.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает Items.begin()
```

<a id="sym-1405663"></a>

## Chaos::Private::TPoolBackedArray::end

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 156 · function

```
FRangedForConstIterator Chaos::Private::TPoolBackedArray::end() const
```

Возвращает результат Items.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает Items.end()
```

<a id="sym-1405664"></a>

## Chaos::Private::TPoolBackedArray::SortFreeLists

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 161 · function

```
void Chaos::Private::TPoolBackedArray::SortFreeLists()
```

AST · строки 161–166

```
163 Вызывает FreeItems.Sort([](const FItem& L, const FItem& R) { return &L < &R; })
```

<a id="sym-1405665"></a>

## Chaos::Private::TPoolBackedArray::SortFreeLists::__anoned8fdce30102

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/PoolBackedArray.h, строка 163 · function

```
Chaos::Private::TPoolBackedArray::SortFreeLists::__anoned8fdce30102(const FItem& L, const FItem& R)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — []
163 Возвращает &L < &R
```

<a id="sym-1405666"></a>

## Chaos::Private::FScratchBuffer::FScratchBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 24 · function

```
Chaos::Private::FScratchBuffer::FScratchBuffer()
```

AST · строки 24–29

```
25 Инициализирует — : BufferNext(nullptr) , BufferBegin(nullptr) , BufferEnd(nullptr)
28 Пустое тело функции.
```

<a id="sym-1405667"></a>

## Chaos::Private::FScratchBuffer::~FScratchBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 31 · function

```
Chaos::Private::FScratchBuffer::~FScratchBuffer()
```

Передаёт управление DestroyBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает DestroyBuffer()
```

<a id="sym-1405668"></a>

## Chaos::Private::FScratchBuffer::BufferSize

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 36 · function

```
size_t Chaos::Private::FScratchBuffer::BufferSize() const
```

AST · строки 36–40

```
39 Возвращает BufferEnd - BufferBegin
```

<a id="sym-1405669"></a>

## Chaos::Private::FScratchBuffer::Empty

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 42 · function

```
void Chaos::Private::FScratchBuffer::Empty()
```

Передаёт управление DestroyBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает DestroyBuffer()
```

<a id="sym-1405670"></a>

## Chaos::Private::FScratchBuffer::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 47 · function

```
void Chaos::Private::FScratchBuffer::Reset(const size_t InMaxBytes)
```

AST · строки 47–54

```
49 Если (InMaxBytes > BufferSize())
51   Вызывает CreateBuffer(InMaxBytes)
53 Записывает в BufferNext значение BufferBegin
```

<a id="sym-1405671"></a>

## Chaos::Private::FScratchBuffer::AllocUninitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 56 · function

```
T * Chaos::Private::FScratchBuffer::AllocUninitialized()
```

AST · строки 56–62

```
58 Операция — static_assert(std::is_trivially_destructible_v<T>, "FScratchBuffer only supports trivially destructible types");
60 Объявляет — void* Address = AllocAligned(sizeof(T), alignof(T));
61 Возвращает (T*)Address
```

<a id="sym-1405672"></a>

## Chaos::Private::FScratchBuffer::AllocArrayUninitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 64 · function

```
T * Chaos::Private::FScratchBuffer::AllocArrayUninitialized(const int32 Num)
```

AST · строки 64–71

```
66 Операция — static_assert(std::is_trivially_destructible_v<T>, "FScratchBuffer only supports trivially destructible types");
68 Объявляет — const size_t AlignedSize = Align(sizeof(T), alignof(T));
69 Объявляет — void* Address = AllocAligned(Num * AlignedSize, alignof(T));
70 Возвращает (T*)Address
```

<a id="sym-1405673"></a>

## Chaos::Private::FScratchBuffer::Alloc

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 73 · function

```
T * Chaos::Private::FScratchBuffer::Alloc(TArgs...Args)
```

AST · строки 73–81

```
75 Объявляет — T* Object = AllocUninitialized<T>();
76 Если (Object != nullptr)
78   Операция — new(Object) T(Args...)
80 Возвращает Object
```

<a id="sym-1405674"></a>

## Chaos::Private::FScratchBuffer::AllocArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 83 · function

```
T * Chaos::Private::FScratchBuffer::AllocArray(const int32 Num,TArgs...Args)
```

AST · строки 83–94

```
85 Объявляет — T* Objects = AllocArrayUninitialized<T>(Num);
86 Если (Objects != nullptr)
88   Цикл — for (int32 Index = 0; Index < Num; ++Index)
90     Операция — new(&Objects[Index]) T(Args...)
93 Возвращает Objects
```

<a id="sym-1405675"></a>

## Chaos::Private::FScratchBuffer::AllocAligned

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 98 · function

```
void * Chaos::Private::FScratchBuffer::AllocAligned(const size_t InSize,const size_t InAlign)
```

AST · строки 98–110

```
100 Объявляет — uint8* const Address = Align(BufferNext, InAlign);
102 Объявляет — uint8* const NewBufferNext = Address + InSize;
103 Если (NewBufferNext <= BufferEnd)
105   Записывает в BufferNext значение NewBufferNext
106   Возвращает Address
109 Возвращает nullptr
```

<a id="sym-1405676"></a>

## Chaos::Private::FScratchBuffer::CreateBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 112 · function

```
void Chaos::Private::FScratchBuffer::CreateBuffer(const int32 InMaxBytes)
```

AST · строки 112–135

```
114 Вызывает CheckSentinel()
116 Если (InMaxBytes != BufferSize())
118   Вызывает DestroyBuffer()
120   Если (InMaxBytes > 0)
123     Записывает в BufferBegin значение new uint8[InMaxBytes + sizeof(SentinelValue)]
126   Если (BufferBegin != nullptr)
128     Записывает в BufferEnd значение BufferBegin + InMaxBytes
131   Вызывает InitSentinel()
134 Записывает в BufferNext значение BufferBegin
```

<a id="sym-1405677"></a>

## Chaos::Private::FScratchBuffer::DestroyBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 137 · function

```
void Chaos::Private::FScratchBuffer::DestroyBuffer()
```

AST · строки 137–149

```
139 Вызывает CheckSentinel()
141 Если (BufferBegin != nullptr)
143   Операция — delete[] BufferBegin
146 Записывает в BufferBegin значение nullptr
147 Записывает в BufferEnd значение nullptr
148 Записывает в BufferNext значение nullptr
```

<a id="sym-1405678"></a>

## Chaos::Private::FScratchBuffer::Sentinel

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 151 · function

```
size_t * Chaos::Private::FScratchBuffer::Sentinel()
```

AST · строки 151–154

```
153 Возвращает (size_t*)BufferEnd
```

<a id="sym-1405679"></a>

## Chaos::Private::FScratchBuffer::InitSentinel

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 156 · function

```
void Chaos::Private::FScratchBuffer::InitSentinel()
```

AST · строки 156–162

```
158 Если (Sentinel() != nullptr)
160   Записывает в *Sentinel() значение SentinelValue
```

<a id="sym-1405680"></a>

## Chaos::Private::FScratchBuffer::CheckSentinel

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/ScratchBuffer.h, строка 164 · function

```
void Chaos::Private::FScratchBuffer::CheckSentinel()
```

AST · строки 164–172

```
166 Ветка препроцессора — #if CHAOS_SCRATCHBUFFER_CHECKSENTINEL
167   Если (Sentinel() != nullptr)
169     Вызывает check(*Sentinel() == SentinelValue)
```

<a id="sym-1405681"></a>

## Chaos::TCArray::MakeFull

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 52 · function

```
TCArray<T,N> Chaos::TCArray::MakeFull()
```

AST · строки 52–55

```
54 Возвращает TCArray<T, N>(N)
```

<a id="sym-1405682"></a>

## Chaos::TCArray::MakeEmpty

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 57 · function

```
TCArray<T,N> Chaos::TCArray::MakeEmpty()
```

AST · строки 57–60

```
59 Возвращает TCArray<T, N>(0)
```

<a id="sym-1405683"></a>

## Chaos::TCArray::TCArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 62 · function

```
Chaos::TCArray::TCArray()
```

AST · строки 62–64

```
62 Инициализирует — : NumElements(0)
63 Пустое тело функции.
```

<a id="sym-1405684"></a>

## Chaos::TCArray::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 66 · function

```
int32 Chaos::TCArray::Num() const
```

AST · строки 66–71

```
68 Вызывает CheckSentinels()
70 Возвращает NumElements
```

<a id="sym-1405685"></a>

## Chaos::TCArray::Max

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 73 · function

```
int32 Chaos::TCArray::Max() const
```

AST · строки 73–78

```
75 Вызывает CheckSentinels()
77 Возвращает MaxElements
```

<a id="sym-1405686"></a>

## Chaos::TCArray::IsEmpty

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 80 · function

```
bool Chaos::TCArray::IsEmpty() const
```

AST · строки 80–85

```
82 Вызывает CheckSentinels()
84 Возвращает NumElements == 0
```

<a id="sym-1405687"></a>

## Chaos::TCArray::IsFull

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 87 · function

```
bool Chaos::TCArray::IsFull() const
```

AST · строки 87–92

```
89 Вызывает CheckSentinels()
91 Возвращает NumElements == MaxElements
```

<a id="sym-1405688"></a>

## Chaos::TCArray::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 94 · function

```
ElementType & Chaos::TCArray::operator [](const int32 Index)
```

Границы Ctags · строки 94–100

```
96 Вызывает check(Index < NumElements)
97 Вызывает CheckSentinels()
99 Возвращает Elements[Index]
```

<a id="sym-1405689"></a>

## Chaos::TCArray::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 102 · function

```
const ElementType & Chaos::TCArray::operator [](const int32 Index) const
```

Границы Ctags · строки 102–108

```
104 Вызывает check(Index < NumElements)
105 Вызывает CheckSentinels()
107 Возвращает Elements[Index]
```

<a id="sym-1405690"></a>

## Chaos::TCArray::SetNum

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 114 · function

```
void Chaos::TCArray::SetNum(const int32 InNum)
```

AST · строки 114–120

```
116 Вызывает check(InNum <= MaxElements)
117 Вызывает CheckSentinels()
119 Записывает в NumElements значение InNum
```

<a id="sym-1405691"></a>

## Chaos::TCArray::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 126 · function

```
void Chaos::TCArray::Reset()
```

AST · строки 126–131

```
128 Вызывает CheckSentinels()
130 Записывает в NumElements значение 0
```

<a id="sym-1405692"></a>

## Chaos::TCArray::Empty

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 137 · function

```
void Chaos::TCArray::Empty()
```

AST · строки 137–142

```
139 Вызывает CheckSentinels()
141 Записывает в NumElements значение 0
```

<a id="sym-1405693"></a>

## Chaos::TCArray::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 148 · function

```
int32 Chaos::TCArray::Add()
```

Возвращает результат AddUninitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает AddUninitialized()
```

<a id="sym-1405694"></a>

## Chaos::TCArray::AddUninitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 156 · function

```
int32 Chaos::TCArray::AddUninitialized()
```

AST · строки 156–162

```
158 Вызывает check(NumElements < MaxElements)
159 Вызывает CheckSentinels()
161 Возвращает NumElements++
```

<a id="sym-1405695"></a>

## Chaos::TCArray::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 167 · function

```
int32 Chaos::TCArray::Add(const ElementType & V)
```

AST · строки 167–175

```
169 Вызывает check(NumElements < MaxElements)
171 Записывает в Elements[NumElements] значение V
173 Вызывает CheckSentinels()
174 Возвращает NumElements++
```

<a id="sym-1405696"></a>

## Chaos::TCArray::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 180 · function

```
int32 Chaos::TCArray::Add(ElementType && V)
```

AST · строки 180–188

```
182 Вызывает check(NumElements < MaxElements)
184 Записывает в Elements[NumElements] значение MoveTemp(V)
186 Вызывает CheckSentinels()
187 Возвращает NumElements++
```

<a id="sym-1405697"></a>

## Chaos::TCArray::Emplace

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 193 · function

```
int32 Chaos::TCArray::Emplace(ElementType && V)
```

AST · строки 193–200

```
195 Объявляет — const int32 Index = Add(MoveTemp(V));
197 Вызывает CheckSentinels()
199 Возвращает Index
```

<a id="sym-1405698"></a>

## Chaos::TCArray::RemoveAt

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 206 · function

```
void Chaos::TCArray::RemoveAt(const int32 Index)
```

AST · строки 206–218

```
208 Вызывает check(Index < NumElements)
209 Вызывает CheckSentinels()
211 Цикл — for (int32 MoveIndex = Index; MoveIndex < NumElements - 1; ++MoveIndex)
213   Записывает в Elements[MoveIndex] значение MoveTemp(Elements[MoveIndex + 1])
215 Операция — --NumElements
217 Вызывает CheckSentinels()
```

<a id="sym-1405699"></a>

## Chaos::TCArray::RemoveAtSwap

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 224 · function

```
void Chaos::TCArray::RemoveAtSwap(const int32 Index)
```

AST · строки 224–236

```
226 Вызывает check(Index < NumElements)
227 Вызывает CheckSentinels()
229 Если (Index < NumElements - 1)
231   Записывает в Elements[Index] значение MoveTemp(Elements[NumElements - 1])
233 Операция — --NumElements
235 Вызывает CheckSentinels()
```

<a id="sym-1405700"></a>

## Chaos::TCArray::GetData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 238 · function

```
ElementType * Chaos::TCArray::GetData()
```

AST · строки 238–243

```
240 Вызывает CheckSentinels()
242 Возвращает &Elements[0]
```

<a id="sym-1405701"></a>

## Chaos::TCArray::GetData

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 245 · function

```
const ElementType * Chaos::TCArray::GetData() const
```

AST · строки 245–250

```
247 Вызывает CheckSentinels()
249 Возвращает &Elements[0]
```

<a id="sym-1405702"></a>

## Chaos::TCArray::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 252 · function

```
ElementType * Chaos::TCArray::begin()
```

AST · строки 252–257

```
254 Вызывает CheckSentinels()
256 Возвращает &Elements[0]
```

<a id="sym-1405703"></a>

## Chaos::TCArray::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 259 · function

```
const ElementType * Chaos::TCArray::begin() const
```

AST · строки 259–264

```
261 Вызывает CheckSentinels()
263 Возвращает &Elements[0]
```

<a id="sym-1405704"></a>

## Chaos::TCArray::end

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 266 · function

```
ElementType * Chaos::TCArray::end()
```

AST · строки 266–271

```
268 Вызывает CheckSentinels()
270 Возвращает &Elements[NumElements]
```

<a id="sym-1405705"></a>

## Chaos::TCArray::end

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 273 · function

```
const ElementType * Chaos::TCArray::end() const
```

AST · строки 273–278

```
275 Вызывает CheckSentinels()
277 Возвращает &Elements[NumElements]
```

<a id="sym-1405706"></a>

## Chaos::TCArray::TCArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 281 · function

```
Chaos::TCArray::TCArray(int32 InNumElements)
```

AST · строки 281–285

```
282 Инициализирует — : NumElements(InNumElements)
284 Вызывает check(Num() <= Max())
```

<a id="sym-1405707"></a>

## Chaos::TCArray::CheckSentinels

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 289 · function

```
void Chaos::TCArray::CheckSentinels() const
```

AST · строки 289–297

```
291 Ветка препроцессора — #if CHAOS_CARRAY_SENTINEL
292   Если (!ensureAlways(Sentinel0 == SentinelValue) || !ensureAlways(Sentinel1 == SentinelValue) || !ensureAlways(Sentinel2 == SentinelValue))
294     Вызывает UE_LOGF(LogChaos, Fatal, "TCArray Sentinel(s) Corrupted: 0x%08x, 0x%08x, 0x%08x [Expected 0x%08x]", Sentinel0, Sentinel1, Sentinel2, SentinelValue)
```

<a id="sym-1405708"></a>

## Chaos::TCArray::IF_CHAOS_CARRAY_SENTINEL

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 299 · prototype

```
Chaos::TCArray::IF_CHAOS_CARRAY_SENTINEL(int32 Sentinel0=SentinelValue)
```

[Одноимённые определения макроса](macros.md#macro-623)

<a id="sym-1405709"></a>

## Chaos::TCArray::IF_CHAOS_CARRAY_SENTINEL

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 304 · prototype

```
Chaos::TCArray::IF_CHAOS_CARRAY_SENTINEL(int32 Sentinel1=SentinelValue)
```

[Одноимённые определения макроса](macros.md#macro-623)

<a id="sym-1405710"></a>

## Chaos::TCArray::IF_CHAOS_CARRAY_SENTINEL

Source/Runtime/Experimental/Chaos/Public/Chaos/Framework/UncheckedArray.h, строка 308 · prototype

```
Chaos::TCArray::IF_CHAOS_CARRAY_SENTINEL(int32 Sentinel2=SentinelValue)
```

[Одноимённые определения макроса](macros.md#macro-623)

<a id="sym-1405711"></a>

## Chaos::FGeomGJKHelperSIMD::FGeomGJKHelperSIMD

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 51 · function

```
Chaos::FGeomGJKHelperSIMD::FGeomGJKHelperSIMD(const T & Geom)
```

AST · строки 51–53

```
52 Инициализирует — : Geometry(&Geom), Margin(Geom.GetMarginf()), Radius(Geom.GetRadiusf()), Func(&SupportCoreSimd<T>)
53 Пустое тело функции.
```

<a id="sym-1405712"></a>

## Chaos::FGeomGJKHelperSIMD::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 55 · function

```
FRealSingle Chaos::FGeomGJKHelperSIMD::GetRadius() const
```

AST · строки 55–55

```
55 Возвращает Radius
```

<a id="sym-1405713"></a>

## Chaos::FGeomGJKHelperSIMD::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 56 · function

```
FRealSingle Chaos::FGeomGJKHelperSIMD::GetMargin() const
```

AST · строки 56–56

```
56 Возвращает Margin
```

<a id="sym-1405714"></a>

## Chaos::FGeomGJKHelperSIMD::GetRadiusf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 57 · function

```
FRealSingle Chaos::FGeomGJKHelperSIMD::GetRadiusf() const
```

AST · строки 57–57

```
57 Возвращает Radius
```

<a id="sym-1405715"></a>

## Chaos::FGeomGJKHelperSIMD::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 58 · function

```
FRealSingle Chaos::FGeomGJKHelperSIMD::GetMarginf() const
```

AST · строки 58–58

```
58 Возвращает Margin
```

<a id="sym-1405716"></a>

## Chaos::FGeomGJKHelperSIMD::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 60 · function

```
VectorRegister4Float Chaos::FGeomGJKHelperSIMD::operator ()(const VectorRegister4Float V) const
```

Возвращает результат SupportFunction с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает SupportFunction(V)
```

<a id="sym-1405717"></a>

## Chaos::FGeomGJKHelperSIMD::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 61 · function

```
VectorRegister4Float Chaos::FGeomGJKHelperSIMD::SupportFunction(const VectorRegister4Float V) const
```

Возвращает результат Func с аргументами Geometry, Margin, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает Func(Geometry, Margin, V)
```

<a id="sym-1405718"></a>

## Chaos::FGeomGJKHelperSIMD::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 62 · function

```
VectorRegister4Float Chaos::FGeomGJKHelperSIMD::SupportFunction(const VectorRegister4Float V,FRealSingle InMargin) const
```

Возвращает результат Func с аргументами Geometry, InMargin, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает Func(Geometry, InMargin, V)
```

<a id="sym-1405719"></a>

## Chaos::FGeomGJKHelperSIMD::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 64 · function

```
VectorRegister4Float Chaos::FGeomGJKHelperSIMD::operator ()(const VectorRegister4Float AToBRotation,const VectorRegister4Float BToARotation,const VectorRegister4Float V) const
```

Возвращает результат SupportFunction с аргументами AToBRotation, BToARotation, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает SupportFunction(AToBRotation, BToARotation, V)
```

<a id="sym-1405720"></a>

## Chaos::FGeomGJKHelperSIMD::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 65 · function

```
VectorRegister4Float Chaos::FGeomGJKHelperSIMD::SupportFunction(const VectorRegister4Float AToBRotation,const VectorRegister4Float BToARotation,const VectorRegister4Float V) const
```

AST · строки 65–69

```
66 Объявляет — const VectorRegister4Float VInB = VectorQuaternionRotateVector(AToBRotation, V);
67 Объявляет — const VectorRegister4Float SupportBLocal = Func(Geometry, Margin, VInB);
68 Возвращает VectorQuaternionRotateVector(BToARotation, SupportBLocal)
```

<a id="sym-1405721"></a>

## Chaos::FGeomGJKHelperSIMD::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 73 · function

```
VectorRegister4Float Chaos::FGeomGJKHelperSIMD::SupportCoreSimd(const void * Geom,FRealSingle InMargin,const VectorRegister4Float V)
```

AST · строки 73–76

```
75 Возвращает ((const T*)Geom)->SupportCoreSimd(V, InMargin)
```

<a id="sym-1405722"></a>

## Chaos::TGJKSupportHelperSIMD::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 88 · function

```
void Chaos::TGJKSupportHelperSIMD::Support(const FGeomGJKHelperSIMD & RESTRICT A,const FGeomGJKHelperSIMD & RESTRICT B,const T & SearchDir,const T & AToBRotation,const T & BToARotation,T & OutSupportA,T & OutSupportB)
```

AST · строки 88–92

```
90 Записывает в OutSupportA значение A.SupportFunction(TMakeVectorRegisterFloatFromDouble<T>(SearchDir))
91 Записывает в OutSupportB значение B.SupportFunction(TMakeVectorRegisterFloatFromDouble<T>(AToBRotation), TMakeVectorRegisterFloatFromDouble<T>(BToARotation), TMakeVectorRegisterFloatFromDouble<T>(VectorNegate(SearchDir)))
```

<a id="sym-1405723"></a>

## Chaos::TGJKSupportHelperSIMD::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 98 · function

```
void Chaos::TGJKSupportHelperSIMD::Support(const FGeomGJKHelperSIMD & RESTRICT A,const FGeomGJKHelperSIMD & RESTRICT B,const T & SearchDir,const T & BToARotation,const T & AToBRotation,T & OutSupportA,T & OutSupportB)
```

AST · строки 98–102

```
100 Записывает в OutSupportA значение A.SupportFunction(TMakeVectorRegisterFloatFromDouble<T>(SearchDir))
101 Записывает в OutSupportB значение B.SupportFunction(TMakeVectorRegisterFloatFromDouble<T>(VectorNegate(SearchDir)))
```

<a id="sym-1405724"></a>

## Chaos::TSupportBAtOriginHelperSIMD::TSupportBAtOriginHelperSIMD

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 113 · function

```
Chaos::TSupportBAtOriginHelperSIMD::TSupportBAtOriginHelperSIMD(const FGeomGJKHelperSIMD & InB,const VectorRegister4Float & InAToBRotation,const VectorRegister4Float InBToARotation,const VectorRegister4Float & InStartPoint)
```

AST · строки 113–119

```
114 Инициализирует — : B(InB) , AToBRotation(InAToBRotation) , BToARotation(InBToARotation) , StartPoint(InStartPoint)
118 Пустое тело функции.
```

<a id="sym-1405725"></a>

## Chaos::TSupportBAtOriginHelperSIMD::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 121 · function

```
VectorRegister4Float Chaos::TSupportBAtOriginHelperSIMD::operator ()(const VectorRegister4Float & V) const
```

AST · строки 121–121

```
121 Возвращает VectorAdd(B.SupportFunction(AToBRotation, BToARotation, V), StartPoint)
```

<a id="sym-1405726"></a>

## Chaos::TSupportBAtOriginHelperSIMD::TSupportBAtOriginHelperSIMD

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 129 · function

```
Chaos::TSupportBAtOriginHelperSIMD::TSupportBAtOriginHelperSIMD(const FGeomGJKHelperSIMD & InB,const VectorRegister4Float & InAToBRotation,const VectorRegister4Float InBToARotation,const VectorRegister4Float & InStartPoint)
```

AST · строки 129–133

```
130 Инициализирует — : B(InB) , StartPoint(InStartPoint)
132 Пустое тело функции.
```

<a id="sym-1405727"></a>

## Chaos::TSupportBAtOriginHelperSIMD::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 134 · function

```
VectorRegister4Float Chaos::TSupportBAtOriginHelperSIMD::operator ()(const VectorRegister4Float & V) const
```

AST · строки 134–134

```
134 Возвращает VectorAdd(B.SupportFunction(V), StartPoint)
```

<a id="sym-1405728"></a>

## Chaos::CheckGJKIterationLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 141 · function

```
bool Chaos::CheckGJKIterationLimit(const int32 NumIterations,const ConvexTypeA & A,const ConvexTypeB & B)
```

AST · строки 141–150

```
143 Объявляет — const int32 MaxIterations = 32;
144 Объявляет — const bool bLimitExceeded = (NumIterations >= MaxIterations);
146 Вызывает CHAOS_COLLISIONERROR_CLOG(bLimitExceeded, TEXT("GJK hit iteration limit with shapes:\n    A: %s\n    B: %s"), *A.ToString(), *B.ToString())
147 Вызывает CHAOS_COLLISIONERROR_ENSURE(!bLimitExceeded)
149 Возвращает bLimitExceeded
```

<a id="sym-1405729"></a>

## Chaos::CalculateQueryMargins

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 155 · function

```
void Chaos::CalculateQueryMargins(const TGeometryA & A,const TGeometryB & B,T & outMarginA,T & outMarginB)
```

AST · строки 155–176

```
162 Объявляет — const T RadiusA = A.GetRadiusf();
163 Объявляет — const T RadiusB = B.GetRadiusf();
164 Объявляет — const bool bHasRadiusA = RadiusA > 0;
165 Объявляет — const bool bHasRadiusB = RadiusB > 0;
168 Объявляет — const T SweepMarginScale = 0.05f;
169 Объявляет — const bool bAIsSmallest = A.GetMarginf() < B.GetMarginf();
170 Объявляет — const T SweepMarginA = (bHasRadiusA || bHasRadiusB) ? 0.0f : (bAIsSmallest ? SweepMarginScale * A.GetMarginf() : 0.0f);
171 Объявляет — const T SweepMarginB = (bHasRadiusA || bHasRadiusB) ? 0.0f : (bAIsSmallest ? 0.0f : SweepMarginScale * B.GetMarginf());
174 Записывает в outMarginA значение RadiusA + SweepMarginA
175 Записывает в outMarginB значение RadiusB + SweepMarginB
```

<a id="sym-1405730"></a>

## Chaos::GJKIntersectionSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 202 · function

```
bool Chaos::GJKIntersectionSimd(const TGeometryA & RESTRICT A,const TGeometryB & RESTRICT B,const VectorRegister4Float & Translation,const VectorRegister4Float & Rotation,FRealSingle InThicknessA,const VectorRegister4Float & InitialDir)
```

AST · строки 202–206

```
204 Объявляет — const FReal EpsilonScale = FMath::Max<FReal>(A.TGeometryA::BoundingBox().Extents().Max(), B.TGeometryB::BoundingBox().Extents().Max());
205 Возвращает GJKIntersectionSimd(A, B, FRealSingle(EpsilonScale), Translation, Rotation, InThicknessA, InitialDir)
```

<a id="sym-1405731"></a>

## Chaos::GJKIntersectionSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 209 · function

```
bool Chaos::GJKIntersectionSimd(const FGeomGJKHelperSIMD & RESTRICT A,const FGeomGJKHelperSIMD & RESTRICT B,FRealSingle EpsilonScale,const T & Translation,const T & Rotation,FRealSingle InThicknessA,const T & InitialDir)
```

AST · строки 209–275

```
211 Объявляет — T V = VectorNegate(InitialDir);
212 Записывает в V значение VectorNormalizeSafe(V, MakeVectorRegisterFloatConstant(-1.f, 0.f, 0.f, 0.f))
214 Объявляет — const T AToBRotation = VectorQuaternionInverse(Rotation);
215 Объявляет — bool bTerminate;
216 Объявляет — bool bNearZero = false;
217 Объявляет — int NumIterations = 0;
218 Объявляет — T PrevDist2Simd = MakeVectorRegisterFloatConstant(FLT_MAX, FLT_MAX, FLT_MAX, FLT_MAX);
220 Объявляет — T SimplexSimd[4] = { VectorZero(), VectorZero(), VectorZero(), VectorZero() };
221 Объявляет — T BarycentricSimd;
222 Объявляет — int32 NumVerts = 0;
224 Объявляет — FRealSingle ThicknessA;
225 Объявляет — FRealSingle ThicknessB;
226 Вызывает CalculateQueryMargins(A, B, ThicknessA, ThicknessB)
227 Обновляет ThicknessA операцией += с InThicknessA
229 Записывает в EpsilonScale значение FMath::Min<FRealSingle>(EpsilonScale, 1e5f)
231 Объявляет — const FRealSingle InflationReal = ThicknessA + ThicknessB + 1e-6f * EpsilonScale;
232 Объявляет — const T Inflation = VectorSet1(InflationReal);
233 Объявляет — const T Inflation2 = VectorMultiply(Inflation, Inflation);
235 Объявляет — int32 VertexIndexA = INDEX_NONE, VertexIndexB = INDEX_NONE;
236 Тело цикла — do
238   Если (!ensure(NumIterations++ < 32))
240     Выходит из ближайшего цикла или switch — break;
242   Объявляет — const T NegVSimd = VectorNegate(V);
243   Объявляет — const T SupportASimd = A.SupportFunction(TMakeVectorRegisterFloatFromDouble<T>(NegVSimd), ThicknessA);
244   Объявляет — const T VInBSimd = VectorQuaternionRotateVector(AToBRotation, V);
245   Объявляет — const T SupportBLocalSimd = B.SupportFunction(TMakeVectorRegisterFloatFromDouble<T>(VInBSimd), ThicknessB);
246   Объявляет — const T SupportBSimd = VectorAdd(VectorQuaternionRotateVector(Rotation, SupportBLocalSimd), Translation);
247   Объявляет — const T WSimd = VectorSubtract(SupportASimd, SupportBSimd);
249   Если (::VectorMaskBits(VectorCompareGT(VectorDot3(V, WSimd), Inflation)))
251     Возвращает false
254   Записывает в SimplexSimd[NumVerts++] значение WSimd
256   Записывает в V значение VectorSimplexFindClosestToOrigin<T, false>(SimplexSimd, NumVerts, BarycentricSimd, nullptr, nullptr)
258   Объявляет — const T NewDist2Simd = VectorDot3(V, V);
259   Записывает в bNearZero значение ::VectorMaskBits(VectorCompareLT(NewDist2Simd, Inflation2)) != 0
263   Объявляет — bool bMadeProgress = ::VectorMaskBits(VectorCompareLT(NewDist2Simd, PrevDist2Simd)) != 0;
264   Записывает в bTerminate значение bNearZero || !bMadeProgress
265   Записывает в PrevDist2Simd значение NewDist2Simd
267   Если (!bTerminate)
269     Записывает в V значение VectorDivide(V, VectorSqrt(NewDist2Simd))
236 Условие продолжения — (!bTerminate)
274 Возвращает bNearZero
```

<a id="sym-1405732"></a>

## Chaos::GJKIntersectionSameSpaceSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 305 · function

```
bool Chaos::GJKIntersectionSameSpaceSimd(const TGeometryA & A,const TGeometryB & B,FRealSingle InThicknessA,const VectorRegister4Float & InitialDir)
```

AST · строки 305–371

```
307 Объявляет — VectorRegister4Float V = VectorNegate(InitialDir);
311 Объявляет — FSimplex SimplexIDs;
312 Объявляет — VectorRegister4Float Simplex[4] = { VectorZero(), VectorZero(), VectorZero(), VectorZero() };
313 Объявляет — int32 NumVerts = 0;
314 Объявляет — VectorRegister4Float Barycentric = VectorZero();
316 Объявляет — bool bTerminate;
317 Объявляет — bool bNearZero = false;
318 Объявляет — int NumIterations = 0;
319 Объявляет — VectorRegister4Float PrevDist2 = GlobalVectorConstants::BigNumber;
320 Объявляет — FRealSingle ThicknessA;
321 Объявляет — FRealSingle ThicknessB;
322 Вызывает CalculateQueryMargins(A, B, ThicknessA, ThicknessB)
323 Обновляет ThicknessA операцией += с InThicknessA
325 Объявляет — const FRealSingle Inflation = ThicknessA + ThicknessB + 1e-3f;
326 Объявляет — const FRealSingle Inflation2 = Inflation * Inflation;
328 Объявляет — VectorRegister4Float InflationSimd = VectorSet1(Inflation);
329 Объявляет — VectorRegister4Float Inflation2Simd = VectorMultiply(InflationSimd, InflationSimd);
330 Тело цикла — do
332   Если (!ensure(NumIterations++ < 32))
334     Выходит из ближайшего цикла или switch — break;
336   Объявляет — const VectorRegister4Float NegV = VectorNegate(V);
337   Объявляет — const VectorRegister4Float SupportA = A.SupportCoreSimd(NegV, ThicknessA);
338   Объявляет — const VectorRegister4Float VInB = V;
339   Объявляет — const VectorRegister4Float SupportB = B.SupportCoreSimd(VInB, ThicknessB);
340   Объявляет — const VectorRegister4Float W = VectorSubtract(SupportA, SupportB);
342   Объявляет — VectorRegister4Float VDotW = VectorDot3(V, W);
344   Если (::VectorMaskBits(VectorCompareGT(VDotW, InflationSimd)))
346     Возвращает false
349   Записывает в Simplex[NumVerts++] значение W
351   Записывает в V значение VectorSimplexFindClosestToOrigin<VectorRegister4Float, false>(Simplex, NumVerts, Barycentric, nullptr, nullptr)
352   Объявляет — const VectorRegister4Float NewDist2 = VectorDot3(V, V);
354   Записывает в bNearZero значение static_cast<bool>(::VectorMaskBits(VectorCompareGT(Inflation2Simd, NewDist2)))
358   Объявляет — const bool bMadeProgress = static_cast<bool>(::VectorMaskBits(VectorCompareGT(PrevDist2, NewDist2)));
359   Записывает в bTerminate значение bNearZero || !bMadeProgress
361   Записывает в PrevDist2 значение NewDist2
363   Если (!bTerminate)
365     Записывает в V значение VectorDivide(V, VectorSqrt(NewDist2))
330 Условие продолжения — (!bTerminate)
370 Возвращает bNearZero
```

<a id="sym-1405733"></a>

## Chaos::TGJKSimplexData::TGJKSimplexData

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 384 · function

```
Chaos::TGJKSimplexData::TGJKSimplexData()
```

AST · строки 384–386

```
385 Инициализирует — : NumVerts(0)
386 Пустое тело функции.
```

<a id="sym-1405734"></a>

## Chaos::TGJKSimplexData::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 389 · function

```
void Chaos::TGJKSimplexData::Reset()
```

Выполняет присваивание NumVerts из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 389–392

```
391 Записывает в NumVerts значение 0
```

<a id="sym-1405735"></a>

## Chaos::TGJKSimplexData::Save

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 395 · function

```
void Chaos::TGJKSimplexData::Save(const FSimplex InSimplexIDs)
```

Выполняет присваивание NumVerts из InSimplexIDs.NumVerts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–400

```
399 Записывает в NumVerts значение InSimplexIDs.NumVerts
```

<a id="sym-1405736"></a>

## Chaos::TGJKSimplexData::Restore

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 405 · function

```
void Chaos::TGJKSimplexData::Restore(const TRigidTransform<T,3> & BToATM,FSimplex & OutSimplexIDs,TVec3<T> OutSimplex[],TVec3<T> & OutV,T & OutDistance,const T Epsilon)
```

AST · строки 405–434

```
407 Если (NumVerts > 0)
409   Записывает в OutSimplexIDs.NumVerts значение NumVerts
411   Цикл — for (int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
413     Записывает в OutSimplexIDs.Idxs[VertIndex] значение VertIndex
414     Записывает в OutSimplex[VertIndex] значение As[VertIndex] - BToATM.TransformPositionNoScale(Bs[VertIndex])
417   Объявляет — const TVec3<T> V = SimplexFindClosestToOrigin(OutSimplex, OutSimplexIDs, Barycentric, As, Bs);
418   Объявляет — const T Distance = V.Size();
424   Если (Distance > Epsilon)
426     Записывает в OutV значение V / Distance
427     Записывает в OutDistance значение Distance
429   Иначе
431     Записывает в OutSimplexIDs.NumVerts значение 0
```

<a id="sym-1405737"></a>

## Chaos::TGJKSimplexData::Restore2

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 436 · function

```
void Chaos::TGJKSimplexData::Restore2(const TRigidTransform<T,3> & BToATM,int32 & OutNumVerts,TVec3<T> OutSimplex[],TVec3<T> & OutV,T & OutDistance,const T Epsilon)
```

AST · строки 436–462

```
438 Записывает в OutNumVerts значение 0
440 Если (NumVerts > 0)
442   Цикл — for (int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
444     Записывает в OutSimplex[VertIndex] значение As[VertIndex] - BToATM.TransformPositionNoScale(Bs[VertIndex])
447   Объявляет — const TVec3<T> V = SimplexFindClosestToOrigin2(OutSimplex, NumVerts, Barycentric, As, Bs);
448   Объявляет — const T DistanceSq = V.SizeSquared();
454   Если (DistanceSq > FMath::Square(Epsilon))
456     Объявляет — const T Distance = FMath::Sqrt(DistanceSq);
457     Записывает в OutNumVerts значение NumVerts
458     Записывает в OutV значение V / Distance
459     Записывает в OutDistance значение Distance
```

<a id="sym-1405738"></a>

## Chaos::FGeomGJKHelper::FGeomGJKHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 493 · function

```
Chaos::FGeomGJKHelper::FGeomGJKHelper(const T & Geom)
```

AST · строки 493–493

```
493 Инициализирует — : Geometry(&Geom), Func(&SupportCore<T>), Margin(Geom.GetMarginf())
493 Пустое тело функции.
```

<a id="sym-1405739"></a>

## Chaos::FGeomGJKHelper::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 495 · function

```
FVector Chaos::FGeomGJKHelper::SupportFunction(const FVec3 & V,int32 & VertexIndex) const
```

Возвращает результат Func с аргументами Geometry, V, nullptr, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–495

```
495 Возвращает Func(Geometry, V, nullptr, VertexIndex)
```

<a id="sym-1405740"></a>

## Chaos::FGeomGJKHelper::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 496 · function

```
FVector Chaos::FGeomGJKHelper::SupportFunction(const FVec3 & V,FReal * OutSupportDelta,int32 & VertexIndex) const
```

Возвращает результат Func с аргументами Geometry, V, OutSupportDelta, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–496

```
496 Возвращает Func(Geometry, V, OutSupportDelta, VertexIndex)
```

<a id="sym-1405741"></a>

## Chaos::FGeomGJKHelper::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 498 · function

```
FVector Chaos::FGeomGJKHelper::SupportFunction(const FRotation3 & AToBRotation,const FVec3 & V,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 498–502

```
500 Объявляет — const FVec3 VInB = AToBRotation * V;
501 Возвращает Func(Geometry, VInB, OutSupportDelta, VertexIndex)
```

<a id="sym-1405742"></a>

## Chaos::FGeomGJKHelper::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 504 · function

```
FVector Chaos::FGeomGJKHelper::SupportFunction(const FRigidTransform3 & BToATM,const FRotation3 & AToBRotation,const FVec3 & V,int32 & VertexIndex) const
```

AST · строки 504–509

```
506 Объявляет — const FVector VInB = AToBRotation * V;
507 Объявляет — const FVector SupportBLocal = Func(Geometry, VInB, nullptr, VertexIndex);
508 Возвращает BToATM.TransformPositionNoScale(SupportBLocal)
```

<a id="sym-1405743"></a>

## Chaos::FGeomGJKHelper::SupportFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 511 · function

```
FVector Chaos::FGeomGJKHelper::SupportFunction(const FRigidTransform3 & BToATM,const FRotation3 & AToBRotation,const FVec3 & V,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 511–516

```
513 Объявляет — const FVector VInB = AToBRotation * V;
514 Объявляет — const FVector SupportBLocal = Func(Geometry, VInB, OutSupportDelta, VertexIndex);
515 Возвращает BToATM.TransformPositionNoScale(SupportBLocal)
```

<a id="sym-1405744"></a>

## Chaos::FGeomGJKHelper::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 518 · function

```
FReal Chaos::FGeomGJKHelper::GetMargin() const
```

AST · строки 518–518

```
518 Возвращает Margin
```

<a id="sym-1405745"></a>

## Chaos::FGeomGJKHelper::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 519 · function

```
FReal Chaos::FGeomGJKHelper::GetMarginf() const
```

AST · строки 519–519

```
519 Возвращает Margin
```

<a id="sym-1405746"></a>

## Chaos::FGeomGJKHelper::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 523 · function

```
FVector Chaos::FGeomGJKHelper::SupportCore(const void * Geom,const FVec3 & Direction,FReal * OutSupportDelta,int32 & VertexIndex)
```

AST · строки 523–527

```
525 Объявляет — const T* Geometry = (const T*)Geom;
526 Возвращает Geometry->SupportCore(Direction, Geometry->GetMarginf(), OutSupportDelta, VertexIndex)
```

<a id="sym-1405747"></a>

## Chaos::GJKPenetrationWarmStartable

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 561 · function

```
bool Chaos::GJKPenetrationWarmStartable(const TGeometryA & A,const TGeometryB & B,const TRigidTransform<T,3> & BToATM,T & OutPenetration,TVec3<T> & OutClosestA,TVec3<T> & OutClosestB,TVec3<T> & OutNormalA,TVec3<T> & OutNormalB,int32 & OutVertexA,int32 & OutVertexB,TGJKSimplexData<T> & InOutSimplexData,T & OutMaxSupportDelta,const T Epsilon=T (1.e-3),const T EPAEpsilon=T (1.e-2))
```

AST · строки 561–728

```
563 Объявляет — T SupportDeltaA = 0;
564 Объявляет — T SupportDeltaB = 0;
565 Объявляет — T MaxSupportDelta = 0;
567 Объявляет — int32& VertexIndexA = OutVertexA;
568 Объявляет — int32& VertexIndexB = OutVertexB;
571 Объявляет — auto SupportAFunc = [&A, &SupportDeltaA, &VertexIndexA](const TVec3<T>& V) { return A.SupportCore(V, A.GetMarginf(), &SupportDeltaA, VertexIndexA); };
576 Объявляет — const TRotation<T, 3> AToBRotation = BToATM.GetRotation().Inverse();
579 Объявляет — auto SupportBFunc = [&B, &AToBRotation, &SupportDeltaB, &VertexIndexB](const TVec3<T>& V) { const TVec3<T> VInB = AToBRotation * V; return B.SupportCore(VInB, B.GetMarginf(), &SupportDeltaB, VertexIndexB); };
586 Объявляет — TVec3<T> V = TVec3<T>(-1, 0, 0);
587 Объявляет — TVec3<T> Simplex[4];
588 Объявляет — FSimplex SimplexIDs;
589 Объявляет — T Distance = FLT_MAX;
592 Вызывает InOutSimplexData.Restore(BToATM, SimplexIDs, Simplex, V, Distance, Epsilon)
594 Объявляет — TVec3<T> Normal = -V;
595 Объявляет — bool bIsDegenerate = false;
596 Объявляет — bool bIsContact = false;
597 Объявляет — int32 NumIterations = 0;
598 Объявляет — const T ThicknessA = A.GetMarginf();
599 Объявляет — const T ThicknessB = B.GetMarginf();
600 Объявляет — const T SeparatedDistance = ThicknessA + ThicknessB + Epsilon;
601 Цикл с условием — while (!bIsContact && !bIsDegenerate)
604   Операция — ++NumIterations
605   Если (CheckGJKIterationLimit(NumIterations, A, B))
607     Выходит из ближайшего цикла или switch — break;
610   Объявляет — const TVec3<T> NegV = -V;
611   Объявляет — const TVec3<T> SupportA = SupportAFunc(NegV);
612   Объявляет — const TVec3<T> SupportB = SupportBFunc(V);
613   Объявляет — const TVec3<T> SupportBInA = BToATM.TransformPositionNoScale(SupportB);
614   Объявляет — const TVec3<T> W = SupportA - SupportBInA;
615   Записывает в MaxSupportDelta значение FMath::Max(SupportDeltaA, SupportDeltaB)
618   Объявляет — const T ConvergenceTolerance = 1.e-4f;
619   Объявляет — const T ConvergedDistance = (1.0f - ConvergenceTolerance) * Distance;
620   Объявляет — const T VW = TVec3<T>::DotProduct(V, W);
622   Записывает в InOutSimplexData.As[SimplexIDs.NumVerts] значение SupportA
623   Записывает в InOutSimplexData.Bs[SimplexIDs.NumVerts] значение SupportB
624   Записывает в SimplexIDs[SimplexIDs.NumVerts] значение SimplexIDs.NumVerts
625   Записывает в Simplex[SimplexIDs.NumVerts++] значение W
627   Записывает в V значение SimplexFindClosestToOrigin(Simplex, SimplexIDs, InOutSimplexData.Barycentric, InOutSimplexData.As, InOutSimplexData.Bs)
628   Объявляет — T NewDistance = V.Size();
631   Записывает в bIsContact значение (NewDistance < Epsilon)
634   Записывает в bIsDegenerate значение (NewDistance >= Distance)
639   Если (!bIsContact)
641     Обновляет V операцией /= с NewDistance
642     Записывает в Normal значение -V
644   Записывает в Distance значение NewDistance
647 Вызывает InOutSimplexData.Save(SimplexIDs)
648 Если (bIsContact)
652   Объявляет — TArray<TVec3<T>> VertsA;
653   Объявляет — TArray<TVec3<T>> VertsB;
654   Вызывает VertsA.Reserve(8)
655   Вызывает VertsB.Reserve(8)
656   Цикл — for (int i = 0; i < SimplexIDs.NumVerts; ++i)
658     Вызывает VertsA.Add(InOutSimplexData.As[i])
659     Вызывает VertsB.Add(BToATM.TransformPositionNoScale(InOutSimplexData.Bs[i]))
662   Объявляет — auto SupportBInAFunc = [&B, &BToATM, &AToBRotation, &SupportDeltaB, &VertexIndexB](const TVec3<T>& V) { const TVec3<T> VInB = AToBRotation * V; const TVec3<T> SupportBLocal = B.SupportCore(VInB, B.GetMarginf(), &SupportDeltaB, VertexIndexB); return BToATM.TransformPositionNoScale(SupportBLocal); };
669   Объявляет — T Penetration;
670   Объявляет — TVec3<T> MTD, ClosestA, ClosestBInA;
671   Объявляет — const EEPAResult EPAResult = EPA<T>(VertsA, VertsB, SupportAFunc, SupportBInAFunc, Penetration, MTD, ClosestA, ClosestBInA, EPAEpsilon);
673   Выбор ветви — switch (EPAResult)
675     Ветка EEPAResult::MaxIterations
678     Ветка EEPAResult::Ok
680       Записывает в OutNormalA значение MTD
681       Записывает в OutNormalB значение BToATM.InverseTransformVectorNoScale(MTD)
682       Записывает в OutPenetration значение Penetration + ThicknessA + ThicknessB
683       Записывает в OutClosestA значение ClosestA + MTD * ThicknessA
684       Записывает в OutClosestB значение BToATM.InverseTransformPositionNoScale(ClosestBInA - MTD * ThicknessB)
685       Записывает в OutMaxSupportDelta значение MaxSupportDelta
686       Возвращает true
687     Ветка EEPAResult::BadInitialSimplex
690       Записывает в Normal значение MTD
691       Записывает в Distance значение -Penetration
693       Выходит из ближайшего цикла или switch — break;
694     Ветка EEPAResult::Degenerate
698       Выходит из ближайшего цикла или switch — break;
707 Объявляет — TVec3<T> ClosestA(0);
708 Объявляет — TVec3<T> ClosestB(0);
709 Цикл — for (int i = 0; i < SimplexIDs.NumVerts; ++i)
711   Обновляет ClosestA операцией += с InOutSimplexData.As[i] * InOutSimplexData.Barycentric[i]
712   Обновляет ClosestB операцией += с InOutSimplexData.Bs[i] * InOutSimplexData.Barycentric[i]
715 Записывает в OutNormalA значение Normal
716 Записывает в OutNormalB значение BToATM.InverseTransformVectorNoScale(Normal)
718 Объявляет — T Penetration = ThicknessA + ThicknessB - Distance;
719 Записывает в OutPenetration значение Penetration
720 Записывает в OutClosestA значение ClosestA + OutNormalA * ThicknessA
721 Записывает в OutClosestB значение ClosestB - OutNormalB * ThicknessB
723 Записывает в OutMaxSupportDelta значение MaxSupportDelta
726 Возвращает true
```

<a id="sym-1405748"></a>

## Chaos::GJKPenetrationWarmStartable::__anonf11304af0102

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 572 · function

```
Chaos::GJKPenetrationWarmStartable::__anonf11304af0102(const TVec3<T>& V)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [&A, &SupportDeltaA, &VertexIndexA]
573 Возвращает A.SupportCore(V, A.GetMarginf(), &SupportDeltaA, VertexIndexA)
```

<a id="sym-1405749"></a>

## Chaos::GJKPenetrationWarmStartable::__anonf11304af0202

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 580 · function

```
Chaos::GJKPenetrationWarmStartable::__anonf11304af0202(const TVec3<T>& V)
```

Лямбда AST · строки 580–583

```
579 Захват лямбды — [&B, &AToBRotation, &SupportDeltaB, &VertexIndexB]
581 Объявляет — const TVec3<T> VInB = AToBRotation * V;
582 Возвращает B.SupportCore(VInB, B.GetMarginf(), &SupportDeltaB, VertexIndexB)
```

<a id="sym-1405750"></a>

## Chaos::GJKPenetrationWarmStartable::__anonf11304af0302

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 663 · function

```
Chaos::GJKPenetrationWarmStartable::__anonf11304af0302(const TVec3<T>& V)
```

Лямбда AST · строки 663–667

```
662 Захват лямбды — [&B, &BToATM, &AToBRotation, &SupportDeltaB, &VertexIndexB]
664 Объявляет — const TVec3<T> VInB = AToBRotation * V;
665 Объявляет — const TVec3<T> SupportBLocal = B.SupportCore(VInB, B.GetMarginf(), &SupportDeltaB, VertexIndexB);
666 Возвращает BToATM.TransformPositionNoScale(SupportBLocal)
```

<a id="sym-1405751"></a>

## Chaos::GJKPenetrationWarmStartable2

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 732 · function

```
bool Chaos::GJKPenetrationWarmStartable2(const TGeometryA & A,const TGeometryB & B,const TRigidTransform<T,3> & BToATM,T & OutPenetration,TVec3<T> & OutClosestA,TVec3<T> & OutClosestB,TVec3<T> & OutNormalA,TVec3<T> & OutNormalB,int32 & OutVertexA,int32 & OutVertexB,TGJKSimplexData<T> & InOutSimplexData,T & OutMaxSupportDelta,const T Epsilon=T (1.e-3),const T EPAEpsilon=T (1.e-2))
```

AST · строки 732–898

```
734 Объявляет — T SupportDeltaA = 0;
735 Объявляет — T SupportDeltaB = 0;
736 Объявляет — T MaxSupportDelta = 0;
738 Объявляет — int32& VertexIndexA = OutVertexA;
739 Объявляет — int32& VertexIndexB = OutVertexB;
742 Объявляет — auto SupportAFunc = [&A, &SupportDeltaA, &VertexIndexA](const TVec3<T>& V) { return A.SupportCore(V, A.GetMargin(), &SupportDeltaA, VertexIndexA); };
747 Объявляет — const TRotation<T, 3> AToBRotation = BToATM.GetRotation().Inverse();
750 Объявляет — auto SupportBFunc = [&B, &AToBRotation, &SupportDeltaB, &VertexIndexB](const TVec3<T>& V) { const TVec3<T> VInB = AToBRotation * V; return B.SupportCore(VInB, B.GetMargin(), &SupportDeltaB, VertexIndexB); };
757 Объявляет — TVec3<T> V = TVec3<T>(-1, 0, 0);
758 Объявляет — TVec3<T> Simplex[4];
759 Объявляет — int32 NumVerts = 0;
760 Объявляет — T Distance = FLT_MAX;
763 Вызывает InOutSimplexData.Restore2(BToATM, NumVerts, Simplex, V, Distance, Epsilon)
765 Объявляет — TVec3<T> Normal = -V;
766 Объявляет — bool bIsResult = false;
767 Объявляет — bool bIsContact = false;
768 Объявляет — int32 NumIterations = 0;
769 Объявляет — const T ThicknessA = A.GetMargin();
770 Объявляет — const T ThicknessB = B.GetMargin();
771 Цикл с условием — while (!bIsContact && !bIsResult)
774   Операция — ++NumIterations
775   Если (CheckGJKIterationLimit(NumIterations, A, B))
777     Выходит из ближайшего цикла или switch — break;
780   Объявляет — const TVec3<T> NegV = -V;
781   Объявляет — const TVec3<T> SupportA = SupportAFunc(NegV);
782   Объявляет — const TVec3<T> SupportB = SupportBFunc(V);
783   Объявляет — const TVec3<T> SupportBInA = BToATM.TransformPositionNoScale(SupportB);
784   Объявляет — const TVec3<T> W = SupportA - SupportBInA;
785   Записывает в MaxSupportDelta значение FMath::Max(SupportDeltaA, SupportDeltaB)
788   Объявляет — const T ConvergenceTolerance = 1.e-4f;
789   Объявляет — const T ConvergedDistance = (1.0f - ConvergenceTolerance) * Distance;
790   Объявляет — const T VW = TVec3<T>::DotProduct(V, W);
792   Записывает в InOutSimplexData.As[NumVerts] значение SupportA
793   Записывает в InOutSimplexData.Bs[NumVerts] значение SupportB
794   Записывает в Simplex[NumVerts++] значение W
796   Записывает в V значение SimplexFindClosestToOrigin2(Simplex, NumVerts, InOutSimplexData.Barycentric, InOutSimplexData.As, InOutSimplexData.Bs)
797   Объявляет — T NewDistance = V.Size();
800   Записывает в bIsContact значение (NewDistance < Epsilon)
803   Записывает в bIsResult значение (NewDistance >= (Distance - Epsilon))
808   Если (!bIsContact)
810     Обновляет V операцией /= с NewDistance
811     Записывает в Normal значение -V
813   Записывает в Distance значение NewDistance
817 Записывает в InOutSimplexData.NumVerts значение NumVerts
819 Если (bIsContact)
823   Объявляет — TArray<TVec3<T>> VertsA;
824   Объявляет — TArray<TVec3<T>> VertsB;
825   Вызывает VertsA.Reserve(8)
826   Вызывает VertsB.Reserve(8)
827   Цикл — for (int i = 0; i < NumVerts; ++i)
829     Вызывает VertsA.Add(InOutSimplexData.As[i])
830     Вызывает VertsB.Add(BToATM.TransformPositionNoScale(InOutSimplexData.Bs[i]))
833   Объявляет — auto SupportBInAFunc = [&B, &BToATM, &AToBRotation, &SupportDeltaB, &VertexIndexB](const TVec3<T>& V) { const TVec3<T> VInB = AToBRotation * V; const TVec3<T> SupportBLocal = B.SupportCore(VInB, B.GetMargin(), &SupportDeltaB, VertexIndexB); return BToATM.TransformPositionNoScale(SupportBLocal); };
840   Объявляет — T Penetration;
841   Объявляет — TVec3<T> MTD, ClosestA, ClosestBInA;
842   Объявляет — const EEPAResult EPAResult = EPA<T>(VertsA, VertsB, SupportAFunc, SupportBInAFunc, Penetration, MTD, ClosestA, ClosestBInA, EPAEpsilon);
844   Выбор ветви — switch (EPAResult)
846     Ветка EEPAResult::MaxIterations
849     Ветка EEPAResult::Ok
851       Записывает в OutNormalA значение MTD
852       Записывает в OutNormalB значение BToATM.InverseTransformVectorNoScale(MTD)
853       Записывает в OutPenetration значение Penetration + ThicknessA + ThicknessB
854       Записывает в OutClosestA значение ClosestA + MTD * ThicknessA
855       Записывает в OutClosestB значение BToATM.InverseTransformPositionNoScale(ClosestBInA - MTD * ThicknessB)
856       Записывает в OutMaxSupportDelta значение MaxSupportDelta
857       Возвращает true
858     Ветка EEPAResult::BadInitialSimplex
861       Записывает в Normal значение MTD
862       Записывает в Distance значение -Penetration
863       Выходит из ближайшего цикла или switch — break;
864     Ветка EEPAResult::Degenerate
868       Выходит из ближайшего цикла или switch — break;
877 Объявляет — TVec3<T> ClosestA(0);
878 Объявляет — TVec3<T> ClosestB(0);
879 Цикл — for (int i = 0; i < NumVerts; ++i)
881   Обновляет ClosestA операцией += с InOutSimplexData.As[i] * InOutSimplexData.Barycentric[i]
882   Обновляет ClosestB операцией += с InOutSimplexData.Bs[i] * InOutSimplexData.Barycentric[i]
885 Записывает в OutNormalA значение Normal
886 Записывает в OutNormalB значение BToATM.InverseTransformVectorNoScale(Normal)
888 Объявляет — T Penetration = ThicknessA + ThicknessB - Distance;
889 Записывает в OutPenetration значение Penetration
890 Записывает в OutClosestA значение ClosestA + OutNormalA * ThicknessA
891 Записывает в OutClosestB значение ClosestB - OutNormalB * ThicknessB
893 Записывает в OutMaxSupportDelta значение MaxSupportDelta
896 Возвращает true
```

<a id="sym-1405752"></a>

## Chaos::GJKPenetrationWarmStartable2::__anonf11304af0402

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 743 · function

```
Chaos::GJKPenetrationWarmStartable2::__anonf11304af0402(const TVec3<T>& V)
```

Лямбда AST · строки 743–745

```
742 Захват лямбды — [&A, &SupportDeltaA, &VertexIndexA]
744 Возвращает A.SupportCore(V, A.GetMargin(), &SupportDeltaA, VertexIndexA)
```

<a id="sym-1405753"></a>

## Chaos::GJKPenetrationWarmStartable2::__anonf11304af0502

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 751 · function

```
Chaos::GJKPenetrationWarmStartable2::__anonf11304af0502(const TVec3<T>& V)
```

Лямбда AST · строки 751–754

```
750 Захват лямбды — [&B, &AToBRotation, &SupportDeltaB, &VertexIndexB]
752 Объявляет — const TVec3<T> VInB = AToBRotation * V;
753 Возвращает B.SupportCore(VInB, B.GetMargin(), &SupportDeltaB, VertexIndexB)
```

<a id="sym-1405754"></a>

## Chaos::GJKPenetrationWarmStartable2::__anonf11304af0602

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 834 · function

```
Chaos::GJKPenetrationWarmStartable2::__anonf11304af0602(const TVec3<T>& V)
```

Лямбда AST · строки 834–838

```
833 Захват лямбды — [&B, &BToATM, &AToBRotation, &SupportDeltaB, &VertexIndexB]
835 Объявляет — const TVec3<T> VInB = AToBRotation * V;
836 Объявляет — const TVec3<T> SupportBLocal = B.SupportCore(VInB, B.GetMargin(), &SupportDeltaB, VertexIndexB);
837 Возвращает BToATM.TransformPositionNoScale(SupportBLocal)
```

<a id="sym-1405755"></a>

## Chaos::GJKPenetrationSameSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 921 · function

```
bool Chaos::GJKPenetrationSameSpace(const TGeometryA & A,const TGeometryB & B,T & OutPenetration,TVec3<T> & OutClosestA,TVec3<T> & OutClosestB,TVec3<T> & OutNormal,int32 & OutVertexA,int32 & OutVertexB,T & OutMaxSupportDelta,const TVec3<T> & InitialDir,const T Epsilon=T (1.e-3),const T EPAEpsilon=T (1.e-2))
```

AST · строки 921–1072

```
923 Объявляет — TGJKSimplexData<T> SimplexData;
924 Объявляет — T SupportDeltaA = 0;
925 Объявляет — T SupportDeltaB = 0;
926 Объявляет — T MaxSupportDelta = 0;
928 Объявляет — int32& VertexIndexA = OutVertexA;
929 Объявляет — int32& VertexIndexB = OutVertexB;
932 Объявляет — auto SupportAFunc = [&A, &SupportDeltaA, &VertexIndexA](const TVec3<T>& V) { return A.SupportCore(V, A.GetMargin(), &SupportDeltaA, VertexIndexA); };
938 Объявляет — auto SupportBFunc = [&B, &SupportDeltaB, &VertexIndexB](const TVec3<T>& V) { return B.SupportCore(V, B.GetMargin(), &SupportDeltaB, VertexIndexB); };
944 Объявляет — TVec3<T> V = InitialDir;
945 Объявляет — TVec3<T> Simplex[4];
946 Объявляет — FSimplex SimplexIDs;
947 Объявляет — T Distance = FLT_MAX;
949 Объявляет — TVec3<T> Normal = -V;
950 Объявляет — bool bIsDegenerate = false;
951 Объявляет — bool bIsContact = false;
952 Объявляет — int32 NumIterations = 0;
953 Объявляет — const T ThicknessA = A.GetMargin();
954 Объявляет — const T ThicknessB = B.GetMargin();
955 Объявляет — const T SeparatedDistance = ThicknessA + ThicknessB + Epsilon;
956 Цикл с условием — while (!bIsContact && !bIsDegenerate)
959   Операция — ++NumIterations
960   Если (CheckGJKIterationLimit(NumIterations, A, B))
962     Выходит из ближайшего цикла или switch — break;
965   Объявляет — const TVec3<T> NegV = -V;
966   Объявляет — const TVec3<T> SupportA = SupportAFunc(NegV);
967   Объявляет — const TVec3<T> SupportB = SupportBFunc(V);
968   Объявляет — const TVec3<T> W = SupportA - SupportB;
969   Записывает в MaxSupportDelta значение FMath::Max(SupportDeltaA, SupportDeltaB)
972   Объявляет — const T ConvergenceTolerance = 1.e-4f;
973   Объявляет — const T ConvergedDistance = (1.0f - ConvergenceTolerance) * Distance;
974   Объявляет — const T VW = TVec3<T>::DotProduct(V, W);
976   Записывает в SimplexData.As[SimplexIDs.NumVerts] значение SupportA
977   Записывает в SimplexData.Bs[SimplexIDs.NumVerts] значение SupportB
978   Записывает в SimplexIDs[SimplexIDs.NumVerts] значение SimplexIDs.NumVerts
979   Записывает в Simplex[SimplexIDs.NumVerts++] значение W
981   Записывает в V значение SimplexFindClosestToOrigin(Simplex, SimplexIDs, SimplexData.Barycentric, SimplexData.As, SimplexData.Bs)
982   Объявляет — T NewDistance = V.Size();
985   Записывает в bIsContact значение (NewDistance < Epsilon)
988   Записывает в bIsDegenerate значение (NewDistance >= Distance)
993   Если (!bIsContact)
995     Обновляет V операцией /= с NewDistance
996     Записывает в Normal значение -V
998   Записывает в Distance значение NewDistance
1002 Вызывает SimplexData.Save(SimplexIDs)
1004 Если (bIsContact)
1008   Объявляет — TArray<TVec3<T>> VertsA;
1009   Объявляет — TArray<TVec3<T>> VertsB;
1010   Вызывает VertsA.Reserve(8)
1011   Вызывает VertsB.Reserve(8)
1012   Цикл — for (int i = 0; i < SimplexIDs.NumVerts; ++i)
1014     Вызывает VertsA.Add(SimplexData.As[i])
1015     Вызывает VertsB.Add(SimplexData.Bs[i])
1018   Объявляет — T Penetration;
1019   Объявляет — TVec3<T> MTD, ClosestA, ClosestB;
1020   Объявляет — const EEPAResult EPAResult = EPA<T>(VertsA, VertsB, SupportAFunc, SupportBFunc, Penetration, MTD, ClosestA, ClosestB, EPAEpsilon);
1022   Выбор ветви — switch (EPAResult)
1024     Ветка EEPAResult::MaxIterations
1027     Ветка EEPAResult::Ok
1029       Записывает в OutNormal значение MTD
1030       Записывает в OutPenetration значение Penetration + ThicknessA + ThicknessB
1031       Записывает в OutClosestA значение ClosestA + MTD * ThicknessA
1032       Записывает в OutClosestB значение ClosestB - MTD * ThicknessB
1033       Записывает в OutMaxSupportDelta значение MaxSupportDelta
1034       Возвращает true
1035     Ветка EEPAResult::BadInitialSimplex
1038       Записывает в Normal значение MTD
1039       Записывает в Distance значение -Penetration
1041       Выходит из ближайшего цикла или switch — break;
1042     Ветка EEPAResult::Degenerate
1046       Выходит из ближайшего цикла или switch — break;
1055 Объявляет — TVec3<T> ClosestA(0);
1056 Объявляет — TVec3<T> ClosestB(0);
1057 Цикл — for (int i = 0; i < SimplexIDs.NumVerts; ++i)
1059   Обновляет ClosestA операцией += с SimplexData.As[i] * SimplexData.Barycentric[i]
1060   Обновляет ClosestB операцией += с SimplexData.Bs[i] * SimplexData.Barycentric[i]
1063 Записывает в OutPenetration значение ThicknessA + ThicknessB - Distance
1064 Записывает в OutClosestA значение ClosestA + Normal * ThicknessA
1065 Записывает в OutClosestB значение ClosestB - Normal * ThicknessB
1066 Записывает в OutNormal значение Normal
1067 Записывает в OutMaxSupportDelta значение MaxSupportDelta
1070 Возвращает true
```

<a id="sym-1405756"></a>

## Chaos::GJKPenetrationSameSpace::__anonf11304af0702

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 933 · function

```
Chaos::GJKPenetrationSameSpace::__anonf11304af0702(const TVec3<T>& V)
```

Лямбда AST · строки 933–935

```
932 Захват лямбды — [&A, &SupportDeltaA, &VertexIndexA]
934 Возвращает A.SupportCore(V, A.GetMargin(), &SupportDeltaA, VertexIndexA)
```

<a id="sym-1405757"></a>

## Chaos::GJKPenetrationSameSpace::__anonf11304af0802

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 939 · function

```
Chaos::GJKPenetrationSameSpace::__anonf11304af0802(const TVec3<T>& V)
```

Лямбда AST · строки 939–941

```
938 Захват лямбды — [&B, &SupportDeltaB, &VertexIndexB]
940 Возвращает B.SupportCore(V, B.GetMargin(), &SupportDeltaB, VertexIndexB)
```

<a id="sym-1405758"></a>

## Chaos::GJKPenetrationSameSpace2

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1075 · function

```
bool Chaos::GJKPenetrationSameSpace2(const TGeometryA & A,const TGeometryB & B,T & OutPenetration,TVec3<T> & OutClosestA,TVec3<T> & OutClosestB,TVec3<T> & OutNormal,int32 & OutVertexA,int32 & OutVertexB,T & OutMaxSupportDelta,const TVec3<T> & InitialDir,const T Epsilon=T (1.e-3),const T EPAEpsilon=T (1.e-2))
```

AST · строки 1075–1230

```
1077 Объявляет — TGJKSimplexData<T> SimplexData;
1078 Объявляет — T SupportDeltaA = 0;
1079 Объявляет — T SupportDeltaB = 0;
1080 Объявляет — T MaxSupportDelta = 0;
1082 Объявляет — int32& VertexIndexA = OutVertexA;
1083 Объявляет — int32& VertexIndexB = OutVertexB;
1086 Объявляет — auto SupportAFunc = [&A, &SupportDeltaA, &VertexIndexA](const TVec3<T>& V) { return A.SupportCore(V, A.GetMargin(), &SupportDeltaA, VertexIndexA); };
1092 Объявляет — auto SupportBFunc = [&B, &SupportDeltaB, &VertexIndexB](const TVec3<T>& V) { return B.SupportCore(V, B.GetMargin(), &SupportDeltaB, VertexIndexB); };
1098 Объявляет — TVec3<T> V = InitialDir;
1099 Объявляет — TVec3<T> Simplex[4];
1100 Объявляет — int32 NumVerts = 0;
1101 Объявляет — T Distance = FLT_MAX;
1103 Объявляет — TVec3<T> Normal = -V;
1104 Объявляет — bool bIsResult = false;
1105 Объявляет — bool bIsContact = false;
1106 Объявляет — int32 NumIterations = 0;
1107 Объявляет — const T ThicknessA = A.GetMargin();
1108 Объявляет — const T ThicknessB = B.GetMargin();
1109 Объявляет — const T SeparatedDistance = ThicknessA + ThicknessB + Epsilon;
1110 Цикл с условием — while (!bIsContact && !bIsResult)
1113   Операция — ++NumIterations
1114   Если (CheckGJKIterationLimit(NumIterations, A, B))
1116     Выходит из ближайшего цикла или switch — break;
1119   Объявляет — const TVec3<T> NegV = -V;
1120   Объявляет — const TVec3<T> SupportA = SupportAFunc(NegV);
1121   Объявляет — const TVec3<T> SupportB = SupportBFunc(V);
1122   Объявляет — const TVec3<T> W = SupportA - SupportB;
1123   Записывает в MaxSupportDelta значение FMath::Max(SupportDeltaA, SupportDeltaB)
1126   Объявляет — const T ConvergenceTolerance = 1.e-4f;
1127   Объявляет — const T ConvergedDistance = (1.0f - ConvergenceTolerance) * Distance;
1128   Объявляет — const T VW = TVec3<T>::DotProduct(V, W);
1130   Записывает в SimplexData.As[NumVerts] значение SupportA
1131   Записывает в SimplexData.Bs[NumVerts] значение SupportB
1132   Записывает в Simplex[NumVerts++] значение W
1134   Записывает в V значение SimplexFindClosestToOrigin2(Simplex, NumVerts, SimplexData.Barycentric, SimplexData.As, SimplexData.Bs)
1135   Объявляет — T NewDistance = V.Size();
1138   Вызывает CHAOS_COLLISIONERROR_CLOG(V.ContainsNaN(), TEXT("SimplexFindClosestToOrigin2 NaN, NumVerts: %d, Simplex: [[%f, %f, %f], [%f %f %f], [%f %f %f], [%f %f %f]]"), NumVerts, Simplex[0].X, Simplex[0].Y, Simplex[0].Z, Simplex[1].X, Simplex[1].Y, Simplex[1].Z, Simplex[2].X, Simplex[2].Y, Simplex[2].Z, Simplex[3].X, Simplex[3].Y, Simplex[3].Z)
1140   Вызывает CHAOS_COLLISIONERROR_ENSURE(!V.ContainsNaN())
1143   Записывает в bIsContact значение (NewDistance < Epsilon)
1146   Записывает в bIsResult значение (NewDistance >= (Distance - Epsilon))
1151   Если (!bIsContact)
1153     Обновляет V операцией /= с NewDistance
1154     Записывает в Normal значение -V
1156   Записывает в Distance значение NewDistance
1160 Записывает в SimplexData.NumVerts значение NumVerts
1162 Если (bIsContact)
1166   Объявляет — TArray<TVec3<T>> VertsA;
1167   Объявляет — TArray<TVec3<T>> VertsB;
1168   Вызывает VertsA.Reserve(8)
1169   Вызывает VertsB.Reserve(8)
1170   Цикл — for (int i = 0; i < NumVerts; ++i)
1172     Вызывает VertsA.Add(SimplexData.As[i])
1173     Вызывает VertsB.Add(SimplexData.Bs[i])
1176   Объявляет — T Penetration;
1177   Объявляет — TVec3<T> MTD, ClosestA, ClosestB;
1178   Объявляет — const EEPAResult EPAResult = EPA<T>(VertsA, VertsB, SupportAFunc, SupportBFunc, Penetration, MTD, ClosestA, ClosestB, EPAEpsilon);
1180   Выбор ветви — switch (EPAResult)
1182     Ветка EEPAResult::MaxIterations
1185     Ветка EEPAResult::Ok
1187       Записывает в OutNormal значение MTD
1188       Записывает в OutPenetration значение Penetration + ThicknessA + ThicknessB
1189       Записывает в OutClosestA значение ClosestA + MTD * ThicknessA
1190       Записывает в OutClosestB значение ClosestB - MTD * ThicknessB
1191       Записывает в OutMaxSupportDelta значение MaxSupportDelta
1192       Возвращает true
1193     Ветка EEPAResult::BadInitialSimplex
1196       Записывает в Normal значение MTD
1197       Записывает в Distance значение -Penetration
1199       Выходит из ближайшего цикла или switch — break;
1200     Ветка EEPAResult::Degenerate
1204       Выходит из ближайшего цикла или switch — break;
1213 Объявляет — TVec3<T> ClosestA(0);
1214 Объявляет — TVec3<T> ClosestB(0);
1215 Цикл — for (int i = 0; i < NumVerts; ++i)
1217   Обновляет ClosestA операцией += с SimplexData.As[i] * SimplexData.Barycentric[i]
1218   Обновляет ClosestB операцией += с SimplexData.Bs[i] * SimplexData.Barycentric[i]
1221 Записывает в OutPenetration значение ThicknessA + ThicknessB - Distance
1222 Записывает в OutClosestA значение ClosestA + Normal * ThicknessA
1223 Записывает в OutClosestB значение ClosestB - Normal * ThicknessB
1224 Записывает в OutNormal значение Normal
1225 Записывает в OutMaxSupportDelta значение MaxSupportDelta
1228 Возвращает true
```

<a id="sym-1405759"></a>

## Chaos::GJKPenetrationSameSpace2::__anonf11304af0902

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1087 · function

```
Chaos::GJKPenetrationSameSpace2::__anonf11304af0902(const TVec3<T>& V)
```

Лямбда AST · строки 1087–1089

```
1086 Захват лямбды — [&A, &SupportDeltaA, &VertexIndexA]
1088 Возвращает A.SupportCore(V, A.GetMargin(), &SupportDeltaA, VertexIndexA)
```

<a id="sym-1405760"></a>

## Chaos::GJKPenetrationSameSpace2::__anonf11304af0a02

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1093 · function

```
Chaos::GJKPenetrationSameSpace2::__anonf11304af0a02(const TVec3<T>& V)
```

Лямбда AST · строки 1093–1095

```
1092 Захват лямбды — [&B, &SupportDeltaB, &VertexIndexB]
1094 Возвращает B.SupportCore(V, B.GetMargin(), &SupportDeltaB, VertexIndexB)
```

<a id="sym-1405761"></a>

## Chaos::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1320 · prototype

```
VertsA. Chaos::Add(As[i])
```

Реализация для этой записи пока не установлена.

<a id="sym-1405762"></a>

## Chaos::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1321 · prototype

```
VertsB. Chaos::Add(Bs[i])
```

Реализация для этой записи пока не установлена.

<a id="sym-1405763"></a>

## Chaos::FAHelper::FAHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1329 · function

```
Chaos::FAHelper::FAHelper(const FGeomGJKHelper & Geom,int32 & VertexIndex)
```

AST · строки 1329–1329

```
1329 Инициализирует — : Geom(Geom), VertexIndex(&VertexIndex)
1329 Пустое тело функции.
```

<a id="sym-1405764"></a>

## Chaos::FAHelper::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1331 · function

```
TVec3<T> Chaos::FAHelper::operator ()(const TVec3<T> & V) const
```

Возвращает результат Geom.SupportFunction с аргументами V, *VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1331–1331

```
1331 Возвращает Geom.SupportFunction(V, *VertexIndex)
```

<a id="sym-1405765"></a>

## Chaos::FBHelper::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1341 · function

```
TVec3<T> Chaos::FBHelper::operator ()(const TVec3<T> & V) const
```

Возвращает результат Geom.SupportFunction с аргументами BToATM, AToBRotation, V, *VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1341

```
1341 Возвращает Geom.SupportFunction(BToATM, AToBRotation, V, *VertexIndex)
```

<a id="sym-1405766"></a>

## Chaos::AHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1344 · prototype

```
FAHelper Chaos::AHelper(A,VertexIndexA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405767"></a>

## Chaos::GJKRaycast2ImplSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1590 · function

```
bool Chaos::GJKRaycast2ImplSimd(const FGeomGJKHelperSIMD & RESTRICT A,const FGeomGJKHelperSIMD & RESTRICT B,const T & BToARotation,const T & StartPoint,const T & RayDir,FRealSingle RayLength,FRealSingle & OutTime,T & OutPosition,T & OutNormal,bool bComputeMTD,const T & InitialDir)
```

AST · строки 1590–1918

```
1593 Вызывает ensure(RayLength >= 0)
1600 Объявляет — const FRealSingle RadiusA = static_cast<FRealSingle>(A.GetRadius());
1601 Объявляет — const FRealSingle RadiusB = static_cast<FRealSingle>(B.GetRadius());
1602 Объявляет — const bool bHasRadiusA = RadiusA > 0;
1603 Объявляет — const bool bHasRadiusB = RadiusB > 0;
1606 Объявляет — const FRealSingle SweepMarginScale = 0.05f;
1607 Объявляет — const bool bAIsSmallest = A.GetMargin() < B.GetMargin();
1608 Объявляет — const FRealSingle SweepMarginA = (bHasRadiusA || bHasRadiusB) ? 0.0f : (bAIsSmallest ? SweepMarginScale * static_cast<FRealSingle>(A.GetMargin()) : 0.0f);
1609 Объявляет — const FRealSingle SweepMarginB = (bHasRadiusA || bHasRadiusB) ? 0.0f : (bAIsSmallest ? 0.0f : SweepMarginScale * static_cast<FRealSingle>(B.GetMargin()));
1612 Записывает в A.Margin значение RadiusA + SweepMarginA
1613 Записывает в B.Margin значение RadiusB + SweepMarginB
1615 Объявляет — const T MarginASimd = T(VectorLoadFloat1(&A.Margin));
1616 Объявляет — const T MarginBSimd = T(VectorLoadFloat1(&B.Margin));
1618 Объявляет — T Simplex[4] = { TVectorZero<T>(), TVectorZero<T>(), TVectorZero<T>(), TVectorZero<T>() };
1619 Объявляет — T As[4] = { TVectorZero<T>(), TVectorZero<T>(), TVectorZero<T>(), TVectorZero<T>() };
1620 Объявляет — T Bs[4] = { TVectorZero<T>(), TVectorZero<T>(), TVectorZero<T>(), TVectorZero<T>() };
1622 Объявляет — T Barycentric = TVectorZero<T>();
1624 Объявляет — T Inflation = VectorAdd(MarginASimd, MarginBSimd);
1625 Объявляет — const T Eps2Simd = TMakeVectorRegister<T>(1e-6f, 1e-6f, 1e-6f, 1e-6f);
1626 Объявляет — const T Inflation2Simd = VectorMultiplyAdd(Inflation, Inflation, Eps2Simd);
1628 Объявляет — const T RayLengthSimd = TMakeVectorRegister<T>(RayLength, RayLength, RayLength, RayLength);
1630 Объявляет — int32 NumVerts = 0;
1632 Объявляет — T AToBRotation = VectorQuaternionInverse(BToARotation);
1634 Объявляет — T SupportA, SupportB;
1635 Вызывает TGJKSupportHelperSIMD<T, TestSpace>::Support(A, B, InitialDir, AToBRotation, BToARotation, SupportA, SupportB)
1636 Записывает в As[0] значение SupportA
1637 Записывает в Bs[0] значение SupportB
1639 Объявляет — T Lambda = TVectorZero<T>();
1640 Объявляет — T X = StartPoint;
1641 Объявляет — T V = VectorSubtract(X, VectorSubtract(SupportA, SupportB));
1642 Объявляет — T Normal = MakeVectorRegisterFloat(0.f, 0.f, 1.f, 0.f);
1644 Объявляет — const T InitialPreDist2Simd = VectorDot3(V, V);
1646 Объявляет — FRealSingle InitialPreDist2;
1647 Вызывает VectorStoreFloat1(InitialPreDist2Simd, &InitialPreDist2)
1649 Объявляет — FRealSingle Inflation2;
1650 Вызывает VectorStoreFloat1(Inflation2Simd, &Inflation2)
1652 Объявляет — constexpr FRealSingle Eps2 = 1e-6f;
1655 Объявляет — bool bCloseEnough = InitialPreDist2 < Inflation2 && (!bComputeMTD || InitialPreDist2 < Eps2);
1656 Объявляет — bool bDegenerate = false;
1657 Объявляет — bool bTerminate = bCloseEnough;
1658 Объявляет — bool bInflatedCloseEnough = bCloseEnough;
1659 Объявляет — int NumIterations = 0;
1660 Объявляет — constexpr T LimitMax = TMakeVectorRegisterConstant<T>(TNumericLimits<FRealSingle>::Max(), TNumericLimits<FRealSingle>::Max(), TNumericLimits<FRealSingle>::Max(), TNumericLimits<FRealSingle>::Max());
1661 Объявляет — T GJKPreDist2 = LimitMax;
1663 Цикл с условием — while (!bTerminate)
1665   Если (!(NumIterations++ < 32))
1667     Выходит из ближайшего цикла или switch — break;
1670   Записывает в V значение VectorNormalizeAccurate(V)
1672   Вызывает TGJKSupportHelperSIMD<T, TestSpace>::Support(A, B, V, AToBRotation, BToARotation, SupportA, SupportB)
1673   Объявляет — T P = VectorSubtract(SupportA, SupportB);
1674   Объявляет — T W = VectorSubtract(X, P);
1677   Записывает в As[NumVerts] значение SupportA
1678   Записывает в Bs[NumVerts] значение SupportB
1680   Объявляет — const T VDotW = VectorDot3(V, W);
1682   Объявляет — T VDotWGTInflationSimd = VectorCompareGT(VDotW, Inflation);
1684   Если (::VectorMaskBits(VDotWGTInflationSimd))
1686     Объявляет — const T VDotRayDir = VectorDot3(V, RayDir);
1687     Объявляет — T VDotRayDirGEZero = VectorCompareGE(VDotRayDir, TVectorZero<T>());
1689     Если (::VectorMaskBits(VDotRayDirGEZero))
1691       Возвращает false
1694     Объявляет — const T PreLambda = Lambda;
1696     Записывает в Lambda значение VectorSubtract(Lambda, VectorDivide(VectorSubtract(VDotW, Inflation), VDotRayDir))
1697     Объявляет — T LambdaGTPreLambda = VectorCompareGT(Lambda, PreLambda);
1698     Если (::VectorMaskBits(LambdaGTPreLambda))
1700       Объявляет — T LambdaGTRayLength = VectorCompareGT(Lambda, RayLengthSimd);
1701       Если (::VectorMaskBits(LambdaGTRayLength))
1703         Возвращает false
1706       Объявляет — const T OldX = X;
1707       Записывает в X значение VectorMultiplyAdd(Lambda, RayDir, StartPoint)
1708       Записывает в Normal значение V
1713       Записывает в Simplex[0] значение VectorSubtract(X, VectorSubtract(As[0], Bs[0]))
1714       Записывает в Simplex[1] значение VectorSubtract(X, VectorSubtract(As[1], Bs[1]))
1715       Записывает в Simplex[2] значение VectorSubtract(X, VectorSubtract(As[2], Bs[2]))
1716       Записывает в Simplex[NumVerts++] значение VectorSubtract(X, P)
1718       Записывает в GJKPreDist2 значение LimitMax
1719       Записывает в bInflatedCloseEnough значение false
1722   Иначе
1724     Записывает в Simplex[NumVerts++] значение W
1727   Если (bInflatedCloseEnough && ::VectorMaskBits(VectorCompareGE(VDotW, TVectorZero<T>())))
1730     Объявляет — const T VDotW2 = VectorDot3(VDotW, VDotW);
1731     Записывает в bCloseEnough значение static_cast<bool>(::VectorMaskBits(VectorCompareGE(VectorAdd(Eps2Simd, VDotW), GJKPreDist2)))
1734   Если (!bCloseEnough)
1737     Записывает в V значение VectorSimplexFindClosestToOrigin<T>(Simplex, NumVerts, Barycentric, As, Bs)
1739     Объявляет — T NewDist2 = VectorDot3(V, V);
1740     Записывает в bCloseEnough значение static_cast<bool>(::VectorMaskBits(VectorCompareGT(Inflation2Simd, NewDist2)))
1741     Записывает в bDegenerate значение static_cast<bool>(::VectorMaskBits(VectorCompareGE(NewDist2, GJKPreDist2)))
1742     Записывает в GJKPreDist2 значение NewDist2
1744     Если (bComputeMTD && bCloseEnough)
1746       Объявляет — const T LambdaEqZero = ::VectorCompareEQ(Lambda, TVectorZero<T>());
1747       Объявляет — const T InGJKPreDist2GTEps2 = VectorCompareGT(GJKPreDist2, Eps2Simd);
1748       Объявляет — const T Inflation22GTEps2 = VectorCompareGT(Inflation2Simd, Eps2Simd);
1750       Объявляет — const bool Is4GTNumVerts = 4 > NumVerts;
1752       Объявляет — const T IsInflatCloseEnough = VectorBitwiseAnd(LambdaEqZero, VectorBitwiseAnd(InGJKPreDist2GTEps2, Inflation22GTEps2));
1760       Записывает в bInflatedCloseEnough значение static_cast<bool>(::VectorMaskBits(IsInflatCloseEnough)) && Is4GTNumVerts
1761       Записывает в bCloseEnough значение !bInflatedCloseEnough
1764   Иначе
1767     Записывает в V значение VectorSimplexFindClosestToOrigin<T>(Simplex, NumVerts, Barycentric, As, Bs)
1769   Записывает в bTerminate значение bCloseEnough || bDegenerate
1771 Вызывает VectorStoreFloat1(Lambda, &OutTime)
1773 Если (OutTime > 0)
1775   Записывает в OutNormal значение Normal
1776   Объявляет — T ClosestB = TVectorZero<T>();
1778   Объявляет — T Barycentrics[4];
1779   Записывает в Barycentrics[0] значение VectorSwizzle(Barycentric, 0, 0, 0, 0)
1780   Записывает в Barycentrics[1] значение VectorSwizzle(Barycentric, 1, 1, 1, 1)
1781   Записывает в Barycentrics[2] значение VectorSwizzle(Barycentric, 2, 2, 2, 2)
1782   Записывает в Barycentrics[3] значение VectorSwizzle(Barycentric, 3, 3, 3, 3)
1785   Объявляет — const T ClosestB1 = VectorMultiplyAdd(Bs[0], Barycentrics[0], ClosestB);
1786   Объявляет — const T ClosestB2 = VectorMultiplyAdd(Bs[1], Barycentrics[1], ClosestB1);
1787   Объявляет — const T ClosestB3 = VectorMultiplyAdd(Bs[2], Barycentrics[2], ClosestB2);
1788   Объявляет — const T ClosestB4 = VectorMultiplyAdd(Bs[3], Barycentrics[3], ClosestB3);
1790   Записывает в ClosestB значение NumVerts == 0 ? ClosestB : ClosestB4
1791   Записывает в ClosestB значение NumVerts == 1 ? ClosestB1 : ClosestB
1792   Записывает в ClosestB значение NumVerts == 2 ? ClosestB2 : ClosestB
1793   Записывает в ClosestB значение NumVerts == 3 ? ClosestB3 : ClosestB
1795   Объявляет — const T ClosestLocal = VectorNegateMultiplyAdd(Normal, MarginBSimd, ClosestB);
1797   Записывает в OutPosition значение VectorAdd(VectorMultiplyAdd(RayDir, Lambda, StartPoint), ClosestLocal)
1800 Иначе
1800   Если (bComputeMTD)
1805     Объявляет — T InflationGTZero = VectorCompareGT(Inflation, TVectorZero<T>());
1806     Объявляет — T InGJKPreDist2GTEps2 = VectorCompareGT(GJKPreDist2, Eps2Simd);
1807     Объявляет — T LimitMaxGTInGJKPreDist2 = VectorCompareGT(LimitMax, GJKPreDist2);
1808     Объявляет — T IsDone = VectorBitwiseAnd(InflationGTZero, VectorBitwiseAnd(InGJKPreDist2GTEps2, LimitMaxGTInGJKPreDist2));
1810     Объявляет — T GJKClosestA = TVectorZero<T>();
1811     Объявляет — T GJKClosestB = TVectorZero<T>();
1813     Если (NumIterations)
1815       Объявляет — T Barycentrics[4];
1816       Записывает в Barycentrics[0] значение VectorSwizzle(Barycentric, 0, 0, 0, 0)
1817       Записывает в Barycentrics[1] значение VectorSwizzle(Barycentric, 1, 1, 1, 1)
1818       Записывает в Barycentrics[2] значение VectorSwizzle(Barycentric, 2, 2, 2, 2)
1819       Записывает в Barycentrics[3] значение VectorSwizzle(Barycentric, 3, 3, 3, 3)
1821       Цикл — for (int i = 0; i < NumVerts; ++i)
1823         Записывает в GJKClosestA значение VectorMultiplyAdd(As[i], Barycentrics[i], GJKClosestA)
1824         Записывает в GJKClosestB значение VectorMultiplyAdd(Bs[i], Barycentrics[i], GJKClosestB)
1827     Иначе
1830       Записывает в GJKClosestA значение As[0]
1831       Записывает в GJKClosestB значение Bs[0]
1834     Если (::VectorMaskBits(IsDone))
1836       Объявляет — const T ClosestBInA = VectorAdd(StartPoint, GJKClosestB);
1837       Объявляет — const T InGJKPreDist = VectorSqrt(GJKPreDist2);
1838       Записывает в OutNormal значение VectorNormalizeAccurate(V)
1840       Объявляет — T Penetration = VectorSubtract(VectorAdd(MarginASimd, MarginBSimd), InGJKPreDist);
1841       Записывает в Penetration значение VectorMin(Penetration, LimitMax)
1842       Записывает в Penetration значение VectorMax(Penetration, TVectorZero<T>())
1844       Объявляет — const T ClosestLocal = VectorNegateMultiplyAdd(OutNormal, MarginBSimd, GJKClosestB);
1846       Записывает в OutPosition значение VectorAdd(VectorMultiplyAdd(OutNormal, Penetration, StartPoint), ClosestLocal)
1847       Записывает в Penetration значение VectorNegate(Penetration)
1848       Вызывает VectorStoreFloat1(Penetration, &OutTime)
1850     Иначе
1852       Если (NumIterations)
1854         Объявляет — TArray<VectorRegister4Float> VertsA;
1855         Объявляет — TArray<VectorRegister4Float> VertsB;
1857         Вызывает VertsA.Reserve(8)
1858         Вызывает VertsB.Reserve(8)
1860         Цикл — for (int i = 0; i < NumVerts; ++i)
1862           Вызывает VertsA.Add(TMakeVectorRegisterFloatFromDouble<T>(As[i]))
1863           Вызывает VertsB.Add(TMakeVectorRegisterFloatFromDouble<T>(VectorAdd(Bs[i], X)))
1866         Объявляет — TSupportBAtOriginHelperSIMD<TestSpace> SupportBAtOrigin(B, TMakeVectorRegisterFloatFromDouble<T>(AToBRotation), TMakeVectorRegisterFloatFromDouble<T>(BToARotation), TMakeVectorRegisterFloatFromDouble<T>(StartPoint));
1867         Объявляет — VectorRegister4Float Penetration;
1868         Объявляет — VectorRegister4Float MTD, ClosestA, ClosestBInA;
1869         Объявляет — const EEPAResult EPAResult = VectorEPA(VertsA, VertsB, A, SupportBAtOrigin, Penetration, MTD, ClosestA, ClosestBInA);
1870         Если ((EPAResult == EEPAResult::Ok) || (EPAResult == EEPAResult::MaxIterations))
1872           Записывает в OutNormal значение MTD
1873           Вызывает VectorStoreFloat1(Penetration, &OutTime)
1874           Записывает в OutTime значение -OutTime - (A.Margin + B.Margin)
1875           Записывает в OutPosition значение VectorMultiplyAdd(OutNormal, MarginASimd, ClosestA)
1877         Иначе
1877           Если (EPAResult == EEPAResult::BadInitialSimplex)
1881             Записывает в OutNormal значение MTD
1882             Вызывает VectorStoreFloat1(Penetration, &OutTime)
1883             Записывает в OutTime значение -OutTime - (A.Margin + B.Margin)
1884             Записывает в OutPosition значение VectorMultiplyAdd(OutNormal, MarginASimd, GJKClosestA)
1886           Иначе
1886             Если (EPAResult == EEPAResult::Degenerate)
1892               Записывает в OutTime значение -(A.Margin + B.Margin)
1893               Записывает в OutNormal значение Normal
1894               Записывает в OutPosition значение VectorMultiplyAdd(OutNormal, MarginASimd, GJKClosestA)
1896             Иначе
1898               Возвращает false
1901       Иначе
1904         Записывает в OutTime значение -(A.Margin + B.Margin)
1905         Записывает в OutNormal значение TMakeVectorRegister<T>(0.0f, 0.0f, 1.0f, 0.0f)
1906         Записывает в OutPosition значение VectorMultiplyAdd(OutNormal, MarginASimd, As[0])
1910   Иначе
1913     Записывает в OutNormal значение TMakeVectorRegister<T>(0.0f, 0.0f, 1.0f, 0.0f)
1914     Записывает в OutPosition значение TMakeVectorRegister<T>(0.0f, 0.0f, 0.0f, 0.0f)
1917 Возвращает true
```

<a id="sym-1405768"></a>

## Chaos::GJKRaycast2Impl

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1920 · function

```
bool Chaos::GJKRaycast2Impl(const FGeomGJKHelperSIMD & A,const FGeomGJKHelperSIMD & B,const TRigidTransform<FReal,3> & StartTM,const TVector<FReal,3> & RayDir,const FReal RayLength,FReal & OutTime,TVector<FReal,3> & OutPosition,TVector<FReal,3> & OutNormal,const FReal GivenThicknessA,bool bComputeMTD,const TVector<FReal,3> & InitialDir,const FReal GivenThicknessB)
```

AST · строки 1920–1953

```
1923 Объявляет — const UE::Math::TQuat<FReal>& RotationDouble = StartTM.GetRotation();
1924 Объявляет — VectorRegister4Float Rotation = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(RotationDouble.X, RotationDouble.Y, RotationDouble.Z, RotationDouble.W));
1926 Объявляет — const UE::Math::TVector<FReal>& TranslationDouble = StartTM.GetTranslation();
1927 Объявляет — const VectorRegister4Float Translation = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(TranslationDouble.X, TranslationDouble.Y, TranslationDouble.Z, 0.0));
1930 Записывает в Rotation значение VectorNormalizeSafe(Rotation, GlobalVectorConstants::Float0001)
1932 Объявляет — const VectorRegister4Float InitialDirSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(InitialDir[0], InitialDir[1], InitialDir[2], 0.0));
1933 Объявляет — const VectorRegister4Float RayDirSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(RayDir[0], RayDir[1], RayDir[2], 0.0));
1935 Объявляет — FRealSingle OutTimeFloat = 0.0f;
1936 Объявляет — VectorRegister4Float OutPositionSimd, OutNormalSimd;
1937 Объявляет — const bool Result = GJKRaycast2ImplSimd<VectorRegister4Float>(A, B, Rotation, Translation, RayDirSimd, static_cast<FRealSingle>(RayLength), OutTimeFloat, OutPositionSimd, OutNormalSimd, bComputeMTD, InitialDirSimd);
1939 Записывает в OutTime значение static_cast<double>(OutTimeFloat)
1941 Объявляет — alignas(16) FRealSingle OutFloat[4];
1942 Вызывает VectorStoreAligned(OutNormalSimd, OutFloat)
1943 Записывает в OutNormal.X значение OutFloat[0]
1944 Записывает в OutNormal.Y значение OutFloat[1]
1945 Записывает в OutNormal.Z значение OutFloat[2]
1947 Вызывает VectorStoreAligned(OutPositionSimd, OutFloat)
1948 Записывает в OutPosition.X значение OutFloat[0]
1949 Записывает в OutPosition.Y значение OutFloat[1]
1950 Записывает в OutPosition.Z значение OutFloat[2]
1952 Возвращает Result
```

<a id="sym-1405769"></a>

## Chaos::GJKRaycast2SameSpaceImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 1962 · function

```
bool Chaos::GJKRaycast2SameSpaceImpl(const FGeomGJKHelperSIMD & A,const FGeomGJKHelperSIMD & B,const TVector<FReal,3> & Start,const TVector<FReal,3> & RayDir,const FReal RayLength,FReal & OutTime,TVector<FReal,3> & OutPosition,TVector<FReal,3> & OutNormal,const FReal GivenThicknessA,bool bComputeMTD,const TVector<FReal,3> & InitialDir,const FReal GivenThicknessB)
```

AST · строки 1962–1989

```
1965 Объявляет — const VectorRegister4Float UnusedRotation = GlobalVectorConstants::Float0001;
1966 Объявляет — const VectorRegister4Float Translation = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(Start.X, Start.Y, Start.Z, 0.0));
1968 Объявляет — const VectorRegister4Float InitialDirSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(InitialDir[0], InitialDir[1], InitialDir[2], 0.0));
1969 Объявляет — const VectorRegister4Float RayDirSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(RayDir[0], RayDir[1], RayDir[2], 0.0));
1971 Объявляет — FRealSingle OutTimeFloat = 0.0f;
1972 Объявляет — VectorRegister4Float OutPositionSimd, OutNormalSimd;
1973 Объявляет — const bool Result = GJKRaycast2ImplSimd<VectorRegister4Float, EGJKTestSpace::SameSpace>(A, B, UnusedRotation, Translation, RayDirSimd, static_cast<FRealSingle>(RayLength), OutTimeFloat, OutPositionSimd, OutNormalSimd, bComputeMTD, InitialDirSimd);
1975 Записывает в OutTime значение static_cast<double>(OutTimeFloat)
1977 Объявляет — alignas(16) FRealSingle OutFloat[4];
1978 Вызывает VectorStoreAligned(OutNormalSimd, OutFloat)
1979 Записывает в OutNormal.X значение OutFloat[0]
1980 Записывает в OutNormal.Y значение OutFloat[1]
1981 Записывает в OutNormal.Z значение OutFloat[2]
1983 Вызывает VectorStoreAligned(OutPositionSimd, OutFloat)
1984 Записывает в OutPosition.X значение OutFloat[0]
1985 Записывает в OutPosition.Y значение OutFloat[1]
1986 Записывает в OutPosition.Z значение OutFloat[2]
1988 Возвращает Result
```

<a id="sym-1405770"></a>

## Chaos::GJKDistanceInitialV

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 2000 · function

```
TVector<T,3> Chaos::GJKDistanceInitialV(const TGeometryA & A,const TGeometryB & B,const TRigidTransform<T,3> & BToATM)
```

Возвращает результат GJKDistanceInitialVFromRelativeTransform с аргументами A, B, BToATM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2000–2003

```
2002 Возвращает GJKDistanceInitialVFromRelativeTransform(A, B, BToATM)
```

<a id="sym-1405771"></a>

## Chaos::GJKDistanceInitialVFromRelativeTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 2009 · function

```
TVector<T,3> Chaos::GJKDistanceInitialVFromRelativeTransform(const TGeometryA & A,const TGeometryB & B,const TRigidTransform<T,3> & BToATM)
```

AST · строки 2009–2023

```
2011 Объявляет — FVec3 Direction = BToATM.GetTranslation();
2012 Если (Direction.IsZero())
2014   Записывает в Direction значение TVec3<T>(1, 0, 0)
2016 Объявляет — const TVector<T, 3> DirectionInB = BToATM.GetRotation().Inverse() * Direction;
2018 Объявляет — int32 UnusedVertexIndex = INDEX_NONE;
2019 Объявляет — const TVector<T, 3> SupportA = A.SupportCore(Direction, A.GetMarginf(), (T*)nullptr, UnusedVertexIndex);
2020 Объявляет — const TVector<T, 3> SupportBLocal = B.SupportCore(-DirectionInB, B.GetMarginf(), (T*)nullptr, UnusedVertexIndex);
2021 Объявляет — const TVector<T, 3> SupportB = BToATM.TransformPositionNoScale(SupportBLocal);
2022 Возвращает SupportA - SupportB
```

<a id="sym-1405772"></a>

## Chaos::GJKDistanceInitialVFromDirection

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 2035 · function

```
TVec3<T> Chaos::GJKDistanceInitialVFromDirection(const TGeometryA & A,const TGeometryB & B,TVec3<T> Direction)
```

AST · строки 2035–2045

```
2037 Если (Direction.IsZero())
2039   Записывает в Direction значение TVec3<T>(1, 0, 0)
2041 Объявляет — int32 UnusedVertexIndex = INDEX_NONE;
2042 Объявляет — const TVec3<T> SupportA = A.SupportCore(Direction, A.GetMargin(), nullptr, UnusedVertexIndex);
2043 Объявляет — const TVec3<T> SupportB = B.SupportCore(-Direction, B.GetMargin(), nullptr, UnusedVertexIndex);
2044 Возвращает SupportA - SupportB
```

<a id="sym-1405773"></a>

## Chaos::GJKDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/GJK.h, строка 2086 · function

```
EGJKDistanceResult Chaos::GJKDistance(const GJKShapeTypeA & A,const GJKShapeTypeB & B,const TVec3<T> & InitialV,T & OutDistance,TVec3<T> & OutNearestA,TVec3<T> & OutNearestB,TVec3<T> & OutNormalA,const T Epsilon=(T)1e-3,const int32 MaxIts=16)
```

AST · строки 2086–2168

```
2088 Объявляет — FSimplex SimplexIDs;
2089 Объявляет — TVec3<T> Simplex[4], SimplexA[4], SimplexB[4];
2090 Объявляет — T Barycentric[4] = { -1, -1, -1, -1 };
2092 Объявляет — const T AMargin = A.GetMargin();
2093 Объявляет — const T BMargin = B.GetMargin();
2094 Объявляет — T Mu = 0;
2098 Объявляет — TVec3<T> V = InitialV;
2099 Объявляет — T VLen = V.Size();
2100 Объявляет — int32 VertexIndexA = INDEX_NONE, VertexIndexB = INDEX_NONE;
2102 Объявляет — int32 It = 0;
2103 Цикл с условием — while (VLen > Epsilon)
2108   Объявляет — const TVec3<T> SupportA = A.SupportCore(-V, AMargin, nullptr, VertexIndexA);
2109   Объявляет — const TVec3<T> SupportB = B.SupportCore(V, BMargin, nullptr, VertexIndexB);
2110   Объявляет — const TVec3<T> W = SupportA - SupportB;
2112   Объявляет — T D = TVec3<T>::DotProduct(V, W) / VLen;
2113   Записывает в Mu значение FMath::Max(Mu, D)
2116   Объявляет — bool bCloseEnough = ((VLen - Mu) < Epsilon);
2117   Если (bCloseEnough || (++It > MaxIts))
2123     Если (SimplexIDs.NumVerts == 0)
2126       Записывает в OutNearestA значение SupportA
2127       Записывает в OutNearestB значение SupportB
2129     Иначе
2132       Записывает в OutNearestA значение TVec3<T>(0, 0, 0)
2133       Записывает в OutNearestB значение TVec3<T>(0, 0, 0)
2134       Цикл — for (int32 VertIndex = 0; VertIndex < SimplexIDs.NumVerts; ++VertIndex)
2136         Объявляет — int32 WIndex = SimplexIDs[VertIndex];
2137         Вызывает check(Barycentric[WIndex] >= (T)0)
2138         Обновляет OutNearestA операцией += с Barycentric[WIndex] * SimplexA[WIndex]
2139         Обновляет OutNearestB операцией += с Barycentric[WIndex] * SimplexB[WIndex]
2142     Объявляет — const TVec3<T> NormalA = -V / VLen;
2143     Записывает в OutDistance значение VLen - (AMargin + BMargin)
2144     Обновляет OutNearestA операцией += с AMargin * NormalA
2145     Обновляет OutNearestB операцией -= с BMargin * NormalA
2146     Записывает в OutNormalA значение NormalA
2149     Записывает в OutNearestB значение B.InverseTransformPositionNoScale(OutNearestB)
2151     Возвращает (OutDistance >= 0.0f) ? EGJKDistanceResult::Separated : EGJKDistanceResult::Contact
2155   Записывает в SimplexIDs[SimplexIDs.NumVerts] значение SimplexIDs.NumVerts
2156   Записывает в Simplex[SimplexIDs.NumVerts] значение W
2157   Записывает в SimplexA[SimplexIDs.NumVerts] значение SupportA
2158   Записывает в SimplexB[SimplexIDs.NumVerts] значение SupportB
2159   Операция — ++SimplexIDs.NumVerts
2162   Записывает в V значение SimplexFindClosestToOrigin(Simplex, SimplexIDs, Barycentric, SimplexA, SimplexB)
2163   Записывает в VLen значение V.Size()
2167 Возвращает EGJKDistanceResult::DeepContact
```

<a id="sym-1405774"></a>

## Chaos::TGJKShape::TGJKShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 31 · function

```
Chaos::TGJKShape::TGJKShape(const FShapeType & InShape)
```

AST · строки 31–31

```
31 Инициализирует — : Shape(InShape)
31 Пустое тело функции.
```

<a id="sym-1405775"></a>

## Chaos::TGJKShape::InverseTransformPositionNoScale

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 33 · function

```
FVec3 Chaos::TGJKShape::InverseTransformPositionNoScale(const FVec3 & V) const
```

AST · строки 33–36

```
35 Возвращает V
```

<a id="sym-1405776"></a>

## Chaos::TGJKShape::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 38 · function

```
FReal Chaos::TGJKShape::GetMargin() const
```

AST · строки 38–41

```
40 Возвращает 0.0
```

<a id="sym-1405777"></a>

## Chaos::TGJKShape::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 43 · function

```
FRealSingle Chaos::TGJKShape::GetMarginf() const
```

AST · строки 43–46

```
45 Возвращает 0.0f
```

<a id="sym-1405778"></a>

## Chaos::TGJKShape::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 48 · function

```
FVec3 Chaos::TGJKShape::SupportCore(const FVec3 Dir,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

Возвращает результат Shape.Support с аргументами Dir, InMargin, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Shape.Support(Dir, InMargin, VertexIndex)
```

<a id="sym-1405779"></a>

## Chaos::TGJKShape::IsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 53 · function

```
bool Chaos::TGJKShape::IsConvex() const
```

Возвращает результат Shape.IsConvex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Shape.IsConvex()
```

<a id="sym-1405780"></a>

## Chaos::TGJKShape::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 58 · function

```
FString Chaos::TGJKShape::ToString() const
```

AST · строки 58–61

```
60 Возвращает FString::Printf(TEXT("TGJKShape: %s"), *Shape.ToString())
```

<a id="sym-1405781"></a>

## Chaos::TGJKShapeTransformed::TGJKShapeTransformed

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 77 · function

```
Chaos::TGJKShapeTransformed::TGJKShapeTransformed(const FShapeType & InShape,const FRigidTransform3 & InTransform)
```

AST · строки 77–80

```
78 Инициализирует — : Transform(InTransform) , Shape(InShape)
80 Пустое тело функции.
```

<a id="sym-1405782"></a>

## Chaos::TGJKShapeTransformed::GetTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 82 · function

```
const FRigidTransform3 & Chaos::TGJKShapeTransformed::GetTransform() const
```

Границы Ctags · строки 82–85

```
84 Возвращает Transform
```

<a id="sym-1405783"></a>

## Chaos::TGJKShapeTransformed::InverseTransformPositionNoScale

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 87 · function

```
FVec3 Chaos::TGJKShapeTransformed::InverseTransformPositionNoScale(const FVec3 & V) const
```

Возвращает результат Transform.InverseTransformPositionNoScale с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Transform.InverseTransformPositionNoScale(V)
```

<a id="sym-1405784"></a>

## Chaos::TGJKShapeTransformed::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 92 · function

```
FReal Chaos::TGJKShapeTransformed::GetMargin() const
```

AST · строки 92–95

```
94 Возвращает 0.0f
```

<a id="sym-1405785"></a>

## Chaos::TGJKShapeTransformed::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 97 · function

```
FVec3 Chaos::TGJKShapeTransformed::SupportCore(const FVec3 Dir,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 97–102

```
99 Объявляет — const FVec3 LocalDir = Transform.InverseTransformVectorNoScale(Dir);
100 Объявляет — const FVec3 LocalSupport = Shape.Support(LocalDir, InMargin, VertexIndex);
101 Возвращает Transform.TransformPositionNoScale(LocalSupport)
```

<a id="sym-1405786"></a>

## Chaos::TGJKShapeTransformed::IsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 104 · function

```
bool Chaos::TGJKShapeTransformed::IsConvex() const
```

Возвращает результат Shape.IsConvex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Shape.IsConvex()
```

<a id="sym-1405787"></a>

## Chaos::TGJKShapeTransformed::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 109 · function

```
FString Chaos::TGJKShapeTransformed::ToString() const
```

AST · строки 109–112

```
111 Возвращает FString::Printf(TEXT("TGJKShapeTransformed: %s"), *Shape.ToString())
```

<a id="sym-1405788"></a>

## Chaos::TGJKCoreShape::TGJKCoreShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 134 · function

```
Chaos::TGJKCoreShape::TGJKCoreShape(const FShapeType & InShape)
```

AST · строки 134–137

```
135 Инициализирует — : Shape(InShape) , Margin(InShape.GetMarginf())
137 Пустое тело функции.
```

<a id="sym-1405789"></a>

## Chaos::TGJKCoreShape::TGJKCoreShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 139 · function

```
Chaos::TGJKCoreShape::TGJKCoreShape(const FShapeType & InShape,const FReal InMargin)
```

AST · строки 139–142

```
140 Инициализирует — : Shape(InShape) , Margin(FRealSingle(InMargin))
142 Пустое тело функции.
```

<a id="sym-1405790"></a>

## Chaos::TGJKCoreShape::TGJKCoreShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 144 · function

```
Chaos::TGJKCoreShape::TGJKCoreShape(const FShapeType & InShape,const FRealSingle InMargin)
```

AST · строки 144–147

```
145 Инициализирует — : Shape(InShape) , Margin(InMargin)
147 Пустое тело функции.
```

<a id="sym-1405791"></a>

## Chaos::TGJKCoreShape::InverseTransformPositionNoScale

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 149 · function

```
FVec3 Chaos::TGJKCoreShape::InverseTransformPositionNoScale(const FVec3 & V) const
```

AST · строки 149–152

```
151 Возвращает V
```

<a id="sym-1405792"></a>

## Chaos::TGJKCoreShape::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 154 · function

```
FReal Chaos::TGJKCoreShape::GetMargin() const
```

AST · строки 154–157

```
156 Возвращает Margin
```

<a id="sym-1405793"></a>

## Chaos::TGJKCoreShape::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 159 · function

```
FRealSingle Chaos::TGJKCoreShape::GetMarginf() const
```

AST · строки 159–162

```
161 Возвращает Margin
```

<a id="sym-1405794"></a>

## Chaos::TGJKCoreShape::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 164 · function

```
FVec3 Chaos::TGJKCoreShape::SupportCore(const FVec3 Dir,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

Возвращает результат Shape.SupportCore с аргументами Dir, InMargin, OutSupportDelta, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает Shape.SupportCore(Dir, InMargin, OutSupportDelta, VertexIndex)
```

<a id="sym-1405795"></a>

## Chaos::TGJKCoreShape::IsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 169 · function

```
bool Chaos::TGJKCoreShape::IsConvex() const
```

Возвращает результат Shape.IsConvex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Shape.IsConvex()
```

<a id="sym-1405796"></a>

## Chaos::TGJKCoreShape::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 174 · function

```
FString Chaos::TGJKCoreShape::ToString() const
```

AST · строки 174–177

```
176 Возвращает FString::Printf(TEXT("TGJKCoreShape: %s, Margin: %f"), *Shape.ToString(), GetMargin())
```

<a id="sym-1405797"></a>

## Chaos::TGJKCoreShapeTransformed::TGJKCoreShapeTransformed

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 194 · function

```
Chaos::TGJKCoreShapeTransformed::TGJKCoreShapeTransformed(const FShapeType & InShape,const FRigidTransform3 & InTransform)
```

AST · строки 194–198

```
195 Инициализирует — : Transform(InTransform) , Shape(InShape) , Margin(InShape.GetMarginf())
198 Пустое тело функции.
```

<a id="sym-1405798"></a>

## Chaos::TGJKCoreShapeTransformed::TGJKCoreShapeTransformed

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 200 · function

```
Chaos::TGJKCoreShapeTransformed::TGJKCoreShapeTransformed(const FShapeType & InShape,const FReal InMargin,const FRigidTransform3 & InTransform)
```

AST · строки 200–204

```
201 Инициализирует — : Transform(InTransform) , Shape(InShape) , Margin(FRealSingle(InMargin))
204 Пустое тело функции.
```

<a id="sym-1405799"></a>

## Chaos::TGJKCoreShapeTransformed::GetTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 206 · function

```
const FRigidTransform3 & Chaos::TGJKCoreShapeTransformed::GetTransform() const
```

Границы Ctags · строки 206–209

```
208 Возвращает Transform
```

<a id="sym-1405800"></a>

## Chaos::TGJKCoreShapeTransformed::InverseTransformPositionNoScale

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 211 · function

```
FVec3 Chaos::TGJKCoreShapeTransformed::InverseTransformPositionNoScale(const FVec3 & V) const
```

Возвращает результат Transform.InverseTransformPositionNoScale с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Transform.InverseTransformPositionNoScale(V)
```

<a id="sym-1405801"></a>

## Chaos::TGJKCoreShapeTransformed::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 216 · function

```
FReal Chaos::TGJKCoreShapeTransformed::GetMargin() const
```

Возвращает результат FReal с аргументами Margin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает FReal(Margin)
```

<a id="sym-1405802"></a>

## Chaos::TGJKCoreShapeTransformed::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 221 · function

```
FRealSingle Chaos::TGJKCoreShapeTransformed::GetMarginf() const
```

AST · строки 221–224

```
223 Возвращает Margin
```

<a id="sym-1405803"></a>

## Chaos::TGJKCoreShapeTransformed::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 226 · function

```
FVec3 Chaos::TGJKCoreShapeTransformed::SupportCore(const FVec3 Dir,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 226–231

```
228 Объявляет — const FVec3 LocalDir = Transform.InverseTransformVectorNoScale(Dir);
229 Объявляет — const FVec3 LocalSupport = Shape.SupportCore(LocalDir, InMargin, OutSupportDelta, VertexIndex);
230 Возвращает Transform.TransformPositionNoScale(LocalSupport)
```

<a id="sym-1405804"></a>

## Chaos::TGJKCoreShapeTransformed::IsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 233 · function

```
bool Chaos::TGJKCoreShapeTransformed::IsConvex() const
```

Возвращает результат Shape.IsConvex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает Shape.IsConvex()
```

<a id="sym-1405805"></a>

## Chaos::TGJKCoreShapeTransformed::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 238 · function

```
FString Chaos::TGJKCoreShapeTransformed::ToString() const
```

AST · строки 238–241

```
240 Возвращает FString::Printf(TEXT("TGJKCoreShapeTransformed: %s"), *Shape.ToString())
```

<a id="sym-1405806"></a>

## Chaos::FGJKSphere::FGJKSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 255 · function

```
Chaos::FGJKSphere::FGJKSphere(const FVec3 InCenter,const FReal InRadius)
```

AST · строки 255–258

```
256 Инициализирует — : Center(InCenter), Radius(InRadius)
257 Пустое тело функции.
```

<a id="sym-1405807"></a>

## Chaos::FGJKSphere::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 260 · function

```
const FVec3 & Chaos::FGJKSphere::GetCenter() const
```

Границы Ctags · строки 260–263

```
262 Возвращает Center
```

<a id="sym-1405808"></a>

## Chaos::FGJKSphere::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 265 · function

```
FReal Chaos::FGJKSphere::GetRadius() const
```

AST · строки 265–268

```
267 Возвращает Radius
```

<a id="sym-1405809"></a>

## Chaos::FGJKSphere::InverseTransformPositionNoScale

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 270 · function

```
FVec3 Chaos::FGJKSphere::InverseTransformPositionNoScale(const FVec3 & V) const
```

AST · строки 270–273

```
272 Возвращает V
```

<a id="sym-1405810"></a>

## Chaos::FGJKSphere::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 275 · function

```
const FVec3 & Chaos::FGJKSphere::SupportCore(const FVec3 & Direction,const FReal InMargin,FReal * MaxMarginDelta,int32 & VertexIndex) const
```

Границы Ctags · строки 275–279

```
277 Записывает в VertexIndex значение 0
278 Возвращает Center
```

<a id="sym-1405811"></a>

## Chaos::FGJKSphere::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 281 · function

```
FReal Chaos::FGJKSphere::GetMargin() const
```

AST · строки 281–284

```
283 Возвращает Radius
```

<a id="sym-1405812"></a>

## Chaos::FGJKSphere::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 286 · function

```
FString Chaos::FGJKSphere::ToString() const
```

AST · строки 286–289

```
288 Возвращает FString::Printf(TEXT("FGJKSphere: Center: [%f, %f, %f], Radius: %f"), Center.X, Center.Y, Center.Z, Radius)
```

<a id="sym-1405813"></a>

## Chaos::FGJKSphereSingleSIMD::FGJKSphereSingleSIMD

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 299 · function

```
Chaos::FGJKSphereSingleSIMD::FGJKSphereSingleSIMD(const FVec3f & InCenter,FRealSingle InRadius)
```

AST · строки 299–303

```
300 Инициализирует — : Radius(InRadius)
302 Записывает в Center значение MakeVectorRegisterFloat(InCenter.X, InCenter.Y, InCenter.Z, 0.0f)
```

<a id="sym-1405814"></a>

## Chaos::FGJKSphereSingleSIMD::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 305 · function

```
VectorRegister4Float Chaos::FGJKSphereSingleSIMD::SupportCoreSimd(const VectorRegister4Float V,const FRealSingle InMargin) const
```

AST · строки 305–308

```
307 Возвращает Center
```

<a id="sym-1405815"></a>

## Chaos::FGJKSphereSingleSIMD::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 310 · function

```
FRealSingle Chaos::FGJKSphereSingleSIMD::GetRadius() const
```

AST · строки 310–313

```
312 Возвращает Radius
```

<a id="sym-1405816"></a>

## Chaos::FGJKSphereSingleSIMD::GetRadiusf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 315 · function

```
FRealSingle Chaos::FGJKSphereSingleSIMD::GetRadiusf() const
```

AST · строки 315–318

```
317 Возвращает Radius
```

<a id="sym-1405817"></a>

## Chaos::FGJKSphereSingleSIMD::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 320 · function

```
FRealSingle Chaos::FGJKSphereSingleSIMD::GetMargin() const
```

AST · строки 320–323

```
322 Возвращает Radius
```

<a id="sym-1405818"></a>

## Chaos::FGJKSphereSingleSIMD::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 325 · function

```
FRealSingle Chaos::FGJKSphereSingleSIMD::GetMarginf() const
```

AST · строки 325–328

```
327 Возвращает Radius
```

<a id="sym-1405819"></a>

## Chaos::FGJKCapsuleSingleSIMD::FGJKCapsuleSingleSIMD

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 338 · function

```
Chaos::FGJKCapsuleSingleSIMD::FGJKCapsuleSingleSIMD(const FVec3f & InPointA,const FVec3f & InPointB,const FVec3f & InAxis,const FRealSingle InRadius)
```

AST · строки 338–344

```
339 Инициализирует — : Radius(InRadius)
341 Записывает в Axis значение MakeVectorRegisterFloat(InAxis.X, InAxis.Y, InAxis.Z, 0.0f)
342 Записывает в PointA значение MakeVectorRegisterFloat(InPointA.X, InPointA.Y, InPointA.Z, 0.0f)
343 Записывает в PointB значение MakeVectorRegisterFloat(InPointB.X, InPointB.Y, InPointB.Z, 0.0f)
```

<a id="sym-1405820"></a>

## Chaos::FGJKCapsuleSingleSIMD::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 346 · function

```
VectorRegister4Float Chaos::FGJKCapsuleSingleSIMD::SupportCoreSimd(const VectorRegister4Float V,FRealSingle InMargin) const
```

AST · строки 346–352

```
348 Объявляет — const VectorRegister4Float Dot = VectorDot3(V, Axis);
350 Объявляет — const VectorRegister4Float Mask = VectorCompareGE(Dot, GlobalVectorConstants::FloatZero);
351 Возвращает VectorSelect(Mask, PointB, PointA)
```

<a id="sym-1405821"></a>

## Chaos::FGJKCapsuleSingleSIMD::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 354 · function

```
FRealSingle Chaos::FGJKCapsuleSingleSIMD::GetRadius() const
```

AST · строки 354–357

```
356 Возвращает Radius
```

<a id="sym-1405822"></a>

## Chaos::FGJKCapsuleSingleSIMD::GetRadiusf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 359 · function

```
FRealSingle Chaos::FGJKCapsuleSingleSIMD::GetRadiusf() const
```

AST · строки 359–362

```
361 Возвращает Radius
```

<a id="sym-1405823"></a>

## Chaos::FGJKCapsuleSingleSIMD::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 364 · function

```
FRealSingle Chaos::FGJKCapsuleSingleSIMD::GetMargin() const
```

AST · строки 364–367

```
366 Возвращает Radius
```

<a id="sym-1405824"></a>

## Chaos::FGJKCapsuleSingleSIMD::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 369 · function

```
FRealSingle Chaos::FGJKCapsuleSingleSIMD::GetMarginf() const
```

AST · строки 369–372

```
371 Возвращает Radius
```

<a id="sym-1405825"></a>

## Chaos::MakeGJKShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 383 · function

```
TGJKShape<T_SHAPE> Chaos::MakeGJKShape(const T_SHAPE & InShape)
```

AST · строки 383–386

```
385 Возвращает TGJKShape<T_SHAPE>(InShape)
```

<a id="sym-1405826"></a>

## Chaos::MakeGJKCoreShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GJKShape.h, строка 390 · function

```
TGJKCoreShape<T_SHAPE> Chaos::MakeGJKCoreShape(const T_SHAPE & InShape)
```

AST · строки 390–393

```
392 Возвращает TGJKCoreShape<T_SHAPE>(InShape)
```

<a id="sym-1405827"></a>

## Chaos::FShapeOrShapesArray::FShapeOrShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 54 · prototype

```
Chaos::FShapeOrShapesArray::FShapeOrShapesArray(const FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396509)

Комментарий исходника

```
Store particle's shape array if particle has union geometry, otherwise individual shape.
```

<a id="sym-1405828"></a>

## Chaos::FShapeOrShapesArray::FShapeOrShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 56 · function

```
Chaos::FShapeOrShapesArray::FShapeOrShapesArray()
```

AST · строки 56–59

```
57 Инициализирует — : Shape(nullptr) , bIsSingleShape(true)
59 Пустое тело функции.
```

<a id="sym-1405829"></a>

## Chaos::FShapeOrShapesArray::FShapeOrShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 61 · function

```
Chaos::FShapeOrShapesArray::FShapeOrShapesArray(const FPerShapeData * InShape)
```

AST · строки 61–64

```
62 Инициализирует — : Shape(InShape) , bIsSingleShape(true)
64 Пустое тело функции.
```

<a id="sym-1405830"></a>

## Chaos::FShapeOrShapesArray::FShapeOrShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 66 · function

```
Chaos::FShapeOrShapesArray::FShapeOrShapesArray(const FShapesArray * InShapeArray)
```

AST · строки 66–69

```
67 Инициализирует — : ShapeArray(InShapeArray) , bIsSingleShape(false)
69 Пустое тело функции.
```

<a id="sym-1405831"></a>

## Chaos::FShapeOrShapesArray::IsSingleShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 71 · function

```
bool Chaos::FShapeOrShapesArray::IsSingleShape() const
```

AST · строки 71–71

```
71 Возвращает bIsSingleShape
```

<a id="sym-1405832"></a>

## Chaos::FShapeOrShapesArray::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 73 · function

```
bool Chaos::FShapeOrShapesArray::IsValid() const
```

Результат определяет оператор != для левого операнда Shape и правого операнда nullptr.

AST · строки 73–73

```
73 Возвращает Shape != nullptr
```

<a id="sym-1405833"></a>

## Chaos::FShapeOrShapesArray::GetShape

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 76 · function

```
const FPerShapeData * Chaos::FShapeOrShapesArray::GetShape() const
```

AST · строки 76–80

```
78 Вызывает check(bIsSingleShape)
79 Возвращает Shape
```

<a id="sym-1405834"></a>

## Chaos::FShapeOrShapesArray::GetShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 83 · function

```
const FShapesArray * Chaos::FShapeOrShapesArray::GetShapesArray() const
```

AST · строки 83–87

```
85 Вызывает check(!bIsSingleShape)
86 Возвращает ShapeArray
```

<a id="sym-1405835"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 99 · function

```
uint32 Chaos::GetTypeHash(const FParticleID & Unique)
```

AST · строки 99–102

```
101 Возвращает ::GetTypeHash(Unique.GlobalID)
```

<a id="sym-1405836"></a>

## Chaos::FWeakParticleHandle::FWeakParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 110 · prototype

```
Chaos::FWeakParticleHandle::FWeakParticleHandle()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405837"></a>

## Chaos::FWeakParticleHandle::FWeakParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 111 · function

```
Chaos::FWeakParticleHandle::FWeakParticleHandle(TGeometryParticleHandle<FReal,3> * InHandle)
```

AST · строки 111–111

```
111 Инициализирует — : SharedData(MakeShared<FData, ESPMode::ThreadSafe>(FData{InHandle}))
111 Пустое тело функции.
```

<a id="sym-1405838"></a>

## Chaos::FWeakParticleHandle::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 114 · function

```
TGeometryParticleHandle<FReal,3> * Chaos::FWeakParticleHandle::GetHandleUnsafe() const
```

AST · строки 114–117

```
116 Возвращает SharedData->Handle
```

<a id="sym-1405839"></a>

## Chaos::FWeakParticleHandle::GetHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 119 · function

```
TGeometryParticleHandle<FReal,3> * Chaos::FWeakParticleHandle::GetHandle() const
```

Выбирает возвращаемое выражение по условию SharedData. При истинном условии вычисляется SharedData->Handle, при ложном — nullptr.

AST · строки 119–119

```
119 Возвращает SharedData ? SharedData->Handle : nullptr
```

<a id="sym-1405840"></a>

## Chaos::FWeakParticleHandle::ResetHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 120 · function

```
void Chaos::FWeakParticleHandle::ResetHandle()
```

AST · строки 120–126

```
122 Если (SharedData)
124   Записывает в SharedData->Handle значение nullptr
```

<a id="sym-1405841"></a>

## Chaos::FWeakParticleHandle::IsInitialized

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 128 · function

```
bool Chaos::FWeakParticleHandle::IsInitialized()
```

Результат определяет оператор != для левого операнда SharedData и правого операнда nullptr.

AST · строки 128–131

```
130 Возвращает SharedData != nullptr
```

<a id="sym-1405842"></a>

## Chaos::TGeometryParticlesImp::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 162 · prototype

```
TGeometryParticlesImp<T,d,SimType> * Chaos::TGeometryParticlesImp::SerializationFactory(FChaosArchive & Ar,TGeometryParticlesImp<T,d,SimType> * Particles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396515)

<a id="sym-1405843"></a>

## Chaos::TGeometryParticlesImp::TGeometryParticlesImp

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 164 · function

```
Chaos::TGeometryParticlesImp::TGeometryParticlesImp()
```

AST · строки 164–170

```
165 Инициализирует — : TSimpleGeometryParticles<T, d>() , MContainerListMask(EGeometryParticleListMask::None)
168 Записывает в MParticleType значение EParticleType::Static
169 Вызывает RegisterArrays()
```

<a id="sym-1405844"></a>

## Chaos::TGeometryParticlesImp::TGeometryParticlesImp

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 171 · prototype

```
Chaos::TGeometryParticlesImp::TGeometryParticlesImp(const TGeometryParticlesImp<T,d,SimType> & Other)
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405845"></a>

## Chaos::TGeometryParticlesImp::TGeometryParticlesImp

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 172 · function

```
Chaos::TGeometryParticlesImp::TGeometryParticlesImp(TGeometryParticlesImp<T,d,SimType> && Other)
```

AST · строки 172–204

```
173 Инициализирует — : TSimpleGeometryParticles<T, d>(MoveTemp(Other)) , MContainerListMask(Other.MContainerListMask) , MUniqueIdx(MoveTemp(Other.MUniqueIdx)) , MGeometryParticleHandle(MoveTemp(Other.MGeometryParticleHandle)) , MGeometryParticle(MoveTemp(Other.MGeometryParticle)) , MPhysicsProxy(MoveTemp(Other.MPhysicsProxy)) , MHasCollision(MoveTemp(Other.MHasCollision)) , MShapesArray(MoveTemp(Other.MShapesArray)) , MLocalBounds(MoveTemp(Other.MLocalBounds)) , MCCDAxisThreshold(MoveTemp(Other.MCCDAxisThreshold)) , MWorldSpaceInflatedBounds(MoveTemp(Other.MWorldSpaceInflatedBounds)) , MHasBounds(MoveTemp(Other.MHasBounds)) , MSpatialIdx(MoveTemp(Other.MSpatialIdx)) , MSyncState(MoveTemp(Other.MSyncState)) , MWeakParticleHandle(MoveTemp(Other.MWeakParticleHandle)) , MParticleConstraints(MoveTemp(Other.MParticleConstraints)) , MParticleCollisions(MoveTemp(Other.MParticleCollisions)) , MGraphNode(MoveTemp(Other.MGraphNode)) , MResimType(MoveTemp(Other.MResimType)) , MEnabledDuringResim(MoveTemp(Other.MEnabledDuringResim)) , MLightWeightDisabled(MoveTemp(Other.MLightWeightDisabled)) #if CHAOS_DETERMINISTIC , MParticleIDs(MoveTemp(Other.MParticleIDs)) #endif #if CHAOS_DEBUG_NAME , MDebugName(MoveTemp(Other.MDebugName))
202 Записывает в MParticleType значение EParticleType::Static
203 Вызывает RegisterArrays()
```

<a id="sym-1405846"></a>

## Chaos::TGeometryParticlesImp::IsRigidBodySim

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 206 · function

```
bool Chaos::TGeometryParticlesImp::IsRigidBodySim()
```

Результат определяет оператор == для левого операнда SimType и правого операнда EGeometryParticlesSimType::RigidBodySim.

AST · строки 206–206

```
206 Возвращает SimType == EGeometryParticlesSimType::RigidBodySim
```

<a id="sym-1405847"></a>

## Chaos::TGeometryParticlesImp::TGeometryParticlesImp

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 208 · function

```
Chaos::TGeometryParticlesImp::TGeometryParticlesImp(TParticles<T,d> && Other)
```

AST · строки 208–214

```
209 Инициализирует — : TSimpleGeometryParticles<T, d>(MoveTemp(Other)) , MContainerListMask(EGeometryParticleListMask::None)
212 Записывает в MParticleType значение EParticleType::Static
213 Вызывает RegisterArrays()
```

<a id="sym-1405848"></a>

## Chaos::TGeometryParticlesImp::~TGeometryParticlesImp

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 216 · prototype

```
Chaos::TGeometryParticlesImp::~TGeometryParticlesImp()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405849"></a>

## Chaos::TGeometryParticlesImp::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 218 · function

```
FUniqueIdx Chaos::TGeometryParticlesImp::UniqueIdx(const int32 Index) const
```

Возвращает результат индексирования MUniqueIdx значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MUniqueIdx.

AST · строки 218–218

```
218 Возвращает MUniqueIdx[Index]
```

<a id="sym-1405850"></a>

## Chaos::TGeometryParticlesImp::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 219 · function

```
FUniqueIdx & Chaos::TGeometryParticlesImp::UniqueIdx(const int32 Index)
```

Возвращает результат индексирования MUniqueIdx значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MUniqueIdx.

Границы Ctags · строки 219–219

```
219 Возвращает MUniqueIdx[Index]
```

<a id="sym-1405851"></a>

## Chaos::TGeometryParticlesImp::SyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 221 · function

```
ESyncState & Chaos::TGeometryParticlesImp::SyncState(const int32 Index)
```

Границы Ctags · строки 221–221

```
221 Возвращает MSyncState[Index].State
```

<a id="sym-1405852"></a>

## Chaos::TGeometryParticlesImp::SyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 222 · function

```
ESyncState Chaos::TGeometryParticlesImp::SyncState(const int32 Index) const
```

AST · строки 222–222

```
222 Возвращает MSyncState[Index].State
```

<a id="sym-1405853"></a>

## Chaos::TGeometryParticlesImp::Geometry

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 226 · function

```
TSerializablePtr<FImplicitObject> Chaos::TGeometryParticlesImp::Geometry(const int32 Index) const
```

AST · строки 226–226

```
226 Вызывает check(false)
226 Возвращает TSerializablePtr<FImplicitObject>()
```

<a id="sym-1405854"></a>

## Chaos::TGeometryParticlesImp::DynamicGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 229 · function

```
const TUniquePtr<FImplicitObject> & Chaos::TGeometryParticlesImp::DynamicGeometry(const int32 Index) const
```

Границы Ctags · строки 229–234

```
231 Вызывает check(false)
232 Объявляет — static TUniquePtr<FImplicitObject> DummyPtr;
233 Возвращает DummyPtr
```

<a id="sym-1405855"></a>

## Chaos::TGeometryParticlesImp::SharedGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 237 · function

```
const TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> & Chaos::TGeometryParticlesImp::SharedGeometry(const int32 Index) const
```

Границы Ctags · строки 237–242

```
239 Вызывает check(false)
240 Объявляет — static TSharedPtr<const FImplicitObject, ESPMode::ThreadSafe> DummyPtr;
241 Возвращает DummyPtr
```

<a id="sym-1405856"></a>

## Chaos::TGeometryParticlesImp::HasCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 244 · function

```
bool Chaos::TGeometryParticlesImp::HasCollision(const int32 Index) const
```

Возвращает результат индексирования MHasCollision значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MHasCollision.

AST · строки 244–244

```
244 Возвращает MHasCollision[Index]
```

<a id="sym-1405857"></a>

## Chaos::TGeometryParticlesImp::HasCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 245 · function

```
bool & Chaos::TGeometryParticlesImp::HasCollision(const int32 Index)
```

Возвращает результат индексирования MHasCollision значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MHasCollision.

Границы Ctags · строки 245–245

```
245 Возвращает MHasCollision[Index]
```

<a id="sym-1405858"></a>

## Chaos::TGeometryParticlesImp::ShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 247 · function

```
const FShapesArray & Chaos::TGeometryParticlesImp::ShapesArray(const int32 Index) const
```

Границы Ctags · строки 247–247

```
247 Возвращает reinterpret_cast<const FShapesArray&>(MShapesArray[Index])
```

<a id="sym-1405859"></a>

## Chaos::TGeometryParticlesImp::RemoveShapesAtSortedIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 248 · prototype

```
void Chaos::TGeometryParticlesImp::RemoveShapesAtSortedIndices(const int32 ParticleIndex,const TArrayView<const int32> & InIndices)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396510)

<a id="sym-1405860"></a>

## Chaos::TGeometryParticlesImp::ShapeInstances

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 250 · function

```
const FShapeInstanceArray & Chaos::TGeometryParticlesImp::ShapeInstances(const int32 Index) const
```

Возвращает результат индексирования MShapesArray значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MShapesArray.

Границы Ctags · строки 250–250

```
250 Возвращает MShapesArray[Index]
```

<a id="sym-1405861"></a>

## Chaos::TGeometryParticlesImp::ParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 253 · function

```
FParticleID Chaos::TGeometryParticlesImp::ParticleID(const int32 Idx) const
```

Возвращает результат индексирования MParticleIDs значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleIDs.

AST · строки 253–253

```
253 Возвращает MParticleIDs[Idx]
```

<a id="sym-1405862"></a>

## Chaos::TGeometryParticlesImp::ParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 254 · function

```
FParticleID & Chaos::TGeometryParticlesImp::ParticleID(const int32 Idx)
```

Возвращает результат индексирования MParticleIDs значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleIDs.

Границы Ctags · строки 254–254

```
254 Возвращает MParticleIDs[Idx]
```

<a id="sym-1405863"></a>

## Chaos::TGeometryParticlesImp::SetDynamicGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 258 · function

```
void Chaos::TGeometryParticlesImp::SetDynamicGeometry(const int32 Index,TUniquePtr<FImplicitObject> && InUnique)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 258–258

```
258 Вызывает check(false)
```

<a id="sym-1405864"></a>

## Chaos::TGeometryParticlesImp::SetSharedGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 261 · function

```
void Chaos::TGeometryParticlesImp::SetSharedGeometry(const int32 Index,TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> InShared)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 261–261

```
261 Вызывает check(false)
```

<a id="sym-1405865"></a>

## Chaos::TGeometryParticlesImp::RegisterArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 264 · function

```
void Chaos::TGeometryParticlesImp::RegisterArrays()
```

AST · строки 264–297

```
266 Вызывает TArrayCollection::AddArray(&MUniqueIdx)
267 Ветка препроцессора — #if CHAOS_DETERMINISTIC
268   Вызывает TArrayCollection::AddArray(&MParticleIDs)
270 Вызывает TArrayCollection::AddArray(&MHasCollision)
271 Вызывает TArrayCollection::AddArray(&MShapesArray)
272 Вызывает TArrayCollection::AddArray(&MLocalBounds)
273 Вызывает TArrayCollection::AddArray(&MCCDAxisThreshold)
274 Вызывает TArrayCollection::AddArray(&MWorldSpaceInflatedBounds)
275 Вызывает TArrayCollection::AddArray(&MHasBounds)
276 Вызывает TArrayCollection::AddArray(&MSpatialIdx)
277 Вызывает TArrayCollection::AddArray(&MSyncState)
278 Вызывает TArrayCollection::AddArray(&MWeakParticleHandle)
279 Вызывает TArrayCollection::AddArray(&MParticleConstraints)
280 Вызывает TArrayCollection::AddArray(&MParticleCollisions)
281 Вызывает TArrayCollection::AddArray(&MGraphNode)
282 Вызывает TArrayCollection::AddArray(&MResimType)
283 Вызывает TArrayCollection::AddArray(&MEnabledDuringResim)
284 Вызывает TArrayCollection::AddArray(&MLightWeightDisabled)
285 Вызывает TArrayCollection::AddArray(&MParticleListMask)
287 Ветка препроцессора — #if CHAOS_DEBUG_NAME
288   Вызывает TArrayCollection::AddArray(&MDebugName)
291 Если (IsRigidBodySim())
293   Вызывает TArrayCollection::AddArray(&MGeometryParticleHandle)
294   Вызывает TArrayCollection::AddArray(&MGeometryParticle)
295   Вызывает TArrayCollection::AddArray(&MPhysicsProxy)
```

<a id="sym-1405866"></a>

## Chaos::TGeometryParticlesImp::SetGeometryImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 299 · function

```
void Chaos::TGeometryParticlesImp::SetGeometryImpl(const int32 Index,const FImplicitObjectPtr & InGeometry)
```

AST · строки 299–323

```
303 Вызывает check(MParticleCollisions[Index].Num() == 0)
306 Вызывает TSimpleGeometryParticles<T, d>::SetGeometryImpl(Index, InGeometry)
308 Вызывает UpdateShapesArray(Index)
310 Записывает в MHasBounds[Index] значение (InGeometry && InGeometry->HasBoundingBox())
311 Если (MHasBounds[Index])
313   Записывает в MLocalBounds[Index] значение TAABB<T, d>(InGeometry->BoundingBox())
316   Вызывает UpdateCCDAxisThreshold(Index)
321   Вызывает UpdateWorldSpaceState(Index, TRigidTransform<FReal, 3>(GetX(Index), GetR(Index)), FVec3(0))
```

<a id="sym-1405867"></a>

## Chaos::TGeometryParticlesImp::UpdateCCDAxisThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 325 · function

```
void Chaos::TGeometryParticlesImp::UpdateCCDAxisThreshold(const int32 Index)
```

AST · строки 325–379

```
328 Если (!MHasBounds[Index] || MLocalBounds[Index].IsEmpty())
330   Записывает в MCCDAxisThreshold[Index] значение FVec3(0)
331   Завершает вызов без значения
334 Если (CVars::CCDAxisThresholdMode == 0)
337   Записывает в MCCDAxisThreshold[Index] значение MLocalBounds[Index].Extents()
339 Иначе
339   Если (CVars::CCDAxisThresholdMode == 1)
342     Записывает в MCCDAxisThreshold[Index] значение FVec3(MLocalBounds[Index].Extents().GetMin())
344   Иначе
347     Объявляет — FVec3 ThinnestBoundsPerAxis = MLocalBounds[Index].Extents();
348     Перебор — for (const TUniquePtr<FPerShapeData>& Shape : ShapesArray(Index))
353       Если (Shape->GetSimEnabled() && (CVars::bCCDAxisThresholdUsesProbeShapes || !Shape->GetIsProbe()))
355         Объявляет — const FImplicitObjectRef Geometry = Shape->GetGeometry();
356         Если (Geometry && Geometry->HasBoundingBox())
358           Объявляет — const TVector<T, d> ShapeExtents = Geometry->BoundingBox().Extents();
359           Объявляет — TVector<T, d>& CCDAxisThreshold = MCCDAxisThreshold[Index];
360           Цикл — for (int32 AxisIndex = 0; AxisIndex < d; ++AxisIndex)
362             Записывает в ThinnestBoundsPerAxis[AxisIndex] значение FMath::Min(ShapeExtents[AxisIndex], ThinnestBoundsPerAxis[AxisIndex])
368     Если (CVars::CCDAxisThresholdMode == 2)
371       Записывает в MCCDAxisThreshold[Index] значение ThinnestBoundsPerAxis
373     Иначе
373       Если (CVars::CCDAxisThresholdMode == 3)
376         Записывает в MCCDAxisThreshold[Index] значение FVec3(ThinnestBoundsPerAxis.GetMin())
```

<a id="sym-1405868"></a>

## Chaos::TGeometryParticlesImp::LocalBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 382 · function

```
const TAABB<T,d> & Chaos::TGeometryParticlesImp::LocalBounds(const int32 Index) const
```

Возвращает результат индексирования MLocalBounds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MLocalBounds.

Границы Ctags · строки 382–385

```
384 Возвращает MLocalBounds[Index]
```

<a id="sym-1405869"></a>

## Chaos::TGeometryParticlesImp::LocalBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 387 · function

```
TAABB<T,d> & Chaos::TGeometryParticlesImp::LocalBounds(const int32 Index)
```

Возвращает результат индексирования MLocalBounds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MLocalBounds.

Границы Ctags · строки 387–390

```
389 Возвращает MLocalBounds[Index]
```

<a id="sym-1405870"></a>

## Chaos::TGeometryParticlesImp::CCDAxisThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 392 · function

```
const TVector<T,d> & Chaos::TGeometryParticlesImp::CCDAxisThreshold(const int32 Index) const
```

Возвращает результат индексирования MCCDAxisThreshold значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MCCDAxisThreshold.

Границы Ctags · строки 392–395

```
394 Возвращает MCCDAxisThreshold[Index]
```

<a id="sym-1405871"></a>

## Chaos::TGeometryParticlesImp::HasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 397 · function

```
bool Chaos::TGeometryParticlesImp::HasBounds(const int32 Index) const
```

Возвращает результат индексирования MHasBounds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MHasBounds.

AST · строки 397–400

```
399 Возвращает MHasBounds[Index]
```

<a id="sym-1405872"></a>

## Chaos::TGeometryParticlesImp::HasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 402 · function

```
bool & Chaos::TGeometryParticlesImp::HasBounds(const int32 Index)
```

Возвращает результат индексирования MHasBounds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MHasBounds.

Границы Ctags · строки 402–405

```
404 Возвращает MHasBounds[Index]
```

<a id="sym-1405873"></a>

## Chaos::TGeometryParticlesImp::SpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 407 · function

```
FSpatialAccelerationIdx Chaos::TGeometryParticlesImp::SpatialIdx(const int32 Index) const
```

Возвращает результат индексирования MSpatialIdx значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSpatialIdx.

AST · строки 407–410

```
409 Возвращает MSpatialIdx[Index]
```

<a id="sym-1405874"></a>

## Chaos::TGeometryParticlesImp::SpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 412 · function

```
FSpatialAccelerationIdx & Chaos::TGeometryParticlesImp::SpatialIdx(const int32 Index)
```

Возвращает результат индексирования MSpatialIdx значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSpatialIdx.

Границы Ctags · строки 412–415

```
414 Возвращает MSpatialIdx[Index]
```

<a id="sym-1405875"></a>

## Chaos::TGeometryParticlesImp::DebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 418 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::TGeometryParticlesImp::DebugName(const int32 Index) const
```

Возвращает результат индексирования MDebugName значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MDebugName.

Границы Ctags · строки 418–421

```
420 Возвращает MDebugName[Index]
```

<a id="sym-1405876"></a>

## Chaos::TGeometryParticlesImp::DebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 423 · function

```
TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::TGeometryParticlesImp::DebugName(const int32 Index)
```

Возвращает результат индексирования MDebugName значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MDebugName.

Границы Ctags · строки 423–426

```
425 Возвращает MDebugName[Index]
```

<a id="sym-1405877"></a>

## Chaos::TGeometryParticlesImp::GetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 429 · function

```
const FString & Chaos::TGeometryParticlesImp::GetDebugName(const int32 Index) const
```

Границы Ctags · строки 429–438

```
431 Ветка препроцессора — #if CHAOS_DEBUG_NAME
432   Если (MDebugName[Index].IsValid())
434     Возвращает *(MDebugName[Index].Get())
437 Возвращает Private::EmptyParticleName
```

<a id="sym-1405878"></a>

## Chaos::TGeometryParticlesImp::WorldSpaceInflatedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 440 · function

```
const TAABB<T,d> & Chaos::TGeometryParticlesImp::WorldSpaceInflatedBounds(const int32 Index) const
```

Возвращает результат индексирования MWorldSpaceInflatedBounds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MWorldSpaceInflatedBounds.

Границы Ctags · строки 440–443

```
442 Возвращает MWorldSpaceInflatedBounds[Index]
```

<a id="sym-1405879"></a>

## Chaos::TGeometryParticlesImp::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 445 · function

```
void Chaos::TGeometryParticlesImp::UpdateWorldSpaceState(const int32 Index,const FRigidTransform3 & WorldTransform,const FVec3 & BoundsExpansion)
```

AST · строки 445–463

```
447 Объявляет — const FShapesArray& Shapes = ShapesArray(Index);
450 Объявляет — FAABB3 WorldBounds = (Shapes.Num() > 0) ? FAABB3::EmptyAABB() : FAABB3::ZeroAABB();
454 Перебор — for (const auto& Shape : Shapes)
456   Вызывает Shape->UpdateWorldSpaceState(WorldTransform)
457   Вызывает WorldBounds.GrowToInclude(Shape->GetWorldSpaceShapeBounds())
460 Записывает в MWorldSpaceInflatedBounds[Index] значение TAABB<T, d>(WorldBounds).ThickenSymmetrically(BoundsExpansion)
461 Вызывает ensureMsgf(MWorldSpaceInflatedBounds[Index].IsValid(), TEXT("Invalid world space inflated bounds. %s, BoundsExpansion(%s)"), *MWorldSpaceInflatedBounds[Index].ToString(), *BoundsExpansion.ToString())
```

<a id="sym-1405880"></a>

## Chaos::TGeometryParticlesImp::UpdateWorldSpaceStateSwept

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 465 · function

```
void Chaos::TGeometryParticlesImp::UpdateWorldSpaceStateSwept(const int32 Index,const FRigidTransform3 & WorldTransform,const FVec3 & BoundsExpansion,const FVec3 & DeltaX)
```

AST · строки 465–474

```
468 Вызывает UpdateWorldSpaceState(Index, WorldTransform, BoundsExpansion)
471 Вызывает MWorldSpaceInflatedBounds[Index].GrowByVector(DeltaX)
472 Вызывает ensureMsgf(MWorldSpaceInflatedBounds[Index].IsValid(), TEXT("Invalid world space inflated bounds. %s, BoundsExpansion(%s), DeltaX(%s)"), *MWorldSpaceInflatedBounds[Index].ToString(), *BoundsExpansion.ToString(), *DeltaX.ToString())
```

<a id="sym-1405881"></a>

## Chaos::TGeometryParticlesImp::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 477 · function

```
THandleType * Chaos::TGeometryParticlesImp::Handle(int32 Index) const
```

AST · строки 477–477

```
477 Возвращает const_cast<THandleType*>(MGeometryParticleHandle[Index].Get())
```

<a id="sym-1405882"></a>

## Chaos::TGeometryParticlesImp::SetHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 479 · prototype

```
void Chaos::TGeometryParticlesImp::SetHandle(int32 Index,FGeometryParticleHandle * Handle)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396512)

<a id="sym-1405883"></a>

## Chaos::TGeometryParticlesImp::GTGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 481 · function

```
FGeometryParticle * Chaos::TGeometryParticlesImp::GTGeometryParticle(const int32 Index) const
```

Возвращает результат индексирования MGeometryParticle значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MGeometryParticle.

AST · строки 481–481

```
481 Возвращает MGeometryParticle[Index]
```

<a id="sym-1405884"></a>

## Chaos::TGeometryParticlesImp::GTGeometryParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 482 · function

```
FGeometryParticle * & Chaos::TGeometryParticlesImp::GTGeometryParticle(const int32 Index)
```

Возвращает результат индексирования MGeometryParticle значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MGeometryParticle.

Границы Ctags · строки 482–482

```
482 Возвращает MGeometryParticle[Index]
```

<a id="sym-1405885"></a>

## Chaos::TGeometryParticlesImp::PhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 484 · function

```
const IPhysicsProxyBase * Chaos::TGeometryParticlesImp::PhysicsProxy(const int32 Index) const
```

Возвращает результат индексирования MPhysicsProxy значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MPhysicsProxy.

AST · строки 484–484

```
484 Возвращает MPhysicsProxy[Index]
```

<a id="sym-1405886"></a>

## Chaos::TGeometryParticlesImp::PhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 485 · function

```
IPhysicsProxyBase * Chaos::TGeometryParticlesImp::PhysicsProxy(const int32 Index)
```

Возвращает результат индексирования MPhysicsProxy значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MPhysicsProxy.

AST · строки 485–485

```
485 Возвращает MPhysicsProxy[Index]
```

<a id="sym-1405887"></a>

## Chaos::TGeometryParticlesImp::SetPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 486 · function

```
void Chaos::TGeometryParticlesImp::SetPhysicsProxy(const int32 Index,IPhysicsProxyBase * InPhysicsProxy)
```

AST · строки 486–489

```
488 Записывает в MPhysicsProxy[Index] значение InPhysicsProxy
```

<a id="sym-1405888"></a>

## Chaos::TGeometryParticlesImp::WeakParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 491 · function

```
FWeakParticleHandle & Chaos::TGeometryParticlesImp::WeakParticleHandle(const int32 Index)
```

Границы Ctags · строки 491–501

```
493 Объявляет — FWeakParticleHandle& WeakHandle = MWeakParticleHandle[Index];
494 Если (WeakHandle.IsInitialized())
496   Возвращает WeakHandle
499 Записывает в WeakHandle значение FWeakParticleHandle(Handle(Index))
500 Возвращает WeakHandle
```

<a id="sym-1405889"></a>

## Chaos::TGeometryParticlesImp::ParticleConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 506 · function

```
FConstraintHandleArray & Chaos::TGeometryParticlesImp::ParticleConstraints(const int32 Index)
```

Возвращает результат индексирования MParticleConstraints значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleConstraints.

Границы Ctags · строки 506–509

```
508 Возвращает MParticleConstraints[Index]
```

<a id="sym-1405890"></a>

## Chaos::TGeometryParticlesImp::AddConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 511 · function

```
void Chaos::TGeometryParticlesImp::AddConstraintHandle(const int32 & Index,FConstraintHandle * InConstraintHandle)
```

AST · строки 511–515

```
513 Вызывает CHAOS_ENSURE(!MParticleConstraints[Index].Contains(InConstraintHandle))
514 Вызывает MParticleConstraints[Index].Add(InConstraintHandle)
```

<a id="sym-1405891"></a>

## Chaos::TGeometryParticlesImp::RemoveConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 518 · function

```
void Chaos::TGeometryParticlesImp::RemoveConstraintHandle(const int32 & Index,FConstraintHandle * InConstraintHandle)
```

AST · строки 518–522

```
520 Вызывает MParticleConstraints[Index].RemoveSingleSwap(InConstraintHandle)
521 Вызывает CHAOS_ENSURE(!MParticleConstraints[Index].Contains(InConstraintHandle))
```

<a id="sym-1405892"></a>

## Chaos::TGeometryParticlesImp::ParticleCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 527 · function

```
FParticleCollisions & Chaos::TGeometryParticlesImp::ParticleCollisions(const int32 Index)
```

Возвращает результат индексирования MParticleCollisions значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleCollisions.

Границы Ctags · строки 527–530

```
529 Возвращает MParticleCollisions[Index]
```

<a id="sym-1405893"></a>

## Chaos::TGeometryParticlesImp::ConstraintGraphNode

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 532 · function

```
Private::FPBDIslandParticle * Chaos::TGeometryParticlesImp::ConstraintGraphNode(const int32 Index) const
```

Возвращает результат индексирования MGraphNode значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MGraphNode.

AST · строки 532–532

```
532 Возвращает MGraphNode[Index]
```

<a id="sym-1405894"></a>

## Chaos::TGeometryParticlesImp::ConstraintGraphNode

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 533 · function

```
Private::FPBDIslandParticle * & Chaos::TGeometryParticlesImp::ConstraintGraphNode(const int32 Index)
```

Возвращает результат индексирования MGraphNode значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MGraphNode.

Границы Ctags · строки 533–533

```
533 Возвращает MGraphNode[Index]
```

<a id="sym-1405895"></a>

## Chaos::TGeometryParticlesImp::ResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 535 · function

```
EResimType Chaos::TGeometryParticlesImp::ResimType(const int32 Index) const
```

Возвращает результат индексирования MResimType значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MResimType.

AST · строки 535–535

```
535 Возвращает MResimType[Index]
```

<a id="sym-1405896"></a>

## Chaos::TGeometryParticlesImp::ResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 536 · function

```
EResimType & Chaos::TGeometryParticlesImp::ResimType(const int32 Index)
```

Возвращает результат индексирования MResimType значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MResimType.

Границы Ctags · строки 536–536

```
536 Возвращает MResimType[Index]
```

<a id="sym-1405897"></a>

## Chaos::TGeometryParticlesImp::EnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 538 · function

```
bool Chaos::TGeometryParticlesImp::EnabledDuringResim(const int32 Index) const
```

Возвращает результат индексирования MEnabledDuringResim значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MEnabledDuringResim.

AST · строки 538–538

```
538 Возвращает MEnabledDuringResim[Index]
```

<a id="sym-1405898"></a>

## Chaos::TGeometryParticlesImp::EnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 539 · function

```
bool & Chaos::TGeometryParticlesImp::EnabledDuringResim(const int32 Index)
```

Возвращает результат индексирования MEnabledDuringResim значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MEnabledDuringResim.

Границы Ctags · строки 539–539

```
539 Возвращает MEnabledDuringResim[Index]
```

<a id="sym-1405899"></a>

## Chaos::TGeometryParticlesImp::LightWeightDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 541 · function

```
bool Chaos::TGeometryParticlesImp::LightWeightDisabled(const int32 Index) const
```

Возвращает результат индексирования MLightWeightDisabled значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MLightWeightDisabled.

AST · строки 541–541

```
541 Возвращает MLightWeightDisabled[Index]
```

<a id="sym-1405900"></a>

## Chaos::TGeometryParticlesImp::LightWeightDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 542 · function

```
bool & Chaos::TGeometryParticlesImp::LightWeightDisabled(const int32 Index)
```

Возвращает результат индексирования MLightWeightDisabled значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MLightWeightDisabled.

Границы Ctags · строки 542–542

```
542 Возвращает MLightWeightDisabled[Index]
```

<a id="sym-1405901"></a>

## Chaos::TGeometryParticlesImp::ListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 544 · function

```
EGeometryParticleListMask Chaos::TGeometryParticlesImp::ListMask(const int32 Index) const
```

Возвращает результат индексирования MParticleListMask значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleListMask.

AST · строки 544–544

```
544 Возвращает MParticleListMask[Index]
```

<a id="sym-1405902"></a>

## Chaos::TGeometryParticlesImp::ListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 545 · function

```
EGeometryParticleListMask & Chaos::TGeometryParticlesImp::ListMask(const int32 Index)
```

Возвращает результат индексирования MParticleListMask значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleListMask.

Границы Ctags · строки 545–545

```
545 Возвращает MParticleListMask[Index]
```

<a id="sym-1405903"></a>

## Chaos::TGeometryParticlesImp::ConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 548 · function

```
const int32 Chaos::TGeometryParticlesImp::ConstraintGraphIndex(const int32 Index) const
```

AST · строки 548–548

```
548 Возвращает INDEX_NONE
```

<a id="sym-1405904"></a>

## Chaos::TGeometryParticlesImp::ConstraintGraphIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 549 · function

```
int32 & Chaos::TGeometryParticlesImp::ConstraintGraphIndex(const int32 Index)
```

Границы Ctags · строки 549–549

```
549 Объявляет — static int32 Dummy = INDEX_NONE;
549 Возвращает Dummy
```

<a id="sym-1405905"></a>

## Chaos::TGeometryParticlesImp::ResetWeakParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 553 · function

```
void Chaos::TGeometryParticlesImp::ResetWeakParticleHandle(const int32 Index)
```

AST · строки 553–560

```
555 Объявляет — FWeakParticleHandle& WeakHandle = MWeakParticleHandle[Index];
556 Если (WeakHandle.IsInitialized())
558   Возвращает WeakHandle.ResetHandle()
```

<a id="sym-1405906"></a>

## Chaos::TGeometryParticlesImp::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 563 · function

```
FString Chaos::TGeometryParticlesImp::ToString(int32 index) const
```

AST · строки 563–567

```
565 Объявляет — FString BaseString = TParticles<T, d>::ToString(index);
566 Возвращает FString::Printf(TEXT("%s, MUniqueIdx:%d MR:%s, MGeometry:%s"), *BaseString, UniqueIdx(index).Idx, *GetR(index).ToString(), (GetGeometry(index) ? *(GetGeometry(index)->ToString()) : TEXT("none")))
```

<a id="sym-1405907"></a>

## Chaos::TGeometryParticlesImp::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 569 · function

```
void Chaos::TGeometryParticlesImp::Serialize(FChaosArchive & Ar)
```

AST · строки 569–628

```
571 Вызывает LLM_SCOPE(ELLMTag::ChaosParticles)
572 Вызывает TSimpleGeometryParticles<T, d>::Serialize(Ar)
574 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
575 Если (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::PerShapeData)
577   Операция — Ar << MShapesArray
580 Если (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::SerializeGTGeometryParticles)
582   Вызывает SerializeGeometryParticleHelper(Ar, this)
585 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
586 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::SerializeParticleBounds)
588   Вызывает TBox<FReal, 3>::SerializeAsAABBs(Ar, MLocalBounds)
589   Вызывает TBox<FReal, 3>::SerializeAsAABBs(Ar, MWorldSpaceInflatedBounds)
590   Операция — Ar << MHasBounds
592   Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::SerializeShapeWorldSpaceBounds)
594     Цикл — for (int32 Idx = 0; Idx < MShapesArray.Num(); ++Idx)
596       Вызывает UpdateWorldSpaceState(Idx, FRigidTransform3(GetX(Idx), GetR(Idx)), FVec3(0))
600 Иначе
603   Цикл — for (int32 Idx = 0; Idx < GetAllGeometry().Num(); ++Idx)
605     Записывает в MHasBounds[Idx] значение GetGeometry(Idx) && GetGeometry(Idx)->HasBoundingBox()
606     Если (MHasBounds[Idx])
608       Записывает в MLocalBounds[Idx] значение TAABB<T, d>(GetGeometry(Idx)->BoundingBox())
610       Вызывает UpdateWorldSpaceState(Idx, FRigidTransform3(GetX(Idx), GetR(Idx)), FVec3(0))
615 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::SpatialIdxSerialized)
617   Вызывает MSpatialIdx.AddZeroed(GetAllGeometry().Num())
619 Иначе
621   Операция — Ar << MSpatialIdx
624 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::SerializeHashResult)
```

<a id="sym-1405908"></a>

## Chaos::TGeometryParticlesImp::ParticleType

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 630 · function

```
EParticleType Chaos::TGeometryParticlesImp::ParticleType() const
```

AST · строки 630–630

```
630 Возвращает MParticleType
```

<a id="sym-1405909"></a>

## Chaos::TGeometryParticlesImp::GetContainerListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 632 · function

```
EGeometryParticleListMask Chaos::TGeometryParticlesImp::GetContainerListMask() const
```

AST · строки 632–632

```
632 Возвращает MContainerListMask
```

<a id="sym-1405910"></a>

## Chaos::TGeometryParticlesImp::SetContainerListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 633 · function

```
void Chaos::TGeometryParticlesImp::SetContainerListMask(const EGeometryParticleListMask InMask)
```

Выполняет присваивание MContainerListMask из InMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 633–633

```
633 Записывает в MContainerListMask значение InMask
```

<a id="sym-1405911"></a>

## Chaos::TGeometryParticlesImp::AllLocalBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 635 · function

```
TArray<TAABB<T,d>> & Chaos::TGeometryParticlesImp::AllLocalBounds()
```

Границы Ctags · строки 635–635

```
635 Возвращает MLocalBounds
```

<a id="sym-1405912"></a>

## Chaos::TGeometryParticlesImp::AllWorldSpaceInflatedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 636 · function

```
TArray<TAABB<T,d>> & Chaos::TGeometryParticlesImp::AllWorldSpaceInflatedBounds()
```

Границы Ctags · строки 636–636

```
636 Возвращает MWorldSpaceInflatedBounds
```

<a id="sym-1405913"></a>

## Chaos::TGeometryParticlesImp::AllHasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 637 · function

```
TArray<bool> & Chaos::TGeometryParticlesImp::AllHasBounds()
```

Границы Ctags · строки 637–637

```
637 Возвращает MHasBounds
```

<a id="sym-1405914"></a>

## Chaos::TGeometryParticlesImp::UpdateShapesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 665 · prototype

```
void Chaos::TGeometryParticlesImp::UpdateShapesArray(const int32 Index)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396511)

<a id="sym-1405915"></a>

## Chaos::TGeometryParticlesImp::SerializeGeometryParticleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 670 · prototype

```
void Chaos::TGeometryParticlesImp::SerializeGeometryParticleHelper(FChaosArchive & Ar,TGeometryParticlesImp<T,d,EGeometryParticlesSimType::RigidBodySim> * GeometryParticles)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396518)

<a id="sym-1405916"></a>

## Chaos::TGeometryParticlesImp::SerializeGeometryParticleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 672 · function

```
void Chaos::TGeometryParticlesImp::SerializeGeometryParticleHelper(FChaosArchive & Ar,TGeometryParticlesImp<T,d,EGeometryParticlesSimType::Other> * GeometryParticles)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает check(false)
```

<a id="sym-1405917"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 686 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TGeometryParticlesImp<T,d,SimType> & Particles)
```

Границы Ctags · строки 686–690

```
688 Вызывает Particles.Serialize(Ar)
689 Возвращает Ar
```

<a id="sym-1405918"></a>

## Chaos::TGeometryParticlesImp::Other::SetHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 693 · prototype

```
void Chaos::TGeometryParticlesImp::Other::SetHandle(int32 Index,TGeometryParticleHandle<FReal,3> * Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405919"></a>

## Chaos::TGeometryParticlesImp::Other::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticles.h, строка 696 · prototype

```
TGeometryParticlesImp<FReal,3,EGeometryParticlesSimType::Other> * Chaos::TGeometryParticlesImp::Other::SerializationFactory(FChaosArchive & Ar,TGeometryParticlesImp<FReal,3,EGeometryParticlesSimType::Other> * Particles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405920"></a>

## Chaos::FSyncState::FSyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 39 · function

```
Chaos::FSyncState::FSyncState()
```

AST · строки 39–43

```
40 Инициализирует — : State(ESyncState::InSync)
41 Пустое тело функции.
```

<a id="sym-1405921"></a>

## Chaos::FSpatialAccelerationIdx::FSpatialAccelerationIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 66 · function

```
Chaos::FSpatialAccelerationIdx::FSpatialAccelerationIdx()
```

AST · строки 66–66

```
66 Инициализирует — : Bucket(0), InnerIdx(0)
66 Пустое тело функции.
```

<a id="sym-1405922"></a>

## Chaos::FSpatialAccelerationIdx::FSpatialAccelerationIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 67 · function

```
Chaos::FSpatialAccelerationIdx::FSpatialAccelerationIdx(uint16 inBucket,uint16 inInnerIdx)
```

AST · строки 67–67

```
67 Инициализирует — : Bucket(inBucket), InnerIdx(inInnerIdx)
67 Пустое тело функции.
```

<a id="sym-1405923"></a>

## Chaos::FSpatialAccelerationIdx::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 69 · function

```
bool Chaos::FSpatialAccelerationIdx::operator ==(const FSpatialAccelerationIdx & Rhs) const
```

AST · строки 69–72

```
71 Возвращает ((const uint16&)*this) == ((const uint16&)Rhs)
```

<a id="sym-1405924"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 75 · function

```
uint32 Chaos::GetTypeHash(const FSpatialAccelerationIdx & Idx)
```

AST · строки 75–78

```
77 Возвращает ::GetTypeHash((const uint16&) Idx)
```

<a id="sym-1405925"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 80 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FSpatialAccelerationIdx & Idx)
```

Границы Ctags · строки 80–83

```
82 Возвращает Ar << (uint16&)Idx
```

<a id="sym-1405926"></a>

## Chaos::FUniqueIdx::FUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 89 · function

```
Chaos::FUniqueIdx::FUniqueIdx()
```

AST · строки 89–89

```
89 Инициализирует — : Idx(INDEX_NONE)
89 Пустое тело функции.
```

<a id="sym-1405927"></a>

## Chaos::FUniqueIdx::FUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 90 · function

```
Chaos::FUniqueIdx::FUniqueIdx(int32 InIdx)
```

AST · строки 90–90

```
90 Инициализирует — : Idx(InIdx)
90 Пустое тело функции.
```

<a id="sym-1405928"></a>

## Chaos::FUniqueIdx::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 92 · function

```
bool Chaos::FUniqueIdx::IsValid() const
```

Результат определяет оператор != для левого операнда Idx и правого операнда INDEX_NONE.

AST · строки 92–92

```
92 Возвращает Idx != INDEX_NONE
```

<a id="sym-1405929"></a>

## Chaos::FUniqueIdx::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 93 · function

```
bool Chaos::FUniqueIdx::operator <(const FUniqueIdx & Other) const
```

Результат определяет оператор < для левого операнда Idx и правого операнда Other.Idx.

AST · строки 93–93

```
93 Возвращает Idx < Other.Idx
```

<a id="sym-1405930"></a>

## Chaos::FUniqueIdx::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 94 · function

```
bool Chaos::FUniqueIdx::operator ==(const FUniqueIdx & Other) const
```

Результат определяет оператор == для левого операнда Idx и правого операнда Other.Idx.

AST · строки 94–94

```
94 Возвращает Idx == Other.Idx
```

<a id="sym-1405931"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 97 · function

```
uint32 Chaos::GetTypeHash(const FUniqueIdx & Unique)
```

AST · строки 97–100

```
99 Возвращает ::GetTypeHash(Unique.Idx)
```

<a id="sym-1405932"></a>

## Chaos::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryParticlesfwd.h, строка 150 · prototype

```
Chaos::ENUM_CLASS_FLAGS(EGeometryParticleListMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1405933"></a>

## Chaos::OverlapQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 34 · function

```
bool Chaos::OverlapQuery(const FImplicitObject & A,const FRigidTransform3 & ATM,const QueryGeometry & B,const FRigidTransform3 & BTM,const FReal Thickness=0,FMTDInfo * OutMTD=nullptr)
```

AST · строки 34–153

```
36 Объявляет — const EImplicitObjectType AType = A.GetType();
37 Объявляет — constexpr EImplicitObjectType BType = QueryGeometry::StaticType();
39 Если (AType == ImplicitObjectType::Transformed)
41   Объявляет — const TImplicitObjectTransformed<FReal, 3>& TransformedA = static_cast<const TImplicitObjectTransformed<FReal, 3>&>(A);
42   Объявляет — const FRigidTransform3 NewATM = TransformedA.GetTransform() * ATM;
43   Возвращает OverlapQuery(*TransformedA.GetTransformedObject(), NewATM, B, BTM, Thickness, OutMTD)
46 Объявляет — const FRigidTransform3 BToATM = BTM.GetRelativeTransform(ATM);
59 Если (A.IsConvex())
61   Объявляет — const FVec3 Offset = ATM.GetLocation() - BTM.GetLocation();
62   Если (OutMTD)
64     Возвращает Utilities::CastHelper(A, BToATM, [&](const auto& AConcrete, const auto& BToAFullTM) { FVec3 LocalA, LocalB, LocalNormal; int32 ClosestVertexIndexA, ClosestVertexIndexB; if(GJKPenetration<false, FReal>(AConcrete,B,BToAFullTM,OutMTD->Penetration, LocalA, LocalB, LocalNormal,ClosestVertexIndexA,ClosestVertexIndexB,Thickness,0.,Offset.SizeSquared() < 1e-4 ? FVec3(1,0,0) : Offset)) { OutMTD->Normal = ATM.TransformVectorNoScale(LocalNormal); OutMTD->Position = ATM.TransformPosition(LocalA); return true; } return false; })
78   Иначе
80     Возвращает Utilities::CastHelper(A, BToATM, [&](const auto& AConcrete, const auto& BToAFullTM) { return GJKIntersection<FReal>(AConcrete, B, BToAFullTM, Thickness, Offset.SizeSquared() < 1e-4 ? FVec3(1, 0, 0) : Offset); })
83 Иначе
85   Объявляет — bool bOverlap = false;
86   Выбор ветви — switch (AType)
88     Ветка ImplicitObjectType::HeightField
90       Объявляет — const FHeightField& AHeightField = static_cast<const FHeightField&>(A);
91       Записывает в bOverlap значение AHeightField.OverlapGeom(B, BToATM, Thickness, OutMTD)
92       Выходит из ближайшего цикла или switch — break;
94     Ветка ImplicitObjectType::TriangleMesh
96       Объявляет — const FTriangleMeshImplicitObject& ATriangleMesh = static_cast<const FTriangleMeshImplicitObject&>(A);
97       Записывает в bOverlap значение ATriangleMesh.OverlapGeom(B, BToATM, Thickness, OutMTD)
98       Выходит из ближайшего цикла или switch — break;
100     Ветка ImplicitObjectType::LevelSet
102       Объявляет — const FLevelSet& ALevelSet = static_cast<const FLevelSet&>(A);
103       Записывает в bOverlap значение ALevelSet.OverlapGeom(B, BToATM, Thickness, OutMTD)
104       Выходит из ближайшего цикла или switch — break;
106     Ветка ImplicitObjectType::Union
107     Ветка ImplicitObjectType::UnionClustered
109       Объявляет — const FImplicitObjectUnion& AUnion = static_cast<const FImplicitObjectUnion&>(A);
110       Объявляет — bool bHit = false;
111       Вызывает AUnion.ForEachObject( [&bHit, &ATM, &B, &BTM, Thickness, &OutMTD](const FImplicitObject& SubObject, const FRigidTransform3& SubTransform) { const FRigidTransform3 NewATM = SubTransform * ATM; if (OverlapQuery(SubObject, NewATM, B, BTM, Thickness, OutMTD)) { bHit = true; return true; } return false; } )
125       Возвращает bHit
127     Ветка default
129       Если (IsScaled(AType))
131         Объявляет — const auto& AScaled = TImplicitObjectScaled<FTriangleMeshImplicitObject>::AsScaledChecked(A);
132         Записывает в bOverlap значение AScaled.LowLevelOverlapGeom(B, BToATM, Thickness, OutMTD)
134       Иначе
134         Если (IsInstanced(AType))
136           Объявляет — const auto& AInstanced = TImplicitObjectInstanced<FTriangleMeshImplicitObject>::AsInstancedChecked(A);
137           Записывает в bOverlap значение AInstanced.LowLevelOverlapGeom(B, BToATM, Thickness, OutMTD)
139         Иначе
141           Вызывает check(false)
146   Если (OutMTD && bOverlap)
148     Записывает в OutMTD->Normal значение ATM.TransformVectorNoScale(OutMTD->Normal)
149     Записывает в OutMTD->Position значение ATM.TransformPosition(OutMTD->Position)
151   Возвращает bOverlap
```

<a id="sym-1405934"></a>

## Chaos::OverlapQuery::__anon8a571d5d0102

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 65 · function

```
Chaos::OverlapQuery::__anon8a571d5d0102(const auto& AConcrete, const auto& BToAFullTM)
```

Лямбда AST · строки 65–76

```
64 Захват лямбды — [&]
66 Объявляет — FVec3 LocalA, LocalB, LocalNormal;
67 Объявляет — int32 ClosestVertexIndexA, ClosestVertexIndexB;
68 Если (GJKPenetration<false, FReal>(AConcrete,B,BToAFullTM,OutMTD->Penetration, LocalA, LocalB, LocalNormal,ClosestVertexIndexA,ClosestVertexIndexB,Thickness,0.,Offset.SizeSquared() < 1e-4 ? FVec3(1,0,0) : Offset))
70   Записывает в OutMTD->Normal значение ATM.TransformVectorNoScale(LocalNormal)
71   Записывает в OutMTD->Position значение ATM.TransformPosition(LocalA)
72   Возвращает true
75 Возвращает false
```

<a id="sym-1405935"></a>

## Chaos::OverlapQuery::__anon8a571d5d0202

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 80 · function

```
Chaos::OverlapQuery::__anon8a571d5d0202(const auto& AConcrete, const auto& BToAFullTM)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [&]
80 Возвращает GJKIntersection<FReal>(AConcrete, B, BToAFullTM, Thickness, Offset.SizeSquared() < 1e-4 ? FVec3(1, 0, 0) : Offset)
```

<a id="sym-1405936"></a>

## Chaos::OverlapQuery::__anon8a571d5d0302

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 113 · function

```
Chaos::OverlapQuery::__anon8a571d5d0302(const FImplicitObject& SubObject, const FRigidTransform3& SubTransform)
```

Лямбда AST · строки 113–122

```
112 Захват лямбды — [&bHit, &ATM, &B, &BTM, Thickness, &OutMTD]
114 Объявляет — const FRigidTransform3 NewATM = SubTransform * ATM;
115 Если (OverlapQuery(SubObject, NewATM, B, BTM, Thickness, OutMTD))
117   Записывает в bHit значение true
118   Возвращает true
121 Возвращает false
```

<a id="sym-1405937"></a>

## Chaos::TransformSweepResultsToWorld

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 155 · prototype

```
UE_INTERNAL void Chaos::TransformSweepResultsToWorld(const bool bResult,const FReal Time,const bool bComputeMTD,const FImplicitObject & TestGeom,const FRigidTransform3 & TestGeomTM,const FVec3 & LocalDir,const FVec3 & LocalPosition,const FVec3 & LocalNormal,const int32 FaceIndex,FVec3 & OutWorldPosition,FVec3 & OutWorldNormal,FVec3 & OutWorldFaceNormal)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-1397.md#sym-1396523) · [строка 83](symbols-1397.md#sym-1396524) · [строка 109](symbols-1397.md#sym-1396526) · [строка 158](symbols-1397.md#sym-1396530)

<a id="sym-1405938"></a>

## Chaos::SweepSphereVsSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 156 · prototype

```
UE_INTERNAL bool Chaos::SweepSphereVsSphere(const FSphere & SweptSphere,const FRigidTransform3 & SweptSphereTM,const FSphere & TestSphere,const FRigidTransform3 & TestSphereTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405939"></a>

## Chaos::SweepSphereVsBox

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 157 · prototype

```
UE_INTERNAL bool Chaos::SweepSphereVsBox(const FSphere & SweptSphere,const FRigidTransform3 & SweptSphereTM,const TBox<FReal,3> & TestBox,const FRigidTransform3 & TestBoxTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405940"></a>

## Chaos::SweepSphereVsCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 158 · prototype

```
UE_INTERNAL bool Chaos::SweepSphereVsCapsule(const FSphere & SweptSphere,const FRigidTransform3 & SweptSphereTM,const FCapsule & TestCapsule,const FRigidTransform3 & TestCapsuleTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405941"></a>

## Chaos::SweepSphereVsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 159 · prototype

```
UE_INTERNAL bool Chaos::SweepSphereVsConvex(const FSphere & SweptSphere,const FRigidTransform3 & SweptSphereTM,const FImplicitObject & TestObject,const FRigidTransform3 & TestObjectTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405942"></a>

## Chaos::SweepBoxVsSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 160 · prototype

```
UE_INTERNAL bool Chaos::SweepBoxVsSphere(const TBox<FReal,3> & SweptBox,const FRigidTransform3 & SweptBoxTM,const FSphere & TestSphere,const FRigidTransform3 & TestSphereTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405943"></a>

## Chaos::SweepBoxVsCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 161 · prototype

```
UE_INTERNAL bool Chaos::SweepBoxVsCapsule(const TBox<FReal,3> & SweptBox,const FRigidTransform3 & SweptBoxTM,const FCapsule & TestCapsule,const FRigidTransform3 & TestCapsuleTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405944"></a>

## Chaos::SweepCapsuleVsSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 162 · prototype

```
UE_INTERNAL bool Chaos::SweepCapsuleVsSphere(const FCapsule & SweptCapsule,const FRigidTransform3 & SweptCapsuleTM,const FSphere & TestSphere,const FRigidTransform3 & TestSphereTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405945"></a>

## Chaos::SweepCapsuleVsBox

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 163 · prototype

```
UE_INTERNAL bool Chaos::SweepCapsuleVsBox(const FCapsule & SweptCapsule,const FRigidTransform3 & SweptCapsuleTM,const TBox<FReal,3> & TestBox,const FRigidTransform3 & TestBoxTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405946"></a>

## Chaos::SweepCapsuleVsCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 164 · prototype

```
UE_INTERNAL bool Chaos::SweepCapsuleVsCapsule(const FCapsule & SweptCapsule,const FRigidTransform3 & SweptCapsuleTM,const FCapsule & TestCapsule,const FRigidTransform3 & TestCapsuleTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405947"></a>

## Chaos::SweepCapsuleVsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 165 · prototype

```
UE_INTERNAL bool Chaos::SweepCapsuleVsConvex(const FCapsule & SweptCapsule,const FRigidTransform3 & SweptCapsuleTM,const FImplicitObject & TestObject,const FRigidTransform3 & TestObjectTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405948"></a>

## Chaos::TryRunSpecializedSweep

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 168 · function

```
UE_INTERNAL bool Chaos::TryRunSpecializedSweep(const FImplicitObject & SweptShape,const FRigidTransform3 & SweptShapeTM,const FImplicitObject & TestGeom,const FRigidTransform3 & TestGeomTM,const FVec3 & SweepDir,const FReal Length,const FReal Thickness,const bool bComputeMTD,bool & bOutResult,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal)
```

AST · строки 168–249

```
170 Объявляет — const EImplicitObjectType TestType = TestGeom.GetType();
171 Если (SweptType == ImplicitObjectType::Sphere)
173   Если (TestType == ImplicitObjectType::Sphere)
175     Объявляет — const FSphere& SweptSphere = SweptShape.GetObjectChecked<FSphere>();
176     Объявляет — const FSphere& TestSphere = TestGeom.GetObjectChecked<FSphere>();
177     Записывает в bOutResult значение SweepSphereVsSphere(SweptSphere, SweptShapeTM, TestSphere, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
178     Возвращает true
180   Иначе
180     Если (TestType == ImplicitObjectType::Box)
182       Объявляет — const FSphere& SweptSphere = SweptShape.GetObjectChecked<FSphere>();
183       Объявляет — const TBox<FReal, 3>& TestBox = TestGeom.GetObjectChecked<TBox<FReal, 3>>();
184       Записывает в bOutResult значение SweepSphereVsBox(SweptSphere, SweptShapeTM, TestBox, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
185       Возвращает true
187     Иначе
187       Если (TestType == ImplicitObjectType::Capsule)
189         Объявляет — const FSphere& SweptSphere = SweptShape.GetObjectChecked<FSphere>();
190         Объявляет — const FCapsule& TestCapsule = TestGeom.GetObjectChecked<FCapsule>();
191         Записывает в bOutResult значение SweepSphereVsCapsule(SweptSphere, SweptShapeTM, TestCapsule, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
192         Возвращает true
194       Иначе
194         Если (TestGeom.IsConvex())
196           Объявляет — const FSphere& SweptSphere = SweptShape.GetObjectChecked<FSphere>();
197           Записывает в bOutResult значение SweepSphereVsConvex(SweptSphere, SweptShapeTM, TestGeom, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
198           Возвращает true
201 Иначе
201   Если (SweptType == ImplicitObjectType::Box)
203     Если (TestType == ImplicitObjectType::Sphere)
205       Объявляет — const TBox<FReal, 3>& SweptBox = SweptShape.GetObjectChecked<TBox<FReal, 3>>();
206       Объявляет — const FSphere& TestSphere = TestGeom.GetObjectChecked<FSphere>();
207       Записывает в bOutResult значение SweepBoxVsSphere(SweptBox, SweptShapeTM, TestSphere, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
208       Возвращает true
210     Иначе
210       Если (TestType == ImplicitObjectType::Capsule)
212         Объявляет — const TBox<FReal, 3>& SweptBox = SweptShape.GetObjectChecked<TBox<FReal, 3>>();
213         Объявляет — const FCapsule& TestCapsule = TestGeom.GetObjectChecked<FCapsule>();
214         Записывает в bOutResult значение SweepBoxVsCapsule(SweptBox, SweptShapeTM, TestCapsule, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
215         Возвращает true
218   Иначе
218     Если (SweptType == ImplicitObjectType::Capsule)
220       Если (TestType == ImplicitObjectType::Sphere)
222         Объявляет — const FCapsule& SweptCapsule = SweptShape.GetObjectChecked<FCapsule>();
223         Объявляет — const FSphere& TestSphere = TestGeom.GetObjectChecked<FSphere>();
224         Записывает в bOutResult значение SweepCapsuleVsSphere(SweptCapsule, SweptShapeTM, TestSphere, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
225         Возвращает true
227       Иначе
227         Если (TestType == ImplicitObjectType::Box)
229           Объявляет — const FCapsule& SweptCapsule = SweptShape.GetObjectChecked<FCapsule>();
230           Объявляет — const TBox<FReal, 3>& TestBox = TestGeom.GetObjectChecked<TBox<FReal, 3>>();
231           Записывает в bOutResult значение SweepCapsuleVsBox(SweptCapsule, SweptShapeTM, TestBox, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
232           Возвращает true
234         Иначе
234           Если (TestType == ImplicitObjectType::Capsule)
236             Объявляет — const FCapsule& SweptCapsule = SweptShape.GetObjectChecked<FCapsule>();
237             Объявляет — const FCapsule& TestCapsule = TestGeom.GetObjectChecked<FCapsule>();
238             Записывает в bOutResult значение SweepCapsuleVsCapsule(SweptCapsule, SweptShapeTM, TestCapsule, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
239             Возвращает true
241           Иначе
241             Если (TestGeom.IsConvex())
243               Объявляет — const FCapsule& SweptCapsule = SweptShape.GetObjectChecked<FCapsule>();
244               Записывает в bOutResult значение SweepCapsuleVsConvex(SweptCapsule, SweptShapeTM, TestGeom, TestGeomTM, SweepDir, Length, Thickness, bComputeMTD, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal)
245               Возвращает true
248 Возвращает false
```

<a id="sym-1405949"></a>

## Chaos::SweepQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 252 · function

```
bool Chaos::SweepQuery(const FImplicitObject & A,const FRigidTransform3 & ATM,const SweptGeometry & B,const FRigidTransform3 & BTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness,const bool bComputeMTD)
```

AST с фрагментами · строки 252–422

```
254 Объявляет — const EImplicitObjectType AType = A.GetType();
255 Объявляет — constexpr EImplicitObjectType BType = SweptGeometry::StaticType();
257 Объявляет — bool bResult = false;
259 Если (AType == ImplicitObjectType::Transformed)
261   Объявляет — const TImplicitObjectTransformed<FReal, 3>& TransformedA = static_cast<const TImplicitObjectTransformed<FReal, 3>&>(A);
262   Объявляет — const FRigidTransform3 NewATM = TransformedA.GetTransform() * ATM;
263   Возвращает SweepQuery(*TransformedA.GetTransformedObject(), NewATM, B, BTM, Dir, Length, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal, Thickness, bComputeMTD)
266 Записывает в OutFaceIndex значение INDEX_NONE
267 Вложенное определение — PRAGMA_DISABLE_INTERNAL_WARNINGS
272 Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS FVec3 LocalPosition(-TNumericLimits<FReal>::Max());
275 Объявляет — FVec3 LocalNormal(0);
277 Объявляет — const FRigidTransform3 BToATM = BTM.GetRelativeTransformNoScale(ATM);
278 Вызывает ensure(FMath::IsNearlyEqual(Dir.SizeSquared(), (FReal)1, (FReal)UE_KINDA_SMALL_NUMBER))
279 Объявляет — const FVec3 LocalDir = ATM.InverseTransformVectorNoScale(Dir);
284 Объявляет — bool bSweepAsRaycast = BType == ImplicitObjectType::Sphere && !bComputeMTD && Length != 0 && (AType != ImplicitObjectType::Union && AType != ImplicitObjectType::UnionClustered);
285 Если (bSweepAsRaycast && IsScaled(AType))
287   Объявляет — const auto& Scaled = TImplicitObjectScaledGeneric<FReal, 3>::AsScaledChecked(A);
288   Объявляет — const FVec3& Scale = Scaled.GetScale();
289   Записывает в bSweepAsRaycast значение FMath::IsNearlyEqual(Scale[0], Scale[1]) && FMath::IsNearlyEqual(Scale[0], Scale[2])
292 Если (bSweepAsRaycast)
294   Объявляет — const FImplicitObject& BBase = B;
295   Объявляет — const FSphere& BSphere = BBase.GetObjectChecked<FSphere>();
296   Объявляет — const FVec3 Start = BToATM.TransformPositionNoScale(FVec3(BSphere.GetCenterf()));
297   Записывает в bResult значение A.Raycast(Start, LocalDir, Length, Thickness + BSphere.GetRadiusf(), OutTime, LocalPosition, LocalNormal, OutFaceIndex)
300 Иначе
300   Если (A.IsConvex())
302     Объявляет — auto IsValidConvex = [](const FImplicitObject& InObject) -> bool { //todo: move this out of here if (const auto Convex = TImplicitObjectScaled<FConvex>::AsScaled(InObject)) { return Convex->GetUnscaledObject()->NumVertices() > 0; } return true; };
314     Если (!ensureMsgf(IsValidConvex(A), TEXT("GJKRaycast - Convex A has no particles")) || !ensureMsgf(IsValidConvex(B), TEXT("GJKRaycast - Convex B has no particles")))
317       Возвращает false
320     Объявляет — const FVec3 Offset = ATM.GetLocation() - BTM.GetLocation();
321     Записывает в bResult значение Utilities::CastHelperNoUnwrap(A, BToATM, [&](const auto& ADowncast, const auto& BToAFullTM) { return GJKRaycast2(ADowncast, B, BToAFullTM, LocalDir, Length, OutTime, LocalPosition, LocalNormal, Thickness, bComputeMTD, Offset, Thickness); })
327     Если (AType == ImplicitObjectType::Convex)
331     Иначе
331       Если (AType == ImplicitObjectType::DEPRECATED_Scaled)
333         Вызывает ensure(false)
337   Иначе
339     Выбор ветви — switch (AType)
341       Ветка ImplicitObjectType::HeightField
343         Объявляет — const FHeightField& AHeightField = static_cast<const FHeightField&>(A);
344         Записывает в bResult значение AHeightField.SweepGeom(B, BToATM, LocalDir, Length, OutTime, LocalPosition, LocalNormal, OutFaceIndex, OutFaceNormal, Thickness, bComputeMTD)
345         Выходит из ближайшего цикла или switch — break;
347       Ветка ImplicitObjectType::TriangleMesh
349         Объявляет — const FTriangleMeshImplicitObject& ATriangleMesh = static_cast<const FTriangleMeshImplicitObject&>(A);
350         Записывает в bResult значение ATriangleMesh.SweepGeom(B, BToATM, LocalDir, Length, OutTime, LocalPosition, LocalNormal, OutFaceIndex, OutFaceNormal, Thickness, bComputeMTD)
351         Выходит из ближайшего цикла или switch — break;
353       Ветка ImplicitObjectType::LevelSet
355         Объявляет — const FLevelSet& ALevelSet = static_cast<const FLevelSet&>(A);
356         Записывает в bResult значение ALevelSet.SweepGeom(B, BToATM, LocalDir, Length, OutTime, LocalPosition, LocalNormal, OutFaceIndex, Thickness, bComputeMTD)
357         Выходит из ближайшего цикла или switch — break;
359       Ветка ImplicitObjectType::Union
360       Ветка ImplicitObjectType::UnionClustered
362         Объявляет — const FImplicitObjectUnion& AUnion = static_cast<const FImplicitObjectUnion&>(A);
364         Объявляет — bool bHit = false;
365         Записывает в OutTime значение TNumericLimits<FReal>::Max()
366         Вызывает AUnion.ForEachObject( [&bHit, &ATM, &B, &BTM, &Dir, Length, &OutTime, &OutPosition, &OutNormal, &OutFaceIndex, &OutFaceNormal, Thickness, bComputeMTD](const FImplicitObject& SubObject, const FRigidTransform3& SubTransform) { const FRigidTransform3 NewATM = SubTransform * ATM; FReal ObjectTime = 0.0; FVec3 ObjectPosition; FVec3 ObjectNormal; int32 ObjectFaceIndex; FVec3 ObjectFaceNormal; if (SweepQuery(SubObject, NewATM, B, BTM, Dir, Length, ObjectTime, ObjectPosition, ObjectNormal, ObjectFaceIndex, ObjectFaceNormal, Thickness, bComputeMTD)) { bHit = true; if (ObjectTime < OutTime) { OutTime = ObjectTime; OutPosition = ObjectPosition; OutNormal = ObjectNormal; OutFaceIndex = ObjectFaceIndex; OutFaceNormal = ObjectFaceNormal; } } return false; } )
394         Возвращает bHit
396       Ветка default
397         Если (IsScaled(AType))
399           Объявляет — const auto& AScaled = TImplicitObjectScaled<FTriangleMeshImplicitObject>::AsScaledChecked(A);
400           Записывает в bResult значение AScaled.LowLevelSweepGeom(B, BToATM, LocalDir, Length, OutTime, LocalPosition, LocalNormal, OutFaceIndex, OutFaceNormal, Thickness, bComputeMTD)
401           Выходит из ближайшего цикла или switch — break;
403         Иначе
403           Если (IsInstanced(AType))
405             Объявляет — const auto& Instanced = TImplicitObjectInstanced<FTriangleMeshImplicitObject>::AsInstancedChecked(A);
406             Записывает в bResult значение Instanced.LowLevelSweepGeom(B, BToATM, LocalDir, Length, OutTime, LocalPosition, LocalNormal, OutFaceIndex, OutFaceNormal, Thickness, bComputeMTD)
407             Выходит из ближайшего цикла или switch — break;
409           Иначе
411             Вызывает ensureMsgf(false, TEXT("Unsupported query type: %u"), (uint8)AType)
417 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS TransformSweepResultsToWorld(bResult, OutTime, bComputeMTD, A, ATM, LocalDir, LocalPosition, LocalNormal, OutFaceIndex, OutPosition, OutNormal, OutFaceNormal);
419 Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS return bResult;
```

<a id="sym-1405950"></a>

## Chaos::SweepQuery::__anon8a571d5d0402

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 303 · function

```
bool Chaos::SweepQuery::__anon8a571d5d0402(const FImplicitObject& InObject)
```

Лямбда AST · строки 303–311

```
302 Захват лямбды — []
305 Если (const auto Convex = TImplicitObjectScaled<FConvex>::AsScaled(InObject))
307   Возвращает Convex->GetUnscaledObject()->NumVertices() > 0
310 Возвращает true
```

<a id="sym-1405951"></a>

## Chaos::SweepQuery::__anon8a571d5d0502

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 323 · function

```
Chaos::SweepQuery::__anon8a571d5d0502(const auto& ADowncast, const auto& BToAFullTM)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [&]
324 Возвращает GJKRaycast2(ADowncast, B, BToAFullTM, LocalDir, Length, OutTime, LocalPosition, LocalNormal, Thickness, bComputeMTD, Offset, Thickness)
```

<a id="sym-1405952"></a>

## Chaos::SweepQuery::__anon8a571d5d0602

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 368 · function

```
Chaos::SweepQuery::__anon8a571d5d0602(const FImplicitObject& SubObject, const FRigidTransform3& SubTransform)
```

Лямбда AST · строки 368–391

```
367 Захват лямбды — [&bHit, &ATM, &B, &BTM, &Dir, Length, &OutTime, &OutPosition, &OutNormal, &OutFaceIndex, &OutFaceNormal, Thickness, bComputeMTD]
369 Объявляет — const FRigidTransform3 NewATM = SubTransform * ATM;
371 Объявляет — FReal ObjectTime = 0.0;
372 Объявляет — FVec3 ObjectPosition;
373 Объявляет — FVec3 ObjectNormal;
374 Объявляет — int32 ObjectFaceIndex;
375 Объявляет — FVec3 ObjectFaceNormal;
377 Если (SweepQuery(SubObject, NewATM, B, BTM, Dir, Length, ObjectTime, ObjectPosition, ObjectNormal, ObjectFaceIndex, ObjectFaceNormal, Thickness, bComputeMTD))
379   Записывает в bHit значение true
380   Если (ObjectTime < OutTime)
382     Записывает в OutTime значение ObjectTime
383     Записывает в OutPosition значение ObjectPosition
384     Записывает в OutNormal значение ObjectNormal
385     Записывает в OutFaceIndex значение ObjectFaceIndex
386     Записывает в OutFaceNormal значение ObjectFaceNormal
390 Возвращает false
```

<a id="sym-1405953"></a>

## Chaos::SweepQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 426 · function

```
bool Chaos::SweepQuery(const FImplicitObject & A,const FRigidTransform3 & ATM,const FImplicitObject & B,const FRigidTransform3 & BTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness,const bool bComputeMTD)
```

AST · строки 426–434

```
428 Возвращает Chaos::Utilities::CastHelper(B, BTM, [&A, &ATM, &Dir, &Length, &OutTime, &OutPosition, &OutNormal, &OutFaceIndex, &OutFaceNormal, &Thickness, &bComputeMTD] (const auto& BInner, const FTransform& BInnerTM) -> bool { return SweepQuery(A, ATM, BInner, BInnerTM, Dir, Length, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal, Thickness, bComputeMTD); })
```

<a id="sym-1405954"></a>

## Chaos::SweepQuery::__anon8a571d5d0702

Source/Runtime/Experimental/Chaos/Public/Chaos/GeometryQueries.h, строка 431 · function

```
bool Chaos::SweepQuery::__anon8a571d5d0702(const auto& BInner, const FTransform& BInnerTM)
```

Лямбда AST · строки 431–433

```
429 Захват лямбды — [&A, &ATM, &Dir, &Length, &OutTime, &OutPosition, &OutNormal, &OutFaceIndex, &OutFaceNormal, &Thickness, &bComputeMTD]
432 Возвращает SweepQuery(A, ATM, BInner, BInnerTM, Dir, Length, OutTime, OutPosition, OutNormal, OutFaceIndex, OutFaceNormal, Thickness, bComputeMTD)
```

<a id="sym-1405955"></a>

## Chaos::FGraphColoring::ComputeGraphColoringParticlesOrRange

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 22 · prototype

```
TArray<TArray<int32>> Chaos::FGraphColoring::ComputeGraphColoringParticlesOrRange(const TArray<TVector<int32,N>> & Graph,const DynamicParticlesType & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396540)

<a id="sym-1405956"></a>

## Chaos::FGraphColoring::ComputeGraphColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 25 · function

```
TArray<TArray<int32>> Chaos::FGraphColoring::ComputeGraphColoring(const TArray<TVector<int32,N>> & Graph,const TDynamicParticles<T,3> & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd)
```

Возвращает результат ComputeGraphColoringParticlesOrRange с аргументами Graph, InParticles, GraphParticlesStart, GraphParticlesEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает ComputeGraphColoringParticlesOrRange(Graph, InParticles, GraphParticlesStart, GraphParticlesEnd)
```

<a id="sym-1405957"></a>

## Chaos::FGraphColoring::ComputeGraphColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 30 · function

```
TArray<TArray<int32>> Chaos::FGraphColoring::ComputeGraphColoring(const TArray<TVector<int32,N>> & Graph,const TDynamicParticles<T,3> & InParticles)
```

AST · строки 30–33

```
32 Возвращает ComputeGraphColoringParticlesOrRange(Graph, InParticles, 0, InParticles.Size())
```

<a id="sym-1405958"></a>

## Chaos::FGraphColoring::ComputeGraphColoringAllDynamicParticlesOrRange

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 36 · function

```
TArray<TArray<int32>> Chaos::FGraphColoring::ComputeGraphColoringAllDynamicParticlesOrRange(const TArray<TVec4<int32>> & Graph,const DynamicParticlesType & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd)
```

AST · строки 36–39

```
38 Возвращает ComputeGraphColoringParticlesOrRange<DynamicParticlesType, 4, true>(Graph, InParticles, GraphParticlesStart, GraphParticlesEnd)
```

<a id="sym-1405959"></a>

## Chaos::FGraphColoring::ComputeGraphColoringAllDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 41 · function

```
TArray<TArray<int32>> Chaos::FGraphColoring::ComputeGraphColoringAllDynamic(const TArray<TVec4<int32>> & Graph,const Chaos::TDynamicParticles<T,3> & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd)
```

Возвращает результат ComputeGraphColoringAllDynamicParticlesOrRange с аргументами Graph, InParticles, GraphParticlesStart, GraphParticlesEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает ComputeGraphColoringAllDynamicParticlesOrRange(Graph, InParticles, GraphParticlesStart, GraphParticlesEnd)
```

<a id="sym-1405960"></a>

## Chaos::FGraphColoring::ComputeGraphColoringAllDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 46 · function

```
TArray<TArray<int32>> Chaos::FGraphColoring::ComputeGraphColoringAllDynamic(const TArray<TVec4<int32>> & Graph,const Chaos::TDynamicParticles<T,3> & InParticles)
```

AST · строки 46–49

```
48 Возвращает ComputeGraphColoringAllDynamicParticlesOrRange(Graph, InParticles, 0, InParticles.Size())
```

<a id="sym-1405961"></a>

## Chaos::ComputeGridBasedGraphSubColoringPointer

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 54 · function

```
void Chaos::ComputeGridBasedGraphSubColoringPointer(const TArray<TArray<int32>> & ElementsPerColor,const TMPMGrid<T> & Grid,const int32 GridSize,TArray<TArray<int32>> * & PreviousColoring,const TArray<TArray<int32>> & ConstraintsNodesSet,TArray<TArray<TArray<int32>>> & ElementsPerSubColors)
```

AST · строки 54–59

```
56 Объявляет — TUniquePtr<TArray<TArray<int32>>> PreviousColoringUniquePtr(PreviousColoring);
57 Вызывает ComputeGridBasedGraphSubColoringPointer(ElementsPerColor, Grid, GridSize, PreviousColoringUniquePtr, ConstraintsNodesSet, ElementsPerSubColors)
58 Записывает в PreviousColoring значение PreviousColoringUniquePtr.Release()
```

<a id="sym-1405962"></a>

## Chaos::ComputeGridBasedGraphSubColoringPointer

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 62 · prototype

```
void Chaos::ComputeGridBasedGraphSubColoringPointer(const TArray<TArray<int32>> & ElementsPerColor,const TMPMGrid<T> & Grid,const int32 GridSize,TUniquePtr<TArray<TArray<int32>>> & PreviousColoring,const TArray<TArray<int32>> & ConstraintsNodesSet,TArray<TArray<TArray<int32>>> & ElementsPerSubColors)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396541)

<a id="sym-1405963"></a>

## Chaos::ComputeWeakConstraintsColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 66 · prototype

```
void Chaos::ComputeWeakConstraintsColoring(const TArray<TArray<int32>> & Indices,const TArray<TArray<int32>> & SecondIndices,const Chaos::TDynamicParticles<T,3> & InParticles,TArray<TArray<int32>> & ConstraintsPerColor)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396543)

<a id="sym-1405964"></a>

## Chaos::ComputeWeakConstraintsColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 70 · prototype

```
void Chaos::ComputeWeakConstraintsColoring(const TArray<TArray<int32>> & Indices,const TArray<TArray<int32>> & SecondIndices,int32 NumParticles,TArray<TArray<int32>> & ConstraintsPerColor)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396545)

Комментарий исходника

```
Non-template overloads taking particle count directly (for use with FSolverParticlesRange)
Use this version if Indices and SecondIndices point to the same particles
```

<a id="sym-1405965"></a>

## Chaos::ComputeWeakConstraintsColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 72 · prototype

```
void Chaos::ComputeWeakConstraintsColoring(const TArray<TArray<int32>> & Indices,const TArray<TArray<int32>> & SecondIndices,int32 NumParticles,int32 NumSecondParticles,TArray<TArray<int32>> & ConstraintsPerColor)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396546)

Комментарий исходника

```
Use this version if Indices and SecondIndices point to different particles, correspondingly
```

<a id="sym-1405966"></a>

## Chaos::ComputeNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 75 · prototype

```
TArray<TArray<int32>> Chaos::ComputeNodalColoring(const TArray<TVec4<int32>> & Graph,const Chaos::TDynamicParticles<T,3> & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd,const TArray<TArray<int32>> & IncidentElements,const TArray<TArray<int32>> & IncidentElementsLocalIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396548)

<a id="sym-1405967"></a>

## Chaos::ComputeNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 78 · prototype

```
TArray<TArray<int32>> Chaos::ComputeNodalColoring(const TArray<TArray<int32>> & Graph,const Chaos::TDynamicParticles<T,3> & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd,const TArray<TArray<int32>> & IncidentElements,const TArray<TArray<int32>> & IncidentElementsLocalIndex,const Chaos::TPBDActiveView<ParticleType> * InParticleActiveView=nullptr,TArray<int32> * ParticleColorsOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405968"></a>

## Chaos::ComputeExtraNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 81 · prototype

```
void Chaos::ComputeExtraNodalColoring(const TArray<TArray<int32>> & Graph,const TArray<TArray<int32>> & ExtraGraph,const Chaos::TDynamicParticles<T,3> & InParticles,const TArray<TArray<int32>> & IncidentElements,const TArray<TArray<int32>> & ExtraIncidentElements,TArray<int32> & ParticleColors,TArray<TArray<int32>> & ParticlesPerColor)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396565)

<a id="sym-1405969"></a>

## Chaos::ComputeExtraNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 84 · prototype

```
void Chaos::ComputeExtraNodalColoring(const TArray<TArray<int32>> & StaticGraph,const TArray<TArray<int32>> & DynamicGraph,const TArray<TArray<int32>> & ExtraGraph,const Chaos::TDynamicParticles<T,3> & InParticles,const TArray<TArray<int32>> & StaticIncidentElements,const TArray<TArray<int32>> & DynamicIncidentElements,const TArray<TArray<int32>> & ExtraIncidentElements,TArray<int32> & ParticleColors,TArray<TArray<int32>> & ParticlesPerColor)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396560)

<a id="sym-1405970"></a>

## Chaos::ComputeNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 87 · prototype

```
TArray<TArray<int32>> Chaos::ComputeNodalColoring(const TArray<TVec4<int32>> & Graph,const Softs::FSolverParticlesRange & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd,const TArray<TArray<int32>> & IncidentElements,const TArray<TArray<int32>> & IncidentElementsLocalIndex)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396550)

Комментарий исходника

```
FSolverParticlesRange versions
```

<a id="sym-1405971"></a>

## Chaos::ComputeNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 90 · prototype

```
TArray<TArray<int32>> Chaos::ComputeNodalColoring(const TArray<TArray<int32>> & Graph,const Softs::FSolverParticlesRange & InParticles,const int32 GraphParticlesStart,const int32 GraphParticlesEnd,const TArray<TArray<int32>> & IncidentElements,const TArray<TArray<int32>> & IncidentElementsLocalIndex,const Chaos::TPBDActiveView<ParticleType> * InParticleActiveView=nullptr,TArray<int32> * ParticleColorsOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405972"></a>

## Chaos::ComputeExtraNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 92 · prototype

```
void Chaos::ComputeExtraNodalColoring(const TArray<TArray<int32>> & Graph,const TArray<TArray<int32>> & ExtraGraph,const Softs::FSolverParticlesRange & InParticles,const TArray<TArray<int32>> & IncidentElements,const TArray<TArray<int32>> & ExtraIncidentElements,TArray<int32> & ParticleColors,TArray<TArray<int32>> & ParticlesPerColor)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396567)

<a id="sym-1405973"></a>

## Chaos::ComputeExtraNodalColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/GraphColoring.h, строка 94 · prototype

```
void Chaos::ComputeExtraNodalColoring(const TArray<TArray<int32>> & StaticGraph,const TArray<TArray<int32>> & DynamicGraph,const TArray<TArray<int32>> & ExtraGraph,const Softs::FSolverParticlesRange & InParticles,const TArray<TArray<int32>> & StaticIncidentElements,const TArray<TArray<int32>> & DynamicIncidentElements,const TArray<TArray<int32>> & ExtraIncidentElements,TArray<int32> & ParticleColors,TArray<TArray<int32>> & ParticlesPerColor)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396562)

<a id="sym-1405974"></a>

## Chaos::FHeightField::FHeightField

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 41 · prototype

```
Chaos::FHeightField::FHeightField(TArray<FReal> && Height,TArray<uint8> && InMaterialIndices,int32 InNumRows,int32 InNumCols,const FVec3 & InScale)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396593)

<a id="sym-1405975"></a>

## Chaos::FHeightField::FHeightField

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 42 · prototype

```
Chaos::FHeightField::FHeightField(TArrayView<const uint16> InHeights,TArrayView<const uint8> InMaterialIndices,int32 InNumRows,int32 InNumCols,const FVec3 & InScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405976"></a>

## Chaos::FHeightField::FHeightField

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 43 · prototype

```
Chaos::FHeightField::FHeightField(const FHeightField & Other)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1405977"></a>

## Chaos::FHeightField::~FHeightField

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 48 · prototype

```
Chaos::FHeightField::~FHeightField()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1405978"></a>

## Chaos::FHeightField::EditHeights

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 51 · prototype

```
void Chaos::FHeightField::EditHeights(TArrayView<FReal> InHeights,int32 InBeginRow,int32 InBeginCol,int32 InNumRows,int32 InNumCols)
```

Комментарий исходника

```
Support for editing a subsection of the heightfield
```

<a id="sym-1405979"></a>

## Chaos::FHeightField::EditHeights

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 52 · prototype

```
void Chaos::FHeightField::EditHeights(TArrayView<const uint16> InHeights,int32 InBeginRow,int32 InBeginCol,int32 InNumRows,int32 InNumCols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1405980"></a>

## Chaos::FHeightField::GetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 53 · prototype

```
FReal Chaos::FHeightField::GetHeight(int32 InIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405981"></a>

## Chaos::FHeightField::GetPointScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 54 · prototype

```
FVec3 Chaos::FHeightField::GetPointScaled(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396603)

<a id="sym-1405982"></a>

## Chaos::FHeightField::GetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 55 · prototype

```
FReal Chaos::FHeightField::GetHeight(int32 InX,int32 InY) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405983"></a>

## Chaos::FHeightField::GetMaterialIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 56 · prototype

```
uint8 Chaos::FHeightField::GetMaterialIndex(int32 InIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405984"></a>

## Chaos::FHeightField::GetMaterialIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 57 · prototype

```
uint8 Chaos::FHeightField::GetMaterialIndex(int32 InX,int32 InY) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405985"></a>

## Chaos::FHeightField::IsHole

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 58 · prototype

```
bool Chaos::FHeightField::IsHole(int32 InIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405986"></a>

## Chaos::FHeightField::IsHole

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 59 · prototype

```
bool Chaos::FHeightField::IsHole(int32 InCellX,int32 InCellY) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405987"></a>

## Chaos::FHeightField::GetNormalAt

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 60 · prototype

```
FVec3 Chaos::FHeightField::GetNormalAt(const FVec2 & InGridLocationLocal) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405988"></a>

## Chaos::FHeightField::GetHeightAt

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 61 · prototype

```
FReal Chaos::FHeightField::GetHeightAt(const FVec2 & InGridLocationLocal) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405989"></a>

## Chaos::FHeightField::GetMaterialIndexAt

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 62 · prototype

```
uint8 Chaos::FHeightField::GetMaterialIndexAt(const FVec2 & InGridLocationLocal) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1405990"></a>

## Chaos::FHeightField::GetNumRows

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 64 · function

```
int32 Chaos::FHeightField::GetNumRows() const
```

AST · строки 64–64

```
64 Возвращает GeomData.NumRows
```

<a id="sym-1405991"></a>

## Chaos::FHeightField::GetNumCols

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 65 · function

```
int32 Chaos::FHeightField::GetNumCols() const
```

AST · строки 65–65

```
65 Возвращает GeomData.NumCols
```

<a id="sym-1405992"></a>

## Chaos::FHeightField::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 67 · prototype

```
FReal Chaos::FHeightField::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396679)

<a id="sym-1405993"></a>

## Chaos::FHeightField::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 69 · prototype

```
bool Chaos::FHeightField::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396626)

<a id="sym-1405994"></a>

## Chaos::FHeightField::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 70 · prototype

```
bool Chaos::FHeightField::Overlap(const FVec3 & Point,const FReal Thickness) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396630)

<a id="sym-1405995"></a>

## Chaos::FHeightField::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 72 · prototype

```
bool Chaos::FHeightField::OverlapGeom(const FSphere & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396645)

<a id="sym-1405996"></a>

## Chaos::FHeightField::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 73 · prototype

```
bool Chaos::FHeightField::OverlapGeom(const TBox<FReal,3> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396646)

<a id="sym-1405997"></a>

## Chaos::FHeightField::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 74 · prototype

```
bool Chaos::FHeightField::OverlapGeom(const FCapsule & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396647)

<a id="sym-1405998"></a>

## Chaos::FHeightField::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 75 · prototype

```
bool Chaos::FHeightField::OverlapGeom(const FConvex & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396648)

<a id="sym-1405999"></a>

## Chaos::FHeightField::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 76 · prototype

```
bool Chaos::FHeightField::OverlapGeom(const TImplicitObjectScaled<FSphere> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396649)

<a id="sym-1406000"></a>

## Chaos::FHeightField::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/HeightField.h, строка 77 · prototype

```
bool Chaos::FHeightField::OverlapGeom(const TImplicitObjectScaled<TBox<FReal,3>> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396650)

