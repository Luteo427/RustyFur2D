# Записи 1331001–1332000

[По модулям](README.md) · [Предыдущий том](symbols-1331.md) · [Следующий том](symbols-1333.md)

<a id="sym-1331001"></a>

## DrawDebugSphereTraceMulti

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 244 · function

```
void DrawDebugSphereTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,float Radius,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 244–271

```
246 Если (DrawDebugType != EDrawDebugTrace::None)
248   Объявляет — bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
249   Объявляет — float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
251   Если (bHit && OutHits.Last().bBlockingHit)
254     Объявляет — FVector const BlockingHitPoint = OutHits.Last().Location;
255     Вызывает ::DrawDebugSweptSphere(World, Start, BlockingHitPoint, Radius, TraceColor.ToFColor(true), bPersistent, LifeTime)
256     Вызывает ::DrawDebugSweptSphere(World, BlockingHitPoint, End, Radius, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
258   Иначе
261     Вызывает ::DrawDebugSweptSphere(World, Start, End, Radius, TraceColor.ToFColor(true), bPersistent, LifeTime)
265   Цикл — for (int32 HitIdx = 0; HitIdx < OutHits.Num(); ++HitIdx)
267     Объявляет — FHitResult const& Hit = OutHits[HitIdx];
268     Вызывает ::DrawDebugPoint(World, Hit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, (Hit.bBlockingHit ? TraceColor.ToFColor(true) : TraceHitColor.ToFColor(true)), bPersistent, LifeTime)
```

<a id="sym-1331002"></a>

## DrawDebugCapsuleTraceSingle

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 273 · function

```
void DrawDebugCapsuleTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

Передаёт управление DrawDebugCapsuleTraceSingle с аргументами World, Start, End, Radius, HalfHeight, FRotator::ZeroRotator, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает DrawDebugCapsuleTraceSingle(World, Start, End, Radius, HalfHeight, FRotator::ZeroRotator, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
```

<a id="sym-1331003"></a>

## DrawDebugCapsuleTraceSingle

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 278 · function

```
void DrawDebugCapsuleTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,const FRotator & Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 278–305

```
280 Если (DrawDebugType != EDrawDebugTrace::None)
282   Объявляет — const bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
283   Объявляет — const float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
284   Объявляет — const FQuat OrientationQuat = Orientation.Quaternion();
286   Если (bHit && OutHit.bBlockingHit)
289     Вызывает ::DrawDebugCapsule(World, Start, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
290     Вызывает ::DrawDebugCapsule(World, OutHit.Location, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
291     Вызывает ::DrawDebugLine(World, Start, OutHit.Location, TraceColor.ToFColor(true), bPersistent, LifeTime)
292     Вызывает ::DrawDebugPoint(World, OutHit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, TraceColor.ToFColor(true), bPersistent, LifeTime)
294     Вызывает ::DrawDebugCapsule(World, End, HalfHeight, Radius, OrientationQuat, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
295     Вызывает ::DrawDebugLine(World, OutHit.Location, End, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
297   Иначе
300     Вызывает ::DrawDebugCapsule(World, Start, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
301     Вызывает ::DrawDebugCapsule(World, End, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
302     Вызывает ::DrawDebugLine(World, Start, End, TraceColor.ToFColor(true), bPersistent, LifeTime)
```

<a id="sym-1331004"></a>

## DrawDebugCapsuleTraceMulti

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 307 · function

```
void DrawDebugCapsuleTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

Передаёт управление DrawDebugCapsuleTraceMulti с аргументами World, Start, End, Radius, HalfHeight, FRotator::ZeroRotator, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает DrawDebugCapsuleTraceMulti(World, Start, End, Radius, HalfHeight, FRotator::ZeroRotator, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
```

<a id="sym-1331005"></a>

## DrawDebugCapsuleTraceMulti

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 312 · function

```
void DrawDebugCapsuleTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,const FRotator & Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 312–346

```
314 Если (DrawDebugType != EDrawDebugTrace::None)
316   Объявляет — const bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
317   Объявляет — const float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
318   Объявляет — const FQuat OrientationQuat = Orientation.Quaternion();
320   Если (bHit && OutHits.Last().bBlockingHit)
323     Объявляет — FVector const BlockingHitPoint = OutHits.Last().Location;
324     Вызывает ::DrawDebugCapsule(World, Start, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
325     Вызывает ::DrawDebugCapsule(World, BlockingHitPoint, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
326     Вызывает ::DrawDebugLine(World, Start, BlockingHitPoint, TraceColor.ToFColor(true), bPersistent, LifeTime)
328     Вызывает ::DrawDebugCapsule(World, End, HalfHeight, Radius, OrientationQuat, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
329     Вызывает ::DrawDebugLine(World, BlockingHitPoint, End, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
331   Иначе
334     Вызывает ::DrawDebugCapsule(World, Start, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
335     Вызывает ::DrawDebugCapsule(World, End, HalfHeight, Radius, OrientationQuat, TraceColor.ToFColor(true), bPersistent, LifeTime)
336     Вызывает ::DrawDebugLine(World, Start, End, TraceColor.ToFColor(true), bPersistent, LifeTime)
340   Цикл — for (int32 HitIdx = 0; HitIdx < OutHits.Num(); ++HitIdx)
342     Объявляет — FHitResult const& Hit = OutHits[HitIdx];
343     Вызывает ::DrawDebugPoint(World, Hit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, (Hit.bBlockingHit ? TraceColor.ToFColor(true) : TraceHitColor.ToFColor(true)), bPersistent, LifeTime)
```

<a id="sym-1331006"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/LODActor.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHLOD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1331007"></a>

## HLODConsoleCommand

Source/Runtime/Engine/Private/LODActor.cpp, строка 79 · function

```
void HLODConsoleCommand(const TArray<FString> & Args,UWorld * World)
```

AST · строки 79–148

```
81 Если (Args.Num() == 1)
83   Объявляет — const int32 State = FCString::Atoi(*Args[0]);
85   Если (State == 0 || State == 1)
87     Объявляет — const bool bHLODEnabled = (State == 1) ? true : false;
88     Вызывает FlushRenderingCommands()
89     Объявляет — const TArray<ULevel*>& Levels = World->GetLevels();
90     Перебор — for (ULevel* Level : Levels)
92       Перебор — for (AActor* Actor : Level->Actors)
94         Объявляет — ALODActor* LODActor = Cast<ALODActor>(Actor);
95         Если (LODActor)
97           Вызывает LODActor->SetActorHiddenInGame(!bHLODEnabled)
98           Ветка препроцессора — #if WITH_EDITOR
99             Вызывает LODActor->SetIsTemporarilyHiddenInEditor(!bHLODEnabled)
101           Вызывает LODActor->MarkComponentsRenderStateDirty()
107 Иначе
107   Если (Args.Num() == 2)
109     Ветка препроцессора — #if WITH_EDITOR
110       Если (Args[0] == "force")
112         Объявляет — const int32 ForcedLevel = FCString::Atoi(*Args[1]);
114         Если (ForcedLevel >= -1 && ForcedLevel < World->GetWorldSettings()->GetNumHierarchicalLODLevels())
116           Объявляет — const TArray<ULevel*>& Levels = World->GetLevels();
117           Перебор — for (ULevel* Level : Levels)
119             Перебор — for (AActor* Actor : Level->Actors)
121               Объявляет — ALODActor* LODActor = Cast<ALODActor>(Actor);
123               Если (LODActor)
125                 Если (ForcedLevel != -1)
127                   Если (LODActor->LODLevel == ForcedLevel + 1)
129                     Вызывает LODActor->SetForcedView(true)
131                   Иначе
133                     Вызывает LODActor->SetHiddenFromEditorView(true, ForcedLevel + 1)
136                 Иначе
138                   Вызывает LODActor->SetForcedView(false)
139                   Вызывает LODActor->SetIsTemporarilyHiddenInEditor(false)
```

<a id="sym-1331008"></a>

## ListUnbuiltHLODActors

Source/Runtime/Engine/Private/LODActor.cpp, строка 156 · function

```
void ListUnbuiltHLODActors(const TArray<FString> & Args,UWorld * World)
```

AST · строки 156–173

```
158 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
159   Объявляет — int32 NumUnbuilt = 0;
160   Цикл — for (TActorIterator<ALODActor> HLODIt(World); HLODIt; ++HLODIt)
162     Объявляет — ALODActor* Actor = *HLODIt;
163     Если (!Actor->IsBuilt() && Actor->HasValidLODChildren())
165       Операция — ++NumUnbuilt
166       Объявляет — FString ActorPathName = Actor->GetPathName(World);
167       Вызывает UE_LOGF(LogHLOD, Warning, "HLOD %ls is unbuilt (HLOD level %i)", *ActorPathName, Actor->LODLevel)
171   Вызывает UE_LOGF(LogHLOD, Warning, "%d HLOD actor(s) were unbuilt", NumUnbuilt)
```

<a id="sym-1331009"></a>

## ALODActor::CVarSink

Source/Runtime/Engine/Private/LODActor.cpp, строка 186 · prototype

```
FAutoConsoleVariableSink ALODActor::CVarSink(FConsoleCommandDelegate::CreateStatic (& ALODActor::OnCVarsChanged))
```

Реализация для этой записи пока не установлена.

<a id="sym-1331010"></a>

## ALODActor::ALODActor

Source/Runtime/Engine/Private/LODActor.cpp, строка 188 · function

```
ALODActor::ALODActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–222

```
189 Инициализирует — : Super(ObjectInitializer) , LODDrawDistance(5000) , bHasActorTriedToRegisterComponents(false)
193 Вызывает SetCanBeDamaged(false)
195 Записывает в PrimaryActorTick.bCanEverTick значение true
196 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
197 Записывает в PrimaryActorTick.bAllowTickOnDedicatedServer значение false
198 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение true
200 Ветка препроцессора — #if WITH_EDITORONLY_DATA
202   Записывает в bListedInSceneOutliner значение false
204   Записывает в NumTrianglesInSubActors значение 0
205   Записывает в NumTrianglesInMergedMesh значение 0
209 Записывает в StaticMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("StaticMeshComponent0"))
210 Вызывает SetupComponent(StaticMeshComponent)
212 Записывает в bNeedsDrawDistanceReset значение false
213 Записывает в bHasPatchedUpParent значение false
214 Записывает в ResetDrawDistanceTime значение 0.0f
215 Записывает в RootComponent значение StaticMeshComponent
216 Записывает в CachedNumHLODLevels значение 1
218 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
219   Записывает в bCachedIsBuilt значение false
220   Записывает в LastIsBuiltTime значение 0.0
```

<a id="sym-1331011"></a>

## ALODActor::SetupComponent

Source/Runtime/Engine/Private/LODActor.cpp, строка 224 · function

```
void ALODActor::SetupComponent(UStaticMeshComponent * Component)
```

AST · строки 224–241

```
227 Объявляет — bool bCastsShadow = false;
228 Объявляет — bool bCastsStaticShadow = false;
229 Объявляет — bool bCastsDynamicShadow = false;
231 Вызывает Component->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
232 Записывает в Component->Mobility значение EComponentMobility::Static
233 Вызывает Component->SetGenerateOverlapEvents(false)
234 Записывает в Component->CastShadow значение bCastsShadow
235 Записывает в Component->bCastStaticShadow значение bCastsStaticShadow
236 Записывает в Component->bCastDynamicShadow значение bCastsDynamicShadow
237 Записывает в Component->bAllowCullDistanceVolume значение false
238 Записывает в Component->bNeverDistanceCull значение true
240 Записывает в Component->MinDrawDistance значение GetLODDrawDistanceWithOverride()
```

<a id="sym-1331012"></a>

## ALODActor::GetDetailedInfoInternal

Source/Runtime/Engine/Private/LODActor.cpp, строка 243 · function

```
FString ALODActor::GetDetailedInfoInternal() const
```

AST · строки 243–246

```
245 Возвращает StaticMeshComponent ? StaticMeshComponent->GetDetailedInfoInternal() : TEXT("No_StaticMeshComponent")
```

<a id="sym-1331013"></a>

## ALODActor::PostLoad

Source/Runtime/Engine/Private/LODActor.cpp, строка 248 · function

```
void ALODActor::PostLoad()
```

AST · строки 248–331

```
250 Вызывает Super::PostLoad()
252 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
254   Вызывает ForEachComponent<UInstancedStaticMeshComponent>(false, [this](UInstancedStaticMeshComponent* ISMComponent) { FHLODInstancingKey InstancingKey; InstancingKey.StaticMesh = ISMComponent->GetStaticMesh(); InstancingKey.Material = ISMComponent->GetMaterial(0); InstancedStaticMeshComponents.Emplace(InstancingKey, ISMComponent); })
263 Вызывает SetComponentsMinDrawDistance(LODDrawDistance, false)
264 Вызывает UpdateRegistrationToMatchMaximumLODLevel()
267 Если (CVarHLODForceDisableCastDynamicShadow.GetValueOnAnyThread() != 0)
269   Записывает в StaticMeshComponent->bCastDynamicShadow значение false
272 Ветка препроцессора — #if WITH_EDITOR
273   Если (bRequiresLODScreenSizeConversion)
275     Если (TransitionScreenSize == 0.0f)
277       Записывает в TransitionScreenSize значение 1.0f
279     Иначе
281       Объявляет — const float HalfFOV = UE_PI * 0.25f;
282       Объявляет — const float ScreenWidth = 1920.0f;
283       Объявляет — const float ScreenHeight = 1080.0f;
284       Объявляет — const FPerspectiveMatrix ProjMatrix(HalfFOV, ScreenWidth, ScreenHeight, 1.0f);
286       Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
287       Вызывает ForEachComponent<UStaticMeshComponent>(false, [&BoundsBuilder](UStaticMeshComponent* SMComponent) { BoundsBuilder += SMComponent->CalcBounds(FTransform()); })
291       Объявляет — FBoxSphereBounds Bounds(BoundsBuilder);
294       Объявляет — const float ScreenArea = TransitionScreenSize * (ScreenWidth * ScreenHeight);
295       Объявляет — const float ScreenRadius = FMath::Sqrt(ScreenArea / UE_PI);
296       Объявляет — const float ScreenDistance = FMath::Max(ScreenWidth / 2.0f * ProjMatrix.M[0][0], ScreenHeight / 2.0f * ProjMatrix.M[1][1]) * Bounds.SphereRadius / ScreenRadius;
299       Записывает в TransitionScreenSize значение ComputeBoundsScreenSize(FVector::ZeroVector, Bounds.SphereRadius, FVector(0.0f, 0.0f, ScreenDistance), ProjMatrix)
303   Записывает в CachedNumHLODLevels значение GetLevel()->GetWorldSettings()->GetNumHierarchicalLODLevels()
306 Ветка препроцессора — #if !WITH_EDITOR
308   Если (GetStaticMeshComponent() && GetStaticMeshComponent()->GetStaticMesh() == nullptr && GetStaticMeshComponent()->GetLODParentPrimitive())
310     Если (ALODActor* ParentLODActor = Cast<ALODActor>(GetStaticMeshComponent()->GetLODParentPrimitive()->GetOwner()))
313       Вызывает ParentLODActor->SubActors.Remove(this)
314       Вызывает ParentLODActor->SubActors.Append(SubActors)
315       Перебор — for (AActor* Actor : SubActors)
317         Если (Actor)
319           Вызывает Actor->SetLODParent(ParentLODActor->GetStaticMeshComponent(), ParentLODActor->GetDrawDistance())
323       Вызывает SubActors.Empty()
324       Записывает в bHasPatchedUpParent значение true
329 Вызывает ParseOverrideDistancesCVar()
330 Вызывает UpdateOverrideTransitionDistance()
```

<a id="sym-1331014"></a>

## ALODActor::PostLoad::__anon9d51dc900102

Source/Runtime/Engine/Private/LODActor.cpp, строка 255 · function

```
ALODActor::PostLoad::__anon9d51dc900102(UInstancedStaticMeshComponent* ISMComponent)
```

Лямбда AST · строки 255–260

```
254 Захват лямбды — [this]
256 Объявляет — FHLODInstancingKey InstancingKey;
257 Записывает в InstancingKey.StaticMesh значение ISMComponent->GetStaticMesh()
258 Записывает в InstancingKey.Material значение ISMComponent->GetMaterial(0)
259 Вызывает InstancedStaticMeshComponents.Emplace(InstancingKey, ISMComponent)
```

<a id="sym-1331015"></a>

## ALODActor::PostLoad::__anon9d51dc900202

Source/Runtime/Engine/Private/LODActor.cpp, строка 288 · function

```
ALODActor::PostLoad::__anon9d51dc900202(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [&BoundsBuilder]
289 Обновляет BoundsBuilder операцией += с SMComponent->CalcBounds(FTransform())
```

<a id="sym-1331016"></a>

## ALODActor::SetComponentsMinDrawDistance

Source/Runtime/Engine/Private/LODActor.cpp, строка 333 · function

```
void ALODActor::SetComponentsMinDrawDistance(float InMinDrawDistance,bool bInMarkRenderStateDirty)
```

AST · строки 333–345

```
335 Объявляет — float MinDrawDistance = FMath::Max(0.0f, InMinDrawDistance);
337 Вызывает ForEachComponent<UStaticMeshComponent>(false, [MinDrawDistance, bInMarkRenderStateDirty](UStaticMeshComponent* SMComponent) { SMComponent->MinDrawDistance = MinDrawDistance; if (bInMarkRenderStateDirty) { SMComponent->MarkRenderStateDirty(); } })
```

<a id="sym-1331017"></a>

## ALODActor::SetComponentsMinDrawDistance::__anon9d51dc900302

Source/Runtime/Engine/Private/LODActor.cpp, строка 338 · function

```
ALODActor::SetComponentsMinDrawDistance::__anon9d51dc900302(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 338–344

```
337 Захват лямбды — [MinDrawDistance, bInMarkRenderStateDirty]
339 Записывает в SMComponent->MinDrawDistance значение MinDrawDistance
340 Если (bInMarkRenderStateDirty)
342   Вызывает SMComponent->MarkRenderStateDirty()
```

<a id="sym-1331018"></a>

## ALODActor::GetHLODDistanceOverride

Source/Runtime/Engine/Private/LODActor.cpp, строка 348 · function

```
const TArray<float> & ALODActor::GetHLODDistanceOverride()
```

Границы Ctags · строки 348–352

```
350 Вызывает ParseOverrideDistancesCVar()
351 Возвращает HLODDistances
```

<a id="sym-1331019"></a>

## ALODActor::UpdateOverrideTransitionDistance

Source/Runtime/Engine/Private/LODActor.cpp, строка 354 · function

```
void ALODActor::UpdateOverrideTransitionDistance()
```

AST · строки 354–380

```
356 Объявляет — const int32 NumDistances = ALODActor::HLODDistances.Num();
358 Объявляет — const int32 DistanceIndex = [&]() { if (CachedNumHLODLevels == NumDistances) { return LODLevel - 1; } else if (CachedNumHLODLevels < NumDistances) { return (LODLevel + (NumDistances - CachedNumHLODLevels)) - 1; } else { // We've reached the end of the array, change nothing return (int32)INDEX_NONE; } }();
375 Если (DistanceIndex != INDEX_NONE)
377   Объявляет — float MinDrawDistance = (!HLODDistances.IsValidIndex(DistanceIndex) || FMath::IsNearlyZero(HLODDistances[DistanceIndex])) ? LODDrawDistance : ALODActor::HLODDistances[DistanceIndex];
378   Вызывает SetComponentsMinDrawDistance(MinDrawDistance, true)
```

<a id="sym-1331020"></a>

## ALODActor::UpdateOverrideTransitionDistance::__anon9d51dc900402

Source/Runtime/Engine/Private/LODActor.cpp, строка 359 · function

```
ALODActor::UpdateOverrideTransitionDistance::__anon9d51dc900402()
```

Лямбда AST · строки 359–373

```
358 Захват лямбды — [&]
360 Если (CachedNumHLODLevels == NumDistances)
362   Возвращает LODLevel - 1
364 Иначе
364   Если (CachedNumHLODLevels < NumDistances)
366     Возвращает (LODLevel + (NumDistances - CachedNumHLODLevels)) - 1
368   Иначе
371     Возвращает (int32)INDEX_NONE
```

<a id="sym-1331021"></a>

## ALODActor::ParseOverrideDistancesCVar

Source/Runtime/Engine/Private/LODActor.cpp, строка 382 · function

```
void ALODActor::ParseOverrideDistancesCVar()
```

AST · строки 382–409

```
385 Объявляет — const FString DistanceOverrideValues = CVarHLODDistanceOverride.GetValueOnAnyThread();
386 Объявляет — const FString DistanceOverrideScaleValues = CVarHLODDistanceOverrideScale.GetValueOnAnyThread();
387 Объявляет — const TCHAR* Delimiters[] = { TEXT(","), TEXT(" ") };
389 Объявляет — TArray<FString> Distances;
390 Вызывает DistanceOverrideValues.ParseIntoArray(/*out*/ Distances, Delimiters, UE_ARRAY_COUNT(Delimiters), true)
392 Объявляет — TArray<FString> DistanceScales;
393 Если (!DistanceOverrideScaleValues.IsEmpty())
395   Вызывает DistanceOverrideScaleValues.ParseIntoArray(/*out*/ DistanceScales, Delimiters, UE_ARRAY_COUNT(Delimiters), true)
398 Вызывает HLODDistances.Empty(Distances.Num())
399 Цикл — for (int32 Index = 0; Index < Distances.Num(); ++Index)
401   Объявляет — const float DistanceForThisLevel = FCString::Atof(*Distances[Index]);
402   Объявляет — float DistanceScaleForThisLevel = 1.f;
403   Если (DistanceScales.IsValidIndex(Index))
405     Записывает в DistanceScaleForThisLevel значение FCString::Atof(*DistanceScales[Index])
407   Вызывает HLODDistances.Add(DistanceForThisLevel * DistanceScaleForThisLevel)
```

<a id="sym-1331022"></a>

## ALODActor::GetLODDrawDistanceWithOverride

Source/Runtime/Engine/Private/LODActor.cpp, строка 411 · function

```
float ALODActor::GetLODDrawDistanceWithOverride() const
```

AST · строки 411–437

```
413 Объявляет — const int32 NumDistances = ALODActor::HLODDistances.Num();
414 Объявляет — const int32 DistanceIndex = [&]() { if(CachedNumHLODLevels <= NumDistances) { return (LODLevel + (NumDistances - CachedNumHLODLevels)) - 1; } else { // We've reached the end of the array, change nothing return (int32)INDEX_NONE; } }();
427 Объявляет — const float HLODDistanceOverride = (!ALODActor::HLODDistances.IsValidIndex(DistanceIndex)) ? 0.0f : ALODActor::HLODDistances[DistanceIndex];
429 Объявляет — float MinDrawDistance = LODDrawDistance;
430 Объявляет — const bool bIsOverridingHLODDistance = HLODDistanceOverride != 0.0f;
431 Если (bIsOverridingHLODDistance)
433   Записывает в MinDrawDistance значение HLODDistanceOverride
436 Возвращает MinDrawDistance
```

<a id="sym-1331023"></a>

## ALODActor::GetLODDrawDistanceWithOverride::__anon9d51dc900502

Source/Runtime/Engine/Private/LODActor.cpp, строка 415 · function

```
ALODActor::GetLODDrawDistanceWithOverride::__anon9d51dc900502()
```

Лямбда AST · строки 415–425

```
414 Захват лямбды — [&]
416 Если (CachedNumHLODLevels <= NumDistances)
418   Возвращает (LODLevel + (NumDistances - CachedNumHLODLevels)) - 1
420 Иначе
423   Возвращает (int32)INDEX_NONE
```

<a id="sym-1331024"></a>

## ALODActor::Tick

Source/Runtime/Engine/Private/LODActor.cpp, строка 439 · function

```
void ALODActor::Tick(float DeltaSeconds)
```

AST · строки 439–460

```
441 Вызывает AActor::Tick(DeltaSeconds)
442 Если (bNeedsDrawDistanceReset)
444   Если (ResetDrawDistanceTime > CVarHLODDitherPauseTime.GetValueOnAnyThread())
447     Объявляет — float MinDrawDistance = GetLODDrawDistanceWithOverride();
449     Вызывает SetComponentsMinDrawDistance(MinDrawDistance, true)
450     Записывает в bNeedsDrawDistanceReset значение false
451     Записывает в ResetDrawDistanceTime значение 0.0f
452     Вызывает PrimaryActorTick.SetTickFunctionEnable(false)
454   Иначе
456     Объявляет — const float CurrentTimeDilation = FMath::Max(GetActorTimeDilation(), UE_SMALL_NUMBER);
457     Обновляет ResetDrawDistanceTime операцией += с DeltaSeconds / CurrentTimeDilation
```

<a id="sym-1331025"></a>

## ALODActor::SetLODParent

Source/Runtime/Engine/Private/LODActor.cpp, строка 462 · function

```
void ALODActor::SetLODParent(UPrimitiveComponent * InLODParent,float InParentDrawDistance,bool bApplyToImposters)
```

AST · строки 462–478

```
464 Если (bApplyToImposters)
466   Вызывает AActor::SetLODParent(InLODParent, InParentDrawDistance)
468 Иначе
470   Если (InLODParent)
472     Записывает в InLODParent->MinDrawDistance значение InParentDrawDistance
473     Вызывает InLODParent->MarkRenderStateDirty()
476   Вызывает StaticMeshComponent->SetLODParentPrimitive(InLODParent)
```

<a id="sym-1331026"></a>

## ALODActor::PauseDitherTransition

Source/Runtime/Engine/Private/LODActor.cpp, строка 480 · function

```
void ALODActor::PauseDitherTransition()
```

AST · строки 480–485

```
482 Вызывает SetComponentsMinDrawDistance(0.0f, true)
483 Записывает в bNeedsDrawDistanceReset значение true
484 Записывает в ResetDrawDistanceTime значение 0.0f
```

<a id="sym-1331027"></a>

## ALODActor::StartDitherTransition

Source/Runtime/Engine/Private/LODActor.cpp, строка 487 · function

```
void ALODActor::StartDitherTransition()
```

Передаёт управление PrimaryActorTick.SetTickFunctionEnable с аргументами bNeedsDrawDistanceReset. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает PrimaryActorTick.SetTickFunctionEnable(bNeedsDrawDistanceReset)
```

<a id="sym-1331028"></a>

## ALODActor::UpdateRegistrationToMatchMaximumLODLevel

Source/Runtime/Engine/Private/LODActor.cpp, строка 492 · function

```
void ALODActor::UpdateRegistrationToMatchMaximumLODLevel()
```

AST · строки 492–519

```
497 Объявляет — const int32 MaximumAllowedHLODLevel = GMaximumAllowedHLODLevel;
498 Объявляет — const bool bAllowShowingThisLevel = (MaximumAllowedHLODLevel < 0) || (LODLevel <= MaximumAllowedHLODLevel);
500 Вызывает check(StaticMeshComponent)
501 Если (StaticMeshComponent->bAutoRegister != bAllowShowingThisLevel)
503   Записывает в StaticMeshComponent->bAutoRegister значение bAllowShowingThisLevel
505   Если (!bAllowShowingThisLevel && StaticMeshComponent->IsRegistered())
507     Вызывает ensure(bHasActorTriedToRegisterComponents)
508     Вызывает UnregisterMeshComponents()
510   Иначе
510     Если (bAllowShowingThisLevel && !StaticMeshComponent->IsRegistered())
513       Если (bHasActorTriedToRegisterComponents)
515         Вызывает RegisterMeshComponents()
```

<a id="sym-1331029"></a>

## ALODActor::PostRegisterAllComponents

Source/Runtime/Engine/Private/LODActor.cpp, строка 521 · function

```
void ALODActor::PostRegisterAllComponents()
```

AST · строки 521–553

```
523 Вызывает Super::PostRegisterAllComponents()
525 Записывает в bHasActorTriedToRegisterComponents значение true
528 Если (bHasPatchedUpParent)
530   Вызывает UnregisterMeshComponents()
533 Если ( UWorld* World = GetWorld(); World && World->IsGameWorld())
535   Перебор — for (TObjectPtr<AActor>& ActorPtr : SubActors)
537     Если (AActor* Actor = ActorPtr.Get())
539       Вызывает Actor->OnEndPlay.AddUniqueDynamic(this, &ALODActor::OnSubActorEndPlay)
544 Ветка препроцессора — #if WITH_EDITOR
545   Если (!GetWorld()->IsPlayInEditor())
548     Вызывает CleanSubActorArray()
550     Вызывает UpdateSubActorLODParents()
```

<a id="sym-1331030"></a>

## ALODActor::OnSubActorEndPlay

Source/Runtime/Engine/Private/LODActor.cpp, строка 555 · function

```
void ALODActor::OnSubActorEndPlay(AActor * Actor,EEndPlayReason::Type Reason)
```

AST · строки 555–562

```
558 Если (Reason == EEndPlayReason::Destroyed)
560   Вызывает SubActors.RemoveSwap(Actor)
```

<a id="sym-1331031"></a>

## ALODActor::RegisterMeshComponents

Source/Runtime/Engine/Private/LODActor.cpp, строка 564 · function

```
void ALODActor::RegisterMeshComponents()
```

AST · строки 564–573

```
566 Вызывает ForEachComponent<UStaticMeshComponent>(false, [](UStaticMeshComponent* SMComponent) { if (!SMComponent->IsRegistered()) { SMComponent->RegisterComponent(); } })
```

<a id="sym-1331032"></a>

## ALODActor::RegisterMeshComponents::__anon9d51dc900602

Source/Runtime/Engine/Private/LODActor.cpp, строка 567 · function

```
ALODActor::RegisterMeshComponents::__anon9d51dc900602(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 567–572

```
566 Захват лямбды — []
568 Если (!SMComponent->IsRegistered())
570   Вызывает SMComponent->RegisterComponent()
```

<a id="sym-1331033"></a>

## ALODActor::UnregisterMeshComponents

Source/Runtime/Engine/Private/LODActor.cpp, строка 575 · function

```
void ALODActor::UnregisterMeshComponents()
```

AST · строки 575–588

```
577 Вызывает ForEachComponent<UStaticMeshComponent>(false, [](UStaticMeshComponent* SMComponent) { if (SMComponent->IsRegistered()) { SMComponent->UnregisterComponent(); } else { SMComponent->bAutoRegister = false; } })
```

<a id="sym-1331034"></a>

## ALODActor::UnregisterMeshComponents::__anon9d51dc900702

Source/Runtime/Engine/Private/LODActor.cpp, строка 578 · function

```
ALODActor::UnregisterMeshComponents::__anon9d51dc900702(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 578–587

```
577 Захват лямбды — []
579 Если (SMComponent->IsRegistered())
581   Вызывает SMComponent->UnregisterComponent()
583 Иначе
585   Записывает в SMComponent->bAutoRegister значение false
```

<a id="sym-1331035"></a>

## ALODActor::SetDrawDistance

Source/Runtime/Engine/Private/LODActor.cpp, строка 590 · function

```
void ALODActor::SetDrawDistance(float InDistance)
```

AST · строки 590–594

```
592 Записывает в LODDrawDistance значение InDistance
593 Вызывает SetComponentsMinDrawDistance(GetLODDrawDistanceWithOverride(), false)
```

<a id="sym-1331036"></a>

## ALODActor::IsBuilt

Source/Runtime/Engine/Private/LODActor.cpp, строка 598 · function

```
const bool ALODActor::IsBuilt(bool bInForce) const
```

AST · строки 598–657

```
601 Если (IsPendingKillPending())
603   Возвращает true
606 Объявляет — auto IsBuiltHelper = [this]() { // Ensure all subactors are linked to a LOD static mesh component. for (AActor* SubActor : SubActors) { if(SubActor) { UStaticMeshComponent* SMComponent = SubActor->FindComponentByClass<UStaticMeshComponent>(); UStaticMeshComponent* LODComponent = SMComponent ? Cast<UStaticMeshComponent>(SMComponent->GetLODParentPrimitive()) : nullptr; if (LODComponent == nullptr || LODComponent->GetOwner() != this || LODComponent->GetStaticMesh() == nullptr) { return false; } } } // No proxy mesh if (StaticMeshComponent->GetStaticMesh() && Proxy == nullptr) { return false; } // Mismatched key if (Proxy != nullptr && !Proxy->ContainsDataForActor(this)) { return false; } // Unbuilt children for (AActor* SubActor : SubActors) { if (ALODActor* SubLODActor = Cast<ALODActor>(SubActor)) { if (!SubLODActor->IsBuilt(true)) { return false; } } } return true; };
649 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
650 Если (bInForce || (CurrentTime - LastIsBuiltTime > 0.5))
652   Записывает в bCachedIsBuilt значение IsBuiltHelper()
653   Записывает в LastIsBuiltTime значение CurrentTime
656 Возвращает bCachedIsBuilt
```

<a id="sym-1331037"></a>

## ALODActor::IsBuilt::__anon9d51dc900802

Source/Runtime/Engine/Private/LODActor.cpp, строка 607 · function

```
ALODActor::IsBuilt::__anon9d51dc900802()
```

Лямбда AST · строки 607–647

```
606 Захват лямбды — [this]
609 Перебор — for (AActor* SubActor : SubActors)
611   Если (SubActor)
613     Объявляет — UStaticMeshComponent* SMComponent = SubActor->FindComponentByClass<UStaticMeshComponent>();
614     Объявляет — UStaticMeshComponent* LODComponent = SMComponent ? Cast<UStaticMeshComponent>(SMComponent->GetLODParentPrimitive()) : nullptr;
615     Если (LODComponent == nullptr || LODComponent->GetOwner() != this || LODComponent->GetStaticMesh() == nullptr)
617       Возвращает false
623 Если (StaticMeshComponent->GetStaticMesh() && Proxy == nullptr)
625   Возвращает false
629 Если (Proxy != nullptr && !Proxy->ContainsDataForActor(this))
631   Возвращает false
635 Перебор — for (AActor* SubActor : SubActors)
637   Если (ALODActor* SubLODActor = Cast<ALODActor>(SubActor))
639     Если (!SubLODActor->IsBuilt(true))
641       Возвращает false
646 Возвращает true
```

<a id="sym-1331038"></a>

## ALODActor::HasValidLODChildren

Source/Runtime/Engine/Private/LODActor.cpp, строка 660 · function

```
const bool ALODActor::HasValidLODChildren() const
```

AST · строки 660–688

```
662 Если (SubActors.Num() > 0)
664   Перебор — for (const AActor* Actor : SubActors)
666     Если (Actor)
669       Объявляет — TArray<const UPrimitiveComponent*> Components;
670       Вызывает Actor->GetComponents(Components)
673       Перебор — for (const UPrimitiveComponent* PrimitiveComponent : Components)
675         Если (const UPrimitiveComponent* ParentPrimitiveComponent = PrimitiveComponent ? PrimitiveComponent->GetLODParentPrimitive() : nullptr)
677           Если (ParentPrimitiveComponent && GetComponents().Contains(const_cast<UPrimitiveComponent*>(ParentPrimitiveComponent)))
679             Возвращает true
687 Возвращает false
```

<a id="sym-1331039"></a>

## ALODActor::ForceUnbuilt

Source/Runtime/Engine/Private/LODActor.cpp, строка 692 · function

```
void ALODActor::ForceUnbuilt()
```

AST · строки 692–699

```
694 Записывает в Key значение NAME_None
695 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
696   Записывает в bCachedIsBuilt значение false
697   Записывает в LastIsBuiltTime значение 0.0
```

<a id="sym-1331040"></a>

## ALODActor::Modify

Source/Runtime/Engine/Private/LODActor.cpp, строка 701 · function

```
bool ALODActor::Modify(bool bAlwaysMarkDirty)
```

AST · строки 701–706

```
704 Записывает в bAlwaysMarkDirty значение bAlwaysMarkDirty && !WasBuiltFromHLODDesc()
705 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1331041"></a>

## ALODActor::PreEditChange

Source/Runtime/Engine/Private/LODActor.cpp, строка 708 · function

```
void ALODActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 708–714

```
710 Вызывает Super::PreEditChange(PropertyThatWillChange)
713 Вызывает FlushRenderingCommands()
```

<a id="sym-1331042"></a>

## ALODActor::PostEditChangeProperty

Source/Runtime/Engine/Private/LODActor.cpp, строка 716 · function

```
void ALODActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 716–744

```
718 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
719 Объявляет — FName PropertyName = PropertyThatChanged != NULL ? PropertyThatChanged->GetFName() : NAME_None;
721 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ALODActor, bOverrideTransitionScreenSize) || PropertyName == GET_MEMBER_NAME_CHECKED(ALODActor, TransitionScreenSize))
723   Объявляет — float CalculateScreenSize = 0.0f;
725   Если (bOverrideTransitionScreenSize)
727     Записывает в CalculateScreenSize значение TransitionScreenSize
729   Иначе
731     Объявляет — UWorld* World = GetWorld();
732     Вызывает check(World != nullptr)
733     Объявляет — const TArray<struct FHierarchicalSimplification>& HierarchicalLODSetups = World->GetWorldSettings()->GetHierarchicalLODSetup();
734     Вызывает checkf(HierarchicalLODSetups.IsValidIndex(LODLevel - 1), TEXT("Out of range HLOD level (%i) found in LODActor (%s)"), LODLevel - 1, *GetName())
735     Записывает в CalculateScreenSize значение HierarchicalLODSetups[LODLevel - 1].TransitionScreenSize
738   Вызывает RecalculateDrawingDistance(CalculateScreenSize)
741 Вызывает UpdateRegistrationToMatchMaximumLODLevel()
743 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1331043"></a>

## ALODActor::CheckForErrors

Source/Runtime/Engine/Private/LODActor.cpp, строка 746 · function

```
void ALODActor::CheckForErrors()
```

AST · строки 746–797

```
748 Объявляет — FMessageLog MapCheck("MapCheck");
751 Вызывает Super::CheckForErrors()
752 Если (!StaticMeshComponent)
754   Объявляет — FFormatNamedArguments Arguments;
755   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
756   Вызывает MapCheck.Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_StaticMeshComponent", "{ActorName} : LODActor has no StaticMeshComponent. Please rebuild HLODs for this level."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::StaticMeshComponent))
762 Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh() == nullptr)
764   Объявляет — FFormatNamedArguments Arguments;
765   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
766   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_InvalidLODActorMissingMesh", "{ActorName} : LODActor has no static mesh. Please rebuild HLODs for this level."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::LODActorMissingStaticMesh))
772 Если (SubActors.Num() == 0)
774   Объявляет — FFormatNamedArguments Arguments;
775   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
776   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_InvalidLODActorEmptyActor", "{ActorName} : No sub actors are assigned. Please rebuild HLODs for this level."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::LODActorNoActorFound))
781 Иначе
783   Перебор — for (AActor* Actor : SubActors)
786     Если (Actor == nullptr)
788       Объявляет — FFormatNamedArguments Arguments;
789       Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
790       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_InvalidLODActorNullActor", "{ActorName} : Actor is missing. The actor might have been removed. Please rebuild HLODs for this level."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::LODActorMissingActor))
```

<a id="sym-1331044"></a>

## ALODActor::EditorApplyTranslation

Source/Runtime/Engine/Private/LODActor.cpp, строка 799 · function

```
void ALODActor::EditorApplyTranslation(const FVector & DeltaTranslation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 799–801

```
800 Пустое тело функции.
```

<a id="sym-1331045"></a>

## ALODActor::EditorApplyRotation

Source/Runtime/Engine/Private/LODActor.cpp, строка 803 · function

```
void ALODActor::EditorApplyRotation(const FRotator & DeltaRotation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 803–805

```
804 Пустое тело функции.
```

<a id="sym-1331046"></a>

## ALODActor::EditorApplyScale

Source/Runtime/Engine/Private/LODActor.cpp, строка 807 · function

```
void ALODActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 807–809

```
808 Пустое тело функции.
```

<a id="sym-1331047"></a>

## ALODActor::EditorApplyMirror

Source/Runtime/Engine/Private/LODActor.cpp, строка 811 · function

```
void ALODActor::EditorApplyMirror(const FVector & MirrorScale,const FVector & PivotLocation)
```

AST · строки 811–813

```
812 Пустое тело функции.
```

<a id="sym-1331048"></a>

## ALODActor::AddSubActor

Source/Runtime/Engine/Private/LODActor.cpp, строка 815 · function

```
void ALODActor::AddSubActor(AActor * InActor)
```

Передаёт управление AddSubActors с аргументами { InActor }. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает AddSubActors({ InActor })
```

<a id="sym-1331049"></a>

## ALODActor::AddSubActors

Source/Runtime/Engine/Private/LODActor.cpp, строка 820 · function

```
void ALODActor::AddSubActors(const TArray<AActor * > & InActors)
```

AST · строки 820–868

```
822 Если (UWorld* World = GetWorld(); World && World->IsGameWorld())
824   Перебор — for (AActor* Actor : InActors)
826     Если (Actor)
828       Вызывает Actor->OnEndPlay.AddDynamic(this, &ALODActor::OnSubActorEndPlay)
832 Вызывает SubActors.Append(InActors)
834 Объявляет — float LODDrawDistanceWithOverride = GetLODDrawDistanceWithOverride();
835 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
837 Перебор — for(AActor* Actor : InActors)
839   Вызывает check(Actor != this)
840   Объявляет — UStaticMeshComponent* LODComponent = GetOrCreateLODComponentForActor(Actor);
841   Вызывает Actor->SetLODParent(LODComponent, LODDrawDistanceWithOverride)
844   Объявляет — ALODActor* LODActor = Cast<ALODActor>(Actor);
845   Если (!LODActor)
847     Вызывает StaticMeshComponents.Reset()
848     Вызывает Actor->GetComponents(StaticMeshComponents)
850     Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
852       Объявляет — const UStaticMesh* StaticMesh = (Component) ? ToRawPtr(Component->GetStaticMesh()) : nullptr;
853       Если (StaticMesh && StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->LODResources.Num() > 0)
855         Обновляет NumTrianglesInSubActors операцией += с StaticMesh->GetRenderData()->LODResources[0].GetNumTriangles()
857       Вызывает Component->MarkRenderStateDirty()
860   Иначе
862     Обновляет NumTrianglesInSubActors операцией += с LODActor->GetNumTrianglesInSubActors()
867 Вызывает DetermineShadowingFlags()
```

<a id="sym-1331050"></a>

## ALODActor::RemoveSubActor

Source/Runtime/Engine/Private/LODActor.cpp, строка 870 · function

```
const bool ALODActor::RemoveSubActor(AActor * InActor)
```

AST · строки 870–915

```
872 Если ((InActor != nullptr) && SubActors.Contains(InActor))
874   Вызывает InActor->OnEndPlay.RemoveAll(this)
875   Вызывает SubActors.Remove(InActor)
876   Вызывает InActor->SetLODParent(nullptr, 0)
879   Если (!InActor->IsA<ALODActor>())
881     Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
882     Вызывает InActor->GetComponents(StaticMeshComponents)
883     Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
885       Объявляет — const UStaticMesh* StaticMesh = (Component) ? ToRawPtr(Component->GetStaticMesh()) : nullptr;
886       Если (StaticMesh && StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->LODResources.Num() > 0)
888         Обновляет NumTrianglesInSubActors операцией -= с StaticMesh->GetRenderData()->LODResources[0].GetNumTriangles()
891       Вызывает Component->MarkRenderStateDirty()
894   Иначе
896     Объявляет — ALODActor* LODActor = Cast<ALODActor>(InActor);
897     Обновляет NumTrianglesInSubActors операцией -= с LODActor->GetNumTrianglesInSubActors()
900   Если (StaticMeshComponent)
902     Вызывает StaticMeshComponent->MarkRenderStateDirty()
906   Вызывает InActor->SetIsTemporarilyHiddenInEditor(false)
909   Вызывает DetermineShadowingFlags()
911   Возвращает true
914 Возвращает false
```

<a id="sym-1331051"></a>

## ALODActor::DetermineShadowingFlags

Source/Runtime/Engine/Private/LODActor.cpp, строка 917 · function

```
void ALODActor::DetermineShadowingFlags()
```

AST · строки 917–943

```
920 Вызывает ForEachComponent<UStaticMeshComponent>(false, [=](UStaticMeshComponent* SMComponent) { SMComponent->CastShadow = false; SMComponent->bCastStaticShadow = false; SMComponent->bCastDynamicShadow = false; SMComponent->bCastFarShadow = false; SMComponent->MarkRenderStateDirty(); })
929 Перебор — for (AActor* Actor : SubActors)
931   Если (Actor)
933     Объявляет — UStaticMeshComponent* LODComponent = GetLODComponentForActor(Actor);
934     Вызывает Actor->ForEachComponent<UStaticMeshComponent>(false, [&](UStaticMeshComponent* SMComponent) { LODComponent->CastShadow |= SMComponent->CastShadow; LODComponent->bCastStaticShadow |= SMComponent->bCastStaticShadow; LODComponent->bCastDynamicShadow |= SMComponent->bCastDynamicShadow; LODComponent->bCastFarShadow |= SMComponent->bCastFarShadow; })
```

<a id="sym-1331052"></a>

## ALODActor::DetermineShadowingFlags::__anon9d51dc900902

Source/Runtime/Engine/Private/LODActor.cpp, строка 921 · function

```
ALODActor::DetermineShadowingFlags::__anon9d51dc900902(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 921–927

```
920 Захват лямбды — [=]
922 Записывает в SMComponent->CastShadow значение false
923 Записывает в SMComponent->bCastStaticShadow значение false
924 Записывает в SMComponent->bCastDynamicShadow значение false
925 Записывает в SMComponent->bCastFarShadow значение false
926 Вызывает SMComponent->MarkRenderStateDirty()
```

<a id="sym-1331053"></a>

## ALODActor::DetermineShadowingFlags::__anon9d51dc900a02

Source/Runtime/Engine/Private/LODActor.cpp, строка 935 · function

```
ALODActor::DetermineShadowingFlags::__anon9d51dc900a02(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 935–940

```
934 Захват лямбды — [&]
936 Обновляет LODComponent->CastShadow операцией |= с SMComponent->CastShadow
937 Обновляет LODComponent->bCastStaticShadow операцией |= с SMComponent->bCastStaticShadow
938 Обновляет LODComponent->bCastDynamicShadow операцией |= с SMComponent->bCastDynamicShadow
939 Обновляет LODComponent->bCastFarShadow операцией |= с SMComponent->bCastFarShadow
```

<a id="sym-1331054"></a>

## ALODActor::HasValidSubActors

Source/Runtime/Engine/Private/LODActor.cpp, строка 945 · function

```
const bool ALODActor::HasValidSubActors() const
```

AST · строки 945–960

```
947 Объявляет — TArray<UStaticMeshComponent*> Components;
948 Вызывает UHLODProxy::ExtractStaticMeshComponentsFromLODActor(this, Components)
950 Объявляет — UStaticMeshComponent** ValidComponent = Components.FindByPredicate([&](const UStaticMeshComponent* Component) { #if WITH_EDITOR return !Component->bHiddenInGame && Component->GetStaticMesh() != nullptr && Component->ShouldGenerateAutoLOD(LODLevel - 1); #else return true; #endif });
959 Возвращает ValidComponent != nullptr
```

<a id="sym-1331055"></a>

## ALODActor::HasValidSubActors::__anon9d51dc900b02

Source/Runtime/Engine/Private/LODActor.cpp, строка 951 · function

```
ALODActor::HasValidSubActors::__anon9d51dc900b02(const UStaticMeshComponent* Component)
```

Лямбда AST · строки 951–957

```
950 Захват лямбды — [&]
952 Ветка препроцессора — #if WITH_EDITOR
953   Возвращает !Component->bHiddenInGame && Component->GetStaticMesh() != nullptr && Component->ShouldGenerateAutoLOD(LODLevel - 1)
954   Ветка препроцессора — #else
955     Возвращает true
```

<a id="sym-1331056"></a>

## ALODActor::HasAnySubActors

Source/Runtime/Engine/Private/LODActor.cpp, строка 962 · function

```
const bool ALODActor::HasAnySubActors() const
```

AST · строки 962–965

```
964 Возвращает (SubActors.Num() != 0)
```

<a id="sym-1331057"></a>

## ALODActor::ToggleForceView

Source/Runtime/Engine/Private/LODActor.cpp, строка 967 · function

```
void ALODActor::ToggleForceView()
```

AST · строки 967–971

```
970 Вызывает SetComponentsMinDrawDistance((StaticMeshComponent->MinDrawDistance == 0.0f) ? LODDrawDistance : 0.0f, true)
```

<a id="sym-1331058"></a>

## ALODActor::SetForcedView

Source/Runtime/Engine/Private/LODActor.cpp, строка 973 · function

```
void ALODActor::SetForcedView(const bool InState)
```

Передаёт управление SetComponentsMinDrawDistance с аргументами InState ? 0.0f : LODDrawDistance, true. Сам вызов записан как отдельная инструкция.

AST · строки 973–977

```
976 Вызывает SetComponentsMinDrawDistance(InState ? 0.0f : LODDrawDistance, true)
```

<a id="sym-1331059"></a>

## ALODActor::SetHiddenFromEditorView

Source/Runtime/Engine/Private/LODActor.cpp, строка 979 · function

```
void ALODActor::SetHiddenFromEditorView(const bool InState,const int32 ForceLODLevel)
```

AST · строки 979–1010

```
982 Если (GetStaticMeshComponent()->GetLODParentPrimitive() || LODLevel > ForceLODLevel )
984   Вызывает SetIsTemporarilyHiddenInEditor(InState)
986   Перебор — for (AActor* Actor : SubActors)
988     Если (Actor)
991       Если (LODLevel < ForceLODLevel)
993         Вызывает Actor->SetIsTemporarilyHiddenInEditor(InState)
997       Если (InState)
999         Вызывает Actor->SetLODParent(nullptr, 0.0f)
1001       Иначе
1003         Вызывает Actor->SetLODParent(GetLODComponentForActor(Actor), LODDrawDistance)
1009 Вызывает StaticMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1331060"></a>

## ALODActor::GetNumTrianglesInSubActors

Source/Runtime/Engine/Private/LODActor.cpp, строка 1012 · function

```
const uint32 ALODActor::GetNumTrianglesInSubActors()
```

AST · строки 1012–1015

```
1014 Возвращает NumTrianglesInSubActors
```

<a id="sym-1331061"></a>

## ALODActor::GetNumTrianglesInMergedMesh

Source/Runtime/Engine/Private/LODActor.cpp, строка 1017 · function

```
const uint32 ALODActor::GetNumTrianglesInMergedMesh()
```

AST · строки 1017–1020

```
1019 Возвращает NumTrianglesInMergedMesh
```

<a id="sym-1331062"></a>

## ALODActor::SetStaticMesh

Source/Runtime/Engine/Private/LODActor.cpp, строка 1022 · function

```
void ALODActor::SetStaticMesh(class UStaticMesh * InStaticMesh)
```

AST · строки 1022–1037

```
1024 Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh() != InStaticMesh)
1027   Вызывает StaticMeshComponent->SetMobility(EComponentMobility::Movable)
1028   Вызывает StaticMeshComponent->SetStaticMesh(InStaticMesh)
1029   Вызывает StaticMeshComponent->SetMobility(EComponentMobility::Static)
1031   Вызывает ensure(StaticMeshComponent->GetStaticMesh() == InStaticMesh)
1032   Если (InStaticMesh && InStaticMesh->GetRenderData() && InStaticMesh->GetRenderData()->LODResources.Num() > 0)
1034     Записывает в NumTrianglesInMergedMesh значение InStaticMesh->GetRenderData()->LODResources[0].GetNumTriangles()
```

<a id="sym-1331063"></a>

## ALODActor::ClearInstances

Source/Runtime/Engine/Private/LODActor.cpp, строка 1039 · function

```
void ALODActor::ClearInstances()
```

AST · строки 1039–1045

```
1041 Вызывает ForEachComponent<UInstancedStaticMeshComponent>(false, [this](UInstancedStaticMeshComponent* ISMComponent) { ISMComponent->ClearInstances(); })
```

<a id="sym-1331064"></a>

## ALODActor::ClearInstances::__anon9d51dc900c02

Source/Runtime/Engine/Private/LODActor.cpp, строка 1042 · function

```
ALODActor::ClearInstances::__anon9d51dc900c02(UInstancedStaticMeshComponent* ISMComponent)
```

Лямбда AST · строки 1042–1044

```
1041 Захват лямбды — [this]
1043 Вызывает ISMComponent->ClearInstances()
```

<a id="sym-1331065"></a>

## ALODActor::AddInstances

Source/Runtime/Engine/Private/LODActor.cpp, строка 1047 · function

```
void ALODActor::AddInstances(const UStaticMesh * InStaticMesh,const UMaterialInterface * InMaterial,const TArray<FTransform> & InTransforms,const TArray<FCustomPrimitiveData> & InCustomPrimitiveData)
```

AST · строки 1047–1079

```
1049 Вызывает check(InStaticMesh)
1050 Вызывает check(InMaterial)
1051 Вызывает check(!InTransforms.IsEmpty())
1052 Вызывает check(InCustomPrimitiveData.IsEmpty() || InCustomPrimitiveData.Num() == InTransforms.Num())
1054 Объявляет — UInstancedStaticMeshComponent* Component = GetOrCreateISMComponent(FHLODInstancingKey(InStaticMesh, InMaterial));
1057 Перебор — for (const FCustomPrimitiveData& CustomPrimData : InCustomPrimitiveData)
1059   Записывает в Component->NumCustomDataFloats значение FMath::Max(Component->NumCustomDataFloats, CustomPrimData.Data.Num())
1062 Вызывает Component->PreAllocateInstancesMemory(InTransforms.Num())
1065 Цикл — for (int32 i = 0; i < InTransforms.Num(); i++)
1067   Объявляет — int32 InstanceIndex = Component->AddInstance(InTransforms[i], /*bWorldSpace*/true);
1070   Если (!InCustomPrimitiveData.IsEmpty())
1072     Объявляет — const FCustomPrimitiveData& CustomPrimData = InCustomPrimitiveData[i];
1073     Вызывает Component->SetCustomData(InstanceIndex, CustomPrimData.Data)
1078 Вызывает UpdateSubActorLODParents()
```

<a id="sym-1331066"></a>

## ALODActor::AddInstances

Source/Runtime/Engine/Private/LODActor.cpp, строка 1081 · function

```
void ALODActor::AddInstances(const UStaticMesh * InStaticMesh,const UMaterialInterface * InMaterial,const TArray<FTransform> & InTransforms)
```

Передаёт управление AddInstances с аргументами InStaticMesh, InMaterial, InTransforms, {}. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1084

```
1083 Вызывает AddInstances(InStaticMesh, InMaterial, InTransforms, {})
```

<a id="sym-1331067"></a>

## ALODActor::UpdateSubActorLODParents

Source/Runtime/Engine/Private/LODActor.cpp, строка 1086 · function

```
void ALODActor::UpdateSubActorLODParents()
```

AST · строки 1086–1096

```
1088 Перебор — for (AActor* Actor : SubActors)
1090   Если (Actor && !Actor->IsPendingKillPending())
1092     Объявляет — UStaticMeshComponent* LODComponent = GetLODComponentForActor(Actor);
1093     Вызывает Actor->SetLODParent(LODComponent, LODComponent->MinDrawDistance)
```

<a id="sym-1331068"></a>

## ALODActor::CleanSubActorArray

Source/Runtime/Engine/Private/LODActor.cpp, строка 1098 · function

```
void ALODActor::CleanSubActorArray()
```

AST · строки 1098–1109

```
1100 Цикл — for (int32 SubActorIndex = 0; SubActorIndex < SubActors.Num(); ++SubActorIndex)
1102   Объявляет — AActor* Actor = SubActors[SubActorIndex];
1103   Если (!IsValid(Actor))
1105     Вызывает SubActors.RemoveAtSwap(SubActorIndex)
1106     Операция — SubActorIndex--
```

<a id="sym-1331069"></a>

## ALODActor::RecalculateDrawingDistance

Source/Runtime/Engine/Private/LODActor.cpp, строка 1111 · function

```
void ALODActor::RecalculateDrawingDistance(const float InTransitionScreenSize)
```

AST · строки 1111–1127

```
1114 Объявляет — static const float FOVRad = 90.0f * (float)UE_PI / 360.0f;
1115 Объявляет — static const FMatrix ProjectionMatrix = FPerspectiveMatrix(FOVRad, 1920, 1080, 0.01f);
1116 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
1117 Вызывает ForEachComponent<UStaticMeshComponent>(false, [&BoundsBuilder](UStaticMeshComponent* SMComponent) { BoundsBuilder += SMComponent->CalcBounds(FTransform()); })
1121 Объявляет — FBoxSphereBounds Bounds(BoundsBuilder);
1123 Объявляет — float DrawDistance = ComputeBoundsDrawDistance(InTransitionScreenSize, Bounds.SphereRadius, ProjectionMatrix);
1124 Вызывает SetDrawDistance(DrawDistance)
1126 Вызывает UpdateSubActorLODParents()
```

<a id="sym-1331070"></a>

## ALODActor::RecalculateDrawingDistance::__anon9d51dc900d02

Source/Runtime/Engine/Private/LODActor.cpp, строка 1118 · function

```
ALODActor::RecalculateDrawingDistance::__anon9d51dc900d02(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 1118–1120

```
1117 Захват лямбды — [&BoundsBuilder]
1119 Обновляет BoundsBuilder операцией += с SMComponent->CalcBounds(FTransform())
```

<a id="sym-1331071"></a>

## ALODActor::UpdateProxyDesc

Source/Runtime/Engine/Private/LODActor.cpp, строка 1129 · function

```
bool ALODActor::UpdateProxyDesc()
```

AST · строки 1129–1137

```
1131 Если (ProxyDesc)
1133   Возвращает ProxyDesc->UpdateFromLODActor(this)
1136 Возвращает false
```

<a id="sym-1331072"></a>

## ALODActor::ShouldUseInstancing

Source/Runtime/Engine/Private/LODActor.cpp, строка 1139 · function

```
bool ALODActor::ShouldUseInstancing(const UStaticMeshComponent * InComponent)
```

AST · строки 1139–1168

```
1141 Вызывает check(InComponent)
1143 Если (InComponent->HLODBatchingPolicy != EHLODBatchingPolicy::Instancing)
1145   Возвращает false
1148 Объявляет — const UStaticMesh* StaticMesh = InComponent->GetStaticMesh();
1149 Если (StaticMesh == nullptr)
1151   Возвращает false
1154 Если (StaticMesh->GetNumLODs() == 0)
1156   Возвращает false
1159 Объявляет — const int32 LODIndex = StaticMesh->GetNumLODs() - 1;
1160 Объявляет — const FStaticMeshLODResources& StaticMeshLOD = StaticMesh->GetRenderData()->LODResources[LODIndex];
1162 Если (StaticMeshLOD.Sections.Num() != 1)
1164   Возвращает false
1167 Возвращает true
```

<a id="sym-1331073"></a>

## GetImposterStaticMesh

Source/Runtime/Engine/Private/LODActor.cpp, строка 1170 · function

```
UStaticMesh * GetImposterStaticMesh(const UStaticMeshComponent * InComponent)
```

AST · строки 1170–1178

```
1172 Объявляет — UStaticMesh* ImposterStaticMesh = nullptr;
1174 Объявляет — FString ImposterStaticMeshName = InComponent->GetStaticMesh()->GetPackage()->GetPathName() + TEXT("_ImposterMesh");
1175 Записывает в ImposterStaticMesh значение LoadObject<UStaticMesh>(nullptr, *ImposterStaticMeshName, nullptr, LOAD_Quiet | LOAD_NoWarn)
1177 Возвращает ImposterStaticMesh
```

<a id="sym-1331074"></a>

## GetImposterMaterial

Source/Runtime/Engine/Private/LODActor.cpp, строка 1180 · function

```
UMaterialInterface * GetImposterMaterial(const UStaticMeshComponent * InComponent)
```

AST · строки 1180–1203

```
1182 Объявляет — UMaterialInterface* ImposterMaterial = nullptr;
1184 Объявляет — UStaticMesh* StaticMesh = InComponent->GetStaticMesh();
1185 Вызывает check(StaticMesh)
1188 Объявляет — const int32 LODIndex = StaticMesh->GetNumLODs() - 1;
1191 Объявляет — const FStaticMeshSectionArray& Sections = StaticMesh->GetRenderData()->LODResources[LODIndex].Sections;
1192 Если (Sections.Num() == 1)
1195   Записывает в ImposterMaterial значение InComponent->GetMaterial(Sections[0].MaterialIndex)
1197 Иначе
1199   Вызывает UE_LOGF(LogHLOD, Warning, "Imposter's static mesh %ls has multiple mesh sections for its lowest LOD", *StaticMesh->GetName())
1202 Возвращает ImposterMaterial
```

<a id="sym-1331075"></a>

## GetInstancingKey

Source/Runtime/Engine/Private/LODActor.cpp, строка 1205 · function

```
FHLODInstancingKey GetInstancingKey(const AActor * InActor,int32 InLODLevel)
```

AST · строки 1205–1223

```
1207 Объявляет — FHLODInstancingKey InstancingKey;
1209 Объявляет — TArray<UStaticMeshComponent*> Components;
1210 Вызывает InActor->GetComponents(Components)
1211 Вызывает Components.RemoveAll([&](UStaticMeshComponent* Val) { return Val->GetStaticMesh() == nullptr || !Val->ShouldGenerateAutoLOD(InLODLevel - 1); })
1216 Если (Components.Num() == 1 && ALODActor::ShouldUseInstancing(Components[0]))
1218   Записывает в InstancingKey.StaticMesh значение GetImposterStaticMesh(Components[0])
1219   Записывает в InstancingKey.Material значение GetImposterMaterial(Components[0])
1222 Возвращает InstancingKey
```

<a id="sym-1331076"></a>

## GetInstancingKey::__anon9d51dc900e02

Source/Runtime/Engine/Private/LODActor.cpp, строка 1212 · function

```
GetInstancingKey::__anon9d51dc900e02(UStaticMeshComponent* Val)
```

Лямбда AST · строки 1212–1214

```
1211 Захват лямбды — [&]
1213 Возвращает Val->GetStaticMesh() == nullptr || !Val->ShouldGenerateAutoLOD(InLODLevel - 1)
```

<a id="sym-1331077"></a>

## ALODActor::GetISMComponent

Source/Runtime/Engine/Private/LODActor.cpp, строка 1225 · function

```
UInstancedStaticMeshComponent * ALODActor::GetISMComponent(const FHLODInstancingKey & InstancingKey) const
```

Возвращает результат InstancedStaticMeshComponents.FindRef с аргументами InstancingKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1228

```
1227 Возвращает InstancedStaticMeshComponents.FindRef(InstancingKey)
```

<a id="sym-1331078"></a>

## ALODActor::GetOrCreateISMComponent

Source/Runtime/Engine/Private/LODActor.cpp, строка 1230 · function

```
UInstancedStaticMeshComponent * ALODActor::GetOrCreateISMComponent(const FHLODInstancingKey & InstancingKey)
```

AST · строки 1230–1259

```
1232 Объявляет — UInstancedStaticMeshComponent* LODComponent = GetISMComponent(InstancingKey);
1233 Если (LODComponent == nullptr)
1235   Записывает в LODComponent значение NewObject<UInstancedStaticMeshComponent>(this)
1236   Вызывает SetupComponent(LODComponent)
1237   Вызывает AddInstanceComponent(LODComponent)
1238   Вызывает LODComponent->SetupAttachment(GetRootComponent())
1240   Вызывает LODComponent->SetStaticMesh(const_cast<UStaticMesh*>(ToRawPtr(InstancingKey.StaticMesh)))
1241   Вызывает LODComponent->SetMaterial(0, const_cast<UMaterialInterface*>(ToRawPtr(InstancingKey.Material)))
1243   Если (StaticMeshComponent->IsRegistered())
1245     Вызывает LODComponent->RegisterComponent()
1247   Иначе
1249     Записывает в LODComponent->bAutoRegister значение StaticMeshComponent->bAutoRegister
1252   Вызывает InstancedStaticMeshComponents.Emplace(InstancingKey, LODComponent)
1255 Вызывает check(LODComponent->GetStaticMesh() == InstancingKey.StaticMesh)
1256 Вызывает check(LODComponent->GetMaterial(0) == InstancingKey.Material)
1258 Возвращает LODComponent
```

<a id="sym-1331079"></a>

## ALODActor::GetLODComponentForActor

Source/Runtime/Engine/Private/LODActor.cpp, строка 1261 · function

```
UStaticMeshComponent * ALODActor::GetLODComponentForActor(const AActor * InActor,bool bInFallbackToDefault) const
```

AST · строки 1261–1280

```
1263 Объявляет — UStaticMeshComponent* LODComponent = StaticMeshComponent;
1265 Если (!InActor->IsA<ALODActor>())
1267   Объявляет — FHLODInstancingKey InstancingKey = GetInstancingKey(InActor, LODLevel);
1268   Если (InstancingKey.IsValid())
1270     Записывает в LODComponent значение GetISMComponent(InstancingKey)
1271     Если (LODComponent == nullptr && bInFallbackToDefault)
1274       Записывает в LODComponent значение StaticMeshComponent
1279 Возвращает LODComponent
```

<a id="sym-1331080"></a>

## ALODActor::GetOrCreateLODComponentForActor

Source/Runtime/Engine/Private/LODActor.cpp, строка 1282 · function

```
UStaticMeshComponent * ALODActor::GetOrCreateLODComponentForActor(const AActor * InActor)
```

AST · строки 1282–1297

```
1284 Объявляет — UStaticMeshComponent* LODComponent = StaticMeshComponent;
1286 Если (!InActor->IsA<ALODActor>())
1288   Объявляет — FHLODInstancingKey InstancingKey = GetInstancingKey(InActor, LODLevel);
1289   Если (InstancingKey.IsValid())
1291     Записывает в LODComponent значение GetOrCreateISMComponent(InstancingKey)
1295 Вызывает check(LODComponent != nullptr)
1296 Возвращает LODComponent
```

<a id="sym-1331081"></a>

## ALODActor::GetComponentsBoundingBox

Source/Runtime/Engine/Private/LODActor.cpp, строка 1301 · function

```
FBox ALODActor::GetComponentsBoundingBox(bool bNonColliding,bool bIncludeFromChildActors) const
```

AST · строки 1301–1334

```
1303 Объявляет — FBox BoundBox = Super::GetComponentsBoundingBox(bNonColliding);
1306 Если (BoundBox.GetVolume() == 0.0f)
1308   Записывает в BoundBox значение FBox(ForceInit)
1311 Если (bNonColliding)
1313   Объявляет — bool bHasStaticMeshes = false;
1314   Вызывает ForEachComponent<UStaticMeshComponent>(false, [&bHasStaticMeshes](UStaticMeshComponent* SMComponent) { bHasStaticMeshes |= SMComponent->GetStaticMesh() != nullptr; })
1320   Если (!bHasStaticMeshes)
1322     Объявляет — FBox SMBoundBox(ForceInit);
1323     Перебор — for (AActor* Actor : SubActors)
1325       Если (Actor)
1327         Обновляет BoundBox операцией += с Actor->GetComponentsBoundingBox(bNonColliding, bIncludeFromChildActors)
1333 Возвращает BoundBox
```

<a id="sym-1331082"></a>

## ALODActor::GetComponentsBoundingBox::__anon9d51dc900f02

Source/Runtime/Engine/Private/LODActor.cpp, строка 1315 · function

```
ALODActor::GetComponentsBoundingBox::__anon9d51dc900f02(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 1315–1317

```
1314 Захват лямбды — [&bHasStaticMeshes]
1316 Обновляет bHasStaticMeshes операцией |= с SMComponent->GetStaticMesh() != nullptr
```

<a id="sym-1331083"></a>

## ALODActor::OnCVarsChanged

Source/Runtime/Engine/Private/LODActor.cpp, строка 1336 · function

```
void ALODActor::OnCVarsChanged()
```

AST · строки 1336–1386

```
1339 Объявляет — static int32 CachedMaximumAllowedHLODLevel = MIN_int32;
1340 Объявляет — const int32 MaximumAllowedHLODLevel = GMaximumAllowedHLODLevel;
1342 Если (MaximumAllowedHLODLevel != CachedMaximumAllowedHLODLevel)
1344   Записывает в CachedMaximumAllowedHLODLevel значение MaximumAllowedHLODLevel
1346   Перебор — for (ALODActor* Actor : TObjectRange<ALODActor>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
1348     Вызывает Actor->UpdateRegistrationToMatchMaximumLODLevel()
1352 Объявляет — static TArray<float> CachedDistances = HLODDistances;
1353 Вызывает ParseOverrideDistancesCVar()
1355 Объявляет — const bool bInvalidatedCachedValues = [&]() -> bool { for (int32 Index = 0; Index < CachedDistances.Num(); ++Index) { const float CachedDistance = CachedDistances[Index]; if (HLODDistances.IsValidIndex(Index)) { const float NewDistance = HLODDistances[Index]; if (NewDistance != CachedDistance) { return true; } } else { return true; } } return CachedDistances.Num() != HLODDistances.Num(); }();
1377 Если (bInvalidatedCachedValues)
1379   Записывает в CachedDistances значение HLODDistances
1380   Объявляет — const int32 NumDistances = CachedDistances.Num();
1381   Перебор — for (ALODActor* Actor : TObjectRange<ALODActor>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
1383     Вызывает Actor->UpdateOverrideTransitionDistance()
```

<a id="sym-1331084"></a>

## ALODActor::OnCVarsChanged::__anon9d51dc901002

Source/Runtime/Engine/Private/LODActor.cpp, строка 1356 · function

```
bool ALODActor::OnCVarsChanged::__anon9d51dc901002()
```

Лямбда AST · строки 1356–1375

```
1355 Захват лямбды — [&]
1357 Цикл — for (int32 Index = 0; Index < CachedDistances.Num(); ++Index)
1359   Объявляет — const float CachedDistance = CachedDistances[Index];
1360   Если (HLODDistances.IsValidIndex(Index))
1362     Объявляет — const float NewDistance = HLODDistances[Index];
1363     Если (NewDistance != CachedDistance)
1365       Возвращает true
1368   Иначе
1370     Возвращает true
1374 Возвращает CachedDistances.Num() != HLODDistances.Num()
```

<a id="sym-1331085"></a>

## ALODActor::Serialize

Source/Runtime/Engine/Private/LODActor.cpp, строка 1389 · function

```
void ALODActor::Serialize(FArchive & Ar)
```

AST · строки 1389–1414

```
1391 Ветка препроцессора — #if WITH_EDITOR
1392   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE && Ar.IsSaving())
1394     Записывает в Key значение UHLODProxy::GenerateKeyForActor(this)
1398 Вызывает Super::Serialize(Ar)
1399 Ветка препроцессора — #if WITH_EDITOR
1400   Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
1401   Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1403   Записывает в bRequiresLODScreenSizeConversion значение Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::LODsUseResolutionIndependentScreenSize
1405   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::CullDistanceRefactor_NeverCullALODActorsByDefault)
1407     Если (UStaticMeshComponent* SMComponent = GetStaticMeshComponent())
1409       Записывает в SMComponent->LDMaxDrawDistance значение 0.f
1410       Записывает в SMComponent->bNeverDistanceCull значение true
```

<a id="sym-1331086"></a>

## ALODActor::PreSave

Source/Runtime/Engine/Private/LODActor.cpp, строка 1418 · function

```
void ALODActor::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1418–1435

```
1420 Вызывает Super::PreSave(ObjectSaveContext)
1424 Если (!ObjectSaveContext.IsCooking())
1426   Объявляет — const bool bMustUndoLevelTransform = false;
1427   Записывает в Key значение UHLODProxy::GenerateKeyForActor(this, bMustUndoLevelTransform)
1431 Если (!IsBuilt(true))
1433   Вызывает UE_LOGF(LogHLOD, Log, "HLOD actor %ls in map %ls is not built. Meshes may not match.", *GetName(), *GetOutermost()->GetName())
```

<a id="sym-1331087"></a>

## FPendingLatentAction::GetDescription

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 31 · function

```
FString FPendingLatentAction::GetDescription() const
```

Возвращает результат TEXT с аргументами "Not implemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает TEXT("Not implemented")
```

<a id="sym-1331088"></a>

## FLatentActionManager::AddNewAction

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 40 · function

```
void FLatentActionManager::AddNewAction(UObject * InActionObject,int32 UUID,FPendingLatentAction * NewAction)
```

AST · строки 40–50

```
42 Объявляет — TSharedPtr<FObjectActions>& ObjectActions = ObjectToActionListMap.FindOrAdd(InActionObject);
43 Если (!ObjectActions.Get())
45   Записывает в ObjectActions значение MakeShareable(new FObjectActions())
47 Вызывает ObjectActions->ActionList.Add(UUID, NewAction)
49 Вызывает LatentActionsChangedDelegate.Broadcast(InActionObject, ELatentActionChangeType::ActionsAdded)
```

<a id="sym-1331089"></a>

## FLatentActionManager::RemoveActionsForObject

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 52 · function

```
void FLatentActionManager::RemoveActionsForObject(TWeakObjectPtr<UObject> InObject)
```

AST · строки 52–75

```
54 Объявляет — FObjectActions* ObjectActions = GetActionsForObject(InObject);
55 Если (ObjectActions)
57   Объявляет — FWeakObjectAndActions* FoundEntry = ActionsToRemoveMap.FindByPredicate([InObject](const FWeakObjectAndActions& Entry) { return Entry.Key.HasSameIndexAndSerialNumber(InObject); });
59   Объявляет — TSharedPtr<TArray<FUuidAndAction>> ActionToRemoveListPtr;
60   Если (FoundEntry)
62     Записывает в ActionToRemoveListPtr значение FoundEntry->Value
64   Иначе
66     Записывает в ActionToRemoveListPtr значение MakeShareable(new TArray<FUuidAndAction>())
67     Вызывает ActionsToRemoveMap.Emplace(FWeakObjectAndActions(InObject, ActionToRemoveListPtr))
69   Вызывает ActionToRemoveListPtr->Reserve(ActionToRemoveListPtr->Num() + ObjectActions->ActionList.Num())
70   Цикл — for (FActionList::TConstIterator It(ObjectActions->ActionList); It; ++It)
72     Вызывает ActionToRemoveListPtr->Add(*It)
```

<a id="sym-1331090"></a>

## FLatentActionManager::RemoveActionsForObject::__anona884d2390102

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 57 · function

```
FLatentActionManager::RemoveActionsForObject::__anona884d2390102(const FWeakObjectAndActions& Entry)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [InObject]
57 Возвращает Entry.Key.HasSameIndexAndSerialNumber(InObject)
```

<a id="sym-1331091"></a>

## FLatentActionManager::GetNumActionsForObject

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 77 · function

```
int32 FLatentActionManager::GetNumActionsForObject(TWeakObjectPtr<UObject> InObject)
```

AST · строки 77–86

```
79 Объявляет — FObjectActions* ObjectActions = GetActionsForObject(InObject);
80 Если (ObjectActions)
82   Возвращает ObjectActions->ActionList.Num()
85 Возвращает 0
```

<a id="sym-1331092"></a>

## FLatentActionManager::BeginFrame

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 92 · function

```
void FLatentActionManager::BeginFrame()
```

AST · строки 92–100

```
94 Перебор — for (TPair<TWeakObjectPtr<UObject>, TSharedPtr<FObjectActions>>& ActionPair : ObjectToActionListMap)
96   Объявляет — FObjectActions* ObjectActions = ActionPair.Value.Get();
97   Вызывает check(ObjectActions)
98   Записывает в ObjectActions->bProcessedThisFrame значение false
```

<a id="sym-1331093"></a>

## FLatentActionStat::FLatentActionStat

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 121 · function

```
FLatentActionStat::FLatentActionStat(FName InObjectName,FName InClassName,double InDuration)
```

AST · строки 121–126

```
122 Инициализирует — : ObjectName(InObjectName) , ClassName(InClassName) , Duration(InDuration)
125 Пустое тело функции.
```

<a id="sym-1331094"></a>

## FScopedLatentActionTimer::FScopedLatentActionTimer

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 137 · function

```
FScopedLatentActionTimer::FScopedLatentActionTimer(UObject * InObject)
```

AST · строки 137–153

```
139 Объявляет — UClass* ObjectClass = nullptr;
140 Если (InObject)
142   Записывает в ObjectName значение InObject->GetFName()
143   Записывает в ObjectClass значение InObject->GetClass()
145 Иначе
147   Записывает в ObjectName значение NAME_None
150 Записывает в ClassName значение ObjectClass ? ObjectClass->GetFName() : NAME_None
152 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1331095"></a>

## FScopedLatentActionTimer::~FScopedLatentActionTimer

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 155 · function

```
FScopedLatentActionTimer::~FScopedLatentActionTimer()
```

AST · строки 155–160

```
157 Объявляет — const double EndTime = FPlatformTime::Seconds();
158 Объявляет — const double Duration = EndTime - StartTime;
159 Вызывает GLatentActionStats.Emplace(ObjectName, ClassName, Duration)
```

<a id="sym-1331096"></a>

## FLatentActionManager::ProcessLatentActions

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 168 · function

```
void FLatentActionManager::ProcessLatentActions(UObject * InObject,float DeltaTime)
```

AST с фрагментами · строки 168–316

```
170 Ветка препроцессора — #if LATENT_ACTION_PROFILING_ENABLED
171   Вызывает GLatentActionStats.Reset()
172   Объявляет — const double StartTime = FPlatformTime::Seconds();
175 Если (!ActionsToRemoveMap.IsEmpty())
177   Вызывает SCOPE_CYCLE_COUNTER(STAT_RemoveLatentActions)
178   Цикл — for (FActionsForObject::TIterator It(ActionsToRemoveMap); It; ++It)
180     Объявляет — auto LatentActionWork = [this, &It]() { FObjectActions* ObjectActions = GetActionsForObject(It->Key); TSharedPtr<TArray<FUuidAndAction>> ActionToRemoveListPtr = It->Value; if (ActionToRemoveListPtr.IsValid() && ObjectActions) { for (const FUuidAndAction& PendingActionToKill : *ActionToRemoveListPtr) { FPendingLatentAction* Action = PendingActionToKill.Value; const int32 RemovedNum = ObjectActions->ActionList.RemoveSingle(PendingActionToKill.Key, Action); if (RemovedNum && Action) { Action->NotifyActionAborted(); delete Action; } } // Notify listeners that latent actions for this object were removed LatentActionsChangedDelegate.Broadcast(It->Key.Get(), ELatentActionChangeType::ActionsRemoved); } };
202     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
203       Если (!AutoRTFM::IsClosed())
205         Объявляет — static FName TransactionalWorkName("FLatentActionManager::ProcessLatentActions_Remove");
206         Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName, [LatentActionWork]{ LatentActionWork(); })
210       Фрагмент с неоднозначным синтаксисом — else
213     Вызывает LatentActionWork()
216   Вызывает ActionsToRemoveMap.Reset()
219 Если (InObject)
221   Если (FObjectActions* ObjectActions = GetActionsForObject(InObject))
223     Если (!ObjectActions->bProcessedThisFrame)
225       Вызывает SCOPE_CYCLE_COUNTER(STAT_TickLatentActions)
226       Ветка препроцессора — #if LATENT_ACTION_PROFILING_ENABLED
227         Объявляет — FScopedLatentActionTimer Timer(InObject);
230       Вызывает TickLatentActionForObject(DeltaTime, ObjectActions->ActionList, InObject)
231       Записывает в ObjectActions->bProcessedThisFrame значение true
235 Иначе
235   Если (!ObjectToActionListMap.IsEmpty())
237     Вызывает SCOPE_CYCLE_COUNTER(STAT_TickLatentActions)
238     Цикл — for (FObjectToActionListMap::TIterator ObjIt(ObjectToActionListMap); ObjIt; ++ObjIt)
240       Объявляет — auto LatentActionWork = [this, DeltaTime, &ObjIt]() { UObject* Object = ObjIt.Key().Get(); FObjectActions* ObjectActions = ObjIt.Value().Get(); check(ObjectActions); FActionList& ObjectActionList = ObjectActions->ActionList; if (Object) { // Tick all outstanding actions for this object if (!ObjectActions->bProcessedThisFrame && ObjectActionList.Num() > 0) { #if LATENT_ACTION_PROFILING_ENABLED FScopedLatentActionTimer Timer(Object); #endif // LATENT_ACTION_PROFILING_ENABLED TickLatentActionForObject(DeltaTime, ObjectActionList, Object); ensure(ObjectActions == ObjIt.Value().Get()); ObjectActions->bProcessedThisFrame = true; } } else { // Terminate all outstanding actions for this object, which has been GCed for (TMultiMap<int32, FPendingLatentAction*>::TConstIterator It(ObjectActionList); It; ++It) { if (FPendingLatentAction* Action = It.Value()) { Action->NotifyObjectDestroyed(); delete Action; } } ObjectActionList.Reset(); } // Remove the entry if there are no pending actions remaining for this object (or if the object was NULLed and cleaned up) if (ObjectActionList.Num() == 0) { ObjIt.RemoveCurrent(); } };
281       Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
282         Если (!AutoRTFM::IsClosed())
284           Объявляет — static FName TransactionalWorkName("FLatentActionManager::ProcessLatentActions");
285           Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName, [LatentActionWork]{ LatentActionWork(); })
289         Фрагмент с неоднозначным синтаксисом — else
292       Вызывает LatentActionWork()
297 Ветка препроцессора — #if LATENT_ACTION_PROFILING_ENABLED
298   Объявляет — const double EndTime = FPlatformTime::Seconds();
299   Объявляет — const double Duration = EndTime - StartTime;
300   Если (GLatentActionDurationLoggingThreshold > 0.0 && Duration >= GLatentActionDurationLoggingThreshold)
303     Вызывает UE_LOGF(LogScript, Warning, "%ls took longer than %f ms when updating %d latent actions!  Dumping all actions that took longer than %f ms.", ANSI_TO_TCHAR(__FUNCTION__), GLatentActionDurationLoggingThreshold * 1000.0, GLatentActionStats.Num(), GLatentActionMinDurationToLog * 1000.0)
305     Вызывает GLatentActionStats.Sort([](const auto& Lhs, const auto& Rhs) { return Lhs.Duration > Rhs.Duration; })
307     Цикл — for (int32 i = 0; i < GLatentActionStats.Num(); ++i)
309       Если (GLatentActionStats[i].Duration > GLatentActionMinDurationToLog)
311         Вызывает UE_LOGF(LogScript, Warning, "Class = %ls, Object = %ls, Duration = %f ms", *GLatentActionStats[i].ClassName.ToString(), *GLatentActionStats[i].ObjectName.ToString(), GLatentActionStats[i].Duration * 1000.0)
```

<a id="sym-1331097"></a>

## FLatentActionManager::ProcessLatentActions::__anona884d2390202

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 181 · function

```
FLatentActionManager::ProcessLatentActions::__anona884d2390202()
```

Лямбда AST · строки 181–200

```
180 Захват лямбды — [this, &It]
182 Объявляет — FObjectActions* ObjectActions = GetActionsForObject(It->Key);
183 Объявляет — TSharedPtr<TArray<FUuidAndAction>> ActionToRemoveListPtr = It->Value;
184 Если (ActionToRemoveListPtr.IsValid() && ObjectActions)
186   Перебор — for (const FUuidAndAction& PendingActionToKill : *ActionToRemoveListPtr)
188     Объявляет — FPendingLatentAction* Action = PendingActionToKill.Value;
189     Объявляет — const int32 RemovedNum = ObjectActions->ActionList.RemoveSingle(PendingActionToKill.Key, Action);
190     Если (RemovedNum && Action)
192       Вызывает Action->NotifyActionAborted()
193       Операция — delete Action
198   Вызывает LatentActionsChangedDelegate.Broadcast(It->Key.Get(), ELatentActionChangeType::ActionsRemoved)
```

<a id="sym-1331098"></a>

## FLatentActionManager::ProcessLatentActions::__anona884d2390302

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 206 · function

```
FLatentActionManager::ProcessLatentActions::__anona884d2390302
```

Лямбда AST · строки 206–208

```
206 Захват лямбды — [LatentActionWork]
207 Вызывает LatentActionWork()
```

<a id="sym-1331099"></a>

## FLatentActionManager::ProcessLatentActions::__anona884d2390402

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 241 · function

```
FLatentActionManager::ProcessLatentActions::__anona884d2390402()
```

Лямбда AST · строки 241–279

```
240 Захват лямбды — [this, DeltaTime, &ObjIt]
242 Объявляет — UObject* Object = ObjIt.Key().Get();
243 Объявляет — FObjectActions* ObjectActions = ObjIt.Value().Get();
244 Вызывает check(ObjectActions)
245 Объявляет — FActionList& ObjectActionList = ObjectActions->ActionList;
247 Если (Object)
250   Если (!ObjectActions->bProcessedThisFrame && ObjectActionList.Num() > 0)
252     Ветка препроцессора — #if LATENT_ACTION_PROFILING_ENABLED
253       Объявляет — FScopedLatentActionTimer Timer(Object);
255     Вызывает TickLatentActionForObject(DeltaTime, ObjectActionList, Object)
256     Вызывает ensure(ObjectActions == ObjIt.Value().Get())
257     Записывает в ObjectActions->bProcessedThisFrame значение true
260 Иначе
263   Цикл — for (TMultiMap<int32, FPendingLatentAction*>::TConstIterator It(ObjectActionList); It; ++It)
265     Если (FPendingLatentAction* Action = It.Value())
267       Вызывает Action->NotifyObjectDestroyed()
268       Операция — delete Action
271   Вызывает ObjectActionList.Reset()
275 Если (ObjectActionList.Num() == 0)
277   Вызывает ObjIt.RemoveCurrent()
```

<a id="sym-1331100"></a>

## FLatentActionManager::ProcessLatentActions::__anona884d2390502

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 285 · function

```
FLatentActionManager::ProcessLatentActions::__anona884d2390502
```

Лямбда AST · строки 285–287

```
285 Захват лямбды — [LatentActionWork]
286 Вызывает LatentActionWork()
```

<a id="sym-1331101"></a>

## FLatentActionManager::ProcessLatentActions::__anona884d2390602

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 305 · function

```
FLatentActionManager::ProcessLatentActions::__anona884d2390602(const auto& Lhs, const auto& Rhs)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — []
305 Возвращает Lhs.Duration > Rhs.Duration
```

<a id="sym-1331102"></a>

## FLatentActionManager::TickLatentActionForObject

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 318 · function

```
void FLatentActionManager::TickLatentActionForObject(float DeltaTime,FActionList & ObjectActionList,UObject * InObject)
```

AST · строки 318–382

```
321 Операция — using FActionElementArray = TArray<TPair<int32, class FPendingLatentAction*>, TInlineAllocator<32>>;
322 Объявляет — FActionElementArray ItemsToRemove;
323 Перебор — for (const TPair<int32, class FPendingLatentAction*>& Element : ObjectActionList)
325   Вызывает ItemsToRemove.Add(Element)
328 Объявляет — FLatentResponse Response(DeltaTime);
329 Цикл — for (FActionElementArray::TIterator It = ItemsToRemove.CreateIterator(); It; ++It)
331   Объявляет — FPendingLatentAction* Action = It->Value;
333   Записывает в Response.bRemoveAction значение false
335   Вызывает Action->UpdateOperation(Response)
337   Если (!Response.bRemoveAction)
339     Вызывает It.RemoveCurrent()
344 Перебор — for (const TPair<int32, class FPendingLatentAction*>& ItemPair : ItemsToRemove)
346   Объявляет — const int32 ItemIndex = ItemPair.Key;
347   Объявляет — FPendingLatentAction* DyingAction = ItemPair.Value;
348   Вызывает ObjectActionList.Remove(ItemIndex, DyingAction)
349   Операция — delete DyingAction
352 Если (ItemsToRemove.Num() > 0)
354   Вызывает LatentActionsChangedDelegate.Broadcast(InObject, ELatentActionChangeType::ActionsRemoved)
358 Перебор — for (FLatentResponse::FExecutionInfo& LinkInfo : Response.LinksToExecute)
360   Если (LinkInfo.LinkID != INDEX_NONE)
362     Если (UObject* CallbackTarget = LinkInfo.CallbackTarget.Get())
364       Вызывает check(CallbackTarget == InObject)
366       Если (UFunction* ExecutionFunction = CallbackTarget->FindFunction(LinkInfo.ExecutionFunction))
368         Вызывает CallbackTarget->ProcessEvent(ExecutionFunction, &(LinkInfo.LinkID))
370       Иначе
372         Вызывает UE_LOGF(LogScript, Warning, "FLatentActionManager::ProcessLatentActions: Could not find latent action resume point named '%ls' on '%ls' called by '%ls'", *LinkInfo.ExecutionFunction.ToString(), *(CallbackTarget->GetPathName()), *(InObject->GetPathName()))
376     Иначе
378       Вызывает UE_LOGF(LogScript, Warning, "FLatentActionManager::ProcessLatentActions: CallbackTarget is None.")
```

<a id="sym-1331103"></a>

## FLatentActionManager::GetDescription

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 387 · function

```
FString FLatentActionManager::GetDescription(UObject * InObject,int32 UUID) const
```

AST · строки 387–413

```
389 Вызывает check(InObject)
391 Объявляет — FString Description = *NSLOCTEXT("LatentActionManager", "NoPendingActions", "No Pending Actions").ToString();
393 Объявляет — const FObjectActions* ObjectActions = GetActionsForObject(InObject);
394 Если (ObjectActions && ObjectActions->ActionList.Num() > 0)
396   Объявляет — TArray<FPendingLatentAction*> Actions;
397   Вызывает ObjectActions->ActionList.MultiFind(UUID, Actions)
399   Объявляет — const int32 PendingActions = Actions.Num();
402   Если (PendingActions > 0)
404     Объявляет — FPendingLatentAction* PrimaryAction = Actions[0];
405     Объявляет — FString ActionDesc = PrimaryAction->GetDescription();
407     Записывает в Description значение (PendingActions > 1) ? FText::Format(NSLOCTEXT("LatentActionManager", "NumPendingActionsFwd", "{0} Pending Actions: {1}"), PendingActions, FText::FromString(ActionDesc)).ToString() : ActionDesc
412 Возвращает Description
```

<a id="sym-1331104"></a>

## FLatentActionManager::GetActiveUUIDs

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 415 · function

```
void FLatentActionManager::GetActiveUUIDs(UObject * InObject,TSet<int32> & UUIDList) const
```

AST · строки 415–427

```
417 Вызывает check(InObject)
419 Объявляет — const FObjectActions* ObjectActions = GetActionsForObject(InObject);
420 Если (ObjectActions && ObjectActions->ActionList.Num() > 0)
422   Цикл — for (TMultiMap<int32, FPendingLatentAction*>::TConstIterator It(ObjectActions->ActionList); It; ++It)
424     Вызывает UUIDList.Add(It.Key())
```

<a id="sym-1331105"></a>

## FLatentActionManager::~FLatentActionManager

Source/Runtime/Engine/Private/LatentActionManager.cpp, строка 431 · function

```
FLatentActionManager::~FLatentActionManager()
```

AST · строки 431–447

```
433 Перебор — for (TPair<TWeakObjectPtr<UObject>, TSharedPtr<FObjectActions>>& ObjectActionListIterator : ObjectToActionListMap)
435   Объявляет — TSharedPtr<FObjectActions>& ObjectActions = ObjectActionListIterator.Value;
436   Если (ObjectActions.IsValid())
438     Перебор — for (auto& ActionIterator : ObjectActions->ActionList)
440       Объявляет — FPendingLatentAction* Action = ActionIterator.Value;
441       Записывает в ActionIterator.Value значение nullptr
442       Операция — delete Action
444     Вызывает ObjectActions->ActionList.Reset()
```

<a id="sym-1331106"></a>

## ULayer::ULayer

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 7 · function

```
ULayer::ULayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer) , LayerName( NAME_None ) , bIsVisible( true )
11 Пустое тело функции.
```

<a id="sym-1331107"></a>

## ULayer::SetLayerName

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 14 · function

```
void ULayer::SetLayerName(FName InLayerName)
```

Выполняет присваивание LayerName из InLayerName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в LayerName значение InLayerName
```

<a id="sym-1331108"></a>

## ULayer::GetLayerName

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 19 · function

```
FName ULayer::GetLayerName() const
```

AST · строки 19–22

```
21 Возвращает LayerName
```

<a id="sym-1331109"></a>

## ULayer::SetVisible

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 24 · function

```
void ULayer::SetVisible(bool bInIsVisible)
```

Выполняет присваивание bIsVisible из bInIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в bIsVisible значение bInIsVisible
```

<a id="sym-1331110"></a>

## ULayer::IsVisible

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 29 · function

```
bool ULayer::IsVisible() const
```

AST · строки 29–32

```
31 Возвращает bIsVisible
```

<a id="sym-1331111"></a>

## ULayer::ClearActorStats

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 34 · function

```
void ULayer::ClearActorStats()
```

Передаёт управление ActorStats.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает ActorStats.Empty()
```

<a id="sym-1331112"></a>

## ULayer::AddToStats

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 39 · function

```
void ULayer::AddToStats(AActor * Actor)
```

AST · строки 39–62

```
41 Объявляет — UClass* ActorClass = Actor->GetClass();
43 Объявляет — bool bFoundClassStats = false;
44 Перебор — for (FLayerActorStats& Stats : ActorStats)
46   Если (Stats.Type == ActorClass)
48     Операция — Stats.Total++
49     Записывает в bFoundClassStats значение true
50     Выходит из ближайшего цикла или switch — break;
54 Если (!bFoundClassStats)
56   Объявляет — FLayerActorStats NewActorStats;
57   Записывает в NewActorStats.Total значение 1
58   Записывает в NewActorStats.Type значение ActorClass
60   Вызывает ActorStats.Add(NewActorStats)
```

<a id="sym-1331113"></a>

## ULayer::RemoveFromStats

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 64 · function

```
bool ULayer::RemoveFromStats(AActor * Actor)
```

AST · строки 64–87

```
66 Объявляет — UClass* ActorClass = Actor->GetClass();
68 Объявляет — bool bFoundClassStats = false;
69 Цикл — for (int StatsIndex = 0; StatsIndex < ActorStats.Num(); StatsIndex++)
71   Объявляет — FLayerActorStats& Stats = ActorStats[StatsIndex];
73   Если (Stats.Type == ActorClass)
75     Записывает в bFoundClassStats значение true
76     Операция — --Stats.Total
78     Если (Stats.Total == 0)
80       Вызывает ActorStats.RemoveAt(StatsIndex)
82     Выходит из ближайшего цикла или switch — break;
86 Возвращает bFoundClassStats
```

<a id="sym-1331114"></a>

## ULayer::GetActorStats

Source/Runtime/Engine/Private/Layers/Layer.cpp, строка 89 · function

```
const TArray<FLayerActorStats> & ULayer::GetActorStats() const
```

Границы Ctags · строки 89–92

```
91 Возвращает ActorStats
```

<a id="sym-1331115"></a>

## OnScreenPercentageChange

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 67 · function

```
void OnScreenPercentageChange(IConsoleVariable * Var)
```

AST · строки 67–92

```
69 Объявляет — float SP = Var->GetFloat();
71 Если (!GEngine || !GEngine->GameViewport)
73   Завершает вызов без значения
78 Объявляет — FDynamicResolutionStateInfos DynResInfo;
79 Вызывает GEngine->GetDynamicResolutionCurrentStateInfos(/* out */ DynResInfo)
81 Если (DynResInfo.Status == EDynamicResolutionStatus::Enabled)
83   Вызывает UE_LOGF(LogEngine, Display, "r.ScreenPercentage=%f is ignored because overriden by dynamic resolution settings (r.DynamicRes.OperationMode).", SP)
84   Завершает вызов без значения
86 Иначе
86   Если (DynResInfo.Status == EDynamicResolutionStatus::DebugForceEnabled)
88     Вызывает UE_LOGF(LogEngine, Display, "r.ScreenPercentage=%f is ignored because overriden by dynamic resolution settings (r.DynamicRes.TestScreenPercentage).", SP)
89     Завершает вызов без значения
```

<a id="sym-1331116"></a>

## InitScreenPercentage

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 96 · function

```
void InitScreenPercentage()
```

AST · строки 96–101

```
98 Ветка препроцессора — #if !UE_BUILD_SHIPPING
99   Вызывает CVarScreenPercentage.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnScreenPercentageChange))
```

<a id="sym-1331117"></a>

## GetRenderingPixelCount

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 103 · function

```
float GetRenderingPixelCount(float Rendering169Height)
```

AST · строки 103–106

```
105 Возвращает Rendering169Height * FMath::Abs(Rendering169Height) * (1920.0f / 1080.0f)
```

<a id="sym-1331118"></a>

## GetResolutionFraction

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 108 · function

```
float GetResolutionFraction(float ScreenPercentage)
```

AST · строки 108–111

```
110 Возвращает ScreenPercentage / 100.0f
```

<a id="sym-1331119"></a>

## FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 113 · function

```
FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver(const FSceneViewFamily & InViewFamily,float InGlobalResolutionFraction)
```

AST · строки 113–117

```
116 Инициализирует — : FLegacyScreenPercentageDriver(InViewFamily, InGlobalResolutionFraction, InGlobalResolutionFraction)
117 Пустое тело функции.
```

<a id="sym-1331120"></a>

## FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 119 · function

```
FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver(const FSceneViewFamily & InViewFamily,float InGlobalResolutionFraction,float InGlobalResolutionFractionUpperBound)
```

AST · строки 119–131

```
123 Инициализирует — : ViewFamily(InViewFamily) , GlobalResolutionFraction(InGlobalResolutionFraction) , GlobalResolutionFractionUpperBound(InGlobalResolutionFractionUpperBound)
127 Если (GlobalResolutionFraction != 1.0f)
129   Вызывает check(ViewFamily.EngineShowFlags.ScreenPercentage)
```

<a id="sym-1331121"></a>

## FLegacyScreenPercentageDriver::GetResolutionFractionsUpperBound

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 133 · function

```
DynamicRenderScaling::TMap<float> FLegacyScreenPercentageDriver::GetResolutionFractionsUpperBound() const
```

AST · строки 133–147

```
135 Объявляет — DynamicRenderScaling::TMap<float> UpperBounds;
136 Вызывает UpperBounds.SetAll(1.0f)
138 Если (ViewFamily.EngineShowFlags.ScreenPercentage)
140   Записывает в UpperBounds[GDynamicPrimaryResolutionFraction] значение FMath::Clamp( GlobalResolutionFractionUpperBound, ISceneViewFamilyScreenPercentage::kMinResolutionFraction, ISceneViewFamilyScreenPercentage::kMaxResolutionFraction)
146 Возвращает UpperBounds
```

<a id="sym-1331122"></a>

## FLegacyScreenPercentageDriver::GetResolutionFractions_RenderThread

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 149 · function

```
DynamicRenderScaling::TMap<float> FLegacyScreenPercentageDriver::GetResolutionFractions_RenderThread() const
```

AST · строки 149–165

```
151 Вызывает check(IsInParallelRenderingThread())
153 Объявляет — DynamicRenderScaling::TMap<float> ResolutionFractions;
154 Вызывает ResolutionFractions.SetAll(1.0f)
156 Если (ViewFamily.EngineShowFlags.ScreenPercentage)
158   Записывает в ResolutionFractions[GDynamicPrimaryResolutionFraction] значение FMath::Clamp( GlobalResolutionFraction, ISceneViewFamilyScreenPercentage::kMinResolutionFraction, ISceneViewFamilyScreenPercentage::kMaxResolutionFraction)
164 Возвращает ResolutionFractions
```

<a id="sym-1331123"></a>

## FLegacyScreenPercentageDriver::Fork_GameThread

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 167 · function

```
ISceneViewFamilyScreenPercentage * FLegacyScreenPercentageDriver::Fork_GameThread(const FSceneViewFamily & ForkedViewFamily) const
```

AST · строки 167–174

```
170 Вызывает check(IsInGameThread())
172 Возвращает new FLegacyScreenPercentageDriver( ForkedViewFamily, GlobalResolutionFraction, GlobalResolutionFractionUpperBound)
```

<a id="sym-1331124"></a>

## FLegacyScreenPercentageDriver::GetCVarResolutionFraction

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 177 · function

```
float FLegacyScreenPercentageDriver::GetCVarResolutionFraction()
```

AST · строки 177–189

```
179 Вызывает check(IsInGameThread())
180 Объявляет — static const auto ScreenPercentageCVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.ScreenPercentage"));
182 Объявляет — float GlobalFraction = GetResolutionFraction(CVarScreenPercentage.GetValueOnGameThread());
183 Если (GlobalFraction <= GetResolutionFraction(Scalability::MinResolutionScale))
185   Записывает в GlobalFraction значение 1.0f
188 Возвращает GlobalFraction
```

<a id="sym-1331125"></a>

## FStaticResolutionFractionHeuristic::FStaticResolutionFractionHeuristic

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 191 · function

```
FStaticResolutionFractionHeuristic::FStaticResolutionFractionHeuristic(const FEngineShowFlags & EngineShowFlags)
```

AST · строки 191–194

```
193 Записывает в Settings.bAllowDisplayBasedScreenPercentageMode значение (EngineShowFlags.StereoRendering == 0) && (EngineShowFlags.VREditing == 0)
```

<a id="sym-1331126"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 198 · function

```
bool FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings()
```

Границы Ctags · строки 198–212

```
200 Если (!GIsEditor)
202   Возвращает false
205 Объявляет — static auto CVarEditorViewportOverrideGameScreenPercentage = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.OverridePIEScreenPercentage"));
206 Если (!CVarEditorViewportOverrideGameScreenPercentage)
208   Возвращает false
211 Возвращает CVarEditorViewportOverrideGameScreenPercentage->GetInt() != 0
```

<a id="sym-1331127"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 215 · function

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings(EViewStatusForScreenPercentage ViewStatus)
```

Границы Ctags с фрагментами · строки 215–258

```
217 Объявляет — float GlobalResolutionFractionOverride = GetResolutionFraction(CVarScreenPercentage.GetValueOnGameThread());
218 Записывает в MinRenderingResolution значение CVarScreenPercentageMinResolution.GetValueOnGameThread()
219 Записывает в MaxRenderingResolution значение CVarScreenPercentageMaxResolution.GetValueOnGameThread()
221 Если (GlobalResolutionFractionOverride > 0.0)
223   Записывает в Mode значение EScreenPercentageMode::Manual
224   Записывает в GlobalResolutionFraction значение GlobalResolutionFractionOverride
225   Записывает в AutoPixelCountMultiplier значение CVarAutoPixelCountMultiplier.GetValueOnGameThread()
227 Ветка препроцессора — #if WITH_EDITOR
228   Вложенное определение — else if (FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings())
233 Операция — else { GlobalResolutionFraction = GetResolutionFraction(FMath::Max(CVarScreenPercentageDefault.GetValueOnGameThread(), Scalability::MinResolutionScale))
237 Если (ViewStatus == EViewStatusForScreenPercentage::PathTracer)
239   Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarScreenPercentageDefaultPathTracerMode.GetValueOnGameThread(), 0, 2))
241 Иначе
241   Если (ViewStatus == EViewStatusForScreenPercentage::VR)
243     Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarScreenPercentageDefaultVRMode.GetValueOnGameThread(), 0, 2))
245   Иначе
245     Если (ViewStatus == EViewStatusForScreenPercentage::Mobile)
247       Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarScreenPercentageDefaultMobileMode.GetValueOnGameThread(), 0, 2))
249     Иначе
249       Если (ViewStatus == EViewStatusForScreenPercentage::Desktop)
251         Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarScreenPercentageDefaultDesktopMode.GetValueOnGameThread(), 0, 2))
253       Иначе
255         Вызывает unimplemented()
```

<a id="sym-1331128"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 260 · function

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings()
```

Границы Ctags · строки 260–273

```
262 Записывает в Mode значение EScreenPercentageMode::Manual
263 Записывает в GlobalResolutionFraction значение GetResolutionFraction(CVarScreenPercentage.GetValueOnGameThread())
264 Записывает в MinRenderingResolution значение CVarScreenPercentageMinResolution.GetValueOnGameThread()
265 Записывает в MaxRenderingResolution значение CVarScreenPercentageMaxResolution.GetValueOnGameThread()
266 Записывает в AutoPixelCountMultiplier значение CVarAutoPixelCountMultiplier.GetValueOnGameThread()
268 Если (GlobalResolutionFraction <= 0.0)
270   Записывает в GlobalResolutionFraction значение 1.0f
271   Записывает в Mode значение EScreenPercentageMode::Manual
```

<a id="sym-1331129"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 275 · function

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings(EViewStatusForScreenPercentage ViewStatus)
```

Границы Ctags · строки 275–314

```
278 Объявляет — static auto CVarEditorViewportDefaultScreenPercentageRealTimeMode = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.ScreenPercentageMode.RealTime"));
279 Объявляет — static auto CVarEditorViewportDefaultScreenPercentageMobileMode = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.ScreenPercentageMode.Mobile"));
280 Объявляет — static auto CVarEditorViewportDefaultScreenPercentageVRMode = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.ScreenPercentageMode.VR"));
281 Объявляет — static auto CVarEditorViewportDefaultScreenPercentagePathTracerMode = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.ScreenPercentageMode.PathTracer"));
282 Объявляет — static auto CVarEditorViewportDefaultScreenPercentageMode = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.ScreenPercentageMode.NonRealTime"));
283 Объявляет — static auto CVarEditorViewportDefaultScreenPercentage = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.ScreenPercentage"));
284 Объявляет — static auto CVarEditorViewportDefaultMinRenderingResolution = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.MinRenderingResolution"));
285 Объявляет — static auto CVarEditorViewportDefaultMaxRenderingResolution = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.MaxRenderingResolution"));
287 Если (ViewStatus == EViewStatusForScreenPercentage::PathTracer)
289   Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarEditorViewportDefaultScreenPercentagePathTracerMode->GetInt(), 0, 2))
291 Иначе
291   Если (ViewStatus == EViewStatusForScreenPercentage::VR)
293     Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarEditorViewportDefaultScreenPercentageVRMode->GetInt(), 0, 2))
295   Иначе
295     Если (ViewStatus == EViewStatusForScreenPercentage::Mobile)
297       Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarEditorViewportDefaultScreenPercentageMobileMode->GetInt(), 0, 2))
299     Иначе
299       Если (ViewStatus == EViewStatusForScreenPercentage::Desktop)
301         Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarEditorViewportDefaultScreenPercentageRealTimeMode->GetInt(), 0, 2))
303       Иначе
303         Если (ViewStatus == EViewStatusForScreenPercentage::NonRealtime)
305           Записывает в Mode значение EScreenPercentageMode(FMath::Clamp(CVarEditorViewportDefaultScreenPercentageMode->GetInt(), 0, 2))
307         Иначе
309           Вызывает unimplemented()
311 Записывает в GlobalResolutionFraction значение GetResolutionFraction(CVarEditorViewportDefaultScreenPercentage->GetInt())
312 Записывает в MinRenderingResolution значение CVarEditorViewportDefaultMinRenderingResolution->GetInt()
313 Записывает в MaxRenderingResolution значение CVarEditorViewportDefaultMaxRenderingResolution->GetInt()
```

<a id="sym-1331130"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 321 · function

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings(bool bIsRealTime,bool bIsPathTraced)
```

Границы Ctags · строки 321–335

```
323 Если (bIsPathTraced)
325   Вызывает PullEditorRenderingSettings(EViewStatusForScreenPercentage::PathTracer)
327 Иначе
327   Если (bIsRealTime)
329     Вызывает PullEditorRenderingSettings(EViewStatusForScreenPercentage::Desktop)
331   Иначе
333     Вызывает PullEditorRenderingSettings(EViewStatusForScreenPercentage::NonRealtime)
```

<a id="sym-1331131"></a>

## FStaticResolutionFractionHeuristic::PullViewFamilyRenderingSettings

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 337 · function

```
void FStaticResolutionFractionHeuristic::PullViewFamilyRenderingSettings(const FSceneViewFamily & ViewFamily)
```

AST · строки 337–351

```
339 Вызывает check(ViewFamily.Views.Num() > 0)
341 Записывает в SecondaryViewFraction значение ViewFamily.SecondaryViewFraction
343 Записывает в TotalDisplayedPixelCount значение 0
344 Перебор — for (const FSceneView* View : ViewFamily.Views)
347   Объявляет — int32 DisplayPixelCount = View->CameraConstrainedViewRect.Area();
349   Обновляет TotalDisplayedPixelCount операцией += с DisplayPixelCount
```

<a id="sym-1331132"></a>

## FStaticResolutionFractionHeuristic::ResolveResolutionFraction

Source/Runtime/Engine/Private/LegacyScreenPercentageDriver.cpp, строка 353 · function

```
float FStaticResolutionFractionHeuristic::ResolveResolutionFraction() const
```

AST · строки 353–447

```
356 Объявляет — float LocalTotalDisplayedPixelCount = FMath::Max(TotalDisplayedPixelCount, 1) * SecondaryViewFraction * SecondaryViewFraction;
358 Объявляет — float GlobalResolutionFraction = 1.0f;
360 Объявляет — const EScreenPercentageMode EffectiveScreenPercentageMode = Settings.bAllowDisplayBasedScreenPercentageMode ? Settings.Mode : EScreenPercentageMode::Manual;
362 Если (EffectiveScreenPercentageMode == EScreenPercentageMode::BasedOnDisplayResolution)
364   Объявляет — static bool bInitPixelCount = false;
365   Объявляет — static float AutoMinDisplayResolution;
366   Объявляет — static float AutoMinRenderingResolution;
367   Объявляет — static float AutoMidDisplayResolution;
368   Объявляет — static float AutoMidRenderingResolution;
369   Объявляет — static float AutoMaxDisplayResolution;
370   Объявляет — static float AutoMaxRenderingResolution;
372   Если (!bInitPixelCount)
374     Объявляет — bool bSuccess = true;
375     Записывает в bSuccess значение bSuccess && GConfig->GetFloat(TEXT("Rendering.AutoScreenPercentage"), TEXT("MinDisplayResolution"), AutoMinDisplayResolution, GEngineIni)
376     Записывает в bSuccess значение bSuccess && GConfig->GetFloat(TEXT("Rendering.AutoScreenPercentage"), TEXT("MidDisplayResolution"), AutoMidDisplayResolution, GEngineIni)
377     Записывает в bSuccess значение bSuccess && GConfig->GetFloat(TEXT("Rendering.AutoScreenPercentage"), TEXT("MaxDisplayResolution"), AutoMaxDisplayResolution, GEngineIni)
378     Записывает в bSuccess значение bSuccess && GConfig->GetFloat(TEXT("Rendering.AutoScreenPercentage"), TEXT("MinRenderingResolution"), AutoMinRenderingResolution, GEngineIni)
379     Записывает в bSuccess значение bSuccess && GConfig->GetFloat(TEXT("Rendering.AutoScreenPercentage"), TEXT("MidRenderingResolution"), AutoMidRenderingResolution, GEngineIni)
380     Записывает в bSuccess значение bSuccess && GConfig->GetFloat(TEXT("Rendering.AutoScreenPercentage"), TEXT("MaxRenderingResolution"), AutoMaxRenderingResolution, GEngineIni)
381     Если (!bSuccess)
383       Вызывает UE_LOGF(LogEngine, Fatal, "Failed to load Rendering.AutoScreenPercentage ini section.")
385     Записывает в bInitPixelCount значение true
388   Объявляет — float LerpedRenderingPixelCount = 0.0f;
389   Если (LocalTotalDisplayedPixelCount < GetRenderingPixelCount(AutoMinDisplayResolution))
391     Записывает в LerpedRenderingPixelCount значение LocalTotalDisplayedPixelCount * GetRenderingPixelCount(AutoMinRenderingResolution) / GetRenderingPixelCount(AutoMinDisplayResolution)
393   Иначе
393     Если (LocalTotalDisplayedPixelCount > GetRenderingPixelCount(AutoMaxDisplayResolution))
395       Записывает в LerpedRenderingPixelCount значение LocalTotalDisplayedPixelCount * GetRenderingPixelCount(AutoMaxRenderingResolution) / GetRenderingPixelCount(AutoMaxDisplayResolution)
397     Иначе
399       Объявляет — float MinDisplayPixelCount = GetRenderingPixelCount(AutoMinDisplayResolution);
400       Объявляет — float MaxDisplayPixelCount = GetRenderingPixelCount(AutoMidDisplayResolution);
401       Объявляет — float MinRenderingPixelCount = GetRenderingPixelCount(AutoMinRenderingResolution);
402       Объявляет — float MaxRenderingPixelCount = GetRenderingPixelCount(AutoMidRenderingResolution);
403       Если (LocalTotalDisplayedPixelCount > MaxDisplayPixelCount)
405         Записывает в MinDisplayPixelCount значение GetRenderingPixelCount(AutoMidDisplayResolution)
406         Записывает в MaxDisplayPixelCount значение GetRenderingPixelCount(AutoMaxDisplayResolution)
407         Записывает в MinRenderingPixelCount значение GetRenderingPixelCount(AutoMidRenderingResolution)
408         Записывает в MaxRenderingPixelCount значение GetRenderingPixelCount(AutoMaxRenderingResolution)
411       Объявляет — float ReslutionFractionLerp = FMath::Clamp((LocalTotalDisplayedPixelCount - MinDisplayPixelCount) / (MaxDisplayPixelCount - MinDisplayPixelCount), 0.0f, 1.0f);
412       Записывает в LerpedRenderingPixelCount значение FMath::Lerp(MinRenderingPixelCount, MaxRenderingPixelCount, ReslutionFractionLerp)
415   Записывает в GlobalResolutionFraction значение FMath::Sqrt(Settings.AutoPixelCountMultiplier * LerpedRenderingPixelCount / LocalTotalDisplayedPixelCount)
417 Иначе
417   Если (EffectiveScreenPercentageMode == EScreenPercentageMode::BasedOnDPIScale)
419     Записывает в GlobalResolutionFraction значение 1.0f / DPIScale
421   Иначе
423     Вызывает ensure(EffectiveScreenPercentageMode == EScreenPercentageMode::Manual)
424     Записывает в GlobalResolutionFraction значение Settings.GlobalResolutionFraction
428 Объявляет — const float MaxRenderingPixelCount = GetRenderingPixelCount(Settings.MaxRenderingResolution);
429 Если (MaxRenderingPixelCount > 0.0f)
432   Объявляет — float MaxGlobalResolutionFraction = FMath::Sqrt(float(MaxRenderingPixelCount) / float(LocalTotalDisplayedPixelCount));
434   Записывает в GlobalResolutionFraction значение FMath::Min(GlobalResolutionFraction, MaxGlobalResolutionFraction)
438 Объявляет — const float MinRenderingPixelCount = GetRenderingPixelCount(Settings.MinRenderingResolution);
439 Если (MinRenderingPixelCount > 0.0f)
441   Объявляет — float MinGlobalResolutionFraction = FMath::Min(FMath::Sqrt(float(MinRenderingPixelCount) / float(LocalTotalDisplayedPixelCount)), 1.0f);
443   Записывает в GlobalResolutionFraction значение FMath::Max(GlobalResolutionFraction, MinGlobalResolutionFraction)
446 Возвращает GlobalResolutionFraction
```

<a id="sym-1331133"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Level.cpp, строка 93 · prototype

```
DEFINE_LOG_CATEGORY(LogLevel)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1331134"></a>

## FLevelActorFoldersHelper::SetUseActorFolders

Source/Runtime/Engine/Private/Level.cpp, строка 156 · function

```
void FLevelActorFoldersHelper::SetUseActorFolders(ULevel * InLevel,bool bInEnabled)
```

Передаёт управление InLevel->SetUseActorFoldersInternal с аргументами bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает InLevel->SetUseActorFoldersInternal(bInEnabled)
```

<a id="sym-1331135"></a>

## FLevelActorFoldersHelper::AddActorFolder

Source/Runtime/Engine/Private/Level.cpp, строка 161 · function

```
void FLevelActorFoldersHelper::AddActorFolder(ULevel * InLevel,UActorFolder * InActorFolder,bool bInShouldDirtyLevel,bool bInShouldBroadcast)
```

AST · строки 161–171

```
163 Вызывает InLevel->Modify(bInShouldDirtyLevel)
164 Вызывает check(InActorFolder->GetGuid().IsValid())
165 Вызывает InLevel->AddActorFolder(InActorFolder)
167 Если (bInShouldBroadcast)
169   Вызывает GEngine->BroadcastActorFolderAdded(InActorFolder)
```

<a id="sym-1331136"></a>

## FLevelActorFoldersHelper::RenameFolder

Source/Runtime/Engine/Private/Level.cpp, строка 173 · function

```
void FLevelActorFoldersHelper::RenameFolder(ULevel * InLevel,const FFolder & InOldFolder,const FFolder & InNewFolder)
```

AST · строки 173–194

```
175 Вызывает check(InLevel)
177 Если (FActorFolders::Get().IsInitializedForWorld(*InLevel->GetWorld()))
179   Вызывает FActorFolders::Get().RenameFolderInWorld(*InLevel->GetWorld(), InOldFolder, InNewFolder)
181 Иначе
183   Объявляет — UActorFolder* ActorFolder = InOldFolder.GetActorFolder();
184   Вызывает check(::IsValid(ActorFolder))
185   Объявляет — UActorFolder* FoundFolder = InNewFolder.GetActorFolder();
186   Вызывает check(!::IsValid(FoundFolder) || !FoundFolder->GetPath().IsEqual(InNewFolder.GetPath(), ENameCase::CaseSensitive))
188   Объявляет — UActorFolder* ParentActorFolder = InNewFolder.GetParent().GetActorFolder();
189   Вызывает ActorFolder->SetParent(ParentActorFolder)
190   Объявляет — const FString FolderLabel = InNewFolder.GetLeafName().ToString();
191   Вызывает ActorFolder->SetLabel(FolderLabel)
192   Вызывает check(ActorFolder->GetPath().IsEqual(InNewFolder.GetPath(), ENameCase::CaseSensitive))
```

<a id="sym-1331137"></a>

## FLevelActorFoldersHelper::DeleteFolder

Source/Runtime/Engine/Private/Level.cpp, строка 198 · function

```
void FLevelActorFoldersHelper::DeleteFolder(ULevel * InLevel,const FFolder & InFolder)
```

AST · строки 198–215

```
200 Объявляет — TGuardValue<bool> GuardValue(GAllowCleanupActorFolders, false);
201 Вызывает check(InLevel)
203 Если (FActorFolders::Get().IsInitializedForWorld(*InLevel->GetWorld()))
205   Вызывает FActorFolders::Get().DeleteFolder(*InLevel->GetWorld(), InFolder)
207 Иначе
209   Объявляет — UActorFolder* ActorFolder = InFolder.GetActorFolder();
210   Если (::IsValid(ActorFolder))
212     Вызывает ActorFolder->MarkAsDeleted()
```

<a id="sym-1331138"></a>

## FActorFolderSet::Add

Source/Runtime/Engine/Private/Level.cpp, строка 226 · function

```
void FActorFolderSet::Add(UActorFolder * InActorFolder)
```

AST · строки 226–246

```
228 Вызывает check(InActorFolder)
230 Ветка препроцессора — #if WITH_EDITOR
231   Если (!IsEmpty() && !GIsFixingActorFolders)
233     Объявляет — const FName AddedFolderPath = InActorFolder->GetPath();
234     Перебор — for (const TObjectPtr<UActorFolder>& Folder : ActorFolders)
236       Если (AddedFolderPath.IsEqual(Folder->GetPath(), ENameCase::IgnoreCase))
238         Вызывает UE_LOGF(LogLevel, Error, "Adding duplicate actor folder %ls with path %ls.", *InActorFolder->GetName(), *AddedFolderPath.ToString())
239         Выходит из ближайшего цикла или switch — break;
245 Вызывает ActorFolders.Add(InActorFolder)
```

<a id="sym-1331139"></a>

## FPendingAutoReceiveInputActor::FPendingAutoReceiveInputActor

Source/Runtime/Engine/Private/Level.cpp, строка 252 · function

```
FPendingAutoReceiveInputActor::FPendingAutoReceiveInputActor(AActor * InActor,const int32 InPlayerIndex)
```

AST · строки 252–256

```
253 Инициализирует — : Actor(InActor) , PlayerIndex(InPlayerIndex)
255 Пустое тело функции.
```

<a id="sym-1331140"></a>

## FPendingAutoReceiveInputActor::~FPendingAutoReceiveInputActor

Source/Runtime/Engine/Private/Level.cpp, строка 258 · prototype

```
FPendingAutoReceiveInputActor::~FPendingAutoReceiveInputActor()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1331141"></a>

## FPrecomputedVisibilityHandler::UpdateVisibilityStats

Source/Runtime/Engine/Private/Level.cpp, строка 270 · function

```
void FPrecomputedVisibilityHandler::UpdateVisibilityStats(bool bAllocating) const
```

AST · строки 270–298

```
272 Если (bAllocating)
274   Вызывает INC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets.GetAllocatedSize())
275   Цикл — for (int32 BucketIndex = 0; BucketIndex < PrecomputedVisibilityCellBuckets.Num(); BucketIndex++)
277     Вызывает INC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets[BucketIndex].Cells.GetAllocatedSize())
278     Вызывает INC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets[BucketIndex].CellDataChunks.GetAllocatedSize())
279     Цикл — for (int32 ChunkIndex = 0; ChunkIndex < PrecomputedVisibilityCellBuckets[BucketIndex].CellDataChunks.Num(); ChunkIndex++)
281       Вызывает INC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets[BucketIndex].CellDataChunks[ChunkIndex].Data.GetAllocatedSize())
285 Иначе
287   Вызывает DEC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets.GetAllocatedSize())
288   Цикл — for (int32 BucketIndex = 0; BucketIndex < PrecomputedVisibilityCellBuckets.Num(); BucketIndex++)
290     Вызывает DEC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets[BucketIndex].Cells.GetAllocatedSize())
291     Вызывает DEC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets[BucketIndex].CellDataChunks.GetAllocatedSize())
292     Цикл — for (int32 ChunkIndex = 0; ChunkIndex < PrecomputedVisibilityCellBuckets[BucketIndex].CellDataChunks.Num(); ChunkIndex++)
294       Вызывает DEC_DWORD_STAT_BY(STAT_PrecomputedVisibilityMemory, PrecomputedVisibilityCellBuckets[BucketIndex].CellDataChunks[ChunkIndex].Data.GetAllocatedSize())
```

<a id="sym-1331142"></a>

## FPrecomputedVisibilityHandler::UpdateScene

Source/Runtime/Engine/Private/Level.cpp, строка 301 · function

```
void FPrecomputedVisibilityHandler::UpdateScene(FSceneInterface * Scene) const
```

AST · строки 301–307

```
303 Если (Scene && PrecomputedVisibilityCellBuckets.Num() > 0)
305   Вызывает Scene->SetPrecomputedVisibility(this)
```

<a id="sym-1331143"></a>

## FPrecomputedVisibilityHandler::Invalidate

Source/Runtime/Engine/Private/Level.cpp, строка 310 · function

```
void FPrecomputedVisibilityHandler::Invalidate(FSceneInterface * Scene)
```

AST · строки 310–325

```
312 Вызывает Scene->SetPrecomputedVisibility(NULL)
314 Вызывает FlushRenderingCommands()
315 Вызывает UpdateVisibilityStats(false)
316 Записывает в PrecomputedVisibilityCellBucketOriginXY значение FVector2D(0,0)
317 Записывает в PrecomputedVisibilityCellSizeXY значение 0
318 Записывает в PrecomputedVisibilityCellSizeZ значение 0
319 Записывает в PrecomputedVisibilityCellBucketSizeXY значение 0
320 Записывает в PrecomputedVisibilityNumCellBuckets значение 0
321 Вызывает PrecomputedVisibilityCellBuckets.Empty()
323 Записывает в Id значение NextId
324 Операция — NextId++
```

<a id="sym-1331144"></a>

## FPrecomputedVisibilityHandler::ApplyWorldOffset

Source/Runtime/Engine/Private/Level.cpp, строка 327 · function

```
void FPrecomputedVisibilityHandler::ApplyWorldOffset(const FVector & InOffset)
```

AST · строки 327–337

```
329 Обновляет PrecomputedVisibilityCellBucketOriginXY операцией -= с FVector2D(InOffset.X, InOffset.Y)
330 Перебор — for (FPrecomputedVisibilityBucket& Bucket : PrecomputedVisibilityCellBuckets)
332   Перебор — for (FPrecomputedVisibilityCell& Cell : Bucket.Cells)
334     Обновляет Cell.Min операцией += с InOffset
```

<a id="sym-1331145"></a>

## operator <<

Source/Runtime/Engine/Private/Level.cpp, строка 339 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedVisibilityHandler & D)
```

Границы Ctags · строки 339–352

```
341 Операция — Ar << D.PrecomputedVisibilityCellBucketOriginXY
342 Операция — Ar << D.PrecomputedVisibilityCellSizeXY
343 Операция — Ar << D.PrecomputedVisibilityCellSizeZ
344 Операция — Ar << D.PrecomputedVisibilityCellBucketSizeXY
345 Операция — Ar << D.PrecomputedVisibilityNumCellBuckets
346 Операция — Ar << D.PrecomputedVisibilityCellBuckets
347 Если (Ar.IsLoading())
349   Вызывает D.UpdateVisibilityStats(true)
351 Возвращает Ar
```

<a id="sym-1331146"></a>

## FPrecomputedVolumeDistanceField::UpdateScene

Source/Runtime/Engine/Private/Level.cpp, строка 356 · function

```
void FPrecomputedVolumeDistanceField::UpdateScene(FSceneInterface * Scene) const
```

AST · строки 356–362

```
358 Если (Scene && Data.Num() > 0)
360   Вызывает Scene->SetPrecomputedVolumeDistanceField(this)
```

<a id="sym-1331147"></a>

## FPrecomputedVolumeDistanceField::Invalidate

Source/Runtime/Engine/Private/Level.cpp, строка 365 · function

```
void FPrecomputedVolumeDistanceField::Invalidate(FSceneInterface * Scene)
```

AST · строки 365–374

```
367 Если (Scene && Data.Num() > 0)
369   Вызывает Scene->SetPrecomputedVolumeDistanceField(NULL)
371   Вызывает FlushRenderingCommands()
372   Вызывает Data.Empty()
```

<a id="sym-1331148"></a>

## operator <<

Source/Runtime/Engine/Private/Level.cpp, строка 376 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedVolumeDistanceField & D)
```

Границы Ctags · строки 376–386

```
378 Операция — Ar << D.VolumeMaxDistance
379 Операция — Ar << D.VolumeBox
380 Операция — Ar << D.VolumeSizeX
381 Операция — Ar << D.VolumeSizeY
382 Операция — Ar << D.VolumeSizeZ
383 Операция — Ar << D.Data
385 Возвращает Ar
```

<a id="sym-1331149"></a>

## FLevelSimplificationDetails::FLevelSimplificationDetails

Source/Runtime/Engine/Private/Level.cpp, строка 388 · function

```
FLevelSimplificationDetails::FLevelSimplificationDetails()
```

AST · строки 388–396

```
389 Инициализирует — : bCreatePackagePerAsset(true) , DetailsPercentage(70.0f) , bOverrideLandscapeExportLOD(false) , LandscapeExportLOD(7) , bBakeFoliageToLandscape(false) , bBakeGrassToLandscape(false)
395 Пустое тело функции.
```

<a id="sym-1331150"></a>

## FLevelSimplificationDetails::operator ==

Source/Runtime/Engine/Private/Level.cpp, строка 398 · function

```
bool FLevelSimplificationDetails::operator ==(const FLevelSimplificationDetails & Other) const
```

AST · строки 398–408

```
400 Возвращает bCreatePackagePerAsset == Other.bCreatePackagePerAsset && DetailsPercentage == Other.DetailsPercentage && StaticMeshMaterialSettings == Other.StaticMeshMaterialSettings && bOverrideLandscapeExportLOD == Other.bOverrideLandscapeExportLOD && LandscapeExportLOD == Other.LandscapeExportLOD && LandscapeMaterialSettings == Other.LandscapeMaterialSettings && bBakeFoliageToLandscape == Other.bBakeFoliageToLandscape && bBakeGrassToLandscape == Other.bBakeGrassToLandscape
```

<a id="sym-1331151"></a>

## IsActorFolderObjectsFeatureAvailable

Source/Runtime/Engine/Private/Level.cpp, строка 410 · function

```
bool IsActorFolderObjectsFeatureAvailable()
```

AST · строки 410–417

```
412 Ветка препроцессора — #if WITH_EDITOR
413   Возвращает !IsRunningCookCommandlet() && !IsRunningGame() && GIsEditor
414   Ветка препроцессора — #else
415     Возвращает false
```

<a id="sym-1331152"></a>

## ULevel::ULevel

Source/Runtime/Engine/Private/Level.cpp, строка 427 · function

```
ULevel::ULevel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 427–461

```
428 Инициализирует — : UObject( ObjectInitializer ) , Actors() , OwningWorld(nullptr) , TickTaskLevel(nullptr) , PrecomputedLightVolume(new FPrecomputedLightVolume()) , PrecomputedVolumetricLightmap(new FPrecomputedVolumetricLightmap()) , RouteActorInitializationState(ERouteActorInitializationState::Preinitialize) , RouteActorInitializationIndex(0) , RouteActorEndPlayForRemoveFromWorldIndex(0)
438 Ветка препроцессора — #if WITH_EDITORONLY_DATA
439   Записывает в LevelColor значение FLinearColor::White
440   Записывает в bUseExternalActors значение false
441   Записывает в bContainsStableActorGUIDs значение true
442   Записывает в PlayFromHereActor значение nullptr
443   Записывает в ActorPackagingScheme значение EActorPackagingScheme::Reduced
444   Записывает в bPromptWhenAddingToLevelBeforeCheckout значение true
445   Записывает в bPromptWhenAddingToLevelOutsideBounds значение true
446   Записывает в bUseActorFolders значение false
447   Записывает в bFixupActorFoldersAtLoad значение IsActorFolderObjectsFeatureAvailable()
448   Записывает в bForcePackageTrashingAtCleanup значение false
449   Записывает в bForceCantReuseUnloadedButStillAround значение false
451 Записывает в bActorClusterCreated значение false
452 Записывает в bGarbageCollectionClusteringEnabled значение true
453 Записывает в bIsPartitioned значение false
454 Записывает в bStaticComponentsRegisteredInStreamingManager значение false
455 Записывает в bIncrementalUnregisterComponentsCompleted значение false
456 Записывает в IncrementalComponentState значение EIncrementalComponentState::Init
457 Записывает в IncrementalUnregisterComponentState значение EIncrementalUnregisterComponentState::Init
458 Записывает в CurrentActorIndexForIncrementalUpdate значение 0
459 Записывает в CurrentActorIndexForUnregisterComponents значение 0
460 Записывает в bIsMapBuildDataOwner значение true
```

<a id="sym-1331153"></a>

## ULevel::Initialize

Source/Runtime/Engine/Private/Level.cpp, строка 463 · function

```
void ULevel::Initialize(const FURL & InURL)
```

Выполняет присваивание URL из InURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–466

```
465 Записывает в URL значение InURL
```

<a id="sym-1331154"></a>

## ULevel::~ULevel

Source/Runtime/Engine/Private/Level.cpp, строка 468 · function

```
ULevel::~ULevel()
```

AST · строки 468–475

```
470 Если (TickTaskLevel)
472   Вызывает FTickTaskManagerInterface::Get().FreeTickTaskLevel(TickTaskLevel)
473   Записывает в TickTaskLevel значение nullptr
```

<a id="sym-1331155"></a>

## ULevel::AddReferencedObjects

Source/Runtime/Engine/Private/Level.cpp, строка 477 · function

```
void ULevel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 477–506

```
479 Объявляет — ULevel* This = CastChecked<ULevel>(InThis);
482 Если (GActorClusteringFixStalePointers)
484   Если (This->bActorClusterCreated)
486     Вызывает Collector.AddStableReferenceArray(&This->ActorsForGC)
488   Иначе
490     Вызывает Collector.AddStableReferenceArray(&This->Actors)
493 Иначе
495   Если (FPlatformProperties::RequiresCookedData() && GActorClusteringEnabled && This->bGarbageCollectionClusteringEnabled && This->bActorClusterCreated)
497     Вызывает Collector.AddStableReferenceArray(&This->ActorsForGC)
499   Иначе
501     Вызывает Collector.AddStableReferenceArray(&This->Actors)
505 Вызывает Super::AddReferencedObjects( This, Collector )
```

<a id="sym-1331156"></a>

## ULevel::PreRenameFromRoot

Source/Runtime/Engine/Private/Level.cpp, строка 509 · function

```
void ULevel::PreRenameFromRoot(const FWorldRenameFromRootContext & RenameContext)
```

AST · строки 509–518

```
511 Перебор — for (AActor* Actor : Actors)
513   Если (Actor)
515     Вызывает Actor->PreRenameFromRoot(RenameContext)
```

<a id="sym-1331157"></a>

## ULevel::PostRenameFromRoot

Source/Runtime/Engine/Private/Level.cpp, строка 520 · function

```
void ULevel::PostRenameFromRoot(const FWorldRenameFromRootContext & RenameContext)
```

AST · строки 520–529

```
522 Перебор — for (AActor* Actor : Actors)
524   Если (Actor)
526     Вызывает Actor->PostRenameFromRoot(RenameContext)
```

<a id="sym-1331158"></a>

## ULevel::PreSaveFromRoot

Source/Runtime/Engine/Private/Level.cpp, строка 532 · function

```
void ULevel::PreSaveFromRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

AST · строки 532–548

```
534 Перебор — for (AActor* Actor : Actors)
536   Если (Actor)
538     Вызывает Actor->PreSaveFromRoot(ObjectSaveContext)
543 Если (!bAreComponentsCurrentlyRegistered)
545   Вызывает UpdateLevelComponents(true)
546   Вызывает ObjectSaveContext.SetCleanupRequired(true)
```

<a id="sym-1331159"></a>

## ULevel::PostSaveFromRoot

Source/Runtime/Engine/Private/Level.cpp, строка 550 · function

```
void ULevel::PostSaveFromRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 550–564

```
552 Если ( ObjectSaveContext.IsCleanupRequired() )
554   Вызывает ClearLevelComponents()
557 Перебор — for (AActor* Actor : Actors)
559   Если (Actor)
561     Вызывает Actor->PostSaveFromRoot(ObjectSaveContext)
```

<a id="sym-1331160"></a>

## ULevel::TryAddActorToList

Source/Runtime/Engine/Private/Level.cpp, строка 566 · function

```
bool ULevel::TryAddActorToList(AActor * InActor,bool bAddUnique)
```

AST · строки 566–593

```
568 Объявляет — bool bResult = true;
569 Если (bAddUnique)
571   Объявляет — const int32 OriginalLen = Actors.Num();
572   Вызывает Actors.AddUnique(InActor)
573   Записывает в bResult значение (Actors.Num() != OriginalLen)
575 Иначе
577   Вызывает Actors.Add(InActor)
580 Если (!GActorClusteringFixStalePointers || bActorClusterCreated)
582   Если (bAddUnique)
584     Вызывает ActorsForGC.AddUnique(InActor)
586   Иначе
588     Вызывает ActorsForGC.Add(InActor)
592 Возвращает bResult
```

<a id="sym-1331161"></a>

## ULevel::CleanupLevel

Source/Runtime/Engine/Private/Level.cpp, строка 595 · function

```
void ULevel::CleanupLevel(bool bCleanupResources,bool bUnloadFromEditor)
```

AST · строки 595–649

```
597 Вызывает OnCleanupLevel.Broadcast()
599 Объявляет — bool bTrashPackage = !ULevelStreaming::ShouldReuseUnloadedButStillAroundLevels(this);
600 Ветка препроцессора — #if WITH_EDITOR
601   Если (bForcePackageTrashingAtCleanup)
603     Записывает в bTrashPackage значение true
607 Объявляет — TSet<UPackage*> ProcessedPackages;
608 Объявляет — auto ProcessPackage = [&ProcessedPackages, bTrashPackage](UPackage* InPackage, bool bInClearStandaloneFlag = false) { bool bWasAlreadyInSet; ProcessedPackages.Add(InPackage, &bWasAlreadyInSet); if (!bWasAlreadyInSet) { #if WITH_EDITOR if (bInClearStandaloneFlag || bTrashPackage) { // Clear RF_Standalone flag on objects in package ForEachObjectWithPackage(InPackage, [](UObject* Object) { Object->ClearFlags(RF_Standalone); return true; }, EGetObjectsFlags::None); } #endif if (bTrashPackage && (InPackage != GetTransientPackage())) { // Rename package to make sure it won't be reused TrashObject(InPackage); } } };
629 Объявляет — UPackage* LevelPackage = GetPackage();
630 Если (bTrashPackage)
632   Вызывает ProcessPackage(LevelPackage)
635 Ветка препроцессора — #if WITH_EDITOR
637   Вызывает check(!bUnloadFromEditor || bCleanupResources)
638   Если (bUnloadFromEditor || bTrashPackage)
640     Вызывает ForEachObjectWithOuter(this, [LevelPackage, ProcessPackage](UObject* InObject) { if (UPackage* ObjectPackage = InObject->GetPackage(); ObjectPackage && LevelPackage != ObjectPackage) { ProcessPackage(ObjectPackage, true); } }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-1331162"></a>

## ULevel::CleanupLevel::__anone57b52500102

Source/Runtime/Engine/Private/Level.cpp, строка 609 · function

```
ULevel::CleanupLevel::__anone57b52500102(UPackage* InPackage, bool bInClearStandaloneFlag = false)
```

Лямбда AST · строки 609–627

```
608 Захват лямбды — [&ProcessedPackages, bTrashPackage]
610 Объявляет — bool bWasAlreadyInSet;
611 Вызывает ProcessedPackages.Add(InPackage, &bWasAlreadyInSet)
612 Если (!bWasAlreadyInSet)
614   Ветка препроцессора — #if WITH_EDITOR
615     Если (bInClearStandaloneFlag || bTrashPackage)
618       Вызывает ForEachObjectWithPackage(InPackage, [](UObject* Object) { Object->ClearFlags(RF_Standalone); return true; }, EGetObjectsFlags::None)
621   Если (bTrashPackage && (InPackage != GetTransientPackage()))
624     Вызывает TrashObject(InPackage)
```

<a id="sym-1331163"></a>

## ULevel::CleanupLevel::__anone57b52500102::__anone57b52500202

Source/Runtime/Engine/Private/Level.cpp, строка 618 · function

```
ULevel::CleanupLevel::__anone57b52500102::__anone57b52500202(UObject* Object)
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — []
618 Вызывает Object->ClearFlags(RF_Standalone)
618 Возвращает true
```

<a id="sym-1331164"></a>

## ULevel::CleanupLevel::__anone57b52500302

Source/Runtime/Engine/Private/Level.cpp, строка 641 · function

```
ULevel::CleanupLevel::__anone57b52500302(UObject* InObject)
```

Лямбда AST · строки 641–646

```
640 Захват лямбды — [LevelPackage, ProcessPackage]
642 Если (UPackage* ObjectPackage = InObject->GetPackage(); ObjectPackage && LevelPackage != ObjectPackage)
644   Вызывает ProcessPackage(ObjectPackage, true)
```

<a id="sym-1331165"></a>

## ULevel::PostInitProperties

Source/Runtime/Engine/Private/Level.cpp, строка 651 · function

```
void ULevel::PostInitProperties()
```

AST · строки 651–668

```
653 Вызывает Super::PostInitProperties()
655 Ветка препроцессора — #if WITH_EDITOR
656   Объявляет — using namespace UE::Editor::DataStorage;
657   Если (ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
659     Вызывает Compatibility->AddCompatibleObject(this)
664 Если (!IsTemplate())
666   Записывает в LevelBuildDataId значение FGuid::NewGuid()
```

<a id="sym-1331166"></a>

## ULevel::Serialize

Source/Runtime/Engine/Private/Level.cpp, строка 670 · function

```
void ULevel::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 670–930

```
672 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULevel::Serialize"), STAT_Level_Serialize, STATGROUP_LoadTime)
674 Вызывает Super::Serialize( Ar )
676 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
677 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
678 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
679 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
680 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
682 Если (Ar.IsLoading())
684   Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::LevelTransArrayConvertedToTArray)
686     Объявляет — TTransArray<AActor*> OldActors(this);
687     Операция — Ar << OldActors
688     Вызывает Actors.Reserve(OldActors.Num())
689     Перебор — for (AActor* Actor : OldActors)
691       Вызывает Actors.Push(Actor)
694   Иначе
696     Операция — Ar << Actors
699   Ветка препроцессора — #if WITH_EDITORONLY_DATA
700     Записывает в bContainsStableActorGUIDs значение Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::ContainsStableActorGUIDs
703 Иначе
703   Если (Ar.IsPersistent() && (Ar.IsSaving() || Ar.IsObjectReferenceCollector()))
705     Объявляет — UPackage* LevelPackage = GetOutermost();
706     Объявляет — TArray<AActor*> EmbeddedActors;
707     Вызывает EmbeddedActors.Reserve(Actors.Num())
709     Вызывает Algo::CopyIf(Actors, EmbeddedActors, [&](AActor* Actor) { if (!Actor) { return false; } if (!ensureMsgf(Actor->GetLevel() == this, TEXT("Actor %s is in wrong level:") LINE_TERMINATOR TEXT("\tOwner Level=%s") LINE_TERMINATOR TEXT("\tActor Level=%s)"), *GetPathNameSafe(Actor), *GetPathNameSafe(this), *GetPathNameSafe(Actor->GetLevel()))) { return false; } if (Actor->HasAnyFlags(RF_Transient)) { #if WITH_EDITOR // When duplicating transient actors for PIE, allow if (!Actor->IsPackageExternal() && Actor->HasAnyFlags(RF_NonPIEDuplicateTransient) && (Ar.GetPortFlags() & PPF_DuplicateForPIE)) { return !bIsPartitioned; } #endif return false; } #if WITH_EDITOR if (IsUsingExternalActors() && Actor->IsPackageExternal()) { // Some actors needs to be referenced by the level (world settings, default brush, etc...) if (Actor->ShouldLevelKeepRefIfExternal()) { return true; } // Don't filter out external actors if duplicating the world to get the actors properly duplicated. else if (!(Ar.GetPortFlags() & PPF_Duplicate)) { return false; } // When the world is partitioned and duplicating for PIE, we only duplicate external actors that were explicitely marked (see IsForceExternalActorLevelReferenceForPIE). // All the other actors will be streamed by the runtime grids. else if (bIsPartitioned && (Ar.GetPortFlags() & PPF_DuplicateForPIE)) { return Actor->IsForceExternalActorLevelReferenceForPIE(); } } if ((Ar.GetPortFlags() & PPF_DuplicateForPIE) && !Actor->ShouldDuplicateInPIE()) { return false; } #endif return true; })
762     Операция — Ar << EmbeddedActors
764     Ветка препроцессора — #if WITH_EDITORONLY_DATA
765       Записывает в bContainsStableActorGUIDs значение true
768   Иначе
770     Операция — Ar << Actors
773 Операция — Ar << URL
775 Операция — Ar << Model
777 Операция — Ar << ModelComponents
779 Если (!Ar.IsFilterEditorOnly() || (Ar.UEVer() < VER_UE4_EDITORONLY_BLUEPRINTS) )
781   Ветка препроцессора — #if WITH_EDITORONLY_DATA
783     Если ( (Ar.GetPortFlags() & PPF_DuplicateForPIE ) == 0 )
785       Операция — Ar << LevelScriptBlueprint
787     Фрагмент с неоднозначным синтаксисом — else
790   Объявляет — UObject* DummyBP = NULL;
791   Операция — Ar << DummyBP
795 Если ( !Ar.IsTransacting() )
797   Операция — Ar << LevelScriptActor
801 Если ( Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::RemovedTextureStreamingLevelData )
804   Объявляет — TMap< UTexture2D*, TArray< FStreamableTextureInstance > > Dummy0;
805   Объявляет — TMap< UPrimitiveComponent*, TArray< FDynamicTextureInstance > > Dummy1;
806   Объявляет — bool Dummy2;
807   Операция — Ar << Dummy0
808   Операция — Ar << Dummy1
809   Операция — Ar << Dummy2
812   Если (Ar.IsLoading())
814     Объявляет — uint32 Size;
815     Операция — Ar << Size
816     Вызывает Ar.Seek(Ar.Tell() + Size)
818   Иначе
818     Если (Ar.IsSaving())
820       Объявляет — uint32 Len = 0;
821       Операция — Ar << Len
824   Если (Ar.UEVer() < VER_UE4_REMOVE_LEVELBODYSETUP)
826     Объявляет — UBodySetup* DummySetup;
827     Операция — Ar << DummySetup
830   Объявляет — TMap< UTexture2D*, bool > Dummy3;
831   Операция — Ar << Dummy3
834 Ветка препроцессора — #if WITH_EDITOR
835   Если ( IsUsingExternalActors() && Ar.IsLoading() )
837     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::FixForceExternalActorLevelReferenceDuplicates)
839       Объявляет — TSet<AActor*> DupActors;
840       Цикл — for (int ActorIndex = 0; ActorIndex < Actors.Num(); ++ActorIndex)
842         Если (AActor * Actor = Actors[ActorIndex])
844           Объявляет — bool bAlreadyInSet = false;
845           Вызывает DupActors.Add(Actor, &bAlreadyInSet)
847           Если (bAlreadyInSet)
849             Записывает в Actors[ActorIndex] значение nullptr
855     Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AddLevelActorPackagingScheme)
857       Записывает в ActorPackagingScheme значение EActorPackagingScheme::Original
863 Если ( !HasAnyFlags( RF_ClassDefaultObject ) && Ar.IsPersistent() )
865   Вызывает Ar.ThisContainsMap()
866   Вызывает GetOutermost()->ThisContainsMap()
870 Операция — Ar << NavListStart
871 Операция — Ar << NavListEnd
873 Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MapBuildDataSeparatePackage)
875   Объявляет — FPrecomputedLightVolumeData* LegacyData = new FPrecomputedLightVolumeData();
876   Операция — Ar << (*LegacyData)
878   Объявляет — FLevelLegacyMapBuildData LegacyLevelData;
879   Записывает в LegacyLevelData.Id значение LevelBuildDataId
880   Записывает в LegacyLevelData.Data значение LegacyData
881   Вызывает GLevelsWithLegacyBuildData.AddAnnotation(this, MoveTemp(LegacyLevelData))
884 Операция — Ar << PrecomputedVisibilityHandler
885 Операция — Ar << PrecomputedVolumeDistanceField
887 Если (Ar.UEVer() >= VER_UE4_WORLD_LEVEL_INFO && Ar.UEVer() < VER_UE4_WORLD_LEVEL_INFO_UPDATED)
890   Объявляет — FWorldTileInfo Info;
891   Операция — Ar << Info
894 Ветка препроцессора — #if WITH_EDITORONLY_DATA
895   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::AddLevelActorFolders)
897     Если (IsUsingActorFolders())
901       Если ((!IsUsingExternalObjects() || (Ar.GetPortFlags() & PPF_Duplicate)) && Ar.IsPersistent() && !Ar.IsCooking())
903         Операция — Ar << ActorFolders
908   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
910     Операция — Ar << PlayFromHereActor
911     Если (Ar.IsSaving())
913       Записывает в PlayFromHereActor значение nullptr
918 Если (Ar.IsLoading())
920   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
922     Записывает в bWasDuplicatedForPIE значение true
925   Если (bWasDuplicatedForPIE || (Ar.GetPortFlags() & PPF_Duplicate))
927     Записывает в bWasDuplicated значение true
```

<a id="sym-1331167"></a>

## ULevel::Serialize::__anone57b52500402

Source/Runtime/Engine/Private/Level.cpp, строка 710 · function

```
ULevel::Serialize::__anone57b52500402(AActor* Actor)
```

Лямбда AST с фрагментами · строки 710–760

```
709 Захват лямбды — [&]
711 Если (!Actor)
713   Возвращает false
716 Если (!ensureMsgf(Actor->GetLevel() == this, TEXT("Actor %s is in wrong level:") LINE_TERMINATOR TEXT("\tOwner Level=%s") LINE_TERMINATOR TEXT("\tActor Level=%s)"), *GetPathNameSafe(Actor), *GetPathNameSafe(this), *GetPathNameSafe(Actor->GetLevel())))
718   Возвращает false
721 Если (Actor->HasAnyFlags(RF_Transient))
723   Ветка препроцессора — #if WITH_EDITOR
725     Если (!Actor->IsPackageExternal() && Actor->HasAnyFlags(RF_NonPIEDuplicateTransient) && (Ar.GetPortFlags() & PPF_DuplicateForPIE))
727       Возвращает !bIsPartitioned
730   Возвращает false
733 Ветка препроцессора — #if WITH_EDITOR
734   Если (IsUsingExternalActors() && Actor->IsPackageExternal())
737     Если (Actor->ShouldLevelKeepRefIfExternal())
739       Возвращает true
742     Иначе
742       Если (!(Ar.GetPortFlags() & PPF_Duplicate))
744         Возвращает false
748       Иначе
748         Если (bIsPartitioned && (Ar.GetPortFlags() & PPF_DuplicateForPIE))
750           Возвращает Actor->IsForceExternalActorLevelReferenceForPIE()
754   Если ((Ar.GetPortFlags() & PPF_DuplicateForPIE) && !Actor->ShouldDuplicateInPIE())
756     Возвращает false
759 Возвращает true
```

<a id="sym-1331168"></a>

## ULevel::CreateReplicatedDestructionInfo

Source/Runtime/Engine/Private/Level.cpp, строка 932 · function

```
void ULevel::CreateReplicatedDestructionInfo(AActor * const Actor)
```

AST с фрагментами · строки 932–952

```
934 Если ((Actor == nullptr) || GIsReconstructingBlueprintInstances || UE::Net::ShouldIgnoreStaticActorDestruction())
936   Завершает вызов без значения
940 Объявляет — const bool bIsActorStatic = Actor->IsFullNameStableForNetworking() && Actor->IsSupportedForNetworking();
941 Объявляет — const bool bActorHasRole = Actor->GetRemoteRole() != ROLE_None;
942 Объявляет — const bool bShouldCreateDestructionInfo = bIsActorStatic && bActorHasRole #if WITH_EDITOR && !GIsReinstancing #endif ;
948 Если (bShouldCreateDestructionInfo)
950   Вызывает AddReplicatedDestructionInfo(Actor)
```

<a id="sym-1331169"></a>

## ULevel::AddReplicatedDestructionInfo

Source/Runtime/Engine/Private/Level.cpp, строка 954 · function

```
void ULevel::AddReplicatedDestructionInfo(AActor * const Actor)
```

AST · строки 954–964

```
956 Объявляет — FReplicatedStaticActorDestructionInfo NewInfo;
957 Записывает в NewInfo.PathName значение Actor->GetFName()
958 Записывает в NewInfo.FullName значение Actor->GetFullName()
959 Записывает в NewInfo.DestroyedPosition значение Actor->GetActorLocation()
960 Записывает в NewInfo.ObjOuter значение Actor->GetOuter()
961 Записывает в NewInfo.ObjClass значение Actor->GetClass()
963 Вызывает DestroyedReplicatedStaticActors.Add(NewInfo)
```

<a id="sym-1331170"></a>

## ULevel::GetDestroyedReplicatedStaticActors

Source/Runtime/Engine/Private/Level.cpp, строка 966 · function

```
const TArray<FReplicatedStaticActorDestructionInfo> & ULevel::GetDestroyedReplicatedStaticActors() const
```

Границы Ctags · строки 966–969

```
968 Возвращает DestroyedReplicatedStaticActors
```

<a id="sym-1331171"></a>

## ULevel::IsNetActor

Source/Runtime/Engine/Private/Level.cpp, строка 971 · function

```
bool ULevel::IsNetActor(const AActor * Actor)
```

AST · строки 971–985

```
973 Если (Actor == nullptr)
975   Возвращает false
980 Объявляет — const ENetRole NetRole = (!Actor->IsNetMode(NM_Client)) ? Actor->GetRemoteRole() : (ENetRole)Actor->GetLocalRole();
984 Возвращает NetRole > ROLE_None
```

<a id="sym-1331172"></a>

## ULevel::AddLoadedActor

Source/Runtime/Engine/Private/Level.cpp, строка 988 · function

```
void ULevel::AddLoadedActor(AActor * Actor,const FTransform * TransformToApply)
```

Передаёт управление AddLoadedActors с аргументами { Actor }, TransformToApply. Сам вызов записан как отдельная инструкция.

AST · строки 988–991

```
990 Вызывает AddLoadedActors({ Actor }, TransformToApply)
```

<a id="sym-1331173"></a>

## ULevel::AddLoadedActors

Source/Runtime/Engine/Private/Level.cpp, строка 993 · function

```
void ULevel::AddLoadedActors(const TArray<AActor * > & ActorList,const FTransform * TransformToApply)
```

AST · строки 993–1126

```
998 Объявляет — TSet<AActor*> ActorsSet(ObjectPtrDecay(Actors));
1001 Объявляет — TArray<AActor*> ActorsQueue;
1002 Вызывает ActorsQueue.Reserve(ActorList.Num())
1004 Объявляет — TFunction<void(AActor* Actor)> QueueActor = [this, &ActorsSet, &ActorsQueue, &QueueActor](AActor* Actor) { check(IsValidChecked(Actor)); check(Actor->GetLevel() == this); if (!ActorsSet.Contains(Actor)) { TryAddActorToList(Actor, /*bAddUnique*/false); ActorsQueue.Add(Actor); // Handle child actors Actor->ForEachComponent<UChildActorComponent>(false, [this, &QueueActor](UChildActorComponent* ChildActorComponent) { if (AActor* ChildActor = ChildActorComponent->GetChildActor()) { QueueActor(ChildActor); } }); } };
1026 Перебор — for (AActor* Actor : ActorList)
1030   Если (!Actor->IsChildActor())
1032     Вызывает QueueActor(Actor)
1036 Объявляет — FScopedSlowTask SlowTask(ActorsQueue.Num() * 2 + (bAreComponentsCurrentlyRegistered ? ActorsQueue.Num() : 0), LOCTEXT("RegisteringActors", "Registering actors..."));
1037 Вызывает SlowTask.MakeDialogDelayed(1.0f)
1039 Вызывает OnLoadedActorAddedToLevelPreEvent.Broadcast(ActorsQueue)
1042 Перебор — for (AActor* Actor : ActorsQueue)
1045   Если (IsValid(Actor))
1047     Если (TransformToApply)
1049       Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(this, *TransformToApply);
1050       Записывает в TransformParams.Actor значение Actor
1051       Записывает в TransformParams.bDoPostEditMove значение true
1052       Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
1055     Если (bAreComponentsCurrentlyRegistered)
1057       Вызывает Actor->RegisterAllComponents()
1061   Вызывает SlowTask.EnterProgressFrame(1)
1065 Если (bAreComponentsCurrentlyRegistered)
1067   Перебор — for (AActor* Actor : ActorsQueue)
1070     Если (IsValid(Actor))
1072       Вызывает Actor->RerunConstructionScripts()
1075     Вызывает SlowTask.EnterProgressFrame(1)
1079 Объявляет — using namespace UE::Editor::DataStorage;
1080 Объявляет — ICompatibilityProvider* TedsCompat = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
1084 Перебор — for (AActor* Actor : ActorsQueue)
1087   Если (IsValid(Actor))
1089     Если (bAreComponentsCurrentlyRegistered)
1091       Вызывает GetWorld()->UpdateCullDistanceVolumes(Actor)
1092       Вызывает Actor->MarkComponentsRenderStateDirty()
1095     Если (IsUsingActorFolders() && bFixupActorFoldersAtLoad)
1097       Вызывает Actor->FixupActorFolder()
1100     Вызывает Actor->OnLoadedActorAddedToLevel()
1102     Вызывает OnLoadedActorAddedToLevelEvent.Broadcast(*Actor)
1107     Если (TedsCompat)
1109       Вызывает TedsCompat->AddCompatibleObject(Actor)
1110       Объявляет — constexpr bool bIncludeChildActors = false;
1111       Вызывает Actor->ForEachComponent(bIncludeChildActors, [&TedsCompat](UActorComponent* Component) { TedsCompat->AddCompatibleObject(Component); })
1118   Вызывает SlowTask.EnterProgressFrame(1)
1121 Объявляет — TArray<AActor*> ValidActorsQueue;
1122 Вызывает ValidActorsQueue.Reserve(ActorsQueue.Num())
1123 Вызывает Algo::CopyIf(ActorsQueue, ValidActorsQueue, [&](AActor* Actor) { return IsValid(Actor); })
1125 Вызывает OnLoadedActorAddedToLevelPostEvent.Broadcast(ValidActorsQueue)
```

<a id="sym-1331174"></a>

## ULevel::AddLoadedActors::__anone57b52500502

Source/Runtime/Engine/Private/Level.cpp, строка 1005 · function

```
ULevel::AddLoadedActors::__anone57b52500502(AActor* Actor)
```

Лямбда AST · строки 1005–1024

```
1004 Захват лямбды — [this, &ActorsSet, &ActorsQueue, &QueueActor]
1006 Вызывает check(IsValidChecked(Actor))
1007 Вызывает check(Actor->GetLevel() == this)
1009 Если (!ActorsSet.Contains(Actor))
1011   Вызывает TryAddActorToList(Actor, /*bAddUnique*/false)
1013   Вызывает ActorsQueue.Add(Actor)
1016   Вызывает Actor->ForEachComponent<UChildActorComponent>(false, [this, &QueueActor](UChildActorComponent* ChildActorComponent) { if (AActor* ChildActor = ChildActorComponent->GetChildActor()) { QueueActor(ChildActor); } })
```

<a id="sym-1331175"></a>

## ULevel::AddLoadedActors::__anone57b52500502::__anone57b52500602

Source/Runtime/Engine/Private/Level.cpp, строка 1017 · function

```
ULevel::AddLoadedActors::__anone57b52500502::__anone57b52500602(UChildActorComponent* ChildActorComponent)
```

Лямбда AST · строки 1017–1022

```
1016 Захват лямбды — [this, &QueueActor]
1018 Если (AActor* ChildActor = ChildActorComponent->GetChildActor())
1020   Вызывает QueueActor(ChildActor)
```

<a id="sym-1331176"></a>

## ULevel::AddLoadedActors::__anone57b52500702

Source/Runtime/Engine/Private/Level.cpp, строка 1112 · function

```
ULevel::AddLoadedActors::__anone57b52500702(UActorComponent* Component)
```

Лямбда AST · строки 1112–1114

```
1111 Захват лямбды — [&TedsCompat]
1113 Вызывает TedsCompat->AddCompatibleObject(Component)
```

<a id="sym-1331177"></a>

## ULevel::AddLoadedActors::__anone57b52500802

Source/Runtime/Engine/Private/Level.cpp, строка 1123 · function

```
ULevel::AddLoadedActors::__anone57b52500802(AActor* Actor)
```

Лямбда AST · строки 1123–1123

```
1123 Захват лямбды — [&]
1123 Возвращает IsValid(Actor)
```

<a id="sym-1331178"></a>

## ULevel::RemoveLoadedActor

Source/Runtime/Engine/Private/Level.cpp, строка 1128 · function

```
void ULevel::RemoveLoadedActor(AActor * Actor,const FTransform * TransformToRemove)
```

Передаёт управление RemoveLoadedActors с аргументами { Actor }, TransformToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 1128–1131

```
1130 Вызывает RemoveLoadedActors({ Actor }, TransformToRemove)
```

<a id="sym-1331179"></a>

## ULevel::RemoveLoadedActors

Source/Runtime/Engine/Private/Level.cpp, строка 1133 · function

```
void ULevel::RemoveLoadedActors(const TArray<AActor * > & ActorList,const FTransform * TransformToRemove)
```

AST · строки 1133–1259

```
1137 Объявляет — TMap<AActor*, TPair<int32, int32>> ActorsIndices;
1139 Вызывает ActorsIndices.Reserve(Actors.Num())
1141 Объявляет — int32 ActorIndex = 0;
1142 Вызывает Algo::ForEach(Actors, [&ActorsIndices, &ActorIndex](AActor* Actor) { if (Actor) { ActorsIndices.Add(Actor, TPair<int32, int32>(INDEX_NONE, INDEX_NONE)).Key = ActorIndex; } ActorIndex++; })
1151 Объявляет — int32 ActorForGCIndex = 0;
1152 Вызывает Algo::ForEach(ActorsForGC, [&ActorsIndices, &ActorForGCIndex](AActor* Actor) { if (Actor) { ActorsIndices.FindOrAdd(Actor, TPair<int32, int32>(INDEX_NONE, INDEX_NONE)).Value = ActorForGCIndex; } ActorForGCIndex++; })
1163 Объявляет — TArray<AActor*> ActorsQueue;
1164 Вызывает ActorsQueue.Reserve(ActorList.Num())
1166 Объявляет — TFunction<void(AActor* Actor)> QueueActor = [this, &ActorsIndices, &ActorsQueue, &QueueActor](AActor* Actor) { check(IsValidChecked(Actor)); check(Actor->GetLevel() == this); // Handle child actors Actor->ForEachComponent<UChildActorComponent>(false, [this, &QueueActor](UChildActorComponent* ChildActorComponent) { if (AActor* ChildActor = ChildActorComponent->GetChildActor()) { QueueActor(ChildActor); } }); if (const TPair<int32, int32>* ActorIndices = ActorsIndices.Find(Actor)) { if (ActorIndices->Key != INDEX_NONE) { check(Actors[ActorIndices->Key] == Actor); Actors[ActorIndices->Key] = nullptr; } if (ActorIndices->Value != INDEX_NONE) { check(ActorsForGC[ActorIndices->Value] == Actor); ActorsForGC[ActorIndices->Value] = nullptr; } ActorsQueue.Add(Actor); } };
1198 Перебор — for (AActor* Actor : ActorList)
1200   Вызывает QueueActor(Actor)
1203 Объявляет — FScopedSlowTask SlowTask(ActorsQueue.Num(), LOCTEXT("UnregisteringActors", "Unregistering actors..."));
1204 Вызывает SlowTask.MakeDialogDelayed(1.0f)
1206 Вызывает OnLoadedActorRemovedFromLevelPreEvent.Broadcast(ActorsQueue)
1208 Объявляет — using namespace UE::Editor::DataStorage;
1209 Объявляет — ICompatibilityProvider* TedsCompat = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
1212 Перебор — for (AActor* Actor : ActorsQueue)
1215   Если (IsValid(Actor))
1217     Вызывает Actor->UnregisterAllComponents()
1218     Вызывает Actor->RegisterAllActorTickFunctions(false, true)
1219     Вызывает Actor->OnLoadedActorRemovedFromLevel()
1221     Вызывает OnLoadedActorRemovedFromLevelEvent.Broadcast(*Actor)
1223     Объявляет — using namespace UE::Editor::DataStorage;
1226     Если (TedsCompat)
1228       Объявляет — constexpr bool bIncludeChildActors = false;
1229       Вызывает Actor->ForEachComponent(bIncludeChildActors, [&TedsCompat](UActorComponent* Component) { TedsCompat->RemoveCompatibleObject(Component); })
1234       Вызывает TedsCompat->RemoveCompatibleObject(Actor)
1237     Если (TransformToRemove)
1239       Объявляет — const FTransform TransformToRemoveInverse = TransformToRemove->Inverse();
1240       Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(this, TransformToRemoveInverse);
1241       Записывает в TransformParams.Actor значение Actor
1242       Записывает в TransformParams.bDoPostEditMove значение true
1243       Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
1247   Вызывает SlowTask.EnterProgressFrame(1)
1250 Вызывает Actors.Remove(nullptr)
1251 Вызывает ActorsForGC.Remove(nullptr)
1253 Объявляет — TArray<AActor*> ValidActorsQueue;
1254 Вызывает ValidActorsQueue.Reserve(ActorsQueue.Num())
1255 Вызывает Algo::CopyIf(ActorsQueue, ValidActorsQueue, [&](AActor* Actor) { return IsValid(Actor); })
1257 Объявляет — FDeselectedActorsEvent DeselectedActorsEvent(ValidActorsQueue);
1258 Вызывает OnLoadedActorRemovedFromLevelPostEvent.Broadcast(ValidActorsQueue)
```

<a id="sym-1331180"></a>

## ULevel::RemoveLoadedActors::__anone57b52500902

Source/Runtime/Engine/Private/Level.cpp, строка 1143 · function

```
ULevel::RemoveLoadedActors::__anone57b52500902(AActor* Actor)
```

Лямбда AST · строки 1143–1149

```
1142 Захват лямбды — [&ActorsIndices, &ActorIndex]
1144 Если (Actor)
1146   Записывает в ActorsIndices.Add(Actor, TPair<int32, int32>(INDEX_NONE, INDEX_NONE)).Key значение ActorIndex
1148 Операция — ActorIndex++
```

<a id="sym-1331181"></a>

## ULevel::RemoveLoadedActors::__anone57b52500a02

Source/Runtime/Engine/Private/Level.cpp, строка 1153 · function

```
ULevel::RemoveLoadedActors::__anone57b52500a02(AActor* Actor)
```

Лямбда AST · строки 1153–1159

```
1152 Захват лямбды — [&ActorsIndices, &ActorForGCIndex]
1154 Если (Actor)
1156   Записывает в ActorsIndices.FindOrAdd(Actor, TPair<int32, int32>(INDEX_NONE, INDEX_NONE)).Value значение ActorForGCIndex
1158 Операция — ActorForGCIndex++
```

<a id="sym-1331182"></a>

## ULevel::RemoveLoadedActors::__anone57b52500b02

Source/Runtime/Engine/Private/Level.cpp, строка 1167 · function

```
ULevel::RemoveLoadedActors::__anone57b52500b02(AActor* Actor)
```

Лямбда AST · строки 1167–1196

```
1166 Захват лямбды — [this, &ActorsIndices, &ActorsQueue, &QueueActor]
1168 Вызывает check(IsValidChecked(Actor))
1169 Вызывает check(Actor->GetLevel() == this)
1172 Вызывает Actor->ForEachComponent<UChildActorComponent>(false, [this, &QueueActor](UChildActorComponent* ChildActorComponent) { if (AActor* ChildActor = ChildActorComponent->GetChildActor()) { QueueActor(ChildActor); } })
1180 Если (const TPair<int32, int32>* ActorIndices = ActorsIndices.Find(Actor))
1182   Если (ActorIndices->Key != INDEX_NONE)
1184     Вызывает check(Actors[ActorIndices->Key] == Actor)
1185     Записывает в Actors[ActorIndices->Key] значение nullptr
1188   Если (ActorIndices->Value != INDEX_NONE)
1190     Вызывает check(ActorsForGC[ActorIndices->Value] == Actor)
1191     Записывает в ActorsForGC[ActorIndices->Value] значение nullptr
1194   Вызывает ActorsQueue.Add(Actor)
```

<a id="sym-1331183"></a>

## ULevel::RemoveLoadedActors::__anone57b52500b02::__anone57b52500c02

Source/Runtime/Engine/Private/Level.cpp, строка 1173 · function

```
ULevel::RemoveLoadedActors::__anone57b52500b02::__anone57b52500c02(UChildActorComponent* ChildActorComponent)
```

Лямбда AST · строки 1173–1178

```
1172 Захват лямбды — [this, &QueueActor]
1174 Если (AActor* ChildActor = ChildActorComponent->GetChildActor())
1176   Вызывает QueueActor(ChildActor)
```

<a id="sym-1331184"></a>

## ULevel::RemoveLoadedActors::__anone57b52500d02

Source/Runtime/Engine/Private/Level.cpp, строка 1230 · function

```
ULevel::RemoveLoadedActors::__anone57b52500d02(UActorComponent* Component)
```

Лямбда AST · строки 1230–1232

```
1229 Захват лямбды — [&TedsCompat]
1231 Вызывает TedsCompat->RemoveCompatibleObject(Component)
```

<a id="sym-1331185"></a>

## ULevel::RemoveLoadedActors::__anone57b52500e02

Source/Runtime/Engine/Private/Level.cpp, строка 1255 · function

```
ULevel::RemoveLoadedActors::__anone57b52500e02(AActor* Actor)
```

Лямбда AST · строки 1255–1255

```
1255 Захват лямбды — [&]
1255 Возвращает IsValid(Actor)
```

<a id="sym-1331186"></a>

## ULevel::SortActorList

Source/Runtime/Engine/Private/Level.cpp, строка 1262 · function

```
void ULevel::SortActorList()
```

AST · строки 1262–1313

```
1264 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Level_SortActorList)
1265 Если (Actors.Num() == 0)
1268   Завершает вызов без значения
1270 Вызывает LLM_REALLOC_SCOPE(Actors.GetData())
1271 Вызывает UE_MEMSCOPE_PTR(Actors.GetData())
1273 Объявляет — TArray<AActor*> NewActors;
1274 Объявляет — TArray<AActor*> NewNetActors;
1275 Вызывает NewActors.Reserve(Actors.Num())
1276 Вызывает NewNetActors.Reserve(Actors.Num())
1278 Если (WorldSettings)
1281   Вызывает NewActors.Add(WorldSettings)
1283   Если (OwningWorld != nullptr)
1285     Вызывает OwningWorld->AddNetworkActor(WorldSettings)
1290 Перебор — for (AActor* Actor : Actors)
1292   Если (IsValid(Actor) && Actor != WorldSettings)
1294     Если (IsNetActor(Actor))
1296       Вызывает NewNetActors.Add(Actor)
1297       Если (OwningWorld != nullptr)
1299         Вызывает OwningWorld->AddNetworkActor(Actor)
1302     Иначе
1304       Вызывает NewActors.Add(Actor)
1309 Вызывает NewActors.Append(MoveTemp(NewNetActors))
1312 Записывает в Actors значение ObjectPtrWrap(MoveTemp(NewActors))
```

<a id="sym-1331187"></a>

## ULevel::PreSave

Source/Runtime/Engine/Private/Level.cpp, строка 1315 · function

```
void ULevel::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1315–1338

```
1317 Вызывает Super::PreSave(ObjectSaveContext)
1319 Ветка препроцессора — #if WITH_EDITOR
1320   Если ( !IsTemplate() )
1323     Цикл — for( int32 ActorIdx = 0; ActorIdx < Actors.Num(); ActorIdx++ )
1325       Объявляет — AActor *Actor = Actors[ActorIdx];
1326       Если ( Actor != NULL )
1328         Вызывает Actor->ClearCrossLevelReferences()
1332     Если (ObjectSaveContext.IsCooking())
1334       Вызывает BuildLevelTextureStreamingComponentDataFromActors(this)
```

<a id="sym-1331188"></a>

## ULevel::PostLoad

Source/Runtime/Engine/Private/Level.cpp, строка 1340 · function

```
void ULevel::PostLoad()
```

AST · строки 1340–1517

```
1342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevel::PostLoad)
1344 Вызывает Super::PostLoad()
1350 Записывает в OwningWorld значение ULevel::StreamedLevelsOwningWorld.FindRef(GetOutermost()->GetFName()).Get()
1351 Если (OwningWorld == nullptr)
1353   Записывает в OwningWorld значение CastChecked<UWorld>(GetOuter())
1355 Иначе
1358   Вызывает ULevel::StreamedLevelsOwningWorld.Remove(GetOutermost()->GetFName())
1361 Ветка препроцессора — #if WITH_EDITOR
1364   Если (!GetOutermost()->HasAllPackagesFlags(PKG_Cooked))
1366     Объявляет — const FLinkerLoad* Linker = GetLinker();
1367     Вызывает check(Linker || bWasDuplicated)
1369     Если ((IsUsingExternalActors() || IsUsingExternalObjects()) && OwningWorld && OwningWorld->WorldType == EWorldType::Editor)
1373       Если (Linker && Linker->IsPackageRelocated())
1375         Объявляет — const FString LevelPackageName = GetPackage()->GetName();
1376         Вызывает UE_LOGF(LogLevel, Error, "The level %ls was moved on disk without the editor knowing it. This might cause some loading issues and some saving issue like an actor potentialy stomping the file of another actor.", *LevelPackageName)
1378         Если (GIsEditor)
1380           Объявляет — FFormatNamedArguments Args;
1381           Вызывает Args.Add(TEXT("PackageName"), FText::FromString(LevelPackageName))
1382           Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("UnsupportedRelocatedLevel", "The level ({PackageName}) was relocated.\nLevels that use one file per actor cannot be moved on disk without using the editor or the migration tool."), Args));
1383           Записывает в Info.ExpireDuration значение 10.0f
1385           Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1390     Если (IsUsingActorFolders() && IsUsingExternalObjects() && IsActorFolderObjectsFeatureAvailable())
1392       Если (!bWasDuplicated && !Linker->GetInstancingContext().HasTag(ULevel::DontLoadExternalFoldersTag))
1395         Вызывает FExternalPackageHelper::LoadObjectsFromExternalPackages<UActorFolder>(this, [this](UActorFolder* LoadedFolder) { check(IsValid(LoadedFolder)); LoadedExternalActorFolders.Add(LoadedFolder); })
1404     Если (IsUsingExternalActors())
1406       Если (!bWasDuplicated && (!bIsPartitioned || Linker->GetInstancingContext().HasTag(ULevel::LoadAllExternalObjectsTag)) && !Linker->GetInstancingContext().HasTag(ULevel::DontLoadExternalObjectsTag))
1410         Объявляет — UPackage* LevelPackage = GetPackage();
1411         Объявляет — bool bPackageForPIE = LevelPackage->HasAnyPackageFlags(PKG_PlayInEditor);
1412         Объявляет — FName PackageResourceName = LevelPackage->GetLoadedPath().GetPackageFName();
1413         Объявляет — bool bInstanced = !PackageResourceName.IsNone() && (PackageResourceName != LevelPackage->GetFName());
1416         Объявляет — FLinkerInstancingContext InstancingContext;
1417         Если (bInstanced)
1419           Вызывает InstancingContext.AddPackageMapping(PackageResourceName, LevelPackage->GetFName())
1422         Объявляет — TArray<FString> ActorPackageNames = GetOnDiskExternalActorPackages(/*bTryUsingPackageLoadedPath*/ true);
1423         Объявляет — TArray<FString> InstancePackageNames;
1424         Перебор — for (const FString& ActorPackageName : ActorPackageNames)
1426           Если (bInstanced)
1428             Объявляет — const FString InstancedName = GetExternalActorPackageInstanceName(LevelPackage->GetName(), ActorPackageName);
1429             Вызывает InstancePackageNames.Add(InstancedName)
1431             Вызывает InstancingContext.AddPackageMapping(FName(*ActorPackageName), FName(*InstancedName))
1435         Объявляет — TSet<AActor*> ActorsSet(ObjectPtrDecay(Actors));
1436         Цикл — for (int32 i=0; i < ActorPackageNames.Num(); i++)
1438           Объявляет — const FString& ActorPackageName = ActorPackageNames[i];
1441           Объявляет — UPackage* ActorPackage = bInstanced ? CreatePackage( *InstancePackageNames[i]) : nullptr;
1442           Если (ActorPackage && LevelPackage->HasAnyFlags(RF_Transient))
1444             Вызывает ActorPackage->SetFlags(RF_Transient)
1447           Объявляет — bool bFoundActor = false;
1448           Записывает в ActorPackage значение LoadPackage(ActorPackage, *ActorPackageName, bPackageForPIE ? LOAD_PackageForPIE : LOAD_None, nullptr, &InstancingContext)
1450           Вызывает ForEachObjectWithPackage(ActorPackage, [this, &ActorsSet, &bFoundActor, bPackageForPIE](UObject* PackageObject) { // There might be multiple actors per package in the case where an actor as a child actor component as we put child actor in the same package as their parent if (PackageObject->IsA<AActor>() && !PackageObject->IsTemplate()) { AActor* Actor = (AActor*)PackageObject; // Verity that the actor is not already in the array (this is valid if, during last save, the actor returned true in AActor::ShouldLevelKeepRefIfExternal) if (!ActorsSet.Contains(Actor)) { Actors.Add(Actor); } bFoundActor = true; } return true; }, EGetObjectsFlags::None)
1466           Вызывает UE_CLOGF(!bFoundActor, LogLevel, Error, "Failed to load Actor for External Actor Package %ls", *ActorPackageName)
1473 Вызывает UWorldComposition::OnLevelPostLoad(this)
1475 Ветка препроцессора — #if WITH_EDITOR
1476   Вызывает Actors.Remove(nullptr)
1479 Если (WorldSettings == nullptr)
1481   Записывает в WorldSettings значение Cast<AWorldSettings>(Actors[0])
1485 Если (GIsEditor)
1487   Вызывает SortActorList()
1491 Если (Model == NULL || Model->NumUniqueVertices == 0)
1493   Вызывает StaticNavigableGeometry.Empty()
1496 Ветка препроцессора — #if WITH_EDITOR
1497   Если (!GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
1500     Объявляет — UWorld* OuterWorld = Cast<UWorld>(GetOuter());
1501     Если (LevelScriptBlueprint && OuterWorld && LevelScriptBlueprint->GetFName() != OuterWorld->GetFName())
1505       Если (UObject* ExistingObject = StaticFindObject(nullptr, LevelScriptBlueprint->GetOuter(), *OuterWorld->GetName()))
1507         Вызывает ExistingObject->Rename(nullptr, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1511       Вызывает LevelScriptBlueprint->Rename(*OuterWorld->GetName(), LevelScriptBlueprint->GetOuter(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_SkipGeneratedClasses | REN_AllowPackageLinkerMismatch)
1515   Вызывает RepairLevelScript()
```

<a id="sym-1331189"></a>

## ULevel::PostLoad::__anone57b52500f02

Source/Runtime/Engine/Private/Level.cpp, строка 1396 · function

```
ULevel::PostLoad::__anone57b52500f02(UActorFolder* LoadedFolder)
```

Лямбда AST · строки 1396–1399

```
1395 Захват лямбды — [this]
1397 Вызывает check(IsValid(LoadedFolder))
1398 Вызывает LoadedExternalActorFolders.Add(LoadedFolder)
```

<a id="sym-1331190"></a>

## ULevel::PostLoad::__anone57b52501002

Source/Runtime/Engine/Private/Level.cpp, строка 1451 · function

```
ULevel::PostLoad::__anone57b52501002(UObject* PackageObject)
```

Лямбда AST · строки 1451–1464

```
1450 Захват лямбды — [this, &ActorsSet, &bFoundActor, bPackageForPIE]
1453 Если (PackageObject->IsA<AActor>() && !PackageObject->IsTemplate())
1455   Объявляет — AActor* Actor = (AActor*)PackageObject;
1457   Если (!ActorsSet.Contains(Actor))
1459     Вызывает Actors.Add(Actor)
1461   Записывает в bFoundActor значение true
1463 Возвращает true
```

<a id="sym-1331191"></a>

## ULevel::CanBeClusterRoot

Source/Runtime/Engine/Private/Level.cpp, строка 1519 · function

```
bool ULevel::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1519–1524

```
1523 Возвращает false
```

<a id="sym-1331192"></a>

## ULevel::CreateCluster

Source/Runtime/Engine/Private/Level.cpp, строка 1526 · function

```
void ULevel::CreateCluster()
```

AST · строки 1526–1562

```
1528 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevel::CreateCluster)
1536 Если (FPlatformProperties::RequiresCookedData() && GCreateGCClusters && GActorClusteringEnabled && bGarbageCollectionClusteringEnabled && !bActorClusterCreated)
1538   Вызывает ActorsForGC.Reset()
1540   Объявляет — TArray<AActor*> ClusterActors;
1542   Цикл — for (int32 ActorIndex = Actors.Num() - 1; ActorIndex >= 0; --ActorIndex)
1544     Объявляет — AActor* Actor = Actors[ActorIndex];
1545     Если (Actor && Actor->CanBeInCluster())
1547       Вызывает ClusterActors.Add(Actor)
1549     Иначе
1551       Вызывает ActorsForGC.Add(Actor)
1554   Если (ClusterActors.Num())
1556     Записывает в ActorCluster значение NewObject<ULevelActorContainer>(this, TEXT("ActorCluster"), RF_Transient)
1557     Записывает в ActorCluster->Actors значение MoveTemp(ClusterActors)
1558     Вызывает ActorCluster->CreateCluster()
1560   Записывает в bActorClusterCreated значение true
```

<a id="sym-1331193"></a>

## ULevel::PreDuplicate

Source/Runtime/Engine/Private/Level.cpp, строка 1564 · function

```
void ULevel::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 1564–1579

```
1566 Вызывает Super::PreDuplicate(DupParams)
1568 Перебор — for (AActor* Actor : Actors)
1570   Если (Actor)
1572     Вызывает Actor->PreDuplicateFromRoot(DupParams)
1576 Ветка препроцессора — #if WITH_EDITOR
1577   Вызывает FExternalPackageHelper::DuplicateExternalPackages(this, DupParams, GetActorPackagingScheme())
```

<a id="sym-1331194"></a>

## ULevel::GetWorld

Source/Runtime/Engine/Private/Level.cpp, строка 1581 · function

```
UWorld * ULevel::GetWorld() const
```

AST · строки 1581–1584

```
1583 Возвращает OwningWorld
```

<a id="sym-1331195"></a>

## ULevel::ClearLevelComponents

Source/Runtime/Engine/Private/Level.cpp, строка 1586 · function

```
void ULevel::ClearLevelComponents()
```

AST · строки 1586–1618

```
1588 Записывает в bAreComponentsCurrentlyRegistered значение false
1591 Перебор — for (UModelComponent* ModelComponent : ModelComponents)
1593   Если (ModelComponent && ModelComponent->IsRegistered())
1595     Вызывает ModelComponent->UnregisterComponent()
1601 Цикл — for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ++ActorIndex)
1603   Объявляет — AActor* Actor = Actors[ActorIndex];
1604   Если (Actor)
1606     Вызывает Actor->UnregisterAllComponents()
1608     Если (GUnregisterTickFunctionsOnClearLevelComponents)
1612       Вызывает Actor->RegisterAllActorTickFunctions(false, false)
1616 Записывает в bIncrementalUnregisterComponentsCompleted значение false
1617 Вызывает FWorldDelegates::LevelComponentsCleared.Broadcast(GetWorld(), this)
```

<a id="sym-1331196"></a>

## ULevel::BeginDestroy

Source/Runtime/Engine/Private/Level.cpp, строка 1620 · function

```
void ULevel::BeginDestroy()
```

AST · строки 1620–1655

```
1622 Вызывает ULevelStreaming::RemoveLevelAnnotation(this)
1624 Если (!IStreamingManager::HasShutdown())
1627   Вызывает IStreamingManager::Get().RemoveLevel( this )
1630 Ветка препроцессора — #if WITH_EDITOR
1631   Объявляет — using namespace UE::Editor::DataStorage;
1632   Если (ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
1634     Вызывает Compatibility->RemoveCompatibleObject(this)
1638 Вызывает Super::BeginDestroy()
1641 Если (CachedLevelCollection)
1643   Вызывает CachedLevelCollection->RemoveLevel(this)
1646 Если (OwningWorld && IsPersistentLevel() && OwningWorld->Scene)
1648   Вызывает OwningWorld->Scene->SetPrecomputedVisibility(NULL)
1649   Вызывает OwningWorld->Scene->SetPrecomputedVolumeDistanceField(NULL)
1652 Вызывает ReleaseRenderingResources()
1654 Вызывает RemoveFromSceneFence.BeginFence()
```

<a id="sym-1331197"></a>

## ULevel::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Level.cpp, строка 1657 · function

```
bool ULevel::IsReadyForFinishDestroy()
```

AST · строки 1657–1661

```
1659 Объявляет — const bool bReady = Super::IsReadyForFinishDestroy();
1660 Возвращает bReady && RemoveFromSceneFence.IsFenceComplete()
```

<a id="sym-1331198"></a>

## ULevel::FinishDestroy

Source/Runtime/Engine/Private/Level.cpp, строка 1663 · function

```
void ULevel::FinishDestroy()
```

AST · строки 1663–1675

```
1665 Операция — delete PrecomputedLightVolume
1666 Записывает в PrecomputedLightVolume значение NULL
1668 Операция — delete PrecomputedVolumetricLightmap
1669 Записывает в PrecomputedVolumetricLightmap значение NULL
1671 Операция — delete VolumetricLightmapGridManager
1672 Записывает в VolumetricLightmapGridManager значение NULL
1674 Вызывает Super::FinishDestroy()
```

<a id="sym-1331199"></a>

## operator ==

Source/Runtime/Engine/Private/Level.cpp, строка 1687 · function

```
bool operator ==(const FModelComponentKey & A,const FModelComponentKey & B)
```

AST · строки 1687–1693

```
1689 Возвращает A.X == B.X && A.Y == B.Y && A.Z == B.Z && A.MaskedPolyFlags == B.MaskedPolyFlags
```

<a id="sym-1331200"></a>

## GetTypeHash

Source/Runtime/Engine/Private/Level.cpp, строка 1695 · function

```
uint32 GetTypeHash(const FModelComponentKey & Key)
```

AST · строки 1695–1698

```
1697 Возвращает FCrc::MemCrc_DEPRECATED(&Key,sizeof(Key))
```

<a id="sym-1331201"></a>

## ULevel::UpdateLevelComponents

Source/Runtime/Engine/Private/Level.cpp, строка 1701 · function

```
void ULevel::UpdateLevelComponents(bool bRerunConstructionScripts,FRegisterComponentContext * Context)
```

AST · строки 1701–1706

```
1704 Вызывает IncrementalUpdateComponents( 0, bRerunConstructionScripts, Context)
1705 Вызывает FWorldDelegates::LevelComponentsUpdated.Broadcast(GetWorld(), this)
```

<a id="sym-1331202"></a>

## SortActorsHierarchy

Source/Runtime/Engine/Private/Level.cpp, строка 1712 · function

```
void SortActorsHierarchy(TArray<TObjectPtr<AActor>> & Actors,ULevel * Level)
```

AST · строки 1712–1834

```
1714 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortActorsHierarchy)
1715 Объявляет — const double StartTime = FPlatformTime::Seconds();
1717 Объявляет — TMap<AActor*, int32> DepthMap;
1718 Объявляет — TArray<AActor*, TInlineAllocator<10>> VisitedActors;
1720 Вызывает DepthMap.Reserve(Actors.Num())
1722 Объявляет — bool bFoundWorldSettings = false;
1725 Объявляет — ABrush* DefaultBrush = (Actors.Num() >= 2 ? Cast<ABrush>(Actors[1]) : nullptr);
1726 Объявляет — TFunction<int32(AActor*)> CalcAttachDepth = [&DepthMap, &VisitedActors, &CalcAttachDepth, &bFoundWorldSettings, DefaultBrush](AActor* Actor) { int32 Depth = 0; if (int32* FoundDepth = DepthMap.Find(Actor)) { Depth = *FoundDepth; } else { // WorldSettings is expected to be the first element in the sorted Actors array // To accomodate for the known issue where two world settings can exist, we only sort the // first one we find to the 0 index if (Actor->IsA<AWorldSettings>()) { if (!bFoundWorldSettings) { Depth = TNumericLimits<int32>::Lowest(); bFoundWorldSettings = true; } else { UE_LOGF(LogLevel, Warning, "Detected duplicate WorldSettings actor - UE-62934"); } } // The default brush is expected to be the second element in the sorted Actors array else if (Actor == DefaultBrush) { Depth = TNumericLimits<int32>::Lowest() + 1; } else if (Actor->IsA<AMapBuildDataActor>()) { Depth = TNumericLimits<int32>::Lowest() + 2; } else if (AActor* ParentActor = Actor->GetAttachParentActor()) { if (VisitedActors.Contains(ParentActor)) { FString VisitedActorLoop; for (AActor* VisitedActor : VisitedActors) { VisitedActorLoop += VisitedActor->GetName() + TEXT(" -> "); } VisitedActorLoop += Actor->GetName(); UE_LOGF(LogLevel, Warning, "Found loop in attachment hierarchy: %ls", *VisitedActorLoop); // Once we find a loop, depth is mostly meaningless, so we'll treat the "end" of the loop as 0 } else { VisitedActors.Add(Actor); // Actors attached to a ChildActor have to be registered first or else // they will become detached due to the AttachChildren not yet being populated // and thus not recorded in the ComponentInstanceDataCache if (ParentActor->IsChildActor()) { Depth = CalcAttachDepth(ParentActor) - 1; } else { Depth = CalcAttachDepth(ParentActor) + 1; } } } DepthMap.Add(Actor, Depth); } return Depth; };
1795 Перебор — for (AActor* Actor : Actors)
1797   Если (Actor)
1799     Вызывает CalcAttachDepth(Actor)
1800     Вызывает VisitedActors.Reset()
1804 Объявляет — const double CalcAttachDepthTime = FPlatformTime::Seconds() - StartTime;
1806 Объявляет — auto DepthSorter = [&DepthMap](AActor* A, AActor* B) { const int32 DepthA = A ? DepthMap.FindRef(A) : MAX_int32; const int32 DepthB = B ? DepthMap.FindRef(B) : MAX_int32; return DepthA < DepthB; };
1813 Объявляет — const double StableSortStartTime = FPlatformTime::Seconds();
1814 Вызывает StableSortInternal(Actors.GetData(), Actors.Num(), DepthSorter)
1815 Объявляет — const double StableSortTime = FPlatformTime::Seconds() - StableSortStartTime;
1817 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
1818 Если (ElapsedTime > 1.0 && !FApp::IsUnattended())
1820   Вызывает UE_LOGF(LogLevel, Warning, "SortActorsHierarchy(%ls) took %f seconds (CalcAttachDepth: %f StableSort: %f)", Level ? *GetNameSafe(Level->GetOutermost()) : TEXT("??"), ElapsedTime, CalcAttachDepthTime, StableSortTime)
1824 Объявляет — int32 RemoveAtIndex = Actors.Num();
1825 Цикл с условием — while (RemoveAtIndex > 0 && Actors[RemoveAtIndex - 1] == nullptr)
1827   Операция — --RemoveAtIndex
1830 Если (RemoveAtIndex < Actors.Num())
1832   Вызывает Actors.RemoveAt(RemoveAtIndex, Actors.Num() - RemoveAtIndex)
```

<a id="sym-1331203"></a>

## SortActorsHierarchy::__anone57b52501102

Source/Runtime/Engine/Private/Level.cpp, строка 1727 · function

```
SortActorsHierarchy::__anone57b52501102(AActor* Actor)
```

Лямбда AST · строки 1727–1793

```
1726 Захват лямбды — [&DepthMap, &VisitedActors, &CalcAttachDepth, &bFoundWorldSettings, DefaultBrush]
1728 Объявляет — int32 Depth = 0;
1729 Если (int32* FoundDepth = DepthMap.Find(Actor))
1731   Записывает в Depth значение *FoundDepth
1733 Иначе
1738   Если (Actor->IsA<AWorldSettings>())
1740     Если (!bFoundWorldSettings)
1742       Записывает в Depth значение TNumericLimits<int32>::Lowest()
1743       Записывает в bFoundWorldSettings значение true
1745     Иначе
1747       Вызывает UE_LOGF(LogLevel, Warning, "Detected duplicate WorldSettings actor - UE-62934")
1751   Иначе
1751     Если (Actor == DefaultBrush)
1753       Записывает в Depth значение TNumericLimits<int32>::Lowest() + 1
1755     Иначе
1755       Если (Actor->IsA<AMapBuildDataActor>())
1757         Записывает в Depth значение TNumericLimits<int32>::Lowest() + 2
1759       Иначе
1759         Если (AActor* ParentActor = Actor->GetAttachParentActor())
1761           Если (VisitedActors.Contains(ParentActor))
1763             Объявляет — FString VisitedActorLoop;
1764             Перебор — for (AActor* VisitedActor : VisitedActors)
1766               Обновляет VisitedActorLoop операцией += с VisitedActor->GetName() + TEXT(" -> ")
1768             Обновляет VisitedActorLoop операцией += с Actor->GetName()
1770             Вызывает UE_LOGF(LogLevel, Warning, "Found loop in attachment hierarchy: %ls", *VisitedActorLoop)
1773           Иначе
1775             Вызывает VisitedActors.Add(Actor)
1780             Если (ParentActor->IsChildActor())
1782               Записывает в Depth значение CalcAttachDepth(ParentActor) - 1
1784             Иначе
1786               Записывает в Depth значение CalcAttachDepth(ParentActor) + 1
1790   Вызывает DepthMap.Add(Actor, Depth)
1792 Возвращает Depth
```

<a id="sym-1331204"></a>

## SortActorsHierarchy::__anone57b52501202

Source/Runtime/Engine/Private/Level.cpp, строка 1807 · function

```
SortActorsHierarchy::__anone57b52501202(AActor* A, AActor* B)
```

Лямбда AST · строки 1807–1811

```
1806 Захват лямбды — [&DepthMap]
1808 Объявляет — const int32 DepthA = A ? DepthMap.FindRef(A) : MAX_int32;
1809 Объявляет — const int32 DepthB = B ? DepthMap.FindRef(B) : MAX_int32;
1810 Возвращает DepthA < DepthB
```

<a id="sym-1331205"></a>

## ULevel::IncrementalUpdateComponents

Source/Runtime/Engine/Private/Level.cpp, строка 1837 · function

```
void ULevel::IncrementalUpdateComponents(int32 NumComponentsToUpdate,bool bRerunConstructionScripts,FRegisterComponentContext * InContext)
```

AST · строки 1837–1944

```
1839 Ветка препроцессора — #if !WITH_EDITOR
1840   Вызывает ensure(!bRerunConstructionScripts)
1843 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevel::IncrementalUpdateComponents)
1846 Если (NumComponentsToUpdate != 0)
1849   Вызывает checkf(OwningWorld->IsGameWorld(), TEXT("Cannot call IncrementalUpdateComponents with non 0 argument in the Editor/ commandlets."))
1852 Объявляет — bool bFullyUpdateComponents = NumComponentsToUpdate == 0;
1855 Вызывает check(bFullyUpdateComponents || OwningWorld->IsGameWorld())
1857 Объявляет — auto IsDedicatedServer = [this]() { const ENetMode NetMode = OwningWorld->GetNetMode(); return NetMode == NM_DedicatedServer; };
1863 Объявляет — FRegisterComponentContext LocalContext(OwningWorld);
1864 Объявляет — FRegisterComponentContext& Context = InContext ? *InContext : LocalContext;
1865 Вызывает Context.SetIncrementalUpdateTimeout(InContext ? InContext->GetIncrementalUpdateTimeout() : UE::FTimeout::AlwaysExpired())
1866 Вызывает Context.SetIncrementalUpdateNumComponentsToUpdate(NumComponentsToUpdate)
1867 Вызывает Context.SetIncrementalUpdateAddPrimitiveBatchSize(InContext ? InContext->GetIncrementalUpdateAddPrimitiveBatchSize() : 0)
1869 Объявляет — bool bAllowLoop;
1870 Тело цикла — do
1872   Записывает в bAllowLoop значение false
1873   Выбор ветви — switch (IncrementalComponentState)
1875     Ветка EIncrementalComponentState::Init
1878       Вызывает UpdateModelComponents()
1880       Вызывает SortActorsHierarchy(Actors, this)
1886       Объявляет — const bool bIsPreRegisterInitialComponentsAllowed = !bFullyUpdateComponents && GAllowIncrementalPreRegisterComponents && !IsDedicatedServer() && FPhysScene::SupportsAsyncPhysicsStateCreation() && !OwningWorld->bRequestedBlockOnAsyncLoading && !OwningWorld->GetIsInBlockTillLevelStreamingCompleted();
1893       Вызывает check(!bIsPreRegisterInitialComponentsAllowed || OwningWorld->IsGameWorld())
1894       Записывает в IncrementalComponentState значение bIsPreRegisterInitialComponentsAllowed ? EIncrementalComponentState::PreRegisterInitialComponents : EIncrementalComponentState::RegisterInitialComponents
1895       Записывает в bAllowLoop значение true
1897       Выходит из ближайшего цикла или switch — break;
1898     Ветка EIncrementalComponentState::PreRegisterInitialComponents
1899       Если (IncrementalPreRegisterComponents(Context))
1901         Записывает в IncrementalComponentState значение EIncrementalComponentState::RegisterInitialComponents
1902         Записывает в bAllowLoop значение true
1904       Выходит из ближайшего цикла или switch — break;
1905     Ветка EIncrementalComponentState::RegisterInitialComponents
1906       Если (IncrementalRegisterComponents(Context))
1908         Ветка препроцессора — #if WITH_EDITOR
1909           Объявляет — const bool bShouldRunConstructionScripts = !bHasRerunConstructionScripts && bRerunConstructionScripts && !IsTemplate();
1910           Записывает в IncrementalComponentState значение bShouldRunConstructionScripts ? EIncrementalComponentState::RunConstructionScripts : EIncrementalComponentState::Finalize
1911           Ветка препроцессора — #else
1912             Записывает в IncrementalComponentState значение EIncrementalComponentState::Finalize
1915       Выходит из ближайшего цикла или switch — break;
1917     Ветка препроцессора — #if WITH_EDITOR
1918       Ветка EIncrementalComponentState::RunConstructionScripts
1919         Если (IncrementalRunConstructionScripts(bFullyUpdateComponents))
1921           Записывает в IncrementalComponentState значение EIncrementalComponentState::Finalize
1923         Выходит из ближайшего цикла или switch — break;
1926     Ветка EIncrementalComponentState::Finalize
1927       Записывает в IncrementalComponentState значение EIncrementalComponentState::Init
1928       Записывает в CurrentActorIndexForIncrementalUpdate значение 0
1929       Записывает в bAreComponentsCurrentlyRegistered значение true
1930       Вызывает CreateCluster()
1931       Выходит из ближайшего цикла или switch — break;
1870 Условие продолжения — (bAllowLoop || (bFullyUpdateComponents && !bAreComponentsCurrentlyRegistered))
1936 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeferredUpdateBodies)
1938 Объявляет — FPhysScene* PhysScene = OwningWorld->GetPhysicsScene();
1939 Если (PhysScene)
1941   Вызывает PhysScene->ProcessDeferredCreatePhysicsState()
```

<a id="sym-1331206"></a>

## ULevel::IncrementalUpdateComponents::__anone57b52501302

Source/Runtime/Engine/Private/Level.cpp, строка 1858 · function

```
ULevel::IncrementalUpdateComponents::__anone57b52501302()
```

Лямбда AST · строки 1858–1861

```
1857 Захват лямбды — [this]
1859 Объявляет — const ENetMode NetMode = OwningWorld->GetNetMode();
1860 Возвращает NetMode == NM_DedicatedServer
```

<a id="sym-1331207"></a>

## ULevel::IncrementalPreRegisterComponents

Source/Runtime/Engine/Private/Level.cpp, строка 1946 · function

```
bool ULevel::IncrementalPreRegisterComponents(FRegisterComponentContext & Context)
```

AST · строки 1946–1988

```
1948 Объявляет — auto ProcessPreRegisteringComponents = [this]() { if (HasPreRegisteringComponents()) { if (FPhysScene* PhysScene = OwningWorld->GetPhysicsScene()) { PhysScene->ProcessAsyncPhysicsStateJobs(); } } };
1959 Объявляет — const UE::FTimeout& Timeout = Context.GetIncrementalUpdateTimeout();
1961 Вызывает check(OwningWorld)
1963 Цикл с условием — while (CurrentActorIndexForIncrementalUpdate < Actors.Num())
1965   Объявляет — AActor* Actor = Actors[CurrentActorIndexForIncrementalUpdate];
1966   Операция — CurrentActorIndexForIncrementalUpdate++
1967   Если (IsValid(Actor))
1969     Вызывает FActorPreRegistrationAccessor::IncrementalPreRegisterComponents(Actor)
1972   Если (Timeout.IsExpired())
1974     Выходит из ближайшего цикла или switch — break;
1979 Вызывает ProcessPreRegisteringComponents()
1981 Если (!HasPreRegisteringComponents() && (CurrentActorIndexForIncrementalUpdate >= Actors.Num()))
1984   Записывает в CurrentActorIndexForIncrementalUpdate значение 0
1985   Возвращает true
1987 Возвращает false
```

<a id="sym-1331208"></a>

## ULevel::IncrementalPreRegisterComponents::__anone57b52501402

Source/Runtime/Engine/Private/Level.cpp, строка 1949 · function

```
ULevel::IncrementalPreRegisterComponents::__anone57b52501402()
```

Лямбда AST · строки 1949–1957

```
1948 Захват лямбды — [this]
1950 Если (HasPreRegisteringComponents())
1952   Если (FPhysScene* PhysScene = OwningWorld->GetPhysicsScene())
1954     Вызывает PhysScene->ProcessAsyncPhysicsStateJobs()
```

<a id="sym-1331209"></a>

## ULevel::IncrementalRegisterComponents

Source/Runtime/Engine/Private/Level.cpp, строка 1990 · function

```
bool ULevel::IncrementalRegisterComponents(FRegisterComponentContext & Context)
```

AST с фрагментами · строки 1990–2054

```
1992 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevel::IncrementalRegisterComponents())
1993 Объявляет — const int32 NumComponentsToUpdate = Context.GetIncrementalUpdateNumComponentsToUpdate();
1995 Если (OwningWorld)
1997   Вызывает OwningWorld->SetAllowDeferredPhysicsStateCreation(true)
2001 Цикл с условием — while (CurrentActorIndexForIncrementalUpdate < Actors.Num())
2003   Объявляет — AActor* Actor = Actors[CurrentActorIndexForIncrementalUpdate];
2004   Объявляет — bool bAllComponentsRegistered = true;
2005   Если (IsValid(Actor))
2007     Если (!Actor->HasActorRegisteredAllComponents() || GOptimizeActorRegistration == 0)
2009       Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
2010         Объявляет — FScopeCycleCounterUObject ContextScope(Actor);
2012       Если (!FActorPreRegistrationAccessor::HasPreRegisteredAllComponents(Actor))
2014         Вызывает Actor->PreRegisterAllComponents()
2016       Записывает в bAllComponentsRegistered значение Actor->IncrementalRegisterComponents(NumComponentsToUpdate, &Context)
2018     Ветка препроцессора — #if !UE_BUILD_SHIPPING
2019       Объявляет — else if (GOptimizeActorRegistration == 2)
2022       Вызывает Actor->ForEachComponent(false, [](UActorComponent* Component) { ensureMsgf(Component->IsRegistered() || !Component->bAutoRegister, TEXT("Component %s should be registered!"), *Component->GetPathName()); })
2030   Если (bAllComponentsRegistered)
2033     Операция — CurrentActorIndexForIncrementalUpdate++
2038   Если (NumComponentsToUpdate != 0)
2040     Выходит из ближайшего цикла или switch — break;
2044 Если (CurrentActorIndexForIncrementalUpdate >= Actors.Num())
2046   Если (Context.OnIncrementalRegisterComponentsDone())
2048     Записывает в CurrentActorIndexForIncrementalUpdate значение 0
2049     Возвращает true
2053 Возвращает false
```

<a id="sym-1331210"></a>

## ULevel::IncrementalRegisterComponents::__anone57b52501502

Source/Runtime/Engine/Private/Level.cpp, строка 2023 · function

```
ULevel::IncrementalRegisterComponents::__anone57b52501502(UActorComponent* Component)
```

Лямбда AST · строки 2023–2025

```
2022 Захват лямбды — []
2024 Вызывает ensureMsgf(Component->IsRegistered() || !Component->bAutoRegister, TEXT("Component %s should be registered!"), *Component->GetPathName())
```

<a id="sym-1331211"></a>

## ULevel::IncrementalRunConstructionScripts

Source/Runtime/Engine/Private/Level.cpp, строка 2057 · function

```
bool ULevel::IncrementalRunConstructionScripts(bool bProcessAllActors)
```

AST · строки 2057–2113

```
2060 Цикл с условием — while (CurrentActorIndexForIncrementalUpdate < Actors.Num())
2062   Объявляет — AActor* Actor = Actors[CurrentActorIndexForIncrementalUpdate];
2063   Операция — CurrentActorIndexForIncrementalUpdate++
2065   Если (Actor == nullptr || !IsValidChecked(Actor) || Actor->IsChildActor())
2067     Переходит к следующей итерации — continue;
2071   Если (Actor->IsChildActor())
2073     Переходит к следующей итерации — continue;
2076   Ветка препроцессора — #if WITH_EDITOR
2077     Если (DeferRunningConstructionScripts(Actor))
2079       Переходит к следующей итерации — continue;
2083   Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
2084     Объявляет — FScopeCycleCounterUObject ContextScope(Actor);
2090   Вызывает Actor->RerunConstructionScripts()
2094   Если (!bProcessAllActors)
2096     Выходит из ближайшего цикла или switch — break;
2100 Если (OwningWorld)
2102   Вызывает OwningWorld->SetAllowDeferredPhysicsStateCreation(false)
2105 Если (CurrentActorIndexForIncrementalUpdate >= Actors.Num())
2107   Записывает в CurrentActorIndexForIncrementalUpdate значение 0
2108   Вызывает bCachedHasStaticMeshCompilationPending.Reset()
2109   Записывает в bHasRerunConstructionScripts значение true
2110   Возвращает true
2112 Возвращает false
```

<a id="sym-1331212"></a>

## ULevel::IncrementalPreUnregisterComponents

Source/Runtime/Engine/Private/Level.cpp, строка 2116 · function

```
bool ULevel::IncrementalPreUnregisterComponents(FUnregisterComponentContext & Context)
```

AST · строки 2116–2160

```
2118 Объявляет — const bool bWaitForCompletion = Context.GetIncrementalRemoveTimeout().WillNeverExpire();
2120 Объявляет — auto ProcessPreUnregisteringComponents = [this, bWaitForCompletion]() { if (HasPreUnregisteringComponents()) { if (FPhysScene* PhysScene = OwningWorld->GetPhysicsScene()) { PhysScene->ProcessAsyncPhysicsStateJobs(bWaitForCompletion); } } };
2131 Вызывает check(OwningWorld)
2133 Объявляет — const UE::FTimeout& Timeout = Context.GetIncrementalRemoveTimeout();
2135 Цикл с условием — while (CurrentActorIndexForUnregisterComponents < Actors.Num())
2137   Объявляет — AActor* Actor = Actors[CurrentActorIndexForUnregisterComponents];
2138   Операция — CurrentActorIndexForUnregisterComponents++
2139   Если (IsValid(Actor))
2141     Вызывает FActorPreRegistrationAccessor::IncrementalPreUnregisterComponents(Actor)
2144   Если (Timeout.IsExpired())
2146     Выходит из ближайшего цикла или switch — break;
2151 Вызывает ProcessPreUnregisteringComponents()
2153 Если (!HasPreUnregisteringComponents() && (CurrentActorIndexForUnregisterComponents >= Actors.Num()))
2156   Записывает в CurrentActorIndexForUnregisterComponents значение 0
2157   Возвращает true
2159 Возвращает false
```

<a id="sym-1331213"></a>

## ULevel::IncrementalPreUnregisterComponents::__anone57b52501602

Source/Runtime/Engine/Private/Level.cpp, строка 2121 · function

```
ULevel::IncrementalPreUnregisterComponents::__anone57b52501602()
```

Лямбда AST · строки 2121–2129

```
2120 Захват лямбды — [this, bWaitForCompletion]
2122 Если (HasPreUnregisteringComponents())
2124   Если (FPhysScene* PhysScene = OwningWorld->GetPhysicsScene())
2126     Вызывает PhysScene->ProcessAsyncPhysicsStateJobs(bWaitForCompletion)
```

<a id="sym-1331214"></a>

## ULevel::IncrementalUnregisterComponents

Source/Runtime/Engine/Private/Level.cpp, строка 2162 · function

```
bool ULevel::IncrementalUnregisterComponents(int32 NumComponentsToUnregister,FUnregisterComponentContext * InContext)
```

AST · строки 2162–2271

```
2165 Объявляет — const bool bIncrementalUnregisterComponents = NumComponentsToUnregister != 0;
2166 Если (bIncrementalUnregisterComponents)
2169   Вызывает checkf(OwningWorld->IsGameWorld(), TEXT("Cannot call IncrementalUnregisterComponents with non 0 argument in the Editor/ commandlets."))
2172 Если (bIncrementalUnregisterComponentsCompleted)
2174   Вызывает check(IncrementalUnregisterComponentState == EIncrementalUnregisterComponentState::Init)
2175   Возвращает true
2178 Объявляет — auto IsDedicatedServer = [this]() { const ENetMode NetMode = OwningWorld->GetNetMode(); return NetMode == NM_DedicatedServer; };
2184 Объявляет — auto IncrementalUnregisterComponentsInternal = [this, NumComponentsToUnregister, bIncrementalUnregisterComponents]() { // Find next valid actor to process components unregistration int32 NumComponentsUnregistered = 0; while (CurrentActorIndexForUnregisterComponents < Actors.Num()) { AActor* Actor = Actors[CurrentActorIndexForUnregisterComponents]; if (Actor) { int32 NumComponents = Actor->GetComponents().Num(); NumComponentsUnregistered += NumComponents; const bool bForReregister = false; Actor->UnregisterAllComponents(bForReregister); // Also unregister the actor ticks at this point, this matches the call in IncrementalRegisterComponents Actor->RegisterAllActorTickFunctions(false, false); } CurrentActorIndexForUnregisterComponents++; if (bIncrementalUnregisterComponents && NumComponentsUnregistered > NumComponentsToUnregister) { break; } } if (CurrentActorIndexForUnregisterComponents >= Actors.Num()) { CurrentActorIndexForUnregisterComponents = 0; return true; } return false; };
2216 Объявляет — FUnregisterComponentContext LocalContext(OwningWorld);
2217 Объявляет — FUnregisterComponentContext& Context = InContext ? *InContext : LocalContext;
2218 Если (!bIncrementalUnregisterComponents)
2220   Вызывает Context.SetIncrementalRemoveTimeout(UE::FTimeout::Never())
2223 Объявляет — bool bAllowLoop;
2224 Тело цикла — do
2226   Записывает в bAllowLoop значение false
2227   Выбор ветви — switch (IncrementalUnregisterComponentState)
2229     Ветка EIncrementalUnregisterComponentState::Init
2236       Объявляет — const bool bIsPreUnregisterInitialComponentsAllowed = bIncrementalUnregisterComponents && (NumComponentsToUnregister != MAX_int32) && GAllowIncrementalPreUnregisterComponents && !IsDedicatedServer() && FPhysScene::SupportsAsyncPhysicsStateDestruction() && !OwningWorld->bRequestedBlockOnAsyncLoading && !OwningWorld->GetIsInBlockTillLevelStreamingCompleted();
2244       Вызывает check(!bIsPreUnregisterInitialComponentsAllowed || OwningWorld->IsGameWorld())
2245       Записывает в IncrementalUnregisterComponentState значение bIsPreUnregisterInitialComponentsAllowed ? EIncrementalUnregisterComponentState::PreUnregisterComponents : EIncrementalUnregisterComponentState::UnregisterComponents
2246       Записывает в bAllowLoop значение true
2248       Выходит из ближайшего цикла или switch — break;
2249     Ветка EIncrementalUnregisterComponentState::PreUnregisterComponents
2250       Если (IncrementalPreUnregisterComponents(Context))
2252         Записывает в IncrementalUnregisterComponentState значение EIncrementalUnregisterComponentState::UnregisterComponents
2253         Записывает в bAllowLoop значение true
2255       Выходит из ближайшего цикла или switch — break;
2256     Ветка EIncrementalUnregisterComponentState::UnregisterComponents
2257       Если (IncrementalUnregisterComponentsInternal())
2259         Записывает в IncrementalUnregisterComponentState значение EIncrementalUnregisterComponentState::Finalize
2260         Записывает в bAllowLoop значение true
2262       Выходит из ближайшего цикла или switch — break;
2263     Ветка EIncrementalUnregisterComponentState::Finalize
2264       Записывает в bIncrementalUnregisterComponentsCompleted значение true
2265       Записывает в IncrementalUnregisterComponentState значение EIncrementalUnregisterComponentState::Init
2266       Возвращает true
2224 Условие продолжения — (bAllowLoop)
2270 Возвращает false
```

<a id="sym-1331215"></a>

## ULevel::IncrementalUnregisterComponents::__anone57b52501702

Source/Runtime/Engine/Private/Level.cpp, строка 2179 · function

```
ULevel::IncrementalUnregisterComponents::__anone57b52501702()
```

Лямбда AST · строки 2179–2182

```
2178 Захват лямбды — [this]
2180 Объявляет — const ENetMode NetMode = OwningWorld->GetNetMode();
2181 Возвращает NetMode == NM_DedicatedServer
```

<a id="sym-1331216"></a>

## ULevel::IncrementalUnregisterComponents::__anone57b52501802

Source/Runtime/Engine/Private/Level.cpp, строка 2185 · function

```
ULevel::IncrementalUnregisterComponents::__anone57b52501802()
```

Лямбда AST · строки 2185–2214

```
2184 Захват лямбды — [this, NumComponentsToUnregister, bIncrementalUnregisterComponents]
2187 Объявляет — int32 NumComponentsUnregistered = 0;
2188 Цикл с условием — while (CurrentActorIndexForUnregisterComponents < Actors.Num())
2190   Объявляет — AActor* Actor = Actors[CurrentActorIndexForUnregisterComponents];
2191   Если (Actor)
2193     Объявляет — int32 NumComponents = Actor->GetComponents().Num();
2194     Обновляет NumComponentsUnregistered операцией += с NumComponents
2195     Объявляет — const bool bForReregister = false;
2196     Вызывает Actor->UnregisterAllComponents(bForReregister)
2199     Вызывает Actor->RegisterAllActorTickFunctions(false, false)
2201   Операция — CurrentActorIndexForUnregisterComponents++
2202   Если (bIncrementalUnregisterComponents && NumComponentsUnregistered > NumComponentsToUnregister)
2204     Выходит из ближайшего цикла или switch — break;
2208 Если (CurrentActorIndexForUnregisterComponents >= Actors.Num())
2210   Записывает в CurrentActorIndexForUnregisterComponents значение 0
2211   Возвращает true
2213 Возвращает false
```

<a id="sym-1331217"></a>

## ULevel::MarkLevelComponentsRenderStateDirty

Source/Runtime/Engine/Private/Level.cpp, строка 2273 · function

```
void ULevel::MarkLevelComponentsRenderStateDirty()
```

AST · строки 2273–2290

```
2275 Перебор — for (UModelComponent* ModelComponent : ModelComponents)
2277   Если (ModelComponent)
2279     Вызывает ModelComponent->MarkRenderStateDirty()
2283 Перебор — for (AActor* Actor : Actors)
2285   Если (Actor)
2287     Вызывает Actor->MarkComponentsRenderStateDirty()
```

<a id="sym-1331218"></a>

## ULevel::HasStaticMeshCompilationPending

Source/Runtime/Engine/Private/Level.cpp, строка 2294 · function

```
bool ULevel::HasStaticMeshCompilationPending()
```

AST · строки 2294–2317

```
2296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevel::HasStaticMeshCompilationPending)
2298 Объявляет — bool bHasStaticMeshCompilationPending = false;
2299 Вызывает ForEachObjectWithOuterBreakable( this, [&bHasStaticMeshCompilationPending](UObject* InObject) { if (UStaticMeshComponent* Component = Cast<UStaticMeshComponent>(InObject)) { if (Component->IsCompiling()) { bHasStaticMeshCompilationPending = true; return false; } } return true; } )
2316 Возвращает bHasStaticMeshCompilationPending
```

<a id="sym-1331219"></a>

## ULevel::HasStaticMeshCompilationPending::__anone57b52501902

Source/Runtime/Engine/Private/Level.cpp, строка 2302 · function

```
ULevel::HasStaticMeshCompilationPending::__anone57b52501902(UObject* InObject)
```

Лямбда AST · строки 2302–2313

```
2301 Захват лямбды — [&bHasStaticMeshCompilationPending]
2303 Если (UStaticMeshComponent* Component = Cast<UStaticMeshComponent>(InObject))
2305   Если (Component->IsCompiling())
2307     Записывает в bHasStaticMeshCompilationPending значение true
2308     Возвращает false
2312 Возвращает true
```

<a id="sym-1331220"></a>

## ULevel::DeferRunningConstructionScripts

Source/Runtime/Engine/Private/Level.cpp, строка 2319 · function

```
bool ULevel::DeferRunningConstructionScripts(AActor * InActor)
```

AST · строки 2319–2340

```
2325 Если (FStaticMeshCompilingManager::Get().GetNumRemainingMeshes() && InActor->HasNonTrivialUserConstructionScript())
2328   Если (!bCachedHasStaticMeshCompilationPending.IsSet())
2330     Записывает в bCachedHasStaticMeshCompilationPending значение HasStaticMeshCompilationPending()
2333   Если (bCachedHasStaticMeshCompilationPending.GetValue())
2335     Вызывает FActorDeferredScriptManager::Get().AddActor(InActor)
2336     Возвращает true
2339 Возвращает false
```

<a id="sym-1331221"></a>

## ULevel::CreateModelComponents

Source/Runtime/Engine/Private/Level.cpp, строка 2342 · function

```
void ULevel::CreateModelComponents()
```

AST с фрагментами · строки 2342–2595

```
2344 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevel::CreateModelComponents)
2346 Объявляет — FScopedSlowTask SlowTask(10);
2347 Вызывает SlowTask.MakeDialogDelayed(3.0f)
2349 Вызывает SlowTask.EnterProgressFrame(4)
2351 Записывает в Model->InvalidSurfaces значение false
2354 Если (Model->MaterialIndexBuffers.Num())
2357   Вызывает FlushRenderingCommands()
2360   Вызывает Model->MaterialIndexBuffers.Empty()
2363 Операция — struct FNodeIndices { TArray<uint16> Nodes; TSet<uint16> UniqueNodes; FNodeIndices() { Nodes.Reserve(16); UniqueNodes.Reserve(16); } void AddUnique(uint16 Index) { if (!UniqueNodes.Contains(Index)) { Nodes.Add(Index); UniqueNodes.Add(Index); } } }
2384 Объявляет — TMap< FModelComponentKey, FNodeIndices > ModelComponentMap;
2387 Объявляет — FScopedSlowTask InnerTask(Model->Nodes.Num());
2388 Вызывает InnerTask.MakeDialogDelayed(3.0f)
2391 Цикл — for (int32 NodeIndex = 0; NodeIndex < Model->Nodes.Num(); NodeIndex++)
2393   Вызывает InnerTask.EnterProgressFrame(1)
2395   Объявляет — FBspNode& Node = Model->Nodes[NodeIndex];
2396   Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
2398   Если (Node.NumVertices > 0)
2401     Объявляет — FBox NodeBounds(ForceInit);
2402     Цикл — for (int32 VertexIndex = 0; VertexIndex < Node.NumVertices; VertexIndex++)
2404       Обновляет NodeBounds операцией += с (FVector)Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex]
2408     Операция — #define MODEL_GRID_SIZE_XY 2048.0f
2409     Операция — #define MODEL_GRID_SIZE_Z 4096.0f
2410     Объявляет — FModelComponentKey Key;
2411     Вызывает check(OwningWorld)
2412     Если (OwningWorld->GetWorldSettings()->bMinimizeBSPSections)
2414       Записывает в Key.X значение 0
2415       Записывает в Key.Y значение 0
2416       Записывает в Key.Z значение 0
2418     Иначе
2420       Записывает в Key.X значение FMath::FloorToInt(NodeBounds.GetCenter().X / MODEL_GRID_SIZE_XY)
2421       Записывает в Key.Y значение FMath::FloorToInt(NodeBounds.GetCenter().Y / MODEL_GRID_SIZE_XY)
2422       Записывает в Key.Z значение FMath::FloorToInt(NodeBounds.GetCenter().Z / MODEL_GRID_SIZE_Z)
2425     Записывает в Key.MaskedPolyFlags значение 0
2428     Объявляет — FNodeIndices* ComponentNodes = ModelComponentMap.Find(Key);
2429     Если (!ComponentNodes)
2432       Записывает в ComponentNodes значение &ModelComponentMap.Add(Key)
2436     Вызывает ComponentNodes->AddUnique(NodeIndex)
2438   Иначе
2441     Записывает в Node.ComponentIndex значение 0
2447 Цикл — for (TMap< FModelComponentKey, FNodeIndices >::TConstIterator It(ModelComponentMap); It; ++It)
2449   Объявляет — const FModelComponentKey& Key = It.Key();
2450   Объявляет — const TArray<uint16>& Nodes = It.Value().Nodes;
2452   Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
2454     Записывает в Model->Nodes[Nodes[NodeIndex]].ComponentIndex значение ModelComponents.Num()
2455     Записывает в Model->Nodes[Nodes[NodeIndex]].ComponentNodeIndex значение NodeIndex
2458   Объявляет — UModelComponent* ModelComponent = NewObject<UModelComponent>(this);
2459   Вызывает ModelComponent->InitializeModelComponent(Model, ModelComponents.Num(), Key.MaskedPolyFlags, Nodes)
2460   Вызывает ModelComponents.Add(ModelComponent)
2462   Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
2464     Записывает в Model->Nodes[Nodes[NodeIndex]].ComponentElementIndex значение INDEX_NONE
2466     Объявляет — const uint16 Node = Nodes[NodeIndex];
2467     Объявляет — const TIndirectArray<FModelElement>& Elements = ModelComponent->GetElements();
2468     Цикл — for( int32 ElementIndex=0; ElementIndex<Elements.Num(); ElementIndex++ )
2470       Если ( Elements[ElementIndex].Nodes.Find( Node ) != INDEX_NONE )
2472         Записывает в Model->Nodes[Nodes[NodeIndex]].ComponentElementIndex значение ElementIndex
2473         Выходит из ближайшего цикла или switch — break;
2480 Записывает в Model->NumIncompleteNodeGroups значение 0
2481 Вызывает Model->CachedMappings.Empty()
2483 Вызывает SlowTask.EnterProgressFrame(4)
2486 Если ( ModelComponents.Num() )
2488   Вызывает check( OwningWorld )
2491   Объявляет — TArray<ULightComponentBase*> Lights;
2493   Цикл — for(TObjectIterator<ULightComponent> LightIt;LightIt;++LightIt)
2495     Объявляет — ULightComponent* const Light = *LightIt;
2496     Объявляет — const bool bLightIsInWorld = IsValid(Light->GetOwner()) && OwningWorld->ContainsActor(Light->GetOwner());
2497     Если (bLightIsInWorld && (Light->HasStaticLighting() || Light->HasStaticShadowing()))
2500       Вызывает Light->ValidateLightGUIDs()
2503       Вызывает Lights.Add(Light)
2514   Вызывает Model->GroupAllNodes(this, Lights)
2517   Цикл — for (TMap<int32, FNodeGroup*>::TIterator It(Model->NodeGroups); It; ++It)
2519     Объявляет — FNodeGroup* NodeGroup = It.Value();
2521     Если (NodeGroup->Nodes.Num())
2525       Объявляет — UModelComponent* SomeModelComponent = ModelComponents[Model->Nodes[NodeGroup->Nodes[0]].ComponentIndex];
2526       Объявляет — int32 SurfaceIndex = Model->Nodes[NodeGroup->Nodes[0]].iSurf;
2529       Вызывает SomeModelComponent->GetSurfaceLightMapResolution(SurfaceIndex, true, NodeGroup->SizeX, NodeGroup->SizeY, NodeGroup->WorldToMap, &NodeGroup->Nodes)
2530       Записывает в NodeGroup->MapToWorld значение NodeGroup->WorldToMap.InverseFast()
2533       Вызывает NodeGroup->BoundingBox.Init()
2535       Цикл — for(int32 NodeIndex = 0;NodeIndex < NodeGroup->Nodes.Num();NodeIndex++)
2537         Объявляет — const FBspNode& Node = Model->Nodes[NodeGroup->Nodes[NodeIndex]];
2538         Объявляет — const FBspSurf& NodeSurf = Model->Surfs[Node.iSurf];
2539         Объявляет — const FVector& TextureBase = (FVector)Model->Points[NodeSurf.pBase];
2540         Объявляет — const FVector& TextureX = (FVector)Model->Vectors[NodeSurf.vTextureU];
2541         Объявляет — const FVector& TextureY = (FVector)Model->Vectors[NodeSurf.vTextureV];
2542         Объявляет — const int32 BaseVertexIndex = NodeGroup->Vertices.Num();
2544         Объявляет — FVector NodeTangentX = (FVector)Model->Vectors[NodeSurf.vTextureU].GetSafeNormal();
2545         Объявляет — FVector NodeTangentY = (FVector)Model->Vectors[NodeSurf.vTextureV].GetSafeNormal();
2546         Объявляет — FVector NodeTangentZ = (FVector)Model->Vectors[NodeSurf.vNormal].GetSafeNormal();
2549         Цикл — for(uint32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
2551           Объявляет — FVert& Vert = Model->Verts[Node.iVertPool + VertexIndex];
2552           Объявляет — const FVector VertexWorldPosition = (FVector)Model->Points[Vert.pVertex];
2554           Объявляет — FStaticLightingVertex* DestVertex = new(NodeGroup->Vertices) FStaticLightingVertex;
2555           Записывает в DestVertex->WorldPosition значение VertexWorldPosition
2556           Записывает в DestVertex->TextureCoordinates[0].X значение ((VertexWorldPosition - TextureBase) | TextureX) / 128.0f
2557           Записывает в DestVertex->TextureCoordinates[0].Y значение ((VertexWorldPosition - TextureBase) | TextureY) / 128.0f
2558           Записывает в DestVertex->TextureCoordinates[1].X значение NodeGroup->WorldToMap.TransformPosition(VertexWorldPosition).X
2559           Записывает в DestVertex->TextureCoordinates[1].Y значение NodeGroup->WorldToMap.TransformPosition(VertexWorldPosition).Y
2560           Записывает в DestVertex->WorldTangentX значение NodeTangentX
2561           Записывает в DestVertex->WorldTangentY значение NodeTangentY
2562           Записывает в DestVertex->WorldTangentZ значение NodeTangentZ
2565           Записывает в Vert.ShadowTexCoord значение FVector2f(DestVertex->TextureCoordinates[1])
2568           Обновляет NodeGroup->BoundingBox операцией += с VertexWorldPosition
2572         Цикл — for(uint32 VertexIndex = 2;VertexIndex < Node.NumVertices;VertexIndex++)
2574           Вызывает NodeGroup->TriangleVertexIndices.Add(BaseVertexIndex + 0)
2575           Вызывает NodeGroup->TriangleVertexIndices.Add(BaseVertexIndex + VertexIndex)
2576           Вызывает NodeGroup->TriangleVertexIndices.Add(BaseVertexIndex + VertexIndex - 1)
2579           Вызывает NodeGroup->TriangleSurfaceMap.Add(Node.iSurf)
2585 Вызывает Model->UpdateVertices()
2587 Вызывает SlowTask.EnterProgressFrame(2)
2589 Цикл — for (int32 UpdateCompIdx = 0; UpdateCompIdx < ModelComponents.Num(); UpdateCompIdx++)
2591   Объявляет — UModelComponent* ModelComp = ModelComponents[UpdateCompIdx];
2592   Вызывает ModelComp->GenerateElements(true)
2593   Вызывает ModelComp->InvalidateCollisionData()
```

<a id="sym-1331222"></a>

## ULevel::CreateModelComponents::FNodeIndices::FNodeIndices

Source/Runtime/Engine/Private/Level.cpp, строка 2368 · function

```
ULevel::CreateModelComponents::FNodeIndices::FNodeIndices()
```

AST · строки 2368–2372

```
2370 Вызывает Nodes.Reserve(16)
2371 Вызывает UniqueNodes.Reserve(16)
```

<a id="sym-1331223"></a>

## ULevel::CreateModelComponents::FNodeIndices::AddUnique

Source/Runtime/Engine/Private/Level.cpp, строка 2374 · function

```
void ULevel::CreateModelComponents::FNodeIndices::AddUnique(uint16 Index)
```

AST · строки 2374–2381

```
2376 Если (!UniqueNodes.Contains(Index))
2378   Вызывает Nodes.Add(Index)
2379   Вызывает UniqueNodes.Add(Index)
```

<a id="sym-1331224"></a>

## ULevel::InitializeTextureStreamingContainer

Source/Runtime/Engine/Private/Level.cpp, строка 2597 · function

```
void ULevel::InitializeTextureStreamingContainer(uint32 InPackedTextureStreamingQualityLevelFeatureLevel)
```

AST · строки 2597–2605

```
2599 Записывает в PackedTextureStreamingQualityLevelFeatureLevel значение InPackedTextureStreamingQualityLevelFeatureLevel
2600 Записывает в bTextureStreamingRotationChanged значение false
2601 Вызывает StreamingTextureGuids.Empty()
2602 Вызывает StreamingTextures.Empty()
2603 Вызывает TextureStreamingResourceGuids.Empty()
2604 Записывает в NumTextureStreamingDirtyResources значение 0
```

<a id="sym-1331225"></a>

## ULevel::RegisterStreamableTexture

Source/Runtime/Engine/Private/Level.cpp, строка 2607 · function

```
uint16 ULevel::RegisterStreamableTexture(UTexture * InTexture)
```

AST · строки 2607–2631

```
2609 Если (InTexture->LevelIndex == INDEX_NONE)
2612   Объявляет — int32 ExistingTextureIndex = StreamingTextureGuids.Find(InTexture->GetLightingGuid());
2613   Если (ExistingTextureIndex != INDEX_NONE)
2615     Вызывает check(StreamingTextures.IsValidIndex(ExistingTextureIndex))
2617     Объявляет — int32 Index = StreamingTextures.Find(*InTexture->GetPathName());
2618     Вызывает check(Index == INDEX_NONE)
2619     Вызывает UE_LOGF(LogLevel, Warning, "Another streamable texture %ls was already registered with the same guid. Texture %ls needs to be resaved.", *StreamingTextures[ExistingTextureIndex].ToString(), *InTexture->GetPathName())
2620     Вызывает InTexture->Modify()
2621     Вызывает InTexture->SetLightingGuid()
2624   Объявляет — uint16 RegisteredIndex = RegisterStreamableTexture(InTexture->GetPathName(), InTexture->GetLightingGuid());
2625   Вызывает check(RegisteredIndex != InvalidRegisteredStreamableTexture)
2626   Записывает в InTexture->LevelIndex значение (int32)RegisteredIndex
2628 Вызывает check(StreamingTextureGuids.IsValidIndex(InTexture->LevelIndex))
2629 Вызывает check(StreamingTextureGuids[InTexture->LevelIndex] == InTexture->GetLightingGuid())
2630 Возвращает (uint16)InTexture->LevelIndex
```

<a id="sym-1331226"></a>

## ULevel::RegisterStreamableTexture

Source/Runtime/Engine/Private/Level.cpp, строка 2633 · function

```
uint16 ULevel::RegisterStreamableTexture(const FString & InTextureName,const FGuid & InTextureGuid)
```

AST · строки 2633–2655

```
2635 Вызывает check(StreamingTextures.Num() == StreamingTextureGuids.Num())
2636 Объявляет — const int32 TextureNameIndex = StreamingTextures.Find(FName(InTextureName));
2637 Объявляет — const int32 TextureGuidIndex = StreamingTextureGuids.Find(InTextureGuid);
2638 Если (TextureNameIndex != TextureGuidIndex)
2640   Вызывает UE_CLOGF(TextureNameIndex != INDEX_NONE, LogLevel, Warning, "Failed to register streamable texture Name = %ls Guid = %ls: An entry already exists for this Name with a different Guid = %ls. Consider rebuilding texture streaming.", *InTextureName, *InTextureGuid.ToString(), *StreamingTextureGuids[TextureNameIndex].ToString())
2641   Вызывает UE_CLOGF(TextureGuidIndex != INDEX_NONE, LogLevel, Warning, "Failed to register streamable texture Name = %ls Guid = %ls: An entry already exists for this Guid with a different Name = %ls. Consider modifying & resaving one of these textures (will change its guid) and rebuilding texture streaming.", *InTextureName, *InTextureGuid.ToString(), *StreamingTextures[TextureGuidIndex].ToString())
2642   Возвращает InvalidRegisteredStreamableTexture
2644 Иначе
2644   Если (TextureNameIndex != INDEX_NONE)
2646     Возвращает TextureNameIndex
2648   Иначе
2650     Объявляет — uint16 Index = StreamingTextureGuids.Add(InTextureGuid);
2651     Вызывает StreamingTextures.Add(FName(*InTextureName))
2652     Вызывает check(StreamingTextures.Num() == StreamingTextureGuids.Num())
2653     Возвращает Index
```

<a id="sym-1331227"></a>

## ULevel::UpdateModelComponents

Source/Runtime/Engine/Private/Level.cpp, строка 2659 · function

```
void ULevel::UpdateModelComponents()
```

AST · строки 2659–2701

```
2662 Если (!ModelComponents.Num())
2664   Ветка препроцессора — #if WITH_EDITOR
2665     Вызывает CreateModelComponents()
2668 Иначе
2670   Цикл — for(int32 ComponentIndex = 0;ComponentIndex < ModelComponents.Num();ComponentIndex++)
2672     Если (ModelComponents[ComponentIndex] && ModelComponents[ComponentIndex]->IsRegistered())
2674       Вызывает ModelComponents[ComponentIndex]->UnregisterComponent()
2680 Цикл — for(TMap<UMaterialInterface*,TUniquePtr<FRawIndexBuffer16or32> >::TIterator IndexBufferIt(Model->MaterialIndexBuffers); IndexBufferIt; ++IndexBufferIt)
2684   Вызывает BeginInitResource(IndexBufferIt->Value.Get())
2687 Если (ModelComponents.Num() > 0)
2689   Вызывает check( OwningWorld )
2691   Цикл — for(int32 ComponentIndex = 0;ComponentIndex < ModelComponents.Num();ComponentIndex++)
2693     Если (ModelComponents[ComponentIndex])
2695       Вызывает ModelComponents[ComponentIndex]->RegisterComponentWithWorld(OwningWorld)
2700 Записывает в Model->bInvalidForStaticLighting значение true
```

<a id="sym-1331228"></a>

## ULevel::PreEditUndo

Source/Runtime/Engine/Private/Level.cpp, строка 2704 · function

```
void ULevel::PreEditUndo()
```

AST · строки 2704–2732

```
2708 Если (!IsUsingExternalActors())
2710   Вызывает Super::PreEditUndo()
2714 Цикл — for(int32 ComponentIndex = 0;ComponentIndex < ModelComponents.Num();ComponentIndex++)
2716   Если (ModelComponents[ComponentIndex])
2718     Вызывает ModelComponents[ComponentIndex]->UnregisterComponent()
2723 Вызывает Model->BeginReleaseResources()
2724 Вызывает Model->ReleaseResourcesFence.Wait()
2726 Вызывает ReleaseRenderingResources()
2729 Вызывает FlushRenderingCommands()
2731 Записывает в ABrush::GGeometryRebuildCause значение TEXT("Undo")
```

<a id="sym-1331229"></a>

## ULevel::PostEditUndo

Source/Runtime/Engine/Private/Level.cpp, строка 2735 · function

```
void ULevel::PostEditUndo()
```

AST · строки 2735–2785

```
2737 Вызывает Super::PostEditUndo()
2739 Вызывает Model->UpdateVertices()
2741 Вызывает UpdateModelComponents()
2743 Записывает в ABrush::GGeometryRebuildCause значение nullptr
2746 Если (OwningWorld)
2748   Объявляет — bool bIsStreamingLevelVisible = false;
2749   Если (OwningWorld->PersistentLevel == this)
2751     Записывает в bIsStreamingLevelVisible значение FLevelUtils::IsLevelVisible(OwningWorld->PersistentLevel)
2753   Иначе
2755     Если (const ULevelStreaming* StreamingLevel = ULevelStreaming::FindStreamingLevel(this))
2757       Записывает в bIsStreamingLevelVisible значение FLevelUtils::IsStreamingLevelVisibleInEditor(StreamingLevel)
2761   Если (bIsStreamingLevelVisible)
2763     Вызывает InitializeRenderingResources()
2768     Вызывает MarkLevelComponentsRenderStateDirty()
2774 Объявляет — TSet<AActor*> ActorsSet(ObjectPtrDecay(Actors));
2775 Вызывает ForEachObjectWithOuter(this, [&ActorsSet, this](UObject* InnerObject) { AActor* InnerActor = Cast<AActor>(InnerObject); if (InnerActor && !ActorsSet.Contains(InnerActor)) { Actors.Add(InnerActor); } }, EGetObjectsFlags::None, /*ExclusionFlags*/ RF_NoFlags, /* InternalExclusionFlags */ EInternalObjectFlags::Garbage)
2784 Вызывает MarkLevelBoundsDirty()
```

<a id="sym-1331230"></a>

## ULevel::PostEditUndo::__anone57b52501a02

Source/Runtime/Engine/Private/Level.cpp, строка 2776 · function

```
ULevel::PostEditUndo::__anone57b52501a02(UObject* InnerObject)
```

Лямбда AST · строки 2776–2782

```
2775 Захват лямбды — [&ActorsSet, this]
2777 Объявляет — AActor* InnerActor = Cast<AActor>(InnerObject);
2778 Если (InnerActor && !ActorsSet.Contains(InnerActor))
2780   Вызывает Actors.Add(InnerActor)
```

<a id="sym-1331231"></a>

## ULevel::PostEditChangeProperty

Source/Runtime/Engine/Private/Level.cpp, строка 2787 · function

```
void ULevel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2787–2808

```
2789 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2791 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
2792 Объявляет — const FString PropertyName = PropertyThatChanged ? PropertyThatChanged->GetName() : TEXT("");
2794 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(ULevel, MapBuildData))
2797   Вызывает ReleaseRenderingResources()
2798   Вызывает InitializeRenderingResources()
2801 Перебор — for (UAssetUserData* Datum : AssetUserData)
2803   Если (Datum != nullptr)
2805     Вызывает Datum->PostEditChangeOwner(PropertyChangedEvent)
```

<a id="sym-1331232"></a>

## ULevel::GetCookPackageName

Source/Runtime/Engine/Private/Level.cpp, строка 2810 · function

```
FName ULevel::GetCookPackageName() const
```

AST · строки 2810–2814

```
2812 Объявляет — UWorldPartitionRuntimeCell* Cell = WorldPartitionRuntimeCell.Get();
2813 Возвращает Cell ? Cell->GetCookPackageName() : NAME_None
```

<a id="sym-1331233"></a>

## ULevel::MarkLevelBoundsDirty

Source/Runtime/Engine/Private/Level.cpp, строка 2818 · function

```
void ULevel::MarkLevelBoundsDirty()
```

AST · строки 2818–2826

```
2820 Ветка препроцессора — #if WITH_EDITOR
2821   Если (LevelBoundsActor.IsValid())
2823     Вызывает LevelBoundsActor->MarkLevelBoundsDirty()
```

<a id="sym-1331234"></a>

## LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry

Source/Runtime/Engine/Private/Level.cpp, строка 2831 · function

```
bool LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(FName LevelPackage,TFunctionRef<bool (const FAssetData & Asset)> Func)
```

AST · строки 2831–2852

```
2833 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
2837 Вызывает AssetRegistry.ScanSynchronous({ }, { LevelPackage.ToString()}, UE::AssetRegistry::EScanFlags::IgnoreInvalidPathWarning)
2839 Объявляет — TArray<FAssetData> LevelPackageAssets;
2840 Вызывает AssetRegistry.GetAssetsByPackageName(LevelPackage, LevelPackageAssets, true)
2842 Перебор — for (const FAssetData& Asset : LevelPackageAssets)
2844   Объявляет — static const FTopLevelAssetPath WorldClassPathName(TEXT("/Script/Engine"), TEXT("World"));
2845   Если (Asset.AssetClassPath == WorldClassPathName)
2847     Возвращает Func(Asset)
2851 Возвращает false
```

<a id="sym-1331235"></a>

## LevelAssetRegistryHelper::ScanLevelAssets

Source/Runtime/Engine/Private/Level.cpp, строка 2854 · function

```
void LevelAssetRegistryHelper::ScanLevelAssets(const FString & LevelPackage)
```

AST · строки 2854–2863

```
2856 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
2857 Вызывает AssetRegistry.ScanModifiedAssetFiles({ LevelPackage })
2859 Если (ULevel::GetIsLevelUsingExternalActorsFromPackage(FName(*LevelPackage)))
2861   Вызывает AssetRegistry.ScanPathsSynchronous( ULevel::GetExternalObjectsPaths(LevelPackage), /*bForceRescan=*/true)
```

<a id="sym-1331236"></a>

## ULevel::GetIsLevelPartitionedFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 2866 · function

```
bool ULevel::GetIsLevelPartitionedFromAsset(const FAssetData & Asset)
```

AST · строки 2866–2876

```
2868 Объявляет — FString LevelIsPartitionedStr;
2869 Объявляет — static const FName NAME_LevelIsPartitioned("LevelIsPartitioned");
2870 Если (Asset.GetTagValue(NAME_LevelIsPartitioned, LevelIsPartitionedStr))
2872   Вызывает check(LevelIsPartitionedStr == TEXT("1"))
2873   Возвращает true
2875 Возвращает false
```

<a id="sym-1331237"></a>

## ULevel::GetIsLevelPartitionedFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 2878 · function

```
bool ULevel::GetIsLevelPartitionedFromPackage(FName LevelPackage)
```

AST · строки 2878–2884

```
2880 Возвращает LevelPackage.IsNone() ? false : LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [](const FAssetData& Asset) { return GetIsLevelPartitionedFromAsset(Asset); })
```

<a id="sym-1331238"></a>

## ULevel::GetIsLevelPartitionedFromPackage::__anone57b52501b02

Source/Runtime/Engine/Private/Level.cpp, строка 2881 · function

```
ULevel::GetIsLevelPartitionedFromPackage::__anone57b52501b02(const FAssetData& Asset)
```

Лямбда AST · строки 2881–2883

```
2880 Захват лямбды — []
2882 Возвращает GetIsLevelPartitionedFromAsset(Asset)
```

<a id="sym-1331239"></a>

## ULevel::GetIsLevelUsingExternalActorsFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 2886 · function

```
bool ULevel::GetIsLevelUsingExternalActorsFromAsset(const FAssetData & Asset)
```

AST · строки 2886–2896

```
2888 Объявляет — FString LevelIsUsingExternalActorsStr;
2889 Объявляет — static const FName NAME_LevelIsUsingExternalActors("LevelIsUsingExternalActors");
2890 Если (Asset.GetTagValue(NAME_LevelIsUsingExternalActors, LevelIsUsingExternalActorsStr))
2892   Вызывает check(LevelIsUsingExternalActorsStr == TEXT("1"))
2893   Возвращает true
2895 Возвращает false
```

<a id="sym-1331240"></a>

## ULevel::GetIsLevelUsingExternalActorsFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 2898 · function

```
bool ULevel::GetIsLevelUsingExternalActorsFromPackage(FName LevelPackage)
```

AST · строки 2898–2904

```
2900 Возвращает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [](const FAssetData& Asset) { return GetIsLevelUsingExternalActorsFromAsset(Asset); })
```

<a id="sym-1331241"></a>

## ULevel::GetIsLevelUsingExternalActorsFromPackage::__anone57b52501c02

Source/Runtime/Engine/Private/Level.cpp, строка 2901 · function

```
ULevel::GetIsLevelUsingExternalActorsFromPackage::__anone57b52501c02(const FAssetData& Asset)
```

Лямбда AST · строки 2901–2903

```
2900 Захват лямбды — []
2902 Возвращает GetIsLevelUsingExternalActorsFromAsset(Asset)
```

<a id="sym-1331242"></a>

## ULevel::GetIsLevelUsingActorsDescsFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 2906 · function

```
bool ULevel::GetIsLevelUsingActorsDescsFromAsset(const FAssetData & Asset)
```

AST · строки 2906–2915

```
2908 Объявляет — FString ActorsMetaDataStr;
2909 Объявляет — static FName NAME_ActorsMetaData("ActorsMetaData");
2910 Если (Asset.GetTagValue(NAME_ActorsMetaData, ActorsMetaDataStr))
2912   Возвращает true
2914 Возвращает false
```

<a id="sym-1331243"></a>

## ULevel::GetIsLevelUsingActorsDescsFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 2917 · function

```
bool ULevel::GetIsLevelUsingActorsDescsFromPackage(FName LevelPackage)
```

AST · строки 2917–2923

```
2919 Возвращает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [](const FAssetData& Asset) { return GetIsLevelUsingActorsDescsFromAsset(Asset); })
```

<a id="sym-1331244"></a>

## ULevel::GetIsLevelUsingActorsDescsFromPackage::__anone57b52501d02

Source/Runtime/Engine/Private/Level.cpp, строка 2920 · function

```
ULevel::GetIsLevelUsingActorsDescsFromPackage::__anone57b52501d02(const FAssetData& Asset)
```

Лямбда AST · строки 2920–2922

```
2919 Захват лямбды — []
2921 Возвращает GetIsLevelUsingActorsDescsFromAsset(Asset)
```

<a id="sym-1331245"></a>

## ULevel::GetIsUsingActorFoldersFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 2925 · function

```
bool ULevel::GetIsUsingActorFoldersFromAsset(const FAssetData & Asset)
```

AST · строки 2925–2935

```
2927 Объявляет — FString LevelIsUsingActorFoldersStr;
2928 Объявляет — static const FName NAME_LevelIsUsingActorFolders("LevelIsUsingActorFolders");
2929 Если (Asset.GetTagValue(NAME_LevelIsUsingActorFolders, LevelIsUsingActorFoldersStr))
2931   Вызывает check(LevelIsUsingActorFoldersStr == TEXT("1"))
2932   Возвращает true
2934 Возвращает false
```

<a id="sym-1331246"></a>

## ULevel::GetIsUsingActorFoldersFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 2937 · function

```
bool ULevel::GetIsUsingActorFoldersFromPackage(FName LevelPackage)
```

AST · строки 2937–2943

```
2939 Возвращает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [](const FAssetData& Asset) { return GetIsUsingActorFoldersFromAsset(Asset); })
```

<a id="sym-1331247"></a>

## ULevel::GetIsUsingActorFoldersFromPackage::__anone57b52501e02

Source/Runtime/Engine/Private/Level.cpp, строка 2940 · function

```
ULevel::GetIsUsingActorFoldersFromPackage::__anone57b52501e02(const FAssetData& Asset)
```

Лямбда AST · строки 2940–2942

```
2939 Захват лямбды — []
2941 Возвращает GetIsUsingActorFoldersFromAsset(Asset)
```

<a id="sym-1331248"></a>

## ULevel::GetIsStreamingDisabledFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 2945 · function

```
bool ULevel::GetIsStreamingDisabledFromAsset(const FAssetData & Asset)
```

AST · строки 2945–2955

```
2947 Объявляет — FString LevelHasStreamingDisabledStr;
2948 Объявляет — static const FName NAME_LevelHasStreamingDisabled("LevelHasStreamingDisabled");
2949 Если (Asset.GetTagValue(NAME_LevelHasStreamingDisabled, LevelHasStreamingDisabledStr))
2951   Вызывает check(LevelHasStreamingDisabledStr == TEXT("1"))
2952   Возвращает true
2954 Возвращает false
```

<a id="sym-1331249"></a>

## ULevel::GetWorldExternalActorsReferencesFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 2957 · function

```
bool ULevel::GetWorldExternalActorsReferencesFromAsset(const FAssetData & Asset,TArray<FGuid> & OutWorldExternalActorsReferences)
```

AST · строки 2957–2971

```
2959 Объявляет — FString WorldExternalActorsReferencesStr;
2960 Объявляет — static const FName NAME_WorldExternalActorsReferences("WorldExternalActorsReferences");
2961 Если (Asset.GetTagValue(NAME_WorldExternalActorsReferences, WorldExternalActorsReferencesStr))
2963   Объявляет — TArray<FString> WorldReferencesStr;
2964   Если (WorldExternalActorsReferencesStr.ParseIntoArray(WorldReferencesStr, TEXT(",")))
2966     Вызывает Algo::Transform(WorldReferencesStr, OutWorldExternalActorsReferences, [](const FString& GuidStr) { return FGuid(GuidStr); })
2967     Возвращает true
2970 Возвращает false
```

<a id="sym-1331250"></a>

## ULevel::GetWorldExternalActorsReferencesFromAsset::__anone57b52501f02

Source/Runtime/Engine/Private/Level.cpp, строка 2966 · function

```
ULevel::GetWorldExternalActorsReferencesFromAsset::__anone57b52501f02(const FString& GuidStr)
```

Лямбда AST · строки 2966–2966

```
2966 Захват лямбды — []
2966 Возвращает FGuid(GuidStr)
```

<a id="sym-1331251"></a>

## ULevel::GetIsStreamingDisabledFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 2973 · function

```
bool ULevel::GetIsStreamingDisabledFromPackage(FName LevelPackage)
```

AST · строки 2973–2979

```
2975 Возвращает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [](const FAssetData& Asset) { return GetIsStreamingDisabledFromAsset(Asset); })
```

<a id="sym-1331252"></a>

## ULevel::GetIsStreamingDisabledFromPackage::__anone57b52502002

Source/Runtime/Engine/Private/Level.cpp, строка 2976 · function

```
ULevel::GetIsStreamingDisabledFromPackage::__anone57b52502002(const FAssetData& Asset)
```

Лямбда AST · строки 2976–2978

```
2975 Захват лямбды — []
2977 Возвращает GetIsStreamingDisabledFromAsset(Asset)
```

<a id="sym-1331253"></a>

## ULevel::GetIsLevelCookedFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 2981 · function

```
bool ULevel::GetIsLevelCookedFromAsset(const FAssetData & Asset)
```

AST · строки 2981–2984

```
2983 Возвращает !!(Asset.PackageFlags & PKG_Cooked)
```

<a id="sym-1331254"></a>

## ULevel::GetIsLevelCookedFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 2986 · function

```
bool ULevel::GetIsLevelCookedFromPackage(FName LevelPackage)
```

AST · строки 2986–2992

```
2988 Возвращает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [](const FAssetData& Asset) { return GetIsLevelCookedFromAsset(Asset); })
```

<a id="sym-1331255"></a>

## ULevel::GetIsLevelCookedFromPackage::__anone57b52502102

Source/Runtime/Engine/Private/Level.cpp, строка 2989 · function

```
ULevel::GetIsLevelCookedFromPackage::__anone57b52502102(const FAssetData& Asset)
```

Лямбда AST · строки 2989–2991

```
2988 Захват лямбды — []
2990 Возвращает GetIsLevelCookedFromAsset(Asset)
```

<a id="sym-1331256"></a>

## ULevel::GetWorldExternalActorsReferencesFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 2994 · function

```
bool ULevel::GetWorldExternalActorsReferencesFromPackage(FName LevelPackage,TArray<FGuid> & OutWorldExternalActorsReferences)
```

AST · строки 2994–3000

```
2996 Возвращает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [&OutWorldExternalActorsReferences](const FAssetData& Asset) { return GetWorldExternalActorsReferencesFromAsset(Asset, OutWorldExternalActorsReferences); })
```

<a id="sym-1331257"></a>

## ULevel::GetWorldExternalActorsReferencesFromPackage::__anone57b52502202

Source/Runtime/Engine/Private/Level.cpp, строка 2997 · function

```
ULevel::GetWorldExternalActorsReferencesFromPackage::__anone57b52502202(const FAssetData& Asset)
```

Лямбда AST · строки 2997–2999

```
2996 Захват лямбды — [&OutWorldExternalActorsReferences]
2998 Возвращает GetWorldExternalActorsReferencesFromAsset(Asset, OutWorldExternalActorsReferences)
```

<a id="sym-1331258"></a>

## ULevel::GetLevelBoundsFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 3002 · function

```
bool ULevel::GetLevelBoundsFromAsset(const FAssetData & Asset,FBox & OutLevelBounds)
```

AST · строки 3002–3024

```
3004 Объявляет — FString LevelBoundsLocationStr;
3005 Объявляет — static const FName NAME_LevelBoundsLocation("LevelBoundsLocation");
3007 Объявляет — FString LevelBoundsExtentStr;
3008 Объявляет — static const FName NAME_LevelBoundsExtent("LevelBoundsExtent");
3010 Если (Asset.GetTagValue(NAME_LevelBoundsLocation, LevelBoundsLocationStr) && Asset.GetTagValue(NAME_LevelBoundsExtent, LevelBoundsExtentStr))
3013   Объявляет — FVector LevelBoundsLocation;
3014   Объявляет — FVector LevelBoundsExtent;
3015   Если (LevelBoundsLocation.InitFromCompactString(LevelBoundsLocationStr) && LevelBoundsExtent.InitFromCompactString(LevelBoundsExtentStr))
3018     Записывает в OutLevelBounds значение FBox(LevelBoundsLocation - LevelBoundsExtent, LevelBoundsLocation + LevelBoundsExtent)
3019     Возвращает true
3023 Возвращает false
```

<a id="sym-1331259"></a>

## ULevel::GetLevelBoundsFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 3026 · function

```
bool ULevel::GetLevelBoundsFromPackage(FName LevelPackage,FBox & OutLevelBounds)
```

AST · строки 3026–3032

```
3028 Возвращает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [&OutLevelBounds](const FAssetData& Asset) { return GetLevelBoundsFromAsset(Asset, OutLevelBounds); })
```

<a id="sym-1331260"></a>

## ULevel::GetLevelBoundsFromPackage::__anone57b52502302

Source/Runtime/Engine/Private/Level.cpp, строка 3029 · function

```
ULevel::GetLevelBoundsFromPackage::__anone57b52502302(const FAssetData& Asset)
```

Лямбда AST · строки 3029–3031

```
3028 Захват лямбды — [&OutLevelBounds]
3030 Возвращает GetLevelBoundsFromAsset(Asset, OutLevelBounds)
```

<a id="sym-1331261"></a>

## ULevel::GetLevelInstancePivotOffsetFromAsset

Source/Runtime/Engine/Private/Level.cpp, строка 3034 · function

```
FVector ULevel::GetLevelInstancePivotOffsetFromAsset(const FAssetData & Asset)
```

AST · строки 3034–3047

```
3036 Объявляет — static const FName NAME_LevelInstancePivotOffset("LevelInstancePivotOffset");
3037 Объявляет — FString LevelInstancePivotOffsetStr;
3038 Если (Asset.GetTagValue(NAME_LevelInstancePivotOffset, LevelInstancePivotOffsetStr))
3040   Объявляет — FVector LevelInstancePivotOffset;
3041   Если (LevelInstancePivotOffset.InitFromCompactString(LevelInstancePivotOffsetStr))
3043     Возвращает LevelInstancePivotOffset
3046 Возвращает FVector::ZeroVector
```

<a id="sym-1331262"></a>

## ULevel::GetLevelInstancePivotOffsetFromPackage

Source/Runtime/Engine/Private/Level.cpp, строка 3049 · function

```
FVector ULevel::GetLevelInstancePivotOffsetFromPackage(FName LevelPackage)
```

AST · строки 3049–3058

```
3051 Объявляет — FVector LevelInstancePivot = FVector::ZeroVector;
3052 Вызывает LevelAssetRegistryHelper::GetLevelInfoFromAssetRegistry(LevelPackage, [&LevelInstancePivot](const FAssetData& Asset) { LevelInstancePivot = GetLevelInstancePivotOffsetFromAsset(Asset); return true; })
3057 Возвращает LevelInstancePivot
```

<a id="sym-1331263"></a>

## ULevel::GetLevelInstancePivotOffsetFromPackage::__anone57b52502402

Source/Runtime/Engine/Private/Level.cpp, строка 3053 · function

```
ULevel::GetLevelInstancePivotOffsetFromPackage::__anone57b52502402(const FAssetData& Asset)
```

Лямбда AST · строки 3053–3056

```
3052 Захват лямбды — [&LevelInstancePivot]
3054 Записывает в LevelInstancePivot значение GetLevelInstancePivotOffsetFromAsset(Asset)
3055 Возвращает true
```

<a id="sym-1331264"></a>

## ULevel::GetPromptWhenAddingToLevelOutsideBounds

Source/Runtime/Engine/Private/Level.cpp, строка 3060 · function

```
bool ULevel::GetPromptWhenAddingToLevelOutsideBounds() const
```

AST · строки 3060–3063

```
3062 Возвращает !bIsPartitioned && bPromptWhenAddingToLevelOutsideBounds && GetDefault<ULevelEditorMiscSettings>()->bPromptWhenAddingToLevelOutsideBounds
```

<a id="sym-1331265"></a>

## ULevel::GetPromptWhenAddingToLevelBeforeCheckout

Source/Runtime/Engine/Private/Level.cpp, строка 3065 · function

```
bool ULevel::GetPromptWhenAddingToLevelBeforeCheckout() const
```

AST · строки 3065–3068

```
3067 Возвращает !bIsPartitioned && bPromptWhenAddingToLevelBeforeCheckout && GetDefault<ULevelEditorMiscSettings>()->bPromptWhenAddingToLevelBeforeCheckout
```

<a id="sym-1331266"></a>

## ULevel::InvalidateModelGeometry

Source/Runtime/Engine/Private/Level.cpp, строка 3071 · function

```
void ULevel::InvalidateModelGeometry()
```

AST · строки 3071–3090

```
3074 Вызывает Model->Modify(true)
3075 Вызывает Modify()
3078 Цикл — for(int32 ComponentIndex = 0;ComponentIndex < ModelComponents.Num();ComponentIndex++)
3080   Если (ModelComponents[ComponentIndex])
3082     Вызывает ModelComponents[ComponentIndex]->Modify()
3083     Вызывает ModelComponents[ComponentIndex]->UnregisterComponent()
3086 Вызывает ModelComponents.Empty()
3089 Вызывает Model->BeginReleaseResources()
```

<a id="sym-1331267"></a>

## ULevel::InvalidateModelSurface

Source/Runtime/Engine/Private/Level.cpp, строка 3093 · function

```
void ULevel::InvalidateModelSurface()
```

Выполняет присваивание Model->InvalidSurfaces из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3093–3096

```
3095 Записывает в Model->InvalidSurfaces значение true
```

<a id="sym-1331268"></a>

## ULevel::CommitModelSurfaces

Source/Runtime/Engine/Private/Level.cpp, строка 3098 · function

```
void ULevel::CommitModelSurfaces()
```

AST · строки 3098–3182

```
3100 Если (Model->InvalidSurfaces)
3102   Если (!Model->bOnlyRebuildMaterialIndexBuffers)
3105     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ModelComponents.Num(); ComponentIndex++)
3107       Если (ModelComponents[ComponentIndex] && ModelComponents[ComponentIndex]->IsRegistered())
3109         Вызывает ModelComponents[ComponentIndex]->UnregisterComponent()
3115   Вызывает Model->BeginReleaseResources()
3118   Вызывает FlushRenderingCommands()
3121   Вызывает Model->MaterialIndexBuffers.Empty()
3124   Вызывает Model->UpdateVertices()
3127   Цикл — for(int32 ComponentIndex = 0;ComponentIndex < ModelComponents.Num();ComponentIndex++)
3129     Если (ModelComponents[ComponentIndex])
3131       Вызывает ModelComponents[ComponentIndex]->CommitSurfaces()
3134   Записывает в Model->InvalidSurfaces значение false
3137   Цикл — for(TMap<UMaterialInterface*,TUniquePtr<FRawIndexBuffer16or32> >::TIterator IndexBufferIt(Model->MaterialIndexBuffers); IndexBufferIt; ++IndexBufferIt)
3141     Вызывает BeginInitResource(IndexBufferIt->Value.Get())
3146   Если (ModelComponents.Num() > 0)
3148     Вызывает check( OwningWorld )
3150     Цикл — for(int32 ComponentIndex = 0;ComponentIndex < ModelComponents.Num();ComponentIndex++)
3152       Если (ModelComponents[ComponentIndex])
3154         Если (Model->bOnlyRebuildMaterialIndexBuffers)
3159           Вызывает ModelComponents[ComponentIndex]->RecreateRenderState_Concurrent()
3161         Иначе
3163           Вызывает ModelComponents[ComponentIndex]->RegisterComponentWithWorld(OwningWorld)
3169   Записывает в Model->bOnlyRebuildMaterialIndexBuffers значение false
3171   Ветка препроцессора — #if WITH_EDITOR
3176     Если (GEditor)
3178       Вызывает GEditor->RebuildStaticNavigableGeometry(this)
```

<a id="sym-1331269"></a>

## ULevel::AddActorFolder

Source/Runtime/Engine/Private/Level.cpp, строка 3185 · function

```
void ULevel::AddActorFolder(UActorFolder * InActorFolder)
```

AST · строки 3185–3198

```
3187 Вызывает Modify(false)
3188 Вызывает check(InActorFolder)
3189 Объявляет — const FGuid& FolderGuid = InActorFolder->GetGuid();
3190 Вызывает check(FolderGuid.IsValid())
3191 Вызывает check(!ActorFolders.Contains(FolderGuid))
3192 Вызывает ActorFolders.Add(FolderGuid, InActorFolder)
3193 Если (!InActorFolder->IsMarkedAsDeleted())
3195   Объявляет — FActorFolderSet& Folders = FolderLabelToActorFolders.FindOrAdd(InActorFolder->GetLabel());
3196   Вызывает Folders.Add(InActorFolder)
```

<a id="sym-1331270"></a>

## ULevel::RemoveActorFolder

Source/Runtime/Engine/Private/Level.cpp, строка 3200 · function

```
void ULevel::RemoveActorFolder(UActorFolder * InActorFolder)
```

AST с фрагментами · строки 3200–3220

```
3202 Вызывает Modify(false)
3203 Вызывает check(InActorFolder)
3204 Вызывает check(InActorFolder->IsMarkedAsDeleted())
3205 Вызывает check(GAllowCleanupActorFolders)
3207 Объявляет — TObjectPtr<UActorFolder> FoundActorFolder;
3208 Если (ensure(ActorFolders.RemoveAndCopyValue(InActorFolder->GetGuid(), FoundActorFolder)))
3210   Вызывает check(FoundActorFolder == InActorFolder)
3211   Объявляет — FActorFolderSet* Folders = FolderLabelToActorFolders.Find(FoundActorFolder->GetLabel());
3212   Вызывает check(!Folders || !Folders->GetActorFolders().Contains(InActorFolder)) GEngine->BroadcastActorFolderRemoved(InActorFolder)
3216   Вызывает InActorFolder->Modify()
3217   Вызывает InActorFolder->MarkAsGarbage()
3218   Вызывает check(InActorFolder->GetPackage()->IsDirty())
```

<a id="sym-1331271"></a>

## ULevel::OnFolderMarkAsDeleted

Source/Runtime/Engine/Private/Level.cpp, строка 3222 · function

```
void ULevel::OnFolderMarkAsDeleted(UActorFolder * InActorFolder)
```

AST · строки 3222–3268

```
3224 Вызывает check(InActorFolder)
3225 Вызывает check(InActorFolder->IsMarkedAsDeleted())
3226 Если (ensure(ActorFolders.Contains(InActorFolder->GetGuid())))
3228   Вызывает Modify(false)
3229   Объявляет — FActorFolderSet& Folders = FolderLabelToActorFolders.FindChecked(InActorFolder->GetLabel());
3230   Вызывает verify(Folders.Remove(InActorFolder) || GIsFixingActorFolders)
3231   Если (Folders.IsEmpty())
3233     Вызывает FolderLabelToActorFolders.Remove(InActorFolder->GetLabel())
3235   Если (GAllowCleanupActorFolders)
3238     Перебор — for (const FGuid& GuidFolder : GetDeletedAndUnreferencedActorFolders())
3241       Если (GuidFolder == InActorFolder->GetGuid())
3243         Вызывает RemoveActorFolder(InActorFolder)
3246       Иначе
3246         Если (UActorFolder* ActorFolder = GetActorFolder(GuidFolder, false))
3248           Если (!ActorFolder->GetParent())
3250             Если (UPackage* Package = ActorFolder->GetExternalPackage())
3252               Объявляет — FPackagePath PackagePath(Package->GetLoadedPath());
3253               Если (FPackageName::DoesPackageExist(PackagePath, &PackagePath))
3255                 Объявляет — FString FilePath = PackagePath.GetLocalFullPath();
3256                 Объявляет — const bool bReadOnly = FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*FilePath);
3257                 Если (!bReadOnly)
3259                   Вызывает RemoveActorFolder(ActorFolder)
```

<a id="sym-1331272"></a>

## ULevel::OnFolderLabelChanged

Source/Runtime/Engine/Private/Level.cpp, строка 3270 · function

```
void ULevel::OnFolderLabelChanged(UActorFolder * InActorFolder,const FString & InOldFolderLabel)
```

AST · строки 3270–3291

```
3272 Вызывает check(InActorFolder)
3273 Если (InOldFolderLabel.IsEmpty())
3276   Вызывает check(!ActorFolders.Contains(InActorFolder->GetGuid()))
3277   Завершает вызов без значения
3279 Если (ensure(ActorFolders.Contains(InActorFolder->GetGuid())))
3281   Вызывает Modify(false)
3282   Объявляет — FActorFolderSet& OldLabelFolders = FolderLabelToActorFolders.FindChecked(InOldFolderLabel);
3283   Вызывает verify(OldLabelFolders.Remove(InActorFolder) || GIsFixingActorFolders)
3284   Если (OldLabelFolders.IsEmpty())
3286     Вызывает FolderLabelToActorFolders.Remove(InOldFolderLabel)
3288   Объявляет — FActorFolderSet& NewLabelFolders = FolderLabelToActorFolders.FindOrAdd(InActorFolder->GetLabel());
3289   Вызывает NewLabelFolders.Add(InActorFolder)
```

<a id="sym-1331273"></a>

## ULevel::FixupActorFolders

Source/Runtime/Engine/Private/Level.cpp, строка 3293 · function

```
void ULevel::FixupActorFolders()
```

AST · строки 3293–3468

```
3295 Объявляет — auto BuildFolderLabelToActorFolders = [this]() { ForEachActorFolder([this](UActorFolder* ActorFolder) { FActorFolderSet& Folders = FolderLabelToActorFolders.FindOrAdd(ActorFolder->GetLabel()); Folders.Add(ActorFolder); return true; }, /*bSkipDeleted*/ true); };
3305 Если (!IsActorFolderObjectsFeatureAvailable())
3307   Завершает вызов без значения
3310 Если (IsUsingActorFolders())
3312   Объявляет — TGuardValue<bool> FixingActorFolders(GIsFixingActorFolders, true);
3314   Если (IsUsingExternalObjects())
3317     Перебор — for (UActorFolder* LoadedActorFolder : LoadedExternalActorFolders)
3319       Вызывает check(LoadedActorFolder->GetGuid().IsValid())
3320       Вызывает AddActorFolder(LoadedActorFolder)
3322     Вызывает LoadedExternalActorFolders.Empty()
3324     Если (bWasDuplicated)
3327       Вызывает BuildFolderLabelToActorFolders()
3330   Иначе
3333     Вызывает BuildFolderLabelToActorFolders()
3336   Вызывает ForEachActorFolder([](UActorFolder* ActorFolder) { // Detects and clears invalid parent folder ActorFolder->FixupParentFolder(); return true; }, /*bSkipDeleted*/ true)
3343   Объявляет — const bool bFixDuplicateFolders = !IsRunningCommandlet();
3344   Если (bFixDuplicateFolders)
3347     Объявляет — TArray<FName> SortedDuplicatePaths;
3348     Объявляет — TMap<FName, TArray<UActorFolder*>> PathToFolders;
3349     Вызывает ForEachActorFolder([&SortedDuplicatePaths, &PathToFolders](UActorFolder* ActorFolder) { FName Path = ActorFolder->GetPath(); if (PathToFolders.FindOrAdd(ActorFolder->GetPath()).Add(ActorFolder) == 1) { SortedDuplicatePaths.Add(Path); } return true; }, /*bSkipDeleted*/ true)
3359     Вызывает SortedDuplicatePaths.Sort([](const FName& FolderPathA, const FName& FolderPathB) { return !FolderPathA.LexicalLess(FolderPathB); })
3364     Объявляет — TSet<UActorFolder*> FoldersToDelete;
3365     Объявляет — TSet<UActorFolder*> FoldersToFixup;
3366     Объявляет — TMap<UActorFolder*, UActorFolder*> DuplicateFolders;
3367     Объявляет — TMap<FName, UActorFolder*> KeepDuplicateFolders;
3370     Перебор — for (FName& DuplicatePath : SortedDuplicatePaths)
3372       Объявляет — TArray<UActorFolder*>& Folders = PathToFolders.FindChecked(DuplicatePath);
3373       Цикл — for (int i = 0; i < Folders.Num(); ++i)
3375         Если (i == 0)
3377           Вызывает KeepDuplicateFolders.Add(Folders[0]->GetPath(), Folders[0])
3379         Иначе
3381           Объявляет — UActorFolder* FolderToKeep = Folders[0];
3382           Объявляет — UActorFolder* FolderToDelete = Folders[i];
3383           Вызывает check(!FoldersToDelete.Contains(FolderToDelete))
3384           Вызывает FoldersToDelete.Add(FolderToDelete)
3387           Объявляет — FActorFolderSet* FoundSet = FolderLabelToActorFolders.Find(FolderToDelete->GetLabel());
3389           Вызывает check(FoundSet&& FoundSet->GetActorFolders().Num() > 1 && FoundSet->GetActorFolders().Contains(FolderToDelete))
3390           Вызывает verify(FoundSet->Remove(FolderToDelete))
3391           Вызывает check(!FoundSet->IsEmpty())
3394           Вызывает DuplicateFolders.Add(FolderToDelete, FolderToKeep)
3396         Вызывает FoldersToFixup.Add(Folders[i])
3401     Перебор — for (UActorFolder* Folder : FoldersToFixup)
3403       Объявляет — UActorFolder* Parent = Folder->GetParent();
3404       Цикл с условием — while (Parent)
3406         Если (UActorFolder** KeptParent = KeepDuplicateFolders.Find(Parent->GetPath()))
3408           Если (Parent != *KeptParent)
3410             Вызывает Folder->SetParent(*KeptParent)
3413         Записывает в Parent значение Parent->GetParent()
3418     Объявляет — TArray<UActorFolder*> SortedFoldersToDelete = FoldersToDelete.Array();
3419     Вызывает SortedFoldersToDelete.Sort([](const UActorFolder& FolderA, const UActorFolder& FolderB) { return FolderB.GetPath().LexicalLess(FolderA.GetPath()); })
3424     Перебор — for (UActorFolder* FolderToDelete : SortedFoldersToDelete)
3426       Объявляет — UActorFolder* NewParent = DuplicateFolders.FindChecked(FolderToDelete);
3428       Объявляет — const FFolder OldFolder = FolderToDelete->GetFolder();
3429       Вызывает UE_LOGF(LogLevel, Log, "Merging duplicate actor folder %ls.", *OldFolder.GetPath().ToString())
3436       Объявляет — const FString NewPath = FString::Printf(TEXT("%s_%s"), *NewParent->GetPath().ToString(), *FGuid::NewGuid().ToString());
3437       Объявляет — const FFolder NewFolder = FFolder(OldFolder.GetRootObject(), FName(NewPath));
3438       Вызывает FLevelActorFoldersHelper::RenameFolder(this, OldFolder, NewFolder)
3439       Объявляет — const FString NewPath2 = FString::Printf(TEXT("%s/DuplicateFolder_%s_%s"), *NewParent->GetPath().ToString(), *FolderToDelete->GetLabel(), *FGuid::NewGuid().ToString());
3440       Объявляет — const FFolder NewFolder2 = FFolder(OldFolder.GetRootObject(), FName(NewPath2));
3441       Вызывает FLevelActorFoldersHelper::RenameFolder(this, NewFolder, NewFolder2)
3443       Вызывает FLevelActorFoldersHelper::DeleteFolder(this, FolderToDelete->GetFolder())
3449 Если (bFixupActorFoldersAtLoad)
3451   Перебор — for (AActor* Actor : Actors)
3453     Если (IsValid(Actor))
3455       Вызывает Actor->FixupActorFolder()
3460 Если (IsUsingActorFolders())
3462   Вызывает ForEachActorFolder([](UActorFolder* ActorFolder) { GEngine->BroadcastActorFolderAdded(ActorFolder); return true; }, /*bSkipDeleted*/ true)
```

<a id="sym-1331274"></a>

## ULevel::FixupActorFolders::__anone57b52502502

Source/Runtime/Engine/Private/Level.cpp, строка 3296 · function

```
ULevel::FixupActorFolders::__anone57b52502502()
```

Лямбда AST · строки 3296–3303

```
3295 Захват лямбды — [this]
3297 Вызывает ForEachActorFolder([this](UActorFolder* ActorFolder) { FActorFolderSet& Folders = FolderLabelToActorFolders.FindOrAdd(ActorFolder->GetLabel()); Folders.Add(ActorFolder); return true; }, /*bSkipDeleted*/ true)
```

<a id="sym-1331275"></a>

## ULevel::FixupActorFolders::__anone57b52502502::__anone57b52502602

Source/Runtime/Engine/Private/Level.cpp, строка 3298 · function

```
ULevel::FixupActorFolders::__anone57b52502502::__anone57b52502602(UActorFolder* ActorFolder)
```

Лямбда AST · строки 3298–3302

```
3297 Захват лямбды — [this]
3299 Объявляет — FActorFolderSet& Folders = FolderLabelToActorFolders.FindOrAdd(ActorFolder->GetLabel());
3300 Вызывает Folders.Add(ActorFolder)
3301 Возвращает true
```

<a id="sym-1331276"></a>

## ULevel::FixupActorFolders::__anone57b52502702

Source/Runtime/Engine/Private/Level.cpp, строка 3337 · function

```
ULevel::FixupActorFolders::__anone57b52502702(UActorFolder* ActorFolder)
```

Лямбда AST · строки 3337–3341

```
3336 Захват лямбды — []
3339 Вызывает ActorFolder->FixupParentFolder()
3340 Возвращает true
```

<a id="sym-1331277"></a>

## ULevel::FixupActorFolders::__anone57b52502802

Source/Runtime/Engine/Private/Level.cpp, строка 3350 · function

```
ULevel::FixupActorFolders::__anone57b52502802(UActorFolder* ActorFolder)
```

Лямбда AST · строки 3350–3357

```
3349 Захват лямбды — [&SortedDuplicatePaths, &PathToFolders]
3351 Объявляет — FName Path = ActorFolder->GetPath();
3352 Если (PathToFolders.FindOrAdd(ActorFolder->GetPath()).Add(ActorFolder) == 1)
3354   Вызывает SortedDuplicatePaths.Add(Path)
3356 Возвращает true
```

<a id="sym-1331278"></a>

## ULevel::FixupActorFolders::__anone57b52502902

Source/Runtime/Engine/Private/Level.cpp, строка 3360 · function

```
ULevel::FixupActorFolders::__anone57b52502902(const FName& FolderPathA, const FName& FolderPathB)
```

Лямбда AST · строки 3360–3362

```
3359 Захват лямбды — []
3361 Возвращает !FolderPathA.LexicalLess(FolderPathB)
```

<a id="sym-1331279"></a>

## ULevel::FixupActorFolders::__anone57b52502a02

Source/Runtime/Engine/Private/Level.cpp, строка 3420 · function

```
ULevel::FixupActorFolders::__anone57b52502a02(const UActorFolder& FolderA, const UActorFolder& FolderB)
```

Лямбда AST · строки 3420–3422

```
3419 Захват лямбды — []
3421 Возвращает FolderB.GetPath().LexicalLess(FolderA.GetPath())
```

<a id="sym-1331280"></a>

## ULevel::FixupActorFolders::__anone57b52502b02

Source/Runtime/Engine/Private/Level.cpp, строка 3463 · function

```
ULevel::FixupActorFolders::__anone57b52502b02(UActorFolder* ActorFolder)
```

Лямбда AST · строки 3463–3466

```
3462 Захват лямбды — []
3464 Вызывает GEngine->BroadcastActorFolderAdded(ActorFolder)
3465 Возвращает true
```

<a id="sym-1331281"></a>

## ULevel::OnLevelLoaded

Source/Runtime/Engine/Private/Level.cpp, строка 3471 · function

```
void ULevel::OnLevelLoaded()
```

AST · строки 3471–3522

```
3473 Ветка препроцессора — #if WITH_EDITOR
3474   Вызывает FixupActorFolders()
3478 Объявляет — const ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(this);
3481 Если (LevelStreaming && !WorldPartitionRuntimeCell.GetUniqueID().IsValid())
3483   Записывает в WorldPartitionRuntimeCell значение Cast<UWorldPartitionRuntimeCell>(const_cast<IWorldPartitionCell*>(LevelStreaming->GetWorldPartitionCell()))
3486 Если (ULevel* OwningLevel = ULevelInstanceSubsystem::GetOwningLevel(this, true))
3488   Записывает в MapBuildData значение OwningLevel->MapBuildData
3489   Записывает в bIsMapBuildDataOwner значение (OwningLevel == this)
3494 Если (!IsRunningCookCommandlet() && OwningWorld->HasSubsystem<UWorldPartitionSubsystem>())
3496   Если (UWorldPartition* WorldPartition = GetWorldPartition())
3505     Объявляет — const bool bIsOwningWorldGameWorld = OwningWorld->IsGameWorld();
3506     Объявляет — const bool bIsOwningWorldPartitioned = OwningWorld->IsPartitionedWorld();
3507     Объявляет — const bool bIsMainWorldLevel = OwningWorld->PersistentLevel == this;
3508     Объявляет — const bool bInitializeForEditor = !bIsOwningWorldGameWorld;
3509     Объявляет — const bool bInitializeForGame = bIsOwningWorldGameWorld;
3511     Вызывает UE_LOGF(LogWorldPartition, Log, "ULevel::OnLevelLoaded(%ls)(bIsOwningWorldGameWorld=%d, bIsOwningWorldPartitioned=%d, InitializeForMainWorld=%d, InitializeForEditor=%d, InitializeForGame=%d)", *GetTypedOuter<UWorld>()->GetName(), bIsOwningWorldGameWorld ? 1 : 0, bIsOwningWorldPartitioned ? 1 : 0, bIsMainWorldLevel ? 1 : 0, bInitializeForEditor ? 1 : 0, bInitializeForGame ? 1 : 0)
3514     Если (bIsMainWorldLevel || bInitializeForEditor)
3516       Вызывает check(!WorldPartition->IsInitialized())
3517       Объявляет — FTransform Transform = LevelStreaming ? LevelStreaming->LevelTransform : FTransform::Identity;
3518       Вызывает WorldPartition->Initialize(OwningWorld, Transform)
```

<a id="sym-1331282"></a>

## ULevel::BuildStreamingData

Source/Runtime/Engine/Private/Level.cpp, строка 3524 · function

```
void ULevel::BuildStreamingData(UWorld * World,ULevel * TargetLevel,UTexture2D * UpdateSpecificTextureOnly)
```

AST · строки 3524–3568

```
3526 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3527   Объявляет — double StartTime = FPlatformTime::Seconds();
3530   Объявляет — TArray<ULevel* > LevelsToCheck;
3531   Если ( TargetLevel )
3533     Вызывает LevelsToCheck.Add(TargetLevel)
3535   Иначе
3535     Если ( World )
3537       Цикл — for ( int32 LevelIndex=0; LevelIndex < World->GetNumLevels(); LevelIndex++ )
3539         Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
3540         Вызывает LevelsToCheck.Add(Level)
3543     Иначе
3545       Цикл — for (TObjectIterator<ULevel> It; It; ++It)
3547         Объявляет — ULevel* Level = *It;
3548         Вызывает LevelsToCheck.Add(Level)
3552   Цикл — for ( int32 LevelIndex=0; LevelIndex < LevelsToCheck.Num(); LevelIndex++ )
3554     Объявляет — ULevel* Level = LevelsToCheck[LevelIndex];
3555     Если (!Level)
3555       Переходит к следующей итерации — continue;
3557     Если (Level->bIsVisible || Level->IsPersistentLevel())
3559       Вызывает IStreamingManager::Get().AddLevel(Level)
3564   Вызывает UE_LOGF(LogLevel, Verbose, "ULevel::BuildStreamingData took %.3f seconds.", FPlatformTime::Seconds() - StartTime)
3565   Ветка препроцессора — #else
3566     Вызывает UE_LOGF(LogLevel, Fatal,"ULevel::BuildStreamingData should not be called on a console")
```

<a id="sym-1331283"></a>

## ULevel::GetDefaultBrush

Source/Runtime/Engine/Private/Level.cpp, строка 3570 · function

```
ABrush * ULevel::GetDefaultBrush() const
```

AST · строки 3570–3585

```
3572 Объявляет — ABrush* DefaultBrush = nullptr;
3573 Если (Actors.Num() >= 2)
3576   Записывает в DefaultBrush значение Cast<ABrush>(Actors[1])
3578   Если (DefaultBrush != nullptr)
3580     Вызывает checkf(DefaultBrush->GetBrushComponent(), TEXT("%s"), *GetPathName())
3581     Вызывает checkf(DefaultBrush->Brush != nullptr, TEXT("%s"), *GetPathName())
3584 Возвращает DefaultBrush
```

<a id="sym-1331284"></a>

## ULevel::GetWorldSettings

Source/Runtime/Engine/Private/Level.cpp, строка 3588 · function

```
AWorldSettings * ULevel::GetWorldSettings(bool bChecked) const
```

AST · строки 3588–3595

```
3590 Если (bChecked)
3592   Вызывает checkf( WorldSettings != nullptr, TEXT("%s"), *GetPathName() )
3594 Возвращает WorldSettings
```

<a id="sym-1331285"></a>

## ULevel::SetWorldSettings

Source/Runtime/Engine/Private/Level.cpp, строка 3597 · function

```
void ULevel::SetWorldSettings(AWorldSettings * NewWorldSettings)
```

AST · строки 3597–3634

```
3599 Вызывает check(NewWorldSettings)
3600 Если (WorldSettings != NewWorldSettings)
3603   Объявляет — const int32 NewWorldSettingsIndex = Actors.FindLast( NewWorldSettings );
3604   Если (NewWorldSettingsIndex != 0)
3606     Если (Actors[0] == nullptr || Actors[0]->IsA<AWorldSettings>())
3608       Вызывает Exchange(Actors[0],Actors[NewWorldSettingsIndex])
3610     Иначе
3612       Записывает в Actors[NewWorldSettingsIndex] значение nullptr
3613       Вызывает Actors.Insert(NewWorldSettings,0)
3619   Записывает в WorldSettings значение NewWorldSettings
3622   Цикл — for (int32 ActorIndex=1; ActorIndex<Actors.Num(); ActorIndex++)
3624     Если (AActor* Actor = Actors[ActorIndex])
3626       Если (AWorldSettings* ExistingWorldSettings = Cast<AWorldSettings>(Actor))
3628         Вызывает check(ExistingWorldSettings != WorldSettings)
3629         Вызывает ExistingWorldSettings->Destroy()
```

<a id="sym-1331286"></a>

## ULevel::GetWorldDataLayers

Source/Runtime/Engine/Private/Level.cpp, строка 3636 · function

```
AWorldDataLayers * ULevel::GetWorldDataLayers() const
```

AST · строки 3636–3639

```
3638 Возвращает WorldDataLayers
```

<a id="sym-1331287"></a>

## ULevel::SetWorldDataLayers

Source/Runtime/Engine/Private/Level.cpp, строка 3641 · function

```
void ULevel::SetWorldDataLayers(AWorldDataLayers * NewWorldDataLayers)
```

AST · строки 3641–3645

```
3643 Вызывает check(!WorldDataLayers || WorldDataLayers == NewWorldDataLayers)
3644 Записывает в WorldDataLayers значение NewWorldDataLayers
```

<a id="sym-1331288"></a>

## ULevel::GetWorldPartitionRuntimeCell

Source/Runtime/Engine/Private/Level.cpp, строка 3647 · function

```
const IWorldPartitionCell * ULevel::GetWorldPartitionRuntimeCell() const
```

Возвращает результат WorldPartitionRuntimeCell.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3647–3650

```
3649 Возвращает WorldPartitionRuntimeCell.Get()
```

<a id="sym-1331289"></a>

## ULevel::GetWorldPartition

Source/Runtime/Engine/Private/Level.cpp, строка 3652 · function

```
UWorldPartition * ULevel::GetWorldPartition() const
```

AST · строки 3652–3655

```
3654 Возвращает bIsPartitioned ? GetWorldSettings()->GetWorldPartition() : nullptr
```

<a id="sym-1331290"></a>

## ULevel::GetLevelScriptActor

Source/Runtime/Engine/Private/Level.cpp, строка 3657 · function

```
ALevelScriptActor * ULevel::GetLevelScriptActor() const
```

AST · строки 3657–3660

```
3659 Возвращает LevelScriptActor
```

<a id="sym-1331291"></a>

## ULevel::InitializeNetworkActors

Source/Runtime/Engine/Private/Level.cpp, строка 3663 · function

```
void ULevel::InitializeNetworkActors()
```

AST · строки 3663–3715

```
3665 Вызывает check( OwningWorld )
3667 Объявляет — const bool bIsClient = OwningWorld->IsNetMode(NM_Client);
3670 Цикл — for( int32 ActorIndex=0; ActorIndex<Actors.Num(); ActorIndex++ )
3672   Объявляет — AActor* Actor = Actors[ActorIndex];
3673   Если ( Actor )
3676     Если ( !Actor->IsActorInitialized() && !Actor->bActorSeamlessTraveled )
3679       Если (Actor->bNetLoadOnClient)
3681         Записывает в Actor->bNetStartup значение true
3683         Перебор — for (UActorComponent* Component : Actor->GetComponents())
3685           Если (Component)
3687             Вызывает Component->SetIsNetStartupComponent(true)
3692       Если (bIsClient)
3694         Если (!Actor->bNetLoadOnClient)
3696           Вызывает Actor->Destroy(true)
3698         Иначе
3704           Вызывает Actor->ExchangeNetRoles(true)
3709     Записывает в Actor->bActorSeamlessTraveled значение false
3713 Записывает в bAlreadyClearedActorsSeamlessTravelFlag значение true
3714 Записывает в bAlreadyInitializedNetworkActors значение true
```

<a id="sym-1331292"></a>

## ULevel::ClearActorsSeamlessTraveledFlag

Source/Runtime/Engine/Private/Level.cpp, строка 3717 · function

```
void ULevel::ClearActorsSeamlessTraveledFlag()
```

AST · строки 3717–3728

```
3719 Перебор — for (AActor* Actor : Actors)
3721   Если (Actor)
3723     Записывает в Actor->bActorSeamlessTraveled значение false
3727 Записывает в bAlreadyClearedActorsSeamlessTravelFlag значение true
```

<a id="sym-1331293"></a>

## ULevel::InitializeRenderingResources

Source/Runtime/Engine/Private/Level.cpp, строка 3730 · function

```
void ULevel::InitializeRenderingResources()
```

AST · строки 3730–3770

```
3734 Если (OwningWorld && bIsVisible && FApp::CanEverRender())
3736   Объявляет — ULevel* ActiveLightingScenario = OwningWorld->GetActiveLightingScenario();
3737   Объявляет — UMapBuildDataRegistry* EffectiveMapBuildData = MapBuildData;
3739   Если (!IsMapBuildDataOwner())
3742     Завершает вызов без значения
3745   Если (ActiveLightingScenario && ActiveLightingScenario->MapBuildData)
3747     Записывает в EffectiveMapBuildData значение ActiveLightingScenario->MapBuildData
3750   Если (!PrecomputedLightVolume->IsAddedToScene())
3752     Вызывает PrecomputedLightVolume->AddToScene(OwningWorld->Scene, EffectiveMapBuildData, LevelBuildDataId)
3755   Если (EffectiveMapBuildData && EffectiveMapBuildData->GetVolumetricLightMapGridDesc())
3757     Записывает в VolumetricLightmapGridManager значение new FVolumetricLightmapGridManager(OwningWorld, EffectiveMapBuildData->GetVolumetricLightMapGridDesc())
3760   Если (!PrecomputedVolumetricLightmap->IsAddedToScene())
3762     Вызывает PrecomputedVolumetricLightmap->AddToScene(OwningWorld->Scene, EffectiveMapBuildData, LevelBuildDataId, IsPersistentLevel())
3765   Если (OwningWorld->Scene && EffectiveMapBuildData)
3767     Вызывает EffectiveMapBuildData->InitializeClusterRenderingResources(OwningWorld->Scene->GetFeatureLevel())
```

<a id="sym-1331294"></a>

## ULevel::ReleaseRenderingResources

Source/Runtime/Engine/Private/Level.cpp, строка 3772 · function

```
void ULevel::ReleaseRenderingResources()
```

AST · строки 3772–3797

```
3774 Если (OwningWorld && FApp::CanEverRender())
3776   Если (!IsMapBuildDataOwner())
3779     Завершает вызов без значения
3782   Если (VolumetricLightmapGridManager)
3784     Вызывает VolumetricLightmapGridManager->RemoveFromScene(OwningWorld->Scene)
3787   Если (PrecomputedLightVolume)
3789     Вызывает PrecomputedLightVolume->RemoveFromScene(OwningWorld->Scene)
3792   Если (PrecomputedVolumetricLightmap)
3794     Вызывает PrecomputedVolumetricLightmap->RemoveFromScene(OwningWorld->Scene)
```

<a id="sym-1331295"></a>

## ULevel::ResetRouteActorInitializationState

Source/Runtime/Engine/Private/Level.cpp, строка 3799 · function

```
void ULevel::ResetRouteActorInitializationState()
```

AST · строки 3799–3803

```
3801 Записывает в RouteActorInitializationState значение ERouteActorInitializationState::Preinitialize
3802 Записывает в RouteActorInitializationIndex значение 0
```

<a id="sym-1331296"></a>

## ULevel::GetEstimatedAddToWorldWorkUnitsTotal

Source/Runtime/Engine/Private/Level.cpp, строка 3805 · function

```
int32 ULevel::GetEstimatedAddToWorldWorkUnitsTotal() const
```

AST · строки 3805–3809

```
3807 Объявляет — const int32 ActorCount = Actors.Num();
3808 Возвращает ActorCount + ActorCount * GRouteActorInitializationWorkUnitWeighting
```

<a id="sym-1331297"></a>

## ULevel::GetEstimatedAddToWorldWorkUnitsRemaining

Source/Runtime/Engine/Private/Level.cpp, строка 3811 · function

```
int32 ULevel::GetEstimatedAddToWorldWorkUnitsRemaining() const
```

AST · строки 3811–3836

```
3814 Если (bIsVisible)
3816   Возвращает 0
3818 Объявляет — const int32 ActorCount = Actors.Num();
3819 Объявляет — int32 TotalWorkUnits = 0;
3820 Если (!bAlreadyUpdatedComponents && IncrementalComponentState != EIncrementalComponentState::Finalize)
3822   Обновляет TotalWorkUnits операцией += с ActorCount - CurrentActorIndexForIncrementalUpdate
3824 Если (!IsFinishedRouteActorInitialization())
3827   Объявляет — const int32 NumStates = (int32)ERouteActorInitializationState::Finished;
3828   Объявляет — int32 ActorInitWorkItemCount = ActorCount - RouteActorInitializationIndex;
3830   Объявляет — int32 CompleteStatesRemaining = (int32)ERouteActorInitializationState::Finished - (int32)RouteActorInitializationState - 1;
3831   Обновляет ActorInitWorkItemCount операцией += с ActorCount * CompleteStatesRemaining
3833   Обновляет TotalWorkUnits операцией += с ActorInitWorkItemCount * GRouteActorInitializationWorkUnitWeighting / NumStates
3835 Возвращает TotalWorkUnits
```

<a id="sym-1331298"></a>

## ULevel::RouteActorInitialize

Source/Runtime/Engine/Private/Level.cpp, строка 3838 · function

```
void ULevel::RouteActorInitialize(int32 NumActorsToProcess)
```

AST · строки 3838–3929

```
3840 Объявляет — const bool bFullProcessing = (NumActorsToProcess <= 0);
3841 Выбор ветви — switch (RouteActorInitializationState)
3843   Ветка ERouteActorInitializationState::Preinitialize
3846     Цикл с условием — while (RouteActorInitializationIndex < Actors.Num())
3848       Объявляет — AActor* const Actor = Actors[RouteActorInitializationIndex];
3849       Если (Actor && !Actor->IsActorInitialized())
3851         Вызывает Actor->PreInitializeComponents()
3854       Операция — ++RouteActorInitializationIndex
3855       Если (!bFullProcessing && (--NumActorsToProcess == 0))
3857         Завершает вызов без значения
3861     Записывает в RouteActorInitializationIndex значение 0
3862     Записывает в RouteActorInitializationState значение ERouteActorInitializationState::Initialize
3866   Ветка ERouteActorInitializationState::Initialize
3868     Цикл с условием — while (RouteActorInitializationIndex < Actors.Num())
3870       Объявляет — AActor* const Actor = Actors[RouteActorInitializationIndex];
3871       Если (Actor)
3873         Если (!Actor->IsActorInitialized())
3875           Вызывает Actor->InitializeComponents()
3876           Вызывает Actor->PostInitializeComponents()
3877           Если (!Actor->IsActorInitialized() && IsValidChecked(Actor))
3879             Вызывает UE_LOGF(LogActor, Fatal, "%ls failed to route PostInitializeComponents. Please call Super::PostInitializeComponents() in your <className>::PostInitializeComponents() function.", *Actor->GetFullName())
3884       Операция — ++RouteActorInitializationIndex
3885       Если (!bFullProcessing && (--NumActorsToProcess == 0))
3887         Завершает вызов без значения
3891     Записывает в RouteActorInitializationIndex значение 0
3892     Записывает в RouteActorInitializationState значение ERouteActorInitializationState::BeginPlay
3896   Ветка ERouteActorInitializationState::BeginPlay
3898     Если (OwningWorld->HasBegunPlay())
3900       Цикл с условием — while (RouteActorInitializationIndex < Actors.Num())
3903         Объявляет — AActor* const Actor = Actors[RouteActorInitializationIndex];
3904         Если (Actor && !Actor->IsChildActor())
3907           Вызывает SCOPE_CYCLE_COUNTER(STAT_ActorBeginPlay)
3908           Объявляет — const bool bFromLevelStreaming = true;
3909           Вызывает Actor->DispatchBeginPlay(bFromLevelStreaming)
3912         Операция — ++RouteActorInitializationIndex
3913         Если (!bFullProcessing && (--NumActorsToProcess == 0))
3915           Завершает вызов без значения
3920     Записывает в RouteActorInitializationState значение ERouteActorInitializationState::Finished
3924   Ветка ERouteActorInitializationState::Finished
3926     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1331299"></a>

## ULevel::RouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Private/Level.cpp, строка 3931 · function

```
void ULevel::RouteActorEndPlayForRemoveFromWorld(int32 NumActorsToProcess)
```

AST · строки 3931–3948

```
3933 Объявляет — const bool bFullProcessing = (NumActorsToProcess <= 0);
3935 Цикл с условием — while (RouteActorEndPlayForRemoveFromWorldIndex < Actors.Num())
3937   Если (AActor* const Actor = Actors[RouteActorEndPlayForRemoveFromWorldIndex])
3939     Вызывает Actor->RouteEndPlay(EEndPlayReason::RemovedFromWorld)
3942   Операция — ++RouteActorEndPlayForRemoveFromWorldIndex
3943   Если (!bFullProcessing && (--NumActorsToProcess == 0))
3945     Завершает вызов без значения
```

<a id="sym-1331300"></a>

## ULevel::ResetRouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Private/Level.cpp, строка 3950 · function

```
void ULevel::ResetRouteActorEndPlayForRemoveFromWorld()
```

Выполняет присваивание RouteActorEndPlayForRemoveFromWorldIndex из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3950–3953

```
3952 Записывает в RouteActorEndPlayForRemoveFromWorldIndex значение 0
```

<a id="sym-1331301"></a>

## ULevel::IsFinishedRouteActorEndPlayForRemoveFromWorld

Source/Runtime/Engine/Private/Level.cpp, строка 3955 · function

```
bool ULevel::IsFinishedRouteActorEndPlayForRemoveFromWorld() const
```

AST · строки 3955–3958

```
3957 Возвращает RouteActorEndPlayForRemoveFromWorldIndex >= Actors.Num()
```

<a id="sym-1331302"></a>

## ULevel::CreateMapBuildDataPackage

Source/Runtime/Engine/Private/Level.cpp, строка 3960 · function

```
UPackage * ULevel::CreateMapBuildDataPackage() const
```

AST · строки 3960–3967

```
3962 Объявляет — FString PackageName = GetOutermost()->GetName() + TEXT("_BuiltData");
3963 Объявляет — UPackage* BuiltDataPackage = CreatePackage( *PackageName);
3965 Вызывает BuiltDataPackage->SetPackageFlags(PKG_ContainsMapData)
3966 Возвращает BuiltDataPackage
```

<a id="sym-1331303"></a>

## ULevel::IsMapBuildDataOwner

Source/Runtime/Engine/Private/Level.cpp, строка 3969 · function

```
bool ULevel::IsMapBuildDataOwner() const
```

AST · строки 3969–3972

```
3971 Возвращает bIsMapBuildDataOwner
```

<a id="sym-1331304"></a>

## ULevel::GetPendingVisibilityState

Source/Runtime/Engine/Private/Level.cpp, строка 3974 · function

```
ELevelPendingVisibilityState ULevel::GetPendingVisibilityState() const
```

AST · строки 3974–3977

```
3976 Возвращает PendingVisibilityState
```

<a id="sym-1331305"></a>

## ULevel::GetOrCreateMapBuildData

Source/Runtime/Engine/Private/Level.cpp, строка 3979 · function

```
UMapBuildDataRegistry * ULevel::GetOrCreateMapBuildData()
```

AST · строки 3979–4014

```
3981 Если (!MapBuildData // If MapBuildData is in the level package we need to create a new one, see CreateRegistryForLegacyMap || MapBuildData->IsLegacyBuildData() || !MapBuildData->HasAllFlags(RF_Public | RF_Standalone))
3986   Если (MapBuildData)
3989     Вызывает MapBuildData->InvalidateStaticLighting(GetWorld(), true, nullptr)
3992     Вызывает MapBuildData->ClearFlags(RF_Standalone)
3995   Объявляет — UPackage* BuiltDataPackage = CreateMapBuildDataPackage();
3997   Объявляет — FName ShortPackageName = FPackageName::GetShortFName(BuiltDataPackage->GetFName());
3999   Записывает в MapBuildData значение NewObject<UMapBuildDataRegistry>(BuiltDataPackage, ShortPackageName, RF_Standalone | RF_Public)
4001   Перебор — for (ULevel* Level : GetWorld()->GetLevels())
4003     Объявляет — ULevel* OwningLevel = ULevelInstanceSubsystem::GetOwningLevel(Level, true);
4004     Если (OwningLevel == this)
4006       Записывает в Level->MapBuildData значение MapBuildData
4007       Записывает в Level->bIsMapBuildDataOwner значение (Level == OwningLevel)
4010   Вызывает MarkPackageDirty()
4013 Возвращает MapBuildData
```

<a id="sym-1331306"></a>

## ULevel::SetLightingScenario

Source/Runtime/Engine/Private/Level.cpp, строка 4016 · function

```
void ULevel::SetLightingScenario(bool bNewIsLightingScenario)
```

AST · строки 4016–4021

```
4018 Записывает в bIsLightingScenario значение bNewIsLightingScenario
4020 Вызывает OwningWorld->PropagateLightingScenarioChange()
```

<a id="sym-1331307"></a>

## ULevel::HasAnyActorsOfType

Source/Runtime/Engine/Private/Level.cpp, строка 4023 · function

```
bool ULevel::HasAnyActorsOfType(UClass * SearchType)
```

AST · строки 4023–4038

```
4026 Цикл — for (int32 Idx = 0; Idx < Actors.Num(); Idx++)
4028   Объявляет — AActor *Actor = Actors[Idx];
4031   Если (IsValid(Actor) && Actor->IsA(SearchType))
4034     Возвращает true
4037 Возвращает false
```

<a id="sym-1331308"></a>

## ULevel::ResolveRootPath

Source/Runtime/Engine/Private/Level.cpp, строка 4041 · function

```
FString ULevel::ResolveRootPath(const FString & LevelPackageName,const UObject * InLevelMountPointContext)
```

AST · строки 4041–4060

```
4043 Объявляет — TOptional<FString> ResolvedLevelMountPoint;
4044 Если (InLevelMountPointContext)
4046   Перебор — for (const FLevelMountPointResolverDelegate& Resolver : ULevel::LevelMountPointResolvers)
4048     Объявляет — FString Result;
4049     Если (Resolver.Execute(LevelPackageName, InLevelMountPointContext, Result) && !Result.IsEmpty())
4051       Записывает в ResolvedLevelMountPoint значение Result
4052       Выходит из ближайшего цикла или switch — break;
4058 Объявляет — const FString LevelRootPath = ResolvedLevelMountPoint.Get(LevelPackageName);
4059 Возвращает LevelRootPath
```

<a id="sym-1331309"></a>

## ULevel::GetActorPackageName

Source/Runtime/Engine/Private/Level.cpp, строка 4062 · function

```
FString ULevel::GetActorPackageName(UPackage * InLevelPackage,EActorPackagingScheme ActorPackagingScheme,const FString & InActorPath,const UObject * InLevelMountPointContext)
```

AST · строки 4062–4067

```
4064 Вызывает check(InLevelPackage)
4065 Объявляет — const FString LevelRootPath = ULevel::ResolveRootPath(InLevelPackage->GetName(), InLevelMountPointContext);
4066 Возвращает ULevel::GetActorPackageName(ULevel::GetExternalActorsPath(LevelRootPath), ActorPackagingScheme, InActorPath)
```

<a id="sym-1331310"></a>

## ULevel::GetActorPackageName

Source/Runtime/Engine/Private/Level.cpp, строка 4069 · function

```
FString ULevel::GetActorPackageName(const FString & InBaseDir,EActorPackagingScheme ActorPackagingScheme,const FString & InActorPath)
```

AST · строки 4069–4111

```
4072 Объявляет — FString ActorPath = InActorPath.ToLower();
4074 Объявляет — FArchiveMD5 ArMD5;
4075 Операция — ArMD5 << ActorPath
4077 Объявляет — FGuid PackageGuid = ArMD5.GetGuidFromHash();
4078 Вызывает check(PackageGuid.IsValid())
4080 Объявляет — FString GuidBase36 = PackageGuid.ToString(EGuidFormats::Base36Encoded);
4081 Вызывает check(GuidBase36.Len())
4083 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ActorPackageName;
4085 Объявляет — uint32 FilenameOffset = 0;
4087 Если (InBaseDir.Len())
4089   Вызывает ActorPackageName.Append(InBaseDir)
4090   Вызывает ActorPackageName.Append(TEXT("/"))
4093 Выбор ветви — switch (ActorPackagingScheme)
4095   Ветка EActorPackagingScheme::Original
4096     Вызывает ActorPackageName.Append(*GuidBase36, 2)
4097     Записывает в FilenameOffset значение 2
4098     Выходит из ближайшего цикла или switch — break;
4099   Ветка EActorPackagingScheme::Reduced
4100     Вызывает ActorPackageName.Append(*GuidBase36, 1)
4101     Записывает в FilenameOffset значение 1
4102     Выходит из ближайшего цикла или switch — break;
4105 Вызывает ActorPackageName.Append(TEXT("/"))
4106 Вызывает ActorPackageName.Append(*GuidBase36 + FilenameOffset, 2)
4107 Вызывает ActorPackageName.Append(TEXT("/"))
4108 Вызывает ActorPackageName.Append(*GuidBase36 + FilenameOffset + 2)
4110 Возвращает ActorPackageName.ToString()
```

<a id="sym-1331311"></a>

## ULevel::GetExternalActorsPaths

Source/Runtime/Engine/Private/Level.cpp, строка 4113 · function

```
TArray<FString> ULevel::GetExternalActorsPaths(const FString & InLevelPackageName,const FString & InPackageShortName)
```

AST · строки 4113–4122

```
4115 Объявляет — TArray<FString> Result;
4116 Вызывает Result.Add(ULevel::GetExternalActorsPath(InLevelPackageName, InPackageShortName))
4117 Перебор — for (const FLevelExternalActorsPathsProviderDelegate& Provider : ULevel::LevelExternalActorsPathsProviders)
4119   Вызывает Provider.ExecuteIfBound(InLevelPackageName, InPackageShortName, Result)
4121 Возвращает Result
```

<a id="sym-1331312"></a>

## ULevel::RegisterLevelExternalActorsPathsProvider

Source/Runtime/Engine/Private/Level.cpp, строка 4124 · function

```
FDelegateHandle ULevel::RegisterLevelExternalActorsPathsProvider(const FLevelExternalActorsPathsProviderDelegate & Provider)
```

AST · строки 4124–4128

```
4126 Вызывает LevelExternalActorsPathsProviders.Add(Provider)
4127 Возвращает LevelExternalActorsPathsProviders.Last().GetHandle()
```

<a id="sym-1331313"></a>

## ULevel::UnregisterLevelExternalActorsPathsProvider

Source/Runtime/Engine/Private/Level.cpp, строка 4130 · function

```
void ULevel::UnregisterLevelExternalActorsPathsProvider(const FDelegateHandle & ProviderDelegateHandle)
```

AST · строки 4130–4136

```
4132 Вызывает LevelExternalActorsPathsProviders.RemoveAll([ProviderDelegateHandle](const FLevelExternalActorsPathsProviderDelegate& Delegate) { return Delegate.GetHandle() == ProviderDelegateHandle; })
```

<a id="sym-1331314"></a>

## ULevel::UnregisterLevelExternalActorsPathsProvider::__anone57b52502c02

Source/Runtime/Engine/Private/Level.cpp, строка 4133 · function

```
ULevel::UnregisterLevelExternalActorsPathsProvider::__anone57b52502c02(const FLevelExternalActorsPathsProviderDelegate& Delegate)
```

Лямбда AST · строки 4133–4135

```
4132 Захват лямбды — [ProviderDelegateHandle]
4134 Возвращает Delegate.GetHandle() == ProviderDelegateHandle
```

<a id="sym-1331315"></a>

## ULevel::RegisterLevelMountPointResolver

Source/Runtime/Engine/Private/Level.cpp, строка 4138 · function

```
FDelegateHandle ULevel::RegisterLevelMountPointResolver(const FLevelMountPointResolverDelegate & Resolver)
```

AST · строки 4138–4142

```
4140 Вызывает LevelMountPointResolvers.Add(Resolver)
4141 Возвращает LevelMountPointResolvers.Last().GetHandle()
```

<a id="sym-1331316"></a>

## ULevel::UnregisterLevelMountPointResolver

Source/Runtime/Engine/Private/Level.cpp, строка 4144 · function

```
void ULevel::UnregisterLevelMountPointResolver(const FDelegateHandle & ResolverDelegateHandle)
```

AST · строки 4144–4150

```
4146 Вызывает LevelMountPointResolvers.RemoveAll([ResolverDelegateHandle](const FLevelMountPointResolverDelegate& Delegate) { return Delegate.GetHandle() == ResolverDelegateHandle; })
```

<a id="sym-1331317"></a>

## ULevel::UnregisterLevelMountPointResolver::__anone57b52502d02

Source/Runtime/Engine/Private/Level.cpp, строка 4147 · function

```
ULevel::UnregisterLevelMountPointResolver::__anone57b52502d02(const FLevelMountPointResolverDelegate& Delegate)
```

Лямбда AST · строки 4147–4149

```
4146 Захват лямбды — [ResolverDelegateHandle]
4148 Возвращает Delegate.GetHandle() == ResolverDelegateHandle
```

<a id="sym-1331318"></a>

## ULevel::GetExternalActorsPath

Source/Runtime/Engine/Private/Level.cpp, строка 4151 · function

```
FString ULevel::GetExternalActorsPath(const FString & InLevelPackageName,const FString & InPackageShortName)
```

AST · строки 4151–4184

```
4154 Объявляет — FString ExternalActorsPath;
4156 Объявляет — auto TrySplitLongPackageName = [&InPackageShortName](const FString& InLevelPackageName, FString& OutExternalActorsPath) { FString MountPoint, PackagePath, ShortName; if (FPackageName::SplitLongPackageName(InLevelPackageName, MountPoint, PackagePath, ShortName)) { OutExternalActorsPath = FString::Printf(TEXT("%s%s/%s%s"), *MountPoint, GetExternalActorsFolderName(), *PackagePath, InPackageShortName.IsEmpty() ? *ShortName : *InPackageShortName); return true; } return false; };
4169 Если (InLevelPackageName.StartsWith(TEXT("/Temp")))
4171   Объявляет — FString BaseLevelPackageName = InLevelPackageName.Mid(5);
4172   Если (TrySplitLongPackageName(BaseLevelPackageName, ExternalActorsPath))
4174     Возвращает ExternalActorsPath
4178 Если (TrySplitLongPackageName(InLevelPackageName, ExternalActorsPath))
4180   Возвращает ExternalActorsPath
4183 Возвращает FString()
```

<a id="sym-1331319"></a>

## ULevel::GetExternalActorsPath::__anone57b52502e02

Source/Runtime/Engine/Private/Level.cpp, строка 4157 · function

```
ULevel::GetExternalActorsPath::__anone57b52502e02(const FString& InLevelPackageName, FString& OutExternalActorsPath)
```

Лямбда AST · строки 4157–4165

```
4156 Захват лямбды — [&InPackageShortName]
4158 Объявляет — FString MountPoint, PackagePath, ShortName;
4159 Если (FPackageName::SplitLongPackageName(InLevelPackageName, MountPoint, PackagePath, ShortName))
4161   Записывает в OutExternalActorsPath значение FString::Printf(TEXT("%s%s/%s%s"), *MountPoint, GetExternalActorsFolderName(), *PackagePath, InPackageShortName.IsEmpty() ? *ShortName : *InPackageShortName)
4162   Возвращает true
4164 Возвращает false
```

<a id="sym-1331320"></a>

## ULevel::GetExternalActorsPath

Source/Runtime/Engine/Private/Level.cpp, строка 4186 · function

```
FString ULevel::GetExternalActorsPath(UPackage * InLevelPackage,const FString & InPackageShortName)
```

AST · строки 4186–4193

```
4188 Вызывает check(InLevelPackage)
4192 Возвращает ULevel::GetExternalActorsPath(InLevelPackage->GetName(), InPackageShortName)
```

<a id="sym-1331321"></a>

## ULevel::GetActorPackagingSchemeFromActorPackageName

Source/Runtime/Engine/Private/Level.cpp, строка 4195 · function

```
EActorPackagingScheme ULevel::GetActorPackagingSchemeFromActorPackageName(const FStringView InActorPackageName)
```

AST · строки 4195–4208

```
4198 Объявляет — FStringView ActorBaseFilename = FPathViews::GetBaseFilename(InActorPackageName);
4200 Если (ActorBaseFilename.Len() == 22)
4202   Возвращает EActorPackagingScheme::Reduced
4205 Вызывает check(ActorBaseFilename.Len() == 21)
4207 Возвращает EActorPackagingScheme::Original
```

<a id="sym-1331322"></a>

## ULevel::ScanLevelAssets

Source/Runtime/Engine/Private/Level.cpp, строка 4210 · function

```
void ULevel::ScanLevelAssets(const FString & InLevelPackageName)
```

Передаёт управление LevelAssetRegistryHelper::ScanLevelAssets с аргументами InLevelPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 4210–4213

```
4212 Вызывает LevelAssetRegistryHelper::ScanLevelAssets(InLevelPackageName)
```

<a id="sym-1331323"></a>

## ULevel::GetExternalActorsFolderName

Source/Runtime/Engine/Private/Level.cpp, строка 4215 · function

```
const TCHAR * ULevel::GetExternalActorsFolderName()
```

Возвращает результат FPackagePath::GetExternalActorsFolderName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4215–4218

```
4217 Возвращает FPackagePath::GetExternalActorsFolderName()
```

<a id="sym-1331324"></a>

## ULevel::IsUsingExternalActors

Source/Runtime/Engine/Private/Level.cpp, строка 4220 · function

```
bool ULevel::IsUsingExternalActors() const
```

AST · строки 4220–4223

```
4222 Возвращает bUseExternalActors
```

<a id="sym-1331325"></a>

## ULevel::SetUseExternalActors

Source/Runtime/Engine/Private/Level.cpp, строка 4225 · function

```
void ULevel::SetUseExternalActors(bool bEnable)
```

AST · строки 4225–4229

```
4227 Записывает в bUseExternalActors значение bEnable
4228 Вызывает CreateOrUpdateActorFolders()
```

<a id="sym-1331326"></a>

## ULevel::GetExternalObjectsPaths

Source/Runtime/Engine/Private/Level.cpp, строка 4231 · function

```
TArray<FString> ULevel::GetExternalObjectsPaths(const FString & InLevelPackageName,const FString & InPackageShortName)
```

AST · строки 4231–4237

```
4233 Объявляет — TArray<FString> Paths;
4234 Вызывает Paths.Append(ULevel::GetExternalActorsPaths(InLevelPackageName, InPackageShortName))
4235 Вызывает Paths.Add(FExternalPackageHelper::GetExternalObjectsPath(InLevelPackageName, InPackageShortName))
4236 Возвращает Paths
```

<a id="sym-1331327"></a>

## ULevel::IsUsingExternalObjects

Source/Runtime/Engine/Private/Level.cpp, строка 4239 · function

```
bool ULevel::IsUsingExternalObjects() const
```

Возвращает результат IsUsingExternalActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4239–4242

```
4241 Возвращает IsUsingExternalActors()
```

<a id="sym-1331328"></a>

## FindNextFolder

Source/Runtime/Engine/Private/Level.cpp, строка 4244 · function

```
UActorFolder * FindNextFolder(const TMap<FString,FActorFolderSet> & InFolderLabelToActorFolders,const TArray<FString> & InFolderLabels,int32 Index,UActorFolder * ParentFolder)
```

AST · строки 4244–4267

```
4246 Если (const FActorFolderSet* FoundSet = InFolderLabelToActorFolders.Find(InFolderLabels[Index]))
4248   Перебор — for (const TObjectPtr<UActorFolder>& ActorFolder : FoundSet->GetActorFolders())
4250     Если (ActorFolder->GetParent() == ParentFolder)
4252       Объявляет — int32 NextIndex = Index + 1;
4253       Вызывает check(NextIndex <= InFolderLabels.Num())
4255       Если (NextIndex == InFolderLabels.Num())
4257         Возвращает ActorFolder
4259       Если (UActorFolder* Found = FindNextFolder(InFolderLabelToActorFolders, InFolderLabels, NextIndex, ActorFolder))
4261         Возвращает Found
4266 Возвращает nullptr
```

<a id="sym-1331329"></a>

## ULevel::GetActorFolder

Source/Runtime/Engine/Private/Level.cpp, строка 4269 · function

```
UActorFolder * ULevel::GetActorFolder(const FName & InPath) const
```

AST · строки 4269–4280

```
4271 Если (!InPath.IsNone() && IsUsingActorFolders())
4273   Объявляет — TArray<FString> FolderLabels;
4274   Объявляет — FString Path = FPaths::RemoveDuplicateSlashes(InPath.ToString());
4275   Вызывает Path.ParseIntoArray(FolderLabels, TEXT("/"))
4276   Объявляет — UActorFolder* CurrentFolder = (FolderLabels.Num() > 0) ? FindNextFolder(FolderLabelToActorFolders, FolderLabels, 0, nullptr) : nullptr;
4277   Возвращает CurrentFolder
4279 Возвращает nullptr
```

<a id="sym-1331330"></a>

## ULevel::GetActorFolder

Source/Runtime/Engine/Private/Level.cpp, строка 4282 · function

```
UActorFolder * ULevel::GetActorFolder(const FGuid & InGuid,bool bSkipDeleted) const
```

AST · строки 4282–4297

```
4284 Если (IsUsingActorFolders() && InGuid.IsValid())
4286   Если (const TObjectPtr<UActorFolder>* FoundActorFolder = ActorFolders.Find(InGuid))
4288     Объявляет — UActorFolder* ActorFolder = *FoundActorFolder;
4289     Если (bSkipDeleted && ActorFolder->IsMarkedAsDeleted())
4291       Возвращает ActorFolder->GetParent()
4293     Возвращает ActorFolder
4296 Возвращает nullptr
```

<a id="sym-1331331"></a>

## ULevel::IsUsingActorFolders

Source/Runtime/Engine/Private/Level.cpp, строка 4299 · function

```
bool ULevel::IsUsingActorFolders() const
```

AST · строки 4299–4302

```
4301 Возвращает bUseActorFolders
```

<a id="sym-1331332"></a>

## ULevel::SetUseActorFolders

Source/Runtime/Engine/Private/Level.cpp, строка 4304 · function

```
bool ULevel::SetUseActorFolders(bool bInEnabled,bool bInInteractiveMode)
```

AST · строки 4304–4368

```
4306 Если (bUseActorFolders == bInEnabled)
4308   Возвращает false
4311 Объявляет — const bool bInteractiveMode = bInInteractiveMode && !IsRunningCommandlet();
4313 Если (!bInEnabled)
4315   Вызывает UE_LOGF(LogLevel, Warning, "Disabling actor folder objects is not supported.")
4316   Если (bInteractiveMode)
4318     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DisableActorFoldersNotSupported", "Disabling actor folder objects is not supported."))
4320   Возвращает false
4323 Если (GetWorldPartition())
4325   Объявляет — UClass* WorldPartitionBuilderCommandletClass = FindObject<UClass>(nullptr, TEXT("/Script/UnrealEd.WorldPartitionBuilderCommandlet"), EFindObjectFlags::ExactClass);
4326   Объявляет — const bool bIsRunningWorldPartitionBuilderCommandlet = WorldPartitionBuilderCommandletClass && GetRunningCommandletClass() && GetRunningCommandletClass()->IsChildOf(WorldPartitionBuilderCommandletClass);
4327   Если (!bIsRunningWorldPartitionBuilderCommandlet)
4329     Если (bInteractiveMode)
4331       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("UseCommandletForActorFoldersOnWorldPartition", "Enabling actor folder objects on a partitioned world requires using the WorldPartitionBuilderCommandlet with the WorldPartitionResaveActorsBuilder (see log for details)."))
4333     Вызывает UE_LOGF(LogLevel, Warning, "To enable actor folder objects, run WorldPartitionBuilderCommandlet with these options: '-Builder=WorldPartitionResaveActorsBuilder -EnableActorFolders'")
4334     Возвращает false
4339 Объявляет — UPackage* LevelPackage = GetOutermost();
4340 Если (LevelPackage == GetTransientPackage() || LevelPackage->HasAnyFlags(RF_Transient) || !FPackageName::IsValidLongPackageName(LevelPackage->GetName()))
4344   Если (bInteractiveMode)
4346     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("UseActorFoldersSaveMap", "You need to save the level before enabling the `Use Actor Folder Objects` option."))
4348   Вызывает UE_LOGF(LogLevel, Warning, "You need to save the level before enabling the `Use Actor Folder Objects` option.")
4349   Возвращает false
4352 Если (bInteractiveMode)
4354   Объявляет — FText MessageTitle(LOCTEXT("ConvertActorFolderDialog", "Convert Actor Folders"));
4355   Объявляет — FText Message(LOCTEXT("ConvertActorFoldersToActorFoldersMsg", "Do you want to convert all actors with a folder to use a actor folder objects?"));
4356   Объявляет — EAppReturnType::Type ConvertAnswer = FMessageDialog::Open(EAppMsgType::YesNo, Message, MessageTitle);
4357   Если (ConvertAnswer != EAppReturnType::Yes)
4359     Возвращает false
4363 Вызывает SetUseActorFoldersInternal(bInEnabled)
4365 Вызывает GEditor->ResetTransaction(LOCTEXT("LevelUseActorFolderObjectsResetTrans", "Level Use Actor Folder Objects"))
4367 Возвращает true
```

<a id="sym-1331333"></a>

## ULevel::SetUseActorFoldersInternal

Source/Runtime/Engine/Private/Level.cpp, строка 4370 · function

```
void ULevel::SetUseActorFoldersInternal(bool bInEnabled)
```

AST · строки 4370–4375

```
4372 Вызывает Modify()
4373 Записывает в bUseActorFolders значение bInEnabled
4374 Вызывает CreateOrUpdateActorFolders()
```

<a id="sym-1331334"></a>

## ULevel::CreateOrUpdateActorFolders

Source/Runtime/Engine/Private/Level.cpp, строка 4377 · function

```
void ULevel::CreateOrUpdateActorFolders()
```

AST · строки 4377–4427

```
4379 Если (!IsUsingActorFolders())
4381   Завершает вызов без значения
4384 Объявляет — const bool bHadActorFolders = !ActorFolders.IsEmpty();
4389 Объявляет — TArray<UActorFolder*> ActorFoldersToDelete;
4390 Объявляет — const bool bShouldUsePackageExternal = IsUsingExternalObjects();
4391 Вызывает ForEachActorFolder([&ActorFoldersToDelete, bShouldUsePackageExternal](UActorFolder* ActorFolder) { ActorFolder->Fixup(); if (ActorFolder->IsMarkedAsDeleted()) { ActorFoldersToDelete.Add(ActorFolder); } // When embedding, still call SetPackageExternal(false) on actor folder marked as deleted to empty the package if (!ActorFolder->IsMarkedAsDeleted() || !bShouldUsePackageExternal) { ActorFolder->SetPackageExternal(bShouldUsePackageExternal); } return true; })
4407 Перебор — for (AActor* Actor : Actors)
4409   Если (IsValid(Actor))
4411     Вызывает Actor->CreateOrUpdateActorFolder()
4416 Перебор — for (UActorFolder* ActorFolderToDelete : ActorFoldersToDelete)
4418   Вызывает RemoveActorFolder(ActorFolderToDelete)
4422 Объявляет — const bool bHasActorFolders = !ActorFolders.IsEmpty();
4423 Если (bHadActorFolders || bHasActorFolders)
4425   Вызывает GEngine->BroadcastActorFoldersUpdated(this)
```

<a id="sym-1331335"></a>

## ULevel::CreateOrUpdateActorFolders::__anone57b52502f02

Source/Runtime/Engine/Private/Level.cpp, строка 4392 · function

```
ULevel::CreateOrUpdateActorFolders::__anone57b52502f02(UActorFolder* ActorFolder)
```

Лямбда AST · строки 4392–4404

```
4391 Захват лямбды — [&ActorFoldersToDelete, bShouldUsePackageExternal]
4393 Вызывает ActorFolder->Fixup()
4394 Если (ActorFolder->IsMarkedAsDeleted())
4396   Вызывает ActorFoldersToDelete.Add(ActorFolder)
4399 Если (!ActorFolder->IsMarkedAsDeleted() || !bShouldUsePackageExternal)
4401   Вызывает ActorFolder->SetPackageExternal(bShouldUsePackageExternal)
4403 Возвращает true
```

<a id="sym-1331336"></a>

## ULevel::GetDeletedAndUnreferencedActorFolders

Source/Runtime/Engine/Private/Level.cpp, строка 4429 · function

```
TSet<FGuid> ULevel::GetDeletedAndUnreferencedActorFolders() const
```

AST · строки 4429–4496

```
4431 Объявляет — TSet<FGuid> FoldersToDelete;
4433 Если (!IsUsingActorFolders())
4435   Возвращает FoldersToDelete
4438 Объявляет — TSet<FGuid> RootFoldersToDelete;
4439 Перебор — for (const auto& Pair : ActorFolders)
4441   Объявляет — UActorFolder* ActorFolder = Pair.Value;
4442   Если (ActorFolder->IsMarkedAsDeleted())
4444     Если (!ActorFolder->GetParent())
4446       Вызывает RootFoldersToDelete.Add(ActorFolder->GetGuid())
4448     Иначе
4450       Вызывает FoldersToDelete.Add(ActorFolder->GetGuid())
4456 Перебор — for (const auto& Pair : ActorFolders)
4458   Объявляет — UActorFolder* ActorFolder = Pair.Value;
4459   Объявляет — UActorFolder* ParentFolder = ActorFolder->GetParent(false);
4460   Если (ParentFolder)
4462     Вызывает FoldersToDelete.Remove(ParentFolder->GetGuid())
4463     Если (FoldersToDelete.IsEmpty())
4465       Выходит из ближайшего цикла или switch — break;
4470 Если (UWorldPartition* WorldPartition = GetWorldPartition())
4472   Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [&FoldersToDelete](const FWorldPartitionActorDescInstance* ActorDescInstance) { AActor* Actor = ActorDescInstance->GetActor(); FoldersToDelete.Remove(Actor ? Actor->GetFolderGuid() : ActorDescInstance->GetFolderGuid()); return !FoldersToDelete.IsEmpty(); })
4481 Перебор — for (AActor* Actor : Actors)
4483   Если (IsValid(Actor))
4485     Вызывает FoldersToDelete.Remove(Actor->GetFolderGuid())
4486     Если (FoldersToDelete.IsEmpty())
4488       Выходит из ближайшего цикла или switch — break;
4494 Вызывает FoldersToDelete.Append(RootFoldersToDelete)
4495 Возвращает FoldersToDelete
```

<a id="sym-1331337"></a>

## ULevel::GetDeletedAndUnreferencedActorFolders::__anone57b52503002

Source/Runtime/Engine/Private/Level.cpp, строка 4473 · function

```
ULevel::GetDeletedAndUnreferencedActorFolders::__anone57b52503002(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 4473–4477

```
4472 Захват лямбды — [&FoldersToDelete]
4474 Объявляет — AActor* Actor = ActorDescInstance->GetActor();
4475 Вызывает FoldersToDelete.Remove(Actor ? Actor->GetFolderGuid() : ActorDescInstance->GetFolderGuid())
4476 Возвращает !FoldersToDelete.IsEmpty()
```

<a id="sym-1331338"></a>

## ULevel::CleanupDeletedAndUnreferencedActorFolders

Source/Runtime/Engine/Private/Level.cpp, строка 4498 · function

```
void ULevel::CleanupDeletedAndUnreferencedActorFolders()
```

AST · строки 4498–4508

```
4501 Перебор — for (const FGuid& GuidFolderToDelete : GetDeletedAndUnreferencedActorFolders())
4503   Если (UActorFolder* ActorFolderToDelete = GetActorFolder(GuidFolderToDelete, false /*bSkipDeleted*/))
4505     Вызывает RemoveActorFolder(ActorFolderToDelete)
```

<a id="sym-1331339"></a>

## ULevel::ForEachActorFolder

Source/Runtime/Engine/Private/Level.cpp, строка 4510 · function

```
void ULevel::ForEachActorFolder(TFunctionRef<bool (UActorFolder *)> Operation,bool bSkipDeleted)
```

AST · строки 4510–4528

```
4512 Если (!IsUsingActorFolders())
4514   Завершает вызов без значения
4517 Перебор — for (const auto& Pair : ActorFolders)
4519   Объявляет — UActorFolder* ActorFolder = Pair.Value;
4520   Если (!bSkipDeleted || !ActorFolder->IsMarkedAsDeleted())
4522     Если (!Operation(ActorFolder))
4524       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1331340"></a>

## ULevel::ShouldCreateNewExternalActors

Source/Runtime/Engine/Private/Level.cpp, строка 4530 · function

```
bool ULevel::ShouldCreateNewExternalActors() const
```

AST · строки 4530–4533

```
4532 Возвращает IsUsingExternalActors() && !GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor)
```

<a id="sym-1331341"></a>

## ULevel::ConvertAllActorsToPackaging

Source/Runtime/Engine/Private/Level.cpp, строка 4535 · function

```
void ULevel::ConvertAllActorsToPackaging(bool bExternal)
```

AST · строки 4535–4555

```
4537 Вызывает SetUseExternalActors(bExternal)
4539 Если (bExternal)
4542   Записывает в ActorPackagingScheme значение EActorPackagingScheme::Reduced
4546 Объявляет — TArray<AActor*> CurrentActors = ObjectPtrDecay(Actors);
4547 Перебор — for (AActor* Actor : CurrentActors)
4549   Если (Actor && Actor->SupportsExternalPackaging())
4551     Вызывает check(Actor->GetLevel() == this)
4552     Вызывает Actor->SetPackageExternal(bExternal)
```

<a id="sym-1331342"></a>

## ULevel::GetExternalActorPackageInstanceName

Source/Runtime/Engine/Private/Level.cpp, строка 4557 · function

```
FString ULevel::GetExternalActorPackageInstanceName(const FString & LevelPackageName,const FString & ActorPackageName)
```

Возвращает результат FLinkerInstancingContext::GetInstancedPackageName с аргументами LevelPackageName, ActorPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4557–4560

```
4559 Возвращает FLinkerInstancingContext::GetInstancedPackageName(LevelPackageName, ActorPackageName)
```

<a id="sym-1331343"></a>

## ULevel::GetOnDiskExternalActorPackages

Source/Runtime/Engine/Private/Level.cpp, строка 4562 · function

```
TArray<FString> ULevel::GetOnDiskExternalActorPackages(const FString & ExternalActorsPath)
```

AST · строки 4562–4582

```
4564 Объявляет — TArray<FString> ActorPackageNames;
4565 Если (!ExternalActorsPath.IsEmpty())
4567   Объявляет — FARFilter Filter;
4568   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
4569   Вызывает Filter.PackagePaths.Add(*ExternalActorsPath)
4570   Записывает в Filter.bRecursivePaths значение true
4572   Объявляет — TArray<FAssetData> ActorAssets;
4573   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
4574   Вызывает AssetRegistry.ScanSynchronous({ ExternalActorsPath }, TArray<FString>())
4575   Вызывает FExternalPackageHelper::GetSortedAssets(Filter, ActorAssets)
4577   Вызывает ActorPackageNames.Reserve(ActorAssets.Num())
4578   Вызывает Algo::Transform(ActorAssets, ActorPackageNames, [](const FAssetData& ActorAssetData) { return ActorAssetData.PackageName.ToString(); })
4581 Возвращает ActorPackageNames
```

<a id="sym-1331344"></a>

## ULevel::GetOnDiskExternalActorPackages::__anone57b52503102

Source/Runtime/Engine/Private/Level.cpp, строка 4578 · function

```
ULevel::GetOnDiskExternalActorPackages::__anone57b52503102(const FAssetData& ActorAssetData)
```

Лямбда AST · строки 4578–4578

```
4578 Захват лямбды — []
4578 Возвращает ActorAssetData.PackageName.ToString()
```

<a id="sym-1331345"></a>

## ULevel::GetOnDiskExternalActorPackages

Source/Runtime/Engine/Private/Level.cpp, строка 4584 · function

```
TArray<FString> ULevel::GetOnDiskExternalActorPackages(bool bTryUsingPackageLoadedPath) const
```

AST · строки 4584–4604

```
4586 Объявляет — UWorld* World = GetTypedOuter<UWorld>();
4587 Объявляет — FString LevelPackageName;
4588 Объявляет — FString LevelPackageShortName;
4589 Если (bTryUsingPackageLoadedPath && !World->GetPackage()->GetLoadedPath().IsEmpty())
4591   Записывает в LevelPackageName значение World->GetPackage()->GetLoadedPath().GetPackageName()
4593 Иначе
4595   Записывает в LevelPackageName значение World->GetPackage()->GetName()
4596   Записывает в LevelPackageShortName значение !World->OriginalWorldName.IsNone() ? World->OriginalWorldName.ToString() : World->GetName()
4598 Объявляет — TArray<FString> ActorPackagePaths;
4599 Перебор — for (const FString& ExternalActorsPath : ULevel::GetExternalActorsPaths(LevelPackageName, LevelPackageShortName))
4601   Вызывает ActorPackagePaths.Append(GetOnDiskExternalActorPackages(ExternalActorsPath))
4603 Возвращает ActorPackagePaths
```

<a id="sym-1331346"></a>

## ULevel::GetLoadedExternalObjectPackages

Source/Runtime/Engine/Private/Level.cpp, строка 4606 · function

```
TArray<UPackage * > ULevel::GetLoadedExternalObjectPackages() const
```

AST · строки 4606–4691

```
4609 Объявляет — UWorld* World = GetTypedOuter<UWorld>();
4610 Если (!ensure(IsValid(World)))
4612   Возвращает {}
4615 Объявляет — TSet<UPackage*> ExternalObjectPackages;
4618 Вызывает ExternalObjectPackages.Append(GetPackage()->GetExternalPackages())
4621 Объявляет — auto SanitizeExternalPath = [](const FString& InPath) { if (!InPath.IsEmpty()) { if (!InPath.EndsWith("/")) { return InPath + "/"; } } return InPath; };
4633 Объявляет — TSet<FString> ExternalObjectsPathSet;
4634 Объявляет — const FString LevelPackageShortName = !World->OriginalWorldName.IsNone() ? World->OriginalWorldName.ToString() : World->GetName();
4635 Вызывает ExternalObjectsPathSet.Add(SanitizeExternalPath(ULevel::GetExternalActorsPath(World->GetPackage(), LevelPackageShortName)))
4636 Вызывает ExternalObjectsPathSet.Add(SanitizeExternalPath(FExternalPackageHelper::GetExternalObjectsPath(World->GetPackage(), LevelPackageShortName)))
4638 Если (UWorldPartition* WorldPartition = GetWorldPartition())
4640   Вызывает WorldPartition->ForEachActorDescContainerInstance([&SanitizeExternalPath, &ExternalObjectsPathSet](UActorDescContainerInstance* ActorDescContainerInstance) { ExternalObjectsPathSet.Add(SanitizeExternalPath(ActorDescContainerInstance->GetExternalActorPath())); ExternalObjectsPathSet.Add(SanitizeExternalPath(ActorDescContainerInstance->GetExternalObjectPath())); })
4647 Объявляет — TArray<FString> ExternalObjectsPaths = ExternalObjectsPathSet.Array().FilterByPredicate([](const FString& Path) { FString Filename; if (!Path.IsEmpty() && FPackageName::TryConvertLongPackageNameToFilename(Path, Filename)) { return FPaths::DirectoryExists(Filename); } return false; });
4656 Если (!ExternalObjectsPaths.IsEmpty())
4658   Объявляет — TArray<UObject*> Packages;
4659   Вызывает GetObjectsOfClass(UPackage::StaticClass(), Packages, /*bIncludeDerivedClasses =*/ true, /*EObjectFlags ExcludeFlags =*/ RF_ClassDefaultObject,/*EInternalObjectFlags ExclusionInternalFlags =*/ EInternalObjectFlags::None)
4661   Объявляет — TArray<bool> PackageIsInExternalObjectsPath;
4662   Вызывает PackageIsInExternalObjectsPath.InsertUninitialized(0, Packages.Num())
4664   Вызывает ParallelFor(Packages.Num(), [&Packages = std::as_const(Packages), &ExternalObjectsPaths = std::as_const(ExternalObjectsPaths), &PackageIsInExternalObjectsPath](int32 Index) { UPackage* Package = static_cast<UPackage*>(Packages[Index]); TStringBuilder<256> PackageName; Package->GetLoadedPath().AppendPackageName(PackageName); FStringView PackageNameStringView(PackageName); bool bIsInExternalObjectsPath = false; for (const FString& ExternalObjectsPath : ExternalObjectsPaths) { bIsInExternalObjectsPath = PackageNameStringView.Contains(ExternalObjectsPath); if (bIsInExternalObjectsPath) { break; } } PackageIsInExternalObjectsPath[Index] = bIsInExternalObjectsPath; })
4682   Цикл — for (int Index=0; Index<PackageIsInExternalObjectsPath.Num(); Index++)
4684     Если (PackageIsInExternalObjectsPath[Index])
4686       Вызывает ExternalObjectPackages.Add(static_cast<UPackage*>(Packages[Index]))
4690 Возвращает ExternalObjectPackages.Array()
```

<a id="sym-1331347"></a>

## ULevel::GetLoadedExternalObjectPackages::__anone57b52503202

Source/Runtime/Engine/Private/Level.cpp, строка 4622 · function

```
ULevel::GetLoadedExternalObjectPackages::__anone57b52503202(const FString& InPath)
```

Лямбда AST · строки 4622–4631

```
4621 Захват лямбды — []
4623 Если (!InPath.IsEmpty())
4625   Если (!InPath.EndsWith("/"))
4627     Возвращает InPath + "/"
4630 Возвращает InPath
```

<a id="sym-1331348"></a>

## ULevel::GetLoadedExternalObjectPackages::__anone57b52503302

Source/Runtime/Engine/Private/Level.cpp, строка 4641 · function

```
ULevel::GetLoadedExternalObjectPackages::__anone57b52503302(UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 4641–4644

```
4640 Захват лямбды — [&SanitizeExternalPath, &ExternalObjectsPathSet]
4642 Вызывает ExternalObjectsPathSet.Add(SanitizeExternalPath(ActorDescContainerInstance->GetExternalActorPath()))
4643 Вызывает ExternalObjectsPathSet.Add(SanitizeExternalPath(ActorDescContainerInstance->GetExternalObjectPath()))
```

<a id="sym-1331349"></a>

## ULevel::GetLoadedExternalObjectPackages::__anone57b52503402

Source/Runtime/Engine/Private/Level.cpp, строка 4647 · function

```
ULevel::GetLoadedExternalObjectPackages::__anone57b52503402(const FString& Path)
```

Лямбда AST · строки 4647–4654

```
4647 Захват лямбды — []
4648 Объявляет — FString Filename;
4649 Если (!Path.IsEmpty() && FPackageName::TryConvertLongPackageNameToFilename(Path, Filename))
4651   Возвращает FPaths::DirectoryExists(Filename)
4653 Возвращает false
```

<a id="sym-1331350"></a>

## ULevel::GetLoadedExternalObjectPackages::__anone57b52503502

Source/Runtime/Engine/Private/Level.cpp, строка 4664 · function

```
ULevel::GetLoadedExternalObjectPackages::__anone57b52503502(int32 Index)
```

Лямбда AST · строки 4664–4680

```
4664 Захват лямбды — [&Packages = std::as_const(Packages), &ExternalObjectsPaths = std::as_const(ExternalObjectsPaths), &PackageIsInExternalObjectsPath]
4665 Объявляет — UPackage* Package = static_cast<UPackage*>(Packages[Index]);
4667 Объявляет — TStringBuilder<256> PackageName;
4668 Вызывает Package->GetLoadedPath().AppendPackageName(PackageName)
4669 Объявляет — FStringView PackageNameStringView(PackageName);
4670 Объявляет — bool bIsInExternalObjectsPath = false;
4671 Перебор — for (const FString& ExternalObjectsPath : ExternalObjectsPaths)
4673   Записывает в bIsInExternalObjectsPath значение PackageNameStringView.Contains(ExternalObjectsPath)
4674   Если (bIsInExternalObjectsPath)
4676     Выходит из ближайшего цикла или switch — break;
4679 Записывает в PackageIsInExternalObjectsPath[Index] значение bIsInExternalObjectsPath
```

<a id="sym-1331351"></a>

## CreateActorPackageInternal

Source/Runtime/Engine/Private/Level.cpp, строка 4693 · function

```
UPackage * CreateActorPackageInternal(const FString & InPackageName,const FString & InActorPath)
```

AST · строки 4693–4705

```
4695 Если (UPackage* ExistingActorPackage = FindObject<UPackage>(nullptr, *InPackageName))
4697   Вызывает check(ExistingActorPackage->HasAllPackagesFlags(PKG_EditorOnly | PKG_ContainsMapData))
4698   Возвращает ExistingActorPackage
4701 Объявляет — UPackage* ActorPackage = CreatePackage(*InPackageName);
4702 Вызывает ActorPackage->SetPackageFlags(PKG_EditorOnly | PKG_ContainsMapData | PKG_NewlyCreated)
4704 Возвращает ActorPackage
```

<a id="sym-1331352"></a>

## ULevel::CreateActorPackage

Source/Runtime/Engine/Private/Level.cpp, строка 4707 · function

```
UPackage * ULevel::CreateActorPackage(UPackage * InLevelPackage,EActorPackagingScheme InActorPackagingScheme,const FString & InActorPath,const UObject * InTargetContextObject)
```

AST · строки 4707–4717

```
4709 Объявляет — const FString PackageName = ULevel::GetActorPackageName(InLevelPackage, InActorPackagingScheme, InActorPath, InTargetContextObject);
4710 Объявляет — UPackage* ActorPackage = CreateActorPackageInternal(PackageName, InActorPath);
4712 Если (!ensureMsgf(!(InLevelPackage->GetPackageFlags() & PKG_PlayInEditor), TEXT("Actor packages should not be created on PlayInEditor levels")))
4714   Вызывает ActorPackage->SetPackageFlags(PKG_PlayInEditor)
4716 Возвращает ActorPackage
```

<a id="sym-1331353"></a>

## ULevel::OnApplyNewLightingData

Source/Runtime/Engine/Private/Level.cpp, строка 4719 · function

```
void ULevel::OnApplyNewLightingData(bool bLightingSuccessful)
```

AST · строки 4719–4728

```
4723 Записывает в LightBuildLevelOffset значение FIntVector::ZeroValue
4724 Если (bLightingSuccessful && OwningWorld && OwningWorld->WorldComposition)
4726   Записывает в LightBuildLevelOffset значение OwningWorld->WorldComposition->GetLevelOffset(this)
```

<a id="sym-1331354"></a>

## ULevel::GetLevelScriptBlueprint

Source/Runtime/Engine/Private/Level.cpp, строка 4730 · function

```
ULevelScriptBlueprint * ULevel::GetLevelScriptBlueprint(bool bDontCreate)
```

AST · строки 4730–4759

```
4732 Объявляет — const FString LevelScriptName = ULevelScriptBlueprint::CreateLevelScriptNameFromLevel(this);
4733 Если ( !LevelScriptBlueprint && !bDontCreate)
4737   Если (UObject* ExistingObject = StaticFindObject(nullptr, this, *LevelScriptName))
4739     Вызывает ExistingObject->Rename(nullptr, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
4743   Записывает в LevelScriptBlueprint значение Cast<ULevelScriptBlueprint>(FKismetEditorUtilities::CreateBlueprint(GEngine->LevelScriptActorClass, this, FName(*LevelScriptName), BPTYPE_LevelScript, ULevelScriptBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass()))
4746   Вызывает LevelScriptBlueprint->ClearFlags(RF_Standalone)
4747   Вызывает ULevel::LevelDirtiedEvent.Broadcast()
4749   Вызывает FWorldDelegates::RefreshLevelScriptActions.Broadcast(OwningWorld)
4753 Если (LevelScriptBlueprint)
4755   Записывает в LevelScriptBlueprint->FriendlyName значение LevelScriptName
4758 Возвращает LevelScriptBlueprint
```

<a id="sym-1331355"></a>

## ULevel::CleanupLevelScriptBlueprint

Source/Runtime/Engine/Private/Level.cpp, строка 4761 · function

```
void ULevel::CleanupLevelScriptBlueprint()
```

AST · строки 4761–4775

```
4763 Если ( LevelScriptBlueprint )
4765   Если ( LevelScriptBlueprint->SkeletonGeneratedClass )
4767     Записывает в LevelScriptBlueprint->SkeletonGeneratedClass->ClassGeneratedBy значение nullptr
4770   Если ( LevelScriptBlueprint->GeneratedClass )
4772     Записывает в LevelScriptBlueprint->GeneratedClass->ClassGeneratedBy значение nullptr
```

<a id="sym-1331356"></a>

## ULevel::OnLevelScriptBlueprintChanged

Source/Runtime/Engine/Private/Level.cpp, строка 4777 · function

```
void ULevel::OnLevelScriptBlueprintChanged(ULevelScriptBlueprint * InBlueprint)
```

AST · строки 4777–4784

```
4779 Если (!InBlueprint->bIsRegeneratingOnLoad && ensureMsgf(InBlueprint == LevelScriptBlueprint, TEXT("Level ('%s') received OnLevelScriptBlueprintChanged   for the wrong Blueprint ('%s')."), LevelScriptBlueprint ? *LevelScriptBlueprint->GetPathName() : TEXT("NULL"), *InBlueprint->GetPathName()))
4782   Вызывает RegenerateLevelScriptActor()
```

<a id="sym-1331357"></a>

## ULevel::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Level.cpp, строка 4786 · function

```
void ULevel::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 4786–4795

```
4788 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
4791 Если (ULevelScriptBlueprint* LevelBlueprint = GetLevelScriptBlueprint(true))
4793   Вызывает LevelBlueprint->BeginCacheForCookedPlatformData(TargetPlatform)
```

<a id="sym-1331358"></a>

## ULevel::FixupForPIE

Source/Runtime/Engine/Private/Level.cpp, строка 4797 · function

```
void ULevel::FixupForPIE(int32 InPIEInstanceID,TFunctionRef<void (int32,FSoftObjectPath &)> InCustomFixupFunction)
```

AST · строки 4797–4802

```
4799 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevel::FixupForPIE)
4800 Объявляет — FPIEFixupSerializer FixupSerializer(this, InPIEInstanceID, InCustomFixupFunction);
4801 Вызывает Serialize(FixupSerializer)
```

<a id="sym-1331359"></a>

## ULevel::FixupForPIE

Source/Runtime/Engine/Private/Level.cpp, строка 4804 · function

```
void ULevel::FixupForPIE(int32 InPIEInstanceID)
```

AST · строки 4804–4807

```
4806 Вызывает FixupForPIE(InPIEInstanceID, [](int32, FSoftObjectPath&) {})
```

<a id="sym-1331360"></a>

## ULevel::FixupForPIE::__anone57b52503602

Source/Runtime/Engine/Private/Level.cpp, строка 4806 · function

```
ULevel::FixupForPIE::__anone57b52503602(int32, FSoftObjectPath&)
```

Лямбда AST · строки 4806–4806

```
4806 Захват лямбды — []
4806 Пустое тело функции.
```

<a id="sym-1331361"></a>

## ULevel::ResolveSubobject

Source/Runtime/Engine/Private/Level.cpp, строка 4811 · function

```
bool ULevel::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

AST · строки 4811–4838

```
4814 Записывает в OutObject значение StaticFindObject(nullptr, this, SubObjectPath)
4815 Если (OutObject)
4817   Возвращает true
4821 Объявляет — FString SubObjectName;
4822 Объявляет — FString SubObjectContext(SubObjectPath);
4823 Если (FString(SubObjectPath).Split(TEXT("."), &SubObjectContext, &SubObjectName))
4825   Если (UObject* SubObject = StaticFindObject(nullptr, this, *SubObjectContext))
4827     Возвращает SubObject->ResolveSubobject(*SubObjectName, OutObject, bLoadIfExists)
4832 Если (UWorldPartition* WorldPartition = GetWorldPartition())
4834   Возвращает WorldPartition->ResolveSubobject(SubObjectPath, OutObject, bLoadIfExists)
4837 Возвращает false
```

<a id="sym-1331362"></a>

## ULevel::IsPersistentLevel

Source/Runtime/Engine/Private/Level.cpp, строка 4840 · function

```
bool ULevel::IsPersistentLevel() const
```

AST · строки 4840–4848

```
4842 Объявляет — bool bIsPersistent = false;
4843 Если ( OwningWorld )
4845   Записывает в bIsPersistent значение (this == OwningWorld->PersistentLevel)
4847 Возвращает bIsPersistent
```

<a id="sym-1331363"></a>

## ULevel::IsCurrentLevel

Source/Runtime/Engine/Private/Level.cpp, строка 4850 · function

```
bool ULevel::IsCurrentLevel() const
```

AST · строки 4850–4858

```
4852 Объявляет — bool bIsCurrent = false;
4853 Если ( OwningWorld )
4855   Записывает в bIsCurrent значение (this == OwningWorld->GetCurrentLevel())
4857 Возвращает bIsCurrent
```

<a id="sym-1331364"></a>

## ULevel::IsInstancedLevel

Source/Runtime/Engine/Private/Level.cpp, строка 4860 · function

```
bool ULevel::IsInstancedLevel() const
```

AST · строки 4860–4864

```
4862 Объявляет — const UWorld* OuterWorld = GetTypedOuter<UWorld>();
4863 Возвращает OuterWorld && OuterWorld->IsInstanced()
```

<a id="sym-1331365"></a>

## ULevel::ApplyWorldOffset

Source/Runtime/Engine/Private/Level.cpp, строка 4866 · function

```
void ULevel::ApplyWorldOffset(const FVector & InWorldOffset,bool bWorldShift)
```

AST · строки 4866–4954

```
4868 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ULevel_ApplyWorldOffset)
4871 Если (PrecomputedLightVolume && !InWorldOffset.IsZero())
4873   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ULevel_ApplyWorldOffset_PrecomputedLightVolume)
4875   Если (!PrecomputedLightVolume->IsAddedToScene())
4878     Если (bIsAssociatingLevel)
4880       Объявляет — FVector PrecomputedLightVolumeOffset = InWorldOffset - FVector(LightBuildLevelOffset);
4881       Вызывает PrecomputedLightVolume->ApplyWorldOffset(PrecomputedLightVolumeOffset)
4886   Иначе
4886     Если (!bWorldShift)
4888       Объявляет — FPrecomputedLightVolume* InPrecomputedLightVolume = PrecomputedLightVolume;
4889       Вызывает ENQUEUE_RENDER_COMMAND(ApplyWorldOffset_PLV)( [InPrecomputedLightVolume, InWorldOffset](FRHICommandListImmediate& RHICmdList) { InPrecomputedLightVolume->ApplyWorldOffset(InWorldOffset); })
4897 Если (PrecomputedVolumetricLightmap && !InWorldOffset.IsZero())
4899   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ULevel_ApplyWorldOffset_PrecomputedLightVolume)
4901   Если (!PrecomputedVolumetricLightmap->IsAddedToScene())
4904     Если (bIsAssociatingLevel)
4906       Объявляет — FVector PrecomputedVolumetricLightmapOffset = InWorldOffset - FVector(LightBuildLevelOffset);
4907       Вызывает PrecomputedVolumetricLightmap->ApplyWorldOffset(PrecomputedVolumetricLightmapOffset)
4912   Иначе
4912     Если (!bWorldShift)
4914       Объявляет — FPrecomputedVolumetricLightmap* InPrecomputedVolumetricLightmap = PrecomputedVolumetricLightmap;
4915       Вызывает ENQUEUE_RENDER_COMMAND(ApplyWorldOffset_PLV)( [InPrecomputedVolumetricLightmap, InWorldOffset](FRHICommandListImmediate& RHICmdList) { InPrecomputedVolumetricLightmap->ApplyWorldOffset(InWorldOffset); })
4924 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ULevel_ApplyWorldOffset_Actors)
4926 Цикл — for (int32 ActorIndex = 0; ActorIndex < Actors.Num(); ActorIndex++)
4928   Объявляет — AActor* Actor = Actors[ActorIndex];
4929   Если (Actor)
4931     Объявляет — const FVector Offset = (bWorldShift && Actor->bIgnoresOriginShifting) ? FVector::ZeroVector : InWorldOffset;
4932     Объявляет — FScopeCycleCounterUObject Context(Actor);
4933     Вызывает Actor->ApplyWorldOffset(Offset, bWorldShift)
4939 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ULevel_ApplyWorldOffset_Model)
4941 Цикл — for (int32 CompIdx = 0; CompIdx < ModelComponents.Num(); ++CompIdx)
4943   Вызывает ModelComponents[CompIdx]->ApplyWorldOffset(InWorldOffset, bWorldShift)
4947 Если (!InWorldOffset.IsZero())
4950   Вызывает IStreamingManager::Get().NotifyLevelOffset(this, InWorldOffset)
4953 Вызывает FWorldDelegates::PostApplyLevelOffset.Broadcast(this, OwningWorld, InWorldOffset, bWorldShift)
```

<a id="sym-1331366"></a>

## ULevel::ApplyWorldOffset::__anone57b52503702

Source/Runtime/Engine/Private/Level.cpp, строка 4891 · function

```
ULevel::ApplyWorldOffset::__anone57b52503702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4891–4893

```
4890 Захват лямбды — [InPrecomputedLightVolume, InWorldOffset]
4892 Вызывает InPrecomputedLightVolume->ApplyWorldOffset(InWorldOffset)
```

<a id="sym-1331367"></a>

## ULevel::ApplyWorldOffset::__anone57b52503802

Source/Runtime/Engine/Private/Level.cpp, строка 4917 · function

```
ULevel::ApplyWorldOffset::__anone57b52503802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4917–4919

```
4916 Захват лямбды — [InPrecomputedVolumetricLightmap, InWorldOffset]
4918 Вызывает InPrecomputedVolumetricLightmap->ApplyWorldOffset(InWorldOffset)
```

<a id="sym-1331368"></a>

## ULevel::RegisterActorForAutoReceiveInput

Source/Runtime/Engine/Private/Level.cpp, строка 4956 · function

```
void ULevel::RegisterActorForAutoReceiveInput(AActor * Actor,const int32 PlayerIndex)
```

AST · строки 4956–4959

```
4958 Вызывает PendingAutoReceiveInputActors.Add(FPendingAutoReceiveInputActor(Actor, PlayerIndex))
```

<a id="sym-1331369"></a>

## ULevel::PushPendingAutoReceiveInput

Source/Runtime/Engine/Private/Level.cpp, строка 4961 · function

```
void ULevel::PushPendingAutoReceiveInput(APlayerController * InPlayerController)
```

AST · строки 4961–5005

```
4963 Вызывает check( InPlayerController )
4964 Объявляет — int32 PlayerIndex = -1;
4965 Объявляет — int32 Index = 0;
4966 Цикл — for( FConstPlayerControllerIterator Iterator = InPlayerController->GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
4968   Объявляет — APlayerController* PlayerController = Iterator->Get();
4969   Если (InPlayerController == PlayerController)
4971     Записывает в PlayerIndex значение Index
4972     Выходит из ближайшего цикла или switch — break;
4974   Операция — Index++
4977 Если (PlayerIndex >= 0)
4979   Объявляет — TArray<AActor*> ActorsToAdd;
4980   Цикл — for (int32 PendingIndex = PendingAutoReceiveInputActors.Num() - 1; PendingIndex >= 0; --PendingIndex)
4982     Объявляет — FPendingAutoReceiveInputActor& PendingActor = PendingAutoReceiveInputActors[PendingIndex];
4983     Если (PendingActor.PlayerIndex == PlayerIndex)
4985       Если (PendingActor.Actor.IsValid())
4987         Вызывает ActorsToAdd.Add(PendingActor.Actor.Get())
4989       Вызывает PendingAutoReceiveInputActors.RemoveAtSwap(PendingIndex)
4992   Цикл — for (int32 ToAddIndex = ActorsToAdd.Num() - 1; ToAddIndex >= 0; --ToAddIndex)
4994     Объявляет — APawn* PawnToPossess = Cast<APawn>(ActorsToAdd[ToAddIndex]);
4995     Если (PawnToPossess)
4997       Вызывает InPlayerController->Possess(PawnToPossess)
4999     Иначе
5001       Вызывает ActorsToAdd[ToAddIndex]->EnableInput(InPlayerController)
```

<a id="sym-1331370"></a>

## ULevel::AddAssetUserData

Source/Runtime/Engine/Private/Level.cpp, строка 5007 · function

```
void ULevel::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 5007–5018

```
5009 Если (InUserData != NULL)
5011   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
5012   Если (ExistingData != NULL)
5014     Вызывает AssetUserData.Remove(ExistingData)
5016   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1331371"></a>

## ULevel::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/Level.cpp, строка 5020 · function

```
UAssetUserData * ULevel::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 5020–5031

```
5022 Цикл — for(int32 DataIdx=0; DataIdx<AssetUserData.Num(); DataIdx++)
5024   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
5025   Если (Datum != NULL && Datum->IsA(InUserDataClass))
5027     Возвращает Datum
5030 Возвращает NULL
```

<a id="sym-1331372"></a>

## ULevel::RemoveUserDataOfClass

Source/Runtime/Engine/Private/Level.cpp, строка 5033 · function

```
void ULevel::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 5033–5044

```
5035 Цикл — for(int32 DataIdx=0; DataIdx<AssetUserData.Num(); DataIdx++)
5037   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
5038   Если (Datum != NULL && Datum->IsA(InUserDataClass))
5040     Вызывает AssetUserData.RemoveAt(DataIdx)
5041     Завершает вызов без значения
```

<a id="sym-1331373"></a>

## ULevel::HasVisibilityChangeRequestPending

Source/Runtime/Engine/Private/Level.cpp, строка 5046 · function

```
bool ULevel::HasVisibilityChangeRequestPending() const
```

AST · строки 5046–5049

```
5048 Возвращает (OwningWorld && ( OwningWorld->IsLevelMakingVisible(this) || OwningWorld->IsLevelMakingInvisible(this) ) )
```

<a id="sym-1331374"></a>

## ULevel::RepairLevelScript

Source/Runtime/Engine/Private/Level.cpp, строка 5052 · function

```
void ULevel::RepairLevelScript()
```

AST · строки 5052–5093

```
5055 Если (LevelScriptActor)
5057   Если (ULevelScriptBlueprint* LevelBlueprint = Cast<ULevelScriptBlueprint>(LevelScriptActor->GetClass()->ClassGeneratedBy))
5059     Вызывает FBlueprintEditorUtils::FixLevelScriptActorBindings(LevelScriptActor, LevelBlueprint)
5064 Если (LevelScriptActor && !MultipleLSAsNotification.IsValid() && OwningWorld && OwningWorld->WorldType == EWorldType::Editor)
5067   Объявляет — TArray<ALevelScriptActor*> SiblingLSAs = LevelScriptActor->FindSiblingLevelScriptActors();
5069   Если (!SiblingLSAs.IsEmpty())
5071     Вызывает UE_LOGF(LogLevel, Error, "Detected more than one LevelScriptActor in map '%ls'. This can lead to duplicate level blueprint operations during play.", *GetPathName())
5073     Объявляет — FNotificationInfo Info(LOCTEXT("MultipleLSAsPopupTitle", "Map Corruption: Multiple Level Script Actors"));
5074     Записывает в Info.ExpireDuration значение 10.0f
5075     Записывает в Info.bFireAndForget значение true
5076     Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
5078     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("MultipleLSAsPopupBeginRepair", "Repair Map"), LOCTEXT("MultipleLSAsBeginRepairTT", "Repairing the map by deleting extra LevelScriptActors"), FSimpleDelegate::CreateUObject(this, &ULevel::OnMultipleLSAsPopupClicked)))
5079     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("MultipleLSAsPopupDismiss", "Dismiss"), LOCTEXT("MultipleLSAsPopupDismissTT", "Dismiss this notification"), FSimpleDelegate::CreateUObject(this, &ULevel::OnMultipleLSAsPopupDismissed)))
5081     Записывает в MultipleLSAsNotification значение FSlateNotificationManager::Get().AddNotification(Info)
5082     Вызывает MultipleLSAsNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
5088 Если (!LevelScriptActor && LevelScriptBlueprint && !LevelScriptBlueprint->bIsRegeneratingOnLoad && OwningWorld && OwningWorld->IsEditorWorld() && !OwningWorld->IsGameWorld())
5091   Вызывает RegenerateLevelScriptActor()
```

<a id="sym-1331375"></a>

## ULevel::RegenerateLevelScriptActor

Source/Runtime/Engine/Private/Level.cpp, строка 5095 · function

```
void ULevel::RegenerateLevelScriptActor()
```

AST · строки 5095–5143

```
5097 Вызывает check(LevelScriptBlueprint)
5099 Объявляет — bool bResetDebugObject = false;
5101 Объявляет — UClass* SpawnClass = (LevelScriptBlueprint->GeneratedClass) ? LevelScriptBlueprint->GeneratedClass : LevelScriptBlueprint->SkeletonGeneratedClass;
5103 Если (SpawnClass)
5106   Если (LevelScriptActor)
5109     Если (LevelScriptBlueprint->GetObjectBeingDebugged() == LevelScriptActor)
5111       Записывает в bResetDebugObject значение true
5112       Вызывает LevelScriptBlueprint->SetObjectBeingDebugged(nullptr)
5115     Вызывает LevelScriptActor->MarkAsGarbage()
5116     Записывает в LevelScriptActor значение nullptr
5119   Вызывает check(OwningWorld)
5121   Объявляет — FActorSpawnParameters SpawnInfo;
5122   Записывает в SpawnInfo.OverrideLevel значение this
5123   Записывает в LevelScriptActor значение OwningWorld->SpawnActor<ALevelScriptActor>(SpawnClass, SpawnInfo)
5125   Если (LevelScriptActor)
5128     Если (bResetDebugObject)
5130       Вызывает LevelScriptBlueprint->SetObjectBeingDebugged(LevelScriptActor)
5133     Вызывает LevelScriptActor->ClearFlags(RF_Transactional)
5134     Вызывает check(LevelScriptActor->GetLevel() == this)
5136     Вызывает FBlueprintEditorUtils::FixLevelScriptActorBindings(LevelScriptActor, LevelScriptBlueprint)
5139 Иначе
5141   Вызывает UE_LOGF(LogLevel, Error, "Skipped regeneration of LevelScriptActor due to blueprint '%ls' having no spawnable class. A probable cause is that the blueprint is deriving from an invalid class, and may not function.", *LevelScriptBlueprint->GetName())
```

<a id="sym-1331376"></a>

## ULevel::RemoveExtraLevelScriptActors

Source/Runtime/Engine/Private/Level.cpp, строка 5145 · function

```
void ULevel::RemoveExtraLevelScriptActors()
```

AST · строки 5145–5163

```
5147 Если (LevelScriptActor)
5149   Объявляет — TArray<ALevelScriptActor*> ExtraLSAs = LevelScriptActor->FindSiblingLevelScriptActors();
5151   Если (ExtraLSAs.Num() > 0)
5153     Если (UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>())
5155       Перебор — for (ALevelScriptActor* LSA : ExtraLSAs)
5157         Вызывает UE_LOGF(LogLevel, Log, "Deleting extra LevelScriptActor: %ls", *LSA->GetPathName())
5158         Вызывает EditorActorSubsystem->DestroyActor(LSA)
```

<a id="sym-1331377"></a>

## ULevel::OnMultipleLSAsPopupClicked

Source/Runtime/Engine/Private/Level.cpp, строка 5165 · function

```
void ULevel::OnMultipleLSAsPopupClicked()
```

AST · строки 5165–5169

```
5167 Вызывает RemoveExtraLevelScriptActors()
5168 Вызывает OnMultipleLSAsPopupDismissed()
```

<a id="sym-1331378"></a>

## ULevel::OnMultipleLSAsPopupDismissed

Source/Runtime/Engine/Private/Level.cpp, строка 5171 · function

```
void ULevel::OnMultipleLSAsPopupDismissed()
```

AST · строки 5171–5184

```
5173 Если (MultipleLSAsNotification.IsValid())
5175   Объявляет — TSharedPtr<SNotificationItem> NotifPopup = MultipleLSAsNotification.Pin();
5177   Вызывает NotifPopup->SetCompletionState(SNotificationItem::CS_None)
5178   Вызывает NotifPopup->SetExpireDuration(0.0f)
5179   Вызывает NotifPopup->SetFadeOutDuration(0.0f)
5180   Вызывает NotifPopup->ExpireAndFadeout()
5182   Вызывает MultipleLSAsNotification.Reset()
```

<a id="sym-1331379"></a>

## LineCheckUpdateFn

Source/Runtime/Engine/Private/LevelActor.cpp, строка 76 · function

```
void LineCheckUpdateFn(const FStackTracker::FCallStack & CallStack,void * UserData)
```

AST · строки 76–105

```
78 Если (UserData)
81   Объявляет — LineCheckTracker::FLineCheckData* NewLCData = static_cast<LineCheckTracker::FLineCheckData*>(UserData);
82   Объявляет — LineCheckTracker::FLineCheckData* OldLCData = static_cast<LineCheckTracker::FLineCheckData*>(CallStack.UserData);
84   Обновляет OldLCData->Flags операцией |= с NewLCData->Flags
85   Обновляет OldLCData->IsNonZeroExtent операцией |= с NewLCData->IsNonZeroExtent
87   Если (NewLCData->LineCheckObjsMap.Num() > 0)
89     Цикл — for (TMap<const FName, LineCheckTracker::FLineCheckData::LineCheckObj>::TConstIterator It(NewLCData->LineCheckObjsMap); It; ++It)
91       Объявляет — const LineCheckTracker::FLineCheckData::LineCheckObj &NewObj = It.Value();
93       Объявляет — LineCheckTracker::FLineCheckData::LineCheckObj * OldObj = OldLCData->LineCheckObjsMap.Find(NewObj.ObjectName);
94       Если (OldObj)
96         Обновляет OldObj->Count операцией += с NewObj.Count
98       Иначе
100         Вызывает OldLCData->LineCheckObjsMap.Add(NewObj.ObjectName, NewObj)
```

<a id="sym-1331380"></a>

## LineCheckReportFn

Source/Runtime/Engine/Private/LevelActor.cpp, строка 110 · function

```
void LineCheckReportFn(const FStackTracker::FCallStack & CallStack,uint64 TotalStackCount,FOutputDevice & Ar)
```

AST с фрагментами · строки 110–130

```
113 Объявляет — LineCheckTracker::FLineCheckData* const LCData = static_cast<LineCheckTracker::FLineCheckData*>(CallStack.UserData);
114 Если (LCData)
116   Объявляет — FString UserOutput = LINE_TERMINATOR TEXT(",,,");
117   Обновляет UserOutput операцией += с (LCData->IsNonZeroExtent ? TEXT( "NonZeroExtent") : TEXT("ZeroExtent"))
119   Цикл — for (TMap<const FName, LineCheckTracker::FLineCheckData::LineCheckObj>::TConstIterator It(LCData->LineCheckObjsMap); It; ++It)
121     Обновляет UserOutput операцией += с LINE_TERMINATOR TEXT(",,,")
122     Объявляет — const LineCheckTracker::FLineCheckData::LineCheckObj &CurObj = It.Value();
123     Обновляет UserOutput операцией += с FString::Printf(TEXT("%s (%d) : %s"), *CurObj.ObjectName.ToString(), CurObj.Count, *CurObj.DetailedInfo)
126   Обновляет UserOutput операцией += с LINE_TERMINATOR TEXT(",,,")
128   Вызывает Ar.Log(*UserOutput)
```

<a id="sym-1331381"></a>

## LineCheckTracker::Tick

Source/Runtime/Engine/Private/LevelActor.cpp, строка 133 · function

```
void LineCheckTracker::Tick()
```

AST · строки 133–151

```
135 Если (bIsTrackingEnabled && LineCheckStackTracker)
138   Если (TraceCountForSpikeDump > 0)
141     Если (CurrentCountForSpike > TraceCountForSpikeDump)
143       Вызывает DumpLineChecks(5)
146     Вызывает ResetLineChecks()
149   Записывает в CurrentCountForSpike значение 0
```

<a id="sym-1331382"></a>

## LineCheckTracker::SetSpikeMinTraceCount

Source/Runtime/Engine/Private/LevelActor.cpp, строка 154 · function

```
void LineCheckTracker::SetSpikeMinTraceCount(int32 MinTraceCount)
```

AST · строки 154–158

```
156 Записывает в TraceCountForSpikeDump значение FMath::Max(0, MinTraceCount)
157 Вызывает UE_LOGF(LogSpawn, Log, "Line trace spike count is %d.", TraceCountForSpikeDump)
```

<a id="sym-1331383"></a>

## LineCheckTracker::DumpLineChecks

Source/Runtime/Engine/Private/LevelActor.cpp, строка 161 · function

```
void LineCheckTracker::DumpLineChecks(int32 Threshold)
```

AST · строки 161–178

```
163 Если ( LineCheckStackTracker )
165   Объявляет — const FString Filename = FString::Printf(TEXT("%sLineCheckLog-%s.csv"), *FPaths::ProjectLogDir(), *FDateTime::Now().ToString());
166   Объявляет — FOutputDeviceFile OutputFile(*Filename);
167   Вызывает LineCheckStackTracker->DumpStackTraces( Threshold, OutputFile )
168   Вызывает OutputFile.TearDown()
171 Если ( LineCheckScriptStackTracker )
173   Объявляет — const FString Filename = FString::Printf(TEXT("%sScriptLineCheckLog-%s.csv"), *FPaths::ProjectLogDir(), *FDateTime::Now().ToString());
174   Объявляет — FOutputDeviceFile OutputFile(*Filename);
175   Вызывает LineCheckScriptStackTracker->DumpStackTraces( Threshold, OutputFile )
176   Вызывает OutputFile.TearDown()
```

<a id="sym-1331384"></a>

## LineCheckTracker::ResetLineChecks

Source/Runtime/Engine/Private/LevelActor.cpp, строка 181 · function

```
void LineCheckTracker::ResetLineChecks()
```

AST · строки 181–192

```
183 Если ( LineCheckStackTracker )
185   Вызывает LineCheckStackTracker->ResetTracking()
188 Если ( LineCheckScriptStackTracker )
190   Вызывает LineCheckScriptStackTracker->ResetTracking()
```

<a id="sym-1331385"></a>

## LineCheckTracker::ToggleLineChecks

Source/Runtime/Engine/Private/LevelActor.cpp, строка 195 · function

```
void LineCheckTracker::ToggleLineChecks()
```

AST · строки 195–214

```
197 Записывает в bIsTrackingEnabled значение !bIsTrackingEnabled
198 Вызывает UE_LOGF(LogSpawn, Log, "Line tracing is now %ls.", bIsTrackingEnabled ? TEXT("enabled") : TEXT("disabled"))
200 Записывает в CurrentCountForSpike значение 0
201 Если (LineCheckStackTracker == NULL)
203   Вызывает FPlatformStackWalk::InitStackWalking()
204   Записывает в LineCheckStackTracker значение new FStackTracker(LineCheckUpdateFn, LineCheckReportFn)
207 Если (LineCheckScriptStackTracker == NULL)
209   Записывает в LineCheckScriptStackTracker значение new FScriptStackTracker()
212 Вызывает LineCheckStackTracker->ToggleTracking()
213 Вызывает LineCheckScriptStackTracker->ToggleTracking()
```

<a id="sym-1331386"></a>

## LineCheckTracker::CaptureLineCheck

Source/Runtime/Engine/Private/LevelActor.cpp, строка 217 · function

```
void LineCheckTracker::CaptureLineCheck(int32 LineCheckFlags,const FVector * Extent,const FFrame * ScriptStackFrame,const UObject * Object)
```

AST · строки 217–252

```
219 Если (LineCheckStackTracker == NULL || LineCheckScriptStackTracker == NULL)
221   Завершает вызов без значения
224 Если (ScriptStackFrame)
226   Объявляет — int32 EntriesToIgnore = 0;
227   Вызывает LineCheckScriptStackTracker->CaptureStackTrace(ScriptStackFrame, EntriesToIgnore)
229 Иначе
231   Объявляет — FLineCheckData* const LCData = static_cast<FLineCheckData*>(FMemory::Malloc(sizeof(FLineCheckData)));
232   Вызывает FMemory::Memset(LCData, 0, sizeof(FLineCheckData))
233   Записывает в LCData->Flags значение LineCheckFlags
234   Записывает в LCData->IsNonZeroExtent значение (Extent && !Extent->IsZero()) ? true : false
235   Объявляет — FLineCheckData::LineCheckObj LCObj;
236   Если (Object)
238     Записывает в LCObj значение FLineCheckData::LineCheckObj(Object->GetFName(), 1, Object->GetDetailedInfo())
240   Иначе
242     Записывает в LCObj значение FLineCheckData::LineCheckObj(NAME_None, 1, TEXT("Unknown"))
245   Вызывает LCData->LineCheckObjsMap.Add(LCObj.ObjectName, LCObj)
247   Объявляет — int32 EntriesToIgnore = 3;
248   Вызывает LineCheckStackTracker->CaptureStackTrace(EntriesToIgnore, static_cast<void*>(LCData))
250   Операция — CurrentCountForSpike++
```

<a id="sym-1331387"></a>

## FActorGUIDGenerator::FActorGUIDGenerator

Source/Runtime/Engine/Private/LevelActor.cpp, строка 281 · function

```
FActorGUIDGenerator::FActorGUIDGenerator()
```

AST с фрагментами · строки 281–310

```
282 Инициализирует — : Origin(FDateTime(2020, 1, 1)) , Counter(0)
285 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<uint8> MACAddress = FPlatformMisc::GetMacAddress();
287 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (MACAddress.Num() == 6)
291 Вызывает FMemory::Memcpy(UniqueID, MACAddress.GetData(), 6)
293 Вложенное определение — else if (IsRunningCommandlet())
297 Операция — else { const FString EpicAccountId = FPlatformMisc::GetEpicAccountId()
300 Объявляет — const uint32 UniqueUserId = GetTypeHash(EpicAccountId) ^ FPlatformProcess::GetCurrentProcessId();
301 Объявляет — const uint64 ElapsedUs = FDateTime::Now().GetTicks();
303 Записывает в UniqueID[0] значение UniqueUserId & 0xff
304 Записывает в UniqueID[1] значение (UniqueUserId >> 8) & 0xff
305 Записывает в UniqueID[2] значение (UniqueUserId >> 16) & 0xff
306 Записывает в UniqueID[3] значение (UniqueUserId >> 24) & 0xff
307 Записывает в UniqueID[4] значение ElapsedUs & 0xff
308 Записывает в UniqueID[5] значение (ElapsedUs >> 8) & 0xff
```

<a id="sym-1331388"></a>

## FActorGUIDGenerator::NewActorGUID

Source/Runtime/Engine/Private/LevelActor.cpp, строка 312 · function

```
FName FActorGUIDGenerator::NewActorGUID(FName BaseName)
```

AST · строки 312–341

```
314 Объявляет — uint8 HighPart[9];
316 Объявляет — const FDateTime Now = FDateTime::Now();
317 Вызывает check(Now > Origin)
319 Объявляет — const FTimespan Elapsed = FDateTime::Now() - Origin;
320 Объявляет — const uint64 ElapsedUs = (uint64)Elapsed.GetTotalMilliseconds() * 1000 + (Counter++ % 1000);
323 Вызывает FMemory::Memcpy(HighPart, UniqueID, 6)
326 Объявляет — const uint64 ElapsedUsHighPart = ElapsedUs >> 30;
327 Вызывает FMemory::Memcpy(HighPart + 6, &ElapsedUsHighPart, 3)
330 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> StringBuilder;
331 Обновляет StringBuilder операцией += с BaseName.ToString()
332 Обновляет StringBuilder операцией += с TEXT("_UAID_")
334 Цикл — for (uint32 i=0; i<9; i++)
336   Обновляет StringBuilder операцией += с NibbleToTChar(HighPart[i] >> 4)
337   Обновляет StringBuilder операцией += с NibbleToTChar(HighPart[i] & 15)
340 Возвращает FName(*StringBuilder, (ElapsedUs & 0x3fffffff) | (1 << 30))
```

<a id="sym-1331389"></a>

## FActorSpawnUtils::MakeUniqueActorName

Source/Runtime/Engine/Private/LevelActor.cpp, строка 349 · function

```
FName FActorSpawnUtils::MakeUniqueActorName(ULevel * Level,const UClass * Class,FName BaseName,bool bGloballyUnique)
```

AST · строки 349–369

```
351 Объявляет — FName NewActorName;
353 Если (bGloballyUnique)
355   Объявляет — static FActorGUIDGenerator ActorGUIDGenerator;
357   Тело цикла — do
359     Записывает в NewActorName значение ActorGUIDGenerator.NewActorGUID(BaseName)
357   Условие продолжения — (StaticFindObjectFast(nullptr, Level, NewActorName))
363 Иначе
365   Записывает в NewActorName значение MakeUniqueObjectName(Level, Class, BaseName)
368 Возвращает NewActorName
```

<a id="sym-1331390"></a>

## FActorSpawnUtils::IsGloballyUniqueName

Source/Runtime/Engine/Private/LevelActor.cpp, строка 371 · function

```
bool FActorSpawnUtils::IsGloballyUniqueName(FName Name)
```

AST · строки 371–397

```
373 Если (Name.GetNumber() & (1 << 30))
375   Объявляет — const FString PlainName = Name.GetPlainNameString();
376   Объявляет — const int32 PlainNameLen = PlainName.Len();
379   Если (PlainNameLen >= 24)
381     Если (!FCString::Strnicmp(*PlainName + PlainNameLen - 24, TEXT("_UAID_"), 6))
383       Цикл — for (uint32 i=0; i<18; i++)
385         Если (!CheckTCharIsHex(PlainName[PlainNameLen - i - 1]))
387           Возвращает false
391       Возвращает true
396 Возвращает false
```

<a id="sym-1331391"></a>

## FActorSpawnUtils::GetBaseName

Source/Runtime/Engine/Private/LevelActor.cpp, строка 399 · function

```
FName FActorSpawnUtils::GetBaseName(FName Name)
```

AST · строки 399–408

```
401 Если (IsGloballyUniqueName(Name))
404   Возвращает *Name.GetPlainNameString().LeftChop(24)
407 Возвращает *Name.GetPlainNameString()
```

<a id="sym-1331392"></a>

## UWorld::SpawnActorAbsolute

Source/Runtime/Engine/Private/LevelActor.cpp, строка 418 · function

```
AActor * UWorld::SpawnActorAbsolute(UClass * Class,FTransform const & AbsoluteTransform,const FActorSpawnParameters & SpawnParameters)
```

AST · строки 418–437

```
420 Объявляет — AActor* Template = SpawnParameters.Template;
422 Если (!Template)
425   Записывает в Template значение Class->GetDefaultObject<AActor>()
428 Объявляет — FTransform NewTransform = AbsoluteTransform;
429 Объявляет — USceneComponent* TemplateRootComponent = (Template)? Template->GetRootComponent() : NULL;
430 Если (TemplateRootComponent)
432   Вызывает TemplateRootComponent->UpdateComponentToWorld()
433   Записывает в NewTransform значение TemplateRootComponent->GetComponentToWorld().Inverse() * NewTransform
436 Возвращает SpawnActor(Class, &NewTransform, SpawnParameters)
```

<a id="sym-1331393"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Private/LevelActor.cpp, строка 439 · function

```
AActor * UWorld::SpawnActor(UClass * Class,FVector const * Location,FRotator const * Rotation,const FActorSpawnParameters & SpawnParameters)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 439–452

```
441 Объявляет — FTransform Transform;
442 Если (Location)
444   Вызывает Transform.SetLocation(*Location)
446 Если (Rotation)
448   Вызывает Transform.SetRotation(FQuat(*Rotation))
451 Возвращает SpawnActor(Class, &Transform, SpawnParameters)
```

<a id="sym-1331394"></a>

## UWorld::SpawnActor

Source/Runtime/Engine/Private/LevelActor.cpp, строка 456 · function

```
AActor * UWorld::SpawnActor(UClass * Class,FTransform const * UserTransformPtr,const FActorSpawnParameters & SpawnParameters)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST с фрагментами · строки 456–800

```
458 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpawnActorTime)
459 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ActorSpawning)
461 Ветка препроцессора — #if WITH_EDITORONLY_DATA
462   Вызывает check( CurrentLevel )
463   Вызывает check(GIsEditor || (CurrentLevel == PersistentLevel))
464   Ветка препроцессора — #else
465     Объявляет — ULevel* CurrentLevel = PersistentLevel;
469 Если ( !Class )
471   Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because no class was specified" )
472   Возвращает NULL
475 Вызывает SCOPE_TIME_GUARD_NAMED_MS(TEXT("SpawnActor Of Type"), Class->GetFName(), 2)
477 Ветка препроцессора — #if ENABLE_SPAWNACTORTIMER
478   Объявляет — FScopedSpawnActorTimer SpawnTimer(Class->GetFName(), SpawnParameters.bDeferConstruction ? ESpawnActorTimingType::SpawnActorDeferred : ESpawnActorTimingType::SpawnActorNonDeferred);
481 Если ( Class->HasAnyClassFlags(CLASS_Deprecated) )
483   Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because class %ls is deprecated", *Class->GetName() )
484   Возвращает NULL
486 Если ( Class->HasAnyClassFlags(CLASS_Abstract) )
488   Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because class %ls is abstract", *Class->GetName() )
489   Возвращает NULL
491 Иначе
491   Если ( !Class->IsChildOf(AActor::StaticClass()) )
493     Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because %ls is not an actor class", *Class->GetName() )
494     Возвращает NULL
496   Иначе
496     Если (SpawnParameters.Template != NULL && SpawnParameters.Template->GetClass() != Class)
498       Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because template class (%ls) does not match spawn class (%ls)", *SpawnParameters.Template->GetClass()->GetName(), *Class->GetName())
499       Если (!SpawnParameters.bNoFail)
501         Возвращает NULL
504     Иначе
504       Если (bIsRunningConstructionScript && !SpawnParameters.bAllowDuringConstructionScript)
506         Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because we are running a ConstructionScript (%ls)", *Class->GetName() )
507         Возвращает NULL
509       Иначе
509         Если (bIsTearingDown)
511           Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because we are in the process of tearing down the world")
512           Возвращает NULL
514         Иначе
514           Если (UserTransformPtr && UserTransformPtr->ContainsNaN())
516             Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because the given transform (%ls) is invalid", *(UserTransformPtr->ToString()))
517             Возвращает NULL
519 Ветка препроцессора — #if !WITH_EDITOR
520   Объявляет — else if (SpawnParameters.bForceGloballyUniqueName && !SpawnParameters.Name.IsNone())
522   Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because a globally unique name was requested and an actor name was provided (%ls)", *SpawnParameters.Name.ToString())
523   Возвращает NULL
525   Ветка препроцессора — #else
526     Если (SpawnParameters.OverridePackage && SpawnParameters.bCreateActorPackage)
528       Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because both the OverridePackage and bCreateActorPackage are set")
529       Возвращает nullptr
533 Объявляет — ULevel* LevelToSpawnIn = SpawnParameters.OverrideLevel;
534 Если (LevelToSpawnIn == NULL)
537   Записывает в LevelToSpawnIn значение (SpawnParameters.Owner != NULL) ? SpawnParameters.Owner->GetLevel() : ToRawPtr(CurrentLevel)
541 Объявляет — AActor* Template = SpawnParameters.Template ? SpawnParameters.Template : Class->GetDefaultObject<AActor>();
542 Вызывает check(Template)
544 Объявляет — FName NewActorName = SpawnParameters.Name;
545 Объявляет — UPackage* ExternalPackage = nullptr;
546 Объявляет — bool bNeedGloballyUniqueName = false;
548 Ветка препроцессора — #if WITH_EDITOR
550   Если (SpawnParameters.OverridePackage)
552     Записывает в ExternalPackage значение SpawnParameters.OverridePackage
553     Записывает в bNeedGloballyUniqueName значение true
555   Иначе
555     Если (LevelToSpawnIn->ShouldCreateNewExternalActors() && SpawnParameters.bCreateActorPackage && !(SpawnParameters.ObjectFlags & RF_Transient))
557       Записывает в bNeedGloballyUniqueName значение CastChecked<AActor>(Class->GetDefaultObject())->SupportsExternalPackaging()
560   Если (!GIsEditor)
562     Записывает в bNeedGloballyUniqueName значение false
564   Ветка препроцессора — #else
566     Обновляет bNeedGloballyUniqueName операцией |= с SpawnParameters.bForceGloballyUniqueName
569 Если (NewActorName.IsNone())
572   Объявляет — const FName BaseName = Template->HasAnyFlags(RF_ClassDefaultObject) ? Class->GetFName() : *Template->GetFName().GetPlainNameString();
574   Записывает в NewActorName значение FActorSpawnUtils::MakeUniqueActorName(LevelToSpawnIn, Template->GetClass(), BaseName, bNeedGloballyUniqueName)
576 Иначе
576   Если (StaticFindObjectFast(nullptr, LevelToSpawnIn, NewActorName) || ((bNeedGloballyUniqueName != FActorSpawnUtils::IsGloballyUniqueName(NewActorName)) && (SpawnParameters.NameMode == FActorSpawnParameters::ESpawnActorNameMode::Requested)))
579     Выбор ветви — switch(SpawnParameters.NameMode)
581       Ветка FActorSpawnParameters::ESpawnActorNameMode::Requested
582         Записывает в NewActorName значение FActorSpawnUtils::MakeUniqueActorName(LevelToSpawnIn, Template->GetClass(), FActorSpawnUtils::GetBaseName(NewActorName), bNeedGloballyUniqueName)
583         Выходит из ближайшего цикла или switch — break;
585       Ветка FActorSpawnParameters::ESpawnActorNameMode::Required_Fatal
586         Вызывает UE_LOGF(LogSpawn, Fatal, "Cannot generate unique name for '%ls' in level '%ls'.", *NewActorName.ToString(), *LevelToSpawnIn->GetFullName())
587         Возвращает nullptr
589       Ветка FActorSpawnParameters::ESpawnActorNameMode::Required_ErrorAndReturnNull
590         Вызывает UE_LOGF(LogSpawn, Error, "Cannot generate unique name for '%ls' in level '%ls'.", *NewActorName.ToString(), *LevelToSpawnIn->GetFullName())
591         Возвращает nullptr
593       Ветка FActorSpawnParameters::ESpawnActorNameMode::Required_ReturnNull
594         Возвращает nullptr
596       Ветка default
597         Вызывает check(0)
602 Если (!CanCreateInCurrentContext(Template))
604   Вызывает UE_LOGF(LogSpawn, Warning, "Unable to spawn class '%ls' due to client/server context.", *Class->GetName() )
605   Возвращает NULL
608 Ветка препроцессора — #if WITH_EDITOR
609   Если (bNeedGloballyUniqueName && !ExternalPackage)
611     Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ActorPath;
612     Обновляет ActorPath операцией += с LevelToSpawnIn->GetPathName()
613     Обновляет ActorPath операцией += с TEXT(".")
614     Обновляет ActorPath операцией += с NewActorName.ToString()
617     Записывает в ExternalPackage значение ULevel::CreateActorPackage(LevelToSpawnIn->GetPackage(), LevelToSpawnIn->GetActorPackagingScheme(), *ActorPath)
621 Объявляет — FTransform const UserTransform = UserTransformPtr ? *UserTransformPtr : FTransform::Identity;
624 Объявляет — ESpawnActorCollisionHandlingMethod CollisionHandlingMethod = Template->SpawnCollisionHandlingMethod;
627 Если (SpawnParameters.SpawnCollisionHandlingOverride != ESpawnActorCollisionHandlingMethod::Undefined)
629   Записывает в CollisionHandlingMethod значение SpawnParameters.SpawnCollisionHandlingOverride
633 Если (SpawnParameters.bNoFail)
635   Если (CollisionHandlingMethod == ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding)
637     Записывает в CollisionHandlingMethod значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
639   Иначе
639     Если (CollisionHandlingMethod == ESpawnActorCollisionHandlingMethod::DontSpawnIfColliding)
641       Записывает в CollisionHandlingMethod значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
647 Если (CollisionHandlingMethod == ESpawnActorCollisionHandlingMethod::DontSpawnIfColliding)
649   Объявляет — USceneComponent* const TemplateRootComponent = Template->GetRootComponent();
653   Объявляет — FTransform const FinalRootComponentTransform = TemplateRootComponent ? FTransform(TemplateRootComponent->GetRelativeRotation(), TemplateRootComponent->GetRelativeLocation(), TemplateRootComponent->GetRelativeScale3D()) * UserTransform : UserTransform;
658   Объявляет — FVector const FinalRootLocation = FinalRootComponentTransform.GetLocation();
659   Объявляет — FRotator const FinalRootRotation = FinalRootComponentTransform.Rotator();
661   Если (EncroachingBlockingGeometry(Template, FinalRootLocation, FinalRootRotation))
664     Вызывает UE_LOGF(LogSpawn, Log, "SpawnActor failed because of collision at the spawn location [%ls] for [%ls]", *FinalRootLocation.ToString(), *Class->GetName())
665     Возвращает nullptr
669 Объявляет — EObjectFlags ActorFlags = SpawnParameters.ObjectFlags;
672 Объявляет — AActor* const Actor = NewObject<AActor>(LevelToSpawnIn, Class, NewActorName, ActorFlags, Template, false/*bCopyTransientsFromClassDefaults*/, nullptr/*InInstanceGraph*/, ExternalPackage);
674 Вызывает check(Actor)
675 Вызывает check(Actor->GetLevel() == LevelToSpawnIn)
677 Ветка препроцессора — #if WITH_EDITOR
683   Если (SpawnParameters.bHideFromSceneOutliner)
685     Объявляет — FSetActorHiddenInSceneOutliner SetActorHidden(Actor);
687   Записывает в Actor->bIsEditorPreviewActor значение SpawnParameters.bTemporaryEditorActor
691 Ветка препроцессора — #if ENABLE_SPAWNACTORTIMER
692   Вызывает SpawnTimer.SetActorName(Actor->GetFName())
695 Ветка препроцессора — #if WITH_EDITOR
696   Если (SpawnParameters.InitialActorLabel.Len() != 0)
698     Вызывает Actor->SetInitialActorLabel(SpawnParameters.InitialActorLabel)
700   Иначе
702     Вызывает Actor->ClearActorLabel()
706   Объявляет — FGuid ActorGuid;
707   Если (SpawnParameters.OverrideActorGuid.IsValid())
709     Записывает в ActorGuid значение SpawnParameters.OverrideActorGuid
711   Иначе
711     Если (IsRunningCookCommandlet())
714       Записывает в ActorGuid значение FGuid::NewDeterministicGuid(Actor->GetPathName())
716     Иначе
718       Записывает в ActorGuid значение FGuid::NewGuid()
722   Объявляет — FSetActorGuid SetActorGuid(Actor, ActorGuid);
725 Если (SpawnParameters.OverrideParentComponent)
727   Вызывает FActorParentComponentSetter::Set(Actor, SpawnParameters.OverrideParentComponent)
730 Если (SpawnParameters.CustomPreSpawnInitialization)
732   Вызывает SpawnParameters.CustomPreSpawnInitialization(Actor)
735 Если ( GUndo )
737   Вызывает ModifyLevel( LevelToSpawnIn )
739 Вызывает LevelToSpawnIn->TryAddActorToList( Actor, /*bAddUnique*/false)
741 Ветка препроцессора — #if PERF_SHOW_MULTI_PAWN_SPAWN_FRAMES
742   Если ( Cast<APawn>(Actor) )
744     Объявляет — FString PawnName = FString::Printf(TEXT("%d: %s"), ThisFramePawnSpawns.Num(), *Actor->GetPathName());
745     Вызывает ThisFramePawnSpawns.Add(PawnName)
750 Записывает в Actor->SpawnCollisionHandlingMethod значение CollisionHandlingMethod
753 Вызывает OnActorPreSpawnInitialization.Broadcast(Actor)
755 Вызывает Actor->PostSpawnInitialize(UserTransform, SpawnParameters.Owner, SpawnParameters.Instigator, SpawnParameters.IsRemoteOwned(), SpawnParameters.bNoFail, SpawnParameters.bDeferConstruction, SpawnParameters.TransformScaleMethod)
758 Если (ExternalPackage)
760   Вызывает ExternalPackage->MarkPackageDirty()
763 Если (!IsValid(Actor) && !SpawnParameters.bNoFail)
765   Вызывает UE_LOGF(LogSpawn, Log, "SpawnActor failed because the spawned actor %ls is invalid", *Actor->GetPathName())
766   Возвращает NULL
771 Если (!UE::Gameplay::CVars::bDelayOnActorSpawnedUntilFinishedSpawning)
774   Вызывает OnActorSpawned.Broadcast(Actor)
777 Вызывает Actor->CheckDefaultSubobjects()
779 Ветка препроцессора — #if WITH_EDITOR
780   Если (GIsEditor)
782     Если (Actor->IsAsset() && Actor->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
784       Вызывает FAssetRegistryModule::AssetCreated(Actor)
787     Вызывает GEngine->BroadcastLevelActorAdded(Actor)
793 Если (!UE::Gameplay::CVars::bDelayOnActorSpawnedUntilFinishedSpawning)
796   Вызывает AddNetworkActor( Actor )
799 Возвращает Actor
```

<a id="sym-1331395"></a>

## UWorld::SpawnBrush

Source/Runtime/Engine/Private/LevelActor.cpp, строка 802 · function

```
ABrush * UWorld::SpawnBrush()
```

AST · строки 802–809

```
804 Объявляет — FActorSpawnParameters SpawnInfo;
805 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
806 Объявляет — ABrush* const Result = SpawnActor<ABrush>( SpawnInfo );
807 Вызывает check(Result)
808 Возвращает Result
```

<a id="sym-1331396"></a>

## UWorld::EditorDestroyActor

Source/Runtime/Engine/Private/LevelActor.cpp, строка 816 · function

```
bool UWorld::EditorDestroyActor(AActor * ThisActor,bool bShouldModifyLevel)
```

AST · строки 816–826

```
818 Вызывает FNavigationSystem::OnActorUnregistered(*ThisActor)
820 Объявляет — bool bReturnValue = DestroyActor( ThisActor, false, bShouldModifyLevel );
821 Если (UWorld* World = ThisActor->GetWorld())
823   Вызывает World->BroadcastLevelsChanged()
825 Возвращает bReturnValue
```

<a id="sym-1331397"></a>

## UWorld::DestroyActor

Source/Runtime/Engine/Private/LevelActor.cpp, строка 839 · function

```
bool UWorld::DestroyActor(AActor * ThisActor,bool bNetForce,bool bShouldModifyLevel)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

Текст тела в диапазоне Ctags · строки 839–1066

```
841 Строка реализации — SCOPE_CYCLE_COUNTER(STAT_DestroyActor);
842 Строка реализации — CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ActorDestroying);
844 Строка реализации — check(ThisActor);
845 Строка реализации — check(ThisActor->IsValidLowLevel());
848 Строка реализации — SCOPE_CYCLE_UOBJECT(ThisActor, ThisActor);
850 Условие в исходнике — if (ThisActor->GetWorld() == NULL)
852 Строка реализации — UE_LOGF(LogSpawn, Warning, "Destroying %ls, which doesn't have a valid world pointer", *ThisActor->GetPathName());
857 Условие в исходнике — if (ThisActor->IsPendingKillPending())
859 Возвращает — return true;
864 Условие в исходнике — if (GetWorldSettings() == ThisActor)
866 Возвращает — return false;
870 Условие в исходнике — if( IsGameWorld() )
874 Строка реализации — const bool bIsNetworkedActor = ThisActor->GetLocalRole() != ROLE_None;
877 Строка реализации — const bool bCanDestroyNetworkActor = ThisActor->GetLocalRole() == ROLE_Authority || bNetForce || ThisActor->bNetTemporary;
878 Условие в исходнике — if (bIsNetworkedActor && !bCanDestroyNetworkActor)
880 Возвращает — return false;
883 Строка реализации — const bool bCanDestroyNonNetworkActor = !!CVarAllowDestroyNonNetworkActors.GetValueOnAnyThread();
884 Условие в исходнике — if (!bIsNetworkedActor && !bCanDestroyNonNetworkActor)
886 Возвращает — return false;
889 Условие в исходнике — if (ThisActor->DestroyNetworkActorHandled())
893 Возвращает — return false;
896 Условие в исходнике — if (ThisActor->IsActorBeginningPlay()
897 Директива препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
898 Строка реализации — && IsActorTickAndUserCallbacksEnabled()
899 Директива препроцессора — #endif
900 Строка реализации — )
902 Строка реализации — FSetActorWantsDestroyDuringBeginPlay SetActorWantsDestroyDuringBeginPlay(ThisActor);
903 Возвращает — return true; // while we didn't actually destroy it now, we are going to, so tell the calling code it succeeded
906 Альтернативная ветвь — else
908 Строка реализации — ThisActor->Modify();
912 Строка реализации — FMarkActorIsBeingDestroyed MarkActorIsBeingDestroyed(ThisActor);
914 Директива препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
916 Условие в исходнике — if (IsActorTickAndUserCallbacksEnabled())
918 Директива препроцессора — #endif
921 Строка реализации — IStreamingManager::Get().NotifyActorDestroyed( ThisActor );
923 Строка реализации — OnActorDestroyed.Broadcast(ThisActor);
926 Строка реализации — ThisActor->Destroyed();
929 Строка реализации — TArray<AActor*> AttachedActors;
930 Строка реализации — ThisActor->GetAttachedActors(AttachedActors);
932 Условие в исходнике — if (AttachedActors.Num() > 0)
934 Строка реализации — TInlineComponentArray<USceneComponent*> SceneComponents;
935 Строка реализации — ThisActor->GetComponents(SceneComponents);
937 Цикл — for (TArray< AActor* >::TConstIterator AttachedActorIt(AttachedActors); AttachedActorIt; ++AttachedActorIt)
939 Строка реализации — AActor* ChildActor = *AttachedActorIt;
940 Условие в исходнике — if (ChildActor != NULL)
942 Цикл — for (USceneComponent* SceneComponent : SceneComponents)
944 Строка реализации — ChildActor->DetachAllSceneComponents(SceneComponent, FDetachmentTransformRules::KeepWorldTransform);
946 Директива препроцессора — #if WITH_EDITOR
947 Условие в исходнике — if( GIsEditor )
949 Строка реализации — GEngine->BroadcastLevelActorDetached(ChildActor, ThisActor);
951 Директива препроцессора — #endif
957 Строка реализации — USceneComponent* RootComp = ThisActor->GetRootComponent();
958 Условие в исходнике — if( RootComp != nullptr && RootComp->GetAttachParent() != nullptr)
960 Строка реализации — AActor* OldParentActor = RootComp->GetAttachParent()->GetOwner();
961 Условие в исходнике — if (OldParentActor)
964 Строка реализации — OldParentActor->Modify(/*bAlwaysMarkDirty=*/false);
967 Строка реализации — ThisActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform);
969 Директива препроцессора — #if WITH_EDITOR
970 Условие в исходнике — if( GIsEditor )
972 Строка реализации — GEngine->BroadcastLevelActorDetached(ThisActor, OldParentActor);
974 Директива препроцессора — #endif
977 Директива препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
978 Строка реализации — } // if (bEnableActorTickAndUserCallbacks)
979 Директива препроцессора — #endif
981 Строка реализации — ThisActor->ClearComponentOverlaps();
984 Условие в исходнике — if( ThisActor->GetOwner() )
986 Строка реализации — ThisActor->SetOwner(NULL);
989 Условие в исходнике — if (ULevel* const ActorLevel = ThisActor->GetLevel())
991 Строка реализации — UDemoNetDriver* DemoDriver = nullptr;
993 Условие в исходнике — if (const FLevelCollection* LevelCollection = ActorLevel->GetCachedLevelCollection())
995 Строка реализации — DemoDriver = LevelCollection->GetDemoNetDriver();
998 Условие в исходнике — if (!DemoDriver)
1000 Строка реализации — DemoDriver = GetDemoNetDriver();
1003 Условие в исходнике — if (!DemoDriver || !DemoDriver->IsPlaying())
1005 Строка реализации — ActorLevel->CreateReplicatedDestructionInfo(ThisActor);
1009 Строка реализации — UE::Net::Private::FNetPropertyConditionManager::Get().NotifyObjectDestroyed(ThisActor);
1012 Условие в исходнике — if (FWorldContext* Context = GEngine->GetWorldContextFromWorld(this))
1014 Цикл — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
1016 Условие в исходнике — if (Driver.NetDriver != nullptr && Driver.NetDriver->ShouldReplicateActor(ThisActor))
1018 Строка реализации — Driver.NetDriver->NotifyActorDestroyed(ThisActor);
1022 Альтернативная ветвь — else if (WorldType != EWorldType::Inactive && !IsRunningCommandlet())
1025 Условие в исходнике — if (!UWorld::WorldTypePreLoadMap.Find(GetOuter()->GetFName()))
1029 Строка реализации — UE_LOGF(LogSpawn, Warning, "UWorld::DestroyActor: World has no context! World: %ls, Actor: %ls", *GetName(), *ThisActor->GetPathName());
1034 Строка реализации — RemoveActor( ThisActor, bShouldModifyLevel );
1037 Условие в исходнике — if ( GIsEditor )
1039 Условие в исходнике — if (!IsGameWorld())
1041 Строка реализации — ThisActor->InvalidateLightingCache();
1044 Директива препроцессора — #if WITH_EDITOR
1045 Строка реализации — GEngine->BroadcastLevelActorDeleted(ThisActor);
1046 Директива препроцессора — #endif
1049 Строка реализации — OnActorRemovedFromWorld.Broadcast(ThisActor);
1052 Строка реализации — ThisActor->UnregisterAllComponents();
1055 Строка реализации — ThisActor->MarkAsGarbage();
1056 Строка реализации — ThisActor->MarkPackageDirty();
1057 Строка реализации — ThisActor->MarkComponentsAsGarbage();
1060 Строка реализации — const bool bRegisterTickFunctions = false;
1061 Строка реализации — const bool bIncludeComponents = true;
1062 Строка реализации — ThisActor->RegisterAllActorTickFunctions(bRegisterTickFunctions, bIncludeComponents);
1065 Возвращает — return true;
```

<a id="sym-1331398"></a>

## UWorld::SpawnPlayActor

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1072 · function

```
APlayerController * UWorld::SpawnPlayActor(UPlayer * NewPlayer,ENetRole RemoteRole,const FURL & InURL,const FUniqueNetIdRepl & UniqueId,FString & Error,uint8 InNetPlayerIndex,int32 InLocalPlayerIdentifier)
```

AST · строки 1072–1117

```
1074 Записывает в Error значение TEXT("")
1077 Объявляет — FString Options;
1078 Цикл — for (int32 i = 0; i < InURL.Op.Num(); i++)
1080   Обновляет Options операцией += с TEXT('?')
1081   Обновляет Options операцией += с InURL.Op[i]
1084 Если (AGameModeBase* const GameMode = GetAuthGameMode())
1087   Объявляет — APlayerController* const NewPlayerController = GameMode->Login(NewPlayer, RemoteRole, *InURL.Portal, Options, UniqueId, Error);
1088   Если (NewPlayerController == NULL)
1090     Вызывает UE_LOGF(LogSpawn, Warning, "Login failed: %ls", *Error)
1091     Возвращает NULL
1094   Если (UNetConnection* Connection = Cast<UNetConnection>(NewPlayer))
1096     Вызывает NewPlayerController->SetClientHandshakeId(Connection->GetClientHandshakeId())
1099   Вызывает UE_LOGF(LogSpawn, Log, "%ls got player %ls [%ls]", *NewPlayerController->GetName(), *NewPlayer->GetName(), UniqueId.IsValid() ? *UniqueId->ToString() : TEXT("Invalid"))
1102   Записывает в NewPlayerController->NetPlayerIndex значение InNetPlayerIndex
1103   Вызывает NewPlayerController->SetRole(ROLE_Authority)
1104   Вызывает NewPlayerController->SetReplicates(RemoteRole != ROLE_None)
1105   Вызывает NewPlayerController->SetLocalPlayerConnectionIdentifier(InLocalPlayerIdentifier)
1106   Если (RemoteRole == ROLE_AutonomousProxy)
1108     Вызывает NewPlayerController->SetAutonomousProxy(true)
1110   Вызывает NewPlayerController->SetPlayer(NewPlayer)
1111   Вызывает GameMode->PostLogin(NewPlayerController)
1112   Возвращает NewPlayerController
1115 Вызывает UE_LOGF(LogSpawn, Warning, "Login failed: No game mode set.")
1116 Возвращает nullptr
```

<a id="sym-1331399"></a>

## UWorld::FindTeleportSpot

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1123 · function

```
bool UWorld::FindTeleportSpot(const AActor * TestActor,FVector & TestLocation,FRotator TestRotation)
```

AST · строки 1123–1260

```
1125 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UWorld_FindTeleportSpot)
1127 Если ( !TestActor || !TestActor->GetRootComponent() )
1129   Возвращает true
1131 Объявляет — FVector Adjust(0.f);
1133 Объявляет — const FVector OriginalTestLocation = TestLocation;
1136 Если ( !EncroachingBlockingGeometry(TestActor, TestLocation, TestRotation, &Adjust) )
1138   Возвращает true
1141 Если ( Adjust.IsNearlyZero() )
1147   Объявляет — UMovementComponent* const MoveComponent = TestActor->FindComponentByClass<UMovementComponent>();
1148   Если (MoveComponent && MoveComponent->UpdatedPrimitive)
1150     Объявляет — UPrimitiveComponent* const PrimComponent = MoveComponent->UpdatedPrimitive;
1151     Объявляет — FCollisionShape shape = PrimComponent->GetCollisionShape();
1152     Если (shape.IsBox() && (Cast<UBoxComponent>(PrimComponent) == nullptr))
1154       Вызывает UE_LOGF(LogPhysics, Warning, "UWorld::FindTeleportSpot called with an actor that is intersecting geometry. Failed to find new location likely due to " "movement component's 'UpdatedComponent' not being a collider component.")
1158   Иначе
1160     Объявляет — USceneComponent* const RootComponent = TestActor->GetRootComponent();
1161     Объявляет — UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(RootComponent);
1162     Если (PrimComponent != nullptr)
1164       Объявляет — FCollisionShape shape = PrimComponent->GetCollisionShape();
1165       Если (shape.IsBox() && (Cast<UBoxComponent>(PrimComponent) == nullptr))
1167         Вызывает UE_LOGF(LogPhysics, Warning, "UWorld::FindTeleportSpot called with an actor that is intersecting geometry. Failed to find new location likely due to " " actor's root component not being a collider component.")
1174   Записывает в TestLocation значение OriginalTestLocation
1175   Возвращает false
1179 Объявляет — const FVector::FReal ZeroThreshold = UE_KINDA_SMALL_NUMBER;
1180 Объявляет — const bool bZeroZ = FMath::IsNearlyZero(Adjust.Z, ZeroThreshold);
1181 Если (!bZeroZ)
1183   Обновляет TestLocation.Z операцией += с Adjust.Z
1184   Если ( !EncroachingBlockingGeometry(TestActor, TestLocation, TestRotation) )
1186     Возвращает true
1189   Записывает в TestLocation значение OriginalTestLocation
1193 Объявляет — const bool bZeroX = FMath::IsNearlyZero(Adjust.X, ZeroThreshold);
1194 Объявляет — const bool bZeroY = FMath::IsNearlyZero(Adjust.Y, ZeroThreshold);
1195 Если (!bZeroX || !bZeroY)
1197   Объявляет — const float X = bZeroX ? 0.f : Adjust.X;
1198   Объявляет — const float Y = bZeroY ? 0.f : Adjust.Y;
1199   Объявляет — FVector Adjustments[8];
1200   Записывает в Adjustments[0] значение FVector(X, Y, 0)
1204   Объявляет — const int32 Iterations = (TestActor->HasActorBegunPlay() ? 1 : 8);
1206   Если (Iterations > 1)
1208     Если (!bZeroX && !bZeroY)
1210       Записывает в Adjustments[1] значение FVector(-X, Y, 0)
1211       Записывает в Adjustments[2] значение FVector( X, -Y, 0)
1212       Записывает в Adjustments[3] значение FVector(-X, -Y, 0)
1213       Записывает в Adjustments[4] значение FVector( Y, X, 0)
1214       Записывает в Adjustments[5] значение FVector(-Y, X, 0)
1215       Записывает в Adjustments[6] значение FVector( Y, -X, 0)
1216       Записывает в Adjustments[7] значение FVector(-Y, -X, 0)
1218     Иначе
1221       Записывает в Adjustments[1] значение FVector(-X, -Y, 0)
1222       Записывает в Adjustments[2] значение FVector( Y, X, 0)
1223       Записывает в Adjustments[3] значение FVector(-Y, -X, 0)
1225       Объявляет — const float D = bZeroY ? X : Y;
1226       Записывает в Adjustments[4] значение FVector( D, D, 0)
1227       Записывает в Adjustments[5] значение FVector( D, -D, 0)
1228       Записывает в Adjustments[6] значение FVector(-D, D, 0)
1229       Записывает в Adjustments[7] значение FVector(-D, -D, 0)
1233   Цикл — for (int i = 0; i < Iterations; ++i)
1235     Записывает в TestLocation значение OriginalTestLocation + Adjustments[i]
1236     Если (!EncroachingBlockingGeometry(TestActor, TestLocation, TestRotation))
1238       Возвращает true
1243   Если (!bZeroZ)
1245     Цикл — for (int i = 0; i < Iterations; ++i)
1247       Записывает в TestLocation значение OriginalTestLocation + Adjustments[i]
1248       Обновляет TestLocation.Z операцией += с Adjust.Z
1249       Если (!EncroachingBlockingGeometry(TestActor, TestLocation, TestRotation))
1251         Возвращает true
1258 Записывает в TestLocation значение OriginalTestLocation
1259 Возвращает false
```

<a id="sym-1331400"></a>

## ComponentEncroachesBlockingGeometry_NoAdjustment

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1263 · function

```
bool ComponentEncroachesBlockingGeometry_NoAdjustment(UWorld const * World,AActor const * TestActor,UPrimitiveComponent const * PrimComp,FTransform const & TestWorldTransform,const TArray<AActor * > & IgnoreActors)
```

AST · строки 1263–1305

```
1265 Объявляет — float const Epsilon = CVarEncroachEpsilon.GetValueOnGameThread();
1267 Если (World && PrimComp)
1269   Объявляет — bool bFoundBlockingHit = false;
1271   Объявляет — ECollisionChannel const BlockingChannel = PrimComp->GetCollisionObjectType();
1272   Объявляет — FCollisionShape const CollisionShape = PrimComp->GetCollisionShape(-Epsilon);
1274   Если (CollisionShape.IsBox() && (Cast<UBoxComponent>(PrimComp) == nullptr))
1278     Если (PrimComp->IsRegistered())
1281       Объявляет — TArray<FOverlapResult> Overlaps;
1282       Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(ComponentEncroachesBlockingGeometry_NoAdjustment), TestActor);
1283       Объявляет — FCollisionResponseParams ResponseParams;
1284       Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
1285       Вызывает Params.AddIgnoredActors(IgnoreActors)
1286       Возвращает World->ComponentOverlapMultiByChannel(Overlaps, PrimComp, TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, Params)
1288     Иначе
1290       Вызывает UE_LOGF(LogPhysics, Log, "Components must be registered in order to be used in a ComponentOverlapMulti call. PriComp: %ls TestActor: %ls", *PrimComp->GetName(), *TestActor->GetName())
1291       Возвращает false
1294   Иначе
1296     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ComponentEncroachesBlockingGeometry_NoAdjustment), false, TestActor);
1297     Объявляет — FCollisionResponseParams ResponseParams;
1298     Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
1299     Вызывает Params.AddIgnoredActors(IgnoreActors)
1300     Возвращает World->OverlapBlockingTestByChannel(TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, CollisionShape, Params, ResponseParams)
1304 Возвращает false
```

<a id="sym-1331401"></a>

## CombineAdjustments

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1307 · function

```
FVector CombineAdjustments(FVector CurrentAdjustment,FVector AdjustmentToAdd)
```

AST · строки 1307–1320

```
1310 Если (CurrentAdjustment.IsZero())
1312   Возвращает AdjustmentToAdd
1315 Объявляет — FVector Projection = AdjustmentToAdd.ProjectOnTo(CurrentAdjustment);
1316 Записывает в Projection значение Projection.GetClampedToMaxSize(CurrentAdjustment.Size())
1318 Объявляет — FVector OrthogalAdjustmentToAdd = AdjustmentToAdd - Projection;
1319 Возвращает CurrentAdjustment + OrthogalAdjustmentToAdd
```

<a id="sym-1331402"></a>

## ComponentEncroachesBlockingGeometry_WithAdjustment

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1323 · function

```
bool ComponentEncroachesBlockingGeometry_WithAdjustment(UWorld const * World,AActor const * TestActor,UPrimitiveComponent const * PrimComp,FTransform const & TestWorldTransform,FVector & OutProposedAdjustment,const TArray<AActor * > & IgnoreActors)
```

AST · строки 1323–1431

```
1326 Записывает в OutProposedAdjustment значение FVector::ZeroVector
1328 Объявляет — float const Epsilon = CVarEncroachEpsilon.GetValueOnGameThread();
1330 Если (World && PrimComp)
1332   Объявляет — bool bFoundBlockingHit = false;
1333   Объявляет — bool bComputePenetrationAdjustment = true;
1335   Объявляет — TArray<FOverlapResult> Overlaps;
1336   Объявляет — ECollisionChannel const BlockingChannel = PrimComp->GetCollisionObjectType();
1337   Объявляет — FCollisionShape const CollisionShape = PrimComp->GetCollisionShape(-Epsilon);
1339   Если (CollisionShape.IsBox() && (Cast<UBoxComponent>(PrimComp) == nullptr))
1344     Если (PrimComp->IsRegistered())
1347       Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(ComponentEncroachesBlockingGeometry_WithAdjustment), TestActor);
1348       Объявляет — FCollisionResponseParams ResponseParams;
1349       Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
1350       Вызывает Params.AddIgnoredActors(IgnoreActors)
1351       Записывает в bFoundBlockingHit значение World->ComponentOverlapMultiByChannel(Overlaps, PrimComp, TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, Params)
1352       Записывает в bComputePenetrationAdjustment значение false
1354     Иначе
1356       Вызывает UE_LOGF(LogPhysics, Log, "Components must be registered in order to be used in a ComponentOverlapMulti call. PriComp: %ls TestActor: %ls", *PrimComp->GetName(), *TestActor->GetName())
1359   Иначе
1362     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ComponentEncroachesBlockingGeometry_WithAdjustment), false, TestActor);
1363     Объявляет — FCollisionResponseParams ResponseParams;
1364     Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
1365     Вызывает Params.AddIgnoredActors(IgnoreActors)
1366     Записывает в bFoundBlockingHit значение World->OverlapMultiByChannel(Overlaps, TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, CollisionShape, Params, ResponseParams)
1370   Если (bFoundBlockingHit && bComputePenetrationAdjustment)
1373     Объявляет — FMTDResult MTDResult;
1374     Объявляет — uint32 NumBlockingHits = 0;
1375     Цикл — for (int32 HitIdx = 0; HitIdx < Overlaps.Num(); HitIdx++)
1377       Объявляет — UPrimitiveComponent* const OverlapComponent = Overlaps[HitIdx].Component.Get();
1379       Если (OverlapComponent && OverlapComponent->GetCollisionResponseToChannel(BlockingChannel) == ECR_Block)
1381         Операция — NumBlockingHits++
1382         Объявляет — FCollisionShape const NonShrunkenCollisionShape = PrimComp->GetCollisionShape();
1383         Объявляет — const FBodyInstance* OverlapBodyInstance = OverlapComponent->GetBodyInstance(NAME_None, true, Overlaps[HitIdx].GetItemIndex());
1384         Объявляет — bool bSuccess = OverlapBodyInstance && OverlapBodyInstance->OverlapTest(TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), NonShrunkenCollisionShape, &MTDResult);
1385         Если (bSuccess)
1387           Обновляет OutProposedAdjustment операцией += с MTDResult.Direction * MTDResult.Distance
1389         Иначе
1391           Вызывает UE_LOGF(LogPhysics, Log, "OverlapTest says we are overlapping, yet MTD says we're not. Something is wrong")
1393           Записывает в OutProposedAdjustment значение FVector::ZeroVector
1394           Возвращает true
1400         Если (bSuccess && FMath::IsNearlyZero(MTDResult.Distance))
1402           Объявляет — FCollisionShape const ShrunkenCollisionShape = PrimComp->GetCollisionShape(-Epsilon);
1403           Записывает в bSuccess значение OverlapBodyInstance && OverlapBodyInstance->OverlapTest(TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), ShrunkenCollisionShape, &MTDResult)
1404           Если (bSuccess)
1406             Обновляет OutProposedAdjustment операцией += с MTDResult.Direction * MTDResult.Distance
1408           Иначе
1411             Вызывает UE_LOGF(LogPhysics, Log, "OverlapTest says we are overlapping, yet MTD says we're not (with smaller shape). Ignoring this overlap.")
1412             Операция — NumBlockingHits--
1413             Переходит к следующей итерации — continue;
1420     Если (NumBlockingHits == 0)
1422       Записывает в OutProposedAdjustment значение FVector::ZeroVector
1423       Записывает в bFoundBlockingHit значение false
1427   Возвращает bFoundBlockingHit
1430 Возвращает false
```

<a id="sym-1331403"></a>

## ComponentEncroachesBlockingGeometry

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1434 · function

```
bool ComponentEncroachesBlockingGeometry(UWorld const * World,AActor const * TestActor,UPrimitiveComponent const * PrimComp,FTransform const & TestWorldTransform,FVector * OutProposedAdjustment,const TArray<AActor * > & IgnoreActors)
```

AST · строки 1434–1439

```
1436 Возвращает OutProposedAdjustment ? ComponentEncroachesBlockingGeometry_WithAdjustment(World, TestActor, PrimComp, TestWorldTransform, *OutProposedAdjustment, IgnoreActors) : ComponentEncroachesBlockingGeometry_NoAdjustment(World, TestActor, PrimComp, TestWorldTransform, IgnoreActors)
```

<a id="sym-1331404"></a>

## UWorld::EncroachingBlockingGeometry

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1443 · function

```
bool UWorld::EncroachingBlockingGeometry(const AActor * TestActor,FVector TestLocation,FRotator TestRotation,FVector * ProposedAdjustment)
```

AST · строки 1443–1577

```
1445 Если (TestActor == nullptr)
1447   Возвращает false
1450 Объявляет — USceneComponent* const RootComponent = TestActor->GetRootComponent();
1451 Если (RootComponent == nullptr)
1453   Возвращает false
1456 Объявляет — bool bFoundEncroacher = false;
1458 Объявляет — FVector TotalAdjustment(0.f);
1459 Объявляет — FTransform const TestRootToWorld = FTransform(TestRotation, TestLocation);
1460 Объявляет — FTransform const WorldToOldRoot = RootComponent->GetComponentToWorld().Inverse();
1462 Объявляет — UMovementComponent* const MoveComponent = TestActor->FindComponentByClass<UMovementComponent>();
1463 Объявляет — IMovementInterface* MovementInterface = nullptr;
1464 Объявляет — UPrimitiveComponent* MovedPrimComp = nullptr;
1466 Если (MoveComponent)
1468   Записывает в MovedPrimComp значение MoveComponent->UpdatedPrimitive
1470 Иначе
1472   Записывает в MovementInterface значение TestActor->FindComponentByInterface<IMovementInterface>()
1473   Записывает в MovedPrimComp значение MovementInterface ? Cast<UPrimitiveComponent>(MovementInterface->GetUpdatedObject()) : nullptr
1476 Если (MovedPrimComp)
1481   Если (MovedPrimComp->IsQueryCollisionEnabled())
1484     Объявляет — FTransform const CompToRoot = MovedPrimComp->GetComponentToWorld() * WorldToOldRoot;
1485     Объявляет — FTransform const CompToNewWorld = CompToRoot * TestRootToWorld;
1487     Объявляет — TArray<AActor*> ChildActors;
1488     Вызывает TestActor->GetAllChildActors(ChildActors)
1490     Если (ComponentEncroachesBlockingGeometry(this, TestActor, MovedPrimComp, CompToNewWorld, ProposedAdjustment, ChildActors))
1492       Если (ProposedAdjustment == nullptr)
1495         Возвращает true
1497       Иначе
1499         Записывает в TotalAdjustment значение *ProposedAdjustment
1502       Записывает в bFoundEncroacher значение true
1506 Иначе
1508   Объявляет — bool bFetchedChildActors = false;
1509   Объявляет — TArray<AActor*> ChildActors;
1512   Объявляет — UPrimitiveComponent* const RootPrimComp = Cast<UPrimitiveComponent>(RootComponent);
1513   Если (RootPrimComp && RootPrimComp->IsQueryCollisionEnabled())
1515     Вызывает TestActor->GetAllChildActors(ChildActors)
1516     Записывает в bFetchedChildActors значение true
1518     Если (ComponentEncroachesBlockingGeometry(this, TestActor, RootPrimComp, TestRootToWorld, ProposedAdjustment, ChildActors))
1520       Если (ProposedAdjustment == nullptr)
1523         Возвращает true
1525       Иначе
1527         Записывает в TotalAdjustment значение *ProposedAdjustment
1530       Записывает в bFoundEncroacher значение true
1535   Объявляет — TArray<USceneComponent*> Children;
1536   Вызывает RootComponent->GetChildrenComponents(true, Children)
1538   Перебор — for (USceneComponent* Child : Children)
1540     Если (Child->IsQueryCollisionEnabled())
1542       Объявляет — UPrimitiveComponent* const PrimComp = Cast<UPrimitiveComponent>(Child);
1543       Если (PrimComp)
1545         Объявляет — FTransform const CompToRoot = Child->GetComponentToWorld() * WorldToOldRoot;
1546         Объявляет — FTransform const CompToNewWorld = CompToRoot * TestRootToWorld;
1548         Если (!bFetchedChildActors)
1550           Вызывает TestActor->GetAllChildActors(ChildActors)
1551           Записывает в bFetchedChildActors значение true
1554         Если (ComponentEncroachesBlockingGeometry(this, TestActor, PrimComp, CompToNewWorld, ProposedAdjustment, ChildActors))
1556           Если (ProposedAdjustment == nullptr)
1559             Возвращает true
1562           Записывает в TotalAdjustment значение CombineAdjustments(TotalAdjustment, *ProposedAdjustment)
1563           Записывает в bFoundEncroacher значение true
1571 Если (ProposedAdjustment)
1573   Записывает в *ProposedAdjustment значение TotalAdjustment
1576 Возвращает bFoundEncroacher
```

<a id="sym-1331405"></a>

## UWorld::LoadSecondaryLevels

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1580 · function

```
void UWorld::LoadSecondaryLevels(bool bForce,TSet<FName> * PackageNamesToSkip)
```

AST · строки 1580–1709

```
1582 Вызывает check( GIsEditor )
1586 Если ( (!IsRunningCommandlet() || bForce) // Don't do any work for world info actors that are part of secondary levels being streamed in! && !IsAsyncLoading())
1590   Цикл — for( int32 LevelIndex=0; LevelIndex<StreamingLevels.Num(); LevelIndex++ )
1592     Объявляет — ULevelStreaming* const StreamingLevel = StreamingLevels[LevelIndex];
1593     Если ( StreamingLevel )
1595       Объявляет — bool bSkipFile = false;
1597       Объявляет — FString PackageFilename;
1598       Объявляет — const FString StreamingLevelWorldAssetPackageName = StreamingLevel->GetWorldAssetPackageName();
1599       Если (PackageNamesToSkip)
1601         Обновляет bSkipFile операцией |= с PackageNamesToSkip->Contains(StreamingLevel->GetWorldAssetPackageFName())
1604       Объявляет — bool bAlreadyLoaded = false;
1605       Объявляет — UPackage* LevelPackage = FindObject<UPackage>(NULL, *StreamingLevelWorldAssetPackageName,EFindObjectFlags::ExactClass);
1607       Если ( LevelPackage && LevelPackage->IsFullyLoaded() )
1609         Записывает в bAlreadyLoaded значение true
1612       Если ( !bSkipFile )
1614         Если ( !bAlreadyLoaded )
1616           Объявляет — bool bLoadedLevelPackage = false;
1617           Объявляет — const FName StreamingLevelWorldAssetPackageFName = StreamingLevel->GetWorldAssetPackageFName();
1619           Если ( FPackageName::IsShortPackageName(StreamingLevelWorldAssetPackageFName) == false )
1621             Вызывает ULevel::StreamedLevelsOwningWorld.Add(StreamingLevelWorldAssetPackageFName, this)
1622             Записывает в LevelPackage значение LoadPackage( NULL, *StreamingLevelWorldAssetPackageName, LOAD_None )
1623             Вызывает ULevel::StreamedLevelsOwningWorld.Remove(StreamingLevelWorldAssetPackageFName)
1625             Если ( LevelPackage )
1627               Записывает в bLoadedLevelPackage значение true
1630               Объявляет — UWorld* LoadedWorld = UWorld::FindWorldInPackage(LevelPackage);
1632               Если (!LoadedWorld)
1634                 Записывает в LoadedWorld значение UWorld::FollowWorldRedirectorInPackage(LevelPackage)
1636               Вызывает check(LoadedWorld)
1638               Если ( !LevelPackage->IsFullyLoaded() )
1641                 Вызывает check( LoadedWorld->GetLinker() )
1642                 Вызывает LoadedWorld->GetLinker()->Preload( LoadedWorld )
1647               Вызывает check( LoadedWorld->PersistentLevel )
1649               Вызывает LoadedWorld->PersistentLevel->HandleLegacyMapBuildData()
1651               Объявляет — ULevel* NewLoadedLevel = LoadedWorld->PersistentLevel;
1652               Записывает в NewLoadedLevel->OwningWorld значение this
1654               Вызывает FStreamingLevelPrivateAccessor::SetLoadedLevel(StreamingLevel, NewLoadedLevel)
1657           Иначе
1659             Вызывает UE_LOGF(LogSpawn, Warning, "Streaming level uses short package name (%ls). Level will not be loaded.", *StreamingLevelWorldAssetPackageName)
1663           Если ( !bLoadedLevelPackage )
1665             Вызывает RemoveStreamingLevelAt(LevelIndex--)
1666             Вызывает MarkPackageDirty()
1669         Иначе
1671           Объявляет — UWorld* LoadedWorld = UWorld::FindWorldInPackage(LevelPackage);
1673           Если (!LoadedWorld)
1675             Записывает в LoadedWorld значение UWorld::FollowWorldRedirectorInPackage(LevelPackage)
1677           Если (LoadedWorld)
1679             Если (ULevel* WorldLevel = LoadedWorld->PersistentLevel)
1681               Объявляет — ULevel* LoadedLevel = StreamingLevel->GetLoadedLevel();
1682               Если (!LoadedLevel)
1684                 Вызывает FStreamingLevelPrivateAccessor::SetLoadedLevel(StreamingLevel, WorldLevel)
1685                 Если (WorldLevel->OwningWorld != this)
1687                   Записывает в WorldLevel->OwningWorld значение this
1690               Иначе
1690                 Если (LoadedLevel != WorldLevel)
1692                   Вызывает UE_LOGF(LogSpawn, Warning, "Streaming level already has a loaded level, but it differs from the one in the associated package (%ls).", *StreamingLevelWorldAssetPackageName)
1695             Иначе
1697               Вызывает UE_LOGF(LogSpawn, Warning, "Streaming level already has a loaded level, but the world in the associated package (%ls) does not have its persistent level set.", *StreamingLevelWorldAssetPackageName)
1700           Иначе
1702             Вызывает UE_LOGF(LogSpawn, Warning, "Streaming level already has a loaded level, but the associated package (%ls) seems to contain no world.", *StreamingLevelWorldAssetPackageName)
```

<a id="sym-1331406"></a>

## UWorld::GetLevelStreamingForPackageName

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1712 · function

```
ULevelStreaming * UWorld::GetLevelStreamingForPackageName(FName InPackageName)
```

AST · строки 1712–1727

```
1715 Перебор — for (ULevelStreaming* LevelStreaming : StreamingLevels)
1718   Если (LevelStreaming && LevelStreaming->GetWorldAssetPackageFName() == InPackageName)
1721     Возвращает LevelStreaming
1726 Возвращает nullptr
```

<a id="sym-1331407"></a>

## UWorld::RefreshStreamingLevels

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1732 · function

```
void UWorld::RefreshStreamingLevels(const TArray<class ULevelStreaming * > & InLevelsToRefresh)
```

AST · строки 1732–1767

```
1735 Если ( GIsEditor )
1738   Вызывает FlushLevelStreaming()
1740   Записывает в bIsRefreshingStreamingLevels значение true
1741   Объявляет — bool bLevelRefreshed = false;
1743   Перебор — for (ULevelStreaming* StreamingLevel : InLevelsToRefresh)
1745     Объявляет — ULevel* LoadedLevel = StreamingLevel ? StreamingLevel->GetLoadedLevel() : nullptr;
1747     Если ( LoadedLevel && LoadedLevel->bIsVisible )
1749       Вызывает RemoveFromWorld( LoadedLevel )
1750       Вызывает FStreamingLevelPrivateAccessor::OnLevelAdded(StreamingLevel)
1751       Вызывает StreamingLevelsToConsider.Add(StreamingLevel)
1752       Записывает в bLevelRefreshed значение true
1756   Если (bLevelRefreshed)
1759     Вызывает FlushLevelStreaming()
1763   Вызывает FEditorSupportDelegates::WorldChange.Broadcast()
1765   Записывает в bIsRefreshingStreamingLevels значение false
```

<a id="sym-1331408"></a>

## UWorld::RefreshStreamingLevels

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1769 · function

```
void UWorld::RefreshStreamingLevels()
```

Передаёт управление RefreshStreamingLevels с аргументами  StreamingLevels . Сам вызов записан как отдельная инструкция.

AST · строки 1769–1772

```
1771 Вызывает RefreshStreamingLevels( StreamingLevels )
```

<a id="sym-1331409"></a>

## UWorld::IssueEditorLoadWarnings

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1774 · function

```
void UWorld::IssueEditorLoadWarnings()
```

AST · строки 1774–1808

```
1776 Объявляет — float TotalLoadTimeFromFixups = 0;
1778 Цикл — for (int32 LevelIndex = 0; LevelIndex < Levels.Num(); LevelIndex++)
1780   Объявляет — ULevel* Level = Levels[LevelIndex];
1782   Если (Level->FixupOverrideVertexColorsCount > 0)
1784     Объявляет — const double LevelFixupTime = ((double)Level->FixupOverrideVertexColorsTimeMS) / 1000.0;
1785     Объявляет — const uint32 LevelFixupCount = Level->FixupOverrideVertexColorsCount;
1787     Обновляет TotalLoadTimeFromFixups операцией += с LevelFixupTime
1788     Объявляет — FFormatNamedArguments Arguments;
1789     Вызывает Arguments.Add(TEXT("LoadTime"), FText::FromString(FString::Printf(TEXT("%.1fs"), LevelFixupTime)))
1790     Вызывает Arguments.Add(TEXT("NumComponents"), FText::FromString(FString::Printf(TEXT("%u"), LevelFixupCount)))
1791     Вызывает Arguments.Add(TEXT("LevelName"), FText::FromString(Level->GetOutermost()->GetName()))
1793     Вызывает FMessageLog("MapCheck").Info() ->AddToken(FTextToken::Create(FText::Format( LOCTEXT( "MapCheck_Message_RepairedPaintedVertexColors", "Repaired painted vertex colors in {LoadTime} for {NumComponents} components in {LevelName}.  Resave map to fix." ), Arguments ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::RepairedPaintedVertexColors))
1799 Если (TotalLoadTimeFromFixups > 0)
1801   Объявляет — FFormatNamedArguments Arguments;
1802   Вызывает Arguments.Add(TEXT("LoadTime"), FText::FromString(FString::Printf(TEXT("%.1fs"), TotalLoadTimeFromFixups)))
1804   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FTextToken::Create(FText::Format( LOCTEXT( "MapCheck_Message_SpentXRepairingPaintedVertexColors", "Spent {LoadTime} repairing painted vertex colors due to static mesh re-imports!  This will happen every load until the maps are resaved." ), Arguments ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::RepairedPaintedVertexColors))
```

<a id="sym-1331410"></a>

## UWorld::GetAudioSettings

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1813 · function

```
AAudioVolume * UWorld::GetAudioSettings(const FVector & ViewLocation,FReverbSettings * OutReverbSettings,FInteriorSettings * OutInteriorSettings) const
```

AST · строки 1813–1849

```
1816 Перебор — for (AAudioVolume* Volume : AudioVolumes)
1819   Если (Volume->GetEnabled() && Volume->EncompassesPoint(ViewLocation))
1821     Если ( OutReverbSettings )
1823       Записывает в *OutReverbSettings значение Volume->GetReverbSettings()
1826     Если ( OutInteriorSettings )
1828       Записывает в *OutInteriorSettings значение Volume->GetInteriorSettings()
1830     Возвращает Volume
1836 Объявляет — AWorldSettings* CurrentWorldSettings = GetWorldSettings(true);
1838 Если ( OutReverbSettings )
1840   Записывает в *OutReverbSettings значение CurrentWorldSettings->DefaultReverbSettings
1843 Если ( OutInteriorSettings )
1845   Записывает в *OutInteriorSettings значение CurrentWorldSettings->DefaultAmbientZoneSettings
1848 Возвращает nullptr
```

<a id="sym-1331411"></a>

## UWorld::SetMapNeedsLightingFullyRebuilt

Source/Runtime/Engine/Private/LevelActor.cpp, строка 1857 · function

```
void UWorld::SetMapNeedsLightingFullyRebuilt(int32 InNumLightingUnbuiltObjects,int32 InNumUnbuiltReflectionCaptures)
```

AST · строки 1857–1881

```
1859 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1860   Объявляет — AWorldSettings* WorldSettings = GetWorldSettings();
1861   Если (IsStaticLightingAllowed() && WorldSettings && !WorldSettings->bForceNoPrecomputedLighting)
1863     Вызывает check(IsInGameThread())
1864     Если ((NumLightingUnbuiltObjects != InNumLightingUnbuiltObjects && (NumLightingUnbuiltObjects == 0 || InNumLightingUnbuiltObjects == 0)) || (NumUnbuiltReflectionCaptures != InNumUnbuiltReflectionCaptures && (NumUnbuiltReflectionCaptures == 0 || InNumUnbuiltReflectionCaptures == 0)))
1868       Вызывает Modify(false)
1871     Записывает в NumLightingUnbuiltObjects значение InNumLightingUnbuiltObjects
1872     Записывает в NumUnbuiltReflectionCaptures значение InNumUnbuiltReflectionCaptures
1875     Если (NumLightingUnbuiltObjects > 0)
1877       Записывает в LastTimeUnbuiltLightingWasEncountered значение FApp::GetCurrentTime()
```

<a id="sym-1331412"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLevelActorContainer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1331413"></a>

## FActorClusterReferenceProcessor::FActorClusterReferenceProcessor

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 29 · function

```
FActorClusterReferenceProcessor::FActorClusterReferenceProcessor(int32 InClusterRootIndex,FUObjectCluster & InCluster,ULevel * InParentLevel)
```

AST · строки 29–35

```
30 Инициализирует — : ClusterRootIndex(InClusterRootIndex) , Cluster(InCluster) , ParentLevel(InParentLevel)
34 Записывает в ParentLevelPackage значение ParentLevel->GetOutermost()
```

<a id="sym-1331414"></a>

## FActorClusterReferenceProcessor::CanAddToCluster

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 37 · function

```
FORCENOINLINE bool FActorClusterReferenceProcessor::CanAddToCluster(UObject * Object)
```

AST · строки 37–55

```
39 Если (!Object->IsIn(ParentLevelPackage))
42   Возвращает false
44 Иначе
44   Если (!Object->IsIn(ParentLevel))
47     Возвращает false
49 Если (Object->IsA(ULevel::StaticClass()) || Object->IsA(UWorld::StaticClass()))
52   Возвращает false
54 Возвращает Object->CanBeInCluster()
```

<a id="sym-1331415"></a>

## FActorClusterReferenceProcessor::AddObjectToCluster

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 66 · function

```
void FActorClusterReferenceProcessor::AddObjectToCluster(int32 ObjectIndex,FUObjectItem * ObjectItem,UObject * Obj,FWorkerContext & Context,bool bOuterAndClass)
```

AST · строки 66–99

```
69 Вызывает check(!Obj->HasAnyFlags(RF_NeedLoad))
70 Вызывает check(ObjectItem->GetOwnerIndex() == 0 || ObjectItem->GetOwnerIndex() == ClusterRootIndex || ObjectIndex == ClusterRootIndex)
71 Вызывает check(Obj->CanBeInCluster())
72 Если (ObjectIndex != ClusterRootIndex && ObjectItem->GetOwnerIndex() == 0 && !GUObjectArray.IsDisregardForGC(Obj) && !Obj->IsRooted())
74   Вызывает Context.ObjectsToSerialize.Add<Options>(Obj)
75   Вызывает check(!ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
76   Вызывает ObjectItem->SetOwnerIndex(ClusterRootIndex)
77   Вызывает Cluster.Objects.Add(ObjectIndex)
79   Если (bOuterAndClass)
81     Объявляет — UObject* ObjOuter = Obj->GetOuter();
82     Если (CanAddToCluster(ObjOuter))
84       Вызывает HandleTokenStreamObjectReference(Context, Obj, ObjOuter, UE::GC::EMemberlessId::Outer, EOrigin::Other, true)
86     Иначе
88       Вызывает Cluster.MutableObjects.AddUnique(GUObjectArray.ObjectToIndex(ObjOuter))
90     Если (!Obj->GetClass()->HasAllClassFlags(CLASS_Native))
92       Объявляет — UObject* ObjectClass = Obj->GetClass();
93       Вызывает HandleTokenStreamObjectReference(Context, Obj, ObjectClass, UE::GC::EMemberlessId::Class, EOrigin::Other, true)
94       Объявляет — UObject* ObjectClassOuter = Obj->GetClass()->GetOuter();
95       Вызывает HandleTokenStreamObjectReference(Context, Obj, ObjectClassOuter, UE::GC::EMemberlessId::ClassOuter, EOrigin::Other, true)
```

<a id="sym-1331416"></a>

## FActorClusterReferenceProcessor::HandleTokenStreamObjectReference

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 111 · function

```
void FActorClusterReferenceProcessor::HandleTokenStreamObjectReference(FWorkerContext & Context,UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination)
```

AST · строки 111–162

```
113 Если (Object)
116   Вызывает check(!Object->HasAnyFlags(RF_NeedLoad))
118   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
121   Если (ObjectItem->GetOwnerIndex() != ClusterRootIndex)
123     Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot) || ObjectItem->GetOwnerIndex() != 0)
126       Объявляет — const int32 OtherClusterRootIndex = ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot) ? GUObjectArray.ObjectToIndex(Object) : ObjectItem->GetOwnerIndex();
127       Объявляет — FUObjectItem* OtherClusterRootItem = GUObjectArray.IndexToObject(OtherClusterRootIndex);
128       Объявляет — FUObjectCluster& OtherCluster = GUObjectClusters[OtherClusterRootItem->GetClusterIndex()];
129       Вызывает Cluster.ReferencedClusters.AddUnique(OtherClusterRootIndex)
131       Вызывает OtherCluster.ReferencedByClusters.AddUnique(ClusterRootIndex)
133       Перебор — for (int32 OtherClusterReferencedCluster : OtherCluster.ReferencedClusters)
135         Если (OtherClusterReferencedCluster != ClusterRootIndex)
137           Вызывает Cluster.ReferencedClusters.AddUnique(OtherClusterReferencedCluster)
140       Перебор — for (int32 OtherClusterReferencedMutableObjectIndex : OtherCluster.MutableObjects)
142         Вызывает Cluster.MutableObjects.AddUnique(OtherClusterReferencedMutableObjectIndex)
145     Иначе
145       Если (!GUObjectArray.IsDisregardForGC(Object))
147         Вызывает check(ObjectItem->GetOwnerIndex() == 0)
150         Если (CanAddToCluster(Object) && !Object->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad) && !Object->IsRooted())
152           Вызывает AddObjectToCluster(GUObjectArray.ObjectToIndex(Object), ObjectItem, Object, Context, true)
154         Иначе
156           Вызывает UE_CLOGF(Object->HasAnyFlags(RF_NeedLoad), LogLevelActorContainer, Log, "%ls is being added to %ls's cluster but hasn't finished loading yet", *ParentLevel->GetFullName(), *Object->GetFullName())
157           Вызывает Cluster.MutableObjects.AddUnique(GUObjectArray.ObjectToIndex(Object))
```

<a id="sym-1331417"></a>

## FActorClusterReferenceProcessor::HandleTokenStreamVerseCellReference

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 174 · function

```
void FActorClusterReferenceProcessor::HandleTokenStreamVerseCellReference(FWorkerContext & Context,UObject * ReferencingObject,Verse::VCell * Cell,FMemberId MemberId,EOrigin Origin)
```

AST · строки 174–182

```
178 Если (Cell)
180   Вызывает Cluster.MutableCells.AddUnique(Cell)
```

<a id="sym-1331418"></a>

## ULevelActorContainer::CreateCluster

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 186 · function

```
void ULevelActorContainer::CreateCluster()
```

AST · строки 186–248

```
189 Объявляет — int32 ContainerInternalIndex = GUObjectArray.ObjectToIndex(this);
190 Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObject(ContainerInternalIndex);
191 Если (RootItem->GetOwnerIndex() != 0 || RootItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
193   Завершает вызов без значения
197 Вызывает check(!HasAnyFlags(RF_NeedLoad))
200 Объявляет — const int32 ClusterIndex = GUObjectClusters.AllocateCluster(GUObjectArray.ObjectToIndex(this));
201 Объявляет — FUObjectCluster& Cluster = GUObjectClusters[ClusterIndex];
202 Вызывает Cluster.Objects.Reserve(64)
205 Объявляет — FActorClusterReferenceProcessor Processor(ContainerInternalIndex, Cluster, CastChecked<ULevel>(GetOuter()));
206 Объявляет — TArray<UObject*> ObjectsToProcess = {static_cast<UObject*>(this)};
207 Объявляет — FGCArrayStruct ArrayStruct;
208 Вызывает ArrayStruct.SetInitialObjectsUnpadded(ObjectsToProcess)
209 Вызывает CollectReferences(Processor, ArrayStruct)
211 Вызывает check(RootItem->GetOwnerIndex() == 0)
212 Вызывает RootItem->SetClusterIndex(ClusterIndex)
213 Вызывает RootItem->SetFlags(EInternalObjectFlags::ClusterRoot)
215 Если (Cluster.Objects.Num() >= GUObjectClusters.GetMinClusterSize())
218   Вызывает Cluster.Objects.Sort()
219   Вызывает Cluster.ReferencedClusters.Sort()
220   Вызывает Cluster.MutableObjects.Sort()
222   Если (UE_LOG_ACTIVE(LogLevelActorContainer, Verbose))
224     Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
225       Объявляет — FString ExtraDetail = FString::Printf(TEXT(", %d Verse cells"), Cluster.MutableCells.Num());
226       Ветка препроцессора — #else
227         Объявляет — FString ExtraDetail;
229     Вызывает UE_LOGF(LogLevelActorContainer, Verbose, "Created LevelActorCluster (%d) for %ls with %d objects, %d referenced clusters%ls and %d mutable objects.", ClusterIndex, *GetOuter()->GetPathName(), Cluster.Objects.Num(), Cluster.ReferencedClusters.Num(), *ExtraDetail, Cluster.MutableObjects.Num())
233   Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
234     Вызывает DumpClusterToLog(Cluster, true, false)
237 Иначе
239   Перебор — for (int32 ClusterObjectIndex : Cluster.Objects)
241     Объявляет — FUObjectItem* ClusterObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterObjectIndex);
242     Вызывает ClusterObjectItem->SetOwnerIndex(0)
244   Вызывает GUObjectClusters.FreeCluster(ClusterIndex)
245   Вызывает check(RootItem->GetOwnerIndex() == 0)
246   Вызывает check(!RootItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
```

<a id="sym-1331419"></a>

## ULevelActorContainer::OnClusterMarkedAsPendingKill

Source/Runtime/Engine/Private/LevelActorContainer.cpp, строка 250 · function

```
void ULevelActorContainer::OnClusterMarkedAsPendingKill()
```

AST · строки 250–257

```
252 Объявляет — ULevel* Level = CastChecked<ULevel>(GetOuter());
253 Вызывает Level->ActorsForGC.Append(Actors)
254 Вызывает Actors.Reset()
256 Вызывает Super::OnClusterMarkedAsPendingKill()
```

<a id="sym-1331420"></a>

## ALevelBounds::ALevelBounds

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 15 · function

```
ALevelBounds::ALevelBounds(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–44

```
16 Инициализирует — : Super(ObjectInitializer) , FTickableGameObject(ETickableTickType::Never)
19 Записывает в BoxComponent значение CreateDefaultSubobject<UBoxComponent>(TEXT("BoxComponent0"))
20 Записывает в RootComponent значение BoxComponent
21 Записывает в BoxComponent->Mobility значение EComponentMobility::Movable
22 Вызывает BoxComponent->SetRelativeScale3D(DefaultLevelSize)
23 Вызывает BoxComponent->SetCanEverAffectNavigation(false)
25 Записывает в bAutoUpdateBounds значение true
27 Записывает в BoxComponent->bDrawOnlyIfSelected значение true
28 Записывает в BoxComponent->bUseAttachParentBound значение false
29 Записывает в BoxComponent->bUseEditorCompositing значение true
30 Вызывает BoxComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
31 Вызывает BoxComponent->InitBoxExtent(FVector(0.5f, 0.5f, 0.5f))
33 Вызывает SetCanBeDamaged(false)
35 Ветка препроцессора — #if WITH_EDITOR
36   Записывает в bLevelBoundsDirty значение true
37   Записывает в bUsingDefaultBounds значение false
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1331421"></a>

## ALevelBounds::PostLoad

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 46 · function

```
void ALevelBounds::PostLoad()
```

AST · строки 46–57

```
48 Вызывает Super::PostLoad()
50 Если (!IsTemplate())
52   Если (ULevel* Level = GetLevel())
54     Записывает в Level->LevelBoundsActor значение this
```

<a id="sym-1331422"></a>

## ALevelBounds::GetComponentsBoundingBox

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 59 · function

```
FBox ALevelBounds::GetComponentsBoundingBox(bool bNonColliding,bool bIncludeFromChildActors) const
```

AST · строки 59–66

```
61 Вызывает checkf(RootComponent != nullptr, TEXT("LevelBounds actor with null root component: %s"), *GetPathNameSafe(this))
62 Объявляет — FVector BoundsCenter = RootComponent->GetComponentLocation();
63 Объявляет — FVector BoundsExtent = RootComponent->GetComponentTransform().GetScale3D() * 0.5f;
64 Возвращает FBox(BoundsCenter - BoundsExtent, BoundsCenter + BoundsExtent)
```

<a id="sym-1331423"></a>

## ALevelBounds::CalculateLevelBounds

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 68 · function

```
FBox ALevelBounds::CalculateLevelBounds(const ULevel * InLevel)
```

AST · строки 68–91

```
70 Объявляет — FBox LevelBounds(ForceInit);
72 Если (InLevel)
75   Цикл — for (int32 ActorIndex = 0; ActorIndex < InLevel->Actors.Num() ; ++ActorIndex)
77     Объявляет — AActor* Actor = InLevel->Actors[ActorIndex];
78     Если (Actor && Actor->IsLevelBoundsRelevant())
81       Объявляет — FBox ActorBox = Actor->GetComponentsBoundingBox(true);
82       Если (ActorBox.IsValid)
84         Обновляет LevelBounds операцией += с ActorBox
90 Возвращает LevelBounds
```

<a id="sym-1331424"></a>

## ALevelBounds::PostEditUndo

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 94 · function

```
void ALevelBounds::PostEditUndo()
```

AST · строки 94–99

```
96 Вызывает Super::PostEditUndo()
98 Вызывает MarkLevelBoundsDirty()
```

<a id="sym-1331425"></a>

## ALevelBounds::PostEditMove

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 101 · function

```
void ALevelBounds::PostEditMove(bool bFinished)
```

AST · строки 101–106

```
103 Вызывает Super::PostEditMove(bFinished)
105 Вызывает MarkLevelBoundsDirty()
```

<a id="sym-1331426"></a>

## ALevelBounds::PostEditChangeProperty

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 108 · function

```
void ALevelBounds::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 108–113

```
110 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
112 Вызывает MarkLevelBoundsDirty()
```

<a id="sym-1331427"></a>

## ALevelBounds::PostRegisterAllComponents

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 115 · function

```
void ALevelBounds::PostRegisterAllComponents()
```

AST · строки 115–124

```
117 Вызывает Super::PostRegisterAllComponents()
119 Если (!IsTemplate())
121   Записывает в GetLevel()->LevelBoundsActor значение this
122   Вызывает SubscribeToUpdateEvents()
```

<a id="sym-1331428"></a>

## ALevelBounds::PostUnregisterAllComponents

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 126 · function

```
void ALevelBounds::PostUnregisterAllComponents()
```

AST · строки 126–134

```
128 Если (!IsTemplate())
130   Вызывает UnsubscribeFromUpdateEvents()
133 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-1331429"></a>

## ALevelBounds::Tick

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 136 · function

```
void ALevelBounds::Tick(float DeltaTime)
```

AST · строки 136–145

```
138 Если (bLevelBoundsDirty)
140   Вызывает UpdateLevelBounds()
141   Записывает в bLevelBoundsDirty значение false
143   Вызывает SetTickableTickType(ETickableTickType::Never)
```

<a id="sym-1331430"></a>

## ALevelBounds::GetStatId

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 147 · function

```
TStatId ALevelBounds::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами ALevelBounds, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(ALevelBounds, STATGROUP_Tickables)
```

<a id="sym-1331431"></a>

## ALevelBounds::IsTickable

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 152 · function

```
bool ALevelBounds::IsTickable() const
```

AST · строки 152–166

```
154 Если (!IsValidChecked(this) || HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed))
156   Возвращает false
159 Если (bAutoUpdateBounds)
161   Объявляет — UWorld* World = GetWorld();
162   Возвращает (World && World->WorldType == EWorldType::Editor)
165 Возвращает false
```

<a id="sym-1331432"></a>

## ALevelBounds::IsTickableInEditor

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 168 · function

```
bool ALevelBounds::IsTickableInEditor() const
```

Возвращает результат IsTickable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает IsTickable()
```

<a id="sym-1331433"></a>

## ALevelBounds::UpdateLevelBounds

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 173 · function

```
void ALevelBounds::UpdateLevelBounds()
```

AST · строки 173–209

```
175 Объявляет — FVector LevelCenter = FVector::ZeroVector;
176 Объявляет — FVector LevelSize = DefaultLevelSize;
177 Объявляет — FBox LevelBounds = CalculateLevelBounds(GetLevel());
178 Если (LevelBounds.IsValid)
180   Записывает в LevelCenter значение LevelBounds.GetCenter()
181   Записывает в LevelSize значение LevelBounds.GetSize()
183   Записывает в bUsingDefaultBounds значение false
185 Иначе
187   Записывает в bUsingDefaultBounds значение true
191 Если (LevelSize.X < 1.f)
193   Записывает в LevelSize.X значение 1.f
196 Если (LevelSize.Y < 1.f)
198   Записывает в LevelSize.Y значение 1.f
201 Если (LevelSize.Z < 1.f)
203   Записывает в LevelSize.Z значение 1.f
206 Вызывает SetActorTransform(FTransform(FQuat::Identity, LevelCenter, LevelSize))
208 Вызывает BroadcastLevelBoundsUpdated()
```

<a id="sym-1331434"></a>

## ALevelBounds::MarkLevelBoundsDirty

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 211 · function

```
void ALevelBounds::MarkLevelBoundsDirty()
```

AST · строки 211–219

```
213 Записывает в bLevelBoundsDirty значение true
215 Если (GIsEditor)
217   Вызывает SetTickableTickType(ETickableTickType::Conditional)
```

<a id="sym-1331435"></a>

## ALevelBounds::IsUsingDefaultBounds

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 221 · function

```
bool ALevelBounds::IsUsingDefaultBounds() const
```

AST · строки 221–224

```
223 Возвращает bUsingDefaultBounds
```

<a id="sym-1331436"></a>

## ALevelBounds::UpdateLevelBoundsImmediately

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 226 · function

```
void ALevelBounds::UpdateLevelBoundsImmediately()
```

Передаёт управление UpdateLevelBounds без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–231

```
230 Вызывает UpdateLevelBounds()
```

<a id="sym-1331437"></a>

## ALevelBounds::OnLevelActorMoved

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 233 · function

```
void ALevelBounds::OnLevelActorMoved(AActor * InActor)
```

AST · строки 233–246

```
235 Если (InActor->GetOuter() == GetOuter())
237   Если (InActor == this)
239     Вызывает BroadcastLevelBoundsUpdated()
241   Иначе
243     Вызывает MarkLevelBoundsDirty()
```

<a id="sym-1331438"></a>

## ALevelBounds::OnLevelActorAddedRemoved

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 248 · function

```
void ALevelBounds::OnLevelActorAddedRemoved(AActor * InActor)
```

AST · строки 248–254

```
250 Если (InActor->GetOuter() == GetOuter())
252   Вызывает MarkLevelBoundsDirty()
```

<a id="sym-1331439"></a>

## ALevelBounds::BroadcastLevelBoundsUpdated

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 256 · function

```
void ALevelBounds::BroadcastLevelBoundsUpdated()
```

AST · строки 256–264

```
258 Объявляет — ULevel* Level = GetLevel();
259 Если (Level && Level->LevelBoundsActor.Get() == this)
262   Вызывает Level->BroadcastLevelBoundsActorUpdated()
```

<a id="sym-1331440"></a>

## ALevelBounds::SubscribeToUpdateEvents

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 266 · function

```
void ALevelBounds::SubscribeToUpdateEvents()
```

AST · строки 266–277

```
269 Если (!GetWorld()->IsGameWorld())
271   Вызывает UnsubscribeFromUpdateEvents()
273   Записывает в OnLevelActorMovedDelegateHandle значение GEngine->OnActorMoved ().AddUObject(this, &ALevelBounds::OnLevelActorMoved)
274   Записывает в OnLevelActorDeletedDelegateHandle значение GEngine->OnLevelActorDeleted().AddUObject(this, &ALevelBounds::OnLevelActorAddedRemoved)
275   Записывает в OnLevelActorAddedDelegateHandle значение GEngine->OnLevelActorAdded ().AddUObject(this, &ALevelBounds::OnLevelActorAddedRemoved)
```

<a id="sym-1331441"></a>

## ALevelBounds::UnsubscribeFromUpdateEvents

Source/Runtime/Engine/Private/LevelBounds.cpp, строка 279 · function

```
void ALevelBounds::UnsubscribeFromUpdateEvents()
```

AST · строки 279–284

```
281 Вызывает GEngine->OnActorMoved ().Remove(OnLevelActorMovedDelegateHandle)
282 Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedDelegateHandle)
283 Вызывает GEngine->OnLevelActorAdded ().Remove(OnLevelActorAddedDelegateHandle)
```

<a id="sym-1331442"></a>

## ALevelInstance::ALevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 25 · function

```
ALevelInstance::ALevelInstance()
```

AST · строки 25–35

```
26 Инициализирует — : LevelInstanceActorGuid(this) , LevelInstanceActorImpl(this)
29 Записывает в RootComponent значение LevelInstanceComponent = CreateDefaultSubobject<ULevelInstanceComponent>(TEXT("Root"))
30 Записывает в RootComponent->Mobility значение EComponentMobility::Static
32 Ветка препроцессора — #if WITH_EDITORONLY_DATA
33   Вызывает SetDesiredRuntimeBehavior(ELevelInstanceRuntimeBehavior::Partitioned)
```

<a id="sym-1331443"></a>

## ALevelInstance::Serialize

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 37 · function

```
void ALevelInstance::Serialize(FArchive & Ar)
```

AST · строки 37–60

```
39 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
41 Вызывает Super::Serialize(Ar)
42 Операция — Ar << LevelInstanceActorGuid
44 Ветка препроцессора — #if WITH_EDITORONLY_DATA
45   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
51     Записывает в WorldAsset значение FSoftObjectPath(UWorld::RemovePIEPrefix(WorldAsset.ToString()))
55   Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ResetLevelInstanceHLODRelevancy)
57     Записывает в bEnableAutoLODGeneration значение true
```

<a id="sym-1331444"></a>

## ALevelInstance::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 62 · function

```
void ALevelInstance::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 62–70

```
64 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
66 Объявляет — FDoRepLifetimeParams Params;
67 Записывает в Params.Condition значение COND_InitialOnly
68 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ALevelInstance, LevelInstanceSpawnGuid, Params)
69 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ALevelInstance, CookedWorldAsset, Params)
```

<a id="sym-1331445"></a>

## ALevelInstance::PostNetInit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 72 · function

```
void ALevelInstance::PostNetInit()
```

AST · строки 72–82

```
74 Вызывает Super::PostNetInit()
76 Если (ensure(!LevelInstanceActorGuid.IsValid()))
78   Вызывает check(LevelInstanceSpawnGuid.IsValid())
79   Записывает в LevelInstanceActorGuid.ActorGuid значение LevelInstanceSpawnGuid
80   Вызывает LevelInstanceActorImpl.RegisterLevelInstance()
```

<a id="sym-1331446"></a>

## ALevelInstance::PostRegisterAllComponents

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 84 · function

```
void ALevelInstance::PostRegisterAllComponents()
```

AST · строки 84–101

```
86 Вызывает Super::PostRegisterAllComponents()
88 Если (GetLocalRole() == ENetRole::ROLE_Authority && GetWorld()->IsGameWorld())
90   Ветка препроцессора — #if !WITH_EDITOR
92     Вызывает LevelInstanceActorGuid.AssignIfInvalid()
94   Записывает в LevelInstanceSpawnGuid значение LevelInstanceActorGuid.GetGuid()
97 Если (LevelInstanceActorGuid.IsValid())
99   Вызывает LevelInstanceActorImpl.RegisterLevelInstance()
```

<a id="sym-1331447"></a>

## ALevelInstance::PostUnregisterAllComponents

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 103 · function

```
void ALevelInstance::PostUnregisterAllComponents()
```

AST · строки 103–108

```
105 Вызывает Super::PostUnregisterAllComponents()
107 Вызывает LevelInstanceActorImpl.UnregisterLevelInstance()
```

<a id="sym-1331448"></a>

## ALevelInstance::IsLoadingEnabled

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 110 · function

```
bool ALevelInstance::IsLoadingEnabled() const
```

Возвращает результат LevelInstanceActorImpl.IsLoadingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает LevelInstanceActorImpl.IsLoadingEnabled()
```

<a id="sym-1331449"></a>

## ALevelInstance::GetWorldAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 115 · function

```
const TSoftObjectPtr<UWorld> & ALevelInstance::GetWorldAsset() const
```

Границы Ctags · строки 115–125

```
117 Ветка препроцессора — #if WITH_EDITORONLY_DATA
118   Объявляет — const TSoftObjectPtr<UWorld> &Result = GetPropertyOverrideAsset() ? GetPropertyOverrideAsset()->GetWorldAsset() : WorldAsset;
119   Если (!Result.IsNull())
121     Возвращает Result
124 Возвращает CookedWorldAsset
```

<a id="sym-1331450"></a>

## ALevelInstance::GetLevelInstanceID

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 127 · function

```
const FLevelInstanceID & ALevelInstance::GetLevelInstanceID() const
```

Возвращает результат LevelInstanceActorImpl.GetLevelInstanceID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 127–130

```
129 Возвращает LevelInstanceActorImpl.GetLevelInstanceID()
```

<a id="sym-1331451"></a>

## ALevelInstance::HasValidLevelInstanceID

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 132 · function

```
bool ALevelInstance::HasValidLevelInstanceID() const
```

Возвращает результат LevelInstanceActorImpl.HasValidLevelInstanceID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает LevelInstanceActorImpl.HasValidLevelInstanceID()
```

<a id="sym-1331452"></a>

## ALevelInstance::GetLevelInstanceGuid

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 137 · function

```
const FGuid & ALevelInstance::GetLevelInstanceGuid() const
```

Возвращает результат LevelInstanceActorGuid.GetGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–140

```
139 Возвращает LevelInstanceActorGuid.GetGuid()
```

<a id="sym-1331453"></a>

## ALevelInstance::OnLevelInstanceLoaded

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 142 · function

```
void ALevelInstance::OnLevelInstanceLoaded()
```

Передаёт управление LevelInstanceActorImpl.OnLevelInstanceLoaded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает LevelInstanceActorImpl.OnLevelInstanceLoaded()
```

<a id="sym-1331454"></a>

## ALevelInstance::SetPropertyOverrideAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 149 · function

```
void ALevelInstance::SetPropertyOverrideAsset(ULevelInstancePropertyOverrideAsset * InPropertyOverrideAsset)
```

AST · строки 149–156

```
151 Если (PropertyOverrides != InPropertyOverrideAsset)
153   Вызывает Modify()
154   Записывает в PropertyOverrides значение InPropertyOverrideAsset
```

<a id="sym-1331455"></a>

## ALevelInstance::GetLevelInstanceComponent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 159 · function

```
ULevelInstanceComponent * ALevelInstance::GetLevelInstanceComponent() const
```

AST · строки 159–162

```
161 Возвращает Cast<ULevelInstanceComponent>(RootComponent)
```

<a id="sym-1331456"></a>

## ALevelInstance::GetEditorPivotClass

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 164 · function

```
TSubclassOf<AActor> ALevelInstance::GetEditorPivotClass() const
```

Возвращает результат ALevelInstancePivot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает ALevelInstancePivot::StaticClass()
```

<a id="sym-1331457"></a>

## ALevelInstance::SupportsPartialEditorLoading

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 169 · function

```
bool ALevelInstance::SupportsPartialEditorLoading() const
```

AST · строки 169–172

```
171 Возвращает ILevelInstanceInterface::SupportsPartialEditorLoading() && LevelInstanceActorImpl.SupportsPartialEditorLoading()
```

<a id="sym-1331458"></a>

## ALevelInstance::SupportsPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 174 · function

```
bool ALevelInstance::SupportsPropertyOverrides() const
```

Возвращает результат LevelInstanceActorImpl.SupportsPropertyOverrides без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает LevelInstanceActorImpl.SupportsPropertyOverrides()
```

<a id="sym-1331459"></a>

## ALevelInstance::GetPropertyOverrideAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 179 · function

```
ULevelInstancePropertyOverrideAsset * ALevelInstance::GetPropertyOverrideAsset() const
```

AST · строки 179–182

```
181 Возвращает SupportsPropertyOverrides() ? PropertyOverrides : nullptr
```

<a id="sym-1331460"></a>

## ALevelInstance::CreateClassActorDesc

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 184 · function

```
TUniquePtr<FWorldPartitionActorDesc> ALevelInstance::CreateClassActorDesc() const
```

AST · строки 184–187

```
186 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FLevelInstanceActorDesc())
```

<a id="sym-1331461"></a>

## ALevelInstance::PostLoad

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 191 · function

```
void ALevelInstance::PostLoad()
```

AST · строки 191–204

```
193 Вызывает Super::PostLoad()
195 Записывает в LevelInstanceComponent значение Cast<ULevelInstanceComponent>(RootComponent)
196 Вызывает OnLevelInstanceActorPostLoad.Broadcast(this)
198 Ветка препроцессора — #if WITH_EDITORONLY_DATA
199   Если (IsRunningCookCommandlet() && ShouldCookWorldAsset())
201     Записывает в CookedWorldAsset значение GetWorldAsset()
```

<a id="sym-1331462"></a>

## ALevelInstance::OnCookEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 206 · function

```
void ALevelInstance::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 206–218

```
208 Вызывает Super::OnCookEvent(CookEvent, CookContext)
210 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies)
212   Объявляет — FName WorldPackageName = FName(GetWorldAsset().GetLongPackageName());
213   Если (!WorldPackageName.IsNone())
215     Вызывает CookContext.AddLoadBuildDependency(UE::Cook::FCookDependency::Package(WorldPackageName))
```

<a id="sym-1331463"></a>

## ALevelInstance::ShouldCookWorldAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 220 · function

```
bool ALevelInstance::ShouldCookWorldAsset() const
```

AST · строки 220–225

```
224 Возвращает !IsTemplate() || GetDesiredRuntimeBehavior() == ELevelInstanceRuntimeBehavior::LevelStreaming
```

<a id="sym-1331464"></a>

## ALevelInstance::PreEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 227 · function

```
void ALevelInstance::PreEditUndo()
```

AST · строки 227–230

```
229 Вызывает LevelInstanceActorImpl.PreEditUndo([this]() { Super::PreEditUndo(); })
```

<a id="sym-1331465"></a>

## ALevelInstance::PreEditUndo::__anon5f8ab9ba0102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 229 · function

```
ALevelInstance::PreEditUndo::__anon5f8ab9ba0102()
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — [this]
229 Вызывает Super::PreEditUndo()
```

<a id="sym-1331466"></a>

## ALevelInstance::PostEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 232 · function

```
void ALevelInstance::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

AST · строки 232–235

```
234 Вызывает LevelInstanceActorImpl.PostEditUndo(TransactionAnnotation, [this](TSharedPtr<ITransactionObjectAnnotation> InTransactionAnnotation) { Super::PostEditUndo(InTransactionAnnotation); })
```

<a id="sym-1331467"></a>

## ALevelInstance::PostEditUndo::__anon5f8ab9ba0202

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 234 · function

```
ALevelInstance::PostEditUndo::__anon5f8ab9ba0202(TSharedPtr<ITransactionObjectAnnotation> InTransactionAnnotation)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Вызывает Super::PostEditUndo(InTransactionAnnotation)
```

<a id="sym-1331468"></a>

## ALevelInstance::PostEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 237 · function

```
void ALevelInstance::PostEditUndo()
```

AST · строки 237–240

```
239 Вызывает LevelInstanceActorImpl.PostEditUndo([this]() { Super::PostEditUndo(); })
```

<a id="sym-1331469"></a>

## ALevelInstance::PostEditUndo::__anon5f8ab9ba0302

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 239 · function

```
ALevelInstance::PostEditUndo::__anon5f8ab9ba0302()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this]
239 Вызывает Super::PostEditUndo()
```

<a id="sym-1331470"></a>

## ALevelInstance::PreEditChange

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 242 · function

```
void ALevelInstance::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 242–246

```
244 Объявляет — const bool bWorldAssetChange = PropertyThatWillChange && (PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(ALevelInstance, WorldAsset));
245 Вызывает LevelInstanceActorImpl.PreEditChange(PropertyThatWillChange, bWorldAssetChange, [this](FProperty* Property) { Super::PreEditChange(Property); })
```

<a id="sym-1331471"></a>

## ALevelInstance::PreEditChange::__anon5f8ab9ba0402

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 245 · function

```
ALevelInstance::PreEditChange::__anon5f8ab9ba0402(FProperty* Property)
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [this]
245 Вызывает Super::PreEditChange(Property)
```

<a id="sym-1331472"></a>

## ALevelInstance::CheckForErrors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 248 · function

```
void ALevelInstance::CheckForErrors()
```

AST · строки 248–253

```
250 Вызывает Super::CheckForErrors()
252 Вызывает LevelInstanceActorImpl.CheckForErrors()
```

<a id="sym-1331473"></a>

## ALevelInstance::SetWorldAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 255 · function

```
bool ALevelInstance::SetWorldAsset(TSoftObjectPtr<UWorld> InWorldAsset)
```

AST · строки 255–266

```
257 Объявляет — FString Reason;
258 Если (!ULevelInstanceSubsystem::CanUseWorldAsset(this, InWorldAsset, &Reason))
260   Вызывает UE_LOGF(LogLevelInstance, Warning, "%ls", *Reason)
261   Возвращает false
264 Записывает в WorldAsset значение InWorldAsset
265 Возвращает true
```

<a id="sym-1331474"></a>

## ALevelInstance::PostEditChangeProperty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 268 · function

```
void ALevelInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 268–283

```
270 Объявляет — const bool bWorldAssetChange = PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ALevelInstance, WorldAsset);
272 Вызывает LevelInstanceActorImpl.PostEditChangeProperty(PropertyChangedEvent, bWorldAssetChange, [this](FPropertyChangedEvent& Event) { Super::PostEditChangeProperty(Event); })
274 Ветка препроцессора — #if WITH_EDITORONLY_DATA
275   Объявляет — const bool bLIBehaviorChange = PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ALevelInstance, DesiredRuntimeBehavior);
277   Если (bLIBehaviorChange)
279     Записывает в LevelInstanceComponent->ShadowDesiredRuntimeBehavior значение DesiredRuntimeBehavior
```

<a id="sym-1331475"></a>

## ALevelInstance::PostEditChangeProperty::__anon5f8ab9ba0502

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 272 · function

```
ALevelInstance::PostEditChangeProperty::__anon5f8ab9ba0502(FPropertyChangedEvent& Event)
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — [this]
272 Вызывает Super::PostEditChangeProperty(Event)
```

<a id="sym-1331476"></a>

## ALevelInstance::CanEditChange

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 285 · function

```
bool ALevelInstance::CanEditChange(const FProperty * Property) const
```

AST · строки 285–288

```
287 Возвращает Super::CanEditChange(Property) && LevelInstanceActorImpl.CanEditChange(Property)
```

<a id="sym-1331477"></a>

## ALevelInstance::CanEditChangeComponent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 290 · function

```
bool ALevelInstance::CanEditChangeComponent(const UActorComponent * InComponent,const FProperty * InProperty) const
```

AST · строки 290–293

```
292 Возвращает Super::CanEditChangeComponent(InComponent, InProperty) && LevelInstanceActorImpl.CanEditChangeComponent(InComponent, InProperty)
```

<a id="sym-1331478"></a>

## ALevelInstance::ResolveSubobject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 295 · function

```
bool ALevelInstance::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

Возвращает результат LevelInstanceActorImpl.ResolveSubobject с аргументами SubObjectPath, OutObject, bLoadIfExists. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает LevelInstanceActorImpl.ResolveSubobject(SubObjectPath, OutObject, bLoadIfExists)
```

<a id="sym-1331479"></a>

## ALevelInstance::PostEditImport

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 300 · function

```
void ALevelInstance::PostEditImport()
```

AST · строки 300–303

```
302 Вызывает LevelInstanceActorImpl.PostEditImport([this]() { Super::PostEditImport(); })
```

<a id="sym-1331480"></a>

## ALevelInstance::PostEditImport::__anon5f8ab9ba0602

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 302 · function

```
ALevelInstance::PostEditImport::__anon5f8ab9ba0602()
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — [this]
302 Вызывает Super::PostEditImport()
```

<a id="sym-1331481"></a>

## ALevelInstance::CanDeleteSelectedActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 305 · function

```
bool ALevelInstance::CanDeleteSelectedActor(FText & OutReason) const
```

AST · строки 305–308

```
307 Возвращает Super::CanDeleteSelectedActor(OutReason) && LevelInstanceActorImpl.CanDeleteSelectedActor(OutReason)
```

<a id="sym-1331482"></a>

## ALevelInstance::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 310 · function

```
void ALevelInstance::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

AST · строки 310–313

```
312 Вызывает LevelInstanceActorImpl.SetIsTemporarilyHiddenInEditor(bIsHidden, [this](bool bInHidden) { Super::SetIsTemporarilyHiddenInEditor(bInHidden); })
```

<a id="sym-1331483"></a>

## ALevelInstance::SetIsTemporarilyHiddenInEditor::__anon5f8ab9ba0702

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 312 · function

```
ALevelInstance::SetIsTemporarilyHiddenInEditor::__anon5f8ab9ba0702(bool bInHidden)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — [this]
312 Вызывает Super::SetIsTemporarilyHiddenInEditor(bInHidden)
```

<a id="sym-1331484"></a>

## ALevelInstance::SetIsHiddenEdLayer

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 315 · function

```
bool ALevelInstance::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

AST · строки 315–318

```
317 Возвращает LevelInstanceActorImpl.SetIsHiddenEdLayer(bIsHiddenEdLayer, [this](bool bInHiddenEdLayer) { return Super::SetIsHiddenEdLayer(bInHiddenEdLayer); })
```

<a id="sym-1331485"></a>

## ALevelInstance::SetIsHiddenEdLayer::__anon5f8ab9ba0802

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 317 · function

```
ALevelInstance::SetIsHiddenEdLayer::__anon5f8ab9ba0802(bool bInHiddenEdLayer)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Возвращает Super::SetIsHiddenEdLayer(bInHiddenEdLayer)
```

<a id="sym-1331486"></a>

## ALevelInstance::EditorGetUnderlyingActors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 320 · function

```
void ALevelInstance::EditorGetUnderlyingActors(TSet<AActor * > & OutUnderlyingActors) const
```

AST · строки 320–324

```
322 Вызывает Super::EditorGetUnderlyingActors(OutUnderlyingActors)
323 Вызывает LevelInstanceActorImpl.EditorGetUnderlyingActors(OutUnderlyingActors)
```

<a id="sym-1331487"></a>

## ALevelInstance::GetStreamingBounds

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 326 · function

```
void ALevelInstance::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 326–341

```
328 Вызывает Super::GetStreamingBounds(OutRuntimeBounds, OutEditorBounds)
330 Объявляет — FBox LevelInstanceRuntimeBounds;
331 Если (LevelInstanceActorImpl.GetBounds(LevelInstanceRuntimeBounds))
333   Записывает в OutRuntimeBounds значение LevelInstanceRuntimeBounds
336 Объявляет — FBox LevelInstanceEditorBounds;
337 Если (LevelInstanceActorImpl.GetEditorBounds(LevelInstanceEditorBounds))
339   Записывает в OutEditorBounds значение LevelInstanceEditorBounds
```

<a id="sym-1331488"></a>

## ALevelInstance::IsUserManaged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 343 · function

```
bool ALevelInstance::IsUserManaged() const
```

AST · строки 343–346

```
345 Возвращает Super::IsUserManaged() || LevelInstanceActorImpl.IsUserManaged()
```

<a id="sym-1331489"></a>

## ALevelInstance::ShouldExport

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 348 · function

```
bool ALevelInstance::ShouldExport()
```

AST · строки 348–351

```
350 Возвращает Super::ShouldExport() && LevelInstanceActorImpl.ShouldExport()
```

<a id="sym-1331490"></a>

## ALevelInstance::IsLockLocation

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 353 · function

```
bool ALevelInstance::IsLockLocation() const
```

AST · строки 353–356

```
355 Возвращает Super::IsLockLocation() || LevelInstanceActorImpl.IsLockLocation()
```

<a id="sym-1331491"></a>

## ALevelInstance::IsActorLabelEditable

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 358 · function

```
bool ALevelInstance::IsActorLabelEditable() const
```

AST · строки 358–361

```
360 Возвращает Super::IsActorLabelEditable() && LevelInstanceActorImpl.IsActorLabelEditable()
```

<a id="sym-1331492"></a>

## ALevelInstance::GetReferencedContentObjects

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 363 · function

```
bool ALevelInstance::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 363–367

```
365 Вызывает Objects.Add(const_cast<ALevelInstance*>(this))
366 Возвращает true
```

<a id="sym-1331493"></a>

## ALevelInstance::GetSoftReferencedContentObjects

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 369 · function

```
bool ALevelInstance::GetSoftReferencedContentObjects(TArray<FSoftObjectPath> & SoftObjects) const
```

AST · строки 369–377

```
371 Если (GetWorldAsset().ToSoftObjectPath().IsValid())
373   Вызывает SoftObjects.Add(GetWorldAsset().ToSoftObjectPath())
374   Возвращает true
376 Возвращает false
```

<a id="sym-1331494"></a>

## ALevelInstance::OpenAssetEditor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 379 · function

```
bool ALevelInstance::OpenAssetEditor()
```

AST · строки 379–388

```
381 Объявляет — FText Reason;
382 Если (!CanEnterEdit(&Reason))
384   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Reason)
385   Возвращает false
387 Возвращает EnterEdit()
```

<a id="sym-1331495"></a>

## ALevelInstance::EditorCanAttachFrom

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 390 · function

```
bool ALevelInstance::EditorCanAttachFrom(const AActor * InChild,FText & OutReason) const
```

AST · строки 390–398

```
392 Если (IsEditing())
394   Возвращает true
397 Возвращает false
```

<a id="sym-1331496"></a>

## ALevelInstance::GetComponentsBoundingBox

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 400 · function

```
FBox ALevelInstance::GetComponentsBoundingBox(bool bNonColliding,bool bIncludeFromChildActors) const
```

AST · строки 400–411

```
402 Объявляет — FBox Box = Super::GetComponentsBoundingBox(bNonColliding, bIncludeFromChildActors);
404 Объявляет — FBox LevelInstanceBounds;
405 Если (LevelInstanceActorImpl.GetBounds(LevelInstanceBounds))
407   Обновляет Box операцией += с LevelInstanceBounds
410 Возвращает Box
```

<a id="sym-1331497"></a>

## ALevelInstance::PushSelectionToProxies

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 413 · function

```
void ALevelInstance::PushSelectionToProxies()
```

AST · строки 413–418

```
415 Вызывает Super::PushSelectionToProxies()
417 Вызывает LevelInstanceActorImpl.PushSelectionToProxies()
```

<a id="sym-1331498"></a>

## ALevelInstance::PushLevelInstanceEditingStateToProxies

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 420 · function

```
void ALevelInstance::PushLevelInstanceEditingStateToProxies(bool bInEditingState)
```

AST · строки 420–425

```
422 Вызывает Super::PushLevelInstanceEditingStateToProxies(bInEditingState)
424 Вызывает LevelInstanceActorImpl.PushLevelInstanceEditingStateToProxies(bInEditingState)
```

<a id="sym-1331499"></a>

## ALevelInstance::IsHLODRelevant

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 427 · function

```
bool ALevelInstance::IsHLODRelevant() const
```

AST · строки 427–435

```
429 Если (!IsWorldAssetValid())
431   Возвращает false
434 Возвращает Super::IsHLODRelevant()
```

<a id="sym-1331500"></a>

## ALevelInstance::HasHLODRelevantComponents

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 437 · function

```
bool ALevelInstance::HasHLODRelevantComponents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 437–441

```
440 Возвращает true
```

<a id="sym-1331501"></a>

## ALevelInstance::SetDesiredRuntimeBehavior

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActor.cpp, строка 443 · function

```
void ALevelInstance::SetDesiredRuntimeBehavior(ELevelInstanceRuntimeBehavior NewBehavior)
```

AST · строки 443–447

```
445 Записывает в DesiredRuntimeBehavior значение NewBehavior
446 Записывает в LevelInstanceComponent->ShadowDesiredRuntimeBehavior значение NewBehavior
```

<a id="sym-1331502"></a>

## FLevelInstanceActorGuid::AssignIfInvalid

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorGuid.cpp, строка 8 · function

```
void FLevelInstanceActorGuid::AssignIfInvalid()
```

AST · строки 8–14

```
10 Если (!ActorGuid.IsValid())
12   Записывает в ActorGuid значение FGuid::NewGuid()
```

<a id="sym-1331503"></a>

## FLevelInstanceActorGuid::IsValid

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorGuid.cpp, строка 17 · function

```
bool FLevelInstanceActorGuid::IsValid() const
```

AST · строки 17–20

```
19 Возвращает GetGuid_Internal().IsValid()
```

<a id="sym-1331504"></a>

## FLevelInstanceActorGuid::GetGuid

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorGuid.cpp, строка 22 · function

```
const FGuid & FLevelInstanceActorGuid::GetGuid() const
```

Границы Ctags · строки 22–27

```
24 Объявляет — const FGuid& Guid = GetGuid_Internal();
25 Вызывает check(Actor->IsTemplate() || Guid.IsValid())
26 Возвращает Guid
```

<a id="sym-1331505"></a>

## FLevelInstanceActorGuid::GetGuid_Internal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorGuid.cpp, строка 29 · function

```
const FGuid & FLevelInstanceActorGuid::GetGuid_Internal() const
```

Границы Ctags · строки 29–39

```
31 Вызывает check(Actor)
32 Ветка препроцессора — #if WITH_EDITOR
34   Объявляет — const FGuid& Guid = (!Actor->GetWorld() || !Actor->GetWorld()->IsGameWorld() || !Actor->GetIsReplicated() || Actor->HasAuthority()) ? Actor->GetActorGuid() : ActorGuid;
35   Ветка препроцессора — #else
36     Объявляет — const FGuid& Guid = ActorGuid;
38 Возвращает Guid
```

<a id="sym-1331506"></a>

## operator <<

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorGuid.cpp, строка 41 · function

```
FArchive & operator <<(FArchive & Ar,FLevelInstanceActorGuid & LevelInstanceActorGuid)
```

Границы Ctags · строки 41–84

```
43 Вызывает check(LevelInstanceActorGuid.Actor)
44 Ветка препроцессора — #if WITH_EDITOR
45   Если (!LevelInstanceActorGuid.Actor->IsTemplate())
47     Если (Ar.IsSaving() && Ar.IsCooking())
49       Объявляет — FGuid Guid = LevelInstanceActorGuid.GetGuid();
50       Операция — Ar << Guid
52     Иначе
52       Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
54         Если (Ar.IsLoading())
56           Операция — Ar << LevelInstanceActorGuid.ActorGuid
58         Иначе
58           Если (Ar.IsSaving())
60             Объявляет — FGuid Guid = LevelInstanceActorGuid.GetGuid();
61             Операция — Ar << Guid
65   Ветка препроцессора — #else
66     Если (Ar.IsLoading())
68       Если (LevelInstanceActorGuid.Actor->IsTemplate())
70         Вызывает check(!LevelInstanceActorGuid.ActorGuid.IsValid())
72       Иначе
72         Если (Ar.GetPortFlags() & PPF_Duplicate)
74           Записывает в LevelInstanceActorGuid.ActorGuid значение FGuid::NewGuid()
76         Иначе
76           Если (Ar.IsPersistent())
78             Операция — Ar << LevelInstanceActorGuid.ActorGuid
79             Вызывает check(LevelInstanceActorGuid.ActorGuid.IsValid())
83 Возвращает Ar
```

<a id="sym-1331507"></a>

## FLevelInstanceActorImpl::RegisterLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 27 · function

```
void FLevelInstanceActorImpl::RegisterLevelInstance()
```

AST · строки 27–41

```
29 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
31   Записывает в LevelInstanceID значение LevelInstanceSubsystem->RegisterLevelInstance(LevelInstance)
33   Вызывает LevelInstance->LoadLevelInstance()
35   Ветка препроцессора — #if WITH_EDITOR
38     Вызывает LevelInstance->GetLevelInstanceComponent()->UpdateEditorInstanceActor()
```

<a id="sym-1331508"></a>

## FLevelInstanceActorImpl::UnregisterLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 43 · function

```
void FLevelInstanceActorImpl::UnregisterLevelInstance()
```

AST · строки 43–69

```
46 Если (!LevelInstanceID.IsValid())
48   Завершает вызов без значения
51 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
53   Вызывает LevelInstanceSubsystem->UnregisterLevelInstance(LevelInstance)
54   Если (ULevel* LoadedLevel = LevelInstance->GetLoadedLevel())
56     Вызывает FActorInstanceGuid::ReleaseLevelInstanceGuid(LoadedLevel)
59   Вызывает LevelInstance->UnloadLevelInstance()
61   Ветка препроцессора — #if WITH_EDITOR
63     Вызывает LevelInstance->GetLevelInstanceComponent()->CachedEditorInstanceActorPtr.Reset()
67   Записывает в LevelInstanceID значение FLevelInstanceID()
```

<a id="sym-1331509"></a>

## FLevelInstanceActorImpl::GetLevelInstanceID

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 71 · function

```
const FLevelInstanceID & FLevelInstanceActorImpl::GetLevelInstanceID() const
```

Границы Ctags · строки 71–75

```
73 Вызывает check(HasValidLevelInstanceID())
74 Возвращает LevelInstanceID
```

<a id="sym-1331510"></a>

## FLevelInstanceActorImpl::HasValidLevelInstanceID

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 77 · function

```
bool FLevelInstanceActorImpl::HasValidLevelInstanceID() const
```

Возвращает результат LevelInstanceID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LevelInstanceID.IsValid()
```

<a id="sym-1331511"></a>

## FLevelInstanceActorImpl::IsLoadingEnabled

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 82 · function

```
bool FLevelInstanceActorImpl::IsLoadingEnabled() const
```

AST · строки 82–89

```
84 Ветка препроцессора — #if WITH_EDITOR
85   Возвращает !bGuardLoadUnload && !CastChecked<AActor>(LevelInstance)->bIsEditorPreviewActor
86   Ветка препроцессора — #else
87     Возвращает true
```

<a id="sym-1331512"></a>

## FLevelInstanceActorImpl::OnLevelInstanceLoaded

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 91 · function

```
void FLevelInstanceActorImpl::OnLevelInstanceLoaded()
```

AST · строки 91–115

```
93 Вызывает FActorInstanceGuid::SetLevelInstanceGuid(LevelInstance->GetLoadedLevel(), ULevelInstanceSubsystem::GetOwningLevel(LevelInstance->GetLoadedLevel()), LevelInstance->GetLevelInstanceGuid())
95 Ветка препроцессора — #if WITH_EDITOR
96   Объявляет — AActor* Actor = CastChecked<AActor>(LevelInstance);
97   Если (!Actor->GetWorld()->IsGameWorld())
100     Объявляет — bool bHiddenInEditor = false;
101     Вызывает LevelInstance->GetLevelInstanceSubsystem()->ForEachLevelInstanceAncestorsAndSelf(Actor, [&bHiddenInEditor](const ILevelInstanceInterface* AncestorOrSelf) { const AActor* AncestorOrSelfActor = CastChecked<AActor>(AncestorOrSelf); AncestorOrSelfActor->GetLevel()->MarkLevelBoundsDirty(); bHiddenInEditor |= AncestorOrSelfActor->IsTemporarilyHiddenInEditor(); return true; })
109     Если (bHiddenInEditor)
111       Вызывает Actor->SetIsTemporarilyHiddenInEditor(bHiddenInEditor)
```

<a id="sym-1331513"></a>

## FLevelInstanceActorImpl::OnLevelInstanceLoaded::__anon21ef656c0102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 102 · function

```
FLevelInstanceActorImpl::OnLevelInstanceLoaded::__anon21ef656c0102(const ILevelInstanceInterface* AncestorOrSelf)
```

Лямбда AST · строки 102–107

```
101 Захват лямбды — [&bHiddenInEditor]
103 Объявляет — const AActor* AncestorOrSelfActor = CastChecked<AActor>(AncestorOrSelf);
104 Вызывает AncestorOrSelfActor->GetLevel()->MarkLevelBoundsDirty()
105 Обновляет bHiddenInEditor операцией |= с AncestorOrSelfActor->IsTemporarilyHiddenInEditor()
106 Возвращает true
```

<a id="sym-1331514"></a>

## FLevelInstanceActorImpl::ResolveSubobject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 118 · function

```
bool FLevelInstanceActorImpl::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

AST · строки 118–126

```
120 Если (ULevel* Level = LevelInstance->GetLoadedLevel())
122   Возвращает Level->ResolveSubobject(SubObjectPath, OutObject, bLoadIfExists)
125 Возвращает false
```

<a id="sym-1331515"></a>

## FLevelInstanceActorImpl::SupportsPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 128 · function

```
bool FLevelInstanceActorImpl::SupportsPropertyOverrides() const
```

AST · строки 128–131

```
130 Возвращает ULevelInstanceSettings::Get()->IsPropertyOverrideEnabled()
```

<a id="sym-1331516"></a>

## FLevelInstanceActorImpl::SupportsPartialEditorLoading

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 133 · function

```
bool FLevelInstanceActorImpl::SupportsPartialEditorLoading() const
```

AST · строки 133–136

```
135 Возвращает bAllowPartialLoading
```

<a id="sym-1331517"></a>

## FLevelInstanceActorImpl::PreEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 138 · function

```
void FLevelInstanceActorImpl::PreEditUndo(TFunctionRef<void ()> SuperCall)
```

AST · строки 138–150

```
140 Записывает в CachedLevelInstanceID значение LevelInstanceID
141 Записывает в CachedWorldAsset значение LevelInstance->GetWorldAsset()
143 Объявляет — AActor* Actor = CastChecked<AActor>(LevelInstance);
144 Записывает в bCachedIsTemporarilyHiddenInEditor значение Actor->IsTemporarilyHiddenInEditor(false)
147 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
148 Вызывает SuperCall()
```

<a id="sym-1331518"></a>

## FLevelInstanceActorImpl::PostEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 152 · function

```
void FLevelInstanceActorImpl::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation,TFunctionRef<void (TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)> SuperCall)
```

AST · строки 152–160

```
155 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
156 Вызывает SuperCall(TransactionAnnotation)
159 Вызывает PostEditUndoInternal()
```

<a id="sym-1331519"></a>

## FLevelInstanceActorImpl::PostEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 162 · function

```
void FLevelInstanceActorImpl::PostEditUndo(TFunctionRef<void ()> SuperCall)
```

AST · строки 162–170

```
165 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
166 Вызывает SuperCall()
169 Вызывает PostEditUndoInternal()
```

<a id="sym-1331520"></a>

## FLevelInstanceActorImpl::PostEditUndoInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 172 · function

```
void FLevelInstanceActorImpl::PostEditUndoInternal()
```

AST · строки 172–211

```
174 Если (CachedWorldAsset != LevelInstance->GetWorldAsset())
176   Вызывает LevelInstance->UpdateLevelInstanceFromWorldAsset()
179 Объявляет — AActor* Actor = CastChecked<AActor>(LevelInstance);
180 Если (bCachedIsTemporarilyHiddenInEditor != Actor->IsTemporarilyHiddenInEditor(false))
182   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
184     Вызывает LevelInstanceSubsystem->SetIsTemporarilyHiddenInEditor(LevelInstance, !bCachedIsTemporarilyHiddenInEditor)
189 Если (LevelInstance->HasValidLevelInstanceID() && !LevelInstance->IsLoaded())
191   Вызывает LevelInstance->LoadLevelInstance()
193 Иначе
193   Если (!IsValidChecked(Actor))
196     Объявляет — TGuardValue<FLevelInstanceID> LevelInstanceIDGuard(LevelInstanceID, CachedLevelInstanceID);
197     Если (LevelInstance->IsLoaded())
199       Вызывает LevelInstance->UnloadLevelInstance()
203 Записывает в CachedLevelInstanceID значение FLevelInstanceID()
204 Вызывает CachedWorldAsset.Reset()
206 Если (ULevelInstanceComponent* LevelInstanceComponent = LevelInstance->GetLevelInstanceComponent())
209   Вызывает LevelInstanceComponent->UpdateEditorInstanceActor()
```

<a id="sym-1331521"></a>

## FLevelInstanceActorImpl::PostEditImport

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 213 · function

```
void FLevelInstanceActorImpl::PostEditImport(TFunctionRef<void ()> SuperCall)
```

AST · строки 213–220

```
216 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
217 Вызывает SuperCall()
219 Вызывает LevelInstance->UpdateLevelInstanceFromWorldAsset()
```

<a id="sym-1331522"></a>

## FLevelInstanceActorImpl::PreEditChange

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 222 · function

```
void FLevelInstanceActorImpl::PreEditChange(FProperty * Property,bool bWorldAssetChange,TFunctionRef<void (FProperty *)> SuperCall)
```

AST · строки 222–235

```
225 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
226 Вызывает SuperCall(Property)
229 Если (bWorldAssetChange)
231   Записывает в CachedWorldAsset значение LevelInstance->GetWorldAsset()
232   Записывает в bAllowPartialLoading значение false
233   Вызывает IWorldPartitionActorLoaderInterface::RefreshLoadedState(true)
```

<a id="sym-1331523"></a>

## FLevelInstanceActorImpl::PostEditChangeProperty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 237 · function

```
void FLevelInstanceActorImpl::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent,bool bWorldAssetChange,TFunction<void (FPropertyChangedEvent &)> SuperCall)
```

AST · строки 237–258

```
240 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
241 Вызывает SuperCall(PropertyChangedEvent)
244 Если (bWorldAssetChange)
246   Объявляет — FString Reason;
247   Если (!ULevelInstanceSubsystem::CanUseWorldAsset(LevelInstance, LevelInstance->GetWorldAsset(), &Reason))
249     Вызывает UE_LOGF(LogLevelInstance, Warning, "%ls", *Reason)
250     Вызывает LevelInstance->SetWorldAsset(CachedWorldAsset)
252   Иначе
254     Вызывает LevelInstance->UpdateLevelInstanceFromWorldAsset()
256   Вызывает CachedWorldAsset.Reset()
```

<a id="sym-1331524"></a>

## FLevelInstanceActorImpl::CanDeleteSelectedActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 260 · function

```
bool FLevelInstanceActorImpl::CanDeleteSelectedActor(FText & OutReason) const
```

AST · строки 260–274

```
262 Если (LevelInstance->IsEditing())
264   Записывает в OutReason значение LOCTEXT("HasEditingLevel", "Can't delete LevelInstance because it is editing!")
265   Возвращает false
268 Если (LevelInstance->HasChildEdit())
270   Записывает в OutReason значение LOCTEXT("HasEditingChildLevel", "Can't delete LevelInstance because it has editing child LevelInstances!")
271   Возвращает false
273 Возвращает true
```

<a id="sym-1331525"></a>

## FLevelInstanceActorImpl::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 276 · function

```
void FLevelInstanceActorImpl::SetIsTemporarilyHiddenInEditor(bool bIsHidden,TFunctionRef<void (bool)> SuperCall)
```

AST · строки 276–287

```
279 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
280 Вызывает SuperCall(bIsHidden)
283 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
285   Вызывает LevelInstanceSubsystem->SetIsTemporarilyHiddenInEditor(LevelInstance, bIsHidden)
```

<a id="sym-1331526"></a>

## FLevelInstanceActorImpl::SetIsHiddenEdLayer

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 289 · function

```
bool FLevelInstanceActorImpl::SetIsHiddenEdLayer(bool bIsHiddenEdLayer,TFunctionRef<bool (bool)> SuperCall)
```

AST · строки 289–305

```
291 Объявляет — bool bHasChanged = false;
293 Объявляет — TGuardValue<bool> LoadUnloadGuard(bGuardLoadUnload, true);
294 Записывает в bHasChanged значение SuperCall(bIsHiddenEdLayer)
297 Если (bHasChanged)
299   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
301     Вызывает LevelInstanceSubsystem->SetIsHiddenEdLayer(LevelInstance, bIsHiddenEdLayer)
304 Возвращает bHasChanged
```

<a id="sym-1331527"></a>

## FLevelInstanceActorImpl::EditorGetUnderlyingActors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 307 · function

```
void FLevelInstanceActorImpl::EditorGetUnderlyingActors(TSet<AActor * > & OutUnderlyingActors) const
```

AST · строки 307–322

```
309 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
311   Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstance, [&](AActor* LevelActor) { bool bAlreadySet = false; OutUnderlyingActors.Add(LevelActor, &bAlreadySet); if (!bAlreadySet) { LevelActor->EditorGetUnderlyingActors(OutUnderlyingActors); } return true; })
```

<a id="sym-1331528"></a>

## FLevelInstanceActorImpl::EditorGetUnderlyingActors::__anon21ef656c0202

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 312 · function

```
FLevelInstanceActorImpl::EditorGetUnderlyingActors::__anon21ef656c0202(AActor* LevelActor)
```

Лямбда AST · строки 312–320

```
311 Захват лямбды — [&]
313 Объявляет — bool bAlreadySet = false;
314 Вызывает OutUnderlyingActors.Add(LevelActor, &bAlreadySet)
315 Если (!bAlreadySet)
317   Вызывает LevelActor->EditorGetUnderlyingActors(OutUnderlyingActors)
319 Возвращает true
```

<a id="sym-1331529"></a>

## FLevelInstanceActorImpl::IsLockedActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 324 · function

```
bool FLevelInstanceActorImpl::IsLockedActor() const
```

AST · строки 324–343

```
326 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
327 Если (LevelInstanceActor->IsInLevelInstance() && !LevelInstanceActor->IsInAnyEditLevelInstance())
329   Возвращает true
332 Если (LevelInstance->IsEditing() || LevelInstance->IsEditingPropertyOverrides())
334   Возвращает true
337 Если (LevelInstance->HasChildEdit())
339   Возвращает true
342 Возвращает false
```

<a id="sym-1331530"></a>

## FLevelInstanceActorImpl::ShouldExport

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 345 · function

```
bool FLevelInstanceActorImpl::ShouldExport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 345–348

```
347 Возвращает true
```

<a id="sym-1331531"></a>

## FLevelInstanceActorImpl::IsUserManaged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 350 · function

```
bool FLevelInstanceActorImpl::IsUserManaged() const
```

AST · строки 350–353

```
352 Возвращает !IsLockedActor()
```

<a id="sym-1331532"></a>

## FLevelInstanceActorImpl::IsLockLocation

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 355 · function

```
bool FLevelInstanceActorImpl::IsLockLocation() const
```

Возвращает результат IsLockedActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает IsLockedActor()
```

<a id="sym-1331533"></a>

## FLevelInstanceActorImpl::IsActorLabelEditable

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 360 · function

```
bool FLevelInstanceActorImpl::IsActorLabelEditable() const
```

AST · строки 360–363

```
362 Возвращает !IsLockedActor()
```

<a id="sym-1331534"></a>

## FLevelInstanceActorImpl::CanEditChange

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 365 · function

```
bool FLevelInstanceActorImpl::CanEditChange(const FProperty * Property) const
```

AST · строки 365–368

```
367 Возвращает !IsLockedActor()
```

<a id="sym-1331535"></a>

## FLevelInstanceActorImpl::CanEditChangeComponent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 370 · function

```
bool FLevelInstanceActorImpl::CanEditChangeComponent(const UActorComponent * Component,const FProperty * InProperty) const
```

AST · строки 370–373

```
372 Возвращает !IsLockedActor()
```

<a id="sym-1331536"></a>

## FLevelInstanceActorImpl::GetBounds

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 375 · function

```
bool FLevelInstanceActorImpl::GetBounds(FBox & OutBounds) const
```

AST · строки 375–390

```
378 Если (LevelInstance->IsLoadingEnabled())
380   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
382     Если (LevelInstanceSubsystem->GetLevelInstanceBounds(LevelInstance, OutBounds))
384       Возвращает true
389 Возвращает false
```

<a id="sym-1331537"></a>

## FLevelInstanceActorImpl::GetEditorBounds

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 392 · function

```
bool FLevelInstanceActorImpl::GetEditorBounds(FBox & OutBounds) const
```

AST · строки 392–406

```
394 Если (LevelInstance->IsLoadingEnabled())
396   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
398     Если (LevelInstanceSubsystem->GetLevelInstanceEditorBounds(LevelInstance, OutBounds))
400       Возвращает true
405 Возвращает false
```

<a id="sym-1331538"></a>

## FLevelInstanceActorImpl::PushSelectionToProxies

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 408 · function

```
void FLevelInstanceActorImpl::PushSelectionToProxies()
```

AST · строки 408–423

```
411 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
413   Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstance, [](AActor* LevelActor) { if (ALevelInstanceEditorInstanceActor* EditorInstanceActor = Cast<ALevelInstanceEditorInstanceActor>(LevelActor)) { EditorInstanceActor->PushSelectionToProxies(); return false; } return true; })
```

<a id="sym-1331539"></a>

## FLevelInstanceActorImpl::PushSelectionToProxies::__anon21ef656c0302

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 414 · function

```
FLevelInstanceActorImpl::PushSelectionToProxies::__anon21ef656c0302(AActor* LevelActor)
```

Лямбда AST · строки 414–421

```
413 Захват лямбды — []
415 Если (ALevelInstanceEditorInstanceActor* EditorInstanceActor = Cast<ALevelInstanceEditorInstanceActor>(LevelActor))
417   Вызывает EditorInstanceActor->PushSelectionToProxies()
418   Возвращает false
420 Возвращает true
```

<a id="sym-1331540"></a>

## FLevelInstanceActorImpl::PushLevelInstanceEditingStateToProxies

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 425 · function

```
void FLevelInstanceActorImpl::PushLevelInstanceEditingStateToProxies(bool bInEditingState)
```

AST · строки 425–436

```
428 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
430   Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstance, [bInEditingState](AActor* LevelActor) { LevelActor->PushLevelInstanceEditingStateToProxies(bInEditingState); return true; })
```

<a id="sym-1331541"></a>

## FLevelInstanceActorImpl::PushLevelInstanceEditingStateToProxies::__anon21ef656c0402

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 431 · function

```
FLevelInstanceActorImpl::PushLevelInstanceEditingStateToProxies::__anon21ef656c0402(AActor* LevelActor)
```

Лямбда AST · строки 431–434

```
430 Захват лямбды — [bInEditingState]
432 Вызывает LevelActor->PushLevelInstanceEditingStateToProxies(bInEditingState)
433 Возвращает true
```

<a id="sym-1331542"></a>

## FLevelInstanceActorImpl::CheckForErrors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceActorImpl.cpp, строка 438 · function

```
void FLevelInstanceActorImpl::CheckForErrors()
```

AST · строки 438–477

```
440 Объявляет — AActor* Actor = CastChecked<AActor>(LevelInstance);
441 Если (Actor->IsTemplate())
443   Завершает вызов без значения
446 Объявляет — TArray<TPair<FText, TSoftObjectPtr<UWorld>>> LoopInfo;
447 Объявляет — const ILevelInstanceInterface* LoopStart = nullptr;
448 Если (!ULevelInstanceSubsystem::CheckForLoop(LevelInstance, LevelInstance->GetWorldAsset(), & LoopInfo, &LoopStart))
450   Объявляет — FMessageLog Message("MapCheck");
451   Объявляет — TSharedRef<FTokenizedMessage> Error = Message.Error()->AddToken(FTextToken::Create(LOCTEXT("LevelInstanceActor_Loop_CheckForErrors", "LevelInstance level loop found!")));
452   Объявляет — const AActor* LoopStartActor = CastChecked<AActor>(LoopStart);
453   Объявляет — TSoftObjectPtr<UWorld> LoopStartAsset(LoopStartActor->GetLevel()->GetTypedOuter<UWorld>());
454   Вызывает Error->AddToken(FAssetNameToken::Create(LoopStartAsset.GetLongPackageName(), FText::FromString(LoopStartAsset.GetAssetName())))
455   Вызывает Error->AddToken(FTextToken::Create(FText::FromString(TEXT(":"))))
456   Вызывает Error->AddToken(FUObjectToken::Create(LoopStartActor))
457   Цикл — for (int32 i = LoopInfo.Num() - 1; i >= 0; --i)
459     Вызывает Error->AddToken(FTextToken::Create(LoopInfo[i].Key))
460     Объявляет — TSoftObjectPtr<UWorld> LevelInstancePtr = LoopInfo[i].Value;
461     Вызывает Error->AddToken(FAssetNameToken::Create(LevelInstancePtr.GetLongPackageName(), FText::FromString(LevelInstancePtr.GetAssetName())))
464   Вызывает Error->AddToken(FMapErrorToken::Create(FName("LevelInstanceActor_Loop_CheckForErrors")))
467 Объявляет — FPackagePath WorldAssetPath;
468 Если (!FPackagePath::TryFromPackageName(LevelInstance->GetWorldAssetPackage(), WorldAssetPath) || !FPackageName::DoesPackageExist(WorldAssetPath))
470   Вызывает FMessageLog("MapCheck").Error() ->AddToken(FTextToken::Create(LOCTEXT("LevelInstanceActor_InvalidPackage", "LevelInstance actor"))) ->AddToken(FUObjectToken::Create(CastChecked<AActor>(LevelInstance))) ->AddToken(FTextToken::Create(FText::FromString(TEXT("refers to an invalid asset:")))) ->AddToken(FAssetNameToken::Create(LevelInstance->GetWorldAsset().GetLongPackageName(), FText::FromString(LevelInstance->GetWorldAsset().GetLongPackageName()))) ->AddToken(FMapErrorToken::Create(FName("LevelInstanceActor_InvalidPackage_CheckForErrors")))
```

<a id="sym-1331543"></a>

## ULevelInstanceComponent::ULevelInstanceComponent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 21 · function

```
ULevelInstanceComponent::ULevelInstanceComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–30

```
22 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bWasDirtyBeforeEditFilterChange(false)
27 Ветка препроцессора — #if WITH_EDITOR
28   Записывает в bWantsOnUpdateTransform значение true
```

<a id="sym-1331544"></a>

## ULevelInstanceComponent::Serialize

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 33 · function

```
void ULevelInstanceComponent::Serialize(FArchive & Ar)
```

AST · строки 33–42

```
35 Вызывает Super::Serialize(Ar)
36 Если (Ar.IsSaving() && Ar.IsObjectReferenceCollector() && !Ar.IsCooking())
38   Объявляет — FSoftObjectPathSerializationScope EditorOnlyScope(ESoftObjectPathCollectType::EditorOnlyCollect);
39   Объявляет — FSoftObjectPath SpriteAsset(GLevelSpriteAssetName);
40   Операция — Ar << SpriteAsset
```

<a id="sym-1331545"></a>

## ULevelInstanceComponent::OnRegister

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 46 · function

```
void ULevelInstanceComponent::OnRegister()
```

AST · строки 46–78

```
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
50   Записывает в bVisualizeComponent значение false
53 Вызывает Super::OnRegister()
55 Ветка препроцессора — #if WITH_EDITORONLY_DATA
56   Объявляет — AActor* Owner = GetOwner();
58   Если (GetWorld() && !GetWorld()->IsGameWorld())
61     Записывает в bVisualizeComponent значение true
62     Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
63     Вызывает CreateSpriteComponent(LoadObject<UTexture2D>(nullptr, GLevelSpriteAssetName), false)
64     Если (SpriteComponent)
66       Записывает в SpriteComponent->bShowLockedLocation значение false
67       Вызывает SpriteComponent->SetVisibility(ShouldShowSpriteComponent())
68       Вызывает SpriteComponent->RegisterComponent()
73   Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(GetOwner()))
75     Записывает в ShadowDesiredRuntimeBehavior значение LevelInstance->GetDesiredRuntimeBehavior()
```

<a id="sym-1331546"></a>

## ULevelInstanceComponent::SetFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 80 · function

```
void ULevelInstanceComponent::SetFilter(const FWorldPartitionActorFilter & InFilter,bool bNotify)
```

AST · строки 80–93

```
82 Если (GetFilter() != InFilter)
84   Вызывает Modify(!IsEditFilter())
85   Вызывает SetActiveFilter(InFilter)
86   Вызывает OnFilterChanged()
88   Если (bNotify)
90     Вызывает FWorldPartitionActorFilter::GetOnWorldPartitionActorFilterChanged().Broadcast()
```

<a id="sym-1331547"></a>

## ULevelInstanceComponent::SetActiveFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 95 · function

```
void ULevelInstanceComponent::SetActiveFilter(const FWorldPartitionActorFilter & InFilter)
```

AST · строки 95–105

```
97 Если (IsEditFilter())
99   Записывает в EditFilter значение InFilter
101 Иначе
103   Записывает в Filter значение InFilter
```

<a id="sym-1331548"></a>

## ULevelInstanceComponent::OnFilterChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 107 · function

```
void ULevelInstanceComponent::OnFilterChanged()
```

AST · строки 107–113

```
109 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(GetOwner()))
111   Вызывает LevelInstance->OnFilterChanged()
```

<a id="sym-1331549"></a>

## ULevelInstanceComponent::ShouldShowSpriteComponent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 115 · function

```
bool ULevelInstanceComponent::ShouldShowSpriteComponent() const
```

AST · строки 115–118

```
117 Возвращает GetOwner() && GetOwner()->GetLevel() && (GetOwner()->GetLevel()->IsPersistentLevel() || !GetOwner()->GetLevel()->IsInstancedLevel())
```

<a id="sym-1331550"></a>

## ULevelInstanceComponent::PreEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 120 · function

```
void ULevelInstanceComponent::PreEditUndo()
```

AST · строки 120–123

```
122 Записывает в UndoRedoCachedFilter значение GetFilter()
```

<a id="sym-1331551"></a>

## ULevelInstanceComponent::PostEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 125 · function

```
void ULevelInstanceComponent::PostEditUndo()
```

AST · строки 125–139

```
127 Вызывает Super::PostEditUndo()
129 Вызывает UpdateComponentToWorld()
130 Вызывает UpdateEditorInstanceActor()
132 Если (GetFilter() != UndoRedoCachedFilter)
134   Вызывает OnFilterChanged()
135   Вызывает FWorldPartitionActorFilter::RequestFilterRefresh(false)
136   Вызывает FWorldPartitionActorFilter::GetOnWorldPartitionActorFilterChanged().Broadcast()
138 Записывает в UndoRedoCachedFilter значение FWorldPartitionActorFilter()
```

<a id="sym-1331552"></a>

## ULevelInstanceComponent::PreEditChange

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 141 · function

```
void ULevelInstanceComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 141–149

```
143 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(ULevelInstanceComponent, EditFilter))
145   Записывает в bWasDirtyBeforeEditFilterChange значение GetPackage()->IsDirty()
148 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1331553"></a>

## ULevelInstanceComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 151 · function

```
void ULevelInstanceComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 151–169

```
153 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
155 Вызывает UpdateEditorInstanceActor()
157 Объявляет — const bool FilterProperty = PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULevelInstanceComponent, Filter);
158 Объявляет — const bool EditFilterProperty = PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULevelInstanceComponent, EditFilter);
160 Если (FilterProperty || EditFilterProperty)
162   Вызывает OnFilterChanged()
165 Если (EditFilterProperty && !bWasDirtyBeforeEditFilterChange)
167   Вызывает GetPackage()->SetDirtyFlag(false)
```

<a id="sym-1331554"></a>

## ULevelInstanceComponent::OnUpdateTransform

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 171 · function

```
void ULevelInstanceComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 171–176

```
173 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
175 Вызывает UpdateEditorInstanceActor()
```

<a id="sym-1331555"></a>

## ULevelInstanceComponent::UpdateEditorInstanceActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 178 · function

```
void ULevelInstanceComponent::UpdateEditorInstanceActor()
```

AST · строки 178–207

```
180 Если (!CachedEditorInstanceActorPtr.IsValid())
182   Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(GetOwner()))
184     Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
186       Если (LevelInstanceSubsystem->IsLoaded(LevelInstance))
188         Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstance, [this, LevelInstance](AActor* LevelActor) { if (ALevelInstanceEditorInstanceActor* LevelInstanceEditorInstanceActor = Cast<ALevelInstanceEditorInstanceActor>(LevelActor)) { check(LevelInstanceEditorInstanceActor->GetLevelInstanceID() == LevelInstance->GetLevelInstanceID()); CachedEditorInstanceActorPtr = LevelInstanceEditorInstanceActor; return false; } return true; })
203 Если (ALevelInstanceEditorInstanceActor* EditorInstanceActor = Cast<ALevelInstanceEditorInstanceActor>(CachedEditorInstanceActorPtr.Get()))
205   Вызывает EditorInstanceActor->UpdateWorldTransform(GetComponentTransform())
```

<a id="sym-1331556"></a>

## ULevelInstanceComponent::UpdateEditorInstanceActor::__anonc6ba73940102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 189 · function

```
ULevelInstanceComponent::UpdateEditorInstanceActor::__anonc6ba73940102(AActor* LevelActor)
```

Лямбда AST · строки 189–197

```
188 Захват лямбды — [this, LevelInstance]
190 Если (ALevelInstanceEditorInstanceActor* LevelInstanceEditorInstanceActor = Cast<ALevelInstanceEditorInstanceActor>(LevelActor))
192   Вызывает check(LevelInstanceEditorInstanceActor->GetLevelInstanceID() == LevelInstance->GetLevelInstanceID())
193   Записывает в CachedEditorInstanceActorPtr значение LevelInstanceEditorInstanceActor
194   Возвращает false
196 Возвращает true
```

<a id="sym-1331557"></a>

## ULevelInstanceComponent::OnEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 209 · function

```
void ULevelInstanceComponent::OnEdit()
```

AST · строки 209–215

```
211 Если (SpriteComponent)
213   Вызывает SpriteComponent->SetVisibility(false)
```

<a id="sym-1331558"></a>

## ULevelInstanceComponent::OnEditOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 217 · function

```
void ULevelInstanceComponent::OnEditOverrides()
```

Передаёт управление OnEdit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает OnEdit()
```

<a id="sym-1331559"></a>

## ULevelInstanceComponent::OnCommit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 222 · function

```
void ULevelInstanceComponent::OnCommit()
```

AST · строки 222–228

```
224 Если (SpriteComponent)
226   Вызывает SpriteComponent->SetVisibility(ShouldShowSpriteComponent())
```

<a id="sym-1331560"></a>

## ULevelInstanceComponent::OnCommitOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 230 · function

```
void ULevelInstanceComponent::OnCommitOverrides()
```

Передаёт управление OnCommit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает OnCommit()
```

<a id="sym-1331561"></a>

## ULevelInstanceComponent::UpdateEditFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 235 · function

```
void ULevelInstanceComponent::UpdateEditFilter()
```

Выполняет присваивание EditFilter из Filter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–239

```
238 Записывает в EditFilter значение Filter
```

<a id="sym-1331562"></a>

## ULevelInstanceComponent::ClearCachedFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 241 · function

```
void ULevelInstanceComponent::ClearCachedFilter()
```

Передаёт управление CachedFilteredActorsPerContainer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает CachedFilteredActorsPerContainer.Reset()
```

<a id="sym-1331563"></a>

## ULevelInstanceComponent::IsEditFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 246 · function

```
bool ULevelInstanceComponent::IsEditFilter() const
```

AST · строки 246–254

```
248 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(GetOwner()))
250   Возвращает LevelInstance->IsEditing()
253 Возвращает false
```

<a id="sym-1331564"></a>

## ULevelInstanceComponent::GetFilteredActorsPerContainer

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceComponent.cpp, строка 256 · function

```
const TMap<FActorContainerID,TSet<FGuid>> & ULevelInstanceComponent::GetFilteredActorsPerContainer() const
```

Границы Ctags · строки 256–282

```
258 Объявляет — const FWorldPartitionActorFilter& CurrentFilter = GetFilter();
259 Если (CachedFilter != CurrentFilter)
261   Вызывает CachedFilteredActorsPerContainer.Reset()
264 Если (CachedFilteredActorsPerContainer.IsSet())
266   Возвращает CachedFilteredActorsPerContainer.GetValue()
269 Объявляет — TMap<FActorContainerID, TSet<FGuid>> FilteredActors;
270 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(GetOwner()))
273   Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = GetWorld()->GetSubsystem<UWorldPartitionSubsystem>();
274   Вызывает check(WorldPartitionSubsystem)
276   Записывает в FilteredActors значение WorldPartitionSubsystem->GetFilteredActorsPerContainer(LevelInstance->GetLevelInstanceID().GetContainerID(), LevelInstance->GetWorldAssetPackage(), CurrentFilter, LevelInstance->GetLoadingFilterTypes())
279 Записывает в CachedFilteredActorsPerContainer значение MoveTemp(FilteredActors)
280 Записывает в CachedFilter значение CurrentFilter
281 Возвращает CachedFilteredActorsPerContainer.GetValue()
```

<a id="sym-1331565"></a>

## ALevelInstanceEditorInstanceActor::ALevelInstanceEditorInstanceActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorInstanceActor.cpp, строка 15 · function

```
ALevelInstanceEditorInstanceActor::ALevelInstanceEditorInstanceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–24

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
19 Записывает в RootComponent->Mobility значение EComponentMobility::Static
23 Записывает в RootComponent->bIsNotRenderAttachmentRoot значение true
```

<a id="sym-1331566"></a>

## ALevelInstanceEditorInstanceActor::GetSelectionParent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorInstanceActor.cpp, строка 27 · function

```
AActor * ALevelInstanceEditorInstanceActor::GetSelectionParent() const
```

AST · строки 27–38

```
29 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
31   Если (ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetLevelInstance(LevelInstanceID))
33     Возвращает CastChecked<AActor>(LevelInstance)
37 Возвращает nullptr
```

<a id="sym-1331567"></a>

## ALevelInstanceEditorInstanceActor::Create

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorInstanceActor.cpp, строка 40 · function

```
ALevelInstanceEditorInstanceActor * ALevelInstanceEditorInstanceActor::Create(ILevelInstanceInterface * LevelInstance,ULevel * LoadedLevel)
```

AST · строки 40–65

```
42 Объявляет — FActorSpawnParameters SpawnParams;
43 Записывает в SpawnParams.OverrideLevel значение LoadedLevel
44 Записывает в SpawnParams.bHideFromSceneOutliner значение true
45 Записывает в SpawnParams.bCreateActorPackage значение false
46 Записывает в SpawnParams.ObjectFlags значение RF_Transient
47 Записывает в SpawnParams.bNoFail значение true
49 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
50 Объявляет — ALevelInstanceEditorInstanceActor* InstanceActor = LevelInstanceActor->GetWorld()->SpawnActor<ALevelInstanceEditorInstanceActor>(LevelInstanceActor->GetActorLocation(), LevelInstanceActor->GetActorRotation(), SpawnParams);
51 Вызывает InstanceActor->SetActorScale3D(LevelInstanceActor->GetActorScale3D())
52 Вызывает InstanceActor->SetLevelInstanceID(LevelInstance->GetLevelInstanceID())
54 Перебор — for (AActor* LevelActor : LoadedLevel->Actors)
56   Если (LevelActor && LevelActor->GetAttachParentActor() == nullptr && !LevelActor->IsChildActor() && LevelActor != InstanceActor)
58     Вызывает LevelActor->AttachToActor(InstanceActor, FAttachmentTransformRules::KeepWorldTransform)
62 Вызывает InstanceActor->PushSelectionToProxies()
64 Возвращает InstanceActor
```

<a id="sym-1331568"></a>

## ALevelInstanceEditorInstanceActor::UpdateWorldTransform

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorInstanceActor.cpp, строка 67 · function

```
void ALevelInstanceEditorInstanceActor::UpdateWorldTransform(const FTransform & WorldTransform)
```

AST · строки 67–145

```
69 Вызывает GetRootComponent()->SetWorldTransform(WorldTransform)
71 Объявляет — const ULevel* Level = GetLevel();
73 Объявляет — ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(Level);
74 Вызывает check(LevelStreaming)
76 Объявляет — AWorldSettings* WorldSettings = Level->GetWorldSettings();
77 Вызывает check(WorldSettings)
82 Если (!bCacheBuilt)
84   Записывает в bCacheBuilt значение true
85   Объявляет — const FTransform LTInverse = LevelStreaming->LevelTransform.Inverse();
86   Перебор — for (AActor* Actor : Level->Actors)
88     Если (!Actor || Actor == this)
90       Переходит к следующей итерации — continue;
92     Объявляет — USceneComponent* ActorRoot = Actor->GetRootComponent();
93     Если (!ActorRoot || !ActorRoot->GetAttachParent())
95       Переходит к следующей итерации — continue;
97     Объявляет — TInlineComponentArray<USceneComponent*> Components;
98     Вызывает Actor->GetComponents(Components)
99     Перебор — for (USceneComponent* Comp : Components)
101       Если (!(Comp->IsUsingAbsoluteLocation() || Comp->IsUsingAbsoluteRotation() || Comp->IsUsingAbsoluteScale()))
103         Переходит к следующей итерации — continue;
106       Объявляет — const FTransform LevelSpace( Comp->IsUsingAbsoluteRotation() ? LTInverse.TransformRotation(Comp->GetRelativeRotation().Quaternion()) : FQuat::Identity, Comp->IsUsingAbsoluteLocation() ? LTInverse.TransformPosition(Comp->GetRelativeLocation()) : FVector::ZeroVector, Comp->IsUsingAbsoluteScale() ? LTInverse.GetScale3D() * Comp->GetRelativeScale3D() : FVector::OneVector );
111       Вызывает LevelSpaceTransformCache.Add(Comp, LevelSpace)
116 Записывает в LevelStreaming->LevelTransform значение FTransform(WorldSettings->LevelInstancePivotOffset) * WorldTransform
118 Если (UWorldPartition* WorldPartition = WorldSettings->GetWorldPartition())
120   Вызывает WorldPartition->SetInstanceTransform(LevelStreaming->LevelTransform)
127 Объявляет — const FTransform& LT = LevelStreaming->LevelTransform;
128 Перебор — for (const TPair<TObjectPtr<USceneComponent>, FTransform>& Pair : LevelSpaceTransformCache)
130   Объявляет — const TObjectPtr<USceneComponent>& Comp = Pair.Key;
131   Объявляет — const FTransform& LevelSpace = Pair.Value;
132   Объявляет — const FVector NewLoc = Comp->IsUsingAbsoluteLocation() ? LT.TransformPosition(LevelSpace.GetLocation()) : Comp->GetRelativeLocation();
135   Объявляет — const FQuat NewRot = Comp->IsUsingAbsoluteRotation() ? LT.TransformRotation(LevelSpace.GetRotation()) : Comp->GetRelativeRotation().Quaternion();
138   Вызывает Comp->SetRelativeLocationAndRotation(NewLoc, NewRot)
139   Если (Comp->IsUsingAbsoluteScale())
141     Вызывает Comp->SetRelativeScale3D(LT.GetScale3D() * LevelSpace.GetScale3D())
143   Вызывает Comp->GetOwner()->MarkNeedsRecomputeBoundsOnceForGame()
```

<a id="sym-1331569"></a>

## ULevelStreamingLevelInstanceEditor::ULevelStreamingLevelInstanceEditor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 23 · function

```
ULevelStreamingLevelInstanceEditor::ULevelStreamingLevelInstanceEditor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–34

```
24 Инициализирует — : Super(ObjectInitializer)
26 Ветка препроцессора — #if WITH_EDITOR
27   Вызывает SetShouldBeVisibleInEditor(true)
29   Если (!IsTemplate() && !GetWorld()->IsGameWorld())
31     Вызывает GEngine->OnLevelActorAdded().AddUObject(this, &ULevelStreamingLevelInstanceEditor::OnLevelActorAdded)
```

<a id="sym-1331570"></a>

## ULevelStreamingLevelInstanceEditor::GetFolderRootObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 37 · function

```
TOptional<FFolder::FRootObject> ULevelStreamingLevelInstanceEditor::GetFolderRootObject() const
```

AST · строки 37–55

```
39 Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance())
41   Если (AActor* Actor = CastChecked<AActor>(LevelInstance))
43     Возвращает FFolder::FRootObject(Actor)
47 Если (!LevelInstanceID.IsValid())
51   Возвращает FFolder::GetWorldRootFolder(GetWorld()).GetRootObject()
54 Возвращает TOptional<FFolder::FRootObject>()
```

<a id="sym-1331571"></a>

## ULevelStreamingLevelInstanceEditor::GetLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 57 · function

```
ILevelInstanceInterface * ULevelStreamingLevelInstanceEditor::GetLevelInstance() const
```

AST · строки 57–65

```
59 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
61   Возвращает LevelInstanceSubsystem->GetLevelInstance(LevelInstanceID)
64 Возвращает nullptr
```

<a id="sym-1331572"></a>

## ULevelStreamingLevelInstanceEditor::Load

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 67 · function

```
ULevelStreamingLevelInstanceEditor * ULevelStreamingLevelInstanceEditor::Load(ILevelInstanceInterface * LevelInstance)
```

AST · строки 67–134

```
69 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
70 Объявляет — UWorld* CurrentWorld = LevelInstanceActor->GetWorld();
75 Объявляет — UPackage* LevelPackage = FindObject<UPackage>(nullptr, *LevelInstance->GetWorldAssetPackage());
76 Объявляет — UWorld* LevelWorld = LevelPackage ? UWorld::FindWorldInPackage(LevelPackage) : nullptr;
77 Если (LevelWorld && LevelWorld->bIsWorldInitialized && !LevelWorld->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
79   Вызывает UPackageTools::UnloadPackages({ LevelPackage })
82 Объявляет — ULevelStreamingLevelInstanceEditor* LevelStreaming = nullptr;
85 Объявляет — auto OnLevelStreamingCreated = [LevelInstanceID = LevelInstance->GetLevelInstanceID()](ULevelStreaming* InLevelStreaming) { ULevelStreamingLevelInstanceEditor* LevelInstanceLevelStreaming = Cast<ULevelStreamingLevelInstanceEditor>(InLevelStreaming); check(LevelInstanceLevelStreaming); check(!LevelInstanceLevelStreaming->LevelInstanceID.IsValid()); LevelInstanceLevelStreaming->LevelInstanceID = LevelInstanceID; };
94 Если (LevelInstance->GetWorldAsset().IsNull())
96   Объявляет — EditorLevelUtils::FCreateNewStreamingLevelForWorldParams CreateNewStreamingLevelParams(ULevelStreamingLevelInstanceEditor::StaticClass(), TEXT(""));
97   Записывает в CreateNewStreamingLevelParams.Transform значение LevelInstanceActor->GetTransform()
98   Записывает в CreateNewStreamingLevelParams.LevelStreamingCreatedCallback значение OnLevelStreamingCreated
99   Записывает в CreateNewStreamingLevelParams.bCreateWorldPartition значение CurrentWorld->IsPartitionedWorld()
101   Записывает в LevelStreaming значение LevelInstance->GetLevelInstanceSubsystem()->CreateNewStreamingLevelForWorld(*CurrentWorld, CreateNewStreamingLevelParams)
102   Если (LevelStreaming)
104     Вызывает LevelInstanceActor->Modify()
105     Вызывает LevelInstance->SetWorldAsset(LevelStreaming->GetLoadedLevel()->GetTypedOuter<UWorld>())
108 Иначе
110   Объявляет — EditorLevelUtils::FAddLevelToWorldParams AddLevelToWorldParams(ULevelStreamingLevelInstanceEditor::StaticClass(), *LevelInstance->GetWorldAssetPackage());
111   Записывает в AddLevelToWorldParams.Transform значение LevelInstanceActor->GetTransform()
112   Записывает в AddLevelToWorldParams.LevelStreamingCreatedCallback значение OnLevelStreamingCreated
114   Записывает в LevelStreaming значение Cast<ULevelStreamingLevelInstanceEditor>(EditorLevelUtils::AddLevelToWorld(CurrentWorld, AddLevelToWorldParams))
117 Если (LevelStreaming)
119   Вызывает check(LevelStreaming)
120   Вызывает check(LevelStreaming->LevelInstanceID == LevelInstance->GetLevelInstanceID())
122   Вызывает GEngine->BlockTillLevelStreamingCompleted(LevelInstanceActor->GetWorld())
124   Если (ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel())
127     Вызывает FLevelInstanceEditorPivotHelper::Create(LevelInstance, LevelStreaming)
130   Возвращает LevelStreaming
133 Возвращает nullptr
```

<a id="sym-1331573"></a>

## ULevelStreamingLevelInstanceEditor::Load::__anonae0b9c6a0102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 86 · function

```
ULevelStreamingLevelInstanceEditor::Load::__anonae0b9c6a0102(ULevelStreaming* InLevelStreaming)
```

Лямбда AST · строки 86–91

```
85 Захват лямбды — [LevelInstanceID = LevelInstance->GetLevelInstanceID()]
87 Объявляет — ULevelStreamingLevelInstanceEditor* LevelInstanceLevelStreaming = Cast<ULevelStreamingLevelInstanceEditor>(InLevelStreaming);
88 Вызывает check(LevelInstanceLevelStreaming)
89 Вызывает check(!LevelInstanceLevelStreaming->LevelInstanceID.IsValid())
90 Записывает в LevelInstanceLevelStreaming->LevelInstanceID значение LevelInstanceID
```

<a id="sym-1331574"></a>

## ULevelStreamingLevelInstanceEditor::Unload

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 136 · function

```
void ULevelStreamingLevelInstanceEditor::Unload(ULevelStreamingLevelInstanceEditor * LevelStreaming)
```

AST · строки 136–151

```
138 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelStreaming->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
140   Если (ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel())
142     Вызывает LoadedLevel->OnLoadedActorAddedToLevelPreEvent.RemoveAll(LevelStreaming)
145     Если (!LevelStreaming->GetWorld()->IsBeingCleanedUp())
147       Вызывает LevelInstanceSubsystem->RemoveLevelsFromWorld({ LoadedLevel })
```

<a id="sym-1331575"></a>

## ULevelStreamingLevelInstanceEditor::OnLoadedActorsAddedToLevelPreEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 153 · function

```
void ULevelStreamingLevelInstanceEditor::OnLoadedActorsAddedToLevelPreEvent(const TArray<AActor * > & InActors)
```

AST · строки 153–159

```
155 Перебор — for (AActor* Actor : InActors)
157   Вызывает OnLevelActorAdded(Actor)
```

<a id="sym-1331576"></a>

## ULevelStreamingLevelInstanceEditor::OnLevelActorAdded

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 161 · function

```
void ULevelStreamingLevelInstanceEditor::OnLevelActorAdded(AActor * InActor)
```

AST · строки 161–168

```
163 Если (InActor && InActor->GetLevel() == LoadedLevel)
165   Объявляет — FSetActorIsInLevelInstance SetIsInLevelInstance(InActor, ELevelInstanceType::LevelInstanceEdit);
166   Вызывает InActor->PushLevelInstanceEditingStateToProxies(true)
```

<a id="sym-1331577"></a>

## ULevelStreamingLevelInstanceEditor::OnPreInitializeContainerInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 170 · function

```
void ULevelStreamingLevelInstanceEditor::OnPreInitializeContainerInstance(UActorDescContainerInstance::FInitializeParams & InInitParams,UActorDescContainerInstance * InContainerInstance)
```

AST · строки 170–184

```
172 Если (AActor* LevelInstanceActor = Cast<AActor>(GetLevelInstance()))
174   Объявляет — UWorldPartition* OwningWorldPartition = LevelInstanceActor->GetLevel()->GetWorldPartition();
176   Вызывает InInitParams.SetParent(OwningWorldPartition ? OwningWorldPartition->GetActorDescContainerInstance() : nullptr, LevelInstanceActor->GetActorGuid())
178 Иначе
181   Вызывает check(ParentContainerInstance && ParentContainerGuid.IsValid())
182   Вызывает InInitParams.SetParent(ParentContainerInstance, ParentContainerGuid)
```

<a id="sym-1331578"></a>

## ULevelStreamingLevelInstanceEditor::OnLevelLoadedChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 186 · function

```
void ULevelStreamingLevelInstanceEditor::OnLevelLoadedChanged(ULevel * InLevel)
```

AST · строки 186–221

```
188 Вызывает Super::OnLevelLoadedChanged(InLevel)
190 Если (ULevel* NewLoadedLevel = GetLoadedLevel())
192   Вызывает check(InLevel == NewLoadedLevel)
194   Вызывает OnLoadedActorsAddedToLevelPreEvent(NewLoadedLevel->Actors)
195   Вызывает NewLoadedLevel->OnLoadedActorAddedToLevelPreEvent.AddUObject(this, &ULevelStreamingLevelInstanceEditor::OnLoadedActorsAddedToLevelPreEvent)
198   Записывает в NewLoadedLevel->bPromptWhenAddingToLevelBeforeCheckout значение false
199   Записывает в NewLoadedLevel->bPromptWhenAddingToLevelOutsideBounds значение false
201   Вызывает NewLoadedLevel->SetEditorPathOwner(Cast<AActor>(GetLevelInstance()))
203   Вызывает check(!NewLoadedLevel->bAlreadyMovedActors)
204   Если (AWorldSettings* WorldSettings = NewLoadedLevel->GetWorldSettings())
206     Записывает в LevelTransform значение FTransform(WorldSettings->LevelInstancePivotOffset) * LevelTransform
209   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
211     Если (UWorldPartition* OuterWorldPartition = NewLoadedLevel->GetWorldPartition())
213       Вызывает check(!OuterWorldPartition->IsInitialized())
214       Вызывает OuterWorldPartition->OnActorDescContainerInstancePreInitialize.BindUObject(this, &ULevelStreamingLevelInstanceEditor::OnPreInitializeContainerInstance)
215       Записывает в OuterWorldPartition->bOverrideEnableStreamingInEditor значение false
218     Вызывает LevelInstanceSubsystem->RegisterLoadedLevelStreamingLevelInstanceEditor(this)
```

<a id="sym-1331579"></a>

## ULevelStreamingLevelInstanceEditor::GetBounds

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorLevelStreaming.cpp, строка 223 · function

```
FBox ULevelStreamingLevelInstanceEditor::GetBounds() const
```

AST · строки 223–227

```
225 Вызывает check(GetLoadedLevel())
226 Возвращает ALevelBounds::CalculateLevelBounds(GetLoadedLevel())
```

<a id="sym-1331580"></a>

## ULevelInstanceEditorObject::ULevelInstanceEditorObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 18 · function

```
ULevelInstanceEditorObject::ULevelInstanceEditorObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–27

```
19 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bCommittedChanges(false) , bCreatingChildLevelInstance(false) , EditWorld(nullptr)
25 Пустое тело функции.
```

<a id="sym-1331581"></a>

## ULevelInstanceEditorObject::CanDiscard

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 31 · function

```
bool ULevelInstanceEditorObject::CanDiscard(FText * OutReason) const
```

AST · строки 31–44

```
33 Если (bMovedActors)
35   Если (OutReason)
37     Записывает в *OutReason значение LOCTEXT("CantDiscardMovedActors", "Can't discard edit because some actors were moved from/to level while editing.")
40   Возвращает false
43 Возвращает true
```

<a id="sym-1331582"></a>

## ULevelInstanceEditorObject::EnterEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 46 · function

```
void ULevelInstanceEditorObject::EnterEdit(UWorld * InEditWorld)
```

AST · строки 46–56

```
48 Вызывает check(!bMovedActors)
49 Вызывает check(!bCommittedChanges)
50 Вызывает check(!EditWorld)
52 Записывает в EditWorld значение InEditWorld
53 Вызывает EditorLevelUtils::OnMoveActorsToLevelEvent.AddUObject(this, &ULevelInstanceEditorObject::OnMoveActorsToLevel)
54 Вызывает FCoreUObjectDelegates::OnObjectPreSave.AddUObject(this, &ULevelInstanceEditorObject::OnObjectPreSave)
55 Вызывает FEditorDelegates::OnPackageDeleted.AddUObject(this, &ULevelInstanceEditorObject::OnPackageDeleted)
```

<a id="sym-1331583"></a>

## ULevelInstanceEditorObject::ExitEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 58 · function

```
void ULevelInstanceEditorObject::ExitEdit()
```

AST · строки 58–67

```
60 Вызывает EditorLevelUtils::OnMoveActorsToLevelEvent.RemoveAll(this)
61 Вызывает FCoreUObjectDelegates::OnObjectPreSave.RemoveAll(this)
62 Вызывает FEditorDelegates::OnPackageDeleted.RemoveAll(this)
64 Записывает в EditWorld значение nullptr
65 Записывает в bMovedActors значение false
66 Вызывает OtherPackagesToSave.Empty()
```

<a id="sym-1331584"></a>

## ULevelInstanceEditorObject::OnPackageChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 69 · function

```
void ULevelInstanceEditorObject::OnPackageChanged(UPackage * Package)
```

AST · строки 69–90

```
71 Если (bCommittedChanges)
73   Завершает вызов без значения
76 Вызывает check(EditWorld)
77 Если (EditWorld->GetPackage() == Package)
79   Записывает в bCommittedChanges значение true
81 Иначе
83   Объявляет — TSet<UPackage*> Packages;
84   Вызывает Packages.Append(EditWorld->GetPackage()->GetExternalPackages())
85   Если (Packages.Contains(Package))
87     Записывает в bCommittedChanges значение true
```

<a id="sym-1331585"></a>

## ULevelInstanceEditorObject::OnObjectPreSave

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 92 · function

```
void ULevelInstanceEditorObject::OnObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 92–98

```
94 Если (!SaveContext.IsProceduralSave() && !SaveContext.IsFromAutoSave())
96   Вызывает OnPackageChanged(Object->GetPackage())
```

<a id="sym-1331586"></a>

## ULevelInstanceEditorObject::OnPackageDeleted

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 100 · function

```
void ULevelInstanceEditorObject::OnPackageDeleted(UPackage * Package)
```

Передаёт управление OnPackageChanged с аргументами Package. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает OnPackageChanged(Package)
```

<a id="sym-1331587"></a>

## ULevelInstanceEditorObject::OnMoveActorsToLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 105 · function

```
void ULevelInstanceEditorObject::OnMoveActorsToLevel(const TArray<AActor * > & ActorsToMove,const ULevel * DestLevel)
```

AST · строки 105–156

```
108 Если (bCreatingChildLevelInstance)
110   Завершает вызов без значения
113 Объявляет — auto DoesMoveInvolveEditingLevelInstance = [this](const ULevel* Level) { if (ULevelStreamingLevelInstanceEditor* LevelStreaming = Cast<ULevelStreamingLevelInstanceEditor>(FLevelUtils::FindStreamingLevel(Level))) { return true; } return false; };
123 Объявляет — bool bNewlyMovedActors = false;
125 Если (DoesMoveInvolveEditingLevelInstance(DestLevel))
127   Записывает в bNewlyMovedActors значение true
130 Если (!bNewlyMovedActors)
132   Перебор — for (const AActor* ActorToMove : ActorsToMove)
134     Записывает в bNewlyMovedActors значение DoesMoveInvolveEditingLevelInstance(ActorToMove->GetLevel())
135     Если (bNewlyMovedActors)
137       Выходит из ближайшего цикла или switch — break;
142 Если (bNewlyMovedActors)
144   Вызывает Modify()
145   Записывает в bMovedActors значение true
147   Перебор — for (AActor* ActorToMove : ActorsToMove)
149     Объявляет — UPackage* PackageToSave = ActorToMove->GetPackage();
150     Если (!FPackageName::IsTempPackage(PackageToSave->GetName()))
152       Вызывает OtherPackagesToSave.AddUnique(ActorToMove->GetPackage())
```

<a id="sym-1331588"></a>

## ULevelInstanceEditorObject::OnMoveActorsToLevel::__anon3eba40df0102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.cpp, строка 114 · function

```
ULevelInstanceEditorObject::OnMoveActorsToLevel::__anon3eba40df0102(const ULevel* Level)
```

Лямбда AST · строки 114–121

```
113 Захват лямбды — [this]
115 Если (ULevelStreamingLevelInstanceEditor* LevelStreaming = Cast<ULevelStreamingLevelInstanceEditor>(FLevelUtils::FindStreamingLevel(Level)))
117   Возвращает true
120 Возвращает false
```

<a id="sym-1331589"></a>

## ULevelInstanceEditorObject::CanDiscard

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.h, строка 38 · prototype

```
bool ULevelInstanceEditorObject::CanDiscard(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331581)

<a id="sym-1331590"></a>

## ULevelInstanceEditorObject::EnterEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.h, строка 40 · prototype

```
void ULevelInstanceEditorObject::EnterEdit(UWorld * InEditWorld)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331582)

<a id="sym-1331591"></a>

## ULevelInstanceEditorObject::ExitEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.h, строка 41 · prototype

```
void ULevelInstanceEditorObject::ExitEdit()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331583)

<a id="sym-1331592"></a>

## ULevelInstanceEditorObject::OnPackageChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.h, строка 44 · prototype

```
void ULevelInstanceEditorObject::OnPackageChanged(UPackage * Package)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331584)

<a id="sym-1331593"></a>

## ULevelInstanceEditorObject::OnObjectPreSave

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.h, строка 45 · prototype

```
void ULevelInstanceEditorObject::OnObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331585)

<a id="sym-1331594"></a>

## ULevelInstanceEditorObject::OnPackageDeleted

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.h, строка 46 · prototype

```
void ULevelInstanceEditorObject::OnPackageDeleted(UPackage * Package)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331586)

<a id="sym-1331595"></a>

## ULevelInstanceEditorObject::OnMoveActorsToLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorObject.h, строка 47 · prototype

```
void ULevelInstanceEditorObject::OnMoveActorsToLevel(const TArray<AActor * > & ActorsToMove,const ULevel * DestLevel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331587)

<a id="sym-1331596"></a>

## ULevelInstanceEditorPivotInterface::ULevelInstanceEditorPivotInterface

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivot.cpp, строка 20 · function

```
ULevelInstanceEditorPivotInterface::ULevelInstanceEditorPivotInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–22

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-1331597"></a>

## ILevelInstanceEditorPivotInterface::UpdateOffset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivot.cpp, строка 26 · function

```
void ILevelInstanceEditorPivotInterface::UpdateOffset()
```

AST · строки 26–46

```
28 Если (FLevelUtils::IsApplyingLevelTransform())
30   Завершает вызов без значения
33 Объявляет — AActor* Actor = CastChecked<AActor>(this);
35 Объявляет — FVector LocalToPivot = Actor->GetActorTransform().GetRelativeTransform(InitState.ActorTransform).GetTranslation();
38 Объявляет — FVector NewPivotOffset = InitState.LevelOffset - LocalToPivot;
40 Объявляет — AWorldSettings* WorldSettings = Actor->GetLevel()->GetWorldSettings();
41 Если (!NewPivotOffset.Equals(WorldSettings->LevelInstancePivotOffset))
43   Вызывает WorldSettings->Modify()
44   Записывает в WorldSettings->LevelInstancePivotOffset значение NewPivotOffset
```

<a id="sym-1331598"></a>

## FLevelInstanceEditorPivotHelper::Create

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivot.cpp, строка 48 · function

```
ILevelInstanceEditorPivotInterface * FLevelInstanceEditorPivotHelper::Create(ILevelInstanceInterface * LevelInstance,ULevelStreaming * LevelStreaming)
```

AST · строки 48–75

```
50 Объявляет — TSubclassOf<AActor> EditorPivotClass = LevelInstance->GetEditorPivotClass();
51 Если (!EditorPivotClass || !EditorPivotClass->ImplementsInterface(ULevelInstanceEditorPivotInterface::StaticClass()))
53   Возвращает nullptr
56 Объявляет — FActorSpawnParameters SpawnParams;
57 Записывает в SpawnParams.OverrideLevel значение LevelStreaming->GetLoadedLevel()
58 Записывает в SpawnParams.bCreateActorPackage значение false
59 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
60 Записывает в SpawnParams.bNoFail значение true
63 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
64 Объявляет — AActor* PivotActor = LevelInstanceActor->GetWorld()->SpawnActor<AActor>(EditorPivotClass, LevelInstanceActor->GetActorLocation(), LevelInstanceActor->GetActorRotation(), SpawnParams);
65 Объявляет — ILevelInstanceEditorPivotInterface* PivotInterface = CastChecked<ILevelInstanceEditorPivotInterface>(PivotActor);
67 Объявляет — AWorldSettings* WorldSettings = LevelStreaming->GetLoadedLevel()->GetWorldSettings();
69 Вызывает PivotInterface->SetInitState(ILevelInstanceEditorPivotInterface::FInitState { LevelInstance->GetLevelInstanceID(), PivotActor->GetActorTransform(), WorldSettings->LevelInstancePivotOffset })
72 Вызывает PivotActor->SetActorLabel(TEXT("Pivot"))
74 Возвращает PivotInterface
```

<a id="sym-1331599"></a>

## FLevelInstanceEditorPivotHelper::ShowPivotLocation

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivot.cpp, строка 77 · function

```
void FLevelInstanceEditorPivotHelper::ShowPivotLocation(const FVector & PivotLocation)
```

AST · строки 77–86

```
79 Если (GEditor)
82   Вызывает GEditor->SetPivot(PivotLocation, false, true)
83   Вызывает GUnrealEd->SetPivotMovedIndependently(true)
84   Вызывает GEditor->RedrawLevelEditingViewports(false)
```

<a id="sym-1331600"></a>

## FLevelInstanceEditorPivotHelper::SetPivot

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivot.cpp, строка 88 · function

```
void FLevelInstanceEditorPivotHelper::SetPivot(ILevelInstanceEditorPivotInterface * PivotInterface,ELevelInstancePivotType PivotType,AActor * PivotToActor)
```

AST · строки 88–99

```
90 Объявляет — FVector Location = GetPivot(PivotInterface, PivotType, PivotToActor);
91 Объявляет — AActor* PivotActor = CastChecked<AActor>(PivotInterface);
93 Вызывает PivotActor->Modify()
94 Вызывает PivotActor->SetActorLocation(Location)
96 Вызывает PivotInterface->UpdateOffset()
98 Вызывает ShowPivotLocation(Location)
```

<a id="sym-1331601"></a>

## FLevelInstanceEditorPivotHelper::GetPivot

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivot.cpp, строка 101 · function

```
FVector FLevelInstanceEditorPivotHelper::GetPivot(ILevelInstanceEditorPivotInterface * PivotInterface,ELevelInstancePivotType PivotType,AActor * PivotToActor)
```

AST · строки 101–128

```
103 Вызывает check(PivotType != ELevelInstancePivotType::Actor || PivotToActor != nullptr)
104 Объявляет — AActor* PivotActor = CastChecked<AActor>(PivotInterface);
106 Если (PivotType == ELevelInstancePivotType::Actor)
108   Возвращает PivotToActor->GetActorLocation()
110 Иначе
110   Если (PivotType == ELevelInstancePivotType::Center || PivotType == ELevelInstancePivotType::CenterMinZ)
112     Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(PivotActor->GetWorld());
113     Объявляет — ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetLevelInstance(PivotInterface->GetLevelInstanceID());
114     Объявляет — FBox OutBounds;
115     Вызывает LevelInstanceSubsystem->GetLevelInstanceBounds(LevelInstance, OutBounds)
116     Объявляет — FVector Location = OutBounds.GetCenter();
117     Если (PivotType == ELevelInstancePivotType::CenterMinZ)
119       Записывает в Location.Z значение OutBounds.Min.Z
121     Возвращает Location
123   Иначе
125     Вызывает check(PivotType == ELevelInstancePivotType::WorldOrigin)
126     Возвращает FVector::ZeroVector
```

<a id="sym-1331602"></a>

## ALevelInstancePivot::ALevelInstancePivot

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivotActor.cpp, строка 7 · function

```
ALevelInstancePivot::ALevelInstancePivot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–15

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
11 Записывает в RootComponent->Mobility значение EComponentMobility::Static
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в bActorLabelEditable значение false
```

<a id="sym-1331603"></a>

## ALevelInstancePivot::PostEditMove

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivotActor.cpp, строка 19 · function

```
void ALevelInstancePivot::PostEditMove(bool bFinished)
```

AST · строки 19–27

```
21 Вызывает Super::PostEditMove(bFinished)
23 Если (bFinished)
25   Вызывает UpdateOffset()
```

<a id="sym-1331604"></a>

## ALevelInstancePivot::PostEditChangeProperty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivotActor.cpp, строка 29 · function

```
void ALevelInstancePivot::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 29–34

```
31 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
33 Вызывает UpdateOffset()
```

<a id="sym-1331605"></a>

## ALevelInstancePivot::PostEditUndo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPivotActor.cpp, строка 36 · function

```
void ALevelInstancePivot::PostEditUndo()
```

AST · строки 36–41

```
38 Вызывает Super::PostEditUndo()
40 Вызывает UpdateOffset()
```

<a id="sym-1331606"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::ULevelStreamingLevelInstanceEditorPropertyOverride

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 35 · function

```
ULevelStreamingLevelInstanceEditorPropertyOverride::ULevelStreamingLevelInstanceEditorPropertyOverride(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–41

```
36 Инициализирует — : Super(ObjectInitializer)
38 Ветка препроцессора — #if WITH_EDITOR
39   Вызывает SetShouldBeVisibleInEditor(true)
```

<a id="sym-1331607"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 45 · function

```
ILevelInstanceInterface * ULevelStreamingLevelInstanceEditorPropertyOverride::GetLevelInstance() const
```

AST · строки 45–53

```
47 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
49   Возвращает LevelInstanceSubsystem->GetLevelInstance(LevelInstanceID)
52 Возвращает nullptr
```

<a id="sym-1331608"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeForObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 55 · function

```
UObject * ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeForObject(const UObject * InObject) const
```

Возвращает результат EditorModule->GetArchetype с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает EditorModule->GetArchetype(InObject)
```

<a id="sym-1331609"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 60 · function

```
ULevel * ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeLevel() const
```

AST · строки 60–64

```
62 Вызывает check(ArchetypeWorld)
63 Возвращает ArchetypeWorld->PersistentLevel
```

<a id="sym-1331610"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetFolderRootObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 66 · function

```
TOptional<FFolder::FRootObject> ULevelStreamingLevelInstanceEditorPropertyOverride::GetFolderRootObject() const
```

AST · строки 66–78

```
68 Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance())
70   Если (AActor* Actor = CastChecked<AActor>(LevelInstance))
72     Возвращает FFolder::FRootObject(Actor)
77 Возвращает FFolder::GetWorldRootFolder(GetWorld()).GetRootObject()
```

<a id="sym-1331611"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnActorReplacedEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 80 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnActorReplacedEvent(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 80–99

```
82 Если (AActor* Actor = InActorDescInstance->GetActor())
85   Если (Actor->GetTypedOuter<UWorld>() == ArchetypeWorld)
87     Если (AActor* FoundActor = FindObject<AActor>(GetLoadedLevel(), *Actor->GetName()))
89       Вызывает ApplyPropertyOverrides({ FoundActor }, true, EApplyPropertyOverrideType::PreAndPostConstruction, EApplyActorType::Archetype)
93   Иначе
95     Вызывает ApplyPropertyOverrides({ Actor }, true, EApplyPropertyOverrideType::PreAndPostConstruction, EApplyActorType::Actor)
```

<a id="sym-1331612"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 101 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyPropertyOverrides(const TArray<AActor * > & InActors,bool bInAlreadyAppliedTransformOnActors,EApplyPropertyOverrideType ApplyPropertyOverrideType,EApplyActorType ApplyActorType)
```

AST · строки 101–223

```
103 Объявляет — ILevelInstanceInterface* LevelInstance = GetLevelInstance();
104 Вызывает check(LevelInstance)
106 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem();
107 Вызывает check(LevelInstanceSubsystem)
109 Объявляет — const FActorContainerID ContextContainerID = LevelInstanceSubsystem->GetLevelInstancePropertyOverridesContext(LevelInstance);
111 Объявляет — const ILevelInstanceInterface* EditOwner = LevelInstanceSubsystem->GetLevelInstancePropertyOverridesEditOwner(LevelInstance);
112 Объявляет — const FActorContainerID ArchetypeContextContainerID = EditOwner->GetLevelInstanceID().GetContainerID();
114 Объявляет — const FTransform InverseTransform = LevelTransform.Inverse();
116 Перебор — for (AActor* Actor : InActors)
118   Если (IsValid(Actor))
120     Если (ApplyActorType == EApplyActorType::Archetype || ApplyActorType == EApplyActorType::ActorAndArchetype)
123       Объявляет — TArray<FLevelInstanceActorPropertyOverride> LevelInstanceArchetypePropertyOverrides;
124       Если (LevelInstanceSubsystem->GetLevelInstancePropertyOverridesForActor(Actor, ArchetypeContextContainerID, LevelInstanceArchetypePropertyOverrides))
126         Объявляет — AActor* ArchetypeActor = CastChecked<AActor>(GetArchetypeForObject(Actor));
129         Если (ArchetypeActor->GetRootComponent())
131           Вызывает ApplyTransform(ArchetypeActor, InverseTransform, false)
135         Объявляет — bool bAppliedProperties = false;
136         Если (ApplyPropertyOverrideType == EApplyPropertyOverrideType::PreConstructionScript || ApplyPropertyOverrideType == EApplyPropertyOverrideType::PreAndPostConstruction)
138           Перебор — for (const FLevelInstanceActorPropertyOverride& LevelInstanceActorPropertyOverride : LevelInstanceArchetypePropertyOverrides)
140             Обновляет bAppliedProperties операцией |= с ULevelInstancePropertyOverrideAsset::ApplyPropertyOverrides(LevelInstanceActorPropertyOverride.ActorPropertyOverride, ArchetypeActor, false)
145         Если (bAppliedProperties)
147           Вызывает ArchetypeActor->RerunConstructionScripts()
151         Если (ApplyPropertyOverrideType == EApplyPropertyOverrideType::PostConstructionScript || ApplyPropertyOverrideType == EApplyPropertyOverrideType::PreAndPostConstruction)
153           Перебор — for (const FLevelInstanceActorPropertyOverride& LevelInstanceActorPropertyOverride : LevelInstanceArchetypePropertyOverrides)
155             Вызывает ULevelInstancePropertyOverrideAsset::ApplyPropertyOverrides(LevelInstanceActorPropertyOverride.ActorPropertyOverride, ArchetypeActor, true)
160         Если (ArchetypeActor->GetRootComponent())
162           Вызывает ApplyTransform(ArchetypeActor, LevelTransform, true)
166         Объявляет — FAddActorLevelInstanceFlags AddFlags(ArchetypeActor, ELevelInstanceFlags::HasPropertyOverrides);
170     Если (ApplyActorType == EApplyActorType::Actor || ApplyActorType == EApplyActorType::ActorAndArchetype)
173       Объявляет — TArray<FLevelInstanceActorPropertyOverride> LevelInstanceActorPropertyOverrides;
174       Если (LevelInstanceSubsystem->GetLevelInstancePropertyOverridesForActor(Actor, ContextContainerID, LevelInstanceActorPropertyOverrides))
177         Если (bInAlreadyAppliedTransformOnActors && Actor->GetRootComponent())
179           Вызывает ApplyTransform(Actor, InverseTransform, false)
182         Объявляет — bool bAppliedProperties = false;
183         Если (ApplyPropertyOverrideType == EApplyPropertyOverrideType::PreConstructionScript || ApplyPropertyOverrideType == EApplyPropertyOverrideType::PreAndPostConstruction)
185           Перебор — for (const FLevelInstanceActorPropertyOverride& LevelInstanceActorPropertyOverride : LevelInstanceActorPropertyOverrides)
187             Обновляет bAppliedProperties операцией |= с ULevelInstancePropertyOverrideAsset::ApplyPropertyOverrides(LevelInstanceActorPropertyOverride.ActorPropertyOverride, Actor, false)
192         Если (bAppliedProperties && ApplyPropertyOverrideType == EApplyPropertyOverrideType::PreAndPostConstruction)
194           Вызывает Actor->RerunConstructionScripts()
197         Если (ApplyPropertyOverrideType == EApplyPropertyOverrideType::PostConstructionScript || ApplyPropertyOverrideType == EApplyPropertyOverrideType::PreAndPostConstruction)
199           Перебор — for (const FLevelInstanceActorPropertyOverride& LevelInstanceActorPropertyOverride : LevelInstanceActorPropertyOverrides)
201             Вызывает ULevelInstancePropertyOverrideAsset::ApplyPropertyOverrides(LevelInstanceActorPropertyOverride.ActorPropertyOverride, Actor, true)
205         Если (bInAlreadyAppliedTransformOnActors && Actor->GetRootComponent())
207           Вызывает ApplyTransform(Actor, LevelTransform, true)
208           Вызывает Actor->GetRootComponent()->UpdateComponentToWorld()
209           Вызывает Actor->MarkComponentsRenderStateDirty()
213         Объявляет — ELevelInstanceFlags FlagsToAdd = ELevelInstanceFlags::HasPropertyOverrides;
214         Если (LevelInstanceSubsystem->HasEditableLevelInstancePropertyOverrides(LevelInstanceActorPropertyOverrides))
216           Вызывает EnumAddFlags(FlagsToAdd, ELevelInstanceFlags::HasEditablePropertyOverrides)
218         Объявляет — FAddActorLevelInstanceFlags AddFlags(Actor, FlagsToAdd);
```

<a id="sym-1331613"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPreEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 225 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPreEvent(const TArray<AActor * > & InActors)
```

AST · строки 225–230

```
228 Объявляет — const bool bAlreadyAppliedTransformOnActors = false;
229 Вызывает ApplyPropertyOverrides(InActors, bAlreadyAppliedTransformOnActors, EApplyPropertyOverrideType::PreConstructionScript)
```

<a id="sym-1331614"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPostEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 232 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPostEvent(const TArray<AActor * > & InActors)
```

AST · строки 232–237

```
235 Объявляет — const bool bAlreadyAppliedTransformOnActors = true;
236 Вызывает ApplyPropertyOverrides(InActors, bAlreadyAppliedTransformOnActors, EApplyPropertyOverrideType::PostConstructionScript)
```

<a id="sym-1331615"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnObjectPropertyChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 239 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

AST · строки 239–263

```
241 Если (Event.ChangeType != EPropertyChangeType::Interactive)
243   Объявляет — AActor* Actor = Object->IsA<AActor>() ? Cast<AActor>(Object) : Object->GetTypedOuter<AActor>();
244   Если (Actor && Actor->GetLevel() == GetLoadedLevel())
246     Объявляет — FActorPropertyOverride ActorOverride;
247     Если (!ULevelInstancePropertyOverrideAsset::SerializeActorPropertyOverrides(this, Actor, /*bForReset=*/true, ActorOverride))
249       Объявляет — ELevelInstanceFlags FlagsToRemove = ELevelInstanceFlags::HasEditablePropertyOverrides;
250       Если (AActor* ArchetypeActor = Cast<AActor>(GetArchetypeForObject(Actor)); ArchetypeActor && !ArchetypeActor->HasLevelInstancePropertyOverrides())
252         Вызывает EnumAddFlags(FlagsToRemove, ELevelInstanceFlags::HasPropertyOverrides)
254       Объявляет — FRemoveActorLevelInstanceFlags RemoveFlags(Actor, FlagsToRemove);
256     Иначе
258       Объявляет — ELevelInstanceFlags FlagsToAdd = ELevelInstanceFlags::HasPropertyOverrides | ELevelInstanceFlags::HasEditablePropertyOverrides;
259       Объявляет — FAddActorLevelInstanceFlags AddFlags(Actor, FlagsToAdd);
```

<a id="sym-1331616"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnPreInitializeContainerInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 265 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnPreInitializeContainerInstance(UActorDescContainerInstance::FInitializeParams & InInitParams,UActorDescContainerInstance * InContainerInstance)
```

AST · строки 265–284

```
268 Объявляет — ULevelInstanceContainerInstance* LevelInstanceContainerInstance = CastChecked<ULevelInstanceContainerInstance>(InContainerInstance);
269 Объявляет — AActor* LevelInstanceActor = Cast<AActor>(GetLevelInstance());
272 Объявляет — UWorldPartition* OwningWorldPartition = LevelInstanceActor->GetLevel()->GetWorldPartition();
273 Вызывает check(OwningWorldPartition)
276 Вызывает InInitParams.SetParent(OwningWorldPartition->GetActorDescContainerInstance(), LevelInstanceActor->GetActorGuid())
279 Если (FWorldPartitionActorDescInstance* ActorDescInstance = OwningWorldPartition->GetActorDescInstance(LevelInstanceActor->GetActorGuid()); ActorDescInstance && ActorDescInstance->IsChildContainerInstance())
282   Вызывает LevelInstanceContainerInstance->SetOverrideContainerAndAsset(ActorDescInstance->GetActorDesc()->GetChildContainer(), GetLevelInstance()->GetPropertyOverrideAsset())
```

<a id="sym-1331617"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::Load

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 286 · function

```
ULevelStreamingLevelInstanceEditorPropertyOverride * ULevelStreamingLevelInstanceEditorPropertyOverride::Load(ILevelInstanceInterface * LevelInstance)
```

AST · строки 286–318

```
288 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
290 Объявляет — bool bOutSuccess = false;
292 Объявляет — const FString LongPackageName = LevelInstance->GetWorldAsset().GetLongPackageName();
293 Объявляет — const FString ShortPackageName = FPackageName::GetShortName(LongPackageName);
296 Объявляет — const FString Suffix = FString::Printf(TEXT("%s_PropertyOverride_%016llx"), *ShortPackageName, LevelInstance->GetLevelInstanceID().GetHash());
298 Объявляет — UWorld* LoadedArchetypeWorld = LoadArchetypeWorld(LongPackageName, Suffix);
299 Вызывает check(LoadedArchetypeWorld)
301 Объявляет — FLoadLevelInstanceParams Params(LevelInstanceActor->GetWorld(), LevelInstance->GetWorldAssetPackage(), LevelInstanceActor->GetActorTransform());
302 Записывает в Params.OptionalLevelStreamingClass значение ULevelStreamingLevelInstanceEditorPropertyOverride::StaticClass()
303 Записывает в Params.OptionalLevelNameOverride значение &Suffix
304 Записывает в Params.bLoadAsTempPackage значение true
305 Записывает в Params.EditorPathOwner значение LevelInstanceActor
306 Записывает в Params.LevelStreamingCreatedCallback значение [LevelInstanceID = LevelInstance->GetLevelInstanceID(), LoadedArchetypeWorld](ULevelStreaming* NewLevelStreaming) { ULevelStreamingLevelInstanceEditorPropertyOverride* NewPropertyOverride = CastChecked<ULevelStreamingLevelInstanceEditorPropertyOverride>(NewLevelStreaming); NewPropertyOverride->ArchetypeWorld = LoadedArchetypeWorld; NewPropertyOverride->LevelInstanceID = LevelInstanceID; }
313 Объявляет — ULevelStreamingLevelInstanceEditorPropertyOverride* LevelStreaming = Cast<ULevelStreamingLevelInstanceEditorPropertyOverride>(ULevelStreamingDynamic::LoadLevelInstance(Params, bOutSuccess));
314 Вызывает check(bOutSuccess)
315 Вызывает GEngine->BlockTillLevelStreamingCompleted(LevelInstanceActor->GetWorld())
316 Вызывает check(LevelStreaming->GetLoadedLevel() && LevelStreaming->GetLevelStreamingState() == ELevelStreamingState::LoadedVisible)
317 Возвращает LevelStreaming
```

<a id="sym-1331618"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::Load::__anonffeeda4f0102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 307 · function

```
ULevelStreamingLevelInstanceEditorPropertyOverride::Load::__anonffeeda4f0102(ULevelStreaming* NewLevelStreaming)
```

Лямбда AST · строки 307–311

```
306 Захват лямбды — [LevelInstanceID = LevelInstance->GetLevelInstanceID(), LoadedArchetypeWorld]
308 Объявляет — ULevelStreamingLevelInstanceEditorPropertyOverride* NewPropertyOverride = CastChecked<ULevelStreamingLevelInstanceEditorPropertyOverride>(NewLevelStreaming);
309 Записывает в NewPropertyOverride->ArchetypeWorld значение LoadedArchetypeWorld
310 Записывает в NewPropertyOverride->LevelInstanceID значение LevelInstanceID
```

<a id="sym-1331619"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::Unload

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 320 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::Unload(ULevelStreamingLevelInstanceEditorPropertyOverride * LevelStreaming)
```

AST · строки 320–357

```
322 Если (ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel())
324   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelStreaming->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
325   Вызывает check(LevelInstanceSubsystem)
327   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(LevelStreaming)
329   Вызывает LoadedLevel->OnLoadedActorAddedToLevelPreEvent.RemoveAll(LevelStreaming)
330   Вызывает LoadedLevel->OnLoadedActorAddedToLevelPostEvent.RemoveAll(LevelStreaming)
332   Объявляет — UWorldPartition* OuterWorldPartition = LoadedLevel->GetWorldPartition();
333   Вызывает OuterWorldPartition->OnActorReplacedEvent.RemoveAll(LevelStreaming)
335   Объявляет — UWorldPartition* ArchetypeWorldPartition = LevelStreaming->ArchetypeWorld->PersistentLevel->GetWorldPartition();
336   Вызывает ArchetypeWorldPartition->OnActorReplacedEvent.RemoveAll(LevelStreaming)
338   Вызывает check(LevelStreaming->EditorModule)
339   Вызывает LevelStreaming->EditorModule->SetPropertyOverridePolicy(nullptr)
345   Вызывает LevelStreaming->ObjectReferences.Reset()
347   Вызывает UnloadArchetypeWorld(LevelStreaming->ArchetypeWorld)
348   Записывает в LevelStreaming->ArchetypeWorld значение nullptr
351   Если (!LevelStreaming->GetWorld()->IsBeingCleanedUp())
354     Вызывает LevelStreaming->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>()->RemoveLevelsFromWorld({ LoadedLevel }, /* bResetTrans=*/ true)
```

<a id="sym-1331620"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnCurrentStateChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 359 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnCurrentStateChanged(ELevelStreamingState InPrevState,ELevelStreamingState InNewState)
```

AST · строки 359–391

```
361 Вызывает Super::OnCurrentStateChanged(InPrevState, InNewState)
363 Если (InNewState == ELevelStreamingState::LoadedVisible)
365   Объявляет — ILevelInstanceInterface* LevelInstance = GetLevelInstance();
367   Объявляет — ULevel* Level = GetLoadedLevel();
368   Вызывает check(GetLevelStreamingState() == ELevelStreamingState::LoadedVisible)
371   Вызывает check(Level->bAlreadyMovedActors)
372   Вызывает check(Level->bAreComponentsCurrentlyRegistered)
374   Вызывает ApplyPropertyOverrides(Level->Actors, Level->bAlreadyMovedActors, EApplyPropertyOverrideType::PostConstructionScript)
377   Вызывает Level->OnLoadedActorAddedToLevelPostEvent.AddUObject(this, &ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPostEvent)
379   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &ULevelStreamingLevelInstanceEditorPropertyOverride::OnObjectPropertyChanged)
382   Перебор — for (AActor* Actor : Level->Actors)
384     Если (IsValid(Actor))
386       Объявляет — FSetActorIsInLevelInstance SetIsInLevelInstance(Actor, ELevelInstanceType::LevelInstancePropertyOverride);
387       Вызывает Actor->PushLevelInstanceEditingStateToProxies(true)
```

<a id="sym-1331621"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnLevelLoadedChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 393 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnLevelLoadedChanged(ULevel * InLevel)
```

AST · строки 393–448

```
395 Вызывает Super::OnLevelLoadedChanged(InLevel)
397 Если (ULevel* NewLoadedLevel = GetLoadedLevel())
399   Вызывает check(!GetWorld()->IsGameWorld())
400   Вызывает check(InLevel == NewLoadedLevel)
402   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
403   Вызывает check(LevelInstanceSubsystem)
405   Записывает в EditorModule значение &FModuleManager::GetModuleChecked<ILevelInstanceEditorModule>("LevelInstanceEditor")
406   Вызывает check(EditorModule)
409   Вызывает PropertyOverridePolicy.Initialize(NewLoadedLevel, ArchetypeWorld->PersistentLevel, ULevelInstanceSettings::Get()->GetPropertyOverridePolicy())
410   Вызывает EditorModule->SetPropertyOverridePolicy(&PropertyOverridePolicy)
413   Вызывает check(!NewLoadedLevel->bAlreadyMovedActors)
414   Объявляет — AWorldSettings* WorldSettings = NewLoadedLevel->GetWorldSettings();
415   Вызывает check(WorldSettings)
416   Записывает в LevelTransform значение FTransform(WorldSettings->LevelInstancePivotOffset) * LevelTransform
419   Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(ArchetypeWorld->PersistentLevel, LevelTransform);
420   Записывает в TransformParams.bSetRelativeTransformDirectly значение true
421   Записывает в TransformParams.bDoPostEditMove значение true
422   Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
425   Вызывает check(!NewLoadedLevel->bAreComponentsCurrentlyRegistered)
426   Вызывает ApplyPropertyOverrides(InLevel->Actors, NewLoadedLevel->bAlreadyMovedActors, EApplyPropertyOverrideType::PreConstructionScript)
429   Вызывает NewLoadedLevel->OnLoadedActorAddedToLevelPreEvent.AddUObject(this, &ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPreEvent)
432   Вызывает LevelInstanceSubsystem->RegisterLoadedLevelStreamingPropertyOverride(this)
435   Объявляет — UWorldPartition* OuterWorldPartition = NewLoadedLevel->GetWorldPartition();
436   Вызывает check(OuterWorldPartition)
437   Вызывает check(!OuterWorldPartition->IsInitialized())
438   Вызывает OuterWorldPartition->SetContainerInstanceClass(ULevelInstanceContainerInstance::StaticClass())
439   Вызывает OuterWorldPartition->OnActorDescContainerInstancePreInitialize.BindUObject(this, &ULevelStreamingLevelInstanceEditorPropertyOverride::OnPreInitializeContainerInstance)
440   Вызывает OuterWorldPartition->OnActorReplacedEvent.AddUObject(this, &ULevelStreamingLevelInstanceEditorPropertyOverride::OnActorReplacedEvent)
442   Объявляет — UWorldPartition* ArchetypeWorldPartition = ArchetypeWorld->PersistentLevel->GetWorldPartition();
443   Вызывает ArchetypeWorldPartition->OnActorReplacedEvent.AddUObject(this, &ULevelStreamingLevelInstanceEditorPropertyOverride::OnActorReplacedEvent)
446   Записывает в OuterWorldPartition->bOverrideEnableStreamingInEditor значение false
```

<a id="sym-1331622"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::LoadArchetypeWorld

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 450 · function

```
UWorld * ULevelStreamingLevelInstanceEditorPropertyOverride::LoadArchetypeWorld(const FString & InWorldPackageName,const FString & InSuffix)
```

AST · строки 450–477

```
453 Объявляет — FLinkerInstancingContext InstancingContext({ ULevel::LoadAllExternalObjectsTag });
456 Объявляет — const FString BasePackageName = FString::Printf(TEXT("%s_%s_Archetype"), *FPackageName::GetLongPackagePath(InWorldPackageName), *InSuffix);
458 Вызывает check(!FindPackage(nullptr, *BasePackageName))
460 Объявляет — UPackage* CreatedPackage = CreatePackage(*BasePackageName);
461 Объявляет — UPackage* LoadedPackage = LoadPackage(CreatedPackage, *InWorldPackageName, LOAD_None, nullptr, &InstancingContext);
462 Вызывает check(CreatedPackage == LoadedPackage)
464 Объявляет — UWorld* ArchetypeWorld = UWorld::FindWorldInPackage(LoadedPackage);
465 Вызывает check(ArchetypeWorld)
467 Вызывает ArchetypeWorld->InitWorld(UWorld::InitializationValues() .ShouldSimulatePhysics(false) .EnableTraceCollision(false) .CreatePhysicsScene(false) .CreateFXSystem(false) .CreateAISystem(false) .CreateNavigation(false))
474 Вызывает ArchetypeWorld->UpdateWorldComponents(true, true)
476 Возвращает ArchetypeWorld
```

<a id="sym-1331623"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::UnloadArchetypeWorld

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 479 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::UnloadArchetypeWorld(UWorld * InWorld)
```

AST · строки 479–484

```
481 Вызывает InWorld->DestroyWorld(false)
483 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
```

<a id="sym-1331624"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyTransform

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.cpp, строка 486 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyTransform(AActor * InActor,const FTransform & InTransform,bool bDoPostEditMove)
```

AST · строки 486–493

```
488 Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(InActor->GetLevel(), InTransform);
489 Записывает в TransformParams.Actor значение InActor
490 Записывает в TransformParams.bDoPostEditMove значение bDoPostEditMove
491 Записывает в TransformParams.bSetRelativeTransformDirectly значение true
492 Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
```

<a id="sym-1331625"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 25 · prototype

```
ILevelInstanceInterface * ULevelStreamingLevelInstanceEditorPropertyOverride::GetLevelInstance() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331607)

<a id="sym-1331626"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::ShowInLevelCollection

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 28 · function

```
bool ULevelStreamingLevelInstanceEditorPropertyOverride::ShowInLevelCollection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1331627"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::IsUserManaged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 29 · function

```
bool ULevelStreamingLevelInstanceEditorPropertyOverride::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1331628"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetFolderRootObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 30 · prototype

```
TOptional<FFolder::FRootObject> ULevelStreamingLevelInstanceEditorPropertyOverride::GetFolderRootObject() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331610)

<a id="sym-1331629"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeForObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 37 · prototype

```
UObject * ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeForObject(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331608)

<a id="sym-1331630"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 38 · prototype

```
ULevel * ULevelStreamingLevelInstanceEditorPropertyOverride::GetArchetypeLevel() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331609)

<a id="sym-1331631"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::GetLevelInstanceID

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 40 · function

```
const FLevelInstanceID & ULevelStreamingLevelInstanceEditorPropertyOverride::GetLevelInstanceID() const
```

Границы Ctags · строки 40–40

```
40 Возвращает LevelInstanceID
```

<a id="sym-1331632"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::Load

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 44 · prototype

```
ULevelStreamingLevelInstanceEditorPropertyOverride * ULevelStreamingLevelInstanceEditorPropertyOverride::Load(ILevelInstanceInterface * LevelInstanceActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331617)

<a id="sym-1331633"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::Unload

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 45 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::Unload(ULevelStreamingLevelInstanceEditorPropertyOverride * LevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331619)

<a id="sym-1331634"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnLevelLoadedChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 48 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnLevelLoadedChanged(ULevel * Level)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331621)

Комментарий исходника

```
Begin ULevelStreaming Interface
```

<a id="sym-1331635"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 65 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyPropertyOverrides(const TArray<AActor * > & InActors,bool bInAlreadyAppliedTransformOnActors,EApplyPropertyOverrideType ApplyPropertyOverrideType,EApplyActorType ApplyActorType=EApplyActorType::ActorAndArchetype)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331612)

<a id="sym-1331636"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPreEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 66 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPreEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331613)

<a id="sym-1331637"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPostEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 67 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnLoadedActorsAddedToLevelPostEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331614)

<a id="sym-1331638"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnActorReplacedEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 68 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnActorReplacedEvent(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331611)

<a id="sym-1331639"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnPreInitializeContainerInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 69 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnPreInitializeContainerInstance(UActorDescContainerInstance::FInitializeParams & InInitParams,UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331616)

<a id="sym-1331640"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnCurrentStateChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 70 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnCurrentStateChanged(ELevelStreamingState InPrevState,ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331620)

<a id="sym-1331641"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::OnObjectPropertyChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 71 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::OnObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331615)

<a id="sym-1331642"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::LoadArchetypeWorld

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 73 · prototype

```
UWorld * ULevelStreamingLevelInstanceEditorPropertyOverride::LoadArchetypeWorld(const FString & InWorldPackageName,const FString & InSuffix)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331622)

<a id="sym-1331643"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::UnloadArchetypeWorld

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 74 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::UnloadArchetypeWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331623)

<a id="sym-1331644"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyTransform

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 76 · prototype

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::ApplyTransform(AActor * InActor,const FTransform & InTransform,bool bDoPostEditMove)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331624)

<a id="sym-1331645"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::~FPropertyOverridePolicy

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 83 · prototype

```
ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::~FPropertyOverridePolicy()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1331646"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::Initialize

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 85 · function

```
void ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::Initialize(ULevel * InLevel,ULevel * InLevelArchetype,ULevelInstancePropertyOverridePolicy * InPolicy)
```

AST · строки 85–90

```
87 Записывает в Level значение InLevel
88 Записывает в LevelArchetype значение InLevelArchetype
89 Записывает в Policy значение InPolicy
```

<a id="sym-1331647"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::GetArchetypeForObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 92 · function

```
UObject * ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::GetArchetypeForObject(const UObject * InObject) const
```

AST · строки 92–95

```
94 Возвращает InObject == Level ? LevelArchetype : nullptr
```

<a id="sym-1331648"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::CanEditProperty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 97 · function

```
bool ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::CanEditProperty(const FEditPropertyChain & PropertyChain,const UObject * Object) const
```

AST · строки 97–100

```
99 Возвращает CanEditProperty(PropertyChain.GetActiveNode()->GetValue(), Object)
```

<a id="sym-1331649"></a>

## ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::CanEditProperty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceEditorPropertyOverrideLevelStreaming.h, строка 102 · function

```
bool ULevelStreamingLevelInstanceEditorPropertyOverride::FPropertyOverridePolicy::CanEditProperty(const FProperty * Property,const UObject * Object) const
```

AST · строки 102–111

```
104 Если (Object->GetTypedOuter<ULevel>() == Level)
106   Возвращает Policy && Policy->CanOverrideProperty(Property)
110 Возвращает true
```

<a id="sym-1331650"></a>

## ULevelInstanceInterface::ULevelInstanceInterface

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 18 · function

```
ULevelInstanceInterface::ULevelInstanceInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–20

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1331651"></a>

## ILevelInstanceInterface::SupportsPartialEditorLoading

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 23 · function

```
bool ILevelInstanceInterface::SupportsPartialEditorLoading() const
```

AST · строки 23–78

```
25 Если (HasValidLevelInstanceID())
27   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
29     Если (LevelInstanceSubsystem->IsEditingLevelInstance(this) || LevelInstanceSubsystem->IsEditingLevelInstancePropertyOverrides(this) || LevelInstanceSubsystem->HasChildEdit(this))
31       Возвращает false
34     Объявляет — const AActor* Actor = CastChecked<AActor>(this);
37     Если (!Actor->GetIsSpatiallyLoaded())
39       Возвращает false
43     Если (Actor->GetPackage()->HasAllPackagesFlags(PKG_NewlyCreated))
45       Возвращает false
49     Если (ULevel* Level = GetLoadedLevel())
51       Объявляет — UWorldPartition* WorldPartition = Level->GetWorldPartition();
54       Если (!WorldPartition)
56         Возвращает false
59       Иначе
59         Если (WorldPartition->IsInitialized() && !WorldPartition->IsStreamingEnabledInEditor())
61           Возвращает false
65     Если (ILevelInstanceInterface* Parent = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
67       Если (!Parent->SupportsPartialEditorLoading())
69         Возвращает false
73     Возвращает true
77 Возвращает false
```

<a id="sym-1331652"></a>

## ILevelInstanceInterface::GetLevelInstanceSubsystem

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 81 · function

```
ULevelInstanceSubsystem * ILevelInstanceInterface::GetLevelInstanceSubsystem() const
```

AST · строки 81–85

```
83 Объявляет — const AActor* Actor = CastChecked<AActor>(this);
84 Возвращает Actor->GetWorld() ? Actor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>() : nullptr
```

<a id="sym-1331653"></a>

## ILevelInstanceInterface::IsLoaded

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 87 · function

```
bool ILevelInstanceInterface::IsLoaded() const
```

AST · строки 87–95

```
89 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
91   Возвращает LevelInstanceSubsystem->IsLoaded(this)
94 Возвращает false
```

<a id="sym-1331654"></a>

## ILevelInstanceInterface::LoadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 97 · function

```
void ILevelInstanceInterface::LoadLevelInstance()
```

AST · строки 97–111

```
99 Если (IsLoadingEnabled())
101   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
103     Объявляет — bool bForce = false;
104     Ветка препроцессора — #if WITH_EDITOR
106       Записывает в bForce значение IsLoaded() && LevelInstanceSubsystem->GetLevelInstanceLevel(this)->GetPackage()->GetLoadedPath() != FPackagePath::FromPackageNameChecked(GetWorldAssetPackage())
108     Вызывает LevelInstanceSubsystem->RequestLoadLevelInstance(this, bForce)
```

<a id="sym-1331655"></a>

## ILevelInstanceInterface::UnloadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 113 · function

```
void ILevelInstanceInterface::UnloadLevelInstance()
```

AST · строки 113–125

```
115 Если (IsLoadingEnabled())
117   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
119     Ветка препроцессора — #if WITH_EDITOR
120       Вызывает check(!HasDirtyChildren())
122     Вызывает LevelInstanceSubsystem->RequestUnloadLevelInstance(this)
```

<a id="sym-1331656"></a>

## ILevelInstanceInterface::GetLevelStreaming

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 127 · function

```
ULevelStreamingLevelInstance * ILevelInstanceInterface::GetLevelStreaming() const
```

AST · строки 127–135

```
129 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
131   Возвращает LevelInstanceSubsystem->GetLevelInstanceLevelStreaming(this)
134 Возвращает nullptr
```

<a id="sym-1331657"></a>

## ILevelInstanceInterface::GetLevelStreamingClass

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 137 · function

```
TSubclassOf<ULevelStreamingLevelInstance> ILevelInstanceInterface::GetLevelStreamingClass() const
```

Возвращает результат ULevelStreamingLevelInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает ULevelStreamingLevelInstance::StaticClass()
```

<a id="sym-1331658"></a>

## ILevelInstanceInterface::UpdateLevelInstanceFromWorldAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 142 · function

```
void ILevelInstanceInterface::UpdateLevelInstanceFromWorldAsset()
```

AST · строки 142–170

```
144 Если (HasValidLevelInstanceID())
146   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
148     Ветка препроцессора — #if WITH_EDITOR
149       Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestorsAndSelf(CastChecked<AActor>(this), [](const ILevelInstanceInterface* Ancestor) { if (ULevelInstanceComponent* LevelInstanceComponent = Ancestor->GetLevelInstanceComponent()) { LevelInstanceComponent->ClearCachedFilter(); } return true; })
159     Если (IsWorldAssetValid() && IsLoadingEnabled())
161       Объявляет — const bool bForceUpdate = true;
162       Вызывает LevelInstanceSubsystem->RequestLoadLevelInstance(this, bForceUpdate)
164     Иначе
164       Если (IsLoaded())
166         Вызывает UnloadLevelInstance()
```

<a id="sym-1331659"></a>

## ILevelInstanceInterface::UpdateLevelInstanceFromWorldAsset::__anon97db92120102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 150 · function

```
ILevelInstanceInterface::UpdateLevelInstanceFromWorldAsset::__anon97db92120102(const ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 150–156

```
149 Захват лямбды — []
151 Если (ULevelInstanceComponent* LevelInstanceComponent = Ancestor->GetLevelInstanceComponent())
153   Вызывает LevelInstanceComponent->ClearCachedFilter()
155 Возвращает true
```

<a id="sym-1331660"></a>

## ILevelInstanceInterface::GetLoadedLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 172 · function

```
ULevel * ILevelInstanceInterface::GetLoadedLevel() const
```

AST · строки 172–180

```
174 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
176   Возвращает LevelInstanceSubsystem->GetLevelInstanceLevel(this)
179 Возвращает nullptr
```

<a id="sym-1331661"></a>

## ILevelInstanceInterface::IsLevelInstanceHLODRelevant

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 184 · function

```
bool ILevelInstanceInterface::IsLevelInstanceHLODRelevant() const
```

AST · строки 184–194

```
186 Если (const ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
188   Если (const AActor* Owner = LevelInstanceComponent->GetOwner())
190     Возвращает Owner->IsHLODRelevant()
193 Возвращает false
```

<a id="sym-1331662"></a>

## ILevelInstanceInterface::HasStandaloneHLOD

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 196 · function

```
bool ILevelInstanceInterface::HasStandaloneHLOD() const
```

AST · строки 196–206

```
198 Если (ULevel* LoadedLevel = GetLoadedLevel())
200   Если (UWorldPartition* WorldPartition = LoadedLevel->GetWorldPartition())
202     Возвращает WorldPartition->HasStandaloneHLOD()
205 Возвращает false
```

<a id="sym-1331663"></a>

## ILevelInstanceInterface::IsEditing

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 208 · function

```
bool ILevelInstanceInterface::IsEditing() const
```

AST · строки 208–218

```
212 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
214   Возвращает LevelInstanceSubsystem->IsEditingLevelInstance(this)
217 Возвращает false
```

<a id="sym-1331664"></a>

## ILevelInstanceInterface::IsEditingPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 220 · function

```
bool ILevelInstanceInterface::IsEditingPropertyOverrides() const
```

AST · строки 220–230

```
224 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
226   Возвращает LevelInstanceSubsystem->IsEditingLevelInstancePropertyOverrides(this)
229 Возвращает false
```

<a id="sym-1331665"></a>

## ILevelInstanceInterface::HasChildEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 232 · function

```
bool ILevelInstanceInterface::HasChildEdit() const
```

AST · строки 232–243

```
234 Если (HasValidLevelInstanceID())
236   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
238     Возвращает LevelInstanceSubsystem->HasChildEdit(this)
242 Возвращает false
```

<a id="sym-1331666"></a>

## ILevelInstanceInterface::HasParentEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 245 · function

```
bool ILevelInstanceInterface::HasParentEdit() const
```

AST · строки 245–256

```
247 Если (HasValidLevelInstanceID())
249   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
251     Возвращает LevelInstanceSubsystem->HasParentEdit(this)
255 Возвращает false
```

<a id="sym-1331667"></a>

## ILevelInstanceInterface::IsDirty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 258 · function

```
bool ILevelInstanceInterface::IsDirty() const
```

AST · строки 258–269

```
260 Если (HasValidLevelInstanceID())
262   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
264     Возвращает LevelInstanceSubsystem->IsEditingLevelInstanceDirty(this)
268 Возвращает false
```

<a id="sym-1331668"></a>

## ILevelInstanceInterface::HasDirtyChildren

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 271 · function

```
bool ILevelInstanceInterface::HasDirtyChildren() const
```

AST · строки 271–282

```
273 Если (HasValidLevelInstanceID())
275   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
277     Возвращает LevelInstanceSubsystem->HasDirtyChildrenLevelInstances(this)
281 Возвращает false
```

<a id="sym-1331669"></a>

## ILevelInstanceInterface::CanEnterEditPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 284 · function

```
bool ILevelInstanceInterface::CanEnterEditPropertyOverrides(FText * OutReason) const
```

AST · строки 284–295

```
286 Если (HasValidLevelInstanceID())
288   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
290     Возвращает LevelInstanceSubsystem->CanEditLevelInstancePropertyOverrides(this, OutReason)
294 Возвращает false
```

<a id="sym-1331670"></a>

## ILevelInstanceInterface::CanEnterEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 297 · function

```
bool ILevelInstanceInterface::CanEnterEdit(FText * OutReason) const
```

AST · строки 297–308

```
299 Если (HasValidLevelInstanceID())
301   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
303     Возвращает LevelInstanceSubsystem->CanEditLevelInstance(this, OutReason)
307 Возвращает false
```

<a id="sym-1331671"></a>

## ILevelInstanceInterface::EnterEditPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 310 · function

```
bool ILevelInstanceInterface::EnterEditPropertyOverrides(AActor * ContextActor)
```

AST · строки 310–316

```
312 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem();
313 Вызывает check(LevelInstanceSubsystem)
314 Вызывает LevelInstanceSubsystem->EditLevelInstancePropertyOverrides(this, ContextActor)
315 Возвращает true
```

<a id="sym-1331672"></a>

## ILevelInstanceInterface::EnterEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 318 · function

```
bool ILevelInstanceInterface::EnterEdit(AActor * ContextActor)
```

AST · строки 318–324

```
320 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem();
321 Вызывает check(LevelInstanceSubsystem)
322 Вызывает LevelInstanceSubsystem->EditLevelInstance(this, ContextActor)
323 Возвращает true
```

<a id="sym-1331673"></a>

## ILevelInstanceInterface::OnEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 326 · function

```
void ILevelInstanceInterface::OnEdit()
```

AST · строки 326–332

```
328 Если (ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
330   Вызывает LevelInstanceComponent->OnEdit()
```

<a id="sym-1331674"></a>

## ILevelInstanceInterface::OnEditPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 334 · function

```
void ILevelInstanceInterface::OnEditPropertyOverrides()
```

AST · строки 334–340

```
336 Если (ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
338   Вызывает LevelInstanceComponent->OnEditOverrides()
```

<a id="sym-1331675"></a>

## ILevelInstanceInterface::CanExitEditPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 342 · function

```
bool ILevelInstanceInterface::CanExitEditPropertyOverrides(bool bDiscardEdits,FText * OutReason) const
```

AST · строки 342–353

```
344 Если (HasValidLevelInstanceID())
346   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
348     Возвращает LevelInstanceSubsystem->CanCommitLevelInstancePropertyOverrides(this, bDiscardEdits, OutReason)
352 Возвращает false
```

<a id="sym-1331676"></a>

## ILevelInstanceInterface::CanExitEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 355 · function

```
bool ILevelInstanceInterface::CanExitEdit(bool bDiscardEdits,FText * OutReason) const
```

AST · строки 355–366

```
357 Если (HasValidLevelInstanceID())
359   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
361     Возвращает LevelInstanceSubsystem->CanCommitLevelInstance(this, bDiscardEdits, OutReason)
365 Возвращает false
```

<a id="sym-1331677"></a>

## ILevelInstanceInterface::ExitEditPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 368 · function

```
bool ILevelInstanceInterface::ExitEditPropertyOverrides(bool bDiscardEdits)
```

AST · строки 368–373

```
370 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem();
371 Вызывает check(LevelInstanceSubsystem)
372 Возвращает LevelInstanceSubsystem->CommitLevelInstancePropertyOverrides(this, bDiscardEdits)
```

<a id="sym-1331678"></a>

## ILevelInstanceInterface::ExitEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 376 · function

```
bool ILevelInstanceInterface::ExitEdit(bool bDiscardEdits)
```

AST · строки 376–381

```
378 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem();
379 Вызывает check(LevelInstanceSubsystem)
380 Возвращает LevelInstanceSubsystem->CommitLevelInstance(this, bDiscardEdits)
```

<a id="sym-1331679"></a>

## ILevelInstanceInterface::OnCommitPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 383 · function

```
void ILevelInstanceInterface::OnCommitPropertyOverrides(bool bChanged)
```

AST · строки 383–389

```
385 Если (ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
387   Вызывает LevelInstanceComponent->OnCommitOverrides()
```

<a id="sym-1331680"></a>

## ILevelInstanceInterface::OnCommit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 391 · function

```
void ILevelInstanceInterface::OnCommit(bool bChanged)
```

AST · строки 391–397

```
393 Если (ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
395   Вызывает LevelInstanceComponent->OnCommit()
```

<a id="sym-1331681"></a>

## ILevelInstanceInterface::SetCurrent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 399 · function

```
bool ILevelInstanceInterface::SetCurrent()
```

AST · строки 399–407

```
401 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
403   Возвращает LevelInstanceSubsystem->SetCurrent(this)
406 Возвращает false
```

<a id="sym-1331682"></a>

## ILevelInstanceInterface::MoveActorsTo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 409 · function

```
bool ILevelInstanceInterface::MoveActorsTo(const TArray<AActor * > & ActorsToMove)
```

AST · строки 409–417

```
411 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
413   Возвращает LevelInstanceSubsystem->MoveActorsTo(this, ActorsToMove)
416 Возвращает false
```

<a id="sym-1331683"></a>

## ILevelInstanceInterface::GetFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 419 · function

```
const FWorldPartitionActorFilter & ILevelInstanceInterface::GetFilter() const
```

Границы Ctags · строки 419–428

```
421 Если (ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
423   Возвращает LevelInstanceComponent->GetFilter()
426 Объявляет — static FWorldPartitionActorFilter NoFilter;
427 Возвращает NoFilter
```

<a id="sym-1331684"></a>

## ILevelInstanceInterface::GetFilteredActorsPerContainer

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 430 · function

```
const TMap<FActorContainerID,TSet<FGuid>> & ILevelInstanceInterface::GetFilteredActorsPerContainer() const
```

Границы Ctags · строки 430–439

```
432 Если (ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
434   Возвращает LevelInstanceComponent->GetFilteredActorsPerContainer()
437 Объявляет — static TMap<FActorContainerID, TSet<FGuid>> NoFilteredActors;
438 Возвращает NoFilteredActors
```

<a id="sym-1331685"></a>

## ILevelInstanceInterface::SetFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 441 · function

```
void ILevelInstanceInterface::SetFilter(const FWorldPartitionActorFilter & InFilter,bool bNotify)
```

AST · строки 441–447

```
443 Если (ULevelInstanceComponent* LevelInstanceComponent = GetLevelInstanceComponent())
445   Вызывает LevelInstanceComponent->SetFilter(InFilter, bNotify)
```

<a id="sym-1331686"></a>

## ILevelInstanceInterface::GetLoadingFilterTypes

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 449 · function

```
EWorldPartitionActorFilterType ILevelInstanceInterface::GetLoadingFilterTypes() const
```

AST · строки 449–458

```
451 Объявляет — const AActor* Actor = CastChecked<AActor>(this);
452 Если (Actor->GetWorld() && Actor->GetWorld()->IsPartitionedWorld())
454   Возвращает EWorldPartitionActorFilterType::All
457 Возвращает EWorldPartitionActorFilterType::None
```

<a id="sym-1331687"></a>

## ILevelInstanceInterface::GetDetailsFilterTypes

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceInterface.cpp, строка 461 · function

```
EWorldPartitionActorFilterType ILevelInstanceInterface::GetDetailsFilterTypes() const
```

AST · строки 461–470

```
463 Объявляет — const AActor* Actor = CastChecked<AActor>(this);
464 Если (Actor->IsTemplate() || (Actor->GetWorld() && Actor->GetWorld()->IsPartitionedWorld()))
466   Возвращает EWorldPartitionActorFilterType::Loading
469 Возвращает EWorldPartitionActorFilterType::None
```

<a id="sym-1331688"></a>

## FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 51 · function

```
void FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional(UPackage * InPackage)
```

AST · строки 51–61

```
53 Вызывает InPackage->ClearFlags(RF_Transactional)
54 Вызывает InPackage->SetFlags(RF_Transient)
55 Вызывает ForEachObjectWithPackage(InPackage, [](UObject* Obj) { Obj->SetFlags(RF_Transient); Obj->ClearFlags(RF_Transactional); return true; }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-1331689"></a>

## FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional::__anonaf148ee30102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 56 · function

```
FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional::__anonaf148ee30102(UObject* Obj)
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — []
57 Вызывает Obj->SetFlags(RF_Transient)
58 Вызывает Obj->ClearFlags(RF_Transactional)
59 Возвращает true
```

<a id="sym-1331690"></a>

## ULevelStreamingLevelInstance::ULevelStreamingLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 66 · function

```
ULevelStreamingLevelInstance::ULevelStreamingLevelInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 66–76

```
67 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , CachedBounds(ForceInit) , bResetLoadersCalled(false)
73 Ветка препроцессора — #if WITH_EDITOR
74   Вызывает SetShouldBeVisibleInEditor(true)
```

<a id="sym-1331691"></a>

## ULevelStreamingLevelInstance::GetLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 78 · function

```
ILevelInstanceInterface * ULevelStreamingLevelInstance::GetLevelInstance() const
```

AST · строки 78–86

```
80 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
82   Возвращает LevelInstanceSubsystem->GetLevelInstance(LevelInstanceID)
85 Возвращает nullptr
```

<a id="sym-1331692"></a>

## ULevelStreamingLevelInstance::IsEditorWorldMode

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 90 · function

```
bool ULevelStreamingLevelInstance::IsEditorWorldMode() const
```

AST · строки 90–104

```
92 Объявляет — bool bCanSupportForceEditorWorldMode = !GIsEditor;
93 Если (GForceEditorWorldMode && !GIsEditor)
95   Объявляет — UWorld* OwningWorld = GetWorld();
96   Вызывает check(OwningWorld)
98   Если (OwningWorld->GetWorldPartition() != nullptr)
100     Записывает в bCanSupportForceEditorWorldMode значение false
103 Возвращает (GForceEditorWorldMode && bCanSupportForceEditorWorldMode) || !GetWorld()->IsGameWorld()
```

<a id="sym-1331693"></a>

## ULevelStreamingLevelInstance::GetFolderRootObject

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 106 · function

```
TOptional<FFolder::FRootObject> ULevelStreamingLevelInstance::GetFolderRootObject() const
```

AST · строки 106–118

```
108 Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance())
110   Если (AActor* Actor = CastChecked<AActor>(LevelInstance))
112     Возвращает FFolder::FRootObject(Actor)
117 Возвращает FFolder::GetWorldRootFolder(GetWorld()).GetRootObject()
```

<a id="sym-1331694"></a>

## ULevelStreamingLevelInstance::GetBounds

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 120 · function

```
FBox ULevelStreamingLevelInstance::GetBounds() const
```

AST · строки 120–137

```
122 Вызывает check(GetLoadedLevel())
123 Объявляет — FTransform LevelInstanceTransform = Cast<AActor>(GetLevelInstance())->GetTransform();
124 Если (!CachedBounds.IsValid || !CachedTransform.Equals(LevelInstanceTransform))
126   Записывает в CachedTransform значение LevelInstanceTransform
127   Записывает в CachedBounds значение ALevelBounds::CalculateLevelBounds(GetLoadedLevel())
130   Если (!CachedBounds.IsValid)
132     Записывает в CachedBounds значение FBox(CachedTransform.GetLocation(), CachedTransform.GetLocation())
135 Вызывает check(CachedBounds.IsValid)
136 Возвращает CachedBounds
```

<a id="sym-1331695"></a>

## ULevelStreamingLevelInstance::OnActorReplacedEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 139 · function

```
void ULevelStreamingLevelInstance::OnActorReplacedEvent(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 139–150

```
141 Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance())
143   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem();
144   Вызывает check(LevelInstanceSubsystem)
145   Если (AActor* Actor = InActorDescInstance->GetActor())
147     Вызывает ApplyPropertyOverrides({ Actor }, true, EApplyPropertieOverrideType::PreAndPostConstruction)
```

<a id="sym-1331696"></a>

## ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPreEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 152 · function

```
void ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPreEvent(const TArray<AActor * > & InActors)
```

AST · строки 152–156

```
154 Вызывает InitializeActors(InActors)
155 Вызывает ApplyPropertyOverrides(InActors, false, EApplyPropertieOverrideType::PreConstruction)
```

<a id="sym-1331697"></a>

## ULevelStreamingLevelInstance::ApplyPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 158 · function

```
void ULevelStreamingLevelInstance::ApplyPropertyOverrides(const TArray<AActor * > & InActors,bool bInAlreadyAppliedTransformOnActors,EApplyPropertieOverrideType InApplyPropertyOverrideType)
```

AST · строки 158–226

```
160 Если (IsEditorWorldMode())
162   Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance())
164     Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem();
165     Вызывает check(LevelInstanceSubsystem)
167     Объявляет — const FActorContainerID ContainerID = LevelInstance->GetLevelInstanceID().GetContainerID();
168     Объявляет — const FActorContainerID ContextContainerID = LevelInstanceSubsystem->GetLevelInstancePropertyOverridesContext(LevelInstance);
170     Перебор — for (AActor* Actor : InActors)
172       Если (IsValid(Actor))
175         Объявляет — TArray<FLevelInstanceActorPropertyOverride> LevelInstanceActorPropertyOverrides;
176         Если (LevelInstanceSubsystem->GetLevelInstancePropertyOverridesForActor(Actor, ContextContainerID, LevelInstanceActorPropertyOverrides))
179           Если (bInAlreadyAppliedTransformOnActors && Actor->GetRootComponent())
181             Вызывает FLevelUtils::RemoveEditorTransform(this, false, Actor)
184           Объявляет — bool bAppliedProperties = false;
185           Если (InApplyPropertyOverrideType == EApplyPropertieOverrideType::PreConstruction || InApplyPropertyOverrideType == EApplyPropertieOverrideType::PreAndPostConstruction)
187             Перебор — for (const FLevelInstanceActorPropertyOverride& LevelInstanceActorPropertyOverride : LevelInstanceActorPropertyOverrides)
189               Обновляет bAppliedProperties операцией |= с ULevelInstancePropertyOverrideAsset::ApplyPropertyOverrides(LevelInstanceActorPropertyOverride.ActorPropertyOverride, Actor, false)
194           Если (bAppliedProperties && InApplyPropertyOverrideType == EApplyPropertieOverrideType::PreAndPostConstruction)
196             Вызывает Actor->RerunConstructionScripts()
199           Если (InApplyPropertyOverrideType == EApplyPropertieOverrideType::PostConstruction || InApplyPropertyOverrideType == EApplyPropertieOverrideType::PreAndPostConstruction)
201             Перебор — for (const FLevelInstanceActorPropertyOverride& LevelInstanceActorPropertyOverride : LevelInstanceActorPropertyOverrides)
203               Вызывает ULevelInstancePropertyOverrideAsset::ApplyPropertyOverrides(LevelInstanceActorPropertyOverride.ActorPropertyOverride, Actor, true)
207           Если (bInAlreadyAppliedTransformOnActors && Actor->GetRootComponent())
209             Вызывает FLevelUtils::ApplyEditorTransform(this, true, Actor)
210             Вызывает Actor->GetRootComponent()->UpdateComponentToWorld()
211             Вызывает Actor->MarkComponentsRenderStateDirty()
215           Объявляет — ELevelInstanceFlags FlagsToAdd = ELevelInstanceFlags::HasPropertyOverrides;
216           Если (LevelInstanceSubsystem->HasEditableLevelInstancePropertyOverrides(LevelInstanceActorPropertyOverrides))
218             Вызывает EnumAddFlags(FlagsToAdd, ELevelInstanceFlags::HasEditablePropertyOverrides)
220           Объявляет — FAddActorLevelInstanceFlags AddFlags(Actor, FlagsToAdd);
```

<a id="sym-1331698"></a>

## ULevelStreamingLevelInstance::InitializeActors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 228 · function

```
void ULevelStreamingLevelInstance::InitializeActors(const TArray<AActor * > & InActors)
```

AST · строки 228–269

```
230 Если (IsEditorWorldMode())
232   Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance())
234     Объявляет — const AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
235     Объявляет — const bool bIsHiddenEdLayer = LevelInstanceActor->bHiddenEdLayer;
236     Объявляет — const bool bIsHiddenEdTemporary = LevelInstanceActor->IsTemporarilyHiddenInEditor();
237     Объявляет — const FActorContainerID ContainerID = LevelInstance->GetLevelInstanceID().GetContainerID();
239     Перебор — for (AActor* Actor : InActors)
241       Если (IsValid(Actor))
243         Если (Actor->IsPackageExternal())
245           Если (bResetLoadersCalled)
247             Вызывает ResetLoaders(Actor->GetExternalPackage())
248             Вызывает ForEachObjectWithOuter(Actor, [](UObject* InObject) { if (InObject && InObject->IsPackageExternal()) { ResetLoaders(InObject->GetExternalPackage()); } }, EGetObjectsFlags::IncludeNestedObjects)
258         Вызывает Actor->SetIsHiddenEdLayer(bIsHiddenEdLayer)
259         Вызывает Actor->SetIsTemporarilyHiddenInEditor(bIsHiddenEdTemporary)
262         Объявляет — FSetActorInstanceGuid SetActorInstanceGuid(Actor, ContainerID.GetActorGuid(Actor->GetActorGuid()));
264         Объявляет — FSetActorIsInLevelInstance SetIsInLevelInstance(Actor, ELevelInstanceType::LevelInstance);
```

<a id="sym-1331699"></a>

## ULevelStreamingLevelInstance::InitializeActors::__anonaf148ee30202

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 249 · function

```
ULevelStreamingLevelInstance::InitializeActors::__anonaf148ee30202(UObject* InObject)
```

Лямбда AST · строки 249–254

```
248 Захват лямбды — []
250 Если (InObject && InObject->IsPackageExternal())
252   Вызывает ResetLoaders(InObject->GetExternalPackage())
```

<a id="sym-1331700"></a>

## ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPostEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 271 · function

```
void ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPostEvent(const TArray<AActor * > & InActors)
```

AST · строки 271–308

```
273 Если (IsEditorWorldMode())
275   Если (GetLoadedLevel()->bAreComponentsCurrentlyRegistered)
277     Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance())
279       Объявляет — const AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
280       Объявляет — const bool bIsInEditLevelInstanceHierarchy = LevelInstanceActor->IsInEditLevelInstanceHierarchy();
282       Перебор — for (AActor* Actor : InActors)
284         Если (IsValid(Actor))
286           Если (Actor->IsPackageExternal())
288             Вызывает FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional(Actor->GetExternalPackage())
291           Вызывает Actor->PushSelectionToProxies()
292           Вызывает Actor->PushLevelInstanceEditingStateToProxies(bIsInEditLevelInstanceHierarchy)
294           Если (LevelInstanceEditorInstanceActor.IsValid())
296             Если (Actor->GetAttachParentActor() == nullptr && !Actor->IsChildActor())
298               Вызывает Actor->AttachToActor(LevelInstanceEditorInstanceActor.Get(), FAttachmentTransformRules::KeepWorldTransform)
305     Вызывает ApplyPropertyOverrides(InActors, true, EApplyPropertieOverrideType::PostConstruction)
```

<a id="sym-1331701"></a>

## ULevelStreamingLevelInstance::ResetLevelInstanceLoaders

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 310 · function

```
void ULevelStreamingLevelInstance::ResetLevelInstanceLoaders()
```

AST · строки 310–350

```
313 Если (bResetLoadersCalled)
315   Завершает вызов без значения
318 Если (UWorld* OuterWorld = LoadedLevel ? LoadedLevel->GetTypedOuter<UWorld>() : nullptr)
320   Вызывает UE_SCOPED_TIMER(*FString::Printf(TEXT("ULevelStreamingLevelInstance::ResetLevelInstanceLoaders(%s)"), *FPaths::GetBaseFilename(OuterWorld->GetPackage()->GetName())), LogLevelInstance, Log)
326   Объявляет — TArray<UObject*> PackagesToReset;
327   Вызывает ForEachObjectWithOuter(LoadedLevel, [&PackagesToReset](UObject* InObject) { if (InObject && InObject->IsPackageExternal()) { PackagesToReset.Add(InObject->GetExternalPackage()); } }, EGetObjectsFlags::IncludeNestedObjects)
334   Вызывает ResetLoaders(PackagesToReset)
336   Объявляет — FName PackageName = OuterWorld->GetPackage()->GetLoadedPath().GetPackageFName();
337   Если (!ULevel::GetIsLevelPartitionedFromPackage(PackageName))
339     Вызывает ResetLoaders(OuterWorld->GetPackage())
341   Иначе
341     Если (FLinkerLoad* LinkerLoad = OuterWorld->GetPackage()->GetLinker())
345       Вызывает LinkerLoad->DetachLoader()
348   Записывает в bResetLoadersCalled значение true
```

<a id="sym-1331702"></a>

## ULevelStreamingLevelInstance::ResetLevelInstanceLoaders::__anonaf148ee30302

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 328 · function

```
ULevelStreamingLevelInstance::ResetLevelInstanceLoaders::__anonaf148ee30302(UObject* InObject)
```

Лямбда AST · строки 328–333

```
327 Захват лямбды — [&PackagesToReset]
329 Если (InObject && InObject->IsPackageExternal())
331   Вызывает PackagesToReset.Add(InObject->GetExternalPackage())
```

<a id="sym-1331703"></a>

## ULevelStreamingLevelInstance::OnLoadedActorsRemovedFromLevelPostEvent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 352 · function

```
void ULevelStreamingLevelInstance::OnLoadedActorsRemovedFromLevelPostEvent(const TArray<AActor * > & InActors)
```

AST · строки 352–367

```
355 Вызывает check(LevelInstanceEditorInstanceActor.IsValid())
357 Перебор — for (AActor* Actor : InActors)
359   Если (IsValid(Actor))
361     Если (Actor->GetAttachParentActor() == LevelInstanceEditorInstanceActor.Get())
363       Вызывает Actor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
```

<a id="sym-1331704"></a>

## ULevelStreamingLevelInstance::OnPreInitializeContainerInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 369 · function

```
void ULevelStreamingLevelInstance::OnPreInitializeContainerInstance(UActorDescContainerInstance::FInitializeParams & InInitParams,UActorDescContainerInstance * InContainerInstance)
```

AST · строки 369–386

```
371 Объявляет — AActor* LevelInstanceActor = Cast<AActor>(GetLevelInstance());
372 Объявляет — UWorldPartition* OwningWorldPartition = LevelInstanceActor->GetLevel()->GetWorldPartition();
375 Вызывает InInitParams.SetParent(OwningWorldPartition ? OwningWorldPartition->GetActorDescContainerInstance() : nullptr, LevelInstanceActor->GetActorGuid())
378 Если (OwningWorldPartition)
380   Если (FWorldPartitionActorDescInstance* LevelInstanceActorDescInstance = OwningWorldPartition->GetActorDescInstance(LevelInstanceActor->GetActorGuid()); LevelInstanceActorDescInstance && LevelInstanceActorDescInstance->IsChildContainerInstance())
382     Объявляет — ULevelInstanceContainerInstance* LevelInstanceContainerInstance = CastChecked<ULevelInstanceContainerInstance>(InContainerInstance);
383     Вызывает LevelInstanceContainerInstance->SetOverrideContainerAndAsset(LevelInstanceActorDescInstance->GetActorDesc()->GetChildContainer(), GetLevelInstance()->GetPropertyOverrideAsset())
```

<a id="sym-1331705"></a>

## ULevelStreamingLevelInstance::LoadInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 389 · function

```
ULevelStreamingLevelInstance * ULevelStreamingLevelInstance::LoadInstance(ILevelInstanceInterface * LevelInstance)
```

AST · строки 389–448

```
391 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
392 Ветка препроцессора — #if WITH_EDITOR
393   Если (!ULevelInstanceSubsystem::CheckForLoop(LevelInstance))
395     Вызывает UE_LOGF(LogLevelInstance, Error, "Failed to load LevelInstance Actor '%ls' because that would cause a loop. Run Map Check for more details.", *LevelInstanceActor->GetPathName())
396     Возвращает nullptr
399   Объявляет — FPackagePath WorldAssetPath;
400   Если (!FPackagePath::TryFromPackageName(LevelInstance->GetWorldAssetPackage(), WorldAssetPath) || !FPackageName::DoesPackageExist(WorldAssetPath))
402     Вызывает UE_LOGF(LogLevelInstance, Error, "Failed to load LevelInstance Actor '%ls' because it refers to an invalid package ('%ls'). Run Map Check for more details.", *LevelInstanceActor->GetPathName(), *LevelInstance->GetWorldAsset().GetLongPackageName())
403     Возвращает nullptr
407 Объявляет — bool bOutSuccess = false;
409 Объявляет — const FString ShortPackageName = FPackageName::GetShortName(LevelInstance->GetWorldAsset().GetLongPackageName());
412 Объявляет — const FString Suffix = FString::Printf(TEXT("%s_LevelInstance_%016llx_%d"), *ShortPackageName, LevelInstance->GetLevelInstanceID().GetHash(), LevelInstanceActor->GetWorld()->IsGameWorld() ? 1 : 0);
414 Объявляет — UWorld* World = LevelInstanceActor->GetWorld();
416 Объявляет — FLoadLevelInstanceParams Params(World, LevelInstance->GetWorldAssetPackage(), LevelInstanceActor->GetActorTransform());
417 Записывает в Params.OptionalLevelNameOverride значение &Suffix
418 Записывает в Params.OptionalLevelStreamingClass значение LevelInstance->GetLevelStreamingClass()
419 Записывает в Params.bLoadAsTempPackage значение true
420 Ветка препроцессора — #if WITH_EDITOR
421   Записывает в Params.EditorPathOwner значение LevelInstanceActor
424 Если (World->IsGameWorld())
426   Записывает в Params.bInitiallyVisible значение LevelInstance->IsInitiallyVisible()
427   Записывает в Params.bAllowReuseExitingLevelStreaming значение true
430 Объявляет — const FString LevelInstancePackageName = ULevelStreamingDynamic::GetLevelInstancePackageName(Params);
432 Объявляет — ULevelStreamingLevelInstance* LevelStreaming = Cast<ULevelStreamingLevelInstance>(ULevelStreamingDynamic::LoadLevelInstance(Params, bOutSuccess));
433 Если (bOutSuccess)
435   Записывает в LevelStreaming->LevelInstanceID значение LevelInstance->GetLevelInstanceID()
436   Записывает в LevelStreaming->LevelColor значение FLinearColor::MakeRandomSeededColor(GetTypeHash(LevelInstance->GetLevelInstanceID()))
438   Ветка препроцессора — #if WITH_EDITOR
439     Если (!World->IsGameWorld())
441       Вызывает GEngine->BlockTillLevelStreamingCompleted(LevelInstanceActor->GetWorld())
444   Возвращает LevelStreaming
447 Возвращает nullptr
```

<a id="sym-1331706"></a>

## ULevelStreamingLevelInstance::OnCurrentStateChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 451 · function

```
void ULevelStreamingLevelInstance::OnCurrentStateChanged(ELevelStreamingState InPrevState,ELevelStreamingState InNewState)
```

AST · строки 451–487

```
453 Вызывает Super::OnCurrentStateChanged(InPrevState, InNewState)
454 Если (InNewState == ELevelStreamingState::LoadedVisible && IsEditorWorldMode())
456   Объявляет — ILevelInstanceInterface* LevelInstance = GetLevelInstance();
458   Объявляет — ULevel* Level = GetLoadedLevel();
459   Вызывает check(GetLevelStreamingState() == ELevelStreamingState::LoadedVisible)
462   Вызывает FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional(Level->GetPackage())
464   Вызывает ForEachObjectWithOuter(Level, [](UObject* InObject) { if (InObject && InObject->IsPackageExternal()) { FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional(InObject->GetPackage()); } }, EGetObjectsFlags::IncludeNestedObjects)
473   Вызывает check(Level->bAlreadyMovedActors)
474   Вызывает ApplyPropertyOverrides(Level->Actors, true, EApplyPropertieOverrideType::PostConstruction)
477   Вызывает Level->OnLoadedActorAddedToLevelPostEvent.AddUObject(this, &ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPostEvent)
478   Вызывает Level->OnLoadedActorRemovedFromLevelPreEvent.AddUObject(this, &ULevelStreamingLevelInstance::OnLoadedActorsRemovedFromLevelPostEvent)
481   Записывает в LevelInstanceEditorInstanceActor значение ALevelInstanceEditorInstanceActor::Create(LevelInstance, Level)
484   Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
485   Вызывает LevelInstanceActor->PushLevelInstanceEditingStateToProxies(LevelInstanceActor->IsInEditLevelInstanceHierarchy())
```

<a id="sym-1331707"></a>

## ULevelStreamingLevelInstance::OnCurrentStateChanged::__anonaf148ee30402

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 465 · function

```
ULevelStreamingLevelInstance::OnCurrentStateChanged::__anonaf148ee30402(UObject* InObject)
```

Лямбда AST · строки 465–470

```
464 Захват лямбды — []
466 Если (InObject && InObject->IsPackageExternal())
468   Вызывает FLevelInstanceLevelStreamingUtils::MarkObjectsInPackageAsTransientAndNonTransactional(InObject->GetPackage())
```

<a id="sym-1331708"></a>

## ULevelStreamingLevelInstance::UnloadInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 490 · function

```
void ULevelStreamingLevelInstance::UnloadInstance(ULevelStreamingLevelInstance * LevelStreaming)
```

AST с фрагментами · строки 490–531

```
492 Ветка препроцессора — #if WITH_EDITOR
493   Если (LevelStreaming->IsEditorWorldMode())
495     Объявляет — ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel();
496     Вызывает LoadedLevel->OnLoadedActorAddedToLevelPreEvent.RemoveAll(LevelStreaming)
497     Вызывает LoadedLevel->OnLoadedActorAddedToLevelPostEvent.RemoveAll(LevelStreaming)
498     Вызывает LoadedLevel->OnLoadedActorRemovedFromLevelPreEvent.RemoveAll(LevelStreaming)
499     Вызывает LevelStreaming->LevelInstanceEditorInstanceActor.Reset()
501     Если (UWorldPartition* OuterWorldPartition = LoadedLevel->GetWorldPartition())
503       Вызывает OuterWorldPartition->OnActorReplacedEvent.RemoveAll(LevelStreaming)
507     Объявляет — UWorld* OuterWorld = LoadedLevel->GetTypedOuter<UWorld>();
508     Объявляет — bool bResetTrans = false;
509     Вызывает ForEachObjectWithOuterBreakable(OuterWorld, [&bResetTrans](UObject* Obj) { if(Obj->HasAnyFlags(RF_Transactional)) { bResetTrans = true; UE_LOGF(LogLevelInstance, Warning, "Found RF_Transactional object '%ls' while unloading Level Instance.", *Obj->GetPathName()); return false; } return true; }, EGetObjectsFlags::IncludeNestedObjects)
520     Вызывает LevelStreaming->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>()->RemoveLevelsFromWorld({ LevelStreaming->GetLoadedLevel() }, bResetTrans)
522   Фрагмент с неоднозначным синтаксисом — else
524 Если (LevelStreaming->GetWorld()->IsGameWorld())
526   Вызывает LevelStreaming->SetShouldBeLoaded(false)
527   Вызывает LevelStreaming->SetShouldBeVisible(false)
528   Вызывает LevelStreaming->SetIsRequestingUnloadAndRemoval(true)
```

<a id="sym-1331709"></a>

## ULevelStreamingLevelInstance::UnloadInstance::__anonaf148ee30502

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 510 · function

```
ULevelStreamingLevelInstance::UnloadInstance::__anonaf148ee30502(UObject* Obj)
```

Лямбда AST · строки 510–518

```
509 Захват лямбды — [&bResetTrans]
511 Если (Obj->HasAnyFlags(RF_Transactional))
513   Записывает в bResetTrans значение true
514   Вызывает UE_LOGF(LogLevelInstance, Warning, "Found RF_Transactional object '%ls' while unloading Level Instance.", *Obj->GetPathName())
515   Возвращает false
517 Возвращает true
```

<a id="sym-1331710"></a>

## ULevelStreamingLevelInstance::OnLevelLoadedChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceLevelStreaming.cpp, строка 533 · function

```
void ULevelStreamingLevelInstance::OnLevelLoadedChanged(ULevel * InLevel)
```

AST · строки 533–596

```
535 Вызывает Super::OnLevelLoadedChanged(InLevel)
537 Если (ULevel* NewLoadedLevel = GetLoadedLevel())
539   Ветка препроцессора — #if WITH_EDITOR
540     Если (IsEditorWorldMode())
542       Вызывает InitializeActors(InLevel->Actors)
543       Вызывает ApplyPropertyOverrides(InLevel->Actors, false, EApplyPropertieOverrideType::PreConstruction)
544       Вызывает NewLoadedLevel->OnLoadedActorAddedToLevelPreEvent.AddUObject(this, &ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPreEvent)
547   Вызывает check(InLevel == NewLoadedLevel)
548   Если (!NewLoadedLevel->bAlreadyMovedActors)
550     Объявляет — AWorldSettings* WorldSettings = NewLoadedLevel->GetWorldSettings();
551     Вызывает check(WorldSettings)
552     Записывает в LevelTransform значение FTransform(WorldSettings->LevelInstancePivotOffset) * LevelTransform
555   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
557     Вызывает LevelInstanceSubsystem->RegisterLoadedLevelStreamingLevelInstance(this)
559     Ветка препроцессора — #if WITH_EDITOR
560       Если (UWorldPartition* OuterWorldPartition = NewLoadedLevel->GetWorldPartition())
562         Вызывает check(!OuterWorldPartition->IsInitialized())
566         Если (IsEditorWorldMode())
568           Вызывает OuterWorldPartition->OnActorDescContainerInstancePreInitialize.BindUObject(this, &ULevelStreamingLevelInstance::OnPreInitializeContainerInstance)
569           Вызывает OuterWorldPartition->SetContainerInstanceClass(ULevelInstanceContainerInstance::StaticClass())
570           Вызывает OuterWorldPartition->OnActorReplacedEvent.AddUObject(this, &ULevelStreamingLevelInstance::OnActorReplacedEvent)
573         Если (!GetWorld()->IsGameWorld())
575           Если (UWorldPartition* OwningWorldPartition = GetWorld()->GetWorldPartition(); OwningWorldPartition && OwningWorldPartition->IsStreamingEnabled())
577             Если (GDisableLevelInstanceEditorPartialLoading)
579               Записывает в OuterWorldPartition->bOverrideEnableStreamingInEditor значение false
581             Иначе
581               Если (ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetLevelInstance(LevelInstanceID))
583                 Записывает в OuterWorldPartition->bOverrideEnableStreamingInEditor значение LevelInstance->SupportsPartialEditorLoading()
586           Иначе
589             Записывает в OuterWorldPartition->bOverrideEnableStreamingInEditor значение false
```

<a id="sym-1331711"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLevelInstance,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1331712"></a>

## FLevelInstancePropertyOverrideUtils::GetEmptyArchiveSize

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 30 · function

```
int32 FLevelInstancePropertyOverrideUtils::GetEmptyArchiveSize()
```

AST · строки 30–49

```
33 Объявляет — auto GetSizeOfEmptyArchive = []() -> int32 { const UObject* DummyObject = GetDefault<UObject>(); TArray<uint8> Payload; FWorldPartitionPropertyOverrideWriter Writer(Payload); FPropertyOverrideReferenceTable ReferenceTable; FWorldPartitionPropertyOverrideArchive Archive(Writer, ReferenceTable); UClass* Class = DummyObject->GetClass(); // By serializing the component with itself as its defaults we guarantee that no properties will be written out Class->SerializeTaggedProperties(Archive, (uint8*)DummyObject, Class, (uint8*)DummyObject); return Payload.Num(); };
47 Объявляет — static int32 SizeOfEmptyArchive = GetSizeOfEmptyArchive();
48 Возвращает SizeOfEmptyArchive
```

<a id="sym-1331713"></a>

## FLevelInstancePropertyOverrideUtils::GetEmptyArchiveSize::__anon2d2018060102

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 34 · function

```
int32 FLevelInstancePropertyOverrideUtils::GetEmptyArchiveSize::__anon2d2018060102()
```

Лямбда AST · строки 34–46

```
33 Захват лямбды — []
35 Объявляет — const UObject* DummyObject = GetDefault<UObject>();
36 Объявляет — TArray<uint8> Payload;
37 Объявляет — FWorldPartitionPropertyOverrideWriter Writer(Payload);
38 Объявляет — FPropertyOverrideReferenceTable ReferenceTable;
39 Объявляет — FWorldPartitionPropertyOverrideArchive Archive(Writer, ReferenceTable);
40 Объявляет — UClass* Class = DummyObject->GetClass();
43 Вызывает Class->SerializeTaggedProperties(Archive, (uint8*)DummyObject, Class, (uint8*)DummyObject)
45 Возвращает Payload.Num()
```

<a id="sym-1331714"></a>

## ULevelInstancePropertyOverrideAsset::PruneStaleActorOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 52 · function

```
void ULevelInstancePropertyOverrideAsset::PruneStaleActorOverrides(const FActorContainerPath & InContainerPath,const TMap<FGuid,TSharedPtr<FWorldPartitionActorDesc>> & InActorDescs)
```

AST · строки 52–69

```
55 Если (FContainerPropertyOverride* ContainerOverride = PropertyOverridesPerContainer.Find(InContainerPath))
57   Цикл — for (TMap<FGuid, FActorPropertyOverride>::TIterator It = ContainerOverride->ActorOverrides.CreateIterator(); It; ++It)
59     Если (!InActorDescs.Contains(It.Key()))
61       Вызывает It.RemoveCurrent()
64   Если (ContainerOverride->ActorOverrides.IsEmpty())
66     Вызывает PropertyOverridesPerContainer.Remove(InContainerPath)
```

<a id="sym-1331715"></a>

## ULevelInstancePropertyOverrideAsset::SerializeActorPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 71 · function

```
bool ULevelInstancePropertyOverrideAsset::SerializeActorPropertyOverrides(ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreaming,AActor * InActor,bool bForReset,FActorPropertyOverride & OutActorPropertyOverrides,const TMap<UObject *,UObject * > * InInstanceToArchetypeMap,const TMap<UObject *,UObject * > * InArchetypeToInstanceMap)
```

AST с фрагментами · строки 71–153

```
73 Объявляет — AActor* ActorArchetype = Cast<AActor>(InLevelStreaming->GetArchetypeForObject(InActor));
74 Вызывает check(ActorArchetype->GetTypedOuter<ULevel>() == InLevelStreaming->GetArchetypeLevel())
77 Объявляет — TArray<UObject*> Objects;
78 Вызывает GetObjectsWithOuter(InActor, Objects, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
80 Вызывает Objects.Add(InActor)
83 Записывает в OutActorPropertyOverrides.ReferenceTable значение FPropertyOverrideReferenceTable()
88 Объявляет — const bool bReplaceInternalReferences = !bForReset && InInstanceToArchetypeMap && InInstanceToArchetypeMap->Num() > 0 && InArchetypeToInstanceMap && InArchetypeToInstanceMap->Num() > 0;
92 Объявляет — FString ArchetypeSourceWorldPath, ArchetypeRemappedWorldPath;
93 Если (bReplaceInternalReferences)
95   Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceAr(InActor, *InInstanceToArchetypeMap, EArchiveReplaceObjectFlags::IgnoreOuterRef | EArchiveReplaceObjectFlags::IgnoreArchetypeRef);
98   Вызывает InLevelStreaming->ArchetypeWorld->GetSoftObjectPathMapping(ArchetypeSourceWorldPath, ArchetypeRemappedWorldPath)
100 Операция — ON_SCOPE_EXIT { if (bReplaceInternalReferences) { // Restore paths FArchiveReplaceObjectRef<UObject> RestoreAr(InActor, *InArchetypeToInstanceMap, EArchiveReplaceObjectFlags::IgnoreOuterRef | EArchiveReplaceObjectFlags::IgnoreArchetypeRef); } }
110 Объявляет — TArray<uint8> Payload;
112 Объявляет — const FString ActorName = InActor->GetName();
113 Перебор — for (UObject* Object : Objects)
115   Вызывает Payload.Reset()
116   Объявляет — FWorldPartitionPropertyOverrideWriter Writer(Payload);
117   Объявляет — FWorldPartitionPropertyOverrideArchive Archive(Writer, OutActorPropertyOverrides.ReferenceTable, &InLevelStreaming->ObjectReferences);
118   Если (!ArchetypeRemappedWorldPath.IsEmpty())
120     Вызывает Archive.SetInstancingContext(ArchetypeRemappedWorldPath, ArchetypeSourceWorldPath)
122   Объявляет — UObject* Archetype = InLevelStreaming->GetArchetypeForObject(Object);
123   Если (Archetype->GetTypedOuter<ULevel>() == InLevelStreaming->GetArchetypeLevel())
125     Объявляет — uint8* ToSerialize = bForReset ? (uint8*)Archetype : (uint8*)Object;
126     Объявляет — uint8* Default = bForReset ? (uint8*)Object : (uint8*)Archetype;
127     Вызывает Object->GetClass()->SerializeTaggedProperties(Archive, ToSerialize, Object->GetClass(), Default)
129     Если (Payload.Num() != FLevelInstancePropertyOverrideUtils::GetEmptyArchiveSize())
131       Объявляет — const FString ObjectSubPathString = FSoftObjectPath(Object).GetSubPathString();
132       Объявляет — const int32 IndexOfActorName = ObjectSubPathString.Find(ActorName);
133       Объявляет — const FString SubObjectPathString = ObjectSubPathString.Mid(IndexOfActorName + ActorName.Len() + 1);
135       Объявляет — FSubObjectPropertyOverride& SubObjectOverride = OutActorPropertyOverrides.SubObjectOverrides.Add(SubObjectPathString);
136       Записывает в SubObjectOverride.SerializedTaggedProperties значение MoveTemp(Payload)
139   Иначе
141     Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to find Property Override Archetype for: %ls", *Object->GetPathName())
145 Если (!OutActorPropertyOverrides.SubObjectOverrides.IsEmpty())
148   Записывает в OutActorPropertyOverrides.Actor значение InActor
149   Возвращает true
152 Возвращает false
```

<a id="sym-1331716"></a>

## ULevelInstancePropertyOverrideAsset::GetSourceAssetPtr

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 155 · function

```
TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> ULevelInstancePropertyOverrideAsset::GetSourceAssetPtr() const
```

AST · строки 155–171

```
158 Если (UWorld* OuterWorld = GetTypedOuter<UWorld>())
160   Объявляет — FString SourceWorldPath;
161   Объявляет — FString RemappedWorldPath;
162   Если (OuterWorld->GetSoftObjectPathMapping(SourceWorldPath, RemappedWorldPath))
164     Объявляет — FSoftObjectPath SoftObjectPath(this);
165     Вызывает SoftObjectPath.SetPath(FTopLevelAssetPath(SourceWorldPath), SoftObjectPath.GetSubPathString())
166     Возвращает TSoftObjectPtr<ULevelInstancePropertyOverrideAsset>(SoftObjectPath)
170 Возвращает TSoftObjectPtr<ULevelInstancePropertyOverrideAsset>(const_cast<ULevelInstancePropertyOverrideAsset*>(this))
```

<a id="sym-1331717"></a>

## ULevelInstancePropertyOverrideAsset::GetContainerPropertyOverridePath

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 173 · function

```
FActorContainerPath ULevelInstancePropertyOverrideAsset::GetContainerPropertyOverridePath(ILevelInstanceInterface * InParent,ILevelInstanceInterface * InChild)
```

AST · строки 173–202

```
175 Если (InParent == InChild)
177   Возвращает FActorContainerPath()
180 Объявляет — AActor* ChildActor = CastChecked<AActor>(InChild);
181 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(ChildActor->GetWorld());
182 Вызывает check(LevelInstanceSubsystem)
184 Объявляет — FActorContainerPath ContainerPath;
185 Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestorsAndSelf(ChildActor, [InParent, &ContainerPath](const ILevelInstanceInterface* InLevelInstance) { // Ignore top level parent as the path needs to be relative to it if(InParent == InLevelInstance) { return false; } const AActor* LevelInstanceActor = CastChecked<AActor>(InLevelInstance); ContainerPath.ContainerGuids.Add(LevelInstanceActor->GetActorGuid()); return true; })
199 Вызывает Algo::Reverse(ContainerPath.ContainerGuids)
201 Возвращает ContainerPath
```

<a id="sym-1331718"></a>

## ULevelInstancePropertyOverrideAsset::GetContainerPropertyOverridePath::__anon2d2018060202

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 186 · function

```
ULevelInstancePropertyOverrideAsset::GetContainerPropertyOverridePath::__anon2d2018060202(const ILevelInstanceInterface* InLevelInstance)
```

Лямбда AST · строки 186–196

```
185 Захват лямбды — [InParent, &ContainerPath]
188 Если (InParent == InLevelInstance)
190   Возвращает false
193 Объявляет — const AActor* LevelInstanceActor = CastChecked<AActor>(InLevelInstance);
194 Вызывает ContainerPath.ContainerGuids.Add(LevelInstanceActor->GetActorGuid())
195 Возвращает true
```

<a id="sym-1331719"></a>

## ULevelInstancePropertyOverrideAsset::ResetPropertyOverridesForActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 204 · function

```
void ULevelInstancePropertyOverrideAsset::ResetPropertyOverridesForActor(ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreaming,AActor * InActor)
```

AST · строки 204–256

```
206 Вызывает check(InActor->GetExternalPackage())
207 Вызывает check(InActor->GetLevel()->bAlreadyMovedActors)
209 Объявляет — auto ApplyTransform = [](AActor* InActor, const FTransform& InTransform, bool bDoPostEditMove) { FLevelUtils::FApplyLevelTransformParams TransformParams(InActor->GetLevel(), InTransform); TransformParams.Actor = InActor; TransformParams.bDoPostEditMove = bDoPostEditMove; TransformParams.bSetRelativeTransformDirectly = true; FLevelUtils::ApplyLevelTransform(TransformParams); };
218 Объявляет — const bool bPackageDirty = InActor->GetExternalPackage()->IsDirty();
220 Вызывает InActor->Modify(false)
221 Если (USceneComponent* RootComponent = InActor->GetRootComponent())
223   Вызывает RootComponent->Modify(false)
226 Объявляет — const FTransform InverseTransform = InLevelStreaming->LevelTransform.Inverse();
227 Вызывает ApplyTransform(InActor, InverseTransform, false)
228 Вызывает ApplyTransform(Cast<AActor>(InLevelStreaming->GetArchetypeForObject(InActor)), InverseTransform, false)
230 Объявляет — bool bResetProperties = false;
233 Объявляет — FActorPropertyOverride ActorOverride;
234 Если (SerializeActorPropertyOverrides(InLevelStreaming, InActor, /*bForReset=*/true, ActorOverride))
237   Вызывает ApplyPropertyOverrides(&ActorOverride, InActor, false)
238   Вызывает ApplyPropertyOverrides(&ActorOverride, InActor, true)
239   Записывает в bResetProperties значение true
243 Вызывает ApplyTransform(InActor, InLevelStreaming->LevelTransform, bResetProperties)
244 Вызывает ApplyTransform(Cast<AActor>(InLevelStreaming->GetArchetypeForObject(InActor)), InLevelStreaming->LevelTransform, bResetProperties)
246 Если (bResetProperties)
248   Вызывает InActor->PostEditChange()
251   Вызывает InActor->GetExternalPackage()->SetDirtyFlag(!bPackageDirty)
254   Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1331720"></a>

## ULevelInstancePropertyOverrideAsset::ResetPropertyOverridesForActor::__anon2d2018060302

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 210 · function

```
ULevelInstancePropertyOverrideAsset::ResetPropertyOverridesForActor::__anon2d2018060302(AActor* InActor, const FTransform& InTransform, bool bDoPostEditMove)
```

Лямбда AST · строки 210–216

```
209 Захват лямбды — []
211 Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(InActor->GetLevel(), InTransform);
212 Записывает в TransformParams.Actor значение InActor
213 Записывает в TransformParams.bDoPostEditMove значение bDoPostEditMove
214 Записывает в TransformParams.bSetRelativeTransformDirectly значение true
215 Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
```

<a id="sym-1331721"></a>

## ULevelInstancePropertyOverrideAsset::SerializePropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 258 · function

```
void ULevelInstancePropertyOverrideAsset::SerializePropertyOverrides(ILevelInstanceInterface * InLevelInstanceOverrideOwner,ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreaming)
```

AST · строки 258–348

```
260 Вызывает check(InLevelInstanceOverrideOwner)
262 Объявляет — FActorContainerPath ContainerPath = GetContainerPropertyOverridePath(InLevelInstanceOverrideOwner, InLevelStreaming->GetLevelInstance());
264 Если (ULevel* LoadedLevel = InLevelStreaming->GetLoadedLevel())
266   Объявляет — bool bFirstActor = true;
267   Объявляет — FString ContainerString;
269   Объявляет — auto ApplyTransform = [](AActor* InActor, const FTransform& InTransform) { FLevelUtils::FApplyLevelTransformParams TransformParams(InActor->GetLevel(), InTransform); TransformParams.Actor = InActor; TransformParams.bDoPostEditMove = false; TransformParams.bSetRelativeTransformDirectly = true; FLevelUtils::ApplyLevelTransform(TransformParams); };
278   Вызывает PropertyOverridesPerContainer.Remove(ContainerPath)
280   Объявляет — const FTransform InverseTransform = InLevelStreaming->LevelTransform.Inverse();
285   Объявляет — TMap<UObject*, UObject*> InstanceToArchetypeMap;
286   Объявляет — TMap<UObject*, UObject*> ArchetypeToInstanceMap;
287   Объявляет — ULevel* ArchetypeLevel = InLevelStreaming->GetArchetypeLevel();
288   Перебор — for (AActor* Actor : LoadedLevel->Actors)
290     Если (IsValid(Actor))
292       Если (UObject* ActorArchetype = InLevelStreaming->GetArchetypeForObject(Actor))
294         Если (ActorArchetype->GetTypedOuter<ULevel>() == ArchetypeLevel)
296           Вызывает InstanceToArchetypeMap.Add(Actor, ActorArchetype)
297           Вызывает ArchetypeToInstanceMap.Add(ActorArchetype, Actor)
299           Объявляет — TArray<UObject*> SubObjects;
300           Вызывает GetObjectsWithOuter(Actor, SubObjects, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
301           Перебор — for (UObject* SubObj : SubObjects)
303             Если (UObject* SubArchetype = InLevelStreaming->GetArchetypeForObject(SubObj))
305               Если (SubArchetype->GetTypedOuter<ULevel>() == ArchetypeLevel)
307                 Вызывает InstanceToArchetypeMap.Add(SubObj, SubArchetype)
308                 Вызывает ArchetypeToInstanceMap.Add(SubArchetype, SubObj)
317   Перебор — for (AActor* Actor : LoadedLevel->Actors)
319     Если (IsValid(Actor))
321       Если (AActor* ArchetypeActor = Cast<AActor>(InLevelStreaming->GetArchetypeForObject(Actor)); ArchetypeActor && ArchetypeActor->GetLevel() == InLevelStreaming->GetArchetypeLevel())
323         Вызывает check(Actor->GetLevel()->bAlreadyMovedActors)
326         Вызывает ApplyTransform(Actor, InverseTransform)
327         Вызывает ApplyTransform(ArchetypeActor, InverseTransform)
330         Объявляет — FActorPropertyOverride OutActorPropertyOverride;
331         Если (SerializeActorPropertyOverrides(InLevelStreaming, Actor, /*bForReset=*/false, OutActorPropertyOverride, &InstanceToArchetypeMap, &ArchetypeToInstanceMap))
333           Объявляет — FContainerPropertyOverride& ContainerOverride = PropertyOverridesPerContainer.FindOrAdd(ContainerPath);
334           Объявляет — FActorPropertyOverride& ActorOverride = ContainerOverride.ActorOverrides.Add(Actor->GetActorGuid(), MoveTemp(OutActorPropertyOverride));
338         Вызывает ApplyTransform(Actor, InLevelStreaming->LevelTransform)
339         Вызывает ApplyTransform(ArchetypeActor, InLevelStreaming->LevelTransform)
341       Иначе
343         Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to find Property Override Archetype for: %ls", *Actor->GetPathName())
```

<a id="sym-1331722"></a>

## ULevelInstancePropertyOverrideAsset::SerializePropertyOverrides::__anon2d2018060402

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverrideAsset.cpp, строка 270 · function

```
ULevelInstancePropertyOverrideAsset::SerializePropertyOverrides::__anon2d2018060402(AActor* InActor, const FTransform& InTransform)
```

Лямбда AST · строки 270–276

```
269 Захват лямбды — []
271 Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(InActor->GetLevel(), InTransform);
272 Записывает в TransformParams.Actor значение InActor
273 Записывает в TransformParams.bDoPostEditMove значение false
274 Записывает в TransformParams.bSetRelativeTransformDirectly значение true
275 Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
```

<a id="sym-1331723"></a>

## ULevelInstancePropertyOverridePolicy::ULevelInstancePropertyOverridePolicy

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverridePolicy.cpp, строка 7 · function

```
ULevelInstancePropertyOverridePolicy::ULevelInstancePropertyOverridePolicy(FVTableHelper & Helper)
```

AST · строки 7–10

```
8 Инициализирует — : Super(Helper)
9 Пустое тело функции.
```

<a id="sym-1331724"></a>

## ULevelInstancePropertyOverridePolicy::CanOverrideProperty

Source/Runtime/Engine/Private/LevelInstance/LevelInstancePropertyOverridePolicy.cpp, строка 16 · function

```
bool ULevelInstancePropertyOverridePolicy::CanOverrideProperty(const FProperty * InProperty) const
```

AST · строки 16–42

```
19 Объявляет — const FProperty* PropertyToCheck = InProperty;
20 Объявляет — const bool bIsInsideContainerProperty = PropertyToCheck->GetOwner<FArrayProperty>() || PropertyToCheck->GetOwner<FSetProperty>() || PropertyToCheck->GetOwner<FMapProperty>() || PropertyToCheck->GetOwner<FOptionalProperty>();
21 Если (bIsInsideContainerProperty)
23   Записывает в PropertyToCheck значение CastField<FProperty>(InProperty->Owner.ToField())
27 Если (PropertyToCheck->HasMetaData(TEXT("DisableLevelInstancePropertyOverride")))
29   Возвращает false
34 Если (PropertyToCheck->HasAnyPropertyFlags(CPF_Transient | CPF_EditConst) || PropertyToCheck->ContainsInstancedObjectProperty() || !PropertyToCheck->HasAnyPropertyFlags(CPF_Edit))
38   Возвращает false
41 Возвращает CanOverridePropertyImpl(InProperty)
```

<a id="sym-1331725"></a>

## ULevelInstanceSettings::ULevelInstanceSettings

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSettings.cpp, строка 12 · function

```
ULevelInstanceSettings::ULevelInstanceSettings()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1331726"></a>

## ULevelInstanceSettings::IsLevelInstancePropertyOverrideSettingEnabled

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSettings.cpp, строка 17 · function

```
bool ULevelInstanceSettings::IsLevelInstancePropertyOverrideSettingEnabled() const
```

AST · строки 17–20

```
19 Возвращает GetDefault<UEditorExperimentalSettings>()->bEnableLevelInstancePropertyOverrides
```

<a id="sym-1331727"></a>

## ULevelInstanceSettings::IsPropertyOverridePolicyDefined

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSettings.cpp, строка 22 · function

```
bool ULevelInstanceSettings::IsPropertyOverridePolicyDefined() const
```

AST · строки 22–25

```
24 Возвращает !!PropertyOverridePolicy
```

<a id="sym-1331728"></a>

## ULevelInstanceSettings::IsPropertyOverrideEnabled

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSettings.cpp, строка 27 · function

```
bool ULevelInstanceSettings::IsPropertyOverrideEnabled() const
```

AST · строки 27–30

```
29 Возвращает IsLevelInstancePropertyOverrideSettingEnabled() && IsPropertyOverridePolicyDefined()
```

<a id="sym-1331729"></a>

## ULevelInstanceSettings::IsLevelInstanceEditCompatibleWithLandscapeEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSettings.cpp, строка 32 · function

```
bool ULevelInstanceSettings::IsLevelInstanceEditCompatibleWithLandscapeEdit() const
```

AST · строки 32–35

```
34 Возвращает GetDefault<UEditorExperimentalSettings>()->bEnableLevelInstanceLandscapeEdit
```

<a id="sym-1331730"></a>

## ULevelInstanceSettings::UpdatePropertyOverridePolicy

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSettings.cpp, строка 37 · function

```
void ULevelInstanceSettings::UpdatePropertyOverridePolicy()
```

AST · строки 37–65

```
40 Если (PropertyOverridePolicy && PropertyOverridePolicy->GetClass()->GetPathName() == PropertyOverridePolicyClass)
42   Завершает вызов без значения
46 Если (PropertyOverridePolicyClass.IsEmpty())
48   Записывает в PropertyOverridePolicy значение nullptr
49   Вызывает UWorldPartitionSettings::Get()->SetPropertyOverridePolicy(nullptr)
51 Иначе
53   Объявляет — UClass* PropertyOverrideClassPtr = LoadClass<ULevelInstancePropertyOverridePolicy>(nullptr, *PropertyOverridePolicyClass, nullptr, LOAD_NoWarn);
54   Если (PropertyOverrideClassPtr)
56     Записывает в PropertyOverridePolicy значение NewObject<ULevelInstancePropertyOverridePolicy>(GetTransientPackage(), PropertyOverrideClassPtr, NAME_None)
57     Вызывает UWorldPartitionSettings::Get()->SetPropertyOverridePolicy(PropertyOverridePolicy)
59   Иначе
61     Записывает в PropertyOverridePolicy значение nullptr
62     Вызывает UWorldPartitionSettings::Get()->SetPropertyOverridePolicy(nullptr)
```

<a id="sym-1331731"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 66 · prototype

```
DEFINE_LOG_CATEGORY(LogLevelInstance)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1331732"></a>

## ULevelInstanceSubsystem::ULevelInstanceSubsystem

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 78 · function

```
ULevelInstanceSubsystem::ULevelInstanceSubsystem()
```

AST · строки 78–84

```
79 Инициализирует — : UWorldSubsystem() #if WITH_EDITOR , bIsCreatingLevelInstance(false) , bIsCommittingLevelInstance(false)
84 Пустое тело функции.
```

<a id="sym-1331733"></a>

## ULevelInstanceSubsystem::~ULevelInstanceSubsystem

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 86 · function

```
ULevelInstanceSubsystem::~ULevelInstanceSubsystem()
```

AST · строки 86–87

```
87 Пустое тело функции.
```

<a id="sym-1331734"></a>

## ULevelInstanceSubsystem::AddReferencedObjects

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 89 · function

```
void ULevelInstanceSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 89–101

```
91 Вызывает Super::AddReferencedObjects(InThis, Collector)
93 Объявляет — ULevelInstanceSubsystem* This = CastChecked<ULevelInstanceSubsystem>(InThis);
95 Ветка препроцессора — #if WITH_EDITORONLY_DATA
96   Если (This->LevelInstanceEdit)
98     Вызывает This->LevelInstanceEdit->AddReferencedObjects(Collector)
```

<a id="sym-1331735"></a>

## ULevelInstanceSubsystem::Initialize

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 103 · function

```
void ULevelInstanceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 103–123

```
105 Вызывает Super::Initialize(Collection)
107 Ветка препроцессора — #if WITH_EDITOR
109   Вызывает ULevelInstanceSettings::Get()->UpdatePropertyOverridePolicy()
111   Если (GEditor)
113     Объявляет — ILevelInstanceEditorModule& EditorModule = FModuleManager::LoadModuleChecked<ILevelInstanceEditorModule>("LevelInstanceEditor");
114     Вызывает EditorModule.OnExitEditorMode().AddUObject(this, &ULevelInstanceSubsystem::OnExitEditorMode)
115     Вызывает EditorModule.OnTryExitEditorMode().AddUObject(this, &ULevelInstanceSubsystem::OnTryExitEditorMode)
117     Вызывает FEditorDelegates::OnAssetsPreDelete.AddUObject(this, &ULevelInstanceSubsystem::OnAssetsPreDelete)
118     Вызывает FEditorDelegates::PreSaveWorldWithContext.AddUObject(this, &ULevelInstanceSubsystem::OnPreSaveWorldWithContext)
119     Вызывает FWorldDelegates::OnPreWorldRename.AddUObject(this, &ULevelInstanceSubsystem::OnPreWorldRename)
120     Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &ULevelInstanceSubsystem::OnWorldCleanup)
```

<a id="sym-1331736"></a>

## ULevelInstanceSubsystem::Deinitialize

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 125 · function

```
void ULevelInstanceSubsystem::Deinitialize()
```

AST · строки 125–139

```
127 Ветка препроцессора — #if WITH_EDITOR
128   Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
129   Вызывает FEditorDelegates::PreSaveWorldWithContext.RemoveAll(this)
130   Вызывает FWorldDelegates::OnPreWorldRename.RemoveAll(this)
131   Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
133   Если (ILevelInstanceEditorModule* EditorModule = FModuleManager::GetModulePtr<ILevelInstanceEditorModule>("LevelInstanceEditor"))
135     Вызывает EditorModule->OnExitEditorMode().RemoveAll(this)
136     Вызывает EditorModule->OnTryExitEditorMode().RemoveAll(this)
```

<a id="sym-1331737"></a>

## ULevelInstanceSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 141 · function

```
bool ULevelInstanceSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

AST · строки 141–144

```
143 Возвращает Super::DoesSupportWorldType(WorldType) || WorldType == EWorldType::EditorPreview || WorldType == EWorldType::Inactive
```

<a id="sym-1331738"></a>

## ULevelInstanceSubsystem::GetLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 146 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetLevelInstance(const FLevelInstanceID & LevelInstanceID) const
```

AST · строки 146–154

```
148 Если (ILevelInstanceInterface*const* LevelInstance = RegisteredLevelInstances.Find(LevelInstanceID))
150   Возвращает *LevelInstance
153 Возвращает nullptr
```

<a id="sym-1331739"></a>

## FLevelInstanceID::FLevelInstanceID

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 156 · function

```
FLevelInstanceID::FLevelInstanceID(ULevelInstanceSubsystem * LevelInstanceSubsystem,ILevelInstanceInterface * LevelInstance)
```

AST · строки 156–192

```
158 Объявляет — TArray<FGuid> Guids;
159 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
160 Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestorsAndSelf(LevelInstanceActor, [&Guids](const ILevelInstanceInterface* AncestorOrSelf) { Guids.Add(AncestorOrSelf->GetLevelInstanceGuid()); return true; })
165 Вызывает check(!Guids.IsEmpty())
167 Объявляет — uint64 TmpHash = 0;
169 Если (LevelInstanceActor->IsNameStableForNetworking())
171   Записывает в ActorName значение LevelInstanceActor->GetFName()
172   Объявляет — FString NameStr = ActorName.ToString();
173   Записывает в TmpHash значение CityHash64((const char*)*NameStr, NameStr.Len() * sizeof(TCHAR))
177   Если (UWorld* OuterWorld = LevelInstanceActor->GetTypedOuter<UWorld>(); OuterWorld && LevelInstanceActor->GetWorld()->IsGameWorld())
179     Записывает в PackageShortName значение UWorld::RemovePIEPrefix(FPackageName::GetShortName(OuterWorld->GetPackage()))
180     Записывает в TmpHash значение CityHash64WithSeed((const char*)*PackageShortName, PackageShortName.Len() * sizeof(TCHAR), TmpHash)
185 Записывает в ContainerID значение FActorContainerID()
186 Цикл — for (int32 GuidIndex = Guids.Num() - 1; GuidIndex >= 0; GuidIndex--)
188   Записывает в ContainerID значение FActorContainerID(ContainerID, Guids[GuidIndex])
191 Записывает в Hash значение CityHash64WithSeed((const char*)&ContainerID, sizeof(ContainerID), TmpHash)
```

<a id="sym-1331740"></a>

## FLevelInstanceID::FLevelInstanceID::__anoncad52e100102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 161 · function

```
FLevelInstanceID::FLevelInstanceID::__anoncad52e100102(const ILevelInstanceInterface* AncestorOrSelf)
```

Лямбда AST · строки 161–164

```
160 Захват лямбды — [&Guids]
162 Вызывает Guids.Add(AncestorOrSelf->GetLevelInstanceGuid())
163 Возвращает true
```

<a id="sym-1331741"></a>

## ULevelInstanceSubsystem::RegisterLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 194 · function

```
FLevelInstanceID ULevelInstanceSubsystem::RegisterLevelInstance(ILevelInstanceInterface * LevelInstance)
```

AST · строки 194–203

```
196 Объявляет — FLevelInstanceID LevelInstanceID(this, LevelInstance);
197 Вызывает check(LevelInstanceID.IsValid())
198 Объявляет — ILevelInstanceInterface*& Value = RegisteredLevelInstances.FindOrAdd(LevelInstanceID);
199 Вызывает check(GIsReinstancing || Value == nullptr || Value == LevelInstance)
200 Записывает в Value значение LevelInstance
202 Возвращает LevelInstanceID
```

<a id="sym-1331742"></a>

## ULevelInstanceSubsystem::UnregisterLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 205 · function

```
void ULevelInstanceSubsystem::UnregisterLevelInstance(ILevelInstanceInterface * LevelInstance)
```

AST · строки 205–208

```
207 Вызывает RegisteredLevelInstances.Remove(LevelInstance->GetLevelInstanceID())
```

<a id="sym-1331743"></a>

## ULevelInstanceSubsystem::RequestLoadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 210 · function

```
void ULevelInstanceSubsystem::RequestLoadLevelInstance(ILevelInstanceInterface * LevelInstance,bool bForce)
```

AST с фрагментами · строки 210–244

```
212 Вызывает check(LevelInstance && IsValidChecked(CastChecked<AActor>(LevelInstance)) && !CastChecked<AActor>(LevelInstance)->IsUnreachable())
213 Если (LevelInstance->IsWorldAssetValid())
215   Ветка препроцессора — #if WITH_EDITOR
216     Если (!IsEditingLevelInstance(LevelInstance) && !IsEditingLevelInstancePropertyOverrides(LevelInstance))
216       Операция — 
219   Вызывает LevelInstancesToUnload.Remove(LevelInstance->GetLevelInstanceID())
221   Если (IsLoading(LevelInstance))
223     Завершает вызов без значения
226   Объявляет — bool* bForcePtr = LevelInstancesToLoadOrUpdate.Find(LevelInstance);
229   Если (IsLoaded(LevelInstance) && !bForce && (bForcePtr == nullptr || !(*bForcePtr)))
231     Завершает вызов без значения
234   Если (bForcePtr != nullptr)
236     Обновляет *bForcePtr операцией |= с bForce
238   Иначе
240     Вызывает LevelInstancesToLoadOrUpdate.Add(LevelInstance, bForce)
```

<a id="sym-1331744"></a>

## ULevelInstanceSubsystem::RequestUnloadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 246 · function

```
void ULevelInstanceSubsystem::RequestUnloadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

AST · строки 246–256

```
248 Объявляет — const FLevelInstanceID& LevelInstanceID = LevelInstance->GetLevelInstanceID();
250 Если (LoadedLevelInstances.Contains(LevelInstanceID) || LoadingLevelInstances.Contains(LevelInstanceID))
253   Вызывает LevelInstancesToUnload.Add(LevelInstanceID)
255 Вызывает LevelInstancesToLoadOrUpdate.Remove(LevelInstance)
```

<a id="sym-1331745"></a>

## ULevelInstanceSubsystem::IsLoaded

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 258 · function

```
bool ULevelInstanceSubsystem::IsLoaded(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 258–261

```
260 Возвращает LevelInstance->HasValidLevelInstanceID() && LoadedLevelInstances.Contains(LevelInstance->GetLevelInstanceID())
```

<a id="sym-1331746"></a>

## ULevelInstanceSubsystem::IsLoading

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 263 · function

```
bool ULevelInstanceSubsystem::IsLoading(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 263–266

```
265 Возвращает LevelInstance->HasValidLevelInstanceID() && LoadingLevelInstances.Contains(LevelInstance->GetLevelInstanceID())
```

<a id="sym-1331747"></a>

## ULevelInstanceSubsystem::OnUpdateStreamingState

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 268 · function

```
void ULevelInstanceSubsystem::OnUpdateStreamingState()
```

AST · строки 268–297

```
270 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelInstanceSubsystem::UpdateStreamingState)
272 Если (!LevelInstancesToUnload.Num() && !LevelInstancesToLoadOrUpdate.Num())
274   Завершает вызов без значения
277 Ветка препроцессора — #if WITH_EDITOR
279   Если (GUndo)
281     Завершает вызов без значения
285 Вызывает UpdateStreamingStateInternal()
287 Ветка препроцессора — #if WITH_EDITOR
288   Если (!GetWorld()->IsGameWorld())
291     Цикл с условием — while (LevelInstancesToLoadOrUpdate.Num() || LevelInstancesToUnload.Num())
293       Вызывает UpdateStreamingStateInternal()
```

<a id="sym-1331748"></a>

## ULevelInstanceSubsystem::UpdateStreamingStateInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 299 · function

```
void ULevelInstanceSubsystem::UpdateStreamingStateInternal()
```

AST · строки 299–367

```
301 Ветка препроцессора — #if WITH_EDITOR
302   Объявляет — FScopedSlowTask SlowTask(LevelInstancesToUnload.Num() + LevelInstancesToLoadOrUpdate.Num() * 2, LOCTEXT("UpdatingLevelInstances", "Updating Level Instances..."), !GetWorld()->IsGameWorld() && !GetWorld()->GetIsInBlockTillLevelStreamingCompleted());
303   Вызывает SlowTask.MakeDialogDelayed(1.0f)
305   Вызывает check(!LevelsToRemoveScope)
306   Вызывает LevelsToRemoveScope.Reset(new FLevelsToRemoveScope(this))
309 Если (LevelInstancesToUnload.Num())
311   Объявляет — TSet<FLevelInstanceID> LevelInstancesToUnloadCopy(MoveTemp(LevelInstancesToUnload));
312   Перебор — for (const FLevelInstanceID& LevelInstanceID : LevelInstancesToUnloadCopy)
314     Ветка препроцессора — #if WITH_EDITOR
315       Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("UnloadingLevelInstance", "Unloading Level Instance"))
317     Если (LoadingLevelInstances.Contains(LevelInstanceID))
319       Вызывает LevelInstancesToUnload.Add(LevelInstanceID)
321     Иначе
323       Вызывает UnloadLevelInstance(LevelInstanceID)
328 Если (LevelInstancesToLoadOrUpdate.Num())
331   Объявляет — TMap<ILevelInstanceInterface*, bool> LevelInstancesToLoadOrUpdateCopy(MoveTemp(LevelInstancesToLoadOrUpdate));
332   Перебор — for (const TPair<ILevelInstanceInterface*, bool>& Pair : LevelInstancesToLoadOrUpdateCopy)
334     Ветка препроцессора — #if WITH_EDITOR
335       Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("UnloadingLevelInstance", "Unloading Level Instance"))
337     Объявляет — ILevelInstanceInterface* LevelInstance = Pair.Key;
338     Если (Pair.Value)
340       Вызывает UnloadLevelInstance(LevelInstance->GetLevelInstanceID())
344   Ветка препроцессора — #if WITH_EDITOR
345     Вызывает LevelsToRemoveScope.Reset()
346     Объявляет — double StartTime = FPlatformTime::Seconds();
348   Перебор — for (const TPair<ILevelInstanceInterface*, bool>& Pair : LevelInstancesToLoadOrUpdateCopy)
350     Ветка препроцессора — #if WITH_EDITOR
351       Вызывает SlowTask.EnterProgressFrame(1.f, FText::Format( LOCTEXT("LoadingLevelInstance", "Loading Level Instance {0}"), FText::FromString(FAssetToolsModule::GetModule().Get().GetUserFacingObjectPath(Pair.Key->GetWorldAsset().ToSoftObjectPath()))))
355     Вызывает LoadLevelInstance(Pair.Key)
357   Ветка препроцессора — #if WITH_EDITOR
358     Объявляет — double ElapsedTime = FPlatformTime::Seconds() - StartTime;
359     Вызывает UE_LOGF(LogLevelInstance, Log, "Loaded %ls levels in %ls seconds", *FText::AsNumber(LevelInstancesToLoadOrUpdateCopy.Num()).ToString(), *FText::AsNumber(ElapsedTime).ToString())
363 Ветка препроцессора — #if WITH_EDITOR
364   Вызывает LevelsToRemoveScope.Reset()
365   Вызывает IWorldPartitionActorLoaderInterface::RefreshLoadedState(true)
```

<a id="sym-1331749"></a>

## ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 369 · function

```
void ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstance(ULevelStreamingLevelInstance * LevelStreaming)
```

AST · строки 369–390

```
371 Объявляет — const FLevelInstanceID LevelInstanceID = LevelStreaming->GetLevelInstanceID();
372 Вызывает check(LoadingLevelInstances.Contains(LevelInstanceID))
373 Вызывает LoadingLevelInstances.Remove(LevelInstanceID)
374 Вызывает check(!LoadedLevelInstances.Contains(LevelInstanceID))
375 Объявляет — FLevelInstance& LevelInstanceEntry = LoadedLevelInstances.Add(LevelInstanceID);
376 Записывает в LevelInstanceEntry.LevelStreaming значение LevelStreaming
380 Если (ILevelInstanceInterface* LevelInstance = LevelStreaming->GetLevelInstance())
382   Вызывает check(LevelInstance->GetLevelInstanceID() == LevelInstanceID)
383   Вызывает LevelInstance->OnLevelInstanceLoaded()
385 Иначе
388   Вызывает check(LevelInstancesToUnload.Contains(LevelInstanceID))
```

<a id="sym-1331750"></a>

## ULevelInstanceSubsystem::GetLevelInstanceLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 392 · function

```
ULevel * ULevelInstanceSubsystem::GetLevelInstanceLevel(const ILevelInstanceInterface * LevelInstance) const
```

AST с фрагментами · строки 392–414

```
394 Если (LevelInstance->HasValidLevelInstanceID())
396   Ветка препроцессора — #if WITH_EDITOR
397     Если (const FLevelInstanceEdit* CurrentEdit = GetLevelInstanceEdit(LevelInstance))
399       Возвращает CurrentEdit->LevelStreaming->GetLoadedLevel()
401     Иначе
401       Если (const FPropertyOverrideEdit* CurrentPropertyOverrideEdit = GetLevelInstancePropertyOverrideEdit(LevelInstance))
403         Возвращает CurrentPropertyOverrideEdit->LevelStreaming->GetLoadedLevel()
405     Фрагмент с неоднозначным синтаксисом — else
407   Если (const FLevelInstance* LevelInstanceEntry = LoadedLevelInstances.Find(LevelInstance->GetLevelInstanceID()))
409     Возвращает LevelInstanceEntry->LevelStreaming->GetLoadedLevel()
413 Возвращает nullptr
```

<a id="sym-1331751"></a>

## ULevelInstanceSubsystem::OnAssetsPreDelete

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 418 · function

```
void ULevelInstanceSubsystem::OnAssetsPreDelete(const TArray<UObject * > & Objects)
```

AST · строки 418–434

```
420 Перебор — for (UObject* Object : Objects)
422   Если (IsValid(Object))
424     Если (UPackage* Package = Object->GetPackage())
426       Объявляет — TArray<ILevelInstanceInterface*> LevelInstances = GetLevelInstances(Package->GetLoadedPath().GetPackageName());
427       Перебор — for (ILevelInstanceInterface* LevelInstancePtr : LevelInstances)
429         Вызывает UnloadLevelInstance(LevelInstancePtr->GetLevelInstanceID())
```

<a id="sym-1331752"></a>

## ULevelInstanceSubsystem::OnPreSaveWorldWithContext

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 436 · function

```
void ULevelInstanceSubsystem::OnPreSaveWorldWithContext(UWorld * InWorld,FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 436–445

```
438 Если (!ObjectSaveContext.IsFromAutoSave() && !ObjectSaveContext.IsProceduralSave())
440   Если (const UPackage* WorldPackage = InWorld->GetPackage())
442     Вызывает ResetLoadersForWorldAssetInternal(WorldPackage->GetName())
```

<a id="sym-1331753"></a>

## ULevelInstanceSubsystem::OnPreWorldRename

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 447 · function

```
void ULevelInstanceSubsystem::OnPreWorldRename(UWorld * InWorld,const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags,bool & bShouldFailRename)
```

AST · строки 447–457

```
449 Объявляет — const bool bTestRename = (Flags & REN_Test) != 0;
450 Если (!bTestRename)
452   Если (const UPackage* WorldPackage = InWorld->GetPackage())
454     Вызывает ResetLoadersForWorldAssetInternal(WorldPackage->GetName())
```

<a id="sym-1331754"></a>

## ULevelInstanceSubsystem::OnWorldCleanup

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 459 · function

```
void ULevelInstanceSubsystem::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 459–498

```
461 Если (InWorld == GetWorld() && !InWorld->IsGameWorld() && bCleanupResources)
466   Объявляет — TArray<ULevelStreaming*> StreamingLevels;
467   Вызывает ForEachLevelStreaming([&StreamingLevels](ULevelStreaming* LevelStreaming) { if (ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel()) { // Avoid GC Leak by restoring OwningWorld to its original value (stop pointing to World being cleaned up) LoadedLevel->OwningWorld = LoadedLevel->GetTypedOuter<UWorld>(); // Level Streaming isn't going to be properly RemovedFromWorld so here we remove the annotation
				ULevelStreaming::RemoveLevelAnnotation(LoadedLevel);
				// Make sure Level can't be reused if world gets re-initialized through UWorld::ReInitWorld() // This will make sure that the Level Package and its OFPA actor packages get trashed so they can't get reused (ULevel::CleanupLevel) LoadedLevel->SetForceCantReuseUnloadedButStillAround(true); } StreamingLevels.Add(LevelStreaming); return true; })
483   Если (StreamingLevels.Num())
485     Вызывает InWorld->RemoveStreamingLevels(StreamingLevels)
488   Если (LevelInstanceEdit.IsValid())
490     Объявляет — ILevelInstanceInterface* LI = LevelInstanceEdit->GetLevelInstance();
491     Вызывает BroadcastOnLevelInstanceEditModeChanged(LI, ILevelInstanceEditorModule::ELevelInstanceEditMode::None)
494   Вызывает LoadedLevelInstances.Empty()
495   Вызывает LevelInstanceEdit.Reset()
496   Вызывает PropertyOverrideEdit.Reset()
```

<a id="sym-1331755"></a>

## ULevelInstanceSubsystem::OnWorldCleanup::__anoncad52e100202

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 468 · function

```
ULevelInstanceSubsystem::OnWorldCleanup::__anoncad52e100202(ULevelStreaming* LevelStreaming)
```

Лямбда AST · строки 468–481

```
467 Захват лямбды — [&StreamingLevels]
469 Если (ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel())
472   Записывает в LoadedLevel->OwningWorld значение LoadedLevel->GetTypedOuter<UWorld>()
474   Вызывает ULevelStreaming::RemoveLevelAnnotation(LoadedLevel)
477   Вызывает LoadedLevel->SetForceCantReuseUnloadedButStillAround(true)
479 Вызывает StreamingLevels.Add(LevelStreaming)
480 Возвращает true
```

<a id="sym-1331756"></a>

## ULevelInstanceSubsystem::ForEachLevelStreaming

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 500 · function

```
void ULevelInstanceSubsystem::ForEachLevelStreaming(TFunctionRef<bool (ULevelStreaming *)> Operation) const
```

AST · строки 500–520

```
503 Перебор — for (auto& [LevelInstanceID, LoadedLevelInstance] : LoadedLevelInstances)
505   Если (!Operation(LoadedLevelInstance.LevelStreaming))
507     Завершает вызов без значения
511 Если (LevelInstanceEdit)
513   Вызывает Operation(LevelInstanceEdit->LevelStreaming)
516 Если (PropertyOverrideEdit)
518   Вызывает Operation(PropertyOverrideEdit->LevelStreaming)
```

<a id="sym-1331757"></a>

## ULevelInstanceSubsystem::GetActorNameToSelectFromContext

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 522 · function

```
FString ULevelInstanceSubsystem::GetActorNameToSelectFromContext(const ILevelInstanceInterface * LevelInstance,const AActor * ContextActor,const FString & DefaultActorNameToSelect) const
```

AST · строки 522–542

```
524 Объявляет — FString ActorNameToSelect = DefaultActorNameToSelect;
525 Если (ContextActor)
527   Записывает в ActorNameToSelect значение ContextActor->GetName()
528   Вызывает ForEachLevelInstanceAncestorsAndSelf(ContextActor, [&ActorNameToSelect, LevelInstance](const ILevelInstanceInterface* AncestorLevelInstance) { // stop when we hit the LevelInstance we are about to edit if (AncestorLevelInstance == LevelInstance) { return false; } ActorNameToSelect = CastChecked<AActor>(AncestorLevelInstance)->GetName(); return true; })
541 Возвращает ActorNameToSelect
```

<a id="sym-1331758"></a>

## ULevelInstanceSubsystem::GetActorNameToSelectFromContext::__anoncad52e100302

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 529 · function

```
ULevelInstanceSubsystem::GetActorNameToSelectFromContext::__anoncad52e100302(const ILevelInstanceInterface* AncestorLevelInstance)
```

Лямбда AST · строки 529–538

```
528 Захват лямбды — [&ActorNameToSelect, LevelInstance]
531 Если (AncestorLevelInstance == LevelInstance)
533   Возвращает false
536 Записывает в ActorNameToSelect значение CastChecked<AActor>(AncestorLevelInstance)->GetName()
537 Возвращает true
```

<a id="sym-1331759"></a>

## ULevelInstanceSubsystem::SelectActorFromActorName

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 544 · function

```
void ULevelInstanceSubsystem::SelectActorFromActorName(ILevelInstanceInterface * LevelInstance,const FString & ActorName) const
```

AST · строки 544–561

```
547 Объявляет — AActor* ActorToSelect = nullptr;
548 Если (!ActorName.IsEmpty())
550   Записывает в ActorToSelect значение FindObject<AActor>(LevelInstance->GetLoadedLevel(), *ActorName)
554 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
555 Если (!ActorToSelect)
557   Записывает в ActorToSelect значение LevelInstanceActor
560 Вызывает GEditor->SelectActor(ActorToSelect, true, true)
```

<a id="sym-1331760"></a>

## ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstanceEditor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 564 · function

```
void ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstanceEditor(ULevelStreamingLevelInstanceEditor * LevelStreaming)
```

AST · строки 564–574

```
566 Если (!bIsCreatingLevelInstance)
568   Вызывает check(!LevelInstanceEdit.IsValid())
569   Объявляет — ILevelInstanceInterface* LevelInstance = LevelStreaming->GetLevelInstance();
570   Записывает в LevelInstanceEdit значение MakeUnique<FLevelInstanceEdit>(LevelStreaming, LevelInstance)
572   Вызывает BroadcastOnLevelInstanceEditModeChanged(LevelInstance, ILevelInstanceEditorModule::ELevelInstanceEditMode::Original)
```

<a id="sym-1331761"></a>

## ULevelInstanceSubsystem::LoadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 578 · function

```
void ULevelInstanceSubsystem::LoadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

AST · строки 578–615

```
580 Вызывает check(LevelInstance)
581 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
582 Если (IsLoaded(LevelInstance) || !IsValidChecked(LevelInstanceActor) || LevelInstanceActor->IsUnreachable() || !LevelInstance->IsWorldAssetValid())
584   Завершает вызов без значения
587 Если (!ensure(LevelInstance->HasValidLevelInstanceID()))
589   Завершает вызов без значения
592 Объявляет — const FLevelInstanceID& LevelInstanceID = LevelInstance->GetLevelInstanceID();
593 Вызывает check(!LoadedLevelInstances.Contains(LevelInstanceID))
594 Вызывает check(!LoadingLevelInstances.Contains(LevelInstanceID))
595 Вызывает LoadingLevelInstances.Add(LevelInstanceID)
597 Если (ULevelStreamingLevelInstance* LevelStreaming = ULevelStreamingLevelInstance::LoadInstance(LevelInstance))
599   Ветка препроцессора — #if WITH_EDITOR
600     Вызывает check(LevelInstanceActor->GetWorld()->IsGameWorld() || LoadedLevelInstances.Contains(LevelInstanceID))
603   Если (GetWorld()->IsGameWorld() && IsLoading(LevelInstance) && LevelStreaming->GetLoadedLevel())
606     Вызывает RegisterLoadedLevelStreamingLevelInstance(LevelStreaming)
607     Вызывает check(!IsLoading(LevelInstance))
608     Вызывает check(IsLoaded(LevelInstance))
611 Иначе
613   Вызывает LoadingLevelInstances.Remove(LevelInstanceID)
```

<a id="sym-1331762"></a>

## ULevelInstanceSubsystem::UnloadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 617 · function

```
void ULevelInstanceSubsystem::UnloadLevelInstance(const FLevelInstanceID & LevelInstanceID)
```

AST с фрагментами · строки 617–665

```
619 Если (GetWorld()->IsGameWorld())
621   Объявляет — FLevelInstance LoadedLevelInstance;
622   Если (LoadedLevelInstances.RemoveAndCopyValue(LevelInstanceID, LoadedLevelInstance))
624     Вызывает ULevelStreamingLevelInstance::UnloadInstance(LoadedLevelInstance.LevelStreaming)
627 Ветка препроцессора — #if WITH_EDITOR
628   Операция — else { // Create scope if it doesn't exist bool bReleaseScope = false
632   Если (!LevelsToRemoveScope)
634     Записывает в bReleaseScope значение true
635     Вызывает LevelsToRemoveScope.Reset(new FLevelsToRemoveScope(this))
638   Объявляет — FLevelInstance LoadedLevelInstance;
639   Если (LoadedLevelInstances.RemoveAndCopyValue(LevelInstanceID, LoadedLevelInstance))
641     Если (ULevel* LoadedLevel = LoadedLevelInstance.LevelStreaming->GetLoadedLevel())
643       Вызывает ForEachActorInLevel(LoadedLevel, [this](AActor* LevelActor) { if (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(LevelActor)) { // Make sure to remove from pending loads if we are unloading child can't be loaded LevelInstancesToLoadOrUpdate.Remove(LevelInstance); UnloadLevelInstance(LevelInstance->GetLevelInstanceID()); } return true; })
656     Вызывает ULevelStreamingLevelInstance::UnloadInstance(LoadedLevelInstance.LevelStreaming)
659   Если (bReleaseScope)
661     Вызывает LevelsToRemoveScope.Reset()
663   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1331763"></a>

## ULevelInstanceSubsystem::UnloadLevelInstance::__anoncad52e100402

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 644 · function

```
ULevelInstanceSubsystem::UnloadLevelInstance::__anoncad52e100402(AActor* LevelActor)
```

Лямбда AST · строки 644–653

```
643 Захват лямбды — [this]
645 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(LevelActor))
648   Вызывает LevelInstancesToLoadOrUpdate.Remove(LevelInstance)
650   Вызывает UnloadLevelInstance(LevelInstance->GetLevelInstanceID())
652 Возвращает true
```

<a id="sym-1331764"></a>

## ULevelInstanceSubsystem::ForEachActorInLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 667 · function

```
void ULevelInstanceSubsystem::ForEachActorInLevel(ULevel * Level,TFunctionRef<bool (AActor * LevelActor)> Operation) const
```

AST · строки 667–679

```
669 Перебор — for (AActor* LevelActor : Level->Actors)
671   Если (IsValid(LevelActor))
673     Если (!Operation(LevelActor))
675       Завершает вызов без значения
```

<a id="sym-1331765"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 681 · function

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf(AActor * Actor,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

AST · строки 681–692

```
683 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
685   Если (!Operation(LevelInstance))
687     Завершает вызов без значения
691 Вызывает ForEachLevelInstanceAncestors(Actor, Operation)
```

<a id="sym-1331766"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 694 · function

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf(const AActor * Actor,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

AST · строки 694–705

```
696 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
698   Если (!Operation(LevelInstance))
700     Завершает вызов без значения
704 Вызывает ForEachLevelInstanceAncestors(Actor, Operation)
```

<a id="sym-1331767"></a>

## ULevelInstanceSubsystem::GetLevelInstanceLevelStreaming

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 707 · function

```
ULevelStreamingLevelInstance * ULevelInstanceSubsystem::GetLevelInstanceLevelStreaming(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 707–718

```
709 Если (LevelInstance->HasValidLevelInstanceID())
711   Если (const FLevelInstance* LevelInstanceEntry = LoadedLevelInstances.Find(LevelInstance->GetLevelInstanceID()))
713     Возвращает LevelInstanceEntry->LevelStreaming
717 Возвращает nullptr
```

<a id="sym-1331768"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 720 · function

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestors(AActor * Actor,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

AST · строки 720–729

```
722 Объявляет — ILevelInstanceInterface* ParentLevelInstance = nullptr;
723 Тело цикла — do
725   Записывает в ParentLevelInstance значение GetOwningLevelInstance(Actor->GetLevel())
726   Записывает в Actor значение Cast<AActor>(ParentLevelInstance)
723 Условие продолжения — (ParentLevelInstance != nullptr && Operation(ParentLevelInstance))
```

<a id="sym-1331769"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 731 · function

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestors(const AActor * Actor,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

AST · строки 731–742

```
733 Объявляет — const ILevelInstanceInterface* ParentLevelInstance = nullptr;
734 Если (Actor)
736   Тело цикла — do
738     Записывает в ParentLevelInstance значение GetOwningLevelInstance(Actor->GetLevel())
739     Записывает в Actor значение Cast<AActor>(ParentLevelInstance)
736   Условие продолжения — (Actor != nullptr && Operation(ParentLevelInstance))
```

<a id="sym-1331770"></a>

## ULevelInstanceSubsystem::GetOwningLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 744 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetOwningLevelInstance(const ULevel * Level) const
```

AST · строки 744–773

```
746 Если (ULevelStreaming* BaseLevelStreaming = FLevelUtils::FindStreamingLevel(Level))
748   Ветка препроцессора — #if WITH_EDITOR
749     Если (ULevelStreamingLevelInstanceEditor* LevelStreamingEditor = Cast<ULevelStreamingLevelInstanceEditor>(BaseLevelStreaming))
751       Возвращает LevelStreamingEditor->GetLevelInstance()
753     Иначе
753       Если (ULevelStreamingLevelInstanceEditorPropertyOverride* LevelStreamingPropertyOverride = Cast<ULevelStreamingLevelInstanceEditorPropertyOverride>(BaseLevelStreaming))
755         Возвращает LevelStreamingPropertyOverride->GetLevelInstance()
758   Если (ULevelStreamingLevelInstance* LevelStreaming = Cast<ULevelStreamingLevelInstance>(BaseLevelStreaming))
760     Возвращает LevelStreaming->GetLevelInstance()
762   Иначе
762     Если (UWorldPartitionLevelStreamingDynamic* WorldPartitionLevelStreaming = Cast<UWorldPartitionLevelStreamingDynamic>(BaseLevelStreaming))
765       Если (UWorld* StreamingWorld = WorldPartitionLevelStreaming->GetStreamingWorld())
767         Возвращает GetOwningLevelInstance(StreamingWorld->PersistentLevel)
772 Возвращает nullptr
```

<a id="sym-1331771"></a>

## ULevelInstanceSubsystem::GetOwningLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 775 · function

```
ULevel * ULevelInstanceSubsystem::GetOwningLevel(const ULevel * Level,bool bFollowChainToNonLevelInstanceOwningLevel)
```

AST · строки 775–817

```
777 Объявляет — auto GetOwningLevelInternal = [] (const ULevel* ForLevel) -> ULevel* { if (ForLevel->GetWorld() != ForLevel->GetTypedOuter<UWorld>()) { if (ULevelStreaming* LevelStreaming = ULevelStreaming::FindStreamingLevel(ForLevel)) { if (ULevelStreamingLevelInstance* LevelInstanceStreaming = Cast<ULevelStreamingLevelInstance>(LevelStreaming)) { if (AActor* LevelActor = Cast<AActor>(LevelInstanceStreaming->GetLevelInstance())) { return LevelActor->GetLevel(); } } if (UWorldPartitionLevelStreamingDynamic* WPLevelStreaming = Cast<UWorldPartitionLevelStreamingDynamic>(LevelStreaming)) { if (UObject* WorldPartition = WPLevelStreaming->GetOuterWorldPartition().ResolveObject()) { return WorldPartition->GetTypedOuter<ULevel>(); } } } } return nullptr; };
804 Объявляет — const ULevel* OwningLevel = bFollowChainToNonLevelInstanceOwningLevel ? Level : nullptr;
805 Объявляет — const ULevel* CurrentLevel = Level;
807 Тело цикла — do
809   Записывает в CurrentLevel значение GetOwningLevelInternal(CurrentLevel)
810   Если (CurrentLevel)
812     Записывает в OwningLevel значение CurrentLevel
807 Условие продолжения — (CurrentLevel && bFollowChainToNonLevelInstanceOwningLevel)
816 Возвращает const_cast<ULevel*>(OwningLevel)
```

<a id="sym-1331772"></a>

## ULevelInstanceSubsystem::GetOwningLevel::__anoncad52e100502

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 778 · function

```
ULevel * ULevelInstanceSubsystem::GetOwningLevel::__anoncad52e100502(const ULevel* ForLevel)
```

Лямбда AST · строки 778–801

```
777 Захват лямбды — []
779 Если (ForLevel->GetWorld() != ForLevel->GetTypedOuter<UWorld>())
781   Если (ULevelStreaming* LevelStreaming = ULevelStreaming::FindStreamingLevel(ForLevel))
783     Если (ULevelStreamingLevelInstance* LevelInstanceStreaming = Cast<ULevelStreamingLevelInstance>(LevelStreaming))
785       Если (AActor* LevelActor = Cast<AActor>(LevelInstanceStreaming->GetLevelInstance()))
787         Возвращает LevelActor->GetLevel()
790     Если (UWorldPartitionLevelStreamingDynamic* WPLevelStreaming = Cast<UWorldPartitionLevelStreamingDynamic>(LevelStreaming))
792       Если (UObject* WorldPartition = WPLevelStreaming->GetOuterWorldPartition().ResolveObject())
794         Возвращает WorldPartition->GetTypedOuter<ULevel>()
800 Возвращает nullptr
```

<a id="sym-1331773"></a>

## ULevelInstanceSubsystem::ForEachActorInLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 820 · function

```
void ULevelInstanceSubsystem::ForEachActorInLevelInstance(const ILevelInstanceInterface * LevelInstance,TFunctionRef<bool (AActor * LevelActor)> Operation) const
```

AST · строки 820–826

```
822 Если (ULevel* LevelInstanceLevel = GetLevelInstanceLevel(LevelInstance))
824   Вызывает ForEachActorInLevel(LevelInstanceLevel, Operation)
```

<a id="sym-1331774"></a>

## ULevelInstanceSubsystem::CanUseWorldAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 828 · function

```
bool ULevelInstanceSubsystem::CanUseWorldAsset(const ILevelInstanceInterface * LevelInstance,TSoftObjectPtr<UWorld> WorldAsset,FString * OutReason)
```

AST · строки 828–884

```
830 Если (OutReason)
832   Записывает в *OutReason значение FString()
835 Ветка препроцессора — #if WITH_EDITOR
837   Если (UWorldPartitionSubsystem::IsRunningConvertWorldPartitionCommandlet())
839     Возвращает true
843 Если (WorldAsset.IsNull())
845   Возвращает true
848 Объявляет — FString PackageName;
849 Если (!FPackageName::DoesPackageExist(WorldAsset.GetLongPackageName()))
851   Если (OutReason)
853     Записывает в *OutReason значение FString::Format(TEXT("Attempting to set Level Instance to package {0} which does not exist. Ensure the level was saved before attepting to set the level instance world asset."), { WorldAsset.GetLongPackageName() })
855   Возвращает false
858 Объявляет — TArray<TPair<FText, TSoftObjectPtr<UWorld>>> LoopInfo;
859 Объявляет — const ILevelInstanceInterface* LoopStart = nullptr;
862 Если (!CheckForLoop(LevelInstance, WorldAsset, OutReason ? &LoopInfo : nullptr, OutReason ? &LoopStart : nullptr))
864   Если (OutReason)
866     Если (ensure(LoopStart))
868       Объявляет — const AActor* LoopStartActor = CastChecked<AActor>(LoopStart);
869       Объявляет — TSoftObjectPtr<UWorld> LoopStartAsset(LoopStartActor->GetLevel()->GetTypedOuter<UWorld>());
870       Записывает в *OutReason значение FString::Format(TEXT("Setting LevelInstance to {0} would cause loop {1}:{2}\n"), { WorldAsset.GetLongPackageName(), LoopStartActor->GetName(), LoopStartAsset.GetLongPackageName() })
871       Цикл — for (int32 i = LoopInfo.Num() - 1; i >= 0; --i)
873         Вызывает OutReason->Append(FString::Format(TEXT("{0} {1}\n"), { *LoopInfo[i].Key.ToString(), *LoopInfo[i].Value.GetLongPackageName() }))
880   Возвращает false
883 Возвращает true
```

<a id="sym-1331775"></a>

## ULevelInstanceSubsystem::CheckForLoop

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 886 · function

```
bool ULevelInstanceSubsystem::CheckForLoop(const ILevelInstanceInterface * LevelInstance,TSoftObjectPtr<UWorld> WorldAsset,TArray<TPair<FText,TSoftObjectPtr<UWorld>>> * LoopInfo,const ILevelInstanceInterface ** OutLoopStart)
```

AST · строки 886–932

```
888 Объявляет — bool bValid = true;
890 Если (LevelInstance)
892   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem())
894     Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestorsAndSelf(CastChecked<AActor>(LevelInstance), [&bValid, &WorldAsset, LevelInstance, LoopInfo, OutLoopStart](const ILevelInstanceInterface* CurrentLevelInstance) { FName PackageToTest(*WorldAsset.GetLongPackageName()); // Check to exclude NAME_None since Preview Levels are in the transient package // Check the level we are spawned in to detect the loop (this will handle loops caused by LevelInstances and by regular level streaming) const AActor* CurrentActor = CastChecked<AActor>(CurrentLevelInstance); if (PackageToTest != NAME_None) { if (ULevel* LevelTheActorBelongsTo = CurrentActor->GetLevel()) { if (UPackage* PackageTheLevelBelongsTo = LevelTheActorBelongsTo->GetPackage()) { if (PackageTheLevelBelongsTo->GetLoadedPath() == FPackagePath::FromPackageNameChecked(PackageToTest)) { bValid = false; if (OutLoopStart) { *OutLoopStart = CurrentLevelInstance; } } } } } if (LoopInfo) { TSoftObjectPtr<UWorld> CurrentAsset = (CurrentLevelInstance == LevelInstance)? WorldAsset : (CurrentLevelInstance)? CurrentLevelInstance->GetWorldAsset() : nullptr; FText LevelInstanceName = FText::FromString(CurrentActor->GetPathName()); FText Description = FText::Format(LOCTEXT("LevelInstanceLoopLink", "-> Actor: {0} loads"), LevelInstanceName); LoopInfo->Emplace(Description, CurrentAsset); } return bValid; })
931 Возвращает bValid
```

<a id="sym-1331776"></a>

## ULevelInstanceSubsystem::CheckForLoop::__anoncad52e100602

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 895 · function

```
ULevelInstanceSubsystem::CheckForLoop::__anoncad52e100602(const ILevelInstanceInterface* CurrentLevelInstance)
```

Лямбда AST · строки 895–927

```
894 Захват лямбды — [&bValid, &WorldAsset, LevelInstance, LoopInfo, OutLoopStart]
896 Объявляет — FName PackageToTest(*WorldAsset.GetLongPackageName());
899 Объявляет — const AActor* CurrentActor = CastChecked<AActor>(CurrentLevelInstance);
900 Если (PackageToTest != NAME_None)
902   Если (ULevel* LevelTheActorBelongsTo = CurrentActor->GetLevel())
904     Если (UPackage* PackageTheLevelBelongsTo = LevelTheActorBelongsTo->GetPackage())
906       Если (PackageTheLevelBelongsTo->GetLoadedPath() == FPackagePath::FromPackageNameChecked(PackageToTest))
908         Записывает в bValid значение false
909         Если (OutLoopStart)
911           Записывает в *OutLoopStart значение CurrentLevelInstance
918 Если (LoopInfo)
920   Объявляет — TSoftObjectPtr<UWorld> CurrentAsset = (CurrentLevelInstance == LevelInstance)? WorldAsset : (CurrentLevelInstance)? CurrentLevelInstance->GetWorldAsset() : nullptr;
921   Объявляет — FText LevelInstanceName = FText::FromString(CurrentActor->GetPathName());
922   Объявляет — FText Description = FText::Format(LOCTEXT("LevelInstanceLoopLink", "-> Actor: {0} loads"), LevelInstanceName);
923   Вызывает LoopInfo->Emplace(Description, CurrentAsset)
926 Возвращает bValid
```

<a id="sym-1331777"></a>

## ULevelInstanceSubsystem::Tick

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 936 · function

```
void ULevelInstanceSubsystem::Tick()
```

AST · строки 936–958

```
938 Если (GetWorld()->WorldType == EWorldType::Inactive)
940   Завершает вызов без значения
944 Если (!GetWorld()->IsGameWorld())
946   Вызывает OnUpdateStreamingState()
949   Если (GEditor && GEditor->GetEditorWorldContext().World() == GetWorld())
951     Если (ILevelInstanceEditorModule* EditorModule = (ILevelInstanceEditorModule*)FModuleManager::Get().GetModule("LevelInstanceEditor"))
953       Объявляет — const bool bActivated = LevelInstanceEdit || PropertyOverrideEdit;
954       Вызывает EditorModule->UpdateEditorMode(bActivated)
```

<a id="sym-1331778"></a>

## ULevelInstanceSubsystem::OnExitEditorMode

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 960 · function

```
void ULevelInstanceSubsystem::OnExitEditorMode()
```

AST · строки 960–966

```
962 Если (LevelInstanceEdit || PropertyOverrideEdit)
964   Вызывает OnExitEditorModeInternal(/*bForceExit=*/true)
```

<a id="sym-1331779"></a>

## ULevelInstanceSubsystem::OnTryExitEditorMode

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 968 · function

```
void ULevelInstanceSubsystem::OnTryExitEditorMode()
```

AST · строки 968–974

```
970 Если (LevelInstanceEdit || PropertyOverrideEdit)
972   Вызывает OnExitEditorModeInternal(/*bForceExit=*/false)
```

<a id="sym-1331780"></a>

## ULevelInstanceSubsystem::TryCommitLevelInstanceEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 976 · function

```
bool ULevelInstanceSubsystem::TryCommitLevelInstanceEdit(bool bForceExit)
```

AST · строки 976–991

```
978 Если (LevelInstanceEdit)
980   Объявляет — TGuardValue<bool> CommitScope(bIsCommittingLevelInstance, true);
981   Объявляет — bool bDiscard = false;
982   Если (!PromptUserForCommit(LevelInstanceEdit.Get(), bDiscard, bForceExit))
984     Возвращает false
987   Возвращает CommitLevelInstanceInternal(LevelInstanceEdit, bDiscard, /*bDiscardOnFailure=*/bForceExit)
990 Возвращает true
```

<a id="sym-1331781"></a>

## ULevelInstanceSubsystem::TryCommitLevelInstancePropertyOverrideEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 993 · function

```
bool ULevelInstanceSubsystem::TryCommitLevelInstancePropertyOverrideEdit(bool bForceExit)
```

AST · строки 993–1008

```
995 Если (PropertyOverrideEdit)
997   Объявляет — TGuardValue<bool> CommitScope(bIsCommittingLevelInstance, true);
998   Объявляет — bool bDiscard = false;
999   Если (!PromptUserForCommitPropertyOverrides(PropertyOverrideEdit.Get(), bDiscard, bForceExit))
1001     Возвращает false
1004   Возвращает CommitLevelInstancePropertyOverridesInternal(PropertyOverrideEdit, bDiscard)
1007 Возвращает true
```

<a id="sym-1331782"></a>

## ULevelInstanceSubsystem::OnExitEditorModeInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1010 · function

```
void ULevelInstanceSubsystem::OnExitEditorModeInternal(bool bForceExit)
```

AST · строки 1010–1023

```
1012 Если (bIsCommittingLevelInstance || bIsCreatingLevelInstance)
1014   Завершает вызов без значения
1017 Если (!TryCommitLevelInstancePropertyOverrideEdit(bForceExit))
1019   Завершает вызов без значения
1022 Вызывает TryCommitLevelInstanceEdit(bForceExit)
```

<a id="sym-1331783"></a>

## ULevelInstanceSubsystem::GetLevelInstanceBounds

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1025 · function

```
bool ULevelInstanceSubsystem::GetLevelInstanceBounds(const ILevelInstanceInterface * LevelInstance,FBox & OutBounds) const
```

Возвращает результат GetLevelInstanceBoundsInternal с аргументами LevelInstance, false, OutBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1025–1028

```
1027 Возвращает GetLevelInstanceBoundsInternal(LevelInstance, false, OutBounds)
```

<a id="sym-1331784"></a>

## ULevelInstanceSubsystem::GetLevelInstanceEditorBounds

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1030 · function

```
bool ULevelInstanceSubsystem::GetLevelInstanceEditorBounds(const ILevelInstanceInterface * LevelInstance,FBox & OutBounds) const
```

Возвращает результат GetLevelInstanceBoundsInternal с аргументами LevelInstance, true, OutBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1033

```
1032 Возвращает GetLevelInstanceBoundsInternal(LevelInstance, true, OutBounds)
```

<a id="sym-1331785"></a>

## ULevelInstanceSubsystem::GetLevelInstanceBoundsInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1035 · function

```
bool ULevelInstanceSubsystem::GetLevelInstanceBoundsInternal(const ILevelInstanceInterface * LevelInstance,bool bIsEditorBounds,FBox & OutBounds) const
```

AST · строки 1035–1077

```
1037 Если (IsLoaded(LevelInstance))
1039   Объявляет — const FLevelInstance& LevelInstanceEntry = LoadedLevelInstances.FindChecked(LevelInstance->GetLevelInstanceID());
1040   Записывает в OutBounds значение LevelInstanceEntry.LevelStreaming->GetBounds()
1041   Возвращает true
1044 Если (LevelInstance->HasValidLevelInstanceID())
1046   Если (const FLevelInstanceEdit* CurrentEdit = GetLevelInstanceEdit(LevelInstance))
1048     Записывает в OutBounds значение CurrentEdit->LevelStreaming->GetBounds()
1049     Возвращает true
1053 Если (LevelInstance->IsWorldAssetValid())
1057   Если (UE::IsSavingPackage(nullptr))
1059     Записывает в OutBounds значение FBox(ForceInit)
1060     Возвращает true
1063   Объявляет — FString LevelPackage = LevelInstance->GetWorldAssetPackage();
1065   Если (FBox ContainerBounds = UActorDescContainerSubsystem::GetChecked().GetContainerBounds(*LevelPackage, bIsEditorBounds); ContainerBounds.IsValid)
1067     Объявляет — FTransform LevelInstancePivotOffsetTransform = FTransform(ULevel::GetLevelInstancePivotOffsetFromPackage(*LevelPackage));
1068     Объявляет — FTransform LevelTransform = LevelInstancePivotOffsetTransform * CastChecked<AActor>(LevelInstance)->GetActorTransform();
1069     Записывает в OutBounds значение ContainerBounds.TransformBy(LevelTransform)
1070     Возвращает true
1073   Возвращает GetLevelInstanceBoundsFromPackage(CastChecked<AActor>(LevelInstance)->GetActorTransform(), *LevelInstance->GetWorldAssetPackage(), OutBounds)
1076 Возвращает false
```

<a id="sym-1331786"></a>

## ULevelInstanceSubsystem::GetLevelInstanceBoundsFromPackage

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1079 · function

```
bool ULevelInstanceSubsystem::GetLevelInstanceBoundsFromPackage(const FTransform & InstanceTransform,FName LevelPackage,FBox & OutBounds)
```

AST · строки 1079–1096

```
1081 Объявляет — FBox LevelBounds;
1082 Если (ULevel::GetLevelBoundsFromPackage(LevelPackage, LevelBounds))
1084   Объявляет — FVector BoundsLocation;
1085   Объявляет — FVector BoundsExtent;
1086   Вызывает LevelBounds.GetCenterAndExtents(BoundsLocation, BoundsExtent)
1089   Объявляет — const FVector BoundsMin = BoundsLocation - BoundsExtent;
1090   Объявляет — const FVector BoundsMax = BoundsLocation + BoundsExtent;
1091   Записывает в OutBounds значение FBox(BoundsMin, BoundsMax).TransformBy(InstanceTransform)
1092   Возвращает true
1095 Возвращает false
```

<a id="sym-1331787"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChild

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1098 · function

```
void ULevelInstanceSubsystem::ForEachLevelInstanceChild(const ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

Передаёт управление ForEachLevelInstanceChildImpl с аргументами LevelInstance, bRecursive, Operation. Сам вызов записан как отдельная инструкция.

AST · строки 1098–1101

```
1100 Вызывает ForEachLevelInstanceChildImpl(LevelInstance, bRecursive, Operation)
```

<a id="sym-1331788"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1103 · function

```
bool ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl(const ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

AST · строки 1103–1124

```
1105 Объявляет — bool bContinue = true;
1106 Если (ULevel* LevelInstanceLevel = GetLevelInstanceLevel(LevelInstance))
1108   Вызывает ForEachActorInLevel(LevelInstanceLevel, [&bContinue, this, Operation,bRecursive](AActor* LevelActor) { if (const ILevelInstanceInterface* ChildLevelInstance = Cast<ILevelInstanceInterface>(LevelActor)) { bContinue = Operation(ChildLevelInstance); if (bContinue && bRecursive) { bContinue = ForEachLevelInstanceChildImpl(ChildLevelInstance, bRecursive, Operation); } } return bContinue; })
1123 Возвращает bContinue
```

<a id="sym-1331789"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl::__anoncad52e100702

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1109 · function

```
ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl::__anoncad52e100702(AActor* LevelActor)
```

Лямбда AST · строки 1109–1120

```
1108 Захват лямбды — [&bContinue, this, Operation,bRecursive]
1110 Если (const ILevelInstanceInterface* ChildLevelInstance = Cast<ILevelInstanceInterface>(LevelActor))
1112   Записывает в bContinue значение Operation(ChildLevelInstance)
1114   Если (bContinue && bRecursive)
1116     Записывает в bContinue значение ForEachLevelInstanceChildImpl(ChildLevelInstance, bRecursive, Operation)
1119 Возвращает bContinue
```

<a id="sym-1331790"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChild

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1126 · function

```
void ULevelInstanceSubsystem::ForEachLevelInstanceChild(ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

Передаёт управление ForEachLevelInstanceChildImpl с аргументами LevelInstance, bRecursive, Operation. Сам вызов записан как отдельная инструкция.

AST · строки 1126–1129

```
1128 Вызывает ForEachLevelInstanceChildImpl(LevelInstance, bRecursive, Operation)
```

<a id="sym-1331791"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1131 · function

```
bool ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl(ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

AST · строки 1131–1152

```
1133 Объявляет — bool bContinue = true;
1134 Если (ULevel* LevelInstanceLevel = GetLevelInstanceLevel(LevelInstance))
1136   Вызывает ForEachActorInLevel(LevelInstanceLevel, [&bContinue, this, Operation, bRecursive](AActor* LevelActor) { if (ILevelInstanceInterface* ChildLevelInstance = Cast<ILevelInstanceInterface>(LevelActor)) { bContinue = Operation(ChildLevelInstance); if (bContinue && bRecursive) { bContinue = ForEachLevelInstanceChildImpl(ChildLevelInstance, bRecursive, Operation); } } return bContinue; })
1151 Возвращает bContinue
```

<a id="sym-1331792"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl::__anoncad52e100802

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1137 · function

```
ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl::__anoncad52e100802(AActor* LevelActor)
```

Лямбда AST · строки 1137–1148

```
1136 Захват лямбды — [&bContinue, this, Operation, bRecursive]
1138 Если (ILevelInstanceInterface* ChildLevelInstance = Cast<ILevelInstanceInterface>(LevelActor))
1140   Записывает в bContinue значение Operation(ChildLevelInstance)
1142   Если (bContinue && bRecursive)
1144     Записывает в bContinue значение ForEachLevelInstanceChildImpl(ChildLevelInstance, bRecursive, Operation)
1147 Возвращает bContinue
```

<a id="sym-1331793"></a>

## ULevelInstanceSubsystem::HasDirtyChildrenLevelInstances

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1154 · function

```
bool ULevelInstanceSubsystem::HasDirtyChildrenLevelInstances(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 1154–1167

```
1156 Объявляет — bool bDirtyChildren = false;
1157 Вызывает ForEachLevelInstanceChild(LevelInstance, /*bRecursive=*/true, [this, &bDirtyChildren](const ILevelInstanceInterface* ChildLevelInstance) { if (IsEditingLevelInstanceDirty(ChildLevelInstance)) { bDirtyChildren = true; return false; } return true; })
1166 Возвращает bDirtyChildren
```

<a id="sym-1331794"></a>

## ULevelInstanceSubsystem::HasDirtyChildrenLevelInstances::__anoncad52e100902

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1158 · function

```
ULevelInstanceSubsystem::HasDirtyChildrenLevelInstances::__anoncad52e100902(const ILevelInstanceInterface* ChildLevelInstance)
```

Лямбда AST · строки 1158–1165

```
1157 Захват лямбды — [this, &bDirtyChildren]
1159 Если (IsEditingLevelInstanceDirty(ChildLevelInstance))
1161   Записывает в bDirtyChildren значение true
1162   Возвращает false
1164 Возвращает true
```

<a id="sym-1331795"></a>

## ULevelInstanceSubsystem::SetIsHiddenEdLayer

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1169 · function

```
void ULevelInstanceSubsystem::SetIsHiddenEdLayer(ILevelInstanceInterface * LevelInstance,bool bIsHiddenEdLayer)
```

AST · строки 1169–1179

```
1171 Если (ULevel* LevelInstanceLevel = GetLevelInstanceLevel(LevelInstance))
1173   Вызывает ForEachActorInLevel(LevelInstanceLevel, [bIsHiddenEdLayer](AActor* LevelActor) { LevelActor->SetIsHiddenEdLayer(bIsHiddenEdLayer); return true; })
```

<a id="sym-1331796"></a>

## ULevelInstanceSubsystem::SetIsHiddenEdLayer::__anoncad52e100a02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1174 · function

```
ULevelInstanceSubsystem::SetIsHiddenEdLayer::__anoncad52e100a02(AActor* LevelActor)
```

Лямбда AST · строки 1174–1177

```
1173 Захват лямбды — [bIsHiddenEdLayer]
1175 Вызывает LevelActor->SetIsHiddenEdLayer(bIsHiddenEdLayer)
1176 Возвращает true
```

<a id="sym-1331797"></a>

## ULevelInstanceSubsystem::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1181 · function

```
void ULevelInstanceSubsystem::SetIsTemporarilyHiddenInEditor(ILevelInstanceInterface * LevelInstance,bool bIsHidden)
```

AST · строки 1181–1191

```
1183 Если (ULevel* LevelInstanceLevel = GetLevelInstanceLevel(LevelInstance))
1185   Вызывает ForEachActorInLevel(LevelInstanceLevel, [bIsHidden](AActor* LevelActor) { LevelActor->SetIsTemporarilyHiddenInEditor(bIsHidden); return true; })
```

<a id="sym-1331798"></a>

## ULevelInstanceSubsystem::SetIsTemporarilyHiddenInEditor::__anoncad52e100b02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1186 · function

```
ULevelInstanceSubsystem::SetIsTemporarilyHiddenInEditor::__anoncad52e100b02(AActor* LevelActor)
```

Лямбда AST · строки 1186–1189

```
1185 Захват лямбды — [bIsHidden]
1187 Вызывает LevelActor->SetIsTemporarilyHiddenInEditor(bIsHidden)
1188 Возвращает true
```

<a id="sym-1331799"></a>

## ULevelInstanceSubsystem::SetCurrent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1193 · function

```
bool ULevelInstanceSubsystem::SetCurrent(ILevelInstanceInterface * LevelInstance) const
```

AST · строки 1193–1201

```
1195 Если (IsEditingLevelInstance(LevelInstance))
1197   Возвращает GetWorld()->SetCurrentLevel(GetLevelInstanceLevel(LevelInstance))
1200 Возвращает false
```

<a id="sym-1331800"></a>

## ULevelInstanceSubsystem::IsCurrent

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1203 · function

```
bool ULevelInstanceSubsystem::IsCurrent(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 1203–1211

```
1205 Если (IsEditingLevelInstance(LevelInstance))
1207   Возвращает GetLevelInstanceLevel(LevelInstance) == GetWorld()->GetCurrentLevel()
1210 Возвращает false
```

<a id="sym-1331801"></a>

## ULevelInstanceSubsystem::MoveActorsToLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1213 · function

```
bool ULevelInstanceSubsystem::MoveActorsToLevel(const TArray<AActor * > & ActorsToRemove,ULevel * DestinationLevel,TArray<AActor * > * OutActors) const
```

AST · строки 1213–1237

```
1215 Вызывает check(DestinationLevel)
1217 Объявляет — const bool bWarnAboutReferences = true;
1218 Объявляет — const bool bWarnAboutRenaming = true;
1219 Объявляет — const bool bMoveAllOrFail = true;
1220 Если (!EditorLevelUtils::MoveActorsToLevel(ActorsToRemove, DestinationLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, OutActors))
1222   Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to move actors out of Level Instance because not all actors could be moved")
1223   Возвращает false
1226 Объявляет — ILevelInstanceInterface* OwningInstance = GetOwningLevelInstance(DestinationLevel);
1227 Если (!OwningInstance || !OwningInstance->IsEditing())
1229   Перебор — for (const auto& Actor : ActorsToRemove)
1231     Объявляет — const bool bEditing = false;
1232     Вызывает Actor->PushLevelInstanceEditingStateToProxies(bEditing)
1236 Возвращает true
```

<a id="sym-1331802"></a>

## ULevelInstanceSubsystem::MoveActorsTo

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1239 · function

```
bool ULevelInstanceSubsystem::MoveActorsTo(ILevelInstanceInterface * LevelInstance,const TArray<AActor * > & ActorsToMove,TArray<AActor * > * OutActors)
```

AST · строки 1239–1246

```
1241 Вызывает check(IsEditingLevelInstance(LevelInstance))
1242 Объявляет — ULevel* LevelInstanceLevel = GetLevelInstanceLevel(LevelInstance);
1243 Вызывает check(LevelInstanceLevel)
1245 Возвращает MoveActorsToLevel(ActorsToMove, LevelInstanceLevel, OutActors)
```

<a id="sym-1331803"></a>

## ULevelInstanceSubsystem::CreateNewStreamingLevelForWorld

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1248 · function

```
ULevelStreamingLevelInstanceEditor * ULevelInstanceSubsystem::CreateNewStreamingLevelForWorld(UWorld & InWorld,const EditorLevelUtils::FCreateNewStreamingLevelForWorldParams & InParams)
```

AST · строки 1248–1319

```
1250 Объявляет — EditorLevelUtils::FCreateNewStreamingLevelForWorldParams CreateNewStreamingLevelParamsCopy(InParams);
1251 Вызывает check(CreateNewStreamingLevelParamsCopy.LevelStreamingClass && CreateNewStreamingLevelParamsCopy.LevelStreamingClass->IsChildOf<ULevelStreamingLevelInstanceEditor>())
1253 Записывает в CreateNewStreamingLevelParamsCopy.PreSaveLevelCallback значение [ActorsToMove = InParams.ActorsToMove, PreSaveLevelCallback = InParams.PreSaveLevelCallback](ULevel* InLevel) { if (InLevel->IsUsingExternalActors()) { // UWorldFactory::FactoryCreateNew will modify the default brush to be in global space (see GEditor->InitBuilderBrush(NewWorld)). // The level is about to be saved, it doesn't have a transform and it is not yet added to the world levels.
			// Since, no logic will remove the transform on the actor, force its transform to identity here.
			if (ABrush* Brush = InLevel->GetDefaultBrush())
			{
				Brush->GetRootComponent()->SetRelativeTransform(FTransform::Identity);
			}
		}

		if (UWorldPartition* WorldPartition = InLevel->GetWorldPartition())
		{
			// Validations
			check(InLevel->IsUsingActorFolders());

			// Reset HLOD Layer (no defaults needed for Level Instances)
			WorldPartition->SetDefaultHLODLayer(nullptr);

			// Make sure new level's AWorldDataLayers contains all the necessary Data Layer Instances before moving actors TSet<TObjectPtr<const UDataLayerAsset>> SourceDataLayerAssets; if (ActorsToMove) { for (AActor* ActorToMove : *ActorsToMove) { if (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(ActorToMove)) { // Use the raw asset list as we don't want parent DataLayers
						for (const UDataLayerAsset* DataLayerAsset : ActorToMove->GetDataLayerAssets())
						{
							if (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstanceFromAsset(DataLayerAsset))
							{
								// Validate that there's a valid Data Layer Instance for this asset in the source level and that this isn't a private Data Layer if (!DataLayerAsset->IsPrivate()) { // @todo_ow: Add LevelInstance EDL support (For now skip all Data Layer Instances part of an EDL) if (!DataLayerInstance->GetRootExternalDataLayerInstance()) { SourceDataLayerAssets.Add(DataLayerAsset); } } } } } } } if (!SourceDataLayerAssets.IsEmpty()) { AWorldDataLayers* WorldDataLayers = InLevel->GetWorldDataLayers(); check(WorldDataLayers); for (const UDataLayerAsset* SourceDataLayerAsset : SourceDataLayerAssets) { WorldDataLayers->CreateDataLayer<UDataLayerInstanceWithAsset>(SourceDataLayerAsset); } } } if (PreSaveLevelCallback) { PreSaveLevelCallback(InLevel); } }
1318 Возвращает Cast<ULevelStreamingLevelInstanceEditor>(EditorLevelUtils::CreateNewStreamingLevelForWorld(*GetWorld(), CreateNewStreamingLevelParamsCopy))
```

<a id="sym-1331804"></a>

## ULevelInstanceSubsystem::CreateNewStreamingLevelForWorld::__anoncad52e100c02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1254 · function

```
ULevelInstanceSubsystem::CreateNewStreamingLevelForWorld::__anoncad52e100c02(ULevel* InLevel)
```

Лямбда AST · строки 1254–1317

```
1253 Захват лямбды — [ActorsToMove = InParams.ActorsToMove, PreSaveLevelCallback = InParams.PreSaveLevelCallback]
1255 Если (InLevel->IsUsingExternalActors())
1260   Если (ABrush* Brush = InLevel->GetDefaultBrush())
1262     Вызывает Brush->GetRootComponent()->SetRelativeTransform(FTransform::Identity)
1266 Если (UWorldPartition* WorldPartition = InLevel->GetWorldPartition())
1269   Вызывает check(InLevel->IsUsingActorFolders())
1272   Вызывает WorldPartition->SetDefaultHLODLayer(nullptr)
1275   Объявляет — TSet<TObjectPtr<const UDataLayerAsset>> SourceDataLayerAssets;
1276   Если (ActorsToMove)
1278     Перебор — for (AActor* ActorToMove : *ActorsToMove)
1280       Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(ActorToMove))
1283         Перебор — for (const UDataLayerAsset* DataLayerAsset : ActorToMove->GetDataLayerAssets())
1285           Если (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstanceFromAsset(DataLayerAsset))
1288             Если (!DataLayerAsset->IsPrivate())
1291               Если (!DataLayerInstance->GetRootExternalDataLayerInstance())
1293                 Вызывает SourceDataLayerAssets.Add(DataLayerAsset)
1302   Если (!SourceDataLayerAssets.IsEmpty())
1304     Объявляет — AWorldDataLayers* WorldDataLayers = InLevel->GetWorldDataLayers();
1305     Вызывает check(WorldDataLayers)
1306     Перебор — for (const UDataLayerAsset* SourceDataLayerAsset : SourceDataLayerAssets)
1308       Вызывает WorldDataLayers->CreateDataLayer<UDataLayerInstanceWithAsset>(SourceDataLayerAsset)
1313 Если (PreSaveLevelCallback)
1315   Вызывает PreSaveLevelCallback(InLevel)
```

<a id="sym-1331805"></a>

## ULevelInstanceSubsystem::CanCreateLevelInstanceFrom

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1321 · function

```
bool ULevelInstanceSubsystem::CanCreateLevelInstanceFrom(const TArray<AActor * > & ActorsToMove,FText * OutReason)
```

AST · строки 1321–1341

```
1323 Если (ActorsToMove.IsEmpty())
1325   Если (OutReason != nullptr)
1327     Записывает в *OutReason значение LOCTEXT("CanCreateLevelInstanceFromEmptyActorArray", "Failed to create Level Instance from actor array")
1329   Возвращает false
1332 Перебор — for (AActor* ActorToMove : ActorsToMove)
1334   Если (!CanMoveActorToLevel(ActorToMove, OutReason))
1336     Возвращает false
1340 Возвращает true
```

<a id="sym-1331806"></a>

## ULevelInstanceSubsystem::CreateLevelInstanceFrom

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1343 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::CreateLevelInstanceFrom(const TArray<AActor * > & ActorsToMove,const FNewLevelInstanceParams & CreationParams)
```

AST с фрагментами · строки 1343–1633

```
1345 Объявляет — FText Reason;
1346 Если (!CanCreateLevelInstanceFrom(ActorsToMove, &Reason))
1348   Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to create Level Instance : %ls", *Reason.ToString())
1349   Возвращает nullptr
1352 Вызывает check(!bIsCreatingLevelInstance)
1353 Объявляет — TGuardValue<bool> CreateLevelInstanceGuard(bIsCreatingLevelInstance, true);
1354 Объявляет — ULevel* CurrentLevel = GetWorld()->GetCurrentLevel();
1356 Объявляет — TOptional<const UExternalDataLayerAsset*> CommonExternalDataLayerAsset;
1357 Объявляет — FBox ActorLocationBox(ForceInit);
1358 Перебор — for (const AActor* ActorToMove : ActorsToMove)
1360   Объявляет — const bool bNonColliding = true;
1361   Объявляет — const bool bIncludeChildren = true;
1362   Объявляет — FBox LocalActorLocationBox = ActorToMove->GetComponentsBoundingBox(bNonColliding, bIncludeChildren);
1364   Если (!LocalActorLocationBox.IsValid && ActorToMove->GetRootComponent())
1366     Записывает в LocalActorLocationBox значение FBox({ ActorToMove->GetActorLocation() })
1368   Обновляет ActorLocationBox операцией += с LocalActorLocationBox
1370   Если (!CommonExternalDataLayerAsset.IsSet())
1372     Записывает в CommonExternalDataLayerAsset значение ActorToMove->GetExternalDataLayerAsset()
1374   Иначе
1374     Если (CommonExternalDataLayerAsset.GetValue() != ActorToMove->GetExternalDataLayerAsset())
1376       Записывает в CommonExternalDataLayerAsset значение nullptr
1380 Объявляет — FVector LevelInstanceLocation;
1381 Если (CreationParams.PivotType == ELevelInstancePivotType::Actor)
1383   Вызывает check(CreationParams.PivotActor)
1384   Записывает в LevelInstanceLocation значение CreationParams.PivotActor->GetActorLocation()
1386 Иначе
1386   Если (CreationParams.PivotType == ELevelInstancePivotType::WorldOrigin)
1388     Записывает в LevelInstanceLocation значение FVector(0.f, 0.f, 0.f)
1390   Иначе
1392     Записывает в LevelInstanceLocation значение ActorLocationBox.GetCenter()
1393     Если (CreationParams.PivotType == ELevelInstancePivotType::CenterMinZ)
1395       Записывает в LevelInstanceLocation.Z значение ActorLocationBox.Min.Z
1399 Объявляет — FString LevelFilename;
1400 Если (!CreationParams.LevelPackageName.IsEmpty())
1402   Записывает в LevelFilename значение FPackageName::LongPackageNameToFilename(CreationParams.LevelPackageName, FPackageName::GetMapPackageExtension())
1406 Если (LevelInstanceEdit)
1408   Записывает в LevelInstanceEdit->EditorObject->bCreatingChildLevelInstance значение true
1410 Операция — ON_SCOPE_EXIT { if (LevelInstanceEdit) { LevelInstanceEdit->EditorObject->bCreatingChildLevelInstance = false; } }
1418 Объявляет — TSet<FName> DirtyPackages;
1421 Перебор — for (AActor* ActorToMove : ActorsToMove)
1424   Если (!FPackageName::IsTempPackage(ActorToMove->GetPackage()->GetName()))
1426     Вызывает DirtyPackages.Add(ActorToMove->GetPackage()->GetFName())
1431 Объявляет — FGuid LevelInstanceActorGuid = FGuid::NewGuid();
1432 Объявляет — UWorldPartition* CurrentWorldPartition = CurrentLevel->GetWorldPartition();
1433 Объявляет — UActorDescContainerInstance* ParentContainerInstance = CurrentWorldPartition ? CurrentWorldPartition->GetActorDescContainerInstance() : nullptr;
1435 Объявляет — ULevelStreamingLevelInstanceEditor* LevelStreaming = nullptr;
1437 Объявляет — EditorLevelUtils::FCreateNewStreamingLevelForWorldParams CreateNewStreamingLevelParams(ULevelStreamingLevelInstanceEditor::StaticClass(), LevelFilename);
1438 Записывает в CreateNewStreamingLevelParams.bUseExternalActors значение CreationParams.UseExternalActors()
1439 Записывает в CreateNewStreamingLevelParams.bUseSaveAs значение true
1440 Записывает в CreateNewStreamingLevelParams.bCreateWorldPartition значение GetWorld()->IsPartitionedWorld()
1441 Записывает в CreateNewStreamingLevelParams.bEnableWorldPartitionStreaming значение CreationParams.bEnableStreaming
1442 Записывает в CreateNewStreamingLevelParams.ActorsToMove значение &ActorsToMove
1443 Записывает в CreateNewStreamingLevelParams.TemplateWorld значение CreationParams.TemplateWorld
1444 Записывает в CreateNewStreamingLevelParams.LevelStreamingCreatedCallback значение [LevelInstanceActorGuid, ParentContainerInstance](ULevelStreaming* InLevelStreaming) { ULevelStreamingLevelInstanceEditor* LevelInstanceLevelStreaming = CastChecked<ULevelStreamingLevelInstanceEditor>(InLevelStreaming); LevelInstanceLevelStreaming->ParentContainerInstance = ParentContainerInstance; LevelInstanceLevelStreaming->ParentContainerGuid = LevelInstanceActorGuid; }
1451 Записывает в LevelStreaming значение CreateNewStreamingLevelForWorld(*GetWorld(), CreateNewStreamingLevelParams)
1454 Если (!LevelStreaming)
1456   Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to create new Level")
1457   Возвращает nullptr
1460 Объявляет — ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel();
1461 Вызывает check(LoadedLevel)
1463 Перебор — for (AActor* Actor : LoadedLevel->Actors)
1465   Если (Actor)
1468     Вызывает Actor->SetFolderPath_Recursively(NAME_None)
1471     Перебор — for (const UDataLayerInstance* DataLayerInstance : Actor->GetDataLayerInstances())
1473       Если (DataLayerInstance->GetRootExternalDataLayerInstance())
1475         Вызывает DataLayerInstance->RemoveActor(Actor)
1481 Объявляет — FActorSpawnParameters SpawnParams;
1482 Записывает в SpawnParams.OverrideActorGuid значение LevelInstanceActorGuid
1483 Записывает в SpawnParams.OverrideLevel значение CurrentLevel
1484 Объявляет — AActor* NewLevelInstanceActor = nullptr;
1485 Объявляет — TSoftObjectPtr<UWorld> WorldPtr(LoadedLevel->GetTypedOuter<UWorld>());
1488 Вызывает ULevel::ScanLevelAssets(LoadedLevel->GetPackage()->GetName())
1491 Объявляет — UClass* ActorClass = CreationParams.LevelInstanceClass;
1492 Если (!ActorClass)
1494   Записывает в ActorClass значение CreationParams.Type == ELevelInstanceCreationType::LevelInstance ? ALevelInstance::StaticClass() : APackedLevelActor::StaticClass()
1497 Вызывает check(ActorClass->ImplementsInterface(ULevelInstanceInterface::StaticClass()))
1499 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = CommonExternalDataLayerAsset.Get(nullptr);
1500 Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(GetWorld());
1501 Объявляет — UExternalDataLayerInstance* ExternalDataLayerInstance = ExternalDataLayerManager ? ExternalDataLayerManager->GetExternalDataLayerInstance(ExternalDataLayerAsset) : nullptr;
1503 Если (ExternalDataLayerInstance)
1505   Записывает в ExternalDataLayerInstance->bSkipCheckReadOnlyForSubLevels значение true
1507 Объявляет — FScopedOverrideSpawningLevelMountPointObject EDLScope(ExternalDataLayerAsset);
1509 Если (!ActorClass->IsChildOf<APackedLevelActor>())
1511   Записывает в NewLevelInstanceActor значение GetWorld()->SpawnActor<AActor>(ActorClass, SpawnParams)
1513 Иначе
1515   Объявляет — FString PackageDir = FPaths::GetPath(WorldPtr.GetLongPackageName());
1516   Объявляет — FString AssetName = FPackedLevelActorBuilder::GetPackedBPPrefix() + WorldPtr.GetAssetName();
1517   Объявляет — FString BPAssetPath = FString::Format(TEXT("{0}/{1}.{1}"), { PackageDir , AssetName });
1518   Объявляет — const bool bCompile = true;
1520   Объявляет — UBlueprint* NewBP = nullptr;
1521   Если (CreationParams.LevelPackageName.IsEmpty())
1523     Записывает в NewBP значение FPackedLevelActorBuilder::CreatePackedLevelActorBlueprintWithDialog(TSoftObjectPtr<UBlueprint>(FSoftObjectPath(BPAssetPath)), WorldPtr, bCompile)
1525   Иначе
1527     Записывает в NewBP значение FPackedLevelActorBuilder::CreatePackedLevelActorBlueprint(TSoftObjectPtr<UBlueprint>(FSoftObjectPath(BPAssetPath)), WorldPtr, bCompile)
1530   Если (NewBP)
1532     Записывает в NewLevelInstanceActor значение GetWorld()->SpawnActor<APackedLevelActor>(NewBP->GeneratedClass, SpawnParams)
1535   Если (!NewLevelInstanceActor)
1537     Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to create packed level blueprint. Creating non blueprint packed level instance instead.")
1538     Записывает в NewLevelInstanceActor значение GetWorld()->SpawnActor<APackedLevelActor>(APackedLevelActor::StaticClass(), SpawnParams)
1541 Если (ExternalDataLayerInstance)
1543   Записывает в ExternalDataLayerInstance->bSkipCheckReadOnlyForSubLevels значение false
1546 Вызывает check(NewLevelInstanceActor)
1547 Вызывает check(NewLevelInstanceActor->GetActorGuid() == LevelInstanceActorGuid)
1549 Объявляет — ILevelInstanceInterface* NewLevelInstance = CastChecked<ILevelInstanceInterface>(NewLevelInstanceActor);
1550 Вызывает NewLevelInstance->SetWorldAsset(WorldPtr)
1551 Вызывает NewLevelInstanceActor->SetActorLocation(LevelInstanceLocation)
1552 Вызывает NewLevelInstance->AdjustPivotOnCreation()
1553 Вызывает NewLevelInstanceActor->SetActorLabel(WorldPtr.GetAssetName())
1558 Записывает в LevelStreaming->LevelTransform значение NewLevelInstanceActor->GetActorTransform()
1559 Записывает в LoadedLevel->bAlreadyMovedActors значение true
1561 Вызывает GEditor->SelectNone(false, true)
1562 Вызывает GEditor->SelectActor(NewLevelInstanceActor, true, true)
1564 Вызывает NewLevelInstance->OnEdit()
1567 Объявляет — TArray<FLevelInstanceID> AncestorIDs;
1568 Вызывает ForEachLevelInstanceAncestors(NewLevelInstanceActor, [&AncestorIDs](ILevelInstanceInterface* InAncestor) { AncestorIDs.Add(InAncestor->GetLevelInstanceID()); return true; })
1574 Перебор — for (const FLevelInstanceID& AncestorID : AncestorIDs)
1576   Вызывает OnEditChild(AncestorID)
1580 Объявляет — const FLevelInstanceID NewLevelInstanceID = NewLevelInstance->GetLevelInstanceID();
1582 Операция — struct FStackLevelInstanceEdit : public FGCObject { TUniquePtr<FLevelInstanceEdit> LevelInstanceEdit; virtual ~FStackLevelInstanceEdit() {} //~ FGCObject virtual void AddReferencedObjects(FReferenceCollector& Collector) override { if (LevelInstanceEdit) { LevelInstanceEdit->AddReferencedObjects(Collector); } } virtual FString GetReferencerName() const override { return TEXT("FStackLevelInstanceEdit"); } //~ FGCObject }
1603 Объявляет — FStackLevelInstanceEdit StackLevelInstanceEdit;
1604 Записывает в LevelStreaming->LevelInstanceID значение NewLevelInstanceID
1605 Записывает в StackLevelInstanceEdit.LevelInstanceEdit значение MakeUnique<FLevelInstanceEdit>(LevelStreaming, NewLevelInstance)
1607 Вызывает StackLevelInstanceEdit.LevelInstanceEdit->MarkCommittedChanges()
1609 Вызывает GetWorld()->SetCurrentLevel(LoadedLevel)
1612 Вызывает UActorEditorContextSubsystem::Get()->PushContext()
1613 Объявляет — bool bCommitted = CommitLevelInstanceInternal(StackLevelInstanceEdit.LevelInstanceEdit, /*bDiscardEdits=*/false, /*bDiscardOnFailure=*/true, &DirtyPackages);
1614 Вызывает check(bCommitted)
1615 Вызывает check(!StackLevelInstanceEdit.LevelInstanceEdit)
1618 Записывает в NewLevelInstanceActor значение Cast<AActor>(GetLevelInstance(NewLevelInstanceID))
1621 Если (!FPackageName::IsTempPackage(NewLevelInstanceActor->GetPackage()->GetName()))
1623   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ NewLevelInstanceActor->GetPackage() }, /*bCheckDirty*/false, /*bPromptToSave*/false)
1627 Если (ILevelInstanceInterface* EditingLevelInstance = GetEditingLevelInstance())
1629   Вызывает SetCurrent(EditingLevelInstance)
1632 Возвращает GetLevelInstance(NewLevelInstanceID)
```

<a id="sym-1331807"></a>

## ULevelInstanceSubsystem::CreateLevelInstanceFrom::__anoncad52e100d02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1445 · function

```
ULevelInstanceSubsystem::CreateLevelInstanceFrom::__anoncad52e100d02(ULevelStreaming* InLevelStreaming)
```

Лямбда AST · строки 1445–1449

```
1444 Захват лямбды — [LevelInstanceActorGuid, ParentContainerInstance]
1446 Объявляет — ULevelStreamingLevelInstanceEditor* LevelInstanceLevelStreaming = CastChecked<ULevelStreamingLevelInstanceEditor>(InLevelStreaming);
1447 Записывает в LevelInstanceLevelStreaming->ParentContainerInstance значение ParentContainerInstance
1448 Записывает в LevelInstanceLevelStreaming->ParentContainerGuid значение LevelInstanceActorGuid
```

<a id="sym-1331808"></a>

## ULevelInstanceSubsystem::CreateLevelInstanceFrom::__anoncad52e100e02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1569 · function

```
ULevelInstanceSubsystem::CreateLevelInstanceFrom::__anoncad52e100e02(ILevelInstanceInterface* InAncestor)
```

Лямбда AST · строки 1569–1572

```
1568 Захват лямбды — [&AncestorIDs]
1570 Вызывает AncestorIDs.Add(InAncestor->GetLevelInstanceID())
1571 Возвращает true
```

<a id="sym-1331809"></a>

## ULevelInstanceSubsystem::CreateLevelInstanceFrom::FStackLevelInstanceEdit::~FStackLevelInstanceEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1586 · function

```
ULevelInstanceSubsystem::CreateLevelInstanceFrom::FStackLevelInstanceEdit::~FStackLevelInstanceEdit()
```

AST · строки 1586–1586

```
1586 Пустое тело функции.
```

<a id="sym-1331810"></a>

## ULevelInstanceSubsystem::CreateLevelInstanceFrom::FStackLevelInstanceEdit::AddReferencedObjects

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1589 · function

```
void ULevelInstanceSubsystem::CreateLevelInstanceFrom::FStackLevelInstanceEdit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1589–1595

```
1591 Если (LevelInstanceEdit)
1593   Вызывает LevelInstanceEdit->AddReferencedObjects(Collector)
```

<a id="sym-1331811"></a>

## ULevelInstanceSubsystem::CreateLevelInstanceFrom::FStackLevelInstanceEdit::GetReferencerName

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1596 · function

```
FString ULevelInstanceSubsystem::CreateLevelInstanceFrom::FStackLevelInstanceEdit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FStackLevelInstanceEdit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1596–1599

```
1598 Возвращает TEXT("FStackLevelInstanceEdit")
```

<a id="sym-1331812"></a>

## ULevelInstanceSubsystem::CanBreakLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1635 · function

```
bool ULevelInstanceSubsystem::CanBreakLevelInstance(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 1635–1638

```
1637 Возвращает !IsEditingLevelInstance(LevelInstance) && !IsEditingLevelInstancePropertyOverrides(LevelInstance) && !HasParentPropertyOverridesEdit(LevelInstance) && !LevelInstanceHasLevelScriptBlueprint(LevelInstance)
```

<a id="sym-1331813"></a>

## ULevelInstanceSubsystem::BreakLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1640 · function

```
bool ULevelInstanceSubsystem::BreakLevelInstance(ILevelInstanceInterface * LevelInstance,uint32 Levels,TArray<AActor * > * OutMovedActors,ELevelInstanceBreakFlags Flags)
```

AST с фрагментами · строки 1640–1684

```
1643 Если (!CanBreakLevelInstance(LevelInstance))
1645   Возвращает false
1648 Объявляет — const double StartTime = FPlatformTime::Seconds();
1650 Объявляет — const uint32 bAvoidRelabelOnPasteSelected = GetMutableDefault<ULevelEditorMiscSettings>()->bAvoidRelabelOnPasteSelected;
1651 Операция — ON_SCOPE_EXIT { GetMutableDefault<ULevelEditorMiscSettings>()->bAvoidRelabelOnPasteSelected = bAvoidRelabelOnPasteSelected; }
1652 Записывает в GetMutableDefault<ULevelEditorMiscSettings>()->bAvoidRelabelOnPasteSelected значение 1
1654 Объявляет — ULevel* OldCurrentLevel = GetWorld()->GetCurrentLevel();
1655 Если (AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance))
1657   Вызывает GetWorld()->SetCurrentLevel(LevelInstanceActor->GetLevel())
1660 Объявляет — TArray<AActor*> MovedActors;
1661 Вызывает BreakLevelInstance_Impl(LevelInstance, Levels, MovedActors, Flags)
1663 Вызывает GetWorld()->SetCurrentLevel(OldCurrentLevel)
1665 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
1666 Вызывает ActorSelection->BeginBatchSelectOperation()
1667 Перебор — for (AActor* MovedActor : MovedActors)
1669   Вызывает GEditor->SelectActor(MovedActor, true, false)
1671 Вызывает ActorSelection->EndBatchSelectOperation(false)
1673 Объявляет — bool bStatus = MovedActors.Num() > 0;
1675 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
1676 Вызывает UE_LOGF(LogLevelInstance, Log, "Break took %ls seconds (%ls actors)", *FText::AsNumber(ElapsedTime).ToString(), *FText::AsNumber(MovedActors.Num()).ToString())
1678 Если (OutMovedActors)
1680   Записывает в *OutMovedActors значение MoveTemp(MovedActors)
1683 Возвращает bStatus
```

<a id="sym-1331814"></a>

## ULevelInstanceSubsystem::BreakLevelInstance_Impl

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1686 · function

```
void ULevelInstanceSubsystem::BreakLevelInstance_Impl(ILevelInstanceInterface * LevelInstance,uint32 Levels,TArray<AActor * > & OutMovedActors,ELevelInstanceBreakFlags Flags)
```

AST · строки 1686–1860

```
1689 Если (Levels > 0)
1691   Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
1693   Вызывает check(LevelInstanceActor->GetLevel() == GetWorld()->GetCurrentLevel())
1696   Если (LevelInstanceActor->IsA<APackedLevelActor>())
1698     Вызывает BlockLoadLevelInstance(LevelInstance)
1702   Вызывает GEngine->BlockTillLevelStreamingCompleted(LevelInstanceActor->GetWorld())
1705   Если (LevelInstanceHasLevelScriptBlueprint(LevelInstance))
1707     Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to completely break Level Instance because some children have Level Scripts.")
1709     Если (LevelInstanceActor->IsA<APackedLevelActor>())
1711       Вызывает BlockUnloadLevelInstance(LevelInstance)
1713     Завершает вызов без значения
1716   Объявляет — TArray<const UDataLayerInstance*> LevelInstanceDataLayerInstances = LevelInstanceActor->GetDataLayerInstances();
1718   Объявляет — TSet<AActor*> ActorsToMove;
1719   Объявляет — TFunction<bool(AActor*)> AddActorToMove = [this, &ActorsToMove, &AddActorToMove, &LevelInstanceDataLayerInstances](AActor* Actor) { if (ActorsToMove.Contains(Actor)) { return true; } // Skip some actor types if ((Actor != Actor->GetLevel()->GetDefaultBrush()) && !Actor->IsA<AWorldSettings>() && !Actor->IsMainWorldOnly()) { if (CanMoveActorToLevel(Actor)) { FSetActorHiddenInSceneOutliner Show(Actor, false); // Detach if Parent Actor can't be moved
					if (AActor* ParentActor = Actor->GetAttachParentActor())
					{
						if (!AddActorToMove(ParentActor))
						{
							Actor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform);
						}
					}

					// Apply the same data layer settings to the actors to move out
					for (const UDataLayerInstance* DataLayerInstance : LevelInstanceDataLayerInstances)
					{
						if (Actor->SupportsDataLayerType(DataLayerInstance->GetClass()))
						{
							if (const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset())
							{
								// For DataLayerInstanceAsset we add the Asset to the actor instead of the DataLayerInstance because Actor hasn't moved yet and this // will fail on a UDataLayerInstanceWithAsset when comparing the Actor's outer to the DataLayerInstance outer. // todo_ow : Assign the actor to the DataLayerInstance in the destination level via UDataLayerInstance::AddActor to go through the DataLayerInstance process. FAssignActorDataLayer::AddDataLayerAsset(Actor, DataLayerAsset); } else { Actor->AddDataLayer(DataLayerInstance); } } } ActorsToMove.Add(Actor); return true; } } return false; };
1771   Вызывает ForEachActorInLevelInstance(LevelInstance, [this, &ActorsToMove, &AddActorToMove](AActor* Actor) { AddActorToMove(Actor); return true; })
1777   Объявляет — ULevel* DestinationLevel = GetWorld()->GetCurrentLevel();
1778   Вызывает check(DestinationLevel)
1780   Объявляет — const bool bWarnAboutReferences = true;
1781   Объявляет — const bool bWarnAboutRenaming = false;
1782   Объявляет — const bool bMoveAllOrFail = true;
1784   Объявляет — TArray<AActor*> ActorsMovedThisStage;
1785   Если (!EditorLevelUtils::CopyActorsToLevel(ActorsToMove.Array(), DestinationLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, &ActorsMovedThisStage))
1787     Вызывает UE_LOGF(LogLevelInstance, Warning, "Failed to break Level Instance because not all actors could be moved")
1788     Завершает вызов без значения
1791   Вызывает OutMovedActors.Append(ActorsMovedThisStage)
1793   Объявляет — const bool bKeepFolders = EnumHasAnyFlags(Flags, ELevelInstanceBreakFlags::KeepFolders);
1794   Объявляет — FString LevelInstanceFolder;
1795   Если (bKeepFolders)
1798     Объявляет — const FName LevelInstancePath = LevelInstanceActor->GetFolderPath();
1799     Если (!LevelInstancePath.IsNone())
1801       Записывает в LevelInstanceFolder значение LevelInstancePath.ToString()
1802       Обновляет LevelInstanceFolder операцией += с TEXT('/')
1804     Обновляет LevelInstanceFolder операцией += с LevelInstanceActor->GetActorNameOrLabel()
1807   Объявляет — TArray<ILevelInstanceInterface*> ChildLevelInstances;
1808   Перебор — for (AActor* Actor : ActorsMovedThisStage)
1810     Если (bKeepFolders)
1813       Объявляет — TStringBuilder<128> NewActorPath;
1814       Обновляет NewActorPath операцией += с LevelInstanceFolder
1816       Объявляет — const FName OldActorPath = Actor->GetFolderPath();
1817       Если (!OldActorPath.IsNone())
1819         Обновляет NewActorPath операцией += с TEXT('/')
1820         Обновляет NewActorPath операцией += с Actor->GetFolderPath().ToString()
1823       Вызывает Actor->SetFolderPath(FName(NewActorPath))
1827     Если (Levels > 1)
1829       Если (ILevelInstanceInterface* ChildLevelInstance = Cast<ILevelInstanceInterface>(Actor))
1831         Вызывает OutMovedActors.RemoveSingleSwap(Actor)
1833         Вызывает ChildLevelInstances.Add(ChildLevelInstance)
1842   Если (GEditor->Trans)
1844     Вызывает GEditor->Trans->Reset(LOCTEXT("BreakLevelInstance", "Break Level Instance"))
1847   Если (LevelInstanceActor->IsA<APackedLevelActor>())
1849     Вызывает BlockUnloadLevelInstance(LevelInstance)
1853   Вызывает GetWorld()->DestroyActor(LevelInstanceActor)
1855   Перебор — for (auto& Child : ChildLevelInstances)
1857     Вызывает BreakLevelInstance_Impl(Child, Levels - 1, OutMovedActors, Flags)
```

<a id="sym-1331815"></a>

## ULevelInstanceSubsystem::BreakLevelInstance_Impl::__anoncad52e100f02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1720 · function

```
ULevelInstanceSubsystem::BreakLevelInstance_Impl::__anoncad52e100f02(AActor* Actor)
```

Лямбда AST · строки 1720–1769

```
1719 Захват лямбды — [this, &ActorsToMove, &AddActorToMove, &LevelInstanceDataLayerInstances]
1721 Если (ActorsToMove.Contains(Actor))
1723   Возвращает true
1727 Если ((Actor != Actor->GetLevel()->GetDefaultBrush()) && !Actor->IsA<AWorldSettings>() && !Actor->IsMainWorldOnly())
1731   Если (CanMoveActorToLevel(Actor))
1733     Объявляет — FSetActorHiddenInSceneOutliner Show(Actor, false);
1736     Если (AActor* ParentActor = Actor->GetAttachParentActor())
1738       Если (!AddActorToMove(ParentActor))
1740         Вызывает Actor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
1745     Перебор — for (const UDataLayerInstance* DataLayerInstance : LevelInstanceDataLayerInstances)
1747       Если (Actor->SupportsDataLayerType(DataLayerInstance->GetClass()))
1749         Если (const UDataLayerAsset* DataLayerAsset = DataLayerInstance->GetAsset())
1754           Вызывает FAssignActorDataLayer::AddDataLayerAsset(Actor, DataLayerAsset)
1756         Иначе
1758           Вызывает Actor->AddDataLayer(DataLayerInstance)
1763     Вызывает ActorsToMove.Add(Actor)
1764     Возвращает true
1768 Возвращает false
```

<a id="sym-1331816"></a>

## ULevelInstanceSubsystem::BreakLevelInstance_Impl::__anoncad52e101002

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1772 · function

```
ULevelInstanceSubsystem::BreakLevelInstance_Impl::__anoncad52e101002(AActor* Actor)
```

Лямбда AST · строки 1772–1775

```
1771 Захват лямбды — [this, &ActorsToMove, &AddActorToMove]
1773 Вызывает AddActorToMove(Actor)
1774 Возвращает true
```

<a id="sym-1331817"></a>

## ULevelInstanceSubsystem::BroadcastOnLevelInstanceEditModeChanged

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1862 · function

```
void ULevelInstanceSubsystem::BroadcastOnLevelInstanceEditModeChanged(ILevelInstanceInterface * LevelInstance,ILevelInstanceEditorModule::ELevelInstanceEditMode NewMode)
```

AST · строки 1862–1873

```
1864 Если (LevelInstance == nullptr)
1866   Завершает вызов без значения
1869 Если (ILevelInstanceEditorModule* EditorModule = FModuleManager::Get().GetModulePtr<ILevelInstanceEditorModule>("LevelInstanceEditor"))
1871   Вызывает EditorModule->BroadcastOnLevelInstanceEditModeChanged(LevelInstance, NewMode)
```

<a id="sym-1331818"></a>

## ULevelInstanceSubsystem::LevelInstanceHasLevelScriptBlueprint

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1875 · function

```
bool ULevelInstanceSubsystem::LevelInstanceHasLevelScriptBlueprint(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 1875–1900

```
1877 Если (LevelInstance)
1879   Если (ULevel* LevelInstanceLevel = GetLevelInstanceLevel(LevelInstance))
1881     Если (ULevelScriptBlueprint* LevelScriptBP = LevelInstanceLevel->GetLevelScriptBlueprint(true))
1883       Объявляет — TArray<UEdGraph*> AllGraphs;
1884       Вызывает LevelScriptBP->GetAllGraphs(AllGraphs)
1885       Перебор — for (UEdGraph* CurrentGraph : AllGraphs)
1887         Перебор — for (UEdGraphNode* Node : CurrentGraph->Nodes)
1889           Если (!Node->IsAutomaticallyPlacedGhostNode())
1891             Возвращает true
1899 Возвращает false
```

<a id="sym-1331819"></a>

## ULevelInstanceSubsystem::RemoveLevelsFromWorld

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1902 · function

```
void ULevelInstanceSubsystem::RemoveLevelsFromWorld(const TArray<ULevel * > & InLevels,bool bResetTrans)
```

AST · строки 1902–1917

```
1904 Если (LevelsToRemoveScope && LevelsToRemoveScope->IsValid())
1906   Перебор — for (ULevel* Level : InLevels)
1908     Вызывает LevelsToRemoveScope->Levels.AddUnique(Level)
1910   Обновляет LevelsToRemoveScope->bResetTrans операцией |= с bResetTrans
1912 Иначе
1915   Вызывает EditorLevelUtils::RemoveLevelsFromWorld(InLevels, /*bClearSelection*/false, bResetTrans)
```

<a id="sym-1331820"></a>

## ULevelInstanceSubsystem::FLevelsToRemoveScope::FLevelsToRemoveScope

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1919 · function

```
ULevelInstanceSubsystem::FLevelsToRemoveScope::FLevelsToRemoveScope(ULevelInstanceSubsystem * InOwner)
```

Границы Ctags · строки 1919–1922

```
1922 Пустое тело функции.
```

<a id="sym-1331821"></a>

## ULevelInstanceSubsystem::FLevelsToRemoveScope::~FLevelsToRemoveScope

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1924 · function

```
ULevelInstanceSubsystem::FLevelsToRemoveScope::~FLevelsToRemoveScope()
```

Границы Ctags · строки 1924–1936

```
1926 Если (Levels.Num() > 0)
1928   Записывает в bIsBeingDestroyed значение true
1929   Объявляет — double StartTime = FPlatformTime::Seconds();
1930   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = Owner.Get();
1931   Вызывает check(LevelInstanceSubsystem)
1932   Вызывает LevelInstanceSubsystem->RemoveLevelsFromWorld(Levels, bResetTrans)
1933   Объявляет — double ElapsedTime = FPlatformTime::Seconds() - StartTime;
1934   Вызывает UE_LOGF(LogLevelInstance, Log, "Unloaded %ls levels in %ls seconds", *FText::AsNumber(Levels.Num()).ToString(), *FText::AsNumber(ElapsedTime).ToString())
```

<a id="sym-1331822"></a>

## ULevelInstanceSubsystem::CanMoveActorToLevel

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1938 · function

```
bool ULevelInstanceSubsystem::CanMoveActorToLevel(const AActor * Actor,FText * OutReason) const
```

AST · строки 1938–2011

```
1940 Если (Actor->IsA<ALevelInstancePivot>())
1942   Возвращает false
1945 Если (Actor->GetWorld() == GetWorld())
1947   Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
1949     Если (Actor->GetExternalDataLayerAsset())
1951       Если (OutReason != nullptr)
1953         Записывает в *OutReason значение LOCTEXT("CantMoveActorUsingExternalDataLayer", "Can't move Level Instance actor using External Data Layer")
1955       Возвращает false
1958     Если (IsEditingLevelInstance(LevelInstance))
1960       Если (OutReason != nullptr)
1962         Записывает в *OutReason значение LOCTEXT("CantMoveActorLevelEditing", "Can't move Level Instance actor while it is being edited")
1964       Возвращает false
1967     Если (IsEditingLevelInstancePropertyOverrides(LevelInstance))
1969       Если (OutReason != nullptr)
1971         Записывает в *OutReason значение LOCTEXT("CanMoveActorLevelPropertyOverries", "Can't move Level Instance actor while it is in property override edit")
1973       Возвращает false
1976     Объявляет — bool bEditingChildren = false;
1977     Вызывает ForEachLevelInstanceChild(LevelInstance, true, [this, &bEditingChildren](const ILevelInstanceInterface* ChildLevelInstance) { if (IsEditingLevelInstance(ChildLevelInstance)) { bEditingChildren = true; return false; } return true; })
1987     Если (bEditingChildren)
1989       Если (OutReason != nullptr)
1991         Записывает в *OutReason значение LOCTEXT("CantMoveActorToLevelChildEditing", "Can't move Level Instance actor while one of its child Level Instance is being edited")
1993       Возвращает false
1997   Если (ILevelInstanceInterface* ParentLevelInstance = GetParentLevelInstance(Actor))
1999     Если (ParentLevelInstance->IsEditingPropertyOverrides())
2001       Если (OutReason != nullptr)
2003         Записывает в *OutReason значение LOCTEXT("CanMoveActorToLevelParentPropertyOverrides", "Can't move actor while its parent is in property override edit")
2005       Возвращает false
2010 Возвращает true
```

<a id="sym-1331823"></a>

## ULevelInstanceSubsystem::CanMoveActorToLevel::__anoncad52e101102

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 1978 · function

```
ULevelInstanceSubsystem::CanMoveActorToLevel::__anoncad52e101102(const ILevelInstanceInterface* ChildLevelInstance)
```

Лямбда AST · строки 1978–1985

```
1977 Захват лямбды — [this, &bEditingChildren]
1979 Если (IsEditingLevelInstance(ChildLevelInstance))
1981   Записывает в bEditingChildren значение true
1982   Возвращает false
1984 Возвращает true
```

<a id="sym-1331824"></a>

## ULevelInstanceSubsystem::OnActorDeleted

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2013 · function

```
void ULevelInstanceSubsystem::OnActorDeleted(AActor * Actor)
```

AST · строки 2013–2056

```
2015 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
2017   Если (Actor->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
2021     Вызывает check(GIsReinstancing)
2022     Завершает вызов без значения
2026   Если (!LevelInstance->HasValidLevelInstanceID())
2028     Завершает вызов без значения
2031   Объявляет — const bool bAlreadyRooted = Actor->IsRooted();
2033   Если (!bAlreadyRooted)
2035     Вызывает Actor->AddToRoot()
2038   Объявляет — const bool bIsEditingLevelInstance = IsEditingLevelInstance(LevelInstance);
2040   Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("UnloadingLevelInstances", "Unloading Level Instances..."), !GetWorld()->IsGameWorld());
2041   Вызывает SlowTask.MakeDialogDelayed(1.0f)
2042   Вызывает check(!IsEditingLevelInstanceDirty(LevelInstance) && !HasDirtyChildrenLevelInstances(LevelInstance))
2043   Если (bIsEditingLevelInstance)
2045     Вызывает CommitLevelInstance(LevelInstance)
2048   Вызывает RequestUnloadLevelInstance(LevelInstance)
2051   Если (!bAlreadyRooted)
2053     Вызывает Actor->RemoveFromRoot()
```

<a id="sym-1331825"></a>

## ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2058 · function

```
bool ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage(UPackage * DirtyPackage,const UWorld * EditingWorld)
```

AST · строки 2058–2077

```
2060 Если (DirtyPackage == EditingWorld->GetOutermost())
2062   Возвращает false
2065 Объявляет — bool bIgnore = true;
2066 Вызывает ForEachObjectWithPackage(DirtyPackage, [&bIgnore, EditingWorld](UObject* Object) { if (Object->GetOutermostObject() == EditingWorld) { bIgnore = false; } return bIgnore; })
2076 Возвращает bIgnore
```

<a id="sym-1331826"></a>

## ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage::__anoncad52e101202

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2067 · function

```
ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage::__anoncad52e101202(UObject* Object)
```

Лямбда AST · строки 2067–2074

```
2066 Захват лямбды — [&bIgnore, EditingWorld]
2068 Если (Object->GetOutermostObject() == EditingWorld)
2070   Записывает в bIgnore значение false
2073 Возвращает bIgnore
```

<a id="sym-1331827"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::FLevelInstanceEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2079 · function

```
ULevelInstanceSubsystem::FLevelInstanceEdit::FLevelInstanceEdit(ULevelStreamingLevelInstanceEditor * InLevelStreaming,ILevelInstanceInterface * InLevelInstance)
```

Границы Ctags · строки 2079–2087

```
2082 Вызывает check(LevelStreaming->LevelInstanceID == InLevelInstance->GetLevelInstanceID())
2084 Вызывает InLevelInstance->GetLevelInstanceComponent()->UpdateEditFilter()
2085 Записывает в EditorObject значение NewObject<ULevelInstanceEditorObject>(GetTransientPackage(), NAME_None, RF_Transactional)
2086 Вызывает EditorObject->EnterEdit(GetEditWorld())
```

<a id="sym-1331828"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::~FLevelInstanceEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2089 · function

```
ULevelInstanceSubsystem::FLevelInstanceEdit::~FLevelInstanceEdit()
```

Границы Ctags · строки 2089–2096

```
2091 Вызывает EditorObject->ExitEdit()
2092 Если (LevelStreaming)
2094   Вызывает ULevelStreamingLevelInstanceEditor::Unload(LevelStreaming)
```

<a id="sym-1331829"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::GetEditWorld

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2098 · function

```
UWorld * ULevelInstanceSubsystem::FLevelInstanceEdit::GetEditWorld() const
```

Границы Ctags · строки 2098–2106

```
2100 Если (LevelStreaming && LevelStreaming->GetLoadedLevel())
2102   Возвращает LevelStreaming->GetLoadedLevel()->GetTypedOuter<UWorld>()
2105 Возвращает nullptr
```

<a id="sym-1331830"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::GetLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2108 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::FLevelInstanceEdit::GetLevelInstance() const
```

Границы Ctags · строки 2108–2111

```
2110 Возвращает Cast<ILevelInstanceInterface>(LevelInstanceActor)
```

<a id="sym-1331831"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::AddReferencedObjects

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2113 · function

```
void ULevelInstanceSubsystem::FLevelInstanceEdit::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 2113–2118

```
2115 Вызывает Collector.AddReferencedObject(EditorObject)
2116 Вызывает Collector.AddReferencedObject(LevelStreaming)
2117 Вызывает Collector.AddReferencedObject(LevelInstanceActor)
```

<a id="sym-1331832"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::CanDiscard

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2120 · function

```
bool ULevelInstanceSubsystem::FLevelInstanceEdit::CanDiscard(FText * OutReason) const
```

Возвращает результат EditorObject->CanDiscard с аргументами OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2120–2123

```
2122 Возвращает EditorObject->CanDiscard(OutReason)
```

<a id="sym-1331833"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::HasCommittedChanges

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2125 · function

```
bool ULevelInstanceSubsystem::FLevelInstanceEdit::HasCommittedChanges() const
```

Границы Ctags · строки 2125–2128

```
2127 Возвращает EditorObject->bCommittedChanges
```

<a id="sym-1331834"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::MarkCommittedChanges

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2130 · function

```
void ULevelInstanceSubsystem::FLevelInstanceEdit::MarkCommittedChanges()
```

Выполняет присваивание EditorObject->bCommittedChanges из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 2130–2133

```
2132 Записывает в EditorObject->bCommittedChanges значение true
```

<a id="sym-1331835"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::GetPackagesToSave

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2135 · function

```
void ULevelInstanceSubsystem::FLevelInstanceEdit::GetPackagesToSave(TArray<UPackage * > & OutPackagesToSave) const
```

Границы Ctags · строки 2135–2152

```
2137 Объявляет — const UWorld* EditingWorld = GetEditWorld();
2138 Вызывает check(EditingWorld)
2140 Вызывает FEditorFileUtils::GetDirtyPackages(OutPackagesToSave, [EditingWorld](UPackage* DirtyPackage) { return ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage(DirtyPackage, EditingWorld); })
2145 Перебор — for (const TWeakObjectPtr<UPackage>& WeakPackageToSave : EditorObject->OtherPackagesToSave)
2147   Если (UPackage* PackageToSave = WeakPackageToSave.Get())
2149     Вызывает OutPackagesToSave.Add(PackageToSave)
```

<a id="sym-1331836"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::GetPackagesToSave::__anoncad52e101302

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2141 · function

```
ULevelInstanceSubsystem::FLevelInstanceEdit::GetPackagesToSave::__anoncad52e101302(UPackage* DirtyPackage)
```

Лямбда AST · строки 2141–2143

```
2140 Захват лямбды — [EditingWorld]
2142 Возвращает ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage(DirtyPackage, EditingWorld)
```

<a id="sym-1331837"></a>

## ULevelInstanceSubsystem::GetLevelInstanceEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2154 · function

```
const ULevelInstanceSubsystem::FLevelInstanceEdit * ULevelInstanceSubsystem::GetLevelInstanceEdit(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 2154–2162

```
2156 Если (LevelInstance && LevelInstanceEdit && LevelInstanceEdit->GetLevelInstance() == LevelInstance)
2158   Возвращает LevelInstanceEdit.Get()
2161 Возвращает nullptr
```

<a id="sym-1331838"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverrideEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2164 · function

```
const ULevelInstanceSubsystem::FPropertyOverrideEdit * ULevelInstanceSubsystem::GetLevelInstancePropertyOverrideEdit(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 2164–2172

```
2166 Если (LevelInstance && PropertyOverrideEdit && PropertyOverrideEdit->GetLevelInstance() == LevelInstance)
2168   Возвращает PropertyOverrideEdit.Get()
2171 Возвращает nullptr
```

<a id="sym-1331839"></a>

## ULevelInstanceSubsystem::IsEditingLevelInstanceDirty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2174 · function

```
bool ULevelInstanceSubsystem::IsEditingLevelInstanceDirty(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 2174–2183

```
2176 Объявляет — const FLevelInstanceEdit* CurrentEdit = GetLevelInstanceEdit(LevelInstance);
2177 Если (!CurrentEdit)
2179   Возвращает false
2182 Возвращает IsLevelInstanceEditDirty(CurrentEdit)
```

<a id="sym-1331840"></a>

## ULevelInstanceSubsystem::IsLevelInstanceEditDirty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2185 · function

```
bool ULevelInstanceSubsystem::IsLevelInstanceEditDirty(const FLevelInstanceEdit * InLevelInstanceEdit) const
```

AST · строки 2185–2190

```
2187 Объявляет — TArray<UPackage*> OutPackagesToSave;
2188 Вызывает InLevelInstanceEdit->GetPackagesToSave(OutPackagesToSave)
2189 Возвращает OutPackagesToSave.Num() > 0
```

<a id="sym-1331841"></a>

## ULevelInstanceSubsystem::GetEditingLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2192 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetEditingLevelInstance() const
```

AST · строки 2192–2200

```
2194 Если (LevelInstanceEdit)
2196   Возвращает LevelInstanceEdit->GetLevelInstance()
2199 Возвращает nullptr
```

<a id="sym-1331842"></a>

## ULevelInstanceSubsystem::PromptUserForCommit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2202 · function

```
bool ULevelInstanceSubsystem::PromptUserForCommit(const FLevelInstanceEdit * InLevelInstanceEdit,bool & bOutDiscard,bool bForceCommit) const
```

AST · строки 2202–2228

```
2204 Записывает в bOutDiscard значение false
2206 Если (!IsLevelInstanceEditDirty(InLevelInstanceEdit))
2208   Возвращает true
2212 Если (CanCommitLevelInstance(InLevelInstanceEdit->GetLevelInstance(), /*bDiscardEdits=*/true))
2215   Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open( bForceCommit ? EAppMsgType::YesNo : EAppMsgType::YesNoCancel, LOCTEXT("CommitOrDiscardChangesMsg", "Unsaved Level changes will get discarded. Do you want to save them now?"), LOCTEXT("CommitOrDiscardChangesTitle", "Save changes?"));
2218   Если (Ret == EAppReturnType::Cancel && !bForceCommit)
2220     Возвращает false
2223   Записывает в bOutDiscard значение (Ret != EAppReturnType::Yes)
2227 Возвращает true
```

<a id="sym-1331843"></a>

## ULevelInstanceSubsystem::PromptUserForCommitPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2230 · function

```
bool ULevelInstanceSubsystem::PromptUserForCommitPropertyOverrides(const FPropertyOverrideEdit * InPropertyOverrideEdit,bool & bOutDiscard,bool bForceCommit) const
```

AST · строки 2230–2256

```
2232 Записывает в bOutDiscard значение false
2234 Если (!InPropertyOverrideEdit->IsDirty())
2236   Возвращает true
2240 Если (CanCommitLevelInstancePropertyOverrides(InPropertyOverrideEdit->GetLevelInstance(), /*bDiscardEdits=*/true))
2243   Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open( bForceCommit ? EAppMsgType::YesNo : EAppMsgType::YesNoCancel, LOCTEXT("CommitOrDiscardPropertyOverrideChangesMsg", "Unsaved Property override changes will get discarded. Do you want to save them now?"), LOCTEXT("CommitOrDiscardPropertyOverrideChangesTitle", "Save changes?"));
2246   Если (Ret == EAppReturnType::Cancel && !bForceCommit)
2248     Возвращает false
2251   Записывает в bOutDiscard значение (Ret != EAppReturnType::Yes)
2255 Возвращает true
```

<a id="sym-1331844"></a>

## ULevelInstanceSubsystem::CanEditLevelInstanceCommon

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2258 · function

```
bool ULevelInstanceSubsystem::CanEditLevelInstanceCommon(const ILevelInstanceInterface * LevelInstance,FText * OutReason) const
```

AST · строки 2258–2285

```
2261 Если (GetWorld()->WorldType != EWorldType::Editor)
2263   Возвращает false
2266 Если (IsEditingLevelInstance(LevelInstance))
2268   Если (OutReason)
2270     Записывает в *OutReason значение FText::Format(LOCTEXT("CanEditLevelInstanceAlreadyBeingEdited", "This level instance is already being edited.\n\nAsset path: {0}"), FText::FromString(LevelInstance->GetWorldAssetPackage()))
2272   Возвращает false
2275 Если (IsEditingLevelInstancePropertyOverrides(LevelInstance))
2277   Если (OutReason)
2279     Записывает в *OutReason значение FText::Format(LOCTEXT("CanEditLevelInstanceAlreadyBeingOverriden", "This level instance is already being overridden.\n\nAsset path: {0}"), FText::FromString(LevelInstance->GetWorldAssetPackage()))
2281   Возвращает false
2284 Возвращает true
```

<a id="sym-1331845"></a>

## ULevelInstanceSubsystem::CanEditLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2287 · function

```
bool ULevelInstanceSubsystem::CanEditLevelInstance(const ILevelInstanceInterface * LevelInstance,FText * OutReason) const
```

AST · строки 2287–2343

```
2289 Если (!CanEditLevelInstanceCommon(LevelInstance, OutReason))
2291   Возвращает false
2294 Если (LevelInstance->IsWorldAssetValid())
2296   Объявляет — const FString WorldAssetPackage = LevelInstance->GetWorldAssetPackage();
2298   Если (GetWorld()->PersistentLevel->GetPackage()->GetName() == WorldAssetPackage)
2300     Если (OutReason)
2302       Записывает в *OutReason значение FText::Format(LOCTEXT("CanEditLevelInstancePersistentLevel", "The Persistent level and the Level Instance are the same ({0})."), FText::FromString(WorldAssetPackage))
2304     Возвращает false
2307   Если (FLevelUtils::FindStreamingLevel(GetWorld(), *WorldAssetPackage))
2309     Если (OutReason)
2311       Записывает в *OutReason значение FText::Format(LOCTEXT("CanEditLevelInstanceAlreadyExists", "The same level was added to world outside of Level Instances ({0})."), FText::FromString(WorldAssetPackage))
2313     Возвращает false
2316   Объявляет — FPackagePath WorldAssetPath;
2317   Если (!FPackagePath::TryFromPackageName(WorldAssetPackage, WorldAssetPath) || !FPackageName::DoesPackageExist(WorldAssetPath))
2319     Если (OutReason)
2321       Записывает в *OutReason значение FText::Format(LOCTEXT("CanEditLevelInstanceInvalidAsset", "Level Instance asset is invalid ({0})."), FText::FromString(WorldAssetPackage))
2323     Возвращает false
2326   Если (!Cast<APackedLevelActor>(LevelInstance) && ULevel::GetIsLevelPartitionedFromPackage(*WorldAssetPackage) && !ULevel::GetIsStreamingDisabledFromPackage(*WorldAssetPackage))
2330     Объявляет — ILevelInstanceEditorModule& EditorModule = FModuleManager::GetModuleChecked<ILevelInstanceEditorModule>("LevelInstanceEditor");
2331     Если (!EditorModule.IsEditInPlaceStreamingEnabled())
2333       Если (OutReason)
2335         Записывает в *OutReason значение FText::Format(LOCTEXT("CanEditLevelInstanceWithStreamingEnabled", "Level Instance can't be edited in place because it has streaming enabled ({0})"), FText::FromString(WorldAssetPackage))
2337       Возвращает false
2342 Возвращает true
```

<a id="sym-1331846"></a>

## ULevelInstanceSubsystem::IsSubSelectionEnabled

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2345 · function

```
bool ULevelInstanceSubsystem::IsSubSelectionEnabled() const
```

AST · строки 2345–2349

```
2347 Объявляет — ILevelInstanceEditorModule& EditorModule = FModuleManager::GetModuleChecked<ILevelInstanceEditorModule>("LevelInstanceEditor");
2348 Возвращает EditorModule.IsSubSelectionEnabled()
```

<a id="sym-1331847"></a>

## ULevelInstanceSubsystem::CanEditLevelInstancePropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2351 · function

```
bool ULevelInstanceSubsystem::CanEditLevelInstancePropertyOverrides(const ILevelInstanceInterface * LevelInstance,FText * OutReason) const
```

AST · строки 2351–2418

```
2353 Если (!CanEditLevelInstanceCommon(LevelInstance, OutReason))
2355   Возвращает false
2358 Если (!ULevelInstanceSettings::Get()->IsLevelInstancePropertyOverrideSettingEnabled())
2360   Если (OutReason)
2362     Записывает в *OutReason значение LOCTEXT("LevelInstanceNotEnabledPropertyOverrides", "Check the \"Enable Level Instance Property Overrides\" Editor Setting")
2364   Возвращает false
2367 Если (!ULevelInstanceSettings::Get()->IsPropertyOverridePolicyDefined())
2369   Если (OutReason)
2371     Записывает в *OutReason значение LOCTEXT("LevelInstanceProvidePolicyClass", "Provide an override policy class in your DefaultEngine.ini file.\nFor ex. under [/Script/Engine.LevelInstanceSettings], add PropertyOverridePolicyClass=/Script/Engine.LevelInstancePropertyOverrideSamplePolicy")
2373   Возвращает false
2376 Если (!LevelInstance->SupportsPropertyOverrides())
2378   Если (OutReason)
2380     Записывает в *OutReason значение LOCTEXT("LevelInstanceNoSupportPropertyOverrides", "Level Instance does not support property overrides")
2382   Возвращает false
2385 Объявляет — const ILevelInstanceInterface* TopLevelAncestor = nullptr;
2386 Объявляет — bool bAllWorldPartitions = true;
2387 Вызывает ForEachLevelInstanceAncestorsAndSelf(CastChecked<AActor>(LevelInstance), [this, &bAllWorldPartitions, &TopLevelAncestor](const ILevelInstanceInterface* AncestorOrSelf) { // Get the level loaded by this Level Instance ULevel* LoadedLevel = GetLevelInstanceLevel(AncestorOrSelf); // Check that it is World Partitioned bAllWorldPartitions &= LoadedLevel && !!LoadedLevel->GetWorldPartition(); TopLevelAncestor = AncestorOrSelf; return bAllWorldPartitions; })
2399 Если (!bAllWorldPartitions || !GetWorld()->IsPartitionedWorld())
2401   Если (OutReason)
2403     Записывает в *OutReason значение LOCTEXT("LevelInstancePropertyOverridesWorldPartitionOnly", "Overrides are only supported for levels that use World Partition.")
2405   Возвращает false
2408 Если (GetWorld()->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
2410   Если (OutReason)
2412     Записывает в *OutReason значение LOCTEXT("LevelInstancePropertyOverridesNewlyCreated", "Overrides are only supported for saved levels. Save the level first.")
2414   Возвращает false
2417 Возвращает true
```

<a id="sym-1331848"></a>

## ULevelInstanceSubsystem::CanEditLevelInstancePropertyOverrides::__anoncad52e101402

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2388 · function

```
ULevelInstanceSubsystem::CanEditLevelInstancePropertyOverrides::__anoncad52e101402(const ILevelInstanceInterface* AncestorOrSelf)
```

Лямбда AST · строки 2388–2396

```
2387 Захват лямбды — [this, &bAllWorldPartitions, &TopLevelAncestor]
2390 Объявляет — ULevel* LoadedLevel = GetLevelInstanceLevel(AncestorOrSelf);
2392 Обновляет bAllWorldPartitions операцией &= с LoadedLevel && !!LoadedLevel->GetWorldPartition()
2394 Записывает в TopLevelAncestor значение AncestorOrSelf
2395 Возвращает bAllWorldPartitions
```

<a id="sym-1331849"></a>

## ULevelInstanceSubsystem::CanCommitLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2420 · function

```
bool ULevelInstanceSubsystem::CanCommitLevelInstance(const ILevelInstanceInterface * LevelInstance,bool bDiscardEdits,FText * OutReason) const
```

AST · строки 2420–2432

```
2422 Если (const FLevelInstanceEdit* CurrentEdit = GetLevelInstanceEdit(LevelInstance))
2424   Возвращает !bDiscardEdits || CurrentEdit->CanDiscard(OutReason)
2427 Если (OutReason)
2429   Записывает в *OutReason значение LOCTEXT("CanCommitLevelInstanceNotEditing", "Level Instance is not currently being edited")
2431 Возвращает false
```

<a id="sym-1331850"></a>

## ULevelInstanceSubsystem::CanCommitLevelInstancePropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2434 · function

```
bool ULevelInstanceSubsystem::CanCommitLevelInstancePropertyOverrides(const ILevelInstanceInterface * LevelInstance,bool bDiscardEdits,FText * OutReason) const
```

AST · строки 2434–2446

```
2436 Если (const FPropertyOverrideEdit* CurrentEdit = GetLevelInstancePropertyOverrideEdit(LevelInstance))
2438   Возвращает !bDiscardEdits || CurrentEdit->CanDiscard(OutReason)
2441 Если (OutReason)
2443   Записывает в *OutReason значение LOCTEXT("CanCommitLevelInstanceNotOverriding", "Level Instance is not currently in property override edit")
2445 Возвращает false
```

<a id="sym-1331851"></a>

## ULevelInstanceSubsystem::EditLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2448 · function

```
void ULevelInstanceSubsystem::EditLevelInstance(ILevelInstanceInterface * LevelInstance,TWeakObjectPtr<AActor> ContextActorPtr)
```

AST · строки 2448–2451

```
2450 Вызывает EditLevelInstanceInternal(LevelInstance, ContextActorPtr, FString(), false)
```

<a id="sym-1331852"></a>

## ULevelInstanceSubsystem::EditLevelInstanceInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2453 · function

```
bool ULevelInstanceSubsystem::EditLevelInstanceInternal(ILevelInstanceInterface * LevelInstance,TWeakObjectPtr<AActor> ContextActorPtr,const FString & InActorNameToSelect,bool bRecursive)
```

AST · строки 2453–2587

```
2455 Вызывает check(CanEditLevelInstance(LevelInstance))
2457 Объявляет — const FLevelInstanceID EditLevelInstanceID = LevelInstance->GetLevelInstanceID();
2459 Объявляет — bool bDiscard = false;
2460 Объявляет — bool bDiscardPropertyOverride = false;
2463 Если (PropertyOverrideEdit && !PromptUserForCommitPropertyOverrides(PropertyOverrideEdit.Get(), bDiscardPropertyOverride))
2465   Возвращает false
2469 Если (LevelInstanceEdit && !PromptUserForCommit(LevelInstanceEdit.Get(), bDiscard))
2471   Возвращает false
2475 Если (PropertyOverrideEdit && !CommitLevelInstancePropertyOverridesInternal(PropertyOverrideEdit, bDiscardPropertyOverride))
2477   Возвращает false
2479 Вызывает check(!PropertyOverrideEdit)
2482 Записывает в LevelInstance значение GetLevelInstance(EditLevelInstanceID)
2484 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("BeginEditLevelInstance", "Loading Level Instance for edit..."), !GetWorld()->IsGameWorld());
2485 Вызывает SlowTask.MakeDialog()
2488 Объявляет — FString ActorNameToSelect = GetActorNameToSelectFromContext(LevelInstance, ContextActorPtr.Get(), InActorNameToSelect);
2491 Вызывает GEditor->SelectNone(true, true)
2494 Если (!bRecursive)
2496   Объявляет — TArray<FLevelInstanceID> AncestorIDs;
2497   Вызывает ForEachLevelInstanceAncestors(CastChecked<AActor>(LevelInstance), [&AncestorIDs](ILevelInstanceInterface* InAncestor) { AncestorIDs.Add(InAncestor->GetLevelInstanceID()); return true; })
2503   Перебор — for (const FLevelInstanceID& AncestorID : AncestorIDs)
2505     Вызывает OnEditChild(AncestorID)
2510 Если (LevelInstanceEdit)
2513   Вызывает check(!bRecursive)
2516   Объявляет — FWorldPartitionReference CurrentEditLevelInstanceActorRef = CurrentEditLevelInstanceActor;
2518   Вызывает CommitLevelInstanceInternal(LevelInstanceEdit, bDiscard)
2520   Объявляет — ILevelInstanceInterface* LevelInstanceToEdit = GetLevelInstance(EditLevelInstanceID);
2521   Вызывает check(LevelInstanceToEdit)
2523   Возвращает EditLevelInstanceInternal(LevelInstanceToEdit, nullptr, ActorNameToSelect, /*bRecursive=*/true)
2527 Вызывает LevelInstancesToUnload.Remove(EditLevelInstanceID)
2528 Вызывает LevelInstancesToLoadOrUpdate.Remove(LevelInstance)
2530 Вызывает UnloadLevelInstance(EditLevelInstanceID)
2533 Вызывает UActorEditorContextSubsystem::Get()->PushContext()
2536 Объявляет — ULevelStreamingLevelInstanceEditor* LevelStreaming = ULevelStreamingLevelInstanceEditor::Load(LevelInstance);
2537 Если (!LevelStreaming)
2539   Вызывает UActorEditorContextSubsystem::Get()->PopContext()
2540   Вызывает LevelInstance->LoadLevelInstance()
2541   Возвращает false
2544 Вызывает check(LevelInstanceEdit.IsValid())
2545 Вызывает check(LevelInstanceEdit->GetLevelInstance() == LevelInstance)
2546 Вызывает check(LevelInstanceEdit->LevelStreaming == LevelStreaming)
2549 Вызывает SelectActorFromActorName(LevelInstance, ActorNameToSelect)
2551 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
2552 Вызывает LevelInstanceActor->SetIsTemporarilyHiddenInEditor(false)
2555 Вызывает LevelInstance->OnEdit()
2557 Перебор — for (const auto& Actor : LevelStreaming->LoadedLevel->Actors)
2559   Объявляет — const bool bEditing = true;
2560   Если (Actor)
2562     Вызывает Actor->PushLevelInstanceEditingStateToProxies(bEditing)
2567 Вызывает GEditor->ResetTransaction(LOCTEXT("LevelInstanceEditResetTrans", "Edit Level Instance"))
2569 Вызывает ResetLoadersForWorldAsset(LevelInstance->GetWorldAsset().GetLongPackageName())
2571 Если (UWorldPartition* WorldPartition = LevelInstanceActor->GetWorld()->GetWorldPartition(); WorldPartition && WorldPartition->IsMainWorldPartition())
2573   Объявляет — AActor* TopLevelInstanceActor = LevelInstanceActor;
2574   Цикл с условием — while (AActor* CurrentTopLevelInstanceActor = Cast<AActor>(GetParentLevelInstance(TopLevelInstanceActor)))
2576     Записывает в TopLevelInstanceActor значение CurrentTopLevelInstanceActor
2579   Если (FWorldPartitionActorDescInstance* TopLevelInstanceActorDescInstance = WorldPartition->GetActorDescInstance(TopLevelInstanceActor->GetActorGuid()))
2581     Вызывает check(!CurrentEditLevelInstanceActor.IsValid())
2582     Записывает в CurrentEditLevelInstanceActor значение FWorldPartitionReference(TopLevelInstanceActorDescInstance->GetContainerInstance(), TopLevelInstanceActorDescInstance->GetGuid())
2586 Возвращает true
```

<a id="sym-1331853"></a>

## ULevelInstanceSubsystem::EditLevelInstanceInternal::__anoncad52e101502

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2498 · function

```
ULevelInstanceSubsystem::EditLevelInstanceInternal::__anoncad52e101502(ILevelInstanceInterface* InAncestor)
```

Лямбда AST · строки 2498–2501

```
2497 Захват лямбды — [&AncestorIDs]
2499 Вызывает AncestorIDs.Add(InAncestor->GetLevelInstanceID())
2500 Возвращает true
```

<a id="sym-1331854"></a>

## ULevelInstanceSubsystem::ResetLoadersForWorldAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2589 · function

```
void ULevelInstanceSubsystem::ResetLoadersForWorldAsset(const FString & WorldAsset)
```

AST · строки 2589–2602

```
2591 Цикл — for (TObjectIterator<UWorld> It(RF_ClassDefaultObject | RF_ArchetypeObject, true); It; ++It)
2593   Объявляет — UWorld* CurrentWorld = *It;
2594   Если (IsValid(CurrentWorld))
2596     Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = CurrentWorld->GetSubsystem<ULevelInstanceSubsystem>())
2598       Вызывает LevelInstanceSubsystem->ResetLoadersForWorldAssetInternal(WorldAsset)
```

<a id="sym-1331855"></a>

## ULevelInstanceSubsystem::ResetLoadersForWorldAssetInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2604 · function

```
void ULevelInstanceSubsystem::ResetLoadersForWorldAssetInternal(const FString & WorldAsset)
```

AST · строки 2604–2613

```
2606 Перебор — for (const auto& [LevelInstanceID, LoadedLevelInstance] : LoadedLevelInstances)
2608   Если (LoadedLevelInstance.LevelStreaming && LoadedLevelInstance.LevelStreaming->PackageNameToLoad.ToString() == WorldAsset)
2610     Вызывает LoadedLevelInstance.LevelStreaming->ResetLevelInstanceLoaders()
```

<a id="sym-1331856"></a>

## ULevelInstanceSubsystem::CommitLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2615 · function

```
bool ULevelInstanceSubsystem::CommitLevelInstance(ILevelInstanceInterface * LevelInstance,bool bDiscardEdits,TSet<FName> * DirtyPackages)
```

AST · строки 2615–2625

```
2617 Если (GetEditingLevelInstance() == LevelInstance)
2619   Вызывает check(LevelInstanceEdit.Get() == GetLevelInstanceEdit(LevelInstance))
2620   Вызывает check(CanCommitLevelInstance(LevelInstance))
2621   Возвращает CommitLevelInstanceInternal(LevelInstanceEdit, bDiscardEdits, /*bDiscardOnFailure=*/false, DirtyPackages)
2624 Возвращает false
```

<a id="sym-1331857"></a>

## ULevelInstanceSubsystem::CommitLevelInstanceInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2627 · function

```
bool ULevelInstanceSubsystem::CommitLevelInstanceInternal(TUniquePtr<FLevelInstanceEdit> & InLevelInstanceEdit,bool bDiscardEdits,bool bDiscardOnFailure,TSet<FName> * DirtyPackages)
```

AST · строки 2627–2827

```
2629 Объявляет — TGuardValue<bool> CommitScope(bIsCommittingLevelInstance, true);
2630 Объявляет — ILevelInstanceInterface* LevelInstance = InLevelInstanceEdit->GetLevelInstance();
2631 Вызывает check(InLevelInstanceEdit)
2632 Объявляет — UWorld* EditingWorld = InLevelInstanceEdit->GetEditWorld();
2633 Вызывает check(EditingWorld)
2636 Если (!InLevelInstanceEdit->CanDiscard())
2638   Записывает в bDiscardEdits значение false
2642 Объявляет — bool bChangesCommitted = false;
2643 Если (PropertyOverrideEdit)
2645   Обновляет bChangesCommitted операцией |= с CommitLevelInstancePropertyOverridesInternal(PropertyOverrideEdit, bDiscardEdits)
2646   Вызывает check(!PropertyOverrideEdit)
2650 Объявляет — TSet<FName> PackagesToSave;
2653 Объявляет — TArray<UPackage*> EditPackagesToSave;
2654 Вызывает InLevelInstanceEdit->GetPackagesToSave(EditPackagesToSave)
2655 Перебор — for (UPackage* PackageToSave : EditPackagesToSave)
2657   Вызывает PackagesToSave.Add(PackageToSave->GetFName())
2661 Если (DirtyPackages)
2663   Вызывает PackagesToSave.Append(*DirtyPackages)
2666 Объявляет — const FString WorldAssetPackageStr = LevelInstance->GetWorldAssetPackage();
2667 Объявляет — const FName WorldAssetPackage(*WorldAssetPackageStr);
2670 Объявляет — const FLevelInstanceID LevelInstanceID = LevelInstance->GetLevelInstanceID();
2673 Обновляет bChangesCommitted операцией |= с InLevelInstanceEdit->HasCommittedChanges()
2674 Если (PackagesToSave.Num() > 0 && !bDiscardEdits)
2676   Объявляет — const bool bPromptUserToSave = false;
2677   Объявляет — const bool bSaveMapPackages = true;
2678   Объявляет — const bool bSaveContentPackages = true;
2679   Объявляет — const bool bFastSave = false;
2680   Объявляет — const bool bNotifyNoPackagesSaved = false;
2681   Объявляет — const bool bCanBeDeclined = true;
2683   Объявляет — bool bSaveSucceeded = FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, nullptr, [&PackagesToSave, EditingWorld](UPackage* DirtyPackage) { if (PackagesToSave.Contains(DirtyPackage->GetFName())) { return false; } return ShouldIgnoreDirtyPackage(DirtyPackage, EditingWorld); });
2693   Если (!bSaveSucceeded && !bDiscardOnFailure)
2695     Возвращает false
2699   Обновляет bChangesCommitted операцией |= с bSaveSucceeded
2702 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("EndEditLevelInstance", "Unloading Level..."), !GetWorld()->IsGameWorld());
2703 Вызывает SlowTask.MakeDialog()
2706 Вызывает GEditor->SelectNone(true, true)
2709 Вызывает BroadcastOnLevelInstanceEditModeChanged(LevelInstance, ILevelInstanceEditorModule::ELevelInstanceEditMode::None)
2710 Вызывает InLevelInstanceEdit.Reset()
2712 Если (bChangesCommitted)
2714   Вызывает ULevel::ScanLevelAssets(WorldAssetPackageStr)
2718 Вызывает LevelInstance->OnCommit(bChangesCommitted)
2720 Если (GLevelInstanceShouldAutoUpdatePackedBlueprintsOnCommit && bChangesCommitted)
2722   Объявляет — ILevelInstanceEditorModule& EditorModule = FModuleManager::LoadModuleChecked<ILevelInstanceEditorModule>("LevelInstanceEditor");
2723   Вызывает EditorModule.UpdateAllPackedLevelActorsForWorldAsset(LevelInstance->GetWorldAsset())
2727 Записывает в LevelInstance значение GetLevelInstance(LevelInstanceID)
2730 Вызывает UActorDescContainerSubsystem::GetChecked().NotifyContainerUpdated(WorldAssetPackage)
2732 Объявляет — TMap<ULevelInstanceSubsystem*, TArray<FLevelInstanceID>> LevelInstancesToUpdate;
2734 Цикл — for (TObjectIterator<UWorld> It(RF_ClassDefaultObject | RF_ArchetypeObject, true); It; ++It)
2736   Объявляет — UWorld* CurrentWorld = *It;
2737   Если (IsValid(CurrentWorld))
2739     Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = CurrentWorld->GetSubsystem<ULevelInstanceSubsystem>())
2741       Объявляет — TArray<ILevelInstanceInterface*> WorldLevelInstances = LevelInstanceSubsystem->GetLevelInstances(WorldAssetPackageStr);
2742       Перебор — for (ILevelInstanceInterface* CurrentLevelInstance : WorldLevelInstances)
2744         Если (CurrentLevelInstance == LevelInstance || bChangesCommitted)
2746           Вызывает LevelInstancesToUpdate.FindOrAdd(LevelInstanceSubsystem).Add(CurrentLevelInstance->GetLevelInstanceID())
2754 Перебор — for (const auto& KeyValuePair : LevelInstancesToUpdate)
2756   Перебор — for (const FLevelInstanceID& LevelInstanceIDToUpdate : KeyValuePair.Value)
2758     Если (ILevelInstanceInterface* LevelInstanceToUpdate = KeyValuePair.Key->GetLevelInstance(LevelInstanceIDToUpdate))
2760       Вызывает LevelInstanceToUpdate->UpdateLevelInstanceFromWorldAsset()
2765 Записывает в LevelInstance значение GetLevelInstance(LevelInstanceID)
2768 Объявляет — FLevelInstanceID LevelInstanceToSelectID = LevelInstanceID;
2769 Объявляет — TArray<FLevelInstanceID> AncestorIDs;
2770 Вызывает ForEachLevelInstanceAncestors(CastChecked<AActor>(LevelInstance), [&LevelInstanceToSelectID, &AncestorIDs](ILevelInstanceInterface* AncestorLevelInstance) { LevelInstanceToSelectID = AncestorLevelInstance->GetLevelInstanceID(); AncestorIDs.Add(AncestorLevelInstance->GetLevelInstanceID()); return true; })
2777 Перебор — for (const FLevelInstanceID& AncestorID : AncestorIDs)
2779   Вызывает OnCommitChild(AncestorID, bChangesCommitted)
2782 Вызывает CurrentEditLevelInstanceActor.Reset()
2784 Если (ILevelInstanceInterface* LevelInstanceToSelect = GetLevelInstance(LevelInstanceToSelectID))
2786   Вызывает GEditor->SelectActor(CastChecked<AActor>(LevelInstanceToSelect), true, true)
2790 Вызывает BlockOnLoading()
2793 Если (bChangesCommitted)
2795   Вызывает LevelInstanceChangedEvent.Broadcast(WorldAssetPackage)
2798   Перебор — for (const auto& KeyValuePair : LevelInstancesToUpdate)
2800     Объявляет — TArray<ILevelInstanceInterface*> UpdatedLevelInstances;
2801     Перебор — for (const FLevelInstanceID& UpdatedLevelInstanceID : KeyValuePair.Value)
2803       Если (ILevelInstanceInterface* UpdatedLevelInstance = KeyValuePair.Key->GetLevelInstance(UpdatedLevelInstanceID))
2805         Вызывает UpdatedLevelInstances.Add(UpdatedLevelInstance)
2809     Если (UpdatedLevelInstances.Num() > 0)
2811       Вызывает KeyValuePair.Key->LevelInstancesUpdatedEvent.Broadcast(UpdatedLevelInstances)
2815 Иначе
2817   Записывает в LevelInstance значение GetLevelInstance(LevelInstanceID)
2818   Вызывает LevelInstanceEditCancelled.Broadcast(LevelInstance, /*bHasDiscardedChanges=*/!PackagesToSave.IsEmpty())
2821 Вызывает GEngine->BroadcastLevelActorListChanged()
2824 Вызывает UActorEditorContextSubsystem::Get()->PopContext()
2826 Возвращает true
```

<a id="sym-1331858"></a>

## ULevelInstanceSubsystem::CommitLevelInstanceInternal::__anoncad52e101602

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2685 · function

```
ULevelInstanceSubsystem::CommitLevelInstanceInternal::__anoncad52e101602(UPackage* DirtyPackage)
```

Лямбда AST · строки 2685–2691

```
2684 Захват лямбды — [&PackagesToSave, EditingWorld]
2686 Если (PackagesToSave.Contains(DirtyPackage->GetFName()))
2688   Возвращает false
2690 Возвращает ShouldIgnoreDirtyPackage(DirtyPackage, EditingWorld)
```

<a id="sym-1331859"></a>

## ULevelInstanceSubsystem::CommitLevelInstanceInternal::__anoncad52e101702

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2771 · function

```
ULevelInstanceSubsystem::CommitLevelInstanceInternal::__anoncad52e101702(ILevelInstanceInterface* AncestorLevelInstance)
```

Лямбда AST · строки 2771–2775

```
2770 Захват лямбды — [&LevelInstanceToSelectID, &AncestorIDs]
2772 Записывает в LevelInstanceToSelectID значение AncestorLevelInstance->GetLevelInstanceID()
2773 Вызывает AncestorIDs.Add(AncestorLevelInstance->GetLevelInstanceID())
2774 Возвращает true
```

<a id="sym-1331860"></a>

## ULevelInstanceSubsystem::GetParentLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2829 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetParentLevelInstance(const AActor * Actor) const
```

AST · строки 2829–2835

```
2831 Вызывает check(Actor)
2832 Объявляет — const ULevel* OwningLevel = Actor->GetLevel();
2833 Вызывает check(OwningLevel)
2834 Возвращает GetOwningLevelInstance(OwningLevel)
```

<a id="sym-1331861"></a>

## ULevelInstanceSubsystem::BlockOnLoading

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2837 · function

```
void ULevelInstanceSubsystem::BlockOnLoading()
```

AST · строки 2837–2847

```
2840 Объявляет — TGuardValue<ITransaction*> TransactionGuard(GUndo, nullptr);
2843 Цикл с условием — while (LevelInstancesToLoadOrUpdate.Num())
2845   Вызывает OnUpdateStreamingState()
```

<a id="sym-1331862"></a>

## ULevelInstanceSubsystem::BlockLoadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2849 · function

```
void ULevelInstanceSubsystem::BlockLoadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

AST · строки 2849–2855

```
2851 Вызывает check(!LevelInstance->IsEditing())
2852 Вызывает RequestLoadLevelInstance(LevelInstance, true)
2854 Вызывает BlockOnLoading()
```

<a id="sym-1331863"></a>

## ULevelInstanceSubsystem::BlockUnloadLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2857 · function

```
void ULevelInstanceSubsystem::BlockUnloadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

AST · строки 2857–2863

```
2859 Вызывает check(!LevelInstance->IsEditing())
2860 Вызывает RequestUnloadLevelInstance(LevelInstance)
2862 Вызывает BlockOnLoading()
```

<a id="sym-1331864"></a>

## ULevelInstanceSubsystem::HasChildEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2865 · function

```
bool ULevelInstanceSubsystem::HasChildEdit(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 2865–2869

```
2867 Объявляет — const int32* ChildEditCountPtr = ChildEdits.Find(LevelInstance->GetLevelInstanceID());
2868 Возвращает ChildEditCountPtr && *ChildEditCountPtr
```

<a id="sym-1331865"></a>

## ULevelInstanceSubsystem::HasParentEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2871 · function

```
bool ULevelInstanceSubsystem::HasParentEdit(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 2871–2883

```
2873 Объявляет — bool bResult = false;
2875 Объявляет — const AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
2876 Вызывает ForEachLevelInstanceAncestors(LevelInstanceActor, [LevelInstance, &bResult](const ILevelInstanceInterface* Ancestor) { bResult = Ancestor->IsEditing(); return !bResult; })
2882 Возвращает bResult
```

<a id="sym-1331866"></a>

## ULevelInstanceSubsystem::HasParentEdit::__anoncad52e101802

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2877 · function

```
ULevelInstanceSubsystem::HasParentEdit::__anoncad52e101802(const ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 2877–2880

```
2876 Захват лямбды — [LevelInstance, &bResult]
2878 Записывает в bResult значение Ancestor->IsEditing()
2879 Возвращает !bResult
```

<a id="sym-1331867"></a>

## ULevelInstanceSubsystem::HasParentPropertyOverridesEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2885 · function

```
bool ULevelInstanceSubsystem::HasParentPropertyOverridesEdit(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 2885–2897

```
2887 Объявляет — bool bResult = false;
2889 Объявляет — const AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
2890 Вызывает ForEachLevelInstanceAncestors(LevelInstanceActor, [LevelInstance, &bResult](const ILevelInstanceInterface* Ancestor) { bResult = Ancestor->IsEditingPropertyOverrides(); return !bResult; })
2896 Возвращает bResult
```

<a id="sym-1331868"></a>

## ULevelInstanceSubsystem::HasParentPropertyOverridesEdit::__anoncad52e101902

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2891 · function

```
ULevelInstanceSubsystem::HasParentPropertyOverridesEdit::__anoncad52e101902(const ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 2891–2894

```
2890 Захват лямбды — [LevelInstance, &bResult]
2892 Записывает в bResult значение Ancestor->IsEditingPropertyOverrides()
2893 Возвращает !bResult
```

<a id="sym-1331869"></a>

## ULevelInstanceSubsystem::OnCommitChild

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2899 · function

```
void ULevelInstanceSubsystem::OnCommitChild(const FLevelInstanceID & LevelInstanceID,bool bChildChanged)
```

AST · строки 2899–2909

```
2901 Объявляет — int32& ChildEditCount = ChildEdits.FindChecked(LevelInstanceID);
2902 Вызывает check(ChildEditCount > 0)
2903 Операция — ChildEditCount--
2905 Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance(LevelInstanceID))
2907   Вызывает LevelInstance->OnCommitChild(bChildChanged)
```

<a id="sym-1331870"></a>

## ULevelInstanceSubsystem::OnEditChild

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2911 · function

```
void ULevelInstanceSubsystem::OnEditChild(const FLevelInstanceID & LevelInstanceID)
```

AST · строки 2911–2923

```
2913 Объявляет — int32& ChildEditCount = ChildEdits.FindOrAdd(LevelInstanceID, 0);
2916 Вызывает check(ChildEditCount < 2)
2917 Операция — ChildEditCount++
2919 Если (ILevelInstanceInterface* LevelInstance = GetLevelInstance(LevelInstanceID))
2921   Вызывает LevelInstance->OnEditChild()
```

<a id="sym-1331871"></a>

## ULevelInstanceSubsystem::GetLevelInstances

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2925 · function

```
TArray<ILevelInstanceInterface * > ULevelInstanceSubsystem::GetLevelInstances(const FString & WorldAssetPackage) const
```

AST · строки 2925–2937

```
2927 Объявляет — TArray<ILevelInstanceInterface*> MatchingLevelInstances;
2928 Перебор — for (const auto& KeyValuePair : RegisteredLevelInstances)
2930   Если (KeyValuePair.Value->GetWorldAssetPackage() == WorldAssetPackage)
2932     Вызывает MatchingLevelInstances.Add(KeyValuePair.Value)
2936 Возвращает MatchingLevelInstances
```

<a id="sym-1331872"></a>

## ULevelInstanceSubsystem::GetLevelInstances

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2939 · function

```
TArray<ILevelInstanceInterface * > ULevelInstanceSubsystem::GetLevelInstances(const TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> & PropertyOverrideAsset) const
```

AST · строки 2939–2951

```
2941 Объявляет — TArray<ILevelInstanceInterface*> MatchingLevelInstances;
2942 Перебор — for (const auto& KeyValuePair : RegisteredLevelInstances)
2944   Если (ULevelInstancePropertyOverrideAsset* PropertyOverride = KeyValuePair.Value->GetPropertyOverrideAsset(); PropertyOverride && PropertyOverride->GetSourceAssetPtr() == PropertyOverrideAsset)
2946     Вызывает MatchingLevelInstances.Add(KeyValuePair.Value)
2950 Возвращает MatchingLevelInstances
```

<a id="sym-1331873"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceActorAncestors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2953 · function

```
void ULevelInstanceSubsystem::ForEachLevelInstanceActorAncestors(const ULevel * Level,TFunctionRef<bool (AActor *)> Operation) const
```

AST · строки 2953–2964

```
2955 Объявляет — AActor* CurrentActor = Cast<AActor>(GetOwningLevelInstance(Level));
2956 Цикл с условием — while (CurrentActor)
2958   Если (!Operation(CurrentActor))
2960     Выходит из ближайшего цикла или switch — break;
2962   Записывает в CurrentActor значение Cast<AActor>(GetParentLevelInstance(CurrentActor))
2963 Операция — ;
```

<a id="sym-1331874"></a>

## ULevelInstanceSubsystem::GetParentLevelInstanceActors

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2966 · function

```
TArray<AActor * > ULevelInstanceSubsystem::GetParentLevelInstanceActors(const ULevel * Level) const
```

AST · строки 2966–2975

```
2968 Объявляет — TArray<AActor*> ParentActors;
2969 Вызывает ForEachLevelInstanceActorAncestors(Level, [&ParentActors](AActor* Parent) { ParentActors.Add(Parent); return true; })
2974 Возвращает ParentActors
```

<a id="sym-1331875"></a>

## ULevelInstanceSubsystem::GetParentLevelInstanceActors::__anoncad52e101a02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2970 · function

```
ULevelInstanceSubsystem::GetParentLevelInstanceActors::__anoncad52e101a02(AActor* Parent)
```

Лямбда AST · строки 2970–2973

```
2969 Захват лямбды — [&ParentActors]
2971 Вызывает ParentActors.Add(Parent)
2972 Возвращает true
```

<a id="sym-1331876"></a>

## ULevelInstanceSubsystem::PrefixWithParentLevelInstanceActorLabels

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2979 · function

```
FString ULevelInstanceSubsystem::PrefixWithParentLevelInstanceActorLabels(const FString & ActorLabel,const ULevel * Level) const
```

AST · строки 2979–2993

```
2981 Объявляет — TStringBuilder<128> Builder;
2982 Записывает в Builder значение ActorLabel
2983 Вызывает ForEachLevelInstanceActorAncestors(Level, [&Builder](AActor* Parent) { if (Builder.Len()) { Builder.Prepend(TEXT(".")); } Builder.Prepend(Parent->GetActorLabel()); return true; })
2992 Возвращает Builder.ToString()
```

<a id="sym-1331877"></a>

## ULevelInstanceSubsystem::PrefixWithParentLevelInstanceActorLabels::__anoncad52e101b02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2984 · function

```
ULevelInstanceSubsystem::PrefixWithParentLevelInstanceActorLabels::__anoncad52e101b02(AActor* Parent)
```

Лямбда AST · строки 2984–2991

```
2983 Захват лямбды — [&Builder]
2985 Если (Builder.Len())
2987   Вызывает Builder.Prepend(TEXT("."))
2989 Вызывает Builder.Prepend(Parent->GetActorLabel())
2990 Возвращает true
```

<a id="sym-1331878"></a>

## ULevelInstanceSubsystem::CheckForLoop

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 2995 · function

```
bool ULevelInstanceSubsystem::CheckForLoop(const ILevelInstanceInterface * LevelInstance,TArray<TPair<FText,TSoftObjectPtr<UWorld>>> * LoopInfo,const ILevelInstanceInterface ** LoopStart)
```

AST · строки 2995–2998

```
2997 Возвращает CheckForLoop(LevelInstance, LevelInstance->GetWorldAsset(), LoopInfo, LoopStart)
```

<a id="sym-1331879"></a>

## ULevelInstanceSubsystem::PassLevelInstanceFilter

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3000 · function

```
bool ULevelInstanceSubsystem::PassLevelInstanceFilter(UWorld * World,const FWorldPartitionHandle & ActorHandle) const
```

AST · строки 3000–3024

```
3002 Объявляет — UWorld* ContainerOuterWorld = ActorHandle->GetContainerInstance()->GetOuterWorldPartition()->GetTypedOuter<UWorld>();
3003 Вызывает check(ContainerOuterWorld)
3004 Если (const ILevelInstanceInterface* TopAncestor = GetOwningLevelInstance(ContainerOuterWorld->PersistentLevel))
3006   Объявляет — FActorContainerID ContainerID = TopAncestor->GetLevelInstanceID().GetContainerID();
3007   Вызывает ForEachLevelInstanceAncestors(Cast<AActor>(TopAncestor), [&TopAncestor](const ILevelInstanceInterface* Ancestor) { TopAncestor = Ancestor; return true; })
3013   Объявляет — const TMap<FActorContainerID, TSet<FGuid>>& FilteredActors = TopAncestor->GetFilteredActorsPerContainer();
3014   Если (const TSet<FGuid>* FilteredActorsForContainer = FilteredActors.Find(ContainerID))
3016     Если (FilteredActorsForContainer->Contains(ActorHandle->GetGuid()))
3018       Возвращает false
3023 Возвращает true
```

<a id="sym-1331880"></a>

## ULevelInstanceSubsystem::PassLevelInstanceFilter::__anoncad52e101c02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3008 · function

```
ULevelInstanceSubsystem::PassLevelInstanceFilter::__anoncad52e101c02(const ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 3008–3011

```
3007 Захват лямбды — [&TopAncestor]
3009 Записывает в TopAncestor значение Ancestor
3010 Возвращает true
```

<a id="sym-1331881"></a>

## ULevelInstanceSubsystem::EditLevelInstancePropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3026 · function

```
void ULevelInstanceSubsystem::EditLevelInstancePropertyOverrides(ILevelInstanceInterface * LevelInstance,AActor * ContextActor)
```

AST · строки 3026–3087

```
3028 Если (!CanEditLevelInstancePropertyOverrides(LevelInstance))
3030   Завершает вызов без значения
3033 Объявляет — const FLevelInstanceID LevelInstanceID = LevelInstance->GetLevelInstanceID();
3035 Объявляет — bool bDiscard = false;
3036 Объявляет — bool bCommitEdit = false;
3038 Если (LevelInstanceEdit && !LevelInstance->HasParentEdit())
3040   Если (!PromptUserForCommit(LevelInstanceEdit.Get(), bDiscard))
3042     Завершает вызов без значения
3045   Записывает в bCommitEdit значение true
3049 Объявляет — FString ActorNameToSelect = GetActorNameToSelectFromContext(LevelInstance, ContextActor);
3051 Объявляет — bool bDiscardPropertyOverride = false;
3052 Если (PropertyOverrideEdit && !PromptUserForCommitPropertyOverrides(PropertyOverrideEdit.Get(), bDiscardPropertyOverride))
3054   Завершает вызов без значения
3057 Если (PropertyOverrideEdit && !CommitLevelInstancePropertyOverridesInternal(PropertyOverrideEdit, bDiscardPropertyOverride))
3059   Завершает вызов без значения
3062 Если (bCommitEdit && LevelInstanceEdit && !CommitLevelInstanceInternal(LevelInstanceEdit, bDiscard))
3064   Завершает вызов без значения
3068 Вызывает GEditor->SelectNone(true, true)
3071 Вызывает LevelInstancesToUnload.Remove(LevelInstanceID)
3072 Вызывает LevelInstancesToLoadOrUpdate.Remove(GetLevelInstance(LevelInstanceID))
3074 Вызывает UnloadLevelInstance(LevelInstanceID)
3077 Вызывает UActorEditorContextSubsystem::Get()->PushContext()
3080 Записывает в LevelInstance значение GetLevelInstance(LevelInstanceID)
3081 Вызывает BroadcastOnLevelInstanceEditModeChanged(LevelInstance, ILevelInstanceEditorModule::ELevelInstanceEditMode::Override)
3083 Вызывает ULevelStreamingLevelInstanceEditorPropertyOverride::Load(LevelInstance)
3086 Вызывает SelectActorFromActorName(GetLevelInstance(LevelInstanceID), ActorNameToSelect)
```

<a id="sym-1331882"></a>

## ULevelInstanceSubsystem::CanResetPropertyOverridesForActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3089 · function

```
bool ULevelInstanceSubsystem::CanResetPropertyOverridesForActor(AActor * Actor) const
```

AST · строки 3089–3105

```
3092 Если (!PropertyOverrideEdit)
3094   Возвращает false
3098 Объявляет — ILevelInstanceInterface* ParentLevelInstance = GetParentLevelInstance(Actor);
3099 Если (ParentLevelInstance != PropertyOverrideEdit->GetLevelInstance())
3101   Возвращает false
3104 Возвращает true
```

<a id="sym-1331883"></a>

## ULevelInstanceSubsystem::ResetPropertyOverridesForActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3107 · function

```
void ULevelInstanceSubsystem::ResetPropertyOverridesForActor(AActor * Actor)
```

AST · строки 3107–3114

```
3109 Если (!CanResetPropertyOverridesForActor(Actor))
3111   Завершает вызов без значения
3113 Вызывает PropertyOverrideEdit->GetLevelInstance()->GetPropertyOverrideAsset()->ResetPropertyOverridesForActor(PropertyOverrideEdit->LevelStreaming, Actor)
```

<a id="sym-1331884"></a>

## ULevelInstanceSubsystem::IsEditingLevelInstancePropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3116 · function

```
bool ULevelInstanceSubsystem::IsEditingLevelInstancePropertyOverrides(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 3116–3119

```
3118 Возвращает PropertyOverrideEdit && PropertyOverrideEdit->GetLevelInstance() == LevelInstance
```

<a id="sym-1331885"></a>

## ULevelInstanceSubsystem::CommitLevelInstancePropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3121 · function

```
bool ULevelInstanceSubsystem::CommitLevelInstancePropertyOverrides(ILevelInstanceInterface * LevelInstance,bool bDiscardEdits)
```

AST · строки 3121–3131

```
3123 Если (GetEditingPropertyOverridesLevelInstance() == LevelInstance)
3125   Вызывает check(PropertyOverrideEdit.Get() == GetLevelInstancePropertyOverrideEdit(LevelInstance))
3126   Вызывает check(CanCommitLevelInstancePropertyOverrides(LevelInstance))
3127   Возвращает CommitLevelInstancePropertyOverridesInternal(PropertyOverrideEdit, bDiscardEdits)
3130 Возвращает false
```

<a id="sym-1331886"></a>

## ULevelInstanceSubsystem::CommitLevelInstancePropertyOverridesInternal

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3133 · function

```
bool ULevelInstanceSubsystem::CommitLevelInstancePropertyOverridesInternal(TUniquePtr<FPropertyOverrideEdit> & InPropertyOverrideEdit,bool bDiscardEdits)
```

AST · строки 3133–3172

```
3135 Объявляет — ILevelInstanceInterface* LevelInstance = InPropertyOverrideEdit->GetLevelInstance();
3136 Объявляет — ILevelInstanceInterface* LevelInstanceWithOverrides = GetLevelInstancePropertyOverridesEditOwner(LevelInstance);
3137 Объявляет — TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> PreviousOverrideAsset = LevelInstanceWithOverrides->GetPropertyOverrideAsset() ? LevelInstanceWithOverrides->GetPropertyOverrideAsset()->GetSourceAssetPtr() : nullptr;
3138 Объявляет — const FLevelInstanceID LevelInstanceWithOverridesID = LevelInstanceWithOverrides->GetLevelInstanceID();
3140 Объявляет — bool bSaved = false;
3141 Если (InPropertyOverrideEdit->IsDirty() && !bDiscardEdits)
3143   Записывает в bSaved значение InPropertyOverrideEdit->Save(LevelInstanceWithOverrides)
3147 Вызывает GEditor->SelectNone(true, true)
3150 Вызывает UActorEditorContextSubsystem::Get()->PopContext()
3152 Вызывает InPropertyOverrideEdit.Reset()
3155 Вызывает LevelInstanceWithOverrides->UpdateLevelInstanceFromWorldAsset()
3158 Если (bSaved)
3160   Вызывает UpdateLevelInstancesFromPropertyOverrideAsset(PreviousOverrideAsset, LevelInstanceWithOverrides->GetPropertyOverrideAsset())
3163 Вызывает BroadcastOnLevelInstanceEditModeChanged(LevelInstanceWithOverrides, ILevelInstanceEditorModule::ELevelInstanceEditMode::None)
3165 Вызывает BlockOnLoading()
3167 Если (AActor* LevelInstanceToSelect = Cast<AActor>(GetLevelInstance(LevelInstanceWithOverridesID)))
3169   Вызывает GEditor->SelectActor(LevelInstanceToSelect, true, true)
3171 Возвращает true
```

<a id="sym-1331887"></a>

## ULevelInstanceSubsystem::CanResetPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3174 · function

```
bool ULevelInstanceSubsystem::CanResetPropertyOverrides(ILevelInstanceInterface * LevelInstance) const
```

AST · строки 3174–3190

```
3177 Если (PropertyOverrideEdit)
3179   Возвращает false
3182 Если (!LevelInstance->GetPropertyOverrideAsset())
3184   Возвращает false
3188 Объявляет — ILevelInstanceInterface* ParentLevelInstance = GetParentLevelInstance(CastChecked<AActor>(LevelInstance));
3189 Возвращает !ParentLevelInstance || ParentLevelInstance->IsEditing()
```

<a id="sym-1331888"></a>

## ULevelInstanceSubsystem::ResetPropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3192 · function

```
void ULevelInstanceSubsystem::ResetPropertyOverrides(ILevelInstanceInterface * LevelInstance)
```

AST · строки 3192–3226

```
3194 Если (!CanResetPropertyOverrides(LevelInstance))
3196   Завершает вызов без значения
3199 Объявляет — const FLevelInstanceID LevelInstanceWithOverridesID = LevelInstance->GetLevelInstanceID();
3200 Объявляет — const TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> AssetPath = LevelInstance->GetPropertyOverrideAsset()->GetSourceAssetPtr();
3201 Объявляет — ULevelInstancePropertyOverrideAsset* PropertyOverrideAsset = LevelInstance->GetPropertyOverrideAsset();
3203 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
3204 Объявляет — const bool bWasDirty = LevelInstanceActor->GetPackage()->IsDirty();
3206 Вызывает LevelInstance->SetPropertyOverrideAsset(nullptr)
3208 Если (FEditorFileUtils::PromptForCheckoutAndSave({ LevelInstanceActor->GetPackage() }, /*bCheckDirty*/false, /*bPromptToSave*/false) != FEditorFileUtils::PR_Success)
3210   Вызывает LevelInstance->SetPropertyOverrideAsset(PropertyOverrideAsset)
3211   Вызывает LevelInstanceActor->GetPackage()->SetDirtyFlag(bWasDirty)
3212   Завершает вызов без значения
3215 Вызывает GEditor->SelectNone(true, true)
3217 Вызывает LevelInstance->UpdateLevelInstanceFromWorldAsset()
3218 Вызывает UpdateLevelInstancesFromPropertyOverrideAsset(AssetPath, nullptr)
3219 Вызывает BlockOnLoading()
3222 Если (AActor* LevelInstanceToSelect = Cast<AActor>(GetLevelInstance(LevelInstanceWithOverridesID)))
3224   Вызывает GEditor->SelectActor(LevelInstanceToSelect, true, true)
```

<a id="sym-1331889"></a>

## ULevelInstanceSubsystem::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3228 · function

```
void ULevelInstanceSubsystem::RegisterPrimitiveColorHandler()
```

AST · строки 3228–3246

```
3230 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
3231   Если (!bPrimitiveColorHandlerRegistered && GetDefault<ULevelInstanceSettings>()->IsPropertyOverrideEnabled())
3233     Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(TEXT("LevelInstancePropertyOverride"), LOCTEXT("LevelInstancePropertyOverrideColorHandler", "Level Instance Property Override"), [](const UPrimitiveComponent* InPrimitiveComponent) { if (AActor* Actor = InPrimitiveComponent ? InPrimitiveComponent->GetOwner() : nullptr; Actor && Actor->IsInLevelInstance()) { return Actor->HasLevelInstancePropertyOverrides() ? FLinearColor::Green : FLinearColor::Red; } return FLinearColor::White; }, []() {}, LOCTEXT("LevelInstancePropertyOverride_ToolTip", "Colorize actor with his level instance color, Green means the level has some property overrides, otherwise it will be Red. Rest is White."))
3243     Записывает в bPrimitiveColorHandlerRegistered значение true
```

<a id="sym-1331890"></a>

## ULevelInstanceSubsystem::RegisterPrimitiveColorHandler::__anoncad52e101d02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3234 · function

```
ULevelInstanceSubsystem::RegisterPrimitiveColorHandler::__anoncad52e101d02(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 3234–3240

```
3233 Захват лямбды — []
3235 Если (AActor* Actor = InPrimitiveComponent ? InPrimitiveComponent->GetOwner() : nullptr; Actor && Actor->IsInLevelInstance())
3237   Возвращает Actor->HasLevelInstancePropertyOverrides() ? FLinearColor::Green : FLinearColor::Red
3239 Возвращает FLinearColor::White
```

<a id="sym-1331891"></a>

## ULevelInstanceSubsystem::RegisterPrimitiveColorHandler::__anoncad52e101e02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3241 · function

```
ULevelInstanceSubsystem::RegisterPrimitiveColorHandler::__anoncad52e101e02()
```

Лямбда AST · строки 3241–3241

```
3241 Захват лямбды — []
3241 Пустое тело функции.
```

<a id="sym-1331892"></a>

## ULevelInstanceSubsystem::UnregisterPrimitiveColorHandler

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3248 · function

```
void ULevelInstanceSubsystem::UnregisterPrimitiveColorHandler()
```

AST · строки 3248–3257

```
3250 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
3251   Если (bPrimitiveColorHandlerRegistered)
3253     Вызывает FActorPrimitiveColorHandler::Get().UnregisterPrimitiveColorHandler(TEXT("LevelInstancePropertyOverride"))
3254     Записывает в bPrimitiveColorHandlerRegistered значение false
```

<a id="sym-1331893"></a>

## ULevelInstanceSubsystem::UpdateLevelInstancesFromPropertyOverrideAsset

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3259 · function

```
void ULevelInstanceSubsystem::UpdateLevelInstancesFromPropertyOverrideAsset(const TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> & PreviousAssetPath,ULevelInstancePropertyOverrideAsset * NewAsset)
```

AST · строки 3259–3313

```
3261 Если (PreviousAssetPath.IsNull())
3263   Завершает вызов без значения
3266 Объявляет — TArray<TPair<ULevelInstanceSubsystem*, FLevelInstanceID>> LevelInstancesToUpdate;
3268 Цикл — for (TObjectIterator<UWorld> It(RF_ClassDefaultObject | RF_ArchetypeObject, true); It; ++It)
3270   Объявляет — UWorld* CurrentWorld = *It;
3271   Если (IsValid(CurrentWorld))
3273     Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = CurrentWorld->GetSubsystem<ULevelInstanceSubsystem>())
3275       Объявляет — TArray<ILevelInstanceInterface*> WorldLevelInstances = LevelInstanceSubsystem->GetLevelInstances(PreviousAssetPath);
3276       Перебор — for (ILevelInstanceInterface* CurrentLevelInstance : WorldLevelInstances)
3278         Объявляет — AActor* CurrentActor = CastChecked<AActor>(CurrentLevelInstance);
3281         Объявляет — ULevelInstancePropertyOverrideAsset* CurrentAsset = CurrentLevelInstance->GetPropertyOverrideAsset();
3282         Вызывает check(CurrentAsset && CurrentAsset->GetSourceAssetPtr() == PreviousAssetPath)
3286         Если (CurrentAsset->IsInOuter(CurrentActor))
3289           Объявляет — ULevelInstancePropertyOverrideAsset* NewAssetCopy = nullptr;
3290           Если (NewAsset)
3292             Записывает в NewAssetCopy значение CastChecked<ULevelInstancePropertyOverrideAsset>(StaticDuplicateObject(NewAsset, CurrentActor, NewAsset->GetFName(), CurrentActor->GetFlags()))
3295           Вызывает CurrentLevelInstance->SetPropertyOverrideAsset(NewAssetCopy)
3299         Вызывает LevelInstancesToUpdate.Add({ LevelInstanceSubsystem, CurrentLevelInstance->GetLevelInstanceID() })
3306 Перебор — for (const auto& KeyValuePair : LevelInstancesToUpdate)
3308   Если (ILevelInstanceInterface* LevelInstanceToUpdate = KeyValuePair.Key->GetLevelInstance(KeyValuePair.Value))
3310     Вызывает LevelInstanceToUpdate->UpdateLevelInstanceFromWorldAsset()
```

<a id="sym-1331894"></a>

## ULevelInstanceSubsystem::GetEditingPropertyOverridesLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3315 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetEditingPropertyOverridesLevelInstance() const
```

AST · строки 3315–3323

```
3317 Если (PropertyOverrideEdit)
3319   Возвращает PropertyOverrideEdit->GetLevelInstance()
3322 Возвращает nullptr
```

<a id="sym-1331895"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesContext

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3325 · function

```
FActorContainerID ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesContext(ILevelInstanceInterface * LevelInstance) const
```

AST · строки 3325–3345

```
3328 Объявляет — FActorContainerID Context;
3329 Вызывает check(Context.IsMainContainer())
3333 Вызывает ForEachLevelInstanceAncestors(CastChecked<AActor>(LevelInstance), [&Context](ILevelInstanceInterface* Ancestor) { // If Ancestor of current LevelInstanceOverrideEditOwner is being edited then we stop because we've found the override owner if (Ancestor->IsEditing()) { Context = Ancestor->GetLevelInstanceID().GetContainerID(); return false; } return true; })
3344 Возвращает Context
```

<a id="sym-1331896"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesContext::__anoncad52e101f02

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3334 · function

```
ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesContext::__anoncad52e101f02(ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 3334–3342

```
3333 Захват лямбды — [&Context]
3336 Если (Ancestor->IsEditing())
3338   Записывает в Context значение Ancestor->GetLevelInstanceID().GetContainerID()
3339   Возвращает false
3341 Возвращает true
```

<a id="sym-1331897"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3347 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner(ILevelInstanceInterface * LevelInstance) const
```

AST · строки 3347–3365

```
3349 Объявляет — ILevelInstanceInterface* LevelInstanceOverrideEditOwner = LevelInstance;
3352 Вызывает ForEachLevelInstanceAncestorsAndSelf(CastChecked<AActor>(LevelInstance), [&LevelInstanceOverrideEditOwner](ILevelInstanceInterface* Ancestor) { // If Ancestor of current LevelInstanceOverrideEditOwner is being edited then we stop because we've found the override owner if (Ancestor->IsEditing()) { return false; } LevelInstanceOverrideEditOwner = Ancestor; return true; })
3364 Возвращает LevelInstanceOverrideEditOwner
```

<a id="sym-1331898"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner::__anoncad52e102002

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3353 · function

```
ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner::__anoncad52e102002(ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 3353–3362

```
3352 Захват лямбды — [&LevelInstanceOverrideEditOwner]
3355 Если (Ancestor->IsEditing())
3357   Возвращает false
3360 Записывает в LevelInstanceOverrideEditOwner значение Ancestor
3361 Возвращает true
```

<a id="sym-1331899"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3367 · function

```
const ILevelInstanceInterface * ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 3367–3370

```
3369 Возвращает GetLevelInstancePropertyOverridesEditOwner(const_cast<ILevelInstanceInterface*>(LevelInstance))
```

<a id="sym-1331900"></a>

## ULevelInstanceSubsystem::HasEditableLevelInstancePropertyOverrides

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3372 · function

```
bool ULevelInstanceSubsystem::HasEditableLevelInstancePropertyOverrides(TArray<FLevelInstanceActorPropertyOverride> & InPropertyOverrides) const
```

AST · строки 3372–3390

```
3375 Перебор — for (const FLevelInstanceActorPropertyOverride& LevelInstanceActorPropertyOverride : InPropertyOverrides)
3377   Если (LevelInstanceActorPropertyOverride.LevelInstanceID.IsValid())
3379     Если (AActor* LevelInstanceActor = Cast<AActor>(GetLevelInstance(LevelInstanceActorPropertyOverride.LevelInstanceID)))
3381       Если (!LevelInstanceActor->IsInLevelInstance() || LevelInstanceActor->IsInEditLevelInstance())
3383         Возвращает true
3389 Возвращает false
```

<a id="sym-1331901"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesForActor

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3392 · function

```
bool ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesForActor(const AActor * Actor,FActorContainerID PropertyOverrideContext,TArray<FLevelInstanceActorPropertyOverride> & OutPropertyOverrides) const
```

AST · строки 3392–3410

```
3394 Если (ILevelInstanceInterface* OwningLevelInstance = GetParentLevelInstance(Actor))
3396   Если (ULevel* Level = GetLevelInstanceLevel(OwningLevelInstance))
3398     Если (UWorldPartition* WorldPartition = Level->GetWorldPartition())
3400       Если (ULevelInstanceContainerInstance* LevelInstanceContainerInstance = Cast<ULevelInstanceContainerInstance>(WorldPartition->FActorDescContainerInstanceCollection::GetActorDescContainerInstance(Actor->GetActorGuid())))
3402         Вызывает LevelInstanceContainerInstance->GetPropertyOverridesForActor(OwningLevelInstance->GetLevelInstanceID().GetContainerID(), PropertyOverrideContext, Actor->GetActorGuid(), OutPropertyOverrides)
3403         Возвращает !OutPropertyOverrides.IsEmpty()
3409 Возвращает false
```

<a id="sym-1331902"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::FPropertyOverrideEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3412 · function

```
ULevelInstanceSubsystem::FPropertyOverrideEdit::FPropertyOverrideEdit(ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreaming)
```

Границы Ctags · строки 3412–3415

```
3414 Пустое тело функции.
```

<a id="sym-1331903"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::~FPropertyOverrideEdit

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3417 · function

```
ULevelInstanceSubsystem::FPropertyOverrideEdit::~FPropertyOverrideEdit()
```

Передаёт управление ULevelStreamingLevelInstanceEditorPropertyOverride::Unload с аргументами LevelStreaming. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3417–3420

```
3419 Вызывает ULevelStreamingLevelInstanceEditorPropertyOverride::Unload(LevelStreaming)
```

<a id="sym-1331904"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::GetLevelInstance

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3422 · function

```
ILevelInstanceInterface * ULevelInstanceSubsystem::FPropertyOverrideEdit::GetLevelInstance() const
```

Возвращает результат LevelStreaming->GetLevelInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3422–3425

```
3424 Возвращает LevelStreaming->GetLevelInstance()
```

<a id="sym-1331905"></a>

## ULevelInstanceSubsystem::RegisterLoadedLevelStreamingPropertyOverride

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3428 · function

```
void ULevelInstanceSubsystem::RegisterLoadedLevelStreamingPropertyOverride(ULevelStreamingLevelInstanceEditorPropertyOverride * LevelStreaming)
```

AST · строки 3428–3432

```
3430 Вызывает check(!PropertyOverrideEdit.IsValid())
3431 Записывает в PropertyOverrideEdit значение MakeUnique<FPropertyOverrideEdit>(LevelStreaming)
```

<a id="sym-1331906"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::IsDirty

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3434 · function

```
bool ULevelInstanceSubsystem::FPropertyOverrideEdit::IsDirty() const
```

Границы Ctags · строки 3434–3448

```
3436 Если (ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel())
3438   Перебор — for (AActor* Actor : LoadedLevel->Actors)
3440     Если (IsValid(Actor) && Actor->GetPackage()->IsDirty())
3442       Возвращает true
3447 Возвращает false
```

<a id="sym-1331907"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::Save

Source/Runtime/Engine/Private/LevelInstance/LevelInstanceSubsystem.cpp, строка 3450 · function

```
bool ULevelInstanceSubsystem::FPropertyOverrideEdit::Save(ILevelInstanceInterface * LevelInstanceOverrideOwner) const
```

Границы Ctags · строки 3450–3493

```
3452 Вызывает check(LevelInstanceOverrideOwner)
3454 Объявляет — AActor* OverrideOwnerActor = CastChecked<AActor>(LevelInstanceOverrideOwner);
3455 Вызывает check(OverrideOwnerActor->IsPackageExternal())
3456 Объявляет — const bool bWasDirty = OverrideOwnerActor->GetPackage()->IsDirty();
3459 Объявляет — const FGuid PropertyOverrideGuid = FGuid::NewGuid();
3460 Объявляет — const FName PropertyOverrideName(*FString::Format(TEXT("PropertyOverride_{0}"), { PropertyOverrideGuid.ToString() }));
3462 Объявляет — ULevelInstancePropertyOverrideAsset* NewPropertyOverride = nullptr;
3463 Объявляет — ULevelInstancePropertyOverrideAsset* ExistingPropertyOverride = LevelInstanceOverrideOwner->GetPropertyOverrideAsset();
3464 Если (ExistingPropertyOverride)
3467   Записывает в NewPropertyOverride значение CastChecked<ULevelInstancePropertyOverrideAsset>(StaticDuplicateObject(ExistingPropertyOverride, OverrideOwnerActor, PropertyOverrideName, OverrideOwnerActor->GetFlags()))
3469 Иначе
3471   Записывает в NewPropertyOverride значение NewObject<ULevelInstancePropertyOverrideAsset>(OverrideOwnerActor, PropertyOverrideName, OverrideOwnerActor->GetFlags())
3472   Вызывает NewPropertyOverride->Initialize(LevelInstanceOverrideOwner->GetWorldAsset())
3474 Вызывает check(NewPropertyOverride->GetWorldAsset() == LevelInstanceOverrideOwner->GetWorldAsset())
3477 Вызывает NewPropertyOverride->SerializePropertyOverrides(LevelInstanceOverrideOwner, LevelStreaming)
3480 Вызывает LevelInstanceOverrideOwner->SetPropertyOverrideAsset(!NewPropertyOverride->GetPropertyOverridesPerContainer().IsEmpty() ? NewPropertyOverride : nullptr)
3483 Объявляет — TGuardValue<bool> SavingGuard(NewPropertyOverride->bSavingOverrideEdit, true);
3484 Если (FEditorFileUtils::PromptForCheckoutAndSave({ OverrideOwnerActor->GetPackage() }, /*bCheckDirty*/false, /*bPromptToSave*/false) != FEditorFileUtils::PR_Success)
3487   Вызывает LevelInstanceOverrideOwner->SetPropertyOverrideAsset(ExistingPropertyOverride)
3488   Вызывает OverrideOwnerActor->GetPackage()->SetDirtyFlag(bWasDirty)
3489   Возвращает false
3492 Возвращает true
```

<a id="sym-1331908"></a>

## ULevelInstancePropertyOverrideSamplePolicy::CanOverridePropertyImpl

Source/Runtime/Engine/Private/LevelInstance/Test/LevelInstancePropertyOverrideSamplePolicy.cpp, строка 8 · function

```
bool ULevelInstancePropertyOverrideSamplePolicy::CanOverridePropertyImpl(const FProperty * InProperty) const
```

Возвращает результат Super::CanOverridePropertyImpl с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–12

```
11 Возвращает Super::CanOverridePropertyImpl(InProperty)
```

<a id="sym-1331909"></a>

## ULevelInstancePropertyOverrideSamplePolicy::ULevelInstancePropertyOverrideSamplePolicy

Source/Runtime/Engine/Private/LevelInstance/Test/LevelInstancePropertyOverrideSamplePolicy.h, строка 16 · function

```
ULevelInstancePropertyOverrideSamplePolicy::ULevelInstancePropertyOverrideSamplePolicy()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1331910"></a>

## ULevelInstancePropertyOverrideSamplePolicy::~ULevelInstancePropertyOverrideSamplePolicy

Source/Runtime/Engine/Private/LevelInstance/Test/LevelInstancePropertyOverrideSamplePolicy.h, строка 17 · prototype

```
ULevelInstancePropertyOverrideSamplePolicy::~ULevelInstancePropertyOverrideSamplePolicy()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1331911"></a>

## ULevelInstancePropertyOverrideSamplePolicy::CanOverridePropertyImpl

Source/Runtime/Engine/Private/LevelInstance/Test/LevelInstancePropertyOverrideSamplePolicy.h, строка 20 · prototype

```
bool ULevelInstancePropertyOverrideSamplePolicy::CanOverridePropertyImpl(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331908)

<a id="sym-1331912"></a>

## ALevelScriptActor::ALevelScriptActor

Source/Runtime/Engine/Private/LevelScriptActor.cpp, строка 19 · function

```
ALevelScriptActor::ALevelScriptActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–47

```
20 Инициализирует — : Super(ObjectInitializer)
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Записывает в bActorLabelEditable значение false
25   Записывает в bEditable значение false
28 Вызывает SetCanBeDamaged(false)
29 Записывает в bInputEnabled значение true
31 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
32 Записывает в bReplicates значение true
33 Записывает в bAlwaysRelevant значение true
34 Записывает в bReplayRewindable значение true
36 Ветка препроцессора — #if WITH_EDITOR
38   Объявляет — TArray<ALevelScriptActor*> Siblings = FindSiblingLevelScriptActors();
40   Перебор — for (const ALevelScriptActor* Sibling : Siblings)
42     Вызывает ensureMsgf(false, TEXT("Detected the creation of more than one LevelScriptActor (%s, %s) within the same outer. This can lead to duplicate level blueprint operations during play."), *GetPathName(), *Sibling->GetPathName())
```

<a id="sym-1331913"></a>

## ALevelScriptActor::PreInitializeComponents

Source/Runtime/Engine/Private/LevelScriptActor.cpp, строка 49 · function

```
void ALevelScriptActor::PreInitializeComponents()
```

AST с фрагментами · строки 49–62

```
51 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (UInputDelegateBinding::SupportsInputDelegate(GetClass()) && !InputComponent)
53 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // create an InputComponent object so that the level script actor can bind key events InputComponent = NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass())
57 Вызывает InputComponent->RegisterComponent()
59 Вызывает UInputDelegateBinding::BindInputDelegates(GetClass(), InputComponent)
```

<a id="sym-1331914"></a>

## ALevelScriptActor::RemoteEvent

Source/Runtime/Engine/Private/LevelScriptActor.cpp, строка 64 · function

```
bool ALevelScriptActor::RemoteEvent(FName EventName)
```

AST · строки 64–89

```
66 Объявляет — bool bFoundEvent = false;
69 Цикл — for( TArray<ULevel*>::TConstIterator it = GetWorld()->GetLevels().CreateConstIterator(); it; ++it )
71   Объявляет — ULevel* CurLevel = *it;
72   Если ( CurLevel && CurLevel->bIsVisible )
74     Объявляет — ALevelScriptActor* LSA = CurLevel->GetLevelScriptActor();
75     Если ( LSA )
78       Объявляет — UFunction* EventTarget = LSA->FindFunction(EventName);
79       Если ( EventTarget && EventTarget->NumParms == 0)
81         Вызывает LSA->ProcessEvent(EventTarget, NULL)
82         Записывает в bFoundEvent значение true
88 Возвращает bFoundEvent
```

<a id="sym-1331915"></a>

## ALevelScriptActor::SetCinematicMode

Source/Runtime/Engine/Private/LevelScriptActor.cpp, строка 91 · function

```
void ALevelScriptActor::SetCinematicMode(bool bCinematicMode,bool bHidePlayer,bool bAffectsHUD,bool bAffectsMovement,bool bAffectsTurning)
```

AST · строки 91–101

```
94 Цикл — for( FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator )
96   Если (APlayerController* PC = Iterator->Get())
98     Вызывает PC->SetCinematicMode(bCinematicMode, bHidePlayer, bAffectsHUD, bAffectsMovement, bAffectsTurning)
```

<a id="sym-1331916"></a>

## ALevelScriptActor::EnableInput

Source/Runtime/Engine/Private/LevelScriptActor.cpp, строка 103 · function

```
void ALevelScriptActor::EnableInput(class APlayerController * PlayerController)
```

AST · строки 103–110

```
105 Если (PlayerController != NULL)
107   Вызывает UE_LOGF(LogLevel, Warning, "EnableInput on a LevelScript actor can not be specified for only one PlayerController.  Enabling for all PlayerControllers.")
109 Записывает в bInputEnabled значение true
```

<a id="sym-1331917"></a>

## ALevelScriptActor::DisableInput

Source/Runtime/Engine/Private/LevelScriptActor.cpp, строка 112 · function

```
void ALevelScriptActor::DisableInput(class APlayerController * PlayerController)
```

AST · строки 112–119

```
114 Если (PlayerController != NULL)
116   Вызывает UE_LOGF(LogLevel, Warning, "DisableInput on a LevelScript actor can not be specified for only one PlayerController.  Disabling for all PlayerControllers.")
118 Записывает в bInputEnabled значение false
```

<a id="sym-1331918"></a>

## ALevelScriptActor::FindSiblingLevelScriptActors

Source/Runtime/Engine/Private/LevelScriptActor.cpp, строка 124 · function

```
TArray<ALevelScriptActor * > ALevelScriptActor::FindSiblingLevelScriptActors() const
```

AST · строки 124–149

```
126 Объявляет — TArray<ALevelScriptActor*> SiblingLSAs;
128 Объявляет — const UObject* ThisOuter = GetOuter();
129 Если (!ThisOuter->IsA<UPackage>())
131   Объявляет — TArray<UObject*> AllSiblingObjects;
132   Вызывает GetObjectsWithOuter(ThisOuter, AllSiblingObjects, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage)
134   Перебор — for (UObject* Sibling : AllSiblingObjects)
136     Объявляет — ALevelScriptActor* SiblingAsLSA = Cast<ALevelScriptActor>(Sibling);
137     Объявляет — const bool bIsNotAnLSA = SiblingAsLSA == nullptr;
138     Объявляет — const bool bIsTheSameObject = Sibling == this;
139     Объявляет — const bool bHasNewerClassVersion = Sibling->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists);
141     Если (!bIsNotAnLSA && !bIsTheSameObject && !bHasNewerClassVersion)
143       Вызывает SiblingLSAs.Add(SiblingAsLSA)
148 Возвращает SiblingLSAs
```

<a id="sym-1331919"></a>

## ULevelScriptBlueprint::ULevelScriptBlueprint

Source/Runtime/Engine/Private/LevelScriptBlueprint.cpp, строка 12 · function

```
ULevelScriptBlueprint::ULevelScriptBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1331920"></a>

## ULevelScriptBlueprint::GetFriendlyName

Source/Runtime/Engine/Private/LevelScriptBlueprint.cpp, строка 19 · function

```
FString ULevelScriptBlueprint::GetFriendlyName() const
```

AST · строки 19–26

```
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Возвращает FriendlyName
23   Ветка препроцессора — #else
24     Возвращает UBlueprint::GetFriendlyName()
```

<a id="sym-1331921"></a>

## ULevelScriptBlueprint::CreateLevelScriptNameFromLevel

Source/Runtime/Engine/Private/LevelScriptBlueprint.cpp, строка 28 · function

```
FString ULevelScriptBlueprint::CreateLevelScriptNameFromLevel(const ULevel * Level)
```

AST · строки 28–35

```
31 Вызывает check(Level)
32 Объявляет — UObject* LevelPackage = Level->GetOutermost();
33 Возвращает FPackageName::GetShortName(LevelPackage->GetFName().GetPlainNameString())
```

<a id="sym-1331922"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY(LogLevelStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1331923"></a>

## LevelStreamingCVars::OnVisibilityTransactionCVarChanged

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 49 · function

```
void LevelStreamingCVars::OnVisibilityTransactionCVarChanged(IConsoleVariable * CVar)
```

AST · строки 49–62

```
51 Если (GEngine)
53   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
55     Объявляет — UWorld* World = Context.World();
56     Если (World && World->IsGameWorld())
58       Вызывает World->InvalidateVisiblityTransactionRequestCachedVariables()
```

<a id="sym-1331924"></a>

## ULevelStreaming::DefaultAllowClientUseMakingInvisibleTransactionRequests

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 129 · function

```
bool ULevelStreaming::DefaultAllowClientUseMakingInvisibleTransactionRequests()
```

AST · строки 129–132

```
131 Возвращает LevelStreamingCVars::bDefaultAllowClientUseMakingInvisibleTransactionRequests
```

<a id="sym-1331925"></a>

## ULevelStreaming::DefaultAllowClientUseMakingVisibleTransactionRequests

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 134 · function

```
bool ULevelStreaming::DefaultAllowClientUseMakingVisibleTransactionRequests()
```

AST · строки 134–137

```
136 Возвращает LevelStreamingCVars::bDefaultAllowClientUseMakingVisibleTransactionRequests
```

<a id="sym-1331926"></a>

## ULevelStreaming::ShouldClientUseMakingInvisibleTransactionRequest

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 139 · function

```
bool ULevelStreaming::ShouldClientUseMakingInvisibleTransactionRequest() const
```

AST · строки 139–149

```
141 Если (!bSkipClientUseMakingInvisibleTransactionRequest)
145   Объявляет — UWorld* World = GetWorld();
146   Возвращает World && World->SupportsMakingInvisibleTransactionRequests()
148 Возвращает false
```

<a id="sym-1331927"></a>

## ULevelStreaming::ShouldClientUseMakingVisibleTransactionRequest

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 151 · function

```
bool ULevelStreaming::ShouldClientUseMakingVisibleTransactionRequest() const
```

AST · строки 151–161

```
153 Если (!bSkipClientUseMakingVisibleTransactionRequest)
157   Объявляет — UWorld* World = GetWorld();
158   Возвращает World && World->SupportsMakingVisibleTransactionRequests()
160 Возвращает false
```

<a id="sym-1331928"></a>

## ULevelStreaming::ShouldServerUseMakingVisibleTransactionRequest

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 163 · function

```
bool ULevelStreaming::ShouldServerUseMakingVisibleTransactionRequest()
```

AST · строки 163–166

```
165 Возвращает LevelStreamingCVars::bShouldServerUseMakingVisibleTransactionRequest
```

<a id="sym-1331929"></a>

## ULevelStreaming::AllowIncrementalRemovalWhilePendingVisibility

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 168 · function

```
bool ULevelStreaming::AllowIncrementalRemovalWhilePendingVisibility()
```

AST · строки 168–171

```
170 Возвращает LevelStreamingCVars::bAllowIncrementalRemovalWhilePendingVisibility
```

<a id="sym-1331930"></a>

## ULevelStreaming::ShouldReuseUnloadedButStillAroundLevels

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 173 · function

```
bool ULevelStreaming::ShouldReuseUnloadedButStillAroundLevels(const ULevel * InLevel)
```

AST · строки 173–187

```
175 Ветка препроцессора — #if WITH_EDITOR
176   Если (InLevel && InLevel->GetForceCantReuseUnloadedButStillAround())
178     Возвращает false
181 Объявляет — UWorld* OuterWorld = InLevel ? InLevel->GetTypedOuter<UWorld>() : nullptr;
182 Если (OuterWorld && OuterWorld->IsGameWorld() && !LevelStreamingCVars::bShouldReuseUnloadedButStillAroundLevels)
184   Возвращает false
186 Возвращает true
```

<a id="sym-1331931"></a>

## NetDriverRenameStreamingLevelPackageForPIE

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 205 · function

```
void NetDriverRenameStreamingLevelPackageForPIE(const UWorld * World,FName UnPrefixedPackageName)
```

AST · строки 205–228

```
207 Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World);
208 Если (!WorldContext || WorldContext->WorldType != EWorldType::PIE)
210   Завершает вызов без значения
213 Перебор — for (FNamedNetDriver& Driver : WorldContext->ActiveNetDrivers)
215   Если (Driver.NetDriver && Driver.NetDriver->GetNetGuidCache().IsValid())
217     Перебор — for (TPair<FNetworkGUID, FNetGuidCacheObject>& GuidPair : Driver.NetDriver->GetNetGuidCache()->ObjectLookup)
220       Объявляет — const bool bIsPackage = GuidPair.Key.IsStatic() && !GuidPair.Value.OuterGUID.IsValid();
221       Если (bIsPackage && GuidPair.Value.PathName == UnPrefixedPackageName)
223         Записывает в GuidPair.Value.PathName значение *UWorld::ConvertToPIEPackageName(GuidPair.Value.PathName.ToString(), WorldContext->PIEInstance)
```

<a id="sym-1331932"></a>

## FStreamLevelAction::FStreamLevelAction

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 230 · function

```
FStreamLevelAction::FStreamLevelAction(bool bIsLoading,const FName & InLevelName,bool bIsMakeVisibleAfterLoad,bool bInShouldBlock,const FLatentActionInfo & InLatentInfo,UWorld * World)
```

AST · строки 230–240

```
231 Инициализирует — : bLoading(bIsLoading) , bMakeVisibleAfterLoad(bIsMakeVisibleAfterLoad) , bShouldBlock(bInShouldBlock) , LevelName(InLevelName) , LatentInfo(InLatentInfo)
237 Объявляет — ULevelStreaming* LocalLevel = FindAndCacheLevelStreamingObject( LevelName, World );
238 Записывает в Level значение LocalLevel
239 Вызывает ActivateLevel( LocalLevel )
```

<a id="sym-1331933"></a>

## FStreamLevelAction::UpdateOperation

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 242 · function

```
void FStreamLevelAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 242–256

```
244 Объявляет — ULevelStreaming* LevelStreamingObject = Level.Get();
245 Объявляет — const bool bIsLevelValid = LevelStreamingObject != nullptr;
246 Вызывает UE_LOGF(LogLevelStreaming, Verbose, "FStreamLevelAction::UpdateOperation() LevelName %ls, bIsLevelValid %d", *LevelName.ToString(), (int32)bIsLevelValid)
247 Если (bIsLevelValid)
249   Объявляет — bool bIsOperationFinished = UpdateLevel(LevelStreamingObject);
250   Вызывает Response.FinishAndTriggerIf(bIsOperationFinished, LatentInfo.ExecutionFunction, LatentInfo.Linkage, LatentInfo.CallbackTarget)
252 Иначе
254   Вызывает Response.FinishAndTriggerIf(true, LatentInfo.ExecutionFunction, LatentInfo.Linkage, LatentInfo.CallbackTarget)
```

<a id="sym-1331934"></a>

## FStreamLevelAction::GetDescription

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 259 · function

```
FString FStreamLevelAction::GetDescription() const
```

AST · строки 259–262

```
261 Возвращает FString::Printf(TEXT("Streaming Level in progress...(%s)"), *LevelName.ToString())
```

<a id="sym-1331935"></a>

## FStreamLevelAction::FindAndCacheLevelStreamingObject

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 271 · function

```
ULevelStreaming * FStreamLevelAction::FindAndCacheLevelStreamingObject(const FName LevelName,UWorld * InWorld)
```

AST · строки 271–296

```
274 Если ( LevelName != NAME_None )
276   Объявляет — FString SearchPackageName = MakeSafeLevelName( LevelName, InWorld );
277   Если (FPackageName::IsShortPackageName(SearchPackageName))
280     Записывает в SearchPackageName значение TEXT("/") + SearchPackageName
283   Перебор — for (ULevelStreaming* LevelStreaming : InWorld->GetStreamingLevels())
287     Если (LevelStreaming && LevelStreaming->GetWorldAssetPackageName().EndsWith(SearchPackageName, ESearchCase::IgnoreCase))
290       Возвращает LevelStreaming
295 Возвращает NULL
```

<a id="sym-1331936"></a>

## FStreamLevelAction::MakeSafeLevelName

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 304 · function

```
FString FStreamLevelAction::MakeSafeLevelName(const FName & InLevelName,UWorld * InWorld)
```

AST · строки 304–324

```
307 Если (!InWorld->StreamingLevelsPrefix.IsEmpty())
309   Объявляет — FString PackageName = FPackageName::GetShortName(InLevelName);
310   Если (!PackageName.StartsWith(InWorld->StreamingLevelsPrefix))
312     Записывает в PackageName значение InWorld->StreamingLevelsPrefix + PackageName
315   Если (!FPackageName::IsShortPackageName(InLevelName))
317     Записывает в PackageName значение FPackageName::GetLongPackagePath(InLevelName.ToString()) + TEXT("/") + PackageName
320   Возвращает PackageName
323 Возвращает InLevelName.ToString()
```

<a id="sym-1331937"></a>

## FStreamLevelAction::ActivateLevel

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 330 · function

```
void FStreamLevelAction::ActivateLevel(ULevelStreaming * LevelStreamingObject)
```

AST · строки 330–383

```
332 Если (LevelStreamingObject)
335   Если (bLoading)
337     Вызывает UE_LOGF(LogStreaming, Log, "Streaming in level %ls (%ls)...",*LevelStreamingObject->GetName(),*LevelStreamingObject->GetWorldAssetPackageName())
338     Вызывает LevelStreamingObject->SetShouldBeLoaded(true)
339     Вызывает LevelStreamingObject->SetShouldBeVisible(LevelStreamingObject->GetShouldBeVisibleFlag() || bMakeVisibleAfterLoad)
340     Записывает в LevelStreamingObject->bShouldBlockOnLoad значение bShouldBlock
343   Иначе
345     Вызывает UE_LOGF(LogStreaming, Log, "Streaming out level %ls (%ls)...",*LevelStreamingObject->GetName(),*LevelStreamingObject->GetWorldAssetPackageName())
346     Вызывает LevelStreamingObject->SetShouldBeLoaded(false)
347     Вызывает LevelStreamingObject->SetShouldBeVisible(false)
348     Записывает в LevelStreamingObject->bShouldBlockOnUnload значение bShouldBlock
352   Если (UWorld* LevelWorld = LevelStreamingObject->GetWorld())
354     Объявляет — const bool bShouldBeLoaded = LevelStreamingObject->ShouldBeLoaded();
355     Объявляет — const bool bShouldBeVisible = LevelStreamingObject->ShouldBeVisible();
357     Вызывает UE_LOGF(LogLevel, Log, "ActivateLevel %ls %i %i %i", *LevelStreamingObject->GetWorldAssetPackageName(), bShouldBeLoaded, bShouldBeVisible, bShouldBlock)
364     Цикл — for (FConstPlayerControllerIterator Iterator = LevelWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
366       Если (APlayerController* PlayerController = Iterator->Get())
368         Вызывает PlayerController->LevelStreamingStatusChanged( LevelStreamingObject, bShouldBeLoaded, bShouldBeVisible, bShouldBlock, bShouldBlock, INDEX_NONE)
379 Иначе
381   Вызывает UE_LOGF(LogLevel, Warning, "Failed to find streaming level object associated with '%ls'", *LevelName.ToString() )
```

<a id="sym-1331938"></a>

## FStreamLevelAction::UpdateLevel

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 392 · function

```
bool FStreamLevelAction::UpdateLevel(ULevelStreaming * LevelStreamingObject)
```

AST · строки 392–419

```
395 Если (LevelStreamingObject == nullptr)
397   Возвращает true
400 Иначе
400   Если ((LevelStreamingObject->GetLoadedLevel() == nullptr) && !LevelStreamingObject->ShouldBeLoaded() )
402     Возвращает true
405   Иначе
405     Если (LevelStreamingObject->GetLoadedLevel() && !LevelStreamingObject->ShouldBeLoaded() && !GUseBackgroundLevelStreaming)
407       Возвращает true
410     Иначе
410       Если (LevelStreamingObject->GetLoadedLevel() && LevelStreamingObject->ShouldBeLoaded() // Make sure we are visible if we are required to be so. && (!bMakeVisibleAfterLoad || LevelStreamingObject->GetLoadedLevel()->bIsVisible) )
414         Возвращает true
418 Возвращает false
```

<a id="sym-1331939"></a>

## ULevelStreaming::ULevelStreaming

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 425 · function

```
ULevelStreaming::ULevelStreaming(const FObjectInitializer & ObjectInitializer)
```

AST · строки 425–460

```
426 Инициализирует — : Super(ObjectInitializer) , bIsStatic(false)
429 Ветка препроцессора — # if WITH_EDITORONLY_DATA
430   Записывает в bShouldBeVisibleInEditor значение true
432 Записывает в LevelColor значение FLinearColor::White
433 Записывает в LevelTransform значение FTransform::Identity
434 Записывает в MinTimeBetweenVolumeUnloadRequests значение 2.0f
435 Записывает в bDrawOnLevelStatusMap значение true
436 Записывает в LevelLODIndex значение INDEX_NONE
437 Записывает в CurrentState значение ELevelStreamingState::Removed
438 Записывает в bSkipClientUseMakingInvisibleTransactionRequest значение false
439 Записывает в bSkipClientUseMakingVisibleTransactionRequest значение false
440 Записывает в bGarbageCollectionClusteringEnabled значение true
442 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
443   Если (HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_ImmutableDefaultObject) && ExactCast<ULevelStreaming>(this))
445     Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(TEXT("LevelColor"), LOCTEXT("LevelColor", "Level Color"), [](const UPrimitiveComponent* InPrimitiveComponent) { if (ULevel* Level = InPrimitiveComponent ? InPrimitiveComponent->GetComponentLevel() : nullptr) { if (ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(Level)) { return LevelStreaming->LevelColor; } } return FLinearColor::White; }, []() {}, LOCTEXT("LevelColor_ToopTip", "Colorize actor with its level color, otherwise the color is White."))
```

<a id="sym-1331940"></a>

## ULevelStreaming::ULevelStreaming::__anond29b4c5a0102

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 446 · function

```
ULevelStreaming::ULevelStreaming::__anond29b4c5a0102(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 446–455

```
445 Захват лямбды — []
447 Если (ULevel* Level = InPrimitiveComponent ? InPrimitiveComponent->GetComponentLevel() : nullptr)
449   Если (ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(Level))
451     Возвращает LevelStreaming->LevelColor
454 Возвращает FLinearColor::White
```

<a id="sym-1331941"></a>

## ULevelStreaming::ULevelStreaming::__anond29b4c5a0202

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 456 · function

```
ULevelStreaming::ULevelStreaming::__anond29b4c5a0202()
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — []
456 Пустое тело функции.
```

<a id="sym-1331942"></a>

## ULevelStreaming::PostLoad

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 462 · function

```
void ULevelStreaming::PostLoad()
```

AST · строки 462–511

```
464 Вызывает Super::PostLoad()
466 Объявляет — const bool PIESession = GetWorld()->WorldType == EWorldType::PIE || GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
468 Ветка препроцессора — #if WITH_EDITOR
470   Если ( !PIESession && PackageName_DEPRECATED != NAME_None )
472     Объявляет — const FString DeprecatedPackageNameString = PackageName_DEPRECATED.ToString();
473     Если ( FPackageName::IsShortPackageName(PackageName_DEPRECATED) == false )
477       Вызывает SetWorldAssetByPackageName(PackageName_DEPRECATED)
478       Вызывает WorldAsset.GetUniqueID().PostLoadPath(GetLinker())
480     Иначе
482       Вызывает UE_LOGF(LogLevelStreaming, Display, "Invalid streaming level package name (%ls). Only long package names are supported. This streaming level may not load or save properly.", *DeprecatedPackageNameString)
487 Если (!IsValidStreamingLevel())
489   Объявляет — const FString WorldPackageName = GetWorldAssetPackageName();
490   Вызывает UE_LOGF(LogLevelStreaming, Display, "Failed to find streaming level package file: %ls. This streaming level may not load or save properly.", *WorldPackageName)
491   Ветка препроцессора — #if WITH_EDITOR
492     Если (GIsEditor)
495       Объявляет — FFormatNamedArguments Args;
496       Вызывает Args.Add(TEXT("PackageName"), FText::FromString(WorldPackageName))
497       Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("LevelStreamingFailToStreamLevel", "Failed to find streamed level {PackageName}, please fix the reference to it in the Level Browser"), Args));
498       Записывает в Info.ExpireDuration значение 7.0f
500       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
505 Ветка препроцессора — #if WITH_EDITOR
506   Если (GetLinkerUEVersion() < VER_UE4_LEVEL_STREAMING_DRAW_COLOR_TYPE_CHANGE)
508     Записывает в LevelColor значение DrawColor_DEPRECATED
```

<a id="sym-1331943"></a>

## ULevelStreaming::GetWorld

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 513 · function

```
UWorld * ULevelStreaming::GetWorld() const
```

AST · строки 513–525

```
516 Если (IsTemplate())
518   Возвращает nullptr
521 Иначе
523   Возвращает CastChecked<UWorld>(GetOuter())
```

<a id="sym-1331944"></a>

## ULevelStreaming::GetStreamingWorld

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 527 · function

```
UWorld * ULevelStreaming::GetStreamingWorld() const
```

AST · строки 527–531

```
529 Вызывает check(!IsTemplate())
530 Возвращает GetWorld()
```

<a id="sym-1331945"></a>

## ULevelStreaming::IsLevelVisible

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 533 · function

```
bool ULevelStreaming::IsLevelVisible() const
```

AST · строки 533–536

```
535 Возвращает LoadedLevel && LoadedLevel->bIsVisible
```

<a id="sym-1331946"></a>

## ULevelStreaming::Serialize

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 538 · function

```
void ULevelStreaming::Serialize(FArchive & Ar)
```

AST · строки 538–581

```
540 Вызывает Super::Serialize(Ar)
542 Если (Ar.IsLoading())
544   Объявляет — const bool bIsRunningPIE = GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor) && GetOutermost()->GetPIEInstanceID() != INDEX_NONE ;
549   Если (bIsRunningPIE)
551     Вызывает RenameForPIE(GetOutermost()->GetPIEInstanceID())
554   Ветка препроцессора — #if WITH_EDITOR
558     Если (Ar.IsPersistent() && !bIsRunningPIE)
560       Объявляет — const bool bHasMismatchedPackageName = (PackageNameToLoad != NAME_None) && (PackageNameToLoad != WorldAsset.GetLongPackageFName()) ;
565       Если (bHasMismatchedPackageName)
567         Объявляет — const UPackage* Package = GetPackage();
568         Вызывает ensure(Package)
569         Объявляет — const FString& PackageName = Package ? Package->GetName() : TEXT("Unknown package");
571         Вызывает UE_LOGF(LogLevelStreaming, Warning, "WorldAsset (%ls) and PackageNameToLoad (%ls) point to different streaming levels. PackageNameToLoad will be set to none. Resave this map (%ls) to remove warnings.", *WorldAsset.GetLongPackageName(), *PackageNameToLoad.ToString(), *PackageName)
576         Записывает в PackageNameToLoad значение NAME_None
```

<a id="sym-1331947"></a>

## ULevelStreaming::OnLevelAdded

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 583 · function

```
void ULevelStreaming::OnLevelAdded()
```

AST · строки 583–600

```
585 Если (LoadedLevel)
587   Если (LoadedLevel->bIsVisible)
589     Вызывает SetCurrentState(ELevelStreamingState::LoadedVisible)
591   Иначе
593     Вызывает SetCurrentState(ELevelStreamingState::LoadedNotVisible)
596 Иначе
598   Вызывает SetCurrentState(ELevelStreamingState::Unloaded)
```

<a id="sym-1331948"></a>

## ULevelStreaming::OnLevelRemoved

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 602 · function

```
void ULevelStreaming::OnLevelRemoved()
```

AST · строки 602–610

```
605 Вызывает ensure(CurrentState != ELevelStreamingState::Loading)
606 Вызывает ensure(CurrentState != ELevelStreamingState::MakingInvisible)
607 Вызывает ensure(CurrentState != ELevelStreamingState::MakingVisible)
609 Вызывает SetCurrentState(ELevelStreamingState::Removed)
```

<a id="sym-1331949"></a>

## ULevelStreaming::GetLevelStreamingState

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 612 · function

```
ELevelStreamingState ULevelStreaming::GetLevelStreamingState() const
```

AST · строки 612–616

```
614 Объявляет — UE::TReadScopeLock ReadLock(CurrentStateLock);
615 Возвращает CurrentState
```

<a id="sym-1331950"></a>

## ULevelStreaming::SetCurrentState

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 618 · function

```
void ULevelStreaming::SetCurrentState(ELevelStreamingState NewState)
```

AST · строки 618–636

```
620 Объявляет — ELevelStreamingState OldState;
622 Объявляет — UE::TWriteScopeLock WriteLock(CurrentStateLock);
623 Записывает в OldState значение CurrentState
624 Записывает в CurrentState значение NewState
627 Если (OldState != NewState)
629   Вызывает OnCurrentStateChanged(OldState, NewState)
635 Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.Broadcast(GetWorld(), this, GetLoadedLevel(), OldState, NewState)
```

<a id="sym-1331951"></a>

## ULevelStreaming::UpdateTargetState

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 638 · function

```
bool ULevelStreaming::UpdateTargetState()
```

AST · строки 638–694

```
640 Объявляет — FScopeCycleCounterUObject ContextScope(this);
641 Если (CurrentState == ELevelStreamingState::FailedToLoad || CurrentState == ELevelStreamingState::Removed)
643   Возвращает false
646 Объявляет — UWorld* World = GetWorld();
648 Ветка препроцессора — #if WITH_EDITOR
650   Если (World->IsPlayInEditor() && GEngine->OnlyLoadEditorVisibleLevelsInPIE())
652     Если (!GetShouldBeVisibleInEditor())
654       Возвращает false
659 Объявляет — ELevelStreamingTargetState NewTarget = DetermineTargetState();
661 Если (TargetState != NewTarget)
663   Объявляет — ELevelStreamingTargetState OldTarget = TargetState;
664   Записывает в TargetState значение NewTarget
665   Вызывает FLevelStreamingDelegates::OnLevelStreamingTargetStateChanged.Broadcast( GetWorld(), this, GetLoadedLevel(), CurrentState, OldTarget, NewTarget )
676 Выбор ветви — switch (CurrentState)
678   Ветка ELevelStreamingState::MakingVisible
679   Ветка ELevelStreamingState::MakingInvisible
680   Ветка ELevelStreamingState::Loading
682     Возвращает true
683   Ветка ELevelStreamingState::Unloaded
684     Возвращает NewTarget != ELevelStreamingTargetState::Unloaded
685   Ветка ELevelStreamingState::LoadedNotVisible
686     Возвращает NewTarget != ELevelStreamingTargetState::LoadedNotVisible || !IsDesiredLevelLoaded()
687   Ветка ELevelStreamingState::LoadedVisible
688     Возвращает NewTarget != ELevelStreamingTargetState::LoadedVisible || !IsDesiredLevelLoaded()
689   Ветка ELevelStreamingState::FailedToLoad
690   Ветка ELevelStreamingState::Removed
691   Ветка default
692     Возвращает false
```

<a id="sym-1331952"></a>

## ULevelStreaming::DetermineTargetState

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 696 · function

```
ELevelStreamingTargetState ULevelStreaming::DetermineTargetState() const
```

AST · строки 696–798

```
698 Объявляет — UWorld* World = GetWorld();
699 Выбор ветви — switch(CurrentState)
701   Ветка ELevelStreamingState::MakingVisible
702     Вызывает ensure(LoadedLevel)
703     Если (!ShouldBeVisible() && !World->IsLevelMakingVisible(LoadedLevel))
708       Возвращает ELevelStreamingTargetState::LoadedNotVisible
710     Иначе
712       Возвращает ELevelStreamingTargetState::LoadedVisible
715   Ветка ELevelStreamingState::MakingInvisible
716     Вызывает ensure(LoadedLevel)
717     Возвращает ELevelStreamingTargetState::LoadedNotVisible
719   Ветка ELevelStreamingState::Loading
720     Возвращает ELevelStreamingTargetState::LoadedNotVisible
722   Ветка ELevelStreamingState::Unloaded
723     Если (bIsRequestingUnloadAndRemoval)
725       Возвращает ELevelStreamingTargetState::UnloadedAndRemoved
727     Иначе
727       Если (World->GetShouldForceUnloadStreamingLevels())
729         Возвращает ELevelStreamingTargetState::Unloaded
731       Иначе
731         Если (!World->IsGameWorld())
733           Возвращает ELevelStreamingTargetState::LoadedNotVisible
735         Иначе
735           Если (ShouldBeLoaded())
737             Возвращает ELevelStreamingTargetState::LoadedNotVisible
739           Иначе
741             Возвращает ELevelStreamingTargetState::Unloaded
744   Ветка ELevelStreamingState::LoadedNotVisible
745     Если (bIsRequestingUnloadAndRemoval || World->GetShouldForceUnloadStreamingLevels())
747       Возвращает ELevelStreamingTargetState::Unloaded
749     Иначе
749       Если (World->IsGameWorld() && !ShouldBeLoaded())
751         Возвращает ELevelStreamingTargetState::Unloaded
753       Иначе
753         Если (!IsDesiredLevelLoaded())
755           Возвращает ELevelStreamingTargetState::LoadedNotVisible
757         Иначе
757           Если (ShouldBeVisible())
759             Возвращает ELevelStreamingTargetState::LoadedVisible
761           Иначе
763             Возвращает ELevelStreamingTargetState::LoadedNotVisible
766   Ветка ELevelStreamingState::LoadedVisible
767     Если (bIsRequestingUnloadAndRemoval || World->GetShouldForceUnloadStreamingLevels())
769       Возвращает ELevelStreamingTargetState::LoadedNotVisible
771     Иначе
771       Если (World->IsGameWorld() && !ShouldBeLoaded())
773         Возвращает ELevelStreamingTargetState::LoadedNotVisible
775       Иначе
775         Если (!ShouldBeVisible())
777           Возвращает ELevelStreamingTargetState::LoadedNotVisible
779         Иначе
779           Если (!IsDesiredLevelLoaded())
781             Возвращает ELevelStreamingTargetState::LoadedVisible
783           Иначе
785             Возвращает ELevelStreamingTargetState::LoadedVisible
788   Ветка ELevelStreamingState::FailedToLoad
789     Возвращает ELevelStreamingTargetState::Unloaded
791   Ветка ELevelStreamingState::Removed
792     Возвращает ELevelStreamingTargetState::Unloaded
794   Ветка default
795     Вызывает ensure(false)
796     Возвращает ELevelStreamingTargetState::Unloaded
```

<a id="sym-1331953"></a>

## ULevelStreaming::IsConcernedByNetVisibilityTransactionAck

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 800 · function

```
bool ULevelStreaming::IsConcernedByNetVisibilityTransactionAck() const
```

AST · строки 800–804

```
802 Объявляет — UWorld* World = GetWorld();
803 Возвращает LoadedLevel && !LoadedLevel->bClientOnlyVisible && World && World->IsGameWorld() && World->IsNetMode(NM_Client) && (World->NetDriver && World->NetDriver->ServerConnection->GetConnectionState() == USOCK_Open)
```

<a id="sym-1331954"></a>

## ULevelStreaming::IsWaitingForNetVisibilityTransactionAck

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 806 · function

```
bool ULevelStreaming::IsWaitingForNetVisibilityTransactionAck(ENetLevelVisibilityRequest InRequestType) const
```

AST · строки 806–817

```
808 Если (NetVisibilityState.PendingRequestType.IsSet() && (NetVisibilityState.PendingRequestType == InRequestType) && IsConcernedByNetVisibilityTransactionAck())
810   Вызывает check(((NetVisibilityState.PendingRequestType == ENetLevelVisibilityRequest::MakingInvisible) && ShouldClientUseMakingInvisibleTransactionRequest()) || ((NetVisibilityState.PendingRequestType == ENetLevelVisibilityRequest::MakingVisible) && ShouldClientUseMakingVisibleTransactionRequest()))
813   Возвращает (NetVisibilityState.ClientPendingRequestIndex != NetVisibilityState.ClientAckedRequestIndex) || NetVisibilityState.bHasClientPendingRequest
816 Возвращает false
```

<a id="sym-1331955"></a>

## ULevelStreaming::ServerUpdateLevelVisibility

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 819 · function

```
void ULevelStreaming::ServerUpdateLevelVisibility(bool bIsVisible,bool bTryMakeVisible,FNetLevelVisibilityTransactionId TransactionId)
```

AST · строки 819–839

```
821 Если (IsConcernedByNetVisibilityTransactionAck())
823   Объявляет — UWorld* World = GetWorld();
824   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
826     Объявляет — APlayerController* PlayerController = Iterator->Get();
827     Объявляет — UNetConnection* NetConnection = IsValid(PlayerController) && !PlayerController->IsPendingKillPending() ? PlayerController->GetNetConnection() : nullptr;
828     Если (NetConnection && NetConnection->GetUChildConnection() == nullptr && NetConnection->GetConnectionState() == USOCK_Open)
830       Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(LoadedLevel, bIsVisible, bTryMakeVisible);
831       Записывает в LevelVisibility.PackageName значение PlayerController->NetworkRemapPath(LevelVisibility.PackageName, false)
832       Записывает в LevelVisibility.VisibilityRequestId значение TransactionId
833       Вызывает PlayerController->ServerUpdateLevelVisibility(LevelVisibility)
835       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1331956"></a>

## ULevelStreaming::ShouldWaitForServerAckBeforeChangingVisibilityState

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 841 · function

```
bool ULevelStreaming::ShouldWaitForServerAckBeforeChangingVisibilityState(ENetLevelVisibilityRequest InRequestType)
```

AST · строки 841–871

```
843 Если (IsWaitingForNetVisibilityTransactionAck(InRequestType))
845   Если (NetVisibilityState.bHasClientPendingRequest)
848     Объявляет — FNetLevelVisibilityTransactionId TransactionId;
849     Вызывает TransactionId.SetIsClientInstigator(true)
850     Вызывает TransactionId.SetTransactionIndex(NetVisibilityState.ClientPendingRequestIndex)
851     Записывает в NetVisibilityState.ClientAckedRequestIndex значение NetVisibilityState.ClientPendingRequestIndex
852     Записывает в NetVisibilityState.ClientPendingRequestIndex значение TransactionId.IncrementTransactionIndex()
853     Вызывает NetVisibilityState.ClientAckedRequestCanMakeVisible.Reset()
854     Записывает в NetVisibilityState.bHasClientPendingRequest значение false
856     Объявляет — const bool bIsVisible = false;
857     Объявляет — const bool bTryMakeVisible = (InRequestType == ENetLevelVisibilityRequest::MakingVisible);
858     Вызывает ServerUpdateLevelVisibility(bIsVisible, bTryMakeVisible, TransactionId)
859     Возвращает true
861   Иначе
861     Если (NetVisibilityState.ClientPendingRequestIndex != NetVisibilityState.ClientAckedRequestIndex)
864       Возвращает true
868   Вызывает NetVisibilityState.InvalidateClientPendingRequest()
870 Возвращает false
```

<a id="sym-1331957"></a>

## ULevelStreaming::RequestVisibilityChange

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 873 · function

```
bool ULevelStreaming::RequestVisibilityChange(bool bVisible)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 873–876

```
875 Возвращает true
```

<a id="sym-1331958"></a>

## ULevelStreaming::CanMakeInvisible

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 878 · function

```
bool ULevelStreaming::CanMakeInvisible()
```

AST · строки 878–914

```
897 Объявляет — UWorld* World = GetWorld();
898 Если (World && World->IsGameWorld() && LoadedLevel && World->IsLevelMakingInvisible(LoadedLevel))
900   Возвращает true
903 Объявляет — const bool bCanMakeInvisible = RequestVisibilityChange(false);
905 Если (ShouldClientUseMakingInvisibleTransactionRequest())
907   Если (ShouldWaitForServerAckBeforeChangingVisibilityState(ENetLevelVisibilityRequest::MakingInvisible))
909     Возвращает false
913 Возвращает bCanMakeInvisible
```

<a id="sym-1331959"></a>

## ULevelStreaming::CanMakeVisible

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 916 · function

```
bool ULevelStreaming::CanMakeVisible()
```

AST · строки 916–953

```
918 Объявляет — UWorld* World = GetWorld();
919 Если (World && World->IsGameWorld() && LoadedLevel)
923   Если (World->IsLevelMakingVisible(LoadedLevel))
925     Возвращает true
928   Иначе
928     Если (const UWorldPartition* WorldPartition = LoadedLevel->GetWorldPartition(); WorldPartition && !WorldPartition->CanInitialize(World))
930       Возвращает false
934 Объявляет — const bool bCanMakeVisible = RequestVisibilityChange(true);
936 Если (ShouldClientUseMakingVisibleTransactionRequest())
938   Если (ShouldWaitForServerAckBeforeChangingVisibilityState(ENetLevelVisibilityRequest::MakingVisible))
940     Возвращает false
942   Иначе
942     Если (NetVisibilityState.ClientAckedRequestCanMakeVisible.IsSet() && !NetVisibilityState.ClientAckedRequestCanMakeVisible.GetValue())
946       Вызывает check(!IsWaitingForNetVisibilityTransactionAck(ENetLevelVisibilityRequest::MakingVisible))
947       Вызывает BeginClientNetVisibilityRequest(true)
948       Возвращает false
952 Возвращает bCanMakeVisible
```

<a id="sym-1331960"></a>

## ULevelStreaming::UpdateNetVisibilityTransactionState

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 955 · function

```
void ULevelStreaming::UpdateNetVisibilityTransactionState(bool bInShouldBeVisible,FNetLevelVisibilityTransactionId TransactionId)
```

AST · строки 955–993

```
957 Объявляет — UWorld* World = GetWorld();
958 Если (World && World->IsGameWorld())
960   Объявляет — const bool bIsClientTransaction = TransactionId.IsClientTransaction();
961   Объявляет — const ENetLevelVisibilityRequest Target = bInShouldBeVisible ? ENetLevelVisibilityRequest::MakingVisible : ENetLevelVisibilityRequest::MakingInvisible;
963   Если (bIsClientTransaction && IsWaitingForNetVisibilityTransactionAck(Target))
965     Завершает вызов без значения
968   Вызывает NetVisibilityState.InvalidateClientPendingRequest()
969   Записывает в NetVisibilityState.ServerRequestIndex значение bIsClientTransaction ? FNetLevelVisibilityTransactionId::InvalidTransactionIndex : TransactionId.GetTransactionIndex()
971   Если (bIsClientTransaction)
973     Если (!bInShouldBeVisible && ShouldClientUseMakingInvisibleTransactionRequest())
976       Если (!LoadedLevel || !World->IsLevelMakingInvisible(LoadedLevel))
978         Записывает в NetVisibilityState.bHasClientPendingRequest значение true
979         Записывает в NetVisibilityState.PendingRequestType значение ENetLevelVisibilityRequest::MakingInvisible
982     Иначе
982       Если (bInShouldBeVisible && ShouldClientUseMakingVisibleTransactionRequest())
985         Если (!LoadedLevel || !World->IsLevelMakingVisible(LoadedLevel))
987           Записывает в NetVisibilityState.bHasClientPendingRequest значение true
988           Записывает в NetVisibilityState.PendingRequestType значение ENetLevelVisibilityRequest::MakingVisible
```

<a id="sym-1331961"></a>

## ULevelStreaming::BeginClientNetVisibilityRequest

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 995 · function

```
void ULevelStreaming::BeginClientNetVisibilityRequest(bool bInShouldBeVisible)
```

AST · строки 995–1005

```
997 Объявляет — UWorld* World = GetWorld();
998 Если (World && World->IsGameWorld() && World->IsNetMode(NM_Client))
1000   Объявляет — FNetLevelVisibilityTransactionId TransactionId;
1001   Вызывает TransactionId.SetIsClientInstigator(true)
1003   Вызывает UpdateNetVisibilityTransactionState(bInShouldBeVisible, TransactionId)
```

<a id="sym-1331962"></a>

## ULevelStreaming::AckNetVisibilityTransaction

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1007 · function

```
void ULevelStreaming::AckNetVisibilityTransaction(FNetLevelVisibilityTransactionId InAckedClientTransactionId,bool bInClientAckCanMakeVisible)
```

AST · строки 1007–1021

```
1009 Если (ensure(NetVisibilityState.ClientPendingRequestIndex != NetVisibilityState.ClientAckedRequestIndex))
1011   Записывает в NetVisibilityState.ClientAckedRequestIndex значение InAckedClientTransactionId.GetTransactionIndex()
1014   Если ((NetVisibilityState.PendingRequestType == ENetLevelVisibilityRequest::MakingVisible) && (NetVisibilityState.ClientPendingRequestIndex == NetVisibilityState.ClientAckedRequestIndex))
1017     Вызывает check(ShouldClientUseMakingVisibleTransactionRequest())
1018     Записывает в NetVisibilityState.ClientAckedRequestCanMakeVisible значение bInClientAckCanMakeVisible
```

<a id="sym-1331963"></a>

## ULevelStreaming::UpdateStreamingState

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1023 · function

```
void ULevelStreaming::UpdateStreamingState(bool & bOutUpdateAgain,bool & bOutRedetermineTarget,const TOptional<const UE::FTimeout> & InExternalTimeout)
```

AST с фрагментами · строки 1023–1274

```
1025 Объявляет — FScopeCycleCounterUObject ContextScope(this);
1027 Объявляет — UWorld* World = GetWorld();
1029 Записывает в bOutUpdateAgain значение false
1030 Записывает в bOutRedetermineTarget значение false
1032 Объявляет — auto UpdateStreamingState_RequestLevel = [&]() { bool bBlockOnLoad = (bShouldBlockOnLoad || ShouldBeAlwaysLoaded()); const bool bAllowLevelLoadRequests = (bBlockOnLoad || World->AllowLevelLoadRequests()); bBlockOnLoad |= (!GUseBackgroundLevelStreaming || !World->IsGameWorld()); const ELevelStreamingState PreviousState = CurrentState; RequestLevel(World, bAllowLevelLoadRequests, (bBlockOnLoad ? ULevelStreaming::AlwaysBlock : ULevelStreaming::BlockAlwaysLoadedLevelsOnly)); if (CurrentState != ELevelStreamingState::Loading) { bOutRedetermineTarget = true; if (CurrentState != PreviousState) { bOutUpdateAgain = true; } } if (LoadedLevel == nullptr) { DiscardPendingUnloadLevel(World); } };
1058 Выбор ветви — switch(CurrentState)
1060   Ветка ELevelStreamingState::MakingVisible
1061     Если (ensure(LoadedLevel))
1064       Если (TargetState == ELevelStreamingTargetState::LoadedNotVisible)
1066         Вызывает SetCurrentState(ELevelStreamingState::LoadedNotVisible)
1067         Записывает в bOutUpdateAgain значение true
1068         Записывает в bOutRedetermineTarget значение true
1070         Если (ShouldClientUseMakingVisibleTransactionRequest())
1072           Вызывает ServerUpdateLevelVisibility(false)
1075       Иначе
1078         Объявляет — FNetLevelVisibilityTransactionId TransactionId;
1079         Вызывает TransactionId.SetTransactionIndex(NetVisibilityState.ServerRequestIndex)
1082         Если (!CanMakeVisible())
1084           Вызывает check(!World->IsLevelMakingVisible(LoadedLevel))
1088         Если (LevelStreamingCVars::bForceFlushLoadsBeforeAddToWorld)
1091           Вызывает FlushAsyncLoading()
1094         Вызывает World->AddToWorld(LoadedLevel, LevelTransform, !bShouldBlockOnLoad, InExternalTimeout, TransactionId, this)
1096         Если (LoadedLevel->bIsVisible)
1099           Вызывает DiscardPendingUnloadLevel(World)
1101           Если (World->Scene)
1103             Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateLevelStreamingInner_OnLevelAddedToWorld)
1105             Вызывает World->Scene->OnLevelAddedToWorld(LoadedLevel->GetOutermost()->GetFName(), World, LoadedLevel->bIsLightingScenario)
1108           Вызывает SetCurrentState(ELevelStreamingState::LoadedVisible)
1109           Записывает в bOutUpdateAgain значение true
1110           Записывает в bOutRedetermineTarget значение true
1114     Выходит из ближайшего цикла или switch — break;
1116   Ветка ELevelStreamingState::MakingInvisible
1117     Если (ensure(LoadedLevel))
1119       Объявляет — auto RemoveLevelFromScene = [World, this]() { if (World->Scene) { World->Scene->OnLevelRemovedFromWorld(LoadedLevel->GetOutermost()->GetFName(), World, LoadedLevel->bIsLightingScenario); } };
1127       Объявляет — const bool bWasVisible = LoadedLevel->bIsVisible;
1130       Если (!CanMakeInvisible())
1132         Вызывает check(!World->IsLevelMakingInvisible(LoadedLevel))
1133         Выходит из ближайшего цикла или switch — break;
1136       Объявляет — FNetLevelVisibilityTransactionId TransactionId;
1137       Вызывает TransactionId.SetTransactionIndex(NetVisibilityState.ServerRequestIndex)
1140       Вызывает World->RemoveFromWorld(LoadedLevel, !ShouldBlockOnUnload() && World->IsGameWorld(), InExternalTimeout, TransactionId, this)
1143       Объявляет — const bool LevelBecameInvisible = bWasVisible && !LoadedLevel->bIsVisible;
1144       Если (LoadedLevel->bRequireFullVisibilityToRender && LevelBecameInvisible)
1146         Вызывает RemoveLevelFromScene()
1150       Объявляет — const bool LevelWasRemovedFromWorld = !LoadedLevel->bIsVisible && !LoadedLevel->bIsBeingRemoved;
1151       Если (LevelWasRemovedFromWorld)
1154         Если (!LoadedLevel->bRequireFullVisibilityToRender)
1156           Вызывает RemoveLevelFromScene()
1159         Вызывает SetCurrentState(ELevelStreamingState::LoadedNotVisible)
1160         Записывает в bOutUpdateAgain значение true
1161         Записывает в bOutRedetermineTarget значение true
1164     Выходит из ближайшего цикла или switch — break;
1166   Ветка ELevelStreamingState::Loading
1168     Выходит из ближайшего цикла или switch — break;
1170   Ветка ELevelStreamingState::Unloaded
1172     Выбор ветви — switch (TargetState)
1174       Ветка ELevelStreamingTargetState::LoadedNotVisible
1176         Вызывает UpdateStreamingState_RequestLevel()
1178         Выходит из ближайшего цикла или switch — break;
1180       Ветка ELevelStreamingTargetState::UnloadedAndRemoved
1181         Вызывает World->RemoveStreamingLevel(this)
1182         Записывает в bOutRedetermineTarget значение true
1183         Выходит из ближайшего цикла или switch — break;
1185       Ветка ELevelStreamingTargetState::Unloaded
1190         Записывает в bOutRedetermineTarget значение true
1191         Выходит из ближайшего цикла или switch — break;
1193       Ветка default
1194         Вызывает ensure(false)
1196     Выходит из ближайшего цикла или switch — break;
1198   Ветка ELevelStreamingState::LoadedNotVisible
1199     Выбор ветви — switch (TargetState)
1201       Ветка ELevelStreamingTargetState::LoadedVisible
1202         Вызывает SetCurrentState(ELevelStreamingState::MakingVisible)
1204         Вызывает NetVisibilityState.InvalidateClientPendingRequest()
1205         Вызывает BeginClientNetVisibilityRequest(true)
1206         Записывает в bOutUpdateAgain значение true
1207         Выходит из ближайшего цикла или switch — break;
1209       Ветка ELevelStreamingTargetState::Unloaded
1210         Вызывает DiscardPendingUnloadLevel(World)
1211         Вызывает ClearLoadedLevel()
1212         Вызывает DiscardPendingUnloadLevel(World)
1214         Записывает в bOutUpdateAgain значение true
1215         Записывает в bOutRedetermineTarget значение true
1216         Выходит из ближайшего цикла или switch — break;
1218       Ветка ELevelStreamingTargetState::LoadedNotVisible
1219         Если (LoadedLevel && !IsDesiredLevelLoaded())
1223           Вызывает DiscardPendingUnloadLevel(World)
1226         Вызывает UpdateStreamingState_RequestLevel()
1234         Если (CurrentState != ELevelStreamingState::Loading)
1236           Обновляет bOutUpdateAgain операцией |= с ShouldBeVisible()
1238         Выходит из ближайшего цикла или switch — break;
1240       Ветка default
1241         Вызывает ensure(false)
1244     Выходит из ближайшего цикла или switch — break;
1246   Ветка ELevelStreamingState::LoadedVisible
1247     Выбор ветви — switch (TargetState)
1249       Ветка ELevelStreamingTargetState::LoadedNotVisible
1250         Вызывает SetCurrentState(ELevelStreamingState::MakingInvisible)
1252         Вызывает NetVisibilityState.InvalidateClientPendingRequest()
1253         Вызывает BeginClientNetVisibilityRequest(false)
1254         Записывает в bOutUpdateAgain значение true
1255         Выходит из ближайшего цикла или switch — break;
1257       Ветка ELevelStreamingTargetState::LoadedVisible
1258         Вызывает UpdateStreamingState_RequestLevel()
1259         Выходит из ближайшего цикла или switch — break;
1261       Ветка default
1262         Вызывает ensure(false)
1265     Выходит из ближайшего цикла или switch — break;
1267   Ветка ELevelStreamingState::FailedToLoad
1268     Записывает в bOutRedetermineTarget значение true
1269     Выходит из ближайшего цикла или switch — break;
1271   Ветка default
1272     Вызывает ensureMsgf(false, TEXT("Unexpected state in ULevelStreaming::UpdateStreamingState for '%s'. CurrentState='%s' TargetState='%s'"), *GetPathName(), ::EnumToString(CurrentState), ::EnumToString(TargetState))
```

<a id="sym-1331964"></a>

## ULevelStreaming::UpdateStreamingState::__anond29b4c5a0302

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1033 · function

```
ULevelStreaming::UpdateStreamingState::__anond29b4c5a0302()
```

Лямбда AST · строки 1033–1056

```
1032 Захват лямбды — [&]
1034 Объявляет — bool bBlockOnLoad = (bShouldBlockOnLoad || ShouldBeAlwaysLoaded());
1035 Объявляет — const bool bAllowLevelLoadRequests = (bBlockOnLoad || World->AllowLevelLoadRequests());
1036 Обновляет bBlockOnLoad операцией |= с (!GUseBackgroundLevelStreaming || !World->IsGameWorld())
1038 Объявляет — const ELevelStreamingState PreviousState = CurrentState;
1040 Вызывает RequestLevel(World, bAllowLevelLoadRequests, (bBlockOnLoad ? ULevelStreaming::AlwaysBlock : ULevelStreaming::BlockAlwaysLoadedLevelsOnly))
1042 Если (CurrentState != ELevelStreamingState::Loading)
1044   Записывает в bOutRedetermineTarget значение true
1046   Если (CurrentState != PreviousState)
1048     Записывает в bOutUpdateAgain значение true
1052 Если (LoadedLevel == nullptr)
1054   Вызывает DiscardPendingUnloadLevel(World)
```

<a id="sym-1331965"></a>

## ULevelStreaming::UpdateStreamingState::__anond29b4c5a0402

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1120 · function

```
ULevelStreaming::UpdateStreamingState::__anond29b4c5a0402()
```

Лямбда AST · строки 1120–1125

```
1119 Захват лямбды — [World, this]
1121 Если (World->Scene)
1123   Вызывает World->Scene->OnLevelRemovedFromWorld(LoadedLevel->GetOutermost()->GetFName(), World, LoadedLevel->bIsLightingScenario)
```

<a id="sym-1331966"></a>

## ULevelStreaming::EnumToString

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1277 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TCHAR * ULevelStreaming::EnumToString(ULevelStreaming::ECurrentState InCurrentState)
```

AST · строки 1277–1280

```
1279 Возвращает ::EnumToString((ELevelStreamingState)InCurrentState)
```

<a id="sym-1331967"></a>

## EnumToString

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1283 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TCHAR * EnumToString(ELevelStreamingState InCurrentState)
```

AST · строки 1283–1306

```
1285 Выбор ветви — switch (InCurrentState)
1287   Ветка ELevelStreamingState::Removed
1288     Возвращает TEXT("Removed")
1289   Ветка ELevelStreamingState::Unloaded
1290     Возвращает TEXT("Unloaded")
1291   Ветка ELevelStreamingState::FailedToLoad
1292     Возвращает TEXT("FailedToLoad")
1293   Ветка ELevelStreamingState::Loading
1294     Возвращает TEXT("Loading")
1295   Ветка ELevelStreamingState::LoadedNotVisible
1296     Возвращает TEXT("LoadedNotVisible")
1297   Ветка ELevelStreamingState::MakingVisible
1298     Возвращает TEXT("MakingVisible")
1299   Ветка ELevelStreamingState::LoadedVisible
1300     Возвращает TEXT("LoadedVisible")
1301   Ветка ELevelStreamingState::MakingInvisible
1302     Возвращает TEXT("MakingInvisible")
1304 Вызывает ensure(false)
1305 Возвращает TEXT("Unknown")
```

<a id="sym-1331968"></a>

## EnumToString

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1308 · function

```
const TCHAR * EnumToString(ELevelStreamingTargetState InTargetState)
```

AST · строки 1308–1323

```
1310 Выбор ветви — switch (InTargetState)
1312   Ветка ELevelStreamingTargetState::Unloaded
1313     Возвращает TEXT("Unloaded")
1314   Ветка ELevelStreamingTargetState::UnloadedAndRemoved
1315     Возвращает TEXT("UnloadedAndRemoved")
1316   Ветка ELevelStreamingTargetState::LoadedNotVisible
1317     Возвращает TEXT("LoadedNotVisible")
1318   Ветка ELevelStreamingTargetState::LoadedVisible
1319     Возвращает TEXT("LoadedVisible")
1321 Вызывает ensure(false)
1322 Возвращает TEXT("Unknown")
```

<a id="sym-1331969"></a>

## ULevelStreaming::GetLODPackageName

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1325 · function

```
FName ULevelStreaming::GetLODPackageName() const
```

AST · строки 1325–1335

```
1327 Если (LODPackageNames.IsValidIndex(LevelLODIndex))
1329   Возвращает LODPackageNames[LevelLODIndex]
1331 Иначе
1333   Возвращает GetWorldAssetPackageFName()
```

<a id="sym-1331970"></a>

## ULevelStreaming::GetLODPackageNameToLoad

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1337 · function

```
FName ULevelStreaming::GetLODPackageNameToLoad() const
```

AST · строки 1337–1347

```
1339 Если (LODPackageNames.IsValidIndex(LevelLODIndex))
1341   Возвращает LODPackageNamesToLoad.IsValidIndex(LevelLODIndex) ? LODPackageNamesToLoad[LevelLODIndex] : NAME_None
1343 Иначе
1345   Возвращает PackageNameToLoad
```

<a id="sym-1331971"></a>

## ULevelStreaming::RemoveLevelFromCollectionForReload

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1350 · function

```
void ULevelStreaming::RemoveLevelFromCollectionForReload()
```

AST · строки 1350–1360

```
1352 Если (LoadedLevel)
1355   Если (LoadedLevel->GetCachedLevelCollection())
1357     Вызывает LoadedLevel->GetCachedLevelCollection()->RemoveLevel(LoadedLevel)
```

<a id="sym-1331972"></a>

## ULevelStreaming::AddLevelToCollectionAfterReload

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1362 · function

```
void ULevelStreaming::AddLevelToCollectionAfterReload()
```

AST · строки 1362–1375

```
1364 Если (LoadedLevel)
1367   Если (LoadedLevel->GetCachedLevelCollection())
1369     Вызывает LoadedLevel->GetCachedLevelCollection()->RemoveLevel(LoadedLevel)
1372   Объявляет — FLevelCollection& LC = GetWorld()->FindOrAddCollectionForLevelStreaming(this);
1373   Вызывает LC.AddLevel(LoadedLevel)
```

<a id="sym-1331973"></a>

## ULevelStreaming::RemoveLevelAnnotation

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1380 · function

```
void ULevelStreaming::RemoveLevelAnnotation(const ULevel * Level)
```

Передаёт управление ULevelStreaming::LevelAnnotations.RemoveAnnotation с аргументами Level. Сам вызов записан как отдельная инструкция.

AST · строки 1380–1383

```
1382 Вызывает ULevelStreaming::LevelAnnotations.RemoveAnnotation(Level)
```

<a id="sym-1331974"></a>

## ULevelStreaming::FindStreamingLevel

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1385 · function

```
ULevelStreaming * ULevelStreaming::FindStreamingLevel(const ULevel * Level)
```

AST · строки 1385–1402

```
1387 Объявляет — ULevelStreaming* FoundLevelStreaming = nullptr;
1388 Если (Level && ensure(IsValid(Level)))
1390   Если (Level->OwningWorld && !Level->IsPersistentLevel())
1392     Объявляет — FLevelAnnotation LevelAnnotation = LevelAnnotations.GetAnnotation(Level);
1393     Если (LevelAnnotation.LevelStreaming)
1395       Вызывает check(LevelAnnotation.LevelStreaming->GetLoadedLevel() == Level)
1396       Записывает в FoundLevelStreaming значение LevelAnnotation.LevelStreaming
1401 Возвращает FoundLevelStreaming
```

<a id="sym-1331975"></a>

## ULevelStreaming::SetLoadedLevel

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1404 · function

```
void ULevelStreaming::SetLoadedLevel(ULevel * Level)
```

AST · строки 1404–1453

```
1407 Вызывает check(PendingUnloadLevel == nullptr)
1408 Записывает в PendingUnloadLevel значение LoadedLevel
1409 Записывает в LoadedLevel значение Level
1410 Записывает в bHasCachedLoadedLevelPackageName значение false
1413 Вызывает FLevelStreamingGCHelper::CancelUnloadRequest(LoadedLevel)
1416 Объявляет — UWorld* World = GetWorld();
1417 Объявляет — FLevelCollection& LC = World->FindOrAddCollectionForLevelStreaming(this);
1418 Вызывает LC.RemoveLevel(PendingUnloadLevel)
1420 Если (PendingUnloadLevel)
1422   Вызывает RemoveLevelAnnotation(PendingUnloadLevel)
1425 Если (LoadedLevel)
1427   Записывает в LoadedLevel->OwningWorld значение World
1428   Вызывает ULevelStreaming::LevelAnnotations.AddAnnotation(LoadedLevel, FLevelAnnotation(this))
1431   Если (LoadedLevel->GetCachedLevelCollection())
1433     Вызывает LoadedLevel->GetCachedLevelCollection()->RemoveLevel(LoadedLevel)
1435   Вызывает LC.AddLevel(LoadedLevel)
1437   Вызывает SetCurrentState((LoadedLevel->bIsVisible ? ELevelStreamingState::LoadedVisible : ELevelStreamingState::LoadedNotVisible))
1439 Иначе
1441   Вызывает SetCurrentState(ELevelStreamingState::Unloaded)
1444 Вызывает World->UpdateStreamingLevelShouldBeConsidered(this)
1447 Вызывает OnLevelLoadedChanged(LoadedLevel)
1449 Если (LoadedLevel)
1451   Вызывает LoadedLevel->OnLevelLoaded()
```

<a id="sym-1331976"></a>

## ULevelStreaming::DiscardPendingUnloadLevel

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1455 · function

```
void ULevelStreaming::DiscardPendingUnloadLevel(UWorld * PersistentWorld)
```

AST · строки 1455–1470

```
1457 Если (PendingUnloadLevel)
1459   Если (PendingUnloadLevel->bIsVisible)
1461     Вызывает PersistentWorld->RemoveFromWorld(PendingUnloadLevel)
1464   Если (!PendingUnloadLevel->bIsVisible)
1466     Вызывает FLevelStreamingGCHelper::RequestUnload(PendingUnloadLevel)
1467     Записывает в PendingUnloadLevel значение nullptr
```

<a id="sym-1331977"></a>

## ULevelStreaming::IsDesiredLevelLoaded

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1472 · function

```
bool ULevelStreaming::IsDesiredLevelLoaded() const
```

AST · строки 1472–1484

```
1474 Если (LoadedLevel)
1476   Объявляет — const bool bIsGameWorld = GetWorld()->IsGameWorld();
1477   Объявляет — const FName DesiredPackageName = bIsGameWorld ? GetLODPackageName() : GetWorldAssetPackageFName();
1478   Объявляет — const FName LoadedLevelPackageName = GetLoadedLevelPackageName();
1480   Возвращает (LoadedLevelPackageName == DesiredPackageName)
1483 Возвращает false
```

<a id="sym-1331978"></a>

## ULevelStreaming::PrepareLoadedLevel

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1486 · function

```
void ULevelStreaming::PrepareLoadedLevel(ULevel * InLevel,UPackage * InLevelPackage,int32 InPIEInstanceID)
```

AST · строки 1486–1552

```
1488 Вызывает check(InLevel)
1489 Объявляет — UWorld* LevelOwningWorld = InLevel->OwningWorld;
1491 Записывает в InLevel->bGarbageCollectionClusteringEnabled значение bGarbageCollectionClusteringEnabled
1492 Ветка препроцессора — #if WITH_EDITOR
1493   Вызывает InLevel->SetEditorPathOwner(EditorPathOwner.Get())
1496 Если (ensure(LevelOwningWorld))
1498   Если (LoadedLevel && (LevelOwningWorld->IsLevelMakingVisible(LoadedLevel) || LevelOwningWorld->IsLevelMakingInvisible(LoadedLevel)))
1502     Вызывает UE_LOGF(LogLevelStreaming, Verbose, "Delaying setting result of async load new level %ls, because current loaded level still processing visibility request", *InLevelPackage->GetName())
1504   Иначе
1506     Вызывает check(PendingUnloadLevel == nullptr)
1508     Ветка препроцессора — #if WITH_EDITOR
1509       Если (InPIEInstanceID != INDEX_NONE)
1511         Вызывает InLevel->FixupForPIE(InPIEInstanceID)
1514     Вызывает SetLoadedLevel(InLevel)
1516     Вызывает OnLevelLoaded.Broadcast()
1520 Вызывает InLevel->HandleLegacyMapBuildData()
1523 Вызывает IStreamingManager::Get().AddLevel(InLevel)
1526 Если (ShouldRequireFullVisibilityToRender())
1528   Записывает в InLevel->bRequireFullVisibilityToRender значение true
1530   Если (LODPackageNames.Num() > 0)
1532     Записывает в InLevel->bClientOnlyVisible значение LODPackageNames.Contains(InLevelPackage->GetFName())
1537 Обновляет InLevel->bClientOnlyVisible операцией |= с bClientOnlyVisible
1540 Если (ensure(LevelOwningWorld) && LevelOwningWorld->WorldType == EWorldType::Editor)
1542   Вызывает LevelOwningWorld->AddLevel(InLevel)
1543   Ветка препроцессора — #if WITH_EDITOR
1545     Если (!InLevel->bAlreadyMovedActors)
1547       Вызывает FLevelUtils::ApplyEditorTransform(this, false)
1548       Записывает в InLevel->bAlreadyMovedActors значение true
```

<a id="sym-1331979"></a>

## ULevelStreaming::ValidateUniqueWorldAsset

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1554 · function

```
bool ULevelStreaming::ValidateUniqueWorldAsset(UWorld * PersistentWorld)
```

AST · строки 1554–1586

```
1557 Перебор — for (ULevelStreaming* OtherLevel : PersistentWorld->GetStreamingLevels())
1559   Если (OtherLevel == nullptr || OtherLevel == this)
1561     Переходит к следующей итерации — continue;
1564   Объявляет — const ELevelStreamingState OtherState = OtherLevel->CurrentState;
1565   Если (OtherState == ELevelStreamingState::FailedToLoad || OtherState == ELevelStreamingState::Removed || (OtherState == ELevelStreamingState::Unloaded && (OtherLevel->TargetState == ELevelStreamingTargetState::Unloaded || OtherLevel->TargetState == ELevelStreamingTargetState::UnloadedAndRemoved)))
1568     Переходит к следующей итерации — continue;
1571   Если (OtherLevel->WorldAsset == WorldAsset)
1573     Если (OtherLevel->GetIsRequestingUnloadAndRemoval())
1575       Возвращает false
1577     Иначе
1579       Вызывает UE_LOGF(LogLevelStreaming, Warning, "Streaming Level '%ls' uses same destination for level ('%ls') as '%ls'. Level cannot be loaded again and this StreamingLevel will be flagged as failed to load.", *GetPathName(), *WorldAsset.GetLongPackageName(), *OtherLevel->GetPathName())
1580       Вызывает SetCurrentState(ELevelStreamingState::FailedToLoad)
1581       Возвращает false
1585 Возвращает true
```

<a id="sym-1331980"></a>

## ULevelStreaming::RequestLevel

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1588 · function

```
bool ULevelStreaming::RequestLevel(UWorld * PersistentWorld,bool bAllowLevelLoadRequests,EReqLevelBlock BlockPolicy)
```

AST · строки 1588–1830

```
1591 Если (CurrentState == ELevelStreamingState::Loading)
1593   Возвращает true
1597 Если (CurrentState == ELevelStreamingState::FailedToLoad)
1599   Возвращает false
1602 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ULevelStreaming_RequestLevel)
1603 Объявляет — FScopeCycleCounterUObject Context(PersistentWorld);
1606 Объявляет — const bool bIsGameWorld = PersistentWorld->IsGameWorld();
1607 Объявляет — const FName DesiredPackageName = bIsGameWorld ? GetLODPackageName() : GetWorldAssetPackageFName();
1608 Объявляет — const FName LoadedLevelPackageName = GetLoadedLevelPackageName();
1611 Если (LoadedLevel && LoadedLevelPackageName == DesiredPackageName)
1613   Возвращает true
1617 Если (PendingUnloadLevel)
1619   Возвращает false
1623 Если (LoadedLevel && (PersistentWorld->IsLevelMakingVisible(LoadedLevel) || PersistentWorld->IsLevelMakingInvisible(LoadedLevel)))
1625   Вызывает UE_LOGF(LogLevelStreaming, Verbose, "Delaying load of new level %ls, because %ls still processing visibility request.", *DesiredPackageName.ToString(), *CachedLoadedLevelPackageName.ToString())
1626   Возвращает false
1630 Если (!ValidateUniqueWorldAsset(PersistentWorld))
1632   Возвращает false
1635 Вызывает TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("LevelStreaming - %s"), *GetPathName())
1637 Объявляет — EPackageFlags PackageFlags = PKG_ContainsMap;
1638 Объявляет — int32 PIEInstanceID = INDEX_NONE;
1641 Объявляет — UWorld* World = nullptr;
1642 Объявляет — UPackage* LevelPackage = (UPackage*)StaticFindObjectFast(UPackage::StaticClass(), nullptr, DesiredPackageName, EFindObjectFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage);
1644 Если (LevelPackage)
1647   Записывает в World значение UWorld::FindWorldInPackage(LevelPackage)
1650   Если (!World)
1652     Записывает в World значение UWorld::FollowWorldRedirectorInPackage(LevelPackage)
1653     Записывает в LevelPackage значение World ? World->GetOutermost() : nullptr
1659 Если ( LevelPackage == nullptr && PersistentWorld->IsPlayInEditor() )
1661   Если (PersistentWorld->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
1663     Обновляет PackageFlags операцией |= с PKG_PlayInEditor
1665   Записывает в PIEInstanceID значение PersistentWorld->GetOutermost()->GetPIEInstanceID()
1667   Объявляет — const FString NonPrefixedLevelName = UWorld::StripPIEPrefixFromPackageName(DesiredPackageName.ToString(), PersistentWorld->StreamingLevelsPrefix);
1668   Объявляет — UPackage* EditorLevelPackage = FindObjectFast<UPackage>(nullptr, FName(*NonPrefixedLevelName));
1670   Объявляет — bool bShouldDuplicate = EditorLevelPackage && (BlockPolicy == AlwaysBlock || EditorLevelPackage->IsDirty() || !GEngine->PreferToStreamLevelsInPIE());
1671   Если (bShouldDuplicate)
1674     Объявляет — UWorld* PIELevelWorld = UWorld::DuplicateWorldForPIE(NonPrefixedLevelName, PersistentWorld);
1675     Если (PIELevelWorld)
1677       Вызывает check(PendingUnloadLevel == NULL)
1678       Вызывает SetLoadedLevel(PIELevelWorld->PersistentLevel)
1682       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnLevelLoaded_Broadcast)
1683       Вызывает OnLevelLoaded.Broadcast()
1686       Возвращает true
1688     Иначе
1688       Если (PersistentWorld->WorldComposition == NULL)
1690         Если ( bAllowLevelLoadRequests )
1692           Вызывает UE_LOGF(LogLevelStreaming, Log, "World to duplicate for PIE '%ls' not found. Attempting load.", *NonPrefixedLevelName)
1694         Иначе
1696           Вызывает UE_LOGF(LogLevelStreaming, Warning, "Unable to duplicate PIE World: '%ls'", *NonPrefixedLevelName)
1703 Если (LevelPackage)
1705   Если (World != nullptr)
1707     Если (!IsValid(World))
1711       Вызывает UE_LOGF(LogLevelStreaming, Verbose, "RequestLevel: World is pending kill %ls", *DesiredPackageName.ToString())
1712       Возвращает false
1715     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1716       Если (World->PersistentLevel == nullptr)
1718         Вызывает UE_LOGF(LogLevelStreaming, Error, "World exists but PersistentLevel doesn't for %ls, most likely caused by reference to world of unloaded level and GC setting reference to null while keeping world object", *World->GetOutermost()->GetName())
1719         Вызывает UE_LOGF(LogLevelStreaming, Error, "Most likely caused by reference to world of unloaded level and GC setting reference to null while keeping world object. Referenced by:")
1721         Вызывает FReferenceChainSearch::FindAndPrintStaleReferencesToObject(World, UObjectBaseUtility::IsGarbageEliminationEnabled() ? EPrintStaleReferencesOptions::Fatal : (EPrintStaleReferencesOptions::Error | EPrintStaleReferencesOptions::Ensure))
1723         Возвращает false
1733     Если (!ULevelStreaming::ShouldReuseUnloadedButStillAroundLevels(World->PersistentLevel))
1735       Вызывает UE_LOGF(LogLevelStreaming, Verbose, "Trying to reuse level %ls but ShouldReuseUnloadedButStillAroundLevels returns false. Trash the current package and reload.", *LevelPackage->GetName())
1736       Вызывает TrashObject(LevelPackage)
1737       Возвращает false
1740     Если (World->PersistentLevel != LoadedLevel)
1743       Записывает в World->WorldType значение PersistentWorld->WorldType
1744       Записывает в World->PersistentLevel->OwningWorld значение PersistentWorld
1746       Вызывает PrepareLoadedLevel(World->PersistentLevel, LevelPackage, PIEInstanceID)
1749     Возвращает true
1754 Если (bAllowLevelLoadRequests)
1756   Объявляет — const FName DesiredPackageNameToLoad = bIsGameWorld ? GetLODPackageNameToLoad() : PackageNameToLoad;
1757   Объявляет — FString NormalizedPackageName = (DesiredPackageNameToLoad.IsNone() ? DesiredPackageName : DesiredPackageNameToLoad).ToString();
1759   Записывает в NormalizedPackageName значение FPackageName::ObjectPathToPackageName(NormalizedPackageName)
1760   Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(NormalizedPackageName);
1762   Вызывает SetCurrentState(ELevelStreamingState::Loading)
1763   Вызывает OnLoadingStarted()
1765   Вызывает ULevel::StreamedLevelsOwningWorld.Add(DesiredPackageName, PersistentWorld)
1766   Записывает в UWorld::WorldTypePreLoadMap.FindOrAdd(DesiredPackageName) значение PersistentWorld->WorldType
1769   Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "RequestLevel - " ) + DesiredPackageName.ToString() )) )
1770   Вызывает TRACE_BEGIN_REGION(*WriteToString<256>(TEXT("Load: "), FNameBuilder(DesiredPackageName)), TEXT("LevelStreaming"))
1772   Объявляет — FLinkerInstancingContext* InstancingContextPtr = nullptr;
1773   Ветка препроцессора — #if WITH_EDITOR
1774     Объявляет — FLinkerInstancingContext InstancingContext;
1775     Если (DesiredPackageName != NAME_None && PackagePath.GetPackageFName() != DesiredPackageName)
1780       Если (!bIsGameWorld)
1782         Объявляет — UPackage* NewPackage = CreatePackage(*DesiredPackageName.ToString());
1783         Вызывает NewPackage->SetFlags(RF_Transient)
1788       Объявляет — const FString ExternalActorsPathStr = ULevel::GetExternalActorsPath(PackagePath.GetPackageName());
1789       Объявляет — const FString DesiredPackageNameStr = DesiredPackageName.ToString();
1791       Вызывает InstancingContext.AddPackageMappingFunc([ExternalActorsPathStr, DesiredPackageNameStr](FName Original) { const FString OriginalStr = Original.ToString(); if (OriginalStr.StartsWith(ExternalActorsPathStr)) { return FName(*ULevel::GetExternalActorPackageInstanceName(DesiredPackageNameStr, OriginalStr)); } return Original; })
1801       Записывает в InstancingContextPtr значение &InstancingContext
1804   Записывает в LastAsyncLoadPackagePath значение PackagePath
1806   Объявляет — int32 OutAsyncLoadPriority;
1807   Если (!FMath::AddAndCheckForOverflow(LevelStreamingCVars::GLevelStreamingPriorityBias, GetPriority(), OutAsyncLoadPriority))
1809     Записывает в OutAsyncLoadPriority значение MAX_int32
1811   Вызывает AsyncRequestIDs.Add(LoadPackageAsync(PackagePath, DesiredPackageName, FLoadPackageAsyncDelegate::CreateUObject(this, &ULevelStreaming::AsyncLevelLoadComplete), PackageFlags, PIEInstanceID, OutAsyncLoadPriority, InstancingContextPtr))
1815   Если (BlockPolicy == AlwaysBlock || (ShouldBeAlwaysLoaded() && BlockPolicy != NeverBlock))
1817     Если (IsAsyncLoading())
1819       Вызывает UE_LOGF(LogStreaming, Display, "ULevelStreaming::RequestLevel(%ls) is flushing async loading", *DesiredPackageName.ToString())
1824     Объявляет — TArray<int32> LocalRequestIDs = AsyncRequestIDs;
1825     Вызывает FlushAsyncLoading(LocalRequestIDs)
1829 Возвращает true
```

<a id="sym-1331981"></a>

## ULevelStreaming::RequestLevel::__anond29b4c5a0502

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1792 · function

```
ULevelStreaming::RequestLevel::__anond29b4c5a0502(FName Original)
```

Лямбда AST · строки 1792–1799

```
1791 Захват лямбды — [ExternalActorsPathStr, DesiredPackageNameStr]
1793 Объявляет — const FString OriginalStr = Original.ToString();
1794 Если (OriginalStr.StartsWith(ExternalActorsPathStr))
1796   Возвращает FName(*ULevel::GetExternalActorPackageInstanceName(DesiredPackageNameStr, OriginalStr))
1798 Возвращает Original
```

<a id="sym-1331982"></a>

## ULevelStreaming::AsyncLevelLoadComplete

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1832 · function

```
void ULevelStreaming::AsyncLevelLoadComplete(const FName & InPackageName,UPackage * InLoadedPackage,EAsyncLoadingResult::Type Result)
```

AST · строки 1832–1967

```
1835 Вызывает SetCurrentState(ELevelStreamingState::LoadedNotVisible)
1836 Вызывает OnLoadingFinished()
1837 Объявляет — FPackagePath PackagePath = MoveTemp(LastAsyncLoadPackagePath);
1839 Если (InLoadedPackage)
1841   Объявляет — UPackage* LevelPackage = InLoadedPackage;
1844   Объявляет — UWorld* World = UWorld::FindWorldInPackage(LevelPackage);
1846   Если (World)
1848     Если (ULevel* Level = World->PersistentLevel)
1850       Вызывает PrepareLoadedLevel(Level, LevelPackage, GetOutermost()->GetPIEInstanceID())
1852     Иначе
1854       Вызывает UE_LOGF(LogLevelStreaming, Warning, "Couldn't find ULevel object in package '%ls'", *InPackageName.ToString() )
1857   Иначе
1860     Вызывает LevelPackage->ClearPackageFlags(PKG_ContainsMap)
1863     Объявляет — UObjectRedirector* WorldRedirector = nullptr;
1864     Объявляет — UWorld* DestinationWorld = UWorld::FollowWorldRedirectorInPackage(LevelPackage, &WorldRedirector);
1865     Если (DestinationWorld)
1875       Объявляет — FName OldDesiredPackageName = InPackageName;
1876       Объявляет — TWeakObjectPtr<UWorld>* OwningWorldPtr = ULevel::StreamedLevelsOwningWorld.Find(OldDesiredPackageName);
1877       Объявляет — UWorld* OwningWorld = OwningWorldPtr ? OwningWorldPtr->Get() : NULL;
1878       Вызывает ULevel::StreamedLevelsOwningWorld.Remove(OldDesiredPackageName)
1882       Объявляет — const bool bLoadingIntoDifferentPackage = (GetWorldAssetPackageFName() != PackageNameToLoad) && (PackageNameToLoad != NAME_None);
1885       Записывает в PackageNameToLoad значение DestinationWorld->GetOutermost()->GetFName()
1887       Если ( PackageNameToLoad != OldDesiredPackageName )
1889         Объявляет — EWorldType::Type* OldPackageWorldType = UWorld::WorldTypePreLoadMap.Find(OldDesiredPackageName);
1890         Если ( OldPackageWorldType )
1892           Записывает в UWorld::WorldTypePreLoadMap.FindOrAdd(PackageNameToLoad) значение *OldPackageWorldType
1893           Вызывает UWorld::WorldTypePreLoadMap.Remove(OldDesiredPackageName)
1898       Если ( bLoadingIntoDifferentPackage )
1902         Объявляет — FLinkerLoad* PackageLinker = FLinkerLoad::FindExistingLinkerForPackage(LevelPackage);
1903         Если (PackageLinker)
1905           Вызывает PackageLinker->Detach()
1906           Вызывает DeleteLoader(PackageLinker)
1907           Записывает в PackageLinker значение nullptr
1912         Вызывает WorldRedirector->Rename(NULL, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
1915         Записывает в DestinationWorld->WorldType значение EWorldType::Inactive
1917       Иначе
1920         Если (OwningWorld)
1922           Если (DestinationWorld->PersistentLevel)
1924             Записывает в DestinationWorld->PersistentLevel->OwningWorld значение OwningWorld
1929           Вызывает DestinationWorld->PersistentLevel->InvalidateModelSurface()
1930           Вызывает DestinationWorld->PersistentLevel->CommitModelSurfaces()
1933         Вызывает SetWorldAsset(DestinationWorld)
1936     Иначе
1938       Вызывает UE_LOGF(LogLevelStreaming, Warning, "Failed to find a world in package '%ls'", *InPackageName.ToString())
1939       Вызывает SetCurrentState(ELevelStreamingState::FailedToLoad)
1940       Вызывает SetShouldBeLoaded(false)
1944 Иначе
1944   Если (Result == EAsyncLoadingResult::Canceled)
1947     Вызывает SetCurrentState(ELevelStreamingState::Unloaded)
1948     Вызывает SetShouldBeLoaded(false)
1950   Иначе
1952     Вызывает UE_LOGF(LogLevelStreaming, Warning, "Failed to load package '%ls'", *InPackageName.ToString())
1953     Если (!FPackageName::DoesPackageExist(PackagePath, &PackagePath))
1955       Вызывает UE_LOGF(LogLevelStreaming, Error, "Couldn't find file for package %ls.", *PackagePath.GetDebugName())
1957     Вызывает SetCurrentState(ELevelStreamingState::FailedToLoad)
1958     Вызывает SetShouldBeLoaded(false)
1962 Вызывает UWorld::WorldTypePreLoadMap.Remove(InPackageName)
1963 Вызывает ULevel::StreamedLevelsOwningWorld.Remove(InPackageName)
1965 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, *(FString( TEXT( "RequestLevelComplete - " ) + InPackageName.ToString() )) )
1966 Вызывает TRACE_END_REGION(*WriteToString<256>(TEXT("Load: "), FNameBuilder(InPackageName)))
```

<a id="sym-1331983"></a>

## ULevelStreaming::IsStreamingStatePending

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1969 · function

```
bool ULevelStreaming::IsStreamingStatePending() const
```

AST · строки 1969–1988

```
1971 Объявляет — UWorld* PersistentWorld = GetWorld();
1972 Если (PersistentWorld)
1974   Если (IsLevelLoaded() == ShouldBeLoaded() && (IsLevelVisible() == ShouldBeVisible() || !ShouldBeLoaded()))
1977     Объявляет — const FName DesiredPackageName = PersistentWorld->IsGameWorld() ? GetLODPackageName() : GetWorldAssetPackageFName();
1978     Если (!LoadedLevel || CachedLoadedLevelPackageName == DesiredPackageName)
1980       Возвращает false
1984   Возвращает true
1987 Возвращает false
```

<a id="sym-1331984"></a>

## ULevelStreaming::SetIsRequestingUnloadAndRemoval

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 1990 · function

```
void ULevelStreaming::SetIsRequestingUnloadAndRemoval(const bool bInIsRequestingUnloadAndRemoval)
```

AST · строки 1990–2005

```
1992 Если (bInIsRequestingUnloadAndRemoval != bIsRequestingUnloadAndRemoval)
1994   Записывает в bIsRequestingUnloadAndRemoval значение bInIsRequestingUnloadAndRemoval
1997   Если (bInIsRequestingUnloadAndRemoval)
1999     Если (UWorld* World = GetWorld())
2001       Вызывает World->UpdateStreamingLevelShouldBeConsidered(this)
```

<a id="sym-1331985"></a>

## ULevelStreaming::SetShouldBeVisibleInEditor

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2008 · function

```
void ULevelStreaming::SetShouldBeVisibleInEditor(const bool bInShouldBeVisibleInEditor)
```

AST · строки 2008–2018

```
2010 Если (bInShouldBeVisibleInEditor != bShouldBeVisibleInEditor)
2012   Записывает в bShouldBeVisibleInEditor значение bInShouldBeVisibleInEditor
2013   Если (UWorld* World = GetWorld())
2015     Вызывает World->UpdateStreamingLevelShouldBeConsidered(this)
```

<a id="sym-1331986"></a>

## ULevelStreaming::CreateInstance

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2021 · function

```
ULevelStreaming * ULevelStreaming::CreateInstance(const FString & InstanceUniqueName)
```

AST · строки 2021–2059

```
2023 Объявляет — ULevelStreaming* StreamingLevelInstance = nullptr;
2025 Объявляет — UWorld* InWorld = GetWorld();
2026 Если (InWorld)
2029   Объявляет — FString InstanceShortPackageName = InWorld->StreamingLevelsPrefix + FPackageName::GetShortName(InstanceUniqueName);
2030   Объявляет — FString InstancePackagePath = FPackageName::GetLongPackagePath(GetWorldAssetPackageName()) + TEXT("/");
2031   Объявляет — FName InstanceUniquePackageName = FName(*(InstancePackagePath + InstanceShortPackageName));
2034   Объявляет — const bool bUniqueName = (InWorld->GetStreamingLevels().IndexOfByPredicate(ULevelStreaming::FPackageNameMatcher(InstanceUniquePackageName)) == INDEX_NONE);
2036   Если (bUniqueName)
2038     Записывает в StreamingLevelInstance значение NewObject<ULevelStreaming>(InWorld, GetClass(), NAME_None, RF_Transient, NULL)
2040     Записывает в StreamingLevelInstance->PackageNameToLoad значение ((PackageNameToLoad == NAME_None) ? GetWorldAssetPackageFName() : PackageNameToLoad)
2043     Объявляет — FSoftObjectPath WorldAssetPath(*WriteToString<512>(InstanceUniquePackageName, TEXT("."), FPackageName::GetShortName(StreamingLevelInstance->PackageNameToLoad)));
2044     Вызывает StreamingLevelInstance->SetWorldAsset(TSoftObjectPtr<UWorld>(WorldAssetPath))
2045     Вызывает StreamingLevelInstance->SetShouldBeLoaded(false)
2046     Вызывает StreamingLevelInstance->SetShouldBeVisible(false)
2047     Записывает в StreamingLevelInstance->LevelTransform значение LevelTransform
2050     Вызывает InWorld->AddStreamingLevel(StreamingLevelInstance)
2052   Иначе
2054     Вызывает UE_LOGF(LogStreaming, Warning, "Provided streaming level instance name is not unique: %ls", *InstanceUniquePackageName.ToString())
2058 Возвращает StreamingLevelInstance
```

<a id="sym-1331987"></a>

## ULevelStreaming::BroadcastLevelLoadedStatus

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2061 · function

```
void ULevelStreaming::BroadcastLevelLoadedStatus(UWorld * PersistentWorld,FName LevelPackageName,bool bLoaded)
```

AST · строки 2061–2077

```
2063 Перебор — for (ULevelStreaming* StreamingLevel : PersistentWorld->GetStreamingLevels())
2065   Если (StreamingLevel->GetWorldAssetPackageFName() == LevelPackageName)
2067     Если (bLoaded)
2069       Вызывает StreamingLevel->OnLevelLoaded.Broadcast()
2071     Иначе
2073       Вызывает StreamingLevel->OnLevelUnloaded.Broadcast()
```

<a id="sym-1331988"></a>

## ULevelStreaming::BroadcastLevelVisibleStatus

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2079 · function

```
void ULevelStreaming::BroadcastLevelVisibleStatus(UWorld * PersistentWorld,FName LevelPackageName,bool bVisible)
```

AST · строки 2079–2102

```
2081 Объявляет — TArray<ULevelStreaming*, TInlineAllocator<1>> LevelsToBroadcast;
2083 Перебор — for (ULevelStreaming* StreamingLevel : PersistentWorld->GetStreamingLevels())
2085   Если (StreamingLevel->GetWorldAssetPackageFName() == LevelPackageName)
2087     Вызывает LevelsToBroadcast.Add(StreamingLevel)
2091 Перебор — for (ULevelStreaming* StreamingLevel : LevelsToBroadcast)
2093   Если (bVisible)
2095     Вызывает StreamingLevel->OnLevelShown.Broadcast()
2097   Иначе
2099     Вызывает StreamingLevel->OnLevelHidden.Broadcast()
```

<a id="sym-1331989"></a>

## ULevelStreaming::SetWorldAsset

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2104 · function

```
void ULevelStreaming::SetWorldAsset(const TSoftObjectPtr<UWorld> & NewWorldAsset)
```

AST · строки 2104–2122

```
2106 Если (WorldAsset != NewWorldAsset)
2108   Записывает в WorldAsset значение NewWorldAsset
2109   Записывает в bHasCachedWorldAssetPackageFName значение false
2110   Записывает в bHasCachedLoadedLevelPackageName значение false
2112   Если (CurrentState == ELevelStreamingState::FailedToLoad)
2114     Вызывает SetCurrentState(ELevelStreamingState::Unloaded)
2117   Если (UWorld* World = GetWorld())
2119     Вызывает World->UpdateStreamingLevelShouldBeConsidered(this)
```

<a id="sym-1331990"></a>

## ULevelStreaming::GetWorldAssetPackageName

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2124 · function

```
FString ULevelStreaming::GetWorldAssetPackageName() const
```

AST · строки 2124–2127

```
2126 Возвращает GetWorldAssetPackageFName().ToString()
```

<a id="sym-1331991"></a>

## ULevelStreaming::GetWorldAssetPackageFName

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2129 · function

```
FName ULevelStreaming::GetWorldAssetPackageFName() const
```

AST · строки 2129–2137

```
2131 Если (!bHasCachedWorldAssetPackageFName)
2133   Записывает в CachedWorldAssetPackageFName значение WorldAsset.ToSoftObjectPath().GetLongPackageFName()
2134   Записывает в bHasCachedWorldAssetPackageFName значение true
2136 Возвращает CachedWorldAssetPackageFName
```

<a id="sym-1331992"></a>

## ULevelStreaming::GetLoadedLevelPackageName

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2139 · function

```
FName ULevelStreaming::GetLoadedLevelPackageName() const
```

AST · строки 2139–2148

```
2141 Если ( !bHasCachedLoadedLevelPackageName )
2143   Записывает в CachedLoadedLevelPackageName значение (LoadedLevel ? LoadedLevel->GetOutermost()->GetFName() : NAME_None)
2144   Записывает в bHasCachedLoadedLevelPackageName значение true
2147 Возвращает CachedLoadedLevelPackageName
```

<a id="sym-1331993"></a>

## ULevelStreaming::OnLoadingStarted

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2150 · function

```
void ULevelStreaming::OnLoadingStarted()
```

AST · строки 2150–2157

```
2152 Объявляет — UWorld* World = GetWorld();
2153 Если (World && World->IsGameWorld())
2155   Вызывает FWorldNotifyStreamingLevelLoading::Started(World)
```

<a id="sym-1331994"></a>

## ULevelStreaming::OnLoadingFinished

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2159 · function

```
void ULevelStreaming::OnLoadingFinished()
```

AST · строки 2159–2172

```
2162 Вызывает AsyncRequestIDs.Empty()
2164 Объявляет — UWorld* World = GetWorld();
2165 Если (World && World->IsGameWorld())
2167   Если (World->GetStreamingLevels().Contains(this))
2169     Вызывает FWorldNotifyStreamingLevelLoading::Finished(World)
```

<a id="sym-1331995"></a>

## ULevelStreaming::SetWorldAssetByPackageName

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2174 · function

```
void ULevelStreaming::SetWorldAssetByPackageName(FName InPackageName)
```

AST · строки 2174–2182

```
2177 Объявляет — const FString TargetWorldPackageName = InPackageName.ToString();
2178 Объявляет — const FString TargetWorldObjectName = UWorld::RemovePIEPrefix(FPackageName::GetLongPackageAssetName(TargetWorldPackageName));
2179 Объявляет — TSoftObjectPtr<UWorld> NewWorld;
2180 Записывает в NewWorld значение FString::Printf(TEXT("%s.%s"), *TargetWorldPackageName, *TargetWorldObjectName)
2181 Вызывает SetWorldAsset(NewWorld)
```

<a id="sym-1331996"></a>

## ULevelStreaming::RenameForPIE

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2184 · function

```
void ULevelStreaming::RenameForPIE(int32 PIEInstanceID,bool bKeepWorldAssetName)
```

AST · строки 2184–2227

```
2186 Объявляет — const UWorld* const World = GetWorld();
2189 Если (!WorldAsset.IsNull())
2191   Объявляет — FName NonPrefixedName = *UWorld::StripPIEPrefixFromPackageName(GetWorldAssetPackageName(), UWorld::BuildPIEPackagePrefix(PIEInstanceID));
2192   Вызывает NetDriverRenameStreamingLevelPackageForPIE(World, NonPrefixedName)
2195   Если (PackageNameToLoad == NAME_None)
2197     Записывает в PackageNameToLoad значение NonPrefixedName
2199   Объявляет — FName PlayWorldStreamingPackageName = FName(*UWorld::ConvertToPIEPackageName(GetWorldAssetPackageName(), PIEInstanceID));
2200   Вызывает FSoftObjectPath::AddPIEPackageName(PlayWorldStreamingPackageName)
2201   Если (bKeepWorldAssetName)
2203     Вызывает SetWorldAsset(TSoftObjectPtr<UWorld>(FSoftObjectPath(FString::Printf(TEXT("%s.%s"), *PlayWorldStreamingPackageName.ToString(), *FPackageName::ObjectPathToObjectName(WorldAsset.ToString())))))
2205   Иначе
2207     Вызывает SetWorldAssetByPackageName(PlayWorldStreamingPackageName)
2212 Если (LODPackageNames.Num() > 0)
2214   Вызывает LODPackageNamesToLoad.Reset(LODPackageNames.Num())
2215   Перебор — for (FName& LODPackageName : LODPackageNames)
2218     Вызывает LODPackageNamesToLoad.Add(LODPackageName)
2220     Объявляет — const FName NonPrefixedLODPackageName = LODPackageName;
2221     Записывает в LODPackageName значение FName(*UWorld::ConvertToPIEPackageName(LODPackageName.ToString(), PIEInstanceID))
2222     Вызывает FSoftObjectPath::AddPIEPackageName(LODPackageName)
2224     Вызывает NetDriverRenameStreamingLevelPackageForPIE(World, NonPrefixedLODPackageName)
```

<a id="sym-1331997"></a>

## ULevelStreaming::SetPriority

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2229 · function

```
void ULevelStreaming::SetPriority(const int32 NewPriority)
```

AST · строки 2229–2243

```
2231 Если (NewPriority != StreamingPriority)
2233   Записывает в StreamingPriority значение NewPriority
2235   Если (CurrentState != ELevelStreamingState::Removed && CurrentState != ELevelStreamingState::FailedToLoad)
2237     Если (UWorld* World = GetWorld())
2239       Вызывает World->UpdateStreamingLevelPriority(this)
```

<a id="sym-1331998"></a>

## ULevelStreaming::SetPriorityOverride

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2245 · function

```
void ULevelStreaming::SetPriorityOverride(const int32 PriorityOverride)
```

AST · строки 2245–2253

```
2247 Если (!StreamingPriorityOverrideBackup.IsSet())
2249   Записывает в StreamingPriorityOverrideBackup значение StreamingPriority
2252 Вызывает SetPriority(PriorityOverride)
```

<a id="sym-1331999"></a>

## ULevelStreaming::ResetPriorityOverride

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2255 · function

```
void ULevelStreaming::ResetPriorityOverride()
```

AST · строки 2255–2262

```
2257 Если (StreamingPriorityOverrideBackup.IsSet())
2259   Вызывает SetPriority(StreamingPriorityOverrideBackup.GetValue())
2260   Вызывает StreamingPriorityOverrideBackup.Reset()
```

<a id="sym-1332000"></a>

## ULevelStreaming::SetLevelLODIndex

Source/Runtime/Engine/Private/LevelStreaming.cpp, строка 2264 · function

```
void ULevelStreaming::SetLevelLODIndex(const int32 LODIndex)
```

AST · строки 2264–2280

```
2266 Если (LODIndex != LevelLODIndex)
2268   Записывает в LevelLODIndex значение LODIndex
2270   Если (CurrentState == ELevelStreamingState::FailedToLoad)
2272     Вызывает SetCurrentState(ELevelStreamingState::Unloaded)
2275   Если (UWorld* World = GetWorld())
2277     Вызывает World->UpdateStreamingLevelShouldBeConsidered(this)
```

