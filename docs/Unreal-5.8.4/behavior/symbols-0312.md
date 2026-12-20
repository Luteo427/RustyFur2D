# Записи 311001–312000

[По модулям](README.md) · [Предыдущий том](symbols-0311.md) · [Следующий том](symbols-0313.md)

<a id="sym-311001"></a>

## PV::Utilities::GetRandomHueColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Helpers/PVUtilities.cpp, строка 192 · function

```
FLinearColor PV::Utilities::GetRandomHueColor(float Alpha)
```

AST · строки 192–197

```
194 Записывает в Alpha значение FMath::Clamp(Alpha, 0.f, 1.f)
195 Объявляет — const float HueDeg = 240.f * Alpha;
196 Возвращает FLinearColor(HueDeg, 1, 1).HSVToLinearRGB()
```

<a id="sym-311002"></a>

## PV::Utilities::IsValidGrowthData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Helpers/PVUtilities.cpp, строка 199 · function

```
bool PV::Utilities::IsValidGrowthData(const FManagedArrayCollection & Collection)
```

AST · строки 199–212

```
201 Если (!Collection.HasGroup(PV::GroupNames::PointGroup) || !Collection.HasGroup(PV::GroupNames::BranchGroup))
205   Возвращает false
208 Объявляет — Facades::FPointFacade PointFacade = Facades::FPointFacade(Collection);
209 Объявляет — Facades::FBranchFacade BranchFacade = Facades::FBranchFacade(Collection);
211 Возвращает PointFacade.IsValid() && BranchFacade.IsValid()
```

<a id="sym-311003"></a>

## PV::Utilities::LerpValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Helpers/PVUtilities.cpp, строка 215 · function

```
T PV::Utilities::LerpValue(const T & A,const T & B,float Alpha)
```

AST · строки 215–226

```
217 Если (TIsIntegral<T>::Value)
219   Объявляет — const float Val = FMath::Lerp(static_cast<float>(A), static_cast<float>(B), Alpha);
220   Возвращает static_cast<T>(FMath::RoundToInt(Val))
222 Иначе
224   Возвращает FMath::Lerp(A, B, Alpha)
```

<a id="sym-311004"></a>

## PV::Utilities::LerpArrayElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Helpers/PVUtilities.cpp, строка 229 · function

```
TArray<T> PV::Utilities::LerpArrayElements(const TArray<T> & InArray1,const TArray<T> & InArray2,const float Alpha)
```

AST · строки 229–240

```
231 Объявляет — TArray<T> OutArray;
232 Вызывает OutArray.SetNumUninitialized(FMath::Min(InArray1.Num(), InArray2.Num()))
234 Цикл — for (int32 i = 0; i < FMath::Min(InArray1.Num(), InArray2.Num()); i++)
236   Записывает в OutArray[i] значение LerpValue(InArray1[i], InArray2[i], Alpha)
239 Возвращает OutArray
```

<a id="sym-311005"></a>

## PV::Utilities::AddInterpolatedPointToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Helpers/PVUtilities.cpp, строка 242 · function

```
int32 PV::Utilities::AddInterpolatedPointToCollection(FManagedArrayCollection & OutCollection,int32 BranchIndex,const int32 CurrentPointIndex,const int32 NextPointIndex,const float Alpha,const int32 BudNumber,bool CalculatePixelIndex)
```

AST · строки 242–380

```
245 Объявляет — Facades::FPointFacade PointFacade(OutCollection);
247 Объявляет — const FVector3f CurrentPointPosition = PointFacade.GetPosition(CurrentPointIndex);
248 Объявляет — const FVector3f NextPointPosition = PointFacade.GetPosition(NextPointIndex);
249 Объявляет — const FVector3f Position = FMath::Lerp(CurrentPointPosition, NextPointPosition, Alpha);
251 Объявляет — const float CurrentPointLengthFromRoot = PointFacade.GetLengthFromRoot(CurrentPointIndex);
252 Объявляет — const float NextPointLengthFromRoot = PointFacade.GetLengthFromRoot(NextPointIndex);
253 Объявляет — const float LengthFromRoot = FMath::Lerp(CurrentPointLengthFromRoot, NextPointLengthFromRoot, Alpha);
255 Объявляет — const auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(OutCollection);
256 Объявляет — const auto BranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(OutCollection);
257 Объявляет — const auto BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::GetAttribute(OutCollection);
258 Объявляет — const auto BudDirectionAttribute = PV::FBudDirectionAttribute::GetAttribute(OutCollection);
259 Объявляет — const auto PointPositionAttribute = PV::FPointPositionAttribute::GetAttribute(OutCollection);
260 Объявляет — const auto BudDevelopmentAttribute = PV::FBudDevelopmentAttribute::GetAttribute(OutCollection);
262 Объявляет — const int32 CurrentBranchPointIndex = BranchPointsAttribute.IsValidIndex(BranchIndex) ? BranchPointsAttribute[BranchIndex].IndexOfByKey(CurrentPointIndex) : INDEX_NONE;
266 Объявляет — const int32 NextBranchPointIndex = BranchPointsAttribute.IsValidIndex(BranchIndex) ? BranchPointsAttribute[BranchIndex].IndexOfByKey(NextPointIndex) : INDEX_NONE;
270 Вызывает check(CurrentBranchPointIndex != INDEX_NONE)
271 Вызывает check(NextBranchPointIndex != INDEX_NONE)
273 Объявляет — const float CurrentPointScale = AttributesHelper::GetBranchPointScale(PointScaleAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchIndex, CurrentBranchPointIndex);
276 Объявляет — const float NextPointScale = AttributesHelper::GetBranchPointScale(PointScaleAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchIndex, NextBranchPointIndex);
279 Объявляет — const float PointScale = FMath::Lerp(CurrentPointScale, NextPointScale, Alpha);
281 Объявляет — float CurrentSeedPScale = 0.f;
282 Вызывает PointFacade.GetSeedPScale(CurrentPointIndex, CurrentSeedPScale)
283 Объявляет — float NextSeedPScale = 0.f;
284 Вызывает PointFacade.GetSeedPScale(NextPointIndex, NextSeedPScale)
285 Объявляет — const float SeedPScale = FMath::Lerp(CurrentSeedPScale, NextSeedPScale, Alpha);
287 Объявляет — float CurrentSeedPScaleRatio = 1.f;
288 Вызывает PointFacade.GetSeedPScaleRatio(CurrentPointIndex, CurrentSeedPScaleRatio)
289 Объявляет — float NextSeedPScaleRatio = 1.f;
290 Вызывает PointFacade.GetSeedPScaleRatio(NextPointIndex, NextSeedPScaleRatio)
291 Объявляет — const float SeedPScaleRatio = FMath::Lerp(CurrentSeedPScaleRatio, NextSeedPScaleRatio, Alpha);
293 Объявляет — const float CurrentPointLengthFromSeed = PointFacade.GetLengthFromSeed(CurrentPointIndex);
294 Объявляет — const float NextPointLengthFromSeed = PointFacade.GetLengthFromSeed(NextPointIndex);
295 Объявляет — const float LengthFromSeed = FMath::Lerp(CurrentPointLengthFromSeed, NextPointLengthFromSeed, Alpha);
297 Объявляет — const TArray<float>& CurrentPointBudLightDetected = PointFacade.GetBudLightDetected(CurrentPointIndex);
298 Объявляет — const TArray<float>& NextPointBudLightDetected = PointFacade.GetBudLightDetected(NextPointIndex);
299 Объявляет — const TArray<float> BudLightDetected = LerpArrayElements(CurrentPointBudLightDetected, NextPointBudLightDetected, Alpha);
301 Объявляет — const TArray<int>& CurrentPointBudDevelopment = AttributesHelper::GetBudDevelopment(BudDevelopmentAttribute, BranchPointsAttribute,BranchParentNumberAttribute, BranchIndex, CurrentBranchPointIndex);
304 Объявляет — const TArray<int>& NextPointBudDevelopment = AttributesHelper::GetBudDevelopment(BudDevelopmentAttribute, BranchPointsAttribute,BranchParentNumberAttribute, BranchIndex, NextBranchPointIndex);
306 Объявляет — const TArray<int> BudDevelopment = LerpArrayElements(CurrentPointBudDevelopment, NextPointBudDevelopment, Alpha);
308 Объявляет — const TArray<float>& CurrentPointBudLateralMeristem = PointFacade.GetBudLateralMeristem(CurrentPointIndex);
309 Объявляет — const TArray<float>& NextPointBudLateralMeristem = PointFacade.GetBudLateralMeristem(NextPointIndex);
310 Объявляет — const TArray<float> BudLateralMeristem = LerpArrayElements(CurrentPointBudLateralMeristem, NextPointBudLateralMeristem, Alpha);
312 Объявляет — const TArray<float>& CurrentPointBudHormoneLevels = PointFacade.GetBudHormoneLevels(CurrentPointIndex);
313 Объявляет — const TArray<float>& NextPointBudHormoneLevels = PointFacade.GetBudHormoneLevels(NextPointIndex);
314 Объявляет — const TArray<float> BudHormoneLevels = LerpArrayElements(CurrentPointBudHormoneLevels, NextPointBudHormoneLevels, Alpha);
316 Объявляет — const TArray<FVector3f> CurrentPointBudDirections = AttributesHelper::GetBudDirection(BudDirectionAttribute, BranchPointsAttribute, BranchParentNumberAttribute, PointPositionAttribute, BranchIndex, CurrentBranchPointIndex);
319 Объявляет — const TArray<FVector3f>& NextPointBudDirections = AttributesHelper::GetBudDirection(BudDirectionAttribute, BranchPointsAttribute, BranchParentNumberAttribute, PointPositionAttribute, BranchIndex, NextBranchPointIndex);
322 Объявляет — const TArray<FVector3f> BudDirections = LerpArrayElements(CurrentPointBudDirections, NextPointBudDirections, Alpha);
324 Объявляет — TArray<int> CurrentPointBudStatus;
325 Вызывает PointFacade.GetBudStatus(CurrentPointIndex, CurrentPointBudStatus)
326 Объявляет — TArray<int> NextPointBudStatus;
327 Вызывает PointFacade.GetBudStatus(NextPointIndex, NextPointBudStatus)
328 Объявляет — TArray<int> BudStatus;
329 Вызывает BudStatus.SetNum(CurrentPointBudStatus.Num())
331 Вызывает check(BudStatus.Num() == 10)
334 Записывает в BudStatus[0] значение 0
336 Записывает в BudStatus[1] значение 0
338 Записывает в BudStatus[2] значение 1
340 Записывает в BudStatus[3] значение 0
342 Записывает в BudStatus[4] значение 0
344 Записывает в BudStatus[5] значение 1
346 Записывает в BudStatus[6] значение 1
348 Записывает в BudStatus[7] значение 0
350 Записывает в BudStatus[8] значение 0
352 Записывает в BudStatus[9] значение 0
354 Объявляет — const int32 NewIndex = PointFacade.AddElements(1);
355 Вызывает PointFacade.SetPosition(NewIndex, Position)
356 Вызывает PointFacade.SetLengthFromRoot(NewIndex, LengthFromRoot)
357 Вызывает PointFacade.SetPointScale(NewIndex, PointScale)
358 Вызывает PointFacade.SetSeedPScale(NewIndex, SeedPScale)
359 Вызывает PointFacade.SetSeedPScaleRatio(NewIndex, SeedPScaleRatio)
360 Вызывает PointFacade.SetLengthFromSeed(NewIndex, LengthFromSeed)
361 Вызывает PointFacade.SetBudLightDetected(NewIndex, BudLightDetected)
362 Вызывает PointFacade.SetBudDevelopment(NewIndex, BudDevelopment)
363 Вызывает PointFacade.SetBudLateralMeristem(NewIndex, BudLateralMeristem)
364 Вызывает PointFacade.SetBudNumber(NewIndex, BudNumber)
365 Вызывает PointFacade.SetBudHormoneLevels(NewIndex, BudHormoneLevels)
366 Вызывает PointFacade.SetBudDirections(NewIndex, BudDirections)
367 Вызывает PointFacade.SetBudStatus(NewIndex, BudStatus)
369 Если (CalculatePixelIndex)
371   Объявляет — auto NjordPixelIndexAttribute = FPointNjordPixelIndexAttribute::FindAttribute(OutCollection);
373   Если (NjordPixelIndexAttribute.IsValid())
375     Записывает в NjordPixelIndexAttribute[NewIndex] значение FMath::Lerp(NjordPixelIndexAttribute[CurrentPointIndex], NjordPixelIndexAttribute[NextPointIndex], Alpha)
379 Возвращает NewIndex
```

<a id="sym-311006"></a>

## PV::Utilities::DoesAssetExist

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Helpers/PVUtilities.cpp, строка 382 · function

```
bool PV::Utilities::DoesAssetExist(const FSoftObjectPath & InPath)
```

AST · строки 382–391

```
384 Если (InPath.IsNull())
386   Возвращает false
389 Объявляет — const FAssetData AssetData = IAssetRegistry::Get()->GetAssetByObjectPath(InPath);
390 Возвращает AssetData.IsValid()
```

<a id="sym-311007"></a>

## __anon3d0dce600111::MarkSubtreeForRemoval

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 13 · function

```
void __anon3d0dce600111::MarkSubtreeForRemoval(const int32 BranchIndex,const PV::Facades::FBranchFacade & BranchFacadeSource,const TMap<int32,int32> & BranchNumbersToBranchIDs,TArray<bool> & BranchesToRemove,TArray<bool> & PointsToRemove,const bool bSkipFirstPoint=false)
```

AST · строки 13–40

```
21 Записывает в BranchesToRemove[BranchIndex] значение true
22 Объявляет — const TArray<int32>& BranchPoints = BranchFacadeSource.GetPoints(BranchIndex);
24 Объявляет — const int32 StartingIndex = bSkipFirstPoint? 1: 0;
26 Цикл — for (int32 i = StartingIndex; i < BranchPoints.Num(); ++i)
28   Записывает в PointsToRemove[BranchPoints[i]] значение true
31 Перебор — for (const int32& ChildBranchNumber : BranchFacadeSource.GetImmediateChildren(BranchIndex))
33   Объявляет — const int32* ChildIndexPtr = BranchNumbersToBranchIDs.Find(ChildBranchNumber);
34   Если (ChildIndexPtr && !BranchesToRemove[*ChildIndexPtr])
36     Вызывает MarkSubtreeForRemoval(*ChildIndexPtr, BranchFacadeSource, BranchNumbersToBranchIDs, BranchesToRemove, PointsToRemove)
```

<a id="sym-311008"></a>

## FPVCarve::ApplyCarve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 43 · function

```
void FPVCarve::ApplyCarve(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const ECarveBasis CarveBasis,const float Carve,int32 * OutFirstInvalidBranchIndex)
```

AST · строки 43–66

```
48 Если (OutFirstInvalidBranchIndex != nullptr)
50   Записывает в *OutFirstInvalidBranchIndex значение INDEX_NONE
53 Если (Carve == 0.0f)
55   Завершает вызов без значения
58 Если (CarveBasis == ECarveBasis::FromBottom)
60   Вызывает CarveFromBottom(OutCollection, SourceCollection, Carve)
62 Иначе
64   Вызывает CarveFromTop(OutCollection, SourceCollection, Carve, CarveBasis, OutFirstInvalidBranchIndex)
```

<a id="sym-311009"></a>

## FPVCarve::UpdatePointScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 68 · function

```
void FPVCarve::UpdatePointScales(PV::Facades::FPointFacade & PointFacadeOut,const PV::Facades::FPointFacade & PointFacadeSource,const TArray<int> & BranchPoints,const float LastPointScale,const int32 LastPointIndex,const float CarveRatio,const int32 EndIndex,const float FirstPointTargetPScale,const bool InSkipFirstPoint)
```

AST · строки 68–90

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVCarve::UpdatePointScales)
74 Объявляет — const float OldMax = FirstPointTargetPScale;
75 Объявляет — const float NewMax = OldMax * CarveRatio;
76 Объявляет — const float Ratio = NewMax / OldMax;
77 Объявляет — const float OldMin = PointFacadeSource.GetPointScale(LastPointIndex);
78 Объявляет — const float NewMin = LastPointScale * Ratio;
80 Объявляет — const int32 StartingIndex = InSkipFirstPoint? 1: 0;
82 Цикл — for (int32 i = StartingIndex; i <= EndIndex; ++i)
84   Объявляет — const float UpdatedScale = FMath::GetMappedRangeValueClamped( FVector2f(OldMin, OldMax), FVector2f(NewMin, NewMax), PointFacadeSource.GetPointScale(BranchPoints[i]));
88   Записывает в PointFacadeOut.ModifyPointScales()[BranchPoints[i]] значение UpdatedScale
```

<a id="sym-311010"></a>

## FPVCarve::RecomputeAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 92 · function

```
void FPVCarve::RecomputeAttributes(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const TMap<int32,int32> & BranchesNewIDsToOldIDs)
```

AST · строки 92–143

```
95 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVCarve::RecomputeAttributes)
97 Объявляет — const PV::Facades::FBranchFacade BranchFacadeSource(SourceCollection);
98 Объявляет — const PV::Facades::FPointFacade PointFacadeSource(SourceCollection);
100 Объявляет — const PV::Facades::FBranchFacade BranchFacadeOut(OutCollection);
101 Объявляет — const PV::Facades::FPlantFacade PlantFacadeOut(OutCollection);
102 Объявляет — PV::Facades::FPointFacade PointFacadeOut(OutCollection);
104 Перебор — for (const int32& PlantNumber : PlantFacadeOut.GetPlantNumbers())
107   Перебор — for (const int32& BranchIndex : PlantFacadeOut.GetBranchIndices(PlantNumber))
109     Объявляет — const TArray<int32>& BranchPoints = BranchFacadeOut.GetPoints(BranchIndex);
110     Объявляет — const int32 NumBranchPointsCurrent = BranchPoints.Num();
111     Объявляет — const int32 OldBranchIndex = BranchesNewIDsToOldIDs.Contains(BranchIndex) ? BranchesNewIDsToOldIDs[BranchIndex] : BranchIndex;
114     Объявляет — const TArray<int32>& SourceBranchPoints = BranchFacadeSource.GetPoints(OldBranchIndex);
116     Цикл — for (int32 Idx = 0; Idx < NumBranchPointsCurrent; ++Idx)
118       Объявляет — const float RelativePointIndex = (static_cast<float>(Idx) / NumBranchPointsCurrent) * SourceBranchPoints.Num();
119       Объявляет — const int32 OldCurrentPointIndex = FMath::Clamp(FMath::CeilToInt(RelativePointIndex), 0, SourceBranchPoints.Num() - 1);
120       Объявляет — const int32 OldPreviousPointIndex = OldCurrentPointIndex == 0 ? 0 : OldCurrentPointIndex - 1;
123       Объявляет — float BlendValue = RelativePointIndex - FMath::FloorToInt(RelativePointIndex);
125       Объявляет — const TArray<float>& BudHormoneLevelsAtOldPreviousPointIndex = PointFacadeSource.GetBudHormoneLevels( SourceBranchPoints[OldPreviousPointIndex]);
127       Вызывает check(BudHormoneLevelsAtOldPreviousPointIndex.Num() >= 5)
128       Объявляет — float EthyleneLevelAtOldPreviousPointIndex = BudHormoneLevelsAtOldPreviousPointIndex[4];
130       Объявляет — const TArray<float>& BudHormoneLevelsAtOldCurrentPointIndex = PointFacadeSource.GetBudHormoneLevels( SourceBranchPoints[OldCurrentPointIndex]);
132       Вызывает check(BudHormoneLevelsAtOldCurrentPointIndex.Num() >= 5)
133       Объявляет — float EthyleneLevelAtOldCurrentPointIndex = BudHormoneLevelsAtOldCurrentPointIndex[4];
135       Объявляет — const float NewEthyleneLevel = FMath::Lerp(EthyleneLevelAtOldPreviousPointIndex, EthyleneLevelAtOldCurrentPointIndex, BlendValue);
136       Объявляет — TArray<float> CurrentBudHormoneLevels = PointFacadeOut.GetBudHormoneLevels(BranchPoints[Idx]);
137       Вызывает check(CurrentBudHormoneLevels.Num() >= 4)
138       Записывает в CurrentBudHormoneLevels[4] значение NewEthyleneLevel
139       Вызывает PointFacadeOut.SetBudHormoneLevels(BranchPoints[Idx], CurrentBudHormoneLevels)
```

<a id="sym-311011"></a>

## FPVCarve::CarveFromTop

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 145 · function

```
void FPVCarve::CarveFromTop(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const float Carve,const ECarveBasis CarveBasis,int32 * OutFirstInvalidBranchIndex)
```

AST · строки 145–346

```
148 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVCarve::CarveFromTop)
150 Объявляет — const float CarveDistance = 1.0f - Carve;
152 Объявляет — const PV::Facades::FBranchFacade BranchFacadeSource(SourceCollection);
153 Объявляет — const PV::Facades::FPointFacade PointFacadeSource(SourceCollection);
154 Объявляет — const PV::Facades::FPlantFacade PlantFacadeSource(SourceCollection);
156 Объявляет — PV::Facades::FBranchFacade BranchFacadeOut(OutCollection);
157 Объявляет — PV::Facades::FPointFacade PointFacadeOut(OutCollection);
158 Объявляет — PV::Facades::FFoliageFacade FoliageFacadeOut(OutCollection);
160 Если (PointFacadeSource.GetElementCount() == 0 || BranchFacadeSource.GetElementCount() == 0)
162   Завершает вызов без значения
165 Объявляет — const int32 NumOfBranchesInSource = BranchFacadeSource.GetElementCount();
166 Объявляет — TArray<bool> PointsToRemove;
167 Вызывает PointsToRemove.Init(false, PointFacadeSource.GetElementCount())
168 Объявляет — TArray<bool> BranchesToRemove;
169 Вызывает BranchesToRemove.Init(false, NumOfBranchesInSource)
172 Объявляет — TMap<int32, int32> BranchNumbersToBranchIDs;
173 Объявляет — TMap<int32, float> BranchNumbersToLengthFromRoots;
174 Вызывает ComputeMetadata(BranchNumbersToBranchIDs, BranchNumbersToLengthFromRoots, BranchFacadeSource, PointFacadeSource)
176 Объявляет — TArray<float> CarveValues;
177 Вызывает CarveValues.Reserve(PointFacadeSource.GetElementCount())
179 Цикл — for (int32 i = 0; i < PointFacadeSource.GetElementCount(); ++i)
181   Выбор ветви — switch (CarveBasis)
183     Ветка ECarveBasis::LengthFromRoot
184       Вызывает CarveValues.Add(PointFacadeSource.GetLengthFromRoot(i))
185       Выходит из ближайшего цикла или switch — break;
187     Ветка ECarveBasis::FromBottom
188       Вызывает CarveValues.Add(PointFacadeSource.GetLengthFromRoot(i))
189       Выходит из ближайшего цикла или switch — break;
191     Ветка ECarveBasis::ZPosition
192       Вызывает CarveValues.Add(PointFacadeSource.GetPosition(i).Z)
193       Выходит из ближайшего цикла или switch — break;
195     Ветка ECarveBasis::Radius
196       Вызывает CarveValues.Add(PointFacadeSource.GetPointScale(i))
197       Выходит из ближайшего цикла или switch — break;
201 Объявляет — const float MinCarveValue = *Algo::MinElement(CarveValues);
202 Объявляет — const float MaxCarveValue = *Algo::MaxElement(CarveValues);
204 Объявляет — FVector2f MappedRange(0.0f, 1.0f);
205 Если (CarveBasis == ECarveBasis::Radius)
207   Записывает в MappedRange значение FVector2f(1.0f, 0.0f)
210 Цикл — for (int32 i = 0; i < PointFacadeSource.GetElementCount(); ++i)
212   Записывает в CarveValues[i] значение FMath::GetMappedRangeValueClamped( FVector2f(MinCarveValue, MaxCarveValue), MappedRange, CarveValues[i])
218 Перебор — for (const int32& PlantNumber : PlantFacadeSource.GetPlantNumbers())
220   Перебор — for (const int32& BranchIndex : PlantFacadeSource.GetBranchIndices(PlantNumber))
223     Если (BranchesToRemove[BranchIndex])
225       Переходит к следующей итерации — continue;
228     Объявляет — const TArray<int32>& BranchPoints = BranchFacadeSource.GetPoints(BranchIndex);
229     Объявляет — const int32 NumOfPointsInCurrentBranch = BranchPoints.Num();
231     Если (NumOfPointsInCurrentBranch == 0)
233       Записывает в BranchesToRemove[BranchIndex] значение true
234       Переходит к следующей итерации — continue;
239     Объявляет — const int32 SourceBudNumber = BranchFacadeSource.GetBranchSourceBudNumber(BranchIndex);
241     Объявляет — const int32* RootPointIndexPtr = BranchPoints.FindByPredicate([&PointFacadeSource, &SourceBudNumber](const int32& PointIndex) { return PointFacadeSource.GetBudNumber(PointIndex) == SourceBudNumber; });
251     Объявляет — const bool bFoundSourceBudPoint = RootPointIndexPtr != nullptr;
252     Вызывает ensureMsgf(bFoundSourceBudPoint, TEXT("Crave: no point matches the branch source bud number; using the branch base point"))
254     Объявляет — const bool bSourceBudPointIsFirst = bFoundSourceBudPoint && (*RootPointIndexPtr == BranchPoints[0]);
255     Если (bFoundSourceBudPoint)
257       Вызывает ensureMsgf(bSourceBudPointIsFirst, TEXT("Crave: the branch source bud point is not the branch's first point; using the branch base point"))
260     Если (!bSourceBudPointIsFirst && OutFirstInvalidBranchIndex != nullptr && *OutFirstInvalidBranchIndex == INDEX_NONE)
262       Записывает в *OutFirstInvalidBranchIndex значение BranchIndex
266     Объявляет — const float FirstPointTargetPScale = PointFacadeSource.GetPointScale(BranchPoints[0]);
267     Объявляет — const bool IsTrunk = PlantFacadeSource.IsTrunkIndex(BranchIndex);
269     Объявляет — int EndIndex = 1;
270     Цикл с условием — while (EndIndex < NumOfPointsInCurrentBranch && (CarveValues[BranchPoints[EndIndex]] < CarveDistance + 0.0001f))
272       Операция — EndIndex++
274     Операция — EndIndex--
276     Если (EndIndex == NumOfPointsInCurrentBranch - 1)
278       Объявляет — const int32 LastPointIndex = BranchPoints[EndIndex];
279       Объявляет — const float LastPointScale = PointFacadeSource.GetPointScale(LastPointIndex);
280       Вызывает UpdatePointScales(PointFacadeOut, PointFacadeSource, BranchPoints, LastPointScale, LastPointIndex, 1.0f, EndIndex, FirstPointTargetPScale, !IsTrunk)
282       Переходит к следующей итерации — continue;
286     Перебор — for (const int32& BranchNumber : BranchFacadeSource.GetImmediateChildren(BranchIndex))
288       Если (BranchNumbersToLengthFromRoots.Contains(BranchNumber) && BranchNumbersToLengthFromRoots[BranchNumber] > PointFacadeSource. GetLengthFromRoot(BranchPoints[EndIndex]))
291         Объявляет — const int32 Index = BranchNumbersToBranchIDs[BranchNumber];
292         Объявляет — const TArray<int32>& ChildBranchPoints = BranchFacadeSource.GetPoints(Index);
293         Объявляет — const bool bSkipFirstPoint = ChildBranchPoints.Num() > 0 && BranchPoints.IsValidIndex(EndIndex + 1) && ChildBranchPoints[0] == BranchPoints[EndIndex + 1];
297         Вызывает MarkSubtreeForRemoval(Index, BranchFacadeSource, BranchNumbersToBranchIDs, BranchesToRemove, PointsToRemove, bSkipFirstPoint)
302     Операция — ++EndIndex
303     Цикл — for (int32 j = EndIndex + 1; j < NumOfPointsInCurrentBranch; ++j)
305       Записывает в PointsToRemove[BranchPoints[j]] значение true
308     Объявляет — TArray<int32> UpdatedBranchPoints = TArray(&BranchPoints[0], EndIndex + 1);
309     Вызывает BranchFacadeOut.SetPoints(BranchIndex, UpdatedBranchPoints)
312     Объявляет — const int32 LastPointIndex = BranchPoints[EndIndex];
313     Объявляет — const int32 PreviousPointIndex = BranchPoints[EndIndex - 1];
314     Объявляет — const FVector3f& LastPointPosition = PointFacadeSource.GetPosition(LastPointIndex);
315     Объявляет — const FVector3f& PreviousPointPosition = PointFacadeSource.GetPosition(PreviousPointIndex);
316     Объявляет — const float LastPointCarveValue = CarveValues[LastPointIndex];
317     Объявляет — const float PreviousPointCarveValue = CarveValues[PreviousPointIndex];
318     Объявляет — const float BlendValue = FMath::Clamp( FMath::GetMappedRangeValueClamped( FVector2f(PreviousPointCarveValue, LastPointCarveValue), FVector2f(0.0f, 1.0f), CarveDistance), 0.1f, 1.0f);
325     Объявляет — const FVector3f Position = FMath::Lerp(PreviousPointPosition, LastPointPosition, BlendValue);
326     Объявляет — const float LengthFromRoot = FMath::Lerp(PointFacadeSource.GetLengthFromRoot(PreviousPointIndex), PointFacadeSource.GetLengthFromRoot(LastPointIndex), BlendValue);
329     Объявляет — const float PointScale = FMath::Lerp(PointFacadeSource.GetPointScale(PreviousPointIndex), PointFacadeSource.GetPointScale(LastPointIndex), BlendValue);
332     Записывает в PointFacadeOut.ModifyPositions()[LastPointIndex] значение Position
333     Записывает в PointFacadeOut.ModifyLengthFromRoots()[LastPointIndex] значение LengthFromRoot
334     Записывает в PointFacadeOut.ModifyLengthFromSeeds()[LastPointIndex] значение LengthFromRoot
335     Записывает в PointFacadeOut.ModifyPointScales()[LastPointIndex] значение PointScale
336     Записывает в PointsToRemove[LastPointIndex] значение false
339     Объявляет — const float CarveRatio = (EndIndex + BlendValue) / NumOfPointsInCurrentBranch;
340     Вызывает UpdatePointScales(PointFacadeOut, PointFacadeSource, BranchPoints, PointScale, LastPointIndex, CarveRatio, EndIndex, FirstPointTargetPScale, !IsTrunk)
344 Объявляет — TArray<bool> FoliageInstancesToRemove;
345 Вызывает RemoveEntriesAndRecomputeAttributes(OutCollection, SourceCollection, PointsToRemove, BranchesToRemove, FoliageInstancesToRemove)
```

<a id="sym-311012"></a>

## FPVCarve::CarveFromTop::__anon3d0dce600202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 242 · function

```
FPVCarve::CarveFromTop::__anon3d0dce600202(const int32& PointIndex)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [&PointFacadeSource, &SourceBudNumber]
243 Возвращает PointFacadeSource.GetBudNumber(PointIndex) == SourceBudNumber
```

<a id="sym-311013"></a>

## FPVCarve::CarveFromBottom

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 348 · function

```
void FPVCarve::CarveFromBottom(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const float Carve)
```

AST · строки 348–486

```
350 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVCarve::CarveFromBottom)
352 Объявляет — const PV::Facades::FBranchFacade BranchFacadeSource(SourceCollection);
353 Объявляет — const PV::Facades::FPointFacade PointFacadeSource(SourceCollection);
354 Объявляет — const PV::Facades::FFoliageFacade FoliageFacadeSource(SourceCollection);
355 Объявляет — const PV::Facades::FPlantFacade PlantFacadeSource(SourceCollection);
357 Объявляет — PV::Facades::FBranchFacade BranchFacadeOut(OutCollection);
358 Объявляет — PV::Facades::FPointFacade PointFacadeOut(OutCollection);
360 Если (PointFacadeSource.GetElementCount() == 0 || BranchFacadeSource.GetElementCount() == 0)
362   Завершает вызов без значения
365 Объявляет — TArray<bool> PointsToRemove;
366 Вызывает PointsToRemove.Init(false, PointFacadeSource.GetElementCount())
367 Объявляет — TArray<bool> BranchesToRemove;
368 Вызывает BranchesToRemove.Init(false, BranchFacadeSource.GetElementCount())
370 Объявляет — TMap<int32, int32> BranchNumbersToBranchIDs;
371 Объявляет — TMap<int32, float> BranchNumbersToLengthFromRoots;
372 Вызывает ComputeMetadata(BranchNumbersToBranchIDs, BranchNumbersToLengthFromRoots, BranchFacadeSource, PointFacadeSource)
376 Перебор — for (const TMap<int32, int32> PlantNumbersToTrunkIDs = PlantFacadeSource.GetPlantNumbersToTrunkIndicesMap(); const TPair<int32, int32> Pair : PlantNumbersToTrunkIDs)
379   Объявляет — const int32 PlantNumber = Pair.Key;
380   Объявляет — const int32 TrunkIndex = Pair.Value;
381   Объявляет — const TArray<int32>& TrunkPoints = BranchFacadeSource.GetPoints(TrunkIndex);
382   Объявляет — const int32 NumOfPointsInTrunk = TrunkPoints.Num();
384   Если (NumOfPointsInTrunk < 2)
386     Записывает в BranchesToRemove[TrunkIndex] значение true
387     Переходит к следующей итерации — continue;
390   Объявляет — const float LengthFromRootOfFirstPoint = PointFacadeSource.GetLengthFromRoot(TrunkPoints[0]);
391   Объявляет — const float LengthFromRootOfLastPoint = PointFacadeSource.GetLengthFromRoot(TrunkPoints[NumOfPointsInTrunk - 1]);
392   Объявляет — const float CarveLengthFromRoot = FMath::GetMappedRangeValueClamped(FVector2f(0.0f, 1.0f), FVector2f(LengthFromRootOfFirstPoint, LengthFromRootOfLastPoint), Carve);
395   Объявляет — int EndIndex = 0;
396   Цикл с условием — while (EndIndex < NumOfPointsInTrunk && PointFacadeSource.GetLengthFromRoot(TrunkPoints[EndIndex]) < CarveLengthFromRoot)
398     Операция — EndIndex++
400   Операция — EndIndex--
403   Перебор — for (const int32& BranchNumber : BranchFacadeSource.GetImmediateChildren(TrunkIndex))
405     Если (BranchNumbersToLengthFromRoots.Contains(BranchNumber) && BranchNumbersToLengthFromRoots[BranchNumber] < CarveLengthFromRoot)
407       Объявляет — const int32 Index = BranchNumbersToBranchIDs[BranchNumber];
411       Объявляет — const TArray<int32>& ChildBranchPoints = BranchFacadeSource.GetPoints(Index);
413       Объявляет — const bool bSkipFirstPoint = ChildBranchPoints.Num() > 0 && ChildBranchPoints[0] == TrunkPoints[EndIndex];
415       Вызывает MarkSubtreeForRemoval(Index, BranchFacadeSource, BranchNumbersToBranchIDs, BranchesToRemove, PointsToRemove, bSkipFirstPoint)
420   Цикл — for (int32 j = 0; j < EndIndex; ++j)
422     Записывает в PointsToRemove[TrunkPoints[j]] значение true
425   Объявляет — TArray<int32> UpdatedTrunkPoints = TArray(&TrunkPoints[EndIndex], NumOfPointsInTrunk - EndIndex);
426   Вызывает BranchFacadeOut.SetPoints(TrunkIndex, UpdatedTrunkPoints)
429   Вызывает BranchFacadeOut.SetBranchSourceBudNumber(TrunkIndex, PointFacadeSource.GetBudNumber(UpdatedTrunkPoints[0]))
432   Объявляет — const int32 CurrentPointIndex = TrunkPoints[EndIndex];
433   Объявляет — const int32 NextPointIndex = TrunkPoints[EndIndex + 1];
434   Объявляет — const FVector3f& PositionOfCurrentPoint = PointFacadeSource.GetPosition(CurrentPointIndex);
435   Объявляет — const FVector3f& PositionOfNextPoint = PointFacadeSource.GetPosition(NextPointIndex);
436   Объявляет — const float LengthFromRootOfCurrentPoint = PointFacadeSource.GetLengthFromRoot(CurrentPointIndex);
437   Объявляет — const float LengthFromRootOfNextPoint = PointFacadeSource.GetLengthFromRoot(NextPointIndex);
439   Объявляет — const float BlendValue = FMath::Clamp( FMath::GetMappedRangeValueClamped( FVector2f(LengthFromRootOfCurrentPoint, LengthFromRootOfNextPoint), FVector2f(0.0f, 1.0f), CarveLengthFromRoot), 0.1f, 1.0f);
446   Объявляет — const FVector3f Position = FMath::Lerp(PositionOfCurrentPoint, PositionOfNextPoint, BlendValue);
447   Объявляет — const float PointScale = FMath::Lerp(PointFacadeSource.GetPointScale(CurrentPointIndex), PointFacadeSource.GetPointScale(NextPointIndex), BlendValue);
450   Записывает в PointFacadeOut.ModifyPositions()[CurrentPointIndex] значение Position
451   Записывает в PointFacadeOut.ModifyLengthFromRoots()[CurrentPointIndex] значение CarveLengthFromRoot
452   Записывает в PointFacadeOut.ModifyLengthFromSeeds()[CurrentPointIndex] значение CarveLengthFromRoot
453   Записывает в PointFacadeOut.ModifyPointScales()[CurrentPointIndex] значение PointScale
456   Объявляет — const FVector3f Delta(0.0f, 0.0f, Position.Z);
458   Объявляет — TSet<int32> VisitedPoints;
460   Перебор — for (const int32& BranchIndex : PlantFacadeSource.GetBranchIndices(PlantNumber))
462     Если (BranchesToRemove[BranchIndex])
464       Переходит к следующей итерации — continue;
467     Перебор — for (const int32& PointIndex : BranchFacadeOut.GetPoints(BranchIndex))
469       Если (VisitedPoints.Contains(PointIndex))
470         Переходит к следующей итерации — continue;
472       Записывает в PointFacadeOut.ModifyPositions()[PointIndex] значение PointFacadeOut.GetPosition(PointIndex) - Delta
474       Записывает в PointFacadeOut.ModifyLengthFromRoots()[PointIndex] значение FMath::Max(PointFacadeOut.GetLengthFromRoot(PointIndex) - CarveLengthFromRoot, 0.0f)
476       Записывает в PointFacadeOut.ModifyLengthFromSeeds()[PointIndex] значение FMath::Max(PointFacadeOut.GetLengthFromSeed(PointIndex) - CarveLengthFromRoot, 0.0f)
479       Вызывает VisitedPoints.Add(PointIndex)
484 Объявляет — TArray<bool> FoliageInstancesToRemove;
485 Вызывает RemoveEntriesAndRecomputeAttributes(OutCollection, SourceCollection, PointsToRemove, BranchesToRemove, FoliageInstancesToRemove)
```

<a id="sym-311014"></a>

## FPVCarve::ComputeMetadata

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 488 · function

```
void FPVCarve::ComputeMetadata(TMap<int32,int32> & OutBranchNumbersToBranchIDs,TMap<int32,float> & OutBranchNumbersToLengthFromRoots,const PV::Facades::FBranchFacade & BranchFacadeSource,const PV::Facades::FPointFacade & PointFacadeSource)
```

AST · строки 488–518

```
492 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVCarve::ComputeMetadata)
494 Объявляет — const int32 NumOfBranchesInSource = BranchFacadeSource.GetElementCount();
495 Вызывает OutBranchNumbersToBranchIDs.Reserve(NumOfBranchesInSource)
496 Вызывает OutBranchNumbersToLengthFromRoots.Reserve(NumOfBranchesInSource)
498 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumOfBranchesInSource; ++BranchIndex)
500   Объявляет — const int32 BranchNumber = BranchFacadeSource.GetBranchNumber(BranchIndex);
501   Вызывает OutBranchNumbersToBranchIDs.Add(BranchNumber, BranchIndex)
503   Объявляет — const TArray<int32>& BranchPoints = BranchFacadeSource.GetPoints(BranchIndex);
507   Если (BranchPoints.Num() > 0)
509     Объявляет — const int32 FirstPointIndex = BranchFacadeSource.GetPoints(BranchIndex)[0];
510     Объявляет — const float BranchLengthFromRoot = PointFacadeSource.GetLengthFromRoot(FirstPointIndex);
511     Вызывает OutBranchNumbersToLengthFromRoots.Add(BranchNumber, BranchLengthFromRoot)
513   Иначе
515     Вызывает OutBranchNumbersToLengthFromRoots.Add(BranchNumber, 0.0f)
```

<a id="sym-311015"></a>

## FPVCarve::RemoveEntriesAndRecomputeAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.cpp, строка 520 · function

```
void FPVCarve::RemoveEntriesAndRecomputeAttributes(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,TArray<bool> & PointsToRemove,TArray<bool> & BranchesToRemove,TArray<bool> & FoliageInstancesToRemove)
```

AST · строки 520–537

```
524 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVCarve::RemoveEntriesAndRecomputeAttributes)
526 Объявляет — PV::Facades::FRemoveEntriesResult RemoveEntriesResult = PV::Facades::FTreeFacade::RemoveEntriesAndReIndexAttributes( OutCollection, PointsToRemove, BranchesToRemove, FoliageInstancesToRemove);
529 Объявляет — TMap<int32, int32> BranchesNewIDsToOldIDs;
530 Вызывает BranchesNewIDsToOldIDs.Reserve(RemoveEntriesResult.BranchesOldIDsToNewIDs.Num())
531 Перебор — for (const TPair<int32, int32>& Pair : RemoveEntriesResult.BranchesOldIDsToNewIDs)
533   Вызывает BranchesNewIDsToOldIDs.Add(Pair.Value, Pair.Key)
536 Вызывает RecomputeAttributes(OutCollection, SourceCollection, BranchesNewIDsToOldIDs)
```

<a id="sym-311016"></a>

## FPVCarve::ApplyCarve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.h, строка 40 · prototype

```
void FPVCarve::ApplyCarve(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const ECarveBasis CarveBasis,const float Carve,int32 * OutFirstInvalidBranchIndex=nullptr)
```

[Разбор связанной реализации](symbols-0312.md#sym-311008)

Комментарий исходника

```
OutFirstInvalidBranchIndex, when provided, receives the first branch (if any) whose
branchSourceBudNumber either matched none of its own points, or matched a point that is not
the branch's first, so callers can log diagnostics on that rare path without this hot path
paying for a scan otherwise. Left as INDEX_NONE when all branches are valid.
```

<a id="sym-311017"></a>

## FPVCarve::UpdatePointScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.h, строка 43 · prototype

```
void FPVCarve::UpdatePointScales(PV::Facades::FPointFacade & PointFacadeOut,const PV::Facades::FPointFacade & PointFacadeSource,const TArray<int> & BranchPoints,const float LastPointScale,const int32 LastPointIndex,const float CarveRatio,const int32 EndIndex,const float FirstPointTargetPScale,const bool InSkipFirstPoint)
```

[Разбор связанной реализации](symbols-0312.md#sym-311009)

<a id="sym-311018"></a>

## FPVCarve::RecomputeAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.h, строка 47 · prototype

```
void FPVCarve::RecomputeAttributes(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const TMap<int32,int32> & BranchesNewIDsToOldIDs)
```

[Разбор связанной реализации](symbols-0312.md#sym-311010)

<a id="sym-311019"></a>

## FPVCarve::CarveFromTop

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.h, строка 50 · prototype

```
void FPVCarve::CarveFromTop(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const float Carve,const ECarveBasis CarveBasis,int32 * OutFirstInvalidBranchIndex=nullptr)
```

[Разбор связанной реализации](symbols-0312.md#sym-311011)

<a id="sym-311020"></a>

## FPVCarve::CarveFromBottom

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.h, строка 53 · prototype

```
void FPVCarve::CarveFromBottom(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,const float Carve)
```

[Разбор связанной реализации](symbols-0312.md#sym-311013)

<a id="sym-311021"></a>

## FPVCarve::ComputeMetadata

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.h, строка 55 · prototype

```
void FPVCarve::ComputeMetadata(TMap<int32,int32> & OutBranchNumbersToBranchIDs,TMap<int32,float> & OutBranchNumbersToLengthFromRoots,const PV::Facades::FBranchFacade & BranchFacadeSource,const PV::Facades::FPointFacade & PointFacadeSource)
```

[Разбор связанной реализации](symbols-0312.md#sym-311014)

<a id="sym-311022"></a>

## FPVCarve::RemoveEntriesAndRecomputeAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVCarve.h, строка 58 · prototype

```
void FPVCarve::RemoveEntriesAndRecomputeAttributes(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceCollection,TArray<bool> & PointsToRemove,TArray<bool> & BranchesToRemove,TArray<bool> & FoliageInstancesToRemove)
```

[Разбор связанной реализации](symbols-0312.md#sym-311015)

<a id="sym-311023"></a>

## PVFoliage::RecomputeBranchFoliageIds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 24 · function

```
void PVFoliage::RecomputeBranchFoliageIds(PV::Facades::FFoliageFacade & FoliageFacade)
```

AST · строки 24–40

```
27 Объявляет — TMap<int32, TArray<int32>> BranchIndexToFoliageIDs;
28 Цикл — for (int32 i = 0; i < FoliageFacade.NumFoliageEntries(); ++i)
30   Объявляет — const int32 BranchIndex = FoliageFacade.GetFoliageEntry(i).BranchId;
31   Объявляет — TArray<int32>& IDs = BranchIndexToFoliageIDs.FindOrAdd(BranchIndex);
32   Вызывает IDs.Add(i)
34 Перебор — for (const TPair<int32, TArray<int32>>& Pair : BranchIndexToFoliageIDs)
36   Объявляет — int32 BranchId = Pair.Key;
37   Объявляет — const TArray<int32>& FoliageIDs = Pair.Value;
38   Вызывает FoliageFacade.SetFoliageIdsArray(BranchId, FoliageIDs)
```

<a id="sym-311024"></a>

## PVFoliage::FilterOverlappingPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 42 · function

```
TArray<PV::DistributionHelper::FAttachmentPoint> PVFoliage::FilterOverlappingPoints(PV::FFoliagePivotPointAttributeConstView PivotPointsAttribute,const TArray<PV::DistributionHelper::FAttachmentPoint> & AttachmentPoints,float ChainMaskDistance)
```

AST · строки 42–102

```
48 Объявляет — const int32 NumExistingPoints = PivotPointsAttribute.Num();
49 Если (NumExistingPoints == 0 || ChainMaskDistance <= 0)
51   Возвращает AttachmentPoints
54 Операция — using FSpatialIndex = TStaticSpatialIndexRTree< int32, FStaticSpatialIndex::TNodeSorterNoSort<FStaticSpatialIndex::FSpatialIndexProfile3D>, FStaticSpatialIndex::FSpatialIndexProfile3D >;
60 Объявляет — const float MaskRadius = ChainMaskDistance * 0.5f;
62 Объявляет — TArray<TPair<FBox, int32>> IndexElements;
63 Вызывает IndexElements.Reserve(NumExistingPoints)
64 Цикл — for (int32 i = 0; i < NumExistingPoints; ++i)
66   Объявляет — const FVector Center(PivotPointsAttribute[i]);
67   Вызывает IndexElements.Emplace(FBox(Center - MaskRadius, Center + MaskRadius), i)
70 Объявляет — FSpatialIndex SpatialIndex;
71 Вызывает SpatialIndex.Init(MoveTemp(IndexElements))
73 Объявляет — TArray<PV::DistributionHelper::FAttachmentPoint> FilteredAttachmentPoints;
74 Вызывает FilteredAttachmentPoints.Reserve(AttachmentPoints.Num())
76 Перебор — for (const auto& AP : AttachmentPoints)
78   Объявляет — bool bOverlaps = false;
83   Вызывает SpatialIndex.ForEachIntersectingElement( FStaticSpatialIndex::FSphere(FVector(AP.Position), MaskRadius), [&](int32 PointIndex) -> bool { if (FVector3f::DistSquared(AP.Position, PivotPointsAttribute[PointIndex]) < FMath::Square(ChainMaskDistance)) { bOverlaps = true; return false; // stops iteration early } return true; })
95   Если (!bOverlaps)
97     Вызывает FilteredAttachmentPoints.Add(AP)
101 Возвращает FilteredAttachmentPoints
```

<a id="sym-311025"></a>

## PVFoliage::FilterOverlappingPoints::__anon172f70e60102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 86 · function

```
bool PVFoliage::FilterOverlappingPoints::__anon172f70e60102(int32 PointIndex)
```

Лямбда AST · строки 86–93

```
85 Захват лямбды — [&]
87 Если (FVector3f::DistSquared(AP.Position, PivotPointsAttribute[PointIndex]) < FMath::Square(ChainMaskDistance))
89   Записывает в bOverlaps значение true
90   Возвращает false
92 Возвращает true
```

<a id="sym-311026"></a>

## PVFoliage::DistributeFoliageEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 104 · function

```
void PVFoliage::DistributeFoliageEntries(FManagedArrayCollection & OutCollection,const TArray<FPVFoliageInfo> & FoliageInfos,const TArray<PV::DistributionHelper::FAttachmentPoint> & AttachmentPoints,const FPVDistributionConditionParams & DistributionConditions,FRandomStream & RandomStream,float ChainMaskDistance)
```

AST · строки 104–176

```
112 Объявляет — PV::Facades::FFoliageFacade FoliageFacadeOutput(OutCollection);
114 Объявляет — const int32 FoliageInfosIndexOffset = FoliageFacadeOutput.AppendFoliageInfos(FoliageInfos);
115 Объявляет — auto IsValidCandidate = [&](int32 CandidateIndex) { return FoliageInfos.IsValidIndex(CandidateIndex); };
120 Объявляет — auto GetCandidateValue = [&](int32 CandidateIndex, EPVDistributionCondition Condition) -> float { return ConditionPicker::GetAttributeValue(FoliageInfos[CandidateIndex].Attributes, Condition); };
125 Объявляет — PV::FFoliagePivotPointAttributeAccessor PivotPointsAttribute(OutCollection);
127 Объявляет — const TArray<PV::DistributionHelper::FAttachmentPoint> FilteredAttachmentPoints = PVFoliage::FilterOverlappingPoints( PivotPointsAttribute.GetConstView(), AttachmentPoints, ChainMaskDistance );
133 Перебор — for (const auto& AttachmentPoint : FilteredAttachmentPoints)
135   Если (FMath::Abs(AttachmentPoint.Scale) <= UE_KINDA_SMALL_NUMBER)
137     Переходит к следующей итерации — continue;
140   Объявляет — const int32 PickedFoliageIndex = ConditionPicker::PickCandidateIndex( FoliageInfos.Num(), DistributionConditions, AttachmentPoint.ConditionSample, RandomStream, GetCandidateValue, IsValidCandidate);
148   Если (PickedFoliageIndex == INDEX_NONE)
150     Переходит к следующей итерации — continue;
153   Если (!FoliageInfos[PickedFoliageIndex].bUseAsMask && PV::Utilities::DoesAssetExist(FoliageInfos[PickedFoliageIndex].Mesh.ToSoftObjectPath()))
155     Объявляет — const int32 NewIndex = PivotPointsAttribute.AddElements(1);
156     Вызывает FoliageFacadeOutput.SetFoliageEntry(NewIndex, { .NameId = PickedFoliageIndex + FoliageInfosIndexOffset, .BranchId = AttachmentPoint.BranchIndex, .PivotPoint = AttachmentPoint.Position, .UpVector = AttachmentPoint.UpDirection, .NormalVector = AttachmentPoint.NormalDirection, .Scale = AttachmentPoint.Scale, .LengthFromRoot = AttachmentPoint.LengthFromRoot, .ConditionUpAlignment = AttachmentPoint.ConditionSample.UpAlignment, .ConditionTip = AttachmentPoint.ConditionSample.Tip, .ConditionLight = AttachmentPoint.ConditionSample.Light, .ConditionScale = AttachmentPoint.ConditionSample.Scale, .ConditionHealth = AttachmentPoint.ConditionSample.Health, .ConditionHeight = AttachmentPoint.ConditionSample.Height, .ConditionGeneration = AttachmentPoint.ConditionSample.Generation })
175 Вызывает RecomputeBranchFoliageIds(FoliageFacadeOutput)
```

<a id="sym-311027"></a>

## PVFoliage::DistributeFoliageEntries::__anon172f70e60202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 116 · function

```
PVFoliage::DistributeFoliageEntries::__anon172f70e60202(int32 CandidateIndex)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [&]
117 Возвращает FoliageInfos.IsValidIndex(CandidateIndex)
```

<a id="sym-311028"></a>

## PVFoliage::DistributeFoliageEntries::__anon172f70e60302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 121 · function

```
float PVFoliage::DistributeFoliageEntries::__anon172f70e60302(int32 CandidateIndex, EPVDistributionCondition Condition)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&]
122 Возвращает ConditionPicker::GetAttributeValue(FoliageInfos[CandidateIndex].Attributes, Condition)
```

<a id="sym-311029"></a>

## PVFoliage::BuildNormalizedPointCaches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 178 · function

```
FNormalizedPointCaches PVFoliage::BuildNormalizedPointCaches(FManagedArrayCollection & OutCollection,const FPVDistributionConditionParams & DistributionConditions,TArray<float> PScalesOverride={})
```

AST · строки 178–194

```
183 Объявляет — FNormalizedPointCaches NormalizedPointCaches;
184 Объявляет — FNormalizationInputs Inputs;
185 Записывает в Inputs.bComputePScales значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Scale)
186 Записывает в Inputs.bComputeLight значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Light)
187 Записывает в Inputs.bComputeHealth значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Health)
188 Записывает в Inputs.bComputeHeight значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Height)
189 Записывает в Inputs.bComputeGeneration значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Generation)
190 Записывает в Inputs.PScalesOverride значение MoveTemp(PScalesOverride)
192 Вызывает BuildNormalizedPointCaches(OutCollection, Inputs, NormalizedPointCaches)
193 Возвращает NormalizedPointCaches
```

<a id="sym-311030"></a>

## FPVFoliage::DistributeFoliageWithHormoneBasedSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 197 · function

```
void FPVFoliage::DistributeFoliageWithHormoneBasedSettings(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & FoliageCollection,const FHormoneSettings::FDistributionSettings & DistributionSettings,const FHormoneSettings::FScaleSettings & ScaleSettings,const FHormoneSettings::FAxilSettings & AxilSettings,const FHormoneSettings::FPhyllotaxySettings & PhyllotaxySettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,float ChainMaskDistance,float TrunkOffset)
```

AST · строки 197–264

```
211 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVFoliage::DistributeFoliageWithHormoneBasedSettings)
213 Если (!(DistributionSettings.InstanceSpacingRamp && ScaleSettings.ScaleRamp && AxilSettings.AxilAngleRamp))
215   Завершает вызов без значения
218 Объявляет — PV::Facades::FFoliageFacade FoliagePaletteFacade(FoliageCollection);
219 Если (const int32 NumFoliageMeshes = FoliagePaletteFacade.NumFoliageInfo(); NumFoliageMeshes == 0)
221   Вызывает UE_LOGF(LogProceduralVegetation, Warning, "There are no foliage meshes available in input for distribution")
222   Завершает вызов без значения
225 Объявляет — TArray<float> PScalesOverride;
226 Если (DistributionConditions.IsActiveCondition(EPVDistributionCondition::Scale))
228   Объявляет — auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(OutCollection);
229   Объявляет — auto BudHormoneLevels = PV::FBudHormoneLevelsAttribute::GetAttribute(OutCollection);
230   Записывает в PScalesOverride значение PV::HormoneDistributionHelper::RemapPScalesToEthyleneThreshold( PointScaleAttribute, BudHormoneLevels, DistributionSettings.EthyleneThreshold)
236 Объявляет — const FNormalizedPointCaches NormalizedPointCaches = PVFoliage::BuildNormalizedPointCaches( OutCollection, DistributionConditions, MoveTemp(PScalesOverride));
239 Объявляет — FRandomStream RandomStream;
240 Вызывает RandomStream.Initialize(RandomSeed)
242 Объявляет — TArray<PV::DistributionHelper::FAttachmentPoint> AttachmentPoints;
243 Вызывает ComputeHormoneBasedAttachmentPoints( OutCollection, NormalizedPointCaches, DistributionSettings, ScaleSettings, AxilSettings, PhyllotaxySettings, VectorSettings, RandomStream, TrunkOffset, AttachmentPoints )
256 Вызывает PVFoliage::DistributeFoliageEntries( OutCollection, FoliagePaletteFacade.GetFoliageInfos(), AttachmentPoints, DistributionConditions, RandomStream, ChainMaskDistance )
```

<a id="sym-311031"></a>

## FPVFoliage::DistributeFoliageWithParametricSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.cpp, строка 266 · function

```
void FPVFoliage::DistributeFoliageWithParametricSettings(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & FoliageCollection,const FParametricSettings::FSpacingSettings & SpacingSettings,const FParametricSettings::FPhyllotaxySettings & PhyllotaxySettings,const FParametricSettings::FAngleSettings & AngleSettings,const FParametricSettings::FScaleSettings & ScaleSettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,float ChainMaskDistance,float TrunkOffset)
```

AST · строки 266–336

```
280 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVFoliage::DistributeFoliageWithParametricSettings)
282 Если (!(SpacingSettings.SpacingRamp && AngleSettings.AxilAngleRamp && ScaleSettings.ScaleRamp))
284   Завершает вызов без значения
287 Объявляет — PV::Facades::FFoliageFacade FoliagePaletteFacade(FoliageCollection);
288 Если (const int32 NumFoliageMeshes = FoliagePaletteFacade.NumFoliageInfo(); NumFoliageMeshes == 0)
290   Вызывает UE_LOGF(LogProceduralVegetation, Warning, "There are no foliage meshes available in input for distribution")
291   Завершает вызов без значения
294 Объявляет — TArray<float> PScalesOverride;
295 Если (DistributionConditions.IsActiveCondition(EPVDistributionCondition::Scale))
297   Объявляет — auto BranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(OutCollection);
298   Объявляет — auto PointLengthFromRootAttribute = PV::FPointLengthFromRootAttribute::GetAttribute(OutCollection);
299   Объявляет — auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(OutCollection);
300   Записывает в PScalesOverride значение PV::ParametricDistributionHelper::RemapPScalesToGradientRange( BranchPointsAttribute, PointLengthFromRootAttribute, PointScaleAttribute, SpacingSettings.RelativeStart, SpacingSettings.RelativeEnd)
308 Объявляет — const FNormalizedPointCaches NormalizedPointCaches = PVFoliage::BuildNormalizedPointCaches( OutCollection, DistributionConditions, MoveTemp(PScalesOverride));
311 Объявляет — FRandomStream RandomStream;
312 Вызывает RandomStream.Initialize(RandomSeed)
314 Объявляет — TArray<PV::DistributionHelper::FAttachmentPoint> AttachmentPoints;
315 Вызывает ComputeAttachmentPoints( OutCollection, NormalizedPointCaches, SpacingSettings, PhyllotaxySettings, AngleSettings, ScaleSettings, VectorSettings, RandomSeed, TrunkOffset, AttachmentPoints )
328 Вызывает PVFoliage::DistributeFoliageEntries( OutCollection, FoliagePaletteFacade.GetFoliageInfos(), AttachmentPoints, DistributionConditions, RandomStream, ChainMaskDistance )
```

<a id="sym-311032"></a>

## FPVFoliage::DistributeFoliageWithHormoneBasedSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.h, строка 17 · prototype

```
void FPVFoliage::DistributeFoliageWithHormoneBasedSettings(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & FoliageCollection,const FHormoneSettings::FDistributionSettings & DistributionSettings,const FHormoneSettings::FScaleSettings & ScaleSettings,const FHormoneSettings::FAxilSettings & AxilSettings,const FHormoneSettings::FPhyllotaxySettings & PhyllotaxySettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,float ChainMaskDistance,float TrunkOffset)
```

[Разбор связанной реализации](symbols-0312.md#sym-311030)

<a id="sym-311033"></a>

## FPVFoliage::DistributeFoliageWithParametricSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVFoliage.h, строка 31 · prototype

```
void FPVFoliage::DistributeFoliageWithParametricSettings(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & FoliageCollection,const FParametricSettings::FSpacingSettings & SpacingSettings,const FParametricSettings::FPhyllotaxySettings & PhyllotaxySettings,const FParametricSettings::FAngleSettings & AngleSettings,const FParametricSettings::FScaleSettings & ScaleSettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,float ChainMaskDistance,float TrunkOffset)
```

[Разбор связанной реализации](symbols-0312.md#sym-311031)

<a id="sym-311034"></a>

## PVGrafter::BuildNormalizedPointCaches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 31 · function

```
FNormalizedPointCaches PVGrafter::BuildNormalizedPointCaches(FManagedArrayCollection & OutCollection,const FPVDistributionConditionParams & DistributionConditions,TArray<float> PScalesOverride={} )
```

AST · строки 31–50

```
37 Объявляет — FNormalizedPointCaches NormalizedPointCaches;
38 Объявляет — FNormalizationInputs Inputs;
39 Записывает в Inputs.bComputePScales значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Scale)
40 Записывает в Inputs.bComputeLight значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Light)
41 Записывает в Inputs.bComputeHealth значение DistributionConditions.IsActiveCondition(EPVDistributionCondition::Health)
42 Записывает в Inputs.PScalesOverride значение MoveTemp(PScalesOverride)
44 Вызывает BuildNormalizedPointCaches( OutCollection, Inputs, NormalizedPointCaches)
49 Возвращает NormalizedPointCaches
```

<a id="sym-311035"></a>

## PVGrafter::RecomputeLightDetection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 52 · function

```
void PVGrafter::RecomputeLightDetection(FManagedArrayCollection & OutCollection)
```

AST · строки 52–101

```
54 Объявляет — auto PointHullGradientAttribute = PV::FPointHullGradientAttribute::AddAttribute(OutCollection);
55 Объявляет — auto PointGroundGradientAttribute = PV::FPointGroundGradientAttribute::AddAttribute(OutCollection);
56 Объявляет — auto BudLightDetectedAttribute = PV::FBudLightDetectedAttribute::FindAttribute(OutCollection);
57 Объявляет — auto BudStatusAttribute = PV::FBudStatusAttribute::FindAttribute(OutCollection);
58 Объявляет — auto PointPositionAttribute = PV::FPointPositionAttribute::FindAttribute(OutCollection);
59 Объявляет — auto BranchPointsAttribute = PV::FBranchPointsAttribute::FindAttribute(OutCollection);
60 Объявляет — auto BranchChildrenAttribute = PV::FBranchChildrenAttribute::FindAttribute(OutCollection);
61 Объявляет — auto BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::FindAttribute(OutCollection);
62 Объявляет — auto BranchNumberAttribute = PV::FBranchNumberAttribute::FindAttribute(OutCollection);
64 Если (!ensure(PV::ValidateAttributeCollection( PointHullGradientAttribute, PointGroundGradientAttribute, BudLightDetectedAttribute, BudStatusAttribute, PointPositionAttribute, BranchPointsAttribute, BranchChildrenAttribute, BranchParentNumberAttribute, BranchNumberAttribute )))
76   Завершает вызов без значения
79 Вызывает PV::AttributesHelper::ComputePointGroundGradient({ PointGroundGradientAttribute, PointPositionAttribute })
84 Вызывает PV::AttributesHelper::ComputePointHullGradient({ PointHullGradientAttribute, PointPositionAttribute, BranchPointsAttribute, BranchParentNumberAttribute })
91 Вызывает PV::AttributesHelper::EstimateBudLightDetected({ PointHullGradientAttribute, PointGroundGradientAttribute, BudStatusAttribute, BudLightDetectedAttribute, BranchPointsAttribute, BranchChildrenAttribute, BranchParentNumberAttribute, BranchNumberAttribute })
```

<a id="sym-311036"></a>

## PVGrafter::DistributeGrafts

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 103 · function

```
void PVGrafter::DistributeGrafts(FManagedArrayCollection & OutCollection,TArray<FManagedArrayCollection> & SourceGraftCollections,const TArray<PV::DistributionHelper::FAttachmentPoint> & AttachmentPoints,const FPVDistributionConditionParams & DistributionConditions,FRandomStream & RandomStream,bool bRecomputeLightDetected)
```

AST · строки 103–279

```
112 Объявляет — auto BudNumberAttribute = PV::FPointBudNumberAttribute::GetAttribute(OutCollection);
113 Объявляет — auto BranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(OutCollection);
114 Объявляет — auto PointLengthFromRootAttribute = PV::FPointLengthFromRootAttribute::GetAttribute(OutCollection);
115 Если (!PV::ValidateAttributeCollection( BudNumberAttribute, BranchPointsAttribute, PointLengthFromRootAttribute ))
121   Завершает вызов без значения
125 Объявляет — TArray<FPVGraftInfo> CandidateGraftData;
126 Объявляет — TArray<FManagedArrayCollection> GraftSourcesExtracted;
127 Перебор — for (FManagedArrayCollection& Source : SourceGraftCollections)
129   Объявляет — const PV::Facades::FMetaInfoFacade MetaInfoFacade(Source);
130   Объявляет — const FPVGraftInfo GraftAttributes = MetaInfoFacade.GetGraftAttributes();
131   Если (!MetaInfoFacade.GraftEntryUseAsMask())
133     Объявляет — TArray<FManagedArrayCollection> IndividualPlants = FPVGrafter::ExtractIndividualPlants(Source);
134     Перебор — for (FManagedArrayCollection& IndividualPlant : IndividualPlants)
136       Вызывает GraftSourcesExtracted.Add(MoveTemp(IndividualPlant))
137       Вызывает CandidateGraftData.Add(GraftAttributes)
140   Иначе
142     Вызывает GraftSourcesExtracted.AddDefaulted()
143     Вызывает CandidateGraftData.Add(GraftAttributes)
147 Вызывает check(GraftSourcesExtracted.Num() > 0)
149 Объявляет — const auto IsValidCandidate = [&CandidateGraftData](int32 CandidateIndex) -> bool { return CandidateGraftData.IsValidIndex(CandidateIndex); };
154 Объявляет — auto GetCandidateValue = [&](const int32 CandidateIndex, const EPVDistributionCondition Condition) -> float { return ConditionPicker::GetAttributeValue(CandidateGraftData[CandidateIndex].Attributes, Condition); };
159 Операция — using FBranchSegmentKey = TPair<int32, int32>;
160 Операция — struct FInterpolatedPointValue { float PointAlpha; int32 AttachmentPointIndex; }
166 Объявляет — TMap<FBranchSegmentKey, TArray<FInterpolatedPointValue>> InterpolatedPoints;
167 Вызывает InterpolatedPoints.Reserve(AttachmentPoints.Num())
169 Объявляет — const auto FindExistingSegmentPoint = [&InterpolatedPoints](const FBranchSegmentKey& BranchSegmentKey, float PointAlpha)->int32 { constexpr float MinPointAlphaDist = 0.01f; if (FMath::IsNearlyEqual(PointAlpha, 0.f, MinPointAlphaDist)) { return BranchSegmentKey.Key; } if (FMath::IsNearlyEqual(PointAlpha, 1.f, MinPointAlphaDist)) { return BranchSegmentKey.Value; } TArray<FInterpolatedPointValue>* InterpolatedPointValues = InterpolatedPoints.Find(BranchSegmentKey); const FInterpolatedPointValue* ExistingValue = InterpolatedPointValues ? InterpolatedPointValues->FindByPredicate([&](const auto& X) { return FMath::IsNearlyEqual(X.PointAlpha, PointAlpha, MinPointAlphaDist); }) : nullptr; if (ExistingValue) { return ExistingValue->AttachmentPointIndex; } return INDEX_NONE; };
196 Перебор — for (const PV::DistributionHelper::FAttachmentPoint& AttachmentPoint : AttachmentPoints)
198   Объявляет — const int32 PickedCandidateIndex = ConditionPicker::PickCandidateIndex( GraftSourcesExtracted.Num(), DistributionConditions, AttachmentPoint.ConditionSample, RandomStream, GetCandidateValue, IsValidCandidate );
207   Если (PickedCandidateIndex == INDEX_NONE)
209     Переходит к следующей итерации — continue;
212   Если (CandidateGraftData[PickedCandidateIndex].bUseAsMask)
214     Переходит к следующей итерации — continue;
217   Объявляет — int32 AttachmentPointIndex = INDEX_NONE;
219   Объявляет — const int32 MaxBudNumber = *Algo::MaxElement(BudNumberAttribute);
220   Объявляет — int32 CurrentBudNumber = MaxBudNumber + 1;
222   Если (AttachmentPoint.bIsTipInstance)
224     Записывает в AttachmentPointIndex значение AttachmentPoint.TipPointIndex
226   Иначе
231     Объявляет — const auto BranchSegmentKey = FBranchSegmentKey(AttachmentPoint.PointIndexA, AttachmentPoint.PointIndexB);
232     Записывает в AttachmentPointIndex значение FindExistingSegmentPoint(BranchSegmentKey, AttachmentPoint.PointAlpha)
234     Если (AttachmentPointIndex == INDEX_NONE)
236       Записывает в AttachmentPointIndex значение PV::Utilities::AddInterpolatedPointToCollection( OutCollection, AttachmentPoint.BranchIndex, AttachmentPoint.PointIndexA, AttachmentPoint.PointIndexB, AttachmentPoint.PointAlpha, CurrentBudNumber)
244       Операция — CurrentBudNumber++
246       Вызывает InterpolatedPoints.FindOrAdd(BranchSegmentKey).Add({ AttachmentPoint.PointAlpha, AttachmentPointIndex })
248       Объявляет — auto& Points = BranchPointsAttribute[AttachmentPoint.BranchIndex];
249       Вызывает Points.Add(AttachmentPointIndex)
250       Вызывает Points.Sort([PointLengthFromRootAttribute](const int32& A, const int32& B) { return PointLengthFromRootAttribute[A] < PointLengthFromRootAttribute[B]; })
257   Объявляет — FPVGrafter::FPVGraftAttributes Attributes { .BranchIndex = AttachmentPoint.BranchIndex, .PointIndex = AttachmentPointIndex, .CurrentBudNumber = CurrentBudNumber, .AttachmentPoint = AttachmentPoint.Position, .UpVector = AttachmentPoint.UpDirection, .NormalVector = AttachmentPoint.NormalDirection, .Scale = AttachmentPoint.Scale, .LengthFromRoot = AttachmentPoint.LengthFromRoot, .bIsTipInstance = AttachmentPoint.bIsTipInstance };
270   Вызывает check(GraftSourcesExtracted.Num() > 0)
271   Объявляет — const FManagedArrayCollection& PickedSourceGraft = GraftSourcesExtracted[PickedCandidateIndex];
272   Вызывает FPVGrafter::SetGraft(OutCollection, PickedSourceGraft, Attributes)
275 Если (bRecomputeLightDetected)
277   Вызывает PVGrafter::RecomputeLightDetection(OutCollection)
```

<a id="sym-311037"></a>

## PVGrafter::DistributeGrafts::__anon9560ef7a0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 150 · function

```
bool PVGrafter::DistributeGrafts::__anon9560ef7a0102(int32 CandidateIndex)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [&CandidateGraftData]
151 Возвращает CandidateGraftData.IsValidIndex(CandidateIndex)
```

<a id="sym-311038"></a>

## PVGrafter::DistributeGrafts::__anon9560ef7a0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 155 · function

```
float PVGrafter::DistributeGrafts::__anon9560ef7a0202(const int32 CandidateIndex, const EPVDistributionCondition Condition)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [&]
156 Возвращает ConditionPicker::GetAttributeValue(CandidateGraftData[CandidateIndex].Attributes, Condition)
```

<a id="sym-311039"></a>

## PVGrafter::DistributeGrafts::__anon9560ef7a0302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 170 · function

```
int32 PVGrafter::DistributeGrafts::__anon9560ef7a0302(const FBranchSegmentKey& BranchSegmentKey, float PointAlpha)
```

Лямбда AST · строки 170–194

```
169 Захват лямбды — [&InterpolatedPoints]
171 Объявляет — constexpr float MinPointAlphaDist = 0.01f;
173 Если (FMath::IsNearlyEqual(PointAlpha, 0.f, MinPointAlphaDist))
175   Возвращает BranchSegmentKey.Key
178 Если (FMath::IsNearlyEqual(PointAlpha, 1.f, MinPointAlphaDist))
180   Возвращает BranchSegmentKey.Value
183 Объявляет — TArray<FInterpolatedPointValue>* InterpolatedPointValues = InterpolatedPoints.Find(BranchSegmentKey);
185 Объявляет — const FInterpolatedPointValue* ExistingValue = InterpolatedPointValues ? InterpolatedPointValues->FindByPredicate([&](const auto& X) { return FMath::IsNearlyEqual(X.PointAlpha, PointAlpha, MinPointAlphaDist); }) : nullptr;
188 Если (ExistingValue)
190   Возвращает ExistingValue->AttachmentPointIndex
193 Возвращает INDEX_NONE
```

<a id="sym-311040"></a>

## PVGrafter::DistributeGrafts::__anon9560ef7a0302::__anon9560ef7a0402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 186 · function

```
PVGrafter::DistributeGrafts::__anon9560ef7a0302::__anon9560ef7a0402(const auto& X)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [&]
186 Возвращает FMath::IsNearlyEqual(X.PointAlpha, PointAlpha, MinPointAlphaDist)
```

<a id="sym-311041"></a>

## PVGrafter::DistributeGrafts::__anon9560ef7a0502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 251 · function

```
PVGrafter::DistributeGrafts::__anon9560ef7a0502(const int32& A, const int32& B)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [PointLengthFromRootAttribute]
252 Возвращает PointLengthFromRootAttribute[A] < PointLengthFromRootAttribute[B]
```

<a id="sym-311042"></a>

## FPVGrafter::ForEachGraftPointExcludingRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 283 · function

```
void FPVGrafter::ForEachGraftPointExcludingRoot(const int32 NumPoints,const int32 RootIndex,Fn && Func)
```

AST · строки 283–296

```
285 Цикл — for (int32 SourceIndex = 0, TargetIndex = 0; SourceIndex < NumPoints; SourceIndex++)
287   Если (SourceIndex == RootIndex)
288     Операция — [[likely]] { continue; }
293   Вызывает Func(SourceIndex, TargetIndex)
294   Операция — TargetIndex++
```

<a id="sym-311043"></a>

## FPVGrafter::GetPointTransform

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 299 · function

```
FTransform FPVGrafter::GetPointTransform(const FVector3f AttachmentPoint,const FVector3f UpVector,const FVector3f NormalVector,const float Scale)
```

AST · строки 299–319

```
301 Объявляет — const FVector UpVectorN = FVector(UpVector).GetSafeNormal();
302 Если (UpVectorN.IsNearlyZero())
304   Возвращает FTransform(FQuat::Identity, FVector(AttachmentPoint), FVector(Scale))
307 Объявляет — const FVector NormalVectorN = FVector(NormalVector).GetSafeNormal();
309 Объявляет — FVector OrthogonalizedNormalVectorN = (NormalVectorN - FVector::DotProduct(NormalVectorN, UpVectorN) * UpVectorN).GetSafeNormal();
311 Если (OrthogonalizedNormalVectorN.IsNearlyZero())
313   Объявляет — FVector TempVector;
314   Вызывает UpVectorN.FindBestAxisVectors(TempVector, OrthogonalizedNormalVectorN)
317 Объявляет — const FQuat RotationQuat = FQuat(FRotationMatrix::MakeFromYZ(OrthogonalizedNormalVectorN, UpVectorN));
318 Возвращает FTransform(RotationQuat, FVector(AttachmentPoint), FVector(Scale))
```

<a id="sym-311044"></a>

## FPVGrafter::RescaleBranchForGraftingOnTip

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 321 · function

```
void FPVGrafter::RescaleBranchForGraftingOnTip(FManagedArrayCollection & OutCollection,const int32 BranchIndex,const int32 BranchTipPointIndex,const float GraftTrunkLength)
```

AST · строки 321–376

```
324 Объявляет — PV::Facades::FPointFacade PointFacade(OutCollection);
325 Объявляет — PV::Facades::FBranchFacade BranchFacade(OutCollection);
327 Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
328 Если (BranchPoints.Num() < 2)
330   Завершает вызов без значения
333 Объявляет — TArray<int32> SortedPointIndices = BranchPoints;
334 Вызывает SortedPointIndices.Sort([PointFacade](const int32& A, const int32& B) { return PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B); })
339 Объявляет — const int32 RootPointIndex = SortedPointIndices[0];
341 Объявляет — const float RootPointLFR = PointFacade.GetLengthFromRoot(RootPointIndex);
342 Объявляет — const float TipPointLFR = PointFacade.GetLengthFromRoot(BranchTipPointIndex);
343 Объявляет — const float BranchLength = TipPointLFR - RootPointLFR;
345 Объявляет — const float CombinedLengths = BranchLength + GraftTrunkLength;
346 Если (CombinedLengths <= KINDA_SMALL_NUMBER)
348   Завершает вызов без значения
351 Объявляет — const float Ratio = BranchLength / CombinedLengths;
352 Объявляет — const float RootPointScale = PointFacade.GetPointScale(RootPointIndex);
353 Объявляет — const float TipPointScale = PointFacade.GetPointScale(BranchTipPointIndex);
354 Объявляет — const float NewTipPointScale = FMath::Lerp(RootPointScale, TipPointScale, Ratio);
356 Объявляет — int32 i = 1;
357 Цикл с условием — while (SortedPointIndices[i - 1] != BranchTipPointIndex)
359   Объявляет — const int32 PtIndex = SortedPointIndices[i];
360   Объявляет — const float PtScale = PointFacade.GetPointScale(PtIndex);
362   Объявляет — const float NewPtScale = FMath::GetMappedRangeValueClamped( FVector2f(RootPointScale, TipPointScale), FVector2f(RootPointScale, NewTipPointScale), PtScale);
367   Объявляет — TArray<float> BudLateralMeristem = PointFacade.GetBudLateralMeristem(PtIndex);
368   Если (ensure(BudLateralMeristem.Num() > 0))
370     Записывает в BudLateralMeristem[0] значение NewPtScale * 0.01f
371     Вызывает PointFacade.SetBudLateralMeristem(PtIndex, BudLateralMeristem)
373   Вызывает PointFacade.SetPointScale(PtIndex, NewPtScale)
374   Операция — i++
```

<a id="sym-311045"></a>

## FPVGrafter::RescaleBranchForGraftingOnTip::__anon9560ef7a0602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 335 · function

```
FPVGrafter::RescaleBranchForGraftingOnTip::__anon9560ef7a0602(const int32& A, const int32& B)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [PointFacade]
336 Возвращает PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B)
```

<a id="sym-311046"></a>

## FPVGrafter::SetGraft

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 378 · function

```
void FPVGrafter::SetGraft(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceGraftCollection,const FPVGraftAttributes & InAttributes)
```

AST · строки 378–953

```
383 Объявляет — PV::Facades::FPointFacade PointFacadeOut(OutCollection);
384 Объявляет — PV::Facades::FPointFacade PointFacadeSourceGraft(SourceGraftCollection);
385 Объявляет — const PV::Facades::FBranchFacade BranchFacadeSourceGraft(SourceGraftCollection);
387 Если (BranchFacadeSourceGraft.GetElementCount() == 0)
389   Завершает вызов без значения
392 Объявляет — int32 SourceGraftTrunkBranchIndex = INDEX_NONE;
393 Цикл — for (int32 i = 0; i < BranchFacadeSourceGraft.GetElementCount(); ++i)
395   Если (BranchFacadeSourceGraft.IsTrunk(i))
397     Записывает в SourceGraftTrunkBranchIndex значение i
398     Выходит из ближайшего цикла или switch — break;
402 Если (!ensureMsgf(SourceGraftTrunkBranchIndex != INDEX_NONE, TEXT("Source graft contains no trunk branch")))
404   Завершает вызов без значения
407 Объявляет — const TArray<int32>& SourceGraftTrunkPoints = BranchFacadeSourceGraft.GetPoints(SourceGraftTrunkBranchIndex);
408 Если (!ensureMsgf(SourceGraftTrunkPoints.Num() > 0, TEXT("Source graft trunk branch contains no points")))
410   Завершает вызов без значения
413 Объявляет — const int32 SourceGraftTrunkRootPointIndex = SourceGraftTrunkPoints[0];
416 Объявляет — float GraftTrunkLength = 0;
417 Перебор — for (int32 PtIndex : SourceGraftTrunkPoints)
419   Записывает в GraftTrunkLength значение FMath::Max(GraftTrunkLength, PointFacadeSourceGraft.GetLengthFromRoot(PtIndex))
421 Обновляет GraftTrunkLength операцией *= с InAttributes.Scale
424 Объявляет — const int32 MaxBudAgeInSourceGraft = PointFacadeSourceGraft.GetMaxBudAge();
425 Вызывает PointFacadeOut.AddToBudAgeForAllPoints(MaxBudAgeInSourceGraft)
427 Объявляет — const TManagedArray<int32>& SourceSkeletonBudNumbers = PointFacadeOut.GetBudNumbersAttribute();
428 Вызывает check(SourceSkeletonBudNumbers.Num() > 0)
429 Объявляет — int32 MaxBudNumber = InAttributes.CurrentBudNumber;
430 Объявляет — const TManagedArray<int32>& SourceGraftBudNumbers = PointFacadeSourceGraft.GetBudNumbersAttribute();
431 Объявляет — TArray<int32> TransformedBudNumbers;
432 Объявляет — const int32 NumOfPointsInSourceGraft = PointFacadeSourceGraft.GetElementCount();
434 Объявляет — const int32 NumberOfPointsToAddToSkeleton = NumOfPointsInSourceGraft - 1;
435 Вызывает TransformedBudNumbers.SetNum(NumberOfPointsToAddToSkeleton)
436 Объявляет — TMap<int32, int32> SourceGraftOldToNewBudNumbers;
437 Вызывает SourceGraftOldToNewBudNumbers.Reserve(NumberOfPointsToAddToSkeleton)
438 Объявляет — int32 SourcePointIndex = 0;
439 Объявляет — int32 TargetPointIndex = 0;
440 Цикл с условием — while (SourcePointIndex < NumOfPointsInSourceGraft)
442   Объявляет — const int32 OldBudNumber = SourceGraftBudNumbers[SourcePointIndex];
443   Объявляет — const int32 NewBudNumber = OldBudNumber + MaxBudNumber + 1;
444   Вызывает SourceGraftOldToNewBudNumbers.Add(OldBudNumber, NewBudNumber)
445   Если (SourcePointIndex != SourceGraftTrunkRootPointIndex)
446     Операция — [[likely]] { TransformedBudNumbers[TargetPointIndex] = NewBudNumber; TargetPointIndex++; }
451   Операция — SourcePointIndex++
454 Объявляет — const int32 PointFacadeOutStartIndex = PointFacadeOut.GetElementCount();
455 Вызывает PointFacadeOut.SetBudNumbersFromIndex(TransformedBudNumbers, PointFacadeOutStartIndex)
457 Объявляет — const TManagedArray<FVector3f>& PointPositions = PointFacadeSourceGraft.GetPositions();
458 Объявляет — const FVector GraftRootPosition = FVector(PointPositions[SourceGraftTrunkRootPointIndex]);
459 Объявляет — const FTransform Transform = GetPointTransform(InAttributes.AttachmentPoint, InAttributes.UpVector, InAttributes.NormalVector, InAttributes.Scale);
461 Объявляет — TArray<FVector3f> TransformedPoints;
462 Вызывает TransformedPoints.SetNum(NumberOfPointsToAddToSkeleton)
464 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { const FVector SourcePointPosition = FVector(PointPositions[SourcePointIndex]); const FVector SourcePositionWrtRoot = SourcePointPosition - GraftRootPosition; const FVector RotatedScaledOffsetPosition = Transform.TransformPosition(SourcePositionWrtRoot); TransformedPoints[TargetPointIndex] = FVector3f(RotatedScaledOffsetPosition); })
473 Вызывает PointFacadeOut.SetPositionsFromIndex(TransformedPoints, PointFacadeOutStartIndex)
475 Если (InAttributes.bIsTipInstance)
477   Вызывает RescaleBranchForGraftingOnTip(OutCollection, InAttributes.BranchIndex, InAttributes.PointIndex, GraftTrunkLength)
480 Объявляет — const TManagedArray<float>& SourceGraftPointScales = PointFacadeSourceGraft.GetPointScales();
481 Объявляет — TArray<float> TransformedPointScales;
482 Вызывает TransformedPointScales.SetNum(NumberOfPointsToAddToSkeleton)
484 Объявляет — const float ParentPointPointScale = PointFacadeOut.GetPointScale(InAttributes.PointIndex);
485 Объявляет — float SourceGraftRootPointScale = SourceGraftPointScales[SourceGraftTrunkRootPointIndex];
487 Если (FMath::IsNearlyZero(SourceGraftRootPointScale))
488   Операция — [[unlikely]] { SourceGraftRootPointScale = 1; }
492 Объявляет — const float ParentToGraftRootPointScaleRatio = ParentPointPointScale / SourceGraftRootPointScale;
494 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { TransformedPointScales[TargetPointIndex] = SourceGraftPointScales[SourcePointIndex] * ParentToGraftRootPointScaleRatio; })
501 Вызывает PointFacadeOut.SetPointScalesFromIndex(TransformedPointScales, PointFacadeOutStartIndex)
503 Объявляет — TArray<float> TransformedSeedPScales;
504 Вызывает TransformedSeedPScales.SetNum(NumberOfPointsToAddToSkeleton)
506 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { float SeedPScaleValue = 0.f; PointFacadeSourceGraft.GetSeedPScale(SourcePointIndex, SeedPScaleValue); TransformedSeedPScales[TargetPointIndex] = SeedPScaleValue * ParentToGraftRootPointScaleRatio; })
514 Вызывает PointFacadeOut.SetSeedPScalesFromIndex(TransformedSeedPScales, PointFacadeOutStartIndex)
516 Объявляет — TArray<float> TransformedSeedPScaleRatios;
517 Вызывает TransformedSeedPScaleRatios.SetNum(NumberOfPointsToAddToSkeleton)
519 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { float SeedPScaleRatioValue = 1.f; PointFacadeSourceGraft.GetSeedPScaleRatio(SourcePointIndex, SeedPScaleRatioValue); TransformedSeedPScaleRatios[TargetPointIndex] = SeedPScaleRatioValue; })
527 Вызывает PointFacadeOut.SetSeedPScaleRatiosFromIndex(TransformedSeedPScaleRatios, PointFacadeOutStartIndex)
529 Объявляет — const TManagedArray<float>& LFRs = PointFacadeSourceGraft.GetLengthFromRootsArray();
530 Объявляет — TArray<float> TransformedLFRs;
531 Вызывает TransformedLFRs.SetNum(NumberOfPointsToAddToSkeleton)
533 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { TransformedLFRs[TargetPointIndex] = ((LFRs[SourcePointIndex] - LFRs[SourceGraftTrunkRootPointIndex]) * InAttributes.Scale) + InAttributes.LengthFromRoot; })
540 Вызывает PointFacadeOut.SetLFRsFromIndex(TransformedLFRs, PointFacadeOutStartIndex)
542 Объявляет — const TManagedArray<float>& LengthFromSeeds = PointFacadeSourceGraft.GetLengthFromSeedsArray();
543 Объявляет — TArray<float> TransformedLengthFromSeeds;
544 Вызывает TransformedLengthFromSeeds.SetNum(NumberOfPointsToAddToSkeleton)
546 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { TransformedLengthFromSeeds[TargetPointIndex] = ((LengthFromSeeds[SourcePointIndex] - LengthFromSeeds[SourceGraftTrunkRootPointIndex]) * InAttributes.Scale) + InAttributes.LengthFromRoot; })
553 Вызывает PointFacadeOut.SetLengthFromSeedsArrayFromIndex(TransformedLengthFromSeeds, PointFacadeOutStartIndex)
555 Объявляет — const TManagedArray<TArray<float>>& BudLightDetectedArrays = PointFacadeSourceGraft.GetBudLightDetectedArrays();
557 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { PointFacadeOut.SetBudLightDetected(TargetPointIndex + PointFacadeOutStartIndex, BudLightDetectedArrays[SourcePointIndex]); })
564 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { const TArray<int>& BudDevelopmentValuesInGraftPoint = PointFacadeSourceGraft.GetBudDevelopment(SourcePointIndex); const TArray<int>& BudDevelopmentValuesInAttachmentPoint = PointFacadeOut.GetBudDevelopment(InAttributes.PointIndex); const int32 NumOfValuesInSource = BudDevelopmentValuesInGraftPoint.Num(); TArray<int> TransformedValues; TransformedValues.SetNum(NumOfValuesInSource); check(NumOfValuesInSource == 6); // 0_Generation TransformedValues[0] = BudDevelopmentValuesInGraftPoint[0] + BudDevelopmentValuesInAttachmentPoint[0]; // 1_BudAge // Max bud age from source graft has already been added to all the points in the source skeleton TransformedValues[1] = BudDevelopmentValuesInGraftPoint[1]; // 2_BranchAge TransformedValues[2] = BudDevelopmentValuesInGraftPoint[2] + BudDevelopmentValuesInAttachmentPoint[2]; // 3_AgeSenescence TransformedValues[3] = 0; // 4_LightSenescence TransformedValues[4] = 0; // 5_RelativeBudAge TransformedValues[5] = TransformedValues[0]; PointFacadeOut.SetBudDevelopment(TargetPointIndex + PointFacadeOutStartIndex, TransformedValues); })
596 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { const TArray<float>& BudHormoneLevelsInGraftPoint = PointFacadeSourceGraft.GetBudHormoneLevels(SourcePointIndex); // keeping them the same as original graft for now // TODO: recompute and update PointFacadeOut.SetBudHormoneLevels(TargetPointIndex + PointFacadeOutStartIndex, BudHormoneLevelsInGraftPoint); })
605 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { const TArray<FVector3f>& BudDirectionsInGraftPoint = PointFacadeSourceGraft.GetBudDirection(SourcePointIndex); const int32 NumOfValues = BudDirectionsInGraftPoint.Num(); TArray<FVector3f> TransformedValues; TransformedValues.SetNum(NumOfValues); for (int32 j = 0; j < NumOfValues; ++j) { TransformedValues[j] = FVector3f(Transform.TransformVectorNoScale(FVector(BudDirectionsInGraftPoint[j]))); } PointFacadeOut.SetBudDirections(TargetPointIndex + PointFacadeOutStartIndex, TransformedValues); })
620 Объявляет — const TManagedArray<TArray<float>>& BudLateralMeristemArrays = PointFacadeSourceGraft.GetBudLateralMeristemArrays();
624 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { TArray<float> LateralMeristemValues = BudLateralMeristemArrays[SourcePointIndex]; check(LateralMeristemValues.Num() > 0); LateralMeristemValues[0] *= ParentToGraftRootPointScaleRatio; LateralMeristemValues[5] = TransformedLFRs[TargetPointIndex]; PointFacadeOut.SetBudLateralMeristem(TargetPointIndex + PointFacadeOutStartIndex, LateralMeristemValues); })
635 Если (!InAttributes.bIsTipInstance && SourceGraftTrunkPoints.Num() > 1)
637   Объявляет — const int32 SourceFirstNonRootTrunkPointIndex = SourceGraftTrunkPoints[1];
638   Объявляет — const int32 TargetFirstNonRootTrunkPointIndex = PointFacadeOutStartIndex + SourceFirstNonRootTrunkPointIndex - (SourceFirstNonRootTrunkPointIndex > SourceGraftTrunkRootPointIndex ? 1 : 0);
642   Объявляет — const FVector3f TransformedApical = PointFacadeOut.GetBudDirection(TargetFirstNonRootTrunkPointIndex)[PV::Facades::BudDirectionsApical];
643   Объявляет — const FVector3f HostApical = PointFacadeOut.GetBudDirection(InAttributes.PointIndex)[PV::Facades::BudDirectionsApical];
645   Объявляет — TArray<float> LateralMeristemValues = PointFacadeOut.GetBudLateralMeristem(TargetFirstNonRootTrunkPointIndex);
646   Записывает в LateralMeristemValues[4] значение FVector3f::DotProduct(HostApical, TransformedApical)
647   Вызывает PointFacadeOut.SetBudLateralMeristem(TargetFirstNonRootTrunkPointIndex, LateralMeristemValues)
650 Вызывает ForEachGraftPointExcludingRoot(NumOfPointsInSourceGraft, SourceGraftTrunkRootPointIndex, [&](const int32 SourcePointIndex, const int32 TargetPointIndex) { TArray<int> BudStatusInGraftPoint; PointFacadeSourceGraft.GetBudStatus(SourcePointIndex, BudStatusInGraftPoint); PointFacadeOut.SetBudStatus(TargetPointIndex + PointFacadeOutStartIndex, BudStatusInGraftPoint); })
659 Объявляет — PV::Facades::FBranchFacade BranchFacadeOut(OutCollection);
661 Объявляет — const int32 NumOfBranchesInSource = BranchFacadeSourceGraft.GetElementCount();
662 Объявляет — const int32 NumOfBranchesInTarget = BranchFacadeOut.GetElementCount();
664 Объявляет — int32 NumOfBranchesToAdd = NumOfBranchesInSource - (InAttributes.bIsTipInstance ? 1 : 0);
667 Вызывает BranchFacadeOut.AddElements(NumOfBranchesToAdd)
669 Объявляет — int32 SourceIndex = 0;
670 Объявляет — int32 TargetIndex = NumOfBranchesInTarget;
671 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
673   Объявляет — TArray<int32> SourceBranchPoints = BranchFacadeSourceGraft.GetPoints(SourceIndex);
675   Объявляет — const int32 NumOfPointsInSource = SourceBranchPoints.Num();
676   Объявляет — TArray<int32> TransformedBranchPoints;
677   Вызывает TransformedBranchPoints.Reserve(NumOfPointsInSource)
679   Цикл — for (int32 j = 0; j < NumOfPointsInSource; ++j)
681     Если (const int32 BranchPoint = SourceBranchPoints[j]; BranchPoint < SourceGraftTrunkRootPointIndex)
684       Вызывает TransformedBranchPoints.Add(PointFacadeOutStartIndex + BranchPoint)
686     Иначе
686       Если (BranchPoint > SourceGraftTrunkRootPointIndex)
688         Вызывает TransformedBranchPoints.Add(PointFacadeOutStartIndex + BranchPoint - 1)
692   Если (SourceIndex == SourceGraftTrunkBranchIndex)
693     Операция — [[unlikely]] { if (InAttributes.bIsTipInstance) { TArray<int32> TargetBranchPoints = BranchFacadeOut.GetPoints(InAttributes.BranchIndex); TargetBranchPoints.Append(TransformedBranchPoints); BranchFacadeOut.SetPoints(InAttributes.BranchIndex, TargetBranchPoints); } else { TransformedBranchPoints.Insert(InAttributes.PointIndex, 0); BranchFacadeOut.SetPoints(TargetIndex, TransformedBranchPoints); TargetIndex++; } }
708   Иначе
709     Операция — [[likely]] { BranchFacadeOut.SetPoints(TargetIndex, TransformedBranchPoints); TargetIndex++; }
715   Операция — SourceIndex++
719 Вызывает check(NumOfBranchesInTarget > 0)
720 Объявляет — const int32 BranchFacadeOutStartIndex = NumOfBranchesInTarget;
721 Объявляет — const int32 MaxBranchNumberInTarget = *Algo::MaxElement(BranchFacadeOut.GetBranchNumbers());
722 Объявляет — const int32 BranchNumberBeingAttachedToInTarget = BranchFacadeOut.GetBranchNumber(InAttributes.BranchIndex);
723 Объявляет — const TManagedArray<int32>& BranchNumbers = BranchFacadeSourceGraft.GetBranchNumbers();
724 Объявляет — TMap<int32, int32> SourceOldBranchNumbersToNewBranchNumbers;
725 Вызывает SourceOldBranchNumbersToNewBranchNumbers.Reserve(NumOfBranchesInSource)
727 Цикл — for (int32 i = 0; i < NumOfBranchesInSource; ++i)
729   Объявляет — const int32 NewBranchNumber = (i == SourceGraftTrunkBranchIndex && InAttributes.bIsTipInstance) ? BranchNumberBeingAttachedToInTarget : BranchNumbers[i] + MaxBranchNumberInTarget;
732   Вызывает SourceOldBranchNumbersToNewBranchNumbers.Add(BranchNumbers[i], NewBranchNumber)
735 Объявляет — TArray<int32> TransformedBranchNumbers;
736 Вызывает TransformedBranchNumbers.SetNum(NumOfBranchesToAdd)
737 Записывает в SourceIndex значение 0
738 Записывает в TargetIndex значение 0
739 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
741   Если (!(InAttributes.bIsTipInstance && SourceIndex == SourceGraftTrunkBranchIndex))
742     Операция — [[likely]] { TransformedBranchNumbers[TargetIndex] = SourceOldBranchNumbersToNewBranchNumbers[BranchNumbers[SourceIndex]]; TargetIndex++; }
748   Операция — SourceIndex++
751 Вызывает BranchFacadeOut.SetBranchNumbersFromIndex(TransformedBranchNumbers, BranchFacadeOutStartIndex)
753 Объявляет — const TManagedArray<int32>& ParentBranchNumbers = BranchFacadeSourceGraft.GetParentBranchNumbers();
754 Объявляет — TArray<int32> TransformedParentBranchNumbers;
755 Вызывает TransformedParentBranchNumbers.SetNum(NumOfBranchesToAdd)
756 Записывает в SourceIndex значение 0
757 Записывает в TargetIndex значение 0
758 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
760   Если (!(InAttributes.bIsTipInstance && SourceIndex == SourceGraftTrunkBranchIndex))
761     Операция — [[likely]] { TransformedParentBranchNumbers[TargetIndex] = ParentBranchNumbers[SourceIndex] == 0 ? BranchNumberBeingAttachedToInTarget : SourceOldBranchNumbersToNewBranchNumbers[ParentBranchNumbers[SourceIndex]]; TargetIndex++; }
769   Операция — SourceIndex++
772 Вызывает BranchFacadeOut.SetParentBranchNumbersFromIndex(TransformedParentBranchNumbers, BranchFacadeOutStartIndex)
774 Объявляет — const TManagedArray<int32>& BranchHierarchyNumbers = BranchFacadeSourceGraft.GetBranchHierarchyNumbers();
775 Объявляет — TArray<int32> TransformedBranchHierarchyNumbers;
776 Вызывает TransformedBranchHierarchyNumbers.SetNum(NumOfBranchesToAdd)
777 Объявляет — const int32 BranchHierarchyNumberOfTarget = BranchFacadeOut.GetBranchHierarchyNumber(InAttributes.BranchIndex);
778 Записывает в SourceIndex значение 0
779 Записывает в TargetIndex значение 0
780 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
782   Если (!(InAttributes.bIsTipInstance && SourceIndex == SourceGraftTrunkBranchIndex))
783     Операция — [[likely]] { TransformedBranchHierarchyNumbers[TargetIndex] = BranchHierarchyNumbers[SourceIndex] + BranchHierarchyNumberOfTarget; TargetIndex++; }
789   Операция — SourceIndex++
792 Вызывает BranchFacadeOut.SetBranchHierarchyNumbersFromIndex(TransformedBranchHierarchyNumbers, BranchFacadeOutStartIndex)
794 Объявляет — const TManagedArray<int32>& BranchSourceBudNumbers = BranchFacadeSourceGraft.GetBranchSourceBudNumbers();
795 Объявляет — TArray<int32> TransformedBranchSourceBudNumbers;
796 Вызывает TransformedBranchSourceBudNumbers.SetNum(NumOfBranchesToAdd)
798 Записывает в SourceIndex значение 0
799 Записывает в TargetIndex значение 0
800 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
802   Если (!(InAttributes.bIsTipInstance && SourceIndex == SourceGraftTrunkBranchIndex))
803     Операция — [[likely]] { const int32 ParentPointSourceBudNumber = PointFacadeOut.GetBudNumber(InAttributes.PointIndex); const int32 SourceBudNumber = BranchSourceBudNumbers[SourceIndex]; const int32 NewSourceBudNumber = SourceBudNumber == 1 ? ParentPointSourceBudNumber : SourceGraftOldToNewBudNumbers[SourceBudNumber]; TransformedBranchSourceBudNumbers[TargetIndex] = NewSourceBudNumber; TargetIndex++; }
814   Операция — SourceIndex++
817 Вызывает BranchFacadeOut.SetBranchSourceBudNumbersFromIndex(TransformedBranchSourceBudNumbers, BranchFacadeOutStartIndex)
820 Записывает в SourceIndex значение 0
821 Записывает в TargetIndex значение NumOfBranchesInTarget
822 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
824   Если (!(InAttributes.bIsTipInstance && SourceIndex == SourceGraftTrunkBranchIndex))
825     Операция — [[likely]] { const TArray<int32>& SourceBranchChildren = BranchFacadeSourceGraft.GetChildren(SourceIndex); const int32 NumOfChildrenInSource = SourceBranchChildren.Num(); TArray<int32> TransformedChildren; TransformedChildren.Reserve(NumOfChildrenInSource); for (int32 j = 0; j < NumOfChildrenInSource; ++j) { if (const int32* NewNumber = SourceOldBranchNumbersToNewBranchNumbers.Find(SourceBranchChildren[j])) { TransformedChildren.Add(*NewNumber); } } BranchFacadeOut.SetChildren(TargetIndex, TransformedChildren); TargetIndex++; }
844   Операция — SourceIndex++
847 Объявляет — TArray<int32> HostBranchChildren = BranchFacadeOut.GetChildren(InAttributes.BranchIndex);
849 Если (InAttributes.bIsTipInstance)
853   Объявляет — const TArray<int32>& SourceTrunkChildren = BranchFacadeSourceGraft.GetChildren(SourceGraftTrunkBranchIndex);
854   Перебор — for (const int32 SourceChildBranchNumber : SourceTrunkChildren)
856     Если (const int32* NewNumber = SourceOldBranchNumbersToNewBranchNumbers.Find(SourceChildBranchNumber))
858       Вызывает HostBranchChildren.Add(*NewNumber)
862 Иначе
865   Объявляет — const int32 GraftTrunkNewBranchNumber = SourceOldBranchNumbersToNewBranchNumbers[BranchNumbers[SourceGraftTrunkBranchIndex]];
867   Вызывает HostBranchChildren.Add(GraftTrunkNewBranchNumber)
870   Объявляет — const TArray<int32>& SourceTrunkDescendants = BranchFacadeSourceGraft.GetChildren(SourceGraftTrunkBranchIndex);
871   Перебор — for (const int32 SourceDescendantBranchNumber : SourceTrunkDescendants)
873     Если (const int32* NewNumber = SourceOldBranchNumbersToNewBranchNumbers.Find(SourceDescendantBranchNumber))
875       Вызывает HostBranchChildren.Add(*NewNumber)
880 Вызывает BranchFacadeOut.SetChildren(InAttributes.BranchIndex, MoveTemp(HostBranchChildren))
883 Объявляет — const TArray<int32>& HostAncestorBranchNumbers = BranchFacadeOut.GetParents(InAttributes.BranchIndex);
884 Если (!HostAncestorBranchNumbers.IsEmpty())
886   Объявляет — const TManagedArray<int32>& AllBranchNumbers = BranchFacadeOut.GetBranchNumbers();
887   Объявляет — TMap<int32, int32> BranchNumberToIndex;
888   Вызывает BranchNumberToIndex.Reserve(AllBranchNumbers.Num())
889   Цикл — for (int32 i = 0; i < AllBranchNumbers.Num(); ++i)
891     Вызывает BranchNumberToIndex.Add(AllBranchNumbers[i], i)
894   Перебор — for (const int32 AncestorBranchNumber : HostAncestorBranchNumbers)
896     Если (AncestorBranchNumber == 0)
898       Переходит к следующей итерации — continue;
900     Если (const int32* AncestorIndex = BranchNumberToIndex.Find(AncestorBranchNumber))
902       Объявляет — TArray<int32> AncestorChildren = BranchFacadeOut.GetChildren(*AncestorIndex);
903       Вызывает AncestorChildren.Append(TransformedBranchNumbers)
904       Вызывает BranchFacadeOut.SetChildren(*AncestorIndex, MoveTemp(AncestorChildren))
910 Объявляет — TArray<int32> HostAncestorPrefix = BranchFacadeOut.GetParents(InAttributes.BranchIndex);
911 Вызывает HostAncestorPrefix.Add(BranchFacadeOut.GetBranchNumber(InAttributes.BranchIndex))
912 Записывает в SourceIndex значение 0
913 Записывает в TargetIndex значение NumOfBranchesInTarget
914 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
916   Если (!(InAttributes.bIsTipInstance && SourceIndex == SourceGraftTrunkBranchIndex))
917     Операция — [[likely]] { const TArray<int32>& SourceBranchParents = BranchFacadeSourceGraft.GetParents(SourceIndex); const int32 NumOfParentsInSource = SourceBranchParents.Num(); TArray<int32> TransformedParents = HostAncestorPrefix; for (int32 j = 0; j < NumOfParentsInSource; ++j) { if (SourceBranchParents[j] != 0 && SourceOldBranchNumbersToNewBranchNumbers.Contains(SourceBranchParents[j])) { TransformedParents.Add(SourceOldBranchNumbersToNewBranchNumbers[SourceBranchParents[j]]); } } BranchFacadeOut.SetParents(TargetIndex, TransformedParents); TargetIndex++; }
936   Операция — SourceIndex++
939 Объявляет — const int32 PlantNumberOfTargetBranch = BranchFacadeOut.GetBranchPlantNumber(InAttributes.BranchIndex);
940 Записывает в SourceIndex значение 0
941 Записывает в TargetIndex значение NumOfBranchesInTarget
942 Цикл с условием — while (SourceIndex < NumOfBranchesInSource)
944   Если (!(InAttributes.bIsTipInstance && SourceIndex == SourceGraftTrunkBranchIndex))
945     Операция — [[likely]] { BranchFacadeOut.SetBranchPlantNumber(TargetIndex, PlantNumberOfTargetBranch); TargetIndex++; }
951   Операция — SourceIndex++
```

<a id="sym-311047"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 466 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0702(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 466–471

```
465 Захват лямбды — [&]
467 Объявляет — const FVector SourcePointPosition = FVector(PointPositions[SourcePointIndex]);
468 Объявляет — const FVector SourcePositionWrtRoot = SourcePointPosition - GraftRootPosition;
469 Объявляет — const FVector RotatedScaledOffsetPosition = Transform.TransformPosition(SourcePositionWrtRoot);
470 Записывает в TransformedPoints[TargetPointIndex] значение FVector3f(RotatedScaledOffsetPosition)
```

<a id="sym-311048"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 496 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0802(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 496–499

```
495 Захват лямбды — [&]
497 Записывает в TransformedPointScales[TargetPointIndex] значение SourceGraftPointScales[SourcePointIndex] * ParentToGraftRootPointScaleRatio
```

<a id="sym-311049"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 508 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0902(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 508–512

```
507 Захват лямбды — [&]
509 Объявляет — float SeedPScaleValue = 0.f;
510 Вызывает PointFacadeSourceGraft.GetSeedPScale(SourcePointIndex, SeedPScaleValue)
511 Записывает в TransformedSeedPScales[TargetPointIndex] значение SeedPScaleValue * ParentToGraftRootPointScaleRatio
```

<a id="sym-311050"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 521 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0a02(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 521–525

```
520 Захват лямбды — [&]
522 Объявляет — float SeedPScaleRatioValue = 1.f;
523 Вызывает PointFacadeSourceGraft.GetSeedPScaleRatio(SourcePointIndex, SeedPScaleRatioValue)
524 Записывает в TransformedSeedPScaleRatios[TargetPointIndex] значение SeedPScaleRatioValue
```

<a id="sym-311051"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0b02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 535 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0b02(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 535–538

```
534 Захват лямбды — [&]
536 Записывает в TransformedLFRs[TargetPointIndex] значение ((LFRs[SourcePointIndex] - LFRs[SourceGraftTrunkRootPointIndex]) * InAttributes.Scale) + InAttributes.LengthFromRoot
```

<a id="sym-311052"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0c02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 548 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0c02(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 548–551

```
547 Захват лямбды — [&]
549 Записывает в TransformedLengthFromSeeds[TargetPointIndex] значение ((LengthFromSeeds[SourcePointIndex] - LengthFromSeeds[SourceGraftTrunkRootPointIndex]) * InAttributes.Scale) + InAttributes.LengthFromRoot
```

<a id="sym-311053"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0d02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 559 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0d02(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [&]
560 Вызывает PointFacadeOut.SetBudLightDetected(TargetPointIndex + PointFacadeOutStartIndex, BudLightDetectedArrays[SourcePointIndex])
```

<a id="sym-311054"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0e02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 566 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0e02(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 566–594

```
565 Захват лямбды — [&]
567 Объявляет — const TArray<int>& BudDevelopmentValuesInGraftPoint = PointFacadeSourceGraft.GetBudDevelopment(SourcePointIndex);
568 Объявляет — const TArray<int>& BudDevelopmentValuesInAttachmentPoint = PointFacadeOut.GetBudDevelopment(InAttributes.PointIndex);
569 Объявляет — const int32 NumOfValuesInSource = BudDevelopmentValuesInGraftPoint.Num();
570 Объявляет — TArray<int> TransformedValues;
571 Вызывает TransformedValues.SetNum(NumOfValuesInSource)
572 Вызывает check(NumOfValuesInSource == 6)
575 Записывает в TransformedValues[0] значение BudDevelopmentValuesInGraftPoint[0] + BudDevelopmentValuesInAttachmentPoint[0]
579 Записывает в TransformedValues[1] значение BudDevelopmentValuesInGraftPoint[1]
582 Записывает в TransformedValues[2] значение BudDevelopmentValuesInGraftPoint[2] + BudDevelopmentValuesInAttachmentPoint[2]
585 Записывает в TransformedValues[3] значение 0
588 Записывает в TransformedValues[4] значение 0
591 Записывает в TransformedValues[5] значение TransformedValues[0]
593 Вызывает PointFacadeOut.SetBudDevelopment(TargetPointIndex + PointFacadeOutStartIndex, TransformedValues)
```

<a id="sym-311055"></a>

## FPVGrafter::SetGraft::__anon9560ef7a0f02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 598 · function

```
FPVGrafter::SetGraft::__anon9560ef7a0f02(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 598–603

```
597 Захват лямбды — [&]
599 Объявляет — const TArray<float>& BudHormoneLevelsInGraftPoint = PointFacadeSourceGraft.GetBudHormoneLevels(SourcePointIndex);
602 Вызывает PointFacadeOut.SetBudHormoneLevels(TargetPointIndex + PointFacadeOutStartIndex, BudHormoneLevelsInGraftPoint)
```

<a id="sym-311056"></a>

## FPVGrafter::SetGraft::__anon9560ef7a1002

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 607 · function

```
FPVGrafter::SetGraft::__anon9560ef7a1002(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 607–618

```
606 Захват лямбды — [&]
608 Объявляет — const TArray<FVector3f>& BudDirectionsInGraftPoint = PointFacadeSourceGraft.GetBudDirection(SourcePointIndex);
609 Объявляет — const int32 NumOfValues = BudDirectionsInGraftPoint.Num();
610 Объявляет — TArray<FVector3f> TransformedValues;
611 Вызывает TransformedValues.SetNum(NumOfValues)
613 Цикл — for (int32 j = 0; j < NumOfValues; ++j)
615   Записывает в TransformedValues[j] значение FVector3f(Transform.TransformVectorNoScale(FVector(BudDirectionsInGraftPoint[j])))
617 Вызывает PointFacadeOut.SetBudDirections(TargetPointIndex + PointFacadeOutStartIndex, TransformedValues)
```

<a id="sym-311057"></a>

## FPVGrafter::SetGraft::__anon9560ef7a1102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 626 · function

```
FPVGrafter::SetGraft::__anon9560ef7a1102(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 626–632

```
625 Захват лямбды — [&]
627 Объявляет — TArray<float> LateralMeristemValues = BudLateralMeristemArrays[SourcePointIndex];
628 Вызывает check(LateralMeristemValues.Num() > 0)
629 Обновляет LateralMeristemValues[0] операцией *= с ParentToGraftRootPointScaleRatio
630 Записывает в LateralMeristemValues[5] значение TransformedLFRs[TargetPointIndex]
631 Вызывает PointFacadeOut.SetBudLateralMeristem(TargetPointIndex + PointFacadeOutStartIndex, LateralMeristemValues)
```

<a id="sym-311058"></a>

## FPVGrafter::SetGraft::__anon9560ef7a1202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 652 · function

```
FPVGrafter::SetGraft::__anon9560ef7a1202(const int32 SourcePointIndex, const int32 TargetPointIndex)
```

Лямбда AST · строки 652–656

```
651 Захват лямбды — [&]
653 Объявляет — TArray<int> BudStatusInGraftPoint;
654 Вызывает PointFacadeSourceGraft.GetBudStatus(SourcePointIndex, BudStatusInGraftPoint)
655 Вызывает PointFacadeOut.SetBudStatus(TargetPointIndex + PointFacadeOutStartIndex, BudStatusInGraftPoint)
```

<a id="sym-311059"></a>

## FPVGrafter::RemoveFoliageDataIfPresent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 955 · function

```
bool FPVGrafter::RemoveFoliageDataIfPresent(FManagedArrayCollection & OutCollection)
```

AST · строки 955–977

```
957 Объявляет — bool bRemovedFoliageData = false;
958 Объявляет — PV::Facades::FBranchFacade BranchFacade(OutCollection);
960 Если (OutCollection.HasGroup(PV::GroupNames::FoliageNamesGroup) || OutCollection.HasGroup(PV::GroupNames::FoliageGroup))
962   Если (OutCollection.HasGroup(PV::GroupNames::FoliageNamesGroup))
963     Вызывает OutCollection.RemoveGroup(PV::GroupNames::FoliageNamesGroup)
965   Если (OutCollection.HasGroup(PV::GroupNames::FoliageGroup))
966     Вызывает OutCollection.RemoveGroup(PV::GroupNames::FoliageGroup)
968   Цикл — for (int32 i = 0; i < BranchFacade.GetElementCount(); ++i)
970     Вызывает BranchFacade.SetBranchFoliageIDs(i, {})
973   Записывает в bRemovedFoliageData значение true
976 Возвращает bRemovedFoliageData
```

<a id="sym-311060"></a>

## FPVGrafter::ExtractIndividualPlants

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 979 · function

```
TArray<FManagedArrayCollection> FPVGrafter::ExtractIndividualPlants(const FManagedArrayCollection & InCollection)
```

AST · строки 979–1015

```
981 Объявляет — const PV::Facades::FPlantFacade PlantFacadeSourceGraft(InCollection);
983 Объявляет — TArray<int32> PlantNumbersInGraft = PlantFacadeSourceGraft.GetPlantNumbers();
984 Объявляет — TArray<FManagedArrayCollection> IndividualPlants;
985 Если (PlantNumbersInGraft.Num() > 1)
987   Вызывает IndividualPlants.Reserve(PlantNumbersInGraft.Num())
988   Перебор — for (const int32 PlantNumber : PlantNumbersInGraft)
990     Объявляет — FManagedArrayCollection NewCollection;
991     Вызывает InCollection.CopyTo(&NewCollection)
992     Объявляет — PV::Facades::FBranchFacade BranchFacade(NewCollection);
993     Объявляет — TArray<int> BranchesToRemove;
994     Вызывает BranchesToRemove.Reserve(BranchFacade.GetElementCount())
995     Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
997       Объявляет — int32 PlantNumberOfBranch;
998       Вызывает BranchFacade.GetPlantNumber(BranchIndex, PlantNumberOfBranch)
999       Если (PlantNumberOfBranch != PlantNumber)
1001         Вызывает BranchesToRemove.Add(BranchIndex)
1005     Вызывает PV::Facades::FTreeFacade::RemoveBranches(BranchFacade, BranchesToRemove, NewCollection)
1006     Вызывает IndividualPlants.Add(NewCollection)
1009 Иначе
1011   Вызывает IndividualPlants.Add(InCollection)
1014 Возвращает IndividualPlants
```

<a id="sym-311061"></a>

## FPVGrafter::DistributeGraftWithHormoneBasedSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 1017 · function

```
void FPVGrafter::DistributeGraftWithHormoneBasedSettings(FManagedArrayCollection & OutCollection,TArray<FManagedArrayCollection> & SourceGraftCollections,const FHormoneSettings::FDistributionSettings & DistributionSettings,const FHormoneSettings::FPhyllotaxySettings & PhyllotaxySettings,const FHormoneSettings::FScaleSettings & ScaleSettings,const FHormoneSettings::FAxilSettings & AxilSettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,const bool bRecomputeLightDetected)
```

AST · строки 1017–1080

```
1029 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVGrafter::DistributeGraftWithHormoneBasedSettings)
1031 Если (!(DistributionSettings.InstanceSpacingRamp && ScaleSettings.ScaleRamp && AxilSettings.AxilAngleRamp))
1033   Завершает вызов без значения
1036 Объявляет — FRandomStream RandomStream;
1037 Вызывает RandomStream.Initialize(RandomSeed)
1041 Объявляет — PV::Facades::FBranchFacade BranchFacadeOut(OutCollection);
1042 Вызывает BranchFacadeOut.RecomputeBranchChildren()
1043 Вызывает BranchFacadeOut.RecomputeBranchParents()
1045 Объявляет — TArray<float> PScalesOverride;
1046 Если (DistributionConditions.IsActiveCondition(EPVDistributionCondition::Scale))
1048   Объявляет — auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(OutCollection);
1049   Объявляет — auto BudHormoneLevels = PV::FBudHormoneLevelsAttribute::GetAttribute(OutCollection);
1050   Записывает в PScalesOverride значение PV::HormoneDistributionHelper::RemapPScalesToEthyleneThreshold( PointScaleAttribute, BudHormoneLevels, DistributionSettings.EthyleneThreshold)
1056 Объявляет — const FNormalizedPointCaches NormalizedPointCaches = PVGrafter::BuildNormalizedPointCaches( OutCollection, DistributionConditions, MoveTemp(PScalesOverride));
1059 Объявляет — TArray<PV::DistributionHelper::FAttachmentPoint> AttachmentPoints;
1060 Вызывает ComputeHormoneBasedAttachmentPoints( OutCollection, NormalizedPointCaches, DistributionSettings, ScaleSettings, AxilSettings, PhyllotaxySettings, VectorSettings, RandomStream, 0.0f, AttachmentPoints)
1072 Вызывает PVGrafter::DistributeGrafts( OutCollection, SourceGraftCollections, AttachmentPoints, DistributionConditions, RandomStream, bRecomputeLightDetected )
```

<a id="sym-311062"></a>

## FPVGrafter::DistributeGraftWithParametricSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.cpp, строка 1082 · function

```
void FPVGrafter::DistributeGraftWithParametricSettings(FManagedArrayCollection & OutCollection,TArray<FManagedArrayCollection> & SourceGraftCollections,const FParametricSettings::FSpacingSettings & SpacingSettings,const FParametricSettings::FPhyllotaxySettings & PhyllotaxySettings,const FParametricSettings::FAngleSettings & AngleSettings,const FParametricSettings::FScaleSettings & ScaleSettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,const bool bRecomputeLightDetected)
```

AST · строки 1082–1137

```
1093 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PVGrafter::DistributeGraftWithParametricSettings)
1095 Объявляет — FRandomStream RandomStream;
1096 Вызывает RandomStream.Initialize(RandomSeed)
1098 Объявляет — TArray<float> PScalesOverride;
1099 Если (DistributionConditions.IsActiveCondition(EPVDistributionCondition::Scale))
1101   Объявляет — auto BranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(OutCollection);
1102   Объявляет — auto PointLengthFromRootAttribute = PV::FPointLengthFromRootAttribute::GetAttribute(OutCollection);
1103   Объявляет — auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(OutCollection);
1104   Записывает в PScalesOverride значение PV::ParametricDistributionHelper::RemapPScalesToGradientRange( BranchPointsAttribute, PointLengthFromRootAttribute, PointScaleAttribute, SpacingSettings.RelativeStart, SpacingSettings.RelativeEnd)
1112 Объявляет — const FNormalizedPointCaches NormalizedPointCaches = PVGrafter::BuildNormalizedPointCaches( OutCollection, DistributionConditions, MoveTemp(PScalesOverride));
1115 Объявляет — TArray<PV::DistributionHelper::FAttachmentPoint> AttachmentPoints;
1116 Вызывает ComputeAttachmentPoints( OutCollection, NormalizedPointCaches, SpacingSettings, PhyllotaxySettings, AngleSettings, ScaleSettings, VectorSettings, RandomSeed, 0.0f, AttachmentPoints )
1129 Вызывает PVGrafter::DistributeGrafts( OutCollection, SourceGraftCollections, AttachmentPoints, DistributionConditions, RandomStream, bRecomputeLightDetected )
```

<a id="sym-311063"></a>

## FPVGrafter::GetPointTransform

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 32 · prototype

```
FTransform FPVGrafter::GetPointTransform(const FVector3f AttachmentPoint,const FVector3f UpVector,const FVector3f NormalVector,const float Scale)
```

[Разбор связанной реализации](symbols-0312.md#sym-311043)

<a id="sym-311064"></a>

## FPVGrafter::RescaleBranchForGraftingOnTip

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 35 · prototype

```
void FPVGrafter::RescaleBranchForGraftingOnTip(FManagedArrayCollection & OutCollection,const int32 BranchIndex,const int32 BranchTipPointIndex,const float GraftTrunkLength)
```

[Разбор связанной реализации](symbols-0312.md#sym-311044)

<a id="sym-311065"></a>

## FPVGrafter::ForEachGraftPointExcludingRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 39 · prototype

```
void FPVGrafter::ForEachGraftPointExcludingRoot(const int32 NumPoints,const int32 RootIndex,Fn && Func)
```

[Разбор связанной реализации](symbols-0312.md#sym-311042)

<a id="sym-311066"></a>

## FPVGrafter::SetGraft

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 41 · prototype

```
void FPVGrafter::SetGraft(FManagedArrayCollection & OutCollection,const FManagedArrayCollection & SourceGraftCollection,const FPVGraftAttributes & InAttributes)
```

[Разбор связанной реализации](symbols-0312.md#sym-311046)

<a id="sym-311067"></a>

## FPVGrafter::RemoveFoliageDataIfPresent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 44 · prototype

```
bool FPVGrafter::RemoveFoliageDataIfPresent(FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311059)

<a id="sym-311068"></a>

## FPVGrafter::ExtractIndividualPlants

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 46 · prototype

```
TArray<FManagedArrayCollection> FPVGrafter::ExtractIndividualPlants(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311060)

<a id="sym-311069"></a>

## FPVGrafter::DistributeGraftWithHormoneBasedSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 48 · prototype

```
void FPVGrafter::DistributeGraftWithHormoneBasedSettings(FManagedArrayCollection & OutCollection,TArray<FManagedArrayCollection> & SourceGraftCollections,const FHormoneSettings::FDistributionSettings & DistributionSettings,const FHormoneSettings::FPhyllotaxySettings & PhyllotaxySettings,const FHormoneSettings::FScaleSettings & ScaleSettings,const FHormoneSettings::FAxilSettings & AxilSettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,const bool bRecomputeLightDetected)
```

[Разбор связанной реализации](symbols-0312.md#sym-311061)

<a id="sym-311070"></a>

## FPVGrafter::DistributeGraftWithParametricSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrafter.h, строка 60 · prototype

```
void FPVGrafter::DistributeGraftWithParametricSettings(FManagedArrayCollection & OutCollection,TArray<FManagedArrayCollection> & SourceGraftCollections,const FParametricSettings::FSpacingSettings & SpacingSettings,const FParametricSettings::FPhyllotaxySettings & PhyllotaxySettings,const FParametricSettings::FAngleSettings & AngleSettings,const FParametricSettings::FScaleSettings & ScaleSettings,const FPVDistributionVectorParams & VectorSettings,const FPVDistributionConditionParams & DistributionConditions,const int32 RandomSeed,const bool bRecomputeLightDetected)
```

[Разбор связанной реализации](symbols-0312.md#sym-311062)

<a id="sym-311071"></a>

## FPVGravity::GeneratePhototropicData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGravity.cpp, строка 10 · function

```
void FPVGravity::GeneratePhototropicData(const FPVGravityParams & InGravityParams,const PV::Facades::FBranchFacade & InBranchFacade,const PV::Facades::FPointFacade & InPointFacade,TArray<FVector3f> & OutPhototropicDirections)
```

AST · строки 10–50

```
13 Объявляет — FVector3f PrevVec = FVector3f::UpVector;
15 Вызывает OutPhototropicDirections.Init(PrevVec, InPointFacade.GetElementCount())
17 Цикл — for (int BranchIndex = 0; BranchIndex < InBranchFacade.GetElementCount(); BranchIndex++)
19   Объявляет — const TArray<int32>& BranchPoints = InBranchFacade.GetPoints(BranchIndex);
21   Цикл — for (int i = BranchPoints.Num() - 1; i > 0; i--)
23     Объявляет — const auto CurrentPointIndex = BranchPoints[i];
24     Объявляет — const TArray<FVector3f>& BudDirections = InPointFacade.GetBudDirection(CurrentPointIndex);
26     Если (BudDirections.Num() > PV::Facades::BudDirectionsLightSubOptimal)
28       Объявляет — const FVector3f& LightOptimal = BudDirections[PV::Facades::BudDirectionsLightOptimalIndex];
29       Объявляет — const FVector3f& LightSubOptimal = BudDirections[PV::Facades::BudDirectionsLightSubOptimal];
31       Объявляет — FVector3f PhototropicDirection = FMath::Lerp(LightOptimal, LightSubOptimal, InGravityParams.PhototropicBias);
32       Вызывает PhototropicDirection.Normalize()
34       Если (PhototropicDirection.Length() < 0.001)
36         Записывает в PhototropicDirection значение PrevVec
38       Иначе
40         Записывает в PrevVec значение PhototropicDirection
43       Если (OutPhototropicDirections.Num() > CurrentPointIndex)
45         Записывает в OutPhototropicDirections[CurrentPointIndex] значение PhototropicDirection
```

<a id="sym-311072"></a>

## FPVGravity::ApplyGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGravity.cpp, строка 52 · function

```
void FPVGravity::ApplyGravity(const FPVGravityParams & InGravityParams,FManagedArrayCollection & OutCollection)
```

AST · строки 52–74

```
54 Объявляет — const PV::Facades::FBranchFacade BranchFacade(OutCollection);
55 Объявляет — const PV::Facades::FPointFacade PointFacade(OutCollection);
56 Объявляет — const PV::Facades::FPlantFacade PlantFacade(OutCollection);
58 Если (!PointFacade.IsValid() || !BranchFacade.IsValid() || !PlantFacade.IsValid())
60   Завершает вызов без значения
63 Объявляет — TArray<FVector3f> OutPhototropicDirection;
65 Если (InGravityParams.Mode == EGravityMode::Phototropic)
67   Вызывает GeneratePhototropicData(InGravityParams, BranchFacade, PointFacade, OutPhototropicDirection)
70 Перебор — for (const int32 TrunkIndex : PlantFacade.GetTrunkIndices())
72   Вызывает ApplyGravity(TrunkIndex, InGravityParams, OutPhototropicDirection, OutCollection)
```

<a id="sym-311073"></a>

## FPVGravity::ApplyGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGravity.cpp, строка 80 · function

```
void FPVGravity::ApplyGravity(const int32 BranchIndex,const FPVGravityParams & GravitySettings,const TArray<FVector3f> & PhototropicDirections,FManagedArrayCollection & OutCollection,FQuat4f TotalDownForce,FVector3f PreviousPosition)
```

AST с фрагментами · строки 80–224

```
89 Вызывает PVE_OUTER_LOOP_DEBUG_CHECK(return)
91 Объявляет — const auto CalculateDownForce = [](const FVector3f InRelativeDirection, const int InPointIndex, const float InPScaleGradient, const FPVGravityParams& InGravityParams, const TArray<FVector3f>& InPhototropicDirections) -> FQuat4f { const FVector3f PhototropicDirection = InPhototropicDirections.Num() > InPointIndex ? InPhototropicDirections[InPointIndex] : FVector3f::UpVector; const FVector3f GravityDirection = InGravityParams.Mode == EGravityMode::Phototropic ? PhototropicDirection : InGravityParams.Direction; float YDot = 1.0f - FMath::Abs(FVector3f::DotProduct(InRelativeDirection, GravityDirection)); YDot = FMath::GetMappedRangeValueClamped(FVector2f(0, 1), FVector2f(FMath::Max(0.1f, 1 - InGravityParams.AngleCorrection), 1), YDot); const float GravityImpact = (InGravityParams.Gravity / 10.0f) * (1 - InPScaleGradient) * YDot; const FVector3f GravityForce = FMath::Lerp(InRelativeDirection, GravityDirection, GravityImpact).GetUnsafeNormal(); return FQuat4f::FindBetween(InRelativeDirection, GravityForce); };
113 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(OutCollection);
114 Объявляет — PV::Facades::FPointFacade PointFacade = PV::Facades::FPointFacade(OutCollection);
115 Объявляет — PV::Facades::FBudVectorsFacade BudVectorFacade = PV::Facades::FBudVectorsFacade(OutCollection);
117 Объявляет — const TManagedArray<float>& PointScales = PointFacade.GetPointScales();
118 Если (PointScales.Num() == 0)
120   Завершает вызов без значения
123 Объявляет — const float MinScale = *Algo::MinElement(PointScales);
124 Объявляет — const float MaxScale = *Algo::MaxElement(PointScales);
126 Объявляет — TManagedArray<FVector3f>& PointPositions = PointFacade.ModifyPositions();
127 Объявляет — TManagedArray<TArray<FVector3f>>& PointBudDirections = BudVectorFacade.ModifyBudDirections();
129 Объявляет — const TArray<int32>& CurrentBranchPoints = BranchFacade.GetPoints(BranchIndex);
130 Объявляет — const TArray<int32>& CurrentBranchChildren = BranchFacade.GetChildren(BranchIndex);
131 Объявляет — const TManagedArray<int32>& BranchNumbers = BranchFacade.GetBranchNumbers();
133 Объявляет — TArray<int32> ChildrenIndices;
134 Вызывает ChildrenIndices.Reserve(CurrentBranchChildren.Num())
135 Перебор — for (const int32 Child : CurrentBranchChildren)
137   Объявляет — const int32 ChildIndex = BranchNumbers.Find(Child);
139   Если (const int32 ParentIndex = BranchFacade.GetParentIndex(ChildIndex); ChildIndex != INDEX_NONE && ParentIndex == BranchIndex)
142     Вызывает ChildrenIndices.Add(ChildIndex)
146 Если (TotalDownForce == FQuat4f::Identity)
147   Операция — [[unlikely]] { PreviousPosition = PointPositions[CurrentBranchPoints[0]]; }
152 Цикл — for (int32 Index = 1; Index < CurrentBranchPoints.Num(); ++Index)
154   Объявляет — const int32 PointIndex = CurrentBranchPoints[Index];
155   Объявляет — const int32 PreviousPointIndex = CurrentBranchPoints[Index - 1];
157   Объявляет — FVector3f& Position = PointPositions[PointIndex];
158   Объявляет — const FVector3f& PivotPosition = PointPositions[PreviousPointIndex];
160   Объявляет — TArray<FVector3f>& CurrentBudDirections = PointBudDirections[PointIndex];
162   Объявляет — const float LengthFromRoot = PointFacade.GetLengthFromRoot(PointIndex);
163   Объявляет — const float PreviousLengthFromRoot = PointFacade.GetLengthFromRoot(PreviousPointIndex);
165   Объявляет — const FVector3f RelativeDirection = TotalDownForce * (Position - PreviousPosition);
166   Объявляет — const FVector3f Tangent = RelativeDirection.GetUnsafeNormal();
168   Объявляет — const FQuat4f DownForce = CalculateDownForce( Tangent, PointIndex, FMath::GetRangePct(MinScale, MaxScale, PointFacade.GetPointScale(PointIndex)), GravitySettings, PhototropicDirections );
175   Записывает в TotalDownForce значение DownForce * TotalDownForce
177   Вызывает PVE_LOOP_DEBUG_PARAMS_START()
178   Вызывает PVE_LOOP_DEBUG_POINT_PARAM("Pivot", PivotPosition)
179   Вызывает PVE_LOOP_DEBUG_DIRECTION_PARAM("Tangent", Position, Tangent)
180   Вызывает PVE_LOOP_DEBUG_DIRECTION_PARAM("Updated Relative Direction", Position, DownForce * RelativeDirection)
181   Вызывает PVE_LOOP_DEBUG_TEXT_PARAM("Length from Root", Position, FText::FromString(FString::Printf(TEXT("%.2f"), LengthFromRoot)))
182   Вызывает PVE_LOOP_DEBUG_VECTOR_PARAM("Offset", Position, PivotPosition + DownForce * RelativeDirection)
183   Вызывает PVE_LOOP_DEBUG_PARAMS_END()
185   Вызывает PVE_LOOP_DEBUG_STEP(return)
187   Записывает в PreviousPosition значение Position
188   Записывает в Position значение PivotPosition + DownForce * RelativeDirection
190   Перебор — for (const int32 ChildIndex : ChildrenIndices)
192     Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(ChildIndex);
193     Если (BranchPoints.Num() == 0)
195       Переходит к следующей итерации — continue;
198     Объявляет — const int32 FirstPointIndex = BranchPoints[0];
199     Если (const float ChildLengthFromRoot = PointFacade.GetLengthFromRoot(FirstPointIndex); ChildLengthFromRoot <= LengthFromRoot && ChildLengthFromRoot > PreviousLengthFromRoot)
201       Операция — [[unlikely]] { ApplyGravity( ChildIndex, GravitySettings, PhototropicDirections, OutCollection, TotalDownForce, PreviousPosition ); }
214   Цикл — for (int32 i = 0; i < CurrentBudDirections.Num(); ++i)
216     Если (i == PV::Facades::BudDirectionsLightOptimalIndex || i == PV::Facades::BudDirectionsLightSubOptimal)
218       Переходит к следующей итерации — continue;
221     Записывает в CurrentBudDirections[i] значение TotalDownForce * CurrentBudDirections[i]
```

<a id="sym-311074"></a>

## FPVGravity::ApplyGravity::__anon2e39ae350102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGravity.cpp, строка 94 · function

```
FQuat4f FPVGravity::ApplyGravity::__anon2e39ae350102(const FVector3f InRelativeDirection, const int InPointIndex, const float InPScaleGradient, const FPVGravityParams& InGravityParams, const TArray<FVector3f>& InPhototropicDirections)
```

Лямбда AST · строки 94–111

```
91 Захват лямбды — []
95 Объявляет — const FVector3f PhototropicDirection = InPhototropicDirections.Num() > InPointIndex ? InPhototropicDirections[InPointIndex] : FVector3f::UpVector;
99 Объявляет — const FVector3f GravityDirection = InGravityParams.Mode == EGravityMode::Phototropic ? PhototropicDirection : InGravityParams.Direction;
103 Объявляет — float YDot = 1.0f - FMath::Abs(FVector3f::DotProduct(InRelativeDirection, GravityDirection));
104 Записывает в YDot значение FMath::GetMappedRangeValueClamped(FVector2f(0, 1), FVector2f(FMath::Max(0.1f, 1 - InGravityParams.AngleCorrection), 1), YDot)
108 Объявляет — const float GravityImpact = (InGravityParams.Gravity / 10.0f) * (1 - InPScaleGradient) * YDot;
109 Объявляет — const FVector3f GravityForce = FMath::Lerp(InRelativeDirection, GravityDirection, GravityImpact).GetUnsafeNormal();
110 Возвращает FQuat4f::FindBetween(InRelativeDirection, GravityForce)
```

<a id="sym-311075"></a>

## FPVGravity::ApplyGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGravity.h, строка 49 · prototype

```
void FPVGravity::ApplyGravity(const FPVGravityParams & InGravityParams,FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311072)

<a id="sym-311076"></a>

## FPVGravity::GeneratePhototropicData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGravity.h, строка 53 · prototype

```
void FPVGravity::GeneratePhototropicData(const FPVGravityParams & InGravityParams,const PV::Facades::FBranchFacade & InBranchFacade,const PV::Facades::FPointFacade & InPointFacade,TArray<FVector3f> & OutPhototropicDirections)
```

[Разбор связанной реализации](symbols-0312.md#sym-311071)

<a id="sym-311077"></a>

## FPVGravity::ApplyGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGravity.h, строка 55 · prototype

```
void FPVGravity::ApplyGravity(const int32 BranchIndex,const FPVGravityParams & GravitySettings,const TArray<FVector3f> & PhototropicDirections,FManagedArrayCollection & OutCollection,FQuat4f TotalDownForce=FQuat4f::Identity,FVector3f PreviousPosition=FVector3f::ZeroVector)
```

[Разбор связанной реализации](symbols-0312.md#sym-311073)

<a id="sym-311078"></a>

## FPVGrowerParams::GetPhyllotaxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 38 · function

```
void FPVGrowerParams::GetPhyllotaxy(FPVGrowerPhyllotaxyParams & OutPhyllotaxy,int Generation) const
```

AST · строки 38–47

```
40 Если (Generation > 1 && !bBranchPhyllotaxySameAsTrunk)
42   Записывает в OutPhyllotaxy значение BranchPhyllotaxy
43   Завершает вызов без значения
46 Записывает в OutPhyllotaxy значение Phyllotaxy
```

<a id="sym-311079"></a>

## FPVGrowerParams::GetPhyllotaxyAngle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 49 · function

```
float FPVGrowerParams::GetPhyllotaxyAngle(const FPVGrowerPhyllotaxyParams & InPhyllotaxy) const
```

AST · строки 49–52

```
51 Возвращает InPhyllotaxy.Type == EPVGrowthPhyllotaxyType::Spiral ? FMath::DegreesToRadians((float)InPhyllotaxy.Formation + InPhyllotaxy.AdditionalAngle) : FMath::DegreesToRadians((float)PhyllotaxyTypeAngles[(int)InPhyllotaxy.Type] + InPhyllotaxy.AdditionalAngle)
```

<a id="sym-311080"></a>

## FPVGrowerParams::GetAuxin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 54 · function

```
void FPVGrowerParams::GetAuxin(FPVAuxinParams & OutAuxin,int Generation) const
```

AST · строки 54–63

```
56 Если (Generation > 1 && !bBranchAuxinConditionSameAsTrunk)
58   Записывает в OutAuxin значение BranchAuxin
59   Завершает вызов без значения
62 Записывает в OutAuxin значение Auxin
```

<a id="sym-311081"></a>

## FPVGrowerParams::GetPhototropism

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 65 · function

```
void FPVGrowerParams::GetPhototropism(FPVPhototropismParams & OutPhototropism,int Generation) const
```

AST · строки 65–74

```
67 Если (Generation > 1 && !bBranchPhototropismSameAsTrunk)
69   Записывает в OutPhototropism значение BranchPhototropism
70   Завершает вызов без значения
73 Записывает в OutPhototropism значение Phototropism
```

<a id="sym-311082"></a>

## FPVGrowerParams::GetDirectionalParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 76 · function

```
void FPVGrowerParams::GetDirectionalParams(FPVDirectionalParams & OutDirectional,int Generation) const
```

AST · строки 76–85

```
78 Если (Generation > 1 && !bBranchDirectionalSameAsTrunk)
80   Записывает в OutDirectional значение BranchDirectional
81   Завершает вызов без значения
84 Записывает в OutDirectional значение Directional
```

<a id="sym-311083"></a>

## FPVGrowerParams::GetBifurcation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 87 · function

```
void FPVGrowerParams::GetBifurcation(FPVGrowerBifurcationParams & OutBifurcation,int Generation) const
```

AST · строки 87–96

```
89 Если (Generation > 1 /*&& !bBranchPhyllotaxySameAsTrunk*/)
91   Записывает в OutBifurcation значение BranchBifurcation
92   Завершает вызов без значения
95 Записывает в OutBifurcation значение Bifurcation
```

<a id="sym-311084"></a>

## FPVGrower::Grow

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 98 · function

```
void FPVGrower::Grow(const FPVSeedPoint & SeedPoint,const FPVGrowerParams & InGrowerParams,FManagedArrayCollection & InCollection,bool bUseSplitPoints)
```

AST · строки 98–111

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::Grow)
101 Объявляет — TObjectPtr<UPVGrowerData> Skeleton = NewObject<UPVGrowerData>(GetTransientPackage(), UPVGrowerData::StaticClass(),FName("Skeleton"), RF_Public | RF_Transactional);
102 Вызывает InitializeGrowth(InGrowerParams, SeedPoint, Skeleton)
103 Вызывает IterateGrowthCycles(InGrowerParams, Skeleton)
104 Вызывает ConvertPointsToCentimeters(Skeleton)
105 Если (bUseSplitPoints)
107   Вызывает SplitBranchSourcePoints(Skeleton)
109 Вызывает FillCollection(InCollection, Skeleton, InGrowerParams)
```

<a id="sym-311085"></a>

## FPVGrower::Grow

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 113 · function

```
void FPVGrower::Grow(const FManagedArrayCollection & InCollection,const FPVGrowerParams & InGrowerParams,FManagedArrayCollection & Collection,bool bUseSplitPoints)
```

AST · строки 113–126

```
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::Grow)
116 Объявляет — TObjectPtr<UPVGrowerData> Skeleton = NewObject<UPVGrowerData>(GetTransientPackage(), UPVGrowerData::StaticClass(),FName("Skeleton"), RF_Public | RF_Transactional);
117 Вызывает InitializeGrowth(InCollection, Skeleton, InGrowerParams.AgeSenescence.bResetOnResumeGrowth, bUseSplitPoints)
118 Вызывает IterateGrowthCycles(InGrowerParams, Skeleton)
119 Вызывает ConvertPointsToCentimeters(Skeleton)
120 Если (bUseSplitPoints)
122   Вызывает SplitBranchSourcePoints(Skeleton)
124 Вызывает FillCollection(Collection, Skeleton, InGrowerParams)
```

<a id="sym-311086"></a>

## FPVGrower::FillCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 128 · function

```
void FPVGrower::FillCollection(FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,const FPVGrowerParams & GrowerParams)
```

AST · строки 128–307

```
130 Объявляет — PV::Facades::FPointFacade PointFacade = PV::Facades::FPointFacade(Collection);
131 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(Collection);
133 Объявляет — TArray<FVector3f> Points;
134 Объявляет — TArray<float> LengthFromRoots;
135 Объявляет — TArray<float> PointScales;
136 Объявляет — TArray<float> SeedPScales;
137 Объявляет — TArray<float> SeedPScaleRatios;
138 Объявляет — TArray<TArray<FVector3f>> BudDirections;
139 Объявляет — TArray<TArray<float>> BudHormoneLevels;
140 Объявляет — TArray<float> LengthFromSeeds;
141 Объявляет — TArray<int32> BudNumbers;
142 Объявляет — TArray<TArray<float>> BudLightDetected;
143 Объявляет — TArray<TArray<int32>> BudDevelopment;
144 Объявляет — TArray<TArray<int32>> BudStatus;
145 Объявляет — TArray<TArray<float>> BudLateralMeristem;
146 Объявляет — TArray<float> NjordPixelIndices;
148 Объявляет — int PointIndex = 0;
149 Перебор — for (auto Point : Skeleton->Points)
151   Вызывает Points.Add(FVector3f(Point->Position))
152   Вызывает LengthFromRoots.Add(Point->LengthFromRoot)
153   Вызывает PointScales.Add(Point->PScale)
154   Вызывает SeedPScales.Add(Point->SeedInfo.PScale)
155   Вызывает SeedPScaleRatios.Add(Point->SeedInfo.PScaleRatio)
156   Вызывает LengthFromSeeds.Add(Point->LengthFromRoot)
157   Вызывает BudNumbers.Add(Point->Bud.BudNumber)
159   Вызывает BudDirections.Add(Point->Bud.Direction.GetDataArray())
160   Вызывает BudHormoneLevels.Add(Point->Bud.HormoneLevels.GetDataArray())
161   Вызывает BudDevelopment.Add(Point->Bud.Development.GetDataArray())
162   Вызывает BudLightDetected.Add(Point->Bud.LightDetected.GetDataArray())
163   Вызывает BudStatus.Add(Point->Bud.Status.GetDataArray())
164   Вызывает BudLateralMeristem.Add(Point->Bud.LateralMeristem.GetDataArray())
165   Вызывает NjordPixelIndices.Add(PointIndex+1)
166   Операция — PointIndex++
169 Вызывает PointFacade.AddElements(Points.Num())
170 Вызывает PointFacade.FillPositions(Points)
171 Вызывает PointFacade.FillLFR(LengthFromRoots)
172 Вызывает PointFacade.FillPointScales(PointScales)
173 Вызывает PointFacade.FillBudDirections(BudDirections)
174 Вызывает PointFacade.FillBudStatus(BudStatus)
175 Вызывает PointFacade.FillBudLateralMeristem(BudLateralMeristem)
176 Вызывает PointFacade.FillBudHormoneLevels(BudHormoneLevels)
177 Вызывает PointFacade.FillLengthFromSeeds(LengthFromSeeds)
178 Вызывает PointFacade.FillBudNumbers(BudNumbers)
179 Вызывает PointFacade.FillBudLightDetected(BudLightDetected)
180 Вызывает PointFacade.FillBudDevelopment(BudDevelopment)
181 Вызывает PointFacade.FillSeedPScale(SeedPScales)
182 Вызывает PointFacade.FillSeedPScaleRatio(SeedPScaleRatios)
184 Объявляет — TArray<TArray<int32>> AllParents;
185 Объявляет — TArray<TArray<int32>> AllChildren;
186 Объявляет — TArray<TArray<int32>> AllPoints;
187 Объявляет — TArray<int32> BranchNumbers;
188 Объявляет — TArray<int32> BranchSourceBudNumbers;
189 Объявляет — TArray<int32> BranchHierarchyNumbers;
190 Объявляет — TArray<int32> BranchGenerationNumbers;
191 Объявляет — TArray<int32> BranchParentNumbers;
192 Объявляет — TArray<int32> PlantNumbers;
194 Перебор — for (auto Branch : Skeleton->Primitives)
196   Объявляет — TArray<int32> BranchPoints;
197   Перебор — for (auto Bud : Branch->BranchBuds)
199     Объявляет — const int BudIndex = Skeleton->GetPointIndex(Bud);
200     Если (BudIndex != INDEX_NONE)
202       Вызывает BranchPoints.Add(BudIndex)
204     Иначе
206       Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Invalid Bud found for branch number %i", Branch->BranchNumber)
210   Если (BranchPoints.Num() < 2)
212     Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Bud count for Branch number %i is < 2, excluding the branch from collection", Branch->BranchNumber)
213     Переходит к следующей итерации — continue;
215   Вызывает AllPoints.Add(BranchPoints)
218   Вызывает AllChildren.Add(Branch->Children)
219   Вызывает AllParents.Add(Branch->Parents)
220   Вызывает BranchNumbers.Add(Branch->BranchNumber)
221   Вызывает BranchSourceBudNumbers.Add(Branch->BranchSourceBudNumber)
222   Вызывает BranchGenerationNumbers.Add(Branch->Parents.Num())
223   Вызывает BranchHierarchyNumbers.Add(Branch->Parents.Num())
224   Вызывает BranchParentNumbers.Add(Branch->BranchParentNumber)
225   Вызывает PlantNumbers.Add(Branch->PlantNumber)
228 Вызывает BranchFacade.AddElements(AllParents.Num())
229 Вызывает BranchFacade.FillParents(AllParents)
230 Вызывает BranchFacade.FillChildren(AllChildren)
231 Вызывает BranchFacade.FillBranchPoints(AllPoints)
232 Вызывает BranchFacade.FillBranchNumbers(BranchNumbers)
233 Вызывает BranchFacade.FillBranchSourceBudNumber(BranchSourceBudNumbers)
234 Вызывает BranchFacade.FillBranchHierarchyNumber(BranchHierarchyNumbers)
236 Вызывает BranchFacade.FillBranchParentNumbers(BranchParentNumbers)
237 Вызывает BranchFacade.FillPlantNumbers(PlantNumbers)
239 Вызывает check(PointFacade.IsValid())
240 Вызывает check(BranchFacade.IsValid())
242 Объявляет — PV::Facades::FMetaInfoFacade MetaInfoFacade(Collection);
244 Объявляет — const TArray<float> LeafGrowthData = { GrowerParams.Foliage.EthyleneThreshold, GrowerParams.Foliage.StartScale, GrowerParams.Foliage.EndScale, static_cast<float>(GrowerParams.Foliage.Density), GrowerParams.Foliage.AbscisicAcid, GrowerParams.Foliage.EthyleneThreshold, GrowerParams.Foliage.AuxinRetention };
253 Вызывает MetaInfoFacade.SetLeafGrowth(LeafGrowthData)
255 Объявляет — const TArray<float> AbscissionSenescenseData = { GrowerParams.GravityParams.BranchWeightBreakThreshold, static_cast<float>(GrowerParams.AgeSenescence.SenescenceAge), static_cast<float>(GrowerParams.AgeSenescence.SenescenceMin), static_cast<float>(GrowerParams.AgeSenescence.SenescenceMax), GrowerParams.AgeSenescence.RetentionRadius, GrowerParams.LightSenescence.SenescenceThreshold, static_cast<float>(GrowerParams.LightSenescence.SenescenceMin), static_cast<float>(GrowerParams.LightSenescence.SenescenceMax), GrowerParams.LightSenescence.RetentionRadius };
266 Вызывает MetaInfoFacade.SetAbscissionSenescense(AbscissionSenescenseData)
268 Объявляет — const TArray<float> LateralElongationData = { GrowerParams.TrunkGrowth.IncrementalRadius, GrowerParams.TrunkGrowth.SeedScaleEffect, GrowerParams.TrunkGrowth.WhorledRadiusImpact, GrowerParams.GravityParams.CellDensity.GetLowerBoundValue(), GrowerParams.GravityParams.CellDensity.GetUpperBoundValue(), GrowerParams.GravityParams.TrunkReinforcement, GrowerParams.GravityParams.CellDevelopmentTime, GrowerParams.GravityParams.FoliageWeight, GrowerParams.GravityParams.InputReinforcement };
279 Вызывает MetaInfoFacade.SetLateralElongation(LateralElongationData)
283 Если (GrowerParams.FoliageMesh && Skeleton->LastLeafTransforms.Num() > 0)
285   Объявляет — const int32 NumLeaves = Skeleton->LastLeafTransforms.Num();
288   Объявляет — auto MeshPaths = PV::FLeafMeshPathAttribute::AddAttribute(Collection);
289   Вызывает Collection.AddElements(1, PV::GroupNames::LeafMetaGroup)
290   Записывает в MeshPaths[0] значение GrowerParams.FoliageMesh->GetPathName()
293   Объявляет — auto Positions = PV::FLeafPositionAttribute::AddAttribute(Collection);
294   Объявляет — auto Rotations = PV::FLeafRotationAttribute::AddAttribute(Collection);
295   Объявляет — auto Scales = PV::FLeafScaleAttribute::AddAttribute(Collection);
296   Вызывает Collection.AddElements(NumLeaves, PV::GroupNames::LeavesGroup)
298   Цикл — for (int32 i = 0; i < NumLeaves; ++i)
300     Объявляет — const FTransform& T = Skeleton->LastLeafTransforms[i].Transform;
301     Объявляет — const FQuat Q = T.GetRotation();
302     Записывает в Positions[i] значение FVector3f(T.GetLocation())
303     Записывает в Rotations[i] значение FVector4f(Q.X, Q.Y, Q.Z, Q.W)
304     Записывает в Scales[i] значение static_cast<float>(T.GetScale3D().X)
```

<a id="sym-311087"></a>

## FPVGrower::FillFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 309 · function

```
void FPVGrower::FillFromCollection(const FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,bool bAgeReset,bool bUseSplitPoints)
```

AST · строки 309–313

```
311 Вызывает FillPointsFromCollection(Collection, Skeleton, bAgeReset)
312 Вызывает FillBranchesFromCollection(Collection, Skeleton, bUseSplitPoints)
```

<a id="sym-311088"></a>

## FPVGrower::FillPointsFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 315 · function

```
void FPVGrower::FillPointsFromCollection(const FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,bool bAgeReset)
```

AST · строки 315–416

```
317 Объявляет — auto PointPositionAttribute = PV::FPointPositionAttribute::FindAttribute(Collection);
318 Объявляет — auto BudNumberAttribute = PV::FPointBudNumberAttribute::FindAttribute(Collection);
318 Операция — ;
319 Объявляет — auto BudStatusAttribute = PV::FBudStatusAttribute::FindAttribute(Collection);
320 Объявляет — auto BudDevelopmentAttribute = PV::FBudDevelopmentAttribute::FindAttribute(Collection);
321 Объявляет — auto BudHormoneLevelsAttribute = PV::FBudHormoneLevelsAttribute::FindAttribute(Collection);
322 Объявляет — auto BudDirectionAttribute = PV::FBudDirectionAttribute::FindAttribute(Collection);
323 Объявляет — auto BudLightDetectedAttribute = PV::FBudLightDetectedAttribute::FindAttribute(Collection);
324 Объявляет — auto BudLateralMeristemAttribute = PV::FBudLateralMeristemAttribute::FindAttribute(Collection);
325 Объявляет — auto PointLengthFromRootAttribute = PV::FPointLengthFromRootAttribute::FindAttribute(Collection);
326 Объявляет — auto PointScaleAttribute = PV::FPointScaleAttribute::FindAttribute(Collection);
327 Объявляет — auto PointSeedPScaleAttribute = PV::FPointSeedPScaleAttribute::FindAttribute(Collection);
328 Объявляет — auto PointSeedPScaleRatioAttribute = PV::FPointSeedPScaleRatioAttribute::FindAttribute(Collection);
330 Объявляет — auto BranchPointsAttribute = PV::FBranchPointsAttribute::FindAttribute(Collection);
331 Объявляет — auto BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::FindAttribute(Collection);
332 Объявляет — auto BranchNumberAttribute = PV::FBranchNumberAttribute::FindAttribute(Collection);
333 Объявляет — auto BranchChildrenAttribute = PV::FBranchChildrenAttribute::FindAttribute(Collection);
335 Если (!PV::ValidateAttributeCollection( PointPositionAttribute, BudNumberAttribute, BudStatusAttribute, BudDevelopmentAttribute, BudHormoneLevelsAttribute, BudDirectionAttribute, BudLightDetectedAttribute, BudLateralMeristemAttribute, PointLengthFromRootAttribute, PointScaleAttribute, PointSeedPScaleAttribute, PointSeedPScaleRatioAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchNumberAttribute, BranchChildrenAttribute ))
354   Завершает вызов без значения
357 Объявляет — const int32 NumPoints = PointPositionAttribute.Num();
359 Объявляет — TArray<float> LengthFromTunk;
360 Вызывает LengthFromTunk.SetNumZeroed(NumPoints)
361 Вызывает PV::AttributesHelper::ComputeLengthFromTrunk( { PointLengthFromRootAttribute, BudDevelopmentAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchNumberAttribute, BranchChildrenAttribute, }, LengthFromTunk )
373 Вызывает Skeleton->Points.Reserve(NumPoints)
375 Цикл — for (int32 i = 0; i < NumPoints; i++)
377   Объявляет — const int32 BudNumber = BudNumberAttribute[i];
379   Если (Skeleton->GetPointIndex(BudNumber) != INDEX_NONE)
381     Переходит к следующей итерации — continue;
384   Объявляет — UPVGrowerPoint* Point = NewObject<UPVGrowerPoint>(Skeleton,UPVGrowerPoint::StaticClass(),NAME_None, RF_Transactional);
386   Объявляет — FPVBud Bud;
387   Записывает в Bud.BudNumber значение BudNumber
389   Записывает в Skeleton->MaxBudNumber значение FMath::Max(BudNumber, Skeleton->MaxBudNumber)
391   Вызывает Bud.Development.SetData(BudDevelopmentAttribute[i].Array)
392   Если (bAgeReset)
394     Вызывает Bud.Development.ResetAge()
396   Вызывает Bud.Status.SetData(BudStatusAttribute[i].Array)
397   Вызывает Bud.HormoneLevels.SetData(BudHormoneLevelsAttribute[i].Array)
398   Вызывает Bud.Direction.SetData(BudDirectionAttribute[i].Array)
399   Вызывает Bud.LightDetected.SetData(BudLightDetectedAttribute[i].Array)
400   Вызывает Bud.LateralMeristem.SetData(BudLateralMeristemAttribute[i].Array)
402   Записывает в Point->Position значение FVector(PointPositionAttribute[i]) * 0.01f
403   Записывает в Point->LengthFromRoot значение PointLengthFromRootAttribute[i]
404   Записывает в Point->LengthFromTrunk значение LengthFromTunk[i]
405   Записывает в Point->PScale значение PointScaleAttribute[i] * 0.01f
407   Записывает в Point->Bud значение Bud
408   Записывает в Point->bInput значение true
410   Записывает в Point->SeedInfo.PScale значение PointSeedPScaleAttribute[i]
411   Записывает в Point->SeedInfo.PScaleRatio значение PointSeedPScaleRatioAttribute[i]
412   Записывает в Point->IgnoreGravityBreak значение 1.0
414   Вызывает Skeleton->AddPoint(Point, Bud.BudNumber)
```

<a id="sym-311089"></a>

## FPVGrower::FillBranchesFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 418 · function

```
void FPVGrower::FillBranchesFromCollection(const FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,bool bUseSplitPoints)
```

AST · строки 418–516

```
420 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(Collection);
422 Объявляет — const int32 NumBranches = BranchFacade.GetElementCount();
423 Вызывает Skeleton->Primitives.Reserve(NumBranches)
425 Объявляет — TArray<UPVGrowerPoint*> SplitPoints;
427 Объявляет — auto SwapSplitPointWithFusedPoint = [&SplitPoints, Skeleton](TArray<int32>& BranchPoints, int Index, int SourceBudNumber) { if (Index == 0) { UPVGrowerPoint* Point = Skeleton->GetPointFromIndex(BranchPoints[Index]); if (Point && Point->Bud.Status.Seed == 0) { SplitPoints.Add(Point); BranchPoints[Index] = Skeleton->GetPointIndex(SourceBudNumber); } } };
440 Цикл — for (int i=0; i< NumBranches; i++)
442   Объявляет — UPVGrowerPrimitive* Primitive = NewObject<UPVGrowerPrimitive>(Skeleton,UPVGrowerPrimitive::StaticClass(),NAME_None, RF_Transactional);
444   Объявляет — TArray<int32> BranchPoints;
445   Вызывает BranchFacade.GetBranchPoints(i, BranchPoints)
447   Объявляет — int32 BranchSourceBudNumber;
448   Вызывает BranchFacade.GetBranchSourceBudNumber(i, BranchSourceBudNumber)
449   Записывает в Primitive->BranchSourceBudNumber значение BranchSourceBudNumber
451   Цикл — for (int j=0; j< BranchPoints.Num(); j++)
453     Если (bUseSplitPoints)
455       Вызывает SwapSplitPointWithFusedPoint(BranchPoints, j, BranchSourceBudNumber)
458     Объявляет — UPVGrowerPoint* Point = Skeleton->GetPointFromIndex(BranchPoints[j]);
459     Если (Point)
461       Записывает в Point->Primitive значение Primitive
462       Вызывает Primitive->AddBranchBud(Point)
464       Если (BranchPoints.IsValidIndex(j + 1))
466         Объявляет — UPVGrowerPoint* NextPoint = Skeleton->GetPointFromIndex(BranchPoints[j + 1]);
467         Если (NextPoint)
469           Вызывает Point->Neighbors.AddUnique(NextPoint)
470           Вызывает NextPoint->Neighbors.AddUnique(Point)
474     Иначе
476       Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Point Not found for index %i", BranchPoints[j])
480   Объявляет — TArray<int32> BranchParents;
481   Вызывает BranchFacade.GetParents(i, BranchParents)
482   Записывает в Primitive->Parents значение BranchParents
484   Объявляет — TArray<int32> BranchChildren;
485   Вызывает BranchFacade.GetChildren(i, BranchChildren)
486   Записывает в Primitive->Children значение BranchChildren
488   Объявляет — int32 BranchNumber = BranchFacade.GetBranchNumber(i);
489   Записывает в Primitive->BranchNumber значение BranchNumber
490   Записывает в Skeleton->MaxBranchNumber значение FMath::Max(BranchNumber, Skeleton->MaxBranchNumber)
492   Объявляет — int32 BranchParentNumber;
493   Вызывает BranchFacade.GetBranchParentNumber(i, BranchParentNumber)
494   Записывает в Primitive->BranchParentNumber значение BranchParentNumber
496   Объявляет — int32 BranchHierarchyNumber;
497   Вызывает BranchFacade.GetBranchHierarchyNumber(i, BranchHierarchyNumber)
499   Объявляет — int32 BranchPlantNumber;
500   Вызывает BranchFacade.GetPlantNumber(i, BranchPlantNumber)
501   Записывает в Primitive->PlantNumber значение BranchPlantNumber
503   Вызывает Skeleton->AddPrimitive(Primitive, BranchNumber)
506 Если (bUseSplitPoints)
508   Перебор — for (UPVGrowerPoint* Point : SplitPoints)
510     Если (Point)
512       Вызывает Skeleton->RemovePoint(Point)
```

<a id="sym-311090"></a>

## FPVGrower::FillBranchesFromCollection::__anon381b59650102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 428 · function

```
FPVGrower::FillBranchesFromCollection::__anon381b59650102(TArray<int32>& BranchPoints, int Index, int SourceBudNumber)
```

Лямбда AST · строки 428–438

```
427 Захват лямбды — [&SplitPoints, Skeleton]
429 Если (Index == 0)
431   Объявляет — UPVGrowerPoint* Point = Skeleton->GetPointFromIndex(BranchPoints[Index]);
432   Если (Point && Point->Bud.Status.Seed == 0)
434     Вызывает SplitPoints.Add(Point)
435     Записывает в BranchPoints[Index] значение Skeleton->GetPointIndex(SourceBudNumber)
```

<a id="sym-311091"></a>

## FPVGrower::RandomValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 518 · function

```
float FPVGrower::RandomValue(uint32 Seed)
```

AST · строки 518–522

```
520 Объявляет — std::mt19937 RandomSeedEngine(Seed);
521 Возвращает (RandomSeedEngine() >> 8) * (1.0f / 16777216.0f)
```

<a id="sym-311092"></a>

## FPVGrower::InitializeGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 524 · function

```
void FPVGrower::InitializeGrowth(const FPVGrowerParams & InGrowerParams,const FPVSeedPoint & SeedPoint,UPVGrowerData * Skeleton)
```

AST · строки 524–542

```
526 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::InitializeGrowth)
527 Вызывает check(Skeleton)
528 Вызывает Skeleton->Points.Empty()
529 Вызывает Skeleton->Primitives.Empty()
531 Записывает в Skeleton->MaxBranchNumber значение 0
532 Записывает в Skeleton->MaxBudNumber значение 0
534 Объявляет — UPVGrowerPoint* Point = std::move(InitializePointFromSeed(SeedPoint, Skeleton, InGrowerParams));
535 Объявляет — UPVGrowerPrimitive* Primitive = std::move(InitializePrimitiveFromSeed(SeedPoint, Skeleton));
537 Вызывает Skeleton->AddPrimitive(Primitive)
538 Вызывает Skeleton->AddPoint(Point, Primitive)
539 Записывает в Skeleton->MinLengthFromRoot значение SeedPoint.LengthFromRoot
```

<a id="sym-311093"></a>

## FPVGrower::InitializeGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 544 · function

```
void FPVGrower::InitializeGrowth(const FManagedArrayCollection & InCollection,UPVGrowerData * Skeleton,bool bAgeReset,bool bUseSplitPoints)
```

AST · строки 544–586

```
546 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::InitializeGrowth)
547 Вызывает check(Skeleton)
552 Объявляет — const int32 MaxBudAge = PV::AttributesHelper::GetMaxBudAge(PV::FBudDevelopmentAttribute::FindAttribute(InCollection));
553 Если (MaxBudAge > 0)
555   Записывает в Skeleton->InputCycleOffset значение MaxBudAge
558 Вызывает FillFromCollection(InCollection, Skeleton, bAgeReset, bUseSplitPoints)
564 Объявляет — const auto Positions = PV::FLeafPositionAttribute::FindAttribute(InCollection);
565 Объявляет — const auto Rotations = PV::FLeafRotationAttribute::FindAttribute(InCollection);
566 Объявляет — const auto Scales = PV::FLeafScaleAttribute::FindAttribute(InCollection);
568 Если (PV::ValidateAttributeCollection(Positions, Rotations, Scales))
570   Объявляет — const int32 NumLeaves = Positions.Num();
571   Если (NumLeaves > 0 && Rotations.Num() == NumLeaves && Scales.Num() == NumLeaves)
573     Вызывает Skeleton->LastLeafTransforms.Reserve(NumLeaves)
574     Цикл — for (int32 i = 0; i < NumLeaves; ++i)
576       Объявляет — const FVector4f R = Rotations[i];
577       Объявляет — const float S = Scales[i];
578       Объявляет — FPVLeafTransform& Leaf = Skeleton->LastLeafTransforms.AddDefaulted_GetRef();
579       Записывает в Leaf.Transform значение FTransform( FQuat(R.X, R.Y, R.Z, R.W), FVector(Positions[i]), FVector(S, S, S))
```

<a id="sym-311094"></a>

## FPVGrower::IterateGrowthCycles

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 588 · function

```
void FPVGrower::IterateGrowthCycles(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton)
```

AST · строки 588–599

```
590 Объявляет — FPVColliderMeshData ColliderMeshData;
591 Вызывает FPVLightDetection::BuildPVCollisionData(InGrowerParams.ColliderSettings, ColliderMeshData)
593 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::IterateGrowthCycles)
595 Цикл — for (uint32 Cycle = 0; Cycle < InGrowerParams.GrowthCycles; Cycle++)
597   Вызывает ExecuteGrowthCycle(InGrowerParams, Skeleton, Cycle, ColliderMeshData)
```

<a id="sym-311095"></a>

## FPVGrower::PrintPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 601 · function

```
void FPVGrower::PrintPoints(UPVGrowerData * Skeleton)
```

AST · строки 601–607

```
603 Перебор — for (auto Point : Skeleton->Points)
605   Вызывает UE_LOGF(LogTemp, Log, "Position %ls", *Point->Position.ToString())
```

<a id="sym-311096"></a>

## FPVGrower::ConvertPointsToCentimeters

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 609 · function

```
void FPVGrower::ConvertPointsToCentimeters(UPVGrowerData * Skeleton)
```

AST · строки 609–616

```
611 Перебор — for (auto Point : Skeleton->Points)
613   Обновляет Point->Position операцией *= с 100
614   Записывает в Point->PScale значение Point->Bud.LateralMeristem.LateralMeristem * 100
```

<a id="sym-311097"></a>

## FPVGrower::SplitBranchSourcePoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 618 · function

```
void FPVGrower::SplitBranchSourcePoints(UPVGrowerData * Skeleton)
```

AST · строки 618–637

```
620 Перебор — for (auto Primitive : Skeleton->Primitives)
622   Если (Primitive->BranchBuds.IsValidIndex(0))
624     Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(Primitive->BranchBuds[0]);
625     Если (Point)
627       Если (Point->Bud.Status.Seed != 1)
629         Объявляет — UPVGrowerPoint* SplitPoint = DuplicateObject<UPVGrowerPoint>(Point, Skeleton);
630         Записывает в SplitPoint->Bud значение Point->Bud
631         Вызывает Skeleton->AddPoint(SplitPoint, Primitive, false)
632         Записывает в Primitive->BranchBuds[0] значение Skeleton->MaxBudNumber
```

<a id="sym-311098"></a>

## FPVGrower::InitializePointFromSeed

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 639 · function

```
UPVGrowerPoint * FPVGrower::InitializePointFromSeed(const FPVSeedPoint & SeedPoint,UPVGrowerData * Skeleton,const FPVGrowerParams & InGrowerParams)
```

AST · строки 639–684

```
641 Объявляет — UPVGrowerPoint* Point = NewObject<UPVGrowerPoint>(Skeleton,UPVGrowerPoint::StaticClass(),NAME_None, RF_Transactional);
642 Объявляет — FPVBud& Bud = Point->Bud;
643 Записывает в Bud.Direction значение { SeedPoint.ApicalDirection, SeedPoint.AxillaryDirection, SeedPoint.ApicalDirection, SeedPoint.ApicalDirection, SeedPoint.ApicalDirection, SeedPoint.UpVector }
653 Записывает в Bud.LateralMeristem значение {0,1,0,0,0,SeedPoint.LengthFromRoot,0}
654 Записывает в Bud.BudNumber значение 1
656 Записывает в Bud.Status значение FPVBudStatus{1,0,0,1,1,0,0,0,0,0}
657 Записывает в Bud.HormoneLevels значение FPVBudHormoneLevels{1,1, InGrowerParams.Auxin.RadicalAuxin,0,0 }
658 Записывает в Bud.LightDetected значение {0,0,0,0}
659 Записывает в Bud.Development значение { 1,0,0,0,0,1}
661 Объявляет — FPVSeedInfo SeedInfo { SeedPoint.SeedPScale, SeedPoint.SeedPScaleRatio, SeedPoint.SeedType, SeedPoint.SeedGeneration, SeedPoint.PlantNumber, SeedPoint.SeedBranchParentNumber, SeedPoint.SeedMaxBranchNumber, SeedPoint.SeedBranchSourceBudNumber, SeedPoint.SeedMaxBudNumber, };
673 Записывает в Point->SeedInfo значение SeedInfo
676 Объявляет — FPVGrowerPhyllotaxyParams PhyllotaxyLocal;
677 Вызывает InGrowerParams.GetPhyllotaxy(PhyllotaxyLocal, 1)
679 Объявляет — FMatrix RotationMatrix = FQuat(Bud.Direction.Apical.GetSafeNormal(),FMath::DegreesToRadians(PhyllotaxyLocal.Offset)).ToMatrix();
680 Записывает в Bud.Direction.Axillary значение RotationMatrix.TransformVector(Bud.Direction.Axillary)
681 Записывает в Bud.Direction.UpVector значение RotationMatrix.TransformVector(Bud.Direction.UpVector)
683 Возвращает Point
```

<a id="sym-311099"></a>

## FPVGrower::InitializePrimitiveFromSeed

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 686 · function

```
UPVGrowerPrimitive * FPVGrower::InitializePrimitiveFromSeed(const FPVSeedPoint & SeedPoint,UPVGrowerData * Skeleton)
```

AST · строки 686–696

```
688 Объявляет — UPVGrowerPrimitive* Primitive = NewObject<UPVGrowerPrimitive>(Skeleton,UPVGrowerPrimitive::StaticClass(),NAME_None, RF_Transactional);
689 Записывает в Primitive->BranchNumber значение SeedPoint.BranchNumber
690 Записывает в Primitive->PlantNumber значение SeedPoint.PlantNumber
691 Записывает в Primitive->BranchParentNumber значение 0
692 Записывает в Primitive->BranchSourceBudNumber значение 1
693 Записывает в Primitive->Parents значение {0}
695 Возвращает Primitive
```

<a id="sym-311100"></a>

## FPVGrower::ExecuteGrowthCycle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 698 · function

```
void FPVGrower::ExecuteGrowthCycle(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,const int InCycle,const FPVColliderMeshData & InColliderMeshData)
```

AST · строки 698–722

```
700 Объявляет — const FString GrowthCycleScopeName = FString::Printf(TEXT("PV::Grower::ExecuteGrowthCycle [%d]"), InCycle);
701 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*GrowthCycleScopeName)
702 Вызывает UpdateAge(Skeleton)
708 Вызывает DetectLight(Skeleton, InColliderMeshData, InGrowerParams.CachedLeafMeshGeometry, Skeleton->LastLeafTransforms, InCycle)
710 Если (InGrowerParams.bSenescence)
712   Вызывает AbscissionSenescence(InGrowerParams, Skeleton, InCycle)
714 Вызывает CreateSprout(InGrowerParams, Skeleton, InCycle)
718 Если (InGrowerParams.CachedLeafMeshGeometry.IsValid())
720   Вызывает GenerateLeaves(InGrowerParams, Skeleton, InCycle, Skeleton->LastLeafTransforms)
```

<a id="sym-311101"></a>

## FPVGrower::UpdateAge

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 724 · function

```
void FPVGrower::UpdateAge(UPVGrowerData * Skeleton)
```

AST · строки 724–732

```
726 Перебор — for(auto Point : Skeleton->Points)
728   Объявляет — const FPVBudStatus& Status = Point->Bud.Status;
729   Записывает в Point->Bud.Development.BudAge значение Point->Bud.Development.BudAge + 1
730   Записывает в Point->Bud.Development.BranchAge значение Point->Bud.Development.BranchAge + 1
```

<a id="sym-311102"></a>

## FPVGrower::DetectLight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 734 · function

```
void FPVGrower::DetectLight(UPVGrowerData * Skeleton,const FPVColliderMeshData & StaticColliderData,const FPVLeafMeshGeometry & LeafGeometry,const TArray<FPVLeafTransform> & LeafTransforms,int32 InCycle)
```

AST · строки 734–753

```
737 Объявляет — const FString DetectLightScopeName = FString::Printf(TEXT("PV::Grower::DetectLight [%d]"), InCycle);
738 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*DetectLightScopeName)
742 Объявляет — FPVColliderMeshData CombinedData = StaticColliderData;
743 Вызывает FPVLightDetection::BuildPVLeafInstanceData(LeafGeometry, LeafTransforms, CombinedData)
745 Объявляет — TArray<FPVPointLightVectorData> PointLightData = FPVLightDetection::ExecuteLightDetection( FPVLightDetection::BuildPVCollisionDataSkeleton(Skeleton), FPVLightDetection::BuildPVRayOriginData(Skeleton), CombinedData);
749 Если (!PointLightData.IsEmpty())
751   Вызывает ProcessPointLightData(Skeleton, PointLightData)
```

<a id="sym-311103"></a>

## FPVGrower::GenerateLeaves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 755 · function

```
void FPVGrower::GenerateLeaves(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,int32 Cycle,TArray<FPVLeafTransform> & OutLeafTransforms)
```

AST · строки 755–997

```
757 Вызывает OutLeafTransforms.Empty()
759 Объявляет — const FPVFoliageParams& LeafGrowth = InGrowerParams.Foliage;
766 Объявляет — const float MaxAge = 100.0f * LeafGrowth.DevelopmentTime + 1.0f;
767 Объявляет — const float EffectiveCycle = (float)Cycle + (float)Skeleton->InputCycleOffset;
768 Объявляет — const float SaplingAge = FMath::Clamp(FMath::GetRangePct(0.0f, MaxAge, EffectiveCycle), 0.0f, 1.0f);
770 Перебор — for (UPVGrowerPrimitive* Primitive : Skeleton->Primitives)
772   Если (Primitive->BranchBuds.Num() < 2)
772     Переходит к следующей итерации — continue;
774   Объявляет — UPVGrowerPoint* SourcePoint = Skeleton->GetPoint(Primitive->BranchBuds[0]);
776   Объявляет — int Generation = 1;
778   Если (SourcePoint)
780     Записывает в Generation значение SourcePoint->Bud.Development.Generation
783   Объявляет — FPVGrowerPhyllotaxyParams LeafPhyllotaxy = InGrowerParams.LeafPhyllotaxy;
785   Если (InGrowerParams.bLeafPhyllotaxySameAsBranch)
787     Если (InGrowerParams.bBranchPhyllotaxySameAsTrunk)
789       Записывает в LeafPhyllotaxy значение InGrowerParams.Phyllotaxy
791     Иначе
793       Записывает в LeafPhyllotaxy значение InGrowerParams.BranchPhyllotaxy
798   Объявляет — const float PhyllotaxyAngleRad = InGrowerParams.GetPhyllotaxyAngle(LeafPhyllotaxy);
799   Объявляет — const float AxilAngleRad = FMath::DegreesToRadians(LeafPhyllotaxy.AxilAngle);
800   Объявляет — const float OffsetRad = FMath::DegreesToRadians(LeafPhyllotaxy.Offset);
802   Объявляет — const float FlattenRad = FMath::DegreesToRadians(LeafPhyllotaxy.Flatten * 90.0f);
803   Объявляет — const uint32 MinBuds = GetPhyllotaxyMin(LeafPhyllotaxy);
804   Объявляет — const uint32 MaxBuds = GetPhyllotaxyMax(LeafPhyllotaxy);
806   Объявляет — const int32 BranchNumber = Primitive->BranchNumber;
809   Объявляет — TArray<UPVGrowerPoint*> BranchPoints;
810   Вызывает BranchPoints.Reserve(Primitive->BranchBuds.Num())
811   Перебор — for (const int32 BudNum : Primitive->BranchBuds)
813     Если (UPVGrowerPoint* Pt = Skeleton->GetPoint(BudNum))
814       Вызывает BranchPoints.Add(Pt)
816   Если (BranchPoints.Num() < 2)
816     Переходит к следующей итерации — continue;
819   Операция — struct FLeafPointData { float Ethylene; float PScale; bool bTriggered; FVector Apical; FVector Axillary; FVector Up; FVector Pos; // cm (light-detection space) }
829   Объявляет — TArray<FLeafPointData> PointData;
830   Вызывает PointData.Reserve(BranchPoints.Num())
832   Цикл — for (int32 i = BranchPoints.Num() - 1; i >= 0; --i)
834     Объявляет — const UPVGrowerPoint* Pt = BranchPoints[i];
835     Объявляет — float Ethylene = Pt->Bud.HormoneLevels.Ethylene;
836     Объявляет — const float Auxin = Pt->Bud.HormoneLevels.Apical;
837     Объявляет — const float LeafRet = FMath::Lerp(Ethylene, 0.0f, Auxin);
838     Записывает в Ethylene значение FMath::Lerp(Ethylene, LeafRet, LeafGrowth.AuxinRetention)
841     Если (PointData.Num() > 0 && Ethylene > LeafGrowth.EthyleneThreshold && PointData.Last().Ethylene > LeafGrowth.EthyleneThreshold)
845       Выходит из ближайшего цикла или switch — break;
848     Объявляет — const float T = FMath::Clamp(FMath::GetRangePct(0.0f, LeafGrowth.EthyleneThreshold, Ethylene), 0.0f, 1.0f);
849     Объявляет — const float PScale = FMath::Lerp(LeafGrowth.StartScale * SaplingAge, LeafGrowth.EndScale * SaplingAge, T);
851     Объявляет — FLeafPointData Data;
852     Записывает в Data.Ethylene значение Ethylene
853     Записывает в Data.PScale значение PScale
854     Записывает в Data.bTriggered значение (Pt->Bud.Status.Triggered > 0)
855     Записывает в Data.Apical значение Pt->Bud.Direction.Apical
856     Записывает в Data.Axillary значение Pt->Bud.Direction.Axillary
857     Записывает в Data.Up значение Pt->Bud.Direction.UpVector
858     Записывает в Data.Pos значение Pt->Position * 100.0
859     Вызывает PointData.Add(Data)
863   Вызывает Algo::Reverse(PointData)
864   Если (PointData.Num() < 2)
864     Переходит к следующей итерации — continue;
867   Объявляет — TArray<FLeafPointData> Resampled;
868   Объявляет — const int32 Density = FMath::Max(LeafGrowth.Density, 1);
870   Если (Density == 1)
872     Цикл — for (int32 i = 1; i < PointData.Num(); ++i)
874       Если (!PointData[i].bTriggered)
875         Вызывает Resampled.Add(PointData[i])
878   Иначе
880     Цикл — for (int32 i = 1; i < PointData.Num(); ++i)
882       Цикл — for (int32 j = 0; j < Density; ++j)
884         Объявляет — const float Blend = (float)j / (float)(Density - 1);
885         Объявляет — const float BlendEth = FMath::Lerp(PointData[i-1].Ethylene, PointData[i].Ethylene, Blend);
886         Если (BlendEth > LeafGrowth.EthyleneThreshold)
886           Переходит к следующей итерации — continue;
888         Объявляет — const float BlendTriggered = FMath::Lerp( PointData[i-1].bTriggered ? 1.f : 0.f, PointData[i].bTriggered ? 1.f : 0.f, Blend);
891         Если (BlendTriggered > 0.8f)
891           Переходит к следующей итерации — continue;
893         Объявляет — FLeafPointData R;
894         Записывает в R.Ethylene значение BlendEth
895         Записывает в R.PScale значение FMath::Lerp(PointData[i-1].PScale, PointData[i].PScale, Blend)
896         Записывает в R.bTriggered значение false
897         Записывает в R.Apical значение FMath::Lerp(PointData[i-1].Apical, PointData[i].Apical, Blend).GetSafeNormal()
898         Записывает в R.Axillary значение FMath::Lerp(PointData[i-1].Axillary, PointData[i].Axillary, Blend).GetSafeNormal()
900         Записывает в R.Up значение FMath::Lerp(PointData[i-1].Axillary, PointData[i].Up, Blend).GetSafeNormal()
901         Записывает в R.Pos значение FMath::Lerp(PointData[i-1].Pos, PointData[i].Pos, Blend)
902         Вызывает Resampled.Add(R)
906   Если (Resampled.Num() == 0)
906     Переходит к следующей итерации — continue;
910   Объявляет — const FVector InitApical = Resampled[0].Apical.GetSafeNormal();
911   Объявляет — const FVector InitUp = Resampled[0].Up.GetSafeNormal();
913   Объявляет — FVector CurrAxillary = LeafPhyllotaxy.bReset ? FVector::CrossProduct(InitApical, InitUp).GetSafeNormal() : Resampled[0].Axillary.GetSafeNormal();
917   Если (FMath::Abs(OffsetRad) > 0.01f)
918     Записывает в CurrAxillary значение FQuat(InitApical, OffsetRad).RotateVector(CurrAxillary)
920   Цикл — for (int32 i = 0; i < Resampled.Num(); ++i)
922     Объявляет — const FVector Apical = Resampled[i].Apical.GetSafeNormal();
925     Объявляет — FVector AxillaryCurr = FQuat(InitApical, PhyllotaxyAngleRad * i).RotateVector(CurrAxillary);
928     Записывает в AxillaryCurr значение FQuat::FindBetweenNormals(InitApical, Apical).RotateVector(AxillaryCurr)
929     Вызывает AxillaryCurr.Normalize()
931     Записывает в Resampled[i].Axillary значение AxillaryCurr
936   Объявляет — int32 LeafIdx = 0;
938   Цикл — for (int32 i = 0; i < Resampled.Num(); ++i)
940     Объявляет — const FLeafPointData& Data = Resampled[i];
941     Если (Data.PScale <= SMALL_NUMBER)
941       Переходит к следующей итерации — continue;
943     Объявляет — const FVector Apical = Data.Apical.GetSafeNormal();
944     Объявляет — const FVector Axillary = Data.Axillary.GetSafeNormal();
945     Объявляет — const FVector Up = Data.Up.GetSafeNormal();
946     Объявляет — const FVector CrossVec = FVector::CrossProduct(Apical, Up);
950     Объявляет — const uint32 LeafSeedHash = HashCombine(HashCombine(GetTypeHash(BranchNumber), GetTypeHash(i)), GetTypeHash(InGrowerParams.RandomSeed));
951     Объявляет — const int32 NumLeaves = FMath::Max( FMath::RoundToInt(FMath::Lerp((float)MinBuds, (float)MaxBuds, RandomValue(LeafSeedHash))), (int32)MinBuds);
953     Объявляет — const float AxillaryDegRad = FMath::DegreesToRadians(360.0f / (float)NumLeaves);
955     Цикл — for (int32 j = 0; j < NumLeaves; ++j)
958       Если (RandomValue((uint32)(LeafIdx + BranchNumber + InGrowerParams.RandomSeed + 276)) < LeafGrowth.AbscisicAcid)
960         Операция — ++LeafIdx
961         Переходит к следующей итерации — continue;
963       Операция — ++LeafIdx
966       Объявляет — FVector AxillaryCurr = FQuat(Apical, AxillaryDegRad * j).RotateVector(Axillary).GetSafeNormal();
969       Объявляет — const FVector AxilAxis = FVector::CrossProduct(AxillaryCurr, Apical).GetSafeNormal();
972       Объявляет — FVector ApicalCurr = FQuat(AxilAxis, -AxilAngleRad).RotateVector(Apical).GetSafeNormal();
976       Объявляет — FVector UpCurr = (LeafPhyllotaxy.Flatten < 0.001f) ? FVector::CrossProduct(AxilAxis, ApicalCurr).GetSafeNormal() : Up;
981       Если (FlattenRad > 0.001f)
983         Объявляет — float FlattenDot = FVector::DotProduct(AxillaryCurr, Up);
984         Если (FVector::DotProduct(AxillaryCurr, CrossVec) < 0.f)
984           Записывает в FlattenDot значение -FlattenDot
985         Объявляет — const FQuat FlattenQuat(Apical, FlattenRad * FlattenDot);
986         Записывает в ApicalCurr значение FlattenQuat.RotateVector(ApicalCurr).GetSafeNormal()
987         Записывает в UpCurr значение FlattenQuat.RotateVector(UpCurr).GetSafeNormal()
992       Объявляет — const FQuat LeafRot = FRotationMatrix::MakeFromXZ(ApicalCurr, UpCurr).ToQuat();
993       Вызывает OutLeafTransforms.Add({ FTransform(LeafRot, Data.Pos, FVector(Data.PScale)), BranchNumber })
```

<a id="sym-311104"></a>

## FPVGrower::ProcessPointLightData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 999 · function

```
void FPVGrower::ProcessPointLightData(UPVGrowerData * Skeleton,const TArray<FPVPointLightVectorData> & PointLightData)
```

AST · строки 999–1091

```
1001 Перебор — for (const FPVPointLightVectorData& Data : PointLightData)
1003   Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(Data.PointNumber);
1004   Вызывает check(Point)
1005   Если (Point)
1007     Записывает в Point->Bud.LightDetected.Available значение Data.LightAvailable
1008     Записывает в Point->Bud.Direction.LightOptimal значение FVector(Data.LightOptimalDirection)
1009     Записывает в Point->Bud.Direction.LightSubOptimal значение FVector(Data.LightSubOptimalDirection)
1015 Объявляет — TMap<int, float> BranchLights;
1016 Объявляет — TArray<int> BranchPrims;
1019 Перебор — for (auto Primitive : Skeleton->Primitives)
1021   Вызывает BranchPrims.Add(Primitive->BranchNumber)
1022   Объявляет — float LightAvailable = 0.0;
1023   Объявляет — int NumTriggeredPoints = 0;
1024   Перебор — for (auto BudNumber: Primitive->BranchBuds)
1026     Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(BudNumber);
1027     Вызывает check(Point)
1029     Если (Point && Point->Bud.Status.Triggered == 0)
1031       Обновляет LightAvailable операцией += с Point->Bud.LightDetected.Available
1032       Операция — NumTriggeredPoints++
1035   Объявляет — float BranchLight = NumTriggeredPoints == 0 ? LightAvailable : LightAvailable / NumTriggeredPoints;
1036   Вызывает BranchLights.Add(Primitive->BranchNumber, BranchLight)
1040 Вызывает Algo::Reverse(BranchPrims)
1041 Перебор — for (int Prim: BranchPrims)
1043   Объявляет — UPVGrowerPrimitive* Primitive = Skeleton->GetPrimitive(Prim);
1044   Вызывает check(Primitive)
1046   Объявляет — float BranchLight = BranchLights[Prim];
1047   Объявляет — TArray<float> ChildBranchLightArray;
1048   Вызывает ChildBranchLightArray.Add(BranchLight)
1050   Если (Primitive->Children.Num() > 1)
1052     Перебор — for(int32 Child: Primitive->Children)
1054       Объявляет — float* ChildLight = BranchLights.Find(Child);
1055       Если (ChildLight)
1057         Вызывает ChildBranchLightArray.Add(*ChildLight)
1059       Иначе
1061         Вызывает UE_LOGF(LogProceduralVegetation, Log, "Child Light not found for Child Branch %i", Child)
1065     Вызывает Algo::Sort(ChildBranchLightArray)
1066     Вызывает Algo::Reverse(ChildBranchLightArray)
1067     Вызывает ChildBranchLightArray.RemoveAt(ChildBranchLightArray.Num()-1)
1070   Записывает в BranchLight значение ChildBranchLightArray.Num() > 0 ? Algo::Accumulate(ChildBranchLightArray, 0.0) / ChildBranchLightArray.Num() : 0
1071   Записывает в BranchLights[Prim] значение BranchLight
1075 Перебор — for (int Prim: BranchPrims)
1077   Объявляет — UPVGrowerPrimitive* Primitive = Skeleton->GetPrimitive(Prim);
1078   Вызывает check(Primitive)
1080   Объявляет — float BranchLight = BranchLights[Prim];
1082   Перебор — for(int PointIndex : Primitive->BranchBuds)
1084     Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(PointIndex);
1085     Вызывает check(Point)
1086     Записывает в Point->Bud.LightDetected.Branch значение BranchLight
```

<a id="sym-311105"></a>

## FPVGrower::CreateSprout

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1093 · function

```
void FPVGrower::CreateSprout(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,const int InCycle)
```

AST · строки 1093–1107

```
1095 Объявляет — auto SproutCandidates = FindSproutCandidates(Skeleton);
1096 Объявляет — auto Sprouts = FindSprouts(InGrowerParams, SproutCandidates, InCycle);
1097 Вызывает SetNumberOfTriggered(Sprouts, InGrowerParams)
1098 Вызывает SetAxialElongation(Sprouts, InGrowerParams.TrunkGrowth, InGrowerParams.RandomSeed)
1100 Вызывает ApicalGrowthCycle(InGrowerParams, Sprouts, Skeleton)
1101 Вызывает AxillaryGrowthCycle(InGrowerParams, Sprouts, Skeleton)
1103 Вызывает PostGrowth(InGrowerParams, Skeleton)
1104 Вызывает ApplyGravity(InGrowerParams, Skeleton)
1106 Вызывает OnGrowthCycleEnd(Skeleton)
```

<a id="sym-311106"></a>

## FPVGrower::FindSproutCandidates

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1109 · function

```
TArray<UPVGrowerPoint * > FPVGrower::FindSproutCandidates(UPVGrowerData * Skeleton)
```

AST · строки 1109–1131

```
1111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::FindSproutCandidates)
1112 Объявляет — TArray<UPVGrowerPoint*> SproutCandidates;
1113 Перебор — for(auto Point : Skeleton->Points)
1115   Объявляет — const FPVBudStatus& Status = Point->Bud.Status;
1120   Если (Status.Dormant == 1 && Status.Triggered == 0 && Status.Inactive == 0)
1122     Если (Point->VisAgeSenescen == 0)
1124       Вызывает SproutCandidates.Add(Point)
1130 Возвращает SproutCandidates
```

<a id="sym-311107"></a>

## GetPriorityGradient

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1133 · function

```
float GetPriorityGradient(const FRichCurve * Curve,const EPVRampBasis RampBasis,const float RelativeLFR,const float RelativeLFT)
```

AST · строки 1133–1146

```
1135 Если (!Curve)
1137   Возвращает 0
1140 Если (RampBasis == EPVRampBasis::PlantTargetLength)
1142   Возвращает Curve->Eval(RelativeLFR)
1145 Возвращает Curve->Eval(RelativeLFT)
```

<a id="sym-311108"></a>

## FPVGrower::FindSprouts

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1148 · function

```
TArray<UPVGrowerPoint * > FPVGrower::FindSprouts(const FPVGrowerParams & InGrowerParams,TArray<UPVGrowerPoint * > SproutCandidates,const int InCycle)
```

AST · строки 1148–1330

```
1150 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::FindSprouts)
1151 Объявляет — TArray<UPVGrowerPoint*> Sprouts;
1153 Объявляет — auto SafeDivideLambda = [](float Numerator, float Denominator)->float { if (FMath::Abs(Denominator) < KINDA_SMALL_NUMBER) { return 0.0; } return Numerator / Denominator; };
1163 Перебор — for(auto Point : SproutCandidates)
1165   Объявляет — const float RootDistance = Point->LengthFromRoot;
1166   Объявляет — const float TrunkDistance = Point->LengthFromTrunk;
1168   Объявляет — const float TargetLength = InGrowerParams.TrunkGrowth.PlantTargetLength;
1169   Объявляет — const float TargetBranchLength = InGrowerParams.TrunkGrowth.BranchTargetLength;
1171   Объявляет — float RelativeLFR = FMath::Clamp(SafeDivideLambda(RootDistance, TargetLength), 0.0f, 1.0f);
1173   Объявляет — const float RelativeLFT = FMath::Clamp(SafeDivideLambda(TrunkDistance, TargetBranchLength), 0.0f, 1.0f);
1175   Объявляет — const float RelativePosZ = FMath::Clamp(SafeDivideLambda(Point->Position.Z, TargetLength), 0.0f, 1.0f);
1176   Записывает в RelativeLFR значение FMath::Lerp(RelativeLFR,RelativePosZ,InGrowerParams.TrunkGrowth.Corymb)
1178   Объявляет — FRandomStream RandomStream(Point->Bud.BudNumber + InGrowerParams.RandomSeed + 18385);
1179   Объявляет — const float CytokininRandom = RandomStream.FRand();
1180   Объявляет — const float ApicalParentPriorityMultiplier = InGrowerParams.TrunkGrowth.ApicalParentGrowth;
1181   Объявляет — const float AxillaryParentPriorityMultiplier = InGrowerParams.TrunkGrowth.AxillaryParentGrowth;
1182   Объявляет — const float ApicalChildPriorityMultiplier = InGrowerParams.TrunkGrowth.ApicalChildGrowth;
1183   Объявляет — const float AxillaryChildPriorityMultiplier = InGrowerParams.TrunkGrowth.AxillaryChildGrowth;
1185   Объявляет — float ApicalPriorityMultiplier = ApicalParentPriorityMultiplier;
1186   Объявляет — float AxillaryPriorityMultiplier = AxillaryParentPriorityMultiplier;
1187   Объявляет — const FRichCurve* ApicalGradientCurve = InGrowerParams.TrunkGrowth.ApicalPriorityGradient.GetRichCurveConst();
1188   Объявляет — const FRichCurve* ApicalGradientChildCurve = InGrowerParams.TrunkGrowth.ApicalPriorityChildGradient.GetRichCurveConst();
1189   Объявляет — const FRichCurve* AxillaryGradientCurve = InGrowerParams.TrunkGrowth.AxillaryPriorityGradient.GetRichCurveConst();
1190   Объявляет — const FRichCurve* AxillaryGradientChildCurve = InGrowerParams.TrunkGrowth.AxillaryPriorityChildGradient.GetRichCurveConst();
1192   Вызывает check(ApicalGradientCurve)
1193   Вызывает check(ApicalGradientChildCurve)
1194   Вызывает check(AxillaryGradientCurve)
1195   Вызывает check(AxillaryGradientChildCurve)
1197   Объявляет — const int Generation = Point->Bud.Development.Generation;
1199   Объявляет — float ApicalPriorityGradient = ApicalGradientCurve->Eval(RelativeLFR);
1200   Объявляет — float AxillaryPriorityGradient = 1 - AxillaryGradientCurve->Eval(RelativeLFR);
1202   Объявляет — FPVGrowerPhyllotaxyParams PhyllotaxyLocal;
1203   Вызывает InGrowerParams.GetPhyllotaxy(PhyllotaxyLocal, Generation)
1205   Объявляет — FPVAuxinParams AuxinLocal;
1206   Вызывает InGrowerParams.GetAuxin(AuxinLocal, Generation)
1208   Объявляет — FPVPhototropismParams PhototropismLocal;
1209   Вызывает InGrowerParams.GetPhototropism(PhototropismLocal, Generation)
1211   Объявляет — FPVGrowerBifurcationParams BifurcationLocal;
1212   Вызывает InGrowerParams.GetBifurcation(BifurcationLocal, Generation)
1214   Объявляет — bool bIsSprout = false;
1216   Если (Generation > 1)
1218     Записывает в ApicalPriorityMultiplier значение ApicalChildPriorityMultiplier
1219     Записывает в AxillaryPriorityMultiplier значение AxillaryChildPriorityMultiplier
1221     Объявляет — EPVRampBasis ApicalRampBasis = InGrowerParams.TrunkGrowth.ApicalRampBasis;
1222     Если (InGrowerParams.TrunkGrowth.bApicalUseChildGradient)
1224       Записывает в ApicalRampBasis значение InGrowerParams.TrunkGrowth.ApicalChildRampBasis
1227     Если (!InGrowerParams.TrunkGrowth.bApicalUseChildGradient )
1229       Записывает в ApicalPriorityGradient значение GetPriorityGradient(ApicalGradientCurve, ApicalRampBasis, RelativeLFR, RelativeLFT)
1231     Иначе
1233       Записывает в ApicalPriorityGradient значение GetPriorityGradient(ApicalGradientChildCurve, ApicalRampBasis, RelativeLFR, RelativeLFT)
1236     Если (InGrowerParams.TrunkGrowth.bAxillaryUseChildGradient )
1238       Записывает в AxillaryPriorityGradient значение 1.0 - GetPriorityGradient(AxillaryGradientChildCurve, InGrowerParams.TrunkGrowth.AxillaryChildRampBasis, RelativeLFR, RelativeLFT)
1240     Иначе
1242       Записывает в AxillaryPriorityGradient значение 1.0 - GetPriorityGradient(AxillaryGradientCurve, InGrowerParams.TrunkGrowth.AxillaryRampBasis, RelativeLFR, RelativeLFT)
1246   Если (Point->Bud.Status.ApicalMeristem == 1)
1251     Объявляет — float ApicalPriorityRandom = FMath::Clamp(RandomValue(Point->Bud.BudNumber + InCycle + 1 + InGrowerParams.RandomSeed + 122), 0.0, 1.0);
1252     Объявляет — float ApicalPriority = ApicalPriorityRandom * ApicalPriorityMultiplier;
1254     Если (ApicalPriority > (1.0 - ApicalPriorityGradient))
1256       Записывает в bIsSprout значение true
1262     Объявляет — float CodominantRandom = RandomStream.FRand();
1263     Если (bIsSprout && BifurcationLocal.bEnableBifurcation && Point->Bud.HormoneLevels.Cytokinin > 0.99 && CodominantRandom > (1.0 - BifurcationLocal.SplitThreshold))
1265       Записывает в Point->Bud.Status.ApicalMeristem значение 0
1266       Записывает в Point->Bud.Status.Codominant значение 1
1269   Иначе
1269     Если (Point->Bud.Status.Axillary == 1)
1274       Объявляет — float AxillaryRandom = RandomValue(Point->Bud.BudNumber + InGrowerParams.RandomSeed + 136);
1276       Если (InGrowerParams.TrunkGrowth.bAxillaryRetry)
1280         Объявляет — float AxillaryRetryRandom = RandomValue(Point->Bud.BudNumber + InCycle + 1 + InGrowerParams.RandomSeed + 136);
1281         Записывает в AxillaryRandom значение AxillaryRetryRandom
1284       Объявляет — float AxillaryPriority = AxillaryRandom * AxillaryPriorityMultiplier;
1285       Если (AxillaryPriority > AxillaryPriorityGradient)
1287         Записывает в bIsSprout значение true
1290       Если (Generation >= InGrowerParams.TrunkGrowth.MaxGeneration)
1292         Записывает в bIsSprout значение false
1295       Объявляет — float AuxinPriority = 1 - AuxinLocal.ApicalDominance;
1296       Если ( Point->Bud.HormoneLevels.Apical > AuxinPriority || Point->Bud.HormoneLevels.Radical > 0.05)
1298         Записывает в bIsSprout значение false
1301       Если (Point->Bud.LightDetected.Available < PhototropismLocal.LightRequirement)
1303         Записывает в bIsSprout значение false
1306       Объявляет — float MinGravityDot = InGrowerParams.GravityParams.MinGravitationalDot;
1307       Обновляет MinGravityDot операцией -= с 0.5
1308       Обновляет MinGravityDot операцией *= с 2.0
1309       Объявляет — FVector Axillary = Point->Bud.Direction.Axillary;
1310       Объявляет — float GravityDot = Axillary.Dot(FVector{0,0,1});
1311       Если (GravityDot < MinGravityDot)
1313         Записывает в bIsSprout значение false
1322   Если (bIsSprout)
1324     Вызывает Sprouts.Add(Point)
1329 Возвращает Sprouts
```

<a id="sym-311109"></a>

## FPVGrower::FindSprouts::__anon381b59650202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1154 · function

```
float FPVGrower::FindSprouts::__anon381b59650202(float Numerator, float Denominator)
```

Лямбда AST · строки 1154–1161

```
1153 Захват лямбды — []
1155 Если (FMath::Abs(Denominator) < KINDA_SMALL_NUMBER)
1157   Возвращает 0.0
1160 Возвращает Numerator / Denominator
```

<a id="sym-311110"></a>

## FPVGrower::SetNumberOfTriggered

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1332 · function

```
void FPVGrower::SetNumberOfTriggered(TArray<UPVGrowerPoint * > Sprouts,const FPVGrowerParams & InGrowerParams)
```

AST · строки 1332–1369

```
1334 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::SetNumberOfTriggered)
1335 Перебор — for (auto Sprout : Sprouts)
1337   Объявляет — const int Generation = Sprout->Bud.Development.Generation;
1339   Объявляет — FPVGrowerPhyllotaxyParams PhyllotaxyLocal;
1340   Вызывает InGrowerParams.GetPhyllotaxy(PhyllotaxyLocal, Generation)
1342   Объявляет — FPVGrowerBifurcationParams BifurcationLocal;
1343   Вызывает InGrowerParams.GetBifurcation(BifurcationLocal, Generation)
1345   Объявляет — int NumTriggered = 0;
1346   Объявляет — FRandomStream RandomStream(Sprout->Bud.BudNumber + InGrowerParams.RandomSeed + 9001);
1347   Объявляет — float Random = RandomStream.FRand();
1349   Если (Sprout->Bud.Status.Codominant == 1)
1351     Объявляет — FVector2f NewRange = FVector2f(BifurcationLocal.SplitMin, BifurcationLocal.SplitMax);
1352     Объявляет — float RandomBud = FMath::GetMappedRangeValueClamped( FVector2f(0.0,1.0),NewRange ,Random);
1353     Записывает в NumTriggered значение FMath::RoundToInt(RandomBud)
1354     Записывает в Sprout->Bud.Status.Triggered значение 1
1355     Записывает в Sprout->Bud.Status.NumTriggered значение NumTriggered
1357   Если (Sprout->Bud.Status.Axillary == 1)
1360     Объявляет — FVector2f NewRange = FVector2f(GetPhyllotaxyMin(PhyllotaxyLocal), GetPhyllotaxyMax(PhyllotaxyLocal));
1361     Объявляет — float RandomBud = FMath::GetMappedRangeValueClamped( FVector2f(0.0,1.0),NewRange ,Random);
1364     Записывает в NumTriggered значение FMath::RoundToInt(RandomBud)
1365     Записывает в Sprout->Bud.Status.Triggered значение 1
1366     Записывает в Sprout->Bud.Status.NumTriggered значение NumTriggered
```

<a id="sym-311111"></a>

## FPVGrower::GetPhyllotaxyMin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1371 · function

```
uint32 FPVGrower::GetPhyllotaxyMin(const FPVGrowerPhyllotaxyParams & InPhyllotaxy)
```

AST · строки 1371–1377

```
1373 Если (InPhyllotaxy.Type == EPVGrowthPhyllotaxyType::Whorled )
1373   Возвращает InPhyllotaxy.Min
1374 Иначе
1374   Если (InPhyllotaxy.Type == EPVGrowthPhyllotaxyType::Alternate)
1374     Возвращает 1
1375   Иначе
1375     Если (InPhyllotaxy.Type == EPVGrowthPhyllotaxyType::Spiral)
1375       Возвращает 1
1376 Возвращает 2
```

<a id="sym-311112"></a>

## FPVGrower::GetPhyllotaxyMax

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1379 · function

```
uint32 FPVGrower::GetPhyllotaxyMax(const FPVGrowerPhyllotaxyParams & InPhyllotaxy)
```

AST · строки 1379–1385

```
1381 Если (InPhyllotaxy.Type == EPVGrowthPhyllotaxyType::Whorled )
1381   Возвращает InPhyllotaxy.Max
1382 Иначе
1382   Если (InPhyllotaxy.Type == EPVGrowthPhyllotaxyType::Alternate)
1382     Возвращает 1
1383   Иначе
1383     Если (InPhyllotaxy.Type == EPVGrowthPhyllotaxyType::Spiral)
1383       Возвращает 1
1384 Возвращает 2
```

<a id="sym-311113"></a>

## FPVGrower::SetAxialElongation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1387 · function

```
void FPVGrower::SetAxialElongation(TArray<UPVGrowerPoint * > Sprouts,const FPVTrunkGrowthParams & InAxialParams,const int InRandomSeed)
```

AST · строки 1387–1444

```
1389 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::SetAxialElongation)
1390 Перебор — for (auto Sprout : Sprouts)
1392   Объявляет — int Generation = Sprout->Bud.Development.Generation;
1393   Объявляет — uint32 NumTriggered = Sprout->Bud.Status.NumTriggered;
1394   Объявляет — FPVTrunkGrowthParams AxialElongationLocal = InAxialParams;
1396   Объявляет — float Elongation = AxialElongationLocal.SegmentLength * AxialElongationLocal.BranchScale;
1398   Если (Sprout->Bud.Status.ApicalMeristem == 1 || Sprout->Bud.Status.Codominant == 1)
1400     Если (Generation == 1)
1402       Записывает в Elongation значение AxialElongationLocal.SegmentLength
1406   Если (Sprout->Bud.Status.ApicalMeristem == 1)
1408     Записывает в NumTriggered значение 1
1411   Объявляет — float LightAdjustedElongation = 0;
1412   Если (AxialElongationLocal.LengthLightImpact > 0)
1414     Записывает в LightAdjustedElongation значение Elongation + (Elongation * (1 - Sprout->Bud.LightDetected.Available))
1416   Иначе
1418     Записывает в LightAdjustedElongation значение Elongation * Sprout->Bud.LightDetected.Available
1421   Записывает в LightAdjustedElongation значение FMath::Lerp(Elongation, LightAdjustedElongation, FMath::Abs(AxialElongationLocal.LengthLightImpact))
1423   Объявляет — float AxillaryAuxinInhibition = Sprout->Bud.HormoneLevels.AxillaryInhibition;
1424   Записывает в AxillaryAuxinInhibition значение 1 - AxillaryAuxinInhibition
1426   Объявляет — float AuxinAdjustedAxialElongation = FMath::Lerp(0, LightAdjustedElongation, AxillaryAuxinInhibition);
1427   Записывает в AuxinAdjustedAxialElongation значение FMath::Lerp(LightAdjustedElongation,AuxinAdjustedAxialElongation,AxialElongationLocal.AuxinImpact)
1429   Объявляет — float SeedPScaleRatio = FMath::Lerp(1, Sprout->SeedInfo.PScaleRatio, AxialElongationLocal.SeedScaleEffect);
1431   Вызывает Sprout->NextAxialElongations.Empty()
1433   Цикл — for (uint32 i=0; i < NumTriggered; i++)
1435     Объявляет — int32 RandomSeedLocal = InRandomSeed + 2997 + Sprout->Bud.BudNumber + i;
1436     Объявляет — FRandomStream RandomStream(RandomSeedLocal);
1437     Объявляет — float Random = RandomStream.FRand();
1438     Объявляет — float RandomAxialMultiplier = FMath::Lerp((1 - AxialElongationLocal.LightRandomness) , (1 + AxialElongationLocal.LightRandomness),Random);
1439     Объявляет — float RandomAdjustedAxialElongation = AuxinAdjustedAxialElongation * RandomAxialMultiplier;
1441     Вызывает Sprout->NextAxialElongations.Add(FMath::Lerp(RandomAdjustedAxialElongation, InAxialParams.SegmentLength, AxialElongationLocal.LengthBias) * SeedPScaleRatio)
```

<a id="sym-311114"></a>

## FPVGrower::ApicalGrowthCycle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1446 · function

```
void FPVGrower::ApicalGrowthCycle(const FPVGrowerParams & InGrowerParams,TArray<UPVGrowerPoint * > Sprouts,UPVGrowerData * Skeleton)
```

AST · строки 1446–1592

```
1448 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::ApicalGrowthCycle)
1449 Перебор — for (auto Sprout : Sprouts)
1451   Если (Sprout->Bud.Status.ApicalMeristem == 1)
1453     Объявляет — int Generation = Sprout->Bud.Development.Generation;
1455     Объявляет — FPVPhototropismParams PhototropismLocal;
1456     Вызывает InGrowerParams.GetPhototropism(PhototropismLocal, Generation)
1458     Объявляет — FPVDirectionalParams DirectionalParamsLocal;
1459     Вызывает InGrowerParams.GetDirectionalParams(DirectionalParamsLocal, Generation)
1461     Объявляет — FPVGrowerPhyllotaxyParams PhyllotaxyLocal;
1462     Вызывает InGrowerParams.GetPhyllotaxy(PhyllotaxyLocal, Generation)
1464     Объявляет — FPVAuxinParams AuxinLocal;
1465     Вызывает InGrowerParams.GetAuxin(AuxinLocal, Generation)
1467     Объявляет — FPVGrowerBifurcationParams BifurcationLocal;
1468     Вызывает InGrowerParams.GetBifurcation(BifurcationLocal, Generation)
1471     Объявляет — float AxillaryRotation = InGrowerParams.GetPhyllotaxyAngle(PhyllotaxyLocal);
1472     Объявляет — FQuat Quaternion = FQuat(Sprout->Bud.Direction.Apical.GetSafeNormal(), AxillaryRotation);
1473     Объявляет — FVector NextAxillaryDirection = Quaternion.RotateVector(Sprout->Bud.Direction.Axillary);
1475     Записывает в Sprout->NextAxillaryDirection значение NextAxillaryDirection
1477     Объявляет — float ApicalPhototropism = PhototropismLocal.Apical;
1478     Объявляет — float ApicalPhototropismBias = InGrowerParams.Phototropism.ApicalBias;
1480     Объявляет — FVector BudLightOptimalDirection = Sprout->Bud.Direction.LightOptimal;
1481     Объявляет — FVector BudLightSubOptimalDirection = Sprout->Bud.Direction.LightSubOptimal;
1484     Объявляет — FVector NextApicalDirection = Sprout->Bud.Direction.Apical;
1486     Если (Sprout->Bud.Status.Seed != 1 && PhyllotaxyLocal.Stagger > 0.001f)
1488       Объявляет — float AxilDegree = PhyllotaxyLocal.AxilAngle;
1489       Объявляет — FVector CrossVec = FVector::CrossProduct(NextApicalDirection,NextAxillaryDirection);
1492       Объявляет — float StaggerAmount = FMath::DegreesToRadians((90.0 - AxilDegree) * PhyllotaxyLocal.Stagger);
1493       Объявляет — FQuat Rotation = FQuat(CrossVec,StaggerAmount);
1494       Записывает в NextApicalDirection значение Rotation.RotateVector(NextApicalDirection)
1500     Объявляет — float RandomApicalAngle = DirectionalParamsLocal.ApicalRandomAngle;
1501     Записывает в RandomApicalAngle значение RandomApicalAngle * 0.017453
1502     Объявляет — float RandomSeedLocal = Sprout->Bud.BudNumber + InGrowerParams.RandomSeed + 28776;
1503     Объявляет — FRandomStream RandomStream(RandomSeedLocal);
1504     Объявляет — float RandomX = RandomStream.FRand();
1505     Объявляет — float RandomY = RandomStream.FRand();
1506     Записывает в NextApicalDirection значение SampleDirectionCone(NextApicalDirection, RandomApicalAngle, RandomX, RandomY)
1510     Если (Sprout->Bud.LightDetected.Collision == 1)
1512       Записывает в ApicalPhototropism значение 1
1513       Записывает в ApicalPhototropismBias значение 0
1516     Если (Sprout->Bud.Status.Seed == 1)
1518       Записывает в ApicalPhototropism значение 0
1521     Объявляет — FVector LightDirection = FMath::Lerp(BudLightOptimalDirection,BudLightSubOptimalDirection,ApicalPhototropismBias);
1522     Записывает в NextApicalDirection значение FMath::Lerp(NextApicalDirection,LightDirection,ApicalPhototropism)
1523     Вызывает NextApicalDirection.Normalize()
1530     Записывает в Sprout->NextApicalDirection значение NextApicalDirection
1534     Объявляет — FQuat RotationDihedral = FQuat::FindBetweenVectors(Sprout->Bud.Direction.Apical,NextApicalDirection);
1535     Объявляет — FVector NextUpVector = RotationDihedral.RotateVector(Sprout->Bud.Direction.UpVector);
1537     Записывает в Sprout->NextUpVector значение NextUpVector
1540     Записывает в NextAxillaryDirection значение RotationDihedral.RotateVector(NextAxillaryDirection)
1543     Записывает в Sprout->NextAxillaryDirection значение NextAxillaryDirection
1547     Объявляет — float CytokininBuildup = BifurcationLocal.CytokininBuildup;
1548     Объявляет — float CytokininRandom = BifurcationLocal.CytokininRandomness;
1551     Объявляет — FRandomStream CytokininRandomStream(Sprout->Bud.BudNumber + InGrowerParams.RandomSeed + 277);
1552     Объявляет — float CytokininRandomValue = CytokininRandomStream.FRand() * CytokininBuildup;
1553     Объявляет — float NewCytokininValue = Sprout->Bud.HormoneLevels.Cytokinin + FMath::Lerp(CytokininBuildup,CytokininRandomValue,CytokininRandom);
1554     Записывает в NewCytokininValue значение FMath::Clamp(NewCytokininValue,0,1)
1556     Вызывает check(Sprout->NextAxialElongations.IsValidIndex(0))
1559     Объявляет — FVector OldPos = Sprout->Position;
1560     Объявляет — FVector NewPos = OldPos + (NextApicalDirection * Sprout->NextAxialElongations[0]);
1562     Объявляет — UPVGrowerPoint* NewPoint = NewObject<UPVGrowerPoint>(Skeleton, UPVGrowerPoint::StaticClass(), NAME_None, RF_Transactional);
1566     Записывает в NewPoint->bNewBud значение true
1567     Записывает в NewPoint->Position значение NewPos
1569     Записывает в NewPoint->Bud.Status значение FPVBudStatus{1,0,0,0,1,0,0,0,0,0}
1570     Записывает в NewPoint->Bud.HormoneLevels значение FPVBudHormoneLevels{1,1,Sprout->Bud.HormoneLevels.AxillaryInhibition,Sprout->Bud.HormoneLevels.Radical/2,0,NewCytokininValue}
1571     Записывает в NewPoint->Bud.Development значение FPVBudDevelopment{Sprout->Bud.Development.Generation,0,Sprout->Bud.Development.BranchAge,0,0,0}
1572     Записывает в NewPoint->Bud.Direction значение FPVBudDirection{NextApicalDirection, NextAxillaryDirection, NextApicalDirection, NextApicalDirection, NextApicalDirection, NextUpVector}
1573     Записывает в NewPoint->Bud.LateralMeristem значение FPVBudLateralMeristem(0,Sprout->Bud.LateralMeristem.Multiplier,0,0,0,(Sprout->LengthFromRoot + Sprout->NextAxialElongations[0]),0)
1574     Записывает в NewPoint->SeedInfo значение Sprout->SeedInfo
1575     Записывает в NewPoint->LengthFromRoot значение NewPoint->Bud.LateralMeristem.RootDistance
1576     Записывает в NewPoint->Bud.LightDetected значение Sprout->Bud.LightDetected
1578     Если (Sprout->Bud.Development.Generation > 1)
1580       Записывает в NewPoint->LengthFromTrunk значение GetLengthFromTrunk(Sprout, Sprout->NextAxialElongations[0])
1583     Записывает в Sprout->Bud.Status.ApicalMeristem значение 0
1584     Записывает в Sprout->Bud.Status.Axillary значение 1
1585     Вызывает Sprout->Neighbors.Add(NewPoint)
1586     Вызывает NewPoint->Neighbors.Add(Sprout)
1587     Вызывает Skeleton->AddPoint(NewPoint, Sprout->Primitive)
```

<a id="sym-311115"></a>

## FPVGrower::SampleDirectionCone

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1594 · function

```
FVector FPVGrower::SampleDirectionCone(const FVector & Direction,float AngleInRadians,float RandomX,float RandomY)
```

AST · строки 1594–1613

```
1596 Объявляет — FVector NormalizeDirection = Direction.GetSafeNormal();
1598 Объявляет — float CosAngle = FMath::Cos(AngleInRadians);
1599 Объявляет — float Z = FMath::Lerp(1.0, CosAngle, RandomX);
1601 Объявляет — float Phi = RandomY * 2.0f * PI;
1602 Объявляет — float SinAngle = FMath::Sqrt(1.0f - Z * Z);
1604 Объявляет — FVector Dir(SinAngle * FMath::Cos(Phi), SinAngle * FMath::Sin(Phi), Z);
1607 Объявляет — FVector Up = NormalizeDirection;
1608 Объявляет — FVector Forward, Right;
1609 Вызывает Up.FindBestAxisVectors(Forward, Right)
1611 Объявляет — FVector Result = Dir.X * Forward + Dir.Y * Right + Dir.Z * Up;
1612 Возвращает Result.GetSafeNormal()
```

<a id="sym-311116"></a>

## FPVGrower::AxillaryGrowthCycle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1615 · function

```
void FPVGrower::AxillaryGrowthCycle(const FPVGrowerParams & InGrowerParams,TArray<UPVGrowerPoint * > Sprouts,UPVGrowerData * Skeleton)
```

AST · строки 1615–1818

```
1617 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::AxillaryGrowthCycle)
1618 Перебор — for (auto Sprout : Sprouts)
1620   Если (Sprout->Bud.Status.Axillary == 1)
1622     Объявляет — int Generation = Sprout->Bud.Development.Generation;
1623     Объявляет — FPVPhototropismParams PhototropismLocal;
1624     Вызывает InGrowerParams.GetPhototropism(PhototropismLocal, Generation)
1625     Объявляет — FPVDirectionalParams DirectionalParamsLocal;
1626     Вызывает InGrowerParams.GetDirectionalParams(DirectionalParamsLocal, Generation)
1627     Объявляет — FPVGrowerPhyllotaxyParams PhyllotaxyLocal;
1628     Вызывает InGrowerParams.GetPhyllotaxy(PhyllotaxyLocal, Generation)
1629     Объявляет — FPVAuxinParams AuxinLocal;
1630     Вызывает InGrowerParams.GetAuxin(AuxinLocal, Generation)
1632     Объявляет — bool bReset = InGrowerParams.BranchPhyllotaxy.bReset && !InGrowerParams.bBranchPhyllotaxySameAsTrunk;
1633     Объявляет — float Offset = PhyllotaxyLocal.Offset;
1635     Если (Generation > 1)
1637       Записывает в bReset значение false
1641     Объявляет — FPVBud& Bud = Sprout->Bud;
1643     Объявляет — int32 NumTriggered = Bud.Status.NumTriggered;
1644     Объявляет — float MultiBranchDegree = NumTriggered == 0 ? 0 : 360/float(NumTriggered);
1646     Объявляет — TArray<FVector> NextApicalDirectionArray, NextAxillaryDirectionArray, NextUpVectorArray;
1647     Объявляет — FVector RotationAxis, RotatedDirection, NoAxilApicalDirection;
1648     Объявляет — float RotationAngle = 0.0f;
1649     Объявляет — FQuat RotationDihedral;
1652     Объявляет — FVector PhototropicDirection = FMath::Lerp(Bud.Direction.LightOptimal, Bud.Direction.LightSubOptimal, PhototropismLocal.AxillaryBias);
1653     Вызывает PhototropicDirection.Normalize()
1655     Вызывает check(Sprout->Primitive)
1656     Объявляет — int32 BranchNumber = Sprout->Primitive->BranchNumber;
1657     Объявляет — TArray<int32> Parents = Sprout->Primitive->Parents;
1658     Вызывает Parents.Add(BranchNumber)
1659     Объявляет — int32 RandomSeedLocal = InGrowerParams.RandomSeed + 2997;
1661     Цикл — for (int32 i=0; i < NumTriggered; i++)
1663       Объявляет — FVector BaseAxillaryDirection = FVector::CrossProduct(Bud.Direction.Apical,Bud.Direction.Axillary);
1664       Объявляет — FVector BaseApicalDirection = Bud.Direction.Apical;
1665       Объявляет — FVector BaseUpVector = BaseApicalDirection;
1668       Если (!bReset)
1670         Записывает в RotationAxis значение BaseApicalDirection
1671         Записывает в RotationAngle значение InGrowerParams.GetPhyllotaxyAngle(PhyllotaxyLocal)
1672         Объявляет — FQuat Rotation = FQuat(RotationAxis,RotationAngle);
1673         Записывает в RotatedDirection значение Rotation.RotateVector(Bud.Direction.Axillary)
1674         Записывает в RotationDihedral значение FQuat::FindBetweenVectors(BaseApicalDirection,Bud.Direction.Axillary)
1675         Записывает в BaseAxillaryDirection значение RotationDihedral.RotateVector(RotatedDirection)
1679       Если (Generation > 1)
1681         Записывает в RotationDihedral значение FQuat::FindBetweenVectors(BaseApicalDirection,Bud.Direction.Axillary)
1682         Записывает в BaseUpVector значение RotationDihedral.RotateVector(Bud.Direction.UpVector)
1685       Иначе
1687         Записывает в RotationAxis значение Bud.Direction.Axillary
1688         Записывает в RotationAngle значение FMath::DegreesToRadians((Offset/*PhyllotaxyLocal.Offset*/))
1689         Объявляет — FQuat Rotation = FQuat(RotationAxis,RotationAngle);
1690         Записывает в BaseAxillaryDirection значение Rotation.RotateVector(BaseAxillaryDirection)
1691         Записывает в BaseUpVector значение Rotation.RotateVector(BaseUpVector)
1695       Записывает в RotationAxis значение FVector::CrossProduct(Bud.Direction.Apical,Bud.Direction.Axillary)
1696       Записывает в RotationAngle значение FMath::DegreesToRadians(static_cast<float>(-PhyllotaxyLocal.AxilAngle))
1697       Объявляет — FQuat Rotation = FQuat(RotationAxis,RotationAngle);
1698       Записывает в BaseApicalDirection значение Rotation.RotateVector(Bud.Direction.Axillary)
1699       Записывает в BaseAxillaryDirection значение Rotation.RotateVector(BaseAxillaryDirection)
1700       Записывает в BaseUpVector значение Rotation.RotateVector(BaseUpVector)
1703       Записывает в RotationAxis значение Bud.Direction.Apical
1704       Записывает в RotationAngle значение FMath::DegreesToRadians((MultiBranchDegree * i))
1705       Записывает в Rotation значение FQuat(RotationAxis,RotationAngle)
1706       Записывает в BaseApicalDirection значение Rotation.RotateVector(BaseApicalDirection)
1707       Записывает в BaseAxillaryDirection значение Rotation.RotateVector(BaseAxillaryDirection)
1708       Записывает в BaseUpVector значение Rotation.RotateVector(BaseUpVector)
1709       Записывает в NoAxilApicalDirection значение Rotation.RotateVector(Bud.Direction.Axillary)
1713       Если (Sprout->Bud.Status.Seed != 1 && PhyllotaxyLocal.Stagger > 0.001f)
1715         Объявляет — float AxilDegree = PhyllotaxyLocal.AxilAngle;
1716         Объявляет — FVector CrossVec = FVector::CrossProduct(Bud.Direction.Apical, BaseApicalDirection);
1718         Объявляет — float StaggerAmount = FMath::DegreesToRadians((90.0 - AxilDegree) * 0.5f * PhyllotaxyLocal.Stagger);
1719         Записывает в Rotation значение FQuat(CrossVec,StaggerAmount)
1720         Записывает в BaseApicalDirection значение Rotation.RotateVector(BaseApicalDirection)
1724       Если (PhyllotaxyLocal.Flatten > 0.001f)
1726         Объявляет — FVector CrossVector = FVector::CrossProduct(Bud.Direction.Apical,Bud.Direction.UpVector);
1727         Объявляет — float FlattenDot = FVector::DotProduct(NoAxilApicalDirection,Bud.Direction.UpVector);
1728         Объявляет — float CrossDot = FVector::DotProduct(NoAxilApicalDirection,CrossVector);
1729         Если (CrossDot < 0)
1731           Обновляет FlattenDot операцией *= с -1
1733         Записывает в RotationAxis значение Bud.Direction.Apical
1734         Записывает в RotationAngle значение FMath::DegreesToRadians((PhyllotaxyLocal.Flatten * 90) * FlattenDot)
1735         Записывает в Rotation значение FQuat(RotationAxis,RotationAngle)
1736         Записывает в BaseApicalDirection значение Rotation.RotateVector(BaseApicalDirection)
1737         Записывает в BaseAxillaryDirection значение Rotation.RotateVector(BaseAxillaryDirection)
1738         Записывает в BaseUpVector значение Rotation.RotateVector(BaseUpVector)
1742       Объявляет — FRandomStream RandomStream(Sprout->Bud.BudNumber + i + InGrowerParams.RandomSeed + 298);
1743       Объявляет — float RandomX = RandomStream.FRand();
1744       Объявляет — float RandomY = RandomStream.FRand();
1745       Записывает в RotationAngle значение FMath::DegreesToRadians(DirectionalParamsLocal.AxillaryRandomAngle)
1746       Объявляет — FVector AdjustedDirection = SampleDirectionCone(BaseApicalDirection,RotationAngle,RandomX, RandomY);
1747       Записывает в AdjustedDirection значение FMath::Lerp(AdjustedDirection,PhototropicDirection,PhototropismLocal.Axillary)
1748       Вызывает AdjustedDirection.Normalize()
1750       Записывает в RotationDihedral значение FQuat::FindBetweenVectors(BaseApicalDirection,AdjustedDirection)
1752       Записывает в BaseApicalDirection значение RotationDihedral.RotateVector(BaseApicalDirection)
1753       Записывает в BaseAxillaryDirection значение RotationDihedral.RotateVector(BaseAxillaryDirection)
1754       Записывает в BaseUpVector значение RotationDihedral.RotateVector(BaseUpVector)
1756       Вызывает check(Sprout->NextAxialElongations.IsValidIndex(i))
1759       Объявляет — FVector OldPosition = Sprout->Position;
1760       Объявляет — FVector NewPosition = OldPosition + (BaseApicalDirection * Sprout->NextAxialElongations[i]);
1762       Объявляет — float ParentDot = FVector::DotProduct(BaseApicalDirection, Bud.Direction.Apical);
1763       Объявляет — float AdjustedLateralMultiplier = Bud.LateralMeristem.Multiplier * (1/float(NumTriggered));
1764       Объявляет — float LateralMultiplier = FMath::Lerp(Bud.LateralMeristem.Multiplier,AdjustedLateralMultiplier,InGrowerParams.TrunkGrowth.WhorledRadiusImpact);
1766       Объявляет — UPVGrowerPoint* NewPoint = NewObject<UPVGrowerPoint>(Skeleton, UPVGrowerPoint::StaticClass(), NAME_None, RF_Transactional);
1770       Записывает в NewPoint->bNewBud значение true
1771       Записывает в NewPoint->Position значение NewPosition
1773       Записывает в NewPoint->Bud.Status значение FPVBudStatus{1,0,0,0,1,0,0,0,0,0}
1774       Записывает в NewPoint->Bud.HormoneLevels значение FPVBudHormoneLevels{1,1,Sprout->Bud.HormoneLevels.Ethylene,AuxinLocal.RadicalAuxin,0,0}
1775       Записывает в NewPoint->Bud.Development значение FPVBudDevelopment{Sprout->Bud.Development.Generation + 1,0,0,0,0,0}
1776       Записывает в NewPoint->Bud.Direction значение FPVBudDirection{BaseApicalDirection, BaseAxillaryDirection, BaseApicalDirection, BaseApicalDirection, BaseApicalDirection, BaseUpVector}
1777       Записывает в NewPoint->Bud.LateralMeristem значение FPVBudLateralMeristem(0,LateralMultiplier,0,0,ParentDot,(Sprout->LengthFromRoot + Sprout->NextAxialElongations[i]),0)
1778       Записывает в NewPoint->LengthFromRoot значение NewPoint->Bud.LateralMeristem.RootDistance
1779       Записывает в NewPoint->Bud.LightDetected значение Sprout->Bud.LightDetected
1781       Если (Sprout->Bud.Development.Generation > 1)
1783         Записывает в NewPoint->LengthFromTrunk значение GetLengthFromTrunk(Sprout, Sprout->NextAxialElongations[i])
1786       Записывает в NewPoint->SeedInfo значение Sprout->SeedInfo
1787       Вызывает NewPoint->Neighbors.Add(Sprout)
1788       Вызывает Sprout->Neighbors.Add(NewPoint)
1790       Вызывает check(Sprout->Primitive)
1791       Объявляет — UPVGrowerPrimitive* Primitive = NewObject<UPVGrowerPrimitive>(Skeleton, UPVGrowerPrimitive::StaticClass(), NAME_None, RF_Transactional);
1792       Записывает в Primitive->BranchParentNumber значение BranchNumber
1793       Записывает в Primitive->BranchSourceBudNumber значение Bud.BudNumber
1796       Записывает в Primitive->PlantNumber значение Sprout->Primitive->BranchNumber
1797       Записывает в Primitive->Parents значение Parents
1798       Записывает в Primitive->PlantNumber значение Sprout->Primitive->PlantNumber
1799       Записывает в Primitive->bNewBranch значение true
1800       Вызывает Skeleton->AddPoint(NewPoint, Primitive)
1802       Вызывает Skeleton->AddPrimitive(Primitive)
1804       Записывает в Bud.Status.Dormant значение 0
1813   Если (Sprout->Bud.Status.Codominant == 1)
1815     Вызывает CodominantGrowth(InGrowerParams, Sprout, Skeleton)
```

<a id="sym-311117"></a>

## FPVGrower::CodominantGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1820 · function

```
void FPVGrower::CodominantGrowth(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Sprout,UPVGrowerData * Skeleton)
```

AST · строки 1820–1826

```
1822 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::CodominantGrowth)
1824 Вызывает SetApicalDirectionForCodominantSprout(InGrowerParams, Sprout)
1825 Вызывает CodominantSprouting(InGrowerParams, Sprout, Skeleton)
```

<a id="sym-311118"></a>

## FPVGrower::SetApicalDirectionForCodominantSprout

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1828 · function

```
void FPVGrower::SetApicalDirectionForCodominantSprout(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Sprout)
```

AST · строки 1828–1878

```
1831 Объявляет — bool bFoundGuide = false;
1833 Объявляет — const auto& Bud = Sprout->Bud;
1836 Объявляет — int Generation = Bud.Development.Generation;
1838 Объявляет — FPVPhototropismParams PhototropismLocal;
1839 Вызывает InGrowerParams.GetPhototropism(PhototropismLocal, Generation)
1841 Объявляет — FPVDirectionalParams DirectionalParamsLocal;
1842 Вызывает InGrowerParams.GetDirectionalParams(DirectionalParamsLocal, Generation)
1846 Если (Bud.LightDetected.Collision == 1)
1848   Записывает в PhototropismLocal.Apical значение 1
1849   Записывает в PhototropismLocal.ApicalBias значение 0
1853 Если (Bud.Status.Seed == 1)
1855   Записывает в PhototropismLocal.Apical значение 0
1859 Объявляет — FVector LightDirection = FMath::Lerp(Bud.Direction.LightOptimal, Bud.Direction.LightSubOptimal, PhototropismLocal.ApicalBias);
1862 Объявляет — auto ApicalRandomAngle = FMath::DegreesToRadians(DirectionalParamsLocal.ApicalRandomAngle);
1863 Объявляет — float RandomSeedLocal = Bud.BudNumber + InGrowerParams.RandomSeed + 28776;
1864 Объявляет — FRandomStream RandomStream(RandomSeedLocal);
1865 Объявляет — float RandomX = RandomStream.FRand();
1866 Объявляет — float RandomY = RandomStream.FRand();
1867 Объявляет — FVector NextApicalDirection = SampleDirectionCone(Bud.Direction.Apical, ApicalRandomAngle, RandomX, RandomY);
1868 Записывает в NextApicalDirection значение FMath::Lerp(NextApicalDirection,LightDirection,PhototropismLocal.Apical)
1869 Вызывает NextApicalDirection.Normalize()
1872 Если (bFoundGuide && InGrowerParams.GuideSettings.bUse)
1874   Записывает в NextApicalDirection значение FMath::Lerp(NextApicalDirection,Bud.Direction.CurveGuide, InGrowerParams.GuideSettings.GuidFollowStrength)
1877 Записывает в Sprout->NextApicalDirection значение NextApicalDirection
```

<a id="sym-311119"></a>

## FPVGrower::CodominantSprouting

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1880 · function

```
void FPVGrower::CodominantSprouting(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Sprout,UPVGrowerData * Skeleton)
```

AST · строки 1880–1986

```
1882 Объявляет — auto& Bud = Sprout->Bud;
1884 Объявляет — int Generation = Bud.Development.Generation;
1886 Объявляет — FPVGrowerPhyllotaxyParams PhyllotaxyLocal;
1887 Вызывает InGrowerParams.GetPhyllotaxy(PhyllotaxyLocal, Generation)
1889 Объявляет — FPVGrowerBifurcationParams BifurcationLocal;
1890 Вызывает InGrowerParams.GetBifurcation(BifurcationLocal, Generation)
1892 Объявляет — int32 NumTriggered = Bud.Status.NumTriggered;
1894 Объявляет — float CodominantRotationDegreeBase = FMath::DegreesToRadians(NumTriggered == 0 ? 0 : 360.0f/NumTriggered);
1895 Объявляет — float CodominantAxilDegreeBase = -FMath::DegreesToRadians(BifurcationLocal.SplitAngle);
1896 Объявляет — float CodominantBiasDegreeBase = -FMath::DegreesToRadians((90.0 - BifurcationLocal.SplitAngle) * BifurcationLocal.SplitBias);
1898 Цикл — for (int i=0; i<NumTriggered; i++)
1903   Объявляет — FVector AxilRotationAxis = FVector::CrossProduct(Sprout->NextApicalDirection,Bud.Direction.Axillary);
1904   Вызывает AxilRotationAxis.Normalize()
1905   Объявляет — FMatrix AxilRotationMatrix = FQuat(AxilRotationAxis, CodominantAxilDegreeBase).ToMatrix();
1906   Объявляет — FVector AxilAdjustedApicalDirection = AxilRotationMatrix.TransformVector(Bud.Direction.Axillary);
1908   Объявляет — FMatrix VectorDihedralMatrix = FQuat::FindBetweenNormals(Bud.Direction.Apical.GetSafeNormal(), AxilAdjustedApicalDirection.GetSafeNormal()).ToMatrix();
1909   Объявляет — FVector CodominantAxillaryDirection = VectorDihedralMatrix.TransformVector(Bud.Direction.Axillary);
1910   Объявляет — FVector CodominantUpVecDirection = VectorDihedralMatrix.TransformVector(Bud.Direction.UpVector);
1912   Объявляет — float CodominantRotationDegree = CodominantRotationDegreeBase*i;
1913   Объявляет — FMatrix CodominantRotationMatrix = FQuat(Sprout->NextApicalDirection, CodominantRotationDegree).ToMatrix();
1914   Объявляет — FVector CodominantApicalDirection = CodominantRotationMatrix.TransformVector(AxilAdjustedApicalDirection);
1915   Записывает в CodominantAxillaryDirection значение CodominantRotationMatrix.TransformVector(CodominantAxillaryDirection)
1916   Записывает в CodominantUpVecDirection значение CodominantRotationMatrix.TransformVector(CodominantUpVecDirection)
1918   Объявляет — FVector BiasRotationAxis = FVector::CrossProduct(Sprout->NextApicalDirection,Bud.Direction.Axillary);
1919   Вызывает BiasRotationAxis.Normalize()
1920   Объявляет — FMatrix BiasRotationMatrix = FQuat(BiasRotationAxis, CodominantBiasDegreeBase).ToMatrix();
1921   Объявляет — FVector BiasAdjustedApicalDirection = BiasRotationMatrix.TransformVector(CodominantApicalDirection);
1922   Записывает в CodominantAxillaryDirection значение BiasRotationMatrix.TransformVector(CodominantAxillaryDirection)
1923   Записывает в CodominantUpVecDirection значение BiasRotationMatrix.TransformVector(CodominantUpVecDirection)
1925   Объявляет — FVector BaseApicalDirection = BiasAdjustedApicalDirection;
1926   Объявляет — FVector BaseAxillaryDirection = CodominantAxillaryDirection;
1927   Объявляет — FVector BaseUpVector = CodominantUpVecDirection;
1929   Вызывает check(Sprout->NextAxialElongations.IsValidIndex(i))
1932   Объявляет — FVector OldPosition = Sprout->Position;
1933   Объявляет — FVector NewPosition = OldPosition + (BaseApicalDirection * Sprout->NextAxialElongations[i]);
1934   Объявляет — int32 BranchNumber = Sprout->Primitive->BranchNumber;
1935   Объявляет — TArray<int32> Parents = Sprout->Primitive->Parents;
1937   Объявляет — float ParentDot = FVector::DotProduct(BaseApicalDirection, Bud.Direction.Apical);
1938   Объявляет — float AdjustedLateralMultiplier = Bud.LateralMeristem.Multiplier * (1/float(NumTriggered));
1939   Объявляет — float LateralMultiplier = FMath::Lerp(Bud.LateralMeristem.Multiplier,AdjustedLateralMultiplier, InGrowerParams.TrunkGrowth.WhorledRadiusImpact);
1942   Объявляет — UPVGrowerPoint* NewPoint = NewObject<UPVGrowerPoint>(Skeleton, UPVGrowerPoint::StaticClass(), NAME_None, RF_Transactional);
1946   Записывает в NewPoint->bNewBud значение true
1947   Записывает в NewPoint->Position значение NewPosition
1949   Записывает в NewPoint->Bud.Status значение FPVBudStatus{1,0,0,0,1,0,0,0,0,0}
1950   Записывает в NewPoint->Bud.HormoneLevels значение FPVBudHormoneLevels{1,1,Bud.HormoneLevels.AxillaryInhibition,Bud.HormoneLevels.Radical / 2.0f,0,0}
1951   Записывает в NewPoint->Bud.Development значение FPVBudDevelopment{Sprout->Bud.Development.Generation,0,Bud.Development.BranchAge,0,0,0}
1952   Записывает в NewPoint->Bud.Direction значение FPVBudDirection{BaseApicalDirection, BaseAxillaryDirection, BaseApicalDirection, BaseApicalDirection, BaseApicalDirection, BaseUpVector}
1953   Записывает в NewPoint->Bud.LateralMeristem значение FPVBudLateralMeristem(0,LateralMultiplier,0,0,ParentDot,(Sprout->LengthFromRoot + Sprout->NextAxialElongations[i]),0)
1954   Записывает в NewPoint->LengthFromRoot значение NewPoint->Bud.LateralMeristem.RootDistance
1955   Записывает в NewPoint->Bud.LightDetected значение Sprout->Bud.LightDetected
1957   Если (Sprout->Bud.Development.Generation > 1)
1959     Записывает в NewPoint->LengthFromTrunk значение GetLengthFromTrunk(Sprout, Sprout->NextAxialElongations[i])
1962   Записывает в NewPoint->SeedInfo значение Sprout->SeedInfo
1963   Вызывает check(Sprout->Primitive)
1964   Вызывает NewPoint->Neighbors.Add(Sprout)
1965   Вызывает Sprout->Neighbors.Add(NewPoint)
1966   Объявляет — UPVGrowerPrimitive* Primitive = Sprout->Primitive;
1968   Если (i > 0)
1970     Записывает в Primitive значение NewObject<UPVGrowerPrimitive>(Skeleton, UPVGrowerPrimitive::StaticClass(), NAME_None, RF_Transactional)
1971     Записывает в Primitive->BranchParentNumber значение BranchNumber
1972     Записывает в Primitive->BranchSourceBudNumber значение Bud.BudNumber
1973     Записывает в Primitive->PlantNumber значение Sprout->Primitive->PlantNumber
1974     Записывает в Primitive->Parents значение Parents
1975     Вызывает Primitive->Parents.Add(BranchNumber)
1976     Записывает в Primitive->bNewBranch значение true
1977     Записывает в NewPoint->Primitive значение Primitive
1979     Вызывает Skeleton->AddPrimitive(Primitive)
1982   Вызывает Skeleton->AddPoint(NewPoint, Primitive)
1984   Записывает в Bud.Status.Dormant значение 0
```

<a id="sym-311120"></a>

## FPVGrower::PostGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1988 · function

```
void FPVGrower::PostGrowth(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton)
```

AST · строки 1988–2114

```
1990 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::PostGrowth)
1992 Объявляет — TArray<UPVGrowerPoint*> NewBuds = Skeleton->Points.FilterByPredicate([](UPVGrowerPoint* p) { return p->bNewBud; });
1998 Объявляет — TArray<UPVGrowerPrimitive*> NewPrimitives = Skeleton->Primitives.FilterByPredicate([](UPVGrowerPrimitive* prim) { return prim->bNewBranch; });
2004 Перебор — for (auto NewPrimitive : NewPrimitives)
2006   Перебор — for (auto Parent : NewPrimitive->Parents)
2008     Если (UPVGrowerPrimitive* ParentPrimitive = Skeleton->GetPrimitive(Parent))
2010       Вызывает ParentPrimitive->Children.Add(NewPrimitive->BranchNumber)
2037 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Grower::FindNegibhoursForNewBuds)
2038 Перебор — for (auto Bud : NewBuds)
2040   Объявляет — auto CurrentBud = Bud;
2041   Объявляет — UPVGrowerPoint* PrevBud = nullptr;
2042   Цикл с условием — while (CurrentBud)
2044     Если (CurrentBud->Neighbors.Num() > 0)
2046       Если (PrevBud != CurrentBud->Neighbors[0])
2048         Записывает в PrevBud значение CurrentBud
2049         Записывает в CurrentBud->Neighbors[0]->bLateralAppend значение true
2050         Записывает в CurrentBud значение CurrentBud->Neighbors[0]
2052       Иначе
2055         Выходит из ближайшего цикла или switch — break;
2059     Если (CurrentBud->Bud.Status.Seed == 1 || CurrentBud->Neighbors.Num() == 0)
2061       Записывает в CurrentBud значение nullptr
2067 Перебор — for (auto Point : Skeleton->Points)
2069   Если (Point->bLateralAppend)
2071     Объявляет — FPVTrunkGrowthParams LateralElongationLocal = InGrowerParams.TrunkGrowth;
2072     Объявляет — FPVAuxinParams AuxinLocal = InGrowerParams.Auxin;
2074     Если (Point->Bud.Development.Generation > 1)
2077       Записывает в AuxinLocal значение InGrowerParams.Auxin
2080     Объявляет — float Elongation = LateralElongationLocal.IncrementalRadius;
2081     Объявляет — float SeedScaleAdjustedLateralElongation = Elongation * Point->SeedInfo.PScaleRatio;
2082     Записывает в Elongation значение FMath::Lerp(Elongation, SeedScaleAdjustedLateralElongation, LateralElongationLocal.SeedScaleEffect)
2084     Обновляет Elongation операцией *= с Point->Bud.LateralMeristem.Multiplier
2085     Обновляет Point->Bud.LateralMeristem.LateralMeristem операцией += с Elongation
2086     Обновляет Point->Bud.Development.RelativeBudAge операцией += с 1
2088     Записывает в Point->Bud.HormoneLevels.Apical значение FMath::Lerp(Point->Bud.HormoneLevels.Apical,0,AuxinLocal.AuxinFalloff)
2089     Записывает в Point->Bud.HormoneLevels.Axillary значение FMath::Lerp(Point->Bud.HormoneLevels.Axillary,0,0.1)
2090     Записывает в Point->Bud.HormoneLevels.AxillaryInhibition значение FMath::Lerp(Point->Bud.HormoneLevels.AxillaryInhibition,0,0.1)
2091     Обновляет Point->Bud.HormoneLevels.Ethylene операцией += с InGrowerParams.Foliage.EthyleneBuildup
2093   Иначе
2093     Если (Point->bNewBud)
2095       Обновляет Point->Bud.Development.RelativeBudAge операцией += с 1
2097     Иначе
2097       Если (Point->Bud.Status.Inactive == 1)
2099         Объявляет — float Ethylene = InGrowerParams.Foliage.EthyleneBuildup;
2100         Обновляет Ethylene операцией *= с 0.5
2101         Обновляет Point->Bud.HormoneLevels.Ethylene операцией += с FMath::Clamp(Ethylene,0,1)
2104   Записывает в Point->Bud.HormoneLevels.Ethylene значение FMath::Clamp(Point->Bud.HormoneLevels.Ethylene, 0,1)
2107 Перебор — for (UPVGrowerPrimitive* prim : NewPrimitives)
2109   Если (auto Point = Skeleton->GetPoint(prim->BranchSourceBudNumber))
2111     Вызывает prim->InsertBranchBud(Point, 0)
```

<a id="sym-311121"></a>

## FPVGrower::PostGrowth::__anon381b59650302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1993 · function

```
FPVGrower::PostGrowth::__anon381b59650302(UPVGrowerPoint* p)
```

Лямбда AST · строки 1993–1995

```
1992 Захват лямбды — []
1994 Возвращает p->bNewBud
```

<a id="sym-311122"></a>

## FPVGrower::PostGrowth::__anon381b59650402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 1999 · function

```
FPVGrower::PostGrowth::__anon381b59650402(UPVGrowerPrimitive* prim)
```

Лямбда AST · строки 1999–2001

```
1998 Захват лямбды — []
2000 Возвращает prim->bNewBranch
```

<a id="sym-311123"></a>

## FPVGrower::ApplyGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2116 · function

```
void FPVGrower::ApplyGravity(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton)
```

AST · строки 2116–2120

```
2118 Вызывает ApplyDavinciWeight(Skeleton, InGrowerParams.GravityParams, InGrowerParams.TrunkGrowth)
2119 Вызывает ApplyGravityWeight(Skeleton, InGrowerParams.GravityParams, InGrowerParams.Foliage, InGrowerParams.TrunkGrowth, InGrowerParams.AgeSenescence)
```

<a id="sym-311124"></a>

## FPVGrower::ApplyDavinciWeight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2122 · function

```
void FPVGrower::ApplyDavinciWeight(UPVGrowerData * Skeleton,const FPVGrowerGravityParams & InGravityParams,const FPVTrunkGrowthParams & InLateralParams)
```

AST · строки 2122–2176

```
2124 Объявляет — TArray<int> RootBudNumbers;
2125 Объявляет — TArray<float> RootBudDavinciMeristemArray;
2126 Объявляет — int BudNumber = 0;
2128 Объявляет — TArray<UPVGrowerPrimitive*> SortedPrimitives = Skeleton->Primitives;
2129 Вызывает SortedPrimitives.Sort([](const UPVGrowerPrimitive& A, const UPVGrowerPrimitive& B) { return A.BranchNumber > B.BranchNumber; })
2134 Перебор — for (auto Primitive : SortedPrimitives)
2136   Объявляет — TArray<int32> Points = Primitive->BranchBuds;
2137   Вызывает Algo::Reverse(Points)
2139   Объявляет — float DavinciMeristem = 0;
2141   Перебор — for (auto BranchPoint : Points)
2143     Если (UPVGrowerPoint* Point = Skeleton->GetPoint(BranchPoint))
2145       Объявляет — FPVBud& Bud = Point->Bud;
2147       Объявляет — float LateralElongation = InLateralParams.IncrementalRadius;
2148       Объявляет — float LateralMultiplier = Bud.LateralMeristem.Multiplier;
2149       Объявляет — float LateralElongationSeedScaleEffect = InLateralParams.SeedScaleEffect;
2150       Объявляет — float SeedScaleRatio = Point->SeedInfo.PScaleRatio;
2152       Объявляет — float SeedScaleAdjustedLateralElongation = LateralElongation * SeedScaleRatio;
2153       Записывает в LateralElongation значение FMath::Lerp(LateralElongation, SeedScaleAdjustedLateralElongation, LateralElongationSeedScaleEffect)
2154       Объявляет — float LateralMeristem = LateralElongation * LateralMultiplier;
2155       Обновляет DavinciMeristem операцией += с LateralMeristem
2158       Записывает в BudNumber значение Bud.BudNumber
2159       Объявляет — int BudNumberArrayPosition = RootBudNumbers.Find(BudNumber);
2160       Если (BudNumberArrayPosition >= 0)
2162         Объявляет — float RootBudDavinciMeristem = RootBudDavinciMeristemArray[BudNumberArrayPosition];
2163         Обновляет DavinciMeristem операцией += с RootBudDavinciMeristem
2167       Записывает в Bud.LateralMeristem.Davinci значение DavinciMeristem
2173   Вызывает RootBudNumbers.Add(BudNumber)
2174   Вызывает RootBudDavinciMeristemArray.Add(DavinciMeristem)
```

<a id="sym-311125"></a>

## FPVGrower::ApplyDavinciWeight::__anon381b59650502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2130 · function

```
FPVGrower::ApplyDavinciWeight::__anon381b59650502(const UPVGrowerPrimitive& A, const UPVGrowerPrimitive& B)
```

Лямбда AST · строки 2130–2132

```
2129 Захват лямбды — []
2131 Возвращает A.BranchNumber > B.BranchNumber
```

<a id="sym-311126"></a>

## GetAdjustedMeristem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2178 · function

```
void GetAdjustedMeristem(UPVGrowerPoint * Point,FPVPointGravityAttribute & GravityAttribute)
```

AST · строки 2178–2192

```
2180 Объявляет — FPVBud& Bud = Point->Bud;
2181 Объявляет — float Segment_length = 0;
2183 Если (Point->Neighbors.Num() > 0)
2185   Объявляет — FVector NeighbourPos = Point->Neighbors[0]->Position;
2186   Записывает в Segment_length значение FVector::Dist(NeighbourPos , Point->Position)
2189 Объявляет — float AdjustedLateralMeristem = Bud.LateralMeristem.LateralMeristem * Segment_length;
2190 Записывает в GravityAttribute.Weight значение AdjustedLateralMeristem
2191 Записывает в GravityAttribute.Radius значение Bud.LateralMeristem.LateralMeristem
```

<a id="sym-311127"></a>

## GravityOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2194 · function

```
void GravityOverride(const FPVGrowerGravityParams & GravityParams,UPVGrowerPoint * Point,FPVPointGravityAttribute & GravityAttribute)
```

AST · строки 2194–2234

```
2196 Объявляет — float GravityOverride = 1;
2205 Объявляет — FPVBud& Bud = Point->Bud;
2206 Объявляет — int bInput = Point->bInput;
2207 Если (Bud.Development.Generation == 1 || bInput)
2209   Объявляет — float CellDensityCore = GravityParams.TrunkReinforcement;
2210   Объявляет — float CellDensityInput = GravityParams.InputReinforcement;
2211   Объявляет — float CellDensityModifier = 0;
2212   Если (Bud.Development.Generation == 1 && bInput)
2214     Записывает в CellDensityModifier значение FMath::Max(CellDensityCore,CellDensityInput)
2216   Иначе
2216     Если (Bud.Development.Generation == 1)
2218       Записывает в CellDensityModifier значение CellDensityCore
2220     Иначе
2220       Если (bInput)
2222         Записывает в CellDensityModifier значение CellDensityInput
2225   Записывает в GravityOverride значение GravityOverride * ( 1 - CellDensityModifier)
2228 Если (!Point->bLateralAppend && !Point->bNewBud)
2230   Записывает в GravityOverride значение 0
2233 Записывает в GravityAttribute.GravityOverride значение GravityOverride
```

<a id="sym-311128"></a>

## FPVGrower::ApplyGravityWeight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2236 · function

```
void FPVGrower::ApplyGravityWeight(UPVGrowerData * Skeleton,const FPVGrowerGravityParams & InGravityParams,const FPVFoliageParams & InFoliage,const FPVTrunkGrowthParams & InAxialParams,const FPVAgeSenescenceParams & InAgeSenescence)
```

AST · строки 2236–2279

```
2238 Объявляет — TArray<FPVPointGravityAttribute> GravityAttributes;
2240 Перебор — for (auto Point : Skeleton->Points)
2242   Объявляет — FPVPointGravityAttribute PointGravityAttribute;
2243   Объявляет — FPVBud& Bud = Point->Bud;
2244   Вызывает GetAdjustedMeristem(Point, PointGravityAttribute)
2245   Вызывает GravityOverride(InGravityParams, Point, PointGravityAttribute)
2247   Записывает в PointGravityAttribute.Generation значение Bud.Development.Generation
2248   Записывает в PointGravityAttribute.BudAge значение Bud.Development.BudAge
2249   Записывает в PointGravityAttribute.LeafWeight значение Bud.HormoneLevels.Ethylene < InFoliage.EthyleneThreshold ? (InGravityParams.FoliageWeight * 0.1) : 0
2251   Записывает в PointGravityAttribute.Position значение Point->Position
2252   Записывает в PointGravityAttribute.Direction значение Bud.Direction.Apical
2253   Записывает в PointGravityAttribute.Up значение Bud.Direction.UpVector
2254   Записывает в PointGravityAttribute.Length значение 0.0
2255   Вызывает PointGravityAttribute.ChildPoints.Add(Bud.BudNumber)
2256   Вызывает GravityAttributes.Add(PointGravityAttribute)
2260 Вызывает AttributeAccumulation(Skeleton, GravityAttributes, InGravityParams, InAxialParams)
2261 Вызывает ComputeGravity(Skeleton, GravityAttributes, InGravityParams)
2262 Вызывает UpdatePositions(Skeleton, GravityAttributes)
2263 Вызывает RealignVectors(Skeleton)
2267 Объявляет — TArray<int32> BrokenPrimitives;
2268 Вызывает GravityBreakRoot(Skeleton,BrokenPrimitives, InGravityParams)
2269 Вызывает RemoveBrokenBranches(Skeleton,BrokenPrimitives)
2271 Вызывает BranchBreak(Skeleton, InAgeSenescence, InGravityParams)
2273 Объявляет — TArray<UPVGrowerPrimitive*> Adopters;
2274 Вызывает FindAdopters(Skeleton, Adopters)
2275 Вызывает AdoptOrphans(Skeleton, Adopters)
2277 Вызывает GroundHitBehaviour(Skeleton, InGravityParams)
2278 Вызывает DeactivateBrokenBuds(Skeleton, InAgeSenescence)
```

<a id="sym-311129"></a>

## FPVGrower::ComputeGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2281 · function

```
void FPVGrower::ComputeGravity(UPVGrowerData * Skeleton,TArray<FPVPointGravityAttribute> & GravityAttributes,const FPVGrowerGravityParams & InGravityParams)
```

AST с фрагментами · строки 2281–2347

```
2283 Объявляет — auto Primitives = Skeleton->Primitives;
2286 Перебор — for (auto Primitive : Primitives)
2288   Объявляет — TArray<int32> Points = Primitive->BranchBuds;
2289   Вызывает check(Points.Num() > 0)
2291   Цикл — for (int32 i = 0; i < Points.Num(); i++)
2293     Объявляет — int32 PointIndex = Skeleton->GetPointIndex(Points[i]);
2294     Объявляет — int32 NextPointIndex = INDEX_NONE;
2295     Если (Points.IsValidIndex(i + 1))
2297       Записывает в NextPointIndex значение Skeleton->GetPointIndex(Points[i + 1])
2299     Объявляет — int32 PrevPointIndex = INDEX_NONE;
2300     Если (Points.IsValidIndex(i - 1))
2302       Записывает в PrevPointIndex значение Skeleton->GetPointIndex(Points[i - 1])
2304     Объявляет — bool bValidNextIndex = NextPointIndex != INDEX_NONE && GravityAttributes.IsValidIndex(NextPointIndex);
2305     Объявляет — bool bValidPreviousIndex = PrevPointIndex != INDEX_NONE && GravityAttributes.IsValidIndex(PrevPointIndex);
2308     Если (!GravityAttributes.IsValidIndex(PointIndex))
2310       Переходит к следующей итерации — continue;
2313     Объявляет — FPVPointGravityAttribute& CurrentAttribute = GravityAttributes[PointIndex];
2314     Объявляет — FPVPointGravityAttribute AttributeToUse = CurrentAttribute;
2316     Если (NextPointIndex != INDEX_NONE && GravityAttributes.IsValidIndex(NextPointIndex))
2318       Записывает в AttributeToUse.Direction значение GravityAttributes[NextPointIndex].Position - AttributeToUse.Position
2320     Иначе
2320       Если (i == Points.Num() - 1 && bValidPreviousIndex)
2322         Записывает в AttributeToUse.Direction значение AttributeToUse.Position - GravityAttributes[PrevPointIndex].Position
2324     Вызывает AttributeToUse.Direction.Normalize()
2326     Если (bValidPreviousIndex)
2328       Записывает в AttributeToUse.Up значение (i != 1) ? GravityAttributes[PrevPointIndex].Up : AttributeToUse.Up
2329       Записывает в AttributeToUse.Direction значение (i == Points.Num() -1) || !GravityAttributes.IsValidIndex(NextPointIndex) ? (CurrentAttribute.Position - GravityAttributes[PrevPointIndex].Position).GetSafeNormal() : (GravityAttributes[NextPointIndex].Position - CurrentAttribute.Position).GetSafeNormal()
2333     Если (i == 0 && bValidNextIndex)
2335       Объявляет — FPVPointGravityAttribute& NextGravityAttribute = GravityAttributes[NextPointIndex];
2336       Записывает в AttributeToUse.Up значение NextGravityAttribute.Up
2337       Записывает в AttributeToUse.Weight значение NextGravityAttribute.Weight
2338       Записывает в AttributeToUse.Length значение NextGravityAttribute.Length
2339       Записывает в AttributeToUse.BudAge значение NextGravityAttribute.BudAge
2340       Записывает в AttributeToUse.ChildPoints значение NextGravityAttribute.ChildPoints
2343     Объявляет — FQuat Quat = CreateGravityMatrix(AttributeToUse, InGravityParams);
2344     Вызывает RotateChildPoints(Skeleton, GravityAttributes, CurrentAttribute, Quat)
```

<a id="sym-311130"></a>

## FPVGrower::CreateGravityMatrix

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2349 · function

```
FQuat FPVGrower::CreateGravityMatrix(const FPVPointGravityAttribute & Attribute,const FPVGrowerGravityParams & InGravityParams)
```

AST · строки 2349–2379

```
2351 Объявляет — float GravityDot = FMath::GetMappedRangeValueClamped(FVector2D(0,1), FVector2D(1,0), FMath::Abs(FVector::DotProduct(Attribute.Direction, FVector(0, 0, -1))));
2352 Записывает в GravityDot значение FMath::Clamp(FMath::Acos(1 - GravityDot),0,1)
2353 Объявляет — const float ClampedLength = FMath::Clamp(Attribute.Length,0.0001,Attribute.Length);
2354 Объявляет — const float AdjustedLength = ClampedLength * GravityDot;
2356 Объявляет — const float RelativeAge = FMath::GetMappedRangeValueClamped(FVector2f(0,InGravityParams.CellDevelopmentTime), FVector2f(0,1) ,Attribute.BudAge);
2358 Объявляет — const float ModulusOfElasticity = FMath::GetMappedRangeValueClamped(FVector2f(0,1),FVector2f(InGravityParams.CellDensity.GetLowerBoundValue(),InGravityParams.CellDensity.GetUpperBoundValue()) , RelativeAge);
2359 Объявляет — const float PointLoad = ((Attribute.Weight * InGravityParams.CellWeight) + Attribute.LeafWeight) * (InGravityParams.GravitationalForce * Attribute.GravityOverride);
2363 Объявляет — const float MomentOfInertia = FMath::Pow(0.5 * PI * Attribute.Radius,4);
2366 Объявляет — const float Force = FMath::Pow((PointLoad * AdjustedLength), 3);
2367 Объявляет — const float Resistance = 3 * (ModulusOfElasticity * MomentOfInertia);
2368 Объявляет — const float Displacement = Force / Resistance;
2373 Объявляет — FVector RotationAxis = FVector::CrossProduct(Attribute.Direction,FVector(0, 0,-1));
2374 Вызывает RotationAxis.Normalize()
2376 Объявляет — float RotationAngle = FMath::Clamp(FMath::Asin(Displacement/ClampedLength),0,0.5);
2378 Возвращает FQuat(RotationAxis, RotationAngle)
```

<a id="sym-311131"></a>

## FPVGrower::RotateChildPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2381 · function

```
void FPVGrower::RotateChildPoints(UPVGrowerData * Skeleton,TArray<FPVPointGravityAttribute> & GravityAttributes,FPVPointGravityAttribute & Attribute,const FQuat & Quat)
```

AST · строки 2381–2408

```
2383 Объявляет — TArray<int> ChildPoints = Attribute.ChildPoints;
2385 Цикл — for (int i=ChildPoints.Num() -2 ; i >= 0; i--)
2387   Объявляет — const int Point = Skeleton->GetPointIndex(ChildPoints[i]);
2389   Если (GravityAttributes.IsValidIndex(Point))
2391     Объявляет — FPVPointGravityAttribute& ChildAttribute = GravityAttributes[Point];
2392     Объявляет — const FVector AdjustedPos = Quat.RotateVector(ChildAttribute.Position - Attribute.Position) + Attribute.Position;
2393     Объявляет — const FVector AdjustedDir = Quat.RotateVector(ChildAttribute.Direction);
2394     Объявляет — const FVector AdjustedUp = Quat.RotateVector(ChildAttribute.Up);
2395     Объявляет — const float InDot = FVector::DotProduct(ChildAttribute.Direction.GetSafeNormal(),FVector::UpVector);
2396     Объявляет — const float OutDot = FVector::DotProduct(AdjustedDir.GetSafeNormal(),FVector::UpVector) - 0.001;
2398     Если (OutDot > InDot && InDot < 0)
2400       Записывает в ChildAttribute.Weight значение 2
2403     Записывает в ChildAttribute.Position значение AdjustedPos
2404     Записывает в ChildAttribute.Direction значение AdjustedDir
2405     Записывает в ChildAttribute.Up значение AdjustedUp
```

<a id="sym-311132"></a>

## FPVGrower::UpdatePositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2410 · function

```
void FPVGrower::UpdatePositions(UPVGrowerData * Skeleton,const TArray<FPVPointGravityAttribute> & GravityAttributes)
```

AST · строки 2410–2419

```
2412 Цикл — for (int32 i = 0; i < Skeleton->Points.Num(); i++)
2414   Если (GravityAttributes.IsValidIndex(i))
2416     Записывает в Skeleton->Points[i]->Position значение GravityAttributes[i].Position
```

<a id="sym-311133"></a>

## GetBranchPrimitives

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2421 · function

```
TArray<TObjectPtr<UPVGrowerPrimitive>> GetBranchPrimitives(UPVGrowerData * Skeleton)
```

AST · строки 2421–2439

```
2423 Объявляет — TMap<TObjectPtr<UPVGrowerPrimitive>, int32> Parents;
2424 Вызывает Parents.Reserve(Skeleton->Primitives.Num())
2425 Объявляет — TArray<TObjectPtr<UPVGrowerPrimitive>> Primitives;
2426 Цикл — for (int i=0; i<Skeleton->Primitives.Num(); i++)
2428   Объявляет — TArray<int> BranchParents = Skeleton->Primitives[i]->Parents;
2429   Вызывает Parents.FindOrAdd(Skeleton->Primitives[i], BranchParents.Num())
2432 Вызывает Parents.ValueSort([](int32 a, int32 b) { return a < b; })
2437 Вызывает Parents.GetKeys(Primitives)
2438 Возвращает Primitives
```

<a id="sym-311134"></a>

## GetBranchPrimitives::__anon381b59650602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2433 · function

```
GetBranchPrimitives::__anon381b59650602(int32 a, int32 b)
```

Лямбда AST · строки 2433–2435

```
2432 Захват лямбды — []
2434 Возвращает a < b
```

<a id="sym-311135"></a>

## FPVGrower::AttributeAccumulation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2441 · function

```
void FPVGrower::AttributeAccumulation(UPVGrowerData * Skeleton,TArray<FPVPointGravityAttribute> & GravityAttributes,const FPVGrowerGravityParams & InGravityParams,const FPVTrunkGrowthParams & InAxialParams)
```

AST с фрагментами · строки 2441–2532

```
2443 Объявляет — auto Primitives = GetBranchPrimitives(Skeleton);
2444 Перебор — for (auto Primitive : Primitives)
2446   Объявляет — TArray<int32> Points = Primitive->BranchBuds;
2447   Вызывает Algo::Reverse(Points)
2449   Вызывает check(Points.Num() > 0)
2450   Объявляет — auto SourceIndex = Skeleton->GetPointIndex(Points[0]);
2451   Вызывает check(GravityAttributes.IsValidIndex(SourceIndex))
2452   Объявляет — FVector PrevPos = GravityAttributes[SourceIndex].Position;
2453   Объявляет — float PrevWeight = 0.0f;
2454   Объявляет — float PrevLeafWeight = 0.0f;
2455   Объявляет — bool bHitGround = false;
2456   Объявляет — TArray<int> PrevChildPTs;
2458   Объявляет — int J = 0;
2459   Перебор — for (auto BranchPoint : Points)
2461     Объявляет — int PointIndex = Skeleton->GetPointIndex(BranchPoint);
2462     Объявляет — int NextPointIndex = INDEX_NONE;
2463     Если (Points.IsValidIndex(J + 1))
2465       Записывает в NextPointIndex значение Skeleton->GetPointIndex(Points[J + 1])
2468     Если (Skeleton->Points.IsValidIndex(PointIndex) && GravityAttributes.IsValidIndex(PointIndex))
2470       Объявляет — UPVGrowerPoint* Point = Skeleton->Points[PointIndex];
2471       Объявляет — FPVBud& Bud = Point->Bud;
2473       Объявляет — TArray<int> CurrChildPTs = GravityAttributes[PointIndex].ChildPoints;
2475       Если (J == 0)
2477         Записывает в PrevChildPTs значение CurrChildPTs
2479       Иначе
2481         Перебор — for (auto Child : CurrChildPTs)
2483           Вызывает PrevChildPTs.AddUnique(Child)
2486       Объявляет — FVector CurrPos = GravityAttributes[PointIndex].Position;
2487       Объявляет — float CurrLength = (CurrPos - PrevPos).Length();
2488       Объявляет — int RootPT = GravityAttributes[PointIndex].Generation == 1 && PointIndex == Skeleton->GetPointIndex(Points[Points.Num() -1]) ? 1 : 0;
2491       Если (RootPT == 0 && CurrPos.Z < (InAxialParams.SegmentLength*0.5) && InGravityParams.HitGroundBehaviour == EPVHitGroundBehaviour::Deflect)
2493         Записывает в GravityAttributes[PointIndex].LeafWeight значение 0
2494         Записывает в bHitGround значение true
2495         Если (CurrPos.Z < 0 && GravityAttributes.IsValidIndex(NextPointIndex))
2497           Объявляет — FVector NextPos = GravityAttributes[NextPointIndex].Position;
2498           Объявляет — FVector Dir = CurrPos - NextPos;
2499           Объявляет — FVector FlatDir = FVector(Dir.X,Dir.Y, 0) * Dir.Length();
2500           Вызывает FlatDir.Normalize()
2501           Записывает в GravityAttributes[PointIndex].Position значение NextPos + FlatDir
2506       Объявляет — float AccumulatedWeight = 0.0f;
2507       Объявляет — float AccumulatedLeafWeight = 0.0f;
2508       Если (!bHitGround)
2510         Записывает в AccumulatedWeight значение GravityAttributes[PointIndex].Weight + PrevWeight
2512         Записывает в AccumulatedLeafWeight значение GravityAttributes[PointIndex].LeafWeight + (PrevLeafWeight/ (J+1*2))
2515       Записывает в PrevPos значение CurrPos
2516       Записывает в PrevWeight значение AccumulatedWeight
2517       Записывает в PrevLeafWeight значение AccumulatedLeafWeight
2518       Записывает в GravityAttributes[PointIndex].Weight значение AccumulatedWeight
2519       Записывает в GravityAttributes[PointIndex].Length значение CurrLength
2520       Записывает в GravityAttributes[PointIndex].ChildPoints значение PrevChildPTs
2521       Объявляет — FString ChildStr = "";
2522       Перебор — for (auto Child : PrevChildPTs)
2524         Записывает в ChildStr значение FString::Format(TEXT("{0} {1}"), {ChildStr, Child})
2527       Операция — J++
```

<a id="sym-311136"></a>

## FPVGrower::RealignVectors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2534 · function

```
void FPVGrower::RealignVectors(UPVGrowerData * Skeleton)
```

AST с фрагментами · строки 2534–2565

```
2536 Объявляет — auto Primitives = GetBranchPrimitives(Skeleton);
2537 Перебор — for (auto Primitive : Primitives)
2539   Объявляет — TArray<int32> Points = Primitive->BranchBuds;
2540   Вызывает check(Points.Num() > 0)
2542   Цикл — for (int32 i = 1; i < Points.Num(); i++)
2544     Объявляет — int Point = Skeleton->GetPointIndex(Points[i]);
2546     Объявляет — int PrevPoint = Points.IsValidIndex(i-1) ? Skeleton->GetPointIndex(Points[i -1]) : Point;
2547     Объявляет — FVector CurrPos = Skeleton->Points[Point]->Position;
2548     Объявляет — FVector PrevPos = Skeleton->Points.IsValidIndex(PrevPoint) ? Skeleton->Points[PrevPoint]->Position : FVector::Zero();
2549     Объявляет — FVector NewApical = (CurrPos - PrevPos).GetSafeNormal();
2550     Объявляет — auto& Bud = Skeleton->Points[Point]->Bud;
2554     Если (Bud.Status.Seed == 1)
2556       Переходит к следующей итерации — continue;
2558     Объявляет — FVector& Apical = Bud.Direction.Apical;
2559     Объявляет — FQuat AlignDihedral = FQuat::FindBetweenVectors(Apical, NewApical);
2560     Записывает в Apical значение NewApical
2561     Записывает в Bud.Direction.Axillary значение AlignDihedral.RotateVector(Bud.Direction.Axillary)
2562     Записывает в Bud.Direction.UpVector значение AlignDihedral.RotateVector(Bud.Direction.UpVector)
```

<a id="sym-311137"></a>

## FPVGrower::GravityBreakRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2570 · function

```
void FPVGrower::GravityBreakRoot(UPVGrowerData * Skeleton,TArray<int32> & BrokenPrimitives,const FPVGrowerGravityParams & InGravityParams)
```

AST · строки 2570–2607

```
2572 Цикл — for (int i=0; i<Skeleton->Primitives.Num(); i++)
2574   Объявляет — auto Primitive = Skeleton->Primitives[i];
2575   Объявляет — UPVGrowerPoint* RootPoint = nullptr;
2576   Объявляет — UPVGrowerPoint* FirstPoint = nullptr;
2578   Если (Primitive->BranchBuds.IsValidIndex(0) && Primitive->BranchBuds.IsValidIndex(1))
2580     Записывает в RootPoint значение Skeleton->GetPoint(Primitive->BranchBuds[0])
2581     Записывает в FirstPoint значение Skeleton->GetPoint(Primitive->BranchBuds[1])
2584   Объявляет — bool bIgnoreBreak = false;
2586   Если (RootPoint)
2588     Записывает в bIgnoreBreak значение RootPoint->IgnoreGravityBreak > 0.5
2591   Если (!bIgnoreBreak && RootPoint && FirstPoint)
2593     Объявляет — FPVBud& RootBud = RootPoint->Bud;
2594     Объявляет — FPVBud& FirstBud = FirstPoint->Bud;
2596     Объявляет — float GravityParentChildDot = FVector::DotProduct(FirstBud.Direction.Apical, RootBud.Direction.Apical);
2597     Объявляет — float GravitationalPressure = FirstBud.LateralMeristem.ParentDot - GravityParentChildDot;
2598     Обновляет GravitationalPressure операцией += с (FirstBud.LateralMeristem.Degredation * 1)
2601     Если (GravitationalPressure >= (1.0 - InGravityParams.BranchWeightBreakThreshold))
2603       Вызывает BrokenPrimitives.Add(Primitive->BranchNumber)
```

<a id="sym-311138"></a>

## FPVGrower::RemoveBrokenBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2610 · function

```
void FPVGrower::RemoveBrokenBranches(UPVGrowerData * Skeleton,const TArray<int32> & BrokenPrimitives)
```

AST · строки 2610–2626

```
2612 Объявляет — TArray<UPVGrowerPrimitive*> RemovedBranches;
2613 Цикл — for (int i=0; i<BrokenPrimitives.Num(); i++)
2615   Объявляет — auto BranchNumber = BrokenPrimitives[i];
2616   Если (auto Primitive = Skeleton->GetPrimitive(BranchNumber))
2618     Вызывает RemovedBranches.Add(Primitive)
2622 Перебор — for (auto RemovedBranch : RemovedBranches)
2624   Вызывает Skeleton->RemovePrimitive(RemovedBranch)
```

<a id="sym-311139"></a>

## FPVGrower::BranchBreak

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2628 · function

```
void FPVGrower::BranchBreak(UPVGrowerData * Skeleton,const FPVAgeSenescenceParams & InAgeSenescence,const FPVGrowerGravityParams & InGravityParams)
```

AST · строки 2628–2654

```
2630 Объявляет — TArray<UPVGrowerPrimitive*> RemoveBranches;
2632 Перебор — for (auto Prim : Skeleton->Primitives)
2634   Объявляет — const auto& Points = Prim->BranchBuds;
2635   Объявляет — const TArray<int32> PrimUnbrokenPoints = FindNonBrokenBuds(Skeleton, Points, InAgeSenescence, InGravityParams);
2639   Если (PrimUnbrokenPoints.Num() != Points.Num())
2641     Объявляет — const TArray<int32> PrimBrokenPoints = ExtractBroken(Points, PrimUnbrokenPoints);
2643     Вызывает SetBrokenTip(Skeleton, PrimUnbrokenPoints)
2644     Объявляет — TArray<UPVGrowerPrimitive*> PrimRemoveBranches;
2645     Вызывает RemoveBuds(Skeleton, Prim, PrimBrokenPoints, PrimRemoveBranches)
2646     Вызывает RemoveBranches.Append(PrimRemoveBranches)
2650 Перебор — for (UPVGrowerPrimitive* RemoveBranch : RemoveBranches)
2652   Вызывает Skeleton->RemovePrimitive(RemoveBranch)
```

<a id="sym-311140"></a>

## FPVGrower::FindParentsToClean

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2656 · function

```
void FPVGrower::FindParentsToClean(UPVGrowerPrimitive * Primitive,TArray<int32> & CleanParents)
```

AST · строки 2656–2664

```
2658 Объявляет — TArray<int32> Parents = Primitive->Parents;
2659 Вызывает Parents.AddUnique(Primitive->BranchNumber)
2660 Перебор — for (int32 Parent : Parents)
2662   Вызывает CleanParents.AddUnique(Parent)
```

<a id="sym-311141"></a>

## FPVGrower::GetBranchesToRemoveForBrokenBud

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2667 · function

```
void FPVGrower::GetBranchesToRemoveForBrokenBud(UPVGrowerData * Skeleton,UPVGrowerPoint * Point,TArray<UPVGrowerPrimitive * > & RemoveBranches)
```

AST · строки 2667–2685

```
2669 Объявляет — TArray<UPVGrowerPrimitive*> BudPrimitives = Skeleton->GetSourceBudPrimitives(Point->Bud.BudNumber);
2670 Перебор — for (UPVGrowerPrimitive* Primitive : BudPrimitives)
2672   Вызывает RemoveBranches.AddUnique(Primitive)
2673   Вызывает Primitive->BranchBuds.Empty()
2675   Перебор — for (int32 Child : Primitive->Children)
2677     Объявляет — UPVGrowerPrimitive* ChildPrimitive = Skeleton->GetPrimitive(Child);
2678     Если (ChildPrimitive)
2680       Вызывает RemoveBranches.AddUnique(ChildPrimitive)
2681       Вызывает ChildPrimitive->BranchBuds.Empty()
```

<a id="sym-311142"></a>

## FPVGrower::CleanParentsForBrokenBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2687 · function

```
void FPVGrower::CleanParentsForBrokenBuds(UPVGrowerData * Skeleton,TArray<UPVGrowerPrimitive * > & RemoveBranches,TArray<int32> & CleanParents)
```

AST · строки 2687–2700

```
2689 Перебор — for (int Parent : CleanParents)
2691   Объявляет — UPVGrowerPrimitive* ParentPrimitive = Skeleton->GetPrimitive(Parent);
2692   Перебор — for (UPVGrowerPrimitive* RemovePrimitive : RemoveBranches)
2694     Если (RemovePrimitive && ParentPrimitive && ParentPrimitive->Children.Contains(RemovePrimitive->BranchNumber))
2696       Вызывает ParentPrimitive->Children.Remove(RemovePrimitive->BranchNumber)
```

<a id="sym-311143"></a>

## FPVGrower::RemoveBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2702 · function

```
void FPVGrower::RemoveBuds(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Primitive,TArray<int32> BrokenBuds,TArray<UPVGrowerPrimitive * > & PrimitivesToRemove)
```

AST · строки 2702–2713

```
2704 Перебор — for (int BrokenBudNumber : BrokenBuds)
2706   Вызывает Skeleton->RemovePoint(Primitive, BrokenBudNumber)
2708   Вызывает PrimitivesToRemove.Append(Skeleton->Primitives.FilterByPredicate([BrokenBudNumber](UPVGrowerPrimitive* Prim) { return BrokenBudNumber == Prim->BranchSourceBudNumber; }))
```

<a id="sym-311144"></a>

## FPVGrower::RemoveBuds::__anon381b59650702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2709 · function

```
FPVGrower::RemoveBuds::__anon381b59650702(UPVGrowerPrimitive* Prim)
```

Лямбда AST · строки 2709–2711

```
2708 Захват лямбды — [BrokenBudNumber]
2710 Возвращает BrokenBudNumber == Prim->BranchSourceBudNumber
```

<a id="sym-311145"></a>

## FPVGrower::SetBrokenTip

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2718 · function

```
void FPVGrower::SetBrokenTip(UPVGrowerData * Skeleton,TArray<int32> UnbrokenPoints)
```

AST · строки 2718–2727

```
2720 Если (!UnbrokenPoints.IsEmpty())
2722   Если (UPVGrowerPoint* LastPoint = Skeleton->GetPoint(UnbrokenPoints.Last()))
2724     Записывает в LastPoint->Bud.Status.BrokenTip значение 1
```

<a id="sym-311146"></a>

## FPVGrower::ExtractBroken

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2730 · function

```
TArray<int> FPVGrower::ExtractBroken(const TArray<int32> & Points,const TArray<int32> & UnBrokenPoints)
```

AST · строки 2730–2738

```
2732 Объявляет — TArray<int> BrokenPoints = Points;
2733 Перебор — for (int32 UnBrokenPoint : UnBrokenPoints)
2735   Вызывает BrokenPoints.Remove(UnBrokenPoint)
2737 Возвращает BrokenPoints
```

<a id="sym-311147"></a>

## FPVGrower::FindNonBrokenBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2742 · function

```
TArray<int32> FPVGrower::FindNonBrokenBuds(UPVGrowerData * Skeleton,TArray<int32> PrimPoints,const FPVAgeSenescenceParams & InAgeSenescence,const FPVGrowerGravityParams & InGravityParams)
```

AST · строки 2742–2788

```
2744 Объявляет — TArray<int32> UnbrokenPTs;
2746 Если (PrimPoints.Num() < 2)
2748   Возвращает UnbrokenPTs
2751 Записывает в UnbrokenPTs значение { PrimPoints[0], PrimPoints[1]}
2753 Цикл — for (int i=2; i<PrimPoints.Num(); i++)
2757   Объявляет — UPVGrowerPoint* PrevPoint = Skeleton->GetPoint(PrimPoints[i-1]);
2758   Вызывает check(PrevPoint)
2759   Объявляет — FPVBud& PrevBud = PrevPoint->Bud;
2761   Объявляет — int CurrentPTIndex = Skeleton->GetPointIndex(PrimPoints[i]);
2762   Вызывает check(Skeleton->Points.IsValidIndex(CurrentPTIndex))
2763   Объявляет — UPVGrowerPoint* CurrentPoint = Skeleton->Points[CurrentPTIndex];
2764   Вызывает check(CurrentPoint)
2765   Объявляет — FPVBud& CurrentBud = CurrentPoint->Bud;
2767   Если ( CurrentBud.Status.Codominant == 1 || /*found_guide==1 || */ PrevPoint->IgnoreGravityBreak > 0.5)
2769     Вызывает UnbrokenPTs.AddUnique(PrimPoints[i])
2770     Переходит к следующей итерации — continue;
2773   Объявляет — float GravityDot = FVector::DotProduct(CurrentBud.Direction.Apical,PrevBud.Direction.Apical);
2774   Объявляет — float Degradation = InAgeSenescence.Mode == EPVAbscissionMode::Degrade ? PrevBud.LateralMeristem.Degredation : 0;
2775   Обновляет GravityDot операцией -= с Degradation
2777   Если (GravityDot >= (1.0f - InGravityParams.BranchWeightBreakThreshold) )
2779     Вызывает UnbrokenPTs.AddUnique(PrimPoints[i])
2781   Иначе
2783     Выходит из ближайшего цикла или switch — break;
2787 Возвращает UnbrokenPTs
```

<a id="sym-311148"></a>

## FPVGrower::FindAdopters

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2791 · function

```
void FPVGrower::FindAdopters(UPVGrowerData * Skeleton,TArray<UPVGrowerPrimitive * > & Adopters)
```

AST · строки 2791–2805

```
2793 Перебор — for (UPVGrowerPrimitive* Primitive : Skeleton->Primitives)
2795   Если (!Primitive->BranchBuds.IsEmpty())
2797     Объявляет — UPVGrowerPoint* LastPoint = Skeleton->GetPoint(Primitive->BranchBuds.Last());
2798     Если (LastPoint && LastPoint->Bud.Status.BrokenTip != 0 && LastPoint->Neighbors.Num() >= 2)
2800       Вызывает Adopters.AddUnique(LastPoint->Primitive)
2801       Записывает в LastPoint->Bud.Status.BrokenTip значение 0
```

<a id="sym-311149"></a>

## FPVGrower::AdoptOrphans

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2807 · function

```
void FPVGrower::AdoptOrphans(UPVGrowerData * Skeleton,TArray<UPVGrowerPrimitive * > & Adopters)
```

AST · строки 2807–2824

```
2809 Объявляет — TArray<UPVGrowerPrimitive*> Adopted;
2811 Перебор — for (UPVGrowerPrimitive* Adopter: Adopters)
2813   Объявляет — bool bAdopted = Adopted.Contains(Adopter);
2814   Если (!bAdopted && Adopter->BranchBuds.Num() > 0)
2816     Объявляет — TArray<UPVGrowerPrimitive*> OrphanBranches;
2817     Объявляет — TArray<int32> OrphanPoints;
2818     Вызывает ExtractOrphans(Skeleton, Adopter,Adopters,OrphanBranches,OrphanPoints)
2819     Вызывает AdoptOrphanPoints(Skeleton, Adopter,OrphanPoints)
2820     Вызывает CleanHierarchyForAdoption(Skeleton, Adopter, OrphanBranches)
2821     Вызывает Adopted.Append(OrphanBranches)
```

<a id="sym-311150"></a>

## FPVGrower::CleanHierarchyForAdoption

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2826 · function

```
void FPVGrower::CleanHierarchyForAdoption(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Adopter,const TArray<UPVGrowerPrimitive * > & OrphanBranches)
```

AST · строки 2826–2855

```
2828 Объявляет — TArray<UPVGrowerPrimitive*> BranchesToRemove;
2829 Объявляет — TArray<int32> ChildrenBranches;
2830 Объявляет — TArray<int32> ParentBranches;
2832 Перебор — for(UPVGrowerPrimitive* OrphanBranch : OrphanBranches)
2835   Перебор — for(int32 OrphanChild : OrphanBranch->Children)
2837     Объявляет — UPVGrowerPrimitive* ChildBranch = Skeleton->GetPrimitive(OrphanChild);
2838     Если (ChildBranch)
2840       Если ( ChildBranch->BranchParentNumber == OrphanBranch->BranchNumber)
2842         Записывает в ChildBranch->BranchParentNumber значение Adopter->BranchNumber
2845       Объявляет — int32 Index = ChildBranch->Parents.Find(OrphanBranch->BranchNumber);
2846       Если (Index != INDEX_NONE)
2848         Записывает в ChildBranch->Parents[Index] значение Adopter->BranchNumber
2853   Вызывает Skeleton->RemovePrimitive(OrphanBranch->BranchNumber, false)
```

<a id="sym-311151"></a>

## FPVGrower::AdoptOrphanPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2859 · function

```
void FPVGrower::AdoptOrphanPoints(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Adopter,TArray<int32> & OrphanPoints)
```

AST · строки 2859–2892

```
2861 Если (Adopter->BranchBuds.IsEmpty())
2863   Завершает вызов без значения
2866 Объявляет — int32 LastBudNumber = Adopter->BranchBuds.Last();
2867 Объявляет — UPVGrowerPoint* LastPoint = Skeleton->GetPoint(LastBudNumber);
2868 Если (!LastPoint)
2871   Завершает вызов без значения
2874 Объявляет — FPVBud& AdopterBud = LastPoint->Bud;
2875 Объявляет — FVector PrevApical = AdopterBud.Direction.Apical;
2876 Объявляет — FVector PrevUp = AdopterBud.Direction.UpVector;
2878 Перебор — for(const int32 OrphanBudNumber : OrphanPoints)
2880   Объявляет — UPVGrowerPoint* OrphanPoint = Skeleton->GetPoint(OrphanBudNumber);
2881   Если (OrphanPoint)
2883     Объявляет — FPVBud& OrphanBud = OrphanPoint->Bud;
2884     Объявляет — FQuat Dihedral = FQuat::FindBetweenVectors(PrevApical,OrphanBud.Direction.Apical);
2885     Записывает в PrevUp значение Dihedral.RotateVector( PrevUp)
2886     Записывает в OrphanBud.Direction.UpVector значение PrevUp
2887     Записывает в PrevApical значение OrphanBud.Direction.Apical
2888     Вызывает Adopter->AddBranchBud(OrphanPoint)
2889     Записывает в OrphanPoint->Primitive значение Adopter
```

<a id="sym-311152"></a>

## FPVGrower::ExtractOrphans

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2896 · function

```
void FPVGrower::ExtractOrphans(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Adopter,const TArray<UPVGrowerPrimitive * > & Adopters,TArray<UPVGrowerPrimitive * > & OrphanBranches,TArray<int32> & OrphanPoints)
```

AST · строки 2896–2941

```
2898 Объявляет — UPVGrowerPrimitive* LoopAdopter = Adopter;
2900 Цикл с условием — while (LoopAdopter && LoopAdopter->BranchBuds.Num() > 0)
2902   Объявляет — TArray<int32> BranchBuds = LoopAdopter->BranchBuds;
2903   Объявляет — UPVGrowerPoint* LastBranchBud = Skeleton->GetPoint(BranchBuds.Last());
2904   Если (!LastBranchBud)
2906     Выходит из ближайшего цикла или switch — break;
2909   Объявляет — TArray<UPVGrowerPoint*> Neighbors = LastBranchBud->Neighbors;
2910   Если (Neighbors.Num() < 2)
2912     Записывает в LastBranchBud->Bud.Status.BrokenTip значение 1
2913     Выходит из ближайшего цикла или switch — break;
2915   Объявляет — UPVGrowerPrimitive* OrphanBranch = Neighbors.Last()->Primitive;
2917   Если (OrphanBranch == LoopAdopter)
2919     Записывает в LastBranchBud->Bud.Status.BrokenTip значение 1
2920     Выходит из ближайшего цикла или switch — break;
2923   Объявляет — TArray<int32> OrphanBranchPoints = OrphanBranch->BranchBuds;
2925   Если (!OrphanBranchPoints.IsEmpty())
2927     Вызывает OrphanBranchPoints.RemoveAt(0)
2928     Вызывает OrphanPoints.Append(OrphanBranchPoints)
2931   Вызывает OrphanBranches.AddUnique(OrphanBranch)
2934   Если (!Adopters.Contains(OrphanBranch))
2936     Выходит из ближайшего цикла или switch — break;
2939   Записывает в LoopAdopter значение OrphanBranch
```

<a id="sym-311153"></a>

## FPVGrower::GroundHitBehaviour

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2943 · function

```
void FPVGrower::GroundHitBehaviour(UPVGrowerData * Skeleton,const FPVGrowerGravityParams & InGravityParams)
```

AST · строки 2943–2972

```
2945 Если (InGravityParams.HitGroundBehaviour != EPVHitGroundBehaviour::Kill)
2947   Завершает вызов без значения
2950 Объявляет — TArray<UPVGrowerPrimitive*> BranchesBelowGround;
2951 Перебор — for (UPVGrowerPoint* Point : Skeleton->Points)
2953   Если (Point->Position.Z < 0 && Point->Bud.Development.Generation >= 2)
2955     Объявляет — TObjectPtr<UPVGrowerPrimitive> PointPrimitive = Point->Primitive;
2956     Если (!PointPrimitive)
2958       Переходит к следующей итерации — continue;
2961     Вызывает BranchesBelowGround.AddUnique(PointPrimitive)
2965 Перебор — for (TObjectPtr<UPVGrowerPrimitive> Branch : BranchesBelowGround)
2967   Если (Branch)
2969     Вызывает Skeleton->RemovePrimitive(Branch)
```

<a id="sym-311154"></a>

## FPVGrower::RemovePrimitiveFromParent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2974 · function

```
void FPVGrower::RemovePrimitiveFromParent(UPVGrowerData * Skeleton,TObjectPtr<UPVGrowerPrimitive> Primitive)
```

AST · строки 2974–2984

```
2976 Перебор — for (int32 Parent : Primitive->Parents)
2978   Объявляет — TObjectPtr<UPVGrowerPrimitive> ParentPrimitive = Skeleton->GetPrimitive(Parent);
2979   Если (ParentPrimitive)
2981     Вызывает ParentPrimitive->Children.Remove(Primitive->BranchNumber)
```

<a id="sym-311155"></a>

## FPVGrower::DeactivateBrokenBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 2987 · function

```
void FPVGrower::DeactivateBrokenBuds(UPVGrowerData * Skeleton,const FPVAgeSenescenceParams & InAgeSenescence)
```

AST · строки 2987–3036

```
2989 Объявляет — const TArray<UPVGrowerPrimitive*> GenerationalSortedPrimitives = GetGenerationalSortedPrimitives(Skeleton);
2994 Перебор — for (UPVGrowerPrimitive* Primitive : GenerationalSortedPrimitives)
2996   Вызывает check(Primitive)
2998   Объявляет — UPVGrowerPoint* LastPoint = Skeleton->GetPoint(Primitive->BranchBuds.Last());
2999   Если (!LastPoint || !LastPoint->Bud.Status.BrokenTip)
3001     Переходит к следующей итерации — continue;
3004   Записывает в LastPoint->Bud.Status.Broken значение true
3006   Цикл — for (int32 i = Primitive->BranchBuds.Num() - 2; i > 0; --i)
3008     Если (UPVGrowerPoint* Point = Skeleton->GetPoint(Primitive->BranchBuds[i]))
3010       Если (GetActiveInteractions(Skeleton, Point))
3012         Выходит из ближайшего цикла или switch — break;
3015       Записывает в Point->Bud.Status.Broken значение true
3021 Перебор — for (UPVGrowerPoint* Point : Skeleton->Points)
3023   Если (Point && Point->Bud.Status.Broken)
3025     Записывает в Point->Bud.Status.Inactive значение 1
3026     Записывает в Point->Bud.Status.Dormant значение 0
3027     Записывает в Point->Bud.LateralMeristem.Inactive значение 1.0
3029     Если (InAgeSenescence.Mode == EPVAbscissionMode::Degrade)
3031       Записывает в Point->Bud.LateralMeristem.Degredation значение 0
3032       Записывает в Point->Bud.HormoneLevels.Apical значение 0
```

<a id="sym-311156"></a>

## FPVGrower::GetGenerationalSortedPrimitives

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3039 · function

```
TArray<UPVGrowerPrimitive * > FPVGrower::GetGenerationalSortedPrimitives(UPVGrowerData * Skeleton)
```

AST · строки 3039–3070

```
3041 Объявляет — TMap<TObjectPtr<UPVGrowerPrimitive>, int32> GenerationalPrimitives;
3042 Вызывает GenerationalPrimitives.Reserve(Skeleton->Primitives.Num())
3043 Объявляет — TArray<TObjectPtr<UPVGrowerPrimitive>> Primitives;
3044 Перебор — for (UPVGrowerPrimitive* Primitive : Skeleton->Primitives)
3046   Если (Primitive->BranchBuds.IsValidIndex(1))
3048     Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(Primitive->BranchBuds[1]);
3049     Вызывает check(Point)
3050     Объявляет — FPVBud& Bud = Point->Bud;
3051     Вызывает GenerationalPrimitives.FindOrAdd(Primitive, Bud.Development.Generation)
3055 Вызывает GenerationalPrimitives.ValueSort([](int32 a, int32 b) { return a > b; })
3060 Вызывает GenerationalPrimitives.GetKeys(Primitives)
3063 Перебор — for (auto Primitive : Primitives)
3065   Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(Primitive->BranchBuds[1]);
3069 Возвращает Primitives
```

<a id="sym-311157"></a>

## FPVGrower::GetGenerationalSortedPrimitives::__anon381b59650802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3056 · function

```
FPVGrower::GetGenerationalSortedPrimitives::__anon381b59650802(int32 a, int32 b)
```

Лямбда AST · строки 3056–3058

```
3055 Захват лямбды — []
3057 Возвращает a > b
```

<a id="sym-311158"></a>

## FPVGrower::GetActiveInteractions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3073 · function

```
bool FPVGrower::GetActiveInteractions(UPVGrowerData * Skeleton,UPVGrowerPoint * Point)
```

AST · строки 3073–3095

```
3075 Объявляет — bool bActiveInteractions = false;
3076 Объявляет — TArray<UPVGrowerPrimitive*> Primitives = Skeleton->GetPointPrimitives(Point);
3077 Перебор — for (UPVGrowerPrimitive* Primitive : Primitives)
3079   Если (Primitive && Primitive != Point->Primitive && Primitive->BranchBuds.Num() > 1)
3081     Объявляет — UPVGrowerPoint* PrimitivePoint = Skeleton->GetPoint(Primitive->BranchBuds[1]);
3082     Если (PrimitivePoint)
3084       Объявляет — FPVBud& Bud = PrimitivePoint->Bud;
3085       Если (Bud.Status.Broken == 0)
3087         Записывает в bActiveInteractions значение true
3088         Выходит из ближайшего цикла или switch — break;
3094 Возвращает bActiveInteractions
```

<a id="sym-311159"></a>

## FPVGrower::OnGrowthCycleEnd

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3097 · function

```
void FPVGrower::OnGrowthCycleEnd(UPVGrowerData * Skeleton)
```

AST · строки 3097–3109

```
3099 Перебор — for (auto Point : Skeleton->Points)
3101   Записывает в Point->bNewBud значение false
3102   Записывает в Point->bLateralAppend значение false
3105 Перебор — for(auto Primitive : Skeleton->Primitives)
3107   Записывает в Primitive->bNewBranch значение false
```

<a id="sym-311160"></a>

## FPVGrower::GetLengthFromTrunk

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3111 · function

```
float FPVGrower::GetLengthFromTrunk(const UPVGrowerPoint * InPoint,float NextElongation)
```

AST · строки 3111–3115

```
3113 Вызывает check(InPoint)
3114 Возвращает InPoint->LengthFromTrunk + NextElongation
```

<a id="sym-311161"></a>

## FPVGrower::AbscissionSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3117 · function

```
void FPVGrower::AbscissionSenescence(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,int32 Cycle)
```

AST · строки 3117–3161

```
3119 Объявляет — TArray<int32> AbscissionPrimitives;
3120 Перебор — for (UPVGrowerPrimitive* Primitive : Skeleton->Primitives)
3122   Если (Primitive && Primitive->BranchBuds.Num() >= 2)
3124     Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(Primitive->BranchBuds[1]);
3125     Вызывает check(Point)
3126     Объявляет — FPVBud& Bud = Point->Bud;
3128     Если (Bud.Development.Generation == 1 || Bud.Development.BudAge == 1 || Bud.Status.Codominant == 1)
3130       Переходит к следующей итерации — continue;
3133     Объявляет — bool bDeactivate = false;
3134     Если (Bud.Status.Broken == 0)
3137       Записывает в bDeactivate значение LightSenescence(InGrowerParams, Skeleton, Bud, Primitive)
3140     Обновляет bDeactivate операцией |= с ApplyAgeSenescence(InGrowerParams, Point)
3141     Вызывает SetSenescence(Skeleton, Point, bDeactivate)
3143     Если (Primitive->Senescence.bAbscission)
3145       Вызывает AbscissionPrimitives.Add(Primitive->BranchNumber)
3149   Если (Primitive && Primitive->Senescence.bDegradation)
3151     Вызывает SetDegradationAmount(InGrowerParams, Skeleton, Primitive, Cycle)
3154   Если (Primitive && Primitive->Senescence.bInactive)
3156     Вызывает DeActivateSenescenceChildren(Skeleton, Primitive)
3160 Вызывает RemoveBrokenBranches(Skeleton, AbscissionPrimitives)
```

<a id="sym-311162"></a>

## FPVGrower::LightSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3163 · function

```
bool FPVGrower::LightSenescence(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,FPVBud & Bud,UPVGrowerPrimitive * Primitive)
```

AST · строки 3163–3188

```
3165 Объявляет — bool Deactivate = false;
3167 Объявляет — FRandomStream RandomStream(Primitive->BranchNumber + InGrowerParams.RandomSeed);
3168 Объявляет — const float RandomThreshold = RandomStream.FRand();
3170 Объявляет — float LateralMaristem = Bud.LateralMeristem.LateralMeristem;
3171 Объявляет — int32 AbscissionThreshold = int32(rint(FMath::GetMappedRangeValueClamped(FVector2f(0,1), FVector2f(InGrowerParams.LightSenescence.SenescenceMin,InGrowerParams.LightSenescence.SenescenceMax), RandomThreshold)));
3173 Объявляет — float RetentionThreshold = (InGrowerParams.TrunkGrowth.IncrementalRadius * 100) * (1- InGrowerParams.LightSenescence.RetentionRadius);
3174 Объявляет — int LightRetention = LateralMaristem > RetentionThreshold ? 1 :0;
3176 Если (Bud.LightDetected.Branch < InGrowerParams.LightSenescence.SenescenceThreshold)
3178   Обновляет Bud.Development.LightSenescense операцией += с 1
3179   Записывает в Deactivate значение true
3181 Если (Bud.Development.LightSenescense > 0 && Bud.Development.LightSenescense > AbscissionThreshold && LightRetention == 0)
3183   Записывает в Primitive->Senescence.bAbscission значение true
3184   Записывает в Primitive->Senescence.AbscissionType значение EPVAbscissionType::Light
3187 Возвращает Deactivate
```

<a id="sym-311163"></a>

## FPVGrower::DeActivateSenescenceChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3190 · function

```
void FPVGrower::DeActivateSenescenceChildren(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Primitive)
```

AST · строки 3190–3210

```
3192 Перебор — for (int32 Child : Primitive->Children)
3194   Объявляет — UPVGrowerPrimitive* ChildPrimitive = Skeleton->GetPrimitive(Child);
3196   Если (ChildPrimitive)
3198     Перебор — for (int32 BudNumber : ChildPrimitive->BranchBuds)
3200       Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(BudNumber);
3201       Если (Point)
3203         Объявляет — FPVBud& Bud = Point->Bud;
3204         Записывает в Bud.Status.Inactive значение 1
3205         Записывает в Bud.LateralMeristem.Multiplier значение 1.0
```

<a id="sym-311164"></a>

## FPVGrower::SetDegradationAmount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3212 · function

```
void FPVGrower::SetDegradationAmount(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,UPVGrowerPrimitive * Primitive,int32 Cycle)
```

AST · строки 3212–3234

```
3214 Перебор — for (int32 BudNumber : Primitive->BranchBuds)
3216   Если (BudNumber != Primitive->BranchSourceBudNumber)
3218     Объявляет — UPVGrowerPoint* Point = Skeleton->GetPoint(BudNumber);
3219     Вызывает check(Point)
3220     Объявляет — FPVBud& Bud = Point->Bud;
3222     Объявляет — float Denominator = (InGrowerParams.TrunkGrowth.IncrementalRadius * Cycle);
3223     Записывает в Denominator значение Denominator < KINDA_SMALL_NUMBER ? KINDA_SMALL_NUMBER : Denominator
3224     Объявляет — float Retention = Bud.LateralMeristem.LateralMeristem / Denominator;
3225     Объявляет — float AdditionalDegradation = RandomValue(BudNumber + Cycle + InGrowerParams.RandomSeed) - Retention;
3226     Записывает в AdditionalDegradation значение FMath::Clamp(AdditionalDegradation,0,1)
3228     Обновляет AdditionalDegradation операцией *= с Primitive->Senescence.DegradationAmount
3229     Записывает в Bud.LateralMeristem.Inactive значение 1.0
3230     Обновляет Bud.LateralMeristem.Degredation операцией += с AdditionalDegradation
3231     Записывает в Bud.Status.Inactive значение 1
```

<a id="sym-311165"></a>

## FPVGrower::SetSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3236 · function

```
void FPVGrower::SetSenescence(UPVGrowerData * Skeleton,UPVGrowerPoint * Point,const bool bDeactivate)
```

AST · строки 3236–3264

```
3238 Вызывает check(Point)
3239 Если (!bDeactivate)
3241   Завершает вызов без значения
3244 Если (!Point->Primitive)
3246   Завершает вызов без значения
3249 Объявляет — UPVGrowerPrimitive* Primitive = Point->Primitive;
3250 Записывает в Primitive->Senescence.bInactive значение bDeactivate
3252 Перебор — for (int32 BudNumber : Primitive->BranchBuds)
3254   Объявляет — UPVGrowerPoint* PrimPoint = Skeleton->GetPoint(BudNumber);
3255   Если (PrimPoint && BudNumber != Primitive->BranchSourceBudNumber)
3257     Объявляет — FPVBud& Bud = PrimPoint->Bud;
3258     Записывает в Bud.Development.AgeSenescense значение Point->Bud.Development.AgeSenescense
3259     Записывает в Bud.Development.LightSenescense значение Point->Bud.Development.LightSenescense
3260     Записывает в Bud.Status.Inactive значение 1
3261     Записывает в Bud.LateralMeristem.Inactive значение 1.0
```

<a id="sym-311166"></a>

## FPVGrower::ApplyAgeSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.cpp, строка 3266 · function

```
bool FPVGrower::ApplyAgeSenescence(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Point)
```

AST · строки 3266–3302

```
3268 Объявляет — FPVBud& Bud = Point->Bud;
3269 Объявляет — bool bDeactivate = false;
3271 Объявляет — int AbscissionThreshold = int(rint(FMath::GetMappedRangeValueClamped(FVector2f(0,1), FVector2f(InGrowerParams.AgeSenescence.SenescenceMin,InGrowerParams.AgeSenescence.SenescenceMax), RandomValue(Bud.BudNumber + InGrowerParams.RandomSeed))));
3273 Объявляет — float RetentionThreshold = (InGrowerParams.TrunkGrowth.IncrementalRadius * 100) * (1- InGrowerParams.AgeSenescence.RetentionRadius);
3274 Объявляет — int AgeRetention = Bud.LateralMeristem.LateralMeristem > RetentionThreshold ? 1 : 0;
3276 Если (Bud.Development.BranchAge < InGrowerParams.AgeSenescence.SenescenceAge)
3278   Возвращает bDeactivate
3281 Обновляет Bud.Development.AgeSenescense операцией += с 1
3283 Записывает в bDeactivate значение true
3285 Если (AgeRetention==1)
3287   Возвращает bDeactivate
3290 Если (InGrowerParams.AgeSenescence.Mode == EPVAbscissionMode::Degrade)
3292   Записывает в Point->Primitive->Senescence.bDegradation значение true
3293   Записывает в Point->Primitive->Senescence.DegradationAmount значение InGrowerParams.AgeSenescence.DegradationAmount
3295 Иначе
3295   Если (InGrowerParams.AgeSenescence.Mode == EPVAbscissionMode::Kill && Bud.Development.AgeSenescense > AbscissionThreshold)
3297     Записывает в Point->Primitive->Senescence.AbscissionType значение EPVAbscissionType::Age
3298     Записывает в Point->Primitive->Senescence.bAbscission значение true
3301 Возвращает bDeactivate
```

<a id="sym-311167"></a>

## FPVGrower::Grow

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 18 · prototype

```
void FPVGrower::Grow(const FPVSeedPoint & SeedPoint,const FPVGrowerParams & InGrowerParams,FManagedArrayCollection & InCollection,bool bUseSplitPoints=true)
```

[Разбор связанной реализации](symbols-0312.md#sym-311084)

<a id="sym-311168"></a>

## FPVGrower::Grow

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 20 · prototype

```
void FPVGrower::Grow(const FManagedArrayCollection & InCollection,const FPVGrowerParams & InGrowerParams,FManagedArrayCollection & Collection,bool bUseSplitPoints=true)
```

[Разбор связанной реализации](symbols-0312.md#sym-311085)

<a id="sym-311169"></a>

## FPVGrower::FillCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 22 · prototype

```
void FPVGrower::FillCollection(FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,const FPVGrowerParams & GrowerParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311086)

<a id="sym-311170"></a>

## FPVGrower::FillFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 24 · prototype

```
void FPVGrower::FillFromCollection(const FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,bool bAgeReset,bool bUseSplitPoints=true)
```

[Разбор связанной реализации](symbols-0312.md#sym-311087)

<a id="sym-311171"></a>

## FPVGrower::FillPointsFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 26 · prototype

```
void FPVGrower::FillPointsFromCollection(const FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,bool bAgeReset)
```

[Разбор связанной реализации](symbols-0312.md#sym-311088)

<a id="sym-311172"></a>

## FPVGrower::FillBranchesFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 28 · prototype

```
void FPVGrower::FillBranchesFromCollection(const FManagedArrayCollection & Collection,UPVGrowerData * Skeleton,bool bUseSplitPoints=true)
```

[Разбор связанной реализации](symbols-0312.md#sym-311089)

<a id="sym-311173"></a>

## FPVGrower::RandomValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 30 · prototype

```
float FPVGrower::RandomValue(uint32 Seed)
```

[Разбор связанной реализации](symbols-0312.md#sym-311091)

<a id="sym-311174"></a>

## FPVGrower::InitializeGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 32 · prototype

```
void FPVGrower::InitializeGrowth(const FPVGrowerParams & InGrowerParams,const FPVSeedPoint & SeedPoint,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311092)

<a id="sym-311175"></a>

## FPVGrower::InitializeGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 34 · prototype

```
void FPVGrower::InitializeGrowth(const FManagedArrayCollection & InCollection,UPVGrowerData * Skeleton,bool bAgeReset,bool bUseSplitPoints=true)
```

[Разбор связанной реализации](symbols-0312.md#sym-311093)

<a id="sym-311176"></a>

## FPVGrower::IterateGrowthCycles

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 36 · prototype

```
void FPVGrower::IterateGrowthCycles(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311094)

<a id="sym-311177"></a>

## FPVGrower::PrintPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 38 · prototype

```
void FPVGrower::PrintPoints(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311095)

<a id="sym-311178"></a>

## FPVGrower::ConvertPointsToCentimeters

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 40 · prototype

```
void FPVGrower::ConvertPointsToCentimeters(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311096)

<a id="sym-311179"></a>

## FPVGrower::SplitBranchSourcePoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 42 · prototype

```
void FPVGrower::SplitBranchSourcePoints(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311097)

<a id="sym-311180"></a>

## FPVGrower::InitializePointFromSeed

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 44 · prototype

```
UPVGrowerPoint * FPVGrower::InitializePointFromSeed(const FPVSeedPoint & SeedPoint,UPVGrowerData * Skeleton,const FPVGrowerParams & InGrowerParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311098)

<a id="sym-311181"></a>

## FPVGrower::InitializePrimitiveFromSeed

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 46 · prototype

```
UPVGrowerPrimitive * FPVGrower::InitializePrimitiveFromSeed(const FPVSeedPoint & SeedPoint,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311099)

<a id="sym-311182"></a>

## FPVGrower::ExecuteGrowthCycle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 48 · prototype

```
void FPVGrower::ExecuteGrowthCycle(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,const int InCycle,const FPVColliderMeshData & ColliderMeshData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311100)

<a id="sym-311183"></a>

## FPVGrower::UpdateAge

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 50 · prototype

```
void FPVGrower::UpdateAge(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311101)

<a id="sym-311184"></a>

## FPVGrower::GenerateLeaves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 55 · prototype

```
void FPVGrower::GenerateLeaves(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,int32 Cycle,TArray<FPVLeafTransform> & OutLeafTransforms)
```

[Разбор связанной реализации](symbols-0312.md#sym-311103)

Комментарий исходника

```
Generates leaf spawn transforms for all branches in the current skeleton state.
 Translates the Houdini generateLeaves() logic using ethylene levels, phyllotaxy,
 and axil angle to produce one FTransform per leaf (position in cm, scale = pscale).
```

<a id="sym-311185"></a>

## FPVGrower::DetectLight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 57 · prototype

```
void FPVGrower::DetectLight(UPVGrowerData * Skeleton,const FPVColliderMeshData & StaticColliderData,const FPVLeafMeshGeometry & LeafGeometry,const TArray<FPVLeafTransform> & LeafTransforms,int32 InCycle)
```

[Разбор связанной реализации](symbols-0312.md#sym-311102)

<a id="sym-311186"></a>

## FPVGrower::ProcessPointLightData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 60 · prototype

```
void FPVGrower::ProcessPointLightData(UPVGrowerData * Skeleton,const TArray<FPVPointLightVectorData> & PointLightData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311104)

<a id="sym-311187"></a>

## FPVGrower::CreateSprout

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 62 · prototype

```
void FPVGrower::CreateSprout(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,const int InCycle)
```

[Разбор связанной реализации](symbols-0312.md#sym-311105)

<a id="sym-311188"></a>

## FPVGrower::FindSproutCandidates

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 64 · prototype

```
TArray<UPVGrowerPoint * > FPVGrower::FindSproutCandidates(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311106)

<a id="sym-311189"></a>

## FPVGrower::FindSprouts

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 66 · prototype

```
TArray<UPVGrowerPoint * > FPVGrower::FindSprouts(const FPVGrowerParams & InGrowerParams,TArray<UPVGrowerPoint * > SproutCandidates,const int Cycle)
```

[Разбор связанной реализации](symbols-0312.md#sym-311108)

<a id="sym-311190"></a>

## FPVGrower::SetNumberOfTriggered

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 68 · prototype

```
void FPVGrower::SetNumberOfTriggered(TArray<UPVGrowerPoint * > Sprouts,const FPVGrowerParams & InGrowerParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311110)

<a id="sym-311191"></a>

## FPVGrower::GetPhyllotaxyMin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 70 · prototype

```
uint32 FPVGrower::GetPhyllotaxyMin(const FPVGrowerPhyllotaxyParams & InPhyllotaxy)
```

[Разбор связанной реализации](symbols-0312.md#sym-311111)

<a id="sym-311192"></a>

## FPVGrower::GetPhyllotaxyMax

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 72 · prototype

```
uint32 FPVGrower::GetPhyllotaxyMax(const FPVGrowerPhyllotaxyParams & InPhyllotaxy)
```

[Разбор связанной реализации](symbols-0312.md#sym-311112)

<a id="sym-311193"></a>

## FPVGrower::SetAxialElongation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 74 · prototype

```
void FPVGrower::SetAxialElongation(TArray<UPVGrowerPoint * > Sprouts,const FPVTrunkGrowthParams & InAxialParams,const int InRandomSeed)
```

[Разбор связанной реализации](symbols-0312.md#sym-311113)

<a id="sym-311194"></a>

## FPVGrower::ApicalGrowthCycle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 76 · prototype

```
void FPVGrower::ApicalGrowthCycle(const FPVGrowerParams & InGrowerParams,TArray<UPVGrowerPoint * > Sprouts,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311114)

<a id="sym-311195"></a>

## FPVGrower::SampleDirectionCone

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 78 · prototype

```
FVector FPVGrower::SampleDirectionCone(const FVector & Direction,float AngleInRedians,float RandomX,float RandomY)
```

[Разбор связанной реализации](symbols-0312.md#sym-311115)

<a id="sym-311196"></a>

## FPVGrower::AxillaryGrowthCycle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 80 · prototype

```
void FPVGrower::AxillaryGrowthCycle(const FPVGrowerParams & InGrowerParams,TArray<UPVGrowerPoint * > Sprouts,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311116)

<a id="sym-311197"></a>

## FPVGrower::CodominantGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 82 · prototype

```
void FPVGrower::CodominantGrowth(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Sprout,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311117)

<a id="sym-311198"></a>

## FPVGrower::SetApicalDirectionForCodominantSprout

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 84 · prototype

```
void FPVGrower::SetApicalDirectionForCodominantSprout(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Sprout)
```

[Разбор связанной реализации](symbols-0312.md#sym-311118)

<a id="sym-311199"></a>

## FPVGrower::CodominantSprouting

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 86 · prototype

```
void FPVGrower::CodominantSprouting(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Sprout,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311119)

<a id="sym-311200"></a>

## FPVGrower::PostGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 88 · prototype

```
void FPVGrower::PostGrowth(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311120)

<a id="sym-311201"></a>

## FPVGrower::ApplyGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 90 · prototype

```
void FPVGrower::ApplyGravity(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311123)

<a id="sym-311202"></a>

## FPVGrower::ApplyDavinciWeight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 92 · prototype

```
void FPVGrower::ApplyDavinciWeight(UPVGrowerData * Skeleton,const FPVGrowerGravityParams & InGravityParams,const FPVTrunkGrowthParams & InLateralParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311124)

<a id="sym-311203"></a>

## FPVGrower::ApplyGravityWeight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 94 · prototype

```
void FPVGrower::ApplyGravityWeight(UPVGrowerData * Skeleton,const FPVGrowerGravityParams & InGravityParams,const FPVFoliageParams & InFoliage,const FPVTrunkGrowthParams & InAxialParams,const FPVAgeSenescenceParams & InAgeSenescence)
```

[Разбор связанной реализации](symbols-0312.md#sym-311128)

<a id="sym-311204"></a>

## FPVGrower::AttributeAccumulation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 96 · prototype

```
void FPVGrower::AttributeAccumulation(UPVGrowerData * Skeleton,TArray<FPVPointGravityAttribute> & GravityAttributes,const FPVGrowerGravityParams & InGravityParams,const FPVTrunkGrowthParams & InAxialParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311135)

<a id="sym-311205"></a>

## FPVGrower::RealignVectors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 98 · prototype

```
void FPVGrower::RealignVectors(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311136)

<a id="sym-311206"></a>

## FPVGrower::GravityBreakRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 100 · prototype

```
void FPVGrower::GravityBreakRoot(UPVGrowerData * Skeleton,TArray<int32> & BrokenPrimitives,const FPVGrowerGravityParams & InGravityParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311137)

<a id="sym-311207"></a>

## FPVGrower::RemoveBrokenBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 102 · prototype

```
void FPVGrower::RemoveBrokenBranches(UPVGrowerData * Skeleton,const TArray<int32> & BrokenPrimitives)
```

[Разбор связанной реализации](symbols-0312.md#sym-311138)

<a id="sym-311208"></a>

## FPVGrower::BranchBreak

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 104 · prototype

```
void FPVGrower::BranchBreak(UPVGrowerData * Skeleton,const FPVAgeSenescenceParams & InAgeSenescence,const FPVGrowerGravityParams & InGravityParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311139)

<a id="sym-311209"></a>

## FPVGrower::RemoveBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 106 · prototype

```
void FPVGrower::RemoveBuds(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Primitive,TArray<int32> BrokenBuds,TArray<UPVGrowerPrimitive * > & PrimitivesToRemove)
```

[Разбор связанной реализации](symbols-0312.md#sym-311143)

<a id="sym-311210"></a>

## FPVGrower::FindParentsToClean

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 108 · prototype

```
void FPVGrower::FindParentsToClean(UPVGrowerPrimitive * Primitive,TArray<int32> & CleanParents)
```

[Разбор связанной реализации](symbols-0312.md#sym-311140)

<a id="sym-311211"></a>

## FPVGrower::GetBranchesToRemoveForBrokenBud

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 110 · prototype

```
void FPVGrower::GetBranchesToRemoveForBrokenBud(UPVGrowerData * Skeleton,UPVGrowerPoint * Point,TArray<UPVGrowerPrimitive * > & RemoveBranches)
```

[Разбор связанной реализации](symbols-0312.md#sym-311141)

<a id="sym-311212"></a>

## FPVGrower::CleanParentsForBrokenBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 112 · prototype

```
void FPVGrower::CleanParentsForBrokenBuds(UPVGrowerData * Skeleton,TArray<UPVGrowerPrimitive * > & RemoveBranches,TArray<int32> & CleanParents)
```

[Разбор связанной реализации](symbols-0312.md#sym-311142)

<a id="sym-311213"></a>

## FPVGrower::SetBrokenTip

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 114 · prototype

```
void FPVGrower::SetBrokenTip(UPVGrowerData * Skeleton,TArray<int32> UnbrokenPoints)
```

[Разбор связанной реализации](symbols-0312.md#sym-311145)

<a id="sym-311214"></a>

## FPVGrower::ExtractBroken

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 116 · prototype

```
TArray<int> FPVGrower::ExtractBroken(const TArray<int32> & Points,const TArray<int32> & UnBrokenPoints)
```

[Разбор связанной реализации](symbols-0312.md#sym-311146)

<a id="sym-311215"></a>

## FPVGrower::FindNonBrokenBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 118 · prototype

```
TArray<int32> FPVGrower::FindNonBrokenBuds(UPVGrowerData * Skeleton,TArray<int32> PrimPoints,const FPVAgeSenescenceParams & InAgeSenescence,const FPVGrowerGravityParams & InGravityParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311147)

<a id="sym-311216"></a>

## FPVGrower::FindAdopters

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 120 · prototype

```
void FPVGrower::FindAdopters(UPVGrowerData * Skeleton,TArray<UPVGrowerPrimitive * > & Adopters)
```

[Разбор связанной реализации](symbols-0312.md#sym-311148)

<a id="sym-311217"></a>

## FPVGrower::AdoptOrphans

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 122 · prototype

```
void FPVGrower::AdoptOrphans(UPVGrowerData * Skeleton,TArray<UPVGrowerPrimitive * > & Adopters)
```

[Разбор связанной реализации](symbols-0312.md#sym-311149)

<a id="sym-311218"></a>

## FPVGrower::CleanHierarchyForAdoption

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 124 · prototype

```
void FPVGrower::CleanHierarchyForAdoption(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Adopter,const TArray<UPVGrowerPrimitive * > & OrphanBranches)
```

[Разбор связанной реализации](symbols-0312.md#sym-311150)

<a id="sym-311219"></a>

## FPVGrower::AdoptOrphanPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 126 · prototype

```
void FPVGrower::AdoptOrphanPoints(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Adopter,TArray<int32> & OrphanPoints)
```

[Разбор связанной реализации](symbols-0312.md#sym-311151)

<a id="sym-311220"></a>

## FPVGrower::ExtractOrphans

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 128 · prototype

```
void FPVGrower::ExtractOrphans(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Adopter,const TArray<UPVGrowerPrimitive * > & Adopters,TArray<UPVGrowerPrimitive * > & OrphanBranches,TArray<int32> & OrphanPoints)
```

[Разбор связанной реализации](symbols-0312.md#sym-311152)

<a id="sym-311221"></a>

## FPVGrower::GroundHitBehaviour

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 130 · prototype

```
void FPVGrower::GroundHitBehaviour(UPVGrowerData * Skeleton,const FPVGrowerGravityParams & InGravityParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311153)

<a id="sym-311222"></a>

## FPVGrower::RemovePrimitiveFromParent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 132 · prototype

```
void FPVGrower::RemovePrimitiveFromParent(UPVGrowerData * Skeleton,TObjectPtr<UPVGrowerPrimitive> Primitive)
```

[Разбор связанной реализации](symbols-0312.md#sym-311154)

<a id="sym-311223"></a>

## FPVGrower::DeactivateBrokenBuds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 134 · prototype

```
void FPVGrower::DeactivateBrokenBuds(UPVGrowerData * Skeleton,const FPVAgeSenescenceParams & InAgeSenescence)
```

[Разбор связанной реализации](symbols-0312.md#sym-311155)

<a id="sym-311224"></a>

## FPVGrower::GetGenerationalSortedPrimitives

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 136 · prototype

```
TArray<UPVGrowerPrimitive * > FPVGrower::GetGenerationalSortedPrimitives(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311156)

<a id="sym-311225"></a>

## FPVGrower::GetActiveInteractions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 138 · prototype

```
bool FPVGrower::GetActiveInteractions(UPVGrowerData * Skeleton,UPVGrowerPoint * Point)
```

[Разбор связанной реализации](symbols-0312.md#sym-311158)

<a id="sym-311226"></a>

## FPVGrower::ComputeGravity

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 140 · prototype

```
void FPVGrower::ComputeGravity(UPVGrowerData * Skeleton,TArray<FPVPointGravityAttribute> & GravityAttributes,const FPVGrowerGravityParams & InGravityParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311129)

<a id="sym-311227"></a>

## FPVGrower::CreateGravityMatrix

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 142 · prototype

```
FQuat FPVGrower::CreateGravityMatrix(const FPVPointGravityAttribute & Attribute,const FPVGrowerGravityParams & InGravityParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311130)

<a id="sym-311228"></a>

## FPVGrower::RotateChildPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 144 · prototype

```
void FPVGrower::RotateChildPoints(UPVGrowerData * Skeleton,TArray<FPVPointGravityAttribute> & GravityAttributes,FPVPointGravityAttribute & Attribute,const FQuat & Quat)
```

[Разбор связанной реализации](symbols-0312.md#sym-311131)

<a id="sym-311229"></a>

## FPVGrower::UpdatePositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 146 · prototype

```
void FPVGrower::UpdatePositions(UPVGrowerData * Skeleton,const TArray<FPVPointGravityAttribute> & GravityAttributes)
```

[Разбор связанной реализации](symbols-0312.md#sym-311132)

<a id="sym-311230"></a>

## FPVGrower::OnGrowthCycleEnd

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 148 · prototype

```
void FPVGrower::OnGrowthCycleEnd(UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311159)

<a id="sym-311231"></a>

## FPVGrower::GetLengthFromTrunk

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 150 · prototype

```
float FPVGrower::GetLengthFromTrunk(const UPVGrowerPoint * InPoint,float NextElongation)
```

[Разбор связанной реализации](symbols-0312.md#sym-311160)

<a id="sym-311232"></a>

## FPVGrower::AbscissionSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 152 · prototype

```
void FPVGrower::AbscissionSenescence(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,int32 Cycle)
```

[Разбор связанной реализации](symbols-0312.md#sym-311161)

<a id="sym-311233"></a>

## FPVGrower::LightSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 154 · prototype

```
bool FPVGrower::LightSenescence(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,FPVBud & Bud,UPVGrowerPrimitive * Primitive)
```

[Разбор связанной реализации](symbols-0312.md#sym-311162)

<a id="sym-311234"></a>

## FPVGrower::DeActivateSenescenceChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 156 · prototype

```
void FPVGrower::DeActivateSenescenceChildren(UPVGrowerData * Skeleton,UPVGrowerPrimitive * Primitive)
```

[Разбор связанной реализации](symbols-0312.md#sym-311163)

<a id="sym-311235"></a>

## FPVGrower::SetDegradationAmount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 158 · prototype

```
void FPVGrower::SetDegradationAmount(const FPVGrowerParams & InGrowerParams,UPVGrowerData * Skeleton,UPVGrowerPrimitive * Primitive,int32 Cycle)
```

[Разбор связанной реализации](symbols-0312.md#sym-311164)

<a id="sym-311236"></a>

## FPVGrower::SetSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 160 · prototype

```
void FPVGrower::SetSenescence(UPVGrowerData * Skeleton,UPVGrowerPoint * Point,bool bDeactivate)
```

[Разбор связанной реализации](symbols-0312.md#sym-311165)

<a id="sym-311237"></a>

## FPVGrower::ApplyAgeSenescence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrower.h, строка 162 · prototype

```
bool FPVGrower::ApplyAgeSenescence(const FPVGrowerParams & InGrowerParams,UPVGrowerPoint * Point)
```

[Разбор связанной реализации](symbols-0312.md#sym-311166)

<a id="sym-311238"></a>

## FPVBudDevelopment::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 6 · function

```
void FPVBudDevelopment::SetData(const TArray<int> & InArray)
```

AST · строки 6–17

```
8 Если (ensure(InArray.Num() == 6))
10   Записывает в Generation значение InArray[0]
11   Записывает в BudAge значение InArray[1]
12   Записывает в BranchAge значение InArray[2]
13   Записывает в AgeSenescense значение InArray[3]
14   Записывает в LightSenescense значение InArray[4]
15   Записывает в RelativeBudAge значение InArray[5]
```

<a id="sym-311239"></a>

## FPVBudDevelopment::ResetAge

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 19 · function

```
void FPVBudDevelopment::ResetAge()
```

AST · строки 19–24

```
21 Записывает в BudAge значение 0
22 Записывает в BranchAge значение 0
23 Записывает в RelativeBudAge значение 0
```

<a id="sym-311240"></a>

## FPVBudDirection::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 26 · function

```
void FPVBudDirection::SetData(const TArray<FVector3f> & InArray)
```

AST · строки 26–37

```
28 Если (ensure(InArray.Num() == 6))
30   Записывает в Apical значение FVector(InArray[0])
31   Записывает в Axillary значение FVector(InArray[1])
32   Записывает в LightOptimal значение FVector(InArray[2])
33   Записывает в LightSubOptimal значение FVector(InArray[3])
34   Записывает в CurveGuide значение FVector(InArray[4])
35   Записывает в UpVector значение FVector(InArray[5])
```

<a id="sym-311241"></a>

## FPVBudHormoneLevels::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 39 · function

```
void FPVBudHormoneLevels::SetData(const TArray<float> & InArray)
```

AST · строки 39–50

```
41 Если (ensure(InArray.Num() == 6))
43   Записывает в Apical значение InArray[0]
44   Записывает в Axillary значение InArray[1]
45   Записывает в AxillaryInhibition значение InArray[2]
46   Записывает в Radical значение InArray[3]
47   Записывает в Ethylene значение InArray[4]
48   Записывает в Cytokinin значение InArray[5]
```

<a id="sym-311242"></a>

## FPVBudLateralMeristem::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 52 · function

```
void FPVBudLateralMeristem::SetData(const TArray<float> & InArray)
```

AST · строки 52–64

```
54 Если (ensure(InArray.Num() == 7))
56   Записывает в LateralMeristem значение InArray[0]
57   Записывает в Multiplier значение InArray[1]
58   Записывает в Inactive значение InArray[2]
59   Записывает в Davinci значение InArray[3]
60   Записывает в ParentDot значение InArray[4]
61   Записывает в RootDistance значение InArray[5]
62   Записывает в Degredation значение InArray[6]
```

<a id="sym-311243"></a>

## FPVBudLightDetected::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 66 · function

```
void FPVBudLightDetected::SetData(const TArray<float> & InArray)
```

AST · строки 66–75

```
68 Если (ensure(InArray.Num() == 4))
70   Записывает в Available значение InArray[0]
71   Записывает в Resource значение InArray[1]
72   Записывает в Branch значение InArray[2]
73   Записывает в Collision значение InArray[3]
```

<a id="sym-311244"></a>

## FPVBudStatus::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 77 · function

```
void FPVBudStatus::SetData(const TArray<int> & InArray)
```

AST · строки 77–92

```
79 Если (ensure(InArray.Num() == 10))
81   Записывает в ApicalMeristem значение InArray[0]
82   Записывает в Codominant значение InArray[1]
83   Записывает в Axillary значение InArray[2]
84   Записывает в Seed значение InArray[3]
85   Записывает в Dormant значение InArray[4]
86   Записывает в Triggered значение InArray[5]
87   Записывает в NumTriggered значение InArray[6]
88   Записывает в Inactive значение InArray[7]
89   Записывает в BrokenTip значение InArray[8]
90   Записывает в Broken значение InArray[9]
```

<a id="sym-311245"></a>

## UPVGrowerPrimitive::AddBranchBud

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 94 · function

```
void UPVGrowerPrimitive::AddBranchBud(UPVGrowerPoint * Point)
```

AST · строки 94–101

```
96 Если (Point && !BranchBuds.Contains(Point->GetBudNumber()))
98   Вызывает BranchBuds.Add(Point->GetBudNumber())
99   Операция — Point->RefCount++
```

<a id="sym-311246"></a>

## UPVGrowerPrimitive::InsertBranchBud

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 103 · function

```
void UPVGrowerPrimitive::InsertBranchBud(UPVGrowerPoint * Point,int32 Index)
```

AST · строки 103–110

```
105 Если (Point && !BranchBuds.Contains(Point->GetBudNumber()))
107   Вызывает BranchBuds.Insert(Point->GetBudNumber(),Index)
108   Операция — Point->RefCount++
```

<a id="sym-311247"></a>

## UPVGrowerData::AddPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 112 · function

```
void UPVGrowerData::AddPoint(TObjectPtr<UPVGrowerPoint> Point,TObjectPtr<UPVGrowerPrimitive> Primitive,bool bAddToBranch)
```

AST · строки 112–123

```
114 Обновляет MaxBudNumber операцией += с 1
115 Записывает в Point->Bud.BudNumber значение MaxBudNumber
116 Если (bAddToBranch)
118   Вызывает Primitive->AddBranchBud(Point)
121 Записывает в Point->Primitive значение Primitive
122 Вызывает AddPoint(Point, MaxBudNumber)
```

<a id="sym-311248"></a>

## UPVGrowerData::AddPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 125 · function

```
void UPVGrowerData::AddPoint(TObjectPtr<UPVGrowerPoint> Point,int32 BudNumber)
```

AST · строки 125–132

```
127 Если (ensureMsgf(!BudNumberIndexMap.Contains(BudNumber), TEXT("A Point already exist with same BudNumber %i, BudNumber must be unique.s"), BudNumber))
129   Вызывает Points.Add(Point)
130   Вызывает BudNumberIndexMap.Add(BudNumber , Points.Num() - 1)
```

<a id="sym-311249"></a>

## UPVGrowerData::RemovePoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 134 · function

```
void UPVGrowerData::RemovePoint(TObjectPtr<UPVGrowerPrimitive> Primitive,int32 BudNumber)
```

AST · строки 134–170

```
136 Если (TObjectPtr<UPVGrowerPoint> Point = GetPoint(BudNumber))
138   Если (Primitive)
140     Вызывает Primitive->BranchBuds.Remove(Point->GetBudNumber())
143   Операция — Point->RefCount--
145   Если (Point->RefCount <= 0)
147     Вызывает RemovePoint(Point)
149   Иначе
149     Если (Primitive)
155       Вызывает Point->Neighbors.RemoveAll([&](TObjectPtr<UPVGrowerPoint> Neighbor) { if (Neighbor && Neighbor->Primitive == Primitive) { Neighbor->Neighbors.Remove(Point); return true; } return false; })
166 Иначе
168   Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Cannot find Point with BudNumber %i while removing the point", BudNumber)
```

<a id="sym-311250"></a>

## UPVGrowerData::RemovePoint::__anondb57761f0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 156 · function

```
UPVGrowerData::RemovePoint::__anondb57761f0102(TObjectPtr<UPVGrowerPoint> Neighbor)
```

Лямбда AST · строки 156–163

```
155 Захват лямбды — [&]
157 Если (Neighbor && Neighbor->Primitive == Primitive)
159   Вызывает Neighbor->Neighbors.Remove(Point)
160   Возвращает true
162 Возвращает false
```

<a id="sym-311251"></a>

## UPVGrowerData::RemovePoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 172 · function

```
void UPVGrowerData::RemovePoint(TObjectPtr<UPVGrowerPoint> Point)
```

AST · строки 172–195

```
174 Перебор — for (TObjectPtr<UPVGrowerPoint> Neighbor : Point->Neighbors)
176   Вызывает Neighbor->Neighbors.Remove(Point)
179 Если (ensure(BudNumberIndexMap.Contains(Point->GetBudNumber())))
181   Объявляет — int32 Index = BudNumberIndexMap[Point->GetBudNumber()];
182   Объявляет — int LastIndex = Points.Num() - 1;
184   Если (Index != LastIndex)
186     Объявляет — TObjectPtr<UPVGrowerPoint> LastPoint = Points[LastIndex];
187     Вызывает Points.Swap(Index, LastIndex)
189     Записывает в BudNumberIndexMap[LastPoint->Bud.BudNumber] значение Index
192   Вызывает Points.RemoveAt(LastIndex)
193   Вызывает BudNumberIndexMap.Remove(Point->GetBudNumber())
```

<a id="sym-311252"></a>

## UPVGrowerData::GetPointIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 197 · function

```
int32 UPVGrowerData::GetPointIndex(int32 BudNumber)
```

AST · строки 197–205

```
199 Если (!BudNumberIndexMap.Contains(BudNumber))
201   Возвращает INDEX_NONE
204 Возвращает BudNumberIndexMap[BudNumber]
```

<a id="sym-311253"></a>

## UPVGrowerData::GetPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 207 · function

```
TObjectPtr<UPVGrowerPoint> UPVGrowerData::GetPoint(int32 BudNumber) const
```

AST · строки 207–215

```
209 Если (!BudNumberIndexMap.Contains(BudNumber))
211   Возвращает nullptr
214 Возвращает Points[BudNumberIndexMap[BudNumber]]
```

<a id="sym-311254"></a>

## UPVGrowerData::GetPointFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 217 · function

```
TObjectPtr<UPVGrowerPoint> UPVGrowerData::GetPointFromIndex(int32 PointIndex) const
```

AST · строки 217–225

```
219 Если (Points.IsValidIndex(PointIndex))
221   Возвращает Points[PointIndex]
224 Возвращает nullptr
```

<a id="sym-311255"></a>

## UPVGrowerData::GetPrimitiveIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 227 · function

```
int32 UPVGrowerData::GetPrimitiveIndex(int32 BranchNumber) const
```

AST · строки 227–233

```
229 Возвращает Primitives.IndexOfByPredicate([BranchNumber](UPVGrowerPrimitive* Primitive) { return Primitive->BranchNumber == BranchNumber; })
```

<a id="sym-311256"></a>

## UPVGrowerData::GetPrimitiveIndex::__anondb57761f0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 230 · function

```
UPVGrowerData::GetPrimitiveIndex::__anondb57761f0202(UPVGrowerPrimitive* Primitive)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [BranchNumber]
231 Возвращает Primitive->BranchNumber == BranchNumber
```

<a id="sym-311257"></a>

## UPVGrowerData::AddPrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 235 · function

```
void UPVGrowerData::AddPrimitive(TObjectPtr<UPVGrowerPrimitive> Primitive)
```

AST · строки 235–240

```
237 Обновляет MaxBranchNumber операцией += с 1
238 Записывает в Primitive->BranchNumber значение MaxBranchNumber
239 Вызывает AddPrimitive(Primitive, MaxBranchNumber)
```

<a id="sym-311258"></a>

## UPVGrowerData::AddPrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 242 · function

```
void UPVGrowerData::AddPrimitive(TObjectPtr<UPVGrowerPrimitive> Primitive,const int32 BranchNumber)
```

AST · строки 242–251

```
245 Если (ensureMsgf(!PrimitiveNumberIndexMap.Contains(BranchNumber), TEXT("A Primitive already exist with same branch Number %i, BranchNumber must be unique.s"), BranchNumber))
247   Вызывает Primitives.Add(Primitive)
248   Вызывает PrimitiveNumberIndexMap.Add(BranchNumber , Primitives.Num() - 1)
```

<a id="sym-311259"></a>

## UPVGrowerData::GetPrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 253 · function

```
UPVGrowerPrimitive * UPVGrowerData::GetPrimitive(int32 BranchNumber) const
```

AST · строки 253–261

```
255 Если (!PrimitiveNumberIndexMap.Contains(BranchNumber))
257   Возвращает nullptr
260 Возвращает Primitives[PrimitiveNumberIndexMap[BranchNumber]]
```

<a id="sym-311260"></a>

## UPVGrowerData::RemovePrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 263 · function

```
void UPVGrowerData::RemovePrimitive(UPVGrowerPrimitive * RemoveItem)
```

Передаёт управление RemovePrimitive с аргументами RemoveItem->BranchNumber. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает RemovePrimitive(RemoveItem->BranchNumber)
```

<a id="sym-311261"></a>

## UPVGrowerData::RemovePrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 268 · function

```
void UPVGrowerData::RemovePrimitive(int32 PrimitiveNumber,bool bRemoveChildren)
```

AST · строки 268–281

```
270 Если (UPVGrowerPrimitive* Primitive = GetPrimitive(PrimitiveNumber))
272   Объявляет — auto BranchBuds = Primitive->BranchBuds;
273   Перебор — for (auto BudNumber : BranchBuds)
275     Вызывает RemovePoint(Primitive, BudNumber)
278   Вызывает RemovePrimitiveReferences(Primitive, bRemoveChildren)
279   Вызывает RemovePrimitiveInternal(PrimitiveNumber)
```

<a id="sym-311262"></a>

## UPVGrowerData::RemovePrimitiveReferences

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 283 · function

```
void UPVGrowerData::RemovePrimitiveReferences(TObjectPtr<UPVGrowerPrimitive> Primitive,bool bRemoveChildren)
```

AST · строки 283–304

```
285 Перебор — for (auto Parent : Primitive->Parents)
287   Если (UPVGrowerPrimitive* ParentPrimitive = GetPrimitive(Parent))
289     Вызывает ParentPrimitive->Children.Remove(Primitive->BranchNumber)
293 Если (bRemoveChildren)
295   Объявляет — TArray<int32> Children = Primitive->Children;
296   Перебор — for (int32 Child : Children)
298     Если (UPVGrowerPrimitive* ChildPrimitive = GetPrimitive(Child))
300       Вызывает RemovePrimitive(ChildPrimitive->BranchNumber)
```

<a id="sym-311263"></a>

## UPVGrowerData::RemovePrimitiveInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 306 · function

```
void UPVGrowerData::RemovePrimitiveInternal(int32 PrimitiveNumber)
```

AST · строки 306–326

```
308 Если (!PrimitiveNumberIndexMap.Contains(PrimitiveNumber))
310   Завершает вызов без значения
313 Объявляет — int32 Index = PrimitiveNumberIndexMap[PrimitiveNumber];
314 Объявляет — int LastIndex = Primitives.Num() - 1;
316 Если (Index != LastIndex)
318   Объявляет — TObjectPtr<UPVGrowerPrimitive> LastPrimitive = Primitives[LastIndex];
319   Вызывает Primitives.Swap(Index, LastIndex)
321   Записывает в PrimitiveNumberIndexMap[LastPrimitive->BranchNumber] значение Index
324 Вызывает Primitives.RemoveAt(LastIndex)
325 Вызывает PrimitiveNumberIndexMap.Remove(PrimitiveNumber)
```

<a id="sym-311264"></a>

## UPVGrowerData::GetPointPrimitives

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 328 · function

```
TArray<UPVGrowerPrimitive * > UPVGrowerData::GetPointPrimitives(UPVGrowerPoint * Point) const
```

AST · строки 328–337

```
330 Объявляет — TArray<UPVGrowerPrimitive*> PointPrimitives;
331 Перебор — for (const UPVGrowerPoint* NeighborPoint : Point->Neighbors)
333   Вызывает PointPrimitives.AddUnique(NeighborPoint->Primitive)
336 Возвращает PointPrimitives
```

<a id="sym-311265"></a>

## UPVGrowerData::GetSourceBudPrimitives

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.cpp, строка 339 · function

```
TArray<UPVGrowerPrimitive * > UPVGrowerData::GetSourceBudPrimitives(int32 SourceBudNumber) const
```

AST · строки 339–351

```
341 Объявляет — TArray<UPVGrowerPrimitive*> BudPrimitives;
342 Перебор — for (UPVGrowerPrimitive* Primitive : Primitives)
344   Если (Primitive->BranchSourceBudNumber == SourceBudNumber)
346     Вызывает BudPrimitives.AddUnique(Primitive)
350 Возвращает BudPrimitives
```

<a id="sym-311266"></a>

## FPVBudDevelopment::GetDataArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 27 · function

```
TArray<int> FPVBudDevelopment::GetDataArray() const
```

AST · строки 27–30

```
29 Возвращает {Generation, BudAge, BranchAge, AgeSenescense, LightSenescense, RelativeBudAge}
```

<a id="sym-311267"></a>

## FPVBudDevelopment::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 32 · prototype

```
void FPVBudDevelopment::SetData(const TArray<int> & InArray)
```

[Разбор связанной реализации](symbols-0312.md#sym-311238)

<a id="sym-311268"></a>

## FPVBudDevelopment::ResetAge

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 34 · prototype

```
void FPVBudDevelopment::ResetAge()
```

[Разбор связанной реализации](symbols-0312.md#sym-311239)

<a id="sym-311269"></a>

## FPVBudDirection::GetDataArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 54 · function

```
TArray<FVector3f> FPVBudDirection::GetDataArray() const
```

AST · строки 54–57

```
56 Возвращает { FVector3f(Apical), FVector3f(Axillary), FVector3f(LightOptimal), FVector3f(LightSubOptimal), FVector3f(CurveGuide), FVector3f(UpVector)}
```

<a id="sym-311270"></a>

## FPVBudDirection::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 59 · prototype

```
void FPVBudDirection::SetData(const TArray<FVector3f> & InArray)
```

[Разбор связанной реализации](symbols-0312.md#sym-311240)

<a id="sym-311271"></a>

## FPVBudHormoneLevels::GetDataArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 79 · function

```
TArray<float> FPVBudHormoneLevels::GetDataArray() const
```

AST · строки 79–82

```
81 Возвращает { Apical, Axillary, AxillaryInhibition, Radical, Ethylene, Cytokinin }
```

<a id="sym-311272"></a>

## FPVBudHormoneLevels::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 84 · prototype

```
void FPVBudHormoneLevels::SetData(const TArray<float> & InArray)
```

[Разбор связанной реализации](symbols-0312.md#sym-311241)

<a id="sym-311273"></a>

## FPVBudLateralMeristem::GetDataArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 106 · function

```
TArray<float> FPVBudLateralMeristem::GetDataArray() const
```

AST · строки 106–109

```
108 Возвращает { LateralMeristem, Multiplier, Inactive, Davinci, ParentDot, RootDistance, Degredation }
```

<a id="sym-311274"></a>

## FPVBudLateralMeristem::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 111 · prototype

```
void FPVBudLateralMeristem::SetData(const TArray<float> & InArray)
```

[Разбор связанной реализации](symbols-0312.md#sym-311242)

<a id="sym-311275"></a>

## FPVBudLightDetected::GetDataArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 127 · function

```
TArray<float> FPVBudLightDetected::GetDataArray() const
```

AST · строки 127–130

```
129 Возвращает { Available, Resource, Branch, Collision }
```

<a id="sym-311276"></a>

## FPVBudLightDetected::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 132 · prototype

```
void FPVBudLightDetected::SetData(const TArray<float> & InArray)
```

[Разбор связанной реализации](symbols-0312.md#sym-311243)

<a id="sym-311277"></a>

## FPVBudStatus::GetDataArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 160 · function

```
TArray<int> FPVBudStatus::GetDataArray() const
```

AST · строки 160–163

```
162 Возвращает { ApicalMeristem, Codominant, Axillary, Seed, Dormant, Triggered, NumTriggered, Inactive, BrokenTip, Broken }
```

<a id="sym-311278"></a>

## FPVBudStatus::SetData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 165 · prototype

```
void FPVBudStatus::SetData(const TArray<int> & InArray)
```

[Разбор связанной реализации](symbols-0312.md#sym-311244)

<a id="sym-311279"></a>

## UPVGrowerPrimitive::AddBranchBud

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 267 · prototype

```
void UPVGrowerPrimitive::AddBranchBud(UPVGrowerPoint * Point)
```

[Разбор связанной реализации](symbols-0312.md#sym-311245)

<a id="sym-311280"></a>

## UPVGrowerPrimitive::InsertBranchBud

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 269 · prototype

```
void UPVGrowerPrimitive::InsertBranchBud(UPVGrowerPoint * Point,int32 Index)
```

[Разбор связанной реализации](symbols-0312.md#sym-311246)

<a id="sym-311281"></a>

## UPVGrowerPoint::GetBudNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 337 · function

```
int32 UPVGrowerPoint::GetBudNumber() const
```

AST · строки 337–337

```
337 Возвращает Bud.BudNumber
```

<a id="sym-311282"></a>

## UPVGrowerData::AddPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 379 · prototype

```
void UPVGrowerData::AddPoint(TObjectPtr<UPVGrowerPoint> Point,TObjectPtr<UPVGrowerPrimitive> Primitive,bool bAddToBranch=true)
```

[Разбор связанной реализации](symbols-0312.md#sym-311247)

Комментарий исходника

```
Add the point to Points list and associate to the branch
Increments the BudNumber and add point to BudNumberIndexMap
```

<a id="sym-311283"></a>

## UPVGrowerData::AddPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 384 · prototype

```
void UPVGrowerData::AddPoint(TObjectPtr<UPVGrowerPoint> Point,int32 BudNumber)
```

[Разбор связанной реализации](symbols-0312.md#sym-311248)

Комментарий исходника

```
Add the point to points list and also add it to BudNumberIndexMap
```

<a id="sym-311284"></a>

## UPVGrowerData::RemovePoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 386 · prototype

```
void UPVGrowerData::RemovePoint(TObjectPtr<UPVGrowerPrimitive> Primitive,int32 BudNumber)
```

[Разбор связанной реализации](symbols-0312.md#sym-311249)

<a id="sym-311285"></a>

## UPVGrowerData::RemovePoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 388 · prototype

```
void UPVGrowerData::RemovePoint(TObjectPtr<UPVGrowerPoint> Point)
```

[Разбор связанной реализации](symbols-0312.md#sym-311251)

<a id="sym-311286"></a>

## UPVGrowerData::GetPointIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 390 · prototype

```
int32 UPVGrowerData::GetPointIndex(int32 BudNumber)
```

[Разбор связанной реализации](symbols-0312.md#sym-311252)

<a id="sym-311287"></a>

## UPVGrowerData::GetPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 392 · prototype

```
TObjectPtr<UPVGrowerPoint> UPVGrowerData::GetPoint(int32 BudNumber) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311253)

<a id="sym-311288"></a>

## UPVGrowerData::GetPointFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 394 · prototype

```
TObjectPtr<UPVGrowerPoint> UPVGrowerData::GetPointFromIndex(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311254)

<a id="sym-311289"></a>

## UPVGrowerData::GetPrimitiveIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 396 · prototype

```
int32 UPVGrowerData::GetPrimitiveIndex(int32 BranchNumber) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311255)

<a id="sym-311290"></a>

## UPVGrowerData::AddPrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 398 · prototype

```
void UPVGrowerData::AddPrimitive(TObjectPtr<UPVGrowerPrimitive> Primitive)
```

[Разбор связанной реализации](symbols-0312.md#sym-311257)

<a id="sym-311291"></a>

## UPVGrowerData::AddPrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 400 · prototype

```
void UPVGrowerData::AddPrimitive(TObjectPtr<UPVGrowerPrimitive> Primitive,int32 BranchNumber)
```

[Разбор связанной реализации](symbols-0312.md#sym-311258)

<a id="sym-311292"></a>

## UPVGrowerData::GetPrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 402 · prototype

```
UPVGrowerPrimitive * UPVGrowerData::GetPrimitive(int32 BranchNumber) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311259)

<a id="sym-311293"></a>

## UPVGrowerData::RemovePrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 404 · prototype

```
void UPVGrowerData::RemovePrimitive(UPVGrowerPrimitive * RemoveItem)
```

[Разбор связанной реализации](symbols-0312.md#sym-311260)

<a id="sym-311294"></a>

## UPVGrowerData::RemovePrimitive

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 406 · prototype

```
void UPVGrowerData::RemovePrimitive(int32 PrimitiveNumber,bool bRemoveChildren=true)
```

[Разбор связанной реализации](symbols-0312.md#sym-311261)

<a id="sym-311295"></a>

## UPVGrowerData::RemovePrimitiveReferences

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 408 · prototype

```
void UPVGrowerData::RemovePrimitiveReferences(TObjectPtr<UPVGrowerPrimitive> Primitive,bool bRemoveChildren)
```

[Разбор связанной реализации](symbols-0312.md#sym-311262)

<a id="sym-311296"></a>

## UPVGrowerData::RemovePrimitiveInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 410 · prototype

```
void UPVGrowerData::RemovePrimitiveInternal(int32 PrimitiveNumber)
```

[Разбор связанной реализации](symbols-0312.md#sym-311263)

<a id="sym-311297"></a>

## UPVGrowerData::GetPointPrimitives

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 412 · prototype

```
TArray<UPVGrowerPrimitive * > UPVGrowerData::GetPointPrimitives(UPVGrowerPoint * Point) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311264)

<a id="sym-311298"></a>

## UPVGrowerData::GetSourceBudPrimitives

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVGrowerData.h, строка 414 · prototype

```
TArray<UPVGrowerPrimitive * > UPVGrowerData::GetSourceBudPrimitives(int32 SourceBudNumber) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311265)

<a id="sym-311299"></a>

## PV::StaticMeshImport::GenerateFillerVertex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 34 · function

```
FVector PV::StaticMeshImport::GenerateFillerVertex(const FVector & Pos1,const FVector & Pos2)
```

AST · строки 34–38

```
37 Возвращает ((Pos1 + Pos2) * 0.5) + (Pos1 - Pos2).GetSafeNormal().Cross(FVector::ForwardVector).Cross(FVector::UpVector)/* * 0.01*/
```

<a id="sym-311300"></a>

## PV::StaticMeshImport::RemoveUnusedVertices

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 40 · function

```
void PV::StaticMeshImport::RemoveUnusedVertices(FDynamicMesh3 & DynamicMesh)
```

AST · строки 40–46

```
42 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OrphanRemoval)
44 Вызывает DynamicMesh.RemoveUnusedVertices()
45 Вызывает DynamicMesh.CompactInPlace()
```

<a id="sym-311301"></a>

## PV::StaticMeshImport::FilterTrianglesUsingMaterials

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 48 · function

```
bool PV::StaticMeshImport::FilterTrianglesUsingMaterials(FDynamicMesh3 & DynamicMesh,const UStaticMesh * StaticMesh,const TArray<FName> & MaterialsToKeep)
```

AST · строки 48–89

```
50 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(KeepMaterial)
52 Объявляет — TSet<int32> MaterialIDs;
53 Вызывает MaterialIDs.Reserve(MaterialsToKeep.Num())
55 Перебор — for (FName MaterialName : MaterialsToKeep)
57   Объявляет — const int32 MaterialIndexToKeep = StaticMesh->GetMaterialIndex(MaterialName);
58   Если (MaterialIndexToKeep != INDEX_NONE)
60     Вызывает MaterialIDs.Add(MaterialIndexToKeep)
64 Если (MaterialIDs.Num() == 0)
66   Возвращает false
69 Объявляет — UE::Geometry::FDynamicMeshAttributeSet* MeshAttributeSet = DynamicMesh.Attributes();
70 Объявляет — UE::Geometry::FDynamicMeshMaterialAttribute* MaterialIDAttribute = MeshAttributeSet ? MeshAttributeSet->GetMaterialID() : nullptr;
72 Если (!MaterialIDAttribute)
74   Возвращает false
77 Перебор — for (int32 TriangleID : DynamicMesh.TriangleIndicesItr())
79   Объявляет — const int32 MaterialID = MaterialIDAttribute->GetValue(TriangleID);
80   Если (!MaterialIDs.Contains(MaterialID))
82     Вызывает DynamicMesh.RemoveTriangle(TriangleID)
86 Вызывает RemoveUnusedVertices(DynamicMesh)
88 Возвращает true
```

<a id="sym-311302"></a>

## PV::StaticMeshImport::ComputeNormals

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 91 · function

```
void PV::StaticMeshImport::ComputeNormals(FDynamicMesh3 & DynamicMesh)
```

AST · строки 91–116

```
93 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputeNormals)
95 Если (!DynamicMesh.HasVertexNormals())
97   Вызывает DynamicMesh.EnableVertexNormals(FVector3f::UnitX())
100 Если (DynamicMesh.Attributes() && DynamicMesh.Attributes()->NumNormalLayers() > 0)
102   Объявляет — UE::Geometry::FDynamicMeshNormalOverlay* Overlay = DynamicMesh.Attributes()->GetNormalLayer(0);
103   Перебор — for (int32 EID : Overlay->ElementIndicesItr())
105     Объявляет — int32 ParentVID = Overlay->GetParentVertex(EID);
106     Если (ParentVID != INDEX_NONE)
108       Вызывает DynamicMesh.SetVertexNormal(ParentVID, Overlay->GetElement(EID))
112 Иначе
114   Вызывает UE::Geometry::FMeshNormals::QuickComputeVertexNormals(DynamicMesh)
```

<a id="sym-311303"></a>

## PV::StaticMeshImport::ComputeVerticesCenterAndRadius_Internal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 118 · function

```
void PV::StaticMeshImport::ComputeVerticesCenterAndRadius_Internal(FDynamicMesh3 & DynamicMesh,const TArray<int32> & TriangleIds,FFloatVertexAttribute & VertexScaleAttribute)
```

AST · строки 118–279

```
143 Объявляет — const PV::DynamicMeshHelper::FFindMeshElemsResult ComponentVertexIndices = PV::DynamicMeshHelper::GetUniqueVertexIndices(DynamicMesh, TriangleIds);
145 Объявляет — FDynamicMeshAABBTree3 DynamicMeshAABBTree(&DynamicMesh, false);
146 Вызывает DynamicMeshAABBTree.Build(TriangleIds)
148 Объявляет — TArray<FVector> NewVertexPositions;
149 Вызывает NewVertexPositions.SetNum(ComponentVertexIndices.Num())
151 Объявляет — TArray<float> Scales;
152 Вызывает Scales.SetNumZeroed(ComponentVertexIndices.Num())
154 Объявляет — TArray<int32> ThisVertexTriangleIDs;
155 Цикл — for (int32 i = 0; i < ComponentVertexIndices.Num(); ++i)
157   Объявляет — const int32 VertexIndex = ComponentVertexIndices[i];
159   Объявляет — const FVector VertexNormal = FVector(DynamicMesh.GetVertexNormal(VertexIndex));
160   Объявляет — const FVector& VertexPosition = DynamicMesh.GetVertex(VertexIndex);
162   Объявляет — const FRay3d Ray(VertexPosition, -VertexNormal);
164   Вызывает ThisVertexTriangleIDs.Reset()
165   Вызывает DynamicMesh.GetVtxTriangles(VertexIndex, ThisVertexTriangleIDs)
167   Объявляет — double HitTriangleDistance = 0;
168   Объявляет — int HitTriangleID = INDEX_NONE;
169   Объявляет — FVector3d HitBaryCoords = FVector3d::Zero();
170   Объявляет — FDynamicMeshAABBTree3::FQueryOptions QueryOptions;
171   Записывает в QueryOptions.TriangleFilterF значение [&](int32 TriangleID) { return !ThisVertexTriangleIDs.Contains(TriangleID); }
172   Вызывает DynamicMeshAABBTree.FindNearestHitTriangle(Ray, HitTriangleDistance, HitTriangleID, HitBaryCoords, QueryOptions)
174   Объявляет — const float CollinearLimit = -0.5;
176   Если (HitTriangleID != INDEX_NONE)
178     Объявляет — const FVector HitNormal = DynamicMesh.GetTriBaryNormal(HitTriangleID, HitBaryCoords[0], HitBaryCoords[1], HitBaryCoords[2]);
179     Объявляет — const FVector HitLocation = DynamicMesh.GetTriBaryPoint(HitTriangleID, HitBaryCoords[0], HitBaryCoords[1], HitBaryCoords[2]);
181     Объявляет — const float Dot = HitNormal.Dot(VertexNormal);
182     Объявляет — const bool bIsOpposingAndCollinear = Dot < CollinearLimit;
183     Если (bIsOpposingAndCollinear)
185       Объявляет — const FVector Center = (HitLocation + VertexPosition) * 0.5;
186       Записывает в Scales[i] значение (VertexPosition - Center).Size()
187       Записывает в NewVertexPositions[i] значение Center
191   Если (Scales[i] == 0)
194     Объявляет — const int32 MaxNumSamples = 3;
195     Цикл — for (int32 j = 1; j <= MaxNumSamples; ++j)
197       Объявляет — double NearestDistSqr = 0.f;
198       Объявляет — const float MaxSampleDist = 100;
199       Объявляет — const FVector SamplePosition = VertexPosition - VertexNormal * MaxSampleDist / j;
200       Объявляет — const int32 NearestVertexID = DynamicMeshAABBTree.FindNearestVertex(SamplePosition, NearestDistSqr, MaxSampleDist);
201       Если (NearestVertexID == INDEX_NONE)
203         Переходит к следующей итерации — continue;
206       Объявляет — const FVector OtherVertexPosition = DynamicMesh.GetVertex(NearestVertexID);
207       Объявляет — const FVector OtherVertexNormal = FVector(DynamicMesh.GetVertexNormal(NearestVertexID));
209       Объявляет — const float Dot = OtherVertexNormal.Dot(VertexNormal);
210       Объявляет — const bool bIsOpposingAndCollinear = Dot < CollinearLimit;
211       Если (!bIsOpposingAndCollinear)
213         Переходит к следующей итерации — continue;
216       Объявляет — const FVector OpposingPosition = FVector::PointPlaneProject(VertexPosition, OtherVertexPosition, -VertexNormal);
217       Объявляет — const FVector Center = (VertexPosition + OpposingPosition) * 0.5;
218       Записывает в Scales[i] значение (VertexPosition - Center).Size()
219       Записывает в NewVertexPositions[i] значение Center
220       Выходит из ближайшего цикла или switch — break;
240 Объявляет — int32 RadiiNum = 0;
241 Объявляет — float AvgRadius = 0;
242 Перебор — for (float Scale : Scales)
244   Если (Scale > 0)
246     Операция — RadiiNum++
247     Обновляет AvgRadius операцией += с Scale
251 Если (RadiiNum > 0)
253   Обновляет AvgRadius операцией /= с RadiiNum
255   Цикл — for (int32 i = 0; i < ComponentVertexIndices.Num(); ++i)
257     Объявляет — const float Scale = Scales[i];
258     Если (Scale > 0)
260       Объявляет — const float Ratio = Scale / AvgRadius;
261       Если (Ratio > 3)
263         Записывает в Scales[i] значение 0
270 Цикл — for (int32 i = 0; i < ComponentVertexIndices.Num(); ++i)
272   Если (Scales[i] > 0)
274     Объявляет — const int32 VertexIndex = ComponentVertexIndices[i];
275     Вызывает DynamicMesh.SetVertex(VertexIndex, NewVertexPositions[i])
276     Вызывает VertexScaleAttribute.SetValue(VertexIndex, Scales[i])
```

<a id="sym-311304"></a>

## PV::StaticMeshImport::ComputeVerticesCenterAndRadius_Internal::__anonf8629dd50102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 171 · function

```
PV::StaticMeshImport::ComputeVerticesCenterAndRadius_Internal::__anonf8629dd50102(int32 TriangleID)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [&]
171 Возвращает !ThisVertexTriangleIDs.Contains(TriangleID)
```

<a id="sym-311305"></a>

## PV::StaticMeshImport::ComputeVerticesCenterAndRadius

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 281 · function

```
void PV::StaticMeshImport::ComputeVerticesCenterAndRadius(FDynamicMesh3 & DynamicMesh,FFloatVertexAttribute & VertexScaleAttribute)
```

AST · строки 281–294

```
283 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputeVerticesCenterAndRadius)
287 Объявляет — FMeshConnectedComponents ConnectedComponents(&DynamicMesh);
288 Вызывает ConnectedComponents.FindConnectedTriangles()
290 Вызывает ParallelFor(ConnectedComponents.Num(), [&](int32 Index) { ComputeVerticesCenterAndRadius_Internal(DynamicMesh, ConnectedComponents.GetComponent(Index).Indices, VertexScaleAttribute); })
```

<a id="sym-311306"></a>

## PV::StaticMeshImport::ComputeVerticesCenterAndRadius::__anonf8629dd50202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 291 · function

```
PV::StaticMeshImport::ComputeVerticesCenterAndRadius::__anonf8629dd50202(int32 Index)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [&]
292 Вызывает ComputeVerticesCenterAndRadius_Internal(DynamicMesh, ConnectedComponents.GetComponent(Index).Indices, VertexScaleAttribute)
```

<a id="sym-311307"></a>

## PV::StaticMeshImport::ExtractReductionCloud_Internal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 296 · function

```
void PV::StaticMeshImport::ExtractReductionCloud_Internal(const FDynamicMesh3 & DynamicMesh,const TArray<int32> & TriangleIds,float SearchRadiusInflate,const FFloatVertexAttribute & VertexScaleAttribute,FIntVertexAttribute & FuseToAttribute)
```

AST · строки 296–385

```
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ExtractReductionCloud_Internal)
306 Объявляет — FDynamicMeshAABBTree3 DynamicMeshAABBTree(&DynamicMesh, false);
307 Вызывает DynamicMeshAABBTree.Build(TriangleIds)
309 Объявляет — PV::DynamicMeshHelper::FFindMeshElemsResult VertexIndices = PV::DynamicMeshHelper::GetUniqueVertexIndices(DynamicMesh, TriangleIds);
311 Объявляет — const int32 MaxVertexID = DynamicMesh.MaxVertexID();
313 Объявляет — TArray<bool> Removed;
314 Вызывает Removed.SetNumZeroed(MaxVertexID)
316 Объявляет — TArray<bool> Checked;
317 Вызывает Checked.SetNumZeroed(MaxVertexID)
319 Объявляет — TArray<float> Radii;
320 Вызывает Radii.SetNumUninitialized(MaxVertexID)
322 Цикл — for (int32 i = 0; i < VertexIndices.Num(); i++)
324   Объявляет — const int32 VertexIndex = VertexIndices[i];
325   Записывает в Radii[VertexIndex] значение VertexScaleAttribute.GetValue(VertexIndex)
329 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortByRadius)
330 Вызывает VertexIndices.Sort([&](int32 A, int32 B) { return Radii[A] > Radii[B]; })
333 Цикл — for (int32 i = 0; i < VertexIndices.Num(); i++)
335   Объявляет — const int32 VertexIndex = VertexIndices[i];
337   Если (Removed[VertexIndex])
339     Переходит к следующей итерации — continue;
342   Записывает в Checked[VertexIndex] значение true
344   Объявляет — const FVector VertexPosition = DynamicMesh.GetVertex(VertexIndex);
345   Объявляет — const float VertexRadius = Radii[VertexIndex];
346   Если (VertexRadius <= 0)
348     Вызывает FuseToAttribute.SetValue(VertexIndex, VertexIndex)
349     Переходит к следующей итерации — continue;
352   Объявляет — const float SearchRadius = VertexRadius * SearchRadiusInflate;
353   Объявляет — const PV::DynamicMeshHelper::FFindMeshElemsResult OverlappingVertices = PV::DynamicMeshHelper::FindVerticesInRadius(DynamicMeshAABBTree, VertexPosition, SearchRadius);
354   Цикл — for (int32 j = 0; j < OverlappingVertices.Num(); j++)
356     Объявляет — const int32 OverlappingVertexIndex = OverlappingVertices[j];
358     Если (OverlappingVertexIndex == VertexIndex || Removed[OverlappingVertexIndex] || Checked[OverlappingVertexIndex])
362       Переходит к следующей итерации — continue;
365     Объявляет — const float OverlappingVertexRadius = Radii[OverlappingVertexIndex];
367     Если (OverlappingVertexRadius > 0)
369       Объявляет — const FVector OverlappingVertexPosition = DynamicMesh.GetVertex(OverlappingVertexIndex);
370       Объявляет — const float CombinedRadius = OverlappingVertexRadius + VertexRadius;
371       Объявляет — const float CombinedRadiusSqr = CombinedRadius * CombinedRadius;
372       Объявляет — const float DistSquared = (OverlappingVertexPosition - VertexPosition).SizeSquared();
373       Если (DistSquared > CombinedRadiusSqr)
375         Переходит к следующей итерации — continue;
379     Записывает в Removed[OverlappingVertexIndex] значение true
380     Вызывает FuseToAttribute.SetValue(OverlappingVertexIndex, VertexIndex)
383   Вызывает FuseToAttribute.SetValue(VertexIndex, VertexIndex)
```

<a id="sym-311308"></a>

## PV::StaticMeshImport::ExtractReductionCloud_Internal::__anonf8629dd50302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 330 · function

```
PV::StaticMeshImport::ExtractReductionCloud_Internal::__anonf8629dd50302(int32 A, int32 B)
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — [&]
330 Возвращает Radii[A] > Radii[B]
```

<a id="sym-311309"></a>

## PV::StaticMeshImport::FuseVerticesUsingFuseAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 387 · function

```
void PV::StaticMeshImport::FuseVerticesUsingFuseAttribute(FDynamicMesh3 & DynamicMesh,const FIntVertexAttribute & FuseToAttribute,FBooleanVertexAttribute & FillerVertexAttribute)
```

AST · строки 387–440

```
393 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FuseVerticesUsingFuseAttribute)
395 Объявляет — TArray<int32> TriangleIndices;
396 Вызывает TriangleIndices.Reserve(DynamicMesh.TriangleCount())
397 Перебор — for (int32 TID : DynamicMesh.TriangleIndicesItr())
399   Вызывает TriangleIndices.Add(TID)
402 Цикл — for (int32 i = 0; i < TriangleIndices.Num(); i++)
404   Объявляет — const int32 TriangleIndex = TriangleIndices[i];
405   Объявляет — const FIndex3i VertexIndices = DynamicMesh.GetTriangle(TriangleIndex);
407   Объявляет — TArray<int32, TInlineAllocator<3>> NewTriangleIndices;
408   Цикл — for (int32 j = 0; j < 3; j++)
410     Объявляет — const int32 FuseTo = FuseToAttribute.GetValue(VertexIndices[j]);
411     Вызывает NewTriangleIndices.AddUnique(FuseTo)
413     Вызывает FillerVertexAttribute.SetValue(VertexIndices[j], false)
416   Вызывает DynamicMesh.RemoveTriangle(TriangleIndex, false)
418   Если (NewTriangleIndices.Num() == 2)
420     Объявляет — const FVector P1 = DynamicMesh.GetVertex(NewTriangleIndices[0]);
421     Объявляет — const FVector P2 = DynamicMesh.GetVertex(NewTriangleIndices[1]);
423     Объявляет — const FVector P3 = GenerateFillerVertex(P1, P2);
424     Объявляет — const int32 P3Index = DynamicMesh.AppendVertex(P3);
425     Вызывает DynamicMesh.AppendTriangle(NewTriangleIndices[0], NewTriangleIndices[1], P3Index)
427     Вызывает FillerVertexAttribute.SetValue(P3Index, true)
429   Иначе
429     Если (NewTriangleIndices.Num() == 3)
431       Вызывает DynamicMesh.AppendTriangle(NewTriangleIndices[0], NewTriangleIndices[1], NewTriangleIndices[2])
433     Иначе
433       Если (NewTriangleIndices.Num() > 3)
435         Вызывает check(false)
439 Вызывает RemoveUnusedVertices(DynamicMesh)
```

<a id="sym-311310"></a>

## PV::StaticMeshImport::CollapseBranchesToLine

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 442 · function

```
void PV::StaticMeshImport::CollapseBranchesToLine(FDynamicMesh3 & DynamicMesh,const FFloatVertexAttribute & VertexScaleAttribute,FIntVertexAttribute & FuseToAttribute,FBooleanVertexAttribute & FillerVertexAttribute)
```

AST · строки 442–460

```
449 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CollapseBranchesToLine)
451 Объявляет — FMeshConnectedComponents ConnectedComponents(&DynamicMesh);
452 Вызывает ConnectedComponents.FindConnectedTriangles()
454 Вызывает ParallelFor(ConnectedComponents.Num(), [&](int32 Index) { ExtractReductionCloud_Internal(DynamicMesh, ConnectedComponents.GetComponent(Index).Indices, 2.f, VertexScaleAttribute, FuseToAttribute); })
459 Вызывает FuseVerticesUsingFuseAttribute(DynamicMesh, FuseToAttribute, FillerVertexAttribute)
```

<a id="sym-311311"></a>

## PV::StaticMeshImport::CollapseBranchesToLine::__anonf8629dd50402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 455 · function

```
PV::StaticMeshImport::CollapseBranchesToLine::__anonf8629dd50402(int32 Index)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [&]
456 Вызывает ExtractReductionCloud_Internal(DynamicMesh, ConnectedComponents.GetComponent(Index).Indices, 2.f, VertexScaleAttribute, FuseToAttribute)
```

<a id="sym-311312"></a>

## PV::StaticMeshImport::FindEndPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 462 · function

```
void PV::StaticMeshImport::FindEndPoints(const FDynamicMesh3 & DynamicMesh,FBooleanVertexAttribute & EndPointAttribute,const FBooleanVertexAttribute & FillerVertexAttribute)
```

AST · строки 462–526

```
468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindEndPoints)
470 Объявляет — TArray<double> xComps;
471 Объявляет — TArray<double> yComps;
472 Объявляет — TArray<double> zComps;
473 Перебор — for (int32 VertexIndex : DynamicMesh.VertexIndicesItr())
475   Объявляет — const FVector VertexPosition = DynamicMesh.GetVertex(VertexIndex);
477   Если (FillerVertexAttribute.GetValue(VertexIndex))
479     Переходит к следующей итерации — continue;
482   Объявляет — const int32 EdgeCount = DynamicMesh.GetVtxEdgeCount(VertexIndex);
483   Вызывает check(EdgeCount > 0)
485   Вызывает xComps.Reset(EdgeCount)
486   Вызывает yComps.Reset(EdgeCount)
487   Вызывает zComps.Reset(EdgeCount)
489   Перебор — for (int32 EdgeID : DynamicMesh.VtxEdgesItr(VertexIndex))
491     Объявляет — const FIndex2i VertexIDs = DynamicMesh.GetEdgeV(EdgeID);
492     Объявляет — const int32 OtherVertexID = VertexIDs.A == VertexIndex ? VertexIDs.B : VertexIDs.A;
494     Если (FillerVertexAttribute.GetValue(OtherVertexID))
496       Переходит к следующей итерации — continue;
499     Объявляет — const FVector NeighbourVertexPosition = DynamicMesh.GetVertex(OtherVertexID);
500     Объявляет — const FVector Dir = (NeighbourVertexPosition - VertexPosition).GetSafeNormal();
501     Вызывает xComps.Add(Dir.X)
502     Вызывает yComps.Add(Dir.Y)
503     Вызывает zComps.Add(Dir.Z)
506   Если (!ensure(xComps.Num() > 0))
508     Переходит к следующей итерации — continue;
511   Объявляет — const double* MaxXComp = Algo::MaxElement(xComps);
512   Объявляет — const double* MinXComp = Algo::MinElement(xComps);
513   Объявляет — const double* MaxYComp = Algo::MaxElement(yComps);
514   Объявляет — const double* MinYComp = Algo::MinElement(yComps);
515   Объявляет — const double* MaxZComp = Algo::MaxElement(zComps);
516   Объявляет — const double* MinZComp = Algo::MinElement(zComps);
518   Объявляет — const double xDiff = *MaxXComp - *MinXComp;
519   Объявляет — const double yDiff = *MaxYComp - *MinYComp;
520   Объявляет — const double zDiff = *MaxZComp - *MinZComp;
521   Объявляет — const double MaxDiff = FMath::Max3(xDiff, yDiff, zDiff);
523   Объявляет — const bool bIsEndPoint = MaxDiff <= 1.0;
524   Вызывает EndPointAttribute.SetValue(VertexIndex, bIsEndPoint)
```

<a id="sym-311313"></a>

## PV::StaticMeshImport::ConnectAndTraceBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 528 · function

```
void PV::StaticMeshImport::ConnectAndTraceBranches(FDynamicMesh3 & DynamicMesh,const FBooleanVertexAttribute & RootPointAttribute,FFloatVertexAttribute & VertexScaleAttribute,FBooleanVertexAttribute & EndPointAttribute,FBooleanVertexAttribute & FillerVertexAttribute,FFloatVertexAttribute & LengthFromRootAttribute,FIntVertexAttribute & NextBranchPointAttribute)
```

AST · строки 528–950

```
561 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConnectAndTraceBranches)
563 Объявляет — using namespace PV::ImportHelper;
565 Объявляет — FMeshConnectedComponents ConnectedComponents(&DynamicMesh);
566 Вызывает ConnectedComponents.FindConnectedVertices()
568 Объявляет — const TFunction<bool(int32)> VertexFilter = [&](int32 VertexID) { return !FillerVertexAttribute.GetValue(VertexID); };
570 Если (ConnectedComponents.Components.Num() == 1)
573   Вызывает ComputeLengthFromRoot(DynamicMesh, RootPointAttribute, EndPointAttribute, LengthFromRootAttribute, VertexFilter)
574   Вызывает TraceBranches(DynamicMesh, LengthFromRootAttribute, RootPointAttribute, EndPointAttribute, NextBranchPointAttribute, VertexFilter)
575   Завершает вызов без значения
578 Объявляет — const TArray<int32> EndPointVertexIndices = EndPointAttribute.FindAllNonZero();
579 Объявляет — const int32 NumEndPoints = EndPointVertexIndices.Num();
581 Объявляет — TArray<int32> VertexIndexToNodeIndex;
583 Вызывает VertexIndexToNodeIndex.SetNum(DynamicMesh.MaxVertexID())
584 Цикл — for (int32 i = 0; i < ConnectedComponents.Components.Num(); ++i)
586   Перебор — for (int32 VertexID : ConnectedComponents.Components[i].Indices)
588     Записывает в VertexIndexToNodeIndex[VertexID] значение i
593 Операция — struct FCandidateEdge { FIndex2i Edge = FIndex2i(INDEX_NONE, INDEX_NONE); FVector TargetPoint = FVector::ZeroVector; float Dist = 0.f; float TargetPointEdgeAlpha = 0.f; float TargetPointScale = 0.f; }
603 Объявляет — TArray<TMap<int32, TArray<FCandidateEdge>>> EndPointsCandidateEdges;
604 Вызывает EndPointsCandidateEdges.SetNum(NumEndPoints)
607 Операция — using FEndPointArray = TArray<int32, TInlineAllocator<4>>;
608 Объявляет — TArray<TMap<int32, FEndPointArray>> NodesIncomingEndPoints;
609 Вызывает NodesIncomingEndPoints.SetNum(ConnectedComponents.Components.Num())
612 Объявляет — const FDynamicMeshAABBTree3 DynamicMeshAABBTree(&DynamicMesh);
613 Объявляет — float GlobalMaxVertexScale = 0.f;
614 Перебор — for (int32 VID : DynamicMesh.VertexIndicesItr())
616   Записывает в GlobalMaxVertexScale значение FMath::Max(GlobalMaxVertexScale, VertexScaleAttribute.GetValue(VID))
619 Цикл — for (int32 EndPointIndex = 0; EndPointIndex < NumEndPoints; ++EndPointIndex)
621   Объявляет — const int32 EndPointVertexIndex = EndPointVertexIndices[EndPointIndex];
622   Объявляет — const FVector VertexPosition = DynamicMesh.GetVertex(EndPointVertexIndex);
623   Объявляет — const int32 EndPointNodeIndex = VertexIndexToNodeIndex[EndPointVertexIndex];
624   Объявляет — const float ThisPointScale = VertexScaleAttribute.GetValue(EndPointVertexIndex);
625   Объявляет — const float ScaleInflation = 1.25f;
626   Объявляет — const PV::DynamicMeshHelper::FFindMeshElemsResult CloseTriangles = PV::DynamicMeshHelper::FindTrianglesInRadius( DynamicMeshAABBTree, VertexPosition, ThisPointScale * ScaleInflation, [&VertexScaleAttribute, ScaleInflation](int32 VID) { return VertexScaleAttribute.GetValue(VID) * ScaleInflation; }, GlobalMaxVertexScale * ScaleInflation );
634   Объявляет — TMap<int32, TArray<FIndex3i>> NodeToTriangles;
635   Перебор — for (const int32 TriangleID : CloseTriangles)
637     Объявляет — const FIndex3i Triangle = DynamicMesh.GetTriangle(TriangleID);
638     Объявляет — const int32 OtherNodeIndex = VertexIndexToNodeIndex[Triangle.A];
639     Если (OtherNodeIndex == EndPointNodeIndex)
641       Переходит к следующей итерации — continue;
643     Вызывает NodeToTriangles.FindOrAdd(OtherNodeIndex).Add(Triangle)
646   Перебор — for (const auto& [NodeIndex, Triangles] : NodeToTriangles)
648     Объявляет — TArray<FCandidateEdge>& CandidateEdges = EndPointsCandidateEdges[EndPointIndex].FindOrAdd(NodeIndex);
650     Перебор — for (const FIndex3i& Triangle : Triangles)
652       Цикл — for (int32 j = 0; j < 3; ++j)
654         Объявляет — FIndex2i Edge = FIndex2i(Triangle[j], Triangle[(j + 1) % 3]);
655         Вызывает Edge.Sort()
657         Если (FillerVertexAttribute.GetValue(Edge.A) || FillerVertexAttribute.GetValue(Edge.B))
659           Переходит к следующей итерации — continue;
662         Объявляет — const FVector VertexA = DynamicMesh.GetVertex(Edge.A);
663         Объявляет — const FVector VertexB = DynamicMesh.GetVertex(Edge.B);
664         Объявляет — const FVector ClosestPoint = FMath::ClosestPointOnSegment(VertexPosition, VertexA, VertexB);
666         Объявляет — const float DistAlongEdge = (VertexA - ClosestPoint).Size();
667         Объявляет — const float EdgeSize = (VertexB - VertexA).Size();
668         Объявляет — const float EdgeAlpha = EdgeSize > 0.f ? DistAlongEdge / EdgeSize : 0.f;
670         Объявляет — const float VertexScaleA = VertexScaleAttribute.GetValue(Edge.A);
671         Объявляет — const float VertexScaleB = VertexScaleAttribute.GetValue(Edge.B);
672         Объявляет — const float TargetScale = FMath::Lerp(VertexScaleA, VertexScaleB, EdgeAlpha);
674         Объявляет — const float DistToEdge = (VertexPosition - ClosestPoint).Size();
675         Если (DistToEdge > (TargetScale + ThisPointScale) * ScaleInflation)
677           Переходит к следующей итерации — continue;
680         Объявляет — const bool bAlreadyAdded = CandidateEdges.FindByPredicate([&](const auto& X) { return X.Edge == Edge; }) != nullptr;
681         Если (bAlreadyAdded)
683           Переходит к следующей итерации — continue;
686         Объявляет — FCandidateEdge& Candidate = CandidateEdges.AddDefaulted_GetRef();
687         Записывает в Candidate.Edge значение Edge
688         Записывает в Candidate.TargetPoint значение ClosestPoint
689         Записывает в Candidate.Dist значение DistToEdge
690         Записывает в Candidate.TargetPointEdgeAlpha значение EdgeAlpha
691         Записывает в Candidate.TargetPointScale значение TargetScale
695     Если (CandidateEdges.Num() > 0)
697       Вызывает NodesIncomingEndPoints[NodeIndex].FindOrAdd(EndPointNodeIndex).Add(EndPointIndex)
705 Вызывает ComputeLengthFromRoot(DynamicMesh, RootPointAttribute, EndPointAttribute, LengthFromRootAttribute, VertexFilter)
706 Вызывает TraceBranches(DynamicMesh, LengthFromRootAttribute, RootPointAttribute, EndPointAttribute, NextBranchPointAttribute, VertexFilter)
710 Объявляет — TArray<bool> VisitedNodes;
711 Вызывает VisitedNodes.SetNumZeroed(ConnectedComponents.Components.Num())
713 Объявляет — int32 BFSQueueIndex = 0;
714 Объявляет — TArray<int32> BFSQueues[2];
716 Объявляет — const TArray<int32> RootPointVertexIndices = RootPointAttribute.FindAllNonZero();
717 Перебор — for (int32 RootPointVertexIndex : RootPointVertexIndices)
719   Объявляет — const int32 RootNodeIndex = VertexIndexToNodeIndex[RootPointVertexIndex];
720   Если (!VisitedNodes[RootNodeIndex])
722     Записывает в VisitedNodes[RootNodeIndex] значение true
723     Вызывает BFSQueues[BFSQueueIndex].Add(RootNodeIndex)
728 Операция — struct FLevelConnection { int32 TargetNode = INDEX_NONE; int32 SourceNode = INDEX_NONE; int32 EndPointIndex = INDEX_NONE; FIndex2i TargetEdge = FIndex2i(INDEX_NONE, INDEX_NONE); FVector TargetPoint = FVector::ZeroVector; float TargetPointEdgeAlpha = 0.f; float TargetPointScale = 0.f; float Dist = MAX_flt; }
739 Объявляет — TArray<FLevelConnection> LevelConnections;
740 Объявляет — TArray<int32> EndPointToAttachVertex;
745 Объявляет — TMap<int32, int32> VertexIDRemap;
746 Объявляет — const auto ResolveVertexID = [&VertexIDRemap](int32 ID) -> int32 { if (ID == INDEX_NONE) { return INDEX_NONE; } int32 Root = ID; while (const int32* Next = VertexIDRemap.Find(Root)) { Root = *Next; } while (ID != Root) { int32& Slot = VertexIDRemap.FindChecked(ID); const int32 Next = Slot; Slot = Root; ID = Next; } return Root; };
767 Цикл с условием — while (BFSQueues[BFSQueueIndex].Num() > 0)
769   Объявляет — const int32 NextBFSQueueIndex = (BFSQueueIndex + 1) % 2;
770   Объявляет — TArray<int32>& NextBFSQueue = BFSQueues[NextBFSQueueIndex];
771   Вызывает BFSQueues[NextBFSQueueIndex].Reset()
772   Вызывает LevelConnections.Reset()
774   Перебор — for (int32 NodeIndex : BFSQueues[BFSQueueIndex])
776     Перебор — for (const auto& [SourceNodeIndex, EndPointIndices] : NodesIncomingEndPoints[NodeIndex])
778       Если (VisitedNodes[SourceNodeIndex])
780         Переходит к следующей итерации — continue;
784       Объявляет — FLevelConnection BestConnection;
785       Записывает в BestConnection.TargetNode значение NodeIndex
786       Записывает в BestConnection.SourceNode значение SourceNodeIndex
788       Перебор — for (int32 EndPointIndex : EndPointIndices)
790         Объявляет — const TArray<FCandidateEdge>* CandidatesPtr = EndPointsCandidateEdges[EndPointIndex].Find(NodeIndex);
791         Если (!CandidatesPtr || CandidatesPtr->Num() == 0)
793           Переходит к следующей итерации — continue;
796         Объявляет — bool bFoundOnTrace = false;
797         Объявляет — FIndex2i BestEdge = FIndex2i(INDEX_NONE, INDEX_NONE);
798         Объявляет — FVector BestTargetPoint = FVector::ZeroVector;
799         Объявляет — float BestDist = MAX_flt;
800         Объявляет — float BestEdgeAlpha = 0.f;
801         Объявляет — float BestTargetScale = 0.f;
803         Перебор — for (const FCandidateEdge& Candidate : *CandidatesPtr)
805           Объявляет — const int32 NextA = NextBranchPointAttribute.GetValue(Candidate.Edge.A);
806           Объявляет — const int32 NextB = NextBranchPointAttribute.GetValue(Candidate.Edge.B);
807           Объявляет — const bool bOnTrace = (NextA == Candidate.Edge.B) || (NextB == Candidate.Edge.A);
809           Если (bOnTrace && (!bFoundOnTrace || Candidate.Dist < BestDist))
811             Записывает в bFoundOnTrace значение true
812             Записывает в BestEdge значение Candidate.Edge
813             Записывает в BestTargetPoint значение Candidate.TargetPoint
814             Записывает в BestDist значение Candidate.Dist
815             Записывает в BestEdgeAlpha значение Candidate.TargetPointEdgeAlpha
816             Записывает в BestTargetScale значение Candidate.TargetPointScale
818           Иначе
818             Если (!bOnTrace && !bFoundOnTrace && Candidate.Dist < BestDist)
821               Записывает в BestEdge значение Candidate.Edge
822               Записывает в BestTargetPoint значение Candidate.TargetPoint
823               Записывает в BestDist значение Candidate.Dist
824               Записывает в BestEdgeAlpha значение Candidate.TargetPointEdgeAlpha
825               Записывает в BestTargetScale значение Candidate.TargetPointScale
829         Если (BestEdge.A != INDEX_NONE && BestDist < BestConnection.Dist)
831           Записывает в BestConnection.EndPointIndex значение EndPointIndex
832           Записывает в BestConnection.TargetEdge значение BestEdge
833           Записывает в BestConnection.TargetPoint значение BestTargetPoint
834           Записывает в BestConnection.Dist значение BestDist
835           Записывает в BestConnection.TargetPointEdgeAlpha значение BestEdgeAlpha
836           Записывает в BestConnection.TargetPointScale значение BestTargetScale
840       Если (BestConnection.EndPointIndex != INDEX_NONE)
842         Вызывает LevelConnections.Add(BestConnection)
843         Вызывает NextBFSQueue.Add(SourceNodeIndex)
844         Записывает в VisitedNodes[SourceNodeIndex] значение true
849   Если (LevelConnections.IsEmpty())
851     Выходит из ближайшего цикла или switch — break;
855   Вызывает EndPointToAttachVertex.Init(INDEX_NONE, NumEndPoints)
857   Объявляет — TMap<FIndex2i, TArray<int32>> EdgeToConnectionIndices;
858   Цикл — for (int32 i = 0; i < LevelConnections.Num(); ++i)
860     Вызывает EdgeToConnectionIndices.FindOrAdd(LevelConnections[i].TargetEdge).Add(i)
863   Перебор — for (auto& [Edge, ConnectionIndices] : EdgeToConnectionIndices)
865     Вызывает ConnectionIndices.Sort([&](int32 A, int32 B) { return LevelConnections[A].TargetPointEdgeAlpha < LevelConnections[B].TargetPointEdgeAlpha; })
872     Объявляет — int32 TailA = ResolveVertexID(Edge.A);
873     Объявляет — const int32 TailB = ResolveVertexID(Edge.B);
874     Перебор — for (const int32 ConnIdx : ConnectionIndices)
876       Объявляет — const FLevelConnection& Conn = LevelConnections[ConnIdx];
878       Объявляет — const bool bSnapToTailA = DynamicMesh.GetVertex(TailA).Equals(Conn.TargetPoint, 1.f);
879       Если (bSnapToTailA)
881         Записывает в EndPointToAttachVertex[Conn.EndPointIndex] значение TailA
882         Переходит к следующей итерации — continue;
885       Объявляет — const bool bSnapToTailB = DynamicMesh.GetVertex(TailB).Equals(Conn.TargetPoint, 1.f);
886       Если (bSnapToTailB)
888         Записывает в EndPointToAttachVertex[Conn.EndPointIndex] значение TailB
889         Переходит к следующей итерации — continue;
892       Если (DynamicMesh.FindEdge(TailA, TailB) == FDynamicMesh3::InvalidID)
895         Переходит к следующей итерации — continue;
898       Объявляет — FDynamicMesh3::FEdgeSplitInfo EdgeSplitInfo;
899       Объявляет — const UE::Geometry::EMeshResult SplitResult = DynamicMesh.SplitEdge(TailA, TailB, EdgeSplitInfo);
900       Если (!ensure(SplitResult == UE::Geometry::EMeshResult::Ok))
902         Переходит к следующей итерации — continue;
905       Вызывает DynamicMesh.SetVertex(EdgeSplitInfo.NewVertex, Conn.TargetPoint)
906       Вызывает VertexScaleAttribute.SetValue(EdgeSplitInfo.NewVertex, Conn.TargetPointScale)
907       Вызывает FillerVertexAttribute.SetValue(EdgeSplitInfo.NewVertex, false)
909       Записывает в EndPointToAttachVertex[Conn.EndPointIndex] значение EdgeSplitInfo.NewVertex
910       Записывает в TailA значение EdgeSplitInfo.NewVertex
914   Перебор — for (const FLevelConnection& Conn : LevelConnections)
916     Объявляет — const int32 EndPointVertexIndex = EndPointVertexIndices[Conn.EndPointIndex];
917     Объявляет — const int32 AttachVertex = EndPointToAttachVertex[Conn.EndPointIndex];
918     Если (AttachVertex == INDEX_NONE)
920       Переходит к следующей итерации — continue;
923     Вызывает EndPointAttribute.SetValue(EndPointVertexIndex, false)
924     Вызывает EndPointAttribute.SetValue(AttachVertex, false)
926     Объявляет — FDynamicMesh3::FMergeVerticesOptions MergeOptions;
927     Записывает в MergeOptions.bAllowNonBoundaryBowtieCreation значение true
929     Объявляет — FDynamicMesh3::FMergeVerticesInfo MergeInfo;
930     Объявляет — const UE::Geometry::EMeshResult MergeResult = DynamicMesh.MergeVertices( AttachVertex, // KeepVid: attachment point on the parent skeleton EndPointVertexIndex, // DiscardVid: endpoint being welded in 0.0, // InterpolationT: 0 = keep KeepVid position exactly MergeOptions, MergeInfo );
937     Если (ensure(MergeResult == UE::Geometry::EMeshResult::Ok))
939       Вызывает VertexIDRemap.Add(EndPointVertexIndex, AttachVertex)
945   Вызывает ComputeLengthFromRoot(DynamicMesh, RootPointAttribute, EndPointAttribute, LengthFromRootAttribute, VertexFilter)
946   Вызывает TraceBranches(DynamicMesh, LengthFromRootAttribute, RootPointAttribute, EndPointAttribute, NextBranchPointAttribute, VertexFilter)
948   Записывает в BFSQueueIndex значение NextBFSQueueIndex
```

<a id="sym-311314"></a>

## PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 568 · function

```
PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50502(int32 VertexID)
```

Лямбда AST · строки 568–568

```
568 Захват лямбды — [&]
568 Возвращает !FillerVertexAttribute.GetValue(VertexID)
```

<a id="sym-311315"></a>

## PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 630 · function

```
PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50602(int32 VID)
```

Лямбда AST · строки 630–630

```
630 Захват лямбды — [&VertexScaleAttribute, ScaleInflation]
630 Возвращает VertexScaleAttribute.GetValue(VID) * ScaleInflation
```

<a id="sym-311316"></a>

## PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 680 · function

```
PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50702(const auto& X)
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — [&]
680 Возвращает X.Edge == Edge
```

<a id="sym-311317"></a>

## PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 747 · function

```
int32 PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50802(int32 ID)
```

Лямбда AST · строки 747–765

```
746 Захват лямбды — [&VertexIDRemap]
748 Если (ID == INDEX_NONE)
750   Возвращает INDEX_NONE
752 Объявляет — int32 Root = ID;
753 Цикл с условием — while (const int32* Next = VertexIDRemap.Find(Root))
755   Записывает в Root значение *Next
757 Цикл с условием — while (ID != Root)
759   Объявляет — int32& Slot = VertexIDRemap.FindChecked(ID);
760   Объявляет — const int32 Next = Slot;
761   Записывает в Slot значение Root
762   Записывает в ID значение Next
764 Возвращает Root
```

<a id="sym-311318"></a>

## PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 866 · function

```
PV::StaticMeshImport::ConnectAndTraceBranches::__anonf8629dd50902(int32 A, int32 B)
```

Лямбда AST · строки 866–868

```
865 Захват лямбды — [&]
867 Возвращает LevelConnections[A].TargetPointEdgeAlpha < LevelConnections[B].TargetPointEdgeAlpha
```

<a id="sym-311319"></a>

## PV::StaticMeshImport::FindRootPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 952 · function

```
void PV::StaticMeshImport::FindRootPoints(const FDynamicMesh3 & DynamicMesh,FBooleanVertexAttribute & RootPointAttribute,FBooleanVertexAttribute & EndPointAttribute)
```

AST · строки 952–977

```
958 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindRootPoints)
963 Объявляет — const FAxisAlignedBox3d BoxBounds = DynamicMesh.GetBounds();
965 Перебор — for (int32 VertexIndex : EndPointAttribute.FindAllNonZero())
967   Объявляет — const FVector VertexPosition = DynamicMesh.GetVertex(VertexIndex);
969   Объявляет — const float Z = FMath::GetMappedRangeValueClamped(FVector2D(BoxBounds.Min.Z, BoxBounds.Max.Z), FVector2D(0, 1), VertexPosition.Z);
970   Объявляет — const bool bIsRootPoint = Z <= 0.1;
971   Если (bIsRootPoint)
973     Вызывает RootPointAttribute.SetValue(VertexIndex, true)
974     Вызывает EndPointAttribute.SetValue(VertexIndex, false)
```

<a id="sym-311320"></a>

## PV::StaticMeshImport::ImportGrowthDataFromStaticMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.cpp, строка 981 · function

```
PV::StaticMeshImport::EImportResult PV::StaticMeshImport::ImportGrowthDataFromStaticMesh(const FPVImportStaticMeshParams & InParams,const FPVImportStaticMeshDebugParams & InDebugParams,FPVImportStaticMeshOutput & Output)
```

Границы Ctags · строки 981–1159

```
983 Объявляет — using namespace PV::ImportHelper;
985 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImportGrowthDataFromStaticMesh)
987 Если (!InParams.StaticMeshAsset)
989   Возвращает EImportResult::InvalidSourceMesh
992 Если (InParams.StaticMeshAsset->IsCompiling())
994   Возвращает EImportResult::MeshNotReady
997 Если (InParams.MaterialsToKeep.Num() == 0)
999   Возвращает EImportResult::InvalidMaterialFilter
1002 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
1004 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StaticMeshToDynamicMesh)
1006 Объявляет — FText OutErrorMessage;
1007 Объявляет — UE::Conversion::FStaticMeshConversionOptions Options;
1008 Если (!UE::Conversion::StaticMeshToDynamicMesh(InParams.StaticMeshAsset, DynamicMesh, OutErrorMessage, Options))
1010   Возвращает EImportResult::InvalidMeshData
1014 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::InitialMesh)
1016   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1017   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1020 Если (!FilterTrianglesUsingMaterials(DynamicMesh, InParams.StaticMeshAsset, InParams.MaterialsToKeep))
1022   Возвращает EImportResult::InvalidMaterialFilter
1025 Объявляет — const FVector VisualizationOffset = FVector(0, DynamicMesh.GetBounds().Extents().Y * 2, 0);
1026 Вызывает AddDynamicMeshToCollection(DynamicMesh, Output.VisualizationCollection, FTransform(VisualizationOffset))
1028 Вызывает ComputeNormals(DynamicMesh)
1029 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::ComputeNormals)
1031   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1032   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1035 Вызывает ComputeVerticesCenterAndRadius( DynamicMesh, VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh) )
1039 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::ComputeVerticesCenterAndRadius)
1041   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1042   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1043   Вызывает VertexScaleAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1046 Вызывает CollapseBranchesToLine( DynamicMesh, VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh), FuseToAttributeDefinition.GetOrAttachAttribute(DynamicMesh), FillerVertexAttributeDefinition.GetOrAttachAttribute(DynamicMesh) )
1052 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::CollapseBranchesToLine)
1054   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1055   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1056   Вызывает FuseToAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1057   Вызывает VertexScaleAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1060 Вызывает FindEndPoints( DynamicMesh, EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), FillerVertexAttributeDefinition.GetOrAttachAttribute(DynamicMesh) )
1065 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::FindEndPoints)
1067   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1068   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1069   Вызывает EndPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1072 Вызывает FindRootPoints( DynamicMesh, RootPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh) )
1077 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::FindRootPoints)
1079   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1080   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1081   Вызывает RootPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1082   Вызывает EndPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1085 Объявляет — TArray<FMeshBranchHierarchy> DynamicMeshBranchHierarchies;
1086 Вызывает ConnectAndTraceBranches( DynamicMesh, RootPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh), EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), FillerVertexAttributeDefinition.GetOrAttachAttribute(DynamicMesh), LengthFromRootAttributeDefinition.GetOrAttachAttribute(DynamicMesh), NextBranchPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh) )
1095 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::ConnectBranchesToParent)
1097   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1098   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1099   Вызывает RootPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1100   Вызывает VertexScaleAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1101   Вызывает EndPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1102   Вызывает FillerVertexAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1103   Вызывает LengthFromRootAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1104   Вызывает NextBranchPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1107 Вызывает ExtractBranchHierarchies( DynamicMesh, RootPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), NextBranchPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh), LengthFromRootAttributeDefinition.GetOrAttachAttribute(DynamicMesh), DynamicMeshBranchHierarchies )
1118 Объявляет — TArray<FPVBranchHierarchyDescription> BranchHierarchyDescriptions;
1119 Вызывает ConvertDynamicMeshBranchHierarchiesToBranchDescription( DynamicMesh, VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh), EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), DynamicMeshBranchHierarchies, BranchHierarchyDescriptions )
1127 Если (InDebugParams.DebugState == EPVImportStaticMeshDebugState::ComputeBranchHierarchies)
1129   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
1130   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
1131   Вызывает AddBranchHierarchiesToCollection(BranchHierarchyDescriptions, DebugCollection)
1132   Вызывает RootPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1133   Вызывает EndPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1134   Вызывает VertexScaleAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1135   Вызывает LengthFromRootAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1136   Вызывает NextBranchPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
1139 Если (!PV::ImportHelper::GenerateGrowthDataFromBranchHierarchies(Output.GrowthDataCollection, BranchHierarchyDescriptions))
1141   Возвращает EImportResult::FailedToGenerateGrowthData
1146 Вызывает AddDynamicMeshVerticesToCollection( DynamicMesh, EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), FTransform(VisualizationOffset), Output.VisualizationCollection, PVImportNames::TipVisualizationGroup, PVImportNames::TipVisualizationPositionAttribute )
1155 Вызывает AddBranchHierarchiesToCollection(BranchHierarchyDescriptions, Output.VisualizationCollection, VisualizationOffset)
1158 Возвращает EImportResult::Success
```

<a id="sym-311321"></a>

## PV::StaticMeshImport::ImportGrowthDataFromStaticMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_StaticMesh.h, строка 24 · prototype

```
EImportResult PV::StaticMeshImport::ImportGrowthDataFromStaticMesh(const FPVImportStaticMeshParams & InParams,const FPVImportStaticMeshDebugParams & InDebugParams,FPVImportStaticMeshOutput & Output)
```

[Разбор связанной реализации](symbols-0312.md#sym-311320)

<a id="sym-311322"></a>

## PV::Texture2DImport::Internal::GetPixelIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 43 · function

```
int32 PV::Texture2DImport::Internal::GetPixelIndex(const FVector2i & PixelCoords,int32 ImageWidth)
```

AST · строки 43–46

```
45 Возвращает PixelCoords.X + PixelCoords.Y * ImageWidth
```

<a id="sym-311323"></a>

## PV::Texture2DImport::Internal::PixelCoordToUV

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 48 · function

```
FVector2f PV::Texture2DImport::Internal::PixelCoordToUV(const FVector2i & PixelCoord,const FVector2i & ImageSize)
```

AST · строки 48–53

```
50 Объявляет — const float U = ImageSize.X > 1 ? PixelCoord.X / static_cast<float>(ImageSize.X - 1) : 0;
51 Объявляет — const float V = ImageSize.Y > 1 ? PixelCoord.Y / static_cast<float>(ImageSize.Y - 1) : 0;
52 Возвращает FVector2f(U, V)
```

<a id="sym-311324"></a>

## PV::Texture2DImport::Internal::SampleImage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 55 · function

```
bool PV::Texture2DImport::Internal::SampleImage(UTexture2D & InTexture2D,FVector2i & InOutSampleSize,TArray<bool> & OutBlackAndWhiteImageData,bool bInvertImage,float WhiteLevel,EPCGTextureColorChannel ColorChannel)
```

AST · строки 55–126

```
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — FTextureSource& InTextureSource = InTexture2D.Source;
66   Если (!InTextureSource.IsValid())
68     Возвращает false
74   Объявляет — const FTextureSource::FMipLock LockedMip0(FTextureSource::ELockState::ReadOnly, &InTextureSource, 0);
75   Вызывает check(LockedMip0.IsValid())
77   Объявляет — const int32 ImageWith = LockedMip0.Image.GetWidth();
78   Объявляет — const int32 ImageHeight = LockedMip0.Image.GetHeight();
79   Записывает в InOutSampleSize.X значение FMath::Min(InOutSampleSize.X, ImageWith)
80   Записывает в InOutSampleSize.Y значение FMath::Min(InOutSampleSize.Y, ImageHeight)
82   Вызывает OutBlackAndWhiteImageData.SetNum(InOutSampleSize.X * InOutSampleSize.Y)
83   Цикл — for (int32 x = 0; x < InOutSampleSize.X; x++)
85     Цикл — for (int32 y = 0; y < InOutSampleSize.Y; y++)
87       Объявляет — const FVector2i PixelCoords = FVector2i(x, y);
88       Объявляет — const FVector2f UV = PixelCoordToUV(PixelCoords, InOutSampleSize);
90       Объявляет — const int32 SamplePosX = FMath::RoundToInt(UV.X * (ImageWith - 1));
91       Объявляет — const int32 SamplePosY = FMath::RoundToInt(UV.Y * (ImageHeight - 1));
92       Вызывает check(SamplePosX >= 0 && SamplePosX < ImageWith)
93       Вызывает check(SamplePosY >= 0 && SamplePosY < ImageHeight)
95       Объявляет — const FLinearColor PixelColor = LockedMip0.Image.GetOnePixelLinear(SamplePosX, SamplePosY);
97       Объявляет — float MaskedColor = 0;
98       Выбор ветви — switch (ColorChannel)
100         Ветка EPCGTextureColorChannel::Red
101           Записывает в MaskedColor значение PixelColor.R
102           Выходит из ближайшего цикла или switch — break;
103         Ветка EPCGTextureColorChannel::Green
104           Записывает в MaskedColor значение PixelColor.G
105           Выходит из ближайшего цикла или switch — break;
106         Ветка EPCGTextureColorChannel::Blue
107           Записывает в MaskedColor значение PixelColor.B
108           Выходит из ближайшего цикла или switch — break;
109         Ветка EPCGTextureColorChannel::Alpha
110           Записывает в MaskedColor значение PixelColor.A
111           Выходит из ближайшего цикла или switch — break;
112         Ветка default
113           Выходит из ближайшего цикла или switch — break;
116       Объявляет — const float Alpha = bInvertImage ? 1.0 - MaskedColor : MaskedColor;
117       Объявляет — const int32 PixelIndex = GetPixelIndex(PixelCoords, InOutSampleSize.X);
118       Записывает в OutBlackAndWhiteImageData[PixelIndex] значение Alpha > WhiteLevel
122   Возвращает true
123   Ветка препроцессора — #else
124     Возвращает false
```

<a id="sym-311325"></a>

## PV::Texture2DImport::Internal::TraceImage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 128 · function

```
void PV::Texture2DImport::Internal::TraceImage(const TArray<bool> & ImageData,const FVector2i & ImageSize,TArray<FPolygon2f> & OutCurves)
```

AST · строки 128–160

```
130 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TraceImage)
132 Объявляет — const auto ValueQuery = [&](int32 X, int32 Y)->double { return ImageData[GetPixelIndex(FVector2i(X, Y), ImageSize.X)]; };
136 Объявляет — const TArray<PCGSpatialAlgo::FPCGMarchingSquareResult> Results = PCGSpatialAlgo::MarchingSquares( ImageSize.X, ImageSize.Y, 1, ValueQuery, false );
144 Объявляет — TArray<FVector2f> PerimeterCurve;
145 Вызывает OutCurves.Reserve(Results.Num())
146 Перебор — for (const PCGSpatialAlgo::FPCGMarchingSquareResult& Result : Results)
148   Если (!Result.bClosed)
150     Переходит к следующей итерации — continue;
153   Вызывает PerimeterCurve.Reset(Result.LinkedGridCoordinates.Num())
154   Перебор — for (const FVector2D& Coordinate : Result.LinkedGridCoordinates)
156     Вызывает PerimeterCurve.Add(FVector2f(Coordinate.X / (ImageSize.X - 1), Coordinate.Y / (ImageSize.Y - 1)))
158   Вызывает OutCurves.Emplace(MoveTemp(PerimeterCurve))
```

<a id="sym-311326"></a>

## PV::Texture2DImport::Internal::TraceImage::__anoneb50d3270102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 133 · function

```
double PV::Texture2DImport::Internal::TraceImage::__anoneb50d3270102(int32 X, int32 Y)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [&]
134 Возвращает ImageData[GetPixelIndex(FVector2i(X, Y), ImageSize.X)]
```

<a id="sym-311327"></a>

## PV::Texture2DImport::Internal::RemoveSmallCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 162 · function

```
void PV::Texture2DImport::Internal::RemoveSmallCurves(TArray<FPolygon2f> & InOutPerimeterCurves,float Threshold)
```

AST · строки 162–186

```
164 Объявляет — const float ThresholdSqr = Threshold * Threshold;
165 Цикл — for (int32 i = InOutPerimeterCurves.Num() - 1; i >= 0; i--)
167   Объявляет — const TArray<FVector2f>& Curve = InOutPerimeterCurves[i].GetVertices();
168   Объявляет — FVector2f Min = FVector2f(MAX_flt);
169   Объявляет — FVector2f Max = FVector2f(-MAX_flt);
171   Перебор — for (const FVector2f& Point : Curve)
173     Записывает в Min.X значение FMath::Min(Min.X, Point.X)
174     Записывает в Min.Y значение FMath::Min(Min.Y, Point.Y)
175     Записывает в Max.X значение FMath::Max(Max.X, Point.X)
176     Записывает в Max.Y значение FMath::Max(Max.Y, Point.Y)
179   Объявляет — const float Area = (Max.X - Min.X) * (Max.Y - Min.Y);
180   Объявляет — const float AreaSqr = Area * Area;
181   Если (AreaSqr < ThresholdSqr)
183     Вызывает InOutPerimeterCurves.RemoveAtSwap(i)
```

<a id="sym-311328"></a>

## PV::Texture2DImport::Internal::SmoothCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 188 · function

```
void PV::Texture2DImport::Internal::SmoothCurves(TArray<FPolygon2f> & InOutPerimeterCurves,int32 SmoothingIterations)
```

AST · строки 188–214

```
190 Цикл с условием — while (SmoothingIterations != 0)
192   Перебор — for (FPolygon2f& PerimeterCurve : InOutPerimeterCurves)
194     Объявляет — const TArray<FVector2f>& Vertices = PerimeterCurve.GetVertices();
196     Объявляет — TArray<FVector2f> SmoothedCurve;
197     Вызывает SmoothedCurve.SetNum(Vertices.Num())
199     Цикл — for (int32 i = 0; i < Vertices.Num(); i++)
201       Объявляет — const FVector2f& Pos1 = i == 0 ? Vertices.Last() : Vertices[i - 1];
202       Объявляет — const FVector2f& Pos2 = Vertices[i];
203       Объявляет — const FVector2f& Pos3 = i == Vertices.Num() - 1 ? Vertices[0] : Vertices[i + 1];
205       Объявляет — const FVector2f AvgPos = (Pos1 + Pos2 + Pos3) / 3;
206       Записывает в SmoothedCurve[i] значение AvgPos
209     Записывает в PerimeterCurve значение FPolygon2f(MoveTemp(SmoothedCurve))
212   Обновляет SmoothingIterations операцией -= с 1
```

<a id="sym-311329"></a>

## PV::Texture2DImport::Internal::SimplifyCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 216 · function

```
void PV::Texture2DImport::Internal::SimplifyCurves(TArray<FPolygon2f> & InOutPerimeterCurves,float SimplificationAmount)
```

AST · строки 216–224

```
218 Перебор — for (FPolygon2f& PerimeterCurve : InOutPerimeterCurves)
220   Объявляет — const float LineDeviationTolerance = SimplificationAmount * 0.001;
221   Объявляет — const float ClusterTolerance = LineDeviationTolerance * 0.001;
222   Вызывает PerimeterCurve.Simplify(ClusterTolerance, LineDeviationTolerance)
```

<a id="sym-311330"></a>

## PV::Texture2DImport::Internal::TriangulateCurvesAndSplitEdges

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 226 · function

```
void PV::Texture2DImport::Internal::TriangulateCurvesAndSplitEdges(const TArray<FPolygon2f> & InPerimeterCurves,UE::Geometry::FDynamicMesh3 & OutMesh,const TArray<TArray<bool>> & InTips)
```

AST · строки 226–365

```
228 Объявляет — using namespace PV::ImportHelper;
248 Вызывает PerimeterAttributeDefinition.AttachAttribute(OutMesh)
249 Вызывает PV::ImportHelper::EndPointAttributeDefinition.AttachAttribute(OutMesh)
251 Цикл — for (int32 CurveIndex = 0; CurveIndex < InPerimeterCurves.Num(); CurveIndex++)
253   Объявляет — const FPolygon2f& PerimeterCurve = InPerimeterCurves[CurveIndex];
254   Объявляет — const TArray<FVector2f>& CurveVertices = PerimeterCurve.GetVertices();
256   Объявляет — const TArray<FIndex2i> OriginalCurveEdges = Invoke([&]() { TArray<FIndex2i> Edges; Edges.Reserve(CurveVertices.Num()); for (int32 Last = CurveVertices.Num() - 1, Idx = 0; Idx < CurveVertices.Num(); Last = Idx++) { Edges.Emplace(Last, Idx); } return Edges; });
269   Объявляет — FDelaunay2 Delaunay;
270   Вызывает Delaunay.Triangulate(CurveVertices, OriginalCurveEdges)
272   Объявляет — bool bTriangulateSucess = Delaunay.GetResult() == UE::Geometry::FDelaunay2::EResult::MissingEdges || Delaunay.GetResult() == UE::Geometry::FDelaunay2::EResult::Success;
275   Если (!bTriangulateSucess)
277     Переходит к следующей итерации — continue;
280   Объявляет — const FDelaunay2::EFillMode FillMode = PerimeterCurve.IsClockwise() ? FDelaunay2::EFillMode::NegativeWinding : FDelaunay2::EFillMode::PositiveWinding;
284   Объявляет — TArray<FIndex3i> OriginalCurveTriangles;
285   Вызывает Delaunay.GetFilledTrianglesGeneralizedWinding(OriginalCurveTriangles, CurveVertices, OriginalCurveEdges, FillMode)
287   Объявляет — TArray<FVector2f> SubdividedMeshPoints;
288   Вызывает SubdividedMeshPoints.Reserve(CurveVertices.Num() + OriginalCurveTriangles.Num())
289   Вызывает SubdividedMeshPoints.Append(CurveVertices)
291   Объявляет — TArray<FIndex2i> SubdividedMeshEdges;
292   Вызывает SubdividedMeshEdges.Reserve(OriginalCurveTriangles.Num() * 4)
293   Вызывает SubdividedMeshEdges.Append(OriginalCurveEdges)
295   Объявляет — TSet<FIndex2i> CheckedEdges;
296   Вызывает CheckedEdges.Reserve(OriginalCurveTriangles.Num() * 3)
297   Вызывает CheckedEdges.Append(OriginalCurveEdges)
299   Перебор — for (const FIndex3i& Triangle : OriginalCurveTriangles)
301     Цикл — for (int32 i = 0; i < 3; i++)
303       Объявляет — FIndex2i EdgeIndex(Triangle[i], Triangle[(i + 1) % 3]);
304       Вызывает EdgeIndex.Sort()
306       Объявляет — bool bAlreadyAdded = false;
307       Вызывает CheckedEdges.Add(EdgeIndex, &bAlreadyAdded)
308       Если (!bAlreadyAdded)
310         Объявляет — const int32 PointIndex1 = EdgeIndex[0];
311         Объявляет — const int32 PointIndex2 = EdgeIndex[1];
312         Объявляет — const FVector2f& Pos1 = CurveVertices[PointIndex1];
313         Объявляет — const FVector2f& Pos2 = CurveVertices[PointIndex2];
314         Объявляет — const int32 NewPointIndex = SubdividedMeshPoints.Add((Pos1 + Pos2) / 2);
316         Объявляет — const FIndex2i NewEdge1(PointIndex1, NewPointIndex);
317         Объявляет — const FIndex2i NewEdge2(PointIndex2, NewPointIndex);
319         Вызывает SubdividedMeshEdges.Add(NewEdge1)
320         Вызывает SubdividedMeshEdges.Add(NewEdge2)
325   Вызывает Delaunay.Triangulate(SubdividedMeshPoints, SubdividedMeshEdges)
327   Записывает в bTriangulateSucess значение Delaunay.GetResult() == UE::Geometry::FDelaunay2::EResult::MissingEdges || Delaunay.GetResult() == UE::Geometry::FDelaunay2::EResult::Success
330   Если (!bTriangulateSucess)
332     Переходит к следующей итерации — continue;
335   Объявляет — UE::Geometry::FDynamicMesh3 NewDynamicMesh;
336   Вызывает PerimeterAttributeDefinition.AttachAttribute(NewDynamicMesh)
337   Вызывает PV::ImportHelper::EndPointAttributeDefinition.AttachAttribute(NewDynamicMesh)
339   Объявляет — auto& PerimeterAttribute = PerimeterAttributeDefinition.GetAttributeChecked(NewDynamicMesh);
340   Объявляет — auto* EndPointAttribute = &PV::ImportHelper::EndPointAttributeDefinition.GetAttributeChecked(NewDynamicMesh);
342   Объявляет — const TArray<FVector2f>& Vertices = SubdividedMeshPoints;
343   Объявляет — TArray<FIndex3i> Triangles;
344   Вызывает Delaunay.GetFilledTrianglesGeneralizedWinding(Triangles, Vertices, OriginalCurveEdges, FillMode)
346   Цикл — for (int32 i = 0; i < Vertices.Num(); ++i)
348     Объявляет — const FVector2f& Vertex = Vertices[i];
349     Объявляет — const UE::Geometry::FVertexInfo VertexInfo(FVector(Vertex.X, Vertex.Y, 0), FVector3f(-1, 0, 0));
350     Объявляет — const int32 VertexID = NewDynamicMesh.AppendVertex(VertexInfo);
351     Вызывает PerimeterAttribute.SetValue(VertexID, i < CurveVertices.Num())
352     Если (EndPointAttribute && i < CurveVertices.Num())
354       Вызывает EndPointAttribute->SetValue(VertexID, InTips[CurveIndex][i])
358   Перебор — for (const FIndex3i& Triangle : Triangles)
360     Вызывает NewDynamicMesh.AppendTriangle(Triangle)
363   Вызывает OutMesh.AppendWithOffsets(NewDynamicMesh)
```

<a id="sym-311331"></a>

## PV::Texture2DImport::Internal::TriangulateCurvesAndSplitEdges::__anoneb50d3270202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 257 · function

```
PV::Texture2DImport::Internal::TriangulateCurvesAndSplitEdges::__anoneb50d3270202()
```

Лямбда AST · строки 257–267

```
256 Захват лямбды — [&]
258 Объявляет — TArray<FIndex2i> Edges;
259 Вызывает Edges.Reserve(CurveVertices.Num())
261 Цикл — for (int32 Last = CurveVertices.Num() - 1, Idx = 0; Idx < CurveVertices.Num(); Last = Idx++)
263   Вызывает Edges.Emplace(Last, Idx)
266 Возвращает Edges
```

<a id="sym-311332"></a>

## PV::Texture2DImport::Internal::ComputeVertexScale2D

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 367 · function

```
void PV::Texture2DImport::Internal::ComputeVertexScale2D(const UE::Geometry::FDynamicMesh3 & DynamicMesh,const FBooleanVertexAttribute & PerimeterAttribute,FFloatVertexAttribute & VertexScaleAttribute)
```

AST · строки 367–419

```
377 Объявляет — const auto FindDistToPerimeter = [&](const FVector3d& Point, const TArray<int32>& PerimeterVertices) { // TODO: This algorithm is N^2, we can probably reduce that by using FSparseDynamicOctree3 double ClosestDistSqr = MAX_flt; for (int32 i = 0; i < PerimeterVertices.Num(); ++i) { const int32 PointIndex0 = PerimeterVertices[i]; const int32 PointIndex1 = PerimeterVertices[FMath::WrapExclusive(i + 1, 0, PerimeterVertices.Num())]; const FVector3d& VertexLocation1 = DynamicMesh.GetVertex(PointIndex0); const FVector3d& VertexLocation2 = DynamicMesh.GetVertex(PointIndex1); const FVector3d ClosestPointOnLine = FMath::ClosestPointOnSegment(Point, VertexLocation1, VertexLocation2); const double DistToLineSqr = (Point - ClosestPointOnLine).SizeSquared(); if (DistToLineSqr < ClosestDistSqr) { ClosestDistSqr = DistToLineSqr; } } return ClosestDistSqr > 0 ? FMath::Sqrt(ClosestDistSqr) : 0; };
402 Объявляет — UE::Geometry::FMeshConnectedComponents ConnectedComponents(&DynamicMesh);
403 Вызывает ConnectedComponents.FindConnectedVertices()
405 Перебор — for (const auto& Component : ConnectedComponents)
407   Объявляет — TArray<int32> PerimeterVertices = PerimeterAttribute.FindAllNonZero(Component.Indices);
408   Вызывает PerimeterVertices.Sort()
410   Перебор — for (int32 VertexID : Component.Indices)
412     Если (!PerimeterAttribute.GetValue(VertexID))
414       Объявляет — const float VertexScale = FindDistToPerimeter(DynamicMesh.GetVertex(VertexID), PerimeterVertices);
415       Вызывает VertexScaleAttribute.SetValue(VertexID, VertexScale)
```

<a id="sym-311333"></a>

## PV::Texture2DImport::Internal::ComputeVertexScale2D::__anoneb50d3270302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 378 · function

```
PV::Texture2DImport::Internal::ComputeVertexScale2D::__anoneb50d3270302(const FVector3d& Point, const TArray<int32>& PerimeterVertices)
```

Лямбда AST · строки 378–400

```
377 Захват лямбды — [&]
381 Объявляет — double ClosestDistSqr = MAX_flt;
383 Цикл — for (int32 i = 0; i < PerimeterVertices.Num(); ++i)
385   Объявляет — const int32 PointIndex0 = PerimeterVertices[i];
386   Объявляет — const int32 PointIndex1 = PerimeterVertices[FMath::WrapExclusive(i + 1, 0, PerimeterVertices.Num())];
388   Объявляет — const FVector3d& VertexLocation1 = DynamicMesh.GetVertex(PointIndex0);
389   Объявляет — const FVector3d& VertexLocation2 = DynamicMesh.GetVertex(PointIndex1);
391   Объявляет — const FVector3d ClosestPointOnLine = FMath::ClosestPointOnSegment(Point, VertexLocation1, VertexLocation2);
392   Объявляет — const double DistToLineSqr = (Point - ClosestPointOnLine).SizeSquared();
393   Если (DistToLineSqr < ClosestDistSqr)
395     Записывает в ClosestDistSqr значение DistToLineSqr
399 Возвращает ClosestDistSqr > 0 ? FMath::Sqrt(ClosestDistSqr) : 0
```

<a id="sym-311334"></a>

## PV::Texture2DImport::Internal::MapPlantSettingsToMeshComponents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 427 · function

```
void PV::Texture2DImport::Internal::MapPlantSettingsToMeshComponents(const UE::Geometry::FDynamicMesh3 & DynamicMesh,const TArray<FPVImportTexture2DPlantSettings> & InputPlantSettings,TArray<FPlantMesh> & OutPlantMapping)
```

AST · строки 427–539

```
433 Объявляет — using namespace PV::DynamicMeshHelper;
434 Объявляет — using namespace PV::ImportHelper;
442 Объявляет — FMeshConnectedComponents Components(&DynamicMesh);
443 Вызывает Components.FindConnectedTriangles()
445 Объявляет — TArray<FDynamicMeshAABBTree3> AABBTrees;
446 Вызывает AABBTrees.Reserve(Components.Components.Num())
448 Перебор — for (const auto& Component : Components)
450   Объявляет — FDynamicMeshAABBTree3 DynamicMeshAABBTree(&DynamicMesh, false);
451   Вызывает DynamicMeshAABBTree.Build(Component.Indices)
453   Вызывает AABBTrees.Add(MoveTemp(DynamicMeshAABBTree))
456 Операция — struct FClosestTriangle { int32 ComponentIndex = INDEX_NONE; double DistSqr = TNumericLimits<double>::Max(); int32 ClosestTriangle = INDEX_NONE; }
462 Объявляет — TArray<FClosestTriangle> PlantSettingsClosestTriangle;
463 Вызывает PlantSettingsClosestTriangle.SetNum(InputPlantSettings.Num())
465 Цикл — for (int32 PlantIndex = 0; PlantIndex < InputPlantSettings.Num(); ++PlantIndex)
467   Объявляет — const FPVImportTexture2DPlantSettings& PlantSettings = InputPlantSettings[PlantIndex];
468   Объявляет — FClosestTriangle& ClosestTriangle = PlantSettingsClosestTriangle[PlantIndex];
470   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
472     Объявляет — const FDynamicMeshAABBTree3& AABBTree = AABBTrees[ComponentIndex];
474     Объявляет — double DistSqr = 0;
475     Объявляет — const FVector3d RootPoint = FVector(PlantSettings.RootPosition.X, PlantSettings.RootPosition.Y, 0);
476     Объявляет — const int32 NearTriID = AABBTree.FindNearestTriangle(RootPoint, DistSqr);
477     Если (NearTriID != INDEX_NONE)
479       Объявляет — UE::Geometry::FDistPoint3Triangle3d Query = FDynamicMeshQueries3::TriangleDistance(DynamicMesh, NearTriID, RootPoint);
480       Записывает в DistSqr значение Query.GetSquared()
481       Если (DistSqr < ClosestTriangle.DistSqr)
483         Записывает в ClosestTriangle.ComponentIndex значение ComponentIndex
484         Записывает в ClosestTriangle.DistSqr значение DistSqr
485         Записывает в ClosestTriangle.ClosestTriangle значение NearTriID
491 Операция — struct FPlantIndexDistPair { int32 PlantIndex = INDEX_NONE; double DistSqr = TNumericLimits<double>::Max(); }
496 Объявляет — TArray<FPlantIndexDistPair> ComponentToPlantDist;
497 Вызывает ComponentToPlantDist.SetNum(Components.Num())
499 Цикл — for (int32 PlantIndex = 0; PlantIndex < InputPlantSettings.Num(); ++PlantIndex)
501   Объявляет — const int32 ComponentIndex = PlantSettingsClosestTriangle[PlantIndex].ComponentIndex;
502   Если (ComponentIndex == INDEX_NONE)
504     Переходит к следующей итерации — continue;
507   Если (PlantSettingsClosestTriangle[PlantIndex].DistSqr < ComponentToPlantDist[ComponentIndex].DistSqr)
509     Записывает в ComponentToPlantDist[ComponentIndex].PlantIndex значение PlantIndex
510     Записывает в ComponentToPlantDist[ComponentIndex].DistSqr значение PlantSettingsClosestTriangle[PlantIndex].DistSqr
514 Вызывает OutPlantMapping.SetNum(InputPlantSettings.Num())
515 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
517   Если (ComponentToPlantDist[ComponentIndex].PlantIndex == INDEX_NONE)
520     Переходит к следующей итерации — continue;
523   Объявляет — const int32 PlantIndex = ComponentToPlantDist[ComponentIndex].PlantIndex;
524   Объявляет — const FPVImportTexture2DPlantSettings& PlantSettings = InputPlantSettings[PlantIndex];
526   Объявляет — const FVector3d& RootPosition = FVector(PlantSettings.RootPosition.X, PlantSettings.RootPosition.Y, 0);
527   Объявляет — const int32 TriangleID = PlantSettingsClosestTriangle[PlantIndex].ClosestTriangle;
528   Объявляет — const FIndex3i& Triangle = DynamicMesh.GetTriangle(TriangleID);
529   Объявляет — const int32 ClosestTriangleVertex = FMath::Min3Index( (RootPosition - DynamicMesh.GetVertex(Triangle[0])).SizeSquared(), (RootPosition - DynamicMesh.GetVertex(Triangle[1])).SizeSquared(), (RootPosition - DynamicMesh.GetVertex(Triangle[2])).SizeSquared() );
535   Объявляет — const int32 RootVertexID = Triangle[ClosestTriangleVertex];
537   Записывает в OutPlantMapping[PlantIndex] значение { MoveTemp(Components[ComponentIndex]), RootVertexID }
```

<a id="sym-311335"></a>

## PV::Texture2DImport::Internal::MapPlantIndicesToBranchHierarchies

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 541 · function

```
void PV::Texture2DImport::Internal::MapPlantIndicesToBranchHierarchies(const TArray<FPlantMesh> & PlantMapping,const TArray<PV::ImportHelper::FMeshBranchHierarchy> & DynamicMeshBranchHierarchies,TArray<int32> & OutBranchHierarchiesToPlantIndices)
```

AST · строки 541–572

```
547 Объявляет — TMap<int32, int32> RootVertexPlantIndexMap;
548 Вызывает RootVertexPlantIndexMap.Reserve(PlantMapping.Num())
549 Цикл — for (int32 PlantIndex = 0; PlantIndex < PlantMapping.Num(); ++PlantIndex)
551   Объявляет — const FPlantMesh& PlantMesh = PlantMapping[PlantIndex];
552   Вызывает RootVertexPlantIndexMap.Emplace(PlantMesh.RootVertexIndex, PlantIndex)
555 Вызывает OutBranchHierarchiesToPlantIndices.SetNum(DynamicMeshBranchHierarchies.Num())
556 Перебор — for (int32& PlantIndex : OutBranchHierarchiesToPlantIndices)
558   Записывает в PlantIndex значение INDEX_NONE
561 Цикл — for (int32 i = 0; i < DynamicMeshBranchHierarchies.Num(); ++i)
563   Вызывает check(DynamicMeshBranchHierarchies[i].Branches.Num() > 0)
564   Вызывает check(DynamicMeshBranchHierarchies[i].Branches[0].BranchPoints.Num() > 0)
566   Объявляет — const int32 RootVertexID = DynamicMeshBranchHierarchies[i].Branches[0].BranchPoints[0];
567   Если (int32* PlantIndex = RootVertexPlantIndexMap.Find(RootVertexID))
569     Записывает в OutBranchHierarchiesToPlantIndices[i] значение *PlantIndex
```

<a id="sym-311336"></a>

## PV::Texture2DImport::Internal::ApplyPlantMappingToDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 574 · function

```
void PV::Texture2DImport::Internal::ApplyPlantMappingToDynamicMesh(UE::Geometry::FDynamicMesh3 & DynamicMesh,const TArray<FPVImportTexture2DPlantSettings> & InputPlantSettings,const TArray<FPlantMesh> & InPlantMapping,FBooleanVertexAttribute & RootPointAttribute,FBooleanVertexAttribute & EndPointAttribute,FFloatVertexAttribute & VertexScaleAttribute)
```

AST · строки 574–614

```
583 Вызывает check(InputPlantSettings.Num() == InPlantMapping.Num())
585 Цикл — for (int32 PlantIndex = 0; PlantIndex < InputPlantSettings.Num(); ++PlantIndex)
587   Объявляет — const FPlantMesh& PlantMesh = InPlantMapping[PlantIndex];
588   Если (PlantMesh.RootVertexIndex == INDEX_NONE)
590     Переходит к следующей итерации — continue;
593   Объявляет — const int32 RootVertexID = PlantMesh.RootVertexIndex;
594   Объявляет — const FPVImportTexture2DPlantSettings& PlantSettings = InputPlantSettings[PlantIndex];
596   Вызывает RootPointAttribute.SetValue(RootVertexID, true)
597   Вызывает EndPointAttribute.SetValue(RootVertexID, false)
599   Объявляет — const FVector VertexTranslation = DynamicMesh.GetVertex(RootVertexID);
600   Объявляет — const FQuat VertexRotation = FQuat(FVector::UpVector, FMath::DegreesToRadians(PlantSettings.Rotation));
602   Перебор — for (int32 VertexIndex : PV::DynamicMeshHelper::GetUniqueVertexIndices(DynamicMesh, PlantMesh.MeshComponent.Indices))
604     Объявляет — FVector Vertex = DynamicMesh.GetVertex(VertexIndex);
605     Обновляет Vertex операцией -= с VertexTranslation
606     Записывает в Vertex значение VertexRotation.RotateVector(Vertex)
607     Обновляет Vertex операцией *= с PlantSettings.Scale
608     Записывает в Vertex значение FVector(0, Vertex.X, 1.0 - Vertex.Y)
609     Вызывает DynamicMesh.SetVertex(VertexIndex, Vertex)
611     Вызывает VertexScaleAttribute.SetValue(VertexIndex, VertexScaleAttribute.GetValue(VertexIndex) * PlantSettings.Scale)
```

<a id="sym-311337"></a>

## PV::Texture2DImport::TracePerimeterCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 617 · function

```
PV::Texture2DImport::ETracePerimeterCurvesResult PV::Texture2DImport::TracePerimeterCurves(TObjectPtr<UTexture2D> Texture2DAsset,int32 SampleResolution,bool bInvertImage,float WhiteLevel,EPCGTextureColorChannel ColorChannel,float MinBoundsArea,int32 SmoothingIterations,float SimplificationAmount,TArray<UE::Geometry::FPolygon2f> & OutPerimeterCurves)
```

Границы Ctags · строки 617–659

```
629 Объявляет — using namespace Internal;
631 Если (!Texture2DAsset)
633   Возвращает ETracePerimeterCurvesResult::InvalidSourceTexture
636 Объявляет — FVector2i SampleSize = FVector2i(SampleResolution, SampleResolution);
637 Если (SampleSize.X <= 1 || SampleSize.Y <= 1)
639   Возвращает ETracePerimeterCurvesResult::InvalidSampleSize
642 Объявляет — TArray<bool> BlackAndWhiteImageData;
643 Если (!SampleImage(*Texture2DAsset, SampleSize, BlackAndWhiteImageData, bInvertImage, WhiteLevel, ColorChannel))
645   Возвращает ETracePerimeterCurvesResult::InvalidSourceTexture
648 Если (SampleSize.X <= 1 || SampleSize.Y <= 1)
650   Возвращает ETracePerimeterCurvesResult::InvalidTextureSize
653 Вызывает TraceImage(BlackAndWhiteImageData, SampleSize, OutPerimeterCurves)
654 Вызывает RemoveSmallCurves(OutPerimeterCurves, MinBoundsArea)
655 Вызывает SmoothCurves(OutPerimeterCurves, SmoothingIterations)
656 Вызывает SimplifyCurves(OutPerimeterCurves, SimplificationAmount)
658 Возвращает ETracePerimeterCurvesResult::Success
```

<a id="sym-311338"></a>

## PV::Texture2DImport::FindTips

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 661 · function

```
PV::Texture2DImport::EFindTipsResult PV::Texture2DImport::FindTips(const TArray<UE::Geometry::FPolygon2f> & PerimeterCurves,float TipAngleThresholdInDegrees,float MaxTipAngleSearchDist,TArray<TArray<bool>> & OutTips)
```

Границы Ctags · строки 661–814

```
668 Объявляет — using namespace Internal;
681 Вызывает OutTips.SetNum(PerimeterCurves.Num())
683 Объявляет — bool bAnyTipsFound = false;
684 Объявляет — const float MaxTipAngleSearchDistSqr = MaxTipAngleSearchDist * MaxTipAngleSearchDist;
686 Цикл — for (int32 CurveIndex = 0; CurveIndex < PerimeterCurves.Num(); ++CurveIndex)
688   Объявляет — const FPolygon2f PolyCurve = PerimeterCurves[CurveIndex];
689   Объявляет — const TArray<FVector2f>& Vertices = PolyCurve.GetVertices();
690   Объявляет — const int32 NumVerts = Vertices.Num();
692   Объявляет — TArray<bool>& TipFlags = OutTips[CurveIndex];
693   Вызывает TipFlags.SetNumZeroed(NumVerts)
695   Если (NumVerts < 3)
697     Переходит к следующей итерации — continue;
700   Объявляет — const bool bIsClockwise = PolyCurve.IsClockwise();
703   Объявляет — const auto ComputeSignedAngleDeg = [&](int32 Center, int32 Left, int32 Right) -> float { Left = FMath::WrapExclusive(Left, 0, NumVerts); Right = FMath::WrapExclusive(Right, 0, NumVerts); const FVector2f N1 = (Vertices[Center] - Vertices[Left]).GetSafeNormal(); const FVector2f N2 = (Vertices[Center] - Vertices[Right]).GetSafeNormal(); const float Cross = FVector2f::CrossProduct(N1, N2); const float Sign = FMath::Sign(bIsClockwise ? Cross : -Cross); const float ClampedDot = FMath::Clamp(FVector2f::DotProduct(N1, N2), -1.f, 1.f); return Sign * (180.f - FMath::RadiansToDegrees(FMath::Acos(ClampedDot))); };
718   Объявляет — TArray<float> PerimeterAngles;
719   Вызывает PerimeterAngles.SetNumZeroed(NumVerts)
721   Объявляет — TArray<int32> ExcludedIndices;
723   Цикл — for (int32 i = 0; i < NumVerts; ++i)
725     Объявляет — const float Angle = ComputeSignedAngleDeg(i, i - 1, i + 1);
727     Если (Angle >= TipAngleThresholdInDegrees)
729       Записывает в TipFlags[i] значение true
730       Записывает в PerimeterAngles[i] значение Angle
731       Записывает в bAnyTipsFound значение true
733     Иначе
735       Вызывает ExcludedIndices.Add(i)
739   Перебор — for (int32 i : ExcludedIndices)
741     Объявляет — float LeftDistSqr = 0.f;
742     Объявляет — float RightDistSqr = 0.f;
744     Объявляет — int32 LeftIdx = i;
745     Объявляет — int32 RightIdx = i;
747     Цикл с условием — while (LeftDistSqr < MaxTipAngleSearchDistSqr || RightDistSqr < MaxTipAngleSearchDistSqr)
749       Если (LeftDistSqr < MaxTipAngleSearchDistSqr)
751         Записывает в LeftIdx значение FMath::WrapExclusive(LeftIdx - 1, 0, NumVerts)
752         Если (LeftIdx == i)
754           Выходит из ближайшего цикла или switch — break;
757         Если (TipFlags[LeftIdx])
759           Записывает в LeftDistSqr значение MaxTipAngleSearchDistSqr
761         Иначе
763           Записывает в LeftDistSqr значение (Vertices[i] - Vertices[LeftIdx]).SizeSquared()
767       Если (RightDistSqr < MaxTipAngleSearchDistSqr)
769         Записывает в RightIdx значение FMath::WrapExclusive(RightIdx + 1, 0, NumVerts)
770         Если (RightIdx == i)
772           Выходит из ближайшего цикла или switch — break;
775         Если (TipFlags[RightIdx])
777           Записывает в RightDistSqr значение MaxTipAngleSearchDistSqr
779         Иначе
781           Записывает в RightDistSqr значение (Vertices[i] - Vertices[RightIdx]).SizeSquared()
785       Объявляет — const float Angle = ComputeSignedAngleDeg(i, LeftIdx, RightIdx);
786       Если (Angle >= TipAngleThresholdInDegrees)
788         Записывает в TipFlags[i] значение true
789         Записывает в PerimeterAngles[i] значение Angle
790         Записывает в bAnyTipsFound значение true
791         Выходит из ближайшего цикла или switch — break;
797   Цикл — for (int32 i = 0; i < NumVerts; ++i)
799     Если (!TipFlags[i])
801       Переходит к следующей итерации — continue;
804     Объявляет — const int32 Next = FMath::WrapExclusive(i + 1, 0, NumVerts);
805     Если (TipFlags[Next])
807       Объявляет — const int32 ToRemove = PerimeterAngles[Next] >= PerimeterAngles[i] ? i : Next;
808       Записывает в TipFlags[ToRemove] значение false
813 Возвращает bAnyTipsFound ? EFindTipsResult::Success : EFindTipsResult::NoTipsFound
```

<a id="sym-311339"></a>

## PV::Texture2DImport::FindTips::__anoneb50d3270402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 704 · function

```
float PV::Texture2DImport::FindTips::__anoneb50d3270402(int32 Center, int32 Left, int32 Right)
```

Лямбда AST · строки 704–716

```
703 Захват лямбды — [&]
705 Записывает в Left значение FMath::WrapExclusive(Left, 0, NumVerts)
706 Записывает в Right значение FMath::WrapExclusive(Right, 0, NumVerts)
708 Объявляет — const FVector2f N1 = (Vertices[Center] - Vertices[Left]).GetSafeNormal();
709 Объявляет — const FVector2f N2 = (Vertices[Center] - Vertices[Right]).GetSafeNormal();
711 Объявляет — const float Cross = FVector2f::CrossProduct(N1, N2);
712 Объявляет — const float Sign = FMath::Sign(bIsClockwise ? Cross : -Cross);
714 Объявляет — const float ClampedDot = FMath::Clamp(FVector2f::DotProduct(N1, N2), -1.f, 1.f);
715 Возвращает Sign * (180.f - FMath::RadiansToDegrees(FMath::Acos(ClampedDot)))
```

<a id="sym-311340"></a>

## PV::Texture2DImport::ImportGrowthDataFromPerimeterCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 816 · function

```
PV::Texture2DImport::EImportResult PV::Texture2DImport::ImportGrowthDataFromPerimeterCurves(const TArray<UE::Geometry::FPolygon2f> & PerimeterCurves,const TArray<TArray<bool>> & Tips,const TArray<FPVImportTexture2DPlantSettings> & PlantSettings,EPVImportTexture2DDebugState DebugState,FPVImportTexture2DOutput & Output)
```

Границы Ctags · строки 816–940

```
824 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImportGrowthDataFromPerimeterCurves)
826 Объявляет — using namespace PV::ImportHelper;
827 Объявляет — using namespace Internal;
829 Если (PerimeterCurves.Num() == 0)
831   Возвращает EImportResult::InvalidPerimeterCurves
834 Цикл — for (int32 i = 0; i < PerimeterCurves.Num(); ++i)
836   Если (!Tips.IsValidIndex(i) || Tips[i].Num() != PerimeterCurves[i].VertexCount())
838     Возвращает EImportResult::InvalidTipsAttribute
842 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
843 Вызывает TriangulateCurvesAndSplitEdges(PerimeterCurves, DynamicMesh, Tips)
845 Если (DebugState == EPVImportTexture2DDebugState::TriangulateCurves)
847   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
849   Объявляет — const FMatrix44f UVToWorldMatrix = PVTexture2DImporterVisualization::GetUVToWorldMatrix();
850   Объявляет — const FTransform3f DynamicMeshTransform = FTransform3f(UVToWorldMatrix);
851   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection, FTransform(DynamicMeshTransform))
852   Вызывает PerimeterAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
855 Вызывает ComputeVertexScale2D( DynamicMesh, PerimeterAttributeDefinition.GetOrAttachAttribute(DynamicMesh), VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh) )
861 Если (DebugState == EPVImportTexture2DDebugState::ComputeVertexScale)
863   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
864   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
865   Вызывает VertexScaleAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
868 Объявляет — TArray<FPlantMesh> PlantMapping;
869 Вызывает MapPlantSettingsToMeshComponents( DynamicMesh, PlantSettings, PlantMapping )
875 Вызывает ApplyPlantMappingToDynamicMesh( DynamicMesh, PlantSettings, PlantMapping, RootPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh) )
884 Объявляет — auto& PerimeterAttribute = PerimeterAttributeDefinition.GetOrAttachAttribute(DynamicMesh);
886 Объявляет — TArray<FMeshBranchHierarchy> DynamicMeshBranchHierarchies;
887 Вызывает ComputeDynamicMeshBranchHierarchies( DynamicMesh, RootPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh), LengthFromRootAttributeDefinition.GetOrAttachAttribute(DynamicMesh), NextBranchPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), [&](int32 VertexID) { return !PerimeterAttribute.GetValue(VertexID); }, DynamicMeshBranchHierarchies )
898 Объявляет — TArray<FPVBranchHierarchyDescription> BranchHierarchyDescriptions;
899 Вызывает ConvertDynamicMeshBranchHierarchiesToBranchDescription( DynamicMesh, VertexScaleAttributeDefinition.GetOrAttachAttribute(DynamicMesh), EndPointAttributeDefinition.GetOrAttachAttribute(DynamicMesh), DynamicMeshBranchHierarchies, BranchHierarchyDescriptions )
907 Вызывает check(DynamicMeshBranchHierarchies.Num() == BranchHierarchyDescriptions.Num())
909 Если (DebugState == EPVImportTexture2DDebugState::ComputeBranchHierarchies)
911   Объявляет — FManagedArrayCollection& DebugCollection = Output.DebugCollection.Emplace();
912   Вызывает AddDynamicMeshToCollection(DynamicMesh, DebugCollection)
913   Вызывает AddBranchHierarchiesToCollection(BranchHierarchyDescriptions, DebugCollection)
914   Вызывает RootPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
915   Вызывает EndPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
916   Вызывает VertexScaleAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
917   Вызывает LengthFromRootAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
918   Вызывает NextBranchPointAttributeDefinition.CopyAttributeToCollection(DynamicMesh, DebugCollection)
921 Объявляет — TArray<int32> BranchHierarchiesToPlantIndices;
922 Вызывает MapPlantIndicesToBranchHierarchies(PlantMapping, DynamicMeshBranchHierarchies, BranchHierarchiesToPlantIndices)
924 Вызывает Output.PlantCollections.SetNum(PlantSettings.Num())
925 Цикл — for (int32 i = 0; i < BranchHierarchyDescriptions.Num(); ++i)
927   Объявляет — const int32 PlantIndex = BranchHierarchiesToPlantIndices[i];
928   Если (PlantIndex == INDEX_NONE)
930     Переходит к следующей итерации — continue;
933   Если (!PV::ImportHelper::GenerateGrowthDataFromBranchHierarchy(Output.PlantCollections[PlantIndex], BranchHierarchyDescriptions[i]))
935     Возвращает EImportResult::FailedToGenerateGrowthData
939 Возвращает EImportResult::Success
```

<a id="sym-311341"></a>

## PV::Texture2DImport::ImportGrowthDataFromPerimeterCurves::__anoneb50d3270502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.cpp, строка 894 · function

```
PV::Texture2DImport::ImportGrowthDataFromPerimeterCurves::__anoneb50d3270502(int32 VertexID)
```

Лямбда AST · строки 894–894

```
894 Захват лямбды — [&]
894 Возвращает !PerimeterAttribute.GetValue(VertexID)
```

<a id="sym-311342"></a>

## PV::Texture2DImport::TracePerimeterCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.h, строка 21 · prototype

```
ETracePerimeterCurvesResult PV::Texture2DImport::TracePerimeterCurves(TObjectPtr<UTexture2D> Texture2DAsset,int32 SampleResolution,bool bInvertImage,float WhiteLevel,EPCGTextureColorChannel ColorChannel,float MinBoundsArea,int32 SmoothingIterations,float SimplificationAmount,TArray<UE::Geometry::FPolygon2f> & OutPerimeterCurves)
```

[Разбор связанной реализации](symbols-0312.md#sym-311337)

<a id="sym-311343"></a>

## PV::Texture2DImport::FindTips

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.h, строка 39 · prototype

```
EFindTipsResult PV::Texture2DImport::FindTips(const TArray<UE::Geometry::FPolygon2f> & PerimeterCurves,float TipAngleThresholdInDegrees,float MaxTipAngleSearchDist,TArray<TArray<bool>> & OutTips)
```

[Разбор связанной реализации](symbols-0312.md#sym-311338)

<a id="sym-311344"></a>

## PV::Texture2DImport::ImportGrowthDataFromPerimeterCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVImporter_Texture2D.h, строка 54 · prototype

```
EImportResult PV::Texture2DImport::ImportGrowthDataFromPerimeterCurves(const TArray<UE::Geometry::FPolygon2f> & PerimeterCurves,const TArray<TArray<bool>> & Tips,const TArray<FPVImportTexture2DPlantSettings> & PlantSettings,EPVImportTexture2DDebugState DebugState,FPVImportTexture2DOutput & Output)
```

[Разбор связанной реализации](symbols-0312.md#sym-311340)

<a id="sym-311345"></a>

## FPVLightDetection::GetApicalRayArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 19 · function

```
TArray<FVector3f> FPVLightDetection::GetApicalRayArray()
```

AST · строки 19–39

```
21 Объявляет — static TArray<FVector3f> ApicalRays = { {-2.84143e-8f, -1.40031e-9f, 1.0f}, {0.234507f, 0.114193f, 0.982423f}, {-0.305524f, 0.0235983f, 0.981009f}, {0.00739088f, 0.424973f, 0.9323f}, {-0.317116f, -0.389863f, 0.902587f}, {0.149854f, -0.528508f, 0.90468f}, {0.606845f, -0.207917f, 0.826982f}, {-0.404097f, 0.623729f, 0.755625f}, {0.492474f, 0.354341f, 0.808317f}, {-0.639645f, 0.0519751f, 0.78914f}, {-0.247094f, -0.752495f, 0.684462f}, {0.652055f, 0.594714f, 0.566125f}, {0.351819f, 0.797601f, 0.573025f}, {0.00147185f, 0.785973f, 0.65508f}, {-0.74921f, 0.497099f, 0.557625f}, {-0.751355f, -0.365035f, 0.603212f}, {0.418768f, -0.713289f, 0.617841f}, {0.872889f, 0.252431f, 0.502171f}, {-0.966985f, 0.0907287f, 0.355526f}, {0.785918f, -0.456201f, 0.45183f}, {0.929777f, -0.0727426f, 0.430619f}, {-0.0424619f, 1.04075f, 0.173671f}, {-0.476119f, 0.894721f, 0.255286f}, {-0.879871f, -0.41078f, 0.308392f}, {-0.588844f, -0.814759f, 0.268149f}, {-0.287579f, -0.953623f, 0.272879f}, {0.122043f, -0.998882f, 0.265045f}, {0.605764f, -0.800053f, 0.239487f}, {0.746444f, 0.739372f, 0.107898f}, {0.959235f, -0.418556f, 0.048922f}, {1.00368f, 0.129782f, 0.0646386f}, {0.499379f, 0.930634f, -0.123444f}, {-0.861201f, 0.57548f, 0.0203667f}, {-1.02923f, -0.156867f, -0.00512988f}, {-0.821102f, -0.645414f, -0.0101089f}, {-1.00156f, 0.242109f, -0.203205f}, {0.898769f, 0.422095f, -0.253771f}, {0.125841f, 0.985105f, -0.286825f}, {-0.486041f, 0.889624f, -0.130751f}, {-0.397868f, -0.926287f, -0.270558f}, {-0.0784483f, -0.996366f, -0.318154f}, {0.306366f, -0.951752f, -0.254201f}, {0.67136f, -0.753999f, -0.231252f}, {1.00567f, 0.0428265f, -0.250912f}, {-0.932872f, -0.156542f, -0.435971f}, {-0.38234f, 0.865618f, -0.443661f}, {0.600538f, 0.66739f, -0.545646f}, {-0.720414f, 0.550412f, -0.481888f}, {-0.728051f, -0.599793f, -0.384338f}, {0.806914f, -0.378309f, -0.554144f}, {0.767476f, 0.163515f, -0.659601f}, {0.0763147f, 0.694541f, -0.801055f}, {-0.612633f, 0.339384f, -0.774136f}, {-0.589258f, -0.46293f, -0.71389f}, {-0.315536f, -0.675672f, -0.733484f}, {0.29348f, -0.697025f, -0.714709f}, {0.483263f, 0.290497f, -0.903892f}, {-0.228362f, 0.626725f, -0.766045f}, {-0.582414f, -0.0466f, -0.885318f}, {0.204627f, -0.49566f, -0.873935f}, {0.337001f, -0.219798f, -0.948781f}, {-0.19544f, -0.260404f, -0.979539f}, {-0.10889f, 0.227743f, -0.987461f}, {1.52086e-7f, 1.37666e-8f, -1.0f} };
38 Возвращает ApicalRays
```

<a id="sym-311346"></a>

## FPVLightDetection::BuildPVCollisionDataSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 41 · function

```
TArray<FPVCollisionData> FPVLightDetection::BuildPVCollisionDataSkeleton(const UPVGrowerData * Skeleton)
```

AST · строки 41–66

```
43 Объявляет — TArray<FPVCollisionData> CollisionData;
45 Перебор — for (auto Primitive : Skeleton->Primitives)
47   Цикл — for (int i = 0 ; i < Primitive->BranchBuds.Num() -1; i++)
49     Объявляет — auto Point = Skeleton->GetPoint(Primitive->BranchBuds[i]);
50     Объявляет — auto Point2 = Skeleton->GetPoint(Primitive->BranchBuds[i + 1]);
52     Объявляет — FPVCollisionData Data;
53     Записывает в Data.Type значение 1
54     Записывает в Data.ApicalRay значение 1
55     Записывает в Data.PointNumber значение Point->Bud.BudNumber
56     Записывает в Data.BranchNumber значение Primitive->BranchNumber
57     Записывает в Data.Position значение FVector3f(Point->Position) * 100
58     Объявляет — FVector3f Position2 = FVector3f(Point2->Position) * 100;
59     Записывает в Data.Direction значение (Position2 - Data.Position).GetSafeNormal()
60     Записывает в Data.Extents значение FVector3f(Point->Bud.LateralMeristem.LateralMeristem * 100, (Position2 - Data.Position).Length(), 0)
61     Вызывает CollisionData.Add(Data)
65 Возвращает CollisionData
```

<a id="sym-311347"></a>

## FPVLightDetection::BuildPVRayOriginData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 68 · function

```
TArray<FPVRaycastOrigin> FPVLightDetection::BuildPVRayOriginData(const UPVGrowerData * Skeleton)
```

AST · строки 68–87

```
70 Объявляет — TArray<FPVRaycastOrigin> RayOriginData;
72 Перебор — for (auto Primitive : Skeleton->Primitives)
74   Цикл — for (int i = 0 ; i < Primitive->BranchBuds.Num(); i++)
76     Объявляет — auto Point = Skeleton->GetPoint(Primitive->BranchBuds[i]);
78     Объявляет — FPVRaycastOrigin RaycastOrigin;
79     Записывает в RaycastOrigin.PointNumber значение Point->Bud.BudNumber
80     Записывает в RaycastOrigin.BranchNumber значение Primitive->BranchNumber
81     Записывает в RaycastOrigin.Position значение FVector3f(Point->Position) * 100
82     Вызывает RayOriginData.Add(RaycastOrigin)
86 Возвращает RayOriginData
```

<a id="sym-311348"></a>

## FPVLightDetection::BuildLeafMeshGeometry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 89 · function

```
void FPVLightDetection::BuildLeafMeshGeometry(const UStaticMesh * Mesh,FPVLeafMeshGeometry & OutGeometry)
```

AST · строки 89–133

```
91 Вызывает OutGeometry.Reset()
92 Если (!Mesh)
92   Завершает вызов без значения
93 Если (!Mesh->GetRenderData() || !Mesh->GetRenderData()->LODResources.IsValidIndex(0))
93   Завершает вызов без значения
95 Объявляет — const FStaticMeshLODResources& Lod = Mesh->GetRenderData()->LODResources[0];
101 Если (Lod.IndexBuffer.GetIndexDataSize() == 0)
103   Вызывает UE_LOG(LogProceduralVegetation, Verbose, TEXT("BuildLeafMeshGeometry: CPU geometry unavailable for '%s' (Nanite/cooked, bAllowCPUAccess off) - skipping."), *Mesh->GetName())
106   Завершает вызов без значения
109 Объявляет — const int32 NumVerts = Lod.GetNumVertices();
110 Объявляет — const int32 NumIndices = Lod.IndexBuffer.GetNumIndices();
112 Вызывает OutGeometry.Vertices.Reserve(NumVerts)
113 Вызывает OutGeometry.Indices.Reserve(NumIndices)
115 Объявляет — FVector3f ObjMin( TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max());
116 Объявляет — FVector3f ObjMax(-TNumericLimits<float>::Max(), -TNumericLimits<float>::Max(), -TNumericLimits<float>::Max());
118 Цикл — for (int32 i = 0; i < NumVerts; ++i)
120   Объявляет — const FVector3f V = Lod.VertexBuffers.PositionVertexBuffer.VertexPosition(i);
121   Вызывает OutGeometry.Vertices.Add(V)
122   Записывает в ObjMin.X значение FMath::Min(ObjMin.X, V.X)
122   Записывает в ObjMin.Y значение FMath::Min(ObjMin.Y, V.Y)
122   Записывает в ObjMin.Z значение FMath::Min(ObjMin.Z, V.Z)
123   Записывает в ObjMax.X значение FMath::Max(ObjMax.X, V.X)
123   Записывает в ObjMax.Y значение FMath::Max(ObjMax.Y, V.Y)
123   Записывает в ObjMax.Z значение FMath::Max(ObjMax.Z, V.Z)
126 Цикл — for (int32 i = 0; i < NumIndices; ++i)
128   Вызывает OutGeometry.Indices.Add(Lod.IndexBuffer.GetIndex(i))
131 Записывает в OutGeometry.ObjMin значение ObjMin
132 Записывает в OutGeometry.ObjMax значение ObjMax
```

<a id="sym-311349"></a>

## FPVLightDetection::BuildPVLeafInstanceData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 135 · function

```
void FPVLightDetection::BuildPVLeafInstanceData(const FPVLeafMeshGeometry & LeafGeometry,const TArray<FPVLeafTransform> & LeafTransforms,FPVColliderMeshData & OutMeshColliderData)
```

AST · строки 135–181

```
137 Если (!LeafGeometry.IsValid() || LeafTransforms.Num() == 0)
138   Завершает вызов без значения
140 Объявляет — FPVMeshGeometryRange LeafGeomRange;
141 Записывает в LeafGeomRange.StartVertex значение OutMeshColliderData.Vertices.Num()
142 Записывает в LeafGeomRange.StartIndex значение OutMeshColliderData.Indices.Num()
143 Вызывает OutMeshColliderData.Vertices.Append(LeafGeometry.Vertices)
144 Вызывает OutMeshColliderData.Indices.Append(LeafGeometry.Indices)
145 Записывает в LeafGeomRange.EndVertex значение OutMeshColliderData.Vertices.Num()
146 Записывает в LeafGeomRange.EndIndex значение OutMeshColliderData.Indices.Num()
147 Объявляет — const int32 LeafGeomIndex = OutMeshColliderData.Geometries.Add(LeafGeomRange);
149 Объявляет — const FVector3f ObjMin = LeafGeometry.ObjMin;
150 Объявляет — const FVector3f ObjMax = LeafGeometry.ObjMax;
152 Объявляет — const FVector3f ObjCorners[8] = { {ObjMin.X, ObjMin.Y, ObjMin.Z}, {ObjMax.X, ObjMin.Y, ObjMin.Z}, {ObjMin.X, ObjMax.Y, ObjMin.Z}, {ObjMax.X, ObjMax.Y, ObjMin.Z}, {ObjMin.X, ObjMin.Y, ObjMax.Z}, {ObjMax.X, ObjMin.Y, ObjMax.Z}, {ObjMin.X, ObjMax.Y, ObjMax.Z}, {ObjMax.X, ObjMax.Y, ObjMax.Z}, };
159 Перебор — for (const FPVLeafTransform& Leaf : LeafTransforms)
161   Объявляет — const FMatrix44f M(Leaf.Transform.ToMatrixWithScale());
163   Объявляет — FVector3f WMin( TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max());
164   Объявляет — FVector3f WMax(-TNumericLimits<float>::Max(), -TNumericLimits<float>::Max(), -TNumericLimits<float>::Max());
165   Перебор — for (const FVector3f& C : ObjCorners)
167     Объявляет — const FVector3f W = M.TransformPosition(C);
168     Записывает в WMin.X значение FMath::Min(WMin.X, W.X)
168     Записывает в WMin.Y значение FMath::Min(WMin.Y, W.Y)
168     Записывает в WMin.Z значение FMath::Min(WMin.Z, W.Z)
169     Записывает в WMax.X значение FMath::Max(WMax.X, W.X)
169     Записывает в WMax.Y значение FMath::Max(WMax.Y, W.Y)
169     Записывает в WMax.Z значение FMath::Max(WMax.Z, W.Z)
172   Объявляет — FPVLeafMeshInstanceData Instance;
173   Записывает в Instance.Transform значение M
174   Записывает в Instance.AABBMin значение FVector4f(WMin.X, WMin.Y, WMin.Z, 0.f)
175   Записывает в Instance.AABBMax значение FVector4f(WMax.X, WMax.Y, WMax.Z, 0.f)
176   Записывает в Instance.GeometryIndex значение LeafGeomIndex
177   Записывает в Instance.BranchNumber значение Leaf.BranchNumber
178   Записывает в Instance._Pad[0] значение Instance._Pad[1] = 0
179   Вызывает OutMeshColliderData.LeafInstances.Add(Instance)
```

<a id="sym-311350"></a>

## FPVLightDetection::BuildPVCollisionData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 183 · function

```
void FPVLightDetection::BuildPVCollisionData(const TArray<FPVColliderParams> & Colliders,FPVColliderMeshData & MeshColliderData)
```

AST · строки 183–292

```
186 Операция — struct FGeometryCacheEntry { int32 GeometryIndex; FVector3f ObjMin; FVector3f ObjMax; }
192 Объявляет — TMap<const UStaticMesh*, FGeometryCacheEntry> GeometryCache;
194 Перебор — for (const FPVColliderParams& Collider : Colliders)
196   Объявляет — const UStaticMesh* ColliderMesh = Collider.Mesh.LoadSynchronous();
197   Если (!ColliderMesh)
197     Переходит к следующей итерации — continue;
198   Если (!ColliderMesh->GetRenderData() || !ColliderMesh->GetRenderData()->LODResources.IsValidIndex(0))
198     Переходит к следующей итерации — continue;
200   Объявляет — const FStaticMeshLODResources& Lod = ColliderMesh->GetRenderData()->LODResources[0];
204   Если (Lod.IndexBuffer.GetIndexDataSize() == 0)
206     Вызывает UE_LOG(LogProceduralVegetation, Verbose, TEXT("BuildPVCollisionData: CPU geometry unavailable for '%s' (Nanite/cooked, bAllowCPUAccess off) - skipping collider."), *ColliderMesh->GetName())
209     Переходит к следующей итерации — continue;
213   Объявляет — FGeometryCacheEntry* CacheEntry = GeometryCache.Find(ColliderMesh);
214   Если (!CacheEntry)
216     Объявляет — const int32 NumVerts = Lod.GetNumVertices();
217     Объявляет — const int32 NumIndices = Lod.IndexBuffer.GetNumIndices();
219     Объявляет — FPVMeshGeometryRange GeomRange;
220     Записывает в GeomRange.StartVertex значение MeshColliderData.Vertices.Num()
221     Записывает в GeomRange.StartIndex значение MeshColliderData.Indices.Num()
223     Вызывает MeshColliderData.Vertices.Reserve(MeshColliderData.Vertices.Num() + NumVerts)
224     Вызывает MeshColliderData.Indices.Reserve(MeshColliderData.Indices.Num() + NumIndices)
226     Объявляет — FVector3f ObjMin( TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max());
227     Объявляет — FVector3f ObjMax(-TNumericLimits<float>::Max(), -TNumericLimits<float>::Max(), -TNumericLimits<float>::Max());
229     Цикл — for (int32 i = 0; i < NumVerts; ++i)
231       Объявляет — const FVector3f V = Lod.VertexBuffers.PositionVertexBuffer.VertexPosition(i);
232       Вызывает MeshColliderData.Vertices.Add(V)
233       Записывает в ObjMin.X значение FMath::Min(ObjMin.X, V.X)
234       Записывает в ObjMin.Y значение FMath::Min(ObjMin.Y, V.Y)
235       Записывает в ObjMin.Z значение FMath::Min(ObjMin.Z, V.Z)
236       Записывает в ObjMax.X значение FMath::Max(ObjMax.X, V.X)
237       Записывает в ObjMax.Y значение FMath::Max(ObjMax.Y, V.Y)
238       Записывает в ObjMax.Z значение FMath::Max(ObjMax.Z, V.Z)
241     Цикл — for (int32 i = 0; i < NumIndices; ++i)
243       Вызывает MeshColliderData.Indices.Add(Lod.IndexBuffer.GetIndex(i))
246     Записывает в GeomRange.EndVertex значение MeshColliderData.Vertices.Num()
247     Записывает в GeomRange.EndIndex значение MeshColliderData.Indices.Num()
249     Объявляет — FGeometryCacheEntry NewEntry;
250     Записывает в NewEntry.GeometryIndex значение MeshColliderData.Geometries.Add(GeomRange)
251     Записывает в NewEntry.ObjMin значение ObjMin
252     Записывает в NewEntry.ObjMax значение ObjMax
253     Записывает в CacheEntry значение &GeometryCache.Add(ColliderMesh, NewEntry)
257   Объявляет — const FMatrix44f M(Collider.Transform.ToMatrixWithScale());
258   Объявляет — const FVector3f ObjMin = CacheEntry->ObjMin;
259   Объявляет — const FVector3f ObjMax = CacheEntry->ObjMax;
261   Объявляет — const FVector3f ObjCorners[8] = { {ObjMin.X, ObjMin.Y, ObjMin.Z}, {ObjMax.X, ObjMin.Y, ObjMin.Z}, {ObjMin.X, ObjMax.Y, ObjMin.Z}, {ObjMax.X, ObjMax.Y, ObjMin.Z}, {ObjMin.X, ObjMin.Y, ObjMax.Z}, {ObjMax.X, ObjMin.Y, ObjMax.Z}, {ObjMin.X, ObjMax.Y, ObjMax.Z}, {ObjMax.X, ObjMax.Y, ObjMax.Z}, };
268   Объявляет — FVector3f WMin( TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max());
269   Объявляет — FVector3f WMax(-TNumericLimits<float>::Max(), -TNumericLimits<float>::Max(), -TNumericLimits<float>::Max());
271   Перебор — for (const FVector3f& Corner : ObjCorners)
273     Объявляет — const FVector3f W = M.TransformPosition(Corner);
274     Записывает в WMin.X значение FMath::Min(WMin.X, W.X)
275     Записывает в WMin.Y значение FMath::Min(WMin.Y, W.Y)
276     Записывает в WMin.Z значение FMath::Min(WMin.Z, W.Z)
277     Записывает в WMax.X значение FMath::Max(WMax.X, W.X)
278     Записывает в WMax.Y значение FMath::Max(WMax.Y, W.Y)
279     Записывает в WMax.Z значение FMath::Max(WMax.Z, W.Z)
282   Объявляет — FPVMeshInstanceData Instance;
283   Записывает в Instance.Transform значение M
284   Записывает в Instance.AABBMin значение FVector4f(WMin.X, WMin.Y, WMin.Z, 0.0f)
285   Записывает в Instance.AABBMax значение FVector4f(WMax.X, WMax.Y, WMax.Z, 0.0f)
286   Записывает в Instance.GeometryIndex значение CacheEntry->GeometryIndex
287   Записывает в Instance._Pad[0] значение 0
288   Записывает в Instance._Pad[1] значение 0
289   Записывает в Instance._Pad[2] значение 0
290   Вызывает MeshColliderData.Instances.Add(Instance)
```

<a id="sym-311351"></a>

## FPVLightDetection::ExecuteLightDetection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 294 · function

```
TArray<FPVPointLightVectorData> FPVLightDetection::ExecuteLightDetection(TArray<FPVCollisionData> CollisionData,TArray<FPVRaycastOrigin> RaycastOrigins,const FPVColliderMeshData & MeshColliderData)
```

AST · строки 294–436

```
296 Если (RaycastOrigins.Num() <= 0)
298   Возвращает TArray<FPVPointLightVectorData>()
301 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::LightDetection::ExecuteLightDetection)
303 Объявляет — TArray<FVector3f> Rays = GetApicalRayArray();
305 Объявляет — TArray<FPVLightDetectionData> LightDetectionData;
306 Вызывает LightDetectionData.Init({0,0, FVector3f(), 0, 0, 0},RaycastOrigins.Num() * 64)
308 Объявляет — TArray<FPVPointLightVectorData> PointLightVectorData;
309 Вызывает PointLightVectorData.Init({0,0, FVector3f(), FVector3f()},RaycastOrigins.Num())
311 Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true);
313 Вызывает ENQUEUE_RENDER_COMMAND(RunNeuralNetwork) ([ &CollisionData, Signal, &LightDetectionData, &Rays , &RaycastOrigins, &PointLightVectorData, &MeshColliderData](FRHICommandListImmediate& RHICmdList){ FRDGBuilder GraphBuilder(RHICmdList); FRDGBufferRef RDGCollisionDataBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("CollisionData"), sizeof(FPVCollisionData), CollisionData.Num(), CollisionData.GetData(), sizeof(FPVCollisionData)* CollisionData.Num()); FRDGBufferRef RDGRaycastOriginsBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("PointData"), sizeof(FPVRaycastOrigin), RaycastOrigins.Num(), RaycastOrigins.GetData(), sizeof(FPVRaycastOrigin)* RaycastOrigins.Num()); FRDGBufferRef RDGRaysBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("Rays"), sizeof(FVector3f), Rays.Num(), Rays.GetData(), sizeof(FVector3f)* Rays.Num()); // Vertex and index buffers — provide a 1-element dummy when no external meshes are present static const FVector3f DummyVertex(0.0f, 0.0f, 0.0f); static const uint32 DummyIndex = 0u; static const FPVMeshGeometryRange DummyGeomRange = {}; static const FPVMeshInstanceData DummyInstance = { FMatrix44f(ForceInit), FVector4f(ForceInit), FVector4f(ForceInit), 0, {0, 0, 0} }; static const FPVLeafMeshInstanceData DummyLeafInstance = { FMatrix44f(ForceInit), FVector4f(ForceInit), FVector4f(ForceInit), 0, 0, {0, 0} }; FRDGBufferRef RDGVerticesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("Vertices"), sizeof(FVector3f), FMath::Max(MeshColliderData.Vertices.Num(), 1), MeshColliderData.Vertices.Num() > 0 ? MeshColliderData.Vertices.GetData() : &DummyVertex, sizeof(FVector3f) * FMath::Max(MeshColliderData.Vertices.Num(), 1)); FRDGBufferRef RDGIndicesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("Indices"), sizeof(uint32), FMath::Max(MeshColliderData.Indices.Num(), 1), MeshColliderData.Indices.Num() > 0 ? MeshColliderData.Indices.GetData() : &DummyIndex, sizeof(uint32) * FMath::Max(MeshColliderData.Indices.Num(), 1)); FRDGBufferRef RDGGeometriesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("MeshGeometries"), sizeof(FPVMeshGeometryRange), FMath::Max(MeshColliderData.Geometries.Num(), 1), MeshColliderData.Geometries.Num() > 0 ? MeshColliderData.Geometries.GetData() : &DummyGeomRange, sizeof(FPVMeshGeometryRange) * FMath::Max(MeshColliderData.Geometries.Num(), 1)); FRDGBufferRef RDGInstancesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("MeshInstances"), sizeof(FPVMeshInstanceData), FMath::Max(MeshColliderData.Instances.Num(), 1), MeshColliderData.Instances.Num() > 0 ? MeshColliderData.Instances.GetData() : &DummyInstance, sizeof(FPVMeshInstanceData) * FMath::Max(MeshColliderData.Instances.Num(), 1)); FRDGBufferRef RDGLeafInstancesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("LeafInstances"), sizeof(FPVLeafMeshInstanceData), FMath::Max(MeshColliderData.LeafInstances.Num(), 1), MeshColliderData.LeafInstances.Num() > 0 ? MeshColliderData.LeafInstances.GetData() : &DummyLeafInstance, sizeof(FPVLeafMeshInstanceData) * FMath::Max(MeshColliderData.LeafInstances.Num(), 1)); FRDGBufferRef RDGLightDetectionData = CreateStructuredBuffer(GraphBuilder, TEXT("LightDetectionData"), sizeof(FPVLightDetectionData), LightDetectionData.Num(), LightDetectionData.GetData(), sizeof(FPVLightDetectionData)* LightDetectionData.Num()); AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(RDGLightDetectionData), 0u); constexpr int MaxBounce = 3; // Pass 1: fire 64 rays per skeleton point FPVLightDetectionCS::FParameters* Params = GraphBuilder.AllocParameters<FPVLightDetectionCS::FParameters>(); Params->NumCollisionData = CollisionData.Num(); Params->MaxBounce = MaxBounce; Params->NumRaycastOrigins = RaycastOrigins.Num(); Params->NumInstances = MeshColliderData.Instances.Num(); Params->NumGeometries = MeshColliderData.Geometries.Num(); Params->NumLeafInstances = MeshColliderData.LeafInstances.Num(); Params->CollisionData = GraphBuilder.CreateSRV(RDGCollisionDataBuffer); Params->RaycastOrigins = GraphBuilder.CreateSRV(RDGRaycastOriginsBuffer); Params->Rays = GraphBuilder.CreateSRV(RDGRaysBuffer); Params->ColliderMeshVertices = GraphBuilder.CreateSRV(RDGVerticesBuffer); Params->ColliderMeshIndices = GraphBuilder.CreateSRV(RDGIndicesBuffer); Params->MeshGeometries = GraphBuilder.CreateSRV(RDGGeometriesBuffer); Params->MeshInstances = GraphBuilder.CreateSRV(RDGInstancesBuffer); Params->LeafInstances = GraphBuilder.CreateSRV(RDGLeafInstancesBuffer); Params->LightDetectionData = GraphBuilder.CreateUAV(RDGLightDetectionData); TShaderMapRef<FPVLightDetectionCS> LightDetectionCS(GetGlobalShaderMap(GMaxRHIFeatureLevel)); // 2D dispatch: one group of 64 threads per skeleton point, capped to avoid D3D12 X-dim limit const int32 NumPoints = RaycastOrigins.Num(); const int32 DispatchX = FMath::Min(NumPoints, 65535); const int32 DispatchY = FMath::DivideAndRoundUp(NumPoints, 65535); FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("PVLightDetection"), LightDetectionCS, Params, FIntVector(DispatchX, DispatchY, 1)); // Pass 2: collapse 64 ray results per point into a single light vector FRDGBufferRef RDGPointLightVectorData = CreateStructuredBuffer(GraphBuilder, TEXT("PointLightVectorData"), sizeof(FPVPointLightVectorData), PointLightVectorData.Num(), PointLightVectorData.GetData(), sizeof(FPVPointLightVectorData)* PointLightVectorData.Num()); AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(RDGPointLightVectorData), 0u); FPVLightVectorCalculationCS::FParameters* Params2 = GraphBuilder.AllocParameters<FPVLightVectorCalculationCS::FParameters>(); Params2->MaxBounce = MaxBounce; Params2->NumRays = Rays.Num(); Params2->NumPoints = NumPoints; Params2->LightDetectionData = GraphBuilder.CreateSRV(RDGLightDetectionData); Params2->Rays = GraphBuilder.CreateSRV(RDGRaysBuffer); Params2->PointLightVectorData = GraphBuilder.CreateUAV(RDGPointLightVectorData); TShaderMapRef<FPVLightVectorCalculationCS> LightVectorCalculationCS(GetGlobalShaderMap(GMaxRHIFeatureLevel)); // Same 2D dispatch — one thread per skeleton point FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("PVLightVectorCalculation"), LightVectorCalculationCS, Params2, FIntVector(DispatchX, DispatchY, 1)); FRHIGPUBufferReadback* Readback = new FRHIGPUBufferReadback(TEXT("ReadBackPointLightVectorData")); AddEnqueueCopyPass(GraphBuilder, Readback, RDGPointLightVectorData, sizeof(FPVPointLightVectorData)* PointLightVectorData.Num()); GraphBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); Readback->Wait(RHICmdList, RHICmdList.GetGPUMask()); const FPVPointLightVectorData* Src = static_cast<FPVPointLightVectorData*>(Readback->Lock(sizeof(FPVPointLightVectorData) * PointLightVectorData.Num())); FMemory::Memcpy(PointLightVectorData.GetData(), Src, sizeof(FPVPointLightVectorData) * PointLightVectorData.Num()); Readback->Unlock(); delete Readback; Signal->Trigger(); })
429 Вызывает Signal->Wait()
430 Вызывает FPlatformProcess::ReturnSynchEventToPool(Signal)
435 Возвращает PointLightVectorData
```

<a id="sym-311352"></a>

## FPVLightDetection::ExecuteLightDetection::__anon0f0a48660102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 314 · function

```
FPVLightDetection::ExecuteLightDetection::__anon0f0a48660102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 314–427

```
314 Захват лямбды — [ &CollisionData, Signal, &LightDetectionData, &Rays , &RaycastOrigins, &PointLightVectorData, &MeshColliderData]
316 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
318 Объявляет — FRDGBufferRef RDGCollisionDataBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("CollisionData"), sizeof(FPVCollisionData), CollisionData.Num(), CollisionData.GetData(), sizeof(FPVCollisionData)* CollisionData.Num());
321 Объявляет — FRDGBufferRef RDGRaycastOriginsBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("PointData"), sizeof(FPVRaycastOrigin), RaycastOrigins.Num(), RaycastOrigins.GetData(), sizeof(FPVRaycastOrigin)* RaycastOrigins.Num());
324 Объявляет — FRDGBufferRef RDGRaysBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("Rays"), sizeof(FVector3f), Rays.Num(), Rays.GetData(), sizeof(FVector3f)* Rays.Num());
328 Объявляет — static const FVector3f DummyVertex(0.0f, 0.0f, 0.0f);
329 Объявляет — static const uint32 DummyIndex = 0u;
330 Объявляет — static const FPVMeshGeometryRange DummyGeomRange = {};
331 Объявляет — static const FPVMeshInstanceData DummyInstance = { FMatrix44f(ForceInit), FVector4f(ForceInit), FVector4f(ForceInit), 0, {0, 0, 0} };
332 Объявляет — static const FPVLeafMeshInstanceData DummyLeafInstance = { FMatrix44f(ForceInit), FVector4f(ForceInit), FVector4f(ForceInit), 0, 0, {0, 0} };
334 Объявляет — FRDGBufferRef RDGVerticesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("Vertices"), sizeof(FVector3f), FMath::Max(MeshColliderData.Vertices.Num(), 1), MeshColliderData.Vertices.Num() > 0 ? MeshColliderData.Vertices.GetData() : &DummyVertex, sizeof(FVector3f) * FMath::Max(MeshColliderData.Vertices.Num(), 1));
339 Объявляет — FRDGBufferRef RDGIndicesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("Indices"), sizeof(uint32), FMath::Max(MeshColliderData.Indices.Num(), 1), MeshColliderData.Indices.Num() > 0 ? MeshColliderData.Indices.GetData() : &DummyIndex, sizeof(uint32) * FMath::Max(MeshColliderData.Indices.Num(), 1));
344 Объявляет — FRDGBufferRef RDGGeometriesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("MeshGeometries"), sizeof(FPVMeshGeometryRange), FMath::Max(MeshColliderData.Geometries.Num(), 1), MeshColliderData.Geometries.Num() > 0 ? MeshColliderData.Geometries.GetData() : &DummyGeomRange, sizeof(FPVMeshGeometryRange) * FMath::Max(MeshColliderData.Geometries.Num(), 1));
349 Объявляет — FRDGBufferRef RDGInstancesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("MeshInstances"), sizeof(FPVMeshInstanceData), FMath::Max(MeshColliderData.Instances.Num(), 1), MeshColliderData.Instances.Num() > 0 ? MeshColliderData.Instances.GetData() : &DummyInstance, sizeof(FPVMeshInstanceData) * FMath::Max(MeshColliderData.Instances.Num(), 1));
354 Объявляет — FRDGBufferRef RDGLeafInstancesBuffer = CreateStructuredBuffer(GraphBuilder, TEXT("LeafInstances"), sizeof(FPVLeafMeshInstanceData), FMath::Max(MeshColliderData.LeafInstances.Num(), 1), MeshColliderData.LeafInstances.Num() > 0 ? MeshColliderData.LeafInstances.GetData() : &DummyLeafInstance, sizeof(FPVLeafMeshInstanceData) * FMath::Max(MeshColliderData.LeafInstances.Num(), 1));
359 Объявляет — FRDGBufferRef RDGLightDetectionData = CreateStructuredBuffer(GraphBuilder, TEXT("LightDetectionData"), sizeof(FPVLightDetectionData), LightDetectionData.Num(), LightDetectionData.GetData(), sizeof(FPVLightDetectionData)* LightDetectionData.Num());
362 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(RDGLightDetectionData), 0u)
364 Объявляет — constexpr int MaxBounce = 3;
367 Объявляет — FPVLightDetectionCS::FParameters* Params = GraphBuilder.AllocParameters<FPVLightDetectionCS::FParameters>();
368 Записывает в Params->NumCollisionData значение CollisionData.Num()
369 Записывает в Params->MaxBounce значение MaxBounce
370 Записывает в Params->NumRaycastOrigins значение RaycastOrigins.Num()
371 Записывает в Params->NumInstances значение MeshColliderData.Instances.Num()
372 Записывает в Params->NumGeometries значение MeshColliderData.Geometries.Num()
373 Записывает в Params->NumLeafInstances значение MeshColliderData.LeafInstances.Num()
374 Записывает в Params->CollisionData значение GraphBuilder.CreateSRV(RDGCollisionDataBuffer)
375 Записывает в Params->RaycastOrigins значение GraphBuilder.CreateSRV(RDGRaycastOriginsBuffer)
376 Записывает в Params->Rays значение GraphBuilder.CreateSRV(RDGRaysBuffer)
377 Записывает в Params->ColliderMeshVertices значение GraphBuilder.CreateSRV(RDGVerticesBuffer)
378 Записывает в Params->ColliderMeshIndices значение GraphBuilder.CreateSRV(RDGIndicesBuffer)
379 Записывает в Params->MeshGeometries значение GraphBuilder.CreateSRV(RDGGeometriesBuffer)
380 Записывает в Params->MeshInstances значение GraphBuilder.CreateSRV(RDGInstancesBuffer)
381 Записывает в Params->LeafInstances значение GraphBuilder.CreateSRV(RDGLeafInstancesBuffer)
382 Записывает в Params->LightDetectionData значение GraphBuilder.CreateUAV(RDGLightDetectionData)
384 Объявляет — TShaderMapRef<FPVLightDetectionCS> LightDetectionCS(GetGlobalShaderMap(GMaxRHIFeatureLevel));
387 Объявляет — const int32 NumPoints = RaycastOrigins.Num();
388 Объявляет — const int32 DispatchX = FMath::Min(NumPoints, 65535);
389 Объявляет — const int32 DispatchY = FMath::DivideAndRoundUp(NumPoints, 65535);
390 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("PVLightDetection"), LightDetectionCS, Params, FIntVector(DispatchX, DispatchY, 1))
393 Объявляет — FRDGBufferRef RDGPointLightVectorData = CreateStructuredBuffer(GraphBuilder, TEXT("PointLightVectorData"), sizeof(FPVPointLightVectorData), PointLightVectorData.Num(), PointLightVectorData.GetData(), sizeof(FPVPointLightVectorData)* PointLightVectorData.Num());
396 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(RDGPointLightVectorData), 0u)
398 Объявляет — FPVLightVectorCalculationCS::FParameters* Params2 = GraphBuilder.AllocParameters<FPVLightVectorCalculationCS::FParameters>();
399 Записывает в Params2->MaxBounce значение MaxBounce
400 Записывает в Params2->NumRays значение Rays.Num()
401 Записывает в Params2->NumPoints значение NumPoints
402 Записывает в Params2->LightDetectionData значение GraphBuilder.CreateSRV(RDGLightDetectionData)
403 Записывает в Params2->Rays значение GraphBuilder.CreateSRV(RDGRaysBuffer)
404 Записывает в Params2->PointLightVectorData значение GraphBuilder.CreateUAV(RDGPointLightVectorData)
406 Объявляет — TShaderMapRef<FPVLightVectorCalculationCS> LightVectorCalculationCS(GetGlobalShaderMap(GMaxRHIFeatureLevel));
409 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("PVLightVectorCalculation"), LightVectorCalculationCS, Params2, FIntVector(DispatchX, DispatchY, 1))
411 Объявляет — FRHIGPUBufferReadback* Readback = new FRHIGPUBufferReadback(TEXT("ReadBackPointLightVectorData"));
412 Вызывает AddEnqueueCopyPass(GraphBuilder, Readback, RDGPointLightVectorData, sizeof(FPVPointLightVectorData)* PointLightVectorData.Num())
414 Вызывает GraphBuilder.Execute()
415 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
417 Вызывает Readback->Wait(RHICmdList, RHICmdList.GetGPUMask())
419 Объявляет — const FPVPointLightVectorData* Src = static_cast<FPVPointLightVectorData*>(Readback->Lock(sizeof(FPVPointLightVectorData) * PointLightVectorData.Num()));
420 Вызывает FMemory::Memcpy(PointLightVectorData.GetData(), Src, sizeof(FPVPointLightVectorData) * PointLightVectorData.Num())
422 Вызывает Readback->Unlock()
424 Операция — delete Readback
426 Вызывает Signal->Trigger()
```

<a id="sym-311353"></a>

## FPVLightDetection::PrintLightDetectionData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 438 · function

```
void FPVLightDetection::PrintLightDetectionData(TArray<FPVLightDetectionData> LightDetectionData)
```

AST · строки 438–444

```
440 Перебор — for (auto Data : LightDetectionData)
442   Вызывает UE_LOGF(LogTemp, Log, "LightDetectionData PointNumber %i RayNumber %i Hits %i Direction %ls FaliureType %i Light Value %f", Data.PointNumber, Data.RayNumber, Data.Hits, *Data.Direction.ToString(), Data.FaliureType, Data.LightValue)
```

<a id="sym-311354"></a>

## FPVLightDetection::PrintPointLightVectorData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.cpp, строка 446 · function

```
void FPVLightDetection::PrintPointLightVectorData(TArray<FPVPointLightVectorData> PointLightVectorData)
```

AST · строки 446–452

```
448 Перебор — for (auto Data : PointLightVectorData)
450   Вызывает UE_LOGF(LogTemp, Log, "PointLightVectorData PointNumber %i LightAvailable %f OptimalDirection %ls SubOptimalDirection %ls", Data.PointNumber, Data.LightAvailable, *Data.LightOptimalDirection.ToString(), *Data.LightSubOptimalDirection.ToString())
```

<a id="sym-311355"></a>

## FPVLightDetection::GetApicalRayArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 109 · prototype

```
TArray<FVector3f> FPVLightDetection::GetApicalRayArray()
```

[Разбор связанной реализации](symbols-0312.md#sym-311345)

<a id="sym-311356"></a>

## FPVLightDetection::BuildPVCollisionDataSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 111 · prototype

```
TArray<FPVCollisionData> FPVLightDetection::BuildPVCollisionDataSkeleton(const UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311346)

<a id="sym-311357"></a>

## FPVLightDetection::BuildPVRayOriginData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 113 · prototype

```
TArray<FPVRaycastOrigin> FPVLightDetection::BuildPVRayOriginData(const UPVGrowerData * Skeleton)
```

[Разбор связанной реализации](symbols-0312.md#sym-311347)

<a id="sym-311358"></a>

## FPVLightDetection::BuildPVCollisionData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 115 · prototype

```
void FPVLightDetection::BuildPVCollisionData(const TArray<FPVColliderParams> & Colliders,FPVColliderMeshData & MeshColliderData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311350)

<a id="sym-311359"></a>

## FPVLightDetection::BuildLeafMeshGeometry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 119 · prototype

```
void FPVLightDetection::BuildLeafMeshGeometry(const UStaticMesh * Mesh,FPVLeafMeshGeometry & OutGeometry)
```

[Разбор связанной реализации](symbols-0312.md#sym-311348)

Комментарий исходника

```
Extract vertices, indices, and object-space AABB from a static mesh.
 Call once when the mesh is selected; reuse OutGeometry every growth cycle.
```

<a id="sym-311360"></a>

## FPVLightDetection::BuildPVLeafInstanceData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 125 · prototype

```
void FPVLightDetection::BuildPVLeafInstanceData(const FPVLeafMeshGeometry & LeafGeometry,const TArray<FPVLeafTransform> & LeafTransforms,FPVColliderMeshData & OutMeshColliderData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311349)

Комментарий исходника

```
Append leaf geometry and per-instance data into OutMeshColliderData.
 Each leaf instance carries its BranchNumber so the shader can skip leaves
 on the same branch as the ray origin. No-op if LeafGeometry is invalid or
 LeafTransforms is empty.
```

<a id="sym-311361"></a>

## FPVLightDetection::ExecuteLightDetection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 127 · prototype

```
TArray<FPVPointLightVectorData> FPVLightDetection::ExecuteLightDetection(TArray<FPVCollisionData> CollisionData,TArray<FPVRaycastOrigin> RaycastOrigins,const FPVColliderMeshData & MeshColliderData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311351)

<a id="sym-311362"></a>

## FPVLightDetection::PrintLightDetectionData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 129 · prototype

```
void FPVLightDetection::PrintLightDetectionData(TArray<FPVLightDetectionData> LightDetectionData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311353)

<a id="sym-311363"></a>

## FPVLightDetection::PrintPointLightVectorData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetection.h, строка 131 · prototype

```
void FPVLightDetection::PrintPointLightVectorData(TArray<FPVPointLightVectorData> PointLightVectorData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311354)

<a id="sym-311364"></a>

## FPVLightDetectionCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetectionCS.h, строка 11 · prototype

```
FPVLightDetectionCS::DECLARE_GLOBAL_SHADER(FPVLightDetectionCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-311365"></a>

## FPVLightDetectionCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetectionCS.h, строка 12 · prototype

```
FPVLightDetectionCS::SHADER_USE_PARAMETER_STRUCT(FPVLightDetectionCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-311366"></a>

## FPVLightVectorCalculationCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetectionCS.h, строка 35 · prototype

```
FPVLightVectorCalculationCS::DECLARE_GLOBAL_SHADER(FPVLightVectorCalculationCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-311367"></a>

## FPVLightVectorCalculationCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVLightDetectionCS.h, строка 36 · prototype

```
FPVLightVectorCalculationCS::SHADER_USE_PARAMETER_STRUCT(FPVLightVectorCalculationCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-311368"></a>

## FPVMaterialSettings::ApplyMaterialSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 26 · function

```
void FPVMaterialSettings::ApplyMaterialSettings(FManagedArrayCollection & Collection) const
```

AST · строки 26–41

```
28 Объявляет — TArray<int32> UsedMaterials;
29 Объявляет — TArray<FBranchUVData> BranchUVData;
30 Вызывает SetBranchUVMaterial(Collection, UsedMaterials, BranchUVData)
31 Вызывает SetUVOffsetAndScale(Collection, BranchUVData)
33 Объявляет — TArray<FPointUVData> PointUVData;
34 Вызывает SetBaseUVs(Collection, PointUVData)
36 Если (!PointUVData.IsEmpty())
38   Вызывает FitUVs01(Collection, PointUVData, UsedMaterials, BranchUVData)
39   Вызывает SetOutputUVs(Collection, PointUVData, BranchUVData)
```

<a id="sym-311369"></a>

## FPVMaterialSettings::SetMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 43 · function

```
void FPVMaterialSettings::SetMaterial(UMaterialInterface * Material,FVector2f UMinMax,int32 Index)
```

AST · строки 43–58

```
45 Объявляет — FTrunkGenerationMaterialSetup MaterialSetup;
46 Записывает в MaterialSetup.Material значение Material
47 Записывает в MaterialSetup.URange значение FFloatRange(UMinMax.X, UMinMax.Y)
49 Если (!MaterialSetups.IsValidIndex(Index))
51   Вызывает MaterialSetups.Add(MaterialSetup)
53 Иначе
55   Записывает в MaterialSetups[Index].Material значение MaterialSetup.Material
56   Записывает в MaterialSetups[Index].URange значение MaterialSetup.URange
```

<a id="sym-311370"></a>

## FPVMaterialSettings::SetMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 60 · function

```
void FPVMaterialSettings::SetMaterial(FString TrunkMaterial,FVector2f UMinMax,int32 Index)
```

AST · строки 60–64

```
62 Объявляет — UMaterialInterface* Material = LoadObject<UMaterialInterface>(nullptr, TrunkMaterial, {}, LOAD_NoWarn | LOAD_Quiet);
63 Вызывает SetMaterial(Material, UMinMax, Index)
```

<a id="sym-311371"></a>

## FPVMaterialSettings::SetBranchUVMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 66 · function

```
void FPVMaterialSettings::SetBranchUVMaterial(FManagedArrayCollection & Collection,TArray<int32> & UsedMaterials,TArray<FBranchUVData> & BranchUVData) const
```

AST · строки 66–153

```
68 Объявляет — PV::Facades::FPointFacade PointFacade = PV::Facades::FPointFacade(Collection);
69 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(Collection);
71 Объявляет — const auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(Collection);
72 Объявляет — const auto BranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(Collection);
73 Объявляет — const auto BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::GetAttribute(Collection);
74 Объявляет — const auto BudDevelopmentAttribute = PV::FBudDevelopmentAttribute::GetAttribute(Collection);
76 Вызывает BranchUVData.Init(FBranchUVData(), BranchFacade.GetElementCount())
78 Объявляет — float MaxValue = 10000;
79 Объявляет — float MinGeneration = MaxValue;
80 Объявляет — float MinAge = MaxValue;
81 Объявляет — float MinPScale = MaxValue;
83 Объявляет — float MaxGeneration = 0;
84 Объявляет — float MaxAge = 0;
85 Объявляет — float MaxPScale = 0;
87 Цикл — for (int32 PointIndex = 0; PointIndex < PointFacade.GetElementCount(); PointIndex++)
89   Объявляет — TArray<int> BudDevelopment = PointFacade.GetBudDevelopment(PointIndex);
90   Объявляет — const PV::FBudDevelopmentView BudDevelopmentView(BudDevelopment);
92   Объявляет — float PScale = PointFacade.GetPointScale(PointIndex);
94   Записывает в MinAge значение FMath::Min(MinAge, BudDevelopmentView.BranchAge)
95   Записывает в MinPScale значение FMath::Min(MinPScale, PScale)
97   Записывает в MaxAge значение FMath::Max(MaxAge, BudDevelopmentView.BranchAge)
98   Записывает в MaxPScale значение FMath::Max(MaxPScale, PScale)
101 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++)
103   Объявляет — const int32 GenerationNumber = PV::Facades::FTreeFacade::GetBranchGenerationNumber(Collection, BranchIndex);
104   Записывает в MinGeneration значение FMath::Min(MinGeneration, GenerationNumber)
105   Записывает в MaxGeneration значение FMath::Max(MaxGeneration, GenerationNumber)
108 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++)
110   Объявляет — float BranchMaterialVal = 0;
112   Объявляет — const int32 GenerationNumber = PV::Facades::FTreeFacade::GetBranchGenerationNumber(Collection, BranchIndex);
114   Объявляет — TArray<int32> BudDevelopment = PV::AttributesHelper::GetBudDevelopment( BudDevelopmentAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchIndex, 0);
117   Объявляет — const PV::FBudDevelopmentView BudDevelopmentView(BudDevelopment);
119   Объявляет — float PScale = PV::AttributesHelper::GetBranchPointScale(PointScaleAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchIndex, 0);
121   Если (MaterialMode == EUVMaterialMode::Generation)
123     Записывает в BranchMaterialVal значение GetMaterialValue(GenerationNumber, MinGeneration, MaxGeneration, MinGeneration, MaxGeneration)
125   Иначе
125     Если (MaterialMode == EUVMaterialMode::Age)
127       Записывает в BranchMaterialVal значение GetMaterialValue(BudDevelopmentView.BranchAge, MinAge, MaxAge, MaxGeneration, MinGeneration)
129     Иначе
129       Если (MaterialMode == EUVMaterialMode::Radius)
131         Записывает в BranchMaterialVal значение GetMaterialValue(PScale, MinPScale, MaxPScale, MaxGeneration, MinGeneration)
134   Объявляет — const int MinValue = FMath::Min( MinGeneration + GenerationOffset , MaterialSetups.Num());
136   Если (DistributionMethod == EMaterialDistributionMethod::Repeat)
138     Записывает в BranchMaterialVal значение FMath::Clamp(BranchMaterialVal + GenerationOffset,MinValue,MaterialSetups.Num())
140   Иначе
140     Если (DistributionMethod == EMaterialDistributionMethod::Fit)
142       Объявляет — FVector2f OldRange = FVector2f(MinGeneration, MaxGeneration);
143       Объявляет — FVector2f NewRange = FVector2f(MinValue, MaterialSetups.Num());
144       Записывает в BranchMaterialVal значение FMath::GetMappedRangeValueClamped(OldRange, NewRange, BranchMaterialVal)
147   Объявляет — int BranchUVMaterial = FMath::RoundToInt(BranchMaterialVal);
149   Вызывает BranchFacade.SetBranchUVMaterial(BranchIndex, BranchUVMaterial - 1)
150   Вызывает UsedMaterials.AddUnique(BranchUVMaterial)
151   Записывает в BranchUVData[BranchIndex].MaterialId значение BranchUVMaterial - 1
```

<a id="sym-311372"></a>

## FPVMaterialSettings::GetMaterialValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 155 · function

```
float FPVMaterialSettings::GetMaterialValue(float Value,float MinValue,float MaxValue,float MinGeneration,float MaxGeneration) const
```

AST · строки 155–166

```
158 Объявляет — FVector2f OldRange = FVector2f(MinValue, MaxValue);
159 Объявляет — FVector2f NewRange = FVector2f(0.0f, 1.0f);
160 Объявляет — FVector2f GenerationRange = FVector2f(MinGeneration, MaxGeneration);
162 Объявляет — float MaterialValue = FMath::GetMappedRangeValueClamped(OldRange, NewRange, Value);
163 Записывает в MaterialValue значение FMath::GetMappedRangeValueClamped(NewRange, GenerationRange, MaterialValue)
165 Возвращает MaterialValue
```

<a id="sym-311373"></a>

## FPVMaterialSettings::SetUVOffsetAndScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 168 · function

```
void FPVMaterialSettings::SetUVOffsetAndScale(FManagedArrayCollection & Collection,TArray<FBranchUVData> & BranchUVData) const
```

AST · строки 168–203

```
170 Объявляет — const PV::Facades::FBranchFacade& BranchFacade = PV::Facades::FBranchFacade(Collection);
172 Объявляет — FRandomStream RandomStream(103);
174 Цикл — for (int BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++ )
176   Объявляет — int BranchUVMaterial = BranchUVData[BranchIndex].MaterialId;
178   Цикл — for (int i=0; i< MaterialSetups.Num(); i++)
180     Объявляет — float OffsetX = MaterialSetups[i].XOffset;
181     Объявляет — float OffsetXRand = MaterialSetups[i].XOffsetRandom;
182     Объявляет — float OffsetY = MaterialSetups[i].YOffset;
183     Объявляет — float ScaleY = MaterialSetups[i].YScale;
184     Объявляет — float OffsetYRand = MaterialSetups[i].YOffsetRandom;
186     Если (BranchUVMaterial == i)
188       Объявляет — float TextureOffsetX = OffsetX + (RandomStream.FRand() * OffsetXRand);
189       Объявляет — float TextureOffsetY = OffsetY + (RandomStream.FRand() * OffsetYRand);
190       Объявляет — FBranchUVData UVData{ TextureOffsetX, TextureOffsetY, ScaleY, BranchUVMaterial};
191       Вызывает check(BranchUVData.IsValidIndex(BranchIndex))
192       Записывает в BranchUVData[BranchIndex] значение UVData
196   Если (BranchUVMaterial > MaterialSetups.Num())
198     Объявляет — FBranchUVData UVData{ 0, 0, 1, BranchUVMaterial};
199     Вызывает check(BranchUVData.IsValidIndex(BranchIndex))
200     Записывает в BranchUVData[BranchIndex] значение UVData
```

<a id="sym-311374"></a>

## FPVMaterialSettings::SetBaseUVs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 205 · function

```
void FPVMaterialSettings::SetBaseUVs(FManagedArrayCollection & Collection,TArray<FPointUVData> & PointUVData) const
```

AST · строки 205–253

```
207 Объявляет — PV::Facades::FPointFacade PointFacade = PV::Facades::FPointFacade(Collection);
208 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(Collection);
210 Объявляет — const TManagedArray<float>& PointScales = PointFacade.GetPointScales();
212 Если (PointScales.Num() == 0)
214   Вызывает UE_LOGF(LogProceduralVegetation, Warning, "PointScales Array is empty when setting Base UVs.")
215   Завершает вызов без значения
218 Объявляет — const float MaxPointScale = *Algo::MaxElement(PointScales);
220 Если (MaxPointScale <= 0.0)
222   Вызывает UE_LOGF(LogProceduralVegetation, Warning, "MaxPointScale is zero when setting Base UVs.")
223   Завершает вызов без значения
226 Вызывает PointUVData.Init(FPointUVData(), PointScales.Num())
228 Цикл — for (int BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++ )
230   Объявляет — auto& BranchPoints = BranchFacade.GetPoints(BranchIndex);
231   Объявляет — TArray<float> SegmentArrayMetric = MakeSegmentArray(PointFacade,BranchPoints, MaxPointScale, 0);
232   Объявляет — TArray<float> SegmentArrayBase = MakeSegmentArray(PointFacade,BranchPoints, MaxPointScale, 1);
234   Объявляет — float UVYPreviousMetric = 0;
235   Объявляет — float UVYPreviousBase = 0;
237   Цикл — for (int j=1; j < BranchPoints.Num(); j++)
239     Объявляет — int PTCurrent = BranchPoints[j];
240     Объявляет — float UVYMetric = UVYPreviousMetric + SegmentArrayMetric[j-1];
243     Объявляет — FVector2f UVMetric = FVector2f(0.0f, UVYMetric);
244     Объявляет — float UVYBase = UVYPreviousBase + SegmentArrayBase[j-1];
245     Объявляет — FVector2f UVBase = FVector2f(0.0f, UVYBase);
246     Объявляет — FPointUVData UVData = { UVBase };
247     Вызывает check(PointUVData.IsValidIndex(PTCurrent))
248     Записывает в PointUVData[PTCurrent] значение UVData
249     Записывает в UVYPreviousMetric значение UVYMetric
250     Записывает в UVYPreviousBase значение UVYBase
```

<a id="sym-311375"></a>

## FPVMaterialSettings::MakeSegmentArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 255 · function

```
TArray<float> FPVMaterialSettings::MakeSegmentArray(const PV::Facades::FPointFacade & PointFacade,const TArray<int32> & Points,const float MaxPointScale,const int Mode) const
```

AST · строки 255–280

```
257 Объявляет — TArray<float> SegmentArray;
259 Вызывает check(MaxPointScale > 0.0)
260 Объявляет — float MaxPointScaleRatio = 1.0f /(MaxPointScale * UE_TWO_PI);
262 Цикл — for (int PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex++)
264   Объявляет — float PointScale = PointFacade.GetPointScale(Points[PointIndex]);
265   Объявляет — FVector3f Position = PointFacade.GetPosition(Points[PointIndex]);
266   Объявляет — FVector3f NextPosition = PointFacade.GetPosition(Points[PointIndex + 1]);
268   Объявляет — float Dist = FVector3f::Distance(Position,NextPosition);
269   Объявляет — float PScaleRatio = 1.0;
270   Если (Mode == 1)
272     Записывает в PScaleRatio значение MaxPointScale / (PointScale == 0 ? UE_KINDA_SMALL_NUMBER : PointScale)
274   Объявляет — float SegmentLength = Dist * (MaxPointScaleRatio * PScaleRatio);
276   Вызывает SegmentArray.Add(SegmentLength)
279 Возвращает SegmentArray
```

<a id="sym-311376"></a>

## FPVMaterialSettings::FitUVs01

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 282 · function

```
void FPVMaterialSettings::FitUVs01(FManagedArrayCollection & Collection,TArray<FPointUVData> & PointUVData,const TArray<int32> & UsedMaterials,TArray<FBranchUVData> & BranchUVData) const
```

AST · строки 282–328

```
284 Объявляет — PV::Facades::FPointFacade PointFacade = PV::Facades::FPointFacade(Collection);
285 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(Collection);
288 Цикл — for(int i = 0; i < UsedMaterials.Num(); i++)
292   Цикл — for (int BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++ )
294     Объявляет — int BranchUVMaterial = BranchUVData[BranchIndex].MaterialId;
295     Объявляет — bool bFit01 = MaterialSetups.IsValidIndex(i) && MaterialSetups[i].YTextureMode > EYTextureMode::Default;
297     Если (BranchUVMaterial == i && bFit01)
300       Объявляет — auto& BranchPoints = BranchFacade.GetPoints(BranchIndex);
303       Вызывает check(BranchPoints.IsValidIndex(0))
304       Вызывает check(PointUVData.IsValidIndex(BranchPoints[0]))
305       Объявляет — FVector2f RootPTBaseUV = PointUVData[BranchPoints[0]].BaseUVs;
306       Вызывает check(PointUVData.IsValidIndex(BranchPoints[BranchPoints.Num() - 1]))
307       Объявляет — FVector2f LastPTBaseUV = PointUVData[BranchPoints[BranchPoints.Num() - 1]].BaseUVs;
308       Объявляет — FVector2f BranchUVMinMax(RootPTBaseUV.Y, LastPTBaseUV.Y);
309       Цикл — for (int j=0; j < BranchPoints.Num(); j++)
311         Объявляет — FVector2f& UVBase = PointUVData[BranchPoints[j]].BaseUVs;
314         Если (UVBase.Y >= BranchUVMinMax.X)
316           Записывает в UVBase.Y значение FMath::GetMappedRangeValueClamped(BranchUVMinMax, FVector2f(0,1), UVBase.Y)
319         Иначе
321           Объявляет — FVector2f OldRange(BranchUVMinMax.X, -BranchUVMinMax.Y);
322           Записывает в UVBase.Y значение FMath::GetMappedRangeValueClamped(OldRange, FVector2f(0,-1), UVBase.Y)
```

<a id="sym-311377"></a>

## FPVMaterialSettings::SetOutputUVs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.cpp, строка 330 · function

```
void FPVMaterialSettings::SetOutputUVs(FManagedArrayCollection & Collection,TArray<FPointUVData> & PointUVData,TArray<FBranchUVData> & BranchUVData) const
```

AST · строки 330–384

```
332 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(Collection);
333 Объявляет — PV::Facades::FPointFacade PointFacade = PV::Facades::FPointFacade(Collection);
334 Объявляет — PV::Facades::FPlantFacade PlantFacade = PV::Facades::FPlantFacade(Collection);
336 Цикл — for (int BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++ )
338   Объявляет — int BranchUVMaterial = BranchUVData[BranchIndex].MaterialId;
340   Объявляет — float UVRatio = 1.0;
341   Объявляет — float UVYTextureOffset = 0;
342   Объявляет — float UVXTextureOffset = 0;
343   Объявляет — float UVYTextureScale = 1;
344   Объявляет — FFloatRange URange(0, 1);
346   Если (MaterialSetups.IsValidIndex(BranchUVMaterial))
348     Записывает в URange значение MaterialSetups[BranchUVMaterial].URange
349     Если (MaterialSetups[BranchUVMaterial].YTextureMode == EYTextureMode::Default)
351       Записывает в UVYTextureOffset значение BranchUVData[BranchIndex].YOffset
352       Записывает в UVYTextureScale значение BranchUVData[BranchIndex].YScale
353       Обновляет UVRatio операцией *= с 1
357   Записывает в UVXTextureOffset значение BranchUVData[BranchIndex].XOffset
359   Объявляет — auto& BranchPoints = BranchFacade.GetPoints(BranchIndex);
361   Объявляет — const bool IsTrunk = PlantFacade.IsTrunkIndex(BranchIndex);
362   Объявляет — const int StartingIndex = IsTrunk ? 0 : 1;
367   Объявляет — const float URangeMin = URange.HasLowerBound() ? URange.GetLowerBoundValue() : 0.0f;
368   Объявляет — const float URangeMax = URange.HasUpperBound() ? URange.GetUpperBoundValue() : 1.0f;
370   Цикл — for (int j= StartingIndex; j < BranchPoints.Num(); j++)
372     Объявляет — FVector2f& UV = PointUVData[BranchPoints[j]].BaseUVs;
373     Обновляет UV.Y операцией *= с -1
374     Обновляет UV.Y операцией += с UVYTextureOffset
375     Записывает в UV.X значение -UVXTextureOffset
376     Обновляет UV.Y операцией *= с UVRatio
377     Обновляет UV.Y операцией *= с UVYTextureScale
379     Вызывает PointFacade.SetTextureCoordV(BranchPoints[j], UV.Y)
380     Вызывает PointFacade.SetTextureCoordUOffset(BranchPoints[j], UV.X)
381     Вызывает PointFacade.SetURange( BranchPoints[j], FVector2f(URangeMin, URangeMax))
```

<a id="sym-311378"></a>

## FPVMaterialSettings::ApplyMaterialSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 103 · prototype

```
void FPVMaterialSettings::ApplyMaterialSettings(FManagedArrayCollection & Collection) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311368)

Комментарий исходника

```
Function takes the Collection as input and sets the branchUVMaterial for Branch,
calculates the V value of the UV according to the settings and write into Point Group
calculates the U offset and write to the Point Group in collection
```

<a id="sym-311379"></a>

## FPVMaterialSettings::SetMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 105 · prototype

```
void FPVMaterialSettings::SetMaterial(UMaterialInterface * Material,FVector2f UMinMax,int32 Index)
```

[Разбор связанной реализации](symbols-0312.md#sym-311369)

<a id="sym-311380"></a>

## FPVMaterialSettings::SetMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 107 · prototype

```
void FPVMaterialSettings::SetMaterial(FString TrunkMaterial,FVector2f UMinMax,int32 Index)
```

[Разбор связанной реализации](symbols-0312.md#sym-311370)

<a id="sym-311381"></a>

## FPVMaterialSettings::SetBranchUVMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 111 · prototype

```
void FPVMaterialSettings::SetBranchUVMaterial(FManagedArrayCollection & Collection,TArray<int32> & UsedMaterials,TArray<FBranchUVData> & BranchUVData) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311371)

<a id="sym-311382"></a>

## FPVMaterialSettings::GetMaterialValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 113 · prototype

```
float FPVMaterialSettings::GetMaterialValue(float Value,float MinValue,float MaxValue,float MinGeneration,float MaxGeneration) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311372)

<a id="sym-311383"></a>

## FPVMaterialSettings::SetUVOffsetAndScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 115 · prototype

```
void FPVMaterialSettings::SetUVOffsetAndScale(FManagedArrayCollection & Collection,TArray<FBranchUVData> & BranchUVData) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311373)

<a id="sym-311384"></a>

## FPVMaterialSettings::SetBaseUVs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 117 · prototype

```
void FPVMaterialSettings::SetBaseUVs(FManagedArrayCollection & Collection,TArray<FPointUVData> & PointUVData) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311374)

<a id="sym-311385"></a>

## FPVMaterialSettings::MakeSegmentArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 119 · prototype

```
TArray<float> FPVMaterialSettings::MakeSegmentArray(const PV::Facades::FPointFacade & PointFacade,const TArray<int32> & Points,const float MaxPointScale,const int Mode) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311375)

<a id="sym-311386"></a>

## FPVMaterialSettings::FitUVs01

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 121 · prototype

```
void FPVMaterialSettings::FitUVs01(FManagedArrayCollection & Collection,TArray<FPointUVData> & PointUVData,const TArray<int32> & UsedMaterials,TArray<FBranchUVData> & BranchUVData) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311376)

<a id="sym-311387"></a>

## FPVMaterialSettings::SetOutputUVs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMaterialSettings.h, строка 123 · prototype

```
void FPVMaterialSettings::SetOutputUVs(FManagedArrayCollection & Collection,TArray<FPointUVData> & PointUVData,TArray<FBranchUVData> & BranchUVData) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311377)

<a id="sym-311388"></a>

## MergeMaterials

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 21 · function

```
void MergeMaterials(const TArray<FTrunkGenerationMaterialSetup> & InMaterialSetups,TArray<FLocalDynamicMeshData> & MeshDatas)
```

AST · строки 21–47

```
23 Объявляет — TMap<FString, int32> MaterialPathIDMap;
24 Перебор — for (auto& MeshData : MeshDatas)
26   Объявляет — TObjectPtr<UMaterialInterface> Material;
27   Если (InMaterialSetups.IsValidIndex(MeshData.MaterialID))
29     Записывает в Material значение InMaterialSetups[MeshData.MaterialID].Material
32   Объявляет — FString MaterialPathName = "";
33   Если (Material)
35     Записывает в MaterialPathName значение Material->GetPathName()
38   Если (!MaterialPathIDMap.Contains(MaterialPathName))
40     Вызывает MaterialPathIDMap.Add(MaterialPathName , MeshData.MaterialID)
42   Иначе
44     Записывает в MeshData.MaterialID значение MaterialPathIDMap[MaterialPathName]
```

<a id="sym-311389"></a>

## FPVMeshBuilder::GenerateGeometryCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 49 · function

```
void FPVMeshBuilder::GenerateGeometryCollection(const FManagedArrayCollection & InSkeletonCollection,const FManagedArrayCollection & InPlantProfileCollection,const FPVMeshBuilderParams & MeshBuilderParams,FGeometryCollection & OutGeometryCollection)
```

AST · строки 49–240

```
52 Вызывает InSkeletonCollection.CopyTo(&OutGeometryCollection)
54 Объявляет — TArray<FLocalDynamicMeshData> MeshesDataCollection;
56 Вызывает PV::Facades::FBoneFacade::DefineSchema(OutGeometryCollection)
57 Объявляет — PV::Facades::FBoneFacade BoneFacade = PV::Facades::FBoneFacade(OutGeometryCollection);
59 Объявляет — PV::Facades::FBranchFacade BranchFacade(OutGeometryCollection);
60 Объявляет — PV::Facades::FPointFacade PointFacade(OutGeometryCollection);
62 Если (BranchFacade.GetElementCount() == 0)
64   Вызывает UE_LOGF(LogProceduralVegetation, Log, "No branch data available for generating mesh.")
65   Завершает вызов без значения
68 Вызывает BranchFacade.RecomputeBranchChildren()
70 Вызывает ApplyDaVinciRule(OutGeometryCollection, MeshBuilderParams)
71 Вызывает ApplyBranchGenerationRamps(OutGeometryCollection, MeshBuilderParams)
72 Вызывает ApplyMinRadius(OutGeometryCollection, MeshBuilderParams)
73 Вызывает ApplyBranchGenerationScales(OutGeometryCollection, MeshBuilderParams)
75 Вызывает AddPointsToSkeleton(OutGeometryCollection, MeshBuilderParams.MeshDetails.SkeletonResolution)
76 Вызывает ApplyNoiseToSkeleton(OutGeometryCollection, MeshBuilderParams)
78 Если (!PV::FPointNjordPixelIndexAttribute::HasAttribute(OutGeometryCollection))
80   Вызывает PV::FPointNjordPixelIndexAttribute::AddAttribute(OutGeometryCollection)
83 Вызывает PV::AttributesHelper::ComputeNjordPixelIndex(OutGeometryCollection)
84 Вызывает PV::AttributesHelper::ComputeLengthFromRoot(OutGeometryCollection)
85 Вызывает PV::AttributesHelper::ComputePointPlantGradient(OutGeometryCollection)
86 Вызывает PV::AttributesHelper::ComputePointGroundGradient(OutGeometryCollection)
87 Вызывает PV::AttributesHelper::ComputePointScaleGradient(OutGeometryCollection)
88 Вызывает PV::AttributesHelper::ComputePointHullGradient(OutGeometryCollection)
89 Вызывает PV::AttributesHelper::ComputePointMainTrunkGradient(OutGeometryCollection)
91 Вызывает MeshBuilderParams.MaterialDetails.ApplyMaterialSettings(OutGeometryCollection)
92 Вызывает GetLocalDynamicMeshData(OutGeometryCollection, InPlantProfileCollection, MeshBuilderParams, MeshesDataCollection)
94 Объявляет — uint32 VertexCount = 0;
95 Объявляет — uint32 TriangleCount = 0;
96 Перебор — for (auto [Vertices, Triangles, MaterialID] : MeshesDataCollection)
98   Обновляет VertexCount операцией += с Vertices.Num()
99   Обновляет TriangleCount операцией += с Triangles.Num()
102 Объявляет — TManagedArray<int32>& PointIDs = BoneFacade.ModifyVertexPointIds();
104 Вызывает OutGeometryCollection.AddElements(1, OutGeometryCollection.TransformGroup)
105 Вызывает OutGeometryCollection.AddElements(1, OutGeometryCollection.GeometryGroup)
106 Вызывает OutGeometryCollection.AddElements(TriangleCount, OutGeometryCollection.FacesGroup)
107 Вызывает OutGeometryCollection.AddElements(VertexCount, OutGeometryCollection.VerticesGroup)
108 Вызывает OutGeometryCollection.SetNumUVLayers(3)
110 Объявляет — TManagedArray<FVector3f>& Vertices = OutGeometryCollection.Vertex;
111 Объявляет — TManagedArray<FVector3f>& Normals = OutGeometryCollection.Normal;
112 Объявляет — TManagedArray<FVector2f>& UVs = *OutGeometryCollection.FindUVLayer(0);
113 Объявляет — TManagedArray<FVector2f>& UVs1 = *OutGeometryCollection.FindUVLayer(1);
114 Объявляет — TManagedArray<FVector2f>& UVs2 = *OutGeometryCollection.FindUVLayer(2);
115 Объявляет — TManagedArray<FIntVector>& Indices = OutGeometryCollection.Indices;
116 Объявляет — TManagedArray<int32>& MaterialIDAttribute = OutGeometryCollection.MaterialID;
118 Объявляет — const FName MaterialPathAttributeName("MaterialPath");
119 Объявляет — auto& MaterialArray = OutGeometryCollection.AddAttribute<FString>(MaterialPathAttributeName, FGeometryCollection::MaterialGroup);
120 Объявляет — auto& MaterialSetups = MeshBuilderParams.MaterialDetails.MaterialSetups;
122 Операция — struct FSection { int32 MaterialID; int32 FirstIndex; int32 NumTriangles; int32 MinVertexIndex; int32 MaxVertexIndex; }
131 Объявляет — int32 VertexIndex = 0;
132 Объявляет — int32 FaceIndex = 0;
133 Объявляет — int32 PrevMaterialID = -1;
134 Объявляет — TArray<FSection> Sections;
137 Вызывает MergeMaterials(MaterialSetups, MeshesDataCollection)
140 Вызывает MeshesDataCollection.Sort([](const FLocalDynamicMeshData& A, const FLocalDynamicMeshData& B) { return A.MaterialID > B.MaterialID; })
145 Объявляет — int32 SectionId = -1;
146 Цикл — for (auto MeshIndex = MeshesDataCollection.Num() - 1; MeshIndex >= 0; --MeshIndex)
148   Объявляет — int MaterialID = MeshesDataCollection[MeshIndex].MaterialID;
149   Если (PrevMaterialID != MaterialID)
151     Записывает в PrevMaterialID значение MaterialID
153     Объявляет — TObjectPtr<UMaterialInterface> SectionMaterial;
155     Если (MaterialSetups.IsValidIndex(MaterialID))
157       Записывает в SectionMaterial значение MaterialSetups[MaterialID].Material
159     Иначе
161       Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Unassigned Material for section %i, MaterialID %i not found in MaterialSetups.", SectionId, MaterialID)
165     Объявляет — FString MaterialPathName = "";
166     Если (SectionMaterial)
168       Записывает в MaterialPathName значение SectionMaterial->GetPathName()
170     Иначе
172       Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Null Material for section %i, Assign Material slot no %i in MaterialSetups.", SectionId, MaterialID)
176     Объявляет — int Element = OutGeometryCollection.AddElements(1, FGeometryCollection::MaterialGroup);
177     Записывает в MaterialArray[Element] значение SectionMaterial.GetPathName()
178     Вызывает Sections.Add({MaterialID, FaceIndex, 0, VertexIndex, 0})
179     Операция — SectionId++
182   Объявляет — const FLocalDynamicMeshData& MeshesData = MeshesDataCollection[MeshIndex];
183   Перебор — for (const FIntVector4& Triangle : MeshesData.Triangles)
185     Объявляет — const FIntVector4 OffsetTriangle = Triangle + FIntVector4(VertexIndex);
186     Записывает в Indices[FaceIndex] значение FIntVector(OffsetTriangle)
187     Записывает в MaterialIDAttribute[FaceIndex] значение SectionId
188     Операция — ++FaceIndex
190   Перебор — for (const FLocalDynamicMeshData::FVertex& Vertex : MeshesData.Vertices)
192     Записывает в Vertices[VertexIndex] значение static_cast<FVector3f>(Vertex.Position)
193     Записывает в Normals[VertexIndex] значение static_cast<FVector3f>(Vertex.Normal)
194     Записывает в UVs[VertexIndex] значение Vertex.UV
195     Записывает в UVs1[VertexIndex] значение Vertex.UV1
196     Записывает в UVs2[VertexIndex] значение Vertex.UV2
197     Записывает в PointIDs[VertexIndex] значение Vertex.PointIndex
198     Операция — ++VertexIndex
201   Объявляет — int32 CurrentSectionIndex = Sections.Num() - 1;
202   Если (Sections.IsValidIndex(CurrentSectionIndex))
204     Записывает в Sections[CurrentSectionIndex].MaxVertexIndex значение VertexIndex
205     Записывает в Sections[CurrentSectionIndex].NumTriangles значение FaceIndex - Sections[CurrentSectionIndex].FirstIndex
209 Записывает в OutGeometryCollection.SimulationType[0] значение FGeometryCollection::ESimulationTypes::FST_Rigid
210 Записывает в OutGeometryCollection.TransformToGeometryIndex[0] значение 0
211 Записывает в OutGeometryCollection.TransformIndex[0] значение 0
212 Записывает в OutGeometryCollection.BoneName[0] значение "TreeTest"
213 Записывает в OutGeometryCollection.BoneColor[0] значение FLinearColor::White
214 Записывает в OutGeometryCollection.FaceStart[0] значение 0
215 Записывает в OutGeometryCollection.FaceCount[0] значение TriangleCount
216 Записывает в OutGeometryCollection.VertexStart[0] значение 0
217 Записывает в OutGeometryCollection.VertexCount[0] значение VertexCount
219 Вызывает OutGeometryCollection.Visible.Fill(true)
220 Вызывает OutGeometryCollection.BoneMap.Fill(0)
221 Вызывает OutGeometryCollection.TangentU.Fill(FVector3f::ForwardVector)
222 Вызывает OutGeometryCollection.TangentV.Fill(FVector3f::RightVector)
223 Вызывает OutGeometryCollection.Color.Fill(FLinearColor::White)
225 Объявляет — int32 SectionIndex = 0;
226 Перебор — for (auto Section : Sections)
228   Объявляет — TManagedArray<FGeometryCollectionSection>& GeometrySections = OutGeometryCollection.Sections;
230   Записывает в GeometrySections[SectionIndex].MaterialID значение Section.MaterialID
231   Записывает в GeometrySections[SectionIndex].FirstIndex значение Section.FirstIndex
232   Записывает в GeometrySections[SectionIndex].NumTriangles значение Section.NumTriangles
233   Записывает в GeometrySections[SectionIndex].MinVertexIndex значение Section.MinVertexIndex
234   Записывает в GeometrySections[SectionIndex].MaxVertexIndex значение Section.MaxVertexIndex
236   Операция — SectionIndex++
239 Вызывает OutGeometryCollection.UpdateBoundingBox()
```

<a id="sym-311390"></a>

## FPVMeshBuilder::GenerateGeometryCollection::__anon828f04c30102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 141 · function

```
FPVMeshBuilder::GenerateGeometryCollection::__anon828f04c30102(const FLocalDynamicMeshData& A, const FLocalDynamicMeshData& B)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — []
142 Возвращает A.MaterialID > B.MaterialID
```

<a id="sym-311391"></a>

## FPVMeshBuilder::AddPointsToSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 242 · function

```
void FPVMeshBuilder::AddPointsToSkeleton(FManagedArrayCollection & OutCollection,int32 SkeletonResolution)
```

AST · строки 242–335

```
244 Объявляет — PV::Facades::FBranchFacade BranchFacade(OutCollection);
245 Объявляет — PV::Facades::FPointFacade PointFacade(OutCollection);
247 Объявляет — const int32 NumOfBranches = BranchFacade.GetElementCount();
248 Объявляет — const int32 NumOfPoints = PointFacade.GetElementCount();
250 Объявляет — int32 LongestBranchIndex = -1;
251 Объявляет — float LongestBranchLength = TNumericLimits<float>::Lowest();
252 Объявляет — TMap<int32, TArray<int32>> BranchIndexToBranchPoints;
253 Вызывает BranchIndexToBranchPoints.Reserve(NumOfPoints)
255 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumOfBranches; BranchIndex++)
257   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
258   Объявляет — TArray<int32> SortedPointIndices = BranchPoints;
259   Вызывает SortedPointIndices.Sort([&PointFacade](const int32& A, const int32& B) { return PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B); })
263   Вызывает BranchIndexToBranchPoints.Add(BranchIndex, SortedPointIndices)
265   Если (BranchPoints.Num() < 2)
266     Операция — [[unlikely]] { continue; }
271   Объявляет — const float BranchLength = PointFacade.GetLengthFromRoot(SortedPointIndices.Last()) - PointFacade.GetLengthFromRoot(SortedPointIndices[0]);
272   Если (BranchLength > LongestBranchLength)
274     Записывает в LongestBranchLength значение BranchLength
275     Записывает в LongestBranchIndex значение BranchIndex
279 Если (LongestBranchIndex == -1)
281   Завершает вызов без значения
284 Объявляет — const float DivisionUnitLength = LongestBranchLength / (10.0f * static_cast<float>(SkeletonResolution));
286 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumOfBranches; BranchIndex++)
288   Объявляет — const TArray<int32>& BranchPoints = BranchIndexToBranchPoints[BranchIndex];
289   Объявляет — TArray<int32> BranchPointsUpdated(BranchPoints);
290   Если (BranchPoints.Num() < 2)
291     Операция — [[unlikely]] { continue; }
296   Цикл — for (int32 i = 0; i < BranchPoints.Num() - 1; i++)
298     Объявляет — const int32 CurrentPointIndex = BranchPoints[i];
299     Объявляет — const int32 NextPointIndex = BranchPoints[i + 1];
300     Объявляет — const int32 CurrentPointBudNumber = PointFacade.GetBudNumber(CurrentPointIndex);
302     Объявляет — const float DistanceBetweenPoints = PointFacade.GetLengthFromRoot(NextPointIndex) - PointFacade.GetLengthFromRoot(CurrentPointIndex);
303     Объявляет — const int32 NumOfSections = FMath::RoundToInt32(DistanceBetweenPoints / DivisionUnitLength);
305     Если (NumOfSections <= 1)
306       Операция — [[unlikely]] { continue; }
311     Объявляет — const float SectionLength = DistanceBetweenPoints / NumOfSections;
312     Объявляет — const int32 NumberOfPointsToAdd = NumOfSections - 1;
314     Цикл — for (int32 j = 0; j < NumberOfPointsToAdd; j++)
316       Объявляет — const float Alpha = (SectionLength * (j + 1)) / DistanceBetweenPoints;
317       Объявляет — const int32 NewPointIndex = PV::Utilities::AddInterpolatedPointToCollection( OutCollection, BranchIndex, CurrentPointIndex, NextPointIndex, Alpha, CurrentPointBudNumber);
325       Вызывает BranchPointsUpdated.Add(NewPointIndex)
329   Вызывает BranchPointsUpdated.Sort([&PointFacade](const int32& A, const int32& B) { return PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B); })
333   Вызывает BranchFacade.SetPoints(BranchIndex, MoveTemp(BranchPointsUpdated))
```

<a id="sym-311392"></a>

## FPVMeshBuilder::AddPointsToSkeleton::__anon828f04c30202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 260 · function

```
FPVMeshBuilder::AddPointsToSkeleton::__anon828f04c30202(const int32& A, const int32& B)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [&PointFacade]
261 Возвращает PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B)
```

<a id="sym-311393"></a>

## FPVMeshBuilder::AddPointsToSkeleton::__anon828f04c30302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 330 · function

```
FPVMeshBuilder::AddPointsToSkeleton::__anon828f04c30302(const int32& A, const int32& B)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [&PointFacade]
331 Возвращает PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B)
```

<a id="sym-311394"></a>

## FPVMeshBuilder::ApplyNoiseToSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 337 · function

```
void FPVMeshBuilder::ApplyNoiseToSkeleton(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

AST · строки 337–680

```
339 Если (MeshBuilderParams.SkeletonShaping.Entries.IsEmpty())
341   Завершает вызов без значения
344 Объявляет — const PV::FBranchPointsAttributeConstView BranchPointsAttr = PV::FBranchPointsAttribute::FindAttribute(OutCollection);
345 Объявляет — const PV::FBranchParentsAttributeConstView BranchParentsAttr = PV::FBranchParentsAttribute::FindAttribute(OutCollection);
346 Объявляет — const PV::FBranchParentNumberAttributeView BranchParentNumberAttr = PV::FBranchParentNumberAttribute::FindAttribute(OutCollection);
347 Объявляет — const PV::FBranchNumberAttributeConstView BranchNumbersAttr = PV::FBranchNumberAttribute::FindAttribute(OutCollection);
348 Объявляет — const PV::FBranchHierarchyNumberAttributeConstView BranchHierarchyNumbersAttr = PV::FBranchHierarchyNumberAttribute::FindAttribute(OutCollection);
349 Объявляет — PV::FPointPositionAttributeView PointPositionsAttr = PV::FPointPositionAttribute::FindAttribute(OutCollection);
351 Если (!BranchPointsAttr.IsValid() || !BranchParentsAttr.IsValid() || !BranchNumbersAttr.IsValid() || !BranchHierarchyNumbersAttr.IsValid() || !PointPositionsAttr.IsValid() || !BranchParentNumberAttr.IsValid())
354   Завершает вызов без значения
357 Объявляет — const int32 NumBranches = BranchPointsAttr.Num();
358 Объявляет — const int32 TotalPoints = PointPositionsAttr.Num();
359 Если (NumBranches == 0 || TotalPoints == 0)
361   Завершает вызов без значения
367 Объявляет — TArray<FPVSkeletonShapingEntry> SortedEntries = MeshBuilderParams.SkeletonShaping.Entries;
368 Вызывает SortedEntries.Sort([](const FPVSkeletonShapingEntry& A, const FPVSkeletonShapingEntry& B) { return A.Generation < B.Generation; })
381 Объявляет — auto FindEntryForGeneration = [&SortedEntries](const int32 BranchGen) -> const FPVSkeletonShapingEntry* { const FPVSkeletonShapingEntry* BestFallback = nullptr; for (const FPVSkeletonShapingEntry& Entry : SortedEntries) { if (Entry.Generation > BranchGen) { break; // Entries are sorted; nothing further can match. } if (Entry.Generation == BranchGen) { return &Entry; // Exact match — highest possible priority. } // Entry.Generation < BranchGen if (Entry.bImpactRemainingGenerations) { BestFallback = &Entry; // Overwrite each time; last one is highest gen. } } return BestFallback; };
410 Объявляет — TArray<FVector3f> Displacements;
411 Вызывает Displacements.SetNumZeroed(TotalPoints)
426 Объявляет — TSet<int32> FusedAttachmentPoints;
427 Вызывает FusedAttachmentPoints.Reserve(NumBranches)
429 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumBranches; ++BranchIndex)
431   Объявляет — const int32 ParentBranchIndex = PV::PlantTraversalHelper::GetBranchParentIndex(BranchParentNumberAttr, BranchNumbersAttr, BranchIndex);
432   Если (ParentBranchIndex == INDEX_NONE)
434     Переходит к следующей итерации — continue;
436   Объявляет — const TArray<int32>& ChildBranchPoints = BranchPointsAttr[BranchIndex];
437   Если (ChildBranchPoints.IsEmpty())
439     Переходит к следующей итерации — continue;
441   Если (BranchPointsAttr[ParentBranchIndex].Contains(ChildBranchPoints[0]))
443     Вызывает FusedAttachmentPoints.Add(ChildBranchPoints[0])
447 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumBranches; ++BranchIndex)
451   Объявляет — const int32 BranchGen = BranchHierarchyNumbersAttr[BranchIndex];
452   Объявляет — const FPVSkeletonShapingEntry* Entry = FindEntryForGeneration(BranchGen);
453   Если (!Entry)
455     Переходит к следующей итерации — continue;
458   Объявляет — const TArray<int32>& BranchPoints = BranchPointsAttr[BranchIndex];
459   Объявляет — const int32 NumPoints = BranchPoints.Num();
460   Если (NumPoints < 2)
462     Переходит к следующей итерации — continue;
465   Объявляет — const float Strength = Entry->NoiseStrength;
466   Объявляет — const float Frequency = Entry->NoiseFrequency;
467   Объявляет — const float SeedScale = static_cast<float>(Entry->NoiseSeed);
468   Объявляет — const FVector SeedOffset(SeedScale * 127.1f, SeedScale * 311.7f, SeedScale * 74.7f);
473   Объявляет — TArray<FVector3f> OrigPos;
474   Вызывает OrigPos.Reserve(NumPoints)
475   Цикл — for (int32 i = 0; i < NumPoints; ++i)
477     Вызывает OrigPos.Add(PointPositionsAttr[BranchPoints[i]])
486   Объявляет — const bool bHasParentBranch = (PV::PlantTraversalHelper::GetBranchParentIndex(BranchParentNumberAttr, BranchNumbersAttr, BranchIndex) != INDEX_NONE);
487   Объявляет — const int32 NoiseStartIndex = bHasParentBranch ? 1 : 0;
489   Цикл — for (int32 i = NoiseStartIndex; i < NumPoints; ++i)
493     Объявляет — const FVector SamplePos = FVector(OrigPos[i]) * Frequency + SeedOffset;
494     Объявляет — FVector3f NoiseVec( static_cast<float>(FMath::PerlinNoise3D(SamplePos)), static_cast<float>(FMath::PerlinNoise3D(FVector(SamplePos.Y + 31.41, SamplePos.Z + 159.27, SamplePos.X + 26.53))), static_cast<float>(FMath::PerlinNoise3D(FVector(SamplePos.Z + 271.83, SamplePos.X + 182.84, SamplePos.Y + 14.14))) );
501     Объявляет — FVector3f Tangent;
502     Если (i > 0 && i < NumPoints - 1)
504       Записывает в Tangent значение (OrigPos[i + 1] - OrigPos[i - 1]).GetSafeNormal()
506     Иначе
506       Если (i == NumPoints - 1)
508         Записывает в Tangent значение (OrigPos[i] - OrigPos[i - 1]).GetSafeNormal()
510       Иначе
512         Записывает в Tangent значение (OrigPos[i + 1] - OrigPos[i]).GetSafeNormal()
518     Если (!Tangent.IsNearlyZero())
520       Обновляет NoiseVec операцией -= с Tangent * FVector3f::DotProduct(NoiseVec, Tangent)
523     Записывает в Displacements[BranchPoints[i]] значение NoiseVec * Strength
537 Объявляет — TArray<int32> HierarchySortedBranches;
538 Вызывает HierarchySortedBranches.Reserve(NumBranches)
539 Цикл — for (int32 Index = 0; Index < NumBranches; ++Index)
541   Вызывает HierarchySortedBranches.Add(Index)
543 Вызывает HierarchySortedBranches.Sort([&BranchParentsAttr](int32 Index1, int32 Index2) { const int32 Index1Hierarchy = BranchParentsAttr[Index1].Num(); const int32 Index2Hierarchy = BranchParentsAttr[Index2].Num(); if (Index1Hierarchy == Index2Hierarchy) { return Index1 < Index2; } return Index1Hierarchy < Index2Hierarchy; })
554 Перебор — for (const int32 BranchIndex : HierarchySortedBranches)
556   Объявляет — const int32 ParentBranchIndex = PV::PlantTraversalHelper::GetBranchParentIndex(BranchParentNumberAttr, BranchNumbersAttr, BranchIndex);
557   Если (ParentBranchIndex == INDEX_NONE)
559     Переходит к следующей итерации — continue;
562   Объявляет — const TArray<int32>& ChildPoints = BranchPointsAttr[BranchIndex];
563   Если (ChildPoints.Num() == 0)
565     Переходит к следующей итерации — continue;
568   Объявляет — const TArray<int32>& ParentPoints = BranchPointsAttr[ParentBranchIndex];
569   Если (ParentPoints.Num() == 0)
571     Переходит к следующей итерации — continue;
574   Объявляет — const int32 ChildFirstPoint = ChildPoints[0];
575   Объявляет — const FVector3f ChildFirstPos = PointPositionsAttr[ChildFirstPoint];
579   Объявляет — const int32* ClosestParentPoint = Algo::MinElement(ParentPoints, [&ChildFirstPos, &PointPositionsAttr](const int32 A, const int32 B) { return FVector3f::DistSquared(PointPositionsAttr[A], ChildFirstPos) < FVector3f::DistSquared(PointPositionsAttr[B], ChildFirstPos); });
586   Если (ClosestParentPoint)
590     Записывает в Displacements[ChildFirstPoint] значение Displacements[*ClosestParentPoint]
595 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumBranches; ++BranchIndex)
597   Объявляет — const TArray<int32>& BranchPoints = BranchPointsAttr[BranchIndex];
598   Объявляет — const int32 NumPoints = BranchPoints.Num();
599   Если (NumPoints < 2)
601     Переходит к следующей итерации — continue;
610   Объявляет — const bool bFirstPointFused = (PV::PlantTraversalHelper::GetBranchParentIndex(BranchParentNumberAttr, BranchNumbersAttr, BranchIndex) != INDEX_NONE) && FusedAttachmentPoints.Contains(BranchPoints[0]);
612   Объявляет — const int32 ApplyStartIndex = bFirstPointFused ? 1 : 0;
614   Цикл — for (int32 i = ApplyStartIndex; i < NumPoints; ++i)
616     Объявляет — const int32 PointIndex = BranchPoints[i];
617     Записывает в PointPositionsAttr[PointIndex] значение PointPositionsAttr[PointIndex] + Displacements[PointIndex]
628 Объявляет — PV::Facades::FBranchFacade BranchFacade(OutCollection);
630 Объявляет — TArray<int32> BranchIndices;
631 Вызывает BranchFacade.GetSortedBranchIndicesByHierarchy(BranchIndices)
632 Перебор — for (int32 BranchIndex : BranchIndices)
634   Объявляет — const int32 BranchGen = BranchHierarchyNumbersAttr[BranchIndex];
635   Объявляет — const FPVSkeletonShapingEntry* Entry = FindEntryForGeneration(BranchGen);
636   Если (!Entry || Entry->Smoothness <= 0.0f)
638     Переходит к следующей итерации — continue;
641   Объявляет — const TArray<int32>& BranchPoints = BranchPointsAttr[BranchIndex];
642   Объявляет — const int32 NumPoints = BranchPoints.Num();
645   Если (NumPoints < 3)
647     Переходит к следующей итерации — continue;
651   Объявляет — const int32 SmoothIterations = FMath::Max(1, FMath::RoundToInt(Entry->Smoothness * 10.0f));
654   Объявляет — TArray<FVector3f> BranchPositions;
655   Вызывает BranchPositions.SetNum(NumPoints)
656   Цикл — for (int32 i = 0; i < NumPoints; ++i)
658     Записывает в BranchPositions[i] значение PointPositionsAttr[BranchPoints[i]]
660   Объявляет — TArray<FVector3f> TempPositions = BranchPositions;
662   Цикл — for (int32 Iter = 0; Iter < SmoothIterations; ++Iter)
667     Цикл — for (int32 i = 1; i < NumPoints - 1; ++i)
669       Записывает в TempPositions[i] значение (BranchPositions[i - 1] + BranchPositions[i] + BranchPositions[i + 1]) / 3.0f
671     Вызывает Swap(BranchPositions, TempPositions)
675   Цикл — for (int32 i = 1; i < NumPoints - 1; ++i)
677     Записывает в PointPositionsAttr[BranchPoints[i]] значение BranchPositions[i]
```

<a id="sym-311395"></a>

## FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 369 · function

```
FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30402(const FPVSkeletonShapingEntry& A, const FPVSkeletonShapingEntry& B)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — []
370 Возвращает A.Generation < B.Generation
```

<a id="sym-311396"></a>

## FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 382 · function

```
const FPVSkeletonShapingEntry * FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30502(const int32 BranchGen)
```

Лямбда AST · строки 382–401

```
381 Захват лямбды — [&SortedEntries]
383 Объявляет — const FPVSkeletonShapingEntry* BestFallback = nullptr;
384 Перебор — for (const FPVSkeletonShapingEntry& Entry : SortedEntries)
386   Если (Entry.Generation > BranchGen)
388     Выходит из ближайшего цикла или switch — break;
390   Если (Entry.Generation == BranchGen)
392     Возвращает &Entry
395   Если (Entry.bImpactRemainingGenerations)
397     Записывает в BestFallback значение &Entry
400 Возвращает BestFallback
```

<a id="sym-311397"></a>

## FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 544 · function

```
FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30602(int32 Index1, int32 Index2)
```

Лямбда AST · строки 544–552

```
543 Захват лямбды — [&BranchParentsAttr]
545 Объявляет — const int32 Index1Hierarchy = BranchParentsAttr[Index1].Num();
546 Объявляет — const int32 Index2Hierarchy = BranchParentsAttr[Index2].Num();
547 Если (Index1Hierarchy == Index2Hierarchy)
549   Возвращает Index1 < Index2
551 Возвращает Index1Hierarchy < Index2Hierarchy
```

<a id="sym-311398"></a>

## FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 581 · function

```
FPVMeshBuilder::ApplyNoiseToSkeleton::__anon828f04c30702(const int32 A, const int32 B)
```

Лямбда AST · строки 581–584

```
580 Захват лямбды — [&ChildFirstPos, &PointPositionsAttr]
582 Возвращает FVector3f::DistSquared(PointPositionsAttr[A], ChildFirstPos) < FVector3f::DistSquared(PointPositionsAttr[B], ChildFirstPos)
```

<a id="sym-311399"></a>

## FPVMeshBuilder::GenerateDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 682 · function

```
void FPVMeshBuilder::GenerateDynamicMesh(FManagedArrayCollection & Collection,const FManagedArrayCollection & InPlantProfileCollection,const FPVMeshBuilderParams & MeshBuilderParams,TObjectPtr<UDynamicMesh> & OutMesh)
```

AST · строки 682–704

```
685 Объявляет — TArray<FLocalDynamicMeshData> MeshesDataCollection;
686 Вызывает GetLocalDynamicMeshData(Collection, InPlantProfileCollection, MeshBuilderParams, MeshesDataCollection)
688 Объявляет — uint32 VertexCount = 0;
689 Объявляет — uint32 TriangleCount = 0;
690 Перебор — for (auto [Vertices, Triangles , MaterialID] : MeshesDataCollection)
692   Обновляет VertexCount операцией += с Vertices.Num()
693   Обновляет TriangleCount операцией += с Triangles.Num()
696 Вызывает OutMesh->InitializeMesh()
697 Вызывает OutMesh->EditMesh([&](UE::Geometry::FDynamicMesh3& InternalMesh) { FPVMeshGenerator Generator(VertexCount, TriangleCount, &MeshesDataCollection); Generator.Generate(); InternalMesh.Copy(&Generator); }, EDynamicMeshChangeType::MeshChange)
```

<a id="sym-311400"></a>

## FPVMeshBuilder::GenerateDynamicMesh::__anon828f04c30802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 698 · function

```
FPVMeshBuilder::GenerateDynamicMesh::__anon828f04c30802(UE::Geometry::FDynamicMesh3& InternalMesh)
```

Лямбда AST · строки 698–702

```
697 Захват лямбды — [&]
699 Объявляет — FPVMeshGenerator Generator(VertexCount, TriangleCount, &MeshesDataCollection);
700 Вызывает Generator.Generate()
701 Вызывает InternalMesh.Copy(&Generator)
```

<a id="sym-311401"></a>

## FPVMeshBuilder::CollectHardPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 706 · function

```
TSet<int32> FPVMeshBuilder::CollectHardPoints(const PV::Facades::FBranchFacade & BranchFacade,const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FPlantFacade & PlantFacade,PV::FPointNjordPixelIndexAttributeConstView NjordPixelIndexAttribute)
```

AST · строки 706–779

```
709 Объявляет — TSet<int32> HardPoints;
710 Объявляет — TSet<int32> BranchSourceBudNumbers;
711 Вызывает BranchSourceBudNumbers.Reserve(BranchFacade.GetElementCount())
712 Объявляет — TSet<int32> BranchSourcePointIndices;
713 Вызывает BranchSourcePointIndices.Reserve(BranchFacade.GetElementCount())
715 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
717   Объявляет — const int32 SourceBudNumber = BranchFacade.GetBranchSourceBudNumber(BranchIndex);
718   Вызывает BranchSourceBudNumbers.Add(SourceBudNumber)
720   Объявляет — const int32 ParentBranchIndex = BranchFacade.GetParentBranchIndex(BranchIndex);
722   Если (const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex); ParentBranchIndex != INDEX_NONE && BranchPoints.Num() > 0)
726     Объявляет — const FVector3f FirstPointPosition = PointFacade.GetPosition(BranchPoints[0]);
727     Объявляет — const TArray<int32>& ParentBranchPoints = BranchFacade.GetPoints(ParentBranchIndex);
728     Объявляет — const int32* Closest = Algo::MinElement(ParentBranchPoints, [FirstPointPosition, PointFacade](const int32& PointIndexA, const int32& PointIndexB) { return FVector3f::Dist(PointFacade.GetPosition(PointIndexA), FirstPointPosition) < FVector3f::Dist(PointFacade.GetPosition(PointIndexB), FirstPointPosition); });
734     Объявляет — const int32 ClosestPointIndex = Closest ? *Closest : INDEX_NONE;
738     Если (ClosestPointIndex != INDEX_NONE)
740       Вызывает BranchSourcePointIndices.Add(ClosestPointIndex)
745 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
747   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
748   Если (BranchPoints.Num() == 0)
750     Переходит к следующей итерации — continue;
753   Объявляет — const int32 LastPointIndex = BranchPoints.Last();
754   Объявляет — const int32 FirstPointIndex = BranchPoints[0];
756   Цикл — for (int32 i = 0; i < BranchPoints.Num(); ++i)
758     Объявляет — const int32 PointIndex = BranchPoints[i];
759     Объявляет — const int32 PointBudNumber = PointFacade.GetBudNumber(PointIndex);
760     Объявляет — const float NjordPixelIndex = NjordPixelIndexAttribute[PointIndex];
762     Объявляет — bool bIsSeedPoint = PlantFacade.IsTrunkIndex(BranchIndex) && PointIndex == FirstPointIndex;
763     Объявляет — bool bIsBranchJoint = ((NjordPixelIndex == FMath::FloorToFloat(NjordPixelIndex)) && BranchSourceBudNumbers.Contains(PointBudNumber)) || BranchSourcePointIndices.Contains(PointIndex);
767     Если (PointIndex == FirstPointIndex || PointIndex == LastPointIndex || bIsSeedPoint || bIsBranchJoint )
773       Вызывает HardPoints.Add(PointIndex)
778 Возвращает HardPoints
```

<a id="sym-311402"></a>

## FPVMeshBuilder::CollectHardPoints::__anon828f04c30902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 730 · function

```
FPVMeshBuilder::CollectHardPoints::__anon828f04c30902(const int32& PointIndexA, const int32& PointIndexB)
```

Лямбда AST · строки 730–733

```
729 Захват лямбды — [FirstPointPosition, PointFacade]
731 Возвращает FVector3f::Dist(PointFacade.GetPosition(PointIndexA), FirstPointPosition) < FVector3f::Dist(PointFacade.GetPosition(PointIndexB), FirstPointPosition)
```

<a id="sym-311403"></a>

## FPVMeshBuilder::ComputePointGradients

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 781 · function

```
TSet<int32> FPVMeshBuilder::ComputePointGradients(PV::FPointHullGradientAttributeConstView HullGradientAttribute,PV::FPointMainTrunkGradientAttributeConstView MainTrunkGradientAttribute,PV::FPointGroundGradientAttributeConstView GroundGradientAttribute,PV::FPointScaleGradientAttributeConstView ScaleGradientAttribute,const FPVMeshBuilderParams & MeshBuilderParams,const TSet<int32> & HardPoints,const float MaxPointScale,TArray<float> & OutMeshDivisionsGradients,TArray<float> & OutDeltaModifiers)
```

AST · строки 781–864

```
789 Объявляет — TSet<int32> PointsToRemove;
790 Вызывает OutMeshDivisionsGradients.Reserve(HullGradientAttribute.Num())
791 Вызывает OutDeltaModifiers.Reserve(HullGradientAttribute.Num())
793 Цикл — for (int32 PointIndex = 0; PointIndex < HullGradientAttribute.Num(); ++PointIndex)
795   Объявляет — const float HullGradient = HullGradientAttribute[PointIndex];
796   Объявляет — const float MainTrunkGradient = MainTrunkGradientAttribute[PointIndex];
797   Объявляет — const float GroundGradient = GroundGradientAttribute[PointIndex];
798   Объявляет — const float ScaleGradient = ScaleGradientAttribute[PointIndex];
801   Объявляет — const float PointHullGradient = MeshBuilderParams.MeshDetails.HullRetentionGradient.GetRichCurveConst()->Eval(1.0f - HullGradient) * MeshBuilderParams.MeshDetails.HullRetention;
804   Объявляет — const float PointMainTrunkGradient = MeshBuilderParams.MeshDetails.MainTrunkRetentionGradient.GetRichCurveConst()->Eval(1.0f - MainTrunkGradient) * MeshBuilderParams.MeshDetails.MainTrunkRetention;
807   Объявляет — const float PointGroundGradient = MeshBuilderParams.MeshDetails.GroundRetentionGradient.GetRichCurveConst()->Eval(1.0f - GroundGradient) * MeshBuilderParams.MeshDetails.GroundRetention;
810   Объявляет — const float ScaleRemovalGradient = (ScaleGradient + PointHullGradient + PointMainTrunkGradient + PointGroundGradient) * MaxPointScale / 100.0f;
814   Объявляет — const float DivisionsScaleGradient = MeshBuilderParams.MeshDetails.ScaleRetentionGradient.GetRichCurveConst()->Eval(1.0f - ScaleGradient);
815   Объявляет — const float DivisionsHullGradient = MeshBuilderParams.MeshDetails.HullRetentionGradient.GetRichCurveConst()->Eval(1.0f - HullGradient);
816   Объявляет — const float DivisionsMainTrunkGradient = MeshBuilderParams.MeshDetails.MainTrunkRetentionGradient.GetRichCurveConst()->Eval(1.0f - MainTrunkGradient);
817   Объявляет — const float DivisionsGroundGradient = MeshBuilderParams.MeshDetails.GroundRetentionGradient.GetRichCurveConst()->Eval(1.0f - GroundGradient);
819   Объявляет — const float InterpolatedHullGradient = FMath::GetMappedRangeValueClamped( FVector2f(0.0f, 1.0f), FVector2f(DivisionsHullGradient, 1.0f), 1.0f - MeshBuilderParams.MeshDetails.HullRetention);
823   Объявляет — const float InterpolatedMainTrunkGradient = FMath::GetMappedRangeValueClamped( FVector2f(0.0f, 1.0f), FVector2f(DivisionsMainTrunkGradient, 1.0f), 1.0f - MeshBuilderParams.MeshDetails.MainTrunkRetention);
827   Объявляет — const float InterpolatedGroundGradient = FMath::GetMappedRangeValueClamped( FVector2f(0.0f, 1.0f), FVector2f(DivisionsGroundGradient, 1.0f), 1.0f - MeshBuilderParams.MeshDetails.GroundRetention);
832   Объявляет — const float MeshDivisionsGradient = DivisionsScaleGradient * InterpolatedHullGradient * InterpolatedMainTrunkGradient * InterpolatedGroundGradient;
834   Вызывает OutMeshDivisionsGradients.Add(MeshDivisionsGradient)
837   Объявляет — const float SegmentScaleGradient = MeshBuilderParams.MeshDetails.ScaleRetentionGradient.GetRichCurveConst()->Eval(1.0f - ScaleGradient);
838   Объявляет — const float SegmentHullGradient = MeshBuilderParams.MeshDetails.HullRetentionGradient.GetRichCurveConst()->Eval(1.0f - HullGradient);
839   Объявляет — const float SegmentMainTrunkGradient = MeshBuilderParams.MeshDetails.MainTrunkRetentionGradient.GetRichCurveConst()->Eval(1.0f - MainTrunkGradient);
840   Объявляет — const float SegmentGroundGradient = MeshBuilderParams.MeshDetails.GroundRetentionGradient.GetRichCurveConst()->Eval(1.0f - GroundGradient);
842   Объявляет — const float DeltaModifierGradient = (SegmentScaleGradient * MeshBuilderParams.MeshDetails.ScaleRetention) + (SegmentHullGradient * MeshBuilderParams.MeshDetails.HullRetention) + (SegmentMainTrunkGradient * MeshBuilderParams.MeshDetails.MainTrunkRetention) + (SegmentGroundGradient * MeshBuilderParams.MeshDetails.GroundRetention);
849   Если (!HardPoints.Contains(PointIndex) && MeshBuilderParams.MeshDetails.PointRemoval > 0.0f && ScaleRemovalGradient < MeshBuilderParams.MeshDetails.PointRemoval)
851     Вызывает PointsToRemove.Add(PointIndex)
855   Объявляет — float DeltaModifier = 1.0f;
856   Если (!HardPoints.Contains(PointIndex))
858     Записывает в DeltaModifier значение MeshBuilderParams.MeshDetails.SegmentRetentionImpact * DeltaModifierGradient
860   Вызывает OutDeltaModifiers.Add(DeltaModifier)
863 Возвращает PointsToRemove
```

<a id="sym-311404"></a>

## FPVMeshBuilder::GetMaxDeltaBetweenHardPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 866 · function

```
float FPVMeshBuilder::GetMaxDeltaBetweenHardPoints(const PV::Facades::FBranchFacade & BranchFacade,const PV::Facades::FPointFacade & PointFacade,const TSet<int32> & HardPoints)
```

AST · строки 866–915

```
869 Объявляет — float MaxDeltaBetweenHardPoints = 0.0f;
871 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
873   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
875   Если (BranchPoints.Num() < 2)
877     Переходит к следующей итерации — continue;
880   Объявляет — TArray<int32> IndicesOfHardPointsForBranch;
881   Вызывает IndicesOfHardPointsForBranch.Add(0)
883   Цикл — for (int32 Idx = 1; Idx < BranchPoints.Num() - 1; ++Idx)
885     Если (HardPoints.Contains(BranchPoints[Idx]))
887       Вызывает IndicesOfHardPointsForBranch.Add(Idx)
891   Вызывает IndicesOfHardPointsForBranch.Add(BranchPoints.Num() - 1)
893   Цикл — for (int32 Idx = 0; Idx < IndicesOfHardPointsForBranch.Num() - 1; ++Idx)
895     Объявляет — const int32 Pt0Index = BranchPoints[IndicesOfHardPointsForBranch[Idx]];
896     Объявляет — const int32 Pt2Index = BranchPoints[IndicesOfHardPointsForBranch[Idx + 1]];
897     Объявляет — const FVector Pt0Position = FVector(PointFacade.GetPosition(Pt0Index));
898     Объявляет — const FVector Pt2Position = FVector(PointFacade.GetPosition(Pt2Index));
900     Цикл — for (int32 k = IndicesOfHardPointsForBranch[Idx]; k < IndicesOfHardPointsForBranch[Idx + 1]; ++k)
902       Объявляет — const int32 Pt1Index = BranchPoints[k];
903       Объявляет — const FVector Pt1Position = FVector(PointFacade.GetPosition(Pt1Index));
905       Если (const float Delta = FMath::PointDistToLine(Pt1Position, Pt2Position - Pt0Position, Pt0Position); Delta > MaxDeltaBetweenHardPoints)
908         Записывает в MaxDeltaBetweenHardPoints значение Delta
914 Возвращает MaxDeltaBetweenHardPoints
```

<a id="sym-311405"></a>

## FPVMeshBuilder::PerformPathSimplification

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 917 · function

```
void FPVMeshBuilder::PerformPathSimplification(const PV::Facades::FBranchFacade & BranchFacade,const PV::Facades::FPointFacade & PointFacade,const FPVMeshBuilderParams & MeshBuilderParams,const float MaxPointScale,const TSet<int32> & HardPoints,const TArray<float> & DeltaModifiers,TSet<int32> & InOutPointsToRemove)
```

AST · строки 917–1021

```
922 Объявляет — const int32 Iterations = MeshBuilderParams.MeshDetails.Accuracy;
924 Объявляет — const float Epsilon = FMath::Pow(MeshBuilderParams.MeshDetails.SegmentReduction, 2) / static_cast<float>(Iterations);
925 Объявляет — const float MaxDeltaBetweenHardPoints = GetMaxDeltaBetweenHardPoints(BranchFacade, PointFacade, HardPoints);
927 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
929   Объявляет — TArray<int32> BranchPoints = BranchFacade.GetPoints(BranchIndex).FilterByPredicate( [&InOutPointsToRemove](const int32 PointIndex) { return !InOutPointsToRemove.Contains(PointIndex); });
935   Цикл — for (int32 j = 0; j < Iterations; ++j)
937     Объявляет — const float IterationEpsilon = Epsilon * (j + 1);
938     Цикл — for (int32 i = 1; i < BranchPoints.Num() - 1; ++i)
940       Объявляет — const int32 Pt0Index = BranchPoints[i - 1], Pt1Index = BranchPoints[i], Pt2Index = BranchPoints[i + 1];
943       Объявляет — const FVector Pt0Position = FVector(PointFacade.GetPosition(Pt0Index)), Pt1Position = FVector(PointFacade.GetPosition(Pt1Index)), Pt2Position = FVector(PointFacade.GetPosition(Pt2Index));
946       Объявляет — const float DeltaModifier = DeltaModifiers[Pt1Index];
947       Объявляет — const float Delta = FMath::PointDistToLine(Pt1Position, Pt2Position - Pt0Position, Pt0Position);
949       Объявляет — const float NormalizedDelta = FMath::GetMappedRangeValueClamped( FVector2f(0.0f, MaxDeltaBetweenHardPoints), FVector2f(0.0f, 1.0f), Delta);
954       Если (NormalizedDelta + DeltaModifier < IterationEpsilon && !HardPoints.Contains(Pt1Index))
956         Вызывает InOutPointsToRemove.Add(Pt1Index)
957         Вызывает BranchPoints.Remove(Pt1Index)
958         Операция — i--
964   Записывает в BranchPoints значение BranchFacade.GetPoints(BranchIndex)
965   Если (BranchPoints.Num() == 0)
967     Завершает вызов без значения
970   Объявляет — FVector3f PreviousPointPosition = PointFacade.GetPosition(BranchPoints[0]);
971   Объявляет — float TravelDistance = 0.0f;
973   Цикл — for (int32 i = 0; i < BranchPoints.Num(); ++i)
975     Объявляет — const int32 CurrentPointIndex = BranchPoints[i];
976     Объявляет — FVector3f CurrentPointPosition = PointFacade.GetPosition(CurrentPointIndex);
977     Объявляет — const float Distance = FVector3f::Distance(PreviousPointPosition, CurrentPointPosition) / 100.0f;
979     Если (InOutPointsToRemove.Contains(CurrentPointIndex))
981       Обновляет TravelDistance операцией += с Distance
983     Иначе
985       Записывает в TravelDistance значение 0.0f
988     Если (TravelDistance > MeshBuilderParams.MeshDetails.LongestSegmentLength)
990       Вызывает InOutPointsToRemove.Remove(CurrentPointIndex)
991       Записывает в TravelDistance значение 0.0f
994     Записывает в PreviousPointPosition значение CurrentPointPosition
998   Записывает в BranchPoints значение BranchFacade.GetPoints(BranchIndex).FilterByPredicate( [&InOutPointsToRemove](const int32 PointIndex) { return !InOutPointsToRemove.Contains(PointIndex); })
1003   Записывает в PreviousPointPosition значение PointFacade.GetPosition(BranchPoints[0])
1005   Цикл — for (int32 i = 0; i < BranchPoints.Num(); ++i)
1007     Объявляет — const int32 CurrentPointIndex = BranchPoints[i];
1008     Объявляет — FVector3f CurrentPointPosition = PointFacade.GetPosition(CurrentPointIndex);
1009     Объявляет — const float Distance = FVector3f::Distance(PreviousPointPosition, CurrentPointPosition) / 100.0f;
1011     Если (Distance < MeshBuilderParams.MeshDetails.ShortestSegmentLength && !HardPoints.Contains(CurrentPointIndex))
1013       Вызывает InOutPointsToRemove.Add(CurrentPointIndex)
1015     Иначе
1017       Записывает в PreviousPointPosition значение CurrentPointPosition
```

<a id="sym-311406"></a>

## FPVMeshBuilder::PerformPathSimplification::__anon828f04c30a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 931 · function

```
FPVMeshBuilder::PerformPathSimplification::__anon828f04c30a02(const int32 PointIndex)
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — [&InOutPointsToRemove]
932 Возвращает !InOutPointsToRemove.Contains(PointIndex)
```

<a id="sym-311407"></a>

## FPVMeshBuilder::PerformPathSimplification::__anon828f04c30b02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1000 · function

```
FPVMeshBuilder::PerformPathSimplification::__anon828f04c30b02(const int32 PointIndex)
```

Лямбда AST · строки 1000–1002

```
999 Захват лямбды — [&InOutPointsToRemove]
1001 Возвращает !InOutPointsToRemove.Contains(PointIndex)
```

<a id="sym-311408"></a>

## FPVMeshBuilder::ComputeMeshDivisions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1023 · function

```
TArray<int32> FPVMeshBuilder::ComputeMeshDivisions(const PV::Facades::FBranchFacade & BranchFacade,const FPVMeshBuilderParams & MeshBuilderParams,const TArray<float> & MeshDivisionsGradients,const int32 PointCount)
```

AST · строки 1023–1055

```
1027 Объявляет — TArray<int32> TargetMeshDivisions;
1028 Объявляет — static constexpr int32 MinimumDivisions = 3;
1029 Вызывает TargetMeshDivisions.Init(MinimumDivisions, PointCount)
1031 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
1033   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
1034   Объявляет — const float MinDivisions = static_cast<float>(MeshBuilderParams.MeshDetails.MinDivisions);
1035   Объявляет — const float MaxDivisions = static_cast<float>(MeshBuilderParams.MeshDetails.MaxDivisions);
1036   Объявляет — const FVector2f NormalRange(0.0f, 1.0f);
1037   Объявляет — const FVector2f DivisionsRange(MinDivisions, MaxDivisions);
1039   Цикл — for (int32 i = 0; i < BranchPoints.Num(); ++i)
1041     Объявляет — const int32 CurrentPointIndex = BranchPoints[i];
1042     Объявляет — const float MeshDivisionsGradient = MeshDivisionsGradients[CurrentPointIndex];
1044     Объявляет — const int32 TargetMeshDivisionsForCurrentPoint = FMath::RoundToInt32( FMath::GetMappedRangeValueClamped( NormalRange, DivisionsRange, MeshDivisionsGradient));
1050     Записывает в TargetMeshDivisions[CurrentPointIndex] значение TargetMeshDivisionsForCurrentPoint
1054 Возвращает TargetMeshDivisions
```

<a id="sym-311409"></a>

## FPVMeshBuilder::TriangulateRings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1057 · function

```
void FPVMeshBuilder::TriangulateRings(const TArray<int32> & PreviousIndices,const TArray<int32> & CurrentIndices,int32 & InOutPolyGroupIndex,FLocalDynamicMeshData & OutMeshData)
```

AST · строки 1057–1096

```
1060 Если (!PreviousIndices.IsEmpty())
1061   Операция — [[likely]] { const float IndexDelta1 = PreviousIndices.Num() < CurrentIndices.Num() ? static_cast<float>(PreviousIndices.Num()) / CurrentIndices.Num() : 1.0f; const float IndexDelta2 = CurrentIndices.Num() < PreviousIndices.Num() ? static_cast<float>(CurrentIndices.Num()) / PreviousIndices.Num() : 1.0f; for ( float Index1 = 0.0f, Index2 = 0.0f; FMath::RoundToInt32(Index1 + IndexDelta1) <= PreviousIndices.Num() && FMath::RoundToInt32(Index2 + IndexDelta2) <= CurrentIndices.Num(); Index1 += IndexDelta1, Index2 += IndexDelta2 ) { int32 VertexIndices[4] = { PreviousIndices[FMath::RoundToInt32(Index1) % PreviousIndices.Num()], CurrentIndices[FMath::RoundToInt32(Index2) % CurrentIndices.Num()], PreviousIndices[FMath::RoundToInt32(Index1 + IndexDelta1) % PreviousIndices.Num()], CurrentIndices[FMath::RoundToInt32(Index2 + IndexDelta2) % CurrentIndices.Num()], }; if (VertexIndices[0] != VertexIndices[2]) { OutMeshData.Triangles.Emplace(VertexIndices[0], VertexIndices[1], VertexIndices[2], InOutPolyGroupIndex); } if (VertexIndices[1] != VertexIndices[3]) { OutMeshData.Triangles.Emplace(VertexIndices[1], VertexIndices[3], VertexIndices[2], InOutPolyGroupIndex); } ++InOutPolyGroupIndex; } }
```

<a id="sym-311410"></a>

## FPVMeshBuilder::GetProfileMultiplier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1098 · function

```
float FPVMeshBuilder::GetProfileMultiplier(const TArray<float> & InProfilePoints,const float ProfileUV_U)
```

AST · строки 1098–1120

```
1100 Если (InProfilePoints.IsEmpty())
1102   Возвращает 1.0f
1105 Объявляет — const int32 MaxPointsIndex = InProfilePoints.Num() - 1;
1106 Объявляет — const int32 ProfileIndex0 = FMath::Min(FMath::FloorToInt(ProfileUV_U * 100), MaxPointsIndex);
1107 Объявляет — const int32 ProfileIndex1 = FMath::Min(FMath::CeilToInt(ProfileUV_U * 100), MaxPointsIndex);
1109 Объявляет — const float Scale0 = InProfilePoints[ProfileIndex0];
1110 Объявляет — const float Scale1 = InProfilePoints[ProfileIndex1];
1112 Объявляет — const float BlendValue = FMath::GetMappedRangeValueClamped( FVector2f(static_cast<float>(ProfileIndex0), static_cast<float>(ProfileIndex1)), FVector2f(0.0f, 1.0f), ProfileUV_U * 100);
1117 Объявляет — const float ProfileMultiplier = FMath::Lerp(Scale0, Scale1, BlendValue);
1119 Возвращает ProfileMultiplier
```

<a id="sym-311411"></a>

## FPVMeshBuilder::GetPointsIndicesToFoliageIndicesMap

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1122 · function

```
TMap<int32,TArray<int32>> FPVMeshBuilder::GetPointsIndicesToFoliageIndicesMap(const FManagedArrayCollection & Collection)
```

AST · строки 1122–1157

```
1124 Объявляет — TMap<int32, TArray<int32>> Map;
1125 Объявляет — const PV::Facades::FPointFacade PointFacade(Collection);
1126 Объявляет — const PV::Facades::FBranchFacade BranchFacade(Collection);
1127 Объявляет — const PV::Facades::FFoliageFacade FoliageFacade(Collection);
1129 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
1131   Объявляет — const TArray<int32>& FoliageEntryIds = FoliageFacade.GetFoliageEntryIdsForBranch(BranchIndex);
1132   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
1134   Если (BranchPoints.Num() == 0)
1136     Переходит к следующей итерации — continue;
1139   Перебор — for (int32 FoliageEntryId : FoliageEntryIds)
1142     Объявляет — const FVector3f PivotPosition = FoliageFacade.GetPivotPoint(FoliageEntryId);
1143     Объявляет — const int32* Closest = Algo::MinElement(BranchPoints, [PivotPosition, PointFacade](const int32& PointIndexA, const int32& PointIndexB) { return FVector3f::Dist(PointFacade.GetPosition(PointIndexA), PivotPosition) < FVector3f::Dist(PointFacade.GetPosition(PointIndexB), PivotPosition); });
1148     Объявляет — int32 ClosestPointIndex = Closest ? *Closest : BranchPoints[0];
1152     Вызывает Map.FindOrAdd(ClosestPointIndex).Add(FoliageEntryId)
1156 Возвращает Map
```

<a id="sym-311412"></a>

## FPVMeshBuilder::GetPointsIndicesToFoliageIndicesMap::__anon828f04c30c02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1144 · function

```
FPVMeshBuilder::GetPointsIndicesToFoliageIndicesMap::__anon828f04c30c02(const int32& PointIndexA, const int32& PointIndexB)
```

Лямбда AST · строки 1144–1147

```
1143 Захват лямбды — [PivotPosition, PointFacade]
1145 Возвращает FVector3f::Dist(PointFacade.GetPosition(PointIndexA), PivotPosition) < FVector3f::Dist(PointFacade.GetPosition(PointIndexB), PivotPosition)
```

<a id="sym-311413"></a>

## FPVMeshBuilder::ComputePointUVData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1159 · function

```
FMeshPointUVData FPVMeshBuilder::ComputePointUVData(const int32 PointIndex,const int32 BranchPointIndex,const bool bPrimitiveIsTrunk,const TArray<int32> & PrimitivePoints,const PV::Facades::FPointFacade & PointFacade,const TManagedArray<FVector3f> & PointPositions,const float PointScale)
```

AST · строки 1159–1198

```
1166 Объявляет — const bool bRootBranchPoint = !bPrimitiveIsTrunk && BranchPointIndex == 0;
1168 Ветка препроцессора — #if DO_ENSURE
1169   Если (bRootBranchPoint)
1171     Вызывает ensureMsgf(PrimitivePoints.IsValidIndex(1), TEXT("Non-trunk branch at PrimitiveIndex 0 has fewer than 2 points"))
1176 Объявляет — const int32 UVPointIndex = (bRootBranchPoint && PrimitivePoints.IsValidIndex(1)) ? PrimitivePoints[1] : PointIndex;
1178 Объявляет — float TextureCoordV = PointFacade.GetTextureCoordV(UVPointIndex);
1179 Объявляет — const float TextureCoordUOffset = PointFacade.GetTextureCoordUOffset(UVPointIndex);
1180 Объявляет — const FVector2f URange = PointFacade.GetURange(UVPointIndex);
1182 Объявляет — const float Interval = URange.GetMax() - URange.GetMin();
1183 Объявляет — const float URatio = FMath::IsNearlyZero(Interval) ? 1.0f : 1.0f / Interval;
1184 Обновляет TextureCoordV операцией /= с URatio
1186 Если (bRootBranchPoint && PrimitivePoints.IsValidIndex(1))
1192   Объявляет — const float DistToFirstChild = FVector3f::Dist(PointPositions[PointIndex], PointPositions[UVPointIndex]);
1193   Объявляет — const float SegLength = PointScale > 0.0f ? DistToFirstChild / (PointScale * UE_TWO_PI) : 0.0f;
1194   Обновляет TextureCoordV операцией += с SegLength * Interval
1197 Возвращает { TextureCoordV, TextureCoordUOffset, URange }
```

<a id="sym-311414"></a>

## FPVMeshBuilder::GenerateBranchMeshData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1200 · function

```
void FPVMeshBuilder::GenerateBranchMeshData(const bool bPrimitiveIsTrunk,const int32 GenerationNumber,const int32 BranchIndex,const TArray<int32> & PrimitivePoints,const FDisplacementData & DisplacementData,const FPVMeshBuilderParams & MeshBuilderParams,const TArray<int32> & TargetMeshDivisions,const FManagedArrayCollection & Collection,const FManagedArrayCollection & InPlantProfileCollection,FLocalDynamicMeshData & OutLocalMeshData)
```

AST с фрагментами · строки 1200–1574

```
1205 Если (PrimitivePoints.Num() < 2)
1207   Завершает вызов без значения
1210 Объявляет — const PV::Facades::FPointFacade PointFacade(Collection);
1211 Объявляет — const PV::Facades::FBudVectorsFacade BudVectorFacade(Collection);
1212 Объявляет — const PV::Facades::FPlantProfileFacade PlantProfileFacade(InPlantProfileCollection);
1214 Объявляет — bool bShouldApplyProfile = PlantProfileFacade.NumProfileEntries() > 0 && (MeshBuilderParams.ProfileDetails.bApplyToBranches || bPrimitiveIsTrunk);
1218 Объявляет — TArray<float> ProfilePoints;
1219 Если (bShouldApplyProfile)
1221   Записывает в ProfilePoints значение PlantProfileFacade.GetProfilePoints(0)
1224 Объявляет — const auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(Collection);
1225 Объявляет — const auto BranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(Collection);
1226 Объявляет — const auto BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::GetAttribute(Collection);
1228 Объявляет — const float MaxPointScale = *Algo::MaxElement(PointScaleAttribute);
1229 Объявляет — const float MaxScaleRatio = 1.0f / (MaxPointScale * UE_TWO_PI);
1230 Объявляет — int32 PolyGroupIndex = 0;
1231 Объявляет — TArray<int32> CurrentIndices;
1232 Объявляет — TArray<int32> PreviousIndices;
1234 Объявляет — bool bShouldApplyDisplacement = DisplacementData.Values.Num() > 0 && DisplacementData.TextureWidth > 0 && DisplacementData.TextureHeight > 0 && GenerationNumber <= MeshBuilderParams.Displacement.GenerationUpperLimit;
1240 Объявляет — const PV::FBudDirectionAttributeConstView BudDirectionAttribute = PV::FBudDirectionAttribute::FindAttribute(Collection);
1241 Объявляет — const PV::FPointPositionAttributeConstView PointPositionAttribute = PV::FPointPositionAttribute::FindAttribute(Collection);
1243 Объявляет — const TArray<FVector3f> RootBudDirectionData = PV::AttributesHelper::GetBudDirection( BudDirectionAttribute, BranchPointsAttribute, BranchParentNumberAttribute, PointPositionAttribute, BranchIndex, 0);
1246 Объявляет — const PV::FBudDirectionConstView RootBudDirection(RootBudDirectionData);
1248 Объявляет — FVector3f PreviousUpVector = RootBudDirection.UpVector.GetUnsafeNormal();
1250 Объявляет — float Displacement_UV_V = 0.0f;
1251 Объявляет — FVector3f PreviousPosition = PointPositionAttribute[PrimitivePoints[0]];
1253 Объявляет — auto SafeDivide = [](const double InNumerator, const double InDenominator) { return FMath::IsNearlyZero(InDenominator) ? InNumerator : (InNumerator / InDenominator); };
1258 Объявляет — const float BaseLengthFromRoot = PointFacade.GetLengthFromRoot(PrimitivePoints[0]);
1259 Объявляет — const float TipLengthFromRoot = PointFacade.GetLengthFromRoot(PrimitivePoints.Last());
1261 Объявляет — FVector3f TangentVector = FVector3f::UpVector;
1262 Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < PrimitivePoints.Num(); ++BranchPointIndex)
1264   Объявляет — const int32& PointIndex = PrimitivePoints[BranchPointIndex];
1265   Объявляет — const float LengthFromRoot = PointFacade.GetLengthFromRoot(PointIndex);
1266   Объявляет — const FVector3f& PointPosition = PointPositionAttribute[PointIndex];
1268   Объявляет — const bool bIsFusedRootPoint = BranchPointIndex == 0 && !bPrimitiveIsTrunk;
1269   Объявляет — const float PointScale = bIsFusedRootPoint ? PV::AttributesHelper::GetBranchPointScale(PointScaleAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchIndex, 0) : PointScaleAttribute[PointIndex];
1273   Объявляет — const auto [TextureCoordV, TextureCoordUOffset, NewRange] = ComputePointUVData(PointIndex, BranchPointIndex, bPrimitiveIsTrunk, PrimitivePoints, PointFacade, PointPositionAttribute.ManagedArray->GetConstArray(), PointScale);
1276   Объявляет — const FVector2f OldRange = FVector2f(0, 1.0f);
1278   Обновляет Displacement_UV_V операцией += с FVector3f::Dist(PointPosition, PreviousPosition) * MaxScaleRatio * (MaxPointScale / PointScale)
1280   Если (PrimitivePoints.IsValidIndex(BranchPointIndex - 1) && PrimitivePoints.IsValidIndex(BranchPointIndex + 1))
1281     Операция — [[likely]] { const FVector3f PreviousTangent = (PointPosition - PointPositionAttribute[PrimitivePoints[BranchPointIndex - 1]]).GetSafeNormal(); const FVector3f NextTangent = (PointPositionAttribute[PrimitivePoints[BranchPointIndex + 1]] - PointPosition).GetSafeNormal(); TangentVector = FVector3f::SlerpNormals(PreviousTangent, NextTangent, 0.5f); }
1287   Иначе
1287     Если (BranchPointIndex == PrimitivePoints.Num() - 1)
1288       Операция — [[unlikely]] { const int32 PreviousPointIndex = PrimitivePoints[BranchPointIndex - 1]; const FVector3f& PreviousPointPosition = PointPositionAttribute[PreviousPointIndex]; TangentVector = (PointPosition - PreviousPointPosition).GetSafeNormal(); }
1294     Иначе
1294       Если (BranchPointIndex == 0)
1295         Операция — [[unlikely]] { const int32 NextPointIndex = PrimitivePoints[BranchPointIndex + 1]; const FVector3f& NextPointPosition = PointPositionAttribute[NextPointIndex]; TangentVector = (NextPointPosition - PointPosition).GetSafeNormal(); }
1303   Если (TangentVector.IsNearlyZero())
1305     Цикл — for (int32 SearchIndex = BranchPointIndex + 1; SearchIndex < PrimitivePoints.Num(); ++SearchIndex)
1307       Записывает в TangentVector значение (PointPositionAttribute[PrimitivePoints[SearchIndex]] - PointPosition).GetSafeNormal()
1308       Если (!TangentVector.IsNearlyZero())
1310         Выходит из ближайшего цикла или switch — break;
1313     Если (TangentVector.IsNearlyZero())
1315       Объявляет — const TArray<FVector3f> FallbackBudDirData = bIsFusedRootPoint ? PV::AttributesHelper::GetBudDirection(BudDirectionAttribute, BranchPointsAttribute, BranchParentNumberAttribute, PointPositionAttribute, BranchIndex, 0) : BudDirectionAttribute[PointIndex].Array;
1318       Записывает в TangentVector значение PV::FBudDirectionConstView(FallbackBudDirData).Apical.GetSafeNormal()
1320     Если (TangentVector.IsNearlyZero())
1322       Записывает в TangentVector значение FVector3f::UpVector
1338   Объявляет — FVector3f CrossVector = FVector3f::CrossProduct(TangentVector, PreviousUpVector);
1339   Объявляет — FVector3f UpVector = FVector3f::CrossProduct(CrossVector, TangentVector);
1341   Если (UpVector.IsNearlyZero())
1343     Объявляет — FVector Axis1, Axis2;
1344     Вызывает FVector(TangentVector).FindBestAxisVectors(Axis1, Axis2)
1345     Записывает в UpVector значение FVector3f(Axis1)
1348   Вызывает PVE_DEBUG_LOCK()
1349   Вызывает PVE_PARAM_DEBUG_DIRECTION_PARAM("UpVector", PointPosition, UpVector)
1350   Вызывает PVE_PARAM_DEBUG_VECTOR_PARAM("TangentVector", PointPosition, PointPosition + TangentVector)
1351   Вызывает PVE_PARAM_DEBUG_TEXT_PARAM("PointScale", PointPosition, FText::FromString(FString::Printf(TEXT("%f"), PointScale)))
1352   Вызывает PVE_DEBUG_UNLOCK()
1354   Записывает в PreviousUpVector значение UpVector
1356   Объявляет — FVector2f UV1 = FVector2f(0, 1.0 - Displacement_UV_V);
1357   Объявляет — const FVector2f UV2 = FVector2f(LengthFromRoot * 0.01, SafeDivide(PointScale, MaxPointScale));
1358   Объявляет — const float UVOGenerationOffset = GenerationNumber - 1;
1360   Объявляет — const float BranchGradient = FMath::GetMappedRangeValueClamped( FVector2f(BaseLengthFromRoot, TipLengthFromRoot), FVector2f(0.0f, 1.0f), LengthFromRoot);
1365   Объявляет — const float ProfileFallOff = MeshBuilderParams.ProfileDetails.FallOff.GetRichCurveConst()->Eval(BranchGradient);
1366   Если (PointScale == 0.0f)
1367     Операция — [[unlikely]] { CurrentIndices.Add(OutLocalMeshData.Vertices.Emplace(PointPosition, TangentVector, FVector2f(UVOGenerationOffset, TextureCoordV), UV1, UV2, PointIndex)); }
1371   Иначе
1372     Операция — [[likely]] { const int32 PointDivisions = TargetMeshDivisions[PointIndex]; const float RotationDelta = UE_TWO_PI / PointDivisions; for (int32 Division = 0; Division < PointDivisions; ++Division) { float UV_U = (1 - (static_cast<float>(Division) / PointDivisions)) + TextureCoordUOffset; UV_U = FMath::GetMappedRangeValueUnclamped(OldRange, NewRange, FMath::Wrap(UV_U, OldRange.X, OldRange.Y)); UV_U += UVOGenerationOffset; float Displacement_UV_U = (static_cast<float>(Division) / PointDivisions); UV1.X = 1 - Displacement_UV_U; float ProfileMultiplier = 1.0f; if (bShouldApplyProfile) { ProfileMultiplier = GetProfileMultiplier(ProfilePoints, Displacement_UV_U); ProfileMultiplier = FMath::Lerp(1.0f, ProfileMultiplier * MeshBuilderParams.ProfileDetails.Scale, ProfileFallOff); } const FVector3f Direction = FQuat4f(TangentVector, RotationDelta * Division).RotateVector(UpVector).GetSafeNormal(); FVector3f RadialPoint = PointPosition + (Direction * PointScale * ProfileMultiplier); if (bShouldApplyDisplacement) { const int32 X = FMath::Clamp( FMath::FloorToInt( Displacement_UV_U * MeshBuilderParams.Displacement.UVScale.X * (DisplacementData.TextureWidth - 1) ) % DisplacementData.TextureWidth, 0, DisplacementData.TextureWidth - 1 ); const int32 Y = FMath::Clamp( FMath::FloorToInt( Displacement_UV_V * MeshBuilderParams.Displacement.UVScale.Y * (DisplacementData.TextureHeight - 1) ) % DisplacementData.TextureHeight, 0, DisplacementData.TextureHeight - 1 ); const int32 Idx = Y * DisplacementData.TextureWidth + X; float DisplacementMultiplier = MeshBuilderParams.Displacement.Strength * (DisplacementData.Values[Idx] - MeshBuilderParams.Displacement.Bias); DisplacementMultiplier = DisplacementMultiplier * PointScale / MaxPointScale; RadialPoint = RadialPoint + (Direction * DisplacementMultiplier); } const FVector3f Normal = FVector3f((RadialPoint - PointPosition).GetUnsafeNormal()); CurrentIndices.Add(OutLocalMeshData.Vertices.Emplace(RadialPoint, Normal, FVector2f(UV_U, TextureCoordV), UV1, UV2, PointIndex)); } }
1424   Объявляет — FVector2f UV0 = FVector2f(FMath::GetMappedRangeValueUnclamped(OldRange, NewRange, FMath::Wrap(TextureCoordUOffset, OldRange.X, OldRange.Y)), TextureCoordV);
1426   Обновляет UV0.X операцией += с UVOGenerationOffset
1428   Записывает в UV1.X значение 0
1430   Объявляет — const FLocalDynamicMeshData::FVertex FirstVertex = OutLocalMeshData.Vertices[CurrentIndices[0]];
1431   Вызывает CurrentIndices.Add(OutLocalMeshData.Vertices.Emplace(FirstVertex.Position, FirstVertex.Normal,UV0, UV1, UV2 , PointIndex))
1433   Записывает в PreviousPosition значение PointPosition
1435   Вызывает TriangulateRings(PreviousIndices, CurrentIndices, PolyGroupIndex, OutLocalMeshData)
1437   Записывает в PreviousIndices значение MoveTemp(CurrentIndices)
1438   Вызывает CurrentIndices.Empty()
1442 Объявляет — const int32 NumOfLastRingVertices = PreviousIndices.Num();
1443 Если (NumOfLastRingVertices >= 3 && MeshBuilderParams.MeshDetails.AddEndCaps)
1445   Объявляет — const int32 LastPointIndex = PrimitivePoints.Last();
1446   Объявляет — float CurrentLengthFromRoot = PointFacade.GetLengthFromRoot(LastPointIndex);
1447   Объявляет — float CurrentScale = PointScaleAttribute[LastPointIndex];
1448   Объявляет — const int32 CapDivisions = TargetMeshDivisions[LastPointIndex];
1449   Объявляет — float StepSize = CurrentScale * 0.5f;
1451   Объявляет — float CurrentRawTextureV = PointFacade.GetTextureCoordV(LastPointIndex);
1452   Объявляет — float LastTextureCoordUOffset = PointFacade.GetTextureCoordUOffset(LastPointIndex);
1453   Объявляет — FVector2f LastURange = PointFacade.GetURange(LastPointIndex);
1454   Объявляет — FVector2f OldRange = FVector2f(0, 1.0f);
1457   Объявляет — float Interval = LastURange.Y - LastURange.X;
1458   Объявляет — float URatio = FMath::IsNearlyZero(Interval) ? 1.0f : 1.0f / Interval;
1460   Объявляет — const float UVOGenerationOffset = GenerationNumber - 1;
1462   Цикл — for (int32 CapStep = 1; CapStep <= 3; ++CapStep)
1464     Объявляет — FVector3f CurrentPosition = PreviousPosition + (TangentVector * StepSize);
1465     Обновляет CurrentLengthFromRoot операцией += с StepSize
1468     Объявляет — const float TextureScaleV = FMath::Max(CurrentScale, UE_KINDA_SMALL_NUMBER);
1469     Объявляет — const float CapStrideV = StepSize * MaxScaleRatio * (MaxPointScale / TextureScaleV);
1470     Обновляет Displacement_UV_V операцией += с CapStrideV
1471     Обновляет CurrentRawTextureV операцией += с CapStrideV
1472     Объявляет — float FinalTextureV = CurrentRawTextureV / URatio;
1474     Обновляет StepSize операцией *= с 0.25f
1476     Если (CapStep == 3)
1478       Записывает в CurrentScale значение 0.0f
1480     Иначе
1482       Обновляет CurrentScale операцией *= с 0.5f
1485     Объявляет — FVector2f UV1 = FVector2f(0, 1.0 - Displacement_UV_V);
1486     Объявляет — FVector2f UV2 = FVector2f(CurrentLengthFromRoot * 0.01, SafeDivide(CurrentScale, MaxPointScale));
1488     Если (CurrentScale <= UE_KINDA_SMALL_NUMBER)
1489       Операция — [[unlikely]] { // A unique vertex for each tri at the tip. check(NumOfLastRingVertices >= 2); const float U_DivisionDenominator = static_cast<float>(NumOfLastRingVertices - 1); for (int32 Division = 0; Division < NumOfLastRingVertices; ++Division) { const float U_Division = static_cast<float>(Division) / U_DivisionDenominator; float UV_U = (1 - U_Division) + LastTextureCoordUOffset; UV_U = FMath::GetMappedRangeValueUnclamped( OldRange, LastURange, FMath::Wrap(UV_U, OldRange.X, OldRange.Y)) + UVOGenerationOffset; UV1.X = 1.0f - U_Division; CurrentIndices.Add(OutLocalMeshData.Vertices.Emplace( CurrentPosition, TangentVector, FVector2f(UV_U, FinalTextureV), UV1, UV2, static_cast<float>(LastPointIndex) )); } }
1516     Иначе
1517       Операция — [[likely]] { const float RotationDelta = UE_TWO_PI / CapDivisions; for (int32 Division = 0; Division < CapDivisions; ++Division) { float UV_U = (1 - (static_cast<float>(Division) / CapDivisions)) + LastTextureCoordUOffset; UV_U = FMath::GetMappedRangeValueUnclamped( OldRange, LastURange, FMath::Wrap(UV_U, OldRange.X, OldRange.Y)); UV_U += UVOGenerationOffset; float Displacement_UV_U = (static_cast<float>(Division) / CapDivisions); UV1.X = 1 - Displacement_UV_U; const FVector3f Direction = FQuat4f(TangentVector, RotationDelta * Division).RotateVector(PreviousUpVector).GetSafeNormal(); FVector3f RadialPoint = CurrentPosition + (Direction * CurrentScale); const FVector3f Normal = FVector3f((RadialPoint - CurrentPosition).GetUnsafeNormal()); CurrentIndices.Add(OutLocalMeshData.Vertices.Emplace( RadialPoint, Normal, FVector2f(UV_U, FinalTextureV), UV1, UV2, static_cast<float>(LastPointIndex) )); } const auto FirstVertex = OutLocalMeshData.Vertices[CurrentIndices[0]]; float UV_U = FMath::GetMappedRangeValueUnclamped( OldRange, LastURange, FMath::Wrap(LastTextureCoordUOffset, OldRange.X, OldRange.Y) ); UV_U += UVOGenerationOffset; UV1.X = 0; CurrentIndices.Add(OutLocalMeshData.Vertices.Emplace( FirstVertex.Position, FirstVertex.Normal, FVector2f(UV_U, FinalTextureV), UV1, UV2, static_cast<float>(LastPointIndex) )); }
1566     Записывает в PreviousPosition значение CurrentPosition
1568     Вызывает TriangulateRings(PreviousIndices, CurrentIndices, PolyGroupIndex, OutLocalMeshData)
1570     Записывает в PreviousIndices значение MoveTemp(CurrentIndices)
1571     Вызывает CurrentIndices.Empty()
```

<a id="sym-311415"></a>

## FPVMeshBuilder::GenerateBranchMeshData::__anon828f04c30d02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1254 · function

```
FPVMeshBuilder::GenerateBranchMeshData::__anon828f04c30d02(const double InNumerator, const double InDenominator)
```

Лямбда AST · строки 1254–1256

```
1253 Захват лямбды — []
1255 Возвращает FMath::IsNearlyZero(InDenominator) ? InNumerator : (InNumerator / InDenominator)
```

<a id="sym-311416"></a>

## FPVMeshBuilder::UpdateFoliagePivotPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1576 · function

```
void FPVMeshBuilder::UpdateFoliagePivotPoints(const TSet<int32> & PointsToRemove,FManagedArrayCollection & OutCollection)
```

AST · строки 1576–1647

```
1578 Объявляет — const PV::Facades::FBranchFacade BranchFacade(OutCollection);
1579 Объявляет — const PV::Facades::FPointFacade PointFacade(OutCollection);
1580 Объявляет — PV::Facades::FFoliageFacade FoliageFacade(OutCollection);
1582 Объявляет — TMap<int32, TArray<int32>> PointsIndicesToFoliageIndicesMap = GetPointsIndicesToFoliageIndicesMap(OutCollection);
1584 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); ++BranchIndex)
1586   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
1588   Если (BranchPoints.Num() == 0)
1590     Переходит к следующей итерации — continue;
1593   Объявляет — TArray<int32> SortedPointIndices = BranchPoints;
1594   Вызывает SortedPointIndices.Sort([PointFacade](const int32& A, const int32& B) { return PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B); })
1599   Цикл — for (int32 i = 0; i < SortedPointIndices.Num(); ++i)
1601     Объявляет — const int32 CurrentPointIndex = SortedPointIndices[i];
1602     Если (PointsToRemove.Contains(CurrentPointIndex) && i > 0 && i < SortedPointIndices.Num() - 1 && PointsIndicesToFoliageIndicesMap.Contains(CurrentPointIndex))
1607       Объявляет — int32 j = i - 1;
1608       Цикл с условием — while (j > 0 && PointsToRemove.Contains(SortedPointIndices[j]))
1610         Операция — j--
1612       Объявляет — const int32 PreviousPointIndex = SortedPointIndices[j];
1614       Объявляет — int32 k = i + 1;
1615       Цикл с условием — while (k < (SortedPointIndices.Num() - 1) && PointsToRemove.Contains(SortedPointIndices[k]))
1617         Операция — k++
1619       Объявляет — const int32 NextPointIndex = SortedPointIndices[k];
1621       Объявляет — const float PreviousPointLengthFromRoot = PointFacade.GetLengthFromRoot(PreviousPointIndex);
1622       Объявляет — const float CurrentPointLengthFromRoot = PointFacade.GetLengthFromRoot(CurrentPointIndex);
1623       Объявляет — const float NextPointLengthFromRoot = PointFacade.GetLengthFromRoot(NextPointIndex);
1624       Объявляет — const float BlendValue = FMath::GetMappedRangeValueClamped( FVector2f(PreviousPointLengthFromRoot, NextPointLengthFromRoot), FVector2f(0.0f, 1.0f), CurrentPointLengthFromRoot );
1630       Объявляет — const FVector3f& CurrentPointPosition = PointFacade.GetPosition(CurrentPointIndex);
1631       Объявляет — const FVector3f& PreviousPointPosition = PointFacade.GetPosition(PreviousPointIndex);
1632       Объявляет — const FVector3f& NextPointPosition = PointFacade.GetPosition(NextPointIndex);
1634       Объявляет — const FVector3f InterpolatedPointPosition = FMath::Lerp(PreviousPointPosition, NextPointPosition, BlendValue);
1636       Перебор — for (const int32 FoliageIndex : PointsIndicesToFoliageIndicesMap[CurrentPointIndex])
1638         Объявляет — const FVector3f& FoliagePosition = FoliageFacade.GetPivotPoint(FoliageIndex);
1639         Объявляет — const FVector3f OffsetVector = FoliagePosition - CurrentPointPosition;
1640         Объявляет — const FVector3f UpdatedFoliagePosition = InterpolatedPointPosition + OffsetVector;
1642         Вызывает FoliageFacade.SetPivotPoint(FoliageIndex, UpdatedFoliagePosition)
```

<a id="sym-311417"></a>

## FPVMeshBuilder::UpdateFoliagePivotPoints::__anon828f04c30e02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1595 · function

```
FPVMeshBuilder::UpdateFoliagePivotPoints::__anon828f04c30e02(const int32& A, const int32& B)
```

Лямбда AST · строки 1595–1597

```
1594 Захват лямбды — [PointFacade]
1596 Возвращает PointFacade.GetLengthFromRoot(A) < PointFacade.GetLengthFromRoot(B)
```

<a id="sym-311418"></a>

## IsDisplacementTextureValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1649 · function

```
bool IsDisplacementTextureValid(const TObjectPtr<UTexture2D> & Texture)
```

AST · строки 1649–1656

```
1651 Ветка препроцессора — #if WITH_EDITOR
1652   Возвращает Texture && Texture->Source.IsValid()
1653   Ветка препроцессора — #else
1654     Возвращает false
```

<a id="sym-311419"></a>

## FPVMeshBuilder::GetLocalDynamicMeshData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1658 · function

```
void FPVMeshBuilder::GetLocalDynamicMeshData(FManagedArrayCollection & Collection,const FManagedArrayCollection & InPlantProfileCollection,const FPVMeshBuilderParams & MeshBuilderParams,TArray<FLocalDynamicMeshData> & MeshesData)
```

AST · строки 1658–1772

```
1661 Объявляет — const PV::Facades::FBranchFacade BranchFacade(Collection);
1662 Объявляет — const PV::Facades::FPointFacade PointFacade(Collection);
1663 Объявляет — const PV::Facades::FPlantFacade PlantFacade(Collection);
1665 Если (!BranchFacade.IsValid() || !PointFacade.IsValid() || !PlantFacade.IsValid())
1667   Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Fail to evaluate, InCollection dose not match the schema.")
1668   Завершает вызов без значения
1671 Объявляет — PV::FPointPositionAttributeConstView PointPositionAttribute = PV::FPointPositionAttribute::FindAttribute(Collection);
1672 Объявляет — PV::FPointScaleAttributeConstView PointScaleAttribute = PV::FPointScaleAttribute::FindAttribute(Collection);
1673 Объявляет — PV::FBranchPointsAttributeConstView BranchPointsAttribute = PV::FBranchPointsAttribute::FindAttribute(Collection);
1674 Объявляет — PV::FBranchParentNumberAttributeConstView BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::FindAttribute(Collection);
1675 Объявляет — PV::FBranchPlantNumberAttributeConstView BranchPlantNumberAttribute = PV::FBranchPlantNumberAttribute::FindAttribute(Collection);
1676 Объявляет — PV::FBudDevelopmentAttributeConstView BudDevelopmentAttribute = PV::FBudDevelopmentAttribute::FindAttribute(Collection);
1677 Объявляет — PV::FPointNjordPixelIndexAttributeConstView NjordPixelIndexAttribute = PV::FPointNjordPixelIndexAttribute::FindAttribute(Collection);
1679 Если (!PV::ValidateAttributeCollection( PointPositionAttribute, PointScaleAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchPlantNumberAttribute, BudDevelopmentAttribute, NjordPixelIndexAttribute ))
1689   Завершает вызов без значения
1692 Объявляет — PV::FPointGroundGradientAttributeView GroundGradientAttribute = PV::FPointGroundGradientAttribute::AddAttribute(Collection);
1693 Объявляет — PV::FPointScaleGradientAttributeView PointScaleGradientAttribute = PV::FPointScaleGradientAttribute::AddAttribute(Collection);
1694 Объявляет — PV::FPointHullGradientAttributeView HullGradientAttribute = PV::FPointHullGradientAttribute::AddAttribute(Collection);
1695 Объявляет — PV::FPointMainTrunkGradientAttributeView MainTrunkGradientAttribute = PV::FPointMainTrunkGradientAttribute::AddAttribute(Collection);
1697 Вызывает PV::AttributesHelper::ComputePointGroundGradient({ GroundGradientAttribute, PointPositionAttribute })
1698 Вызывает PV::AttributesHelper::ComputePointScaleGradient({ PointScaleGradientAttribute, PointScaleAttribute })
1699 Вызывает PV::AttributesHelper::ComputePointHullGradient({ HullGradientAttribute, PointPositionAttribute, BranchPointsAttribute, BranchParentNumberAttribute })
1700 Вызывает PV::AttributesHelper::ComputePointMainTrunkGradient({ MainTrunkGradientAttribute, PointPositionAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchPlantNumberAttribute, BudDevelopmentAttribute })
1702 Объявляет — const float MaxPointScale = *Algo::MaxElement(PointScaleAttribute);
1704 Объявляет — const TSet<int32> HardPoints = CollectHardPoints(BranchFacade, PointFacade, PlantFacade, NjordPixelIndexAttribute);
1706 Объявляет — TArray<float> MeshDivisionsGradientsForPoints;
1707 Объявляет — TArray<float> DeltaModifiersForPoints;
1708 Объявляет — TSet<int32> PointsToRemove = ComputePointGradients( HullGradientAttribute, MainTrunkGradientAttribute, GroundGradientAttribute, PointScaleGradientAttribute, MeshBuilderParams, HardPoints, MaxPointScale, MeshDivisionsGradientsForPoints, DeltaModifiersForPoints );
1720 Вызывает PerformPathSimplification(BranchFacade, PointFacade, MeshBuilderParams, MaxPointScale, HardPoints, DeltaModifiersForPoints, PointsToRemove)
1724 Если (PointsToRemove.Num() > 0)
1726   Вызывает UpdateFoliagePivotPoints(PointsToRemove, Collection)
1729 Объявляет — const TArray<int32> TargetMeshDivisions = ComputeMeshDivisions(BranchFacade, MeshBuilderParams, MeshDivisionsGradientsForPoints, PointFacade.GetElementCount());
1732 Вызывает MeshesData.SetNum(BranchFacade.GetElementCount())
1734 Объявляет — int32 DisplacementWidth = 0;
1735 Объявляет — int32 DisplacementHeight = 0;
1736 Если (MeshBuilderParams.Displacement.Texture && IsDisplacementTextureValid(MeshBuilderParams.Displacement.Texture) && MeshBuilderParams.DisplacementValues.Num() > 0 && MeshBuilderParams.Displacement.Strength > 0.0f)
1741   Ветка препроцессора — #if WITH_EDITOR
1742     Записывает в DisplacementWidth значение MeshBuilderParams.Displacement.Texture->Source.GetSizeX()
1743     Записывает в DisplacementHeight значение MeshBuilderParams.Displacement.Texture->Source.GetSizeY()
1745   Если (MeshBuilderParams.Displacement.Texture->SRGB)
1747     Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Displacement texture selected has sRGB enabled! This will corrupt displacement data. Please disable it.")
1752 Объявляет — const FDisplacementData DisplacementData(MeshBuilderParams.DisplacementValues, DisplacementWidth, DisplacementHeight);
1754 Вызывает ParallelFor( BranchFacade.GetElementCount(), [&](const int32 PrimitiveIndex) { const TArray<int32>& PrimitivePoints = BranchFacade.GetPoints(PrimitiveIndex).FilterByPredicate( [&PointsToRemove](const int32 PointIndex) { return !PointsToRemove.Contains(PointIndex); }); const bool PrimitiveIsTrunk = PlantFacade.IsTrunkIndex(PrimitiveIndex); const int32 GenerationNumber = PV::Facades::FTreeFacade::GetBranchGenerationNumber(Collection, PrimitiveIndex); MeshesData[PrimitiveIndex].MaterialID = BranchFacade.GetBranchUVMaterial(PrimitiveIndex); GenerateBranchMeshData(PrimitiveIsTrunk, GenerationNumber, PrimitiveIndex, PrimitivePoints, DisplacementData, MeshBuilderParams, TargetMeshDivisions, Collection, InPlantProfileCollection, MeshesData[PrimitiveIndex]); })
```

<a id="sym-311420"></a>

## FPVMeshBuilder::GetLocalDynamicMeshData::__anon828f04c30f02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1757 · function

```
FPVMeshBuilder::GetLocalDynamicMeshData::__anon828f04c30f02(const int32 PrimitiveIndex)
```

Лямбда AST · строки 1757–1771

```
1756 Захват лямбды — [&]
1758 Объявляет — const TArray<int32>& PrimitivePoints = BranchFacade.GetPoints(PrimitiveIndex).FilterByPredicate( [&PointsToRemove](const int32 PointIndex) { return !PointsToRemove.Contains(PointIndex); });
1764 Объявляет — const bool PrimitiveIsTrunk = PlantFacade.IsTrunkIndex(PrimitiveIndex);
1765 Объявляет — const int32 GenerationNumber = PV::Facades::FTreeFacade::GetBranchGenerationNumber(Collection, PrimitiveIndex);
1767 Записывает в MeshesData[PrimitiveIndex].MaterialID значение BranchFacade.GetBranchUVMaterial(PrimitiveIndex)
1769 Вызывает GenerateBranchMeshData(PrimitiveIsTrunk, GenerationNumber, PrimitiveIndex, PrimitivePoints, DisplacementData, MeshBuilderParams, TargetMeshDivisions, Collection, InPlantProfileCollection, MeshesData[PrimitiveIndex])
```

<a id="sym-311421"></a>

## FPVMeshBuilder::GetLocalDynamicMeshData::__anon828f04c30f02::__anon828f04c31002

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1760 · function

```
FPVMeshBuilder::GetLocalDynamicMeshData::__anon828f04c30f02::__anon828f04c31002(const int32 PointIndex)
```

Лямбда AST · строки 1760–1762

```
1759 Захват лямбды — [&PointsToRemove]
1761 Возвращает !PointsToRemove.Contains(PointIndex)
```

<a id="sym-311422"></a>

## FPVMeshBuilder::ExtractDisplacementData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1774 · function

```
bool FPVMeshBuilder::ExtractDisplacementData(const TObjectPtr<UTexture2D> & Texture,TArray<float> & OutValues,FString & OutError)
```

AST · строки 1774–1883

```
1776 Вызывает OutValues.Empty()
1778 Ветка препроцессора — #if WITH_EDITOR
1779   Если (!Texture)
1781     Записывает в OutError значение "ExtractDisplacementData: Texture is null."
1782     Вызывает UE_LOGF(LogProceduralVegetation, Warning, "%ls", *OutError)
1783     Возвращает false
1786   Объявляет — FTextureSource& Source = Texture->Source;
1787   Если (!Source.IsValid())
1789     Записывает в OutError значение FString::Printf(TEXT("ExtractDisplacementData: No source data found on texture %s."), *Texture->GetName())
1790     Вызывает UE_LOGF(LogProceduralVegetation, Warning, "%ls", *OutError)
1791     Возвращает false
1794   Если (!Source.AreAllBlocksPowerOfTwo())
1796     Записывает в OutError значение FString::Printf(TEXT("ExtractDisplacementData: Texture %s is not power of two, Only Power of 2 textures are supported."), *Texture->GetName())
1797     Вызывает UE_LOGF(LogProceduralVegetation, Warning, "%ls", *OutError)
1798     Возвращает false
1801   Объявляет — const int32 Width = Source.GetSizeX();
1802   Объявляет — const int32 Height = Source.GetSizeY();
1803   Объявляет — const int32 NumPix = Width * Height;
1804   Вызывает OutValues.SetNumZeroed(NumPix)
1806   Объявляет — const uint8* RawData = Source.LockMipReadOnly(0);
1808   Объявляет — bool bSuccess = true;
1809   Выбор ветви — switch (Source.GetFormat())
1811     Ветка TSF_RGBA32F
1813       Объявляет — const float* FloatData = reinterpret_cast<const float*>(RawData);
1814       Цикл — for (int32 i = 0; i < NumPix; ++i)
1816         Записывает в OutValues[i] значение FloatData[i * 4]
1819       Выходит из ближайшего цикла или switch — break;
1820     Ветка TSF_R32F
1822       Объявляет — const float* FloatData = reinterpret_cast<const float*>(RawData);
1823       Цикл — for (int32 i = 0; i < NumPix; ++i)
1825         Записывает в OutValues[i] значение FloatData[i]
1828       Выходит из ближайшего цикла или switch — break;
1829     Ветка TSF_RGBA16F
1831       Объявляет — const FFloat16* HalfData = reinterpret_cast<const FFloat16*>(RawData);
1832       Цикл — for (int32 i = 0; i < NumPix; ++i)
1834         Записывает в OutValues[i] значение HalfData[i * 4].GetFloat()
1837       Выходит из ближайшего цикла или switch — break;
1838     Ветка TSF_R16F
1840       Объявляет — const FFloat16* HalfData = reinterpret_cast<const FFloat16*>(RawData);
1841       Цикл — for (int32 i = 0; i < NumPix; ++i)
1843         Записывает в OutValues[i] значение HalfData[i].GetFloat()
1846       Выходит из ближайшего цикла или switch — break;
1847     Ветка TSF_BGRA8
1849       Объявляет — const FColor* ColorData = reinterpret_cast<const FColor*>(RawData);
1850       Объявляет — constexpr float Inv255 = 1.0f / 255.0f;
1851       Цикл — for (int32 i = 0; i < NumPix; ++i)
1853         Записывает в OutValues[i] значение ColorData[i].R * Inv255
1856       Выходит из ближайшего цикла или switch — break;
1857     Ветка TSF_G8
1859       Объявляет — const uint8* ColorData = reinterpret_cast<const uint8*>(RawData);
1860       Объявляет — constexpr float Inv255 = 1.0f / 255.0f;
1861       Цикл — for (int32 i = 0; i < NumPix; ++i)
1863         Записывает в OutValues[i] значение *ColorData * Inv255
1864         Операция — ColorData++
1867       Выходит из ближайшего цикла или switch — break;
1868     Ветка default
1869       Записывает в OutError значение FString::Printf(TEXT("ExtractDisplacementData: Unsupported source format %d on texture %s."), Source.GetFormat(), *Texture->GetName())
1870       Вызывает UE_LOGF(LogProceduralVegetation, Warning, "%ls",*OutError)
1871       Записывает в bSuccess значение false
1872       Выходит из ближайшего цикла или switch — break;
1876   Вызывает Source.UnlockMip(0)
1877   Возвращает bSuccess
1878   Ветка препроцессора — #else
1879     Записывает в OutError значение "ExtractDisplacementData only works in editor builds (WITH_EDITOR)."
1880     Вызывает UE_LOGF(LogProceduralVegetation, Warning, "%ls", *OutError)
1881     Возвращает false
```

<a id="sym-311423"></a>

## FPVMeshBuilder::ApplyDaVinciRule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1885 · function

```
void FPVMeshBuilder::ApplyDaVinciRule(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

AST · строки 1885–1964

```
1887 Если (FMath::IsNearlyZero(MeshBuilderParams.BranchRadius.DaVinciRuleStrength))
1889   Завершает вызов без значения
1892 Объявляет — auto BranchPointsAttr = PV::FBranchPointsAttribute::FindAttribute(OutCollection);
1893 Объявляет — auto BranchPlantNumberAttr = PV::FBranchPlantNumberAttribute::FindAttribute(OutCollection);
1894 Объявляет — auto PointScaleAttr = PV::FPointScaleAttribute::FindAttribute(OutCollection);
1895 Объявляет — auto BudLateralMeristemAttr = PV::FBudLateralMeristemAttribute::FindAttribute(OutCollection);
1896 Объявляет — auto SeedPScaleAttr = PV::FPointSeedPScaleAttribute::FindAttribute(OutCollection);
1897 Объявляет — auto BranchHierarchyNumberAttr = PV::FBranchHierarchyNumberAttribute::FindAttribute(OutCollection);
1899 Если (!PV::ValidateAttributeCollection(BranchPointsAttr, BranchPlantNumberAttr, PointScaleAttr, BudLateralMeristemAttr, SeedPScaleAttr, BranchHierarchyNumberAttr))
1906   Завершает вызов без значения
1909 Объявляет — const int32 NumBranches = BranchPointsAttr.Num();
1911 Объявляет — TArray<int32> SortedBranchIndices;
1912 Вызывает SortedBranchIndices.Reserve(NumBranches)
1913 Цикл — for (int32 i = 0; i < NumBranches; ++i)
1913   Вызывает SortedBranchIndices.Add(i)
1914 Вызывает SortedBranchIndices.Sort([&BranchHierarchyNumberAttr](int32 A, int32 B) { return BranchHierarchyNumberAttr[A] < BranchHierarchyNumberAttr[B]; })
1920 Объявляет — TMap<int32, float> PlantMaxDavinci;
1921 Объявляет — TMap<int32, TArray<int32>> PlantToBranches;
1922 Перебор — for (int32 BranchIndex : SortedBranchIndices)
1924   Объявляет — const int32 PlantNumber = BranchPlantNumberAttr[BranchIndex];
1925   Вызывает PlantToBranches.FindOrAdd(PlantNumber).Add(BranchIndex)
1926   Объявляет — float& MaxDavinci = PlantMaxDavinci.FindOrAdd(PlantNumber);
1927   Перебор — for (const int32 PointIndex : BranchPointsAttr[BranchIndex])
1929     Записывает в MaxDavinci значение FMath::Max(MaxDavinci, BudLateralMeristemAttr[PointIndex].Davinci)
1933 Объявляет — const float Bias = MeshBuilderParams.BranchRadius.DaVinciRuleStrength;
1934 Перебор — for (auto& [PlantNumber, PlantBranches] : PlantToBranches)
1936   Объявляет — float MaxDavinciPscale = PlantMaxDavinci[PlantNumber];
1937   Если (FMath::IsNearlyZero(MaxDavinciPscale))
1939     Переходит к следующей итерации — continue;
1941   Объявляет — TArray<int32> ExcludePoints;
1943   Объявляет — float RootScale = 1.0f;
1945   Перебор — for (const int32 BranchIndex : PlantBranches)
1947     Перебор — for (const int32 PointIndex : BranchPointsAttr[BranchIndex])
1949       Если (PointIndex == 0)
1951         Записывает в RootScale значение PointScaleAttr[PointIndex]
1954       Если (!ExcludePoints.Contains(PointIndex))
1956         Объявляет — float DavinciPscale = FMath::GetMappedRangeValueClamped(FVector2f(0.0f, MaxDavinciPscale), FVector2f(0.0f, 1.0f), BudLateralMeristemAttr[PointIndex].Davinci);
1957         Обновляет DavinciPscale операцией *= с RootScale
1958         Записывает в PointScaleAttr[PointIndex] значение FMath::Lerp(PointScaleAttr[PointIndex], DavinciPscale, Bias)
1959         Вызывает ExcludePoints.Add(PointIndex)
```

<a id="sym-311424"></a>

## FPVMeshBuilder::ApplyDaVinciRule::__anon828f04c31102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1915 · function

```
FPVMeshBuilder::ApplyDaVinciRule::__anon828f04c31102(int32 A, int32 B)
```

Лямбда AST · строки 1915–1917

```
1914 Захват лямбды — [&BranchHierarchyNumberAttr]
1916 Возвращает BranchHierarchyNumberAttr[A] < BranchHierarchyNumberAttr[B]
```

<a id="sym-311425"></a>

## FPVMeshBuilder::ApplyBranchGenerationRamps

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 1966 · function

```
void FPVMeshBuilder::ApplyBranchGenerationRamps(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

AST · строки 1966–2138

```
1968 Если (MeshBuilderParams.BranchRadius.GenerationRamps.IsEmpty())
1970   Завершает вызов без значения
1973 Объявляет — auto BranchPointsAttr = PV::FBranchPointsAttribute::FindAttribute(OutCollection);
1974 Объявляет — auto BranchHierarchyNumberAttr = PV::FBranchHierarchyNumberAttribute::FindAttribute(OutCollection);
1975 Объявляет — auto BranchSourceBudNumberAttr = PV::FBranchSourceBudNumberAttribute::FindAttribute(OutCollection);
1976 Объявляет — auto BranchChildrenAttr = PV::FBranchChildrenAttribute::FindAttribute(OutCollection);
1977 Объявляет — auto BranchNumberAttr = PV::FBranchNumberAttribute::FindAttribute(OutCollection);
1978 Объявляет — auto PointBudNumberAttr = PV::FPointBudNumberAttribute::FindAttribute(OutCollection);
1979 Объявляет — auto PointScaleAttr = PV::FPointScaleAttribute::FindAttribute(OutCollection);
1981 Если (!ValidateAttributeCollection(BranchPointsAttr, BranchHierarchyNumberAttr, BranchSourceBudNumberAttr, BranchChildrenAttr, BranchNumberAttr, PointBudNumberAttr, PointScaleAttr))
1989   Завершает вызов без значения
1992 Объявляет — const int32 NumBranches = BranchPointsAttr.Num();
1993 Объявляет — const int32 NumPoints = PointScaleAttr.Num();
1994 Объявляет — const int32 NumRamps = MeshBuilderParams.BranchRadius.GenerationRamps.Num();
1997 Объявляет — TMap<int32, int32> BranchNumberToIndex;
1998 Вызывает BranchNumberToIndex.Reserve(NumBranches)
1999 Цикл — for (int32 i = 0; i < NumBranches; ++i)
2001   Вызывает BranchNumberToIndex.Add(BranchNumberAttr[i], i)
2005 Объявляет — TMap<int32, TArray<int32>> BudToChildBranches;
2006 Цикл — for (int32 i = 0; i < NumBranches; ++i)
2008   Вызывает BudToChildBranches.FindOrAdd(BranchSourceBudNumberAttr[i]).Add(i)
2012 Объявляет — TArray<float> PScaleArray;
2013 Вызывает PScaleArray.SetNum(NumPoints)
2014 Цикл — for (int32 i = 0; i < NumPoints; ++i)
2016   Записывает в PScaleArray[i] значение PointScaleAttr[i]
2019 Объявляет — const TArray<float> OriginalPScaleArray = PScaleArray;
2026 Объявляет — TSet<int32> GlobalProcessedPoints;
2027 Вызывает GlobalProcessedPoints.Reserve(NumPoints)
2029 Цикл — for (int32 RampIdx = 0; RampIdx < NumRamps; ++RampIdx)
2031   Объявляет — const int32 LookupGeneration = RampIdx + 1;
2032   Объявляет — const bool bIsLastRamp = (RampIdx == NumRamps - 1);
2033   Объявляет — const FRichCurve* RichCurve = MeshBuilderParams.BranchRadius.GenerationRamps[RampIdx].Ramp.GetRichCurveConst();
2034   Если (!RichCurve)
2036     Переходит к следующей итерации — continue;
2039   Объявляет — float MinPScale = TNumericLimits<float>::Max();
2040   Объявляет — float MaxPScale = TNumericLimits<float>::Lowest();
2043   Объявляет — TArray<int32> GenerationPoints;
2044   Цикл — for (int32 BranchIdx = 0; BranchIdx < NumBranches; ++BranchIdx)
2046     Объявляет — const int32 BranchGen = BranchHierarchyNumberAttr[BranchIdx];
2047     Если (BranchGen == LookupGeneration || (bIsLastRamp && BranchGen > LookupGeneration))
2049       Перебор — for (const int32 Pt : BranchPointsAttr[BranchIdx])
2051         Если (BranchGen == LookupGeneration && OriginalPScaleArray.IsValidIndex(Pt))
2053           Записывает в MinPScale значение FMath::Min(MinPScale, OriginalPScaleArray[Pt])
2054           Записывает в MaxPScale значение FMath::Max(MaxPScale, OriginalPScaleArray[Pt])
2057         Если (!GlobalProcessedPoints.Contains(Pt))
2059           Вызывает GenerationPoints.Add(Pt)
2065   Если (GenerationPoints.IsEmpty())
2067     Переходит к следующей итерации — continue;
2071   Вызывает GlobalProcessedPoints.Append(GenerationPoints)
2076   Если (MaxPScale <= 0.0f || FMath::IsNearlyEqual(MinPScale, MaxPScale))
2078     Переходит к следующей итерации — continue;
2083   Объявляет — TSet<int32> ExclusionSet(GenerationPoints);
2085   Перебор — for (const int32 GenPt : GenerationPoints)
2087     Объявляет — const float BasePScale = OriginalPScaleArray[GenPt];
2090     Объявляет — const float RelativeT = FMath::GetRangePct(MinPScale, MaxPScale, BasePScale);
2091     Объявляет — const float RampVal = RichCurve->Eval(FMath::Clamp(RelativeT, 0.0f, 1.0f));
2092     Объявляет — const float AdjustedScale = RampVal * MaxPScale;
2093     Объявляет — const float Ratio = AdjustedScale / BasePScale;
2095     Записывает в PScaleArray[GenPt] значение FMath::Lerp(MinPScale, MaxPScale, RampVal)
2098     Объявляет — const int32 BudNum = PointBudNumberAttr[GenPt];
2099     Объявляет — const TArray<int32>* DirectChildren = BudToChildBranches.Find(BudNum);
2100     Если (!DirectChildren)
2102       Переходит к следующей итерации — continue;
2105     Объявляет — TArray<int32> AllChildBranchIndices = *DirectChildren;
2106     Перебор — for (const int32 ChildBranchIdx : *DirectChildren)
2108       Перебор — for (const int32 SubChildBranchNumber : BranchChildrenAttr[ChildBranchIdx])
2110         Если (const int32* SubChildIdx = BranchNumberToIndex.Find(SubChildBranchNumber))
2112           Вызывает AllChildBranchIndices.Add(*SubChildIdx)
2118     Перебор — for (const int32 ChildBranchIdx : AllChildBranchIndices)
2120       Перебор — for (const int32 ChildPt : BranchPointsAttr[ChildBranchIdx])
2122         Объявляет — bool bAlreadyInSet;
2123         Вызывает ExclusionSet.Add(ChildPt, &bAlreadyInSet)
2124         Если (!bAlreadyInSet)
2126           Обновляет PScaleArray[ChildPt] операцией *= с Ratio
2134 Цикл — for (int32 i = 0; i < NumPoints; ++i)
2136   Записывает в PointScaleAttr[i] значение PScaleArray[i]
```

<a id="sym-311426"></a>

## FPVMeshBuilder::ApplyBranchGenerationScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 2140 · function

```
void FPVMeshBuilder::ApplyBranchGenerationScales(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

AST · строки 2140–2189

```
2142 Если (MeshBuilderParams.BranchRadius.GenerationScales.IsEmpty())
2144   Завершает вызов без значения
2147 Объявляет — auto BranchPointsAttr = PV::FBranchPointsAttribute::FindAttribute(OutCollection);
2148 Объявляет — auto BranchHierarchyNumberAttr = PV::FBranchHierarchyNumberAttribute::FindAttribute(OutCollection);
2149 Объявляет — auto PointScaleAttr = PV::FPointScaleAttribute::FindAttribute(OutCollection);
2151 Если (!BranchPointsAttr.IsValid() || !BranchHierarchyNumberAttr.IsValid() || !PointScaleAttr.IsValid())
2153   Завершает вызов без значения
2156 Объявляет — const int32 NumBranches = BranchPointsAttr.Num();
2157 Объявляет — const int32 NumScaleEntries = MeshBuilderParams.BranchRadius.GenerationScales.Num();
2162 Объявляет — TArray<int32> SortedBranchIndices;
2163 Вызывает SortedBranchIndices.Reserve(NumBranches)
2164 Цикл — for (int32 i = 0; i < NumBranches; ++i)
2164   Вызывает SortedBranchIndices.Add(i)
2165 Вызывает SortedBranchIndices.Sort([&BranchHierarchyNumberAttr](int32 A, int32 B) { return BranchHierarchyNumberAttr[A] < BranchHierarchyNumberAttr[B]; })
2170 Объявляет — TSet<int32> ProcessedPoints;
2171 Вызывает ProcessedPoints.Reserve(PointScaleAttr.Num())
2173 Перебор — for (const int32 BranchIdx : SortedBranchIndices)
2175   Объявляет — const int32 BranchGen = BranchHierarchyNumberAttr[BranchIdx];
2176   Объявляет — const int32 EntryIdx = FMath::Clamp(BranchGen - 1, 0, NumScaleEntries - 1);
2177   Объявляет — const float ScaleFactor = MeshBuilderParams.BranchRadius.GenerationScales[EntryIdx].Scale;
2179   Перебор — for (const int32 Pt : BranchPointsAttr[BranchIdx])
2181     Объявляет — bool bAlreadyProcessed;
2182     Вызывает ProcessedPoints.Add(Pt, &bAlreadyProcessed)
2183     Если (!bAlreadyProcessed)
2185       Обновляет PointScaleAttr[Pt] операцией *= с ScaleFactor
```

<a id="sym-311427"></a>

## FPVMeshBuilder::ApplyBranchGenerationScales::__anon828f04c31202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 2166 · function

```
FPVMeshBuilder::ApplyBranchGenerationScales::__anon828f04c31202(int32 A, int32 B)
```

Лямбда AST · строки 2166–2168

```
2165 Захват лямбды — [&BranchHierarchyNumberAttr]
2167 Возвращает BranchHierarchyNumberAttr[A] < BranchHierarchyNumberAttr[B]
```

<a id="sym-311428"></a>

## FPVMeshBuilder::ApplyMinRadius

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.cpp, строка 2191 · function

```
void FPVMeshBuilder::ApplyMinRadius(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

AST · строки 2191–2227

```
2193 Если (FMath::IsNearlyZero(MeshBuilderParams.BranchRadius.MinRadius))
2195   Завершает вызов без значения
2198 Объявляет — auto PointScaleAttr = PV::FPointScaleAttribute::FindAttribute(OutCollection);
2199 Если (!PointScaleAttr.IsValid() || PointScaleAttr.Num() == 0)
2201   Завершает вызов без значения
2204 Объявляет — float AbsMin = TNumericLimits<float>::Max();
2205 Объявляет — float AbsMax = TNumericLimits<float>::Lowest();
2206 Цикл — for (int32 i = 0; i < PointScaleAttr.Num(); ++i)
2208   Объявляет — const float Scale = PointScaleAttr[i];
2209   Записывает в AbsMin значение FMath::Min(AbsMin, Scale)
2210   Записывает в AbsMax значение FMath::Max(AbsMax, Scale)
2213 Если (FMath::IsNearlyEqual(AbsMin, AbsMax))
2215   Завершает вызов без значения
2221 Объявляет — const float MinRadius = MeshBuilderParams.BranchRadius.MinRadius * 100;
2222 Цикл — for (int32 i = 0; i < PointScaleAttr.Num(); ++i)
2224   Объявляет — const float T = FMath::GetRangePct(AbsMin, AbsMax, PointScaleAttr[i]);
2225   Записывает в PointScaleAttr[i] значение FMath::Lerp(MinRadius, AbsMax, T)
```

<a id="sym-311429"></a>

## FDisplacementData::FDisplacementData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 78 · function

```
FDisplacementData::FDisplacementData(const TArrayView<const float> & InValues,const int32 InWidth,const int32 InHeight)
```

AST · строки 78–83

```
79 Инициализирует — : Values(InValues) , TextureWidth(InWidth) , TextureHeight(InHeight)
82 Пустое тело функции.
```

<a id="sym-311430"></a>

## FPVMeshGenerator::FPVMeshGenerator

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 94 · function

```
FPVMeshGenerator::FPVMeshGenerator(const int32 InVerticesCount,const int32 InTriangleCount,TArray<FLocalDynamicMeshData> * InMeshesDatas)
```

AST · строки 94–99

```
95 Инициализирует — : VerticesCount(InVerticesCount) , TriangleCount(InTriangleCount) , MeshesDatas(InMeshesDatas)
98 Пустое тело функции.
```

<a id="sym-311431"></a>

## FPVMeshGenerator::Generate

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 101 · function

```
FMeshShapeGenerator & FPVMeshGenerator::Generate()
```

Границы Ctags · строки 101–132

```
103 Вызывает SetBufferSizes(VerticesCount, TriangleCount, VerticesCount, TriangleCount)
105 Объявляет — int32 VertexIndex = 0;
106 Объявляет — int32 FaceIndex = 0;
107 Цикл — for (auto MeshIndex = MeshesDatas->Num() - 1; MeshIndex >= 0; --MeshIndex)
109   Объявляет — const FLocalDynamicMeshData& MeshesData = (*MeshesDatas)[MeshIndex];
110   Перебор — for (const FIntVector4& Triangle : MeshesData.Triangles)
112     Объявляет — const FIntVector4 OffsetTriangle = Triangle + FIntVector4(VertexIndex);
113     Объявляет — const UE::Geometry::FIndex3i Indices = FIntVector(OffsetTriangle);
114     Записывает в Triangles[FaceIndex] значение Indices
115     Записывает в TriangleUVs[FaceIndex] значение Indices
116     Записывает в TriangleNormals[FaceIndex] значение Indices
117     Записывает в TrianglePolygonIDs[FaceIndex] значение OffsetTriangle.W
118     Операция — ++FaceIndex
120   Перебор — for (const FLocalDynamicMeshData::FVertex& Vertex : MeshesData.Vertices)
122     Записывает в Vertices[VertexIndex] значение static_cast<FVector>(Vertex.Position)
123     Записывает в Normals[VertexIndex] значение Vertex.Normal
124     Записывает в NormalParentVertex[VertexIndex] значение VertexIndex
125     Записывает в UVs[VertexIndex] значение Vertex.UV
126     Записывает в UVParentVertex[VertexIndex] значение VertexIndex
127     Операция — ++VertexIndex
131 Возвращает *this
```

<a id="sym-311432"></a>

## FPVMeshBuilder::GenerateGeometryCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 144 · prototype

```
void FPVMeshBuilder::GenerateGeometryCollection(const FManagedArrayCollection & InSkeletonCollection,const FManagedArrayCollection & InPlantProfileCollection,const FPVMeshBuilderParams & MeshBuilderParams,FGeometryCollection & OutGeometryCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311389)

<a id="sym-311433"></a>

## FPVMeshBuilder::AddPointsToSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 147 · prototype

```
void FPVMeshBuilder::AddPointsToSkeleton(FManagedArrayCollection & OutCollection,int32 SkeletonResolution)
```

[Разбор связанной реализации](symbols-0312.md#sym-311391)

<a id="sym-311434"></a>

## FPVMeshBuilder::ApplyNoiseToSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 149 · prototype

```
void FPVMeshBuilder::ApplyNoiseToSkeleton(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311394)

<a id="sym-311435"></a>

## FPVMeshBuilder::GenerateDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 151 · prototype

```
void FPVMeshBuilder::GenerateDynamicMesh(FManagedArrayCollection & Collection,const FManagedArrayCollection & InPlantProfileCollection,const FPVMeshBuilderParams & MeshBuilderParams,TObjectPtr<UDynamicMesh> & OutMesh)
```

[Разбор связанной реализации](symbols-0312.md#sym-311399)

<a id="sym-311436"></a>

## FPVMeshBuilder::ExtractDisplacementData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 154 · prototype

```
bool FPVMeshBuilder::ExtractDisplacementData(const TObjectPtr<UTexture2D> & Texture,TArray<float> & OutValues,FString & OutError)
```

[Разбор связанной реализации](symbols-0312.md#sym-311422)

<a id="sym-311437"></a>

## FPVMeshBuilder::CollectHardPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 157 · prototype

```
TSet<int32> FPVMeshBuilder::CollectHardPoints(const PV::Facades::FBranchFacade & BranchFacade,const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FPlantFacade & PlantFacade,PV::FPointNjordPixelIndexAttributeConstView NjordPixelIndexAttribute)
```

[Разбор связанной реализации](symbols-0312.md#sym-311401)

<a id="sym-311438"></a>

## FPVMeshBuilder::ComputePointGradients

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 160 · prototype

```
TSet<int32> FPVMeshBuilder::ComputePointGradients(PV::FPointHullGradientAttributeConstView HullGradientAttribute,PV::FPointMainTrunkGradientAttributeConstView MainTrunkGradientAttribute,PV::FPointGroundGradientAttributeConstView GroundGradientAttribute,PV::FPointScaleGradientAttributeConstView ScaleGradientAttribute,const FPVMeshBuilderParams & MeshBuilderParams,const TSet<int32> & HardPoints,const float MaxPointScale,TArray<float> & OutMeshDivisionsGradients,TArray<float> & OutDeltaModifiers)
```

[Разбор связанной реализации](symbols-0312.md#sym-311403)

<a id="sym-311439"></a>

## FPVMeshBuilder::GetMaxDeltaBetweenHardPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 168 · prototype

```
float FPVMeshBuilder::GetMaxDeltaBetweenHardPoints(const PV::Facades::FBranchFacade & BranchFacade,const PV::Facades::FPointFacade & PointFacade,const TSet<int32> & HardPoints)
```

[Разбор связанной реализации](symbols-0312.md#sym-311404)

<a id="sym-311440"></a>

## FPVMeshBuilder::PerformPathSimplification

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 171 · prototype

```
void FPVMeshBuilder::PerformPathSimplification(const PV::Facades::FBranchFacade & BranchFacade,const PV::Facades::FPointFacade & PointFacade,const FPVMeshBuilderParams & MeshBuilderParams,const float MaxPointScale,const TSet<int32> & HardPoints,const TArray<float> & DeltaModifiers,TSet<int32> & InOutPointsToRemove)
```

[Разбор связанной реализации](symbols-0312.md#sym-311405)

<a id="sym-311441"></a>

## FPVMeshBuilder::ComputeMeshDivisions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 176 · prototype

```
TArray<int32> FPVMeshBuilder::ComputeMeshDivisions(const PV::Facades::FBranchFacade & BranchFacade,const FPVMeshBuilderParams & MeshBuilderParams,const TArray<float> & MeshDivisionsGradients,const int32 PointCount)
```

[Разбор связанной реализации](symbols-0312.md#sym-311408)

<a id="sym-311442"></a>

## FPVMeshBuilder::TriangulateRings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 179 · prototype

```
void FPVMeshBuilder::TriangulateRings(const TArray<int32> & PreviousIndices,const TArray<int32> & CurrentIndices,int32 & InOutPolyGroupIndex,FLocalDynamicMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311409)

<a id="sym-311443"></a>

## FPVMeshBuilder::GetProfileMultiplier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 182 · prototype

```
float FPVMeshBuilder::GetProfileMultiplier(const TArray<float> & InProfilePoints,const float ProfileUV_U)
```

[Разбор связанной реализации](symbols-0312.md#sym-311410)

<a id="sym-311444"></a>

## FPVMeshBuilder::GetPointsIndicesToFoliageIndicesMap

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 184 · prototype

```
TMap<int32,TArray<int32>> FPVMeshBuilder::GetPointsIndicesToFoliageIndicesMap(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311411)

<a id="sym-311445"></a>

## FPVMeshBuilder::ComputePointUVData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 186 · prototype

```
FMeshPointUVData FPVMeshBuilder::ComputePointUVData(int32 PointIndex,int32 BranchPointIndex,bool bPrimitiveIsTrunk,const TArray<int32> & PrimitivePoints,const PV::Facades::FPointFacade & PointFacade,const TManagedArray<FVector3f> & PointPositions,float PointScale)
```

[Разбор связанной реализации](symbols-0312.md#sym-311413)

<a id="sym-311446"></a>

## FPVMeshBuilder::GenerateBranchMeshData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 190 · prototype

```
void FPVMeshBuilder::GenerateBranchMeshData(const bool bPrimitiveIsTrunk,const int32 GenerationNumber,int32 BranchIndex,const TArray<int32> & PrimitivePoints,const FDisplacementData & DisplacementData,const FPVMeshBuilderParams & MeshBuilderParams,const TArray<int32> & TargetMeshDivisions,const FManagedArrayCollection & Collection,const FManagedArrayCollection & InPlantProfileCollection,FLocalDynamicMeshData & OutLocalMeshData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311414)

<a id="sym-311447"></a>

## FPVMeshBuilder::UpdateFoliagePivotPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 195 · prototype

```
void FPVMeshBuilder::UpdateFoliagePivotPoints(const TSet<int32> & PointsToRemove,FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311416)

<a id="sym-311448"></a>

## FPVMeshBuilder::GetLocalDynamicMeshData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 197 · prototype

```
void FPVMeshBuilder::GetLocalDynamicMeshData(FManagedArrayCollection & Collection,const FManagedArrayCollection & InPlantProfileCollection,const FPVMeshBuilderParams & MeshBuilderParams,TArray<FLocalDynamicMeshData> & MeshesData)
```

[Разбор связанной реализации](symbols-0312.md#sym-311419)

<a id="sym-311449"></a>

## FPVMeshBuilder::ApplyDaVinciRule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 200 · prototype

```
void FPVMeshBuilder::ApplyDaVinciRule(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311423)

<a id="sym-311450"></a>

## FPVMeshBuilder::ApplyBranchGenerationRamps

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 202 · prototype

```
void FPVMeshBuilder::ApplyBranchGenerationRamps(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311425)

<a id="sym-311451"></a>

## FPVMeshBuilder::ApplyBranchGenerationScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 204 · prototype

```
void FPVMeshBuilder::ApplyBranchGenerationScales(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311426)

<a id="sym-311452"></a>

## FPVMeshBuilder::ApplyMinRadius

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVMeshBuilder.h, строка 206 · prototype

```
void FPVMeshBuilder::ApplyMinRadius(FManagedArrayCollection & OutCollection,const FPVMeshBuilderParams & MeshBuilderParams)
```

[Разбор связанной реализации](symbols-0312.md#sym-311428)

<a id="sym-311453"></a>

## FPVObjectInteraction::GetTriangleNormal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVObjectInteraction.cpp, строка 21 · function

```
FVector FPVObjectInteraction::GetTriangleNormal(FMeshDescriptionTriangleMeshAdapter & Mesh,const int32 TID,TOptional<FVector> BaryCoords)
```

AST · строки 21–35

```
23 Если (Mesh.HasNormals() && BaryCoords.IsSet())
25   Объявляет — FVector3f NormalA, NormalB, NormalC;
26   Вызывает Mesh.GetTriNormals(TID, NormalA, NormalB, NormalC)
27   Возвращает FVector(BaryCoords->X * NormalA + BaryCoords->Y * NormalB + BaryCoords->Z * NormalC).GetUnsafeNormal()
29 Иначе
31   Объявляет — FVector VertexA, VertexB, VertexC;
32   Вызывает Mesh.GetTriVertices(TID, VertexA, VertexB, VertexC)
33   Возвращает UE::Geometry::VectorUtil::Normal(VertexA, VertexB, VertexC)
```

<a id="sym-311454"></a>

## FPVObjectInteraction::ObjectInteraction

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVObjectInteraction.cpp, строка 37 · function

```
void FPVObjectInteraction::ObjectInteraction(FManagedArrayCollection & OutCollection,FPVColliderParams Collider)
```

AST с фрагментами · строки 37–332

```
39 Объявляет — const FTransform& Transform = Collider.Transform;
41 Объявляет — const UStaticMesh* ColliderMesh = Collider.Mesh.LoadSynchronous();
42 Если (!ColliderMesh)
44   Завершает вызов без значения
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Объявляет — const FMeshDescription* MeshDescription = ColliderMesh->GetMeshDescription(0);
49   Объявляет — FMeshDescriptionTriangleMeshAdapter Mesh(MeshDescription);
50   Объявляет — UE::Geometry::TMeshAABBTree3 Octree(&Mesh);
52   Объявляет — PV::Facades::FPointFacade PointFacade(OutCollection);
53   Объявляет — PV::Facades::FBranchFacade BranchFacade(OutCollection);
54   Объявляет — PV::Facades::FFoliageFacade FoliageFacade(OutCollection);
55   Объявляет — PV::Facades::FBudVectorsFacade BudVectorFacade = PV::Facades::FBudVectorsFacade(OutCollection);
57   Объявляет — TArray<bool> PointsToRemove;
58   Вызывает PointsToRemove.Init(false, PointFacade.GetElementCount())
59   Объявляет — TArray<bool> BranchesToRemove;
60   Вызывает BranchesToRemove.Init(false, BranchFacade.GetElementCount())
62   Объявляет — TManagedArray<FVector3f>& PointPositions = PointFacade.ModifyPositions();
63   Объявляет — TManagedArray<TArray<FVector3f>>& BudDirections = BudVectorFacade.ModifyBudDirections();
65   Объявляет — const auto ApplyOffsetToBranchSuccessors = [&](const int32 BranchIndex, const FVector3f& Offset) { const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex); for (int32 BranchPointIndex = 1; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex) { PointPositions[BranchPoints[BranchPointIndex]] += Offset; } const TArray<int32> BranchChildren = BranchFacade.GetChildren(BranchIndex); for (int32 BranchChild : BranchChildren) { const int32 ChildIndex = BranchFacade.GetBranchNumbers().Find(BranchChild); if (ChildIndex != INDEX_NONE) { const TArray<int32>& ChildBranchPoints = BranchFacade.GetPoints(ChildIndex); for (int32 ChildBranchPointIndex = 1; ChildBranchPointIndex < ChildBranchPoints.Num(); ++ChildBranchPointIndex) { PointPositions[ChildBranchPoints[ChildBranchPointIndex]] += Offset; } } } };
88   Объявляет — const auto RemoveBranchSuccessors = [&](const int32 BranchIndex) { BranchesToRemove[BranchIndex] = true; for (const int32 BranchPoint : BranchFacade.GetPoints(BranchIndex)) { PointsToRemove[BranchPoint] = true; } const TArray<int32> BranchChildren = BranchFacade.GetChildren(BranchIndex); for (int32 BranchChild : BranchChildren) { const int32 ChildIndex = BranchFacade.GetBranchNumbers().Find(BranchChild); if (ChildIndex != INDEX_NONE) { BranchesToRemove[ChildIndex] = true; for (const int32 ChildBranchPoint : BranchFacade.GetPoints(ChildIndex)) { PointsToRemove[ChildBranchPoint] = true; } } } };
111   Объявляет — const bool bIsTrimCollider = Collider.CollisionType == EPVCollisionType::TRIM_INSIDE || Collider.CollisionType == EPVCollisionType::TRIM_OUTSIDE;
113   Объявляет — TArray<int32> BranchIndices;
114   Вызывает BranchIndices.Reserve(BranchFacade.GetElementCount())
115   Вызывает BranchFacade.GetSortedBranchIndicesByHierarchy(BranchIndices)
117   Перебор — for (int32 BranchIndex : BranchIndices)
119     Вызывает PVE_OUTER_LOOP_DEBUG_CHECK(break)
121     Если (bIsTrimCollider && BranchesToRemove[BranchIndex])
123       Переходит к следующей итерации — continue;
126     Объявляет — const TArray<int32> BranchPoints = BranchFacade.GetPoints(BranchIndex);
127     Цикл — for (int32 BranchPointIndex = 1; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex)
129       Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex - 1];
130       Объявляет — const int32 NextPointIndex = BranchPoints[BranchPointIndex];
132       Если (bIsTrimCollider && PointsToRemove[PointIndex])
134         Переходит к следующей итерации — continue;
137       Объявляет — const FVector PointPosition = static_cast<FVector>(PointPositions[PointIndex]);
138       Объявляет — const FVector NextPointPosition = static_cast<FVector>(PointPositions[NextPointIndex]);
139       Объявляет — const FVector SegmentVector = NextPointPosition - PointPosition;
141       Объявляет — FRay3d Ray(PointPosition, SegmentVector);
142       Объявляет — FRay3d InverseRay(Transform.InverseTransformPosition(Ray.Origin), Transform.InverseTransformVector(Ray.Direction));
144       Объявляет — const float PointLFR = PointFacade.GetLengthFromRoot(PointIndex);
146       Объявляет — const double MaxLength = SegmentVector.Length();
147       Объявляет — const FVector MaxLengthVector = Ray.Direction * MaxLength;
148       Объявляет — const double InverseMaxLength = Transform.InverseTransformVector(MaxLengthVector).Length();
150       Объявляет — int32 HitTriangle = INDEX_NONE;
151       Объявляет — FVector BaryCoords;
152       Если (double RayT; Octree.FindNearestHitTriangle(InverseRay, RayT, HitTriangle, BaryCoords, {InverseMaxLength}))
154         Объявляет — const FVector HitNormal = Transform.TransformVectorNoScale(GetTriangleNormal(Mesh, HitTriangle, BaryCoords)). GetSafeNormal(UE_SMALL_NUMBER, FVector::UpVector);
156         Объявляет — const FVector InvertedNormal = -HitNormal;
158         Если (Collider.CollisionType == EPVCollisionType::AVOID)
160           Объявляет — const float PointScale = PointFacade.GetPointScale(PointIndex);
162           Объявляет — const FVector HitPoint = Transform.TransformPosition(InverseRay.PointAt(RayT));
163           Объявляет — const double DistanceAfterHit = FVector::Distance(HitPoint, Ray.PointAt(MaxLength));
165           Объявляет — const FVector BiNormal = FVector::CrossProduct(Ray.Direction, InvertedNormal);
166           Объявляет — const FVector Tangent = FVector::CrossProduct(InvertedNormal, BiNormal).GetSafeNormal(UE_SMALL_NUMBER, FVector::UpVector);
168           Объявляет — const FVector AvoidanceOffset = Tangent * DistanceAfterHit * (FMath::Abs(FVector::DotProduct(Ray.Direction, InvertedNormal)) + 1);
169           Объявляет — const FVector AvoidancePosition = HitPoint + AvoidanceOffset + HitNormal * PointScale;
170           Объявляет — const FVector AvoidanceDirection = (AvoidancePosition - PointPosition).GetSafeNormal(UE_SMALL_NUMBER, FVector::DownVector);
172           Объявляет — const FVector OffsetPosition = PointPosition + AvoidanceDirection * FVector::Distance(PointPosition, NextPointPosition);
173           Объявляет — const FVector3f Offset = FVector3f(OffsetPosition - NextPointPosition);
175           Вызывает PVE_LOOP_DEBUG_PARAMS_START()
176           Вызывает PVE_LOOP_DEBUG_DIRECTION_PARAM("Ray", Ray.Origin, MaxLengthVector)
177           Вызывает PVE_LOOP_DEBUG_DIRECTION_PARAM("Hit Normal", HitPoint, HitNormal)
178           Вызывает PVE_LOOP_DEBUG_DIRECTION_PARAM("Avoidance Offset", HitPoint, AvoidanceOffset)
179           Вызывает PVE_LOOP_DEBUG_DIRECTION_PARAM("Avoidance Direction", NextPointPosition, AvoidanceDirection)
180           Вызывает PVE_LOOP_DEBUG_VECTOR_PARAM("Avoidance Vector", PointPosition, AvoidancePosition)
181           Вызывает PVE_LOOP_DEBUG_DIRECTION_PARAM("Offset", NextPointPosition, OffsetPosition - NextPointPosition)
182           Вызывает PVE_LOOP_DEBUG_PARAMS_END()
184           Вызывает PVE_LOOP_DEBUG_STEP(break)
186           Объявляет — const float SmoothnessFactor = 1.1f + (1.0f - Collider.SmoothnessFactor);
188           Объявляет — const int32 StartIndex = FMath::Max(1, BranchPointIndex - Collider.SmoothnessAmount);
189           Объявляет — FVector3f PreviousSiblingPosition;
190           Цикл — for (int32 SiblingPointIndex = StartIndex; SiblingPointIndex < BranchPointIndex; ++SiblingPointIndex)
192             Объявляет — const int32 SiblingPoint = BranchPoints[SiblingPointIndex];
193             Объявляет — const int32 NextSiblingPoint = BranchPoints[SiblingPointIndex + 1];
195             Объявляет — const float SiblingPointLFR = PointFacade.GetLengthFromRoot(SiblingPoint);
196             Объявляет — const float NextSiblingPointLFR = PointFacade.GetLengthFromRoot(NextSiblingPoint);
198             Объявляет — const FVector3f PointOffset = Offset / FMath::Pow(SmoothnessFactor, BranchPointIndex - SiblingPointIndex);
200             Если (SiblingPointIndex != StartIndex)
202               Объявляет — const FVector3f SiblingSegmentVector = PointPositions[SiblingPoint] - PreviousSiblingPosition;
203               Объявляет — const FQuat4f Rotation = FQuat4f::FindBetween(SiblingSegmentVector, SiblingSegmentVector + PointOffset);
205               Объявляет — TArray<FVector3f>& BudDirection = BudDirections[SiblingPoint];
206               Записывает в BudDirection[PV::Facades::BudDirectionsApical] значение Rotation.RotateVector(BudDirection[PV::Facades::BudDirectionsApical])
207               Записывает в BudDirection[PV::Facades::BudDirectionsAxillary] значение Rotation. RotateVector(BudDirection[PV::Facades::BudDirectionsAxillary])
209               Записывает в BudDirection[PV::Facades::BudDirectionsGuideCurve] значение Rotation.RotateVector( BudDirection[PV::Facades::BudDirectionsGuideCurve])
211               Записывает в BudDirection[PV::Facades::BudDirectionsUpVector] значение Rotation. RotateVector(BudDirection[PV::Facades::BudDirectionsUpVector])
215             Записывает в PreviousSiblingPosition значение PointPositions[SiblingPoint]
216             Обновляет PointPositions[SiblingPoint] операцией += с PointOffset
218             Объявляет — const TArray<int32> BranchChildren = BranchFacade.GetImmediateChildren(BranchIndex);
219             Перебор — for (int32 ChildBranch : BranchChildren)
221               Объявляет — const int32 ChildBranchIndex = BranchFacade.GetBranchNumbers().Find(ChildBranch);
222               Если (ChildBranchIndex != INDEX_NONE)
224                 Объявляет — const int32 RootPoint = BranchFacade.GetRootPoint(ChildBranchIndex);
225                 Объявляет — const float ChildRootPointLFR = PointFacade.GetLengthFromRoot(RootPoint);
226                 Если (ChildRootPointLFR >= SiblingPointLFR && ChildRootPointLFR < NextSiblingPointLFR)
228                   Вызывает ApplyOffsetToBranchSuccessors(ChildBranchIndex, PointOffset)
234           Цикл — for (int32 SiblingPointIndex = BranchPointIndex; SiblingPointIndex < BranchPoints.Num(); ++SiblingPointIndex)
236             Обновляет PointPositions[BranchPoints[SiblingPointIndex]] операцией += с Offset
239           Объявляет — const FQuat4f Rotation = FQuat4f::FindBetween(FVector3f(SegmentVector), FVector3f(SegmentVector) + Offset);
241           Объявляет — TArray<FVector3f>& BudDirection = BudDirections[NextPointIndex];
242           Записывает в BudDirection[PV::Facades::BudDirectionsApical] значение Rotation.RotateVector(BudDirection[PV::Facades::BudDirectionsApical])
243           Записывает в BudDirection[PV::Facades::BudDirectionsAxillary] значение Rotation.RotateVector(BudDirection[PV::Facades::BudDirectionsAxillary])
244           Записывает в BudDirection[PV::Facades::BudDirectionsGuideCurve] значение Rotation.RotateVector(BudDirection[PV::Facades::BudDirectionsGuideCurve])
245           Записывает в BudDirection[PV::Facades::BudDirectionsUpVector] значение Rotation.RotateVector(BudDirection[PV::Facades::BudDirectionsUpVector])
247           Объявляет — const TArray<int32> BranchChildren = BranchFacade.GetImmediateChildren(BranchIndex);
248           Перебор — for (int32 ChildBranch : BranchChildren)
250             Объявляет — const int32 ChildBranchIndex = BranchFacade.GetBranchNumbers().Find(ChildBranch);
251             Если (ChildBranchIndex != INDEX_NONE)
253               Объявляет — const int32 RootPoint = BranchFacade.GetRootPoint(ChildBranchIndex);
254               Если (PointFacade.GetLengthFromRoot(RootPoint) > PointLFR)
256                 Вызывает ApplyOffsetToBranchSuccessors(ChildBranchIndex, Offset)
261         Иначе
261           Если (bIsTrimCollider)
263             Объявляет — const double RayDot = FVector::DotProduct(Ray.Direction, HitNormal);
264             Если (Collider.CollisionType == EPVCollisionType::TRIM_OUTSIDE ? RayDot > 0 : RayDot < 0)
266               Цикл — for (int32 SiblingPointIndex = BranchPointIndex; SiblingPointIndex < BranchPoints.Num(); ++SiblingPointIndex)
268                 Записывает в PointsToRemove[BranchPoints[SiblingPointIndex]] значение true
270               Если (BranchPointIndex <= 1)
272                 Записывает в PointsToRemove[BranchPoints[0]] значение true
273                 Записывает в BranchesToRemove[BranchIndex] значение true
276               Объявляет — const float Ratio = static_cast<float>(BranchPointIndex) / static_cast<float>(BranchPoints.Num());
279               Цикл — for (int32 Index = !BranchFacade.IsTrunk(BranchIndex); Index <= BranchPointIndex; ++Index)
281                 Вызывает PointFacade.SetPointScale(BranchPoints[Index], PointFacade.GetPointScale(BranchPoints[Index]) * Ratio)
284               Перебор — for (int32 ChildBranch : BranchFacade.GetChildren(BranchIndex))
286                 Если (const int32 ChildBranchIndex = BranchFacade.GetBranchNumbers().Find(ChildBranch); ChildBranchIndex != INDEX_NONE)
288                   Объявляет — const TArray<int32>& ChildBranchPoints = BranchFacade.GetPoints(ChildBranchIndex);
289                   Цикл — for (int32 ChildBranchPointIndex = 1; ChildBranchPointIndex < ChildBranchPoints.Num(); ++ChildBranchPointIndex)
291                     Объявляет — const int32 ChildBranchPoint = ChildBranchPoints[ChildBranchPointIndex];
292                     Вызывает PointFacade.SetPointScale(ChildBranchPoint, PointFacade.GetPointScale(ChildBranchPoint) * Ratio)
298               Объявляет — const TArray<int32> BranchChildren = BranchFacade.GetImmediateChildren(BranchIndex);
299               Перебор — for (int32 ChildBranch : BranchChildren)
301                 Объявляет — const int32 ChildBranchIndex = BranchFacade.GetBranchNumbers().Find(ChildBranch);
302                 Если (ChildBranchIndex != INDEX_NONE)
304                   Объявляет — const int32 RootPoint = BranchFacade.GetRootPoint(ChildBranchIndex);
305                   Объявляет — const float ChildRootPointLFR = PointFacade.GetLengthFromRoot(RootPoint);
306                   Если (ChildRootPointLFR >= PointLFR)
308                     Вызывает RemoveBranchSuccessors(ChildBranchIndex)
313               Выходит из ближайшего цикла или switch — break;
321   Если (bIsTrimCollider)
323     Объявляет — TArray<bool> FoliageInstancesToRemove;
324     Вызывает PV::Facades::FTreeFacade::RemoveEntriesAndReIndexAttributes( OutCollection, PointsToRemove, BranchesToRemove, FoliageInstancesToRemove )
```

<a id="sym-311455"></a>

## FPVObjectInteraction::ObjectInteraction::__anon0d8fac260102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVObjectInteraction.cpp, строка 66 · function

```
FPVObjectInteraction::ObjectInteraction::__anon0d8fac260102(const int32 BranchIndex, const FVector3f& Offset)
```

Лямбда AST · строки 66–86

```
65 Захват лямбды — [&]
67 Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
68 Цикл — for (int32 BranchPointIndex = 1; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex)
70   Обновляет PointPositions[BranchPoints[BranchPointIndex]] операцией += с Offset
73 Объявляет — const TArray<int32> BranchChildren = BranchFacade.GetChildren(BranchIndex);
74 Перебор — for (int32 BranchChild : BranchChildren)
76   Объявляет — const int32 ChildIndex = BranchFacade.GetBranchNumbers().Find(BranchChild);
77   Если (ChildIndex != INDEX_NONE)
79     Объявляет — const TArray<int32>& ChildBranchPoints = BranchFacade.GetPoints(ChildIndex);
80     Цикл — for (int32 ChildBranchPointIndex = 1; ChildBranchPointIndex < ChildBranchPoints.Num(); ++ChildBranchPointIndex)
82       Обновляет PointPositions[ChildBranchPoints[ChildBranchPointIndex]] операцией += с Offset
```

<a id="sym-311456"></a>

## FPVObjectInteraction::ObjectInteraction::__anon0d8fac260202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVObjectInteraction.cpp, строка 89 · function

```
FPVObjectInteraction::ObjectInteraction::__anon0d8fac260202(const int32 BranchIndex)
```

Лямбда AST · строки 89–109

```
88 Захват лямбды — [&]
90 Записывает в BranchesToRemove[BranchIndex] значение true
91 Перебор — for (const int32 BranchPoint : BranchFacade.GetPoints(BranchIndex))
93   Записывает в PointsToRemove[BranchPoint] значение true
96 Объявляет — const TArray<int32> BranchChildren = BranchFacade.GetChildren(BranchIndex);
97 Перебор — for (int32 BranchChild : BranchChildren)
99   Объявляет — const int32 ChildIndex = BranchFacade.GetBranchNumbers().Find(BranchChild);
100   Если (ChildIndex != INDEX_NONE)
102     Записывает в BranchesToRemove[ChildIndex] значение true
103     Перебор — for (const int32 ChildBranchPoint : BranchFacade.GetPoints(ChildIndex))
105       Записывает в PointsToRemove[ChildBranchPoint] значение true
```

<a id="sym-311457"></a>

## FPVObjectInteraction::GetTriangleNormal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVObjectInteraction.h, строка 11 · prototype

```
FVector FPVObjectInteraction::GetTriangleNormal(FMeshDescriptionTriangleMeshAdapter & Mesh,const int32 TID,TOptional<FVector> BaryCoords=TOptional<FVector> ())
```

[Разбор связанной реализации](symbols-0312.md#sym-311453)

<a id="sym-311458"></a>

## FPVObjectInteraction::ObjectInteraction

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVObjectInteraction.h, строка 17 · prototype

```
void FPVObjectInteraction::ObjectInteraction(FManagedArrayCollection & OutCollection,FPVColliderParams Collider)
```

[Разбор связанной реализации](symbols-0312.md#sym-311454)

<a id="sym-311459"></a>

## PV::ComputePointScales_SmoothTaper

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.cpp, строка 7 · function

```
void PV::ComputePointScales_SmoothTaper(const FComputePointScales_SmoothTaperAttributes & InAttributes,float MaxTaperRateMultiplier)
```

AST · строки 7–122

```
9 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputePointScales_SmoothTaper)
11 Если (!InAttributes.IsValid())
13   Завершает вызов без значения
16 Объявляет — using namespace PV::PlantTraversalHelper;
18 Вызывает RecursiveWalkBranches<int32>( InAttributes.BranchParentNumber, InAttributes.BranchChildren, InAttributes.BranchNumber, INDEX_NONE, [&](int32 BranchIndex, int32& ParentBranch)->EForEachResult { const TArray<int32>& BranchPoints = InAttributes.BranchPoints[BranchIndex]; if (BranchPoints.Num() < 2) { return EForEachResult::Continue; } const bool bIsRootBranch = ParentBranch == INDEX_NONE; int32 StartIndex = bIsRootBranch ? 0 : 1; // For non-root branches, the junction (index 0) is shared with the parent and already updated by it. // Use it as the taper left anchor only when its scale is lower than the child's first own point, // which would otherwise create an upward scale jump at the junction. const float JunctionScale = InAttributes.PointScale[BranchPoints[0]]; const float ChildFirstPointScale = InAttributes.PointScale[BranchPoints[StartIndex]]; const bool bUseJunctionAsAnchor = !bIsRootBranch && JunctionScale > 0 && JunctionScale < ChildFirstPointScale; const int32 AnchorIndex = bUseJunctionAsAnchor ? 0 : StartIndex; float CurrentPointScale = InAttributes.PointScale[BranchPoints[AnchorIndex]]; float CurrentLengthFromRoot = InAttributes.PointLengthFromRoot[BranchPoints[AnchorIndex]]; if (CurrentPointScale <= 0) { for (int32 i = StartIndex; i < BranchPoints.Num(); ++i) { const float PointScale = InAttributes.PointScale[BranchPoints[i]]; if (PointScale > 0) { CurrentPointScale = PointScale; CurrentLengthFromRoot = InAttributes.PointLengthFromRoot[BranchPoints[i]]; for (int32 j = StartIndex; j < i; ++j) { InAttributes.PointScale[BranchPoints[j]] = CurrentPointScale; } StartIndex = i; break; } } } const float TipTargetScale = 0.01f; const float TipLengthFromRoot = InAttributes.PointLengthFromRoot[BranchPoints.Last()]; int32 BranchPointIndex = bUseJunctionAsAnchor ? 0 : StartIndex; while (BranchPointIndex < BranchPoints.Num() - 1) { float NextValidScale = -1; float NextValidScale_LengthFromRoot = -1; int32 NextValidScale_Index = INDEX_NONE; for (int32 i = BranchPointIndex + 1; i < BranchPoints.Num(); ++i) { const int32 PointIndex = BranchPoints[i]; const float PointScale = InAttributes.PointScale[PointIndex]; if (PointScale > 0 && PointScale <= CurrentPointScale) { const float CandidateLengthFromRoot = InAttributes.PointLengthFromRoot[PointIndex]; const float RemainingLength = FMath::Max(TipLengthFromRoot - CurrentLengthFromRoot, UE_SMALL_NUMBER); const float DistToCandidate = FMath::Max(CandidateLengthFromRoot - CurrentLengthFromRoot, UE_SMALL_NUMBER); const float ExpectedTaperRate = (CurrentPointScale - TipTargetScale) / RemainingLength; const float ImpliedTaperRate = (CurrentPointScale - PointScale) / DistToCandidate; if (ImpliedTaperRate <= MaxTaperRateMultiplier * ExpectedTaperRate) { NextValidScale = PointScale; NextValidScale_LengthFromRoot = CandidateLengthFromRoot; NextValidScale_Index = i; break; } } } if (NextValidScale_Index == INDEX_NONE) { NextValidScale = 0.01f; NextValidScale_Index = BranchPoints.Num() - 1; NextValidScale_LengthFromRoot = InAttributes.PointLengthFromRoot[BranchPoints[NextValidScale_Index]]; InAttributes.PointScale[BranchPoints[NextValidScale_Index]] = NextValidScale; } for (int32 i = BranchPointIndex + 1; i < NextValidScale_Index; ++i) { const int32 PointIndex = BranchPoints[i]; const float PointLengthFromRoot = InAttributes.PointLengthFromRoot[PointIndex]; const float Alpha = FMath::GetMappedRangeValueClamped(FVector2D(CurrentLengthFromRoot, NextValidScale_LengthFromRoot), FVector2D(0, 1), PointLengthFromRoot); const float PointScale = FMath::Lerp(CurrentPointScale, NextValidScale, Alpha); InAttributes.PointScale[PointIndex] = PointScale; } CurrentPointScale = NextValidScale; CurrentLengthFromRoot = NextValidScale_LengthFromRoot; BranchPointIndex = NextValidScale_Index; } ParentBranch = BranchIndex; return EForEachResult::Continue; } )
```

<a id="sym-311460"></a>

## PV::ComputePointScales_SmoothTaper::__anon530789750102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.cpp, строка 24 · function

```
EForEachResult PV::ComputePointScales_SmoothTaper::__anon530789750102(int32 BranchIndex, int32& ParentBranch)
```

Лямбда AST · строки 24–120

```
23 Захват лямбды — [&]
25 Объявляет — const TArray<int32>& BranchPoints = InAttributes.BranchPoints[BranchIndex];
26 Если (BranchPoints.Num() < 2)
28   Возвращает EForEachResult::Continue
31 Объявляет — const bool bIsRootBranch = ParentBranch == INDEX_NONE;
33 Объявляет — int32 StartIndex = bIsRootBranch ? 0 : 1;
38 Объявляет — const float JunctionScale = InAttributes.PointScale[BranchPoints[0]];
39 Объявляет — const float ChildFirstPointScale = InAttributes.PointScale[BranchPoints[StartIndex]];
40 Объявляет — const bool bUseJunctionAsAnchor = !bIsRootBranch && JunctionScale > 0 && JunctionScale < ChildFirstPointScale;
41 Объявляет — const int32 AnchorIndex = bUseJunctionAsAnchor ? 0 : StartIndex;
43 Объявляет — float CurrentPointScale = InAttributes.PointScale[BranchPoints[AnchorIndex]];
44 Объявляет — float CurrentLengthFromRoot = InAttributes.PointLengthFromRoot[BranchPoints[AnchorIndex]];
45 Если (CurrentPointScale <= 0)
47   Цикл — for (int32 i = StartIndex; i < BranchPoints.Num(); ++i)
49     Объявляет — const float PointScale = InAttributes.PointScale[BranchPoints[i]];
50     Если (PointScale > 0)
52       Записывает в CurrentPointScale значение PointScale
53       Записывает в CurrentLengthFromRoot значение InAttributes.PointLengthFromRoot[BranchPoints[i]]
54       Цикл — for (int32 j = StartIndex; j < i; ++j)
56         Записывает в InAttributes.PointScale[BranchPoints[j]] значение CurrentPointScale
58       Записывает в StartIndex значение i
59       Выходит из ближайшего цикла или switch — break;
64 Объявляет — const float TipTargetScale = 0.01f;
65 Объявляет — const float TipLengthFromRoot = InAttributes.PointLengthFromRoot[BranchPoints.Last()];
67 Объявляет — int32 BranchPointIndex = bUseJunctionAsAnchor ? 0 : StartIndex;
68 Цикл с условием — while (BranchPointIndex < BranchPoints.Num() - 1)
70   Объявляет — float NextValidScale = -1;
71   Объявляет — float NextValidScale_LengthFromRoot = -1;
72   Объявляет — int32 NextValidScale_Index = INDEX_NONE;
74   Цикл — for (int32 i = BranchPointIndex + 1; i < BranchPoints.Num(); ++i)
76     Объявляет — const int32 PointIndex = BranchPoints[i];
77     Объявляет — const float PointScale = InAttributes.PointScale[PointIndex];
78     Если (PointScale > 0 && PointScale <= CurrentPointScale)
80       Объявляет — const float CandidateLengthFromRoot = InAttributes.PointLengthFromRoot[PointIndex];
81       Объявляет — const float RemainingLength = FMath::Max(TipLengthFromRoot - CurrentLengthFromRoot, UE_SMALL_NUMBER);
82       Объявляет — const float DistToCandidate = FMath::Max(CandidateLengthFromRoot - CurrentLengthFromRoot, UE_SMALL_NUMBER);
83       Объявляет — const float ExpectedTaperRate = (CurrentPointScale - TipTargetScale) / RemainingLength;
84       Объявляет — const float ImpliedTaperRate = (CurrentPointScale - PointScale) / DistToCandidate;
85       Если (ImpliedTaperRate <= MaxTaperRateMultiplier * ExpectedTaperRate)
87         Записывает в NextValidScale значение PointScale
88         Записывает в NextValidScale_LengthFromRoot значение CandidateLengthFromRoot
89         Записывает в NextValidScale_Index значение i
90         Выходит из ближайшего цикла или switch — break;
95   Если (NextValidScale_Index == INDEX_NONE)
97     Записывает в NextValidScale значение 0.01f
98     Записывает в NextValidScale_Index значение BranchPoints.Num() - 1
99     Записывает в NextValidScale_LengthFromRoot значение InAttributes.PointLengthFromRoot[BranchPoints[NextValidScale_Index]]
100     Записывает в InAttributes.PointScale[BranchPoints[NextValidScale_Index]] значение NextValidScale
103   Цикл — for (int32 i = BranchPointIndex + 1; i < NextValidScale_Index; ++i)
105     Объявляет — const int32 PointIndex = BranchPoints[i];
106     Объявляет — const float PointLengthFromRoot = InAttributes.PointLengthFromRoot[PointIndex];
107     Объявляет — const float Alpha = FMath::GetMappedRangeValueClamped(FVector2D(CurrentLengthFromRoot, NextValidScale_LengthFromRoot), FVector2D(0, 1), PointLengthFromRoot);
108     Объявляет — const float PointScale = FMath::Lerp(CurrentPointScale, NextValidScale, Alpha);
109     Записывает в InAttributes.PointScale[PointIndex] значение PointScale
112   Записывает в CurrentPointScale значение NextValidScale
113   Записывает в CurrentLengthFromRoot значение NextValidScale_LengthFromRoot
114   Записывает в BranchPointIndex значение NextValidScale_Index
117 Записывает в ParentBranch значение BranchIndex
119 Возвращает EForEachResult::Continue
```

<a id="sym-311461"></a>

## PV::ComputePointScales_UserTrunkScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.cpp, строка 124 · function

```
void PV::ComputePointScales_UserTrunkScale(const FComputePointScales_UserTrunkScaleAttributes & InAttributes,float TrunkScale,const FRichCurve * TaperProfile)
```

AST · строки 124–142

```
130 Если (!InAttributes.IsValid())
132   Завершает вызов без значения
135 Цикл — for (int32 PointIndex = 0; PointIndex < InAttributes.PointScale.Num(); ++PointIndex)
137   Объявляет — const float PlantGradient = InAttributes.PlantGradient[PointIndex];
138   Записывает в InAttributes.PointScale[PointIndex] значение TaperProfile ? TaperProfile->Eval(PlantGradient) * TrunkScale : InAttributes.PlantGradient[PointIndex] * TrunkScale
```

<a id="sym-311462"></a>

## PV::ComputePointScales_MaxScaleAsTrunkScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.cpp, строка 144 · function

```
void PV::ComputePointScales_MaxScaleAsTrunkScale(const FComputePointScales_MaxScaleAsTrunkScale & InAttributes,float ScaleMultiplier,const FRichCurve * TaperProfile)
```

AST · строки 144–192

```
150 Если (!InAttributes.IsValid())
152   Завершает вызов без значения
155 Вызывает PV::PlantTraversalHelper::ForEachPlant( InAttributes.BranchPlantNumber, [&](int32 PlantNumber) -> PV::PlantTraversalHelper::EForEachResult { float MaxScale = 0.f; PV::PlantTraversalHelper::ForEachPlantPoint( InAttributes.BranchPlantNumber, InAttributes.BranchPoints, InAttributes.BranchParentNumber, PlantNumber, [&](int32 /*BranchIndex*/, int32 PointIndex) -> PV::PlantTraversalHelper::EForEachResult { MaxScale = FMath::Max(MaxScale, InAttributes.PointScale[PointIndex]); return PV::PlantTraversalHelper::EForEachResult::Continue; } ); MaxScale *= ScaleMultiplier; PV::PlantTraversalHelper::ForEachPlantPoint( InAttributes.BranchPlantNumber, InAttributes.BranchPoints, InAttributes.BranchParentNumber, PlantNumber, [&](int32 /*BranchIndex*/, int32 PointIndex) -> PV::PlantTraversalHelper::EForEachResult { const float PlantGradient = InAttributes.PlantGradient[PointIndex]; InAttributes.PointScale[PointIndex] = TaperProfile ? TaperProfile->Eval(PlantGradient) * MaxScale : InAttributes.PlantGradient[PointIndex] * MaxScale; return PV::PlantTraversalHelper::EForEachResult::Continue; } ); return PV::PlantTraversalHelper::EForEachResult::Continue; } )
```

<a id="sym-311463"></a>

## PV::ComputePointScales_MaxScaleAsTrunkScale::__anon530789750202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.cpp, строка 158 · function

```
PV::PlantTraversalHelper::EForEachResult PV::ComputePointScales_MaxScaleAsTrunkScale::__anon530789750202(int32 PlantNumber)
```

Лямбда AST · строки 158–190

```
157 Захват лямбды — [&]
159 Объявляет — float MaxScale = 0.f;
160 Вызывает PV::PlantTraversalHelper::ForEachPlantPoint( InAttributes.BranchPlantNumber, InAttributes.BranchPoints, InAttributes.BranchParentNumber, PlantNumber, [&](int32 /*BranchIndex*/, int32 PointIndex) -> PV::PlantTraversalHelper::EForEachResult { MaxScale = FMath::Max(MaxScale, InAttributes.PointScale[PointIndex]); return PV::PlantTraversalHelper::EForEachResult::Continue; } )
172 Обновляет MaxScale операцией *= с ScaleMultiplier
174 Вызывает PV::PlantTraversalHelper::ForEachPlantPoint( InAttributes.BranchPlantNumber, InAttributes.BranchPoints, InAttributes.BranchParentNumber, PlantNumber, [&](int32 /*BranchIndex*/, int32 PointIndex) -> PV::PlantTraversalHelper::EForEachResult { const float PlantGradient = InAttributes.PlantGradient[PointIndex]; InAttributes.PointScale[PointIndex] = TaperProfile ? TaperProfile->Eval(PlantGradient) * MaxScale : InAttributes.PlantGradient[PointIndex] * MaxScale; return PV::PlantTraversalHelper::EForEachResult::Continue; } )
189 Возвращает PV::PlantTraversalHelper::EForEachResult::Continue
```

<a id="sym-311464"></a>

## PV::ComputePointScales_MaxScaleAsTrunkScale::__anon530789750202::__anon530789750302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.cpp, строка 166 · function

```
PV::PlantTraversalHelper::EForEachResult PV::ComputePointScales_MaxScaleAsTrunkScale::__anon530789750202::__anon530789750302(int32 , int32 PointIndex)
```

Лямбда AST · строки 166–169

```
165 Захват лямбды — [&]
167 Записывает в MaxScale значение FMath::Max(MaxScale, InAttributes.PointScale[PointIndex])
168 Возвращает PV::PlantTraversalHelper::EForEachResult::Continue
```

<a id="sym-311465"></a>

## PV::ComputePointScales_MaxScaleAsTrunkScale::__anon530789750202::__anon530789750402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.cpp, строка 180 · function

```
PV::PlantTraversalHelper::EForEachResult PV::ComputePointScales_MaxScaleAsTrunkScale::__anon530789750202::__anon530789750402(int32 , int32 PointIndex)
```

Лямбда AST · строки 180–186

```
179 Захват лямбды — [&]
181 Объявляет — const float PlantGradient = InAttributes.PlantGradient[PointIndex];
182 Записывает в InAttributes.PointScale[PointIndex] значение TaperProfile ? TaperProfile->Eval(PlantGradient) * MaxScale : InAttributes.PlantGradient[PointIndex] * MaxScale
185 Возвращает PV::PlantTraversalHelper::EForEachResult::Continue
```

<a id="sym-311466"></a>

## PV::FComputePointScales_SmoothTaperAttributes::FComputePointScales_SmoothTaperAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 22 · function

```
PV::FComputePointScales_SmoothTaperAttributes::FComputePointScales_SmoothTaperAttributes(PV::FPointScaleAttributeView InPointScale,PV::FPointLengthFromRootAttributeConstView InPointLengthFromRoot,PV::FBranchPointsAttributeConstView InBranchPoints,PV::FBranchParentNumberAttributeConstView InBranchParentNumber,PV::FBranchChildrenAttributeConstView InBranchChildren,PV::FBranchNumberAttributeConstView InBranchNumber)
```

AST · строки 22–36

```
29 Инициализирует — : PointScale(InPointScale) , PointLengthFromRoot(InPointLengthFromRoot) , BranchPoints(InBranchPoints) , BranchParentNumber(InBranchParentNumber) , BranchChildren(InBranchChildren) , BranchNumber(InBranchNumber)
35 Пустое тело функции.
```

<a id="sym-311467"></a>

## PV::FComputePointScales_SmoothTaperAttributes::FComputePointScales_SmoothTaperAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 38 · function

```
PV::FComputePointScales_SmoothTaperAttributes::FComputePointScales_SmoothTaperAttributes(FManagedArrayCollection & InCollection)
```

AST · строки 38–46

```
39 Инициализирует — : PointScale(PV::FPointScaleAttribute::FindAttribute(InCollection)) , PointLengthFromRoot(PV::FPointLengthFromRootAttribute::FindAttribute(InCollection)) , BranchPoints(PV::FBranchPointsAttribute::FindAttribute(InCollection)) , BranchParentNumber(PV::FBranchParentNumberAttribute::FindAttribute(InCollection)) , BranchChildren(PV::FBranchChildrenAttribute::FindAttribute(InCollection)) , BranchNumber(PV::FBranchNumberAttribute::FindAttribute(InCollection))
45 Пустое тело функции.
```

<a id="sym-311468"></a>

## PV::FComputePointScales_SmoothTaperAttributes::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 48 · function

```
bool PV::FComputePointScales_SmoothTaperAttributes::IsValid() const
```

Возвращает результат ValidateAttributeCollection с аргументами  PointScale, PointLengthFromRoot, BranchPoints, BranchParentNumber, BranchChildren, BranchNumber . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–58

```
50 Возвращает ValidateAttributeCollection( PointScale, PointLengthFromRoot, BranchPoints, BranchParentNumber, BranchChildren, BranchNumber )
```

<a id="sym-311469"></a>

## PV::ComputePointScales_SmoothTaper

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 64 · prototype

```
void PV::ComputePointScales_SmoothTaper(const FComputePointScales_SmoothTaperAttributes & InAttributes,float MaxTaperRateMultiplier=3.0f)
```

[Разбор связанной реализации](symbols-0312.md#sym-311459)

Комментарий исходника

```
Smooths the existing point scales across the branch hierarchy and writes the results back to the PointScale attribute.
Expects the PointScale attribute to already contain valid scale values prior to calling this function.
MaxTaperRateMultiplier controls how aggressively anomalous values are rejected: lower = stricter smoothing.
```

<a id="sym-311470"></a>

## PV::FComputePointScales_UserTrunkScaleAttributes::FComputePointScales_UserTrunkScaleAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 74 · function

```
PV::FComputePointScales_UserTrunkScaleAttributes::FComputePointScales_UserTrunkScaleAttributes(FPointScaleAttributeView InPointScale,FPointPlantGradientAttributeConstView InPlantGradient)
```

AST · строки 74–79

```
77 Инициализирует — : PointScale(InPointScale) , PlantGradient(InPlantGradient)
79 Пустое тело функции.
```

<a id="sym-311471"></a>

## PV::FComputePointScales_UserTrunkScaleAttributes::FComputePointScales_UserTrunkScaleAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 81 · function

```
PV::FComputePointScales_UserTrunkScaleAttributes::FComputePointScales_UserTrunkScaleAttributes(FManagedArrayCollection & InCollection)
```

AST · строки 81–84

```
82 Инициализирует — : PointScale(FPointScaleAttribute::FindAttribute(InCollection)) , PlantGradient(FPointPlantGradientAttribute::FindAttribute(InCollection))
84 Пустое тело функции.
```

<a id="sym-311472"></a>

## PV::FComputePointScales_UserTrunkScaleAttributes::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 86 · function

```
bool PV::FComputePointScales_UserTrunkScaleAttributes::IsValid() const
```

Возвращает результат ValidateAttributeCollection с аргументами  PointScale, PlantGradient . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–92

```
88 Возвращает ValidateAttributeCollection( PointScale, PlantGradient )
```

<a id="sym-311473"></a>

## PV::ComputePointScales_UserTrunkScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 97 · prototype

```
void PV::ComputePointScales_UserTrunkScale(const FComputePointScales_UserTrunkScaleAttributes & InAttributes,float TrunkScale,const FRichCurve * TaperProfile)
```

[Разбор связанной реализации](symbols-0312.md#sym-311461)

Комментарий исходника

```
Sets each point's scale to TaperProfile(PlantGradient) * TrunkScale, where TaperProfile is evaluated at each point's PlantGradient to shape the taper.
If TaperProfile is null, falls back to PlantGradient * TrunkScale.
```

<a id="sym-311474"></a>

## PV::FComputePointScales_MaxScaleAsTrunkScale::FComputePointScales_MaxScaleAsTrunkScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 111 · function

```
PV::FComputePointScales_MaxScaleAsTrunkScale::FComputePointScales_MaxScaleAsTrunkScale(FPointScaleAttributeView InPointScale,FPointPlantGradientAttributeConstView InPlantGradient,FBranchPlantNumberAttributeConstView InBranchPlantNumber,FBranchPointsAttributeConstView InBranchPoints,FBranchParentNumberAttributeConstView InBranchParentNumber)
```

AST · строки 111–123

```
117 Инициализирует — : PointScale(InPointScale) , PlantGradient(InPlantGradient) , BranchPlantNumber(InBranchPlantNumber) , BranchPoints(InBranchPoints) , BranchParentNumber(InBranchParentNumber)
122 Пустое тело функции.
```

<a id="sym-311475"></a>

## PV::FComputePointScales_MaxScaleAsTrunkScale::FComputePointScales_MaxScaleAsTrunkScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 125 · function

```
PV::FComputePointScales_MaxScaleAsTrunkScale::FComputePointScales_MaxScaleAsTrunkScale(FManagedArrayCollection & InCollection)
```

AST · строки 125–132

```
126 Инициализирует — : PointScale(FPointScaleAttribute::FindAttribute(InCollection)) , PlantGradient(FPointPlantGradientAttribute::FindAttribute(InCollection)) , BranchPlantNumber(FBranchPlantNumberAttribute::FindAttribute(InCollection)) , BranchPoints(FBranchPointsAttribute::FindAttribute(InCollection)) , BranchParentNumber(FBranchParentNumberAttribute::FindAttribute(InCollection))
131 Пустое тело функции.
```

<a id="sym-311476"></a>

## PV::FComputePointScales_MaxScaleAsTrunkScale::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 134 · function

```
bool PV::FComputePointScales_MaxScaleAsTrunkScale::IsValid() const
```

Возвращает результат ValidateAttributeCollection с аргументами  PointScale, PlantGradient, BranchPlantNumber, BranchPoints, BranchParentNumber . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–143

```
136 Возвращает ValidateAttributeCollection( PointScale, PlantGradient, BranchPlantNumber, BranchPoints, BranchParentNumber )
```

<a id="sym-311477"></a>

## PV::ComputePointScales_MaxScaleAsTrunkScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRecomputePointScale.h, строка 148 · prototype

```
void PV::ComputePointScales_MaxScaleAsTrunkScale(const FComputePointScales_MaxScaleAsTrunkScale & InAttributes,float ScaleMultiplier,const FRichCurve * TaperProfile)
```

[Разбор связанной реализации](symbols-0312.md#sym-311462)

Комментарий исходника

```
Sets each point's scale to TaperProfile(PlantGradient) * (MaxPointScale * ScaleMultiplier), where MaxPointScale is the largest existing scale on the same plant.
If TaperProfile is null, falls back to PlantGradient * (MaxPointScale * ScaleMultiplier).
```

<a id="sym-311478"></a>

## PV::Facades::GatherBranchRemovalData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRemoveBranches.cpp, строка 16 · function

```
void PV::Facades::GatherBranchRemovalData(const FManagedArrayCollection & Collection,const FBranchFacade & InBranchFacade,const FPointFacade & InPointFacade,const FPlantFacade & InPlantFacade,const ERemoveBranchesBasis InBasis,TArray<float> & OutRemovalData)
```

AST · строки 16–120

```
19 Объявляет — const auto PointScaleAttribute = PV::FPointScaleAttribute::GetAttribute(Collection);
20 Объявляет — const auto BranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(Collection);
21 Объявляет — const auto BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::GetAttribute(Collection);
23 Объявляет — const int32 TotalNumberOfBranches = InBranchFacade.GetElementCount();
24 Вызывает OutRemovalData.Init(-1.0f, TotalNumberOfBranches)
26 Перебор — for (const TMap<int32, int32> PlantNumbersToTrunkIDs = InPlantFacade.GetPlantNumbersToTrunkIndicesMap(); const TPair<int32, int32> Pair : PlantNumbersToTrunkIDs)
29   Объявляет — const int32 PlantNumber = Pair.Key;
30   Объявляет — const int32 TrunkIndex = Pair.Value;
31   Объявляет — const TArray<int32> BranchIndices = InPlantFacade.GetBranchIndices(PlantNumber);
33   Вызывает check(TrunkIndex != INDEX_NONE)
35   Если (TrunkIndex == INDEX_NONE)
36     Переходит к следующей итерации — continue;
38   Объявляет — const TArray<int32>& TrunkPoints = InBranchFacade.GetPoints(TrunkIndex);
40   Вызывает check(TrunkPoints.Num() > 0)
42   Если (TrunkPoints.Num() == 0)
43     Переходит к следующей итерации — continue;
45   Объявляет — const int32 RootPointIndex = TrunkPoints[0];
46   Объявляет — const int32 RootHierarchyGeneration = InBranchFacade.GetHierarchyGenerationNumber(TrunkIndex);
47   Объявляет — const TArray<int>& RootBudDevelopment = InPointFacade.GetBudDevelopment(RootPointIndex);
49   Объявляет — float MaxValue = std::numeric_limits<float>::lowest();
51   Перебор — for (const int32 BranchIndex : BranchIndices)
53     Объявляет — const TArray<int32>& BranchPoints = InBranchFacade.GetPoints(BranchIndex);
55     Если (BranchPoints.Num() == 0)
57       Переходит к следующей итерации — continue;
60     Если (InPlantFacade.IsTrunkIndex(BranchIndex))
62       Переходит к следующей итерации — continue;
65     Если (InBasis == ERemoveBranchesBasis::Length)
67       Объявляет — const float BranchRootPointLFR = InPointFacade.GetLengthFromRoot(BranchPoints[0]);
68       Объявляет — const float BranchLastPointLFR = InPointFacade.GetLengthFromRoot(BranchPoints[BranchPoints.Num() - 1]);
70       Записывает в OutRemovalData[BranchIndex] значение BranchLastPointLFR - BranchRootPointLFR
72     Иначе
72       Если (InBasis == ERemoveBranchesBasis::Radius)
74         Записывает в OutRemovalData[BranchIndex] значение PV::AttributesHelper::GetBranchPointScale(PointScaleAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchIndex, 0)
76       Иначе
76         Если (InBasis == ERemoveBranchesBasis::Light)
78           Если (BranchPoints.Num() < 2)
80             Переходит к следующей итерации — continue;
83           Объявляет — const TArray<float>& PointBudLightDetected = InPointFacade.GetBudLightDetected(BranchPoints[BranchPoints.Num() - 2]);
86           Записывает в OutRemovalData[BranchIndex] значение PointBudLightDetected.Num() > BranchBudLightDetectedIndex ? PointBudLightDetected[BranchBudLightDetectedIndex] : -1.0f
90         Иначе
90           Если (InBasis == ERemoveBranchesBasis::Age)
92             Объявляет — const TArray<int>& PointBudDevelopment = InPointFacade.GetBudDevelopment(BranchPoints[BranchPoints.Num() - 1]);
94             Объявляет — const int RootBudAge = RootBudDevelopment[BudDevelopmentAgeIndex];
95             Записывает в OutRemovalData[BranchIndex] значение RootBudAge > 0 ? static_cast<float>(PointBudDevelopment[BudDevelopmentAgeIndex]) / static_cast<float>(RootBudAge) : -1.0f
99           Иначе
99             Если (InBasis == ERemoveBranchesBasis::Generation)
101               Объявляет — const int32 BranchHierarchyGeneration = InBranchFacade.GetHierarchyGenerationNumber(BranchIndex);
103               Если (BranchHierarchyGeneration > 0)
105                 Записывает в OutRemovalData[BranchIndex] значение RootHierarchyGeneration / static_cast<float>(BranchHierarchyGeneration)
109     Записывает в MaxValue значение FMath::Max(OutRemovalData[BranchIndex], MaxValue)
112   Если (MaxValue > 1)
114     Перебор — for (const int32 BranchIndex : BranchIndices)
116       Записывает в OutRemovalData[BranchIndex] значение OutRemovalData[BranchIndex] / MaxValue
```

<a id="sym-311479"></a>

## PV::Facades::FindBranchesToRemove

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRemoveBranches.cpp, строка 122 · function

```
void PV::Facades::FindBranchesToRemove(const FBranchFacade & InBranchFacade,const TArray<float> & RemovalData,const float & InThreshold,TArray<int> & OutBranchesToRemove)
```

AST · строки 122–136

```
125 Объявляет — const int32 NumBranches = InBranchFacade.GetElementCount();
126 Вызывает OutBranchesToRemove.Reserve(NumBranches / 2)
128 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumBranches; ++BranchIndex)
130   Если (const float Val = RemovalData[BranchIndex]; Val > 0.0f && Val < InThreshold)
133     Вызывает OutBranchesToRemove.Add(BranchIndex)
```

<a id="sym-311480"></a>

## FPVRemoveBranches::ApplyRemoveBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRemoveBranches.cpp, строка 139 · function

```
void FPVRemoveBranches::ApplyRemoveBranches(const ERemoveBranchesBasis InBasis,const float InThreshold,FManagedArrayCollection & OutCollection)
```

AST · строки 139–157

```
141 Объявляет — const PV::Facades::FBranchFacade BranchFacade(OutCollection);
142 Объявляет — const PV::Facades::FPointFacade PointFacade(OutCollection);
143 Объявляет — const PV::Facades::FPlantFacade PlantFacade(OutCollection);
145 Если (!PointFacade.IsValid() || !BranchFacade.IsValid())
147   Завершает вызов без значения
150 Объявляет — TArray<float> OutRemovalData;
151 Вызывает GatherBranchRemovalData(OutCollection, BranchFacade, PointFacade, PlantFacade, InBasis, OutRemovalData)
153 Объявляет — TArray<int> OutBranchesToRemove;
154 Вызывает FindBranchesToRemove(BranchFacade, OutRemovalData, InThreshold, OutBranchesToRemove)
156 Вызывает PV::Facades::FTreeFacade::RemoveBranches(BranchFacade, OutBranchesToRemove, OutCollection)
```

<a id="sym-311481"></a>

## FPVRemoveBranches::ApplyRemoveBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRemoveBranches.h, строка 22 · prototype

```
void FPVRemoveBranches::ApplyRemoveBranches(const ERemoveBranchesBasis InBasis,const float InThreshold,FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311480)

<a id="sym-311482"></a>

## FPVRotateBranches::ApplyRotateBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRotateBranches.cpp, строка 8 · function

```
void FPVRotateBranches::ApplyRotateBranches(const FPVRotateBranchesParams & InRotateBranchesParams,FManagedArrayCollection & OutCollection)
```

AST · строки 8–121

```
10 Объявляет — using namespace PV::Transform;
12 Объявляет — const FRotateBranchPointsAttributeCollection Attributes(OutCollection);
13 Если (!Attributes.IsValid())
15   Завершает вызов без значения
18 Объявляет — PV::FBudDevelopmentAttributeConstView BudDevelopmentAttribute = PV::FBudDevelopmentAttribute::FindAttribute(OutCollection);
19 Объявляет — PV::FPointLengthFromRootAttributeConstView PointLengthFromRootAttribute = PV::FPointLengthFromRootAttribute::FindAttribute(OutCollection);
20 Если (!PV::ValidateAttributeCollection(BudDevelopmentAttribute, PointLengthFromRootAttribute))
22   Завершает вызов без значения
25 Объявляет — PV::FPointPlantGradientAttributeView PointPlantGradientAttribute = PV::FPointPlantGradientAttribute::AddAttribute(OutCollection);
26 Вызывает PV::AttributesHelper::ComputePointPlantGradient({ PointPlantGradientAttribute, Attributes.BranchPoints, Attributes.BranchParentNumber, Attributes.BranchNumber, Attributes.BranchChildren })
35 Объявляет — const int32 StartGeneration = InRotateBranchesParams.StartGeneration;
36 Объявляет — const int32 EndGeneration = InRotateBranchesParams.NumGenerations <= 0 ? MAX_int32 : InRotateBranchesParams.StartGeneration + InRotateBranchesParams.NumGenerations;
40 Объявляет — FRandomStream RandomStream(InRotateBranchesParams.RandomSeed);
41 Объявляет — int32 CurrentBranchIndex = INDEX_NONE;
43 Перебор — for (const int32 TrunkIndex : PV::PlantTraversalHelper::GetTrunkIndices(Attributes.BranchParentNumber))
45   Объявляет — const TArray<int32>& CurrentBranchPoints = Attributes.BranchPoints[TrunkIndex];
46   Если (CurrentBranchPoints.Num() == 0)
48     Переходит к следующей итерации — continue;
51   Операция — struct FPointState { int32 PrevBranchIndex = INDEX_NONE; int32 PrevBranchPointIndex = INDEX_NONE; float RotationSign = 1; }
58   Объявляет — const auto CalcRotationFunction = [&](const FRotateBranchPointParams& Params, FRotateBranchPointResult& Result, FPointState& PointState) { if (Params.BranchIndex != CurrentBranchIndex) { CurrentBranchIndex = Params.BranchIndex; } if (PointState.PrevBranchIndex != Params.BranchIndex && Params.BranchIndex != TrunkIndex) { const int32 Generation = BudDevelopmentAttribute[Params.PointIndex].Generation; if (Generation < StartGeneration || Generation > EndGeneration) { return; } const float PlantGradient = PointPlantGradientAttribute[Params.ParentPointIndex]; const float BranchGradient = PV::AttributesHelper::GetBranchPointBranchGradient(PointLengthFromRootAttribute, Attributes.BranchPoints, PointState.PrevBranchIndex, PointState.PrevBranchPointIndex); const float PlantGradientMultiplier = InRotateBranchesParams.PlantGradientMultiplier.EditorCurveData.Eval(1.f - PlantGradient); const float BranchGradientMultiplier = InRotateBranchesParams.BranchGradientMultiplier.EditorCurveData.Eval(1.f - BranchGradient); float BlendedMultiplier = 0.f; switch (InRotateBranchesParams.GradientBlendMode) { case EPVGradientBlendMode::Multiply: BlendedMultiplier = PlantGradientMultiplier * BranchGradientMultiplier; break; case EPVGradientBlendMode::Add: BlendedMultiplier = FMath::Clamp(PlantGradientMultiplier + BranchGradientMultiplier, -1, 1); break; case EPVGradientBlendMode::Min: BlendedMultiplier = FMath::Min(PlantGradientMultiplier, BranchGradientMultiplier); break; case EPVGradientBlendMode::Max: BlendedMultiplier = FMath::Max(PlantGradientMultiplier, BranchGradientMultiplier); break; case EPVGradientBlendMode::Lerp: default: BlendedMultiplier = FMath::Lerp(PlantGradientMultiplier, BranchGradientMultiplier, InRotateBranchesParams.BranchGradientBias); break; } const float RandomAngleRad = InRotateBranchesParams.Randomness > 0 ? RandomStream.FRandRange(-UE_PI, UE_PI) * InRotateBranchesParams.Randomness : 0.f; const float RotationDeg = (FMath::DegreesToRadians(InRotateBranchesParams.Rotation * PointState.RotationSign) + RandomAngleRad) * BlendedMultiplier; const FVector3f ParentApicalNormalized = Attributes.BudDirection[Params.ParentPointIndex].Apical.GetSafeNormal(); if (!ParentApicalNormalized.IsNearlyZero()) { Result.Rotation = FQuat4f(ParentApicalNormalized, RotationDeg); } } if (InRotateBranchesParams.bAlternatingRotations && Params.ChildBranchIndices.Num() > 0) { PointState.RotationSign *= -1; } PointState.PrevBranchIndex = Params.BranchIndex; PointState.PrevBranchPointIndex = Params.BranchPointIndex; };
119   Вызывает RecursiveRotateBranchPoints<FPointState>(Attributes, TrunkIndex, FPointState(), CalcRotationFunction)
```

<a id="sym-311483"></a>

## FPVRotateBranches::ApplyRotateBranches::__anon988673440102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRotateBranches.cpp, строка 59 · function

```
FPVRotateBranches::ApplyRotateBranches::__anon988673440102(const FRotateBranchPointParams& Params, FRotateBranchPointResult& Result, FPointState& PointState)
```

Лямбда AST · строки 59–117

```
58 Захват лямбды — [&]
60 Если (Params.BranchIndex != CurrentBranchIndex)
62   Записывает в CurrentBranchIndex значение Params.BranchIndex
65 Если (PointState.PrevBranchIndex != Params.BranchIndex && Params.BranchIndex != TrunkIndex)
67   Объявляет — const int32 Generation = BudDevelopmentAttribute[Params.PointIndex].Generation;
68   Если (Generation < StartGeneration || Generation > EndGeneration)
70     Завершает вызов без значения
73   Объявляет — const float PlantGradient = PointPlantGradientAttribute[Params.ParentPointIndex];
74   Объявляет — const float BranchGradient = PV::AttributesHelper::GetBranchPointBranchGradient(PointLengthFromRootAttribute, Attributes.BranchPoints, PointState.PrevBranchIndex, PointState.PrevBranchPointIndex);
75   Объявляет — const float PlantGradientMultiplier = InRotateBranchesParams.PlantGradientMultiplier.EditorCurveData.Eval(1.f - PlantGradient);
76   Объявляет — const float BranchGradientMultiplier = InRotateBranchesParams.BranchGradientMultiplier.EditorCurveData.Eval(1.f - BranchGradient);
78   Объявляет — float BlendedMultiplier = 0.f;
79   Выбор ветви — switch (InRotateBranchesParams.GradientBlendMode)
81     Ветка EPVGradientBlendMode::Multiply
82       Записывает в BlendedMultiplier значение PlantGradientMultiplier * BranchGradientMultiplier
83       Выходит из ближайшего цикла или switch — break;
84     Ветка EPVGradientBlendMode::Add
85       Записывает в BlendedMultiplier значение FMath::Clamp(PlantGradientMultiplier + BranchGradientMultiplier, -1, 1)
86       Выходит из ближайшего цикла или switch — break;
87     Ветка EPVGradientBlendMode::Min
88       Записывает в BlendedMultiplier значение FMath::Min(PlantGradientMultiplier, BranchGradientMultiplier)
89       Выходит из ближайшего цикла или switch — break;
90     Ветка EPVGradientBlendMode::Max
91       Записывает в BlendedMultiplier значение FMath::Max(PlantGradientMultiplier, BranchGradientMultiplier)
92       Выходит из ближайшего цикла или switch — break;
93     Ветка EPVGradientBlendMode::Lerp
94     Ветка default
95       Записывает в BlendedMultiplier значение FMath::Lerp(PlantGradientMultiplier, BranchGradientMultiplier, InRotateBranchesParams.BranchGradientBias)
96       Выходит из ближайшего цикла или switch — break;
99   Объявляет — const float RandomAngleRad = InRotateBranchesParams.Randomness > 0 ? RandomStream.FRandRange(-UE_PI, UE_PI) * InRotateBranchesParams.Randomness : 0.f;
102   Объявляет — const float RotationDeg = (FMath::DegreesToRadians(InRotateBranchesParams.Rotation * PointState.RotationSign) + RandomAngleRad) * BlendedMultiplier;
103   Объявляет — const FVector3f ParentApicalNormalized = Attributes.BudDirection[Params.ParentPointIndex].Apical.GetSafeNormal();
104   Если (!ParentApicalNormalized.IsNearlyZero())
106     Записывает в Result.Rotation значение FQuat4f(ParentApicalNormalized, RotationDeg)
110 Если (InRotateBranchesParams.bAlternatingRotations && Params.ChildBranchIndices.Num() > 0)
112   Обновляет PointState.RotationSign операцией *= с -1
115 Записывает в PointState.PrevBranchIndex значение Params.BranchIndex
116 Записывает в PointState.PrevBranchPointIndex значение Params.BranchPointIndex
```

<a id="sym-311484"></a>

## FPVRotateBranchesParams::FPVRotateBranchesParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRotateBranches.h, строка 55 · function

```
FPVRotateBranchesParams::FPVRotateBranchesParams()
```

AST · строки 55–59

```
57 Вызывает PlantGradientMultiplier.InitializeLinearCurve()
58 Вызывает BranchGradientMultiplier.InitializeLinearCurve()
```

<a id="sym-311485"></a>

## FPVRotateBranches::ApplyRotateBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVRotateBranches.h, строка 64 · prototype

```
void FPVRotateBranches::ApplyRotateBranches(const FPVRotateBranchesParams & InRotateBranchesParams,FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311482)

<a id="sym-311486"></a>

## FPVScale::ApplyScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVScale.cpp, строка 11 · function

```
void FPVScale::ApplyScale(const float InManualScale,FManagedArrayCollection & OutCollection)
```

AST · строки 11–75

```
13 Объявляет — PV::Facades::FBranchFacade BranchFacade(OutCollection);
14 Объявляет — PV::Facades::FPointFacade PointFacade(OutCollection);
15 Объявляет — PV::Facades::FPlantFacade PlantFacade(OutCollection);
17 Если (!PointFacade.IsValid() || !BranchFacade.IsValid() || !PlantFacade.IsValid())
19   Завершает вызов без значения
22 Перебор — for (const TMap<int32, int32> PlantNumbersToTrunkIDs = PlantFacade.GetPlantNumbersToTrunkIndicesMap(); const TPair<int32, int32> Pair : PlantNumbersToTrunkIDs)
25   Объявляет — const int32 PlantNumber = Pair.Key;
26   Объявляет — const int32 TrunkIndex = Pair.Value;
27   Объявляет — const TArray<int32> BranchIndices = PlantFacade.GetBranchIndices(PlantNumber);
29   Вызывает check(TrunkIndex != INDEX_NONE)
31   Если (TrunkIndex == INDEX_NONE)
32     Переходит к следующей итерации — continue;
34   Объявляет — const TArray<int32>& TrunkPoints = BranchFacade.GetPoints(TrunkIndex);
36   Вызывает check(TrunkPoints.Num() > 0)
38   Если (TrunkPoints.Num() == 0)
39     Переходит к следующей итерации — continue;
41   Объявляет — const int32 RootPointIndex = TrunkPoints[0];
42   Объявляет — const FVector3f& PivotPos = PointFacade.GetPosition(RootPointIndex);
44   Перебор — for (const int32 BranchIndex : BranchIndices)
46     Объявляет — const bool IsFirstGeneration = BranchFacade.IsTrunk(BranchIndex);
47     Объявляет — const int SourceBudNumber = BranchFacade.GetBranchSourceBudNumber(BranchIndex);
49     Перебор — for (const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex); const int32& PointIndex : BranchPoints)
52       Объявляет — const int BudNumber = PointFacade.GetBudNumber(PointIndex);
54       Если (IsFirstGeneration || BudNumber != SourceBudNumber)
56         Объявляет — FVector3f PointPos = PointFacade.GetPosition(PointIndex);
57         Объявляет — float LFS = PointFacade.GetLengthFromSeed(PointIndex);
58         Объявляет — float LFR = PointFacade.GetLengthFromRoot(PointIndex);
60         Обновляет PointPos операцией -= с PivotPos
61         Обновляет PointPos операцией *= с InManualScale
62         Обновляет PointPos операцией += с PivotPos
64         Обновляет LFS операцией *= с InManualScale
65         Обновляет LFR операцией *= с InManualScale
67         Записывает в PointFacade.ModifyPositions()[PointIndex] значение PointPos
68         Записывает в PointFacade.ModifyLengthFromSeeds()[PointIndex] значение LFS
69         Записывает в PointFacade.ModifyLengthFromRoots()[PointIndex] значение LFR
70         Обновляет PointFacade.ModifyPointScales()[PointIndex] операцией *= с InManualScale
```

<a id="sym-311487"></a>

## FPVScale::ApplyScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVScale.h, строка 11 · prototype

```
void FPVScale::ApplyScale(const float InManualScale,FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311486)

<a id="sym-311488"></a>

## FPVConvertToSeedPointImplementation::FindNeighbours

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSeedGenerator.cpp, строка 11 · function

```
TArray<FTransform> FPVConvertToSeedPointImplementation::FindNeighbours(const FTransform & InTransform,const UPCGPointData * PointData,float MaxDist,int MaxPoints)
```

AST · строки 11–26

```
13 Объявляет — TArray<FTransform> Neighbours;
15 Объявляет — TConstPCGValueRange<FTransform> PointTransforms = PointData->GetConstTransformValueRange();
16 Перебор — for (const FTransform& Point : PointTransforms)
18   Если (Point.GetLocation() != InTransform.GetLocation() && Neighbours.Num() < MaxPoints && FVector::Dist(Point.GetLocation(), InTransform.GetLocation()) < MaxDist)
21     Вызывает Neighbours.Add(Point)
25 Возвращает Neighbours
```

<a id="sym-311489"></a>

## FPVConvertToSeedPointImplementation::SetBaseDirection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSeedGenerator.cpp, строка 28 · function

```
void FPVConvertToSeedPointImplementation::SetBaseDirection(const UPCGPointData * PointData,const FPVConvertToSeedPointParams & Params,TArray<TArray<FVector3f>> & DirectionArray,int PrimaryAxis)
```

AST · строки 28–102

```
30 Объявляет — TConstPCGValueRange<FTransform> PointTransforms = PointData->GetConstTransformValueRange();
32 Объявляет — float MinDistance = FLT_MAX;
33 Объявляет — float MaxDistance = -FLT_MAX;
35 Перебор — for (const FTransform& Point : PointTransforms)
37   Объявляет — float Distance = FVector::Dist(Point.GetLocation(), FVector::Zero());
39   Записывает в MinDistance значение FMath::Min(Distance, MinDistance)
40   Записывает в MaxDistance значение FMath::Max(Distance, MaxDistance)
43 Объявляет — int SeedPointCount = 0;
44 Перебор — for (const FTransform& Point : PointTransforms)
46   Объявляет — TArray<FTransform> Neighbours = FindNeighbours(Point, PointData, 200, 5);
47   Объявляет — FVector AvoidanceDirection = FVector::ZeroVector;
49   Перебор — for (const FTransform& Neighbour : Neighbours)
51     Объявляет — FVector NearAvoidanceDirection = (Point.GetLocation() - Neighbour.GetLocation()).GetSafeNormal();
52     Обновляет AvoidanceDirection операцией += с NearAvoidanceDirection
55   Если (!Neighbours.IsEmpty())
57     Записывает в AvoidanceDirection значение AvoidanceDirection / Neighbours.Num()
60   Объявляет — FVector ApicalDirection;
61   Объявляет — FVector AxillaryDirection;
62   Объявляет — FVector BorderAdjustedApicalDirection;
63   Объявляет — FVector UpVector;
64   Объявляет — FVector CentroidDirection = Point.GetLocation().GetSafeNormal();
67   Объявляет — float CenterReduction = FMath::GetMappedRangeValueClamped(FVector2f(0, MaxDistance), FVector2f(0, 1), FVector::Dist(Point.GetLocation(), FVector::Zero()));
69   Если (PrimaryAxis == 0)
71     Записывает в AxillaryDirection значение FMath::Lerp(CentroidDirection,AvoidanceDirection,Params.AvoidanceBias).GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector)
72     Записывает в ApicalDirection значение FVector::UpVector
73     Записывает в UpVector значение FVector::CrossProduct(AxillaryDirection,ApicalDirection)
75     Объявляет — FVector AxillaryAdjustedApicalDirection = FMath::Lerp(ApicalDirection,AxillaryDirection, Params.Avoidance);
76     Записывает в BorderAdjustedApicalDirection значение FMath::Lerp(ApicalDirection,AxillaryAdjustedApicalDirection,CenterReduction)
77     Записывает в BorderAdjustedApicalDirection значение FMath::Lerp(AxillaryAdjustedApicalDirection,BorderAdjustedApicalDirection,Params.AvoidanceCenterReduction)
79   Иначе
81     Записывает в ApicalDirection значение FVector::UpVector
82     Записывает в ApicalDirection значение FMath::Lerp(ApicalDirection,AvoidanceDirection,Params.Avoidance).GetSafeNormal(UE_SMALL_NUMBER, FVector::UpVector)
83     Записывает в UpVector значение FVector::RightVector
84     Записывает в AxillaryDirection значение FVector::CrossProduct(UpVector,ApicalDirection).GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector)
86     Записывает в BorderAdjustedApicalDirection значение ApicalDirection
92   Объявляет — FQuat Dihedral = FQuat::FindBetweenVectors(ApicalDirection, BorderAdjustedApicalDirection);
93   Записывает в AxillaryDirection значение Dihedral.RotateVector(AxillaryDirection)
94   Записывает в UpVector значение Dihedral.RotateVector(UpVector)
96   Записывает в ApicalDirection значение BorderAdjustedApicalDirection
98   Вызывает DirectionArray.Add(FPVBudDirection{ApicalDirection,AxillaryDirection,ApicalDirection, ApicalDirection, ApicalDirection, UpVector}.GetDataArray())
99   Операция — SeedPointCount++
```

<a id="sym-311490"></a>

## FPVConvertToSeedPointImplementation::FillCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSeedGenerator.cpp, строка 104 · function

```
void FPVConvertToSeedPointImplementation::FillCollection(FManagedArrayCollection & Collection,const FPVConvertToSeedPointParams & Settings,const UPCGPointData * SeedPoints)
```

AST · строки 104–221

```
106 Объявляет — PV::Facades::FPointFacade PointFacade = PV::Facades::FPointFacade(Collection);
107 Объявляет — PV::Facades::FBranchFacade BranchFacade = PV::Facades::FBranchFacade(Collection);
109 Объявляет — TArray<FVector3f> Points;
110 Объявляет — TArray<float> LengthFromRoots;
111 Объявляет — TArray<float> PointScales;
112 Объявляет — TArray<float> SeedPScales;
113 Объявляет — TArray<float> SeedPScaleRatios;
114 Объявляет — TArray<TArray<FVector3f>> BudDirections;
115 Объявляет — TArray<TArray<float>> BudHormoneLevels;
116 Объявляет — TArray<float> PlantGradients;
117 Объявляет — TArray<float> LengthFromSeeds;
118 Объявляет — TArray<int32> BudNumbers;
119 Объявляет — TArray<TArray<float>> BudLightDetected;
120 Объявляет — TArray<TArray<int32>> BudDevelopment;
121 Объявляет — TArray<TArray<int32>> BudStatus;
122 Объявляет — TArray<TArray<float>> BudLateralMeristem;
123 Объявляет — TArray<float> NjordPixelIndices;
125 Объявляет — TArray<TArray<int32>> AllParents;
126 Объявляет — TArray<TArray<int32>> AllChildren;
127 Объявляет — TArray<TArray<int32>> AllPoints;
128 Объявляет — TArray<int32> BranchNumbers;
129 Объявляет — TArray<int32> BranchSourceBudNumbers;
130 Объявляет — TArray<int32> BranchHierarchyNumbers;
131 Объявляет — TArray<int32> BranchGenerationNumbers;
132 Объявляет — TArray<int32> BranchParentNumbers;
133 Объявляет — TArray<int32> PlantNumbers;
135 Объявляет — int PointIndex = 0;
136 Объявляет — TConstPCGValueRange<FTransform> PointTransforms = SeedPoints->GetConstTransformValueRange();
138 Объявляет — float MinScale = FLT_MAX;
139 Объявляет — float MaxScale = -FLT_MAX;
140 Перебор — for (const FTransform& Point : PointTransforms)
142   Записывает в MinScale значение FMath::Min(Point.GetScale3D().X, MinScale)
143   Записывает в MaxScale значение FMath::Max(Point.GetScale3D().X, MaxScale)
146 Объявляет — int BudNumber = 1;
147 Объявляет — int PlantNumber = 0;
148 Объявляет — int BranchNumber = 1;
149 Перебор — for (const FTransform& Point : PointTransforms)
151   Вызывает Points.Add(FVector3f(Point.GetLocation()))
152   Вызывает LengthFromRoots.Add(0)
153   Вызывает PointScales.Add(Point.GetScale3D().X)
154   Вызывает SeedPScales.Add(Point.GetScale3D().X)
155   Объявляет — float PScaleRatio = FMath::GetMappedRangeValueClamped(FVector2f(0, MaxScale), FVector2f(0, 1), Point.GetScale3D().X);
156   Вызывает SeedPScaleRatios.Add(PScaleRatio)
157   Вызывает LengthFromSeeds.Add(0)
158   Вызывает BudNumbers.Add(BudNumber)
160   Объявляет — FPVBudHormoneLevels HormoneLevels;
161   Объявляет — FPVBudStatus Status;
162   Объявляет — FPVBudLateralMeristem LateralMeristem;
163   Объявляет — FPVBudLightDetected LightDetected;
164   Объявляет — FPVBudDevelopment Development;
166   Записывает в LateralMeristem значение {0,1,0,0,0,0,0}
167   Записывает в Status значение FPVBudStatus{1,0,0,1,1,0,0,0,0,0}
168   Записывает в HormoneLevels значение FPVBudHormoneLevels{1,1, 0,0,0 }
169   Записывает в LightDetected значение {0,0,0,0}
170   Записывает в Development значение { 1,0,0,0,0,1}
172   Вызывает BudHormoneLevels.Add(HormoneLevels.GetDataArray())
173   Вызывает BudDevelopment.Add(Development.GetDataArray())
174   Вызывает BudLightDetected.Add(LightDetected.GetDataArray())
175   Вызывает BudStatus.Add(Status.GetDataArray())
176   Вызывает BudLateralMeristem.Add(LateralMeristem.GetDataArray())
178   Вызывает AllParents.Add({0})
179   Вызывает AllPoints.Add({ Points.Num() - 1 })
180   Вызывает BranchNumbers.Add(BudNumber)
181   Вызывает PlantNumbers.Add(PlantNumber)
182   Вызывает BranchSourceBudNumbers.Add(BudNumber)
183   Вызывает BranchParentNumbers.Add(0)
184   Вызывает BranchGenerationNumbers.Add(1)
185   Вызывает BranchHierarchyNumbers.Add(1)
187   Операция — BudNumber++
188   Операция — PlantNumber++
189   Операция — BranchNumber++
192 Вызывает SetBaseDirection(SeedPoints, Settings, BudDirections)
194 Вызывает PointFacade.AddElements(Points.Num())
195 Вызывает PointFacade.FillPositions(Points)
196 Вызывает PointFacade.FillLFR(LengthFromRoots)
197 Вызывает PointFacade.FillPointScales(PointScales)
198 Вызывает PointFacade.FillBudDirections(BudDirections)
199 Вызывает PointFacade.FillBudStatus(BudStatus)
200 Вызывает PointFacade.FillBudLateralMeristem(BudLateralMeristem)
201 Вызывает PointFacade.FillBudHormoneLevels(BudHormoneLevels)
202 Вызывает PointFacade.FillLengthFromSeeds(LengthFromSeeds)
203 Вызывает PointFacade.FillBudNumbers(BudNumbers)
204 Вызывает PointFacade.FillBudLightDetected(BudLightDetected)
205 Вызывает PointFacade.FillBudDevelopment(BudDevelopment)
206 Вызывает PointFacade.FillSeedPScale(SeedPScales)
207 Вызывает PointFacade.FillSeedPScaleRatio(SeedPScaleRatios)
209 Вызывает BranchFacade.AddElements(AllParents.Num())
210 Вызывает BranchFacade.FillParents(AllParents)
211 Вызывает BranchFacade.FillChildren(AllChildren)
212 Вызывает BranchFacade.FillBranchPoints(AllPoints)
213 Вызывает BranchFacade.FillBranchNumbers(BranchNumbers)
214 Вызывает BranchFacade.FillBranchSourceBudNumber(BranchSourceBudNumbers)
215 Вызывает BranchFacade.FillBranchHierarchyNumber(BranchHierarchyNumbers)
216 Вызывает BranchFacade.FillBranchParentNumbers(BranchParentNumbers)
217 Вызывает BranchFacade.FillPlantNumbers(PlantNumbers)
219 Вызывает check(PointFacade.IsValid())
220 Вызывает check(BranchFacade.IsValid())
```

<a id="sym-311491"></a>

## UPVSeedGenerator::GetSeedPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSeedGenerator.h, строка 71 · function

```
const FPVSeedPoint & UPVSeedGenerator::GetSeedPoint() const
```

Границы Ctags · строки 71–71

```
71 Возвращает SeedPoint
```

<a id="sym-311492"></a>

## FPVConvertToSeedPointImplementation::FindNeighbours

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSeedGenerator.h, строка 101 · prototype

```
TArray<FTransform> FPVConvertToSeedPointImplementation::FindNeighbours(const FTransform & InTransform,const UPCGPointData * PointData,float MaxDist,int MaxPoints)
```

[Разбор связанной реализации](symbols-0312.md#sym-311488)

<a id="sym-311493"></a>

## FPVConvertToSeedPointImplementation::SetBaseDirection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSeedGenerator.h, строка 103 · prototype

```
void FPVConvertToSeedPointImplementation::SetBaseDirection(const UPCGPointData * PointData,const FPVConvertToSeedPointParams & Params,TArray<TArray<FVector3f>> & DirectionArray,int PrimaryAxis=0)
```

[Разбор связанной реализации](symbols-0312.md#sym-311489)

<a id="sym-311494"></a>

## FPVConvertToSeedPointImplementation::FillCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSeedGenerator.h, строка 105 · prototype

```
void FPVConvertToSeedPointImplementation::FillCollection(FManagedArrayCollection & Collection,const FPVConvertToSeedPointParams & Params,const UPCGPointData * SeedPoints)
```

[Разбор связанной реализации](symbols-0312.md#sym-311490)

<a id="sym-311495"></a>

## PV::SimplifyPlantSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSimplifyPlantSkeleton.cpp, строка 8 · function

```
void PV::SimplifyPlantSkeleton(FManagedArrayCollection & InOutCollection,float SimplificationAmount)
```

AST · строки 8–143

```
10 Объявляет — using namespace PV::PlantTraversalHelper;
11 Объявляет — using namespace UE::Geometry;
13 Объявляет — const PV::FPointPositionAttributeConstView PointPositionAttribute = PV::FPointPositionAttribute::FindAttribute(InOutCollection);
14 Объявляет — const PV::FBranchChildrenAttributeConstView BranchChildrenAttribute = PV::FBranchChildrenAttribute::FindAttribute(InOutCollection);
15 Объявляет — const PV::FBranchParentNumberAttributeConstView BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::FindAttribute(InOutCollection);
16 Объявляет — const PV::FBranchNumberAttributeConstView BranchNumberAttribute = PV::FBranchNumberAttribute::FindAttribute(InOutCollection);
17 Объявляет — const PV::FBranchPointsAttributeConstView BranchPointsAttribute = PV::FBranchPointsAttribute::FindAttribute(InOutCollection);
18 Объявляет — const PV::FPointLengthFromRootAttributeConstView PointLengthFromRootAttribute = PV::FPointLengthFromRootAttribute::FindAttribute(InOutCollection);
20 Если (!ValidateAttributeCollection( PointPositionAttribute, BranchChildrenAttribute, BranchParentNumberAttribute, BranchNumberAttribute, BranchPointsAttribute, PointLengthFromRootAttribute))
28   Завершает вызов без значения
31 Записывает в SimplificationAmount значение FMath::Clamp(SimplificationAmount, 0.f, 1.f)
33 Если (SimplificationAmount <= 0.0f)
35   Завершает вызов без значения
38 Объявляет — const FBranchNumberToIndexTable BranchNumberToIndex(BranchNumberAttribute);
39 Объявляет — const auto GetNumAxillaryBranches = [&](int32 BranchIndex, int32 BranchPointIndex) { return GetBranchPointChildBranchIndices( BranchChildrenAttribute, BranchParentNumberAttribute, BranchNumberToIndex, BranchPointsAttribute, BranchIndex, BranchPointIndex ).Num(); };
51 Операция — struct FBranchSegment { int32 BranchIndex; int32 StartIndex; int32 EndIndex; }
57 Объявляет — TArray<FBranchSegment> Segments;
58 Вызывает Segments.Reserve(PointPositionAttribute.Num())
60 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchPointsAttribute.Num(); ++BranchIndex)
62   Объявляет — const TArray<int32>& BranchPoints = BranchPointsAttribute[BranchIndex];
63   Объявляет — int32 SegmentStartIdx = 0;
64   Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex)
66     Если (GetNumAxillaryBranches(BranchIndex, BranchPointIndex) > 0)
68       Вызывает Segments.Add({BranchIndex, SegmentStartIdx, BranchPointIndex})
69       Записывает в SegmentStartIdx значение BranchPointIndex
72   Если (BranchPoints.Num() > 0)
74     Вызывает Segments.Add({BranchIndex, SegmentStartIdx, BranchPoints.Num() - 1})
82 Объявляет — float GlobalMaxDeviationSq = 0.0f;
83 Перебор — for (const FBranchSegment& Segment : Segments)
85   Если (Segment.EndIndex - Segment.StartIndex < 2)
87     Переходит к следующей итерации — continue;
89   Объявляет — const TArray<int32>& BranchPoints = BranchPointsAttribute[Segment.BranchIndex];
90   Объявляет — const FSegment3f SegLine( PointPositionAttribute[BranchPoints[Segment.StartIndex]], PointPositionAttribute[BranchPoints[Segment.EndIndex]]);
93   Цикл — for (int32 i = Segment.StartIndex + 1; i < Segment.EndIndex; ++i)
95     Записывает в GlobalMaxDeviationSq значение FMath::Max( GlobalMaxDeviationSq, SegLine.DistanceSquared(PointPositionAttribute[BranchPoints[i]]))
101 Объявляет — const float LineDeviationTolerance = FMath::IsNearlyZero(GlobalMaxDeviationSq) ? UE_KINDA_SMALL_NUMBER : SimplificationAmount * FMath::Sqrt(GlobalMaxDeviationSq);
105 Объявляет — TArray<bool> PointsToRemove;
106 Вызывает PointsToRemove.Init(false, PointPositionAttribute.Num())
108 Объявляет — TArray<bool> BranchesToRemove;
109 Вызывает BranchesToRemove.Init(false, BranchNumberAttribute.Num())
111 Объявляет — TArray<int32> NewVertexIndices;
112 Объявляет — UE::Geometry::FPolyline3f Polyline;
113 Перебор — for (const FBranchSegment& Segment : Segments)
115   Объявляет — const TArray<int32>& BranchPoints = BranchPointsAttribute[Segment.BranchIndex];
116   Вызывает Polyline.Clear(Segment.EndIndex - Segment.StartIndex + 1)
117   Цикл — for (int32 i = Segment.StartIndex; i <= Segment.EndIndex; ++i)
119     Вызывает Polyline.AppendVertex(PointPositionAttribute[BranchPoints[i]])
121   Объявляет — const float ClusterTolerance = 0.001f;
122   Вызывает Polyline.Simplify(ClusterTolerance, LineDeviationTolerance, NewVertexIndices)
123   Цикл — for (int32 i = 1; i < NewVertexIndices.Num(); ++i)
125     Объявляет — const int32 PrevBranchPointIndex = Segment.StartIndex + NewVertexIndices[i - 1];
126     Объявляет — const int32 ThisBranchPointIndex = Segment.StartIndex + NewVertexIndices[i];
127     Цикл — for (int32 BranchPointIndex = PrevBranchPointIndex + 1; BranchPointIndex < ThisBranchPointIndex; ++BranchPointIndex)
129       Записывает в PointsToRemove[BranchPoints[BranchPointIndex]] значение true
134 Объявляет — const FManagedArrayCollection SourceCollection = InOutCollection;
135 Объявляет — TArray<bool> FoliageInstancesToRemove;
136 Вызывает FPVCarve::RemoveEntriesAndRecomputeAttributes( InOutCollection, SourceCollection, PointsToRemove, BranchesToRemove, FoliageInstancesToRemove )
```

<a id="sym-311496"></a>

## PV::SimplifyPlantSkeleton::__anon03787c400102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSimplifyPlantSkeleton.cpp, строка 40 · function

```
PV::SimplifyPlantSkeleton::__anon03787c400102(int32 BranchIndex, int32 BranchPointIndex)
```

Лямбда AST · строки 40–49

```
39 Захват лямбды — [&]
41 Возвращает GetBranchPointChildBranchIndices( BranchChildrenAttribute, BranchParentNumberAttribute, BranchNumberToIndex, BranchPointsAttribute, BranchIndex, BranchPointIndex ).Num()
```

<a id="sym-311497"></a>

## PV::SimplifyPlantSkeleton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSimplifyPlantSkeleton.h, строка 10 · prototype

```
void PV::SimplifyPlantSkeleton(FManagedArrayCollection & InOutCollection,float SimplificationAmount)
```

[Разбор связанной реализации](symbols-0312.md#sym-311495)

<a id="sym-311498"></a>

## PVSlope::CalculateBranchRotation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSlope.cpp, строка 9 · function

```
FQuat4f PVSlope::CalculateBranchRotation(float SlopeDirection,float SlopeAngle)
```

AST · строки 9–17

```
11 Объявляет — const float SlopeDirectionInRadians = FMath::DegreesToRadians(SlopeDirection);
12 Объявляет — const float SlopeAngleInRadians = FMath::DegreesToRadians(SlopeAngle);
14 Объявляет — const FQuat4f YawRotation = FQuat4f(FVector3f::UpVector, SlopeDirectionInRadians);
15 Объявляет — const FQuat4f LeanRotation = FQuat4f(FVector3f::RightVector, SlopeAngleInRadians);
16 Возвращает YawRotation * LeanRotation
```

<a id="sym-311499"></a>

## PVSlope::CalculateTreeHeight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSlope.cpp, строка 19 · function

```
float PVSlope::CalculateTreeHeight(PV::FBranchChildrenAttributeConstView BranchChildrenAttribute,PV::FBranchParentNumberAttributeConstView BranchParentNumberAttribute,PV::FBranchNumberAttributeConstView BranchNumberAttribute,PV::FBranchPointsAttributeConstView BranchPointsAttribute,PV::FPointPositionAttributeConstView PointPositionAttribute,int32 TrunkIndex)
```

AST · строки 19–57

```
27 Объявляет — using namespace PV::PlantTraversalHelper;
29 Объявляет — const TArray<int32>& CurrentBranchPoints = BranchPointsAttribute[TrunkIndex];
30 Если (CurrentBranchPoints.Num() == 0)
32   Возвращает 0
35 Объявляет — const FVector3f& RootPosition = PointPositionAttribute[CurrentBranchPoints[0]];
37 Объявляет — float BranchLengthSquared = 0;
38 Вызывает RecursiveWalkBranchPoints( BranchChildrenAttribute, BranchParentNumberAttribute, BranchNumberAttribute, BranchPointsAttribute, TrunkIndex, [&](const FRecursiveWalkBranchPointsParams& Params)->EForEachResult { const FVector3f& PointPosition = PointPositionAttribute[Params.PointIndex]; const float PointDistSquared = (PointPosition - RootPosition).SizeSquared(); if (PointDistSquared > BranchLengthSquared) { BranchLengthSquared = PointDistSquared; } return EForEachResult::Continue; } )
56 Возвращает BranchLengthSquared > 0 ? FMath::Sqrt(BranchLengthSquared) : 0.f
```

<a id="sym-311500"></a>

## PVSlope::CalculateTreeHeight::__anonb6bb5a120102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSlope.cpp, строка 45 · function

```
EForEachResult PVSlope::CalculateTreeHeight::__anonb6bb5a120102(const FRecursiveWalkBranchPointsParams& Params)
```

Лямбда AST · строки 45–53

```
44 Захват лямбды — [&]
46 Объявляет — const FVector3f& PointPosition = PointPositionAttribute[Params.PointIndex];
47 Объявляет — const float PointDistSquared = (PointPosition - RootPosition).SizeSquared();
48 Если (PointDistSquared > BranchLengthSquared)
50   Записывает в BranchLengthSquared значение PointDistSquared
52 Возвращает EForEachResult::Continue
```

<a id="sym-311501"></a>

## FPVSlope::ApplySlope

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSlope.cpp, строка 60 · function

```
void FPVSlope::ApplySlope(const FPVSlopeParams & InSlopeParams,FManagedArrayCollection & OutCollection)
```

AST · строки 60–100

```
62 Объявляет — using namespace PV::Transform;
64 Объявляет — const FRotateBranchPointsAttributeCollection Attributes(OutCollection);
65 Если (!Attributes.IsValid())
67   Завершает вызов без значения
70 Перебор — for (const int32 TrunkIndex : PV::PlantTraversalHelper::GetTrunkIndices(Attributes.BranchParentNumber))
72   Объявляет — const TArray<int32>& CurrentBranchPoints = Attributes.BranchPoints[TrunkIndex];
73   Если (CurrentBranchPoints.Num() == 0)
75     Переходит к следующей итерации — continue;
78   Объявляет — const float TreeHeight = PVSlope::CalculateTreeHeight( Attributes.BranchChildren, Attributes.BranchParentNumber, Attributes.BranchNumber, Attributes.BranchPoints, Attributes.PointPosition, TrunkIndex );
86   Объявляет — const FVector3f TrunkPosition = Attributes.PointPosition[CurrentBranchPoints[0]];
87   Объявляет — const FVector3f TrunkPivot = InSlopeParams.TrunkPivotPoint == EPVSlopeTrunkPivotPoint::Origin ? FVector3f::ZeroVector : TrunkPosition;
88   Объявляет — const auto CalcRotationFunction = [&](const FRotateBranchPointParams& Params, FRotateBranchPointResult& Result) { const FVector3f Position = Attributes.PointPosition[Params.PointIndex]; const float TreeAngleAlpha = 1.0 - (TreeHeight > 0 ? ((Position - TrunkPosition).Size() / TreeHeight) : 0); const float AngleStrength = FMath::Clamp(FMath::Pow(TreeAngleAlpha, InSlopeParams.BendStrength), 0.0, 1.0); Result.Rotation = PVSlope::CalculateBranchRotation(InSlopeParams.SlopeDirection, InSlopeParams.SlopeAngle * AngleStrength); Result.bAbsoluteRotation = true; };
98   Вызывает RecursiveRotateBranchPoints(Attributes, TrunkIndex, CalcRotationFunction, TrunkPivot)
```

<a id="sym-311502"></a>

## FPVSlope::ApplySlope::__anonb6bb5a120202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSlope.cpp, строка 89 · function

```
FPVSlope::ApplySlope::__anonb6bb5a120202(const FRotateBranchPointParams& Params, FRotateBranchPointResult& Result)
```

Лямбда AST · строки 89–96

```
88 Захват лямбды — [&]
90 Объявляет — const FVector3f Position = Attributes.PointPosition[Params.PointIndex];
91 Объявляет — const float TreeAngleAlpha = 1.0 - (TreeHeight > 0 ? ((Position - TrunkPosition).Size() / TreeHeight) : 0);
92 Объявляет — const float AngleStrength = FMath::Clamp(FMath::Pow(TreeAngleAlpha, InSlopeParams.BendStrength), 0.0, 1.0);
94 Записывает в Result.Rotation значение PVSlope::CalculateBranchRotation(InSlopeParams.SlopeDirection, InSlopeParams.SlopeAngle * AngleStrength)
95 Записывает в Result.bAbsoluteRotation значение true
```

<a id="sym-311503"></a>

## FPVSlope::ApplySlope

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVSlope.h, строка 42 · prototype

```
void FPVSlope::ApplySlope(const FPVSlopeParams & InSlopeParams,FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311501)

<a id="sym-311504"></a>

## FPVTrunkTextureSetupImplementation::GetChannels

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 24 · function

```
TArray<FString> FPVTrunkTextureSetupImplementation::GetChannels(const TArray<FPVTextureGenerationParams> & Array)
```

AST · строки 24–36

```
26 Объявляет — TArray<FString> Channels;
28 Перебор — for (auto Generation : Array)
30   Перебор — for (auto Channel : Generation.GetChannelNames())
32     Вызывает Channels.AddUnique(Channel)
35 Возвращает Channels
```

<a id="sym-311505"></a>

## FPVTrunkTextureSetupImplementation::CreateTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 38 · function

```
UTexture * FPVTrunkTextureSetupImplementation::CreateTexture(int Width,int Height,bool bCanCreateUAV,FName Name)
```

AST · строки 38–48

```
40 Объявляет — UTextureRenderTarget2D* RenderTargetTexture = NewObject<UTextureRenderTarget2D>(GetTransientPackage(), Name);
41 Записывает в RenderTargetTexture->ClearColor значение FColor::Black
42 Записывает в RenderTargetTexture->bCanCreateUAV значение bCanCreateUAV
43 Записывает в RenderTargetTexture->bSupportsUAV значение bCanCreateUAV
44 Вызывает RenderTargetTexture->InitAutoFormat(Width, Height)
45 Вызывает RenderTargetTexture->UpdateResourceImmediate(true)
47 Возвращает RenderTargetTexture
```

<a id="sym-311506"></a>

## FPVTrunkTextureSetupImplementation::CreateTextures

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 50 · function

```
TMap<FString,TObjectPtr<UTexture>> FPVTrunkTextureSetupImplementation::CreateTextures(int32 Resolution,const TArray<FString> & ChannelNames,const FString & AssetNamePrefix,bool bVirtualTextureStreaming)
```

AST · строки 50–61

```
52 Объявляет — TMap<FString, TObjectPtr<UTexture>> TextureSet;
53 Перебор — for (const auto& ChannelName : ChannelNames)
55   Объявляет — FString Name = AssetNamePrefix + ChannelName;
56   Объявляет — UTexture* Texture = CreateTexture(Resolution, Resolution, true, FName(Name));
57   Записывает в Texture->VirtualTextureStreaming значение bVirtualTextureStreaming
58   Вызывает TextureSet.Add(ChannelName, Texture)
60 Возвращает TextureSet
```

<a id="sym-311507"></a>

## FPVTrunkTextureSetupImplementation::GetRHITexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 63 · function

```
FRHITexture * FPVTrunkTextureSetupImplementation::GetRHITexture(UTexture * Texture)
```

AST · строки 63–84

```
65 Если (UTextureRenderTarget2D* RenderTarget = Cast<UTextureRenderTarget2D>(Texture))
67   Объявляет — const FTextureRenderTargetResource* Resource = RenderTarget->GetRenderTargetResource();
68   Если (!Resource)
70     Возвращает nullptr
73   Возвращает Resource->GetRenderTargetTexture()
76 Если (Texture && Texture->GetResource())
78   Объявляет — const FTextureResource* Resource = Texture->GetResource();
80   Возвращает Resource->GetTexture2DRHI()
83 Возвращает nullptr
```

<a id="sym-311508"></a>

## FPVTrunkTextureSetupImplementation::GetTextureSRVRef

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 86 · function

```
FRDGTextureSRVRef FPVTrunkTextureSetupImplementation::GetTextureSRVRef(FRDGBuilder & GraphBuilder,UTexture * InputTexture,const TCHAR * Name)
```

AST · строки 86–94

```
88 Объявляет — FRHITexture* RHITexture = GetRHITexture(InputTexture);
89 Объявляет — TRefCountPtr<IPooledRenderTarget> InputRenderTarget = CreateRenderTarget(RHITexture, Name);
90 Объявляет — FRDGTextureRef InputTextureRef = GraphBuilder.RegisterExternalTexture(InputRenderTarget);
92 Объявляет — FRDGTextureSRVRef InputTextureSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(InputTextureRef, 0));
93 Возвращает InputTextureSRV
```

<a id="sym-311509"></a>

## FPVTrunkTextureSetupImplementation::GetTextureUAVRef

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 96 · function

```
FRDGTextureUAVRef FPVTrunkTextureSetupImplementation::GetTextureUAVRef(FRDGBuilder & GraphBuilder,UTexture * Texture,const TCHAR * Name)
```

AST · строки 96–108

```
98 Объявляет — FRHITexture* RHITexture = GetRHITexture(Texture);
100 Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTarget = CreateRenderTarget(RHITexture, Name);
102 Объявляет — FRDGTextureRef TextureRDGRef = GraphBuilder.RegisterExternalTexture(RenderTarget);
103 Объявляет — FRDGTextureUAVDesc Descriptor(TextureRDGRef);
104 Записывает в Descriptor.MipLevel значение 0
106 Объявляет — FRDGTextureUAVRef TextureUAV = GraphBuilder.CreateUAV(Descriptor);
107 Возвращает TextureUAV
```

<a id="sym-311510"></a>

## FPVTrunkTextureSetupImplementation::DilationPass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 110 · function

```
void FPVTrunkTextureSetupImplementation::DilationPass(FRDGBuilder & GraphBuilder,float DilationFactor,float TileX,float TileY,UTexture * InputTexture,UTexture * OutputTexture)
```

AST · строки 110–132

```
112 Объявляет — float ScaleX = 1.0 - (DilationFactor * 2.0);
114 Объявляет — FRDGTextureSRVRef InputTextureSRV = GetTextureSRVRef(GraphBuilder, InputTexture, TEXT("PVDilationInputTexture"));
115 Объявляет — FRDGTextureUAVRef RWOutputTextureUAV = GetTextureUAVRef(GraphBuilder, OutputTexture, TEXT("PVDilationOutputTexture"));
117 Объявляет — FPVTrunkTextureSetupDilationCS::FParameters* Params = GraphBuilder.AllocParameters<FPVTrunkTextureSetupDilationCS::FParameters>();
118 Записывает в Params->OffsetX значение DilationFactor
119 Записывает в Params->ScaleX значение ScaleX
120 Записывает в Params->TileX значение TileX
121 Записывает в Params->TileY значение TileY
122 Записывает в Params->Source значение InputTextureSRV
123 Записывает в Params->SourceSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap>::GetRHI()
124 Записывает в Params->Target значение RWOutputTextureUAV
125 Записывает в Params->TargetSize значение FIntPoint(OutputTexture->GetSurfaceWidth(), OutputTexture->GetSurfaceHeight())
126 Объявляет — TShaderMapRef<FPVTrunkTextureSetupDilationCS> PVTrunkTextureSetupDilationCS(GetGlobalShaderMap(GMaxRHIFeatureLevel));
128 Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(Params->TargetSize, FIntPoint(8,8));
130 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("PVDilation"), PVTrunkTextureSetupDilationCS, Params, GroupCount)
```

<a id="sym-311511"></a>

## FPVTrunkTextureSetupImplementation::ScaleAndCombineTexturePass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 134 · function

```
void FPVTrunkTextureSetupImplementation::ScaleAndCombineTexturePass(FRDGBuilder & GraphBuilder,UTexture * TargetTexture,UTexture * InputTexture,const float WidthRatio,const float OffsetX,const FPVTextureGenerationParams & Generation)
```

AST · строки 134–153

```
136 Объявляет — FRDGTextureSRVRef InputTextureSRV = GetTextureSRVRef(GraphBuilder, InputTexture, TEXT("PVDilationInputTexture"));
137 Объявляет — FRDGTextureUAVRef RWOutputTextureUAV = GetTextureUAVRef(GraphBuilder, Cast<UTextureRenderTarget2D>(TargetTexture), TEXT("PVTrimSheetTexture"));
139 Объявляет — FPVTrunkTextureSetupScaleCS::FParameters* Params = GraphBuilder.AllocParameters<FPVTrunkTextureSetupScaleCS::FParameters>();
140 Записывает в Params->OffsetX значение OffsetX
141 Записывает в Params->ScaleX значение Generation.XScale / WidthRatio
142 Записывает в Params->TileX значение Generation.BaseTileX
143 Записывает в Params->TileY значение Generation.BaseTileY
144 Записывает в Params->Source значение InputTextureSRV
145 Записывает в Params->SourceSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
146 Записывает в Params->Target значение RWOutputTextureUAV
147 Записывает в Params->TargetSize значение FIntPoint(TargetTexture->GetSurfaceWidth(), TargetTexture->GetSurfaceHeight())
148 Объявляет — TShaderMapRef<FPVTrunkTextureSetupScaleCS> PVTrunkTextureSetupScaleCS(GetGlobalShaderMap(GMaxRHIFeatureLevel));
150 Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(Params->TargetSize, FIntPoint(8,8));
152 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("PVScale"), PVTrunkTextureSetupScaleCS, Params, GroupCount)
```

<a id="sym-311512"></a>

## FPVTrunkTextureSetupImplementation::AddChannelTextureToTextureSet

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 155 · function

```
void FPVTrunkTextureSetupImplementation::AddChannelTextureToTextureSet(const float InOffsetX,const FPVTextureGenerationParams & Generation,const FPVTextureChannelParams & Channel,UTexture * Texture)
```

AST · строки 155–171

```
157 Объявляет — UTexture* ChannelTexture = Channel.Texture;
158 Объявляет — UTexture* DilatedTexture = CreateTexture(ChannelTexture->GetSurfaceWidth(), ChannelTexture->GetSurfaceHeight(), true, NAME_None);
160 Вызывает ENQUEUE_RENDER_COMMAND(RunPVScaleAndCombinePass) ([ &Generation, &InOffsetX, ChannelTexture, DilatedTexture, Texture](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); float WidthRatio = ChannelTexture->GetSurfaceWidth() > 0 ? static_cast<float>(ChannelTexture->GetSurfaceHeight() / static_cast<float>(ChannelTexture->GetSurfaceWidth())) : 1.0; DilationPass(GraphBuilder, Generation.Dilation, Generation.BaseTileX, Generation.BaseTileY, ChannelTexture, DilatedTexture); ScaleAndCombineTexturePass(GraphBuilder, Texture, DilatedTexture, WidthRatio, InOffsetX, Generation); GraphBuilder.Execute(); })
170 Вызывает FlushRenderingCommands()
```

<a id="sym-311513"></a>

## FPVTrunkTextureSetupImplementation::AddChannelTextureToTextureSet::__anonf68af6650102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 162 · function

```
FPVTrunkTextureSetupImplementation::AddChannelTextureToTextureSet::__anonf68af6650102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 162–168

```
161 Захват лямбды — [ &Generation, &InOffsetX, ChannelTexture, DilatedTexture, Texture]
163 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
164 Объявляет — float WidthRatio = ChannelTexture->GetSurfaceWidth() > 0 ? static_cast<float>(ChannelTexture->GetSurfaceHeight() / static_cast<float>(ChannelTexture->GetSurfaceWidth())) : 1.0;
165 Вызывает DilationPass(GraphBuilder, Generation.Dilation, Generation.BaseTileX, Generation.BaseTileY, ChannelTexture, DilatedTexture)
166 Вызывает ScaleAndCombineTexturePass(GraphBuilder, Texture, DilatedTexture, WidthRatio, InOffsetX, Generation)
167 Вызывает GraphBuilder.Execute()
```

<a id="sym-311514"></a>

## FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 173 · function

```
void FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel(const FString & ChannelName,UTexture * Texture,const FPVTrunkTextureSetupParams & Params)
```

AST · строки 173–188

```
175 Объявляет — float XOffset = 0.0f;
176 Перебор — for (auto Generation : Params.Generations)
179   Если (const FPVTextureChannelParams* Channel = Generation.GetChannel(ChannelName))
181     Если (Channel->Texture != nullptr)
183       Вызывает AddChannelTextureToTextureSet(XOffset, Generation, *Channel, Texture)
184       Обновляет XOffset операцией += с Generation.XScale / Channel->WidthRatio
```

<a id="sym-311515"></a>

## FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 190 · function

```
void FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel(const TMap<FString,TObjectPtr<UTexture>> & Map,const FPVTrunkTextureSetupParams & Params)
```

AST · строки 190–197

```
193 Перебор — for (auto Pair : Map)
195   Вызывает AddGenerationIntoChannel(Pair.Key, Pair.Value, Params)
```

<a id="sym-311516"></a>

## FPVTrunkTextureSetupImplementation::NormalizeString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 200 · function

```
FString FPVTrunkTextureSetupImplementation::NormalizeString(FString InString)
```

AST · строки 200–207

```
202 Записывает в InString значение InString.ToLower()
203 Вызывает InString.ReplaceInline(TEXT(" "), TEXT(""))
204 Вызывает InString.ReplaceInline(TEXT("_"), TEXT(""))
205 Вызывает InString.ReplaceInline(TEXT("-"), TEXT(""))
206 Возвращает InString
```

<a id="sym-311517"></a>

## FPVTrunkTextureSetupImplementation::GetTextureChannelFromString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 209 · function

```
EPVTextureChannel FPVTrunkTextureSetupImplementation::GetTextureChannelFromString(const FString & InString)
```

AST · строки 209–261

```
211 Объявляет — FString NormalizedString = NormalizeString(InString);
213 Объявляет — static TArray<FString> BaseColorNames = {"basecolor", "albedo", "alb", "diffuse", "col", "color"};
214 Объявляет — static TArray<FString> AONames = {"ao", "ambientocclusion", "occlusion", "occ"};
215 Объявляет — static TArray<FString> NormalNames = {"normal", "norm", "nor"};
216 Объявляет — static TArray<FString> DisplacementNames = {"displacement", "disp", "height"};
217 Объявляет — static TArray<FString> BumpNames = {"bump", "bum"};
218 Объявляет — static TArray<FString> CavityNames = {"cavity", "cav"};
219 Объявляет — static TArray<FString> GlossNames = {"gloss", "gls"};
220 Объявляет — static TArray<FString> RoughnessNames = {"roughness", "rough"};
221 Объявляет — static TArray<FString> SpecularNames = {"specular", "spec"};
223 Если (BaseColorNames.Contains(NormalizedString))
225   Возвращает EPVTextureChannel::BaseColor
227 Иначе
227   Если (AONames.Contains(NormalizedString))
229     Возвращает EPVTextureChannel::AO
231   Иначе
231     Если (NormalNames.Contains(NormalizedString))
233       Возвращает EPVTextureChannel::Normal
235     Иначе
235       Если (DisplacementNames.Contains(NormalizedString))
237         Возвращает EPVTextureChannel::Displacement
239       Иначе
239         Если (BumpNames.Contains(NormalizedString))
241           Возвращает EPVTextureChannel::Bump
243         Иначе
243           Если (CavityNames.Contains(NormalizedString))
245             Возвращает EPVTextureChannel::Cavity
247           Иначе
247             Если (GlossNames.Contains(NormalizedString))
249               Возвращает EPVTextureChannel::Gloss
251             Иначе
251               Если (RoughnessNames.Contains(NormalizedString))
253                 Возвращает EPVTextureChannel::Roughness
255               Иначе
255                 Если (SpecularNames.Contains(NormalizedString))
257                   Возвращает EPVTextureChannel::Specular
260 Возвращает EPVTextureChannel::Custom
```

<a id="sym-311518"></a>

## FPVTrunkTextureSetupImplementation::GetChannelTextureForMaterialParam

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 263 · function

```
TObjectPtr<UTexture> FPVTrunkTextureSetupImplementation::GetChannelTextureForMaterialParam(FPVTrunkTextureSetupInfo & TrunkTextureSetupInfo,const FString MaterialParamName)
```

AST · строки 263–278

```
265 Объявляет — EPVTextureChannel Channel = GetTextureChannelFromString(MaterialParamName);
266 Объявляет — FString ChannelName = StaticEnum<EPVTextureChannel>()->GetNameStringByValue((int64)Channel);
268 Если (TrunkTextureSetupInfo.Channels.Contains(ChannelName))
270   Возвращает TrunkTextureSetupInfo.Channels[ChannelName]
272 Иначе
272   Если (TrunkTextureSetupInfo.Channels.Contains(MaterialParamName))
274     Возвращает TrunkTextureSetupInfo.Channels[MaterialParamName]
277 Возвращает nullptr
```

<a id="sym-311519"></a>

## FPVTrunkTextureSetupImplementation::SetupMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 280 · function

```
void FPVTrunkTextureSetupImplementation::SetupMaterial(TObjectPtr<UMaterialInterface> Material,FPVTrunkTextureSetupInfo & TrunkTextureSetupInfo)
```

AST · строки 280–307

```
282 Объявляет — TObjectPtr<UMaterialInstanceConstant> MaterialInstance = Cast<UMaterialInstanceConstant>(Material);
283 Если (MaterialInstance)
285   Ветка препроцессора — #if WITH_EDITOR
286     Вызывает MaterialInstance->Modify()
287     Объявляет — TArray<FMaterialParameterInfo> Infos;
288     Объявляет — TArray<FGuid> Guids;
289     Вызывает MaterialInstance->GetAllTextureParameterInfo(Infos, Guids)
291     Перебор — for (auto Info : Infos)
293       Объявляет — UTexture* Texture = GetChannelTextureForMaterialParam(TrunkTextureSetupInfo, Info.Name.ToString());
294       Если (Texture)
296         Вызывает MaterialInstance->SetTextureParameterValueEditorOnly(Info, Texture)
300     Объявляет — bool bDirty = MaterialInstance->MarkPackageDirty();
301     Объявляет — FPropertyChangedEvent EmptyPropertyUpdateStruct(NULL);
302     Вызывает MaterialInstance->PostEditChangeProperty(EmptyPropertyUpdateStruct)
306 Записывает в TrunkTextureSetupInfo.Material значение Material
```

<a id="sym-311520"></a>

## FPVTrunkTextureSetupImplementation::CreateTrimSheetTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 309 · function

```
void FPVTrunkTextureSetupImplementation::CreateTrimSheetTexture(FPVTrunkTextureSetupParams & Params,FPVTrunkTextureSetupInfo & TrunkTextureSetupInfo)
```

AST · строки 309–339

```
311 Вызывает TrunkTextureSetupInfo.Channels.Empty()
312 Вызывает TrunkTextureSetupInfo.GenerationUVs.Empty()
314 Объявляет — int32 Resolution = static_cast<int32>(Params.Resolution);
315 Объявляет — TArray<FString> Channels = GetChannels(Params.Generations);
317 Объявляет — TMap<FString, TObjectPtr<UTexture>> TextureSet = CreateTextures(Resolution, Channels, Params.AssetNamePrefix, Params.bVirtualTexture);
318 Вызывает AddGenerationIntoChannel(TextureSet, Params)
320 Объявляет — float PreviousOffsetX = 0.0f;
321 Перебор — for (auto Generation : Params.Generations)
323   Объявляет — float Scale = Generation.XScale / Params.GetWidthRatio(Generation);
324   Объявляет — FPVGenerationUVRange UV;
325   Объявляет — float DilationFactor = (Generation.Dilation * Scale);
326   Записывает в UV.OffsetXStart значение PreviousOffsetX + DilationFactor
327   Записывает в UV.OffsetXEnd значение PreviousOffsetX + (Scale - DilationFactor)
328   Записывает в UV.DilationFactor значение DilationFactor
329   Вызывает TrunkTextureSetupInfo.GenerationUVs.Add(UV)
330   Обновляет PreviousOffsetX операцией += с Scale
333 Записывает в TrunkTextureSetupInfo.Channels значение MoveTemp(TextureSet)
334 Записывает в TrunkTextureSetupInfo.Resolution значение Resolution
336 Вызывает SetupMaterial(Params.Material, TrunkTextureSetupInfo)
338 Записывает в TrunkTextureSetupInfo.PreviewChannelName значение StaticEnum<EPVTextureChannel>()->GetNameStringByValue((int64)Params.PreviewChannel)
```

<a id="sym-311521"></a>

## FPVTrunkTextureSetupImplementation::ConvertRenderTargetToTexture2D

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.cpp, строка 341 · function

```
UTexture2D * FPVTrunkTextureSetupImplementation::ConvertRenderTargetToTexture2D(UTextureRenderTarget2D * InRenderTarget,const FString & Path,FString & OutError)
```

AST · строки 341–394

```
343 Если (!InRenderTarget)
345   Записывает в OutError значение "Cannot convert a null render target to a Texture2D."
346   Возвращает nullptr
349 Ветка препроцессора — #if WITH_EDITOR
350   Объявляет — FString AssetName = InRenderTarget->GetName();
351   Объявляет — FString PackageName = Path / AssetName;
352   Объявляет — FString ObjectPath = PackageName + TEXT(".") + AssetName;
354   Если (!PV::Utilities::ValidateAssetPathAndName(AssetName, Path, UTexture2D::StaticClass(), OutError))
356     Возвращает nullptr
359   Объявляет — UTexture2D* Texture = LoadObject<UTexture2D>(nullptr, ObjectPath);
360   Объявляет — UPackage* Package = nullptr;
362   Если (Texture)
364     Записывает в Package значение Texture->GetPackage()
366   Иначе
368     Записывает в Package значение CreatePackage(*PackageName)
369     Записывает в Texture значение NewObject<UTexture2D>(Package, FName(AssetName), RF_Public | RF_Standalone)
370     Вызывает FAssetRegistryModule::AssetCreated(Texture)
373   Если (!InRenderTarget->UpdateTexture(Texture))
375     Возвращает Texture
378   Вызывает Texture->Modify()
379   Записывает в Texture->VirtualTextureStreaming значение InRenderTarget->VirtualTextureStreaming
380   Объявляет — bool bDirty = Texture->MarkPackageDirty();
381   Вызывает Texture->PostEditChange()
382   Вызывает Texture->UpdateResource()
384   Объявляет — const FString PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
385   Объявляет — FSavePackageArgs SavePackageArgs;
386   Записывает в SavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
388   Объявляет — const bool bSave = UPackage::SavePackage(Package, Texture, *PackageFileName, SavePackageArgs);
390   Возвращает Texture
391   Ветка препроцессора — #else
392     Возвращает nullptr
```

<a id="sym-311522"></a>

## FPVTrunkTextureSetupImplementation::GetChannels

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 18 · prototype

```
TArray<FString> FPVTrunkTextureSetupImplementation::GetChannels(const TArray<FPVTextureGenerationParams> & Array)
```

[Разбор связанной реализации](symbols-0312.md#sym-311504)

<a id="sym-311523"></a>

## FPVTrunkTextureSetupImplementation::CreateTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 19 · prototype

```
UTexture * FPVTrunkTextureSetupImplementation::CreateTexture(int Width,int Height,bool bCanCreateUAV,FName Name)
```

[Разбор связанной реализации](symbols-0312.md#sym-311505)

<a id="sym-311524"></a>

## FPVTrunkTextureSetupImplementation::CreateTextures

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 20 · prototype

```
TMap<FString,TObjectPtr<UTexture>> FPVTrunkTextureSetupImplementation::CreateTextures(int32 Resolution,const TArray<FString> & ChannelNames,const FString & AssetNamePrefix,bool bVirtualTextureStreaming)
```

[Разбор связанной реализации](symbols-0312.md#sym-311506)

<a id="sym-311525"></a>

## FPVTrunkTextureSetupImplementation::GetRHITexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 21 · prototype

```
FRHITexture * FPVTrunkTextureSetupImplementation::GetRHITexture(UTexture * Texture)
```

[Разбор связанной реализации](symbols-0312.md#sym-311507)

<a id="sym-311526"></a>

## FPVTrunkTextureSetupImplementation::GetTextureSRVRef

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 22 · prototype

```
FRDGTextureSRVRef FPVTrunkTextureSetupImplementation::GetTextureSRVRef(FRDGBuilder & GraphBuilder,UTexture * InputTexture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0312.md#sym-311508)

<a id="sym-311527"></a>

## FPVTrunkTextureSetupImplementation::GetTextureUAVRef

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 23 · prototype

```
FRDGTextureUAVRef FPVTrunkTextureSetupImplementation::GetTextureUAVRef(FRDGBuilder & GraphBuilder,UTexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0312.md#sym-311509)

<a id="sym-311528"></a>

## FPVTrunkTextureSetupImplementation::DilationPass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 25 · prototype

```
void FPVTrunkTextureSetupImplementation::DilationPass(FRDGBuilder & GraphBuilder,float DilationFactor,float TileX,float TileY,UTexture * InputTexture,UTexture * OutputTexture)
```

[Разбор связанной реализации](symbols-0312.md#sym-311510)

<a id="sym-311529"></a>

## FPVTrunkTextureSetupImplementation::ScaleAndCombineTexturePass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 26 · prototype

```
void FPVTrunkTextureSetupImplementation::ScaleAndCombineTexturePass(FRDGBuilder & GraphBuilder,UTexture * TargetTexture,UTexture * InputTexture,const float WidthRatio,const float OffsetX,const FPVTextureGenerationParams & Generation)
```

[Разбор связанной реализации](symbols-0312.md#sym-311511)

<a id="sym-311530"></a>

## FPVTrunkTextureSetupImplementation::AddChannelTextureToTextureSet

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 28 · prototype

```
void FPVTrunkTextureSetupImplementation::AddChannelTextureToTextureSet(const float InOffsetX,const FPVTextureGenerationParams & Generation,const FPVTextureChannelParams & Channel,UTexture * Texture)
```

[Разбор связанной реализации](symbols-0312.md#sym-311512)

<a id="sym-311531"></a>

## FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 29 · prototype

```
void FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel(const FString & ChannelName,UTexture * Texture,const FPVTrunkTextureSetupParams & Params)
```

[Разбор связанной реализации](symbols-0312.md#sym-311514)

<a id="sym-311532"></a>

## FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 30 · prototype

```
void FPVTrunkTextureSetupImplementation::AddGenerationIntoChannel(const TMap<FString,TObjectPtr<UTexture>> & Map,const FPVTrunkTextureSetupParams & Params)
```

[Разбор связанной реализации](symbols-0312.md#sym-311515)

<a id="sym-311533"></a>

## FPVTrunkTextureSetupImplementation::NormalizeString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 32 · prototype

```
FString FPVTrunkTextureSetupImplementation::NormalizeString(FString InString)
```

[Разбор связанной реализации](symbols-0312.md#sym-311516)

<a id="sym-311534"></a>

## FPVTrunkTextureSetupImplementation::GetTextureChannelFromString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 33 · prototype

```
EPVTextureChannel FPVTrunkTextureSetupImplementation::GetTextureChannelFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0312.md#sym-311517)

<a id="sym-311535"></a>

## FPVTrunkTextureSetupImplementation::GetChannelTextureForMaterialParam

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 34 · prototype

```
TObjectPtr<UTexture> FPVTrunkTextureSetupImplementation::GetChannelTextureForMaterialParam(FPVTrunkTextureSetupInfo & TrunkTextureSetupInfo,FString MaterialParamName)
```

[Разбор связанной реализации](symbols-0312.md#sym-311518)

<a id="sym-311536"></a>

## FPVTrunkTextureSetupImplementation::SetupMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 35 · prototype

```
void FPVTrunkTextureSetupImplementation::SetupMaterial(TObjectPtr<UMaterialInterface> Material,FPVTrunkTextureSetupInfo & TrunkTextureSetupInfo)
```

[Разбор связанной реализации](symbols-0312.md#sym-311519)

<a id="sym-311537"></a>

## FPVTrunkTextureSetupImplementation::CreateTrimSheetTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 36 · prototype

```
void FPVTrunkTextureSetupImplementation::CreateTrimSheetTexture(FPVTrunkTextureSetupParams & Params,FPVTrunkTextureSetupInfo & TrunkTextureSetupInfo)
```

[Разбор связанной реализации](symbols-0312.md#sym-311520)

<a id="sym-311538"></a>

## FPVTrunkTextureSetupImplementation::ConvertRenderTargetToTexture2D

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetup.h, строка 37 · prototype

```
UTexture2D * FPVTrunkTextureSetupImplementation::ConvertRenderTargetToTexture2D(UTextureRenderTarget2D * InRenderTarget,const FString & Path,FString & OutError)
```

[Разбор связанной реализации](symbols-0312.md#sym-311521)

<a id="sym-311539"></a>

## FPVTrunkTextureSetupDilationCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetupCS.h, строка 11 · prototype

```
FPVTrunkTextureSetupDilationCS::DECLARE_GLOBAL_SHADER(FPVTrunkTextureSetupDilationCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-311540"></a>

## FPVTrunkTextureSetupDilationCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetupCS.h, строка 12 · prototype

```
FPVTrunkTextureSetupDilationCS::SHADER_USE_PARAMETER_STRUCT(FPVTrunkTextureSetupDilationCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-311541"></a>

## FPVTrunkTextureSetupScaleCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetupCS.h, строка 28 · prototype

```
FPVTrunkTextureSetupScaleCS::DECLARE_GLOBAL_SHADER(FPVTrunkTextureSetupScaleCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-311542"></a>

## FPVTrunkTextureSetupScaleCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Implementations/PVTrunkTextureSetupCS.h, строка 29 · prototype

```
FPVTrunkTextureSetupScaleCS::SHADER_USE_PARAMETER_STRUCT(FPVTrunkTextureSetupScaleCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-311543"></a>

## PV::DiffHelpers::FGrowthDataHierarchyAttributes::FGrowthDataHierarchyAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 27 · prototype

```
PV::DiffHelpers::FGrowthDataHierarchyAttributes::FGrowthDataHierarchyAttributes()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-311544"></a>

## PV::DiffHelpers::FGrowthDataHierarchyAttributes::FGrowthDataHierarchyAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 28 · function

```
PV::DiffHelpers::FGrowthDataHierarchyAttributes::FGrowthDataHierarchyAttributes(const FManagedArrayCollection & InCollection)
```

AST · строки 28–37

```
29 Инициализирует — : PointPosition(FPointPositionAttribute::FindAttribute(InCollection)) , BranchPoints(FBranchPointsAttribute::FindAttribute(InCollection)) , BranchParentNumber(FBranchParentNumberAttribute::FindAttribute(InCollection)) , BranchParents(FBranchParentsAttribute::FindAttribute(InCollection)) , BranchNumber(FBranchNumberAttribute::FindAttribute(InCollection)) , BranchChildren(FBranchChildrenAttribute::FindAttribute(InCollection)) , BranchHierarchyNumber(FBranchHierarchyNumberAttribute::FindAttribute(InCollection)) , BranchPlantNumber(FBranchPlantNumberAttribute::FindAttribute(InCollection))
37 Пустое тело функции.
```

<a id="sym-311545"></a>

## PV::DiffHelpers::HasSameGrowthDataHierarchy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 40 · function

```
bool PV::DiffHelpers::HasSameGrowthDataHierarchy(const FGrowthDataHierarchyAttributes & AttributesA,const FGrowthDataHierarchyAttributes & AttributesB)
```

AST · строки 40–133

```
44 Если (AttributesA.PointPosition.IsValid() != AttributesB.PointPosition.IsValid() || AttributesA.BranchPoints.IsValid() != AttributesB.BranchPoints.IsValid() || AttributesA.BranchParentNumber.IsValid() != AttributesB.BranchParentNumber.IsValid() || AttributesA.BranchParents.IsValid() != AttributesB.BranchParents.IsValid() || AttributesA.BranchNumber.IsValid() != AttributesB.BranchNumber.IsValid() || AttributesA.BranchChildren.IsValid() != AttributesB.BranchChildren.IsValid() || AttributesA.BranchHierarchyNumber.IsValid() != AttributesB.BranchHierarchyNumber.IsValid() || AttributesA.BranchPlantNumber.IsValid() != AttributesB.BranchPlantNumber.IsValid())
53   Возвращает false
56 Если (AttributesA.PointPosition.Num() != AttributesB.PointPosition.Num() || AttributesA.BranchPoints.Num() != AttributesB.BranchPoints.Num() || AttributesA.BranchParentNumber.Num() != AttributesB.BranchParentNumber.Num() || AttributesA.BranchParents.Num() != AttributesB.BranchParents.Num() || AttributesA.BranchNumber.Num() != AttributesB.BranchNumber.Num() || AttributesA.BranchChildren.Num() != AttributesB.BranchChildren.Num() || AttributesA.BranchHierarchyNumber.Num() != AttributesB.BranchHierarchyNumber.Num() || AttributesA.BranchPlantNumber.Num() != AttributesB.BranchPlantNumber.Num())
65   Возвращает false
68 Цикл — for (int32 i = 0; i < AttributesA.PointPosition.Num(); ++i)
70   Если (!AttributesA.PointPosition[i].Equals(AttributesB.PointPosition[i]))
72     Возвращает false
76 Цикл — for (int32 i = 0; i < AttributesA.BranchPoints.Num(); ++i)
78   Если (AttributesA.BranchPoints[i] != AttributesB.BranchPoints[i])
80     Возвращает false
84 Цикл — for (int32 i = 0; i < AttributesA.BranchParentNumber.Num(); ++i)
86   Если (AttributesA.BranchParentNumber[i] != AttributesB.BranchParentNumber[i])
88     Возвращает false
92 Цикл — for (int32 i = 0; i < AttributesA.BranchParents.Num(); ++i)
94   Если (AttributesA.BranchParents[i] != AttributesB.BranchParents[i])
96     Возвращает false
100 Цикл — for (int32 i = 0; i < AttributesA.BranchNumber.Num(); ++i)
102   Если (AttributesA.BranchNumber[i] != AttributesB.BranchNumber[i])
104     Возвращает false
108 Цикл — for (int32 i = 0; i < AttributesA.BranchChildren.Num(); ++i)
110   Если (AttributesA.BranchChildren[i] != AttributesB.BranchChildren[i])
112     Возвращает false
116 Цикл — for (int32 i = 0; i < AttributesA.BranchHierarchyNumber.Num(); ++i)
118   Если (AttributesA.BranchHierarchyNumber[i] != AttributesB.BranchHierarchyNumber[i])
120     Возвращает false
124 Цикл — for (int32 i = 0; i < AttributesA.BranchPlantNumber.Num(); ++i)
126   Если (AttributesA.BranchPlantNumber[i] != AttributesB.BranchPlantNumber[i])
128     Возвращает false
132 Возвращает true
```

<a id="sym-311546"></a>

## PV::DiffHelpers::DiffAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 136 · function

```
TAttributeType PV::DiffHelpers::DiffAttributeValue(const TAttributeType & A,const TAttributeType & B)
```

AST · строки 136–136

```
136 Возвращает A - B
```

<a id="sym-311547"></a>

## PV::DiffHelpers::DiffAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 139 · function

```
TArray<TAttributeType> PV::DiffHelpers::DiffAttributeValue(const TArray<TAttributeType> & A,const TArray<TAttributeType> & B)
```

AST · строки 139–154

```
141 Объявляет — TArray<TAttributeType> DiffArray;
142 Если (A.Num() != B.Num())
144   Возвращает DiffArray
147 Вызывает DiffArray.SetNum(A.Num())
148 Цикл — for (int32 i = 0; i < A.Num(); ++i)
150   Записывает в DiffArray[i] значение DiffAttributeValue<TAttributeType>(A[i], B[i])
153 Возвращает DiffArray
```

<a id="sym-311548"></a>

## PV::DiffHelpers::DiffAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 156 · function

```
bool PV::DiffHelpers::DiffAttributeValue(const bool & A,const bool & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 156–156

```
156 Возвращает A == B
```

<a id="sym-311549"></a>

## PV::DiffHelpers::DiffAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 157 · function

```
FTransform PV::DiffHelpers::DiffAttributeValue(const FTransform & A,const FTransform & B)
```

AST · строки 157–164

```
159 Возвращает FTransform( DiffAttributeValue(A.GetRotation(), B.GetRotation()), DiffAttributeValue(A.GetLocation(), B.GetLocation()), DiffAttributeValue(A.GetScale3D(), B.GetScale3D()) )
```

<a id="sym-311550"></a>

## PV::DiffHelpers::DiffAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 165 · function

```
FTransform3f PV::DiffHelpers::DiffAttributeValue(const FTransform3f & A,const FTransform3f & B)
```

AST · строки 165–172

```
167 Возвращает FTransform3f( DiffAttributeValue(A.GetRotation(), B.GetRotation()), DiffAttributeValue(A.GetLocation(), B.GetLocation()), DiffAttributeValue(A.GetScale3D(), B.GetScale3D()) )
```

<a id="sym-311551"></a>

## PV::DiffHelpers::DiffAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 173 · function

```
TSet<int32> PV::DiffHelpers::DiffAttributeValue(const TSet<int32> & A,const TSet<int32> & B)
```

Возвращает результат A.Difference с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает A.Difference(B)
```

<a id="sym-311552"></a>

## PV::DiffHelpers::DiffAttributes_Internal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 179 · function

```
void PV::DiffHelpers::DiffAttributes_Internal(const FManagedArrayCollection & CollectionA,const FManagedArrayCollection & CollectionB,FManagedArrayCollection & ResultCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 179–202

```
187 Если (CollectionA.NumElements(InGroupName) != CollectionB.NumElements(InGroupName))
189   Завершает вызов без значения
192 Вызывает ResultCollection.CopyAttribute(CollectionA, InAttributeName, InGroupName)
194 Объявляет — const TManagedArray<TAttributeType>& AttributeA = CollectionA.GetAttribute<TAttributeType>(InAttributeName, InGroupName);
195 Объявляет — const TManagedArray<TAttributeType>& AttributeB = CollectionB.GetAttribute<TAttributeType>(InAttributeName, InGroupName);
196 Объявляет — TManagedArray<TAttributeType>& ResultAttribute = ResultCollection.ModifyAttribute<TAttributeType>(InAttributeName, InGroupName);
198 Цикл — for (int32 i = 0; i < AttributeA.Num(); ++i)
200   Записывает в ResultAttribute[i] значение DiffAttributeValue(AttributeA[i], AttributeB[i])
```

<a id="sym-311553"></a>

## PV::DiffHelpers::DiffAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 204 · function

```
void PV::DiffHelpers::DiffAttributes(const FManagedArrayCollection & CollectionA,const FManagedArrayCollection & CollectionB,FManagedArrayCollection & ResultCollection,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 204–306

```
212 Объявляет — const FManagedArrayCollection::EArrayType ArrayTypeA = CollectionA.GetAttributeType(InAttributeName, InGroupName);
213 Объявляет — const FManagedArrayCollection::EArrayType ArrayTypeB = CollectionB.GetAttributeType(InAttributeName, InGroupName);
214 Если (ArrayTypeA != ArrayTypeB)
216   Завершает вызов без значения
219 Выбор ветви — switch (ArrayTypeA)
221   Ветка FManagedArrayCollection::EArrayType::FVectorType
222     Возвращает DiffAttributes_Internal<FVector3f>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
223   Ветка FManagedArrayCollection::EArrayType::FIntVectorType
224     Возвращает DiffAttributes_Internal<FIntVector>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
225   Ветка FManagedArrayCollection::EArrayType::FVector2DType
226     Возвращает DiffAttributes_Internal<FVector2f>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
227   Ветка FManagedArrayCollection::EArrayType::FLinearColorType
228     Возвращает DiffAttributes_Internal<FLinearColor>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
229   Ветка FManagedArrayCollection::EArrayType::FInt32Type
230     Возвращает DiffAttributes_Internal<int32>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
231   Ветка FManagedArrayCollection::EArrayType::FTransformType
232     Возвращает DiffAttributes_Internal<FTransform>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
233   Ветка FManagedArrayCollection::EArrayType::FFloatType
234     Возвращает DiffAttributes_Internal<float>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
235   Ветка FManagedArrayCollection::EArrayType::FQuatType
236     Возвращает DiffAttributes_Internal<FQuat4f>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
237   Ветка FManagedArrayCollection::EArrayType::FIntArrayType
238     Возвращает DiffAttributes_Internal<TSet<int32>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
239   Ветка FManagedArrayCollection::EArrayType::FUInt8Type
240     Возвращает DiffAttributes_Internal<uint8>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
241   Ветка FManagedArrayCollection::EArrayType::FVector2DArrayType
242     Возвращает DiffAttributes_Internal<TArray<FVector2f>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
243   Ветка FManagedArrayCollection::EArrayType::FDoubleType
244     Возвращает DiffAttributes_Internal<double>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
245   Ветка FManagedArrayCollection::EArrayType::FIntVector4Type
246     Возвращает DiffAttributes_Internal<FIntVector4>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
247   Ветка FManagedArrayCollection::EArrayType::FVector3dType
248     Возвращает DiffAttributes_Internal<FVector3d>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
249   Ветка FManagedArrayCollection::EArrayType::FIntVector2Type
250     Возвращает DiffAttributes_Internal<FIntVector2>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
251   Ветка FManagedArrayCollection::EArrayType::FIntVector2ArrayType
252     Возвращает DiffAttributes_Internal<TArray<FIntVector2>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
253   Ветка FManagedArrayCollection::EArrayType::FInt32ArrayType
254     Возвращает DiffAttributes_Internal<TArray<int32>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
255   Ветка FManagedArrayCollection::EArrayType::FFloatArrayType
256     Возвращает DiffAttributes_Internal<TArray<float>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
257   Ветка FManagedArrayCollection::EArrayType::FVector4fType
258     Возвращает DiffAttributes_Internal<FVector4f>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
259   Ветка FManagedArrayCollection::EArrayType::FFVectorArrayType
260     Возвращает DiffAttributes_Internal<TArray<FVector3f>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
261   Ветка FManagedArrayCollection::EArrayType::FTransform3fType
262     Возвращает DiffAttributes_Internal<FTransform3f>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
263   Ветка FManagedArrayCollection::EArrayType::FIntVector3ArrayType
264     Возвращает DiffAttributes_Internal<TArray<FIntVector3>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
265   Ветка FManagedArrayCollection::EArrayType::FVector4fArrayType
266     Возвращает DiffAttributes_Internal<TArray<FVector4f>>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
267   Ветка FManagedArrayCollection::EArrayType::FUintVector2Type
268     Возвращает DiffAttributes_Internal<FUintVector2>(CollectionA, CollectionB, ResultCollection, InAttributeName, InGroupName)
271   Ветка FManagedArrayCollection::EArrayType::FStringType
272   Ветка FManagedArrayCollection::EArrayType::FGuidType
273   Ветка FManagedArrayCollection::EArrayType::FVectorArrayPointerType
274   Ветка FManagedArrayCollection::EArrayType::FVectorArrayUniquePointerType
275   Ветка FManagedArrayCollection::EArrayType::FUObjectArrayType
276   Ветка FManagedArrayCollection::EArrayType::FNameType
277   Ветка FManagedArrayCollection::EArrayType::FSoftObjectPathType
278   Ветка FManagedArrayCollection::EArrayType::FBoolType
281   Ветка FManagedArrayCollection::EArrayType::FMeshSectionType
282   Ветка FManagedArrayCollection::EArrayType::FBoneNodeType
283   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3PointerType
284   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3UniquePointerType
285   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3SerializablePtrType
286   Ветка FManagedArrayCollection::EArrayType::FFBVHParticlesFloat3PointerType
287   Ветка FManagedArrayCollection::EArrayType::FFBVHParticlesFloat3UniquePointerType
288   Ветка FManagedArrayCollection::EArrayType::FTPBDRigidParticleHandle3fPtrType
289   Ветка FManagedArrayCollection::EArrayType::FTPBDGeometryCollectionParticleHandle3fPtrType
290   Ветка FManagedArrayCollection::EArrayType::FTGeometryParticle3fUniquePtrType
291   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3ThreadSafeSharedPointerType
292   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3SharedPointerType
293   Ветка FManagedArrayCollection::EArrayType::FTPBDRigidClusteredParticleHandle3fPtrType
294   Ветка FManagedArrayCollection::EArrayType::FFConvexUniquePtrType
295   Ветка FManagedArrayCollection::EArrayType::FTPBDRigidParticle3fUniquePtrType
296   Ветка FManagedArrayCollection::EArrayType::FFImplicitObjectRefCountedPtrType
297   Ветка FManagedArrayCollection::EArrayType::FFConvexRefCountedPtrType
298   Ветка FManagedArrayCollection::EArrayType::FPMatrix33dType
299   Ветка FManagedArrayCollection::EArrayType::FLinearCurveType
300   Ветка FManagedArrayCollection::EArrayType::FFVector3fNestedArrayType
301     Завершает вызов без значения
302   Ветка default
303     Вызывает ensureAlwaysMsgf(false, TEXT("Unknown attribute type"))
304     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-311554"></a>

## UPVGrowthDataDiffSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 316 · function

```
FLinearColor UPVGrowthDataDiffSettings::GetNodeTitleColor() const
```

AST · строки 316–319

```
318 Возвращает PV::NodeColors::Development
```

<a id="sym-311555"></a>

## UPVGrowthDataDiffSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 321 · function

```
FText UPVGrowthDataDiffSettings::GetCategoryOverride() const
```

AST · строки 321–324

```
323 Возвращает PV::Categories::Development
```

<a id="sym-311556"></a>

## UPVGrowthDataDiffSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 327 · function

```
FName UPVGrowthDataDiffSettings::GetDefaultNodeName() const
```

AST · строки 327–330

```
329 Возвращает FName(TEXT("GrowthDataDiff"))
```

<a id="sym-311557"></a>

## UPVGrowthDataDiffSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 332 · function

```
FText UPVGrowthDataDiffSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Growth Data Diff". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает LOCTEXT("NodeTitle", "Growth Data Diff")
```

<a id="sym-311558"></a>

## UPVGrowthDataDiffSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 337 · function

```
FText UPVGrowthDataDiffSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Diff two sets of grwoth data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает LOCTEXT("NodeTooltip", "Diff two sets of grwoth data")
```

<a id="sym-311559"></a>

## UPVGrowthDataDiffSettings::UPVGrowthDataDiffSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 343 · function

```
UPVGrowthDataDiffSettings::UPVGrowthDataDiffSettings()
```

AST · строки 343–352

```
345 Ветка препроцессора — #if WITH_EDITOR
346   Если (HasAnyFlags(RF_ClassDefaultObject))
348     Записывает в bOnlyExposeInDebugMode значение true
349     Записывает в bExposeToLibrary значение false
```

<a id="sym-311560"></a>

## UPVGrowthDataDiffSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 354 · function

```
TArray<FPCGPinProperties> UPVGrowthDataDiffSettings::InputPinProperties() const
```

AST · строки 354–369

```
356 Объявляет — TArray<FPCGPinProperties> Properties;
358 Объявляет — FPCGPinProperties& PinA = Properties.Emplace_GetRef(PVGrowthDataDiffPins::InputA, GetInputPinTypeIdentifier());
359 Вызывает PinA.SetRequiredPin()
360 Вызывает PinA.SetAllowMultipleConnections(false)
361 Записывает в PinA.bAllowMultipleData значение false
363 Объявляет — FPCGPinProperties& PinB = Properties.Emplace_GetRef(PVGrowthDataDiffPins::InputB, GetInputPinTypeIdentifier());
364 Вызывает PinB.SetRequiredPin()
365 Вызывает PinB.SetAllowMultipleConnections(false)
366 Записывает в PinB.bAllowMultipleData значение false
368 Возвращает Properties
```

<a id="sym-311561"></a>

## UPVGrowthDataDiffSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 371 · function

```
FPCGElementPtr UPVGrowthDataDiffSettings::CreateElement() const
```

AST · строки 371–374

```
373 Возвращает MakeShared<FPVGrowthDataDiffElement>()
```

<a id="sym-311562"></a>

## UPVGrowthDataDiffSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 376 · function

```
FPCGDataTypeIdentifier UPVGrowthDataDiffSettings::GetInputPinTypeIdentifier() const
```

AST · строки 376–379

```
378 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311563"></a>

## UPVGrowthDataDiffSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 381 · function

```
FPCGDataTypeIdentifier UPVGrowthDataDiffSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 381–384

```
383 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311564"></a>

## FPVGrowthDataDiffElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.cpp, строка 386 · function

```
bool FPVGrowthDataDiffElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 386–475

```
388 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowthDataDiffElement::Execute)
390 Вызывает check(InContext)
392 Объявляет — const UPVGrowthDataDiffSettings* Settings = InContext->GetInputSettings<UPVGrowthDataDiffSettings>();
393 Вызывает check(Settings)
395 Объявляет — const TArray<FPCGTaggedData> PinInputA = InContext->InputData.GetInputsByPin(PVGrowthDataDiffPins::InputA);
396 Объявляет — const TArray<FPCGTaggedData> PinInputB = InContext->InputData.GetInputsByPin(PVGrowthDataDiffPins::InputB);
398 Если (PinInputA.IsEmpty() || PinInputB.IsEmpty())
400   Возвращает true
403 Объявляет — const UPVGrowthData* GrowthDataA = Cast<UPVGrowthData>(PinInputA[0].Data);
404 Объявляет — const UPVGrowthData* GrowthDataB = Cast<UPVGrowthData>(PinInputB[0].Data);
405 Если (!GrowthDataA || !GrowthDataB)
407   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
408   Возвращает true
411 Объявляет — const FManagedArrayCollection& CollectionA = GrowthDataA->GetCollection();
412 Объявляет — const FManagedArrayCollection& CollectionB = GrowthDataB->GetCollection();
414 Если (!PV::Utilities::IsValidGrowthData(CollectionA) || !PV::Utilities::IsValidGrowthData(CollectionB))
416   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
417   Возвращает true
420 Если (!PV::DiffHelpers::HasSameGrowthDataHierarchy(CollectionA, CollectionB))
422   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("DifferentHierarchy", "Plant hierarchy is not the same"), InContext)
423   Возвращает true
426 Объявляет — FManagedArrayCollection DiffCollection;
429 Вызывает PV::FPointPositionAttribute::CopyAttribute(CollectionA, DiffCollection)
430 Вызывает PV::FBranchPointsAttribute::CopyAttribute(CollectionA, DiffCollection)
431 Вызывает PV::FBranchParentNumberAttribute::CopyAttribute(CollectionA, DiffCollection)
432 Вызывает PV::FBranchParentsAttribute::CopyAttribute(CollectionA, DiffCollection)
433 Вызывает PV::FBranchNumberAttribute::CopyAttribute(CollectionA, DiffCollection)
434 Вызывает PV::FBranchChildrenAttribute::CopyAttribute(CollectionA, DiffCollection)
435 Вызывает PV::FBranchHierarchyNumberAttribute::CopyAttribute(CollectionA, DiffCollection)
436 Вызывает PV::FBranchPlantNumberAttribute::CopyAttribute(CollectionA, DiffCollection)
439 Объявляет — const static TArray<FManagedArrayCollection::FManagedType> AttributesToDiff = { PV::FBranchSourceBudNumberAttribute::ManagedType, PV::FPointLengthFromRootAttribute::ManagedType, PV::FPointLengthFromSeedAttribute::ManagedType, PV::FPointScaleGradientAttribute::ManagedType, PV::FPointHullGradientAttribute::ManagedType, PV::FPointMainTrunkGradientAttribute::ManagedType, PV::FPointGroundGradientAttribute::ManagedType, PV::FPointScaleAttribute::ManagedType, PV::FBudDirectionAttribute::ManagedType, PV::FBudStatusAttribute::ManagedType, PV::FBudLateralMeristemAttribute::ManagedType, PV::FBudHormoneLevelsAttribute::ManagedType, PV::FPointPlantGradientAttribute::ManagedType, PV::FPointBudNumberAttribute::ManagedType, PV::FPointNjordPixelIndexAttribute::ManagedType, PV::FBudLightDetectedAttribute::ManagedType, PV::FBudDevelopmentAttribute::ManagedType, };
459 Перебор — for (const auto& ManagedType : AttributesToDiff)
461   Если (CollectionA.GetAttributeType(ManagedType.Name, ManagedType.Group) != ManagedType.Type || CollectionB.GetAttributeType(ManagedType.Name, ManagedType.Group) != ManagedType.Type)
464     Переходит к следующей итерации — continue;
467   Вызывает PV::DiffHelpers::DiffAttributes(CollectionA, CollectionB, DiffCollection, ManagedType.Name, ManagedType.Group)
470 Объявляет — UPVGrowthData* OutGrowthData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
471 Вызывает OutGrowthData->Initialize(MoveTemp(DiffCollection))
472 Вызывает InContext->OutputData.TaggedData.Emplace(OutGrowthData)
474 Возвращает true
```

<a id="sym-311565"></a>

## UPVGrowthDataDiffSettings::UPVGrowthDataDiffSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 16 · prototype

```
UPVGrowthDataDiffSettings::UPVGrowthDataDiffSettings()
```

[Разбор связанной реализации](symbols-0312.md#sym-311559)

<a id="sym-311566"></a>

## UPVGrowthDataDiffSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 19 · prototype

```
FName UPVGrowthDataDiffSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311556)

<a id="sym-311567"></a>

## UPVGrowthDataDiffSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 20 · prototype

```
FText UPVGrowthDataDiffSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311557)

<a id="sym-311568"></a>

## UPVGrowthDataDiffSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 21 · prototype

```
FText UPVGrowthDataDiffSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311558)

<a id="sym-311569"></a>

## UPVGrowthDataDiffSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 22 · prototype

```
FLinearColor UPVGrowthDataDiffSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311554)

<a id="sym-311570"></a>

## UPVGrowthDataDiffSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 23 · prototype

```
FText UPVGrowthDataDiffSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311555)

<a id="sym-311571"></a>

## UPVGrowthDataDiffSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVGrowthDataDiffSettings::GetDefaultRenderType() const
```

AST · строки 25–25

```
25 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-311572"></a>

## UPVGrowthDataDiffSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPVGrowthDataDiffSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311560)

<a id="sym-311573"></a>

## UPVGrowthDataDiffSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 30 · prototype

```
FPCGDataTypeIdentifier UPVGrowthDataDiffSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311562)

<a id="sym-311574"></a>

## UPVGrowthDataDiffSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 31 · prototype

```
FPCGDataTypeIdentifier UPVGrowthDataDiffSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311563)

<a id="sym-311575"></a>

## UPVGrowthDataDiffSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 32 · prototype

```
FPCGElementPtr UPVGrowthDataDiffSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311561)

<a id="sym-311576"></a>

## FPVGrowthDataDiffElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataDiffSettings.h, строка 38 · prototype

```
bool FPVGrowthDataDiffElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311564)

<a id="sym-311577"></a>

## UPVGrowthDataJsonImporterSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 17 · function

```
FLinearColor UPVGrowthDataJsonImporterSettings::GetNodeTitleColor() const
```

AST · строки 17–20

```
19 Возвращает PV::NodeColors::Development
```

<a id="sym-311578"></a>

## UPVGrowthDataJsonImporterSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 22 · function

```
FText UPVGrowthDataJsonImporterSettings::GetCategoryOverride() const
```

AST · строки 22–25

```
24 Возвращает PV::Categories::Development
```

<a id="sym-311579"></a>

## UPVGrowthDataJsonImporterSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 28 · function

```
FName UPVGrowthDataJsonImporterSettings::GetDefaultNodeName() const
```

AST · строки 28–31

```
30 Возвращает FName(TEXT("GrowthDataJsonImporter"))
```

<a id="sym-311580"></a>

## UPVGrowthDataJsonImporterSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 33 · function

```
FText UPVGrowthDataJsonImporterSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Growth Data Json Importer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("NodeTitle", "Growth Data Json Importer")
```

<a id="sym-311581"></a>

## UPVGrowthDataJsonImporterSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 38 · function

```
FText UPVGrowthDataJsonImporterSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Imports growth data from a json file". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("NodeTooltip", "Imports growth data from a json file")
```

<a id="sym-311582"></a>

## UPVGrowthDataJsonImporterSettings::UPVGrowthDataJsonImporterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 44 · function

```
UPVGrowthDataJsonImporterSettings::UPVGrowthDataJsonImporterSettings()
```

AST · строки 44–53

```
46 Ветка препроцессора — #if WITH_EDITOR
47   Если (HasAnyFlags(RF_ClassDefaultObject))
49     Записывает в bOnlyExposeInDebugMode значение true
50     Записывает в bExposeToLibrary значение false
```

<a id="sym-311583"></a>

## UPVGrowthDataJsonImporterSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 55 · function

```
TArray<FPCGPinProperties> UPVGrowthDataJsonImporterSettings::InputPinProperties() const
```

AST · строки 55–58

```
57 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311584"></a>

## UPVGrowthDataJsonImporterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 60 · function

```
FPCGElementPtr UPVGrowthDataJsonImporterSettings::CreateElement() const
```

AST · строки 60–63

```
62 Возвращает MakeShared<FPVGrowthDataJsonImporterElement>()
```

<a id="sym-311585"></a>

## UPVGrowthDataJsonImporterSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 65 · function

```
FPCGDataTypeIdentifier UPVGrowthDataJsonImporterSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 65–68

```
67 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311586"></a>

## FPVGrowthDataJsonImporterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.cpp, строка 70 · function

```
bool FPVGrowthDataJsonImporterElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 70–94

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowthDataJsonImporterElement::Execute)
74 Вызывает check(InContext)
76 Объявляет — const UPVGrowthDataJsonImporterSettings* Settings = InContext->GetInputSettings<UPVGrowthDataJsonImporterSettings>();
77 Вызывает check(Settings)
79 Объявляет — FString ErrorMessage;
80 Объявляет — FManagedArrayCollection Collection;
81 Объявляет — bool bSuccess = PV::JSON::LoadGrowthDataJsonToCollection(Collection, Settings->GrowthDataFile.FilePath, ErrorMessage);
82 Если (!bSuccess)
84   Вызывает UE_LOGF(LogProceduralVegetation, Error, "%ls", *ErrorMessage)
85   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
86   Возвращает true
89 Объявляет — UPVGrowthData* OutGrowthData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
90 Вызывает OutGrowthData->Initialize(MoveTemp(Collection))
91 Вызывает InContext->OutputData.TaggedData.Emplace(OutGrowthData)
93 Возвращает true
```

<a id="sym-311587"></a>

## UPVGrowthDataJsonImporterSettings::UPVGrowthDataJsonImporterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 16 · prototype

```
UPVGrowthDataJsonImporterSettings::UPVGrowthDataJsonImporterSettings()
```

[Разбор связанной реализации](symbols-0312.md#sym-311582)

<a id="sym-311588"></a>

## UPVGrowthDataJsonImporterSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 19 · prototype

```
FName UPVGrowthDataJsonImporterSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311579)

<a id="sym-311589"></a>

## UPVGrowthDataJsonImporterSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 20 · prototype

```
FText UPVGrowthDataJsonImporterSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311580)

<a id="sym-311590"></a>

## UPVGrowthDataJsonImporterSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 21 · prototype

```
FText UPVGrowthDataJsonImporterSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311581)

<a id="sym-311591"></a>

## UPVGrowthDataJsonImporterSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 22 · prototype

```
FLinearColor UPVGrowthDataJsonImporterSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311577)

<a id="sym-311592"></a>

## UPVGrowthDataJsonImporterSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 23 · prototype

```
FText UPVGrowthDataJsonImporterSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311578)

<a id="sym-311593"></a>

## UPVGrowthDataJsonImporterSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVGrowthDataJsonImporterSettings::GetDefaultRenderType() const
```

AST · строки 25–25

```
25 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-311594"></a>

## UPVGrowthDataJsonImporterSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPVGrowthDataJsonImporterSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311583)

<a id="sym-311595"></a>

## UPVGrowthDataJsonImporterSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 30 · prototype

```
FPCGDataTypeIdentifier UPVGrowthDataJsonImporterSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311585)

<a id="sym-311596"></a>

## UPVGrowthDataJsonImporterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 31 · prototype

```
FPCGElementPtr UPVGrowthDataJsonImporterSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311584)

<a id="sym-311597"></a>

## FPVGrowthDataJsonImporterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVGrowthDataJsonImporterSettings.h, строка 41 · prototype

```
bool FPVGrowthDataJsonImporterElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311586)

<a id="sym-311598"></a>

## UPVMockTreeImporterSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 15 · function

```
FLinearColor UPVMockTreeImporterSettings::GetNodeTitleColor() const
```

AST · строки 15–18

```
17 Возвращает PV::NodeColors::Development
```

<a id="sym-311599"></a>

## UPVMockTreeImporterSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 20 · function

```
FText UPVMockTreeImporterSettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::Development
```

<a id="sym-311600"></a>

## UPVMockTreeImporterSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 26 · function

```
FName UPVMockTreeImporterSettings::GetDefaultNodeName() const
```

AST · строки 26–29

```
28 Возвращает FName(TEXT("ProceduralVegetationMockTreeImporter"))
```

<a id="sym-311601"></a>

## UPVMockTreeImporterSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 31 · function

```
FText UPVMockTreeImporterSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mock Tree Importer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("NodeTitle", "Mock Tree Importer")
```

<a id="sym-311602"></a>

## UPVMockTreeImporterSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 36 · function

```
FText UPVMockTreeImporterSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Create Procedural Vegetation Skeleton based of the Mock Tree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("NodeTooltip", "Create Procedural Vegetation Skeleton based of the Mock Tree")
```

<a id="sym-311603"></a>

## UPVMockTreeImporterSettings::UPVMockTreeImporterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 42 · function

```
UPVMockTreeImporterSettings::UPVMockTreeImporterSettings()
```

AST · строки 42–51

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Если (HasAnyFlags(RF_ClassDefaultObject))
47     Записывает в bOnlyExposeInDebugMode значение true
48     Записывает в bExposeToLibrary значение false
```

<a id="sym-311604"></a>

## UPVMockTreeImporterSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 53 · function

```
TArray<FPCGPinProperties> UPVMockTreeImporterSettings::InputPinProperties() const
```

AST · строки 53–56

```
55 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311605"></a>

## UPVMockTreeImporterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 58 · function

```
FPCGElementPtr UPVMockTreeImporterSettings::CreateElement() const
```

AST · строки 58–61

```
60 Возвращает MakeShared<FPVMockTreeImporterElement>()
```

<a id="sym-311606"></a>

## UPVMockTreeImporterSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 63 · function

```
FPCGDataTypeIdentifier UPVMockTreeImporterSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 63–66

```
65 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311607"></a>

## FPVMockTreeImporterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.cpp, строка 68 · function

```
bool FPVMockTreeImporterElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 68–88

```
70 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMockTreeImporterElement::Execute)
72 Вызывает check(InContext)
74 Объявляет — const UPVMockTreeImporterSettings* Settings = InContext->GetInputSettings<UPVMockTreeImporterSettings>();
75 Вызывает check(Settings)
77 Объявляет — FManagedArrayCollection Collection;
78 Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
79   Записывает в Collection значение MoveTemp(*PVMockTreeCollection::CreateCollection())
82 Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
83 Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(Collection))
85 Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
87 Возвращает true
```

<a id="sym-311608"></a>

## UPVMockTreeImporterSettings::UPVMockTreeImporterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 16 · prototype

```
UPVMockTreeImporterSettings::UPVMockTreeImporterSettings()
```

[Разбор связанной реализации](symbols-0312.md#sym-311603)

<a id="sym-311609"></a>

## UPVMockTreeImporterSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 19 · prototype

```
FName UPVMockTreeImporterSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311600)

<a id="sym-311610"></a>

## UPVMockTreeImporterSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 20 · prototype

```
FText UPVMockTreeImporterSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311601)

<a id="sym-311611"></a>

## UPVMockTreeImporterSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 21 · prototype

```
FText UPVMockTreeImporterSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311602)

<a id="sym-311612"></a>

## UPVMockTreeImporterSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 22 · prototype

```
FLinearColor UPVMockTreeImporterSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311598)

<a id="sym-311613"></a>

## UPVMockTreeImporterSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 23 · prototype

```
FText UPVMockTreeImporterSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311599)

<a id="sym-311614"></a>

## UPVMockTreeImporterSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVMockTreeImporterSettings::GetDefaultRenderType() const
```

AST · строки 25–25

```
25 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-311615"></a>

## UPVMockTreeImporterSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPVMockTreeImporterSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311604)

<a id="sym-311616"></a>

## UPVMockTreeImporterSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 30 · prototype

```
FPCGDataTypeIdentifier UPVMockTreeImporterSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311606)

<a id="sym-311617"></a>

## UPVMockTreeImporterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 31 · prototype

```
FPCGElementPtr UPVMockTreeImporterSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311605)

<a id="sym-311618"></a>

## FPVMockTreeImporterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVMockTreeImporterSettings.h, строка 37 · prototype

```
bool FPVMockTreeImporterElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311607)

<a id="sym-311619"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 12 · function

```
FLinearColor UPVRecomputeGrowthDataAttributesSettings::GetNodeTitleColor() const
```

AST · строки 12–15

```
14 Возвращает PV::NodeColors::Development
```

<a id="sym-311620"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 17 · function

```
FText UPVRecomputeGrowthDataAttributesSettings::GetCategoryOverride() const
```

AST · строки 17–20

```
19 Возвращает PV::Categories::Development
```

<a id="sym-311621"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 23 · function

```
FName UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeName() const
```

AST · строки 23–26

```
25 Возвращает FName(TEXT("RecomputeGrowthDataAttributes"))
```

<a id="sym-311622"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 28 · function

```
FText UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Recompute Growth Data Attributes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("NodeTitle", "Recompute Growth Data Attributes")
```

<a id="sym-311623"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 33 · function

```
FText UPVRecomputeGrowthDataAttributesSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Recomputes all growth data attributes using the plant skeleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("NodeTooltip", "Recomputes all growth data attributes using the plant skeleton")
```

<a id="sym-311624"></a>

## UPVRecomputeGrowthDataAttributesSettings::UPVRecomputeGrowthDataAttributesSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 39 · function

```
UPVRecomputeGrowthDataAttributesSettings::UPVRecomputeGrowthDataAttributesSettings()
```

AST · строки 39–48

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (HasAnyFlags(RF_ClassDefaultObject))
44     Записывает в bOnlyExposeInDebugMode значение true
45     Записывает в bExposeToLibrary значение false
```

<a id="sym-311625"></a>

## UPVRecomputeGrowthDataAttributesSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 50 · function

```
FPCGElementPtr UPVRecomputeGrowthDataAttributesSettings::CreateElement() const
```

AST · строки 50–53

```
52 Возвращает MakeShared<FPVRecomputeGrowthDataAttributesElement>()
```

<a id="sym-311626"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 55 · function

```
FPCGDataTypeIdentifier UPVRecomputeGrowthDataAttributesSettings::GetInputPinTypeIdentifier() const
```

AST · строки 55–58

```
57 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311627"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 60 · function

```
FPCGDataTypeIdentifier UPVRecomputeGrowthDataAttributesSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 60–63

```
62 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311628"></a>

## FPVRecomputeGrowthDataAttributesElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.cpp, строка 65 · function

```
bool FPVRecomputeGrowthDataAttributesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 65–91

```
67 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVRecomputeGrowthDataAttributesElement::Execute)
69 Вызывает check(InContext)
71 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
73   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
75     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
77     Вызывает PV::AttributesHelper::RecomputeAllGrowthDataAttributes(OutCollection)
79     Объявляет — UPVGrowthData* OutGrowthData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
80     Вызывает OutGrowthData->Initialize(MoveTemp(OutCollection))
81     Вызывает InContext->OutputData.TaggedData.Emplace(OutGrowthData)
83   Иначе
85     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
86     Возвращает true
90 Возвращает true
```

<a id="sym-311629"></a>

## UPVRecomputeGrowthDataAttributesSettings::UPVRecomputeGrowthDataAttributesSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 16 · prototype

```
UPVRecomputeGrowthDataAttributesSettings::UPVRecomputeGrowthDataAttributesSettings()
```

[Разбор связанной реализации](symbols-0312.md#sym-311624)

<a id="sym-311630"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 19 · prototype

```
FName UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311621)

<a id="sym-311631"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 20 · prototype

```
FText UPVRecomputeGrowthDataAttributesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311622)

<a id="sym-311632"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 21 · prototype

```
FText UPVRecomputeGrowthDataAttributesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311623)

<a id="sym-311633"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 22 · prototype

```
FLinearColor UPVRecomputeGrowthDataAttributesSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311619)

<a id="sym-311634"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 23 · prototype

```
FText UPVRecomputeGrowthDataAttributesSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311620)

<a id="sym-311635"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVRecomputeGrowthDataAttributesSettings::GetDefaultRenderType() const
```

AST · строки 25–25

```
25 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-311636"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 29 · prototype

```
FPCGDataTypeIdentifier UPVRecomputeGrowthDataAttributesSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311626)

<a id="sym-311637"></a>

## UPVRecomputeGrowthDataAttributesSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 30 · prototype

```
FPCGDataTypeIdentifier UPVRecomputeGrowthDataAttributesSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311627)

<a id="sym-311638"></a>

## UPVRecomputeGrowthDataAttributesSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 31 · prototype

```
FPCGElementPtr UPVRecomputeGrowthDataAttributesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311625)

<a id="sym-311639"></a>

## FPVRecomputeGrowthDataAttributesElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/Development/PVRecomputeGrowthDataAttributesSettings.h, строка 37 · prototype

```
bool FPVRecomputeGrowthDataAttributesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311628)

<a id="sym-311640"></a>

## UPVDistributionBaseSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionBaseSettings.cpp, строка 7 · function

```
FLinearColor UPVDistributionBaseSettings::GetNodeTitleColor() const
```

AST · строки 7–10

```
9 Возвращает PV::NodeColors::Foliage
```

<a id="sym-311641"></a>

## UPVDistributionBaseSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionBaseSettings.cpp, строка 12 · function

```
FText UPVDistributionBaseSettings::GetCategoryOverride() const
```

AST · строки 12–15

```
14 Возвращает PV::Categories::DistributionSettings
```

<a id="sym-311642"></a>

## UPVDistributionBaseSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionBaseSettings.h, строка 15 · prototype

```
FLinearColor UPVDistributionBaseSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311640)

<a id="sym-311643"></a>

## UPVDistributionBaseSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionBaseSettings.h, строка 16 · prototype

```
FText UPVDistributionBaseSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311641)

<a id="sym-311644"></a>

## UPVDistributionBaseSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionBaseSettings.h, строка 17 · function

```
TArray<EPVRenderType> UPVDistributionBaseSettings::GetDefaultRenderType() const
```

AST · строки 17–17

```
17 Возвращает TArray{ EPVRenderType::None }
```

<a id="sym-311645"></a>

## UPVDistributionConditionSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.cpp, строка 10 · function

```
FText UPVDistributionConditionSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Distribution Condition Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("NodeTitle", "Distribution Condition Settings")
```

<a id="sym-311646"></a>

## UPVDistributionConditionSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.cpp, строка 16 · function

```
FPCGDataTypeIdentifier UPVDistributionConditionSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 16–19

```
18 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionConditionSettings::AsId() }
```

<a id="sym-311647"></a>

## UPVDistributionConditionSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.cpp, строка 21 · function

```
FPCGElementPtr UPVDistributionConditionSettings::CreateElement() const
```

AST · строки 21–24

```
23 Возвращает MakeShared<FPVDistributionConditionElement>()
```

<a id="sym-311648"></a>

## FPVDistributionConditionElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.cpp, строка 26 · function

```
bool FPVDistributionConditionElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 26–40

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDistributionConditionElement::Execute)
30 Вызывает check(InContext)
32 Объявляет — const UPVDistributionConditionSettings* Settings = InContext->GetInputSettings<UPVDistributionConditionSettings>();
33 Вызывает check(Settings)
35 Объявляет — UPVDistributionConditionSettingsData* OutData = FPCGContext::NewObject_AnyThread<UPVDistributionConditionSettingsData>(InContext);
36 Записывает в OutData->Params значение Settings->Params
38 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311649"></a>

## UPVDistributionConditionSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.h, строка 16 · function

```
FName UPVDistributionConditionSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("DistributionConditionSettings"))
```

<a id="sym-311650"></a>

## UPVDistributionConditionSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.h, строка 17 · prototype

```
FText UPVDistributionConditionSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311645)

<a id="sym-311651"></a>

## UPVDistributionConditionSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.h, строка 21 · function

```
TArray<FPCGPinProperties> UPVDistributionConditionSettings::InputPinProperties() const
```

AST · строки 21–21

```
21 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311652"></a>

## UPVDistributionConditionSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.h, строка 22 · prototype

```
FPCGDataTypeIdentifier UPVDistributionConditionSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311646)

<a id="sym-311653"></a>

## UPVDistributionConditionSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.h, строка 23 · prototype

```
FPCGElementPtr UPVDistributionConditionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311647)

<a id="sym-311654"></a>

## FPVDistributionConditionElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionConditionSettings.h, строка 33 · prototype

```
bool FPVDistributionConditionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311648)

<a id="sym-311655"></a>

## UPVDistributionHormoneBasedSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.cpp, строка 10 · function

```
FText UPVDistributionHormoneBasedSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Distribution Hormone Based Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("NodeTitle", "Distribution Hormone Based Settings")
```

<a id="sym-311656"></a>

## UPVDistributionHormoneBasedSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.cpp, строка 16 · function

```
FPCGDataTypeIdentifier UPVDistributionHormoneBasedSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 16–19

```
18 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionHormoneBasedSettings::AsId() }
```

<a id="sym-311657"></a>

## UPVDistributionHormoneBasedSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.cpp, строка 21 · function

```
FPCGElementPtr UPVDistributionHormoneBasedSettings::CreateElement() const
```

AST · строки 21–24

```
23 Возвращает MakeShared<FPVDistributionHormoneBasedElement>()
```

<a id="sym-311658"></a>

## FPVDistributionHormoneBasedElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.cpp, строка 26 · function

```
bool FPVDistributionHormoneBasedElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 26–40

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDistributionHormoneBasedElement::Execute)
30 Вызывает check(InContext)
32 Объявляет — const UPVDistributionHormoneBasedSettings* Settings = InContext->GetInputSettings<UPVDistributionHormoneBasedSettings>();
33 Вызывает check(Settings)
35 Объявляет — UPVDistributionHormoneBasedSettingsData* OutData = FPCGContext::NewObject_AnyThread<UPVDistributionHormoneBasedSettingsData>(InContext);
36 Записывает в OutData->Params значение Settings->Params
38 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311659"></a>

## UPVDistributionHormoneBasedSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.h, строка 16 · function

```
FName UPVDistributionHormoneBasedSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("DistributionHormoneBasedSettings"))
```

<a id="sym-311660"></a>

## UPVDistributionHormoneBasedSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.h, строка 17 · prototype

```
FText UPVDistributionHormoneBasedSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311655)

<a id="sym-311661"></a>

## UPVDistributionHormoneBasedSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.h, строка 21 · function

```
TArray<FPCGPinProperties> UPVDistributionHormoneBasedSettings::InputPinProperties() const
```

AST · строки 21–21

```
21 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311662"></a>

## UPVDistributionHormoneBasedSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.h, строка 22 · prototype

```
FPCGDataTypeIdentifier UPVDistributionHormoneBasedSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311656)

<a id="sym-311663"></a>

## UPVDistributionHormoneBasedSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.h, строка 23 · prototype

```
FPCGElementPtr UPVDistributionHormoneBasedSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311657)

<a id="sym-311664"></a>

## FPVDistributionHormoneBasedElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionHormoneBasedSettings.h, строка 33 · prototype

```
bool FPVDistributionHormoneBasedElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311658)

<a id="sym-311665"></a>

## UPVDistributionParametricSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.cpp, строка 10 · function

```
FText UPVDistributionParametricSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Distribution Parametric Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("NodeTitle", "Distribution Parametric Settings")
```

<a id="sym-311666"></a>

## UPVDistributionParametricSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.cpp, строка 16 · function

```
FPCGDataTypeIdentifier UPVDistributionParametricSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 16–19

```
18 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionParametricSettings::AsId() }
```

<a id="sym-311667"></a>

## UPVDistributionParametricSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.cpp, строка 21 · function

```
FPCGElementPtr UPVDistributionParametricSettings::CreateElement() const
```

AST · строки 21–24

```
23 Возвращает MakeShared<FPVDistributionParametricElement>()
```

<a id="sym-311668"></a>

## FPVDistributionParametricElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.cpp, строка 26 · function

```
bool FPVDistributionParametricElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 26–40

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDistributionParametricElement::Execute)
30 Вызывает check(InContext)
32 Объявляет — const UPVDistributionParametricSettings* Settings = InContext->GetInputSettings<UPVDistributionParametricSettings>();
33 Вызывает check(Settings)
35 Объявляет — UPVDistributionParametricSettingsData* OutData = FPCGContext::NewObject_AnyThread<UPVDistributionParametricSettingsData>(InContext);
36 Записывает в OutData->Params значение Settings->Params
38 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311669"></a>

## UPVDistributionParametricSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.h, строка 16 · function

```
FName UPVDistributionParametricSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("DistributionParametricSettings"))
```

<a id="sym-311670"></a>

## UPVDistributionParametricSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.h, строка 17 · prototype

```
FText UPVDistributionParametricSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311665)

<a id="sym-311671"></a>

## UPVDistributionParametricSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.h, строка 21 · function

```
TArray<FPCGPinProperties> UPVDistributionParametricSettings::InputPinProperties() const
```

AST · строки 21–21

```
21 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311672"></a>

## UPVDistributionParametricSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.h, строка 22 · prototype

```
FPCGDataTypeIdentifier UPVDistributionParametricSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311666)

<a id="sym-311673"></a>

## UPVDistributionParametricSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.h, строка 23 · prototype

```
FPCGElementPtr UPVDistributionParametricSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311667)

<a id="sym-311674"></a>

## FPVDistributionParametricElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionParametricSettings.h, строка 33 · prototype

```
bool FPVDistributionParametricElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311668)

<a id="sym-311675"></a>

## UPVDistributionVectorSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.cpp, строка 10 · function

```
FText UPVDistributionVectorSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Distribution Vector Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("NodeTitle", "Distribution Vector Settings")
```

<a id="sym-311676"></a>

## UPVDistributionVectorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.cpp, строка 16 · function

```
FPCGDataTypeIdentifier UPVDistributionVectorSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 16–19

```
18 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionVectorSettings::AsId() }
```

<a id="sym-311677"></a>

## UPVDistributionVectorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.cpp, строка 21 · function

```
FPCGElementPtr UPVDistributionVectorSettings::CreateElement() const
```

AST · строки 21–24

```
23 Возвращает MakeShared<FPVDistributionVectorElement>()
```

<a id="sym-311678"></a>

## FPVDistributionVectorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.cpp, строка 26 · function

```
bool FPVDistributionVectorElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 26–40

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVDistributionVectorElement::Execute)
30 Вызывает check(InContext)
32 Объявляет — const UPVDistributionVectorSettings* Settings = InContext->GetInputSettings<UPVDistributionVectorSettings>();
33 Вызывает check(Settings)
35 Объявляет — UPVDistributionVectorSettingsData* OutData = FPCGContext::NewObject_AnyThread<UPVDistributionVectorSettingsData>(InContext);
36 Записывает в OutData->Params значение Settings->Params
38 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311679"></a>

## UPVDistributionVectorSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.h, строка 16 · function

```
FName UPVDistributionVectorSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("DistributionVectorSettings"))
```

<a id="sym-311680"></a>

## UPVDistributionVectorSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.h, строка 17 · prototype

```
FText UPVDistributionVectorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311675)

<a id="sym-311681"></a>

## UPVDistributionVectorSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.h, строка 21 · function

```
TArray<FPCGPinProperties> UPVDistributionVectorSettings::InputPinProperties() const
```

AST · строки 21–21

```
21 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311682"></a>

## UPVDistributionVectorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.h, строка 22 · prototype

```
FPCGDataTypeIdentifier UPVDistributionVectorSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311676)

<a id="sym-311683"></a>

## UPVDistributionVectorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.h, строка 23 · prototype

```
FPCGElementPtr UPVDistributionVectorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311677)

<a id="sym-311684"></a>

## FPVDistributionVectorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/DistributionSettings/PVDistributionVectorSettings.h, строка 33 · prototype

```
bool FPVDistributionVectorElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311678)

<a id="sym-311685"></a>

## UPVGrowerAgeSenescenceSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.cpp, строка 13 · function

```
FText UPVGrowerAgeSenescenceSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Age Senescence Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Age Senescence Settings")
```

<a id="sym-311686"></a>

## UPVGrowerAgeSenescenceSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.cpp, строка 19 · function

```
FPCGDataTypeIdentifier UPVGrowerAgeSenescenceSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 19–22

```
21 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerAgeSenescence::AsId() }
```

<a id="sym-311687"></a>

## UPVGrowerAgeSenescenceSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.cpp, строка 24 · function

```
FPCGElementPtr UPVGrowerAgeSenescenceSettings::CreateElement() const
```

AST · строки 24–27

```
26 Возвращает MakeShared<FPVAgeSenescenceElement>()
```

<a id="sym-311688"></a>

## FPVAgeSenescenceElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.cpp, строка 29 · function

```
bool FPVAgeSenescenceElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 29–44

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVAgeSenescenceElement::Execute)
33 Вызывает check(InContext)
35 Объявляет — const UPVGrowerAgeSenescenceSettings* Settings = InContext->GetInputSettings<UPVGrowerAgeSenescenceSettings>();
36 Вызывает check(Settings)
38 Объявляет — UPVGrowerAgeSenescenceData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerAgeSenescenceData>(InContext);
39 Записывает в OutData->Params значение Settings->Params
41 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
43 Возвращает true
```

<a id="sym-311689"></a>

## UPVGrowerAgeSenescenceSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.h, строка 18 · function

```
FName UPVGrowerAgeSenescenceSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("GrowerAgeSenescence"))
```

<a id="sym-311690"></a>

## UPVGrowerAgeSenescenceSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.h, строка 19 · prototype

```
FText UPVGrowerAgeSenescenceSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311685)

<a id="sym-311691"></a>

## UPVGrowerAgeSenescenceSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVGrowerAgeSenescenceSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311686)

<a id="sym-311692"></a>

## UPVGrowerAgeSenescenceSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.h, строка 24 · prototype

```
FPCGElementPtr UPVGrowerAgeSenescenceSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311687)

<a id="sym-311693"></a>

## FPVAgeSenescenceElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAgeSenescenceSettings.h, строка 34 · prototype

```
bool FPVAgeSenescenceElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311688)

<a id="sym-311694"></a>

## UPVGrowerAuxinSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.cpp, строка 13 · function

```
FText UPVGrowerAuxinSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Auxin Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Auxin Settings")
```

<a id="sym-311695"></a>

## UPVGrowerAuxinSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.cpp, строка 19 · function

```
FString UPVGrowerAuxinSettings::GetAdditionalTitleInformation() const
```

Возвращает результат ParamsWithTargets.Targets.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ParamsWithTargets.Targets.ToString()
```

<a id="sym-311696"></a>

## UPVGrowerAuxinSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.cpp, строка 24 · function

```
FPCGDataTypeIdentifier UPVGrowerAuxinSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 24–27

```
26 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerAuxin::AsId() }
```

<a id="sym-311697"></a>

## UPVGrowerAuxinSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.cpp, строка 29 · function

```
FPCGElementPtr UPVGrowerAuxinSettings::CreateElement() const
```

AST · строки 29–32

```
31 Возвращает MakeShared<FPVGrowerAuxinElement>()
```

<a id="sym-311698"></a>

## FPVGrowerAuxinElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.cpp, строка 34 · function

```
bool FPVGrowerAuxinElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 34–49

```
36 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerAuxinElement::Execute)
38 Вызывает check(InContext)
40 Объявляет — const UPVGrowerAuxinSettings* Settings = InContext->GetInputSettings<UPVGrowerAuxinSettings>();
41 Вызывает check(Settings)
43 Объявляет — UPVGrowerAuxinData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerAuxinData>(InContext);
44 Записывает в OutData->ParamsWithTargets значение Settings->ParamsWithTargets
46 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
48 Возвращает true
```

<a id="sym-311699"></a>

## UPVGrowerAuxinSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.h, строка 16 · function

```
FName UPVGrowerAuxinSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("GrowerAuxinSettings"))
```

<a id="sym-311700"></a>

## UPVGrowerAuxinSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.h, строка 17 · prototype

```
FText UPVGrowerAuxinSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311694)

<a id="sym-311701"></a>

## UPVGrowerAuxinSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.h, строка 20 · prototype

```
FString UPVGrowerAuxinSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311695)

<a id="sym-311702"></a>

## UPVGrowerAuxinSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVGrowerAuxinSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311696)

<a id="sym-311703"></a>

## UPVGrowerAuxinSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.h, строка 24 · prototype

```
FPCGElementPtr UPVGrowerAuxinSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311697)

<a id="sym-311704"></a>

## FPVGrowerAuxinElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerAuxinSettings.h, строка 34 · prototype

```
bool FPVGrowerAuxinElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311698)

<a id="sym-311705"></a>

## UPVGrowerBaseSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.cpp, строка 9 · function

```
FLinearColor UPVGrowerBaseSettings::GetNodeTitleColor() const
```

AST · строки 9–12

```
11 Возвращает PV::NodeColors::Growth
```

<a id="sym-311706"></a>

## UPVGrowerBaseSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.cpp, строка 14 · function

```
FText UPVGrowerBaseSettings::GetCategoryOverride() const
```

AST · строки 14–17

```
16 Возвращает PV::Categories::GrowthSettings
```

<a id="sym-311707"></a>

## UPVGrowerBaseSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.cpp, строка 21 · function

```
FText UPVGrowerBaseSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip","\n\nPress Ctrl + L to lock/unlock node output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("NodeTooltip","\n\nPress Ctrl + L to lock/unlock node output")
```

<a id="sym-311708"></a>

## UPVGrowerBaseSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.cpp, строка 28 · function

```
TArray<FPCGPinProperties> UPVGrowerBaseSettings::InputPinProperties() const
```

AST · строки 28–31

```
30 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311709"></a>

## UPVGrowerBaseSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.h, строка 15 · function

```
FName UPVGrowerBaseSettings::GetDefaultNodeName() const
```

AST · строки 15–15

```
15 Возвращает FName(TEXT("UPVGrowerBaseSettings"))
```

<a id="sym-311710"></a>

## UPVGrowerBaseSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.h, строка 16 · prototype

```
FText UPVGrowerBaseSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311707)

<a id="sym-311711"></a>

## UPVGrowerBaseSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.h, строка 17 · prototype

```
FLinearColor UPVGrowerBaseSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311705)

<a id="sym-311712"></a>

## UPVGrowerBaseSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.h, строка 18 · prototype

```
FText UPVGrowerBaseSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311706)

<a id="sym-311713"></a>

## UPVGrowerBaseSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.h, строка 19 · function

```
TArray<EPVRenderType> UPVGrowerBaseSettings::GetDefaultRenderType() const
```

AST · строки 19–19

```
19 Возвращает TArray{ EPVRenderType::None }
```

<a id="sym-311714"></a>

## UPVGrowerBaseSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBaseSettings.h, строка 23 · prototype

```
TArray<FPCGPinProperties> UPVGrowerBaseSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311708)

<a id="sym-311715"></a>

## UPVGrowerBifurcationSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.cpp, строка 13 · function

```
FText UPVGrowerBifurcationSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Bifurcation Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Bifurcation Settings")
```

<a id="sym-311716"></a>

## UPVGrowerBifurcationSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.cpp, строка 19 · function

```
FString UPVGrowerBifurcationSettings::GetAdditionalTitleInformation() const
```

Возвращает результат ParamsWithTargets.Targets.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ParamsWithTargets.Targets.ToString()
```

<a id="sym-311717"></a>

## UPVGrowerBifurcationSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.cpp, строка 24 · function

```
FPCGDataTypeIdentifier UPVGrowerBifurcationSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 24–27

```
26 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerBifurcation::AsId() }
```

<a id="sym-311718"></a>

## UPVGrowerBifurcationSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.cpp, строка 29 · function

```
FPCGElementPtr UPVGrowerBifurcationSettings::CreateElement() const
```

AST · строки 29–32

```
31 Возвращает MakeShared<FPVGrowerBifurcationElement>()
```

<a id="sym-311719"></a>

## FPVGrowerBifurcationElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.cpp, строка 34 · function

```
bool FPVGrowerBifurcationElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 34–49

```
36 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerBifurcationElement::Execute)
38 Вызывает check(InContext)
40 Объявляет — const UPVGrowerBifurcationSettings* Settings = InContext->GetInputSettings<UPVGrowerBifurcationSettings>();
41 Вызывает check(Settings)
43 Объявляет — UPVGrowerBifurcationData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerBifurcationData>(InContext);
44 Записывает в OutData->ParamsWithTargets значение Settings->ParamsWithTargets
46 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
48 Возвращает true
```

<a id="sym-311720"></a>

## UPVGrowerBifurcationSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.h, строка 16 · function

```
FName UPVGrowerBifurcationSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("GrowerBifurcationSettings"))
```

<a id="sym-311721"></a>

## UPVGrowerBifurcationSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.h, строка 17 · prototype

```
FText UPVGrowerBifurcationSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311715)

<a id="sym-311722"></a>

## UPVGrowerBifurcationSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.h, строка 20 · prototype

```
FString UPVGrowerBifurcationSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311716)

<a id="sym-311723"></a>

## UPVGrowerBifurcationSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVGrowerBifurcationSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311717)

<a id="sym-311724"></a>

## UPVGrowerBifurcationSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.h, строка 24 · prototype

```
FPCGElementPtr UPVGrowerBifurcationSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311718)

<a id="sym-311725"></a>

## FPVGrowerBifurcationElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerBifurcationSettings.h, строка 34 · prototype

```
bool FPVGrowerBifurcationElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311719)

<a id="sym-311726"></a>

## UPVGrowerDirectionalSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.cpp, строка 13 · function

```
FText UPVGrowerDirectionalSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Directional Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Directional Settings")
```

<a id="sym-311727"></a>

## UPVGrowerDirectionalSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.cpp, строка 19 · function

```
FString UPVGrowerDirectionalSettings::GetAdditionalTitleInformation() const
```

Возвращает результат ParamsWithTargets.Targets.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ParamsWithTargets.Targets.ToString()
```

<a id="sym-311728"></a>

## UPVGrowerDirectionalSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.cpp, строка 24 · function

```
FPCGDataTypeIdentifier UPVGrowerDirectionalSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 24–27

```
26 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerDirectional::AsId() }
```

<a id="sym-311729"></a>

## UPVGrowerDirectionalSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.cpp, строка 29 · function

```
FPCGElementPtr UPVGrowerDirectionalSettings::CreateElement() const
```

AST · строки 29–32

```
31 Возвращает MakeShared<FPVGrowerDirectionalElement>()
```

<a id="sym-311730"></a>

## FPVGrowerDirectionalElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.cpp, строка 34 · function

```
bool FPVGrowerDirectionalElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 34–49

```
36 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerAngleElement::Execute)
38 Вызывает check(InContext)
40 Объявляет — const UPVGrowerDirectionalSettings* Settings = InContext->GetInputSettings<UPVGrowerDirectionalSettings>();
41 Вызывает check(Settings)
43 Объявляет — UPVGrowerDirectionalData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerDirectionalData>(InContext);
44 Записывает в OutData->ParamsWithTargets значение Settings->ParamsWithTargets
46 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
48 Возвращает true
```

<a id="sym-311731"></a>

## UPVGrowerDirectionalSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.h, строка 16 · function

```
FName UPVGrowerDirectionalSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("GrowerDirectionalSettings"))
```

<a id="sym-311732"></a>

## UPVGrowerDirectionalSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.h, строка 17 · prototype

```
FText UPVGrowerDirectionalSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311726)

<a id="sym-311733"></a>

## UPVGrowerDirectionalSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.h, строка 20 · prototype

```
FString UPVGrowerDirectionalSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311727)

<a id="sym-311734"></a>

## UPVGrowerDirectionalSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVGrowerDirectionalSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311728)

<a id="sym-311735"></a>

## UPVGrowerDirectionalSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.h, строка 24 · prototype

```
FPCGElementPtr UPVGrowerDirectionalSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311729)

<a id="sym-311736"></a>

## FPVGrowerDirectionalElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerDirectionalSettings.h, строка 35 · prototype

```
bool FPVGrowerDirectionalElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311730)

<a id="sym-311737"></a>

## UPVGrowerFoliageSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.cpp, строка 15 · function

```
FText UPVGrowerFoliageSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Foliage Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("NodeTitle", "Grower Foliage Settings")
```

<a id="sym-311738"></a>

## UPVGrowerFoliageSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.cpp, строка 20 · function

```
FText UPVGrowerFoliageSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "\n\nPress Ctrl + L to lock/unlock node output" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–25

```
22 Возвращает LOCTEXT("NodeTooltip", "\n\nPress Ctrl + L to lock/unlock node output" )
```

<a id="sym-311739"></a>

## UPVGrowerFoliageSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.cpp, строка 28 · function

```
TArray<FPCGPinProperties> UPVGrowerFoliageSettings::InputPinProperties() const
```

AST · строки 28–31

```
30 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311740"></a>

## UPVGrowerFoliageSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.cpp, строка 33 · function

```
FPCGDataTypeIdentifier UPVGrowerFoliageSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 33–36

```
35 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerFoliage::AsId() }
```

<a id="sym-311741"></a>

## UPVGrowerFoliageSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.cpp, строка 38 · function

```
FPCGElementPtr UPVGrowerFoliageSettings::CreateElement() const
```

AST · строки 38–41

```
40 Возвращает MakeShared<FPVGrowerFoliageElement>()
```

<a id="sym-311742"></a>

## FPVGrowerFoliageElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.cpp, строка 44 · function

```
bool FPVGrowerFoliageElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 44–59

```
46 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerFoliageElement::Execute)
48 Вызывает check(InContext)
50 Объявляет — const UPVGrowerFoliageSettings* Settings = InContext->GetInputSettings<UPVGrowerFoliageSettings>();
51 Вызывает check(Settings)
53 Объявляет — UPVGrowerFoliageData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerFoliageData>(InContext);
54 Записывает в OutData->Params значение Settings->Params
56 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
58 Возвращает true
```

<a id="sym-311743"></a>

## UPVGrowerFoliageSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 18 · function

```
FName UPVGrowerFoliageSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("GrowerFoliageSettings"))
```

<a id="sym-311744"></a>

## UPVGrowerFoliageSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 19 · prototype

```
FText UPVGrowerFoliageSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311737)

<a id="sym-311745"></a>

## UPVGrowerFoliageSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 20 · prototype

```
FText UPVGrowerFoliageSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311738)

<a id="sym-311746"></a>

## UPVGrowerFoliageSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 22 · function

```
TArray<EPVRenderType> UPVGrowerFoliageSettings::GetDefaultRenderType() const
```

AST · строки 22–22

```
22 Возвращает TArray{ EPVRenderType::None }
```

<a id="sym-311747"></a>

## UPVGrowerFoliageSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPVGrowerFoliageSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311739)

<a id="sym-311748"></a>

## UPVGrowerFoliageSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPVGrowerFoliageSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311740)

<a id="sym-311749"></a>

## UPVGrowerFoliageSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 28 · prototype

```
FPCGElementPtr UPVGrowerFoliageSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311741)

<a id="sym-311750"></a>

## FPVGrowerFoliageElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerFoliageSettings.h, строка 39 · prototype

```
bool FPVGrowerFoliageElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311742)

<a id="sym-311751"></a>

## UPVGrowerGravitySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.cpp, строка 13 · function

```
FText UPVGrowerGravitySettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Gravity Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Gravity Settings")
```

<a id="sym-311752"></a>

## UPVGrowerGravitySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.cpp, строка 19 · function

```
FPCGDataTypeIdentifier UPVGrowerGravitySettings::GetOutputPinTypeIdentifier() const
```

AST · строки 19–22

```
21 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerGravity::AsId() }
```

<a id="sym-311753"></a>

## UPVGrowerGravitySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.cpp, строка 24 · function

```
FPCGElementPtr UPVGrowerGravitySettings::CreateElement() const
```

AST · строки 24–27

```
26 Возвращает MakeShared<FPVGrowerGravityElement>()
```

<a id="sym-311754"></a>

## FPVGrowerGravityElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.cpp, строка 29 · function

```
bool FPVGrowerGravityElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 29–44

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerGravityElement::Execute)
33 Вызывает check(InContext)
35 Объявляет — const UPVGrowerGravitySettings* Settings = InContext->GetInputSettings<UPVGrowerGravitySettings>();
36 Вызывает check(Settings)
38 Объявляет — UPVGrowerGravityData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerGravityData>(InContext);
39 Записывает в OutData->Params значение Settings->Params
41 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
43 Возвращает true
```

<a id="sym-311755"></a>

## UPVGrowerGravitySettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.h, строка 17 · function

```
FName UPVGrowerGravitySettings::GetDefaultNodeName() const
```

AST · строки 17–17

```
17 Возвращает FName(TEXT("GrowerGravitySettings"))
```

<a id="sym-311756"></a>

## UPVGrowerGravitySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.h, строка 18 · prototype

```
FText UPVGrowerGravitySettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311751)

<a id="sym-311757"></a>

## UPVGrowerGravitySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.h, строка 22 · prototype

```
FPCGDataTypeIdentifier UPVGrowerGravitySettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311752)

<a id="sym-311758"></a>

## UPVGrowerGravitySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.h, строка 23 · prototype

```
FPCGElementPtr UPVGrowerGravitySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311753)

<a id="sym-311759"></a>

## FPVGrowerGravityElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerGravitySettings.h, строка 33 · prototype

```
bool FPVGrowerGravityElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311754)

<a id="sym-311760"></a>

## UPVGrowerLightSenescenceSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.cpp, строка 13 · function

```
FText UPVGrowerLightSenescenceSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Light Senescence Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Light Senescence Settings")
```

<a id="sym-311761"></a>

## UPVGrowerLightSenescenceSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.cpp, строка 19 · function

```
FPCGDataTypeIdentifier UPVGrowerLightSenescenceSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 19–22

```
21 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerLightSenescence::AsId() }
```

<a id="sym-311762"></a>

## UPVGrowerLightSenescenceSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.cpp, строка 24 · function

```
FPCGElementPtr UPVGrowerLightSenescenceSettings::CreateElement() const
```

AST · строки 24–27

```
26 Возвращает MakeShared<FPVLightSenescenceElement>()
```

<a id="sym-311763"></a>

## FPVLightSenescenceElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.cpp, строка 29 · function

```
bool FPVLightSenescenceElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 29–44

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVLightSenescenceElement::Execute)
33 Вызывает check(InContext)
35 Объявляет — const UPVGrowerLightSenescenceSettings* Settings = InContext->GetInputSettings<UPVGrowerLightSenescenceSettings>();
36 Вызывает check(Settings)
38 Объявляет — UPVGrowerLightSenescenceData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerLightSenescenceData>(InContext);
39 Записывает в OutData->Params значение Settings->Params
41 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
43 Возвращает true
```

<a id="sym-311764"></a>

## UPVGrowerLightSenescenceSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.h, строка 18 · function

```
FName UPVGrowerLightSenescenceSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("GrowerLightSenescence"))
```

<a id="sym-311765"></a>

## UPVGrowerLightSenescenceSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.h, строка 19 · prototype

```
FText UPVGrowerLightSenescenceSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311760)

<a id="sym-311766"></a>

## UPVGrowerLightSenescenceSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVGrowerLightSenescenceSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311761)

<a id="sym-311767"></a>

## UPVGrowerLightSenescenceSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.h, строка 24 · prototype

```
FPCGElementPtr UPVGrowerLightSenescenceSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311762)

<a id="sym-311768"></a>

## FPVLightSenescenceElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerLightSenescenceSettings.h, строка 34 · prototype

```
bool FPVLightSenescenceElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311763)

<a id="sym-311769"></a>

## UPVGrowerPhototropismSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.cpp, строка 13 · function

```
FText UPVGrowerPhototropismSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Phototropism Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Phototropism Settings")
```

<a id="sym-311770"></a>

## UPVGrowerPhototropismSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.cpp, строка 19 · function

```
FString UPVGrowerPhototropismSettings::GetAdditionalTitleInformation() const
```

Возвращает результат ParamsWithTargets.Targets.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ParamsWithTargets.Targets.ToString()
```

<a id="sym-311771"></a>

## UPVGrowerPhototropismSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.cpp, строка 24 · function

```
FPCGDataTypeIdentifier UPVGrowerPhototropismSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 24–27

```
26 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerPhototropism::AsId() }
```

<a id="sym-311772"></a>

## UPVGrowerPhototropismSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.cpp, строка 29 · function

```
FPCGElementPtr UPVGrowerPhototropismSettings::CreateElement() const
```

AST · строки 29–32

```
31 Возвращает MakeShared<FPVGrowerPhototropismElement>()
```

<a id="sym-311773"></a>

## FPVGrowerPhototropismElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.cpp, строка 34 · function

```
bool FPVGrowerPhototropismElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 34–49

```
36 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerPhototropismElement::Execute)
38 Вызывает check(InContext)
40 Объявляет — const UPVGrowerPhototropismSettings* Settings = InContext->GetInputSettings<UPVGrowerPhototropismSettings>();
41 Вызывает check(Settings)
43 Объявляет — UPVGrowerPhototropismData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerPhototropismData>(InContext);
44 Записывает в OutData->ParamsWithTargets значение Settings->ParamsWithTargets
46 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
48 Возвращает true
```

<a id="sym-311774"></a>

## UPVGrowerPhototropismSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.h, строка 16 · function

```
FName UPVGrowerPhototropismSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("GrowerPhototropismSettings"))
```

<a id="sym-311775"></a>

## UPVGrowerPhototropismSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.h, строка 17 · prototype

```
FText UPVGrowerPhototropismSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311769)

<a id="sym-311776"></a>

## UPVGrowerPhototropismSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.h, строка 20 · prototype

```
FString UPVGrowerPhototropismSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311770)

<a id="sym-311777"></a>

## UPVGrowerPhototropismSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVGrowerPhototropismSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311771)

<a id="sym-311778"></a>

## UPVGrowerPhototropismSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.h, строка 24 · prototype

```
FPCGElementPtr UPVGrowerPhototropismSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311772)

<a id="sym-311779"></a>

## FPVGrowerPhototropismElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhototropismSettings.h, строка 35 · prototype

```
bool FPVGrowerPhototropismElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311773)

<a id="sym-311780"></a>

## UPVGrowerPhyllotaxySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.cpp, строка 13 · function

```
FText UPVGrowerPhyllotaxySettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Phyllotaxy Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("NodeTitle", "Grower Phyllotaxy Settings")
```

<a id="sym-311781"></a>

## UPVGrowerPhyllotaxySettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.cpp, строка 19 · function

```
FString UPVGrowerPhyllotaxySettings::GetAdditionalTitleInformation() const
```

Возвращает результат ParamsWithTargets.Targets.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ParamsWithTargets.Targets.ToString()
```

<a id="sym-311782"></a>

## UPVGrowerPhyllotaxySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.cpp, строка 24 · function

```
FPCGDataTypeIdentifier UPVGrowerPhyllotaxySettings::GetOutputPinTypeIdentifier() const
```

AST · строки 24–27

```
26 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerPhyllotaxy::AsId() }
```

<a id="sym-311783"></a>

## UPVGrowerPhyllotaxySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.cpp, строка 29 · function

```
FPCGElementPtr UPVGrowerPhyllotaxySettings::CreateElement() const
```

AST · строки 29–32

```
31 Возвращает MakeShared<FPVGrowerPhyllotaxyElement>()
```

<a id="sym-311784"></a>

## FPVGrowerPhyllotaxyElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.cpp, строка 34 · function

```
bool FPVGrowerPhyllotaxyElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 34–49

```
36 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVPhylotaxyElement::Execute)
38 Вызывает check(InContext)
40 Объявляет — const UPVGrowerPhyllotaxySettings* Settings = InContext->GetInputSettings<UPVGrowerPhyllotaxySettings>();
41 Вызывает check(Settings)
43 Объявляет — UPVGrowerPhyllotaxyData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerPhyllotaxyData>(InContext);
44 Записывает в OutData->ParamsWithTargets значение Settings->ParamsWithTargets
46 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
48 Возвращает true
```

<a id="sym-311785"></a>

## UPVGrowerPhyllotaxySettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.h, строка 16 · function

```
FName UPVGrowerPhyllotaxySettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("GrowerPhyllotaxySettings"))
```

<a id="sym-311786"></a>

## UPVGrowerPhyllotaxySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.h, строка 17 · prototype

```
FText UPVGrowerPhyllotaxySettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311780)

<a id="sym-311787"></a>

## UPVGrowerPhyllotaxySettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.h, строка 20 · prototype

```
FString UPVGrowerPhyllotaxySettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311781)

<a id="sym-311788"></a>

## UPVGrowerPhyllotaxySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVGrowerPhyllotaxySettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311782)

<a id="sym-311789"></a>

## UPVGrowerPhyllotaxySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.h, строка 24 · prototype

```
FPCGElementPtr UPVGrowerPhyllotaxySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311783)

<a id="sym-311790"></a>

## FPVGrowerPhyllotaxyElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerPhyllotaxySettings.h, строка 34 · prototype

```
bool FPVGrowerPhyllotaxyElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311784)

<a id="sym-311791"></a>

## UPVGrowerTrunkGrowthSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.cpp, строка 12 · function

```
FText UPVGrowerTrunkGrowthSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower Growth Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("NodeTitle", "Grower Growth Settings")
```

<a id="sym-311792"></a>

## UPVGrowerTrunkGrowthSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.cpp, строка 18 · function

```
FPCGDataTypeIdentifier UPVGrowerTrunkGrowthSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 18–21

```
20 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerTrunkGrowth::AsId() }
```

<a id="sym-311793"></a>

## UPVGrowerTrunkGrowthSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.cpp, строка 23 · function

```
FPCGElementPtr UPVGrowerTrunkGrowthSettings::CreateElement() const
```

AST · строки 23–26

```
25 Возвращает MakeShared<FPVGrowerTrunkGrowthElement>()
```

<a id="sym-311794"></a>

## FPVGrowerTrunkGrowthElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.cpp, строка 30 · function

```
bool FPVGrowerTrunkGrowthElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 30–45

```
32 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerTrunkGrowthElement::Execute)
34 Вызывает check(InContext)
36 Объявляет — const UPVGrowerTrunkGrowthSettings* Settings = InContext->GetInputSettings<UPVGrowerTrunkGrowthSettings>();
37 Вызывает check(Settings)
39 Объявляет — UPVGrowerTrunkGrowthData* OutData = FPCGContext::NewObject_AnyThread<UPVGrowerTrunkGrowthData>(InContext);
40 Записывает в OutData->Params значение Settings->Params
42 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
44 Возвращает true
```

<a id="sym-311795"></a>

## UPVGrowerTrunkGrowthSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.h, строка 16 · function

```
FName UPVGrowerTrunkGrowthSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("GrowerGrowthSettings"))
```

<a id="sym-311796"></a>

## UPVGrowerTrunkGrowthSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.h, строка 17 · prototype

```
FText UPVGrowerTrunkGrowthSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311791)

<a id="sym-311797"></a>

## UPVGrowerTrunkGrowthSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.h, строка 21 · prototype

```
FPCGDataTypeIdentifier UPVGrowerTrunkGrowthSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311792)

<a id="sym-311798"></a>

## UPVGrowerTrunkGrowthSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.h, строка 22 · prototype

```
FPCGElementPtr UPVGrowerTrunkGrowthSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311793)

<a id="sym-311799"></a>

## FPVGrowerTrunkGrowthElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/GrowerSettings/PVGrowerTrunkGrowthSettings.h, строка 33 · prototype

```
bool FPVGrowerTrunkGrowthElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311794)

<a id="sym-311800"></a>

## UPVMeshBuilderBaseSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.cpp, строка 9 · function

```
FLinearColor UPVMeshBuilderBaseSettings::GetNodeTitleColor() const
```

AST · строки 9–12

```
11 Возвращает PV::NodeColors::Mesh
```

<a id="sym-311801"></a>

## UPVMeshBuilderBaseSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.cpp, строка 14 · function

```
FText UPVMeshBuilderBaseSettings::GetCategoryOverride() const
```

AST · строки 14–17

```
16 Возвращает PV::Categories::MeshBuilderSettings
```

<a id="sym-311802"></a>

## UPVMeshBuilderBaseSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.cpp, строка 21 · function

```
FText UPVMeshBuilderBaseSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "\n\nPress Ctrl + L to lock/unlock node output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("NodeTooltip", "\n\nPress Ctrl + L to lock/unlock node output")
```

<a id="sym-311803"></a>

## UPVMeshBuilderBaseSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.cpp, строка 28 · function

```
TArray<FPCGPinProperties> UPVMeshBuilderBaseSettings::InputPinProperties() const
```

AST · строки 28–31

```
30 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311804"></a>

## UPVMeshBuilderBaseSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.h, строка 15 · function

```
FName UPVMeshBuilderBaseSettings::GetDefaultNodeName() const
```

AST · строки 15–15

```
15 Возвращает FName(TEXT("UPVMeshBuilderBaseSettings"))
```

<a id="sym-311805"></a>

## UPVMeshBuilderBaseSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.h, строка 16 · prototype

```
FText UPVMeshBuilderBaseSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311802)

<a id="sym-311806"></a>

## UPVMeshBuilderBaseSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.h, строка 17 · prototype

```
FLinearColor UPVMeshBuilderBaseSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311800)

<a id="sym-311807"></a>

## UPVMeshBuilderBaseSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.h, строка 18 · function

```
TArray<EPVRenderType> UPVMeshBuilderBaseSettings::GetDefaultRenderType() const
```

AST · строки 18–18

```
18 Возвращает TArray{ EPVRenderType::None }
```

<a id="sym-311808"></a>

## UPVMeshBuilderBaseSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.h, строка 19 · prototype

```
FText UPVMeshBuilderBaseSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311801)

<a id="sym-311809"></a>

## UPVMeshBuilderBaseSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBaseSettings.h, строка 23 · prototype

```
TArray<FPCGPinProperties> UPVMeshBuilderBaseSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311803)

<a id="sym-311810"></a>

## UPVMeshBuilderBranchRadiusSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.cpp, строка 9 · function

```
FText UPVMeshBuilderBranchRadiusSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh Builder Branch Radius Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("NodeTitle", "Mesh Builder Branch Radius Settings")
```

<a id="sym-311811"></a>

## UPVMeshBuilderBranchRadiusSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.cpp, строка 15 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderBranchRadiusSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 15–18

```
17 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderBranchRadius::AsId() }
```

<a id="sym-311812"></a>

## UPVMeshBuilderBranchRadiusSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.cpp, строка 20 · function

```
FPCGElementPtr UPVMeshBuilderBranchRadiusSettings::CreateElement() const
```

AST · строки 20–23

```
22 Возвращает MakeShared<FPVMeshBuilderBranchRadiusSettingsElement>()
```

<a id="sym-311813"></a>

## FPVMeshBuilderBranchRadiusSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.cpp, строка 25 · function

```
bool FPVMeshBuilderBranchRadiusSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 25–40

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMeshBuilderBranchRadiusSettingsElement::Execute)
29 Вызывает check(InContext)
31 Объявляет — const UPVMeshBuilderBranchRadiusSettings* Settings = InContext->GetInputSettings<UPVMeshBuilderBranchRadiusSettings>();
32 Вызывает check(Settings)
34 Объявляет — UPVMeshBuilderBranchRadiusData* OutData = FPCGContext::NewObject_AnyThread<UPVMeshBuilderBranchRadiusData>(InContext);
35 Записывает в OutData->Params значение Settings->Params
37 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311814"></a>

## UPVMeshBuilderBranchRadiusSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.h, строка 16 · function

```
FName UPVMeshBuilderBranchRadiusSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("MeshBuilderBranchRadiusSettings"))
```

<a id="sym-311815"></a>

## UPVMeshBuilderBranchRadiusSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.h, строка 17 · prototype

```
FText UPVMeshBuilderBranchRadiusSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311810)

<a id="sym-311816"></a>

## UPVMeshBuilderBranchRadiusSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.h, строка 21 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderBranchRadiusSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311811)

<a id="sym-311817"></a>

## UPVMeshBuilderBranchRadiusSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.h, строка 22 · prototype

```
FPCGElementPtr UPVMeshBuilderBranchRadiusSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311812)

<a id="sym-311818"></a>

## FPVMeshBuilderBranchRadiusSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderBranchRadiusSettings.h, строка 32 · prototype

```
bool FPVMeshBuilderBranchRadiusSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311813)

<a id="sym-311819"></a>

## UPVMeshBuilderDisplacementSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.cpp, строка 11 · function

```
FText UPVMeshBuilderDisplacementSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh Builder Displacement Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("NodeTitle", "Mesh Builder Displacement Settings")
```

<a id="sym-311820"></a>

## UPVMeshBuilderDisplacementSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.cpp, строка 16 · function

```
void UPVMeshBuilderDisplacementSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 16–35

```
18 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
20 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderDisplacementParams, Texture))
23   Вызывает DisplacementWarnings.Empty()
24   Если (Params.Texture)
26     Вызывает FPVMeshBuilder::ExtractDisplacementData(Params.Texture, CachedValues, DisplacementWarnings)
28   Иначе
30     Вызывает CachedValues.Empty()
33   Вызывает Modify()
```

<a id="sym-311821"></a>

## UPVMeshBuilderDisplacementSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.cpp, строка 37 · function

```
void UPVMeshBuilderDisplacementSettings::PostLoad()
```

AST · строки 37–50

```
39 Вызывает Super::PostLoad()
41 Вызывает DisplacementWarnings.Empty()
42 Если (Params.Texture)
44   Вызывает FPVMeshBuilder::ExtractDisplacementData(Params.Texture, CachedValues, DisplacementWarnings)
46 Иначе
48   Вызывает CachedValues.Empty()
```

<a id="sym-311822"></a>

## UPVMeshBuilderDisplacementSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.cpp, строка 53 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderDisplacementSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 53–56

```
55 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderDisplacement::AsId() }
```

<a id="sym-311823"></a>

## UPVMeshBuilderDisplacementSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.cpp, строка 58 · function

```
FPCGElementPtr UPVMeshBuilderDisplacementSettings::CreateElement() const
```

AST · строки 58–61

```
60 Возвращает MakeShared<FPVMeshBuilderDisplacementSettingsElement>()
```

<a id="sym-311824"></a>

## FPVMeshBuilderDisplacementSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.cpp, строка 63 · function

```
bool FPVMeshBuilderDisplacementSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 63–84

```
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMeshBuilderDisplacementSettingsElement::Execute)
67 Вызывает check(InContext)
69 Объявляет — const UPVMeshBuilderDisplacementSettings* Settings = InContext->GetInputSettings<UPVMeshBuilderDisplacementSettings>();
70 Вызывает check(Settings)
72 Объявляет — UPVMeshBuilderDisplacementData* OutData = FPCGContext::NewObject_AnyThread<UPVMeshBuilderDisplacementData>(InContext);
73 Записывает в OutData->Params значение Settings->Params
74 Записывает в OutData->Values значение Settings->CachedValues
76 Если (!Settings->DisplacementWarnings.IsEmpty())
78   Вызывает PCGLog::LogWarningOnGraph(FText::FromString(Settings->DisplacementWarnings), InContext)
81 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
83 Возвращает true
```

<a id="sym-311825"></a>

## UPVMeshBuilderDisplacementSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.h, строка 16 · function

```
FName UPVMeshBuilderDisplacementSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("MeshBuilderDisplacementSettings"))
```

<a id="sym-311826"></a>

## UPVMeshBuilderDisplacementSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.h, строка 17 · prototype

```
FText UPVMeshBuilderDisplacementSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311819)

<a id="sym-311827"></a>

## UPVMeshBuilderDisplacementSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.h, строка 18 · prototype

```
void UPVMeshBuilderDisplacementSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0312.md#sym-311820)

<a id="sym-311828"></a>

## UPVMeshBuilderDisplacementSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.h, строка 19 · prototype

```
void UPVMeshBuilderDisplacementSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0312.md#sym-311821)

<a id="sym-311829"></a>

## UPVMeshBuilderDisplacementSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.h, строка 23 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderDisplacementSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311822)

<a id="sym-311830"></a>

## UPVMeshBuilderDisplacementSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.h, строка 24 · prototype

```
FPCGElementPtr UPVMeshBuilderDisplacementSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311823)

<a id="sym-311831"></a>

## FPVMeshBuilderDisplacementSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderDisplacementSettings.h, строка 41 · prototype

```
bool FPVMeshBuilderDisplacementSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311824)

<a id="sym-311832"></a>

## UPVMeshBuilderMaterialDetailSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.cpp, строка 9 · function

```
FText UPVMeshBuilderMaterialDetailSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh Builder Material Detail Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("NodeTitle", "Mesh Builder Material Detail Settings")
```

<a id="sym-311833"></a>

## UPVMeshBuilderMaterialDetailSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.cpp, строка 15 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderMaterialDetailSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 15–18

```
17 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderMaterialDetail::AsId() }
```

<a id="sym-311834"></a>

## UPVMeshBuilderMaterialDetailSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.cpp, строка 20 · function

```
FPCGElementPtr UPVMeshBuilderMaterialDetailSettings::CreateElement() const
```

AST · строки 20–23

```
22 Возвращает MakeShared<FPVMeshBuilderMaterialDetailSettingsElement>()
```

<a id="sym-311835"></a>

## FPVMeshBuilderMaterialDetailSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.cpp, строка 25 · function

```
bool FPVMeshBuilderMaterialDetailSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 25–40

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMeshBuilderMaterialDetailSettingsElement::Execute)
29 Вызывает check(InContext)
31 Объявляет — const UPVMeshBuilderMaterialDetailSettings* Settings = InContext->GetInputSettings<UPVMeshBuilderMaterialDetailSettings>();
32 Вызывает check(Settings)
34 Объявляет — UPVMeshBuilderMaterialDetailData* OutData = FPCGContext::NewObject_AnyThread<UPVMeshBuilderMaterialDetailData>(InContext);
35 Записывает в OutData->Params значение Settings->Params
37 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311836"></a>

## UPVMeshBuilderMaterialDetailSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.h, строка 16 · function

```
FName UPVMeshBuilderMaterialDetailSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("MeshBuilderMaterialDetailSettings"))
```

<a id="sym-311837"></a>

## UPVMeshBuilderMaterialDetailSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.h, строка 17 · prototype

```
FText UPVMeshBuilderMaterialDetailSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311832)

<a id="sym-311838"></a>

## UPVMeshBuilderMaterialDetailSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.h, строка 21 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderMaterialDetailSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311833)

<a id="sym-311839"></a>

## UPVMeshBuilderMaterialDetailSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.h, строка 22 · prototype

```
FPCGElementPtr UPVMeshBuilderMaterialDetailSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311834)

<a id="sym-311840"></a>

## FPVMeshBuilderMaterialDetailSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMaterialDetailSettings.h, строка 32 · prototype

```
bool FPVMeshBuilderMaterialDetailSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311835)

<a id="sym-311841"></a>

## UPVMeshBuilderMeshDetailSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.cpp, строка 9 · function

```
FText UPVMeshBuilderMeshDetailSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh Builder Mesh Detail Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("NodeTitle", "Mesh Builder Mesh Detail Settings")
```

<a id="sym-311842"></a>

## UPVMeshBuilderMeshDetailSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.cpp, строка 15 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderMeshDetailSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 15–18

```
17 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderMeshDetail::AsId() }
```

<a id="sym-311843"></a>

## UPVMeshBuilderMeshDetailSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.cpp, строка 20 · function

```
FPCGElementPtr UPVMeshBuilderMeshDetailSettings::CreateElement() const
```

AST · строки 20–23

```
22 Возвращает MakeShared<FPVMeshBuilderMeshDetailSettingsElement>()
```

<a id="sym-311844"></a>

## FPVMeshBuilderMeshDetailSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.cpp, строка 25 · function

```
bool FPVMeshBuilderMeshDetailSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 25–40

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMeshBuilderMeshDetailSettingsElement::Execute)
29 Вызывает check(InContext)
31 Объявляет — const UPVMeshBuilderMeshDetailSettings* Settings = InContext->GetInputSettings<UPVMeshBuilderMeshDetailSettings>();
32 Вызывает check(Settings)
34 Объявляет — UPVMeshBuilderMeshDetailData* OutData = FPCGContext::NewObject_AnyThread<UPVMeshBuilderMeshDetailData>(InContext);
35 Записывает в OutData->Params значение Settings->Params
37 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311845"></a>

## UPVMeshBuilderMeshDetailSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.h, строка 16 · function

```
FName UPVMeshBuilderMeshDetailSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("MeshBuilderMeshDetailSettings"))
```

<a id="sym-311846"></a>

## UPVMeshBuilderMeshDetailSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.h, строка 17 · prototype

```
FText UPVMeshBuilderMeshDetailSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311841)

<a id="sym-311847"></a>

## UPVMeshBuilderMeshDetailSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.h, строка 21 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderMeshDetailSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311842)

<a id="sym-311848"></a>

## UPVMeshBuilderMeshDetailSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.h, строка 22 · prototype

```
FPCGElementPtr UPVMeshBuilderMeshDetailSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311843)

<a id="sym-311849"></a>

## FPVMeshBuilderMeshDetailSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderMeshDetailSettings.h, строка 32 · prototype

```
bool FPVMeshBuilderMeshDetailSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311844)

<a id="sym-311850"></a>

## UPVMeshBuilderProfileDetailSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.cpp, строка 9 · function

```
FText UPVMeshBuilderProfileDetailSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh Builder Profile Detail Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("NodeTitle", "Mesh Builder Profile Detail Settings")
```

<a id="sym-311851"></a>

## UPVMeshBuilderProfileDetailSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.cpp, строка 15 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderProfileDetailSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 15–18

```
17 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderProfileDetail::AsId() }
```

<a id="sym-311852"></a>

## UPVMeshBuilderProfileDetailSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.cpp, строка 20 · function

```
FPCGElementPtr UPVMeshBuilderProfileDetailSettings::CreateElement() const
```

AST · строки 20–23

```
22 Возвращает MakeShared<FPVMeshBuilderProfileDetailSettingsElement>()
```

<a id="sym-311853"></a>

## FPVMeshBuilderProfileDetailSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.cpp, строка 25 · function

```
bool FPVMeshBuilderProfileDetailSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 25–40

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMeshBuilderProfileDetailSettingsElement::Execute)
29 Вызывает check(InContext)
31 Объявляет — const UPVMeshBuilderProfileDetailSettings* Settings = InContext->GetInputSettings<UPVMeshBuilderProfileDetailSettings>();
32 Вызывает check(Settings)
34 Объявляет — UPVMeshBuilderProfileDetailData* OutData = FPCGContext::NewObject_AnyThread<UPVMeshBuilderProfileDetailData>(InContext);
35 Записывает в OutData->Params значение Settings->Params
37 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311854"></a>

## UPVMeshBuilderProfileDetailSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.h, строка 16 · function

```
FName UPVMeshBuilderProfileDetailSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("MeshBuilderProfileDetailSettings"))
```

<a id="sym-311855"></a>

## UPVMeshBuilderProfileDetailSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.h, строка 17 · prototype

```
FText UPVMeshBuilderProfileDetailSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311850)

<a id="sym-311856"></a>

## UPVMeshBuilderProfileDetailSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.h, строка 21 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderProfileDetailSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311851)

<a id="sym-311857"></a>

## UPVMeshBuilderProfileDetailSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.h, строка 22 · prototype

```
FPCGElementPtr UPVMeshBuilderProfileDetailSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311852)

<a id="sym-311858"></a>

## FPVMeshBuilderProfileDetailSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderProfileDetailSettings.h, строка 32 · prototype

```
bool FPVMeshBuilderProfileDetailSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311853)

<a id="sym-311859"></a>

## UPVMeshBuilderSkeletonShapingSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.cpp, строка 9 · function

```
FText UPVMeshBuilderSkeletonShapingSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh Builder Skeleton Shaping Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("NodeTitle", "Mesh Builder Skeleton Shaping Settings")
```

<a id="sym-311860"></a>

## UPVMeshBuilderSkeletonShapingSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.cpp, строка 15 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderSkeletonShapingSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 15–18

```
17 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderSkeletonShaping::AsId() }
```

<a id="sym-311861"></a>

## UPVMeshBuilderSkeletonShapingSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.cpp, строка 20 · function

```
FPCGElementPtr UPVMeshBuilderSkeletonShapingSettings::CreateElement() const
```

AST · строки 20–23

```
22 Возвращает MakeShared<FPVMeshBuilderSkeletonShapingSettingsElement>()
```

<a id="sym-311862"></a>

## FPVMeshBuilderSkeletonShapingSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.cpp, строка 25 · function

```
bool FPVMeshBuilderSkeletonShapingSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 25–40

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMeshBuilderSkeletonShapingSettingsElement::Execute)
29 Вызывает check(InContext)
31 Объявляет — const UPVMeshBuilderSkeletonShapingSettings* Settings = InContext->GetInputSettings<UPVMeshBuilderSkeletonShapingSettings>();
32 Вызывает check(Settings)
34 Объявляет — UPVMeshBuilderSkeletonShapingData* OutData = FPCGContext::NewObject_AnyThread<UPVMeshBuilderSkeletonShapingData>(InContext);
35 Записывает в OutData->Params значение Settings->Params
37 Вызывает InContext->OutputData.TaggedData.Emplace(OutData)
39 Возвращает true
```

<a id="sym-311863"></a>

## UPVMeshBuilderSkeletonShapingSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.h, строка 16 · function

```
FName UPVMeshBuilderSkeletonShapingSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("MeshBuilderSkeletonShapingSettings"))
```

<a id="sym-311864"></a>

## UPVMeshBuilderSkeletonShapingSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.h, строка 17 · prototype

```
FText UPVMeshBuilderSkeletonShapingSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311859)

<a id="sym-311865"></a>

## UPVMeshBuilderSkeletonShapingSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.h, строка 21 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderSkeletonShapingSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311860)

<a id="sym-311866"></a>

## UPVMeshBuilderSkeletonShapingSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.h, строка 22 · prototype

```
FPCGElementPtr UPVMeshBuilderSkeletonShapingSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311861)

<a id="sym-311867"></a>

## FPVMeshBuilderSkeletonShapingSettingsElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/MesherSettings/PVMeshBuilderSkeletonShapingSettings.h, строка 32 · prototype

```
bool FPVMeshBuilderSkeletonShapingSettingsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311862)

<a id="sym-311868"></a>

## UPVBaseSettings::UPVBaseSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 10 · function

```
UPVBaseSettings::UPVBaseSettings()
```

AST · строки 10–19

```
12 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
14   Если (const UClass* Class = GetClass())
16     Вызывает PV::Analytics::SendNodeAddedEvent(Class->GetName())
```

<a id="sym-311869"></a>

## UPVBaseSettings::SetCurrentRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 22 · function

```
void UPVBaseSettings::SetCurrentRenderType(TArray<EPVRenderType> InRenderTypes)
```

AST · строки 22–25

```
24 Записывает в Visualization.CurrentRenderType значение MoveTemp(InRenderTypes)
```

<a id="sym-311870"></a>

## UPVBaseSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 28 · function

```
TArray<FPCGPinProperties> UPVBaseSettings::InputPinProperties() const
```

AST · строки 28–38

```
30 Объявляет — TArray<FPCGPinProperties> Properties;
32 Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, GetInputPinTypeIdentifier());
33 Вызывает Pin.SetRequiredPin()
34 Вызывает Pin.SetAllowMultipleConnections(false)
35 Записывает в Pin.bAllowMultipleData значение false
37 Возвращает Properties
```

<a id="sym-311871"></a>

## UPVBaseSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 40 · function

```
TArray<FPCGPinProperties> UPVBaseSettings::OutputPinProperties() const
```

AST · строки 40–49

```
42 Объявляет — TArray<FPCGPinProperties> Properties;
44 Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(PCGPinConstants::DefaultOutputLabel, GetOutputPinTypeIdentifier());
45 Вызывает Pin.SetAllowMultipleConnections(true)
46 Записывает в Pin.bAllowMultipleData значение false
48 Возвращает Properties
```

<a id="sym-311872"></a>

## UPVBaseSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 51 · function

```
FPCGDataTypeIdentifier UPVBaseSettings::GetInputPinTypeIdentifier() const
```

AST · строки 51–54

```
53 Возвращает FPCGDataTypeIdentifier{ EPCGDataType::Any }
```

<a id="sym-311873"></a>

## UPVBaseSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 56 · function

```
FPCGDataTypeIdentifier UPVBaseSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 56–59

```
58 Возвращает FPCGDataTypeIdentifier{ EPCGDataType::Any }
```

<a id="sym-311874"></a>

## UPVBaseSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 62 · function

```
void UPVBaseSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 62–73

```
64 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
66 Если (PropertyChangedEvent.Property && PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
68   Если (const UClass* Class = GetClass())
70     Вызывает PV::Analytics::SendNodeTweakedEvent(Class->GetName(), PropertyChangedEvent.Property)
```

<a id="sym-311875"></a>

## UPVBaseSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 77 · function

```
FPCGElementPtr UPVBaseSettings::CreateElement() const
```

AST · строки 77–80

```
79 Возвращает MakeShared<FPVBaseElement>()
```

<a id="sym-311876"></a>

## FPVBaseElement::PostExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 82 · function

```
void FPVBaseElement::PostExecuteInternal(FPCGContext * InContext) const
```

AST · строки 82–103

```
84 Вызывает IPCGElement::PostExecuteInternal(InContext)
86 Ветка препроцессора — #if WITH_EDITORONLY_DATA
87   Объявляет — const UPVBaseSettings* Settings = InContext->GetInputSettings<UPVBaseSettings>();
88   Вызывает check(Settings)
90   Перебор — for (FPCGTaggedData& OutputData : InContext->OutputData.TaggedData)
92     Если (OutputData.Data && OutputData.Data.IsA<UPVData>())
94       Если (const UPVData* ProceduralVegetationData = Cast<UPVData>(OutputData.Data))
96         Объявляет — FPVDebugSettings DebugSettings = ProceduralVegetationData->GetDebugSettings();
97         Записывает в DebugSettings.VisualizationSettings значение Settings->GetDebugVisualizationSettings().VisualizationSettings
98         Вызывает ProceduralVegetationData->SetDebugSettings(MoveTemp(DebugSettings))
```

<a id="sym-311877"></a>

## FPVBaseElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBaseSettings.cpp, строка 105 · function

```
bool FPVBaseElement::ExecuteInternal(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-311878"></a>

## UPVBoneReductionSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 15 · function

```
FLinearColor UPVBoneReductionSettings::GetNodeTitleColor() const
```

AST · строки 15–18

```
17 Возвращает PV::NodeColors::BoneReduction
```

<a id="sym-311879"></a>

## UPVBoneReductionSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 20 · function

```
FText UPVBoneReductionSettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::Mesh
```

<a id="sym-311880"></a>

## UPVBoneReductionSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 26 · function

```
FText UPVBoneReductionSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Bone Reduction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeTitle", "Bone Reduction")
```

<a id="sym-311881"></a>

## UPVBoneReductionSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 31 · function

```
FText UPVBoneReductionSettings::GetNodeTooltipText() const
```

AST · строки 31–38

```
33 Возвращает LOCTEXT("NodeTooltip", "Reduce the bone count of the skeletal mesh (trades wind-animation accuracy for performance)." "\n\n" "Simplifies the skeletal hierarchy. Fewer bones = faster runtime cost but less accurate sway. " )
```

<a id="sym-311882"></a>

## UPVBoneReductionSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 41 · function

```
FPCGDataTypeIdentifier UPVBoneReductionSettings::GetInputPinTypeIdentifier() const
```

AST · строки 41–44

```
43 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMesh::AsId() }
```

<a id="sym-311883"></a>

## UPVBoneReductionSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 46 · function

```
FPCGDataTypeIdentifier UPVBoneReductionSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 46–49

```
48 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMesh::AsId() }
```

<a id="sym-311884"></a>

## UPVBoneReductionSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 51 · function

```
FPCGElementPtr UPVBoneReductionSettings::CreateElement() const
```

AST · строки 51–54

```
53 Возвращает MakeShared<FPVBoneReductionElement>()
```

<a id="sym-311885"></a>

## FPVBoneReductionElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.cpp, строка 56 · function

```
bool FPVBoneReductionElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 56–105

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVBoneReductionElement::ExecuteInternal)
60 Вызывает check(InContext)
62 Объявляет — const UPVBoneReductionSettings* InputSettings = InContext->GetInputSettings<UPVBoneReductionSettings>();
63 Вызывает check(InputSettings)
65 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
67   Если (const UPVMeshData* InputData = Cast<UPVMeshData>(Input.Data))
69     Объявляет — FManagedArrayCollection SourceCollection = InputData->GetCollection();
70     Объявляет — PV::Facades::FBoneFacade BoneFacadeConst = PV::Facades::FBoneFacade(SourceCollection);
71     Если (!BoneFacadeConst.IsValid())
73       Вызывает PCGLog::LogErrorOnGraph(FText::FromString(TEXT("Can not reduce bones. Mesh data not available.")), InContext)
74       Возвращает true
77     Объявляет — FManagedArrayCollection OutCollection;
78     Вызывает SourceCollection.CopyTo(&OutCollection)
80     Объявляет — PV::Facades::FBoneFacade BoneFacade = PV::Facades::FBoneFacade(OutCollection);
81     Объявляет — UPVMeshData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVMeshData>(InContext);
83     Объявляет — TArray<PV::Facades::FBoneNode> BoneNodes;
84     Объявляет — float ReductionStrength = InputSettings->Strength;
86     Если (!BoneFacade.CreateBoneData(BoneNodes, ReductionStrength))
88       Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
89       Возвращает true
92     Вызывает BoneFacade.SetBoneDataToCollection(BoneNodes)
94     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
95     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
97   Иначе
99     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
100     Возвращает true
104 Возвращает true
```

<a id="sym-311886"></a>

## UPVBoneReductionSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 17 · function

```
FName UPVBoneReductionSettings::GetDefaultNodeName() const
```

AST · строки 17–17

```
17 Возвращает FName(TEXT("ProceduralVegetationBoneReduction"))
```

<a id="sym-311887"></a>

## UPVBoneReductionSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 18 · prototype

```
FText UPVBoneReductionSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311880)

<a id="sym-311888"></a>

## UPVBoneReductionSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 19 · prototype

```
FText UPVBoneReductionSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311881)

<a id="sym-311889"></a>

## UPVBoneReductionSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 20 · prototype

```
FLinearColor UPVBoneReductionSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311878)

<a id="sym-311890"></a>

## UPVBoneReductionSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 21 · prototype

```
FText UPVBoneReductionSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311879)

<a id="sym-311891"></a>

## UPVBoneReductionSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 23 · function

```
TArray<EPVRenderType> UPVBoneReductionSettings::GetDefaultRenderType() const
```

AST · строки 23–23

```
23 Возвращает TArray{EPVRenderType::Bones, EPVRenderType::Mesh}
```

<a id="sym-311892"></a>

## UPVBoneReductionSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 24 · function

```
TArray<EPVRenderType> UPVBoneReductionSettings::GetSupportedRenderTypes() const
```

AST · строки 24–24

```
24 Возвращает TArray{ EPVRenderType::Bones, EPVRenderType::Mesh, EPVRenderType::FoliageAttachments }
```

<a id="sym-311893"></a>

## UPVBoneReductionSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 28 · prototype

```
FPCGDataTypeIdentifier UPVBoneReductionSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311882)

<a id="sym-311894"></a>

## UPVBoneReductionSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 29 · prototype

```
FPCGDataTypeIdentifier UPVBoneReductionSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311883)

<a id="sym-311895"></a>

## UPVBoneReductionSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 31 · prototype

```
FPCGElementPtr UPVBoneReductionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311884)

<a id="sym-311896"></a>

## FPVBoneReductionElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVBoneReductionSettings.h, строка 41 · prototype

```
bool FPVBoneReductionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311885)

<a id="sym-311897"></a>

## __anona4a013d10111::DescribeCarveBranch

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 22 · function

```
FString __anona4a013d10111::DescribeCarveBranch(const FManagedArrayCollection & InCollection,const int32 BranchIndex)
```

AST · строки 22–38

```
24 Объявляет — const PV::Facades::FBranchFacade BranchFacade(InCollection);
25 Объявляет — const PV::Facades::FPointFacade PointFacade(InCollection);
27 Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
29 Объявляет — FString PointBudNumbers;
30 Перебор — for (const int32 PointIndex : BranchPoints)
32   Обновляет PointBudNumbers операцией += с FString::Printf(TEXT("%d "), PointFacade.GetBudNumber(PointIndex))
35 Возвращает FString::Printf( TEXT("branch %d: branchSourceBudNumber=%d vs its %d point bud numbers [ %s]"), BranchIndex, BranchFacade.GetBranchSourceBudNumber(BranchIndex), BranchPoints.Num(), *PointBudNumbers)
```

<a id="sym-311898"></a>

## UPVCarveSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 42 · function

```
FLinearColor UPVCarveSettings::GetNodeTitleColor() const
```

AST · строки 42–45

```
44 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-311899"></a>

## UPVCarveSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 47 · function

```
FText UPVCarveSettings::GetCategoryOverride() const
```

AST · строки 47–50

```
49 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-311900"></a>

## UPVCarveSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 53 · function

```
FText UPVCarveSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Carve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("NodeTitle", "Carve")
```

<a id="sym-311901"></a>

## UPVCarveSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 58 · function

```
FText UPVCarveSettings::GetNodeTooltipText() const
```

AST · строки 58–65

```
60 Возвращает LOCTEXT("NodeTooltip", "Trim branches off the plant based on a chosen rule (length, height, world Z, or thickness)." "\n\n" "Removes branch from the plant structure using one of four reference systems. Useful for cleaning up low-hanging branches, thinning out fine twigs, or shaping the silhouette. Acts as a post-process — does not re-run the growth simulation." )
```

<a id="sym-311902"></a>

## UPVCarveSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 68 · function

```
FPCGDataTypeIdentifier UPVCarveSettings::GetInputPinTypeIdentifier() const
```

AST · строки 68–71

```
70 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311903"></a>

## UPVCarveSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 73 · function

```
FPCGDataTypeIdentifier UPVCarveSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 73–76

```
75 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311904"></a>

## UPVCarveSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 78 · function

```
FPCGElementPtr UPVCarveSettings::CreateElement() const
```

AST · строки 78–81

```
80 Возвращает MakeShared<FPVCarveElement>()
```

<a id="sym-311905"></a>

## FPVCarveElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.cpp, строка 83 · function

```
bool FPVCarveElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 83–131

```
85 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVCarveElement::ExecuteInternal)
87 Вызывает check(InContext)
89 Объявляет — const UPVCarveSettings* InputSettings = InContext->GetInputSettings<UPVCarveSettings>();
90 Вызывает check(InputSettings)
92 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
94   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
96     Объявляет — FManagedArrayCollection SourceCollection = InputData->GetCollection();
98     Объявляет — FManagedArrayCollection OutCollection;
99     Вызывает SourceCollection.CopyTo(&OutCollection)
101     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
103     Объявляет — auto [CarveBasis, Carve] = InputSettings->CarveSettings;
109     Объявляет — int32 InvalidBranchIndex = INDEX_NONE;
110     Вызывает FPVCarve::ApplyCarve(OutCollection, SourceCollection, CarveBasis, Carve, &InvalidBranchIndex)
112     Если (InvalidBranchIndex != INDEX_NONE)
114       Вызывает UE_LOG(LogProceduralVegetation, Error, TEXT("Carve hit a branch with a mismatched source bud number (see ensure above). %s | CarveBasis=%d | upstream nodes: %s"), *DescribeCarveBranch(SourceCollection, InvalidBranchIndex), static_cast<int32>(CarveBasis), *PV::Diagnostic::GetUpstreamNodeChain(InContext->Node))
120     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
121     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
123   Иначе
125     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
126     Возвращает true
130 Возвращает true
```

<a id="sym-311906"></a>

## UPVCarveSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 19 · function

```
FName UPVCarveSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("ProceduralVegetationCarve"))
```

<a id="sym-311907"></a>

## UPVCarveSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 20 · prototype

```
FText UPVCarveSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311900)

<a id="sym-311908"></a>

## UPVCarveSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 21 · prototype

```
FText UPVCarveSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311901)

<a id="sym-311909"></a>

## UPVCarveSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 22 · prototype

```
FLinearColor UPVCarveSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311898)

<a id="sym-311910"></a>

## UPVCarveSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 23 · prototype

```
FText UPVCarveSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311899)

<a id="sym-311911"></a>

## UPVCarveSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVCarveSettings::GetDefaultRenderType() const
```

AST · строки 25–25

```
25 Возвращает TArray{EPVRenderType::PointData}
```

<a id="sym-311912"></a>

## UPVCarveSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 29 · prototype

```
FPCGDataTypeIdentifier UPVCarveSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311902)

<a id="sym-311913"></a>

## UPVCarveSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 30 · prototype

```
FPCGDataTypeIdentifier UPVCarveSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311903)

<a id="sym-311914"></a>

## UPVCarveSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 32 · prototype

```
FPCGElementPtr UPVCarveSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311904)

<a id="sym-311915"></a>

## FPVCarveElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVCarveSettings.h, строка 42 · prototype

```
bool FPVCarveElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311905)

<a id="sym-311916"></a>

## UPVExportSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 17 · function

```
FLinearColor UPVExportSettings::GetNodeTitleColor() const
```

AST · строки 17–20

```
19 Возвращает PV::NodeColors::Subgraph
```

<a id="sym-311917"></a>

## UPVExportSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 22 · function

```
FText UPVExportSettings::GetCategoryOverride() const
```

AST · строки 22–25

```
24 Возвращает PV::Categories::InputOutput
```

<a id="sym-311918"></a>

## UPVExportSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 28 · function

```
FText UPVExportSettings::GetDefaultNodeTitle() const
```

AST · строки 28–33

```
30 Возвращает ExportSettings.MeshName.IsNone() ? LOCTEXT("NodeTitle", "Export") : FText::FromName(ExportSettings.MeshName)
```

<a id="sym-311919"></a>

## UPVExportSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 35 · function

```
FText UPVExportSettings::GetNodeTooltipText() const
```

AST · строки 35–42

```
37 Возвращает LOCTEXT("NodeTooltip", "Export the built mesh as a Static Mesh or Skeletal Mesh asset on disk." "\n\n" "Writes the final mesh to a content folder. Supports Static Mesh (with optional Nanite foliage support) or Skeletal Mesh (with optional bones + wind animation). If foliage meshes don't already have skeletal data and Skeletal Mesh export is selected, the node builds bone data for them." )
```

<a id="sym-311920"></a>

## UPVExportSettings::UPVExportSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 45 · function

```
UPVExportSettings::UPVExportSettings()
```

AST · строки 45–54

```
47 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
49   Объявляет — static FString DefaultMeshName = "Export";
50   Объявляет — static FString DefaultAssetPath = "/Game/ProceduralVegetation/";
51   Объявляет — static FString DefaultWindSettingsPath = "/ProceduralVegetationEditor/SampleAssets/WindSettings/DefaultTreeWindSettings.DefaultTreeWindSettings";
52   Вызывает ExportSettings.Initialize(DefaultAssetPath, DefaultMeshName, DefaultWindSettingsPath)
```

<a id="sym-311921"></a>

## UPVExportSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 56 · function

```
FPCGDataTypeIdentifier UPVExportSettings::GetInputPinTypeIdentifier() const
```

AST · строки 56–59

```
58 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMesh::AsId() }
```

<a id="sym-311922"></a>

## UPVExportSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 61 · function

```
TArray<FPCGPinProperties> UPVExportSettings::OutputPinProperties() const
```

AST · строки 61–71

```
63 Объявляет — TArray<FPCGPinProperties> Properties;
65 Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any);
66 Вызывает Pin.SetRequiredPin()
67 Вызывает Pin.SetAllowMultipleConnections(false)
68 Записывает в Pin.bInvisiblePin значение true
70 Возвращает Properties
```

<a id="sym-311923"></a>

## UPVExportSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 73 · function

```
FPCGElementPtr UPVExportSettings::CreateElement() const
```

AST · строки 73–76

```
75 Возвращает MakeShared<FPVExportElement>()
```

<a id="sym-311924"></a>

## UPVExportSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 79 · function

```
void UPVExportSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 79–91

```
81 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
83 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPVExportParams, WindSettings))
86   Если (ExportSettings.WindSettings)
88     Вызывает PV::Analytics::SendWindSettingsChangeEvent(ExportSettings.WindSettings->GetPathName())
```

<a id="sym-311925"></a>

## UPVExportSettings::GetChangeTypeForProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 93 · function

```
EPCGChangeType UPVExportSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 93–108

```
95 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
96 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
98 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPVExportSettings, ExportSettings))
100   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDirectoryPath, Path) ||PropertyName == GET_MEMBER_NAME_CHECKED(FPVExportParams, MeshName))
103     Возвращает EPCGChangeType::Cosmetic
107 Возвращает Super::GetChangeTypeForProperty(PropertyChangedEvent)
```

<a id="sym-311926"></a>

## FPVExportElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExportSettings.cpp, строка 112 · function

```
bool FPVExportElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 112–138

```
114 Объявляет — const UPVExportSettings* Settings = InContext->GetInputSettings<UPVExportSettings>();
115 Вызывает check(Settings)
117 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
119   Если (const UPVData* InputData = Cast<UPVData>(Input.Data))
121     Объявляет — FString Error;
122     Если (!Settings->ExportSettings.Validate(Error))
124       Вызывает PCGLog::LogErrorOnGraph(FText::FromString(Error), InContext)
125       Возвращает true
128     Записывает в InContext->OutputData значение InContext->InputData
130   Иначе
132     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
133     Возвращает true
137 Возвращает true
```

<a id="sym-311927"></a>

## PVExtractFromImageSettings::GetPlantPinName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 27 · function

```
FName PVExtractFromImageSettings::GetPlantPinName(int32 PlantIndex)
```

AST · строки 27–30

```
29 Возвращает *FString::Printf(TEXT("Plant %d"), PlantIndex)
```

<a id="sym-311928"></a>

## PVExtractFromImageSettings::GetVisualizationSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 33 · function

```
const TArray<FPVVisualizationSettings> PVExtractFromImageSettings::GetVisualizationSettings()
```

AST · строки 33–69

```
35 Объявляет — TArray<FPVVisualizationSettings> OutVisualizationSettings;
37 Объявляет — FPVVisualizationSettings& PerimeterCurveVisualization = OutVisualizationSettings.AddDefaulted_GetRef();
38 Записывает в PerimeterCurveVisualization.DebugType значение EPVDebugType::Custom
39 Записывает в PerimeterCurveVisualization.bShowAnchorPoints значение false
40 Записывает в PerimeterCurveVisualization.AttributeToFilter значение PVImportNames::PerimeterCurveAttribute
41 Записывает в PerimeterCurveVisualization.CustomGroupToFilter значение PVImportNames::PerimeterCurveGroup
42 Записывает в PerimeterCurveVisualization.VisualizationMode значение EPVDebugValueVisualizationMode::Curve
44 Объявляет — FPVVisualizationSettings& TipVisualization = OutVisualizationSettings.AddDefaulted_GetRef();
45 Записывает в TipVisualization.DebugType значение EPVDebugType::Custom
46 Записывает в TipVisualization.bShowAnchorPoints значение false
47 Записывает в TipVisualization.bDrawPointAsMesh значение false
48 Записывает в TipVisualization.bUsePivotAsPosition значение false
49 Записывает в TipVisualization.AttributeToFilter значение PVImportNames::TipVisualizationSizeAttribute
50 Записывает в TipVisualization.CustomPivotPositionAttributeName значение PVImportNames::TipVisualizationPositionAttribute
51 Записывает в TipVisualization.CustomGroupToFilter значение PVImportNames::TipVisualizationGroup
52 Записывает в TipVisualization.VisualizationMode значение EPVDebugValueVisualizationMode::Sphere
53 Записывает в TipVisualization.Color значение FColor::Red
54 Записывает в TipVisualization.GizmoScale значение 0.2f
56 Объявляет — FPVVisualizationSettings& LabelVisualization = OutVisualizationSettings.AddDefaulted_GetRef();
57 Записывает в LabelVisualization.DebugType значение EPVDebugType::Custom
58 Записывает в LabelVisualization.bShowAnchorPoints значение false
59 Записывает в LabelVisualization.CustomGroupToFilter значение PVImportNames::LabelsGroup
60 Записывает в LabelVisualization.AttributeToFilter значение PVImportNames::LabelTextAttribute
61 Записывает в LabelVisualization.CustomPivotPositionAttributeName значение PVImportNames::LabelPositionAttribute
62 Записывает в LabelVisualization.CustomPivotScaleAttributeName значение PVImportNames::LabelScaleAttribute
63 Записывает в LabelVisualization.VisualizationMode значение EPVDebugValueVisualizationMode::Text
64 Записывает в LabelVisualization.Color значение FColor::Black
65 Записывает в LabelVisualization.TextScale значение 15.f
66 Записывает в LabelVisualization.TextOffset значение FVector3f(0, LabelVisualization.TextScale / 4.f, -LabelVisualization.TextScale / 2.f)
68 Возвращает OutVisualizationSettings
```

<a id="sym-311929"></a>

## PVExtractFromImageSettings::AddTextureQuadToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 71 · function

```
void PVExtractFromImageSettings::AddTextureQuadToCollection(FManagedArrayCollection & InOutCollection,const UMaterialInterface * TextureVisualizationMaterial,const FMatrix44f & Transform)
```

AST · строки 71–114

```
77 Объявляет — const TArray<FVector> Points = { FVector(Transform.TransformPosition(FVector3f(0.f, 0.f, 0.f))), FVector(Transform.TransformPosition(FVector3f(1.f, 0.f, 0.f))), FVector(Transform.TransformPosition(FVector3f(1.f, 1.f, 0.f))), FVector(Transform.TransformPosition(FVector3f(0.f, 1.f, 0.f))), };
83 Объявляет — const TArray<FVector3f> Normals = { Transform.ToQuat().RotateVector(FVector3f(0, 0, 1)), Transform.ToQuat().RotateVector(FVector3f(0, 0, 1)), Transform.ToQuat().RotateVector(FVector3f(0, 0, 1)), Transform.ToQuat().RotateVector(FVector3f(0, 0, 1)) };
89 Объявляет — const TArray<UE::Geometry::FVector3i> Triangles = { { 0, 1, 2 }, { 2, 3, 0 } };
93 Объявляет — const TArray<FVector2f> UVs = { FVector2f(0, 0), FVector2f(1, 0), FVector2f(1, 1), FVector2f(0, 1), };
99 Объявляет — const TSharedPtr<FGeometryCollection> MeshGeomCollection = GeometryCollection::MakeMeshElement( Points, Normals, Triangles, UVs, FTransform::Identity, FTransform::Identity, 1 );
109 Объявляет — const static FName MaterialPathAttributeName("MaterialPath");
110 Объявляет — auto& MaterialArray = MeshGeomCollection->AddAttribute<FString>(MaterialPathAttributeName, FGeometryCollection::MaterialGroup);
111 Записывает в MaterialArray[0] значение TextureVisualizationMaterial ? TextureVisualizationMaterial->GetPathName() : TEXT("None")
113 Вызывает MeshGeomCollection->CopyTo(&InOutCollection)
```

<a id="sym-311930"></a>

## PVExtractFromImageSettings::ArrangePlantsIn2DGrid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 116 · function

```
void PVExtractFromImageSettings::ArrangePlantsIn2DGrid(FManagedArrayCollection & InCollection,const FVector3f & InOffset)
```

AST · строки 116–165

```
121 Объявляет — using namespace PV::PlantTraversalHelper;
123 Операция — struct FPlantOffsetInfo { int32 PlantNumber; FBox3f Bounds; }
128 Объявляет — TArray<FPlantOffsetInfo> PlantsOffsetInfo;
130 Объявляет — PV::FPointPositionAttributeView PointPositionAttribute = PV::FPointPositionAttribute::FindAttribute(InCollection);
131 Если (!PointPositionAttribute.IsValid())
133   Завершает вызов без значения
136 Вызывает ForEachPlant(InCollection, [&](int32 PlantNumber) { FPlantOffsetInfo& PlantOffsetInfo = PlantsOffsetInfo.AddDefaulted_GetRef(); PlantOffsetInfo.PlantNumber = PlantNumber; ForEachPlantPoint(InCollection, PlantNumber, [&](int32 BranchIndex, int32 PointIndex) { PlantOffsetInfo.Bounds += PointPositionAttribute[PointIndex]; return EForEachResult::Continue; }); return EForEachResult::Continue; })
149 Вызывает PlantsOffsetInfo.Sort([](const auto& A, const auto& B) { return A.PlantNumber < B.PlantNumber; })
151 Объявляет — FVector3f Offset = InOffset;
152 Цикл — for (int32 i = 0; i < PlantsOffsetInfo.Num(); ++i)
154   Обновляет Offset.Y операцией -= с PlantsOffsetInfo[i].Bounds.Max.Y + 10.f
156   Вызывает ForEachPlantPoint(InCollection, PlantsOffsetInfo[i].PlantNumber, [&](int32 BranchIndex, int32 PointIndex) { FVector3f& PointPosition = PointPositionAttribute[PointIndex]; PointPosition += Offset; return EForEachResult::Continue; })
163   Обновляет Offset.Y операцией += с PlantsOffsetInfo[i].Bounds.Min.Y
```

<a id="sym-311931"></a>

## PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 137 · function

```
PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20102(int32 PlantNumber)
```

Лямбда AST · строки 137–147

```
136 Захват лямбды — [&]
138 Объявляет — FPlantOffsetInfo& PlantOffsetInfo = PlantsOffsetInfo.AddDefaulted_GetRef();
139 Записывает в PlantOffsetInfo.PlantNumber значение PlantNumber
141 Вызывает ForEachPlantPoint(InCollection, PlantNumber, [&](int32 BranchIndex, int32 PointIndex) { PlantOffsetInfo.Bounds += PointPositionAttribute[PointIndex]; return EForEachResult::Continue; })
146 Возвращает EForEachResult::Continue
```

<a id="sym-311932"></a>

## PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20102::__anon36ff87f20202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 142 · function

```
PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20102::__anon36ff87f20202(int32 BranchIndex, int32 PointIndex)
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [&]
143 Обновляет PlantOffsetInfo.Bounds операцией += с PointPositionAttribute[PointIndex]
144 Возвращает EForEachResult::Continue
```

<a id="sym-311933"></a>

## PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 149 · function

```
PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20302(const auto& A, const auto& B)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Возвращает A.PlantNumber < B.PlantNumber
```

<a id="sym-311934"></a>

## PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 157 · function

```
PVExtractFromImageSettings::ArrangePlantsIn2DGrid::__anon36ff87f20402(int32 BranchIndex, int32 PointIndex)
```

Лямбда AST · строки 157–161

```
156 Захват лямбды — [&]
158 Объявляет — FVector3f& PointPosition = PointPositionAttribute[PointIndex];
159 Обновляет PointPosition операцией += с Offset
160 Возвращает EForEachResult::Continue
```

<a id="sym-311935"></a>

## PVExtractFromImageSettings::AddPerimeterCurvesToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 167 · function

```
void PVExtractFromImageSettings::AddPerimeterCurvesToCollection(FManagedArrayCollection & InOutCollection,const TArray<UE::Geometry::FPolygon2f> & InPerimeterCurves,const FMatrix44f & Transform)
```

AST · строки 167–185

```
173 Вызывает InOutCollection.AddGroup(PVImportNames::PerimeterCurveGroup)
174 Вызывает InOutCollection.AddElements(InPerimeterCurves.Num(), PVImportNames::PerimeterCurveGroup)
176 Объявляет — auto& PerimeterCurveAttribute = InOutCollection.AddAttribute<TArray<FVector3f>>(PVImportNames::PerimeterCurveAttribute, PVImportNames::PerimeterCurveGroup);
177 Цикл — for (int32 i = 0; i < InPerimeterCurves.Num(); i++)
179   Объявляет — const TArray<FVector2f>& Curve = InPerimeterCurves[i].GetVertices();
180   Перебор — for (const FVector2f& CurvePos : Curve)
182     Вызывает PerimeterCurveAttribute[i].Add(Transform.TransformPosition(FVector3f(CurvePos.X, CurvePos.Y, 0.f)))
```

<a id="sym-311936"></a>

## PVExtractFromImageSettings::AddTipVisualizationToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 187 · function

```
void PVExtractFromImageSettings::AddTipVisualizationToCollection(FManagedArrayCollection & InOutCollection,const TArray<UE::Geometry::FPolygon2f> & InPerimeterCurves,const TArray<TArray<bool>> & InTips,const FMatrix44f & Transform)
```

AST · строки 187–225

```
194 Если (InTips.Num() != InPerimeterCurves.Num())
196   Завершает вызов без значения
199 Объявляет — TArray<FVector3f> TipPositions;
200 Цикл — for (int32 CurveIndex = 0; CurveIndex < InPerimeterCurves.Num(); ++CurveIndex)
202   Объявляет — const TArray<FVector2f>& Vertices = InPerimeterCurves[CurveIndex].GetVertices();
203   Объявляет — const TArray<bool>& CurveTips = InTips[CurveIndex];
204   Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num() && VertexIndex < CurveTips.Num(); ++VertexIndex)
206     Если (CurveTips[VertexIndex])
208       Вызывает TipPositions.Add(Transform.TransformPosition(FVector3f(Vertices[VertexIndex].X, Vertices[VertexIndex].Y, 0.f)))
213 Если (TipPositions.Num() > 0)
215   Вызывает InOutCollection.AddGroup(PVImportNames::TipVisualizationGroup)
216   Вызывает InOutCollection.AddElements(TipPositions.Num(), PVImportNames::TipVisualizationGroup)
217   Объявляет — auto& TipPositionAttribute = InOutCollection.AddAttribute<FVector3f>(PVImportNames::TipVisualizationPositionAttribute, PVImportNames::TipVisualizationGroup);
218   Объявляет — auto& TipSizeAttribute = InOutCollection.AddAttribute<float>(PVImportNames::TipVisualizationSizeAttribute, PVImportNames::TipVisualizationGroup);
219   Цикл — for (int32 i = 0; i < TipPositions.Num(); ++i)
221     Записывает в TipPositionAttribute[i] значение TipPositions[i]
222     Записывает в TipSizeAttribute[i] значение 1.f
```

<a id="sym-311937"></a>

## PVExtractFromImageSettings::AddPlantLabelsToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 227 · function

```
void PVExtractFromImageSettings::AddPlantLabelsToCollection(FManagedArrayCollection & InOutCollection,const TMap<int32,int32> & PlantNumberToPlantSettingsIndex)
```

AST · строки 227–255

```
229 Объявляет — const PV::FBranchPlantNumberAttributeConstView BranchPlantNumberAttribute = PV::FBranchPlantNumberAttribute::FindAttribute(InOutCollection);
230 Объявляет — const PV::FBranchParentNumberAttributeConstView BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::FindAttribute(InOutCollection);
231 Объявляет — const PV::FBranchPointsAttributeConstView BranchPointsAttribute = PV::FBranchPointsAttribute::FindAttribute(InOutCollection);
232 Объявляет — const PV::FPointPositionAttributeConstView PointPositionAttribute = PV::FPointPositionAttribute::FindAttribute(InOutCollection);
234 Объявляет — TArray<PV::ImportHelper::FLabel> Labels;
235 Вызывает PV::PlantTraversalHelper::ForEachPlant(BranchPlantNumberAttribute, [&](int32 PlantNumber) { const int32* PlantSettingsIndex = PlantNumberToPlantSettingsIndex.Find(PlantNumber); if (!PlantSettingsIndex) { return PV::PlantTraversalHelper::EForEachResult::Continue; } const FVector3f RootPoint = PV::PlantTraversalHelper::GetPlantRootPoint( BranchPlantNumberAttribute, BranchParentNumberAttribute, BranchPointsAttribute, PointPositionAttribute, PlantNumber ); Labels.Emplace(RootPoint + FVector3f(0.f, 0.f, -10.f), FString::Printf(TEXT("%d"), *PlantSettingsIndex), 1.0f); return PV::PlantTraversalHelper::EForEachResult::Continue; })
254 Вызывает PV::ImportHelper::AddLabelsToCollection(Labels, InOutCollection)
```

<a id="sym-311938"></a>

## PVExtractFromImageSettings::AddPlantLabelsToCollection::__anon36ff87f20502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 236 · function

```
PVExtractFromImageSettings::AddPlantLabelsToCollection::__anon36ff87f20502(int32 PlantNumber)
```

Лямбда AST · строки 236–252

```
235 Захват лямбды — [&]
237 Объявляет — const int32* PlantSettingsIndex = PlantNumberToPlantSettingsIndex.Find(PlantNumber);
238 Если (!PlantSettingsIndex)
240   Возвращает PV::PlantTraversalHelper::EForEachResult::Continue
243 Объявляет — const FVector3f RootPoint = PV::PlantTraversalHelper::GetPlantRootPoint( BranchPlantNumberAttribute, BranchParentNumberAttribute, BranchPointsAttribute, PointPositionAttribute, PlantNumber );
250 Вызывает Labels.Emplace(RootPoint + FVector3f(0.f, 0.f, -10.f), FString::Printf(TEXT("%d"), *PlantSettingsIndex), 1.0f)
251 Возвращает PV::PlantTraversalHelper::EForEachResult::Continue
```

<a id="sym-311939"></a>

## PVExtractFromImageSettings::CreateTextureVisualizationMaterialInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 257 · function

```
UMaterialInstanceDynamic * PVExtractFromImageSettings::CreateTextureVisualizationMaterialInstance(const TObjectPtr<UMaterialInterface> TextureVisualizationMaterial,const TObjectPtr<UTexture2D> Texture2DAsset,bool bInvertTexture,float WhiteLevel,EPCGTextureColorChannel ColorChannel)
```

AST · строки 257–297

```
265 Объявляет — UMaterialInstanceDynamic* OutMaterialInstance = nullptr;
267 Если (TextureVisualizationMaterial)
269   Записывает в OutMaterialInstance значение UMaterialInstanceDynamic::Create(TextureVisualizationMaterial, nullptr)
270   Вызывает OutMaterialInstance->SetFlags(RF_Transient)
272   Объявляет — const FTaskTagScope Scope(ETaskTag::EParallelGameThread);
273   Вызывает OutMaterialInstance->SetTextureParameterValue(TEXT("Texture"), Texture2DAsset)
274   Вызывает OutMaterialInstance->SetScalarParameterValue(TEXT("InvertTextureSwitch"), bInvertTexture ? 1.f : 0.f)
275   Вызывает OutMaterialInstance->SetScalarParameterValue(TEXT("WhiteLevel"), WhiteLevel)
277   Выбор ветви — switch (ColorChannel)
279     Ветка EPCGTextureColorChannel::Red
280       Вызывает OutMaterialInstance->SetVectorParameterValue(TEXT("Mask"), FLinearColor(1, 0, 0, 0))
281       Выходит из ближайшего цикла или switch — break;
282     Ветка EPCGTextureColorChannel::Green
283       Вызывает OutMaterialInstance->SetVectorParameterValue(TEXT("Mask"), FLinearColor(0, 1, 0, 0))
284       Выходит из ближайшего цикла или switch — break;
285     Ветка EPCGTextureColorChannel::Blue
286       Вызывает OutMaterialInstance->SetVectorParameterValue(TEXT("Mask"), FLinearColor(0, 0, 1, 0))
287       Выходит из ближайшего цикла или switch — break;
288     Ветка EPCGTextureColorChannel::Alpha
289       Вызывает OutMaterialInstance->SetVectorParameterValue(TEXT("Mask"), FLinearColor(0, 0, 0, 1))
290       Выходит из ближайшего цикла или switch — break;
291     Ветка default
292       Выходит из ближайшего цикла или switch — break;
296 Возвращает OutMaterialInstance
```

<a id="sym-311940"></a>

## PVExtractFromImageSettings::FillVisualizationCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 299 · function

```
void PVExtractFromImageSettings::FillVisualizationCollection(FManagedArrayCollection & OutVisualizationCollection,const FManagedArrayCollection & CombinedPlantCollection,const TArray<UE::Geometry::FPolygon2f> & PerimeterCurves,const TArray<TArray<bool>> & Tips,const TMap<int32,int32> & PlantNumberToPlantSettingsIndex,UMaterialInstanceDynamic * TextureVisualizationMaterialInstance)
```

AST · строки 299–333

```
308 Объявляет — const FMatrix44f UVToWorldMatrix = PVTexture2DImporterVisualization::GetUVToWorldMatrix();
310 Вызывает AddTextureQuadToCollection( OutVisualizationCollection, TextureVisualizationMaterialInstance, UVToWorldMatrix )
316 Вызывает AddTipVisualizationToCollection( OutVisualizationCollection, PerimeterCurves, Tips, UVToWorldMatrix )
323 Вызывает AddPerimeterCurvesToCollection( OutVisualizationCollection, PerimeterCurves, UVToWorldMatrix )
329 Вызывает CombinedPlantCollection.CopyTo(&OutVisualizationCollection)
330 Вызывает ArrangePlantsIn2DGrid(OutVisualizationCollection, PVTexture2DImporterVisualization::Offset)
332 Вызывает AddPlantLabelsToCollection(OutVisualizationCollection, PlantNumberToPlantSettingsIndex)
```

<a id="sym-311941"></a>

## UPVExtractFromImageSettings::UPVExtractFromImageSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 337 · function

```
UPVExtractFromImageSettings::UPVExtractFromImageSettings()
```

AST · строки 337–343

```
339 Ветка препроцессора — #if WITH_EDITORONLY_DATA
340   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> TextureVisualizationMaterialRef(TEXT("/Script/Engine.Material'/ProceduralVegetationEditor/DefaultAssets/Visualization/Materials/M_TextureVisualization.M_TextureVisualization'"));
341   Записывает в TextureVisualizationMaterial значение TextureVisualizationMaterialRef.Object
```

<a id="sym-311942"></a>

## UPVExtractFromImageSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 346 · function

```
FLinearColor UPVExtractFromImageSettings::GetNodeTitleColor() const
```

AST · строки 346–349

```
348 Возвращает PV::NodeColors::InputOutput
```

<a id="sym-311943"></a>

## UPVExtractFromImageSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 351 · function

```
FText UPVExtractFromImageSettings::GetCategoryOverride() const
```

AST · строки 351–354

```
353 Возвращает PV::Categories::InputOutput
```

<a id="sym-311944"></a>

## UPVExtractFromImageSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 356 · function

```
FText UPVExtractFromImageSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Extract from Image". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает LOCTEXT("NodeTitle", "Extract from Image")
```

<a id="sym-311945"></a>

## UPVExtractFromImageSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 361 · function

```
FText UPVExtractFromImageSettings::GetNodeTooltipText() const
```

AST · строки 361–368

```
363 Возвращает LOCTEXT("NodeTooltip", "Derive a plant skeleton from a 2D image. Works best with a black and white mask" "\n\n" "Traces the outline of a 2D texture (e.g. a hand-drawn plant skeleton) and extracts a branch skeleton from it. Useful for quick sketch-to-3D plant authoring, or for creating stylized plants matching a concept image." )
```

<a id="sym-311946"></a>

## UPVExtractFromImageSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 371 · function

```
TArray<FPCGPinProperties> UPVExtractFromImageSettings::InputPinProperties() const
```

AST · строки 371–374

```
373 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311947"></a>

## UPVExtractFromImageSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 376 · function

```
TArray<FPCGPinProperties> UPVExtractFromImageSettings::OutputPinProperties() const
```

AST · строки 376–389

```
378 Объявляет — TArray<FPCGPinProperties> Properties;
380 Объявляет — FPCGPinProperties& CombinedOutputPin = Properties.Emplace_GetRef(PVExtractFromImageSettings::CombinedOutputPinName, GetOutputPinTypeIdentifier());
381 Записывает в CombinedOutputPin.bAllowMultipleData значение false
383 Цикл — for (int32 i = 0; i < Params.PlantSettings.Num(); i++)
385   Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(PVExtractFromImageSettings::GetPlantPinName(i), GetOutputPinTypeIdentifier());
386   Записывает в Pin.bAllowMultipleData значение false
388 Возвращает Properties
```

<a id="sym-311948"></a>

## UPVExtractFromImageSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 391 · function

```
FPCGDataTypeIdentifier UPVExtractFromImageSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 391–394

```
393 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311949"></a>

## UPVExtractFromImageSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 396 · function

```
FPCGElementPtr UPVExtractFromImageSettings::CreateElement() const
```

AST · строки 396–399

```
398 Возвращает MakeShared<FPVExtractFromImageElement>()
```

<a id="sym-311950"></a>

## FPVExtractFromImageElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 401 · function

```
bool FPVExtractFromImageElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 401–554

```
403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVExtractFromImageElement::ExecuteInternal)
405 Вызывает check(InContext)
407 Объявляет — using namespace PV::Texture2DImport;
409 Объявляет — const UPVExtractFromImageSettings* Settings = InContext->GetInputSettings<UPVExtractFromImageSettings>();
410 Вызывает check(Settings)
412 Объявляет — const FPVImportTexture2DParams& Params = Settings->Params;
414 Если (!Params.Texture2DAsset)
416   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("MissingTexture2DAsset", "Texture2D asset not set"), InContext)
417   Возвращает true
420 Объявляет — FPVImportTexture2DOutput ImportTexture2DOutput;
421 Объявляет — FManagedArrayCollection CombinedPlantCollection;
422 Объявляет — TArray<UE::Geometry::FPolygon2f> PerimeterCurves;
423 Объявляет — TArray<TArray<bool>> Tips;
424 Объявляет — TMap<int32, int32> PlantNumberToPlantSettingsIndex;
428 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT {
430 Ветка препроцессора — #if WITH_EDITOR
431   Объявляет — UMaterialInstanceDynamic* TextureVisualizationMaterialInstance = PVExtractFromImageSettings::CreateTextureVisualizationMaterialInstance( Settings->TextureVisualizationMaterial, Params.Texture2DAsset, Params.bInvertImage, Params.WhiteLevel, Params.ColorChannel );
438   Объявляет — FManagedArrayCollection VisualizationCollection;
439   Объявляет — const TArray<FPVVisualizationSettings> VisualizationSettings = PVExtractFromImageSettings::GetVisualizationSettings();
440   Вызывает PVExtractFromImageSettings::FillVisualizationCollection( VisualizationCollection, CombinedPlantCollection, PerimeterCurves, Tips, PlantNumberToPlantSettingsIndex, TextureVisualizationMaterialInstance )
449   Объявляет — const auto AddVisualizationToOutput = [&](UPVGrowthData* OutVariantData) { const bool bVisualizeDebugCollection = ImportTexture2DOutput.DebugCollection.IsSet() && PV::Utilities::DebugModeEnabled(); OutVariantData->AddManagedResource(TextureVisualizationMaterialInstance); if (bVisualizeDebugCollection) { OutVariantData->AddVisualizationCollection(ImportTexture2DOutput.DebugCollection.GetValue(), Settings->GetDebugVisualizationSettings().VisualizationSettings); } else { OutVariantData->AddVisualizationCollection(VisualizationCollection, VisualizationSettings); } };
466 Объявляет — UPVGrowthData* OutVariantData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
467 Вызывает OutVariantData->Initialize(MoveTemp(CombinedPlantCollection))
469 Ветка препроцессора — #if WITH_EDITOR
470   Вызывает AddVisualizationToOutput(OutVariantData)
473 Объявляет — FPCGTaggedData& CollectionOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
474 Записывает в CollectionOutput.Data значение OutVariantData
475 Записывает в CollectionOutput.Pin значение PVExtractFromImageSettings::CombinedOutputPinName
479 Цикл — for (int32 i = 0; i < ImportTexture2DOutput.PlantCollections.Num(); ++i)
481   Объявляет — UPVGrowthData* OutVariantData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
482   Вызывает OutVariantData->Initialize(MoveTemp(ImportTexture2DOutput.PlantCollections[i]))
484   Ветка препроцессора — #if WITH_EDITOR
486     Вызывает AddVisualizationToOutput(OutVariantData)
489   Объявляет — FPCGTaggedData& CollectionOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
490   Записывает в CollectionOutput.Data значение OutVariantData
491   Записывает в CollectionOutput.Pin значение PVExtractFromImageSettings::GetPlantPinName(i)
```

<a id="sym-311951"></a>

## FPVExtractFromImageElement::ExecuteInternal::__anon36ff87f20602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 450 · function

```
FPVExtractFromImageElement::ExecuteInternal::__anon36ff87f20602()
```

Лямбда AST · строки 450–461

```
449 Захват лямбды — [&]
451 Объявляет — const bool bVisualizeDebugCollection = ImportTexture2DOutput.DebugCollection.IsSet() && PV::Utilities::DebugModeEnabled();
452 Вызывает OutVariantData->AddManagedResource(TextureVisualizationMaterialInstance)
453 Если (bVisualizeDebugCollection)
455   Вызывает OutVariantData->AddVisualizationCollection(ImportTexture2DOutput.DebugCollection.GetValue(), Settings->GetDebugVisualizationSettings().VisualizationSettings)
457 Иначе
459   Вызывает OutVariantData->AddVisualizationCollection(VisualizationCollection, VisualizationSettings)
```

<a id="sym-311952"></a>

## FPVExtractFromImageElement::ExecuteInternal::__anon36ff87f20702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.cpp, строка 465 · function

```
FPVExtractFromImageElement::ExecuteInternal::__anon36ff87f20702()
```

Тело лямбды · строки 465–476

```
466 Объявляет — UPVGrowthData* OutVariantData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
467 Вызывает OutVariantData->Initialize(MoveTemp(CombinedPlantCollection))
469 Ветка препроцессора — #if WITH_EDITOR
470   Вызывает AddVisualizationToOutput(OutVariantData)
473 Объявляет — FPCGTaggedData& CollectionOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
474 Записывает в CollectionOutput.Data значение OutVariantData
475 Записывает в CollectionOutput.Pin значение PVExtractFromImageSettings::CombinedOutputPinName
```

<a id="sym-311953"></a>

## UPVExtractFromImageSettings::UPVExtractFromImageSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 19 · prototype

```
UPVExtractFromImageSettings::UPVExtractFromImageSettings()
```

[Разбор связанной реализации](symbols-0312.md#sym-311941)

<a id="sym-311954"></a>

## UPVExtractFromImageSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 22 · function

```
FName UPVExtractFromImageSettings::GetDefaultNodeName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("ProceduralVegetationExtractFromImage"))
```

<a id="sym-311955"></a>

## UPVExtractFromImageSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 23 · prototype

```
FText UPVExtractFromImageSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311944)

<a id="sym-311956"></a>

## UPVExtractFromImageSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 24 · prototype

```
FText UPVExtractFromImageSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311945)

<a id="sym-311957"></a>

## UPVExtractFromImageSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 25 · function

```
EPCGSettingsType UPVExtractFromImageSettings::GetType() const
```

AST · строки 25–25

```
25 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-311958"></a>

## UPVExtractFromImageSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 26 · prototype

```
FLinearColor UPVExtractFromImageSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311942)

<a id="sym-311959"></a>

## UPVExtractFromImageSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 27 · prototype

```
FText UPVExtractFromImageSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311943)

<a id="sym-311960"></a>

## UPVExtractFromImageSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 28 · function

```
TArray<EPVRenderType> UPVExtractFromImageSettings::GetDefaultRenderType() const
```

AST · строки 28–28

```
28 Возвращает TArray{ EPVRenderType::PointData, EPVRenderType::Mesh }
```

<a id="sym-311961"></a>

## UPVExtractFromImageSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 29 · function

```
TArray<EPVRenderType> UPVExtractFromImageSettings::GetSupportedRenderTypes() const
```

AST · строки 29–29

```
29 Возвращает TArray{ EPVRenderType::PointData, EPVRenderType::Mesh }
```

<a id="sym-311962"></a>

## UPVExtractFromImageSettings::IsCollectionRenderingEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 30 · function

```
bool UPVExtractFromImageSettings::IsCollectionRenderingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-311963"></a>

## UPVExtractFromImageSettings::GetPreferredViewportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 31 · function

```
ELevelViewportType UPVExtractFromImageSettings::GetPreferredViewportType() const
```

AST · строки 31–31

```
31 Возвращает ELevelViewportType::LVT_OrthoNegativeYZ
```

<a id="sym-311964"></a>

## UPVExtractFromImageSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPVExtractFromImageSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311946)

<a id="sym-311965"></a>

## UPVExtractFromImageSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPVExtractFromImageSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311947)

<a id="sym-311966"></a>

## UPVExtractFromImageSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 37 · prototype

```
FPCGDataTypeIdentifier UPVExtractFromImageSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311948)

<a id="sym-311967"></a>

## UPVExtractFromImageSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 38 · prototype

```
FPCGElementPtr UPVExtractFromImageSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311949)

<a id="sym-311968"></a>

## FPVExtractFromImageElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromImageSettings.h, строка 56 · prototype

```
bool FPVExtractFromImageElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311950)

<a id="sym-311969"></a>

## UPVExtractFromMeshSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 18 · function

```
FLinearColor UPVExtractFromMeshSettings::GetNodeTitleColor() const
```

AST · строки 18–21

```
20 Возвращает PV::NodeColors::InputOutput
```

<a id="sym-311970"></a>

## UPVExtractFromMeshSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 23 · function

```
FText UPVExtractFromMeshSettings::GetCategoryOverride() const
```

AST · строки 23–26

```
25 Возвращает PV::Categories::InputOutput
```

<a id="sym-311971"></a>

## UPVExtractFromMeshSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 29 · function

```
FText UPVExtractFromMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Extract from Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NodeTitle", "Extract from Mesh")
```

<a id="sym-311972"></a>

## UPVExtractFromMeshSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 34 · function

```
FText UPVExtractFromMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Derive a plant skeleton from a static mesh." "\n\n" "Traces the geometry of a Static Mesh asset and extracts a branch skeleton from it. Material filters let you keep only the bark/structural portions while ignoring leaves or other elements. Useful for converting hand-modeled trees into procedural skeletons that downstream nodes can grow and mesh." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–41

```
36 Возвращает LOCTEXT("NodeTooltip", "Derive a plant skeleton from a static mesh." "\n\n" "Traces the geometry of a Static Mesh asset and extracts a branch skeleton from it. Material filters let you keep only the bark/structural portions while ignoring leaves or other elements. Useful for converting hand-modeled trees into procedural skeletons that downstream nodes can grow and mesh." )
```

<a id="sym-311973"></a>

## UPVExtractFromMeshSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 44 · function

```
TArray<FPCGPinProperties> UPVExtractFromMeshSettings::InputPinProperties() const
```

AST · строки 44–47

```
46 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-311974"></a>

## UPVExtractFromMeshSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 49 · function

```
FPCGDataTypeIdentifier UPVExtractFromMeshSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 49–52

```
51 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-311975"></a>

## UPVExtractFromMeshSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 54 · function

```
FPCGElementPtr UPVExtractFromMeshSettings::CreateElement() const
```

AST · строки 54–57

```
56 Возвращает MakeShared<FPVExtractFromMeshElement>()
```

<a id="sym-311976"></a>

## FPVExtractFromMeshElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 59 · function

```
bool FPVExtractFromMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 59–147

```
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVExtractFromMeshElement::ExecuteInternal)
63 Вызывает check(InContext)
65 Объявляет — const UPVExtractFromMeshSettings* Settings = InContext->GetInputSettings<UPVExtractFromMeshSettings>();
66 Вызывает check(Settings)
68 Если (!Settings->Params.StaticMeshAsset)
70   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("MissingStaticMeshAsset", "Static Mesh asset not set"), InContext)
71   Возвращает true
74 Если (Settings->Params.StaticMeshAsset->IsCompiling())
76   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("StaticMeshAssetNotReady", "Static Mesh asset not ready"), InContext)
77   Возвращает false
80 Если (Settings->Params.MaterialsToKeep.Num() == 0)
82   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("NoMaterialsSelected", "No materials to keep set. Output will be empty"), InContext)
83   Возвращает true
86 Объявляет — FPVImportStaticMeshOutput Output;
87 Объявляет — const auto Result = PV::StaticMeshImport::ImportGrowthDataFromStaticMesh(Settings->Params, Settings->DebugParams, Output);
88 Если (Result != PV::StaticMeshImport::EImportResult::Success)
90   Возвращает Result == PV::StaticMeshImport::EImportResult::MeshNotReady ? false : true
93 Объявляет — UPVGrowthData* OutVariantData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
95 Если (Output.DebugCollection.IsSet() && PV::Utilities::DebugModeEnabled())
97   Вызывает OutVariantData->Initialize(MoveTemp(Output.DebugCollection.GetValue()))
99 Иначе
101   Вызывает OutVariantData->Initialize(MoveTemp(Output.GrowthDataCollection))
104 Ветка препроцессора — #if WITH_EDITOR
105   Объявляет — const TArray<FPVVisualizationSettings> VisualizationSettings = Invoke([&]() { TArray<FPVVisualizationSettings> OutVisualizationSettings; if (Settings->DebugParams.bShowFoundTips) { FPVVisualizationSettings& TipVisualization = OutVisualizationSettings.AddDefaulted_GetRef(); TipVisualization.DebugType = EPVDebugType::Custom; TipVisualization.bShowAnchorPoints = false; TipVisualization.bDrawPointAsMesh = false; TipVisualization.bUsePivotAsPosition = false; TipVisualization.AttributeToFilter = PVImportNames::TipVisualizationPositionAttribute; TipVisualization.CustomGroupToFilter = PVImportNames::TipVisualizationGroup; TipVisualization.VisualizationMode = EPVDebugValueVisualizationMode::Point; TipVisualization.Color = FColor::Red; TipVisualization.GizmoScale = 6.5f; } if (Settings->DebugParams.bShowFoundBranchCurves) { FPVVisualizationSettings& BranchHierarchyVisualization = OutVisualizationSettings.AddDefaulted_GetRef(); BranchHierarchyVisualization.DebugType = EPVDebugType::Custom; BranchHierarchyVisualization.bShowAnchorPoints = false; BranchHierarchyVisualization.bDrawPointAsMesh = false; BranchHierarchyVisualization.AttributeToFilter = PVImportNames::BranchHierarchyAttribute; BranchHierarchyVisualization.CustomGroupToFilter = PVImportNames::BranchHierarchyGroup; BranchHierarchyVisualization.VisualizationMode = EPVDebugValueVisualizationMode::Curve; BranchHierarchyVisualization.Color = FColor::White; BranchHierarchyVisualization.DepthPriorityGroup = ESceneDepthPriorityGroup::SDPG_Foreground; } return OutVisualizationSettings; });
139   Вызывает OutVariantData->AddVisualizationCollection(Output.VisualizationCollection, VisualizationSettings)
142 Объявляет — FPCGTaggedData& CollectionOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
143 Записывает в CollectionOutput.Data значение OutVariantData
144 Записывает в CollectionOutput.Pin значение TEXT("Output")
146 Возвращает true
```

<a id="sym-311977"></a>

## FPVExtractFromMeshElement::ExecuteInternal::__anon8c7daefc0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.cpp, строка 106 · function

```
FPVExtractFromMeshElement::ExecuteInternal::__anon8c7daefc0102()
```

Лямбда AST · строки 106–137

```
105 Захват лямбды — [&]
107 Объявляет — TArray<FPVVisualizationSettings> OutVisualizationSettings;
109 Если (Settings->DebugParams.bShowFoundTips)
111   Объявляет — FPVVisualizationSettings& TipVisualization = OutVisualizationSettings.AddDefaulted_GetRef();
112   Записывает в TipVisualization.DebugType значение EPVDebugType::Custom
113   Записывает в TipVisualization.bShowAnchorPoints значение false
114   Записывает в TipVisualization.bDrawPointAsMesh значение false
115   Записывает в TipVisualization.bUsePivotAsPosition значение false
116   Записывает в TipVisualization.AttributeToFilter значение PVImportNames::TipVisualizationPositionAttribute
117   Записывает в TipVisualization.CustomGroupToFilter значение PVImportNames::TipVisualizationGroup
118   Записывает в TipVisualization.VisualizationMode значение EPVDebugValueVisualizationMode::Point
119   Записывает в TipVisualization.Color значение FColor::Red
120   Записывает в TipVisualization.GizmoScale значение 6.5f
123 Если (Settings->DebugParams.bShowFoundBranchCurves)
125   Объявляет — FPVVisualizationSettings& BranchHierarchyVisualization = OutVisualizationSettings.AddDefaulted_GetRef();
126   Записывает в BranchHierarchyVisualization.DebugType значение EPVDebugType::Custom
127   Записывает в BranchHierarchyVisualization.bShowAnchorPoints значение false
128   Записывает в BranchHierarchyVisualization.bDrawPointAsMesh значение false
129   Записывает в BranchHierarchyVisualization.AttributeToFilter значение PVImportNames::BranchHierarchyAttribute
130   Записывает в BranchHierarchyVisualization.CustomGroupToFilter значение PVImportNames::BranchHierarchyGroup
131   Записывает в BranchHierarchyVisualization.VisualizationMode значение EPVDebugValueVisualizationMode::Curve
132   Записывает в BranchHierarchyVisualization.Color значение FColor::White
133   Записывает в BranchHierarchyVisualization.DepthPriorityGroup значение ESceneDepthPriorityGroup::SDPG_Foreground
136 Возвращает OutVisualizationSettings
```

<a id="sym-311978"></a>

## UPVExtractFromMeshSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 18 · function

```
FName UPVExtractFromMeshSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("ProceduralVegetationExtractFromMesh"))
```

<a id="sym-311979"></a>

## UPVExtractFromMeshSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 19 · prototype

```
FText UPVExtractFromMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311971)

<a id="sym-311980"></a>

## UPVExtractFromMeshSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 20 · prototype

```
FText UPVExtractFromMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311972)

<a id="sym-311981"></a>

## UPVExtractFromMeshSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 21 · function

```
EPCGSettingsType UPVExtractFromMeshSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-311982"></a>

## UPVExtractFromMeshSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 22 · prototype

```
FLinearColor UPVExtractFromMeshSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311969)

<a id="sym-311983"></a>

## UPVExtractFromMeshSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 23 · prototype

```
FText UPVExtractFromMeshSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311970)

<a id="sym-311984"></a>

## UPVExtractFromMeshSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 24 · function

```
TArray<EPVRenderType> UPVExtractFromMeshSettings::GetDefaultRenderType() const
```

AST · строки 24–24

```
24 Возвращает TArray{ EPVRenderType::PointData, EPVRenderType::Mesh }
```

<a id="sym-311985"></a>

## UPVExtractFromMeshSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVExtractFromMeshSettings::GetSupportedRenderTypes() const
```

AST · строки 25–25

```
25 Возвращает TArray{ EPVRenderType::PointData, EPVRenderType::Mesh }
```

<a id="sym-311986"></a>

## UPVExtractFromMeshSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPVExtractFromMeshSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311973)

<a id="sym-311987"></a>

## UPVExtractFromMeshSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 30 · prototype

```
FPCGDataTypeIdentifier UPVExtractFromMeshSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311974)

<a id="sym-311988"></a>

## UPVExtractFromMeshSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 31 · prototype

```
FPCGElementPtr UPVExtractFromMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311975)

<a id="sym-311989"></a>

## FPVExtractFromMeshElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVExtractFromMeshSettings.h, строка 44 · prototype

```
bool FPVExtractFromMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311976)

<a id="sym-311990"></a>

## UPVFoliageDistributorSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 19 · function

```
FLinearColor UPVFoliageDistributorSettings::GetNodeTitleColor() const
```

AST · строки 19–22

```
21 Возвращает PV::NodeColors::Foliage
```

<a id="sym-311991"></a>

## UPVFoliageDistributorSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 24 · function

```
FText UPVFoliageDistributorSettings::GetCategoryOverride() const
```

AST · строки 24–27

```
26 Возвращает PV::Categories::Foliage
```

<a id="sym-311992"></a>

## UPVFoliageDistributorSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 30 · function

```
FText UPVFoliageDistributorSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Foliage Distributor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("NodeTitle", "Foliage Distributor")
```

<a id="sym-311993"></a>

## UPVFoliageDistributorSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 35 · function

```
FText UPVFoliageDistributorSettings::GetNodeTooltipText() const
```

AST · строки 35–42

```
37 Возвращает LOCTEXT("NodeTooltip", "Place foliage meshes onto a meshed plant using hormone-based or parametric rules." "\n\n" "Takes growth data from a Grower plus a Foliage Palette and produces foliage instances (each instance = one foliage-mesh transform). Choose between two distribution modes: Hormone Based (uses the simulation's growth data — natural feel) or Parametric (gradient and ramp based settings for more artistic control)." )
```

<a id="sym-311994"></a>

## UPVFoliageDistributorSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 44 · function

```
bool UPVFoliageDistributorSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 44–85

```
46 Если (!InProperty || !Super::CanEditChange(InProperty))
48   Возвращает false
51 Объявляет — const UPCGNode* Node = Cast<UPCGNode>(GetOuter());
52 Если (!Node)
54   Возвращает true
57 Объявляет — const FName PropertyName = InProperty->GetFName();
58 Объявляет — const UStruct* OwnerStruct = InProperty->GetOwnerStruct();
60 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVFoliageDistributorSettings, ParametricSettings))
62   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionParametricSettingsInputLabel)
65 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVFoliageDistributorSettings, HormoneBasedSettings))
67   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionHormoneBasedSettingsInputLabel)
72 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVFoliageDistributorSettings, VectorSettings) || OwnerStruct == FPVDistributionVectorParams::StaticStruct())
75   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionVectorSettingsInputLabel)
78 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVFoliageDistributorSettings, ConditionSettings) || OwnerStruct == FPVDistributionConditionParams::StaticStruct())
81   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionConditionSettingsInputLabel)
84 Возвращает true
```

<a id="sym-311995"></a>

## UPVFoliageDistributorSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 88 · function

```
TArray<FPCGPinProperties> UPVFoliageDistributorSettings::InputPinProperties() const
```

AST · строки 88–117

```
90 Объявляет — TArray<FPCGPinProperties> Properties = Super::InputPinProperties();
92 Объявляет — FPCGPinProperties& PhyllotaxyPin = Properties.Emplace_GetRef(PV::Pins::FoliageDistributorFoliageInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoFoliage::AsId()});
93 Вызывает PhyllotaxyPin.SetAllowMultipleConnections(false)
94 Вызывает PhyllotaxyPin.SetRequiredPin()
96 Объявляет — FPCGPinProperties& ParametricPin = Properties.Emplace_GetRef(PV::Pins::DistributionParametricSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionParametricSettings::AsId() });
97 Вызывает ParametricPin.SetAllowMultipleConnections(false)
98 Вызывает ParametricPin.SetAdvancedPin()
99 Записывает в ParametricPin.bAllowMultipleData значение false
101 Объявляет — FPCGPinProperties& HormoneBasedPin = Properties.Emplace_GetRef(PV::Pins::DistributionHormoneBasedSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionHormoneBasedSettings::AsId() });
102 Вызывает HormoneBasedPin.SetAllowMultipleConnections(false)
103 Вызывает HormoneBasedPin.SetAdvancedPin()
104 Записывает в HormoneBasedPin.bAllowMultipleData значение false
106 Объявляет — FPCGPinProperties& VectorPin = Properties.Emplace_GetRef(PV::Pins::DistributionVectorSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionVectorSettings::AsId() });
107 Вызывает VectorPin.SetAllowMultipleConnections(false)
108 Вызывает VectorPin.SetAdvancedPin()
109 Записывает в VectorPin.bAllowMultipleData значение false
111 Объявляет — FPCGPinProperties& ConditionsPin = Properties.Emplace_GetRef(PV::Pins::DistributionConditionSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionConditionSettings::AsId() });
112 Вызывает ConditionsPin.SetAllowMultipleConnections(false)
113 Вызывает ConditionsPin.SetAdvancedPin()
114 Записывает в ConditionsPin.bAllowMultipleData значение false
116 Возвращает Properties
```

<a id="sym-311996"></a>

## UPVFoliageDistributorSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 119 · function

```
FPCGDataTypeIdentifier UPVFoliageDistributorSettings::GetInputPinTypeIdentifier() const
```

AST · строки 119–122

```
121 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMesh::AsId() }
```

<a id="sym-311997"></a>

## UPVFoliageDistributorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 124 · function

```
FPCGDataTypeIdentifier UPVFoliageDistributorSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 124–127

```
126 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMesh::AsId() }
```

<a id="sym-311998"></a>

## UPVFoliageDistributorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 129 · function

```
FPCGElementPtr UPVFoliageDistributorSettings::CreateElement() const
```

AST · строки 129–132

```
131 Возвращает MakeShared<FPVFoliageDistributorElement>()
```

<a id="sym-311999"></a>

## FPVFoliageDistributorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.cpp, строка 134 · function

```
bool FPVFoliageDistributorElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 134–330

```
136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVFoliageDistributorElement::Execute)
138 Вызывает check(InContext)
140 Объявляет — const UPVFoliageDistributorSettings* Settings = InContext->GetInputSettings<UPVFoliageDistributorSettings>();
141 Вызывает check(Settings)
143 Объявляет — FPVDistributionParametricParams ParametricSettings = Settings->ParametricSettings;
144 Объявляет — FPVDistributionHormoneBasedParams HormoneBasedSettings = Settings->HormoneBasedSettings;
145 Объявляет — FPVDistributionVectorParams VectorSettings = Settings->VectorSettings;
146 Объявляет — FPVDistributionConditionParams ConditionSettings = Settings->ConditionSettings;
148 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionParametricSettingsInputLabel))
150   Если (const UPVDistributionParametricSettingsData* Data = Cast<UPVDistributionParametricSettingsData>(TaggedData.Data))
152     Записывает в ParametricSettings значение Data->Params
156 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionHormoneBasedSettingsInputLabel))
158   Если (const UPVDistributionHormoneBasedSettingsData* Data = Cast<UPVDistributionHormoneBasedSettingsData>(TaggedData.Data))
160     Записывает в HormoneBasedSettings значение Data->Params
164 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionVectorSettingsInputLabel))
166   Если (const UPVDistributionVectorSettingsData* Data = Cast<UPVDistributionVectorSettingsData>(TaggedData.Data))
168     Записывает в VectorSettings значение Data->Params
172 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionConditionSettingsInputLabel))
174   Если (const UPVDistributionConditionSettingsData* Data = Cast<UPVDistributionConditionSettingsData>(TaggedData.Data))
176     Записывает в ConditionSettings значение Data->Params
180 Объявляет — FManagedArrayCollection FoliageCollection;
182 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PV::Pins::FoliageDistributorFoliageInputLabel))
184   Если (const UPVFoliageData* FoliageData = Cast<UPVFoliageData>(Input.Data))
186     Записывает в FoliageCollection значение FoliageData->GetCollection()
190 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
192   Если (const UPVMeshData* InputData = Cast<UPVMeshData>(Input.Data))
194     Объявляет — FManagedArrayCollection Collection = InputData->GetCollection();
196     Объявляет — UPVMeshData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVMeshData>(InContext);
198     Если (Settings->Mode == EPVDistributionSettingsMode::HormoneBasedSettings)
200       Объявляет — const FHormoneSettings::FDistributionSettings DistributionSettings = { .EthyleneThreshold = HormoneBasedSettings.DistributionSettings.EthyleneThreshold, .InstanceSpacing = HormoneBasedSettings.DistributionSettings.InstanceSpacing, .InstanceSpacingRamp = &HormoneBasedSettings.DistributionSettings.InstanceSpacingRamp, .InstanceSpacingRampEffect = HormoneBasedSettings.DistributionSettings.InstanceSpacingRampEffect, .MaxPerBranch = HormoneBasedSettings.DistributionSettings.MaxPerBranch };
208       Объявляет — const FHormoneSettings::FScaleSettings ScaleSettings = { .BaseScale = HormoneBasedSettings.ScaleSettings.BaseScale, .BranchScaleImpact = HormoneBasedSettings.ScaleSettings.BranchScaleImpact, .MinScale = HormoneBasedSettings.ScaleSettings.MinScale, .MaxScale = HormoneBasedSettings.ScaleSettings.MaxScale, .RandomScaleMin = HormoneBasedSettings.ScaleSettings.RandomScaleMin, .RandomScaleMax = HormoneBasedSettings.ScaleSettings.RandomScaleMax, .ScaleRamp = &HormoneBasedSettings.ScaleSettings.ScaleRamp };
218       Объявляет — const FHormoneSettings::FAxilSettings AxilSettings = { .OverrideAxilAngle = HormoneBasedSettings.AngleSettings.OverrideAxilAngle, .AxilAngle = HormoneBasedSettings.AngleSettings.AxilAngle, .AxilAngleRamp = &HormoneBasedSettings.AngleSettings.AxilAngleRamp, .AxilAngleRampUpperValue = HormoneBasedSettings.AngleSettings.AxilAngleRampUpperValue, .AxilAngleRampEffect = HormoneBasedSettings.AngleSettings.AxilAngleRampEffect };
226       Объявляет — const FHormoneSettings::FPhyllotaxySettings PhyllotaxySettings = { .PhyllotaxyType = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyType, .PhyllotaxyFormation = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyFormation, .MinimumNodeBuds = HormoneBasedSettings.PhyllotaxySettings.MinimumNodeBuds, .MaximumNodeBuds = HormoneBasedSettings.PhyllotaxySettings.MaximumNodeBuds, .bSingleBudTip = HormoneBasedSettings.PhyllotaxySettings.bSingleBudTip, .PhyllotaxyAdditionalAngle = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyAdditionalAngle, .ResetPhyllotaxy = HormoneBasedSettings.PhyllotaxySettings.ResetPhyllotaxy, .PhyllotaxyOffset = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyOffset };
237       Вызывает PVE_PARAM_DEBUG_INIT(Settings, OutManagedArrayCollectionData)
239       Вызывает FPVFoliage::DistributeFoliageWithHormoneBasedSettings( Collection, FoliageCollection, DistributionSettings, ScaleSettings, AxilSettings, PhyllotaxySettings, VectorSettings, ConditionSettings, Settings->RandomSeed, Settings->ChainMaskDistance, Settings->TrunkOffset )
253       Вызывает PVE_PARAM_DEBUG_END()
255     Иначе
257       Объявляет — const FParametricSettings::FSpacingSettings SpacingSettings = { .BranchDensity = ParametricSettings.SpacingSettings.BranchDensity, .RelativeStart = ParametricSettings.SpacingSettings.RelativeStart, .RelativeEnd = ParametricSettings.SpacingSettings.RelativeEnd, .LimitStartGeneration = ParametricSettings.SpacingSettings.LimitStartGeneration, .StartGeneration = ParametricSettings.SpacingSettings.StartGeneration, .LimitEndGeneration = ParametricSettings.SpacingSettings.LimitEndGeneration, .EndGeneration = ParametricSettings.SpacingSettings.EndGeneration, .SpacingBasis = ParametricSettings.SpacingSettings.SpacingBasis == EPVDistributionBasis::Plant ? FParametricSettings::EDistributionBasis::Plant : FParametricSettings::EDistributionBasis::Branch, .SpacingRamp = &ParametricSettings.SpacingSettings.SpacingRamp };
271       Объявляет — const FParametricSettings::FPhyllotaxySettings PhyllotaxySettings = { .PhyllotaxyType = ParametricSettings.PhyllotaxySettings.PhyllotaxyType, .PhyllotaxyFormation = ParametricSettings.PhyllotaxySettings.PhyllotaxyFormation, .MinimumNodeBuds = ParametricSettings.PhyllotaxySettings.MinimumNodeBuds, .MaximumNodeBuds = ParametricSettings.PhyllotaxySettings.MaximumNodeBuds, .bSingleBudTip = ParametricSettings.PhyllotaxySettings.bSingleBudTip, .PhyllotaxyAdditionalAngle = ParametricSettings.PhyllotaxySettings.PhyllotaxyAdditionalAngle, .ResetPhyllotaxy = ParametricSettings.PhyllotaxySettings.ResetPhyllotaxy, .PhyllotaxyOffset = ParametricSettings.PhyllotaxySettings.PhyllotaxyOffset };
282       Объявляет — const FParametricSettings::FAngleSettings AngleSettings = { .Rotation = ParametricSettings.AngleSettings.Rotation, .AxilAngle = ParametricSettings.AngleSettings.AxilAngle, .RandomizeAxilAngleMinimum = ParametricSettings.AngleSettings.RandomizeAxilAngleMinimum, .RandomizeAxilAngleMaximum = ParametricSettings.AngleSettings.RandomizeAxilAngleMaximum, .AxilAngleRampBasis = ParametricSettings.AngleSettings.AxilAngleRampBasis == EPVDistributionBasis::Plant ? FParametricSettings::EDistributionBasis::Plant : FParametricSettings::EDistributionBasis::Branch, .AxilAngleRamp = &ParametricSettings.AngleSettings.AxilAngleRamp };
293       Объявляет — const FParametricSettings::FScaleSettings ScaleSettings = { .ScaleRampBasis = ParametricSettings.ScaleSettings.ScaleRampBasis == EPVDistributionBasis::Plant ? FParametricSettings::EDistributionBasis::Plant : FParametricSettings::EDistributionBasis::Branch, .BaseScale = ParametricSettings.ScaleSettings.BaseScale, .RandomizeScaleMinimum = ParametricSettings.ScaleSettings.RandomizeScaleMinimum, .RandomizeScaleMaximum = ParametricSettings.ScaleSettings.RandomizeScaleMaximum, .ScaleRamp = &ParametricSettings.ScaleSettings.ScaleRamp, .BranchScaleImpact = ParametricSettings.ScaleSettings.BranchScaleImpact };
304       Вызывает FPVFoliage::DistributeFoliageWithParametricSettings( Collection, FoliageCollection, SpacingSettings, PhyllotaxySettings, AngleSettings, ScaleSettings, VectorSettings, ConditionSettings, Settings->RandomSeed, Settings->ChainMaskDistance, Settings->TrunkOffset )
319     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(Collection))
320     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
322   Иначе
324     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
325     Возвращает true
329 Возвращает true
```

<a id="sym-312000"></a>

## UPVFoliageDistributorSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 20 · function

```
FName UPVFoliageDistributorSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("ProceduralVegetationFoliageDistributor"))
```

