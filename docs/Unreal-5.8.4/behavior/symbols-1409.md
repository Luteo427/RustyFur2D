# Записи 1408001–1409000

[По модулям](README.md) · [Предыдущий том](symbols-1408.md) · [Следующий том](symbols-1410.md)

<a id="sym-1408001"></a>

## Chaos::FPBDCollisionConstraints::ApplyMidPhaseModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 128 · function

```
void Chaos::FPBDCollisionConstraints::ApplyMidPhaseModifier(const TArray<ISimCallbackObject * > & MidPhaseModifiers,FReal Dt)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1408002"></a>

## Chaos::FPBDCollisionConstraints::ApplyCCDModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 133 · prototype

```
void Chaos::FPBDCollisionConstraints::ApplyCCDModifier(const TArray<ISimCallbackObject * > & CCDModifiers,FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397504)

Комментарий исходника

```
Apply modifiers to CCD results
```

<a id="sym-1408003"></a>

## Chaos::FPBDCollisionConstraints::ApplyCollisionModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 141 · prototype

```
void Chaos::FPBDCollisionConstraints::ApplyCollisionModifier(const TArray<ISimCallbackObject * > & CollisionModifiers,FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397505)

Комментарий исходника

```
Apply modifiers to the constraints and specify which constraints should be disabled.
You would probably call this in the PostComputeCallback. Prefer this to calling RemoveConstraints in a loop,
so you don't have to worry about constraint iterator/indices changing.
```

<a id="sym-1408004"></a>

## Chaos::FPBDCollisionConstraints::RemoveConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 147 · prototype

```
void Chaos::FPBDCollisionConstraints::RemoveConstraints(const TSet<FGeometryParticleHandle * > & ParticleHandle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397507)

Комментарий исходника

```
Remove the constraints associated with the ParticleHandle.
```

<a id="sym-1408005"></a>

## Chaos::FPBDCollisionConstraints::DisconnectConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 153 · prototype

```
void Chaos::FPBDCollisionConstraints::DisconnectConstraints(const TSet<FGeometryParticleHandle * > & ParticleHandles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397506)

Комментарий исходника

```
Does nothing for transient constraints such as collision constraints.
Use RemoveConstraints for removing collision constraints.
```

<a id="sym-1408006"></a>

## Chaos::FPBDCollisionConstraints::DisableConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 158 · function

```
void Chaos::FPBDCollisionConstraints::DisableConstraints(const TSet<FGeometryParticleHandle * > & ParticleHandle)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1408007"></a>

## Chaos::FPBDCollisionConstraints::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 163 · function

```
int32 Chaos::FPBDCollisionConstraints::GetNumConstraints() const
```

Возвращает результат NumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает NumConstraints()
```

<a id="sym-1408008"></a>

## Chaos::FPBDCollisionConstraints::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 164 · function

```
void Chaos::FPBDCollisionConstraints::ResetConstraints()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает Reset()
```

<a id="sym-1408009"></a>

## Chaos::FPBDCollisionConstraints::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 165 · prototype

```
void Chaos::FPBDCollisionConstraints::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397508)

<a id="sym-1408010"></a>

## Chaos::FPBDCollisionConstraints::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 166 · function

```
void Chaos::FPBDCollisionConstraints::PrepareTick()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1408011"></a>

## Chaos::FPBDCollisionConstraints::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 167 · function

```
void Chaos::FPBDCollisionConstraints::UnprepareTick()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1408012"></a>

## Chaos::FPBDCollisionConstraints::CreateSceneSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 169 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FPBDCollisionConstraints::CreateSceneSolver(const int32 Priority)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397490)

<a id="sym-1408013"></a>

## Chaos::FPBDCollisionConstraints::CreateGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 171 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FPBDCollisionConstraints::CreateGroupSolver(const int32 Priority)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397491)

<a id="sym-1408014"></a>

## Chaos::FPBDCollisionConstraints::GetSolverType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 174 · function

```
Private::ECollisionSolverType Chaos::FPBDCollisionConstraints::GetSolverType() const
```

AST · строки 174–177

```
176 Возвращает CollisionSolverType
```

<a id="sym-1408015"></a>

## Chaos::FPBDCollisionConstraints::SetSolverType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 180 · function

```
void Chaos::FPBDCollisionConstraints::SetSolverType(const Private::ECollisionSolverType InSolverType)
```

Выполняет присваивание CollisionSolverType из InSolverType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в CollisionSolverType значение InSolverType
```

<a id="sym-1408016"></a>

## Chaos::FPBDCollisionConstraints::SetCanDisableContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 189 · function

```
void Chaos::FPBDCollisionConstraints::SetCanDisableContacts(bool bInCanDisableContacts)
```

Выполняет присваивание bCanDisableContacts из bInCanDisableContacts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в bCanDisableContacts значение bInCanDisableContacts
```

<a id="sym-1408017"></a>

## Chaos::FPBDCollisionConstraints::GetCanDisableContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 194 · function

```
bool Chaos::FPBDCollisionConstraints::GetCanDisableContacts() const
```

AST · строки 194–197

```
196 Возвращает bCanDisableContacts
```

<a id="sym-1408018"></a>

## Chaos::FPBDCollisionConstraints::SetRestitutionThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 199 · function

```
void Chaos::FPBDCollisionConstraints::SetRestitutionThreshold(FReal InRestitutionThreshold)
```

Выполняет присваивание RestitutionThreshold из InRestitutionThreshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в RestitutionThreshold значение InRestitutionThreshold
```

<a id="sym-1408019"></a>

## Chaos::FPBDCollisionConstraints::GetRestitutionThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 204 · function

```
FReal Chaos::FPBDCollisionConstraints::GetRestitutionThreshold() const
```

AST · строки 204–207

```
206 Возвращает RestitutionThreshold
```

<a id="sym-1408020"></a>

## Chaos::FPBDCollisionConstraints::SetCollisionsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 209 · function

```
void Chaos::FPBDCollisionConstraints::SetCollisionsEnabled(bool bInEnableCollisions)
```

Выполняет присваивание bEnableCollisions из bInEnableCollisions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в bEnableCollisions значение bInEnableCollisions
```

<a id="sym-1408021"></a>

## Chaos::FPBDCollisionConstraints::GetCollisionsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 214 · function

```
bool Chaos::FPBDCollisionConstraints::GetCollisionsEnabled() const
```

AST · строки 214–217

```
216 Возвращает bEnableCollisions
```

<a id="sym-1408022"></a>

## Chaos::FPBDCollisionConstraints::SetRestitutionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 219 · function

```
void Chaos::FPBDCollisionConstraints::SetRestitutionEnabled(bool bInEnableRestitution)
```

Выполняет присваивание bEnableRestitution из bInEnableRestitution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в bEnableRestitution значение bInEnableRestitution
```

<a id="sym-1408023"></a>

## Chaos::FPBDCollisionConstraints::GetRestitutionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 224 · function

```
bool Chaos::FPBDCollisionConstraints::GetRestitutionEnabled() const
```

AST · строки 224–227

```
226 Возвращает bEnableRestitution
```

<a id="sym-1408024"></a>

## Chaos::FPBDCollisionConstraints::SetGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 229 · function

```
void Chaos::FPBDCollisionConstraints::SetGravity(const FVec3 & InGravity)
```

AST · строки 229–233

```
231 Записывает в GravityDirection значение InGravity
232 Записывает в GravitySize значение GravityDirection.SafeNormalize()
```

<a id="sym-1408025"></a>

## Chaos::FPBDCollisionConstraints::GetGravityDirection

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 235 · function

```
FVec3 Chaos::FPBDCollisionConstraints::GetGravityDirection() const
```

AST · строки 235–238

```
237 Возвращает GravityDirection
```

<a id="sym-1408026"></a>

## Chaos::FPBDCollisionConstraints::GetGravitySize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 240 · function

```
FReal Chaos::FPBDCollisionConstraints::GetGravitySize() const
```

AST · строки 240–243

```
242 Возвращает GravitySize
```

<a id="sym-1408027"></a>

## Chaos::FPBDCollisionConstraints::SetMaxPushOutVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 245 · function

```
void Chaos::FPBDCollisionConstraints::SetMaxPushOutVelocity(const FReal InMaxPushOutVelocity)
```

AST · строки 245–248

```
247 Записывает в SolverSettings.MaxPushOutVelocity значение FMath::Max(InMaxPushOutVelocity, FReal(0))
```

<a id="sym-1408028"></a>

## Chaos::FPBDCollisionConstraints::SetDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 250 · function

```
void Chaos::FPBDCollisionConstraints::SetDepenetrationVelocity(const FRealSingle InVel)
```

AST · строки 250–265

```
255 Объявляет — constexpr float MaxDepenetrationVelocity = 1e10f;
257 Если (InVel >= 0.0f)
259   Записывает в SolverSettings.DepenetrationVelocity значение FMath::Min(InVel, MaxDepenetrationVelocity)
261 Иначе
263   Записывает в SolverSettings.DepenetrationVelocity значение MaxDepenetrationVelocity
```

<a id="sym-1408029"></a>

## Chaos::FPBDCollisionConstraints::SetPositionFrictionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 267 · function

```
void Chaos::FPBDCollisionConstraints::SetPositionFrictionIterations(const int32 InNumIterations)
```

Выполняет присваивание SolverSettings.NumPositionFrictionIterations из InNumIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–270

```
269 Записывает в SolverSettings.NumPositionFrictionIterations значение InNumIterations
```

<a id="sym-1408030"></a>

## Chaos::FPBDCollisionConstraints::SetVelocityFrictionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 272 · function

```
void Chaos::FPBDCollisionConstraints::SetVelocityFrictionIterations(const int32 InNumIterations)
```

Выполняет присваивание SolverSettings.NumVelocityFrictionIterations из InNumIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–275

```
274 Записывает в SolverSettings.NumVelocityFrictionIterations значение InNumIterations
```

<a id="sym-1408031"></a>

## Chaos::FPBDCollisionConstraints::SetPositionShockPropagationIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 277 · function

```
void Chaos::FPBDCollisionConstraints::SetPositionShockPropagationIterations(const int32 InNumIterations)
```

Выполняет присваивание SolverSettings.NumPositionShockPropagationIterations из InNumIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в SolverSettings.NumPositionShockPropagationIterations значение InNumIterations
```

<a id="sym-1408032"></a>

## Chaos::FPBDCollisionConstraints::SetVelocityShockPropagationIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 282 · function

```
void Chaos::FPBDCollisionConstraints::SetVelocityShockPropagationIterations(const int32 InNumIterations)
```

Выполняет присваивание SolverSettings.NumVelocityShockPropagationIterations из InNumIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в SolverSettings.NumVelocityShockPropagationIterations значение InNumIterations
```

<a id="sym-1408033"></a>

## Chaos::FPBDCollisionConstraints::SetUseSplitImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 287 · function

```
UE_INTERNAL void Chaos::FPBDCollisionConstraints::SetUseSplitImpulse(bool bInUseSplitImpulse)
```

Выполняет присваивание SolverSettings.bUseSplitImpulse из bInUseSplitImpulse. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в SolverSettings.bUseSplitImpulse значение bInUseSplitImpulse
```

<a id="sym-1408034"></a>

## Chaos::FPBDCollisionConstraints::IsShockPropagationEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 292 · function

```
bool Chaos::FPBDCollisionConstraints::IsShockPropagationEnabled() const
```

AST · строки 292–295

```
294 Возвращает (SolverSettings.NumPositionShockPropagationIterations > 0) || (SolverSettings.NumVelocityShockPropagationIterations > 0)
```

<a id="sym-1408035"></a>

## Chaos::FPBDCollisionConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 297 · function

```
int32 Chaos::FPBDCollisionConstraints::NumConstraints() const
```

AST · строки 297–300

```
299 Возвращает GetConstraints().Num()
```

<a id="sym-1408036"></a>

## Chaos::FPBDCollisionConstraints::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 302 · function

```
TArrayView<FPBDCollisionConstraint * const> Chaos::FPBDCollisionConstraints::GetConstraints() const
```

Возвращает результат ConstraintAllocator.GetConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает ConstraintAllocator.GetConstraints()
```

<a id="sym-1408037"></a>

## Chaos::FPBDCollisionConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 307 · prototype

```
FHandles Chaos::FPBDCollisionConstraints::GetConstraintHandles() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397495)

<a id="sym-1408038"></a>

## Chaos::FPBDCollisionConstraints::GetConstConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 308 · prototype

```
FConstHandles Chaos::FPBDCollisionConstraints::GetConstConstraintHandles() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397496)

<a id="sym-1408039"></a>

## Chaos::FPBDCollisionConstraints::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 310 · prototype

```
const FPBDCollisionConstraint & Chaos::FPBDCollisionConstraints::GetConstraint(int32 Index) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397512)

<a id="sym-1408040"></a>

## Chaos::FPBDCollisionConstraints::GetConstConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 311 · prototype

```
const FPBDCollisionConstraint & Chaos::FPBDCollisionConstraints::GetConstConstraint(int32 Index) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397513)

<a id="sym-1408041"></a>

## Chaos::FPBDCollisionConstraints::GetConstraintAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 313 · function

```
Private::FCollisionConstraintAllocator & Chaos::FPBDCollisionConstraints::GetConstraintAllocator()
```

Границы Ctags · строки 313–313

```
313 Возвращает ConstraintAllocator
```

<a id="sym-1408042"></a>

## Chaos::FPBDCollisionConstraints::UpdateConstraintMaterialProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 315 · prototype

```
void Chaos::FPBDCollisionConstraints::UpdateConstraintMaterialProperties(FPBDCollisionConstraint & Contact)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397498)

<a id="sym-1408043"></a>

## Chaos::FPBDCollisionConstraints::GetSolverSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 317 · function

```
const FPBDCollisionSolverSettings & Chaos::FPBDCollisionConstraints::GetSolverSettings() const
```

Границы Ctags · строки 317–317

```
317 Возвращает SolverSettings
```

<a id="sym-1408044"></a>

## Chaos::FPBDCollisionConstraints::SetSolverSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 319 · function

```
void Chaos::FPBDCollisionConstraints::SetSolverSettings(const FPBDCollisionSolverSettings & InSettings)
```

Выполняет присваивание SolverSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–322

```
321 Записывает в SolverSettings значение InSettings
```

<a id="sym-1408045"></a>

## Chaos::FPBDCollisionConstraints::GetDetectorSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 324 · function

```
const FCollisionDetectorSettings & Chaos::FPBDCollisionConstraints::GetDetectorSettings() const
```

Границы Ctags · строки 324–324

```
324 Возвращает DetectorSettings
```

<a id="sym-1408046"></a>

## Chaos::FPBDCollisionConstraints::SetDetectorSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 326 · function

```
void Chaos::FPBDCollisionConstraints::SetDetectorSettings(const FCollisionDetectorSettings & InSettings)
```

Выполняет присваивание DetectorSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в DetectorSettings значение InSettings
```

<a id="sym-1408047"></a>

## Chaos::FPBDCollisionConstraints::SetCullDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 331 · function

```
void Chaos::FPBDCollisionConstraints::SetCullDistance(const FReal InCullDistance)
```

Выполняет присваивание DetectorSettings.BoundsExpansion из InCullDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в DetectorSettings.BoundsExpansion значение InCullDistance
```

<a id="sym-1408048"></a>

## Chaos::FPBDCollisionConstraints::SetVelocityBoundsExpansion

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 336 · function

```
void Chaos::FPBDCollisionConstraints::SetVelocityBoundsExpansion(const FReal BoundsVelocityMultiplier,const FReal MaxVelocityBoundsExpansion)
```

AST · строки 336–340

```
338 Записывает в DetectorSettings.BoundsVelocityInflation значение BoundsVelocityMultiplier
339 Записывает в DetectorSettings.MaxVelocityBoundsExpansion значение MaxVelocityBoundsExpansion
```

<a id="sym-1408049"></a>

## Chaos::FPBDCollisionConstraints::SetVelocityBoundsExpansionMACD

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 342 · function

```
void Chaos::FPBDCollisionConstraints::SetVelocityBoundsExpansionMACD(const FReal BoundsVelocityMultiplier,const FReal MaxVelocityBoundsExpansion)
```

AST · строки 342–346

```
344 Записывает в DetectorSettings.BoundsVelocityInflationMACD значение BoundsVelocityMultiplier
345 Записывает в DetectorSettings.MaxVelocityBoundsExpansionMACD значение MaxVelocityBoundsExpansion
```

<a id="sym-1408050"></a>

## Chaos::FPBDCollisionConstraints::SetAllowManifolds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 348 · function

```
void Chaos::FPBDCollisionConstraints::SetAllowManifolds(const bool bAllowManifolds)
```

Выполняет присваивание DetectorSettings.bAllowManifolds из bAllowManifolds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 348–351

```
350 Записывает в DetectorSettings.bAllowManifolds значение bAllowManifolds
```

<a id="sym-1408051"></a>

## Chaos::FPBDCollisionConstraints::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 354 · prototype

```
FPBDCollisionConstraint & Chaos::FPBDCollisionConstraints::GetConstraint(int32 Index)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397514)

<a id="sym-1408052"></a>

## Chaos::FPBDCollisionConstraints::PruneEdgeCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 357 · prototype

```
void Chaos::FPBDCollisionConstraints::PruneEdgeCollisions()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397515)

Комментарий исходника

```
Call PruneParticleEdgeCollisions on all particles with ECollisionConstraintFlags::CCF_SmoothEdgeCollisions set in CollisionFlags
```

<a id="sym-1408053"></a>

## Chaos::FPBDCollisionConstraintHandle::ConcreteContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 402 · function

```
const FPBDCollisionConstraints * Chaos::FPBDCollisionConstraintHandle::ConcreteContainer() const
```

AST · строки 402–405

```
404 Возвращает static_cast<FPBDCollisionConstraints*>(ConstraintContainer)
```

<a id="sym-1408054"></a>

## Chaos::FPBDCollisionConstraintHandle::ConcreteContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 407 · function

```
FPBDCollisionConstraints * Chaos::FPBDCollisionConstraintHandle::ConcreteContainer()
```

AST · строки 407–410

```
409 Возвращает static_cast<FPBDCollisionConstraints*>(ConstraintContainer)
```

<a id="sym-1408055"></a>

## Chaos::FPBDCollisionConstraintHandle::GetContact

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 412 · function

```
const FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetContact() const
```

Границы Ctags · строки 412–415

```
414 Возвращает *GetConstraint()
```

<a id="sym-1408056"></a>

## Chaos::FPBDCollisionConstraintHandle::GetContact

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 417 · function

```
FPBDCollisionConstraint & Chaos::FPBDCollisionConstraintHandle::GetContact()
```

Границы Ctags · строки 417–420

```
419 Возвращает *GetConstraint()
```

<a id="sym-1408057"></a>

## Chaos::FPBDCollisionConstraintHandle::GetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 422 · function

```
bool Chaos::FPBDCollisionConstraintHandle::GetCCDEnabled() const
```

AST · строки 422–425

```
424 Возвращает GetContact().GetCCDEnabled()
```

<a id="sym-1408058"></a>

## Chaos::FPBDCollisionConstraintHandle::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 427 · function

```
void Chaos::FPBDCollisionConstraintHandle::SetEnabled(bool InEnabled)
```

AST · строки 427–430

```
429 Вызывает GetContact().SetDisabled(!InEnabled)
```

<a id="sym-1408059"></a>

## Chaos::FPBDCollisionConstraintHandle::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 432 · function

```
bool Chaos::FPBDCollisionConstraintHandle::IsEnabled() const
```

AST · строки 432–435

```
434 Возвращает !GetContact().GetDisabled()
```

<a id="sym-1408060"></a>

## Chaos::FPBDCollisionConstraintHandle::IsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 437 · function

```
bool Chaos::FPBDCollisionConstraintHandle::IsProbe() const
```

AST · строки 437–440

```
439 Возвращает GetContact().GetIsProbe()
```

<a id="sym-1408061"></a>

## Chaos::FPBDCollisionConstraintHandle::GetAccumulatedImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 442 · function

```
FVec3 Chaos::FPBDCollisionConstraintHandle::GetAccumulatedImpulse() const
```

AST · строки 442–445

```
444 Возвращает GetContact().AccumulatedImpulse
```

<a id="sym-1408062"></a>

## Chaos::FPBDCollisionConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraints.h, строка 447 · function

```
FParticlePair Chaos::FPBDCollisionConstraintHandle::GetConstrainedParticles() const
```

AST · строки 447–450

```
449 Возвращает { GetContact().GetParticle0(), GetContact().GetParticle1() }
```

<a id="sym-1408063"></a>

## Chaos::ComputeHashTable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraintsUtil.h, строка 10 · prototype

```
void Chaos::ComputeHashTable(const TArray<Chaos::FPBDCollisionConstraint> & ConstraintsArray,const FBox & BoundingBox,TMultiMap<int32,int32> & HashTableMap,const Chaos::FReal SpatialHashRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408064"></a>

## Chaos::ComputeHashTable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraintsUtil.h, строка 13 · prototype

```
void Chaos::ComputeHashTable(const TArray<FCollidingData> & CollisionsArray,const FBox & BoundingBox,TMultiMap<int32,int32> & HashTableMap,const Chaos::FReal SpatialHashRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408065"></a>

## Chaos::ComputeHashTable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraintsUtil.h, строка 16 · prototype

```
void Chaos::ComputeHashTable(const TArray<FCollidingDataExt> & CollisionsArray,const FBox & BoundingBox,TMultiMap<int32,int32> & HashTableMap,const Chaos::FReal SpatialHashRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408066"></a>

## Chaos::ComputeHashTable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraintsUtil.h, строка 19 · prototype

```
void Chaos::ComputeHashTable(const TArray<FVector> & ParticleArray,const FBox & BoundingBox,TMultiMap<int32,int32> & HashTableMap,const float SpatialHashRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408067"></a>

## Chaos::ComputeHashTable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraintsUtil.h, строка 22 · prototype

```
void Chaos::ComputeHashTable(const TArray<FBreakingData> & BreakingsArray,const FBox & BoundingBox,TMultiMap<int32,int32> & HashTableMap,const Chaos::FReal SpatialHashRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408068"></a>

## Chaos::ComputeHashTable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionConstraintsUtil.h, строка 25 · prototype

```
void Chaos::ComputeHashTable(const TArray<FBreakingDataExt> & BreakingsArray,const FBox & BoundingBox,TMultiMap<int32,int32> & HashTableMap,const Chaos::FReal SpatialHashRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408069"></a>

## Chaos::FPBDCollisionSphereConstraints::FPBDCollisionSphereConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSphereConstraints.h, строка 21 · function

```
Chaos::FPBDCollisionSphereConstraints::FPBDCollisionSphereConstraints(const FPBDParticles & InParticles,const TSet<TVec2<int32>> & DisabledCollisionElements,const FReal Dt,const FReal Height=(FReal)0.)
```

AST · строки 21–45

```
22 Инициализирует — : MH(Height)
24 Цикл — for (int32 i = 0; i < (int32)InParticles.Size(); ++i)
26   Вызывает MObjects.Add(Chaos::FImplicitObjectPtr(new FSphere(InParticles.P(i), Height)))
28 Объявляет — TBoundingVolumeHierarchy<TArray<Chaos::FImplicitObjectPtr>, TArray<int32>> Hierarchy(MObjects);
29 Объявляет — FCriticalSection CriticalSection;
30 Вызывает PhysicsParallelFor(InParticles.Size(), [&](int32 Index) { TArray<int32> PotentialIntersections = Hierarchy.FindAllIntersections(InParticles.P(Index)); for (int32 i = 0; i < PotentialIntersections.Num(); ++i) { int32 Index2 = PotentialIntersections[i]; if (Index == Index2 || DisabledCollisionElements.Contains(TVector<int32, 2>(Index, Index2))) continue; if ((InParticles.P(Index2) - InParticles.P(Index)).Size() < Height) { CriticalSection.Lock(); MConstraints.FindOrAdd(Index).Add(Index2); CriticalSection.Unlock(); } } })
```

<a id="sym-1408070"></a>

## Chaos::FPBDCollisionSphereConstraints::FPBDCollisionSphereConstraints::__anon6de394d40102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSphereConstraints.h, строка 30 · function

```
Chaos::FPBDCollisionSphereConstraints::FPBDCollisionSphereConstraints::__anon6de394d40102(int32 Index)
```

Лямбда AST · строки 30–44

```
30 Захват лямбды — [&]
31 Объявляет — TArray<int32> PotentialIntersections = Hierarchy.FindAllIntersections(InParticles.P(Index));
32 Цикл — for (int32 i = 0; i < PotentialIntersections.Num(); ++i)
34   Объявляет — int32 Index2 = PotentialIntersections[i];
35   Если (Index == Index2 || DisabledCollisionElements.Contains(TVector<int32, 2>(Index, Index2)))
36     Переходит к следующей итерации — continue;
37   Если ((InParticles.P(Index2) - InParticles.P(Index)).Size() < Height)
39     Вызывает CriticalSection.Lock()
40     Вызывает MConstraints.FindOrAdd(Index).Add(Index2)
41     Вызывает CriticalSection.Unlock()
```

<a id="sym-1408071"></a>

## Chaos::FPBDCollisionSphereConstraints::~FPBDCollisionSphereConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSphereConstraints.h, строка 46 · prototype

```
Chaos::FPBDCollisionSphereConstraints::~FPBDCollisionSphereConstraints()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408072"></a>

## Chaos::FPBDCollisionSphereConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSphereConstraints.h, строка 48 · function

```
void Chaos::FPBDCollisionSphereConstraints::Apply(FPBDParticles & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 48–61

```
50 Если (InParticles.InvM(Index) == 0 || !MConstraints.Contains(Index))
51   Завершает вызов без значения
52 Цикл — for (int32 i = 0; i < MConstraints[Index].Num(); ++i)
54   Объявляет — FVec3 Normal;
55   Объявляет — FReal Phi = MObjects[MConstraints[Index][i]]->PhiWithNormal(InParticles.P(Index), Normal);
56   Если (Phi < 0)
58     Обновляет InParticles.P(Index) операцией += с -Phi * Normal
```

<a id="sym-1408073"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 20 · function

```
bool Chaos::Softs::FPBDCollisionSpringConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат GetUseSelfCollisions с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetUseSelfCollisions(PropertyCollection, false)
```

<a id="sym-1408074"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::FPBDCollisionSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 25 · function

```
Chaos::Softs::FPBDCollisionSpringConstraints::FPBDCollisionSpringConstraints(const int32 InOffset,const int32 InNumParticles,const FTriangleMesh & InTriangleMesh,const TArray<FSolverVec3> * InRestPositions,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 25–59

```
33 Инициализирует — : Base( InOffset, InNumParticles, InTriangleMesh, InRestPositions, GenerateDisabledCollisionElements(InTriangleMesh, PropertyCollection), WeightMaps.FindRef(GetSelfCollisionKinematicColliderFrictionString(PropertyCollection, SelfCollisionKinematicColliderFrictionName.ToString())), WeightMaps.FindRef(GetSelfCollisionThicknessString(PropertyCollection, SelfCollisionThicknessName.ToString())), FaceIntMaps.FindRef(GetSelfCollisionLayersString(PropertyCollection, SelfCollisionLayersName.ToString())), FSolverVec2::Max(FSolverVec2(GetWeightedFloatSelfCollisionThickness(PropertyCollection, Base::BackCompatThickness)), FSolverVec2(0.f)), (FSolverReal)FMath::Clamp(GetSelfCollisionStiffness(PropertyCollection, Base::BackCompatStiffness), 0.f, 1.f), FMath::Clamp((FSolverReal)GetSelfCollisionFriction(PropertyCollection, Base::BackCompatFrictionCoefficient), MinFrictionCoefficient, MaxFrictionCoefficient), GetSelfCollideAgainstKinematicCollidersOnly(PropertyCollection, false), (FSolverReal)FMath::Max(GetSelfCollisionKinematicColliderThickness(PropertyCollection, Base::DefaultKinematicColliderThickness), 0.f), (FSolverReal)FMath::Clamp((FSolverReal)GetSelfCollisionKinematicColliderStiffness(PropertyCollection, Base::DefaultKinematicColliderStiffness), 0.f, 1.f), FSolverVec2(GetWeightedFloatSelfCollisionKinematicColliderFriction(PropertyCollection, Base::DefaultKinematicColliderFrictionCoefficient)).ClampAxes(MinFrictionCoefficient, MaxFrictionCoefficient), (FSolverReal)GetSelfCollisionProximityStiffness(PropertyCollection, Base::DefaultProximityStiffness)) , SelfCollisionThicknessIndex(PropertyCollection) , SelfCollisionStiffnessIndex(PropertyCollection) , SelfCollisionFrictionIndex(PropertyCollection) , SelfCollisionProximityStiffnessIndex(PropertyCollection) , SelfCollisionLayersIndex(PropertyCollection) , SelfCollideAgainstKinematicCollidersOnlyIndex(PropertyCollection) , SelfCollisionKinematicColliderThicknessIndex(PropertyCollection) , SelfCollisionKinematicColliderStiffnessIndex(PropertyCollection) , SelfCollisionKinematicColliderFrictionIndex(PropertyCollection)
59 Пустое тело функции.
```

<a id="sym-1408075"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::FPBDCollisionSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 62 · function

```
Chaos::Softs::FPBDCollisionSpringConstraints::FPBDCollisionSpringConstraints(const int32 InOffset,const int32 InNumParticles,const FTriangleMesh & InTriangleMesh,const TArray<FSolverVec3> * InRestPositions,TSet<TVec2<int32>> && InDisabledCollisionElements,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 62–78

```
69 Инициализирует — : FPBDCollisionSpringConstraints( InOffset, InNumParticles, InTriangleMesh, InRestPositions, TMap<FString, TConstArrayView<FRealSingle>>(), TMap<FString, TConstArrayView<int32>>(), PropertyCollection )
78 Пустое тело функции.
```

<a id="sym-1408076"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::FPBDCollisionSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 80 · function

```
Chaos::Softs::FPBDCollisionSpringConstraints::FPBDCollisionSpringConstraints(const int32 InOffset,const int32 InNumParticles,const FTriangleMesh & InTriangleMesh,const TArray<FSolverVec3> * InRestPositions,TSet<TVec2<int32>> && InDisabledCollisionElements,const FSolverReal InThickness=Base::BackCompatThickness,const FSolverReal InStiffness=Base::BackCompatStiffness,const FSolverReal InFrictionCoefficient=Base::BackCompatFrictionCoefficient)
```

AST · строки 80–110

```
89 Инициализирует — : Base( InOffset, InNumParticles, InTriangleMesh, InRestPositions, MoveTemp(InDisabledCollisionElements), TConstArrayView<FRealSingle>(), TConstArrayView<FRealSingle>(), TConstArrayView<int32>(), FSolverVec2(InThickness), InStiffness, InFrictionCoefficient) , SelfCollisionThicknessIndex(ForceInit) , SelfCollisionStiffnessIndex(ForceInit) , SelfCollisionFrictionIndex(ForceInit) , SelfCollisionProximityStiffnessIndex(ForceInit) , SelfCollisionLayersIndex(ForceInit) , SelfCollideAgainstKinematicCollidersOnlyIndex(ForceInit) , SelfCollisionKinematicColliderThicknessIndex(ForceInit) , SelfCollisionKinematicColliderStiffnessIndex(ForceInit) , SelfCollisionKinematicColliderFrictionIndex(ForceInit)
110 Пустое тело функции.
```

<a id="sym-1408077"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::~FPBDCollisionSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 112 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::~FPBDCollisionSpringConstraints()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408078"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 116 · function

```
void Chaos::Softs::FPBDCollisionSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps)
```

AST · строки 116–178

```
120 Если (IsSelfCollisionThicknessMutable(PropertyCollection))
122   Объявляет — const FSolverVec2 WeightedValue = FSolverVec2::Max(FSolverVec2(GetWeightedFloatSelfCollisionThickness(PropertyCollection)), FSolverVec2(0.f));
123   Если (IsSelfCollisionThicknessStringDirty(PropertyCollection))
125     Объявляет — const FString& WeightMapName = GetSelfCollisionThicknessString(PropertyCollection);
126     Записывает в ThicknessWeighted значение FPBDFlatWeightMap(WeightedValue, WeightMaps.FindRef(WeightMapName), GetNumParticles())
128   Иначе
130     Вызывает ThicknessWeighted.SetWeightedValue(WeightedValue)
133 Если (IsSelfCollisionStiffnessMutable(PropertyCollection))
135   Записывает в Stiffness значение (FSolverReal)FMath::Clamp(GetSelfCollisionStiffness(PropertyCollection), 0.f, 1.f)
137 Если (IsSelfCollisionFrictionMutable(PropertyCollection))
139   Записывает в FrictionCoefficient значение FMath::Clamp((FSolverReal)GetSelfCollisionFriction(PropertyCollection), MinFrictionCoefficient, MaxFrictionCoefficient)
141 Если (IsSelfCollisionProximityStiffnessMutable(PropertyCollection))
143   Записывает в ProximityStiffness значение GetSelfCollisionProximityStiffness(PropertyCollection)
145 Если (IsSelfCollisionLayersMutable(PropertyCollection))
147   Если (IsSelfCollisionLayersStringDirty(PropertyCollection))
149     Объявляет — const FString& FaceIntMapName = GetSelfCollisionLayersString(PropertyCollection);
150     Вызывает Base::UpdateCollisionLayers(FaceIntMaps.FindRef(FaceIntMapName))
153 Если (IsSelfCollideAgainstKinematicCollidersOnlyMutable(PropertyCollection))
155   Записывает в bOnlyCollideKinematics значение GetSelfCollideAgainstKinematicCollidersOnly(PropertyCollection)
157 Если (IsSelfCollisionKinematicColliderThicknessMutable(PropertyCollection))
159   Вызывает KinematicCollisions.SetColliderThickness(FMath::Max(GetSelfCollisionKinematicColliderThickness(PropertyCollection), 0.f))
161 Если (IsSelfCollisionKinematicColliderStiffnessMutable(PropertyCollection))
163   Вызывает KinematicCollisions.SetStiffness(FMath::Clamp((FSolverReal)GetSelfCollisionKinematicColliderStiffness(PropertyCollection), 0.f, 1.f))
165 Если (IsSelfCollisionKinematicColliderFrictionMutable(PropertyCollection))
167   Объявляет — const FSolverVec2 WeightedValue = FSolverVec2(GetWeightedFloatSelfCollisionKinematicColliderFriction(PropertyCollection)).ClampAxes(MinFrictionCoefficient, MaxFrictionCoefficient);
168   Если (IsSelfCollisionKinematicColliderFrictionStringDirty(PropertyCollection))
170     Объявляет — const FString& WeightMapName = GetSelfCollisionKinematicColliderFrictionString(PropertyCollection);
171     Записывает в KinematicColliderFrictionCoefficient значение FPBDFlatWeightMap(WeightedValue, WeightMaps.FindRef(WeightMapName), GetNumParticles())
173   Иначе
175     Вызывает KinematicColliderFrictionCoefficient.SetWeightedValue(WeightedValue)
```

<a id="sym-1408079"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 181 · function

```
void Chaos::Softs::FPBDCollisionSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 181–184

```
183 Вызывает SetProperties(PropertyCollection, TMap<FString, TConstArrayView<FRealSingle>>(), TMap<FString, TConstArrayView<int32>>())
```

<a id="sym-1408080"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 186 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseSelfCollisions,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408081"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 187 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408082"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 188 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408083"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 189 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionFriction,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408084"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 190 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionLayers,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408085"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::GenerateDisabledCollisionElements

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 197 · function

```
TSet<TVec2<int32>> Chaos::Softs::FPBDCollisionSpringConstraints::GenerateDisabledCollisionElements(const FTriangleMesh & TriangleMesh,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 197–216

```
200 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPBDCollisionSpringConstraints_GenerateDisabledCollisionElements)
201 Объявляет — const int32 DisabledCollisionElementsN = GetSelfCollisionDisableNeighborDistance(PropertyCollection, DefaultSelfCollisionDisableNeighborDistance);
202 Объявляет — TSet<TVec2<int32>> DisabledCollisionElements;
204 Объявляет — const TVec2<int32> Range = TriangleMesh.GetVertexRange();
205 Цикл — for (int32 Index = Range[0]; Index <= Range[1]; ++Index)
207   Объявляет — const TSet<int32> Neighbors = TriangleMesh.GetNRing(Index, DisabledCollisionElementsN);
208   Перебор — for (int32 Element : Neighbors)
210     Вызывает check(Index != Element)
211     Вызывает DisabledCollisionElements.Emplace(TVec2<int32>(Index, Element))
212     Вызывает DisabledCollisionElements.Emplace(TVec2<int32>(Element, Index))
215 Возвращает DisabledCollisionElements
```

<a id="sym-1408086"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 218 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(SelfCollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1408087"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 219 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(SelfCollisionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1408088"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 220 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(SelfCollisionFriction,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1408089"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 222 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollisionProximityStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408090"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 223 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionDisableNeighborDistance,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408091"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 224 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(SelfCollisionLayers,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1408092"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 225 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollideAgainstKinematicCollidersOnly,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408093"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 226 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollisionKinematicColliderThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408094"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 227 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollisionKinematicColliderStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408095"></a>

## Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraints.h, строка 228 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollisionKinematicColliderFriction,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408096"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::FPBDCollisionSpringConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 34 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraintsBase::FPBDCollisionSpringConstraintsBase(const int32 InOffset,const int32 InNumParticles,const FTriangleMesh & InTriangleMesh,const TArray<FSolverVec3> * InReferencePositions,TSet<TVec2<int32>> && InDisabledCollisionElements,const TConstArrayView<FRealSingle> & InThicknessMultipliers,const TConstArrayView<FRealSingle> & InKinematicColliderFrictionMultipliers,const TConstArrayView<int32> & InSelfCollisionLayers,const FSolverVec2 InThickness=FSolverVec2 (BackCompatThickness),const FSolverReal InStiffness=BackCompatStiffness,const FSolverReal InFrictionCoefficient=BackCompatFrictionCoefficient,const bool bInOnlyCollideKinematics=false,const FSolverReal InKinematicColliderThickness=DefaultKinematicColliderThickness,const FSolverReal InKinematicColliderStiffness=DefaultKinematicColliderStiffness,const FSolverVec2 InKinematicColliderFrictionCoefficient=FSolverVec2 (DefaultKinematicColliderFrictionCoefficient),const FSolverReal InProximityStiffness=DefaultProximityStiffness)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397518)

<a id="sym-1408097"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::~FPBDCollisionSpringConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 52 · prototype

```
Chaos::Softs::FPBDCollisionSpringConstraintsBase::~FPBDCollisionSpringConstraintsBase()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408098"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::ResetKinematicCollider

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 54 · function

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::ResetKinematicCollider()
```

Передаёт управление KinematicCollisions.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает KinematicCollisions.Reset()
```

<a id="sym-1408099"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 61 · prototype

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::Init(const SolverParticlesOrRange & Particles,const SpatialAccelerator & Spatial,const TConstArrayView<FPBDTriangleMeshCollisions::FGIAColor> & VertexGIAColors,const TArray<FPBDTriangleMeshCollisions::FGIAColor> & TriangleGIAColors)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397520)

<a id="sym-1408100"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 64 · prototype

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::Init(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const FPBDTriangleMeshCollisions::FTriangleSubMesh & CollidableSubMesh,const SpatialAccelerator & DynamicSpatial,const SpatialAccelerator & KinematicColliderSpatial,const TConstArrayView<FPBDTriangleMeshCollisions::FGIAColor> & VertexGIAColors,const TArray<FPBDTriangleMeshCollisions::FGIAColor> & TriangleGIAColors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408101"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 68 · prototype

```
FSolverVec3 Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetDelta(const SolverParticlesOrRange & InParticles,const int32 i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1408102"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 70 · function

```
const TArray<TVec4<int32>> & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetConstraints() const
```

Границы Ctags · строки 70–73

```
72 Возвращает Constraints
```

<a id="sym-1408103"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetBarys

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 74 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetBarys() const
```

Границы Ctags · строки 74–77

```
76 Возвращает Barys
```

<a id="sym-1408104"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 80 · function

```
FSolverReal Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetThickness() const
```

AST · строки 80–80

```
80 Возвращает (FSolverReal)ThicknessWeighted
```

<a id="sym-1408105"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetMaxThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 82 · function

```
FSolverReal Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetMaxThickness() const
```

AST · строки 82–82

```
82 Возвращает FMath::Max(ThicknessWeighted.GetLow(), ThicknessWeighted.GetHigh())
```

<a id="sym-1408106"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetParticleThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 83 · function

```
FSolverReal Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetParticleThickness(int32 ParticleIndex) const
```

Возвращает результат ThicknessWeighted.GetValue с аргументами ParticleIndex - Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает ThicknessWeighted.GetValue(ParticleIndex - Offset)
```

<a id="sym-1408107"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetThicknessWeighted

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 84 · function

```
const FPBDFlatWeightMap & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetThicknessWeighted() const
```

Границы Ctags · строки 84–84

```
84 Возвращает ThicknessWeighted
```

<a id="sym-1408108"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetGlobalIntersectionAnalysis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 86 · function

```
bool Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetGlobalIntersectionAnalysis() const
```

AST · строки 86–86

```
86 Возвращает bGlobalIntersectionAnalysis
```

<a id="sym-1408109"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetFlipNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 87 · function

```
const TArray<bool> & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetFlipNormals() const
```

Границы Ctags · строки 87–90

```
89 Возвращает FlipNormal
```

<a id="sym-1408110"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetKinematicCollidingParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 92 · function

```
const TArray<int32> & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetKinematicCollidingParticles() const
```

Возвращает результат KinematicCollisions.GetCollidingParticles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–92

```
92 Возвращает KinematicCollisions.GetCollidingParticles()
```

<a id="sym-1408111"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetKinematicColliderTimers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 93 · function

```
const TArray<TMap<int32,FSolverReal>> & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetKinematicColliderTimers() const
```

Возвращает результат KinematicCollisions.GetTimers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает KinematicCollisions.GetTimers()
```

<a id="sym-1408112"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetKinematicColliderTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 94 · function

```
const FTriangleMesh * Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetKinematicColliderTriangleMesh() const
```

Возвращает результат KinematicCollisions.GetTriangleMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает KinematicCollisions.GetTriangleMesh()
```

<a id="sym-1408113"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 95 · function

```
const FTriangleMesh & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetTriangleMesh() const
```

Границы Ctags · строки 95–95

```
95 Возвращает TriangleMesh
```

<a id="sym-1408114"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::SetThicknessWeighted

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 97 · function

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::SetThicknessWeighted(const FSolverVec2 InThickness)
```

AST · строки 97–97

```
97 Вызывает ThicknessWeighted.SetWeightedValue(FSolverVec2::Max(InThickness, FSolverVec2(0.f)))
```

<a id="sym-1408115"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::SetFrictionCoefficient

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 98 · function

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::SetFrictionCoefficient(FSolverReal InFrictionCoefficient)
```

Выполняет присваивание FrictionCoefficient из InFrictionCoefficient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в FrictionCoefficient значение InFrictionCoefficient
```

<a id="sym-1408116"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 101 · function

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex) const
```

AST · строки 101–125

```
103 Объявляет — const TVector<int32, 4>& Constraint = Constraints[ConstraintIndex];
104 Объявляет — const int32 Index1 = Constraint[0];
105 Объявляет — const int32 Index2 = Constraint[1];
106 Объявляет — const int32 Index3 = Constraint[2];
107 Объявляет — const int32 Index4 = Constraint[3];
108 Объявляет — const FSolverVec3 Delta = GetDelta(Particles, ConstraintIndex);
109 Если (Particles.InvM(Index1) > 0)
111   Обновляет Particles.P(Index1) операцией += с Particles.InvM(Index1) * Delta
113 Если (Particles.InvM(Index2) > (FSolverReal)0.)
115   Обновляет Particles.P(Index2) операцией -= с Particles.InvM(Index2) * Barys[ConstraintIndex][0] * Delta
117 Если (Particles.InvM(Index3) > (FSolverReal)0.)
119   Обновляет Particles.P(Index3) операцией -= с Particles.InvM(Index3) * Barys[ConstraintIndex][1] * Delta
121 Если (Particles.InvM(Index4) > (FSolverReal)0.)
123   Обновляет Particles.P(Index4) операцией -= с Particles.InvM(Index4) * Barys[ConstraintIndex][2] * Delta
```

<a id="sym-1408117"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 128 · prototype

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::Apply(SolverParticlesOrRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397527)

<a id="sym-1408118"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 130 · function

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::Apply(FSolverParticles & InParticles,const FSolverReal Dt,const TArray<int32> & InConstraintIndices) const
```

AST · строки 130–136

```
132 Перебор — for (int32 ConstraintIndex : InConstraintIndices)
134   Вызывает Apply(InParticles, Dt, ConstraintIndex)
```

<a id="sym-1408119"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::UpdateLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 138 · prototype

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::UpdateLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,FEvolutionLinearSystem & LinearSystem) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397526)

<a id="sym-1408120"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetFaceCollisionLayers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 140 · function

```
TConstArrayView<int32> Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetFaceCollisionLayers() const
```

AST · строки 140–140

```
140 Возвращает FaceCollisionLayers
```

<a id="sym-1408121"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetVertexCollisionLayers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 141 · function

```
const TArray<TVector<int32,2>> & Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetVertexCollisionLayers() const
```

Границы Ctags · строки 141–141

```
141 Возвращает VertexCollisionLayers
```

<a id="sym-1408122"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetConstraintThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 143 · function

```
FSolverReal Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetConstraintThickness(const int32 ConstraintIndex) const
```

AST с фрагментами · строки 143–159

```
145 Если (!ThicknessWeighted.HasWeightMap())
147   Возвращает 2.f * (FSolverReal)ThicknessWeighted
149 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TVec4<int32>& Constraint = Constraints[ConstraintIndex];
151 Объявляет — const FSolverVec3& Bary = Barys[ConstraintIndex];
152 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const int32 Index1 = Constraint[0] - Offset;
154 Объявляет — const int32 Index2 = Constraint[1] - Offset;
155 Объявляет — const int32 Index3 = Constraint[2] - Offset;
156 Объявляет — const int32 Index4 = Constraint[3] - Offset;
158 Возвращает ThicknessWeighted.GetValue(Index1) + Bary[0] * ThicknessWeighted.GetValue(Index2) + Bary[1] * ThicknessWeighted.GetValue(Index3) + Bary[2] * ThicknessWeighted.GetValue(Index4)
```

<a id="sym-1408123"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetConstraintFrictionCoefficient

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 161 · function

```
FSolverReal Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetConstraintFrictionCoefficient(const int32 ConstraintIndex) const
```

AST · строки 161–171

```
163 Выбор ветви — switch (ConstraintTypes[ConstraintIndex])
165   Ветка default
166   Ветка EConstraintType::Default
167     Возвращает FrictionCoefficient
168   Ветка EConstraintType::GIAFlipped
169     Возвращает (FSolverReal)0.f
```

<a id="sym-1408124"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::UpdateCollisionLayers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 189 · prototype

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::UpdateCollisionLayers(const TConstArrayView<int32> & InFaceCollisionLayers)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397519)

<a id="sym-1408125"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetNumParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 191 · function

```
int32 Chaos::Softs::FPBDCollisionSpringConstraintsBase::GetNumParticles() const
```

AST · строки 191–191

```
191 Возвращает NumParticles
```

<a id="sym-1408126"></a>

## Chaos::Softs::FPBDCollisionSpringConstraintsBase::ApplyDynamicConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDCollisionSpringConstraintsBase.h, строка 200 · prototype

```
void Chaos::Softs::FPBDCollisionSpringConstraintsBase::ApplyDynamicConstraints(SolverParticlesOrRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397528)

<a id="sym-1408127"></a>

## Chaos::FConstraintBase::~FConstraintBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 38 · function

```
Chaos::FConstraintBase::~FConstraintBase()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1408128"></a>

## Chaos::FConstraintBase::FConstraintBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 42 · prototype

```
Chaos::FConstraintBase::FConstraintBase(EConstraintType InType)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397529)

<a id="sym-1408129"></a>

## Chaos::FConstraintBase::GetType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 44 · function

```
EConstraintType Chaos::FConstraintBase::GetType() const
```

AST · строки 44–44

```
44 Возвращает Type
```

<a id="sym-1408130"></a>

## Chaos::FConstraintBase::IsType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 45 · function

```
bool Chaos::FConstraintBase::IsType(EConstraintType InType)
```

AST · строки 45–45

```
45 Возвращает (Type == InType)
```

<a id="sym-1408131"></a>

## Chaos::FConstraintBase::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 46 · prototype

```
bool Chaos::FConstraintBase::IsValid() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397530)

<a id="sym-1408132"></a>

## Chaos::FConstraintBase::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 48 · function

```
bool Chaos::FConstraintBase::IsDirty() const
```

Возвращает результат DirtyFlags.IsDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает DirtyFlags.IsDirty()
```

<a id="sym-1408133"></a>

## Chaos::FConstraintBase::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 49 · function

```
bool Chaos::FConstraintBase::IsDirty(const EChaosPropertyFlags CheckBits) const
```

Возвращает результат DirtyFlags.IsDirty с аргументами CheckBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает DirtyFlags.IsDirty(CheckBits)
```

<a id="sym-1408134"></a>

## Chaos::FConstraintBase::ClearDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 50 · function

```
void Chaos::FConstraintBase::ClearDirtyFlags()
```

Передаёт управление DirtyFlags.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает DirtyFlags.Clear()
```

<a id="sym-1408135"></a>

## Chaos::FConstraintBase::GetDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 51 · function

```
const FDirtyChaosPropertyFlags & Chaos::FConstraintBase::GetDirtyFlags() const
```

Границы Ctags · строки 51–51

```
51 Возвращает DirtyFlags
```

<a id="sym-1408136"></a>

## Chaos::FConstraintBase::GetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 56 · function

```
T * Chaos::FConstraintBase::GetProxy()
```

AST · строки 56–56

```
56 Возвращает static_cast<T*>(Proxy)
```

<a id="sym-1408137"></a>

## Chaos::FConstraintBase::SetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 58 · prototype

```
void Chaos::FConstraintBase::SetProxy(IPhysicsProxyBase * InProxy)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397531)

<a id="sym-1408138"></a>

## Chaos::FConstraintBase::SyncRemoteData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 60 · function

```
void Chaos::FConstraintBase::SyncRemoteData(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 60–65

```
62 Вызывает RemoteData.SetFlags(DirtyFlags)
63 Вызывает SyncRemoteDataImp(Manager, DataIdx, RemoteData)
64 Вызывает ClearDirtyFlags()
```

<a id="sym-1408139"></a>

## Chaos::FConstraintBase::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintBaseData.h, строка 72 · prototype

```
void Chaos::FConstraintBase::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408140"></a>

## Chaos::FPBDConstraintContainer::FPBDConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 21 · prototype

```
Chaos::FPBDConstraintContainer::FPBDConstraintContainer(FConstraintHandleTypeID InConstraintHandleType)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397532)

<a id="sym-1408141"></a>

## Chaos::FPBDConstraintContainer::~FPBDConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 23 · prototype

```
Chaos::FPBDConstraintContainer::~FPBDConstraintContainer()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397533)

<a id="sym-1408142"></a>

## Chaos::FPBDConstraintContainer::GetContainerId

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 29 · function

```
int32 Chaos::FPBDConstraintContainer::GetContainerId() const
```

AST · строки 29–32

```
31 Возвращает ContainerId
```

<a id="sym-1408143"></a>

## Chaos::FPBDConstraintContainer::SetContainerId

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 37 · function

```
void Chaos::FPBDConstraintContainer::SetContainerId(int32 InContainerId)
```

Выполняет присваивание ContainerId из InContainerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в ContainerId значение InContainerId
```

<a id="sym-1408144"></a>

## Chaos::FPBDConstraintContainer::GetConstraintHandleType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 46 · function

```
const FConstraintHandleTypeID & Chaos::FPBDConstraintContainer::GetConstraintHandleType() const
```

Границы Ctags · строки 46–49

```
48 Возвращает ConstraintHandleType
```

<a id="sym-1408145"></a>

## Chaos::FPBDConstraintContainer::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 54 · prototype

```
int32 Chaos::FPBDConstraintContainer::GetNumConstraints() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408146"></a>

## Chaos::FPBDConstraintContainer::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 59 · prototype

```
void Chaos::FPBDConstraintContainer::ResetConstraints()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408147"></a>

## Chaos::FPBDConstraintContainer::UpdatePositionBasedState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 64 · function

```
void Chaos::FPBDConstraintContainer::UpdatePositionBasedState(const FReal Dt)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1408148"></a>

## Chaos::FPBDConstraintContainer::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 69 · prototype

```
void Chaos::FPBDConstraintContainer::PrepareTick()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408149"></a>

## Chaos::FPBDConstraintContainer::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 74 · prototype

```
void Chaos::FPBDConstraintContainer::UnprepareTick()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408150"></a>

## Chaos::FPBDConstraintContainer::DisconnectConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 79 · function

```
void Chaos::FPBDConstraintContainer::DisconnectConstraints(const TSet<TGeometryParticleHandle<FReal,3> * > &)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1408151"></a>

## Chaos::FPBDConstraintContainer::OnDisableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 82 · prototype

```
void Chaos::FPBDConstraintContainer::OnDisableParticle(FGeometryParticleHandle * DisabledParticle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397534)

Комментарий исходника

```
This is called to notify the constraint container that a particle has been disabled
```

<a id="sym-1408152"></a>

## Chaos::FPBDConstraintContainer::OnEnableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 85 · prototype

```
void Chaos::FPBDConstraintContainer::OnEnableParticle(FGeometryParticleHandle * EnabledParticle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397535)

Комментарий исходника

```
This is called to notify the constraint container that a particle has been disabled
```

<a id="sym-1408153"></a>

## Chaos::FPBDConstraintContainer::CreateSceneSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 92 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FPBDConstraintContainer::CreateSceneSolver(const int32 Priority)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408154"></a>

## Chaos::FPBDConstraintContainer::CreateGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 100 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FPBDConstraintContainer::CreateGroupSolver(const int32 Priority)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408155"></a>

## Chaos::FPBDConstraintContainer::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 105 · prototype

```
void Chaos::FPBDConstraintContainer::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1408156"></a>

## Chaos::FConstraintHandle::GetContainerId

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 118 · function

```
int32 Chaos::FConstraintHandle::GetContainerId() const
```

AST · строки 118–125

```
120 Если (ConstraintContainer != nullptr)
122   Возвращает ConstraintContainer->GetContainerId()
124 Возвращает INDEX_NONE
```

<a id="sym-1408157"></a>

## Chaos::FConstraintHandle::GetType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 127 · function

```
const FConstraintHandleTypeID & Chaos::FConstraintHandle::GetType() const
```

Границы Ctags · строки 127–134

```
129 Если (ConstraintContainer != nullptr)
131   Возвращает ConstraintContainer->GetConstraintHandleType()
133 Возвращает FConstraintHandle::InvalidType()
```

<a id="sym-1408158"></a>

## Chaos::FConstraintHandle::As

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 137 · function

```
T * Chaos::FConstraintHandle::As()
```

AST · строки 137–141

```
140 Возвращает ((ConstraintContainer != nullptr) && ConstraintContainer->GetConstraintHandleType().IsA(T::StaticType())) ? static_cast<T*>(this) : nullptr
```

<a id="sym-1408159"></a>

## Chaos::FConstraintHandle::As

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDConstraintContainer.h, строка 144 · function

```
const T * Chaos::FConstraintHandle::As() const
```

AST · строки 144–147

```
146 Возвращает ((ConstraintContainer != nullptr) && ConstraintContainer->GetConstraintHandleType().IsA(T::StaticType())) ? static_cast<const T*>(this) : nullptr
```

<a id="sym-1408160"></a>

## Chaos::Softs::FPBDEvolution::FPBDEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 19 · prototype

```
Chaos::Softs::FPBDEvolution::FPBDEvolution(FSolverParticles && InParticles,FSolverCollisionParticles && InGeometryParticles,TArray<TVec3<int32>> && CollisionTriangles,int32 NumIterations=1,FSolverReal CollisionThickness=(FSolverReal)0.,FSolverReal SelfCollisionsThickness=(FSolverReal)0.,FSolverReal CoefficientOfFriction=(FSolverReal)0.,FSolverReal Damping=(FSolverReal)0.04,FSolverReal LocalDamping=(FSolverReal)0.,bool bDoQuasistatics=false,bool InbUsePerParticleDamping=false)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397538)

Комментарий исходника

```
TODO: Tidy up this constructor (and update Headless Chaos)
```

<a id="sym-1408161"></a>

## Chaos::Softs::FPBDEvolution::~FPBDEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 31 · prototype

```
Chaos::Softs::FPBDEvolution::~FPBDEvolution()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408162"></a>

## Chaos::Softs::FPBDEvolution::AdvanceOneTimeStep

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 34 · prototype

```
void Chaos::Softs::FPBDEvolution::AdvanceOneTimeStep(const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397553)

Комментарий исходника

```
Advance one time step. Filter the input time step if specified.
```

<a id="sym-1408163"></a>

## Chaos::Softs::FPBDEvolution::ResetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 37 · prototype

```
void Chaos::Softs::FPBDEvolution::ResetParticles()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397539)

Комментарий исходника

```
Remove all particles, will also reset all rules
```

<a id="sym-1408164"></a>

## Chaos::Softs::FPBDEvolution::AddParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 40 · prototype

```
int32 Chaos::Softs::FPBDEvolution::AddParticleRange(int32 NumParticles,uint32 GroupId,bool bActivate)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397540)

Комментарий исходника

```
Add particles and initialize group ids. Return the index of the first added particle.
```

<a id="sym-1408165"></a>

## Chaos::Softs::FPBDEvolution::GetParticleRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 43 · function

```
int32 Chaos::Softs::FPBDEvolution::GetParticleRangeSize(int32 Offset) const
```

Возвращает результат MParticlesActiveView.GetRangeSize с аргументами Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает MParticlesActiveView.GetRangeSize(Offset)
```

<a id="sym-1408166"></a>

## Chaos::Softs::FPBDEvolution::ActivateParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 46 · function

```
void Chaos::Softs::FPBDEvolution::ActivateParticleRange(int32 Offset,bool bActivate)
```

Передаёт управление MParticlesActiveView.ActivateRange с аргументами Offset, bActivate. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает MParticlesActiveView.ActivateRange(Offset, bActivate)
```

<a id="sym-1408167"></a>

## Chaos::Softs::FPBDEvolution::DeactivateParticleRanges

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 49 · function

```
void Chaos::Softs::FPBDEvolution::DeactivateParticleRanges()
```

Передаёт управление MParticlesActiveView.Reset с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает MParticlesActiveView.Reset(0)
```

<a id="sym-1408168"></a>

## Chaos::Softs::FPBDEvolution::AddParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 52 · function

```
int32 Chaos::Softs::FPBDEvolution::AddParticleRange(int32 NumItems,bool bActivate=true)
```

Возвращает результат MParticlesActiveView.AddRange с аргументами NumItems, bActivate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает MParticlesActiveView.AddRange(NumItems, bActivate)
```

<a id="sym-1408169"></a>

## Chaos::Softs::FPBDEvolution::Particles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 56 · function

```
const FSolverParticles & Chaos::Softs::FPBDEvolution::Particles() const
```

Границы Ctags · строки 56–56

```
56 Возвращает MParticles
```

<a id="sym-1408170"></a>

## Chaos::Softs::FPBDEvolution::Particles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 57 · function

```
FSolverParticles & Chaos::Softs::FPBDEvolution::Particles()
```

Границы Ctags · строки 57–57

```
57 Возвращает MParticles
```

<a id="sym-1408171"></a>

## Chaos::Softs::FPBDEvolution::ParticlesActiveView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 58 · function

```
const TPBDActiveView<FSolverParticles> & Chaos::Softs::FPBDEvolution::ParticlesActiveView()
```

Границы Ctags · строки 58–58

```
58 Возвращает MParticlesActiveView
```

<a id="sym-1408172"></a>

## Chaos::Softs::FPBDEvolution::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 60 · function

```
const FSolverParticles & Chaos::Softs::FPBDEvolution::GetParticles() const
```

Границы Ctags · строки 60–60

```
60 Возвращает MParticles
```

<a id="sym-1408173"></a>

## Chaos::Softs::FPBDEvolution::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 61 · function

```
FSolverParticles & Chaos::Softs::FPBDEvolution::GetParticles()
```

Границы Ctags · строки 61–61

```
61 Возвращает MParticles
```

<a id="sym-1408174"></a>

## Chaos::Softs::FPBDEvolution::ParticleGroupIds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 64 · function

```
const TArray<uint32> & Chaos::Softs::FPBDEvolution::ParticleGroupIds() const
```

Границы Ctags · строки 64–64

```
64 Возвращает MParticleGroupIds
```

<a id="sym-1408175"></a>

## Chaos::Softs::FPBDEvolution::ResetCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 67 · prototype

```
void Chaos::Softs::FPBDEvolution::ResetCollisionParticles(int32 NumParticles=0)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397541)

Комментарий исходника

```
Remove all collision particles
```

<a id="sym-1408176"></a>

## Chaos::Softs::FPBDEvolution::AddCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 71 · prototype

```
int32 Chaos::Softs::FPBDEvolution::AddCollisionParticleRange(int32 NumParticles,uint32 GroupId,bool bActivate)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397542)

Комментарий исходника

```
Add collision particles and initialize group ids. Return the index of the first added particle.
Use INDEX_NONE as GroupId for collision particles that affect all particle groups.
```

<a id="sym-1408177"></a>

## Chaos::Softs::FPBDEvolution::AddCollisionParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 74 · prototype

```
int32 Chaos::Softs::FPBDEvolution::AddCollisionParticle(uint32 GroupId,bool bActivate)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397543)

Комментарий исходника

```
Add a single collision body particle to the solver.
```

<a id="sym-1408178"></a>

## Chaos::Softs::FPBDEvolution::RemoveCollisionParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 77 · prototype

```
void Chaos::Softs::FPBDEvolution::RemoveCollisionParticle(int32 CollisionParticleIndex,int32 CollisionParticleViewIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397544)

Комментарий исходника

```
Remove a collision body from the active view list, and save its particle in the remvoed collision particle list
```

<a id="sym-1408179"></a>

## Chaos::Softs::FPBDEvolution::ActivateCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 80 · function

```
void Chaos::Softs::FPBDEvolution::ActivateCollisionParticleRange(int32 Offset,bool bActivate)
```

Передаёт управление MCollisionParticlesActiveView.ActivateRange с аргументами Offset, bActivate. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает MCollisionParticlesActiveView.ActivateRange(Offset, bActivate)
```

<a id="sym-1408180"></a>

## Chaos::Softs::FPBDEvolution::GetCollisionParticleRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 83 · function

```
int32 Chaos::Softs::FPBDEvolution::GetCollisionParticleRangeSize(int32 Offset) const
```

Возвращает результат MCollisionParticlesActiveView.GetRangeSize с аргументами Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает MCollisionParticlesActiveView.GetRangeSize(Offset)
```

<a id="sym-1408181"></a>

## Chaos::Softs::FPBDEvolution::CollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 86 · function

```
const FSolverCollisionParticles & Chaos::Softs::FPBDEvolution::CollisionParticles() const
```

Границы Ctags · строки 86–86

```
86 Возвращает MCollisionParticles
```

<a id="sym-1408182"></a>

## Chaos::Softs::FPBDEvolution::CollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 87 · function

```
FSolverCollisionParticles & Chaos::Softs::FPBDEvolution::CollisionParticles()
```

Границы Ctags · строки 87–87

```
87 Возвращает MCollisionParticles
```

<a id="sym-1408183"></a>

## Chaos::Softs::FPBDEvolution::CollisionParticleGroupIds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 88 · function

```
TArray<uint32> & Chaos::Softs::FPBDEvolution::CollisionParticleGroupIds()
```

Границы Ctags · строки 88–88

```
88 Возвращает MCollisionParticleGroupIds
```

<a id="sym-1408184"></a>

## Chaos::Softs::FPBDEvolution::CollisionParticleGroupIds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 89 · function

```
const TArray<uint32> & Chaos::Softs::FPBDEvolution::CollisionParticleGroupIds() const
```

Границы Ctags · строки 89–89

```
89 Возвращает MCollisionParticleGroupIds
```

<a id="sym-1408185"></a>

## Chaos::Softs::FPBDEvolution::CollisionParticlesActiveView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 90 · function

```
TPBDActiveView<FSolverCollisionParticles> & Chaos::Softs::FPBDEvolution::CollisionParticlesActiveView()
```

Границы Ctags · строки 90–90

```
90 Возвращает MCollisionParticlesActiveView
```

<a id="sym-1408186"></a>

## Chaos::Softs::FPBDEvolution::CollisionParticlesActiveView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 91 · function

```
const TPBDActiveView<FSolverCollisionParticles> & Chaos::Softs::FPBDEvolution::CollisionParticlesActiveView() const
```

Границы Ctags · строки 91–91

```
91 Возвращает MCollisionParticlesActiveView
```

<a id="sym-1408187"></a>

## Chaos::Softs::FPBDEvolution::ResetConstraintRules

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 94 · function

```
void Chaos::Softs::FPBDEvolution::ResetConstraintRules()
```

AST · строки 94–104

```
96 Вызывает MConstraintInits.Reset()
97 Вызывает MConstraintRules.Reset()
98 Вызывает MPostCollisionConstraintRules.Reset()
99 Вызывает MConstraintPostprocessings.Reset()
100 Вызывает MConstraintInitsActiveView.Reset()
101 Вызывает MConstraintRulesActiveView.Reset()
102 Вызывает MPostCollisionConstraintRulesActiveView.Reset()
103 Вызывает MConstraintPostprocessingsActiveView.Reset()
```

<a id="sym-1408188"></a>

## Chaos::Softs::FPBDEvolution::AddConstraintInitRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 107 · prototype

```
int32 Chaos::Softs::FPBDEvolution::AddConstraintInitRange(int32 NumConstraints,bool bActivate)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397545)

Комментарий исходника

```
Add constraints. Return the index of the first added constraint.
```

<a id="sym-1408189"></a>

## Chaos::Softs::FPBDEvolution::AddConstraintRuleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 108 · prototype

```
int32 Chaos::Softs::FPBDEvolution::AddConstraintRuleRange(int32 NumConstraints,bool bActivate)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397546)

<a id="sym-1408190"></a>

## Chaos::Softs::FPBDEvolution::AddPostCollisionConstraintRuleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 109 · prototype

```
int32 Chaos::Softs::FPBDEvolution::AddPostCollisionConstraintRuleRange(int32 NumConstraints,bool bActivate)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397547)

<a id="sym-1408191"></a>

## Chaos::Softs::FPBDEvolution::AddConstraintPostprocessingsRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 110 · prototype

```
int32 Chaos::Softs::FPBDEvolution::AddConstraintPostprocessingsRange(int32 NumConstraints,bool bActivate)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397548)

<a id="sym-1408192"></a>

## Chaos::Softs::FPBDEvolution::GetConstraintInitRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 113 · function

```
int32 Chaos::Softs::FPBDEvolution::GetConstraintInitRangeSize(int32 Offset) const
```

Возвращает результат MConstraintInitsActiveView.GetRangeSize с аргументами Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает MConstraintInitsActiveView.GetRangeSize(Offset)
```

<a id="sym-1408193"></a>

## Chaos::Softs::FPBDEvolution::GetConstraintRuleRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 114 · function

```
int32 Chaos::Softs::FPBDEvolution::GetConstraintRuleRangeSize(int32 Offset) const
```

Возвращает результат MConstraintRulesActiveView.GetRangeSize с аргументами Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает MConstraintRulesActiveView.GetRangeSize(Offset)
```

<a id="sym-1408194"></a>

## Chaos::Softs::FPBDEvolution::GetPostCollisionConstraintRuleRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 115 · function

```
int32 Chaos::Softs::FPBDEvolution::GetPostCollisionConstraintRuleRangeSize(int32 Offset) const
```

Возвращает результат MPostCollisionConstraintRulesActiveView.GetRangeSize с аргументами Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает MPostCollisionConstraintRulesActiveView.GetRangeSize(Offset)
```

<a id="sym-1408195"></a>

## Chaos::Softs::FPBDEvolution::GetConstraintPostprocessingsRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 116 · function

```
int32 Chaos::Softs::FPBDEvolution::GetConstraintPostprocessingsRangeSize(int32 Offset) const
```

Возвращает результат MConstraintPostprocessingsActiveView.GetRangeSize с аргументами Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает MConstraintPostprocessingsActiveView.GetRangeSize(Offset)
```

<a id="sym-1408196"></a>

## Chaos::Softs::FPBDEvolution::ActivateConstraintInitRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 119 · function

```
void Chaos::Softs::FPBDEvolution::ActivateConstraintInitRange(int32 Offset,bool bActivate)
```

Передаёт управление MConstraintInitsActiveView.ActivateRange с аргументами Offset, bActivate. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает MConstraintInitsActiveView.ActivateRange(Offset, bActivate)
```

<a id="sym-1408197"></a>

## Chaos::Softs::FPBDEvolution::ActivateConstraintRuleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 120 · function

```
void Chaos::Softs::FPBDEvolution::ActivateConstraintRuleRange(int32 Offset,bool bActivate)
```

Передаёт управление MConstraintRulesActiveView.ActivateRange с аргументами Offset, bActivate. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает MConstraintRulesActiveView.ActivateRange(Offset, bActivate)
```

<a id="sym-1408198"></a>

## Chaos::Softs::FPBDEvolution::ActivatePostCollisionConstraintRuleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 121 · function

```
void Chaos::Softs::FPBDEvolution::ActivatePostCollisionConstraintRuleRange(int32 Offset,bool bActivate)
```

Передаёт управление MPostCollisionConstraintRulesActiveView.ActivateRange с аргументами Offset, bActivate. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает MPostCollisionConstraintRulesActiveView.ActivateRange(Offset, bActivate)
```

<a id="sym-1408199"></a>

## Chaos::Softs::FPBDEvolution::ActivateConstraintPostprocessingsRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 122 · function

```
void Chaos::Softs::FPBDEvolution::ActivateConstraintPostprocessingsRange(int32 Offset,bool bActivate)
```

Передаёт управление MConstraintPostprocessingsActiveView.ActivateRange с аргументами Offset, bActivate. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает MConstraintPostprocessingsActiveView.ActivateRange(Offset, bActivate)
```

<a id="sym-1408200"></a>

## Chaos::Softs::FPBDEvolution::ConstraintInits

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 125 · function

```
const TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::ConstraintInits() const
```

Границы Ctags · строки 125–125

```
125 Возвращает MConstraintInits
```

<a id="sym-1408201"></a>

## Chaos::Softs::FPBDEvolution::ConstraintInits

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 126 · function

```
TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::ConstraintInits()
```

Границы Ctags · строки 126–126

```
126 Возвращает MConstraintInits
```

<a id="sym-1408202"></a>

## Chaos::Softs::FPBDEvolution::ConstraintRules

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 127 · function

```
const TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::ConstraintRules() const
```

Границы Ctags · строки 127–127

```
127 Возвращает MConstraintRules
```

<a id="sym-1408203"></a>

## Chaos::Softs::FPBDEvolution::ConstraintRules

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 128 · function

```
TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::ConstraintRules()
```

Границы Ctags · строки 128–128

```
128 Возвращает MConstraintRules
```

<a id="sym-1408204"></a>

## Chaos::Softs::FPBDEvolution::PostCollisionConstraintRules

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 129 · function

```
const TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::PostCollisionConstraintRules() const
```

Границы Ctags · строки 129–129

```
129 Возвращает MPostCollisionConstraintRules
```

<a id="sym-1408205"></a>

## Chaos::Softs::FPBDEvolution::PostCollisionConstraintRules

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 130 · function

```
TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::PostCollisionConstraintRules()
```

Границы Ctags · строки 130–130

```
130 Возвращает MPostCollisionConstraintRules
```

<a id="sym-1408206"></a>

## Chaos::Softs::FPBDEvolution::ConstraintPostprocessings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 131 · function

```
const TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::ConstraintPostprocessings() const
```

Границы Ctags · строки 131–131

```
131 Возвращает MConstraintPostprocessings
```

<a id="sym-1408207"></a>

## Chaos::Softs::FPBDEvolution::ConstraintPostprocessings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 132 · function

```
TArray<TFunction<void (FSolverParticles &,const FSolverReal)>> & Chaos::Softs::FPBDEvolution::ConstraintPostprocessings()
```

Границы Ctags · строки 132–132

```
132 Возвращает MConstraintPostprocessings
```

<a id="sym-1408208"></a>

## Chaos::Softs::FPBDEvolution::SetKinematicUpdateFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 134 · function

```
void Chaos::Softs::FPBDEvolution::SetKinematicUpdateFunction(TFunction<void (FSolverParticles &,const FSolverReal,const FSolverReal,const int32)> KinematicUpdate)
```

Выполняет присваивание MKinematicUpdate из KinematicUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в MKinematicUpdate значение KinematicUpdate
```

<a id="sym-1408209"></a>

## Chaos::Softs::FPBDEvolution::SetCollisionKinematicUpdateFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 135 · function

```
void Chaos::Softs::FPBDEvolution::SetCollisionKinematicUpdateFunction(TFunction<void (FSolverCollisionParticles &,const FSolverReal,const FSolverReal,const int32)> KinematicUpdate)
```

Выполняет присваивание MCollisionKinematicUpdate из KinematicUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в MCollisionKinematicUpdate значение KinematicUpdate
```

<a id="sym-1408210"></a>

## Chaos::Softs::FPBDEvolution::GetForceFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 137 · function

```
TFunction<void (FSolverParticles &,const FSolverReal,const int32)> & Chaos::Softs::FPBDEvolution::GetForceFunction(const uint32 GroupId=0)
```

Возвращает результат индексирования MGroupForceRules значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа MGroupForceRules.

Границы Ctags · строки 137–137

```
137 Возвращает MGroupForceRules[GroupId]
```

<a id="sym-1408211"></a>

## Chaos::Softs::FPBDEvolution::GetForceFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 138 · function

```
const TFunction<void (FSolverParticles &,const FSolverReal,const int32)> & Chaos::Softs::FPBDEvolution::GetForceFunction(const uint32 GroupId=0) const
```

Возвращает результат индексирования MGroupForceRules значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа MGroupForceRules.

Границы Ctags · строки 138–138

```
138 Возвращает MGroupForceRules[GroupId]
```

<a id="sym-1408212"></a>

## Chaos::Softs::FPBDEvolution::GetGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 140 · function

```
const FSolverVec3 & Chaos::Softs::FPBDEvolution::GetGravity(const uint32 GroupId=0) const
```

Границы Ctags · строки 140–140

```
140 Вызывает check(GroupId < TArrayCollection::Size())
140 Возвращает MGroupGravityAccelerations[GroupId]
```

<a id="sym-1408213"></a>

## Chaos::Softs::FPBDEvolution::SetGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 141 · function

```
void Chaos::Softs::FPBDEvolution::SetGravity(const FSolverVec3 & Acceleration,const uint32 GroupId=0)
```

AST · строки 141–141

```
141 Вызывает check(GroupId < TArrayCollection::Size())
141 Записывает в MGroupGravityAccelerations[GroupId] значение Acceleration
```

<a id="sym-1408214"></a>

## Chaos::Softs::FPBDEvolution::SetQuasistatics

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 143 · function

```
void Chaos::Softs::FPBDEvolution::SetQuasistatics(const bool bDoQuasistaticsIn)
```

Выполняет присваивание bDoQuasistatics из bDoQuasistaticsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в bDoQuasistatics значение bDoQuasistaticsIn
```

<a id="sym-1408215"></a>

## Chaos::Softs::FPBDEvolution::GetVelocityAndPressureField

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 145 · function

```
FVelocityAndPressureField & Chaos::Softs::FPBDEvolution::GetVelocityAndPressureField(const uint32 GroupId=0)
```

Границы Ctags · строки 145–145

```
145 Вызывает check(GroupId < TArrayCollection::Size())
145 Возвращает MGroupVelocityAndPressureFields[GroupId]
```

<a id="sym-1408216"></a>

## Chaos::Softs::FPBDEvolution::GetVelocityAndPressureField

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 146 · function

```
const FVelocityAndPressureField & Chaos::Softs::FPBDEvolution::GetVelocityAndPressureField(const uint32 GroupId=0) const
```

Границы Ctags · строки 146–146

```
146 Вызывает check(GroupId < TArrayCollection::Size())
146 Возвращает MGroupVelocityAndPressureFields[GroupId]
```

<a id="sym-1408217"></a>

## Chaos::Softs::FPBDEvolution::GetIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 148 · function

```
int32 Chaos::Softs::FPBDEvolution::GetIterations() const
```

AST · строки 148–148

```
148 Возвращает MNumIterations
```

<a id="sym-1408218"></a>

## Chaos::Softs::FPBDEvolution::SetIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 149 · function

```
void Chaos::Softs::FPBDEvolution::SetIterations(const int32 Iterations)
```

Выполняет присваивание MNumIterations из Iterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в MNumIterations значение Iterations
```

<a id="sym-1408219"></a>

## Chaos::Softs::FPBDEvolution::GetCollisionThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 151 · function

```
FSolverReal Chaos::Softs::FPBDEvolution::GetCollisionThickness(const uint32 GroupId=0) const
```

AST · строки 151–151

```
151 Вызывает check(GroupId < TArrayCollection::Size())
151 Возвращает MGroupCollisionThicknesses[GroupId]
```

<a id="sym-1408220"></a>

## Chaos::Softs::FPBDEvolution::SetCollisionThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 152 · function

```
void Chaos::Softs::FPBDEvolution::SetCollisionThickness(const FSolverReal CollisionThickness,const uint32 GroupId=0)
```

AST · строки 152–152

```
152 Вызывает check(GroupId < TArrayCollection::Size())
152 Записывает в MGroupCollisionThicknesses[GroupId] значение CollisionThickness
```

<a id="sym-1408221"></a>

## Chaos::Softs::FPBDEvolution::GetCoefficientOfFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 154 · function

```
FSolverReal Chaos::Softs::FPBDEvolution::GetCoefficientOfFriction(const uint32 GroupId=0) const
```

AST · строки 154–154

```
154 Вызывает check(GroupId < TArrayCollection::Size())
154 Возвращает MGroupCoefficientOfFrictions[GroupId]
```

<a id="sym-1408222"></a>

## Chaos::Softs::FPBDEvolution::SetCoefficientOfFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 155 · function

```
void Chaos::Softs::FPBDEvolution::SetCoefficientOfFriction(const FSolverReal CoefficientOfFriction,const uint32 GroupId=0)
```

AST · строки 155–155

```
155 Вызывает check(GroupId < TArrayCollection::Size())
155 Записывает в MGroupCoefficientOfFrictions[GroupId] значение CoefficientOfFriction
```

<a id="sym-1408223"></a>

## Chaos::Softs::FPBDEvolution::GetDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 157 · function

```
FSolverReal Chaos::Softs::FPBDEvolution::GetDamping(const uint32 GroupId=0) const
```

AST · строки 157–157

```
157 Вызывает check(GroupId < TArrayCollection::Size())
157 Возвращает MGroupDampings[GroupId]
```

<a id="sym-1408224"></a>

## Chaos::Softs::FPBDEvolution::SetDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 158 · function

```
void Chaos::Softs::FPBDEvolution::SetDamping(const FSolverReal Damping,const uint32 GroupId=0)
```

AST · строки 158–158

```
158 Вызывает check(GroupId < TArrayCollection::Size())
158 Записывает в MGroupDampings[GroupId] значение Damping
```

<a id="sym-1408225"></a>

## Chaos::Softs::FPBDEvolution::GetLocalDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 160 · function

```
FSolverReal Chaos::Softs::FPBDEvolution::GetLocalDamping(const uint32 GroupId=0) const
```

AST · строки 160–160

```
160 Вызывает check(GroupId < TArrayCollection::Size())
160 Возвращает MGroupLocalDampings[GroupId]
```

<a id="sym-1408226"></a>

## Chaos::Softs::FPBDEvolution::SetLocalDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 161 · function

```
void Chaos::Softs::FPBDEvolution::SetLocalDamping(const FSolverReal LocalDamping,const uint32 GroupId=0)
```

AST · строки 161–161

```
161 Вызывает check(GroupId < TArrayCollection::Size())
161 Записывает в MGroupLocalDampings[GroupId] значение LocalDamping
```

<a id="sym-1408227"></a>

## Chaos::Softs::FPBDEvolution::GetUseCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 163 · function

```
bool Chaos::Softs::FPBDEvolution::GetUseCCD(const uint32 GroupId=0) const
```

AST · строки 163–163

```
163 Вызывает check(GroupId < TArrayCollection::Size())
163 Возвращает MGroupUseCCDs[GroupId]
```

<a id="sym-1408228"></a>

## Chaos::Softs::FPBDEvolution::SetUseCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 164 · function

```
void Chaos::Softs::FPBDEvolution::SetUseCCD(const bool bUseCCD,const uint32 GroupId=0)
```

AST · строки 164–164

```
164 Вызывает check(GroupId < TArrayCollection::Size())
164 Записывает в MGroupUseCCDs[GroupId] значение bUseCCD
```

<a id="sym-1408229"></a>

## Chaos::Softs::FPBDEvolution::GetParticleDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 166 · function

```
FSolverReal Chaos::Softs::FPBDEvolution::GetParticleDamping(const uint32 ParticleIndex=0) const
```

AST · строки 166–166

```
166 Вызывает check(ParticleIndex < this->Particles().Size() && bUsePerParticleDamping)
166 Возвращает MParticleDampings[ParticleIndex]
```

<a id="sym-1408230"></a>

## Chaos::Softs::FPBDEvolution::SetParticleDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 167 · function

```
void Chaos::Softs::FPBDEvolution::SetParticleDamping(const FSolverReal Damping,const uint32 ParticleIndex=0)
```

AST · строки 167–167

```
167 Вызывает check(ParticleIndex < this->Particles().Size())
167 Если (bUsePerParticleDamping)
167   Записывает в MParticleDampings[ParticleIndex] значение Damping
```

<a id="sym-1408231"></a>

## Chaos::Softs::FPBDEvolution::GetCollisionStatus

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 169 · function

```
const TArray<bool> & Chaos::Softs::FPBDEvolution::GetCollisionStatus()
```

Границы Ctags · строки 169–169

```
169 Возвращает MCollided
```

<a id="sym-1408232"></a>

## Chaos::Softs::FPBDEvolution::GetCollisionContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 170 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FPBDEvolution::GetCollisionContacts() const
```

Границы Ctags · строки 170–170

```
170 Возвращает MCollisionContacts
```

<a id="sym-1408233"></a>

## Chaos::Softs::FPBDEvolution::GetCollisionNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 171 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FPBDEvolution::GetCollisionNormals() const
```

Границы Ctags · строки 171–171

```
171 Возвращает MCollisionNormals
```

<a id="sym-1408234"></a>

## Chaos::Softs::FPBDEvolution::GetCollisionPhis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 172 · function

```
const TArray<FSolverReal> & Chaos::Softs::FPBDEvolution::GetCollisionPhis() const
```

Границы Ctags · строки 172–172

```
172 Возвращает MCollisionPhis
```

<a id="sym-1408235"></a>

## Chaos::Softs::FPBDEvolution::GetTime

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 174 · function

```
FSolverReal Chaos::Softs::FPBDEvolution::GetTime() const
```

AST · строки 174–174

```
174 Возвращает MTime
```

<a id="sym-1408236"></a>

## Chaos::Softs::FPBDEvolution::AddGroups

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 178 · prototype

```
void Chaos::Softs::FPBDEvolution::AddGroups(int32 NumGroups)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397536)

Комментарий исходника

```
Add simulation groups and set default values
```

<a id="sym-1408237"></a>

## Chaos::Softs::FPBDEvolution::ResetGroups

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 180 · prototype

```
void Chaos::Softs::FPBDEvolution::ResetGroups()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397537)

Комментарий исходника

```
Reset simulation groups
```

<a id="sym-1408238"></a>

## Chaos::Softs::FPBDEvolution::PreIterationUpdate

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDEvolution.h, строка 183 · prototype

```
void Chaos::Softs::FPBDEvolution::PreIterationUpdate(const FSolverReal Dt,const int32 Offset,const int32 Range,const int32 MinParallelBatchSize)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397549)

Комментарий исходника

```
Selected versions of the pre-iteration updates (euler step, force, velocity field. damping updates)..
```

<a id="sym-1408239"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 17 · function

```
bool Chaos::Softs::FPBDExtremeDeformationConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 17–21

```
19 Возвращает IsExtremeDeformationVertexSelectionEnabled(PropertyCollection, false) && IsExtremeDeformationEdgeRatioThresholdEnabled(PropertyCollection, false)
```

<a id="sym-1408240"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::__anon87edc5730102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 34 · function

```
Chaos::Softs::FPBDExtremeDeformationConstraints::__anon87edc5730102(int32 Index0, int32 Index1)
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — [&Particles, bTrimKinematicConstraints, this]
35 Возвращает (bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.) || (VertexSet && (!VertexSet->Contains(Index0) || !VertexSet->Contains(Index1)))
```

<a id="sym-1408241"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::FPBDExtremeDeformationConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 24 · function

```
Chaos::Softs::FPBDExtremeDeformationConstraints::FPBDExtremeDeformationConstraints(const FSolverParticlesRange & Particles,const TArray<TVector<int32,Valence>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

AST · строки 24–51

```
31 Инициализирует — : VertexSet(VertexSets.FindRef(GetExtremeDeformationVertexSelectionString(PropertyCollection, ExtremeDeformationVertexSelectionName.ToString()), nullptr)) , Constraints(TrimConstraints(InConstraints, [&Particles, bTrimKinematicConstraints, this](int32 Index0, int32 Index1) { return (bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.) || (VertexSet && (!VertexSet->Contains(Index0) || !VertexSet->Contains(Index1))); })) , ParticleOffset(0) , ParticleCount(Particles.GetRangeSize()) , ExtremeDeformationThreshold(GetExtremeDeformationEdgeRatioThreshold(PropertyCollection, FLT_MAX)) , ExtremeDeformationEdgeRatioThresholdIndex(PropertyCollection)
44 Вызывает Dists.Reset(Constraints.Num())
45 Перебор — for (const TVec2<int32>& Constraint : Constraints)
47   Объявляет — const FSolverVec3& P0 = Particles.X(Constraint[0]);
48   Объявляет — const FSolverVec3& P1 = Particles.X(Constraint[1]);
49   Вызывает Dists.Add((P1 - P0).Size())
```

<a id="sym-1408242"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::__anon87edc5730202

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 66 · function

```
Chaos::Softs::FPBDExtremeDeformationConstraints::__anon87edc5730202(int32 Index0, int32 Index1)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [&Particles, bTrimKinematicConstraints, this]
67 Возвращает (bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.) || (VertexSet && (!VertexSet->Contains(Index0) || !VertexSet->Contains(Index1)))
```

<a id="sym-1408243"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::FPBDExtremeDeformationConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 54 · function

```
Chaos::Softs::FPBDExtremeDeformationConstraints::FPBDExtremeDeformationConstraints(const FSolverParticles & Particles,int32 InParticleOffset,int32 InParticleCount,const TArray<TVector<int32,Valence>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

AST · строки 54–83

```
63 Инициализирует — : VertexSet(VertexSets.FindRef(GetExtremeDeformationVertexSelectionString(PropertyCollection, ExtremeDeformationVertexSelectionName.ToString()), nullptr)) , Constraints(TrimConstraints(InConstraints, [&Particles, bTrimKinematicConstraints, this](int32 Index0, int32 Index1) { return (bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.) || (VertexSet && (!VertexSet->Contains(Index0) || !VertexSet->Contains(Index1))); })) , ParticleOffset(InParticleOffset) , ParticleCount(InParticleCount) , ExtremeDeformationThreshold(GetExtremeDeformationEdgeRatioThreshold(PropertyCollection, FLT_MAX)) , ExtremeDeformationEdgeRatioThresholdIndex(PropertyCollection)
76 Вызывает Dists.Reset(Constraints.Num())
77 Перебор — for (const TVec2<int32>& Constraint : Constraints)
79   Объявляет — const FSolverVec3& P0 = Particles.GetX(Constraint[0]);
80   Объявляет — const FSolverVec3& P1 = Particles.GetX(Constraint[1]);
81   Вызывает Dists.Add((P1 - P0).Size())
```

<a id="sym-1408244"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::~FPBDExtremeDeformationConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 85 · prototype

```
Chaos::Softs::FPBDExtremeDeformationConstraints::~FPBDExtremeDeformationConstraints()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408245"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 87 · function

```
void Chaos::Softs::FPBDExtremeDeformationConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 87–94

```
90 Если (IsExtremeDeformationEdgeRatioThresholdMutable(PropertyCollection))
92   Записывает в ExtremeDeformationThreshold значение GetExtremeDeformationEdgeRatioThreshold(PropertyCollection, FLT_MAX)
```

<a id="sym-1408246"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 96 · function

```
const TArray<TVec2<int32>> & Chaos::Softs::FPBDExtremeDeformationConstraints::GetConstraints() const
```

Границы Ctags · строки 96–96

```
96 Возвращает Constraints
```

<a id="sym-1408247"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::GetThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 98 · prototype

```
FSolverReal Chaos::Softs::FPBDExtremeDeformationConstraints::GetThreshold() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397564)

<a id="sym-1408248"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::IsExtremelyDeformed

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 105 · prototype

```
bool Chaos::Softs::FPBDExtremeDeformationConstraints::IsExtremelyDeformed(TConstArrayView<Softs::FSolverVec3> Positions) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397565)

Комментарий исходника

```
Returns if edges (after being pruned during initialization) are deformed above threshold compared to the rest positions.
@param Positions The solver particle positions, e.g. ClothingSimulationSolver.GetParticleXs().
@param Threshold edge ratio threshold to trigger detection.
```

<a id="sym-1408249"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::IsExtremelyDeformed

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 113 · prototype

```
bool Chaos::Softs::FPBDExtremeDeformationConstraints::IsExtremelyDeformed(TConstArrayView<Softs::FSolverVec3> Positions,const Softs::FSolverVec3 * const RefencePositions) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397566)

Комментарий исходника

```
Returns if edges (after being pruned during initialization) are deformed above threshold compared to the reference positions.
@param Positions The solver particle positions, e.g. ClothingSimulationSolver.GetParticleXs().
@param ReferencePositions The reference particle positions, e.g. ClothingSimulationSolver.GetAnimationPositions(ParticleRangeId) if using the animation pose as reference.
@param Threshold edge ratio threshold to trigger detection.
```

<a id="sym-1408250"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::GetExtremelyDeformedEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 120 · prototype

```
TArray<TVec2<int32>> Chaos::Softs::FPBDExtremeDeformationConstraints::GetExtremelyDeformedEdges(TConstArrayView<Softs::FSolverVec3> Positions) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397567)

Комментарий исходника

```
Returns all edges (after being pruned during initialization) that are deformed above threshold compared to the rest positions.
@param Positions The solver particle positions, e.g. ClothingSimulationSolver.GetParticleXs().
@param Threshold edge ratio threshold to trigger detection.
```

<a id="sym-1408251"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::GetExtremelyDeformedEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 128 · prototype

```
TArray<TVec2<int32>> Chaos::Softs::FPBDExtremeDeformationConstraints::GetExtremelyDeformedEdges(TConstArrayView<Softs::FSolverVec3> Positions,const Softs::FSolverVec3 * const RefencePositions) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397568)

Комментарий исходника

```
Returns edges that are deformed above threshold compared to reference positions.
@param Positions The solver particle positions, e.g. ClothingSimulationSolver.GetParticleXs().
@param ReferencePositions The reference particle positions, e.g. ClothingSimulationSolver.GetAnimationPositions(ParticleRangeId) if using the animation pose as reference.
@param Threshold edge ratio threshold to trigger detection.
```

<a id="sym-1408252"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::TrimConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 132 · function

```
TArray<TVector<int32,2>> Chaos::Softs::FPBDExtremeDeformationConstraints::TrimConstraints(const TArray<TVector<int32,Valence>> & InConstraints,Predicate TrimPredicate)
```

AST · строки 132–154

```
134 Объявляет — TSet<TVec2<int32>> TrimmedConstraints;
135 Вызывает TrimmedConstraints.Reserve(Valence == 2 ? InConstraints.Num() : InConstraints.Num() * Chaos::Utilities::NChooseR(Valence, 2))
137 Перебор — for (const TVector<int32, Valence>& ConstraintV : InConstraints)
139   Цикл — for (int32 i = 0; i < Valence - 1; ++i)
141     Цикл — for (int32 j = i + 1; j < Valence; ++j)
143       Объявляет — const int32 IndexI = ConstraintV[i];
144       Объявляет — const int32 IndexJ = ConstraintV[j];
146       Если (!TrimPredicate(IndexI, IndexJ))
148         Вызывает TrimmedConstraints.Add(IndexI <= IndexJ ? TVec2<int32>(IndexI, IndexJ) : TVec2<int32>(IndexJ, IndexI))
153 Возвращает TrimmedConstraints.Array()
```

<a id="sym-1408253"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 163 · prototype

```
Chaos::Softs::FPBDExtremeDeformationConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(ExtremeDeformationVertexSelection,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408254"></a>

## Chaos::Softs::FPBDExtremeDeformationConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDExtremeDeformationConstraints.h, строка 164 · prototype

```
Chaos::Softs::FPBDExtremeDeformationConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(ExtremeDeformationEdgeRatioThreshold,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408255"></a>

## Chaos::Softs::FPBDFlatWeightMapView::FPBDFlatWeightMapView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 17 · function

```
Chaos::Softs::FPBDFlatWeightMapView::FPBDFlatWeightMapView(const FSolverVec2 & InWeightedValue,const TConstArrayView<FSolverReal> & Multipliers,int32 InNumElements)
```

AST · строки 17–24

```
21 Инициализирует — : NumElements(InNumElements) , MapValues(Multipliers.Num() == NumElements ? Multipliers : TConstArrayView<FSolverReal>()) , OffsetRange(InWeightedValue[0], InWeightedValue[1] - InWeightedValue[0])
24 Пустое тело функции.
```

<a id="sym-1408256"></a>

## Chaos::Softs::FPBDFlatWeightMapView::~FPBDFlatWeightMapView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 26 · prototype

```
Chaos::Softs::FPBDFlatWeightMapView::~FPBDFlatWeightMapView()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408257"></a>

## Chaos::Softs::FPBDFlatWeightMapView::FPBDFlatWeightMapView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 28 · prototype

```
Chaos::Softs::FPBDFlatWeightMapView::FPBDFlatWeightMapView(const FPBDFlatWeightMapView &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408258"></a>

## Chaos::Softs::FPBDFlatWeightMapView::FPBDFlatWeightMapView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 29 · prototype

```
Chaos::Softs::FPBDFlatWeightMapView::FPBDFlatWeightMapView(FPBDFlatWeightMapView &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408259"></a>

## Chaos::Softs::FPBDFlatWeightMapView::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 30 · prototype

```
FPBDFlatWeightMapView & Chaos::Softs::FPBDFlatWeightMapView::operator =(const FPBDFlatWeightMapView &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1408260"></a>

## Chaos::Softs::FPBDFlatWeightMapView::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 31 · prototype

```
FPBDFlatWeightMapView & Chaos::Softs::FPBDFlatWeightMapView::operator =(FPBDFlatWeightMapView &&)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1408261"></a>

## Chaos::Softs::FPBDFlatWeightMapView::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 34 · function

```
int32 Chaos::Softs::FPBDFlatWeightMapView::Num() const
```

Возвращает результат MapValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает MapValues.Num()
```

<a id="sym-1408262"></a>

## Chaos::Softs::FPBDFlatWeightMapView::HasWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 37 · function

```
bool Chaos::Softs::FPBDFlatWeightMapView::HasWeightMap() const
```

AST · строки 37–37

```
37 Возвращает MapValues.Num() > 0 && FMath::Abs(OffsetRange[1]) > UE_KINDA_SMALL_NUMBER
```

<a id="sym-1408263"></a>

## Chaos::Softs::FPBDFlatWeightMapView::SetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 42 · function

```
void Chaos::Softs::FPBDFlatWeightMapView::SetWeightedValue(const FSolverVec2 & InWeightedValue)
```

AST · строки 42–42

```
42 Записывает в OffsetRange[0] значение InWeightedValue[0]
42 Записывает в OffsetRange[1] значение InWeightedValue[1] - InWeightedValue[0]
```

<a id="sym-1408264"></a>

## Chaos::Softs::FPBDFlatWeightMapView::GetOffsetRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 47 · function

```
const FSolverVec2 & Chaos::Softs::FPBDFlatWeightMapView::GetOffsetRange() const
```

Границы Ctags · строки 47–47

```
47 Возвращает OffsetRange
```

<a id="sym-1408265"></a>

## Chaos::Softs::FPBDFlatWeightMapView::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 53 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMapView::operator [](int32 Index) const
```

AST · строки 53–53

```
53 Возвращает OffsetRange[0] + OffsetRange[1] * MapValues[Index]
```

<a id="sym-1408266"></a>

## Chaos::Softs::FPBDFlatWeightMapView::GetLow

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 56 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMapView::GetLow() const
```

Возвращает результат индексирования OffsetRange значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа OffsetRange.

AST · строки 56–56

```
56 Возвращает OffsetRange[0]
```

<a id="sym-1408267"></a>

## Chaos::Softs::FPBDFlatWeightMapView::GetHigh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 59 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMapView::GetHigh() const
```

AST · строки 59–59

```
59 Возвращает OffsetRange[0] + OffsetRange[1]
```

<a id="sym-1408268"></a>

## Chaos::Softs::FPBDFlatWeightMapView::GetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 61 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMapView::GetValue(int32 Index) const
```

AST · строки 61–68

```
63 Если (HasWeightMap())
65   Возвращает (*this)[Index]
67 Возвращает GetLow()
```

<a id="sym-1408269"></a>

## Chaos::Softs::FPBDFlatWeightMapView::operator FSolverReal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 71 · function

```
Chaos::Softs::FPBDFlatWeightMapView::operator FSolverReal() const
```

Возвращает результат GetLow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает GetLow()
```

<a id="sym-1408270"></a>

## Chaos::Softs::FPBDFlatWeightMapView::SetMapValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 73 · function

```
void Chaos::Softs::FPBDFlatWeightMapView::SetMapValues(const TConstArrayView<FSolverReal> & InMapValues)
```

AST · строки 73–83

```
75 Если (InMapValues.Num() == NumElements)
77   Записывает в MapValues значение InMapValues
79 Иначе
81   Записывает в MapValues значение TConstArrayView<FSolverReal>()
```

<a id="sym-1408271"></a>

## Chaos::Softs::FPBDFlatWeightMapView::GetMapValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 86 · function

```
TConstArrayView<FSolverReal> Chaos::Softs::FPBDFlatWeightMapView::GetMapValues() const
```

AST · строки 86–86

```
86 Возвращает MapValues
```

<a id="sym-1408272"></a>

## Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 104 · prototype

```
Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers=TConstArrayView<FRealSingle> (),int32 ParticleCount=0,const FSolverVec2 & MultiplierClampRange=FSolverVec2 (0.,1.))
```

[Разбор связанной реализации](symbols-1409.md#sym-1408293)

Комментарий исходника

```
Weightmap particle constructor.
```

<a id="sym-1408273"></a>

## Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 110 · prototype

```
Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap(const FSolverVec2 & InWeightedValue,TArray<FRealSingle> && Multipliers)
```

[Разбор связанной реализации](symbols-1409.md#sym-1408294)

<a id="sym-1408274"></a>

## Chaos::Softs::FPBDFlatWeightMap::~FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 126 · prototype

```
Chaos::Softs::FPBDFlatWeightMap::~FPBDFlatWeightMap()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408275"></a>

## Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 128 · prototype

```
Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap(const FPBDFlatWeightMap &)
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408276"></a>

## Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 129 · prototype

```
Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap(FPBDFlatWeightMap &&)
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408277"></a>

## Chaos::Softs::FPBDFlatWeightMap::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 130 · prototype

```
FPBDFlatWeightMap & Chaos::Softs::FPBDFlatWeightMap::operator =(const FPBDFlatWeightMap &)
```

Явное объявление · строки 130–130

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1408278"></a>

## Chaos::Softs::FPBDFlatWeightMap::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 131 · prototype

```
FPBDFlatWeightMap & Chaos::Softs::FPBDFlatWeightMap::operator =(FPBDFlatWeightMap &&)
```

Явное объявление · строки 131–131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1408279"></a>

## Chaos::Softs::FPBDFlatWeightMap::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 134 · function

```
int32 Chaos::Softs::FPBDFlatWeightMap::Num() const
```

Возвращает результат MapView.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает MapView.Num()
```

<a id="sym-1408280"></a>

## Chaos::Softs::FPBDFlatWeightMap::HasWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 137 · function

```
bool Chaos::Softs::FPBDFlatWeightMap::HasWeightMap() const
```

Возвращает результат MapView.HasWeightMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает MapView.HasWeightMap()
```

<a id="sym-1408281"></a>

## Chaos::Softs::FPBDFlatWeightMap::SetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 142 · function

```
void Chaos::Softs::FPBDFlatWeightMap::SetWeightedValue(const FSolverVec2 & InWeightedValue)
```

Передаёт управление MapView.SetWeightedValue с аргументами InWeightedValue. Сам вызов записан как отдельная инструкция.

AST · строки 142–142

```
142 Вызывает MapView.SetWeightedValue(InWeightedValue)
```

<a id="sym-1408282"></a>

## Chaos::Softs::FPBDFlatWeightMap::GetOffsetRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 147 · function

```
const FSolverVec2 & Chaos::Softs::FPBDFlatWeightMap::GetOffsetRange() const
```

Возвращает результат MapView.GetOffsetRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 147–147

```
147 Возвращает MapView.GetOffsetRange()
```

<a id="sym-1408283"></a>

## Chaos::Softs::FPBDFlatWeightMap::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 153 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMap::operator [](int32 Index) const
```

Возвращает результат индексирования MapView значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MapView.

AST · строки 153–153

```
153 Возвращает MapView[Index]
```

<a id="sym-1408284"></a>

## Chaos::Softs::FPBDFlatWeightMap::GetLow

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 156 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMap::GetLow() const
```

Возвращает результат MapView.GetLow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает MapView.GetLow()
```

<a id="sym-1408285"></a>

## Chaos::Softs::FPBDFlatWeightMap::GetHigh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 159 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMap::GetHigh() const
```

Возвращает результат MapView.GetHigh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает MapView.GetHigh()
```

<a id="sym-1408286"></a>

## Chaos::Softs::FPBDFlatWeightMap::operator FSolverReal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 162 · function

```
Chaos::Softs::FPBDFlatWeightMap::operator FSolverReal() const
```

Границы Ctags · строки 162–162

```
162 Возвращает (FSolverReal)MapView
```

<a id="sym-1408287"></a>

## Chaos::Softs::FPBDFlatWeightMap::GetMapValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 165 · function

```
TConstArrayView<FSolverReal> Chaos::Softs::FPBDFlatWeightMap::GetMapValues() const
```

Возвращает результат MapView.GetMapValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает MapView.GetMapValues()
```

<a id="sym-1408288"></a>

## Chaos::Softs::FPBDFlatWeightMap::GetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 167 · function

```
FSolverReal Chaos::Softs::FPBDFlatWeightMap::GetValue(int32 Index) const
```

Возвращает результат MapView.GetValue с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает MapView.GetValue(Index)
```

<a id="sym-1408289"></a>

## Chaos::Softs::FPBDFlatWeightMap::ReorderIndicesAndShrink

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 170 · prototype

```
void Chaos::Softs::FPBDFlatWeightMap::ReorderIndicesAndShrink(const TArray<int32> & OrigToReorderedIndices,int32 NewNum)
```

[Разбор связанной реализации](symbols-1409.md#sym-1408296)

Комментарий исходника

```
Reorder Indices based on Constraint reordering.
```

<a id="sym-1408290"></a>

## Chaos::Softs::FPBDFlatWeightMap::ReorderIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 171 · function

```
void Chaos::Softs::FPBDFlatWeightMap::ReorderIndices(const TArray<int32> & OrigToReorderedIndices)
```

AST · строки 171–174

```
173 Возвращает ReorderIndicesAndShrink(OrigToReorderedIndices, MapValues.Num())
```

<a id="sym-1408291"></a>

## Chaos::Softs::FPBDFlatWeightMap::CalculateMapValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 177 · function

```
TArray<FSolverReal> Chaos::Softs::FPBDFlatWeightMap::CalculateMapValues(const TConstArrayView<FRealSingle> & Multipliers,int32 ParticleCount,const FSolverVec2 & MultiplierClampRange)
```

AST · строки 177–190

```
179 Объявляет — TArray<FSolverReal> Result;
180 Если (Multipliers.Num() == ParticleCount && ParticleCount > 0)
183   Вызывает Result.SetNumUninitialized(ParticleCount)
184   Цикл — for (int32 Index = 0; Index < ParticleCount; ++Index)
186     Записывает в Result[Index] значение FMath::Clamp(Multipliers[Index], MultiplierClampRange[0], MultiplierClampRange[1])
189 Возвращает Result
```

<a id="sym-1408292"></a>

## Chaos::Softs::FPBDFlatWeightMap::CalculateMapValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 193 · function

```
TArray<FSolverReal> Chaos::Softs::FPBDFlatWeightMap::CalculateMapValues(const TConstArrayView<FRealSingle> & Multipliers,const TConstArrayView<TVector<int32,Valence>> & Constraints,int32 ParticleOffset,int32 ParticleCount)
```

AST · строки 193–221

```
199 Объявляет — TArray<FSolverReal> Result;
200 Объявляет — const int32 ConstraintCount = Constraints.Num();
201 Если (Multipliers.Num() == ParticleCount && ParticleCount > 0 && ConstraintCount > 0)
204   Вызывает Result.SetNumUninitialized(ConstraintCount)
206   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintCount; ++ConstraintIndex)
208     Объявляет — const TVector<int32, Valence>& Constraint = Constraints[ConstraintIndex];
210     Объявляет — FSolverReal Weight = 0.f;
211     Цикл — for (int32 Index = 0; Index < Valence; ++Index)
213       Обновляет Weight операцией += с FMath::Clamp((FSolverReal)Multipliers[Constraint[Index] - ParticleOffset], (FSolverReal)0.f, (FSolverReal)1.f)
215     Обновляет Weight операцией /= с (FSolverReal)Valence
217     Записывает в Result[ConstraintIndex] значение Weight
220 Возвращает Result
```

<a id="sym-1408293"></a>

## Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 227 · function

```
Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers,int32 ParticleCount,const FSolverVec2 & MultiplierClampRange)
```

AST · строки 227–235

```
232 Инициализирует — : MapValues(CalculateMapValues(Multipliers, ParticleCount, MultiplierClampRange)) , MapView(InWeightedValue, TConstArrayView<FSolverReal>(MapValues), ParticleCount)
234 Пустое тело функции.
```

<a id="sym-1408294"></a>

## Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 237 · function

```
Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap(const FSolverVec2 & InWeightedValue,TArray<FRealSingle> && Multipliers)
```

AST · строки 237–242

```
240 Инициализирует — : MapValues(MoveTemp(Multipliers)) , MapView(InWeightedValue, MapValues, MapValues.Num())
242 Пустое тело функции.
```

<a id="sym-1408295"></a>

## Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 245 · function

```
Chaos::Softs::FPBDFlatWeightMap::FPBDFlatWeightMap(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers,const TConstArrayView<TVector<int32,Valence>> & Constraints,int32 ParticleOffset,int32 ParticleCount,typename TEnableIf<Valence>=2&& Valence<=4>::Type *)
```

AST · строки 245–255

```
252 Инициализирует — : MapValues(CalculateMapValues(Multipliers, Constraints, ParticleOffset, ParticleCount)) , MapView(InWeightedValue, TConstArrayView<FSolverReal>(MapValues), Constraints.Num())
254 Пустое тело функции.
```

<a id="sym-1408296"></a>

## Chaos::Softs::FPBDFlatWeightMap::ReorderIndicesAndShrink

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDFlatWeightMap.h, строка 257 · function

```
void Chaos::Softs::FPBDFlatWeightMap::ReorderIndicesAndShrink(const TArray<int32> & OrigToReorderedConstraintIndices,int32 NewNum)
```

AST · строки 257–278

```
259 Если (MapValues.Num() == OrigToReorderedConstraintIndices.Num())
261   Объявляет — TArray<FSolverReal> ReorderedValues;
262   Вызывает ReorderedValues.SetNumUninitialized(NewNum)
263   Цикл — for (int32 OrigConstraintIndex = 0; OrigConstraintIndex < OrigToReorderedConstraintIndices.Num(); ++OrigConstraintIndex)
265     Объявляет — const int32 ReorderedConstraintIndex = OrigToReorderedConstraintIndices[OrigConstraintIndex];
266     Если (ReorderedConstraintIndex != INDEX_NONE)
268       Записывает в ReorderedValues[ReorderedConstraintIndex] значение MapValues[OrigConstraintIndex]
271   Записывает в MapValues значение MoveTemp(ReorderedValues)
272   Вызывает MapView.SetMapValues(TConstArrayView<FSolverReal>(MapValues))
274 Иначе
276   Вызывает check(MapValues.Num() == 0)
```

<a id="sym-1408297"></a>

## Chaos::TPBDGeometryCollectionParticles::TPBDGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDGeometryCollectionParticles.h, строка 13 · function

```
Chaos::TPBDGeometryCollectionParticles::TPBDGeometryCollectionParticles()
```

AST · строки 13–17

```
14 Инициализирует — : TPBDRigidClusteredParticles<T, d>()
16 Вызывает InitHelper()
```

<a id="sym-1408298"></a>

## Chaos::TPBDGeometryCollectionParticles::TPBDGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDGeometryCollectionParticles.h, строка 18 · prototype

```
Chaos::TPBDGeometryCollectionParticles::TPBDGeometryCollectionParticles(const TPBDRigidClusteredParticles<T,d> & Other)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1408299"></a>

## Chaos::TPBDGeometryCollectionParticles::TPBDGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDGeometryCollectionParticles.h, строка 20 · function

```
Chaos::TPBDGeometryCollectionParticles::TPBDGeometryCollectionParticles(TPBDRigidClusteredParticles<T,d> && Other)
```

AST · строки 20–24

```
21 Инициализирует — : TPBDRigidClusteredParticles<T, d>(MoveTemp(Other))
23 Вызывает InitHelper()
```

<a id="sym-1408300"></a>

## Chaos::TPBDGeometryCollectionParticles::~TPBDGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDGeometryCollectionParticles.h, строка 25 · prototype

```
Chaos::TPBDGeometryCollectionParticles::~TPBDGeometryCollectionParticles()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408301"></a>

## Chaos::TPBDGeometryCollectionParticles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDGeometryCollectionParticles.h, строка 28 · function

```
const THandleType * Chaos::TPBDGeometryCollectionParticles::Handle(int32 Index) const
```

AST · строки 28–28

```
28 Возвращает static_cast<const THandleType*>(TGeometryParticles<T, d>::Handle(Index))
```

<a id="sym-1408302"></a>

## Chaos::TPBDGeometryCollectionParticles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDGeometryCollectionParticles.h, строка 29 · function

```
THandleType * Chaos::TPBDGeometryCollectionParticles::Handle(int32 Index)
```

AST · строки 29–29

```
29 Возвращает static_cast<THandleType*>(TGeometryParticles<T, d>::Handle(Index))
```

<a id="sym-1408303"></a>

## Chaos::TPBDGeometryCollectionParticles::InitHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDGeometryCollectionParticles.h, строка 32 · function

```
void Chaos::TPBDGeometryCollectionParticles::InitHelper()
```

Выполняет присваивание this->MParticleType из EParticleType::GeometryCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в this->MParticleType значение EParticleType::GeometryCollection
```

<a id="sym-1408304"></a>

## Chaos::FJointConstraint::FJointConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 44 · prototype

```
Chaos::FJointConstraint::FJointConstraint()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397569)

<a id="sym-1408305"></a>

## Chaos::FJointConstraint::~FJointConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 45 · prototype

```
Chaos::FJointConstraint::~FJointConstraint()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408306"></a>

## Chaos::FJointConstraint::GetJointSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 47 · function

```
const FPBDJointSettings & Chaos::FJointConstraint::GetJointSettings() const
```

Возвращает результат JointSettings.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает JointSettings.Read()
```

<a id="sym-1408307"></a>

## Chaos::FJointConstraint::SetJointSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 49 · prototype

```
void Chaos::FJointConstraint::SetJointSettings(const FPBDJointSettings & NewSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397570)

<a id="sym-1408308"></a>

## Chaos::FJointConstraint::SetKinematicEndPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 52 · prototype

```
void Chaos::FJointConstraint::SetKinematicEndPoint(FSingleParticlePhysicsProxy * InParticle,FPBDRigidsSolver * Solver)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397572)

Комментарий исходника

```
If we created particle to serve as kinematic endpoint, track so we can release later. This will add particle to solver.
```

<a id="sym-1408309"></a>

## Chaos::FJointConstraint::GetKinematicEndPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 54 · prototype

```
FSingleParticlePhysicsProxy * Chaos::FJointConstraint::GetKinematicEndPoint() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397573)

<a id="sym-1408310"></a>

## Chaos::FJointConstraint::SetLinearPositionDriveEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 61 · prototype

```
void Chaos::FJointConstraint::SetLinearPositionDriveEnabled(TVector<bool,3> Enabled)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397574)

<a id="sym-1408311"></a>

## Chaos::FJointConstraint::SetLinearVelocityDriveEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 63 · prototype

```
void Chaos::FJointConstraint::SetLinearVelocityDriveEnabled(TVector<bool,3> Enabled)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397575)

<a id="sym-1408312"></a>

## Chaos::FJointConstraint::GetOutputData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 77 · function

```
FOutputData & Chaos::FJointConstraint::GetOutputData()
```

Границы Ctags · строки 77–77

```
77 Возвращает Output
```

<a id="sym-1408313"></a>

## Chaos::FJointConstraint::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 79 · function

```
void Chaos::FJointConstraint::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 79–84

```
81 Вызывает JointProxies.SyncRemote(Manager, DataIdx, RemoteData)
82 Вызывает JointBodies.SyncRemote(Manager, DataIdx, RemoteData)
83 Вызывает JointSettings.SyncRemote(Manager, DataIdx, RemoteData)
```

<a id="sym-1408314"></a>

## Chaos::FJointConstraint::SetParticleProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 86 · prototype

```
void Chaos::FJointConstraint::SetParticleProxies(const FProxyBasePair & InJointParticles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397577)

<a id="sym-1408315"></a>

## Chaos::FJointConstraint::SetPhysicsBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 87 · prototype

```
void Chaos::FJointConstraint::SetPhysicsBodies(const FPhysicsObjectPair & InBodies)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397580)

<a id="sym-1408316"></a>

## Chaos::FJointConstraint::GetParticleProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 89 · function

```
const FProxyBasePair & Chaos::FJointConstraint::GetParticleProxies() const
```

Границы Ctags · строки 89–89

```
89 Возвращает JointProxies.Read().ParticleProxies
```

<a id="sym-1408317"></a>

## Chaos::FJointConstraint::GetPhysicsBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 90 · function

```
const FPhysicsObjectPair & Chaos::FJointConstraint::GetPhysicsBodies() const
```

Границы Ctags · строки 90–90

```
90 Возвращает JointBodies.Read().PhysicsBodies
```

<a id="sym-1408318"></a>

## Chaos::FJointConstraint::ReleaseKinematicEndPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintData.h, строка 94 · prototype

```
void Chaos::FJointConstraint::ReleaseKinematicEndPoint(FPBDRigidsSolver * Solver)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397576)

<a id="sym-1408319"></a>

## Chaos::FJointConstants::TwistAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 63 · function

```
const FVec3 Chaos::FJointConstants::TwistAxis()
```

Возвращает результат FVec3 с аргументами 1, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает FVec3(1, 0, 0)
```

<a id="sym-1408320"></a>

## Chaos::FJointConstants::Swing1Axis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 66 · function

```
const FVec3 Chaos::FJointConstants::Swing1Axis()
```

Возвращает результат FVec3 с аргументами 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает FVec3(0, 0, 1)
```

<a id="sym-1408321"></a>

## Chaos::FJointConstants::Swing2Axis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 69 · function

```
const FVec3 Chaos::FJointConstants::Swing2Axis()
```

Возвращает результат FVec3 с аргументами 0, 1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FVec3(0, 1, 0)
```

<a id="sym-1408322"></a>

## Chaos::FJointConstants::Axis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 72 · function

```
const FVec3 Chaos::FJointConstants::Axis(const EJointAngularConstraintIndex ConstraintIndex)
```

AST · строки 72–83

```
74 Выбор ветви — switch (ConstraintIndex)
76   Ветка EJointAngularConstraintIndex::Twist
77     Возвращает TwistAxis()
78   Ветка EJointAngularConstraintIndex::Swing1
79     Возвращает Swing1Axis()
80   Ветка EJointAngularConstraintIndex::Swing2
81     Возвращает Swing2Axis()
```

<a id="sym-1408323"></a>

## Chaos::FJointConstants::SwingAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 85 · function

```
const FVec3 Chaos::FJointConstants::SwingAxis(const EJointAngularConstraintIndex ConstraintIndex)
```

AST · строки 85–88

```
87 Возвращает (ConstraintIndex == EJointAngularConstraintIndex::Swing1) ? Swing1Axis() : Swing2Axis()
```

<a id="sym-1408324"></a>

## Chaos::FJointConstants::OtherSwingAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 90 · function

```
const FVec3 Chaos::FJointConstants::OtherSwingAxis(const EJointAngularConstraintIndex ConstraintIndex)
```

AST · строки 90–93

```
92 Возвращает (ConstraintIndex == EJointAngularConstraintIndex::Swing1) ? Swing2Axis() : Swing1Axis()
```

<a id="sym-1408325"></a>

## Chaos::FJointConstants::AxisIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 96 · function

```
const int32 Chaos::FJointConstants::AxisIndex(const EJointAngularConstraintIndex ConstraintIndex)
```

AST · строки 96–110

```
98 Если (ConstraintIndex == EJointAngularConstraintIndex::Twist)
100   Возвращает 0
102 Иначе
102   Если (ConstraintIndex == EJointAngularConstraintIndex::Swing1)
104     Возвращает 2
106   Иначе
108     Возвращает 1
```

<a id="sym-1408326"></a>

## Chaos::FPBDJointSettings::FPBDJointSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 116 · prototype

```
Chaos::FPBDJointSettings::FPBDJointSettings()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397690)

<a id="sym-1408327"></a>

## Chaos::FPBDJointSettings::Sanitize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 120 · prototype

```
void Chaos::FPBDJointSettings::Sanitize()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397691)

Комментарий исходника

```
Ensure that settings are consistent and within valid ranges. Should be called
whenever settings change.
```

<a id="sym-1408328"></a>

## Chaos::FPBDJointSettings::IsNearlyEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 123 · function

```
bool Chaos::FPBDJointSettings::IsNearlyEqual(const FPBDJointSettings & Other,FReal Leniency=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 123–126

```
125 Возвращает *this == Other
```

<a id="sym-1408329"></a>

## Chaos::FPBDJointSettings::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 128 · function

```
bool Chaos::FPBDJointSettings::operator ==(const FPBDJointSettings & Other) const
```

AST · строки 128–131

```
130 Возвращает !FMemory::Memcmp(this, &Other, sizeof(*this))
```

<a id="sym-1408330"></a>

## Chaos::FPBDJointSolverSettings::FPBDJointSolverSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 227 · prototype

```
Chaos::FPBDJointSolverSettings::FPBDJointSolverSettings()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397693)

<a id="sym-1408331"></a>

## Chaos::FPBDJointSolverSettings::FPBDJointSolverSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 229 · prototype

```
Chaos::FPBDJointSolverSettings::FPBDJointSolverSettings(const FPBDJointSolverSettings & InSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397694)

<a id="sym-1408332"></a>

## Chaos::FPBDJointSolverSettings::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintTypes.h, строка 231 · prototype

```
FPBDJointSolverSettings & Chaos::FPBDJointSolverSettings::operator =(const FPBDJointSolverSettings & Other)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397695)

<a id="sym-1408333"></a>

## Chaos::FPBDJointUtilities::GetSphericalAxisDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 16 · prototype

```
void Chaos::FPBDJointUtilities::GetSphericalAxisDelta(const FVec3 & X0,const FVec3 & X1,FVec3 & Axis,FReal & Delta)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397587)

<a id="sym-1408334"></a>

## Chaos::FPBDJointUtilities::GetCylindricalAxesDeltas

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 22 · prototype

```
void Chaos::FPBDJointUtilities::GetCylindricalAxesDeltas(const FRotation3 & R0,const FVec3 & X0,const FVec3 & X1,const int32 CylinderAxisIndex,FVec3 & CylinderAxis,FReal & CylinderDelta,FVec3 & RadialAxis,FReal & RadialDelta)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397588)

<a id="sym-1408335"></a>

## Chaos::FPBDJointUtilities::GetPlanarAxisDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 32 · prototype

```
void Chaos::FPBDJointUtilities::GetPlanarAxisDelta(const FRotation3 & R0,const FVec3 & X0,const FVec3 & X1,const int32 PlaneAxisIndex,FVec3 & Axis,FReal & Delta)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397589)

<a id="sym-1408336"></a>

## Chaos::FPBDJointUtilities::DecomposeSwingTwistLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 40 · prototype

```
void Chaos::FPBDJointUtilities::DecomposeSwingTwistLocal(const FRotation3 & R0,const FRotation3 & R1,FRotation3 & R01Swing,FRotation3 & R01Twist)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397590)

<a id="sym-1408337"></a>

## Chaos::FPBDJointUtilities::GetSwingTwistAngles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 46 · prototype

```
void Chaos::FPBDJointUtilities::GetSwingTwistAngles(const FRotation3 & R0,const FRotation3 & R1,FReal & TwistAngle,FReal & Swing1Angle,FReal & Swing2Angle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397591)

<a id="sym-1408338"></a>

## Chaos::FPBDJointUtilities::GetTwistAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 53 · prototype

```
FReal Chaos::FPBDJointUtilities::GetTwistAngle(const FRotation3 & InTwist)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397592)

<a id="sym-1408339"></a>

## Chaos::FPBDJointUtilities::GetTwistAxisAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 56 · prototype

```
void Chaos::FPBDJointUtilities::GetTwistAxisAngle(const FRotation3 & R0,const FRotation3 & R1,FVec3 & Axis,FReal & Angle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397593)

<a id="sym-1408340"></a>

## Chaos::FPBDJointUtilities::GetConeAxisAngleLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 62 · prototype

```
void Chaos::FPBDJointUtilities::GetConeAxisAngleLocal(const FRotation3 & R0,const FRotation3 & R1,const FReal AngleTolerance,FVec3 & AxisLocal,FReal & Angle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397594)

<a id="sym-1408341"></a>

## Chaos::FPBDJointUtilities::GetCircularConeAxisErrorLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 69 · prototype

```
void Chaos::FPBDJointUtilities::GetCircularConeAxisErrorLocal(const FRotation3 & R0,const FRotation3 & R1,const FReal SwingLimit,FVec3 & AxisLocal,FReal & Error)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397595)

<a id="sym-1408342"></a>

## Chaos::FPBDJointUtilities::GetEllipticalConeAxisErrorLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 76 · prototype

```
void Chaos::FPBDJointUtilities::GetEllipticalConeAxisErrorLocal(const FRotation3 & R0,const FRotation3 & R1,const FReal SwingLimitY,const FReal SwingLimitZ,FVec3 & AxisLocal,FReal & Error)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397596)

<a id="sym-1408343"></a>

## Chaos::FPBDJointUtilities::GetLockedSwingAxisAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 84 · prototype

```
void Chaos::FPBDJointUtilities::GetLockedSwingAxisAngle(const FRotation3 & R0,const FRotation3 & R1,const EJointAngularConstraintIndex SwingConstraintIndex,FVec3 & Axis,FReal & Angle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397597)

<a id="sym-1408344"></a>

## Chaos::FPBDJointUtilities::GetDualConeSwingAxisAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 91 · prototype

```
void Chaos::FPBDJointUtilities::GetDualConeSwingAxisAngle(const FRotation3 & R0,const FRotation3 & R1,const EJointAngularConstraintIndex SwingConstraintIndex,FVec3 & Axis,FReal & Angle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397598)

<a id="sym-1408345"></a>

## Chaos::FPBDJointUtilities::GetSwingAxisAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 98 · prototype

```
void Chaos::FPBDJointUtilities::GetSwingAxisAngle(const FRotation3 & R0,const FRotation3 & R1,const FReal AngleTolerance,const EJointAngularConstraintIndex SwingConstraintIndex,FVec3 & Axis,FReal & Angle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397599)

<a id="sym-1408346"></a>

## Chaos::FPBDJointUtilities::GetLockedRotationAxes

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 106 · prototype

```
void Chaos::FPBDJointUtilities::GetLockedRotationAxes(const FRotation3 & R0,const FRotation3 & R1,FVec3 & Axis0,FVec3 & Axis1,FVec3 & Axis2)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397600)

<a id="sym-1408347"></a>

## Chaos::FPBDJointUtilities::GetConeAngleLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 113 · prototype

```
FReal Chaos::FPBDJointUtilities::GetConeAngleLimit(const FPBDJointSettings & JointSettings,const FVec3 & SwingAxisLocal,const FReal SwingAngle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397601)

<a id="sym-1408348"></a>

## Chaos::FPBDJointUtilities::ConditionInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 124 · prototype

```
FVec3 Chaos::FPBDJointUtilities::ConditionInertia(const FVec3 & InI,const FReal MaxRatio)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397631)

Комментарий исходника

```
Increase the lower inertia components to ensure that the maximum ratio between any pair of elements is MaxRatio.

@param InI The input inertia.
@return An altered inertia so that the minimum element is at least MaxElement/MaxRatio.
```

<a id="sym-1408349"></a>

## Chaos::FPBDJointUtilities::ConditionParentInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 138 · prototype

```
FVec3 Chaos::FPBDJointUtilities::ConditionParentInertia(const FVec3 & IParent,const FVec3 & IChild,const FReal MinRatio)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397632)

Комментарий исходника

```
Increase the IParent inertia so that its largest component is at least MinRatio times the largest IChild component.
This is used to condition joint chains for more robust solving with low iteration counts or larger time steps.

@param IParent The input inertia.
@param IChild The input inertia.
@param OutIParent The output inertia.
@param MinRatio Parent inertia will be at least this multiple of child inertia
@return The max/min ratio of InI elements.
```

<a id="sym-1408350"></a>

## Chaos::FPBDJointUtilities::ConditionParentMass

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 143 · prototype

```
FReal Chaos::FPBDJointUtilities::ConditionParentMass(const FReal MParent,const FReal MChild,const FReal MinRatio)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397633)

<a id="sym-1408351"></a>

## Chaos::FPBDJointUtilities::ConditionInverseMassAndInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 148 · prototype

```
void Chaos::FPBDJointUtilities::ConditionInverseMassAndInertia(const FReal & InInvMParent,const FReal & InInvMChild,const FVec3 & InInvIParent,const FVec3 & InInvIChild,const FReal MinParentMassRatio,const FReal MaxInertiaRatio,FReal & OutInvMParent,FReal & OutInvMChild,FVec3 & OutInvIParent,FVec3 & OutInvIChild)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397634)

<a id="sym-1408352"></a>

## Chaos::FPBDJointUtilities::ConditionInverseMassAndInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 160 · prototype

```
void Chaos::FPBDJointUtilities::ConditionInverseMassAndInertia(FReal & InOutInvMParent,FReal & InOutInvMChild,FVec3 & InOutInvIParent,FVec3 & InOutInvIChild,const FReal MinParentMassRatio,const FReal MaxInertiaRatio)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397635)

<a id="sym-1408353"></a>

## Chaos::FPBDJointUtilities::GetSoftLinearLimitEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 168 · prototype

```
bool Chaos::FPBDJointUtilities::GetSoftLinearLimitEnabled(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397602)

<a id="sym-1408354"></a>

## Chaos::FPBDJointUtilities::GetSoftTwistLimitEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 172 · prototype

```
bool Chaos::FPBDJointUtilities::GetSoftTwistLimitEnabled(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397603)

<a id="sym-1408355"></a>

## Chaos::FPBDJointUtilities::GetSoftSwingLimitEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 176 · prototype

```
bool Chaos::FPBDJointUtilities::GetSoftSwingLimitEnabled(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397604)

<a id="sym-1408356"></a>

## Chaos::FPBDJointUtilities::GetLinearStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 180 · prototype

```
FReal Chaos::FPBDJointUtilities::GetLinearStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397605)

<a id="sym-1408357"></a>

## Chaos::FPBDJointUtilities::GetSoftLinearStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 184 · prototype

```
FReal Chaos::FPBDJointUtilities::GetSoftLinearStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397606)

<a id="sym-1408358"></a>

## Chaos::FPBDJointUtilities::GetSoftLinearDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 188 · prototype

```
FReal Chaos::FPBDJointUtilities::GetSoftLinearDamping(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397607)

<a id="sym-1408359"></a>

## Chaos::FPBDJointUtilities::GetTwistStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 192 · prototype

```
FReal Chaos::FPBDJointUtilities::GetTwistStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397608)

<a id="sym-1408360"></a>

## Chaos::FPBDJointUtilities::GetSoftTwistStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 196 · prototype

```
FReal Chaos::FPBDJointUtilities::GetSoftTwistStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397609)

<a id="sym-1408361"></a>

## Chaos::FPBDJointUtilities::GetSoftTwistDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 200 · prototype

```
FReal Chaos::FPBDJointUtilities::GetSoftTwistDamping(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397610)

<a id="sym-1408362"></a>

## Chaos::FPBDJointUtilities::GetSwingStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 204 · prototype

```
FReal Chaos::FPBDJointUtilities::GetSwingStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397611)

<a id="sym-1408363"></a>

## Chaos::FPBDJointUtilities::GetSoftSwingStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 208 · prototype

```
FReal Chaos::FPBDJointUtilities::GetSoftSwingStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397612)

<a id="sym-1408364"></a>

## Chaos::FPBDJointUtilities::GetSoftSwingDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 212 · prototype

```
FReal Chaos::FPBDJointUtilities::GetSoftSwingDamping(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397613)

<a id="sym-1408365"></a>

## Chaos::FPBDJointUtilities::GetLinearDriveStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 216 · prototype

```
FReal Chaos::FPBDJointUtilities::GetLinearDriveStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings,const int32 AxisIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397614)

<a id="sym-1408366"></a>

## Chaos::FPBDJointUtilities::GetLinearDriveDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 221 · prototype

```
FReal Chaos::FPBDJointUtilities::GetLinearDriveDamping(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings,const int32 AxisIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397615)

<a id="sym-1408367"></a>

## Chaos::FPBDJointUtilities::GetAngularTwistDriveStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 226 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularTwistDriveStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397616)

<a id="sym-1408368"></a>

## Chaos::FPBDJointUtilities::GetAngularTwistDriveDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 230 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularTwistDriveDamping(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397617)

<a id="sym-1408369"></a>

## Chaos::FPBDJointUtilities::GetAngularTwistDriveTorqueLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 234 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularTwistDriveTorqueLimit(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397618)

<a id="sym-1408370"></a>

## Chaos::FPBDJointUtilities::GetAngularSwingDriveStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 238 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularSwingDriveStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397619)

<a id="sym-1408371"></a>

## Chaos::FPBDJointUtilities::GetAngularSwingDriveDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 242 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularSwingDriveDamping(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397620)

<a id="sym-1408372"></a>

## Chaos::FPBDJointUtilities::GetAngularSwingDriveTorqueLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 246 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularSwingDriveTorqueLimit(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397621)

<a id="sym-1408373"></a>

## Chaos::FPBDJointUtilities::GetAngularSLerpDriveStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 250 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularSLerpDriveStiffness(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397622)

<a id="sym-1408374"></a>

## Chaos::FPBDJointUtilities::GetAngularSLerpDriveDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 254 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularSLerpDriveDamping(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397623)

<a id="sym-1408375"></a>

## Chaos::FPBDJointUtilities::GetLinearProjection

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 258 · prototype

```
FReal Chaos::FPBDJointUtilities::GetLinearProjection(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397624)

<a id="sym-1408376"></a>

## Chaos::FPBDJointUtilities::GetAngularProjection

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 262 · prototype

```
FReal Chaos::FPBDJointUtilities::GetAngularProjection(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397625)

<a id="sym-1408377"></a>

## Chaos::FPBDJointUtilities::GetLinearSoftAccelerationMode

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 266 · prototype

```
bool Chaos::FPBDJointUtilities::GetLinearSoftAccelerationMode(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397626)

<a id="sym-1408378"></a>

## Chaos::FPBDJointUtilities::GetAngularSoftAccelerationMode

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 270 · prototype

```
bool Chaos::FPBDJointUtilities::GetAngularSoftAccelerationMode(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397627)

<a id="sym-1408379"></a>

## Chaos::FPBDJointUtilities::GetLinearDriveAccelerationMode

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 274 · prototype

```
bool Chaos::FPBDJointUtilities::GetLinearDriveAccelerationMode(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397628)

<a id="sym-1408380"></a>

## Chaos::FPBDJointUtilities::GetAngularDriveAccelerationMode

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 278 · prototype

```
bool Chaos::FPBDJointUtilities::GetAngularDriveAccelerationMode(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397629)

<a id="sym-1408381"></a>

## Chaos::FPBDJointUtilities::GetShockPropagationInvMassScale

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 282 · prototype

```
FReal Chaos::FPBDJointUtilities::GetShockPropagationInvMassScale(const FPBDJointSolverSettings & SolverSettings,const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397630)

<a id="sym-1408382"></a>

## Chaos::FPBDJointUtilities::GetSphereLimitedPositionError

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 286 · prototype

```
FVec3 Chaos::FPBDJointUtilities::GetSphereLimitedPositionError(const FVec3 & CX,const FReal Radius)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397636)

<a id="sym-1408383"></a>

## Chaos::FPBDJointUtilities::GetCylinderLimitedPositionError

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 287 · prototype

```
FVec3 Chaos::FPBDJointUtilities::GetCylinderLimitedPositionError(const FVec3 & CX,const FVec3 & Axis,const FReal Limit,const EJointMotionType AxisMotion)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397637)

<a id="sym-1408384"></a>

## Chaos::FPBDJointUtilities::GetLineLimitedPositionError

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 288 · prototype

```
FVec3 Chaos::FPBDJointUtilities::GetLineLimitedPositionError(const FVec3 & CX,const FVec3 & Axis,const FReal Limit,const EJointMotionType AxisMotion)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397638)

<a id="sym-1408385"></a>

## Chaos::FPBDJointUtilities::GetLimitedPositionError

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 289 · prototype

```
FVec3 Chaos::FPBDJointUtilities::GetLimitedPositionError(const FPBDJointSettings & JointSettings,const FRotation3 & R0,const FVec3 & CX)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397639)

<a id="sym-1408386"></a>

## Chaos::FPBDJointUtilities::GetLinearIsFree

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraintUtilities.h, строка 290 · prototype

```
bool Chaos::FPBDJointUtilities::GetLinearIsFree(const FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397640)

<a id="sym-1408387"></a>

## Chaos::FPBDJointConstraintHandle::FPBDJointConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 33 · prototype

```
Chaos::FPBDJointConstraintHandle::FPBDJointConstraintHandle()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397641)

<a id="sym-1408388"></a>

## Chaos::FPBDJointConstraintHandle::FPBDJointConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 34 · prototype

```
Chaos::FPBDJointConstraintHandle::FPBDJointConstraintHandle(FConstraintContainer * InConstraintContainer,int32 InConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397642)

<a id="sym-1408389"></a>

## Chaos::FPBDJointConstraintHandle::SetConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 36 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetConstraintEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397689)

<a id="sym-1408390"></a>

## Chaos::FPBDJointConstraintHandle::CalculateConstraintSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 38 · prototype

```
void Chaos::FPBDJointConstraintHandle::CalculateConstraintSpace(FVec3 & OutXa,FMatrix33 & OutRa,FVec3 & OutXb,FMatrix33 & OutRb) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397643)

<a id="sym-1408391"></a>

## Chaos::FPBDJointConstraintHandle::IsConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 42 · prototype

```
bool Chaos::FPBDJointConstraintHandle::IsConstraintEnabled() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397654)

<a id="sym-1408392"></a>

## Chaos::FPBDJointConstraintHandle::IsConstraintBroken

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 43 · prototype

```
bool Chaos::FPBDJointConstraintHandle::IsConstraintBroken() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397647)

<a id="sym-1408393"></a>

## Chaos::FPBDJointConstraintHandle::IsConstraintBreaking

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 44 · prototype

```
bool Chaos::FPBDJointConstraintHandle::IsConstraintBreaking() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397648)

<a id="sym-1408394"></a>

## Chaos::FPBDJointConstraintHandle::ClearConstraintBreaking

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 45 · prototype

```
void Chaos::FPBDJointConstraintHandle::ClearConstraintBreaking()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397649)

<a id="sym-1408395"></a>

## Chaos::FPBDJointConstraintHandle::IsConstraintViolating

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 46 · prototype

```
bool Chaos::FPBDJointConstraintHandle::IsConstraintViolating() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397650)

<a id="sym-1408396"></a>

## Chaos::FPBDJointConstraintHandle::ClearConstraintViolating

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 47 · prototype

```
void Chaos::FPBDJointConstraintHandle::ClearConstraintViolating()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397651)

<a id="sym-1408397"></a>

## Chaos::FPBDJointConstraintHandle::IsDriveTargetChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 48 · prototype

```
bool Chaos::FPBDJointConstraintHandle::IsDriveTargetChanged() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397652)

<a id="sym-1408398"></a>

## Chaos::FPBDJointConstraintHandle::ClearDriveTargetChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 49 · prototype

```
void Chaos::FPBDJointConstraintHandle::ClearDriveTargetChanged()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397653)

<a id="sym-1408399"></a>

## Chaos::FPBDJointConstraintHandle::GetLinearImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 50 · prototype

```
FVec3 Chaos::FPBDJointConstraintHandle::GetLinearImpulse() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397655)

<a id="sym-1408400"></a>

## Chaos::FPBDJointConstraintHandle::GetAngularImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 51 · prototype

```
FVec3 Chaos::FPBDJointConstraintHandle::GetAngularImpulse() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397656)

<a id="sym-1408401"></a>

## Chaos::FPBDJointConstraintHandle::GetLinearViolation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 52 · prototype

```
float Chaos::FPBDJointConstraintHandle::GetLinearViolation() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397657)

<a id="sym-1408402"></a>

## Chaos::FPBDJointConstraintHandle::GetAngularViolation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 53 · prototype

```
float Chaos::FPBDJointConstraintHandle::GetAngularViolation() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397658)

<a id="sym-1408403"></a>

## Chaos::FPBDJointConstraintHandle::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 55 · prototype

```
const FPBDJointSettings & Chaos::FPBDJointConstraintHandle::GetSettings() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397685)

<a id="sym-1408404"></a>

## Chaos::FPBDJointConstraintHandle::GetJointSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 56 · function

```
const FPBDJointSettings & Chaos::FPBDJointConstraintHandle::GetJointSettings() const
```

Возвращает результат GetSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–56

```
56 Возвращает GetSettings()
```

<a id="sym-1408405"></a>

## Chaos::FPBDJointConstraintHandle::SetJointState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 58 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetJointState(const class FPBDJointState & NewState)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397686)

<a id="sym-1408406"></a>

## Chaos::FPBDJointConstraintHandle::SetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 63 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetSettings(const FPBDJointSettings & Settings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397687)

Комментарий исходника

```
Note that this is the "regular" way to change any settings, but note that if it results
in a change of state/mode there may be some overhead. For simple/numerical changes, it
may be faster to call one of the specific "Set" functions.
```

<a id="sym-1408407"></a>

## Chaos::FPBDJointConstraintHandle::SetParentConnectorLocation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 67 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetParentConnectorLocation(const FVec3 Location)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397666)

<a id="sym-1408408"></a>

## Chaos::FPBDJointConstraintHandle::SetParentConnectorRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 68 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetParentConnectorRotation(const FQuat Rotation)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397667)

<a id="sym-1408409"></a>

## Chaos::FPBDJointConstraintHandle::SetChildConnectorLocation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 69 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetChildConnectorLocation(const FVec3 Location)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397668)

<a id="sym-1408410"></a>

## Chaos::FPBDJointConstraintHandle::SetChildConnectorRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 70 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetChildConnectorRotation(const FQuat Rotation)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397669)

<a id="sym-1408411"></a>

## Chaos::FPBDJointConstraintHandle::SetLinearDrivePositionTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 72 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetLinearDrivePositionTarget(const FVec3 Target)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397670)

<a id="sym-1408412"></a>

## Chaos::FPBDJointConstraintHandle::SetAngularDrivePositionTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 73 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetAngularDrivePositionTarget(const FQuat Target)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397671)

<a id="sym-1408413"></a>

## Chaos::FPBDJointConstraintHandle::SetLinearDriveVelocityTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 75 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetLinearDriveVelocityTarget(const FVec3 Target)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397672)

<a id="sym-1408414"></a>

## Chaos::FPBDJointConstraintHandle::SetAngularDriveVelocityTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 76 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetAngularDriveVelocityTarget(const FVec3 Target)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397673)

<a id="sym-1408415"></a>

## Chaos::FPBDJointConstraintHandle::SetLinearDriveStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 78 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetLinearDriveStiffness(const FVec3 Stiffness)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397674)

<a id="sym-1408416"></a>

## Chaos::FPBDJointConstraintHandle::SetLinearDriveDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 79 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetLinearDriveDamping(const FVec3 Damping)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397675)

<a id="sym-1408417"></a>

## Chaos::FPBDJointConstraintHandle::SetLinearDriveMaxForce

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 80 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetLinearDriveMaxForce(const FVec3 MaxForce)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397676)

<a id="sym-1408418"></a>

## Chaos::FPBDJointConstraintHandle::SetLinearDriveForceMode

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 81 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetLinearDriveForceMode(EJointForceMode ForceMode)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397677)

<a id="sym-1408419"></a>

## Chaos::FPBDJointConstraintHandle::SetAngularDriveStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 83 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetAngularDriveStiffness(const FVec3 Stiffness)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397678)

<a id="sym-1408420"></a>

## Chaos::FPBDJointConstraintHandle::SetAngularDriveDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 84 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetAngularDriveDamping(const FVec3 Damping)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397679)

<a id="sym-1408421"></a>

## Chaos::FPBDJointConstraintHandle::SetAngularDriveMaxTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 85 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetAngularDriveMaxTorque(const FVec3 MaxTorque)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397680)

<a id="sym-1408422"></a>

## Chaos::FPBDJointConstraintHandle::SetAngularDriveForceMode

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 86 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetAngularDriveForceMode(EJointForceMode ForceMode)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397681)

<a id="sym-1408423"></a>

## Chaos::FPBDJointConstraintHandle::SetCollisionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 88 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetCollisionEnabled(const bool bCollisionEnabled)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397682)

<a id="sym-1408424"></a>

## Chaos::FPBDJointConstraintHandle::SetParentInvMassScale

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 89 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetParentInvMassScale(const FReal ParentInvMassScale)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397683)

<a id="sym-1408425"></a>

## Chaos::FPBDJointConstraintHandle::SetDriveParams

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 98 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetDriveParams(const FVec3 LinearStiffness,const FVec3 LinearDamping,const FVec3 MaxForce,const FVec3 AngularStiffness,const FVec3 AngularDamping,const FVec3 MaxTorque)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397684)

Комментарий исходника

```
This allows the most common drive parameters to be set in one call. Note that the 
individual drive elements will be enabled/disabled depending on the strength/damping
values passed in.

Angular values are passed in as (swing, twist, slerp)
```

<a id="sym-1408426"></a>

## Chaos::FPBDJointConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 102 · prototype

```
TVec2<FGeometryParticleHandle * > Chaos::FPBDJointConstraintHandle::GetConstrainedParticles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1408427"></a>

## Chaos::FPBDJointConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 104 · function

```
const FConstraintHandleTypeID & Chaos::FPBDJointConstraintHandle::StaticType()
```

Границы Ctags · строки 104–108

```
106 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FJointConstraintHandle"), &FIndexedConstraintHandle::StaticType());
107 Возвращает STypeID
```

<a id="sym-1408428"></a>

## Chaos::FPBDJointConstraintHandle::SyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 110 · prototype

```
ESyncState Chaos::FPBDJointConstraintHandle::SyncState() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397659)

<a id="sym-1408429"></a>

## Chaos::FPBDJointConstraintHandle::SetSyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 111 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetSyncState(ESyncState SyncState)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397660)

<a id="sym-1408430"></a>

## Chaos::FPBDJointConstraintHandle::SetEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 113 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetEnabledDuringResim(bool bEnabled)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397661)

<a id="sym-1408431"></a>

## Chaos::FPBDJointConstraintHandle::IsEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 114 · prototype

```
bool Chaos::FPBDJointConstraintHandle::IsEnabledDuringResim() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397662)

<a id="sym-1408432"></a>

## Chaos::FPBDJointConstraintHandle::ResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 115 · prototype

```
EResimType Chaos::FPBDJointConstraintHandle::ResimType() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397663)

<a id="sym-1408433"></a>

## Chaos::FPBDJointConstraintHandle::SetResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 116 · prototype

```
void Chaos::FPBDJointConstraintHandle::SetResimType(EResimType ResimType)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397664)

<a id="sym-1408434"></a>

## Chaos::FPBDJointConstraintHandle::GetConstraintIsland

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 119 · prototype

```
int32 Chaos::FPBDJointConstraintHandle::GetConstraintIsland() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397644)

<a id="sym-1408435"></a>

## Chaos::FPBDJointConstraintHandle::GetConstraintLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 121 · prototype

```
int32 Chaos::FPBDJointConstraintHandle::GetConstraintLevel() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397645)

<a id="sym-1408436"></a>

## Chaos::FPBDJointConstraintHandle::GetConstraintColor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 123 · prototype

```
int32 Chaos::FPBDJointConstraintHandle::GetConstraintColor() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397646)

<a id="sym-1408437"></a>

## Chaos::FPBDJointConstraintHandle::SetConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 125 · function

```
void Chaos::FPBDJointConstraintHandle::SetConstraintContainer(FPBDConstraintContainer * NewConstraintContainer)
```

Выполняет присваивание ConstraintContainer из NewConstraintContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в ConstraintContainer значение NewConstraintContainer
```

<a id="sym-1408438"></a>

## Chaos::FPBDJointConstraintHandle::IsInContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 126 · function

```
bool Chaos::FPBDJointConstraintHandle::IsInContainer(FPBDConstraintContainer * TestContainer)
```

Результат определяет оператор == для левого операнда TestContainer и правого операнда ConstraintContainer.

AST · строки 126–126

```
126 Возвращает TestContainer == ConstraintContainer
```

<a id="sym-1408439"></a>

## Chaos::FPBDJointConstraintHandle::GetConstraintSettingsInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 133 · prototype

```
FPBDJointSettings & Chaos::FPBDJointConstraintHandle::GetConstraintSettingsInternal()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397665)

Комментарий исходника

```
Our own direct access to the settings, to modify things that don't need to go through sanitize
```

<a id="sym-1408440"></a>

## Chaos::FPBDJointState::FPBDJointState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 145 · prototype

```
Chaos::FPBDJointState::FPBDJointState()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397692)

<a id="sym-1408441"></a>

## Chaos::FPBDJointConstraints::FPBDJointConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 177 · prototype

```
Chaos::FPBDJointConstraints::FPBDJointConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397696)

<a id="sym-1408442"></a>

## Chaos::FPBDJointConstraints::~FPBDJointConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 179 · prototype

```
Chaos::FPBDJointConstraints::~FPBDJointConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397697)

<a id="sym-1408443"></a>

## Chaos::FPBDJointConstraints::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 184 · prototype

```
const FPBDJointSolverSettings & Chaos::FPBDJointConstraints::GetSettings() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397700)

Комментарий исходника

```
Get the solver settings (used by TPBDJointContainerSolver)
```

<a id="sym-1408444"></a>

## Chaos::FPBDJointConstraints::SetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 189 · prototype

```
void Chaos::FPBDJointConstraints::SetSettings(const FPBDJointSolverSettings & InSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397701)

Комментарий исходника

```
Modify the solver settings
```

<a id="sym-1408445"></a>

## Chaos::FPBDJointConstraints::SetUseLinearJointSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 196 · function

```
void Chaos::FPBDJointConstraints::SetUseLinearJointSolver(const bool bInEnable)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1408446"></a>

## Chaos::FPBDJointConstraints::SetUseSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 201 · function

```
void Chaos::FPBDJointConstraints::SetUseSimd(const bool bInEnable)
```

Выполняет присваивание Settings.bUseSimd из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–201

```
201 Записывает в Settings.bUseSimd значение bInEnable
```

<a id="sym-1408447"></a>

## Chaos::FPBDJointConstraints::SetSortEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 206 · function

```
void Chaos::FPBDJointConstraints::SetSortEnabled(const bool bInEnable)
```

Выполняет присваивание Settings.bSortEnabled из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–206

```
206 Записывает в Settings.bSortEnabled значение bInEnable
```

<a id="sym-1408448"></a>

## Chaos::FPBDJointConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 211 · prototype

```
int32 Chaos::FPBDJointConstraints::NumConstraints() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397702)

Комментарий исходника

```
Get the number of constraints.
```

<a id="sym-1408449"></a>

## Chaos::FPBDJointConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 218 · prototype

```
FConstraintContainerHandle * Chaos::FPBDJointConstraints::AddConstraint(const FParticlePair & InConstrainedParticles,const FRigidTransform3 & WorldConstraintFrame)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397704)

Комментарий исходника

```
Add a constraint with particle-space constraint offsets.
@todo(chaos): clean up this set of functions (now that ConnectorTransforms is in the settings, calling AddConstraint then SetSettings leads 
to unexpected behaviour - overwriting the ConnectorTransforms with Identity)
```

<a id="sym-1408450"></a>

## Chaos::FPBDJointConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 219 · prototype

```
FConstraintContainerHandle * Chaos::FPBDJointConstraints::AddConstraint(const FParticlePair & InConstrainedParticles,const FTransformPair & ConnectorTransforms)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397705)

<a id="sym-1408451"></a>

## Chaos::FPBDJointConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 220 · prototype

```
FConstraintContainerHandle * Chaos::FPBDJointConstraints::AddConstraint(const FParticlePair & InConstrainedParticles,const FPBDJointSettings & InConstraintSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397706)

<a id="sym-1408452"></a>

## Chaos::FPBDJointConstraints::SetConstraintState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 222 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintState(int32 ConstraintIndex,const FPBDJointState & InState)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397707)

<a id="sym-1408453"></a>

## Chaos::FPBDJointConstraints::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 227 · prototype

```
void Chaos::FPBDJointConstraints::RemoveConstraint(int ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397708)

Комментарий исходника

```
Remove the specified constraint.
```

<a id="sym-1408454"></a>

## Chaos::FPBDJointConstraints::RemoveConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 228 · function

```
void Chaos::FPBDJointConstraints::RemoveConstraints(const TSet<TGeometryParticleHandle<FReal,3> * > & RemovedParticles)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1408455"></a>

## Chaos::FPBDJointConstraints::DisconnectConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 237 · prototype

```
void Chaos::FPBDJointConstraints::DisconnectConstraints(const TSet<TGeometryParticleHandle<FReal,3> * > & RemovedParticles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397709)

Комментарий исходника

```
Disconnect the constraints from the attached input particles. 
This will set the constrained Particle elements to nullptr and 
set the Enable flag to false.

The constraint is unuseable at this point and pending deletion.
```

<a id="sym-1408456"></a>

## Chaos::FPBDJointConstraints::IsConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 242 · prototype

```
bool Chaos::FPBDJointConstraints::IsConstraintEnabled(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397712)

Комментарий исходника

```
Whether the constraint is enabled
```

<a id="sym-1408457"></a>

## Chaos::FPBDJointConstraints::IsConstraintBroken

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 247 · prototype

```
bool Chaos::FPBDJointConstraints::IsConstraintBroken(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397713)

Комментарий исходника

```
Whether the constraint is broken
```

<a id="sym-1408458"></a>

## Chaos::FPBDJointConstraints::IsConstraintBreaking

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 252 · prototype

```
bool Chaos::FPBDJointConstraints::IsConstraintBreaking(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397714)

Комментарий исходника

```
Whether the constraint was broken this frame (transient flag for use by event system)
```

<a id="sym-1408459"></a>

## Chaos::FPBDJointConstraints::ClearConstraintBreaking

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 257 · prototype

```
void Chaos::FPBDJointConstraints::ClearConstraintBreaking(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397715)

Комментарий исходника

```
Clear the transient constraint braking state (called by event system when it has used the flag)
```

<a id="sym-1408460"></a>

## Chaos::FPBDJointConstraints::IsConstraintViolating

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 262 · prototype

```
bool Chaos::FPBDJointConstraints::IsConstraintViolating(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397716)

Комментарий исходника

```
Whether the constraint was violated beyond a threshold this frame (transient flag for use by event system)
```

<a id="sym-1408461"></a>

## Chaos::FPBDJointConstraints::ClearConstraintViolating

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 267 · prototype

```
void Chaos::FPBDJointConstraints::ClearConstraintViolating(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397717)

Комментарий исходника

```
Clear the transient constraint violation state (called by event system when it has used the flag)
```

<a id="sym-1408462"></a>

## Chaos::FPBDJointConstraints::IsDriveTargetChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 272 · prototype

```
bool Chaos::FPBDJointConstraints::IsDriveTargetChanged(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397718)

Комментарий исходника

```
Whether the drive target has changed
```

<a id="sym-1408463"></a>

## Chaos::FPBDJointConstraints::ClearDriveTargetChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 277 · prototype

```
void Chaos::FPBDJointConstraints::ClearDriveTargetChanged(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397719)

Комментарий исходника

```
Clear the drive target state
```

<a id="sym-1408464"></a>

## Chaos::FPBDJointConstraints::SetConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 282 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintEnabled(int32 ConstraintIndex,bool bEnabled)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397720)

Комментарий исходника

```
Enable or disable a constraints
```

<a id="sym-1408465"></a>

## Chaos::FPBDJointConstraints::SetDriveTargetChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 287 · prototype

```
void Chaos::FPBDJointConstraints::SetDriveTargetChanged(int32 ConstraintIndex,bool bTargetChanged)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397723)

Комментарий исходника

```
Set Drive Target Changed State
```

<a id="sym-1408466"></a>

## Chaos::FPBDJointConstraints::BreakConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 292 · prototype

```
void Chaos::FPBDJointConstraints::BreakConstraint(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397724)

Комментарий исходника

```
Force a constraints to break
```

<a id="sym-1408467"></a>

## Chaos::FPBDJointConstraints::FixConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 297 · prototype

```
void Chaos::FPBDJointConstraints::FixConstraint(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397725)

Комментарий исходника

```
Repair a broken constraints (does not adjust particle positions)
```

<a id="sym-1408468"></a>

## Chaos::FPBDJointConstraints::SetBreakCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 304 · prototype

```
void Chaos::FPBDJointConstraints::SetBreakCallback(const FJointBreakCallback & Callback)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397726)

Комментарий исходника

```
Set the break callback. This will be called once after the constraint solver phase on the \
tick when the constraint is broken. There is only one callback allowed - it is usually a 
method on the owner (e.g., the Evolution object) which will probably dispatch its own event.
```

<a id="sym-1408469"></a>

## Chaos::FPBDJointConstraints::ClearBreakCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 309 · prototype

```
void Chaos::FPBDJointConstraints::ClearBreakCallback()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397727)

Комментарий исходника

```
Remove the previously assigned break callback.
```

<a id="sym-1408470"></a>

## Chaos::FPBDJointConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 314 · function

```
FHandles & Chaos::FPBDJointConstraints::GetConstraintHandles()
```

Границы Ctags · строки 314–317

```
316 Возвращает Handles
```

<a id="sym-1408471"></a>

## Chaos::FPBDJointConstraints::GetConstConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 322 · function

```
const FHandles & Chaos::FPBDJointConstraints::GetConstConstraintHandles() const
```

Границы Ctags · строки 322–325

```
324 Возвращает Handles
```

<a id="sym-1408472"></a>

## Chaos::FPBDJointConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 330 · prototype

```
const FConstraintContainerHandle * Chaos::FPBDJointConstraints::GetConstraintHandle(int32 ConstraintIndex) const
```

Комментарий исходника

```
Get a joint constraint by index
```

<a id="sym-1408473"></a>

## Chaos::FPBDJointConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 335 · prototype

```
FConstraintContainerHandle * Chaos::FPBDJointConstraints::GetConstraintHandle(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397729)

Комментарий исходника

```
Get a joint constraint by index
```

<a id="sym-1408474"></a>

## Chaos::FPBDJointConstraints::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 340 · prototype

```
const FParticlePair & Chaos::FPBDJointConstraints::GetConstrainedParticles(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397730)

Комментарий исходника

```
Get the particles that are affected by the specified constraint.
```

<a id="sym-1408475"></a>

## Chaos::FPBDJointConstraints::GetConstraintSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 345 · prototype

```
const FPBDJointSettings & Chaos::FPBDJointConstraints::GetConstraintSettings(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397731)

Комментарий исходника

```
Get the settings for a joint constraint by index
```

<a id="sym-1408476"></a>

## Chaos::FPBDJointConstraints::SetConstraintSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 350 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintSettings(int32 ConstraintIndex,const FPBDJointSettings & InConstraintSettings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397732)

Комментарий исходника

```
Set the settings for a joint constraint by index
```

<a id="sym-1408477"></a>

## Chaos::FPBDJointConstraints::SetLinearDrivePositionTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 355 · prototype

```
void Chaos::FPBDJointConstraints::SetLinearDrivePositionTarget(int32 ConstraintIndex,FVec3 InLinearDrivePositionTarget)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397733)

Комментарий исходника

```
Set the linear drive target for a constraint by index
```

<a id="sym-1408478"></a>

## Chaos::FPBDJointConstraints::SetAngularDrivePositionTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 360 · prototype

```
void Chaos::FPBDJointConstraints::SetAngularDrivePositionTarget(int32 ConstraintIndex,FRotation3 InAngularDrivePositionTarget)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397734)

Комментарий исходника

```
Set the angular drive target for a constraint by index
```

<a id="sym-1408479"></a>

## Chaos::FPBDJointConstraints::SetUseLinearSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 365 · prototype

```
void Chaos::FPBDJointConstraints::SetUseLinearSolver(int32 ConstraintIndex,bool InbUseLinearSolver)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397735)

Комментарий исходника

```
Set the option to use linear solver for a constraint by index
```

<a id="sym-1408480"></a>

## Chaos::FPBDJointConstraints::GetConstraintLinearImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 370 · prototype

```
FVec3 Chaos::FPBDJointConstraints::GetConstraintLinearImpulse(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397739)

Комментарий исходника

```
The total linear impulse applied by the constraint
```

<a id="sym-1408481"></a>

## Chaos::FPBDJointConstraints::GetConstraintAngularImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 375 · prototype

```
FVec3 Chaos::FPBDJointConstraints::GetConstraintAngularImpulse(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397740)

Комментарий исходника

```
The total linear angular applied by the constraint
```

<a id="sym-1408482"></a>

## Chaos::FPBDJointConstraints::GetConstraintLinearViolation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 377 · prototype

```
float Chaos::FPBDJointConstraints::GetConstraintLinearViolation(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397741)

<a id="sym-1408483"></a>

## Chaos::FPBDJointConstraints::GetConstraintAngularViolation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 378 · prototype

```
float Chaos::FPBDJointConstraints::GetConstraintAngularViolation(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397742)

<a id="sym-1408484"></a>

## Chaos::FPBDJointConstraints::GetConstraintSyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 380 · prototype

```
ESyncState Chaos::FPBDJointConstraints::GetConstraintSyncState(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397743)

<a id="sym-1408485"></a>

## Chaos::FPBDJointConstraints::SetConstraintSyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 381 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintSyncState(int32 ConstraintIndex,ESyncState SyncState)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397744)

<a id="sym-1408486"></a>

## Chaos::FPBDJointConstraints::SetConstraintEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 383 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintEnabledDuringResim(int32 ConstraintIndex,bool bEnabled)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397745)

<a id="sym-1408487"></a>

## Chaos::FPBDJointConstraints::IsConstraintEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 385 · prototype

```
bool Chaos::FPBDJointConstraints::IsConstraintEnabledDuringResim(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397746)

<a id="sym-1408488"></a>

## Chaos::FPBDJointConstraints::GetConstraintResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 387 · prototype

```
EResimType Chaos::FPBDJointConstraints::GetConstraintResimType(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397747)

<a id="sym-1408489"></a>

## Chaos::FPBDJointConstraints::SetConstraintResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 388 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintResimType(int32 ConstraintIndex,EResimType ResimType)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397748)

<a id="sym-1408490"></a>

## Chaos::FPBDJointConstraints::CreateSceneSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 393 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FPBDJointConstraints::CreateSceneSolver(const int32 Priority)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397698)

Комментарий исходника

```

FConstraintContainer Implementation
```

<a id="sym-1408491"></a>

## Chaos::FPBDJointConstraints::CreateGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 394 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FPBDJointConstraints::CreateGroupSolver(const int32 Priority)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397699)

<a id="sym-1408492"></a>

## Chaos::FPBDJointConstraints::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 395 · function

```
int32 Chaos::FPBDJointConstraints::GetNumConstraints() const
```

Возвращает результат NumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает NumConstraints()
```

<a id="sym-1408493"></a>

## Chaos::FPBDJointConstraints::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 396 · function

```
void Chaos::FPBDJointConstraints::ResetConstraints()
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-1408494"></a>

## Chaos::FPBDJointConstraints::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 397 · prototype

```
void Chaos::FPBDJointConstraints::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397752)

<a id="sym-1408495"></a>

## Chaos::FPBDJointConstraints::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 398 · prototype

```
void Chaos::FPBDJointConstraints::PrepareTick()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397749)

<a id="sym-1408496"></a>

## Chaos::FPBDJointConstraints::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 399 · prototype

```
void Chaos::FPBDJointConstraints::UnprepareTick()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397750)

<a id="sym-1408497"></a>

## Chaos::FPBDJointConstraints::SetSolverResults

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 402 · prototype

```
void Chaos::FPBDJointConstraints::SetSolverResults(const int32 ConstraintIndex,const FVec3 & LinearImpulse,const FVec3 & AngularImpulse,const float LinearViolation,const float AngularViolation,const bool bIsBroken,const bool bIsViolating,const FSolverBody * SolverBody0,const FSolverBody * SolverBody1)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397753)

Комментарий исходника

```
Called by the joint solver at the end of the constraint solver phase
```

<a id="sym-1408498"></a>

## Chaos::FPBDJointConstraints::GetConstraintIsland

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 405 · prototype

```
int32 Chaos::FPBDJointConstraints::GetConstraintIsland(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397736)

Комментарий исходника

```
@todo(chaos): only needed for RBAN, and should be private or moved to the solver
```

<a id="sym-1408499"></a>

## Chaos::FPBDJointConstraints::GetConstraintLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 406 · prototype

```
int32 Chaos::FPBDJointConstraints::GetConstraintLevel(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397737)

<a id="sym-1408500"></a>

## Chaos::FPBDJointConstraints::GetConstraintColor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 407 · prototype

```
int32 Chaos::FPBDJointConstraints::GetConstraintColor(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397738)

<a id="sym-1408501"></a>

## Chaos::FPBDJointConstraints::MarkJointsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 411 · function

```
void Chaos::FPBDJointConstraints::MarkJointsDirty()
```

Выполняет присваивание bJointsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 411–411

```
411 Записывает в bJointsDirty значение true
```

<a id="sym-1408502"></a>

## Chaos::FPBDJointConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 415 · function

```
void Chaos::FPBDJointConstraints::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-1408503"></a>

## Chaos::FPBDJointConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 417 · function

```
void Chaos::FPBDJointConstraints::GatherInput(const FReal Dt)
```

AST · строки 417–417

```
417 Пустое тело функции.
```

<a id="sym-1408504"></a>

## Chaos::FPBDJointConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 419 · function

```
void Chaos::FPBDJointConstraints::ScatterOutput(const FReal Dt)
```

AST · строки 419–419

```
419 Пустое тело функции.
```

<a id="sym-1408505"></a>

## Chaos::FPBDJointConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 421 · function

```
void Chaos::FPBDJointConstraints::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 421–421

```
421 Пустое тело функции.
```

<a id="sym-1408506"></a>

## Chaos::FPBDJointConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 423 · function

```
void Chaos::FPBDJointConstraints::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 423–423

```
423 Пустое тело функции.
```

<a id="sym-1408507"></a>

## Chaos::FPBDJointConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 425 · function

```
void Chaos::FPBDJointConstraints::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 425–425

```
425 Пустое тело функции.
```

<a id="sym-1408508"></a>

## Chaos::FPBDJointConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 427 · function

```
void Chaos::FPBDJointConstraints::AddBodies(const TArrayView<int32> & ConstraintIndices,FSolverBodyContainer & SolverBodyContainer)
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-1408509"></a>

## Chaos::FPBDJointConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 429 · function

```
void Chaos::FPBDJointConstraints::GatherInput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

AST · строки 429–429

```
429 Пустое тело функции.
```

<a id="sym-1408510"></a>

## Chaos::FPBDJointConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 431 · function

```
void Chaos::FPBDJointConstraints::ScatterOutput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-1408511"></a>

## Chaos::FPBDJointConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 433 · function

```
void Chaos::FPBDJointConstraints::ApplyPositionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 433–433

```
433 Пустое тело функции.
```

<a id="sym-1408512"></a>

## Chaos::FPBDJointConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 435 · function

```
void Chaos::FPBDJointConstraints::ApplyVelocityConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-1408513"></a>

## Chaos::FPBDJointConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 437 · function

```
void Chaos::FPBDJointConstraints::ApplyProjectionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 437–437

```
437 Пустое тело функции.
```

<a id="sym-1408514"></a>

## Chaos::FPBDJointConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 439 · function

```
void Chaos::FPBDJointConstraints::GatherInput(const int32 ConstraintIndex,const FReal Dt)
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-1408515"></a>

## Chaos::FPBDJointConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 441 · function

```
void Chaos::FPBDJointConstraints::ScatterOutput(const int32 ConstraintIndex,const FReal Dt)
```

AST · строки 441–441

```
441 Пустое тело функции.
```

<a id="sym-1408516"></a>

## Chaos::FPBDJointConstraints::GetUseLinearSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 443 · function

```
bool Chaos::FPBDJointConstraints::GetUseLinearSolver()
```

AST · строки 443–443

```
443 Возвращает bUseLinearSolver
```

<a id="sym-1408517"></a>

## Chaos::FPBDJointConstraints::SetUseLinearSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 445 · function

```
void Chaos::FPBDJointConstraints::SetUseLinearSolver(const bool bUseLinearSolverIn)
```

Выполняет присваивание bUseLinearSolver из bUseLinearSolverIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 445–445

```
445 Записывает в bUseLinearSolver значение bUseLinearSolverIn
```

<a id="sym-1408518"></a>

## Chaos::FPBDJointConstraints::GetConstrainedParticleIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 452 · prototype

```
void Chaos::FPBDJointConstraints::GetConstrainedParticleIndices(const int32 ConstraintIndex,int32 & Index0,int32 & Index1) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397703)

<a id="sym-1408519"></a>

## Chaos::FPBDJointConstraints::CalculateConstraintSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 453 · prototype

```
void Chaos::FPBDJointConstraints::CalculateConstraintSpace(int32 ConstraintIndex,FVec3 & OutX0,FMatrix33 & OutR0,FVec3 & OutX1,FMatrix33 & OutR1) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397751)

<a id="sym-1408520"></a>

## Chaos::FPBDJointConstraints::ColorConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 455 · prototype

```
void Chaos::FPBDJointConstraints::ColorConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397756)

<a id="sym-1408521"></a>

## Chaos::FPBDJointConstraints::SortConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 456 · prototype

```
void Chaos::FPBDJointConstraints::SortConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397710)

<a id="sym-1408522"></a>

## Chaos::FPBDJointConstraints::ShouldBeInGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 458 · prototype

```
bool Chaos::FPBDJointConstraints::ShouldBeInGraph(const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397754)

<a id="sym-1408523"></a>

## Chaos::FPBDJointConstraints::ApplyPlasticityLimits

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 460 · prototype

```
void Chaos::FPBDJointConstraints::ApplyPlasticityLimits(const int32 ConstraintIndex,const FSolverBody & SolverBody0,const FSolverBody & SolverBody1)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397755)

<a id="sym-1408524"></a>

## Chaos::FPBDJointConstraints::SetConstraintBroken

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 462 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintBroken(int32 ConstraintIndex,bool bBroken)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397721)

<a id="sym-1408525"></a>

## Chaos::FPBDJointConstraints::SetConstraintBreaking

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 463 · prototype

```
void Chaos::FPBDJointConstraints::SetConstraintBreaking(int32 ConstraintIndex,bool bBreaking)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397722)

<a id="sym-1408526"></a>

## Chaos::FPBDJointCombinedConstraints::FPBDJointCombinedConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 483 · prototype

```
Chaos::FPBDJointCombinedConstraints::FPBDJointCombinedConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397757)

<a id="sym-1408527"></a>

## Chaos::FPBDJointCombinedConstraints::ConvertLinearConstraintToNonLinear

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 484 · prototype

```
void Chaos::FPBDJointCombinedConstraints::ConvertLinearConstraintToNonLinear(const int32 LinearConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397758)

<a id="sym-1408528"></a>

## Chaos::FPBDJointCombinedConstraints::ConvertNonLinearConstraintToLinear

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 485 · prototype

```
void Chaos::FPBDJointCombinedConstraints::ConvertNonLinearConstraintToLinear(const int32 NonLinearConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397759)

<a id="sym-1408529"></a>

## Chaos::FPBDJointCombinedConstraints::MergeLinearConstraintsIntoNonLinearConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 486 · prototype

```
void Chaos::FPBDJointCombinedConstraints::MergeLinearConstraintsIntoNonLinearConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397760)

<a id="sym-1408530"></a>

## Chaos::FPBDJointCombinedConstraints::MergeNonLinearConstraintsIntoLinearConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 487 · prototype

```
void Chaos::FPBDJointCombinedConstraints::MergeNonLinearConstraintsIntoLinearConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397761)

<a id="sym-1408531"></a>

## Chaos::FPBDJointCombinedConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDJointConstraints.h, строка 488 · function

```
int32 Chaos::FPBDJointCombinedConstraints::NumConstraints()
```

AST · строки 488–488

```
488 Возвращает LinearConstraints.NumConstraints() + NonLinearConstraints.NumConstraints()
```

<a id="sym-1408532"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::FPBDKinematicTriangleMeshCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 20 · function

```
Chaos::Softs::FPBDKinematicTriangleMeshCollisions::FPBDKinematicTriangleMeshCollisions(int32 InNumParticles,const FPBDFlatWeightMap & InThickness,const FPBDFlatWeightMap & InFrictionCoefficient,const FSolverReal InStiffness,const FSolverReal InColliderThickness)
```

AST · строки 20–33

```
25 Инициализирует — : NumParticles(InNumParticles) , Thickness(InThickness) , FrictionCoefficient(InFrictionCoefficient) , Stiffness(InStiffness) , ColliderThickness(InColliderThickness)
31 Вызывает check(!Thickness.HasWeightMap() || Thickness.Num() == NumParticles)
32 Вызывает check(!FrictionCoefficient.HasWeightMap() || FrictionCoefficient.Num() == NumParticles)
```

<a id="sym-1408533"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 35 · function

```
void Chaos::Softs::FPBDKinematicTriangleMeshCollisions::Reset()
```

AST · строки 35–40

```
37 Вызывает CollidingParticles.Reset()
38 Вызывает CollidingElements.Reset()
39 Вызывает Timers.Init(TMap<int32, FSolverReal>(), NumParticles)
```

<a id="sym-1408534"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 42 · function

```
void Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetGeometry(const FTriangleMesh & InTriangleMesh,const TConstArrayView<FSolverVec3> & InPositions,const TConstArrayView<FSolverVec3> & InVelocities,const FTriangleMesh::TSpatialHashType<FSolverReal> & InSpatialHash)
```

AST · строки 42–49

```
44 Записывает в TriangleMesh значение &InTriangleMesh
45 Записывает в Positions значение InPositions
46 Записывает в PAndInvM значение TConstArrayView<FPAndInvM>()
47 Записывает в Velocities значение InVelocities
48 Записывает в SpatialHash значение &InSpatialHash
```

<a id="sym-1408535"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 51 · function

```
void Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetGeometry(const FTriangleMesh & InTriangleMesh,const TConstArrayView<FSolverVec3> & InPositions,const TConstArrayView<FPAndInvM> & InPAndInvM,const TConstArrayView<FSolverVec3> & InVelocities,const FTriangleMesh::TSpatialHashType<FSolverReal> & InSpatialHash)
```

AST · строки 51–58

```
53 Записывает в TriangleMesh значение &InTriangleMesh
54 Записывает в Positions значение InPositions
55 Записывает в PAndInvM значение InPAndInvM
56 Записывает в Velocities значение InVelocities
57 Записывает в SpatialHash значение &InSpatialHash
```

<a id="sym-1408536"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 60 · function

```
void Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetStiffness(const FSolverReal InStiffness)
```

Выполняет присваивание Stiffness из InStiffness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в Stiffness значение InStiffness
```

<a id="sym-1408537"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetColliderThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 65 · function

```
void Chaos::Softs::FPBDKinematicTriangleMeshCollisions::SetColliderThickness(const FSolverReal InColliderThickness)
```

Выполняет присваивание ColliderThickness из InColliderThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в ColliderThickness значение InColliderThickness
```

<a id="sym-1408538"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 70 · prototype

```
void Chaos::Softs::FPBDKinematicTriangleMeshCollisions::Init(const FSolverParticlesRange & Particles,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397762)

<a id="sym-1408539"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 72 · prototype

```
void Chaos::Softs::FPBDKinematicTriangleMeshCollisions::Apply(FSolverParticlesRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397767)

<a id="sym-1408540"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetCollidingParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 74 · function

```
const TArray<int32> & Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetCollidingParticles() const
```

Границы Ctags · строки 74–74

```
74 Возвращает CollidingParticles
```

<a id="sym-1408541"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetCollidingElements

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 75 · function

```
const TArray<TVector<int32,MaxKinematicConnectionsPerPoint>> & Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetCollidingElements() const
```

Границы Ctags · строки 75–75

```
75 Возвращает CollidingElements
```

<a id="sym-1408542"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetTimers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 76 · function

```
const TArray<TMap<int32,FSolverReal>> & Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetTimers() const
```

Границы Ctags · строки 76–76

```
76 Возвращает Timers
```

<a id="sym-1408543"></a>

## Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 77 · function

```
const FTriangleMesh * Chaos::Softs::FPBDKinematicTriangleMeshCollisions::GetTriangleMesh() const
```

AST · строки 77–77

```
77 Возвращает TriangleMesh
```

<a id="sym-1408544"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisions::FPBDSkinnedTriangleMeshCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 104 · function

```
Chaos::Softs::FPBDSkinnedTriangleMeshCollisions::FPBDSkinnedTriangleMeshCollisions(int32 InNumParticles,const FSkinnedTriangleMeshPtr & InSkinnedTriangleMesh,const TArray<FSolverVec3> & InVelocities,const FPBDFlatWeightMap & InThickness,const FPBDFlatWeightMap & InFrictionCoefficient,const FSolverReal InColliderThickness)
```

AST · строки 104–120

```
111 Инициализирует — : FPBDKinematicTriangleMeshCollisions( InNumParticles, InThickness, InFrictionCoefficient, 1.f, InColliderThickness) , SkinnedTriangleMesh(InSkinnedTriangleMesh) , Velocities(InVelocities)
119 Пустое тело функции.
```

<a id="sym-1408545"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisions::SetGeometryAndInit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 122 · function

```
void Chaos::Softs::FPBDSkinnedTriangleMeshCollisions::SetGeometryAndInit(const FSolverParticlesRange & Particles,const FSolverReal Dt)
```

AST · строки 122–129

```
124 Если (SkinnedTriangleMesh)
126   Вызывает SetGeometry(SkinnedTriangleMesh->GetTriangleMesh(), SkinnedTriangleMesh->GetLocalPositions(), TConstArrayView<FSolverVec3>(Velocities), SkinnedTriangleMesh->GetSpatialHierarchy())
127   Вызывает Init(Particles, Dt)
```

<a id="sym-1408546"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::FPBDSkinnedTriangleMeshCollisionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 142 · function

```
Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::FPBDSkinnedTriangleMeshCollisionConstraints(int32 InNumParticles,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 142–160

```
145 Инициализирует — : NumParticles(InNumParticles) , ClothCollisionThickness(FSolverVec2::Max(FSolverVec2(GetWeightedFloatClothCollisionThickness(PropertyCollection, DefaultClothCollisionThickness)), FSolverVec2(0.f)), WeightMaps.FindRef(GetClothCollisionThicknessString(PropertyCollection, ClothCollisionThicknessName.ToString())), NumParticles) , FrictionCoefficient(FSolverVec2(GetWeightedFloatFrictionCoefficient(PropertyCollection, DefaultFrictionCoefficient)).ClampAxes(0.f, 1.f), WeightMaps.FindRef(GetFrictionCoefficientString(PropertyCollection, FrictionCoefficientName.ToString())), NumParticles) , CollisionThickness(GetCollisionThickness(PropertyCollection,1.f)) , bEnableSkinnedTriangleMeshCollisions(GetEnableSkinnedTriangleMeshCollisions(PropertyCollection, true)) , bUseSelfCollisionSubstepsForSkinnedTriangleMeshes(GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes(PropertyCollection, true)) , EnableSkinnedTriangleMeshCollisionsIndex(PropertyCollection) , UseSelfCollisionSubstepsForSkinnedTriangleMeshesIndex(PropertyCollection) , ClothCollisionThicknessIndex(PropertyCollection) , FrictionCoefficientIndex(PropertyCollection) , CollisionThicknessIndex(PropertyCollection)
160 Пустое тело функции.
```

<a id="sym-1408547"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::AddSkinnedTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 162 · function

```
void Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::AddSkinnedTriangleMesh(const FParticleRangeIndex & Index,const FSkinnedTriangleMeshPtr & SkinnedTriangleMesh,const TArray<FSolverVec3> & Velocities)
```

AST · строки 162–165

```
164 Вызывает Collisions.Emplace(Index, FPBDSkinnedTriangleMeshCollisions(NumParticles, SkinnedTriangleMesh, Velocities, ClothCollisionThickness, FrictionCoefficient, CollisionThickness))
```

<a id="sym-1408548"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 167 · function

```
void Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::Init(const FSolverParticlesRange & Particles,const FSolverReal Dt)
```

AST · строки 167–177

```
169 Если (!bEnableSkinnedTriangleMeshCollisions)
171   Завершает вызов без значения
173 Цикл — for (TMap<FParticleRangeIndex, FPBDSkinnedTriangleMeshCollisions>::TIterator Iter = Collisions.CreateIterator(); Iter; ++Iter)
175   Вызывает Iter.Value().SetGeometryAndInit(Particles, Dt)
```

<a id="sym-1408549"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 179 · function

```
void Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::Apply(FSolverParticlesRange & InParticles,const FSolverReal Dt) const
```

AST · строки 179–189

```
181 Если (!bEnableSkinnedTriangleMeshCollisions)
183   Завершает вызов без значения
185 Цикл — for (TMap<FParticleRangeIndex, FPBDSkinnedTriangleMeshCollisions>::TConstIterator Iter = Collisions.CreateConstIterator(); Iter; ++Iter)
187   Вызывает Iter.Value().Apply(InParticles, Dt)
```

<a id="sym-1408550"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 191 · function

```
void Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 191–237

```
194 Если (IsEnableSkinnedTriangleMeshCollisionsMutable(PropertyCollection))
196   Записывает в bEnableSkinnedTriangleMeshCollisions значение GetEnableSkinnedTriangleMeshCollisions(PropertyCollection)
198 Если (IsUseSelfCollisionSubstepsForSkinnedTriangleMeshesMutable(PropertyCollection))
200   Записывает в bUseSelfCollisionSubstepsForSkinnedTriangleMeshes значение GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes(PropertyCollection)
202 Если (IsClothCollisionThicknessMutable(PropertyCollection))
204   Объявляет — const FSolverVec2 WeightedValue = FSolverVec2::Max(FSolverVec2(GetWeightedFloatClothCollisionThickness(PropertyCollection)), FSolverVec2(0.f));
205   Если (IsClothCollisionThicknessStringDirty(PropertyCollection))
207     Объявляет — const FString& WeightMapName = GetClothCollisionThicknessString(PropertyCollection);
208     Записывает в ClothCollisionThickness значение FPBDFlatWeightMap(WeightedValue, WeightMaps.FindRef(WeightMapName), NumParticles)
210   Иначе
212     Вызывает ClothCollisionThickness.SetWeightedValue(WeightedValue)
216 Если (IsFrictionCoefficientMutable(PropertyCollection))
218   Объявляет — const FSolverVec2 WeightedValue = FSolverVec2(GetWeightedFloatFrictionCoefficient(PropertyCollection)).ClampAxes(0.f, 1.f);
219   Если (IsFrictionCoefficientStringDirty(PropertyCollection))
221     Объявляет — const FString& WeightMapName = GetFrictionCoefficientString(PropertyCollection);
222     Записывает в FrictionCoefficient значение FPBDFlatWeightMap(WeightedValue, WeightMaps.FindRef(WeightMapName), NumParticles)
224   Иначе
226     Вызывает FrictionCoefficient.SetWeightedValue(WeightedValue)
229 Если (IsCollisionThicknessMutable(PropertyCollection) && IsCollisionThicknessDirty(PropertyCollection))
231   Записывает в CollisionThickness значение FMath::Max(GetCollisionThickness(PropertyCollection), 0.f)
232   Цикл — for (TMap<FParticleRangeIndex, FPBDSkinnedTriangleMeshCollisions>::TIterator Iter = Collisions.CreateIterator(); Iter; ++Iter)
234     Вызывает Iter.Value().SetColliderThickness(CollisionThickness)
```

<a id="sym-1408551"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::OnCollisionRangeRemoved

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 239 · function

```
void Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::OnCollisionRangeRemoved(int32 CollisionRangeId)
```

AST · строки 239–248

```
241 Цикл — for (TMap<FParticleRangeIndex, FPBDSkinnedTriangleMeshCollisions>::TIterator Iter = Collisions.CreateIterator(); Iter; ++Iter)
243   Если (Iter.Key().RangeId == CollisionRangeId)
245     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1408552"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 250 · function

```
bool Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes() const
```

AST · строки 250–253

```
252 Возвращает bUseSelfCollisionSubstepsForSkinnedTriangleMeshes
```

<a id="sym-1408553"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 255 · function

```
bool Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::IsEnabled() const
```

AST · строки 255–258

```
257 Возвращает bEnableSkinnedTriangleMeshCollisions
```

<a id="sym-1408554"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::GetCollisionThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 260 · function

```
FSolverReal Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::GetCollisionThickness() const
```

AST · строки 260–263

```
262 Возвращает CollisionThickness
```

<a id="sym-1408555"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::GetMaxClothCollisionThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 265 · function

```
FSolverReal Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::GetMaxClothCollisionThickness() const
```

AST · строки 265–268

```
267 Возвращает FMath::Max(ClothCollisionThickness.GetLow(), ClothCollisionThickness.GetHigh())
```

<a id="sym-1408556"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 280 · prototype

```
Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(EnableSkinnedTriangleMeshCollisions,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408557"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 281 · prototype

```
Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UseSelfCollisionSubstepsForSkinnedTriangleMeshes,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408558"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 282 · prototype

```
Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(ClothCollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408559"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 283 · prototype

```
Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(FrictionCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408560"></a>

## Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDKinematicTriangleMeshCollisions.h, строка 284 · prototype

```
Chaos::Softs::FPBDSkinnedTriangleMeshCollisionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(CollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1408561"></a>

## Chaos::Softs::FPBDLongRangeConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 19 · function

```
bool Chaos::Softs::FPBDLongRangeConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsTetherStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает IsTetherStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1408562"></a>

## Chaos::Softs::FPBDLongRangeConstraints::FPBDLongRangeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 24 · function

```
Chaos::Softs::FPBDLongRangeConstraints::FPBDLongRangeConstraints(const FSolverParticlesRange & Particles,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & InTethers,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,FSolverReal MeshScale)
```

AST · строки 24–41

```
30 Инициализирует — : FPBDLongRangeConstraintsBase( Particles, InTethers, WeightMaps.FindRef(GetTetherStiffnessString(PropertyCollection, TetherStiffnessName.ToString())), WeightMaps.FindRef(GetTetherScaleString(PropertyCollection, TetherScaleName.ToString())), FSolverVec2(GetWeightedFloatTetherStiffness(PropertyCollection, 1.f)), FSolverVec2(GetWeightedFloatTetherScale(PropertyCollection, 1.f)), // Scale clamping done in constructor FPBDStiffness::DefaultPBDMaxStiffness, MeshScale) , TetherStiffnessIndex(PropertyCollection) , TetherScaleIndex(PropertyCollection)
41 Пустое тело функции.
```

<a id="sym-1408563"></a>

## Chaos::Softs::FPBDLongRangeConstraints::FPBDLongRangeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 43 · function

```
Chaos::Softs::FPBDLongRangeConstraints::FPBDLongRangeConstraints(const FSolverParticles & Particles,const int32 InParticleOffset,const int32 InParticleCount,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & InTethers,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,FSolverReal MeshScale)
```

AST · строки 43–64

```
51 Инициализирует — : FPBDLongRangeConstraintsBase( Particles, InParticleOffset, InParticleCount, InTethers, WeightMaps.FindRef(GetTetherStiffnessString(PropertyCollection, TetherStiffnessName.ToString())), WeightMaps.FindRef(GetTetherScaleString(PropertyCollection, TetherScaleName.ToString())), FSolverVec2(GetWeightedFloatTetherStiffness(PropertyCollection, 1.f)), FSolverVec2(GetWeightedFloatTetherScale(PropertyCollection, 1.f)), // Scale clamping done in constructor FPBDStiffness::DefaultPBDMaxStiffness, MeshScale) , TetherStiffnessIndex(PropertyCollection) , TetherScaleIndex(PropertyCollection)
64 Пустое тело функции.
```

<a id="sym-1408564"></a>

## Chaos::Softs::FPBDLongRangeConstraints::FPBDLongRangeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 66 · function

```
Chaos::Softs::FPBDLongRangeConstraints::FPBDLongRangeConstraints(const FSolverParticles & Particles,const int32 InParticleOffset,const int32 InParticleCount,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & InTethers,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & ScaleMultipliers,const FSolverVec2 & InStiffness=FSolverVec2::UnitVector,const FSolverVec2 & InScale=FSolverVec2::UnitVector,FSolverReal MeshScale=(FSolverReal)1.)
```

AST · строки 66–88

```
76 Инициализирует — : FPBDLongRangeConstraintsBase( Particles, InParticleOffset, InParticleCount, InTethers, StiffnessMultipliers, ScaleMultipliers, InStiffness, InScale, MeshScale) , TetherStiffnessIndex(ForceInit) , TetherScaleIndex(ForceInit)
88 Пустое тело функции.
```

<a id="sym-1408565"></a>

## Chaos::Softs::FPBDLongRangeConstraints::~FPBDLongRangeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 90 · prototype

```
Chaos::Softs::FPBDLongRangeConstraints::~FPBDLongRangeConstraints()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408566"></a>

## Chaos::Softs::FPBDLongRangeConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 94 · prototype

```
void Chaos::Softs::FPBDLongRangeConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397768)

<a id="sym-1408567"></a>

## Chaos::Softs::FPBDLongRangeConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 100 · prototype

```
void Chaos::Softs::FPBDLongRangeConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397769)

<a id="sym-1408568"></a>

## Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 102 · prototype

```
Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(TetherStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408569"></a>

## Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 103 · prototype

```
Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(TetherScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1408570"></a>

## Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 114 · prototype

```
Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(TetherStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1408571"></a>

## Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraints.h, строка 115 · prototype

```
Chaos::Softs::FPBDLongRangeConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(TetherScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1408572"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::UE_NONCOPYABLE

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 19 · prototype

```
Chaos::Softs::FPBDLongRangeConstraintsBase::UE_NONCOPYABLE(FPBDLongRangeConstraintsBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1408573"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::FPBDLongRangeConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 26 · prototype

```
Chaos::Softs::FPBDLongRangeConstraintsBase::FPBDLongRangeConstraintsBase(const FSolverParticlesRange & Particles,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & InTethers,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & ScaleMultipliers,const FSolverVec2 & InStiffness=FSolverVec2::UnitVector,const FSolverVec2 & InScale=FSolverVec2::UnitVector,FSolverReal MaxStiffness=FPBDStiffness::DefaultPBDMaxStiffness,FSolverReal MeshScale=(FSolverReal)1.)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397775)

<a id="sym-1408574"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::FPBDLongRangeConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 36 · prototype

```
Chaos::Softs::FPBDLongRangeConstraintsBase::FPBDLongRangeConstraintsBase(const FSolverParticles & Particles,const int32 InParticleOffset,const int32 InParticleCount,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & InTethers,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & ScaleMultipliers,const FSolverVec2 & InStiffness=FSolverVec2::UnitVector,const FSolverVec2 & InScale=FSolverVec2::UnitVector,FSolverReal MaxStiffness=FPBDStiffness::DefaultPBDMaxStiffness,FSolverReal MeshScale=(FSolverReal)1.)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397776)

<a id="sym-1408575"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::~FPBDLongRangeConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 49 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::Softs::FPBDLongRangeConstraintsBase::~FPBDLongRangeConstraintsBase()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408576"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 53 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSolverVec2 Chaos::Softs::FPBDLongRangeConstraintsBase::GetStiffness() const
```

Возвращает результат Stiffness.GetWeightedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Stiffness.GetWeightedValue()
```

<a id="sym-1408577"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 56 · function

```
void Chaos::Softs::FPBDLongRangeConstraintsBase::SetProperties(const FSolverVec2 & InStiffness,const FSolverVec2 & InTetherScale,FSolverReal MeshScale=(FSolverReal)1.)
```

AST · строки 56–60

```
58 Вызывает Stiffness.SetWeightedValue(InStiffness)
59 Вызывает TetherScale.SetWeightedValue(InTetherScale.ClampAxes(MinTetherScale, MaxTetherScale) * MeshScale)
```

<a id="sym-1408578"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 63 · function

```
void Chaos::Softs::FPBDLongRangeConstraintsBase::ApplyProperties(const FSolverReal Dt,const int32 NumIterations)
```

AST · строки 63–67

```
65 Вызывает Stiffness.ApplyPBDValues(Dt, NumIterations)
66 Вызывает TetherScale.ApplyValues()
```

<a id="sym-1408579"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetTethers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 70 · function

```
const TArray<TConstArrayView<FTether>> & Chaos::Softs::FPBDLongRangeConstraintsBase::GetTethers() const
```

Границы Ctags · строки 70–70

```
70 Возвращает Tethers
```

<a id="sym-1408580"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 73 · function

```
int32 Chaos::Softs::FPBDLongRangeConstraintsBase::GetStartIndex(const FTether & Tether) const
```

AST · строки 73–73

```
73 Возвращает Tether.Get<0>()
```

<a id="sym-1408581"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetStartParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 76 · function

```
int32 Chaos::Softs::FPBDLongRangeConstraintsBase::GetStartParticle(const FTether & Tether) const
```

AST · строки 76–76

```
76 Возвращает GetStartIndex(Tether) + ParticleOffset
```

<a id="sym-1408582"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetEndIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 79 · function

```
int32 Chaos::Softs::FPBDLongRangeConstraintsBase::GetEndIndex(const FTether & Tether) const
```

AST · строки 79–79

```
79 Возвращает Tether.Get<1>()
```

<a id="sym-1408583"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetEndParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 82 · function

```
int32 Chaos::Softs::FPBDLongRangeConstraintsBase::GetEndParticle(const FTether & Tether) const
```

AST · строки 82–82

```
82 Возвращает GetEndIndex(Tether) + ParticleOffset
```

<a id="sym-1408584"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetRefLength

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 85 · function

```
FSolverReal Chaos::Softs::FPBDLongRangeConstraintsBase::GetRefLength(const FTether & Tether) const
```

AST · строки 85–85

```
85 Возвращает (FSolverReal)Tether.Get<2>()
```

<a id="sym-1408585"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetScale

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 88 · function

```
FSolverReal Chaos::Softs::FPBDLongRangeConstraintsBase::GetScale(const FTether & Tether) const
```

AST · строки 88–88

```
88 Возвращает TetherScale.HasWeightMap() ? TetherScale[GetEndIndex(Tether)] : (FSolverReal)TetherScale
```

<a id="sym-1408586"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetTargetLength

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 91 · function

```
FSolverReal Chaos::Softs::FPBDLongRangeConstraintsBase::GetTargetLength(const FTether & Tether) const
```

AST · строки 91–91

```
91 Возвращает GetRefLength(Tether) * GetScale(Tether)
```

<a id="sym-1408587"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetMinParallelBatchSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 95 · prototype

```
int32 Chaos::Softs::FPBDLongRangeConstraintsBase::GetMinParallelBatchSize()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397774)

Комментарий исходника

```
Return the minimum number of long range tethers in a batch to process in parallel
```

<a id="sym-1408588"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 99 · function

```
FSolverVec3 Chaos::Softs::FPBDLongRangeConstraintsBase::GetDelta(const SolverParticlesOrRange & Particles,const FTether & Tether,const FSolverReal InScale) const
```

AST · строки 99–110

```
101 Объявляет — const int32 Start = GetStartParticle(Tether);
102 Объявляет — const int32 End = GetEndParticle(Tether);
103 Объявляет — const FSolverReal TargetLength = GetRefLength(Tether) * InScale;
104 Вызывает checkSlow(Particles.InvM(Start) == (FSolverReal)0.)
105 Вызывает checkSlow(Particles.InvM(End) > (FSolverReal)0.)
106 Объявляет — FSolverVec3 Direction = Particles.P(Start) - Particles.P(End);
107 Объявляет — const FSolverReal Length = Direction.SafeNormalize();
108 Объявляет — const FSolverReal Offset = Length - TargetLength;
109 Возвращает Offset < (FSolverReal)0. ? FSolverVec3((FSolverReal)0.) : Offset * Direction
```

<a id="sym-1408589"></a>

## Chaos::Softs::FPBDLongRangeConstraintsBase::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDLongRangeConstraintsBase.h, строка 114 · function

```
void Chaos::Softs::FPBDLongRangeConstraintsBase::GetDelta(const SolverParticlesOrRange & Particles,const FTether & Tether,const FSolverReal InScale,FSolverVec3 & OutDirection,FSolverReal & OutOffset) const
```

AST · строки 114–124

```
116 Объявляет — const int32 Start = GetStartParticle(Tether);
117 Объявляет — const int32 End = GetEndParticle(Tether);
118 Объявляет — const FSolverReal TargetLength = GetRefLength(Tether) * InScale;
119 Вызывает checkSlow(Particles.InvM(Start) == (FSolverReal)0.)
120 Вызывает checkSlow(Particles.InvM(End) > (FSolverReal)0.)
121 Записывает в OutDirection значение Particles.P(Start) - Particles.P(End)
122 Объявляет — const FSolverReal Length = OutDirection.SafeNormalize();
123 Записывает в OutOffset значение FMath::Max((FSolverReal)0., Length - TargetLength)
```

<a id="sym-1408590"></a>

## Chaos::FPBDNullConstraint::FPBDNullConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 23 · function

```
Chaos::FPBDNullConstraint::FPBDNullConstraint(const TVec2<FGeometryParticleHandle * > & InConstrainedParticles)
```

AST · строки 23–28

```
24 Инициализирует — : ConstrainedParticles(InConstrainedParticles) , bEnabled(true) , bSleeping(false)
27 Пустое тело функции.
```

<a id="sym-1408591"></a>

## Chaos::FPBDNullConstraints::FPBDNullConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 43 · prototype

```
Chaos::FPBDNullConstraints::FPBDNullConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397777)

<a id="sym-1408592"></a>

## Chaos::FPBDNullConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 45 · function

```
int32 Chaos::FPBDNullConstraints::NumConstraints() const
```

Возвращает результат Constraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Constraints.Num()
```

<a id="sym-1408593"></a>

## Chaos::FPBDNullConstraints::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 47 · function

```
FPBDNullConstraint & Chaos::FPBDNullConstraints::GetConstraint(const int32 ConstraintIndex)
```

Возвращает результат индексирования Constraints значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Constraints.

Границы Ctags · строки 47–50

```
49 Возвращает Constraints[ConstraintIndex]
```

<a id="sym-1408594"></a>

## Chaos::FPBDNullConstraints::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 52 · function

```
const FPBDNullConstraint & Chaos::FPBDNullConstraints::GetConstraint(const int32 ConstraintIndex) const
```

Возвращает результат индексирования Constraints значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Constraints.

Границы Ctags · строки 52–55

```
54 Возвращает Constraints[ConstraintIndex]
```

<a id="sym-1408595"></a>

## Chaos::FPBDNullConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 57 · prototype

```
FPBDNullConstraintHandle * Chaos::FPBDNullConstraints::AddConstraint(const TVec2<FGeometryParticleHandle * > & InConstraintedParticles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397778)

<a id="sym-1408596"></a>

## Chaos::FPBDNullConstraints::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 59 · function

```
FParticlePair Chaos::FPBDNullConstraints::GetConstrainedParticles(int32 ConstraintIndex) const
```

AST · строки 59–62

```
61 Возвращает Constraints[ConstraintIndex].ConstrainedParticles
```

<a id="sym-1408597"></a>

## Chaos::FPBDNullConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 64 · function

```
TArray<FPBDNullConstraintHandle * > & Chaos::FPBDNullConstraints::GetConstraintHandles()
```

Границы Ctags · строки 64–67

```
66 Возвращает Handles
```

<a id="sym-1408598"></a>

## Chaos::FPBDNullConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 69 · function

```
const TArray<FPBDNullConstraintHandle * > & Chaos::FPBDNullConstraints::GetConstraintHandles() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Handles
```

<a id="sym-1408599"></a>

## Chaos::FPBDNullConstraints::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 77 · function

```
int32 Chaos::FPBDNullConstraints::GetNumConstraints() const
```

Возвращает результат NumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает NumConstraints()
```

<a id="sym-1408600"></a>

## Chaos::FPBDNullConstraints::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 78 · function

```
void Chaos::FPBDNullConstraints::ResetConstraints()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1408601"></a>

## Chaos::FPBDNullConstraints::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 79 · prototype

```
void Chaos::FPBDNullConstraints::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397779)

<a id="sym-1408602"></a>

## Chaos::FPBDNullConstraints::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 80 · function

```
void Chaos::FPBDNullConstraints::PrepareTick()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1408603"></a>

## Chaos::FPBDNullConstraints::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 81 · function

```
void Chaos::FPBDNullConstraints::UnprepareTick()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1408604"></a>

## Chaos::FPBDNullConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 86 · function

```
void Chaos::FPBDNullConstraints::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1408605"></a>

## Chaos::FPBDNullConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 87 · function

```
void Chaos::FPBDNullConstraints::GatherInput(const FReal Dt)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1408606"></a>

## Chaos::FPBDNullConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 88 · function

```
void Chaos::FPBDNullConstraints::ScatterOutput(const FReal Dt)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1408607"></a>

## Chaos::FPBDNullConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 89 · function

```
void Chaos::FPBDNullConstraints::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1408608"></a>

## Chaos::FPBDNullConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 90 · function

```
void Chaos::FPBDNullConstraints::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1408609"></a>

## Chaos::FPBDNullConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 91 · function

```
void Chaos::FPBDNullConstraints::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1408610"></a>

## Chaos::FPBDNullConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 96 · function

```
void Chaos::FPBDNullConstraints::AddBodies(const TArrayView<int32> & ConstraintIndices,FSolverBodyContainer & SolverBodyContainer)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1408611"></a>

## Chaos::FPBDNullConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 97 · function

```
void Chaos::FPBDNullConstraints::GatherInput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1408612"></a>

## Chaos::FPBDNullConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 98 · function

```
void Chaos::FPBDNullConstraints::ScatterOutput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1408613"></a>

## Chaos::FPBDNullConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 99 · function

```
void Chaos::FPBDNullConstraints::ApplyPositionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1408614"></a>

## Chaos::FPBDNullConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 100 · function

```
void Chaos::FPBDNullConstraints::ApplyVelocityConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1408615"></a>

## Chaos::FPBDNullConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 101 · function

```
void Chaos::FPBDNullConstraints::ApplyProjectionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1408616"></a>

## Chaos::FPBDNullConstraintHandle::FPBDNullConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 111 · function

```
Chaos::FPBDNullConstraintHandle::FPBDNullConstraintHandle(FPBDNullConstraints * InConstraintContainer,int32 ConstraintIndex)
```

AST · строки 111–114

```
112 Инициализирует — : TIndexedContainerConstraintHandle<FPBDNullConstraints>(InConstraintContainer, ConstraintIndex)
113 Пустое тело функции.
```

<a id="sym-1408617"></a>

## Chaos::FPBDNullConstraintHandle::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 116 · function

```
void Chaos::FPBDNullConstraintHandle::SetEnabled(bool bInEnabled)
```

AST · строки 116–119

```
118 Записывает в ConcreteContainer()->GetConstraint(GetConstraintIndex()).bEnabled значение bInEnabled
```

<a id="sym-1408618"></a>

## Chaos::FPBDNullConstraintHandle::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 121 · function

```
bool Chaos::FPBDNullConstraintHandle::IsEnabled() const
```

AST · строки 121–124

```
123 Возвращает ConcreteContainer()->GetConstraint(GetConstraintIndex()).bEnabled
```

<a id="sym-1408619"></a>

## Chaos::FPBDNullConstraintHandle::SetIsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 126 · function

```
void Chaos::FPBDNullConstraintHandle::SetIsSleeping(bool bInIsSleeping)
```

AST · строки 126–129

```
128 Записывает в ConcreteContainer()->GetConstraint(GetConstraintIndex()).bSleeping значение bInIsSleeping
```

<a id="sym-1408620"></a>

## Chaos::FPBDNullConstraintHandle::IsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 131 · function

```
bool Chaos::FPBDNullConstraintHandle::IsSleeping() const
```

AST · строки 131–134

```
133 Возвращает ConcreteContainer()->GetConstraint(GetConstraintIndex()).bSleeping
```

<a id="sym-1408621"></a>

## Chaos::FPBDNullConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 136 · function

```
FParticlePair Chaos::FPBDNullConstraintHandle::GetConstrainedParticles() const
```

AST · строки 136–139

```
138 Возвращает ConcreteContainer()->GetConstrainedParticles(GetConstraintIndex())
```

<a id="sym-1408622"></a>

## Chaos::FPBDNullConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDNullConstraints.h, строка 141 · function

```
const FConstraintHandleTypeID & Chaos::FPBDNullConstraintHandle::StaticType()
```

Границы Ctags · строки 141–145

```
143 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FPBDNullConstraintHandle"), &FIndexedConstraintHandle::StaticType());
144 Возвращает STypeID
```

<a id="sym-1408623"></a>

## Chaos::TPBDParticles::TPBDParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 14 · function

```
Chaos::TPBDParticles::TPBDParticles()
```

AST · строки 14–18

```
15 Инициализирует — : TDynamicParticles<T, d>()
17 Вызывает TArrayCollection::AddArray(&MP)
```

<a id="sym-1408624"></a>

## Chaos::TPBDParticles::TPBDParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 19 · prototype

```
Chaos::TPBDParticles::TPBDParticles(const TPBDParticles<T,d> & Other)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1408625"></a>

## Chaos::TPBDParticles::TPBDParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 20 · function

```
Chaos::TPBDParticles::TPBDParticles(TPBDParticles<T,d> && Other)
```

AST · строки 20–24

```
21 Инициализирует — : TDynamicParticles<T, d>(MoveTemp(Other)), MP(MoveTemp(Other.MP))
23 Вызывает TArrayCollection::AddArray(&MP)
```

<a id="sym-1408626"></a>

## Chaos::TPBDParticles::~TPBDParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 25 · prototype

```
Chaos::TPBDParticles::~TPBDParticles()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408627"></a>

## Chaos::TPBDParticles::P

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 27 · function

```
const TVector<T,d> & Chaos::TPBDParticles::P(const int32 index) const
```

Возвращает результат индексирования MP значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MP.

Границы Ctags · строки 27–27

```
27 Возвращает MP[index]
```

<a id="sym-1408628"></a>

## Chaos::TPBDParticles::P

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 28 · function

```
TVector<T,d> & Chaos::TPBDParticles::P(const int32 index)
```

Возвращает результат индексирования MP значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MP.

Границы Ctags · строки 28–28

```
28 Возвращает MP[index]
```

<a id="sym-1408629"></a>

## Chaos::TPBDParticles::GetP

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 29 · function

```
const TVector<T,d> & Chaos::TPBDParticles::GetP(const int32 index) const
```

Возвращает результат индексирования MP значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MP.

Границы Ctags · строки 29–29

```
29 Возвращает MP[index]
```

<a id="sym-1408630"></a>

## Chaos::TPBDParticles::SetP

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 30 · function

```
void Chaos::TPBDParticles::SetP(const int32 index,const TVector<T,d> & InP)
```

AST · строки 30–30

```
30 Записывает в MP[index] значение InP
```

<a id="sym-1408631"></a>

## Chaos::TPBDParticles::GetP

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDParticles.h, строка 31 · function

```
TArrayCollectionArray<TVector<T,d>> & Chaos::TPBDParticles::GetP()
```

Границы Ctags · строки 31–31

```
31 Возвращает MP
```

<a id="sym-1408632"></a>

## Chaos::Softs::FPBDPlanarConstraints::FPBDPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 14 · prototype

```
Chaos::Softs::FPBDPlanarConstraints::FPBDPlanarConstraints()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408633"></a>

## Chaos::Softs::FPBDPlanarConstraints::~FPBDPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 15 · prototype

```
Chaos::Softs::FPBDPlanarConstraints::~FPBDPlanarConstraints()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408634"></a>

## Chaos::Softs::FPBDPlanarConstraints::FPBDPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 16 · function

```
Chaos::Softs::FPBDPlanarConstraints::FPBDPlanarConstraints(FSolverReal InFrictionCoefficient)
```

AST · строки 16–18

```
17 Инициализирует — : FrictionCoefficient(InFrictionCoefficient)
18 Пустое тело функции.
```

<a id="sym-1408635"></a>

## Chaos::Softs::FPBDPlanarConstraints::SetFrictionCoefficient

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 20 · function

```
void Chaos::Softs::FPBDPlanarConstraints::SetFrictionCoefficient(const FSolverReal InFrictionCoefficient)
```

Выполняет присваивание FrictionCoefficient из InFrictionCoefficient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в FrictionCoefficient значение InFrictionCoefficient
```

<a id="sym-1408636"></a>

## Chaos::Softs::FPBDPlanarConstraints::SetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 21 · function

```
void Chaos::Softs::FPBDPlanarConstraints::SetCollisionData(TArray<int32> && InUniqueConstraintIndices,TArray<FSolverVec3> && InTargetPositions,TArray<FSolverVec3> && InTargetNormals,TArray<FSolverVec3> && InTargetVelocities)
```

AST · строки 21–27

```
23 Записывает в UniqueConstraintIndices значение MoveTemp(InUniqueConstraintIndices)
24 Записывает в TargetPositions значение MoveTemp(InTargetPositions)
25 Записывает в TargetNormals значение MoveTemp(InTargetNormals)
26 Записывает в TargetVelocities значение MoveTemp(InTargetVelocities)
```

<a id="sym-1408637"></a>

## Chaos::Softs::FPBDPlanarConstraints::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 29 · function

```
void Chaos::Softs::FPBDPlanarConstraints::Reset()
```

AST · строки 29–35

```
31 Вызывает UniqueConstraintIndices.Reset()
32 Вызывает TargetPositions.Reset()
33 Вызывает TargetNormals.Reset()
34 Вызывает TargetVelocities.Reset()
```

<a id="sym-1408638"></a>

## Chaos::Softs::FPBDPlanarConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 37 · prototype

```
void Chaos::Softs::FPBDPlanarConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397780)

<a id="sym-1408639"></a>

## Chaos::Softs::FPBDPlanarConstraints::GetUniqueConstraintIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 39 · function

```
const TArray<int32> & Chaos::Softs::FPBDPlanarConstraints::GetUniqueConstraintIndices() const
```

Границы Ctags · строки 39–39

```
39 Возвращает UniqueConstraintIndices
```

<a id="sym-1408640"></a>

## Chaos::Softs::FPBDPlanarConstraints::GetTargetPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 40 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FPBDPlanarConstraints::GetTargetPositions() const
```

Границы Ctags · строки 40–40

```
40 Возвращает TargetPositions
```

<a id="sym-1408641"></a>

## Chaos::Softs::FPBDPlanarConstraints::GetTargetNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 41 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FPBDPlanarConstraints::GetTargetNormals() const
```

Границы Ctags · строки 41–41

```
41 Возвращает TargetNormals
```

<a id="sym-1408642"></a>

## Chaos::Softs::FPBDPlanarConstraints::GetTargetVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 42 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FPBDPlanarConstraints::GetTargetVelocities() const
```

Границы Ctags · строки 42–42

```
42 Возвращает TargetVelocities
```

<a id="sym-1408643"></a>

## Chaos::Softs::FPBDPlanarConstraints::ApplyHelperWithFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 54 · prototype

```
void Chaos::Softs::FPBDPlanarConstraints::ApplyHelperWithFriction(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397783)

<a id="sym-1408644"></a>

## Chaos::Softs::FPBDPlanarConstraints::ApplyHelperNoFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPlanarConstraints.h, строка 55 · prototype

```
void Chaos::Softs::FPBDPlanarConstraints::ApplyHelperNoFriction(FSolverParticlesRange & Particles,const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397784)

<a id="sym-1408645"></a>

## Chaos::FPBDPositionConstraintHandle::FPBDPositionConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 19 · function

```
Chaos::FPBDPositionConstraintHandle::FPBDPositionConstraintHandle()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1408646"></a>

## Chaos::FPBDPositionConstraintHandle::FPBDPositionConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 20 · function

```
Chaos::FPBDPositionConstraintHandle::FPBDPositionConstraintHandle(FConstraintContainer * InConstraintContainer,int32 InConstraintIndex)
```

AST · строки 20–21

```
21 Инициализирует — : TIndexedContainerConstraintHandle<FPBDPositionConstraints>(InConstraintContainer, InConstraintIndex)
21 Пустое тело функции.
```

<a id="sym-1408647"></a>

## Chaos::FPBDPositionConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 23 · prototype

```
FParticlePair Chaos::FPBDPositionConstraintHandle::GetConstrainedParticles() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397785)

<a id="sym-1408648"></a>

## Chaos::FPBDPositionConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 25 · function

```
const FConstraintHandleTypeID & Chaos::FPBDPositionConstraintHandle::StaticType()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FPositionConstraintHandle"), &FIndexedConstraintHandle::StaticType());
28 Возвращает STypeID
```

<a id="sym-1408649"></a>

## Chaos::FPBDPositionConstraints::FPBDPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 45 · function

```
Chaos::FPBDPositionConstraints::FPBDPositionConstraints(const FReal InStiffness=(FReal)1.)
```

AST · строки 45–48

```
46 Инициализирует — : TPBDIndexedConstraintContainer<FPBDPositionConstraints>(FConstraintContainerHandle::StaticType()) , Stiffness(InStiffness)
48 Пустое тело функции.
```

<a id="sym-1408650"></a>

## Chaos::FPBDPositionConstraints::FPBDPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 50 · function

```
Chaos::FPBDPositionConstraints::FPBDPositionConstraints(TArray<FVec3> && Locations,TArray<FPBDRigidParticleHandle * > && InConstrainedParticles,const FReal InStiffness=(FReal)1.)
```

AST · строки 50–63

```
51 Инициализирует — : TPBDIndexedConstraintContainer<FPBDPositionConstraints>(FConstraintContainerHandle::StaticType()) , Targets(MoveTemp(Locations)), ConstrainedParticles(MoveTemp(InConstrainedParticles)), Stiffness(InStiffness)
54 Если (ConstrainedParticles.Num() > 0)
56   Вызывает Handles.Reserve(ConstrainedParticles.Num())
57   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstrainedParticles.Num(); ++ConstraintIndex)
59     Вызывает Handles.Add(HandleAllocator.AllocHandle(this, ConstraintIndex))
61   Вызывает ConstraintSolverBodies.SetNumZeroed(ConstrainedParticles.Num())
```

<a id="sym-1408651"></a>

## Chaos::FPBDPositionConstraints::~FPBDPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 65 · prototype

```
Chaos::FPBDPositionConstraints::~FPBDPositionConstraints()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408652"></a>

## Chaos::FPBDPositionConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 75 · function

```
int32 Chaos::FPBDPositionConstraints::NumConstraints() const
```

Возвращает результат ConstrainedParticles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ConstrainedParticles.Num()
```

<a id="sym-1408653"></a>

## Chaos::FPBDPositionConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 83 · function

```
FConstraintContainerHandle * Chaos::FPBDPositionConstraints::AddConstraint(FPBDRigidParticleHandle * Particle,const FVec3 & Position)
```

AST · строки 83–91

```
85 Объявляет — int32 NewIndex = Targets.Num();
86 Вызывает Targets.Add(Position)
87 Вызывает ConstrainedParticles.Add(Particle)
88 Вызывает ConstraintSolverBodies.Add(nullptr)
89 Вызывает Handles.Add(HandleAllocator.AllocHandle(this, NewIndex))
90 Возвращает Handles[NewIndex]
```

<a id="sym-1408654"></a>

## Chaos::FPBDPositionConstraints::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 96 · function

```
void Chaos::FPBDPositionConstraints::RemoveConstraint(int ConstraintIndex)
```

AST · строки 96–117

```
98 Объявляет — FConstraintContainerHandle* ConstraintHandle = Handles[ConstraintIndex];
99 Если (ConstraintHandle != nullptr)
102   Вызывает HandleAllocator.FreeHandle(ConstraintHandle)
103   Записывает в Handles[ConstraintIndex] значение nullptr
107 Вызывает Targets.RemoveAtSwap(ConstraintIndex)
108 Вызывает ConstrainedParticles.RemoveAtSwap(ConstraintIndex)
109 Вызывает ConstraintSolverBodies.RemoveAtSwap(ConstraintIndex)
110 Вызывает Handles.RemoveAtSwap(ConstraintIndex)
113 Если (ConstraintIndex < Handles.Num())
115   Вызывает SetConstraintIndex(Handles[ConstraintIndex], ConstraintIndex)
```

<a id="sym-1408655"></a>

## Chaos::FPBDPositionConstraints::DisableConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 123 · function

```
void Chaos::FPBDPositionConstraints::DisableConstraints(const TSet<FGeometryParticleHandle * > & RemovedParticles)
```

AST · строки 123–126

```
124 Пустое тело функции.
```

<a id="sym-1408656"></a>

## Chaos::FPBDPositionConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 132 · function

```
FHandles & Chaos::FPBDPositionConstraints::GetConstraintHandles()
```

Границы Ctags · строки 132–135

```
134 Возвращает Handles
```

<a id="sym-1408657"></a>

## Chaos::FPBDPositionConstraints::GetConstConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 136 · function

```
const FHandles & Chaos::FPBDPositionConstraints::GetConstConstraintHandles() const
```

Границы Ctags · строки 136–139

```
138 Возвращает Handles
```

<a id="sym-1408658"></a>

## Chaos::FPBDPositionConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 141 · function

```
const FConstraintContainerHandle * Chaos::FPBDPositionConstraints::GetConstraintHandle(int32 ConstraintIndex) const
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 141–144

```
143 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1408659"></a>

## Chaos::FPBDPositionConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 146 · function

```
FConstraintContainerHandle * Chaos::FPBDPositionConstraints::GetConstraintHandle(int32 ConstraintIndex)
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 146–149

```
148 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1408660"></a>

## Chaos::FPBDPositionConstraints::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 154 · function

```
TVec2<FGeometryParticleHandle * > Chaos::FPBDPositionConstraints::GetConstrainedParticles(int32 ConstraintIndex) const
```

AST · строки 154–157

```
156 Возвращает { ConstrainedParticles[ConstraintIndex], nullptr }
```

<a id="sym-1408661"></a>

## Chaos::FPBDPositionConstraints::GetConstraintPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 162 · function

```
const FVec3 & Chaos::FPBDPositionConstraints::GetConstraintPosition(int ConstraintIndex) const
```

Возвращает результат индексирования Targets значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Targets.

Границы Ctags · строки 162–165

```
164 Возвращает Targets[ConstraintIndex]
```

<a id="sym-1408662"></a>

## Chaos::FPBDPositionConstraints::Replace

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 168 · function

```
void Chaos::FPBDPositionConstraints::Replace(const int32 ConstraintIndex,const FVec3 & Position)
```

AST · строки 168–171

```
170 Записывает в Targets[ConstraintIndex] значение Position
```

<a id="sym-1408663"></a>

## Chaos::FPBDPositionConstraints::UpdatePositionBasedState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 173 · function

```
void Chaos::FPBDPositionConstraints::UpdatePositionBasedState(const FReal Dt)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1408664"></a>

## Chaos::FPBDPositionConstraints::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 178 · function

```
int32 Chaos::FPBDPositionConstraints::GetNumConstraints() const
```

Возвращает результат NumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает NumConstraints()
```

<a id="sym-1408665"></a>

## Chaos::FPBDPositionConstraints::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 179 · function

```
void Chaos::FPBDPositionConstraints::ResetConstraints()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1408666"></a>

## Chaos::FPBDPositionConstraints::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 180 · prototype

```
void Chaos::FPBDPositionConstraints::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397786)

<a id="sym-1408667"></a>

## Chaos::FPBDPositionConstraints::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 181 · function

```
void Chaos::FPBDPositionConstraints::PrepareTick()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1408668"></a>

## Chaos::FPBDPositionConstraints::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 182 · function

```
void Chaos::FPBDPositionConstraints::UnprepareTick()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1408669"></a>

## Chaos::FPBDPositionConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 187 · prototype

```
void Chaos::FPBDPositionConstraints::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397787)

Комментарий исходника

```

TSimpleConstraintContainerSolver API - used by RBAN solvers
```

<a id="sym-1408670"></a>

## Chaos::FPBDPositionConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 188 · function

```
void Chaos::FPBDPositionConstraints::GatherInput(const FReal Dt)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1408671"></a>

## Chaos::FPBDPositionConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 189 · prototype

```
void Chaos::FPBDPositionConstraints::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397788)

<a id="sym-1408672"></a>

## Chaos::FPBDPositionConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 190 · prototype

```
void Chaos::FPBDPositionConstraints::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397789)

<a id="sym-1408673"></a>

## Chaos::FPBDPositionConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 191 · function

```
void Chaos::FPBDPositionConstraints::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1408674"></a>

## Chaos::FPBDPositionConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 192 · function

```
void Chaos::FPBDPositionConstraints::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1408675"></a>

## Chaos::FPBDPositionConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 197 · prototype

```
void Chaos::FPBDPositionConstraints::AddBodies(const TArrayView<int32> & ConstraintIndices,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397790)

Комментарий исходника

```

TIndexedConstraintContainerSolver API - used by World solvers
```

<a id="sym-1408676"></a>

## Chaos::FPBDPositionConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 198 · function

```
void Chaos::FPBDPositionConstraints::GatherInput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1408677"></a>

## Chaos::FPBDPositionConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 199 · prototype

```
void Chaos::FPBDPositionConstraints::ScatterOutput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397791)

<a id="sym-1408678"></a>

## Chaos::FPBDPositionConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 200 · prototype

```
void Chaos::FPBDPositionConstraints::ApplyPositionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397792)

<a id="sym-1408679"></a>

## Chaos::FPBDPositionConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 201 · function

```
void Chaos::FPBDPositionConstraints::ApplyVelocityConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1408680"></a>

## Chaos::FPBDPositionConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 202 · function

```
void Chaos::FPBDPositionConstraints::ApplyProjectionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1408681"></a>

## Chaos::FPBDPositionConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 209 · prototype

```
void Chaos::FPBDPositionConstraints::AddBodies(const int32 ConstraintIndex,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397793)

<a id="sym-1408682"></a>

## Chaos::FPBDPositionConstraints::ApplySingle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDPositionConstraints.h, строка 211 · function

```
void Chaos::FPBDPositionConstraints::ApplySingle(const FReal Dt,int32 ConstraintIndex) const
```

AST · строки 211–221

```
213 Объявляет — FSolverBody* Body = ConstraintSolverBodies[ConstraintIndex];
214 Если (Body != nullptr)
216   Объявляет — const FVec3& P1 = Body->CorrectedP();
217   Объявляет — const FVec3& P2 = Targets[ConstraintIndex];
218   Объявляет — const FVec3 Difference = P1 - P2;
219   Вызывает Body->ApplyPositionDelta(-Stiffness * Difference)
```

<a id="sym-1408683"></a>

## Chaos::ClusterId::ClusterId

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 26 · function

```
Chaos::ClusterId::ClusterId()
```

AST · строки 26–29

```
27 Инициализирует — : Id(nullptr) , NumChildren(0)
29 Пустое тело функции.
```

<a id="sym-1408684"></a>

## Chaos::ClusterId::ClusterId

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 30 · function

```
Chaos::ClusterId::ClusterId(FPBDRigidParticleHandle * NewId,int NumChildrenIn)
```

AST · строки 30–33

```
31 Инициализирует — : Id(NewId) , NumChildren(NumChildrenIn)
33 Пустое тело функции.
```

<a id="sym-1408685"></a>

## Chaos::TConnectivityEdge::TConnectivityEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 49 · function

```
Chaos::TConnectivityEdge::TConnectivityEdge()
```

AST · строки 49–52

```
50 Инициализирует — : Sibling(nullptr) , Strain(0.0)
52 Пустое тело функции.
```

<a id="sym-1408686"></a>

## Chaos::TConnectivityEdge::TConnectivityEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 54 · function

```
Chaos::TConnectivityEdge::TConnectivityEdge(TPBDRigidParticleHandle<T,3> * InSibling,const FRealSingle InStrain)
```

AST · строки 54–57

```
55 Инициализирует — : Sibling(InSibling) , Strain(InStrain)
57 Пустое тело функции.
```

<a id="sym-1408687"></a>

## Chaos::TConnectivityEdge::TConnectivityEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 59 · function

```
Chaos::TConnectivityEdge::TConnectivityEdge(const TConnectivityEdge & Other)
```

AST · строки 59–62

```
60 Инициализирует — : Sibling(Other.Sibling) , Strain(Other.Strain)
62 Пустое тело функции.
```

<a id="sym-1408688"></a>

## Chaos::TConnectivityEdge::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 65 · function

```
bool Chaos::TConnectivityEdge::operator ==(const TPBDRigidParticleHandle<T,3> * OtherSibling) const
```

Результат определяет оператор == для левого операнда Sibling и правого операнда OtherSibling.

AST · строки 65–66

```
66 Возвращает Sibling == OtherSibling
```

<a id="sym-1408689"></a>

## Chaos::TConnectivityEdge::SetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 69 · function

```
void Chaos::TConnectivityEdge::SetArea(Chaos::FRealSingle Area)
```

Выполняет присваивание Strain из Area. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в Strain значение Area
```

<a id="sym-1408690"></a>

## Chaos::TConnectivityEdge::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 70 · function

```
Chaos::FRealSingle Chaos::TConnectivityEdge::GetArea() const
```

AST · строки 70–70

```
70 Возвращает Strain
```

<a id="sym-1408691"></a>

## Chaos::IsInterclusterEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 80 · function

```
bool Chaos::IsInterclusterEdge(const TPBDRigidParticleHandle<T,3> & Particle,const TConnectivityEdge<T> & Edge)
```

AST · строки 80–96

```
82 Если (!Edge.Sibling)
84   Возвращает false
87 Объявляет — const TPBDRigidClusteredParticleHandle<T, 3>* ClusterParticle = Particle.CastToClustered();
88 Объявляет — const TPBDRigidClusteredParticleHandle<T, 3>* SiblingParticle = Edge.Sibling->CastToClustered();
90 Если (!ClusterParticle || !SiblingParticle)
92   Возвращает false
95 Возвращает ClusterParticle->Parent() != SiblingParticle->Parent()
```

<a id="sym-1408692"></a>

## Chaos::FRigidClusteredFlags::FRigidClusteredFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 103 · function

```
Chaos::FRigidClusteredFlags::FRigidClusteredFlags()
```

AST · строки 103–106

```
104 Инициализирует — : Bits(0)
105 Пустое тело функции.
```

<a id="sym-1408693"></a>

## Chaos::FRigidClusteredFlags::GetInternalCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 109 · function

```
bool Chaos::FRigidClusteredFlags::GetInternalCluster() const
```

AST · строки 109–109

```
109 Возвращает Flags.bInternalCluster
```

<a id="sym-1408694"></a>

## Chaos::FRigidClusteredFlags::SetInternalCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 110 · function

```
void Chaos::FRigidClusteredFlags::SetInternalCluster(bool bSet)
```

Выполняет присваивание Flags.bInternalCluster из bSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в Flags.bInternalCluster значение bSet
```

<a id="sym-1408695"></a>

## Chaos::FRigidClusteredFlags::GetAnchored

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 113 · function

```
bool Chaos::FRigidClusteredFlags::GetAnchored() const
```

AST · строки 113–113

```
113 Возвращает Flags.bAnchored
```

<a id="sym-1408696"></a>

## Chaos::FRigidClusteredFlags::SetAnchored

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 114 · function

```
void Chaos::FRigidClusteredFlags::SetAnchored(bool bSet)
```

Выполняет присваивание Flags.bAnchored из bSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в Flags.bAnchored значение bSet
```

<a id="sym-1408697"></a>

## Chaos::FRigidClusteredFlags::GetUnbreakable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 117 · function

```
bool Chaos::FRigidClusteredFlags::GetUnbreakable() const
```

AST · строки 117–117

```
117 Возвращает Flags.bUnbreakable
```

<a id="sym-1408698"></a>

## Chaos::FRigidClusteredFlags::SetUnbreakable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 118 · function

```
void Chaos::FRigidClusteredFlags::SetUnbreakable(bool bSet)
```

Выполняет присваивание Flags.bUnbreakable из bSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в Flags.bUnbreakable значение bSet
```

<a id="sym-1408699"></a>

## Chaos::FRigidClusteredFlags::GetChildToParentLocked

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 121 · function

```
bool Chaos::FRigidClusteredFlags::GetChildToParentLocked() const
```

AST · строки 121–121

```
121 Возвращает Flags.bChildToParentLocked
```

<a id="sym-1408700"></a>

## Chaos::FRigidClusteredFlags::SetChildToParentLocked

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 122 · function

```
void Chaos::FRigidClusteredFlags::SetChildToParentLocked(bool bSet)
```

Выполняет присваивание Flags.bChildToParentLocked из bSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в Flags.bChildToParentLocked значение bSet
```

<a id="sym-1408701"></a>

## Chaos::TPBDRigidClusteredParticles::TPBDRigidClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 148 · function

```
Chaos::TPBDRigidClusteredParticles::TPBDRigidClusteredParticles()
```

AST · строки 148–152

```
149 Инициализирует — : TPBDRigidParticles<T, d>()
151 Вызывает InitHelper()
```

<a id="sym-1408702"></a>

## Chaos::TPBDRigidClusteredParticles::TPBDRigidClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 153 · prototype

```
Chaos::TPBDRigidClusteredParticles::TPBDRigidClusteredParticles(const TPBDRigidParticles<T,d> & Other)
```

Явное объявление · строки 153–153

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1408703"></a>

## Chaos::TPBDRigidClusteredParticles::TPBDRigidClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 154 · function

```
Chaos::TPBDRigidClusteredParticles::TPBDRigidClusteredParticles(TPBDRigidParticles<T,d> && Other)
```

AST · строки 154–169

```
155 Инициализирует — : TPBDRigidParticles<T, d>(MoveTemp(Other)) , MClusterIds(MoveTemp(Other.MClusterIds)) , MChildToParent(MoveTemp(Other.MChildToParent)) , MClusterGroupIndex(MoveTemp(Other.MClusterGroupIndex)) , MChildrenSpatial(MoveTemp(Other.MChildrenSpatial)) , MPhysicsProxies(MoveTemp(Other.MPhysicsProxies)) , MCollisionImpulses(MoveTemp(Other.MCollisionImpulses)) , MStrains(MoveTemp(Other.MStrains)) , MConnectivityEdges(MoveTemp(Other.MConnectivityEdges)) , MExternalStrains(MoveTemp(Other.MExternalStrains)) , MRigidClusteredFlags(MoveTemp(Other.MRigidClusteredFlags)) , MConvexOptimizers(MoveTemp(Other.MConvexOptimizers))
168 Вызывает InitHelper()
```

<a id="sym-1408704"></a>

## Chaos::TPBDRigidClusteredParticles::~TPBDRigidClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 170 · prototype

```
Chaos::TPBDRigidClusteredParticles::~TPBDRigidClusteredParticles()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408705"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterIds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 172 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ClusterIds(int32 Idx) const
```

Возвращает результат индексирования MClusterIds значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MClusterIds.

Границы Ctags · строки 172–172

```
172 Возвращает MClusterIds[Idx]
```

<a id="sym-1408706"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterIds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 173 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ClusterIds(int32 Idx)
```

Возвращает результат индексирования MClusterIds значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MClusterIds.

Границы Ctags · строки 173–173

```
173 Возвращает MClusterIds[Idx]
```

<a id="sym-1408707"></a>

## Chaos::TPBDRigidClusteredParticles::ChildToParent

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 175 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ChildToParent(int32 Idx) const
```

Возвращает результат индексирования MChildToParent значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MChildToParent.

Границы Ctags · строки 175–175

```
175 Возвращает MChildToParent[Idx]
```

<a id="sym-1408708"></a>

## Chaos::TPBDRigidClusteredParticles::ChildToParent

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 176 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ChildToParent(int32 Idx)
```

Возвращает результат индексирования MChildToParent значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MChildToParent.

Границы Ctags · строки 176–176

```
176 Возвращает MChildToParent[Idx]
```

<a id="sym-1408709"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 178 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ClusterGroupIndex(int32 Idx) const
```

Возвращает результат индексирования MClusterGroupIndex значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MClusterGroupIndex.

Границы Ctags · строки 178–178

```
178 Возвращает MClusterGroupIndex[Idx]
```

<a id="sym-1408710"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 179 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ClusterGroupIndex(int32 Idx)
```

Возвращает результат индексирования MClusterGroupIndex значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MClusterGroupIndex.

Границы Ctags · строки 179–179

```
179 Возвращает MClusterGroupIndex[Idx]
```

<a id="sym-1408711"></a>

## Chaos::TPBDRigidClusteredParticles::GetChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 181 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::GetChildrenSpatial(int32 Idx) const
```

Возвращает результат индексирования MChildrenSpatial значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MChildrenSpatial.

Границы Ctags · строки 181–181

```
181 Возвращает MChildrenSpatial[Idx]
```

<a id="sym-1408712"></a>

## Chaos::TPBDRigidClusteredParticles::GetChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 182 · function

```
auto & Chaos::TPBDRigidClusteredParticles::GetChildrenSpatial(int32 Idx)
```

Возвращает результат индексирования MChildrenSpatial значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MChildrenSpatial.

Границы Ctags · строки 182–182

```
182 Возвращает MChildrenSpatial[Idx]
```

<a id="sym-1408713"></a>

## Chaos::TPBDRigidClusteredParticles::ChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 185 · function

```
const TUniquePtr<FImplicitObjectUnionClustered> & Chaos::TPBDRigidClusteredParticles::ChildrenSpatial(int32 Idx) const
```

Границы Ctags · строки 185–190

```
187 Вызывает check(false)
188 Объявляет — static TUniquePtr<FImplicitObjectUnionClustered> DummyPtr(nullptr);
189 Возвращает DummyPtr
```

<a id="sym-1408714"></a>

## Chaos::TPBDRigidClusteredParticles::ChildrenSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 193 · function

```
TUniquePtr<FImplicitObjectUnionClustered> & Chaos::TPBDRigidClusteredParticles::ChildrenSpatial(int32 Idx)
```

Границы Ctags · строки 193–198

```
195 Вызывает check(false)
196 Объявляет — static TUniquePtr<FImplicitObjectUnionClustered> DummyPtr(nullptr);
197 Возвращает DummyPtr
```

<a id="sym-1408715"></a>

## Chaos::TPBDRigidClusteredParticles::PhysicsProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 200 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::PhysicsProxies(int32 Idx) const
```

Возвращает результат индексирования MPhysicsProxies значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MPhysicsProxies.

Границы Ctags · строки 200–200

```
200 Возвращает MPhysicsProxies[Idx]
```

<a id="sym-1408716"></a>

## Chaos::TPBDRigidClusteredParticles::PhysicsProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 201 · function

```
auto & Chaos::TPBDRigidClusteredParticles::PhysicsProxies(int32 Idx)
```

Возвращает результат индексирования MPhysicsProxies значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MPhysicsProxies.

Границы Ctags · строки 201–201

```
201 Возвращает MPhysicsProxies[Idx]
```

<a id="sym-1408717"></a>

## Chaos::TPBDRigidClusteredParticles::CollisionImpulses

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 203 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::CollisionImpulses(int32 Idx) const
```

Возвращает результат индексирования MCollisionImpulses значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MCollisionImpulses.

Границы Ctags · строки 203–203

```
203 Возвращает MCollisionImpulses[Idx]
```

<a id="sym-1408718"></a>

## Chaos::TPBDRigidClusteredParticles::CollisionImpulses

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 204 · function

```
auto & Chaos::TPBDRigidClusteredParticles::CollisionImpulses(int32 Idx)
```

Возвращает результат индексирования MCollisionImpulses значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MCollisionImpulses.

Границы Ctags · строки 204–204

```
204 Возвращает MCollisionImpulses[Idx]
```

<a id="sym-1408719"></a>

## Chaos::TPBDRigidClusteredParticles::CollisionImpulsesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 205 · function

```
auto & Chaos::TPBDRigidClusteredParticles::CollisionImpulsesArray()
```

Границы Ctags · строки 205–205

```
205 Возвращает MCollisionImpulses
```

<a id="sym-1408720"></a>

## Chaos::TPBDRigidClusteredParticles::ExternalStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 207 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ExternalStrains(int32 Idx) const
```

Возвращает результат индексирования MExternalStrains значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MExternalStrains.

Границы Ctags · строки 207–207

```
207 Возвращает MExternalStrains[Idx]
```

<a id="sym-1408721"></a>

## Chaos::TPBDRigidClusteredParticles::ExternalStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 208 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ExternalStrains(int32 Idx)
```

Возвращает результат индексирования MExternalStrains значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MExternalStrains.

Границы Ctags · строки 208–208

```
208 Возвращает MExternalStrains[Idx]
```

<a id="sym-1408722"></a>

## Chaos::TPBDRigidClusteredParticles::ExternalStrainsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 209 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ExternalStrainsArray()
```

Границы Ctags · строки 209–209

```
209 Возвращает MExternalStrains
```

<a id="sym-1408723"></a>

## Chaos::TPBDRigidClusteredParticles::Strains

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 211 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::Strains(int32 Idx) const
```

Возвращает результат индексирования MStrains значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MStrains.

Границы Ctags · строки 211–211

```
211 Возвращает MStrains[Idx]
```

<a id="sym-1408724"></a>

## Chaos::TPBDRigidClusteredParticles::Strains

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 212 · function

```
auto & Chaos::TPBDRigidClusteredParticles::Strains(int32 Idx)
```

Возвращает результат индексирования MStrains значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MStrains.

Границы Ctags · строки 212–212

```
212 Возвращает MStrains[Idx]
```

<a id="sym-1408725"></a>

## Chaos::TPBDRigidClusteredParticles::ConnectivityEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 214 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ConnectivityEdges(int32 Idx) const
```

Возвращает результат индексирования MConnectivityEdges значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MConnectivityEdges.

Границы Ctags · строки 214–214

```
214 Возвращает MConnectivityEdges[Idx]
```

<a id="sym-1408726"></a>

## Chaos::TPBDRigidClusteredParticles::ConnectivityEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 215 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ConnectivityEdges(int32 Idx)
```

Возвращает результат индексирования MConnectivityEdges значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MConnectivityEdges.

Границы Ctags · строки 215–215

```
215 Возвращает MConnectivityEdges[Idx]
```

<a id="sym-1408727"></a>

## Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 217 · function

```
const FRigidClusteredFlags & Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags(int32 Idx) const
```

Возвращает результат индексирования MRigidClusteredFlags значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MRigidClusteredFlags.

Границы Ctags · строки 217–217

```
217 Возвращает MRigidClusteredFlags[Idx]
```

<a id="sym-1408728"></a>

## Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 218 · function

```
FRigidClusteredFlags & Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags(int32 Idx)
```

Возвращает результат индексирования MRigidClusteredFlags значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MRigidClusteredFlags.

Границы Ctags · строки 218–218

```
218 Возвращает MRigidClusteredFlags[Idx]
```

<a id="sym-1408729"></a>

## Chaos::TPBDRigidClusteredParticles::ConnectivityEdgesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 220 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ConnectivityEdgesArray() const
```

Границы Ctags · строки 220–220

```
220 Возвращает MConnectivityEdges
```

<a id="sym-1408730"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterIdsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 222 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ClusterIdsArray() const
```

Границы Ctags · строки 222–222

```
222 Возвращает MClusterIds
```

<a id="sym-1408731"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterIdsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 223 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ClusterIdsArray()
```

Границы Ctags · строки 223–223

```
223 Возвращает MClusterIds
```

<a id="sym-1408732"></a>

## Chaos::TPBDRigidClusteredParticles::ChildToParentArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 225 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ChildToParentArray() const
```

Границы Ctags · строки 225–225

```
225 Возвращает MChildToParent
```

<a id="sym-1408733"></a>

## Chaos::TPBDRigidClusteredParticles::ChildToParentArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 226 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ChildToParentArray()
```

Границы Ctags · строки 226–226

```
226 Возвращает MChildToParent
```

<a id="sym-1408734"></a>

## Chaos::TPBDRigidClusteredParticles::StrainsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 228 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::StrainsArray() const
```

Границы Ctags · строки 228–228

```
228 Возвращает MStrains
```

<a id="sym-1408735"></a>

## Chaos::TPBDRigidClusteredParticles::StrainsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 229 · function

```
auto & Chaos::TPBDRigidClusteredParticles::StrainsArray()
```

Границы Ctags · строки 229–229

```
229 Возвращает MStrains
```

<a id="sym-1408736"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterGroupIndexArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 231 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ClusterGroupIndexArray() const
```

Границы Ctags · строки 231–231

```
231 Возвращает MClusterGroupIndex
```

<a id="sym-1408737"></a>

## Chaos::TPBDRigidClusteredParticles::ClusterGroupIndexArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 232 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ClusterGroupIndexArray()
```

Границы Ctags · строки 232–232

```
232 Возвращает MClusterGroupIndex
```

<a id="sym-1408738"></a>

## Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 234 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags() const
```

Границы Ctags · строки 234–234

```
234 Возвращает MRigidClusteredFlags
```

<a id="sym-1408739"></a>

## Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 235 · function

```
auto & Chaos::TPBDRigidClusteredParticles::RigidClusteredFlags()
```

Границы Ctags · строки 235–235

```
235 Возвращает MRigidClusteredFlags
```

<a id="sym-1408740"></a>

## Chaos::TPBDRigidClusteredParticles::ConvexOptimizers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 237 · function

```
const auto & Chaos::TPBDRigidClusteredParticles::ConvexOptimizers(int32 Idx) const
```

Возвращает результат индексирования MConvexOptimizers значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MConvexOptimizers.

Границы Ctags · строки 237–237

```
237 Возвращает MConvexOptimizers[Idx]
```

<a id="sym-1408741"></a>

## Chaos::TPBDRigidClusteredParticles::ConvexOptimizers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 238 · function

```
auto & Chaos::TPBDRigidClusteredParticles::ConvexOptimizers(int32 Idx)
```

Возвращает результат индексирования MConvexOptimizers значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MConvexOptimizers.

Границы Ctags · строки 238–238

```
238 Возвращает MConvexOptimizers[Idx]
```

<a id="sym-1408742"></a>

## Chaos::TPBDRigidClusteredParticles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 241 · function

```
const THandleType * Chaos::TPBDRigidClusteredParticles::Handle(int32 Index) const
```

AST · строки 241–241

```
241 Возвращает static_cast<const THandleType*>(TGeometryParticles<T,d>::Handle(Index))
```

<a id="sym-1408743"></a>

## Chaos::TPBDRigidClusteredParticles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 244 · function

```
THandleType * Chaos::TPBDRigidClusteredParticles::Handle(int32 Index)
```

AST · строки 244–244

```
244 Возвращает static_cast<THandleType*>(TGeometryParticles<T, d>::Handle(Index))
```

<a id="sym-1408744"></a>

## Chaos::TPBDRigidClusteredParticles::InitHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteredParticles.h, строка 249 · function

```
void Chaos::TPBDRigidClusteredParticles::InitHelper()
```

AST · строки 249–263

```
251 Записывает в this->MParticleType значение EParticleType::Clustered
252 Вызывает TArrayCollection::AddArray(&MClusterIds)
253 Вызывает TArrayCollection::AddArray(&MChildToParent)
254 Вызывает TArrayCollection::AddArray(&MClusterGroupIndex)
255 Вызывает TArrayCollection::AddArray(&MChildrenSpatial)
256 Вызывает TArrayCollection::AddArray(&MPhysicsProxies)
257 Вызывает TArrayCollection::AddArray(&MCollisionImpulses)
258 Вызывает TArrayCollection::AddArray(&MStrains)
259 Вызывает TArrayCollection::AddArray(&MConnectivityEdges)
260 Вызывает TArrayCollection::AddArray(&MExternalStrains)
261 Вызывает TArrayCollection::AddArray(&MRigidClusteredFlags)
262 Вызывает TArrayCollection::AddArray(&MConvexOptimizers)
```

<a id="sym-1408745"></a>

## Chaos::FRigidClustering::FRigidClustering

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 66 · prototype

```
Chaos::FRigidClustering::FRigidClustering(FRigidEvolution & InEvolution,FPBDRigidClusteredParticles & InParticles,const TArray<ISimCallbackObject * > * InStrainModifiers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408746"></a>

## Chaos::FRigidClustering::~FRigidClustering

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 67 · prototype

```
Chaos::FRigidClustering::~FRigidClustering()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397801)

<a id="sym-1408747"></a>

## Chaos::FRigidClustering::CreateClusterParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 83 · prototype

```
Chaos::FPBDRigidClusteredParticleHandle * Chaos::FRigidClustering::CreateClusterParticle(const int32 ClusterGroupIndex,TArray<Chaos::FPBDRigidParticleHandle * > && Children,const FClusterCreationParameters & Parameters=FClusterCreationParameters (),const Chaos::FImplicitObjectPtr & ProxyGeometry=nullptr,const FRigidTransform3 * ForceMassOrientation=nullptr,const FUniqueIdx * ExistingIndex=nullptr)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397802)

Комментарий исходника

```
Initialize a cluster with the specified children.

\p ClusterGroupIndex - Index to join cluster into.
\p Children - List of children that should belong to the cluster
\p Parameters - ClusterParticleHandle must be valid, this is the parent cluster body.
ProxyGeometry : Collision default for the cluster, automatically generated otherwise.
	ForceMassOrientation : Inertial alignment into mass space.
```

<a id="sym-1408748"></a>

## Chaos::FRigidClustering::CreateClusterParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 92 · function

```
Chaos::FPBDRigidClusteredParticleHandle * Chaos::FRigidClustering::CreateClusterParticle(const int32 ClusterGroupIndex,TArray<Chaos::FPBDRigidParticleHandle * > && Children,const FClusterCreationParameters & Parameters=FClusterCreationParameters (),TSharedPtr<Chaos::FImplicitObject,ESPMode::ThreadSafe> ProxyGeometry=nullptr,const FRigidTransform3 * ForceMassOrientation=nullptr,const FUniqueIdx * ExistingIndex=nullptr)
```

AST · строки 92–102

```
100 Вызывает check(false)
101 Возвращает nullptr
```

<a id="sym-1408749"></a>

## Chaos::FRigidClustering::CreateClusterParticleFromClusterChildren

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 108 · prototype

```
Chaos::FPBDRigidClusteredParticleHandle * Chaos::FRigidClustering::CreateClusterParticleFromClusterChildren(TArray<FPBDRigidParticleHandle * > && Children,FPBDRigidClusteredParticleHandle * Parent,const FRigidTransform3 & ClusterWorldTM,const FClusterCreationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397809)

Комментарий исходника

```
CreateClusterParticleFromClusterChildren
   Children : Rigid body ID to include in the cluster.
```

<a id="sym-1408750"></a>

## Chaos::FRigidClustering::AddParticlesToCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 119 · prototype

```
void Chaos::FRigidClustering::AddParticlesToCluster(FPBDRigidClusteredParticleHandle * Cluster,const TArray<FPBDRigidParticleHandle * > & InChildren,const TMap<FPBDRigidParticleHandle *,FPBDRigidParticleHandle * > & ChildToParentMap)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397804)

Комментарий исходника

```
Manually add a set of particles to a cluster after the cluster has already been created.
ChildToParentMap: A map that may contain a pointer to one of the child particles as a key, and a pointer to its old parent particle (prior to be being released for example).
				  If a child particle exists in this map, its parent (or whatever is specified as the value) will be used to determine the correct proxy to add to the parent cluster.
```

<a id="sym-1408751"></a>

## Chaos::FRigidClustering::RemoveParticlesFromCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 127 · prototype

```
void Chaos::FRigidClustering::RemoveParticlesFromCluster(FPBDRigidClusteredParticleHandle * Cluster,const TArray<FPBDRigidParticleHandle * > & InChildren)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397806)

Комментарий исходника

```
Manually remove a set of particles from the cluster.
```

<a id="sym-1408752"></a>

## Chaos::FRigidClustering::UnionClusterGroups

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 135 · prototype

```
void Chaos::FRigidClustering::UnionClusterGroups()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397810)

Комментарий исходника

```
UnionClusterGroups
   Clusters that share a group index should be unioned into a single cluster prior to simulation.
   The GroupIndex should be set on creation, and never touched by the client again.
```

<a id="sym-1408753"></a>

## Chaos::FRigidClustering::DeactivateClusterParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 145 · prototype

```
TSet<FPBDRigidParticleHandle * > Chaos::FRigidClustering::DeactivateClusterParticle(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397811)

Комментарий исходника

```
DeactivateClusterParticle
   Release all the particles within the cluster particle
```

<a id="sym-1408754"></a>

## Chaos::FRigidClustering::ReleaseClusterParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 154 · prototype

```
TSet<FPBDRigidParticleHandle * > Chaos::FRigidClustering::ReleaseClusterParticles(FPBDRigidClusteredParticleHandle * ClusteredParticle,bool bForceRelease=false)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397826)

Комментарий исходника

```
ReleaseClusterParticles (BasedOnStrain)
   Release clusters based on the passed in \p ExternalStrainArray, or the 
   particle handle's current \c CollisionImpulses() value. Any cluster bodies 
   that have a strain value less than this valid will be released from the 
   cluster.
```

<a id="sym-1408755"></a>

## Chaos::FRigidClustering::ReleaseClusterParticlesNoInternalCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 158 · prototype

```
TSet<FPBDRigidParticleHandle * > Chaos::FRigidClustering::ReleaseClusterParticlesNoInternalCluster(FPBDRigidClusteredParticleHandle * ClusteredParticle,bool bForceRelease=false)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397827)

<a id="sym-1408756"></a>

## Chaos::FRigidClustering::ReleaseClusterParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 166 · prototype

```
TSet<FPBDRigidParticleHandle * > Chaos::FRigidClustering::ReleaseClusterParticles(TArray<FPBDRigidParticleHandle * > ChildrenParticles,bool bTriggerBreakEvents=false)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397830)

Комментарий исходника

```
ReleaseClusterParticles
   Release all rigid body IDs passed,
```

<a id="sym-1408757"></a>

## Chaos::FRigidClustering::ForceReleaseChildParticleAndParents

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 173 · prototype

```
void Chaos::FRigidClustering::ForceReleaseChildParticleAndParents(FPBDRigidClusteredParticleHandle * ChildClusteredParticle,bool bTriggerBreakEvents)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397831)

Комментарий исходника

```
Force Release a particle at any level by making sure their parent particles are also release if necessary 
@Warning this will force all particles including the ones in the parent chain to be made breakable
```

<a id="sym-1408758"></a>

## Chaos::FRigidClustering::DestroyClusterParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 183 · prototype

```
FPBDRigidClusteredParticleHandle * Chaos::FRigidClustering::DestroyClusterParticle(FPBDRigidClusteredParticleHandle * ClusteredParticle,const FClusterDestoryParameters & Parameters=FClusterDestoryParameters ())
```

[Разбор связанной реализации](symbols-1398.md#sym-1397854)

Комментарий исходника

```
DestroyClusterParticle
   Disable the cluster particle and remove from all internal clustering
   structures. This will not activate children.

   Returns the active parent cluster that might need to be rebuilt because
   its geometry might be pointing to deleted particle handels.
```

<a id="sym-1408759"></a>

## Chaos::FRigidClustering::BreakCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 194 · prototype

```
bool Chaos::FRigidClustering::BreakCluster(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397855)

Комментарий исходника

```
BreakCluster
   Breaks a cluster (internal or not) by applying max external strain to all its children 

   @param ClusteredParticle handle of the cluster to break
   @return true if the cluster was successfully found and act upon
```

<a id="sym-1408760"></a>

## Chaos::FRigidClustering::BreakClustersByProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 203 · prototype

```
bool Chaos::FRigidClustering::BreakClustersByProxy(const IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397856)

Комментарий исходника

```
BreakClustersByProxy
   Breaks clusters (internal or not) own by a specific proxy by applying max external strain to all its children

   @param Proxy proxy owning the clusters to break
   @return true if any cluster was successfully found and act upon
```

<a id="sym-1408761"></a>

## Chaos::FRigidClustering::AdvanceClustering

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 216 · prototype

```
void Chaos::FRigidClustering::AdvanceClustering(const FReal dt,FPBDCollisionConstraints & CollisionRule)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397832)

Комментарий исходника

```
AdvanceClustering
  Advance the cluster forward in time;
  ... Union unprocessed geometry.
  ... Release bodies based collision impulses.
  ... Updating properties as necessary.
```

<a id="sym-1408762"></a>

## Chaos::FRigidClustering::BreakingModel

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 225 · prototype

```
void Chaos::FRigidClustering::BreakingModel()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397836)

Комментарий исходника

```
BreakingModel
   Implements the promotion breaking model, where strain impulses are
   summed onto the cluster body, and released if greater than the
   encoded strain. The remainder strains are propagated back down to
   the children clusters.
```

<a id="sym-1408763"></a>

## Chaos::FRigidClustering::BreakingModel

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 226 · prototype

```
void Chaos::FRigidClustering::BreakingModel(TArray<FPBDRigidClusteredParticleHandle * > & InParticles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397837)

<a id="sym-1408764"></a>

## Chaos::FRigidClustering::BreakingModel

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 227 · prototype

```
bool Chaos::FRigidClustering::BreakingModel(TArrayView<FPBDRigidClusteredParticleHandle * > InParticles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397838)

<a id="sym-1408765"></a>

## Chaos::FRigidClustering::Visitor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 239 · prototype

```
void Chaos::FRigidClustering::Visitor(FClusterHandle Cluster,FVisitorFunction Function)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397839)

Комментарий исходника

```
Visitor
  Walk all the decendents of the current cluster and execute FVisitorFunction.
  FVisitorFunction = [](FRigidClustering& Clustering, FRigidHandle RigidHandle){}
```

<a id="sym-1408766"></a>

## Chaos::FRigidClustering::GetActiveClusterIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 246 · prototype

```
FPBDRigidParticleHandle * Chaos::FRigidClustering::GetActiveClusterIndex(FPBDRigidParticleHandle * Child)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397840)

Комментарий исходника

```
GetActiveClusterIndex
   Get the current childs active cluster. Returns INDEX_NONE if
   not active or driven.
```

<a id="sym-1408767"></a>

## Chaos::FRigidClustering::GetClusterIdsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 255 · function

```
TArrayCollectionArray<ClusterId> & Chaos::FRigidClustering::GetClusterIdsArray()
```

Возвращает результат MParticles.ClusterIdsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает MParticles.ClusterIdsArray()
```

<a id="sym-1408768"></a>

## Chaos::FRigidClustering::GetClusterIdsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 256 · function

```
const TArrayCollectionArray<ClusterId> & Chaos::FRigidClustering::GetClusterIdsArray() const
```

Возвращает результат MParticles.ClusterIdsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–256

```
256 Возвращает MParticles.ClusterIdsArray()
```

<a id="sym-1408769"></a>

## Chaos::FRigidClustering::GetRigidClusteredFlagsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 262 · function

```
const TArrayCollectionArray<FRigidClusteredFlags> & Chaos::FRigidClustering::GetRigidClusteredFlagsArray() const
```

Возвращает результат MParticles.RigidClusteredFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–262

```
262 Возвращает MParticles.RigidClusteredFlags()
```

<a id="sym-1408770"></a>

## Chaos::FRigidClustering::GetChildToParentMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 268 · function

```
const TArrayCollectionArray<FRigidTransform3> & Chaos::FRigidClustering::GetChildToParentMap() const
```

Возвращает результат MParticles.ChildToParentArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 268–268

```
268 Возвращает MParticles.ChildToParentArray()
```

<a id="sym-1408771"></a>

## Chaos::FRigidClustering::GetStrainArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 276 · function

```
TArrayCollectionArray<FRealSingle> & Chaos::FRigidClustering::GetStrainArray()
```

Возвращает результат MParticles.StrainsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–276

```
276 Возвращает MParticles.StrainsArray()
```

<a id="sym-1408772"></a>

## Chaos::FRigidClustering::GetStrainArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 277 · function

```
const TArrayCollectionArray<FRealSingle> & Chaos::FRigidClustering::GetStrainArray() const
```

Возвращает результат MParticles.StrainsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–277

```
277 Возвращает MParticles.StrainsArray()
```

<a id="sym-1408773"></a>

## Chaos::FRigidClustering::GetChildrenMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 285 · function

```
FClusterMap & Chaos::FRigidClustering::GetChildrenMap()
```

Границы Ctags · строки 285–285

```
285 Возвращает MChildren
```

<a id="sym-1408774"></a>

## Chaos::FRigidClustering::GetChildrenMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 286 · function

```
const FClusterMap & Chaos::FRigidClustering::GetChildrenMap() const
```

Границы Ctags · строки 286–286

```
286 Возвращает MChildren
```

<a id="sym-1408775"></a>

## Chaos::FRigidClustering::GetClusterGroupIndexArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 295 · function

```
TArrayCollectionArray<int32> & Chaos::FRigidClustering::GetClusterGroupIndexArray()
```

Возвращает результат MParticles.ClusterGroupIndexArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 295–295

```
295 Возвращает MParticles.ClusterGroupIndexArray()
```

<a id="sym-1408776"></a>

## Chaos::FRigidClustering::ResetAllEvents

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 300 · prototype

```
void Chaos::FRigidClustering::ResetAllEvents()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397812)

Комментарий исходника

```
Reset all events ( this include breaking, crumbling event and tracking data
```

<a id="sym-1408777"></a>

## Chaos::FRigidClustering::GetAllClusterBreakings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 306 · function

```
const TArray<FBreakingData> & Chaos::FRigidClustering::GetAllClusterBreakings() const
```

Границы Ctags · строки 306–306

```
306 Возвращает MAllClusterBreakings
```

<a id="sym-1408778"></a>

## Chaos::FRigidClustering::SetGenerateClusterBreaking

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 307 · function

```
void Chaos::FRigidClustering::SetGenerateClusterBreaking(bool DoGenerate)
```

Выполняет присваивание DoGenerateBreakingData из DoGenerate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–307

```
307 Записывает в DoGenerateBreakingData значение DoGenerate
```

<a id="sym-1408779"></a>

## Chaos::FRigidClustering::GetDoGenerateBreakingData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 308 · function

```
bool Chaos::FRigidClustering::GetDoGenerateBreakingData() const
```

AST · строки 308–308

```
308 Возвращает DoGenerateBreakingData
```

<a id="sym-1408780"></a>

## Chaos::FRigidClustering::ResetAllClusterBreakings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 309 · function

```
void Chaos::FRigidClustering::ResetAllClusterBreakings()
```

Передаёт управление MAllClusterBreakings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 309–309

```
309 Вызывает MAllClusterBreakings.Reset()
```

<a id="sym-1408781"></a>

## Chaos::FRigidClustering::GetAllClusterCrumblings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 316 · function

```
const TArray<FCrumblingData> & Chaos::FRigidClustering::GetAllClusterCrumblings() const
```

Границы Ctags · строки 316–316

```
316 Возвращает MAllClusterCrumblings
```

<a id="sym-1408782"></a>

## Chaos::FRigidClustering::ResetAllClusterCrumblings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 317 · function

```
void Chaos::FRigidClustering::ResetAllClusterCrumblings()
```

Передаёт управление MAllClusterCrumblings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 317–317

```
317 Вызывает MAllClusterCrumblings.Reset()
```

<a id="sym-1408783"></a>

## Chaos::FRigidClustering::GetConnectivityEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 323 · function

```
const TArrayCollectionArray<TArray<TConnectivityEdge<FReal>>> & Chaos::FRigidClustering::GetConnectivityEdges() const
```

Возвращает результат MParticles.ConnectivityEdgesArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 323–323

```
323 Возвращает MParticles.ConnectivityEdgesArray()
```

<a id="sym-1408784"></a>

## Chaos::FRigidClustering::FindClosestChild

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 333 · prototype

```
FPBDRigidParticleHandle * Chaos::FRigidClustering::FindClosestChild(const FPBDRigidClusteredParticleHandle * ClusteredParticle,const FVec3 & WorldLocation) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397841)

Комментарий исходника

```
FindClosestChild
   Find the closest child of an active cluster from a world position
   current implementation will pick the closest based on the distance from the center
   future implementation may expose option for more precise queries
   @param ClusteredParticle active cluster handle to query the children from
   @param WorldLocation world space location to find the closest child from
```

<a id="sym-1408785"></a>

## Chaos::FRigidClustering::FindClosestParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 343 · prototype

```
FPBDRigidParticleHandle * Chaos::FRigidClustering::FindClosestParticle(const TArray<FPBDRigidParticleHandle * > & Particles,const FVec3 & WorldLocation)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397842)

Комментарий исходника

```
FindClosest
   Find the closest particle from an array of  particle
   current implementation will pick the closest based on the distance from the center
   future implementation may expose option for more precise queries
   @param Particles array of clustered particles to select from  
   @param WorldLocation world space location to find the closest particle from
```

<a id="sym-1408786"></a>

## Chaos::FRigidClustering::FindChildrenWithinRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 356 · prototype

```
TArray<FPBDRigidParticleHandle * > Chaos::FRigidClustering::FindChildrenWithinRadius(const FPBDRigidClusteredParticleHandle * ClusteredParticle,const FVec3 & WorldLocation,FReal Radius,bool bAlwaysReturnClosest) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397843)

Комментарий исходника

```
FindChildrenWithinRadius
   Find the children of an active cluster from a world position and a radius
   current implementation will pick the closest based on the distance from the center
   future implementation may expose option for more precise queries
   if bAlwaysReturnClosest is checked this will always return  the closest from the location even if the radius does not encompass any center of mass  
   @param ClusteredParticle active cluster handle to query the children from
   @param WorldLocation world space location to find the closest child from
   @param Radius Radius to use from the WorldLocation
   @param bAlwaysReturnClosest if radius query does not return anything still return the closest from the point
```

<a id="sym-1408787"></a>

## Chaos::FRigidClustering::FindParticlesWithinRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 368 · prototype

```
TArray<FPBDRigidParticleHandle * > Chaos::FRigidClustering::FindParticlesWithinRadius(const TArray<FPBDRigidParticleHandle * > & Particles,const FVec3 & WorldLocation,FReal Radius,bool bAlwaysReturnClosest)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397844)

Комментарий исходника

```
FindParticlesWithinRadius
   Find the closest particle from an array of  particle from a world position and a radius 
   current implementation will pick the closest based on the distance from the center
   future implementation may expose option for more precise queries
   if bAlwaysReturnClosest is checked this will always return  the closest from the location even if the radius does not encompass any center of mass
   @param Particles array of clustered particles to select from  
   @param WorldLocation world space location to find the closest particle from
   @param bAlwaysReturnClosest if radius query does not return anything still return the closest from the point
```

<a id="sym-1408788"></a>

## Chaos::FRigidClustering::SetClusterConnectionFactor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 375 · function

```
void Chaos::FRigidClustering::SetClusterConnectionFactor(FReal ClusterConnectionFactorIn)
```

Выполняет присваивание MClusterConnectionFactor из ClusterConnectionFactorIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–375

```
375 Записывает в MClusterConnectionFactor значение ClusterConnectionFactorIn
```

<a id="sym-1408789"></a>

## Chaos::FRigidClustering::SetClusterUnionConnectionType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 376 · function

```
void Chaos::FRigidClustering::SetClusterUnionConnectionType(FClusterCreationParameters::EConnectionMethod ClusterConnectionType)
```

Выполняет присваивание MClusterUnionConnectionType из ClusterConnectionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–376

```
376 Записывает в MClusterUnionConnectionType значение ClusterConnectionType
```

<a id="sym-1408790"></a>

## Chaos::FRigidClustering::GetClusterUnionConnectionType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 377 · function

```
FClusterCreationParameters::EConnectionMethod Chaos::FRigidClustering::GetClusterUnionConnectionType() const
```

AST · строки 377–377

```
377 Возвращает MClusterUnionConnectionType
```

<a id="sym-1408791"></a>

## Chaos::FRigidClustering::ApplySettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 379 · prototype

```
void Chaos::FRigidClustering::ApplySettings(const FChaosSolverConfiguration & Settings)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397884)

<a id="sym-1408792"></a>

## Chaos::FRigidClustering::GenerateConnectionGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 381 · prototype

```
void Chaos::FRigidClustering::GenerateConnectionGraph(const TArray<FPBDRigidParticleHandle * > & Particles,const FClusterCreationParameters & Parameters=FClusterCreationParameters (),const TSet<FPBDRigidParticleHandle * > * FromParticles=nullptr,const TSet<FPBDRigidParticleHandle * > * ToParticles=nullptr)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397845)

<a id="sym-1408793"></a>

## Chaos::FRigidClustering::GenerateConnectionGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 387 · prototype

```
void Chaos::FRigidClustering::GenerateConnectionGraph(Chaos::FPBDRigidClusteredParticleHandle * Parent,const FClusterCreationParameters & Parameters=FClusterCreationParameters ())
```

[Разбор связанной реализации](symbols-1398.md#sym-1397846)

<a id="sym-1408794"></a>

## Chaos::FRigidClustering::ClearConnectionGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 391 · prototype

```
void Chaos::FRigidClustering::ClearConnectionGraph(FPBDRigidClusteredParticleHandle * Parent)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397847)

<a id="sym-1408795"></a>

## Chaos::FRigidClustering::GetTopLevelClusterParents

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 393 · function

```
const TSet<Chaos::FPBDRigidClusteredParticleHandle * > & Chaos::FRigidClustering::GetTopLevelClusterParents() const
```

Границы Ctags · строки 393–393

```
393 Возвращает TopLevelClusterParents
```

<a id="sym-1408796"></a>

## Chaos::FRigidClustering::GetTopLevelClusterParents

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 394 · function

```
TSet<Chaos::FPBDRigidClusteredParticleHandle * > & Chaos::FRigidClustering::GetTopLevelClusterParents()
```

Границы Ctags · строки 394–394

```
394 Возвращает TopLevelClusterParents
```

<a id="sym-1408797"></a>

## Chaos::FRigidClustering::GetEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 396 · function

```
FRigidEvolution & Chaos::FRigidClustering::GetEvolution()
```

Границы Ctags · строки 396–396

```
396 Возвращает MEvolution
```

<a id="sym-1408798"></a>

## Chaos::FRigidClustering::GetEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 397 · function

```
const FRigidEvolution & Chaos::FRigidClustering::GetEvolution() const
```

Границы Ctags · строки 397–397

```
397 Возвращает MEvolution
```

<a id="sym-1408799"></a>

## Chaos::FRigidClustering::SetInternalStrain

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 399 · prototype

```
void Chaos::FRigidClustering::SetInternalStrain(FPBDRigidClusteredParticleHandle * Particle,FRealSingle Strain)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397823)

<a id="sym-1408800"></a>

## Chaos::FRigidClustering::SetExternalStrain

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 400 · prototype

```
void Chaos::FRigidClustering::SetExternalStrain(FPBDRigidClusteredParticleHandle * Particle,FRealSingle Strain)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397824)

<a id="sym-1408801"></a>

## Chaos::FRigidClustering::BuildConvexOptimizer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 408 · prototype

```
void Chaos::FRigidClustering::BuildConvexOptimizer(FPBDRigidClusteredParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397805)

Комментарий исходника

```
BuildConvexOptimizer
   Create the convex optimizer unique ptr and loop over the particle geometry to simplify
   all the convexes within the hierarchy
   @param Particle particle on which the geometry will be simplified
```

<a id="sym-1408802"></a>

## Chaos::FRigidClustering::ShouldUnionsHaveCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 410 · prototype

```
bool Chaos::FRigidClustering::ShouldUnionsHaveCollisionParticles()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397808)

<a id="sym-1408803"></a>

## Chaos::FRigidClustering::GetClusterUnionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 412 · function

```
FClusterUnionManager & Chaos::FRigidClustering::GetClusterUnionManager()
```

Границы Ctags · строки 412–412

```
412 Возвращает ClusterUnionManager
```

<a id="sym-1408804"></a>

## Chaos::FRigidClustering::GetClusterUnionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 413 · function

```
const FClusterUnionManager & Chaos::FRigidClustering::GetClusterUnionManager() const
```

Границы Ctags · строки 413–413

```
413 Возвращает ClusterUnionManager
```

<a id="sym-1408805"></a>

## Chaos::FRigidClustering::GetTopLevelClusterParentsStrained

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 416 · function

```
const TSet<Chaos::FPBDRigidClusteredParticleHandle * > & Chaos::FRigidClustering::GetTopLevelClusterParentsStrained() const
```

Границы Ctags · строки 416–420

```
418 Объявляет — static const TSet<Chaos::FPBDRigidClusteredParticleHandle*> ConstEmptySet;
419 Возвращает ConstEmptySet
```

<a id="sym-1408806"></a>

## Chaos::FRigidClustering::RemoveNodeConnections

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 423 · prototype

```
void Chaos::FRigidClustering::RemoveNodeConnections(FPBDRigidParticleHandle * Child)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397878)

Комментарий исходника

```
Remove connectivity edges for specified particles
```

<a id="sym-1408807"></a>

## Chaos::FRigidClustering::RemoveNodeConnections

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 424 · prototype

```
void Chaos::FRigidClustering::RemoveNodeConnections(FPBDRigidClusteredParticleHandle * Child)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397879)

<a id="sym-1408808"></a>

## Chaos::FRigidClustering::RemoveFilteredNodeConnections

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 427 · function

```
void Chaos::FRigidClustering::RemoveFilteredNodeConnections(FPBDRigidClusteredParticleHandle * ClusteredChild,TFilter && Filter)
```

AST · строки 427–467

```
429 Вызывает check(ClusteredChild != nullptr)
431 Объявляет — constexpr bool bHasFilter = std::is_invocable_r_v < bool, TFilter, const TConnectivityEdge<FReal>&>;
432 Объявляет — TArray<TConnectivityEdge<FReal>>& Edges = ClusteredChild->ConnectivityEdges();
433 Цикл — for (int32 EdgeIndex = Edges.Num() - 1; EdgeIndex >= 0; --EdgeIndex)
435   Объявляет — const TConnectivityEdge<FReal>& Edge = Edges[EdgeIndex];
436   Объявляет — FPBDRigidParticleHandle* Sibling = Edge.Sibling;
437   Если (bHasFilter)
439     Если (!Filter(Edge))
441       Переходит к следующей итерации — continue;
444     Вызывает Edges.RemoveAtSwap(EdgeIndex, EAllowShrinking::No)
447   Вызывает check(Sibling != nullptr)
448   Объявляет — TArray<TConnectivityEdge<FReal>>& OtherEdges = Sibling->CastToClustered()->ConnectivityEdges();
449   Объявляет — const int32 Idx = OtherEdges.IndexOfByKey(ClusteredChild);
450   Если (Idx != INDEX_NONE)
452     Вызывает OtherEdges.RemoveAtSwap(Idx)
456   Вызывает check(OtherEdges.IndexOfByKey(ClusteredChild) == INDEX_NONE)
459 Если (!bHasFilter)
461   Вызывает Edges.SetNum(0)
463 Иначе
465   Вызывает Edges.Shrink()
```

<a id="sym-1408809"></a>

## Chaos::FRigidClustering::CreateNodeConnection

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 470 · function

```
void Chaos::FRigidClustering::CreateNodeConnection(ParticleHandleTypeA * A,ParticleHandleTypeB * B)
```

AST · строки 470–480

```
472 Если (A && B)
474   Вызывает CreateNodeConnection(A->CastToClustered(), B->CastToClustered())
476 Иначе
478   Вызывает ensureMsgf(false, TEXT("CreateNodeConnection asked to connect a null particle, ignoring connection."))
```

<a id="sym-1408810"></a>

## Chaos::FRigidClustering::CreateNodeConnection

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 482 · prototype

```
void Chaos::FRigidClustering::CreateNodeConnection(FPBDRigidClusteredParticleHandle * A,FPBDRigidClusteredParticleHandle * B)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397860)

<a id="sym-1408811"></a>

## Chaos::FRigidClustering::CleanupInternalClustersForProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 489 · prototype

```
void Chaos::FRigidClustering::CleanupInternalClustersForProxies(TArrayView<IPhysicsProxyBase * > Proxies)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397835)

Комментарий исходника

```
CleanupInternalClustersForProxies
For a given set of physics proxies, cleanup any tracked internal clusters that we've marked as being empty.
```

<a id="sym-1408812"></a>

## Chaos::FRigidClustering::HandleConnectivityOnReleaseClusterParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 494 · prototype

```
TSet<FPBDRigidParticleHandle * > Chaos::FRigidClustering::HandleConnectivityOnReleaseClusterParticle(FPBDRigidClusteredParticleHandle * ClusteredParticle,bool bCreateNewClusters)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397829)

Комментарий исходника

```
Handles leveraging the connectivity edges on the children of the clustered particle to produce the desired effects.
```

<a id="sym-1408813"></a>

## Chaos::FRigidClustering::DisableCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 496 · prototype

```
void Chaos::FRigidClustering::DisableCluster(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397851)

<a id="sym-1408814"></a>

## Chaos::FRigidClustering::ShouldThrottleParticleRelease

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 498 · prototype

```
bool Chaos::FRigidClustering::ShouldThrottleParticleRelease() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397880)

<a id="sym-1408815"></a>

## Chaos::FRigidClustering::ThrottleReleasedParticlesIfNecessary

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 499 · prototype

```
void Chaos::FRigidClustering::ThrottleReleasedParticlesIfNecessary(TSet<FPBDRigidParticleHandle * > & Particles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397881)

<a id="sym-1408816"></a>

## Chaos::FRigidClustering::ThrottleReleasedParticlesIfNecessary

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 500 · prototype

```
void Chaos::FRigidClustering::ThrottleReleasedParticlesIfNecessary(TArray<FPBDRigidParticleHandle * > & Particles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397882)

<a id="sym-1408817"></a>

## Chaos::FRigidClustering::DisableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 503 · prototype

```
void Chaos::FRigidClustering::DisableParticle(FPBDRigidParticleHandle * ParticleToDisable,bool bRemoveFromChildrenMap=true)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397852)

Комментарий исходника

```
disable a particle and make sure the related internal structure are up to date
```

<a id="sym-1408818"></a>

## Chaos::FRigidClustering::GetDestructionSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 505 · function

```
const FChaosSolverDestructionSettings & Chaos::FRigidClustering::GetDestructionSettings() const
```

Границы Ctags · строки 505–505

```
505 Возвращает DestructionSettings
```

<a id="sym-1408819"></a>

## Chaos::FRigidClustering::ComputeStrainFromCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 509 · prototype

```
void Chaos::FRigidClustering::ComputeStrainFromCollision(const FPBDCollisionConstraints & CollisionRule,const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397848)

<a id="sym-1408820"></a>

## Chaos::FRigidClustering::ResetCollisionImpulseArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 510 · prototype

```
void Chaos::FRigidClustering::ResetCollisionImpulseArray()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397850)

<a id="sym-1408821"></a>

## Chaos::FRigidClustering::ApplyStrainModifiers

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 511 · prototype

```
void Chaos::FRigidClustering::ApplyStrainModifiers(const TArray<FPBDRigidClusteredParticleHandle * > & StrainedParticles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397853)

<a id="sym-1408822"></a>

## Chaos::FRigidClustering::UpdateConnectivityGraphUsingPointImplicit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 516 · prototype

```
void Chaos::FRigidClustering::UpdateConnectivityGraphUsingPointImplicit(const TArray<FPBDRigidParticleHandle * > & Particles,FReal CollisionThicknessPercent,const TSet<FPBDRigidParticleHandle * > * FromParticles=nullptr,const TSet<FPBDRigidParticleHandle * > * ToParticles=nullptr)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397861)

Комментарий исходника

```
Connectivity
```

<a id="sym-1408823"></a>

## Chaos::FRigidClustering::UpdateConnectivityGraphUsingPointImplicit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 521 · prototype

```
void Chaos::FRigidClustering::UpdateConnectivityGraphUsingPointImplicit(Chaos::FPBDRigidClusteredParticleHandle * Parent,const FClusterCreationParameters & Parameters=FClusterCreationParameters ())
```

[Разбор связанной реализации](symbols-1398.md#sym-1397863)

<a id="sym-1408824"></a>

## Chaos::FRigidClustering::FixConnectivityGraphUsingDelaunayTriangulation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 525 · prototype

```
void Chaos::FRigidClustering::FixConnectivityGraphUsingDelaunayTriangulation(const TArray<FPBDRigidParticleHandle * > & Particles,const FClusterCreationParameters & Parameters=FClusterCreationParameters (),const TSet<FPBDRigidParticleHandle * > * FromParticles=nullptr,const TSet<FPBDRigidParticleHandle * > * ToParticles=nullptr)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397864)

<a id="sym-1408825"></a>

## Chaos::FRigidClustering::FixConnectivityGraphUsingDelaunayTriangulation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 530 · prototype

```
void Chaos::FRigidClustering::FixConnectivityGraphUsingDelaunayTriangulation(Chaos::FPBDRigidClusteredParticleHandle * Parent,const FClusterCreationParameters & Parameters=FClusterCreationParameters ())
```

[Разбор связанной реализации](symbols-1398.md#sym-1397868)

<a id="sym-1408826"></a>

## Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 534 · prototype

```
void Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulation(const TArray<FPBDRigidParticleHandle * > & Particles,const FClusterCreationParameters & Parameters=FClusterCreationParameters (),const TSet<FPBDRigidParticleHandle * > * FromParticles=nullptr,const TSet<FPBDRigidParticleHandle * > * ToParticles=nullptr)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397872)

<a id="sym-1408827"></a>

## Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 539 · prototype

```
void Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulation(const Chaos::FPBDRigidClusteredParticleHandle * Parent,const FClusterCreationParameters & Parameters=FClusterCreationParameters ())
```

[Разбор связанной реализации](symbols-1398.md#sym-1397874)

<a id="sym-1408828"></a>

## Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulationWithBoundsOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 543 · prototype

```
void Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulationWithBoundsOverlaps(const TArray<FPBDRigidParticleHandle * > & Particles,const FClusterCreationParameters & Parameters=FClusterCreationParameters (),const TSet<FPBDRigidParticleHandle * > * FromParticles=nullptr,const TSet<FPBDRigidParticleHandle * > * ToParticles=nullptr)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397875)

<a id="sym-1408829"></a>

## Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulationWithBoundsOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 548 · prototype

```
void Chaos::FRigidClustering::UpdateConnectivityGraphUsingDelaunayTriangulationWithBoundsOverlaps(const Chaos::FPBDRigidClusteredParticleHandle * Parent,const FClusterCreationParameters & Parameters=FClusterCreationParameters ())
```

[Разбор связанной реализации](symbols-1398.md#sym-1397877)

<a id="sym-1408830"></a>

## Chaos::FRigidClustering::RemoveChildFromParent

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 552 · prototype

```
void Chaos::FRigidClustering::RemoveChildFromParent(FPBDRigidParticleHandle * Child,FPBDRigidClusteredParticleHandle * ClusteredParent)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397820)

<a id="sym-1408831"></a>

## Chaos::FRigidClustering::RemoveChildFromParentAndChildrenArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 553 · prototype

```
void Chaos::FRigidClustering::RemoveChildFromParentAndChildrenArray(FPBDRigidParticleHandle * Child,FPBDRigidClusteredParticleHandle * ClusteredParent)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397821)

<a id="sym-1408832"></a>

## Chaos::FRigidClustering::TrackBreakingCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 557 · prototype

```
void Chaos::FRigidClustering::TrackBreakingCollision(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397813)

Комментарий исходника

```
When a body has broken due to contact resolution, record an entry in a set
for the collision and the particle who's momentum should be restored.
```

<a id="sym-1408833"></a>

## Chaos::FRigidClustering::RestoreBreakingMomentum

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 561 · prototype

```
void Chaos::FRigidClustering::RestoreBreakingMomentum()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397815)

Комментарий исходника

```
Restore some percentage of momenta for objects which were involved in collisions
with destroyed GCs
```

<a id="sym-1408834"></a>

## Chaos::FRigidClustering::RemoveFromMomentumRestoringStructures

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 562 · prototype

```
void Chaos::FRigidClustering::RemoveFromMomentumRestoringStructures(const FPBDRigidParticleHandle * ParticleToRemove)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397816)

<a id="sym-1408835"></a>

## Chaos::FRigidClustering::SendBreakingEvent

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 564 · prototype

```
void Chaos::FRigidClustering::SendBreakingEvent(FPBDRigidClusteredParticleHandle * ClusteredParticle,bool bFromCrumble)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397817)

<a id="sym-1408836"></a>

## Chaos::FRigidClustering::SendCrumblingEvent

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 565 · prototype

```
void Chaos::FRigidClustering::SendCrumblingEvent(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397818)

<a id="sym-1408837"></a>

## Chaos::FRigidClustering::ReleaseClusterParticlesImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 567 · prototype

```
TSet<FPBDRigidParticleHandle * > Chaos::FRigidClustering::ReleaseClusterParticlesImpl(FPBDRigidClusteredParticleHandle * ClusteredParticle,bool bForceRelease,bool bCreateNewClusters)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397828)

<a id="sym-1408838"></a>

## Chaos::FRigidClustering::FindIslandsInChildren

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 573 · prototype

```
TArray<FParticleIsland> Chaos::FRigidClustering::FindIslandsInChildren(const FPBDRigidClusteredParticleHandle * ClusteredParticle,bool bTraverseInterclusterEdges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1408839"></a>

## Chaos::FRigidClustering::CreateClustersFromNewIslands

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 574 · prototype

```
TArray<FPBDRigidParticleHandle * > Chaos::FRigidClustering::CreateClustersFromNewIslands(TArray<FParticleIsland> & Islands,FPBDRigidClusteredParticleHandle * ClusteredParent)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397822)

<a id="sym-1408840"></a>

## Chaos::FRigidClustering::UpdateTopLevelParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 576 · prototype

```
void Chaos::FRigidClustering::UpdateTopLevelParticle(FPBDRigidClusteredParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397825)

<a id="sym-1408841"></a>

## Chaos::FRigidClustering::UpdateClusterParticlePropertiesFromChildren

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClustering.h, строка 584 · prototype

```
void Chaos::FRigidClustering::UpdateClusterParticlePropertiesFromChildren(FPBDRigidClusteredParticleHandle * Cluster,const FRigidHandleArray & Children,const TMap<FPBDRigidParticleHandle *,FPBDRigidParticleHandle * > & ChildToParentMap)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397807)

Комментарий исходника

```
This function is a bit more versatile than the name suggests. This function can either be used to update the cluster properties
incrementally or entirely rebuild the properties all over again. This all depends on whether the input children is
either 1) the new children or 2) all the children as well as what those initial properties are set to.
```

<a id="sym-1408842"></a>

## Chaos::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 21 · prototype

```
Chaos::ENUM_CLASS_FLAGS(EInertiaOperations)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1408843"></a>

## Chaos::AdjustClusterInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 28 · prototype

```
void Chaos::AdjustClusterInertia(FPBDRigidClusteredParticleHandle * Cluster,EInertiaOperations InertiaOperations)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397886)

Комментарий исходника

```
MassOffsetOperations & LocalInertiaDropOffDiagonalTerms: Discard off-diagonal inertia terms in particle's local space
```

<a id="sym-1408844"></a>

## Chaos::MoveClusterToMassOffset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 32 · prototype

```
FRigidTransform3 Chaos::MoveClusterToMassOffset(FPBDRigidClusteredParticleHandle * Cluster,EMassOffsetType MassOffsetTypes)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397887)

Комментарий исходника

```
MassOffsetTypes & Position: set X/P of Cluster to its world CoM, and set its CoM to ZeroVector
MassOffsetTypes & Rotation: set R/Q of Cluster to its world RoM, and set its RoM to Identity
```

<a id="sym-1408845"></a>

## Chaos::UpdateKinematicProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 34 · prototype

```
void Chaos::UpdateKinematicProperties(FPBDRigidParticleHandle * Parent,const FRigidClustering::FClusterMap &,FRigidClustering::FRigidEvolution &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2684](symbols-1401.md#sym-1400832) · [строка 295](symbols-1417.md#sym-1416308)

<a id="sym-1408846"></a>

## Chaos::UpdateGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 39 · prototype

```
void Chaos::UpdateGeometry(Chaos::FPBDRigidClusteredParticleHandle * Parent,const TSet<FPBDRigidParticleHandle * > & Children,const FRigidClustering::FClusterMap & ChildrenMap,const Chaos::FImplicitObjectPtr & ProxyGeometry,const FClusterCreationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397892)

<a id="sym-1408847"></a>

## Chaos::BuildScaledGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 47 · prototype

```
void Chaos::BuildScaledGeometry(Chaos::FPBDRigidClusteredParticleHandle * ParticleHandle,const Chaos::FImplicitObjectPtr & ProxyGeometry,const FVector & WorldScale)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397889)

Комментарий исходника

```
Scale proxy geometry and set the result to the particle handle
```

<a id="sym-1408848"></a>

## Chaos::UpdateCollisionFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 50 · prototype

```
void Chaos::UpdateCollisionFlags(Chaos::FPBDRigidClusteredParticleHandle * ParticleHandle,const bool bUseParticleImplicit)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397891)

Комментарий исходника

```
Update the collision acceleration structure and flags
```

<a id="sym-1408849"></a>

## Chaos::UpdateGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 53 · function

```
void Chaos::UpdateGeometry(Chaos::FPBDRigidClusteredParticleHandle * Parent,const TSet<FPBDRigidParticleHandle * > & Children,const FRigidClustering::FClusterMap & ChildrenMap,TSharedPtr<Chaos::FImplicitObject,ESPMode::ThreadSafe> ProxyGeometry,const FClusterCreationParameters & Parameters)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 53–58

```
58 Вызывает check(false)
```

<a id="sym-1408850"></a>

## Chaos::UpdateClusterFilterDataFromChildren

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringAlgo.h, строка 65 · prototype

```
void Chaos::UpdateClusterFilterDataFromChildren(FPBDRigidClusteredParticleHandle * ClusterParent,const TArray<FPBDRigidParticleHandle * > & Children)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397893)

Комментарий исходника

```
Update shapes with first valid filter data from a child. Should be called after a child's filter
is modified to ensure cluster's filters match at least one of the children and isn't stale.
```

<a id="sym-1408851"></a>

## Chaos::CleanCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringCollisionParticleAlgo.h, строка 9 · function

```
TArray<FVec3> Chaos::CleanCollisionParticles(const TArray<FVec3> & Vertices,FAABB3 BBox,const FReal SnapDistance=(FReal)0.01)
```

AST · строки 9–73

```
14 Объявляет — const int32 NumPoints = Vertices.Num();
15 Если (NumPoints <= 1)
16   Возвращает TArray<FVec3>(Vertices)
18 Объявляет — FReal MaxBBoxDim = BBox.Extents().Max();
19 Если (MaxBBoxDim < SnapDistance)
20   Возвращает TArray<FVec3>(&Vertices[0], 1)
22 Вызывает BBox.Thicken(FMath::Max(SnapDistance/10, (FReal)(UE_KINDA_SMALL_NUMBER*10)))
23 Записывает в MaxBBoxDim значение BBox.Extents().Max()
25 Объявляет — const FVec3 PointsCenter = BBox.Center();
26 Объявляет — TArray<FVec3> Points(Vertices);
31 Объявляет — TSet<int64> OccupiedCells;
32 Вызывает OccupiedCells.Reserve(NumPoints)
34 Объявляет — TArray<int32> Redundant;
35 Вызывает Redundant.Reserve(NumPoints)
37 Объявляет — int32 NumCoincident = 0;
38 Объявляет — const int64 Resolution = static_cast<int64>(floor(MaxBBoxDim / FMath::Max(SnapDistance,(FReal)UE_KINDA_SMALL_NUMBER)));
39 Объявляет — const FReal CellSize = static_cast<FReal>(static_cast<double>(MaxBBoxDim) / static_cast<double>(Resolution));
40 Цикл — for (int32 i = 0; i < 2; i++)
42   Вызывает Redundant.Reset()
43   Вызывает OccupiedCells.Reset()
47   Объявляет — const FVec3 GridCenter = FVec3(0) - FVec3(static_cast<FReal>(i) * CellSize / 2);
48   Цикл — for (int32 j = 0; j < Points.Num(); j++)
50     Объявляет — const FVec3 Pos = Points[j] - PointsCenter;
51     Объявляет — const TVec3<int64> Coord( static_cast<int64>(FMath::Floor((Pos[0] - GridCenter[0]) / CellSize + static_cast<double>(Resolution) / 2)), static_cast<int64>(FMath::Floor((Pos[1] - GridCenter[1]) / CellSize + static_cast<double>(Resolution) / 2)), static_cast<int64>(FMath::Floor((Pos[2] - GridCenter[2]) / CellSize + static_cast<double>(Resolution) / 2)));
55     Объявляет — const int64 FlatIdx = ((Coord[0] * Resolution + Coord[1]) * Resolution) + Coord[2];
58     Объявляет — bool AlreadyInSet = false;
59     Вызывает OccupiedCells.Add(FlatIdx, &AlreadyInSet)
60     Если (AlreadyInSet)
61       Вызывает Redundant.Add(j)
64   Цикл — for (int32 j = Redundant.Num(); j--;)
66     Вызывает Points.RemoveAt(Redundant[j])
71 Вызывает Points.SetNum(Points.Num(), EAllowShrinking::Yes)
72 Возвращает Points
```

<a id="sym-1408852"></a>

## Chaos::CleanCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringCollisionParticleAlgo.h, строка 75 · function

```
TArray<FVec3> Chaos::CleanCollisionParticles(const TArray<FVec3> & Vertices,const FReal SnapDistance=(FReal)0.01)
```

AST · строки 75–89

```
79 Если (!Vertices.Num())
81   Возвращает TArray<FVec3>()
83 Объявляет — FAABB3 BBox(FAABB3::EmptyAABB());
84 Перебор — for (const FVec3& Pt : Vertices)
86   Вызывает BBox.GrowToInclude(Pt)
88 Возвращает CleanCollisionParticles(Vertices, BBox, SnapDistance)
```

<a id="sym-1408853"></a>

## Chaos::CleanCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringCollisionParticleAlgo.h, строка 91 · function

```
TArray<FVec3> Chaos::CleanCollisionParticles(FTriangleMesh & TriMesh,const TArrayView<const FVec3> & Vertices,const FReal Fraction)
```

AST · строки 91–134

```
96 Объявляет — TArray<FVec3> CollisionVertices;
97 Если (Fraction <= 0.0)
98   Возвращает CollisionVertices
104 Объявляет — TSet<int32> BoundaryPoints = TriMesh.GetBoundaryPoints();
105 Если (BoundaryPoints.Num())
107   Объявляет — TMap<int32, int32> Remapping = TriMesh.FindCoincidentVertexRemappings(BoundaryPoints.Array(), Vertices);
109   Вызывает TriMesh.RemapVertices(Remapping)
114 Объявляет — TArray<int32> CoincidentVertices;
115 Объявляет — const TArray<int32> Ordering = TriMesh.GetVertexImportanceOrdering(Vertices, &CoincidentVertices, true);
119 Объявляет — const int32 NumGoodPoints = Ordering.Num() - CoincidentVertices.Num();
121 Ветка препроцессора — #if DO_GUARD_SLOW
122   Цикл — for (int i = NumGoodPoints; i < Ordering.Num(); ++i)
124     Вызывает ensure(CoincidentVertices.Contains(Ordering[i]))
128 Вызывает CollisionVertices.AddUninitialized(FMath::Min(NumGoodPoints, static_cast<int32>(ceil(static_cast<FReal>(NumGoodPoints) * Fraction))))
129 Цикл — for (int i = 0; i < CollisionVertices.Num(); i++)
131   Записывает в CollisionVertices[i] значение Vertices[Ordering[i]]
133 Возвращает CollisionVertices
```

<a id="sym-1408854"></a>

## Chaos::CleanCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidClusteringCollisionParticleAlgo.h, строка 136 · function

```
void Chaos::CleanCollisionParticles(FTriangleMesh & TriMesh,const TArrayView<const FVec3> & Vertices,const FReal Fraction,TSet<int32> & ResultingIndices)
```

AST · строки 136–156

```
142 Вызывает ResultingIndices.Reset()
143 Если (Fraction <= 0.0)
144   Завершает вызов без значения
146 Объявляет — TArray<int32> CoincidentVertices;
147 Объявляет — const TArray<int32> Ordering = TriMesh.GetVertexImportanceOrdering(Vertices, &CoincidentVertices, true);
148 Объявляет — int32 NumGoodPoints = Ordering.Num() - CoincidentVertices.Num();
149 Записывает в NumGoodPoints значение FMath::Min(NumGoodPoints, static_cast<int32>(ceil(static_cast<FReal>(NumGoodPoints) * Fraction)))
151 Вызывает ResultingIndices.Reserve(NumGoodPoints)
152 Цикл — for (int32 i = 0; i < NumGoodPoints; i++)
154   Вызывает ResultingIndices.Add(Ordering[i])
```

<a id="sym-1408855"></a>

## Chaos::FPBDRigidDynamicSpringConstraintHandle::FPBDRigidDynamicSpringConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 18 · function

```
Chaos::FPBDRigidDynamicSpringConstraintHandle::FPBDRigidDynamicSpringConstraintHandle()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1408856"></a>

## Chaos::FPBDRigidDynamicSpringConstraintHandle::FPBDRigidDynamicSpringConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 22 · function

```
Chaos::FPBDRigidDynamicSpringConstraintHandle::FPBDRigidDynamicSpringConstraintHandle(FConstraintContainer * InConstraintContainer,int32 InConstraintIndex)
```

AST · строки 22–25

```
23 Инициализирует — : TIndexedContainerConstraintHandle<FPBDRigidDynamicSpringConstraints>(InConstraintContainer, InConstraintIndex)
24 Пустое тело функции.
```

<a id="sym-1408857"></a>

## Chaos::FPBDRigidDynamicSpringConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 27 · prototype

```
FParticlePair Chaos::FPBDRigidDynamicSpringConstraintHandle::GetConstrainedParticles() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397894)

<a id="sym-1408858"></a>

## Chaos::FPBDRigidDynamicSpringConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 29 · function

```
const FConstraintHandleTypeID & Chaos::FPBDRigidDynamicSpringConstraintHandle::StaticType()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FRigidDynamicSpringConstraintHandle"), &FIndexedConstraintHandle::StaticType());
32 Возвращает STypeID
```

<a id="sym-1408859"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::FPBDRigidDynamicSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 49 · function

```
Chaos::FPBDRigidDynamicSpringConstraints::FPBDRigidDynamicSpringConstraints(const FReal InStiffness=(FReal)1.)
```

AST · строки 49–54

```
50 Инициализирует — : TPBDIndexedConstraintContainer<FPBDRigidDynamicSpringConstraints>(FConstraintContainerHandle::StaticType()) , CreationThreshold(1) , MaxSprings(1) , Stiffness(InStiffness)
54 Пустое тело функции.
```

<a id="sym-1408860"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::FPBDRigidDynamicSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 56 · function

```
Chaos::FPBDRigidDynamicSpringConstraints::FPBDRigidDynamicSpringConstraints(TArray<FConstrainedParticlePair> && InConstraints,const FReal InCreationThreshold=(FReal)1.,const int32 InMaxSprings=1,const FReal InStiffness=(FReal)1.)
```

AST · строки 56–77

```
57 Инициализирует — : TPBDIndexedConstraintContainer<FPBDRigidDynamicSpringConstraints>(FConstraintContainerHandle::StaticType()) , Constraints(MoveTemp(InConstraints)) , CreationThreshold(InCreationThreshold) , MaxSprings(InMaxSprings) , Stiffness(InStiffness)
63 Если (Constraints.Num() > 0)
65   Вызывает Handles.Reserve(Constraints.Num())
66   Вызывает Distances.Reserve(Constraints.Num())
67   Вызывает SpringDistances.Reserve(Constraints.Num())
68   Вызывает ConstraintSolverBodies.Reserve(Constraints.Num())
69   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
71     Вызывает Handles.Add(HandleAllocator.AllocHandle(this, ConstraintIndex))
72     Вызывает Distances.Add({})
73     Вызывает SpringDistances.Add({})
74     Вызывает ConstraintSolverBodies.Add({ nullptr, nullptr })
```

<a id="sym-1408861"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::~FPBDRigidDynamicSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 79 · prototype

```
Chaos::FPBDRigidDynamicSpringConstraints::~FPBDRigidDynamicSpringConstraints()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408862"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 88 · function

```
int32 Chaos::FPBDRigidDynamicSpringConstraints::NumConstraints() const
```

Возвращает результат Constraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Constraints.Num()
```

<a id="sym-1408863"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 97 · function

```
FConstraintContainerHandle * Chaos::FPBDRigidDynamicSpringConstraints::AddConstraint(const FConstrainedParticlePair & InConstrainedParticles)
```

AST · строки 97–105

```
99 Вызывает Handles.Add(HandleAllocator.AllocHandle(this, Handles.Num()))
100 Вызывает Constraints.Add(InConstrainedParticles)
101 Вызывает Distances.Add({})
102 Вызывает SpringDistances.Add({})
103 Вызывает ConstraintSolverBodies.Add({ nullptr, nullptr })
104 Возвращает Handles.Last()
```

<a id="sym-1408864"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 110 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::RemoveConstraint(int ConstraintIndex)
```

AST · строки 110–132

```
112 Объявляет — FConstraintContainerHandle* ConstraintHandle = Handles[ConstraintIndex];
113 Если (ConstraintHandle != nullptr)
116   Вызывает HandleAllocator.FreeHandle(ConstraintHandle)
117   Записывает в Handles[ConstraintIndex] значение nullptr
121 Вызывает Constraints.RemoveAtSwap(ConstraintIndex)
122 Вызывает Distances.RemoveAtSwap(ConstraintIndex)
123 Вызывает SpringDistances.RemoveAtSwap(ConstraintIndex)
124 Вызывает ConstraintSolverBodies.RemoveAtSwap(ConstraintIndex)
125 Вызывает Handles.RemoveAtSwap(ConstraintIndex)
128 Если (ConstraintIndex < Handles.Num())
130   Вызывает SetConstraintIndex(Handles[ConstraintIndex], ConstraintIndex)
```

<a id="sym-1408865"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::DisableConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 137 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::DisableConstraints(const TSet<FGeometryParticleHandle * > & RemovedParticles)
```

AST · строки 137–140

```
138 Пустое тело функции.
```

<a id="sym-1408866"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::SetCreationThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 146 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::SetCreationThreshold(const FReal InCreationThreshold)
```

Выполняет присваивание CreationThreshold из InCreationThreshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в CreationThreshold значение InCreationThreshold
```

<a id="sym-1408867"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::SetMaxSprings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 154 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::SetMaxSprings(const int32 InMaxSprings)
```

Выполняет присваивание MaxSprings из InMaxSprings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в MaxSprings значение InMaxSprings
```

<a id="sym-1408868"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 163 · function

```
FHandles & Chaos::FPBDRigidDynamicSpringConstraints::GetConstraintHandles()
```

Границы Ctags · строки 163–166

```
165 Возвращает Handles
```

<a id="sym-1408869"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GetConstConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 167 · function

```
const FHandles & Chaos::FPBDRigidDynamicSpringConstraints::GetConstConstraintHandles() const
```

Границы Ctags · строки 167–170

```
169 Возвращает Handles
```

<a id="sym-1408870"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 173 · function

```
const FConstraintContainerHandle * Chaos::FPBDRigidDynamicSpringConstraints::GetConstraintHandle(int32 ConstraintIndex) const
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 173–176

```
175 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1408871"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 178 · function

```
FConstraintContainerHandle * Chaos::FPBDRigidDynamicSpringConstraints::GetConstraintHandle(int32 ConstraintIndex)
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 178–181

```
180 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1408872"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 187 · function

```
const FConstrainedParticlePair & Chaos::FPBDRigidDynamicSpringConstraints::GetConstrainedParticles(int32 ConstraintIndex) const
```

Возвращает результат индексирования Constraints значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Constraints.

Границы Ctags · строки 187–190

```
189 Возвращает Constraints[ConstraintIndex]
```

<a id="sym-1408873"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::UpdatePositionBasedState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 192 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::UpdatePositionBasedState(const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397895)

<a id="sym-1408874"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 197 · function

```
int32 Chaos::FPBDRigidDynamicSpringConstraints::GetNumConstraints() const
```

Возвращает результат NumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает NumConstraints()
```

<a id="sym-1408875"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 198 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::ResetConstraints()
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1408876"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 199 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397896)

<a id="sym-1408877"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 200 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::PrepareTick()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1408878"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 201 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::UnprepareTick()
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1408879"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 206 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397897)

Комментарий исходника

```

TSimpleConstraintContainerSolver API - used by RBAN solvers
```

<a id="sym-1408880"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 207 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::GatherInput(const FReal Dt)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1408881"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 208 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397898)

<a id="sym-1408882"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 209 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397899)

<a id="sym-1408883"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 210 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1408884"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 211 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1408885"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 216 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::AddBodies(const TArrayView<int32> & ConstraintIndices,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397900)

Комментарий исходника

```

TIndexedConstraintContainerSolver API - used by World solvers
```

<a id="sym-1408886"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 217 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::GatherInput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1408887"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 218 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::ScatterOutput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397901)

<a id="sym-1408888"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 219 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::ApplyPositionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397902)

<a id="sym-1408889"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 220 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::ApplyVelocityConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1408890"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 221 · function

```
void Chaos::FPBDRigidDynamicSpringConstraints::ApplyProjectionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1408891"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 228 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::AddBodies(const int32 ConstraintIndex,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397903)

<a id="sym-1408892"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::ApplySingle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 229 · prototype

```
void Chaos::FPBDRigidDynamicSpringConstraints::ApplySingle(const FReal Dt,int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397905)

<a id="sym-1408893"></a>

## Chaos::FPBDRigidDynamicSpringConstraints::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidDynamicSpringConstraints.h, строка 231 · prototype

```
FVec3 Chaos::FPBDRigidDynamicSpringConstraints::GetDelta(const FVec3 & WorldSpaceX1,const FVec3 & WorldSpaceX2,const int32 ConstraintIndex,const int32 SpringIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397904)

<a id="sym-1408894"></a>

## Chaos::EnsureSleepingObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 18 · prototype

```
void Chaos::EnsureSleepingObjectState(EObjectStateType ObjectState)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397906)

<a id="sym-1408895"></a>

## Chaos::TPBDRigidParticles::TPBDRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 30 · function

```
Chaos::TPBDRigidParticles::TPBDRigidParticles()
```

AST · строки 30–35

```
31 Инициализирует — : TRigidParticles<T, d>()
33 Записывает в this->MParticleType значение EParticleType::Rigid
34 Вызывает RegisterArrays()
```

<a id="sym-1408896"></a>

## Chaos::TPBDRigidParticles::TPBDRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 36 · prototype

```
Chaos::TPBDRigidParticles::TPBDRigidParticles(const TPBDRigidParticles<T,d> & Other)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1408897"></a>

## Chaos::TPBDRigidParticles::TPBDRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 37 · function

```
Chaos::TPBDRigidParticles::TPBDRigidParticles(TPBDRigidParticles<T,d> && Other)
```

AST · строки 37–47

```
38 Инициализирует — : TRigidParticles<T, d>(MoveTemp(Other)) , MP(MoveTemp(Other.MP)) , MQ(MoveTemp(Other.MQ)) , MPreV(MoveTemp(Other.MPreV)) , MPreW(MoveTemp(Other.MPreW)) , MSolverBodyIndex(MoveTemp(Other.MSolverBodyIndex))
45 Записывает в this->MParticleType значение EParticleType::Rigid
46 Вызывает RegisterArrays()
```

<a id="sym-1408898"></a>

## Chaos::TPBDRigidParticles::~TPBDRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 49 · prototype

```
Chaos::TPBDRigidParticles::~TPBDRigidParticles()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1408899"></a>

## Chaos::TPBDRigidParticles::RegisterArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 51 · function

```
void Chaos::TPBDRigidParticles::RegisterArrays()
```

AST · строки 51–58

```
53 Вызывает TArrayCollection::AddArray(&MP)
54 Вызывает TArrayCollection::AddArray(&MQ)
55 Вызывает TArrayCollection::AddArray(&MPreV)
56 Вызывает TArrayCollection::AddArray(&MPreW)
57 Вызывает TArrayCollection::AddArray(&MSolverBodyIndex)
```

<a id="sym-1408900"></a>

## Chaos::TPBDRigidParticles::P

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 61 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticles::P(const int32 index) const
```

Возвращает результат индексирования MP значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MP.

Границы Ctags · строки 61–61

```
61 Возвращает MP[index]
```

<a id="sym-1408901"></a>

## Chaos::TPBDRigidParticles::P

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 63 · function

```
TVector<T,d> & Chaos::TPBDRigidParticles::P(const int32 index)
```

Возвращает результат индексирования MP значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MP.

Границы Ctags · строки 63–63

```
63 Возвращает MP[index]
```

<a id="sym-1408902"></a>

## Chaos::TPBDRigidParticles::GetP

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 64 · function

```
const TVector<T,d> & Chaos::TPBDRigidParticles::GetP(const int32 index) const
```

Возвращает результат индексирования MP значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MP.

Границы Ctags · строки 64–64

```
64 Возвращает MP[index]
```

<a id="sym-1408903"></a>

## Chaos::TPBDRigidParticles::SetP

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 65 · function

```
void Chaos::TPBDRigidParticles::SetP(const int32 index,const TVector<T,d> & InP)
```

AST · строки 65–65

```
65 Записывает в MP[index] значение InP
```

<a id="sym-1408904"></a>

## Chaos::TPBDRigidParticles::Q

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 68 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticles::Q(const int32 index) const
```

AST · строки 68–68

```
68 Возвращает TRotation<T, d>(MQ[index])
```

<a id="sym-1408905"></a>

## Chaos::TPBDRigidParticles::Q

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 70 · function

```
TRotation<T,d> Chaos::TPBDRigidParticles::Q(const int32 index)
```

AST · строки 70–70

```
70 Возвращает TRotation<T, d>(MQ[index])
```

<a id="sym-1408906"></a>

## Chaos::TPBDRigidParticles::GetQ

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 71 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticles::GetQ(const int32 index) const
```

AST · строки 71–71

```
71 Возвращает TRotation<T, d>(MQ[index])
```

<a id="sym-1408907"></a>

## Chaos::TPBDRigidParticles::SetQ

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 72 · function

```
void Chaos::TPBDRigidParticles::SetQ(const int32 index,const TRotation<T,d> & InQ)
```

AST · строки 72–72

```
72 Записывает в MQ[index] значение TRotation<FRealSingle, d>(InQ)
```

<a id="sym-1408908"></a>

## Chaos::TPBDRigidParticles::GetQf

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 73 · function

```
const TRotation<FRealSingle,d> Chaos::TPBDRigidParticles::GetQf(const int32 index) const
```

Возвращает результат индексирования MQ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MQ.

AST · строки 73–73

```
73 Возвращает MQ[index]
```

<a id="sym-1408909"></a>

## Chaos::TPBDRigidParticles::SetQf

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 74 · function

```
void Chaos::TPBDRigidParticles::SetQf(const int32 index,const TRotation<FRealSingle,d> & InQ)
```

AST · строки 74–74

```
74 Записывает в MQ[index] значение InQ
```

<a id="sym-1408910"></a>

## Chaos::TPBDRigidParticles::PreV

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 77 · function

```
const TVector<T,d> Chaos::TPBDRigidParticles::PreV(const int32 index) const
```

AST · строки 77–77

```
77 Возвращает TVector<T, d>(MPreV[index])
```

<a id="sym-1408911"></a>

## Chaos::TPBDRigidParticles::PreV

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 79 · function

```
TVector<T,d> Chaos::TPBDRigidParticles::PreV(const int32 index)
```

AST · строки 79–79

```
79 Возвращает TVector<T, d>(MPreV[index])
```

<a id="sym-1408912"></a>

## Chaos::TPBDRigidParticles::GetPreV

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 80 · function

```
const TVector<T,d> Chaos::TPBDRigidParticles::GetPreV(const int32 index) const
```

AST · строки 80–80

```
80 Возвращает TVector<T, d>(MPreV[index])
```

<a id="sym-1408913"></a>

## Chaos::TPBDRigidParticles::SetPreV

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 81 · function

```
void Chaos::TPBDRigidParticles::SetPreV(const int32 index,const TVector<T,d> & InPreV)
```

AST · строки 81–81

```
81 Записывает в MPreV[index] значение TVector<FRealSingle, d>(InPreV)
```

<a id="sym-1408914"></a>

## Chaos::TPBDRigidParticles::GetPreVf

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 82 · function

```
const TVector<FRealSingle,d> Chaos::TPBDRigidParticles::GetPreVf(const int32 index) const
```

Возвращает результат индексирования MPreV значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MPreV.

AST · строки 82–82

```
82 Возвращает MPreV[index]
```

<a id="sym-1408915"></a>

## Chaos::TPBDRigidParticles::SetPreVf

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 83 · function

```
void Chaos::TPBDRigidParticles::SetPreVf(const int32 index,const TVector<FRealSingle,d> & InPreV)
```

AST · строки 83–83

```
83 Записывает в MPreV[index] значение InPreV
```

<a id="sym-1408916"></a>

## Chaos::TPBDRigidParticles::PreW

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 86 · function

```
const TVector<T,d> Chaos::TPBDRigidParticles::PreW(const int32 index) const
```

Возвращает результат индексирования MPreW значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MPreW.

AST · строки 86–86

```
86 Возвращает MPreW[index]
```

<a id="sym-1408917"></a>

## Chaos::TPBDRigidParticles::PreW

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 88 · function

```
TVector<T,d> Chaos::TPBDRigidParticles::PreW(const int32 index)
```

Возвращает результат индексирования MPreW значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MPreW.

AST · строки 88–88

```
88 Возвращает MPreW[index]
```

<a id="sym-1408918"></a>

## Chaos::TPBDRigidParticles::GetPreW

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 89 · function

```
const TVector<T,d> Chaos::TPBDRigidParticles::GetPreW(const int32 index) const
```

Возвращает результат индексирования MPreW значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MPreW.

AST · строки 89–89

```
89 Возвращает MPreW[index]
```

<a id="sym-1408919"></a>

## Chaos::TPBDRigidParticles::SetPreW

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 90 · function

```
void Chaos::TPBDRigidParticles::SetPreW(const int32 index,const TVector<T,d> & InPreW)
```

AST · строки 90–90

```
90 Записывает в MPreW[index] значение TVector<FRealSingle, d>(InPreW)
```

<a id="sym-1408920"></a>

## Chaos::TPBDRigidParticles::GetPreWf

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 91 · function

```
const TVector<FRealSingle,d> Chaos::TPBDRigidParticles::GetPreWf(const int32 index) const
```

Возвращает результат индексирования MPreW значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MPreW.

AST · строки 91–91

```
91 Возвращает MPreW[index]
```

<a id="sym-1408921"></a>

## Chaos::TPBDRigidParticles::SetPreWf

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 92 · function

```
void Chaos::TPBDRigidParticles::SetPreWf(const int32 index,const TVector<FRealSingle,d> & InPreW)
```

AST · строки 92–92

```
92 Записывает в MPreW[index] значение InPreW
```

<a id="sym-1408922"></a>

## Chaos::TPBDRigidParticles::XCom

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 95 · function

```
const TVector<T,d> Chaos::TPBDRigidParticles::XCom(const int32 index) const
```

AST · строки 95–95

```
95 Возвращает this->GetX(index) + this->GetR(index).RotateVector(CenterOfMass(index))
```

<a id="sym-1408923"></a>

## Chaos::TPBDRigidParticles::PCom

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 96 · function

```
const TVector<T,d> Chaos::TPBDRigidParticles::PCom(const int32 index) const
```

AST · строки 96–96

```
96 Возвращает this->GetP(index) + this->GetQ(index).RotateVector(CenterOfMass(index))
```

<a id="sym-1408924"></a>

## Chaos::TPBDRigidParticles::RCom

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 99 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticles::RCom(const int32 index) const
```

AST · строки 99–99

```
99 Возвращает this->GetR(index) * RotationOfMass(index)
```

<a id="sym-1408925"></a>

## Chaos::TPBDRigidParticles::QCom

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 100 · function

```
const TRotation<T,d> Chaos::TPBDRigidParticles::QCom(const int32 index) const
```

AST · строки 100–100

```
100 Возвращает this->GetQ(index) * RotationOfMass(index)
```

<a id="sym-1408926"></a>

## Chaos::TPBDRigidParticles::SetTransformPQCom

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 102 · function

```
void Chaos::TPBDRigidParticles::SetTransformPQCom(const int32 index,const TVector<T,d> & InPCom,const TRotation<T,d> & InQCom)
```

AST · строки 102–106

```
104 Вызывает SetQ(index, InQCom * RotationOfMass(index).Inverse())
105 Вызывает SetP(index, InPCom - GetQ(index) * CenterOfMass(index))
```

<a id="sym-1408927"></a>

## Chaos::TPBDRigidParticles::SolverBodyIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 110 · function

```
int32 Chaos::TPBDRigidParticles::SolverBodyIndex(const int32 index) const
```

Возвращает результат индексирования MSolverBodyIndex значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MSolverBodyIndex.

AST · строки 110–110

```
110 Возвращает MSolverBodyIndex[index]
```

<a id="sym-1408928"></a>

## Chaos::TPBDRigidParticles::SetSolverBodyIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 111 · function

```
void Chaos::TPBDRigidParticles::SetSolverBodyIndex(const int32 index,const int32 InSolverBodyIndex)
```

AST · строки 111–111

```
111 Записывает в MSolverBodyIndex[index] значение InSolverBodyIndex
```

<a id="sym-1408929"></a>

## Chaos::TPBDRigidParticles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 115 · function

```
const THandleType * Chaos::TPBDRigidParticles::Handle(int32 Index) const
```

AST · строки 115–115

```
115 Возвращает reinterpret_cast<const THandleType*>(TGeometryParticles<T,d>::Handle(Index))
```

<a id="sym-1408930"></a>

## Chaos::TPBDRigidParticles::Handle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 118 · function

```
THandleType * Chaos::TPBDRigidParticles::Handle(int32 Index)
```

AST · строки 118–118

```
118 Возвращает reinterpret_cast<THandleType*>(TGeometryParticles<T, d>::Handle(Index))
```

<a id="sym-1408931"></a>

## Chaos::TPBDRigidParticles::SetSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 120 · function

```
void Chaos::TPBDRigidParticles::SetSleeping(int32 Index,bool bSleeping)
```

AST · строки 120–157

```
122 Если (Sleeping(Index) && bSleeping == false)
124   Вызывает SetPreV(Index, this->GetV(Index))
125   Вызывает SetPreW(Index, this->GetW(Index))
127 Иначе
127   Если (bSleeping)
130     Вызывает this->SetV(Index, FVec3(0))
131     Вызывает this->SetW(Index, FVec3(0))
134 Объявляет — bool CurrentlySleeping = this->ObjectState(Index) == EObjectStateType::Sleeping;
135 Если (CurrentlySleeping != bSleeping)
137   Объявляет — TGeometryParticleHandle<T, d>* Particle = reinterpret_cast<TGeometryParticleHandle<T, d>*>(this->Handle(Index));
138   Вызывает this->AddSleepData(Particle, bSleeping)
142 Если (this->ObjectState(Index) == EObjectStateType::Dynamic || this->ObjectState(Index) == EObjectStateType::Sleeping)
144   Записывает в this->ObjectState(Index) значение bSleeping ? EObjectStateType::Sleeping : EObjectStateType::Dynamic
148 Если (this->ObjectState(Index) == EObjectStateType::Kinematic && bSleeping)
150   Записывает в this->ObjectState(Index) значение EObjectStateType::Sleeping
153 Если (bSleeping)
155   Вызывает EnsureSleepingObjectState(this->ObjectState(Index))
```

<a id="sym-1408932"></a>

## Chaos::TPBDRigidParticles::SetObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 159 · function

```
void Chaos::TPBDRigidParticles::SetObjectState(int32 Index,EObjectStateType InObjectState)
```

AST · строки 159–204

```
161 Объявляет — const EObjectStateType CurrentState = this->ObjectState(Index);
163 Если (CurrentState == EObjectStateType::Uninitialized)
166   Записывает в this->InvM(Index) значение 0.0f
167   Записывает в this->InvI(Index) значение TVec3<FRealSingle>(0)
170 Если ((CurrentState == EObjectStateType::Dynamic || CurrentState == EObjectStateType::Sleeping) && (InObjectState == EObjectStateType::Kinematic || InObjectState == EObjectStateType::Static))
173   Записывает в this->InvM(Index) значение 0.0f
174   Записывает в this->InvI(Index) значение TVec3<FRealSingle>(0)
176 Иначе
176   Если ((CurrentState == EObjectStateType::Kinematic || CurrentState == EObjectStateType::Static || CurrentState == EObjectStateType::Uninitialized) && (InObjectState == EObjectStateType::Dynamic || InObjectState == EObjectStateType::Sleeping))
179     Записывает в this->InvM(Index) значение FMath::IsNearlyZero(this->M(Index)) ? 0.0f : 1.f / this->M(Index)
180     Записывает в this->InvI(Index) значение (this->I(Index).IsNearlyZero() || FMath::IsNearlyZero(this->M(Index))) ? TVec3<FRealSingle>::ZeroVector : TVec3<FRealSingle>( 1.f / this->I(Index)[0], 1.f / this->I(Index)[1], 1.f / this->I(Index)[2])
186     Вызывает this->SetP(Index, this->GetX(Index))
187     Вызывает this->SetQf(Index, this->GetRf(Index))
189   Иначе
189     Если (InObjectState == EObjectStateType::Sleeping)
191       Вызывает SetSleeping(Index, true)
192       Завершает вызов без значения
195 Объявляет — const bool bCurrentSleeping = this->ObjectState(Index) == EObjectStateType::Sleeping;
196 Объявляет — const bool bNewSleeping = InObjectState == EObjectStateType::Sleeping;
197 Если (bCurrentSleeping != bNewSleeping)
199   Объявляет — TGeometryParticleHandle<T, d>* Particle = reinterpret_cast<TGeometryParticleHandle<T, d>*>(this->Handle(Index));
200   Вызывает this->AddSleepData(Particle, bNewSleeping)
203 Записывает в this->ObjectState(Index) значение InObjectState
```

<a id="sym-1408933"></a>

## Chaos::TPBDRigidParticles::SetSleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 206 · function

```
void Chaos::TPBDRigidParticles::SetSleepType(int32 Index,ESleepType InSleepType)
```

AST · строки 206–214

```
208 Если (InSleepType == ESleepType::NeverSleep && this->ObjectState(Index) == EObjectStateType::Sleeping)
210   Вызывает SetObjectState(Index, EObjectStateType::Dynamic)
213 Записывает в this->SleepType(Index) значение InSleepType
```

<a id="sym-1408934"></a>

## Chaos::TPBDRigidParticles::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 216 · function

```
FString Chaos::TPBDRigidParticles::ToString(int32 index) const
```

AST · строки 216–220

```
218 Объявляет — FString BaseString = TRigidParticles<T, d>::ToString(index);
219 Возвращает FString::Printf(TEXT("%s, MP:%s, MQ:%s, MPreV:%s, MPreW:%s"), *BaseString, *GetP(index).ToString(), *GetQ(index).ToString(), *GetPreV(index).ToString(), *GetPreW(index).ToString())
```

<a id="sym-1408935"></a>

## Chaos::TPBDRigidParticles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 222 · function

```
void Chaos::TPBDRigidParticles::Serialize(FChaosArchive & Ar)
```

AST · строки 222–272

```
224 Вызывает TRigidParticles<T, d>::Serialize(Ar)
226 Операция — Ar << MP
228 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
229 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::SinglePrecisonParticleDataPT)
231   Операция — Ar << MQ << MPreV << MPreW
233 Иначе
235   Объявляет — TArrayCollectionArray<TRotation<FReal, d>> QDouble;
236   Вызывает QDouble.Resize(MQ.Num())
237   Цикл — for (int32 Index = 0; Index < MQ.Num(); ++Index)
239     Записывает в QDouble[Index] значение TRotation<FReal, d >(MQ[Index])
241   Объявляет — TArrayCollectionArray<TVector<FReal, d>> PreVDouble;
242   Вызывает PreVDouble.Resize(MPreV.Num())
243   Цикл — for (int32 Index = 0; Index < MPreV.Num(); ++Index)
245     Записывает в PreVDouble[Index] значение TVector<FReal, d >(MPreV[Index])
247   Объявляет — TArrayCollectionArray<TVector<FReal, d>> PreWDouble;
248   Вызывает PreWDouble.Resize(MPreW.Num())
249   Цикл — for (int32 Index = 0; Index < MPreW.Num(); ++Index)
251     Записывает в PreWDouble[Index] значение TVector<FReal, d >(MPreW[Index])
254   Операция — Ar << QDouble << PreVDouble << PreWDouble
256   Вызывает MQ.Resize(QDouble.Num())
257   Цикл — for (int32 Index = 0; Index < QDouble.Num(); ++Index)
259     Записывает в MQ[Index] значение TRotation<FRealSingle, d >(QDouble[Index])
261   Вызывает MPreV.Resize(PreVDouble.Num())
262   Цикл — for (int32 Index = 0; Index < PreVDouble.Num(); ++Index)
264     Записывает в MPreV[Index] значение TVector<FRealSingle, d >(PreVDouble[Index])
266   Вызывает MPreW.Resize(PreWDouble.Num())
267   Цикл — for (int32 Index = 0; Index < PreWDouble.Num(); ++Index)
269     Записывает в MPreW[Index] значение TVector<FRealSingle, d >(PreWDouble[Index])
```

<a id="sym-1408936"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidParticles.h, строка 285 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TPBDRigidParticles<T,d> & Particles)
```

Границы Ctags · строки 285–289

```
287 Вызывает Particles.Serialize(Ar)
288 Возвращает Ar
```

<a id="sym-1408937"></a>

## Chaos::FPBDRigidSpringConstraintHandle::FPBDRigidSpringConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 19 · function

```
Chaos::FPBDRigidSpringConstraintHandle::FPBDRigidSpringConstraintHandle()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1408938"></a>

## Chaos::FPBDRigidSpringConstraintHandle::FPBDRigidSpringConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 23 · function

```
Chaos::FPBDRigidSpringConstraintHandle::FPBDRigidSpringConstraintHandle(FConstraintContainer * InConstraintContainer,int32 InConstraintIndex)
```

AST · строки 23–26

```
24 Инициализирует — : TIndexedContainerConstraintHandle<FPBDRigidSpringConstraints>(InConstraintContainer, InConstraintIndex)
25 Пустое тело функции.
```

<a id="sym-1408939"></a>

## Chaos::FPBDRigidSpringConstraintHandle::GetConstraintPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 28 · prototype

```
const TVector<FVec3,2> & Chaos::FPBDRigidSpringConstraintHandle::GetConstraintPositions() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397907)

<a id="sym-1408940"></a>

## Chaos::FPBDRigidSpringConstraintHandle::SetConstraintPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 29 · prototype

```
void Chaos::FPBDRigidSpringConstraintHandle::SetConstraintPositions(const TVector<FVec3,2> & ConstraintPositions)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397908)

<a id="sym-1408941"></a>

## Chaos::FPBDRigidSpringConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 31 · prototype

```
FParticlePair Chaos::FPBDRigidSpringConstraintHandle::GetConstrainedParticles() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397909)

<a id="sym-1408942"></a>

## Chaos::FPBDRigidSpringConstraintHandle::GetRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 34 · prototype

```
FReal Chaos::FPBDRigidSpringConstraintHandle::GetRestLength() const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397910)

Комментарий исходника

```
Get the rest length of the spring
```

<a id="sym-1408943"></a>

## Chaos::FPBDRigidSpringConstraintHandle::SetRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 35 · prototype

```
void Chaos::FPBDRigidSpringConstraintHandle::SetRestLength(const FReal SpringLength)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397911)

<a id="sym-1408944"></a>

## Chaos::FPBDRigidSpringConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 37 · function

```
const FConstraintHandleTypeID & Chaos::FPBDRigidSpringConstraintHandle::StaticType()
```

Границы Ctags · строки 37–41

```
39 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FRigidSpringConstraintHandle"), &FIndexedConstraintHandle::StaticType());
40 Возвращает STypeID
```

<a id="sym-1408945"></a>

## Chaos::FPBDRigidSpringConstraints::FPBDRigidSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 56 · prototype

```
Chaos::FPBDRigidSpringConstraints::FPBDRigidSpringConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397912)

<a id="sym-1408946"></a>

## Chaos::FPBDRigidSpringConstraints::~FPBDRigidSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 57 · prototype

```
Chaos::FPBDRigidSpringConstraints::~FPBDRigidSpringConstraints()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397913)

<a id="sym-1408947"></a>

## Chaos::FPBDRigidSpringConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 65 · function

```
int32 Chaos::FPBDRigidSpringConstraints::NumConstraints() const
```

Возвращает результат Constraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Constraints.Num()
```

<a id="sym-1408948"></a>

## Chaos::FPBDRigidSpringConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 77 · prototype

```
FConstraintContainerHandle * Chaos::FPBDRigidSpringConstraints::AddConstraint(const FConstrainedParticlePair & InConstrainedParticles,const TVector<FVec3,2> & InLocations,FReal Stiffness,FReal Damping,FReal RestLength)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397914)

Комментарий исходника

```
Add a constraint initialized from current world-space particle positions.
You would use this method when your objects are already positioned in the world.

\param InConstrainedParticles the two particles connected by the spring
\param InLocations the world-space locations of the spring connectors on each particle
```

<a id="sym-1408949"></a>

## Chaos::FPBDRigidSpringConstraints::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 82 · prototype

```
void Chaos::FPBDRigidSpringConstraints::RemoveConstraint(int ConstraintIndex)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397915)

Комментарий исходника

```
Remove the specified constraint.
```

<a id="sym-1408950"></a>

## Chaos::FPBDRigidSpringConstraints::DisableConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 87 · function

```
void Chaos::FPBDRigidSpringConstraints::DisableConstraints(const TSet<TGeometryParticleHandle<FReal,3> * > & RemovedParticles)
```

AST · строки 87–90

```
88 Пустое тело функции.
```

<a id="sym-1408951"></a>

## Chaos::FPBDRigidSpringConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 96 · function

```
FHandles & Chaos::FPBDRigidSpringConstraints::GetConstraintHandles()
```

Границы Ctags · строки 96–99

```
98 Возвращает Handles
```

<a id="sym-1408952"></a>

## Chaos::FPBDRigidSpringConstraints::GetConstConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 100 · function

```
const FHandles & Chaos::FPBDRigidSpringConstraints::GetConstConstraintHandles() const
```

Границы Ctags · строки 100–103

```
102 Возвращает Handles
```

<a id="sym-1408953"></a>

## Chaos::FPBDRigidSpringConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 105 · function

```
const FConstraintContainerHandle * Chaos::FPBDRigidSpringConstraints::GetConstraintHandle(int32 ConstraintIndex) const
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 105–108

```
107 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1408954"></a>

## Chaos::FPBDRigidSpringConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 110 · function

```
FConstraintContainerHandle * Chaos::FPBDRigidSpringConstraints::GetConstraintHandle(int32 ConstraintIndex)
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 110–113

```
112 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1408955"></a>

## Chaos::FPBDRigidSpringConstraints::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 118 · function

```
const FConstrainedParticlePair & Chaos::FPBDRigidSpringConstraints::GetConstrainedParticles(int32 ConstraintIndex) const
```

Возвращает результат индексирования Constraints значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Constraints.

Границы Ctags · строки 118–121

```
120 Возвращает Constraints[ConstraintIndex]
```

<a id="sym-1408956"></a>

## Chaos::FPBDRigidSpringConstraints::GetConstraintPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 126 · function

```
const TVector<FVec3,2> & Chaos::FPBDRigidSpringConstraints::GetConstraintPositions(int ConstraintIndex) const
```

Возвращает результат индексирования Distances значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Distances.

Границы Ctags · строки 126–129

```
128 Возвращает Distances[ConstraintIndex]
```

<a id="sym-1408957"></a>

## Chaos::FPBDRigidSpringConstraints::SetConstraintPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 134 · function

```
void Chaos::FPBDRigidSpringConstraints::SetConstraintPositions(int ConstraintIndex,const TVector<FVec3,2> & ConstraintPositions)
```

AST · строки 134–137

```
136 Записывает в Distances[ConstraintIndex] значение ConstraintPositions
```

<a id="sym-1408958"></a>

## Chaos::FPBDRigidSpringConstraints::GetRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 142 · function

```
FReal Chaos::FPBDRigidSpringConstraints::GetRestLength(int32 ConstraintIndex) const
```

AST · строки 142–145

```
144 Возвращает SpringSettings[ConstraintIndex].RestLength
```

<a id="sym-1408959"></a>

## Chaos::FPBDRigidSpringConstraints::SetRestLength

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 150 · function

```
void Chaos::FPBDRigidSpringConstraints::SetRestLength(int32 ConstraintIndex,const FReal SpringLength)
```

AST · строки 150–153

```
152 Записывает в SpringSettings[ConstraintIndex].RestLength значение SpringLength
```

<a id="sym-1408960"></a>

## Chaos::FPBDRigidSpringConstraints::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 159 · function

```
int32 Chaos::FPBDRigidSpringConstraints::GetNumConstraints() const
```

Возвращает результат NumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает NumConstraints()
```

<a id="sym-1408961"></a>

## Chaos::FPBDRigidSpringConstraints::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 160 · function

```
void Chaos::FPBDRigidSpringConstraints::ResetConstraints()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1408962"></a>

## Chaos::FPBDRigidSpringConstraints::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 161 · prototype

```
void Chaos::FPBDRigidSpringConstraints::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397918)

<a id="sym-1408963"></a>

## Chaos::FPBDRigidSpringConstraints::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 162 · function

```
void Chaos::FPBDRigidSpringConstraints::PrepareTick()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1408964"></a>

## Chaos::FPBDRigidSpringConstraints::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 163 · function

```
void Chaos::FPBDRigidSpringConstraints::UnprepareTick()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1408965"></a>

## Chaos::FPBDRigidSpringConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 168 · prototype

```
void Chaos::FPBDRigidSpringConstraints::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397919)

Комментарий исходника

```

TSimpleConstraintContainerSolver API - used by RBAN solvers
```

<a id="sym-1408966"></a>

## Chaos::FPBDRigidSpringConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 169 · function

```
void Chaos::FPBDRigidSpringConstraints::GatherInput(const FReal Dt)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1408967"></a>

## Chaos::FPBDRigidSpringConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 170 · prototype

```
void Chaos::FPBDRigidSpringConstraints::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397920)

<a id="sym-1408968"></a>

## Chaos::FPBDRigidSpringConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 171 · prototype

```
void Chaos::FPBDRigidSpringConstraints::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397921)

<a id="sym-1408969"></a>

## Chaos::FPBDRigidSpringConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 172 · function

```
void Chaos::FPBDRigidSpringConstraints::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1408970"></a>

## Chaos::FPBDRigidSpringConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 173 · function

```
void Chaos::FPBDRigidSpringConstraints::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1408971"></a>

## Chaos::FPBDRigidSpringConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 178 · prototype

```
void Chaos::FPBDRigidSpringConstraints::AddBodies(const TArrayView<int32> & ConstraintIndices,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397922)

Комментарий исходника

```

TIndexedConstraintContainerSolver API - used by World solvers
```

<a id="sym-1408972"></a>

## Chaos::FPBDRigidSpringConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 179 · function

```
void Chaos::FPBDRigidSpringConstraints::GatherInput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1408973"></a>

## Chaos::FPBDRigidSpringConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 180 · prototype

```
void Chaos::FPBDRigidSpringConstraints::ScatterOutput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397923)

<a id="sym-1408974"></a>

## Chaos::FPBDRigidSpringConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 181 · prototype

```
void Chaos::FPBDRigidSpringConstraints::ApplyPositionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397924)

<a id="sym-1408975"></a>

## Chaos::FPBDRigidSpringConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 182 · function

```
void Chaos::FPBDRigidSpringConstraints::ApplyVelocityConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1408976"></a>

## Chaos::FPBDRigidSpringConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 183 · function

```
void Chaos::FPBDRigidSpringConstraints::ApplyProjectionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1408977"></a>

## Chaos::FPBDRigidSpringConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 190 · prototype

```
void Chaos::FPBDRigidSpringConstraints::AddBodies(const int32 ConstraintIndex,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397925)

<a id="sym-1408978"></a>

## Chaos::FPBDRigidSpringConstraints::ApplyPhase1Single

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 191 · prototype

```
void Chaos::FPBDRigidSpringConstraints::ApplyPhase1Single(const FReal Dt,int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397926)

<a id="sym-1408979"></a>

## Chaos::FPBDRigidSpringConstraints::InitDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 193 · prototype

```
void Chaos::FPBDRigidSpringConstraints::InitDistance(int32 ConstraintIndex,const FVec3 & Location0,const FVec3 & Location1)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397916)

<a id="sym-1408980"></a>

## Chaos::FPBDRigidSpringConstraints::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidSpringConstraints.h, строка 195 · prototype

```
FVec3 Chaos::FPBDRigidSpringConstraints::GetDelta(int32 ConstraintIndex,const FVec3 & WorldSpaceX1,const FVec3 & WorldSpaceX2) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397917)

<a id="sym-1408981"></a>

## Chaos::FBroadPhaseConfig::FBroadPhaseConfig

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 63 · function

```
Chaos::FBroadPhaseConfig::FBroadPhaseConfig()
```

AST · строки 63–73

```
65 Записывает в BroadphaseType значение Tree
66 Записывает в BVNumCells значение 35
67 Записывает в MaxChildrenInLeaf значение 5
68 Записывает в MaxTreeDepth значение 200
69 Записывает в AABBMaxChildrenInLeaf значение 500
70 Записывает в AABBMaxTreeDepth значение 200
71 Записывает в MaxPayloadSize значение 100000
72 Записывает в IterationsPerTimeSlice значение 4000
```

<a id="sym-1408982"></a>

## Chaos::FEvolutionStats::FEvolutionStats

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 92 · function

```
Chaos::FEvolutionStats::FEvolutionStats()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Reset()
```

<a id="sym-1408983"></a>

## Chaos::FEvolutionStats::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 97 · function

```
void Chaos::FEvolutionStats::Reset()
```

AST · строки 97–103

```
99 Записывает в ActiveCollisionPoints значение 0
100 Записывает в ActiveShapes значение 0
101 Записывает в ShapesForAllConstraints значение 0
102 Записывает в CollisionPointsForAllConstraints значение 0
```

<a id="sym-1408984"></a>

## Chaos::FEvolutionStats::operator +=

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 105 · function

```
FEvolutionStats & Chaos::FEvolutionStats::operator +=(const FEvolutionStats & Other)
```

Границы Ctags · строки 105–112

```
107 Обновляет ActiveCollisionPoints операцией += с Other.ActiveCollisionPoints
108 Обновляет ActiveShapes операцией += с Other.ActiveShapes
109 Обновляет ShapesForAllConstraints операцией += с Other.ShapesForAllConstraints
110 Обновляет CollisionPointsForAllConstraints операцией += с Other.CollisionPointsForAllConstraints
111 Возвращает *this
```

<a id="sym-1408985"></a>

## Chaos::FSpatialAccelerationCache::FSpatialAccelerationCache

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 123 · function

```
Chaos::FSpatialAccelerationCache::FSpatialAccelerationCache()
```

AST · строки 123–132

```
125 Вызывает AddArray(&MHasBoundingBoxes)
126 Вызывает AddArray(&MBounds)
127 Вызывает AddArray(&MPayloads)
129 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
130   Записывает в MDirtyValidationCount значение 0
```

<a id="sym-1408986"></a>

## Chaos::FSpatialAccelerationCache::FSpatialAccelerationCache

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 134 · prototype

```
Chaos::FSpatialAccelerationCache::FSpatialAccelerationCache(const FSpatialAccelerationCache &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1408987"></a>

## Chaos::FSpatialAccelerationCache::FSpatialAccelerationCache

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 135 · function

```
Chaos::FSpatialAccelerationCache::FSpatialAccelerationCache(FSpatialAccelerationCache && Other)
```

AST · строки 135–150

```
136 Инициализирует — : TArrayCollection() , MHasBoundingBoxes(MoveTemp(Other.MHasBoundingBoxes)) , MBounds(MoveTemp(Other.MBounds)) , MPayloads(MoveTemp(Other.MPayloads))
141 Вызывает ResizeHelper(Other.MSize)
142 Записывает в Other.MSize значение 0
144 Вызывает AddArray(&MHasBoundingBoxes)
145 Вызывает AddArray(&MBounds)
146 Вызывает AddArray(&MPayloads)
147 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
148   Записывает в MDirtyValidationCount значение 0
```

<a id="sym-1408988"></a>

## Chaos::FSpatialAccelerationCache::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 152 · function

```
FSpatialAccelerationCache & Chaos::FSpatialAccelerationCache::operator =(FSpatialAccelerationCache && Other)
```

Границы Ctags · строки 152–168

```
154 Если (&Other != this)
156   Записывает в MHasBoundingBoxes значение MoveTemp(Other.MHasBoundingBoxes)
157   Записывает в MBounds значение MoveTemp(Other.MBounds)
158   Записывает в MPayloads значение MoveTemp(Other.MPayloads)
159   Вызывает ResizeHelper(Other.MSize)
160   Записывает в Other.MSize значение 0
161   Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
162     Записывает в MDirtyValidationCount значение 0
163     Операция — ++Other.MDirtyValidationCount
167 Возвращает *this
```

<a id="sym-1408989"></a>

## Chaos::FSpatialAccelerationCache::DirtyValidationCount

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 171 · function

```
int32 Chaos::FSpatialAccelerationCache::DirtyValidationCount() const
```

AST · строки 171–171

```
171 Возвращает MDirtyValidationCount
```

<a id="sym-1408990"></a>

## Chaos::FSpatialAccelerationCache::AddElements

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 174 · function

```
void Chaos::FSpatialAccelerationCache::AddElements(const int32 Num)
```

AST · строки 174–178

```
176 Вызывает AddElementsHelper(Num)
177 Вызывает IncrementDirtyValidation()
```

<a id="sym-1408991"></a>

## Chaos::FSpatialAccelerationCache::DestroyElement

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 180 · function

```
void Chaos::FSpatialAccelerationCache::DestroyElement(const int32 Idx)
```

AST · строки 180–184

```
182 Вызывает RemoveAtSwapHelper(Idx)
183 Вызывает IncrementDirtyValidation()
```

<a id="sym-1408992"></a>

## Chaos::FSpatialAccelerationCache::HasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 186 · function

```
bool Chaos::FSpatialAccelerationCache::HasBounds(const int32 Idx) const
```

Возвращает результат индексирования MHasBoundingBoxes значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MHasBoundingBoxes.

AST · строки 186–186

```
186 Возвращает MHasBoundingBoxes[Idx]
```

<a id="sym-1408993"></a>

## Chaos::FSpatialAccelerationCache::HasBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 187 · function

```
bool & Chaos::FSpatialAccelerationCache::HasBounds(const int32 Idx)
```

Возвращает результат индексирования MHasBoundingBoxes значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MHasBoundingBoxes.

Границы Ctags · строки 187–187

```
187 Возвращает MHasBoundingBoxes[Idx]
```

<a id="sym-1408994"></a>

## Chaos::FSpatialAccelerationCache::Bounds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 189 · function

```
const FAABB3 & Chaos::FSpatialAccelerationCache::Bounds(const int32 Idx) const
```

Возвращает результат индексирования MBounds значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MBounds.

Границы Ctags · строки 189–189

```
189 Возвращает MBounds[Idx]
```

<a id="sym-1408995"></a>

## Chaos::FSpatialAccelerationCache::Bounds

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 190 · function

```
FAABB3 & Chaos::FSpatialAccelerationCache::Bounds(const int32 Idx)
```

Возвращает результат индексирования MBounds значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MBounds.

Границы Ctags · строки 190–190

```
190 Возвращает MBounds[Idx]
```

<a id="sym-1408996"></a>

## Chaos::FSpatialAccelerationCache::Payload

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 192 · function

```
const FAccelerationStructureHandle & Chaos::FSpatialAccelerationCache::Payload(const int32 Idx) const
```

Возвращает результат индексирования MPayloads значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MPayloads.

Границы Ctags · строки 192–192

```
192 Возвращает MPayloads[Idx]
```

<a id="sym-1408997"></a>

## Chaos::FSpatialAccelerationCache::Payload

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 193 · function

```
FAccelerationStructureHandle & Chaos::FSpatialAccelerationCache::Payload(const int32 Idx)
```

Возвращает результат индексирования MPayloads значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа MPayloads.

Границы Ctags · строки 193–193

```
193 Возвращает MPayloads[Idx]
```

<a id="sym-1408998"></a>

## Chaos::FSpatialAccelerationCache::IncrementDirtyValidation

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 196 · function

```
void Chaos::FSpatialAccelerationCache::IncrementDirtyValidation()
```

AST · строки 196–201

```
198 Ветка препроцессора — #if PARTICLE_ITERATOR_RANGED_FOR_CHECK
199   Операция — ++MDirtyValidationCount
```

<a id="sym-1408999"></a>

## Chaos::FSpatialAccelerationCacheHandle::FSpatialAccelerationCacheHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 218 · function

```
Chaos::FSpatialAccelerationCacheHandle::FSpatialAccelerationCacheHandle(FSpatialAccelerationCache * InCache=nullptr,int32 InEntryIdx=INDEX_NONE)
```

AST · строки 218–221

```
219 Инициализирует — : Cache(InCache) , EntryIdx(InEntryIdx)
221 Пустое тело функции.
```

<a id="sym-1409000"></a>

## Chaos::FSpatialAccelerationCacheHandle::GetPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 224 · function

```
TPayloadType Chaos::FSpatialAccelerationCacheHandle::GetPayload(int32 Idx) const
```

Возвращает результат Cache->Payload с аргументами EntryIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Cache->Payload(EntryIdx)
```

