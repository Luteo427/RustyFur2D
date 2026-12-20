# Записи 1319001–1320000

[По модулям](README.md) · [Предыдущий том](symbols-1319.md) · [Следующий том](symbols-1321.md)

<a id="sym-1319001"></a>

## FCharacterMovementComponentAsyncInput::ClearAccumulatedForces

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1609 · function

```
void FCharacterMovementComponentAsyncInput::ClearAccumulatedForces(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1609–1614

```
1611 Записывает в Output.PendingImpulseToApply значение FVector::ZeroVector
1612 Записывает в Output.PendingForceToApply значение FVector::ZeroVector
1613 Записывает в Output.PendingLaunchVelocity значение FVector::ZeroVector
```

<a id="sym-1319002"></a>

## FCharacterMovementComponentAsyncInput::SetMovementMode

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1616 · function

```
void FCharacterMovementComponentAsyncInput::SetMovementMode(EMovementMode NewMovementMode,FCharacterMovementComponentAsyncOutput & Output,uint8 NewCustomMode) const
```

AST · строки 1616–1659

```
1618 Если (NewMovementMode != MOVE_Custom)
1620   Записывает в NewCustomMode значение 0
1624 Если (NewMovementMode == MOVE_NavWalking)
1626   Вызывает ensure(false)
1634 Если (Output.MovementMode == NewMovementMode)
1637   Если ((NewMovementMode != MOVE_Custom) || (NewCustomMode == Output.CustomMovementMode))
1639     Завершает вызов без значения
1643 Объявляет — const EMovementMode PrevMovementMode = Output.MovementMode;
1644 Объявляет — const uint8 PrevCustomMode = Output.CustomMovementMode;
1646 Записывает в Output.MovementMode значение NewMovementMode
1647 Записывает в Output.CustomMovementMode значение NewCustomMode
1650 Если (!bHasValidData)
1652   Завершает вызов без значения
1656 Вызывает OnMovementModeChanged(PrevMovementMode, PrevCustomMode, Output)
```

<a id="sym-1319003"></a>

## FCharacterMovementComponentAsyncInput::OnMovementModeChanged

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1661 · function

```
void FCharacterMovementComponentAsyncInput::OnMovementModeChanged(EMovementMode PreviousMovementMode,uint8 PreviousCustomMode,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1661–1752

```
1663 Если (!bHasValidData)
1665   Завершает вызов без значения
1669 Если (Output.MovementMode == MOVE_NavWalking)
1671   Вызывает ensure(false)
1680 Иначе
1680   Если (PreviousMovementMode == MOVE_NavWalking)
1682     Вызывает ensure(false)
1698 Если (Output.MovementMode == MOVE_Walking)
1701   Записывает в Output.Velocity.Z значение 0.f
1702   Записывает в Output.bCrouchMaintainsBaseLocation значение true
1703   Записывает в Output.GroundMovementMode значение Output.MovementMode
1707   Вызывает FindFloor(UpdatedComponentInput->GetPosition(), Output.CurrentFloor, false, Output)
1708   Вызывает AdjustFloorHeight(Output)
1709   Вызывает SetBaseFromFloor(Output.CurrentFloor, Output)
1711 Иначе
1713   Вызывает Output.CurrentFloor.Clear()
1714   Записывает в Output.bCrouchMaintainsBaseLocation значение false
1716   Если (Output.MovementMode == MOVE_Falling)
1724   Записывает в Output.NewMovementBase значение nullptr
1725   Записывает в Output.NewMovementBaseOwner значение nullptr
1728   Если (Output.MovementMode == MOVE_None)
1730     Вызывает ensure(false)
1739 Если (Output.MovementMode == MOVE_Falling && PreviousMovementMode != MOVE_Falling)
1749 Вызывает CharacterInput->OnMovementModeChanged(PreviousMovementMode, *this, Output, PreviousCustomMode)
```

<a id="sym-1319004"></a>

## FCharacterMovementComponentAsyncInput::FindFloor

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1754 · function

```
void FCharacterMovementComponentAsyncInput::FindFloor(const FVector & CapsuleLocation,FFindFloorResult & OutFloorResult,bool bCanUseCachedLocation,FCharacterMovementComponentAsyncOutput & Output,const FHitResult * DownwardSweepResult) const
```

AST · строки 1754–1864

```
1759 Если (!bHasValidData || !UpdatedComponentInput->bIsQueryCollisionEnabled)
1761   Вызывает OutFloorResult.Clear()
1762   Завершает вызов без значения
1770 Объявляет — const float MaxFloorDist = UCharacterMovementComponent::MAX_FLOOR_DIST;
1771 Объявляет — const float MinFloorDist = UCharacterMovementComponent::MIN_FLOOR_DIST;
1772 Объявляет — const float HeightCheckAdjust = (IsMovingOnGround(Output) ? MaxFloorDist + UE_KINDA_SMALL_NUMBER : -MaxFloorDist);
1774 Объявляет — float FloorSweepTraceDist = FMath::Max(MaxFloorDist, MaxStepHeight + HeightCheckAdjust);
1775 Объявляет — float FloorLineTraceDist = FloorSweepTraceDist;
1776 Объявляет — bool bNeedToValidateFloor = true;
1779 Если (FloorLineTraceDist > 0.f || FloorSweepTraceDist > 0.f)
1783   Если (bAlwaysCheckFloor || !bCanUseCachedLocation || Output.bForceNextFloorCheck || Output.bJustTeleported)
1785     Записывает в Output.bForceNextFloorCheck значение false
1787     Вызывает ComputeFloorDist(CapsuleLocation, FloorLineTraceDist, FloorSweepTraceDist, OutFloorResult, Output.ScaledCapsuleRadius, Output, DownwardSweepResult)
1789   Иначе
1792     Объявляет — UPrimitiveComponent* MovementBase = Output.NewMovementBase;
1795     Если (MovementBase != NULL)
1799       Вызывает MovementBaseAsyncData.Validate(Output)
1801       Вызывает ensure(false)
1810     Ветка препроцессора — #if (0)//!bForceNextFloorCheck && !IsActorBasePendingKill && MovementBase)
1813       Записывает в OutFloorResult значение Output.CurrentFloor
1814       Записывает в bNeedToValidateFloor значение false
1816       Ветка препроцессора — #else
1818         Записывает в Output.bForceNextFloorCheck значение false
1819         Вызывает ComputeFloorDist(CapsuleLocation, FloorLineTraceDist, FloorSweepTraceDist, OutFloorResult, Output.ScaledCapsuleRadius, Output, DownwardSweepResult)
1828 Если (bNeedToValidateFloor && OutFloorResult.bBlockingHit && !OutFloorResult.bLineTrace)
1830   Объявляет — const bool bCheckRadius = true;
1831   Если (ShouldComputePerchResult(OutFloorResult.HitResult, Output, bCheckRadius))
1833     Объявляет — float MaxPerchFloorDist = FMath::Max(MaxFloorDist, MaxStepHeight + HeightCheckAdjust);
1834     Если (IsMovingOnGround(Output))
1836       Обновляет MaxPerchFloorDist операцией += с FMath::Max(0.f, PerchAdditionalHeight)
1839     Объявляет — FFindFloorResult PerchFloorResult;
1840     Если (ComputePerchResult(GetValidPerchRadius(Output), OutFloorResult.HitResult, MaxPerchFloorDist, PerchFloorResult, Output))
1843       Объявляет — const float AvgFloorDist = (MinFloorDist + MaxFloorDist) * 0.5f;
1844       Объявляет — const float MoveUpDist = (AvgFloorDist - OutFloorResult.FloorDist);
1845       Если (MoveUpDist + PerchFloorResult.FloorDist >= MaxPerchFloorDist)
1847         Записывает в OutFloorResult.FloorDist значение AvgFloorDist
1851       Если (!OutFloorResult.bWalkableFloor)
1854         Вызывает OutFloorResult.SetFromLineTrace(PerchFloorResult.HitResult, OutFloorResult.FloorDist, FMath::Max(OutFloorResult.FloorDist, MinFloorDist), true)
1857     Иначе
1860       Записывает в OutFloorResult.bWalkableFloor значение false
```

<a id="sym-1319005"></a>

## FCharacterMovementComponentAsyncInput::ComputeFloorDist

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1866 · function

```
void FCharacterMovementComponentAsyncInput::ComputeFloorDist(const FVector & CapsuleLocation,float LineDistance,float SweepDistance,FFindFloorResult & OutFloorResult,float SweepRadius,FCharacterMovementComponentAsyncOutput & Output,const FHitResult * DownwardSweepResult) const
```

AST · строки 1866–2006

```
1869 Вызывает OutFloorResult.Clear()
1871 Объявляет — float PawnRadius = Output.ScaledCapsuleRadius;
1872 Объявляет — float PawnHalfHeight = Output.ScaledCapsuleHalfHeight;
1875 Объявляет — bool bSkipSweep = false;
1876 Если (DownwardSweepResult != NULL && DownwardSweepResult->IsValidBlockingHit())
1879   Если ((DownwardSweepResult->TraceStart.Z > DownwardSweepResult->TraceEnd.Z) && (DownwardSweepResult->TraceStart - DownwardSweepResult->TraceEnd).SizeSquared2D() <= UE_KINDA_SMALL_NUMBER)
1883     Если (IsWithinEdgeTolerance(DownwardSweepResult->Location, DownwardSweepResult->ImpactPoint, PawnRadius))
1886       Записывает в bSkipSweep значение true
1888       Объявляет — const bool bIsWalkable = IsWalkable(*DownwardSweepResult);
1889       Объявляет — const float FloorDist = (CapsuleLocation.Z - DownwardSweepResult->Location.Z);
1890       Вызывает OutFloorResult.SetFromSweep(*DownwardSweepResult, FloorDist, bIsWalkable)
1892       Если (bIsWalkable)
1895         Завершает вызов без значения
1902 Если (SweepDistance < LineDistance)
1904   Вызывает ensure(SweepDistance >= LineDistance)
1905   Завершает вызов без значения
1908 Объявляет — bool bBlockingHit = false;
1914 Если (!bSkipSweep && SweepDistance > 0.f && SweepRadius > 0.f)
1918   Объявляет — const float ShrinkScale = 0.9f;
1919   Объявляет — const float ShrinkScaleOverlap = 0.1f;
1920   Объявляет — float ShrinkHeight = (PawnHalfHeight - PawnRadius) * (1.f - ShrinkScale);
1921   Объявляет — float TraceDist = SweepDistance + ShrinkHeight;
1922   Объявляет — FCollisionShape CapsuleShape = FCollisionShape::MakeCapsule(SweepRadius, PawnHalfHeight - ShrinkHeight);
1924   Объявляет — FHitResult Hit(1.f);
1925   Записывает в bBlockingHit значение FloorSweepTest(Hit, CapsuleLocation, CapsuleLocation + FVector(0.f, 0.f, -TraceDist), CollisionChannel, CapsuleShape, QueryParams, CollisionResponseParams, Output)
1927   Если (bBlockingHit)
1931     Если (Hit.bStartPenetrating || !IsWithinEdgeTolerance(CapsuleLocation, Hit.ImpactPoint, CapsuleShape.Capsule.Radius))
1935       Записывает в CapsuleShape.Capsule.Radius значение FMath::Max(0.f, CapsuleShape.Capsule.Radius - UCharacterMovementComponent::SWEEP_EDGE_REJECT_DISTANCE - UE_KINDA_SMALL_NUMBER)
1936       Если (!CapsuleShape.IsNearlyZero())
1938         Записывает в ShrinkHeight значение (PawnHalfHeight - PawnRadius) * (1.f - ShrinkScaleOverlap)
1939         Записывает в TraceDist значение SweepDistance + ShrinkHeight
1940         Записывает в CapsuleShape.Capsule.HalfHeight значение FMath::Max(PawnHalfHeight - ShrinkHeight, CapsuleShape.Capsule.Radius)
1941         Вызывает Hit.Reset(1.f, false)
1943         Записывает в bBlockingHit значение FloorSweepTest(Hit, CapsuleLocation, CapsuleLocation + FVector(0.f, 0.f, -TraceDist), CollisionChannel, CapsuleShape, QueryParams, CollisionResponseParams, Output)
1949     Объявляет — const float MaxPenetrationAdjust = FMath::Max(UCharacterMovementComponent::MAX_FLOOR_DIST, PawnRadius);
1950     Объявляет — const float SweepResult = FMath::Max(-MaxPenetrationAdjust, Hit.Time * TraceDist - ShrinkHeight);
1952     Вызывает OutFloorResult.SetFromSweep(Hit, SweepResult, false)
1953     Если (Hit.IsValidBlockingHit() && IsWalkable(Hit))
1955       Если (SweepResult <= SweepDistance)
1958         Записывает в OutFloorResult.bWalkableFloor значение true
1959         Завершает вызов без значения
1967 Если (!OutFloorResult.bBlockingHit && !OutFloorResult.HitResult.bStartPenetrating)
1969   Записывает в OutFloorResult.FloorDist значение SweepDistance
1970   Завершает вызов без значения
1974 Если (LineDistance > 0.f)
1976   Объявляет — const float ShrinkHeight = PawnHalfHeight;
1977   Объявляет — const FVector LineTraceStart = CapsuleLocation;
1978   Объявляет — const float TraceDist = LineDistance + ShrinkHeight;
1979   Объявляет — const FVector Down = FVector(0.f, 0.f, -TraceDist);
1982   Объявляет — FHitResult Hit(1.f);
1983   Записывает в bBlockingHit значение World->LineTraceSingleByChannel(Hit, LineTraceStart, LineTraceStart + Down, CollisionChannel, QueryParams, CollisionResponseParams)
1985   Если (bBlockingHit)
1987     Если (Hit.Time > 0.f)
1991       Объявляет — const float MaxPenetrationAdjust = FMath::Max(UCharacterMovementComponent::MAX_FLOOR_DIST, PawnRadius);
1992       Объявляет — const float LineResult = FMath::Max(-MaxPenetrationAdjust, Hit.Time * TraceDist - ShrinkHeight);
1994       Записывает в OutFloorResult.bBlockingHit значение true
1995       Если (LineResult <= LineDistance && IsWalkable(Hit))
1997         Вызывает OutFloorResult.SetFromLineTrace(Hit, OutFloorResult.FloorDist, LineResult, true)
1998         Завершает вызов без значения
2005 Записывает в OutFloorResult.bWalkableFloor значение false
```

<a id="sym-1319006"></a>

## FCharacterMovementComponentAsyncInput::FloorSweepTest

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2008 · function

```
bool FCharacterMovementComponentAsyncInput::FloorSweepTest(FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2008–2035

```
2010 Объявляет — bool bBlockingHit = false;
2012 Если (!bUseFlatBaseForFloorChecks)
2014   Записывает в bBlockingHit значение World->SweepSingleByChannel(OutHit, Start, End, FQuat::Identity, TraceChannel, CollisionShape, Params, ResponseParam)
2016 Иначе
2019   Объявляет — const float CapsuleRadius = CollisionShape.GetCapsuleRadius();
2020   Объявляет — const float CapsuleHeight = CollisionShape.GetCapsuleHalfHeight();
2021   Объявляет — const FCollisionShape BoxShape = FCollisionShape::MakeBox(FVector(CapsuleRadius * 0.707f, CapsuleRadius * 0.707f, CapsuleHeight));
2024   Записывает в bBlockingHit значение World->SweepSingleByChannel(OutHit, Start, End, FQuat(FVector(0.f, 0.f, -1.f), UE_PI * 0.25f), TraceChannel, BoxShape, Params, ResponseParam)
2026   Если (!bBlockingHit)
2029     Вызывает OutHit.Reset(1.f, false)
2030     Записывает в bBlockingHit значение World->SweepSingleByChannel(OutHit, Start, End, FQuat::Identity, TraceChannel, BoxShape, Params, ResponseParam)
2034 Возвращает bBlockingHit
```

<a id="sym-1319007"></a>

## FCharacterMovementComponentAsyncInput::IsWithinEdgeTolerance

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2037 · function

```
bool FCharacterMovementComponentAsyncInput::IsWithinEdgeTolerance(const FVector & CapsuleLocation,const FVector & TestImpactPoint,const float CapsuleRadius) const
```

AST · строки 2037–2042

```
2039 Объявляет — const float DistFromCenterSq = (TestImpactPoint - CapsuleLocation).SizeSquared2D();
2040 Объявляет — const float ReducedRadiusSq = FMath::Square(FMath::Max(UCharacterMovementComponent::SWEEP_EDGE_REJECT_DISTANCE + UE_KINDA_SMALL_NUMBER, CapsuleRadius - UCharacterMovementComponent::SWEEP_EDGE_REJECT_DISTANCE));
2041 Возвращает DistFromCenterSq < ReducedRadiusSq
```

<a id="sym-1319008"></a>

## FCharacterMovementComponentAsyncInput::IsWalkable

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2044 · function

```
bool FCharacterMovementComponentAsyncInput::IsWalkable(const FHitResult & Hit) const
```

AST · строки 2044–2080

```
2048 Если (!Hit.IsValidBlockingHit())
2051   Возвращает false
2055 Если (Hit.ImpactNormal.Z < UE_KINDA_SMALL_NUMBER)
2057   Возвращает false
2061 Объявляет — float TestWalkableZ = WalkableFloorZ;
2074 Если (Hit.ImpactNormal.Z < TestWalkableZ)
2076   Возвращает false
2079 Возвращает true
```

<a id="sym-1319009"></a>

## FCharacterMovementComponentAsyncInput::UpdateCharacterStateAfterMovement

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2082 · function

```
void FCharacterMovementComponentAsyncInput::UpdateCharacterStateAfterMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2082–2094

```
2085 Если (CharacterInput->LocalRole != ROLE_SimulatedProxy)
2088   Если (Output.bIsCrouched && !CanCrouchInCurrentState(Output))
```

<a id="sym-1319010"></a>

## FCharacterMovementComponentAsyncInput::GetSimulationTimeStep

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2096 · function

```
float FCharacterMovementComponentAsyncInput::GetSimulationTimeStep(float RemainingTime,int32 Iterations) const
```

AST · строки 2096–2121

```
2098 Объявляет — static uint32 s_WarningCount = 0;
2099 Если (RemainingTime > MaxSimulationTimeStep)
2101   Если (Iterations < MaxSimulationIterations)
2104     Записывает в RemainingTime значение FMath::Min(MaxSimulationTimeStep, RemainingTime * 0.5f)
2106   Иначе
2120 Возвращает FMath::Max(UCharacterMovementComponent::MIN_TICK_TIME, RemainingTime)
```

<a id="sym-1319011"></a>

## FCharacterMovementComponentAsyncInput::CalcVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2123 · function

```
void FCharacterMovementComponentAsyncInput::CalcVelocity(float DeltaTime,float Friction,bool bFluid,float BrakingDeceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2123–2225

```
2126 Если (!bHasValidData || RootMotion.bHasAnimRootMotion || DeltaTime < UCharacterMovementComponent::MIN_TICK_TIME || (/*CharacterOwner && */CharacterInput->LocalRole == ROLE_SimulatedProxy && !bWasSimulatingRootMotion))
2129   Завершает вызов без значения
2132 Записывает в Friction значение FMath::Max(0.f, Friction)
2133 Объявляет — const float MaxAccel = MaxAcceleration;
2134 Объявляет — float MaxSpeed = GetMaxSpeed(Output);
2137 Объявляет — bool bZeroRequestedAcceleration = true;
2138 Объявляет — FVector RequestedAcceleration = FVector::ZeroVector;
2139 Объявляет — float RequestedSpeed = 0.0f;
2141 Если (ApplyRequestedMove(DeltaTime, MaxAccel, MaxSpeed, Friction, BrakingDeceleration, RequestedAcceleration, RequestedSpeed, Output))
2143   Записывает в bZeroRequestedAcceleration значение false
2146 Объявляет — FVector& Acceleration = Output.Acceleration;
2147 Объявляет — FVector& Velocity = Output.Velocity;
2149 Если (bForceMaxAccel)
2153   Если (Acceleration.SizeSquared() > UE_SMALL_NUMBER)
2155     Записывает в Acceleration значение Acceleration.GetSafeNormal() * MaxAccel
2157   Иначе
2159     Записывает в Acceleration значение MaxAccel * (Velocity.SizeSquared() < UE_SMALL_NUMBER ? UpdatedComponentInput->GetForwardVector() : Velocity.GetSafeNormal())
2162   Записывает в Output.AnalogInputModifier значение 1.f
2169 Объявляет — const float MaxInputSpeed = FMath::Max(MaxSpeed * Output.AnalogInputModifier, GetMinAnalogSpeed(Output));
2170 Записывает в MaxSpeed значение FMath::Max(RequestedSpeed, MaxInputSpeed)
2173 Объявляет — const bool bZeroAcceleration = Acceleration.IsZero();
2174 Объявляет — const bool bVelocityOverMax = IsExceedingMaxSpeed(MaxSpeed, Output);
2177 Если ((bZeroAcceleration && bZeroRequestedAcceleration) || bVelocityOverMax)
2179   Объявляет — const FVector OldVelocity = Velocity;
2181   Объявляет — const float ActualBrakingFriction = (bUseSeparateBrakingFriction ? BrakingFriction : Friction);
2182   Вызывает ApplyVelocityBraking(DeltaTime, ActualBrakingFriction, BrakingDeceleration, Output)
2185   Если (bVelocityOverMax && Velocity.SizeSquared() < FMath::Square(MaxSpeed) && FVector::DotProduct(Acceleration, OldVelocity) > 0.0f)
2187     Записывает в Velocity значение OldVelocity.GetSafeNormal() * MaxSpeed
2190 Иначе
2190   Если (!bZeroAcceleration)
2193     Объявляет — const FVector AccelDir = Acceleration.GetSafeNormal();
2194     Объявляет — const float VelSize = Velocity.Size();
2195     Записывает в Velocity значение Velocity - (Velocity - AccelDir * VelSize) * FMath::Min(DeltaTime * Friction, 1.f)
2199 Если (bFluid)
2201   Записывает в Velocity значение Velocity * (1.f - FMath::Min(Friction * DeltaTime, 1.f))
2205 Если (!bZeroAcceleration)
2207   Объявляет — const float NewMaxInputSpeed = IsExceedingMaxSpeed(MaxInputSpeed, Output) ? Velocity.Size() : MaxInputSpeed;
2208   Обновляет Velocity операцией += с Acceleration * DeltaTime
2209   Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxInputSpeed)
2213 Если (!bZeroRequestedAcceleration)
2215   Объявляет — const float NewMaxRequestedSpeed = IsExceedingMaxSpeed(RequestedSpeed, Output) ? Velocity.Size() : RequestedSpeed;
2216   Обновляет Velocity операцией += с RequestedAcceleration * DeltaTime
2217   Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxRequestedSpeed)
```

<a id="sym-1319012"></a>

## FCharacterMovementComponentAsyncInput::ApplyRequestedMove

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2227 · function

```
bool FCharacterMovementComponentAsyncInput::ApplyRequestedMove(float DeltaTime,float MaxAccel,float MaxSpeed,float Friction,float BrakingDeceleration,FVector & OutAcceleration,float & OutRequestedSpeed,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2227–2272

```
2229 Если (Output.bHasRequestedVelocity)
2231   Объявляет — const float RequestedSpeedSquared = Output.RequestedVelocity.SizeSquared();
2232   Если (RequestedSpeedSquared < UE_KINDA_SMALL_NUMBER)
2234     Возвращает false
2238   Объявляет — float RequestedSpeed = FMath::Sqrt(RequestedSpeedSquared);
2239   Объявляет — const FVector RequestedMoveDir = Output.RequestedVelocity / RequestedSpeed;
2240   Записывает в RequestedSpeed значение (Output.bRequestedMoveWithMaxSpeed ? MaxSpeed : FMath::Min(MaxSpeed, RequestedSpeed))
2243   Объявляет — const FVector MoveVelocity = RequestedMoveDir * RequestedSpeed;
2246   Объявляет — FVector NewAcceleration = FVector::ZeroVector;
2247   Объявляет — const float CurrentSpeedSq = Output.Velocity.SizeSquared();
2248   Если (ShouldComputeAccelerationToReachRequestedVelocity(RequestedSpeed, Output))
2251     Объявляет — const float VelSize = FMath::Sqrt(CurrentSpeedSq);
2252     Записывает в Output.Velocity значение Output.Velocity - (Output.Velocity - RequestedMoveDir * VelSize) * FMath::Min(DeltaTime * Friction, 1.f)
2255     Записывает в NewAcceleration значение ((MoveVelocity - Output.Velocity) / DeltaTime)
2256     Записывает в NewAcceleration значение NewAcceleration.GetClampedToMaxSize(MaxAccel)
2258   Иначе
2262     Записывает в Output.Velocity значение MoveVelocity
2266   Записывает в OutRequestedSpeed значение RequestedSpeed
2267   Записывает в OutAcceleration значение NewAcceleration
2268   Возвращает true
2271 Возвращает false
```

<a id="sym-1319013"></a>

## FCharacterMovementComponentAsyncInput::ShouldComputeAccelerationToReachRequestedVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2274 · function

```
bool FCharacterMovementComponentAsyncInput::ShouldComputeAccelerationToReachRequestedVelocity(const float RequestedSpeed,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2274–2278

```
2277 Возвращает bRequestedMoveUseAcceleration && Output.Velocity.SizeSquared() < FMath::Square(RequestedSpeed * 1.01f)
```

<a id="sym-1319014"></a>

## FCharacterMovementComponentAsyncInput::GetMinAnalogSpeed

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2280 · function

```
float FCharacterMovementComponentAsyncInput::GetMinAnalogSpeed(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2280–2291

```
2282 Выбор ветви — switch (Output.MovementMode)
2284   Ветка MOVE_Walking
2285   Ветка MOVE_NavWalking
2286   Ветка MOVE_Falling
2287     Возвращает MinAnalogWalkSpeed
2288   Ветка default
2289     Возвращает 0.f
```

<a id="sym-1319015"></a>

## FCharacterMovementComponentAsyncInput::GetMaxBrakingDeceleration

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2293 · function

```
float FCharacterMovementComponentAsyncInput::GetMaxBrakingDeceleration(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2293–2312

```
2295 Выбор ветви — switch (Output.MovementMode)
2297   Ветка MOVE_Walking
2298   Ветка MOVE_NavWalking
2299     Возвращает BrakingDecelerationWalking
2300   Ветка MOVE_Falling
2301     Возвращает BrakingDecelerationFalling
2302   Ветка MOVE_Swimming
2303     Возвращает BrakingDecelerationSwimming
2304   Ветка MOVE_Flying
2305     Возвращает BrakingDecelerationFlying
2306   Ветка MOVE_Custom
2307     Возвращает 0.f
2308   Ветка MOVE_None
2309   Ветка default
2310     Возвращает 0.f
```

<a id="sym-1319016"></a>

## FCharacterMovementComponentAsyncInput::ApplyVelocityBraking

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2314 · function

```
void FCharacterMovementComponentAsyncInput::ApplyVelocityBraking(float DeltaTime,float Friction,float BrakingDeceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2314–2366

```
2316 Объявляет — FVector& Velocity = Output.Velocity;
2318 Если (Velocity.IsZero() || !bHasValidData || RootMotion.bHasAnimRootMotion || DeltaTime < UCharacterMovementComponent::MIN_TICK_TIME)
2320   Завершает вызов без значения
2323 Объявляет — const float FrictionFactor = FMath::Max(0.f, BrakingFrictionFactor);
2324 Записывает в Friction значение FMath::Max(0.f, Friction * FrictionFactor)
2325 Записывает в BrakingDeceleration значение FMath::Max(0.f, BrakingDeceleration)
2326 Объявляет — const bool bZeroFriction = (Friction == 0.f);
2327 Объявляет — const bool bZeroBraking = (BrakingDeceleration == 0.f);
2329 Если (bZeroFriction && bZeroBraking)
2331   Завершает вызов без значения
2334 Объявляет — const FVector OldVel = Velocity;
2338 Объявляет — float RemainingTime = DeltaTime;
2339 Объявляет — const float MaxTimeStep = FMath::Clamp(BrakingSubStepTime, 1.0f / 75.0f, 1.0f / 20.0f);
2342 Объявляет — const FVector RevAccel = (bZeroBraking ? FVector::ZeroVector : (-BrakingDeceleration * Velocity.GetSafeNormal()));
2343 Цикл с условием — while (RemainingTime >= UCharacterMovementComponent::MIN_TICK_TIME)
2346   Объявляет — const float dt = ((RemainingTime > MaxTimeStep && !bZeroFriction) ? FMath::Min(MaxTimeStep, RemainingTime * 0.5f) : RemainingTime);
2347   Обновляет RemainingTime операцией -= с dt
2350   Записывает в Velocity значение Velocity + ((-Friction) * Velocity + RevAccel) * dt
2353   Если ((Velocity | OldVel) <= 0.f)
2355     Записывает в Velocity значение FVector::ZeroVector
2356     Завершает вызов без значения
2361 Объявляет — const float VSizeSq = Velocity.SizeSquared();
2362 Если (VSizeSq <= UE_KINDA_SMALL_NUMBER || (!bZeroBraking && VSizeSq <= FMath::Square(UCharacterMovementComponent::BRAKE_TO_STOP_VELOCITY)))
2364   Записывает в Velocity значение FVector::ZeroVector
```

<a id="sym-1319017"></a>

## FCharacterMovementComponentAsyncInput::GetPenetrationAdjustment

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2368 · function

```
FVector FCharacterMovementComponentAsyncInput::GetPenetrationAdjustment(FHitResult & HitResult) const
```

AST · строки 2368–2386

```
2370 Объявляет — FVector Result = MoveComponent_GetPenetrationAdjustment(HitResult);
2374 Объявляет — const bool bIsProxy = (CharacterInput->LocalRole == ROLE_SimulatedProxy);
2375 Объявляет — float MaxDistance = bIsProxy ? MaxDepenetrationWithGeometryAsProxy : MaxDepenetrationWithGeometry;
2376 Объявляет — const AActor* HitActor = HitResult.GetActor();
2377 Если (Cast<APawn>(HitActor))
2379   Записывает в MaxDistance значение bIsProxy ? MaxDepenetrationWithPawnAsProxy : MaxDepenetrationWithPawn
2382 Записывает в Result значение Result.GetClampedToMaxSize(MaxDistance)
2385 Возвращает Result
```

<a id="sym-1319018"></a>

## FCharacterMovementComponentAsyncInput::ResolvePenetration

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2388 · function

```
bool FCharacterMovementComponentAsyncInput::ResolvePenetration(const FVector & ProposedAdjustment,const FHitResult & Hit,const FQuat & NewRotation,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2388–2488

```
2392 Объявляет — const FVector Adjustment = ConstrainDirectionToPlane(ProposedAdjustment);
2393 Если (!Adjustment.IsZero() && UpdatedComponentInput->UpdatedComponent)
2421   Объявляет — bool bEncroached = World->OverlapBlockingTestByChannel(Hit.TraceStart + Adjustment, NewRotation, CollisionChannel, UpdatedComponentInput->CollisionShape, UpdatedComponentInput->MoveComponentQueryParams, UpdatedComponentInput->MoveComponentCollisionResponseParams);
2423   Если (!bEncroached)
2426     Вызывает MoveUpdatedComponent(Adjustment, NewRotation, false, Output, nullptr, ETeleportType::TeleportPhysics)
2432     Записывает в Output.bJustTeleported значение true
2433     Возвращает true
2435   Иначе
2438     Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(Output.MoveComponentFlags, EMoveComponentFlags(Output.MoveComponentFlags & (~MOVECOMP_NeverIgnoreBlockingOverlaps)));
2441     Объявляет — FHitResult SweepOutHit(1.f);
2442     Объявляет — bool bMoved = MoveUpdatedComponent(Adjustment, NewRotation, true, Output, &SweepOutHit, ETeleportType::TeleportPhysics);
2446     Если (!bMoved && SweepOutHit.bStartPenetrating)
2449       Объявляет — const FVector SecondMTD = GetPenetrationAdjustment(SweepOutHit);
2450       Объявляет — const FVector CombinedMTD = Adjustment + SecondMTD;
2451       Если (SecondMTD != Adjustment && !CombinedMTD.IsZero())
2453         Записывает в bMoved значение MoveUpdatedComponent(CombinedMTD, NewRotation, true, Output, nullptr, ETeleportType::TeleportPhysics)
2459     Если (!bMoved)
2462       Объявляет — const FVector MoveDelta = ConstrainDirectionToPlane(Hit.TraceEnd - Hit.TraceStart);
2463       Если (!MoveDelta.IsZero())
2465         Записывает в bMoved значение MoveUpdatedComponent(Adjustment + MoveDelta, NewRotation, true, Output, nullptr, ETeleportType::TeleportPhysics)
2471         Если (!bMoved && FVector::DotProduct(MoveDelta, Adjustment) > 0.f)
2473           Записывает в bMoved значение MoveUpdatedComponent(MoveDelta, NewRotation, true, Output, nullptr, ETeleportType::TeleportPhysics)
2481     Обновляет Output.bJustTeleported операцией |= с bMoved
2483     Возвращает bMoved
2487 Возвращает false
```

<a id="sym-1319019"></a>

## FCharacterMovementComponentAsyncInput::MoveComponent_GetPenetrationAdjustment

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2490 · function

```
FVector FCharacterMovementComponentAsyncInput::MoveComponent_GetPenetrationAdjustment(FHitResult & Hit) const
```

AST · строки 2490–2504

```
2492 Если (!Hit.bStartPenetrating)
2494   Возвращает FVector::ZeroVector
2497 Объявляет — FVector Result;
2498 Объявляет — const float PullBackDistance = FMath::Abs(MovementComponentCVars::PenetrationPullbackDistance);
2499 Объявляет — const float PenetrationDepth = (Hit.PenetrationDepth > 0.f ? Hit.PenetrationDepth : 0.125f);
2501 Записывает в Result значение Hit.Normal * (PenetrationDepth + PullBackDistance)
2503 Возвращает ConstrainDirectionToPlane(Result)
```

<a id="sym-1319020"></a>

## FCharacterMovementComponentAsyncInput::MoveComponent_SlideAlongSurface

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2506 · function

```
float FCharacterMovementComponentAsyncInput::MoveComponent_SlideAlongSurface(const FVector & Delta,float Time,const FVector & Normal,FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output,bool bHandleImpact) const
```

AST · строки 2506–2556

```
2508 Если (!Hit.bBlockingHit)
2510   Возвращает 0.f
2513 Объявляет — float PercentTimeApplied = 0.f;
2514 Объявляет — const FVector OldHitNormal = Normal;
2516 Объявляет — FVector SlideDelta = ComputeSlideVector(Delta, Time, Normal, Hit, Output);
2518 Если ((SlideDelta | Delta) > 0.f)
2520   Объявляет — const FQuat Rotation = UpdatedComponentInput->GetRotation();
2521   Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit, Output)
2523   Объявляет — const float FirstHitPercent = Hit.Time;
2524   Записывает в PercentTimeApplied значение FirstHitPercent
2525   Если (Hit.IsValidBlockingHit())
2528     Если (bHandleImpact)
2530       Вызывает HandleImpact(Hit, Output, FirstHitPercent * Time, SlideDelta)
2534     Вызывает TwoWallAdjust(SlideDelta, Hit, OldHitNormal, Output)
2537     Если (!SlideDelta.IsNearlyZero(1e-3f) && (SlideDelta | Delta) > 0.f)
2540       Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit, Output)
2541       Объявляет — const float SecondHitPercent = Hit.Time * (1.f - FirstHitPercent);
2542       Обновляет PercentTimeApplied операцией += с SecondHitPercent
2545       Если (bHandleImpact && Hit.bBlockingHit)
2547         Вызывает HandleImpact(Hit, Output, SecondHitPercent * Time, SlideDelta)
2552   Возвращает FMath::Clamp(PercentTimeApplied, 0.f, 1.f)
2555 Возвращает 0.f
```

<a id="sym-1319021"></a>

## FCharacterMovementComponentAsyncInput::MoveComponent_ComputeSlideVector

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2558 · function

```
FVector FCharacterMovementComponentAsyncInput::MoveComponent_ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2558–2569

```
2560 Если (!bConstrainToPlane)
2562   Возвращает FVector::VectorPlaneProject(Delta, Normal) * Time
2564 Иначе
2566   Объявляет — const FVector ProjectedNormal = ConstrainNormalToPlane(Normal);
2567   Возвращает FVector::VectorPlaneProject(Delta, ProjectedNormal) * Time
```

<a id="sym-1319022"></a>

## FUpdatedComponentAsyncInput::MoveComponent

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2571 · function

```
bool FUpdatedComponentAsyncInput::MoveComponent(const FVector & Delta,const FQuat & NewRotationQuat,bool bSweep,FHitResult * OutHit,EMoveComponentFlags MoveFlags,ETeleportType Teleport,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 2571–2902

```
2574 Объявляет — const FVector TraceStart = GetPosition();
2575 Объявляет — const FVector TraceEnd = TraceStart + Delta;
2576 Объявляет — float DeltaSizeSq = (TraceEnd - TraceStart).SizeSquared();
2577 Объявляет — const FQuat InitialRotationQuat = GetRotation();
2580 Объявляет — const float MinMovementDistSq = (bSweep ? FMath::Square(4.f * UE_KINDA_SMALL_NUMBER) : 0.f);
2581 Если (DeltaSizeSq <= MinMovementDistSq)
2584   Если (NewRotationQuat.Equals(InitialRotationQuat, SCENECOMPONENT_QUAT_TOLERANCE))
2587     Если (OutHit)
2589       Вызывает OutHit->Init(TraceStart, TraceEnd)
2591     Возвращает true
2593   Записывает в DeltaSizeSq значение 0.f
2596 Объявляет — const bool bSkipPhysicsMove = ((MoveFlags & MOVECOMP_SkipPhysicsMove) != MOVECOMP_NoFlags);
2599 Объявляет — FHitResult BlockingHit(NoInit);
2600 Записывает в BlockingHit.bBlockingHit значение false
2601 Записывает в BlockingHit.Time значение 1.f
2602 Объявляет — bool bFilledHitResult = false;
2603 Объявляет — bool bMoved = false;
2604 Объявляет — bool bIncludesOverlapsAtEnd = false;
2605 Объявляет — bool bRotationOnly = false;
2606 Объявляет — TInlineOverlapInfoArray PendingOverlaps;
2609 Если (!bSweep)
2615   Вызывает SetPosition(TraceEnd)
2616   Вызывает SetRotation(NewRotationQuat)
2617   Записывает в bRotationOnly значение (DeltaSizeSq == 0)
2618   Записывает в bIncludesOverlapsAtEnd значение bRotationOnly && (AreSymmetricRotations(InitialRotationQuat, NewRotationQuat, Input.UpdatedComponentInput->Scale)) && bIsQueryCollisionEnabled
2620 Иначе
2622   Объявляет — TArray<FHitResult> Hits;
2623   Объявляет — FVector NewLocation = TraceStart;
2626   Если (bIsQueryCollisionEnabled && (DeltaSizeSq > 0.f))
2647     Объявляет — bool const bHadBlockingHit = Input.World->ComponentSweepMulti(Hits, UpdatedComponent, TraceStart, TraceEnd, InitialRotationQuat, MoveComponentQueryParams);
2659     Если (Hits.Num() > 0)
2661       Объявляет — const float DeltaSize = FMath::Sqrt(DeltaSizeSq);
2662       Цикл — for (int32 HitIdx = 0; HitIdx < Hits.Num(); HitIdx++)
2664         Вызывает FUpdatedComponentAsyncInput::PullBackHit(Hits[HitIdx], TraceStart, TraceEnd, DeltaSize)
2670     Объявляет — int32 FirstNonInitialOverlapIdx = INDEX_NONE;
2671     Если (bHadBlockingHit || (bGatherOverlaps))
2673       Объявляет — int32 BlockingHitIndex = INDEX_NONE;
2674       Объявляет — float BlockingHitNormalDotDelta = UE_BIG_NUMBER;
2675       Цикл — for (int32 HitIdx = 0; HitIdx < Hits.Num(); HitIdx++)
2677         Объявляет — const FHitResult& TestHit = Hits[HitIdx];
2679         Если (TestHit.bBlockingHit)
2683           Если (!FUpdatedComponentAsyncInput::ShouldIgnoreHitResult(Input.World, TestHit, Delta, nullptr/*Actor*/, MoveFlags))
2685             Если (TestHit.bStartPenetrating)
2688               Объявляет — const float NormalDotDelta = (TestHit.ImpactNormal | Delta);
2689               Если (NormalDotDelta < BlockingHitNormalDotDelta)
2691                 Записывает в BlockingHitNormalDotDelta значение NormalDotDelta
2692                 Записывает в BlockingHitIndex значение HitIdx
2695             Иначе
2695               Если (BlockingHitIndex == INDEX_NONE)
2699                 Записывает в BlockingHitIndex значение HitIdx
2700                 Выходит из ближайшего цикла или switch — break;
2704         Иначе
2704           Если (bGatherOverlaps)
2706             Объявляет — UPrimitiveComponent* OverlapComponent = TestHit.Component.Get();
2709             Если (OverlapComponent /*&& (OverlapComponent->GetGenerateOverlapEvents() || bForceGatherOverlaps)*/)
2711               Если (!FUpdatedComponentAsyncInput::ShouldIgnoreOverlapResult(Input.World, nullptr/*Actor*/, *UpdatedComponent, TestHit.GetActor(), *OverlapComponent /*bCheckOverlapFlags=!bForceGatherOverlaps*/))
2714                 Если (BlockingHitIndex >= 0 && TestHit.Time > Hits[BlockingHitIndex].Time)
2716                   Выходит из ближайшего цикла или switch — break;
2719                 Если (FirstNonInitialOverlapIdx == INDEX_NONE && TestHit.Time > 0.f)
2722                   Записывает в FirstNonInitialOverlapIdx значение PendingOverlaps.Num()
2726                 Вызывает Output.UpdatedComponentOutput.AddUniqueSpeculativeOverlap(FOverlapInfo(TestHit))
2733       Если (BlockingHitIndex >= 0)
2735         Записывает в BlockingHit значение Hits[BlockingHitIndex]
2736         Записывает в bFilledHitResult значение true
2741     Если (!BlockingHit.bBlockingHit)
2743       Записывает в NewLocation значение TraceEnd
2745     Иначе
2747       Вызывает check(bFilledHitResult)
2748       Записывает в NewLocation значение TraceStart + (BlockingHit.Time * (TraceEnd - TraceStart))
2751       Объявляет — const FVector ToNewLocation = (NewLocation - TraceStart);
2752       Если (ToNewLocation.SizeSquared() <= MinMovementDistSq)
2755         Записывает в NewLocation значение TraceStart
2756         Записывает в BlockingHit.Time значение 0.f
2759         Если (FirstNonInitialOverlapIdx != INDEX_NONE)
2761           Вызывает PendingOverlaps.SetNum(FirstNonInitialOverlapIdx, EAllowShrinking::No)
2766     Записывает в bIncludesOverlapsAtEnd значение AreSymmetricRotations(InitialRotationQuat, NewRotationQuat, Input.UpdatedComponentInput->Scale)
2787   Иначе
2787     Если (DeltaSizeSq > 0.f)
2790       Обновляет NewLocation операцией += с Delta
2791       Записывает в bIncludesOverlapsAtEnd значение false
2793     Иначе
2793       Если (DeltaSizeSq == 0.f && bIsQueryCollisionEnabled)
2795         Записывает в bIncludesOverlapsAtEnd значение AreSymmetricRotations(InitialRotationQuat, NewRotationQuat, Input.UpdatedComponentInput->Scale)
2796         Записывает в bRotationOnly значение true
2799   Вызывает SetPosition(NewLocation)
2800   Вызывает SetRotation(NewRotationQuat)
2805   Записывает в bMoved значение true
2811 Если (bMoved)
2814   Если (false)
2827   Иначе
2855 Объявляет — const bool bAllowHitDispatch = !BlockingHit.bStartPenetrating || !(MoveFlags & MOVECOMP_DisableBlockingOverlapDispatch);
2856 Если (BlockingHit.bBlockingHit && bAllowHitDispatch)
2858   Вызывает check(bFilledHitResult)
2889 Если (OutHit)
2891   Если (bFilledHitResult)
2893     Записывает в *OutHit значение BlockingHit
2895   Иначе
2897     Вызывает OutHit->Init(TraceStart, TraceEnd)
2901 Возвращает bMoved
```

<a id="sym-1319023"></a>

## FUpdatedComponentAsyncInput::AreSymmetricRotations

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2904 · function

```
bool FUpdatedComponentAsyncInput::AreSymmetricRotations(const FQuat & A,const FQuat & B,const FVector & Scale3D) const
```

AST · строки 2904–2914

```
2906 Если (Scale3D.X != Scale3D.Y)
2908   Возвращает false
2911 Объявляет — const FVector AUp = A.GetAxisZ();
2912 Объявляет — const FVector BUp = B.GetAxisZ();
2913 Возвращает AUp.Equals(BUp)
```

<a id="sym-1319024"></a>

## FUpdatedComponentAsyncInput::PullBackHit

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2917 · function

```
void FUpdatedComponentAsyncInput::PullBackHit(FHitResult & Hit,const FVector & Start,const FVector & End,const float Dist)
```

AST · строки 2917–2921

```
2919 Объявляет — const float DesiredTimeBack = FMath::Clamp(0.1f, 0.1f / Dist, 1.f / Dist) + 0.001f;
2920 Записывает в Hit.Time значение FMath::Clamp(Hit.Time - DesiredTimeBack, 0.f, 1.f)
```

<a id="sym-1319025"></a>

## FUpdatedComponentAsyncInput::ShouldCheckOverlapFlagToQueueOverlaps

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2923 · function

```
bool FUpdatedComponentAsyncInput::ShouldCheckOverlapFlagToQueueOverlaps(const UPrimitiveComponent & ThisComponent)
```

AST · строки 2923–2932

```
2925 Объявляет — const FScopedMovementUpdate* CurrentUpdate = ThisComponent.GetCurrentScopedMovement();
2926 Если (CurrentUpdate)
2928   Возвращает CurrentUpdate->RequiresOverlapsEventFlag()
2931 Возвращает true
```

<a id="sym-1319026"></a>

## FUpdatedComponentAsyncInput::ShouldIgnoreHitResult

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2934 · function

```
bool FUpdatedComponentAsyncInput::ShouldIgnoreHitResult(const UWorld * InWorld,FHitResult const & TestHit,FVector const & MovementDirDenormalized,const AActor * MovingActor,EMoveComponentFlags MoveFlags)
```

AST · строки 2934–2990

```
2936 Если (TestHit.bBlockingHit)
2939   Ветка препроцессора — #if 0
2940     Если ((MoveFlags & MOVECOMP_IgnoreBases) && false/*MovingActor*/)
2943       Объявляет — AActor const* const HitActor = TestHit.GetActor();
2944       Если (HitActor)
2947         Если (MovingActor->IsBasedOnActor(HitActor) || HitActor->IsBasedOnActor(MovingActor))
2949           Возвращает true
2957   Если ((TestHit.Distance < PrimitiveComponentCVars::HitDistanceToleranceCVar || TestHit.bStartPenetrating) && !(MoveFlags & MOVECOMP_NeverIgnoreBlockingOverlaps))
2959     Объявляет — const float DotTolerance = PrimitiveComponentCVars::InitialOverlapToleranceCVar;
2962     Объявляет — const FVector MovementDir = MovementDirDenormalized.GetSafeNormal();
2963     Объявляет — const float MoveDot = (TestHit.ImpactNormal | MovementDir);
2965     Объявляет — const bool bMovingOut = MoveDot > DotTolerance;
2982     Если (bMovingOut)
2984       Возвращает true
2989 Возвращает false
```

<a id="sym-1319027"></a>

## FUpdatedComponentAsyncInput::ShouldIgnoreOverlapResult

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 2992 · function

```
bool FUpdatedComponentAsyncInput::ShouldIgnoreOverlapResult(const UWorld * World,const AActor * ThisActor,const UPrimitiveComponent & ThisComponent,const AActor * OtherActor,const UPrimitiveComponent & OtherComponent)
```

AST · строки 2992–3022

```
2994 Если (&ThisComponent == &OtherComponent)
2996   Возвращает true
3010 Если (/*!ThisActor || */!OtherActor)
3012   Возвращает true
3016 Если (!World)
3018   Возвращает true
3021 Возвращает false
```

<a id="sym-1319028"></a>

## FUpdatedComponentAsyncInput::SetPosition

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3024 · function

```
void FUpdatedComponentAsyncInput::SetPosition(const FVector & InPosition) const
```

AST · строки 3024–3049

```
3026 Если (PhysicsHandle->GetPhysicsThreadAPI() == nullptr)
3028   Завершает вызов без значения
3033 Если (auto Rigid = PhysicsHandle->GetHandle_LowLevel()->CastToRigidParticle())
3035   Вызывает PhysicsHandle->GetPhysicsThreadAPI()->SetX(InPosition)
3036   Вызывает Rigid->SetP(InPosition)
3040   Если (Rigid->ObjectState() == Chaos::EObjectStateType::Kinematic)
3042     Вызывает PhysicsHandle->GetSolver<Chaos::FPBDRigidsSolver>()->GetParticles().MarkTransientDirtyParticle(Rigid)
3045 Иначе
3047   Вызывает ensure(false)
```

<a id="sym-1319029"></a>

## FUpdatedComponentAsyncInput::GetPosition

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3051 · function

```
FVector FUpdatedComponentAsyncInput::GetPosition() const
```

AST · строки 3051–3059

```
3053 Если (PhysicsHandle && PhysicsHandle->GetPhysicsThreadAPI())
3055   Возвращает PhysicsHandle->GetPhysicsThreadAPI()->X()
3058 Возвращает FVector::ZeroVector
```

<a id="sym-1319030"></a>

## FUpdatedComponentAsyncInput::SetRotation

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3061 · function

```
void FUpdatedComponentAsyncInput::SetRotation(const FQuat & InRotation) const
```

AST · строки 3061–3086

```
3063 Если (PhysicsHandle->GetPhysicsThreadAPI() == nullptr)
3065   Завершает вызов без значения
3070 Если (auto Rigid = PhysicsHandle->GetHandle_LowLevel()->CastToRigidParticle())
3072   Вызывает PhysicsHandle->GetPhysicsThreadAPI()->SetR(InRotation)
3073   Вызывает Rigid->SetQ(InRotation)
3077   Если (Rigid->ObjectState() == Chaos::EObjectStateType::Kinematic)
3079     Вызывает PhysicsHandle->GetSolver<Chaos::FPBDRigidsSolver>()->GetParticles().MarkTransientDirtyParticle(Rigid)
3082 Иначе
3084   Вызывает ensure(false)
```

<a id="sym-1319031"></a>

## FUpdatedComponentAsyncInput::GetRotation

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3088 · function

```
FQuat FUpdatedComponentAsyncInput::GetRotation() const
```

AST · строки 3088–3096

```
3090 Если (PhysicsHandle && PhysicsHandle->GetPhysicsThreadAPI())
3092   Возвращает PhysicsHandle->GetPhysicsThreadAPI()->R()
3095 Возвращает FQuat::Identity
```

<a id="sym-1319032"></a>

## FCharacterMovementComponentAsyncInput::HandleImpact

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3099 · function

```
void FCharacterMovementComponentAsyncInput::HandleImpact(const FHitResult & Impact,FCharacterMovementComponentAsyncOutput & Output,float TimeSlice,const FVector & MoveDelta) const
```

AST · строки 3099–3128

```
3100 Пустое тело функции.
```

<a id="sym-1319033"></a>

## FCharacterMovementComponentAsyncInput::SlideAlongSurface

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3130 · function

```
float FCharacterMovementComponentAsyncInput::SlideAlongSurface(const FVector & Delta,float Time,const FVector & InNormal,FHitResult & Hit,bool bHandleImpact,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3130–3166

```
3132 Если (!Hit.bBlockingHit)
3134   Возвращает 0.f
3137 Объявляет — FVector Normal(InNormal);
3138 Если (IsMovingOnGround(Output))
3141   Если (Normal.Z > 0.f)
3143     Если (!IsWalkable(Hit))
3145       Записывает в Normal значение Normal.GetSafeNormal2D()
3148   Иначе
3148     Если (Normal.Z < -UE_KINDA_SMALL_NUMBER)
3151       Если (Output.CurrentFloor.FloorDist < UCharacterMovementComponent::MIN_FLOOR_DIST && Output.CurrentFloor.bBlockingHit)
3153         Объявляет — const FVector FloorNormal = Output.CurrentFloor.HitResult.Normal;
3154         Объявляет — const bool bFloorOpposedToMovement = (Delta | FloorNormal) < 0.f && (FloorNormal.Z < 1.f - UE_DELTA);
3155         Если (bFloorOpposedToMovement)
3157           Записывает в Normal значение FloorNormal
3160         Записывает в Normal значение Normal.GetSafeNormal2D()
3165 Возвращает MoveComponent_SlideAlongSurface(Delta, Time, Normal, Hit, Output, bHandleImpact)
```

<a id="sym-1319034"></a>

## FCharacterMovementComponentAsyncInput::ComputeSlideVector

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3168 · function

```
FVector FCharacterMovementComponentAsyncInput::ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3168–3179

```
3170 Объявляет — FVector Result = MoveComponent_ComputeSlideVector(Delta, Time, Normal, Hit, Output);
3173 Если (IsFalling(Output))
3175   Записывает в Result значение HandleSlopeBoosting(Result, Delta, Time, Normal, Hit, Output)
3178 Возвращает Result
```

<a id="sym-1319035"></a>

## FCharacterMovementComponentAsyncInput::HandleSlopeBoosting

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3181 · function

```
FVector FCharacterMovementComponentAsyncInput::HandleSlopeBoosting(const FVector & SlideResult,const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3181–3212

```
3183 Объявляет — FVector Result = SlideResult;
3185 Если (Result.Z > 0.f)
3188   Объявляет — const float ZLimit = Delta.Z * Time;
3189   Если (Result.Z - ZLimit > UE_KINDA_SMALL_NUMBER)
3191     Если (ZLimit > 0.f)
3194       Объявляет — const float UpPercent = ZLimit / Result.Z;
3195       Обновляет Result операцией *= с UpPercent
3197     Иначе
3200       Записывает в Result значение FVector::ZeroVector
3204     Объявляет — const FVector RemainderXY = (SlideResult - Result) * FVector(1.f, 1.f, 0.f);
3205     Объявляет — const FVector NormalXY = Normal.GetSafeNormal2D();
3206     Объявляет — const FVector Adjust = MoveComponent_ComputeSlideVector(RemainderXY, 1.f, NormalXY, Hit, Output);
3207     Обновляет Result операцией += с Adjust
3211 Возвращает Result
```

<a id="sym-1319036"></a>

## FCharacterMovementComponentAsyncInput::OnCharacterStuckInGeometry

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3214 · function

```
void FCharacterMovementComponentAsyncInput::OnCharacterStuckInGeometry(const FHitResult * Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

Выполняет присваивание Output.bJustTeleported из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3214–3252

```
3251 Записывает в Output.bJustTeleported значение true
```

<a id="sym-1319037"></a>

## FCharacterMovementComponentAsyncInput::CanStepUp

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3254 · function

```
bool FCharacterMovementComponentAsyncInput::CanStepUp(const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3254–3287

```
3256 Если (!Hit.IsValidBlockingHit() || !bHasValidData || Output.MovementMode == MOVE_Falling)
3258   Возвращает false
3262 Объявляет — const UPrimitiveComponent* HitComponent = Hit.Component.Get();
3263 Если (!HitComponent)
3265   Возвращает true
3275 Объявляет — const AActor* HitActor = Hit.GetActor();
3276 Если (!HitActor)
3278   Возвращает true
3286 Возвращает true
```

<a id="sym-1319038"></a>

## FCharacterMovementComponentAsyncInput::StepUp

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3289 · function

```
bool FCharacterMovementComponentAsyncInput::StepUp(const FVector & GravDir,const FVector & Delta,const FHitResult & InHit,FCharacterMovementComponentAsyncOutput & Output,FStepDownResult * OutStepDownResult) const
```

AST · строки 3289–3519

```
3293 Если (!CanStepUp(InHit, Output) || MaxStepHeight <= 0.f)
3295   Возвращает false
3298 Объявляет — const FVector OldLocation = UpdatedComponentInput->GetPosition();
3299 Объявляет — float PawnRadius = Output.ScaledCapsuleRadius;
3300 Объявляет — float PawnHalfHeight = Output.ScaledCapsuleHalfHeight;
3304 Объявляет — const float InitialImpactZ = InHit.ImpactPoint.Z;
3305 Если (InitialImpactZ > OldLocation.Z + (PawnHalfHeight - PawnRadius))
3307   Возвращает false
3310 Если (GravDir.IsZero())
3312   Возвращает false
3315 Объявляет — FFindFloorResult& CurrentFloor = Output.CurrentFloor;
3319 Вызывает ensure(GravDir.IsNormalized())
3321 Объявляет — float StepTravelUpHeight = MaxStepHeight;
3322 Объявляет — float StepTravelDownHeight = StepTravelUpHeight;
3323 Объявляет — const float StepSideZ = -1.f * FVector::DotProduct(InHit.ImpactNormal, GravDir);
3324 Объявляет — float PawnInitialFloorBaseZ = OldLocation.Z - PawnHalfHeight;
3325 Объявляет — float PawnFloorPointZ = PawnInitialFloorBaseZ;
3327 Если (IsMovingOnGround(Output) && CurrentFloor.IsWalkableFloor())
3330   Объявляет — const float FloorDist = FMath::Max(0.f, CurrentFloor.GetDistanceToFloor());
3331   Обновляет PawnInitialFloorBaseZ операцией -= с FloorDist
3332   Записывает в StepTravelUpHeight значение FMath::Max(StepTravelUpHeight - FloorDist, 0.f)
3333   Записывает в StepTravelDownHeight значение (MaxStepHeight + UCharacterMovementComponent::MAX_FLOOR_DIST * 2.f)
3335   Объявляет — const bool bHitVerticalFace = !IsWithinEdgeTolerance(InHit.Location, InHit.ImpactPoint, PawnRadius);
3336   Если (!CurrentFloor.bLineTrace && !bHitVerticalFace)
3338     Записывает в PawnFloorPointZ значение CurrentFloor.HitResult.ImpactPoint.Z
3340   Иначе
3343     Обновляет PawnFloorPointZ операцией -= с CurrentFloor.FloorDist
3348 Если (InitialImpactZ <= PawnInitialFloorBaseZ)
3350   Возвращает false
3358 Объявляет — FHitResult SweepUpHit(1.f);
3359 Объявляет — const FQuat PawnRotation = UpdatedComponentInput->GetRotation();
3360 Вызывает MoveUpdatedComponent(-GravDir * StepTravelUpHeight, PawnRotation, true, Output, &SweepUpHit)
3362 Если (SweepUpHit.bStartPenetrating)
3365   Вызывает ensure(false)
3367   Возвращает false
3371 Объявляет — FHitResult Hit(1.f);
3372 Вызывает MoveUpdatedComponent(Delta, PawnRotation, true, Output, &Hit)
3375 Если (Hit.bBlockingHit)
3377   Если (Hit.bStartPenetrating)
3381     Вызывает ensure(false)
3382     Возвращает false
3388   Если (SweepUpHit.bBlockingHit && Hit.bBlockingHit)
3390     Вызывает HandleImpact(SweepUpHit, Output)
3394   Вызывает HandleImpact(Hit, Output)
3395   Если (IsFalling(Output))
3397     Возвращает true
3401   Объявляет — const float ForwardHitTime = Hit.Time;
3402   Объявляет — const float ForwardSlideAmount = SlideAlongSurface(Delta, 1.f - Hit.Time, Hit.Normal, Hit, true, Output);
3404   Если (IsFalling(Output))
3406     Вызывает ensure(false)
3408     Возвращает false
3412   Если (ForwardHitTime == 0.f && ForwardSlideAmount == 0.f)
3414     Вызывает ensure(false)
3416     Возвращает false
3421 Вызывает MoveUpdatedComponent(GravDir * StepTravelDownHeight, UpdatedComponentInput->GetRotation(), true, Output, &Hit)
3424 Если (Hit.bStartPenetrating)
3426   Вызывает ensure(false)
3428   Возвращает false
3431 Объявляет — FStepDownResult StepDownResult;
3432 Если (Hit.IsValidBlockingHit())
3435   Объявляет — const float DeltaZ = Hit.ImpactPoint.Z - PawnFloorPointZ;
3436   Если (DeltaZ > MaxStepHeight)
3440     Вызывает ensure(false)
3441     Возвращает false
3445   Если (!IsWalkable(Hit))
3448     Объявляет — const bool bNormalTowardsMe = (Delta | Hit.ImpactNormal) < 0.f;
3449     Если (bNormalTowardsMe)
3453       Вызывает ensure(false)
3454       Возвращает false
3459     Если (Hit.Location.Z > OldLocation.Z)
3463       Вызывает ensure(false)
3464       Возвращает false
3469   Если (!IsWithinEdgeTolerance(Hit.Location, Hit.ImpactPoint, PawnRadius))
3473     Вызывает ensure(false)
3474     Возвращает false
3478   Если (DeltaZ > 0.f && !CanStepUp(Hit, Output))
3482     Вызывает ensure(false)
3483     Возвращает false
3487   Если (OutStepDownResult != NULL)
3489     Вызывает FindFloor(UpdatedComponentInput->GetPosition(), StepDownResult.FloorResult, false, Output, &Hit)
3493     Если (Hit.Location.Z > OldLocation.Z)
3497       Если (!StepDownResult.FloorResult.bBlockingHit && StepSideZ < CharacterMovementConstants::MAX_STEP_SIDE_Z)
3500         Вызывает ensure(false)
3501         Возвращает false
3505     Записывает в StepDownResult.bComputedFloor значение true
3510 Если (OutStepDownResult != NULL)
3512   Записывает в *OutStepDownResult значение StepDownResult
3516 Обновляет Output.bJustTeleported операцией |= с !bMaintainHorizontalGroundVelocity
3518 Возвращает true
```

<a id="sym-1319039"></a>

## FCharacterMovementComponentAsyncInput::CanWalkOffLedges

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3521 · function

```
bool FCharacterMovementComponentAsyncInput::CanWalkOffLedges(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3521–3529

```
3523 Если (!bCanWalkOffLedgesWhenCrouching && Output.bIsCrouched)
3525   Возвращает false
3528 Возвращает bCanWalkOffLedges
```

<a id="sym-1319040"></a>

## FCharacterMovementComponentAsyncInput::GetLedgeMove

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3531 · function

```
FVector FCharacterMovementComponentAsyncInput::GetLedgeMove(const FVector & OldLocation,const FVector & Delta,const FVector & GravDir,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3531–3554

```
3533 Если (!bHasValidData || Delta.IsZero())
3535   Возвращает FVector::ZeroVector
3538 Объявляет — FVector SideDir(Delta.Y, -1.f * Delta.X, 0.f);
3541 Если (CheckLedgeDirection(OldLocation, SideDir, GravDir, Output))
3543   Возвращает SideDir
3547 Обновляет SideDir операцией *= с -1.f
3548 Если (CheckLedgeDirection(OldLocation, SideDir, GravDir, Output))
3550   Возвращает SideDir
3553 Возвращает FVector::ZeroVector
```

<a id="sym-1319041"></a>

## FCharacterMovementComponentAsyncInput::CheckLedgeDirection

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3556 · function

```
bool FCharacterMovementComponentAsyncInput::CheckLedgeDirection(const FVector & OldLocation,const FVector & SideStep,const FVector & GravDir,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3556–3578

```
3558 Объявляет — const FVector SideDest = OldLocation + SideStep;
3562 Объявляет — const FCollisionShape CapsuleShape = GetPawnCapsuleCollisionShape(EShrinkCapsuleExtent::SHRINK_None, Output);
3563 Объявляет — FHitResult Result(1.f);
3564 Вызывает World->SweepSingleByChannel(Result, OldLocation, SideDest, FQuat::Identity, CollisionChannel, CapsuleShape, QueryParams, CollisionResponseParams)
3566 Если (!Result.bBlockingHit || IsWalkable(Result))
3568   Если (!Result.bBlockingHit)
3570     Вызывает World->SweepSingleByChannel(Result, SideDest, SideDest + GravDir * (MaxStepHeight + LedgeCheckThreshold), FQuat::Identity, CollisionChannel, CapsuleShape, QueryParams, CollisionResponseParams)
3572   Если ((Result.Time < 1.f) && IsWalkable(Result))
3574     Возвращает true
3577 Возвращает false
```

<a id="sym-1319042"></a>

## FCharacterMovementComponentAsyncInput::GetPawnCapsuleExtent

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3580 · function

```
FVector FCharacterMovementComponentAsyncInput::GetPawnCapsuleExtent(const EShrinkCapsuleExtent ShrinkMode,const float CustomShrinkAmount,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3580–3623

```
3584 Объявляет — float Radius = Output.ScaledCapsuleRadius;
3585 Объявляет — float HalfHeight = Output.ScaledCapsuleHalfHeight;
3587 Объявляет — FVector CapsuleExtent(Radius, Radius, HalfHeight);
3589 Объявляет — float RadiusEpsilon = 0.f;
3590 Объявляет — float HeightEpsilon = 0.f;
3592 Выбор ветви — switch (ShrinkMode)
3594   Ветка EShrinkCapsuleExtent::SHRINK_None
3595     Возвращает CapsuleExtent
3597   Ветка EShrinkCapsuleExtent::SHRINK_RadiusCustom
3598     Записывает в RadiusEpsilon значение CustomShrinkAmount
3599     Выходит из ближайшего цикла или switch — break;
3601   Ветка EShrinkCapsuleExtent::SHRINK_HeightCustom
3602     Записывает в HeightEpsilon значение CustomShrinkAmount
3603     Выходит из ближайшего цикла или switch — break;
3605   Ветка EShrinkCapsuleExtent::SHRINK_AllCustom
3606     Записывает в RadiusEpsilon значение CustomShrinkAmount
3607     Записывает в HeightEpsilon значение CustomShrinkAmount
3608     Выходит из ближайшего цикла или switch — break;
3610   Ветка default
3611     Вызывает ensure(false)
3613     Выходит из ближайшего цикла или switch — break;
3617 Объявляет — const float MinExtent = UE_KINDA_SMALL_NUMBER * 10.f;
3618 Записывает в CapsuleExtent.X значение FMath::Max(CapsuleExtent.X - RadiusEpsilon, MinExtent)
3619 Записывает в CapsuleExtent.Y значение CapsuleExtent.X
3620 Записывает в CapsuleExtent.Z значение FMath::Max(CapsuleExtent.Z - HeightEpsilon, MinExtent)
3622 Возвращает CapsuleExtent
```

<a id="sym-1319043"></a>

## FCharacterMovementComponentAsyncInput::GetPawnCapsuleCollisionShape

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3625 · function

```
FCollisionShape FCharacterMovementComponentAsyncInput::GetPawnCapsuleCollisionShape(const EShrinkCapsuleExtent ShrinkMode,FCharacterMovementComponentAsyncOutput & Output,const float CustomShrinkAmount) const
```

AST · строки 3625–3629

```
3627 Объявляет — FVector Extent = GetPawnCapsuleExtent(ShrinkMode, CustomShrinkAmount, Output);
3628 Возвращает FCollisionShape::MakeCapsule(Extent)
```

<a id="sym-1319044"></a>

## FCharacterMovementComponentAsyncInput::TwoWallAdjust

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3631 · function

```
void FCharacterMovementComponentAsyncInput::TwoWallAdjust(FVector & OutDelta,const FHitResult & Hit,const FVector & OldHitNormal,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3631–3664

```
3633 Объявляет — FVector Delta = OutDelta;
3634 Объявляет — const FVector HitNormal = Hit.Normal;
3636 Если ((OldHitNormal | HitNormal) <= 0.f)
3638   Объявляет — const FVector DesiredDir = Delta;
3639   Объявляет — FVector NewDir = (HitNormal ^ OldHitNormal);
3640   Записывает в NewDir значение NewDir.GetSafeNormal()
3641   Записывает в Delta значение (Delta | NewDir) * (1.f - Hit.Time) * NewDir
3642   Если ((DesiredDir | Delta) < 0.f)
3644     Записывает в Delta значение -1.f * Delta
3647 Иначе
3649   Объявляет — const FVector DesiredDir = Delta;
3650   Записывает в Delta значение ComputeSlideVector(Delta, 1.f - Hit.Time, HitNormal, Hit, Output)
3651   Если ((Delta | DesiredDir) <= 0.f)
3653     Записывает в Delta значение FVector::ZeroVector
3655   Иначе
3655     Если (FMath::Abs((HitNormal | OldHitNormal) - 1.f) < UE_KINDA_SMALL_NUMBER)
3659       Обновляет Delta операцией += с HitNormal * 0.01f
3663 Записывает в OutDelta значение Delta
```

<a id="sym-1319045"></a>

## FCharacterMovementComponentAsyncInput::RevertMove

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3666 · function

```
void FCharacterMovementComponentAsyncInput::RevertMove(const FVector & OldLocation,UPrimitiveComponent * OldBase,const FVector & PreviousBaseLocation,const FFindFloorResult & OldFloor,bool bFailMove,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3666–3711

```
3670 Объявляет — ETeleportType TeleportType = GetTeleportType(Output);
3671 Вызывает ensure(TeleportType == ETeleportType::TeleportPhysics)
3672 Вызывает UpdatedComponentInput->SetPosition(OldLocation)
3676 Записывает в Output.bJustTeleported значение false
3680 Вызывает ensure(MovementBaseAsyncData.CachedMovementBase == OldBase)
3681 Вызывает MovementBaseAsyncData.Validate(Output)
3683 Вызывает ensure(false)
```

<a id="sym-1319046"></a>

## FCharacterMovementComponentAsyncInput::GetTeleportType

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3713 · function

```
ETeleportType FCharacterMovementComponentAsyncInput::GetTeleportType(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3713–3717

```
3716 Возвращает Output.bJustTeleported /*|| bNetworkLargeClientCorrection*/ ? ETeleportType::TeleportPhysics : ETeleportType::None
```

<a id="sym-1319047"></a>

## FCharacterMovementComponentAsyncInput::HandleWalkingOffLedge

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3719 · function

```
void FCharacterMovementComponentAsyncInput::HandleWalkingOffLedge(const FVector & PreviousFloorImpactNormal,const FVector & PreviousFloorContactNormal,const FVector & PreviousLocation,float TimeDelta) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 3719–3722

```
3721 Вызывает ensure(false)
```

<a id="sym-1319048"></a>

## FCharacterMovementComponentAsyncInput::ShouldCatchAir

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3724 · function

```
bool FCharacterMovementComponentAsyncInput::ShouldCatchAir(const FFindFloorResult & OldFloor,const FFindFloorResult & NewFloor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3724–3727

```
3726 Возвращает false
```

<a id="sym-1319049"></a>

## FCharacterMovementComponentAsyncInput::StartFalling

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3729 · function

```
void FCharacterMovementComponentAsyncInput::StartFalling(int32 Iterations,float remainingTime,float timeTick,const FVector & Delta,const FVector & subLoc,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3729–3757

```
3732 Объявляет — const float DesiredDist = Delta.Size();
3733 Объявляет — const float ActualDist = (UpdatedComponentInput->GetPosition() - subLoc).Size2D();
3734 Записывает в remainingTime значение (DesiredDist < UE_KINDA_SMALL_NUMBER) ? 0.f : remainingTime + timeTick * (1.f - FMath::Min(1.f, ActualDist / DesiredDist))
3738 Если (IsMovingOnGround(Output))
3746   Если (!GIsEditor || (World->HasBegunPlay() && (World->GetTimeSeconds() >= 1.f)))
3748     Вызывает SetMovementMode(MOVE_Falling, Output)
3750   Иначе
3753     Записывает в Output.bForceNextFloorCheck значение true
3756 Вызывает StartNewPhysics(remainingTime, Iterations, Output)
```

<a id="sym-1319050"></a>

## FCharacterMovementComponentAsyncInput::SetBaseFromFloor

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3759 · function

```
void FCharacterMovementComponentAsyncInput::SetBaseFromFloor(const FFindFloorResult & FloorResult,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3759–3773

```
3761 Если (FloorResult.IsWalkableFloor())
3764   Записывает в Output.NewMovementBase значение FloorResult.HitResult.GetComponent()
3765   Записывает в Output.NewMovementBaseOwner значение FloorResult.HitResult.GetActor()
3767 Иначе
3770   Записывает в Output.NewMovementBase значение nullptr
3771   Записывает в Output.NewMovementBaseOwner значение nullptr
```

<a id="sym-1319051"></a>

## FCharacterMovementComponentAsyncInput::AdjustFloorHeight

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3775 · function

```
void FCharacterMovementComponentAsyncInput::AdjustFloorHeight(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3775–3843

```
3779 Объявляет — FFindFloorResult& CurrentFloor = Output.CurrentFloor;
3782 Если (!CurrentFloor.IsWalkableFloor())
3784   Завершает вызов без значения
3787 Объявляет — float OldFloorDist = CurrentFloor.FloorDist;
3788 Если (CurrentFloor.bLineTrace)
3790   Если (OldFloorDist < UCharacterMovementComponent::MIN_FLOOR_DIST && CurrentFloor.LineDist >= UCharacterMovementComponent::MIN_FLOOR_DIST)
3794     Завершает вызов без значения
3796   Иначе
3799     Записывает в OldFloorDist значение CurrentFloor.LineDist
3804 Если (OldFloorDist < UCharacterMovementComponent::MIN_FLOOR_DIST || OldFloorDist > UCharacterMovementComponent::MAX_FLOOR_DIST)
3806   Объявляет — FHitResult AdjustHit(1.f);
3807   Объявляет — const float InitialZ = UpdatedComponentInput->GetPosition().Z;
3808   Объявляет — const float AvgFloorDist = (UCharacterMovementComponent::MIN_FLOOR_DIST + UCharacterMovementComponent::MAX_FLOOR_DIST) * 0.5f;
3809   Объявляет — const float MoveDist = AvgFloorDist - OldFloorDist;
3810   Вызывает SafeMoveUpdatedComponent(FVector(0.f, 0.f, MoveDist), UpdatedComponentInput->GetRotation(), true, AdjustHit, Output)
3813   Если (!AdjustHit.IsValidBlockingHit())
3815     Обновляет CurrentFloor.FloorDist операцией += с MoveDist
3817   Иначе
3817     Если (MoveDist > 0.f)
3819       Объявляет — const float CurrentZ = UpdatedComponentInput->GetPosition().Z;
3820       Обновляет CurrentFloor.FloorDist операцией += с CurrentZ - InitialZ
3822     Иначе
3824       Вызывает checkSlow(MoveDist < 0.f)
3825       Объявляет — const float CurrentZ = UpdatedComponentInput->GetPosition().Z;
3826       Записывает в CurrentFloor.FloorDist значение CurrentZ - AdjustHit.Location.Z
3827       Если (IsWalkable(AdjustHit))
3829         Вызывает CurrentFloor.SetFromSweep(AdjustHit, CurrentFloor.FloorDist, true)
3835   Обновляет Output.bJustTeleported операцией |= с !bMaintainHorizontalGroundVelocity || (OldFloorDist < 0.f)
3838   Если (/*CharacterOwner && */CharacterInput->LocalRole != ROLE_SimulatedProxy)
3840     Записывает в Output.bForceNextFloorCheck значение true
```

<a id="sym-1319052"></a>

## FCharacterMovementComponentAsyncInput::ShouldComputePerchResult

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3845 · function

```
bool FCharacterMovementComponentAsyncInput::ShouldComputePerchResult(const FHitResult & InHit,FCharacterMovementComponentAsyncOutput & Output,bool bCheckRadius) const
```

AST · строки 3845–3870

```
3847 Если (!InHit.IsValidBlockingHit())
3849   Возвращает false
3853 Если (GetPerchRadiusThreshold() <= UCharacterMovementComponent::SWEEP_EDGE_REJECT_DISTANCE)
3855   Возвращает false
3858 Если (bCheckRadius)
3860   Объявляет — const float DistFromCenterSq = (InHit.ImpactPoint - InHit.Location).SizeSquared2D();
3861   Объявляет — const float StandOnEdgeRadius = GetValidPerchRadius(Output);
3862   Если (DistFromCenterSq <= FMath::Square(StandOnEdgeRadius))
3865     Возвращает false
3869 Возвращает true
```

<a id="sym-1319053"></a>

## FCharacterMovementComponentAsyncInput::ComputePerchResult

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3872 · function

```
bool FCharacterMovementComponentAsyncInput::ComputePerchResult(const float TestRadius,const FHitResult & InHit,const float InMaxFloorDist,FFindFloorResult & OutPerchFloorResult,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3872–3903

```
3874 Если (InMaxFloorDist <= 0.f)
3876   Возвращает false
3880 Объявляет — const float PawnRadius = Output.ScaledCapsuleRadius;
3881 Объявляет — const float PawnHalfHeight = Output.ScaledCapsuleHalfHeight;
3884 Объявляет — const float InHitAboveBase = FMath::Max(0.f, InHit.ImpactPoint.Z - (InHit.Location.Z - PawnHalfHeight));
3885 Объявляет — const float PerchLineDist = FMath::Max(0.f, InMaxFloorDist - InHitAboveBase);
3886 Объявляет — const float PerchSweepDist = FMath::Max(0.f, InMaxFloorDist);
3888 Объявляет — const float ActualSweepDist = PerchSweepDist + PawnRadius;
3889 Вызывает ComputeFloorDist(InHit.Location, PerchLineDist, ActualSweepDist, OutPerchFloorResult, TestRadius, Output)
3891 Если (!OutPerchFloorResult.IsWalkableFloor())
3893   Возвращает false
3895 Иначе
3895   Если (InHitAboveBase + OutPerchFloorResult.FloorDist > InMaxFloorDist)
3898     Записывает в OutPerchFloorResult.bWalkableFloor значение false
3899     Возвращает false
3902 Возвращает true
```

<a id="sym-1319054"></a>

## FCharacterMovementComponentAsyncInput::GetPerchRadiusThreshold

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3905 · function

```
float FCharacterMovementComponentAsyncInput::GetPerchRadiusThreshold() const
```

Возвращает результат FMath::Max с аргументами 0.f, PerchRadiusThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3905–3909

```
3908 Возвращает FMath::Max(0.f, PerchRadiusThreshold)
```

<a id="sym-1319055"></a>

## FCharacterMovementComponentAsyncInput::GetValidPerchRadius

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3911 · function

```
float FCharacterMovementComponentAsyncInput::GetValidPerchRadius(const FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3911–3915

```
3913 Объявляет — const float PawnRadius = Output.ScaledCapsuleRadius;
3914 Возвращает FMath::Clamp(PawnRadius - GetPerchRadiusThreshold(), 0.11f, PawnRadius)
```

<a id="sym-1319056"></a>

## FCharacterMovementComponentAsyncInput::CheckFall

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3917 · function

```
bool FCharacterMovementComponentAsyncInput::CheckFall(const FFindFloorResult & OldFloor,const FHitResult & Hit,const FVector & Delta,const FVector & OldLocation,float remainingTime,float timeTick,int32 Iterations,bool bMustJump,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3917–3935

```
3919 Если (!bHasValidData)
3921   Возвращает false
3924 Если (bMustJump || CanWalkOffLedges(Output))
3926   Вызывает HandleWalkingOffLedge(OldFloor.HitResult.ImpactNormal, OldFloor.HitResult.Normal, OldLocation, timeTick)
3927   Если (IsMovingOnGround(Output))
3930     Вызывает StartFalling(Iterations, remainingTime, timeTick, Delta, OldLocation, Output)
3932   Возвращает true
3934 Возвращает false
```

<a id="sym-1319057"></a>

## FCharacterMovementComponentAsyncInput::GetFallingLateralAcceleration

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3937 · function

```
FVector FCharacterMovementComponentAsyncInput::GetFallingLateralAcceleration(float DeltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3937–3950

```
3940 Объявляет — FVector FallAcceleration = FVector(Output.Acceleration.X, Output.Acceleration.Y, 0.f);
3943 Если (!RootMotion.bHasAnimRootMotion && FallAcceleration.SizeSquared2D() > 0.f)
3945   Записывает в FallAcceleration значение GetAirControl(DeltaTime, AirControl, FallAcceleration, Output)
3946   Записывает в FallAcceleration значение FallAcceleration.GetClampedToMaxSize(MaxAcceleration)
3949 Возвращает FallAcceleration
```

<a id="sym-1319058"></a>

## FCharacterMovementComponentAsyncInput::BoostAirControl

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3952 · function

```
float FCharacterMovementComponentAsyncInput::BoostAirControl(float DeltaTime,float TickAirControl,const FVector & FallAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3952–3961

```
3955 Если (AirControlBoostMultiplier > 0.f && Output.Velocity.SizeSquared2D() < FMath::Square(AirControlBoostVelocityThreshold))
3957   Записывает в TickAirControl значение FMath::Min(1.f, AirControlBoostMultiplier * TickAirControl)
3960 Возвращает TickAirControl
```

<a id="sym-1319059"></a>

## FCharacterMovementComponentAsyncInput::ShouldLimitAirControl

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3963 · function

```
bool FCharacterMovementComponentAsyncInput::ShouldLimitAirControl(float DeltaTime,const FVector & FallAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3963–3966

```
3965 Возвращает (FallAcceleration.SizeSquared2D() > 0.f)
```

<a id="sym-1319060"></a>

## FCharacterMovementComponentAsyncInput::LimitAirControl

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3968 · function

```
FVector FCharacterMovementComponentAsyncInput::LimitAirControl(float DeltaTime,const FVector & FallAcceleration,const FHitResult & HitResult,bool bCheckForValidLandingSpot,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3968–3992

```
3970 Объявляет — FVector Result(FallAcceleration);
3972 Если (HitResult.IsValidBlockingHit() && HitResult.Normal.Z > CharacterMovementConstants::VERTICAL_SLOPE_NORMAL_Z)
3974   Если (!bCheckForValidLandingSpot || !IsValidLandingSpot(HitResult.Location, HitResult, Output))
3977     Если (FVector::DotProduct(FallAcceleration, HitResult.Normal) < 0.f)
3980       Объявляет — const FVector Normal2D = HitResult.Normal.GetSafeNormal2D();
3981       Записывает в Result значение FVector::VectorPlaneProject(FallAcceleration, Normal2D)
3985 Иначе
3985   Если (HitResult.bStartPenetrating)
3988     Возвращает (FVector::DotProduct(Result, HitResult.Normal) > 0.f ? Result : FVector::ZeroVector)
3991 Возвращает Result
```

<a id="sym-1319061"></a>

## FCharacterMovementComponentAsyncInput::NewFallVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 3994 · function

```
FVector FCharacterMovementComponentAsyncInput::NewFallVelocity(const FVector & InitialVelocity,const FVector & Gravity,float DeltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 3994–4017

```
3996 Объявляет — FVector Result = InitialVelocity;
3998 Если (DeltaTime > 0.f)
4001   Обновляет Result операцией += с Gravity * DeltaTime
4005   Объявляет — const float TerminalLimit = FMath::Abs(PhysicsVolumeTerminalVelocity);
4006   Если (Result.SizeSquared() > FMath::Square(TerminalLimit))
4008     Объявляет — const FVector GravityDir = Gravity.GetSafeNormal();
4009     Если ((Result | GravityDir) > TerminalLimit)
4011       Записывает в Result значение FVector::PointPlaneProject(Result, FVector::ZeroVector, GravityDir) + GravityDir * TerminalLimit
4016 Возвращает Result
```

<a id="sym-1319062"></a>

## FCharacterMovementComponentAsyncInput::IsValidLandingSpot

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4019 · function

```
bool FCharacterMovementComponentAsyncInput::IsValidLandingSpot(const FVector & CapsuleLocation,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4019–4071

```
4021 Если (!Hit.bBlockingHit)
4023   Возвращает false
4027 Если (!Hit.bStartPenetrating)
4030   Если (!IsWalkable(Hit))
4032     Возвращает false
4035   Объявляет — float PawnRadius = Output.ScaledCapsuleRadius;
4036   Объявляет — float PawnHalfHeight = Output.ScaledCapsuleHalfHeight;
4040   Объявляет — const FVector::FReal LowerHemisphereZ = Hit.Location.Z - PawnHalfHeight + PawnRadius;
4041   Если (Hit.ImpactPoint.Z >= LowerHemisphereZ)
4043     Возвращает false
4047   Если (!IsWithinEdgeTolerance(Hit.Location, Hit.ImpactPoint, PawnRadius))
4049     Возвращает false
4052 Иначе
4055   Если (Hit.Normal.Z < UE_KINDA_SMALL_NUMBER)
4058     Возвращает false
4062 Объявляет — FFindFloorResult FloorResult;
4063 Вызывает FindFloor(CapsuleLocation, FloorResult, false, Output, &Hit)
4065 Если (!FloorResult.IsWalkableFloor())
4067   Возвращает false
4070 Возвращает true
```

<a id="sym-1319063"></a>

## FCharacterMovementComponentAsyncInput::ProcessLanded

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4073 · function

```
void FCharacterMovementComponentAsyncInput::ProcessLanded(const FHitResult & Hit,float remainingTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4073–4113

```
4082 Если (IsFalling(Output))
4102   Вызывает SetPostLandedPhysics(Hit, Output)
4112 Вызывает StartNewPhysics(remainingTime, Iterations, Output)
```

<a id="sym-1319064"></a>

## FCharacterMovementComponentAsyncInput::SetPostLandedPhysics

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4115 · function

```
void FCharacterMovementComponentAsyncInput::SetPostLandedPhysics(const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4115–4139

```
4124 Объявляет — const FVector PreImpactAccel = Output.Acceleration + (IsFalling(Output) ? FVector(0.f, 0.f, GravityZ) : FVector::ZeroVector);
4125 Объявляет — const FVector PreImpactVelocity = Output.Velocity;
4126 Если (DefaultLandMovementMode == MOVE_Walking || DefaultLandMovementMode == MOVE_NavWalking || DefaultLandMovementMode == MOVE_Falling)
4130   Вызывает SetMovementMode(Output.GroundMovementMode, Output)
4132 Иначе
4134   Вызывает SetDefaultMovementMode(Output)
```

<a id="sym-1319065"></a>

## FCharacterMovementComponentAsyncInput::SetDefaultMovementMode

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4141 · function

```
void FCharacterMovementComponentAsyncInput::SetDefaultMovementMode(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4141–4160

```
4148 Если (/*!CharacterOwner || */Output.MovementMode != DefaultLandMovementMode)
4150   Объявляет — const float SavedVelocityZ = Output.Velocity.Z;
4151   Вызывает SetMovementMode(DefaultLandMovementMode, Output)
4154   Если (Output.MovementMode == MOVE_Walking && Output.NewMovementBase == NULL)
4156     Записывает в Output.Velocity.Z значение SavedVelocityZ
4157     Вызывает SetMovementMode(MOVE_Falling, Output)
```

<a id="sym-1319066"></a>

## FCharacterMovementComponentAsyncInput::ShouldCheckForValidLandingSpot

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4162 · function

```
bool FCharacterMovementComponentAsyncInput::ShouldCheckForValidLandingSpot(float DeltaTime,const FVector & Delta,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4162–4176

```
4166 Если (Hit.Normal.Z > UE_KINDA_SMALL_NUMBER && !Hit.Normal.Equals(Hit.ImpactNormal))
4168   Объявляет — const FVector PawnLocation = UpdatedComponentInput->GetPosition();
4169   Если (IsWithinEdgeTolerance(PawnLocation, Hit.ImpactPoint, Output.ScaledCapsuleHalfHeight))
4171     Возвращает true
4175 Возвращает false
```

<a id="sym-1319067"></a>

## FCharacterMovementComponentAsyncInput::ShouldRemainVertical

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4178 · function

```
bool FCharacterMovementComponentAsyncInput::ShouldRemainVertical(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4178–4182

```
4181 Возвращает IsMovingOnGround(Output) || IsFalling(Output)
```

<a id="sym-1319068"></a>

## FCharacterMovementComponentAsyncInput::CanAttemptJump

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4184 · function

```
bool FCharacterMovementComponentAsyncInput::CanAttemptJump(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4184–4189

```
4186 Возвращает IsJumpAllowed() && !Output.bWantsToCrouch && (IsMovingOnGround(Output) || IsFalling(Output))
```

<a id="sym-1319069"></a>

## FCharacterMovementComponentAsyncInput::DoJump

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4191 · function

```
bool FCharacterMovementComponentAsyncInput::DoJump(bool bReplayingMoves,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4191–4205

```
4193 Если (/*CharacterOwner &&*/ CharacterInput->CanJump(*this, Output))
4196   Если (!bConstrainToPlane || FMath::Abs(PlaneConstraintNormal.Z) != 1.f)
4198     Записывает в Output.Velocity.Z значение FMath::Max(Output.Velocity.Z, JumpZVelocity)
4199     Вызывает SetMovementMode(MOVE_Falling, Output)
4200     Возвращает true
4204 Возвращает false
```

<a id="sym-1319070"></a>

## FCharacterMovementComponentAsyncInput::IsJumpAllowed

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4207 · function

```
bool FCharacterMovementComponentAsyncInput::IsJumpAllowed() const
```

AST · строки 4207–4210

```
4209 Возвращает bNavAgentPropsCanJump && bMovementStateCanJump
```

<a id="sym-1319071"></a>

## FCharacterMovementComponentAsyncInput::GetMaxSpeed

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4217 · function

```
float FCharacterMovementComponentAsyncInput::GetMaxSpeed(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4217–4236

```
4219 Выбор ветви — switch (Output.MovementMode)
4221   Ветка MOVE_Walking
4222   Ветка MOVE_NavWalking
4223     Возвращает IsCrouching(Output) ? MaxWalkSpeedCrouched : MaxWalkSpeed
4224   Ветка MOVE_Falling
4225     Возвращает MaxWalkSpeed
4226   Ветка MOVE_Swimming
4227     Возвращает MaxSwimSpeed
4228   Ветка MOVE_Flying
4229     Возвращает MaxFlySpeed
4230   Ветка MOVE_Custom
4231     Возвращает MaxCustomMovementSpeed
4232   Ветка MOVE_None
4233   Ветка default
4234     Возвращает 0.f
```

<a id="sym-1319072"></a>

## FCharacterMovementComponentAsyncInput::IsCrouching

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4238 · function

```
bool FCharacterMovementComponentAsyncInput::IsCrouching(const FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4238–4241

```
4240 Возвращает Output.bIsCrouched
```

<a id="sym-1319073"></a>

## FCharacterMovementComponentAsyncInput::IsFalling

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4243 · function

```
bool FCharacterMovementComponentAsyncInput::IsFalling(const FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4243–4246

```
4245 Возвращает (Output.MovementMode == MOVE_Falling)
```

<a id="sym-1319074"></a>

## FCharacterMovementComponentAsyncInput::IsFlying

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4248 · function

```
bool FCharacterMovementComponentAsyncInput::IsFlying(const FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4248–4251

```
4250 Возвращает (Output.MovementMode == MOVE_Flying)
```

<a id="sym-1319075"></a>

## FCharacterMovementComponentAsyncInput::IsMovingOnGround

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4253 · function

```
bool FCharacterMovementComponentAsyncInput::IsMovingOnGround(const FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4253–4256

```
4255 Возвращает ((Output.MovementMode == MOVE_Walking) || (Output.MovementMode == MOVE_NavWalking))
```

<a id="sym-1319076"></a>

## FCharacterMovementComponentAsyncInput::IsExceedingMaxSpeed

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4258 · function

```
bool FCharacterMovementComponentAsyncInput::IsExceedingMaxSpeed(float MaxSpeed,const FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4258–4266

```
4260 Записывает в MaxSpeed значение FMath::Max(0.f, MaxSpeed)
4261 Объявляет — const float MaxSpeedSquared = FMath::Square(MaxSpeed);
4264 Объявляет — const float OverVelocityPercent = 1.01f;
4265 Возвращает (Output.Velocity.SizeSquared() > MaxSpeedSquared * OverVelocityPercent)
```

<a id="sym-1319077"></a>

## FCharacterMovementComponentAsyncInput::ComputeOrientToMovementRotation

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4268 · function

```
FRotator FCharacterMovementComponentAsyncInput::ComputeOrientToMovementRotation(const FRotator & CurrentRotation,float DeltaTime,FRotator & DeltaRotation,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4268–4284

```
4270 Если (Output.Acceleration.SizeSquared() < UE_KINDA_SMALL_NUMBER)
4273   Если (Output.bHasRequestedVelocity && Output.RequestedVelocity.SizeSquared() > UE_KINDA_SMALL_NUMBER)
4275     Возвращает Output.RequestedVelocity.GetSafeNormal().Rotation()
4279   Возвращает CurrentRotation
4283 Возвращает Output.Acceleration.GetSafeNormal().Rotation()
```

<a id="sym-1319078"></a>

## FCharacterMovementComponentAsyncInput::RestorePreAdditiveRootMotionVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4286 · function

```
void FCharacterMovementComponentAsyncInput::RestorePreAdditiveRootMotionVelocity(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4286–4304

```
4290 Если (Output.bIsAdditiveVelocityApplied)
4301   Записывает в Output.Velocity значение Output.LastPreAdditiveVelocity
4302   Записывает в Output.bIsAdditiveVelocityApplied значение false
```

<a id="sym-1319079"></a>

## FCharacterMovementComponentAsyncInput::ApplyRootMotionToVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4306 · function

```
void FCharacterMovementComponentAsyncInput::ApplyRootMotionToVelocity(float deltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4306–4366

```
4309 Если (RootMotion.bHasAnimRootMotion && deltaTime > 0.f)
4311   Записывает в Output.Velocity значение ConstrainAnimRootMotionVelocity(Output.AnimRootMotionVelocity, Output.Velocity, Output)
4312   Завершает вызов без значения
4315 Объявляет — const FVector OldVelocity = Output.Velocity;
4317 Объявляет — bool bAppliedRootMotion = false;
4320 Если (RootMotion.bHasOverrideRootMotion)
4322   Записывает в Output.Velocity значение RootMotion.OverrideVelocity
4323   Записывает в bAppliedRootMotion значение true
4325   Ветка препроцессора — #if ROOT_MOTION_DEBUG
4326     Если (RootMotionSourceDebug::CVarDebugRootMotionSources.GetValueOnGameThread() == 1)
4328       Объявляет — FString AdjustedDebugString = FString::Printf(TEXT("ApplyRootMotionToVelocity HasOverrideVelocity Velocity(%s)"), *Output.Velocity.ToCompactString());
4336 Если (RootMotion.bHasAdditiveRootMotion)
4338   Записывает в Output.LastPreAdditiveVelocity значение Output.Velocity
4339   Обновляет Output.Velocity операцией += с RootMotion.AdditiveVelocity
4341   Записывает в Output.bIsAdditiveVelocityApplied значение true
4342   Записывает в bAppliedRootMotion значение true
4346 Объявляет — const FVector AppliedVelocityDelta = Output.Velocity - OldVelocity;
4347 Если (bAppliedRootMotion && AppliedVelocityDelta.Z != 0.f && IsMovingOnGround(Output))
4349   Объявляет — float LiftoffBound;
4350   Если (RootMotion.bUseSensitiveLiftoff)
4353     Записывает в LiftoffBound значение UE_SMALL_NUMBER
4355   Иначе
4358     Записывает в LiftoffBound значение FMath::Max(GravityZ * deltaTime, UE_SMALL_NUMBER)
4361   Если (AppliedVelocityDelta.Z > LiftoffBound)
4363     Вызывает SetMovementMode(MOVE_Falling, Output)
```

<a id="sym-1319080"></a>

## FCharacterMovementComponentAsyncInput::ConstrainAnimRootMotionVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4368 · function

```
FVector FCharacterMovementComponentAsyncInput::ConstrainAnimRootMotionVelocity(const FVector & RootMotionVelocity,const FVector & CurrentVelocity,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4368–4379

```
4370 Объявляет — FVector Result = RootMotionVelocity;
4373 Если (IsFalling(Output))
4375   Записывает в Result.Z значение CurrentVelocity.Z
4378 Возвращает Result
```

<a id="sym-1319081"></a>

## FCharacterMovementComponentAsyncInput::CalcAnimRootMotionVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4381 · function

```
FVector FCharacterMovementComponentAsyncInput::CalcAnimRootMotionVelocity(const FVector & RootMotionDeltaMove,float DeltaSeconds,const FVector & CurrentVelocity) const
```

AST · строки 4381–4392

```
4383 Если (ensure(DeltaSeconds > 0.f))
4385   Объявляет — FVector RootMotionVelocity = RootMotionDeltaMove / DeltaSeconds;
4386   Возвращает RootMotionVelocity
4388 Иначе
4390   Возвращает CurrentVelocity
```

<a id="sym-1319082"></a>

## FCharacterMovementComponentAsyncInput::GetAirControl

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4394 · function

```
FVector FCharacterMovementComponentAsyncInput::GetAirControl(float DeltaTime,float TickAirControl,const FVector & FallAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4394–4403

```
4397 Если (TickAirControl != 0.f)
4399   Записывает в TickAirControl значение BoostAirControl(DeltaTime, TickAirControl, FallAcceleration, Output)
4402 Возвращает TickAirControl * FallAcceleration
```

<a id="sym-1319083"></a>

## FCharacterAsyncInput::FaceRotation

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4405 · function

```
void FCharacterAsyncInput::FaceRotation(FRotator NewControlRotation,float DeltaTime,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4405–4435

```
4408 Если (bUseControllerRotationPitch || bUseControllerRotationYaw || bUseControllerRotationRoll)
4410   Объявляет — FRotator& CurrentRotation = Output.CharacterOutput->Rotation;
4411   Если (!bUseControllerRotationPitch)
4413     Записывает в NewControlRotation.Pitch значение CurrentRotation.Pitch
4416   Если (!bUseControllerRotationYaw)
4418     Записывает в NewControlRotation.Yaw значение CurrentRotation.Yaw
4421   Если (!bUseControllerRotationRoll)
4423     Записывает в NewControlRotation.Roll значение CurrentRotation.Roll
4433   Записывает в CurrentRotation значение NewControlRotation
```

<a id="sym-1319084"></a>

## FCharacterAsyncInput::CheckJumpInput

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4438 · function

```
void FCharacterAsyncInput::CheckJumpInput(float DeltaSeconds,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4438–4467

```
4440 Записывает в Output.CharacterOutput->JumpCurrentCountPreJump значение Output.CharacterOutput->JumpCurrentCount
4442 Если (Output.CharacterOutput->bPressedJump)
4446   Объявляет — const bool bFirstJump = Output.CharacterOutput->JumpCurrentCount == 0;
4447   Если (bFirstJump && Input.IsFalling(Output))
4449     Операция — Output.CharacterOutput->JumpCurrentCount++
4453   Объявляет — const bool bDidJump = CanJump(Input, Output) && Input.DoJump(/*bClientUpdating*/false, Output);
4454   Если (bDidJump)
4457     Если (!Output.CharacterOutput->bWasJumping)
4459       Операция — Output.CharacterOutput->JumpCurrentCount++
4460       Записывает в Output.CharacterOutput->JumpForceTimeRemaining значение JumpMaxHoldTime
4465   Записывает в Output.CharacterOutput->bWasJumping значение bDidJump
```

<a id="sym-1319085"></a>

## FCharacterAsyncInput::ClearJumpInput

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4469 · function

```
void FCharacterAsyncInput::ClearJumpInput(float DeltaSeconds,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4469–4488

```
4471 Если (Output.CharacterOutput->bPressedJump)
4473   Обновляет Output.CharacterOutput->JumpKeyHoldTime операцией += с DeltaSeconds
4477   Если (Output.CharacterOutput->JumpKeyHoldTime >= JumpMaxHoldTime)
4479     Записывает в Output.CharacterOutput->bClearJumpInput значение true
4480     Записывает в Output.CharacterOutput->bPressedJump значение false
4483 Иначе
4485   Записывает в Output.CharacterOutput->JumpForceTimeRemaining значение 0.0f
4486   Записывает в Output.CharacterOutput->bWasJumping значение false
```

<a id="sym-1319086"></a>

## FCharacterAsyncInput::CanJump

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4490 · function

```
bool FCharacterAsyncInput::CanJump(const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4490–4524

```
4493 Объявляет — bool bCanJump = !Output.bIsCrouched;
4496 Обновляет bCanJump операцией &= с Input.CanAttemptJump(Output)
4498 Если (bCanJump)
4501   Если (!Output.CharacterOutput->bWasJumping || Input.CharacterInput->JumpMaxHoldTime <= 0.0f)
4503     Если (Output.CharacterOutput->JumpCurrentCount == 0 && Input.IsFalling(Output))
4505       Записывает в bCanJump значение Output.CharacterOutput->JumpCurrentCount + 1 < Input.CharacterInput->JumpMaxCount
4507     Иначе
4509       Записывает в bCanJump значение Output.CharacterOutput->JumpCurrentCount < Input.CharacterInput->JumpMaxCount
4512   Иначе
4517     Объявляет — const bool bJumpKeyHeld = (Output.CharacterOutput->bPressedJump && Output.CharacterOutput->JumpKeyHoldTime < Input.CharacterInput->JumpMaxHoldTime);
4518     Записывает в bCanJump значение bJumpKeyHeld && ((Output.CharacterOutput->JumpCurrentCount < Input.CharacterInput->JumpMaxCount) || (Output.CharacterOutput->bWasJumping && Output.CharacterOutput->JumpCurrentCount == Input.CharacterInput->JumpMaxCount))
4523 Возвращает bCanJump
```

<a id="sym-1319087"></a>

## FCharacterAsyncInput::ResetJumpState

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4526 · function

```
void FCharacterAsyncInput::ResetJumpState(const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 4526–4543

```
4528 Если (Output.CharacterOutput->bPressedJump == true)
4530   Записывает в Output.CharacterOutput->bClearJumpInput значение true
4533 Записывает в Output.CharacterOutput->bPressedJump значение false
4534 Записывает в Output.CharacterOutput->bWasJumping значение false
4535 Записывает в Output.CharacterOutput->JumpKeyHoldTime значение 0.0f
4536 Записывает в Output.CharacterOutput->JumpForceTimeRemaining значение 0.0f
4538 Если (!Input.IsFalling(Output))
4540   Записывает в Output.CharacterOutput->JumpCurrentCount значение 0
4541   Записывает в Output.CharacterOutput->JumpCurrentCountPreJump значение 0
```

<a id="sym-1319088"></a>

## FCharacterAsyncInput::OnMovementModeChanged

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4545 · function

```
void FCharacterAsyncInput::OnMovementModeChanged(EMovementMode PrevMovementMode,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output,uint8 PreviousCustomMode)
```

AST · строки 4545–4562

```
4547 Если (!Output.CharacterOutput->bPressedJump || !Input.IsFalling(Output))
4549   Вызывает ResetJumpState(Input, Output)
```

<a id="sym-1319089"></a>

## FCharacterMovementComponentAsyncCallback::GetFNameForStatId

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4564 · function

```
FName FCharacterMovementComponentAsyncCallback::GetFNameForStatId() const
```

AST · строки 4564–4568

```
4566 Объявляет — const static FLazyName StaticName("FCharacterMovementComponentAsyncCallback");
4567 Возвращает StaticName
```

<a id="sym-1319090"></a>

## FCharacterMovementComponentAsyncCallback::OnPreSimulate_Internal

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4570 · function

```
void FCharacterMovementComponentAsyncCallback::OnPreSimulate_Internal()
```

AST · строки 4570–4573

```
4572 Вызывает PreSimulateImpl<FCharacterMovementComponentAsyncInput, FCharacterMovementComponentAsyncOutput>(*this)
```

<a id="sym-1319091"></a>

## FCharacterMovementComponentAsyncOutput::Copy

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4575 · function

```
void FCharacterMovementComponentAsyncOutput::Copy(const FCharacterMovementComponentAsyncOutput & Value)
```

AST · строки 4575–4632

```
4577 Записывает в bIsValid значение Value.bIsValid
4579 Записывает в bWasSimulatingRootMotion значение Value.bWasSimulatingRootMotion
4580 Записывает в MovementMode значение Value.MovementMode
4581 Записывает в GroundMovementMode значение Value.GroundMovementMode
4582 Записывает в CustomMovementMode значение Value.CustomMovementMode
4583 Записывает в Acceleration значение Value.Acceleration
4584 Записывает в AnalogInputModifier значение Value.AnalogInputModifier
4585 Записывает в LastUpdateLocation значение Value.LastUpdateLocation
4586 Записывает в LastUpdateRotation значение Value.LastUpdateRotation
4587 Записывает в LastUpdateVelocity значение Value.LastUpdateVelocity
4588 Записывает в bForceNextFloorCheck значение Value.bForceNextFloorCheck
4589 Записывает в Velocity значение Value.Velocity
4590 Записывает в LastPreAdditiveVelocity значение Value.LastPreAdditiveVelocity
4591 Записывает в bIsAdditiveVelocityApplied значение Value.bIsAdditiveVelocityApplied
4592 Записывает в bDeferUpdateBasedMovement значение Value.bDeferUpdateBasedMovement
4593 Записывает в MoveComponentFlags значение Value.MoveComponentFlags
4594 Записывает в PendingForceToApply значение Value.PendingForceToApply
4595 Записывает в PendingImpulseToApply значение Value.PendingImpulseToApply
4596 Записывает в PendingLaunchVelocity значение Value.PendingLaunchVelocity
4597 Записывает в bCrouchMaintainsBaseLocation значение Value.bCrouchMaintainsBaseLocation
4598 Записывает в bJustTeleported значение Value.bJustTeleported
4599 Записывает в ScaledCapsuleRadius значение Value.ScaledCapsuleRadius
4600 Записывает в ScaledCapsuleHalfHeight значение Value.ScaledCapsuleHalfHeight
4601 Записывает в bIsCrouched значение Value.bIsCrouched
4602 Записывает в bWantsToCrouch значение Value.bWantsToCrouch
4603 Записывает в bMovementInProgress значение Value.bMovementInProgress
4604 Записывает в CurrentFloor значение Value.CurrentFloor
4605 Записывает в bHasRequestedVelocity значение Value.bHasRequestedVelocity
4606 Записывает в bRequestedMoveWithMaxSpeed значение Value.bRequestedMoveWithMaxSpeed
4607 Записывает в RequestedVelocity значение Value.RequestedVelocity
4608 Записывает в LastUpdateRequestedVelocity значение Value.LastUpdateRequestedVelocity
4609 Записывает в NumJumpApexAttempts значение Value.NumJumpApexAttempts
4610 Записывает в AnimRootMotionVelocity значение Value.AnimRootMotionVelocity
4611 Записывает в bShouldApplyDeltaToMeshPhysicsTransforms значение Value.bShouldApplyDeltaToMeshPhysicsTransforms
4612 Записывает в DeltaPosition значение Value.DeltaPosition
4613 Записывает в DeltaQuat значение Value.DeltaQuat
4614 Записывает в DeltaTime значение Value.DeltaTime
4615 Записывает в OldVelocity значение Value.OldVelocity
4616 Записывает в OldLocation значение Value.OldLocation
4617 Записывает в ModifiedRotationRate значение Value.ModifiedRotationRate
4618 Записывает в bUsingModifiedRotationRate значение Value.bUsingModifiedRotationRate
4622 Записывает в bShouldDisablePostPhysicsTick значение Value.bShouldDisablePostPhysicsTick
4623 Записывает в bShouldEnablePostPhysicsTick значение Value.bShouldEnablePostPhysicsTick
4624 Записывает в bShouldAddMovementBaseTickDependency значение Value.bShouldAddMovementBaseTickDependency
4625 Записывает в bShouldRemoveMovementBaseTickDependency значение Value.bShouldRemoveMovementBaseTickDependency
4627 Записывает в NewMovementBase значение Value.NewMovementBase
4628 Записывает в NewMovementBaseOwner значение Value.NewMovementBaseOwner
4630 Записывает в UpdatedComponentOutput значение Value.UpdatedComponentOutput
4631 Записывает в *CharacterOutput значение *Value.CharacterOutput
```

<a id="sym-1319092"></a>

## FCharacterMovementComponentAsyncOutput::GetDeltaRotation

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4634 · function

```
FRotator FCharacterMovementComponentAsyncOutput::GetDeltaRotation(const FRotator & InRotationRate,float InDeltaTime)
```

AST · строки 4634–4637

```
4636 Возвращает FRotator(GetAxisDeltaRotation(InRotationRate.Pitch, InDeltaTime), GetAxisDeltaRotation(InRotationRate.Yaw, InDeltaTime), GetAxisDeltaRotation(InRotationRate.Roll, InDeltaTime))
```

<a id="sym-1319093"></a>

## FCharacterMovementComponentAsyncOutput::GetAxisDeltaRotation

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 4639 · function

```
float FCharacterMovementComponentAsyncOutput::GetAxisDeltaRotation(float InAxisRotationRate,float InDeltaTime)
```

AST · строки 4639–4643

```
4642 Возвращает (InAxisRotationRate >= 0.f) ? FMath::Min(InAxisRotationRate * InDeltaTime, 360.f) : 360.f
```

<a id="sym-1319094"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChartCreation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1319095"></a>

## FDumpFPSChartToEndpoint::FillOutMemberStats

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 89 · function

```
void FDumpFPSChartToEndpoint::FillOutMemberStats()
```

AST · строки 89–108

```
92 Вызывает FPlatformMisc::GetOSVersions(/*out*/ OSMajor, /*out*/ OSMinor)
93 Вызывает OSMajor.TrimStartAndEndInline()
94 Вызывает OSMinor.TrimStartAndEndInline()
97 Записывает в CPUVendor значение FPlatformMisc::GetCPUVendor().TrimStartAndEnd()
98 Записывает в CPUBrand значение FPlatformMisc::GetCPUBrand().TrimStartAndEnd()
99 Записывает в DesktopGPUBrand значение FPlatformMisc::GetPrimaryGPUBrand().TrimStartAndEnd()
100 Записывает в ActualGPUBrand значение GRHIAdapterName.TrimStartAndEnd()
103 Объявляет — UGameUserSettings* UserSettingsObj = GEngine->GetGameUserSettings();
104 Вызывает check(UserSettingsObj)
105 Записывает в ScalabilityQuality значение UserSettingsObj->ScalabilityQuality
106 Записывает в GameResolution значение UserSettingsObj->GetScreenResolution()
107 Записывает в WindowMode значение LexToString(UserSettingsObj->GetFullscreenMode())
```

<a id="sym-1319096"></a>

## FDumpFPSChartToEndpoint::HandleHitchBucket

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 110 · function

```
void FDumpFPSChartToEndpoint::HandleHitchBucket(const FHistogram & HitchHistogram,int32 BucketIndex)
```

AST · строки 110–126

```
112 Объявляет — const double LowerBound = HitchHistogram.GetBinLowerBound(BucketIndex);
113 Объявляет — const double UpperBound = HitchHistogram.GetBinUpperBound(BucketIndex);
115 Объявляет — FString RangeName;
116 Если (UpperBound == FLT_MAX)
118   Записывает в RangeName значение FString::Printf(TEXT("%0.2fs - inf"), LowerBound)
120 Иначе
122   Записывает в RangeName значение FString::Printf(TEXT("%0.2fs - %0.2fs"), LowerBound, UpperBound)
125 Вызывает PrintToEndpoint(FString::Printf(TEXT("Bucket: %s  Count: %i  Time: %.2f s"), *RangeName, HitchHistogram.GetBinObservationsCount(BucketIndex), HitchHistogram.GetBinObservationsSum(BucketIndex)))
```

<a id="sym-1319097"></a>

## FDumpFPSChartToEndpoint::HandleHitchSummary

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 128 · function

```
void FDumpFPSChartToEndpoint::HandleHitchSummary(int32 TotalHitchCount,double TotalTimeSpentInHitchBuckets)
```

AST · строки 128–144

```
130 Вызывает PrintToEndpoint(FString::Printf(TEXT("Total hitch count:  %i"), TotalHitchCount))
131 Вызывает PrintToEndpoint(FString::Printf(TEXT("Total hitch time:  %.2f s (%0.2f %%)"), TotalTimeSpentInHitchBuckets, Chart.GetPercentHitchTime()))
133 Объявляет — const double ReciprocalNumHitches = (TotalHitchCount > 0) ? (1.0 / (double)TotalHitchCount) : 0.0;
134 Вызывает PrintToEndpoint(FString::Printf(TEXT("Hitch frames bound by game thread:  %i  (%0.1f %%)"), Chart.TotalGameThreadBoundHitchCount, ReciprocalNumHitches * Chart.TotalGameThreadBoundHitchCount))
135 Вызывает PrintToEndpoint(FString::Printf(TEXT("Hitch frames bound by render thread:  %i  (%0.1f %%)"), Chart.TotalRenderThreadBoundHitchCount, ReciprocalNumHitches * Chart.TotalRenderThreadBoundHitchCount))
136 Вызывает PrintToEndpoint(FString::Printf(TEXT("Hitch frames bound by RHI thread:  %i  (%0.1f %%)"), Chart.TotalRHIThreadBoundHitchCount, ReciprocalNumHitches * Chart.TotalRHIThreadBoundHitchCount))
137 Вызывает PrintToEndpoint(FString::Printf(TEXT("Hitch frames bound by GPU:  %i  (%0.1f %%)"), Chart.TotalGPUBoundHitchCount, ReciprocalNumHitches * Chart.TotalGPUBoundHitchCount))
138 Вызывает PrintToEndpoint(FString::Printf(TEXT("Hitches / min:  %.2f"), Chart.GetAvgHitchesPerMinute()))
140 Если (TotalHitchCount > 0)
142   Вызывает PrintToEndpoint(FString::Printf(TEXT("Avg. hitch frame length:  %.2f s"), Chart.GetAvgHitchFrameLength()))
```

<a id="sym-1319098"></a>

## FDumpFPSChartToEndpoint::HandleFPSThreshold

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 146 · function

```
void FDumpFPSChartToEndpoint::HandleFPSThreshold(int32 TargetFPS,float PctMissedFrames)
```

AST · строки 146–149

```
148 Вызывает PrintToEndpoint(FString::Printf(TEXT("  Target %d FPS: %.2f %% syncs missed"), TargetFPS, PctMissedFrames))
```

<a id="sym-1319099"></a>

## FDumpFPSChartToEndpoint::HandleDynamicResThreshold

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 151 · function

```
void FDumpFPSChartToEndpoint::HandleDynamicResThreshold(int32 TargetScreenPercentage,float PctTimeAbove)
```

AST · строки 151–154

```
153 Вызывает PrintToEndpoint(FString::Printf(TEXT("DynamicRes above %d%% : %.2f%% of frames"), TargetScreenPercentage, PctTimeAbove))
```

<a id="sym-1319100"></a>

## FDumpFPSChartToEndpoint::HandleBasicStats

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 157 · function

```
void FDumpFPSChartToEndpoint::HandleBasicStats()
```

AST с фрагментами · строки 157–211

```
159 Вызывает PrintToEndpoint(FString::Printf(TEXT("--- Begin : FPS chart dump for level '%s'"), *MapName))
161 Вызывает PrintToEndpoint(FString::Printf(TEXT("Dumping FPS chart at %s using build %s in config %s built from changelist %i"), *FDateTime::Now().ToString(), FApp::GetBuildVersion(), LexToString(FApp::GetBuildConfiguration()), GetChangeListNumberForPerfTesting()))
163 Вызывает PrintToEndpoint(TEXT("Machine info:"))
164 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tOS: %s %s"), *OSMajor, *OSMinor))
165 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tCPU: %s %s"), *CPUVendor, *CPUBrand))
166 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tDeviceProfile: %s"), *DeviceProfileName))
168 Объявляет — FString CompositeGPUString = FString::Printf(TEXT("\tGPU: %s"), *ActualGPUBrand);
169 Если (ActualGPUBrand != DesktopGPUBrand)
171   Обновляет CompositeGPUString операцией += с FString::Printf(TEXT(" (desktop adapter %s)"), *DesktopGPUBrand)
173 Вызывает PrintToEndpoint(CompositeGPUString)
175 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tResolution Quality: %.2f"), ScalabilityQuality.ResolutionQuality))
176 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tView Distance Quality: %d"), ScalabilityQuality.ViewDistanceQuality))
177 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tAnti-Aliasing Quality: %d"), ScalabilityQuality.AntiAliasingQuality))
178 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tShadow Quality: %d"), ScalabilityQuality.ShadowQuality))
179 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tGlobal Illumination Quality: %d"), ScalabilityQuality.GlobalIlluminationQuality))
180 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tReflection Quality: %d"), ScalabilityQuality.ReflectionQuality))
181 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tPost-Process Quality: %d"), ScalabilityQuality.PostProcessQuality))
182 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tTexture Quality: %d"), ScalabilityQuality.TextureQuality))
183 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tEffects Quality: %d"), ScalabilityQuality.EffectsQuality))
184 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tFoliage Quality: %d"), ScalabilityQuality.FoliageQuality))
185 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tHair Quality: %d"), ScalabilityQuality.ShadingQuality))
187 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tWindow Mode: %s"), *WindowMode))
188 Вызывает PrintToEndpoint(FString::Printf(TEXT("\tResolution: %dx%d"), GameResolution.X, GameResolution.Y))
190 Вызывает PrintToEndpoint(FString::Printf(TEXT("%" INT64_FMT " frames collected over %4.2f seconds, disregarding %4.2f seconds (%d frames) for a %4.2f FPS average"), Chart.GetNumFrames(), WallClockTimeFromStartOfCharting, Chart.TimeDisregarded, Chart.FramesDisregarded, Chart.GetAverageFramerate()))
196 Вызывает PrintToEndpoint(FString::Printf(TEXT("Average GPU frametime: %4.2f ms"), AvgGPUFrameTime))
197 Вызывает PrintToEndpoint(FString::Printf(TEXT("Average RenderThread frametime: %4.2f ms"), AvgRenderThreadFrameTime))
198 Вызывает PrintToEndpoint(FString::Printf(TEXT("Average GameThread frametime: %4.2f ms"), AvgGameThreadFrameTime))
200 Вызывает PrintToEndpoint(FString::Printf(TEXT("Total time spent flushing async loading: %4.2f ms"), TotalFlushAsyncLoadingTimeInMS))
201 Вызывает PrintToEndpoint(FString::Printf(TEXT("Total flushing async loading calls: %d"), TotalFlushAsyncLoadingCalls))
202 Вызывает PrintToEndpoint(FString::Printf(TEXT("Max flush async loading time: %4.2f ms"), MaxFlushAsyncLoadingTimeInMS))
203 Вызывает PrintToEndpoint(FString::Printf(TEXT("Average flush async loading time: %4.2f ms"), AvgFlushAsyncLoadingTimeInMS))
205 Вызывает PrintToEndpoint(FString::Printf(TEXT("Total sync loads: %d"), TotalSyncLoadCount))
207 Вызывает PrintToEndpoint(FString::Printf(TEXT("BoundGameThreadPct: %4.2f"), BoundGameThreadPct))
208 Вызывает PrintToEndpoint(FString::Printf(TEXT("BoundRenderThreadPct: %4.2f"), BoundRenderThreadPct))
209 Вызывает PrintToEndpoint(FString::Printf(TEXT("BoundGPUPct: %4.2f"), BoundGPUPct))
210 Вызывает PrintToEndpoint(FString::Printf(TEXT("ExcludeIdleTime: %d"), GFPSChartExcludeIdleTime.GetValueOnGameThread()))
```

<a id="sym-1319101"></a>

## FDumpFPSChartToEndpoint::DumpChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 213 · function

```
void FDumpFPSChartToEndpoint::DumpChart(double InWallClockTimeFromStartOfCharting,FString InMapName,FString InDeviceProfileName)
```

AST · строки 213–287

```
215 Вызывает FillOutMemberStats()
217 Объявляет — double TotalTime = Chart.GetTotalTime();
218 Записывает в WallClockTimeFromStartOfCharting значение InWallClockTimeFromStartOfCharting
219 Объявляет — int32 NumFrames = (int32)Chart.GetNumFrames();
220 Записывает в MapName значение MoveTemp(InMapName)
221 Записывает в DeviceProfileName значение MoveTemp(InDeviceProfileName)
223 Если (TotalTime > WallClockTimeFromStartOfCharting)
225   Вызывает UE_LOGF(LogChartCreation, Log, "Weirdness: wall clock time (%f) is smaller than total frame time (%f)", WallClockTimeFromStartOfCharting, TotalTime)
228 Записывает в AvgGPUFrameTime значение float((Chart.TotalFrameTime_GPU / NumFrames)*1000.0)
229 Записывает в AvgRenderThreadFrameTime значение float((Chart.TotalFrameTime_RenderThread / NumFrames)*1000.0)
230 Записывает в AvgGameThreadFrameTime значение float((Chart.TotalFrameTime_GameThread / NumFrames)*1000.0)
232 Записывает в TotalFlushAsyncLoadingTimeInMS значение Chart.TotalFlushAsyncLoadingTime * 1000.0
233 Записывает в TotalFlushAsyncLoadingCalls значение Chart.TotalFlushAsyncLoadingCalls
234 Записывает в MaxFlushAsyncLoadingTimeInMS значение Chart.MaxFlushAsyncLoadingTime * 1000.0
235 Записывает в AvgFlushAsyncLoadingTimeInMS значение (TotalFlushAsyncLoadingCalls > 0) ? (TotalFlushAsyncLoadingTimeInMS / TotalFlushAsyncLoadingCalls) : 0
237 Записывает в TotalSyncLoadCount значение Chart.TotalSyncLoadCount
239 Записывает в BoundGameThreadPct значение (float(Chart.NumFramesBound_GameThread) / float(NumFrames))*100.0f
240 Записывает в BoundRenderThreadPct значение (float(Chart.NumFramesBound_RenderThread) / float(NumFrames))*100.0f
241 Записывает в BoundGPUPct значение (float(Chart.NumFramesBound_GPU) / float(NumFrames))*100.0f
244 Вызывает HandleBasicStats()
247 Цикл — for (int32 ThresholdIndex = 0; ThresholdIndex < GTargetFrameRatesForSummary.Num(); ++ThresholdIndex)
249   Объявляет — const int32 TargetFPS = GTargetFrameRatesForSummary[ThresholdIndex];
251   Объявляет — const float PctMissedFrames = (float)Chart.GetPercentMissedVSync(TargetFPS);
253   Вызывает HandleFPSThreshold(TargetFPS, PctMissedFrames)
258 Вызывает PrintToEndpoint(FString::Printf(TEXT("--- Begin : Hitch chart dump for level '%s'"), *MapName))
260 Цикл — for (int32 NumBins = Chart.HitchTimeHistogram.GetNumBins(), BinIndex = 0; BinIndex < NumBins; ++BinIndex)
262   Вызывает HandleHitchBucket(Chart.HitchTimeHistogram, BinIndex)
265 Объявляет — const double TotalTimeSpentInHitchBuckets = Chart.GetTotalHitchFrameTime();
266 Объявляет — const int32 TotalHitchCount = Chart.GetNumHitches();
268 Вызывает HandleHitchSummary(TotalHitchCount, TotalTimeSpentInHitchBuckets)
270 Вызывает PrintToEndpoint(TEXT("--- End"))
273 Цикл — for (int32 NumBins = Chart.DynamicResHistogram.GetNumBins(), BinIndex = 0; BinIndex < NumBins; ++BinIndex)
276   Объявляет — int32 ChartEntryCount = 0;
277   Цикл — for (int BinIndex2 = BinIndex; BinIndex2 < NumBins; BinIndex2++)
279     Обновляет ChartEntryCount операцией += с Chart.DynamicResHistogram.GetBinObservationsCount(BinIndex2)
281   Объявляет — const double MinScreenPercentage = Chart.DynamicResHistogram.GetBinLowerBound(BinIndex);
283   Объявляет — float PctTimeAbove = 100.0f * float(ChartEntryCount) / float(Chart.DynamicResHistogram.GetNumMeasurements());
285   Вызывает HandleDynamicResThreshold(MinScreenPercentage, PctTimeAbove)
```

<a id="sym-1319102"></a>

## FDumpFPSChartToAnalyticsArray::FDumpFPSChartToAnalyticsArray

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 294 · function

```
FDumpFPSChartToAnalyticsArray::FDumpFPSChartToAnalyticsArray(const FPerformanceTrackingChart & InChart,TArray<FAnalyticsEventAttribute> & InParamArray,bool bShouldIncludeClientHWInfo,bool bIncludeHistograms)
```

AST · строки 294–300

```
295 Инициализирует — : FDumpFPSChartToEndpoint(InChart) , ParamArray(InParamArray) , bIncludeClientHWInfo(bShouldIncludeClientHWInfo) , bIncludeHistogramInfo(bIncludeHistograms)
299 Пустое тело функции.
```

<a id="sym-1319103"></a>

## FDumpFPSChartToAnalyticsArray::PrintToEndpoint

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 307 · function

```
void FDumpFPSChartToAnalyticsArray::PrintToEndpoint(const FString & Text)
```

AST · строки 307–309

```
308 Пустое тело функции.
```

<a id="sym-1319104"></a>

## FDumpFPSChartToAnalyticsArray::HandleHitchBucket

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 311 · function

```
void FDumpFPSChartToAnalyticsArray::HandleHitchBucket(const FHistogram & HitchHistogram,int32 BucketIndex)
```

AST · строки 311–332

```
313 Если (bIncludeHistogramInfo)
315   Объявляет — const double UpperBoundSecs = HitchHistogram.GetBinUpperBound(BucketIndex);
316   Объявляет — const int32 LowerBoundMS = (int32)(HitchHistogram.GetBinLowerBound(BucketIndex) * 1000.0);
317   Объявляет — const int32 UpperBoundMS = (int32)(UpperBoundSecs * 1000.0);
319   Объявляет — FString ParamNameBase;
320   Если (UpperBoundSecs == FLT_MAX)
322     Записывает в ParamNameBase значение FString::Printf(TEXT("Hitch_%i_Plus_Hitch"), LowerBoundMS)
324   Иначе
326     Записывает в ParamNameBase значение FString::Printf(TEXT("Hitch_%i_%i_Hitch"), LowerBoundMS, UpperBoundMS)
329   Вызывает ParamArray.Add(FAnalyticsEventAttribute(ParamNameBase + TEXT("Count"), HitchHistogram.GetBinObservationsCount(BucketIndex)))
330   Вызывает ParamArray.Add(FAnalyticsEventAttribute(ParamNameBase + TEXT("Time"), HitchHistogram.GetBinObservationsSum(BucketIndex)))
```

<a id="sym-1319105"></a>

## FDumpFPSChartToAnalyticsArray::HandleHitchSummary

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 335 · function

```
void FDumpFPSChartToAnalyticsArray::HandleHitchSummary(int32 TotalHitchCount,double TotalTimeSpentInHitchBuckets)
```

AST · строки 335–348

```
338 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TotalHitches"), TotalHitchCount))
339 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TotalGameBoundHitches"), Chart.TotalGameThreadBoundHitchCount))
340 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TotalRenderBoundHitches"), Chart.TotalRenderThreadBoundHitchCount))
341 Если (bIncludeClientHWInfo)
343   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TotalGPUBoundHitches"), Chart.TotalGPUBoundHitchCount))
345 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TotalTimeInHitchFrames"), TotalTimeSpentInHitchBuckets))
346 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("HitchesPerMinute"), Chart.GetAvgHitchesPerMinute()))
347 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PercentSpentHitching"), Chart.GetPercentHitchTime()))
```

<a id="sym-1319106"></a>

## FDumpFPSChartToAnalyticsArray::HandleFPSThreshold

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 350 · function

```
void FDumpFPSChartToAnalyticsArray::HandleFPSThreshold(int32 TargetFPS,float PctMissedFrames)
```

AST · строки 350–355

```
352 Объявляет — const FString ParamName = FString::Printf(TEXT("MVP%d"), TargetFPS);
353 Объявляет — const FString ParamValue = FString::Printf(TEXT("%4.2f"), PctMissedFrames);
354 Вызывает ParamArray.Add(FAnalyticsEventAttribute(ParamName, ParamValue))
```

<a id="sym-1319107"></a>

## FDumpFPSChartToAnalyticsArray::HandleDynamicResThreshold

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 357 · function

```
void FDumpFPSChartToAnalyticsArray::HandleDynamicResThreshold(int32 TargetScreenPercentage,float PctTimeAbove)
```

AST · строки 357–362

```
359 Объявляет — const FString ParamName = FString::Printf(TEXT("DynRes%dPlus"), TargetScreenPercentage);
360 Объявляет — const FString ParamValue = FString::Printf(TEXT("%4.2f"), PctTimeAbove);
361 Вызывает ParamArray.Add(FAnalyticsEventAttribute(ParamName, ParamValue))
```

<a id="sym-1319108"></a>

## FDumpFPSChartToAnalyticsArray::HandleBasicStats

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 364 · function

```
void FDumpFPSChartToAnalyticsArray::HandleBasicStats()
```

AST · строки 364–415

```
367 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ChangeList"), GetChangeListNumberForPerfTesting()))
368 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("BuildType"), LexToString(FApp::GetBuildConfiguration())))
369 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("DateStamp"), FDateTime::Now().ToString()))
371 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("OS"), FString::Printf(TEXT("%s %s"), *OSMajor, *OSMinor)))
372 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("CPU"), FString::Printf(TEXT("%s %s"), *CPUVendor, *CPUBrand)))
373 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("DeviceProfile"), DeviceProfileName))
375 Если (bIncludeClientHWInfo)
377   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("DesktopGPU"), DesktopGPUBrand))
378   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("GPUAdapter"), ActualGPUBrand))
380   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ResolutionQuality"), ScalabilityQuality.ResolutionQuality))
381   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ViewDistanceQuality"), ScalabilityQuality.ViewDistanceQuality))
382   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AntiAliasingQuality"), ScalabilityQuality.AntiAliasingQuality))
383   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ShadowQuality"), ScalabilityQuality.ShadowQuality))
384   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("GlobalIlluminationQuality"), ScalabilityQuality.GlobalIlluminationQuality))
385   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ReflectionQuality"), ScalabilityQuality.ReflectionQuality))
386   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PostProcessQuality"), ScalabilityQuality.PostProcessQuality))
387   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TextureQuality"), ScalabilityQuality.TextureQuality))
388   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("FXQuality"), ScalabilityQuality.EffectsQuality))
389   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("FoliageQuality"), ScalabilityQuality.FoliageQuality))
390   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ShadingQuality"), ScalabilityQuality.ShadingQuality))
391   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PercentGPUBound"), FString::Printf(TEXT("%4.2f"), BoundGPUPct)))
392   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AvgGPUTime"), FString::Printf(TEXT("%4.2f"), AvgGPUFrameTime)))
395 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AvgRenderThreadTime"), FString::Printf(TEXT("%4.2f"), AvgRenderThreadFrameTime)))
396 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AvgGameThreadTime"), FString::Printf(TEXT("%4.2f"), AvgGameThreadFrameTime)))
397 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AvgFPS"), FString::Printf(TEXT("%4.2f"), Chart.GetAverageFramerate())))
398 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AvgFrameTime"), FString::Printf(TEXT("%4.2f"), 1000.0f/Chart.GetAverageFramerate())))
399 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("TimeDisregarded"), FString::Printf(TEXT("%4.2f"), Chart.TimeDisregarded)))
400 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("FramesDisregarded"), FString::Printf(TEXT("%d"), Chart.FramesDisregarded)))
401 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Time"), FString::Printf(TEXT("%4.2f"), WallClockTimeFromStartOfCharting)))
402 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("FrameCount"), FString::Printf(TEXT("%i"), (int32)Chart.GetNumFrames())))
404 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("FlushAsyncLoadTime"), FString::Printf(TEXT("%4.2f"), TotalFlushAsyncLoadingTimeInMS)))
405 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("FlushAsyncLoadCalls"), FString::Printf(TEXT("%d"), TotalFlushAsyncLoadingCalls)))
406 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("MaxFlushAsyncLoadTime"), FString::Printf(TEXT("%4.2f"), MaxFlushAsyncLoadingTimeInMS)))
407 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("AvgFlushAsyncLoadTime"), FString::Printf(TEXT("%4.2f"), AvgFlushAsyncLoadingTimeInMS)))
409 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("SyncLoadCount"), FString::Printf(TEXT("%d"), TotalSyncLoadCount)))
411 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PercentGameThreadBound"), FString::Printf(TEXT("%4.2f"), BoundGameThreadPct)))
412 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("PercentRenderThreadBound"), FString::Printf(TEXT("%4.2f"), BoundRenderThreadPct)))
414 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ExcludeIdleTime"), FString::Printf(TEXT("%d"), GFPSChartExcludeIdleTime.GetValueOnGameThread())))
```

<a id="sym-1319109"></a>

## FDumpFPSChartToLogEndpoint::FDumpFPSChartToLogEndpoint

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 422 · function

```
FDumpFPSChartToLogEndpoint::FDumpFPSChartToLogEndpoint(const FPerformanceTrackingChart & InChart)
```

AST · строки 422–425

```
423 Инициализирует — : FDumpFPSChartToEndpoint(InChart)
424 Пустое тело функции.
```

<a id="sym-1319110"></a>

## FDumpFPSChartToLogEndpoint::PrintToEndpoint

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 427 · function

```
void FDumpFPSChartToLogEndpoint::PrintToEndpoint(const FString & Text)
```

Передаёт управление UE_LOGF с аргументами LogChartCreation, Log, "%ls", *Text. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает UE_LOGF(LogChartCreation, Log, "%ls", *Text)
```

<a id="sym-1319111"></a>

## FDumpFPSChartToFileEndpoint::FDumpFPSChartToFileEndpoint

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 440 · function

```
FDumpFPSChartToFileEndpoint::FDumpFPSChartToFileEndpoint(const FPerformanceTrackingChart & InChart,FArchive * InArchive)
```

AST · строки 440–444

```
441 Инициализирует — : FDumpFPSChartToEndpoint(InChart) , MyArchive(InArchive)
443 Пустое тело функции.
```

<a id="sym-1319112"></a>

## FDumpFPSChartToFileEndpoint::PrintToEndpoint

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 446 · function

```
void FDumpFPSChartToFileEndpoint::PrintToEndpoint(const FString & Text)
```

AST · строки 446–449

```
448 Вызывает MyArchive->Logf(TEXT("%s"), *Text)
```

<a id="sym-1319113"></a>

## FDumpFPSChartToHTMLEndpoint::FDumpFPSChartToHTMLEndpoint

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 460 · function

```
FDumpFPSChartToHTMLEndpoint::FDumpFPSChartToHTMLEndpoint(const FPerformanceTrackingChart & InChart,FString & InFPSChartRow)
```

AST · строки 460–464

```
461 Инициализирует — : FDumpFPSChartToEndpoint(InChart) , FPSChartRow(InFPSChartRow)
463 Пустое тело функции.
```

<a id="sym-1319114"></a>

## FDumpFPSChartToHTMLEndpoint::PrintToEndpoint

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 467 · function

```
void FDumpFPSChartToHTMLEndpoint::PrintToEndpoint(const FString & Text)
```

AST · строки 467–469

```
468 Пустое тело функции.
```

<a id="sym-1319115"></a>

## FDumpFPSChartToHTMLEndpoint::HandleHitchBucket

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 471 · function

```
void FDumpFPSChartToHTMLEndpoint::HandleHitchBucket(const FHistogram & HitchHistogram,int32 BucketIndex)
```

AST · строки 471–491

```
473 Объявляет — const double UpperBoundSecs = HitchHistogram.GetBinUpperBound(BucketIndex);
474 Объявляет — const int32 LowerBoundMS = (int32)(HitchHistogram.GetBinLowerBound(BucketIndex) * 1000.0);
475 Объявляет — const int32 UpperBoundMS = (int32)(UpperBoundSecs * 1000.0);
477 Объявляет — FString SrcToken;
478 Если (UpperBoundSecs == FLT_MAX)
480   Записывает в SrcToken значение FString::Printf(TEXT("TOKEN_HITCH_%i_PLUS"), LowerBoundMS)
482 Иначе
484   Записывает в SrcToken значение FString::Printf(TEXT("TOKEN_HITCH_%i_%i"), LowerBoundMS, UpperBoundMS)
487 Объявляет — const FString DstToken = FString::Printf(TEXT("%i"), HitchHistogram.GetBinObservationsCount(BucketIndex));
490 Записывает в FPSChartRow значение FPSChartRow.Replace(*SrcToken, *DstToken, ESearchCase::CaseSensitive)
```

<a id="sym-1319116"></a>

## FDumpFPSChartToHTMLEndpoint::HandleHitchSummary

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 493 · function

```
void FDumpFPSChartToHTMLEndpoint::HandleHitchSummary(int32 TotalHitchCount,double TotalTimeSpentInHitchBuckets)
```

AST · строки 493–500

```
495 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_HITCH_TOTAL"), *FString::Printf(TEXT("%i"), TotalHitchCount), ESearchCase::CaseSensitive)
496 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_HITCH_GAME_BOUND_COUNT"), *FString::Printf(TEXT("%i"), Chart.TotalGameThreadBoundHitchCount), ESearchCase::CaseSensitive)
497 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_HITCH_RENDER_BOUND_COUNT"), *FString::Printf(TEXT("%i"), Chart.TotalRenderThreadBoundHitchCount), ESearchCase::CaseSensitive)
498 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_HITCH_GPU_BOUND_COUNT"), *FString::Printf(TEXT("%i"), Chart.TotalGPUBoundHitchCount), ESearchCase::CaseSensitive)
499 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_HITCHES_PER_MIN"), *FString::Printf(TEXT("%.2f"), Chart.GetAvgHitchesPerMinute()), ESearchCase::CaseSensitive)
```

<a id="sym-1319117"></a>

## FDumpFPSChartToHTMLEndpoint::HandleFPSThreshold

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 502 · function

```
void FDumpFPSChartToHTMLEndpoint::HandleFPSThreshold(int32 TargetFPS,float PctMissedFrames)
```

AST · строки 502–507

```
504 Объявляет — const FString ParamName = FString::Printf(TEXT("TOKEN_MVP_%d"), TargetFPS);
505 Объявляет — const FString ParamValue = FString::Printf(TEXT("%4.2f"), PctMissedFrames);
506 Записывает в FPSChartRow значение FPSChartRow.Replace(*ParamName, *ParamValue, ESearchCase::CaseSensitive)
```

<a id="sym-1319118"></a>

## FDumpFPSChartToHTMLEndpoint::HandleDynamicResThreshold

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 509 · function

```
void FDumpFPSChartToHTMLEndpoint::HandleDynamicResThreshold(int32 TargetScreenPercentage,float PctTimeAbove)
```

AST · строки 509–514

```
511 Объявляет — const FString ParamName = FString::Printf(TEXT("TOKEN_DYNRES_%d_PLUS"), TargetScreenPercentage);
512 Объявляет — const FString ParamValue = FString::Printf(TEXT("%4.2f"), PctTimeAbove);
513 Записывает в FPSChartRow значение FPSChartRow.Replace(*ParamName, *ParamValue, ESearchCase::CaseSensitive)
```

<a id="sym-1319119"></a>

## FDumpFPSChartToHTMLEndpoint::HandleBasicStats

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 516 · function

```
void FDumpFPSChartToHTMLEndpoint::HandleBasicStats()
```

AST · строки 516–557

```
519 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_MAPNAME"), *FString::Printf(TEXT("%s"), *MapName), ESearchCase::CaseSensitive)
520 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_CHANGELIST"), *FString::Printf(TEXT("%i"), GetChangeListNumberForPerfTesting()), ESearchCase::CaseSensitive)
521 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_BUILDCONFIG"), LexToString(FApp::GetBuildConfiguration()), ESearchCase::CaseSensitive)
522 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_DATESTAMP"), *FString::Printf(TEXT("%s"), *FDateTime::Now().ToString()), ESearchCase::CaseSensitive)
523 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_DEVICE_PROFILE"), *DeviceProfileName, ESearchCase::CaseSensitive)
525 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_OS"), *FString::Printf(TEXT("%s %s"), *OSMajor, *OSMinor), ESearchCase::CaseSensitive)
526 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_CPU"), *FString::Printf(TEXT("%s %s"), *CPUVendor, *CPUBrand), ESearchCase::CaseSensitive)
527 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_GPU"), *FString::Printf(TEXT("%s"), *ActualGPUBrand), ESearchCase::CaseSensitive)
528 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_RES"), *FString::Printf(TEXT("%.2f"), ScalabilityQuality.ResolutionQuality), ESearchCase::CaseSensitive)
529 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_VD"), *FString::Printf(TEXT("%d"), ScalabilityQuality.ViewDistanceQuality), ESearchCase::CaseSensitive)
530 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_AA"), *FString::Printf(TEXT("%d"), ScalabilityQuality.AntiAliasingQuality), ESearchCase::CaseSensitive)
531 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_SHADOW"), *FString::Printf(TEXT("%d"), ScalabilityQuality.ShadowQuality), ESearchCase::CaseSensitive)
532 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_GI"), *FString::Printf(TEXT("%d"), ScalabilityQuality.GlobalIlluminationQuality), ESearchCase::CaseSensitive)
533 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_REFL"), *FString::Printf(TEXT("%d"), ScalabilityQuality.ReflectionQuality), ESearchCase::CaseSensitive)
534 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_PP"), *FString::Printf(TEXT("%d"), ScalabilityQuality.PostProcessQuality), ESearchCase::CaseSensitive)
535 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_TEX"), *FString::Printf(TEXT("%d"), ScalabilityQuality.TextureQuality), ESearchCase::CaseSensitive)
536 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_FX"), *FString::Printf(TEXT("%d"), ScalabilityQuality.EffectsQuality), ESearchCase::CaseSensitive)
537 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_FLG"), *FString::Printf(TEXT("%d"), ScalabilityQuality.FoliageQuality), ESearchCase::CaseSensitive)
538 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_SETTINGS_SHD"), *FString::Printf(TEXT("%d"), ScalabilityQuality.ShadingQuality), ESearchCase::CaseSensitive)
540 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_AVG_FPS"), *FString::Printf(TEXT("%4.2f"), Chart.GetAverageFramerate()), ESearchCase::CaseSensitive)
541 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_TIME_DISREGARDED"), *FString::Printf(TEXT("%4.2f"), Chart.TimeDisregarded), ESearchCase::CaseSensitive)
542 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_TIME"), *FString::Printf(TEXT("%4.2f"), WallClockTimeFromStartOfCharting), ESearchCase::CaseSensitive)
543 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_FRAMECOUNT"), *FString::Printf(TEXT("%i"), (int32)Chart.GetNumFrames()), ESearchCase::CaseSensitive)
544 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_AVG_GPUTIME"), *FString::Printf(TEXT("%4.2f ms"), AvgGPUFrameTime), ESearchCase::CaseSensitive)
546 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_BOUND_GAME_THREAD_PERCENT"), *FString::Printf(TEXT("%4.2f"), BoundGameThreadPct), ESearchCase::CaseSensitive)
547 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_BOUND_RENDER_THREAD_PERCENT"), *FString::Printf(TEXT("%4.2f"), BoundRenderThreadPct), ESearchCase::CaseSensitive)
548 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_BOUND_GPU_PERCENT"), *FString::Printf(TEXT("%4.2f"), BoundGPUPct), ESearchCase::CaseSensitive)
555 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_AVG_RENDTIME"), *FString::Printf(TEXT("%4.2f ms"), AvgRenderThreadFrameTime), ESearchCase::CaseSensitive)
556 Записывает в FPSChartRow значение FPSChartRow.Replace(TEXT("TOKEN_AVG_GAMETIME"), *FString::Printf(TEXT("%4.2f ms"), AvgGameThreadFrameTime), ESearchCase::CaseSensitive)
```

<a id="sym-1319120"></a>

## FPerformanceTrackingChart::FPerformanceTrackingChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 564 · function

```
FPerformanceTrackingChart::FPerformanceTrackingChart(const FDateTime & InStartTime,const FString & InChartLabel)
```

AST · строки 564–568

```
565 Инициализирует — : ChartLabel(InChartLabel)
567 Вызывает Reset(InStartTime)
```

<a id="sym-1319121"></a>

## FPerformanceTrackingChart::FPerformanceTrackingChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 570 · function

```
FPerformanceTrackingChart::FPerformanceTrackingChart()
```

AST · строки 570–573

```
572 Вызывает Reset(FDateTime::MinValue())
```

<a id="sym-1319122"></a>

## FPerformanceTrackingChart::~FPerformanceTrackingChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 575 · function

```
FPerformanceTrackingChart::~FPerformanceTrackingChart()
```

AST · строки 575–577

```
576 Пустое тело функции.
```

<a id="sym-1319123"></a>

## FPerformanceTrackingChart::Reset

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 580 · function

```
void FPerformanceTrackingChart::Reset(const FDateTime & InStartTime)
```

AST · строки 580–666

```
582 Записывает в CaptureStartTime значение InStartTime
584 Записывает в NumFramesBound_GameThread значение 0
585 Записывает в NumFramesBound_RenderThread значение 0
586 Записывает в NumFramesBound_RHIThread значение 0
587 Записывает в NumFramesBound_GPU значение 0
588 Записывает в TotalFramesBoundTime_GameThread значение 0.0
589 Записывает в TotalFramesBoundTime_RenderThread значение 0.0
590 Записывает в TotalFramesBoundTime_RHIThread значение 0.0
591 Записывает в TotalFramesBoundTime_GPU значение 0.0
592 Записывает в TotalFrameTime_GameThread значение 0.0
593 Записывает в TotalFrameTime_RenderThread значение 0.0
594 Записывает в TotalFrameTime_RHIThread значение 0.0
595 Записывает в TotalFrameTime_GPU значение 0.0
596 Записывает в TotalFlushAsyncLoadingTime значение 0.0
597 Записывает в TotalFlushAsyncLoadingCalls значение 0
598 Записывает в MaxFlushAsyncLoadingTime значение 0.0
599 Записывает в TotalSyncLoadCount значение 0
600 Записывает в TotalGameThreadBoundHitchCount значение 0
601 Записывает в TotalRenderThreadBoundHitchCount значение 0
602 Записывает в TotalRHIThreadBoundHitchCount значение 0
603 Записывает в TotalGPUBoundHitchCount значение 0
604 Записывает в MaxDrawCalls значение 0
605 Записывает в MinDrawCalls значение TNumericLimits<decltype(MinDrawCalls)>::Max()
606 Записывает в TotalDrawCalls значение 0
607 Записывает в MaxPlayerTicks значение 0
608 Записывает в MinPlayerTicks значение TNumericLimits<decltype(MinPlayerTicks)>::Max()
609 Записывает в TotalPlayerTicks значение 0
610 Записывает в MaxVehicleTicks значение 0
611 Записывает в TotalVehicleTicks значение 0
612 Записывает в MaxDrawnPrimitives значение 0
613 Записывает в MinDrawnPrimitives значение TNumericLimits<decltype(MinDrawnPrimitives)>::Max()
614 Записывает в TotalDrawnPrimitives значение 0
615 Записывает в AccumulatedChartTime значение 0.0
616 Записывает в TimeDisregarded значение 0.0
617 Записывает в FramesDisregarded значение 0
618 Записывает в NumFramesAtCriticalMemoryPressure значение 0
619 Записывает в MaxPhysicalMemory значение 0
620 Записывает в MaxVirtualMemory значение 0
621 Записывает в MinPhysicalMemory значение TNumericLimits<decltype(MinPhysicalMemory)>::Max()
622 Записывает в MinVirtualMemory значение TNumericLimits<decltype(MinVirtualMemory)>::Max()
623 Записывает в MinAvailablePhysicalMemory значение TNumericLimits<decltype(MinAvailablePhysicalMemory)>::Max()
624 Записывает в TotalPhysicalMemoryUsed значение 0
625 Записывает в TotalVirtualMemoryUsed значение 0
627 Вызывает FrametimeHistogram.InitFromArray({ 0.0/1000.0, 15.0/1000.0, 20.0/1000.0, 30.0/1000.0, 35.0/1000.0, 60.0/1000.0, 100.0/1000.0, 1000.0/1000.0 })
630 Объявляет — const double HitchThresholdsMS[] = { 30.0, 60.0, 100.0, 150.0, 200.0, 300.0, 500.0, 750.0, 1000.0, 1500.0, 2000.0, 2500.0, 5000.0 };
631 Объявляет — const double MSToSeconds = 1.0 / 1000.0;
633 Объявляет — FHistogramBuilder Builder(HitchTimeHistogram, 0.0);
634 Перебор — for (double ThresholdMS : HitchThresholdsMS)
636   Вызывает Builder.AddBin(ThresholdMS * MSToSeconds)
641 Объявляет — FHistogramBuilder Builder(DynamicResHistogram, 0.0);
642 Объявляет — const double DynamicResMaxPercentages[] = { 60.0, 70.0, 80.0, 90.0, 100.0 };
644 Перебор — for (double MaxPercentage : DynamicResMaxPercentages)
646   Вызывает Builder.AddBin(MaxPercentage)
651 Вызывает AsyncPackageQueueHistogram.InitFromArray({ 1.0, 250.0, 500.0 })
653 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StartTemperatureLevel = -1.0f;
655 Записывает в StopTemperatureLevel значение -1.0f
656 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS StartTemperature = -1.0f;
658 Записывает в StopTemperature значение -1.0f
659 Записывает в StartThermalState значение EDeviceThermalState::Unsupported
660 Записывает в StopThermalState значение EDeviceThermalState::Unsupported
662 Записывает в StartBatteryLevel значение -1
663 Записывает в StopBatteryLevel значение -1
664 Записывает в DeviceProfileName значение UDeviceProfileManager::Get().GetActiveDeviceProfileName()
665 Записывает в bIsChartingPaused значение false
```

<a id="sym-1319124"></a>

## FPerformanceTrackingChart::AccumulateWith

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 669 · function

```
void FPerformanceTrackingChart::AccumulateWith(const FPerformanceTrackingChart & Chart)
```

AST · строки 669–725

```
671 Обновляет FrametimeHistogram операцией += с Chart.FrametimeHistogram
672 Обновляет HitchTimeHistogram операцией += с Chart.HitchTimeHistogram
673 Обновляет DynamicResHistogram операцией += с Chart.DynamicResHistogram
674 Обновляет AsyncPackageQueueHistogram операцией += с Chart.AsyncPackageQueueHistogram
675 Обновляет NumFramesBound_GameThread операцией += с Chart.NumFramesBound_GameThread
676 Обновляет NumFramesBound_RenderThread операцией += с Chart.NumFramesBound_RenderThread
677 Обновляет NumFramesBound_RHIThread операцией += с Chart.NumFramesBound_RHIThread
678 Обновляет NumFramesBound_GPU операцией += с Chart.NumFramesBound_GPU
679 Обновляет TotalFramesBoundTime_GameThread операцией += с Chart.TotalFramesBoundTime_GameThread
680 Обновляет TotalFramesBoundTime_RenderThread операцией += с Chart.TotalFramesBoundTime_RenderThread
681 Обновляет TotalFramesBoundTime_RHIThread операцией += с Chart.TotalFramesBoundTime_RHIThread
682 Обновляет TotalFramesBoundTime_GPU операцией += с Chart.TotalFramesBoundTime_GPU
683 Обновляет TotalFrameTime_GameThread операцией += с Chart.TotalFrameTime_GameThread
684 Обновляет TotalFrameTime_RenderThread операцией += с Chart.TotalFrameTime_RenderThread
685 Обновляет TotalFrameTime_RHIThread операцией += с Chart.TotalFrameTime_RHIThread
686 Обновляет TotalFrameTime_GPU операцией += с Chart.TotalFrameTime_GPU
687 Обновляет TotalFlushAsyncLoadingTime операцией += с Chart.TotalFlushAsyncLoadingTime
688 Обновляет TotalFlushAsyncLoadingCalls операцией += с Chart.TotalFlushAsyncLoadingCalls
689 Записывает в MaxFlushAsyncLoadingTime значение FMath::Max(MaxFlushAsyncLoadingTime, Chart.MaxFlushAsyncLoadingTime)
690 Обновляет TotalSyncLoadCount операцией += с Chart.TotalSyncLoadCount
691 Обновляет TotalGameThreadBoundHitchCount операцией += с Chart.TotalGameThreadBoundHitchCount
692 Обновляет TotalRenderThreadBoundHitchCount операцией += с Chart.TotalRenderThreadBoundHitchCount
693 Обновляет TotalRHIThreadBoundHitchCount операцией += с Chart.TotalRHIThreadBoundHitchCount
694 Обновляет TotalGPUBoundHitchCount операцией += с Chart.TotalGPUBoundHitchCount
695 Записывает в MaxDrawCalls значение FMath::Max(MaxDrawCalls, Chart.MaxDrawCalls)
696 Записывает в MinDrawCalls значение FMath::Min(MinDrawCalls, Chart.MinDrawCalls)
697 Обновляет TotalDrawCalls операцией += с Chart.TotalDrawCalls
698 Записывает в MaxPlayerTicks значение FMath::Max(MaxPlayerTicks, Chart.MaxPlayerTicks)
699 Записывает в MinPlayerTicks значение FMath::Min(MinPlayerTicks, Chart.MinPlayerTicks)
700 Обновляет TotalPlayerTicks операцией += с Chart.TotalPlayerTicks
701 Записывает в MaxVehicleTicks значение FMath::Max(MaxVehicleTicks, Chart.MaxVehicleTicks)
702 Обновляет TotalVehicleTicks операцией += с Chart.TotalVehicleTicks
703 Записывает в MaxDrawnPrimitives значение FMath::Max(MaxDrawnPrimitives, Chart.MaxDrawnPrimitives)
704 Записывает в MinDrawnPrimitives значение FMath::Min(MinDrawnPrimitives, Chart.MinDrawnPrimitives)
705 Обновляет TotalDrawnPrimitives операцией += с Chart.TotalDrawnPrimitives
707 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StopTemperatureLevel = Chart.StopTemperatureLevel;
709 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS StopTemperature = Chart.StopTemperature;
711 Записывает в StopThermalState значение Chart.StopThermalState
712 Записывает в StopBatteryLevel значение Chart.StopBatteryLevel
713 Обновляет AccumulatedChartTime операцией += с Chart.AccumulatedChartTime
714 Обновляет TimeDisregarded операцией += с Chart.TimeDisregarded
715 Обновляет FramesDisregarded операцией += с Chart.FramesDisregarded
716 Записывает в CaptureStartTime значение FMath::Min(CaptureStartTime, Chart.CaptureStartTime)
717 Обновляет NumFramesAtCriticalMemoryPressure операцией += с Chart.NumFramesAtCriticalMemoryPressure
718 Записывает в MaxPhysicalMemory значение FMath::Max(MaxPhysicalMemory, Chart.MaxPhysicalMemory)
719 Записывает в MaxVirtualMemory значение FMath::Min(MaxVirtualMemory, Chart.MaxVirtualMemory)
720 Записывает в MinPhysicalMemory значение FMath::Min(MinPhysicalMemory, Chart.MinPhysicalMemory)
721 Записывает в MinVirtualMemory значение FMath::Min(MinVirtualMemory, Chart.MinVirtualMemory)
722 Записывает в MinAvailablePhysicalMemory значение FMath::Min(MinAvailablePhysicalMemory, Chart.MinAvailablePhysicalMemory)
723 Обновляет TotalPhysicalMemoryUsed операцией += с Chart.TotalPhysicalMemoryUsed
724 Обновляет TotalVirtualMemoryUsed операцией += с Chart.TotalVirtualMemoryUsed
```

<a id="sym-1319125"></a>

## FPerformanceTrackingChart::GetTotalHitchFrameTime

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 727 · function

```
double FPerformanceTrackingChart::GetTotalHitchFrameTime(bool bSubtractHitchThreshold) const
```

AST · строки 727–738

```
729 Объявляет — double TotalHitchTime = HitchTimeHistogram.GetSumOfAllMeasures();
731 Если (bSubtractHitchThreshold && HitchTimeHistogram.GetNumBins() > 0)
733   Объявляет — const double HitchThreshold = FMath::Max(HitchTimeHistogram.GetBinLowerBound(0), FEnginePerformanceTargets::GetHitchFrameTimeThresholdMS() / 1000.0);
734   Обновляет TotalHitchTime операцией -= с (HitchThreshold * HitchTimeHistogram.GetNumMeasurements())
737 Возвращает TotalHitchTime
```

<a id="sym-1319126"></a>

## FPerformanceTrackingChart::StartCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 740 · function

```
void FPerformanceTrackingChart::StartCharting()
```

AST · строки 740–750

```
742 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StartTemperatureLevel = FPlatformMisc::GetDeviceTemperatureLevel();
744 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS StartTemperature = FPlatformMisc::GetDeviceTemperature();
746 Записывает в StartThermalState значение FPlatformMisc::GetDeviceThermalState()
747 Записывает в StartBatteryLevel значение FPlatformMisc::GetBatteryLevel()
748 Записывает в DeviceProfileName значение UDeviceProfileManager::Get().GetActiveDeviceProfileName()
749 Записывает в bIsChartingPaused значение false
```

<a id="sym-1319127"></a>

## FPerformanceTrackingChart::StopCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 752 · function

```
void FPerformanceTrackingChart::StopCharting()
```

AST · строки 752–760

```
754 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StopTemperatureLevel = FPlatformMisc::GetDeviceTemperatureLevel();
756 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS StopTemperature = FPlatformMisc::GetDeviceTemperature();
758 Записывает в StopThermalState значение FPlatformMisc::GetDeviceThermalState()
759 Записывает в StopBatteryLevel значение FPlatformMisc::GetBatteryLevel()
```

<a id="sym-1319128"></a>

## FPerformanceTrackingChart::PauseCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 762 · function

```
void FPerformanceTrackingChart::PauseCharting()
```

Выполняет присваивание bIsChartingPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 762–765

```
764 Записывает в bIsChartingPaused значение true
```

<a id="sym-1319129"></a>

## FPerformanceTrackingChart::ResumeCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 767 · function

```
void FPerformanceTrackingChart::ResumeCharting()
```

Выполняет присваивание bIsChartingPaused из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 767–770

```
769 Записывает в bIsChartingPaused значение false
```

<a id="sym-1319130"></a>

## FPerformanceTrackingChart::ProcessFrame

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 772 · function

```
void FPerformanceTrackingChart::ProcessFrame(const FFrameData & FrameData)
```

AST · строки 772–877

```
774 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPerformanceTrackingChart_ProcessFrame)
776 Обновляет AccumulatedChartTime операцией += с FrameData.TrueDeltaSeconds
779 Если (FrameData.bBinThisFrame && !bIsChartingPaused)
782   Вызывает FrametimeHistogram.AddMeasurement(FrameData.DeltaSeconds)
784   Если (FrameData.bGameThreadBound)
786     Операция — NumFramesBound_GameThread++
787     Обновляет TotalFramesBoundTime_GameThread операцией += с FrameData.DeltaSeconds
790   Если (FrameData.bRenderThreadBound)
792     Операция — NumFramesBound_RenderThread++
793     Обновляет TotalFramesBoundTime_RenderThread операцией += с FrameData.DeltaSeconds
796   Если (FrameData.bRHIThreadBound)
798     Операция — NumFramesBound_RHIThread++
799     Обновляет TotalFramesBoundTime_RHIThread операцией += с FrameData.DeltaSeconds
802   Если (FrameData.bGPUBound)
804     Обновляет TotalFramesBoundTime_GPU операцией += с FrameData.DeltaSeconds
805     Операция — NumFramesBound_GPU++
809   Обновляет TotalFrameTime_GameThread операцией += с FrameData.GameThreadTimeSeconds
810   Обновляет TotalFrameTime_RenderThread операцией += с FrameData.RenderThreadTimeSeconds
811   Обновляет TotalFrameTime_RHIThread операцией += с FrameData.RHIThreadTimeSeconds
812   Обновляет TotalFrameTime_GPU операцией += с FrameData.GPUTimeSeconds
815   Обновляет TotalFlushAsyncLoadingTime операцией += с FrameData.FlushAsyncLoadingTime
816   Обновляет TotalFlushAsyncLoadingCalls операцией += с FrameData.FlushAsyncLoadingCount
817   Записывает в MaxFlushAsyncLoadingTime значение FMath::Max(MaxFlushAsyncLoadingTime, FrameData.FlushAsyncLoadingTime)
818   Обновляет TotalSyncLoadCount операцией += с FrameData.SyncLoadCount
820   Если (FrameData.NumAsyncPackages > 0)
822     Вызывает AsyncPackageQueueHistogram.AddMeasurement(FrameData.NumAsyncPackages)
827   Записывает в MaxDrawCalls значение FMath::Max(MaxDrawCalls, GNumDrawCallsRHI[0])
828   Записывает в MinDrawCalls значение FMath::Min(MinDrawCalls, GNumDrawCallsRHI[0])
829   Обновляет TotalDrawCalls операцией += с GNumDrawCallsRHI[0]
833   Записывает в MaxDrawnPrimitives значение FMath::Max(MaxDrawnPrimitives, GNumPrimitivesDrawnRHI[0])
834   Записывает в MinDrawnPrimitives значение FMath::Min(MinDrawnPrimitives, GNumPrimitivesDrawnRHI[0])
835   Обновляет TotalDrawnPrimitives операцией += с GNumPrimitivesDrawnRHI[0]
838   Объявляет — FPlatformMemoryStats MemoryStats = PlatformMemoryHelpers::GetFrameMemoryStats();
839   Записывает в MaxPhysicalMemory значение FMath::Max(MaxPhysicalMemory, static_cast<uint64>(MemoryStats.UsedPhysical))
840   Записывает в MaxVirtualMemory значение FMath::Max(MaxVirtualMemory, static_cast<uint64>(MemoryStats.UsedVirtual))
841   Записывает в MinPhysicalMemory значение FMath::Min(MinPhysicalMemory, static_cast<uint64>(MemoryStats.UsedPhysical))
842   Записывает в MinVirtualMemory значение FMath::Min(MinVirtualMemory, static_cast<uint64>(MemoryStats.UsedVirtual))
843   Записывает в MinAvailablePhysicalMemory значение FMath::Min(MinAvailablePhysicalMemory, static_cast<uint64>(MemoryStats.GetAvailablePhysical(true)))
844   Обновляет TotalPhysicalMemoryUsed операцией += с MemoryStats.UsedPhysical
845   Обновляет TotalVirtualMemoryUsed операцией += с MemoryStats.UsedVirtual
846   Обновляет NumFramesAtCriticalMemoryPressure операцией += с MemoryStats.GetMemoryPressureStatus() == FGenericPlatformMemoryStats::EMemoryPressureStatus::Critical ? 1 : 0
849   Если (FrameData.HitchStatus != EFrameHitchType::NoHitch)
852     Вызывает HitchTimeHistogram.AddMeasurement(FrameData.DeltaSeconds)
854     Выбор ветви — switch (FrameData.HitchStatus)
856       Ветка EFrameHitchType::GameThread
857         Операция — ++TotalGameThreadBoundHitchCount
858         Выходит из ближайшего цикла или switch — break;
859       Ветка EFrameHitchType::RenderThread
860         Операция — ++TotalRenderThreadBoundHitchCount
861         Выходит из ближайшего цикла или switch — break;
862       Ветка EFrameHitchType::RHIThread
863         Операция — ++TotalRHIThreadBoundHitchCount
864         Выходит из ближайшего цикла или switch — break;
865       Ветка EFrameHitchType::GPU
866         Операция — ++TotalGPUBoundHitchCount
867         Выходит из ближайшего цикла или switch — break;
870   Вызывает DynamicResHistogram.AddMeasurement(FrameData.DynamicResolutionScreenPercentage)
872 Иначе
874   Обновляет TimeDisregarded операцией += с FrameData.DeltaSeconds
875   Операция — FramesDisregarded++
```

<a id="sym-1319131"></a>

## FPerformanceTrackingChart::GetPercentFramesIOBusy

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 879 · function

```
double FPerformanceTrackingChart::GetPercentFramesIOBusy(int32 StartingBin) const
```

AST · строки 879–901

```
881 Объявляет — const int64 NumFrames = GetNumFrames();
882 Если (NumFrames > 0)
884   Объявляет — int32 NumFramesBusy = 0;
885   Если (StartingBin == 0)
887     Записывает в NumFramesBusy значение AsyncPackageQueueHistogram.GetNumMeasurements()
889   Иначе
891     Цикл — for (int32 i = StartingBin; i < AsyncPackageQueueHistogram.GetNumBins(); ++i)
893       Обновляет NumFramesBusy операцией += с AsyncPackageQueueHistogram.GetBinObservationsCount(i)
897   Возвращает (NumFramesBusy / (double)NumFrames) * 100.f
900 Возвращает 0.f
```

<a id="sym-1319132"></a>

## FPerformanceTrackingChart::DumpFPSChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 903 · function

```
void FPerformanceTrackingChart::DumpFPSChart(const FString & InMapName)
```

AST · строки 903–926

```
905 Объявляет — TArray<const FPerformanceTrackingChart*> Charts;
906 Вызывает Charts.Add(this)
909 Вызывает DumpChartsToOutputLog(AccumulatedChartTime, Charts, InMapName)
911 Объявляет — const FString OutputDir = FPerformanceTrackingSystem::CreateOutputDirectory(CaptureStartTime);
912 Объявляет — const FString ChartType = "FPS";
914 Ветка препроцессора — #if ALLOW_DEBUG_FILES
916   Объявляет — const FString LogFilename = OutputDir / FPerformanceTrackingSystem::CreateFileNameForChart(ChartType, InMapName, TEXT(".log"));
917   Вызывает DumpChartsToLogFile(AccumulatedChartTime, Charts, InMapName, LogFilename)
921   Объявляет — const FString MapAndChartLabel = ChartLabel.IsEmpty() ? InMapName : (ChartLabel + TEXT("-") + InMapName);
922   Объявляет — const FString HTMLFilename = OutputDir / FPerformanceTrackingSystem::CreateFileNameForChart(ChartType, *(MapAndChartLabel + "-" + CaptureStartTime.ToString()), TEXT(".html"));
923   Вызывает DumpChartsToHTML(AccumulatedChartTime, Charts, MapAndChartLabel, HTMLFilename)
```

<a id="sym-1319133"></a>

## FPerformanceTrackingChart::DumpChartsToOutputLog

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 928 · function

```
void FPerformanceTrackingChart::DumpChartsToOutputLog(double WallClockElapsed,const TArray<const FPerformanceTrackingChart * > & Charts,const FString & InMapName)
```

AST · строки 928–935

```
930 Перебор — for (const FPerformanceTrackingChart* Chart : Charts)
932   Объявляет — FDumpFPSChartToLogEndpoint Endpoint(*Chart);
933   Вызывает Endpoint.DumpChart(WallClockElapsed, InMapName, DeviceProfileName)
```

<a id="sym-1319134"></a>

## FPerformanceTrackingChart::DumpChartsToLogFile

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 938 · function

```
void FPerformanceTrackingChart::DumpChartsToLogFile(double WallClockElapsed,const TArray<const FPerformanceTrackingChart * > & Charts,const FString & InMapName,const FString & LogFileName)
```

AST с фрагментами · строки 938–964

```
941 Если (FArchive* OutputFile = IFileManager::Get().CreateDebugFileWriter(*LogFileName, FILEWRITE_Append))
943   Перебор — for (const FPerformanceTrackingChart* pChart : Charts)
945     Объявляет — FDumpFPSChartToFileEndpoint FileEndpoint(*pChart, OutputFile);
946     Вызывает FileEndpoint.DumpChart(WallClockElapsed, InMapName, DeviceProfileName)
949   Вызывает OutputFile->Logf(LINE_TERMINATOR LINE_TERMINATOR LINE_TERMINATOR)
952   Операция — delete OutputFile
954   Объявляет — const FString AbsolutePath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*LogFileName);
955   Вызывает UE_LOGF(LogProfilingDebugging, Warning, "FPS Chart (logfile) saved to %ls", *AbsolutePath)
957   Ветка препроцессора — #if PLATFORM_DESKTOP
958     Если (GFPSChartOpenFolderOnDump.GetValueOnGameThread())
960       Вызывает FPlatformProcess::ExploreFolder(*AbsolutePath)
```

<a id="sym-1319135"></a>

## FPerformanceTrackingChart::DumpChartToAnalyticsParams

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 967 · function

```
void FPerformanceTrackingChart::DumpChartToAnalyticsParams(const FString & InMapName,TArray<struct FAnalyticsEventAttribute> & InParamArray,bool bIncludeClientHWInfo,bool bIncludeHistograms) const
```

AST с фрагментами · строки 967–1075

```
970 Если ((GetTotalTime() > 0.0) && (GetNumFrames() > 0))
973   Объявляет — FDumpFPSChartToAnalyticsArray AnalyticsEndpoint(*this, InParamArray, bIncludeClientHWInfo, bIncludeHistograms);
974   Вызывает AnalyticsEndpoint.DumpChart(AccumulatedChartTime, InMapName, DeviceProfileName)
976   Если (bIncludeClientHWInfo)
981     Объявляет — FPlatformMemoryStats Stats = PlatformMemoryHelpers::GetFrameMemoryStats();
982     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("TotalPhysical"), static_cast<uint64>(Stats.TotalPhysical)))
983     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("TotalVirtual"), static_cast<uint64>(Stats.TotalVirtual)))
984     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("PeakPhysical"), static_cast<uint64>(Stats.PeakUsedPhysical)))
985     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("PeakVirtual"), static_cast<uint64>(Stats.PeakUsedVirtual)))
988     Объявляет — FTextureMemoryStats TexMemStats;
989     Вызывает RHIGetTextureMemoryStats(TexMemStats)
990     Объявляет — const int32 DedicatedVRAM = FMath::DivideAndRoundUp(TexMemStats.DedicatedVideoMemory, (int64)(1024 * 1024));
991     Объявляет — const int32 DedicatedSystem = FMath::DivideAndRoundUp(TexMemStats.DedicatedSystemMemory, (int64)(1024 * 1024));
992     Объявляет — const int32 DedicatedShared = FMath::DivideAndRoundUp(TexMemStats.SharedSystemMemory, (int64)(1024 * 1024));
993     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("VRAM"), DedicatedVRAM))
994     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("VSYS"), DedicatedSystem))
995     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("VSHR"), DedicatedShared))
998     Объявляет — const UGameUserSettings* UserSettingsObj = GEngine->GetGameUserSettings();
999     Вызывает check(UserSettingsObj)
1002     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("CPU_NumCoresP"), FPlatformMisc::NumberOfCores()))
1003     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("CPU_NumCoresL"), FPlatformMisc::NumberOfCoresIncludingHyperthreads()))
1006     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("GPUVendorID"), GRHIVendorId))
1007     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("GPUDeviceID"), GRHIDeviceId))
1008     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("GPURevisionID"), GRHIDeviceRevision))
1009     Вызывает GRHIAdapterInternalDriverVersion.TrimStartAndEndInline()
1010     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("GPUDriverVerI"), GRHIAdapterInternalDriverVersion))
1011     Вызывает GRHIAdapterUserDriverVersion.TrimStartAndEndInline()
1012     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("GPUDriverVerU"), GRHIAdapterUserDriverVersion))
1014     Объявляет — FString FeatureLevelName;
1015     Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, FeatureLevelName)
1016     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("RHIFeatureLevel"), FeatureLevelName))
1019     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("CPUBM"), UserSettingsObj->GetLastCPUBenchmarkResult()))
1020     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("GPUBM"), UserSettingsObj->GetLastGPUBenchmarkResult()))
1023     Объявляет — int32 StepIndex = 0;
1024     Перебор — for (float StepValue : UserSettingsObj->GetLastCPUBenchmarkSteps())
1026       Объявляет — const FString StepName = FString::Printf(TEXT("CPUBM_%d"), StepIndex);
1027       Вызывает InParamArray.Add(FAnalyticsEventAttribute(StepName, StepValue))
1028       Операция — ++StepIndex
1032     Объявляет — int32 StepIndex = 0;
1033     Перебор — for (float StepValue : UserSettingsObj->GetLastGPUBenchmarkSteps())
1035       Объявляет — const FString StepName = FString::Printf(TEXT("GPUBM_%d"), StepIndex);
1036       Вызывает InParamArray.Add(FAnalyticsEventAttribute(StepName, StepValue))
1037       Операция — ++StepIndex
1042     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("ScreenPct"), 100.0f * FLegacyScreenPercentageDriver::GetCVarResolutionFraction()))
1045     Объявляет — const EWindowMode::Type FullscreenMode = UserSettingsObj->GetLastConfirmedFullscreenMode();
1046     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("WindowMode"), (int32)FullscreenMode))
1048     Объявляет — FIntPoint ViewportSize(0, 0);
1049     Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
1051       Записывает в ViewportSize значение GEngine->GameViewport->Viewport->GetSizeXY()
1053     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("SizeX"), ViewportSize.X))
1054     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("SizeY"), ViewportSize.Y))
1056     Объявляет — const int32 VSyncValue = UserSettingsObj->IsVSyncEnabled() ? 1 : 0;
1057     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("VSync"), (int32)VSyncValue))
1059     Объявляет — const float FrameRateLimit = UserSettingsObj->GetFrameRateLimit();
1060     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("FrameRateLimit"), FrameRateLimit))
1062     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InParamArray.Add(FAnalyticsEventAttribute(TEXT("StartTemp"), StartTemperatureLevel));
1064     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("StopTemp"), StopTemperatureLevel))
1065     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InParamArray.Add(FAnalyticsEventAttribute(TEXT("StartTemperature"), StartTemperature));
1068     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("StopTemperature"), StopTemperature))
1069     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("StartThermalState"), (int)StartThermalState))
1070     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("StopThermalState"), (int)StopThermalState))
1071     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("StartBatteryLevel"), StartBatteryLevel))
1072     Вызывает InParamArray.Add(FAnalyticsEventAttribute(TEXT("StopBatteryLevel"), StopBatteryLevel))
```

<a id="sym-1319136"></a>

## FFineGrainedPerformanceTracker::FFineGrainedPerformanceTracker

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1082 · function

```
FFineGrainedPerformanceTracker::FFineGrainedPerformanceTracker(const FDateTime & InStartTime)
```

AST · строки 1082–1089

```
1083 Инициализирует — : CaptureStartTime(InStartTime) , CurrentModeContext(0)
1087 Объявляет — const int32 InitialNumFrames = 10 * 60 * 30;
1088 Вызывает Presize(InitialNumFrames)
```

<a id="sym-1319137"></a>

## FFineGrainedPerformanceTracker::Presize

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1091 · function

```
void FFineGrainedPerformanceTracker::Presize(int32 NumFrames)
```

AST · строки 1091–1098

```
1093 Вызывает RenderThreadFrameTimes.Reset(NumFrames)
1094 Вызывает GPUFrameTimes.Reset(NumFrames)
1095 Вызывает GameThreadFrameTimes.Reset(NumFrames)
1096 Вызывает FrameTimes.Reset(NumFrames)
1097 Вызывает ActiveModes.Reset(NumFrames)
```

<a id="sym-1319138"></a>

## FFineGrainedPerformanceTracker::GetPercentileValue

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1100 · function

```
float FFineGrainedPerformanceTracker::GetPercentileValue(TArray<float> & Samples,int32 Percentile)
```

AST · строки 1100–1162

```
1102 Объявляет — int32 Left = 0;
1103 Объявляет — int32 Right = Samples.Num() - 1;
1105 Если (Right < 0)
1107   Возвращает -1.0f
1110 Объявляет — const int32 PercentileOrdinal = (Percentile * Right) / 100;
1113 Цикл с условием — while (Right != Left)
1116   Объявляет — int32 MovingLeft = Left - 1;
1117   Объявляет — int32 MovingRight = Right;
1118   Объявляет — float Pivot = Samples[MovingRight];
1119   Цикл — for (; ; )
1121     Цикл с условием — while (Samples[++MovingLeft] < Pivot)
1121       Операция — ;
1122     Цикл с условием — while (Samples[--MovingRight] > Pivot)
1124       Если (MovingRight == Left)
1126         Выходит из ближайшего цикла или switch — break;
1130     Если (MovingLeft >= MovingRight)
1132       Выходит из ближайшего цикла или switch — break;
1135     Объявляет — const float Temp = Samples[MovingLeft];
1136     Записывает в Samples[MovingLeft] значение Samples[MovingRight]
1137     Записывает в Samples[MovingRight] значение Temp
1140   Объявляет — const float Temp = Samples[MovingLeft];
1141   Записывает в Samples[MovingLeft] значение Samples[Right]
1142   Записывает в Samples[Right] значение Temp
1146   Если (MovingLeft > PercentileOrdinal)
1148     Записывает в Right значение MovingLeft - 1
1150   Иначе
1150     Если (MovingLeft < PercentileOrdinal)
1152       Записывает в Left значение MovingLeft + 1
1154     Иначе
1157       Выходит из ближайшего цикла или switch — break;
1161 Возвращает Samples[PercentileOrdinal]
```

<a id="sym-1319139"></a>

## FFineGrainedPerformanceTracker::StartCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1164 · function

```
void FFineGrainedPerformanceTracker::StartCharting()
```

AST · строки 1164–1166

```
1165 Пустое тело функции.
```

<a id="sym-1319140"></a>

## FFineGrainedPerformanceTracker::StopCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1168 · function

```
void FFineGrainedPerformanceTracker::StopCharting()
```

AST · строки 1168–1170

```
1169 Пустое тело функции.
```

<a id="sym-1319141"></a>

## FFineGrainedPerformanceTracker::ProcessFrame

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1172 · function

```
void FFineGrainedPerformanceTracker::ProcessFrame(const FFrameData & FrameData)
```

AST · строки 1172–1181

```
1175 Вызывает GameThreadFrameTimes.Add(FrameData.GameThreadTimeSeconds)
1176 Вызывает RenderThreadFrameTimes.Add(FrameData.RenderThreadTimeSeconds)
1177 Вызывает GPUFrameTimes.Add(FrameData.GPUTimeSeconds)
1178 Вызывает FrameTimes.Add(FrameData.DeltaSeconds)
1179 Вызывает ActiveModes.Add(CurrentModeContext)
1180 Вызывает DynamicResolutionScreenPercentages.Add(FrameData.DynamicResolutionScreenPercentage)
```

<a id="sym-1319142"></a>

## FFineGrainedPerformanceTracker::DumpFrameTimesToStatsLog

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1183 · function

```
void FFineGrainedPerformanceTracker::DumpFrameTimesToStatsLog(const FString & FrameTimeFilename)
```

AST · строки 1183–1216

```
1185 Если (FArchive* OutputFile = IFileManager::Get().CreateDebugFileWriter(*FrameTimeFilename))
1187   Вызывает OutputFile->Logf(TEXT("Percentile,Frame (ms), GT (ms), RT (ms), GPU (ms),DynRes,Context"))
1188   Объявляет — TArray<float> FrameTimesCopy = FrameTimes;
1189   Объявляет — TArray<float> GameThreadFrameTimesCopy = GameThreadFrameTimes;
1190   Объявляет — TArray<float> RenderThreadFrameTimesCopy = RenderThreadFrameTimes;
1191   Объявляет — TArray<float> GPUFrameTimesCopy = GPUFrameTimes;
1192   Объявляет — TArray<float> DynamicResolutionScreenPercentagesCopy = DynamicResolutionScreenPercentages;
1195   Цикл — for (int32 Percentile = 25; Percentile <= 75; Percentile += 25)
1197     Вызывает OutputFile->Logf(TEXT("%d,%.2f,%.2f,%.2f,%.2f,%.2f,%d"), Percentile, GetPercentileValue(FrameTimesCopy, Percentile) * 1000, GetPercentileValue(GameThreadFrameTimesCopy, Percentile) * 1000, GetPercentileValue(RenderThreadFrameTimesCopy, Percentile) * 1000, GetPercentileValue(GPUFrameTimesCopy, Percentile) * 1000, GetPercentileValue(DynamicResolutionScreenPercentagesCopy, Percentile), 0 )
1207   Вызывает OutputFile->Logf(TEXT("Time (sec),Frame (ms), GT (ms), RT (ms), GPU (ms),DynRes,Context"))
1208   Объявляет — double ElapsedTime = 0.0;
1209   Цикл — for (int32 i = 0; i < FrameTimes.Num(); i++)
1211     Вызывает OutputFile->Logf(TEXT("%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%d"), ElapsedTime, FrameTimes[i] * 1000, GameThreadFrameTimes[i] * 1000, RenderThreadFrameTimes[i] * 1000, GPUFrameTimes[i] * 1000, DynamicResolutionScreenPercentages[i], ActiveModes[i])
1212     Обновляет ElapsedTime операцией += с FrameTimes[i]
1214   Операция — delete OutputFile
```

<a id="sym-1319143"></a>

## FPerformanceTrackingSystem::FPerformanceTrackingSystem

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1223 · function

```
FPerformanceTrackingSystem::FPerformanceTrackingSystem()
```

AST · строки 1223–1230

```
1224 Инициализирует — : FPSChartStartTime(0.0) , FPSChartStopTime(0.0) , LastTimeChartCreationTicked(0.0) , LastDeltaSeconds(0.0f) , LastHitchTime(0.0)
1229 Пустое тело функции.
```

<a id="sym-1319144"></a>

## FPerformanceTrackingSystem::CreateFileNameForChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1232 · function

```
FString FPerformanceTrackingSystem::CreateFileNameForChart(const FString & ChartType,const FString & InMapName,const FString & FileExtension)
```

AST · строки 1232–1238

```
1235 Объявляет — const FString Platform = FPlatformProperties::PlatformName();
1236 Объявляет — const FString Result = InMapName + TEXT("-FPS-") + Platform + FileExtension;
1237 Возвращает Result
```

<a id="sym-1319145"></a>

## FPerformanceTrackingSystem::CreateOutputDirectory

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1240 · function

```
FString FPerformanceTrackingSystem::CreateOutputDirectory(const FDateTime & CaptureStartTime)
```

AST · строки 1240–1246

```
1243 Объявляет — const FString OutputDir = FPaths::ProfilingDir() / TEXT( "FPSChartStats" ) / CaptureStartTime.ToString();
1244 Вызывает IFileManager::Get().MakeDirectory( *OutputDir, true )
1245 Возвращает OutputDir
```

<a id="sym-1319146"></a>

## FPerformanceTrackingSystem::ShouldExcludeIdleTimeFromCharts

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1248 · function

```
bool FPerformanceTrackingSystem::ShouldExcludeIdleTimeFromCharts()
```

AST · строки 1248–1251

```
1250 Возвращает GFPSChartExcludeIdleTime.GetValueOnGameThread() != 0
```

<a id="sym-1319147"></a>

## FPerformanceTrackingSystem::AnalyzeFrame

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1253 · function

```
IPerformanceDataConsumer::FFrameData FPerformanceTrackingSystem::AnalyzeFrame(float DeltaSeconds)
```

AST с фрагментами · строки 1253–1430

```
1255 Объявляет — const float MSToSeconds = 1.0f / 1000.0f;
1257 Объявляет — IPerformanceDataConsumer::FFrameData FrameData;
1260 Объявляет — const uint32 LocalRenderThreadTime = GRenderThreadTime;
1261 Объявляет — const uint32 LocalRHIThreadTime = GRHIThreadTime;
1262 Объявляет — const uint32 LocalGPUFrameTime = RHIGetGPUFrameCycles();
1264 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1265 Если (LastTimeChartCreationTicked > 0)
1267   Записывает в DeltaSeconds значение CurrentTime - LastTimeChartCreationTicked
1269 Записывает в LastTimeChartCreationTicked значение CurrentTime
1270 Объявляет — const double TrueDeltaSeconds = DeltaSeconds;
1272 Записывает в FrameData.TrueDeltaSeconds значение DeltaSeconds
1273 Объявляет — double ThisFrameIdleTime = FApp::GetIdleTime();
1274 Записывает в FrameData.IdleSeconds значение ThisFrameIdleTime
1275 Записывает в FrameData.IdleOvershootSeconds значение FApp::GetIdleTimeOvershoot()
1277 Объявляет — extern double GTickFlushGameDriverTimeSeconds;
1278 Записывает в FrameData.GameDriverTickFlushTimeSeconds значение GTickFlushGameDriverTimeSeconds
1279 Объявляет — extern double GTickFlushDemoDriverTimeSeconds;
1280 Записывает в FrameData.DemoDriverTickFlushTimeSeconds значение GTickFlushDemoDriverTimeSeconds
1283 Если (ShouldExcludeIdleTimeFromCharts())
1285   Если (LIKELY(ThisFrameIdleTime < DeltaSeconds))
1287     Обновляет DeltaSeconds операцией -= с ThisFrameIdleTime
1289   Иначе
1291     Вызывает UE_LOGF(LogChartCreation, Warning, "Idle time for this frame (%f) is larger than delta between FPSChart ticks (%f)", ThisFrameIdleTime, DeltaSeconds)
1294 Записывает в FrameData.DeltaSeconds значение DeltaSeconds
1299 Объявляет — const float EpsilonCycles = 0.250f;
1300 Объявляет — uint32 MaxThreadTimeValue = FMath::Max(TArray<uint32> {LocalRenderThreadTime, GGameThreadTime, LocalGPUFrameTime, LocalRHIThreadTime});
1301 Объявляет — const float FrameTime = FPlatformTime::ToSeconds(MaxThreadTimeValue);
1303 Объявляет — const float EngineTargetMS = FEnginePerformanceTargets::GetTargetFrameTimeThresholdMS();
1305 Записывает в FrameData.IdleSeconds значение FApp::GetIdleTime()
1306 Записывает в FrameData.GameThreadTimeSeconds значение FPlatformTime::ToSeconds(GGameThreadTime)
1307 Записывает в FrameData.RenderThreadTimeSeconds значение FPlatformTime::ToSeconds(LocalRenderThreadTime)
1308 Записывает в FrameData.RHIThreadTimeSeconds значение FPlatformTime::ToSeconds(LocalRHIThreadTime)
1309 Записывает в FrameData.GPUTimeSeconds значение FPlatformTime::ToSeconds(LocalGPUFrameTime)
1311 Объявляет — extern COREUOBJECT_API double GFlushAsyncLoadingTime;
1312 Объявляет — extern COREUOBJECT_API uint32 GFlushAsyncLoadingCount;
1313 Объявляет — extern COREUOBJECT_API uint32 GSyncLoadCount;
1315 Записывает в FrameData.FlushAsyncLoadingTime значение GFlushAsyncLoadingTime
1316 Записывает в FrameData.FlushAsyncLoadingCount значение GFlushAsyncLoadingCount
1317 Записывает в FrameData.SyncLoadCount значение GSyncLoadCount
1318 Записывает в FrameData.NumAsyncPackages значение GetNumAsyncPackages()
1321 Записывает в FrameData.bBinThisFrame значение (DeltaSeconds < GMaximumFrameTimeToConsiderForHitchesAndBinning) || (GMaximumFrameTimeToConsiderForHitchesAndBinning <= 0.0f)
1323 Если (FrameData.bBinThisFrame)
1326   Объявляет — const float TargetThreadTimeSeconds = EngineTargetMS * MSToSeconds;
1327   Если (DeltaSeconds > TargetThreadTimeSeconds)
1329     Если (FrameData.GameThreadTimeSeconds >= TargetThreadTimeSeconds)
1331       Записывает в FrameData.bGameThreadBound значение true
1334     Если (FrameData.RenderThreadTimeSeconds >= TargetThreadTimeSeconds)
1336       Записывает в FrameData.bRenderThreadBound значение true
1339     Если (FrameData.RHIThreadTimeSeconds >= TargetThreadTimeSeconds)
1341       Записывает в FrameData.bRHIThreadBound значение true
1345     Если (FrameData.GPUTimeSeconds >= TargetThreadTimeSeconds)
1347       Записывает в FrameData.bGPUBound значение true
1355 Объявляет — const float MinFrameTimeToConsiderAsHitch = FEnginePerformanceTargets::GetHitchFrameTimeThresholdMS() * MSToSeconds;
1358 Если (DeltaSeconds >= MinFrameTimeToConsiderAsHitch)
1361   Объявляет — const float TimeSinceLastHitch = (float)(CurrentTime - LastHitchTime);
1364   Объявляет — const float MinTimeBetweenHitches = FEnginePerformanceTargets::GetMinTimeBetweenHitchesMS() * MSToSeconds;
1367   Если (TimeSinceLastHitch >= MinTimeBetweenHitches)
1371     Объявляет — const float HitchMultiplierAmount = FEnginePerformanceTargets::GetHitchToNonHitchRatio();
1374     Если (DeltaSeconds > (LastDeltaSeconds * HitchMultiplierAmount))
1378       Если (GGameThreadTime >= (MaxThreadTimeValue - EpsilonCycles))
1381         Записывает в FrameData.HitchStatus значение EFrameHitchType::GameThread
1383       Иначе
1383         Если (LocalRenderThreadTime >= (MaxThreadTimeValue - EpsilonCycles))
1386           Записывает в FrameData.HitchStatus значение EFrameHitchType::RenderThread
1388         Иначе
1388           Если (LocalRHIThreadTime >= (MaxThreadTimeValue - EpsilonCycles))
1391             Записывает в FrameData.HitchStatus значение EFrameHitchType::RHIThread
1393           Иначе
1393             Если (LocalGPUFrameTime >= (MaxThreadTimeValue - EpsilonCycles))
1396               Записывает в FrameData.HitchStatus значение EFrameHitchType::GPU
1398             Иначе
1401               Записывает в FrameData.HitchStatus значение EFrameHitchType::UnknownUnit
1405       Вызывает GEngine->OnHitchDetectedDelegate.Broadcast(FrameData.HitchStatus, DeltaSeconds)
1407       Записывает в LastHitchTime значение CurrentTime
1413 Записывает в LastDeltaSeconds значение DeltaSeconds
1418 Записывает в FrameData.DynamicResolutionScreenPercentage значение 100.0f
1420 Объявляет — FDynamicResolutionStateInfos DynamicResolutionStateInfos;
1421 Вызывает GEngine->GetDynamicResolutionCurrentStateInfos(/* out */ DynamicResolutionStateInfos)
1423 Если (DynamicResolutionStateInfos.Status == EDynamicResolutionStatus::Enabled || DynamicResolutionStateInfos.Status == EDynamicResolutionStatus::DebugForceEnabled)
1425   Записывает в FrameData.DynamicResolutionScreenPercentage значение DynamicResolutionStateInfos.ResolutionFractionApproximations[GDynamicPrimaryResolutionFraction] * 100.0f
1429 Возвращает FrameData
```

<a id="sym-1319148"></a>

## FPerformanceTrackingSystem::StartCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1432 · function

```
void FPerformanceTrackingSystem::StartCharting()
```

AST · строки 1432–1450

```
1434 Записывает в FPSChartStartTime значение FPlatformTime::Seconds()
1437 Записывает в LastTimeChartCreationTicked значение 0.0
1440 Вызывает GTargetFrameRatesForSummary.Reset()
1441 Объявляет — TArray<FString> InterestingFramerateStrings;
1442 Вызывает GFPSChartInterestingFramerates.GetValueOnGameThread().ParseIntoArray(InterestingFramerateStrings, TEXT(","))
1443 Перебор — for (FString FramerateString : InterestingFramerateStrings)
1445   Вызывает FramerateString.TrimStartAndEndInline()
1446   Вызывает GTargetFrameRatesForSummary.Add(FCString::Atoi(*FramerateString))
1449 Вызывает UE_LOGF(LogChartCreation, Log, "Started creating FPS charts at %f seconds", FPSChartStartTime)
```

<a id="sym-1319149"></a>

## FPerformanceTrackingSystem::StopCharting

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1452 · function

```
void FPerformanceTrackingSystem::StopCharting()
```

AST · строки 1452–1457

```
1454 Записывает в FPSChartStopTime значение FPlatformTime::Seconds()
1456 Вызывает UE_LOGF(LogChartCreation, Log, "Stopped creating FPS charts at %f seconds", FPSChartStopTime)
```

<a id="sym-1319150"></a>

## UEngine::TickPerformanceMonitoring

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1462 · function

```
void UEngine::TickPerformanceMonitoring(float DeltaSeconds)
```

AST · строки 1462–1499

```
1464 Вызывает LLM_SCOPE(ELLMTag::Stats)
1466 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1468   Вызывает FPlatformMisc::CustomNamedStat("NumDrawCallsRHI", (float)GNumDrawCallsRHI[0], "Rendering", "Count")
1469   Вызывает FPlatformMisc::CustomNamedStat("NumPrimitivesDrawnRHI", (float)GNumPrimitivesDrawnRHI[0], "Rendering", "Count")
1471   Вызывает FPlatformMisc::CustomNamedStat("MemoryUsed", (float)FPlatformMemory::GetMemoryUsedFast(), "Memory", "Bytes")
1474 Если (ActivePerformanceDataConsumers.Num() > 0)
1476   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ProcessActivePerfDataConsumers)
1478   Объявляет — const IPerformanceDataConsumer::FFrameData FrameData = GPerformanceTrackingSystem.AnalyzeFrame(DeltaSeconds);
1481   Перебор — for (TSharedPtr<IPerformanceDataConsumer> Consumer : GEngine->ActivePerformanceDataConsumers)
1483     Вызывает Consumer->ProcessFrame(FrameData)
1486   Ветка препроцессора — #if CSV_PROFILER && CSV_PROFILER_USE_CUSTOM_FRAME_TIMINGS
1495     Вызывает FCsvProfiler::Get()->EndFrame()
1496     Вызывает FCsvProfiler::Get()->BeginFrame()
```

<a id="sym-1319151"></a>

## UEngine::AddPerformanceDataConsumer

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1501 · function

```
void UEngine::AddPerformanceDataConsumer(TSharedPtr<IPerformanceDataConsumer> Consumer)
```

AST · строки 1501–1514

```
1503 Вызывает ActivePerformanceDataConsumers.Add(Consumer)
1505 Если (ActivePerformanceDataConsumers.Num() == 1)
1507   Записывает в GPerformanceTrackingSystem значение FPerformanceTrackingSystem()
1508   Вызывает GPerformanceTrackingSystem.StartCharting()
1511 Вызывает Consumer->StartCharting()
1513 Вызывает UE_LOGF(LogChartCreation, Verbose, "AddPerformanceDataConsumer DataConsumers Count:%d", ActivePerformanceDataConsumers.Num())
```

<a id="sym-1319152"></a>

## UEngine::RemovePerformanceDataConsumer

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1516 · function

```
void UEngine::RemovePerformanceDataConsumer(TSharedPtr<IPerformanceDataConsumer> Consumer)
```

AST · строки 1516–1528

```
1518 Вызывает Consumer->StopCharting()
1520 Вызывает ActivePerformanceDataConsumers.Remove(Consumer)
1522 Если (ActivePerformanceDataConsumers.Num() == 0)
1524   Вызывает GPerformanceTrackingSystem.StopCharting()
1527 Вызывает UE_LOGF(LogChartCreation, Verbose, "RemovePerformanceDataConsumer DataConsumers Count:%d", ActivePerformanceDataConsumers.Num())
```

<a id="sym-1319153"></a>

## UEngine::StartFPSChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1536 · function

```
void UEngine::StartFPSChart(const FString & Label,bool bRecordPerFrameTimes)
```

AST · строки 1536–1574

```
1538 Объявляет — const FDateTime CaptureStartTime = FDateTime::Now();
1540 Если (ActivePerformanceChart.IsValid())
1542   Вызывает ActivePerformanceChart->ChangeLabel(Label)
1544 Иначе
1546   Записывает в ActivePerformanceChart значение MakeShareable(new FPerformanceTrackingChart(CaptureStartTime, Label))
1547   Вызывает AddPerformanceDataConsumer(ActivePerformanceChart)
1550 Ветка препроцессора — #if ALLOW_DEBUG_FILES
1551   Если (bRecordPerFrameTimes)
1553     Если (!ActiveFrameTimesChart.IsValid())
1555       Записывает в ActiveFrameTimesChart значение MakeShareable(new FFineGrainedPerformanceTracker(CaptureStartTime))
1556       Вызывает AddPerformanceDataConsumer(ActiveFrameTimesChart)
1561 Ветка препроцессора — #if FPS_CHART_SUPPORT_CSV_PROFILE
1562   Если (GFPSChartDoCsvProfile.GetValueOnGameThread())
1564     Если (!FCsvProfiler::Get()->IsCapturing())
1566       Записывает в GFPSChartCSVProfileActive значение true
1567       Объявляет — FString OutputDirectory = FPerformanceTrackingSystem::CreateOutputDirectory(CaptureStartTime);
1568       Объявляет — const FString PlatformName = FPlatformProperties::PlatformName();
1569       Объявляет — FString CsvProfileFilename = TEXT("CsvProfile-") + CaptureStartTime.ToString() + TEXT("-") + PlatformName + TEXT(".csv");
1570       Вызывает FCsvProfiler::Get()->BeginCapture(-1, OutputDirectory, CsvProfileFilename)
```

<a id="sym-1319154"></a>

## UEngine::StopFPSChart

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1576 · function

```
void UEngine::StopFPSChart(const FString & InMapName)
```

AST · строки 1576–1608

```
1578 Если (ActivePerformanceChart.IsValid())
1580   Вызывает RemovePerformanceDataConsumer(ActivePerformanceChart)
1581   Вызывает ActivePerformanceChart->DumpFPSChart(InMapName)
1582   Вызывает ActivePerformanceChart.Reset()
1585 Ветка препроцессора — #if ALLOW_DEBUG_FILES
1586   Если (ActiveFrameTimesChart.IsValid())
1588     Вызывает RemovePerformanceDataConsumer(ActiveFrameTimesChart)
1590     Объявляет — const FString OutputDir = FPerformanceTrackingSystem::CreateOutputDirectory(ActiveFrameTimesChart->CaptureStartTime);
1591     Объявляет — const FString FrameTimeFilename = OutputDir / FPerformanceTrackingSystem::CreateFileNameForChart(TEXT("FPS"), InMapName, TEXT(".csv"));
1592     Вызывает ActiveFrameTimesChart->DumpFrameTimesToStatsLog(FrameTimeFilename)
1594     Вызывает ActiveFrameTimesChart.Reset()
1598 Ветка препроцессора — #if FPS_CHART_SUPPORT_CSV_PROFILE
1599   Если (GFPSChartCSVProfileActive)
1601     Записывает в GFPSChartCSVProfileActive значение false
1602     Если ( FCsvProfiler::Get()->IsCapturing() )
1604       Вызывает FCsvProfiler::Get()->EndCapture()
```

<a id="sym-1319155"></a>

## FPerformanceTrackingChart::DumpChartsToHTML

Source/Runtime/Engine/Private/ChartCreation.cpp, строка 1841 · function

```
void FPerformanceTrackingChart::DumpChartsToHTML(double WallClockElapsed,const TArray<const FPerformanceTrackingChart * > & Charts,const FString & InMapName,const FString & HTMLFilename)
```

AST · строки 1841–1887

```
1844 Объявляет — static const FString FPSChartPreamble(GFPSChartPreamble);
1845 Объявляет — static const FString FPSChartPostamble(GFPSChartPostamble);
1846 Объявляет — static const FString FPSChartRowStructure(GFPSChartRow);
1855 Объявляет — FString NewRows;
1856 Перебор — for (const FPerformanceTrackingChart* Chart : Charts)
1858   Объявляет — FString NewRow = FPSChartRowStructure;
1859   Объявляет — FDumpFPSChartToHTMLEndpoint HTMLEndpoint(*Chart, /*inout*/ NewRow);
1860   Вызывает HTMLEndpoint.DumpChart(WallClockElapsed, InMapName, DeviceProfileName)
1862   Обновляет NewRows операцией += с NewRow
1866 Объявляет — FString FPSChart;
1867 Если (FFileHelper::LoadFileToString(FPSChart, *HTMLFilename))
1870   Объявляет — const FString HeaderSeparator = "<UE4></UE4>";
1871   Объявляет — FString FPSChartBeforeCurrentRow, FPSChartAfterCurrentRow;
1872   Вызывает FPSChart.Split(*HeaderSeparator, &FPSChartBeforeCurrentRow, &FPSChartAfterCurrentRow)
1875   Записывает в FPSChart значение FPSChartPreamble + NewRows + FPSChartAfterCurrentRow
1877 Иначе
1880   Записывает в FPSChart значение FPSChartPreamble + NewRows + FPSChartPostamble
1884 Вызывает FFileHelper::SaveStringToFile(FPSChart, *HTMLFilename)
1886 Вызывает UE_LOGF(LogProfilingDebugging, Warning, "FPS Chart (HTML) saved to %ls", *IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*HTMLFilename))
```

<a id="sym-1319156"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/CheatManager.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCheatManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1319157"></a>

## UCheatManagerExtension::GetWorld

Source/Runtime/Engine/Private/CheatManager.cpp, строка 44 · function

```
UWorld * UCheatManagerExtension::GetWorld() const
```

AST · строки 44–52

```
46 Если (IsTemplate())
48   Возвращает nullptr
51 Возвращает GetOuterUCheatManager()->GetWorld()
```

<a id="sym-1319158"></a>

## UCheatManagerExtension::GetPlayerController

Source/Runtime/Engine/Private/CheatManager.cpp, строка 54 · function

```
APlayerController * UCheatManagerExtension::GetPlayerController() const
```

AST · строки 54–57

```
56 Возвращает GetOuterUCheatManager()->GetPlayerController()
```

<a id="sym-1319159"></a>

## UCheatManagerExtension::AddedToCheatManager_Implementation

Source/Runtime/Engine/Private/CheatManager.cpp, строка 59 · function

```
void UCheatManagerExtension::AddedToCheatManager_Implementation()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1319160"></a>

## UCheatManagerExtension::RemovedFromCheatManager_Implementation

Source/Runtime/Engine/Private/CheatManager.cpp, строка 63 · function

```
void UCheatManagerExtension::RemovedFromCheatManager_Implementation()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1319161"></a>

## UCheatManagerExtension::DoExtensionSpecificBugItLog

Source/Runtime/Engine/Private/CheatManager.cpp, строка 67 · function

```
void UCheatManagerExtension::DoExtensionSpecificBugItLog(FOutputDevice & OutputFile)
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1319162"></a>

## UCheatManager::UCheatManager

Source/Runtime/Engine/Private/CheatManager.cpp, строка 71 · function

```
UCheatManager::UCheatManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 71–82

```
72 Инициализирует — : Super(ObjectInitializer) , bToggleAILogging(false)
75 Записывает в DebugCameraControllerClass значение ADebugCameraController::StaticClass()
76 Записывает в DebugCapsuleHalfHeight значение 23.0f
77 Записывает в DebugCapsuleRadius значение 21.0f
78 Записывает в DebugTraceDistance значение 10000.0f
79 Записывает в DebugTraceDrawNormalLength значение 30.0f
80 Записывает в DebugTraceChannel значение ECC_Pawn
81 Записывает в bDebugCapsuleTraceComplex значение false
```

<a id="sym-1319163"></a>

## UCheatManager::OnPlayerEndPlayed

Source/Runtime/Engine/Private/CheatManager.cpp, строка 84 · function

```
void UCheatManager::OnPlayerEndPlayed(AActor * Player,EEndPlayReason::Type EndPlayReason)
```

AST · строки 84–91

```
86 Перебор — for (UCheatManagerExtension* CheatExtension : CheatManagerExtensions)
88   Вызывает CheatExtension->RemovedFromCheatManager()
90 Вызывает CheatManagerExtensions.Empty()
```

<a id="sym-1319164"></a>

## UCheatManager::ProcessConsoleExec

Source/Runtime/Engine/Private/CheatManager.cpp, строка 93 · function

```
bool UCheatManager::ProcessConsoleExec(const TCHAR * Cmd,FOutputDevice & Ar,UObject * Executor)
```

AST · строки 93–147

```
95 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
97   Объявляет — APlayerController* MyPC = GetOuterAPlayerController();
98   Если (MyPC->GetLocalRole() != ROLE_Authority)
100     Объявляет — const TCHAR* TestCmd = Cmd;
102     Объявляет — FString FunctionNameStr;
103     Если (FParse::Token(TestCmd, FunctionNameStr, true))
105       Объявляет — const FName FunctionName = FName(*FunctionNameStr, FNAME_Find);
107       Если (FunctionName != NAME_None)
110         Объявляет — UFunction* Function = FindFunction(FunctionName);
113         Если (Function == nullptr)
115           Перебор — for (UObject* CheatObject : CheatManagerExtensions)
117             Записывает в Function значение CheatObject ? CheatObject->FindFunction(FunctionName) : nullptr
118             Если (Function != nullptr)
120               Выходит из ближайшего цикла или switch — break;
125         Если ((Function != nullptr) && Function->HasAnyFunctionFlags(FUNC_BlueprintAuthorityOnly))
127           Если (ensureMsgf(GAllowActorScriptExecutionInEditor == false, TEXT("GAllowActorScriptExecutionInEditor must be false when executing commands.")))
129             Вызывает MyPC->ServerExec(Cmd)
131           Возвращает true
138 Перебор — for (UObject* CheatObject : CheatManagerExtensions)
140   Если ((CheatObject != nullptr) && CheatObject->ProcessConsoleExec(Cmd, Ar, Executor))
142     Возвращает true
146 Возвращает Super::ProcessConsoleExec(Cmd, Ar, Executor)
```

<a id="sym-1319165"></a>

## UCheatManager::FreezeFrame

Source/Runtime/Engine/Private/CheatManager.cpp, строка 149 · function

```
void UCheatManager::FreezeFrame(float delay)
```

AST · строки 149–163

```
151 Если (UWorld* World = GetWorld())
153   Если (AGameModeBase* GameMode = World->GetAuthGameMode())
155     Вызывает check(GetOuterAPlayerController() != NULL)
157     Объявляет — FCanUnpause DefaultCanUnpause;
158     Вызывает DefaultCanUnpause.BindUObject(GetOuterAPlayerController(), &APlayerController::DefaultCanUnpause)
159     Вызывает GameMode->SetPause(GetOuterAPlayerController(), DefaultCanUnpause)
160     Записывает в World->PauseDelay значение World->TimeSeconds + delay
```

<a id="sym-1319166"></a>

## UCheatManager::Teleport

Source/Runtime/Engine/Private/CheatManager.cpp, строка 165 · function

```
void UCheatManager::Teleport()
```

AST · строки 165–199

```
167 Объявляет — FVector ViewLocation;
168 Объявляет — FRotator ViewRotation;
169 Вызывает check(GetOuterAPlayerController() != NULL)
170 Вызывает GetOuterAPlayerController()->GetPlayerViewPoint( ViewLocation, ViewRotation )
172 Объявляет — FHitResult Hit;
174 Объявляет — APawn* AssociatedPawn = GetOuterAPlayerController()->GetPawn();
175 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(TeleportTrace), true, AssociatedPawn);
177 Объявляет — bool bHit = GetWorld()->LineTraceSingleByChannel(Hit, ViewLocation, ViewLocation + 1000000.f * ViewRotation.Vector(), ECC_Pawn, TraceParams);
178 Если ( bHit )
180   Обновляет Hit.Location операцией += с Hit.Normal * 4.0f
183 Если (AssociatedPawn != NULL)
185   Вызывает AssociatedPawn->TeleportTo( Hit.Location, AssociatedPawn->GetActorRotation() )
187 Иначе
189   Объявляет — ADebugCameraController* const DCC = Cast<ADebugCameraController>(GetOuter());
190   Если ((DCC != NULL) && (DCC->OriginalControllerRef != NULL))
192     Объявляет — APawn* OriginalControllerPawn = DCC->OriginalControllerRef->GetPawn();
193     Если (OriginalControllerPawn != NULL)
195       Вызывает OriginalControllerPawn->TeleportTo(Hit.Location, OriginalControllerPawn->GetActorRotation())
```

<a id="sym-1319167"></a>

## UCheatManager::ChangeSize

Source/Runtime/Engine/Private/CheatManager.cpp, строка 201 · function

```
void UCheatManager::ChangeSize(float F)
```

AST · строки 201–218

```
203 Объявляет — APawn* Pawn = GetOuterAPlayerController()->GetPawn();
206 Объявляет — ACharacter *Character = Cast<ACharacter>(Pawn);
207 Если (Character)
209   Объявляет — ACharacter* DefaultCharacter = Character->GetClass()->GetDefaultObject<ACharacter>();
210   Вызывает Character->GetCapsuleComponent()->SetCapsuleSize(DefaultCharacter->GetCapsuleComponent()->GetUnscaledCapsuleRadius() * F, DefaultCharacter->GetCapsuleComponent()->GetUnscaledCapsuleHalfHeight() * F)
212   Если (Character->GetMesh())
214     Вызывает Character->GetMesh()->SetRelativeScale3D(FVector(F))
216   Вызывает Character->TeleportTo(Character->GetActorLocation(), Character->GetActorRotation())
```

<a id="sym-1319168"></a>

## UCheatManager::Fly

Source/Runtime/Engine/Private/CheatManager.cpp, строка 221 · function

```
void UCheatManager::Fly()
```

AST · строки 221–238

```
223 Объявляет — APawn* Pawn = GetOuterAPlayerController()->GetPawn();
224 Если (Pawn != NULL)
226   Вызывает GetOuterAPlayerController()->ClientMessage(TEXT("You feel much lighter"))
228   Объявляет — ACharacter* Character = Cast<ACharacter>(Pawn);
229   Если (Character)
231     Вызывает Character->ClientCheatFly()
232     Если (!Character->IsLocallyControlled())
234       Вызывает Character->ClientCheatFly_Implementation()
```

<a id="sym-1319169"></a>

## UCheatManager::Walk

Source/Runtime/Engine/Private/CheatManager.cpp, строка 240 · function

```
void UCheatManager::Walk()
```

AST · строки 240–255

```
242 Объявляет — APawn* Pawn = GetOuterAPlayerController()->GetPawn();
243 Если (Pawn != NULL)
245   Объявляет — ACharacter* Character = Cast<ACharacter>(Pawn);
246   Если (Character)
248     Вызывает Character->ClientCheatWalk()
249     Если (!Character->IsLocallyControlled())
251       Вызывает Character->ClientCheatWalk_Implementation()
```

<a id="sym-1319170"></a>

## UCheatManager::Ghost

Source/Runtime/Engine/Private/CheatManager.cpp, строка 257 · function

```
void UCheatManager::Ghost()
```

AST · строки 257–274

```
259 Объявляет — APawn* Pawn = GetOuterAPlayerController()->GetPawn();
260 Если (Pawn != NULL)
262   Вызывает GetOuterAPlayerController()->ClientMessage(TEXT("You feel ethereal"))
264   Объявляет — ACharacter* Character = Cast<ACharacter>(Pawn);
265   Если (Character)
267     Вызывает Character->ClientCheatGhost()
268     Если (!Character->IsLocallyControlled())
270       Вызывает Character->ClientCheatGhost_Implementation()
```

<a id="sym-1319171"></a>

## UCheatManager::God

Source/Runtime/Engine/Private/CheatManager.cpp, строка 276 · function

```
void UCheatManager::God()
```

AST · строки 276–296

```
278 Объявляет — APawn* Pawn = GetOuterAPlayerController()->GetPawn();
279 Если (Pawn != nullptr)
281   Если (Pawn->CanBeDamaged())
283     Вызывает Pawn->SetCanBeDamaged(false)
284     Вызывает GetOuterAPlayerController()->ClientMessage(TEXT("God mode on"))
286   Иначе
288     Вызывает Pawn->SetCanBeDamaged(true)
289     Вызывает GetOuterAPlayerController()->ClientMessage(TEXT("God Mode off"))
292 Иначе
294   Вызывает GetOuterAPlayerController()->ClientMessage(TEXT("No APawn* possessed"))
```

<a id="sym-1319172"></a>

## UCheatManager::Slomo

Source/Runtime/Engine/Private/CheatManager.cpp, строка 298 · function

```
void UCheatManager::Slomo(float NewTimeDilation)
```

AST · строки 298–301

```
300 Вызывает GetOuterAPlayerController()->GetWorldSettings()->SetTimeDilation(NewTimeDilation)
```

<a id="sym-1319173"></a>

## UCheatManager::DamageTarget

Source/Runtime/Engine/Private/CheatManager.cpp, строка 303 · function

```
void UCheatManager::DamageTarget(float DamageAmount)
```

AST · строки 303–316

```
305 Объявляет — APlayerController* const MyPC = GetOuterAPlayerController();
306 Объявляет — FHitResult Hit;
307 Объявляет — AActor* TargetActor = GetTarget(MyPC, Hit);
308 Если (TargetActor)
310   Объявляет — FVector ActorForward, ActorSide, ActorUp;
311   Вызывает FQuatRotationMatrix(TargetActor->GetActorQuat()).GetScaledAxes(ActorForward, ActorSide, ActorUp)
313   Объявляет — FPointDamageEvent DamageEvent(DamageAmount, Hit, -ActorForward, UDamageType::StaticClass());
314   Вызывает TargetActor->TakeDamage(DamageAmount, DamageEvent, MyPC, MyPC->GetPawn())
```

<a id="sym-1319174"></a>

## UCheatManager::DestroyTarget

Source/Runtime/Engine/Private/CheatManager.cpp, строка 318 · function

```
void UCheatManager::DestroyTarget()
```

AST · строки 318–337

```
320 Объявляет — APlayerController* const MyPC = GetOuterAPlayerController();
321 Объявляет — FHitResult Hit;
322 Объявляет — AActor* TargetActor = GetTarget(MyPC, Hit);
323 Если (TargetActor)
325   Объявляет — APawn* Pawn = Cast<APawn>(TargetActor);
326   Если (Pawn != NULL)
328     Если ((Pawn->GetController() != NULL) && (Cast<APlayerController>(Pawn->GetController()) == NULL))
331       Вызывает Pawn->GetController()->Destroy()
335   Вызывает TargetActor->Destroy()
```

<a id="sym-1319175"></a>

## UCheatManager::DestroyAll

Source/Runtime/Engine/Private/CheatManager.cpp, строка 339 · function

```
void UCheatManager::DestroyAll(TSubclassOf<AActor> aClass)
```

AST · строки 339–358

```
341 Цикл — for (TActorIterator<AActor> It(GetWorld(),aClass); It; ++It)
343   Объявляет — AActor* A = *It;
344   Если (IsValidChecked(A))
346     Объявляет — APawn* Pawn = Cast<APawn>(A);
347     Если (Pawn != NULL)
349       Если ((Pawn->GetController() != NULL) && (Cast<APlayerController>(Pawn->GetController()) == NULL))
352         Вызывает Pawn->GetController()->Destroy()
355     Вызывает A->Destroy()
```

<a id="sym-1319176"></a>

## UCheatManager::DestroyAllPawnsExceptTarget

Source/Runtime/Engine/Private/CheatManager.cpp, строка 360 · function

```
void UCheatManager::DestroyAllPawnsExceptTarget()
```

AST · строки 360–384

```
362 Объявляет — APlayerController* const MyPC = GetOuterAPlayerController();
363 Объявляет — FHitResult Hit;
364 Объявляет — APawn* HitPawnTarget = Cast<APawn>(GetTarget(MyPC, Hit));
366 Если (HitPawnTarget)
368   Цикл — for (TActorIterator<APawn> It(GetWorld(), APawn::StaticClass()); It; ++It)
370     Объявляет — APawn* Pawn = *It;
371     Если (IsValidChecked(Pawn))
373       Если ((Pawn != HitPawnTarget) && Cast<APlayerController>(Pawn->GetController()) == NULL)
375         Если (Pawn->GetController() != NULL)
377           Вызывает Pawn->GetController()->Destroy()
379         Вызывает Pawn->Destroy()
```

<a id="sym-1319177"></a>

## UCheatManager::DestroyPawns

Source/Runtime/Engine/Private/CheatManager.cpp, строка 386 · function

```
void UCheatManager::DestroyPawns(TSubclassOf<APawn> aClass)
```

AST · строки 386–405

```
388 Если ( aClass == NULL )
390   Записывает в aClass значение APawn::StaticClass()
392 Цикл — for (TActorIterator<APawn> It(GetWorld(), aClass); It; ++It)
394   Объявляет — APawn* Pawn = *It;
395   Если ( Cast<APlayerController>(Pawn->GetController()) == NULL )
397     Если ( Pawn->GetController() != NULL )
399       Вызывает Pawn->GetController()->Destroy()
401     Вызывает Pawn->Destroy()
```

<a id="sym-1319178"></a>

## UCheatManager::Summon

Source/Runtime/Engine/Private/CheatManager.cpp, строка 407 · function

```
void UCheatManager::Summon(const FString & ClassName)
```

AST · строки 407–488

```
409 Вызывает UE_LOGF(LogCheatManager, Log, "Fabricate %ls", *ClassName )
411 Объявляет — bool bIsValidClassName = true;
412 Объявляет — FString FailureReason;
413 Если ( ClassName.Contains(TEXT(" ")) )
415   Записывает в FailureReason значение FString::Printf(TEXT("ClassName contains a space."))
416   Записывает в bIsValidClassName значение false
418 Иначе
418   Если ( !FPackageName::IsShortPackageName(ClassName) )
420     Если ( ClassName.Contains(TEXT(".")) )
422       Объявляет — FString PackageName;
423       Объявляет — FString ObjectName;
424       Вызывает ClassName.Split(TEXT("."), &PackageName, &ObjectName)
426       Объявляет — const bool bIncludeReadOnlyRoots = true;
427       Объявляет — FText Reason;
428       Если ( !FPackageName::IsValidLongPackageName(PackageName, bIncludeReadOnlyRoots, &Reason) )
430         Записывает в FailureReason значение Reason.ToString()
431         Записывает в bIsValidClassName значение false
434     Иначе
436       Записывает в FailureReason значение TEXT("Class names with a path must contain a dot. (i.e /Script/Engine.StaticMeshActor)")
437       Записывает в bIsValidClassName значение false
441 Объявляет — bool bSpawnedActor = false;
442 Если ( bIsValidClassName )
444   Объявляет — UClass* NewClass = UClass::TryFindTypeSlow<UClass>(ClassName);
446   Если ( NewClass )
448     Если ( NewClass->IsChildOf(AActor::StaticClass()) )
450       Объявляет — APlayerController* const MyPlayerController = GetOuterAPlayerController();
451       Если (MyPlayerController)
453         Объявляет — FRotator const SpawnRot = MyPlayerController->GetControlRotation();
454         Объявляет — FVector SpawnLoc = MyPlayerController->GetFocalLocation();
456         Обновляет SpawnLoc операцией += с 72.f * SpawnRot.Vector() + FVector(0.f, 0.f, 1.f) * 15.f
457         Объявляет — FActorSpawnParameters SpawnInfo;
458         Записывает в SpawnInfo.Instigator значение MyPlayerController->GetInstigator()
459         Объявляет — AActor* Actor = GetWorld()->SpawnActor(NewClass, &SpawnLoc, &SpawnRot, SpawnInfo );
460         Если ( Actor )
462           Записывает в bSpawnedActor значение true
464         Иначе
466           Записывает в FailureReason значение TEXT("SpawnActor failed.")
467           Записывает в bSpawnedActor значение false
471     Иначе
473       Записывает в FailureReason значение TEXT("Class is not derived from Actor.")
474       Записывает в bSpawnedActor значение false
477   Иначе
479     Записывает в FailureReason значение TEXT("Failed to find class.")
480     Записывает в bSpawnedActor значение false
484 Если ( !bSpawnedActor )
486   Вызывает UE_LOGF(LogCheatManager, Warning, "Failed to summon %ls. Reason: %ls", *ClassName, *FailureReason)
```

<a id="sym-1319179"></a>

## UCheatManager::PlayersOnly

Source/Runtime/Engine/Private/CheatManager.cpp, строка 490 · function

```
void UCheatManager::PlayersOnly()
```

AST · строки 490–503

```
492 Вызывает check( GetWorld() )
493 Если (GetWorld()->bPlayersOnly || GetWorld()->bPlayersOnlyPending)
495   Записывает в GetWorld()->bPlayersOnly значение false
496   Записывает в GetWorld()->bPlayersOnlyPending значение false
498 Иначе
500   Записывает в GetWorld()->bPlayersOnlyPending значение !GetWorld()->bPlayersOnlyPending
```

<a id="sym-1319180"></a>

## UCheatManager::ViewSelf

Source/Runtime/Engine/Private/CheatManager.cpp, строка 505 · function

```
void UCheatManager::ViewSelf()
```

AST · строки 505–517

```
507 Вызывает GetOuterAPlayerController()->ResetCameraMode()
508 Если ( GetOuterAPlayerController()->GetPawn() != NULL )
510   Вызывает GetOuterAPlayerController()->SetViewTarget(GetOuterAPlayerController()->GetPawn())
512 Иначе
514   Вызывает GetOuterAPlayerController()->SetViewTarget(GetOuterAPlayerController())
516 Вызывает GetOuterAPlayerController()->ClientMessage(LOCTEXT("OwnCamera", "Viewing from own camera").ToString(), TEXT("Event"))
```

<a id="sym-1319181"></a>

## UCheatManager::ViewPlayer

Source/Runtime/Engine/Private/CheatManager.cpp, строка 519 · function

```
void UCheatManager::ViewPlayer(const FString & S)
```

AST · строки 519–536

```
521 Объявляет — AController* Controller = NULL;
522 Цикл — for( FConstControllerIterator Iterator = GetWorld()->GetControllerIterator(); Iterator; ++Iterator )
524   Записывает в Controller значение Iterator->Get()
525   Если ( Controller->PlayerState && (FCString::Stricmp(*Controller->PlayerState->GetPlayerName(), *S) == 0 ) )
527     Выходит из ближайшего цикла или switch — break;
531 Если ( Controller && Controller->GetPawn() != NULL )
533   Вызывает GetOuterAPlayerController()->ClientMessage(FText::Format(LOCTEXT("ViewPlayer", "Viewing from {0}"), FText::FromString(Controller->PlayerState->GetPlayerName())).ToString(), TEXT("Event"))
534   Вызывает GetOuterAPlayerController()->SetViewTarget(Controller->GetPawn())
```

<a id="sym-1319182"></a>

## UCheatManager::ViewActor

Source/Runtime/Engine/Private/CheatManager.cpp, строка 538 · function

```
void UCheatManager::ViewActor(FName ActorName)
```

AST · строки 538–554

```
540 Цикл — for (FActorIterator It(GetWorld()); It; ++It)
542   Объявляет — AActor* A = *It;
543   Если (IsValid(A))
545     Если ( A->GetFName() == ActorName )
547       Вызывает GetOuterAPlayerController()->SetViewTarget(A)
548       Объявляет — static FName NAME_ThirdPerson = FName("ThirdPerson");
549       Вызывает GetOuterAPlayerController()->SetCameraMode(NAME_ThirdPerson)
550       Завершает вызов без значения
```

<a id="sym-1319183"></a>

## UCheatManager::ViewClass

Source/Runtime/Engine/Private/CheatManager.cpp, строка 556 · function

```
void UCheatManager::ViewClass(TSubclassOf<AActor> DesiredClass)
```

AST · строки 556–591

```
558 Объявляет — bool bFound = false;
559 Объявляет — AActor* First = NULL;
560 Цикл — for (TActorIterator<AActor> It(GetWorld(), DesiredClass); It; ++It)
562   Объявляет — AActor* TestActor = *It;
563   Если (IsValidChecked(TestActor))
565     Объявляет — AActor* Other = TestActor;
566     Если (bFound || (First == NULL))
568       Записывает в First значение Other
569       Если (bFound)
571         Выходит из ближайшего цикла или switch — break;
575     Если (Other == GetOuterAPlayerController()->PlayerCameraManager->GetViewTarget())
577       Записывает в bFound значение true
582 Если (First != NULL)
584   Вызывает GetOuterAPlayerController()->ClientMessage(FText::Format(LOCTEXT("ViewPlayer", "Viewing from {0}"), FText::FromString(First->GetHumanReadableName())).ToString(), TEXT("Event"))
585   Вызывает GetOuterAPlayerController()->SetViewTarget(First)
587 Иначе
589   Вызывает ViewSelf()
```

<a id="sym-1319184"></a>

## UCheatManager::SetLevelStreamingStatus

Source/Runtime/Engine/Private/CheatManager.cpp, строка 593 · function

```
void UCheatManager::SetLevelStreamingStatus(FName PackageName,bool bShouldBeLoaded,bool bShouldBeVisible)
```

AST · строки 593–627

```
595 Объявляет — UWorld* World = GetWorld();
596 Если (PackageName != NAME_All)
598   Цикл — for( FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator )
600     Если (APlayerController* PC = Iterator->Get())
602       Вызывает PC->ClientUpdateLevelStreamingStatus(PC->NetworkRemapPath(PackageName, false), bShouldBeLoaded, bShouldBeVisible, false, INDEX_NONE)
606 Иначе
608   Цикл — for( FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator )
610     Если (APlayerController* PC = Iterator->Get())
612       Объявляет — TArray<FUpdateLevelStreamingLevelStatus> LevelStatuses;
613       Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
615         Объявляет — FUpdateLevelStreamingLevelStatus& LevelStatus = *new(LevelStatuses) FUpdateLevelStreamingLevelStatus();
616         Записывает в LevelStatus.PackageName значение PC->NetworkRemapPath(StreamingLevel->GetWorldAssetPackageFName(), false)
617         Записывает в LevelStatus.bNewShouldBeLoaded значение bShouldBeLoaded
618         Записывает в LevelStatus.bNewShouldBeVisible значение bShouldBeVisible
619         Записывает в LevelStatus.bNewShouldBlockOnLoad значение false
620         Записывает в LevelStatus.bNewShouldBlockOnUnload значение false
621         Записывает в LevelStatus.LODIndex значение INDEX_NONE
623       Вызывает PC->ClientUpdateMultipleLevelsStreamingStatus(LevelStatuses)
```

<a id="sym-1319185"></a>

## UCheatManager::StreamLevelIn

Source/Runtime/Engine/Private/CheatManager.cpp, строка 629 · function

```
void UCheatManager::StreamLevelIn(FName PackageName)
```

Передаёт управление SetLevelStreamingStatus с аргументами PackageName, true, true. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает SetLevelStreamingStatus(PackageName, true, true)
```

<a id="sym-1319186"></a>

## UCheatManager::OnlyLoadLevel

Source/Runtime/Engine/Private/CheatManager.cpp, строка 634 · function

```
void UCheatManager::OnlyLoadLevel(FName PackageName)
```

Передаёт управление SetLevelStreamingStatus с аргументами PackageName, true, false. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает SetLevelStreamingStatus(PackageName, true, false)
```

<a id="sym-1319187"></a>

## UCheatManager::StreamLevelOut

Source/Runtime/Engine/Private/CheatManager.cpp, строка 639 · function

```
void UCheatManager::StreamLevelOut(FName PackageName)
```

Передаёт управление SetLevelStreamingStatus с аргументами PackageName, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает SetLevelStreamingStatus(PackageName, false, false)
```

<a id="sym-1319188"></a>

## UCheatManager::ToggleDebugCamera

Source/Runtime/Engine/Private/CheatManager.cpp, строка 644 · function

```
void UCheatManager::ToggleDebugCamera()
```

AST · строки 644–654

```
646 Если (IsDebugCameraActive())
648   Вызывает DisableDebugCamera()
650 Иначе
652   Вызывает EnableDebugCamera()
```

<a id="sym-1319189"></a>

## UCheatManager::IsDebugCameraActive

Source/Runtime/Engine/Private/CheatManager.cpp, строка 656 · function

```
bool UCheatManager::IsDebugCameraActive() const
```

AST · строки 656–659

```
658 Возвращает FDebugCameraManager::Get().IsDebugCameraActive(GetOuterAPlayerController())
```

<a id="sym-1319190"></a>

## UCheatManager::EnableDebugCamera

Source/Runtime/Engine/Private/CheatManager.cpp, строка 661 · function

```
void UCheatManager::EnableDebugCamera()
```

AST · строки 661–664

```
663 Вызывает FDebugCameraManager::Get().EnableDebugCamera(GetOuterAPlayerController())
```

<a id="sym-1319191"></a>

## UCheatManager::DisableDebugCamera

Source/Runtime/Engine/Private/CheatManager.cpp, строка 666 · function

```
void UCheatManager::DisableDebugCamera()
```

AST · строки 666–669

```
668 Вызывает FDebugCameraManager::Get().DisableDebugCamera(GetOuterAPlayerController())
```

<a id="sym-1319192"></a>

## UCheatManager::InitCheatManager

Source/Runtime/Engine/Private/CheatManager.cpp, строка 671 · function

```
void UCheatManager::InitCheatManager()
```

AST · строки 671–676

```
673 Вызывает ReceiveInitCheatManager()
674 Вызывает OnCheatManagerCreatedDelegate.Broadcast(this)
675 Вызывает GetOuterAPlayerController()->OnEndPlay.AddDynamic(this, &UCheatManager::OnPlayerEndPlayed)
```

<a id="sym-1319193"></a>

## UCheatManager::BeginDestroy

Source/Runtime/Engine/Private/CheatManager.cpp, строка 678 · function

```
void UCheatManager::BeginDestroy()
```

AST · строки 678–691

```
680 Ветка препроцессора — #if ENABLE_VISUAL_LOG
681   Если (bToggleAILogging && FVisualLogger::Get().IsRecording())
684     Вызывает FVisualLogger::Get().SetIsRecording(false)
685     Вызывает FVisualLogger::Get().SetIsRecordingToFile(false)
686     Записывает в bToggleAILogging значение false
687     Вызывает FVisualLogger::Get().SetIsRecordingOnServer(false)
690 Вызывает Super::BeginDestroy()
```

<a id="sym-1319194"></a>

## UCheatManager::ServerToggleAILogging_Validate

Source/Runtime/Engine/Private/CheatManager.cpp, строка 695 · function

```
bool UCheatManager::ServerToggleAILogging_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 695–698

```
697 Возвращает true
```

<a id="sym-1319195"></a>

## UCheatManager::ServerToggleAILogging_Implementation

Source/Runtime/Engine/Private/CheatManager.cpp, строка 700 · function

```
void UCheatManager::ServerToggleAILogging_Implementation()
```

AST · строки 700–735

```
702 Ветка препроцессора — #if ENABLE_VISUAL_LOG
703   Если (FVisualLogger::Get().IsRecordingToFile())
706     Вызывает FVisualLogger::Get().SetIsRecordingToFile(false)
707     Вызывает FVisualLogger::Get().SetIsRecording(false)
708     Записывает в bToggleAILogging значение false
710   Иначе
712     Вызывает FVisualLogger::Get().SetIsRecordingToFile(true)
713     Записывает в bToggleAILogging значение true
716   Вызывает FVisualLogger::Get().SetIsRecordingOnServer(bToggleAILogging)
717   Объявляет — UWorld *World = GetWorld();
718   Если (World)
720     Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
722       Объявляет — APlayerController* PC = Iterator->Get();
723       Если (PC)
725         Вызывает PC->OnServerStartedVisualLogger(bToggleAILogging)
729   Иначе
731     Вызывает GetOuterAPlayerController()->OnServerStartedVisualLogger(bToggleAILogging)
732     Вызывает GetOuterAPlayerController()->ClientMessage(FString::Printf(TEXT("VisLog recording is now %s"), FVisualLogger::Get().IsRecording() ? TEXT("Enabled") : TEXT("Disabled")))
```

<a id="sym-1319196"></a>

## UCheatManager::ToggleAILogging

Source/Runtime/Engine/Private/CheatManager.cpp, строка 739 · function

```
void UCheatManager::ToggleAILogging()
```

AST · строки 739–758

```
741 Ветка препроцессора — #if ENABLE_VISUAL_LOG
742   Объявляет — APlayerController* PC = GetOuterAPlayerController();
743   Если (!PC)
745     Завершает вызов без значения
748   Объявляет — UWorld *World = GetWorld();
749   Если (World && World->GetNetMode() == NM_Client)
751     Вызывает PC->ServerToggleAILogging()
753   Иначе
755     Вызывает ServerToggleAILogging()
```

<a id="sym-1319197"></a>

## UCheatManager::TickCollisionDebug

Source/Runtime/Engine/Private/CheatManager.cpp, строка 763 · function

```
void UCheatManager::TickCollisionDebug()
```

AST · строки 763–853

```
766 Если (bDebugCapsuleSweep)
768   Объявляет — APlayerController* PC = GetOuterAPlayerController();
769   Если (PC)
772     Объявляет — FVector ViewLoc;
773     Объявляет — FRotator ViewRot;
774     Вызывает PC->GetPlayerViewPoint(ViewLoc, ViewRot)
775     Объявляет — FVector ViewDir = ViewRot.Vector();
776     Объявляет — FVector End = ViewLoc + (DebugTraceDistance * ViewDir);
779     Объявляет — FCollisionQueryParams CapsuleParams(SCENE_QUERY_STAT(TickCollisionDebug), false, PC->GetPawn());
780     Записывает в CapsuleParams.bTraceComplex значение bDebugCapsuleTraceComplex
782     Если (bDebugCapsuleSweep)
785       Объявляет — FHitResult Result;
786       Объявляет — bool bHit = GetWorld()->SweepSingleByChannel(Result, ViewLoc, End, FQuat::Identity, DebugTraceChannel, FCollisionShape::MakeCapsule(DebugCapsuleRadius, DebugCapsuleHalfHeight), CapsuleParams);
787       Если (bHit)
789         Вызывает AddCapsuleSweepDebugInfo(ViewLoc, End, Result.ImpactPoint, Result.Normal, Result.ImpactNormal, Result.Location, DebugCapsuleHalfHeight, DebugCapsuleRadius, false, (Result.bStartPenetrating && Result.bBlockingHit)? true: false)
790         Вызывает UE_LOGF(LogCollision, Log, "Collision component (%ls) : Actor (%ls)", *GetNameSafe(Result.Component.Get()), *Result.HitObjectHandle.GetName())
797 Цикл — for (int32 TraceIdx=0; TraceIdx < DebugTraceInfoList.Num(); ++TraceIdx)
799   Объявляет — FDebugTraceInfo & TraceInfo = DebugTraceInfoList[TraceIdx];
800   Вызывает DrawDebugDirectionalArrow(GetWorld(), TraceInfo.LineTraceStart, TraceInfo.LineTraceEnd, 10.f, FColor::White, SDPG_World)
802   Если (CurrentTraceIndex == TraceIdx)
804     Если (TraceInfo.bInsideOfObject)
806       Вызывает DrawDebugCapsule(GetWorld(), TraceInfo.HitLocation, TraceInfo.CapsuleHalfHeight, TraceInfo.CapsuleRadius, FQuat::Identity, FColor(255,100,64))
808     Иначе
810       Вызывает DrawDebugCapsule(GetWorld(), TraceInfo.HitLocation, TraceInfo.CapsuleHalfHeight, TraceInfo.CapsuleRadius, FQuat::Identity, FColor(255,200,128))
813   Иначе
815     Если (TraceInfo.bInsideOfObject)
817       Вызывает DrawDebugCapsule(GetWorld(), TraceInfo.HitLocation, TraceInfo.CapsuleHalfHeight, TraceInfo.CapsuleRadius, FQuat::Identity, FColor(64,100,255))
819     Иначе
821       Вызывает DrawDebugCapsule(GetWorld(), TraceInfo.HitLocation, TraceInfo.CapsuleHalfHeight, TraceInfo.CapsuleRadius, FQuat::Identity, FColor(128,200,255))
825   Вызывает DrawDebugDirectionalArrow(GetWorld(), TraceInfo.HitNormalStart, TraceInfo.HitNormalEnd, 5, FColor(255,64,64), SDPG_World)
827   Вызывает DrawDebugDirectionalArrow(GetWorld(), TraceInfo.HitNormalStart, TraceInfo.HitImpactNormalEnd, 5, FColor(64,64,255), SDPG_World)
830 Объявляет — FLinearColor CurrentColor(255.f/255.f,96.f/255.f,96/255.f);
831 Объявляет — FLinearColor DeltaColor = (FLinearColor(1.0f, 1.0f, 1.0f, 1.0f) - CurrentColor)*0.1f;
832 Объявляет — int32 TotalCount=0;
834 Если ( DebugTracePawnInfoList.Num() > 0 )
837   Цикл — for (int32 TraceIdx=CurrentTracePawnIndex; TotalCount<10; TraceIdx=SAFE_TRACEINDEX_DECREASE(TraceIdx), CurrentColor+=DeltaColor, ++TotalCount)
839     Объявляет — FDebugTraceInfo & TraceInfo = DebugTracePawnInfoList[TraceIdx];
840     Вызывает DrawDebugDirectionalArrow(GetWorld(), TraceInfo.LineTraceStart, TraceInfo.LineTraceEnd, 10.f, FColor(200,200,100), SDPG_World)
842     Если (TraceInfo.bInsideOfObject)
844       Вызывает DrawDebugCapsule(GetWorld(), TraceInfo.HitLocation, TraceInfo.CapsuleHalfHeight, TraceInfo.CapsuleRadius, FQuat::Identity, FColor(64, 64, 255))
846     Иначе
848       Вызывает DrawDebugCapsule(GetWorld(), TraceInfo.HitLocation, TraceInfo.CapsuleHalfHeight, TraceInfo.CapsuleRadius, FQuat::Identity, CurrentColor.QuantizeRound())
850     Вызывает DrawDebugDirectionalArrow(GetWorld(), TraceInfo.HitNormalStart, TraceInfo.HitNormalEnd, 5.f, FColor(255,64,64), SDPG_World)
```

<a id="sym-1319198"></a>

## UCheatManager::AddCapsuleSweepDebugInfo

Source/Runtime/Engine/Private/CheatManager.cpp, строка 855 · function

```
void UCheatManager::AddCapsuleSweepDebugInfo(const FVector & LineTraceStart,const FVector & LineTraceEnd,const FVector & HitImpactLocation,const FVector & HitNormal,const FVector & HitImpactNormal,const FVector & HitLocation,float CapsuleHalfheight,float CapsuleRadius,bool bTracePawn,bool bInsideOfObject)
```

AST · строки 855–890

```
867 Если (bTracePawn)
871   Если (++CurrentTracePawnIndex>9)
873     Записывает в CurrentTracePawnIndex значение 0
877 Объявляет — FDebugTraceInfo & TraceInfo = (bTracePawn)?DebugTracePawnInfoList[CurrentTracePawnIndex]:DebugTraceInfoList[CurrentTraceIndex];
879 Записывает в TraceInfo.LineTraceStart значение LineTraceStart
880 Записывает в TraceInfo.LineTraceEnd значение LineTraceEnd
881 Записывает в TraceInfo.CapsuleHalfHeight значение CapsuleHalfheight
882 Записывает в TraceInfo.CapsuleRadius значение CapsuleRadius
883 Записывает в TraceInfo.HitLocation значение HitLocation
885 Записывает в TraceInfo.HitNormalStart значение HitImpactLocation
886 Записывает в TraceInfo.HitNormalEnd значение HitImpactLocation + (HitNormal*DebugTraceDrawNormalLength)
887 Записывает в TraceInfo.HitImpactNormalEnd значение HitImpactLocation + (HitImpactNormal*DebugTraceDrawNormalLength)
889 Записывает в TraceInfo.bInsideOfObject значение bInsideOfObject
```

<a id="sym-1319199"></a>

## UCheatManager::DebugCapsuleSweep

Source/Runtime/Engine/Private/CheatManager.cpp, строка 893 · function

```
void UCheatManager::DebugCapsuleSweep()
```

AST · строки 893–905

```
895 Записывает в bDebugCapsuleSweep значение !bDebugCapsuleSweep
896 Если (bDebugCapsuleSweep)
898   Записывает в CurrentTraceIndex значение DebugTraceInfoList.Num()
899   Вызывает DebugTraceInfoList.AddUninitialized(1)
901 Иначе
903   Вызывает DebugTraceInfoList.RemoveAt(CurrentTraceIndex)
```

<a id="sym-1319200"></a>

## UCheatManager::DebugCapsuleSweepSize

Source/Runtime/Engine/Private/CheatManager.cpp, строка 907 · function

```
void UCheatManager::DebugCapsuleSweepSize(float HalfHeight,float Radius)
```

AST · строки 907–911

```
909 Записывает в DebugCapsuleHalfHeight значение HalfHeight
910 Записывает в DebugCapsuleRadius значение Radius
```

<a id="sym-1319201"></a>

## UCheatManager::DebugCapsuleSweepChannel

Source/Runtime/Engine/Private/CheatManager.cpp, строка 913 · function

```
void UCheatManager::DebugCapsuleSweepChannel(enum ECollisionChannel Channel)
```

Выполняет присваивание DebugTraceChannel из Channel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 913–916

```
915 Записывает в DebugTraceChannel значение Channel
```

<a id="sym-1319202"></a>

## UCheatManager::DebugCapsuleSweepComplex

Source/Runtime/Engine/Private/CheatManager.cpp, строка 918 · function

```
void UCheatManager::DebugCapsuleSweepComplex(bool bTraceComplex)
```

Выполняет присваивание bDebugCapsuleTraceComplex из bTraceComplex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 918–921

```
920 Записывает в bDebugCapsuleTraceComplex значение bTraceComplex
```

<a id="sym-1319203"></a>

## UCheatManager::DebugCapsuleSweepCapture

Source/Runtime/Engine/Private/CheatManager.cpp, строка 923 · function

```
void UCheatManager::DebugCapsuleSweepCapture()
```

AST · строки 923–927

```
925 Операция — ++CurrentTraceIndex
926 Вызывает DebugTraceInfoList.AddUninitialized(1)
```

<a id="sym-1319204"></a>

## UCheatManager::DebugCapsuleSweepPawn

Source/Runtime/Engine/Private/CheatManager.cpp, строка 929 · function

```
void UCheatManager::DebugCapsuleSweepPawn()
```

AST · строки 929–941

```
931 Записывает в bDebugCapsuleSweepPawn значение !bDebugCapsuleSweepPawn
932 Если (bDebugCapsuleSweepPawn)
934   Записывает в CurrentTracePawnIndex значение 0
936   Если (DebugTracePawnInfoList.Num() == 0)
938     Вызывает DebugTracePawnInfoList.AddUninitialized(10)
```

<a id="sym-1319205"></a>

## UCheatManager::DebugCapsuleSweepClear

Source/Runtime/Engine/Private/CheatManager.cpp, строка 943 · function

```
void UCheatManager::DebugCapsuleSweepClear()
```

AST · строки 943–958

```
945 Записывает в CurrentTraceIndex значение 0
946 Вызывает DebugTraceInfoList.Empty()
947 Вызывает DebugTracePawnInfoList.Empty()
948 Если (bDebugCapsuleSweep)
950   Вызывает DebugTraceInfoList.AddUninitialized(1)
953 Если (bDebugCapsuleSweepPawn)
955   Записывает в CurrentTracePawnIndex значение 0
956   Вызывает DebugTracePawnInfoList.AddUninitialized(10)
```

<a id="sym-1319206"></a>

## UCheatManager::TestCollisionDistance

Source/Runtime/Engine/Private/CheatManager.cpp, строка 960 · function

```
void UCheatManager::TestCollisionDistance()
```

AST · строки 960–991

```
962 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
963   Объявляет — APlayerController* PC = GetOuterAPlayerController();
964   Если (PC)
967     Объявляет — FVector ViewLoc;
968     Объявляет — FRotator ViewRot;
969     Вызывает PC->GetPlayerViewPoint(ViewLoc, ViewRot)
971     Вызывает FlushPersistentDebugLines( GetOuterAPlayerController()->GetWorld() )
974     Цикл — for (FThreadSafeObjectIterator Iter(AVolume::StaticClass()); Iter; ++Iter)
976       Объявляет — AVolume * Volume = Cast<AVolume>(*Iter);
978       Если (Volume->GetClass()->GetDefaultObject() != Volume)
980         Объявляет — FVector ClosestPoint(0,0,0);
981         Объявляет — float Distance = Volume->GetBrushComponent()->GetDistanceToCollision(ViewLoc, ClosestPoint);
982         Объявляет — float NormalizedDistance = FMath::Clamp<float>(Distance, 0.f, 1000.f)/1000.f;
983         Объявляет — FColor DrawColor(255*NormalizedDistance, 255*(1-NormalizedDistance), 0);
984         Вызывает DrawDebugLine(GetWorld(), ViewLoc, ClosestPoint, DrawColor, true)
986         Вызывает UE_LOGF(LogCheatManager, Log, "Distance to (%ls) is %0.2f", *Volume->GetName(), Distance)
```

<a id="sym-1319207"></a>

## UCheatManager::DumpOnlineSessionState

Source/Runtime/Engine/Private/CheatManager.cpp, строка 993 · function

```
void UCheatManager::DumpOnlineSessionState()
```

AST · строки 993–996

```
995 Вызывает UOnlineEngineInterface::Get()->DumpSessionState(GetWorld())
```

<a id="sym-1319208"></a>

## UCheatManager::DumpPartyState

Source/Runtime/Engine/Private/CheatManager.cpp, строка 998 · function

```
void UCheatManager::DumpPartyState()
```

AST · строки 998–1001

```
1000 Вызывает UOnlineEngineInterface::Get()->DumpPartyState(GetWorld())
```

<a id="sym-1319209"></a>

## UCheatManager::DumpChatState

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1003 · function

```
void UCheatManager::DumpChatState()
```

AST · строки 1003–1006

```
1005 Вызывает UOnlineEngineInterface::Get()->DumpChatState(GetWorld())
```

<a id="sym-1319210"></a>

## UCheatManager::DumpVoiceMutingState

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1008 · function

```
void UCheatManager::DumpVoiceMutingState()
```

AST · строки 1008–1019

```
1010 Вызывает UE_LOGF(LogCheatManager, Display, "")
1011 Вызывает UE_LOGF(LogCheatManager, Display, "-------------------------------------------------------------")
1012 Вызывает UE_LOGF(LogCheatManager, Display, "")
1015 Вызывает UOnlineEngineInterface::Get()->DumpVoiceState(GetWorld())
1018 Вызывает UE_LOGF(LogCheatManager, Display, "\n%ls", *DumpMutelistState(GetWorld()))
```

<a id="sym-1319211"></a>

## UCheatManager::GetWorld

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1021 · function

```
UWorld * UCheatManager::GetWorld() const
```

AST · строки 1021–1029

```
1023 Если (IsTemplate())
1025   Возвращает nullptr
1028 Возвращает GetOuterAPlayerController()->GetWorld()
```

<a id="sym-1319212"></a>

## UCheatManager::BugItGo

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1031 · function

```
void UCheatManager::BugItGo(float X,float Y,float Z,float Pitch,float Yaw,float Roll)
```

AST · строки 1031–1036

```
1033 Объявляет — FVector TheLocation(X, Y, Z);
1034 Объявляет — FRotator TheRotation(Pitch, Yaw, Roll);
1035 Вызывает BugItWorker( TheLocation, TheRotation )
```

<a id="sym-1319213"></a>

## UCheatManager::BugItGoString

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1039 · function

```
void UCheatManager::BugItGoString(const FString & TheLocation,const FString & TheRotation)
```

AST · строки 1039–1066

```
1041 Объявляет — const TCHAR* Stream = *TheLocation;
1042 Объявляет — FVector Vect(ForceInit);
1043 Записывает в Vect.X значение FCString::Atof(Stream)
1044 Записывает в Stream значение FCString::Strstr(Stream,TEXT(","))
1045 Если ( Stream )
1047   Записывает в Vect.Y значение FCString::Atof(++Stream)
1048   Записывает в Stream значение FCString::Strstr(Stream,TEXT(","))
1049   Если ( Stream )
1050     Записывает в Vect.Z значение FCString::Atof(++Stream)
1053 Объявляет — const TCHAR* RotStream = *TheRotation;
1054 Объявляет — FRotator Rotation(ForceInit);
1055 Записывает в Rotation.Pitch значение FCString::Atof(RotStream)
1056 Записывает в RotStream значение FCString::Strstr(RotStream,TEXT(","))
1057 Если ( RotStream )
1059   Записывает в Rotation.Yaw значение FCString::Atof(++RotStream)
1060   Записывает в RotStream значение FCString::Strstr(RotStream,TEXT(","))
1061   Если ( RotStream )
1062     Записывает в Rotation.Roll значение FCString::Atof(++RotStream)
1065 Вызывает BugItWorker(Vect, Rotation)
```

<a id="sym-1319214"></a>

## UCheatManager::BugItWorker

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1069 · function

```
void UCheatManager::BugItWorker(FVector TheLocation,FRotator TheRotation)
```

AST · строки 1069–1088

```
1071 Вызывает UE_LOGF(LogCheatManager, Log, "BugItGo to: %ls %ls", *TheLocation.ToString(), *TheRotation.ToString() )
1074 Вызывает Ghost()
1076 Объявляет — APlayerController* const MyPlayerController = GetOuterAPlayerController();
1077 Объявляет — APawn* const MyPawn = MyPlayerController->GetPawn();
1078 Если (MyPawn)
1080   Вызывает MyPawn->TeleportTo(TheLocation, TheRotation)
1081   Вызывает MyPawn->FaceRotation(TheRotation, 0.0f)
1083 Вызывает MyPlayerController->SetControlRotation(TheRotation)
1086 Вызывает Ghost()
1087 Вызывает GetOuterAPlayerController()->ClientMessage(TEXT("BugItGo: Ghost mode is ON"))
```

<a id="sym-1319215"></a>

## UCheatManager::BugIt

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1091 · function

```
void UCheatManager::BugIt(const FString & ScreenShotDescription)
```

AST · строки 1091–1119

```
1093 Объявляет — APlayerController* const MyPlayerController = GetOuterAPlayerController();
1096 Объявляет — const FString BaseFile = FString::Printf(TEXT("%s%s/%s_"), *FPaths::BugItDir(), *ScreenShotDescription, *ScreenShotDescription);
1097 Объявляет — FString ScreenShotFile;
1100 Вызывает FFileHelper::GenerateNextBitmapFilename(BaseFile, TEXT("png"), ScreenShotFile)
1103 Вызывает MyPlayerController->ConsoleCommand( FString::Printf(TEXT("BUGSCREENSHOTWITHHUDINFO %s"), *ScreenShotFile))
1105 Объявляет — FVector ViewLocation;
1106 Объявляет — FRotator ViewRotation;
1107 Вызывает MyPlayerController->GetPlayerViewPoint( ViewLocation, ViewRotation )
1109 Если ( MyPlayerController->GetPawn() != NULL )
1111   Записывает в ViewLocation значение MyPlayerController->GetPawn()->GetActorLocation()
1114 Объявляет — FString GoString, LocString;
1115 Вызывает BugItStringCreator( ViewLocation, ViewRotation, GoString, LocString )
1118 Вызывает LogOutBugItGoToLogFile( ScreenShotDescription, ScreenShotFile, GoString, LocString )
```

<a id="sym-1319216"></a>

## UCheatManager::BugItStringCreator

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1121 · function

```
void UCheatManager::BugItStringCreator(FVector ViewLocation,FRotator ViewRotation,FString & GoString,FString & LocString)
```

AST · строки 1121–1128

```
1123 Записывает в GoString значение FString::Printf(TEXT("BugItGo %f %f %f %f %f %f"), ViewLocation.X, ViewLocation.Y, ViewLocation.Z, ViewRotation.Pitch, ViewRotation.Yaw, ViewRotation.Roll)
1124 Вызывает UE_LOGF(LogCheatManager, Log, "%ls", *GoString)
1126 Записывает в LocString значение FString::Printf(TEXT("?BugLoc=%s?BugRot=%s"), *ViewLocation.ToString(), *ViewRotation.ToString())
1127 Вызывает UE_LOGF(LogCheatManager, Log, "%ls", *LocString)
```

<a id="sym-1319217"></a>

## UCheatManager::FlushLog

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1130 · function

```
void UCheatManager::FlushLog()
```

AST · строки 1130–1134

```
1132 Вызывает GLog->FlushThreadedLogs()
1133 Вызывает GLog->Flush()
```

<a id="sym-1319218"></a>

## UCheatManager::LogLoc

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1136 · function

```
void UCheatManager::LogLoc()
```

AST · строки 1136–1149

```
1138 Объявляет — APlayerController* const MyPlayerController = GetOuterAPlayerController();
1140 Объявляет — FVector ViewLocation;
1141 Объявляет — FRotator ViewRotation;
1142 Вызывает MyPlayerController->GetPlayerViewPoint( ViewLocation, ViewRotation )
1143 Если ( MyPlayerController->GetPawn() != NULL )
1145   Записывает в ViewLocation значение MyPlayerController->GetPawn()->GetActorLocation()
1147 Объявляет — FString GoString, LocString;
1148 Вызывает BugItStringCreator( ViewLocation, ViewRotation, GoString, LocString )
```

<a id="sym-1319219"></a>

## UCheatManager::SetWorldOrigin

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1151 · function

```
void UCheatManager::SetWorldOrigin()
```

AST · строки 1151–1171

```
1153 Объявляет — UWorld* World = GetWorld();
1154 Вызывает check(World)
1156 Объявляет — APlayerController* const MyPlayerController = GetOuterAPlayerController();
1158 Объявляет — FVector ViewLocation;
1159 Объявляет — FRotator ViewRotation;
1160 Вызывает MyPlayerController->GetPlayerViewPoint( ViewLocation, ViewRotation )
1161 Если ( MyPlayerController->GetPawn() != NULL )
1163   Записывает в ViewLocation значение MyPlayerController->GetPawn()->GetActorLocation()
1167 Записывает в ViewLocation.Z значение 0
1169 Объявляет — FIntVector NewOrigin = FIntVector(ViewLocation.X, ViewLocation.Y, ViewLocation.Z) + World->OriginLocation;
1170 Вызывает World->RequestNewWorldOrigin(NewOrigin)
```

<a id="sym-1319220"></a>

## UCheatManager::SetMouseSensitivityToDefault

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1173 · function

```
void UCheatManager::SetMouseSensitivityToDefault()
```

AST · строки 1173–1192

```
1175 Объявляет — UPlayerInput* PlayerInput = GetOuterAPlayerController()->PlayerInput;
1176 Если (PlayerInput)
1179   Перебор — for (const FInputAxisConfigEntry& AxisConfigEntry : GetDefault<UInputSettings>()->AxisConfig)
1181     Объявляет — const FKey AxisKey = AxisConfigEntry.AxisKeyName;
1182     Если (AxisKey == EKeys::MouseX)
1184       Вызывает PlayerInput->SetMouseSensitivity(AxisConfigEntry.AxisProperties.Sensitivity,PlayerInput->GetMouseSensitivityY())
1186     Иначе
1186       Если (AxisKey == EKeys::MouseY)
1188         Вызывает PlayerInput->SetMouseSensitivity(PlayerInput->GetMouseSensitivityX(),AxisConfigEntry.AxisProperties.Sensitivity)
```

<a id="sym-1319221"></a>

## UCheatManager::InvertMouse

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1194 · function

```
void UCheatManager::InvertMouse()
```

AST · строки 1194–1201

```
1196 Объявляет — UPlayerInput* PlayerInput = GetOuterAPlayerController()->PlayerInput;
1197 Если (PlayerInput)
1199   Вызывает PlayerInput->InvertAxisKey(EKeys::MouseY)
```

<a id="sym-1319222"></a>

## UCheatManager::CheatScript

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1203 · function

```
void UCheatManager::CheatScript(FString ScriptName)
```

AST · строки 1203–1231

```
1205 Объявляет — APlayerController* const PlayerController = GetOuterAPlayerController();
1206 Объявляет — ULocalPlayer* const LocalPlayer = PlayerController ? Cast<ULocalPlayer>(PlayerController->Player) : nullptr;
1208 Объявляет — UConsole* ConsoleToDisplayResults = (LocalPlayer && LocalPlayer->ViewportClient) ? LocalPlayer->ViewportClient->ViewportConsole : nullptr;
1211 Объявляет — const FConfigSection* CommandsToRun = GConfig->GetSection(*FString::Printf(TEXT("CheatScript.%s"), *ScriptName), 0, GGameIni);
1213 Если (CommandsToRun)
1215   Цикл — for (FConfigSectionMap::TConstIterator It(*CommandsToRun); It; ++It)
1218     Если (ConsoleToDisplayResults)
1220       Объявляет — FString const S = FString::Printf(TEXT("> %s"), *It.Value().GetValue());
1221       Вызывает ConsoleToDisplayResults->OutputText(S)
1224     Вызывает PlayerController->ConsoleCommand(*It.Value().GetValue(), /*bWriteToLog=*/ true)
1227 Иначе
1229   Вызывает UE_LOGF(LogCheatManager, Warning, "Can't find section 'CheatScript.%ls' in DefaultGame.ini", *ScriptName)
```

<a id="sym-1319223"></a>

## UCheatManager::LogOutBugItGoToLogFile

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1233 · function

```
void UCheatManager::LogOutBugItGoToLogFile(const FString & InScreenShotDesc,const FString & InScreenShotPath,const FString & InGoString,const FString & InLocString)
```

AST · строки 1233–1269

```
1235 Ветка препроцессора — #if ALLOW_DEBUG_FILES
1237   Вызывает IFileManager::Get().MakeDirectory( *FPaths::GetPath(InScreenShotPath))
1240   Объявляет — const FString BaseFileName = FPaths::GetBaseFilename(InScreenShotPath, false);
1241   Объявляет — const FString FullFileName = BaseFileName + TEXT(".txt");
1243   Объявляет — FOutputDeviceFile OutputFile(*FullFileName);
1245   Вызывает OutputFile.Logf( TEXT("Dumping BugIt data chart at %s using build %s built from changelist %i"), *FDateTime::Now().ToString(), FApp::GetBuildVersion(), GetChangeListNumberForPerfTesting() )
1247   Объявляет — const FString MapNameStr = GetWorld()->GetMapName();
1249   Вызывает OutputFile.Logf( TEXT("MapName: %s"), *MapNameStr )
1251   Вызывает OutputFile.Logf( TEXT("Description: %s"), *InScreenShotDesc )
1252   Вызывает OutputFile.Logf( TEXT("%s"), *InGoString )
1253   Вызывает OutputFile.Logf( TEXT("%s"), *InLocString )
1255   Вызывает OutputFile.Logf( TEXT(" ---=== GameSpecificData ===--- ") )
1256   Вызывает DoGameSpecificBugItLog(OutputFile)
1260   Вызывает OutputFile.TearDown()
1262   Ветка препроцессора — #if PLATFORM_DESKTOP
1263     Вызывает FPlatformApplicationMisc::ClipboardCopy(*InGoString)
1267   Вызывает SendDataToPCViaUnrealConsole( TEXT("UE_PROFILER!BUGIT:"), *(FullFileName) )
```

<a id="sym-1319224"></a>

## UCheatManager::DoGameSpecificBugItLog

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1271 · function

```
bool UCheatManager::DoGameSpecificBugItLog(FOutputDevice & OutputFile)
```

AST · строки 1271–1282

```
1273 Перебор — for (UCheatManagerExtension* Extension : CheatManagerExtensions)
1275   Если (Extension)
1277     Вызывает Extension->DoExtensionSpecificBugItLog(OutputFile)
1281 Возвращает true
```

<a id="sym-1319225"></a>

## UCheatManager::GetTarget

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1284 · function

```
AActor * UCheatManager::GetTarget(APlayerController * PlayerController,struct FHitResult & OutHit)
```

AST · строки 1284–1303

```
1286 Если ((PlayerController == NULL) || (PlayerController->PlayerCameraManager == NULL))
1288   Возвращает NULL
1291 Вызывает check(GetWorld() != NULL)
1292 Объявляет — FVector const CamLoc = PlayerController->PlayerCameraManager->GetCameraLocation();
1293 Объявляет — FRotator const CamRot = PlayerController->PlayerCameraManager->GetCameraRotation();
1295 Объявляет — FCollisionQueryParams TraceParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true, PlayerController->GetPawn());
1296 Объявляет — bool bHit = GetWorld()->LineTraceSingleByChannel(OutHit, CamLoc, CamRot.Vector() * 100000.f + CamLoc, ECC_Pawn, TraceParams);
1297 Если (bHit)
1299   Вызывает check(OutHit.HitObjectHandle.FetchActor() != nullptr)
1300   Возвращает OutHit.HitObjectHandle.FetchActor()
1302 Возвращает NULL
```

<a id="sym-1319226"></a>

## UCheatManager::SpawnServerStatReplicator

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1306 · function

```
void UCheatManager::SpawnServerStatReplicator()
```

AST · строки 1306–1328

```
1308 Вызывает DestroyServerStatReplicator()
1310 Объявляет — AGameModeBase* GameModeBase = GetWorld()->GetAuthGameMode();
1311 Если (GameModeBase != nullptr && GameModeBase->IsNetMode(NM_DedicatedServer))
1313   Вызывает check(GameModeBase->ServerStatReplicator == nullptr)
1315   Объявляет — APlayerController* PlayerController = GetOuterAPlayerController();
1316   Если (PlayerController->NetConnection != nullptr && PlayerController->NetConnection->Driver != nullptr)
1319     Записывает в PlayerController->NetConnection->Driver->bCollectNetStats значение true
1321   Объявляет — FActorSpawnParameters SpawnInfo;
1322   Записывает в SpawnInfo.Name значение FName("ServerStatReplicatorInst")
1323   Записывает в SpawnInfo.Owner значение PlayerController
1324   Записывает в GameModeBase->ServerStatReplicator значение GetWorld()->SpawnActor<AServerStatReplicator>(SpawnInfo)
1325   Вызывает UE_LOGF(LogCheatManager, Log, "Spawned stat replicator (%ls) for owner (%ls)", *GameModeBase->ServerStatReplicator->GetName(), *PlayerController->GetName())
```

<a id="sym-1319227"></a>

## UCheatManager::DestroyServerStatReplicator

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1330 · function

```
void UCheatManager::DestroyServerStatReplicator()
```

AST · строки 1330–1347

```
1332 Объявляет — AGameModeBase* GameModeBase = GetWorld()->GetAuthGameMode();
1333 Если (GameModeBase != nullptr && GameModeBase->ServerStatReplicator != nullptr)
1335   Вызывает UE_LOGF(LogCheatManager, Log, "Destroying stat replicator (%ls)", *GameModeBase->ServerStatReplicator->GetName())
1336   Вызывает GameModeBase->ServerStatReplicator->Destroy(true)
1337   Записывает в GameModeBase->ServerStatReplicator значение nullptr
1340   Объявляет — APlayerController* PlayerController = GetOuterAPlayerController();
1341   Если (PlayerController->NetConnection != nullptr && PlayerController->NetConnection->Driver != nullptr)
1344     Записывает в PlayerController->NetConnection->Driver->bCollectNetStats значение false
```

<a id="sym-1319228"></a>

## UCheatManager::ToggleServerStatReplicatorClientOverwrite

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1349 · function

```
void UCheatManager::ToggleServerStatReplicatorClientOverwrite()
```

AST · строки 1349–1360

```
1351 Объявляет — APlayerController* PlayerController = GetOuterAPlayerController();
1352 Если (ensure(PlayerController))
1354   Объявляет — AServerStatReplicator* ServerStatReplicator = FindObject<AServerStatReplicator>(PlayerController->GetLevel(), TEXT("ServerStatReplicatorInst"));
1355   Если (ServerStatReplicator != nullptr)
1357     Записывает в ServerStatReplicator->bOverwriteClientStats значение !ServerStatReplicator->bOverwriteClientStats
```

<a id="sym-1319229"></a>

## UCheatManager::ToggleServerStatReplicatorUpdateStatNet

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1362 · function

```
void UCheatManager::ToggleServerStatReplicatorUpdateStatNet()
```

AST · строки 1362–1373

```
1364 Объявляет — APlayerController* PlayerController = GetOuterAPlayerController();
1365 Если (ensure(PlayerController))
1367   Объявляет — AServerStatReplicator* ServerStatReplicator = FindObject<AServerStatReplicator>(PlayerController->GetLevel(), TEXT("ServerStatReplicatorInst"));
1368   Если (ServerStatReplicator != nullptr)
1370     Записывает в ServerStatReplicator->bUpdateStatNet значение !ServerStatReplicator->bUpdateStatNet
```

<a id="sym-1319230"></a>

## UCheatManager::UpdateSafeArea

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1375 · function

```
void UCheatManager::UpdateSafeArea()
```

Передаёт управление FCoreDelegates::OnSafeFrameChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1375–1378

```
1377 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Broadcast()
```

<a id="sym-1319231"></a>

## UCheatManager::AddCheatManagerExtension

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1380 · function

```
void UCheatManager::AddCheatManagerExtension(UCheatManagerExtension * CheatObject)
```

AST · строки 1380–1390

```
1382 Если (ensure(CheatObject))
1384   Если (!CheatManagerExtensions.Contains(CheatObject))
1386     Вызывает CheatManagerExtensions.Add(CheatObject)
1387     Вызывает CheatObject->AddedToCheatManager()
```

<a id="sym-1319232"></a>

## UCheatManager::RemoveCheatManagerExtension

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1392 · function

```
void UCheatManager::RemoveCheatManagerExtension(UCheatManagerExtension * CheatObject)
```

AST · строки 1392–1403

```
1394 Если (ensure(CheatObject))
1396   Объявляет — int32 CheatExtensionIdx = CheatManagerExtensions.IndexOfByKey(CheatObject);
1397   Если (CheatExtensionIdx != INDEX_NONE)
1399     Вызывает CheatManagerExtensions.RemoveAt(CheatExtensionIdx)
1400     Вызывает CheatObject->RemovedFromCheatManager()
```

<a id="sym-1319233"></a>

## UCheatManager::FindCheatManagerExtension

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1405 · function

```
UCheatManagerExtension * UCheatManager::FindCheatManagerExtension(const UClass * InClass) const
```

AST · строки 1405–1416

```
1407 Перебор — for (UCheatManagerExtension* CheatObject : CheatManagerExtensions)
1409   Если (CheatObject && CheatObject->IsA(InClass))
1411     Возвращает CheatObject
1415 Возвращает nullptr
```

<a id="sym-1319234"></a>

## UCheatManager::FindCheatManagerExtensionInterface

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1418 · function

```
UCheatManagerExtension * UCheatManager::FindCheatManagerExtensionInterface(const UClass * InClass) const
```

AST · строки 1418–1429

```
1420 Перебор — for (UCheatManagerExtension* CheatObject : CheatManagerExtensions)
1422   Если (CheatObject && CheatObject->GetClass()->ImplementsInterface(InClass))
1424     Возвращает CheatObject
1428 Возвращает nullptr
```

<a id="sym-1319235"></a>

## UCheatManager::RegisterForOnCheatManagerCreated

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1431 · function

```
FDelegateHandle UCheatManager::RegisterForOnCheatManagerCreated(FOnCheatManagerCreated::FDelegate && Delegate)
```

AST · строки 1431–1444

```
1433 Цикл — for (TObjectIterator<UCheatManager> CheatIt; CheatIt; ++CheatIt)
1435   Объявляет — UCheatManager* CheatInstance = *CheatIt;
1436   Если (CheatInstance->GetOuter()->IsA(APlayerController::StaticClass()))
1438     Вызывает Delegate.Execute(CheatInstance)
1443 Возвращает OnCheatManagerCreatedDelegate.Add(MoveTemp(Delegate))
```

<a id="sym-1319236"></a>

## UCheatManager::UnregisterFromOnCheatManagerCreated

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1446 · function

```
void UCheatManager::UnregisterFromOnCheatManagerCreated(FDelegateHandle DelegateHandle)
```

Передаёт управление OnCheatManagerCreatedDelegate.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1446–1449

```
1448 Вызывает OnCheatManagerCreatedDelegate.Remove(DelegateHandle)
```

<a id="sym-1319237"></a>

## UCheatManager::GetPlayerController

Source/Runtime/Engine/Private/CheatManager.cpp, строка 1451 · function

```
APlayerController * UCheatManager::GetPlayerController() const
```

Возвращает результат GetOuterAPlayerController без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1451–1454

```
1453 Возвращает GetOuterAPlayerController()
```

<a id="sym-1319238"></a>

## Chaos::VisualDebugger::TraceHelpers::GetObjetPointerFromID

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.cpp, строка 27 · function

```
const TObject * Chaos::VisualDebugger::TraceHelpers::GetObjetPointerFromID(int32 ID)
```

AST · строки 27–37

```
29 Объявляет — constexpr bool bEvenIfGarbage = false;
30 Объявляет — const FUObjectItem* ObjectItem = GUObjectArray.IndexToValidObject(ID, bEvenIfGarbage);
31 Если (const TObject* CastedObject = Cast<TObject>(ObjectItem ? static_cast<const UObject*>(ObjectItem->GetObject()) : nullptr))
33   Возвращает CastedObject
36 Возвращает nullptr
```

<a id="sym-1319239"></a>

## Chaos::VisualDebugger::TraceHelpers::GetWorldSolverID

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.cpp, строка 39 · function

```
int32 Chaos::VisualDebugger::TraceHelpers::GetWorldSolverID(const UWorld * World)
```

AST · строки 39–47

```
41 Если (Chaos::FPhysicsSolver* Solver = World->GetPhysicsScene() ? World->GetPhysicsScene()->GetSolver() : nullptr)
43   Возвращает Solver->GetChaosVDContextData().Id
46 Возвращает INDEX_NONE
```

<a id="sym-1319240"></a>

## Chaos::VisualDebugger::TraceHelpers::CreateSceneQueryContextHelper

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.cpp, строка 49 · function

```
FChaosVDContext Chaos::VisualDebugger::TraceHelpers::CreateSceneQueryContextHelper()
```

AST с фрагментами · строки 49–74

```
51 Если (!FChaosVisualDebuggerTrace::IsTracing())
53   Возвращает FChaosVDContext()
56 Объявляет — FChaosVDContext CurrentCVDContext;
57 Вызывает CVD_GET_CURRENT_CONTEXT(CurrentCVDContext)
59 Объявляет — FChaosVDContext NewSceneQueryContext;
60 Записывает в NewSceneQueryContext.Id значение FChaosVDRuntimeModule::Get().GenerateUniqueID()
61 Вызывает NewSceneQueryContext.SetDataChannel(CVDDC_SceneQueries)
63 Если (CurrentCVDContext.Type == static_cast<int32>(EChaosVDContextType::Query) || CurrentCVDContext.Type == static_cast<int32>(EChaosVDContextType::SubTraceQuery))
65   Записывает в NewSceneQueryContext.OwnerID значение CurrentCVDContext.Id
66   Записывает в NewSceneQueryContext.Type значение static_cast<int32>(EChaosVDContextType::SubTraceQuery)
68 Иначе
70   Записывает в NewSceneQueryContext.Type значение static_cast<int32>(EChaosVDContextType::Query)
73 Возвращает NewSceneQueryContext
```

<a id="sym-1319241"></a>

## Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.cpp, строка 76 · function

```
void Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper(const UWorld * World,const FPhysicsGeometry * Geom,const FTransform & StartGeomPose,const FVector & EndLocation,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,EChaosVDSceneQueryType Type,EChaosVDSceneQueryMode Mode,bool bIsRetry)
```

AST · строки 76–99

```
78 Если (!FChaosVisualDebuggerTrace::IsTracing())
80   Завершает вызов без значения
85 Объявляет — FChaosVDCollisionQueryParams CVDCollisionParams;
86 Вызывает CVDCollisionParams.CopyFrom(Params)
88 Вызывает CVDCollisionParams.IgnoredActorsNames.Reserve(Params.GetIgnoredSourceObjects().Num())
89 Вызывает CVDCollisionParams.IgnoredComponentsNames.Reserve(Params.GetIgnoredComponents().Num())
90 Вызывает Algo::Transform(Params.GetIgnoredSourceObjects(), CVDCollisionParams.IgnoredActorsNames, [](uint32 ID){ return GetFNameSafe(GetObjetPointerFromID<AActor>(ID)); } )
91 Вызывает Algo::Transform(Params.GetIgnoredComponents(), CVDCollisionParams.IgnoredComponentsNames, [](uint32 ID){ return GetFNameSafe(GetObjetPointerFromID<UActorComponent>(ID)); } )
93 Объявляет — FChaosVDCollisionResponseParams CVDCollisionResponseParams;
94 Вызывает CVDCollisionResponseParams.CopyFrom(ResponseParams)
95 Объявляет — FChaosVDCollisionObjectQueryParams CVDCollisionObjectParams;
96 Вызывает CVDCollisionObjectParams.CopyFrom(ObjectParams)
98 Вызывает CVD_TRACE_SCENE_QUERY_START(Geom, StartGeomPose.GetRotation(), StartGeomPose.GetLocation(), EndLocation, TraceChannel, MoveTemp(CVDCollisionParams), MoveTemp(CVDCollisionResponseParams), MoveTemp(CVDCollisionObjectParams), Type, Mode, TraceHelpers::GetWorldSolverID(World), bIsRetry)
```

<a id="sym-1319242"></a>

## Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper::__anonc84362ee0102

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.cpp, строка 90 · function

```
Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper::__anonc84362ee0102(uint32 ID)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает GetFNameSafe(GetObjetPointerFromID<AActor>(ID))
```

<a id="sym-1319243"></a>

## Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper::__anonc84362ee0202

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.cpp, строка 91 · function

```
Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper::__anonc84362ee0202(uint32 ID)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает GetFNameSafe(GetObjetPointerFromID<UActorComponent>(ID))
```

<a id="sym-1319244"></a>

## Chaos::VisualDebugger::TraceHelpers::GetWorldSolverID

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.h, строка 30 · prototype

```
int32 Chaos::VisualDebugger::TraceHelpers::GetWorldSolverID(const UWorld * World)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319239)

<a id="sym-1319245"></a>

## Chaos::VisualDebugger::TraceHelpers::CreateSceneQueryContextHelper

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.h, строка 33 · prototype

```
FChaosVDContext Chaos::VisualDebugger::TraceHelpers::CreateSceneQueryContextHelper()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319240)

Комментарий исходника

```
Creates a CVD context with all the data required to trace a scene query
```

<a id="sym-1319246"></a>

## Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper

Source/Runtime/Engine/Private/Collision/ChaosVDSQTraceHelper.h, строка 36 · prototype

```
void Chaos::VisualDebugger::TraceHelpers::TraceCVDSceneQueryStartHelper(const UWorld * World,const FPhysicsGeometry * Geom,const FTransform & StartGeomPose,const FVector & EndLocation,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,EChaosVDSceneQueryType Type,EChaosVDSceneQueryMode Mode,bool bIsRetry)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319241)

Комментарий исходника

```
Process types not accessible in the Chaos module, and call the CVD trace to perform the trace of the scene query
```

<a id="sym-1319247"></a>

## FCollisionQueryFlag::Get

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 26 · function

```
FCollisionQueryFlag & FCollisionQueryFlag::Get()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static FCollisionQueryFlag CollisionQueryFlag;
29 Возвращает CollisionQueryFlag
```

<a id="sym-1319248"></a>

## FCollisionQueryParams::FCollisionQueryParams

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 35 · function

```
FCollisionQueryParams::FCollisionQueryParams(FName InTraceTag,const TStatId & InStatId,bool bInTraceComplex,const AActor * InIgnoreActor)
```

AST · строки 35–60

```
37 Записывает в bTraceComplex значение bInTraceComplex
38 Записывает в MobilityType значение EQueryMobilityType::Any
39 Записывает в TraceTag значение InTraceTag
40 Записывает в StatId значение InStatId
41 Записывает в bFindInitialOverlaps значение true
42 Записывает в bReturnFaceIndex значение false
43 Записывает в bReturnPhysicalMaterial значение false
44 Записывает в bComponentListUnique значение true
45 Записывает в IgnoreMask значение 0
46 Записывает в bIgnoreBlocks значение false
47 Записывает в bIgnoreTouches значение false
48 Записывает в bSkipNarrowPhase значение false
49 Вызывает AddIgnoredActor(InIgnoreActor)
50 Если (InIgnoreActor != NULL)
52   Записывает в OwnerTag значение InIgnoreActor->GetFName()
55 Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
56   Записывает в bDebugQuery значение false
58 Записывает в bTraceIntoSubComponents значение true
59 Записывает в bReplaceHitWithSubComponents значение true
```

<a id="sym-1319249"></a>

## IsQueryCollisionEnabled

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 63 · function

```
bool IsQueryCollisionEnabled(const UPrimitiveComponent * PrimComponent)
```

AST · строки 63–68

```
65 Объявляет — const ECollisionEnabled::Type CollisionEnabled = PrimComponent->GetCollisionEnabled();
67 Возвращает CollisionEnabledHasQuery(CollisionEnabled)
```

<a id="sym-1319250"></a>

## CheckForCollision

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 70 · function

```
bool CheckForCollision(const AActor * Actor)
```

AST · строки 70–86

```
75 Ветка препроцессора — #if WITH_EDITOR
76   Объявляет — bool bCheckForCollision = false;
77   Если (Actor)
79     Объявляет — const UWorld* World = Actor->GetWorld();
80     Записывает в bCheckForCollision значение World && World->IsGameWorld()
82   Ветка препроцессора — #else
83     Объявляет — const bool bCheckForCollision = true;
85 Возвращает bCheckForCollision
```

<a id="sym-1319251"></a>

## CheckForCollision

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 89 · function

```
bool CheckForCollision(const UPrimitiveComponent * PrimComponent)
```

AST · строки 89–105

```
94 Ветка препроцессора — #if WITH_EDITOR
95   Объявляет — bool bCheckForCollision = false;
96   Если (PrimComponent)
98     Объявляет — const UWorld* World = PrimComponent->GetWorld();
99     Записывает в bCheckForCollision значение World && World->IsGameWorld()
101   Ветка препроцессора — #else
102     Объявляет — const bool bCheckForCollision = true;
104 Возвращает bCheckForCollision
```

<a id="sym-1319252"></a>

## FCollisionQueryParams::Internal_AddIgnoredSourceObject

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 107 · function

```
void FCollisionQueryParams::Internal_AddIgnoredSourceObject(const FWeakObjectPtr & WeakPtr)
```

AST · строки 107–139

```
109 Если (WeakPtr.IsValid())
111   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
116     Если (UE::RemoteObject::Handle::IsOwned(WeakPtr.GetRemoteId()))
118       Объявляет — constexpr bool bEvenIfGarbage = true;
119       Объявляет — constexpr bool bOnGameThread = true;
120       Вызывает check(WeakPtr.IsValid(bEvenIfGarbage, bOnGameThread))
123       Объявляет — const UObject* DoNotMutateLocalCopy = StaticFindObjectFastInternal(WeakPtr.GetRemoteId());
126       Объявляет — const int32 UniqueId = GUObjectArray.ObjectToIndex(DoNotMutateLocalCopy);
127       Вызывает AddIgnoredSourceObject(UniqueId)
129     Вызывает IgnoreSourceObjectReferences.Add(FRemoteObjectReference(WeakPtr))
130     Ветка препроцессора — #else
131       Объявляет — UObject * Obj = WeakPtr.Get();
133       Если (Obj != nullptr)
135         Вызывает AddIgnoredSourceObject(Obj->GetUniqueID())
```

<a id="sym-1319253"></a>

## FCollisionQueryParams::AddIgnoredActor

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 141 · function

```
void FCollisionQueryParams::AddIgnoredActor(const AActor * InIgnoreActor)
```

Передаёт управление AddIgnoredSourceObject с аргументами InIgnoreActor. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает AddIgnoredSourceObject(InIgnoreActor)
```

<a id="sym-1319254"></a>

## FCollisionQueryParams::AddIgnoredActor

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 146 · function

```
void FCollisionQueryParams::AddIgnoredActor(const uint32 InIgnoreActorID)
```

Передаёт управление AddIgnoredSourceObject с аргументами InIgnoreActorID. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает AddIgnoredSourceObject(InIgnoreActorID)
```

<a id="sym-1319255"></a>

## FCollisionQueryParams::AddIgnoredActors

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 151 · function

```
void FCollisionQueryParams::AddIgnoredActors(const TArray<AActor * > & InIgnoreActors)
```

AST · строки 151–157

```
153 Цикл — for (int32 Idx = 0; Idx < InIgnoreActors.Num(); ++Idx)
155   Вызывает AddIgnoredActor(InIgnoreActors[Idx])
```

<a id="sym-1319256"></a>

## FCollisionQueryParams::AddIgnoredActors

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 159 · function

```
void FCollisionQueryParams::AddIgnoredActors(const TArray<const AActor * > & InIgnoreActors)
```

AST · строки 159–165

```
161 Цикл — for (int32 Idx = 0; Idx < InIgnoreActors.Num(); ++Idx)
163   Вызывает AddIgnoredActor(InIgnoreActors[Idx])
```

<a id="sym-1319257"></a>

## FCollisionQueryParams::AddIgnoredActors

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 167 · function

```
void FCollisionQueryParams::AddIgnoredActors(const TArray<TWeakObjectPtr<const AActor>> & InIgnoreActors)
```

AST · строки 167–173

```
169 Цикл — for (int32 Idx = 0; Idx < InIgnoreActors.Num(); ++Idx)
171   Вызывает Internal_AddIgnoredSourceObject(static_cast<FWeakObjectPtr>(InIgnoreActors[Idx]))
```

<a id="sym-1319258"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 175 · function

```
void FCollisionQueryParams::AddIgnoredSourceObject(const uint32 InIgnoreActorID)
```

AST · строки 175–183

```
177 Вызывает IgnoreSourceObjects.Add(InIgnoreActorID)
179 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
180   Объявляет — UObject* Obj = (UObject*)GUObjectArray.IndexToObject(InIgnoreActorID)->GetObject();
181   Вызывает IgnoreSourceObjectReferences.Add(FRemoteObjectReference(Obj))
```

<a id="sym-1319259"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 185 · function

```
void FCollisionQueryParams::AddIgnoredSourceObject(const UObject * InIgnoreObject)
```

AST · строки 185–194

```
187 Если (InIgnoreObject)
189   Вызывает AddIgnoredSourceObject(InIgnoreObject->GetUniqueID())
190   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
191     Вызывает IgnoreSourceObjectReferences.Add(FRemoteObjectReference(InIgnoreObject))
```

<a id="sym-1319260"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 196 · function

```
void FCollisionQueryParams::AddIgnoredSourceObject(const TWeakObjectPtr<const UObject> & InIgnoreObject)
```

AST · строки 196–199

```
198 Вызывает Internal_AddIgnoredSourceObject(static_cast<FWeakObjectPtr>(InIgnoreObject))
```

<a id="sym-1319261"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 201 · function

```
void FCollisionQueryParams::AddIgnoredSourceObject(const FRemoteObjectReference & ObjectRef)
```

AST · строки 201–204

```
203 Вызывает Internal_AddIgnoredSourceObject(ObjectRef.ToWeakPtr())
```

<a id="sym-1319262"></a>

## FCollisionQueryParams::AddIgnoredSourceObjects

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 206 · function

```
void FCollisionQueryParams::AddIgnoredSourceObjects(const TArray<UObject * > & InIgnoreObjects)
```

AST · строки 206–212

```
208 Цикл — for (int32 Idx = 0; Idx < InIgnoreObjects.Num(); ++Idx)
210   Вызывает AddIgnoredSourceObject(InIgnoreObjects[Idx])
```

<a id="sym-1319263"></a>

## FCollisionQueryParams::AddIgnoredSourceObjects

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 214 · function

```
void FCollisionQueryParams::AddIgnoredSourceObjects(const TArray<const UObject * > & InIgnoreObjects)
```

AST · строки 214–220

```
216 Цикл — for (int32 Idx = 0; Idx < InIgnoreObjects.Num(); ++Idx)
218   Вызывает AddIgnoredSourceObject(InIgnoreObjects[Idx])
```

<a id="sym-1319264"></a>

## FCollisionQueryParams::AddIgnoredSourceObjects

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 222 · function

```
void FCollisionQueryParams::AddIgnoredSourceObjects(const TArray<TWeakObjectPtr<const UObject>> & InIgnoreObjects)
```

AST · строки 222–228

```
224 Цикл — for (int32 Idx = 0; Idx < InIgnoreObjects.Num(); ++Idx)
226   Вызывает AddIgnoredSourceObject(InIgnoreObjects[Idx])
```

<a id="sym-1319265"></a>

## FCollisionQueryParams::Internal_AddIgnoredComponent

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 230 · function

```
void FCollisionQueryParams::Internal_AddIgnoredComponent(const UPrimitiveComponent * InIgnoreComponent)
```

AST · строки 230–236

```
232 Если (InIgnoreComponent && (!CheckForCollision(InIgnoreComponent) || IsQueryCollisionEnabled(InIgnoreComponent)))
234   Вызывает Internal_AddIgnoredComponent(InIgnoreComponent->GetUniqueID())
```

<a id="sym-1319266"></a>

## FCollisionQueryParams::AddIgnoredComponent

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 238 · function

```
void FCollisionQueryParams::AddIgnoredComponent(const UPrimitiveComponent * InIgnoreComponent)
```

AST · строки 238–248

```
240 Вызывает Internal_AddIgnoredComponent(InIgnoreComponent)
242 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
243   Если (InIgnoreComponent != nullptr)
245     Вызывает IgnoreComponentReferences.Add(FRemoteObjectReference(InIgnoreComponent))
```

<a id="sym-1319267"></a>

## FCollisionQueryParams::AddIgnoredComponent

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 250 · function

```
void FCollisionQueryParams::AddIgnoredComponent(const TWeakObjectPtr<UPrimitiveComponent> & InIgnoreComponent)
```

AST · строки 250–268

```
252 Если (InIgnoreComponent.IsValid())
254   Объявляет — bool bIsValidIgnore = true;
256   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
257     Объявляет — FRemoteObjectReference RemoteObjectRef(InIgnoreComponent);
258     Вызывает IgnoreComponentReferences.Add(RemoteObjectRef)
260     Записывает в bIsValidIgnore значение UE::RemoteObject::Handle::IsOwned(RemoteObjectRef.GetRemoteId())
263   Если (bIsValidIgnore)
265     Вызывает Internal_AddIgnoredComponent(InIgnoreComponent.Get())
```

<a id="sym-1319268"></a>

## FCollisionQueryParams::AddIgnoredComponent

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 270 · function

```
void FCollisionQueryParams::AddIgnoredComponent(const FRemoteObjectReference & InComponentRef)
```

AST · строки 270–293

```
272 Объявляет — FWeakObjectPtr WeakPtr = InComponentRef.ToWeakPtr();
273 Если (WeakPtr.IsValid())
275   Объявляет — bool bIsValidIgnore = true;
276   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
277     Вызывает IgnoreComponentReferences.Add(InComponentRef)
279     Записывает в bIsValidIgnore значение UE::RemoteObject::Handle::IsOwned(InComponentRef.GetRemoteId())
281   Если (bIsValidIgnore)
283     Объявляет — UObject* Obj = WeakPtr.Get();
285     Если (Obj != nullptr)
287       Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Obj);
288       Вызывает check(PrimitiveComponent)
289       Вызывает Internal_AddIgnoredComponent(PrimitiveComponent)
```

<a id="sym-1319269"></a>

## FCollisionQueryParams::AddIgnoredComponents

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 295 · function

```
void FCollisionQueryParams::AddIgnoredComponents(const TArray<UPrimitiveComponent * > & InIgnoreComponents)
```

AST · строки 295–301

```
297 Перебор — for (const UPrimitiveComponent* IgnoreComponent : InIgnoreComponents)
299   Вызывает AddIgnoredComponent(IgnoreComponent)
```

<a id="sym-1319270"></a>

## FCollisionQueryParams::AddIgnoredComponents

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 303 · function

```
void FCollisionQueryParams::AddIgnoredComponents(const TArray<TWeakObjectPtr<UPrimitiveComponent>> & InIgnoreComponents)
```

AST · строки 303–309

```
305 Перебор — for (TWeakObjectPtr<UPrimitiveComponent> IgnoreComponent : InIgnoreComponents)
307   Вызывает AddIgnoredComponent(IgnoreComponent)
```

<a id="sym-1319271"></a>

## FCollisionQueryParams::AddIgnoredComponent_LikelyDuplicatedRoot

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 311 · function

```
void FCollisionQueryParams::AddIgnoredComponent_LikelyDuplicatedRoot(const UPrimitiveComponent * InIgnoreComponent)
```

AST · строки 311–327

```
313 Если (InIgnoreComponent && (!CheckForCollision(InIgnoreComponent) || IsQueryCollisionEnabled(InIgnoreComponent)))
317   Объявляет — const uint32 ComponentID = InIgnoreComponent->GetUniqueID();
318   Если (IgnoreComponents.Num() == 0 || IgnoreComponents[0] != ComponentID)
320     Вызывает IgnoreComponents.Add(ComponentID)
321     Записывает в bComponentListUnique значение false
322     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
323       Вызывает IgnoreComponentReferences.Add(FRemoteObjectReference(InIgnoreComponent))
```

<a id="sym-1319272"></a>

## FCollisionQueryParams::Internal_AddIgnoredComponent

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 329 · function

```
void FCollisionQueryParams::Internal_AddIgnoredComponent(const uint32 ComponentID)
```

AST · строки 329–333

```
331 Вызывает IgnoreComponents.Add(ComponentID)
332 Записывает в bComponentListUnique значение false
```

<a id="sym-1319273"></a>

## FCollisionQueryParams::GetIgnoredComponents

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 335 · function

```
const FCollisionQueryParams::IgnoreComponentsArrayType & FCollisionQueryParams::GetIgnoredComponents() const
```

Границы Ctags · строки 335–362

```
337 Если (!bComponentListUnique)
340   Записывает в bComponentListUnique значение true
341   Если (IgnoreComponents.Num() > 1)
345     Вызывает IgnoreComponents.Sort()
346     Объявляет — uint32* U = IgnoreComponents.GetData();
347     Объявляет — uint32* D = U+1;
348     Объявляет — uint32* E = U + IgnoreComponents.Num();
349     Цикл с условием — while (D != E)
351       Если (*U != *D)
353         Записывает в *(++U) значение *D
355       Обновляет D операцией += с 1
357     Вызывает IgnoreComponents.SetNum(U - IgnoreComponents.GetData() + 1, EAllowShrinking::No)
361 Возвращает IgnoreComponents
```

<a id="sym-1319274"></a>

## FCollisionQueryParams::SetNumIgnoredComponents

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 364 · function

```
void FCollisionQueryParams::SetNumIgnoredComponents(int32 NewNum)
```

AST · строки 364–378

```
366 Если (NewNum > 0)
369   Если (NewNum < IgnoreComponents.Num())
371     Вызывает IgnoreComponents.SetNum(NewNum, EAllowShrinking::No)
374 Иначе
376   Вызывает ClearIgnoredComponents()
```

<a id="sym-1319275"></a>

## FSeparatingAxisPointCheck::TestSeparatingAxisCommon

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 383 · function

```
bool FSeparatingAxisPointCheck::TestSeparatingAxisCommon(const FVector & Axis,float ProjectedPolyMin,float ProjectedPolyMax)
```

AST · строки 383–419

```
385 Объявляет — const float ProjectedCenter = FVector::DotProduct(Axis, BoxCenter);
386 Объявляет — const float ProjectedExtent = FVector::DotProduct(Axis.GetAbs(), BoxExtent);
387 Объявляет — const float ProjectedBoxMin = ProjectedCenter - ProjectedExtent;
388 Объявляет — const float ProjectedBoxMax = ProjectedCenter + ProjectedExtent;
390 Если (ProjectedPolyMin > ProjectedBoxMax || ProjectedPolyMax < ProjectedBoxMin)
392   Возвращает false
395 Если (bCalcLeastPenetration)
397   Объявляет — const float AxisMagnitudeSqr = Axis.SizeSquared();
398   Если (AxisMagnitudeSqr > (UE_SMALL_NUMBER * UE_SMALL_NUMBER))
400     Объявляет — const float InvAxisMagnitude = FMath::InvSqrt(AxisMagnitudeSqr);
401     Объявляет — const float MinPenetrationDist = (ProjectedBoxMax - ProjectedPolyMin) * InvAxisMagnitude;
402     Объявляет — const float MaxPenetrationDist = (ProjectedPolyMax - ProjectedBoxMin) * InvAxisMagnitude;
404     Если (MinPenetrationDist < BestDist)
406       Записывает в BestDist значение MinPenetrationDist
407       Записывает в HitNormal значение -Axis * InvAxisMagnitude
410     Если (MaxPenetrationDist < BestDist)
412       Записывает в BestDist значение MaxPenetrationDist
413       Записывает в HitNormal значение Axis * InvAxisMagnitude
418 Возвращает true
```

<a id="sym-1319276"></a>

## FSeparatingAxisPointCheck::TestSeparatingAxisTriangle

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 421 · function

```
bool FSeparatingAxisPointCheck::TestSeparatingAxisTriangle(const FVector & Axis)
```

AST · строки 421–430

```
423 Объявляет — const float ProjectedV0 = FVector::DotProduct(Axis, PolyVertices[0]);
424 Объявляет — const float ProjectedV1 = FVector::DotProduct(Axis, PolyVertices[1]);
425 Объявляет — const float ProjectedV2 = FVector::DotProduct(Axis, PolyVertices[2]);
426 Объявляет — const float ProjectedTriMin = FMath::Min3(ProjectedV0, ProjectedV1, ProjectedV2);
427 Объявляет — const float ProjectedTriMax = FMath::Max3(ProjectedV0, ProjectedV1, ProjectedV2);
429 Возвращает TestSeparatingAxisCommon(Axis, ProjectedTriMin, ProjectedTriMax)
```

<a id="sym-1319277"></a>

## FSeparatingAxisPointCheck::TestSeparatingAxisGeneric

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 432 · function

```
bool FSeparatingAxisPointCheck::TestSeparatingAxisGeneric(const FVector & Axis)
```

AST · строки 432–444

```
434 Объявляет — float ProjectedPolyMin = TNumericLimits<float>::Max();
435 Объявляет — float ProjectedPolyMax = TNumericLimits<float>::Lowest();
436 Перебор — for (const auto& Vertex : PolyVertices)
438   Объявляет — const float ProjectedVertex = FVector::DotProduct(Axis, Vertex);
439   Записывает в ProjectedPolyMin значение FMath::Min(ProjectedPolyMin, ProjectedVertex)
440   Записывает в ProjectedPolyMax значение FMath::Max(ProjectedPolyMax, ProjectedVertex)
443 Возвращает TestSeparatingAxisCommon(Axis, ProjectedPolyMin, ProjectedPolyMax)
```

<a id="sym-1319278"></a>

## FSeparatingAxisPointCheck::FindSeparatingAxisTriangle

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 446 · function

```
bool FSeparatingAxisPointCheck::FindSeparatingAxisTriangle()
```

AST · строки 446–497

```
448 Вызывает check(PolyVertices.Num() == 3)
449 Объявляет — const FVector EdgeDir0 = PolyVertices[1] - PolyVertices[0];
450 Объявляет — const FVector EdgeDir1 = PolyVertices[2] - PolyVertices[1];
451 Объявляет — const FVector EdgeDir2 = PolyVertices[0] - PolyVertices[2];
455 Если (!TestSeparatingAxisTriangle(FVector(EdgeDir0.Y, -EdgeDir0.X, 0.0f)) || !TestSeparatingAxisTriangle(FVector(EdgeDir1.Y, -EdgeDir1.X, 0.0f)) || !TestSeparatingAxisTriangle(FVector(EdgeDir2.Y, -EdgeDir2.X, 0.0f)))
459   Возвращает false
464 Если (!TestSeparatingAxisTriangle(FVector(-EdgeDir0.Z, 0.0f, EdgeDir0.X)) || !TestSeparatingAxisTriangle(FVector(-EdgeDir1.Z, 0.0f, EdgeDir1.X)) || !TestSeparatingAxisTriangle(FVector(-EdgeDir2.Z, 0.0f, EdgeDir2.X)))
468   Возвращает false
473 Если (!TestSeparatingAxisTriangle(FVector(0.0f, EdgeDir0.Z, -EdgeDir0.Y)) || !TestSeparatingAxisTriangle(FVector(0.0f, EdgeDir1.Z, -EdgeDir1.Y)) || !TestSeparatingAxisTriangle(FVector(0.0f, EdgeDir2.Z, -EdgeDir2.Y)))
477   Возвращает false
482 Если (!TestSeparatingAxisTriangle(FVector(0.0f, 0.0f, 1.0f)) || !TestSeparatingAxisTriangle(FVector(1.0f, 0.0f, 0.0f)) || !TestSeparatingAxisTriangle(FVector(0.0f, 1.0f, 0.0f)))
486   Возвращает false
491 Если (!TestSeparatingAxisTriangle(FVector::CrossProduct(EdgeDir1, EdgeDir0)))
493   Возвращает false
496 Возвращает true
```

<a id="sym-1319279"></a>

## FSeparatingAxisPointCheck::FindSeparatingAxisGeneric

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 499 · function

```
bool FSeparatingAxisPointCheck::FindSeparatingAxisGeneric()
```

AST · строки 499–558

```
501 Вызывает check(PolyVertices.Num() > 3)
502 Объявляет — int32 LastIndex = PolyVertices.Num() - 1;
503 Цикл — for (int32 Index = 0; Index < PolyVertices.Num(); Index++)
505   Объявляет — const FVector& V0 = PolyVertices[LastIndex];
506   Объявляет — const FVector& V1 = PolyVertices[Index];
507   Объявляет — const FVector EdgeDir = V1 - V0;
511   Если (!TestSeparatingAxisGeneric(FVector(EdgeDir.Y, -EdgeDir.X, 0.0f)) || !TestSeparatingAxisGeneric(FVector(-EdgeDir.Z, 0.0f, EdgeDir.X)) || !TestSeparatingAxisGeneric(FVector(0.0f, EdgeDir.Z, -EdgeDir.Y)))
515     Возвращает false
518   Записывает в LastIndex значение Index
523 Если (!TestSeparatingAxisGeneric(FVector(0.0f, 0.0f, 1.0f)) || !TestSeparatingAxisGeneric(FVector(1.0f, 0.0f, 0.0f)) || !TestSeparatingAxisGeneric(FVector(0.0f, 1.0f, 0.0f)))
527   Возвращает false
532 Объявляет — int32 Index0 = PolyVertices.Num() - 2;
533 Объявляет — int32 Index1 = Index0 + 1;
534 Цикл — for (int32 Index2 = 0; Index2 < PolyVertices.Num(); Index2++)
536   Объявляет — const FVector& V0 = PolyVertices[Index0];
537   Объявляет — const FVector& V1 = PolyVertices[Index1];
538   Объявляет — const FVector& V2 = PolyVertices[Index2];
540   Объявляет — const FVector EdgeDir0 = V1 - V0;
541   Объявляет — const FVector EdgeDir1 = V2 - V1;
543   Объявляет — FVector Normal = FVector::CrossProduct(EdgeDir1, EdgeDir0);
544   Если (Normal.SizeSquared() > UE_SMALL_NUMBER)
546     Если (!TestSeparatingAxisGeneric(Normal))
548       Возвращает false
550     Выходит из ближайшего цикла или switch — break;
553   Записывает в Index0 значение Index1
554   Записывает в Index1 значение Index2
557 Возвращает true
```

<a id="sym-1319280"></a>

## LineCheckWithTriangle

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 560 · function

```
bool LineCheckWithTriangle(FHitResult & Result,const FVector & V1,const FVector & V2,const FVector & V3,const FVector & Start,const FVector & End,const FVector & Direction)
```

AST · строки 560–599

```
562 Объявляет — FVector Edge1 = V3 - V1, Edge2 = V2 - V1, P = Direction ^ Edge2;
565 Объявляет — FVector::FReal Determinant = Edge1 | P;
567 Если (Determinant < UE_DELTA)
569   Возвращает false
572 Объявляет — FVector T = Start - V1;
573 Объявляет — FVector::FReal U = T | P;
575 Если (U < 0.0f || U > Determinant)
577   Возвращает false
580 Объявляет — FVector Q = T ^ Edge1;
581 Объявляет — FVector::FReal V = Direction | Q;
583 Если (V < 0.0f || U + V > Determinant)
585   Возвращает false
588 Объявляет — FVector::FReal Time = (Edge2 | Q) / Determinant;
590 Если (Time < 0.0f || Time > Result.Time)
592   Возвращает false
595 Записывает в Result.Normal значение ((V3-V2)^(V2-V1)).GetSafeNormal()
596 Записывает в Result.Time значение static_cast<float>(((V1 - Start)|Result.Normal) / (Result.Normal|Direction))
598 Возвращает true
```

<a id="sym-1319281"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 604 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCollisionCommands,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1319282"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 605 · prototype

```
DEFINE_LOG_CATEGORY(LogCollisionCommands)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1319283"></a>

## CollisionResponseConsoleCommands::GetCommaSeparatedList

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 612 · function

```
FString CollisionResponseConsoleCommands::GetCommaSeparatedList(const TArray<FString> & List)
```

AST · строки 612–626

```
614 Объявляет — FString Result;
615 Если (List.Num() > 0)
617   Вызывает Result.Reserve(128)
618   Цикл — for (int32 i=0; i < List.Num()-1; i++)
620     Вызывает Result.Append(List[i])
621     Вызывает Result.Append(TEXT(", "))
623   Вызывает Result.Append(List[List.Num()-1])
625 Возвращает Result
```

<a id="sym-1319284"></a>

## CollisionResponseConsoleCommands::FillString

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 628 · function

```
FString CollisionResponseConsoleCommands::FillString(TCHAR Char,int32 Count)
```

AST · строки 628–640

```
630 Объявляет — FString Result;
631 Если (Count > 0)
633   Вызывает Result.Reserve(Count)
634   Цикл — for (int32 i=0; i < Count; i++)
636     Вызывает Result.AppendChar(TEXT('-'))
639 Возвращает Result
```

<a id="sym-1319285"></a>

## CollisionResponseConsoleCommands::GetDisplayNameText

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 642 · function

```
FString CollisionResponseConsoleCommands::GetDisplayNameText(const UEnum * Enum,int64 Value,const FString & Fallback)
```

AST · строки 642–653

```
644 Если (Enum)
646   Ветка препроцессора — #if WITH_EDITOR
647     Возвращает Enum->GetDisplayNameTextByValue(Value).ToString()
648     Ветка препроцессора — #else
649       Возвращает FName::NameToDisplayString(Enum->GetNameStringByValue(Value), false)
652 Возвращает Fallback
```

<a id="sym-1319286"></a>

## CollisionResponseConsoleCommands::FormatObjectName

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 655 · function

```
FString CollisionResponseConsoleCommands::FormatObjectName(UObject * Obj)
```

AST · строки 655–670

```
657 Объявляет — FString Result;
658 Если (Obj)
660   Если (Obj->GetOuter())
662     Записывает в Result значение FString::Printf(TEXT("'%s'"), *Obj->GetPathName(Obj->GetOuter()->GetOuter()))
664   Иначе
666     Записывает в Result значение FString::Printf(TEXT("'%s'"), *Obj->GetPathName(Obj->GetOuter()))
669 Возвращает Result
```

<a id="sym-1319287"></a>

## CollisionResponseConsoleCommands::GetAssetName

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 672 · function

```
FString CollisionResponseConsoleCommands::GetAssetName(const UPrimitiveComponent * Comp)
```

AST · строки 672–691

```
674 Объявляет — FString AssetName;
675 Если (const UStaticMeshComponent* StaticMeshComp = Cast<UStaticMeshComponent>(Comp))
677   Если (StaticMeshComp->GetStaticMesh())
679     Записывает в AssetName значение StaticMeshComp->GetStaticMesh()->GetPathName()
682 Иначе
682   Если (const USkinnedMeshComponent* SkinnedMeshComp = Cast<USkinnedMeshComponent>(Comp))
684     Если (SkinnedMeshComp->GetSkinnedAsset())
686       Записывает в AssetName значение SkinnedMeshComp->GetSkinnedAsset()->GetPathName()
690 Возвращает AssetName
```

<a id="sym-1319288"></a>

## CollisionResponseConsoleCommands::MapEnumToDisplayName

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 696 · function

```
const FString & CollisionResponseConsoleCommands::MapEnumToDisplayName(const UEnum * ComplexityEnum,EnumType EnumFlag,TMap<EnumType,FString> & EnumToDisplayNameMap)
```

Границы Ctags · строки 696–708

```
698 Если (!EnumToDisplayNameMap.Contains(EnumFlag))
700   Объявляет — const FString ComplexityName = ComplexityEnum ? ComplexityEnum->GetNameByValue((int64)EnumFlag).ToString() : TEXT("<unknown>");
701   Объявляет — const FString ComplexityDisplayName = GetDisplayNameText(ComplexityEnum, (int64)EnumFlag, ComplexityName);
702   Возвращает EnumToDisplayNameMap.Add(EnumFlag, ComplexityDisplayName)
704 Иначе
706   Возвращает EnumToDisplayNameMap.FindChecked(EnumFlag)
```

<a id="sym-1319289"></a>

## CollisionResponseConsoleCommands::ListCollisionProfileNames

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 710 · function

```
void CollisionResponseConsoleCommands::ListCollisionProfileNames()
```

AST · строки 710–720

```
712 Объявляет — TArray<TSharedPtr<FName>> ProfileNameList;
713 Вызывает UCollisionProfile::Get()->GetProfileNames(ProfileNameList)
714 Объявляет — int32 Index = 0;
715 Перебор — for (TSharedPtr<FName> NamePtr : ProfileNameList)
717   Объявляет — const FName TemplateName = *NamePtr;
718   Вызывает UE_LOGF(LogCollisionCommands, Log, "%2d: %ls", Index++, *TemplateName.ToString())
```

<a id="sym-1319290"></a>

## CollisionResponseConsoleCommands::ListCollisionChannelNames

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 722 · function

```
void CollisionResponseConsoleCommands::ListCollisionChannelNames()
```

AST · строки 722–734

```
724 Объявляет — const UEnum *ChannelEnum = StaticEnum<ECollisionChannel>();
725 Если (ChannelEnum)
727   Цикл — for (int32 ChannelValue = 0; ChannelValue < ECollisionChannel::ECC_MAX; ChannelValue++)
729     Объявляет — const FString ChannelShortName = ChannelEnum->GetNameStringByValue(ChannelValue);
730     Объявляет — const FString ChannelDisplayName = GetDisplayNameText(ChannelEnum, ChannelValue, ChannelShortName);
731     Вызывает UE_LOGF(LogCollisionCommands, Log, "%2d: %ls (%ls)", ChannelValue, *ChannelShortName, *ChannelDisplayName)
```

<a id="sym-1319291"></a>

## CollisionResponseConsoleCommands::FSortComponentsWithResponseToProfile::FSortComponentsWithResponseToProfile

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 738 · function

```
CollisionResponseConsoleCommands::FSortComponentsWithResponseToProfile::FSortComponentsWithResponseToProfile(ECollisionResponse InRequiredResponse)
```

AST · строки 738–741

```
739 Инициализирует — : RequiredResponse(InRequiredResponse)
740 Пустое тело функции.
```

<a id="sym-1319292"></a>

## CollisionResponseConsoleCommands::FSortComponentsWithResponseToProfile::operator ()

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 743 · function

```
bool CollisionResponseConsoleCommands::FSortComponentsWithResponseToProfile::operator ()(const UPrimitiveComponent & A,const UPrimitiveComponent & B) const
```

AST · строки 743–765

```
745 Объявляет — UObject* AOwner = A.GetOuter();
746 Объявляет — UObject* BOwner = B.GetOuter();
747 Если (AOwner && BOwner)
750   Если (RequiredResponse == ECollisionResponse::ECR_Overlap)
752     Если (A.GetGenerateOverlapEvents() != B.GetGenerateOverlapEvents())
754       Возвращает A.GetGenerateOverlapEvents()
759   Возвращает AOwner->GetName() < BOwner->GetName()
761 Иначе
763   Возвращает false
```

<a id="sym-1319293"></a>

## CollisionResponseConsoleCommands::FSortComponentsForComplexity::FSortComponentsForComplexity

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 773 · function

```
CollisionResponseConsoleCommands::FSortComponentsForComplexity::FSortComponentsForComplexity(TMap<UPrimitiveComponent *,FString> & NameMap)
```

AST · строки 773–776

```
774 Инициализирует — : InternalNameMap(NameMap)
775 Пустое тело функции.
```

<a id="sym-1319294"></a>

## CollisionResponseConsoleCommands::FSortComponentsForComplexity::operator ()

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 778 · function

```
bool CollisionResponseConsoleCommands::FSortComponentsForComplexity::operator ()(const UPrimitiveComponent & A,const UPrimitiveComponent & B) const
```

AST · строки 778–799

```
781 Объявляет — const FString NameA = InternalNameMap.FindRef(&A);
782 Объявляет — const FString NameB = InternalNameMap.FindRef(&B);
783 Если (NameA != NameB)
785   Возвращает NameA < NameB
789 Объявляет — UObject* AOwner = A.GetOuter();
790 Объявляет — UObject* BOwner = B.GetOuter();
791 Если (AOwner && BOwner)
793   Возвращает AOwner->GetName() < BOwner->GetName()
795 Иначе
797   Возвращает false
```

<a id="sym-1319295"></a>

## CollisionResponseConsoleCommands::StringToCollisionResponse

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 806 · function

```
ECollisionResponse CollisionResponseConsoleCommands::StringToCollisionResponse(const FString & InString)
```

AST · строки 806–819

```
808 Объявляет — int32 TestIndex = 0;
809 Перебор — for (const FString& CurrentString : ResponseStrings)
811   Если (CurrentString == InString)
813     Возвращает ECollisionResponse(TestIndex)
815   Операция — TestIndex++
818 Возвращает ECollisionResponse::ECR_MAX
```

<a id="sym-1319296"></a>

## CollisionResponseConsoleCommands::StringToCollisionChannel

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 821 · function

```
ECollisionChannel CollisionResponseConsoleCommands::StringToCollisionChannel(const FString & InString)
```

AST · строки 821–859

```
823 Объявляет — const UEnum *ChannelEnum = StaticEnum<ECollisionChannel>();
824 Если (ChannelEnum)
826   Объявляет — int32 ChannelInt = INDEX_NONE;
829   Записывает в ChannelInt значение ChannelEnum->GetValueByName(FName(*InString))
830   Если (ChannelInt != INDEX_NONE)
832     Возвращает ECollisionChannel(ChannelInt)
836   Объявляет — const FString WithPrefixName = ChannelEnum->GenerateEnumPrefix() + TEXT("_") + InString;
837   Записывает в ChannelInt значение ChannelEnum->GetValueByName(FName(*WithPrefixName))
838   Если (ChannelInt != INDEX_NONE)
840     Возвращает ECollisionChannel(ChannelInt)
844   Объявляет — const FString NullString;
845   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelEnum->NumEnums(); ChannelIndex++)
847     Объявляет — int64 ChannelValue = ChannelEnum->GetValueByIndex(ChannelIndex);
848     Объявляет — const FString ChannelDisplayName = GetDisplayNameText(ChannelEnum, ChannelValue, NullString);
849     Если (ChannelDisplayName == InString)
851       Возвращает ECollisionChannel(ChannelValue)
857 Объявляет — const int32 ChannelValue = FCString::IsNumeric(*InString) ? FCString::Atoi(*InString) : INDEX_NONE;
858 Возвращает (ChannelValue >= 0 && ChannelValue < ECollisionChannel::ECC_MAX) ? ECollisionChannel(ChannelValue) : ECollisionChannel::ECC_MAX
```

<a id="sym-1319297"></a>

## CollisionResponseConsoleCommands::StringToCollisionProfile

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 861 · function

```
FName CollisionResponseConsoleCommands::StringToCollisionProfile(const FString & InString)
```

AST · строки 861–881

```
863 Объявляет — const FName InStringAsName(*InString);
864 Объявляет — FCollisionResponseTemplate Template;
865 Если (UCollisionProfile::Get()->GetProfileTemplate(InStringAsName, Template))
867   Возвращает InStringAsName
870 Если (FCString::IsNumeric(*InString))
872   Объявляет — const int32 ProfileIndex = FCString::Atoi(*InString);
873   Объявляет — const FCollisionResponseTemplate* TemplateByIndex = UCollisionProfile::Get()->GetProfileByIndex(ProfileIndex);
874   Если (TemplateByIndex)
876     Возвращает TemplateByIndex->Name
880 Возвращает NAME_None
```

<a id="sym-1319298"></a>

## CollisionResponseConsoleCommands::StringToCollisionComplexity

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 883 · function

```
ECollisionTraceFlag CollisionResponseConsoleCommands::StringToCollisionComplexity(const FString & InString)
```

AST · строки 883–927

```
885 Объявляет — const UEnum *ComplexityEnum = StaticEnum<ECollisionTraceFlag>();
886 Если (ComplexityEnum)
888   Объявляет — int32 ComplexityInt = INDEX_NONE;
891   Записывает в ComplexityInt значение ComplexityEnum->GetValueByName(FName(*InString))
892   Если (ComplexityInt != INDEX_NONE)
894     Возвращает ECollisionTraceFlag(ComplexityInt)
898   Объявляет — const FString WithPrefixName = ComplexityEnum->GenerateEnumPrefix() + TEXT("_") + InString;
899   Записывает в ComplexityInt значение ComplexityEnum->GetValueByName(FName(*WithPrefixName))
900   Если (ComplexityInt != INDEX_NONE)
902     Возвращает ECollisionTraceFlag(ComplexityInt)
906   Объявляет — const FString WithPrefixUseName = ComplexityEnum->GenerateEnumPrefix() + TEXT("_Use") + InString;
907   Записывает в ComplexityInt значение ComplexityEnum->GetValueByName(FName(*WithPrefixUseName))
908   Если (ComplexityInt != INDEX_NONE)
910     Возвращает ECollisionTraceFlag(ComplexityInt)
914   Объявляет — const FString NullString;
915   Цикл — for (int32 ComplexityIndex = 0; ComplexityIndex < ComplexityEnum->NumEnums(); ComplexityIndex++)
917     Объявляет — int64 ComplexityValue = ComplexityEnum->GetValueByIndex(ComplexityIndex);
918     Объявляет — const FString ComplexityDisplayName = GetDisplayNameText(ComplexityEnum, ComplexityValue, NullString);
919     Если (ComplexityDisplayName == InString)
921       Возвращает ECollisionTraceFlag(ComplexityValue)
926 Возвращает CTF_MAX
```

<a id="sym-1319299"></a>

## CollisionResponseConsoleCommands::ListComponentsWithResponseToProfile

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 930 · function

```
void CollisionResponseConsoleCommands::ListComponentsWithResponseToProfile(const ECollisionResponse RequiredResponse,const FName & ProfileToCheck)
```

AST · строки 930–1037

```
933 Объявляет — TSet<UPrimitiveComponent*> Results;
934 Объявляет — FCollisionResponseTemplate Template;
935 Если (UCollisionProfile::Get()->GetProfileTemplate(ProfileToCheck, Template))
937   Цикл — for (TObjectIterator<UPrimitiveComponent> Iter(RF_NoFlags, /*bIncludeDerivedClasses*/ true, /*ExclusionFlags*/ EInternalObjectFlags::None); Iter; ++Iter)
939     Объявляет — UPrimitiveComponent* Comp = *Iter;
942     Если (Cast<ULandscapeHeightfieldCollisionComponent>(Comp))
944       Переходит к следующей итерации — continue;
947     Если (IsQueryCollisionEnabled(Comp))
949       Объявляет — const ECollisionResponse CompResponse = Comp->GetCollisionResponseToChannel(Template.ObjectType.GetValue());
950       Объявляет — const ECollisionResponse TemplateResponse = Template.ResponseToChannels.GetResponse(Comp->GetCollisionObjectType());
951       Объявляет — const ECollisionResponse MinResponse = FMath::Min<ECollisionResponse>(CompResponse, TemplateResponse);
952       Если (MinResponse == RequiredResponse)
954         Вызывает Results.Add(Comp)
959 Иначе
961   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Could not find collision profile '%ls'. Use 'Collision.ListProfiles' to see a full list of available profiles.", *ProfileToCheck.ToString())
962   Завершает вызов без значения
966 Если (Results.Num() > 0)
968   Вызывает Results.Sort(FSortComponentsWithResponseToProfile(RequiredResponse))
969   Объявляет — const UEnum *ChannelEnum = StaticEnum<ECollisionChannel>();
970   Объявляет — TMap<ECollisionChannel, FString> EnumToDisplayNameMap;
973   Объявляет — int32 MaxNameWidth = 0;
974   Объявляет — int32 MaxChannelWidth = 0;
975   Объявляет — int32 MaxProfileWidth = 0;
976   Перебор — for (UPrimitiveComponent* Comp : Results)
978     Объявляет — UObject* Outer = Comp->GetOuter();
979     Если (Outer)
981       Объявляет — const FString PathName = FormatObjectName(Comp);
982       Записывает в MaxNameWidth значение FMath::Max<int32>(MaxNameWidth, PathName.Len())
985     Если (ChannelEnum)
987       Объявляет — const FString& ChannelDisplayName = MapEnumToDisplayName<ECollisionChannel>(ChannelEnum, Comp->GetCollisionObjectType(), EnumToDisplayNameMap);
988       Записывает в MaxChannelWidth значение FMath::Max<int32>(MaxChannelWidth, ChannelDisplayName.Len())
991     Записывает в MaxProfileWidth значение FMath::Max<int32>(MaxProfileWidth, Comp->GetCollisionProfileName().ToString().Len())
995   Объявляет — FString Output;
996   Если (RequiredResponse == ECollisionResponse::ECR_Overlap)
998     Записывает в Output значение FString::Printf(TEXT("  #, GenerateEvents, %-*s, %-*s, %-*s, Path"), MaxNameWidth, TEXT("Component"), MaxChannelWidth, TEXT("ObjectType"), MaxProfileWidth, TEXT("Profile"))
1000   Иначе
1002     Записывает в Output значение FString::Printf(TEXT("  #, %-*s, %-*s, %-*s, Path"), MaxNameWidth, TEXT("Component"), MaxChannelWidth, TEXT("ObjectType"), MaxProfileWidth, TEXT("Profile"))
1004   Вызывает UE_LOGF(LogCollisionCommands, Log, "%ls", *Output)
1005   Объявляет — const int32 TotalLen = Output.Len() + 16;
1006   Объявляет — const FString LineMarker = FillString(TCHAR('-'), TotalLen);
1007   Вызывает UE_LOGF(LogCollisionCommands, Log, "%ls", *LineMarker)
1010   Объявляет — int32 Index=0;
1011   Перебор — for (UPrimitiveComponent* Comp : Results)
1013     Объявляет — const FString& ChannelDisplayName = MapEnumToDisplayName<ECollisionChannel>(ChannelEnum, Comp->GetCollisionObjectType(), EnumToDisplayNameMap);
1014     Объявляет — UObject* Outer = Comp->GetOuter();
1015     Если (Outer)
1017       Объявляет — const FString OtherProfileName = Comp->GetCollisionProfileName().ToString();
1018       Объявляет — const FString PathName = FormatObjectName(Comp);
1019       Если (RequiredResponse == ECollisionResponse::ECR_Overlap)
1021         Вызывает UE_LOGF(LogCollisionCommands, Log, "%3d, %-14ls, %-*ls, %-*ls, %-*ls, %ls", Index, Comp->GetGenerateOverlapEvents() ? TEXT("true"):TEXT("false"), MaxNameWidth, *PathName, MaxChannelWidth, *ChannelDisplayName, MaxProfileWidth, *OtherProfileName, Outer->GetOuter() ? *GetPathNameSafe(Outer->GetOuter()) : *GetPathNameSafe(Outer))
1024       Иначе
1026         Вызывает UE_LOGF(LogCollisionCommands, Log, "%3d, %-*ls, %-*ls, %-*ls, %ls", Index, MaxNameWidth, *PathName, MaxChannelWidth, *ChannelDisplayName, MaxProfileWidth, *OtherProfileName, Outer->GetOuter() ? *GetPathNameSafe(Outer->GetOuter()) : *GetPathNameSafe(Outer))
1029       Операция — Index++
1032   Вызывает UE_LOGF(LogCollisionCommands, Log, "%ls", *LineMarker)
1035 Вызывает check(RequiredResponse < ECollisionResponse::ECR_MAX)
1036 Вызывает UE_LOGF(LogCollisionCommands, Log, "Found %d components with '%ls' response to profile '%ls'.", Results.Num(), *ResponseStrings[(int32)RequiredResponse], *ProfileToCheck.ToString())
```

<a id="sym-1319300"></a>

## CollisionResponseConsoleCommands::Parse_ListComponentsWithResponseToProfile

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 1041 · function

```
void CollisionResponseConsoleCommands::Parse_ListComponentsWithResponseToProfile(const TArray<FString> & Args,UWorld * World)
```

AST · строки 1041–1070

```
1043 Если (Args.Num() < 2)
1045   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Usage: 'Collision.ListComponentsWithResponseToProfile <Response> <Profile>'.")
1046   Вызывает UE_LOGF(LogCollisionCommands, Warning, "  Response: %ls", *GetCommaSeparatedList(ResponseStrings))
1047   Вызывает UE_LOGF(LogCollisionCommands, Warning, "  Profile:  Collision profile name or index. Use 'Collision.ListProfiles' to see a full list.")
1048   Завершает вызов без значения
1052 Объявляет — const FString& ResponseString = Args[0];
1053 Объявляет — ECollisionResponse RequiredResponse = StringToCollisionResponse(ResponseString);
1054 Если (RequiredResponse == ECollisionResponse::ECR_MAX)
1056   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Unknown response '%ls'. Must be one of %ls.", *ResponseString, *GetCommaSeparatedList(ResponseStrings))
1057   Завершает вызов без значения
1061 Объявляет — const FString& ProfileNameString = Args[1];
1062 Объявляет — const FName ProfileToCheck = StringToCollisionProfile(ProfileNameString);
1063 Если (ProfileToCheck == NAME_None)
1065   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Could not find collision profile '%ls'. Use 'Collision.ListProfiles' to see a full list of available profiles.", *ProfileToCheck.ToString())
1066   Завершает вызов без значения
1069 Вызывает ListComponentsWithResponseToProfile(RequiredResponse, ProfileToCheck)
```

<a id="sym-1319301"></a>

## CollisionResponseConsoleCommands::ListProfilesWithResponseToChannel

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 1073 · function

```
void CollisionResponseConsoleCommands::ListProfilesWithResponseToChannel(const ECollisionResponse RequiredResponse,const ECollisionChannel TestChannel)
```

AST · строки 1073–1111

```
1076 Объявляет — TSet<FName> Results;
1077 Объявляет — TArray<TSharedPtr<FName>> ProfileNameList;
1078 Вызывает UCollisionProfile::Get()->GetProfileNames(ProfileNameList)
1079 Объявляет — int32 Index = 0;
1080 Перебор — for (TSharedPtr<FName> NamePtr : ProfileNameList)
1082   Объявляет — const FName TemplateName = *NamePtr;
1083   Объявляет — FCollisionResponseTemplate Template;
1084   Если (UCollisionProfile::Get()->GetProfileTemplate(TemplateName, Template))
1086     Объявляет — const ECollisionResponse TemplateResponse = Template.ResponseToChannels.GetResponse(TestChannel);
1087     Если (TemplateResponse == RequiredResponse)
1089       Вызывает Results.Add(TemplateName)
1092   Операция — ++Index
1096 Если (Results.Num() > 0)
1098   Вызывает Results.Sort(FNameLexicalLess())
1099   Перебор — for (FName& ResultName : Results)
1101     Вызывает UE_LOGF(LogCollisionCommands, Log, "%ls", *ResultName.ToString())
1105 Вызывает check(RequiredResponse < ECollisionResponse::ECR_MAX)
1106 Объявляет — const UEnum *ChannelEnum = StaticEnum<ECollisionChannel>();
1107 Объявляет — const FString ChannelName = (ChannelEnum ? ChannelEnum->GetNameStringByValue(TestChannel) : TEXT("<unknown>"));
1108 Объявляет — const FString ChannelDisplayName = GetDisplayNameText(ChannelEnum, TestChannel, ChannelName);
1109 Вызывает UE_LOGF(LogCollisionCommands, Log, "----------------------------------------------------------------------")
1110 Вызывает UE_LOGF(LogCollisionCommands, Log, "Found %d profiles with '%ls' response to channel '%ls' ('%ls')", Results.Num(), *ResponseStrings[(int32)RequiredResponse], *ChannelName, *ChannelDisplayName)
```

<a id="sym-1319302"></a>

## CollisionResponseConsoleCommands::Parse_ListProfilesWithResponseToChannel

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 1115 · function

```
void CollisionResponseConsoleCommands::Parse_ListProfilesWithResponseToChannel(const TArray<FString> & Args,UWorld * World)
```

AST · строки 1115–1144

```
1117 Если (Args.Num() < 2)
1119   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Usage: 'Collision.ListProfilesWithResponseToChannel <Response> <Channel>'.")
1120   Вызывает UE_LOGF(LogCollisionCommands, Warning, "  Response: %ls", *GetCommaSeparatedList(ResponseStrings))
1121   Вызывает UE_LOGF(LogCollisionCommands, Warning, "  Profile:  Collision channel name or index. Use 'Collision.ListChannels' to see a full list.")
1122   Завершает вызов без значения
1126 Объявляет — const FString& ResponseString = Args[0];
1127 Объявляет — const ECollisionResponse RequiredResponse = StringToCollisionResponse(ResponseString);
1128 Если (RequiredResponse == ECollisionResponse::ECR_MAX)
1130   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Unknown response '%ls'. Must be one of %ls.", *ResponseString, *GetCommaSeparatedList(ResponseStrings))
1131   Завершает вызов без значения
1135 Объявляет — const FString& ChannelNameString = Args[1];
1136 Объявляет — const ECollisionChannel Channel = StringToCollisionChannel(ChannelNameString);
1137 Если (Channel == ECollisionChannel::ECC_MAX)
1139   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Unknown channel '%ls. Use 'Collision.ListChannels' to see a full list.'", *ChannelNameString)
1140   Завершает вызов без значения
1143 Вызывает ListProfilesWithResponseToChannel(RequiredResponse, Channel)
```

<a id="sym-1319303"></a>

## CollisionResponseConsoleCommands::ListObjectsWithCollisionComplexity

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 1148 · function

```
void CollisionResponseConsoleCommands::ListObjectsWithCollisionComplexity(ECollisionTraceFlag Complexity)
```

AST · строки 1148–1281

```
1150 Если (Complexity == CTF_MAX)
1152   Завершает вызов без значения
1156 Объявляет — const ECollisionTraceFlag DefaultFlag = UPhysicsSettings::Get()->DefaultShapeComplexity;
1157 Объявляет — const ECollisionTraceFlag ActualComplexity = (Complexity == CTF_UseDefault) ? DefaultFlag : Complexity;
1160 Объявляет — TSet<UPrimitiveComponent*> Results;
1161 Цикл — for (TObjectIterator<UPrimitiveComponent> Iter(RF_NoFlags, /*bIncludeDerivedClasses*/ true, /*ExclusionFlags*/ EInternalObjectFlags::None); Iter; ++Iter)
1163   Объявляет — UPrimitiveComponent* Comp = *Iter;
1164   Если (Comp)
1167     Если (Comp->GetClass() == UShapeComponent::StaticClass())
1169       Переходит к следующей итерации — continue;
1173     Если (UBodySetup* BodySetup = Comp->GetBodySetup())
1176       Если (Complexity == CTF_UseDefault && BodySetup->CollisionTraceFlag == CTF_UseDefault)
1178         Вызывает Results.Add(Comp)
1180       Иначе
1183         Объявляет — const ECollisionTraceFlag BodyFlag = BodySetup->GetCollisionTraceFlag();
1184         Если (Complexity == BodyFlag)
1186           Вызывает Results.Add(Comp)
1194 Если (Results.Num() > 0)
1197   Объявляет — TMap<UPrimitiveComponent*, FString> ComponentAssetNameMap;
1198   Объявляет — TMap<UPrimitiveComponent*, FString> ComponentPathNameMap;
1199   Перебор — for (UPrimitiveComponent* Comp : Results)
1201     Объявляет — const FString AssetName = GetAssetName(Comp);
1202     Если (AssetName.Len() > 0)
1204       Вызывает ComponentAssetNameMap.Add(Comp, AssetName)
1207     Объявляет — UObject* Outer = Comp->GetOuter();
1208     Если (Outer)
1210       Объявляет — const FString PathName = FormatObjectName(Comp);
1211       Вызывает ComponentPathNameMap.Add(Comp, PathName)
1215   Вызывает Results.Sort(FSortComponentsForComplexity(ComponentAssetNameMap))
1216   Объявляет — const UEnum *ComplexityEnum = StaticEnum<ECollisionTraceFlag>();
1217   Если (!ensure(ComplexityEnum != nullptr))
1219     Завершает вызов без значения
1223   Объявляет — TMap<ECollisionTraceFlag, FString> EnumToDisplayNameMap;
1226   Объявляет — const FString ComplexityHeading = "Collision Complexity";
1227   Объявляет — int32 MaxComplexityWidth = ComplexityHeading.Len();
1228   Объявляет — int32 MaxNameWidth = 0;
1229   Объявляет — int32 MaxAssetNameWidth = 0;
1230   Перебор — for (UPrimitiveComponent* Comp : Results)
1233     Объявляет — UObject* Outer = Comp->GetOuter();
1234     Если (Outer)
1236       Объявляет — const FString PathName = ComponentPathNameMap.FindRef(Comp);
1237       Записывает в MaxNameWidth значение FMath::Max<int32>(MaxNameWidth, PathName.Len())
1241     Объявляет — const UBodySetup* BodySetup = Comp->GetBodySetup();
1242     Объявляет — const ECollisionTraceFlag BodyFlag = BodySetup->CollisionTraceFlag;
1244     Объявляет — const FString& ComplexityDisplayName = MapEnumToDisplayName<ECollisionTraceFlag>(ComplexityEnum, BodyFlag, EnumToDisplayNameMap);
1245     Записывает в MaxComplexityWidth значение FMath::Max(MaxComplexityWidth, ComplexityDisplayName.Len())
1248     Объявляет — const FString& AssetName = ComponentAssetNameMap.FindRef(Comp);
1249     Записывает в MaxAssetNameWidth значение FMath::Max(MaxAssetNameWidth, AssetName.Len())
1253   Объявляет — const FString Output = FString::Printf(TEXT("  #, %-*s, %-*s, %-*s, Path"), MaxNameWidth, TEXT("Component"), MaxComplexityWidth, *ComplexityHeading, MaxAssetNameWidth, TEXT("Asset"));
1254   Вызывает UE_LOGF(LogCollisionCommands, Log, "%ls", *Output)
1255   Объявляет — const int32 TotalLen = Output.Len() + 16;
1256   Объявляет — const FString LineMarker = FillString(TCHAR('-'), TotalLen);
1257   Вызывает UE_LOGF(LogCollisionCommands, Log, "%ls", *LineMarker)
1260   Объявляет — int32 Index=0;
1261   Перебор — for (UPrimitiveComponent* Comp : Results)
1263     Объявляет — UObject* Outer = Comp->GetOuter();
1264     Если (Outer)
1266       Объявляет — const FString& PathName = ComponentPathNameMap.FindRef(Comp);
1267       Объявляет — const UBodySetup* BodySetup = Comp->GetBodySetup();
1268       Объявляет — const ECollisionTraceFlag BodyFlag = BodySetup->CollisionTraceFlag;
1269       Объявляет — const FString& ComplexityDisplayName = MapEnumToDisplayName<ECollisionTraceFlag>(ComplexityEnum, BodyFlag, EnumToDisplayNameMap);
1270       Объявляет — const FString& AssetName = ComponentAssetNameMap.FindRef(Comp);
1272       Вызывает UE_LOGF(LogCollisionCommands, Log, "%3d, %-*ls, %-*ls, %-*ls, %ls", Index, MaxNameWidth, *PathName, MaxComplexityWidth, *ComplexityDisplayName, MaxAssetNameWidth, *AssetName, Outer->GetOuter() ? *GetPathNameSafe(Outer->GetOuter()) : *GetPathNameSafe(Outer))
1274       Операция — Index++
1277   Вызывает UE_LOGF(LogCollisionCommands, Log, "%ls", *LineMarker)
1280 Вызывает UE_LOGF(LogCollisionCommands, Log, "Found %d components with '%ls' collision complexity.", Results.Num(), *ComplexityStrings[int32(Complexity)])
```

<a id="sym-1319304"></a>

## CollisionResponseConsoleCommands::Parse_ListObjectsWithCollisionComplexity

Source/Runtime/Engine/Private/Collision/Collision.cpp, строка 1287 · function

```
void CollisionResponseConsoleCommands::Parse_ListObjectsWithCollisionComplexity(const TArray<FString> & Args,UWorld * World)
```

AST · строки 1287–1306

```
1289 Если (Args.Num() < 1)
1291   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Usage: 'Collision.ListObjectsWithCollisionComplexity <Complexity>'.")
1292   Вызывает UE_LOGF(LogCollisionCommands, Warning, "  Complexity: %ls", *GetCommaSeparatedList(ComplexityStrings))
1293   Завершает вызов без значения
1297 Объявляет — const FString& ComplexityString = Args[0];
1298 Объявляет — const ECollisionTraceFlag Complexity = StringToCollisionComplexity(ComplexityString);
1299 Если (Complexity == CTF_MAX)
1301   Вызывает UE_LOGF(LogCollisionCommands, Warning, "Unknown complexity '%ls'. Must be one of %ls.", *ComplexityString, *GetCommaSeparatedList(ComplexityStrings))
1302   Завершает вызов без значения
1305 Вызывает ListObjectsWithCollisionComplexity(Complexity)
```

<a id="sym-1319305"></a>

## GetItemIndex

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 26 · function

```
int32 GetItemIndex(const FOverlapResult & InResult)
```

AST · строки 26–34

```
29 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
30   Возвращает InResult.GetItemIndexInternal()
31   Ветка препроцессора — #else
32     Возвращает InResult.GetItemIndex()
```

<a id="sym-1319306"></a>

## FOverlapKey::FOverlapKey

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 43 · function

```
FOverlapKey::FOverlapKey(const FOverlapResult & InResult)
```

AST · строки 43–48

```
44 Инициализирует — : PhysicsObject(InResult.PhysicsObject) , Component(InResult.Component) , ComponentIndex(GetItemIndex(InResult))
47 Пустое тело функции.
```

<a id="sym-1319307"></a>

## operator ==

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 50 · function

```
bool operator ==(const FOverlapKey & X,const FOverlapKey & Y)
```

AST · строки 50–53

```
52 Возвращает (X.PhysicsObject == Y.PhysicsObject) && (X.ComponentIndex == Y.ComponentIndex) && (X.Component == Y.Component)
```

<a id="sym-1319308"></a>

## GetTypeHash

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 56 · function

```
uint32 GetTypeHash(const FOverlapKey & Key)
```

AST · строки 56–59

```
58 Возвращает GetTypeHash(Key.PhysicsObject) ^ GetTypeHash(Key.Component) ^ GetTypeHash(Key.ComponentIndex)
```

<a id="sym-1319309"></a>

## ConvertOverlappedShapeToImpactHit

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 65 · prototype

```
bool ConvertOverlappedShapeToImpactHit(const UWorld * World,const THitLocation & Hit,const FVector & StartLoc,const FVector & EndLoc,FHitResult & OutResult,const FPhysicsGeometry & Geom,const FTransform & QueryTM,const Chaos::Filter::FQueryFilterData & QueryFilter,bool bReturnPhysMat)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319331)

Комментарий исходника

```
Forward declare, I don't want to move the entire function right now or we lose change history.
```

<a id="sym-1319310"></a>

## CheckHitResultNormal

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 76 · function

```
void CheckHitResultNormal(const FHitResult & OutResult,const TCHAR * Message,const FVector & Start=FVector::ZeroVector,const FVector & End=FVector::ZeroVector,const FPhysicsGeometry * Geom=nullptr,const FVector & NormalPreSafeNormalize=FVector::ZeroVector)
```

AST · строки 76–94

```
78 Объявляет — using namespace ChaosInterface;
80 Если (!OutResult.bStartPenetrating && !OutResult.Normal.IsNormalized())
82   Вызывает UE_LOGF(LogPhysics, Warning, "(%ls) Non-normalized OutResult.Normal from hit conversion: %ls (Component- %ls)", Message, *OutResult.Normal.ToString(), *OutResult.Component->GetFullName())
83   Вызывает UE_LOGF(LogPhysics, Warning, "Start Loc(%ls), End Loc(%ls), Hit Loc(%ls), ImpactNormal(%ls) NormalPreSafeNormalize(%ls)", *Start.ToString(), *End.ToString(), *OutResult.Location.ToString(), *OutResult.ImpactNormal.ToString(), *NormalPreSafeNormalize.ToString() )
84   Если (Geom)
86     Если (GetType(*Geom) == ECollisionShapeType::Capsule)
88       Объявляет — const FPhysicsCapsuleGeometry& Capsule = (FPhysicsCapsuleGeometry&)*Geom;
89       Вызывает UE_LOGF(LogPhysics, Warning, "Capsule radius (%f), Capsule Halfheight (%f)", GetRadius(Capsule), GetHalfHeight(Capsule))
92   Вызывает ensure(OutResult.Normal.IsNormalized())
```

<a id="sym-1319311"></a>

## FindSimpleOpposingNormal

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 100 · function

```
FVector FindSimpleOpposingNormal(const FHitLocation & Hit,const FVector & TraceDirectionDenorm,const FVector InNormal)
```

AST · строки 100–104

```
103 Возвращает InNormal
```

<a id="sym-1319312"></a>

## FindGeomOpposingNormal

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 115 · function

```
FVector FindGeomOpposingNormal(ECollisionShapeType QueryGeomType,const THitLocation & Hit,const FVector & TraceDirectionDenorm,const FVector InNormal)
```

AST · строки 115–139

```
118 Если (QueryGeomType == ECollisionShapeType::Capsule || QueryGeomType == ECollisionShapeType::Sphere)
120   Если (const FPhysicsShape* Shape = GetShape(Hit))
122     Объявляет — const Chaos::EImplicitObjectType ShapeType = Shape->GetGeometry()->GetNestedType();
123     Если (ShapeType == Chaos::ImplicitObjectType::Union && !Hit.FaceNormal.IsNearlyZero())
125       Возвращает Hit.FaceNormal
127     Иначе
129       Объявляет — const FTransform ActorTM(Hit.Actor->GetR(), Hit.Actor->GetX());
130       Объявляет — const FVector LocalInNormal = ActorTM.InverseTransformVectorNoScale(InNormal);
131       Объявляет — const FVector LocalTraceDirectionDenorm = ActorTM.InverseTransformVectorNoScale(TraceDirectionDenorm);
132       Объявляет — const FVector LocalNormal = Shape->GetGeometry()->FindGeometryOpposingNormal(LocalTraceDirectionDenorm, Hit.FaceIndex, LocalInNormal);
133       Возвращает ActorTM.TransformVectorNoScale(LocalNormal)
138 Возвращает InNormal
```

<a id="sym-1319313"></a>

## SetHitResultFromShapeAndFaceIndex

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 142 · function

```
void SetHitResultFromShapeAndFaceIndex(const FPhysicsShape & Shape,const FPhysicsActor & Actor,const uint32 FaceIndex,const FVector & HitLocation,FHitResult & OutResult,bool bReturnPhysMat)
```

AST · строки 142–247

```
144 Объявляет — using namespace ChaosInterface;
146 Вызывает SCOPE_CYCLE_COUNTER(STAT_CollisionSetHitResultFromShapeAndFaceIndex)
148 Объявляет — const int32 ShapeIndex = Shape.GetShapeIndex();
149 Вызывает CHAOS_CHECK(ShapeIndex < (int32)TNumericLimits<uint8>::Max())
150 Записывает в OutResult.ElementIndex значение (uint8)ShapeIndex
152 Объявляет — TWeakObjectPtr<UPrimitiveComponent> OwningComponent;
153 Записывает в OutResult.PhysicsObject значение nullptr
155 Если (!HasValidUserData(Actor))
157   Завершает вызов без значения
159 Иначе
159   Если (const FBodyInstance* BodyInst = GetUserData(Actor))
161     Записывает в BodyInst значение FPhysicsInterface::ShapeToOriginalBodyInstance(BodyInst, &Shape)
164     Записывает в OutResult.Item значение BodyInst->InstanceBodyIndex
165     Объявляет — const UBodySetupCore* BodySetup = BodyInst->BodySetup.Get();
166     Если (BodySetup)
168       Записывает в OutResult.BoneName значение BodySetup->BoneName
171     Записывает в OwningComponent значение BodyInst->OwnerComponent
177     Объявляет — const FPhysicsActorHandle& PhysicsActor = BodyInst->GetActorReferenceWithWelding();
178     Записывает в OutResult.PhysicsObject значение PhysicsActor ? PhysicsActor->GetPhysicsObject() : nullptr
180   Иначе
180     Если (Chaos::FPhysicsObject* PhysObject = GetPhysicsObjectFromUserData(Actor))
182       Записывает в OutResult.PhysicsObject значение PhysObject
183       Записывает в OutResult.Item значение Chaos::FPhysicsObjectInterface::GetId(PhysObject)
184       Записывает в OutResult.BoneName значение Chaos::FPhysicsObjectInterface::GetName(PhysObject)
186     Иначе
190       Объявляет — UPrimitiveComponent* PossibleOwner = GetPrimitiveComponentFromUserData(Actor);
192       Если (PossibleOwner)
194         Записывает в OwningComponent значение PossibleOwner
195         Записывает в OutResult.Item значение INDEX_NONE
196         Записывает в OutResult.BoneName значение NAME_None
199         Если (const IPhysicsProxyBase* ActorProxy = Actor.GetProxy())
201           Если (ActorProxy->GetType() == EPhysicsProxyType::GeometryCollectionType)
203             Объявляет — const FGeometryCollectionPhysicsProxy* ConcreteProxy = static_cast<const FGeometryCollectionPhysicsProxy*>(ActorProxy);
204             Объявляет — const FGeometryCollectionItemIndex ItemIndex = ConcreteProxy->GetItemIndexFromGTParticle_External(Actor.CastToRigidParticle());
205             Записывает в OutResult.Item значение ItemIndex.GetItemIndex()
206             Записывает в OutResult.BoneName значение ConcreteProxy->GetTransformName_External(ItemIndex)
207             Записывает в OutResult.PhysicsObject значение PossibleOwner->GetPhysicsObjectById(OutResult.Item)
211       Иначе
213         Вызывает ensureMsgf(false, TEXT("SetHitResultFromShapeAndFaceIndex hit shape with invalid userData"))
217 Если (OutResult.PhysicsObject != nullptr)
219   Записывает в OutResult.PhysicsObjectOwner значение OwningComponent
220   Если (FChaosUserEntityAppend* ChaosUserEntityAppend = FChaosUserData::Get<FChaosUserEntityAppend>(Actor.UserData()))
222     Записывает в OutResult.PhysicsObjectOwner значение ChaosUserEntityAppend->GetOwnerObject()
226 Записывает в OutResult.PhysMaterial значение nullptr
229 Если (!OwningComponent.IsExplicitlyNull())
231   Записывает в OutResult.Component значение OwningComponent
235   Записывает в OutResult.HitObjectHandle значение FActorInstanceHandle::MakeActorHandleToResolve(OwningComponent, OutResult.Item)
238 Если (bReturnPhysMat)
240   Если (const FPhysicsMaterial* PhysicsMaterial = GetMaterialFromInternalFaceIndexAndHitLocation(Shape, Actor, FaceIndex, HitLocation))
242     Записывает в OutResult.PhysMaterial значение GetUserData(*PhysicsMaterial)
246 Записывает в OutResult.FaceIndex значение INDEX_NONE
```

<a id="sym-1319314"></a>

## GetGTActor

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 249 · function

```
const FPhysicsActor * GetGTActor(const FPhysicsActor * GTActor)
```

AST · строки 249–249

```
249 Возвращает GTActor
```

<a id="sym-1319315"></a>

## GetGTShape

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 252 · function

```
const FPhysicsShape * GetGTShape(const FPhysicsShape * GTShape,const FPhysicsActor * GTActor)
```

AST · строки 252–252

```
252 Возвращает GTShape
```

<a id="sym-1319316"></a>

## GetGTShape

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 255 · function

```
const FPhysicsShape * GetGTShape(const FPhysicsShape * PTShape,const FPhysicsActor * GTActor)
```

AST · строки 255–271

```
260 Если (GTActor)
262   Объявляет — const Chaos::FShapesArray& Shapes = GTActor->ShapesArray();
263   Объявляет — const int32 Idx = PTShape->GetShapeIndex();
264   Если (Idx < Shapes.Num())
266     Возвращает Shapes[Idx].Get()
270 Возвращает nullptr
```

<a id="sym-1319317"></a>

## GetGTActor

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 273 · function

```
const FPhysicsActor * GetGTActor(const Chaos::FGeometryParticleHandle * PTActor)
```

AST · строки 273–293

```
275 Объявляет — const IPhysicsProxyBase* Proxy = PTActor->PhysicsProxy();
276 Если (Proxy)
278   Объявляет — const EPhysicsProxyType ProxyType = Proxy->GetType();
279   Выбор ветви — switch (ProxyType)
281     Ветка EPhysicsProxyType::ClusterUnionProxy
282       Возвращает static_cast<const Chaos::FClusterUnionPhysicsProxy*>(Proxy)->GetParticle_External()
283     Ветка EPhysicsProxyType::GeometryCollectionType
284       Возвращает static_cast<const FGeometryCollectionPhysicsProxy*>(Proxy)->GetInitialRootParticle_External()
285     Ветка EPhysicsProxyType::SingleParticleProxy
286       Возвращает static_cast<const Chaos::FSingleParticlePhysicsProxy*>(Proxy)->GetParticle_LowLevel()
287     Ветка default
288       Выходит из ближайшего цикла или switch — break;
292 Возвращает nullptr
```

<a id="sym-1319318"></a>

## ConvertQueryImpactHitImp

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 296 · function

```
EConvertQueryResult ConvertQueryImpactHitImp(const UWorld * World,const THitLocation & Hit,FHitResult & OutResult,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,bool bReturnFaceIndex,bool bReturnPhysMat)
```

AST · строки 296–479

```
298 Объявляет — using namespace ChaosInterface;
300 Вызывает SCOPE_CYCLE_COUNTER(STAT_ConvertQueryImpactHit)
302 Ветка препроцессора — #if WITH_EDITOR
303   Если (bReturnFaceIndex && World && World->IsGameWorld())
305     Если (UPhysicsSettings::Get()->bSuppressFaceRemapTable)
307       Записывает в bReturnFaceIndex значение false
312 Объявляет — FHitFlags Flags = GetFlags(Hit);
313 Вызывает checkSlow(Flags & EHitFlags::Distance)
315 Объявляет — const FPhysicsShape* pHitShape = GetShape(Hit);
316 Объявляет — const auto pHitActor = GetActor(Hit);
318 Объявляет — const uint32 InternalFaceIndex = GetInternalFaceIndex(Hit);
319 Объявляет — const bool bInitialOverlap = HadInitialOverlap(Hit);
321 Если (bInitialOverlap && Geom)
323   Вызывает ConvertOverlappedShapeToImpactHit(World, Hit, StartLoc, EndLoc, OutResult, *Geom, QueryTM, QueryFilter, bReturnPhysMat)
325   Если (pHitShape)
327     Объявляет — const ECollisionShapeType GeometryType = GetGeometryType(*pHitShape);
328     Объявляет — const bool bTriMesh = GeometryType == ECollisionShapeType::Trimesh;
329     Объявляет — const bool bHeightField = GeometryType == ECollisionShapeType::Heightfield;
330     Объявляет — const bool bValidInternalFace = InternalFaceIndex != GetInvalidPhysicsFaceIndex();
331     Если (bReturnFaceIndex && bValidInternalFace)
333       Если (bTriMesh)
335         Записывает в OutResult.FaceIndex значение GetTriangleMeshExternalFaceIndex(*pHitShape, InternalFaceIndex)
337       Иначе
337         Если (bHeightField)
339           Записывает в OutResult.FaceIndex значение InternalFaceIndex
344   Возвращает EConvertQueryResult::Valid
347 Если ((pHitShape == nullptr) || (pHitActor == nullptr))
349   Вызывает OutResult.Reset()
350   Возвращает EConvertQueryResult::Invalid
353 Объявляет — const FPhysicsShape& HitShape = *pHitShape;
354 Объявляет — const auto& HitActor = *pHitActor;
357 Объявляет — const FPhysicsActor* GTActor = GetGTActor(pHitActor);
359 Объявляет — constexpr bool bIsGTQuery = std::is_same<THitLocation, FHitLocation>::value;
360 Объявляет — const FPhysicsShape* GTShape = GetGTShape<bIsGTQuery>(pHitShape, GTActor);
363 Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilter = GetShapeFilterData(HitShape);
364 Объявляет — const ECollisionQueryHitType HitType = FCollisionQueryFilterCallback::CalcQueryHitType(QueryFilter, ShapeFilter);
365 Записывает в OutResult.bBlockingHit значение (HitType == ECollisionQueryHitType::Block)
366 Записывает в OutResult.bStartPenetrating значение bInitialOverlap
369 Объявляет — const float HitTime = GetDistance(Hit)/CheckLength;
370 Записывает в OutResult.Time значение HitTime
371 Записывает в OutResult.Distance значение GetDistance(Hit)
374 Объявляет — const FVector TraceStartToEnd = EndLoc - StartLoc;
375 Объявляет — const FVector SafeLocationToFitShape = StartLoc + (HitTime * TraceStartToEnd);
376 Записывает в OutResult.Location значение SafeLocationToFitShape
378 Объявляет — const bool bUseReturnedPoint = ((Flags & EHitFlags::Position) && !bInitialOverlap);
379 Объявляет — FVector Position = StartLoc;
380 Если (bUseReturnedPoint)
382   Записывает в Position значение GetPosition(Hit)
383   Если (Position.ContainsNaN() && GTActor && GTShape)
385     Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
386       Вызывает SetHitResultFromShapeAndFaceIndex(*GTShape, *GTActor, InternalFaceIndex, OutResult.ImpactPoint, OutResult, bReturnPhysMat)
387       Вызывает UE_LOGF(LogCore, Error, "ConvertQueryImpactHit() NaN details:\n>> Actor:%ls (%ls)\n>> Component:%ls\n>> Item:%d\n>> BoneName:%ls\n>> Time:%f\n>> Distance:%f\n>> Location:%ls\n>> bIsBlocking:%d\n>> bStartPenetrating:%d", *OutResult.GetHitObjectHandle().GetName(), OutResult.HasValidHitObjectHandle() ? *OutResult.GetHitObjectHandle().FetchActor()->GetPathName() : TEXT("no path"), *GetNameSafe(OutResult.GetComponent()), OutResult.Item, *OutResult.BoneName.ToString(), OutResult.Time, OutResult.Distance, *OutResult.Location.ToString(), OutResult.bBlockingHit ? 1 : 0, OutResult.bStartPenetrating ? 1 : 0)
393     Вызывает OutResult.Reset()
394     Вызывает logOrEnsureNanError(TEXT("ConvertQueryImpactHit() received NaN/Inf for position: %s"), *Position.ToString())
395     Возвращает EConvertQueryResult::Invalid
398 Записывает в OutResult.ImpactPoint значение Position
401 Объявляет — const bool bUseReturnedNormal = ((Flags & EHitFlags::Normal) && !bInitialOverlap);
402 Объявляет — const FVector HitNormal = GetNormal(Hit);
403 Если (bUseReturnedNormal && HitNormal.ContainsNaN() && GTActor && GTShape)
405   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
406     Вызывает SetHitResultFromShapeAndFaceIndex(*GTShape, *GTActor, InternalFaceIndex, OutResult.ImpactPoint, OutResult, bReturnPhysMat)
407     Вызывает UE_LOGF(LogCore, Error, "ConvertQueryImpactHit() NaN details:\n>> Actor:%ls (%ls)\n>> Component:%ls\n>> Item:%d\n>> BoneName:%ls\n>> Time:%f\n>> Distance:%f\n>> Location:%ls\n>> bIsBlocking:%d\n>> bStartPenetrating:%d", *OutResult.GetHitObjectHandle().GetName(), OutResult.HasValidHitObjectHandle() ? *OutResult.GetHitObjectHandle().FetchActor()->GetPathName() : TEXT("no path"), *GetNameSafe(OutResult.GetComponent()), OutResult.Item, *OutResult.BoneName.ToString(), OutResult.Time, OutResult.Distance, *OutResult.Location.ToString(), OutResult.bBlockingHit ? 1 : 0, OutResult.bStartPenetrating ? 1 : 0)
413   Вызывает OutResult.Reset()
414   Вызывает logOrEnsureNanError(TEXT("ConvertQueryImpactHit() received NaN/Inf for normal: %s"), *HitNormal.ToString())
415   Возвращает EConvertQueryResult::Invalid
418 Объявляет — FVector OriginalNormal = bUseReturnedNormal ? HitNormal : -TraceStartToEnd;
419 Объявляет — FVector Normal = OriginalNormal.GetSafeNormal();
420 Записывает в OutResult.Normal значение Normal
421 Записывает в OutResult.ImpactNormal значение Normal
423 Записывает в OutResult.TraceStart значение StartLoc
424 Записывает в OutResult.TraceEnd значение EndLoc
427 Если (GTActor && GTShape)
429   Вызывает SetHitResultFromShapeAndFaceIndex(*GTShape, *GTActor, InternalFaceIndex, OutResult.ImpactPoint, OutResult, bReturnPhysMat)
432 Ветка препроцессора — #if ENABLE_CHECK_HIT_NORMAL
433   Вызывает CheckHitResultNormal(OutResult, TEXT("Invalid Normal from ConvertQueryImpactHit"), StartLoc, EndLoc, Geom, OriginalNormal)
436 Если (bUseReturnedNormal && !Normal.IsNormalized())
439   Записывает в Normal значение -TraceStartToEnd.GetSafeNormal()
440   Записывает в OutResult.Normal значение Normal
441   Записывает в OutResult.ImpactNormal значение Normal
444 Объявляет — const ECollisionShapeType SweptGeometryType = Geom ? GetType(*Geom) : ECollisionShapeType::None;
445 Записывает в OutResult.ImpactNormal значение FindGeomOpposingNormal(SweptGeometryType, Hit, TraceStartToEnd, Normal)
447 Объявляет — ECollisionShapeType GeomType = GetGeometryType(HitShape);
449 Если (GeomType == ECollisionShapeType::Heightfield)
451   Если (InternalFaceIndex != GetInvalidPhysicsFaceIndex())
454     Если (bReturnPhysMat && GTActor && GTShape)
456       Если (const FPhysicsMaterial* Material = GetMaterialFromInternalFaceIndex(*GTShape, *GTActor, InternalFaceIndex))
458         Записывает в OutResult.PhysMaterial значение GetUserData(*Material)
461     Если (bReturnFaceIndex)
463       Записывает в OutResult.FaceIndex значение InternalFaceIndex
467 Иначе
467   Если (bReturnFaceIndex && GeomType == ECollisionShapeType::Trimesh && InternalFaceIndex != GetInvalidPhysicsFaceIndex() && GTShape)
469     Записывает в OutResult.FaceIndex значение GetTriangleMeshExternalFaceIndex(*GTShape, InternalFaceIndex)
471   Иначе
471     Если (GeomType == ECollisionShapeType::Convex)
475       Записывает в OutResult.FaceIndex значение INDEX_NONE
478 Возвращает EConvertQueryResult::Valid
```

<a id="sym-1319319"></a>

## ConvertQueryImpactHit

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 481 · function

```
EConvertQueryResult ConvertQueryImpactHit(const UWorld * World,const FHitLocation & Hit,FHitResult & OutResult,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Возвращает результат ConvertQueryImpactHitImp с аргументами World, Hit, OutResult, CheckLength, QueryFilter, StartLoc, EndLoc, Geom, QueryTM, bReturnFaceIndex, bReturnPhysMat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает ConvertQueryImpactHitImp(World, Hit, OutResult, CheckLength, QueryFilter, StartLoc, EndLoc, Geom, QueryTM, bReturnFaceIndex, bReturnPhysMat)
```

<a id="sym-1319320"></a>

## ConvertQueryImpactHit

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 485 · function

```
EConvertQueryResult ConvertQueryImpactHit(const UWorld * World,const ChaosInterface::FPTLocationHit & Hit,FHitResult & OutResult,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Возвращает результат ConvertQueryImpactHitImp с аргументами World, Hit, OutResult, CheckLength, QueryFilter, StartLoc, EndLoc, Geom, QueryTM, bReturnFaceIndex, bReturnPhysMat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает ConvertQueryImpactHitImp(World, Hit, OutResult, CheckLength, QueryFilter, StartLoc, EndLoc, Geom, QueryTM, bReturnFaceIndex, bReturnPhysMat)
```

<a id="sym-1319321"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 491 · function

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,HitType * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FHitResult> & OutHits,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

AST · строки 491–530

```
493 Вызывает OutHits.Reserve(OutHits.Num() + NumHits)
494 Объявляет — EConvertQueryResult ConvertResult = EConvertQueryResult::Valid;
495 Объявляет — bool bHadBlockingHit = false;
496 Объявляет — const FVector Dir = (EndLoc - StartLoc).GetSafeNormal();
498 Цикл — for(int32 i=0; i<NumHits; i++)
500   Объявляет — HitType& Hit = Hits[i];
501   Если (GetDistance(Hit) <= MaxDistance)
503     Если (std::is_same_v<HitType, FHitSweep> || std::is_same_v<HitType, ChaosInterface::FPTSweepHit>)
505       Если (!HadInitialOverlap(Hit))
507         Вызывает SetInternalFaceIndex(Hit, FindFaceIndex(Hit, Dir))
511     Объявляет — FHitResult& NewResult = OutHits[OutHits.AddDefaulted()];
512     Если (ConvertQueryImpactHit(World, Hit, NewResult, CheckLength, QueryFilter, StartLoc, EndLoc, Geom, QueryTM, bReturnFaceIndex, bReturnPhysMat) == EConvertQueryResult::Valid)
514       Обновляет bHadBlockingHit операцией |= с NewResult.bBlockingHit
516     Иначе
519       Вызывает OutHits.Pop(EAllowShrinking::No)
520       Записывает в ConvertResult значение EConvertQueryResult::Invalid
527 Вызывает OutHits.Sort( FCompareFHitResultTime() )
528 Записывает в OutHasValidBlockingHit значение bHadBlockingHit
529 Возвращает ConvertResult
```

<a id="sym-1319322"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 533 · function

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,Hit * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,FHitResult & OutHit,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

AST · строки 533–546

```
535 Объявляет — const FVector Dir = (EndLoc - StartLoc).GetSafeNormal();
536 Если (std::is_same_v<Hit, FHitSweep> || std::is_same_v<Hit, ChaosInterface::FPTSweepHit>)
538   Если (!HadInitialOverlap(Hits[0]))
540     Вызывает SetInternalFaceIndex(Hits[0], FindFaceIndex(Hits[0], Dir))
543 Объявляет — EConvertQueryResult Result = ConvertQueryImpactHit(World, Hits[0], OutHit, CheckLength, QueryFilter, StartLoc, EndLoc, Geom, QueryTM, bReturnFaceIndex, bReturnPhysMat);
544 Записывает в OutHasValidBlockingHit значение Result == EConvertQueryResult::Valid
545 Возвращает Result
```

<a id="sym-1319323"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 548 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,FHitSweep * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FHitResult> & OutHits,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319324"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 549 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,FHitSweep * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,FHitResult & OutHit,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319325"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 550 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,ChaosInterface::FPTSweepHit * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FHitResult> & OutHits,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319326"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 551 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,ChaosInterface::FPTSweepHit * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,FHitResult & OutHit,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319327"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 552 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,FHitRaycast * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FHitResult> & OutHits,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319328"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 553 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,FHitRaycast * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,FHitResult & OutHit,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319329"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 554 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,ChaosInterface::FPTRaycastHit * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FHitResult> & OutHits,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319330"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 555 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,ChaosInterface::FPTRaycastHit * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,FHitResult & OutHit,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319331"></a>

## ConvertOverlappedShapeToImpactHit

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 559 · function

```
bool ConvertOverlappedShapeToImpactHit(const UWorld * World,const THitLocation & Hit,const FVector & StartLoc,const FVector & EndLoc,FHitResult & OutResult,const FPhysicsGeometry & Geom,const FTransform & QueryTM,const Chaos::Filter::FQueryFilterData & QueryFilter,bool bReturnPhysMat)
```

AST · строки 559–684

```
561 Объявляет — using namespace ChaosInterface;
563 Вызывает SCOPE_CYCLE_COUNTER(STAT_CollisionConvertOverlapToHit)
565 Объявляет — const FPhysicsShape* pHitShape = GetShape(Hit);
566 Объявляет — const auto pHitActor = GetActor(Hit);
567 Если ((pHitShape == nullptr) || (pHitActor == nullptr))
569   Вызывает OutResult.Reset()
570   Возвращает false
573 Объявляет — const FPhysicsShape& HitShape = *pHitShape;
574 Объявляет — const auto& HitActor = *pHitActor;
577 Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilter = GetShapeFilterData(HitShape);
578 Объявляет — const ECollisionQueryHitType HitType = FCollisionQueryFilterCallback::CalcQueryHitType(QueryFilter, ShapeFilter);
579 Объявляет — const bool bBlockingHit = (HitType == ECollisionQueryHitType::Block);
580 Записывает в OutResult.bBlockingHit значение bBlockingHit
583 Записывает в OutResult.bStartPenetrating значение true
584 Записывает в OutResult.Time значение 0.f
585 Записывает в OutResult.Distance значение 0.f
588 Записывает в OutResult.Location значение QueryTM.GetLocation()
590 Объявляет — const bool bValidPosition = !!(GetFlags(Hit) & EHitFlags::Position);
591 Если (bValidPosition)
593   Объявляет — const FVector HitPosition = GetPosition(Hit);
594   Объявляет — const bool bFinitePosition = !HitPosition.ContainsNaN();
595   Если (bFinitePosition)
597     Записывает в OutResult.ImpactPoint значение HitPosition
599   Иначе
601     Записывает в OutResult.ImpactPoint значение StartLoc
602     Вызывает UE_LOGF(LogPhysics, Verbose, "Warning: ConvertOverlappedShapeToImpactHit: MTD returned NaN :( position: %ls", *HitPosition.ToString())
605 Иначе
607   Записывает в OutResult.ImpactPoint значение StartLoc
609 Записывает в OutResult.TraceStart значение StartLoc
610 Записывает в OutResult.TraceEnd значение EndLoc
612 Объявляет — const FVector HitNormal = GetNormal(Hit);
613 Объявляет — const bool bFiniteNormal = !HitNormal.ContainsNaN();
614 Объявляет — const bool bHasNormal = (GetFlags(Hit) & EHitFlags::Normal) != EHitFlags::None;
615 Объявляет — const bool bValidNormal = bHasNormal && bFiniteNormal;
618 Если (bValidNormal)
620   Записывает в OutResult.ImpactNormal значение HitNormal
621   Записывает в OutResult.PenetrationDepth значение FMath::Abs(GetDistance(Hit))
623 Иначе
626   Записывает в OutResult.ImpactNormal значение FVector::UpVector
627   Записывает в OutResult.PenetrationDepth значение 0.f
628   Если (!bFiniteNormal)
630     Вызывает UE_LOGF(LogPhysics, Verbose, "Warning: ConvertOverlappedShapeToImpactHit: MTD returned NaN :( normal: %ls", *HitNormal.ToString())
634 Ветка препроцессора — #if DRAW_OVERLAPPING_TRIS
635   Если (CVarShowInitialOverlaps != 0 && World && World->IsGameWorld())
637     Вызывает DrawOverlappingTris(World, Hit, Geom, QueryTM)
641 Если (bBlockingHit)
645   Если (GetDistance(Hit) == 0.f || !bValidNormal)
647     Вызывает ComputeZeroDistanceImpactNormalAndPenetration(World, Hit, Geom, QueryTM, OutResult)
650 Иначе
653   Если (!bValidNormal)
655     Записывает в OutResult.ImpactNormal значение (StartLoc - EndLoc).GetSafeNormal()
658     Объявляет — const bool bIsNormalized = OutResult.ImpactNormal.IsNormalized();
659     Если (!bIsNormalized)
661       Если (bHasNormal)
663         Вызывает ensureMsgf(false, TEXT("Unable to compute valid normal from start/end when normal was requested. Start: %s, End: %s."), *StartLoc.ToString(), *EndLoc.ToString())
666       Записывает в OutResult.ImpactNormal значение FVector::UpVector
671 Записывает в OutResult.Normal значение OutResult.ImpactNormal
673 Объявляет — const FPhysicsActor* GTHitActor = GetGTActor(&HitActor);
676 Объявляет — constexpr bool bIsGTQuery = std::is_same<THitLocation, FHitLocation>::value;
677 Объявляет — const FPhysicsShape* GTHitShape = GetGTShape<bIsGTQuery>(&HitShape, GTHitActor);
678 Если (GTHitActor && GTHitShape)
680   Вызывает SetHitResultFromShapeAndFaceIndex(*GTHitShape, *GTHitActor, GetInternalFaceIndex(Hit), OutResult.ImpactPoint, OutResult, bReturnPhysMat)
683 Возвращает bBlockingHit
```

<a id="sym-1319332"></a>

## ConvertQueryOverlap

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 687 · function

```
void ConvertQueryOverlap(const FPhysicsShape & Shape,const FPhysicsActor & Actor,FOverlapResult & OutOverlap,const Chaos::Filter::FQueryFilterData & QueryFilter)
```

AST · строки 687–771

```
689 Объявляет — using namespace ChaosInterface;
692 Записывает в OutOverlap.PhysicsObject значение nullptr
694 Если (!HasValidUserData(Actor))
696   Завершает вызов без значения
699 Иначе
699   Если (const FBodyInstance* BodyInst = GetUserData(Actor))
701     Записывает в BodyInst значение FPhysicsInterface::ShapeToOriginalBodyInstance(BodyInst, &Shape)
702     Если (BodyInst->OwnerComponent.IsValid())
706       Записывает в OutOverlap.OverlapObjectHandle значение FActorInstanceHandle::MakeActorHandleToResolve(BodyInst->OwnerComponent, BodyInst->InstanceBodyIndex)
707       Записывает в OutOverlap.Component значение BodyInst->OwnerComponent
714     Объявляет — const FPhysicsActorHandle& PhysicsActor = BodyInst->GetActorReferenceWithWelding();
715     Записывает в OutOverlap.PhysicsObject значение PhysicsActor ? PhysicsActor->GetPhysicsObject() : nullptr
717     Если (OutOverlap.PhysicsObject != nullptr)
719       Записывает в OutOverlap.PhysicsObjectOwner значение OutOverlap.Component
720       Если (FChaosUserEntityAppend* ChaosUserEntityAppend = FChaosUserData::Get<FChaosUserEntityAppend>(Actor.UserData()))
722         Записывает в OutOverlap.PhysicsObjectOwner значение ChaosUserEntityAppend->GetOwnerObject()
727     Объявляет — int32 ItemIndex = INDEX_NONE;
729     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
730       Записывает в ItemIndex значение BodyInst->InstanceBodyIndex
731       Ветка препроцессора — #else
732         Если (const IPhysicsBodyInstanceOwner* BodyInstanceOwner = IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromOverlapResult(OutOverlap))
734           Объявляет — const bool bUseBodyIndex = BodyInstanceOwner->IsMultiBodyOverlap();
735           Записывает в ItemIndex значение bUseBodyIndex ? BodyInst->InstanceBodyIndex : INDEX_NONE
738     Вызывает OutOverlap.SetItemIndex(ItemIndex)
740   Иначе
744     Объявляет — UPrimitiveComponent* PossibleOwner = GetPrimitiveComponentFromUserData(Actor);
746     Если (PossibleOwner)
750       Записывает в OutOverlap.OverlapObjectHandle значение FActorInstanceHandle::MakeActorHandleToResolve(PossibleOwner, INDEX_NONE)
751       Записывает в OutOverlap.Component значение PossibleOwner
752       Вызывает OutOverlap.SetItemIndex(INDEX_NONE)
755       Если (const IPhysicsProxyBase* ActorProxy = Actor.GetProxy())
757         Если (ActorProxy->GetType() == EPhysicsProxyType::GeometryCollectionType)
759           Объявляет — const FGeometryCollectionPhysicsProxy* ConcreteProxy = static_cast<const FGeometryCollectionPhysicsProxy*>(ActorProxy);
760           Объявляет — const FGeometryCollectionItemIndex ItemIndex = ConcreteProxy->GetItemIndexFromGTParticle_External(Actor.CastToRigidParticle());
761           Вызывает OutOverlap.SetItemIndex(ItemIndex.GetItemIndex())
766     Иначе
768       Вызывает ensureMsgf(false, TEXT("ConvertQueryOverlap called with bad payload type"))
```

<a id="sym-1319333"></a>

## AddUniqueOverlap

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 774 · function

```
void AddUniqueOverlap(TArray<FOverlapResult> & OutOverlaps,const FOverlapResult & NewOverlap)
```

AST · строки 774–798

```
777 Цикл — for(int32 TestIdx=0; TestIdx<OutOverlaps.Num(); TestIdx++)
779   Объявляет — FOverlapResult& Overlap = OutOverlaps[TestIdx];
781   Если (FOverlapKey(Overlap) == FOverlapKey(NewOverlap))
784     Вызывает checkSlow(Overlap.OverlapObjectHandle == NewOverlap.OverlapObjectHandle)
787     Если (!Overlap.bBlockingHit && NewOverlap.bBlockingHit)
789       Записывает в Overlap значение NewOverlap
792     Завершает вызов без значения
797 Вызывает OutOverlaps.Add(NewOverlap)
```

<a id="sym-1319334"></a>

## IsBlocking

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 800 · function

```
bool IsBlocking(const FPhysicsShape & Shape,const Chaos::Filter::FQueryFilterData & QueryFilter)
```

AST · строки 800–809

```
802 Объявляет — using namespace ChaosInterface;
805 Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilter = GetShapeFilterData(Shape);
806 Объявляет — const ECollisionQueryHitType HitType = FCollisionQueryFilterCallback::CalcQueryHitType(QueryFilter, ShapeFilter);
807 Объявляет — const bool bBlock = (HitType == ECollisionQueryHitType::Block);
808 Возвращает bBlock
```

<a id="sym-1319335"></a>

## ConvertOverlapResultsImp

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 821 · function

```
bool ConvertOverlapResultsImp(int32 NumOverlaps,THitOverlap * OverlapResults,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FOverlapResult> & OutOverlaps)
```

AST · строки 821–906

```
823 Вызывает SCOPE_CYCLE_COUNTER(STAT_CollisionConvertOverlap)
825 Объявляет — const int32 ExpectedSize = OutOverlaps.Num() + NumOverlaps;
826 Вызывает OutOverlaps.Reserve(ExpectedSize)
827 Объявляет — bool bBlockingFound = false;
828 Объявляет — constexpr bool bIsGTQuery = std::is_same<THitOverlap, FHitOverlap>::value;
830 Если (ExpectedSize >= GNumOverlapsRequiredForTMap)
833   Объявляет — TMap<FOverlapKey, int32, TInlineSetAllocator<64>> OverlapMap;
834   Вызывает OverlapMap.Reserve(ExpectedSize)
837   Цикл — for (int32 ExistingIndex = 0; ExistingIndex < OutOverlaps.Num(); ++ExistingIndex)
839     Объявляет — const FOverlapResult& ExistingOverlap = OutOverlaps[ExistingIndex];
840     Вызывает OverlapMap.Add(FOverlapKey(ExistingOverlap), ExistingIndex + 1)
843   Цикл — for (int32 PResultIndex = 0; PResultIndex < NumOverlaps; ++PResultIndex)
845     Объявляет — FOverlapResult NewOverlap;
846     Объявляет — const auto Actor = GetActor(OverlapResults[PResultIndex]);
847     Объявляет — const FPhysicsShape* Shape = GetShape(OverlapResults[PResultIndex]);
849     Объявляет — const bool bBlock = IsBlocking(*Shape, QueryFilter);
850     Записывает в NewOverlap.bBlockingHit значение bBlock
851     Обновляет bBlockingFound операцией |= с bBlock
853     Объявляет — const FPhysicsActor* GTActor = GetGTActor(Actor);
854     Объявляет — const FPhysicsShape* GTShape = GetGTShape<bIsGTQuery>(Shape, GTActor);
855     Если (GTActor && GTShape)
857       Вызывает ConvertQueryOverlap(*GTShape, *GTActor, NewOverlap, QueryFilter)
864     Объявляет — int32& DestinationIndex = OverlapMap.FindOrAdd(FOverlapKey(NewOverlap));
865     Если (DestinationIndex == 0)
867       Записывает в DestinationIndex значение OutOverlaps.Add(NewOverlap) + 1
869     Иначе
871       Объявляет — FOverlapResult& ExistingOverlap = OutOverlaps[DestinationIndex - 1];
874       Если (!ExistingOverlap.bBlockingHit && NewOverlap.bBlockingHit)
876         Записывает в ExistingOverlap значение NewOverlap
881 Иначе
884   Цикл — for (int32 i = 0; i < NumOverlaps; i++)
886     Объявляет — FOverlapResult NewOverlap;
887     Объявляет — const auto Actor = GetActor(OverlapResults[i]);
888     Объявляет — const FPhysicsShape* Shape = GetShape(OverlapResults[i]);
890     Объявляет — const bool bBlock = IsBlocking(*Shape, QueryFilter);
891     Записывает в NewOverlap.bBlockingHit значение bBlock
892     Обновляет bBlockingFound операцией |= с bBlock
894     Объявляет — const FPhysicsActor* GTActor = GetGTActor(Actor);
895     Объявляет — const FPhysicsShape* GTShape = GetGTShape<bIsGTQuery>(Shape, GTActor);
896     Если (GTActor && GTShape)
898       Вызывает ConvertQueryOverlap(*GTShape, *GTActor, NewOverlap, QueryFilter)
901     Вызывает AddUniqueOverlap(OutOverlaps, NewOverlap)
905 Возвращает bBlockingFound
```

<a id="sym-1319336"></a>

## ConvertOverlapResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 908 · function

```
bool ConvertOverlapResults(int32 NumOverlaps,FHitOverlap * OverlapResults,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FOverlapResult> & OutOverlaps)
```

Возвращает результат ConvertOverlapResultsImp с аргументами NumOverlaps, OverlapResults, QueryFilter, OutOverlaps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 908–911

```
910 Возвращает ConvertOverlapResultsImp(NumOverlaps, OverlapResults, QueryFilter, OutOverlaps)
```

<a id="sym-1319337"></a>

## ConvertOverlapResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 913 · function

```
bool ConvertOverlapResults(int32 NumOverlaps,ChaosInterface::FPTOverlapHit * OverlapResults,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FOverlapResult> & OutOverlaps)
```

Возвращает результат ConvertOverlapResultsImp с аргументами NumOverlaps, OverlapResults, QueryFilter, OutOverlaps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–916

```
915 Возвращает ConvertOverlapResultsImp(NumOverlaps, OverlapResults, QueryFilter, OutOverlaps)
```

<a id="sym-1319338"></a>

## ConvertOverlapToHitResult

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 918 · function

```
FHitResult ConvertOverlapToHitResult(const FOverlapResult & Overlap)
```

AST · строки 918–928

```
920 Объявляет — FHitResult Hit;
921 Записывает в Hit.bBlockingHit значение Overlap.bBlockingHit
922 Записывает в Hit.Item значение GetItemIndex(Overlap)
923 Записывает в Hit.Component значение Overlap.Component
924 Записывает в Hit.PhysicsObject значение Overlap.PhysicsObject
925 Записывает в Hit.PhysicsObjectOwner значение Overlap.PhysicsObjectOwner
926 Записывает в Hit.HitObjectHandle значение Overlap.OverlapObjectHandle
927 Возвращает Hit
```

<a id="sym-1319339"></a>

## FCompareFHitResultTime::operator ()

Source/Runtime/Engine/Private/Collision/CollisionConversions.cpp, строка 930 · function

```
bool FCompareFHitResultTime::operator ()(const FHitResult & A,const FHitResult & B) const
```

AST · строки 930–940

```
932 Если (A.Time == B.Time)
936   Возвращает (A.bBlockingHit == B.bBlockingHit) ? true : B.bBlockingHit
939 Возвращает A.Time < B.Time
```

<a id="sym-1319340"></a>

## ConvertQueryImpactHit

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 32 · prototype

```
EConvertQueryResult ConvertQueryImpactHit(const UWorld * World,const FHitLocation & PHit,FHitResult & OutResult,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,bool bReturnFaceIndex,bool bReturnPhysMat)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319319)

Комментарий исходника

```
Util to convert single chaos hit (raycast or sweep) to unreal hit result

@param	PHit		Chaos hit data
@param	OutResult	(out) Result converted
@param	CheckLength	Distance of trace
@param	QueryFilter	Query Filter 
@param	StartLoc	Start of trace
@param	EndLoc
@param	Geom
@param	bReturnFaceIndex	True if we want to lookup the face index
@param	bReturnPhysMat		True if we want to lookup the physical material
@return	Whether result passed NaN/Inf checks.
```

<a id="sym-1319341"></a>

## ConvertQueryImpactHit

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 33 · prototype

```
EConvertQueryResult ConvertQueryImpactHit(const UWorld * World,const ChaosInterface::FPTLocationHit & PHit,FHitResult & OutResult,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,bool bReturnFaceIndex,bool bReturnPhysMat)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319320)

<a id="sym-1319342"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 51 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,Hit * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FHitResult> & OutHits,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

Комментарий исходника

```
Util to convert Chaos sweep results to unreal hit results and add to array

@param	OutHasValidBlockingHit set to whether there is a valid blocking hit found in the results.
@param	NumHits		Number of Hits
@param	Hits		Array of hits
@param	CheckLength	Distance of trace
@param	QueryFilter	Query Filter 
@param	StartLoc	Start of trace
@param	EndLoc		End of trace
@param	Geom
@param	bReturnFaceIndex	True if we want to lookup the face index
@param	bReturnPhysMat		True if we want to lookup the physical material
@return	Whether all results passed NaN/Inf checks.
```

<a id="sym-1319343"></a>

## ConvertTraceResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 54 · prototype

```
EConvertQueryResult ConvertTraceResults(bool & OutHasValidBlockingHit,const UWorld * World,int32 NumHits,Hit * Hits,float CheckLength,const Chaos::Filter::FQueryFilterData & QueryFilter,FHitResult & OutHits,const FVector & StartLoc,const FVector & EndLoc,const FPhysicsGeometry * Geom,const FTransform & QueryTM,float MaxDistance,bool bReturnFaceIndex,bool bReturnPhysMat)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319322)

<a id="sym-1319344"></a>

## ConvertQueryOverlap

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 64 · prototype

```
void ConvertQueryOverlap(const UWorld * World,const FPhysicsShape & PShape,const FPhysicsActorHandle & PActor,FOverlapResult & OutOverlap,const Chaos::Filter::FQueryFilterData & QueryFilter)
```

Комментарий исходника

```
Util to convert Chaos overlap query to our overlap result

@param	PShape		Shape that overlaps
@param	PActor		Specific actor as PShape might be shared among many actors
@param	OutOverlap	(out) Result converted
@param	QueryFilter	Query Filter
```

<a id="sym-1319345"></a>

## IsBlocking

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 73 · prototype

```
bool IsBlocking(const FPhysicsShape & PShape,const Chaos::Filter::FQueryFilterData & QueryFilter)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319334)

Комментарий исходника

```
Util to determine if a shape is deemed blocking based on the query filter

@param PShape Shape that overlaps
@QueryFilter Query Filter
@return true if the query filter and shape filter resolve to be blocking
```

<a id="sym-1319346"></a>

## ConvertOverlapResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 84 · prototype

```
bool ConvertOverlapResults(int32 NumOverlaps,FHitOverlap * POverlapResults,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FOverlapResult> & OutOverlaps)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319336)

Комментарий исходника

```
Util to convert a list of overlap hits into FOverlapResult and add them to OutOverlaps, if not already there

@param	NumOverlaps	Number Of Overlaps that happened
@param	POverlapResults			Overlaps list
@param	QueryFilter	Query filter for converting
@return	OutOverlaps	Converted data
```

<a id="sym-1319347"></a>

## ConvertOverlapResults

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 85 · prototype

```
bool ConvertOverlapResults(int32 NumOverlaps,ChaosInterface::FPTOverlapHit * POverlapResults,const Chaos::Filter::FQueryFilterData & QueryFilter,TArray<FOverlapResult> & OutOverlaps)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319337)

<a id="sym-1319348"></a>

## ConvertOverlapToHitResult

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 90 · prototype

```
FHitResult ConvertOverlapToHitResult(const FOverlapResult & Overlap)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319338)

Комментарий исходника

```
Converts an overlap result to a hit result.
```

<a id="sym-1319349"></a>

## FCompareFHitResultTime::operator ()

Source/Runtime/Engine/Private/Collision/CollisionConversions.h, строка 94 · prototype

```
bool FCompareFHitResultTime::operator ()(const FHitResult & A,const FHitResult & B) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319339)

<a id="sym-1319350"></a>

## DrawLineTraces

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 24 · function

```
void DrawLineTraces(const UWorld * InWorld,const FVector & Start,const FVector & End,const TArray<FHitResult> & Hits,float Lifetime)
```

AST · строки 24–43

```
26 Объявляет — FColor Color = (Hits.Num() > 0)? CollisionDebugDrawing::HitColor: CollisionDebugDrawing::TraceColor;
27 Вызывает DrawDebugLine(InWorld, Start, End, Color, false, Lifetime)
29 Цикл — for(int32 HitIdx=0; HitIdx<Hits.Num(); HitIdx++)
31   Объявляет — const FHitResult& Hit = Hits[HitIdx];
33   Объявляет — FVector NormalStart = Hit.Location;
34   Объявляет — FVector NormalEnd = NormalStart + (Hit.Normal * CollisionDebugDrawing::NormalLength);
35   Объявляет — const FColor NormalColor = Hit.bBlockingHit ? CollisionDebugDrawing::BlockColor : CollisionDebugDrawing::TouchColor;
36   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, NormalColor, false, Lifetime)
37   Записывает в NormalStart значение Hit.ImpactPoint
38   Записывает в NormalEnd значение NormalStart + (Hit.ImpactNormal * CollisionDebugDrawing::NormalLength)
39   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, NormalColor, false, Lifetime)
41   Вызывает UE_LOGF(LogCollision, Log, "  %d: T=%f C='%ls' BLOCK=%d", HitIdx, Hit.Time, *GetPathNameSafe(Hit.Component.Get()), Hit.bBlockingHit)
```

<a id="sym-1319351"></a>

## DrawSphereSweeps

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 45 · function

```
void DrawSphereSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,const float Radius,const TArray<FHitResult> & Hits,float Lifetime)
```

AST · строки 45–66

```
47 Объявляет — FColor Color = (Hits.Num() > 0)? CollisionDebugDrawing::HitColor: CollisionDebugDrawing::TraceColor;
48 Вызывает DrawDebugSphere(InWorld, Start, Radius, FMath::Max(Radius/4.f, 2.f), Color, false, Lifetime)
49 Вызывает DrawDebugSphere(InWorld, End, Radius, FMath::Max(Radius/4.f, 2.f), Color, false, Lifetime)
50 Вызывает DrawDebugLine(InWorld, Start+FVector(0, 0, Radius), End+FVector(0, 0, Radius), Color, false, Lifetime)
51 Вызывает DrawDebugLine(InWorld, Start-FVector(0, 0, Radius), End-FVector(0, 0, Radius), Color, false, Lifetime)
52 Цикл — for(int32 HitIdx=0; HitIdx<Hits.Num(); HitIdx++)
54   Объявляет — const FHitResult& Hit = Hits[HitIdx];
56   Объявляет — FVector NormalStart = Hit.Location;
57   Объявляет — FVector NormalEnd = NormalStart + (Hit.Normal * CollisionDebugDrawing::NormalLength);
58   Объявляет — const FColor NormalColor = Hit.bBlockingHit ? CollisionDebugDrawing::BlockColor : CollisionDebugDrawing::TouchColor;
59   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, NormalColor, false, Lifetime)
60   Записывает в NormalStart значение Hit.ImpactPoint
61   Записывает в NormalEnd значение NormalStart + (Hit.ImpactNormal * CollisionDebugDrawing::NormalLength)
62   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, NormalColor, false, Lifetime)
```

<a id="sym-1319352"></a>

## DrawBoxSweeps

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 68 · function

```
void DrawBoxSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,const FVector & Extent,const FQuat & Rot,const TArray<FHitResult> & Hits,float Lifetime)
```

AST · строки 68–101

```
70 Объявляет — FBox StartBox(Start-Extent, Start+Extent);
71 Объявляет — FBox EndBox(End-Extent, End+Extent);
73 Объявляет — FColor Color = (Hits.Num() > 0)? CollisionDebugDrawing::HitColor: CollisionDebugDrawing::TraceColor;
75 Вызывает DrawDebugLine(InWorld, Start, End, Color, false, Lifetime)
76 Вызывает DrawDebugBox(InWorld, StartBox.GetCenter(), StartBox.GetExtent(), Rot, Color, false, Lifetime)
77 Вызывает DrawDebugBox(InWorld, EndBox.GetCenter(), EndBox.GetExtent(), Rot, Color, false, Lifetime)
78 Вызывает DrawDebugLine(InWorld, StartBox.Min, EndBox.Min, Color, false, Lifetime)
79 Вызывает DrawDebugLine(InWorld, FVector(StartBox.Min.X, StartBox.Min.Y, StartBox.Max.Z), FVector(EndBox.Min.X, EndBox.Min.Y, EndBox.Max.Z), Color, false, Lifetime)
80 Вызывает DrawDebugLine(InWorld, FVector(StartBox.Min.X, StartBox.Max.Y, StartBox.Max.Z), FVector(EndBox.Min.X, EndBox.Max.Y, EndBox.Max.Z), Color, false, Lifetime)
81 Вызывает DrawDebugLine(InWorld, FVector(StartBox.Min.X, StartBox.Max.Y, StartBox.Min.Z), FVector(EndBox.Min.X, EndBox.Max.Y, EndBox.Min.Z), Color, false, Lifetime)
82 Вызывает DrawDebugLine(InWorld, FVector(StartBox.Max.X, StartBox.Max.Y, StartBox.Min.Z), FVector(EndBox.Max.X, EndBox.Max.Y, EndBox.Min.Z), Color, false, Lifetime)
83 Вызывает DrawDebugLine(InWorld, FVector(StartBox.Max.X, StartBox.Min.Y, StartBox.Min.Z), FVector(EndBox.Max.X, EndBox.Min.Y, EndBox.Min.Z), Color, false, Lifetime)
84 Вызывает DrawDebugLine(InWorld, FVector(StartBox.Max.X, StartBox.Min.Y, StartBox.Max.Z), FVector(EndBox.Max.X, EndBox.Min.Y, EndBox.Max.Z), Color, false, Lifetime)
85 Вызывает DrawDebugLine(InWorld, StartBox.Max, EndBox.Max, Color, false, Lifetime)
87 Цикл — for(int32 HitIdx=0; HitIdx<Hits.Num(); HitIdx++)
89   Объявляет — const FHitResult& Hit = Hits[HitIdx];
91   Объявляет — FVector NormalStart = Hit.Location;
92   Объявляет — FVector NormalEnd = NormalStart + (Hit.Normal * CollisionDebugDrawing::NormalLength);
93   Объявляет — const FColor NormalColor = Hit.bBlockingHit ? CollisionDebugDrawing::BlockColor : CollisionDebugDrawing::TouchColor;
94   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, NormalColor, false, Lifetime)
95   Записывает в NormalStart значение Hit.ImpactPoint
96   Записывает в NormalEnd значение NormalStart + (Hit.ImpactNormal * CollisionDebugDrawing::NormalLength)
97   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, NormalColor, false, Lifetime)
```

<a id="sym-1319353"></a>

## DrawCapsuleSweeps

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 103 · function

```
void DrawCapsuleSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,float HalfHeight,float Radius,const FQuat & Rotation,const TArray<FHitResult> & Hits,float Lifetime)
```

AST · строки 103–143

```
105 Объявляет — FColor Color = (Hits.Num() > 0)? CollisionDebugDrawing::HitColor: CollisionDebugDrawing::TraceColor;
106 Если (Hits.Num() > 0 && Hits[0].bBlockingHit)
108   Записывает в Color значение CollisionDebugDrawing::PenetratingColor
111 Вызывает DrawDebugLine(InWorld, Start, End, Color, false, Lifetime)
112 Вызывает DrawDebugCapsule(InWorld, Start, HalfHeight, Radius, Rotation, Color, false, Lifetime)
113 Вызывает DrawDebugCapsule(InWorld, End, HalfHeight, Radius, Rotation, Color, false, Lifetime)
115 Объявляет — FVector CenterToEndTip = Rotation.RotateVector(FVector(0, 0, HalfHeight));
117 Вызывает DrawDebugLine(InWorld, Start + CenterToEndTip, End + CenterToEndTip, Color, false, Lifetime)
118 Вызывает DrawDebugLine(InWorld, Start - CenterToEndTip, End - CenterToEndTip, Color, false, Lifetime)
120 Объявляет — FVector Dir = (End-Start);
121 Вызывает Dir.Normalize()
122 Объявляет — FVector Up(0, 0, 1);
123 Объявляет — FVector Right = Dir ^ Up;
124 Обновляет Right операцией *= с Radius
126 Вызывает DrawDebugLine(InWorld, Start - Right, End - Right, CollisionDebugDrawing::TraceColor, false, Lifetime)
127 Вызывает DrawDebugLine(InWorld, Start + Right, End + Right, CollisionDebugDrawing::TraceColor, false, Lifetime)
129 Цикл — for(int32 HitIdx=0; HitIdx<Hits.Num(); HitIdx++)
131   Объявляет — const FHitResult& Hit = Hits[HitIdx];
133   Объявляет — FVector NormalStart = Hit.Location;
134   Объявляет — FVector NormalEnd = NormalStart + (Hit.Normal * CollisionDebugDrawing::NormalLength);
135   Объявляет — const FColor NormalColor = Hit.bBlockingHit ? CollisionDebugDrawing::BlockColor : CollisionDebugDrawing::TouchColor;
136   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, NormalColor, false, Lifetime)
137   Записывает в NormalStart значение Hit.ImpactPoint
138   Записывает в NormalEnd значение NormalStart + (Hit.ImpactNormal * CollisionDebugDrawing::NormalLength)
139   Вызывает DrawDebugDirectionalArrow(InWorld, NormalStart, NormalEnd, 5.f, FColor(255, 255, 0), false, Lifetime)
```

<a id="sym-1319354"></a>

## DrawBoxOverlap

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 145 · function

```
void DrawBoxOverlap(const UWorld * InWorld,const FVector & Pos,const FVector & Extent,const FQuat & Rot,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

AST · строки 145–162

```
147 Объявляет — FColor Color = (Overlaps.Num() > 0)? CollisionDebugDrawing::HitColor: CollisionDebugDrawing::TraceColor;
148 Вызывает DrawDebugBox(InWorld, Pos, Extent, Rot, Color, false, Lifetime)
150 Цикл — for(int32 OverlapIdx=0; OverlapIdx<Overlaps.Num(); OverlapIdx++)
152   Объявляет — const FOverlapResult& Overlap = Overlaps[OverlapIdx];
154   Если (Overlap.Component.Get())
156     Объявляет — const FColor OverlapColor = Overlap.bBlockingHit ? CollisionDebugDrawing::BlockColor : CollisionDebugDrawing::TouchColor;
157     Вызывает DrawDebugDirectionalArrow(InWorld, Pos, Overlap.Component->GetComponentLocation(), 5.f, OverlapColor, false, Lifetime)
```

<a id="sym-1319355"></a>

## DrawSphereOverlap

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 164 · function

```
void DrawSphereOverlap(const UWorld * InWorld,const FVector & Pos,const float Radius,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

AST · строки 164–181

```
166 Объявляет — FColor Color = (Overlaps.Num() > 0)? CollisionDebugDrawing::HitColor: CollisionDebugDrawing::TraceColor;
167 Вызывает DrawDebugSphere(InWorld, Pos, Radius, FMath::Max(Radius/4.f, 2.f), Color, false, Lifetime)
169 Цикл — for(int32 OverlapIdx=0; OverlapIdx<Overlaps.Num(); OverlapIdx++)
171   Объявляет — const FOverlapResult& Overlap = Overlaps[OverlapIdx];
173   Если (Overlap.Component.Get())
175     Объявляет — const FColor OverlapColor = Overlap.bBlockingHit ? CollisionDebugDrawing::BlockColor : CollisionDebugDrawing::TouchColor;
176     Вызывает DrawDebugDirectionalArrow(InWorld, Pos, Overlap.Component->GetComponentLocation(), 5.f, OverlapColor, false, Lifetime)
```

<a id="sym-1319356"></a>

## DrawCapsuleOverlap

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 183 · function

```
void DrawCapsuleOverlap(const UWorld * InWorld,const FVector & Pos,const float HalfHeight,const float Radius,const FQuat & Rot,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

AST · строки 183–200

```
185 Объявляет — FColor Color = (Overlaps.Num() > 0)? CollisionDebugDrawing::HitColor: CollisionDebugDrawing::TraceColor;
186 Вызывает DrawDebugCapsule(InWorld, Pos, HalfHeight, Radius, Rot, Color, false, Lifetime)
188 Цикл — for(int32 OverlapIdx=0; OverlapIdx<Overlaps.Num(); OverlapIdx++)
190   Объявляет — const FOverlapResult& Overlap = Overlaps[OverlapIdx];
192   Если (Overlap.Component.Get())
194     Объявляет — const FColor OverlapColor = Overlap.bBlockingHit ? CollisionDebugDrawing::BlockColor : CollisionDebugDrawing::TouchColor;
195     Вызывает DrawDebugDirectionalArrow(InWorld, Pos, Overlap.Component->GetComponentLocation(), 5.f, OverlapColor, false, Lifetime)
```

<a id="sym-1319357"></a>

## DrawGeomOverlaps

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 202 · function

```
void DrawGeomOverlaps(const UWorld * InWorld,const Chaos::FImplicitObject & Geom,const FTransform & GeomPose,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

AST · строки 202–221

```
204 Объявляет — using namespace Chaos;
205 Объявляет — FVector Pos = GeomPose.GetLocation();
206 Объявляет — FQuat Rot = GeomPose.GetRotation();
208 Если (const auto Box = Geom.template GetObject<TBox<FReal,3>>())
210   Вызывает DrawBoxOverlap(InWorld, Pos, Box->Extents() * 0.5f, Rot, Overlaps, Lifetime)
212 Иначе
212   Если (const auto Sphere = Geom.template GetObject<Chaos::FSphere>())
214     Вызывает DrawSphereOverlap(InWorld, Pos, Sphere->GetRadiusf(), Overlaps, Lifetime)
216   Иначе
216     Если (const auto Capsule = Geom.template GetObject<FCapsule>())
219       Вызывает DrawCapsuleOverlap(InWorld, Pos, Capsule->GetHeightf() * 0.5f + Capsule->GetRadiusf(), Capsule->GetRadiusf(), Rot, Overlaps, Lifetime)
```

<a id="sym-1319358"></a>

## DrawGeomSweeps

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.cpp, строка 223 · function

```
void DrawGeomSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,const Chaos::FImplicitObject & Geom,const FQuat & Rotation,const TArray<FHitResult> & Hits,float Lifetime)
```

AST · строки 223–239

```
225 Объявляет — using namespace Chaos;
226 Если (const auto Box = Geom.template GetObject<TBox<FReal, 3>>())
228   Вызывает DrawBoxSweeps(InWorld, Start, End, Box->Extents() * 0.5f, Rotation, Hits, Lifetime)
230 Иначе
230   Если (const Chaos::FSphere* Sphere = Geom.template GetObject<Chaos::FSphere>())
232     Вызывает DrawSphereSweeps(InWorld, Start, End, Sphere->GetRadiusf(), Hits, Lifetime)
234   Иначе
234     Если (const auto Capsule = Geom.template GetObject<FCapsule>())
237       Вызывает DrawCapsuleSweeps(InWorld, Start, End, Capsule->GetHeightf() * 0.5f + Capsule->GetRadiusf(), Capsule->GetRadiusf(), Rotation, Hits, Lifetime)
```

<a id="sym-1319359"></a>

## DrawGeomOverlaps

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.h, строка 18 · prototype

```
void DrawGeomOverlaps(const UWorld * InWorld,const Chaos::FImplicitObject & Geom,const FTransform & GeomPose,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319357)

<a id="sym-1319360"></a>

## DrawGeomSweeps

Source/Runtime/Engine/Private/Collision/CollisionDebugDrawing.h, строка 19 · prototype

```
void DrawGeomSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,const Chaos::FImplicitObject & Geom,const FQuat & Rotation,const TArray<FHitResult> & Hits,float Lifetime)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319358)

<a id="sym-1319361"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCollisionProfile,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1319362"></a>

## FCollisionResponseTemplate::FCollisionResponseTemplate

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 20 · function

```
FCollisionResponseTemplate::FCollisionResponseTemplate()
```

AST · строки 20–29

```
21 Инициализирует — : CollisionEnabled(ECollisionEnabled::NoCollision) , ObjectType(ECollisionChannel::ECC_WorldStatic) , bCanModify(true) , ResponseToChannels() #if WITH_EDITORONLY_DATA , HelpMessage(TEXT("Needs description"))
28 Пустое тело функции.
```

<a id="sym-1319363"></a>

## FCollisionResponseTemplate::IsEqual

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 31 · function

```
bool FCollisionResponseTemplate::IsEqual(const TEnumAsByte<ECollisionEnabled::Type> InCollisionEnabled,const TEnumAsByte<enum ECollisionChannel> InObjectType,const struct FCollisionResponseContainer & InResponseToChannels)
```

AST · строки 31–37

```
35 Возвращает (CollisionEnabled == InCollisionEnabled && ObjectType == InObjectType && FMemory::Memcmp(&InResponseToChannels, &ResponseToChannels, sizeof(FCollisionResponseContainer))== 0)
```

<a id="sym-1319364"></a>

## UCollisionProfile::UCollisionProfile

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 51 · function

```
UCollisionProfile::UCollisionProfile(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–55

```
52 Инициализирует — : Super(ObjectInitializer)
54 Записывает в SectionName значение TEXT("Collision")
```

<a id="sym-1319365"></a>

## UCollisionProfile::Get

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 57 · function

```
UCollisionProfile * UCollisionProfile::Get()
```

AST · строки 57–70

```
59 Объявляет — static bool bInitialized = false;
61 Объявляет — UCollisionProfile* CollisionProfile = GetMutableDefault<UCollisionProfile>();
63 Если (!bInitialized)
65   Вызывает CollisionProfile->LoadProfileConfig()
66   Записывает в bInitialized значение true
69 Возвращает CollisionProfile
```

<a id="sym-1319366"></a>

## UCollisionProfile::PostReloadConfig

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 72 · function

```
void UCollisionProfile::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 72–78

```
74 Если (HasAnyFlags(RF_ClassDefaultObject))
76   Вызывает LoadProfileConfig()
```

<a id="sym-1319367"></a>

## UCollisionProfile::GetProfileNames

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 80 · function

```
void UCollisionProfile::GetProfileNames(TArray<TSharedPtr<FName>> & OutNameList)
```

AST · строки 80–96

```
82 Объявляет — const UCollisionProfile* CollisionProfile = UCollisionProfile::Get();
83 Вызывает check(CollisionProfile)
85 Объявляет — int32 NumProfiles = CollisionProfile->GetNumOfProfiles();
87 Вызывает OutNameList.Empty(NumProfiles)
89 Цикл — for (int32 ProfileId = 0; ProfileId < NumProfiles; ++ProfileId)
91   Объявляет — const FCollisionResponseTemplate* ProfileTemplate = CollisionProfile->GetProfileByIndex(ProfileId);
92   Вызывает check(ProfileTemplate)
94   Вызывает OutNameList.Add(MakeShareable(new FName(ProfileTemplate->Name)))
```

<a id="sym-1319368"></a>

## UCollisionProfile::GetChannelAndResponseParams

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 98 · function

```
bool UCollisionProfile::GetChannelAndResponseParams(FName ProfileName,ECollisionChannel & CollisionChannel,FCollisionResponseParams & ResponseParams)
```

AST · строки 98–122

```
100 Объявляет — const UCollisionProfile* CollisionProfile = UCollisionProfile::Get();
101 Вызывает check(CollisionProfile)
103 Объявляет — FCollisionResponseTemplate Template;
105 Если (CollisionProfile->GetProfileTemplate(ProfileName, Template))
107   Записывает в CollisionChannel значение Template.ObjectType
108   Записывает в ResponseParams значение FCollisionResponseParams(Template.ResponseToChannels)
109   Возвращает true
113 Объявляет — const FName* RedirectName = CollisionProfile->LookForProfileRedirect(ProfileName);
114 Если (RedirectName && CollisionProfile->GetProfileTemplate(*RedirectName, Template))
116   Записывает в CollisionChannel значение Template.ObjectType
117   Записывает в ResponseParams значение FCollisionResponseParams(Template.ResponseToChannels)
118   Возвращает true
121 Возвращает false
```

<a id="sym-1319369"></a>

## UCollisionProfile::GetProfileTemplate

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 124 · function

```
bool UCollisionProfile::GetProfileTemplate(FName ProfileName,struct FCollisionResponseTemplate & ProfileData) const
```

AST · строки 124–133

```
127 Если ( ProfileName != NAME_None )
129   Возвращает FindProfileData(Profiles, ProfileName, ProfileData)
132 Возвращает false
```

<a id="sym-1319370"></a>

## UCollisionProfile::CheckRedirect

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 135 · function

```
bool UCollisionProfile::CheckRedirect(FName ProfileName,FBodyInstance & BodyInstance,struct FCollisionResponseTemplate & Template) const
```

AST · строки 135–160

```
138 Если ( FBodyInstance::IsValidCollisionProfileName(ProfileName) )
140   Объявляет — const FName* NewName = ProfileRedirectsMap.Find(ProfileName);
141   Если ( NewName )
146     Записывает в BodyInstance.CollisionProfileName значение *NewName
149     Если ( *NewName != NAME_None )
151       Объявляет — const bool bSuccessfullyFoundProfileData = FindProfileData(Profiles, *NewName, Template);
152       Вызывает check(bSuccessfullyFoundProfileData)
155     Возвращает true
159 Возвращает false
```

<a id="sym-1319371"></a>

## UCollisionProfile::LookForProfileRedirect

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 162 · function

```
const FName * UCollisionProfile::LookForProfileRedirect(FName ProfileName) const
```

Возвращает результат ProfileRedirectsMap.Find с аргументами ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает ProfileRedirectsMap.Find(ProfileName)
```

<a id="sym-1319372"></a>

## UCollisionProfile::FindProfileData

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 167 · function

```
bool UCollisionProfile::FindProfileData(const TArray<FCollisionResponseTemplate> & ProfileList,FName ProfileName,struct FCollisionResponseTemplate & ProfileData) const
```

AST · строки 167–182

```
169 Если ( ProfileName != NAME_None )
171   Цикл — for ( auto Iter = ProfileList.CreateConstIterator(); Iter; ++Iter )
173     Если ( (*Iter).Name == ProfileName )
175       Записывает в ProfileData значение (*Iter)
176       Возвращает true
181 Возвращает false
```

<a id="sym-1319373"></a>

## UCollisionProfile::ReadConfig

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 184 · function

```
bool UCollisionProfile::ReadConfig(FName ProfileName,FBodyInstance & BodyInstance) const
```

AST · строки 184–205

```
186 Объявляет — FCollisionResponseTemplate Template;
190 Если ( CheckRedirect(ProfileName, BodyInstance, Template) || GetProfileTemplate(ProfileName, Template) )
197   Записывает в BodyInstance.CollisionEnabled значение Template.CollisionEnabled
198   Записывает в BodyInstance.ObjectType значение Template.ObjectType
199   Вызывает BodyInstance.CollisionResponses.SetCollisionResponseContainer(Template.ResponseToChannels)
200   Вызывает BodyInstance.UpdatePhysicsFilterData()
201   Возвращает true
204 Возвращает false
```

<a id="sym-1319374"></a>

## UCollisionProfile::GetProfileByIndex

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 207 · function

```
const FCollisionResponseTemplate * UCollisionProfile::GetProfileByIndex(int32 Index) const
```

AST · строки 207–215

```
209 Если (Profiles.IsValidIndex(Index))
211   Возвращает &Profiles[Index]
214 Возвращает NULL
```

<a id="sym-1319375"></a>

## UCollisionProfile::AddChannelRedirect

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 218 · function

```
void UCollisionProfile::AddChannelRedirect(FName OldName,FName NewName)
```

AST · строки 218–242

```
220 Если (OldName != NewName)
222   Объявляет — FName& NewValue = CollisionChannelRedirectsMap.FindOrAdd(OldName);
223   Записывает в NewValue значение NewName
225   Вызывает CollisionChannelRedirects.Empty()
228   Объявляет — TArray<FString> KeyValues;
229   Цикл — for(auto Iter=CollisionChannelRedirectsMap.CreateConstIterator(); Iter; ++Iter)
231     Объявляет — const FName &Key = Iter.Key();
232     Объявляет — const FName &Value = Iter.Value();
233     Вызывает CollisionChannelRedirects.Add(FRedirector(Key, Value))
237   Цикл — for(auto Iter=Profiles.CreateIterator(); Iter; ++Iter)
239     Вызывает SaveCustomResponses(*Iter)
```

<a id="sym-1319376"></a>

## UCollisionProfile::AddProfileRedirect

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 244 · function

```
void UCollisionProfile::AddProfileRedirect(FName OldName,FName NewName)
```

AST · строки 244–261

```
246 Если (OldName != NewName)
248   Записывает в ProfileRedirectsMap.FindOrAdd(OldName) значение NewName
250   Вызывает ProfileRedirects.Empty()
253   Объявляет — TArray<FString> KeyValues;
254   Цикл — for(auto Iter=ProfileRedirectsMap.CreateConstIterator(); Iter; ++Iter)
256     Объявляет — const FName &Key = Iter.Key();
257     Объявляет — const FName &Value = Iter.Value();
258     Вызывает ProfileRedirects.Add(FRedirector(Key, Value))
```

<a id="sym-1319377"></a>

## UCollisionProfile::LoadProfileConfig

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 263 · function

```
void UCollisionProfile::LoadProfileConfig(bool bForceInit)
```

AST · строки 263–605

```
274 Объявляет — const FConfigSection* Configs = GConfig->GetSection( TEXT("/Script/Engine.CollisionProfile"), false, GEngineIni );
276 Вызывает OnLoadProfileConfig.Broadcast(this)
279 Цикл — for (auto Iter=Profiles.CreateConstIterator(); Iter; ++Iter)
282   Если (Iter->Name == CustomCollisionProfileName)
284     Вызывает UE_LOGF(LogCollisionProfile, Error, "Profiles contain invalid name : %ls is reserved for internal use", *CustomCollisionProfileName.ToString())
285     Вызывает Profiles.RemoveAt(Iter.GetIndex())
292 Объявляет — FString EngineTraceChannel = "EngineTraceChannel";
293 Объявляет — FString GameTraceChannel = "GameTraceChannel";
296 Объявляет — UEnum* Enum = StaticEnum<ECollisionChannel>();
298 Вызывает check (Enum)
299 Объявляет — UStruct* Struct = FCollisionResponseContainer::StaticStruct();
300 Вызывает check (Struct)
301 Объявляет — static const FString DisplayNameKey = "DisplayName";
302 Объявляет — static const FString ScriptNameKey = "ScriptName";
303 Объявляет — static const FString TraceType = "TraceQuery";
304 Объявляет — static const FString TraceValue = "1";
305 Объявляет — static const FString HiddenMeta = "Hidden";
308 Объявляет — int32 NumEnum = Enum->NumEnums();
309 Вызывает ChannelDisplayNames.Empty(NumEnum)
310 Вызывает ChannelDisplayNames.AddZeroed(NumEnum)
311 Вызывает TraceTypeMapping.Empty()
312 Вызывает ObjectTypeMapping.Empty()
315 Объявляет — static const FString Prefix = "ECC_";
317 Объявляет — auto DisplayNameToScriptName = [](const FString& DisplayName, FStringView DeprecatedScriptName = FStringView()) { FString ScriptName = DisplayName; ScriptName.RemoveSpacesInline(); if (!ScriptName.StartsWith(Prefix)) { ScriptName.InsertAt(0, Prefix); } if (!DeprecatedScriptName.IsEmpty()) { ScriptName += TEXT(';'); ScriptName += DeprecatedScriptName; } return ScriptName; };
335 Объявляет — UEnum* ObjectTypeEnum = StaticEnum<EObjectTypeQuery>();
336 Объявляет — UEnum* TraceTypeEnum = StaticEnum<ETraceTypeQuery>();
337 Вызывает check (ObjectTypeEnum && TraceTypeEnum)
339 Цикл — for ( int32 EnumIndex=0; EnumIndex<NumEnum; ++EnumIndex )
341   Объявляет — FString EnumName = Enum->GetNameStringByIndex(EnumIndex);
342   Вызывает EnumName.RightChopInline(Prefix.Len(), EAllowShrinking::No)
343   Объявляет — FName DisplayName = FName(*EnumName);
345   Если ( IS_VALID_COLLISIONCHANNEL(EnumIndex) )
349     Объявляет — FField* Field = FindFProperty<FField>(Struct, DisplayName);
351     Если (!Field)
354       Вызывает UE_LOGF(LogCollisionProfile, Error, "Variable (%ls) isn't found for Channel (%ls). \nPlease make sure you name matches between ECollisionChannel and FCollisionResponseContainer.", *DisplayName.ToString(), *EnumName)
357     Ветка препроцессора — #if WITH_EDITOR
359       Вызывает Enum->RemoveMetaData(*DisplayNameKey, EnumIndex)
360       Вызывает Enum->RemoveMetaData(*ScriptNameKey, EnumIndex)
361       Если (Enum->HasMetaData(*HiddenMeta, EnumIndex) == false)
363         Вызывает Enum->SetMetaData(*HiddenMeta, NULL, EnumIndex)
367   Иначе
370     Объявляет — ECollisionChannel CollisionChannel = (ECollisionChannel)EnumIndex;
373     Если ((CollisionChannel == ECC_Visibility) || (CollisionChannel == ECC_Camera))
376       Вызывает FCollisionQueryFlag::Get().RemoveFromAllObjectsQueryFlag(CollisionChannel)
377       Вызывает TraceTypeMapping.Add(CollisionChannel)
379     Иначе
379       Если ( CollisionChannel < ECC_OverlapAll_Deprecated )
381         Вызывает ObjectTypeMapping.Add(CollisionChannel)
385   Записывает в ChannelDisplayNames[EnumIndex] значение DisplayName
390 Вызывает FCollisionResponseContainer::DefaultResponseContainer.SetAllChannels(ECR_Block)
391 Вызывает FCollisionResponseContainer::DefaultResponseContainer.SetResponse( COLLISION_GIZMO, ECR_Ignore )
398 Вызывает DefaultChannelResponses.Sort([](const FCustomChannelSetup& Rhs, const FCustomChannelSetup& Lhs)->bool { return (Rhs.Channel < Lhs.Channel); } )
404 Цикл — for (int32 ChannelResponseIndex = 0; ChannelResponseIndex < DefaultChannelResponses.Num(); ++ChannelResponseIndex)
406   Объявляет — const FCustomChannelSetup& CustomChannel = DefaultChannelResponses[ChannelResponseIndex];
407   Объявляет — int32 EnumIndex = CustomChannel.Channel;
409   Если ( IS_VALID_COLLISIONCHANNEL(EnumIndex) )
411     Если ( CustomChannel.Name != NAME_None )
415       Объявляет — FString VariableName = ChannelDisplayNames[EnumIndex].ToString();
416       Объявляет — FString DisplayValue = CustomChannel.Name.ToString();
418       Если (TraceTypeMapping.Contains(EnumIndex) || ObjectTypeMapping.Contains(EnumIndex))
420         Вызывает UE_LOGF(LogCollisionProfile, Warning, "Cannot map multiple responses to the same collision channel (%d); ignoring '%ls' ", EnumIndex, *DisplayValue)
421         Вызывает DefaultChannelResponses.RemoveAt(ChannelResponseIndex)
423         Операция — --ChannelResponseIndex
424         Переходит к следующей итерации — continue;
428       Записывает в ChannelDisplayNames[EnumIndex] значение FName(*DisplayValue)
430       Ветка препроцессора — #if WITH_EDITOR
432         Объявляет — FString ScriptValue = DisplayNameToScriptName(DisplayValue);
435         Вызывает Enum->SetMetaData(*DisplayNameKey, *DisplayValue, EnumIndex)
436         Вызывает Enum->SetMetaData(*ScriptNameKey, *ScriptValue, EnumIndex)
438         Вызывает Enum->RemoveMetaData(*HiddenMeta, EnumIndex)
441       Если (CustomChannel.bTraceType)
443         Ветка препроцессора — #if WITH_EDITOR
445           Вызывает Enum->SetMetaData(*TraceType, *TraceValue, EnumIndex)
448         Вызывает FCollisionQueryFlag::Get().RemoveFromAllObjectsQueryFlag(CustomChannel.Channel)
449         Вызывает TraceTypeMapping.Add(CustomChannel.Channel)
452       Иначе
454         Ветка препроцессора — #if WITH_EDITOR
456           Вызывает Enum->RemoveMetaData(*TraceType, EnumIndex)
458         Вызывает ObjectTypeMapping.Add(CustomChannel.Channel)
460         Если (CustomChannel.bStaticObject)
463           Вызывает FCollisionQueryFlag::Get().AddToAllStaticObjectsQueryFlag(CustomChannel.Channel)
466       Ветка препроцессора — #if WITH_EDITOR
468         Объявляет — FField* Field = FindFProperty<FField>(Struct, FName(*VariableName));
470         Вызывает check (Field)
471         Вызывает Field->SetMetaData(*DisplayNameKey, *DisplayValue)
472         Вызывает Field->SetMetaData(*ScriptNameKey, *ScriptValue)
475     Иначе
478       Вызывает UE_LOGF(LogCollisionProfile, Warning, "Name can't be empty for Channel (%d) ", EnumIndex )
482     Вызывает FCollisionResponseContainer::DefaultResponseContainer.SetResponse((ECollisionChannel) EnumIndex, CustomChannel.DefaultResponse)
484   Иначе
487     Вызывает UE_LOGF(LogCollisionProfile, Warning, "Default Setup doesn't allow for predefined engine channels (%d) ", EnumIndex)
491 Ветка препроцессора — #if WITH_EDITOR
494   Объявляет — int32 ObjectTypeMappingCount = 0;
495   Объявляет — int32 TraceTypeMappingCount = 0;
498   Цикл — for ( int32 EnumIndex=0; EnumIndex<NumEnum; ++EnumIndex )
501     Объявляет — const FString& Hidden = Enum->GetMetaData(*HiddenMeta, EnumIndex);
502     Если ( Hidden.IsEmpty() )
504       Объявляет — const FString& DisplayName = Enum->GetMetaData(*DisplayNameKey, EnumIndex);
505       Объявляет — const FString& ScriptName = Enum->GetMetaData(*ScriptNameKey, EnumIndex);
506       Если ( !DisplayName.IsEmpty() )
509         Если (Enum->GetMetaData(*TraceType, EnumIndex) == TraceValue)
511           Объявляет — int32 TraceTypeIndex = TraceTypeMapping.Find((ECollisionChannel)EnumIndex);
512           Если (ensure(TraceTypeIndex != INDEX_NONE))
514             Вызывает TraceTypeEnum->RemoveMetaData(*HiddenMeta, TraceTypeIndex)
515             Вызывает TraceTypeEnum->SetMetaData(*DisplayNameKey, *DisplayName, TraceTypeIndex)
516             Вызывает TraceTypeEnum->SetMetaData(*ScriptNameKey, ScriptName.IsEmpty() ? *DisplayNameToScriptName(DisplayName, TraceTypeEnum->GetNameStringByIndex(TraceTypeIndex)) : *ScriptName, TraceTypeIndex)
517             Операция — ++TraceTypeMappingCount
520         Иначе
522           Объявляет — int32 ObjectTypeIndex = ObjectTypeMapping.Find((ECollisionChannel)EnumIndex);
523           Если (ensure(ObjectTypeIndex != INDEX_NONE))
525             Вызывает ObjectTypeEnum->RemoveMetaData(*HiddenMeta, ObjectTypeIndex)
526             Вызывает ObjectTypeEnum->SetMetaData(*DisplayNameKey, *DisplayName, ObjectTypeIndex)
527             Вызывает ObjectTypeEnum->SetMetaData(*ScriptNameKey, ScriptName.IsEmpty() ? *DisplayNameToScriptName(DisplayName, ObjectTypeEnum->GetNameStringByIndex(ObjectTypeIndex)) : *ScriptName, ObjectTypeIndex)
528             Операция — ++ObjectTypeMappingCount
536   Вызывает check (TraceTypeMapping.Num() == TraceTypeMappingCount)
537   Вызывает check (ObjectTypeMapping.Num() == ObjectTypeMappingCount)
541 Вызывает CollisionChannelRedirectsMap.Empty()
543 Цикл — for(auto Iter = CollisionChannelRedirects.CreateConstIterator(); Iter; ++Iter)
545   Объявляет — FName OldName = Iter->OldName;
546   Объявляет — FName NewName = Iter->NewName;
549   Если (OldName!= NAME_None && NewName != NAME_None)
552     Вызывает CollisionChannelRedirectsMap.Add(OldName, NewName)
554   Иначе
557     Вызывает UE_LOGF(LogCollisionProfile, Warning, "CollisionChannel Redirects : Name Can't be none (%ls: %ls)", *OldName.ToString(), *NewName.ToString())
564 Вызывает FillProfileData(Profiles, Enum, EditProfiles)
567 Вызывает ProfileRedirectsMap.Empty()
570 Цикл — for(auto Iter = ProfileRedirects.CreateConstIterator(); Iter; ++Iter)
572   Объявляет — FName OldName = Iter->OldName;
573   Объявляет — FName NewName = Iter->NewName;
576   Если (OldName!= NAME_None && NewName != NAME_None)
578     Объявляет — FCollisionResponseTemplate Template;
581     Если (FindProfileData(Profiles, NewName, Template))
584       Вызывает ProfileRedirectsMap.Add(OldName, NewName)
586     Иначе
589       Вызывает UE_LOGF(LogCollisionProfile, Warning, "ProfileRedirect (%ls : %ls) - New Name (\'%ls\') isn't found ", *OldName.ToString(), *NewName.ToString(), *NewName.ToString())
595 Ветка препроцессора — #if WITH_EDITOR
596   Если (bForceInit)
599     Цикл — for(TObjectIterator<UPrimitiveComponent> PrimIt; PrimIt; ++PrimIt)
601       Вызывает PrimIt->UpdateCollisionProfile()
```

<a id="sym-1319378"></a>

## UCollisionProfile::LoadProfileConfig::__anon7e5a0e900102

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 319 · function

```
UCollisionProfile::LoadProfileConfig::__anon7e5a0e900102(const FString& DisplayName, FStringView DeprecatedScriptName = FStringView())
```

Лямбда AST · строки 319–332

```
318 Захват лямбды — []
320 Объявляет — FString ScriptName = DisplayName;
321 Вызывает ScriptName.RemoveSpacesInline()
322 Если (!ScriptName.StartsWith(Prefix))
324   Вызывает ScriptName.InsertAt(0, Prefix)
326 Если (!DeprecatedScriptName.IsEmpty())
328   Обновляет ScriptName операцией += с TEXT(';')
329   Обновляет ScriptName операцией += с DeprecatedScriptName
331 Возвращает ScriptName
```

<a id="sym-1319379"></a>

## UCollisionProfile::LoadProfileConfig::__anon7e5a0e900202

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 399 · function

```
bool UCollisionProfile::LoadProfileConfig::__anon7e5a0e900202(const FCustomChannelSetup& Rhs, const FCustomChannelSetup& Lhs)
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — []
400 Возвращает (Rhs.Channel < Lhs.Channel)
```

<a id="sym-1319380"></a>

## UCollisionProfile::FillProfileData

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 607 · function

```
void UCollisionProfile::FillProfileData(TArray<FCollisionResponseTemplate> & ProfileList,const UEnum * CollisionChannelEnum,TArray<FCustomProfile> & EditProfileList)
```

AST · строки 607–692

```
611 Объявляет — int32 NumProfile = ProfileList.Num();
612 Цикл — for ( int32 PriIndex=NumProfile-1; PriIndex>=0 ; --PriIndex )
614   Объявляет — FCollisionResponseTemplate& Template = ProfileList[PriIndex];
616   Цикл — for ( int32 SubIndex=PriIndex-1; SubIndex>=0; --SubIndex )
618     Объявляет — FCollisionResponseTemplate& SubTemplate = ProfileList[SubIndex];
620     Если (Template.Name != NAME_None && Template.Name == SubTemplate.Name)
623       Вызывает ProfileList.RemoveAt(SubIndex)
626       Операция — --PriIndex
627       Операция — --SubIndex
637 Цикл — for (int32 ProfileIndex = 0; ProfileIndex<ProfileList.Num(); ++ProfileIndex)
639   Объявляет — FCollisionResponseTemplate& Template = ProfileList[ProfileIndex];
641   Если (Template.ObjectTypeName!=NAME_None)
644     Объявляет — int32 EnumIndex = ReturnContainerIndexFromChannelName(Template.ObjectTypeName);
645     Если (EnumIndex != INDEX_NONE)
648       Объявляет — ECollisionChannel ObjectTypeEnum = (ECollisionChannel)EnumIndex;
649       Объявляет — EObjectTypeQuery ObjectTypeQuery = ConvertToObjectType(ObjectTypeEnum);
650       Если (ObjectTypeQuery != ObjectTypeQuery_MAX)
652         Записывает в Template.ObjectType значение ObjectTypeEnum
654       Иначе
656         Вызывает UE_LOGF(LogCollisionProfile, Warning, "Profile (%ls) ObjectTypeName (%ls) is Trace Type. You can set Object Type Channel to Object Type.", *Template.Name.ToString(), *Template.ObjectTypeName.ToString())
659         Вызывает ProfileList.RemoveAt(ProfileIndex)
660         Операция — --ProfileIndex
661         Переходит к следующей итерации — continue;
664     Иначе
666       Вызывает UE_LOGF(LogCollisionProfile, Warning, "Profile (%ls) ObjectTypeName (%ls) is invalid. ", *Template.Name.ToString(), *Template.ObjectTypeName.ToString())
669       Вызывает ProfileList.RemoveAt(ProfileIndex)
670       Операция — --ProfileIndex
671       Переходит к следующей итерации — continue;
676   Записывает в Template.ResponseToChannels значение FCollisionResponseContainer::DefaultResponseContainer
678   Вызывает LoadCustomResponses(Template, CollisionChannelEnum, Template.CustomResponses)
683   Цикл — for (auto CustomIter = EditProfileList.CreateIterator(); CustomIter; ++CustomIter)
685     Если ( (*CustomIter).Name == Template.Name )
687       Вызывает LoadCustomResponses(Template, CollisionChannelEnum, (*CustomIter).CustomResponses)
688       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1319381"></a>

## UCollisionProfile::LoadCustomResponses

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 694 · function

```
int32 UCollisionProfile::LoadCustomResponses(FCollisionResponseTemplate & Template,const UEnum * CollisionChannelEnum,TArray<FResponseChannel> & CustomResponses) const
```

AST · строки 694–721

```
696 Объявляет — int32 NumOfItemsCustomized=0;
699 Цикл — for (auto ChannelIter = CustomResponses.CreateIterator(); ChannelIter; ++ChannelIter)
701   Объявляет — FResponseChannel& Custom = *ChannelIter;
702   Объявляет — bool bValueFound=false;
704   Объявляет — int32 EnumIndex = ReturnContainerIndexFromChannelName(Custom.Channel);
705   Если (EnumIndex != INDEX_NONE)
708     Записывает в Template.ResponseToChannels.EnumArray[EnumIndex] значение Custom.Response
709     Записывает в bValueFound значение true
710     Операция — ++NumOfItemsCustomized
712   Иначе
715     Вызывает UE_LOGF(LogCollisionProfile, Warning, "Profile (%ls) - Custom Channel Name = \'%ls\' hasn't been found", *Template.Name.ToString(), *Custom.Channel.ToString())
720 Возвращает (NumOfItemsCustomized == CustomResponses.Num())
```

<a id="sym-1319382"></a>

## UCollisionProfile::SaveCustomResponses

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 723 · function

```
void UCollisionProfile::SaveCustomResponses(FCollisionResponseTemplate & Template) const
```

AST · строки 723–742

```
725 Объявляет — const FCollisionResponseContainer& DefaultContainer = FCollisionResponseContainer::GetDefaultResponseContainer();
727 Вызывает Template.CustomResponses.Empty()
728 Цикл — for(int32 Index=0; Index<MaxNumCollisionChannels; ++Index)
731   Если (Template.ResponseToChannels.EnumArray[Index] != DefaultContainer.EnumArray[Index])
733     Объявляет — const FName ChannelDisplayName = ChannelDisplayNames[Index];
735     Если ((Index < ECollisionChannel::ECC_EngineTraceChannel1) || (DefaultChannelResponses.FindByPredicate([ChannelDisplayName](const FCustomChannelSetup& ChannelSetup) { return ChannelSetup.Name == ChannelDisplayName; }) != nullptr))
738       Вызывает Template.CustomResponses.Add(FResponseChannel(ChannelDisplayName, (ECollisionResponse)(Template.ResponseToChannels.EnumArray[Index])))
```

<a id="sym-1319383"></a>

## UCollisionProfile::SaveCustomResponses::__anon7e5a0e900302

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 736 · function

```
UCollisionProfile::SaveCustomResponses::__anon7e5a0e900302(const FCustomChannelSetup& ChannelSetup)
```

Лямбда AST · строки 736–736

```
736 Захват лямбды — [ChannelDisplayName]
736 Возвращает ChannelSetup.Name == ChannelDisplayName
```

<a id="sym-1319384"></a>

## UCollisionProfile::ReturnContainerIndexFromChannelName

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 744 · function

```
int32 UCollisionProfile::ReturnContainerIndexFromChannelName(FName & DisplayName) const
```

AST · строки 744–764

```
751 Объявляет — int32 NameIndex = ChannelDisplayNames.Find(DisplayName);
752 Если (NameIndex == INDEX_NONE)
755   Объявляет — const FName* NewName = CollisionChannelRedirectsMap.Find(DisplayName);
756   Если (NewName)
758     Записывает в DisplayName значение *NewName
759     Возвращает ChannelDisplayNames.Find(*NewName)
763 Возвращает NameIndex
```

<a id="sym-1319385"></a>

## UCollisionProfile::ReturnChannelNameFromContainerIndex

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 766 · function

```
FName UCollisionProfile::ReturnChannelNameFromContainerIndex(int32 ContainerIndex) const
```

AST · строки 766–774

```
768 Если (ChannelDisplayNames.IsValidIndex(ContainerIndex))
770   Возвращает ChannelDisplayNames[ContainerIndex]
773 Возвращает NAME_None
```

<a id="sym-1319386"></a>

## UCollisionProfile::ConvertToCollisionChannel

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 776 · function

```
ECollisionChannel UCollisionProfile::ConvertToCollisionChannel(bool TraceType,int32 Index) const
```

AST · строки 776–795

```
778 Если (TraceType)
780   Если ( TraceTypeMapping.IsValidIndex(Index) )
782     Возвращает TraceTypeMapping[Index]
785 Иначе
787   Если ( ObjectTypeMapping.IsValidIndex(Index) )
789     Возвращает ObjectTypeMapping[Index]
794 Возвращает ECC_MAX
```

<a id="sym-1319387"></a>

## UCollisionProfile::ConvertToObjectType

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 797 · function

```
EObjectTypeQuery UCollisionProfile::ConvertToObjectType(ECollisionChannel CollisionChannel) const
```

AST · строки 797–814

```
799 Если (CollisionChannel < ECC_MAX)
801   Объявляет — int32 ObjectTypeIndex = 0;
802   Перебор — for(const auto& MappedCollisionChannel : ObjectTypeMapping)
804     Если (MappedCollisionChannel == CollisionChannel)
806       Возвращает (EObjectTypeQuery)ObjectTypeIndex
809     Операция — ObjectTypeIndex++
813 Возвращает ObjectTypeQuery_MAX
```

<a id="sym-1319388"></a>

## UCollisionProfile::ConvertToTraceType

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 816 · function

```
ETraceTypeQuery UCollisionProfile::ConvertToTraceType(ECollisionChannel CollisionChannel) const
```

AST · строки 816–833

```
818 Если (CollisionChannel < ECC_MAX)
820   Объявляет — int32 TraceTypeIndex = 0;
821   Перебор — for(const auto& MappedCollisionChannel : TraceTypeMapping)
823     Если (MappedCollisionChannel == CollisionChannel)
825       Возвращает (ETraceTypeQuery)TraceTypeIndex
828     Операция — TraceTypeIndex++
832 Возвращает TraceTypeQuery_MAX
```

<a id="sym-1319389"></a>

## UCollisionProfile::PostEditChangeProperty

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 836 · function

```
void UCollisionProfile::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 836–841

```
838 Вызывает LoadProfileConfig(false)
840 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1319390"></a>

## FCollisionProfilePrivateAccessor::AddProfileTemplate

Source/Runtime/Engine/Private/Collision/CollisionProfile.cpp, строка 844 · function

```
bool FCollisionProfilePrivateAccessor::AddProfileTemplate(FCollisionResponseTemplate & NewProfileData)
```

AST · строки 844–860

```
846 Объявляет — UCollisionProfile* CollisionProfile = UCollisionProfile::Get();
847 Объявляет — FCollisionResponseTemplate ProfileData;
848 Если (!CollisionProfile->GetProfileTemplate(NewProfileData.Name, ProfileData))
850   Вызывает CollisionProfile->SaveCustomResponses(NewProfileData)
851   Вызывает CollisionProfile->Profiles.Add(NewProfileData)
852   Если (CollisionProfile->GetProfileTemplate(NewProfileData.Name, ProfileData))
854     Вызывает CollisionProfile->LoadProfileConfig(true)
855     Вызывает CollisionProfile->TryUpdateDefaultConfigFile()
856     Возвращает true
859 Возвращает false
```

<a id="sym-1319391"></a>

## SelectMinScale

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 60 · function

```
float SelectMinScale(FVector3f Scale)
```

AST · строки 60–79

```
62 Объявляет — float Min = Scale.X, AbsMin = FPlatformMath::Abs(Scale.X);
64 Объявляет — float CompareAbsMin = FPlatformMath::Abs(Scale.Y);
65 Если ( CompareAbsMin < AbsMin )
67   Записывает в AbsMin значение CompareAbsMin
68   Записывает в Min значение Scale.Y
71 Записывает в CompareAbsMin значение FPlatformMath::Abs(Scale.Z)
72 Если ( CompareAbsMin < AbsMin )
74   Записывает в AbsMin значение CompareAbsMin
75   Записывает в Min значение Scale.Z
78 Возвращает Min
```

<a id="sym-1319392"></a>

## FKAggregateGeom::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 81 · function

```
FBox FKAggregateGeom::CalcAABB(const FTransform & Transform) const
```

AST · строки 81–142

```
83 Объявляет — const FVector3f Scale3D = (FVector3f)Transform.GetScale3D();
84 Объявляет — FTransform BoneTM = Transform;
85 Вызывает BoneTM.RemoveScaling()
87 Объявляет — FBox Box(ForceInit);
92 Объявляет — const float ScaleFactor = SelectMinScale(Scale3D);
94 Цикл — for(int32 i=0; i<SphereElems.Num(); i++)
96   Обновляет Box операцией += с SphereElems[i].CalcAABB(BoneTM, ScaleFactor)
99 Цикл — for(int32 i=0; i<BoxElems.Num(); i++)
101   Обновляет Box операцией += с BoxElems[i].CalcAABB(BoneTM, ScaleFactor)
104 Цикл — for(int32 i=0; i<SphylElems.Num(); i++)
106   Обновляет Box операцией += с SphylElems[i].CalcAABB(BoneTM, ScaleFactor)
110 Цикл — for(int32 i=0; i<ConvexElems.Num(); i++)
112   Обновляет Box операцией += с ConvexElems[i].CalcAABB(BoneTM, (FVector)Scale3D)
115 Цикл — for(int32 i=0; i<TaperedCapsuleElems.Num(); i++)
117   Обновляет Box операцией += с TaperedCapsuleElems[i].CalcAABB(BoneTM, ScaleFactor)
120 Цикл — for (int32 i = 0; i < LevelSetElems.Num(); i++)
122   Обновляет Box операцией += с LevelSetElems[i].CalcAABB(BoneTM, (FVector)Scale3D)
125 Цикл — for (int32 i = 0; i < SkinnedLevelSetElems.Num(); i++)
127   Обновляет Box операцией += с SkinnedLevelSetElems[i].CalcAABB(BoneTM, (FVector)Scale3D)
130 Цикл — for (int32 i = 0; i < MLLevelSetElems.Num(); i++)
132   Обновляет Box операцией += с MLLevelSetElems[i].CalcAABB(BoneTM, (FVector)Scale3D)
135 Цикл — for (int32 i = 0; i < SkinnedTriangleMeshElems.Num(); i++)
137   Обновляет Box операцией += с SkinnedTriangleMeshElems[i].CalcAABB(BoneTM, (FVector)Scale3D)
140 Возвращает Box
```

<a id="sym-1319393"></a>

## FKAggregateGeom::CalcBoxSphereBounds

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 151 · function

```
void FKAggregateGeom::CalcBoxSphereBounds(FBoxSphereBounds & Output,const FTransform & LocalToWorld) const
```

AST · строки 151–189

```
154 Объявляет — const FBox AABB = CalcAABB(LocalToWorld);
156 Если ((SphereElems.Num() == 0) && (SphylElems.Num() == 0) && (BoxElems.Num() == 0))
160   Объявляет — const FVector3f Origin = (FVector3f)AABB.GetCenter();
162   Объявляет — float RadiusSquared = 0.0f;
163   Цикл — for (int32 i = 0; i < ConvexElems.Num(); i++)
165     Объявляет — const FKConvexElem& Elem = ConvexElems[i];
166     Цикл — for (int32 j = 0; j < Elem.VertexData.Num(); ++j)
168       Объявляет — const FVector3f Point = (FVector3f)LocalToWorld.TransformPosition(Elem.VertexData[j]);
169       Записывает в RadiusSquared значение FMath::Max(RadiusSquared, (Point - Origin).SizeSquared())
174   Вызывает AABB.GetCenterAndExtents(Output.Origin, Output.BoxExtent)
175   Записывает в Output.SphereRadius значение FMath::Sqrt(RadiusSquared)
177 Иначе
177   Если ((SphereElems.Num() == 1) && (SphylElems.Num() == 0) && (BoxElems.Num() == 0) && (ConvexElems.Num() == 0))
181     Вызывает AABB.GetCenterAndExtents(Output.Origin, Output.BoxExtent)
182     Записывает в Output.SphereRadius значение Output.BoxExtent.X
184   Иначе
187     Записывает в Output значение FBoxSphereBounds(AABB)
```

<a id="sym-1319394"></a>

## AddVertexIfNotPresent

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 192 · function

```
int32 AddVertexIfNotPresent(TArray<FVector> & Vertices,const FVector & NewVertex)
```

AST · строки 192–214

```
194 Объявляет — bool bIsPresent = 0;
195 Объявляет — int32 Index = INDEX_NONE;
197 Цикл — for(int32 i = 0; i < Vertices.Num() && !bIsPresent; i++)
199   Объявляет — const float DiffSqr = (NewVertex - Vertices[i]).SizeSquared();
200   Если (DiffSqr < MIN_HULL_VERT_DISTANCE * MIN_HULL_VERT_DISTANCE)
202     Записывает в bIsPresent значение true
203     Записывает в Index значение i
207 Если (!bIsPresent)
209   Вызывает Vertices.Add(NewVertex)
210   Записывает в Index значение Vertices.Num() - 1
213 Возвращает Index
```

<a id="sym-1319395"></a>

## RemoveDuplicateVerts

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 216 · function

```
void RemoveDuplicateVerts(TArray<FVector> & InVerts)
```

AST · строки 216–225

```
218 Объявляет — TArray<FVector> BackupVerts = InVerts;
219 Вызывает InVerts.Empty()
221 Цикл — for(int32 i=0; i<BackupVerts.Num(); i++)
223   Вызывает AddVertexIfNotPresent(InVerts, BackupVerts[i])
```

<a id="sym-1319396"></a>

## DistanceToLine

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 228 · function

```
float DistanceToLine(const FVector3f & LineStart,const FVector3f & LineEnd,const FVector3f & Point)
```

AST · строки 228–235

```
230 Объявляет — const FVector3f StartToEnd = LineEnd - LineStart;
231 Объявляет — const FVector3f PointToStart = LineStart - Point;
233 Объявляет — const FVector3f Cross = StartToEnd ^ PointToStart;
234 Возвращает Cross.Size()/StartToEnd.Size()
```

<a id="sym-1319397"></a>

## EnsureHullIsValid

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 242 · function

```
bool EnsureHullIsValid(TArray<FVector> & InVerts)
```

AST · строки 242–324

```
244 Вызывает RemoveDuplicateVerts(InVerts)
246 Если (InVerts.Num() < 3)
248   Возвращает false
252 Объявляет — const FVector FirstVert = InVerts[0];
255 Объявляет — float FurthestDistSqr = 0.f;
256 Объявляет — int32 FurthestVertIndex = INDEX_NONE;
257 Цикл — for(int32 i=1; i<InVerts.Num(); i++)
259   Объявляет — const float TestDistSqr = (InVerts[i] - FirstVert).SizeSquared();
260   Если (TestDistSqr > FurthestDistSqr)
262     Записывает в FurthestDistSqr значение TestDistSqr
263     Записывает в FurthestVertIndex значение i
268 Если (FurthestVertIndex == INDEX_NONE || FurthestDistSqr < FMath::Square(MIN_HULL_VALID_DIMENSION))
270   Возвращает false
274 Объявляет — float ThirdPointDist = 0.f;
275 Объявляет — int32 ThirdPointIndex = INDEX_NONE;
276 Цикл — for(int32 i=1; i<InVerts.Num(); i++)
278   Если (i != FurthestVertIndex)
280     Объявляет — const float TestDist = DistanceToLine((FVector3f)FirstVert, (FVector3f)InVerts[FurthestVertIndex], (FVector3f)InVerts[i]);
281     Если (TestDist > ThirdPointDist)
283       Записывает в ThirdPointDist значение TestDist
284       Записывает в ThirdPointIndex значение i
290 Если (ThirdPointIndex == INDEX_NONE || ThirdPointDist < MIN_HULL_VALID_DIMENSION)
292   Возвращает false
298 Объявляет — const FVector Dir1 = InVerts[FurthestVertIndex] - InVerts[0];
299 Объявляет — const FVector Dir2 = InVerts[ThirdPointIndex] - InVerts[0];
300 Объявляет — FVector PlaneNormal = Dir1 ^ Dir2;
301 Объявляет — const bool bNormalizedOk = PlaneNormal.Normalize();
302 Если (!bNormalizedOk)
304   Возвращает false
308 Объявляет — float MaxThickness = 0.f;
309 Цикл — for(int32 i=1; i<InVerts.Num(); i++)
311   Если ((i != FurthestVertIndex) && (i != ThirdPointIndex))
313     Объявляет — const float PointPlaneDist = FMath::Abs((InVerts[i] - InVerts[0]) | PlaneNormal);
314     Записывает в MaxThickness значение FMath::Max(PointPlaneDist, MaxThickness)
318 Если (MaxThickness < MIN_HULL_VALID_DIMENSION)
320   Возвращает false
323 Возвращает true
```

<a id="sym-1319398"></a>

## FKShapeElem::~FKShapeElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 330 · prototype

```
FKShapeElem::~FKShapeElem()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319399"></a>

## FKSphereElem::~FKSphereElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 339 · prototype

```
FKSphereElem::~FKSphereElem()
```

Явное объявление · строки 339–339

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319400"></a>

## FKSphereElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 343 · function

```
FBox FKSphereElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

AST · строки 343–353

```
345 Объявляет — FTransform ElemTM = GetTransform();
346 Вызывает ElemTM.ScaleTranslation( FVector(Scale) )
347 Обновляет ElemTM операцией *= с BoneTM
349 Объявляет — const FVector3f BoxCenter = (FVector3f)ElemTM.GetTranslation();
350 Объявляет — const FVector3f BoxExtents(Radius * Scale);
352 Возвращает FBox(BoxCenter - BoxExtents, BoxCenter + BoxExtents)
```

<a id="sym-1319401"></a>

## FKBoxElem::~FKBoxElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 360 · prototype

```
FKBoxElem::~FKBoxElem()
```

Явное объявление · строки 360–360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319402"></a>

## FKBoxElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 364 · function

```
FBox FKBoxElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

AST с фрагментами · строки 364–396

```
366 Если (bPhysics_AggregateGeom_ISPC_Enabled)
368   Ветка препроцессора — #if INTEL_ISPC
369     Объявляет — FBox LocalBox(ForceInit);
370     Операция — UE_AUTORTFM_OPEN { ispc::BoxCalcAABB( reinterpret_cast<ispc::FBox&>(LocalBox), reinterpret_cast<const ispc::FTransform&>(BoneTM), Scale, reinterpret_cast<const ispc::FRotator&>(Rotation), reinterpret_cast<const ispc::FVector&>(Center), X, Y, Z); }
382     Возвращает LocalBox
385 Иначе
387   Объявляет — FTransform ElemTM = GetTransform();
388   Вызывает ElemTM.ScaleTranslation(FVector(Scale))
389   Обновляет ElemTM операцией *= с BoneTM
391   Объявляет — FVector3f Extent(0.5f * Scale * X, 0.5f * Scale * Y, 0.5f * Scale * Z);
392   Объявляет — FBox LocalBox(-Extent, Extent);
394   Возвращает LocalBox.TransformBy(ElemTM)
```

<a id="sym-1319403"></a>

## FKSphylElem::~FKSphylElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 403 · prototype

```
FKSphylElem::~FKSphylElem()
```

Явное объявление · строки 403–403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319404"></a>

## FKSphylElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 407 · function

```
FBox FKSphylElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

AST с фрагментами · строки 407–450

```
409 Если (bPhysics_AggregateGeom_ISPC_Enabled)
411   Ветка препроцессора — #if INTEL_ISPC
412     Объявляет — FBox Result(ForceInit);
413     Операция — UE_AUTORTFM_OPEN { ispc::SPhylCalcAABB( reinterpret_cast<ispc::FBox&>(Result), reinterpret_cast<const ispc::FTransform&>(BoneTM), Scale, reinterpret_cast<const ispc::FRotator&>(Rotation), reinterpret_cast<const ispc::FVector&>(Center), Radius, Length); }
424     Возвращает Result
427 Иначе
429   Объявляет — FTransform ElemTM = GetTransform();
430   Вызывает ElemTM.ScaleTranslation( FVector(Scale) )
431   Обновляет ElemTM операцией *= с BoneTM
433   Объявляет — const FVector3f SphylCenter = (FVector3f)ElemTM.GetLocation();
436   Объявляет — const FVector3f Axis = (FVector3f)ElemTM.GetScaledAxis( EAxis::Z );
438   Объявляет — const FVector3f AbsAxis(FMath::Abs(Axis.X), FMath::Abs(Axis.Y), FMath::Abs(Axis.Z));
440   Объявляет — const FVector3f AbsDist = (Scale * 0.5f * Length) * AbsAxis;
442   Объявляет — const FVector3f MaxPos = SphylCenter + AbsDist;
443   Объявляет — const FVector3f MinPos = SphylCenter - AbsDist;
444   Объявляет — const FVector3f Extent(Scale * Radius);
446   Объявляет — FBox Result(MinPos - Extent, MaxPos + Extent);
448   Возвращает Result
```

<a id="sym-1319405"></a>

## FKConvexElem::Reset

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 460 · function

```
void FKConvexElem::Reset()
```

AST · строки 460–464

```
462 Вызывает VertexData.Empty()
463 Вызывает ElemBox.Init()
```

<a id="sym-1319406"></a>

## FKConvexElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 466 · function

```
FBox FKConvexElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

AST · строки 466–472

```
469 Объявляет — const FTransform LocalToWorld = FTransform(FQuat::Identity, FVector::ZeroVector, Scale3D) * BoneTM;
471 Возвращает ElemBox.TransformBy(Transform * LocalToWorld)
```

<a id="sym-1319407"></a>

## FKConvexElem::GetPlanes

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 474 · function

```
void FKConvexElem::GetPlanes(TArray<FPlane> & Planes) const
```

AST · строки 474–487

```
476 Операция — using FChaosPlane = Chaos::TPlaneConcrete<Chaos::FReal, 3>;
477 Если (Chaos::FConvex* RawConvex = ChaosConvex.GetReference())
479   Объявляет — const int32 NumPlanes = RawConvex->NumPlanes();
480   Цикл — for(int32 i = 0; i < NumPlanes; ++i)
482     Объявляет — const FChaosPlane& Plane = RawConvex->GetPlane(i);
484     Вызывает Planes.Add({Plane.X(), Plane.Normal()})
```

<a id="sym-1319408"></a>

## FKTaperedCapsuleElem::FKTaperedCapsuleElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 493 · function

```
FKTaperedCapsuleElem::FKTaperedCapsuleElem()
```

AST · строки 493–501

```
494 Инициализирует — : FKShapeElem(EAggCollisionShape::TaperedCapsule) , Center(FVector::ZeroVector) , Rotation(FRotator::ZeroRotator) , Radius0(1.0f) , Radius1(1.0f) , Length(1.0f)
500 Пустое тело функции.
```

<a id="sym-1319409"></a>

## FKTaperedCapsuleElem::FKTaperedCapsuleElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 503 · function

```
FKTaperedCapsuleElem::FKTaperedCapsuleElem(float InRadius0,float InRadius1,float InLength)
```

AST · строки 503–511

```
504 Инициализирует — : FKShapeElem(EAggCollisionShape::TaperedCapsule) , Center(FVector::ZeroVector) , Rotation(FRotator::ZeroRotator) , Radius0(InRadius0) , Radius1(InRadius1) , Length(InLength)
510 Пустое тело функции.
```

<a id="sym-1319410"></a>

## FKTaperedCapsuleElem::FKTaperedCapsuleElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 513 · prototype

```
FKTaperedCapsuleElem::FKTaperedCapsuleElem(const FKTaperedCapsuleElem &)
```

Явное объявление · строки 513–513

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319411"></a>

## FKTaperedCapsuleElem::~FKTaperedCapsuleElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 514 · prototype

```
FKTaperedCapsuleElem::~FKTaperedCapsuleElem()
```

Явное объявление · строки 514–514

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319412"></a>

## FKTaperedCapsuleElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 518 · function

```
FBox FKTaperedCapsuleElem::CalcAABB(const FTransform & BoneTM,float Scale) const
```

AST · строки 518–549

```
520 Объявляет — FTransform ElemTM = GetTransform();
521 Вызывает ElemTM.ScaleTranslation( FVector(Scale) )
522 Обновляет ElemTM операцией *= с BoneTM
524 Объявляет — const FVector3f TaperedCapsuleCenter = (FVector3f)ElemTM.GetLocation();
527 Объявляет — const FVector3f Axis = (FVector3f)ElemTM.GetScaledAxis( EAxis::Z );
529 Объявляет — const FVector3f AbsAxis(FMath::Abs(Axis.X), FMath::Abs(Axis.Y), FMath::Abs(Axis.Z));
531 Объявляет — const FVector3f AbsDist = (Scale * 0.5f * Length) * AbsAxis;
534 Объявляет — const FVector3f ExtrudedAxis = (FVector3f)ElemTM.GetScaledAxis(EAxis::X);
536 Объявляет — const FVector3f AbsExtrudedAxis(FMath::Abs(ExtrudedAxis.X), FMath::Abs(ExtrudedAxis.Y), FMath::Abs(ExtrudedAxis.Z));
538 Объявляет — const FVector3f AbsExtrudedDist = (Scale * 0.5f * Width) * AbsExtrudedAxis;
541 Объявляет — const FVector3f MaxPos = TaperedCapsuleCenter + AbsDist + AbsExtrudedDist;
542 Объявляет — const FVector3f MinPos = TaperedCapsuleCenter - AbsDist - AbsExtrudedDist;
543 Объявляет — const FVector3f Extent0(Scale * Radius0);
544 Объявляет — const FVector3f Extent1(Scale * Radius1);
546 Объявляет — FBox Result(MinPos - Extent0, MaxPos + Extent1);
548 Возвращает Result
```

<a id="sym-1319413"></a>

## FKLevelSetElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 556 · function

```
FBox FKLevelSetElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

AST · строки 556–568

```
558 Объявляет — FBox Box(ForceInit);
560 Если (LevelSet.IsValid())
562   Записывает в Box значение FBox(LevelSet->BoundingBox().Min(), LevelSet->BoundingBox().Max())
563   Объявляет — const FTransform LocalToWorld = FTransform(FQuat::Identity, FVector::ZeroVector, Scale3D) * BoneTM;
564   Возвращает Box.TransformBy(Transform * LocalToWorld)
567 Возвращает Box
```

<a id="sym-1319414"></a>

## FKLevelSetElem::UntransformedAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 570 · function

```
FBox FKLevelSetElem::UntransformedAABB() const
```

AST · строки 570–581

```
572 Объявляет — FBox Box(ForceInit);
574 Если (LevelSet.IsValid())
576   Записывает в Box значение FBox(LevelSet->BoundingBox().Min(), LevelSet->BoundingBox().Max())
577   Возвращает Box
580 Возвращает Box
```

<a id="sym-1319415"></a>

## FKLevelSetElem::GridResolution

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 583 · function

```
FIntVector3 FKLevelSetElem::GridResolution() const
```

AST · строки 583–592

```
585 Если (LevelSet.IsValid())
587   Объявляет — const Chaos::TVec3<int32>& Dim = LevelSet->GetGrid().Counts();
588   Возвращает FIntVector3(Dim[0], Dim[1], Dim[2])
591 Возвращает FIntVector3(0,0,0)
```

<a id="sym-1319416"></a>

## FKLevelSetElem::BuildLevelSet

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 594 · function

```
void FKLevelSetElem::BuildLevelSet(const FTransform & GridTransform,const TArray<double> & GridValues,const FIntVector & GridDims,float GridCellSize)
```

AST · строки 594–606

```
596 Объявляет — const Chaos::FVec3 Min(0, 0, 0);
597 Объявляет — const Chaos::FVec3 Max = Min + Chaos::FVec3(GridCellSize * (FVector)GridDims);
598 Объявляет — const Chaos::TVec3<int32> ChaosDim(GridDims[0], GridDims[1], GridDims[2]);
600 Объявляет — Chaos::TUniformGrid<Chaos::FReal, 3> ChaosGrid(Min, Max, ChaosDim);
601 Объявляет — Chaos::TArrayND<Chaos::FReal, 3> Phi( Chaos::TVec3<int32>(GridDims[0], GridDims[1], GridDims[2]), GridValues );
603 Записывает в LevelSet значение TSharedPtr<Chaos::FLevelSet>(new Chaos::FLevelSet(MoveTemp(ChaosGrid), MoveTemp(Phi), 0))
605 Записывает в Transform значение GridTransform
```

<a id="sym-1319417"></a>

## FKLevelSetElem::GetLevelSetData

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 608 · function

```
void FKLevelSetElem::GetLevelSetData(FTransform & OutGridTransform,TArray<double> & OutGridValues,FIntVector & OutGridDims,float & OutGridCellSize) const
```

AST · строки 608–626

```
610 Если (!ensure(LevelSet.IsValid()))
612   Завершает вызов без значения
614 Объявляет — const Chaos::TUniformGrid<Chaos::FReal, 3>& ChaosGrid = LevelSet->GetGrid();
616 Записывает в OutGridTransform значение Transform
617 Записывает в OutGridDims значение FIntVector(ChaosGrid.Counts()[1], ChaosGrid.Counts()[0], ChaosGrid.Counts()[2])
619 Записывает в OutGridCellSize значение ChaosGrid.Dx()[0]
621 Вызывает OutGridValues.Init(0.0, LevelSet->GetPhiArray().Num())
622 Цикл — for (int32 Index = 0; Index < ChaosGrid.GetNumCells(); ++Index)
624   Записывает в OutGridValues[Index] значение LevelSet->GetPhiArray()[Index]
```

<a id="sym-1319418"></a>

## FKLevelSetElem::GetInteriorGridCells

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 629 · function

```
void FKLevelSetElem::GetInteriorGridCells(TArray<FBox> & CellBoxes,double InteriorThreshold) const
```

AST · строки 629–653

```
631 Если (LevelSet.IsValid())
633   Объявляет — const Chaos::TUniformGrid<Chaos::FReal, 3>& Grid = LevelSet->GetGrid();
634   Объявляет — const Chaos::TVector<int32, 3> Cells = Grid.Counts();
635   Цикл — for (int i = 0; i < Cells.X; ++i)
637     Цикл — for (int j = 0; j < Cells.Y; ++j)
639       Цикл — for (int k = 0; k < Cells.Z; ++k)
641         Объявляет — const double Value = LevelSet->GetPhiArray()(i, j, k);
643         Если (Value <= InteriorThreshold)
645           Объявляет — const FVector3d CellMin = Grid.MinCorner() + Grid.Dx() * FVector3d(i, j, k);
646           Объявляет — const FVector3d CellMax = CellMin + Grid.Dx() * FVector3d(1, 1, 1);
647           Вызывает CellBoxes.Emplace( FBox(CellMin, CellMax) )
```

<a id="sym-1319419"></a>

## FKLevelSetElem::GetZeroIsosurfaceGridCellFaces

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 656 · function

```
void FKLevelSetElem::GetZeroIsosurfaceGridCellFaces(TArray<FVector3f> & Vertices,TArray<FIntVector> & Tris) const
```

AST · строки 656–662

```
658 Если (LevelSet.IsValid())
660   Вызывает LevelSet->GetZeroIsosurfaceGridCellFaces(Vertices, Tris)
```

<a id="sym-1319420"></a>

## FKSkinnedLevelSetElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 669 · function

```
FBox FKSkinnedLevelSetElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

AST · строки 669–681

```
671 Объявляет — FBox Box(ForceInit);
673 Если (WeightedLatticeLevelSet.IsValid())
675   Записывает в Box значение FBox(WeightedLatticeLevelSet->BoundingBox().Min(), WeightedLatticeLevelSet->BoundingBox().Max())
676   Объявляет — const FTransform LocalToWorld = FTransform(FQuat::Identity, FVector::ZeroVector, Scale3D) * BoneTM;
677   Возвращает Box.TransformBy(LocalToWorld)
680 Возвращает Box
```

<a id="sym-1319421"></a>

## FKSkinnedLevelSetElem::LevelSetGridResolution

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 683 · function

```
FIntVector3 FKSkinnedLevelSetElem::LevelSetGridResolution() const
```

AST · строки 683–692

```
685 Если (WeightedLatticeLevelSet.IsValid())
687   Объявляет — const Chaos::TVec3<int32>& Dim = WeightedLatticeLevelSet->GetEmbeddedObject()->GetGrid().Counts();
688   Возвращает FIntVector3(Dim[0], Dim[1], Dim[2])
691 Возвращает FIntVector3(0, 0, 0)
```

<a id="sym-1319422"></a>

## FKSkinnedLevelSetElem::LatticeGridResolution

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 694 · function

```
FIntVector3 FKSkinnedLevelSetElem::LatticeGridResolution() const
```

AST · строки 694–703

```
696 Если (WeightedLatticeLevelSet.IsValid())
698   Объявляет — const Chaos::TVec3<int32>& Dim = WeightedLatticeLevelSet->GetGrid().Counts();
699   Возвращает FIntVector3(Dim[0], Dim[1], Dim[2])
702 Возвращает FIntVector3(0, 0, 0)
```

<a id="sym-1319423"></a>

## FKSkinnedLevelSetElem::SetWeightedLevelSet

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 705 · function

```
void FKSkinnedLevelSetElem::SetWeightedLevelSet(TRefCountPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>> && InWeightedLevelSet)
```

AST · строки 705–708

```
707 Записывает в WeightedLatticeLevelSet значение MoveTemp(InWeightedLevelSet)
```

<a id="sym-1319424"></a>

## FKMLLevelSetElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 715 · function

```
FBox FKMLLevelSetElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

AST · строки 715–727

```
717 Объявляет — FBox Box(ForceInit);
719 Если (MLLevelSet.IsValid())
721   Записывает в Box значение FBox(MLLevelSet->BoundingBox().Min(), MLLevelSet->BoundingBox().Max())
722   Объявляет — const FTransform LocalToWorld = FTransform(FQuat::Identity, FVector::ZeroVector, Scale3D) * BoneTM;
723   Возвращает Box.TransformBy(LocalToWorld)
726 Возвращает Box
```

<a id="sym-1319425"></a>

## FKMLLevelSetElem::UntransformedAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 729 · function

```
FBox FKMLLevelSetElem::UntransformedAABB() const
```

AST · строки 729–740

```
731 Объявляет — FBox Box(ForceInit);
733 Если (MLLevelSet.IsValid())
735   Записывает в Box значение FBox(MLLevelSet->BoundingBox().Min(), MLLevelSet->BoundingBox().Max())
736   Возвращает Box
739 Возвращает Box
```

<a id="sym-1319426"></a>

## FKMLLevelSetElem::GridResolution

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 742 · function

```
FIntVector3 FKMLLevelSetElem::GridResolution() const
```

AST · строки 742–751

```
744 Если (MLLevelSet.IsValid())
746   Объявляет — const Chaos::TVec3<int32>& Dim = MLLevelSet->GetGrid().Counts();
747   Возвращает FIntVector3(Dim[0], Dim[1], Dim[2])
750 Возвращает FIntVector3(0, 0, 0)
```

<a id="sym-1319427"></a>

## FKMLLevelSetElem::BuildMLLevelSet

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 753 · function

```
void FKMLLevelSetElem::BuildMLLevelSet(Chaos::FMLLevelSetImportData && MLLevelSetImportData)
```

AST · строки 753–762

```
755 Записывает в NNESignedDistanceModelData значение LoadObject<UNNEModelData>(GetTransientPackage(), *MLLevelSetImportData.NNEModelDataArr[0].NNEModelPath)
756 Записывает в NNEIncorrectZoneModelData значение LoadObject<UNNEModelData>(GetTransientPackage(), *MLLevelSetImportData.NNEModelDataArr[1].NNEModelPath)
758 Записывает в MLLevelSetImportData.NNEModelDataArr[0].NNEModelData значение NNESignedDistanceModelData
759 Записывает в MLLevelSetImportData.NNEModelDataArr[1].NNEModelData значение NNEIncorrectZoneModelData
761 Записывает в MLLevelSet значение TSharedPtr<Chaos::FMLLevelSet>(new Chaos::FMLLevelSet(MoveTemp(MLLevelSetImportData)))
```

<a id="sym-1319428"></a>

## FKMLLevelSetElem::GetInteriorGridCells

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 764 · function

```
void FKMLLevelSetElem::GetInteriorGridCells(TArray<FBox> & CellBoxes,double InteriorThreshold) const
```

AST · строки 764–788

```
766 Если (MLLevelSet.IsValid())
768   Объявляет — const Chaos::TUniformGrid<Chaos::FReal, 3>& Grid = MLLevelSet->GetGrid();
769   Объявляет — const Chaos::TVector<int32, 3> Cells = Grid.Counts();
770   Цикл — for (int i = 0; i < Cells.X; ++i)
772     Цикл — for (int j = 0; j < Cells.Y; ++j)
774       Цикл — for (int k = 0; k < Cells.Z; ++k)
776         Объявляет — const double Value = MLLevelSet->GetPhiArray()(i, j, k);
778         Если (Value <= InteriorThreshold)
780           Объявляет — const FVector3d CellMin = Grid.MinCorner() + Grid.Dx() * FVector3d(i, j, k);
781           Объявляет — const FVector3d CellMax = CellMin + Grid.Dx() * FVector3d(1, 1, 1);
782           Вызывает CellBoxes.Emplace(FBox(CellMin, CellMax))
```

<a id="sym-1319429"></a>

## FKMLLevelSetElem::GetZeroIsosurfaceGridCellFaces

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 790 · function

```
void FKMLLevelSetElem::GetZeroIsosurfaceGridCellFaces(TArray<FVector3f> & Vertices,TArray<FIntVector> & Tris) const
```

AST · строки 790–796

```
792 Если (MLLevelSet.IsValid())
794   Вызывает MLLevelSet->GetZeroIsosurfaceGridCellFaces(Vertices, Tris)
```

<a id="sym-1319430"></a>

## FKSkinnedTriangleMeshElem::CalcAABB

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 802 · function

```
FBox FKSkinnedTriangleMeshElem::CalcAABB(const FTransform & BoneTM,const FVector & Scale3D) const
```

AST · строки 802–813

```
804 Объявляет — FBox Box(ForceInit);
805 Если (SkinnedTriangleMesh.IsValid())
807   Записывает в Box значение FBox(SkinnedTriangleMesh->BoundingBox().Min(), SkinnedTriangleMesh->BoundingBox().Max())
808   Объявляет — const FTransform LocalToWorld = FTransform(FQuat::Identity, FVector::ZeroVector, Scale3D) * BoneTM;
809   Возвращает Box.TransformBy(LocalToWorld)
812 Возвращает Box
```

<a id="sym-1319431"></a>

## FKSkinnedTriangleMeshElem::SetSkinnedTriangleMesh

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 815 · function

```
void FKSkinnedTriangleMeshElem::SetSkinnedTriangleMesh(TRefCountPtr<Chaos::FSkinnedTriangleMesh> && InSkinnedTriangleMesh)
```

AST · строки 815–818

```
817 Записывает в SkinnedTriangleMesh значение MoveTemp(InSkinnedTriangleMesh)
```

<a id="sym-1319432"></a>

## FKSkinnedTriangleMeshElem::GetSkinnedTriangleMesh

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 820 · function

```
const TRefCountPtr<Chaos::FSkinnedTriangleMesh> & FKSkinnedTriangleMeshElem::GetSkinnedTriangleMesh() const
```

Границы Ctags · строки 820–823

```
822 Возвращает SkinnedTriangleMesh
```

<a id="sym-1319433"></a>

## TriHasEdge

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 829 · function

```
bool TriHasEdge(int32 T0,int32 T1,int32 T2,int32 Edge0,int32 Edge1)
```

AST · строки 829–839

```
831 Если ( (T0 == Edge0 && T1 == Edge1) || (T1 == Edge0 && T0 == Edge1) || (T0 == Edge0 && T2 == Edge1) || (T2 == Edge0 && T0 == Edge1) || (T1 == Edge0 && T2 == Edge1) || (T2 == Edge0 && T1 == Edge1) )
835   Возвращает true
838 Возвращает false
```

<a id="sym-1319434"></a>

## GetTriIndicesUsingEdge

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 841 · function

```
void GetTriIndicesUsingEdge(const int32 Edge0,const int32 Edge1,const TArray<int32> & TriData,int32 & Tri0Index,int32 & Tri1Index)
```

AST · строки 841–867

```
843 Записывает в Tri0Index значение INDEX_NONE
844 Записывает в Tri1Index значение INDEX_NONE
846 Объявляет — const int32 NumTris = TriData.Num()/3;
849 Цикл — for(int32 i=0; i<NumTris; i++)
851   Если ( TriHasEdge(TriData[(i*3)+0], TriData[(i*3)+1], TriData[(i*3)+2], Edge0, Edge1) )
853     Если (Tri0Index == INDEX_NONE)
855       Записывает в Tri0Index значение i
857     Иначе
857       Если (Tri1Index == INDEX_NONE)
859         Записывает в Tri1Index значение i
861       Иначе
863         Вызывает UE_LOGF(LogPhysics, Log, "GetTriIndicesUsingEdge : 3 tris share an edge." )
```

<a id="sym-1319435"></a>

## AddEdgeIfNotPresent

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 869 · function

```
void AddEdgeIfNotPresent(TArray<int32> & Edges,int32 Edge0,int32 Edge1)
```

AST · строки 869–889

```
871 Объявляет — const int32 NumEdges = Edges.Num()/2;
874 Цикл — for(int32 i=0; i<NumEdges; i++)
876   Объявляет — int32 TestEdge0 = Edges[(i*2)+0];
877   Объявляет — int32 TestEdge1 = Edges[(i*2)+1];
879   Если ( (TestEdge0 == Edge0 && TestEdge1 == Edge1) || (TestEdge1 == Edge0 && TestEdge0 == Edge1) )
883     Завершает вызов без значения
887 Вызывает Edges.Add(Edge0)
888 Вызывает Edges.Add(Edge1)
```

<a id="sym-1319436"></a>

## FKConvexElem::UpdateElemBox

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 893 · function

```
void FKConvexElem::UpdateElemBox()
```

AST · строки 893–906

```
897 Вызывает IndexData.Reset()
898 Вызывает ComputeChaosConvexIndices()
901 Вызывает ElemBox.Init()
902 Цикл — for(int32 j=0; j<VertexData.Num(); j++)
904   Обновляет ElemBox операцией += с VertexData[j]
```

<a id="sym-1319437"></a>

## FKConvexElem::HullFromPlanes

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 908 · function

```
bool FKConvexElem::HullFromPlanes(const TArray<FPlane> & InPlanes,const TArray<FVector> & SnapVerts,float InSnapDistance)
```

AST · строки 908–1058

```
911 Вызывает Reset()
913 Объявляет — float TotalPolyArea = 0;
915 Цикл — for(int32 i=0; i<InPlanes.Num(); i++)
917   Объявляет — FPoly Polygon;
918   Записывает в Polygon.Normal значение (FVector3f)InPlanes[i]
920   Объявляет — FVector3f AxisX, AxisY;
921   Вызывает Polygon.Normal.FindBestAxisVectors(AxisX,AxisY)
923   Объявляет — const FVector3f Base = FVector3f(InPlanes[i] * InPlanes[i].W);
925   Операция — new(Polygon.Vertices) FVector3f(Base + AxisX * UE_OLD_HALF_WORLD_MAX + AxisY * UE_OLD_HALF_WORLD_MAX)
926   Операция — new(Polygon.Vertices) FVector3f(Base - AxisX * UE_OLD_HALF_WORLD_MAX + AxisY * UE_OLD_HALF_WORLD_MAX)
927   Операция — new(Polygon.Vertices) FVector3f(Base - AxisX * UE_OLD_HALF_WORLD_MAX - AxisY * UE_OLD_HALF_WORLD_MAX)
928   Операция — new(Polygon.Vertices) FVector3f(Base + AxisX * UE_OLD_HALF_WORLD_MAX - AxisY * UE_OLD_HALF_WORLD_MAX)
930   Цикл — for(int32 j=0; j<InPlanes.Num(); j++)
932     Если (i != j)
934       Если (!Polygon.Split(-FVector3f(InPlanes[j]), FVector3f(InPlanes[j] * InPlanes[j].W)))
936         Вызывает Polygon.Vertices.Empty()
937         Выходит из ближайшего цикла или switch — break;
943   Если (Polygon.Vertices.Num() > 0)
945     Объявляет — TArray<int32> Remap;
946     Вызывает Remap.AddUninitialized(Polygon.Vertices.Num())
948     Обновляет TotalPolyArea операцией += с Polygon.Area()
951     Цикл — for(int32 j = 0; j < Polygon.Vertices.Num() ; j++)
954       Объявляет — int32 NearestVert = INDEX_NONE;
955       Объявляет — float NearestDistSqr = UE_BIG_NUMBER;
957       Цикл — for(int32 k = 0; k < SnapVerts.Num(); k++)
959         Объявляет — const float DistSquared = ((FVector)Polygon.Vertices[j] - (FVector)SnapVerts[k]).SizeSquared();
961         Если ( DistSquared < NearestDistSqr )
963           Записывает в NearestVert значение k
964           Записывает в NearestDistSqr значение DistSquared
969       Если ( NearestVert != INDEX_NONE && NearestDistSqr < InSnapDistance)
971         Объявляет — const FVector localVert = SnapVerts[NearestVert];
972         Записывает в Remap[j] значение AddVertexIfNotPresent(VertexData, localVert)
974       Иначе
976         Объявляет — const FVector localVert = (FVector)Polygon.Vertices[j];
977         Записывает в Remap[j] значение AddVertexIfNotPresent(VertexData, localVert)
981     Объявляет — const int32 NumTriangles = Polygon.Vertices.Num() - 2;
982     Объявляет — const int32 BaseIndex = Remap[0];
983     Цикл — for(int32 Index = 0; Index < NumTriangles; ++Index)
985       Вызывает IndexData.Add(BaseIndex)
986       Вызывает IndexData.Add(Remap[Index + 1])
987       Вызывает IndexData.Add(Remap[Index + 2])
993 Если (TotalPolyArea < 0.001f)
995   Вызывает UE_LOGF(LogPhysics, Log, "Total Polygon Area invalid: %f", TotalPolyArea )
996   Возвращает false
1001 Если (VertexData.Num() < 4)
1003   Возвращает false
1008 Объявляет — bool bFound = false;
1009 Объявляет — FVector Dir2, Dir1;
1011 Записывает в Dir1 значение VertexData[1] - VertexData[0]
1012 Вызывает Dir1.Normalize()
1014 Цикл — for(int32 i=2; i<VertexData.Num() && !bFound; i++)
1016   Записывает в Dir2 значение VertexData[i] - VertexData[0]
1017   Вызывает Dir2.Normalize()
1020   Если ((Dir1 | Dir2) < (1.f - LOCAL_EPS))
1022     Записывает в bFound значение true
1026 Если (!bFound)
1028   Возвращает false
1032 Объявляет — FVector Normal = Dir1 ^ Dir2;
1033 Вызывает Normal.Normalize()
1035 Объявляет — const FPlane Plane(VertexData[0], Normal);
1037 Записывает в bFound значение false
1038 Цикл — for(int32 i=2; i<VertexData.Num() ; i++)
1040   Если (FMath::Abs(Plane.PlaneDot(VertexData[i])) > LOCAL_EPS)
1042     Записывает в bFound значение true
1043     Выходит из ближайшего цикла или switch — break;
1048 Если (!bFound)
1050   Возвращает false
1054 Вызывает UpdateElemBox()
1057 Возвращает true
```

<a id="sym-1319438"></a>

## FKConvexElem::ConvexFromBoxElem

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 1060 · function

```
void FKConvexElem::ConvexFromBoxElem(const FKBoxElem & InBox)
```

AST · строки 1060–1108

```
1062 Вызывает Reset()
1064 Объявляет — FVector3f B[2], P, Q, Radii;
1067 Записывает в Radii.X значение 0.5f*InBox.X
1068 Записывает в Radii.Y значение 0.5f*InBox.Y
1069 Записывает в Radii.Z значение 0.5f*InBox.Z
1071 Записывает в B[0] значение Radii
1072 Записывает в B[1] значение -1.0f * Radii
1075 Записывает в Transform значение InBox.GetTransform()
1077 Цикл — for (int32 i = 0; i < 2; i++)
1079   Цикл — for (int32 j = 0; j < 2; j++)
1081     Объявляет — const int32 Base = VertexData.Num();
1082     Цикл — for(int32 k = 0; k < 6; ++k)
1084       Вызывает IndexData.Add(Base + k)
1087     Записывает в P.X значение B[i].X
1087     Записывает в Q.X значение B[i].X
1088     Записывает в P.Y значение B[j].Y
1088     Записывает в Q.Y значение B[j].Y
1089     Записывает в P.Z значение B[0].Z
1089     Записывает в Q.Z значение B[1].Z
1090     Вызывает VertexData.Add((FVector)P)
1091     Вызывает VertexData.Add((FVector)Q)
1093     Записывает в P.Y значение B[i].Y
1093     Записывает в Q.Y значение B[i].Y
1094     Записывает в P.Z значение B[j].Z
1094     Записывает в Q.Z значение B[j].Z
1095     Записывает в P.X значение B[0].X
1095     Записывает в Q.X значение B[1].X
1096     Вызывает VertexData.Add((FVector)P)
1097     Вызывает VertexData.Add((FVector)Q)
1099     Записывает в P.Z значение B[i].Z
1099     Записывает в Q.Z значение B[i].Z
1100     Записывает в P.X значение B[j].X
1100     Записывает в Q.X значение B[j].X
1101     Записывает в P.Y значение B[0].Y
1101     Записывает в Q.Y значение B[1].Y
1102     Вызывает VertexData.Add((FVector)P)
1103     Вызывает VertexData.Add((FVector)Q)
1107 Вызывает UpdateElemBox()
```

<a id="sym-1319439"></a>

## FKConvexElem::BakeTransformToVerts

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 1110 · function

```
void FKConvexElem::BakeTransformToVerts()
```

AST · строки 1110–1119

```
1112 Цикл — for (int32 VertIdx = 0; VertIdx < VertexData.Num(); VertIdx++)
1114   Записывает в VertexData[VertIdx] значение Transform.TransformPosition(VertexData[VertIdx])
1117 Записывает в Transform значение FTransform::Identity
1118 Вызывает UpdateElemBox()
```

<a id="sym-1319440"></a>

## operator <<

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 1121 · function

```
FArchive & operator <<(FArchive & Ar,FKConvexElem & Elem)
```

Границы Ctags · строки 1121–1132

```
1123 Если (Ar.IsLoading())
1126   Вызывает FMemory::Memzero(&Elem.VertexData, sizeof(Elem.VertexData))
1127   Вызывает FMemory::Memzero(&Elem.ElemBox, sizeof(Elem.ElemBox))
1128   Вызывает Elem.ChaosConvex.SafeRelease()
1131 Возвращает Ar
```

<a id="sym-1319441"></a>

## FKLevelSetElem::Serialize

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 1134 · function

```
bool FKLevelSetElem::Serialize(FArchive & Ar)
```

AST · строки 1134–1149

```
1136 Операция — Ar << Transform
1138 Если (Ar.IsLoading())
1140   Записывает в LevelSet значение TSharedPtr<Chaos::FLevelSet>(new Chaos::FLevelSet())
1143 Если (LevelSet.IsValid())
1145   Вызывает LevelSet->Serialize(Ar)
1148 Возвращает true
```

<a id="sym-1319442"></a>

## FKSkinnedLevelSetElem::Serialize

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 1151 · function

```
bool FKSkinnedLevelSetElem::Serialize(FArchive & Ar)
```

AST · строки 1151–1165

```
1153 Если (Ar.IsLoading())
1155   Записывает в WeightedLatticeLevelSet значение TRefCountPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>>(new Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>())
1158 Если (WeightedLatticeLevelSet.IsValid())
1160   Объявляет — Chaos::FChaosArchive ChaosAr(Ar);
1161   Вызывает WeightedLatticeLevelSet->Serialize(ChaosAr)
1164 Возвращает true
```

<a id="sym-1319443"></a>

## FKMLLevelSetElem::Serialize

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 1167 · function

```
bool FKMLLevelSetElem::Serialize(FArchive & Ar)
```

AST · строки 1167–1183

```
1169 Операция — Ar << NNESignedDistanceModelData
1170 Операция — Ar << NNEIncorrectZoneModelData
1172 Если (Ar.IsLoading())
1174   Записывает в MLLevelSet значение TSharedPtr<Chaos::FMLLevelSet>(new Chaos::FMLLevelSet(NNESignedDistanceModelData, NNEIncorrectZoneModelData))
1177 Если (MLLevelSet.IsValid())
1179   Вызывает MLLevelSet->Serialize(Ar)
1182 Возвращает true
```

<a id="sym-1319444"></a>

## FKSkinnedTriangleMeshElem::Serialize

Source/Runtime/Engine/Private/Collision/KAggregateGeom.cpp, строка 1185 · function

```
bool FKSkinnedTriangleMeshElem::Serialize(FArchive & Ar)
```

AST · строки 1185–1199

```
1187 Если (Ar.IsLoading())
1189   Записывает в SkinnedTriangleMesh значение TRefCountPtr<Chaos::FSkinnedTriangleMesh>(new Chaos::FSkinnedTriangleMesh())
1192 Если (SkinnedTriangleMesh.IsValid())
1194   Объявляет — Chaos::FChaosArchive ChaosAr(Ar);
1195   Вызывает SkinnedTriangleMesh->Serialize(ChaosAr)
1198 Возвращает true
```

<a id="sym-1319445"></a>

## ExtractResponses

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 8 · function

```
void ExtractResponses(const FCollisionResponseContainer & InResponses,uint64 & BlockingBits,uint64 & TouchingBits)
```

AST · строки 8–47

```
10 Ветка препроцессора — #if !PLATFORM_ENABLE_VECTORINTRINSICS
11   Записывает в BlockingBits значение 0
12   Записывает в TouchingBits значение 0
13   Объявляет — constexpr uint64 Count = UE_ARRAY_COUNT(InResponses.EnumArray);
14   Цикл — for (uint64 i = 0; i < Count; ++i)
16     Объявляет — const uint64 ChannelBit = (1LLU << i);
17     Если (InResponses.EnumArray[i] == ECR_Block)
19       Обновляет BlockingBits операцией |= с ChannelBit
21     Иначе
21       Если (InResponses.EnumArray[i] == ECR_Overlap)
23         Обновляет TouchingBits операцией |= с ChannelBit
26   Ветка препроцессора — #else
27     Объявляет — using namespace Chaos;
28     Записывает в BlockingBits значение 0
29     Записывает в TouchingBits значение 0
30     Операция — static_assert(UE_ARRAY_COUNT(InResponses.EnumArray) == 64);
32     Объявляет — const VectorRegister32Int8 OverlapRegister = Vector32Int8Set1(ECR_Overlap);
33     Объявляет — const VectorRegister32Int8 BlockRegister = Vector32Int8Set1(ECR_Block);
34     Объявляет — const int8* Data = (const int8*)(InResponses.EnumArray);
36     Объявляет — const VectorRegister32Int8 LowChunk = VectorLoad32Int8(Data);
37     Объявляет — const uint64 OverlapLow = VectorMaskBits(VectorCompareEQ(LowChunk, OverlapRegister));
38     Объявляет — const uint64 BlockLow = VectorMaskBits(VectorCompareEQ(LowChunk, BlockRegister));
40     Объявляет — const VectorRegister32Int8 HighChunk = VectorLoad32Int8(Data + 32);
41     Объявляет — const uint64 OverlapHigh = VectorMaskBits(VectorCompareEQ(HighChunk, OverlapRegister));
42     Объявляет — const uint64 BlockHigh = VectorMaskBits(VectorCompareEQ(HighChunk, BlockRegister));
44     Записывает в TouchingBits значение (OverlapHigh << 32) | OverlapLow
45     Записывает в BlockingBits значение (BlockHigh << 32) | BlockLow
```

<a id="sym-1319446"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 52 · function

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(const FChaosScene * InScene)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1319447"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 56 · function

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(const Chaos::Filter::FShapeFilterData & InShapeFilter,const Chaos::Filter::FInstanceData & InInstanceData)
```

AST · строки 56–60

```
57 Инициализирует — : InstanceData(InInstanceData) , ShapeFilterBuilder(InShapeFilter)
59 Пустое тело функции.
```

<a id="sym-1319448"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 62 · function

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(const FChaosScene * InScene,const Chaos::Filter::FShapeFilterData & InShapeFilter,const Chaos::Filter::FInstanceData & InInstanceData)
```

AST · строки 62–66

```
63 Инициализирует — : InstanceData(InInstanceData) , ShapeFilterBuilder(InShapeFilter)
65 Пустое тело функции.
```

<a id="sym-1319449"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 68 · function

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(TEnumAsByte<enum ECollisionChannel> InObjectType,FMaskFilter MaskFilter,const struct FCollisionResponseContainer & ResponseToChannels)
```

AST · строки 68–74

```
70 Вызывает SetCollisionChannelIndex(InObjectType)
71 Вызывает SetResponses(ResponseToChannels)
72 Вызывает SetMaskFilter(MaskFilter)
73 Вызывает ShapeFilterBuilder.SetFilterFlags(Chaos::EFilterFlags::None)
```

<a id="sym-1319450"></a>

## FPhysicsFilterBuilder::SetCollisionChannelIndex

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 76 · function

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetCollisionChannelIndex(const TEnumAsByte<enum ECollisionChannel> InObjectType)
```

Границы Ctags · строки 76–80

```
78 Вызывает ShapeFilterBuilder.SetCollisionChannelIndex(InObjectType)
79 Возвращает *this
```

<a id="sym-1319451"></a>

## FPhysicsFilterBuilder::SetResponses

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 82 · function

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetResponses(const FCollisionResponseContainer & InResponses)
```

Границы Ctags · строки 82–90

```
84 Объявляет — uint64 BlockingBits = 0;
85 Объявляет — uint64 TouchingBits = 0;
86 Вызывает ExtractResponses(InResponses, BlockingBits, TouchingBits)
87 Вызывает ShapeFilterBuilder.SetBlockChannelMask(BlockingBits)
88 Вызывает ShapeFilterBuilder.SetOverlapChannelMask(TouchingBits)
89 Возвращает *this
```

<a id="sym-1319452"></a>

## FPhysicsFilterBuilder::SetMaskFilter

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 92 · function

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetMaskFilter(const FMaskFilter InMaskFilter)
```

Границы Ctags · строки 92–96

```
94 Вызывает ShapeFilterBuilder.SetMaskFilter(InMaskFilter)
95 Возвращает *this
```

<a id="sym-1319453"></a>

## FPhysicsFilterBuilder::SetFlags

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 98 · function

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetFlags(const Chaos::EFilterFlags InFlags,bool bEnabled)
```

Границы Ctags · строки 98–102

```
100 Вызывает ShapeFilterBuilder.SetFilterFlags(InFlags, bEnabled)
101 Возвращает *this
```

<a id="sym-1319454"></a>

## FPhysicsFilterBuilder::SetOwnerID

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 104 · function

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetOwnerID(const uint32 InOwnerId)
```

Границы Ctags · строки 104–108

```
106 Вызывает InstanceData.SetOwnerId(InOwnerId)
107 Возвращает *this
```

<a id="sym-1319455"></a>

## FPhysicsFilterBuilder::SetComponentID

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 110 · function

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetComponentID(const uint32 InComponentID)
```

Границы Ctags · строки 110–114

```
112 Вызывает InstanceData.SetComponentId(InComponentID)
113 Возвращает *this
```

<a id="sym-1319456"></a>

## FPhysicsFilterBuilder::BuildShapeFilterData

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 116 · function

```
Chaos::Filter::FShapeFilterData FPhysicsFilterBuilder::BuildShapeFilterData() const
```

Возвращает результат ShapeFilterBuilder.Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает ShapeFilterBuilder.Build()
```

<a id="sym-1319457"></a>

## FPhysicsFilterBuilder::BuildInstanceData

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 121 · function

```
Chaos::Filter::FInstanceData FPhysicsFilterBuilder::BuildInstanceData() const
```

AST · строки 121–124

```
123 Возвращает InstanceData
```

<a id="sym-1319458"></a>

## FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 129 · function

```
FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder(const FChaosScene * InScene)
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-1319459"></a>

## FPhysicsObjectQueryFilterBuilder::SetObjectTypes

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 133 · function

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetObjectTypes(const uint64 ObjectTypes)
```

Границы Ctags · строки 133–137

```
135 Вызывает Builder.SetObjectTypes(ObjectTypes)
136 Возвращает *this
```

<a id="sym-1319460"></a>

## FPhysicsObjectQueryFilterBuilder::SetMultiQuery

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 139 · function

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetMultiQuery(const bool bMultiQuery)
```

Границы Ctags · строки 139–143

```
141 Вызывает Builder.SetMultiQuery(bMultiQuery)
142 Возвращает *this
```

<a id="sym-1319461"></a>

## FPhysicsObjectQueryFilterBuilder::SetMaskFilter

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 145 · function

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetMaskFilter(const uint8 InMaskFilter)
```

Границы Ctags · строки 145–149

```
147 Вызывает Builder.SetMaskFilter(InMaskFilter)
148 Возвращает *this
```

<a id="sym-1319462"></a>

## FPhysicsObjectQueryFilterBuilder::SetFlags

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 151 · function

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetFlags(const Chaos::EFilterFlags InFlags,bool bEnabled)
```

Границы Ctags · строки 151–155

```
153 Вызывает Builder.SetFilterFlags(InFlags, bEnabled)
154 Возвращает *this
```

<a id="sym-1319463"></a>

## FPhysicsObjectQueryFilterBuilder::Build

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 157 · function

```
Chaos::Filter::FQueryFilterData FPhysicsObjectQueryFilterBuilder::Build() const
```

Возвращает результат Builder.Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Builder.Build()
```

<a id="sym-1319464"></a>

## FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 165 · function

```
FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder(const FChaosScene * InScene)
```

AST · строки 165–167

```
166 Пустое тело функции.
```

<a id="sym-1319465"></a>

## FPhysicsTraceQueryFilterBuilder::SetCollisionChannelIndex

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 169 · function

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetCollisionChannelIndex(const TEnumAsByte<enum ECollisionChannel> InObjectType)
```

Границы Ctags · строки 169–173

```
171 Вызывает Builder.SetCollisionChannelIndex(InObjectType)
172 Возвращает *this
```

<a id="sym-1319466"></a>

## FPhysicsTraceQueryFilterBuilder::SetResponses

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 175 · function

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetResponses(const FCollisionResponseContainer & InResponses)
```

Границы Ctags · строки 175–183

```
177 Объявляет — uint64 BlockingMask = 0;
178 Объявляет — uint64 OverlapMask = 0;
179 Вызывает ExtractResponses(InResponses, BlockingMask, OverlapMask)
180 Вызывает Builder.SetBlockChannelMask(BlockingMask)
181 Вызывает Builder.SetOverlapChannelMask(OverlapMask)
182 Возвращает *this
```

<a id="sym-1319467"></a>

## FPhysicsTraceQueryFilterBuilder::SetMaskFilter

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 185 · function

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetMaskFilter(const FMaskFilter InMaskFilter)
```

Границы Ctags · строки 185–189

```
187 Вызывает Builder.SetMaskFilter(InMaskFilter)
188 Возвращает *this
```

<a id="sym-1319468"></a>

## FPhysicsTraceQueryFilterBuilder::SetFlags

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 191 · function

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetFlags(const Chaos::EFilterFlags InFlags,bool bEnabled)
```

Границы Ctags · строки 191–195

```
193 Вызывает Builder.SetFilterFlags(InFlags, bEnabled)
194 Возвращает *this
```

<a id="sym-1319469"></a>

## FPhysicsTraceQueryFilterBuilder::Build

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 197 · function

```
Chaos::Filter::FQueryFilterData FPhysicsTraceQueryFilterBuilder::Build() const
```

Возвращает результат Builder.Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Builder.Build()
```

<a id="sym-1319470"></a>

## GetCollisionChannel

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 202 · function

```
ECollisionChannel GetCollisionChannel(const Chaos::Filter::FShapeFilterData & ShapeFilterData)
```

AST · строки 202–205

```
204 Возвращает (ECollisionChannel)ShapeFilterData.GetCollisionChannelIndex()
```

<a id="sym-1319471"></a>

## GetCollisionChannel

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 207 · function

```
ECollisionChannel GetCollisionChannel(const Chaos::Filter::FQueryFilterData & QueryFilterData)
```

AST · строки 207–210

```
209 Возвращает (ECollisionChannel)QueryFilterData.GetCollisionChannelIndex()
```

<a id="sym-1319472"></a>

## HasCollisionChannel

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 212 · function

```
bool HasCollisionChannel(const Chaos::Filter::FShapeFilterData & ShapeFilterData,ECollisionChannel Channel)
```

Возвращает результат ShapeFilterData.IsCollisionChannelSet с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает ShapeFilterData.IsCollisionChannelSet(Channel)
```

<a id="sym-1319473"></a>

## HasCollisionChannel

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 217 · function

```
bool HasCollisionChannel(const Chaos::Filter::FQueryFilterData & QueryFilterData,ECollisionChannel Channel)
```

Возвращает результат QueryFilterData.IsCollisionChannelSet с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает QueryFilterData.IsCollisionChannelSet(Channel)
```

<a id="sym-1319474"></a>

## ExtractCollisionResponseContainer

Source/Runtime/Engine/Private/Collision/PhysicsFiltering.cpp, строка 222 · function

```
FCollisionResponseContainer ExtractCollisionResponseContainer(const Chaos::Filter::FShapeFilterData & ShapeFilterData)
```

AST · строки 222–246

```
224 Объявляет — FCollisionResponseContainer CollisionResponseContainer;
225 Объявляет — const uint64 BlockChannels = ShapeFilterData.GetBlockChannels();
226 Объявляет — const uint64 OverlapChannels = ShapeFilterData.GetOverlapChannels();
228 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < UE_ARRAY_COUNT(CollisionResponseContainer.EnumArray); ++ChannelIndex)
230   Объявляет — const uint64 ChannelMask = ((uint64)1 << ChannelIndex);
231   Если (BlockChannels & ChannelMask)
233     Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Block
235   Иначе
235     Если (OverlapChannels & ChannelMask)
237       Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Overlap
239     Иначе
241       Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Ignore
245 Возвращает CollisionResponseContainer
```

<a id="sym-1319475"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 34 · prototype

```
CSV_DEFINE_CATEGORY(SceneQuery,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1319476"></a>

## GetIgnoreQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 40 · function

```
bool GetIgnoreQueryHandler()
```

AST · строки 40–47

```
42 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
43   Возвращает bIgnoreQueryHandler
44   Ветка препроцессора — #else
45     Возвращает false
```

<a id="sym-1319477"></a>

## FGeomSQAdditionalInputs::FGeomSQAdditionalInputs

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 64 · function

```
FGeomSQAdditionalInputs::FGeomSQAdditionalInputs(const FCollisionShape & InCollisionShape,const FQuat & InGeomRot)
```

AST · строки 64–68

```
65 Инициализирует — : ShapeAdapter(InGeomRot, InCollisionShape) , CollisionShape(InCollisionShape)
67 Пустое тело функции.
```

<a id="sym-1319478"></a>

## FGeomSQAdditionalInputs::GetGeometry

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 70 · function

```
const FPhysicsGeometry * FGeomSQAdditionalInputs::GetGeometry() const
```

AST · строки 70–73

```
72 Возвращает &ShapeAdapter.GetGeometry()
```

<a id="sym-1319479"></a>

## FGeomSQAdditionalInputs::GetGeometryOrientation

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 75 · function

```
const FQuat * FGeomSQAdditionalInputs::GetGeometryOrientation() const
```

AST · строки 75–78

```
77 Возвращает &ShapeAdapter.GetGeomOrientation()
```

<a id="sym-1319480"></a>

## FGeomSQAdditionalInputs::GetCollisionShape

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 81 · function

```
const FCollisionShape * FGeomSQAdditionalInputs::GetCollisionShape() const
```

Применяет унарный оператор & к CollisionShape и возвращает результат.

AST · строки 81–84

```
83 Возвращает &CollisionShape
```

<a id="sym-1319481"></a>

## FGeomCollectionSQAdditionalInputs::FGeomCollectionSQAdditionalInputs

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 92 · function

```
FGeomCollectionSQAdditionalInputs::FGeomCollectionSQAdditionalInputs(const FPhysicsGeometryCollection & InCollection,const FQuat & InGeomRot)
```

AST · строки 92–96

```
93 Инициализирует — : Collection(InCollection) , GeomRot(InGeomRot)
95 Пустое тело функции.
```

<a id="sym-1319482"></a>

## FGeomCollectionSQAdditionalInputs::GetGeometry

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 98 · function

```
const FPhysicsGeometry * FGeomCollectionSQAdditionalInputs::GetGeometry() const
```

AST · строки 98–101

```
100 Возвращает &Collection.GetGeometry()
```

<a id="sym-1319483"></a>

## FGeomCollectionSQAdditionalInputs::GetGeometryOrientation

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 103 · function

```
const FQuat * FGeomCollectionSQAdditionalInputs::GetGeometryOrientation() const
```

Применяет унарный оператор & к GeomRot и возвращает результат.

AST · строки 103–106

```
105 Возвращает &GeomRot
```

<a id="sym-1319484"></a>

## FGeomCollectionSQAdditionalInputs::GetCollisionShape

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 108 · function

```
const FPhysicsGeometryCollection * FGeomCollectionSQAdditionalInputs::GetCollisionShape() const
```

Применяет унарный оператор & к Collection и возвращает результат.

AST · строки 108–111

```
110 Возвращает &Collection
```

<a id="sym-1319485"></a>

## FPhysicsGeometrySQAdditionalInputs::FPhysicsGeometrySQAdditionalInputs

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 119 · function

```
FPhysicsGeometrySQAdditionalInputs::FPhysicsGeometrySQAdditionalInputs(const FPhysicsGeometry & InGeometry,const FQuat & InGeomRot)
```

AST · строки 119–123

```
120 Инициализирует — : Collection(FChaosEngineInterface::GetGeometryCollection(InGeometry)) , GeomRot(InGeomRot)
122 Пустое тело функции.
```

<a id="sym-1319486"></a>

## FPhysicsGeometrySQAdditionalInputs::GetGeometry

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 125 · function

```
const FPhysicsGeometry * FPhysicsGeometrySQAdditionalInputs::GetGeometry() const
```

AST · строки 125–128

```
127 Возвращает &Collection.GetGeometry()
```

<a id="sym-1319487"></a>

## FPhysicsGeometrySQAdditionalInputs::GetGeometryOrientation

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 130 · function

```
const FQuat * FPhysicsGeometrySQAdditionalInputs::GetGeometryOrientation() const
```

Применяет унарный оператор & к GeomRot и возвращает результат.

AST · строки 130–133

```
132 Возвращает &GeomRot
```

<a id="sym-1319488"></a>

## FPhysicsGeometrySQAdditionalInputs::GetCollisionShape

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 135 · function

```
const FPhysicsGeometryCollection * FPhysicsGeometrySQAdditionalInputs::GetCollisionShape() const
```

Применяет унарный оператор & к Collection и возвращает результат.

AST · строки 135–138

```
137 Возвращает &Collection
```

<a id="sym-1319489"></a>

## FRaycastSQAdditionalInputs::GetGeometry

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 146 · function

```
const FPhysicsGeometry * FRaycastSQAdditionalInputs::GetGeometry() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–149

```
148 Возвращает nullptr
```

<a id="sym-1319490"></a>

## FRaycastSQAdditionalInputs::GetGeometryOrientation

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 151 · function

```
const FQuat * FRaycastSQAdditionalInputs::GetGeometryOrientation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 151–154

```
153 Возвращает nullptr
```

<a id="sym-1319491"></a>

## FRaycastSQAdditionalInputs::GetCollisionShape

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 156 · function

```
const FCollisionShape * FRaycastSQAdditionalInputs::GetCollisionShape() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 156–159

```
158 Возвращает nullptr
```

<a id="sym-1319492"></a>

## GeomToSQInputs

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 170 · function

```
TGeomSQInputs<GeomType> GeomToSQInputs(const GeomType & Geom,const FQuat & Rot)
```

AST · строки 170–185

```
172 Операция — static_assert(!std::is_same_v<TGeomSQInputs<GeomType>, void>, "Invalid geometry passed to SQ.");
173 Если (std::is_same_v<GeomType, FPhysicsGeometryCollection>)
175   Возвращает FGeomCollectionSQAdditionalInputs(Geom, Rot)
177 Иначе
177   Если (std::is_same_v<GeomType, FPhysicsGeometry>)
179     Возвращает FPhysicsGeometrySQAdditionalInputs(Geom, Rot)
181   Иначе
181     Если (std::is_same_v<GeomType, FCollisionShape>)
183       Возвращает FGeomSQAdditionalInputs(Geom, Rot)
```

<a id="sym-1319493"></a>

## BuildQueryShape

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 187 · function

```
bool BuildQueryShape(const FCollisionShape & CollisionShape,Chaos::FQueryShape & OutQueryShape)
```

AST · строки 187–191

```
189 Записывает в OutQueryShape.CollisionShape значение CollisionShape
190 Возвращает true
```

<a id="sym-1319494"></a>

## BuildQueryShape

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 193 · function

```
bool BuildQueryShape(const FPhysicsGeometryCollection & GeometryCollection,Chaos::FQueryShape & OutQueryShape)
```

AST · строки 193–241

```
195 Объявляет — ECollisionShapeType ShapeType = GeometryCollection.GetType();
196 Выбор ветви — switch (ShapeType)
198   Ветка ECollisionShapeType::Box
200     Объявляет — const Chaos::TBox<Chaos::FReal, 3>& Box = GeometryCollection.GetBoxGeometry();
201     Записывает в OutQueryShape.CollisionShape значение FCollisionShape::MakeBox(Box.Extents() * 0.5f)
202     Возвращает true
204   Ветка ECollisionShapeType::Sphere
206     Объявляет — const Chaos::FSphere& Sphere = GeometryCollection.GetSphereGeometry();
207     Записывает в OutQueryShape.CollisionShape значение FCollisionShape::MakeSphere(Sphere.GetRadiusf())
208     Возвращает true
210   Ветка ECollisionShapeType::Capsule
212     Объявляет — const Chaos::FCapsule& Capsule = GeometryCollection.GetCapsuleGeometry();
213     Объявляет — const float Radius = Capsule.GetRadiusf();
214     Объявляет — const float HalfHeight = Capsule.GetHeightf() * 0.5f;
217     Объявляет — const float FullHalfHeight = HalfHeight + Radius;
218     Записывает в OutQueryShape.CollisionShape значение FCollisionShape::MakeCapsule(Radius, FullHalfHeight)
219     Возвращает true
221   Ветка ECollisionShapeType::Convex
223     Объявляет — FMemoryWriter MemoryWriter(OutQueryShape.ConvexData);
224     Объявляет — Chaos::FChaosArchive Writer(MemoryWriter);
226     Объявляет — const Chaos::FImplicitObject& Geometry = GeometryCollection.GetGeometry();
227     Объявляет — Chaos::FImplicitObjectPtr CopiedGeometryPtr = Geometry.CopyGeometry();
228     Объявляет — Chaos::FImplicitObject& CopiedGeometry = *CopiedGeometryPtr;
230     Вызывает Chaos::FImplicitObject::SerializationFactory(Writer, &CopiedGeometry)
231     Вызывает CopiedGeometry.Serialize(Writer)
232     Записывает в OutQueryShape.LocalBoundingBox значение CopiedGeometry.BoundingBox()
233     Возвращает true
235   Ветка default
237     Вызывает UE_LOGF(LogChaos, Warning, "PhysicsQueryHandler: Invalid shape type. Shape type %d is not yet supported", (int)ShapeType)
240 Возвращает false
```

<a id="sym-1319495"></a>

## ConvertToConvex

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 243 · function

```
void ConvertToConvex(const Chaos::FQueryShape & QueryShape,Chaos::FImplicitObjectPtr & OutConvex)
```

AST · строки 243–252

```
245 Вызывает ensure(QueryShape.IsConvexShape())
247 Объявляет — FMemoryReader MemoryReader(QueryShape.ConvexData);
248 Объявляет — Chaos::FChaosArchive Reader(MemoryReader);
250 Записывает в OutConvex значение Chaos::FImplicitObject::SerializationFactory(Reader, nullptr)
251 Вызывает OutConvex->Serialize(Reader)
```

<a id="sym-1319496"></a>

## TSQTraits::GetNumHits

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 265 · function

```
TEnableIf<T==ESingleMultiOrTest::Multi,int32>::Type TSQTraits::GetNumHits(const HitBufferType & HitBuffer)
```

Возвращает результат HitBuffer.GetNumHits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает HitBuffer.GetNumHits()
```

<a id="sym-1319497"></a>

## TSQTraits::GetNumHits

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 272 · function

```
TEnableIf<T!=ESingleMultiOrTest::Multi,int32>::Type TSQTraits::GetNumHits(const HitBufferType & HitBuffer)
```

AST · строки 272–275

```
274 Возвращает GetHasBlock(HitBuffer) ? 1 : 0
```

<a id="sym-1319498"></a>

## TSQTraits::GetHits

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 279 · function

```
TEnableIf<T==ESingleMultiOrTest::Multi,HitType * >::Type TSQTraits::GetHits(HitBufferType & HitBuffer)
```

Возвращает результат HitBuffer.GetHits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает HitBuffer.GetHits()
```

<a id="sym-1319499"></a>

## TSQTraits::GetHits

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 286 · function

```
TEnableIf<T!=ESingleMultiOrTest::Multi,HitType * >::Type TSQTraits::GetHits(HitBufferType & HitBuffer)
```

Возвращает результат GetBlock с аргументами HitBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает GetBlock(HitBuffer)
```

<a id="sym-1319500"></a>

## TSQTraits::SceneTrace

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 293 · function

```
TEnableIf<T==ESweepOrRay::Raycast,void>::Type TSQTraits::SceneTrace(const AccelContainerType & Container,const GeomInputsType & GeomInputs,const FVector & Dir,float DeltaMag,const FTransform & StartTM,HitBufferType & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

AST · строки 293–296

```
295 Вызывает Chaos::Private::LowLevelRaycast(Container, StartTM.GetLocation(), Dir, DeltaMag, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1319501"></a>

## TSQTraits::SceneTrace

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 300 · function

```
TEnableIf<T==ESweepOrRay::Sweep,void>::Type TSQTraits::SceneTrace(const AccelContainerType & Container,const GeomInputsType & GeomInputs,const FVector & Dir,float DeltaMag,const FTransform & StartTM,HitBufferType & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

AST · строки 300–303

```
302 Вызывает Chaos::Private::LowLevelSweep(Container, *GeomInputs.GetGeometry(), StartTM, Dir, DeltaMag, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1319502"></a>

## TSQTraits::ResetOutHits

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 305 · function

```
void TSQTraits::ResetOutHits(TArray<FHitResult> & OutHits,const FVector & Start,const FVector & End)
```

Передаёт управление OutHits.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает OutHits.Reset()
```

<a id="sym-1319503"></a>

## TSQTraits::ResetOutHits

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 310 · function

```
void TSQTraits::ResetOutHits(FHitResult & OutHit,const FVector & Start,const FVector & End)
```

AST · строки 310–315

```
312 Записывает в OutHit значение FHitResult()
313 Записывает в OutHit.TraceStart значение Start
314 Записывает в OutHit.TraceEnd значение End
```

<a id="sym-1319504"></a>

## TSQTraits::DrawTraces

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 317 · function

```
void TSQTraits::DrawTraces(const UWorld * World,const FVector & Start,const FVector & End,const FPhysicsGeometry * PGeom,const FQuat * PGeomRot,const TArray<FHitResult> & Hits)
```

AST · строки 317–327

```
319 Если (IsRay())
321   Вызывает DrawLineTraces(World, Start, End, Hits, DebugLineLifetime)
323 Иначе
325   Вызывает DrawGeomSweeps(World, Start, End, *PGeom, *PGeomRot, Hits, DebugLineLifetime)
```

<a id="sym-1319505"></a>

## TSQTraits::DrawTraces

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 329 · function

```
void TSQTraits::DrawTraces(const UWorld * World,const FVector & Start,const FVector & End,const FPhysicsGeometry * PGeom,const FQuat * GeomRotation,const FHitResult & Hit)
```

AST · строки 329–335

```
331 Объявляет — TArray<FHitResult> Hits;
332 Вызывает Hits.Add(Hit)
334 Вызывает DrawTraces(World, Start, End, PGeom, GeomRotation, Hits)
```

<a id="sym-1319506"></a>

## TSQTraits::CaptureTraces

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 338 · function

```
void TSQTraits::CaptureTraces(const UWorld * World,const FVector & Start,const FVector & End,const GeomInputsType & GeomInputs,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,const TArray<FHitResult> & Hits,bool bHaveBlockingHit,double StartTime)
```

AST · строки 338–351

```
340 Ветка препроцессора — #if ENABLE_COLLISION_ANALYZER
341   Объявляет — ECAQueryMode::Type QueryMode = IsMulti() ? ECAQueryMode::Multi : (IsSingle() ? ECAQueryMode::Single : ECAQueryMode::Test);
342   Если (IsRay())
344     Вызывает CAPTURERAYCAST(World, Start, End, QueryMode, TraceChannel, Params, ResponseParams, ObjectParams, Hits)
346   Иначе
348     Вызывает CAPTUREGEOMSWEEP(World, Start, End, *GeomInputs.GetGeometryOrientation(), QueryMode, *GeomInputs.GetCollisionShape(), TraceChannel, Params, ResponseParams, ObjectParams, Hits)
```

<a id="sym-1319507"></a>

## TSQTraits::CaptureTraces

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 354 · function

```
void TSQTraits::CaptureTraces(const UWorld * World,const FVector & Start,const FVector & End,const GeomInputsType & GeomInputs,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,const FHitResult & Hit,bool bHaveBlockingHit,double StartTime)
```

AST · строки 354–362

```
356 Объявляет — TArray<FHitResult> Hits;
357 Если (bHaveBlockingHit)
359   Вызывает Hits.Add(Hit)
361 Вызывает CaptureTraces(World, Start, End, GeomInputs, TraceChannel, Params, ResponseParams, ObjectParams, Hits, bHaveBlockingHit, StartTime)
```

<a id="sym-1319508"></a>

## TSQTraits::GetHitFlags

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 364 · function

```
EHitFlags TSQTraits::GetHitFlags()
```

AST · строки 364–388

```
366 Если (IsTest())
368   Возвращает EHitFlags::None
370 Иначе
372   Если (IsRay())
374     Возвращает EHitFlags::Position | EHitFlags::Normal | EHitFlags::Distance | EHitFlags::MTD | EHitFlags::FaceIndex
376   Иначе
378     Если (IsSingle())
380       Возвращает EHitFlags::Position | EHitFlags::Normal | EHitFlags::Distance | EHitFlags::MTD
382     Иначе
384       Возвращает EHitFlags::Position | EHitFlags::Normal | EHitFlags::Distance | EHitFlags::MTD | EHitFlags::FaceIndex
```

<a id="sym-1319509"></a>

## TSQTraits::GetQueryFlags

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 390 · function

```
EQueryFlags TSQTraits::GetQueryFlags()
```

AST · строки 390–411

```
392 Если (IsRay())
394   Возвращает (IsTest() ? (EQueryFlags::PreFilter | EQueryFlags::AnyHit) : EQueryFlags::PreFilter)
396 Иначе
398   Если (IsTest())
400     Возвращает (EQueryFlags::PreFilter | EQueryFlags::PostFilter | EQueryFlags::AnyHit)
402   Иначе
402     Если (IsSingle())
404       Возвращает EQueryFlags::PreFilter
406     Иначе
408       Возвращает (EQueryFlags::PreFilter | EQueryFlags::PostFilter)
```

<a id="sym-1319510"></a>

## TSQTraits::IsSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 414 · function

```
bool TSQTraits::IsSingle()
```

Результат определяет оператор == для левого операнда SingleMultiOrTest и правого операнда ESingleMultiOrTest::Single.

AST · строки 414–414

```
414 Возвращает SingleMultiOrTest == ESingleMultiOrTest::Single
```

<a id="sym-1319511"></a>

## TSQTraits::IsTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 417 · function

```
bool TSQTraits::IsTest()
```

Результат определяет оператор == для левого операнда SingleMultiOrTest и правого операнда ESingleMultiOrTest::Test.

AST · строки 417–417

```
417 Возвращает SingleMultiOrTest == ESingleMultiOrTest::Test
```

<a id="sym-1319512"></a>

## TSQTraits::IsMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 420 · function

```
bool TSQTraits::IsMulti()
```

Результат определяет оператор == для левого операнда SingleMultiOrTest и правого операнда ESingleMultiOrTest::Multi.

AST · строки 420–420

```
420 Возвращает SingleMultiOrTest == ESingleMultiOrTest::Multi
```

<a id="sym-1319513"></a>

## TSQTraits::IsRay

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 423 · function

```
bool TSQTraits::IsRay()
```

Результат определяет оператор == для левого операнда GeometryQuery и правого операнда ESweepOrRay::Raycast.

AST · строки 423–423

```
423 Возвращает GeometryQuery == ESweepOrRay::Raycast
```

<a id="sym-1319514"></a>

## TSQTraits::IsSweep

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 426 · function

```
bool TSQTraits::IsSweep()
```

Результат определяет оператор == для левого операнда GeometryQuery и правого операнда ESweepOrRay::Sweep.

AST · строки 426–426

```
426 Возвращает GeometryQuery == ESweepOrRay::Sweep
```

<a id="sym-1319515"></a>

## TSQTraits::IsExternalData

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 429 · function

```
bool TSQTraits::IsExternalData()
```

AST · строки 429–429

```
429 Возвращает std::is_base_of_v<ChaosInterface::FActorShape, InHitType>
```

<a id="sym-1319516"></a>

## GetThreadQueryContext

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 435 · function

```
EThreadQueryContext GetThreadQueryContext(const Chaos::FPhysicsSolver & Solver)
```

AST · строки 435–457

```
437 Если (Solver.IsGameThreadFrozen())
440   Если (IsInGameThread() || IsInParallelGameThread())
443     Возвращает EThreadQueryContext::PTDataWithGTObjects
445   Иначе
448     Возвращает EThreadQueryContext::GTData
451 Иначе
455   Возвращает EThreadQueryContext::GTData
```

<a id="sym-1319517"></a>

## FDefaultAccelContainer::HasAccelerationStructureOverride

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 467 · function

```
bool FDefaultAccelContainer::HasAccelerationStructureOverride()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 467–470

```
469 Возвращает false
```

<a id="sym-1319518"></a>

## FOverrideAccelContainer::FOverrideAccelContainer

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 476 · function

```
FOverrideAccelContainer::FOverrideAccelContainer(const AccelType & InSpatialAcceleration)
```

AST · строки 476–478

```
477 Инициализирует — : SpatialAcceleration(InSpatialAcceleration)
478 Пустое тело функции.
```

<a id="sym-1319519"></a>

## FOverrideAccelContainer::HasAccelerationStructureOverride

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 480 · function

```
bool FOverrideAccelContainer::HasAccelerationStructureOverride()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 480–483

```
482 Возвращает true
```

<a id="sym-1319520"></a>

## FOverrideAccelContainer::GetSpatialAcceleration

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 485 · function

```
const AccelType & FOverrideAccelContainer::GetSpatialAcceleration() const
```

Границы Ctags · строки 485–488

```
487 Возвращает SpatialAcceleration
```

<a id="sym-1319521"></a>

## TSceneCastCommonImpWithRetryRequest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 495 · function

```
bool TSceneCastCommonImpWithRetryRequest(const UWorld * World,typename Traits::OutHitsType & OutHits,const GeomInputsType & GeomInputs,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer,bool & bOutRequestRetry,FCollisionQueryParams & OutRetryParams)
```

AST · строки 495–746

```
497 Объявляет — using namespace ChaosInterface;
498 Записывает в bOutRequestRetry значение false
500 Объявляет — FScopeCycleCounter Counter(Params.StatId);
501 Вызывает STARTQUERYTIMER()
503 Если (!Traits::IsTest())
505   Вызывает Traits::ResetOutHits(OutHits, Start, End)
509 Объявляет — bool bHaveBlockingHit = false;
511 Объявляет — FVector Delta = End - Start;
512 Объявляет — float DeltaSize = Delta.Size();
513 Объявляет — float DeltaMag = FMath::IsNearlyZero(DeltaSize) ? 0.f : DeltaSize;
514 Объявляет — float MinBlockingDistance = DeltaMag;
515 Если (Traits::IsSweep() || DeltaMag > 0.f)
518   Вызывает CA_SUPPRESS(6326)
519   Объявляет — const Chaos::Filter::FQueryFilterData QueryFilterData = CreateChaosQueryFilterData(TraceChannel, Params.bTraceComplex, ResponseParams.CollisionResponse, Params, ObjectParams, Traits::SingleMultiOrTest == ESingleMultiOrTest::Multi);
521   Вызывает CA_SUPPRESS(6326)
522   Объявляет — FCollisionQueryFilterCallback QueryCallback(Params, Traits::GeometryQuery == ESweepOrRay::Sweep);
524   Вызывает CA_SUPPRESS(6326)
525   Если (Traits::SingleMultiOrTest != ESingleMultiOrTest::Multi)
527     Записывает в QueryCallback.bIgnoreTouches значение true
530   Объявляет — typename Traits::HitBufferType HitBufferSync;
532   Объявляет — bool bBlockingHit = false;
533   Объявляет — const FVector Dir = DeltaMag > 0.f ? (Delta / DeltaMag) : FVector(1, 0, 0);
534   Объявляет — const FTransform StartTM = Traits::IsRay() ? FTransform(Start) : FTransform(*GeomInputs.GetGeometryOrientation(), Start);
536   Объявляет — FQueryDebugParams DebugParams;
537   Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
538     Записывает в DebugParams.bDebugQuery значение Params.bDebugQuery
542   Объявляет — FPhysScene& PhysScene = *World->GetPhysicsScene();
544   Объявляет — FScopedSceneReadLock SceneLocks(PhysScene);
546   Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonParams(QueryCallback, QueryFilterData, Traits::GetQueryFlags(), DebugParams);
547   Объявляет — FScopedSQHitchRepeater<decltype(HitBufferSync)> HitchRepeater(HitBufferSync, QueryCallback, FHitchDetectionInfo(Start, End, TraceChannel, Params));
548   Тело цикла — do
550     Если (AccelContainerType::HasAccelerationStructureOverride())
552       Вызывает Traits::SceneTrace(AccelContainer.GetSpatialAcceleration(), GeomInputs, Dir, DeltaMag, StartTM, HitchRepeater.GetBuffer(), Traits::GetHitFlags(), CommonParams)
554     Иначе
556       Вызывает Traits::SceneTrace(PhysScene, GeomInputs, Dir, DeltaMag, StartTM, HitchRepeater.GetBuffer(), Traits::GetHitFlags(), CommonParams)
548   Условие продолжения — (HitchRepeater.RepeatOnHitch())
562   Объявляет — const int32 NumHits = Traits::GetNumHits(HitBufferSync);
564   Если (NumHits > 0 && GetHasBlock(HitBufferSync))
566     Записывает в bBlockingHit значение true
567     Записывает в MinBlockingDistance значение GetDistance(Traits::GetHits(HitBufferSync)[NumHits - 1])
569   Если (NumHits > 0 && !Traits::IsTest())
571     Объявляет — bool bSuccess = ConvertTraceResults(bBlockingHit, World, NumHits, Traits::GetHits(HitBufferSync), DeltaMag, QueryFilterData, OutHits, Start, End, GeomInputs.GetGeometry(), StartTM, MinBlockingDistance, Params.bReturnFaceIndex, Params.bReturnPhysicalMaterial) == EConvertQueryResult::Valid;
573     Если (!bSuccess)
576       Вызывает UE_LOGF(LogCollision, Error, "%ls%ls resulted in a NaN/INF in PHit!", Traits::IsRay() ? TEXT("Raycast") : TEXT("Sweep"), Traits::IsMulti() ? TEXT("Multi") : (Traits::IsSingle() ? TEXT("Single") : TEXT("Test")))
577       Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
578         Вызывает UE_LOGF(LogCollision, Error, "--------TraceChannel : %d", (int32)TraceChannel)
579         Вызывает UE_LOGF(LogCollision, Error, "--------Start : %ls", *Start.ToString())
580         Вызывает UE_LOGF(LogCollision, Error, "--------End : %ls", *End.ToString())
581         Если (Traits::IsSweep())
583           Вызывает UE_LOGF(LogCollision, Error, "--------GeomRotation : %ls", *(GeomInputs.GetGeometryOrientation()->ToString()))
585         Вызывает UE_LOGF(LogCollision, Error, "--------%ls", *Params.ToString())
591     Если (Traits::IsExternalData())
593       Объявляет — auto DoClusterUnionTrace = [&GeomInputs, &Start, &End, TraceChannel, &Params, &ResponseParams, &ObjectParams](const FHitResult& OriginalHit, auto& NewHit) { FClusterUnionHit Result; #if !UE_WITH_REMOTE_OBJECT_HANDLE if (UClusterUnionComponent* ClusterUnion = Cast<UClusterUnionComponent>(OriginalHit.GetComponent())) { Result.bIsClusterUnion = true; if constexpr (Traits::IsRay()) { Result.bHit = ClusterUnion->LineTraceComponent(NewHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams); } else { Result.bHit = ClusterUnion->SweepComponent(NewHit, Start, End, *GeomInputs.GetGeometryOrientation(), *GeomInputs.GetGeometry(), TraceChannel, Params, ResponseParams, ObjectParams); } } #endif return Result; };
614       Если (bSuccess && Params.bTraceIntoSubComponents)
616         Если (Traits::IsMulti())
618           Объявляет — const bool bHadBlockingHit = bBlockingHit;
619           Объявляет — TArray<FHitResult> AllNewHits;
620           Объявляет — TArray<int32> ClusterUnionIndices;
621           Объявляет — TArray<AActor*, TInlineAllocator<1>> ClusterUnionActorsToIgnoreIfRetry;
622           Записывает в bBlockingHit значение false
623           Объявляет — bool bResortHits = false;
625           Цикл — for (int32 Index = 0; Index < OutHits.Num(); ++Index)
627             Объявляет — TArray<FHitResult> NewHit;
628             Объявляет — FClusterUnionHit ClusterUnionHit = DoClusterUnionTrace(OutHits[Index], NewHit);
629             Если (ClusterUnionHit.bIsClusterUnion)
631               Если (Params.bReplaceHitWithSubComponents || !ClusterUnionHit.bHit)
633                 Вызывает ClusterUnionIndices.Add(Index)
636               Если (ClusterUnionHit.bHit)
638                 Записывает в bBlockingHit значение true
639                 Вызывает AllNewHits.Append(NewHit)
641               Иначе
641                 Если (OutHits[Index].bBlockingHit)
645                   Вызывает ClusterUnionActorsToIgnoreIfRetry.Add(OutHits[Index].GetActor())
648             Иначе
650               Обновляет bBlockingHit операцией |= с OutHits[Index].bBlockingHit
654           Если (bHadBlockingHit && !bBlockingHit)
658             Вызывает Traits::ResetOutHits(OutHits, Start, End)
659             Записывает в OutRetryParams значение Params
660             Перебор — for (AActor* IgnoreActor : ClusterUnionActorsToIgnoreIfRetry)
662               Вызывает OutRetryParams.AddIgnoredActor(IgnoreActor)
664             Записывает в bOutRequestRetry значение true
665             Возвращает false
667           Иначе
669             Цикл — for (int32 Index = ClusterUnionIndices.Num() - 1; Index >= 0; --Index)
672               Вызывает OutHits.RemoveAtSwap(ClusterUnionIndices[Index], EAllowShrinking::No)
673               Записывает в bResortHits значение true
676             Если (Params.bReplaceHitWithSubComponents)
678               Вызывает OutHits.Append(AllNewHits)
679               Записывает в bResortHits значение true
683           Если (bResortHits)
685             Вызывает OutHits.Sort(FCompareFHitResultTime())
688         Иначе
690           Объявляет — FHitResult NewHit;
691           Объявляет — FClusterUnionHit ClusterUnionHit = DoClusterUnionTrace(OutHits, NewHit);
692           Если (ClusterUnionHit.bIsClusterUnion)
694             Записывает в bBlockingHit значение ClusterUnionHit.bHit
695             Если (ClusterUnionHit.bHit)
697               Если (Params.bReplaceHitWithSubComponents)
699                 Записывает в OutHits значение NewHit
702             Иначе
702               Если (AActor* ClusterUnionActor = OutHits.GetActor())
708                 Записывает в OutRetryParams значение Params
710                 Объявляет — const Chaos::Filter::FInstanceData& FilterInstanceData = Traits::GetHits(HitBufferSync)->Shape->GetFilterInstanceData();
711                 Объявляет — uint32 ActorIDFromShape = FilterInstanceData.GetOwnerId();
712                 Вызывает OutRetryParams.AddIgnoredActor(ActorIDFromShape)
713                 Если (ActorIDFromShape != ClusterUnionActor->GetUniqueID())
715                   Вызывает UE_LOGF(LogChaos, Warning, "TSceneCastCommonImpWithRetryRequest: Incorrect Shape Actor ID detected")
717                 Записывает в bOutRequestRetry значение true
718                 Возвращает false
720               Иначе
722                 Вызывает Traits::ResetOutHits(OutHits, Start, End)
730   Записывает в bHaveBlockingHit значение bBlockingHit
734 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
735   Если (World->DebugDrawSceneQueries(Params.TraceTag))
737     Вызывает Traits::DrawTraces(World, Start, End, GeomInputs.GetGeometry(), GeomInputs.GetGeometryOrientation(), OutHits)
741 Ветка препроцессора — #if ENABLE_COLLISION_ANALYZER
742   Вызывает Traits::CaptureTraces(World, Start, End, GeomInputs, TraceChannel, Params, ResponseParams, ObjectParams, OutHits, bHaveBlockingHit, StartTime)
745 Возвращает bHaveBlockingHit
```

<a id="sym-1319522"></a>

## TSceneCastCommonImpWithRetryRequest::__anon257e9cb70102

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 594 · function

```
TSceneCastCommonImpWithRetryRequest::__anon257e9cb70102(const FHitResult& OriginalHit, auto& NewHit)
```

Лямбда AST · строки 594–613

```
593 Захват лямбды — [&GeomInputs, &Start, &End, TraceChannel, &Params, &ResponseParams, &ObjectParams]
595 Объявляет — FClusterUnionHit Result;
597 Ветка препроцессора — #if !UE_WITH_REMOTE_OBJECT_HANDLE
598   Если (UClusterUnionComponent* ClusterUnion = Cast<UClusterUnionComponent>(OriginalHit.GetComponent()))
600     Записывает в Result.bIsClusterUnion значение true
601     Если (Traits::IsRay())
603       Записывает в Result.bHit значение ClusterUnion->LineTraceComponent(NewHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
605     Иначе
607       Записывает в Result.bHit значение ClusterUnion->SweepComponent(NewHit, Start, End, *GeomInputs.GetGeometryOrientation(), *GeomInputs.GetGeometry(), TraceChannel, Params, ResponseParams, ObjectParams)
612 Возвращает Result
```

<a id="sym-1319523"></a>

## TSceneCastCommonImp

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 749 · function

```
bool TSceneCastCommonImp(const UWorld * World,typename Traits::OutHitsType & OutHits,const GeomInputsType & GeomInputs,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer)
```

AST · строки 749–776

```
751 Объявляет — bool bRequestRetry = true;
752 Объявляет — bool bReturnResult = false;
753 Объявляет — FCollisionQueryParams RetryParams;
756 Объявляет — constexpr bool bIsRetryQuery = false;
757 Вызывает CVD_TRACE_SCOPED_SCENE_QUERY_HELPER(World, GeomInputs.GetGeometry(), FTransform(GeomInputs.GetGeometryOrientation() ? *GeomInputs.GetGeometryOrientation() : FQuat::Identity, Start), End, TraceChannel, Params, ResponseParams, ObjectParams, Traits::IsSweep() ? EChaosVDSceneQueryType::Sweep : EChaosVDSceneQueryType::RayCast, static_cast<EChaosVDSceneQueryMode>(Traits::SingleMultiOrTest), bIsRetryQuery)
758 Записывает в bReturnResult значение TSceneCastCommonImpWithRetryRequest<Traits, GeomInputsType, AccelContainerType>(World, OutHits, GeomInputs, Start, End, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer, bRequestRetry, RetryParams)
761 Объявляет — int InfiniteLoopProtection = 10;
762 Цикл с условием — while (bRequestRetry && InfiniteLoopProtection > 0)
764   Вызывает CVD_TRACE_SCOPED_SCENE_QUERY_HELPER(World, GeomInputs.GetGeometry(), FTransform(GeomInputs.GetGeometryOrientation() ? *GeomInputs.GetGeometryOrientation() : FQuat::Identity, Start), End, TraceChannel, Params, ResponseParams, ObjectParams, Traits::IsSweep() ? EChaosVDSceneQueryType::Sweep : EChaosVDSceneQueryType::RayCast, static_cast<EChaosVDSceneQueryMode>(Traits::SingleMultiOrTest), bRequestRetry)
765   Записывает в bReturnResult значение TSceneCastCommonImpWithRetryRequest<Traits, GeomInputsType, AccelContainerType>(World, OutHits, GeomInputs, Start, End, TraceChannel, RetryParams, ResponseParams, ObjectParams, AccelContainer, bRequestRetry, RetryParams)
766   Операция — InfiniteLoopProtection--
769 Если (InfiniteLoopProtection <= 0)
771   Вызывает UE_LOGF(LogChaos, Warning, "TSceneCastCommonImp: Potential Infinite Loop Detected")
772   Записывает в bReturnResult значение false
775 Возвращает bReturnResult
```

<a id="sym-1319524"></a>

## TraceCommonImp

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 780 · function

```
bool TraceCommonImp(const EThreadQueryContext ThreadContext,const UWorld * World,OutHitsType & OutHits,const GeomInputsType & GeomInputs,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer)
```

AST · строки 780–793

```
782 Объявляет — using namespace ChaosInterface;
783 Операция — using Traits = TSQTraits<HitType, SweepOrRay, SingleMultiOrTest>;
784 Операция — using PTTraits = TSQTraits<PTHitType, SweepOrRay, SingleMultiOrTest>;
785 Если (ThreadContext == EThreadQueryContext::GTData)
787   Возвращает TSceneCastCommonImp<Traits, GeomInputsType>(World, OutHits, GeomInputs, Start, End, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
789 Иначе
791   Возвращает TSceneCastCommonImp<PTTraits, GeomInputsType>(World, OutHits, GeomInputs, Start, End, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
```

<a id="sym-1319525"></a>

## TraceCommonImp

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 797 · function

```
bool TraceCommonImp(const EThreadQueryContext ThreadContext,const UWorld * World,OutHitsType & OutHits,const GeomInputsType & GeomInputs,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer)
```

AST · строки 797–808

```
799 Объявляет — using namespace ChaosInterface;
800 Если (SweepOrRay == ESweepOrRay::Raycast)
802   Возвращает TraceCommonImp<FRaycastHit, FPTRaycastHit, SweepOrRay, SingleMultiOrTest>(ThreadContext, World, OutHits, GeomInputs, Start, End, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
804 Иначе
806   Возвращает TraceCommonImp<FSweepHit, FPTSweepHit, SweepOrRay, SingleMultiOrTest>(ThreadContext, World, OutHits, GeomInputs, Start, End, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
```

<a id="sym-1319526"></a>

## RaycastWithQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 811 · function

```
bool RaycastWithQueryHandler(UPhysicsQueryHandler & QueryHandler,const EThreadQueryContext ThreadContext,const UWorld * World,OutHitsType & OutHits,const GeomInputsType & GeomInputs,const FVector Start,const FVector End,const Chaos::FCommonQueryData & CommonData)
```

AST · строки 811–833

```
813 Операция — static_assert(std::is_same_v<GeomInputsType, FRaycastSQAdditionalInputs>, "Invalid GeomInputs passed to Raycast Query.");
815 Объявляет — Chaos::FRayQueryData RayData { .Start = Start, .End = End, };
820 Если (SingleMultiOrTest == ESingleMultiOrTest::Test)
822   Возвращает QueryHandler.RaycastTest(ThreadContext, World, RayData, CommonData, OutHits)
824 Иначе
824   Если (SingleMultiOrTest == ESingleMultiOrTest::Single)
826     Возвращает QueryHandler.RaycastSingle(ThreadContext, World, RayData, CommonData, OutHits)
828   Иначе
830     Операция — static_assert(SingleMultiOrTest == ESingleMultiOrTest::Multi);
831     Возвращает QueryHandler.RaycastMulti(ThreadContext, World, RayData, CommonData, OutHits)
```

<a id="sym-1319527"></a>

## SweepWithQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 836 · function

```
bool SweepWithQueryHandler(UPhysicsQueryHandler & QueryHandler,const EThreadQueryContext ThreadContext,const UWorld * World,OutHitsType & OutHits,const Chaos::FQueryShape & QueryShape,const FQuat & GeomRot,const FVector Start,const FVector End,const Chaos::FCommonQueryData & CommonData)
```

AST · строки 836–858

```
838 Объявляет — Chaos::FSweepQueryData SweepData { .Start = Start, .End = End, .QueryShape = QueryShape, .GeomRot = GeomRot, };
845 Если (SingleMultiOrTest == ESingleMultiOrTest::Test)
847   Возвращает QueryHandler.SweepTest(ThreadContext, World, SweepData, CommonData, OutHits)
849 Иначе
849   Если (SingleMultiOrTest == ESingleMultiOrTest::Single)
851     Возвращает QueryHandler.SweepSingle(ThreadContext, World, SweepData, CommonData, OutHits)
853   Иначе
855     Операция — static_assert(SingleMultiOrTest == ESingleMultiOrTest::Multi);
856     Возвращает QueryHandler.SweepMulti(ThreadContext, World, SweepData, CommonData, OutHits)
```

<a id="sym-1319528"></a>

## SweepWithQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 861 · function

```
bool SweepWithQueryHandler(UPhysicsQueryHandler & QueryHandler,const EThreadQueryContext ThreadContext,const UWorld * World,OutHitsType & OutHits,const FGeomSQAdditionalInputs & GeomInputs,const FVector Start,const FVector End,const Chaos::FCommonQueryData & CommonData)
```

AST · строки 861–869

```
863 Объявляет — Chaos::FQueryShape QueryShape;
864 Если (BuildQueryShape(GeomInputs.CollisionShape, QueryShape))
866   Возвращает SweepWithQueryHandler<SingleMultiOrTest>(QueryHandler, ThreadContext, World, OutHits, QueryShape, *GeomInputs.GetGeometryOrientation(), Start, End, CommonData)
868 Возвращает false
```

<a id="sym-1319529"></a>

## SweepWithQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 872 · function

```
bool SweepWithQueryHandler(UPhysicsQueryHandler & QueryHandler,const EThreadQueryContext ThreadContext,const UWorld * World,OutHitsType & OutHits,const FGeomCollectionSQAdditionalInputs & GeomInputs,const FVector Start,const FVector End,const Chaos::FCommonQueryData & CommonData)
```

AST · строки 872–880

```
874 Объявляет — Chaos::FQueryShape QueryShape;
875 Если (BuildQueryShape(GeomInputs.Collection, QueryShape))
877   Возвращает SweepWithQueryHandler<SingleMultiOrTest>(QueryHandler, ThreadContext, World, OutHits, QueryShape, *GeomInputs.GetGeometryOrientation(), Start, End, CommonData)
879 Возвращает false
```

<a id="sym-1319530"></a>

## TSceneCastCommon

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 883 · function

```
bool TSceneCastCommon(const UWorld * World,OutHitsType & OutHits,const GeomInputsType & GeomInputs,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer=FDefaultAccelContainer{})
```

AST · строки 883–922

```
885 Если ((World == NULL) || (World->GetPhysicsScene() == NULL))
887   Возвращает false
890 Объявляет — const EThreadQueryContext ThreadContext = GetThreadQueryContext(*World->GetPhysicsScene()->GetSolver());
892 Если (AccelContainerType::HasAccelerationStructureOverride())
894   Возвращает TraceCommonImp<SweepOrRay, SingleMultiOrTest>(ThreadContext, World, OutHits, GeomInputs, Start, End, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
896 Иначе
898   Объявляет — UPhysicsQueryHandler* QueryHandler = World->PhysicsQueryHandler;
899   Если (GetIgnoreQueryHandler() || QueryHandler == nullptr)
901     Возвращает TraceCommonImp<SweepOrRay, SingleMultiOrTest>(ThreadContext, World, OutHits, GeomInputs, Start, End, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
903   Иначе
905     Объявляет — Chaos::FCommonQueryData CommonData { .TraceChannel = TraceChannel, .Params = Params, .ResponseParams = ResponseParams, .ObjectParams = ObjectParams, };
912     Если (SweepOrRay == ESweepOrRay::Raycast)
914       Возвращает RaycastWithQueryHandler<SingleMultiOrTest>(*QueryHandler, ThreadContext, World, OutHits, GeomInputs, Start, End, CommonData)
916     Иначе
918       Возвращает SweepWithQueryHandler<SingleMultiOrTest>(*QueryHandler, ThreadContext, World, OutHits, GeomInputs, Start, End, CommonData)
```

<a id="sym-1319531"></a>

## FGenericPhysicsInterface::RaycastTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 927 · function

```
bool FGenericPhysicsInterface::RaycastTest(const UWorld * World,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 927–938

```
929 Объявляет — using namespace ChaosInterface;
931 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
932 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_RaycastAny)
933 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, RaycastTest)
935 Объявляет — FHitResult DummyHit(NoInit);
937 Возвращает TSceneCastCommon<ESweepOrRay::Raycast, ESingleMultiOrTest::Test>(World, DummyHit, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319532"></a>

## FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 941 · function

```
bool FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastTest(const AccelType & Accel,const UWorld * World,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 941–952

```
943 Объявляет — using namespace ChaosInterface;
945 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
946 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_RaycastAny)
947 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, RaycastTest)
949 Объявляет — FHitResult DummyHit(NoInit);
951 Возвращает TSceneCastCommon<ESweepOrRay::Raycast, ESingleMultiOrTest::Test>(World, DummyHit, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319533"></a>

## FGenericPhysicsInterface::RaycastSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 954 · function

```
bool FGenericPhysicsInterface::RaycastSingle(const UWorld * World,struct FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 954–963

```
956 Объявляет — using namespace ChaosInterface;
958 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
959 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_RaycastSingle)
960 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, RaycastSingle)
962 Возвращает TSceneCastCommon<ESweepOrRay::Raycast, ESingleMultiOrTest::Single>(World, OutHit, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319534"></a>

## FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 966 · function

```
bool FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastSingle(const AccelType & Accel,const UWorld * World,struct FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 966–975

```
968 Объявляет — using namespace ChaosInterface;
970 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
971 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_RaycastSingle)
972 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, RaycastSingle)
974 Возвращает TSceneCastCommon<ESweepOrRay::Raycast, ESingleMultiOrTest::Single>(World, OutHit, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319535"></a>

## FGenericPhysicsInterface::RaycastMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 978 · function

```
bool FGenericPhysicsInterface::RaycastMulti(const UWorld * World,TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 978–987

```
980 Объявляет — using namespace ChaosInterface;
982 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
983 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_RaycastMultiple)
984 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, RaycastMultiple)
986 Возвращает TSceneCastCommon<ESweepOrRay::Raycast, ESingleMultiOrTest::Multi>(World, OutHits, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319536"></a>

## FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 990 · function

```
bool FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastMulti(const AccelType & Accel,const UWorld * World,TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 990–999

```
992 Объявляет — using namespace ChaosInterface;
994 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
995 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_RaycastMultiple)
996 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, RaycastMultiple)
998 Возвращает TSceneCastCommon<ESweepOrRay::Raycast, ESingleMultiOrTest::Multi>(World, OutHits, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319537"></a>

## FGenericPhysicsInterface::GeomSweepTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1004 · function

```
bool FGenericPhysicsInterface::GeomSweepTest(const UWorld * World,const struct FCollisionShape & CollisionShape,const FQuat & Rot,FVector Start,FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1004–1015

```
1006 Объявляет — using namespace ChaosInterface;
1008 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1009 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepAny)
1010 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepTest)
1012 Объявляет — FHitResult DummyHit(NoInit);
1014 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Test>(World, DummyHit, FGeomSQAdditionalInputs(CollisionShape, Rot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319538"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1018 · function

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepTest(const AccelType & Accel,const UWorld * World,const GeomType & InGeom,const FQuat & Rot,FVector Start,FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1018–1029

```
1020 Объявляет — using namespace ChaosInterface;
1022 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1023 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepAny)
1024 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepTest)
1026 Объявляет — FHitResult DummyHit(NoInit);
1028 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Test>(World, DummyHit, GeomToSQInputs(InGeom, Rot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319539"></a>

## FGenericPhysicsInterface::GeomSweepSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1032 · function

```
bool FGenericPhysicsInterface::GeomSweepSingle(const UWorld * World,const FPhysicsGeometryCollection & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1032–1041

```
1034 Объявляет — using namespace ChaosInterface;
1036 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1037 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepSingle)
1038 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepSingle)
1040 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Single>(World, OutHit, FGeomCollectionSQAdditionalInputs(InGeom, Rot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319540"></a>

## FGenericPhysicsInterface::GeomSweepSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1044 · function

```
bool FGenericPhysicsInterface::GeomSweepSingle(const UWorld * World,const struct FCollisionShape & CollisionShape,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1044–1053

```
1046 Объявляет — using namespace ChaosInterface;
1048 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1049 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepSingle)
1050 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepSingle)
1052 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Single>(World, OutHit, FGeomSQAdditionalInputs(CollisionShape, Rot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319541"></a>

## FGenericPhysicsInterface::GeomSweepSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1056 · function

```
bool FGenericPhysicsInterface::GeomSweepSingle(const UWorld * World,const FPhysicsGeometry & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1056–1059

```
1058 Возвращает GeomSweepSingle(World, FChaosEngineInterface::GetGeometryCollection(InGeom), Rot, OutHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319542"></a>

## FGenericPhysicsInterface::GeomSweepMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1062 · function

```
bool FGenericPhysicsInterface::GeomSweepMulti(const UWorld * World,const FPhysicsGeometryCollection & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1062–1071

```
1064 Объявляет — using namespace ChaosInterface;
1066 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1067 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepMultiple)
1068 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepMultiple)
1070 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Multi>(World, OutHits, FGeomCollectionSQAdditionalInputs(InGeom, InGeomRot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319543"></a>

## FGenericPhysicsInterface::GeomSweepMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1074 · function

```
bool FGenericPhysicsInterface::GeomSweepMulti(const UWorld * World,const FCollisionShape & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1074–1083

```
1076 Объявляет — using namespace ChaosInterface;
1078 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1079 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepMultiple)
1080 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepMultiple)
1082 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Multi>(World, OutHits, FGeomSQAdditionalInputs(InGeom, InGeomRot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319544"></a>

## FGenericPhysicsInterface::GeomSweepMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1086 · function

```
bool FGenericPhysicsInterface::GeomSweepMulti(const UWorld * World,const FPhysicsGeometry & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1086–1089

```
1088 Возвращает GeomSweepMulti(World, FChaosEngineInterface::GetGeometryCollection(InGeom), InGeomRot, OutHits, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319545"></a>

## GeomOverlapMultiImp

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1097 · function

```
bool GeomOverlapMultiImp(const UWorld * World,const FPhysicsGeometry & Geom,const CollisionAnalyzerType & CollisionAnalyzerShape,const FTransform & GeomPose,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer)
```

AST · строки 1097–1248

```
1099 Объявляет — using namespace ChaosInterface;
1101 Объявляет — FScopeCycleCounter Counter(Params.StatId);
1103 Если ((World == NULL) || (World->GetPhysicsScene() == NULL))
1105   Возвращает false
1108 Вызывает STARTQUERYTIMER()
1110 Объявляет — bool bHaveBlockingHit = false;
1113 Объявляет — const ECollisionShapeType GeomType = GetType(Geom);
1114 Если (GeomType == ECollisionShapeType::Sphere || GeomType == ECollisionShapeType::Capsule || GeomType == ECollisionShapeType::Box || GeomType == ECollisionShapeType::Convex)
1116   Объявляет — constexpr bool bIsRetryQuery = false;
1117   Вызывает CVD_TRACE_SCOPED_SCENE_QUERY_HELPER(World, &Geom, GeomPose, FVector::ZeroVector, TraceChannel, Params, ResponseParams, ObjectParams, EChaosVDSceneQueryType::Overlap, (InfoType == EQueryInfo::GatherAll) ? EChaosVDSceneQueryMode::Multi : EChaosVDSceneQueryMode::Test, bIsRetryQuery)
1120   Объявляет — const Chaos::Filter::FQueryFilterData QueryFilterData = CreateChaosQueryFilterData(TraceChannel, Params.bTraceComplex, ResponseParams.CollisionResponse, Params, ObjectParams, InfoType != EQueryInfo::IsAnything);
1121   Объявляет — FCollisionQueryFilterCallback QueryCallback(Params, false);
1122   Обновляет QueryCallback.bIgnoreTouches операцией |= с (InfoType == EQueryInfo::IsBlocking)
1123   Записывает в QueryCallback.bIsOverlapQuery значение true
1125   Объявляет — EQueryFlags QueryFlags = InfoType == EQueryInfo::GatherAll ? EQueryFlags::PreFilter : (EQueryFlags::PreFilter | EQueryFlags::AnyHit);
1126   Если (Params.bSkipNarrowPhase)
1128     Записывает в QueryFlags значение QueryFlags | EQueryFlags::SkipNarrowPhase
1130   Объявляет — FDynamicHitBuffer<OverlapHitType> OverlapBuffer;
1132   Объявляет — FQueryDebugParams DebugParams;
1133   Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
1134     Записывает в DebugParams.bDebugQuery значение Params.bDebugQuery
1138   Объявляет — FPhysScene& PhysScene = *World->GetPhysicsScene();
1140   Вызывает FPhysicsCommand::ExecuteRead(&PhysScene, [&]() { const FSceneQueryCommonParams CommonParams(QueryCallback, QueryFilterData, QueryFlags, DebugParams); { FScopedSQHitchRepeater<typename TRemoveReference<decltype(OverlapBuffer)>::Type> HitchRepeater(OverlapBuffer, QueryCallback, FHitchDetectionInfo(GeomPose, TraceChannel, Params)); do { if constexpr (AccelContainerType::HasAccelerationStructureOverride()) { Chaos::Private::LowLevelOverlap(AccelContainer.GetSpatialAcceleration(), Geom, GeomPose, HitchRepeater.GetBuffer(), CommonParams); } else { Chaos::Private::LowLevelOverlap(PhysScene, Geom, GeomPose, HitchRepeater.GetBuffer(), CommonParams); } } while(HitchRepeater.RepeatOnHitch()); if(GetHasBlock(OverlapBuffer) && InfoType != EQueryInfo::GatherAll) //just want true or false so don't bother gathering info
				{
					bHaveBlockingHit = true;
				}
			}

			if(InfoType == EQueryInfo::GatherAll)	//if we are gathering all we need to actually convert to UE format
			{
				const int32 NumHits = OverlapBuffer.GetNumHits();

				if(NumHits > 0)
				{
					bHaveBlockingHit = ConvertOverlapResults(NumHits, OverlapBuffer.GetHits(), QueryFilterData, OutOverlaps);

					// This block is only necessary on the game thread when dealing with cluster unions.
					// TODO: Is there a way to get this to generalize better to the PT as well? Right now it depends on GT functions on the cluster union component.
					if constexpr (std::is_base_of_v<ChaosInterface::FActorShape, OverlapHitType>)
					{
						auto DoClusterUnionOverlap = [&GeomPose, &Geom, TraceChannel, &Params, &ResponseParams, &ObjectParams](const FOverlapResult& OriginalOverlap, TArray<FOverlapResult>& NewOverlaps)
						{
							FClusterUnionHit Result;

#if !UE_WITH_REMOTE_OBJECT_HANDLE
							if (UClusterUnionComponent* ClusterUnion = Cast<UClusterUnionComponent>(OriginalOverlap.GetComponent()))
							{
								Result.bIsClusterUnion = true;
								ClusterUnion->OverlapComponentWithResult(GeomPose.GetTranslation(), GeomPose.GetRotation(), Geom, TraceChannel, Params, ResponseParams, ObjectParams, NewOverlaps);
								Result.bHit = !NewOverlaps.IsEmpty();
							}
#endif

							return Result;
						};

						if (!OutOverlaps.IsEmpty() && Params.bTraceIntoSubComponents)
						{
							TArray<FOverlapResult> AllNewOverlaps;
							TArray<int32> ClusterUnionIndices;

							for (int32 Index = 0; Index < OutOverlaps.Num(); ++Index)
							{
								TArray<FOverlapResult> NewOverlaps;
								FClusterUnionHit ClusterUnionHit = DoClusterUnionOverlap(OutOverlaps[Index], NewOverlaps);
								if (ClusterUnionHit.bIsClusterUnion)
								{
									if (Params.bReplaceHitWithSubComponents || !ClusterUnionHit.bHit)
									{
										ClusterUnionIndices.Add(Index);
									}

									if (ClusterUnionHit.bHit)
									{
										AllNewOverlaps.Append(NewOverlaps);
									}
								}
							}

							for (int32 Index = ClusterUnionIndices.Num() - 1; Index >= 0; --Index)
							{
								// No shrinking since we're going to be adding more elements shortly. OutOverlaps.RemoveAtSwap(ClusterUnionIndices[Index], EAllowShrinking::No); } if (Params.bReplaceHitWithSubComponents) { OutOverlaps.Append(AllNewOverlaps); } bHaveBlockingHit &= !OutOverlaps.IsEmpty(); } } } } })
1232 Иначе
1234   Вызывает UE_LOGF(LogCollision, Log, "GeomOverlapMulti : unsupported shape - only supports sphere, capsule, box")
1237 Ветка препроцессора — #if ENABLE_COLLISION_ANALYZER
1238   Если (GCollisionAnalyzerIsRecording)
1241     Объявляет — ECAQueryMode::Type QueryMode = (InfoType == EQueryInfo::GatherAll) ? ECAQueryMode::Multi : ECAQueryMode::Test;
1243     Вызывает CAPTUREGEOMOVERLAP(World, CollisionAnalyzerShape, GeomPose, QueryMode, TraceChannel, Params, ResponseParams, ObjectParams, OutOverlaps)
1247 Возвращает bHaveBlockingHit
```

<a id="sym-1319546"></a>

## GeomOverlapMultiImp::__anon257e9cb70202

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1141 · function

```
GeomOverlapMultiImp::__anon257e9cb70202()
```

Лямбда AST · строки 1141–1230

```
1140 Захват лямбды — [&]
1142 Объявляет — const FSceneQueryCommonParams CommonParams(QueryCallback, QueryFilterData, QueryFlags, DebugParams);
1144 Объявляет — FScopedSQHitchRepeater<typename TRemoveReference<decltype(OverlapBuffer)>::Type> HitchRepeater(OverlapBuffer, QueryCallback, FHitchDetectionInfo(GeomPose, TraceChannel, Params));
1145 Тело цикла — do
1147   Если (AccelContainerType::HasAccelerationStructureOverride())
1149     Вызывает Chaos::Private::LowLevelOverlap(AccelContainer.GetSpatialAcceleration(), Geom, GeomPose, HitchRepeater.GetBuffer(), CommonParams)
1151   Иначе
1153     Вызывает Chaos::Private::LowLevelOverlap(PhysScene, Geom, GeomPose, HitchRepeater.GetBuffer(), CommonParams)
1145 Условие продолжения — (HitchRepeater.RepeatOnHitch())
1157 Если (GetHasBlock(OverlapBuffer) && InfoType != EQueryInfo::GatherAll)
1159   Записывает в bHaveBlockingHit значение true
1163 Если (InfoType == EQueryInfo::GatherAll)
1165   Объявляет — const int32 NumHits = OverlapBuffer.GetNumHits();
1167   Если (NumHits > 0)
1169     Записывает в bHaveBlockingHit значение ConvertOverlapResults(NumHits, OverlapBuffer.GetHits(), QueryFilterData, OutOverlaps)
1173     Если (std::is_base_of_v<ChaosInterface::FActorShape, OverlapHitType>)
1175       Объявляет — auto DoClusterUnionOverlap = [&GeomPose, &Geom, TraceChannel, &Params, &ResponseParams, &ObjectParams](const FOverlapResult& OriginalOverlap, TArray<FOverlapResult>& NewOverlaps) { FClusterUnionHit Result; #if !UE_WITH_REMOTE_OBJECT_HANDLE if (UClusterUnionComponent* ClusterUnion = Cast<UClusterUnionComponent>(OriginalOverlap.GetComponent())) { Result.bIsClusterUnion = true; ClusterUnion->OverlapComponentWithResult(GeomPose.GetTranslation(), GeomPose.GetRotation(), Geom, TraceChannel, Params, ResponseParams, ObjectParams, NewOverlaps); Result.bHit = !NewOverlaps.IsEmpty(); } #endif return Result; };
1191       Если (!OutOverlaps.IsEmpty() && Params.bTraceIntoSubComponents)
1193         Объявляет — TArray<FOverlapResult> AllNewOverlaps;
1194         Объявляет — TArray<int32> ClusterUnionIndices;
1196         Цикл — for (int32 Index = 0; Index < OutOverlaps.Num(); ++Index)
1198           Объявляет — TArray<FOverlapResult> NewOverlaps;
1199           Объявляет — FClusterUnionHit ClusterUnionHit = DoClusterUnionOverlap(OutOverlaps[Index], NewOverlaps);
1200           Если (ClusterUnionHit.bIsClusterUnion)
1202             Если (Params.bReplaceHitWithSubComponents || !ClusterUnionHit.bHit)
1204               Вызывает ClusterUnionIndices.Add(Index)
1207             Если (ClusterUnionHit.bHit)
1209               Вызывает AllNewOverlaps.Append(NewOverlaps)
1214         Цикл — for (int32 Index = ClusterUnionIndices.Num() - 1; Index >= 0; --Index)
1217           Вызывает OutOverlaps.RemoveAtSwap(ClusterUnionIndices[Index], EAllowShrinking::No)
1220         Если (Params.bReplaceHitWithSubComponents)
1222           Вызывает OutOverlaps.Append(AllNewOverlaps)
1224         Обновляет bHaveBlockingHit операцией &= с !OutOverlaps.IsEmpty()
```

<a id="sym-1319547"></a>

## GeomOverlapMultiImp::__anon257e9cb70202::__anon257e9cb70302

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1176 · function

```
GeomOverlapMultiImp::__anon257e9cb70202::__anon257e9cb70302(const FOverlapResult& OriginalOverlap, TArray<FOverlapResult>& NewOverlaps)
```

Лямбда AST · строки 1176–1189

```
1175 Захват лямбды — [&GeomPose, &Geom, TraceChannel, &Params, &ResponseParams, &ObjectParams]
1177 Объявляет — FClusterUnionHit Result;
1179 Ветка препроцессора — #if !UE_WITH_REMOTE_OBJECT_HANDLE
1180   Если (UClusterUnionComponent* ClusterUnion = Cast<UClusterUnionComponent>(OriginalOverlap.GetComponent()))
1182     Записывает в Result.bIsClusterUnion значение true
1183     Вызывает ClusterUnion->OverlapComponentWithResult(GeomPose.GetTranslation(), GeomPose.GetRotation(), Geom, TraceChannel, Params, ResponseParams, ObjectParams, NewOverlaps)
1184     Записывает в Result.bHit значение !NewOverlaps.IsEmpty()
1188 Возвращает Result
```

<a id="sym-1319548"></a>

## GeomOverlapMultiHelper

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1251 · function

```
bool GeomOverlapMultiHelper(const EThreadQueryContext ThreadContext,const UWorld * World,const GeomType & InGeom,const FTransform & GeomPose,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer=FDefaultAccelContainer{})
```

AST · строки 1251–1266

```
1253 Объявляет — using namespace ChaosInterface;
1255 Объявляет — TGeomSQInputs<GeomType> SQInputs = GeomToSQInputs(InGeom, GeomPose.GetRotation());
1256 Объявляет — const FPhysicsGeometry& Geom = *SQInputs.GetGeometry();
1257 Объявляет — auto& CollisionAnalyzerShape = *SQInputs.GetCollisionShape();
1258 Если (ThreadContext == EThreadQueryContext::GTData)
1260   Возвращает GeomOverlapMultiImp<FOverlapHit, InfoType>(World, Geom, CollisionAnalyzerShape, GeomPose, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
1262 Иначе
1264   Возвращает GeomOverlapMultiImp<FPTOverlapHit, InfoType>(World, Geom, CollisionAnalyzerShape, GeomPose, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
```

<a id="sym-1319549"></a>

## GeomOverlapMultiHelperWithQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1269 · function

```
bool GeomOverlapMultiHelperWithQueryHandler(UPhysicsQueryHandler & QueryHandler,const EThreadQueryContext ThreadContext,const UWorld * World,const Chaos::FQueryShape & QueryShape,const FTransform & GeomPose,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1269–1284

```
1271 Объявляет — Chaos::FCommonQueryData CommonData { .TraceChannel = TraceChannel, .Params = Params, .ResponseParams = ResponseParams, .ObjectParams = ObjectParams, };
1278 Объявляет — Chaos::FOverlapQueryData OverlapData { .QueryShape = QueryShape, .GeomPose = GeomPose, };
1283 Возвращает QueryHandler.Overlap(InfoType, ThreadContext, World, OverlapData, CommonData, OutOverlaps)
```

<a id="sym-1319550"></a>

## GeomOverlapMultiHelperWithQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1287 · function

```
bool GeomOverlapMultiHelperWithQueryHandler(UPhysicsQueryHandler & QueryHandler,const EThreadQueryContext ThreadContext,const UWorld * World,const FCollisionShape & CollisionShape,const FTransform & GeomPose,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1287–1295

```
1289 Объявляет — Chaos::FQueryShape QueryShape;
1290 Если (BuildQueryShape(CollisionShape, QueryShape))
1292   Возвращает GeomOverlapMultiHelperWithQueryHandler<InfoType>(QueryHandler, ThreadContext, World, QueryShape, GeomPose, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams)
1294 Возвращает false
```

<a id="sym-1319551"></a>

## GeomOverlapMultiHelperWithQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1298 · function

```
bool GeomOverlapMultiHelperWithQueryHandler(UPhysicsQueryHandler & QueryHandler,const EThreadQueryContext ThreadContext,const UWorld * World,const FPhysicsGeometryCollection & CollisionShape,const FTransform & GeomPose,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1298–1306

```
1300 Объявляет — Chaos::FQueryShape QueryShape;
1301 Если (BuildQueryShape(CollisionShape, QueryShape))
1303   Возвращает GeomOverlapMultiHelperWithQueryHandler<InfoType>(QueryHandler, ThreadContext, World, QueryShape, GeomPose, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams)
1305 Возвращает false
```

<a id="sym-1319552"></a>

## GeomOverlapMultiHelper

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1309 · function

```
bool GeomOverlapMultiHelper(const UWorld * World,const GeomType & InGeom,const FTransform & GeomPose,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const AccelContainerType & AccelContainer=FDefaultAccelContainer{})
```

AST · строки 1309–1335

```
1311 Объявляет — using namespace ChaosInterface;
1313 Если ((World == NULL) || (World->GetPhysicsScene() == NULL))
1315   Возвращает false
1318 Объявляет — const EThreadQueryContext ThreadContext = GetThreadQueryContext(*World->GetPhysicsScene()->GetSolver());
1319 Если (AccelContainerType::HasAccelerationStructureOverride())
1321   Возвращает GeomOverlapMultiHelper<InfoType>(ThreadContext, World, InGeom, GeomPose, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
1323 Иначе
1325   Объявляет — UPhysicsQueryHandler* QueryHandler = World->PhysicsQueryHandler;
1326   Если (GetIgnoreQueryHandler() || QueryHandler == nullptr)
1328     Возвращает GeomOverlapMultiHelper<InfoType>(ThreadContext, World, InGeom, GeomPose, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams, AccelContainer)
1330   Иначе
1332     Возвращает GeomOverlapMultiHelperWithQueryHandler<InfoType>(*QueryHandler, ThreadContext, World, InGeom, GeomPose, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319553"></a>

## FGenericPhysicsInterface::GeomOverlapBlockingTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1337 · function

```
bool FGenericPhysicsInterface::GeomOverlapBlockingTest(const UWorld * World,const struct FCollisionShape & CollisionShape,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1337–1346

```
1339 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1340 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomOverlapBlocking)
1341 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomOverlapBlocking)
1343 Объявляет — TArray<FOverlapResult> Overlaps;
1344 Объявляет — FTransform GeomTransform(Rot, Pos);
1345 Возвращает GeomOverlapMultiHelper<EQueryInfo::IsBlocking>(World, CollisionShape, GeomTransform, Overlaps, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319554"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapBlockingTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1349 · function

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapBlockingTest(const AccelType & Accel,const UWorld * World,const GeomType & InGeom,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1349–1358

```
1351 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1352 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomOverlapBlocking)
1353 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomOverlapBlocking)
1355 Объявляет — TArray<FOverlapResult> Overlaps;
1356 Объявляет — FTransform GeomTransform{ Rot, Pos };
1357 Возвращает GeomOverlapMultiHelper<EQueryInfo::IsBlocking>(World, InGeom, GeomTransform, Overlaps, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319555"></a>

## FGenericPhysicsInterface::GeomOverlapAnyTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1360 · function

```
bool FGenericPhysicsInterface::GeomOverlapAnyTest(const UWorld * World,const struct FCollisionShape & CollisionShape,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1360–1369

```
1362 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1363 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomOverlapAny)
1364 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomOverlapAny)
1366 Объявляет — TArray<FOverlapResult> Overlaps;
1367 Объявляет — FTransform GeomTransform(Rot, Pos);
1368 Возвращает GeomOverlapMultiHelper<EQueryInfo::IsAnything>(World, CollisionShape, GeomTransform, Overlaps, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319556"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapAnyTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1372 · function

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapAnyTest(const AccelType & Accel,const UWorld * World,const GeomType & InGeom,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1372–1381

```
1374 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1375 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomOverlapAny)
1376 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomOverlapAny)
1378 Объявляет — TArray<FOverlapResult> Overlaps;
1379 Объявляет — FTransform GeomTransform{ Rot, Pos };
1380 Возвращает GeomOverlapMultiHelper<EQueryInfo::IsAnything>(World, InGeom, GeomTransform, Overlaps, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319557"></a>

## FGenericPhysicsInterface::GeomOverlapMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1384 · function

```
bool FGenericPhysicsInterface::GeomOverlapMulti(const UWorld * World,const FPhysicsGeometryCollection & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1384–1392

```
1386 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1387 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomOverlapMultiple)
1388 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomOverlapMultiple)
1390 Объявляет — FTransform GeomTransform(InRotation, InPosition);
1391 Возвращает GeomOverlapMultiHelper<EQueryInfo::GatherAll>(World, InGeom, GeomTransform, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319558"></a>

## FGenericPhysicsInterface::GeomOverlapMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1395 · function

```
bool FGenericPhysicsInterface::GeomOverlapMulti(const UWorld * World,const FCollisionShape & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1395–1403

```
1397 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1398 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomOverlapMultiple)
1399 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomOverlapMultiple)
1401 Объявляет — FTransform GeomTransform(InRotation, InPosition);
1402 Возвращает GeomOverlapMultiHelper<EQueryInfo::GatherAll>(World, InGeom, GeomTransform, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319559"></a>

## FGenericPhysicsInterface::GeomOverlapMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1406 · function

```
bool FGenericPhysicsInterface::GeomOverlapMulti(const UWorld * World,const FPhysicsGeometry & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1406–1409

```
1408 Возвращает GeomOverlapMulti(World, FChaosEngineInterface::GetGeometryCollection(InGeom), InPosition, InRotation, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams)
```

<a id="sym-1319560"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1412 · function

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepSingle(const AccelType & Accel,const UWorld * World,const GeomType & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1412–1421

```
1414 Объявляет — using namespace ChaosInterface;
1416 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1417 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepSingle)
1418 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepSingle)
1420 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Single>(World, OutHit, GeomToSQInputs(InGeom, Rot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319561"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1424 · function

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepMulti(const AccelType & Accel,const UWorld * World,const GeomType & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1424–1433

```
1426 Объявляет — using namespace ChaosInterface;
1428 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1429 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepMultiple)
1430 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepMultiple)
1432 Возвращает TSceneCastCommon<ESweepOrRay::Sweep, ESingleMultiOrTest::Multi>(World, OutHits, GeomToSQInputs(InGeom, InGeomRot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319562"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1436 · function

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapMulti(const AccelType & Accel,const UWorld * World,const GeomType & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1436–1444

```
1438 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1439 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomOverlapMultiple)
1440 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomOverlapMultiple)
1442 Объявляет — FTransform GeomTransform{ InRotation, InPosition };
1443 Возвращает GeomOverlapMultiHelper<EQueryInfo::GatherAll>(World, InGeom, GeomTransform, OutOverlaps, TraceChannel, Params, ResponseParams, ObjectParams, FOverrideAccelContainer{ Accel })
```

<a id="sym-1319563"></a>

## Chaos::Private::FGenericPhysicsInterface_Internal::SpherecastMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1459 · function

```
bool Chaos::Private::FGenericPhysicsInterface_Internal::SpherecastMulti(const UWorld * World,float QueryRadius,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1459–1482

```
1461 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1462 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SpherecastMultiple_Internal)
1463 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, SpherecastMultiple_Internal)
1465 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
1467 Если ((World == NULL) || (World->GetPhysicsScene() == NULL))
1469   Возвращает false
1472 Если (QueryRadius > UE_SMALL_NUMBER)
1474   Операция — using PTTraits = TSQTraits<ChaosInterface::FPTSweepHit, ESweepOrRay::Sweep, ESingleMultiOrTest::Multi>;
1475   Возвращает TSceneCastCommonImp<PTTraits, FGeomSQAdditionalInputs>(World, OutHits, FGeomSQAdditionalInputs(FCollisionShape::MakeSphere(QueryRadius), FQuat::Identity), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FDefaultAccelContainer{})
1477 Иначе
1479   Операция — using PTTraits = TSQTraits<ChaosInterface::FPTRaycastHit, ESweepOrRay::Raycast, ESingleMultiOrTest::Multi>;
1480   Возвращает TSceneCastCommonImp<PTTraits, FRaycastSQAdditionalInputs>(World, OutHits, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FDefaultAccelContainer{})
```

<a id="sym-1319564"></a>

## Chaos::Private::FGenericPhysicsInterface_Internal::GeomSweepMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1484 · function

```
bool Chaos::Private::FGenericPhysicsInterface_Internal::GeomSweepMulti(const UWorld * World,const FCollisionShape & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1484–1505

```
1486 Если (InGeom.IsNearlyZero())
1489   Возвращает RaycastMulti(World, OutHits, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
1492 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1493 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepMultiple_Internal)
1494 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, GeomSweepMultiple_Internal)
1496 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
1498 Если ((World == NULL) || (World->GetPhysicsScene() == NULL))
1500   Возвращает false
1503 Операция — using PTTraits = TSQTraits<ChaosInterface::FPTSweepHit, ESweepOrRay::Sweep, ESingleMultiOrTest::Multi>;
1504 Возвращает TSceneCastCommonImp<PTTraits, FGeomSQAdditionalInputs>(World, OutHits, FGeomSQAdditionalInputs(InGeom, InGeomRot), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FDefaultAccelContainer{})
```

<a id="sym-1319565"></a>

## Chaos::Private::FGenericPhysicsInterface_Internal::RaycastMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1507 · function

```
bool Chaos::Private::FGenericPhysicsInterface_Internal::RaycastMulti(const UWorld * World,TArray<FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1507–1522

```
1509 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
1510 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_RaycastMultiple_Internal)
1511 Вызывает CSV_SCOPED_TIMING_STAT(SceneQuery, RaycastMultiple_Internal)
1513 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
1515 Если ((World == NULL) || (World->GetPhysicsScene() == NULL))
1517   Возвращает false
1520 Операция — using PTTraits = TSQTraits<ChaosInterface::FPTRaycastHit, ESweepOrRay::Raycast, ESingleMultiOrTest::Multi>;
1521 Возвращает TSceneCastCommonImp<PTTraits, FRaycastSQAdditionalInputs>(World, OutHits, FRaycastSQAdditionalInputs(), Start, End, TraceChannel, Params, ResponseParams, ObjectParams, FDefaultAccelContainer{})
```

<a id="sym-1319566"></a>

## Chaos::Private::OverlapImpl

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1525 · function

```
bool Chaos::Private::OverlapImpl(const UWorld * World,const Chaos::FOverlapQueryData & OverlapData,const FCommonQueryData & CommonData,TArray<FOverlapResult> & OutOverlaps)
```

AST · строки 1525–1545

```
1527 Объявляет — const FQuat& Rotation = OverlapData.GeomPose.GetRotation();
1528 Если (OverlapData.QueryShape.IsConvexShape())
1530   Объявляет — FImplicitObjectPtr Convex;
1531   Вызывает ConvertToConvex(OverlapData.QueryShape, Convex)
1532   Объявляет — FPhysicsGeometryCollection CollisionShape = FChaosEngineInterface::GetGeometryCollection(*Convex.GetReference());
1533   Объявляет — const FPhysicsGeometry& Geometry = CollisionShape.GetGeometry();
1535   Возвращает GeomOverlapMultiImp<OverlapHitType, InfoType>(World, Geometry, CollisionShape, OverlapData.GeomPose, OutOverlaps, CommonData.TraceChannel, CommonData.Params, CommonData.ResponseParams, CommonData.ObjectParams, FDefaultAccelContainer{})
1537 Иначе
1539   Объявляет — FPhysicsShapeAdapter Adaptor(Rotation, OverlapData.QueryShape.CollisionShape);
1540   Объявляет — const FPhysicsGeometry& Geom = Adaptor.GetGeometry();
1541   Объявляет — const FCollisionShape& CollisionShape = OverlapData.QueryShape.CollisionShape;
1543   Возвращает GeomOverlapMultiImp<OverlapHitType, InfoType>(World, Geom, CollisionShape, OverlapData.GeomPose, OutOverlaps, CommonData.TraceChannel, CommonData.Params, CommonData.ResponseParams, CommonData.ObjectParams, FDefaultAccelContainer{})
```

<a id="sym-1319567"></a>

## Chaos::Private::ForwardThreadContextType_Overlap

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1548 · function

```
bool Chaos::Private::ForwardThreadContextType_Overlap(const EThreadQueryContext ThreadContext,ArgTypes &&...Args)
```

AST · строки 1548–1559

```
1550 Объявляет — using namespace ChaosInterface;
1551 Если (ThreadContext == EThreadQueryContext::GTData)
1553   Возвращает OverlapImpl<FOverlapHit, InfoType>(std::forward<ArgTypes>(Args)...)
1555 Иначе
1557   Возвращает OverlapImpl<FPTOverlapHit, InfoType>(std::forward<ArgTypes>(Args)...)
```

<a id="sym-1319568"></a>

## Chaos::Private::FQueryInterface_Internal::Overlap

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1561 · function

```
bool Chaos::Private::FQueryInterface_Internal::Overlap(const EQueryInfo InfoType,const EThreadQueryContext ThreadContext,const UWorld * World,const FOverlapQueryData & OverlapData,const FCommonQueryData & CommonData,TArray<FOverlapResult> & OutOverlaps)
```

AST · строки 1561–1576

```
1563 Если (InfoType == EQueryInfo::GatherAll)
1565   Возвращает ForwardThreadContextType_Overlap<EQueryInfo::GatherAll>(ThreadContext, World, OverlapData, CommonData, OutOverlaps)
1567 Иначе
1567   Если (InfoType == EQueryInfo::IsBlocking)
1569     Возвращает ForwardThreadContextType_Overlap<EQueryInfo::IsBlocking>(ThreadContext, World, OverlapData, CommonData, OutOverlaps)
1571   Иначе
1571     Если (InfoType == EQueryInfo::IsAnything)
1573       Возвращает ForwardThreadContextType_Overlap<EQueryInfo::IsAnything>(ThreadContext, World, OverlapData, CommonData, OutOverlaps)
1575 Возвращает false
```

<a id="sym-1319569"></a>

## Chaos::Private::RaycastCommon

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1579 · function

```
bool Chaos::Private::RaycastCommon(const EThreadQueryContext ThreadContext,const UWorld * World,const Chaos::FRayQueryData & RayData,const Chaos::FCommonQueryData & CommonData,HitResultsType & OutHits)
```

AST · строки 1579–1583

```
1581 Объявляет — FRaycastSQAdditionalInputs GeomInputs;
1582 Возвращает TraceCommonImp<ESweepOrRay::Raycast, SingleMultiOrTest>(ThreadContext, World, OutHits, GeomInputs, RayData.Start, RayData.End, CommonData.TraceChannel, CommonData.Params, CommonData.ResponseParams, CommonData.ObjectParams, FDefaultAccelContainer{})
```

<a id="sym-1319570"></a>

## Chaos::Private::FQueryInterface_Internal::RaycastTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1585 · function

```
bool Chaos::Private::FQueryInterface_Internal::RaycastTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

AST · строки 1585–1588

```
1587 Возвращает RaycastCommon<ESingleMultiOrTest::Test>(ThreadContext, World, RayData, CommonData, OutHits)
```

<a id="sym-1319571"></a>

## Chaos::Private::FQueryInterface_Internal::RaycastSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1590 · function

```
bool Chaos::Private::FQueryInterface_Internal::RaycastSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

AST · строки 1590–1593

```
1592 Возвращает RaycastCommon<ESingleMultiOrTest::Single>(ThreadContext, World, RayData, CommonData, OutHits)
```

<a id="sym-1319572"></a>

## Chaos::Private::FQueryInterface_Internal::RaycastMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1595 · function

```
bool Chaos::Private::FQueryInterface_Internal::RaycastMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

AST · строки 1595–1598

```
1597 Возвращает RaycastCommon<ESingleMultiOrTest::Multi>(ThreadContext, World, RayData, CommonData, OutHits)
```

<a id="sym-1319573"></a>

## Chaos::Private::SweepCommon

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1601 · function

```
bool Chaos::Private::SweepCommon(const EThreadQueryContext ThreadContext,const UWorld * World,const Chaos::FSweepQueryData & SweepData,const Chaos::FCommonQueryData & CommonData,HitResultsType & OutHits)
```

AST · строки 1601–1617

```
1603 Если (SweepData.QueryShape.IsConvexShape())
1605   Объявляет — Chaos::FImplicitObjectPtr Convex;
1606   Вызывает ConvertToConvex(SweepData.QueryShape, Convex)
1607   Объявляет — FPhysicsGeometryCollection GeomCollection = FChaosEngineInterface::GetGeometryCollection(*Convex.GetReference());
1609   Объявляет — FGeomCollectionSQAdditionalInputs GeomInputs(GeomCollection, SweepData.GeomRot);
1610   Возвращает TraceCommonImp<ESweepOrRay::Sweep, SingleMultiOrTest>(ThreadContext, World, OutHits, GeomInputs, SweepData.Start, SweepData.End, CommonData.TraceChannel, CommonData.Params, CommonData.ResponseParams, CommonData.ObjectParams, FDefaultAccelContainer{})
1612 Иначе
1614   Объявляет — FGeomSQAdditionalInputs GeomInputs(SweepData.QueryShape.CollisionShape, SweepData.GeomRot);
1615   Возвращает TraceCommonImp<ESweepOrRay::Sweep, SingleMultiOrTest>(ThreadContext, World, OutHits, GeomInputs, SweepData.Start, SweepData.End, CommonData.TraceChannel, CommonData.Params, CommonData.ResponseParams, CommonData.ObjectParams, FDefaultAccelContainer{})
```

<a id="sym-1319574"></a>

## Chaos::Private::FQueryInterface_Internal::SweepTest

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1619 · function

```
bool Chaos::Private::FQueryInterface_Internal::SweepTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

AST · строки 1619–1622

```
1621 Возвращает SweepCommon<ESingleMultiOrTest::Test>(ThreadContext, World, SweepData, CommonData, OutHits)
```

<a id="sym-1319575"></a>

## Chaos::Private::FQueryInterface_Internal::SweepSingle

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1624 · function

```
bool Chaos::Private::FQueryInterface_Internal::SweepSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

AST · строки 1624–1627

```
1626 Возвращает SweepCommon<ESingleMultiOrTest::Single>(ThreadContext, World, SweepData, CommonData, OutHits)
```

<a id="sym-1319576"></a>

## Chaos::Private::FQueryInterface_Internal::SweepMulti

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1629 · function

```
bool Chaos::Private::FQueryInterface_Internal::SweepMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

AST · строки 1629–1632

```
1631 Возвращает SweepCommon<ESingleMultiOrTest::Multi>(ThreadContext, World, SweepData, CommonData, OutHits)
```

<a id="sym-1319577"></a>

## Chaos::Private::FScopedIgnoreQueryHandler::FScopedIgnoreQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1635 · function

```
Chaos::Private::FScopedIgnoreQueryHandler::FScopedIgnoreQueryHandler(bool bIgnore)
```

AST · строки 1635–1639

```
1637 Записывает в bOldState значение bIgnoreQueryHandler
1638 Записывает в bIgnoreQueryHandler значение bIgnore
```

<a id="sym-1319578"></a>

## Chaos::Private::FScopedIgnoreQueryHandler::~FScopedIgnoreQueryHandler

Source/Runtime/Engine/Private/Collision/SceneQuery.cpp, строка 1641 · function

```
Chaos::Private::FScopedIgnoreQueryHandler::~FScopedIgnoreQueryHandler()
```

Выполняет присваивание bIgnoreQueryHandler из bOldState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1641–1644

```
1643 Записывает в bIgnoreQueryHandler значение bOldState
```

<a id="sym-1319579"></a>

## __anon399e31010111::FGenericChaosSQAccelerator::FGenericChaosSQAccelerator

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 23 · function

```
__anon399e31010111::FGenericChaosSQAccelerator::FGenericChaosSQAccelerator(const Chaos::ISpatialAcceleration<TPayload,Chaos::FReal,3> & InSpatialAcceleration)
```

AST · строки 23–25

```
24 Инициализирует — : SpatialAcceleration(InSpatialAcceleration)
25 Пустое тело функции.
```

<a id="sym-1319580"></a>

## __anon399e31010111::FGenericChaosSQAccelerator::Raycast

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 28 · function

```
void __anon399e31010111::FGenericChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<THit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 28–37

```
30 Объявляет — using namespace Chaos;
31 Объявляет — using namespace ChaosInterface;
33 Объявляет — TSQVisitor<TSphere<FReal, 3>, TPayload, THit, std::is_same_v<THit, FRaycastHit>> RaycastVisitor(Start, Dir, HitBuffer, OutputFlags, CommonParams);
34 Вызывает HitBuffer.IncFlushCount()
35 Вызывает SpatialAcceleration.Raycast(Start, Dir, DeltaMagnitude, RaycastVisitor)
36 Вызывает HitBuffer.DecFlushCount()
```

<a id="sym-1319581"></a>

## __anon399e31010111::FGenericChaosSQAccelerator::Sweep

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 40 · function

```
void __anon399e31010111::FGenericChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<THit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 40–46

```
42 Возвращает Chaos::Utilities::CastHelper(QueryGeom, StartTM, [&](const auto& Downcast, const FTransform& StartFullTM) { return SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams); })
```

<a id="sym-1319582"></a>

## __anon399e31010111::FGenericChaosSQAccelerator::Sweep::__anon399e31010202

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 43 · function

```
__anon399e31010111::FGenericChaosSQAccelerator::Sweep::__anon399e31010202(const auto& Downcast, const FTransform& StartFullTM)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [&]
44 Возвращает SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1319583"></a>

## __anon399e31010111::FGenericChaosSQAccelerator::Overlap

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 49 · function

```
void __anon399e31010111::FGenericChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<THit> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 49–55

```
51 Возвращает Chaos::Utilities::CastHelper(QueryGeom, GeomPose, [&](const auto& Downcast, const FTransform& GeomFullPose) { return OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, CommonParams); })
```

<a id="sym-1319584"></a>

## __anon399e31010111::FGenericChaosSQAccelerator::Overlap::__anon399e31010302

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 52 · function

```
__anon399e31010111::FGenericChaosSQAccelerator::Overlap::__anon399e31010302(const auto& Downcast, const FTransform& GeomFullPose)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&]
53 Возвращает OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, CommonParams)
```

<a id="sym-1319585"></a>

## __anon399e31010111::FAccelerationContainerTraits::GetSpatialAccelerationFromContainer

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 66 · function

```
const TAccelStructure * __anon399e31010111::FAccelerationContainerTraits::GetSpatialAccelerationFromContainer(const TAccelContainer & Container)
```

AST · строки 66–83

```
68 Если (IsPhysScene())
70   Если (bGTData)
72     Возвращает Container.GetSpacialAcceleration()
74   Иначе
76     Возвращает Container.GetSolver()->GetInternalAccelerationStructure_Internal()
79 Иначе
81   Возвращает &Container
```

<a id="sym-1319586"></a>

## __anon399e31010111::FAccelerationContainerTraits::IsPhysScene

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 85 · function

```
bool __anon399e31010111::FAccelerationContainerTraits::IsPhysScene()
```

AST · строки 85–88

```
87 Возвращает std::is_same_v<TAccelContainer, FPhysScene>
```

<a id="sym-1319587"></a>

## LowLevelRaycastImpl

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 93 · function

```
void LowLevelRaycastImpl(const TAccelContainer & Container,const FVector & Start,const FVector & Dir,float DeltaMag,FPhysicsHitCallback<THitRaycast> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

AST · строки 93–106

```
95 Объявляет — constexpr bool bGTData = std::is_same_v<THitRaycast, FHitRaycast>;
96 Операция — using TTraits = FAccelerationContainerTraits<TAccelContainer, bGTData>;
97 Если (const typename TTraits::TAccelStructure* SolverAccelerationStructure = TTraits::GetSpatialAccelerationFromContainer(Container))
99   Объявляет — FGenericChaosSQAccelerator<typename TTraits::TAccelStructure::TPayload> SQAccelerator(*SolverAccelerationStructure);
100   Объявляет — double Time = 0.0;
102   Объявляет — FScopedDurationTimer Timer(Time);
103   Вызывает SQAccelerator.Raycast(Start, Dir, DeltaMag, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1319588"></a>

## LowLevelSweepImpl

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 109 · function

```
void LowLevelSweepImpl(const TAccelContainer & Container,const FPhysicsGeometry & QueryGeom,const FTransform & StartTM,const FVector & Dir,float DeltaMag,FPhysicsHitCallback<THitSweep> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

AST · строки 109–124

```
111 Объявляет — constexpr bool bGTData = std::is_same<THitSweep, FHitSweep>::value;
112 Операция — using TTraits = FAccelerationContainerTraits<TAccelContainer, bGTData>;
113 Если (const typename TTraits::TAccelStructure* SolverAccelerationStructure = TTraits::GetSpatialAccelerationFromContainer(Container))
115   Объявляет — FGenericChaosSQAccelerator<typename TTraits::TAccelStructure::TPayload> SQAccelerator(*SolverAccelerationStructure);
117   Объявляет — double Time = 0.0;
119   Объявляет — FScopedDurationTimer Timer(Time);
120   Вызывает SQAccelerator.Sweep(QueryGeom, StartTM, Dir, DeltaMag, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1319589"></a>

## LowLevelOverlapImpl

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 127 · function

```
void LowLevelOverlapImpl(const TAccelContainer & Container,const FPhysicsGeometry & QueryGeom,const FTransform & GeomPose,FPhysicsHitCallback<THitOverlap> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

AST · строки 127–140

```
129 Объявляет — constexpr bool bGTData = std::is_same<THitOverlap, FHitOverlap>::value;
130 Операция — using TTraits = FAccelerationContainerTraits<TAccelContainer, bGTData>;
131 Если (const typename TTraits::TAccelStructure* SolverAccelerationStructure = TTraits::GetSpatialAccelerationFromContainer(Container))
133   Объявляет — FGenericChaosSQAccelerator<typename TTraits::TAccelStructure::TPayload> SQAccelerator(*SolverAccelerationStructure);
134   Объявляет — double Time = 0.0;
136   Объявляет — FScopedDurationTimer Timer(Time);
137   Вызывает SQAccelerator.Overlap(QueryGeom, GeomPose, HitBuffer, CommonParams)
```

<a id="sym-1319590"></a>

## DEFINE_LOW_LEVEL_RAYCAST_ACCEL

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 148 · function

```
Chaos::IDefaultChaosSpatialAcceleration DEFINE_LOW_LEVEL_RAYCAST_ACCEL(IExternalSpatialAcceleration)
```

Границы Ctags · строки 148–183

```
181 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonParams(*QueryCallback, QueryFilterData, DebugParams);
182 Вызывает LowLevelRaycastImpl(Container, Start, Dir, DeltaMag, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1319591"></a>

## DEFINE_LOW_LEVEL_RAYCAST_ACCEL

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 191 · function

```
Chaos::IDefaultChaosSpatialAcceleration DEFINE_LOW_LEVEL_RAYCAST_ACCEL(IExternalSpatialAcceleration)
```

Границы Ctags · строки 191–199

```
197 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonParams(*QueryCallback, QueryFilterData, DebugParams);
198 Вызывает LowLevelSweepImpl(Container, QueryGeom, StartTM, Dir, DeltaMag, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1319592"></a>

## DEFINE_LOW_LEVEL_SWEEP_ACCEL

Source/Runtime/Engine/Private/Collision/SceneQueryLowLevel.cpp, строка 207 · function

```
Chaos::IDefaultChaosSpatialAcceleration DEFINE_LOW_LEVEL_SWEEP_ACCEL(IExternalSpatialAcceleration)
```

Границы Ctags · строки 207–215

```
213 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonParams(*QueryCallback, QueryFilterData, DebugParams);
214 Вызывает LowLevelOverlapImpl(Container, QueryGeom, GeomPose, HitBuffer, CommonParams)
```

<a id="sym-1319593"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogCollision)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1319594"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_Collision_SceneQueryTotal)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319595"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_Collision_RaycastAny)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319596"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_Collision_RaycastSingle)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319597"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 29 · prototype

```
DEFINE_STAT(STAT_Collision_RaycastMultiple)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319598"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 30 · prototype

```
DEFINE_STAT(STAT_Collision_GeomSweepAny)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319599"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_Collision_GeomSweepSingle)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319600"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_Collision_GeomSweepMultiple)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319601"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 33 · prototype

```
DEFINE_STAT(STAT_Collision_GeomOverlapMultiple)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319602"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_Collision_GeomOverlapBlocking)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319603"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_Collision_GeomOverlapAny)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319604"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_Collision_FBodyInstance_OverlapMulti)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319605"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_Collision_FBodyInstance_OverlapTest)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319606"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_Collision_FBodyInstance_LineTrace)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319607"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_Collision_PreFilter)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319608"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_Collision_SpherecastMultiple_Internal)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319609"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_Collision_GeomSweepMultiple_Internal)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319610"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_Collision_RaycastMultiple_Internal)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1319611"></a>

## FCollisionResponseContainer::DefaultResponseContainer

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 45 · prototype

```
FCollisionResponseContainer FCollisionResponseContainer::DefaultResponseContainer(ECR_Block)
```

Комментарий исходника

```
default collision response container - to be used without reconstructing every time*
```

<a id="sym-1319612"></a>

## FCollisionQueryParams::DefaultQueryParam

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 50 · prototype

```
FCollisionQueryParams FCollisionQueryParams::DefaultQueryParam(SCENE_QUERY_STAT (DefaultQueryParam),true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319613"></a>

## FComponentQueryParams::DefaultComponentQueryParams

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 51 · prototype

```
FComponentQueryParams FComponentQueryParams::DefaultComponentQueryParams(SCENE_QUERY_STAT (DefaultComponentQueryParams))
```

Реализация для этой записи пока не установлена.

<a id="sym-1319614"></a>

## FBaseTraceDatum::Set

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 60 · function

```
void FBaseTraceDatum::Set(UWorld * World,const FCollisionShape & InCollisionShape,const FCollisionQueryParams & Param,const struct FCollisionResponseParams & InResponseParam,const struct FCollisionObjectQueryParams & InObjectQueryParam,ECollisionChannel Channel,uint32 InUserData,int32 FrameCounter)
```

AST · строки 60–72

```
63 Вызывает ensure(World)
64 Записывает в CollisionParams.CollisionShape значение InCollisionShape
65 Записывает в CollisionParams.CollisionQueryParam значение Param
66 Записывает в CollisionParams.ResponseParam значение InResponseParam
67 Записывает в CollisionParams.ObjectQueryParam значение InObjectQueryParam
68 Записывает в TraceChannel значение Channel
69 Записывает в UserData значение InUserData
70 Записывает в FrameNumber значение FrameCounter
71 Записывает в PhysWorld значение World
```

<a id="sym-1319615"></a>

## FTraceDatum::FTraceDatum

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 76 · function

```
FTraceDatum::FTraceDatum()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1319616"></a>

## FTraceDatum::FTraceDatum

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 79 · function

```
FTraceDatum::FTraceDatum(UWorld * World,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Param,const struct FCollisionResponseParams & InResponseParam,const struct FCollisionObjectQueryParams & InObjectQueryParam,ECollisionChannel Channel,uint32 InUserData,EAsyncTraceType InTraceType,const FVector & InStart,const FVector & InEnd,const FQuat & InRot,const FTraceDelegate * InDelegate,int32 FrameCounter)
```

AST · строки 79–96

```
82 Вызывает Set(World, CollisionShape, Param, InResponseParam, InObjectQueryParam, Channel, InUserData, FrameCounter)
83 Записывает в Start значение InStart
84 Записывает в End значение InEnd
85 Записывает в Rot значение InRot
86 Если (InDelegate)
88   Записывает в Delegate значение *InDelegate
90 Иначе
92   Вызывает Delegate.Unbind()
94 Вызывает OutHits.Reset()
95 Записывает в TraceType значение InTraceType
```

<a id="sym-1319617"></a>

## FOverlapDatum::FOverlapDatum

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 100 · function

```
FOverlapDatum::FOverlapDatum()
```

AST · строки 100–101

```
101 Пустое тело функции.
```

<a id="sym-1319618"></a>

## FOverlapDatum::FOverlapDatum

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 103 · function

```
FOverlapDatum::FOverlapDatum(UWorld * World,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Param,const FCollisionResponseParams & InResponseParam,const FCollisionObjectQueryParams & InObjectQueryParam,ECollisionChannel Channel,uint32 InUserData,const FVector & InPos,const FQuat & InRot,const FOverlapDelegate * InDelegate,int32 FrameCounter)
```

AST · строки 103–119

```
107 Вызывает Set(World, CollisionShape, Param, InResponseParam, InObjectQueryParam, Channel, InUserData, FrameCounter)
108 Записывает в Pos значение InPos
109 Записывает в Rot значение InRot
110 Если (InDelegate)
112   Записывает в Delegate значение *InDelegate
114 Иначе
116   Вызывает Delegate.Unbind()
118 Вызывает OutOverlaps.Reset()
```

<a id="sym-1319619"></a>

## UWorld::LineTraceTestByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 123 · function

```
bool UWorld::LineTraceTestByChannel(const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

Возвращает результат FPhysicsInterface::RaycastTest с аргументами this, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FPhysicsInterface::RaycastTest(this, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1319620"></a>

## UWorld::LineTraceSingleByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 128 · function

```
bool UWorld::LineTraceSingleByChannel(struct FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

Возвращает результат FPhysicsInterface::RaycastSingle с аргументами this, OutHit, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FPhysicsInterface::RaycastSingle(this, OutHit, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1319621"></a>

## UWorld::LineTraceFromScreenProjection

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 133 · function

```
bool UWorld::LineTraceFromScreenProjection(FHitResult & OutHit,const FSceneViewProjectionData & ProjectionData,const FVector2D & ScreenPosition,const ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const float TraceDistance) const
```

AST · строки 133–142

```
135 Объявляет — const FMatrix InvViewProjMatrix = ProjectionData.ComputeViewProjectionMatrix().InverseFast();
137 Объявляет — FVector WorldOrigin;
138 Объявляет — FVector WorldDirection;
139 Вызывает FSceneView::DeprojectScreenToWorld(ScreenPosition, ProjectionData.GetConstrainedViewRect(), InvViewProjMatrix, WorldOrigin, WorldDirection)
141 Возвращает LineTraceSingleByChannel(OutHit, WorldOrigin, WorldOrigin + WorldDirection * TraceDistance, TraceChannel, Params)
```

<a id="sym-1319622"></a>

## UWorld::LineTraceMultiByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 144 · function

```
bool UWorld::LineTraceMultiByChannel(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

Возвращает результат FPhysicsInterface::RaycastMulti с аргументами this, OutHits, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FPhysicsInterface::RaycastMulti(this, OutHits, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1319623"></a>

## UWorld::SweepTestByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 149 · function

```
bool UWorld::SweepTestByChannel(const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

AST · строки 149–160

```
151 Если (CollisionShape.IsNearlyZero())
154   Возвращает LineTraceTestByChannel(Start, End, TraceChannel, Params, ResponseParam)
156 Иначе
158   Возвращает FPhysicsInterface::GeomSweepTest(this, CollisionShape, Rot, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1319624"></a>

## UWorld::SweepSingleByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 162 · function

```
bool UWorld::SweepSingleByChannel(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

AST · строки 162–172

```
164 Если (CollisionShape.IsNearlyZero())
166   Возвращает LineTraceSingleByChannel(OutHit, Start, End, TraceChannel, Params, ResponseParam)
168 Иначе
170   Возвращает FPhysicsInterface::GeomSweepSingle(this, CollisionShape, Rot, OutHit, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1319625"></a>

## UWorld::SweepMultiByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 174 · function

```
bool UWorld::SweepMultiByChannel(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

AST · строки 174–184

```
176 Если (CollisionShape.IsNearlyZero())
178   Возвращает LineTraceMultiByChannel(OutHits, Start, End, TraceChannel, Params, ResponseParam)
180 Иначе
182   Возвращает FPhysicsInterface::GeomSweepMulti(this, CollisionShape, Rot, OutHits, Start, End, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1319626"></a>

## UWorld::OverlapBlockingTestByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 186 · function

```
bool UWorld::OverlapBlockingTestByChannel(const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

AST · строки 186–192

```
188 Объявляет — bool bBlocking = false;
189 Записывает в bBlocking значение FPhysicsInterface::GeomOverlapBlockingTest(this, CollisionShape, Pos, Rot, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
190 Возвращает bBlocking
```

<a id="sym-1319627"></a>

## UWorld::OverlapAnyTestByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 194 · function

```
bool UWorld::OverlapAnyTestByChannel(const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

AST · строки 194–200

```
196 Объявляет — bool bBlocking = false;
197 Записывает в bBlocking значение FPhysicsInterface::GeomOverlapAnyTest(this, CollisionShape, Pos, Rot, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
198 Возвращает bBlocking
```

<a id="sym-1319628"></a>

## UWorld::OverlapMultiByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 202 · function

```
bool UWorld::OverlapMultiByChannel(TArray<struct FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam) const
```

Возвращает результат FPhysicsInterface::GeomOverlapMulti с аргументами this, CollisionShape, Pos, Rot, OutOverlaps, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает FPhysicsInterface::GeomOverlapMulti(this, CollisionShape, Pos, Rot, OutOverlaps, TraceChannel, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

<a id="sym-1319629"></a>

## UWorld::OverlapMultiByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 209 · function

```
bool UWorld::OverlapMultiByObjectType(TArray<struct FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params) const
```

AST · строки 209–215

```
211 Вызывает FPhysicsInterface::GeomOverlapMulti(this, CollisionShape, Pos, Rot, OutOverlaps, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
214 Возвращает (OutOverlaps.Num() > 0)
```

<a id="sym-1319630"></a>

## UWorld::LineTraceTestByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 217 · function

```
bool UWorld::LineTraceTestByObjectType(const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params) const
```

Возвращает результат FPhysicsInterface::RaycastTest с аргументами this, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает FPhysicsInterface::RaycastTest(this, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
```

<a id="sym-1319631"></a>

## UWorld::LineTraceSingleByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 222 · function

```
bool UWorld::LineTraceSingleByObjectType(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params) const
```

Возвращает результат FPhysicsInterface::RaycastSingle с аргументами this, OutHit, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает FPhysicsInterface::RaycastSingle(this, OutHit, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
```

<a id="sym-1319632"></a>

## UWorld::LineTraceMultiByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 227 · function

```
bool UWorld::LineTraceMultiByObjectType(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params) const
```

AST · строки 227–233

```
229 Вызывает FPhysicsInterface::RaycastMulti(this, OutHits, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
232 Возвращает (OutHits.Num() > 0)
```

<a id="sym-1319633"></a>

## UWorld::SweepTestByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 235 · function

```
bool UWorld::SweepTestByObjectType(const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params) const
```

AST · строки 235–247

```
237 Если (CollisionShape.IsNearlyZero())
240   Возвращает LineTraceTestByObjectType(Start, End, ObjectQueryParams, Params)
242 Иначе
244   Возвращает FPhysicsInterface::GeomSweepTest(this, CollisionShape, Rot, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
```

<a id="sym-1319634"></a>

## UWorld::SweepSingleByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 249 · function

```
bool UWorld::SweepSingleByObjectType(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params) const
```

AST · строки 249–260

```
251 Если (CollisionShape.IsNearlyZero())
253   Возвращает LineTraceSingleByObjectType(OutHit, Start, End, ObjectQueryParams, Params)
255 Иначе
257   Возвращает FPhysicsInterface::GeomSweepSingle(this, CollisionShape, Rot, OutHit, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
```

<a id="sym-1319635"></a>

## UWorld::SweepMultiByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 262 · function

```
bool UWorld::SweepMultiByObjectType(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params) const
```

AST · строки 262–275

```
264 Если (CollisionShape.IsNearlyZero())
266   Возвращает LineTraceMultiByObjectType(OutHits, Start, End, ObjectQueryParams, Params)
268 Иначе
270   Вызывает FPhysicsInterface::GeomSweepMulti(this, CollisionShape, Rot, OutHits, Start, End, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
273   Возвращает (OutHits.Num() > 0)
```

<a id="sym-1319636"></a>

## UWorld::OverlapAnyTestByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 277 · function

```
bool UWorld::OverlapAnyTestByObjectType(const FVector & Pos,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params) const
```

AST · строки 277–282

```
279 Объявляет — bool bBlocking = false;
280 Записывает в bBlocking значение FPhysicsInterface::GeomOverlapAnyTest(this, CollisionShape, Pos, Rot, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams)
281 Возвращает bBlocking
```

<a id="sym-1319637"></a>

## UWorld::LineTraceTestByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 286 · function

```
bool UWorld::LineTraceTestByProfile(const FVector & Start,const FVector & End,FName ProfileName,const struct FCollisionQueryParams & Params) const
```

AST · строки 286–293

```
288 Объявляет — ECollisionChannel TraceChannel;
289 Объявляет — FCollisionResponseParams ResponseParam;
290 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
292 Возвращает LineTraceTestByChannel(Start, End, TraceChannel, Params, ResponseParam)
```

<a id="sym-1319638"></a>

## UWorld::LineTraceSingleByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 295 · function

```
bool UWorld::LineTraceSingleByProfile(struct FHitResult & OutHit,const FVector & Start,const FVector & End,FName ProfileName,const struct FCollisionQueryParams & Params) const
```

AST · строки 295–302

```
297 Объявляет — ECollisionChannel TraceChannel;
298 Объявляет — FCollisionResponseParams ResponseParam;
299 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
301 Возвращает LineTraceSingleByChannel(OutHit, Start, End, TraceChannel, Params, ResponseParam)
```

<a id="sym-1319639"></a>

## UWorld::LineTraceMultiByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 304 · function

```
bool UWorld::LineTraceMultiByProfile(TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,FName ProfileName,const struct FCollisionQueryParams & Params) const
```

AST · строки 304–311

```
306 Объявляет — ECollisionChannel TraceChannel;
307 Объявляет — FCollisionResponseParams ResponseParam;
308 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
310 Возвращает LineTraceMultiByChannel(OutHits, Start, End, TraceChannel, Params, ResponseParam)
```

<a id="sym-1319640"></a>

## UWorld::SweepTestByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 313 · function

```
bool UWorld::SweepTestByProfile(const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params) const
```

AST · строки 313–320

```
315 Объявляет — ECollisionChannel TraceChannel;
316 Объявляет — FCollisionResponseParams ResponseParam;
317 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
319 Возвращает SweepTestByChannel(Start, End, Rot, TraceChannel, CollisionShape, Params, ResponseParam)
```

<a id="sym-1319641"></a>

## UWorld::SweepSingleByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 322 · function

```
bool UWorld::SweepSingleByProfile(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params) const
```

AST · строки 322–329

```
324 Объявляет — ECollisionChannel TraceChannel;
325 Объявляет — FCollisionResponseParams ResponseParam;
326 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
328 Возвращает SweepSingleByChannel(OutHit, Start, End, Rot, TraceChannel, CollisionShape, Params, ResponseParam)
```

<a id="sym-1319642"></a>

## UWorld::SweepMultiByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 331 · function

```
bool UWorld::SweepMultiByProfile(TArray<FHitResult> & OutHits,const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params) const
```

AST · строки 331–338

```
333 Объявляет — ECollisionChannel TraceChannel;
334 Объявляет — FCollisionResponseParams ResponseParam;
335 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
337 Возвращает SweepMultiByChannel(OutHits, Start, End, Rot, TraceChannel, CollisionShape, Params, ResponseParam)
```

<a id="sym-1319643"></a>

## UWorld::OverlapBlockingTestByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 340 · function

```
bool UWorld::OverlapBlockingTestByProfile(const FVector & Pos,const FQuat & Rot,FName ProfileName,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params) const
```

AST · строки 340–347

```
342 Объявляет — ECollisionChannel TraceChannel;
343 Объявляет — FCollisionResponseParams ResponseParam;
344 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
346 Возвращает OverlapBlockingTestByChannel(Pos, Rot, TraceChannel, CollisionShape, Params, ResponseParam)
```

<a id="sym-1319644"></a>

## UWorld::OverlapAnyTestByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 349 · function

```
bool UWorld::OverlapAnyTestByProfile(const FVector & Pos,const FQuat & Rot,FName ProfileName,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params) const
```

AST · строки 349–356

```
351 Объявляет — ECollisionChannel TraceChannel;
352 Объявляет — FCollisionResponseParams ResponseParam;
353 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
355 Возвращает OverlapAnyTestByChannel(Pos, Rot, TraceChannel, CollisionShape, Params, ResponseParam)
```

<a id="sym-1319645"></a>

## UWorld::OverlapMultiByProfile

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 358 · function

```
bool UWorld::OverlapMultiByProfile(TArray<struct FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,FName ProfileName,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params) const
```

AST · строки 358–365

```
360 Объявляет — ECollisionChannel TraceChannel;
361 Объявляет — FCollisionResponseParams ResponseParam;
362 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
364 Возвращает OverlapMultiByChannel(OutOverlaps, Pos, Rot, TraceChannel, CollisionShape, Params, ResponseParam)
```

<a id="sym-1319646"></a>

## UWorld::ComponentOverlapMulti

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 368 · function

```
bool UWorld::ComponentOverlapMulti(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FQuat & Quat,const FComponentQueryParams & Params,const FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 368–382

```
370 Если (PrimComp)
372   Вызывает ComponentOverlapMultiByChannel(OutOverlaps, PrimComp, Pos, Quat, PrimComp->GetCollisionObjectType(), Params, ObjectQueryParams)
375   Возвращает (OutOverlaps.Num() > 0)
377 Иначе
379   Вызывает UE_LOGF(LogCollision, Log, "ComponentOverlapMulti : No PrimComp")
380   Возвращает false
```

<a id="sym-1319647"></a>

## UWorld::ComponentOverlapMultiByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 384 · function

```
bool UWorld::ComponentOverlapMultiByChannel(TArray<struct FOverlapResult> & OutOverlaps,const class UPrimitiveComponent * PrimComp,const FVector & Pos,const FQuat & Quat,ECollisionChannel TraceChannel,const FComponentQueryParams & Params,const FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 384–470

```
386 Если (!GetPhysicsScene())
388   Возвращает false
391 Если (!PrimComp)
393   Вызывает UE_LOGF(LogCollision, Log, "ComponentOverlapMultiByChannel : No PrimComp")
394   Возвращает false
397 Объявляет — FComponentQueryParams ParamsWithSelf = Params;
398 Вызывает ParamsWithSelf.AddIgnoredComponent_LikelyDuplicatedRoot(PrimComp)
399 Вызывает OutOverlaps.Reset()
402 Объявляет — FBodyInstance* BodyInstance = PrimComp->GetBodyInstance();
403 Если (BodyInstance)
405   Возвращает BodyInstance->OverlapMulti(OutOverlaps, this, nullptr, Pos, Quat, TraceChannel, ParamsWithSelf, FCollisionResponseParams{ BodyInstance->GetResponseToChannels() }, ObjectQueryParams)
409 Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = PrimComp->GetAllPhysicsObjects();
410 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(PhysicsObjects);
414 Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
421 Если (PhysicsObjects.IsEmpty())
423   Вызывает UE_LOGF(LogCollision, Log, "UWorld::ComponentOverlapMultiByChannel : (%ls) No physics data", *PrimComp->GetName())
424   Возвращает false
427 Объявляет — bool bHaveBlockingHit = false;
428 Объявляет — FCollisionResponseParams CollisionResponseParams{ PrimComp->GetCollisionResponseToChannels() };
430 Объявляет — const FTransform ComponentToTest{ Quat, Pos };
431 Объявляет — const FTransform WorldToComponent = PrimComp->GetComponentToWorld().Inverse();
433 Объявляет — TArray<struct FOverlapResult> TempOverlaps;
434 Перебор — for (Chaos::FPhysicsObjectHandle Object : PhysicsObjects)
436   Объявляет — TArray<Chaos::FShapeInstanceProxy*> Shapes = Interface->GetAllThreadShapes({&Object, 1});
439   Объявляет — const FTransform ObjectToWorld = Interface->GetTransform(Object);
440   Объявляет — const FTransform ObjectToTest = ComponentToTest * WorldToComponent * ObjectToWorld;
442   Перебор — for (Chaos::FShapeInstanceProxy* Shape : Shapes)
444     Объявляет — FPhysicsShapeHandle ShapeRef{ Shape, nullptr };
454     Объявляет — FPhysicsGeometryCollection GeomCollection = FPhysicsInterface::GetGeometryCollection(ShapeRef);
455     Если (!ShapeRef.GetGeometry().IsConvex())
457       Переходит к следующей итерации — continue;
460     Вызывает TempOverlaps.Reset()
461     Если (FPhysicsInterface::GeomOverlapMulti(this, GeomCollection, ObjectToTest.GetTranslation(), ObjectToTest.GetRotation(), TempOverlaps, TraceChannel, ParamsWithSelf, CollisionResponseParams, ObjectQueryParams))
463       Записывает в bHaveBlockingHit значение true
465     Вызывает OutOverlaps.Append(TempOverlaps)
469 Возвращает bHaveBlockingHit
```

<a id="sym-1319648"></a>

## UWorld::ComponentOverlapMultiByChannel::__anonc1a841a70102

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 416 · function

```
UWorld::ComponentOverlapMultiByChannel::__anonc1a841a70102(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [&Interface]
417 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1319649"></a>

## UWorld::ComponentSweepMulti

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 472 · function

```
bool UWorld::ComponentSweepMulti(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FQuat & Quat,const FComponentQueryParams & Params) const
```

AST · строки 472–483

```
474 Если (PrimComp)
476   Возвращает ComponentSweepMultiByChannel(OutHits, PrimComp, Start, End, Quat, PrimComp->GetCollisionObjectType(), Params)
478 Иначе
480   Вызывает UE_LOGF(LogCollision, Log, "ComponentSweepMulti : No PrimComp")
481   Возвращает false
```

<a id="sym-1319650"></a>

## UWorld::ComponentSweepMultiByChannel

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 485 · function

```
bool UWorld::ComponentSweepMultiByChannel(TArray<struct FHitResult> & OutHits,class UPrimitiveComponent * PrimComp,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FComponentQueryParams & Params) const
```

AST · строки 485–570

```
487 Вызывает OutHits.Reset()
489 Если (GetPhysicsScene() == NULL)
491   Возвращает false
494 Если (PrimComp == NULL)
496   Вызывает UE_LOGF(LogCollision, Log, "ComponentSweepMultiByChannel : No PrimComp")
497   Возвращает false
501 Если (PrimComp->IsZeroExtent())
503   Возвращает FPhysicsInterface::RaycastMulti(this, OutHits, Start, End, TraceChannel, Params, FCollisionResponseParams(PrimComp->GetCollisionResponseToChannels()))
506 Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = PrimComp->GetAllPhysicsObjects();
507 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(PhysicsObjects);
511 Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
518 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_GeomSweepMultiple)
519 Объявляет — bool bHaveBlockingHit = false;
521 Объявляет — TArray<FHitResult> TempHits;
522 Перебор — for (Chaos::FPhysicsObjectHandle Object : PhysicsObjects)
524   Объявляет — FComponentQueryParams ParamsCopy{ Params };
525   Объявляет — TSet<uint32> ActorsToExclude;
526   Перебор — for (uint32 ActorID : ParamsCopy.GetIgnoredSourceObjects())
528     Вызывает ActorsToExclude.Add(ActorID)
530   Вызывает ParamsCopy.ClearIgnoredSourceObjects()
532   Объявляет — TArray<Chaos::FShapeInstanceProxy*> Shapes = Interface->GetAllThreadShapes({ &Object, 1 });
533   Перебор — for (Chaos::FShapeInstanceProxy* Shape : Shapes)
535     Объявляет — const Chaos::Filter::FInstanceData InstanceData = ChaosInterface::GetFilterInstanceData(*Shape);
536     Объявляет — uint32 ShapeActorID = InstanceData.GetOwnerId();
537     Вызывает ActorsToExclude.Add(ShapeActorID)
540   Перебор — for (uint32 ActorID : ActorsToExclude)
542     Вызывает ParamsCopy.AddIgnoredActor(ActorID)
545   Перебор — for (Chaos::FShapeInstanceProxy* Shape : Shapes)
547     Объявляет — FPhysicsShapeHandle ShapeHandle{ Shape, nullptr };
549     Вызывает check(ShapeHandle.IsValid())
550     Объявляет — ECollisionShapeType ShapeType = FPhysicsInterface::GetShapeType(ShapeHandle);
552     Если (!ShapeHandle.GetGeometry().IsConvex())
555       Переходит к следующей итерации — continue;
558     Объявляет — FPhysicsGeometryCollection GeomCollection = FPhysicsInterface::GetGeometryCollection(ShapeHandle);
559     Вызывает TempHits.Reset()
560     Если (FPhysicsInterface::GeomSweepMulti(this, GeomCollection, Rot, TempHits, Start, End, TraceChannel, ParamsCopy, FCollisionResponseParams(PrimComp->GetCollisionResponseToChannels())))
562       Записывает в bHaveBlockingHit значение true
564     Вызывает OutHits.Append(TempHits)
568 Вызывает OutHits.Sort(FCompareFHitResultTime())
569 Возвращает bHaveBlockingHit
```

<a id="sym-1319651"></a>

## UWorld::ComponentSweepMultiByChannel::__anonc1a841a70202

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 513 · function

```
UWorld::ComponentSweepMultiByChannel::__anonc1a841a70202(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 513–515

```
512 Захват лямбды — [&Interface]
514 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1319652"></a>

## FCollisionExec::Exec_Dev

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 579 · function

```
bool FCollisionExec::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 579–589

```
581 Ветка препроцессора — #if ENABLE_COLLISION_ANALYZER
582   Если (FParse::Command(&Cmd, TEXT("CANALYZER")))
584     Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("CollisionAnalyzerApp"))
585     Возвращает true
588 Возвращает false
```

<a id="sym-1319653"></a>

## AsyncTraceData::AsyncTraceData

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 594 · function

```
AsyncTraceData::AsyncTraceData()
```

AST · строки 594–599

```
595 Инициализирует — : NumQueuedTraceData(0) , NumQueuedOverlapData(0) , bAsyncAllowed(false) , bAsyncTasksCompleted(false)
599 Пустое тело функции.
```

<a id="sym-1319654"></a>

## AsyncTraceData::~AsyncTraceData

Source/Runtime/Engine/Private/Collision/WorldCollision.cpp, строка 601 · prototype

```
AsyncTraceData::~AsyncTraceData()
```

Явное объявление · строки 601–601

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319655"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 20 · prototype

```
CSV_DEFINE_CATEGORY(WorldCollision,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1319656"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldCollision,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1319657"></a>

## AsyncTraceCVars::IsAsyncTraceOnWorkerThreads

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 49 · function

```
bool AsyncTraceCVars::IsAsyncTraceOnWorkerThreads()
```

AST · строки 49–52

```
51 Возвращает RunAsyncTraceOnWorkerThread != 0 && (FApp::ShouldUseThreadingForPerformance() || FForkProcessHelper::IsForkedMultithreadInstance())
```

<a id="sym-1319658"></a>

## __anon501c4c050111::GetTraceContainer

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 73 · prototype

```
TArray<TUniquePtr<TTraceThreadData<DatumType>>> & __anon501c4c050111::GetTraceContainer(AsyncTraceData & DataBuffer)
```

Комментарий исходника

```
Helper functions to return the right named member container based on a datum type
```

<a id="sym-1319659"></a>

## __anon501c4c050111::GetTraceContainer

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 74 · function

```
TArray<TUniquePtr<TTraceThreadData<FTraceDatum>>> & __anon501c4c050111::GetTraceContainer(AsyncTraceData & DataBuffer)
```

Границы Ctags · строки 74–74

```
74 Возвращает DataBuffer.TraceData
```

<a id="sym-1319660"></a>

## __anon501c4c050111::GetTraceContainer

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 75 · function

```
TArray<TUniquePtr<TTraceThreadData<FOverlapDatum>>> & __anon501c4c050111::GetTraceContainer(AsyncTraceData & DataBuffer)
```

Границы Ctags · строки 75–75

```
75 Возвращает DataBuffer.OverlapData
```

<a id="sym-1319661"></a>

## __anon501c4c050111::GetTraceIndex

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 78 · prototype

```
int32 & __anon501c4c050111::GetTraceIndex(AsyncTraceData & DataBuffer)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1320.md#sym-1319662) · [вариант 2](symbols-1320.md#sym-1319663)

Комментарий исходника

```
Helper functions to return the right named member trace index based on a datum type
```

<a id="sym-1319662"></a>

## __anon501c4c050111::GetTraceIndex

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 79 · function

```
int32 & __anon501c4c050111::GetTraceIndex(AsyncTraceData & DataBuffer)
```

Границы Ctags · строки 79–79

```
79 Возвращает DataBuffer.NumQueuedTraceData
```

<a id="sym-1319663"></a>

## __anon501c4c050111::GetTraceIndex

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 80 · function

```
int32 & __anon501c4c050111::GetTraceIndex(AsyncTraceData & DataBuffer)
```

Границы Ctags · строки 80–80

```
80 Возвращает DataBuffer.NumQueuedOverlapData
```

<a id="sym-1319664"></a>

## __anon501c4c050111::GetTransactionalData

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 82 · prototype

```
FTransactionalAsyncTraceBuffer<DatumType> & __anon501c4c050111::GetTransactionalData(AsyncTraceData & DataBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1319665"></a>

## __anon501c4c050111::GetTransactionalData

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 83 · function

```
FTransactionalAsyncTraceBuffer<FTraceDatum> & __anon501c4c050111::GetTransactionalData(AsyncTraceData & DataBuffer)
```

Границы Ctags · строки 83–83

```
83 Возвращает DataBuffer.TransactionalTraceData
```

<a id="sym-1319666"></a>

## __anon501c4c050111::GetTransactionalData

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 84 · function

```
FTransactionalAsyncTraceBuffer<FOverlapDatum> & __anon501c4c050111::GetTransactionalData(AsyncTraceData & DataBuffer)
```

Границы Ctags · строки 84–84

```
84 Возвращает DataBuffer.TransactionalOverlapData
```

<a id="sym-1319667"></a>

## __anon501c4c050111::FBufferIndexPair::FBufferIndexPair

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 92 · function

```
__anon501c4c050111::FBufferIndexPair::FBufferIndexPair(int32 InVal)
```

AST · строки 92–96

```
93 Инициализирует — : Block(InVal / ASYNC_TRACE_BUFFER_SIZE) , Index(InVal % ASYNC_TRACE_BUFFER_SIZE)
95 Пустое тело функции.
```

<a id="sym-1319668"></a>

## __anon501c4c050111::FBufferIndexPair::FBufferIndexPair

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 98 · function

```
__anon501c4c050111::FBufferIndexPair::FBufferIndexPair(int32 InBlock,int32 InIndex)
```

AST · строки 98–102

```
99 Инициализирует — : Block(InBlock) , Index(InIndex)
101 Пустое тело функции.
```

<a id="sym-1319669"></a>

## __anon501c4c050111::FBufferIndexPair::DatumLookup

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 105 · function

```
DatumType * __anon501c4c050111::FBufferIndexPair::DatumLookup(TArray<TUniquePtr<TTraceThreadData<DatumType>>> & Array) const
```

AST · строки 105–119

```
108 Если (!Array.IsValidIndex(Block))
110   Возвращает NULL
113 Если (Index < 0 || Index >= ASYNC_TRACE_BUFFER_SIZE)
115   Возвращает NULL
118 Возвращает &Array[Block]->Buffer[Index]
```

<a id="sym-1319670"></a>

## __anon501c4c050111::FBufferIndexPair::DatumLookupChecked

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 122 · function

```
DatumType & __anon501c4c050111::FBufferIndexPair::DatumLookupChecked(TArray<TUniquePtr<TTraceThreadData<DatumType>>> & Array) const
```

Границы Ctags · строки 122–126

```
124 Вызывает check(Index >= 0 && Index < ASYNC_TRACE_BUFFER_SIZE)
125 Возвращает Array[Block]->Buffer[Index]
```

<a id="sym-1319671"></a>

## __anon501c4c050111::RunTraceTask

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 129 · function

```
void __anon501c4c050111::RunTraceTask(FTraceDatum * TraceDataBuffer,int32 TotalCount)
```

AST · строки 129–212

```
131 Вызывает check(TraceDataBuffer)
133 Цикл — for (; TotalCount; --TotalCount)
135   Объявляет — FTraceDatum& TraceData = *TraceDataBuffer++;
136   Вызывает TraceData.OutHits.Empty()
138   Если (TraceData.PhysWorld.IsValid())
140     Если ((TraceData.CollisionParams.CollisionShape.ShapeType == ECollisionShape::Line) || TraceData.CollisionParams.CollisionShape.IsNearlyZero())
143       Если (TraceData.TraceType == EAsyncTraceType::Multi)
145         Вызывает FPhysicsInterface::RaycastMulti(TraceData.PhysWorld.Get(), TraceData.OutHits, TraceData.Start, TraceData.End, TraceData.TraceChannel, TraceData.CollisionParams.CollisionQueryParam, TraceData.CollisionParams.ResponseParam, TraceData.CollisionParams.ObjectQueryParam)
149       Иначе
149         Если (TraceData.TraceType == EAsyncTraceType::Single)
151           Объявляет — FHitResult Result;
153           Объявляет — bool bHit = FPhysicsInterface::RaycastSingle(TraceData.PhysWorld.Get(), Result, TraceData.Start, TraceData.End, TraceData.TraceChannel, TraceData.CollisionParams.CollisionQueryParam, TraceData.CollisionParams.ResponseParam, TraceData.CollisionParams.ObjectQueryParam);
156           Если (bHit)
158             Вызывает TraceData.OutHits.Add(Result)
162         Иначе
164           Объявляет — bool bHit = FPhysicsInterface::RaycastTest(TraceData.PhysWorld.Get(), TraceData.Start, TraceData.End, TraceData.TraceChannel, TraceData.CollisionParams.CollisionQueryParam, TraceData.CollisionParams.ResponseParam, TraceData.CollisionParams.ObjectQueryParam);
167           Если (bHit)
169             Объявляет — FHitResult Result;
170             Записывает в Result.bBlockingHit значение true
171             Вызывает TraceData.OutHits.Add(Result)
175     Иначе
178       Если (TraceData.TraceType == EAsyncTraceType::Multi)
180         Вызывает FPhysicsInterface::GeomSweepMulti(TraceData.PhysWorld.Get(), TraceData.CollisionParams.CollisionShape, TraceData.Rot, TraceData.OutHits, TraceData.Start, TraceData.End, TraceData.TraceChannel, TraceData.CollisionParams.CollisionQueryParam, TraceData.CollisionParams.ResponseParam, TraceData.CollisionParams.ObjectQueryParam)
184       Иначе
184         Если (TraceData.TraceType == EAsyncTraceType::Single)
186           Объявляет — FHitResult Result;
188           Объявляет — bool bHit = FPhysicsInterface::GeomSweepSingle(TraceData.PhysWorld.Get(), TraceData.CollisionParams.CollisionShape, TraceData.Rot, Result, TraceData.Start, TraceData.End, TraceData.TraceChannel, TraceData.CollisionParams.CollisionQueryParam, TraceData.CollisionParams.ResponseParam, TraceData.CollisionParams.ObjectQueryParam);
191           Если (bHit)
193             Вызывает TraceData.OutHits.Add(Result)
197         Иначе
199           Объявляет — bool bHit = FPhysicsInterface::GeomSweepTest(TraceData.PhysWorld.Get(), TraceData.CollisionParams.CollisionShape, TraceData.Rot, TraceData.Start, TraceData.End, TraceData.TraceChannel, TraceData.CollisionParams.CollisionQueryParam, TraceData.CollisionParams.ResponseParam, TraceData.CollisionParams.ObjectQueryParam);
202           Если (bHit)
204             Объявляет — FHitResult Result;
205             Записывает в Result.bBlockingHit значение true
206             Вызывает TraceData.OutHits.Add(Result)
```

<a id="sym-1319672"></a>

## __anon501c4c050111::TraceTypeToQueryKind

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 214 · function

```
EPhysicsQueryKind __anon501c4c050111::TraceTypeToQueryKind(EAsyncTraceType TraceType)
```

AST · строки 214–228

```
216 Если (TraceType == EAsyncTraceType::Multi)
218   Возвращает EPhysicsQueryKind::Multi
220 Иначе
220   Если (TraceType == EAsyncTraceType::Single)
222     Возвращает EPhysicsQueryKind::Single
224   Иначе
226     Возвращает EPhysicsQueryKind::Test
```

<a id="sym-1319673"></a>

## __anon501c4c050111::RunTransactionalTraceTask

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 230 · function

```
void __anon501c4c050111::RunTransactionalTraceTask(UPhysicsQueryHandler & QueryHandler,UWorld * World,FTraceDatum & TraceData,const FTraceHandle & TraceHandle)
```

AST · строки 230–263

```
232 Вызывает TraceData.OutHits.Empty()
234 Если (TraceData.PhysWorld.IsValid())
236   Объявляет — EPhysicsQueryKind QueryKind = TraceTypeToQueryKind(TraceData.TraceType);
237   Объявляет — Chaos::EThreadQueryContext ThreadContext = Chaos::EThreadQueryContext::GTData;
238   Объявляет — Chaos::FCommonQueryData CommonData;
239   Записывает в CommonData.TraceChannel значение TraceData.TraceChannel
240   Записывает в CommonData.Params значение TraceData.CollisionParams.CollisionQueryParam
241   Записывает в CommonData.ResponseParams значение TraceData.CollisionParams.ResponseParam
242   Записывает в CommonData.ObjectParams значение TraceData.CollisionParams.ObjectQueryParam
244   Если ((TraceData.CollisionParams.CollisionShape.ShapeType == ECollisionShape::Line) || TraceData.CollisionParams.CollisionShape.IsNearlyZero())
246     Объявляет — Chaos::FRayQueryData RayData;
247     Записывает в RayData.Start значение TraceData.Start
248     Записывает в RayData.End значение TraceData.End
250     Вызывает QueryHandler.QueueAsyncRaycast(TraceHandle, QueryKind, ThreadContext, World, RayData, CommonData)
252   Иначе
254     Объявляет — Chaos::FSweepQueryData SweepData;
255     Записывает в SweepData.Start значение TraceData.Start
256     Записывает в SweepData.End значение TraceData.End
257     Записывает в SweepData.GeomRot значение TraceData.Rot
258     Записывает в SweepData.QueryShape.CollisionShape значение TraceData.CollisionParams.CollisionShape
260     Вызывает QueryHandler.QueueAsyncSweep(TraceHandle, QueryKind, ThreadContext, World, SweepData, CommonData)
```

<a id="sym-1319674"></a>

## __anon501c4c050111::RunTraceTask

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 265 · function

```
void __anon501c4c050111::RunTraceTask(FOverlapDatum * OverlapDataBuffer,int32 TotalCount)
```

AST · строки 265–290

```
267 Вызывает check(OverlapDataBuffer)
269 Цикл — for (; TotalCount; --TotalCount)
271   Объявляет — FOverlapDatum& OverlapData = *OverlapDataBuffer++;
272   Вызывает OverlapData.OutOverlaps.Empty()
274   Если (!OverlapData.PhysWorld.IsValid())
276     Переходит к следующей итерации — continue;
279   Вызывает FPhysicsInterface::GeomOverlapMulti( OverlapData.PhysWorld.Get(), OverlapData.CollisionParams.CollisionShape, OverlapData.Pos, OverlapData.Rot, OverlapData.OutOverlaps, OverlapData.TraceChannel, OverlapData.CollisionParams.CollisionQueryParam, OverlapData.CollisionParams.ResponseParam, OverlapData.CollisionParams.ObjectQueryParam)
```

<a id="sym-1319675"></a>

## __anon501c4c050111::RunTransactionalTraceTask

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 292 · function

```
void __anon501c4c050111::RunTransactionalTraceTask(UPhysicsQueryHandler & QueryHandler,UWorld * World,FOverlapDatum & OverlapDatum,const FTraceHandle & TraceHandle)
```

AST · строки 292–313

```
294 Вызывает OverlapDatum.OutOverlaps.Empty()
296 Если (!OverlapDatum.PhysWorld.IsValid())
298   Завершает вызов без значения
301 Объявляет — Chaos::EThreadQueryContext ThreadContext = Chaos::EThreadQueryContext::GTData;
302 Объявляет — Chaos::EQueryInfo QueryInfo = Chaos::EQueryInfo::GatherAll;
303 Объявляет — Chaos::FOverlapQueryData OverlapData;
304 Записывает в OverlapData.GeomPose значение FTransform(OverlapDatum.Rot, OverlapDatum.Pos)
305 Записывает в OverlapData.QueryShape.CollisionShape значение OverlapDatum.CollisionParams.CollisionShape
306 Объявляет — Chaos::FCommonQueryData CommonData;
307 Записывает в CommonData.TraceChannel значение OverlapDatum.TraceChannel
308 Записывает в CommonData.Params значение OverlapDatum.CollisionParams.CollisionQueryParam
309 Записывает в CommonData.ResponseParams значение OverlapDatum.CollisionParams.ResponseParam
310 Записывает в CommonData.ObjectParams значение OverlapDatum.CollisionParams.ObjectQueryParam
312 Вызывает QueryHandler.QueueAsyncOverlap(TraceHandle, QueryInfo, ThreadContext, World, OverlapData, CommonData)
```

<a id="sym-1319676"></a>

## __anon501c4c050111::FAsyncTraceTask::FAsyncTraceTask

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 335 · function

```
__anon501c4c050111::FAsyncTraceTask::FAsyncTraceTask(FTraceDatum * InTraceData,int32 InDataCount)
```

AST · строки 335–343

```
337 Вызывает check(InTraceData)
338 Вызывает check(InDataCount > 0)
340 Записывает в TraceData значение InTraceData
341 Записывает в OverlapData значение NULL
342 Записывает в DataCount значение InDataCount
```

<a id="sym-1319677"></a>

## __anon501c4c050111::FAsyncTraceTask::FAsyncTraceTask

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 345 · function

```
__anon501c4c050111::FAsyncTraceTask::FAsyncTraceTask(FOverlapDatum * InOverlapData,int32 InDataCount)
```

AST · строки 345–353

```
347 Вызывает check(InOverlapData)
348 Вызывает check(InDataCount > 0)
350 Записывает в TraceData значение NULL
351 Записывает в OverlapData значение InOverlapData
352 Записывает в DataCount значение InDataCount
```

<a id="sym-1319678"></a>

## __anon501c4c050111::FAsyncTraceTask::GetStatId

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 355 · function

```
TStatId __anon501c4c050111::FAsyncTraceTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncTraceTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncTraceTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1319679"></a>

## __anon501c4c050111::FAsyncTraceTask::GetDesiredThread

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 360 · function

```
ENamedThreads::Type __anon501c4c050111::FAsyncTraceTask::GetDesiredThread()
```

Возвращает результат CPrio_FAsyncTraceTask.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 360–363

```
362 Возвращает CPrio_FAsyncTraceTask.Get()
```

<a id="sym-1319680"></a>

## __anon501c4c050111::FAsyncTraceTask::GetSubsequentsMode

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 364 · function

```
ESubsequentsMode::Type __anon501c4c050111::FAsyncTraceTask::GetSubsequentsMode()
```

Границы Ctags · строки 364–367

```
366 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1319681"></a>

## __anon501c4c050111::FAsyncTraceTask::DoTask

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 374 · function

```
void __anon501c4c050111::FAsyncTraceTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 374–384

```
376 Если (TraceData)
378   Вызывает RunTraceTask(TraceData, DataCount)
380 Иначе
380   Если (OverlapData)
382     Вызывает RunTraceTask(OverlapData, DataCount)
```

<a id="sym-1319682"></a>

## __anon501c4c050111::ExecuteAsyncTraceIfAvailable

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 389 · function

```
void __anon501c4c050111::ExecuteAsyncTraceIfAvailable(FWorldAsyncTraceState & State,bool bExecuteAll)
```

AST · строки 389–418

```
391 Объявляет — AsyncTraceData& DataBuffer = State.GetBufferForCurrentFrame();
393 Объявляет — FBufferIndexPair Next(GetTraceIndex<DatumType>(DataBuffer));
397 Если (Next.Index == 0 && Next.Block > 0)
399   Записывает в Next.Block значение Next.Block - 1
400   Записывает в Next.Index значение ASYNC_TRACE_BUFFER_SIZE
403 Иначе
403   Если (!bExecuteAll || Next.Index == 0)
405     Завершает вызов без значения
408 Объявляет — DatumType* Datum = GetTraceContainer<DatumType>(DataBuffer)[Next.Block]->Buffer;
409 Объявляет — const bool bRunAsyncTraceOnWorkerThread = AsyncTraceCVars::IsAsyncTraceOnWorkerThreads();
410 Если (bRunAsyncTraceOnWorkerThread && !AutoRTFM::IsTransactional())
412   Вызывает DataBuffer.AsyncTraceCompletionEvent.Emplace(TGraphTask<FAsyncTraceTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(Datum, Next.Index))
414 Иначе
416   Вызывает RunTraceTask(Datum, Next.Index)
```

<a id="sym-1319683"></a>

## __anon501c4c050111::ExecuteAsyncTransactionalTraceIfAvailable

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 421 · function

```
void __anon501c4c050111::ExecuteAsyncTransactionalTraceIfAvailable(UWorld * World,FWorldAsyncTraceState & State,bool bExecuteAll)
```

AST · строки 421–449

```
423 Объявляет — AsyncTraceData& FrameBuffer = State.GetBufferForCurrentFrame();
425 Объявляет — FTransactionalAsyncTraceBuffer<DatumType>& TransactionalData = GetTransactionalData<DatumType>(FrameBuffer);
428 Если (TransactionalData.NumQueued == 0)
430   Завершает вызов без значения
434 Объявляет — UPhysicsQueryHandler* QueryHandler = World->PhysicsQueryHandler;
435 Если (QueryHandler == nullptr)
437   Завершает вызов без значения
440 Цикл — for (int32 Index = 0; Index < TransactionalData.NumQueued; ++Index)
442   Объявляет — FBufferIndexPair Next(Index);
443   Объявляет — DatumType* DatumBuffer = TransactionalData.Data[Next.Block]->Buffer;
444   Объявляет — DatumType& Datum = DatumBuffer[Next.Index];
446   Объявляет — FTraceHandle TraceHandle(State.CurrentFrame, Index, true);
447   Вызывает RunTransactionalTraceTask(*QueryHandler, World, Datum, TraceHandle)
```

<a id="sym-1319684"></a>

## __anon501c4c050111::StartNewTrace

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 452 · function

```
FTraceHandle __anon501c4c050111::StartNewTrace(UWorld * World,FWorldAsyncTraceState & State,const DatumType & Val)
```

AST · строки 452–516

```
455 Вызывает check(IsInGameThread())
458 Объявляет — AsyncTraceData& DataBuffer = State.GetBufferForCurrentFrame();
461 Вызывает check(DataBuffer.bAsyncAllowed)
465 Если (AutoRTFM::IsClosed() && World->PhysicsQueryHandler != nullptr)
467   Объявляет — FTransactionalAsyncTraceBuffer<DatumType>& TransactionalData = GetTransactionalData<DatumType>(DataBuffer);
468   Вызывает TransactionalData.Data.Add(MakeUnique<TTraceThreadData<DatumType>>())
470   Объявляет — TArray<TUniquePtr<TTraceThreadData<DatumType>>>& TraceData = TransactionalData.Data;
471   Объявляет — int32& TraceIndex = TransactionalData.NumQueued;
474   Объявляет — int32 LastAvailableIndex = TraceData.Num() * ASYNC_TRACE_BUFFER_SIZE;
477   Если (LastAvailableIndex <= TraceIndex)
480     Вызывает TraceData.Add(MakeUnique<TTraceThreadData<DatumType>>())
482     Вызывает check(TraceData.Num() * ASYNC_TRACE_BUFFER_SIZE > TraceIndex)
485   Объявляет — FTraceHandle Result(State.CurrentFrame, TraceIndex, true);
486   Записывает в FBufferIndexPair(TraceIndex).DatumLookupChecked(TraceData) значение Val
488   Операция — ++TraceIndex
490   Возвращает Result
492 Иначе
494   Объявляет — TArray<TUniquePtr<TTraceThreadData<DatumType>>>& TraceData = GetTraceContainer<DatumType>(DataBuffer);
495   Объявляет — int32& TraceIndex = GetTraceIndex<DatumType>(DataBuffer);
498   Объявляет — int32 LastAvailableIndex = TraceData.Num() * ASYNC_TRACE_BUFFER_SIZE;
501   Если (LastAvailableIndex <= TraceIndex)
504     Вызывает TraceData.Add(MakeUnique<TTraceThreadData<DatumType>>())
507   Объявляет — FTraceHandle Result(State.CurrentFrame, TraceIndex);
508   Записывает в FBufferIndexPair(TraceIndex).DatumLookupChecked(TraceData) значение Val
510   Вызывает ExecuteAsyncTraceIfAvailable<DatumType>(State, false)
512   Операция — ++TraceIndex
514   Возвращает Result
```

<a id="sym-1319685"></a>

## FWorldAsyncTraceState::FWorldAsyncTraceState

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 519 · function

```
FWorldAsyncTraceState::FWorldAsyncTraceState()
```

AST · строки 519–524

```
520 Инициализирует — : CurrentFrame (0)
523 Записывает в DataBuffer[CurrentFrame].bAsyncAllowed значение true
```

<a id="sym-1319686"></a>

## UWorld::AsyncLineTraceByChannel

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 526 · function

```
FTraceHandle UWorld::AsyncLineTraceByChannel(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam,const FTraceDelegate * InDelegate,uint32 UserData)
```

AST · строки 526–529

```
528 Возвращает StartNewTrace(this, AsyncTraceState, FTraceDatum(this, FCollisionShape::LineShape, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, TraceChannel, UserData, InTraceType, Start, End, FQuat::Identity, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319687"></a>

## UWorld::AsyncLineTraceByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 531 · function

```
FTraceHandle UWorld::AsyncLineTraceByObjectType(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionQueryParams & Params,const FTraceDelegate * InDelegate,uint32 UserData)
```

AST · строки 531–534

```
533 Возвращает StartNewTrace(this, AsyncTraceState, FTraceDatum(this, FCollisionShape::LineShape, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams, DefaultCollisionChannel, UserData, InTraceType, Start, End, FQuat::Identity, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319688"></a>

## UWorld::AsyncLineTraceByProfile

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 536 · function

```
FTraceHandle UWorld::AsyncLineTraceByProfile(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,FName ProfileName,const FCollisionQueryParams & Params,const FTraceDelegate * InDelegate,uint32 UserData)
```

AST · строки 536–543

```
538 Объявляет — ECollisionChannel TraceChannel;
539 Объявляет — FCollisionResponseParams ResponseParam;
540 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
542 Возвращает StartNewTrace(this, AsyncTraceState, FTraceDatum(this, FCollisionShape::LineShape, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, TraceChannel, UserData, InTraceType, Start, End, FQuat::Identity, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319689"></a>

## UWorld::AsyncSweepByChannel

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 545 · function

```
FTraceHandle UWorld::AsyncSweepByChannel(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam,const FTraceDelegate * InDelegate,uint32 UserData)
```

AST · строки 545–548

```
547 Возвращает StartNewTrace(this, AsyncTraceState, FTraceDatum(this, CollisionShape, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, TraceChannel, UserData, InTraceType, Start, End, Rot, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319690"></a>

## UWorld::AsyncSweepByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 550 · function

```
FTraceHandle UWorld::AsyncSweepByObjectType(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FTraceDelegate * InDelegate,uint32 UserData)
```

AST · строки 550–553

```
552 Возвращает StartNewTrace(this, AsyncTraceState, FTraceDatum(this, CollisionShape, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams, DefaultCollisionChannel, UserData, InTraceType, Start, End, Rot, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319691"></a>

## UWorld::AsyncSweepByProfile

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 555 · function

```
FTraceHandle UWorld::AsyncSweepByProfile(EAsyncTraceType InTraceType,const FVector & Start,const FVector & End,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FTraceDelegate * InDelegate,uint32 UserData)
```

AST · строки 555–562

```
557 Объявляет — ECollisionChannel TraceChannel;
558 Объявляет — FCollisionResponseParams ResponseParam;
559 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
561 Возвращает StartNewTrace(this, AsyncTraceState, FTraceDatum(this, CollisionShape, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, TraceChannel, UserData, InTraceType, Start, End, Rot, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319692"></a>

## UWorld::AsyncOverlapByChannel

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 565 · function

```
FTraceHandle UWorld::AsyncOverlapByChannel(const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParam,const FOverlapDelegate * InDelegate,uint32 UserData)
```

AST · строки 565–568

```
567 Возвращает StartNewTrace(this, AsyncTraceState, FOverlapDatum(this, CollisionShape, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, TraceChannel, UserData, Pos, Rot, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319693"></a>

## UWorld::AsyncOverlapByObjectType

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 570 · function

```
FTraceHandle UWorld::AsyncOverlapByObjectType(const FVector & Pos,const FQuat & Rot,const FCollisionObjectQueryParams & ObjectQueryParams,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FOverlapDelegate * InDelegate,uint32 UserData)
```

AST · строки 570–573

```
572 Возвращает StartNewTrace(this, AsyncTraceState, FOverlapDatum(this, CollisionShape, Params, FCollisionResponseParams::DefaultResponseParam, ObjectQueryParams, DefaultCollisionChannel, UserData, Pos, Rot, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319694"></a>

## UWorld::AsyncOverlapByProfile

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 575 · function

```
FTraceHandle UWorld::AsyncOverlapByProfile(const FVector & Pos,const FQuat & Rot,FName ProfileName,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Params,const FOverlapDelegate * InDelegate,uint32 UserData)
```

AST · строки 575–582

```
577 Объявляет — ECollisionChannel TraceChannel;
578 Объявляет — FCollisionResponseParams ResponseParam;
579 Вызывает GetCollisionProfileChannelAndResponseParams(ProfileName, TraceChannel, ResponseParam)
581 Возвращает StartNewTrace(this, AsyncTraceState, FOverlapDatum(this, CollisionShape, Params, ResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, TraceChannel, UserData, Pos, Rot, InDelegate, AsyncTraceState.CurrentFrame))
```

<a id="sym-1319695"></a>

## UWorld::IsTraceHandleValid

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 584 · function

```
bool UWorld::IsTraceHandleValid(const FTraceHandle & Handle,bool bOverlapTrace)
```

AST · строки 584–606

```
587 Если (Handle._Data.FrameNumber != AsyncTraceState.CurrentFrame - 1 && Handle._Data.FrameNumber != AsyncTraceState.CurrentFrame)
589   Возвращает false
593 Объявляет — AsyncTraceData& DataBuffer = AsyncTraceState.GetBufferForFrame(Handle._Data.FrameNumber);
597 Объявляет — FBufferIndexPair Loc(Handle._Data.Index);
598 Если (bOverlapTrace)
600   Возвращает !!Loc.DatumLookup(Handle.IsTransactional() ? DataBuffer.TransactionalOverlapData.Data : DataBuffer.OverlapData)
602 Иначе
604   Возвращает !!Loc.DatumLookup(Handle.IsTransactional() ? DataBuffer.TransactionalTraceData.Data : DataBuffer.TraceData)
```

<a id="sym-1319696"></a>

## UWorld::QueryTraceData

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 608 · function

```
bool UWorld::QueryTraceData(const FTraceHandle & Handle,FTraceDatum & OutData)
```

AST · строки 608–630

```
611 Если (Handle._Data.FrameNumber != AsyncTraceState.CurrentFrame - 1)
613   Возвращает false
616 Объявляет — AsyncTraceData& DataBuffer = AsyncTraceState.GetBufferForPreviousFrame();
617 Если (!DataBuffer.bAsyncTasksCompleted)
619   Возвращает false
622 Объявляет — TArray<TUniquePtr<TTraceThreadData<FTraceDatum>>>& TraceData = Handle.IsTransactional() ? DataBuffer.TransactionalTraceData.Data : DataBuffer.TraceData;
623 Если (auto* Data = FBufferIndexPair(Handle._Data.Index).DatumLookup(TraceData))
625   Записывает в OutData значение *Data
626   Возвращает true
629 Возвращает false
```

<a id="sym-1319697"></a>

## UWorld::QueryOverlapData

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 632 · function

```
bool UWorld::QueryOverlapData(const FTraceHandle & Handle,FOverlapDatum & OutData)
```

AST · строки 632–652

```
634 Если (Handle._Data.FrameNumber != AsyncTraceState.CurrentFrame - 1)
636   Возвращает false
639 Объявляет — AsyncTraceData& DataBuffer = AsyncTraceState.GetBufferForPreviousFrame();
640 Если (!DataBuffer.bAsyncTasksCompleted)
642   Возвращает false
644 Объявляет — TArray<TUniquePtr<TTraceThreadData<FOverlapDatum>>>& OverlapData = Handle.IsTransactional() ? DataBuffer.TransactionalOverlapData.Data : DataBuffer.OverlapData;
645 Если (auto* Data = FBufferIndexPair(Handle._Data.Index).DatumLookup(OverlapData))
647   Записывает в OutData значение *Data
648   Возвращает true
651 Возвращает false
```

<a id="sym-1319698"></a>

## GetTraceDataForFrame

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 654 · function

```
AsyncTraceData * GetTraceDataForFrame(FWorldAsyncTraceState & AsyncTraceState,int32 FrameNumber)
```

AST · строки 654–665

```
656 Если (FrameNumber == AsyncTraceState.CurrentFrame)
658   Возвращает &AsyncTraceState.GetBufferForCurrentFrame()
660 Иначе
660   Если (FrameNumber == AsyncTraceState.CurrentFrame - 1)
662     Возвращает &AsyncTraceState.GetBufferForPreviousFrame()
664 Возвращает nullptr
```

<a id="sym-1319699"></a>

## UWorld::AddTraceData

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 667 · function

```
void UWorld::AddTraceData(const FTraceHandle & Handle,const TArray<FHitResult> & Results)
```

AST · строки 667–681

```
669 Объявляет — AsyncTraceData* TraceData = GetTraceDataForFrame(AsyncTraceState, Handle._Data.FrameNumber);
670 Если (TraceData == nullptr)
672   Завершает вызов без значения
675 Объявляет — AsyncTraceData& DataBuffer = *TraceData;
676 Объявляет — FBufferIndexPair Pair(Handle._Data.Index);
677 Если (FTraceDatum* Datum = Pair.DatumLookup(DataBuffer.TransactionalTraceData.Data))
679   Вызывает Datum->OutHits.Append(Results)
```

<a id="sym-1319700"></a>

## UWorld::AddOverlapData

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 683 · function

```
void UWorld::AddOverlapData(const FTraceHandle & Handle,const TArray<FOverlapResult> & Results)
```

AST · строки 683–697

```
685 Объявляет — AsyncTraceData* TraceData = GetTraceDataForFrame(AsyncTraceState, Handle._Data.FrameNumber);
686 Если (TraceData == nullptr)
688   Завершает вызов без значения
691 Объявляет — AsyncTraceData& DataBuffer = *TraceData;
692 Объявляет — FBufferIndexPair Pair(Handle._Data.Index);
693 Если (FOverlapDatum* Datum = Pair.DatumLookup(DataBuffer.TransactionalOverlapData.Data))
695   Вызывает Datum->OutOverlaps.Append(Results)
```

<a id="sym-1319701"></a>

## UWorld::WaitForAllAsyncTraceTasks

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 699 · function

```
void UWorld::WaitForAllAsyncTraceTasks()
```

AST · строки 699–714

```
701 Объявляет — const bool bRunAsyncTraceOnWorkerThread = AsyncTraceCVars::IsAsyncTraceOnWorkerThreads();
702 Если (bRunAsyncTraceOnWorkerThread)
705   Объявляет — AsyncTraceData& DataBufferExecuted = AsyncTraceState.GetBufferForPreviousFrame();
706   Если (DataBufferExecuted.AsyncTraceCompletionEvent.Num() > 0)
708     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WaitForAllAsyncTraceTasks)
709     Вызывает CSV_SCOPED_TIMING_STAT(WorldCollision, StatWaitForAllAsyncTraceTasks)
710     Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(DataBufferExecuted.AsyncTraceCompletionEvent, ENamedThreads::GameThread)
711     Вызывает DataBufferExecuted.AsyncTraceCompletionEvent.Reset()
```

<a id="sym-1319702"></a>

## UWorld::ResetAsyncTrace

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 716 · function

```
void UWorld::ResetAsyncTrace()
```

AST · строки 716–788

```
718 Объявляет — AsyncTraceData& DataBufferExecuted = AsyncTraceState.GetBufferForPreviousFrame();
721 Вызывает WaitForAllAsyncTraceTasks()
722 Записывает в DataBufferExecuted.bAsyncTasksCompleted значение true
724 Ветка препроцессора — #if !UE_BUILD_SHIPPING
725   Объявляет — FAutoScopedDurationTimer Timer;
729 Цикл — for (int32 Idx = 0; Idx != DataBufferExecuted.NumQueuedTraceData; ++Idx)
731   Объявляет — FTraceDatum& TraceData = FBufferIndexPair(Idx).DatumLookupChecked(DataBufferExecuted.TraceData);
732   Вызывает TraceData.Delegate.ExecuteIfBound(FTraceHandle(TraceData.FrameNumber, Idx), TraceData)
735 Цикл — for (int32 Idx = 0; Idx != DataBufferExecuted.NumQueuedOverlapData; ++Idx)
737   Объявляет — FOverlapDatum& TraceData = FBufferIndexPair(Idx).DatumLookupChecked(DataBufferExecuted.OverlapData);
738   Вызывает TraceData.Delegate.ExecuteIfBound(FTraceHandle(TraceData.FrameNumber, Idx), TraceData)
741 Цикл — for (int32 Idx = 0; Idx != DataBufferExecuted.TransactionalTraceData.NumQueued; ++Idx)
743   Объявляет — FTraceDatum& TraceData = FBufferIndexPair(Idx).DatumLookupChecked(DataBufferExecuted.TransactionalTraceData.Data);
744   Вызывает TraceData.Delegate.ExecuteIfBound(FTraceHandle(TraceData.FrameNumber, Idx, true), TraceData)
746 Цикл — for (int32 Idx = 0; Idx != DataBufferExecuted.TransactionalOverlapData.NumQueued; ++Idx)
748   Объявляет — FOverlapDatum& OverlapData = FBufferIndexPair(Idx).DatumLookupChecked(DataBufferExecuted.TransactionalOverlapData.Data);
749   Вызывает OverlapData.Delegate.ExecuteIfBound(FTraceHandle(OverlapData.FrameNumber, Idx, true), OverlapData)
752 Ветка препроцессора — #if !UE_BUILD_SHIPPING
753   Вызывает Timer.Stop()
756   Объявляет — const float AsyncTraceDelegateThresholdTimeSeconds = AsyncTraceCVars::AsyncTraceDelegateHitchThresholdMS / 1000.0f;
757   Если (AsyncTraceDelegateThresholdTimeSeconds > 0.0f && Timer.GetTime() > AsyncTraceDelegateThresholdTimeSeconds && FPlatformTime::Seconds() > AsyncDelegateHitchLoggingLastTimestamp + AsyncTraceCVars::AsyncTraceDelegateLoggingIntervalSeconds)
759     Записывает в AsyncDelegateHitchLoggingLastTimestamp значение FPlatformTime::Seconds()
760     Вызывает UE_LOGF(LogWorldCollision , Log, "ResetAsyncTrace has exceeded budget [Time:%f (s) Budget: %f (s) Over: %f] - Dumping Trace Delegates", Timer.GetTime(), AsyncTraceDelegateThresholdTimeSeconds, Timer.GetTime() - AsyncTraceDelegateThresholdTimeSeconds)
762     Ветка препроцессора — #if CSV_PROFILER
763       Объявляет — const FCsvProfiler* CSVProfiler = FCsvProfiler::Get();
765       Если (CSVProfiler && CSVProfiler->IsCapturing())
767         Вызывает UE_LOGF(LogWorldCollision, Log, "ResetAsyncTrace for CSVFrame %d", CSVProfiler->GetCaptureFrameNumber())
771     Цикл — for (int32 Idx = 0; Idx != DataBufferExecuted.NumQueuedTraceData; ++Idx)
773       Объявляет — const FTraceDatum& TraceData = FBufferIndexPair(Idx).DatumLookupChecked(DataBufferExecuted.TraceData);
774       Объявляет — const FName TraceTag = TraceData.CollisionParams.CollisionQueryParam.TraceTag;
775       Объявляет — const UObject* DelegateObject = TraceData.Delegate.GetUObject();
776       Вызывает UE_LOGF(LogWorldCollision, Log, "--  Trace  -- TraceTag: %ls Object: %ls", *TraceTag.ToString(), DelegateObject ? *DelegateObject->GetName() : TEXT("nullptr"))
779     Цикл — for (int32 Idx = 0; Idx != DataBufferExecuted.NumQueuedOverlapData; ++Idx)
781       Объявляет — const FOverlapDatum& TraceData = FBufferIndexPair(Idx).DatumLookupChecked(DataBufferExecuted.OverlapData);
782       Объявляет — const FName TraceTag = TraceData.CollisionParams.CollisionQueryParam.TraceTag;
783       Объявляет — const UObject* DelegateObject = TraceData.Delegate.GetUObject();
784       Вызывает UE_LOGF(LogWorldCollision, Log, "-- Overlap -- TraceTag: %ls Object: %ls", *TraceTag.ToString(), DelegateObject ? *DelegateObject->GetName() : TEXT("nullptr"))
```

<a id="sym-1319703"></a>

## UWorld::FinishAsyncTrace

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 790 · function

```
void UWorld::FinishAsyncTrace()
```

AST · строки 790–834

```
793 Вызывает ExecuteAsyncTraceIfAvailable<FTraceDatum> (AsyncTraceState, true)
794 Вызывает ExecuteAsyncTraceIfAvailable<FOverlapDatum>(AsyncTraceState, true)
796 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
797   Объявляет — auto DoWorkCallback = [this]() { // We need to add all requests inside of a transaction, otherwise when a transaction is // aborted because other work needs to be processed we would lose all active queries. if (!PhysicsQueryHandler->AreAsyncRequestsAdded()) { ExecuteAsyncTransactionalTraceIfAvailable<FTraceDatum>(this, AsyncTraceState, true); ExecuteAsyncTransactionalTraceIfAvailable<FOverlapDatum>(this, AsyncTraceState, true); } // Make sure all requests are done, otherwise abort. If this transaction succeeds then it will commit back the results. PhysicsQueryHandler->VerifyAsyncRequestsAreCompletedOrAbort(); };
810   Если (PhysicsQueryHandler != nullptr)
812     Объявляет — static FName TransactionalWorkName("UWorld::FinishAsyncTrace");
813     Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName, DoWorkCallback)
818 Записывает в AsyncTraceState.GetBufferForCurrentFrame().bAsyncAllowed значение false
821 Операция — ++AsyncTraceState.CurrentFrame
824 Объявляет — AsyncTraceData& NewAsyncBuffer = AsyncTraceState.GetBufferForCurrentFrame();
825 Записывает в NewAsyncBuffer.bAsyncAllowed значение true
826 Записывает в NewAsyncBuffer.NumQueuedTraceData значение 0
827 Записывает в NewAsyncBuffer.NumQueuedOverlapData значение 0
829 Записывает в NewAsyncBuffer.TransactionalTraceData.NumQueued значение 0
830 Записывает в NewAsyncBuffer.TransactionalOverlapData.NumQueued значение 0
832 Записывает в NewAsyncBuffer.bAsyncTasksCompleted значение false
```

<a id="sym-1319704"></a>

## UWorld::FinishAsyncTrace::__anon501c4c050202

Source/Runtime/Engine/Private/Collision/WorldCollisionAsync.cpp, строка 798 · function

```
UWorld::FinishAsyncTrace::__anon501c4c050202()
```

Лямбда AST · строки 798–809

```
797 Захват лямбды — [this]
801 Если (!PhysicsQueryHandler->AreAsyncRequestsAdded())
803   Вызывает ExecuteAsyncTransactionalTraceIfAvailable<FTraceDatum>(this, AsyncTraceState, true)
804   Вызывает ExecuteAsyncTransactionalTraceIfAvailable<FOverlapDatum>(this, AsyncTraceState, true)
808 Вызывает PhysicsQueryHandler->VerifyAsyncRequestsAreCompletedOrAbort()
```

<a id="sym-1319705"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1319706"></a>

## UCommandlet::UCommandlet

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 28 · function

```
UCommandlet::UCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–38

```
29 Инициализирует — : Super(ObjectInitializer)
31 Записывает в IsServer значение true
32 Записывает в IsClient значение true
33 Записывает в IsEditor значение true
34 Записывает в ShowErrorCount значение true
35 Записывает в ShowProgress значение true
36 Записывает в FastExit значение false
37 Записывает в UseCommandletResultAsExitCode значение false
```

<a id="sym-1319707"></a>

## UCommandlet::ApplyCommandLineSwitches

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 41 · function

```
bool UCommandlet::ApplyCommandLineSwitches(UObject * Object,const TArray<FString> & Switches)
```

AST · строки 41–81

```
43 Перебор — for (const FString& Switch : Switches)
45   Объявляет — FString Key;
46   Объявляет — FString Value;
48   Если (!Switch.Split(TEXT("="), &Key, &Value))
50     Записывает в Key значение Switch
54   Объявляет — const FProperty* Property = Object->GetClass()->FindPropertyByName(*Key);
57   Если (!Property)
59     Записывает в Key значение TEXT("b") + Key
60     Записывает в Property значение Object->GetClass()->FindPropertyByName(*Key)
63   Если (Property)
66     Если (Property->IsA(FBoolProperty::StaticClass()) && Value.IsEmpty())
68       Записывает в Value значение TEXT("True")
72     Если (!FBlueprintEditorUtils::PropertyValueFromString(Property, Value, (uint8*)Object, nullptr))
74       Вызывает UE_LOGF(LogCommandlet, Error, "Cannot set value for '%ls': '%ls'", *Key, *Value)
75       Возвращает false
80 Возвращает true
```

<a id="sym-1319708"></a>

## FCommandletCommandLineParsingTest::RunTest

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 92 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCommandletCommandLineParsingTest,"System.Commandlet.ParseCommandLine",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FCommandletCommandLineParsingTest::RunTest(const FString & Parameters)
```

AST · строки 92–122

```
94 Объявляет — const TCHAR* TestCommandLine = TEXT("token1 token2 -switch1 -switch2 -NakedValue=Value -QuotedValue=\"Value\" -EmptyValue= -ValueWithAssignment=Foo=Bar");
96 Объявляет — TArray<FString> Tokens;
97 Объявляет — TArray<FString> Switches;
98 Объявляет — TMap<FString, FString> Params;
99 Вызывает UCommandlet::ParseCommandLine(TestCommandLine, Tokens, Switches, Params)
101 Вызывает TestEqual(TEXT("ExpectedTokenCount"), Tokens.Num(), 2)
102 Вызывает TestEqual(TEXT("ExpectedSwitchCount"), Switches.Num(), 2)
103 Вызывает TestEqual(TEXT("ExpectedParamCount"), Params.Num(), 4)
105 Вызывает TestTrue(TEXT("tonen1 found"), Tokens.Contains(TEXT("token1")))
106 Вызывает TestTrue(TEXT("token2 found"), Tokens.Contains(TEXT("token2")))
108 Вызывает TestTrue(TEXT("switch1 set"), Switches.Contains(TEXT("switch1")))
109 Вызывает TestTrue(TEXT("switch1 set"), Switches.Contains(TEXT("switch2")))
111 Вызывает TestTrue(TEXT("NakedValue parsed"), Params.Contains(TEXT("NakedValue")))
112 Вызывает TestTrue(TEXT("QuotedValue parsed"), Params.Contains(TEXT("QuotedValue")))
113 Вызывает TestTrue(TEXT("EmptyValue parsed"), Params.Contains(TEXT("EmptyValue")))
114 Вызывает TestTrue(TEXT("ValueWithAssignment parsed"), Params.Contains(TEXT("ValueWithAssignment")))
116 Вызывает TestEqual(TEXT("NakedValue Correct"), Params.FindRef(TEXT("NakedValue")), TEXT("Value"))
117 Вызывает TestEqual(TEXT("QuotedValue Correct"), Params.FindRef(TEXT("QuotedValue")), TEXT("Value"))
118 Вызывает TestEqual(TEXT("EmptyValue Correct"), Params.FindRef(TEXT("EmptyValue")), TEXT(""))
119 Вызывает TestEqual(TEXT("ValueWithAssignment Correct"), Params.FindRef(TEXT("ValueWithAssignment")), TEXT("Foo=Bar"))
121 Возвращает !HasAnyErrors()
```

<a id="sym-1319709"></a>

## CommandletHelpers::TickEngine

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 127 · function

```
void CommandletHelpers::TickEngine(UWorld * InWorld,double InDeltaTime)
```

AST · строки 127–215

```
133 Вызывает FApp::SetDeltaTime(InDeltaTime)
136 Вызывает GEngine->Tick(FApp::GetDeltaTime(), false)
139 Если (FSlateApplication::IsInitialized())
141   Вызывает FSlateApplication::Get().PumpMessages()
142   Вызывает FSlateApplication::Get().Tick()
146 Операция — GFrameCounter++
149 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
152 Вызывает FThreadManager::Get().Tick()
155 Вызывает FTSTicker::GetCoreTicker().Tick(FApp::GetDeltaTime())
158 Вызывает GEngine->TickDeferredCommands()
161 Если (InWorld && IsAllowCommandletRendering())
163   Если (FSceneInterface* Scene = InWorld->Scene)
167     Вызывает ENQUEUE_RENDER_COMMAND(BeginFrame)([](FRHICommandListImmediate& RHICmdList) { GFrameNumberRenderThread++; FCoreDelegates::OnBeginFrameRT.Broadcast(); })
174     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Scene->GetFeatureLevel();
175     Объявляет — TArray<IComputeTaskWorker*> ComputeWorkers;
176     Вызывает Scene->GetComputeTaskWorkers(ComputeWorkers)
178     Вызывает ENQUEUE_RENDER_COMMAND(ComputeTaskWorker_EndOfFrameUpdate)([FeatureLevel, ComputeWorkers, Scene](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList, FRDGEventName(TEXT("ComputeTaskWorker_EndOfFrameUpdate"))); for (IComputeTaskWorker* ComputeTaskWorker : ComputeWorkers) { if (ComputeTaskWorker->HasWork(ComputeTaskExecutionGroup::EndOfFrameUpdate)) { FComputeContext Context { .GraphBuilder = GraphBuilder, .ExecutionGroupName = ComputeTaskExecutionGroup::EndOfFrameUpdate, .FeatureLevel = FeatureLevel, .Scene = Scene, }; ComputeTaskWorker->SubmitWork(Context); } } GraphBuilder.Execute(); })
201     Вызывает ENQUEUE_RENDER_COMMAND(EndFrame)([](FRHICommandListImmediate& RHICmdList) { FCoreDelegates::OnEndFrameRT.Broadcast(); RHICmdList.EndFrame(); })
207     Вызывает FlushRenderingCommands()
210   Вызывает ENQUEUE_RENDER_COMMAND(VirtualTextureScalability_Release)([](FRHICommandList& RHICmdList) { GetRendererModule().ReleaseVirtualTexturePendingResources(); })
```

<a id="sym-1319710"></a>

## CommandletHelpers::TickEngine::__anon72059a420102

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 168 · function

```
CommandletHelpers::TickEngine::__anon72059a420102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — []
169 Операция — GFrameNumberRenderThread++
170 Вызывает FCoreDelegates::OnBeginFrameRT.Broadcast()
```

<a id="sym-1319711"></a>

## CommandletHelpers::TickEngine::__anon72059a420202

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 179 · function

```
CommandletHelpers::TickEngine::__anon72059a420202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 179–199

```
178 Захват лямбды — [FeatureLevel, ComputeWorkers, Scene]
180 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, FRDGEventName(TEXT("ComputeTaskWorker_EndOfFrameUpdate")));
182 Перебор — for (IComputeTaskWorker* ComputeTaskWorker : ComputeWorkers)
184   Если (ComputeTaskWorker->HasWork(ComputeTaskExecutionGroup::EndOfFrameUpdate))
186     Объявляет — FComputeContext Context { .GraphBuilder = GraphBuilder, .ExecutionGroupName = ComputeTaskExecutionGroup::EndOfFrameUpdate, .FeatureLevel = FeatureLevel, .Scene = Scene, };
194     Вызывает ComputeTaskWorker->SubmitWork(Context)
198 Вызывает GraphBuilder.Execute()
```

<a id="sym-1319712"></a>

## CommandletHelpers::TickEngine::__anon72059a420302

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 202 · function

```
CommandletHelpers::TickEngine::__anon72059a420302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — []
203 Вызывает FCoreDelegates::OnEndFrameRT.Broadcast()
204 Вызывает RHICmdList.EndFrame()
```

<a id="sym-1319713"></a>

## CommandletHelpers::TickEngine::__anon72059a420402

Source/Runtime/Engine/Private/Commandlets/Commandlet.cpp, строка 211 · function

```
CommandletHelpers::TickEngine::__anon72059a420402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — []
212 Вызывает GetRendererModule().ReleaseVirtualTexturePendingResources()
```

<a id="sym-1319714"></a>

## CommandletHelpers::BuildCommandletProcessArguments

Source/Runtime/Engine/Private/Commandlets/CommandletHelpers.cpp, строка 10 · function

```
FString CommandletHelpers::BuildCommandletProcessArguments(const TCHAR * const CommandletName,const TCHAR * const ProjectPath,const TCHAR * const AdditionalArguments)
```

AST · строки 10–42

```
12 Вызывает check(CommandletName && FCString::Strlen(CommandletName) > 0)
14 Объявляет — FString Arguments;
16 Если (ProjectPath && FCString::Strlen(ProjectPath) > 0)
18   Если (!Arguments.IsEmpty())
20     Обновляет Arguments операцией += с TEXT(" ")
22   Обновляет Arguments операцией += с ProjectPath
25 Если (!Arguments.IsEmpty())
27   Обновляет Arguments операцией += с TEXT(" ")
29 Обновляет Arguments операцией += с TEXT("-run=")
30 Обновляет Arguments операцией += с CommandletName
32 Если (AdditionalArguments && FCString::Strlen(AdditionalArguments) > 0)
34   Если (!Arguments.IsEmpty())
36     Обновляет Arguments операцией += с TEXT(" ")
38   Обновляет Arguments операцией += с AdditionalArguments
41 Возвращает Arguments
```

<a id="sym-1319715"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Commandlets/PluginCommandlet.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPluginCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1319716"></a>

## UPluginCommandlet::UPluginCommandlet

Source/Runtime/Engine/Private/Commandlets/PluginCommandlet.cpp, строка 30 · function

```
UPluginCommandlet::UPluginCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–36

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в IsClient значение false
34 Записывает в IsServer значение false
35 Записывает в IsEditor значение false
```

<a id="sym-1319717"></a>

## UPluginCommandlet::Main

Source/Runtime/Engine/Private/Commandlets/PluginCommandlet.cpp, строка 38 · function

```
int32 UPluginCommandlet::Main(const FString & Params)
```

AST · строки 38–144

```
40 Объявляет — bool bSuccess = false;
42 Ветка препроцессора — #if !UE_BUILD_SHIPPING
43   Объявляет — const TCHAR* ParamStr = *Params;
44   Вызывает ParseCommandLine(ParamStr, CmdLineTokens, CmdLineSwitches)
46   Если (CmdLineTokens.Num() > 0)
48     Объявляет — bool bEnable = false;
50     Объявляет — int32 CommandIdx = CmdLineTokens.IndexOfByPredicate( [&bEnable](const FString& CurToken) { bool bReturnVal = false; if (CurToken == TEXT("Enable") || CurToken == TEXT("Disable")) { bEnable = CurToken == TEXT("Enable"); bReturnVal = true; } return bReturnVal; });
64     Если (CommandIdx != INDEX_NONE)
67       Вызывает CmdLineTokens.RemoveAt(0, CommandIdx+1)
69       Объявляет — FString PluginList = (CmdLineTokens.Num() > 0 ? CmdLineTokens.Pop() : TEXT(""));
70       Объявляет — TArray<FString> PluginArray;
72       Вызывает PluginList.ParseIntoArray(PluginArray, TEXT(","))
74       Если (PluginArray.Num() > 0 && IProjectManager::Get().LoadProjectFile(FPaths::GetProjectFilePath()))
76         Объявляет — FText FailReason;
78         Записывает в bSuccess значение true
80         Перебор — for (FString PluginName : PluginArray)
82           Объявляет — bool bSetPluginState = false;
84           Если (IPluginManager::Get().FindPlugin(PluginName).IsValid() || CmdLineSwitches.Contains(TEXT("FORCE")))
86             Записывает в bSetPluginState значение IProjectManager::Get().SetPluginEnabled(PluginName, bEnable, FailReason)
89             Если (IProjectManager::Get().IsCurrentProjectDirty())
91               Если (!IProjectManager::Get().SaveCurrentProjectToDisk(FailReason))
93                 Записывает в bSetPluginState значение false
97           Иначе
99             Записывает в FailReason значение FText::FromString(TEXT("Plugin not found. Add -Force to the commandline, to override."))
102           Если (bSetPluginState)
104             Вызывает UE_LOGF(LogPluginCommandlet, Log, "Successfully %ls plugin '%ls'", (bEnable ? TEXT("enabled") : TEXT("disabled")), *PluginName)
107           Иначе
109             Вызывает UE_LOGF(LogPluginCommandlet, Error, "Failed to %ls plugin '%ls' - error: %ls", (bEnable ? TEXT("enable") : TEXT("disable")), *PluginName, *FailReason.ToString())
112             Записывает в bSuccess значение false
116       Иначе
116         Если (PluginArray.Num() == 0)
118           Вызывает UE_LOGF(LogPluginCommandlet, Error, "Failed to parse a plugin name.")
119           Записывает в bSuccess значение false
121         Иначе
123           Вызывает UE_LOGF(LogPluginCommandlet, Error, "Failed to load project file.")
124           Записывает в bSuccess значение false
127     Иначе
129       Вызывает UE_LOGF(LogPluginCommandlet, Error, "No command specified or unknown command.")
130       Записывает в bSuccess значение false
133   Иначе
135     Вызывает UE_LOGF(LogPluginCommandlet, Error, "No command specified. Example: 'PluginCommandlet Enable NetcodeUnitTest'")
136     Записывает в bSuccess значение false
138   Ветка препроцессора — #else
139     Вызывает UE_LOGF(LogPluginCommandlet, Error, "Plugin commandlet disabled in shipping mode.")
140     Записывает в bSuccess значение false
143 Возвращает bSuccess ? 0 : 1
```

<a id="sym-1319718"></a>

## UPluginCommandlet::Main::__anond8c56b710102

Source/Runtime/Engine/Private/Commandlets/PluginCommandlet.cpp, строка 52 · function

```
UPluginCommandlet::Main::__anond8c56b710102(const FString& CurToken)
```

Лямбда AST · строки 52–62

```
51 Захват лямбды — [&bEnable]
53 Объявляет — bool bReturnVal = false;
55 Если (CurToken == TEXT("Enable") || CurToken == TEXT("Disable"))
57   Записывает в bEnable значение CurToken == TEXT("Enable")
58   Записывает в bReturnVal значение true
61 Возвращает bReturnVal
```

<a id="sym-1319719"></a>

## USmokeTestCommandlet::USmokeTestCommandlet

Source/Runtime/Engine/Private/Commandlets/SmokeTestCommandlet.cpp, строка 15 · function

```
USmokeTestCommandlet::USmokeTestCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в IsClient значение false
19 Записывает в IsEditor значение false
20 Записывает в LogToConsole значение true
```

<a id="sym-1319720"></a>

## USmokeTestCommandlet::Main

Source/Runtime/Engine/Private/Commandlets/SmokeTestCommandlet.cpp, строка 23 · function

```
int32 USmokeTestCommandlet::Main(const FString & Params)
```

AST · строки 23–31

```
25 Объявляет — const TCHAR* Parms = *Params;
27 Вызывает RequestEngineExit(TEXT("SmokeTestCommandlet Main"))
28 Объявляет — bool bAllSuccessful = FAutomationTestFramework::Get().RunSmokeTests();
30 Возвращает bAllSuccessful ? 0 : 1
```

<a id="sym-1319721"></a>

## FRunServer::RunTest

Source/Runtime/Engine/Private/Commandlets/SmokeTestCommandlet.cpp, строка 36 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRunServer,"System.Core.Misc.Run Server",EAutomationTestFlags::CommandletContext|EAutomationTestFlags::SmokeFilter)bool FRunServer::RunTest(const FString & Parameters)
```

AST · строки 36–50

```
40 Если ( GEngine && IsRunningDedicatedServer() )
43   Вызывает GEngine->UpdateTimeAndHandleMaxTickRate()
46   Вызывает GEngine->Tick( FApp::GetDeltaTime(), false )
49 Возвращает true
```

<a id="sym-1319722"></a>

## UComponentDelegateBinding::UComponentDelegateBinding

Source/Runtime/Engine/Private/ComponentDelegateBinding.cpp, строка 8 · function

```
UComponentDelegateBinding::UComponentDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1319723"></a>

## UComponentDelegateBinding::BindDynamicDelegates

Source/Runtime/Engine/Private/ComponentDelegateBinding.cpp, строка 13 · function

```
void UComponentDelegateBinding::BindDynamicDelegates(UObject * InInstance) const
```

AST · строки 13–40

```
15 Цикл — for(int32 BindIdx=0; BindIdx<ComponentDelegateBindings.Num(); BindIdx++)
17   Объявляет — const FBlueprintComponentDelegateBinding& Binding = ComponentDelegateBindings[BindIdx];
20   Если (const FObjectProperty* ObjProp = FindFProperty<FObjectProperty>(InInstance->GetClass(), Binding.ComponentPropertyName))
23     Если (UObject* Component = ObjProp->GetObjectPropertyValue_InContainer(InInstance))
26       Если (FMulticastDelegateProperty* MulticastDelegateProp = FindFProperty<FMulticastDelegateProperty>(Component->GetClass(), Binding.DelegatePropertyName))
29         Если (UFunction* FunctionToBind = InInstance->GetClass()->FindFunctionByName(Binding.FunctionNameToBind))
32           Объявляет — FScriptDelegate Delegate;
33           Вызывает Delegate.BindUFunction(InInstance, Binding.FunctionNameToBind)
34           Вызывает MulticastDelegateProp->AddDelegate(MoveTemp(Delegate), Component)
```

<a id="sym-1319724"></a>

## UComponentDelegateBinding::UnbindDynamicDelegates

Source/Runtime/Engine/Private/ComponentDelegateBinding.cpp, строка 42 · function

```
void UComponentDelegateBinding::UnbindDynamicDelegates(UObject * InInstance) const
```

AST · строки 42–65

```
44 Цикл — for (int32 BindIdx = 0; BindIdx<ComponentDelegateBindings.Num(); BindIdx++)
46   Объявляет — const FBlueprintComponentDelegateBinding& Binding = ComponentDelegateBindings[BindIdx];
49   Если (const FObjectProperty* ObjProp = FindFProperty<FObjectProperty>(InInstance->GetClass(), Binding.ComponentPropertyName))
52     Если (UObject* Component = ObjProp->GetObjectPropertyValue_InContainer(InInstance))
55       Если (FMulticastDelegateProperty* MulticastDelegateProp = FindFProperty<FMulticastDelegateProperty>(Component->GetClass(), Binding.DelegatePropertyName))
58         Объявляет — FScriptDelegate Delegate;
59         Вызывает Delegate.BindUFunction(InInstance, Binding.FunctionNameToBind)
60         Вызывает MulticastDelegateProp->RemoveDelegate(Delegate, Component)
```

<a id="sym-1319725"></a>

## UComponentDelegateBinding::UnbindDynamicDelegatesForProperty

Source/Runtime/Engine/Private/ComponentDelegateBinding.cpp, строка 67 · function

```
void UComponentDelegateBinding::UnbindDynamicDelegatesForProperty(UObject * InInstance,const FObjectProperty * InObjectProperty) const
```

AST · строки 67–93

```
69 Цикл — for(int32 BindIdx=0; BindIdx<ComponentDelegateBindings.Num(); BindIdx++)
71   Объявляет — const FBlueprintComponentDelegateBinding& Binding = ComponentDelegateBindings[BindIdx];
72   Если (InObjectProperty->GetFName() == Binding.ComponentPropertyName)
74     Объявляет — const FObjectProperty* ObjProp = FindFProperty<FObjectProperty>(InInstance->GetClass(), Binding.ComponentPropertyName);
75     Если (ObjProp == InObjectProperty)
78       Если (UObject* Component = ObjProp->GetObjectPropertyValue_InContainer(InInstance))
81         Если (FMulticastDelegateProperty* MulticastDelegateProp = FindFProperty<FMulticastDelegateProperty>(Component->GetClass(), Binding.DelegatePropertyName))
84           Объявляет — FScriptDelegate Delegate;
85           Вызывает Delegate.BindUFunction(InInstance, Binding.FunctionNameToBind)
86           Вызывает MulticastDelegateProp->RemoveDelegate(Delegate, Component)
89       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1319726"></a>

## FDataCachePropertyWriter::FDataCachePropertyWriter

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 19 · function

```
FDataCachePropertyWriter::FDataCachePropertyWriter(const UObject * InCacheObject,FInstanceCacheDataBase & InInstanceData)
```

AST · строки 19–29

```
20 Инициализирует — : FObjectWriter(InInstanceData.SavedProperties) , CacheObject(InCacheObject) , InstanceData(InInstanceData)
25 Обновляет ArPortFlags операцией |= с PPF_ForceTaggedSerialization
28 Обновляет ArPortFlags операцией |= с PPF_DeepCompareInstances
```

<a id="sym-1319727"></a>

## FDataCachePropertyWriter::SerializeProperties

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 31 · function

```
void FDataCachePropertyWriter::SerializeProperties()
```

AST · строки 31–47

```
33 Если (CacheObject)
35   Объявляет — UClass* CacheObjectClass = CacheObject->GetClass();
36   Вызывает CacheObjectClass->SerializeTaggedProperties(*this, (uint8*)CacheObject, CacheObjectClass, (uint8*)CacheObject->GetArchetype())
39   Если (InstanceData.DuplicatedObjects.Num() > 0)
41     Вызывает InstanceData.DuplicatedObjects.StableSort([](const FDataCacheDuplicatedObjectData& One, const FDataCacheDuplicatedObjectData& Two) -> bool { return One.ObjectPathDepth < Two.ObjectPathDepth; })
```

<a id="sym-1319728"></a>

## FDataCachePropertyWriter::SerializeProperties::__anon70ba4e2e0102

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 42 · function

```
bool FDataCachePropertyWriter::SerializeProperties::__anon70ba4e2e0102(const FDataCacheDuplicatedObjectData& One, const FDataCacheDuplicatedObjectData& Two)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Возвращает One.ObjectPathDepth < Two.ObjectPathDepth
```

<a id="sym-1319729"></a>

## FDataCachePropertyWriter::~FDataCachePropertyWriter

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 49 · function

```
FDataCachePropertyWriter::~FDataCachePropertyWriter()
```

Передаёт управление DuplicatedObjectAnnotation.RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает DuplicatedObjectAnnotation.RemoveAllAnnotations()
```

<a id="sym-1319730"></a>

## FDataCachePropertyWriter::ShouldSkipProperty

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 54 · function

```
bool FDataCachePropertyWriter::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 54–67

```
57 Объявляет — UScriptStruct* ScriptStruct = InProperty->GetOwner<UScriptStruct>();
58 Объявляет — const bool bPropertyInImmutableStruct = ScriptStruct && ((ScriptStruct->StructFlags & STRUCT_Immutable) != 0);
60 Возвращает (!bPropertyInImmutableStruct && (InProperty->HasAnyPropertyFlags(CPF_Transient) || !InProperty->HasAnyPropertyFlags(CPF_Edit | CPF_Interp) || InProperty->IsA<FMulticastDelegateProperty>() || PropertiesToSkip.Contains(InProperty) ) )
```

<a id="sym-1319731"></a>

## FDataCachePropertyWriter::GetDuplicatedObject

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 69 · function

```
UObject * FDataCachePropertyWriter::GetDuplicatedObject(UObject * Object)
```

AST · строки 69–108

```
71 Объявляет — UObject* Result = Object;
72 Если (IsValid(Object))
75   Объявляет — FDuplicatedObject DupObjectInfo = DuplicatedObjectAnnotation.GetAnnotation( Object );
76   Если ( !DupObjectInfo.IsDefault() )
78     Записывает в Result значение DupObjectInfo.DuplicatedObject.GetEvenIfUnreachable()
80   Иначе
80     Если (Object->GetOuter() == CacheObject)
82       Записывает в Result значение DuplicateObject(Object, InstanceData.GetUniqueTransientObject(Object->GetClass()))
83       Вызывает InstanceData.DuplicatedObjects.Emplace(Result)
85     Иначе
87       Вызывает check(Object->IsIn(CacheObject))
90       Объявляет — UObject* DupOuter = GetDuplicatedObject(Object->GetOuter());
91       Если (DupOuter != nullptr)
94         Записывает в Result значение static_cast<UObject*>(FindObjectWithOuter(DupOuter, Object->GetClass(), Object->GetFName()))
96         Если (Result == nullptr)
99           Записывает в Result значение DuplicateObject(Object, DupOuter)
102         Вызывает DuplicatedObjectAnnotation.AddAnnotation( Object, FDuplicatedObject( Result ) )
107 Возвращает Result
```

<a id="sym-1319732"></a>

## FDataCachePropertyWriter::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 110 · function

```
FArchive & FDataCachePropertyWriter::operator <<(FName & Name)
```

Границы Ctags · строки 110–118

```
113 Объявляет — int32 ReferenceIndex = InstanceData.ReferencedNames.AddUnique(Name);
115 Операция — *this << ReferenceIndex
117 Возвращает *this
```

<a id="sym-1319733"></a>

## FDataCachePropertyWriter::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 120 · function

```
FArchive & FDataCachePropertyWriter::operator <<(UObject * & Object)
```

Границы Ctags · строки 120–139

```
122 Объявляет — UObject* SerializedObject = Object;
123 Если (Object && CacheObject && Object->IsIn(CacheObject))
125   Записывает в SerializedObject значение GetDuplicatedObject(Object)
129 Объявляет — int32 ReferenceIndex = INDEX_NONE;
130 Если (SerializedObject)
132   Записывает в ReferenceIndex значение InstanceData.ReferencedObjects.Num()
133   Вызывает InstanceData.ReferencedObjects.Add(SerializedObject)
136 Операция — *this << ReferenceIndex
138 Возвращает *this
```

<a id="sym-1319734"></a>

## FDataCachePropertyWriter::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 141 · function

```
FArchive & FDataCachePropertyWriter::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 141–146

```
143 Объявляет — UObject* Obj = LazyObjectPtr.Get();
144 Операция — *this << Obj
145 Возвращает *this
```

<a id="sym-1319735"></a>

## FDataCachePropertyWriter::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 148 · function

```
FArchive & FDataCachePropertyWriter::operator <<(FObjectPtr & ObjectPtr)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, ObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–151

```
150 Возвращает FArchiveUObject::SerializeObjectPtr(*this, ObjectPtr)
```

<a id="sym-1319736"></a>

## FComponentPropertyWriter::FComponentPropertyWriter

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 166 · function

```
FComponentPropertyWriter::FComponentPropertyWriter(const UActorComponent * Component,FActorComponentInstanceData & InInstanceData)
```

AST · строки 166–187

```
167 Инициализирует — : FDataCachePropertyWriter(Component, InInstanceData)
169 Если (Component)
171   Вызывает Component->GetUCSModifiedProperties(PropertiesToSkip)
173   Если (AActor* ComponentOwner = Component->GetOwner())
176     Если (Component == ComponentOwner->GetRootComponent())
178       Объявляет — UClass* ComponentClass = Component->GetClass();
179       Вызывает PropertiesToSkip.Add(ComponentClass->FindPropertyByName(USceneComponent::GetRelativeLocationPropertyName()))
180       Вызывает PropertiesToSkip.Add(ComponentClass->FindPropertyByName(USceneComponent::GetRelativeRotationPropertyName()))
181       Вызывает PropertiesToSkip.Add(ComponentClass->FindPropertyByName(USceneComponent::GetRelativeScale3DPropertyName()))
185   Вызывает SerializeProperties()
```

<a id="sym-1319737"></a>

## FActorPropertyWriter::FActorPropertyWriter

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 194 · function

```
FActorPropertyWriter::FActorPropertyWriter(const AActor * Actor,FActorInstanceData & InInstanceData)
```

AST · строки 194–201

```
195 Инициализирует — : FDataCachePropertyWriter(Actor, InInstanceData)
197 Если (Actor)
199   Вызывает SerializeProperties()
```

<a id="sym-1319738"></a>

## FDataCachePropertyReader::FDataCachePropertyReader

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 207 · function

```
FDataCachePropertyReader::FDataCachePropertyReader(FInstanceCacheDataBase & InInstanceData)
```

AST · строки 207–213

```
208 Инициализирует — : FObjectReader(InInstanceData.SavedProperties) , InstanceData(InInstanceData)
212 Обновляет ArPortFlags операцией |= с PPF_ForceTaggedSerialization
```

<a id="sym-1319739"></a>

## FDataCachePropertyReader::ShouldSkipProperty

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 215 · function

```
bool FDataCachePropertyReader::ShouldSkipProperty(const FProperty * InProperty) const
```

Возвращает результат PropertiesToSkip.Contains с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает PropertiesToSkip.Contains(InProperty)
```

<a id="sym-1319740"></a>

## FDataCachePropertyReader::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 220 · function

```
FArchive & FDataCachePropertyReader::operator <<(FName & Name)
```

Границы Ctags · строки 220–227

```
223 Объявляет — int32 ReferenceIndex = INDEX_NONE;
224 Операция — *this << ReferenceIndex
225 Записывает в Name значение InstanceData.ReferencedNames.IsValidIndex(ReferenceIndex) ? InstanceData.ReferencedNames[ReferenceIndex] : FName()
226 Возвращает *this
```

<a id="sym-1319741"></a>

## FDataCachePropertyReader::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 229 · function

```
FArchive & FDataCachePropertyReader::operator <<(UObject * & Object)
```

Границы Ctags · строки 229–236

```
232 Объявляет — int32 ReferenceIndex = INDEX_NONE;
233 Операция — *this << ReferenceIndex
234 Записывает в Object значение InstanceData.ReferencedObjects.IsValidIndex(ReferenceIndex) ? ToRawPtr(InstanceData.ReferencedObjects[ReferenceIndex]) : nullptr
235 Возвращает *this
```

<a id="sym-1319742"></a>

## FDataCachePropertyReader::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 238 · function

```
FArchive & FDataCachePropertyReader::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 238–243

```
240 Объявляет — UObject* Obj = LazyObjectPtr.Get();
241 Операция — *this << Obj
242 Возвращает *this
```

<a id="sym-1319743"></a>

## FDataCachePropertyReader::operator <<

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 245 · function

```
FArchive & FDataCachePropertyReader::operator <<(FObjectPtr & ObjectPtr)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, ObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 245–248

```
247 Возвращает FArchiveUObject::SerializeObjectPtr(*this, ObjectPtr)
```

<a id="sym-1319744"></a>

## FComponentPropertyReader::FComponentPropertyReader

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 257 · function

```
FComponentPropertyReader::FComponentPropertyReader(UActorComponent * InComponent,FActorComponentInstanceData & InInstanceData)
```

AST · строки 257–264

```
258 Инициализирует — : FDataCachePropertyReader(InInstanceData)
260 Вызывает InComponent->GetUCSModifiedProperties(PropertiesToSkip)
262 Объявляет — UClass* Class = InComponent->GetClass();
263 Вызывает Class->SerializeTaggedProperties(*this, (uint8*)InComponent, Class, (uint8*)InComponent->GetArchetype())
```

<a id="sym-1319745"></a>

## FActorPropertyReader::FActorPropertyReader

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 270 · function

```
FActorPropertyReader::FActorPropertyReader(AActor * InActor,FActorInstanceData & InInstanceData)
```

AST · строки 270–275

```
271 Инициализирует — : FDataCachePropertyReader(InInstanceData)
273 Объявляет — UClass* Class = InActor->GetClass();
274 Вызывает Class->SerializeTaggedProperties(*this, (uint8*)InActor, Class, (uint8*)InActor->GetArchetype())
```

<a id="sym-1319746"></a>

## FActorPropertyReader::ShouldSkipProperty

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 277 · function

```
bool FActorPropertyReader::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 277–298

```
280 Если (InProperty->HasAnyPropertyFlags(CPF_InstancedReference | CPF_ContainsInstancedReference))
282   Объявляет — const FObjectProperty* ObjProp = CastField<const FObjectProperty>(InProperty);
283   Если (!ObjProp)
285     Если (const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(InProperty))
287       Записывает в ObjProp значение CastField<const FObjectProperty>(ArrayProp->Inner)
291   Если (ObjProp && ObjProp->PropertyClass->IsChildOf<UActorComponent>())
293     Возвращает true
297 Возвращает FDataCachePropertyReader::ShouldSkipProperty(InProperty)
```

<a id="sym-1319747"></a>

## FDataCacheDuplicatedObjectData::FDataCacheDuplicatedObjectData

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 301 · function

```
FDataCacheDuplicatedObjectData::FDataCacheDuplicatedObjectData(UObject * InObject)
```

AST · строки 301–312

```
302 Инициализирует — : DuplicatedObject(InObject) , ObjectPathDepth(0)
305 Если (DuplicatedObject)
307   Цикл — for (UObject* Outer = DuplicatedObject; Outer; Outer = Outer->GetOuter())
309     Операция — ++ObjectPathDepth
```

<a id="sym-1319748"></a>

## FDataCacheDuplicatedObjectData::Serialize

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 314 · function

```
bool FDataCacheDuplicatedObjectData::Serialize(FArchive & Ar)
```

AST · строки 314–385

```
316 Операция — enum class EVersion : uint8 { InitialVersion = 0, // -----<new versions can be added above this line>------------------------------------------------- VersionPlusOne, LatestVersion = VersionPlusOne - 1 }
324 Объявляет — EVersion Version = EVersion::LatestVersion;
325 Операция — Ar << Version
327 Если (Version > EVersion::LatestVersion)
329   Вызывает Ar.SetError()
330   Возвращает true
333 Объявляет — FString ObjectClassPath;
334 Объявляет — FString ObjectOuterPath;
335 Объявляет — FName ObjectName;
336 Объявляет — uint32 ObjectPersistentFlags = 0;
337 Объявляет — TArray<uint8> ObjectData;
339 Если (Ar.IsSaving() && DuplicatedObject)
341   Объявляет — UClass* ObjectClass = DuplicatedObject->GetClass();
342   Записывает в ObjectClassPath значение ObjectClass ? ObjectClass->GetPathName() : FString()
343   Записывает в ObjectOuterPath значение DuplicatedObject->GetOuter() ? DuplicatedObject->GetOuter()->GetPathName() : FString()
344   Записывает в ObjectName значение DuplicatedObject->GetFName()
345   Записывает в ObjectPersistentFlags значение DuplicatedObject->GetFlags() & RF_Load
346   Если (ObjectClass)
348     Объявляет — FMemoryWriter MemAr(ObjectData);
349     Объявляет — FObjectAndNameAsStringProxyArchive Writer(MemAr, false);
350     Вызывает ObjectClass->SerializeTaggedProperties(Writer, (uint8*)DuplicatedObject, ObjectClass, nullptr)
354 Операция — Ar << ObjectClassPath
355 Операция — Ar << ObjectOuterPath
356 Операция — Ar << ObjectName
357 Операция — Ar << ObjectPersistentFlags
358 Операция — Ar << ObjectData
361 Если (Ar.IsLoading())
363   Записывает в DuplicatedObject значение nullptr
364   Если (!ObjectClassPath.IsEmpty())
367     Если (UClass* ObjectClass = LoadObject<UClass>(nullptr, *ObjectClassPath))
370       Если (UObject* FoundOuter = StaticFindObject(UObject::StaticClass(), nullptr, *ObjectOuterPath))
373         Записывает в DuplicatedObject значение NewObject<UObject>(FoundOuter, ObjectClass, *ObjectName.ToString(), (EObjectFlags)ObjectPersistentFlags)
376         Объявляет — FMemoryReader MemAr(ObjectData);
377         Объявляет — FObjectAndNameAsStringProxyArchive Reader(MemAr, false);
378         Вызывает ObjectClass->SerializeTaggedProperties(Reader, (uint8*)DuplicatedObject, ObjectClass, nullptr)
384 Возвращает true
```

<a id="sym-1319749"></a>

## FActorInstanceData::FActorInstanceData

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 387 · function

```
FActorInstanceData::FActorInstanceData(const AActor * SourceActor)
```

AST · строки 387–415

```
388 Инициализирует — : ActorClass(SourceActor->GetClass())
390 Объявляет — FActorPropertyWriter PropertyWriter(SourceActor, *this);
393 Объявляет — auto GetSizeOfEmptyArchive = []() -> int32 { const AActor* DummyActor = GetDefault<AActor>(); FActorInstanceData DummyInstanceData; FDataCachePropertyWriter NullWriter(nullptr, DummyInstanceData); UClass* DummyActorClass = DummyActor->GetClass(); // By serializing the component with itself as its defaults we guarantee that no properties will be written out DummyActorClass->SerializeTaggedProperties(NullWriter, (uint8*)DummyActor, DummyActorClass, (uint8*)DummyActor); check(DummyInstanceData.GetDuplicatedObjects().Num() == 0 && DummyInstanceData.GetReferencedObjects().Num() == 0); return DummyInstanceData.GetSavedProperties().Num(); };
407 Объявляет — static const int32 SizeOfEmptyArchive = GetSizeOfEmptyArchive();
411 Если (SavedProperties.Num() == SizeOfEmptyArchive)
413   Вызывает SavedProperties.Empty()
```

<a id="sym-1319750"></a>

## FActorInstanceData::FActorInstanceData::__anon70ba4e2e0202

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 394 · function

```
int32 FActorInstanceData::FActorInstanceData::__anon70ba4e2e0202()
```

Лямбда AST · строки 394–405

```
393 Захват лямбды — []
395 Объявляет — const AActor* DummyActor = GetDefault<AActor>();
396 Объявляет — FActorInstanceData DummyInstanceData;
397 Объявляет — FDataCachePropertyWriter NullWriter(nullptr, DummyInstanceData);
398 Объявляет — UClass* DummyActorClass = DummyActor->GetClass();
401 Вызывает DummyActorClass->SerializeTaggedProperties(NullWriter, (uint8*)DummyActor, DummyActorClass, (uint8*)DummyActor)
403 Вызывает check(DummyInstanceData.GetDuplicatedObjects().Num() == 0 && DummyInstanceData.GetReferencedObjects().Num() == 0)
404 Возвращает DummyInstanceData.GetSavedProperties().Num()
```

<a id="sym-1319751"></a>

## FActorInstanceData::GetActorClass

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 417 · function

```
const UClass * FActorInstanceData::GetActorClass() const
```

AST · строки 417–420

```
419 Возвращает *ActorClass
```

<a id="sym-1319752"></a>

## FActorInstanceData::ApplyToActor

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 422 · function

```
void FActorInstanceData::ApplyToActor(AActor * Actor,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 422–428

```
424 Если ((CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript || CacheApplyPhase == ECacheApplyPhase::NonConstructionScript) && SavedProperties.Num() > 0)
426   Объявляет — FActorPropertyReader ActorPropertyReader(Actor, *this);
```

<a id="sym-1319753"></a>

## FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 431 · function

```
FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo(const UActorComponent * SourceComponent)
```

AST · строки 431–434

```
432 Инициализирует — : FActorComponentInstanceSourceInfo(SourceComponent->GetArchetype(), SourceComponent->CreationMethod, SourceComponent->GetUCSSerializationIndex())
433 Пустое тело функции.
```

<a id="sym-1319754"></a>

## FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 436 · function

```
FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo(TObjectPtr<const UObject> InSourceComponentTemplate,EComponentCreationMethod InSourceComponentCreationMethod,int32 InSourceComponentTypeSerializedIndex)
```

AST · строки 436–441

```
437 Инициализирует — : SourceComponentTemplate(InSourceComponentTemplate) , SourceComponentCreationMethod(InSourceComponentCreationMethod) , SourceComponentTypeSerializedIndex(InSourceComponentTypeSerializedIndex)
440 Пустое тело функции.
```

<a id="sym-1319755"></a>

## FActorComponentInstanceSourceInfo::MatchesComponent

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 443 · function

```
bool FActorComponentInstanceSourceInfo::MatchesComponent(const UActorComponent * Component) const
```

AST · строки 443–446

```
445 Возвращает MatchesComponent(Component, Component->GetArchetype())
```

<a id="sym-1319756"></a>

## FActorComponentInstanceSourceInfo::MatchesComponent

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 448 · function

```
bool FActorComponentInstanceSourceInfo::MatchesComponent(const UActorComponent * Component,const UObject * ComponentTemplate) const
```

AST · строки 448–469

```
450 Если (SourceComponentTemplate && SourceComponentTemplate->GetClass() == ComponentTemplate->GetClass() && (SourceComponentTemplate == ComponentTemplate || (GIsReinstancing && SourceComponentTemplate->GetFName() == ComponentTemplate->GetFName())) && SourceComponentCreationMethod == Component->CreationMethod )
456   Если (SourceComponentCreationMethod != EComponentCreationMethod::UserConstructionScript)
458     Возвращает true
461   Если (SourceComponentTypeSerializedIndex >= 0)
463     Вызывает check(SourceComponentCreationMethod == EComponentCreationMethod::UserConstructionScript)
464     Возвращает SourceComponentTypeSerializedIndex == Component->GetUCSSerializationIndex()
468 Возвращает false
```

<a id="sym-1319757"></a>

## FActorComponentInstanceSourceInfo::AddReferencedObjects

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 471 · function

```
void FActorComponentInstanceSourceInfo::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SourceComponentTemplate. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает Collector.AddReferencedObject(SourceComponentTemplate)
```

<a id="sym-1319758"></a>

## FActorComponentInstanceData::FActorComponentInstanceData

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 477 · function

```
FActorComponentInstanceData::FActorComponentInstanceData()
```

AST · строки 477–481

```
478 Инициализирует — : SourceComponentTemplate(nullptr) , SourceComponentCreationMethod(EComponentCreationMethod::Native) , SourceComponentTypeSerializedIndex(INDEX_NONE)
481 Пустое тело функции.
```

<a id="sym-1319759"></a>

## FActorComponentInstanceData::FActorComponentInstanceData

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 483 · function

```
FActorComponentInstanceData::FActorComponentInstanceData(const UActorComponent * SourceComponent)
```

AST · строки 483–518

```
485 Вызывает check(SourceComponent)
486 Записывает в SourceComponentTemplate значение SourceComponent->GetArchetype()
487 Записывает в SourceComponentCreationMethod значение SourceComponent->CreationMethod
488 Записывает в SourceComponentTypeSerializedIndex значение SourceComponent->GetUCSSerializationIndex()
490 Если (SourceComponent->IsEditableWhenInherited())
492   Объявляет — FComponentPropertyWriter ComponentPropertyWriter(SourceComponent, *this);
495   Объявляет — auto GetSizeOfEmptyArchive = []() -> int32 { const UActorComponent* DummyComponent = GetDefault<UActorComponent>(); FActorComponentInstanceData DummyInstanceData; FComponentPropertyWriter NullWriter(nullptr, DummyInstanceData); UClass* ComponentClass = DummyComponent->GetClass(); // By serializing the component with itself as its defaults we guarantee that no properties will be written out ComponentClass->SerializeTaggedProperties(NullWriter, (uint8*)DummyComponent, ComponentClass, (uint8*)DummyComponent); check(DummyInstanceData.GetDuplicatedObjects().Num() == 0 && DummyInstanceData.GetReferencedObjects().Num() == 0); return DummyInstanceData.GetSavedProperties().Num(); };
509   Объявляет — static const int32 SizeOfEmptyArchive = GetSizeOfEmptyArchive();
513   Если (SavedProperties.Num() == SizeOfEmptyArchive)
515     Вызывает SavedProperties.Empty()
```

<a id="sym-1319760"></a>

## FActorComponentInstanceData::FActorComponentInstanceData::__anon70ba4e2e0302

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 496 · function

```
int32 FActorComponentInstanceData::FActorComponentInstanceData::__anon70ba4e2e0302()
```

Лямбда AST · строки 496–507

```
495 Захват лямбды — []
497 Объявляет — const UActorComponent* DummyComponent = GetDefault<UActorComponent>();
498 Объявляет — FActorComponentInstanceData DummyInstanceData;
499 Объявляет — FComponentPropertyWriter NullWriter(nullptr, DummyInstanceData);
500 Объявляет — UClass* ComponentClass = DummyComponent->GetClass();
503 Вызывает ComponentClass->SerializeTaggedProperties(NullWriter, (uint8*)DummyComponent, ComponentClass, (uint8*)DummyComponent)
505 Вызывает check(DummyInstanceData.GetDuplicatedObjects().Num() == 0 && DummyInstanceData.GetReferencedObjects().Num() == 0)
506 Возвращает DummyInstanceData.GetSavedProperties().Num()
```

<a id="sym-1319761"></a>

## FActorComponentInstanceData::MatchesComponent

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 520 · function

```
bool FActorComponentInstanceData::MatchesComponent(const UActorComponent * Component,const UObject * ComponentTemplate) const
```

AST · строки 520–523

```
522 Возвращает FActorComponentInstanceSourceInfo(SourceComponentTemplate, SourceComponentCreationMethod, SourceComponentTypeSerializedIndex).MatchesComponent(Component, ComponentTemplate)
```

<a id="sym-1319762"></a>

## FActorComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 525 · function

```
void FActorComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 525–557

```
529 Если ((CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript || CacheApplyPhase == ECacheApplyPhase::NonConstructionScript) && SavedProperties.Num() > 0)
531   Если (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript)
533     Вызывает Component->DetermineUCSModifiedProperties()
535   Иначе
535     Если (CacheApplyPhase == ECacheApplyPhase::NonConstructionScript)
538       Вызывает Component->ClearUCSModifiedProperties()
541   Перебор — for (const FDataCacheDuplicatedObjectData& DuplicatedObjectData : GetDuplicatedObjects())
543     Если (DuplicatedObjectData.DuplicatedObject)
545       Если (UObject* OtherObject = StaticFindObjectFast(nullptr, Component, DuplicatedObjectData.DuplicatedObject->GetFName()))
547         Вызывает OtherObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
549       Вызывает DuplicatedObjectData.DuplicatedObject->Rename(nullptr, Component, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
553   Объявляет — FComponentPropertyReader ComponentPropertyReader(Component, *this);
555   Вызывает Component->PostApplyToComponent()
```

<a id="sym-1319763"></a>

## FInstanceCacheDataBase::GetUniqueTransientObject

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 559 · function

```
UObject * FInstanceCacheDataBase::GetUniqueTransientObject(UClass * ForClass)
```

AST · строки 559–575

```
561 Если (ForClass->ClassWithin && ForClass->ClassWithin != ForClass && ForClass->ClassWithin != UObject::StaticClass())
566   Объявляет — FScopedAllowAbstractClassAllocation AllowAbstract;
567   Возвращает NewObject<UObject>(GetUniqueTransientObject(ForClass->ClassWithin), ForClass->ClassWithin, NAME_None, RF_Transient)
569 Иначе
569   Если (UniqueTransientPackage.DuplicatedObject == nullptr)
571     Объявляет — FScopedAllowAbstractClassAllocation AllowAbstract;
572     Записывает в UniqueTransientPackage значение FDataCacheDuplicatedObjectData(NewObject<UObject>(GetTransientPackage()))
574 Возвращает UniqueTransientPackage.DuplicatedObject
```

<a id="sym-1319764"></a>

## FInstanceCacheDataBase::~FInstanceCacheDataBase

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 577 · prototype

```
FInstanceCacheDataBase::~FInstanceCacheDataBase()
```

Явное объявление · строки 577–577

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1319765"></a>

## FInstanceCacheDataBase::AddReferencedObjects

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 579 · function

```
void FInstanceCacheDataBase::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ReferencedObjects. Сам вызов записан как отдельная инструкция.

AST · строки 579–582

```
581 Вызывает Collector.AddReferencedObjects(ReferencedObjects)
```

<a id="sym-1319766"></a>

## FActorComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 584 · function

```
void FActorComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 584–588

```
586 Вызывает Super::AddReferencedObjects(Collector)
587 Вызывает Collector.AddReferencedObject(SourceComponentTemplate)
```

<a id="sym-1319767"></a>

## FComponentInstanceDataCache::FComponentInstanceDataCache

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 590 · function

```
FComponentInstanceDataCache::FComponentInstanceDataCache(const AActor * Actor)
```

AST · строки 590–636

```
592 Если (Actor != nullptr)
594   Объявляет — const bool bIsChildActor = Actor->IsChildActor();
596   Объявляет — TInlineComponentArray<UActorComponent*> Components(Actor);
598   Вызывает ComponentsInstanceData.Reserve(Components.Num())
601   Перебор — for (UActorComponent* Component : Components)
603     Если (bIsChildActor || Component->IsCreatedByConstructionScript())
605       Объявляет — TStructOnScope<FActorComponentInstanceData> ComponentInstanceData = Component->GetComponentInstanceData();
606       Если (ComponentInstanceData.IsValid())
608         Вызывает ComponentsInstanceData.Add(MoveTemp(ComponentInstanceData))
611     Иначе
611       Если (Component->CreationMethod == EComponentCreationMethod::Instance)
614         Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
616           Если (SceneComponent->GetAttachParent() && SceneComponent->GetAttachParent()->IsCreatedByConstructionScript())
619             Объявляет — USceneComponent* RelativeToComponent = Actor->GetRootComponent();
620             Если (RelativeToComponent == nullptr)
622               Записывает в RelativeToComponent значение SceneComponent->GetAttachParent()
623               Цикл с условием — while (RelativeToComponent->GetAttachParent() && RelativeToComponent->GetAttachParent()->GetOwner() == Actor)
625                 Записывает в RelativeToComponent значение RelativeToComponent->GetAttachParent()
629             Вызывает SceneComponent->ConditionalUpdateComponentToWorld()
630             Вызывает InstanceComponentTransformToRootMap.Add(SceneComponent, SceneComponent->GetComponentTransform().GetRelativeTransform(RelativeToComponent->GetComponentTransform()))
```

<a id="sym-1319768"></a>

## FComponentInstanceDataCache::Serialize

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 638 · function

```
void FComponentInstanceDataCache::Serialize(FArchive & Ar)
```

AST · строки 638–672

```
640 Операция — enum class EVersion : uint8 { InitialVersion = 0, // -----<new versions can be added above this line>------------------------------------------------- VersionPlusOne, LatestVersion = VersionPlusOne - 1 }
648 Объявляет — EVersion Version = EVersion::LatestVersion;
649 Операция — Ar << Version
651 Если (Version > EVersion::LatestVersion)
653   Вызывает Ar.SetError()
654   Завершает вызов без значения
658 Если (Ar.IsLoading())
662   Объявляет — TArray<TStructOnScope<FActorComponentInstanceData>> TempInstanceData;
663   Операция — Ar << TempInstanceData
664   Вызывает CopySerializableProperties(MoveTemp(TempInstanceData))
666 Иначе
668   Операция — Ar << ComponentsInstanceData
671 Операция — Ar << InstanceComponentTransformToRootMap
```

<a id="sym-1319769"></a>

## FComponentInstanceDataCache::GetComponentHierarchy

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 674 · function

```
void FComponentInstanceDataCache::GetComponentHierarchy(const AActor * Actor,TArray<UActorComponent *,TInlineAllocator<NumInlinedActorComponents>> & OutComponentHierarchy)
```

AST · строки 674–749

```
678 Вызывает OutComponentHierarchy.Reset(Actor->GetComponents().Num())
680 Объявляет — auto AddComponentHierarchy = [Actor, &OutComponentHierarchy](USceneComponent* Component) { int32 FirstProcessIndex = OutComponentHierarchy.Num(); // Add this to our list and make it our starting node OutComponentHierarchy.Add(Component); int32 CompsToProcess = 1; while (CompsToProcess) { // track how many elements were here const int32 StartingProcessedCount = OutComponentHierarchy.Num(); // process the currently unprocessed elements for (int32 ProcessIndex = 0; ProcessIndex < CompsToProcess; ++ProcessIndex) { USceneComponent* SceneComponent = CastChecked<USceneComponent>(OutComponentHierarchy[FirstProcessIndex + ProcessIndex]); // add all children to the end of the array for (int32 ChildIndex = 0; ChildIndex < SceneComponent->GetNumChildrenComponents(); ++ChildIndex) { if (USceneComponent* ChildComponent = SceneComponent->GetChildComponent(ChildIndex)) { // We don't want to recurse in to child actors (or any other attached actor) when applying the instance cache, // components within a child actor are handled by applying the instance data to the child actor component if (ChildComponent->GetOwner() == Actor) { OutComponentHierarchy.Add(ChildComponent); } } } } // next loop start with the nodes we just added FirstProcessIndex = StartingProcessedCount; CompsToProcess = OutComponentHierarchy.Num() - StartingProcessedCount; } };
720 Если (USceneComponent* RootComponent = Actor->GetRootComponent())
722   Вызывает AddComponentHierarchy(RootComponent)
725 Перебор — for (UActorComponent* Component : Actor->GetComponents())
727   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
729     Если (SceneComponent != Actor->GetRootComponent())
735       Объявляет — USceneComponent* ParentComponent = SceneComponent->GetAttachParent();
736       Если ((ParentComponent == nullptr) || (ParentComponent->GetOwner() != Actor) || (!SceneComponent->IsRegistered() && !ParentComponent->GetAttachChildren().Contains(SceneComponent)))
740         Вызывает AddComponentHierarchy(SceneComponent)
744   Иначе
744     Если (Component)
746       Вызывает OutComponentHierarchy.Add(Component)
```

<a id="sym-1319770"></a>

## FComponentInstanceDataCache::GetComponentHierarchy::__anon70ba4e2e0402

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 681 · function

```
FComponentInstanceDataCache::GetComponentHierarchy::__anon70ba4e2e0402(USceneComponent* Component)
```

Лямбда AST · строки 681–718

```
680 Захват лямбды — [Actor, &OutComponentHierarchy]
682 Объявляет — int32 FirstProcessIndex = OutComponentHierarchy.Num();
685 Вызывает OutComponentHierarchy.Add(Component)
687 Объявляет — int32 CompsToProcess = 1;
689 Цикл с условием — while (CompsToProcess)
692   Объявляет — const int32 StartingProcessedCount = OutComponentHierarchy.Num();
695   Цикл — for (int32 ProcessIndex = 0; ProcessIndex < CompsToProcess; ++ProcessIndex)
697     Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(OutComponentHierarchy[FirstProcessIndex + ProcessIndex]);
700     Цикл — for (int32 ChildIndex = 0; ChildIndex < SceneComponent->GetNumChildrenComponents(); ++ChildIndex)
702       Если (USceneComponent* ChildComponent = SceneComponent->GetChildComponent(ChildIndex))
706         Если (ChildComponent->GetOwner() == Actor)
708           Вызывает OutComponentHierarchy.Add(ChildComponent)
715   Записывает в FirstProcessIndex значение StartingProcessedCount
716   Записывает в CompsToProcess значение OutComponentHierarchy.Num() - StartingProcessedCount
```

<a id="sym-1319771"></a>

## FComponentInstanceDataCache::ApplyToActor

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 751 · function

```
void FComponentInstanceDataCache::ApplyToActor(AActor * Actor,const ECacheApplyPhase CacheApplyPhase) const
```

AST · строки 751–802

```
753 Если (Actor != nullptr)
755   Объявляет — TInlineComponentArray<UActorComponent*> Components;
756   Вызывает GetComponentHierarchy(Actor, Components)
759   Объявляет — TBitArray<> ComponentInstanceDataToConsider(true, ComponentsInstanceData.Num());
760   Цикл — for (int32 Index = 0; Index < ComponentsInstanceData.Num(); ++Index)
762     Если (!ComponentsInstanceData[Index].IsValid())
764       Записывает в ComponentInstanceDataToConsider[Index] значение false
768   Объявляет — const bool bIsChildActor = Actor->IsChildActor();
769   Перебор — for (UActorComponent* ComponentInstance : Components)
771     Если (ComponentInstance && (bIsChildActor || ComponentInstance->IsCreatedByConstructionScript()))
774       Объявляет — const UObject* ComponentTemplate = ComponentInstance->GetArchetype();
776       Цикл — for (TConstSetBitIterator<> ComponentInstanceDataIt(ComponentInstanceDataToConsider); ComponentInstanceDataIt; ++ComponentInstanceDataIt)
778         Объявляет — const TStructOnScope<FActorComponentInstanceData>& ComponentInstanceData = ComponentsInstanceData[ComponentInstanceDataIt.GetIndex()];
779         Если (ComponentInstanceData->MatchesComponent(ComponentInstance, ComponentTemplate))
781           Вызывает ComponentInstanceData->ApplyToComponent(ComponentInstance, CacheApplyPhase)
782           Записывает в ComponentInstanceDataToConsider[ComponentInstanceDataIt.GetIndex()] значение false
783           Выходит из ближайшего цикла или switch — break;
790   Перебор — for (const auto& InstanceTransformPair : InstanceComponentTransformToRootMap)
792     Вызывает check(Actor->GetRootComponent())
794     Объявляет — USceneComponent* SceneComponent = InstanceTransformPair.Key;
795     Если (SceneComponent && !IsValid(SceneComponent))
797       Вызывает SceneComponent->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
798       Вызывает SceneComponent->SetRelativeTransform(InstanceTransformPair.Value)
```

<a id="sym-1319772"></a>

## FComponentInstanceDataCache::FindAndReplaceInstances

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 804 · function

```
void FComponentInstanceDataCache::FindAndReplaceInstances(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 804–830

```
806 Перебор — for (TStructOnScope<FActorComponentInstanceData>& ComponentInstanceData : ComponentsInstanceData)
808   Если (ComponentInstanceData.IsValid())
810     Вызывает ComponentInstanceData->FindAndReplaceInstances(OldToNewInstanceMap)
813 Объявляет — TArray<USceneComponent*> SceneComponents;
814 Вызывает ObjectPtrDecay(InstanceComponentTransformToRootMap).GenerateKeyArray(SceneComponents)
816 Перебор — for (USceneComponent* SceneComponent : SceneComponents)
818   Если (UObject* const* NewSceneComponent = OldToNewInstanceMap.Find(SceneComponent))
820     Если (*NewSceneComponent)
822       Вызывает InstanceComponentTransformToRootMap.Add(CastChecked<USceneComponent>(*NewSceneComponent), InstanceComponentTransformToRootMap.FindAndRemoveChecked(SceneComponent))
824     Иначе
826       Вызывает InstanceComponentTransformToRootMap.Remove(SceneComponent)
```

<a id="sym-1319773"></a>

## FComponentInstanceDataCache::AddReferencedObjects

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 832 · function

```
void FComponentInstanceDataCache::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 832–843

```
834 Вызывает Collector.AddReferencedObjects(InstanceComponentTransformToRootMap)
836 Перебор — for (TStructOnScope<FActorComponentInstanceData>& ComponentInstanceData : ComponentsInstanceData)
838   Если (ComponentInstanceData.IsValid())
840     Вызывает ComponentInstanceData->AddReferencedObjects(Collector)
```

<a id="sym-1319774"></a>

## FComponentInstanceDataCache::CopySerializableProperties

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 845 · function

```
void FComponentInstanceDataCache::CopySerializableProperties(TArray<TStructOnScope<FActorComponentInstanceData>> InComponentsInstanceData)
```

AST · строки 845–874

```
847 Объявляет — auto CopyProperties = [](TStructOnScope<FActorComponentInstanceData>& DestData, const TStructOnScope<FActorComponentInstanceData>& SrcData) { for (TFieldIterator<const FProperty> PropertyIt(SrcData.GetStruct(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::IncludeDeprecated, EFieldIteratorFlags::ExcludeInterfaces); PropertyIt; ++PropertyIt) { const void* SrcValuePtr = PropertyIt->ContainerPtrToValuePtr<void>(SrcData.Get()); void* DestValuePtr = PropertyIt->ContainerPtrToValuePtr<void>(DestData.Get()); PropertyIt->CopyCompleteValue(DestValuePtr, SrcValuePtr); } };
857 Перебор — for (TStructOnScope<FActorComponentInstanceData>& InstanceData : InComponentsInstanceData)
859   Объявляет — TStructOnScope<FActorComponentInstanceData>* DestInstanceData = ComponentsInstanceData.FindByPredicate([&InstanceData](TStructOnScope<FActorComponentInstanceData>& InInstanceData) { return InstanceData->GetComponentTemplate() == InInstanceData->GetComponentTemplate() && InstanceData.GetStruct() == InInstanceData.GetStruct(); });
864   Если (DestInstanceData)
866     Вызывает CopyProperties(*DestInstanceData, InstanceData)
869   Иначе
871     Вызывает ComponentsInstanceData.Add(MoveTemp(InstanceData))
```

<a id="sym-1319775"></a>

## FComponentInstanceDataCache::CopySerializableProperties::__anon70ba4e2e0502

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 848 · function

```
FComponentInstanceDataCache::CopySerializableProperties::__anon70ba4e2e0502(TStructOnScope<FActorComponentInstanceData>& DestData, const TStructOnScope<FActorComponentInstanceData>& SrcData)
```

Лямбда AST · строки 848–855

```
847 Захват лямбды — []
849 Цикл — for (TFieldIterator<const FProperty> PropertyIt(SrcData.GetStruct(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::IncludeDeprecated, EFieldIteratorFlags::ExcludeInterfaces); PropertyIt; ++PropertyIt)
851   Объявляет — const void* SrcValuePtr = PropertyIt->ContainerPtrToValuePtr<void>(SrcData.Get());
852   Объявляет — void* DestValuePtr = PropertyIt->ContainerPtrToValuePtr<void>(DestData.Get());
853   Вызывает PropertyIt->CopyCompleteValue(DestValuePtr, SrcValuePtr)
```

<a id="sym-1319776"></a>

## FComponentInstanceDataCache::CopySerializableProperties::__anon70ba4e2e0602

Source/Runtime/Engine/Private/ComponentInstanceDataCache.cpp, строка 860 · function

```
FComponentInstanceDataCache::CopySerializableProperties::__anon70ba4e2e0602(TStructOnScope<FActorComponentInstanceData>& InInstanceData)
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [&InstanceData]
861 Возвращает InstanceData->GetComponentTemplate() == InInstanceData->GetComponentTemplate() && InstanceData.GetStruct() == InInstanceData.GetStruct()
```

<a id="sym-1319777"></a>

## FComponentReregisterContextBase::UnRegister

Source/Runtime/Engine/Private/ComponentReregisterContext.cpp, строка 6 · function

```
UWorld * FComponentReregisterContextBase::UnRegister(UActorComponent * InComponent)
```

AST · строки 6–25

```
8 Объявляет — UWorld* World = nullptr;
10 Вызывает check(InComponent)
11 Вызывает checkf(!InComponent->IsUnreachable(), TEXT("%s"), *InComponent->GetFullName())
13 Если (InComponent->IsRegistered() && InComponent->GetWorld())
16   Записывает в World значение InComponent->GetWorld()
17   Объявляет — FNavigationLockContext NavUpdateLock(World);
20   Вызывает InComponent->ExecuteUnregisterEvents()
22   Записывает в InComponent->WorldPrivate значение nullptr
24 Возвращает World
```

<a id="sym-1319778"></a>

## FComponentReregisterContextBase::ReRegister

Source/Runtime/Engine/Private/ComponentReregisterContext.cpp, строка 27 · function

```
void FComponentReregisterContextBase::ReRegister(UActorComponent * InComponent,UWorld * InWorld)
```

AST · строки 27–51

```
29 Вызывает check(InComponent)
31 Если ( IsValid(InComponent) )
34   Вызывает check(InWorld != NULL)
36   Если ( InComponent->IsRegistered() )
41     Вызывает UE_LOGF(LogActorComponent, Log, "~FComponentReregisterContext: (%ls) Component already registered.", *InComponent->GetPathName())
42     Вызывает InComponent->ExecuteUnregisterEvents()
45   Записывает в InComponent->WorldPrivate значение InWorld
46   Объявляет — FNavigationLockContext NavUpdateLock(InWorld);
49   Вызывает InComponent->ExecuteRegisterEvents()
```

<a id="sym-1319779"></a>

## ComponentUtils::GetSimpleConstructionScript

Source/Runtime/Engine/Private/ComponentUtils.cpp, строка 15 · function

```
USimpleConstructionScript const * ComponentUtils::GetSimpleConstructionScript(USceneComponent const * Component)
```

AST · строки 15–32

```
17 Объявляет — USimpleConstructionScript const* BlueprintSCS = NULL;
19 Вызывает check(Component)
20 Объявляет — UObject const* ComponentOuter = Component->GetOuter();
22 Если (UBlueprint const* const OuterBlueprint = Cast<UBlueprint const>(ComponentOuter))
24   Записывает в BlueprintSCS значение OuterBlueprint->SimpleConstructionScript
26 Иначе
26   Если (UBlueprintGeneratedClass const* const GeneratedClass = Cast<UBlueprintGeneratedClass>(ComponentOuter))
28     Записывает в BlueprintSCS значение GeneratedClass->SimpleConstructionScript
31 Возвращает BlueprintSCS
```

<a id="sym-1319780"></a>

## ComponentUtils::FindCorrespondingSCSNode

Source/Runtime/Engine/Private/ComponentUtils.cpp, строка 34 · function

```
USCS_Node * ComponentUtils::FindCorrespondingSCSNode(USceneComponent const * ComponentObj)
```

AST · строки 34–48

```
36 Если (USimpleConstructionScript const* BlueprintSCS = GetSimpleConstructionScript(ComponentObj))
38   Перебор — for (USCS_Node* SCSNode : BlueprintSCS->GetAllNodes())
40     Если (SCSNode && SCSNode->ComponentTemplate == ComponentObj)
42       Возвращает SCSNode
47 Возвращает nullptr
```

<a id="sym-1319781"></a>

## ComponentUtils::GetAttachedParent

Source/Runtime/Engine/Private/ComponentUtils.cpp, строка 56 · function

```
USceneComponent * ComponentUtils::GetAttachedParent(USceneComponent const * SceneComponentObject)
```

AST · строки 56–79

```
58 Объявляет — USceneComponent* SceneParent = SceneComponentObject->GetAttachParent();
59 Если (SceneParent == nullptr)
61   Объявляет — USCS_Node* const SCSNode = FindCorrespondingSCSNode(SceneComponentObject);
63   Если (SCSNode == nullptr)
65     Возвращает nullptr
68   Объявляет — USimpleConstructionScript const* BlueprintSCS = GetSimpleConstructionScript(SceneComponentObject);
69   Вызывает check(BlueprintSCS != nullptr)
71   Объявляет — USCS_Node* const ParentSCSNode = BlueprintSCS->FindParentNode(SCSNode);
72   Если (ParentSCSNode != nullptr)
74     Записывает в SceneParent значение Cast<USceneComponent>(ParentSCSNode->ComponentTemplate)
78 Возвращает SceneParent
```

<a id="sym-1319782"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 71 · prototype

```
DEFINE_LOG_CATEGORY(LogActorComponent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1319783"></a>

## FRegisterComponentContext::FRegisterComponentContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 137 · function

```
FRegisterComponentContext::FRegisterComponentContext(UWorld * InWorld)
```

AST · строки 137–142

```
138 Инициализирует — : World(InWorld) , Timeout(UE::FTimeout::AlwaysExpired()) , IncrementalUpdateAddPrimitiveBatchSize(0) , IncrementalUpdateNumComponentsToUpdate(0)
142 Пустое тело функции.
```

<a id="sym-1319784"></a>

## FRegisterComponentContext::~FRegisterComponentContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 144 · function

```
FRegisterComponentContext::~FRegisterComponentContext()
```

Передаёт управление Process без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Process()
```

<a id="sym-1319785"></a>

## FRegisterComponentContext::AddPrimitive

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 149 · function

```
void FRegisterComponentContext::AddPrimitive(UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 149–157

```
151 Вызывает checkSlow(!AddPrimitiveBatches.Contains(PrimitiveComponent))
152 Вызывает AddPrimitiveBatches.Add(PrimitiveComponent)
153 Если ((IncrementalUpdateAddPrimitiveBatchSize > 0) && (AddPrimitiveBatches.Num() >= IncrementalUpdateAddPrimitiveBatchSize))
155   Вызывает Process()
```

<a id="sym-1319786"></a>

## FRegisterComponentContext::AddSendRenderDynamicData

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 159 · function

```
void FRegisterComponentContext::AddSendRenderDynamicData(UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 159–163

```
161 Вызывает checkSlow(!SendRenderDynamicDataPrimitives.Contains(PrimitiveComponent))
162 Вызывает SendRenderDynamicDataPrimitives.Add(PrimitiveComponent)
```

<a id="sym-1319787"></a>

## FRegisterComponentContext::SendRenderDynamicData

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 165 · function

```
void FRegisterComponentContext::SendRenderDynamicData(FRegisterComponentContext * Context,UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 165–175

```
167 Если (Context)
169   Вызывает Context->AddSendRenderDynamicData(PrimitiveComponent)
171 Иначе
173   Вызывает PrimitiveComponent->SendRenderDynamicData_Concurrent()
```

<a id="sym-1319788"></a>

## FRegisterComponentContext::SetIncrementalUpdateTimeout

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 177 · function

```
FRegisterComponentContext & FRegisterComponentContext::SetIncrementalUpdateTimeout(const UE::FTimeout & InTimeout)
```

Границы Ctags · строки 177–181

```
179 Записывает в Timeout значение InTimeout
180 Возвращает *this
```

<a id="sym-1319789"></a>

## FRegisterComponentContext::SetIncrementalUpdateAddPrimitiveBatchSize

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 183 · function

```
FRegisterComponentContext & FRegisterComponentContext::SetIncrementalUpdateAddPrimitiveBatchSize(int32 Value)
```

Границы Ctags · строки 183–187

```
185 Записывает в IncrementalUpdateAddPrimitiveBatchSize значение Value
186 Возвращает *this
```

<a id="sym-1319790"></a>

## FRegisterComponentContext::SetIncrementalUpdateNumComponentsToUpdate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 189 · function

```
FRegisterComponentContext & FRegisterComponentContext::SetIncrementalUpdateNumComponentsToUpdate(int32 Value)
```

Границы Ctags · строки 189–193

```
191 Записывает в IncrementalUpdateNumComponentsToUpdate значение Value
192 Возвращает *this
```

<a id="sym-1319791"></a>

## FRegisterComponentContext::SetAsyncRegisterLevelContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 195 · function

```
FRegisterComponentContext & FRegisterComponentContext::SetAsyncRegisterLevelContext(FAsyncRegisterLevelContext * Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 195–198

```
197 Возвращает *this
```

<a id="sym-1319792"></a>

## FRegisterComponentContext::OnIncrementalRegisterComponentsDone

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 200 · function

```
bool FRegisterComponentContext::OnIncrementalRegisterComponentsDone()
```

AST · строки 200–206

```
204 Вызывает Process()
205 Возвращает true
```

<a id="sym-1319793"></a>

## FRegisterComponentContext::Process

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 208 · function

```
void FRegisterComponentContext::Process()
```

AST с фрагментами · строки 208–265

```
210 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRegisterComponentContext::Process)
212 Если (AddPrimitiveBatches.Num())
214   Объявляет — FSceneInterface* Scene = World->Scene;
215   Объявляет — const bool bAppCanEverRender = FApp::CanEverRender();
217   Объявляет — bool bSingleThreaded = !FApp::ShouldUseThreadingForPerformance();
218   Ветка препроцессора — #if WITH_EDITOR
221     Обновляет bSingleThreaded операцией |= с FStaticMeshCompilingManager::Get().IsAsyncStaticMeshCompilationEnabled()
223   Вызывает ParallelFor(AddPrimitiveBatches.Num(), [&](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); UPrimitiveComponent* Component = AddPrimitiveBatches[Index]; // AActor::PostRegisterAllComponents (called by AActor::IncrementalRegisterComponents) can trigger code // that either unregisters or re-registers components. If unregistered, skip this component. // If re-registered, FRegisterComponentContext is not passed, so SceneProxy can be created. if (IsValid(Component) && Component->IsRegistered()) { if (Component->IsRenderStateCreated() || !bAppCanEverRender) { // Skip if SceneProxy is already created if (Component->SceneProxy == nullptr) { Scene->AddPrimitive(Component); } } else // Fallback for some edge case where the component renderstate are missing { Component->CreateRenderState_Concurrent(nullptr); } } }, bSingleThreaded )
250   Вызывает AddPrimitiveBatches.Empty()
253 Перебор — for (UPrimitiveComponent* Primitive : SendRenderDynamicDataPrimitives)
256   Если (::IsValid(Primitive))
258     Вызывает Primitive->SendRenderDynamicData_Concurrent()
261 Вызывает SendRenderDynamicDataPrimitives.Empty()
263 Вызывает check(AddPrimitiveBatches.IsEmpty())
264 Вызывает check(SendRenderDynamicDataPrimitives.IsEmpty())
```

<a id="sym-1319794"></a>

## FRegisterComponentContext::Process::__anonf2231a190102

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 225 · function

```
FRegisterComponentContext::Process::__anonf2231a190102(int32 Index)
```

Лямбда AST · строки 225–247

```
224 Захват лямбды — [&]
226 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
227 Объявляет — UPrimitiveComponent* Component = AddPrimitiveBatches[Index];
232 Если (IsValid(Component) && Component->IsRegistered())
234   Если (Component->IsRenderStateCreated() || !bAppCanEverRender)
237     Если (Component->SceneProxy == nullptr)
239       Вызывает Scene->AddPrimitive(Component)
242   Иначе
244     Вызывает Component->CreateRenderState_Concurrent(nullptr)
```

<a id="sym-1319795"></a>

## UpdateAllPrimitiveSceneInfosForSingleComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 267 · function

```
void UpdateAllPrimitiveSceneInfosForSingleComponent(UActorComponent * InComponent,TSet<FSceneInterface * > * InScenesToUpdateAllPrimitiveSceneInfosForBatching)
```

AST · строки 267–286

```
269 Если (FSceneInterface* Scene = InComponent->GetScene())
271   Если (InScenesToUpdateAllPrimitiveSceneInfosForBatching == nullptr)
273     Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
276     Вызывает ENQUEUE_RENDER_COMMAND(UpdateAllPrimitiveSceneInfosCmd)([Scene](FRHICommandListImmediate& RHICmdList) { Scene->UpdateAllPrimitiveSceneInfos(RHICmdList); })
280   Иначе
283     Вызывает InScenesToUpdateAllPrimitiveSceneInfosForBatching->Add(Scene)
```

<a id="sym-1319796"></a>

## UpdateAllPrimitiveSceneInfosForSingleComponent::__anonf2231a190202

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 276 · function

```
UpdateAllPrimitiveSceneInfosForSingleComponent::__anonf2231a190202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 276–278

```
276 Захват лямбды — [Scene]
277 Вызывает Scene->UpdateAllPrimitiveSceneInfos(RHICmdList)
```

<a id="sym-1319797"></a>

## UpdateAllPrimitiveSceneInfosForSingleComponentInterface

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 288 · function

```
void UpdateAllPrimitiveSceneInfosForSingleComponentInterface(IPrimitiveComponent * InComponentInterface,TSet<FSceneInterface * > * InScenesToUpdateAllPrimitiveSceneInfosForBatching)
```

AST · строки 288–307

```
290 Если (FSceneInterface* Scene = InComponentInterface->GetScene())
292   Если (InScenesToUpdateAllPrimitiveSceneInfosForBatching == nullptr)
294     Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
297     Вызывает ENQUEUE_RENDER_COMMAND(UpdateAllPrimitiveSceneInfosCmd)([Scene](FRHICommandListImmediate& RHICmdList) { Scene->UpdateAllPrimitiveSceneInfos(RHICmdList); })
301   Иначе
304     Вызывает InScenesToUpdateAllPrimitiveSceneInfosForBatching->Add(Scene)
```

<a id="sym-1319798"></a>

## UpdateAllPrimitiveSceneInfosForSingleComponentInterface::__anonf2231a190302

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 297 · function

```
UpdateAllPrimitiveSceneInfosForSingleComponentInterface::__anonf2231a190302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 297–299

```
297 Захват лямбды — [Scene]
298 Вызывает Scene->UpdateAllPrimitiveSceneInfos(RHICmdList)
```

<a id="sym-1319799"></a>

## UpdateAllPrimitiveSceneInfosForScenes

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 309 · function

```
void UpdateAllPrimitiveSceneInfosForScenes(TSet<FSceneInterface * > ScenesToUpdateAllPrimitiveSceneInfos)
```

AST · строки 309–325

```
311 Если (ScenesToUpdateAllPrimitiveSceneInfos.Num())
313   Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
315   Вызывает ENQUEUE_RENDER_COMMAND(UpdateAllPrimitiveSceneInfosCmd)( [ScenesToUpdateAllPrimitiveSceneInfos](FRHICommandListImmediate& RHICmdList) { for (FSceneInterface* Scene : ScenesToUpdateAllPrimitiveSceneInfos) { Scene->UpdateAllPrimitiveSceneInfos(RHICmdList); } } )
```

<a id="sym-1319800"></a>

## UpdateAllPrimitiveSceneInfosForScenes::__anonf2231a190402

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 317 · function

```
UpdateAllPrimitiveSceneInfosForScenes::__anonf2231a190402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 317–322

```
316 Захват лямбды — [ScenesToUpdateAllPrimitiveSceneInfos]
318 Перебор — for (FSceneInterface* Scene : ScenesToUpdateAllPrimitiveSceneInfos)
320   Вызывает Scene->UpdateAllPrimitiveSceneInfos(RHICmdList)
```

<a id="sym-1319801"></a>

## FGlobalComponentReregisterContext::FGlobalComponentReregisterContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 327 · function

```
FGlobalComponentReregisterContext::FGlobalComponentReregisterContext()
```

AST · строки 327–347

```
329 Операция — ActiveGlobalReregisterContextCount++
332 Вызывает FlushRenderingCommands()
335 Перебор — for(UActorComponent* Component : TObjectRange<UActorComponent>())
337   Вызывает ComponentContexts.Add(new FComponentReregisterContext(Component, &ScenesToUpdateAllPrimitiveSceneInfos))
341 Если (ActiveGlobalReregisterContextCount == 1)
343   Вызывает GlobalComponentReregisterContextCreatedEvent.Broadcast()
346 Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1319802"></a>

## FGlobalComponentReregisterContext::FGlobalComponentReregisterContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 349 · function

```
FGlobalComponentReregisterContext::FGlobalComponentReregisterContext(const TArray<UClass * > & ExcludeComponents)
```

AST · строки 349–380

```
352 Если (++ActiveGlobalReregisterContextCount == 1)
355   Вызывает FlushRenderingCommands()
358   Перебор — for (UActorComponent* Component : TObjectRange<UActorComponent>())
360     Объявляет — bool bShouldReregister=true;
361     Перебор — for (UClass* ExcludeClass : ExcludeComponents)
363       Если ( ExcludeClass && Component->IsA(ExcludeClass) )
366         Записывает в bShouldReregister значение false
367         Выходит из ближайшего цикла или switch — break;
370     Если ( bShouldReregister )
372       Вызывает ComponentContexts.Add(new FComponentReregisterContext(Component, &ScenesToUpdateAllPrimitiveSceneInfos))
376   Вызывает GlobalComponentReregisterContextCreatedEvent.Broadcast()
378   Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1319803"></a>

## FGlobalComponentReregisterContext::~FGlobalComponentReregisterContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 382 · function

```
FGlobalComponentReregisterContext::~FGlobalComponentReregisterContext()
```

AST · строки 382–395

```
384 Вызывает check(ActiveGlobalReregisterContextCount > 0)
387 Если (--ActiveGlobalReregisterContextCount == 0)
389   Вызывает ComponentContexts.Empty()
391   Вызывает GlobalComponentReregisterContextDestroyedEvent.Broadcast()
393   Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1319804"></a>

## FGlobalComponentReregisterContext::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 397 · function

```
void FGlobalComponentReregisterContext::UpdateAllPrimitiveSceneInfos()
```

AST · строки 397–402

```
399 Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(ScenesToUpdateAllPrimitiveSceneInfos))
401 Вызывает check(ScenesToUpdateAllPrimitiveSceneInfos.Num() == 0)
```

<a id="sym-1319805"></a>

## FComponentRecreateRenderStateContext::~FComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 405 · function

```
FComponentRecreateRenderStateContext::~FComponentRecreateRenderStateContext()
```

AST · строки 405–428

```
407 Если (Component && !Component->IsRenderStateCreated() && Component->IsRegistered())
409   Если (GPrecachePSOsOnComponentRecreateRenderContext)
411     Вызывает Component->PrecachePSOs()
413   Вызывает Component->CreateRenderState_Concurrent(nullptr)
415   Вызывает UpdateAllPrimitiveSceneInfosForSingleComponent(Component, ScenesToUpdateAllPrimitiveSceneInfos)
418 Если (ComponentInterface && !ComponentInterface->IsRenderStateCreated() && ComponentInterface->IsRegistered())
420   Если (GPrecachePSOsOnComponentRecreateRenderContext)
422     Вызывает ComponentInterface->PrecachePSOs()
424   Вызывает ComponentInterface->CreateRenderState(nullptr)
426   Вызывает UpdateAllPrimitiveSceneInfosForSingleComponentInterface(ComponentInterface, ScenesToUpdateAllPrimitiveSceneInfos)
```

<a id="sym-1319806"></a>

## FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 430 · function

```
FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext()
```

AST · строки 430–465

```
432 Если (FApp::CanEverRender())
434   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext)
439   Вызывает FlushRenderingCommands()
441   Объявляет — FObjectCacheContextScope ObjectCacheScope;
442   Перебор — for (IPrimitiveComponent* PrimitiveComponent: ObjectCacheScope.GetContext().GetPrimitiveComponents())
444     Если (PrimitiveComponent->IsRegistered() && PrimitiveComponent->IsRenderStateCreated())
446       Вызывает ComponentContexts.Emplace(PrimitiveComponent, &ScenesToUpdateAllPrimitiveSceneInfos)
451   Перебор — for (UActorComponent* Component : TObjectRange<UActorComponent>())
454     Если (!Component->IsA<UPrimitiveComponent>())
456       Если (Component->IsRegistered() && Component->IsRenderStateCreated())
458         Вызывает ComponentContexts.Emplace(Component, &ScenesToUpdateAllPrimitiveSceneInfos)
463   Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1319807"></a>

## FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 467 · function

```
FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext(const TArray<UActorComponent * > & InComponents)
```

AST · строки 467–487

```
469 Если (FApp::CanEverRender() /*&& ++ActiveGlobalRecreateRenderStateContextCount == 1*/)
471   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext)
474   Вызывает FlushRenderingCommands()
477   Перебор — for (UActorComponent* Component : InComponents)
479     Если (Component->IsRegistered() && Component->IsRenderStateCreated())
481       Вызывает ComponentContexts.Emplace(Component, &ScenesToUpdateAllPrimitiveSceneInfos)
485   Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1319808"></a>

## FGlobalComponentRecreateRenderStateContext::~FGlobalComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 489 · function

```
FGlobalComponentRecreateRenderStateContext::~FGlobalComponentRecreateRenderStateContext()
```

AST · строки 489–516

```
491 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGlobalComponentRecreateRenderStateContext::~FGlobalComponentRecreateRenderStateContext)
493 Если (FApp::CanEverRender())
501   Если (GPrecachePSOsOnComponentRecreateRenderContext)
503     Вызывает ClearMaterialPSORequests()
504     Объявляет — UMaterial* PSOPrecacheFallbackMaterial = UPSOPrecacheSettingsManager::GetFallbackMaterial();
505     Если (PSOPrecacheFallbackMaterial)
507       Вызывает UMaterialInterface::PrecacheFallbackMaterialPSOs(PSOPrecacheFallbackMaterial)
511   Вызывает ComponentContexts.Empty()
513   Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1319809"></a>

## FGlobalComponentRecreateRenderStateContext::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 518 · function

```
void FGlobalComponentRecreateRenderStateContext::UpdateAllPrimitiveSceneInfos()
```

AST · строки 518–523

```
520 Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(ScenesToUpdateAllPrimitiveSceneInfos))
522 Вызывает check(ScenesToUpdateAllPrimitiveSceneInfos.Num() == 0)
```

<a id="sym-1319810"></a>

## UActorComponent::UActorComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 536 · function

```
UActorComponent::UActorComponent(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 536–579

```
537 Инициализирует — : Super(ObjectInitializer) , RegistrationState(EComponentRegistrationState::None) , PhysicsStateAsyncCreationScene(nullptr) , PhysicsStateAsyncCreationState(EPhysicsStateAsyncCreationState::None)
543 Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { OwnerPrivate = GetTypedOuter<AActor>(); }
548 Записывает в PrimaryComponentTick.TickGroup значение TG_DuringPhysics
549 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
550 Записывает в PrimaryComponentTick.bCanEverTick значение false
551 Записывает в PrimaryComponentTick.bAllowTickBatching значение true
552 Записывает в PrimaryComponentTick.bRunTransactionally значение true
553 Вызывает PrimaryComponentTick.SetTickFunctionEnable(false)
555 Записывает в MarkedForEndOfFrameUpdateState значение 0
556 Записывает в MarkedForEndOfFrameUpdateArrayIndex значение INDEX_NONE
557 Записывает в UCSSerializationIndex значение INDEX_NONE
559 Записывает в CreationMethod значение EComponentCreationMethod::Native
561 Записывает в bAllowReregistration значение true
562 Записывает в bAutoRegister значение true
563 Записывает в bNetAddressable значение false
564 Записывает в bEditableWhenInherited значение true
565 Ветка препроцессора — #if WITH_EDITOR
566   Записывает в bCanUseCachedOwner значение true
569 Записывает в bCanEverAffectNavigation значение false
570 Записывает в bNavigationRelevant значение false
572 Записывает в bMarkedForPreEndOfFrameSync значение false
573 Записывает в bReadyForEarlyEndOfFrameUpdate значение false
574 Записывает в bRenderStateUpdating значение false
575 Записывает в bAsyncPhysicsTickEnabled значение false
576 Записывает в bCallAsyncPhysicsStateCreatedDelegate значение false
578 Записывает в bReplicateUsingRegisteredSubObjectList значение GDefaultUseSubObjectReplicationList
```

<a id="sym-1319811"></a>

## UActorComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 581 · function

```
void UActorComponent::PostInitProperties()
```

AST · строки 581–602

```
583 Вызывает Super::PostInitProperties()
585 Ветка препроцессора — #if WITH_EDITOR
586   Если (IsInGameThread())
588     Вызывает UEngineElementsLibrary::CreateEditorComponentElement(this)
589     Объявляет — using namespace UE::Editor::DataStorage;
590     Если (ICompatibilityProvider* Storage = UE::Editor::DataStorage::GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
592       Вызывает Storage->AddCompatibleObject(this)
598 Если (OwnerPrivate && CreationMethod != EComponentCreationMethod::Instance)
600   Вызывает OwnerPrivate->AddOwnedComponent(this)
```

<a id="sym-1319812"></a>

## UActorComponent::PostLoad

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 604 · function

```
void UActorComponent::PostLoad()
```

AST с фрагментами · строки 604–687

```
606 Вызывает Super::PostLoad()
608 Ветка препроцессора — #if WITH_EDITORONLY_DATA
609   Если (GetLinkerUEVersion() < VER_UE4_ACTOR_COMPONENT_CREATION_METHOD)
611     Если (IsTemplate())
613       Записывает в CreationMethod значение EComponentCreationMethod::Native
615     Иначе
615       Если (bCreatedByConstructionScript_DEPRECATED)
617         Записывает в CreationMethod значение EComponentCreationMethod::SimpleConstructionScript
619       Иначе
619         Если (bInstanceComponent_DEPRECATED)
621           Записывает в CreationMethod значение EComponentCreationMethod::Instance
624     Если (CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
626       Объявляет — UBlueprintGeneratedClass* Class = CastChecked<UBlueprintGeneratedClass>(GetOuter()->GetClass());
627       Цикл с условием — while (Class)
629         Объявляет — USimpleConstructionScript* SCS = Class->SimpleConstructionScript;
630         Если (SCS != nullptr && SCS->FindSCSNode(GetFName()))
632           Выходит из ближайшего цикла или switch — break;
634         Иначе
636           Записывает в Class значение Cast<UBlueprintGeneratedClass>(Class->GetSuperClass())
637           Если (Class == nullptr)
639             Записывает в CreationMethod значение EComponentCreationMethod::UserConstructionScript
647 Если (CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
649   Если ((GetLinkerUEVersion() < VER_UE4_TRACK_UCS_MODIFIED_PROPERTIES) && !HasAnyFlags(RF_ClassDefaultObject))
651     Вызывает DetermineUCSModifiedProperties()
653   Ветка препроцессора — #if WITH_EDITORONLY_DATA
654     Объявляет — else if (GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::ActorComponentUCSModifiedPropertiesSparseStorage)
656     Если (UCSModifiedProperties_DEPRECATED.Num())
658       Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_Write);
659       Вызывает AllUCSModifiedProperties.Add(this, MoveTemp(UCSModifiedProperties_DEPRECATED))
664 Иначе
666   Ветка препроцессора — #if WITH_EDITORONLY_DATA
668     Вызывает UCSModifiedProperties_DEPRECATED.Empty()
670     Если (CreationMethod == EComponentCreationMethod::UserConstructionScript)
672       Если (GetLinkerCustomVersion(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::StoringUCSSerializationIndex)
674         Записывает в bNeedsUCSSerializationIndexEvaluted значение true
680 Ветка препроцессора — #if WITH_EDITOR
681   Если (bMarkPendingKillOnPostLoad)
683     Вызывает MarkAsGarbage()
684     Записывает в bMarkPendingKillOnPostLoad значение false
```

<a id="sym-1319813"></a>

## UActorComponent::PostMigrate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 690 · function

```
void UActorComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

AST · строки 690–913

```
692 Вызывает Super::PostMigrate(MigrationContext)
696 Операция — struct FLoanedState { bool bWasRegistered = false; bool bWasDestroyed = false; bool bWasPhysicsStateCreated = false; bool bWasTickFunctionRegistered = false; bool bWasComponentTickEnabled = false; bool operator==(const FLoanedState&) const = default; bool IsDefault() const { static const FLoanedState DefaultLoanedState; return *this == DefaultLoanedState; } }
711 Объявляет — static FUObjectAnnotationSparse<FLoanedState,/*bAutoRemove=*/true> RemoteObjects_LoanedStates;
712 Объявляет — FLoanedState NewState { .bWasRegistered = !!bRegistered, .bWasDestroyed = IsBeingDestroyed(), .bWasPhysicsStateCreated = !!bPhysicsStateCreated, .bWasTickFunctionRegistered = !!bTickFunctionsRegistered, .bWasComponentTickEnabled = IsComponentTickEnabled() };
717 Если (MigrationContext.MigrationSide == EObjectMigrationSide::Send)
719   Объявляет — const EResidence Residence = UE::RemoteObject::Handle::GetResidence(this);
720   Объявляет — const EObjectMigrationSendType SendType = MigrationContext.GetObjectMigrationSendType(this);
721   Вызывает UE_LOGF(LogActorComponent, VeryVerbose, "%s: %ls %ls (Residence: %ls)", __func__, ToString(SendType), *GetName(), EnumToString(Residence))
723   Если (Residence != EResidence::Local)
725     Вызывает ensureMsgf(Residence == EResidence::LocalNotReady, TEXT("Trying to send a non-local object"))
726     Завершает вызов без значения
733   Если (SendType != EObjectMigrationSendType::Loan)
735     Вызывает GetWorld()->GetNetDriver()->RemoveObjectFromNetworkIdCache(this)
739   Записывает в bIsReadyForReplication значение false
742   Объявляет — const bool bKeepOwnership = (SendType == EObjectMigrationSendType::Loan);
743   Если (bKeepOwnership)
745     Вызывает checkfSlow(!RemoteObjects_LoanedStates.GetAnnotationMap().Find(this), TEXT("%hs: Expected no existing Loaned State for %s (it should have been consumed when received, or not loaned out twice in a row)"), __func__, *GetName())
746     Вызывает RemoteObjects_LoanedStates.AddAnnotation(this, NewState)
748   Иначе
751     Если (IsRegistered())
753       Вызывает UnregisterComponent()
757     Вызывает SetComponentTickEnabled(false)
760   Если (SendType == EObjectMigrationSendType::ReassignOwnership)
771   Записывает в bCallStopReplicationInEndPlay значение false
773 Иначе
773   Если (ensureMsgf(MigrationContext.MigrationSide == EObjectMigrationSide::Receive, TEXT("Invalid MigrationContext: Side was not Send or Receive")))
775     Объявляет — const EObjectMigrationRecvType RecvType = MigrationContext.GetObjectMigrationRecvType(this);
776     Вызывает UE_LOGF(LogActorComponent, VeryVerbose, "%s: %ls %ls", __func__, ToString(RecvType), *GetName())
790     Если (HasBegunPlay() && IsSupportedForNetworking() && (RecvType != EObjectMigrationRecvType::ReturnedLoan))
792       Вызывает GetWorld()->GetNetDriver()->AddObjectToNetworkIdCache(this)
802     Если (RecvType == EObjectMigrationRecvType::ReturnedLoan)
804       Объявляет — const FLoanedState LoanedState = RemoteObjects_LoanedStates.GetAndRemoveAnnotation(this);
806       Объявляет — const AActor* Owner = GetOwner();
807       Если (ensure(Owner) && Owner->IsActorBeingDestroyed())
812       Иначе
812         Если (NewState != LoanedState)
814           Объявляет — const bool bNewlyDestroyed = IsBeingDestroyed() && !LoanedState.bWasDestroyed;
815           Вызывает UE_CLOGF(bNewlyDestroyed, LogActorComponent, Warning, "%s: Destroying %ls back on owning server (it was destroyed while loaned-out)", __func__, *GetName())
818           Записывает в bIsBeingDestroyed значение LoanedState.bWasDestroyed
819           Записывает в bRegistered значение LoanedState.bWasRegistered
820           Записывает в bPhysicsStateCreated значение LoanedState.bWasPhysicsStateCreated
821           Записывает в bTickFunctionsRegistered значение LoanedState.bWasTickFunctionRegistered
824           Если (NewState.bWasDestroyed != LoanedState.bWasDestroyed)
826             Вызывает DestroyComponent()
828           Иначе
828             Если (NewState.bWasRegistered != LoanedState.bWasRegistered)
830               Если (NewState.bWasRegistered)
832                 Вызывает RegisterComponent()
834               Иначе
836                 Вызывает UnregisterComponent()
839             Иначе
841               Если (NewState.bWasPhysicsStateCreated != LoanedState.bWasPhysicsStateCreated)
843                 Если (NewState.bWasPhysicsStateCreated)
845                   Вызывает CreatePhysicsState()
847                 Иначе
849                   Вызывает DestroyPhysicsState()
853               Если (NewState.bWasTickFunctionRegistered != LoanedState.bWasTickFunctionRegistered)
855                 Вызывает RegisterAllComponentTickFunctions(NewState.bWasTickFunctionRegistered)
860           Если (NewState.bWasComponentTickEnabled != LoanedState.bWasComponentTickEnabled)
862             Вызывает SetComponentTickEnabled(NewState.bWasComponentTickEnabled)
865           Объявляет — FLoanedState AppliedState { .bWasRegistered = !!bRegistered, .bWasDestroyed = IsBeingDestroyed(), .bWasPhysicsStateCreated = !!bPhysicsStateCreated, .bWasTickFunctionRegistered = !!bTickFunctionsRegistered, .bWasComponentTickEnabled = IsComponentTickEnabled() };
870           Вызывает ensureMsgf(AppliedState == NewState, TEXT("%hs: ReturnedLoan State Application code path was not correct for %s"), __func__, *GetName())
873     Иначе
878       Если (IsRegistered())
880         Объявляет — bool bRestoreAutoActivate = bAutoActivate;
882         Записывает в WorldPrivate значение GetOwner()->GetWorld()
883         Записывает в RegistrationState значение EComponentRegistrationState::PreRegistered
884         Записывает в bAutoActivate значение false
885         Записывает в bRegistered значение false
887         Вызывает OnRegister()
889         Если (bPhysicsStateCreated)
891           Записывает в bPhysicsStateCreated значение false
892           Вызывает OnCreatePhysicsState()
894         Записывает в bAutoActivate значение bRestoreAutoActivate
898     Если (RecvType == EObjectMigrationRecvType::AssignedOwnership)
901       Если (bTickFunctionsRegistered)
903         Записывает в bTickFunctionsRegistered значение false
904         Вызывает RegisterAllComponentTickFunctions(true)
907       Вызывает SetComponentTickEnabled(bComponentTickEnabled)
910       Записывает в bCallStopReplicationInEndPlay значение true
```

<a id="sym-1319814"></a>

## UActorComponent::PostMigrate::FLoanedState::operator ==

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 704 · prototype

```
bool UActorComponent::PostMigrate::FLoanedState::operator ==(const FLoanedState &) const
```

Явное объявление · строки 704–704

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1319815"></a>

## UActorComponent::PostMigrate::FLoanedState::IsDefault

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 705 · function

```
bool UActorComponent::PostMigrate::FLoanedState::IsDefault() const
```

AST · строки 705–709

```
707 Объявляет — static const FLoanedState DefaultLoanedState;
708 Возвращает *this == DefaultLoanedState
```

<a id="sym-1319816"></a>

## UActorComponent::Rename

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 916 · function

```
bool UActorComponent::Rename(const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 916–932

```
918 Записывает в bRoutedPostRename значение false
920 Объявляет — const FName OldName = GetFName();
921 Объявляет — const UObject* OldOuter = GetOuter();
923 Объявляет — const bool bRenameSuccessful = Super::Rename(InName, NewOuter, Flags);
925 Объявляет — const bool bMoved = (OldName != GetFName()) || (OldOuter != GetOuter());
926 Если (!bRoutedPostRename && ((Flags & REN_Test) == 0) && bMoved)
928   Вызывает UE_LOGF(LogActorComponent, Fatal, "%ls failed to route PostRename.  Please call Super::PostRename() in your <className>::PostRename() function. ", *GetFullName() )
931 Возвращает bRenameSuccessful
```

<a id="sym-1319817"></a>

## UActorComponent::PostRename

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 934 · function

```
void UActorComponent::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 934–992

```
936 Вызывает Super::PostRename(OldOuter, OldName)
938 Если (OldOuter != GetOuter())
940   Записывает в OwnerPrivate значение GetTypedOuter<AActor>()
941   Объявляет — AActor* OldOwner = (OldOuter->IsA<AActor>() ? static_cast<AActor*>(OldOuter) : OldOuter->GetTypedOuter<AActor>());
943   Если (OwnerPrivate != OldOwner)
945     Если (OldOwner)
947       Вызывает OldOwner->RemoveOwnedComponent(this)
949     Если (OwnerPrivate)
951       Вызывает OwnerPrivate->AddOwnedComponent(this)
954     Ветка препроцессора — #if WITH_EDITOR
955       Объявляет — using namespace UE::Editor::DataStorage;
956       Если (ICoreProvider* Storage = UE::Editor::DataStorage::GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
958         Объявляет — RowHandle ComponentRow = Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(this));
959         Вызывает Storage->AddColumns<FTypedElementSyncFromWorldTag>(ComponentRow)
963     Объявляет — TArray<UObject*> Children;
964     Вызывает GetObjectsWithOuter(this, Children, EGetObjectsFlags::None)
966     Цикл — for (int32 Index = 0; Index < Children.Num(); ++Index)
968       Объявляет — UObject* Child = Children[Index];
971       Если (!Child->IsA<AActor>())
973         Если (UActorComponent* ChildComponent = Cast<UActorComponent>(Child))
975           Записывает в ChildComponent->OwnerPrivate значение OwnerPrivate
976           Если (OldOwner)
978             Вызывает OldOwner->RemoveOwnedComponent(ChildComponent)
980           Если (OwnerPrivate)
982             Вызывает OwnerPrivate->AddOwnedComponent(ChildComponent)
985         Вызывает GetObjectsWithOuter(Child, Children, EGetObjectsFlags::None)
991 Записывает в bRoutedPostRename значение true
```

<a id="sym-1319818"></a>

## UActorComponent::IsCreatedByConstructionScript

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 994 · function

```
bool UActorComponent::IsCreatedByConstructionScript() const
```

AST · строки 994–997

```
996 Возвращает ((CreationMethod == EComponentCreationMethod::SimpleConstructionScript) || (CreationMethod == EComponentCreationMethod::UserConstructionScript))
```

<a id="sym-1319819"></a>

## UActorComponent::DetermineUCSSerializationIndexForLegacyComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1000 · function

```
void UActorComponent::DetermineUCSSerializationIndexForLegacyComponent()
```

AST · строки 1000–1040

```
1002 Вызывает check(bNeedsUCSSerializationIndexEvaluted)
1003 Записывает в bNeedsUCSSerializationIndexEvaluted значение false
1005 Объявляет — int32 ComputedSerializationIndex = INDEX_NONE;
1007 Если (CreationMethod == EComponentCreationMethod::UserConstructionScript)
1009   Если (AActor* ComponentOwner = GetOwner())
1011     Если (ComponentOwner->BlueprintCreatedComponents.Num() > 0)
1013       Объявляет — UObject* ComponentTemplate = GetArchetype();
1015       Объявляет — bool bFound = false;
1016       Перебор — for (const UActorComponent* BlueprintCreatedComponent : ComponentOwner->BlueprintCreatedComponents)
1018         Если (BlueprintCreatedComponent && BlueprintCreatedComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript)
1020           Если (BlueprintCreatedComponent == this)
1022             Операция — ++ComputedSerializationIndex
1023             Записывает в bFound значение true
1024             Выходит из ближайшего цикла или switch — break;
1026           Иначе
1026             Если (BlueprintCreatedComponent->GetArchetype() == ComponentTemplate)
1028               Операция — ++ComputedSerializationIndex
1032       Если (!bFound)
1034         Записывает в ComputedSerializationIndex значение INDEX_NONE
1039 Записывает в UCSSerializationIndex значение ComputedSerializationIndex
```

<a id="sym-1319820"></a>

## UActorComponent::CreateClassComponentDesc

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1044 · function

```
TUniquePtr<FWorldPartitionComponentDesc> UActorComponent::CreateClassComponentDesc() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1044–1047

```
1046 Возвращает nullptr
```

<a id="sym-1319821"></a>

## UActorComponent::CreateComponentDesc

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1049 · function

```
TUniquePtr<FWorldPartitionComponentDesc> UActorComponent::CreateComponentDesc() const
```

AST · строки 1049–1059

```
1051 Объявляет — TUniquePtr<FWorldPartitionComponentDesc> ComponentDesc(CreateClassComponentDesc());
1053 Если (ComponentDesc.IsValid())
1055   Вызывает ComponentDesc->Init(this)
1058 Возвращает ComponentDesc
```

<a id="sym-1319822"></a>

## UActorComponent::StaticCreateClassComponentDesc

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1061 · function

```
TUniquePtr<class FWorldPartitionComponentDesc> UActorComponent::StaticCreateClassComponentDesc(const TSubclassOf<UActorComponent> & ComponentClass)
```

AST · строки 1061–1064

```
1063 Возвращает CastChecked<UActorComponent>(ComponentClass->GetDefaultObject())->CreateClassComponentDesc()
```

<a id="sym-1319823"></a>

## UActorComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1066 · function

```
void UActorComponent::CheckForErrors()
```

AST · строки 1066–1092

```
1068 Если (AActor* MyOwner = GetOwner())
1070   Если (GetClass()->HasAnyClassFlags(CLASS_Deprecated))
1072     Объявляет — FFormatNamedArguments Arguments;
1073     Вызывает Arguments.Add(TEXT("ComponentName"), FText::FromString(GetName()))
1074     Вызывает Arguments.Add(TEXT("OwnerName"), FText::FromString(MyOwner->GetName()))
1075     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(MyOwner)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT( "MapCheck_Message_DeprecatedClass", "{ComponentName}::{OwnerName} is obsolete and must be removed (Class is deprecated)" ), Arguments ) ) ) ->AddToken(FMapErrorToken::Create(FMapErrors::DeprecatedClass))
1081   Если (GetClass()->HasAnyClassFlags(CLASS_Abstract))
1083     Объявляет — FFormatNamedArguments Arguments;
1084     Вызывает Arguments.Add(TEXT("ComponentName"), FText::FromString(GetName()))
1085     Вызывает Arguments.Add(TEXT("OwnerName"), FText::FromString(MyOwner->GetName()))
1086     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(MyOwner)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT( "MapCheck_Message_AbstractClass", "{ComponentName}::{OwnerName} is obsolete and must be removed (Class is abstract)" ), Arguments ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::AbstractClass))
```

<a id="sym-1319824"></a>

## UActorComponent::IsOwnerSelected

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1095 · function

```
bool UActorComponent::IsOwnerSelected() const
```

AST · строки 1095–1099

```
1097 Объявляет — AActor* MyOwner = GetOwner();
1098 Возвращает MyOwner && MyOwner->IsSelected()
```

<a id="sym-1319825"></a>

## UActorComponent::GetWorld_Uncached

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1101 · function

```
UWorld * UActorComponent::GetWorld_Uncached() const
```

AST · строки 1101–1119

```
1103 Объявляет — UWorld* ComponentWorld = nullptr;
1105 Объявляет — AActor* MyOwner = GetOwner();
1107 Если (MyOwner && !MyOwner->HasAnyFlags(RF_ClassDefaultObject))
1109   Записывает в ComponentWorld значение MyOwner->GetWorld()
1112 Если ( ComponentWorld == nullptr )
1115   Записывает в ComponentWorld значение Cast<UWorld>(GetOuter())
1118 Возвращает ComponentWorld
```

<a id="sym-1319826"></a>

## UActorComponent::ComponentHasTag

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1121 · function

```
bool UActorComponent::ComponentHasTag(FName Tag) const
```

AST · строки 1121–1124

```
1123 Возвращает (Tag != NAME_None) && ComponentTags.Contains(Tag)
```

<a id="sym-1319827"></a>

## UActorComponent::InternalGetNetMode

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1127 · function

```
ENetMode UActorComponent::InternalGetNetMode() const
```

AST · строки 1127–1131

```
1129 Объявляет — AActor* MyOwner = GetOwner();
1130 Возвращает MyOwner ? MyOwner->GetNetMode() : NM_Standalone
```

<a id="sym-1319828"></a>

## UActorComponent::GetScene

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1133 · function

```
FSceneInterface * UActorComponent::GetScene() const
```

AST · строки 1133–1136

```
1135 Возвращает (WorldPrivate ? WorldPrivate->Scene : NULL)
```

<a id="sym-1319829"></a>

## UActorComponent::GetPhysicsScene

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1138 · function

```
FPhysScene * UActorComponent::GetPhysicsScene() const
```

AST · строки 1138–1141

```
1140 Возвращает WorldPrivate ? WorldPrivate->GetPhysicsScene() : nullptr
```

<a id="sym-1319830"></a>

## UActorComponent::GetComponentLevel

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1143 · function

```
ULevel * UActorComponent::GetComponentLevel() const
```

AST · строки 1143–1148

```
1146 Объявляет — AActor* MyOwner = GetOwner();
1147 Возвращает (MyOwner ? MyOwner->GetLevel() : GetTypedOuter<ULevel>())
```

<a id="sym-1319831"></a>

## UActorComponent::ComponentIsInLevel

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1150 · function

```
bool UActorComponent::ComponentIsInLevel(const ULevel * TestLevel) const
```

AST · строки 1150–1153

```
1152 Возвращает (GetComponentLevel() == TestLevel)
```

<a id="sym-1319832"></a>

## UActorComponent::ComponentIsInPersistentLevel

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1155 · function

```
bool UActorComponent::ComponentIsInPersistentLevel(bool bIncludeLevelStreamingPersistent) const
```

AST · строки 1155–1168

```
1157 Объявляет — ULevel* MyLevel = GetComponentLevel();
1158 Объявляет — UWorld* MyWorld = GetWorld();
1160 Если (MyLevel == NULL || MyWorld == NULL)
1162   Возвращает false
1165 Возвращает ( (MyLevel == MyWorld->PersistentLevel) || ( bIncludeLevelStreamingPersistent && MyWorld->GetStreamingLevels().Num() > 0 && Cast<ULevelStreamingPersistent>(MyWorld->GetStreamingLevels()[0]) && MyWorld->GetStreamingLevels()[0]->GetLoadedLevel() == MyLevel ) )
```

<a id="sym-1319833"></a>

## UActorComponent::GetReadableName

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1170 · function

```
FString UActorComponent::GetReadableName() const
```

AST · строки 1170–1181

```
1172 Объявляет — const AActor* Owner = GetOwner();
1173 Объявляет — FString Result = (Owner ? Owner->GetActorNameOrLabel() : TEXT("None")) + TEXT(".") + GetName();
1174 Объявляет — UObject const *Add = AdditionalStatObject();
1175 Если (Add)
1177   Обновляет Result операцией += с TEXT(" ")
1178   Вызывает Add->AppendName(Result)
1180 Возвращает Result
```

<a id="sym-1319834"></a>

## UActorComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1183 · function

```
void UActorComponent::BeginDestroy()
```

AST · строки 1183–1226

```
1185 Если (bHasBegunPlay)
1187   Вызывает EndPlay(EEndPlayReason::Destroyed)
1191 Если (bHasBeenInitialized)
1193   Вызывает UninitializeComponent()
1196 Записывает в bIsReadyForReplication значение false
1198 Вызывает ExecuteUnregisterEvents()
1201 Если (bHasBeenCreated)
1203   Вызывает OnComponentDestroyed(GExitPurge)
1206 Записывает в WorldPrivate значение nullptr
1209 Если (AActor* MyOwner = GetOwner())
1211   Вызывает MyOwner->RemoveOwnedComponent(this)
1214 Ветка препроцессора — #if WITH_EDITOR
1215   Объявляет — using namespace UE::Editor::DataStorage;
1216   Если (ICompatibilityProvider* Storage = UE::Editor::DataStorage::GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
1218     Вызывает Storage->RemoveCompatibleObject(this)
1220   Вызывает UEngineElementsLibrary::DestroyEditorComponentElement(this)
1223 Вызывает ClearUCSModifiedProperties()
1225 Вызывает Super::BeginDestroy()
```

<a id="sym-1319835"></a>

## UActorComponent::NeedsLoadForClient

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1228 · function

```
bool UActorComponent::NeedsLoadForClient() const
```

AST · строки 1228–1234

```
1230 Вызывает check(GetOuter())
1232 Объявляет — bool bNeedsLoadOuter = HasAnyFlags(RF_ClassDefaultObject) || GetOuter()->NeedsLoadForClient();
1233 Возвращает (!IsEditorOnly() && bNeedsLoadOuter && Super::NeedsLoadForClient())
```

<a id="sym-1319836"></a>

## UActorComponent::NeedsLoadForServer

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1236 · function

```
bool UActorComponent::NeedsLoadForServer() const
```

AST · строки 1236–1242

```
1238 Вызывает check(GetOuter())
1240 Объявляет — bool bNeedsLoadOuter = HasAnyFlags(RF_ClassDefaultObject) || GetOuter()->NeedsLoadForServer();
1241 Возвращает (!IsEditorOnly() && bNeedsLoadOuter && Super::NeedsLoadForServer())
```

<a id="sym-1319837"></a>

## UActorComponent::NeedsLoadForEditorGame

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1244 · function

```
bool UActorComponent::NeedsLoadForEditorGame() const
```

AST · строки 1244–1247

```
1246 Возвращает !IsEditorOnly() && Super::NeedsLoadForEditorGame()
```

<a id="sym-1319838"></a>

## UActorComponent::GetFunctionCallspace

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1249 · function

```
int32 UActorComponent::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

AST · строки 1249–1259

```
1251 Если ((Function->FunctionFlags & FUNC_Static))
1254   Возвращает GEngine->GetGlobalFunctionCallspace(Function, this, Stack)
1257 Объявляет — AActor* MyOwner = GetOwner();
1258 Возвращает (MyOwner ? MyOwner->GetFunctionCallspace(Function, Stack) : FunctionCallspace::Local)
```

<a id="sym-1319839"></a>

## UActorComponent::CallRemoteFunction

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1261 · function

```
bool UActorComponent::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

AST · строки 1261–1282

```
1263 Объявляет — bool bProcessed = false;
1265 Если (AActor* MyOwner = GetOwner())
1267   Объявляет — FWorldContext* const Context = GEngine->GetWorldContextFromWorld(GetWorld());
1268   Если (Context != nullptr)
1270     Перебор — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
1272       Если (Driver.NetDriver != nullptr && Driver.NetDriver->ShouldReplicateFunction(MyOwner, Function))
1274         Вызывает Driver.NetDriver->ProcessRemoteFunction(MyOwner, Function, Parameters, OutParms, Stack, this)
1275         Записывает в bProcessed значение true
1281 Возвращает bProcessed
```

<a id="sym-1319840"></a>

## UActorComponent::Modify

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1289 · function

```
bool UActorComponent::Modify(bool bAlwaysMarkDirty)
```

AST · строки 1289–1307

```
1291 Объявляет — AActor* MyOwner = GetOwner();
1294 Записывает в bAlwaysMarkDirty значение bAlwaysMarkDirty && (!MyOwner || !MyOwner->HasAnyFlags(RF_Transient))
1298 Если (MyOwner)
1300   Если (IsCreatedByConstructionScript() || (UChildActorComponent::ExperimentalAllowPerInstanceChildActorProperties() && MyOwner->IsChildActor()))
1302     Возвращает MyOwner->Modify(bAlwaysMarkDirty)
1306 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1319841"></a>

## UActorComponent::PreEditChange

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1311 · function

```
void UActorComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 1311–1340

```
1313 Вызывает Super::PreEditChange(PropertyThatWillChange)
1315 Если (IsRegistered())
1319   Если (IsValidChecked(this))
1322     Вызывает checkf(!EditReregisterContexts.Find(this), TEXT("UActorComponent::PreEditChange(this=%s, owner actor class=%s) already had PreEditChange called on it with no matching PostEditChange; You might be missing a call to Super::PostEditChangeProperty in your PostEditChangeProperty implementation"), *GetFullNameSafe(this), (GetOwner() != nullptr) ? *GetOwner()->GetClass()->GetName() : TEXT("no owner"))
1327     Вызывает EditReregisterContexts.Add(this,new FComponentReregisterContext(this))
1329   Иначе
1331     Вызывает ExecuteUnregisterEvents()
1332     Записывает в WorldPrivate значение nullptr
1336 Если (GFlushRenderingCommandsOnPreEditChange)
1338   Вызывает FlushRenderingCommands()
```

<a id="sym-1319842"></a>

## UActorComponent::PreEditUndo

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1342 · function

```
void UActorComponent::PreEditUndo()
```

AST · строки 1342–1348

```
1344 Вызывает Super::PreEditUndo()
1346 Записывает в OwnerPrivate значение nullptr
1347 Записывает в bCanUseCachedOwner значение false
```

<a id="sym-1319843"></a>

## UActorComponent::PostEditUndo

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1350 · function

```
void UActorComponent::PostEditUndo()
```

AST · строки 1350–1425

```
1354 Если (!IsValidChecked(this))
1357   Если (AActor* OwningActor = GetOwner())
1359     Вызывает OwningActor->RemoveOwnedComponent(this)
1363   Объявляет — FComponentReregisterContext* ReregisterContext = nullptr;
1364   Если (EditReregisterContexts.RemoveAndCopyValue(this, ReregisterContext))
1366     Операция — delete ReregisterContext
1368   Иначе
1371     Цикл — for (auto It(EditReregisterContexts.CreateIterator()); It; ++It)
1373       Если (!It.Key().IsValid())
1375         Вызывает It.RemoveCurrent()
1380 Иначе
1382   Записывает в bIsBeingDestroyed значение false
1384   Записывает в OwnerPrivate значение GetTypedOuter<AActor>()
1385   Записывает в bCanUseCachedOwner значение true
1388   Если (OwnerPrivate)
1390     Вызывает OwnerPrivate->AddOwnedComponent(this)
1393   Объявляет — TArray<UObject*> Children;
1394   Вызывает GetObjectsWithOuter(this, Children, EGetObjectsFlags::None)
1396   Цикл — for (int32 Index = 0; Index < Children.Num(); ++Index)
1398     Объявляет — UObject* Child = Children[Index];
1401     Если (!Child->IsA<AActor>())
1403       Если (UActorComponent* ChildComponent = Cast<UActorComponent>(Child))
1405         Если (ChildComponent->OwnerPrivate)
1407           Вызывает ChildComponent->OwnerPrivate->RemoveOwnedComponent(ChildComponent)
1409         Записывает в ChildComponent->OwnerPrivate значение OwnerPrivate
1410         Если (OwnerPrivate)
1412           Вызывает OwnerPrivate->AddOwnedComponent(ChildComponent)
1415       Вызывает GetObjectsWithOuter(Child, Children, EGetObjectsFlags::None)
1419   Если (UWorld* MyWorld = GetWorld())
1421     Вызывает MyWorld->UpdateActorComponentEndOfFrameUpdateState(this)
1424 Вызывает Super::PostEditUndo()
```

<a id="sym-1319844"></a>

## UActorComponent::IsSelectedInEditor

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1427 · function

```
bool UActorComponent::IsSelectedInEditor() const
```

AST · строки 1427–1430

```
1429 Возвращает IsValidChecked(this) && GIsComponentSelectedInEditor && GIsComponentSelectedInEditor(this)
```

<a id="sym-1319845"></a>

## UActorComponent::ConsolidatedPostEditChange

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1432 · function

```
void UActorComponent::ConsolidatedPostEditChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1432–1491

```
1434 Объявляет — static const FName NAME_CanEverAffectNavigation = GET_MEMBER_NAME_CHECKED(UActorComponent, bCanEverAffectNavigation);
1436 Объявляет — FComponentReregisterContext* ReregisterContext = nullptr;
1437 Если (EditReregisterContexts.RemoveAndCopyValue(this, ReregisterContext))
1439   Операция — delete ReregisterContext
1441   Объявляет — AActor* MyOwner = GetOwner();
1442   Если ( MyOwner && !MyOwner->IsTemplate() && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive )
1444     Вызывает MyOwner->RerunConstructionScripts()
1447 Иначе
1450   Цикл — for (auto It(EditReregisterContexts.CreateIterator()); It; ++It)
1452     Если (!It.Key().IsValid())
1454       Вызывает It.RemoveCurrent()
1461 Если (!IsValidChecked(this))
1464   Вызывает ExecuteUnregisterEvents()
1465   Записывает в WorldPrivate значение nullptr
1467 Иначе
1471   Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetFName() == NAME_CanEverAffectNavigation)
1473     Вызывает HandleCanEverAffectNavigationChange(/*bForce=*/true)
1477 Перебор — for (UAssetUserData* Datum : AssetUserData)
1479   Если (Datum != nullptr)
1481     Вызывает Datum->PostEditChangeOwner(PropertyChangedEvent)
1484 Перебор — for (UAssetUserData* Datum : AssetUserDataEditorOnly)
1486   Если (Datum != nullptr)
1488     Вызывает Datum->PostEditChangeOwner(PropertyChangedEvent)
```

<a id="sym-1319846"></a>

## UActorComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1493 · function

```
void UActorComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1493–1498

```
1495 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1497 Вызывает ConsolidatedPostEditChange(PropertyChangedEvent)
```

<a id="sym-1319847"></a>

## UActorComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1500 · function

```
void UActorComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1500–1505

```
1502 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
1504 Вызывает ConsolidatedPostEditChange(PropertyChangedEvent)
```

<a id="sym-1319848"></a>

## UActorComponent::ShouldAsyncCreatePhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1510 · function

```
bool UActorComponent::ShouldAsyncCreatePhysicsState(UWorld * WorldContext) const
```

AST · строки 1510–1516

```
1512 Вызывает check(WorldContext)
1513 Вызывает check(FPhysScene::SupportsAsyncPhysicsStateCreation())
1514 Объявляет — TGuardValue<EComponentRegistrationState> Guard(const_cast<UActorComponent*>(this)->RegistrationState, EComponentRegistrationState::PreRegistering);
1515 Возвращает (!bPhysicsStateCreated && WorldContext->GetPhysicsScene() && AllowsAsyncPhysicsStateCreation() && ShouldCreatePhysicsState())
```

<a id="sym-1319849"></a>

## UActorComponent::ShouldAsyncDestroyPhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1518 · function

```
bool UActorComponent::ShouldAsyncDestroyPhysicsState() const
```

AST · строки 1518–1521

```
1520 Возвращает bPhysicsStateCreated && WorldPrivate && GetPhysicsScene() && AllowsAsyncPhysicsStateDestruction()
```

<a id="sym-1319850"></a>

## UActorComponent::ShouldIncrementalPreRegister

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1523 · function

```
bool UActorComponent::ShouldIncrementalPreRegister(UWorld * WorldContext) const
```

Возвращает результат ShouldAsyncCreatePhysicsState с аргументами WorldContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1523–1527

```
1526 Возвращает ShouldAsyncCreatePhysicsState(WorldContext)
```

<a id="sym-1319851"></a>

## UActorComponent::ShouldIncrementalPreUnregister

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1529 · function

```
bool UActorComponent::ShouldIncrementalPreUnregister() const
```

Возвращает результат ShouldAsyncDestroyPhysicsState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1533

```
1532 Возвращает ShouldAsyncDestroyPhysicsState()
```

<a id="sym-1319852"></a>

## UActorComponent::OnPreRegister

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1535 · function

```
void UActorComponent::OnPreRegister()
```

AST · строки 1535–1567

```
1537 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorComponent::OnPreRegister)
1538 Вызывает checkf(WorldPrivate, TEXT("OnPreRegister: %s to %s"), *GetDetailedInfo(), *GetFullNameSafe(GetOwner()))
1539 Вызывает checkf(RegistrationState == EComponentRegistrationState::None, TEXT("OnPreRegister: %s to %s"), *GetDetailedInfo(), *GetFullNameSafe(GetOwner()))
1540 Вызывает checkf(!bRegistered, TEXT("OnPreRegister: %s to %s"), *GetDetailedInfo(), *GetFullNameSafe(GetOwner()))
1542 Записывает в RegistrationState значение EComponentRegistrationState::PreRegistering
1544 Объявляет — AActor* MyOwner = GetOwner();
1545 Если (ULevel* Level = MyOwner ? MyOwner->GetLevel() : nullptr)
1547   Вызывает FLevelRegistrationAccessor::OnPreRegisterComponent(Level, this)
1550 Вызывает UpdateComponentToWorld()
1552 Если (ShouldAsyncCreatePhysicsState(WorldPrivate))
1554   Объявляет — FPhysScene_Chaos* PhysScene = GetPhysicsScene();
1555   Вызывает check(PhysScene)
1556   Вызывает check(!IsAsyncCreatePhysicsStateRunning())
1557   Вызывает check(!IsAsyncDestroyPhysicsStateRunning())
1558   Вызывает verify(PhysScene->PushAsyncCreatePhysicsStateJob(this))
1559   Записывает в PhysicsStateAsyncCreationState значение EPhysicsStateAsyncCreationState::Creating
1560   Записывает в PhysicsStateAsyncCreationScene значение PhysScene
1561   Вызывает check(IsAsyncCreatePhysicsStateRunning())
1563 Иначе
1565   Вызывает OnPreRegistered()
```

<a id="sym-1319853"></a>

## UActorComponent::OnPreRegistered

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1569 · function

```
void UActorComponent::OnPreRegistered()
```

AST · строки 1569–1579

```
1571 Вызывает check(IsPreRegistering())
1572 Записывает в RegistrationState значение EComponentRegistrationState::PreRegistered
1574 Объявляет — AActor* MyOwner = GetOwner();
1575 Если (ULevel* Level = MyOwner ? MyOwner->GetLevel() : nullptr)
1577   Вызывает FLevelRegistrationAccessor::OnPreRegisteredComponent(Level, this)
```

<a id="sym-1319854"></a>

## UActorComponent::OnRegister

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1581 · function

```
void UActorComponent::OnRegister()
```

AST · строки 1581–1614

```
1583 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorComponent::OnRegister)
1584 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1586   Вызывает checkf(!IsUnreachable(), TEXT("%s"), *GetDetailedInfo())
1587   Вызывает checkf(!GetOuter()->IsTemplate(), TEXT("'%s' (%s)"), *GetOuter()->GetFullName(), *GetDetailedInfo())
1588   Вызывает checkf(!IsTemplate(), TEXT("'%s' (%s)"), *GetOuter()->GetFullName(), *GetDetailedInfo() )
1589   Вызывает checkf(IsValidChecked(this), TEXT("OnRegister: %s to %s"), *GetDetailedInfo(), GetOwner() ? *GetOwner()->GetFullName() : TEXT("*** No Owner ***") )
1591 Вызывает checkf(WorldPrivate, TEXT("OnRegister: %s to %s"), *GetDetailedInfo(), GetOwner() ? *GetOwner()->GetFullName() : TEXT("*** No Owner ***") )
1592 Вызывает checkf(!bRegistered, TEXT("OnRegister: %s to %s"), *GetDetailedInfo(), GetOwner() ? *GetOwner()->GetFullName() : TEXT("*** No Owner ***") )
1594 Объявляет — const bool bHasBeenPreRegistered = IsPreRegistered();
1595 Записывает в bRegistered значение true
1598 Записывает в RegistrationState значение EComponentRegistrationState::None
1601 Если (!bHasBeenPreRegistered)
1603   Вызывает UpdateComponentToWorld()
1606 Если (bAutoActivate)
1608   Объявляет — AActor* Owner = GetOwner();
1609   Если (!WorldPrivate->IsGameWorld() || Owner == nullptr || Owner->IsActorInitialized())
1611     Вызывает Activate(true)
```

<a id="sym-1319855"></a>

## UActorComponent::OnUnregister

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1616 · function

```
void UActorComponent::OnUnregister()
```

AST · строки 1616–1626

```
1618 Вызывает check(bRegistered)
1619 Записывает в bRegistered значение false
1621 Вызывает check(!IsPreRegistering())
1622 Вызывает check(!IsPreUnregistering())
1623 Записывает в RegistrationState значение EComponentRegistrationState::None
1625 Вызывает ClearNeedEndOfFrameUpdate()
```

<a id="sym-1319856"></a>

## UActorComponent::InitializeComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1628 · function

```
void UActorComponent::InitializeComponent()
```

AST · строки 1628–1634

```
1630 Вызывает check(bRegistered)
1631 Вызывает check(!bHasBeenInitialized)
1633 Записывает в bHasBeenInitialized значение true
```

<a id="sym-1319857"></a>

## UActorComponent::UninitializeComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1636 · function

```
void UActorComponent::UninitializeComponent()
```

AST · строки 1636–1641

```
1638 Вызывает check(bHasBeenInitialized)
1640 Записывает в bHasBeenInitialized значение false
```

<a id="sym-1319858"></a>

## UActorComponent::ReadyForReplication

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1643 · function

```
void UActorComponent::ReadyForReplication()
```

Выполняет присваивание bIsReadyForReplication из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1643–1646

```
1645 Записывает в bIsReadyForReplication значение true
```

<a id="sym-1319859"></a>

## UActorComponent::BeginPlay

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1648 · function

```
void UActorComponent::BeginPlay()
```

AST · строки 1648–1662

```
1650 Вызывает TRACE_OBJECT_LIFETIME_BEGIN(this)
1652 Вызывает check(bRegistered)
1653 Вызывает check(!bHasBegunPlay)
1654 Вызывает checkSlow(bTickFunctionsRegistered)
1656 Если (GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint) || !GetClass()->HasAnyClassFlags(CLASS_Native))
1658   Вызывает ReceiveBeginPlay()
1661 Записывает в bHasBegunPlay значение true
```

<a id="sym-1319860"></a>

## UActorComponent::EndPlay

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1664 · function

```
void UActorComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST с фрагментами · строки 1664–1688

```
1666 Вызывает TRACE_OBJECT_LIFETIME_END(this)
1668 Вызывает check(bHasBegunPlay)
1670 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1671   Если (bCallStopReplicationInEndPlay)
1671     Операция — 
1674 Если (EndPlayReason != EEndPlayReason::EndPlayInEditor && EndPlayReason != EEndPlayReason::Quit)
1676   Вызывает UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent(this)
1681 Если (!HasAnyFlags(RF_BeginDestroyed) && !IsUnreachable() && (GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint) || !GetClass()->HasAnyClassFlags(CLASS_Native)))
1683   Вызывает ReceiveEndPlay(EndPlayReason)
1686 Записывает в bIsReadyForReplication значение false
1687 Записывает в bHasBegunPlay значение false
```

<a id="sym-1319861"></a>

## UActorComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1690 · function

```
TStructOnScope<FActorComponentInstanceData> UActorComponent::GetComponentInstanceData() const
```

AST · строки 1690–1693

```
1692 Возвращает MakeStructOnScope<FActorComponentInstanceData>(this)
```

<a id="sym-1319862"></a>

## FActorComponentTickFunction::ExecuteTick

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1695 · function

```
void FActorComponentTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST с фрагментами · строки 1695–1711

```
1697 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FActorComponentTickFunction::ExecuteTick)
1699 Вызывает ExecuteTickHelper(Target, Target->bTickInEditor, DeltaTime, TickType, [this, TickType](float DilatedTime) { Target->TickComponent(DilatedTime, TickType, this); })
1704 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1705   Операция — UE_AUTORTFM_OPEN { CachedDiagnosticContext = DiagnosticContext(true)
1708   Записывает в CachedDiagnosticMessage значение DiagnosticMessage()
1709   Фрагмент с неоднозначным синтаксисом — }
1709   Операция — ;
```

<a id="sym-1319863"></a>

## FActorComponentTickFunction::ExecuteTick::__anonf2231a190502

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1700 · function

```
FActorComponentTickFunction::ExecuteTick::__anonf2231a190502(float DilatedTime)
```

Лямбда AST · строки 1700–1702

```
1699 Захват лямбды — [this, TickType]
1701 Вызывает Target->TickComponent(DilatedTime, TickType, this)
```

<a id="sym-1319864"></a>

## FActorComponentTickFunction::DiagnosticMessage

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1713 · function

```
FString FActorComponentTickFunction::DiagnosticMessage()
```

AST · строки 1713–1720

```
1715 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1716   Возвращает (Target.GetResidence() != EResidence::Remote ? Target->GetFullName() : Target.GetRemoteId().ToString()) + TEXT("[TickComponent]")
1717   Ветка препроцессора — #else
1718     Возвращает Target->GetFullName() + TEXT("[TickComponent]")
```

<a id="sym-1319865"></a>

## FActorComponentTickFunction::DiagnosticContext

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1722 · function

```
FName FActorComponentTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 1722–1736

```
1724 Если (bDetailed)
1726   Объявляет — AActor* OwningActor = Target->GetOwner();
1727   Объявляет — FString OwnerClassName = OwningActor ? OwningActor->GetClass()->GetName() : TEXT("None");
1729   Объявляет — FString ContextString = FString::Printf(TEXT("%s/%s/%s"), *Target->GetClass()->GetName(), *OwnerClassName, *Target->GetName());
1730   Возвращает FName(*ContextString)
1732 Иначе
1734   Возвращает Target->GetClass()->GetFName()
```

<a id="sym-1319866"></a>

## UActorComponent::SetupActorComponentTickFunction

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1739 · function

```
bool UActorComponent::SetupActorComponentTickFunction(struct FTickFunction * TickFunction)
```

AST · строки 1739–1753

```
1741 Если (TickFunction->bCanEverTick && !IsTemplate())
1743   Объявляет — AActor* MyOwner = GetOwner();
1744   Если (!MyOwner || !MyOwner->IsTemplate())
1746     Объявляет — ULevel* ComponentLevel = (MyOwner ? MyOwner->GetLevel() : ToRawPtr(GetWorld()->PersistentLevel));
1747     Вызывает TickFunction->SetTickFunctionEnable(TickFunction->bStartWithTickEnabled || TickFunction->IsTickFunctionEnabled())
1748     Вызывает TickFunction->RegisterTickFunction(ComponentLevel)
1749     Возвращает true
1752 Возвращает false
```

<a id="sym-1319867"></a>

## UActorComponent::SetComponentTickEnabled

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1755 · function

```
void UActorComponent::SetComponentTickEnabled(bool bEnabled)
```

AST · строки 1755–1761

```
1757 Если (PrimaryComponentTick.bCanEverTick && !IsTemplate())
1759   Вызывает PrimaryComponentTick.SetTickFunctionEnable(bEnabled)
```

<a id="sym-1319868"></a>

## UActorComponent::SetComponentTickEnabledAsync

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1763 · function

```
void UActorComponent::SetComponentTickEnabledAsync(bool bEnabled)
```

AST · строки 1763–1776

```
1765 Если (PrimaryComponentTick.bCanEverTick && !IsTemplate())
1767   Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.SetComponentTickEnabledAsync"), STAT_FSimpleDelegateGraphTask_SetComponentTickEnabledAsync, STATGROUP_TaskGraphTasks)
1771   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateUObject(this, &UActorComponent::SetComponentTickEnabled, bEnabled), GET_STATID(STAT_FSimpleDelegateGraphTask_SetComponentTickEnabledAsync), NULL, ENamedThreads::GameThread )
```

<a id="sym-1319869"></a>

## UActorComponent::IsComponentTickEnabled

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1778 · function

```
bool UActorComponent::IsComponentTickEnabled() const
```

Возвращает результат PrimaryComponentTick.IsTickFunctionEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1778–1781

```
1780 Возвращает PrimaryComponentTick.IsTickFunctionEnabled()
```

<a id="sym-1319870"></a>

## UActorComponent::SetComponentTickInterval

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1783 · function

```
void UActorComponent::SetComponentTickInterval(float TickInterval)
```

Выполняет присваивание PrimaryComponentTick.TickInterval из TickInterval. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1783–1786

```
1785 Записывает в PrimaryComponentTick.TickInterval значение TickInterval
```

<a id="sym-1319871"></a>

## UActorComponent::SetComponentTickIntervalAndCooldown

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1788 · function

```
void UActorComponent::SetComponentTickIntervalAndCooldown(float TickInterval)
```

Передаёт управление PrimaryComponentTick.UpdateTickIntervalAndCoolDown с аргументами TickInterval. Сам вызов записан как отдельная инструкция.

AST · строки 1788–1791

```
1790 Вызывает PrimaryComponentTick.UpdateTickIntervalAndCoolDown(TickInterval)
```

<a id="sym-1319872"></a>

## UActorComponent::GetComponentTickInterval

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1793 · function

```
float UActorComponent::GetComponentTickInterval() const
```

AST · строки 1793–1796

```
1795 Возвращает PrimaryComponentTick.TickInterval
```

<a id="sym-1319873"></a>

## UActorComponent::RegisterComponentTickFunctions

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1800 · function

```
void UActorComponent::RegisterComponentTickFunctions(bool bRegister)
```

AST · строки 1800–1818

```
1802 Если (bRegister)
1804   Если (SetupActorComponentTickFunction(&PrimaryComponentTick))
1806     Записывает в PrimaryComponentTick.Target значение this
1809 Иначе
1811   Если (PrimaryComponentTick.IsTickFunctionRegistered())
1813     Вызывает PrimaryComponentTick.UnRegisterTickFunction()
1817 Записывает в GTestRegisterComponentTickFunctions значение this
```

<a id="sym-1319874"></a>

## UActorComponent::RegisterAllComponentTickFunctions

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1820 · function

```
void UActorComponent::RegisterAllComponentTickFunctions(bool bRegister)
```

AST · строки 1820–1840

```
1822 Вызывает check(GTestRegisterComponentTickFunctions == NULL)
1824 Если (bRegistered)
1827   Если (bTickFunctionsRegistered != bRegister)
1829     Вызывает RegisterComponentTickFunctions(bRegister)
1830     Записывает в bTickFunctionsRegistered значение bRegister
1831     Вызывает checkf(GTestRegisterComponentTickFunctions == this, TEXT("Failed to route component RegisterTickFunctions (%s)"), *GetFullName())
1832     Записывает в GTestRegisterComponentTickFunctions значение NULL
1835   Если (bAsyncPhysicsTickEnabled)
1837     Вызывает RegisterAsyncPhysicsTickEnabled(bRegister)
```

<a id="sym-1319875"></a>

## UActorComponent::RegisterAsyncPhysicsTickEnabled

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1842 · function

```
void UActorComponent::RegisterAsyncPhysicsTickEnabled(bool bRegister)
```

AST · строки 1842–1855

```
1844 Если (FPhysScene_Chaos* Scene = static_cast<FPhysScene_Chaos*>(GetPhysicsScene()))
1846   Если (bRegister)
1848     Вызывает Scene->RegisterAsyncPhysicsTickComponent(this)
1850   Иначе
1852     Вызывает Scene->UnregisterAsyncPhysicsTickComponent(this)
```

<a id="sym-1319876"></a>

## UActorComponent::SetAsyncPhysicsTickEnabled

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1857 · function

```
void UActorComponent::SetAsyncPhysicsTickEnabled(bool bEnable)
```

AST · строки 1857–1866

```
1860 Если (bRegistered)
1862   Вызывает RegisterAsyncPhysicsTickEnabled(bEnable)
1865 Записывает в bAsyncPhysicsTickEnabled значение bEnable
```

<a id="sym-1319877"></a>

## UActorComponent::DeferRemoveAsyncPhysicsTick

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1868 · function

```
void UActorComponent::DeferRemoveAsyncPhysicsTick()
```

AST · строки 1868–1880

```
1870 Если (FPhysScene_Chaos* Scene = static_cast<FPhysScene_Chaos*>(GetPhysicsScene()))
1873   Вызывает Scene->EnqueueAsyncPhysicsCommand(0, this, [this]() { SetAsyncPhysicsTickEnabled(false); } ,false)
```

<a id="sym-1319878"></a>

## UActorComponent::DeferRemoveAsyncPhysicsTick::__anonf2231a190602

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1875 · function

```
UActorComponent::DeferRemoveAsyncPhysicsTick::__anonf2231a190602()
```

Лямбда AST · строки 1875–1877

```
1874 Захват лямбды — [this]
1876 Вызывает SetAsyncPhysicsTickEnabled(false)
```

<a id="sym-1319879"></a>

## UActorComponent::TickComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1882 · function

```
void UActorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 1882–1903

```
1884 Вызывает check(bRegistered)
1886 Если (GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint) || !GetClass()->HasAnyClassFlags(CLASS_Native))
1888   Вызывает ReceiveTick(DeltaTime)
1890   Если (GTickComponentLatentActionsWithTheComponent)
1897     Если (UWorld* ComponentWorld = GetWorld())
1899       Вызывает ComponentWorld->GetLatentActionManager().ProcessLatentActions(this, ComponentWorld->GetDeltaSeconds())
```

<a id="sym-1319880"></a>

## UActorComponent::PreRegisterComponentWithWorld

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1905 · function

```
void UActorComponent::PreRegisterComponentWithWorld(UWorld * InWorld)
```

AST · строки 1905–1965

```
1907 Вызывает checkf(!IsUnreachable(), TEXT("%s"), *GetFullName())
1909 Если (!IsValidChecked(this))
1911   Вызывает UE_LOGF(LogActorComponent, Log, "Trying to pre-register component with IsValid() == false. Aborting.")
1912   Завершает вызов без значения
1915 Если (IsPreRegistering())
1917   Вызывает UE_LOGF(LogActorComponent, Log, "Component already pre-registering. Aborting.")
1918   Завершает вызов без значения
1922 Если (IsPreRegistered())
1924   Вызывает UE_LOGF(LogActorComponent, Log, "Component already pre-registered. Aborting.")
1925   Завершает вызов без значения
1928 Если (InWorld == nullptr)
1930   Завершает вызов без значения
1934 Вызывает checkf(WorldPrivate == nullptr, TEXT("%s"), *GetFullName())
1936 Объявляет — AActor* MyOwner = GetOwner();
1937 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
1938   Вызывает checkSlow(MyOwner == nullptr || MyOwner->OwnsComponent(this))
1941 Если (MyOwner && MyOwner->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
1943   Вызывает UE_LOGF(LogActorComponent, Log, "Component owner belongs to a DEADCLASS")
1944   Завершает вызов без значения
1947 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1949   Если (MyOwner)
1951     Вызывает checkf(!MyOwner->IsUnreachable(), TEXT("%s"), *GetFullName())
1953     Вызывает UE_CLOGF(InWorld != MyOwner->GetWorld(), LogActorComponent, Log, "Specifying a world, but an Owner Actor found, and InWorld is not GetOwner()->GetWorld()")
1957 Если (!bHasBeenCreated)
1959   Вызывает OnComponentCreated()
1962 Записывает в WorldPrivate значение InWorld
1964 Вызывает OnPreRegister()
```

<a id="sym-1319881"></a>

## UActorComponent::RegisterComponentWithWorld

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 1967 · function

```
void UActorComponent::RegisterComponentWithWorld(UWorld * InWorld,FRegisterComponentContext * Context)
```

AST · строки 1967–2077

```
1969 Вызывает SCOPE_CYCLE_COUNTER(STAT_RegisterComponent)
1970 Объявляет — FScopeCycleCounterUObject ComponentScope(this);
1972 Вызывает checkf(!IsUnreachable(), TEXT("%s"), *GetFullName())
1974 Если (!IsValidChecked(this))
1976   Вызывает UE_LOGF(LogActorComponent, Log, "RegisterComponentWithWorld: (%ls) Trying to register component with IsValid() == false. Aborting.", *GetPathName())
1977   Завершает вызов без значения
1981 Если (IsRegistered())
1983   Вызывает UE_LOGF(LogActorComponent, Log, "RegisterComponentWithWorld: (%ls) Already registered. Aborting.", *GetPathName())
1984   Завершает вызов без значения
1987 Если (InWorld == nullptr)
1990   Завершает вызов без значения
1993 Если (!IsValid(InWorld) || InWorld->IsCleanedUp())
1995   Вызывает UE_LOGF(LogActorComponent, Error, "RegisterComponentWithWorld: (%ls) Trying to register component in invalid or cleaned up world. Aborting.", *GetPathName())
1996   Завершает вызов без значения
2000 Вызывает checkf(WorldPrivate == nullptr || (IsPreRegistered()), TEXT("%s"), *GetFullName())
2002 Объявляет — AActor* MyOwner = GetOwner();
2003 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
2004   Вызывает checkSlow(MyOwner == nullptr || MyOwner->OwnsComponent(this))
2007 Если (MyOwner && MyOwner->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
2009   Вызывает UE_LOGF(LogActorComponent, Log, "RegisterComponentWithWorld: Owner belongs to a DEADCLASS %ls", *GetPathNameSafe(MyOwner->GetClass()))
2010   Завершает вызов без значения
2013 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2015   Если (MyOwner)
2017     Вызывает checkf(!MyOwner->IsUnreachable(), TEXT("%s"), *GetFullName())
2018     Если (InWorld != MyOwner->GetWorld())
2021       Вызывает UE_LOGF(LogActorComponent, Log, "RegisterComponentWithWorld: (%ls) Specifying a world, but an Owner Actor found, and InWorld is not GetOwner()->GetWorld()", *GetPathName())
2026 Если (!bHasBeenCreated)
2028   Вызывает OnComponentCreated()
2031 Записывает в WorldPrivate значение InWorld
2033 Вызывает ExecuteRegisterEvents(Context)
2036 Если (!InWorld->IsGameWorld())
2038   Вызывает RegisterAllComponentTickFunctions(true)
2040 Иначе
2040   Если (MyOwner == nullptr)
2042     Если (!bHasBeenInitialized && bWantsInitializeComponent)
2044       Вызывает InitializeComponent()
2047     Вызывает RegisterAllComponentTickFunctions(true)
2049   Иначе
2051     Вызывает MyOwner->HandleRegisterComponentWithWorld(this)
2055 Если (IsCreatedByConstructionScript())
2057   Объявляет — TArray<UObject*> Children;
2058   Вызывает GetObjectsWithOuter(this, Children, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
2060   Перебор — for (UObject* Child : Children)
2062     Если (UActorComponent* ChildComponent = Cast<UActorComponent>(Child))
2064       Если (ChildComponent->bAutoRegister && !ChildComponent->IsRegistered() && ChildComponent->GetOwner() == MyOwner)
2066         Вызывает ChildComponent->RegisterComponentWithWorld(InWorld)
2073 Если (MyOwner && MyOwner->InputComponent)
2075   Вызывает UInputDelegateBinding::BindInputDelegates(GetClass(), MyOwner->InputComponent, this)
```

<a id="sym-1319882"></a>

## UActorComponent::RegisterComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2079 · function

```
void UActorComponent::RegisterComponent()
```

AST · строки 2079–2090

```
2081 Объявляет — AActor* MyOwner = GetOwner();
2082 Объявляет — UWorld* MyOwnerWorld = (MyOwner ? MyOwner->GetWorld() : nullptr);
2083 Если (ensure(MyOwnerWorld))
2088   Вызывает RegisterComponentWithWorld(MyOwnerWorld)
```

<a id="sym-1319883"></a>

## UActorComponent::PreUnregisterComponentFromWorld

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2092 · function

```
void UActorComponent::PreUnregisterComponentFromWorld()
```

AST · строки 2092–2097

```
2094 Вызывает check(RegistrationState == EComponentRegistrationState::None)
2095 Вызывает OnPreUnregister()
2096 Вызывает check(IsPreUnregistering())
```

<a id="sym-1319884"></a>

## UActorComponent::OnPreUnregister

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2099 · function

```
void UActorComponent::OnPreUnregister()
```

AST · строки 2099–2122

```
2101 Вызывает checkf(WorldPrivate, TEXT("OnPreUnregister: %s to %s"), *GetDetailedInfo(), *GetFullNameSafe(GetOwner()))
2102 Вызывает checkf(RegistrationState == EComponentRegistrationState::None, TEXT("OnPreUnregister: %s to %s"), *GetDetailedInfo(), *GetFullNameSafe(GetOwner()))
2103 Вызывает checkf(bRegistered, TEXT("OnPreUnregister: %s to %s"), *GetDetailedInfo(), *GetFullNameSafe(GetOwner()))
2105 Записывает в RegistrationState значение EComponentRegistrationState::PreUnregistering
2107 Объявляет — AActor* MyOwner = GetOwner();
2108 Если (ULevel* Level = MyOwner ? MyOwner->GetLevel() : nullptr)
2110   Вызывает FLevelRegistrationAccessor::OnPreUnregisterComponent(Level, this)
2113 Вызывает check(ShouldAsyncDestroyPhysicsState())
2114 Объявляет — FPhysScene_Chaos* PhysScene = GetPhysicsScene();
2115 Вызывает check(PhysScene)
2116 Вызывает check(!IsAsyncCreatePhysicsStateRunning())
2117 Вызывает check(!IsAsyncDestroyPhysicsStateRunning())
2118 Записывает в PhysicsStateAsyncCreationState значение EPhysicsStateAsyncCreationState::Destroying
2119 Записывает в PhysicsStateAsyncCreationScene значение PhysScene
2120 Вызывает verify(PhysScene->PushAsyncDestroyPhysicsStateJob(this))
2121 Вызывает check(IsAsyncDestroyPhysicsStateRunning())
```

<a id="sym-1319885"></a>

## UActorComponent::UnregisterComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2124 · function

```
void UActorComponent::UnregisterComponent()
```

AST · строки 2124–2151

```
2126 Вызывает SCOPE_CYCLE_COUNTER(STAT_UnregisterComponent)
2127 Объявляет — FScopeCycleCounterUObject ComponentScope(this);
2130 Если (!IsRegistered())
2132   Вызывает UE_LOGF(LogActorComponent, Log, "UnregisterComponent: (%ls) Not registered. Aborting.", *GetPathName())
2133   Завершает вызов без значения
2136 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
2137   Если (UE::RemoteObject::Handle::GetResidence(this) == EResidence::LocalNotReady)
2139     Вызывает UE_LOGF(LogActorComponent, Log, "UnregisterComponent: (%ls) has LocalNotReady residence. Skipping unregistration.", *GetPathName())
2140     Завершает вызов без значения
2145 Вызывает checkf(WorldPrivate != nullptr, TEXT("%s"), *GetFullName())
2147 Вызывает RegisterAllComponentTickFunctions(false)
2148 Вызывает ExecuteUnregisterEvents()
2150 Записывает в WorldPrivate значение nullptr
```

<a id="sym-1319886"></a>

## UActorComponent::DestroyComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2153 · function

```
void UActorComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 2153–2205

```
2156 Если (bIsBeingDestroyed)
2158   Завершает вызов без значения
2161 Записывает в bIsBeingDestroyed значение true
2163 Если (bHasBegunPlay)
2165   Вызывает EndPlay(EEndPlayReason::Destroyed)
2169 Если (bHasBeenInitialized)
2171   Вызывает UninitializeComponent()
2174 Записывает в bIsReadyForReplication значение false
2177 Если (IsRegistered())
2179   Вызывает UnregisterComponent()
2183 Если (AActor* MyOwner = GetOwner())
2185   Если (IsCreatedByConstructionScript())
2187     Вызывает MyOwner->BlueprintCreatedComponents.Remove(this)
2189   Иначе
2191     Вызывает MyOwner->RemoveInstanceComponent(this)
2193   Вызывает MyOwner->RemoveOwnedComponent(this)
2194   Если (MyOwner->GetRootComponent() == this)
2196     Вызывает MyOwner->SetRootComponent(NULL)
2201 Вызывает OnComponentDestroyed(false)
2204 Вызывает MarkAsGarbage()
```

<a id="sym-1319887"></a>

## UActorComponent::OnComponentCreated

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2207 · function

```
void UActorComponent::OnComponentCreated()
```

AST · строки 2207–2211

```
2209 Вызывает ensure(!bHasBeenCreated)
2210 Записывает в bHasBeenCreated значение true
```

<a id="sym-1319888"></a>

## UActorComponent::OnComponentDestroyed

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2213 · function

```
void UActorComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 2213–2227

```
2216 Записывает в bHasBeenCreated значение false
2218 Ветка препроцессора — #if WITH_EDITOR
2220   Объявляет — using namespace UE::Editor::DataStorage;
2221   Если (ICompatibilityProvider* Storage = UE::Editor::DataStorage::GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
2223     Вызывает Storage->RemoveCompatibleObject(this)
```

<a id="sym-1319889"></a>

## UActorComponent::K2_DestroyComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2229 · function

```
void UActorComponent::K2_DestroyComponent(UObject * Object)
```

AST · строки 2229–2241

```
2231 Объявляет — AActor* MyOwner = GetOwner();
2232 Если (bAllowAnyoneToDestroyMe || Object == this || MyOwner == NULL || MyOwner == Object)
2234   Вызывает DestroyComponent()
2236 Иначе
2239   Вызывает UE_LOGF(LogActorComponent, Error, "May not destroy component %ls owned by %ls.", *GetFullName(), *MyOwner->GetFullName())
```

<a id="sym-1319890"></a>

## UActorComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2243 · function

```
void UActorComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 2243–2262

```
2245 Вызывает check(IsRegistered())
2246 Вызывает check(WorldPrivate->Scene)
2247 Вызывает check(!bRenderStateCreated)
2248 Записывает в bRenderStateCreated значение true
2250 Записывает в bRenderStateDirty значение false
2251 Записывает в bRenderTransformDirty значение false
2252 Записывает в bRenderDynamicDataDirty значение false
2253 Записывает в bRenderInstancesDirty значение false
2255 Ветка препроцессора — #if LOG_RENDER_STATE
2256   Вызывает UE_LOGF(LogActorComponent, Log, "CreateRenderState_Concurrent: %ls", *GetPathName())
2259 Ветка препроцессора — #if WITH_EDITOR
2260   Вызывает FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent(this)
```

<a id="sym-1319891"></a>

## UActorComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2264 · function

```
void UActorComponent::SendRenderTransform_Concurrent()
```

AST · строки 2264–2272

```
2266 Вызывает check(bRenderStateCreated)
2267 Записывает в bRenderTransformDirty значение false
2269 Ветка препроцессора — #if LOG_RENDER_STATE
2270   Вызывает UE_LOGF(LogActorComponent, Log, "SendRenderTransform_Concurrent: %ls", *GetPathName())
```

<a id="sym-1319892"></a>

## UActorComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2274 · function

```
void UActorComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 2274–2282

```
2276 Вызывает check(bRenderStateCreated)
2277 Записывает в bRenderDynamicDataDirty значение false
2279 Ветка препроцессора — #if LOG_RENDER_STATE
2280   Вызывает UE_LOGF(LogActorComponent, Log, "SendRenderDynamicData_Concurrent: %ls", *GetPathName())
```

<a id="sym-1319893"></a>

## UActorComponent::SendRenderInstanceData_Concurrent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2284 · function

```
void UActorComponent::SendRenderInstanceData_Concurrent()
```

AST · строки 2284–2292

```
2286 Вызывает check(bRenderStateCreated)
2287 Записывает в bRenderInstancesDirty значение false
2289 Ветка препроцессора — #if LOG_RENDER_STATE
2290   Вызывает UE_LOGF(LogActorComponent, Log, "SendRenderInstanceData_Concurrent: %ls", *GetPathName())
```

<a id="sym-1319894"></a>

## UActorComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2294 · function

```
void UActorComponent::DestroyRenderState_Concurrent()
```

AST · строки 2294–2314

```
2296 Вызывает check(bRenderStateCreated)
2297 Записывает в bRenderStateCreated значение false
2302 Записывает в bRenderStateDirty значение false
2303 Записывает в bRenderTransformDirty значение false
2304 Записывает в bRenderInstancesDirty значение false
2305 Записывает в bRenderDynamicDataDirty значение false
2307 Ветка препроцессора — #if LOG_RENDER_STATE
2308   Вызывает UE_LOGF(LogActorComponent, Log, "DestroyRenderState_Concurrent: %ls", *GetPathName())
2311 Ветка препроцессора — #if WITH_EDITOR
2312   Вызывает FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent(this)
```

<a id="sym-1319895"></a>

## UActorComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2316 · function

```
void UActorComponent::OnCreatePhysicsState()
```

AST · строки 2316–2324

```
2318 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorComponent::OnCreatePhysicsState)
2319 Вызывает check(IsRegistered() || IsPreRegistering())
2320 Вызывает check(ShouldCreatePhysicsState())
2321 Вызывает check(GetPhysicsScene())
2322 Вызывает check(!bPhysicsStateCreated)
2323 Записывает в bPhysicsStateCreated значение true
```

<a id="sym-1319896"></a>

## UActorComponent::IsAsyncPhysicsStateCreated

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2326 · function

```
bool UActorComponent::IsAsyncPhysicsStateCreated() const
```

Возвращает результат IsPhysicsStateCreated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2326–2329

```
2328 Возвращает IsPhysicsStateCreated()
```

<a id="sym-1319897"></a>

## UActorComponent::GetAsyncPhysicsStateObject

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2331 · function

```
UObject * UActorComponent::GetAsyncPhysicsStateObject() const
```

AST · строки 2331–2334

```
2333 Возвращает const_cast<UActorComponent*>(this)
```

<a id="sym-1319898"></a>

## UActorComponent::OnAsyncCreatePhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2336 · function

```
bool UActorComponent::OnAsyncCreatePhysicsState(const UE::FTimeout & Timeout)
```

AST · строки 2336–2342

```
2338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorComponent::OnAsyncCreatePhysicsState)
2339 Вызывает check(AllowsAsyncPhysicsStateCreation())
2340 Вызывает OnCreatePhysicsState()
2341 Возвращает true
```

<a id="sym-1319899"></a>

## UActorComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2344 · function

```
void UActorComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST с фрагментами · строки 2344–2358

```
2346 Вызывает check(IsPhysicsStateCreated())
2347 Объявляет — check(IsPreRegistering())
2348 Вызывает check(IsAsyncCreatePhysicsStateRunning())
2349 Вызывает check(!IsA<UPrimitiveComponent>() || !Cast<UPrimitiveComponent>(this)->DeferredCreatePhysicsStateScene)
2352 Записывает в PhysicsStateAsyncCreationState значение EPhysicsStateAsyncCreationState::None
2353 Записывает в PhysicsStateAsyncCreationScene значение nullptr
2354 Записывает в bCallAsyncPhysicsStateCreatedDelegate значение true
2356 Вызывает OnPreRegistered()
2357 Вызывает check(IsPreRegistered())
```

<a id="sym-1319900"></a>

## UActorComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2360 · function

```
void UActorComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 2360–2364

```
2362 Вызывает GlobalDestroyPhysicsDelegate.Broadcast(this)
2363 Вызывает ensureMsgf(bRegistered, TEXT("Component has physics state when not registered (%s)"), *GetFullName())
```

<a id="sym-1319901"></a>

## UActorComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2366 · function

```
void UActorComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 2366–2378

```
2368 Вызывает check(IsAsyncDestroyPhysicsStateRunning())
2369 Записывает в PhysicsStateAsyncCreationState значение EPhysicsStateAsyncCreationState::None
2370 Записывает в PhysicsStateAsyncCreationScene значение nullptr
2372 Вызывает checkf(!HasValidPhysicsState(), TEXT("Failed to destroy physics state (%s)"), *GetFullName())
2373 Вызывает check(bPhysicsStateCreated)
2374 Записывает в bPhysicsStateCreated значение false
2376 Вызывает OnPreUnregistered()
2377 Вызывает check(IsPreUnregistered())
```

<a id="sym-1319902"></a>

## UActorComponent::OnPreUnregistered

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2380 · function

```
void UActorComponent::OnPreUnregistered()
```

AST · строки 2380–2390

```
2382 Вызывает check(IsPreUnregistering())
2383 Записывает в RegistrationState значение EComponentRegistrationState::PreUnregistered
2385 Объявляет — AActor* MyOwner = GetOwner();
2386 Если (ULevel* Level = MyOwner ? MyOwner->GetLevel() : nullptr)
2388   Вызывает FLevelRegistrationAccessor::OnPreUnregisteredComponent(Level, this)
```

<a id="sym-1319903"></a>

## UActorComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2392 · function

```
void UActorComponent::OnDestroyPhysicsState()
```

AST · строки 2392–2396

```
2394 Вызывает ensure(bPhysicsStateCreated)
2395 Записывает в bPhysicsStateCreated значение false
```

<a id="sym-1319904"></a>

## UActorComponent::CreatePhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2398 · function

```
void UActorComponent::CreatePhysicsState(bool bAllowDeferral)
```

AST · строки 2398–2456

```
2400 Вызывает LLM_SCOPE(ELLMTag::Chaos)
2401 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
2402 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UWorld::StaticClass(), ELLMTagSet::AssetClasses)
2403 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(NAME_None, UWorld::StaticClass()->GetFName(), GetPackage()->GetFName())
2405 Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentCreatePhysicsState)
2406 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorComponent::CreatePhysicsState)
2408 Если (!bPhysicsStateCreated && GetPhysicsScene() && ShouldCreatePhysicsState())
2410   Объявляет — UPrimitiveComponent* Primitive = Cast<UPrimitiveComponent>(this);
2412   Объявляет — bool ShouldDefer = false;
2413   Если (UWorld* World = GetWorld())
2415     Если (World->GetAllowDeferredPhysicsStateCreation())
2417       Если (GEnableDeferredPhysicsCreation && bAllowDeferral && Primitive && !Primitive->GetGenerateOverlapEvents())
2419         Если (UBodySetup* Setup = Primitive->GetBodySetup())
2421           Если (!Setup->bCreatedPhysicsMeshes)
2423             Записывает в ShouldDefer значение true
2431   Если (ShouldDefer)
2433     Вызывает GetPhysicsScene()->DeferPhysicsStateCreation(Primitive)
2435   Иначе
2438     Вызывает OnCreatePhysicsState()
2440     Вызывает checkf(bPhysicsStateCreated, TEXT("Failed to route OnCreatePhysicsState (%s)"), *GetFullName())
2443     Вызывает GlobalCreatePhysicsDelegate.Broadcast(this)
2447 Иначе
2447   Если (bCallAsyncPhysicsStateCreatedDelegate)
2449     Вызывает check(bPhysicsStateCreated)
2450     Записывает в bCallAsyncPhysicsStateCreatedDelegate значение false
2451     Если (ensure(GetPhysicsScene()))
2453       Вызывает GlobalCreatePhysicsDelegate.Broadcast(this)
```

<a id="sym-1319905"></a>

## UActorComponent::DestroyPhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2458 · function

```
void UActorComponent::DestroyPhysicsState()
```

AST · строки 2458–2508

```
2460 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorComponent::DestroyPhysicsState)
2461 Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentDestroyPhysicsState)
2463 Если (IsAsyncCreatePhysicsStateRunning())
2465   Вызывает check(!IsAsyncDestroyPhysicsStateRunning())
2466   Вызывает check(!IsA<UPrimitiveComponent>() || !Cast<UPrimitiveComponent>(this)->DeferredCreatePhysicsStateScene)
2473   Вызывает PhysicsStateAsyncCreationScene->RemoveAsyncPhysicsStateJobs(this)
2479   Записывает в bCallAsyncPhysicsStateCreatedDelegate значение false
2481   Записывает в PhysicsStateAsyncCreationState значение EPhysicsStateAsyncCreationState::None
2482   Записывает в PhysicsStateAsyncCreationScene значение nullptr
2485 Если (bPhysicsStateCreated)
2487   Вызывает check(!IsAsyncDestroyPhysicsStateRunning())
2489   Вызывает GlobalDestroyPhysicsDelegate.Broadcast(this)
2491   Вызывает ensureMsgf(bRegistered || IsPreRegistered(), TEXT("Component has physics state when not registered (%s)"), *GetFullName())
2494   Вызывает OnDestroyPhysicsState()
2496   Вызывает checkf(!bPhysicsStateCreated, TEXT("Failed to route OnDestroyPhysicsState (%s)"), *GetFullName())
2497   Вызывает checkf(!HasValidPhysicsState(), TEXT("Failed to destroy physics state (%s)"), *GetFullName())
2499 Иначе
2499   Если (GEnableDeferredPhysicsCreation)
2501     Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(this);
2502     Если (PrimitiveComponent && PrimitiveComponent->DeferredCreatePhysicsStateScene != nullptr)
2505       Вызывает PrimitiveComponent->DeferredCreatePhysicsStateScene->RemoveDeferredPhysicsStateCreation(PrimitiveComponent)
```

<a id="sym-1319906"></a>

## UActorComponent::ExecuteRegisterEvents

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2510 · function

```
void UActorComponent::ExecuteRegisterEvents(FRegisterComponentContext * Context)
```

AST · строки 2510–2531

```
2512 Если (!bRegistered)
2514   Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentOnRegister)
2515   Вызывает OnRegister()
2516   Вызывает checkf(bRegistered, TEXT("Failed to route OnRegister (%s)"), *GetFullName())
2519 Если (FApp::CanEverRender() && !bRenderStateCreated && WorldPrivate->Scene && ShouldCreateRenderState())
2521   Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentCreateRenderState)
2522   Вызывает LLM_SCOPE(ELLMTag::SceneRender)
2523   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
2524   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UWorld::StaticClass(), ELLMTagSet::AssetClasses)
2525   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(NAME_None, UWorld::StaticClass()->GetFName(), GetPackage()->GetFName())
2526   Вызывает CreateRenderState_Concurrent(Context)
2527   Вызывает checkf(bRenderStateCreated, TEXT("Failed to route CreateRenderState_Concurrent (%s)"), *GetFullName())
2530 Вызывает CreatePhysicsState(/*bAllowDeferral=*/true)
```

<a id="sym-1319907"></a>

## UActorComponent::ExecuteUnregisterEvents

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2534 · function

```
void UActorComponent::ExecuteUnregisterEvents()
```

AST · строки 2534–2552

```
2536 Вызывает DestroyPhysicsState()
2538 Если (bRenderStateCreated)
2540   Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentDestroyRenderState)
2541   Вызывает checkf(bRegistered, TEXT("Component has render state when not registered (%s)"), *GetFullName())
2542   Вызывает DestroyRenderState_Concurrent()
2543   Вызывает checkf(!bRenderStateCreated, TEXT("Failed to route DestroyRenderState_Concurrent (%s)"), *GetFullName())
2546 Если (bRegistered)
2548   Вызывает SCOPE_CYCLE_COUNTER(STAT_ComponentOnUnregister)
2549   Вызывает OnUnregister()
2550   Вызывает checkf(!bRegistered, TEXT("Failed to route OnUnregister (%s)"), *GetFullName())
```

<a id="sym-1319908"></a>

## UActorComponent::ReregisterComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2554 · function

```
void UActorComponent::ReregisterComponent()
```

AST · строки 2554–2566

```
2556 Если (AllowReregistration())
2558   Если (!IsRegistered())
2560     Вызывает UE_LOGF(LogActorComponent, Log, "ReregisterComponent: (%ls) Not currently registered. Aborting.", *GetPathName())
2561     Завершает вызов без значения
2564   Вызывает FComponentReregisterContext(this)
```

<a id="sym-1319909"></a>

## UActorComponent::RecreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2568 · function

```
void UActorComponent::RecreateRenderState_Concurrent()
```

AST · строки 2568–2592

```
2570 Объявляет — bool bCanRecreate = IsRegistered() && WorldPrivate->Scene;
2572 Если (bRenderStateCreated)
2576   Если (bCanRecreate)
2578     Вызывает check(bRenderStateRecreating == false)
2579     Записывает в bRenderStateRecreating значение true
2581   Вызывает check(IsRegistered())
2582   Вызывает DestroyRenderState_Concurrent()
2583   Вызывает checkf(!bRenderStateCreated, TEXT("Failed to route DestroyRenderState_Concurrent (%s)"), *GetFullName())
2586 Если (bCanRecreate)
2588   Вызывает CreateRenderState_Concurrent(nullptr)
2589   Записывает в bRenderStateRecreating значение false
2590   Вызывает checkf(bRenderStateCreated, TEXT("Failed to route CreateRenderState_Concurrent (%s)"), *GetFullName())
```

<a id="sym-1319910"></a>

## UActorComponent::RecreatePhysicsState

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2594 · function

```
void UActorComponent::RecreatePhysicsState()
```

AST · строки 2594–2605

```
2596 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorComponent::RecreatePhysicsState)
2597 Вызывает check(!IsAsyncCreatePhysicsStateRunning())
2599 Вызывает DestroyPhysicsState()
2601 Если (IsRegistered())
2603   Вызывает CreatePhysicsState()
```

<a id="sym-1319911"></a>

## UActorComponent::SetTickGroup

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2607 · function

```
void UActorComponent::SetTickGroup(ETickingGroup NewTickGroup)
```

Выполняет присваивание PrimaryComponentTick.TickGroup из NewTickGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2607–2610

```
2609 Записывает в PrimaryComponentTick.TickGroup значение NewTickGroup
```

<a id="sym-1319912"></a>

## UActorComponent::AddTickPrerequisiteActor

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2613 · function

```
void UActorComponent::AddTickPrerequisiteActor(AActor * PrerequisiteActor)
```

AST · строки 2613–2619

```
2615 Если (PrimaryComponentTick.bCanEverTick && PrerequisiteActor && PrerequisiteActor->PrimaryActorTick.bCanEverTick)
2617   Вызывает PrimaryComponentTick.AddPrerequisite(PrerequisiteActor, PrerequisiteActor->PrimaryActorTick)
```

<a id="sym-1319913"></a>

## UActorComponent::AddTickPrerequisiteComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2621 · function

```
void UActorComponent::AddTickPrerequisiteComponent(UActorComponent * PrerequisiteComponent)
```

AST · строки 2621–2627

```
2623 Если (PrimaryComponentTick.bCanEverTick && PrerequisiteComponent && PrerequisiteComponent->PrimaryComponentTick.bCanEverTick)
2625   Вызывает PrimaryComponentTick.AddPrerequisite(PrerequisiteComponent, PrerequisiteComponent->PrimaryComponentTick)
```

<a id="sym-1319914"></a>

## UActorComponent::RemoveTickPrerequisiteActor

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2629 · function

```
void UActorComponent::RemoveTickPrerequisiteActor(AActor * PrerequisiteActor)
```

AST · строки 2629–2635

```
2631 Если (PrerequisiteActor)
2633   Вызывает PrimaryComponentTick.RemovePrerequisite(PrerequisiteActor, PrerequisiteActor->PrimaryActorTick)
```

<a id="sym-1319915"></a>

## UActorComponent::RemoveTickPrerequisiteComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2637 · function

```
void UActorComponent::RemoveTickPrerequisiteComponent(UActorComponent * PrerequisiteComponent)
```

AST · строки 2637–2643

```
2639 Если (PrerequisiteComponent)
2641   Вызывает PrimaryComponentTick.RemovePrerequisite(PrerequisiteComponent, PrerequisiteComponent->PrimaryComponentTick)
```

<a id="sym-1319916"></a>

## UActorComponent::DoDeferredRenderUpdates_Concurrent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2645 · function

```
void UActorComponent::DoDeferredRenderUpdates_Concurrent()
```

AST · строки 2645–2692

```
2647 Вызывает LLM_SCOPE(ELLMTag::SceneRender)
2648 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
2649 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UWorld::StaticClass(), ELLMTagSet::AssetClasses)
2650 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(NAME_None, UWorld::StaticClass()->GetFName(), GetPackage()->GetFName())
2652 Вызывает checkf(!IsUnreachable(), TEXT("%s"), *GetFullName())
2653 Вызывает checkf(!IsTemplate(), TEXT("%s"), *GetFullName())
2654 Вызывает checkf(IsValidChecked(this), TEXT("%s"), *GetFullName())
2656 Объявляет — FScopeCycleCounterUObject ContextScope(this);
2657 Ветка препроцессора — #if STATS
2658   Объявляет — FScopeCycleCounterUObject AdditionalScope(AdditionalStatObject());
2661 Если (!IsRegistered())
2663   Вызывает UE_LOGF(LogActorComponent, Log, "UpdateComponent: (%ls) Not registered, Aborting.", *GetPathName())
2664   Завершает вызов без значения
2667 Если (bRenderStateDirty)
2669   Вызывает SCOPE_CYCLE_COUNTER(STAT_PostTickComponentRecreate)
2670   Вызывает RecreateRenderState_Concurrent()
2671   Вызывает checkf(!bRenderStateDirty, TEXT("Failed to route CreateRenderState_Concurrent (%s)"), *GetFullName())
2673 Иначе
2675   Вызывает SCOPE_CYCLE_COUNTER(STAT_PostTickComponentLW)
2676   Если (bRenderTransformDirty)
2679     Вызывает SendRenderTransform_Concurrent()
2682   Если (bRenderDynamicDataDirty)
2684     Вызывает SendRenderDynamicData_Concurrent()
2687   Если (bRenderInstancesDirty)
2689     Вызывает SendRenderInstanceData_Concurrent()
```

<a id="sym-1319917"></a>

## UActorComponent::MarkRenderStateDirty

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2695 · function

```
void UActorComponent::MarkRenderStateDirty()
```

AST · строки 2695–2710

```
2698 Если (IsRegistered() && bRenderStateCreated && (!bRenderStateDirty || !GetWorld()))
2701   Записывает в bRenderStateDirty значение true
2702   Вызывает MarkForNeededEndOfFrameRecreate()
2704   Вызывает MarkRenderStateDirtyEvent.Broadcast(*this)
2706   Ветка препроцессора — #if WITH_EDITOR
2707     Вызывает FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent(this)
```

<a id="sym-1319918"></a>

## UActorComponent::MarkRenderTransformDirty

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2713 · function

```
void UActorComponent::MarkRenderTransformDirty()
```

AST · строки 2713–2720

```
2715 Если (IsRegistered() && bRenderStateCreated)
2717   Записывает в bRenderTransformDirty значение true
2718   Вызывает MarkForNeededEndOfFrameUpdate()
```

<a id="sym-1319919"></a>

## UActorComponent::MarkRenderInstancesDirty

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2722 · function

```
void UActorComponent::MarkRenderInstancesDirty()
```

AST · строки 2722–2729

```
2724 Если (IsRegistered() && bRenderStateCreated)
2726   Записывает в bRenderInstancesDirty значение true
2727   Вызывает MarkForNeededEndOfFrameUpdate()
```

<a id="sym-1319920"></a>

## UActorComponent::MarkRenderDynamicDataDirty

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2732 · function

```
void UActorComponent::MarkRenderDynamicDataDirty()
```

AST · строки 2732–2741

```
2735 Если (IsRegistered() && bRenderStateCreated)
2738   Записывает в bRenderDynamicDataDirty значение true
2739   Вызывает MarkForNeededEndOfFrameUpdate()
```

<a id="sym-1319921"></a>

## UActorComponent::MarkForNeededEndOfFrameUpdate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2743 · function

```
void UActorComponent::MarkForNeededEndOfFrameUpdate(bool bReadyForEarlyUpdate)
```

AST · строки 2743–2770

```
2745 Если (bNeverNeedsRenderUpdate)
2747   Завершает вызов без значения
2750 Объявляет — UWorld* ComponentWorld = GetWorld();
2751 Если (ComponentWorld)
2753   Если (bReadyForEarlyUpdate)
2755     Если (!bReadyForEarlyEndOfFrameUpdate && MarkedForEndOfFrameUpdateArrayIndex != INDEX_NONE)
2757       Вызывает ComponentWorld->ClearActorComponentEndOfFrameUpdate(this)
2760     Записывает в bReadyForEarlyEndOfFrameUpdate значение true
2763   Вызывает ComponentWorld->MarkActorComponentForNeededEndOfFrameUpdate(this, RequiresGameThreadEndOfFrameUpdates())
2765 Иначе
2765   Если (!IsUnreachable())
2768     Вызывает DoDeferredRenderUpdates_Concurrent()
```

<a id="sym-1319922"></a>

## UActorComponent::ClearNeedEndOfFrameUpdate_Internal

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2772 · function

```
void UActorComponent::ClearNeedEndOfFrameUpdate_Internal()
```

AST · строки 2772–2778

```
2774 Если (UWorld* World = GetWorld())
2776   Вызывает World->ClearActorComponentEndOfFrameUpdate(this)
```

<a id="sym-1319923"></a>

## UActorComponent::MarkForNeededEndOfFrameRecreate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2780 · function

```
void UActorComponent::MarkForNeededEndOfFrameRecreate()
```

AST · строки 2780–2798

```
2782 Если (bNeverNeedsRenderUpdate)
2784   Завершает вызов без значения
2787 Объявляет — UWorld* ComponentWorld = GetWorld();
2788 Если (ComponentWorld)
2791   Вызывает ComponentWorld->MarkActorComponentForNeededEndOfFrameUpdate(this, RequiresGameThreadEndOfFrameRecreate())
2793 Иначе
2793   Если (!IsUnreachable())
2796     Вызывает DoDeferredRenderUpdates_Concurrent()
```

<a id="sym-1319924"></a>

## UActorComponent::RequiresGameThreadEndOfFrameUpdates

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2800 · function

```
bool UActorComponent::RequiresGameThreadEndOfFrameUpdates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2800–2803

```
2802 Возвращает false
```

<a id="sym-1319925"></a>

## UActorComponent::RequiresGameThreadEndOfFrameRecreate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2805 · function

```
bool UActorComponent::RequiresGameThreadEndOfFrameRecreate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2805–2808

```
2807 Возвращает true
```

<a id="sym-1319926"></a>

## UActorComponent::RequiresPreEndOfFrameSync

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2810 · function

```
bool UActorComponent::RequiresPreEndOfFrameSync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2810–2813

```
2812 Возвращает false
```

<a id="sym-1319927"></a>

## UActorComponent::Activate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2815 · function

```
void UActorComponent::Activate(bool bReset)
```

AST · строки 2815–2824

```
2817 Если (bReset || ShouldActivate()==true)
2819   Вызывает SetComponentTickEnabled(true)
2820   Вызывает SetActiveFlag(true)
2822   Вызывает OnComponentActivated.Broadcast(this, bReset)
```

<a id="sym-1319928"></a>

## UActorComponent::Deactivate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2826 · function

```
void UActorComponent::Deactivate()
```

AST · строки 2826–2835

```
2828 Если (ShouldActivate()==false)
2830   Вызывает SetComponentTickEnabled(false)
2831   Вызывает SetActiveFlag(false)
2833   Вызывает OnComponentDeactivated.Broadcast(this)
```

<a id="sym-1319929"></a>

## UActorComponent::ShouldActivate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2837 · function

```
bool UActorComponent::ShouldActivate() const
```

AST · строки 2837–2841

```
2840 Возвращает !IsActive()
```

<a id="sym-1319930"></a>

## UActorComponent::SetActive

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2843 · function

```
void UActorComponent::SetActive(bool bNewActive,bool bReset)
```

AST · строки 2843–2856

```
2846 Если (bNewActive)
2849   Вызывает Activate(bReset)
2852 Иначе
2854   Вызывает Deactivate()
```

<a id="sym-1319931"></a>

## UActorComponent::SetAutoActivate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2858 · function

```
void UActorComponent::SetAutoActivate(bool bNewAutoActivate)
```

AST · строки 2858–2868

```
2860 Если (!bRegistered || IsOwnerRunningUserConstructionScript())
2862   Записывает в bAutoActivate значение bNewAutoActivate
2864 Иначе
2866   Вызывает UE_LOGF(LogActorComponent, Warning, "SetAutoActivate called on component %ls after construction!", *GetFullName())
```

<a id="sym-1319932"></a>

## UActorComponent::ToggleActive

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2870 · function

```
void UActorComponent::ToggleActive()
```

AST · строки 2870–2873

```
2872 Вызывает SetActive(!IsActive())
```

<a id="sym-1319933"></a>

## UActorComponent::SetTickableWhenPaused

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2875 · function

```
void UActorComponent::SetTickableWhenPaused(bool bTickableWhenPaused)
```

Выполняет присваивание PrimaryComponentTick.bTickEvenWhenPaused из bTickableWhenPaused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2875–2878

```
2877 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение bTickableWhenPaused
```

<a id="sym-1319934"></a>

## UActorComponent::IsOwnerRunningUserConstructionScript

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2880 · function

```
bool UActorComponent::IsOwnerRunningUserConstructionScript() const
```

AST · строки 2880–2884

```
2882 Объявляет — AActor* MyOwner = GetOwner();
2883 Возвращает (MyOwner && MyOwner->IsRunningUserConstructionScript())
```

<a id="sym-1319935"></a>

## UActorComponent::AddAssetUserData

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2886 · function

```
void UActorComponent::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 2886–2893

```
2888 Если (InUserData != NULL)
2890   Вызывает RemoveUserDataOfClass(InUserData->GetClass())
2891   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1319936"></a>

## UActorComponent::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2895 · function

```
UAssetUserData * UActorComponent::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 2895–2907

```
2897 Объявляет — const TArray<UAssetUserData*>* ArrayPtr = GetAssetUserDataArray();
2898 Цикл — for (int32 DataIdx = 0; DataIdx < ArrayPtr->Num(); DataIdx++)
2900   Объявляет — UAssetUserData* Datum = (*ArrayPtr)[DataIdx];
2901   Если (Datum != NULL && Datum->IsA(InUserDataClass))
2903     Возвращает Datum
2906 Возвращает NULL
```

<a id="sym-1319937"></a>

## UActorComponent::GetAssetUserDataArray

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2909 · function

```
const TArray<UAssetUserData * > * UActorComponent::GetAssetUserDataArray() const
```

AST · строки 2909–2927

```
2911 Ветка препроцессора — #if WITH_EDITOR
2912   Если (IsRunningCookCommandlet())
2914     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
2916   Иначе
2918     Объявляет — static thread_local TArray<TObjectPtr<UAssetUserData>> CachedAssetUserData;
2919     Вызывает CachedAssetUserData.Reset()
2920     Вызывает CachedAssetUserData.Append(AssetUserData)
2921     Вызывает CachedAssetUserData.Append(AssetUserDataEditorOnly)
2922     Возвращает &ToRawPtrTArrayUnsafe(CachedAssetUserData)
2924   Ветка препроцессора — #else
2925     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1319938"></a>

## UActorComponent::RemoveUserDataOfClass

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2929 · function

```
void UActorComponent::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 2929–2951

```
2931 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
2933   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
2934   Если (Datum != NULL && Datum->IsA(InUserDataClass))
2936     Вызывает AssetUserData.RemoveAt(DataIdx)
2937     Завершает вызов без значения
2940 Ветка препроцессора — #if WITH_EDITOR
2941   Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserDataEditorOnly.Num(); DataIdx++)
2943     Объявляет — UAssetUserData* Datum = AssetUserDataEditorOnly[DataIdx];
2944     Если (Datum != NULL && Datum->IsA(InUserDataClass))
2946       Вызывает AssetUserDataEditorOnly.RemoveAt(DataIdx)
2947       Завершает вызов без значения
```

<a id="sym-1319939"></a>

## UActorComponent::OnCreatedFromReplication

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2953 · function

```
void UActorComponent::OnCreatedFromReplication()
```

AST · строки 2953–2957

```
2955 Вызывает RegisterComponent()
2956 Вызывает SetIsReplicated(true)
```

<a id="sym-1319940"></a>

## UActorComponent::OnDestroyedFromReplication

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2959 · function

```
void UActorComponent::OnDestroyedFromReplication()
```

Передаёт управление DestroyComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2959–2962

```
2961 Вызывает DestroyComponent()
```

<a id="sym-1319941"></a>

## UActorComponent::SetNetAddressable

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2964 · function

```
void UActorComponent::SetNetAddressable()
```

Выполняет присваивание bNetAddressable из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2964–2967

```
2966 Записывает в bNetAddressable значение true
```

<a id="sym-1319942"></a>

## UActorComponent::IsNameStableForNetworking

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2969 · function

```
bool UActorComponent::IsNameStableForNetworking() const
```

AST · строки 2969–2981

```
2980 Возвращает bNetAddressable || (Super::IsNameStableForNetworking() && (CreationMethod != EComponentCreationMethod::UserConstructionScript))
```

<a id="sym-1319943"></a>

## UActorComponent::IsSupportedForNetworking

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2983 · function

```
bool UActorComponent::IsSupportedForNetworking() const
```

AST · строки 2983–2986

```
2985 Возвращает GetIsReplicated() || IsNameStableForNetworking()
```

<a id="sym-1319944"></a>

## UActorComponent::SetIsReplicated

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 2988 · function

```
void UActorComponent::SetIsReplicated(bool bShouldReplicate)
```

AST · строки 2988–3009

```
2990 Если (GetIsReplicated() != bShouldReplicate)
2992   Вызывает ensureMsgf(!NeedsInitialization(), TEXT("SetIsReplicatedByDefault is preferred during Component Construction."))
2994   Если (GetComponentClassCanReplicate())
2996     Записывает в bReplicates значение bShouldReplicate
2997     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UActorComponent, bReplicates, this)
2999     Если (AActor* MyOwner = GetOwner())
3001       Вызывает MyOwner->UpdateReplicatedComponent( this )
3004   Иначе
3006     Вызывает UE_LOGF(LogActorComponent, Error, "Calling SetIsReplicated on component of Class '%ls' which cannot replicate.", *GetClass()->GetName())
```

<a id="sym-1319945"></a>

## UActorComponent::AddReplicatedSubObject

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3011 · function

```
void UActorComponent::AddReplicatedSubObject(UObject * SubObject,ELifetimeCondition NetCondition)
```

AST · строки 3011–3017

```
3013 Если (AActor* MyOwner=GetOwner())
3015   Вызывает MyOwner->AddActorComponentReplicatedSubObject(this, SubObject, NetCondition)
```

<a id="sym-1319946"></a>

## UActorComponent::RemoveReplicatedSubObject

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3019 · function

```
void UActorComponent::RemoveReplicatedSubObject(UObject * SubObject)
```

AST · строки 3019–3025

```
3021 Если (AActor* MyOwner=GetOwner())
3023   Вызывает MyOwner->RemoveActorComponentReplicatedSubObject(this, SubObject)
```

<a id="sym-1319947"></a>

## UActorComponent::DestroyReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3027 · function

```
void UActorComponent::DestroyReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

AST · строки 3027–3033

```
3029 Если (AActor* MyOwner = GetOwner())
3031   Вызывает MyOwner->DestroyReplicatedSubObjectOnRemotePeers(this, SubObject)
```

<a id="sym-1319948"></a>

## UActorComponent::TearOffReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3035 · function

```
void UActorComponent::TearOffReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

AST · строки 3035–3041

```
3037 Если (AActor* MyOwner=GetOwner())
3039   Вызывает MyOwner->TearOffReplicatedSubObjectOnRemotePeers(this, SubObject)
```

<a id="sym-1319949"></a>

## UActorComponent::IsReplicatedSubObjectRegistered

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3043 · function

```
bool UActorComponent::IsReplicatedSubObjectRegistered(const UObject * SubObject) const
```

AST · строки 3043–3051

```
3045 Если (AActor* MyOwner=GetOwner())
3047   Возвращает MyOwner->IsActorComponentReplicatedSubObjectRegistered(this, SubObject)
3050 Возвращает false
```

<a id="sym-1319950"></a>

## UActorComponent::ReplicateSubobjects

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3053 · function

```
bool UActorComponent::ReplicateSubobjects(UActorChannel * Channel,FOutBunch * Bunch,FReplicationFlags * RepFlags)
```

AST · строки 3053–3057

```
3055 Вызывает UActorChannel::SetCurrentSubObjectOwner(this)
3056 Возвращает false
```

<a id="sym-1319951"></a>

## UActorComponent::GetComponentClassCanReplicate

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3059 · function

```
bool UActorComponent::GetComponentClassCanReplicate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3059–3062

```
3061 Возвращает true
```

<a id="sym-1319952"></a>

## UActorComponent::GetOwnerRole

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3064 · function

```
ENetRole UActorComponent::GetOwnerRole() const
```

AST · строки 3064–3068

```
3066 Объявляет — AActor* MyOwner = GetOwner();
3067 Возвращает (MyOwner ? MyOwner->GetLocalRole() : ROLE_None)
```

<a id="sym-1319953"></a>

## UActorComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3070 · function

```
void UActorComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 3070–3083

```
3072 Объявляет — UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass());
3073 Если (BPClass != NULL)
3075   Вызывает BPClass->GetLifetimeBlueprintReplicationList(OutLifetimeProps)
3078 Объявляет — FDoRepLifetimeParams SharedParams;
3079 Записывает в SharedParams.bIsPushBased значение true
3081 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UActorComponent, bIsActive, SharedParams)
3082 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UActorComponent, bReplicates, SharedParams)
```

<a id="sym-1319954"></a>

## UActorComponent::OnRep_IsActive

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3085 · function

```
void UActorComponent::OnRep_IsActive()
```

AST · строки 3085–3088

```
3087 Вызывает SetComponentTickEnabled(IsActive())
```

<a id="sym-1319955"></a>

## UActorComponent::CanEditChange

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3091 · function

```
bool UActorComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 3091–3109

```
3093 Если (AActor* Owner = GetOwner())
3095   Если (!Owner->CanEditChangeComponent(this, InProperty))
3097     Возвращает false
3100 Если (Super::CanEditChange(InProperty))
3102   Объявляет — UActorComponent* ComponentArchetype = Cast<UActorComponent>(GetArchetype());
3103   Если (ComponentArchetype == nullptr || ComponentArchetype->bEditableWhenInherited)
3105     Возвращает true
3108 Возвращает false
```

<a id="sym-1319956"></a>

## UActorComponent::RegisterReplicationFragments

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3112 · function

```
void UActorComponent::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

AST · строки 3112–3125

```
3114 Если (CreationMethod == EComponentCreationMethod::UserConstructionScript)
3116   Если (!IsNameStableForNetworking() && GetArchetype() != GetClass()->GetDefaultObject())
3118     Обновляет RegistrationFlags операцией |= с UE::Net::EFragmentRegistrationFlags::InitializeDefaultStateFromClassDefaults
3119     Вызывает UE_LOGF(LogIris, Warning, "The default state of replicated dynamic component %ls::%ls will be built using the class CDO instead of the archetype. The non-replicated properties of the component on clients may be initialized wrong.", *GetNameSafe(GetOwner()), *GetName())
3124 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-1319957"></a>

## UActorComponent::OnReplicationStartedForIris

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3127 · function

```
void UActorComponent::OnReplicationStartedForIris(const FOnReplicationStartedParams &)
```

AST · строки 3127–3129

```
3128 Пустое тело функции.
```

<a id="sym-1319958"></a>

## UActorComponent::OnStopReplicationForIris

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3131 · function

```
void UActorComponent::OnStopReplicationForIris(const FOnStopReplicationParams &)
```

AST · строки 3131–3133

```
3132 Пустое тело функции.
```

<a id="sym-1319959"></a>

## UActorComponent::IsEditableWhenInherited

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3135 · function

```
bool UActorComponent::IsEditableWhenInherited() const
```

AST с фрагментами · строки 3135–3153

```
3137 Объявляет — bool bCanEdit = bEditableWhenInherited;
3138 Если (bCanEdit)
3140   Ветка препроцессора — #if WITH_EDITOR
3141     Если (CreationMethod == EComponentCreationMethod::Native && !IsTemplate())
3143       Записывает в bCanEdit значение FComponentEditorUtils::GetPropertyForEditableNativeComponent(this) != nullptr
3145     Фрагмент с неоднозначным синтаксисом — else
3147   Если (CreationMethod == EComponentCreationMethod::UserConstructionScript)
3149     Записывает в bCanEdit значение false
3152 Возвращает bCanEdit
```

<a id="sym-1319960"></a>

## UActorComponent::DetermineUCSModifiedProperties

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3155 · function

```
void UActorComponent::DetermineUCSModifiedProperties()
```

AST с фрагментами · строки 3155–3218

```
3157 Если (CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
3159   Объявляет — TArray<FSimpleMemberReference> UCSModifiedProperties;
3161   Объявляет — class FComponentPropertySkipper : public FArchive { public: FComponentPropertySkipper() : FArchive() { this->SetIsSaving(true); // Include properties that would normally skip tagged serialization (e.g. bulk serialization of array properties). ArPortFlags |= PPF_ForceTaggedSerialization; } virtual bool ShouldSkipProperty(const FProperty* InProperty) const override { static const FName MD_SkipUCSModifiedProperties("SkipUCSModifiedProperties"); return (InProperty->HasAnyPropertyFlags(CPF_Transient) || !InProperty->HasAnyPropertyFlags(CPF_Edit | CPF_Interp) || InProperty->IsA<FMulticastDelegateProperty>() #if WITH_EDITOR || InProperty->HasMetaData(MD_SkipUCSModifiedProperties) #endif ); } } PropertySkipper;
3186   Объявляет — UClass* ComponentClass = GetClass();
3187   Объявляет — UObject* ComponentArchetype = GetArchetype();
3189   Цикл — for (TFieldIterator<FProperty> It(ComponentClass); It; ++It)
3191     Объявляет — FProperty* Property = *It;
3192     Если ( Property->ShouldSerializeValue(PropertySkipper) )
3194       Цикл — for( int32 Idx=0; Idx<Property->ArrayDim; Idx++ )
3196         Объявляет — uint8* DataPtr = Property->ContainerPtrToValuePtr <uint8>((uint8*)this, Idx);
3197         Объявляет — uint8* DefaultValue = Property->ContainerPtrToValuePtrForDefaults<uint8>(ComponentClass, (uint8*)ComponentArchetype, Idx);
3198         Если (!Property->Identical( DataPtr, DefaultValue, PPF_DeepCompareInstances))
3200           Вызывает UCSModifiedProperties.Add(FSimpleMemberReference())
3201           Вызывает FMemberReference::FillSimpleMemberReference<FProperty>(Property, UCSModifiedProperties.Last())
3202           Выходит из ближайшего цикла или switch — break;
3208   Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_Write);
3209   Если (UCSModifiedProperties.Num() > 0)
3211     Вызывает AllUCSModifiedProperties.Add(this, MoveTemp(UCSModifiedProperties))
3213   Иначе
3215     Вызывает AllUCSModifiedProperties.Remove(this)
```

<a id="sym-1319961"></a>

## UActorComponent::DetermineUCSModifiedProperties::FComponentPropertySkipper::FComponentPropertySkipper

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3164 · function

```
UActorComponent::DetermineUCSModifiedProperties::FComponentPropertySkipper::FComponentPropertySkipper()
```

AST · строки 3164–3171

```
3165 Инициализирует — : FArchive()
3167 Вызывает this->SetIsSaving(true)
3170 Обновляет ArPortFlags операцией |= с PPF_ForceTaggedSerialization
```

<a id="sym-1319962"></a>

## UActorComponent::DetermineUCSModifiedProperties::FComponentPropertySkipper::ShouldSkipProperty

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3173 · function

```
bool UActorComponent::DetermineUCSModifiedProperties::FComponentPropertySkipper::ShouldSkipProperty(const FProperty * InProperty) const
```

AST с фрагментами · строки 3173–3183

```
3175 Объявляет — static const FName MD_SkipUCSModifiedProperties("SkipUCSModifiedProperties");
3176 Возвращает (InProperty->HasAnyPropertyFlags(CPF_Transient) || !InProperty->HasAnyPropertyFlags(CPF_Edit | CPF_Interp) || InProperty->IsA<FMulticastDelegateProperty>() #if WITH_EDITOR || InProperty->HasMetaData(MD_SkipUCSModifiedProperties) #endif )
```

<a id="sym-1319963"></a>

## UActorComponent::GetUCSModifiedProperties

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3220 · function

```
void UActorComponent::GetUCSModifiedProperties(TSet<const FProperty * > & ModifiedProperties) const
```

AST · строки 3220–3230

```
3222 Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_ReadOnly);
3223 Если (TArray<FSimpleMemberReference>* UCSModifiedProperties = AllUCSModifiedProperties.Find(this))
3225   Перебор — for (const FSimpleMemberReference& MemberReference : *UCSModifiedProperties)
3227     Вызывает ModifiedProperties.Add(FMemberReference::ResolveSimpleMemberReference<FProperty>(MemberReference))
```

<a id="sym-1319964"></a>

## UActorComponent::RemoveUCSModifiedProperties

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3232 · function

```
void UActorComponent::RemoveUCSModifiedProperties(const TArray<FProperty * > & Properties)
```

AST · строки 3232–3244

```
3234 Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_Write);
3235 Если (TArray<FSimpleMemberReference>* UCSModifiedProperties = AllUCSModifiedProperties.Find(this))
3237   Перебор — for (FProperty* Property : Properties)
3239     Объявляет — FSimpleMemberReference MemberReference;
3240     Вызывает FMemberReference::FillSimpleMemberReference<FProperty>(Property, MemberReference)
3241     Вызывает UCSModifiedProperties->RemoveSwap(MemberReference)
```

<a id="sym-1319965"></a>

## UActorComponent::ClearUCSModifiedProperties

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3246 · function

```
void UActorComponent::ClearUCSModifiedProperties()
```

AST · строки 3246–3250

```
3248 Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_Write);
3249 Вызывает AllUCSModifiedProperties.Remove(this)
```

<a id="sym-1319966"></a>

## UActorComponent::AddReferencedObjects

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3252 · function

```
void UActorComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 3252–3264

```
3254 Вызывает Super::AddReferencedObjects(InThis, Collector)
3256 Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_ReadOnly);
3257 Если (TArray<FSimpleMemberReference>* UCSModifiedProperties = AllUCSModifiedProperties.Find(CastChecked<UActorComponent>(InThis)))
3259   Перебор — for (FSimpleMemberReference& MemberReference : *UCSModifiedProperties)
3261     Вызывает Collector.AddReferencedObject(MemberReference.MemberParent)
```

<a id="sym-1319967"></a>

## UActorComponent::SetCanEverAffectNavigation

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3266 · function

```
void UActorComponent::SetCanEverAffectNavigation(bool bRelevant)
```

AST · строки 3266–3274

```
3268 Если (bCanEverAffectNavigation != bRelevant)
3270   Записывает в bCanEverAffectNavigation значение bRelevant
3272   Вызывает HandleCanEverAffectNavigationChange()
```

<a id="sym-1319968"></a>

## UActorComponent::HandleCanEverAffectNavigationChange

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3276 · function

```
void UActorComponent::HandleCanEverAffectNavigationChange(bool bForceUpdate)
```

AST · строки 3276–3298

```
3279 Если (bRegistered || bForceUpdate)
3281   Если (bCanEverAffectNavigation)
3284     Записывает в bNavigationRelevant значение IsNavigationRelevant()
3287     Вызывает FNavigationSystem::OnComponentRegistered(*this)
3289   Иначе
3292     Записывает в bNavigationRelevant значение false
3295     Вызывает FNavigationSystem::OnComponentUnregistered(*this)
```

<a id="sym-1319969"></a>

## UActorComponent::Serialize

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3300 · function

```
void UActorComponent::Serialize(FArchive & Ar)
```

AST · строки 3300–3373

```
3302 Вызывает Super::Serialize(Ar)
3304 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
3305 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
3307 Если (Ar.IsLoading() && (Ar.HasAnyPortFlags(PPF_DuplicateForPIE)||!Ar.HasAnyPortFlags(PPF_Duplicate)) && !IsTemplate())
3309   Записывает в bHasBeenCreated значение true
3312 Если (Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) >= FFortniteReleaseBranchCustomObjectVersion::ActorComponentUCSModifiedPropertiesSparseStorage)
3314   Если (Ar.IsLoading())
3316     Объявляет — TArray<FSimpleMemberReference> UCSModifiedProperties;
3317     Операция — Ar << UCSModifiedProperties
3319     Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_Write);
3320     Если (UCSModifiedProperties.Num() > 0)
3322       Вызывает AllUCSModifiedProperties.Add(this, MoveTemp(UCSModifiedProperties))
3324     Иначе
3326       Вызывает AllUCSModifiedProperties.Remove(this)
3329   Иначе
3331     Объявляет — UE::TRWScopeLock Lock(AllUCSModifiedPropertiesLock, SLT_ReadOnly);
3332     Если (TArray<FSimpleMemberReference>* UCSModifiedProperties = AllUCSModifiedProperties.Find(this))
3334       Операция — Ar << *UCSModifiedProperties
3336     Иначе
3338       Объявляет — TArray<FSimpleMemberReference> EmptyUCSModifiedProperties;
3339       Операция — Ar << EmptyUCSModifiedProperties
3344 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
3345   Если (Ar.IsMigratingRemoteObjects())
3347     Объявляет — uint8 ComponentFlags = 0;
3349     Если (Ar.IsSaving())
3351       Обновляет ComponentFlags операцией |= с (bRegistered & 1) << 0
3352       Обновляет ComponentFlags операцией |= с (bHasBeenInitialized & 1) << 1
3353       Обновляет ComponentFlags операцией |= с (bTickFunctionsRegistered & 1) << 2
3354       Обновляет ComponentFlags операцией |= с (bHasBegunPlay & 1) << 3
3355       Обновляет ComponentFlags операцией |= с (bPhysicsStateCreated & 1) << 4
3356       Обновляет ComponentFlags операцией |= с (IsComponentTickEnabled() & 1) << 5
3360     Операция — Ar << ComponentFlags
3362     Если (Ar.IsLoading())
3364       Записывает в bRegistered значение (ComponentFlags >> 0) & 1
3365       Записывает в bHasBeenInitialized значение (ComponentFlags >> 1) & 1
3366       Записывает в bTickFunctionsRegistered значение (ComponentFlags >> 2) & 1
3367       Записывает в bHasBegunPlay значение (ComponentFlags >> 3) & 1
3368       Записывает в bPhysicsStateCreated значение (ComponentFlags >> 4) & 1
3369       Записывает в bComponentTickEnabled значение (ComponentFlags >> 5) & 1
```

<a id="sym-1319970"></a>

## UActorComponent::PostApplyToComponent

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3375 · function

```
void UActorComponent::PostApplyToComponent()
```

AST · строки 3375–3381

```
3377 Если (IsRegistered())
3379   Вызывает ReregisterComponent()
```

<a id="sym-1319971"></a>

## UActorComponent::GetActorOwnerNoninline

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3383 · function

```
AActor * UActorComponent::GetActorOwnerNoninline() const
```

AST · строки 3383–3388

```
3387 Возвращает GetTypedOuter<AActor>()
```

<a id="sym-1319972"></a>

## UActorComponent::SetIsReplicatedByDefault

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3390 · function

```
void UActorComponent::SetIsReplicatedByDefault(const bool bNewReplicates)
```

AST · строки 3390–3403

```
3393 Если (LIKELY(NeedsInitialization()))
3395   Записывает в bReplicates значение bNewReplicates
3396   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UActorComponent, bReplicates, this)
3398 Иначе
3400   Вызывает ensureMsgf(false, TEXT("SetIsReplicatedByDefault should only be called during Component Construction. Class=%s"), *GetPathNameSafe(GetClass()))
3401   Вызывает SetIsReplicated(bNewReplicates)
```

<a id="sym-1319973"></a>

## UActorComponent::SetActiveFlag

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3405 · function

```
void UActorComponent::SetActiveFlag(const bool bNewIsActive)
```

AST · строки 3405–3409

```
3407 Записывает в bIsActive значение bNewIsActive
3408 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UActorComponent, bIsActive, this)
```

<a id="sym-1319974"></a>

## UActorComponent::OwnerNeedsInitialization

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3411 · function

```
bool UActorComponent::OwnerNeedsInitialization() const
```

AST · строки 3411–3415

```
3413 Объявляет — AActor* Owner = GetOwner();
3414 Возвращает Owner && Owner->HasAnyFlags(RF_NeedInitialization)
```

<a id="sym-1319975"></a>

## UActorComponent::NeedsInitialization

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3417 · function

```
bool UActorComponent::NeedsInitialization() const
```

Возвращает результат HasAnyFlags с аргументами RF_NeedInitialization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3417–3420

```
3419 Возвращает HasAnyFlags(RF_NeedInitialization)
```

<a id="sym-1319976"></a>

## UActorComponent::CanBeHLODRelevant

Source/Runtime/Engine/Private/Components/ActorComponent.cpp, строка 3426 · function

```
bool UActorComponent::CanBeHLODRelevant(const UActorComponent * ActorComponent)
```

AST с фрагментами · строки 3426–3455

```
3428 Если (!IsValid(ActorComponent))
3430   Возвращает false
3433 Если (ActorComponent->HasAnyFlags(RF_Transient) #if WITH_EDITOR && !(ActorComponent->GetOwner() && ActorComponent->GetOwner()->IsInLevelInstance()) // Treat components in LI as HLOD relevant for the sake of visualisation modes #endif )
3439   Возвращает false
3442 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3443   Если (ActorComponent->IsEditorOnly())
3445     Возвращает false
3448   Если (ActorComponent->IsVisualizationComponent())
3450     Возвращает false
3454 Возвращает true
```

<a id="sym-1319977"></a>

## FActorPrimitiveComponentInterface::IsRenderStateCreated

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 8 · function

```
bool FActorPrimitiveComponentInterface::IsRenderStateCreated() const
```

AST · строки 8–11

```
10 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->IsRenderStateCreated()
```

<a id="sym-1319978"></a>

## FActorPrimitiveComponentInterface::IsRenderStateDirty

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 13 · function

```
bool FActorPrimitiveComponentInterface::IsRenderStateDirty() const
```

AST · строки 13–16

```
15 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->IsRenderStateDirty()
```

<a id="sym-1319979"></a>

## FActorPrimitiveComponentInterface::ShouldCreateRenderState

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 18 · function

```
bool FActorPrimitiveComponentInterface::ShouldCreateRenderState() const
```

AST · строки 18–21

```
20 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->ShouldCreateRenderState()
```

<a id="sym-1319980"></a>

## FActorPrimitiveComponentInterface::IsRegistered

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 23 · function

```
bool FActorPrimitiveComponentInterface::IsRegistered() const
```

AST · строки 23–26

```
25 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->IsRegistered()
```

<a id="sym-1319981"></a>

## FActorPrimitiveComponentInterface::IsUnreachable

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 28 · function

```
bool FActorPrimitiveComponentInterface::IsUnreachable() const
```

AST · строки 28–31

```
30 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->IsUnreachable()
```

<a id="sym-1319982"></a>

## FActorPrimitiveComponentInterface::IsStaticMobility

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 33 · function

```
bool FActorPrimitiveComponentInterface::IsStaticMobility() const
```

AST · строки 33–36

```
35 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetMobility() == EComponentMobility::Static
```

<a id="sym-1319983"></a>

## FActorPrimitiveComponentInterface::IsMipStreamingForced

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 38 · function

```
bool FActorPrimitiveComponentInterface::IsMipStreamingForced() const
```

AST · строки 38–41

```
40 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->IsMipStreamingForced()
```

<a id="sym-1319984"></a>

## FActorPrimitiveComponentInterface::GetWorld

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 43 · function

```
UWorld * FActorPrimitiveComponentInterface::GetWorld() const
```

AST · строки 43–46

```
45 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetWorld()
```

<a id="sym-1319985"></a>

## FActorPrimitiveComponentInterface::GetScene

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 48 · function

```
FSceneInterface * FActorPrimitiveComponentInterface::GetScene() const
```

AST · строки 48–51

```
50 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetScene()
```

<a id="sym-1319986"></a>

## FActorPrimitiveComponentInterface::GetSceneProxy

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 53 · function

```
FPrimitiveSceneProxy * FActorPrimitiveComponentInterface::GetSceneProxy() const
```

AST · строки 53–56

```
55 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetSceneProxy()
```

<a id="sym-1319987"></a>

## FActorPrimitiveComponentInterface::GetUsedMaterials

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 58 · function

```
void FActorPrimitiveComponentInterface::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 58–61

```
60 Вызывает UPrimitiveComponent::GetPrimitiveComponent(this)->GetUsedMaterials(OutMaterials, bGetDebugMaterials)
```

<a id="sym-1319988"></a>

## FActorPrimitiveComponentInterface::MarkRenderStateDirty

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 63 · function

```
void FActorPrimitiveComponentInterface::MarkRenderStateDirty()
```

AST · строки 63–66

```
65 Вызывает UPrimitiveComponent::GetPrimitiveComponent(this)->MarkRenderStateDirty()
```

<a id="sym-1319989"></a>

## FActorPrimitiveComponentInterface::OnRenderAssetFirstLodChange

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 68 · function

```
void FActorPrimitiveComponentInterface::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

AST · строки 68–71

```
70 Вызывает UPrimitiveComponent::GetPrimitiveComponent(this)->OnRenderAssetFirstLodChange(RenderAsset, FirstLodIndex)
```

<a id="sym-1319990"></a>

## FActorPrimitiveComponentInterface::DestroyRenderState

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 73 · function

```
void FActorPrimitiveComponentInterface::DestroyRenderState()
```

AST · строки 73–76

```
75 Вызывает UPrimitiveComponent::GetPrimitiveComponent(this)->DestroyRenderState_Concurrent()
```

<a id="sym-1319991"></a>

## FActorPrimitiveComponentInterface::CreateRenderState

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 78 · function

```
void FActorPrimitiveComponentInterface::CreateRenderState(FRegisterComponentContext * Context)
```

AST · строки 78–81

```
80 Вызывает UPrimitiveComponent::GetPrimitiveComponent(this)->CreateRenderState_Concurrent(Context)
```

<a id="sym-1319992"></a>

## FActorPrimitiveComponentInterface::GetName

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 83 · function

```
FString FActorPrimitiveComponentInterface::GetName() const
```

AST · строки 83–86

```
85 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetName()
```

<a id="sym-1319993"></a>

## FActorPrimitiveComponentInterface::GetFullName

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 88 · function

```
FString FActorPrimitiveComponentInterface::GetFullName() const
```

AST · строки 88–91

```
90 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetFullName()
```

<a id="sym-1319994"></a>

## FActorPrimitiveComponentInterface::GetTransform

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 93 · function

```
FTransform FActorPrimitiveComponentInterface::GetTransform() const
```

AST · строки 93–96

```
95 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetComponentTransform()
```

<a id="sym-1319995"></a>

## FActorPrimitiveComponentInterface::GetBounds

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 98 · function

```
const FBoxSphereBounds & FActorPrimitiveComponentInterface::GetBounds() const
```

Границы Ctags · строки 98–101

```
100 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->Bounds
```

<a id="sym-1319996"></a>

## FActorPrimitiveComponentInterface::GetLastRenderTimeOnScreen

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 103 · function

```
float FActorPrimitiveComponentInterface::GetLastRenderTimeOnScreen() const
```

AST · строки 103–106

```
105 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetLastRenderTimeOnScreen()
```

<a id="sym-1319997"></a>

## FActorPrimitiveComponentInterface::GetPrimitiveStats

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 108 · function

```
void FActorPrimitiveComponentInterface::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

AST · строки 108–111

```
110 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetPrimitiveStats(PrimitiveStats)
```

<a id="sym-1319998"></a>

## FActorPrimitiveComponentInterface::GetUObject

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 113 · function

```
UObject * FActorPrimitiveComponentInterface::GetUObject()
```

Возвращает результат UPrimitiveComponent::GetPrimitiveComponent с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)
```

<a id="sym-1319999"></a>

## FActorPrimitiveComponentInterface::GetUObject

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 118 · function

```
const UObject * FActorPrimitiveComponentInterface::GetUObject() const
```

Возвращает результат UPrimitiveComponent::GetPrimitiveComponent с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)
```

<a id="sym-1320000"></a>

## FActorPrimitiveComponentInterface::GetOwner

Source/Runtime/Engine/Private/Components/ActorPrimitiveComponentInterface.cpp, строка 123 · function

```
UObject * FActorPrimitiveComponentInterface::GetOwner() const
```

AST · строки 123–126

```
125 Возвращает UPrimitiveComponent::GetPrimitiveComponent(this)->GetOwner()
```

