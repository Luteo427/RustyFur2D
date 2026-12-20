# Записи 795001–796000

[По модулям](README.md) · [Предыдущий том](symbols-0795.md) · [Следующий том](symbols-0797.md)

<a id="sym-795001"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 602 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D12GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

AST · строки 602–607

```
604 Объявляет — const XrResult Result = FunctionPassthroughs.GetD3D12GraphicsRequirementsKHR(instance, systemId, graphicsRequirements);
605 Вызывает CaptureEncoder.EncodeGetD3D12GraphicsRequirementsKHR(Result, instance, systemId, graphicsRequirements)
606 Возвращает Result
```

<a id="sym-795002"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetOpenGLGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 612 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetOpenGLGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsOpenGLKHR * graphicsRequirements)
```

AST · строки 612–615

```
614 Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
```

<a id="sym-795003"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVulkanGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 620 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVulkanGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsVulkanKHR * graphicsRequirements)
```

AST · строки 620–623

```
622 Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
```

<a id="sym-795004"></a>

## UXRScribeDeveloperSettings::UXRScribeDeveloperSettings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeDeveloperSettings.cpp, строка 7 · function

```
UXRScribeDeveloperSettings::UXRScribeDeveloperSettings(const FObjectInitializer & Initializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(Initializer)
9 Пустое тело функции.
```

<a id="sym-795005"></a>

## UXRScribeDeveloperSettings::GetCategoryName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeDeveloperSettings.cpp, строка 12 · function

```
FName UXRScribeDeveloperSettings::GetCategoryName() const
```

AST · строки 12–15

```
14 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-795006"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXRScribePoseManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-795007"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedPathStrings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 34 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedPathStrings(const TMap<XrPath,FName> & PathStringMap)
```

Выполняет присваивание CapturedPaths из PathStringMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в CapturedPaths значение PathStringMap
```

<a id="sym-795008"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedWaitFrames

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 39 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedWaitFrames(const TArray<FOpenXRWaitFramePacket> & InWaitFrameHistory)
```

Выполняет присваивание WaitFrameHistory из InWaitFrameHistory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в WaitFrameHistory значение InWaitFrameHistory
```

<a id="sym-795009"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 44 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedReferenceSpaces(const TArray<FOpenXRCreateReferenceSpacePacket> & CreateReferenceSpacePackets)
```

Передаёт управление CapturedReferenceSpaces.Append с аргументами CreateReferenceSpacePackets. Сам вызов записан как отдельная инструкция.

AST · строки 44–49

```
46 Вызывает CapturedReferenceSpaces.Append(CreateReferenceSpacePackets)
```

<a id="sym-795010"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCapturedReferenceSpaceType

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 51 · function

```
XrReferenceSpaceType UE::XRScribe::FOpenXRActionPoseManager::GetCapturedReferenceSpaceType(XrSpace CapturedSpace)
```

AST · строки 51–66

```
53 Объявляет — XrReferenceSpaceType Result = XR_REFERENCE_SPACE_TYPE_MAX_ENUM;
55 Объявляет — FOpenXRCreateReferenceSpacePacket* MatchingInfo = CapturedReferenceSpaces.FindByPredicate([CapturedSpace](const FOpenXRCreateReferenceSpacePacket& CreateRefSpaceInfo) { return CreateRefSpaceInfo.Space == CapturedSpace; });
60 Если (MatchingInfo != nullptr)
62   Записывает в Result значение MatchingInfo->ReferenceSpaceCreateInfo.referenceSpaceType
65 Возвращает Result
```

<a id="sym-795011"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCapturedReferenceSpaceType::__anon5c2d2e040102

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 56 · function

```
UE::XRScribe::FOpenXRActionPoseManager::GetCapturedReferenceSpaceType::__anon5c2d2e040102(const FOpenXRCreateReferenceSpacePacket& CreateRefSpaceInfo)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [CapturedSpace]
57 Возвращает CreateRefSpaceInfo.Space == CapturedSpace
```

<a id="sym-795012"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 68 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActions(const TArray<FOpenXRCreateActionPacket> & CreateActionPackets)
```

AST · строки 68–74

```
70 Перебор — for (const FOpenXRCreateActionPacket& CreateAction : CreateActionPackets)
72   Вызывает CapturedActions.Add(CreateAction.Action, CreateAction)
```

<a id="sym-795013"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 76 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionSpaces(const TArray<FOpenXRCreateActionSpacePacket> & CreateActionSpacePackets)
```

Передаёт управление CapturedActionSpaces.Append с аргументами CreateActionSpacePackets. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает CapturedActionSpaces.Append(CreateActionSpacePackets)
```

<a id="sym-795014"></a>

## UE::XRScribe::FOpenXRActionPoseManager::VerifyCapturedActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 81 · function

```
bool UE::XRScribe::FOpenXRActionPoseManager::VerifyCapturedActionSpace(XrSpace CapturedSpace)
```

AST · строки 81–87

```
83 Возвращает CapturedActionSpaces.ContainsByPredicate([CapturedSpace](const FOpenXRCreateActionSpacePacket& CreateActionSpaceInfo) { return CreateActionSpaceInfo.Space == CapturedSpace; })
```

<a id="sym-795015"></a>

## UE::XRScribe::FOpenXRActionPoseManager::VerifyCapturedActionSpace::__anon5c2d2e040202

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 84 · function

```
UE::XRScribe::FOpenXRActionPoseManager::VerifyCapturedActionSpace::__anon5c2d2e040202(const FOpenXRCreateActionSpacePacket& CreateActionSpaceInfo)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [CapturedSpace]
85 Возвращает CreateActionSpaceInfo.Space == CapturedSpace
```

<a id="sym-795016"></a>

## UE::XRScribe::FOpenXRActionPoseManager::FilterSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 89 · function

```
bool UE::XRScribe::FOpenXRActionPoseManager::FilterSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & RawHistory,TArray<FOpenXRLocateSpacePacket> & FilteredHistory)
```

AST · строки 89–128

```
91 Объявляет — XrSpace CapturedBaseSpace = RawHistory[0].BaseSpace;
92 Объявляет — XrReferenceSpaceType BaseRefSpaceType = GetCapturedReferenceSpaceType(CapturedBaseSpace);
94 Если (BaseRefSpaceType != XR_REFERENCE_SPACE_TYPE_STAGE)
96   Вызывает UE_LOGF(LogXRScribePoseManager, Warning, "Unable to process space history with non-stage base space")
97   Возвращает false
105 Записывает в FilteredHistory значение RawHistory
106 Вызывает FilteredHistory.Sort([](const FOpenXRLocateSpacePacket& A, const FOpenXRLocateSpacePacket& B) { return A.Time < B.Time; })
113 Объявляет — int32 InsertIndex = 0;
114 Цикл — for (int32 LocationIndex = 0; LocationIndex < FilteredHistory.Num() - 1; LocationIndex++)
116   Если (FilteredHistory[LocationIndex].Time != FilteredHistory[LocationIndex + 1].Time)
118     Записывает в FilteredHistory[InsertIndex++] значение FilteredHistory[LocationIndex]
121 Записывает в FilteredHistory[InsertIndex++] значение FilteredHistory.Last()
123 Вызывает FilteredHistory.SetNumUninitialized(InsertIndex)
127 Возвращает true
```

<a id="sym-795017"></a>

## UE::XRScribe::FOpenXRActionPoseManager::FilterSpaceHistory::__anon5c2d2e040302

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 107 · function

```
UE::XRScribe::FOpenXRActionPoseManager::FilterSpaceHistory::__anon5c2d2e040302(const FOpenXRLocateSpacePacket& A, const FOpenXRLocateSpacePacket& B)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает A.Time < B.Time
```

<a id="sym-795018"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SliceFilteredSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 130 · function

```
TArray<FOpenXRLocateSpacePacket> UE::XRScribe::FOpenXRActionPoseManager::SliceFilteredSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & FilteredHistory)
```

AST · строки 130–169

```
132 Объявляет — TArray<FOpenXRLocateSpacePacket> SlicedHistory;
134 Если (XRScribePoseReplayMode == EXRScribePoseReplayMode::TimeMatched)
136   Вызывает SlicedHistory.Reserve(CapturedSliceCount)
138   Объявляет — FOpenXRLocateSpacePacket PropogatedLocationPacket = FilteredHistory.Top();
139   Записывает в PropogatedLocationPacket.Location.locationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
140   Записывает в PropogatedLocationPacket.Location.pose.orientation значение ToXrQuat(FQuat::Identity)
141   Записывает в PropogatedLocationPacket.Location.pose.position значение ToXrVector(FVector::ZeroVector)
143   Объявляет — int64 HistoryIndex = 0;
144   Цикл — for (int64 SliceIndex = 0; SliceIndex < CapturedSliceCount; SliceIndex++)
146     Записывает в PropogatedLocationPacket.Time значение CapturedRangeStart + (SliceIndex * 8333333)
152     Если (HistoryIndex < FilteredHistory.Num() && FilteredHistory[HistoryIndex].Time <= PropogatedLocationPacket.Time)
155       Записывает в PropogatedLocationPacket.Location значение FilteredHistory[HistoryIndex].Location
156       Операция — HistoryIndex++
159     Вызывает SlicedHistory.Add(PropogatedLocationPacket)
162 Иначе
164   Вызывает check(XRScribePoseReplayMode == EXRScribePoseReplayMode::Immediate)
165   Записывает в SlicedHistory значение FilteredHistory
168 Возвращает SlicedHistory
```

<a id="sym-795019"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedReferenceSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 171 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedReferenceSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & SpaceHistory)
```

AST · строки 171–189

```
173 Объявляет — const XrSpace CapturedLocatedSpace = SpaceHistory[0].Space;
174 Объявляет — const XrReferenceSpaceType RefSpaceType = GetCapturedReferenceSpaceType(CapturedLocatedSpace);
176 Если (RefSpaceType != XR_REFERENCE_SPACE_TYPE_VIEW)
178   Вызывает UE_LOGF(LogXRScribePoseManager, Warning, "Unable to process space history for non-view reference spaces")
179   Завершает вызов без значения
182 Объявляет — TArray<FOpenXRLocateSpacePacket> FilteredSpaceHistory;
183 Если (FilterSpaceHistory(SpaceHistory, FilteredSpaceHistory))
185   Объявляет — TArray<FOpenXRLocateSpacePacket> SlicedHistory = SliceFilteredSpaceHistory(FilteredSpaceHistory);
187   Вызывает ReferencePoseHistories.Add(XR_REFERENCE_SPACE_TYPE_VIEW, MoveTemp(SlicedHistory))
```

<a id="sym-795020"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedActionSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 191 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedActionSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & SpaceHistory)
```

AST · строки 191–216

```
193 Объявляет — const XrSpace LocatedSpace = SpaceHistory[0].Space;
195 Объявляет — FOpenXRCreateActionSpacePacket* MatchingInfo = CapturedActionSpaces.FindByPredicate([LocatedSpace](const FOpenXRCreateActionSpacePacket& CreateActionSpaceInfo) { return CreateActionSpaceInfo.Space == LocatedSpace; });
200 Вызывает check(MatchingInfo)
202 Объявляет — const FOpenXRCreateActionPacket& CreateAction = CapturedActions[MatchingInfo->ActionSpaceCreateInfo.action];
204 Вызывает check(CreateAction.ActionType == XR_ACTION_TYPE_POSE_INPUT)
206 Объявляет — TArray<FOpenXRLocateSpacePacket> FilteredSpaceHistory;
207 Если (FilterSpaceHistory(SpaceHistory, FilteredSpaceHistory))
209   Объявляет — const FName FetchedActionName(CreateAction.ActionName.GetData());
211   Объявляет — TArray<FOpenXRLocateSpacePacket> SlicedHistory = SliceFilteredSpaceHistory(FilteredSpaceHistory);
212   Вызывает ActionPoseHistories.Add(FetchedActionName, MoveTemp(SlicedHistory))
```

<a id="sym-795021"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedActionSpaceHistory::__anon5c2d2e040402

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 196 · function

```
UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedActionSpaceHistory::__anon5c2d2e040402(const FOpenXRCreateActionSpacePacket& CreateActionSpaceInfo)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [LocatedSpace]
197 Возвращает CreateActionSpaceInfo.Space == LocatedSpace
```

<a id="sym-795022"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedSpaceHistories

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 218 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedSpaceHistories(const TMap<XrSpace,TArray<FOpenXRLocateSpacePacket>> & SpaceHistories)
```

Выполняет присваивание CapturedRawSpaceHistories из SpaceHistories. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в CapturedRawSpaceHistories значение SpaceHistories
```

<a id="sym-795023"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionStates

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 223 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionStates(const TArray<FOpenXRSyncActionsPacket> & SyncActionsPackets,const TMap<XrAction,TArray<FOpenXRGetActionStateBooleanPacket>> & BooleanActionStates,const TMap<XrAction,TArray<FOpenXRGetActionStateFloatPacket>> & FloatActionStates,const TMap<XrAction,TArray<FOpenXRGetActionStateVector2fPacket>> & VectorActionStates,const TMap<XrAction,TArray<FOpenXRGetActionStatePosePacket>> & PoseActionStates)
```

AST · строки 223–235

```
231 Записывает в CapturedRawBooleanActionStates значение BooleanActionStates
232 Записывает в CapturedRawFloatActionStates значение FloatActionStates
233 Записывает в CapturedRawVectorActionStates значение VectorActionStates
234 Записывает в CapturedRawPoseActionStates значение PoseActionStates
```

<a id="sym-795024"></a>

## UE::XRScribe::FOpenXRActionPoseManager::CalculateCapturedTimeRange

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 237 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::CalculateCapturedTimeRange()
```

AST · строки 237–297

```
241 Объявляет — XrTime WaitFrameStart = WaitFrameHistory[0].FrameState.predictedDisplayTime;
242 Объявляет — XrTime WaitFrameEnd = WaitFrameHistory.Last().FrameState.predictedDisplayTime;
244 Объявляет — XrTime EarliestActionTime = INT64_MAX;
245 Объявляет — XrTime LatestActionTime = 0;
247 Перебор — for (const auto& ActionStateHistory : CapturedRawBooleanActionStates)
249   Объявляет — uint32 NumActive = 0;
250   Перебор — for (const FOpenXRGetActionStateBooleanPacket& BooleanActionState : ActionStateHistory.Value)
252     Если (BooleanActionState.BooleanState.isActive && BooleanActionState.BooleanState.changedSinceLastSync)
254       Записывает в EarliestActionTime значение FMath::Min(EarliestActionTime, BooleanActionState.BooleanState.lastChangeTime)
255       Записывает в LatestActionTime значение FMath::Max(LatestActionTime, BooleanActionState.BooleanState.lastChangeTime)
256       Операция — NumActive++
259   Вызывает UE_LOGF(LogXRScribePoseManager, Verbose, "Bool action %p - active count: %d / %d", ActionStateHistory.Key, NumActive, ActionStateHistory.Value.Num())
261 Перебор — for (const auto& ActionStateHistory : CapturedRawFloatActionStates)
263   Объявляет — uint32 NumActive = 0;
264   Перебор — for (const FOpenXRGetActionStateFloatPacket& FloatActionState : ActionStateHistory.Value)
266     Если (FloatActionState.FloatState.isActive && FloatActionState.FloatState.changedSinceLastSync)
268       Записывает в EarliestActionTime значение FMath::Min(EarliestActionTime, FloatActionState.FloatState.lastChangeTime)
269       Записывает в LatestActionTime значение FMath::Max(LatestActionTime, FloatActionState.FloatState.lastChangeTime)
270       Операция — NumActive++
273   Вызывает UE_LOGF(LogXRScribePoseManager, Verbose, "Float action %p - active count: %d / %d", ActionStateHistory.Key, NumActive, ActionStateHistory.Value.Num())
275 Перебор — for (const auto& ActionStateHistory : CapturedRawVectorActionStates)
277   Объявляет — uint32 NumActive = 0;
278   Перебор — for (const FOpenXRGetActionStateVector2fPacket& VectorActionState : ActionStateHistory.Value)
280     Если (VectorActionState.Vector2fState.isActive && VectorActionState.Vector2fState.changedSinceLastSync)
282       Записывает в EarliestActionTime значение FMath::Min(EarliestActionTime, VectorActionState.Vector2fState.lastChangeTime)
283       Записывает в LatestActionTime значение FMath::Max(LatestActionTime, VectorActionState.Vector2fState.lastChangeTime)
284       Операция — NumActive++
287   Вызывает UE_LOGF(LogXRScribePoseManager, Verbose, "Vector2F action %p - active count: %d / %d", ActionStateHistory.Key, NumActive, ActionStateHistory.Value.Num())
290 Записывает в CapturedRangeStart значение FMath::Min(EarliestActionTime, WaitFrameStart)
291 Записывает в CapturedRangeEnd значение FMath::Max(LatestActionTime, WaitFrameEnd)
293 Объявляет — const XrTime ConstrainedEarliestTime = (ConstrainActionTime >= 0) ? (WaitFrameStart - (WaitFrameHistory[0].FrameState.predictedDisplayPeriod * ConstrainActionTime)) : 0;
296 Записывает в CapturedRangeStart значение FMath::Max(CapturedRangeStart, ConstrainedEarliestTime)
```

<a id="sym-795025"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedHistories

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 299 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedHistories()
```

AST · строки 299–631

```
301 Вызывает CalculateCapturedTimeRange()
305 Записывает в CapturedSliceCount значение ((CapturedRangeEnd - CapturedRangeStart) / 8333333) + 1
307 Перебор — for (const auto& SpaceHistoryTuple : CapturedRawSpaceHistories)
309   Объявляет — const TArray<FOpenXRLocateSpacePacket>& SpaceHistory = SpaceHistoryTuple.Value;
310   Если (SpaceHistory.Num() == 0)
312     Переходит к следующей итерации — continue;
315   Объявляет — const XrSpace CapturedLocatedSpace = SpaceHistoryTuple.Key;
316   Вызывает check(CapturedLocatedSpace == SpaceHistory[0].Space)
318   Объявляет — const XrReferenceSpaceType RefSpaceType = GetCapturedReferenceSpaceType(CapturedLocatedSpace);
319   Если (RefSpaceType != XR_REFERENCE_SPACE_TYPE_MAX_ENUM)
321     Вызывает ProcessCapturedReferenceSpaceHistory(SpaceHistory)
323   Иначе
323     Если (VerifyCapturedActionSpace(CapturedLocatedSpace))
325       Вызывает ProcessCapturedActionSpaceHistory(SpaceHistory)
327     Иначе
329       Вызывает UE_LOGF(LogXRScribePoseManager, Warning, "Unable to process space history for captured space: %p", reinterpret_cast<const void*>(CapturedLocatedSpace))
344 Перебор — for (const auto& BooleanActionStateList : CapturedRawBooleanActionStates)
346   Объявляет — FBooleanActionStateHistory ProcessedBooleanStateHistory;
347   Вызывает ProcessedBooleanStateHistory.StateValues.Reserve(CapturedSliceCount)
354   Объявляет — TArray<FOpenXRGetActionStateBooleanPacket> ActiveBooleanStateList;
355   Вызывает ActiveBooleanStateList.Reserve(BooleanActionStateList.Value.Num())
358   Перебор — for (const FOpenXRGetActionStateBooleanPacket& Packet : BooleanActionStateList.Value)
360     Если (Packet.BooleanState.isActive == XR_TRUE && Packet.BooleanState.changedSinceLastSync && Packet.BooleanState.lastChangeTime >= CapturedRangeStart)
364       Вызывает ActiveBooleanStateList.Add(Packet)
365       Если (Packet.GetInfoBoolean.subactionPath != XR_NULL_PATH)
367         Вызывает ProcessedBooleanStateHistory.ValidSubpaths.Add(CapturedPaths[Packet.GetInfoBoolean.subactionPath])
372   Если (ActiveBooleanStateList.IsEmpty())
374     Переходит к следующей итерации — continue;
378   Объявляет — TArray<FOpenXRGetActionStateBooleanPacket> CompressedActiveBooleanStateList;
379   Вызывает CompressedActiveBooleanStateList.Reserve(ActiveBooleanStateList.Num())
380   Вызывает CompressedActiveBooleanStateList.Add(ActiveBooleanStateList[0])
381   Перебор — for (const FOpenXRGetActionStateBooleanPacket& Packet : ActiveBooleanStateList)
383     Если (Packet.BooleanState.lastChangeTime != CompressedActiveBooleanStateList.Last().BooleanState.lastChangeTime)
385       Вызывает CompressedActiveBooleanStateList.Add(Packet)
390   Объявляет — int64 SliceIndex = 0;
392   Цикл с условием — while (SliceIndex < CapturedSliceCount)
394     Объявляет — const XrTime SliceTime = CapturedRangeStart + (SliceIndex * 8333333);
396     Если (SliceTime >= CompressedActiveBooleanStateList[0].BooleanState.lastChangeTime)
398       Выходит из ближайшего цикла или switch — break;
401     Вызывает ProcessedBooleanStateHistory.StateValues.Add(FBooleanActionState())
403     Операция — SliceIndex++
407   Объявляет — int64 HistoryIndex = 0;
409   Цикл с условием — while ((SliceIndex < CapturedSliceCount) && (HistoryIndex < CompressedActiveBooleanStateList.Num()))
412     Объявляет — const XrTime SliceTime = CapturedRangeStart + (SliceIndex * 8333333);
414     Если (SliceTime >= CompressedActiveBooleanStateList[HistoryIndex].BooleanState.lastChangeTime)
416       Объявляет — FBooleanActionState StateEntry;
417       Записывает в StateEntry.Active значение XR_TRUE
418       Записывает в StateEntry.State значение CompressedActiveBooleanStateList[HistoryIndex].BooleanState.currentState
419       Вызывает ProcessedBooleanStateHistory.StateValues.Add(StateEntry)
421       Операция — HistoryIndex++
423     Иначе
427       Объявляет — FBooleanActionState PrevState = ProcessedBooleanStateHistory.StateValues.Last();
428       Вызывает ProcessedBooleanStateHistory.StateValues.Add(PrevState)
431     Операция — SliceIndex++
435   Цикл с условием — while (SliceIndex < CapturedSliceCount)
437     Объявляет — FBooleanActionState PrevState = ProcessedBooleanStateHistory.StateValues.Last();
438     Вызывает ProcessedBooleanStateHistory.StateValues.Add(PrevState)
439     Операция — SliceIndex++
447   Объявляет — const FOpenXRCreateActionPacket& CreateActionPacket = CapturedActions[BooleanActionStateList.Key];
448   Объявляет — const FName ActionName(CreateActionPacket.ActionName.GetData());
449   Вызывает BooleanProcessedHistories.Add(ActionName, ProcessedBooleanStateHistory)
452 Перебор — for (const auto& FloatActionStateList : CapturedRawFloatActionStates)
454   Объявляет — FFloatActionStateHistory ProcessedFloatStateHistory;
455   Вызывает ProcessedFloatStateHistory.StateValues.Reserve(CapturedSliceCount)
457   Объявляет — TArray<FOpenXRGetActionStateFloatPacket> ActiveFloatStateList;
458   Вызывает ActiveFloatStateList.Reserve(FloatActionStateList.Value.Num())
460   Перебор — for (const FOpenXRGetActionStateFloatPacket& Packet : FloatActionStateList.Value)
462     Если (Packet.FloatState.isActive == XR_TRUE && Packet.FloatState.changedSinceLastSync && Packet.FloatState.lastChangeTime >= CapturedRangeStart)
466       Вызывает ActiveFloatStateList.Add(Packet)
467       Если (Packet.GetInfoFloat.subactionPath != XR_NULL_PATH)
469         Вызывает ProcessedFloatStateHistory.ValidSubpaths.Add(CapturedPaths[Packet.GetInfoFloat.subactionPath])
474   Если (ActiveFloatStateList.IsEmpty())
476     Переходит к следующей итерации — continue;
479   Объявляет — TArray<FOpenXRGetActionStateFloatPacket> CompressedActiveFloatStateList;
480   Вызывает CompressedActiveFloatStateList.Reserve(ActiveFloatStateList.Num())
481   Вызывает CompressedActiveFloatStateList.Add(ActiveFloatStateList[0])
482   Перебор — for (const FOpenXRGetActionStateFloatPacket& Packet : ActiveFloatStateList)
484     Если (Packet.FloatState.lastChangeTime != CompressedActiveFloatStateList.Last().FloatState.lastChangeTime)
486       Вызывает CompressedActiveFloatStateList.Add(Packet)
490   Объявляет — int64 SliceIndex = 0;
492   Цикл с условием — while (SliceIndex < CapturedSliceCount)
494     Объявляет — const XrTime SliceTime = CapturedRangeStart + (SliceIndex * 8333333);
495     Если (SliceTime >= CompressedActiveFloatStateList[0].FloatState.lastChangeTime)
497       Выходит из ближайшего цикла или switch — break;
499     Вызывает ProcessedFloatStateHistory.StateValues.Add(FFloatActionState())
500     Операция — SliceIndex++
503   Объявляет — int64 HistoryIndex = 0;
505   Цикл с условием — while ((SliceIndex < CapturedSliceCount) && (HistoryIndex < CompressedActiveFloatStateList.Num()))
508     Объявляет — FFloatActionState StateEntry;
509     Объявляет — const XrTime SliceTime = CapturedRangeStart + (SliceIndex * 8333333);
510     Если (SliceTime >= CompressedActiveFloatStateList[HistoryIndex].FloatState.lastChangeTime)
512       Записывает в StateEntry.Active значение XR_TRUE
513       Записывает в StateEntry.State значение CompressedActiveFloatStateList[HistoryIndex].FloatState.currentState
514       Операция — HistoryIndex++
516     Иначе
520       Записывает в StateEntry значение ProcessedFloatStateHistory.StateValues.Last()
522     Вызывает ProcessedFloatStateHistory.StateValues.Add(StateEntry)
523     Операция — SliceIndex++
526   Цикл с условием — while (SliceIndex < CapturedSliceCount)
528     Объявляет — FFloatActionState PrevState = ProcessedFloatStateHistory.StateValues.Last();
529     Вызывает ProcessedFloatStateHistory.StateValues.Add(PrevState)
530     Операция — SliceIndex++
537   Объявляет — const FOpenXRCreateActionPacket& CreateActionPacket = CapturedActions[FloatActionStateList.Key];
538   Объявляет — const FName ActionName(CreateActionPacket.ActionName.GetData());
539   Вызывает FloatProcessedHistories.Add(ActionName, ProcessedFloatStateHistory)
542 Перебор — for (const auto& VectorActionStateList : CapturedRawVectorActionStates)
544   Объявляет — FVector2fActionStateHistory ProcessedVector2fStateHistory;
545   Вызывает ProcessedVector2fStateHistory.StateValues.Reserve(CapturedSliceCount)
547   Объявляет — TArray<FOpenXRGetActionStateVector2fPacket> ActiveVector2fStateList;
548   Вызывает ActiveVector2fStateList.Reserve(VectorActionStateList.Value.Num())
550   Перебор — for (const FOpenXRGetActionStateVector2fPacket& Packet : VectorActionStateList.Value)
552     Если (Packet.Vector2fState.isActive == XR_TRUE && Packet.Vector2fState.changedSinceLastSync && Packet.Vector2fState.lastChangeTime >= CapturedRangeStart)
556       Вызывает ActiveVector2fStateList.Add(Packet)
557       Если (Packet.GetInfoVector2f.subactionPath != XR_NULL_PATH)
559         Вызывает ProcessedVector2fStateHistory.ValidSubpaths.Add(CapturedPaths[Packet.GetInfoVector2f.subactionPath])
564   Если (ActiveVector2fStateList.IsEmpty())
566     Переходит к следующей итерации — continue;
569   Объявляет — TArray<FOpenXRGetActionStateVector2fPacket> CompressedActiveVector2fStateList;
570   Вызывает CompressedActiveVector2fStateList.Reserve(ActiveVector2fStateList.Num())
571   Вызывает CompressedActiveVector2fStateList.Add(ActiveVector2fStateList[0])
572   Перебор — for (const FOpenXRGetActionStateVector2fPacket& Packet : ActiveVector2fStateList)
574     Если (Packet.Vector2fState.lastChangeTime != CompressedActiveVector2fStateList.Last().Vector2fState.lastChangeTime)
576       Вызывает CompressedActiveVector2fStateList.Add(Packet)
580   Объявляет — int64 SliceIndex = 0;
582   Цикл с условием — while (SliceIndex < CapturedSliceCount)
584     Объявляет — const XrTime SliceTime = CapturedRangeStart + (SliceIndex * 8333333);
585     Если (SliceTime >= CompressedActiveVector2fStateList[0].Vector2fState.lastChangeTime)
587       Выходит из ближайшего цикла или switch — break;
589     Вызывает ProcessedVector2fStateHistory.StateValues.Add(FVector2fActionState())
590     Операция — SliceIndex++
593   Объявляет — int64 HistoryIndex = 0;
595   Цикл с условием — while ((SliceIndex < CapturedSliceCount) && (HistoryIndex < CompressedActiveVector2fStateList.Num()))
598     Объявляет — FVector2fActionState StateEntry;
599     Объявляет — const XrTime SliceTime = CapturedRangeStart + (SliceIndex * 8333333);
600     Если (SliceTime >= CompressedActiveVector2fStateList[HistoryIndex].Vector2fState.lastChangeTime)
602       Записывает в StateEntry.Active значение XR_TRUE
603       Записывает в StateEntry.State значение CompressedActiveVector2fStateList[HistoryIndex].Vector2fState.currentState
604       Операция — HistoryIndex++
606     Иначе
610       Записывает в StateEntry значение ProcessedVector2fStateHistory.StateValues.Last()
612     Вызывает ProcessedVector2fStateHistory.StateValues.Add(StateEntry)
613     Операция — SliceIndex++
616   Цикл с условием — while (SliceIndex < CapturedSliceCount)
618     Объявляет — FVector2fActionState PrevState = ProcessedVector2fStateHistory.StateValues.Last();
619     Вызывает ProcessedVector2fStateHistory.StateValues.Add(PrevState)
620     Операция — SliceIndex++
627   Объявляет — const FOpenXRCreateActionPacket& CreateActionPacket = CapturedActions[VectorActionStateList.Key];
628   Объявляет — const FName ActionName(CreateActionPacket.ActionName.GetData());
629   Вызывает Vector2fProcessedHistories.Add(ActionName, ProcessedVector2fStateHistory)
```

<a id="sym-795026"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 633 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedPath(FName PathString,XrPath Path)
```

Передаёт управление EmulatedPaths.Add с аргументами Path, PathString. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает EmulatedPaths.Add(Path, PathString)
```

<a id="sym-795027"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 638 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedAction(FName ActionName,XrAction Action,XrActionType ActionType)
```

AST · строки 638–679

```
640 Вызывает EmulatedActionNames.Add(Action, ActionName)
642 Если (ActionType == XR_ACTION_TYPE_BOOLEAN_INPUT)
644   Объявляет — XrActionStateBoolean InitialEmulatedState{};
645   Записывает в InitialEmulatedState.type значение XR_TYPE_ACTION_STATE_BOOLEAN
646   Записывает в InitialEmulatedState.currentState значение XR_FALSE
647   Записывает в InitialEmulatedState.changedSinceLastSync значение XR_FALSE
648   Записывает в InitialEmulatedState.lastChangeTime значение INT64_MAX
649   Записывает в InitialEmulatedState.isActive значение XR_FALSE
651   Вызывает SetCachedEmulatedBooleanState(ActionName, InitialEmulatedState)
653 Иначе
653   Если (ActionType == XR_ACTION_TYPE_FLOAT_INPUT)
655     Объявляет — XrActionStateFloat InitialEmulatedState{};
656     Записывает в InitialEmulatedState.type значение XR_TYPE_ACTION_STATE_FLOAT
657     Записывает в InitialEmulatedState.currentState значение 0.0f
658     Записывает в InitialEmulatedState.changedSinceLastSync значение XR_FALSE
659     Записывает в InitialEmulatedState.lastChangeTime значение INT64_MAX
660     Записывает в InitialEmulatedState.isActive значение XR_FALSE
662     Вызывает SetCachedEmulatedFloatState(ActionName, InitialEmulatedState)
664   Иначе
664     Если (ActionType == XR_ACTION_TYPE_VECTOR2F_INPUT)
666       Объявляет — XrActionStateVector2f InitialEmulatedState{};
667       Записывает в InitialEmulatedState.type значение XR_TYPE_ACTION_STATE_VECTOR2F
668       Записывает в InitialEmulatedState.currentState значение { 0.0f, 0.0f }
669       Записывает в InitialEmulatedState.changedSinceLastSync значение XR_FALSE
670       Записывает в InitialEmulatedState.lastChangeTime значение INT64_MAX
671       Записывает в InitialEmulatedState.isActive значение XR_FALSE
673       Вызывает SetCachedEmulatedVector2fState(ActionName, InitialEmulatedState)
675     Иначе
```

<a id="sym-795028"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 681 · function

```
FName UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionName(XrAction Action)
```

AST · строки 681–688

```
683 Если (EmulatedActionNames.Contains(Action))
685   Возвращает EmulatedActionNames[Action]
687 Возвращает FName()
```

<a id="sym-795029"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GenerateReplaySliceIndexFromTime

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 690 · function

```
int64 UE::XRScribe::FOpenXRActionPoseManager::GenerateReplaySliceIndexFromTime(XrTime EmulatedTime)
```

AST · строки 690–698

```
692 Объявляет — const XrTime TimeOffsetFromSessionStart = EmulatedTime - EmulatedBaseTime;
693 Объявляет — const int64 SliceOffset = TimeOffsetFromSessionStart / 8333333;
697 Возвращает FMath::Min(SliceOffset, CapturedSliceCount - 1)
```

<a id="sym-795030"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ValidateSubpath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 700 · function

```
bool UE::XRScribe::FOpenXRActionPoseManager::ValidateSubpath(const TSet<FName> & ValidSubpaths,XrPath ActionSubPath)
```

AST · строки 700–717

```
702 Объявляет — bool bSubpathValid = true;
703 Если (ActionSubPath != XR_NULL_PATH)
705   Если (EmulatedPaths.Contains(ActionSubPath))
707     Объявляет — const FName SubactionPathName = EmulatedPaths[ActionSubPath];
708     Записывает в bSubpathValid значение ValidSubpaths.Contains(SubactionPathName)
710   Иначе
712     Записывает в bSubpathValid значение false
713     Вызывает UE_LOGF(LogXRScribePoseManager, Warning, "Unknown emulated path (%lld) to check against action subpaths", ActionSubPath)
716 Возвращает bSubpathValid
```

<a id="sym-795031"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedBooleanState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 719 · function

```
const XrActionStateBoolean UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedBooleanState(FName ActionName)
```

AST · строки 719–727

```
721 Если (CachedEmulatedBooleanStates.Contains(ActionName))
723   Возвращает CachedEmulatedBooleanStates[ActionName]
726 Возвращает XrActionStateBoolean({})
```

<a id="sym-795032"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedBooleanState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 729 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedBooleanState(FName ActionName,const XrActionStateBoolean & EmulatedState)
```

Передаёт управление CachedEmulatedBooleanStates.Add с аргументами ActionName, EmulatedState. Сам вызов записан как отдельная инструкция.

AST · строки 729–732

```
731 Вызывает CachedEmulatedBooleanStates.Add(ActionName, EmulatedState)
```

<a id="sym-795033"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedFloatState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 734 · function

```
const XrActionStateFloat UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedFloatState(FName ActionName)
```

AST · строки 734–742

```
736 Если (CachedEmulatedFloatStates.Contains(ActionName))
738   Возвращает CachedEmulatedFloatStates[ActionName]
741 Возвращает XrActionStateFloat({})
```

<a id="sym-795034"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedFloatState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 744 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedFloatState(FName ActionName,const XrActionStateFloat & EmulatedState)
```

Передаёт управление CachedEmulatedFloatStates.Add с аргументами ActionName, EmulatedState. Сам вызов записан как отдельная инструкция.

AST · строки 744–747

```
746 Вызывает CachedEmulatedFloatStates.Add(ActionName, EmulatedState)
```

<a id="sym-795035"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedVector2fState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 749 · function

```
const XrActionStateVector2f UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedVector2fState(FName ActionName)
```

AST · строки 749–757

```
751 Если (CachedEmulatedVector2fStates.Contains(ActionName))
753   Возвращает CachedEmulatedVector2fStates[ActionName]
756 Возвращает XrActionStateVector2f({})
```

<a id="sym-795036"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedVector2fState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 759 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedVector2fState(FName ActionName,const XrActionStateVector2f & EmulatedState)
```

Передаёт управление CachedEmulatedVector2fStates.Add с аргументами ActionName, EmulatedState. Сам вызов записан как отдельная инструкция.

AST · строки 759–762

```
761 Вызывает CachedEmulatedVector2fStates.Add(ActionName, EmulatedState)
```

<a id="sym-795037"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 765 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedReferenceSpace(const XrReferenceSpaceCreateInfo & CreateInfo,XrSpace SpaceHandle)
```

AST · строки 765–769

```
767 Вызывает check(!EmulatedReferenceSpaceTypeMap.Contains(SpaceHandle))
768 Вызывает EmulatedReferenceSpaceTypeMap.Add(SpaceHandle, CreateInfo.referenceSpaceType)
```

<a id="sym-795038"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 771 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedActionSpace(TStaticArray<ANSICHAR,XR_MAX_ACTION_NAME_SIZE> & ActionName,const XrActionSpaceCreateInfo & SpaceCreateInfo,XrSpace SpaceHandle)
```

AST · строки 771–777

```
773 Вызывает check(!EmulatedActionSpaceNameMap.Contains(SpaceHandle))
775 Объявляет — const FName EmulatedActionName(ActionName.GetData());
776 Вызывает EmulatedActionSpaceNameMap.Add(SpaceHandle, EmulatedActionName)
```

<a id="sym-795039"></a>

## UE::XRScribe::FOpenXRActionPoseManager::AddEmulatedFrameTime

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 779 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::AddEmulatedFrameTime(XrTime Time,int32 FrameNum)
```

AST · строки 779–791

```
785 Объявляет — const int32 HistoryIndex = FrameNum % PoseHistorySize;
786 Записывает в FrameTimeHistory[HistoryIndex] значение FrameTimeHistoryEntry({ Time , FrameNum })
788 Записывает в LastInsertedFrameIndex значение HistoryIndex
790 Записывает в EmulatedBaseTime значение FMath::Min(EmulatedBaseTime, Time)
```

<a id="sym-795040"></a>

## UE::XRScribe::FOpenXRActionPoseManager::DoesActionContainPoseHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 793 · function

```
bool UE::XRScribe::FOpenXRActionPoseManager::DoesActionContainPoseHistory(TStaticArray<ANSICHAR,XR_MAX_ACTION_NAME_SIZE> & ActionName)
```

AST · строки 793–796

```
795 Возвращает ActionPoseHistories.Contains(ActionName.GetData())
```

<a id="sym-795041"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedPoseForTime

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 798 · function

```
XrSpaceLocation UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedPoseForTime(XrSpace LocatingSpace,XrSpace BaseSpace,XrTime Time)
```

AST · строки 798–863

```
800 Объявляет — XrSpaceLocation DummyLocation;
801 Записывает в DummyLocation.locationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
802 Записывает в DummyLocation.pose.orientation значение ToXrQuat(FQuat::Identity)
803 Записывает в DummyLocation.pose.position значение ToXrVector(FVector::ZeroVector)
806 Если (!EmulatedReferenceSpaceTypeMap.Contains(BaseSpace) || EmulatedReferenceSpaceTypeMap[BaseSpace] != XR_REFERENCE_SPACE_TYPE_STAGE)
809   Возвращает DummyLocation
812 Объявляет — int32 PoseIndex = 0;
813 Если (XRScribePoseReplayMode == EXRScribePoseReplayMode::TimeMatched)
815   Записывает в PoseIndex значение GenerateReplaySliceIndexFromTime(Time)
817 Иначе
819   Вызывает check(XRScribePoseReplayMode == EXRScribePoseReplayMode::Immediate)
821   Объявляет — int32 SearchIndex = LastInsertedFrameIndex;
822   Объявляет — int32 StopIndex = SearchIndex - PoseHistorySize;
823   Записывает в StopIndex значение (StopIndex < 1) ? 1 : StopIndex
824   Цикл с условием — while (SearchIndex >= StopIndex)
826     Объявляет — const int32 HistoryIndex = SearchIndex % PoseHistorySize;
827     Если (FrameTimeHistory[HistoryIndex].Time == Time)
829       Выходит из ближайшего цикла или switch — break;
832     Операция — SearchIndex--
835   Если (SearchIndex < StopIndex)
838     Записывает в SearchIndex значение LastInsertedFrameIndex
841   Записывает в PoseIndex значение FrameTimeHistory[SearchIndex].FrameIndex
844 Если (EmulatedReferenceSpaceTypeMap.Contains(LocatingSpace) && EmulatedReferenceSpaceTypeMap[LocatingSpace] == XR_REFERENCE_SPACE_TYPE_VIEW)
846   Объявляет — const TArray<FOpenXRLocateSpacePacket>& CapturedPoseHistories = ReferencePoseHistories[XR_REFERENCE_SPACE_TYPE_VIEW];
847   Объявляет — const int32 CountCapturedPoses = CapturedPoseHistories.Num();
848   Объявляет — const int32 CapturedIndex = PoseIndex % CountCapturedPoses;
850   Возвращает CapturedPoseHistories[CapturedIndex].Location
852 Иначе
852   Если (EmulatedActionSpaceNameMap.Contains(LocatingSpace) && ActionPoseHistories.Contains(EmulatedActionSpaceNameMap[LocatingSpace]))
854     Объявляет — const FName ActionName = EmulatedActionSpaceNameMap[LocatingSpace];
855     Объявляет — const TArray<FOpenXRLocateSpacePacket>& CapturedPoseHistories = ActionPoseHistories[ActionName];
856     Объявляет — const int32 CountCapturedPoses = CapturedPoseHistories.Num();
857     Объявляет — const int32 CapturedIndex = PoseIndex % CountCapturedPoses;
859     Возвращает CapturedPoseHistories[CapturedIndex].Location
862 Возвращает DummyLocation
```

<a id="sym-795042"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 865 · function

```
XrActionStateBoolean UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateBoolean(const XrActionStateGetInfo * GetInfo,XrTime LastSyncTime)
```

AST · строки 865–908

```
867 Объявляет — XrActionStateBoolean EmulatedState{};
868 Записывает в EmulatedState.type значение XR_TYPE_ACTION_STATE_BOOLEAN
869 Записывает в EmulatedState.lastChangeTime значение INT64_MAX
871 Объявляет — const FName ActionName = GetEmulatedActionName(GetInfo->action);
872 Если (BooleanProcessedHistories.Contains(ActionName) && ValidateSubpath(BooleanProcessedHistories[ActionName].ValidSubpaths, GetInfo->subactionPath))
875   Объявляет — const int64 SliceIndex = GenerateReplaySliceIndexFromTime(LastSyncTime);
877   Объявляет — FBooleanActionState HistoryEntry = BooleanProcessedHistories[ActionName].StateValues[SliceIndex];
878   Записывает в EmulatedState.isActive значение HistoryEntry.Active
880   Если (EmulatedState.isActive == XR_TRUE)
882     Записывает в EmulatedState.currentState значение HistoryEntry.State
884     Объявляет — const XrActionStateBoolean CachedState = GetCachedEmulatedBooleanState(ActionName);
885     Если (CachedState.isActive == XR_FALSE)
889       Записывает в EmulatedState.changedSinceLastSync значение XR_FALSE
890       Записывает в EmulatedState.lastChangeTime значение LastSyncTime
891       Вызывает SetCachedEmulatedBooleanState(ActionName, EmulatedState)
893     Иначе
893       Если (CachedState.currentState != EmulatedState.currentState)
895         Записывает в EmulatedState.changedSinceLastSync значение XR_TRUE
896         Записывает в EmulatedState.lastChangeTime значение LastSyncTime
897         Вызывает SetCachedEmulatedBooleanState(ActionName, EmulatedState)
899       Иначе
901         Записывает в EmulatedState значение CachedState
907 Возвращает EmulatedState
```

<a id="sym-795043"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 910 · function

```
XrActionStateFloat UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateFloat(const XrActionStateGetInfo * GetInfo,XrTime LastSyncTime)
```

AST · строки 910–953

```
912 Объявляет — XrActionStateFloat EmulatedState{};
913 Записывает в EmulatedState.type значение XR_TYPE_ACTION_STATE_FLOAT
914 Записывает в EmulatedState.lastChangeTime значение INT64_MAX
916 Объявляет — const FName ActionName = GetEmulatedActionName(GetInfo->action);
917 Если (FloatProcessedHistories.Contains(ActionName) && ValidateSubpath(FloatProcessedHistories[ActionName].ValidSubpaths, GetInfo->subactionPath))
920   Объявляет — const int64 SliceIndex = GenerateReplaySliceIndexFromTime(LastSyncTime);
922   Объявляет — FFloatActionState HistoryEntry = FloatProcessedHistories[ActionName].StateValues[SliceIndex];
923   Записывает в EmulatedState.isActive значение HistoryEntry.Active
925   Если (EmulatedState.isActive == XR_TRUE)
927     Записывает в EmulatedState.currentState значение HistoryEntry.State
929     Объявляет — const XrActionStateFloat CachedState = GetCachedEmulatedFloatState(ActionName);
930     Если (CachedState.isActive == XR_FALSE)
934       Записывает в EmulatedState.changedSinceLastSync значение XR_FALSE
935       Записывает в EmulatedState.lastChangeTime значение LastSyncTime
936       Вызывает SetCachedEmulatedFloatState(ActionName, EmulatedState)
938     Иначе
938       Если (CachedState.currentState != EmulatedState.currentState)
940         Записывает в EmulatedState.changedSinceLastSync значение XR_TRUE
941         Записывает в EmulatedState.lastChangeTime значение LastSyncTime
942         Вызывает SetCachedEmulatedFloatState(ActionName, EmulatedState)
944       Иначе
946         Записывает в EmulatedState значение CachedState
952 Возвращает EmulatedState
```

<a id="sym-795044"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulatedPoseManager.cpp, строка 955 · function

```
XrActionStateVector2f UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateVector2f(const XrActionStateGetInfo * GetInfo,XrTime LastSyncTime)
```

AST · строки 955–999

```
957 Объявляет — XrActionStateVector2f EmulatedState{};
958 Записывает в EmulatedState.type значение XR_TYPE_ACTION_STATE_VECTOR2F
959 Записывает в EmulatedState.lastChangeTime значение INT64_MAX
961 Объявляет — const FName ActionName = GetEmulatedActionName(GetInfo->action);
962 Если (Vector2fProcessedHistories.Contains(ActionName) && ValidateSubpath(Vector2fProcessedHistories[ActionName].ValidSubpaths, GetInfo->subactionPath))
965   Объявляет — const int64 SliceIndex = GenerateReplaySliceIndexFromTime(LastSyncTime);
967   Объявляет — FVector2fActionState HistoryEntry = Vector2fProcessedHistories[ActionName].StateValues[SliceIndex];
968   Записывает в EmulatedState.isActive значение HistoryEntry.Active
970   Если (EmulatedState.isActive == XR_TRUE)
972     Записывает в EmulatedState.currentState значение HistoryEntry.State
974     Объявляет — const XrActionStateVector2f CachedState = GetCachedEmulatedVector2fState(ActionName);
975     Если (CachedState.isActive == XR_FALSE)
979       Записывает в EmulatedState.changedSinceLastSync значение XR_FALSE
980       Записывает в EmulatedState.lastChangeTime значение LastSyncTime
981       Вызывает SetCachedEmulatedVector2fState(ActionName, EmulatedState)
983     Иначе
983       Если ((CachedState.currentState.x != EmulatedState.currentState.x) || (CachedState.currentState.y != EmulatedState.currentState.y))
986         Записывает в EmulatedState.changedSinceLastSync значение XR_TRUE
987         Записывает в EmulatedState.lastChangeTime значение LastSyncTime
988         Вызывает SetCachedEmulatedVector2fState(ActionName, EmulatedState)
990       Иначе
992         Записывает в EmulatedState значение CachedState
998 Возвращает EmulatedState
```

<a id="sym-795045"></a>

## UE::XRScribe::UnsupportedFuncPlaceholder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 26 · function

```
XrResult UE::XRScribe::UnsupportedFuncPlaceholder(EOpenXRAPIPacketId ApiId=EOpenXRAPIPacketId::NumValidAPIPacketIds)
```

AST · строки 26–30

```
28 Вызывает UE_LOGF(LogXRScribeEmulate, Error, "Unimplemented OpenXR API: %d", (uint32)ApiId)
29 Возвращает XR_ERROR_FUNCTION_UNSUPPORTED
```

<a id="sym-795046"></a>

## UE::XRScribe::UETicksToXrTime

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 32 · function

```
XrTime UE::XRScribe::UETicksToXrTime(int64 Ticks)
```

Возвращает результат XrTime с аргументами Ticks * 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает XrTime(Ticks * 100)
```

<a id="sym-795047"></a>

## UE::XRScribe::FOpenXRUpdateEvent::FOpenXRUpdateEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 49 · prototype

```
UE::XRScribe::FOpenXRUpdateEvent::FOpenXRUpdateEvent()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-795048"></a>

## UE::XRScribe::FOpenXRUpdateEvent::FOpenXRUpdateEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 51 · function

```
UE::XRScribe::FOpenXRUpdateEvent::FOpenXRUpdateEvent(XrSessionState NewSessionState)
```

AST · строки 51–55

```
53 Записывает в UpdateType значение EUpdateType::SessionState
54 Записывает в SessionState значение NewSessionState
```

<a id="sym-795049"></a>

## UE::XRScribe::FAnsiStringToPathMapKeyFuncs::Matches

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 66 · function

```
bool UE::XRScribe::FAnsiStringToPathMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 66–69

```
68 Возвращает FCStringAnsi::Stricmp(A, B) == 0
```

<a id="sym-795050"></a>

## UE::XRScribe::FAnsiStringToPathMapKeyFuncs::GetKeyHash

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 71 · function

```
uint32 UE::XRScribe::FAnsiStringToPathMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат FCrc::Strihash_DEPRECATED с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FCrc::Strihash_DEPRECATED(Key)
```

<a id="sym-795051"></a>

## UE::XRScribe::FAnsiStringKeyFuncs::Matches

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 79 · function

```
bool UE::XRScribe::FAnsiStringKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 79–82

```
81 Возвращает FCStringAnsi::Stricmp(A, B) == 0
```

<a id="sym-795052"></a>

## UE::XRScribe::FAnsiStringKeyFuncs::GetKeyHash

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 84 · function

```
uint32 UE::XRScribe::FAnsiStringKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат FCrc::Strihash_DEPRECATED с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FCrc::Strihash_DEPRECATED(Key)
```

<a id="sym-795053"></a>

## UE::XRScribe::FOpenXREmulatedInstance::FOpenXREmulatedInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 92 · function

```
UE::XRScribe::FOpenXREmulatedInstance::FOpenXREmulatedInstance()
```

AST · строки 92–98

```
94 Объявляет — FOpenXREmulatedPath NullPathString;
95 Вызывает FCStringAnsi::Strncpy(NullPathString.GetData(), "XR_NULL_PATH", XR_MAX_PATH_LENGTH)
96 Вызывает PathList.Add(MoveTemp(NullPathString))
97 Вызывает ANSIStringToPathMap.Add(NullPathString.GetData(), 0)
```

<a id="sym-795054"></a>

## UE::XRScribe::FOpenXREmulatedInstance::~FOpenXREmulatedInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 100 · function

```
UE::XRScribe::FOpenXREmulatedInstance::~FOpenXREmulatedInstance()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-795055"></a>

## UE::XRScribe::FOpenXREmulatedSession::FOpenXREmulatedSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 136 · function

```
UE::XRScribe::FOpenXREmulatedSession::FOpenXREmulatedSession()
```

AST · строки 136–140

```
138 Записывает в WaitFrameAdvanceEvent значение FPlatformProcess::GetSynchEventFromPool(false)
139 Вызывает WaitFrameAdvanceEvent->Trigger()
```

<a id="sym-795056"></a>

## UE::XRScribe::FOpenXREmulatedSession::~FOpenXREmulatedSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 142 · function

```
UE::XRScribe::FOpenXREmulatedSession::~FOpenXREmulatedSession()
```

AST · строки 142–146

```
144 Вызывает FPlatformProcess::ReturnSynchEventToPool(WaitFrameAdvanceEvent)
145 Записывает в WaitFrameAdvanceEvent значение nullptr
```

<a id="sym-795057"></a>

## UE::XRScribe::FOpenXREmulationLayer::FOpenXREmulationLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 245 · function

```
UE::XRScribe::FOpenXREmulationLayer::FOpenXREmulationLayer()
```

AST · строки 245–253

```
248 Записывает в StartTimeTicks значение FDateTime::Now().GetTicks() - 1e7
250 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
251   Вызывает UE_LOGF(LogXRScribeEmulate, Log, "XRScribe emulation supports D3D12")
```

<a id="sym-795058"></a>

## UE::XRScribe::FOpenXREmulationLayer::~FOpenXREmulationLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 254 · prototype

```
UE::XRScribe::FOpenXREmulationLayer::~FOpenXREmulationLayer()
```

Явное объявление · строки 254–254

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-795059"></a>

## UE::XRScribe::FOpenXREmulationLayer::SupportsInstanceExtension

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 256 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::SupportsInstanceExtension(const ANSICHAR * ExtensionName)
```

AST · строки 256–263

```
258 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
259 Возвращает CurrentInstance->Extensions.ContainsByPredicate([ExtensionName](TStaticArray<ANSICHAR, XR_MAX_EXTENSION_NAME_SIZE>& EnabledExtension) { return FCStringAnsi::Strcmp(EnabledExtension.GetData(), ExtensionName) == 0; })
```

<a id="sym-795060"></a>

## UE::XRScribe::FOpenXREmulationLayer::SupportsInstanceExtension::__anon04f214ec0102

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 260 · function

```
UE::XRScribe::FOpenXREmulationLayer::SupportsInstanceExtension::__anon04f214ec0102(TStaticArray<ANSICHAR, XR_MAX_EXTENSION_NAME_SIZE>& EnabledExtension)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [ExtensionName]
261 Возвращает FCStringAnsi::Strcmp(EnabledExtension.GetData(), ExtensionName) == 0
```

<a id="sym-795061"></a>

## UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromFile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 265 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromFile(const FString & EmulationLoadPath)
```

AST · строки 265–299

```
267 Если (FFileHelper::LoadFileToArray(CaptureDecoder.GetEncodedData(), *EmulationLoadPath, EFileRead::FILEREAD_Silent))
269   Вызывает UE_LOGF(LogXRScribeEmulate, Log, "Capture successfully loaded: %ls", *EmulationLoadPath)
270   Если (CaptureDecoder.DecodeDataFromMemory())
272     Вызывает PostLoadActions()
273     Возвращает true
275   Иначе
277     Вызывает UE_LOGF(LogXRScribeEmulate, Error, "Failed to decode capture")
281     Объявляет — static bool bDisplayedErrorMessage = false;
283     Если (!bDisplayedErrorMessage)
285       Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, FText::FromString(FString("XRScribe capture at ") + EmulationLoadPath + FString(" was malformed or captured with a different version of the plugin. Emulation layer will be disabled.\n\nSee log for details.")))
286       Записывает в bDisplayedErrorMessage значение true
290     Вызывает CaptureDecoder.GetEncodedData().Empty()
291     Возвращает false
294 Иначе
296   Вызывает UE_LOGF(LogXRScribeEmulate, Log, "Capture '%ls' failed to load.", *EmulationLoadPath)
297   Возвращает false
```

<a id="sym-795062"></a>

## UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromData

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 301 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromData(const TArray<uint8> & EncodedData)
```

AST · строки 301–315

```
303 Вызывает CaptureDecoder.GetEncodedData().Append(EncodedData)
305 Если (CaptureDecoder.DecodeDataFromMemory())
307   Вызывает PostLoadActions()
308   Возвращает true
310 Иначе
312   Вызывает CaptureDecoder.GetEncodedData().Empty()
313   Возвращает false
```

<a id="sym-795063"></a>

## UE::XRScribe::FOpenXREmulationLayer::PostLoadActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 317 · function

```
void UE::XRScribe::FOpenXREmulationLayer::PostLoadActions()
```

AST · строки 317–401

```
321 Объявляет — TArray<TStaticArray<ANSICHAR, XR_MAX_API_LAYER_NAME_SIZE>> EmulatedLayers;
322 Записывает в SupportedEmulatedLayers значение CaptureDecoder.GetApiLayerProperties().FilterByPredicate([EmulatedLayers](const XrApiLayerProperties& Layer) { for (const TStaticArray<ANSICHAR, XR_MAX_API_LAYER_NAME_SIZE>& EmulatedLayerName : EmulatedLayers) //-V1078 { if (FCStringAnsi::Strcmp(Layer.layerName, EmulatedLayerName.GetData()) == 0) { return true; } } return false; })
334 Объявляет — TArray<TStaticArray<ANSICHAR, XR_MAX_EXTENSION_NAME_SIZE>> EmulatedExtensions;
336 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
337   Вызывает FCStringAnsi::Strncpy(EmulatedExtensions.AddZeroed_GetRef().GetData(), XR_KHR_D3D12_ENABLE_EXTENSION_NAME, XR_MAX_EXTENSION_NAME_SIZE)
353 Записывает в SupportedEmulatedExtensions значение CaptureDecoder.GetInstanceExtensionProperties().FilterByPredicate([EmulatedExtensions](const XrExtensionProperties& Extension) { for (const TStaticArray<ANSICHAR, XR_MAX_EXTENSION_NAME_SIZE>& EmulatedExtensionName : EmulatedExtensions) { if (FCStringAnsi::Strcmp(Extension.extensionName, EmulatedExtensionName.GetData()) == 0) { return true; } } return false; })
365 Объявляет — const char* EmuStringAddend = " (Emulated)";
367 Записывает в EmulatedInstanceProperties значение CaptureDecoder.GetInstanceProperties()
369 Объявляет — const int32 ActualRuntimeNameLen = FCStringAnsi::Strlen(EmulatedInstanceProperties.runtimeName);
370 Объявляет — const int32 RemainingSpace = XR_MAX_RUNTIME_NAME_SIZE - ActualRuntimeNameLen;
371 Вызывает FCStringAnsi::Strncpy(&EmulatedInstanceProperties.runtimeName[ActualRuntimeNameLen], EmuStringAddend, RemainingSpace)
374 Записывает в EmulatedSystemProperties значение CaptureDecoder.GetSystemProperties()
377 Записывает в EmulatedSystemProperties.graphicsProperties.maxLayerCount значение 1
379 Объявляет — const int32 ActualSystemNameLen = FCStringAnsi::Strlen(EmulatedSystemProperties.systemName);
380 Объявляет — const int32 RemainingSpace = XR_MAX_SYSTEM_NAME_SIZE - ActualSystemNameLen;
381 Вызывает FCStringAnsi::Strncpy(&EmulatedSystemProperties.systemName[ActualSystemNameLen], EmuStringAddend, RemainingSpace)
384 Вызывает ActionPoseManager.RegisterCapturedPathStrings(CaptureDecoder.GetPathToStringMap())
385 Вызывает ActionPoseManager.RegisterCapturedWaitFrames(CaptureDecoder.GetWaitFrames())
387 Вызывает ActionPoseManager.RegisterCapturedReferenceSpaces(CaptureDecoder.GetCreatedReferenceSpaces())
389 Вызывает ActionPoseManager.RegisterCapturedActions(CaptureDecoder.GetCreatedActions())
390 Вызывает ActionPoseManager.RegisterCapturedActionSpaces(CaptureDecoder.GetCreatedActionSpaces())
392 Вызывает ActionPoseManager.RegisterCapturedSpaceHistories(CaptureDecoder.GetSpaceLocations())
394 Вызывает ActionPoseManager.RegisterCapturedActionStates(CaptureDecoder.GetSyncActions(), CaptureDecoder.GetBooleanActionStates(), CaptureDecoder.GetFloatActionStates(), CaptureDecoder.GetVectorActionStates(), CaptureDecoder.GetPoseActionStates())
400 Вызывает ActionPoseManager.ProcessCapturedHistories()
```

<a id="sym-795064"></a>

## UE::XRScribe::FOpenXREmulationLayer::PostLoadActions::__anon04f214ec0202

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 322 · function

```
UE::XRScribe::FOpenXREmulationLayer::PostLoadActions::__anon04f214ec0202(const XrApiLayerProperties& Layer)
```

Лямбда AST · строки 322–331

```
322 Захват лямбды — [EmulatedLayers]
323 Перебор — for (const TStaticArray<ANSICHAR, XR_MAX_API_LAYER_NAME_SIZE>& EmulatedLayerName : EmulatedLayers) //-V1078
325   Если (FCStringAnsi::Strcmp(Layer.layerName, EmulatedLayerName.GetData()) == 0)
327     Возвращает true
330 Возвращает false
```

<a id="sym-795065"></a>

## UE::XRScribe::FOpenXREmulationLayer::PostLoadActions::__anon04f214ec0302

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 353 · function

```
UE::XRScribe::FOpenXREmulationLayer::PostLoadActions::__anon04f214ec0302(const XrExtensionProperties& Extension)
```

Лямбда AST · строки 353–362

```
353 Захват лямбды — [EmulatedExtensions]
354 Перебор — for (const TStaticArray<ANSICHAR, XR_MAX_EXTENSION_NAME_SIZE>& EmulatedExtensionName : EmulatedExtensions)
356   Если (FCStringAnsi::Strcmp(Extension.extensionName, EmulatedExtensionName.GetData()) == 0)
358     Возвращает true
361 Возвращает false
```

<a id="sym-795066"></a>

## UE::XRScribe::FOpenXREmulationLayer::InstanceHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 403 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::InstanceHandleCheck(XrInstance InputInstance)
```

AST · строки 403–412

```
405 Если ((InputInstance == XR_NULL_HANDLE) || (InputInstance != reinterpret_cast<XrInstance>(CurrentInstance.Get())))
408   Возвращает false
411 Возвращает true
```

<a id="sym-795067"></a>

## UE::XRScribe::FOpenXREmulationLayer::SystemIdCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 414 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::SystemIdCheck(XrSystemId InputSystemId)
```

AST · строки 414–423

```
416 Если ((InputSystemId == XR_NULL_SYSTEM_ID) || (InputSystemId != MagicSystemId))
419   Возвращает false
422 Возвращает true
```

<a id="sym-795068"></a>

## UE::XRScribe::FOpenXREmulationLayer::SessionHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 425 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::SessionHandleCheck(XrSession InputSession)
```

AST · строки 425–435

```
427 Если ((InputSession == XR_NULL_HANDLE) || (InputSession != reinterpret_cast<XrSession>(CurrentSession.Get())))
430   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "Session handle invalid: %llx", reinterpret_cast<intptr_t>(InputSession))
431   Возвращает false
434 Возвращает true
```

<a id="sym-795069"></a>

## UE::XRScribe::FOpenXREmulationLayer::SpaceHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 437 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::SpaceHandleCheck(XrSpace InputSpace)
```

AST · строки 437–449

```
439 Если (!CurrentSession.IsValid())
441   Возвращает false
444 Объявляет — FReadScopeLock SessionLock(SessionMutex);
445 Возвращает CurrentSession->ActiveSpaces.ContainsByPredicate([InputSpace](const TUniquePtr<FOpenXREmulatedSpace>& EmulatedSpace) { return InputSpace == reinterpret_cast<XrSpace>(EmulatedSpace.Get()); })
```

<a id="sym-795070"></a>

## UE::XRScribe::FOpenXREmulationLayer::SpaceHandleCheck::__anon04f214ec0402

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 446 · function

```
UE::XRScribe::FOpenXREmulationLayer::SpaceHandleCheck::__anon04f214ec0402(const TUniquePtr<FOpenXREmulatedSpace>& EmulatedSpace)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [InputSpace]
447 Возвращает InputSpace == reinterpret_cast<XrSpace>(EmulatedSpace.Get())
```

<a id="sym-795071"></a>

## UE::XRScribe::FOpenXREmulationLayer::SwapchainHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 451 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::SwapchainHandleCheck(XrSwapchain InputSwapchain)
```

AST · строки 451–463

```
453 Если (!CurrentSession.IsValid())
455   Возвращает false
458 Объявляет — FReadScopeLock SessionLock(SessionMutex);
459 Возвращает CurrentSession->ActiveSwapchains.ContainsByPredicate([InputSwapchain](const TUniquePtr<FOpenXREmulatedSwapchain>& EmulatedSwapchain) { return InputSwapchain == reinterpret_cast<XrSwapchain>(EmulatedSwapchain.Get()); })
```

<a id="sym-795072"></a>

## UE::XRScribe::FOpenXREmulationLayer::SwapchainHandleCheck::__anon04f214ec0502

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 460 · function

```
UE::XRScribe::FOpenXREmulationLayer::SwapchainHandleCheck::__anon04f214ec0502(const TUniquePtr<FOpenXREmulatedSwapchain>& EmulatedSwapchain)
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [InputSwapchain]
461 Возвращает InputSwapchain == reinterpret_cast<XrSwapchain>(EmulatedSwapchain.Get())
```

<a id="sym-795073"></a>

## UE::XRScribe::FOpenXREmulationLayer::ActionSetHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 465 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::ActionSetHandleCheck(XrActionSet InputActionSet)
```

AST · строки 465–477

```
467 Если (!CurrentInstance.IsValid())
469   Возвращает false
472 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
473 Возвращает CurrentInstance->ActiveActionSets.ContainsByPredicate([InputActionSet](const TUniquePtr<FOpenXREmulatedActionSet>& EmulatedActionSet) { return InputActionSet == reinterpret_cast<XrActionSet>(EmulatedActionSet.Get()); })
```

<a id="sym-795074"></a>

## UE::XRScribe::FOpenXREmulationLayer::ActionSetHandleCheck::__anon04f214ec0602

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 474 · function

```
UE::XRScribe::FOpenXREmulationLayer::ActionSetHandleCheck::__anon04f214ec0602(const TUniquePtr<FOpenXREmulatedActionSet>& EmulatedActionSet)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [InputActionSet]
475 Возвращает InputActionSet == reinterpret_cast<XrActionSet>(EmulatedActionSet.Get())
```

<a id="sym-795075"></a>

## UE::XRScribe::FOpenXREmulationLayer::ActionHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 479 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::ActionHandleCheck(XrAction InputAction)
```

AST · строки 479–488

```
481 Если (!CurrentInstance.IsValid())
483   Возвращает false
486 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
487 Возвращает CurrentInstance->AllActiveActions.Contains(InputAction)
```

<a id="sym-795076"></a>

## UE::XRScribe::FOpenXREmulationLayer::IsCurrentSessionRunning

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 490 · function

```
bool UE::XRScribe::FOpenXREmulationLayer::IsCurrentSessionRunning()
```

AST · строки 490–494

```
492 Объявляет — FReadScopeLock SessionLock(SessionMutex);
493 Возвращает CurrentSession->bRunning
```

<a id="sym-795077"></a>

## UE::XRScribe::ValidateSessionStateTransition

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 496 · function

```
bool UE::XRScribe::ValidateSessionStateTransition(XrSessionState BeforeState,XrSessionState AfterState)
```

AST · строки 496–557

```
498 Если (AfterState == XR_SESSION_STATE_LOSS_PENDING)
502   Возвращает true
505 Если (BeforeState == XR_SESSION_STATE_IDLE)
507   Если ((AfterState == XR_SESSION_STATE_READY) || (AfterState == XR_SESSION_STATE_EXITING))
510     Возвращает true
513 Иначе
513   Если (BeforeState == XR_SESSION_STATE_READY)
515     Если ((AfterState == XR_SESSION_STATE_IDLE) || (AfterState == XR_SESSION_STATE_SYNCHRONIZED))
518       Возвращает true
521   Иначе
521     Если (BeforeState == XR_SESSION_STATE_SYNCHRONIZED)
523       Если ((AfterState == XR_SESSION_STATE_VISIBLE) || (AfterState == XR_SESSION_STATE_STOPPING))
526         Возвращает true
529     Иначе
529       Если (BeforeState == XR_SESSION_STATE_VISIBLE)
531         Если ((AfterState == XR_SESSION_STATE_FOCUSED) || (AfterState == XR_SESSION_STATE_SYNCHRONIZED))
534           Возвращает true
537       Иначе
537         Если (BeforeState == XR_SESSION_STATE_FOCUSED)
539           Если (AfterState == XR_SESSION_STATE_VISIBLE)
541             Возвращает true
544         Иначе
544           Если (BeforeState == XR_SESSION_STATE_STOPPING)
546             Если (AfterState == XR_SESSION_STATE_IDLE)
548               Возвращает true
551           Иначе
553             Вызывает check(0)
556 Возвращает false
```

<a id="sym-795078"></a>

## UE::XRScribe::FOpenXREmulationLayer::UpdateSessionState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 559 · function

```
void UE::XRScribe::FOpenXREmulationLayer::UpdateSessionState(FOpenXREmulatedSession & Session,XrSessionState AfterState)
```

AST · строки 559–570

```
562 Вызывает check(SessionMutex.TryWriteLock() == false)
564 Если (!ValidateSessionStateTransition(Session.CurrentSessionState, AfterState))
567   Вызывает check(0)
569 Записывает в Session.CurrentSessionState значение AfterState
```

<a id="sym-795079"></a>

## UE::XRScribe::FOpenXREmulationLayer::SetupGraphicsBinding

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 572 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::SetupGraphicsBinding(const XrSystemId SystemId,const void * InBinding,TUniquePtr<FOpenXREmulatedSession> & Session)
```

AST с фрагментами · строки 572–618

```
574 Если (InBinding == nullptr)
577   Возвращает XR_ERROR_GRAPHICS_DEVICE_INVALID
582 Объявляет — const XrEventDataBaseHeader* TypeCheckStruct = reinterpret_cast<const XrEventDataBaseHeader*>(InBinding);
584 Объявляет — XrStructureType RequestedType = TypeCheckStruct->type;
585 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
587   Если (RequestedType == XR_TYPE_GRAPHICS_BINDING_D3D12_KHR)
589     Вызывает UE_LOGF(LogXRScribeEmulate, Log, "Session requesting D3D12 graphics binding")
591   Фрагмент с неоднозначным синтаксисом — else
595 Возвращает XR_ERROR_GRAPHICS_DEVICE_INVALID
600 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
601 Если ((!CurrentInstance->ValidGraphicsBindingTypes.Contains(RequestedType)) || (CurrentInstance->ValidGraphicsBindingTypes[RequestedType] != SystemId))
604   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "GraphicsRequirement call missing")
605   Возвращает XR_ERROR_GRAPHICS_REQUIREMENTS_CALL_MISSING
609 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
610   Если (RequestedType == XR_TYPE_GRAPHICS_BINDING_D3D12_KHR)
612     Записывает в Session->GraphicsBinding.D3D12Binding значение *reinterpret_cast<const XrGraphicsBindingD3D12KHR*>(InBinding)
615 Записывает в Session->bGraphicsBindingConfigured значение true
617 Возвращает XR_SUCCESS
```

<a id="sym-795080"></a>

## UE::XRScribe::FOpenXREmulationLayer::ConvertPlatformFormat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 623 · function

```
EPixelFormat UE::XRScribe::FOpenXREmulationLayer::ConvertPlatformFormat(int64 PlatformFormat)
```

AST · строки 623–664

```
625 Объявляет — XrStructureType BindingType = XR_TYPE_UNKNOWN;
627 Объявляет — FReadScopeLock SessionLock(SessionMutex);
628 Записывает в BindingType значение CurrentSession->GraphicsBinding.Base.type
631 Объявляет — EPixelFormat SelectedFormat = EPixelFormat::PF_Unknown;
633 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
634   Если (BindingType == XR_TYPE_GRAPHICS_BINDING_D3D12_KHR)
636     Объявляет — static const TMap<DXGI_FORMAT, EPixelFormat> DX12PlatformToEngineFormat = { {DXGI_FORMAT_R10G10B10A2_UNORM, PF_A2B10G10R10}, {DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, PF_R8G8B8A8}, {DXGI_FORMAT_R8G8B8A8_UNORM, PF_R8G8B8A8}, {DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, PF_B8G8R8A8}, {DXGI_FORMAT_B8G8R8A8_UNORM, PF_B8G8R8A8}, {DXGI_FORMAT_R24G8_TYPELESS, PF_DepthStencil}, {DXGI_FORMAT_D24_UNORM_S8_UINT, PF_DepthStencil}, {DXGI_FORMAT_R32G8X24_TYPELESS, PF_DepthStencil}, {DXGI_FORMAT_D32_FLOAT_S8X24_UINT, PF_DepthStencil}, };
649     Объявляет — DXGI_FORMAT DxgiFormat = static_cast<DXGI_FORMAT>(PlatformFormat);
651     Если (DX12PlatformToEngineFormat.Contains(DxgiFormat))
653       Записывает в SelectedFormat значение DX12PlatformToEngineFormat[DxgiFormat]
654       Вызывает UE_LOGF(LogXRScribeEmulate, Log, "DXGI_FORMAT %d selects EPixelFormat for swapchain: %d", DxgiFormat, SelectedFormat)
656     Иначе
658       Вызывает UE_LOGF(LogXRScribeEmulate, Error, "Unknown DXGI_FORMAT requested for swapchain: %d", DxgiFormat)
663 Возвращает SelectedFormat
```

<a id="sym-795081"></a>

## UE::XRScribe::FOpenXREmulationLayer::ConvertXrSwapchainFlagsToTextureCreateFlags

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 667 · function

```
ETextureCreateFlags UE::XRScribe::FOpenXREmulationLayer::ConvertXrSwapchainFlagsToTextureCreateFlags(const XrSwapchainCreateInfo * CreateInfo)
```

AST · строки 667–705

```
669 Объявляет — ETextureCreateFlags TextureCreateFlags = ETextureCreateFlags::None;
670 Если ((CreateInfo->usageFlags & XR_SWAPCHAIN_USAGE_UNORDERED_ACCESS_BIT) != 0)
672   Обновляет TextureCreateFlags операцией |= с ETextureCreateFlags::UAV
674 Если ((CreateInfo->usageFlags & XR_SWAPCHAIN_USAGE_SAMPLED_BIT) != 0)
676   Обновляет TextureCreateFlags операцией |= с ETextureCreateFlags::ShaderResource
678 Если ((CreateInfo->usageFlags & XR_SWAPCHAIN_USAGE_INPUT_ATTACHMENT_BIT_KHR) != 0)
680   Обновляет TextureCreateFlags операцией |= с ETextureCreateFlags::InputAttachmentRead
682 Если ((CreateInfo->usageFlags & XR_SWAPCHAIN_USAGE_MUTABLE_FORMAT_BIT) == 0)
686   Обновляет TextureCreateFlags операцией |= с ETextureCreateFlags::SRGB
688 Если ((CreateInfo->usageFlags & XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT) != 0)
692   Обновляет TextureCreateFlags операцией |= с ETextureCreateFlags::ResolveTargetable
694 Иначе
694   Если ((CreateInfo->usageFlags & XR_SWAPCHAIN_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT) != 0)
700     Обновляет TextureCreateFlags операцией |= с ETextureCreateFlags::DepthStencilResolveTarget | ETextureCreateFlags::InputAttachmentRead
704 Возвращает TextureCreateFlags
```

<a id="sym-795082"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 707 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

AST · строки 707–725

```
709 Если (propertyCapacityInput == 0)
711   Вызывает check(propertyCountOutput != nullptr)
712   Записывает в *propertyCountOutput значение SupportedEmulatedLayers.Num()
714 Иначе
716   Вызывает check(properties != nullptr)
718   Объявляет — const uint32 NumPropertiesToCopy = FMath::Min(propertyCapacityInput, (uint32)SupportedEmulatedLayers.Num());
719   Записывает в *propertyCountOutput значение NumPropertiesToCopy
721   Вызывает FMemory::Memcpy(properties, SupportedEmulatedLayers.GetData(), NumPropertiesToCopy * sizeof(XrApiLayerProperties))
724 Возвращает XR_SUCCESS
```

<a id="sym-795083"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 727 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

AST · строки 727–752

```
729 Если (layerName != nullptr)
732   Возвращает XR_ERROR_RUNTIME_FAILURE
735 Если (propertyCapacityInput == 0)
737   Вызывает check(propertyCountOutput != nullptr)
738   Записывает в *propertyCountOutput значение SupportedEmulatedExtensions.Num()
740 Иначе
742   Вызывает check(properties != nullptr)
744   Объявляет — const uint32 NumPropertiesToCopy = FMath::Min(propertyCapacityInput, (uint32)SupportedEmulatedExtensions.Num());
745   Записывает в *propertyCountOutput значение NumPropertiesToCopy
747   Вызывает FMemory::Memcpy(properties, SupportedEmulatedExtensions.GetData(), NumPropertiesToCopy * sizeof(XrExtensionProperties))
751 Возвращает XR_SUCCESS
```

<a id="sym-795084"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 754 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

AST · строки 754–804

```
756 Если ((createInfo == nullptr) || (createInfo->type != XR_TYPE_INSTANCE_CREATE_INFO) || (createInfo->createFlags != 0))
761   Возвращает XR_ERROR_VALIDATION_FAILURE
765 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
766 Если (CurrentInstance.IsValid())
769   Возвращает XR_ERROR_RUNTIME_FAILURE
779 Объявляет — FWriteScopeLock InstanceLock(InstanceMutex);
781 Записывает в CurrentInstance значение MakeUnique<FOpenXREmulatedInstance>()
782 Вызывает CurrentInstance->Layers.AddDefaulted(createInfo->enabledApiLayerCount)
783 Цикл — for (uint32 ApiLayerIndex = 0; ApiLayerIndex < createInfo->enabledApiLayerCount; ApiLayerIndex++)
785   Вызывает FCStringAnsi::Strncpy( CurrentInstance->Layers[ApiLayerIndex].GetData(), createInfo->enabledApiLayerNames[ApiLayerIndex], XR_MAX_API_LAYER_NAME_SIZE)
791 Вызывает CurrentInstance->Extensions.AddDefaulted(createInfo->enabledExtensionCount)
792 Цикл — for (uint32 ExtensionIndex = 0; ExtensionIndex < createInfo->enabledExtensionCount; ExtensionIndex++)
794   Вызывает FCStringAnsi::Strncpy( CurrentInstance->Extensions[ExtensionIndex].GetData(), createInfo->enabledExtensionNames[ExtensionIndex], XR_MAX_EXTENSION_NAME_SIZE)
800 Записывает в *instance значение reinterpret_cast<XrInstance>(CurrentInstance.Get())
803 Возвращает XR_SUCCESS
```

<a id="sym-795085"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 807 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyInstance(XrInstance instance)
```

AST · строки 807–817

```
809 Если (!InstanceHandleCheck(instance))
811   Возвращает XR_ERROR_HANDLE_INVALID
814 Вызывает CurrentInstance.Reset()
816 Возвращает XR_SUCCESS
```

<a id="sym-795086"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 819 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

AST · строки 819–834

```
821 Если (!InstanceHandleCheck(instance))
823   Возвращает XR_ERROR_HANDLE_INVALID
826 Если ((instanceProperties == nullptr) || (instanceProperties->type != XR_TYPE_INSTANCE_PROPERTIES))
829   Возвращает XR_ERROR_VALIDATION_FAILURE
832 Записывает в *instanceProperties значение EmulatedInstanceProperties
833 Возвращает XR_SUCCESS
```

<a id="sym-795087"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerPollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 836 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

AST · строки 836–887

```
838 Если (!InstanceHandleCheck(instance))
840   Возвращает XR_ERROR_HANDLE_INVALID
843 Если ((eventData == nullptr) || (eventData->type != XR_TYPE_EVENT_DATA_BUFFER))
846   Возвращает XR_ERROR_VALIDATION_FAILURE
853 Объявляет — XrResult Result = XR_EVENT_UNAVAILABLE;
854 Если (!PendingApplicationUpdateQueue.IsEmpty())
856   Записывает в Result значение XR_ERROR_RUNTIME_FAILURE
858   Объявляет — FOpenXRUpdateEvent EventForApp;
859   Вызывает PendingApplicationUpdateQueue.Dequeue(EventForApp)
861   Если (EventForApp.UpdateType == EUpdateType::SessionState)
863     Объявляет — XrEventDataSessionStateChanged& EventDataSessionStateChanged = reinterpret_cast<XrEventDataSessionStateChanged&>(*eventData);
866     Вызывает check(EventForApp.SessionState != XR_SESSION_STATE_UNKNOWN)
868     Записывает в EventDataSessionStateChanged.type значение XR_TYPE_EVENT_DATA_SESSION_STATE_CHANGED
869     Записывает в EventDataSessionStateChanged.state значение EventForApp.SessionState
870     Записывает в EventDataSessionStateChanged.time значение UETicksToXrTime(FDateTime::Now().GetTicks() - StartTimeTicks)
873     Вызывает check(CurrentSession.IsValid())
874     Записывает в EventDataSessionStateChanged.session значение reinterpret_cast<XrSession>(CurrentSession.Get())
877     Записывает в Result значение XR_SUCCESS
879   Иначе
881     Вызывает check(0)
886 Возвращает Result
```

<a id="sym-795088"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 890 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::ResultToString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–890

```
890 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::ResultToString)
```

<a id="sym-795089"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 891 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::StructureTypeToString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::StructureTypeToString)
```

<a id="sym-795090"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 893 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

AST · строки 893–910

```
895 Если (!InstanceHandleCheck(instance))
897   Возвращает XR_ERROR_HANDLE_INVALID
900 Если ((getInfo == nullptr) || (getInfo->type != XR_TYPE_SYSTEM_GET_INFO) || (getInfo->formFactor != XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY) || (systemId == nullptr))
905   Возвращает XR_ERROR_VALIDATION_FAILURE
908 Записывает в *systemId значение MagicSystemId
909 Возвращает XR_SUCCESS
```

<a id="sym-795091"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 912 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

AST · строки 912–932

```
914 Если (!InstanceHandleCheck(instance))
916   Возвращает XR_ERROR_HANDLE_INVALID
919 Если (!SystemIdCheck(systemId))
921   Возвращает XR_ERROR_SYSTEM_INVALID
924 Если ((properties == nullptr) || (properties->type != XR_TYPE_SYSTEM_PROPERTIES))
927   Возвращает XR_ERROR_VALIDATION_FAILURE
930 Записывает в *properties значение EmulatedSystemProperties
931 Возвращает XR_SUCCESS
```

<a id="sym-795092"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 934 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

AST · строки 934–978

```
936 Если (!InstanceHandleCheck(instance))
938   Возвращает XR_ERROR_HANDLE_INVALID
941 Если (!SystemIdCheck(systemId))
943   Возвращает XR_ERROR_SYSTEM_INVALID
946 Если (viewConfigurationType != XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO)
949   Возвращает XR_ERROR_RUNTIME_FAILURE
952 Если (environmentBlendModeCountOutput == nullptr)
955   Возвращает XR_ERROR_VALIDATION_FAILURE
958 Если (environmentBlendModeCapacityInput == 0)
960   Записывает в *environmentBlendModeCountOutput значение CaptureDecoder.GetEnvironmentBlendModes().Num()
962 Иначе
964   Если (environmentBlendModes == nullptr)
967     Возвращает XR_ERROR_VALIDATION_FAILURE
970   Объявляет — const uint32 NumBlendModesToCopy = FMath::Min(environmentBlendModeCapacityInput, (uint32)CaptureDecoder.GetEnvironmentBlendModes().Num());
971   Записывает в *environmentBlendModeCountOutput значение NumBlendModesToCopy
973   Вызывает FMemory::Memcpy(environmentBlendModes, CaptureDecoder.GetEnvironmentBlendModes().GetData(), NumBlendModesToCopy * sizeof(*environmentBlendModes))
977 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795093"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 980 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

AST · строки 980–1028

```
982 Если (!InstanceHandleCheck(instance))
984   Возвращает XR_ERROR_HANDLE_INVALID
987 Если ((createInfo == nullptr) || (createInfo->type != XR_TYPE_SESSION_CREATE_INFO) || (createInfo->createFlags != 0))
992   Возвращает XR_ERROR_VALIDATION_FAILURE
995 Если (!SystemIdCheck(createInfo->systemId))
997   Возвращает XR_ERROR_SYSTEM_INVALID
1001 Объявляет — FReadScopeLock SessionLock(SessionMutex);
1002 Если (CurrentSession.IsValid())
1005   Возвращает XR_ERROR_RUNTIME_FAILURE
1010 Объявляет — TUniquePtr<FOpenXREmulatedSession> NewSession = MakeUnique<FOpenXREmulatedSession>();
1012 Объявляет — const XrResult BindingResult = SetupGraphicsBinding(createInfo->systemId, createInfo->next, NewSession);
1013 Если (BindingResult != XR_SUCCESS)
1015   Возвращает BindingResult
1019 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1020 Записывает в CurrentSession значение MoveTemp(NewSession)
1021 Записывает в *session значение reinterpret_cast<XrSession>(CurrentSession.Get())
1022 Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_READY)
1025 Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_READY))
1027 Возвращает XR_SUCCESS
```

<a id="sym-795094"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1030 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySession(XrSession session)
```

AST · строки 1030–1043

```
1032 Если (!SessionHandleCheck(session))
1034   Возвращает XR_ERROR_HANDLE_INVALID
1038 Вызывает CurrentSession.Reset()
1040 Вызывает ActionPoseManager.OnSessionTeardown()
1042 Возвращает XR_SUCCESS
```

<a id="sym-795095"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1045 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

AST · строки 1045–1078

```
1047 Если (!SessionHandleCheck(session))
1049   Возвращает XR_ERROR_HANDLE_INVALID
1052 Если (spaceCountOutput == nullptr)
1055   Возвращает XR_ERROR_VALIDATION_FAILURE
1058 Если (spaceCapacityInput == 0)
1060   Записывает в *spaceCountOutput значение CaptureDecoder.GetReferenceSpaceTypes().Num()
1062 Иначе
1064   Если (spaces == nullptr)
1067     Возвращает XR_ERROR_VALIDATION_FAILURE
1070   Объявляет — const uint32 NumSpacesToCopy = FMath::Min(spaceCapacityInput, (uint32)CaptureDecoder.GetReferenceSpaceTypes().Num());
1071   Записывает в *spaceCountOutput значение NumSpacesToCopy
1073   Вызывает FMemory::Memcpy(spaces, CaptureDecoder.GetReferenceSpaceTypes().GetData(), NumSpacesToCopy * sizeof(*spaces))
1077 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795096"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1079 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 1079–1127

```
1081 Если (!SessionHandleCheck(session))
1083   Возвращает XR_ERROR_HANDLE_INVALID
1086 Если ((createInfo == nullptr) || (space == nullptr))
1088   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateReferenceSpace: nullptr arguments")
1089   Возвращает XR_ERROR_VALIDATION_FAILURE
1092 Если (createInfo->type != XR_TYPE_REFERENCE_SPACE_CREATE_INFO)
1094   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateReferenceSpace: invalid XrStructureType for XrReferenceSpaceCreateInfo")
1095   Возвращает XR_ERROR_VALIDATION_FAILURE
1098 Если (!CaptureDecoder.GetReferenceSpaceTypes().Contains(createInfo->referenceSpaceType))
1100   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateReferenceSpace: unsupported XrReferenceSpaceType")
1101   Возвращает XR_ERROR_REFERENCE_SPACE_UNSUPPORTED
1105 Объявляет — const FQuat QuatCheck = ToFQuat(createInfo->poseInReferenceSpace.orientation);
1106 Если (!QuatCheck.IsNormalized())
1108   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateReferenceSpace: invalid reference pose")
1109   Возвращает XR_ERROR_POSE_INVALID
1113 Объявляет — TUniquePtr<FOpenXREmulatedSpace> CreatedReferenceSpace = MakeUnique<FOpenXREmulatedSpace>();
1114 Записывает в CreatedReferenceSpace->SpaceType значение FOpenXREmulatedSpace::ESpaceType::Reference
1115 Записывает в CreatedReferenceSpace->InitialPose значение createInfo->poseInReferenceSpace
1116 Записывает в CreatedReferenceSpace->RefSpaceType значение createInfo->referenceSpaceType
1119 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1120 Вызывает CurrentSession->ActiveSpaces.Add(MoveTemp(CreatedReferenceSpace))
1121 Записывает в *space значение reinterpret_cast<XrSpace>(CurrentSession->ActiveSpaces.Last().Get())
1124 Вызывает ActionPoseManager.RegisterEmulatedReferenceSpace(*createInfo, *space)
1126 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795097"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1129 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

AST · строки 1129–1159

```
1131 Если (!SessionHandleCheck(session))
1133   Возвращает XR_ERROR_HANDLE_INVALID
1136 Если (bounds == nullptr)
1138   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "GetReferenceSpaceBoundsRect: nullptr bounds")
1139   Возвращает XR_ERROR_VALIDATION_FAILURE
1142 Если (!CaptureDecoder.GetReferenceSpaceTypes().Contains(referenceSpaceType))
1144   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "GetReferenceSpaceBoundsRect: unsupported XrReferenceSpaceType")
1145   Возвращает XR_ERROR_REFERENCE_SPACE_UNSUPPORTED
1148 Объявляет — const TMap<XrReferenceSpaceType, XrExtent2Df>& BoundsMap = CaptureDecoder.GetReferenceSpaceBounds();
1149 Если (!BoundsMap.Contains(referenceSpaceType))
1152   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "GetReferenceSpaceBoundsRect: unknown bounds for supported reference space")
1153   Возвращает XR_ERROR_RUNTIME_FAILURE
1156 Записывает в *bounds значение BoundsMap[referenceSpaceType]
1158 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795098"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1161 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 1161–1216

```
1163 Если (!SessionHandleCheck(session))
1165   Возвращает XR_ERROR_HANDLE_INVALID
1168 Если ((createInfo == nullptr) || (space == nullptr))
1170   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateActionSpace: nullptr arguments")
1171   Возвращает XR_ERROR_VALIDATION_FAILURE
1174 Если (createInfo->type != XR_TYPE_ACTION_SPACE_CREATE_INFO)
1176   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateActionSpace: invalid XrStructureType for XrActionSpaceCreateInfo")
1177   Возвращает XR_ERROR_VALIDATION_FAILURE
1180 Если (!ActionHandleCheck(createInfo->action))
1182   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateActionSpace: unknown action")
1183   Возвращает XR_ERROR_VALIDATION_FAILURE
1190 Объявляет — const FQuat QuatCheck = ToFQuat(createInfo->poseInActionSpace.orientation);
1191 Если (!QuatCheck.IsNormalized())
1193   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "CreateActionSpace: invalid pose")
1194   Возвращает XR_ERROR_POSE_INVALID
1198 Объявляет — TUniquePtr<FOpenXREmulatedSpace> CreatedActionSpace = MakeUnique<FOpenXREmulatedSpace>();
1199 Записывает в CreatedActionSpace->SpaceType значение FOpenXREmulatedSpace::ESpaceType::Action
1200 Записывает в CreatedActionSpace->InitialPose значение createInfo->poseInActionSpace
1201 Записывает в CreatedActionSpace->Action значение createInfo->action
1202 Записывает в CreatedActionSpace->SubactionPath значение createInfo->subactionPath
1205 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1206 Вызывает CurrentSession->ActiveSpaces.Add(MoveTemp(CreatedActionSpace))
1207 Записывает в *space значение reinterpret_cast<XrSpace>(CurrentSession->ActiveSpaces.Last().Get())
1211 Объявляет — FOpenXREmulatedAction* OwningAction = reinterpret_cast<FOpenXREmulatedAction*>(createInfo->action);
1212 Вызывает ActionPoseManager.RegisterEmulatedActionSpace(OwningAction->ActionName, *createInfo, *space)
1215 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795099"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1218 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

AST · строки 1218–1241

```
1220 Если (!SpaceHandleCheck(space))
1222   Возвращает XR_ERROR_HANDLE_INVALID
1225 Если (!SpaceHandleCheck(baseSpace))
1227   Возвращает XR_ERROR_HANDLE_INVALID
1232 Если ((location == nullptr) || (location->type != XR_TYPE_SPACE_LOCATION))
1235   Возвращает XR_ERROR_VALIDATION_FAILURE
1238 Записывает в *location значение ActionPoseManager.GetEmulatedPoseForTime(space, baseSpace, time)
1240 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795100"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1243 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySpace(XrSpace space)
```

AST · строки 1243–1257

```
1245 Если (!SpaceHandleCheck(space))
1247   Возвращает XR_ERROR_HANDLE_INVALID
1250 Объявляет — const uint32 IndexToRemove = CurrentSession->ActiveSpaces.IndexOfByPredicate([space](const TUniquePtr<FOpenXREmulatedSpace>& EmulatedSpace) { return space == reinterpret_cast<XrSpace>(EmulatedSpace.Get()); });
1254 Вызывает CurrentSession->ActiveSpaces.RemoveAtSwap(IndexToRemove)
1256 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795101"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySpace::__anon04f214ec0702

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1251 · function

```
UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySpace::__anon04f214ec0702(const TUniquePtr<FOpenXREmulatedSpace>& EmulatedSpace)
```

Лямбда AST · строки 1251–1253

```
1250 Захват лямбды — [space]
1252 Возвращает space == reinterpret_cast<XrSpace>(EmulatedSpace.Get())
```

<a id="sym-795102"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1259 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

AST · строки 1259–1297

```
1261 Если (!InstanceHandleCheck(instance))
1263   Возвращает XR_ERROR_HANDLE_INVALID
1266 Если (!SystemIdCheck(systemId))
1268   Возвращает XR_ERROR_SYSTEM_INVALID
1271 Если (viewConfigurationTypeCountOutput == nullptr)
1274   Возвращает XR_ERROR_VALIDATION_FAILURE
1277 Если (viewConfigurationTypeCapacityInput == 0)
1279   Записывает в *viewConfigurationTypeCountOutput значение CaptureDecoder.GetViewConfigurationTypes().Num()
1281 Иначе
1283   Если (viewConfigurationTypes == nullptr)
1286     Возвращает XR_ERROR_VALIDATION_FAILURE
1289   Объявляет — const uint32 NumTypesToCopy = FMath::Min(viewConfigurationTypeCapacityInput, (uint32)CaptureDecoder.GetViewConfigurationTypes().Num());
1290   Записывает в *viewConfigurationTypeCountOutput значение NumTypesToCopy
1292   Вызывает FMemory::Memcpy(viewConfigurationTypes, CaptureDecoder.GetViewConfigurationTypes().GetData(), NumTypesToCopy * sizeof(XrViewConfigurationType))
1296 Возвращает XR_SUCCESS
```

<a id="sym-795103"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1299 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

AST · строки 1299–1333

```
1301 Если (!InstanceHandleCheck(instance))
1303   Возвращает XR_ERROR_HANDLE_INVALID
1306 Если (!SystemIdCheck(systemId))
1308   Возвращает XR_ERROR_SYSTEM_INVALID
1311 Если (!CaptureDecoder.GetViewConfigurationTypes().Contains(viewConfigurationType))
1313   Возвращает XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
1316 Если (!CaptureDecoder.GetViewConfigurationProperties().Contains(viewConfigurationType))
1320   Возвращает XR_ERROR_RUNTIME_FAILURE
1323 Если ((configurationProperties == nullptr) || (configurationProperties->type != XR_TYPE_VIEW_CONFIGURATION_PROPERTIES))
1327   Возвращает XR_ERROR_VALIDATION_FAILURE
1330 Записывает в *configurationProperties значение CaptureDecoder.GetViewConfigurationProperties()[viewConfigurationType]
1332 Возвращает XR_SUCCESS
```

<a id="sym-795104"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1335 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

AST · строки 1335–1385

```
1337 Если (!InstanceHandleCheck(instance))
1339   Возвращает XR_ERROR_HANDLE_INVALID
1342 Если (!SystemIdCheck(systemId))
1344   Возвращает XR_ERROR_SYSTEM_INVALID
1347 Если (!CaptureDecoder.GetViewConfigurationTypes().Contains(viewConfigurationType))
1349   Возвращает XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
1352 Если (!CaptureDecoder.GetViewConfigurationViews().Contains(viewConfigurationType))
1356   Возвращает XR_ERROR_RUNTIME_FAILURE
1359 Если (viewCountOutput == nullptr)
1361   Возвращает XR_ERROR_VALIDATION_FAILURE
1364 Объявляет — const TArray<XrViewConfigurationView>& CapturedViews = CaptureDecoder.GetViewConfigurationViews()[viewConfigurationType];
1366 Если (viewCapacityInput == 0)
1368   Записывает в *viewCountOutput значение CapturedViews.Num()
1370 Иначе
1372   Если (views == nullptr)
1374     Возвращает XR_ERROR_VALIDATION_FAILURE
1377   Объявляет — const uint32 NumViewsToCopy = FMath::Min(viewCapacityInput, (uint32)CapturedViews.Num());
1378   Записывает в *viewCountOutput значение NumViewsToCopy
1380   Вызывает FMemory::Memcpy(views, CapturedViews.GetData(), NumViewsToCopy * sizeof(XrViewConfigurationView))
1384 Возвращает XR_SUCCESS
```

<a id="sym-795105"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1387 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

AST · строки 1387–1420

```
1389 Если (!SessionHandleCheck(session))
1391   Возвращает XR_ERROR_HANDLE_INVALID
1394 Если (formatCountOutput == nullptr)
1396   Возвращает XR_ERROR_VALIDATION_FAILURE
1402 Если (formatCapacityInput == 0)
1404   Записывает в *formatCountOutput значение CaptureDecoder.GetSwapchainFormats().Num()
1406 Иначе
1408   Если (formats == nullptr)
1410     Возвращает XR_ERROR_VALIDATION_FAILURE
1413   Объявляет — const uint32 NumFormatsToCopy = FMath::Min(formatCapacityInput, (uint32)CaptureDecoder.GetSwapchainFormats().Num());
1414   Записывает в *formatCountOutput значение NumFormatsToCopy
1416   Вызывает FMemory::Memcpy(formats, CaptureDecoder.GetSwapchainFormats().GetData(), NumFormatsToCopy * sizeof(int64_t))
1419 Возвращает XR_SUCCESS
```

<a id="sym-795106"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1422 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

AST · строки 1422–1484

```
1424 Если (!SessionHandleCheck(session))
1426   Возвращает XR_ERROR_HANDLE_INVALID
1429 Если ((createInfo == nullptr) || (createInfo->type != XR_TYPE_SWAPCHAIN_CREATE_INFO) || (swapchain == nullptr))
1433   Возвращает XR_ERROR_VALIDATION_FAILURE
1437 Объявляет — FReadScopeLock SessionLock(SessionMutex);
1438 Если (!CurrentSession->bGraphicsBindingConfigured)
1440   Возвращает XR_ERROR_VALIDATION_FAILURE
1444 Если ((createInfo->sampleCount > 1) || (createInfo->faceCount > 1) || (createInfo->mipCount > 1))
1449   Возвращает XR_ERROR_RUNTIME_FAILURE
1452 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1454 Объявляет — TUniquePtr<FOpenXREmulatedSwapchain> NewSwapchain = MakeUnique<FOpenXREmulatedSwapchain>();
1456 Объявляет — static uint32 SwapchainCounter = 0;
1457 Объявляет — const uint32 SwapchainNum = SwapchainCounter++;
1459 Записывает в NewSwapchain->DebugName значение FString::Printf(TEXT("EmulatedSwapchain%d"), SwapchainNum)
1461 Объявляет — FRHITextureCreateDesc SwapchainImageDesc = createInfo->arraySize > 1 ? FRHITextureCreateDesc::Create2DArray(*NewSwapchain->DebugName).SetArraySize(createInfo->arraySize) : FRHITextureCreateDesc::Create2D(*NewSwapchain->DebugName);
1465 Вызывает SwapchainImageDesc.SetExtent(createInfo->width, createInfo->height)
1466 Вызывает SwapchainImageDesc.SetFormat(ConvertPlatformFormat(createInfo->format))
1468 Вызывает SwapchainImageDesc.SetFlags(ConvertXrSwapchainFlagsToTextureCreateFlags(createInfo))
1470 Цикл — for (uint32 SwapchainImageIndex = 0; SwapchainImageIndex < kEmulatedSwapchainLength; SwapchainImageIndex++)
1473   Объявляет — FTextureRHIRef NewImage = RHICmdList.CreateTexture(SwapchainImageDesc);
1474   Записывает в NewSwapchain->TextureList[SwapchainImageIndex] значение NewImage
1478 Записывает в *swapchain значение reinterpret_cast<XrSwapchain>(NewSwapchain.Get())
1479 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1480 Вызывает CurrentSession->ActiveSwapchains.Add(MoveTemp(NewSwapchain))
1483 Возвращает XR_SUCCESS
```

<a id="sym-795107"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1486 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySwapchain(XrSwapchain swapchain)
```

AST · строки 1486–1500

```
1488 Если (!SwapchainHandleCheck(swapchain))
1490   Возвращает XR_ERROR_HANDLE_INVALID
1493 Объявляет — const uint32 IndexToRemove = CurrentSession->ActiveSwapchains.IndexOfByPredicate([swapchain](const TUniquePtr<FOpenXREmulatedSwapchain>& EmulatedSwapchain) { return swapchain == reinterpret_cast<XrSwapchain>(EmulatedSwapchain.Get()); });
1497 Вызывает CurrentSession->ActiveSwapchains.RemoveAtSwap(IndexToRemove)
1499 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795108"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySwapchain::__anon04f214ec0802

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1494 · function

```
UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySwapchain::__anon04f214ec0802(const TUniquePtr<FOpenXREmulatedSwapchain>& EmulatedSwapchain)
```

Лямбда AST · строки 1494–1496

```
1493 Захват лямбды — [swapchain]
1495 Возвращает swapchain == reinterpret_cast<XrSwapchain>(EmulatedSwapchain.Get())
```

<a id="sym-795109"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1502 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

AST с фрагментами · строки 1502–1557

```
1504 Если (!SwapchainHandleCheck(swapchain))
1506   Возвращает XR_ERROR_HANDLE_INVALID
1509 Если (imageCountOutput == nullptr)
1511   Возвращает XR_ERROR_VALIDATION_FAILURE
1514 Объявляет — const FOpenXREmulatedSwapchain* EmulatedSwapchain = reinterpret_cast<FOpenXREmulatedSwapchain*>(swapchain);
1516 Если (imageCapacityInput == 0)
1518   Записывает в *imageCountOutput значение EmulatedSwapchain->TextureList.Num()
1520 Иначе
1522   Если (images == nullptr)
1524     Возвращает XR_ERROR_VALIDATION_FAILURE
1527   Объявляет — const uint32 NumImagesToCopy = FMath::Min(imageCapacityInput, (uint32)EmulatedSwapchain->TextureList.Num());
1528   Записывает в *imageCountOutput значение NumImagesToCopy
1530   Объявляет — XrStructureType BindingType = XR_TYPE_UNKNOWN;
1532   Объявляет — FReadScopeLock SessionLock(SessionMutex);
1533   Записывает в BindingType значение CurrentSession->GraphicsBinding.Base.type
1536   Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
1537     Если ((images->type == XR_TYPE_SWAPCHAIN_IMAGE_D3D12_KHR) && (BindingType == XR_TYPE_GRAPHICS_BINDING_D3D12_KHR))
1539       Объявляет — TArrayView<XrSwapchainImageD3D12KHR> OutImages((XrSwapchainImageD3D12KHR*)images, NumImagesToCopy);
1540       Объявляет — XrSwapchainImageD3D12KHR D3D12Image{};
1541       Записывает в D3D12Image.type значение XR_TYPE_SWAPCHAIN_IMAGE_D3D12_KHR
1543       Цикл — for (uint32 ImageIndex = 0; ImageIndex < NumImagesToCopy; ImageIndex++)
1545         Записывает в D3D12Image.texture значение (ID3D12Resource*)EmulatedSwapchain->TextureList[ImageIndex]->GetNativeResource()
1546         Записывает в OutImages[ImageIndex] значение D3D12Image
1549     Фрагмент с неоднозначным синтаксисом — else
1552   Возвращает XR_ERROR_RUNTIME_FAILURE
1556 Возвращает XR_SUCCESS
```

<a id="sym-795110"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1559 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

AST · строки 1559–1591

```
1561 Если (!SwapchainHandleCheck(swapchain))
1563   Возвращает XR_ERROR_HANDLE_INVALID
1566 Если ((acquireInfo != nullptr) && (acquireInfo->type != XR_TYPE_SWAPCHAIN_IMAGE_ACQUIRE_INFO))
1569   Возвращает XR_ERROR_VALIDATION_FAILURE
1572 Если (index == nullptr)
1574   Возвращает XR_ERROR_VALIDATION_FAILURE
1577 Объявляет — FOpenXREmulatedSwapchain* EmulatedSwapchain = reinterpret_cast<FOpenXREmulatedSwapchain*>(swapchain);
1579 Объявляет — const uint32 AcquireIndex = EmulatedSwapchain->LabelCounter++ % kEmulatedSwapchainLength;
1581 Если (EmulatedSwapchain->ImageStateList[AcquireIndex].APIState != FOpenXREmulatedSwapchain::ESwapchainImageAPIState::Released)
1583   Возвращает XR_ERROR_CALL_ORDER_INVALID
1586 Записывает в EmulatedSwapchain->ImageStateList[AcquireIndex].APIState значение FOpenXREmulatedSwapchain::ESwapchainImageAPIState::Acquired
1587 Записывает в EmulatedSwapchain->ImageStateList[AcquireIndex].AcquireTimeCycles значение FPlatformTime::Cycles()
1588 Записывает в *index значение AcquireIndex
1590 Возвращает XR_SUCCESS
```

<a id="sym-795111"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1593 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

AST · строки 1593–1631

```
1595 Если (!SwapchainHandleCheck(swapchain))
1597   Возвращает XR_ERROR_HANDLE_INVALID
1600 Если ((waitInfo != nullptr) && (waitInfo->type != XR_TYPE_SWAPCHAIN_IMAGE_WAIT_INFO))
1603   Возвращает XR_ERROR_VALIDATION_FAILURE
1606 Объявляет — FOpenXREmulatedSwapchain* EmulatedSwapchain = reinterpret_cast<FOpenXREmulatedSwapchain*>(swapchain);
1609 Объявляет — int32 WaitIndex = INDEX_NONE;
1610 Объявляет — int64 OldestAcquireTime = INT64_MAX;
1613 Цикл — for (uint32 ScanIndex = 0; ScanIndex < kEmulatedSwapchainLength; ScanIndex++)
1615   Если (EmulatedSwapchain->ImageStateList[ScanIndex].APIState == FOpenXREmulatedSwapchain::ESwapchainImageAPIState::Acquired && EmulatedSwapchain->ImageStateList[ScanIndex].AcquireTimeCycles < OldestAcquireTime)
1618     Записывает в WaitIndex значение ScanIndex
1619     Записывает в OldestAcquireTime значение EmulatedSwapchain->ImageStateList[ScanIndex].AcquireTimeCycles
1623 Если (WaitIndex == INDEX_NONE)
1625   Возвращает XR_ERROR_CALL_ORDER_INVALID
1628 Записывает в EmulatedSwapchain->ImageStateList[WaitIndex].APIState значение FOpenXREmulatedSwapchain::ESwapchainImageAPIState::Waited
1630 Возвращает XR_SUCCESS
```

<a id="sym-795112"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1633 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

AST · строки 1633–1671

```
1635 Если (!SwapchainHandleCheck(swapchain))
1637   Возвращает XR_ERROR_HANDLE_INVALID
1640 Если ((releaseInfo != nullptr) && (releaseInfo->type != XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO))
1643   Возвращает XR_ERROR_VALIDATION_FAILURE
1646 Объявляет — FOpenXREmulatedSwapchain* EmulatedSwapchain = reinterpret_cast<FOpenXREmulatedSwapchain*>(swapchain);
1649 Объявляет — uint32 ReleaseIndex = INDEX_NONE;
1650 Объявляет — int64 OldestAcquireTime = INT64_MAX;
1653 Цикл — for (uint32 ScanIndex = 0; ScanIndex < kEmulatedSwapchainLength; ScanIndex++)
1655   Если (EmulatedSwapchain->ImageStateList[ScanIndex].APIState == FOpenXREmulatedSwapchain::ESwapchainImageAPIState::Waited && EmulatedSwapchain->ImageStateList[ScanIndex].AcquireTimeCycles < OldestAcquireTime)
1658     Записывает в ReleaseIndex значение ScanIndex
1659     Записывает в OldestAcquireTime значение EmulatedSwapchain->ImageStateList[ScanIndex].AcquireTimeCycles
1663 Если (ReleaseIndex == INDEX_NONE)
1665   Возвращает XR_ERROR_CALL_ORDER_INVALID
1668 Записывает в EmulatedSwapchain->ImageStateList[ReleaseIndex].APIState значение FOpenXREmulatedSwapchain::ESwapchainImageAPIState::Released
1670 Возвращает XR_SUCCESS
```

<a id="sym-795113"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1673 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

AST · строки 1673–1708

```
1675 Если (!SessionHandleCheck(session))
1677   Возвращает XR_ERROR_HANDLE_INVALID
1680 Если ((beginInfo == nullptr) || (beginInfo->type != XR_TYPE_SESSION_BEGIN_INFO) || (!CaptureDecoder.GetViewConfigurationTypes().Contains(beginInfo->primaryViewConfigurationType)))
1685   Возвращает XR_ERROR_VALIDATION_FAILURE
1689 Объявляет — FReadScopeLock SessionLock(SessionMutex);
1690 Если (CurrentSession->CurrentSessionState != XR_SESSION_STATE_READY)
1692   Возвращает XR_ERROR_SESSION_NOT_READY
1695 Если (CurrentSession->bRunning)
1697   Возвращает XR_ERROR_SESSION_RUNNING
1702 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1703 Записывает в CurrentSession->ActiveViewConfigType значение beginInfo->primaryViewConfigurationType
1704 Записывает в CurrentSession->bRunning значение true
1707 Возвращает XR_SUCCESS
```

<a id="sym-795114"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1710 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEndSession(XrSession session)
```

AST · строки 1710–1752

```
1712 Если (!SessionHandleCheck(session))
1714   Возвращает XR_ERROR_HANDLE_INVALID
1718 Объявляет — FReadScopeLock SessionLock(SessionMutex);
1719 Если (CurrentSession->CurrentSessionState != XR_SESSION_STATE_STOPPING)
1721   Возвращает XR_ERROR_SESSION_NOT_STOPPING
1724 Если (!CurrentSession->bRunning)
1726   Возвращает XR_ERROR_SESSION_NOT_RUNNING
1731 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1732 Записывает в CurrentSession->bRunning значение false
1733 Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_IDLE)
1735 Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_IDLE))
1741 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1742 Если (CurrentSession->bExitRequested)
1744   Записывает в CurrentSession->bExitRequested значение false
1745   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_EXITING)
1746   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_EXITING))
1750 Возвращает XR_SUCCESS
```

<a id="sym-795115"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1754 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerRequestExitSession(XrSession session)
```

AST · строки 1754–1796

```
1756 Если (!SessionHandleCheck(session))
1758   Возвращает XR_ERROR_HANDLE_INVALID
1761 Если (!IsCurrentSessionRunning())
1763   Возвращает XR_ERROR_SESSION_NOT_RUNNING
1767 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1770 Записывает в CurrentSession->bExitRequested значение true
1772 Если (CurrentSession->CurrentSessionState == XR_SESSION_STATE_READY)
1775   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_SYNCHRONIZED)
1776   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_SYNCHRONIZED))
1778 Если (CurrentSession->CurrentSessionState == XR_SESSION_STATE_FOCUSED)
1780   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_VISIBLE)
1781   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_VISIBLE))
1783 Если (CurrentSession->CurrentSessionState == XR_SESSION_STATE_VISIBLE)
1785   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_SYNCHRONIZED)
1786   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_SYNCHRONIZED))
1788 Если (CurrentSession->CurrentSessionState == XR_SESSION_STATE_SYNCHRONIZED)
1790   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_STOPPING)
1791   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_STOPPING))
1795 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795116"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1802 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

AST · строки 1802–1855

```
1804 Если (!SessionHandleCheck(session))
1806   Возвращает XR_ERROR_HANDLE_INVALID
1809 Если ((frameWaitInfo != nullptr) && (frameWaitInfo->type != XR_TYPE_FRAME_WAIT_INFO))
1813   Возвращает XR_ERROR_VALIDATION_FAILURE
1816 Если ((frameState == nullptr) || (frameState->type != XR_TYPE_FRAME_STATE))
1819   Возвращает XR_ERROR_VALIDATION_FAILURE
1822 Если (!IsCurrentSessionRunning())
1824   Возвращает XR_ERROR_SESSION_NOT_RUNNING
1828 Если (CurrentSession->CurrentSessionState == XR_SESSION_STATE_READY)
1830   Объявляет — FWriteScopeLock SessionLock(SessionMutex);
1832   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_SYNCHRONIZED)
1833   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_SYNCHRONIZED))
1834   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_VISIBLE)
1835   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_VISIBLE))
1836   Вызывает UpdateSessionState(*CurrentSession, XR_SESSION_STATE_FOCUSED)
1837   Вызывает PendingApplicationUpdateQueue.Enqueue(FOpenXRUpdateEvent(XR_SESSION_STATE_FOCUSED))
1841 Вызывает CurrentSession->WaitFrameAdvanceEvent->Wait()
1844 Вызывает CurrentSession->WaitFrameFrameCounterPipe.Enqueue(++CurrentSession->WaitFrameCounter)
1847 Записывает в frameState->predictedDisplayPeriod значение 8300000
1848 Записывает в frameState->shouldRender значение XR_TRUE
1850 Записывает в frameState->predictedDisplayTime значение UETicksToXrTime(FDateTime::Now().GetTicks()) + (4 * frameState->predictedDisplayPeriod)
1852 Вызывает ActionPoseManager.AddEmulatedFrameTime(frameState->predictedDisplayTime, CurrentSession->WaitFrameCounter)
1854 Возвращает XR_SUCCESS
```

<a id="sym-795117"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1857 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

AST · строки 1857–1908

```
1859 Если (!SessionHandleCheck(session))
1861   Возвращает XR_ERROR_HANDLE_INVALID
1868 Если ((frameBeginInfo != nullptr) && (frameBeginInfo->type != XR_TYPE_FRAME_BEGIN_INFO))
1871   Вызывает CurrentSession->WaitFrameAdvanceEvent->Trigger()
1874   Возвращает XR_ERROR_VALIDATION_FAILURE
1877 Если (!IsCurrentSessionRunning())
1879   Вызывает CurrentSession->WaitFrameAdvanceEvent->Trigger()
1880   Возвращает XR_ERROR_SESSION_NOT_RUNNING
1884 Если (CurrentSession->WaitFrameFrameCounterPipe.IsEmpty())
1887   Возвращает XR_ERROR_CALL_ORDER_INVALID
1890 Если (!CurrentSession->WaitFrameFrameCounterPipe.Dequeue(CurrentSession->BeginFrameCounter))
1893   Вызывает checkf(0, TEXT("Failed to get frame counter from WaitFrame"))
1894   Возвращает XR_ERROR_RUNTIME_FAILURE
1898 Вызывает CurrentSession->WaitFrameAdvanceEvent->Trigger()
1903 Объявляет — const XrResult BeginFrameResult = (CurrentSession->FrameSubmitState == EFrameSubmissionState::FrameReadyToFinish) ? XR_FRAME_DISCARDED : XR_SUCCESS;
1905 Записывает в CurrentSession->FrameSubmitState значение EFrameSubmissionState::FrameReadyToFinish
1907 Возвращает BeginFrameResult
```

<a id="sym-795118"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1910 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

AST · строки 1910–1945

```
1912 Если (!SessionHandleCheck(session))
1914   Возвращает XR_ERROR_HANDLE_INVALID
1917 Если ((frameEndInfo == nullptr) || (frameEndInfo->type != XR_TYPE_FRAME_END_INFO))
1920   Возвращает XR_ERROR_VALIDATION_FAILURE
1925 Если (!CaptureDecoder.GetEnvironmentBlendModes().Contains(frameEndInfo->environmentBlendMode))
1927   Возвращает XR_ERROR_ENVIRONMENT_BLEND_MODE_UNSUPPORTED
1930 Если (CurrentSession->FrameSubmitState != EFrameSubmissionState::FrameReadyToFinish)
1932   Возвращает XR_ERROR_CALL_ORDER_INVALID
1934 Записывает в CurrentSession->FrameSubmitState значение EFrameSubmissionState::FrameReadyToBegin
1944 Возвращает XR_SUCCESS
```

<a id="sym-795119"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 1947 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

AST · строки 1947–2037

```
1949 Если (!SessionHandleCheck(session))
1951   Возвращает XR_ERROR_HANDLE_INVALID
1954 Если ((viewLocateInfo == nullptr) || (viewLocateInfo->type != XR_TYPE_VIEW_LOCATE_INFO))
1957   Возвращает XR_ERROR_VALIDATION_FAILURE
1960 Если ((viewState == nullptr) || (viewState->type != XR_TYPE_VIEW_STATE))
1963   Возвращает XR_ERROR_VALIDATION_FAILURE
1966 Если (viewCountOutput == nullptr)
1968   Возвращает XR_ERROR_VALIDATION_FAILURE
1971 Если (viewLocateInfo->displayTime == 0)
1974   Возвращает XR_ERROR_TIME_INVALID
1977 Если (!CaptureDecoder.GetViewConfigurationTypes().Contains(viewLocateInfo->viewConfigurationType))
1979   Возвращает XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
1982 Если (!SpaceHandleCheck(viewLocateInfo->space))
1984   Возвращает XR_ERROR_HANDLE_INVALID
1991 Объявляет — const FOpenXREmulatedSpace* EmulatedSpace = reinterpret_cast<FOpenXREmulatedSpace*>(viewLocateInfo->space);
1992 Если ((EmulatedSpace->SpaceType != FOpenXREmulatedSpace::ESpaceType::Reference) || (EmulatedSpace->RefSpaceType != XR_REFERENCE_SPACE_TYPE_VIEW))
1995   Возвращает XR_ERROR_RUNTIME_FAILURE
1999 Объявляет — const TMap<XrViewConfigurationType, TArray<FOpenXRLocateViewsPacket>>& ViewLocations = CaptureDecoder.GetViewLocations();
2001 Если (!ViewLocations.Contains(viewLocateInfo->viewConfigurationType))
2003   Возвращает XR_ERROR_RUNTIME_FAILURE
2006 Объявляет — const TArray<FOpenXRLocateViewsPacket>& ViewLocationHistoryForType = ViewLocations[viewLocateInfo->viewConfigurationType];
2009 Записывает в viewState->viewStateFlags значение XR_VIEW_STATE_ORIENTATION_VALID_BIT | XR_VIEW_STATE_POSITION_VALID_BIT | XR_VIEW_STATE_ORIENTATION_TRACKED_BIT | XR_VIEW_STATE_POSITION_TRACKED_BIT
2011 Если (viewCapacityInput == 0)
2013   Вызывает check(ViewLocationHistoryForType.Num() > 0)
2014   Записывает в *viewCountOutput значение ViewLocationHistoryForType[0].Views.Num()
2016 Иначе
2018   Если (viewCapacityInput < (uint32)ViewLocationHistoryForType[0].Views.Num())
2020     Возвращает XR_ERROR_SIZE_INSUFFICIENT
2023   Если (views == nullptr)
2025     Возвращает XR_ERROR_VALIDATION_FAILURE
2028   Объявляет — const uint32 NumViewsToCopy = FMath::Min(viewCapacityInput, (uint32)ViewLocationHistoryForType[0].Views.Num());
2029   Записывает в *viewCountOutput значение NumViewsToCopy
2031   Вызывает FMemory::Memcpy(views, ViewLocationHistoryForType[0].Views.GetData(), NumViewsToCopy * sizeof(XrView))
2036 Возвращает XR_SUCCESS
```

<a id="sym-795120"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2039 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

AST · строки 2039–2085

```
2041 Если (!InstanceHandleCheck(instance))
2043   Возвращает XR_ERROR_HANDLE_INVALID
2046 Если ((pathString == nullptr) || (path == nullptr))
2049   Возвращает XR_ERROR_VALIDATION_FAILURE
2052 Объявляет — XrPath* FoundPath = nullptr;
2054 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
2055 Записывает в FoundPath значение CurrentInstance->ANSIStringToPathMap.Find(pathString)
2058 Если (FoundPath != nullptr)
2060   Записывает в *path значение *FoundPath
2062 Иначе
2064   Объявляет — FOpenXREmulatedPath EmulatedPathString;
2065   Объявляет — const int32 PathLen = FCStringAnsi::Strlen(pathString);
2066   Если (PathLen > (XR_MAX_PATH_LENGTH - 1))
2068     Возвращает XR_ERROR_PATH_COUNT_EXCEEDED
2073   Вызывает FCStringAnsi::Strncpy(EmulatedPathString.GetData(), pathString, XR_MAX_PATH_LENGTH)
2075   Объявляет — FWriteScopeLock InstanceLock(InstanceMutex);
2076   Объявляет — const int32 AddedIndex = CurrentInstance->PathList.Add(MoveTemp(EmulatedPathString));
2077   Объявляет — const XrPath AddedPath = AddedIndex;
2078   Вызывает CurrentInstance->ANSIStringToPathMap.Add(pathString, AddedPath)
2079   Вызывает ActionPoseManager.RegisterEmulatedPath(FName(ANSI_TO_TCHAR(pathString)), AddedPath)
2080   Записывает в *path значение AddedPath
2084 Возвращает XR_SUCCESS
```

<a id="sym-795121"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerPathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2086 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

AST · строки 2086–2139

```
2088 Если (!InstanceHandleCheck(instance))
2090   Возвращает XR_ERROR_HANDLE_INVALID
2093 Если (path == XR_NULL_PATH)
2095   Возвращает XR_ERROR_PATH_INVALID
2098 Объявляет — const int32 PathIndex = path;
2100 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
2101 Если (PathIndex > CurrentInstance->PathList.Num())
2103   Возвращает XR_ERROR_PATH_INVALID
2107 Если (bufferCountOutput == nullptr)
2109   Возвращает XR_ERROR_VALIDATION_FAILURE
2112 Объявляет — int32 PathLen = 0;
2114 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
2115 Записывает в PathLen значение FCStringAnsi::Strlen(CurrentInstance->PathList[PathIndex].GetData()) + 1
2118 Записывает в *bufferCountOutput значение PathLen
2120 Если (bufferCapacityInput > 0)
2122   Если (buffer == nullptr)
2124     Возвращает XR_ERROR_VALIDATION_FAILURE
2127   Если (bufferCapacityInput < (uint32)PathLen)
2129     Возвращает XR_ERROR_SIZE_INSUFFICIENT
2133   Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
2134   Вызывает FCStringAnsi::Strncpy(buffer, CurrentInstance->PathList[PathIndex].GetData(), PathLen)
2138 Возвращает XR_SUCCESS
```

<a id="sym-795122"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2141 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

AST · строки 2141–2188

```
2143 Если (!InstanceHandleCheck(instance))
2145   Возвращает XR_ERROR_HANDLE_INVALID
2148 Если ((createInfo == nullptr) || (createInfo->type != XR_TYPE_ACTION_SET_CREATE_INFO) || (actionSet == nullptr))
2152   Возвращает XR_ERROR_VALIDATION_FAILURE
2155 Если (createInfo->actionSetName[0] == '\0')
2157   Возвращает XR_ERROR_NAME_INVALID
2160 Если (createInfo->localizedActionSetName[0] == '\0')
2162   Возвращает XR_ERROR_LOCALIZED_NAME_INVALID
2166 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
2167 Если (CurrentInstance->ActiveActionSetNames.Contains(&createInfo->actionSetName[0]))
2169   Возвращает XR_ERROR_NAME_DUPLICATED
2175 Объявляет — TUniquePtr<FOpenXREmulatedActionSet> ActionSet = MakeUnique<FOpenXREmulatedActionSet>();
2176 Записывает в ActionSet->Priority значение createInfo->priority
2177 Вызывает FCStringAnsi::Strncpy(ActionSet->ActionSetName.GetData(), createInfo->actionSetName, XR_MAX_ACTION_NAME_SIZE)
2178 Вызывает FCStringAnsi::Strncpy(ActionSet->LocalizedActionSetName.GetData(), createInfo->localizedActionSetName, XR_MAX_LOCALIZED_ACTION_NAME_SIZE)
2181 Объявляет — FWriteScopeLock InstanceLock(InstanceMutex);
2182 Вызывает CurrentInstance->ActiveActionSetNames.Add(ActionSet->ActionSetName.GetData())
2183 Вызывает CurrentInstance->ActiveActionSets.Add(MoveTemp(ActionSet))
2184 Записывает в *actionSet значение reinterpret_cast<XrActionSet>(CurrentInstance->ActiveActionSets.Last().Get())
2187 Возвращает XR_SUCCESS
```

<a id="sym-795123"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2190 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyActionSet(XrActionSet actionSet)
```

AST · строки 2190–2210

```
2192 Если (!ActionSetHandleCheck(actionSet))
2194   Возвращает XR_ERROR_HANDLE_INVALID
2197 Объявляет — FOpenXREmulatedActionSet* EmulatedActionSet = reinterpret_cast<FOpenXREmulatedActionSet*>(actionSet);
2198 Перебор — for (const TUniquePtr<FOpenXREmulatedAction>& EmulatedAction : EmulatedActionSet->Actions)
2200   Вызывает CurrentInstance->AllActiveActions.RemoveSwap(reinterpret_cast<XrAction>(EmulatedAction.Get()))
2203 Объявляет — const uint32 IndexToRemove = CurrentInstance->ActiveActionSets.IndexOfByPredicate([actionSet](const TUniquePtr<FOpenXREmulatedActionSet>& EmulatedActionSet) { return actionSet == reinterpret_cast<XrActionSet>(EmulatedActionSet.Get()); });
2207 Вызывает CurrentInstance->ActiveActionSets.RemoveAtSwap(IndexToRemove)
2209 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795124"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyActionSet::__anon04f214ec0902

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2204 · function

```
UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyActionSet::__anon04f214ec0902(const TUniquePtr<FOpenXREmulatedActionSet>& EmulatedActionSet)
```

Лямбда AST · строки 2204–2206

```
2203 Захват лямбды — [actionSet]
2205 Возвращает actionSet == reinterpret_cast<XrActionSet>(EmulatedActionSet.Get())
```

<a id="sym-795125"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2212 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

AST · строки 2212–2288

```
2214 Если (!ActionSetHandleCheck(actionSet))
2216   Возвращает XR_ERROR_HANDLE_INVALID
2219 Если ((createInfo == nullptr) || (createInfo->type != XR_TYPE_ACTION_CREATE_INFO) || (action == nullptr))
2223   Возвращает XR_ERROR_VALIDATION_FAILURE
2226 Если (createInfo->actionName[0] == '\0')
2228   Возвращает XR_ERROR_NAME_INVALID
2231 Если (createInfo->localizedActionName[0] == '\0')
2233   Возвращает XR_ERROR_LOCALIZED_NAME_INVALID
2239 Если ((createInfo->actionType != XR_ACTION_TYPE_BOOLEAN_INPUT) && (createInfo->actionType != XR_ACTION_TYPE_FLOAT_INPUT) && (createInfo->actionType != XR_ACTION_TYPE_VECTOR2F_INPUT) && (createInfo->actionType != XR_ACTION_TYPE_POSE_INPUT) && (createInfo->actionType != XR_ACTION_TYPE_VIBRATION_OUTPUT))
2245   Возвращает XR_ERROR_VALIDATION_FAILURE
2248 Если ((createInfo->countSubactionPaths != 0) && (createInfo->subactionPaths == nullptr))
2250   Возвращает XR_ERROR_VALIDATION_FAILURE
2253 Объявляет — FOpenXREmulatedActionSet* EmulatedActionSet = reinterpret_cast<FOpenXREmulatedActionSet*>(actionSet);
2255 Если (EmulatedActionSet->bAttached)
2257   Возвращает XR_ERROR_ACTIONSETS_ALREADY_ATTACHED
2261 Объявляет — FReadScopeLock InstanceLock(InstanceMutex);
2262 Если (EmulatedActionSet->ActionNames.Contains(&createInfo->actionName[0]))
2264   Возвращает XR_ERROR_NAME_DUPLICATED
2268 Объявляет — TUniquePtr<FOpenXREmulatedAction> Action = MakeUnique<FOpenXREmulatedAction>();
2270 Записывает в Action->OwningActionSet значение EmulatedActionSet
2271 Записывает в Action->ActionType значение createInfo->actionType
2272 Вызывает FCStringAnsi::Strncpy(Action->ActionName.GetData(), createInfo->actionName, XR_MAX_ACTION_NAME_SIZE)
2273 Вызывает FCStringAnsi::Strncpy(Action->LocalizedActionName.GetData(), createInfo->localizedActionName, XR_MAX_LOCALIZED_ACTION_NAME_SIZE)
2274 Вызывает Action->SubactionPaths.Append(createInfo->subactionPaths, createInfo->countSubactionPaths)
2276 Записывает в *action значение reinterpret_cast<XrAction>(Action.Get())
2279 Объявляет — FWriteScopeLock InstanceLock(InstanceMutex);
2280 Вызывает EmulatedActionSet->ActionNames.Add(Action->ActionName.GetData())
2281 Вызывает EmulatedActionSet->Actions.Add(MoveTemp(Action))
2282 Вызывает CurrentInstance->AllActiveActions.Add(*action)
2284 Вызывает ActionPoseManager.RegisterEmulatedAction(FName(ANSI_TO_TCHAR(createInfo->actionName)), *action, createInfo->actionType)
2287 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795126"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2290 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyAction(XrAction action)
```

AST · строки 2290–2311

```
2292 Если (!ActionHandleCheck(action))
2294   Возвращает XR_ERROR_HANDLE_INVALID
2297 Объявляет — FOpenXREmulatedActionSet* EmulatedActionSet = reinterpret_cast<FOpenXREmulatedAction*>(action)->OwningActionSet;
2298 Объявляет — const uint32 IndexToRemove = EmulatedActionSet->Actions.IndexOfByPredicate([action](const TUniquePtr<FOpenXREmulatedAction>& EmulatedAction) { return action == reinterpret_cast<XrAction>(EmulatedAction.Get()); });
2302 Вызывает EmulatedActionSet->Actions.RemoveAtSwap(IndexToRemove)
2305 Объявляет — FWriteScopeLock InstanceLock(InstanceMutex);
2306 Вызывает CurrentInstance->AllActiveActions.RemoveSwap(action)
2310 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-795127"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyAction::__anon04f214ec0a02

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2299 · function

```
UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyAction::__anon04f214ec0a02(const TUniquePtr<FOpenXREmulatedAction>& EmulatedAction)
```

Лямбда AST · строки 2299–2301

```
2298 Захват лямбды — [action]
2300 Возвращает action == reinterpret_cast<XrAction>(EmulatedAction.Get())
```

<a id="sym-795128"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2313 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

AST · строки 2313–2330

```
2315 Если (!InstanceHandleCheck(instance))
2317   Возвращает XR_ERROR_HANDLE_INVALID
2320 Если ((suggestedBindings == nullptr) || (suggestedBindings->type != XR_TYPE_INTERACTION_PROFILE_SUGGESTED_BINDING))
2323   Возвращает XR_ERROR_VALIDATION_FAILURE
2329 Возвращает XR_SUCCESS
```

<a id="sym-795129"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2332 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

AST · строки 2332–2387

```
2334 Если (!SessionHandleCheck(session))
2336   Возвращает XR_ERROR_HANDLE_INVALID
2339 Если ((attachInfo == nullptr) || (attachInfo->type != XR_TYPE_SESSION_ACTION_SETS_ATTACH_INFO) || (attachInfo->countActionSets == 0) || (attachInfo->actionSets == nullptr))
2344   Возвращает XR_ERROR_VALIDATION_FAILURE
2348 Объявляет — FReadScopeLock SessionLock(SessionMutex);
2349 Если (CurrentSession->bActionSetsAttached)
2351   Возвращает XR_ERROR_ACTIONSETS_ALREADY_ATTACHED
2357 Объявляет — TSet<XrActionSet> AttachedActionSets;
2358 Объявляет — TSet<XrAction> AttachedActions;
2360 Цикл — for (uint32 ActionSetIndex = 0; ActionSetIndex < attachInfo->countActionSets; ActionSetIndex++)
2362   Если (!ActionSetHandleCheck(attachInfo->actionSets[ActionSetIndex]))
2364     Возвращает XR_ERROR_HANDLE_INVALID
2367   Вызывает AttachedActionSets.Add(attachInfo->actionSets[ActionSetIndex])
2369   Объявляет — FOpenXREmulatedActionSet* EmulatedActionSet = reinterpret_cast<FOpenXREmulatedActionSet*>(attachInfo->actionSets[ActionSetIndex]);
2370   Вызывает check(!EmulatedActionSet->bAttached)
2371   Записывает в EmulatedActionSet->bAttached значение true
2373   Перебор — for (const TUniquePtr<FOpenXREmulatedAction>& Action : EmulatedActionSet->Actions)
2375     Вызывает AttachedActions.Add(reinterpret_cast<XrAction>(Action.Get()))
2380 Объявляет — FWriteScopeLock SessionLock(SessionMutex);
2381 Записывает в CurrentSession->bActionSetsAttached значение true
2382 Записывает в CurrentSession->AttachedActionSets значение MoveTemp(AttachedActionSets)
2383 Записывает в CurrentSession->AttachedActions значение MoveTemp(AttachedActions)
2386 Возвращает XR_SUCCESS
```

<a id="sym-795130"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2389 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

AST · строки 2389–2411

```
2391 Если (!SessionHandleCheck(session))
2393   Возвращает XR_ERROR_HANDLE_INVALID
2396 Если (topLevelUserPath == XR_NULL_PATH)
2398   Возвращает XR_ERROR_PATH_INVALID
2401 Если ((interactionProfile == nullptr) || (interactionProfile->type != XR_TYPE_INTERACTION_PROFILE_STATE))
2404   Возвращает XR_ERROR_VALIDATION_FAILURE
2408 Записывает в interactionProfile->interactionProfile значение XR_NULL_PATH
2410 Возвращает XR_SUCCESS
```

<a id="sym-795131"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2413 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

AST · строки 2413–2438

```
2415 Если (!SessionHandleCheck(session))
2417   Возвращает XR_ERROR_HANDLE_INVALID
2420 Если ((getInfo == nullptr) || (getInfo->type != XR_TYPE_ACTION_STATE_GET_INFO))
2423   Возвращает XR_ERROR_VALIDATION_FAILURE
2426 Если ((state == nullptr) || (state->type != XR_TYPE_ACTION_STATE_BOOLEAN))
2429   Возвращает XR_ERROR_VALIDATION_FAILURE
2435 Записывает в *state значение ActionPoseManager.GetEmulatedActionStateBoolean(getInfo, UETicksToXrTime(LastSyncTimeTicks))
2437 Возвращает XR_SUCCESS
```

<a id="sym-795132"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2440 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

AST · строки 2440–2465

```
2442 Если (!SessionHandleCheck(session))
2444   Возвращает XR_ERROR_HANDLE_INVALID
2447 Если ((getInfo == nullptr) || (getInfo->type != XR_TYPE_ACTION_STATE_GET_INFO))
2450   Возвращает XR_ERROR_VALIDATION_FAILURE
2453 Если ((state == nullptr) || (state->type != XR_TYPE_ACTION_STATE_FLOAT))
2456   Возвращает XR_ERROR_VALIDATION_FAILURE
2462 Записывает в *state значение ActionPoseManager.GetEmulatedActionStateFloat(getInfo, UETicksToXrTime(LastSyncTimeTicks))
2464 Возвращает XR_SUCCESS
```

<a id="sym-795133"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2467 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

AST · строки 2467–2493

```
2469 Если (!SessionHandleCheck(session))
2471   Возвращает XR_ERROR_HANDLE_INVALID
2474 Если ((getInfo == nullptr) || (getInfo->type != XR_TYPE_ACTION_STATE_GET_INFO))
2477   Возвращает XR_ERROR_VALIDATION_FAILURE
2480 Если ((state == nullptr) || (state->type != XR_TYPE_ACTION_STATE_VECTOR2F))
2483   Возвращает XR_ERROR_VALIDATION_FAILURE
2489 Записывает в *state значение ActionPoseManager.GetEmulatedActionStateVector2f(getInfo, UETicksToXrTime(LastSyncTimeTicks))
2492 Возвращает XR_SUCCESS
```

<a id="sym-795134"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2495 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

AST · строки 2495–2536

```
2497 Если (!SessionHandleCheck(session))
2499   Возвращает XR_ERROR_HANDLE_INVALID
2502 Если ((getInfo == nullptr) || (getInfo->type != XR_TYPE_ACTION_STATE_GET_INFO))
2505   Возвращает XR_ERROR_VALIDATION_FAILURE
2508 Если ((state == nullptr) || (state->type != XR_TYPE_ACTION_STATE_POSE))
2511   Возвращает XR_ERROR_VALIDATION_FAILURE
2514 Если (!ActionHandleCheck(getInfo->action))
2516   Вызывает UE_LOGF(LogXRScribeEmulate, Error, "GetActionStatePose: unknown action")
2517   Возвращает XR_ERROR_VALIDATION_FAILURE
2520 Объявляет — FOpenXREmulatedAction* Action = reinterpret_cast<FOpenXREmulatedAction*>(getInfo->action);
2521 Если (!Action->OwningActionSet->bAttached)
2523   Возвращает XR_ERROR_ACTIONSET_NOT_ATTACHED
2526 Если (Action->ActionType != XR_ACTION_TYPE_POSE_INPUT)
2528   Возвращает XR_ERROR_ACTION_TYPE_MISMATCH
2533 Записывает в state->isActive значение ActionPoseManager.DoesActionContainPoseHistory(Action->ActionName)
2535 Возвращает XR_SUCCESS
```

<a id="sym-795135"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2538 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

AST · строки 2538–2579

```
2540 Если (!SessionHandleCheck(session))
2542   Возвращает XR_ERROR_HANDLE_INVALID
2545 Если ((syncInfo == nullptr) || (syncInfo->type != XR_TYPE_ACTIONS_SYNC_INFO))
2548   Возвращает XR_ERROR_VALIDATION_FAILURE
2552 Объявляет — FReadScopeLock SessionLock(SessionMutex);
2553 Если (CurrentSession->CurrentSessionState != XR_SESSION_STATE_FOCUSED)
2555   Возвращает XR_SESSION_NOT_FOCUSED
2559 Объявляет — TSet<XrActionSet> AttachedActionSets;
2561 Объявляет — FReadScopeLock SessionLock(SessionMutex);
2562 Записывает в AttachedActionSets значение CurrentSession->AttachedActionSets
2564 Цикл — for (uint32 ActionSetIndex = 0; ActionSetIndex < syncInfo->countActiveActionSets; ActionSetIndex++)
2566   Если (!AttachedActionSets.Contains(syncInfo->activeActionSets[ActionSetIndex].actionSet))
2568     Возвращает XR_ERROR_ACTIONSET_NOT_ATTACHED
2576 Записывает в LastSyncTimeTicks значение FDateTime::Now().GetTicks()
2578 Возвращает XR_SUCCESS
```

<a id="sym-795136"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2581 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::EnumerateBoundSourcesForAction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2581–2584

```
2583 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::EnumerateBoundSourcesForAction)
```

<a id="sym-795137"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2585 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::GetInputSourceLocalizedName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2585–2588

```
2587 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::GetInputSourceLocalizedName)
```

<a id="sym-795138"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2591 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

AST · строки 2591–2599

```
2593 Если (!SessionHandleCheck(session))
2595   Возвращает XR_ERROR_HANDLE_INVALID
2598 Возвращает XR_SUCCESS
```

<a id="sym-795139"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2601 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

AST · строки 2601–2609

```
2603 Если (!SessionHandleCheck(session))
2605   Возвращает XR_ERROR_HANDLE_INVALID
2608 Возвращает XR_SUCCESS
```

<a id="sym-795140"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2614 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerInitializeLoaderKHR(const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::InitializeLoaderKHR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2614–2619

```
2618 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::InitializeLoaderKHR)
```

<a id="sym-795141"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2624 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVisibilityMaskKHR(XrSession session,XrViewConfigurationType viewConfigurationType,uint32_t viewIndex,XrVisibilityMaskTypeKHR visibilityMaskType,XrVisibilityMaskKHR * visibilityMask)
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::GetVisibilityMaskKHR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2624–2628

```
2627 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::GetVisibilityMaskKHR)
```

<a id="sym-795142"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2632 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D11GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::GetD3D11GraphicsRequirementsKHR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2632–2635

```
2634 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::GetD3D11GraphicsRequirementsKHR)
```

<a id="sym-795143"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2640 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D12GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

AST · строки 2640–2675

```
2642 Если (!InstanceHandleCheck(instance))
2644   Возвращает XR_ERROR_HANDLE_INVALID
2647 Если (!SystemIdCheck(systemId))
2649   Возвращает XR_ERROR_SYSTEM_INVALID
2652 Если ((graphicsRequirements == nullptr) || (graphicsRequirements->type != XR_TYPE_GRAPHICS_REQUIREMENTS_D3D12_KHR))
2655   Возвращает XR_ERROR_VALIDATION_FAILURE
2658 Если (GDynamicRHI != nullptr)
2660   Записывает в graphicsRequirements->adapterLuid значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()->GetAdapterLuid()
2662 Иначе
2664   Записывает в graphicsRequirements->adapterLuid значение {}
2667 Записывает в graphicsRequirements->minFeatureLevel значение D3D_FEATURE_LEVEL_12_0
2670 Объявляет — FWriteScopeLock InstanceLock(InstanceMutex);
2671 Вызывает CurrentInstance->ValidGraphicsBindingTypes.Add(XR_TYPE_GRAPHICS_BINDING_D3D12_KHR, systemId)
2674 Возвращает XR_SUCCESS
```

<a id="sym-795144"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetOpenGLGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2680 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetOpenGLGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsOpenGLKHR * graphicsRequirements)
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::GetOpenGLGraphicsRequirementsKHR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2680–2683

```
2682 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::GetOpenGLGraphicsRequirementsKHR)
```

<a id="sym-795145"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVulkanGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeEmulationLayer.cpp, строка 2688 · function

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVulkanGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsVulkanKHR * graphicsRequirements)
```

Возвращает результат UnsupportedFuncPlaceholder с аргументами EOpenXRAPIPacketId::GetVulkanGraphicsRequirementsKHR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2688–2691

```
2690 Возвращает UnsupportedFuncPlaceholder(EOpenXRAPIPacketId::GetVulkanGraphicsRequirementsKHR)
```

<a id="sym-795146"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 8 · function

```
FArchive & operator <<(FArchive & Ar,XrApiLayerProperties & LayerProperty)
```

Границы Ctags · строки 8–12

```
10 Вызывает Ar.Serialize(static_cast<void*>(&LayerProperty), sizeof(LayerProperty))
11 Возвращает Ar
```

<a id="sym-795147"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 14 · function

```
FArchive & operator <<(FArchive & Ar,XrExtensionProperties & ExtensionProperty)
```

Границы Ctags · строки 14–18

```
16 Вызывает Ar.Serialize(static_cast<void*>(&ExtensionProperty), sizeof(ExtensionProperty))
17 Возвращает Ar
```

<a id="sym-795148"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 20 · function

```
FArchive & operator <<(FArchive & Ar,XrApplicationInfo & ApplicationInfo)
```

Границы Ctags · строки 20–24

```
22 Вызывает Ar.Serialize(static_cast<void*>(&ApplicationInfo), sizeof(ApplicationInfo))
23 Возвращает Ar
```

<a id="sym-795149"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 26 · function

```
FArchive & operator <<(FArchive & Ar,XrInstanceProperties & InstanceProperties)
```

Границы Ctags · строки 26–30

```
28 Вызывает Ar.Serialize(static_cast<void*>(&InstanceProperties), sizeof(InstanceProperties))
29 Возвращает Ar
```

<a id="sym-795150"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,XrSystemGetInfo & SystemGetInfo)
```

Границы Ctags · строки 32–36

```
34 Вызывает Ar.Serialize(static_cast<void*>(&SystemGetInfo), sizeof(SystemGetInfo))
35 Возвращает Ar
```

<a id="sym-795151"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 38 · function

```
FArchive & operator <<(FArchive & Ar,XrSystemProperties & SystemProperties)
```

Границы Ctags · строки 38–42

```
40 Вызывает Ar.Serialize(static_cast<void*>(&SystemProperties), sizeof(SystemProperties))
41 Возвращает Ar
```

<a id="sym-795152"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 44 · function

```
FArchive & operator <<(FArchive & Ar,XrSessionCreateInfo & SessionCreateInfo)
```

Границы Ctags · строки 44–48

```
46 Вызывает Ar.Serialize(static_cast<void*>(&SessionCreateInfo), sizeof(SessionCreateInfo))
47 Возвращает Ar
```

<a id="sym-795153"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 50 · function

```
FArchive & operator <<(FArchive & Ar,XrReferenceSpaceCreateInfo & ReferenceSpaceCreateInfo)
```

Границы Ctags · строки 50–54

```
52 Вызывает Ar.Serialize(static_cast<void*>(&ReferenceSpaceCreateInfo), sizeof(ReferenceSpaceCreateInfo))
53 Возвращает Ar
```

<a id="sym-795154"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 56 · function

```
FArchive & operator <<(FArchive & Ar,XrActionSpaceCreateInfo & ActionSpaceCreateInfo)
```

Границы Ctags · строки 56–60

```
58 Вызывает Ar.Serialize(static_cast<void*>(&ActionSpaceCreateInfo), sizeof(ActionSpaceCreateInfo))
59 Возвращает Ar
```

<a id="sym-795155"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 62 · function

```
FArchive & operator <<(FArchive & Ar,XrExtent2Df & Extent)
```

Границы Ctags · строки 62–67

```
64 Операция — Ar << Extent.width
65 Операция — Ar << Extent.height
66 Возвращает Ar
```

<a id="sym-795156"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 69 · function

```
FArchive & operator <<(FArchive & Ar,XrSpaceLocation & Location)
```

Границы Ctags · строки 69–73

```
71 Вызывает Ar.Serialize(static_cast<void*>(&Location), sizeof(Location))
72 Возвращает Ar
```

<a id="sym-795157"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 75 · function

```
FArchive & operator <<(FArchive & Ar,XrViewConfigurationProperties & ConfigurationProperties)
```

Границы Ctags · строки 75–79

```
77 Вызывает Ar.Serialize(static_cast<void*>(&ConfigurationProperties), sizeof(ConfigurationProperties))
78 Возвращает Ar
```

<a id="sym-795158"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 81 · function

```
FArchive & operator <<(FArchive & Ar,XrViewConfigurationView & ConfigurationView)
```

Границы Ctags · строки 81–85

```
83 Вызывает Ar.Serialize(static_cast<void*>(&ConfigurationView), sizeof(ConfigurationView))
84 Возвращает Ar
```

<a id="sym-795159"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 87 · function

```
FArchive & operator <<(FArchive & Ar,XrSwapchainCreateInfo & SwapchainCreateInfo)
```

Границы Ctags · строки 87–91

```
89 Вызывает Ar.Serialize(static_cast<void*>(&SwapchainCreateInfo), sizeof(SwapchainCreateInfo))
90 Возвращает Ar
```

<a id="sym-795160"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 93 · function

```
FArchive & operator <<(FArchive & Ar,XrSwapchainImageBaseHeader & Image)
```

Границы Ctags · строки 93–97

```
95 Вызывает Ar.Serialize(static_cast<void*>(&Image), sizeof(Image))
96 Возвращает Ar
```

<a id="sym-795161"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 99 · function

```
FArchive & operator <<(FArchive & Ar,XrSwapchainImageAcquireInfo & AcquireInfo)
```

Границы Ctags · строки 99–103

```
101 Вызывает Ar.Serialize(static_cast<void*>(&AcquireInfo), sizeof(AcquireInfo))
102 Возвращает Ar
```

<a id="sym-795162"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 105 · function

```
FArchive & operator <<(FArchive & Ar,XrSwapchainImageWaitInfo & WaitInfo)
```

Границы Ctags · строки 105–109

```
107 Вызывает Ar.Serialize(static_cast<void*>(&WaitInfo), sizeof(WaitInfo))
108 Возвращает Ar
```

<a id="sym-795163"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 111 · function

```
FArchive & operator <<(FArchive & Ar,XrSwapchainImageReleaseInfo & ReleaseInfo)
```

Границы Ctags · строки 111–115

```
113 Вызывает Ar.Serialize(static_cast<void*>(&ReleaseInfo), sizeof(ReleaseInfo))
114 Возвращает Ar
```

<a id="sym-795164"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 117 · function

```
FArchive & operator <<(FArchive & Ar,XrSessionBeginInfo & SessionBeginInfo)
```

Границы Ctags · строки 117–121

```
119 Вызывает Ar.Serialize(static_cast<void*>(&SessionBeginInfo), sizeof(SessionBeginInfo))
120 Возвращает Ar
```

<a id="sym-795165"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 123 · function

```
FArchive & operator <<(FArchive & Ar,XrFrameWaitInfo & FrameWaitInfo)
```

Границы Ctags · строки 123–127

```
125 Вызывает Ar.Serialize(static_cast<void*>(&FrameWaitInfo), sizeof(FrameWaitInfo))
126 Возвращает Ar
```

<a id="sym-795166"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 129 · function

```
FArchive & operator <<(FArchive & Ar,XrFrameState & FrameState)
```

Границы Ctags · строки 129–133

```
131 Вызывает Ar.Serialize(static_cast<void*>(&FrameState), sizeof(FrameState))
132 Возвращает Ar
```

<a id="sym-795167"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 135 · function

```
FArchive & operator <<(FArchive & Ar,XrFrameBeginInfo & FrameBeginInfo)
```

Границы Ctags · строки 135–139

```
137 Вызывает Ar.Serialize(static_cast<void*>(&FrameBeginInfo), sizeof(FrameBeginInfo))
138 Возвращает Ar
```

<a id="sym-795168"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 141 · function

```
FArchive & operator <<(FArchive & Ar,XrCompositionLayerBaseHeader & LayerBase)
```

Границы Ctags · строки 141–145

```
143 Вызывает Ar.Serialize(static_cast<void*>(&LayerBase), sizeof(LayerBase))
144 Возвращает Ar
```

<a id="sym-795169"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 147 · function

```
FArchive & operator <<(FArchive & Ar,XrCompositionLayerQuad & LayerQuad)
```

Границы Ctags · строки 147–151

```
149 Вызывает Ar.Serialize(static_cast<void*>(&LayerQuad), sizeof(LayerQuad))
150 Возвращает Ar
```

<a id="sym-795170"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 153 · function

```
FArchive & operator <<(FArchive & Ar,XrCompositionLayerProjection & LayerProjection)
```

Границы Ctags · строки 153–157

```
155 Вызывает Ar.Serialize(static_cast<void*>(&LayerProjection), sizeof(LayerProjection))
156 Возвращает Ar
```

<a id="sym-795171"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 159 · function

```
FArchive & operator <<(FArchive & Ar,XrCompositionLayerProjectionView & LayerProjectionView)
```

Границы Ctags · строки 159–163

```
161 Вызывает Ar.Serialize(static_cast<void*>(&LayerProjectionView), sizeof(LayerProjectionView))
162 Возвращает Ar
```

<a id="sym-795172"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 165 · function

```
FArchive & operator <<(FArchive & Ar,XrViewLocateInfo & ViewLocateInfo)
```

Границы Ctags · строки 165–169

```
167 Вызывает Ar.Serialize(static_cast<void*>(&ViewLocateInfo), sizeof(ViewLocateInfo))
168 Возвращает Ar
```

<a id="sym-795173"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 171 · function

```
FArchive & operator <<(FArchive & Ar,XrViewState & ViewState)
```

Границы Ctags · строки 171–175

```
173 Вызывает Ar.Serialize(static_cast<void*>(&ViewState), sizeof(ViewState))
174 Возвращает Ar
```

<a id="sym-795174"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 177 · function

```
FArchive & operator <<(FArchive & Ar,XrView & View)
```

Границы Ctags · строки 177–181

```
179 Вызывает Ar.Serialize(static_cast<void*>(&View), sizeof(View))
180 Возвращает Ar
```

<a id="sym-795175"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 183 · function

```
FArchive & operator <<(FArchive & Ar,XrActionSetCreateInfo & ActionSetCreateInfo)
```

Границы Ctags · строки 183–187

```
185 Вызывает Ar.Serialize(static_cast<void*>(&ActionSetCreateInfo), sizeof(ActionSetCreateInfo))
186 Возвращает Ar
```

<a id="sym-795176"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 189 · function

```
FArchive & operator <<(FArchive & Ar,XrActionSuggestedBinding & ActionSuggestedBinding)
```

Границы Ctags · строки 189–193

```
191 Вызывает Ar.Serialize(static_cast<void*>(&ActionSuggestedBinding), sizeof(ActionSuggestedBinding))
192 Возвращает Ar
```

<a id="sym-795177"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 195 · function

```
FArchive & operator <<(FArchive & Ar,XrInteractionProfileState & InteractionProfile)
```

Границы Ctags · строки 195–199

```
197 Вызывает Ar.Serialize(static_cast<void*>(&InteractionProfile), sizeof(InteractionProfile))
198 Возвращает Ar
```

<a id="sym-795178"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 201 · function

```
FArchive & operator <<(FArchive & Ar,XrActionStateGetInfo & GetInfo)
```

Границы Ctags · строки 201–205

```
203 Вызывает Ar.Serialize(static_cast<void*>(&GetInfo), sizeof(GetInfo))
204 Возвращает Ar
```

<a id="sym-795179"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 207 · function

```
FArchive & operator <<(FArchive & Ar,XrActionStateBoolean & BooleanState)
```

Границы Ctags · строки 207–211

```
209 Вызывает Ar.Serialize(static_cast<void*>(&BooleanState), sizeof(BooleanState))
210 Возвращает Ar
```

<a id="sym-795180"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 213 · function

```
FArchive & operator <<(FArchive & Ar,XrActionStateFloat & FloatState)
```

Границы Ctags · строки 213–217

```
215 Вызывает Ar.Serialize(static_cast<void*>(&FloatState), sizeof(FloatState))
216 Возвращает Ar
```

<a id="sym-795181"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 219 · function

```
FArchive & operator <<(FArchive & Ar,XrActionStateVector2f & Vector2fState)
```

Границы Ctags · строки 219–223

```
221 Вызывает Ar.Serialize(static_cast<void*>(&Vector2fState), sizeof(Vector2fState))
222 Возвращает Ar
```

<a id="sym-795182"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 225 · function

```
FArchive & operator <<(FArchive & Ar,XrActionStatePose & PoseState)
```

Границы Ctags · строки 225–229

```
227 Вызывает Ar.Serialize(static_cast<void*>(&PoseState), sizeof(PoseState))
228 Возвращает Ar
```

<a id="sym-795183"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 231 · function

```
FArchive & operator <<(FArchive & Ar,XrActiveActionSet & ActiveActionSet)
```

Границы Ctags · строки 231–235

```
233 Вызывает Ar.Serialize(static_cast<void*>(&ActiveActionSet), sizeof(ActiveActionSet))
234 Возвращает Ar
```

<a id="sym-795184"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 237 · function

```
FArchive & operator <<(FArchive & Ar,XrBoundSourcesForActionEnumerateInfo & EnumerateInfo)
```

Границы Ctags · строки 237–241

```
239 Вызывает Ar.Serialize(static_cast<void*>(&EnumerateInfo), sizeof(EnumerateInfo))
240 Возвращает Ar
```

<a id="sym-795185"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 243 · function

```
FArchive & operator <<(FArchive & Ar,XrInputSourceLocalizedNameGetInfo & NameGetInfo)
```

Границы Ctags · строки 243–247

```
245 Вызывает Ar.Serialize(static_cast<void*>(&NameGetInfo), sizeof(NameGetInfo))
246 Возвращает Ar
```

<a id="sym-795186"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 249 · function

```
FArchive & operator <<(FArchive & Ar,XrHapticActionInfo & HapticActionInfo)
```

Границы Ctags · строки 249–253

```
251 Вызывает Ar.Serialize(static_cast<void*>(&HapticActionInfo), sizeof(HapticActionInfo))
252 Возвращает Ar
```

<a id="sym-795187"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 256 · function

```
FArchive & operator <<(FArchive & Ar,XrHapticBaseHeader & HapticFeedback)
```

Границы Ctags · строки 256–260

```
258 Вызывает Ar.Serialize(static_cast<void*>(&HapticFeedback), sizeof(HapticFeedback))
259 Возвращает Ar
```

<a id="sym-795188"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 262 · function

```
FArchive & operator <<(FArchive & Ar,XrLoaderInitInfoBaseHeaderKHR & LoaderInitInfo)
```

Границы Ctags · строки 262–266

```
264 Вызывает Ar.Serialize(static_cast<void*>(&LoaderInitInfo), sizeof(LoaderInitInfo))
265 Возвращает Ar
```

<a id="sym-795189"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 268 · function

```
FArchive & operator <<(FArchive & Ar,XrVector2f & VectorStruct)
```

Границы Ctags · строки 268–272

```
270 Вызывает Ar.Serialize(static_cast<void*>(&VectorStruct), sizeof(VectorStruct))
271 Возвращает Ar
```

<a id="sym-795190"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 275 · function

```
FArchive & operator <<(FArchive & Ar,XrGraphicsRequirementsD3D11KHR & GraphicsRequirementsD3D11)
```

Границы Ctags · строки 275–279

```
277 Вызывает Ar.Serialize(static_cast<void*>(&GraphicsRequirementsD3D11), sizeof(GraphicsRequirementsD3D11))
278 Возвращает Ar
```

<a id="sym-795191"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 283 · function

```
FArchive & operator <<(FArchive & Ar,XrGraphicsRequirementsD3D12KHR & GraphicsRequirementsD3D12)
```

Границы Ctags · строки 283–287

```
285 Вызывает Ar.Serialize(static_cast<void*>(&GraphicsRequirementsD3D12), sizeof(GraphicsRequirementsD3D12))
286 Возвращает Ar
```

<a id="sym-795192"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 292 · function

```
FArchive & operator <<(FArchive & Ar,XrInstance & InstanceHandle)
```

Границы Ctags · строки 292–296

```
294 Операция — Ar << reinterpret_cast<uint64&>(InstanceHandle)
295 Возвращает Ar
```

<a id="sym-795193"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 298 · function

```
FArchive & operator <<(FArchive & Ar,XrSession & SessionHandle)
```

Границы Ctags · строки 298–302

```
300 Операция — Ar << reinterpret_cast<uint64&>(SessionHandle)
301 Возвращает Ar
```

<a id="sym-795194"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 304 · function

```
FArchive & operator <<(FArchive & Ar,XrSpace & SpaceHandle)
```

Границы Ctags · строки 304–308

```
306 Операция — Ar << reinterpret_cast<uint64&>(SpaceHandle)
307 Возвращает Ar
```

<a id="sym-795195"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 310 · function

```
FArchive & operator <<(FArchive & Ar,XrAction & ActionHandle)
```

Границы Ctags · строки 310–314

```
312 Операция — Ar << reinterpret_cast<uint64&>(ActionHandle)
313 Возвращает Ar
```

<a id="sym-795196"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 316 · function

```
FArchive & operator <<(FArchive & Ar,XrActionSet & ActionSetHandle)
```

Границы Ctags · строки 316–320

```
318 Операция — Ar << reinterpret_cast<uint64&>(ActionSetHandle)
319 Возвращает Ar
```

<a id="sym-795197"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 322 · function

```
FArchive & operator <<(FArchive & Ar,XrSwapchain & SwapchainHandle)
```

Границы Ctags · строки 322–326

```
324 Операция — Ar << reinterpret_cast<uint64&>(SwapchainHandle)
325 Возвращает Ar
```

<a id="sym-795198"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 329 · function

```
FArchive & operator <<(FArchive & Ar,XrViewConfigurationType & ViewConfigurationType)
```

Границы Ctags · строки 329–333

```
331 Операция — Ar << reinterpret_cast<uint32&>(ViewConfigurationType)
332 Возвращает Ar
```

<a id="sym-795199"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 335 · function

```
FArchive & operator <<(FArchive & Ar,XrEnvironmentBlendMode & BlendMode)
```

Границы Ctags · строки 335–339

```
337 Операция — Ar << reinterpret_cast<uint32&>(BlendMode)
338 Возвращает Ar
```

<a id="sym-795200"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 341 · function

```
FArchive & operator <<(FArchive & Ar,XrReferenceSpaceType & ReferenceSpaceType)
```

Границы Ctags · строки 341–345

```
343 Операция — Ar << reinterpret_cast<uint32&>(ReferenceSpaceType)
344 Возвращает Ar
```

<a id="sym-795201"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 347 · function

```
FArchive & operator <<(FArchive & Ar,XrActionType & ActionType)
```

Границы Ctags · строки 347–351

```
349 Операция — Ar << reinterpret_cast<uint32&>(ActionType)
350 Возвращает Ar
```

<a id="sym-795202"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 353 · function

```
FArchive & operator <<(FArchive & Ar,XrVisibilityMaskTypeKHR & VisibilityMaskType)
```

Границы Ctags · строки 353–357

```
355 Операция — Ar << reinterpret_cast<uint32&>(VisibilityMaskType)
356 Возвращает Ar
```

<a id="sym-795203"></a>

## UE::XRScribe::FOpenXRAPIPacketBase::FOpenXRAPIPacketBase

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 362 · function

```
UE::XRScribe::FOpenXRAPIPacketBase::FOpenXRAPIPacketBase(XrResult InResult,EOpenXRAPIPacketId InApiId)
```

AST · строки 362–371

```
363 Инициализирует — : Result(InResult) , ApiId(InApiId) , Padding0(MagicPacketByte)
367 Записывает в TimeInCycles значение FPlatformTime::Cycles64()
368 Записывает в ThreadId значение IsInGameThread() ? EOpenXRAPIThreadId::GameThread : (IsInActualRenderingThread() ? EOpenXRAPIThreadId::RenderThread : EOpenXRAPIThreadId::RHIThread)
```

<a id="sym-795204"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 373 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRAPIPacketBase & Packet)
```

Границы Ctags · строки 373–377

```
375 Вызывает Ar.Serialize(static_cast<void*>(&Packet), sizeof(Packet))
376 Возвращает Ar
```

<a id="sym-795205"></a>

## UE::XRScribe::FOpenXREnumerateApiLayerPropertiesPacket::FOpenXREnumerateApiLayerPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 379 · function

```
UE::XRScribe::FOpenXREnumerateApiLayerPropertiesPacket::FOpenXREnumerateApiLayerPropertiesPacket(XrResult InResult)
```

AST · строки 379–382

```
379 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateApiLayerProperties)
381 Пустое тело функции.
```

<a id="sym-795206"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 384 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateApiLayerPropertiesPacket & Packet)
```

Границы Ctags · строки 384–389

```
386 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
387 Операция — Ar << Packet.LayerProperties
388 Возвращает Ar
```

<a id="sym-795207"></a>

## UE::XRScribe::FOpenXREnumerateInstanceExtensionPropertiesPacket::FOpenXREnumerateInstanceExtensionPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 391 · function

```
UE::XRScribe::FOpenXREnumerateInstanceExtensionPropertiesPacket::FOpenXREnumerateInstanceExtensionPropertiesPacket(XrResult InResult)
```

AST · строки 391–395

```
391 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateInstanceExtensionProperties)
394 Записывает в LayerName[0] значение '\0'
```

<a id="sym-795208"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 397 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateInstanceExtensionPropertiesPacket & Packet)
```

Границы Ctags · строки 397–403

```
399 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
400 Вызывает Ar.Serialize(static_cast<void*>(&Packet.LayerName[0]), sizeof(Packet.LayerName))
401 Операция — Ar << Packet.ExtensionProperties
402 Возвращает Ar
```

<a id="sym-795209"></a>

## UE::XRScribe::FOpenXRCreateInstancePacket::FOpenXRCreateInstancePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 405 · function

```
UE::XRScribe::FOpenXRCreateInstancePacket::FOpenXRCreateInstancePacket(XrResult InResult)
```

AST · строки 405–409

```
405 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::CreateInstance), CreateFlags(0), ApplicationInfo({}), GeneratedInstance(XR_NULL_HANDLE)
408 Пустое тело функции.
```

<a id="sym-795210"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 411 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRCreateInstancePacket & Packet)
```

Границы Ctags · строки 411–420

```
413 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
414 Операция — Ar << Packet.CreateFlags
415 Операция — Ar << Packet.ApplicationInfo
416 Операция — Ar << Packet.EnabledLayerNames
417 Операция — Ar << Packet.EnabledExtensionNames
418 Операция — Ar << Packet.GeneratedInstance
419 Возвращает Ar
```

<a id="sym-795211"></a>

## UE::XRScribe::FOpenXRDestroyInstancePacket::FOpenXRDestroyInstancePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 422 · function

```
UE::XRScribe::FOpenXRDestroyInstancePacket::FOpenXRDestroyInstancePacket(XrResult InResult)
```

AST · строки 422–426

```
422 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::DestroyInstance), Instance(XR_NULL_HANDLE)
425 Пустое тело функции.
```

<a id="sym-795212"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 428 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRDestroyInstancePacket & Packet)
```

Границы Ctags · строки 428–433

```
430 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
431 Операция — Ar << Packet.Instance
432 Возвращает Ar
```

<a id="sym-795213"></a>

## UE::XRScribe::FOpenXRGetInstancePropertiesPacket::FOpenXRGetInstancePropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 435 · function

```
UE::XRScribe::FOpenXRGetInstancePropertiesPacket::FOpenXRGetInstancePropertiesPacket(XrResult InResult)
```

AST · строки 435–439

```
435 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetInstanceProperties), Instance(XR_NULL_HANDLE), InstanceProperties({})
438 Пустое тело функции.
```

<a id="sym-795214"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 441 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetInstancePropertiesPacket & Packet)
```

Границы Ctags · строки 441–447

```
443 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
444 Операция — Ar << Packet.Instance
445 Операция — Ar << Packet.InstanceProperties
446 Возвращает Ar
```

<a id="sym-795215"></a>

## UE::XRScribe::FOpenXRGetSystemPacket::FOpenXRGetSystemPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 449 · function

```
UE::XRScribe::FOpenXRGetSystemPacket::FOpenXRGetSystemPacket(XrResult InResult)
```

AST · строки 449–453

```
449 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetSystem), Instance(XR_NULL_HANDLE), SystemGetInfo({}), SystemId(0)
452 Пустое тело функции.
```

<a id="sym-795216"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 455 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetSystemPacket & Packet)
```

Границы Ctags · строки 455–462

```
457 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
458 Операция — Ar << Packet.Instance
459 Операция — Ar << Packet.SystemGetInfo
460 Операция — Ar << Packet.SystemId
461 Возвращает Ar
```

<a id="sym-795217"></a>

## UE::XRScribe::FOpenXRGetSystemPropertiesPacket::FOpenXRGetSystemPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 464 · function

```
UE::XRScribe::FOpenXRGetSystemPropertiesPacket::FOpenXRGetSystemPropertiesPacket(XrResult InResult)
```

AST · строки 464–468

```
464 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetSystemProperties), Instance(XR_NULL_HANDLE), SystemId(0), SystemProperties({})
467 Пустое тело функции.
```

<a id="sym-795218"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 470 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetSystemPropertiesPacket & Packet)
```

Границы Ctags · строки 470–477

```
472 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
473 Операция — Ar << Packet.Instance
474 Операция — Ar << Packet.SystemId
475 Операция — Ar << Packet.SystemProperties
476 Возвращает Ar
```

<a id="sym-795219"></a>

## UE::XRScribe::FOpenXREnumerateEnvironmentBlendModesPacket::FOpenXREnumerateEnvironmentBlendModesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 479 · function

```
UE::XRScribe::FOpenXREnumerateEnvironmentBlendModesPacket::FOpenXREnumerateEnvironmentBlendModesPacket(XrResult InResult)
```

AST · строки 479–483

```
479 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateEnvironmentBlendModes), Instance(XR_NULL_HANDLE), SystemId(0), ViewConfigurationType(XR_VIEW_CONFIGURATION_TYPE_MAX_ENUM)
482 Пустое тело функции.
```

<a id="sym-795220"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 485 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateEnvironmentBlendModesPacket & Packet)
```

Границы Ctags · строки 485–493

```
487 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
488 Операция — Ar << Packet.Instance
489 Операция — Ar << Packet.SystemId
490 Операция — Ar << Packet.ViewConfigurationType
491 Операция — Ar << Packet.EnvironmentBlendModes
492 Возвращает Ar
```

<a id="sym-795221"></a>

## UE::XRScribe::FOpenXRCreateSessionPacket::FOpenXRCreateSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 495 · function

```
UE::XRScribe::FOpenXRCreateSessionPacket::FOpenXRCreateSessionPacket(XrResult InResult)
```

AST · строки 495–499

```
495 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::CreateSession), Instance(XR_NULL_HANDLE), SessionCreateInfo({}), Session(XR_NULL_HANDLE)
498 Пустое тело функции.
```

<a id="sym-795222"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 501 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRCreateSessionPacket & Packet)
```

Границы Ctags · строки 501–508

```
503 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
504 Операция — Ar << Packet.Instance
505 Операция — Ar << Packet.SessionCreateInfo
506 Операция — Ar << Packet.Session
507 Возвращает Ar
```

<a id="sym-795223"></a>

## UE::XRScribe::FOpenXRDestroySessionPacket::FOpenXRDestroySessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 510 · function

```
UE::XRScribe::FOpenXRDestroySessionPacket::FOpenXRDestroySessionPacket(XrResult InResult)
```

AST · строки 510–514

```
510 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::DestroySession), Session(XR_NULL_HANDLE)
513 Пустое тело функции.
```

<a id="sym-795224"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 516 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRDestroySessionPacket & Packet)
```

Границы Ctags · строки 516–521

```
518 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
519 Операция — Ar << Packet.Session
520 Возвращает Ar
```

<a id="sym-795225"></a>

## UE::XRScribe::FOpenXREnumerateReferenceSpacesPacket::FOpenXREnumerateReferenceSpacesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 523 · function

```
UE::XRScribe::FOpenXREnumerateReferenceSpacesPacket::FOpenXREnumerateReferenceSpacesPacket(XrResult InResult)
```

AST · строки 523–527

```
523 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateReferenceSpaces), Session(XR_NULL_HANDLE)
526 Пустое тело функции.
```

<a id="sym-795226"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 529 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateReferenceSpacesPacket & Packet)
```

Границы Ctags · строки 529–535

```
531 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
532 Операция — Ar << Packet.Session
533 Операция — Ar << Packet.Spaces
534 Возвращает Ar
```

<a id="sym-795227"></a>

## UE::XRScribe::FOpenXRCreateReferenceSpacePacket::FOpenXRCreateReferenceSpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 537 · function

```
UE::XRScribe::FOpenXRCreateReferenceSpacePacket::FOpenXRCreateReferenceSpacePacket(XrResult InResult)
```

AST · строки 537–541

```
537 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::CreateReferenceSpace), Session(XR_NULL_HANDLE), ReferenceSpaceCreateInfo({}), Space(XR_NULL_HANDLE)
540 Пустое тело функции.
```

<a id="sym-795228"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 543 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRCreateReferenceSpacePacket & Packet)
```

Границы Ctags · строки 543–550

```
545 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
546 Операция — Ar << Packet.Session
547 Операция — Ar << Packet.ReferenceSpaceCreateInfo
548 Операция — Ar << Packet.Space
549 Возвращает Ar
```

<a id="sym-795229"></a>

## UE::XRScribe::FOpenXRGetReferenceSpaceBoundsRectPacket::FOpenXRGetReferenceSpaceBoundsRectPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 552 · function

```
UE::XRScribe::FOpenXRGetReferenceSpaceBoundsRectPacket::FOpenXRGetReferenceSpaceBoundsRectPacket(XrResult InResult)
```

AST · строки 552–556

```
552 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetReferenceSpaceBoundsRect), Session(XR_NULL_HANDLE), ReferenceSpaceType(XR_REFERENCE_SPACE_TYPE_MAX_ENUM), Bounds({})
555 Пустое тело функции.
```

<a id="sym-795230"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 558 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetReferenceSpaceBoundsRectPacket & Packet)
```

Границы Ctags · строки 558–565

```
560 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
561 Операция — Ar << Packet.Session
562 Операция — Ar << Packet.ReferenceSpaceType
563 Операция — Ar << Packet.Bounds
564 Возвращает Ar
```

<a id="sym-795231"></a>

## UE::XRScribe::FOpenXRCreateActionSpacePacket::FOpenXRCreateActionSpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 567 · function

```
UE::XRScribe::FOpenXRCreateActionSpacePacket::FOpenXRCreateActionSpacePacket(XrResult InResult)
```

AST · строки 567–571

```
567 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::CreateActionSpace), Session(XR_NULL_HANDLE), ActionSpaceCreateInfo({}), Space(XR_NULL_HANDLE)
570 Пустое тело функции.
```

<a id="sym-795232"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 573 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRCreateActionSpacePacket & Packet)
```

Границы Ctags · строки 573–580

```
575 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
576 Операция — Ar << Packet.Session
577 Операция — Ar << Packet.ActionSpaceCreateInfo
578 Операция — Ar << Packet.Space
579 Возвращает Ar
```

<a id="sym-795233"></a>

## UE::XRScribe::FOpenXRLocateSpacePacket::FOpenXRLocateSpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 582 · function

```
UE::XRScribe::FOpenXRLocateSpacePacket::FOpenXRLocateSpacePacket(XrResult InResult)
```

AST · строки 582–586

```
582 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::LocateSpace), Space(XR_NULL_HANDLE), BaseSpace(XR_NULL_HANDLE), Time(0), Location({})
585 Пустое тело функции.
```

<a id="sym-795234"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 588 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRLocateSpacePacket & Packet)
```

Границы Ctags · строки 588–596

```
590 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
591 Операция — Ar << Packet.Space
592 Операция — Ar << Packet.BaseSpace
593 Операция — Ar << Packet.Time
594 Операция — Ar << Packet.Location
595 Возвращает Ar
```

<a id="sym-795235"></a>

## UE::XRScribe::FOpenXRDestroySpacePacket::FOpenXRDestroySpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 598 · function

```
UE::XRScribe::FOpenXRDestroySpacePacket::FOpenXRDestroySpacePacket(XrResult InResult)
```

AST · строки 598–602

```
598 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::DestroySpace), Space(XR_NULL_HANDLE)
601 Пустое тело функции.
```

<a id="sym-795236"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 604 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRDestroySpacePacket & Packet)
```

Границы Ctags · строки 604–609

```
606 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
607 Операция — Ar << Packet.Space
608 Возвращает Ar
```

<a id="sym-795237"></a>

## UE::XRScribe::FOpenXREnumerateViewConfigurationsPacket::FOpenXREnumerateViewConfigurationsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 611 · function

```
UE::XRScribe::FOpenXREnumerateViewConfigurationsPacket::FOpenXREnumerateViewConfigurationsPacket(XrResult InResult)
```

AST · строки 611–615

```
611 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateViewConfigurations), Instance(XR_NULL_HANDLE), SystemId(0)
614 Пустое тело функции.
```

<a id="sym-795238"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 617 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateViewConfigurationsPacket & Packet)
```

Границы Ctags · строки 617–624

```
619 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
620 Операция — Ar << Packet.Instance
621 Операция — Ar << Packet.SystemId
622 Операция — Ar << Packet.ViewConfigurationTypes
623 Возвращает Ar
```

<a id="sym-795239"></a>

## UE::XRScribe::FOpenXRGetViewConfigurationPropertiesPacket::FOpenXRGetViewConfigurationPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 626 · function

```
UE::XRScribe::FOpenXRGetViewConfigurationPropertiesPacket::FOpenXRGetViewConfigurationPropertiesPacket(XrResult InResult)
```

AST · строки 626–630

```
626 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetViewConfigurationProperties), Instance(XR_NULL_HANDLE), SystemId(0), ViewConfigurationType(XR_VIEW_CONFIGURATION_TYPE_MAX_ENUM), ConfigurationProperties({})
629 Пустое тело функции.
```

<a id="sym-795240"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 632 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetViewConfigurationPropertiesPacket & Packet)
```

Границы Ctags · строки 632–640

```
634 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
635 Операция — Ar << Packet.Instance
636 Операция — Ar << Packet.SystemId
637 Операция — Ar << Packet.ViewConfigurationType
638 Операция — Ar << Packet.ConfigurationProperties
639 Возвращает Ar
```

<a id="sym-795241"></a>

## UE::XRScribe::FOpenXREnumerateViewConfigurationViewsPacket::FOpenXREnumerateViewConfigurationViewsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 642 · function

```
UE::XRScribe::FOpenXREnumerateViewConfigurationViewsPacket::FOpenXREnumerateViewConfigurationViewsPacket(XrResult InResult)
```

AST · строки 642–646

```
642 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateViewConfigurationViews), Instance(XR_NULL_HANDLE), SystemId(0), ViewConfigurationType(XR_VIEW_CONFIGURATION_TYPE_MAX_ENUM)
645 Пустое тело функции.
```

<a id="sym-795242"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 648 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateViewConfigurationViewsPacket & Packet)
```

Границы Ctags · строки 648–656

```
650 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
651 Операция — Ar << Packet.Instance
652 Операция — Ar << Packet.SystemId
653 Операция — Ar << Packet.ViewConfigurationType
654 Операция — Ar << Packet.Views
655 Возвращает Ar
```

<a id="sym-795243"></a>

## UE::XRScribe::FOpenXREnumerateSwapchainFormatsPacket::FOpenXREnumerateSwapchainFormatsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 658 · function

```
UE::XRScribe::FOpenXREnumerateSwapchainFormatsPacket::FOpenXREnumerateSwapchainFormatsPacket(XrResult InResult)
```

AST · строки 658–662

```
658 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateSwapchainFormats), Session(XR_NULL_HANDLE)
661 Пустое тело функции.
```

<a id="sym-795244"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 664 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateSwapchainFormatsPacket & Packet)
```

Границы Ctags · строки 664–670

```
666 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
667 Операция — Ar << Packet.Session
668 Операция — Ar << Packet.Formats
669 Возвращает Ar
```

<a id="sym-795245"></a>

## UE::XRScribe::FOpenXRCreateSwapchainPacket::FOpenXRCreateSwapchainPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 672 · function

```
UE::XRScribe::FOpenXRCreateSwapchainPacket::FOpenXRCreateSwapchainPacket(XrResult InResult)
```

AST · строки 672–676

```
672 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::CreateSwapchain), Session(XR_NULL_HANDLE), SwapchainCreateInfo({}), Swapchain(XR_NULL_HANDLE)
675 Пустое тело функции.
```

<a id="sym-795246"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 678 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRCreateSwapchainPacket & Packet)
```

Границы Ctags · строки 678–685

```
680 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
681 Операция — Ar << Packet.Session
682 Операция — Ar << Packet.SwapchainCreateInfo
683 Операция — Ar << Packet.Swapchain
684 Возвращает Ar
```

<a id="sym-795247"></a>

## UE::XRScribe::FOpenXRDestroySwapchainPacket::FOpenXRDestroySwapchainPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 687 · function

```
UE::XRScribe::FOpenXRDestroySwapchainPacket::FOpenXRDestroySwapchainPacket(XrResult InResult)
```

AST · строки 687–691

```
687 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::DestroySwapchain), Swapchain(XR_NULL_HANDLE)
690 Пустое тело функции.
```

<a id="sym-795248"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 693 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRDestroySwapchainPacket & Packet)
```

Границы Ctags · строки 693–698

```
695 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
696 Операция — Ar << Packet.Swapchain
697 Возвращает Ar
```

<a id="sym-795249"></a>

## UE::XRScribe::FOpenXREnumerateSwapchainImagesPacket::FOpenXREnumerateSwapchainImagesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 700 · function

```
UE::XRScribe::FOpenXREnumerateSwapchainImagesPacket::FOpenXREnumerateSwapchainImagesPacket(XrResult InResult)
```

AST · строки 700–704

```
700 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateSwapchainImages), Swapchain(XR_NULL_HANDLE)
703 Пустое тело функции.
```

<a id="sym-795250"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 706 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateSwapchainImagesPacket & Packet)
```

Границы Ctags · строки 706–712

```
708 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
709 Операция — Ar << Packet.Swapchain
710 Операция — Ar << Packet.Images
711 Возвращает Ar
```

<a id="sym-795251"></a>

## UE::XRScribe::FOpenXRAcquireSwapchainImagePacket::FOpenXRAcquireSwapchainImagePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 714 · function

```
UE::XRScribe::FOpenXRAcquireSwapchainImagePacket::FOpenXRAcquireSwapchainImagePacket(XrResult InResult)
```

AST · строки 714–718

```
714 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::AcquireSwapchainImage), Swapchain(XR_NULL_HANDLE), AcquireInfo({}), Index(0)
717 Пустое тело функции.
```

<a id="sym-795252"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 720 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRAcquireSwapchainImagePacket & Packet)
```

Границы Ctags · строки 720–727

```
722 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
723 Операция — Ar << Packet.Swapchain
724 Операция — Ar << Packet.AcquireInfo
725 Операция — Ar << Packet.Index
726 Возвращает Ar
```

<a id="sym-795253"></a>

## UE::XRScribe::FOpenXRWaitSwapchainImagePacket::FOpenXRWaitSwapchainImagePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 729 · function

```
UE::XRScribe::FOpenXRWaitSwapchainImagePacket::FOpenXRWaitSwapchainImagePacket(XrResult InResult)
```

AST · строки 729–733

```
729 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::WaitSwapchainImage), Swapchain(XR_NULL_HANDLE), WaitInfo({})
732 Пустое тело функции.
```

<a id="sym-795254"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 735 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRWaitSwapchainImagePacket & Packet)
```

Границы Ctags · строки 735–741

```
737 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
738 Операция — Ar << Packet.Swapchain
739 Операция — Ar << Packet.WaitInfo
740 Возвращает Ar
```

<a id="sym-795255"></a>

## UE::XRScribe::FOpenXRReleaseSwapchainImagePacket::FOpenXRReleaseSwapchainImagePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 743 · function

```
UE::XRScribe::FOpenXRReleaseSwapchainImagePacket::FOpenXRReleaseSwapchainImagePacket(XrResult InResult)
```

AST · строки 743–747

```
743 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::ReleaseSwapchainImage), Swapchain(XR_NULL_HANDLE), ReleaseInfo({})
746 Пустое тело функции.
```

<a id="sym-795256"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 749 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRReleaseSwapchainImagePacket & Packet)
```

Границы Ctags · строки 749–755

```
751 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
752 Операция — Ar << Packet.Swapchain
753 Операция — Ar << Packet.ReleaseInfo
754 Возвращает Ar
```

<a id="sym-795257"></a>

## UE::XRScribe::FOpenXRBeginSessionPacket::FOpenXRBeginSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 757 · function

```
UE::XRScribe::FOpenXRBeginSessionPacket::FOpenXRBeginSessionPacket(XrResult InResult)
```

AST · строки 757–761

```
757 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::BeginSession), Session(XR_NULL_HANDLE), SessionBeginInfo({})
760 Пустое тело функции.
```

<a id="sym-795258"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 763 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRBeginSessionPacket & Packet)
```

Границы Ctags · строки 763–769

```
765 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
766 Операция — Ar << Packet.Session
767 Операция — Ar << Packet.SessionBeginInfo
768 Возвращает Ar
```

<a id="sym-795259"></a>

## UE::XRScribe::FOpenXREndSessionPacket::FOpenXREndSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 771 · function

```
UE::XRScribe::FOpenXREndSessionPacket::FOpenXREndSessionPacket(XrResult InResult)
```

AST · строки 771–775

```
771 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EndSession), Session(XR_NULL_HANDLE)
774 Пустое тело функции.
```

<a id="sym-795260"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 777 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREndSessionPacket & Packet)
```

Границы Ctags · строки 777–782

```
779 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
780 Операция — Ar << Packet.Session
781 Возвращает Ar
```

<a id="sym-795261"></a>

## UE::XRScribe::FOpenXRRequestExitSessionPacket::FOpenXRRequestExitSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 784 · function

```
UE::XRScribe::FOpenXRRequestExitSessionPacket::FOpenXRRequestExitSessionPacket(XrResult InResult)
```

AST · строки 784–788

```
784 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::RequestExitSession), Session(XR_NULL_HANDLE)
787 Пустое тело функции.
```

<a id="sym-795262"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 790 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRRequestExitSessionPacket & Packet)
```

Границы Ctags · строки 790–795

```
792 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
793 Операция — Ar << Packet.Session
794 Возвращает Ar
```

<a id="sym-795263"></a>

## UE::XRScribe::FOpenXRWaitFramePacket::FOpenXRWaitFramePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 797 · function

```
UE::XRScribe::FOpenXRWaitFramePacket::FOpenXRWaitFramePacket(XrResult InResult)
```

AST · строки 797–801

```
797 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::WaitFrame), Session(XR_NULL_HANDLE), FrameWaitInfo({}), FrameState({})
800 Пустое тело функции.
```

<a id="sym-795264"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 803 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRWaitFramePacket & Packet)
```

Границы Ctags · строки 803–810

```
805 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
806 Операция — Ar << Packet.Session
807 Операция — Ar << Packet.FrameWaitInfo
808 Операция — Ar << Packet.FrameState
809 Возвращает Ar
```

<a id="sym-795265"></a>

## UE::XRScribe::FOpenXRBeginFramePacket::FOpenXRBeginFramePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 812 · function

```
UE::XRScribe::FOpenXRBeginFramePacket::FOpenXRBeginFramePacket(XrResult InResult)
```

AST · строки 812–816

```
812 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::BeginFrame), Session(XR_NULL_HANDLE), FrameBeginInfo({})
815 Пустое тело функции.
```

<a id="sym-795266"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 818 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRBeginFramePacket & Packet)
```

Границы Ctags · строки 818–824

```
820 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
821 Операция — Ar << Packet.Session
822 Операция — Ar << Packet.FrameBeginInfo
823 Возвращает Ar
```

<a id="sym-795267"></a>

## UE::XRScribe::FOpenXREndFramePacket::FOpenXREndFramePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 826 · function

```
UE::XRScribe::FOpenXREndFramePacket::FOpenXREndFramePacket(XrResult InResult)
```

AST · строки 826–830

```
826 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EndFrame), Session(XR_NULL_HANDLE), DisplayTime(0), EnvironmentBlendMode(XR_ENVIRONMENT_BLEND_MODE_MAX_ENUM)
829 Пустое тело функции.
```

<a id="sym-795268"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 832 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREndFramePacket & Packet)
```

Границы Ctags · строки 832–843

```
834 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
835 Операция — Ar << Packet.Session
836 Операция — Ar << Packet.DisplayTime
837 Операция — Ar << Packet.EnvironmentBlendMode
838 Операция — Ar << Packet.Layers
839 Операция — Ar << Packet.QuadLayers
840 Операция — Ar << Packet.ProjectionLayers
841 Операция — Ar << Packet.ProjectionViews
842 Возвращает Ar
```

<a id="sym-795269"></a>

## UE::XRScribe::FOpenXRLocateViewsPacket::FOpenXRLocateViewsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 845 · function

```
UE::XRScribe::FOpenXRLocateViewsPacket::FOpenXRLocateViewsPacket(XrResult InResult)
```

AST · строки 845–849

```
845 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::LocateViews), Session(XR_NULL_HANDLE), ViewLocateInfo({}), ViewState({})
848 Пустое тело функции.
```

<a id="sym-795270"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 851 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRLocateViewsPacket & Packet)
```

Границы Ctags · строки 851–859

```
853 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
854 Операция — Ar << Packet.Session
855 Операция — Ar << Packet.ViewLocateInfo
856 Операция — Ar << Packet.ViewState
857 Операция — Ar << Packet.Views
858 Возвращает Ar
```

<a id="sym-795271"></a>

## UE::XRScribe::FOpenXRStringToPathPacket::FOpenXRStringToPathPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 861 · function

```
UE::XRScribe::FOpenXRStringToPathPacket::FOpenXRStringToPathPacket(XrResult InResult)
```

AST · строки 861–866

```
861 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::StringToPath), Instance(XR_NULL_HANDLE), GeneratedPath(0)
865 Записывает в PathStringToWrite[0] значение '\0'
```

<a id="sym-795272"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 868 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRStringToPathPacket & Packet)
```

Границы Ctags · строки 868–875

```
870 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
871 Операция — Ar << Packet.Instance
872 Операция — Ar << Packet.PathStringToWrite
873 Операция — Ar << Packet.GeneratedPath
874 Возвращает Ar
```

<a id="sym-795273"></a>

## UE::XRScribe::FOpenXRPathToStringPacket::FOpenXRPathToStringPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 877 · function

```
UE::XRScribe::FOpenXRPathToStringPacket::FOpenXRPathToStringPacket(XrResult InResult)
```

AST · строки 877–882

```
877 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::PathToString), Instance(XR_NULL_HANDLE), ExistingPath(0)
881 Записывает в PathStringToRead[0] значение '\0'
```

<a id="sym-795274"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 884 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRPathToStringPacket & Packet)
```

Границы Ctags · строки 884–891

```
886 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
887 Операция — Ar << Packet.Instance
888 Операция — Ar << Packet.ExistingPath
889 Операция — Ar << Packet.PathStringToRead
890 Возвращает Ar
```

<a id="sym-795275"></a>

## UE::XRScribe::FOpenXRCreateActionSetPacket::FOpenXRCreateActionSetPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 893 · function

```
UE::XRScribe::FOpenXRCreateActionSetPacket::FOpenXRCreateActionSetPacket(XrResult InResult)
```

AST · строки 893–897

```
893 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::CreateActionSet), Instance(XR_NULL_HANDLE), ActionSetCreateInfo({}), ActionSet(XR_NULL_HANDLE)
896 Пустое тело функции.
```

<a id="sym-795276"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 899 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRCreateActionSetPacket & Packet)
```

Границы Ctags · строки 899–906

```
901 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
902 Операция — Ar << Packet.Instance
903 Операция — Ar << Packet.ActionSetCreateInfo
904 Операция — Ar << Packet.ActionSet
905 Возвращает Ar
```

<a id="sym-795277"></a>

## UE::XRScribe::FOpenXRDestroyActionSetPacket::FOpenXRDestroyActionSetPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 908 · function

```
UE::XRScribe::FOpenXRDestroyActionSetPacket::FOpenXRDestroyActionSetPacket(XrResult InResult)
```

AST · строки 908–912

```
908 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::DestroyActionSet), ActionSet(XR_NULL_HANDLE)
911 Пустое тело функции.
```

<a id="sym-795278"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 914 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRDestroyActionSetPacket & Packet)
```

Границы Ctags · строки 914–919

```
916 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
917 Операция — Ar << Packet.ActionSet
918 Возвращает Ar
```

<a id="sym-795279"></a>

## UE::XRScribe::FOpenXRCreateActionPacket::FOpenXRCreateActionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 921 · function

```
UE::XRScribe::FOpenXRCreateActionPacket::FOpenXRCreateActionPacket(XrResult InResult)
```

AST · строки 921–927

```
921 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::CreateAction), ActionSet(XR_NULL_HANDLE), ActionType(XR_ACTION_TYPE_MAX_ENUM), Action(XR_NULL_HANDLE)
925 Записывает в ActionName[0] значение '\0'
926 Записывает в LocalizedActionName[0] значение '\0'
```

<a id="sym-795280"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 929 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRCreateActionPacket & Packet)
```

Границы Ctags · строки 929–939

```
931 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
932 Операция — Ar << Packet.ActionSet
933 Операция — Ar << Packet.ActionName
934 Операция — Ar << Packet.ActionType
935 Операция — Ar << Packet.SubactionPaths
936 Операция — Ar << Packet.LocalizedActionName
937 Операция — Ar << Packet.Action
938 Возвращает Ar
```

<a id="sym-795281"></a>

## UE::XRScribe::FOpenXRDestroyActionPacket::FOpenXRDestroyActionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 941 · function

```
UE::XRScribe::FOpenXRDestroyActionPacket::FOpenXRDestroyActionPacket(XrResult InResult)
```

AST · строки 941–945

```
941 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::DestroyAction), Action(XR_NULL_HANDLE)
944 Пустое тело функции.
```

<a id="sym-795282"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 947 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRDestroyActionPacket & Packet)
```

Границы Ctags · строки 947–952

```
949 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
950 Операция — Ar << Packet.Action
951 Возвращает Ar
```

<a id="sym-795283"></a>

## UE::XRScribe::FOpenXRSuggestInteractionProfileBindingsPacket::FOpenXRSuggestInteractionProfileBindingsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 954 · function

```
UE::XRScribe::FOpenXRSuggestInteractionProfileBindingsPacket::FOpenXRSuggestInteractionProfileBindingsPacket(XrResult InResult)
```

AST · строки 954–958

```
954 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::SuggestInteractionProfileBindings), Instance(XR_NULL_HANDLE), InteractionProfile(0)
957 Пустое тело функции.
```

<a id="sym-795284"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 960 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRSuggestInteractionProfileBindingsPacket & Packet)
```

Границы Ctags · строки 960–967

```
962 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
963 Операция — Ar << Packet.Instance
964 Операция — Ar << Packet.InteractionProfile
965 Операция — Ar << Packet.SuggestedBindings
966 Возвращает Ar
```

<a id="sym-795285"></a>

## UE::XRScribe::FOpenXRAttachSessionActionSetsPacket::FOpenXRAttachSessionActionSetsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 969 · function

```
UE::XRScribe::FOpenXRAttachSessionActionSetsPacket::FOpenXRAttachSessionActionSetsPacket(XrResult InResult)
```

AST · строки 969–973

```
969 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::AttachSessionActionSets), Session(XR_NULL_HANDLE)
972 Пустое тело функции.
```

<a id="sym-795286"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 975 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRAttachSessionActionSetsPacket & Packet)
```

Границы Ctags · строки 975–981

```
977 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
978 Операция — Ar << Packet.Session
979 Операция — Ar << Packet.ActionSets
980 Возвращает Ar
```

<a id="sym-795287"></a>

## UE::XRScribe::FOpenXRGetCurrentInteractionProfilePacket::FOpenXRGetCurrentInteractionProfilePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 983 · function

```
UE::XRScribe::FOpenXRGetCurrentInteractionProfilePacket::FOpenXRGetCurrentInteractionProfilePacket(XrResult InResult)
```

AST · строки 983–987

```
983 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetCurrentInteractionProfile), Session(XR_NULL_HANDLE), TopLevelUserPath(0), InteractionProfile({})
986 Пустое тело функции.
```

<a id="sym-795288"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 989 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetCurrentInteractionProfilePacket & Packet)
```

Границы Ctags · строки 989–996

```
991 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
992 Операция — Ar << Packet.Session
993 Операция — Ar << Packet.TopLevelUserPath
994 Операция — Ar << Packet.InteractionProfile
995 Возвращает Ar
```

<a id="sym-795289"></a>

## UE::XRScribe::FOpenXRGetActionStateBooleanPacket::FOpenXRGetActionStateBooleanPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 998 · function

```
UE::XRScribe::FOpenXRGetActionStateBooleanPacket::FOpenXRGetActionStateBooleanPacket(XrResult InResult)
```

AST · строки 998–1002

```
998 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetActionStateBoolean), Session(XR_NULL_HANDLE), GetInfoBoolean({}), BooleanState({})
1001 Пустое тело функции.
```

<a id="sym-795290"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1004 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetActionStateBooleanPacket & Packet)
```

Границы Ctags · строки 1004–1011

```
1006 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1007 Операция — Ar << Packet.Session
1008 Операция — Ar << Packet.GetInfoBoolean
1009 Операция — Ar << Packet.BooleanState
1010 Возвращает Ar
```

<a id="sym-795291"></a>

## UE::XRScribe::FOpenXRGetActionStateFloatPacket::FOpenXRGetActionStateFloatPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1013 · function

```
UE::XRScribe::FOpenXRGetActionStateFloatPacket::FOpenXRGetActionStateFloatPacket(XrResult InResult)
```

AST · строки 1013–1017

```
1013 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetActionStateFloat), Session(XR_NULL_HANDLE), GetInfoFloat({}), FloatState({})
1016 Пустое тело функции.
```

<a id="sym-795292"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1019 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetActionStateFloatPacket & Packet)
```

Границы Ctags · строки 1019–1026

```
1021 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1022 Операция — Ar << Packet.Session
1023 Операция — Ar << Packet.GetInfoFloat
1024 Операция — Ar << Packet.FloatState
1025 Возвращает Ar
```

<a id="sym-795293"></a>

## UE::XRScribe::FOpenXRGetActionStateVector2fPacket::FOpenXRGetActionStateVector2fPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1028 · function

```
UE::XRScribe::FOpenXRGetActionStateVector2fPacket::FOpenXRGetActionStateVector2fPacket(XrResult InResult)
```

AST · строки 1028–1032

```
1028 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetActionStateVector2F), Session(XR_NULL_HANDLE), GetInfoVector2f({}), Vector2fState({})
1031 Пустое тело функции.
```

<a id="sym-795294"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1034 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetActionStateVector2fPacket & Packet)
```

Границы Ctags · строки 1034–1041

```
1036 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1037 Операция — Ar << Packet.Session
1038 Операция — Ar << Packet.GetInfoVector2f
1039 Операция — Ar << Packet.Vector2fState
1040 Возвращает Ar
```

<a id="sym-795295"></a>

## UE::XRScribe::FOpenXRGetActionStatePosePacket::FOpenXRGetActionStatePosePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1043 · function

```
UE::XRScribe::FOpenXRGetActionStatePosePacket::FOpenXRGetActionStatePosePacket(XrResult InResult)
```

AST · строки 1043–1047

```
1043 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetActionStatePose), Session(XR_NULL_HANDLE), GetInfoPose({}), PoseState({})
1046 Пустое тело функции.
```

<a id="sym-795296"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1049 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetActionStatePosePacket & Packet)
```

Границы Ctags · строки 1049–1056

```
1051 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1052 Операция — Ar << Packet.Session
1053 Операция — Ar << Packet.GetInfoPose
1054 Операция — Ar << Packet.PoseState
1055 Возвращает Ar
```

<a id="sym-795297"></a>

## UE::XRScribe::FOpenXRSyncActionsPacket::FOpenXRSyncActionsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1058 · function

```
UE::XRScribe::FOpenXRSyncActionsPacket::FOpenXRSyncActionsPacket(XrResult InResult)
```

AST · строки 1058–1062

```
1058 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::SyncActions), Session(XR_NULL_HANDLE)
1061 Пустое тело функции.
```

<a id="sym-795298"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1064 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRSyncActionsPacket & Packet)
```

Границы Ctags · строки 1064–1070

```
1066 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1067 Операция — Ar << Packet.Session
1068 Операция — Ar << Packet.ActiveActionSets
1069 Возвращает Ar
```

<a id="sym-795299"></a>

## UE::XRScribe::FOpenXREnumerateBoundSourcesForActionPacket::FOpenXREnumerateBoundSourcesForActionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1072 · function

```
UE::XRScribe::FOpenXREnumerateBoundSourcesForActionPacket::FOpenXREnumerateBoundSourcesForActionPacket(XrResult InResult)
```

AST · строки 1072–1076

```
1072 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::EnumerateBoundSourcesForAction), Session(XR_NULL_HANDLE), EnumerateInfo({})
1075 Пустое тело функции.
```

<a id="sym-795300"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1078 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXREnumerateBoundSourcesForActionPacket & Packet)
```

Границы Ctags · строки 1078–1085

```
1080 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1081 Операция — Ar << Packet.Session
1082 Операция — Ar << Packet.EnumerateInfo
1083 Операция — Ar << Packet.Sources
1084 Возвращает Ar
```

<a id="sym-795301"></a>

## UE::XRScribe::FOpenXRGetInputSourceLocalizedNamePacket::FOpenXRGetInputSourceLocalizedNamePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1087 · function

```
UE::XRScribe::FOpenXRGetInputSourceLocalizedNamePacket::FOpenXRGetInputSourceLocalizedNamePacket(XrResult InResult)
```

AST · строки 1087–1092

```
1087 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetInputSourceLocalizedName), Session(XR_NULL_HANDLE), NameGetInfo({})
1091 Записывает в LocalizedName[0] значение '\0'
```

<a id="sym-795302"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1094 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetInputSourceLocalizedNamePacket & Packet)
```

Границы Ctags · строки 1094–1101

```
1096 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1097 Операция — Ar << Packet.Session
1098 Операция — Ar << Packet.NameGetInfo
1099 Операция — Ar << Packet.LocalizedName
1100 Возвращает Ar
```

<a id="sym-795303"></a>

## UE::XRScribe::FOpenXRApplyHapticFeedbackPacket::FOpenXRApplyHapticFeedbackPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1103 · function

```
UE::XRScribe::FOpenXRApplyHapticFeedbackPacket::FOpenXRApplyHapticFeedbackPacket(XrResult InResult)
```

AST · строки 1103–1107

```
1103 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::ApplyHapticFeedback), Session(XR_NULL_HANDLE), HapticActionInfo({}), HapticFeedback({})
1106 Пустое тело функции.
```

<a id="sym-795304"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1109 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRApplyHapticFeedbackPacket & Packet)
```

Границы Ctags · строки 1109–1116

```
1111 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1112 Операция — Ar << Packet.Session
1113 Операция — Ar << Packet.HapticActionInfo
1114 Операция — Ar << Packet.HapticFeedback
1115 Возвращает Ar
```

<a id="sym-795305"></a>

## UE::XRScribe::FOpenXRStopHapticFeedbackPacket::FOpenXRStopHapticFeedbackPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1118 · function

```
UE::XRScribe::FOpenXRStopHapticFeedbackPacket::FOpenXRStopHapticFeedbackPacket(XrResult InResult)
```

AST · строки 1118–1122

```
1118 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::StopHapticFeedback), Session(XR_NULL_HANDLE), HapticActionInfo({})
1121 Пустое тело функции.
```

<a id="sym-795306"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1124 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRStopHapticFeedbackPacket & Packet)
```

Границы Ctags · строки 1124–1130

```
1126 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1127 Операция — Ar << Packet.Session
1128 Операция — Ar << Packet.HapticActionInfo
1129 Возвращает Ar
```

<a id="sym-795307"></a>

## UE::XRScribe::FOpenXRInitializeLoaderKHRPacket::FOpenXRInitializeLoaderKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1133 · function

```
UE::XRScribe::FOpenXRInitializeLoaderKHRPacket::FOpenXRInitializeLoaderKHRPacket(XrResult InResult)
```

AST · строки 1133–1137

```
1133 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::InitializeLoaderKHR), LoaderInitInfo({})
1136 Пустое тело функции.
```

<a id="sym-795308"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1139 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRInitializeLoaderKHRPacket & Packet)
```

Границы Ctags · строки 1139–1144

```
1141 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1142 Операция — Ar << Packet.LoaderInitInfo
1143 Возвращает Ar
```

<a id="sym-795309"></a>

## UE::XRScribe::FOpenXRGetVisibilityMaskKHRPacket::FOpenXRGetVisibilityMaskKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1147 · function

```
UE::XRScribe::FOpenXRGetVisibilityMaskKHRPacket::FOpenXRGetVisibilityMaskKHRPacket(XrResult InResult)
```

AST · строки 1147–1152

```
1147 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetVisibilityMaskKHR), Session(XR_NULL_HANDLE), ViewConfigurationType(XR_VIEW_CONFIGURATION_TYPE_MAX_ENUM), ViewIndex(0), VisibilityMaskType(XR_VISIBILITY_MASK_TYPE_MAX_ENUM_KHR)
1151 Пустое тело функции.
```

<a id="sym-795310"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1154 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetVisibilityMaskKHRPacket & Packet)
```

Границы Ctags · строки 1154–1164

```
1156 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1157 Операция — Ar << Packet.Session
1158 Операция — Ar << Packet.ViewConfigurationType
1159 Операция — Ar << Packet.ViewIndex
1160 Операция — Ar << Packet.VisibilityMaskType
1161 Операция — Ar << Packet.Vertices
1162 Операция — Ar << Packet.Indices
1163 Возвращает Ar
```

<a id="sym-795311"></a>

## UE::XRScribe::FOpenXRGetD3D11GraphicsRequirementsKHRPacket::FOpenXRGetD3D11GraphicsRequirementsKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1168 · function

```
UE::XRScribe::FOpenXRGetD3D11GraphicsRequirementsKHRPacket::FOpenXRGetD3D11GraphicsRequirementsKHRPacket(XrResult InResult)
```

AST · строки 1168–1172

```
1168 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetD3D11GraphicsRequirementsKHR), Instance(XR_NULL_HANDLE), SystemId(0), GraphicsRequirementsD3D11({})
1171 Пустое тело функции.
```

<a id="sym-795312"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1174 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetD3D11GraphicsRequirementsKHRPacket & Packet)
```

Границы Ctags · строки 1174–1181

```
1176 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1177 Операция — Ar << Packet.Instance
1178 Операция — Ar << Packet.SystemId
1179 Операция — Ar << Packet.GraphicsRequirementsD3D11
1180 Возвращает Ar
```

<a id="sym-795313"></a>

## UE::XRScribe::FOpenXRGetD3D12GraphicsRequirementsKHRPacket::FOpenXRGetD3D12GraphicsRequirementsKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1186 · function

```
UE::XRScribe::FOpenXRGetD3D12GraphicsRequirementsKHRPacket::FOpenXRGetD3D12GraphicsRequirementsKHRPacket(XrResult InResult)
```

AST · строки 1186–1190

```
1186 Инициализирует — : FOpenXRAPIPacketBase(InResult, EOpenXRAPIPacketId::GetD3D12GraphicsRequirementsKHR), Instance(XR_NULL_HANDLE), SystemId(0), GraphicsRequirementsD3D12({})
1189 Пустое тело функции.
```

<a id="sym-795314"></a>

## UE::XRScribe::operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeFileFormat.cpp, строка 1192 · function

```
FArchive & UE::XRScribe::operator <<(FArchive & Ar,FOpenXRGetD3D12GraphicsRequirementsKHRPacket & Packet)
```

Границы Ctags · строки 1192–1199

```
1194 Операция — Ar << static_cast<FOpenXRAPIPacketBase&>(Packet)
1195 Операция — Ar << Packet.Instance
1196 Операция — Ar << Packet.SystemId
1197 Операция — Ar << Packet.GraphicsRequirementsD3D12
1198 Возвращает Ar
```

<a id="sym-795315"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.cpp, строка 8 · function

```
IMPLEMENT_MODULE(FXRScribeModule,XRScribe)
```

Границы Ctags · строки 8–16

```
12 Вызывает RegisterOpenXRExtensionModularFeature()
13 Вызывает IModularFeatures::Get().RegisterModularFeature(GetFeatureName(), this)
15 Вызывает UE::XRScribe::BuildFunctionMaps()
```

<a id="sym-795316"></a>

## FXRScribeModule::ShutdownModule

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.cpp, строка 18 · function

```
void FXRScribeModule::ShutdownModule()
```

AST · строки 18–25

```
20 Вызывает UnregisterOpenXRExtensionModularFeature()
21 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetFeatureName(), this)
23 Вызывает UE::XRScribe::ClearFunctionMaps()
24 Записывает в ChainedGetProcAddr значение nullptr
```

<a id="sym-795317"></a>

## FXRScribeModule::GetDisplayName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.cpp, строка 27 · function

```
FString FXRScribeModule::GetDisplayName()
```

AST · строки 27–30

```
29 Возвращает GetFeatureName().ToString()
```

<a id="sym-795318"></a>

## FXRScribeModule::InsertOpenXRAPILayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.cpp, строка 32 · function

```
bool FXRScribeModule::InsertOpenXRAPILayer(PFN_xrGetInstanceProcAddr & InOutGetProcAddr)
```

AST · строки 32–44

```
35 Объявляет — const bool bResult = UE::XRScribe::IOpenXRAPILayerManager::Get().SetChainedGetProcAddr(InOutGetProcAddr);
37 Если (bResult)
39   Записывает в ChainedGetProcAddr значение InOutGetProcAddr
40   Записывает в InOutGetProcAddr значение &UE::XRScribe::xrGetInstanceProcAddr
43 Возвращает bResult
```

<a id="sym-795319"></a>

## FXRScribeModule::Get

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.cpp, строка 47 · function

```
FXRScribeModule * FXRScribeModule::Get()
```

AST · строки 47–59

```
49 Объявляет — TArray<FXRScribeModule*> Impls = IModularFeatures::Get().GetModularFeatureImplementations<FXRScribeModule>(GetFeatureName());
51 Вызывает check(Impls.Num() <= 1)
53 Если (Impls.Num() > 0)
55   Вызывает check(Impls[0])
56   Возвращает Impls[0]
58 Возвращает nullptr
```

<a id="sym-795320"></a>

## FXRScribeModule::StartupModule

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.h, строка 16 · prototype

```
void FXRScribeModule::StartupModule()
```

Комментарий исходника

```
*********************************************************************
```

<a id="sym-795321"></a>

## FXRScribeModule::ShutdownModule

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.h, строка 17 · prototype

```
void FXRScribeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0796.md#sym-795316)

<a id="sym-795322"></a>

## FXRScribeModule::GetDisplayName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.h, строка 22 · prototype

```
FString FXRScribeModule::GetDisplayName()
```

[Разбор связанной реализации](symbols-0796.md#sym-795317)

Комментарий исходника

```
*********************************************************************
```

<a id="sym-795323"></a>

## FXRScribeModule::InsertOpenXRAPILayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.h, строка 23 · prototype

```
bool FXRScribeModule::InsertOpenXRAPILayer(PFN_xrGetInstanceProcAddr & InOutGetProcAddr)
```

[Разбор связанной реализации](symbols-0796.md#sym-795318)

<a id="sym-795324"></a>

## FXRScribeModule::Get

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.h, строка 28 · prototype

```
FXRScribeModule * FXRScribeModule::Get()
```

[Разбор связанной реализации](symbols-0796.md#sym-795319)

Комментарий исходника

```
*********************************************************************
```

<a id="sym-795325"></a>

## FXRScribeModule::GetFeatureName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeModule.h, строка 31 · function

```
FName FXRScribeModule::GetFeatureName()
```

AST · строки 31–35

```
33 Объявляет — static FName FeatureName = FName(TEXT("XRScribe"));
34 Возвращает FeatureName
```

<a id="sym-795326"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXRScribeEmulate,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-795327"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::FOpenXRCaptureDecoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 20 · prototype

```
UE::XRScribe::FOpenXRCaptureDecoder::FOpenXRCaptureDecoder()
```

[Разбор связанной реализации](symbols-0795.md#sym-794750)

<a id="sym-795328"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::~FOpenXRCaptureDecoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 21 · prototype

```
UE::XRScribe::FOpenXRCaptureDecoder::~FOpenXRCaptureDecoder()
```

[Разбор связанной реализации](symbols-0795.md#sym-794751)

<a id="sym-795329"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDataFromMemory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 23 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDataFromMemory()
```

[Разбор связанной реализации](symbols-0795.md#sym-794752)

<a id="sym-795330"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 26 · function

```
const TArray<XrExtensionProperties> & UE::XRScribe::FOpenXRCaptureDecoder::GetInstanceExtensionProperties()
```

Границы Ctags · строки 26–26

```
26 Возвращает InstanceExtensionProperties
```

<a id="sym-795331"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 27 · function

```
const TArray<XrApiLayerProperties> & UE::XRScribe::FOpenXRCaptureDecoder::GetApiLayerProperties()
```

Границы Ctags · строки 27–27

```
27 Возвращает ApiLayerProperties
```

<a id="sym-795332"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetInstanceCreateFlags

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 28 · function

```
XrInstanceCreateFlags UE::XRScribe::FOpenXRCaptureDecoder::GetInstanceCreateFlags()
```

AST · строки 28–28

```
28 Возвращает ValidInstanceCreateFlags
```

<a id="sym-795333"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetRequestedApiLayerNames

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 29 · function

```
const TArray<TStaticArray<ANSICHAR,XR_MAX_API_LAYER_NAME_SIZE>> & UE::XRScribe::FOpenXRCaptureDecoder::GetRequestedApiLayerNames()
```

Границы Ctags · строки 29–29

```
29 Возвращает RequestedLayerNames
```

<a id="sym-795334"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetRequestedExtensionNames

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 30 · function

```
const TArray<TStaticArray<ANSICHAR,XR_MAX_EXTENSION_NAME_SIZE>> & UE::XRScribe::FOpenXRCaptureDecoder::GetRequestedExtensionNames()
```

Границы Ctags · строки 30–30

```
30 Возвращает RequestedExtensionNames
```

<a id="sym-795335"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 31 · function

```
const XrInstanceProperties & UE::XRScribe::FOpenXRCaptureDecoder::GetInstanceProperties()
```

Границы Ctags · строки 31–31

```
31 Возвращает InstanceProperties
```

<a id="sym-795336"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetSystemInfo

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 32 · function

```
const XrSystemGetInfo & UE::XRScribe::FOpenXRCaptureDecoder::GetSystemInfo()
```

Границы Ctags · строки 32–32

```
32 Возвращает SystemGetInfo
```

<a id="sym-795337"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 33 · function

```
const XrSystemProperties & UE::XRScribe::FOpenXRCaptureDecoder::GetSystemProperties()
```

Границы Ctags · строки 33–33

```
33 Возвращает SystemProperties
```

<a id="sym-795338"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 34 · function

```
const TArray<XrEnvironmentBlendMode> & UE::XRScribe::FOpenXRCaptureDecoder::GetEnvironmentBlendModes()
```

Границы Ctags · строки 34–34

```
34 Возвращает EnvironmentBlendModes
```

<a id="sym-795339"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetViewConfigurationTypes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 35 · function

```
const TArray<XrViewConfigurationType> & UE::XRScribe::FOpenXRCaptureDecoder::GetViewConfigurationTypes()
```

Границы Ctags · строки 35–35

```
35 Возвращает ViewConfigurationTypes
```

<a id="sym-795340"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 36 · function

```
const TMap<XrViewConfigurationType,XrViewConfigurationProperties> & UE::XRScribe::FOpenXRCaptureDecoder::GetViewConfigurationProperties()
```

Границы Ctags · строки 36–36

```
36 Возвращает ViewConfigurationProperties
```

<a id="sym-795341"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 37 · function

```
const TMap<XrViewConfigurationType,TArray<XrViewConfigurationView>> & UE::XRScribe::FOpenXRCaptureDecoder::GetViewConfigurationViews()
```

Границы Ctags · строки 37–37

```
37 Возвращает ViewConfigurationViews
```

<a id="sym-795342"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetViewLocations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 38 · function

```
const TMap<XrViewConfigurationType,TArray<FOpenXRLocateViewsPacket>> & UE::XRScribe::FOpenXRCaptureDecoder::GetViewLocations()
```

Границы Ctags · строки 38–38

```
38 Возвращает ViewLocations
```

<a id="sym-795343"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetCreatedReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 39 · function

```
const TArray<FOpenXRCreateReferenceSpacePacket> & UE::XRScribe::FOpenXRCaptureDecoder::GetCreatedReferenceSpaces()
```

Границы Ctags · строки 39–39

```
39 Возвращает CreatedReferenceSpaces
```

<a id="sym-795344"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetCreatedActionSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 40 · function

```
const TArray<FOpenXRCreateActionSpacePacket> & UE::XRScribe::FOpenXRCaptureDecoder::GetCreatedActionSpaces()
```

Границы Ctags · строки 40–40

```
40 Возвращает CreatedActionSpaces
```

<a id="sym-795345"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetSpaceLocations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 41 · function

```
const TMap<XrSpace,TArray<FOpenXRLocateSpacePacket>> & UE::XRScribe::FOpenXRCaptureDecoder::GetSpaceLocations()
```

Границы Ctags · строки 41–41

```
41 Возвращает SpaceLocations
```

<a id="sym-795346"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetReferenceSpaceTypes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 42 · function

```
const TArray<XrReferenceSpaceType> & UE::XRScribe::FOpenXRCaptureDecoder::GetReferenceSpaceTypes()
```

Границы Ctags · строки 42–42

```
42 Возвращает ReferenceSpaceTypes
```

<a id="sym-795347"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetReferenceSpaceBounds

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 43 · function

```
const TMap<XrReferenceSpaceType,XrExtent2Df> & UE::XRScribe::FOpenXRCaptureDecoder::GetReferenceSpaceBounds()
```

Границы Ctags · строки 43–43

```
43 Возвращает ReferenceSpaceBounds
```

<a id="sym-795348"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 44 · function

```
const TArray<int64> & UE::XRScribe::FOpenXRCaptureDecoder::GetSwapchainFormats()
```

Границы Ctags · строки 44–44

```
44 Возвращает SwapchainFormats
```

<a id="sym-795349"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetCreatedActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 45 · function

```
const TArray<FOpenXRCreateActionPacket> & UE::XRScribe::FOpenXRCaptureDecoder::GetCreatedActions()
```

Границы Ctags · строки 45–45

```
45 Возвращает CreatedActions
```

<a id="sym-795350"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetWaitFrames

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 46 · function

```
const TArray<FOpenXRWaitFramePacket> & UE::XRScribe::FOpenXRCaptureDecoder::GetWaitFrames()
```

Границы Ctags · строки 46–46

```
46 Возвращает WaitFrames
```

<a id="sym-795351"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 47 · function

```
const TArray<FOpenXRSyncActionsPacket> & UE::XRScribe::FOpenXRCaptureDecoder::GetSyncActions()
```

Границы Ctags · строки 47–47

```
47 Возвращает SyncActions
```

<a id="sym-795352"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetBooleanActionStates

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 48 · function

```
const TMap<XrAction,TArray<FOpenXRGetActionStateBooleanPacket>> & UE::XRScribe::FOpenXRCaptureDecoder::GetBooleanActionStates()
```

Границы Ctags · строки 48–48

```
48 Возвращает BooleanActionStates
```

<a id="sym-795353"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetFloatActionStates

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 49 · function

```
const TMap<XrAction,TArray<FOpenXRGetActionStateFloatPacket>> & UE::XRScribe::FOpenXRCaptureDecoder::GetFloatActionStates()
```

Границы Ctags · строки 49–49

```
49 Возвращает FloatActionStates
```

<a id="sym-795354"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetVectorActionStates

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 50 · function

```
const TMap<XrAction,TArray<FOpenXRGetActionStateVector2fPacket>> & UE::XRScribe::FOpenXRCaptureDecoder::GetVectorActionStates()
```

Границы Ctags · строки 50–50

```
50 Возвращает VectorActionStates
```

<a id="sym-795355"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetPoseActionStates

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 51 · function

```
const TMap<XrAction,TArray<FOpenXRGetActionStatePosePacket>> & UE::XRScribe::FOpenXRCaptureDecoder::GetPoseActionStates()
```

Границы Ctags · строки 51–51

```
51 Возвращает PoseActionStates
```

<a id="sym-795356"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetPathToStringMap

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 52 · function

```
const TMap<XrPath,FName> & UE::XRScribe::FOpenXRCaptureDecoder::GetPathToStringMap()
```

Границы Ctags · строки 52–52

```
52 Возвращает PathToStringMap
```

<a id="sym-795357"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::GetEncodedData

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 54 · function

```
TArray<uint8> & UE::XRScribe::FOpenXRCaptureDecoder::GetEncodedData()
```

Границы Ctags · строки 54–57

```
56 Возвращает EncodedData
```

<a id="sym-795358"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 62 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateApiLayerProperties(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794753)

Комментарий исходника

```
packet decoders
```

<a id="sym-795359"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 63 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateInstanceExtensionProperties(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794754)

<a id="sym-795360"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 64 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateInstance(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794755)

<a id="sym-795361"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 65 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyInstance(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794756)

<a id="sym-795362"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 66 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetInstanceProperties(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794757)

<a id="sym-795363"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 70 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystem(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794758)

Комментарий исходника

```
bool DecodePollEvent(const FOpenXRAPIPacketBase& BasePacket);
bool DecodeResultToString(const FOpenXRAPIPacketBase& BasePacket);
bool DecodeStructureTypeToString(const FOpenXRAPIPacketBase& BasePacket);
```

<a id="sym-795364"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 71 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystemProperties(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794759)

<a id="sym-795365"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 72 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateEnvironmentBlendModes(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794760)

<a id="sym-795366"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 73 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSession(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794761)

<a id="sym-795367"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 74 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySession(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794762)

<a id="sym-795368"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 75 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateReferenceSpaces(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794763)

<a id="sym-795369"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 76 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateReferenceSpace(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794764)

<a id="sym-795370"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 77 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetReferenceSpaceBoundsRect(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794765)

<a id="sym-795371"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 78 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSpace(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794766)

<a id="sym-795372"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 79 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateSpace(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794767)

<a id="sym-795373"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 80 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySpace(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794768)

<a id="sym-795374"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 81 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurations(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794769)

<a id="sym-795375"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 82 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetViewConfigurationProperties(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794770)

<a id="sym-795376"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 83 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurationViews(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794771)

<a id="sym-795377"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 84 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainFormats(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794772)

<a id="sym-795378"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 85 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSwapchain(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794773)

<a id="sym-795379"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 86 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySwapchain(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794774)

<a id="sym-795380"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 87 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainImages(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794775)

<a id="sym-795381"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 88 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeAcquireSwapchainImage(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794776)

<a id="sym-795382"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 89 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitSwapchainImage(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794777)

<a id="sym-795383"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 90 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeReleaseSwapchainImage(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794778)

<a id="sym-795384"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 91 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginSession(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794779)

<a id="sym-795385"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 92 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndSession(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794780)

<a id="sym-795386"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 93 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeRequestExitSession(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794781)

<a id="sym-795387"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 94 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitFrame(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794782)

<a id="sym-795388"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 95 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginFrame(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794783)

<a id="sym-795389"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 96 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndFrame(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794784)

<a id="sym-795390"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 97 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateViews(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794785)

<a id="sym-795391"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 98 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeStringToPath(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794786)

<a id="sym-795392"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodePathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 99 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodePathToString(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794787)

<a id="sym-795393"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 100 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSet(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794788)

<a id="sym-795394"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 101 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyActionSet(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794789)

<a id="sym-795395"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 102 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateAction(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794790)

<a id="sym-795396"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 103 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyAction(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794791)

<a id="sym-795397"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 105 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeSuggestInteractionProfileBindings(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794792)

<a id="sym-795398"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 106 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeAttachSessionActionSets(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794793)

<a id="sym-795399"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 107 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetCurrentInteractionProfile(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794794)

<a id="sym-795400"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 108 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateBoolean(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794795)

<a id="sym-795401"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 109 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateFloat(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794796)

<a id="sym-795402"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 110 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateVector2f(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794797)

<a id="sym-795403"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 111 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStatePose(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794798)

<a id="sym-795404"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 112 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeSyncActions(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794799)

<a id="sym-795405"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 116 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeApplyHapticFeedback(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794800)

<a id="sym-795406"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 117 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeStopHapticFeedback(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794801)

<a id="sym-795407"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 118 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeInitializeLoaderKHR(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794802)

<a id="sym-795408"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 119 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetVisibilityMaskKHR(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794803)

<a id="sym-795409"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 121 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D11GraphicsRequirementsKHR(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794804)

<a id="sym-795410"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIDecoder.h, строка 124 · prototype

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D12GraphicsRequirementsKHR(const FOpenXRAPIPacketBase & BasePacket)
```

[Разбор связанной реализации](symbols-0795.md#sym-794805)

<a id="sym-795411"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::FOpenXRCaptureEncoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 17 · prototype

```
UE::XRScribe::FOpenXRCaptureEncoder::FOpenXRCaptureEncoder()
```

[Разбор связанной реализации](symbols-0795.md#sym-794806)

<a id="sym-795412"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::~FOpenXRCaptureEncoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 18 · prototype

```
UE::XRScribe::FOpenXRCaptureEncoder::~FOpenXRCaptureEncoder()
```

[Разбор связанной реализации](symbols-0795.md#sym-794807)

<a id="sym-795413"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 23 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateApiLayerProperties(const XrResult Result,const uint32_t propertyCapacityInput,const uint32_t * propertyCountOutput,const XrApiLayerProperties * properties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794810)

Комментарий исходника

```
Global
```

<a id="sym-795414"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 24 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateInstanceExtensionProperties(const XrResult Result,const char * layerName,const uint32_t propertyCapacityInput,const uint32_t * propertyCountOutput,const XrExtensionProperties * properties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794811)

<a id="sym-795415"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 25 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateInstance(const XrResult Result,const XrInstanceCreateInfo * createInfo,const XrInstance * instance)
```

[Разбор связанной реализации](symbols-0795.md#sym-794812)

<a id="sym-795416"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 28 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyInstance(const XrResult Result,const XrInstance instance)
```

[Разбор связанной реализации](symbols-0795.md#sym-794813)

Комментарий исходника

```
Instance
```

<a id="sym-795417"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 29 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInstanceProperties(const XrResult Result,const XrInstance instance,const XrInstanceProperties * instanceProperties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794814)

<a id="sym-795418"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodePollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 31 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodePollEvent(const XrResult Result,const XrInstance instance,const XrEventDataBuffer * eventData)
```

[Разбор связанной реализации](symbols-0795.md#sym-794815)

<a id="sym-795419"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 33 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeResultToString(const XrResult Result,const XrInstance instance,const XrResult value,const char buffer[XR_MAX_RESULT_STRING_SIZE])
```

[Разбор связанной реализации](symbols-0795.md#sym-794816)

<a id="sym-795420"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 34 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeStructureTypeToString(const XrResult Result,const XrInstance instance,const XrStructureType value,const char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

[Разбор связанной реализации](symbols-0795.md#sym-794817)

<a id="sym-795421"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 36 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystem(const XrResult Result,const XrInstance instance,const XrSystemGetInfo * getInfo,const XrSystemId * systemId)
```

[Разбор связанной реализации](symbols-0795.md#sym-794818)

<a id="sym-795422"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 37 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystemProperties(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrSystemProperties * properties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794819)

<a id="sym-795423"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 38 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateEnvironmentBlendModes(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrViewConfigurationType viewConfigurationType,const uint32_t environmentBlendModeCapacityInput,const uint32_t * environmentBlendModeCountOutput,const XrEnvironmentBlendMode * environmentBlendModes)
```

[Разбор связанной реализации](symbols-0795.md#sym-794820)

<a id="sym-795424"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 40 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSession(const XrResult Result,const XrInstance instance,const XrSessionCreateInfo * createInfo,const XrSession * session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794821)

<a id="sym-795425"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 41 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySession(const XrResult Result,const XrSession session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794822)

<a id="sym-795426"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 43 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateReferenceSpaces(const XrResult Result,const XrSession session,const uint32_t spaceCapacityInput,const uint32_t * spaceCountOutput,const XrReferenceSpaceType * spaces)
```

[Разбор связанной реализации](symbols-0795.md#sym-794823)

<a id="sym-795427"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 44 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateReferenceSpace(const XrResult Result,const XrSession session,const XrReferenceSpaceCreateInfo * createInfo,const XrSpace * space)
```

[Разбор связанной реализации](symbols-0795.md#sym-794824)

<a id="sym-795428"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 45 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetReferenceSpaceBoundsRect(const XrResult Result,const XrSession session,const XrReferenceSpaceType referenceSpaceType,const XrExtent2Df * bounds)
```

[Разбор связанной реализации](symbols-0795.md#sym-794825)

<a id="sym-795429"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 46 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSpace(const XrResult Result,const XrSession session,const XrActionSpaceCreateInfo * createInfo,const XrSpace * space)
```

[Разбор связанной реализации](symbols-0795.md#sym-794826)

<a id="sym-795430"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 47 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateSpace(const XrResult Result,const XrSpace space,const XrSpace baseSpace,const XrTime time,const XrSpaceLocation * location)
```

[Разбор связанной реализации](symbols-0795.md#sym-794827)

<a id="sym-795431"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 48 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySpace(const XrResult Result,const XrSpace space)
```

[Разбор связанной реализации](symbols-0795.md#sym-794828)

<a id="sym-795432"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 50 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurations(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const uint32_t viewConfigurationTypeCapacityInput,const uint32_t * viewConfigurationTypeCountOutput,const XrViewConfigurationType * viewConfigurationTypes)
```

[Разбор связанной реализации](symbols-0795.md#sym-794829)

<a id="sym-795433"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 51 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetViewConfigurationProperties(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrViewConfigurationType viewConfigurationType,const XrViewConfigurationProperties * configurationProperties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794830)

<a id="sym-795434"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 52 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurationViews(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrViewConfigurationType viewConfigurationType,const uint32_t viewCapacityInput,const uint32_t * viewCountOutput,const XrViewConfigurationView * views)
```

[Разбор связанной реализации](symbols-0795.md#sym-794831)

<a id="sym-795435"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 54 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainFormats(const XrResult Result,const XrSession session,const uint32_t formatCapacityInput,const uint32_t * formatCountOutput,int64_t * formats)
```

[Разбор связанной реализации](symbols-0795.md#sym-794832)

<a id="sym-795436"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 55 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSwapchain(const XrResult Result,const XrSession session,const XrSwapchainCreateInfo * createInfo,const XrSwapchain * swapchain)
```

[Разбор связанной реализации](symbols-0795.md#sym-794833)

<a id="sym-795437"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 56 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySwapchain(const XrResult Result,const XrSwapchain swapchain)
```

[Разбор связанной реализации](symbols-0795.md#sym-794834)

<a id="sym-795438"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 57 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainImages(const XrResult Result,const XrSwapchain swapchain,const uint32_t imageCapacityInput,const uint32_t * imageCountOutput,const XrSwapchainImageBaseHeader * images)
```

[Разбор связанной реализации](symbols-0795.md#sym-794835)

<a id="sym-795439"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 58 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeAcquireSwapchainImage(const XrResult Result,const XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,const uint32_t * index)
```

[Разбор связанной реализации](symbols-0795.md#sym-794836)

<a id="sym-795440"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 59 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitSwapchainImage(const XrResult Result,const XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794837)

<a id="sym-795441"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 60 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeReleaseSwapchainImage(const XrResult Result,const XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794838)

<a id="sym-795442"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 62 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginSession(const XrResult Result,const XrSession session,const XrSessionBeginInfo * beginInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794839)

<a id="sym-795443"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 63 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndSession(const XrResult Result,const XrSession session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794840)

<a id="sym-795444"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 64 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeRequestExitSession(const XrResult Result,const XrSession session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794841)

<a id="sym-795445"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 66 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitFrame(const XrResult Result,const XrSession session,const XrFrameWaitInfo * frameWaitInfo,const XrFrameState * frameState)
```

[Разбор связанной реализации](symbols-0795.md#sym-794842)

<a id="sym-795446"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 67 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginFrame(const XrResult Result,const XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794843)

<a id="sym-795447"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 68 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndFrame(const XrResult Result,const XrSession session,const XrFrameEndInfo * frameEndInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794844)

<a id="sym-795448"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 69 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateViews(const XrResult Result,const XrSession session,const XrViewLocateInfo * viewLocateInfo,const XrViewState * viewState,const uint32_t viewCapacityInput,const uint32_t * viewCountOutput,const XrView * views)
```

[Разбор связанной реализации](symbols-0795.md#sym-794845)

<a id="sym-795449"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 71 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeStringToPath(const XrResult Result,const XrInstance instance,const char * pathString,const XrPath * path)
```

[Разбор связанной реализации](symbols-0795.md#sym-794846)

<a id="sym-795450"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodePathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 72 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodePathToString(const XrResult Result,const XrInstance instance,const XrPath path,const uint32_t bufferCapacityInput,const uint32_t * bufferCountOutput,const char * buffer)
```

[Разбор связанной реализации](symbols-0795.md#sym-794847)

<a id="sym-795451"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 74 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSet(const XrResult Result,const XrInstance instance,const XrActionSetCreateInfo * createInfo,const XrActionSet * actionSet)
```

[Разбор связанной реализации](symbols-0795.md#sym-794848)

<a id="sym-795452"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 75 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyActionSet(const XrResult Result,const XrActionSet actionSet)
```

[Разбор связанной реализации](symbols-0795.md#sym-794849)

<a id="sym-795453"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 76 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateAction(const XrResult Result,const XrActionSet actionSet,const XrActionCreateInfo * createInfo,const XrAction * action)
```

[Разбор связанной реализации](symbols-0795.md#sym-794850)

<a id="sym-795454"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 77 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyAction(const XrResult Result,const XrAction action)
```

[Разбор связанной реализации](symbols-0795.md#sym-794851)

<a id="sym-795455"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 79 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeSuggestInteractionProfileBindings(const XrResult Result,const XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

[Разбор связанной реализации](symbols-0795.md#sym-794852)

<a id="sym-795456"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 80 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeAttachSessionActionSets(const XrResult Result,const XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794853)

<a id="sym-795457"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 81 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetCurrentInteractionProfile(const XrResult Result,const XrSession session,const XrPath topLevelUserPath,const XrInteractionProfileState * interactionProfile)
```

[Разбор связанной реализации](symbols-0795.md#sym-794854)

<a id="sym-795458"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 83 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateBoolean(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStateBoolean * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794855)

<a id="sym-795459"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 84 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateFloat(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStateFloat * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794856)

<a id="sym-795460"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 85 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateVector2f(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStateVector2f * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794857)

<a id="sym-795461"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 86 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStatePose(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStatePose * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794858)

<a id="sym-795462"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 87 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeSyncActions(const XrResult Result,const XrSession session,const XrActionsSyncInfo * syncInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794859)

<a id="sym-795463"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 89 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateBoundSourcesForAction(const XrResult Result,const XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,const uint32_t sourceCapacityInput,const uint32_t * sourceCountOutput,const XrPath * sources)
```

[Разбор связанной реализации](symbols-0795.md#sym-794860)

<a id="sym-795464"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 90 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInputSourceLocalizedName(const XrResult Result,const XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,const uint32_t bufferCapacityInput,const uint32_t * bufferCountOutput,const char * buffer)
```

[Разбор связанной реализации](symbols-0795.md#sym-794861)

<a id="sym-795465"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 92 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeApplyHapticFeedback(const XrResult Result,const XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

[Разбор связанной реализации](symbols-0795.md#sym-794862)

<a id="sym-795466"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 93 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeStopHapticFeedback(const XrResult Result,const XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794863)

<a id="sym-795467"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 95 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeInitializeLoaderKHR(const XrResult Result,const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794864)

<a id="sym-795468"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 97 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetVisibilityMaskKHR(const XrResult Result,const XrSession session,const XrViewConfigurationType viewConfigurationType,const uint32_t viewIndex,const XrVisibilityMaskTypeKHR visibilityMaskType,const XrVisibilityMaskKHR * visibilityMask)
```

[Разбор связанной реализации](symbols-0795.md#sym-794865)

<a id="sym-795469"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 100 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D11GraphicsRequirementsKHR(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0795.md#sym-794866)

<a id="sym-795470"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 103 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D12GraphicsRequirementsKHR(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0795.md#sym-794867)

<a id="sym-795471"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::WritePacketData

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPIEncoder.h, строка 109 · prototype

```
void UE::XRScribe::FOpenXRCaptureEncoder::WritePacketData(PacketType & Data)
```

[Разбор связанной реализации](symbols-0795.md#sym-794808)

<a id="sym-795472"></a>

## UE::XRScribe::IOpenXRAPILayer::~IOpenXRAPILayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 18 · function

```
UE::XRScribe::IOpenXRAPILayer::~IOpenXRAPILayer()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-795473"></a>

## UE::XRScribe::IOpenXRAPILayer::SetChainedGetProcAddr

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 19 · function

```
void UE::XRScribe::IOpenXRAPILayer::SetChainedGetProcAddr(PFN_xrGetInstanceProcAddr InChainedGetProcAddr)
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-795474"></a>

## UE::XRScribe::IOpenXRAPILayer::SupportsInstanceExtension

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 20 · prototype

```
bool UE::XRScribe::IOpenXRAPILayer::SupportsInstanceExtension(const ANSICHAR * ExtensionName)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795475"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 28 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795476"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 29 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795477"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 30 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795478"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 33 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerDestroyInstance(XrInstance instance)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795479"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 34 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795480"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerPollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 35 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795481"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 36 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795482"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 37 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795483"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 38 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795484"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 39 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795485"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 40 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795486"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 41 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795487"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 42 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerDestroySession(XrSession session)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795488"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 43 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795489"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 44 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795490"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 45 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795491"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 46 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795492"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 47 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795493"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 48 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerDestroySpace(XrSpace space)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795494"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 49 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795495"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 50 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795496"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 51 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795497"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 52 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795498"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 53 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795499"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 54 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerDestroySwapchain(XrSwapchain swapchain)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795500"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 55 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795501"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 56 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795502"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 57 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795503"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 58 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795504"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 59 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795505"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 60 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEndSession(XrSession session)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795506"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 61 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerRequestExitSession(XrSession session)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795507"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 62 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795508"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 63 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795509"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 64 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795510"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 65 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795511"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 66 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795512"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerPathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 67 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795513"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 68 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795514"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 69 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerDestroyActionSet(XrActionSet actionSet)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795515"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 70 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795516"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 71 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerDestroyAction(XrAction action)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795517"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 72 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795518"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 73 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795519"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 74 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795520"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 75 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795521"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 76 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795522"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 77 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795523"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 78 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795524"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 79 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795525"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 80 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795526"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 81 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795527"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 82 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795528"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 83 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795529"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 88 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerInitializeLoaderKHR(const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795530"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 93 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetVisibilityMaskKHR(XrSession session,XrViewConfigurationType viewConfigurationType,uint32_t viewIndex,XrVisibilityMaskTypeKHR visibilityMaskType,XrVisibilityMaskKHR * visibilityMask)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795531"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 97 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetD3D11GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795532"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 102 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetD3D12GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795533"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetOpenGLGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 107 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetOpenGLGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsOpenGLKHR * graphicsRequirements)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795534"></a>

## UE::XRScribe::IOpenXRAPILayer::XrLayerGetVulkanGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPILayer.h, строка 112 · prototype

```
XrResult UE::XRScribe::IOpenXRAPILayer::XrLayerGetVulkanGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsVulkanKHR * graphicsRequirements)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795535"></a>

## UE::XRScribe::BuildFunctionMaps

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPISurface.h, строка 12 · prototype

```
void UE::XRScribe::BuildFunctionMaps()
```

[Разбор связанной реализации](symbols-0795.md#sym-794928)

<a id="sym-795536"></a>

## UE::XRScribe::ClearFunctionMaps

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPISurface.h, строка 13 · prototype

```
void UE::XRScribe::ClearFunctionMaps()
```

[Разбор связанной реализации](symbols-0795.md#sym-794929)

<a id="sym-795537"></a>

## UE::XRScribe::xrGetInstanceProcAddr

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPISurface.h, строка 15 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetInstanceProcAddr(XrInstance instance,const char * name,PFN_xrVoidFunction * function)
```

[Разбор связанной реализации](symbols-0795.md#sym-794869)

<a id="sym-795538"></a>

## UE::XRScribe::IOpenXRAPILayerManager::GetActiveLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPISurface.h, строка 23 · prototype

```
IOpenXRAPILayer * UE::XRScribe::IOpenXRAPILayerManager::GetActiveLayer() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795539"></a>

## UE::XRScribe::IOpenXRAPILayerManager::SetFallbackRunMode

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPISurface.h, строка 25 · prototype

```
void UE::XRScribe::IOpenXRAPILayerManager::SetFallbackRunMode(int32_t Fallback)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795540"></a>

## UE::XRScribe::IOpenXRAPILayerManager::SetChainedGetProcAddr

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPISurface.h, строка 27 · prototype

```
bool UE::XRScribe::IOpenXRAPILayerManager::SetChainedGetProcAddr(PFN_xrGetInstanceProcAddr InChainedGetProcAddr)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-795541"></a>

## UE::XRScribe::IOpenXRAPILayerManager::Get

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeAPISurface.h, строка 29 · prototype

```
IOpenXRAPILayerManager & UE::XRScribe::IOpenXRAPILayerManager::Get()
```

[Разбор связанной реализации](symbols-0795.md#sym-794936)

<a id="sym-795542"></a>

## UE::XRScribe::FOpenXRCaptureLayer::FOpenXRCaptureLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 18 · prototype

```
UE::XRScribe::FOpenXRCaptureLayer::FOpenXRCaptureLayer()
```

[Разбор связанной реализации](symbols-0795.md#sym-794939)

<a id="sym-795543"></a>

## UE::XRScribe::FOpenXRCaptureLayer::SetChainedGetProcAddr

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 21 · prototype

```
void UE::XRScribe::FOpenXRCaptureLayer::SetChainedGetProcAddr(PFN_xrGetInstanceProcAddr InChainedGetProcAddr)
```

[Разбор связанной реализации](symbols-0795.md#sym-794942)

<a id="sym-795544"></a>

## UE::XRScribe::FOpenXRCaptureLayer::SupportsInstanceExtension

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 23 · prototype

```
bool UE::XRScribe::FOpenXRCaptureLayer::SupportsInstanceExtension(const ANSICHAR * ExtensionName)
```

[Разбор связанной реализации](symbols-0795.md#sym-794943)

<a id="sym-795545"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 26 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794944)

Комментарий исходника

```
Global
```

<a id="sym-795546"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 27 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794945)

<a id="sym-795547"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 28 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

[Разбор связанной реализации](symbols-0795.md#sym-794946)

<a id="sym-795548"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 31 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyInstance(XrInstance instance)
```

[Разбор связанной реализации](symbols-0795.md#sym-794947)

Комментарий исходника

```
Instance
```

<a id="sym-795549"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 32 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794948)

<a id="sym-795550"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerPollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 33 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

[Разбор связанной реализации](symbols-0795.md#sym-794949)

<a id="sym-795551"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 34 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

[Разбор связанной реализации](symbols-0795.md#sym-794950)

<a id="sym-795552"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 35 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

[Разбор связанной реализации](symbols-0795.md#sym-794951)

<a id="sym-795553"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 36 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

[Разбор связанной реализации](symbols-0795.md#sym-794952)

<a id="sym-795554"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 37 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794953)

<a id="sym-795555"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 38 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

[Разбор связанной реализации](symbols-0795.md#sym-794954)

<a id="sym-795556"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 39 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794955)

<a id="sym-795557"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 40 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySession(XrSession session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794956)

<a id="sym-795558"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 41 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

[Разбор связанной реализации](symbols-0795.md#sym-794957)

<a id="sym-795559"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 42 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

[Разбор связанной реализации](symbols-0795.md#sym-794958)

<a id="sym-795560"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 43 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

[Разбор связанной реализации](symbols-0795.md#sym-794959)

<a id="sym-795561"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 44 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

[Разбор связанной реализации](symbols-0795.md#sym-794960)

<a id="sym-795562"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 45 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

[Разбор связанной реализации](symbols-0795.md#sym-794961)

<a id="sym-795563"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 46 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySpace(XrSpace space)
```

[Разбор связанной реализации](symbols-0795.md#sym-794962)

<a id="sym-795564"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 47 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

[Разбор связанной реализации](symbols-0795.md#sym-794963)

<a id="sym-795565"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 48 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

[Разбор связанной реализации](symbols-0795.md#sym-794964)

<a id="sym-795566"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 49 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

[Разбор связанной реализации](symbols-0795.md#sym-794965)

<a id="sym-795567"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 50 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

[Разбор связанной реализации](symbols-0795.md#sym-794966)

<a id="sym-795568"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 51 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

[Разбор связанной реализации](symbols-0795.md#sym-794967)

<a id="sym-795569"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 52 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySwapchain(XrSwapchain swapchain)
```

[Разбор связанной реализации](symbols-0795.md#sym-794968)

<a id="sym-795570"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 53 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

[Разбор связанной реализации](symbols-0795.md#sym-794969)

<a id="sym-795571"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 54 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

[Разбор связанной реализации](symbols-0795.md#sym-794970)

<a id="sym-795572"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 55 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794971)

<a id="sym-795573"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 56 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794972)

<a id="sym-795574"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 57 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794973)

<a id="sym-795575"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 58 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndSession(XrSession session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794974)

<a id="sym-795576"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 59 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerRequestExitSession(XrSession session)
```

[Разбор связанной реализации](symbols-0795.md#sym-794975)

<a id="sym-795577"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 60 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

[Разбор связанной реализации](symbols-0795.md#sym-794976)

<a id="sym-795578"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 61 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794977)

<a id="sym-795579"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 62 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794978)

<a id="sym-795580"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 63 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

[Разбор связанной реализации](symbols-0795.md#sym-794979)

<a id="sym-795581"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 64 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

[Разбор связанной реализации](symbols-0795.md#sym-794980)

<a id="sym-795582"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerPathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 65 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

[Разбор связанной реализации](symbols-0795.md#sym-794981)

<a id="sym-795583"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 66 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

[Разбор связанной реализации](symbols-0795.md#sym-794982)

<a id="sym-795584"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 67 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyActionSet(XrActionSet actionSet)
```

[Разбор связанной реализации](symbols-0795.md#sym-794983)

<a id="sym-795585"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 68 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

[Разбор связанной реализации](symbols-0795.md#sym-794984)

<a id="sym-795586"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 69 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyAction(XrAction action)
```

[Разбор связанной реализации](symbols-0795.md#sym-794985)

<a id="sym-795587"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 70 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

[Разбор связанной реализации](symbols-0795.md#sym-794986)

<a id="sym-795588"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 71 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794987)

<a id="sym-795589"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 72 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

[Разбор связанной реализации](symbols-0795.md#sym-794988)

<a id="sym-795590"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 73 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794989)

<a id="sym-795591"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 74 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794990)

<a id="sym-795592"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 75 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794991)

<a id="sym-795593"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 76 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

[Разбор связанной реализации](symbols-0795.md#sym-794992)

<a id="sym-795594"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 77 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794993)

<a id="sym-795595"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 78 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

[Разбор связанной реализации](symbols-0795.md#sym-794994)

<a id="sym-795596"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 79 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

[Разбор связанной реализации](symbols-0795.md#sym-794995)

<a id="sym-795597"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 80 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

[Разбор связанной реализации](symbols-0795.md#sym-794996)

<a id="sym-795598"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 81 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794997)

<a id="sym-795599"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 86 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerInitializeLoaderKHR(const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

[Разбор связанной реализации](symbols-0795.md#sym-794998)

Комментарий исходника

```
XR_KHR_loader_init
```

<a id="sym-795600"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 91 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVisibilityMaskKHR(XrSession session,XrViewConfigurationType viewConfigurationType,uint32_t viewIndex,XrVisibilityMaskTypeKHR visibilityMaskType,XrVisibilityMaskKHR * visibilityMask)
```

[Разбор связанной реализации](symbols-0795.md#sym-794999)

Комментарий исходника

```
XR_KHR_visibility_mask
```

<a id="sym-795601"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 95 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D11GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0795.md#sym-795000)

Комментарий исходника

```
XR_KHR_D3D11_enable
```

<a id="sym-795602"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 100 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D12GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0796.md#sym-795001)

Комментарий исходника

```
XR_KHR_D3D12_enable
```

<a id="sym-795603"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetOpenGLGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 105 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetOpenGLGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsOpenGLKHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0796.md#sym-795002)

Комментарий исходника

```
XR_KHR_opengl_enable
```

<a id="sym-795604"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVulkanGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 110 · prototype

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVulkanGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsVulkanKHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0796.md#sym-795003)

Комментарий исходника

```
XR_KHR_vulkan_enable
```

<a id="sym-795605"></a>

## UE::XRScribe::FOpenXRCaptureLayer::SaveCaptureToFile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeCaptureLayer.h, строка 114 · prototype

```
void UE::XRScribe::FOpenXRCaptureLayer::SaveCaptureToFile()
```

[Разбор связанной реализации](symbols-0795.md#sym-794938)

<a id="sym-795606"></a>

## UXRScribeDeveloperSettings::UXRScribeDeveloperSettings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeDeveloperSettings.h, строка 33 · prototype

```
UXRScribeDeveloperSettings::UXRScribeDeveloperSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0796.md#sym-795004)

<a id="sym-795607"></a>

## UXRScribeDeveloperSettings::GetCategoryName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeDeveloperSettings.h, строка 48 · prototype

```
FName UXRScribeDeveloperSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0796.md#sym-795005)

<a id="sym-795608"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedPathStrings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 42 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedPathStrings(const TMap<XrPath,FName> & PathStringMap)
```

[Разбор связанной реализации](symbols-0796.md#sym-795007)

Комментарий исходника

```
Register information about paths to path strings from the capture

@param PathStringMap Captured map of path handles to FNames
```

<a id="sym-795609"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedWaitFrames

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 51 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedWaitFrames(const TArray<FOpenXRWaitFramePacket> & InWaitFrameHistory)
```

[Разбор связанной реализации](symbols-0796.md#sym-795008)

Комментарий исходника

```
Register information about wait frames from a capture file, in order to build a history of
display times

@param InWaitFrameHistory The WaitFrame packets from the capture
```

<a id="sym-795610"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 60 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedReferenceSpaces(const TArray<FOpenXRCreateReferenceSpacePacket> & CreateReferenceSpacePackets)
```

[Разбор связанной реализации](symbols-0796.md#sym-795009)

Комментарий исходника

```
Register information about reference spaces from a capture file, in order to build a history of
space locations relative to those reference spaces.

@param CreateReferenceSpacePackets The create infos for the captured reference spaces
```

<a id="sym-795611"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 68 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActions(const TArray<FOpenXRCreateActionPacket> & CreateActionPackets)
```

[Разбор связанной реализации](symbols-0796.md#sym-795012)

Комментарий исходника

```
Register information about actions from capture file, in order to fetch action name for mapping between capture and emulation

@param CreateActionPackets The create infos for the captured actions
```

<a id="sym-795612"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 78 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionSpaces(const TArray<FOpenXRCreateActionSpacePacket> & CreateActionSpacePackets)
```

[Разбор связанной реализации](symbols-0796.md#sym-795013)

Комментарий исходника

```
Register information about action spaces from capture file, which we need to build a history of space locations
for XR devices

@param CreateActionSpacePackets The create infos for the captured action spaces
```

<a id="sym-795613"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedSpaceHistories

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 86 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedSpaceHistories(const TMap<XrSpace,TArray<FOpenXRLocateSpacePacket>> & SpaceHistories)
```

[Разбор связанной реализации](symbols-0796.md#sym-795022)

Комментарий исходника

```
Register history of LocateSpace calls

@param SpaceHistories List of LocateSpace histories, with a unified Space per history (but possibly varying BaseSpace)
```

<a id="sym-795614"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionStates

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 99 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterCapturedActionStates(const TArray<FOpenXRSyncActionsPacket> & SyncActionsPackets,const TMap<XrAction,TArray<FOpenXRGetActionStateBooleanPacket>> & BooleanActionStates,const TMap<XrAction,TArray<FOpenXRGetActionStateFloatPacket>> & FloatActionStates,const TMap<XrAction,TArray<FOpenXRGetActionStateVector2fPacket>> & VectorActionStates,const TMap<XrAction,TArray<FOpenXRGetActionStatePosePacket>> & PoseActionStates)
```

[Разбор связанной реализации](symbols-0796.md#sym-795023)

Комментарий исходника

```
Register history of GetActionState + SyncActions calls

@param SyncActionsPackets List of SyncActions calls
@param BooleanActionStates Per-action history of boolean action states
@param FloatActionStates Per-action history of float action states
@param VectorActionStates Per-action history of Vector2f action states
@param PoseActionStates Per-action history of Pose action states (indicating whether pose is valid or not, not actual pose data)
```

<a id="sym-795615"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedHistories

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 109 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedHistories()
```

[Разбор связанной реализации](symbols-0796.md#sym-795025)

Комментарий исходника

```
Process all captured pose and action state histories at once, in order to create a unified timeline
```

<a id="sym-795616"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 118 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedPath(FName PathString,XrPath Path)
```

[Разбор связанной реализации](symbols-0796.md#sym-795026)

Комментарий исходника

```
Register emulated path. Manager needs this to match paths between capture and emulation.

@param PathString String used to create path
@param Path Emulation-created path handle
```

<a id="sym-795617"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 128 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedAction(FName ActionName,XrAction Action,XrActionType ActionType)
```

[Разбор связанной реализации](symbols-0796.md#sym-795027)

Комментарий исходника

```
Register emulated action. Manager needs this to match emulated actions against captured action state histories

@param ActionName String used for action name
@param Action Emulation-created action handle
@param ActionType Action-type to facilitate history type lookup
```

<a id="sym-795618"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 138 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedReferenceSpace(const XrReferenceSpaceCreateInfo & CreateInfo,XrSpace SpaceHandle)
```

[Разбор связанной реализации](symbols-0796.md#sym-795037)

Комментарий исходника

```
Register emulated reference space. Pose manager needs this to match the new emulated reference space against
a captured reference space of similar attributes.

@param CreateInfo Create info for emulated reference space, in order to match against captured history of similarly configured space
@param SpaceHandle Emulation generated handle for new space
```

<a id="sym-795619"></a>

## UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 149 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::RegisterEmulatedActionSpace(TStaticArray<ANSICHAR,XR_MAX_ACTION_NAME_SIZE> & ActionName,const XrActionSpaceCreateInfo & SpaceCreateInfo,XrSpace SpaceHandle)
```

[Разбор связанной реализации](symbols-0796.md#sym-795038)

Комментарий исходника

```
Register emulated action space. Pose manager needs this to match emulated action space against
a captured action space with matching action name.

@param ActionName Name from action create info
@param SpaceCreateInfo Create info for emulated action space, in order to match against captured history of similarly configured space
@param SpaceHandle Emulation generated handle for new space
```

<a id="sym-795620"></a>

## UE::XRScribe::FOpenXRActionPoseManager::AddEmulatedFrameTime

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 160 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::AddEmulatedFrameTime(XrTime Time,int32 FrameNum)
```

[Разбор связанной реализации](symbols-0796.md#sym-795039)

Комментарий исходника

```
Add time and frame number in order to generate interpolated poses
We use the frame numbers to index into a relative history of the poses, and the time
for frame matching + interpolation, because LocateSpace calls only provide a time argument

@param Time Emulation generated time for new frame
@param FrameNum Emulation generated frame index
```

<a id="sym-795621"></a>

## UE::XRScribe::FOpenXRActionPoseManager::DoesActionContainPoseHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 170 · prototype

```
bool UE::XRScribe::FOpenXRActionPoseManager::DoesActionContainPoseHistory(TStaticArray<ANSICHAR,XR_MAX_ACTION_NAME_SIZE> & ActionName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795040)

Комментарий исходника

```
If we have a pose history for the action, then xrGetActionStatePose can
tell the client that the action is active, and poses are ready to fetch

@param ActionName Name from action create info

return ActionName has available pose history
```

<a id="sym-795622"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedPoseForTime

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 181 · prototype

```
XrSpaceLocation UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedPoseForTime(XrSpace LocatingSpace,XrSpace BaseSpace,XrTime Time)
```

[Разбор связанной реализации](symbols-0796.md#sym-795041)

Комментарий исходника

```
Fetch a pose generated from the captured history, by using space handles and times generated by the emulated runtime

@param LocatingSpace Generated pose is associated with this space
@param BaseSpace Generated pose is relative to this space
@param Time Time of requested pose, relative to the known times from the emulated runtime

return Location derived from captured history if available, or default location if request is unknown or invalid
```

<a id="sym-795623"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 192 · prototype

```
XrActionStateBoolean UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateBoolean(const XrActionStateGetInfo * GetInfo,XrTime LastSyncTime)
```

[Разбор связанной реализации](symbols-0796.md#sym-795042)

Комментарий исходника

```
Fetch an action state generated from the captured history, by using XrActionStateGetInfo and most recent sync time
The function itself is used to designate between different action state histories (bool, float, vector2f). 

@param GetInfo provides an action handle and subpath
@param LastSyncTime The sync time is managed by the emulation layer, and used to offset into the captured history.

return Action state derived from captured history if available, or default inactive state if action/subpath aren't available.
```

<a id="sym-795624"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 193 · prototype

```
XrActionStateFloat UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateFloat(const XrActionStateGetInfo * GetInfo,XrTime LastSyncTime)
```

[Разбор связанной реализации](symbols-0796.md#sym-795043)

<a id="sym-795625"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 194 · prototype

```
XrActionStateVector2f UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionStateVector2f(const XrActionStateGetInfo * GetInfo,XrTime LastSyncTime)
```

[Разбор связанной реализации](symbols-0796.md#sym-795044)

<a id="sym-795626"></a>

## UE::XRScribe::FOpenXRActionPoseManager::OnSessionTeardown

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 200 · function

```
void UE::XRScribe::FOpenXRActionPoseManager::OnSessionTeardown()
```

Выполняет присваивание EmulatedBaseTime из INT64_MAX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в EmulatedBaseTime значение INT64_MAX
```

<a id="sym-795627"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCapturedReferenceSpaceType

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 234 · prototype

```
XrReferenceSpaceType UE::XRScribe::FOpenXRActionPoseManager::GetCapturedReferenceSpaceType(XrSpace CapturedSpace)
```

[Разбор связанной реализации](symbols-0796.md#sym-795010)

Комментарий исходника

```
Helper function to fetch underlying reference space type from opaque XrSpace handle
```

<a id="sym-795628"></a>

## UE::XRScribe::FOpenXRActionPoseManager::VerifyCapturedActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 239 · prototype

```
bool UE::XRScribe::FOpenXRActionPoseManager::VerifyCapturedActionSpace(XrSpace CapturedSpace)
```

[Разбор связанной реализации](symbols-0796.md#sym-795014)

Комментарий исходника

```
Helper function to validate captured space is an action space
```

<a id="sym-795629"></a>

## UE::XRScribe::FOpenXRActionPoseManager::CalculateCapturedTimeRange

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 244 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::CalculateCapturedTimeRange()
```

[Разбор связанной реализации](symbols-0796.md#sym-795024)

Комментарий исходника

```
Helper function to determine full time range of capture
```

<a id="sym-795630"></a>

## UE::XRScribe::FOpenXRActionPoseManager::FilterSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 249 · prototype

```
bool UE::XRScribe::FOpenXRActionPoseManager::FilterSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & RawHistory,TArray<FOpenXRLocateSpacePacket> & FilteredHistory)
```

[Разбор связанной реализации](symbols-0796.md#sym-795016)

Комментарий исходника

```
sort and remove duplicates in history for single space
```

<a id="sym-795631"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SliceFilteredSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 254 · prototype

```
TArray<FOpenXRLocateSpacePacket> UE::XRScribe::FOpenXRActionPoseManager::SliceFilteredSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & FilteredHistory)
```

[Разбор связанной реализации](symbols-0796.md#sym-795018)

Комментарий исходника

```
Resample the filtered history in order to ease reading poses back based on time offsets during emulation
```

<a id="sym-795632"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedReferenceSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 256 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedReferenceSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & SpaceHistory)
```

[Разбор связанной реализации](symbols-0796.md#sym-795019)

<a id="sym-795633"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedActionSpaceHistory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 257 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::ProcessCapturedActionSpaceHistory(const TArray<FOpenXRLocateSpacePacket> & SpaceHistory)
```

[Разбор связанной реализации](symbols-0796.md#sym-795020)

<a id="sym-795634"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 259 · prototype

```
FName UE::XRScribe::FOpenXRActionPoseManager::GetEmulatedActionName(XrAction Action)
```

[Разбор связанной реализации](symbols-0796.md#sym-795028)

<a id="sym-795635"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GenerateReplaySliceIndexFromTime

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 264 · prototype

```
int64 UE::XRScribe::FOpenXRActionPoseManager::GenerateReplaySliceIndexFromTime(XrTime EmulatedTime)
```

[Разбор связанной реализации](symbols-0796.md#sym-795029)

Комментарий исходника

```
Helper function to generate index into captured history from emulated time (offset from emulated session start)
```

<a id="sym-795636"></a>

## UE::XRScribe::FOpenXRActionPoseManager::ValidateSubpath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 266 · prototype

```
bool UE::XRScribe::FOpenXRActionPoseManager::ValidateSubpath(const TSet<FName> & ValidSubpaths,XrPath ActionSubPath)
```

[Разбор связанной реализации](symbols-0796.md#sym-795030)

<a id="sym-795637"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedBooleanState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 271 · prototype

```
const XrActionStateBoolean UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedBooleanState(FName ActionName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795031)

Комментарий исходника

```
Helper function to managed 'cached' action states, because we're only supposed to update on state changes
```

<a id="sym-795638"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedBooleanState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 272 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedBooleanState(FName ActionName,const XrActionStateBoolean & EmulatedState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795032)

<a id="sym-795639"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedFloatState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 273 · prototype

```
const XrActionStateFloat UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedFloatState(FName ActionName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795033)

<a id="sym-795640"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedFloatState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 274 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedFloatState(FName ActionName,const XrActionStateFloat & EmulatedState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795034)

<a id="sym-795641"></a>

## UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedVector2fState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 275 · prototype

```
const XrActionStateVector2f UE::XRScribe::FOpenXRActionPoseManager::GetCachedEmulatedVector2fState(FName ActionName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795035)

<a id="sym-795642"></a>

## UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedVector2fState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulatedPoseManager.h, строка 276 · prototype

```
void UE::XRScribe::FOpenXRActionPoseManager::SetCachedEmulatedVector2fState(FName ActionName,const XrActionStateVector2f & EmulatedState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795036)

<a id="sym-795643"></a>

## UE::XRScribe::FOpenXREmulationLayer::FOpenXREmulationLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 28 · prototype

```
UE::XRScribe::FOpenXREmulationLayer::FOpenXREmulationLayer()
```

[Разбор связанной реализации](symbols-0796.md#sym-795057)

Комментарий исходника

```
The constructor + destructor need to be defined in cpp file in order for TUniquePtr of forward decl to work (FOpenXREmulatedInstance)
```

<a id="sym-795644"></a>

## UE::XRScribe::FOpenXREmulationLayer::SupportsInstanceExtension

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 31 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::SupportsInstanceExtension(const ANSICHAR * ExtensionName)
```

[Разбор связанной реализации](symbols-0796.md#sym-795059)

<a id="sym-795645"></a>

## UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromFile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 33 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromFile(const FString & EmulationLoadPath)
```

[Разбор связанной реализации](symbols-0796.md#sym-795061)

<a id="sym-795646"></a>

## UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromData

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 34 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::LoadCaptureFromData(const TArray<uint8> & EncodedData)
```

[Разбор связанной реализации](symbols-0796.md#sym-795062)

<a id="sym-795647"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 37 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

[Разбор связанной реализации](symbols-0796.md#sym-795082)

Комментарий исходника

```
Global
```

<a id="sym-795648"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 38 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

[Разбор связанной реализации](symbols-0796.md#sym-795083)

<a id="sym-795649"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 39 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

[Разбор связанной реализации](symbols-0796.md#sym-795084)

<a id="sym-795650"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 42 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyInstance(XrInstance instance)
```

[Разбор связанной реализации](symbols-0796.md#sym-795085)

Комментарий исходника

```
Instance
```

<a id="sym-795651"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 43 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

[Разбор связанной реализации](symbols-0796.md#sym-795086)

<a id="sym-795652"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerPollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 44 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

[Разбор связанной реализации](symbols-0796.md#sym-795087)

<a id="sym-795653"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 45 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

[Разбор связанной реализации](symbols-0796.md#sym-795088)

<a id="sym-795654"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 46 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

[Разбор связанной реализации](symbols-0796.md#sym-795089)

<a id="sym-795655"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 47 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

[Разбор связанной реализации](symbols-0796.md#sym-795090)

<a id="sym-795656"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 48 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

[Разбор связанной реализации](symbols-0796.md#sym-795091)

<a id="sym-795657"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 49 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

[Разбор связанной реализации](symbols-0796.md#sym-795092)

<a id="sym-795658"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 50 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

[Разбор связанной реализации](symbols-0796.md#sym-795093)

<a id="sym-795659"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 51 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySession(XrSession session)
```

[Разбор связанной реализации](symbols-0796.md#sym-795094)

<a id="sym-795660"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 52 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

[Разбор связанной реализации](symbols-0796.md#sym-795095)

<a id="sym-795661"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 53 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

[Разбор связанной реализации](symbols-0796.md#sym-795096)

<a id="sym-795662"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 54 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

[Разбор связанной реализации](symbols-0796.md#sym-795097)

<a id="sym-795663"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 55 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

[Разбор связанной реализации](symbols-0796.md#sym-795098)

<a id="sym-795664"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 56 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

[Разбор связанной реализации](symbols-0796.md#sym-795099)

<a id="sym-795665"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 57 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySpace(XrSpace space)
```

[Разбор связанной реализации](symbols-0796.md#sym-795100)

<a id="sym-795666"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 58 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

[Разбор связанной реализации](symbols-0796.md#sym-795102)

<a id="sym-795667"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 59 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

[Разбор связанной реализации](symbols-0796.md#sym-795103)

<a id="sym-795668"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 60 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

[Разбор связанной реализации](symbols-0796.md#sym-795104)

<a id="sym-795669"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 61 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

[Разбор связанной реализации](symbols-0796.md#sym-795105)

<a id="sym-795670"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 62 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

[Разбор связанной реализации](symbols-0796.md#sym-795106)

<a id="sym-795671"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 63 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroySwapchain(XrSwapchain swapchain)
```

[Разбор связанной реализации](symbols-0796.md#sym-795107)

<a id="sym-795672"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 64 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

[Разбор связанной реализации](symbols-0796.md#sym-795109)

<a id="sym-795673"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 65 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

[Разбор связанной реализации](symbols-0796.md#sym-795110)

<a id="sym-795674"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 66 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795111)

<a id="sym-795675"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 67 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795112)

<a id="sym-795676"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 68 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795113)

<a id="sym-795677"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 69 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEndSession(XrSession session)
```

[Разбор связанной реализации](symbols-0796.md#sym-795114)

<a id="sym-795678"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 70 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerRequestExitSession(XrSession session)
```

[Разбор связанной реализации](symbols-0796.md#sym-795115)

<a id="sym-795679"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 71 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795116)

<a id="sym-795680"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 72 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795117)

<a id="sym-795681"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 73 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795118)

<a id="sym-795682"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 74 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

[Разбор связанной реализации](symbols-0796.md#sym-795119)

<a id="sym-795683"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 75 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

[Разбор связанной реализации](symbols-0796.md#sym-795120)

<a id="sym-795684"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerPathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 76 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

[Разбор связанной реализации](symbols-0796.md#sym-795121)

<a id="sym-795685"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 77 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

[Разбор связанной реализации](symbols-0796.md#sym-795122)

<a id="sym-795686"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 78 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyActionSet(XrActionSet actionSet)
```

[Разбор связанной реализации](symbols-0796.md#sym-795123)

<a id="sym-795687"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 79 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

[Разбор связанной реализации](symbols-0796.md#sym-795125)

<a id="sym-795688"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 80 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerDestroyAction(XrAction action)
```

[Разбор связанной реализации](symbols-0796.md#sym-795126)

<a id="sym-795689"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 81 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

[Разбор связанной реализации](symbols-0796.md#sym-795128)

<a id="sym-795690"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 82 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795129)

<a id="sym-795691"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 83 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

[Разбор связанной реализации](symbols-0796.md#sym-795130)

<a id="sym-795692"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 84 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

[Разбор связанной реализации](symbols-0796.md#sym-795131)

<a id="sym-795693"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 85 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

[Разбор связанной реализации](symbols-0796.md#sym-795132)

<a id="sym-795694"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 86 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

[Разбор связанной реализации](symbols-0796.md#sym-795133)

<a id="sym-795695"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 87 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

[Разбор связанной реализации](symbols-0796.md#sym-795134)

<a id="sym-795696"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 88 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795135)

<a id="sym-795697"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 89 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

[Разбор связанной реализации](symbols-0796.md#sym-795136)

<a id="sym-795698"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 90 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

[Разбор связанной реализации](symbols-0796.md#sym-795137)

<a id="sym-795699"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 91 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

[Разбор связанной реализации](symbols-0796.md#sym-795138)

<a id="sym-795700"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 92 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795139)

<a id="sym-795701"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 97 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerInitializeLoaderKHR(const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795140)

Комментарий исходника

```
XR_KHR_loader_init
```

<a id="sym-795702"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 102 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVisibilityMaskKHR(XrSession session,XrViewConfigurationType viewConfigurationType,uint32_t viewIndex,XrVisibilityMaskTypeKHR visibilityMaskType,XrVisibilityMaskKHR * visibilityMask)
```

[Разбор связанной реализации](symbols-0796.md#sym-795141)

Комментарий исходника

```
XR_KHR_visibility_mask
```

<a id="sym-795703"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 106 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D11GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0796.md#sym-795142)

Комментарий исходника

```
XR_KHR_D3D11_enable
```

<a id="sym-795704"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 111 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetD3D12GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0796.md#sym-795143)

Комментарий исходника

```
XR_KHR_D3D12_enable
```

<a id="sym-795705"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetOpenGLGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 116 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetOpenGLGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsOpenGLKHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0796.md#sym-795144)

Комментарий исходника

```
XR_KHR_opengl_enable
```

<a id="sym-795706"></a>

## UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVulkanGraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 121 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::XrLayerGetVulkanGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsVulkanKHR * graphicsRequirements)
```

[Разбор связанной реализации](symbols-0796.md#sym-795145)

Комментарий исходника

```
XR_KHR_vulkan_enable
```

<a id="sym-795707"></a>

## UE::XRScribe::FOpenXREmulationLayer::PostLoadActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 125 · prototype

```
void UE::XRScribe::FOpenXREmulationLayer::PostLoadActions()
```

[Разбор связанной реализации](symbols-0796.md#sym-795063)

<a id="sym-795708"></a>

## UE::XRScribe::FOpenXREmulationLayer::InstanceHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 127 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::InstanceHandleCheck(XrInstance InputInstance)
```

[Разбор связанной реализации](symbols-0796.md#sym-795066)

<a id="sym-795709"></a>

## UE::XRScribe::FOpenXREmulationLayer::SystemIdCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 128 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::SystemIdCheck(XrSystemId InputSystemId)
```

[Разбор связанной реализации](symbols-0796.md#sym-795067)

<a id="sym-795710"></a>

## UE::XRScribe::FOpenXREmulationLayer::SessionHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 129 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::SessionHandleCheck(XrSession InputSession)
```

[Разбор связанной реализации](symbols-0796.md#sym-795068)

<a id="sym-795711"></a>

## UE::XRScribe::FOpenXREmulationLayer::SpaceHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 131 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::SpaceHandleCheck(XrSpace InputSpace)
```

[Разбор связанной реализации](symbols-0796.md#sym-795069)

<a id="sym-795712"></a>

## UE::XRScribe::FOpenXREmulationLayer::SwapchainHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 132 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::SwapchainHandleCheck(XrSwapchain InputSwapchain)
```

[Разбор связанной реализации](symbols-0796.md#sym-795071)

<a id="sym-795713"></a>

## UE::XRScribe::FOpenXREmulationLayer::ActionSetHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 133 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::ActionSetHandleCheck(XrActionSet InputActionSet)
```

[Разбор связанной реализации](symbols-0796.md#sym-795073)

<a id="sym-795714"></a>

## UE::XRScribe::FOpenXREmulationLayer::ActionHandleCheck

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 134 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::ActionHandleCheck(XrAction InputAction)
```

[Разбор связанной реализации](symbols-0796.md#sym-795075)

<a id="sym-795715"></a>

## UE::XRScribe::FOpenXREmulationLayer::IsCurrentSessionRunning

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 136 · prototype

```
bool UE::XRScribe::FOpenXREmulationLayer::IsCurrentSessionRunning()
```

[Разбор связанной реализации](symbols-0796.md#sym-795076)

<a id="sym-795716"></a>

## UE::XRScribe::FOpenXREmulationLayer::UpdateSessionState

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 138 · prototype

```
void UE::XRScribe::FOpenXREmulationLayer::UpdateSessionState(FOpenXREmulatedSession & Session,XrSessionState AfterState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795078)

<a id="sym-795717"></a>

## UE::XRScribe::FOpenXREmulationLayer::SetupGraphicsBinding

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 139 · prototype

```
XrResult UE::XRScribe::FOpenXREmulationLayer::SetupGraphicsBinding(const XrSystemId SystemId,const void * InBinding,TUniquePtr<FOpenXREmulatedSession> & Session)
```

[Разбор связанной реализации](symbols-0796.md#sym-795079)

<a id="sym-795718"></a>

## UE::XRScribe::FOpenXREmulationLayer::ConvertPlatformFormat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 141 · prototype

```
EPixelFormat UE::XRScribe::FOpenXREmulationLayer::ConvertPlatformFormat(int64 PlatformFormat)
```

[Разбор связанной реализации](symbols-0796.md#sym-795080)

<a id="sym-795719"></a>

## UE::XRScribe::FOpenXREmulationLayer::ConvertXrSwapchainFlagsToTextureCreateFlags

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeEmulationLayer.h, строка 142 · prototype

```
ETextureCreateFlags UE::XRScribe::FOpenXREmulationLayer::ConvertXrSwapchainFlagsToTextureCreateFlags(const XrSwapchainCreateInfo * CreateInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795081)

<a id="sym-795720"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 12 · prototype

```
FArchive & operator <<(FArchive & Ar,XrApiLayerProperties & LayerProperty)
```

[Разбор связанной реализации](symbols-0796.md#sym-795146)

Комментарий исходника

```
OpenXR types operator<< implementation has to be in the global namespace
```

<a id="sym-795721"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 13 · prototype

```
FArchive & operator <<(FArchive & Ar,XrExtensionProperties & ExtensionProperty)
```

[Разбор связанной реализации](symbols-0796.md#sym-795147)

<a id="sym-795722"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 14 · prototype

```
FArchive & operator <<(FArchive & Ar,XrSystemGetInfo & SystemGetInfo)
```

[Разбор связанной реализации](symbols-0796.md#sym-795150)

<a id="sym-795723"></a>

## operator <<

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 15 · prototype

```
FArchive & operator <<(FArchive & Ar,XrSystemProperties & SystemProperties)
```

[Разбор связанной реализации](symbols-0796.md#sym-795151)

<a id="sym-795724"></a>

## UE::XRScribe::FOpenXRAPIPacketBase::FOpenXRAPIPacketBase

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 189 · prototype

```
UE::XRScribe::FOpenXRAPIPacketBase::FOpenXRAPIPacketBase(XrResult InResult,EOpenXRAPIPacketId InApiId)
```

[Разбор связанной реализации](symbols-0796.md#sym-795203)

<a id="sym-795725"></a>

## UE::XRScribe::FOpenXRAPIPacketBase::FOpenXRAPIPacketBase

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 192 · prototype

```
UE::XRScribe::FOpenXRAPIPacketBase::FOpenXRAPIPacketBase()
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-795726"></a>

## UE::XRScribe::FOpenXREnumerateApiLayerPropertiesPacket::FOpenXREnumerateApiLayerPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 208 · prototype

```
UE::XRScribe::FOpenXREnumerateApiLayerPropertiesPacket::FOpenXREnumerateApiLayerPropertiesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795205)

<a id="sym-795727"></a>

## UE::XRScribe::FOpenXREnumerateInstanceExtensionPropertiesPacket::FOpenXREnumerateInstanceExtensionPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 218 · prototype

```
UE::XRScribe::FOpenXREnumerateInstanceExtensionPropertiesPacket::FOpenXREnumerateInstanceExtensionPropertiesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795207)

<a id="sym-795728"></a>

## UE::XRScribe::FOpenXRCreateInstancePacket::FOpenXRCreateInstancePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 249 · prototype

```
UE::XRScribe::FOpenXRCreateInstancePacket::FOpenXRCreateInstancePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795209)

<a id="sym-795729"></a>

## UE::XRScribe::FOpenXRDestroyInstancePacket::FOpenXRDestroyInstancePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 258 · prototype

```
UE::XRScribe::FOpenXRDestroyInstancePacket::FOpenXRDestroyInstancePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795211)

<a id="sym-795730"></a>

## UE::XRScribe::FOpenXRGetInstancePropertiesPacket::FOpenXRGetInstancePropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 268 · prototype

```
UE::XRScribe::FOpenXRGetInstancePropertiesPacket::FOpenXRGetInstancePropertiesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795213)

<a id="sym-795731"></a>

## UE::XRScribe::FOpenXRGetSystemPacket::FOpenXRGetSystemPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 279 · prototype

```
UE::XRScribe::FOpenXRGetSystemPacket::FOpenXRGetSystemPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795215)

<a id="sym-795732"></a>

## UE::XRScribe::FOpenXRGetSystemPropertiesPacket::FOpenXRGetSystemPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 290 · prototype

```
UE::XRScribe::FOpenXRGetSystemPropertiesPacket::FOpenXRGetSystemPropertiesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795217)

<a id="sym-795733"></a>

## UE::XRScribe::FOpenXREnumerateEnvironmentBlendModesPacket::FOpenXREnumerateEnvironmentBlendModesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 302 · prototype

```
UE::XRScribe::FOpenXREnumerateEnvironmentBlendModesPacket::FOpenXREnumerateEnvironmentBlendModesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795219)

<a id="sym-795734"></a>

## UE::XRScribe::FOpenXRCreateSessionPacket::FOpenXRCreateSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 313 · prototype

```
UE::XRScribe::FOpenXRCreateSessionPacket::FOpenXRCreateSessionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795221)

<a id="sym-795735"></a>

## UE::XRScribe::FOpenXRDestroySessionPacket::FOpenXRDestroySessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 322 · prototype

```
UE::XRScribe::FOpenXRDestroySessionPacket::FOpenXRDestroySessionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795223)

<a id="sym-795736"></a>

## UE::XRScribe::FOpenXREnumerateReferenceSpacesPacket::FOpenXREnumerateReferenceSpacesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 332 · prototype

```
UE::XRScribe::FOpenXREnumerateReferenceSpacesPacket::FOpenXREnumerateReferenceSpacesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795225)

<a id="sym-795737"></a>

## UE::XRScribe::FOpenXRCreateReferenceSpacePacket::FOpenXRCreateReferenceSpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 343 · prototype

```
UE::XRScribe::FOpenXRCreateReferenceSpacePacket::FOpenXRCreateReferenceSpacePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795227)

<a id="sym-795738"></a>

## UE::XRScribe::FOpenXRGetReferenceSpaceBoundsRectPacket::FOpenXRGetReferenceSpaceBoundsRectPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 354 · prototype

```
UE::XRScribe::FOpenXRGetReferenceSpaceBoundsRectPacket::FOpenXRGetReferenceSpaceBoundsRectPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795229)

<a id="sym-795739"></a>

## UE::XRScribe::FOpenXRCreateActionSpacePacket::FOpenXRCreateActionSpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 365 · prototype

```
UE::XRScribe::FOpenXRCreateActionSpacePacket::FOpenXRCreateActionSpacePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795231)

<a id="sym-795740"></a>

## UE::XRScribe::FOpenXRLocateSpacePacket::FOpenXRLocateSpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 377 · prototype

```
UE::XRScribe::FOpenXRLocateSpacePacket::FOpenXRLocateSpacePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795233)

<a id="sym-795741"></a>

## UE::XRScribe::FOpenXRDestroySpacePacket::FOpenXRDestroySpacePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 386 · prototype

```
UE::XRScribe::FOpenXRDestroySpacePacket::FOpenXRDestroySpacePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795235)

<a id="sym-795742"></a>

## UE::XRScribe::FOpenXREnumerateViewConfigurationsPacket::FOpenXREnumerateViewConfigurationsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 397 · prototype

```
UE::XRScribe::FOpenXREnumerateViewConfigurationsPacket::FOpenXREnumerateViewConfigurationsPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795237)

<a id="sym-795743"></a>

## UE::XRScribe::FOpenXRGetViewConfigurationPropertiesPacket::FOpenXRGetViewConfigurationPropertiesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 409 · prototype

```
UE::XRScribe::FOpenXRGetViewConfigurationPropertiesPacket::FOpenXRGetViewConfigurationPropertiesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795239)

<a id="sym-795744"></a>

## UE::XRScribe::FOpenXREnumerateViewConfigurationViewsPacket::FOpenXREnumerateViewConfigurationViewsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 421 · prototype

```
UE::XRScribe::FOpenXREnumerateViewConfigurationViewsPacket::FOpenXREnumerateViewConfigurationViewsPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795241)

<a id="sym-795745"></a>

## UE::XRScribe::FOpenXREnumerateSwapchainFormatsPacket::FOpenXREnumerateSwapchainFormatsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 431 · prototype

```
UE::XRScribe::FOpenXREnumerateSwapchainFormatsPacket::FOpenXREnumerateSwapchainFormatsPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795243)

<a id="sym-795746"></a>

## UE::XRScribe::FOpenXRCreateSwapchainPacket::FOpenXRCreateSwapchainPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 442 · prototype

```
UE::XRScribe::FOpenXRCreateSwapchainPacket::FOpenXRCreateSwapchainPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795245)

<a id="sym-795747"></a>

## UE::XRScribe::FOpenXRDestroySwapchainPacket::FOpenXRDestroySwapchainPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 451 · prototype

```
UE::XRScribe::FOpenXRDestroySwapchainPacket::FOpenXRDestroySwapchainPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795247)

<a id="sym-795748"></a>

## UE::XRScribe::FOpenXREnumerateSwapchainImagesPacket::FOpenXREnumerateSwapchainImagesPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 461 · prototype

```
UE::XRScribe::FOpenXREnumerateSwapchainImagesPacket::FOpenXREnumerateSwapchainImagesPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795249)

<a id="sym-795749"></a>

## UE::XRScribe::FOpenXRAcquireSwapchainImagePacket::FOpenXRAcquireSwapchainImagePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 472 · prototype

```
UE::XRScribe::FOpenXRAcquireSwapchainImagePacket::FOpenXRAcquireSwapchainImagePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795251)

<a id="sym-795750"></a>

## UE::XRScribe::FOpenXRWaitSwapchainImagePacket::FOpenXRWaitSwapchainImagePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 482 · prototype

```
UE::XRScribe::FOpenXRWaitSwapchainImagePacket::FOpenXRWaitSwapchainImagePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795253)

<a id="sym-795751"></a>

## UE::XRScribe::FOpenXRReleaseSwapchainImagePacket::FOpenXRReleaseSwapchainImagePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 492 · prototype

```
UE::XRScribe::FOpenXRReleaseSwapchainImagePacket::FOpenXRReleaseSwapchainImagePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795255)

<a id="sym-795752"></a>

## UE::XRScribe::FOpenXRBeginSessionPacket::FOpenXRBeginSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 502 · prototype

```
UE::XRScribe::FOpenXRBeginSessionPacket::FOpenXRBeginSessionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795257)

<a id="sym-795753"></a>

## UE::XRScribe::FOpenXREndSessionPacket::FOpenXREndSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 511 · prototype

```
UE::XRScribe::FOpenXREndSessionPacket::FOpenXREndSessionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795259)

<a id="sym-795754"></a>

## UE::XRScribe::FOpenXRRequestExitSessionPacket::FOpenXRRequestExitSessionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 520 · prototype

```
UE::XRScribe::FOpenXRRequestExitSessionPacket::FOpenXRRequestExitSessionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795261)

<a id="sym-795755"></a>

## UE::XRScribe::FOpenXRWaitFramePacket::FOpenXRWaitFramePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 531 · prototype

```
UE::XRScribe::FOpenXRWaitFramePacket::FOpenXRWaitFramePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795263)

<a id="sym-795756"></a>

## UE::XRScribe::FOpenXRBeginFramePacket::FOpenXRBeginFramePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 541 · prototype

```
UE::XRScribe::FOpenXRBeginFramePacket::FOpenXRBeginFramePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795265)

<a id="sym-795757"></a>

## UE::XRScribe::FOpenXREndFramePacket::FOpenXREndFramePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 564 · prototype

```
UE::XRScribe::FOpenXREndFramePacket::FOpenXREndFramePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795267)

<a id="sym-795758"></a>

## UE::XRScribe::FOpenXRLocateViewsPacket::FOpenXRLocateViewsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 576 · prototype

```
UE::XRScribe::FOpenXRLocateViewsPacket::FOpenXRLocateViewsPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795269)

<a id="sym-795759"></a>

## UE::XRScribe::FOpenXRStringToPathPacket::FOpenXRStringToPathPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 587 · prototype

```
UE::XRScribe::FOpenXRStringToPathPacket::FOpenXRStringToPathPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795271)

<a id="sym-795760"></a>

## UE::XRScribe::FOpenXRPathToStringPacket::FOpenXRPathToStringPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 598 · prototype

```
UE::XRScribe::FOpenXRPathToStringPacket::FOpenXRPathToStringPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795273)

<a id="sym-795761"></a>

## UE::XRScribe::FOpenXRCreateActionSetPacket::FOpenXRCreateActionSetPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 609 · prototype

```
UE::XRScribe::FOpenXRCreateActionSetPacket::FOpenXRCreateActionSetPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795275)

<a id="sym-795762"></a>

## UE::XRScribe::FOpenXRDestroyActionSetPacket::FOpenXRDestroyActionSetPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 618 · prototype

```
UE::XRScribe::FOpenXRDestroyActionSetPacket::FOpenXRDestroyActionSetPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795277)

<a id="sym-795763"></a>

## UE::XRScribe::FOpenXRCreateActionPacket::FOpenXRCreateActionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 642 · prototype

```
UE::XRScribe::FOpenXRCreateActionPacket::FOpenXRCreateActionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795279)

<a id="sym-795764"></a>

## UE::XRScribe::FOpenXRDestroyActionPacket::FOpenXRDestroyActionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 651 · prototype

```
UE::XRScribe::FOpenXRDestroyActionPacket::FOpenXRDestroyActionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795281)

<a id="sym-795765"></a>

## UE::XRScribe::FOpenXRSuggestInteractionProfileBindingsPacket::FOpenXRSuggestInteractionProfileBindingsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 670 · prototype

```
UE::XRScribe::FOpenXRSuggestInteractionProfileBindingsPacket::FOpenXRSuggestInteractionProfileBindingsPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795283)

<a id="sym-795766"></a>

## UE::XRScribe::FOpenXRAttachSessionActionSetsPacket::FOpenXRAttachSessionActionSetsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 686 · prototype

```
UE::XRScribe::FOpenXRAttachSessionActionSetsPacket::FOpenXRAttachSessionActionSetsPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795285)

<a id="sym-795767"></a>

## UE::XRScribe::FOpenXRGetCurrentInteractionProfilePacket::FOpenXRGetCurrentInteractionProfilePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 697 · prototype

```
UE::XRScribe::FOpenXRGetCurrentInteractionProfilePacket::FOpenXRGetCurrentInteractionProfilePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795287)

<a id="sym-795768"></a>

## UE::XRScribe::FOpenXRGetActionStateBooleanPacket::FOpenXRGetActionStateBooleanPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 708 · prototype

```
UE::XRScribe::FOpenXRGetActionStateBooleanPacket::FOpenXRGetActionStateBooleanPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795289)

<a id="sym-795769"></a>

## UE::XRScribe::FOpenXRGetActionStateFloatPacket::FOpenXRGetActionStateFloatPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 719 · prototype

```
UE::XRScribe::FOpenXRGetActionStateFloatPacket::FOpenXRGetActionStateFloatPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795291)

<a id="sym-795770"></a>

## UE::XRScribe::FOpenXRGetActionStateVector2fPacket::FOpenXRGetActionStateVector2fPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 730 · prototype

```
UE::XRScribe::FOpenXRGetActionStateVector2fPacket::FOpenXRGetActionStateVector2fPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795293)

<a id="sym-795771"></a>

## UE::XRScribe::FOpenXRGetActionStatePosePacket::FOpenXRGetActionStatePosePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 741 · prototype

```
UE::XRScribe::FOpenXRGetActionStatePosePacket::FOpenXRGetActionStatePosePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795295)

<a id="sym-795772"></a>

## UE::XRScribe::FOpenXRSyncActionsPacket::FOpenXRSyncActionsPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 757 · prototype

```
UE::XRScribe::FOpenXRSyncActionsPacket::FOpenXRSyncActionsPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795297)

<a id="sym-795773"></a>

## UE::XRScribe::FOpenXREnumerateBoundSourcesForActionPacket::FOpenXREnumerateBoundSourcesForActionPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 768 · prototype

```
UE::XRScribe::FOpenXREnumerateBoundSourcesForActionPacket::FOpenXREnumerateBoundSourcesForActionPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795299)

<a id="sym-795774"></a>

## UE::XRScribe::FOpenXRGetInputSourceLocalizedNamePacket::FOpenXRGetInputSourceLocalizedNamePacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 779 · prototype

```
UE::XRScribe::FOpenXRGetInputSourceLocalizedNamePacket::FOpenXRGetInputSourceLocalizedNamePacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795301)

<a id="sym-795775"></a>

## UE::XRScribe::FOpenXRApplyHapticFeedbackPacket::FOpenXRApplyHapticFeedbackPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 790 · prototype

```
UE::XRScribe::FOpenXRApplyHapticFeedbackPacket::FOpenXRApplyHapticFeedbackPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795303)

<a id="sym-795776"></a>

## UE::XRScribe::FOpenXRStopHapticFeedbackPacket::FOpenXRStopHapticFeedbackPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 800 · prototype

```
UE::XRScribe::FOpenXRStopHapticFeedbackPacket::FOpenXRStopHapticFeedbackPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795305)

<a id="sym-795777"></a>

## UE::XRScribe::FOpenXRInitializeLoaderKHRPacket::FOpenXRInitializeLoaderKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 812 · prototype

```
UE::XRScribe::FOpenXRInitializeLoaderKHRPacket::FOpenXRInitializeLoaderKHRPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795307)

<a id="sym-795778"></a>

## UE::XRScribe::FOpenXRGetVisibilityMaskKHRPacket::FOpenXRGetVisibilityMaskKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 838 · prototype

```
UE::XRScribe::FOpenXRGetVisibilityMaskKHRPacket::FOpenXRGetVisibilityMaskKHRPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795309)

<a id="sym-795779"></a>

## UE::XRScribe::FOpenXRGetD3D11GraphicsRequirementsKHRPacket::FOpenXRGetD3D11GraphicsRequirementsKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 851 · prototype

```
UE::XRScribe::FOpenXRGetD3D11GraphicsRequirementsKHRPacket::FOpenXRGetD3D11GraphicsRequirementsKHRPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795311)

<a id="sym-795780"></a>

## UE::XRScribe::FOpenXRGetD3D12GraphicsRequirementsKHRPacket::FOpenXRGetD3D12GraphicsRequirementsKHRPacket

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Public/XRScribeFileFormat.h, строка 865 · prototype

```
UE::XRScribe::FOpenXRGetD3D12GraphicsRequirementsKHRPacket::FOpenXRGetD3D12GraphicsRequirementsKHRPacket(XrResult InResult)
```

[Разбор связанной реализации](symbols-0796.md#sym-795313)

<a id="sym-795781"></a>

## UXRVisualizationLoadHelper::UXRVisualizationLoadHelper

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 21 · function

```
UXRVisualizationLoadHelper::UXRVisualizationLoadHelper(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–53

```
22 Инициализирует — : Super(ObjectInitializer)
24 Если (!IsDefaultSubobject())
27   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UStaticMesh> GenericHMDMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> OculusControllerMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> ViveControllerMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> STEMControllerMesh; FConstructorStatics() : GenericHMDMesh(TEXT("/Engine/VREditor/Devices/Generic/GenericHMD.GenericHMD")) , OculusControllerMesh(TEXT("/Engine/VREditor/Devices/Oculus/OculusControllerMesh.OculusControllerMesh")) , ViveControllerMesh(TEXT("/Engine/VREditor/Devices/Vive/ViveControllerMesh.ViveControllerMesh")) , STEMControllerMesh(TEXT("/Engine/VREditor/Devices/STEM/STEMControllerMesh.STEMControllerMesh")) { } }
41   Объявляет — static FConstructorStatics ConstructorStatics;
43   Записывает в GenericHMD значение ConstructorStatics.GenericHMDMesh.Object
44   Записывает в OculusControllerMesh значение ConstructorStatics.OculusControllerMesh.Object
45   Записывает в ViveControllerMesh значение ConstructorStatics.ViveControllerMesh.Object
46   Записывает в STEMControllerMesh значение ConstructorStatics.STEMControllerMesh.Object
48   Если ((GenericHMD == nullptr) || (OculusControllerMesh == nullptr) || (ViveControllerMesh == nullptr) || (STEMControllerMesh == nullptr))
50     Вызывает UE_LOGF(LogXRVisual, Error, "XR Visualizations failed to load")
```

<a id="sym-795782"></a>

## UXRVisualizationLoadHelper::UXRVisualizationLoadHelper::FConstructorStatics::FConstructorStatics

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 33 · function

```
UXRVisualizationLoadHelper::UXRVisualizationLoadHelper::FConstructorStatics::FConstructorStatics()
```

AST · строки 33–39

```
34 Инициализирует — : GenericHMDMesh(TEXT("/Engine/VREditor/Devices/Generic/GenericHMD.GenericHMD")) , OculusControllerMesh(TEXT("/Engine/VREditor/Devices/Oculus/OculusControllerMesh.OculusControllerMesh")) , ViveControllerMesh(TEXT("/Engine/VREditor/Devices/Vive/ViveControllerMesh.ViveControllerMesh")) , STEMControllerMesh(TEXT("/Engine/VREditor/Devices/STEM/STEMControllerMesh.STEMControllerMesh"))
38 Пустое тело функции.
```

<a id="sym-795783"></a>

## UXRVisualizationFunctionLibrary::~UXRVisualizationFunctionLibrary

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 55 · function

```
UXRVisualizationFunctionLibrary::~UXRVisualizationFunctionLibrary()
```

AST · строки 55–62

```
57 Если (LoadHelper)
59   Вызывает LoadHelper->RemoveFromRoot()
60   Записывает в LoadHelper значение nullptr
```

<a id="sym-795784"></a>

## UXRVisualizationFunctionLibrary::RenderHMD

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 64 · function

```
void UXRVisualizationFunctionLibrary::RenderHMD(const FXRHMDData & XRHMDData)
```

AST · строки 64–82

```
66 Объявляет — UXRVisualizationFunctionLibrary* Instance = UXRVisualizationFunctionLibrary::StaticClass()->GetDefaultObject<UXRVisualizationFunctionLibrary>();
67 Вызывает check(Instance)
68 Вызывает Instance->VerifyInitMeshes()
69 Объявляет — UXRVisualizationLoadHelper* LocalLoadHelper = Instance->LoadHelper;
70 Вызывает check(LocalLoadHelper)
72 Объявляет — UStaticMesh* MeshToUse = LocalLoadHelper->GenericHMD;
73 Объявляет — FTransform WorldTransform(XRHMDData.Rotation, XRHMDData.Position);
75 Объявляет — FName ActorName(*FString::Printf(TEXT("XR_%s_%llx"), *XRHMDData.DeviceName.ToString(), (PTRINT)&XRHMDData));
78 Если (MeshToUse != nullptr)
80   Вызывает RenderGenericMesh(ActorName, MeshToUse, WorldTransform)
```

<a id="sym-795785"></a>

## UXRVisualizationFunctionLibrary::RenderMotionController2

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 84 · function

```
void UXRVisualizationFunctionLibrary::RenderMotionController2(const FXRMotionControllerState & XRControllerState)
```

AST · строки 84–122

```
86 Если (XRControllerState.bValid)
89   Объявляет — UXRVisualizationFunctionLibrary* Instance = UXRVisualizationFunctionLibrary::StaticClass()->GetDefaultObject<UXRVisualizationFunctionLibrary>();
90   Вызывает check(Instance)
91   Вызывает Instance->VerifyInitMeshes()
92   Объявляет — UXRVisualizationLoadHelper* LocalLoadHelper = Instance->LoadHelper;
93   Вызывает check(LocalLoadHelper)
95   Объявляет — const bool bRight = XRControllerState.Hand == EControllerHand::Right;
96   Объявляет — FTransform WorldTransform(XRControllerState.GripUnrealSpaceRotation, XRControllerState.GripUnrealSpaceLocation, bRight ? FVector(1.0f, -1.0f, 1.0f) : FVector(1.0f, 1.0f, 1.0f));
99   Объявляет — uint32 PtrInt = (((PTRINT)&XRControllerState) & 0xffffff);
100   Объявляет — int32 HandIndexInt = (int)XRControllerState.Hand;
101   Объявляет — FName ActorName(*FString::Printf(TEXT("XR_%s_%x_%d"), *XRControllerState.DeviceName.ToString(), PtrInt, HandIndexInt));
103   Объявляет — UStaticMesh* MeshToUse = nullptr;
104   Если (XRControllerState.DeviceName == TEXT("OculusHMD"))
106     Записывает в MeshToUse значение LocalLoadHelper->OculusControllerMesh
108   Иначе
108     Если (XRControllerState.DeviceName == TEXT("SteamVR"))
110       Записывает в MeshToUse значение LocalLoadHelper->ViveControllerMesh
112     Иначе
114       Записывает в MeshToUse значение LocalLoadHelper->STEMControllerMesh
117   Если (MeshToUse != nullptr)
119     Вызывает RenderGenericMesh(ActorName, MeshToUse, WorldTransform)
```

<a id="sym-795786"></a>

## UXRVisualizationFunctionLibrary::RenderHandTracking

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 124 · function

```
void UXRVisualizationFunctionLibrary::RenderHandTracking(const FXRHandTrackingState & XRHandTrackingState)
```

AST · строки 124–226

```
126 Объявляет — bool bLocalRender = false;
128 Если (XRHandTrackingState.ApplicationInstanceID == FApp::GetInstanceId())
130   Объявляет — TArray<IHandTracker*> HandTrackers = IModularFeatures::Get().GetModularFeatureImplementations<IHandTracker>(IHandTracker::GetModularFeatureName());
131   Объявляет — IHandTracker* HandTracker = nullptr;
132   Перебор — for (auto Itr : HandTrackers)
134     Если (Itr->IsHandTrackingStateValid() && Itr->HasHandMeshData())
136       Записывает в HandTracker значение Itr
137       Выходит из ближайшего цикла или switch — break;
141   Если (HandTracker != nullptr)
143     Объявляет — int32 HandIndex = (int)XRHandTrackingState.Hand;
144     Если ((HandIndex < 0) || (HandIndex >= 2))
146       Завершает вызов без значения
149     Объявляет — TArray<FVector> Vertices, Normals;
150     Объявляет — TArray<int32> Indices;
151     Объявляет — FTransform HandMeshTransform;
153     Если ((HandTracker->GetHandMeshData((EControllerHand)HandIndex, Vertices, Normals, Indices, HandMeshTransform)) && (Vertices.Num() > 0))
155       Записывает в bLocalRender значение true
157       Объявляет — FName ActorName(*FString::Printf(TEXT("XR_hand_mesh_%s_%llx_%d"), *XRHandTrackingState.DeviceName.ToString(), (PTRINT)&XRHandTrackingState, HandIndex));
158       Объявляет — ULevel* CurrentLevel = GWorld->GetCurrentLevel();
160       Объявляет — AActor* FoundActor = FindObjectFast<AActor>(CurrentLevel, ActorName, EFindObjectFlags::ExactClass);
161       Объявляет — UProceduralMeshComponent* ProceduralMeshComponent = nullptr;
162       Объявляет — TArray<FLinearColor> Colors(&FLinearColor::White, Vertices.Num());
164       Если (!IsValid(FoundActor))
167         Записывает в FoundActor значение NewObject<AActor>(CurrentLevel, ActorName)
169         Записывает в ProceduralMeshComponent значение NewObject<UProceduralMeshComponent>(FoundActor, UProceduralMeshComponent::StaticClass())
170         Вызывает ProceduralMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
171         Вызывает ProceduralMeshComponent->RegisterComponentWithWorld(GWorld)
173         Вызывает ProceduralMeshComponent->CreateMeshSection_LinearColor(0, Vertices, Indices, Normals, {}, Colors, {}, false)
176         Если (GConfig->DoesSectionExist(TEXT("/Script/EngineSettings.XRVisualizationSettings"), GGameIni))
178           Объявляет — FString MaterialAddress;
179           Вызывает GConfig->GetString(TEXT("/Script/EngineSettings.XRVisualizationSettings"), TEXT("HandMeshMaterial"), MaterialAddress, GGameIni)
182           Если (!MaterialAddress.IsEmpty())
184             Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(StaticFindFirstObject(UMaterialInterface::StaticClass(), *MaterialAddress));
185             Вызывает ProceduralMeshComponent->SetMaterial(0, MaterialInterface)
189       Иначе
192         Записывает в ProceduralMeshComponent значение Cast<UProceduralMeshComponent>(FoundActor->GetComponentByClass(UProceduralMeshComponent::StaticClass()))
194         Если (ProceduralMeshComponent)
196           Вызывает ProceduralMeshComponent->UpdateMeshSection_LinearColor(0, Vertices, Normals, {}, Colors, {})
200       Если (ProceduralMeshComponent)
203         Вызывает ProceduralMeshComponent->SetWorldTransform(HandMeshTransform)
205         Объявляет — FTimerManager& TimerManager = FoundActor->GetWorldTimerManager();
207         Вызывает TimerManager.ClearAllTimersForObject(FoundActor)
210         Объявляет — FTimerHandle TempHandle;
211         Вызывает TimerManager.SetTimer(TempHandle, FoundActor, &AActor::K2_DestroyActor, 2.0f, true)
218 Если (!bLocalRender)
220   Вызывает RenderFinger(XRHandTrackingState, (int32)EHandKeypoint::ThumbMetacarpal, (int32)EHandKeypoint::ThumbTip)
221   Вызывает RenderFinger(XRHandTrackingState, (int32)EHandKeypoint::IndexMetacarpal, (int32)EHandKeypoint::IndexTip)
222   Вызывает RenderFinger(XRHandTrackingState, (int32)EHandKeypoint::MiddleMetacarpal, (int32)EHandKeypoint::MiddleTip)
223   Вызывает RenderFinger(XRHandTrackingState, (int32)EHandKeypoint::RingMetacarpal, (int32)EHandKeypoint::RingTip)
224   Вызывает RenderFinger(XRHandTrackingState, (int32)EHandKeypoint::LittleMetacarpal, (int32)EHandKeypoint::LittleTip)
```

<a id="sym-795787"></a>

## UXRVisualizationFunctionLibrary::RenderFinger

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 228 · function

```
void UXRVisualizationFunctionLibrary::RenderFinger(const FXRHandTrackingState & XRHandTrackingState,int32 FingerStart,int32 FingerEnd)
```

AST · строки 228–255

```
230 Вызывает check((FingerStart > 0) && (FingerStart < EHandKeypointCount))
231 Вызывает check((FingerEnd > 0) && (FingerEnd < EHandKeypointCount))
232 Если ((EHandKeypointCount == XRHandTrackingState.HandKeyLocations.Num()) && (EHandKeypointCount == XRHandTrackingState.HandKeyRadii.Num()))
234   Объявляет — FColor Color = FColor::Magenta;
235   Объявляет — bool bPersistentLines = false;
236   Объявляет — float LifeTime = -1.0f;
237   Объявляет — uint8 DepthPriority = 0;
238   Объявляет — float Thickness = 0.05f;
241   Вызывает DrawDebugLine(GWorld, XRHandTrackingState.HandKeyLocations[0], XRHandTrackingState.HandKeyLocations[1], Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
244   Вызывает DrawDebugLine(GWorld, XRHandTrackingState.HandKeyLocations[1], XRHandTrackingState.HandKeyLocations[FingerStart], Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
247   Цикл — for (int DigitIndex = FingerStart; DigitIndex < FingerEnd; ++DigitIndex)
249     Вызывает DrawDebugLine(GWorld, XRHandTrackingState.HandKeyLocations[DigitIndex], XRHandTrackingState.HandKeyLocations[DigitIndex + 1], Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
252     Вызывает DrawDebugSphere(GWorld, XRHandTrackingState.HandKeyLocations[DigitIndex + 1], XRHandTrackingState.HandKeyRadii[DigitIndex + 1], 4, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-795788"></a>

## UXRVisualizationFunctionLibrary::VerifyInitMeshes

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 257 · function

```
void UXRVisualizationFunctionLibrary::VerifyInitMeshes()
```

AST · строки 257–264

```
259 Если (LoadHelper == nullptr)
261   Записывает в LoadHelper значение NewObject<UXRVisualizationLoadHelper>(GetTransientPackage(), UXRVisualizationLoadHelper::StaticClass())
262   Вызывает LoadHelper->AddToRoot()
```

<a id="sym-795789"></a>

## UXRVisualizationFunctionLibrary::RenderGenericMesh

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationFunctionLibrary.cpp, строка 266 · function

```
void UXRVisualizationFunctionLibrary::RenderGenericMesh(const FName & ActorName,UStaticMesh * Mesh,FTransform & WorldTransform)
```

AST · строки 266–302

```
268 Объявляет — ULevel* CurrentLevel = GWorld->GetCurrentLevel();
270 Объявляет — AActor* FoundActor = FindObjectFast<AActor>(CurrentLevel, ActorName, EFindObjectFlags::ExactClass);
271 Объявляет — UStaticMeshComponent* StaticMeshComponent = nullptr;
272 Если (!IsValid(FoundActor))
275   Записывает в FoundActor значение NewObject<AActor>(CurrentLevel, ActorName)
277   Записывает в StaticMeshComponent значение NewObject<UStaticMeshComponent>(FoundActor, UStaticMeshComponent::StaticClass())
278   Вызывает StaticMeshComponent->SetStaticMesh(Mesh)
279   Вызывает StaticMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
280   Вызывает StaticMeshComponent->RegisterComponentWithWorld(GWorld)
282 Иначе
285   Записывает в StaticMeshComponent значение Cast<UStaticMeshComponent>(FoundActor->GetComponentByClass(UStaticMeshComponent::StaticClass()))
288 Если (StaticMeshComponent)
291   Вызывает StaticMeshComponent->SetWorldTransform(WorldTransform)
293   Объявляет — FTimerManager& TimerManager = FoundActor->GetWorldTimerManager();
295   Вызывает TimerManager.ClearAllTimersForObject(FoundActor)
298   Объявляет — FTimerHandle TempHandle;
299   Вызывает TimerManager.SetTimer(TempHandle, FoundActor, &AActor::K2_DestroyActor, 2.0f, true)
```

<a id="sym-795790"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FXRVisualizationModule,XRVisualization)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-795791"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogXRVisual)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-795792"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Private/XRVisualizationModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogXRVisual,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-795793"></a>

## UXRVisualizationLoadHelper::UXRVisualizationLoadHelper

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 17 · prototype

```
UXRVisualizationLoadHelper::UXRVisualizationLoadHelper(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0796.md#sym-795781)

Комментарий исходника

```
UObject constructor that takes an optional ObjectInitializer
```

<a id="sym-795794"></a>

## UXRVisualizationFunctionLibrary::~UXRVisualizationFunctionLibrary

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 35 · prototype

```
UXRVisualizationFunctionLibrary::~UXRVisualizationFunctionLibrary()
```

[Разбор связанной реализации](symbols-0796.md#sym-795783)

<a id="sym-795795"></a>

## UXRVisualizationFunctionLibrary::RenderHMD

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 43 · prototype

```
void UXRVisualizationFunctionLibrary::RenderHMD(const FXRHMDData & XRHMDData)
```

[Разбор связанной реализации](symbols-0796.md#sym-795784)

Комментарий исходника

```
Renders HMD Visualization on a system that might not have that HMD as native
```

<a id="sym-795796"></a>

## UXRVisualizationFunctionLibrary::RenderMotionController2

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 49 · prototype

```
void UXRVisualizationFunctionLibrary::RenderMotionController2(const FXRMotionControllerState & XRControllerState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795785)

Комментарий исходника

```
Renders Motion Controller Visualization on a system that might not have that HMD as native
```

<a id="sym-795797"></a>

## UXRVisualizationFunctionLibrary::RenderHandTracking

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 54 · prototype

```
void UXRVisualizationFunctionLibrary::RenderHandTracking(const FXRHandTrackingState & XRHandTrackingState)
```

[Разбор связанной реализации](symbols-0796.md#sym-795786)

Комментарий исходника

```
Renders Motion Controller Visualization on a system that might not have that HMD as native
```

<a id="sym-795798"></a>

## UXRVisualizationFunctionLibrary::VerifyInitMeshes

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 57 · prototype

```
void UXRVisualizationFunctionLibrary::VerifyInitMeshes()
```

[Разбор связанной реализации](symbols-0796.md#sym-795788)

<a id="sym-795799"></a>

## UXRVisualizationFunctionLibrary::RenderGenericMesh

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 59 · prototype

```
void UXRVisualizationFunctionLibrary::RenderGenericMesh(const FName & ActorName,UStaticMesh * Mesh,FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-0796.md#sym-795789)

<a id="sym-795800"></a>

## UXRVisualizationFunctionLibrary::RenderFinger

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/Public/XRVisualizationFunctionLibrary.h, строка 61 · prototype

```
void UXRVisualizationFunctionLibrary::RenderFinger(const FXRHandTrackingState & XRHandTrackingState,int32 FingerStart,int32 FingerEnd)
```

[Разбор связанной реализации](symbols-0796.md#sym-795787)

<a id="sym-795801"></a>

## FDefaultSpectatorScreenController::FDefaultSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 20 · function

```
FDefaultSpectatorScreenController::FDefaultSpectatorScreenController(FHeadMountedDisplayBase * InHMDDevice)
```

AST · строки 20–24

```
21 Инициализирует — : FeatureLevel_RenderThread(GMaxRHIFeatureLevel) , ShaderPlatform_RenderThread(GMaxRHIShaderPlatform) , HMDDevice(InHMDDevice)
24 Пустое тело функции.
```

<a id="sym-795802"></a>

## FDefaultSpectatorScreenController::GetSpectatorScreenMode

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 26 · function

```
ESpectatorScreenMode FDefaultSpectatorScreenController::GetSpectatorScreenMode() const
```

AST · строки 26–31

```
28 Вызывает check(IsInGameThread())
30 Возвращает SpectatorScreenMode_GameThread
```

<a id="sym-795803"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenMode

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 33 · function

```
void FDefaultSpectatorScreenController::SetSpectatorScreenMode(ESpectatorScreenMode Mode)
```

AST · строки 33–46

```
35 Вызывает check(IsInGameThread())
37 Вызывает UE_LOGF(LogHMD, Log, "SetSpectatorScreenMode(%i).", static_cast<int32>(Mode))
39 Записывает в SpectatorScreenMode_GameThread значение Mode
41 Вызывает ENQUEUE_RENDER_COMMAND(SetSpectatorScreenMode)( [this, Mode](FRHICommandListImmediate&) { SpectatorScreenMode_RenderThread = Mode; })
```

<a id="sym-795804"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenMode::__anon715a460a0102

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 43 · function

```
FDefaultSpectatorScreenController::SetSpectatorScreenMode::__anon715a460a0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this, Mode]
44 Записывает в SpectatorScreenMode_RenderThread значение Mode
```

<a id="sym-795805"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenTexture

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 48 · function

```
void FDefaultSpectatorScreenController::SetSpectatorScreenTexture(UTexture * SrcTexture)
```

Выполняет присваивание SpectatorScreenTexture из SrcTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в SpectatorScreenTexture значение SrcTexture
```

<a id="sym-795806"></a>

## FDefaultSpectatorScreenController::GetSpectatorScreenTexture

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 53 · function

```
UTexture * FDefaultSpectatorScreenController::GetSpectatorScreenTexture() const
```

AST · строки 53–60

```
55 Если (SpectatorScreenTexture.IsValid())
57   Возвращает SpectatorScreenTexture.Get()
59 Возвращает nullptr
```

<a id="sym-795807"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 62 · function

```
void FDefaultSpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout(const FSpectatorScreenModeTexturePlusEyeLayout & Layout)
```

AST с фрагментами · строки 62–76

```
64 Если (Layout.IsValid())
66   Вызывает ENQUEUE_RENDER_COMMAND(SetSpectatorScreenModeTexturePlusEyeLayout)( [this, Layout](FRHICommandListImmediate&) { SpectatorScreenModeTexturePlusEyeLayout_RenderThread = Layout; })
72 Иначе
74   Вызывает UE_LOGF(LogHMD, Warning, "SetSpectatorScreenModeTexturePlusEyeLayout called with invalid Layout.  Ignoring it.  See warnings above.")
```

<a id="sym-795808"></a>

## FDefaultSpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout::__anon715a460a0202

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 68 · function

```
FDefaultSpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout::__anon715a460a0202(FRHICommandListImmediate&)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this, Layout]
69 Записывает в SpectatorScreenModeTexturePlusEyeLayout_RenderThread значение Layout
```

<a id="sym-795809"></a>

## FDefaultSpectatorScreenController::BeginRenderViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 78 · function

```
void FDefaultSpectatorScreenController::BeginRenderViewFamily(FSceneViewFamily & ViewFamily)
```

AST · строки 78–94

```
80 Вызывает check(IsInGameThread())
82 Объявляет — UTexture* Texture = SpectatorScreenTexture.Get();
83 Объявляет — FTextureResource* TextureResource = Texture ? Texture->GetResource() : nullptr;
84 Объявляет — ERHIFeatureLevel::Type FeatureLevel = ViewFamily.GetFeatureLevel();
85 Объявляет — EShaderPlatform ShaderPlatform = ViewFamily.GetShaderPlatform();
87 Вызывает ENQUEUE_RENDER_COMMAND(SetSpectatorScreenTexture)( [this, TextureResource, FeatureLevel, ShaderPlatform](FRHICommandListImmediate& RHICmdList) { FeatureLevel_RenderThread = FeatureLevel; ShaderPlatform_RenderThread = ShaderPlatform; SpectatorScreenTexture_RenderThread = TextureResource; })
```

<a id="sym-795810"></a>

## FDefaultSpectatorScreenController::BeginRenderViewFamily::__anon715a460a0302

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 89 · function

```
FDefaultSpectatorScreenController::BeginRenderViewFamily::__anon715a460a0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 89–93

```
88 Захват лямбды — [this, TextureResource, FeatureLevel, ShaderPlatform]
90 Записывает в FeatureLevel_RenderThread значение FeatureLevel
91 Записывает в ShaderPlatform_RenderThread значение ShaderPlatform
92 Записывает в SpectatorScreenTexture_RenderThread значение TextureResource
```

<a id="sym-795811"></a>

## FDefaultSpectatorScreenController::RenderSpectatorScreen_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 96 · function

```
void FDefaultSpectatorScreenController::RenderSpectatorScreen_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef BackBuffer,FRDGTextureRef SrcTexture,FRDGTextureRef LayersTexture,FVector2f WindowSize)
```

AST с фрагментами · строки 96–131

```
98 Вызывает SCOPED_NAMED_EVENT_TEXT("RenderSocialScreen_RenderThread()", FColor::Magenta)
100 Вызывает check(IsInRenderingThread())
102 Записывает в StereoLayersTextureRDG значение LayersTexture
103 Операция — ON_SCOPE_EXIT{ StereoLayersTextureRDG = nullptr; }
105 Объявляет — FRDGTextureRef OtherTexture = nullptr;
106 Если (SpectatorScreenTexture_RenderThread)
108   Записывает в OtherTexture значение RegisterExternalTexture(GraphBuilder, SpectatorScreenTexture_RenderThread->GetTextureRHI(), TEXT("DefaultSpectatorScreen_OtherTexture"))
110 Вызывает AddSpectatorModePass(SpectatorScreenMode_RenderThread, GraphBuilder, BackBuffer, SrcTexture, OtherTexture, WindowSize)
113 Объявляет — IStereoLayers* StereoLayers = HMDDevice->GetStereoLayers();
114 Если (StereoLayers && !LayersTexture)
116   Объявляет — const FIntRect DstRect(0, 0, BackBuffer->Desc.GetSize().X, BackBuffer->Desc.GetSize().Y);
118   Объявляет — FXRCopyTextureOptions Options(FeatureLevel_RenderThread, ShaderPlatform_RenderThread);
119   Записывает в Options.BlendMod значение EXRCopyTextureBlendModifier::PremultipliedAlphaBlend
120   Вызывает Options.SetDisplayMappingOptions(HMDDevice->GetRenderTargetManager())
121   Перебор — for (FTextureRHIRef LayerTexture : StereoLayers->GetDebugLayerTextures_RenderThread())
123     Объявляет — FTextureRHIRef LayerTexture2D = LayerTexture->GetTexture2D();
124     Вызывает check(LayerTexture2D.IsValid())
125     Объявляет — const FIntRect LayerRect(0, 0, LayerTexture2D->GetSizeX(), LayerTexture2D->GetSizeY());
126     Объявляет — const FIntRect DstRectLetterboxed = Helpers::GetLetterboxedDestRect(LayerRect, DstRect);
127     Объявляет — FRDGTextureRef RDGLayerTexture = RegisterExternalTexture(GraphBuilder, LayerTexture2D, TEXT("OpenXRSpectatorDebugLayerTexture"));
128     Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("DefaultSpectatorScreen_DebugLayers"), RDGLayerTexture, LayerRect, BackBuffer, DstRectLetterboxed, Options)
```

<a id="sym-795812"></a>

## FDefaultSpectatorScreenController::GetFullFlatEyeRect_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 133 · function

```
FIntRect FDefaultSpectatorScreenController::GetFullFlatEyeRect_RenderThread(const FRHITextureDesc & EyeTexture)
```

Возвращает результат HMDDevice->GetFullFlatEyeRect_RenderThread с аргументами EyeTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает HMDDevice->GetFullFlatEyeRect_RenderThread(EyeTexture)
```

<a id="sym-795813"></a>

## FDefaultSpectatorScreenController::CopyEmulatedLayers

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 138 · function

```
void FDefaultSpectatorScreenController::CopyEmulatedLayers(FRDGBuilder & GraphBuilder,FRDGTextureRef TargetTexture,const FIntRect SrcRect,const FIntRect DstRect)
```

AST · строки 138–149

```
140 Если (StereoLayersTextureRDG)
142   Объявляет — FXRCopyTextureOptions Options(FeatureLevel_RenderThread, ShaderPlatform_RenderThread);
143   Записывает в Options.bClearBlack значение false
144   Записывает в Options.BlendMod значение EXRCopyTextureBlendModifier::PremultipliedAlphaBlend
145   Вызывает Options.SetDisplayMappingOptions(HMDDevice->GetRenderTargetManager())
146   Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("DefaultSpectatorScreen_CopyEmulatedLayers"), StereoLayersTextureRDG, SrcRect, TargetTexture, DstRect, Options)
148 Записывает в StereoLayersTextureRDG значение nullptr
```

<a id="sym-795814"></a>

## FDefaultSpectatorScreenController::AddSpectatorModePassTexturePlusEye

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 151 · function

```
void FDefaultSpectatorScreenController::AddSpectatorModePassTexturePlusEye(FRDGBuilder & GraphBuilder,FRDGTextureRef TargetTexture,FRDGTextureRef EyeTexture,FRDGTextureRef OtherTexture)
```

AST · строки 151–183

```
154 Объявляет — FRDGTextureRef OtherTextureLocal = OtherTexture ? OtherTexture : GetFallbackRDGTexture(GraphBuilder);
156 Объявляет — const FIntRect EyeDstRect = SpectatorScreenModeTexturePlusEyeLayout_RenderThread.GetScaledEyeRect(TargetTexture->Desc.GetSize().X, TargetTexture->Desc.GetSize().Y);
157 Объявляет — const FIntRect EyeSrcRect = GetFullFlatEyeRect_RenderThread(EyeTexture->Desc);
158 Объявляет — const FIntRect CroppedEyeSrcRect = Helpers::GetEyeCroppedToFitRect(HMDDevice->GetEyeCenterPoint_RenderThread(EStereoscopicEye::eSSE_LEFT_EYE), EyeSrcRect, EyeDstRect);
160 Объявляет — const FIntRect OtherDstRect = SpectatorScreenModeTexturePlusEyeLayout_RenderThread.GetScaledTextureRect(TargetTexture->Desc.GetSize().X, TargetTexture->Desc.GetSize().Y);
161 Объявляет — const FIntRect OtherSrcRect(0, 0, OtherTextureLocal->Desc.GetSize().X, OtherTextureLocal->Desc.GetSize().Y);
163 Объявляет — FXRCopyTextureOptions Options(FeatureLevel_RenderThread, ShaderPlatform_RenderThread);
164 Записывает в Options.bClearBlack значение SpectatorScreenModeTexturePlusEyeLayout_RenderThread.bClearBlack
165 Вызывает Options.SetDisplayMappingOptions(HMDDevice->GetRenderTargetManager())
167 Если (SpectatorScreenModeTexturePlusEyeLayout_RenderThread.bDrawEyeFirst)
169   Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("DefaultSpectatorScreen_TexturePlusEye_EyeTexture1st"), EyeTexture, CroppedEyeSrcRect, TargetTexture, EyeDstRect, Options)
170   Вызывает CopyEmulatedLayers(GraphBuilder, TargetTexture, CroppedEyeSrcRect, EyeDstRect)
171   Записывает в Options.BlendMod значение SpectatorScreenModeTexturePlusEyeLayout_RenderThread.bUseAlpha ? EXRCopyTextureBlendModifier::PremultipliedAlphaBlend : EXRCopyTextureBlendModifier::Opaque
174   Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("DefaultSpectatorScreen_TexturePlusEye_OtherTexture2nd"), OtherTextureLocal, OtherSrcRect, TargetTexture, OtherDstRect, Options)
176 Иначе
178   Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("DefaultSpectatorScreen_TexturePlusEye_OtherTexture1st"), OtherTextureLocal, OtherSrcRect, TargetTexture, OtherDstRect, Options)
179   Записывает в Options.bClearBlack значение false
180   Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("DefaultSpectatorScreen_TexturePlusEye_EyeTexture2nd"), EyeTexture, CroppedEyeSrcRect, TargetTexture, EyeDstRect, Options)
181   Вызывает CopyEmulatedLayers(GraphBuilder, TargetTexture, CroppedEyeSrcRect, EyeDstRect)
```

<a id="sym-795815"></a>

## FDefaultSpectatorScreenController::AddSpectatorModePass

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 185 · function

```
void FDefaultSpectatorScreenController::AddSpectatorModePass(ESpectatorScreenMode SpectatorMode,FRDGBuilder & GraphBuilder,FRDGTextureRef TargetTexture,FRDGTextureRef EyeTexture,FRDGTextureRef OtherTexture,FVector2f WindowSize)
```

AST · строки 185–247

```
188 Если (SpectatorMode == ESpectatorScreenMode::Disabled)
190   Завершает вызов без значения
193 Если (SpectatorMode == ESpectatorScreenMode::TexturePlusEye)
195   Вызывает AddSpectatorModePassTexturePlusEye(GraphBuilder, TargetTexture, EyeTexture, OtherTexture)
196   Завершает вызов без значения
200 Объявляет — FIntRect SrcRect;
201 Объявляет — FRDGTextureRef SrcTexture = EyeTexture;
202 Объявляет — FIntRect DstRect = FIntRect(0, 0, TargetTexture->Desc.GetSize().X, TargetTexture->Desc.GetSize().Y);
203 Объявляет — FXRCopyTextureOptions Options(FeatureLevel_RenderThread, ShaderPlatform_RenderThread);
204 Записывает в Options.bClearBlack значение false
205 Вызывает Options.SetDisplayMappingOptions(HMDDevice->GetRenderTargetManager())
206 Объявляет — bool bCopyEmulatedLayers = true;
208 Выбор ветви — switch (SpectatorMode)
210   Ветка ESpectatorScreenMode::SingleEyeLetterboxed
211     Записывает в SrcRect значение GetFullFlatEyeRect_RenderThread(EyeTexture->Desc)
212     Записывает в DstRect значение Helpers::GetLetterboxedDestRect(SrcRect, DstRect)
213     Записывает в Options.bClearBlack значение true
214     Выходит из ближайшего цикла или switch — break;
215   Ветка ESpectatorScreenMode::Undistorted
216     Записывает в SrcRect значение FIntRect(0, 0, EyeTexture->Desc.GetSize().X, EyeTexture->Desc.GetSize().Y)
217     Выходит из ближайшего цикла или switch — break;
218   Ветка ESpectatorScreenMode::SingleEye
219     Записывает в SrcRect значение FIntRect(0, 0, EyeTexture->Desc.GetSize().X / 2, EyeTexture->Desc.GetSize().Y)
220     Выходит из ближайшего цикла или switch — break;
221   Ветка ESpectatorScreenMode::Texture
222     Записывает в SrcTexture значение OtherTexture ? OtherTexture : GetFallbackRDGTexture(GraphBuilder)
223     Записывает в SrcRect значение FIntRect(0, 0, SrcTexture->Desc.GetSize().X, SrcTexture->Desc.GetSize().Y)
224     Записывает в bCopyEmulatedLayers значение false
225     Выходит из ближайшего цикла или switch — break;
226   Ветка default
229     Если (GEngine)
231       Вызывает GEngine->AddOnScreenDebugMessage((uint64) this, 2.0, FColor::Red, FString::Printf(TEXT("ESpectatorScreenMode %d is not available in the default spectator controller."), (int)SpectatorMode))
235   Ветка ESpectatorScreenMode::SingleEyeCroppedToFill
236     Записывает в SrcRect значение Helpers::GetEyeCroppedToFitRect(HMDDevice->GetEyeCenterPoint_RenderThread(EStereoscopicEye::eSSE_LEFT_EYE), GetFullFlatEyeRect_RenderThread(EyeTexture->Desc), FIntRect(0, 0, static_cast<int32>(WindowSize.X), static_cast<int32>(WindowSize.Y)))
239     Выходит из ближайшего цикла или switch — break;
242 Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("DefaultSpectatorScreen_CopyTexture"), SrcTexture, SrcRect, TargetTexture, DstRect, Options)
243 Если (bCopyEmulatedLayers)
245   Вызывает CopyEmulatedLayers(GraphBuilder, TargetTexture, SrcRect, DstRect)
```

<a id="sym-795816"></a>

## FDefaultSpectatorScreenController::GetFallbackRDGTexture

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 249 · function

```
FRDGTextureRef FDefaultSpectatorScreenController::GetFallbackRDGTexture(FRDGBuilder & GraphBuilder) const
```

AST · строки 249–253

```
251 Объявляет — FRHITexture* FallbackTexture = GBlackTexture->TextureRHI->GetTexture2D();
252 Возвращает RegisterExternalTexture(GraphBuilder, FallbackTexture, TEXT("DefaultSpectatorScreen_Fallback"))
```

<a id="sym-795817"></a>

## FDefaultSpectatorScreenController::Helpers::GetEyeCroppedToFitRect

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 255 · function

```
FIntRect FDefaultSpectatorScreenController::Helpers::GetEyeCroppedToFitRect(FVector2D EyeCenterPoint,const FIntRect & SrcRect,const FIntRect & TargetRect)
```

Границы Ctags · строки 255–307

```
270 Объявляет — FIntRect OutRect = SrcRect;
273 Вызывает check(SrcRect.Area() != 0)
274 Вызывает check(TargetRect.Area() != 0)
276 Объявляет — const float SrcRectAspect = (float)SrcRect.Width() / (float)SrcRect.Height();
277 Объявляет — const float TargetRectAspect = (float)TargetRect.Width() / (float)TargetRect.Height();
279 Если (SrcRectAspect < TargetRectAspect)
283   Объявляет — const float DesiredSrcHeight = SrcRect.Height() * (SrcRectAspect / TargetRectAspect);
284   Объявляет — const int32 HalfHeightDiff = FMath::TruncToInt(((float)SrcRect.Height() - DesiredSrcHeight) * 0.5f);
285   Обновляет OutRect.Min.Y операцией += с HalfHeightDiff
286   Обновляет OutRect.Max.Y операцией -= с HalfHeightDiff
287   Объявляет — const int32 DesiredCenterAdjustment = FMath::TruncToInt(((float)EyeCenterPoint.Y - 0.5f) * (float)SrcRect.Height());
288   Объявляет — const int32 ActualCenterAdjustment = FMath::Clamp(DesiredCenterAdjustment, -HalfHeightDiff, HalfHeightDiff);
289   Обновляет OutRect.Min.Y операцией += с ActualCenterAdjustment
290   Обновляет OutRect.Max.Y операцией += с ActualCenterAdjustment
292 Иначе
296   Объявляет — const float DesiredSrcWidth = SrcRect.Width() * (TargetRectAspect / SrcRectAspect);
297   Объявляет — const int32 HalfWidthDiff = FMath::TruncToInt(((float)SrcRect.Width() - DesiredSrcWidth) * 0.5f);
298   Обновляет OutRect.Min.X операцией += с HalfWidthDiff
299   Обновляет OutRect.Max.X операцией -= с HalfWidthDiff
300   Объявляет — const int32 DesiredCenterAdjustment = FMath::TruncToInt(((float)EyeCenterPoint.X - 0.5f) * (float)SrcRect.Width());
301   Объявляет — const int32 ActualCenterAdjustment = FMath::Clamp(DesiredCenterAdjustment, -HalfWidthDiff, HalfWidthDiff);
302   Обновляет OutRect.Min.X операцией += с ActualCenterAdjustment
303   Обновляет OutRect.Max.X операцией += с ActualCenterAdjustment
306 Возвращает OutRect
```

<a id="sym-795818"></a>

## FDefaultSpectatorScreenController::Helpers::GetLetterboxedDestRect

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultSpectatorScreenController.cpp, строка 309 · function

```
FIntRect FDefaultSpectatorScreenController::Helpers::GetLetterboxedDestRect(const FIntRect & SrcRect,const FIntRect & TargetRect)
```

Границы Ctags · строки 309–340

```
311 Объявляет — FIntRect OutRect = TargetRect;
314 Вызывает check(SrcRect.Area() != 0)
315 Вызывает check(TargetRect.Area() != 0)
317 Объявляет — const float SrcRectAspect = (float)SrcRect.Width() / (float)SrcRect.Height();
318 Объявляет — const float TargetRectAspect = (float)TargetRect.Width() / (float)TargetRect.Height();
320 Если (SrcRectAspect < TargetRectAspect)
324   Объявляет — const float DesiredTgtWidth = TargetRect.Width() * (SrcRectAspect / TargetRectAspect);
325   Объявляет — const int32 HalfWidthDiff = FMath::TruncToInt(((float)TargetRect.Width() - DesiredTgtWidth) * 0.5f);
326   Обновляет OutRect.Min.X операцией += с HalfWidthDiff
327   Обновляет OutRect.Max.X операцией -= с HalfWidthDiff
329 Иначе
333   Объявляет — const float DesiredTgtHeight = TargetRect.Height() * (TargetRectAspect / SrcRectAspect);
334   Объявляет — const int32 HalfHeightDiff = FMath::TruncToInt(((float)TargetRect.Height() - DesiredTgtHeight) * 0.5f);
335   Обновляет OutRect.Min.Y операцией += с HalfHeightDiff
336   Обновляет OutRect.Max.Y операцией -= с HalfHeightDiff
339 Возвращает OutRect
```

<a id="sym-795819"></a>

## __anon019dcc130111::ConvertTransform

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 26 · function

```
FMatrix __anon019dcc130111::ConvertTransform(const FTransform & In)
```

AST · строки 26–42

```
28 Объявляет — const FQuat InQuat = In.GetRotation();
29 Объявляет — FQuat OutQuat(-InQuat.Y, -InQuat.Z, -InQuat.X, -InQuat.W);
31 Объявляет — const FVector InPos = In.GetTranslation();
32 Объявляет — FVector OutPos(InPos.Y, InPos.Z, InPos.X);
34 Объявляет — const FVector InScale = In.GetScale3D();
35 Объявляет — FVector OutScale(InScale.Y, InScale.Z, InScale.X);
37 Возвращает FTransform(OutQuat, OutPos, OutScale).ToMatrixWithScale() * FMatrix( FPlane(0, 1, 0, 0), FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 0, 0, 1))
```

<a id="sym-795820"></a>

## FDefaultStereoLayers::FDefaultStereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 46 · function

```
FDefaultStereoLayers::FDefaultStereoLayers(const FAutoRegister & AutoRegister,FHeadMountedDisplayBase * InHMDDevice)
```

AST · строки 46–49

```
47 Инициализирует — : FHMDSceneViewExtension(AutoRegister) , HMDDevice(InHMDDevice)
49 Пустое тело функции.
```

<a id="sym-795821"></a>

## FDefaultStereoLayers::StereoLayerRender

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 54 · function

```
void FDefaultStereoLayers::StereoLayerRender(FRHICommandListImmediate & RHICmdList,TArrayView<const FStereoLayerToRender> LayersToRender,const FDefaultStereoLayers_LayerRenderParams & RenderParams)
```

AST · строки 54–187

```
59 Вызывает check(IsInRenderingThread())
61 Если (!LayersToRender.Num())
63   Завершает вызов без значения
66 Объявляет — IRendererModule& RendererModule = GetRendererModule();
67 Операция — using TOpaqueBlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>;
68 Операция — using TAlphaBlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>;
71 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
72 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
74 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None, ERasterizerDepthClipMode::DepthClip, false>::GetRHI()
75 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
77 Вызывает RHICmdList.SetViewport( (float)RenderParams.Viewport.Min.X, (float)RenderParams.Viewport.Min.Y, 0.f, (float)RenderParams.Viewport.Max.X, (float)RenderParams.Viewport.Max.Y, 1.0f)
85 Вызывает RHICmdList.SetScissorRect(false, 0,0,0,0)
88 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
89 Объявляет — TShaderMapRef<FStereoLayerVS> VertexShader(ShaderMap);
90 Объявляет — TShaderMapRef<FStereoLayerPS> PixelShader(ShaderMap);
91 Объявляет — TShaderMapRef<FStereoLayerPS_External> PixelShader_External(ShaderMap);
93 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
94 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
96 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
99 Объявляет — bool bLastWasOpaque = (LayersToRender[0].Flags & LAYER_FLAG_TEX_NO_ALPHA_CHANNEL) == 0;
100 Объявляет — bool bLastWasExternal = (LayersToRender[0].Flags & LAYER_FLAG_TEX_EXTERNAL) == 0;
103 Перебор — for (const FStereoLayerToRender& Layer : LayersToRender)
106   Если (Layer.Texture == nullptr || (Layer.Flags & LAYER_FLAG_HIDDEN))
108     Переходит к следующей итерации — continue;
111   Объявляет — const bool bIsOpaque = (Layer.Flags & LAYER_FLAG_TEX_NO_ALPHA_CHANNEL) != 0;
112   Объявляет — const bool bIsExternal = (Layer.Flags & LAYER_FLAG_TEX_EXTERNAL) != 0;
113   Объявляет — bool bPipelineStateNeedsUpdate = false;
115   Если (bIsOpaque != bLastWasOpaque)
117     Записывает в bLastWasOpaque значение bIsOpaque
118     Записывает в GraphicsPSOInit.BlendState значение bIsOpaque ? TOpaqueBlendState::GetRHI() : TAlphaBlendState::GetRHI()
119     Записывает в bPipelineStateNeedsUpdate значение true
122   Если (bIsExternal != bLastWasExternal)
124     Записывает в bLastWasExternal значение bIsExternal
125     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение bIsExternal ? PixelShader_External.GetPixelShader() : PixelShader.GetPixelShader()
126     Записывает в bPipelineStateNeedsUpdate значение true
129   Если (bPipelineStateNeedsUpdate)
132     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
135   Объявляет — FMatrix LayerMatrix = ConvertTransform(Layer.Transform);
137   Объявляет — const FTextureRHIRef Tex = Layer.Texture;
138   Объявляет — FVector2D QuadSize = Layer.QuadSize * 0.5f;
139   Если (Layer.Flags & LAYER_FLAG_QUAD_PRESERVE_TEX_RATIO)
141     Если (Tex && Tex->GetDesc().Dimension == ETextureDimension::Texture2D)
143       Объявляет — const float SizeX = (float)Tex->GetSizeX();
144       Объявляет — const float SizeY = (float)Tex->GetSizeY();
145       Если (SizeX != 0)
147         Объявляет — const float AspectRatio = SizeY / SizeX;
148         Записывает в QuadSize.Y значение QuadSize.X * AspectRatio
154   Вызывает SetShaderParametersLegacyVS( RHICmdList, VertexShader, QuadSize, Layer.UVRect, RenderParams.RenderMatrices[static_cast<int>(Layer.PositionType)], LayerMatrix)
162   Вызывает SetShaderParametersLegacyPS( RHICmdList, PixelShader, TStaticSamplerState<SF_Trilinear>::GetRHI(), Tex, bIsOpaque)
169   Объявляет — const FIntPoint TargetSize = RenderParams.Viewport.Size();
172   Вызывает RendererModule.DrawRectangle( RHICmdList, 0.0f, 0.0f, (float)TargetSize.X, (float)TargetSize.Y, 0.0f, 0.0f, 1.0f, 1.0f, TargetSize, FIntPoint(1, 1), VertexShader )
```

<a id="sym-795822"></a>

## FDefaultStereoLayers::StereoLayerRender

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 189 · function

```
void FDefaultStereoLayers::StereoLayerRender(FRHICommandListImmediate & RHICmdList,const FStereoLayerToRender & Layer,const FDefaultStereoLayers_LayerRenderParams & RenderParams)
```

AST · строки 189–291

```
194 Вызывает check(IsInRenderingThread())
196 Если (Layer.Texture == nullptr || (Layer.Flags & LAYER_FLAG_HIDDEN))
198   Завершает вызов без значения
201 Вызывает RHICmdList.SetViewport( (float)RenderParams.Viewport.Min.X, (float)RenderParams.Viewport.Min.Y, 0.f, (float)RenderParams.Viewport.Max.X, (float)RenderParams.Viewport.Max.Y, 1.0f)
209 Вызывает RHICmdList.SetScissorRect(false, 0,0,0,0)
211 Объявляет — IRendererModule& RendererModule = GetRendererModule();
212 Операция — using TOpaqueBlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>;
213 Операция — using TAlphaBlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>;
216 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
217 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
219 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None, ERasterizerDepthClipMode::DepthClip, false>::GetRHI()
220 Записывает в GraphicsPSOInit.DepthStencilState значение Layer.Flags & LAYER_FLAG_SUPPORT_DEPTH ? TStaticDepthStencilState<true, CF_DepthNear>::GetRHI() : TStaticDepthStencilState<true, CF_Always>::GetRHI()
223 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
224 Объявляет — TShaderMapRef<FStereoLayerVS> VertexShader(ShaderMap);
225 Объявляет — TShaderMapRef<FStereoLayerPS> PixelShader(ShaderMap);
226 Объявляет — TShaderMapRef<FStereoLayerPS_External> PixelShader_External(ShaderMap);
228 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
229 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
231 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
233 Вызывает check(Layer.Texture != nullptr && !(Layer.Flags & LAYER_FLAG_HIDDEN))
234 Объявляет — const bool bIsOpaque = Layer.Flags & LAYER_FLAG_TEX_NO_ALPHA_CHANNEL;
235 Объявляет — const bool bIsExternal = Layer.Flags & LAYER_FLAG_TEX_EXTERNAL;
237 Записывает в GraphicsPSOInit.BlendState значение bIsOpaque ? TOpaqueBlendState::GetRHI() : TAlphaBlendState::GetRHI()
238 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение bIsExternal ? PixelShader_External.GetPixelShader() : PixelShader.GetPixelShader()
240 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
242 Объявляет — FMatrix LayerMatrix = ConvertTransform(Layer.Transform);
244 Объявляет — const FTextureRHIRef Tex = Layer.Texture;
245 Объявляет — FVector2D QuadSize = Layer.QuadSize * 0.5f;
246 Если (Layer.Flags & LAYER_FLAG_QUAD_PRESERVE_TEX_RATIO)
248   Если (Tex && Tex->GetDesc().Dimension == ETextureDimension::Texture2D)
250     Объявляет — const float SizeX = (float)Tex->GetSizeX();
251     Объявляет — const float SizeY = (float)Tex->GetSizeY();
252     Если (SizeX != 0)
254       Объявляет — const float AspectRatio = SizeY / SizeX;
255       Записывает в QuadSize.Y значение QuadSize.X * AspectRatio
261 Вызывает SetShaderParametersLegacyVS( RHICmdList, VertexShader, QuadSize, Layer.UVRect, RenderParams.RenderMatrices[static_cast<int>(Layer.PositionType)], LayerMatrix)
269 Вызывает SetShaderParametersLegacyPS( RHICmdList, PixelShader, TStaticSamplerState<SF_Trilinear>::GetRHI(), Tex, bIsOpaque)
276 Объявляет — const FIntPoint TargetSize = RenderParams.Viewport.Size();
278 Вызывает RendererModule.DrawRectangle( RHICmdList, 0.0f, 0.0f, (float)TargetSize.X, (float)TargetSize.Y, 0.0f, 0.0f, 1.0f, 1.0f, TargetSize, FIntPoint(1, 1), VertexShader)
```

<a id="sym-795823"></a>

## FDefaultStereoLayers::FStereoLayerToRender::operator <

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 293 · function

```
bool FDefaultStereoLayers::FStereoLayerToRender::operator <(const FDefaultStereoLayers::FStereoLayerToRender & Rhs)
```

Результат определяет оператор < для левого операнда this->Priority и правого операнда Rhs.Priority.

Границы Ctags · строки 293–296

```
295 Возвращает this->Priority < Rhs.Priority
```

<a id="sym-795824"></a>

## FDefaultStereoLayers::FStereoLayerToRender::operator >

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 298 · function

```
bool FDefaultStereoLayers::FStereoLayerToRender::operator >(const FDefaultStereoLayers::FStereoLayerToRender & Rhs)
```

Результат определяет оператор > для левого операнда this->Priority и правого операнда Rhs.Priority.

Границы Ctags · строки 298–301

```
300 Возвращает this->Priority > Rhs.Priority
```

<a id="sym-795825"></a>

## FDefaultStereoLayers::FStereoLayerToRenderTransfer::FStereoLayerToRenderTransfer

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 303 · function

```
FDefaultStereoLayers::FStereoLayerToRenderTransfer::FStereoLayerToRenderTransfer(const FLayerDesc & Desc)
```

Границы Ctags · строки 303–313

```
312 Пустое тело функции.
```

<a id="sym-795826"></a>

## FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 315 · function

```
FDefaultStereoLayers::FStereoLayerToRender::FStereoLayerToRender(const FStereoLayerToRenderTransfer & Transfer)
```

Границы Ctags · строки 315–328

```
327 Пустое тело функции.
```

<a id="sym-795827"></a>

## FDefaultStereoLayers::BeginRenderViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 330 · function

```
void FDefaultStereoLayers::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 330–375

```
332 Если (!GetStereoLayersDirty())
334   Завершает вызов без значения
338 Объявляет — TArray<FStereoLayerToRenderTransfer> SceneLayers;
339 Объявляет — TArray<FStereoLayerToRenderTransfer> OverlayLayers;
341 Вызывает ForEachLayer([&](uint32 /* unused */, const FLayerDesc& Layer) { if (!Layer.IsVisible()) { return; } if (Layer.PositionType == ELayerType::FaceLocked) { OverlayLayers.Add(Layer); } else { SceneLayers.Add(Layer); } })
357 Объявляет — auto SortLayersPredicate = [&](const FStereoLayerToRenderTransfer& A, const FStereoLayerToRenderTransfer& B) { return A.Priority < B.Priority; };
361 Вызывает SceneLayers.Sort(SortLayersPredicate)
362 Вызывает OverlayLayers.Sort(SortLayersPredicate)
364 Объявляет — bool bClearLayerBackgroundThisFrame = !IsBackgroundLayerVisible();
366 Вызывает ENQUEUE_RENDER_COMMAND(FDefaultStereoLayers_CommitLayersToRender)( [this, SceneLayers = MoveTemp(SceneLayers), OverlayLayers = MoveTemp(OverlayLayers), bClearLayerBackgroundThisFrame](FRHICommandListImmediate& RHICmdList) mutable { SortedSceneLayers.Reset(SceneLayers.Num()); SortedSceneLayers.Append(SceneLayers); SortedOverlayLayers.Reset(OverlayLayers.Num()); SortedOverlayLayers.Append(OverlayLayers); bClearLayerBackground = bClearLayerBackgroundThisFrame; })
```

<a id="sym-795828"></a>

## FDefaultStereoLayers::BeginRenderViewFamily::__anon019dcc130202

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 342 · function

```
FDefaultStereoLayers::BeginRenderViewFamily::__anon019dcc130202(uint32 , const FLayerDesc& Layer)
```

Лямбда AST · строки 342–355

```
341 Захват лямбды — [&]
343 Если (!Layer.IsVisible())
345   Завершает вызов без значения
347 Если (Layer.PositionType == ELayerType::FaceLocked)
349   Вызывает OverlayLayers.Add(Layer)
351 Иначе
353   Вызывает SceneLayers.Add(Layer)
```

<a id="sym-795829"></a>

## FDefaultStereoLayers::BeginRenderViewFamily::__anon019dcc130302

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 358 · function

```
FDefaultStereoLayers::BeginRenderViewFamily::__anon019dcc130302(const FStereoLayerToRenderTransfer& A, const FStereoLayerToRenderTransfer& B)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [&]
359 Возвращает A.Priority < B.Priority
```

<a id="sym-795830"></a>

## FDefaultStereoLayers::BeginRenderViewFamily::__anon019dcc130402

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 368 · function

```
FDefaultStereoLayers::BeginRenderViewFamily::__anon019dcc130402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 368–374

```
367 Захват лямбды — [this, SceneLayers = MoveTemp(SceneLayers), OverlayLayers = MoveTemp(OverlayLayers), bClearLayerBackgroundThisFrame]
369 Вызывает SortedSceneLayers.Reset(SceneLayers.Num())
370 Вызывает SortedSceneLayers.Append(SceneLayers)
371 Вызывает SortedOverlayLayers.Reset(OverlayLayers.Num())
372 Вызывает SortedOverlayLayers.Append(OverlayLayers)
373 Записывает в bClearLayerBackground значение bClearLayerBackgroundThisFrame
```

<a id="sym-795831"></a>

## RDG_TEXTURE_ACCESS_ARRAY

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 379 · function

```
FRenderLayersPass, RDG_TEXTURE_ACCESS_ARRAY(LayerTextures)
```

Границы Ctags · строки 379–483

```
385 Если (!IStereoRendering::IsStereoEyeView(InView))
387   Завершает вызов без значения
390 Объявляет — FIntRect RenderRect = InView.UnscaledViewRect;
391 Объявляет — FTextureRHIRef RenderTarget = HMDDevice->GetSceneLayerTarget_RenderThread(InView.StereoViewIndex, RenderRect);
392 Если (!RenderTarget.IsValid())
394   Записывает в RenderTarget значение InView.Family->RenderTarget->GetRenderTargetTexture()
397 Объявляет — FIntRect OverlayRenderRect = RenderRect;
398 Объявляет — FTextureRHIRef OverlayRenderTarget = HMDDevice->GetOverlayLayerTarget_RenderThread(InView.StereoViewIndex, OverlayRenderRect);
401 Объявляет — bool bSeparateOverlayPass = OverlayRenderTarget.IsValid();
403 Объявляет — FRenderLayersPass* MainPass = GraphBuilder.AllocParameters<FRenderLayersPass>();
404 Объявляет — FRenderLayersPass* OverlayPass = bSeparateOverlayPass ? GraphBuilder.AllocParameters<FRenderLayersPass>() : nullptr;
405 Перебор — for (const FStereoLayerToRender& SceneLayer : SortedSceneLayers)
407   Объявляет — FRDGTextureRef RDGTexture = RegisterExternalTexture(GraphBuilder, SceneLayer.Texture, TEXT("StereoLayerTexture"));
408   Вызывает MainPass->LayerTextures.Add(FRDGTextureAccess(RDGTexture, ERHIAccess::SRVGraphics))
410 Перебор — for (const FStereoLayerToRender& OverlayLayer : SortedOverlayLayers)
412   Объявляет — FRDGTextureRef RDGTexture = RegisterExternalTexture(GraphBuilder, OverlayLayer.Texture, TEXT("StereoLayerTexture"));
413   Вызывает (OverlayPass ? OverlayPass : MainPass) ->LayerTextures.Add(FRDGTextureAccess(RDGTexture, ERHIAccess::SRVGraphics))
417 Объявляет — FViewMatrices ModifiedViewMatrices = InView.ViewMatrices;
418 Вызывает ModifiedViewMatrices.HackRemoveTemporalAAProjectionJitter()
419 Объявляет — const FMatrix& ProjectionMatrix = ModifiedViewMatrices.GetViewToClip();
420 Объявляет — const FMatrix& ViewProjectionMatrix = ModifiedViewMatrices.GetWorldToClip();
423 Объявляет — FVector EyeShift;
424 Объявляет — FQuat EyeOrientation;
425 Вызывает HMDDevice->GetRelativeEyePose(IXRTrackingSystem::HMDDeviceId, InView.StereoViewIndex, EyeOrientation, EyeShift)
427 Объявляет — FMatrix EyeMatrix = FTranslationMatrix(-EyeShift) * FInverseRotationMatrix(EyeOrientation.Rotator()) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
433 Объявляет — FQuat HmdOrientation = HmdTransform.GetRotation();
434 Объявляет — FVector HmdLocation = HmdTransform.GetTranslation();
435 Объявляет — FMatrix TrackerMatrix = FTranslationMatrix(-HmdLocation) * FInverseRotationMatrix(HmdOrientation.Rotator()) * EyeMatrix;
437 Объявляет — FDefaultStereoLayers_LayerRenderParams* RenderParams = GraphBuilder.AllocObject<FDefaultStereoLayers_LayerRenderParams>();
438 Записывает в *RenderParams значение { RenderRect, // Viewport { ViewProjectionMatrix, // WorldLocked, TrackerMatrix * ProjectionMatrix, // TrackerLocked, EyeMatrix * ProjectionMatrix // FaceLocked } }
447 Объявляет — FRDGTextureRef MainTarget = RegisterExternalTexture(GraphBuilder, RenderTarget, TEXT("StereoLayerRenderTarget"));
448 Записывает в MainPass->RenderTargets[0] значение FRenderTargetBinding(MainTarget, ERenderTargetLoadAction::ELoad)
449 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("StereoLayerRender"), MainPass, ERDGPassFlags::Raster, [this, RenderParams, OverlayRenderRect, bSeparateOverlayPass](FRHICommandListImmediate& RHICmdList) { RHICmdList.SetViewport((float)RenderParams->Viewport.Min.X, (float)RenderParams->Viewport.Min.Y, 0.0f, (float)RenderParams->Viewport.Max.X, (float)RenderParams->Viewport.Max.Y, 1.0f); if (bClearLayerBackground) { DrawClearQuad(RHICmdList, FLinearColor::Black); } StereoLayerRender(RHICmdList, SortedSceneLayers, *RenderParams); if (!bSeparateOverlayPass) { RenderParams->Viewport = OverlayRenderRect; StereoLayerRender(RHICmdList, SortedOverlayLayers, *RenderParams); } })
468 Если (bSeparateOverlayPass && OverlayPass)
470   Объявляет — FRDGTextureRef OverlayTarget = RegisterExternalTexture(GraphBuilder, OverlayRenderTarget, TEXT("StereoLayerOverlayRenderTarget"));
471   Записывает в OverlayPass->RenderTargets[0] значение FRenderTargetBinding(OverlayTarget, ERenderTargetLoadAction::ELoad)
472   Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("StereoLayerRenderIntoOverlay"), OverlayPass, ERDGPassFlags::Raster, [this, RenderParams, OverlayRenderRect, bSeparateOverlayPass](FRHICommandListImmediate& RHICmdList) { RenderParams->Viewport = OverlayRenderRect; DrawClearQuad(RHICmdList, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)); RHICmdList.SetViewport((float)RenderParams->Viewport.Min.X, (float)RenderParams->Viewport.Min.Y, 0.0f, (float)RenderParams->Viewport.Max.X, (float)RenderParams->Viewport.Max.Y, 1.0f); StereoLayerRender(RHICmdList, SortedOverlayLayers, *RenderParams); })
```

<a id="sym-795832"></a>

## RDG_TEXTURE_ACCESS_ARRAY::__anon019dcc130502

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 450 · function

```
RDG_TEXTURE_ACCESS_ARRAY::__anon019dcc130502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 450–466

```
450 Захват лямбды — [this, RenderParams, OverlayRenderRect, bSeparateOverlayPass]
452 Вызывает RHICmdList.SetViewport((float)RenderParams->Viewport.Min.X, (float)RenderParams->Viewport.Min.Y, 0.0f, (float)RenderParams->Viewport.Max.X, (float)RenderParams->Viewport.Max.Y, 1.0f)
454 Если (bClearLayerBackground)
456   Вызывает DrawClearQuad(RHICmdList, FLinearColor::Black)
459 Вызывает StereoLayerRender(RHICmdList, SortedSceneLayers, *RenderParams)
461 Если (!bSeparateOverlayPass)
463   Записывает в RenderParams->Viewport значение OverlayRenderRect
464   Вызывает StereoLayerRender(RHICmdList, SortedOverlayLayers, *RenderParams)
```

<a id="sym-795833"></a>

## RDG_TEXTURE_ACCESS_ARRAY::__anon019dcc130602

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 473 · function

```
RDG_TEXTURE_ACCESS_ARRAY::__anon019dcc130602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 473–481

```
473 Захват лямбды — [this, RenderParams, OverlayRenderRect, bSeparateOverlayPass]
475 Записывает в RenderParams->Viewport значение OverlayRenderRect
477 Вызывает DrawClearQuad(RHICmdList, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
478 Вызывает RHICmdList.SetViewport((float)RenderParams->Viewport.Min.X, (float)RenderParams->Viewport.Min.Y, 0.0f, (float)RenderParams->Viewport.Max.X, (float)RenderParams->Viewport.Max.Y, 1.0f)
480 Вызывает StereoLayerRender(RHICmdList, SortedOverlayLayers, *RenderParams)
```

<a id="sym-795834"></a>

## FDefaultStereoLayers::GetDebugLayerTexturesImpl_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 485 · function

```
TArray<FTextureRHIRef,TInlineAllocator<2>> FDefaultStereoLayers::GetDebugLayerTexturesImpl_RenderThread()
```

AST · строки 485–508

```
487 Объявляет — TArray<FTextureRHIRef, TInlineAllocator<2>> DebugLayers;
488 Объявляет — auto CheckAddLayer = [&](const FStereoLayerToRender& Layer) { if (Layer.Flags & LAYER_FLAG_DEBUG && Layer.Texture.IsValid() && Layer.Texture->GetDesc().Dimension == ETextureDimension::Texture2D) { DebugLayers.Add(Layer.Texture); } };
498 Перебор — for (const FStereoLayerToRender& Layer : SortedSceneLayers)
500   Вызывает CheckAddLayer(Layer)
502 Перебор — for (const FStereoLayerToRender& Layer : SortedOverlayLayers)
504   Вызывает CheckAddLayer(Layer)
507 Возвращает DebugLayers
```

<a id="sym-795835"></a>

## FDefaultStereoLayers::GetDebugLayerTexturesImpl_RenderThread::__anon019dcc130702

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 489 · function

```
FDefaultStereoLayers::GetDebugLayerTexturesImpl_RenderThread::__anon019dcc130702(const FStereoLayerToRender& Layer)
```

Лямбда AST · строки 489–496

```
488 Захват лямбды — [&]
490 Если (Layer.Flags & LAYER_FLAG_DEBUG && Layer.Texture.IsValid() && Layer.Texture->GetDesc().Dimension == ETextureDimension::Texture2D)
494   Вызывает DebugLayers.Add(Layer.Texture)
```

<a id="sym-795836"></a>

## FDefaultStereoLayers::GetDebugLayerTextures_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 510 · function

```
TArray<FTextureRHIRef,TInlineAllocator<2>> FDefaultStereoLayers::GetDebugLayerTextures_RenderThread()
```

AST · строки 510–515

```
514 Возвращает {}
```

<a id="sym-795837"></a>

## FDefaultStereoLayers::SetupViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultStereoLayers.cpp, строка 518 · function

```
void FDefaultStereoLayers::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 518–525

```
521 Объявляет — FQuat HmdOrientation = FQuat::Identity;
522 Объявляет — FVector HmdPosition = FVector::ZeroVector;
523 Вызывает HMDDevice->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, HmdOrientation, HmdPosition)
524 Записывает в HmdTransform значение FTransform(HmdOrientation, HmdPosition)
```

<a id="sym-795838"></a>

## FDefaultXRCamera::FDefaultXRCamera

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 36 · function

```
FDefaultXRCamera::FDefaultXRCamera(const FAutoRegister & AutoRegister,IXRTrackingSystem * InTrackingSystem,int32 InDeviceId)
```

AST · строки 36–45

```
37 Инициализирует — : FHMDSceneViewExtension(AutoRegister) , TrackingSystem(InTrackingSystem) , DeviceId(InDeviceId) , DeltaControlRotation(0, 0, 0) , DeltaControlOrientation(FQuat::Identity) , SmoothedCameraRotation(0, 0, 0) , bUseImplicitHMDPosition(false)
44 Пустое тело функции.
```

<a id="sym-795839"></a>

## FDefaultXRCamera::ApplyHMDRotation

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 47 · function

```
void FDefaultXRCamera::ApplyHMDRotation(APlayerController * PC,FRotator & ViewRotation)
```

AST · строки 47–65

```
49 Вызывает ViewRotation.Normalize()
50 Объявляет — FQuat DeviceOrientation;
51 Объявляет — FVector DevicePosition;
52 Если ( TrackingSystem->GetCurrentPose(DeviceId, DeviceOrientation, DevicePosition) )
54   Объявляет — const FRotator DeltaRot = ViewRotation - PC->GetControlRotation();
55   Записывает в DeltaControlRotation значение (DeltaControlRotation + DeltaRot).GetNormalized()
59   Записывает в DeltaControlRotation.Pitch значение 0
60   Записывает в DeltaControlRotation.Roll значение 0
61   Записывает в DeltaControlOrientation значение DeltaControlRotation.Quaternion()
63   Записывает в ViewRotation значение FRotator(DeltaControlOrientation * DeviceOrientation)
```

<a id="sym-795840"></a>

## DecayRotatorTowardsTarget

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 67 · function

```
void DecayRotatorTowardsTarget(FRotator & Rotator,FRotator Target,float DeltaTime)
```

AST · строки 67–106

```
69 Объявляет — FRotator DeltaRotation = Target - Rotator;
72 Записывает в DeltaRotation значение DeltaRotation.GetNormalized()
76 Объявляет — const float RollDecay = CVarCameraSmoothingRollDecay.GetValueOnAnyThread();
77 Объявляет — const float PitchDecay = CVarCameraSmoothingPitchDecay.GetValueOnAnyThread();
78 Объявляет — const float YawDecay = CVarCameraSmoothingYawDecay.GetValueOnAnyThread();
80 Если (RollDecay > UE_KINDA_SMALL_NUMBER)
82   Обновляет Rotator.Roll операцией += с DeltaRotation.Roll * (DeltaTime / RollDecay)
84 Иначе
86   Записывает в Rotator.Roll значение Target.Roll
89 Если (PitchDecay > UE_KINDA_SMALL_NUMBER)
91   Обновляет Rotator.Pitch операцией += с DeltaRotation.Pitch * (DeltaTime / PitchDecay)
93 Иначе
95   Записывает в Rotator.Pitch значение Target.Pitch
98 Если (YawDecay > UE_KINDA_SMALL_NUMBER)
100   Обновляет Rotator.Yaw операцией += с DeltaRotation.Yaw * (DeltaTime / YawDecay)
102 Иначе
104   Записывает в Rotator.Yaw значение Target.Yaw
```

<a id="sym-795841"></a>

## FDefaultXRCamera::UpdatePlayerCamera

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 108 · function

```
bool FDefaultXRCamera::UpdatePlayerCamera(FQuat & CurrentOrientation,FVector & CurrentPosition,float DeltaTime)
```

AST · строки 108–140

```
110 Объявляет — FQuat DeviceOrientation;
111 Объявляет — FVector DevicePosition;
112 Если (!TrackingSystem->GetCurrentPose(DeviceId, DeviceOrientation, DevicePosition))
114   Возвращает false
117 Если (GEnableVREditorHacks && !bUseImplicitHMDPosition)
119   Записывает в DeltaControlOrientation значение CurrentOrientation
120   Записывает в DeltaControlRotation значение DeltaControlOrientation.Rotator()
123 Записывает в CurrentPosition значение DevicePosition
124 Записывает в CurrentOrientation значение DeviceOrientation
126 Объявляет — const FRotator CurrentRotation = CurrentOrientation.Rotator();
127 Если (CVarCameraSmoothing.GetValueOnAnyThread() == true)
129   Вызывает DecayRotatorTowardsTarget(SmoothedCameraRotation, CurrentRotation, DeltaTime)
132   Записывает в CurrentOrientation значение SmoothedCameraRotation.Quaternion()
134 Иначе
136   Записывает в SmoothedCameraRotation значение CurrentRotation
139 Возвращает true
```

<a id="sym-795842"></a>

## FDefaultXRCamera::OverrideFOV

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 142 · function

```
void FDefaultXRCamera::OverrideFOV(float & InOutFOV)
```

AST · строки 142–145

```
143 Пустое тело функции.
```

<a id="sym-795843"></a>

## FDefaultXRCamera::SetupLateUpdate

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 147 · function

```
void FDefaultXRCamera::SetupLateUpdate(const FTransform & ParentToWorld,USceneComponent * Component,bool bSkipLateUpdate)
```

Передаёт управление LateUpdate.Setup с аргументами ParentToWorld, Component, bSkipLateUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает LateUpdate.Setup(ParentToWorld, Component, bSkipLateUpdate)
```

<a id="sym-795844"></a>

## FDefaultXRCamera::CalculateStereoCameraOffset

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 152 · function

```
void FDefaultXRCamera::CalculateStereoCameraOffset(const int32 ViewIndex,FRotator & ViewRotation,FVector & ViewLocation)
```

AST · строки 152–183

```
154 Объявляет — FQuat EyeOrientation;
155 Объявляет — FVector EyeOffset;
156 Если (TrackingSystem->GetRelativeEyePose(DeviceId, ViewIndex, EyeOrientation, EyeOffset))
158   Обновляет ViewLocation операцией += с ViewRotation.Quaternion().RotateVector(EyeOffset)
159   Записывает в ViewRotation значение FRotator(ViewRotation.Quaternion() * EyeOrientation)
161 Иначе
161   Если (ViewIndex == EStereoscopicEye::eSSE_MONOSCOPIC && TrackingSystem->GetHMDDevice())
163     Объявляет — float HFov, VFov;
164     Вызывает TrackingSystem->GetHMDDevice()->GetFieldOfView(HFov, VFov)
165     Если (HFov > 0.0f)
167       Объявляет — const float CenterOffset = (TrackingSystem->GetHMDDevice()->GetInterpupillaryDistance() / 2.0f) * (1.0f / FMath::Tan(FMath::DegreesToRadians(HFov)));
168       Обновляет ViewLocation операцией += с ViewRotation.Quaternion().RotateVector(FVector(-CenterOffset, 0, 0))
171   Иначе
173     Завершает вызов без значения
176 Если (!bUseImplicitHMDPosition)
178   Объявляет — FQuat DeviceOrientation;
179   Объявляет — FVector DevicePosition;
180   Вызывает TrackingSystem->GetCurrentPose(DeviceId, DeviceOrientation, DevicePosition)
181   Обновляет ViewLocation операцией += с DeltaControlOrientation.RotateVector(DevicePosition)
```

<a id="sym-795845"></a>

## FDefaultXRCamera::PreRenderView_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 185 · function

```
void FDefaultXRCamera::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & View)
```

AST · строки 185–224

```
187 Вызывает check(IsInRenderingThread())
191 Объявляет — const bool bDoLateUpdate = !LateUpdate.GetSkipLateUpdate_RenderThread();
192 Если (bDoLateUpdate)
194   Объявляет — FQuat DeviceOrientation;
195   Объявляет — FVector DevicePosition;
198   Если (TrackingSystem->DoesSupportLateProjectionUpdate() && TrackingSystem->GetStereoRenderingDevice() && !View.bIsSceneCapture)
200     Вызывает View.UpdateProjectionMatrix(TrackingSystem->GetStereoRenderingDevice()->GetStereoProjectionMatrix(View.StereoViewIndex))
203   Если (TrackingSystem->GetCurrentPose(DeviceId, DeviceOrientation, DevicePosition))
205     Объявляет — const FQuat DeltaOrient = View.BaseHmdOrientation.Inverse() * DeviceOrientation;
206     Записывает в View.ViewRotation значение FRotator(View.ViewRotation.Quaternion() * DeltaOrient)
208     Если (bUseImplicitHMDPosition)
210       Объявляет — const FQuat LocalDeltaControlOrientation = View.ViewRotation.Quaternion() * DeviceOrientation.Inverse();
211       Объявляет — const FVector DeltaPosition = DevicePosition - View.BaseHmdLocation;
212       Обновляет View.ViewLocation операцией += с LocalDeltaControlOrientation.RotateVector(DeltaPosition)
215     Вызывает View.UpdateViewMatrix()
218     Если (View.bIsPlanarReflection)
220       Вызывает View.UpdatePlanarReflectionViewMatrix(View, FMirrorMatrix(View.GlobalClippingPlane))
```

<a id="sym-795846"></a>

## FDefaultXRCamera::BeginRenderViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 226 · function

```
void FDefaultXRCamera::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 226–230

```
228 Вызывает check(IsInGameThread())
229 Вызывает TrackingSystem->OnBeginRendering_GameThread(InViewFamily)
```

<a id="sym-795847"></a>

## FDefaultXRCamera::PreRenderViewFamily_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 232 · function

```
void FDefaultXRCamera::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & ViewFamily)
```

AST · строки 232–263

```
234 Вызывает check(IsInRenderingThread())
238 Если (ViewFamily.Views.Num() > 0 && ViewFamily.Views[0]->bIsSceneCapture)
240   Завершает вызов без значения
243 Вызывает TrackingSystem->OnBeginRendering_RenderThread(GraphBuilder, ViewFamily)
246 Объявляет — FQuat CurrentOrientation;
247 Объявляет — FVector CurrentPosition;
248 Если (TrackingSystem->DoesSupportLateUpdate() && TrackingSystem->GetCurrentPose(DeviceId, CurrentOrientation, CurrentPosition))
250   Объявляет — const FSceneView* MainView = ViewFamily.Views[0];
251   Вызывает check(MainView)
256   Объявляет — const FTransform OldRelativeTransform(MainView->BaseHmdOrientation, MainView->BaseHmdLocation);
257   Объявляет — const FTransform CurrentRelativeTransform(CurrentOrientation, CurrentPosition);
259   Вызывает LateUpdate.Apply_RenderThread(ViewFamily.Scene, OldRelativeTransform, CurrentRelativeTransform)
260   Вызывает TrackingSystem->OnLateUpdateApplied_RenderThread(GraphBuilder, CurrentRelativeTransform)
```

<a id="sym-795848"></a>

## FDefaultXRCamera::SetupViewFamily

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 265 · function

```
void FDefaultXRCamera::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 265–277

```
267 Объявляет — static const auto CVarAllowMotionBlurInVR = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("vr.AllowMotionBlurInVR"));
268 Объявляет — const bool AllowMotionBlur = (CVarAllowMotionBlurInVR && CVarAllowMotionBlurInVR->GetValueOnAnyThread() != 0);
269 Объявляет — const IHeadMountedDisplay* const HMD = TrackingSystem->GetHMDDevice();
270 Записывает в InViewFamily.EngineShowFlags.MotionBlur значение AllowMotionBlur
271 Если (InViewFamily.Views.Num() > 0 && !InViewFamily.Views[0]->bIsSceneCapture)
273   Записывает в InViewFamily.EngineShowFlags.HMDDistortion значение HMD != nullptr ? HMD->GetHMDDistortionEnabled(InViewFamily.Scene->GetShadingPath()) : false
275 Записывает в InViewFamily.EngineShowFlags.StereoRendering значение bCurrentFrameIsStereoRendering
276 Записывает в InViewFamily.EngineShowFlags.Rendering значение HMD != nullptr ? !HMD->IsRenderingPaused() : true
```

<a id="sym-795849"></a>

## FDefaultXRCamera::SetupView

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 279 · function

```
void FDefaultXRCamera::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 279–289

```
281 Объявляет — FQuat DeviceOrientation;
282 Объявляет — FVector DevicePosition;
284 Если ( TrackingSystem->GetCurrentPose(DeviceId, DeviceOrientation, DevicePosition) )
286   Записывает в InView.BaseHmdOrientation значение DeviceOrientation
287   Записывает в InView.BaseHmdLocation значение DevicePosition
```

<a id="sym-795850"></a>

## FDefaultXRCamera::IsActiveThisFrame_Internal

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRCamera.cpp, строка 291 · function

```
bool FDefaultXRCamera::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 291–295

```
293 Записывает в bCurrentFrameIsStereoRendering значение FHMDSceneViewExtension::IsActiveThisFrame_Internal(Context)
294 Возвращает bCurrentFrameIsStereoRendering && TrackingSystem->IsHeadTrackingAllowed()
```

<a id="sym-795851"></a>

## FDefaultXRLoadingScreen::FDefaultXRLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 11 · function

```
FDefaultXRLoadingScreen::FDefaultXRLoadingScreen(class IXRTrackingSystem * InTrackingSystem)
```

AST · строки 11–15

```
12 Инициализирует — : TXRLoadingScreenBase(InTrackingSystem)
14 Вызывает check(TrackingSystem->GetStereoRenderingDevice().IsValid())
```

<a id="sym-795852"></a>

## FDefaultXRLoadingScreen::GetStereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 17 · function

```
IStereoLayers * FDefaultXRLoadingScreen::GetStereoLayers() const
```

AST · строки 17–31

```
19 Объявляет — IStereoLayers* StereoLayers = nullptr;
20 Объявляет — auto StereoRendering = TrackingSystem->GetStereoRenderingDevice();
21 Если (StereoRendering.IsValid())
23   Записывает в StereoLayers значение StereoRendering->GetStereoLayers()
24   Если (!StereoLayers || !StereoLayers->SupportsLayerState())
26     Записывает в StereoLayers значение nullptr
27     Вызывает UE_LOGF(LogHMD, Warning, "FDefaultXRLoadingScreen requires a working IStereoLayers implementation supporting IStereoLayers::Push/PopLayerState.")
30 Возвращает StereoLayers
```

<a id="sym-795853"></a>

## FDefaultXRLoadingScreen::ShowLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 33 · function

```
void FDefaultXRLoadingScreen::ShowLoadingScreen()
```

AST · строки 33–47

```
35 Объявляет — auto StereoLayers = GetStereoLayers();
36 Если (!StereoLayers)
38   Завершает вызов без значения
41 Если (!bShowing)
43   Вызывает StereoLayers->PushLayerState()
44   Вызывает StereoLayers->HideBackgroundLayer()
46 Вызывает TXRLoadingScreenBase::ShowLoadingScreen()
```

<a id="sym-795854"></a>

## FDefaultXRLoadingScreen::HideLoadingScreen

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 49 · function

```
void FDefaultXRLoadingScreen::HideLoadingScreen()
```

AST · строки 49–62

```
51 Если (!bShowing)
53   Завершает вызов без значения
55 Вызывает TXRLoadingScreenBase::HideLoadingScreen()
57 Объявляет — auto StereoLayers = GetStereoLayers();
58 Если (StereoLayers)
60   Вызывает StereoLayers->PopLayerState()
```

<a id="sym-795855"></a>

## FDefaultXRLoadingScreen::IsPlayingLoadingMovie

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 64 · function

```
bool FDefaultXRLoadingScreen::IsPlayingLoadingMovie() const
```

AST · строки 64–80

```
66 Если (!bShowing)
68   Возвращает false
71 Перебор — for (FSplashData Splash : Splashes)
73   Если (Splash.Desc.bIsDynamic)
75     Возвращает true
79 Возвращает false
```

<a id="sym-795856"></a>

## FDefaultXRLoadingScreen::AddReferencedObjects

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 82 · function

```
void FDefaultXRLoadingScreen::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 82–89

```
84 Перебор — for (FSplashData& Data : Splashes)
86   Вызывает Collector.AddReferencedObject(Data.Desc.TextureObj)
87   Вызывает Collector.AddReferencedObject(Data.Desc.LeftTextureObj)
```

<a id="sym-795857"></a>

## FDefaultXRLoadingScreen::DoHideSplash

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 91 · function

```
void FDefaultXRLoadingScreen::DoHideSplash(FSplashData & Splash)
```

Выполняет присваивание Splash.LayerId из FLayerDesc::INVALID_LAYER_ID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–95

```
94 Записывает в Splash.LayerId значение FLayerDesc::INVALID_LAYER_ID
```

<a id="sym-795858"></a>

## FDefaultXRLoadingScreen::DoShowSplash

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 97 · function

```
void FDefaultXRLoadingScreen::DoShowSplash(FSplashData & Splash)
```

AST · строки 97–148

```
99 Объявляет — FLayerDesc LayerDesc;
100 Объявляет — bool bUpdate = (Splash.LayerId != FLayerDesc::INVALID_LAYER_ID);
101 Объявляет — auto StereoLayers = GetStereoLayers();
102 Объявляет — float WorldScale = TrackingSystem->GetWorldToMetersScale();
104 Если (bUpdate)
106   Вызывает StereoLayers->GetLayerDesc(Splash.LayerId, LayerDesc)
109 Записывает в LayerDesc.Transform значение Splash.Desc.Transform
110 Вызывает LayerDesc.Transform.ScaleTranslation(WorldScale)
111 Обновляет LayerDesc.Transform операцией *= с FTransform(HMDOrientation)
112 Записывает в LayerDesc.QuadSize значение Splash.Desc.QuadSize * WorldScale
113 Записывает в LayerDesc.UVRect значение Splash.Desc.UVRect
115 Записывает в LayerDesc.Priority значение INT32_MAX - static_cast<int32>(Splash.Desc.Transform.GetTranslation().X * 1000.f)
116 Записывает в LayerDesc.PositionType значение IStereoLayers::TrackerLocked
118 Если (Cast<UTextureCube>(Splash.Desc.TextureObj) != nullptr)
120   Если (!LayerDesc.HasShape<FCubemapLayer>())
122     Вызывает LayerDesc.SetShape<FCubemapLayer>()
125 Иначе
127   Если (!LayerDesc.HasShape<FQuadLayer>())
129     Вызывает LayerDesc.SetShape<FQuadLayer>()
133 Записывает в LayerDesc.TextureObj значение Splash.Desc.TextureObj
134 Записывает в LayerDesc.LeftTextureObj значение Splash.Desc.LeftTextureObj
135 Записывает в LayerDesc.Flags значение IStereoLayers::LAYER_FLAG_QUAD_PRESERVE_TEX_RATIO | (Splash.Desc.bIgnoreAlpha ? IStereoLayers::LAYER_FLAG_TEX_NO_ALPHA_CHANNEL : 0) | (Splash.Desc.bIsDynamic ? IStereoLayers::LAYER_FLAG_TEX_CONTINUOUS_UPDATE : 0) | (Splash.Desc.bIsExternal ? IStereoLayers::LAYER_FLAG_TEX_EXTERNAL : 0)
140 Если (bUpdate)
142   Вызывает StereoLayers->SetLayerDesc(Splash.LayerId, LayerDesc)
144 Иначе
146   Записывает в Splash.LayerId значение StereoLayers->CreateLayer(LayerDesc)
```

<a id="sym-795859"></a>

## FDefaultXRLoadingScreen::DoDeleteSplash

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 150 · function

```
void FDefaultXRLoadingScreen::DoDeleteSplash(FSplashData & Splash)
```

AST · строки 150–159

```
152 Объявляет — auto StereoLayers = GetStereoLayers();
153 Вызывает check(StereoLayers)
154 Если (Splash.LayerId != FLayerDesc::INVALID_LAYER_ID)
156   Вызывает StereoLayers->DestroyLayer(Splash.LayerId)
157   Записывает в Splash.LayerId значение FLayerDesc::INVALID_LAYER_ID
```

<a id="sym-795860"></a>

## FDefaultXRLoadingScreen::ApplyDeltaRotation

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 161 · function

```
void FDefaultXRLoadingScreen::ApplyDeltaRotation(const FSplashData & Splash)
```

AST · строки 161–174

```
163 Если (!bShowing || Splash.LayerId == FLayerDesc::INVALID_LAYER_ID || Splash.Desc.DeltaRotation == FQuat::Identity)
165   Завершает вызов без значения
167 Объявляет — auto StereoLayers = GetStereoLayers();
169 Объявляет — FLayerDesc LayerDesc;
170 Вызывает StereoLayers->GetLayerDesc(Splash.LayerId, LayerDesc)
171 Вызывает LayerDesc.Transform.SetRotation(LayerDesc.Transform.GetRotation() * Splash.Desc.DeltaRotation)
172 Вызывает LayerDesc.Transform.NormalizeRotation()
173 Вызывает StereoLayers->SetLayerDesc(Splash.LayerId, LayerDesc)
```

<a id="sym-795861"></a>

## FSplashData::FSplashData

Plugins/Runtime/XRBase/Source/XRBase/Private/DefaultXRLoadingScreen.cpp, строка 176 · function

```
FSplashData::FSplashData(const FSplashDesc & InDesc)
```

AST · строки 176–181

```
177 Инициализирует — : Desc(InDesc) , LayerId(FLayerDesc::INVALID_LAYER_ID)
179 Пустое тело функции.
```

<a id="sym-795862"></a>

## FHeadMountedDisplayBase::FHeadMountedDisplayBase

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 29 · function

```
FHeadMountedDisplayBase::FHeadMountedDisplayBase(IARSystemSupport * InARImplementation)
```

AST · строки 29–33

```
30 Инициализирует — : FXRTrackingSystemBase(InARImplementation) , bHeadTrackingEnforced(false)
32 Пустое тело функции.
```

<a id="sym-795863"></a>

## FHeadMountedDisplayBase::RecordAnalytics

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 36 · function

```
void FHeadMountedDisplayBase::RecordAnalytics()
```

AST · строки 36–45

```
38 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
39 Если (FEngineAnalytics::IsAvailable() && PopulateAnalyticsAttributes(EventAttributes))
42   Объявляет — FString OutStr(TEXT("Editor.VR.DeviceInitialised"));
43   Вызывает FEngineAnalytics::GetProvider().RecordEvent(OutStr, EventAttributes)
```

<a id="sym-795864"></a>

## FHeadMountedDisplayBase::PopulateAnalyticsAttributes

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 47 · function

```
bool FHeadMountedDisplayBase::PopulateAnalyticsAttributes(TArray<FAnalyticsEventAttribute> & EventAttributes)
```

AST · строки 47–77

```
49 Объявляет — IHeadMountedDisplay::MonitorInfo MonitorInfo;
50 Если (!GetHMDMonitorInfo(MonitorInfo))
53   Записывает в MonitorInfo значение IHeadMountedDisplay::MonitorInfo()
54   Записывает в MonitorInfo.MonitorId значение -1
55   Записывает в MonitorInfo.MonitorName значение TEXT("FailedToGetHMDMonitorInfo")
58 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DeviceName"), GetSystemName().ToString()))
59 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("VersionString"), UHeadMountedDisplayFunctionLibrary::GetVersionString()))
60 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DisplayDeviceName"), *MonitorInfo.MonitorName))
62 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HMDMonitorName"), *MonitorInfo.MonitorName))
63 Ветка препроцессора — #if PLATFORM_WINDOWS
64   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DisplayId"), MonitorInfo.MonitorId))
65   Ветка препроцессора — #else // Other platforms need some help in formatting size_t as text
66     Объявляет — FString DisplayId(FString::Printf(TEXT("%llu"), (uint64)MonitorInfo.MonitorId));
67     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DisplayId"), DisplayId))
69 Объявляет — FString MonResolution(FString::Printf(TEXT("(%d, %d)"), MonitorInfo.ResolutionX, MonitorInfo.ResolutionY));
70 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Resolution"), MonResolution))
71 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("InterpupillaryDistance"), GetInterpupillaryDistance()))
72 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ChromaAbCorrectionEnabled"), IsChromaAbCorrectionEnabled()))
73 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MirrorToWindow"), IsSpectatorScreenActive()))
74 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("XRSecondaryScreenPercentage"), UHeadMountedDisplayFunctionLibrary::GetXRSecondaryScreenPercentage()))
76 Возвращает true
```

<a id="sym-795865"></a>

## FHeadMountedDisplayBase::IsHeadTrackingEnforced

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 79 · function

```
bool FHeadMountedDisplayBase::IsHeadTrackingEnforced() const
```

AST · строки 79–82

```
81 Возвращает bHeadTrackingEnforced
```

<a id="sym-795866"></a>

## FHeadMountedDisplayBase::SetHeadTrackingEnforced

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 84 · function

```
void FHeadMountedDisplayBase::SetHeadTrackingEnforced(bool bEnabled)
```

Выполняет присваивание bHeadTrackingEnforced из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в bHeadTrackingEnforced значение bEnabled
```

<a id="sym-795867"></a>

## FHeadMountedDisplayBase::IsHeadTrackingAllowed

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 89 · function

```
bool FHeadMountedDisplayBase::IsHeadTrackingAllowed() const
```

AST · строки 89–101

```
91 Объявляет — const bool bTrackingEnabled = IsStereoEnabled() || IsHeadTrackingEnforced();
92 Ветка препроцессора — #if WITH_EDITOR
93   Если (GIsEditor)
96     Объявляет — UEditorEngine* EdEngine = Cast<UEditorEngine>(GEngine);
97     Возвращает (!EdEngine || EdEngine->IsHMDTrackingAllowed()) && bTrackingEnabled
100 Возвращает bTrackingEnabled
```

<a id="sym-795868"></a>

## FHeadMountedDisplayBase::GetStereoLayers

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 103 · function

```
IStereoLayers * FHeadMountedDisplayBase::GetStereoLayers()
```

AST · строки 103–110

```
105 Если (!DefaultStereoLayers.IsValid())
107   Записывает в DefaultStereoLayers значение FSceneViewExtensions::NewExtension<FDefaultStereoLayers>(this)
109 Возвращает DefaultStereoLayers.Get()
```

<a id="sym-795869"></a>

## FHeadMountedDisplayBase::GetHMDDistortionEnabled

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 112 · function

```
bool FHeadMountedDisplayBase::GetHMDDistortionEnabled(EShadingPath) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–115

```
114 Возвращает true
```

<a id="sym-795870"></a>

## FHeadMountedDisplayBase::GetEyeCenterPoint_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 117 · function

```
FVector2D FHeadMountedDisplayBase::GetEyeCenterPoint_RenderThread(const int32 ViewIndex) const
```

AST · строки 117–134

```
119 Вызывает check(IsInRenderingThread())
123 Если (!(IsStereoEnabled() || IsHeadTrackingEnforced()))
125   Возвращает FVector2D(0.5f, 0.5f)
128 Объявляет — const FMatrix StereoProjectionMatrix = GetStereoProjectionMatrix(ViewIndex);
130 Объявляет — const FVector4 ScreenCenter = StereoProjectionMatrix.TransformPosition(FVector(0.0f, 0.0f, 1.0f));
132 Объявляет — const FVector2D CenterPoint(0.5f + (ScreenCenter.X / 2.0f), 0.5f - (ScreenCenter.Y / 2.0f));
133 Возвращает CenterPoint
```

<a id="sym-795871"></a>

## FHeadMountedDisplayBase::OnLateUpdateApplied_RenderThread

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 136 · function

```
void FHeadMountedDisplayBase::OnLateUpdateApplied_RenderThread(FRDGBuilder & GraphBuilder,const FTransform & NewRelativeTransform)
```

AST · строки 136–142

```
138 Если (DefaultStereoLayers.IsValid())
140   Вызывает DefaultStereoLayers->UpdateHmdTransform(NewRelativeTransform)
```

<a id="sym-795872"></a>

## FHeadMountedDisplayBase::CalculateStereoViewOffset

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 144 · function

```
void FHeadMountedDisplayBase::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float WorldToMeters,FVector & ViewLocation)
```

AST · строки 144–151

```
146 Объявляет — TSharedPtr<class IXRCamera, ESPMode::ThreadSafe> HMDCamera = GetXRCamera();
147 Если (HMDCamera.IsValid())
149   Вызывает HMDCamera->CalculateStereoCameraOffset(ViewIndex, ViewRotation, ViewLocation)
```

<a id="sym-795873"></a>

## FHeadMountedDisplayBase::IsSpectatorScreenActive

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 153 · function

```
bool FHeadMountedDisplayBase::IsSpectatorScreenActive() const
```

AST · строки 153–157

```
155 Объявляет — ISpectatorScreenController const * Controller = GetSpectatorScreenController();
156 Возвращает (Controller && Controller->GetSpectatorScreenMode() != ESpectatorScreenMode::Disabled)
```

<a id="sym-795874"></a>

## FHeadMountedDisplayBase::GetSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 159 · function

```
ISpectatorScreenController * FHeadMountedDisplayBase::GetSpectatorScreenController()
```

Возвращает результат SpectatorScreenController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает SpectatorScreenController.Get()
```

<a id="sym-795875"></a>

## FHeadMountedDisplayBase::GetSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 164 · function

```
class:ISpectatorScreenController const * FHeadMountedDisplayBase::GetSpectatorScreenController() const
```

Возвращает результат SpectatorScreenController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает SpectatorScreenController.Get()
```

<a id="sym-795876"></a>

## FHeadMountedDisplayBase::CVarSinkHandler

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 169 · function

```
void FHeadMountedDisplayBase::CVarSinkHandler()
```

AST · строки 169–188

```
171 Вызывает check(IsInGameThread())
173 Если (GEngine && GEngine->XRSystem.IsValid())
175   Объявляет — static const auto SecondaryScreenPercentageHMDCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("xr.SecondaryScreenPercentage.HMDRenderTarget"));
176   Объявляет — IHeadMountedDisplay* const HMDDevice = GEngine->XRSystem->GetHMDDevice();
177   Если (HMDDevice && SecondaryScreenPercentageHMDCVar)
179     Объявляет — float NewPixelDensity = SecondaryScreenPercentageHMDCVar->GetFloat() / 100.0f;
180     Если (NewPixelDensity < PixelDensityMin || NewPixelDensity > PixelDensityMax)
182       Вызывает UE_LOGF(LogHMD, Warning, "Invalid secondary screen percentage. Valid values must be within the range: [%f, %f].", PixelDensityMin * 100, PixelDensityMax * 100)
183       Записывает в NewPixelDensity значение FMath::Clamp(NewPixelDensity, PixelDensityMin, PixelDensityMax)
185     Вызывает HMDDevice->SetPixelDensity(NewPixelDensity)
```

<a id="sym-795877"></a>

## FHeadMountedDisplayBase::CVarSink

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayBase.cpp, строка 190 · prototype

```
FAutoConsoleVariableSink FHeadMountedDisplayBase::CVarSink(FConsoleCommandDelegate::CreateStatic (& FHeadMountedDisplayBase::CVarSinkHandler))
```

Реализация для этой записи пока не установлена.

<a id="sym-795878"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHeadMountedDisplayCommand,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-795879"></a>

## DrawDebugTrackingSensorLocations

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 58 · function

```
void DrawDebugTrackingSensorLocations(UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 58–167

```
60 Если (!GEngine || !GEngine->XRSystem.IsValid())
62   Завершает вызов без значения
65 Объявляет — UWorld* World = (PlayerController ? PlayerController->GetWorld() : GWorld);
66 Если (!PlayerController)
68   Записывает в PlayerController значение World->GetFirstPlayerController()
69   Если (!PlayerController)
71     Завершает вызов без значения
75 Объявляет — TArray<int32> SensorDeviceIDs;
76 Вызывает GEngine->XRSystem->EnumerateTrackedDevices(SensorDeviceIDs, EXRTrackedDeviceType::TrackingReference)
77 Если (SensorDeviceIDs.Num() == 0)
79   Завершает вызов без значения
82 Объявляет — const FColor FrustrumColor = (GEngine->XRSystem->HasValidTrackingPosition() ? FColor::Green : FColor::Red);
83 Объявляет — const FColor CenterLineColor = FColor::Yellow;
85 Объявляет — APawn* Pawn = PlayerController->GetPawn();
86 Объявляет — AActor* ViewTarget = PlayerController->GetViewTarget();
87 Если (!Pawn || ! ViewTarget)
89   Завершает вызов без значения
91 Объявляет — FQuat DeltaControlOrientation = Pawn->GetViewRotation().Quaternion();
92 Объявляет — FVector LocationOffset = ViewTarget->GetTransform().GetLocation();
94 Если (!ViewTarget->HasActiveCameraComponent())
96   Объявляет — FVector HeadPosition;
97   Объявляет — FQuat HeadOrient;
98   Вызывает GEngine->XRSystem->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, HeadOrient, HeadPosition)
99   Записывает в DeltaControlOrientation значение DeltaControlOrientation * HeadOrient.Inverse()
102 Перебор — for (int32 SensorID : SensorDeviceIDs)
104   Объявляет — FVector SensorOrigin;
105   Объявляет — FQuat SensorOrient;
106   Объявляет — FXRSensorProperties SensorProperties;
107   Вызывает GEngine->XRSystem->GetTrackingSensorProperties(SensorID, SensorOrient, SensorOrigin, SensorProperties)
110   Записывает в SensorOrient значение DeltaControlOrientation * SensorOrient
111   Записывает в SensorOrigin значение DeltaControlOrientation.RotateVector(SensorOrigin)
114   Объявляет — const float LeftTan = -FMath::Tan(FMath::DegreesToRadians(SensorProperties.LeftFOV));
115   Объявляет — const float RightTan = FMath::Tan(FMath::DegreesToRadians(SensorProperties.RightFOV));
116   Объявляет — const float TopTan = FMath::Tan(FMath::DegreesToRadians(SensorProperties.TopFOV));
117   Объявляет — const float BottomTan = -FMath::Tan(FMath::DegreesToRadians(SensorProperties.BottomFOV));
118   Объявляет — FVector EdgeTR(1, RightTan, TopTan);
119   Объявляет — FVector EdgeTL(1, LeftTan, TopTan);
120   Объявляет — FVector EdgeBL(1, LeftTan, BottomTan);
121   Объявляет — FVector EdgeBR(1, RightTan, BottomTan);
124   Объявляет — FMatrix Matrix = SensorOrient * FMatrix::Identity;
125   Обновляет Matrix операцией *= с FTranslationMatrix(SensorOrigin)
126   Обновляет Matrix операцией *= с FTranslationMatrix(LocationOffset)
129   Объявляет — FVector Tip = Matrix.TransformPosition(FVector::ZeroVector);
130   Объявляет — FVector BaseTR = Matrix.TransformPosition(EdgeTR * SensorProperties.FarPlane);
131   Объявляет — FVector BaseTL = Matrix.TransformPosition(EdgeTL * SensorProperties.FarPlane);
132   Объявляет — FVector BaseBL = Matrix.TransformPosition(EdgeBL * SensorProperties.FarPlane);
133   Объявляет — FVector BaseBR = Matrix.TransformPosition(EdgeBR * SensorProperties.FarPlane);
136   Объявляет — FVector NearTR = Matrix.TransformPosition(EdgeTR * SensorProperties.NearPlane);
137   Объявляет — FVector NearTL = Matrix.TransformPosition(EdgeTL * SensorProperties.NearPlane);
138   Объявляет — FVector NearBL = Matrix.TransformPosition(EdgeBL * SensorProperties.NearPlane);
139   Объявляет — FVector NearBR = Matrix.TransformPosition(EdgeBR * SensorProperties.NearPlane);
142   Вызывает DrawDebugPoint(World, Tip, 5, FrustrumColor)
145   Вызывает DrawDebugLine(World, Tip, BaseTR, FrustrumColor)
146   Вызывает DrawDebugLine(World, Tip, BaseTL, FrustrumColor)
147   Вызывает DrawDebugLine(World, Tip, BaseBL, FrustrumColor)
148   Вызывает DrawDebugLine(World, Tip, BaseBR, FrustrumColor)
151   Вызывает DrawDebugLine(World, BaseTR, BaseTL, FrustrumColor)
152   Вызывает DrawDebugLine(World, BaseTL, BaseBL, FrustrumColor)
153   Вызывает DrawDebugLine(World, BaseBL, BaseBR, FrustrumColor)
154   Вызывает DrawDebugLine(World, BaseBR, BaseTR, FrustrumColor)
157   Вызывает DrawDebugLine(World, NearTR, NearTL, FrustrumColor)
158   Вызывает DrawDebugLine(World, NearTL, NearBL, FrustrumColor)
159   Вызывает DrawDebugLine(World, NearBL, NearBR, FrustrumColor)
160   Вызывает DrawDebugLine(World, NearBR, NearTR, FrustrumColor)
163   Объявляет — FVector CenterLine = Matrix.TransformPosition(FVector(SensorProperties.CameraDistance, 0, 0));
164   Вызывает DrawDebugLine(World, Tip, CenterLine, CenterLineColor)
165   Вызывает DrawDebugPoint(World, CenterLine, 5, CenterLineColor)
```

<a id="sym-795880"></a>

## ShowTrackingSensors

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 169 · function

```
void ShowTrackingSensors(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

AST · строки 169–189

```
171 Объявляет — static FDelegateHandle Handle;
172 Если (Args.Num())
174   Объявляет — bool bShouldEnable = FCString::ToBool(*Args[0]);
175   Если (Handle.IsValid() != bShouldEnable)
177     Если (bShouldEnable)
179       Записывает в Handle значение UDebugDrawService::Register(TEXT("Game"), FDebugDrawDelegate::CreateStatic(DrawDebugTrackingSensorLocations))
181     Иначе
183       Вызывает UDebugDrawService::Unregister(Handle)
184       Вызывает Handle.Reset()
188 Вызывает Ar.Logf(TEXT("Tracking sensor drawing is %s"), Handle.IsValid() ? TEXT("enabled") : TEXT("disabled"))
```

<a id="sym-795881"></a>

## TrackingOrigin

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 197 · function

```
void TrackingOrigin(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 197–229

```
199 Объявляет — const static UEnum* TrackingOriginEnum = StaticEnum<EHMDTrackingOrigin::Type>();
200 Объявляет — int Origin = INDEX_NONE;
201 Если (Args.Num())
203   Если (FCString::IsNumeric(*Args[0]))
205     Записывает в Origin значение FCString::Atoi(*Args[0])
207   Иначе
209     Записывает в Origin значение TrackingOriginEnum->GetIndexByName(*Args[0])
211   Если (Origin < 0 || Origin > 1)
213     Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Invalid tracking orgin, %s"), *Args[0])
216   Если (GEngine && GEngine->XRSystem.IsValid())
218     Вызывает GEngine->XRSystem->SetTrackingOrigin(EHMDTrackingOrigin::Type(Origin))
221 Иначе
223   Если (GEngine && GEngine->XRSystem.IsValid())
225     Записывает в Origin значение GEngine->XRSystem->GetTrackingOrigin()
227   Вызывает Ar.Logf(TEXT("Tracking orgin is set to %s"), *TrackingOriginEnum->GetNameStringByIndex(Origin))
```

<a id="sym-795882"></a>

## HMDConsoleCommandsHelpers::GetSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 238 · function

```
ISpectatorScreenController * HMDConsoleCommandsHelpers::GetSpectatorScreenController()
```

AST · строки 238–245

```
240 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
242   Возвращает GEngine->XRSystem->GetHMDDevice()->GetSpectatorScreenController()
244 Возвращает nullptr
```

<a id="sym-795883"></a>

## SpectatorScreenMode

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 248 · function

```
void SpectatorScreenMode(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 248–284

```
250 Объявляет — ISpectatorScreenController* const Controller = HMDConsoleCommandsHelpers::GetSpectatorScreenController();
251 Если (Controller == nullptr)
253   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("SpectatorScreenMode is not controllable now, cannot change or get mode."))
254   Завершает вызов без значения
257 Объявляет — const static UEnum* ScreenModeEnum = StaticEnum<ESpectatorScreenMode>();
258 Объявляет — int ModeVal = INDEX_NONE;
259 Если (Args.Num())
261   Если (FCString::IsNumeric(*Args[0]))
263     Записывает в ModeVal значение FCString::Atoi(*Args[0])
265   Иначе
267     Записывает в ModeVal значение ScreenModeEnum->GetIndexByName(*Args[0])
269   Если (ModeVal < ESpectatorScreenModeFirst || ModeVal > ESpectatorScreenModeLast)
271     Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Invalid spectator screen mode: %s"), *Args[0])
274   Вызывает Controller->SetSpectatorScreenMode(ESpectatorScreenMode(ModeVal))
276 Иначе
278   Если (GEngine && GEngine->XRSystem.IsValid())
280     Записывает в ModeVal значение (int)Controller->GetSpectatorScreenMode()
282   Вызывает Ar.Logf(TEXT("Spectator screen mode is set to: %s"), *ScreenModeEnum->GetNameStringByIndex(ModeVal))
```

<a id="sym-795884"></a>

## HMDResetPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 291 · function

```
void HMDResetPosition(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 291–297

```
293 Если (GEngine && GEngine->XRSystem.IsValid())
295   Вызывает GEngine->XRSystem->ResetPosition()
```

<a id="sym-795885"></a>

## HMDResetOrientation

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 305 · function

```
void HMDResetOrientation(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 305–316

```
307 Если (GEngine && GEngine->XRSystem.IsValid())
309   Объявляет — float Yaw = 0.f;
310   Если (Args.Num() > 0)
312     Записывает в Yaw значение FCString::Atof(*Args[0])
314   Вызывает GEngine->XRSystem->ResetOrientation(Yaw)
```

<a id="sym-795886"></a>

## HMDReset

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 323 · function

```
void HMDReset(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 323–334

```
325 Если (GEngine && GEngine->XRSystem.IsValid())
327   Объявляет — float Yaw = 0.f;
328   Если (Args.Num() > 0)
330     Записывает в Yaw значение FCString::Atof(*Args[0])
332   Вызывает GEngine->XRSystem->ResetOrientationAndPosition(Yaw)
```

<a id="sym-795887"></a>

## HMDStatus

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 342 · function

```
void HMDStatus(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 342–352

```
344 Если (GEngine && GEngine->XRSystem.IsValid())
346   Объявляет — auto HMD = GEngine->XRSystem;
347   Вызывает Ar.Logf(TEXT("Position tracking status: %s\nHead tracking allowed: %s\nNumber of tracking sensors: %d"), HMD->DoesSupportPositionalTracking() ? (HMD->HasValidTrackingPosition() ? TEXT("active") : TEXT("lost")) : TEXT("not supported"), HMD->IsHeadTrackingAllowed() ? (HMD->IsHeadTrackingEnforced() ? TEXT("enforced") : TEXT("yes")) : TEXT("no"), HMD->CountTrackedDevices(EXRTrackedDeviceType::TrackingReference))
```

<a id="sym-795888"></a>

## ForceTracking

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 359 · function

```
void ForceTracking(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 359–377

```
361 Объявляет — bool bEnable = false;
362 Если (!GEngine || !GEngine->XRSystem.IsValid())
364   Завершает вызов без значения
367 Если (Args.Num())
369   Записывает в bEnable значение FCString::ToBool(*Args[0])
370   Вызывает GEngine->XRSystem->SetHeadTrackingEnforced(bEnable)
372 Иначе
374   Записывает в bEnable значение GEngine->XRSystem->IsHeadTrackingEnforced()
375   Вызывает Ar.Logf(TEXT("Forced head tracking is %s"), bEnable ? TEXT("on") : TEXT("off"))
```

<a id="sym-795889"></a>

## EnableHMD

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 385 · function

```
void EnableHMD(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 385–411

```
387 Объявляет — bool bEnable = 0;
388 Объявляет — IHeadMountedDisplay* HMD = GEngine && GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetHMDDevice() : nullptr;
389 Если (!HMD)
391   Завершает вызов без значения
394 Если (Args.Num())
396   Записывает в bEnable значение FCString::ToBool(*Args[0])
397   Вызывает HMD->EnableHMD(bEnable)
406 Иначе
408   Записывает в bEnable значение HMD->IsHMDEnabled()
409   Вызывает Ar.Logf(TEXT("HMD device is %s"), bEnable?TEXT("enabled"):TEXT("disabled"))
```

<a id="sym-795890"></a>

## EnableStereo

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 418 · function

```
void EnableStereo(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 418–444

```
420 Объявляет — bool bEnable = 0;
421 Объявляет — IHeadMountedDisplay* HMD = GEngine && GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetHMDDevice() : nullptr;
423 Если (Args.Num())
425   Записывает в bEnable значение FCString::ToBool(*Args[0])
427   Если (GEngine && GEngine->StereoRenderingDevice.IsValid())
429     Если (HMD && !HMD->IsHMDEnabled())
431       Вызывает Ar.Logf(TEXT("HMD is disabled. Use 'vr.bEnableHMD True' to re-enable it."))
433     Вызывает GEngine->StereoRenderingDevice->EnableStereo(bEnable)
436 Иначе
438   Если (GEngine && GEngine->StereoRenderingDevice.IsValid())
440     Записывает в bEnable значение GEngine->StereoRenderingDevice->IsStereoEnabled()
442   Вызывает Ar.Logf(TEXT("Stereo is %s"), bEnable ? TEXT("enabled") : TEXT("disabled"))
```

<a id="sym-795891"></a>

## HMDVersion

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 452 · function

```
void HMDVersion(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 452–458

```
454 Если (GEngine && GEngine->XRSystem.IsValid())
456   Вызывает Ar.Log(*GEngine->XRSystem->GetVersionString())
```

<a id="sym-795892"></a>

## WorldToMeters

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 465 · function

```
void WorldToMeters(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

AST · строки 465–488

```
467 Если (Args.Num())
469   Объявляет — float WorldToMeters = -1;
470   Если (FCString::IsNumeric(*Args[0]))
472     Записывает в WorldToMeters значение FCString::Atof(*Args[0])
475   Если (WorldToMeters <= 0)
477     Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Invalid argument, %s. World to meters scale must be larger than 0."), *Args[0])
479   Иначе
481     Записывает в World->GetWorldSettings()->WorldToMeters значение WorldToMeters
484 Иначе
486   Вызывает Ar.Logf(TEXT("World to meters scale is %0.2f"), World->GetWorldSettings()->WorldToMeters)
```

<a id="sym-795893"></a>

## CompatExec

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 504 · function

```
bool CompatExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 504–566

```
506 Объявляет — const TCHAR* OrigCmd = Cmd;
507 Объявляет — FString AliasedCommand;
508 Если (FParse::Command(&Cmd, TEXT("vr.SetTrackingOrigin")))
510   Записывает в AliasedCommand значение FString::Printf(TEXT("vr.TrackingOrigin %s"), Cmd)
512 Если (FParse::Command(&Cmd, TEXT("vr.MirrorMode")))
514   Записывает в AliasedCommand значение FString::Printf(TEXT("vr.SpectatorScreenMode %s"), Cmd)
516 Иначе
516   Если (FParse::Command(&Cmd, TEXT("HMDPOS")))
518     Объявляет — FString CmdName = FParse::Token(Cmd, 0);
519     Если (CmdName.Equals(TEXT("EYE"), ESearchCase::IgnoreCase) || CmdName.Equals(TEXT("FLOOR"), ESearchCase::IgnoreCase))
521       Записывает в AliasedCommand значение FString::Printf(TEXT("vr.TrackingOrigin %s"), *CmdName)
524   Иначе
524     Если (FParse::Command(&Cmd, TEXT("HMD")))
526       Если (FParse::Command(&Cmd, TEXT("ON")) || FParse::Command(&Cmd, TEXT("ENABLE")))
528         Записывает в AliasedCommand значение TEXT("vr.bEnableHMD True")
530       Если (FParse::Command(&Cmd, TEXT("OFF")) || FParse::Command(&Cmd, TEXT("DISABLE")))
532         Записывает в AliasedCommand значение TEXT("vr.bEnableHMD False")
535     Иначе
535       Если (FParse::Command(&Cmd, TEXT("STEREO")))
537         Объявляет — FString Value;
538         Если (FParse::Command(&Cmd, TEXT("ON")) || FParse::Command(&Cmd, TEXT("ENABLE")))
540           Записывает в AliasedCommand значение TEXT("vr.bEnableStereo True")
542         Иначе
542           Если (FParse::Command(&Cmd, TEXT("OFF")) || FParse::Command(&Cmd, TEXT("DISABLE")))
544             Записывает в AliasedCommand значение TEXT("vr.bEnableStereo False")
546           Иначе
546             Если (FParse::Value(Cmd, TEXT("W2M="), Value))
548               Записывает в AliasedCommand значение FString::Printf(TEXT("vr.WorldToMetersScale %s"), *Value)
551       Иначе
551         Если (FParse::Command(&Cmd, TEXT("HMDVERSION")))
553           Записывает в AliasedCommand значение TEXT("vr.HMDVersion")
556 Если (!AliasedCommand.IsEmpty())
558   Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("%s is deprecated. Use %s instead"), OrigCmd, *AliasedCommand)
560   Возвращает IConsoleManager::Get().ProcessUserConsoleInput(*AliasedCommand, Ar, InWorld)
562 Иначе
564   Возвращает false
```

<a id="sym-795894"></a>

## CompatExecRegistration

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayConsoleCommands.cpp, строка 568 · prototype

```
FStaticSelfRegisteringExec CompatExecRegistration(CompatExec)
```

Реализация для этой записи пока не установлена.

<a id="sym-795895"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUHeadMountedDisplay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-795896"></a>

## UHeadMountedDisplayFunctionLibrary::UHeadMountedDisplayFunctionLibrary

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 25 · function

```
UHeadMountedDisplayFunctionLibrary::UHeadMountedDisplayFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-795897"></a>

## UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayEnabled

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 30 · function

```
bool UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayEnabled()
```

AST · строки 30–33

```
32 Возвращает GEngine->XRSystem.IsValid() && GEngine->XRSystem->IsHeadTrackingAllowed()
```

<a id="sym-795898"></a>

## UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayConnected

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 35 · function

```
bool UHeadMountedDisplayFunctionLibrary::IsHeadMountedDisplayConnected()
```

AST · строки 35–38

```
37 Возвращает GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice() && GEngine->XRSystem->GetHMDDevice()->IsHMDConnected()
```

<a id="sym-795899"></a>

## UHeadMountedDisplayFunctionLibrary::EnableHMD

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 40 · function

```
bool UHeadMountedDisplayFunctionLibrary::EnableHMD(bool bEnable)
```

AST · строки 40–55

```
42 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
44   Вызывает GEngine->XRSystem->GetHMDDevice()->EnableHMD(bEnable)
45   Если (GEngine->StereoRenderingDevice.IsValid())
47     Возвращает GEngine->StereoRenderingDevice->EnableStereo(bEnable) || !bEnable
49   Иначе
51     Возвращает true
54 Возвращает false
```

<a id="sym-795900"></a>

## UHeadMountedDisplayFunctionLibrary::GetHMDDeviceName

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 57 · function

```
FName UHeadMountedDisplayFunctionLibrary::GetHMDDeviceName()
```

AST · строки 57–67

```
59 Объявляет — FName DeviceName(NAME_None);
61 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
63   Записывает в DeviceName значение GEngine->XRSystem->GetHMDDevice()->GetHMDName()
66 Возвращает DeviceName
```

<a id="sym-795901"></a>

## UHeadMountedDisplayFunctionLibrary::GetVersionString

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 69 · function

```
FString UHeadMountedDisplayFunctionLibrary::GetVersionString()
```

AST · строки 69–77

```
71 Объявляет — FString VersionString;
72 Если (GEngine->XRSystem.IsValid())
74   Записывает в VersionString значение GEngine->XRSystem->GetVersionString()
76 Возвращает VersionString
```

<a id="sym-795902"></a>

## UHeadMountedDisplayFunctionLibrary::GetXRSystemFlags

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 80 · function

```
int32 UHeadMountedDisplayFunctionLibrary::GetXRSystemFlags()
```

AST · строки 80–98

```
82 Объявляет — int32 SystemFlags = 0;
84 Если (GEngine->XRSystem.IsValid())
86   Записывает в SystemFlags значение GEngine->XRSystem->GetXRSystemFlags()
87   Объявляет — auto HMD = GEngine->XRSystem->GetHMDDevice();
88   Если (HMD && !HMD->IsHMDConnected())
93     Записывает в SystemFlags значение 0
97 Возвращает SystemFlags
```

<a id="sym-795903"></a>

## UHeadMountedDisplayFunctionLibrary::GetHMDWornState

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 100 · function

```
EHMDWornState::Type UHeadMountedDisplayFunctionLibrary::GetHMDWornState()
```

AST · строки 100–108

```
102 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
104   Возвращает GEngine->XRSystem->GetHMDDevice()->GetHMDWornState()
107 Возвращает EHMDWornState::Unknown
```

<a id="sym-795904"></a>

## UHeadMountedDisplayFunctionLibrary::GetOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 110 · function

```
void UHeadMountedDisplayFunctionLibrary::GetOrientationAndPosition(FRotator & DeviceRotation,FVector & DevicePosition)
```

AST · строки 110–127

```
112 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->IsHeadTrackingAllowed())
114   Объявляет — FQuat OrientationAsQuat;
115   Объявляет — FVector Position(0.f);
117   Вызывает GEngine->XRSystem->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, OrientationAsQuat, Position)
119   Записывает в DeviceRotation значение OrientationAsQuat.Rotator()
120   Записывает в DevicePosition значение Position
122 Иначе
124   Записывает в DeviceRotation значение FRotator::ZeroRotator
125   Записывает в DevicePosition значение FVector::ZeroVector
```

<a id="sym-795905"></a>

## UHeadMountedDisplayFunctionLibrary::HasValidTrackingPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 129 · function

```
bool UHeadMountedDisplayFunctionLibrary::HasValidTrackingPosition()
```

AST · строки 129–137

```
131 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->IsHeadTrackingAllowed())
133   Возвращает GEngine->XRSystem->HasValidTrackingPosition()
136 Возвращает false
```

<a id="sym-795906"></a>

## UHeadMountedDisplayFunctionLibrary::GetNumOfTrackingSensors

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 139 · function

```
int32 UHeadMountedDisplayFunctionLibrary::GetNumOfTrackingSensors()
```

AST · строки 139–146

```
141 Если (GEngine->XRSystem.IsValid())
143   Возвращает GEngine->XRSystem->CountTrackedDevices(EXRTrackedDeviceType::TrackingReference)
145 Возвращает 0
```

<a id="sym-795907"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingSensorParameters

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 148 · function

```
void UHeadMountedDisplayFunctionLibrary::GetTrackingSensorParameters(FVector & Origin,FRotator & Rotation,float & LeftFOV,float & RightFOV,float & TopFOV,float & BottomFOV,float & Distance,float & NearPlane,float & FarPlane,bool & IsActive,int32 Index)
```

AST · строки 148–182

```
150 Записывает в IsActive значение false
152 Если (Index >= 0 && GEngine->XRSystem.IsValid() && GEngine->XRSystem->IsHeadTrackingAllowed() && GEngine->XRSystem->DoesSupportPositionalTracking())
154   Объявляет — TArray<int32> TrackingSensors;
155   Вызывает GEngine->XRSystem->EnumerateTrackedDevices(TrackingSensors, EXRTrackedDeviceType::TrackingReference)
157   Если (TrackingSensors.Num() > 0)
159     Объявляет — FQuat Orientation;
160     Объявляет — FXRSensorProperties SensorProperties;
161     Записывает в IsActive значение GEngine->XRSystem->GetTrackingSensorProperties(TrackingSensors[Index], Orientation, Origin, SensorProperties)
162     Записывает в Rotation значение Orientation.Rotator()
163     Записывает в LeftFOV значение SensorProperties.LeftFOV
164     Записывает в RightFOV значение SensorProperties.RightFOV
165     Записывает в TopFOV значение SensorProperties.TopFOV
166     Записывает в BottomFOV значение SensorProperties.BottomFOV
167     Записывает в Distance значение SensorProperties.CameraDistance
168     Записывает в NearPlane значение SensorProperties.NearPlane
169     Записывает в FarPlane значение SensorProperties.FarPlane
172 Иначе
175   Записывает в Origin значение FVector::ZeroVector
176   Записывает в Rotation значение FRotator::ZeroRotator
177   Записывает в LeftFOV значение RightFOV = TopFOV = BottomFOV = 0.f
178   Записывает в NearPlane значение 0.f
179   Записывает в FarPlane значение 0.f
180   Записывает в Distance значение 0.f
```

<a id="sym-795908"></a>

## UHeadMountedDisplayFunctionLibrary::ResetOrientationAndPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 184 · function

```
void UHeadMountedDisplayFunctionLibrary::ResetOrientationAndPosition(float Yaw,EOrientPositionSelector::Type Options)
```

AST · строки 184–200

```
186 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->IsHeadTrackingAllowed())
188   Выбор ветви — switch (Options)
190     Ветка EOrientPositionSelector::Orientation
191       Вызывает GEngine->XRSystem->ResetOrientation(Yaw)
192       Выходит из ближайшего цикла или switch — break;
193     Ветка EOrientPositionSelector::Position
194       Вызывает GEngine->XRSystem->ResetPosition()
195       Выходит из ближайшего цикла или switch — break;
196     Ветка default
197       Вызывает GEngine->XRSystem->ResetOrientationAndPosition(Yaw)
```

<a id="sym-795909"></a>

## UHeadMountedDisplayFunctionLibrary::SetClippingPlanes

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 202 · function

```
void UHeadMountedDisplayFunctionLibrary::SetClippingPlanes(float Near,float Far)
```

AST · строки 202–210

```
204 Объявляет — IHeadMountedDisplay* HMD = GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetHMDDevice() : nullptr;
206 Если (HMD)
208   Вызывает HMD->SetClippingPlanes(Near, Far)
```

<a id="sym-795910"></a>

## UHeadMountedDisplayFunctionLibrary::GetXRSecondaryScreenPercentage

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 212 · function

```
float UHeadMountedDisplayFunctionLibrary::GetXRSecondaryScreenPercentage()
```

AST · строки 212–216

```
214 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("xr.SecondaryScreenPercentage.HMDRenderTarget"));
215 Возвращает CVar->GetValueOnGameThread()
```

<a id="sym-795911"></a>

## UHeadMountedDisplayFunctionLibrary::SetWorldToMetersScale

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 218 · function

```
void UHeadMountedDisplayFunctionLibrary::SetWorldToMetersScale(UObject * WorldContext,float NewScale)
```

AST · строки 218–224

```
220 Если (WorldContext)
222   Записывает в WorldContext->GetWorld()->GetWorldSettings()->WorldToMeters значение NewScale
```

<a id="sym-795912"></a>

## UHeadMountedDisplayFunctionLibrary::GetWorldToMetersScale

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 226 · function

```
float UHeadMountedDisplayFunctionLibrary::GetWorldToMetersScale(UObject * WorldContext)
```

AST · строки 226–229

```
228 Возвращает WorldContext ? WorldContext->GetWorld()->GetWorldSettings()->WorldToMeters : 0.f
```

<a id="sym-795913"></a>

## UHeadMountedDisplayFunctionLibrary::SetTrackingOrigin

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 231 · function

```
void UHeadMountedDisplayFunctionLibrary::SetTrackingOrigin(TEnumAsByte<EHMDTrackingOrigin::Type> InOrigin)
```

AST · строки 231–237

```
233 Если (GEngine->XRSystem.IsValid())
235   Вызывает GEngine->XRSystem->SetTrackingOrigin(InOrigin)
```

<a id="sym-795914"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingOrigin

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 239 · function

```
TEnumAsByte<EHMDTrackingOrigin::Type> UHeadMountedDisplayFunctionLibrary::GetTrackingOrigin()
```

AST · строки 239–249

```
241 Объявляет — EHMDTrackingOrigin::Type Origin = EHMDTrackingOrigin::Local;
243 Если (GEngine->XRSystem.IsValid())
245   Записывает в Origin значение GEngine->XRSystem->GetTrackingOrigin()
248 Возвращает Origin
```

<a id="sym-795915"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingToWorldTransform

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 251 · function

```
FTransform UHeadMountedDisplayFunctionLibrary::GetTrackingToWorldTransform(UObject * WorldContext)
```

AST · строки 251–259

```
253 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
254 Если (TrackingSys)
256   Возвращает TrackingSys->GetTrackingToWorldTransform()
258 Возвращает FTransform::Identity
```

<a id="sym-795916"></a>

## UHeadMountedDisplayFunctionLibrary::CalibrateExternalTrackingToHMD

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 261 · function

```
void UHeadMountedDisplayFunctionLibrary::CalibrateExternalTrackingToHMD(const FTransform & ExternalTrackingTransform)
```

AST · строки 261–268

```
263 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
264 Если (TrackingSys)
266   Вызывает TrackingSys->CalibrateExternalTrackingSource(ExternalTrackingTransform)
```

<a id="sym-795917"></a>

## UHeadMountedDisplayFunctionLibrary::UpdateExternalTrackingHMDPosition

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 270 · function

```
void UHeadMountedDisplayFunctionLibrary::UpdateExternalTrackingHMDPosition(const FTransform & ExternalTrackingTransform)
```

AST · строки 270–277

```
272 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
273 Если (TrackingSys)
275   Вызывает TrackingSys->UpdateExternalTrackingPosition(ExternalTrackingTransform)
```

<a id="sym-795918"></a>

## UHeadMountedDisplayFunctionLibrary::GetVRFocusState

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 279 · function

```
void UHeadMountedDisplayFunctionLibrary::GetVRFocusState(bool & bUseFocus,bool & bHasFocus)
```

AST · строки 279–291

```
281 Объявляет — IHeadMountedDisplay* HMD = GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetHMDDevice() : nullptr;
282 Если (HMD)
284   Записывает в bUseFocus значение HMD->DoesAppUseVRFocus()
285   Записывает в bHasFocus значение HMD->DoesAppHaveVRFocus()
287 Иначе
289   Записывает в bUseFocus значение bHasFocus = false
```

<a id="sym-795919"></a>

## HMDFunctionLibraryHelpers::GetSpectatorScreenController

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 295 · function

```
ISpectatorScreenController * HMDFunctionLibraryHelpers::GetSpectatorScreenController()
```

AST · строки 295–303

```
297 Объявляет — IHeadMountedDisplay* HMD = GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetHMDDevice() : nullptr;
298 Если (HMD)
300   Возвращает HMD->GetSpectatorScreenController()
302 Возвращает nullptr
```

<a id="sym-795920"></a>

## UHeadMountedDisplayFunctionLibrary::IsSpectatorScreenModeControllable

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 306 · function

```
bool UHeadMountedDisplayFunctionLibrary::IsSpectatorScreenModeControllable()
```

AST · строки 306–309

```
308 Возвращает HMDFunctionLibraryHelpers::GetSpectatorScreenController() != nullptr
```

<a id="sym-795921"></a>

## UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenMode

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 311 · function

```
void UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenMode(ESpectatorScreenMode Mode)
```

AST · строки 311–322

```
313 Объявляет — ISpectatorScreenController* const Controller = HMDFunctionLibraryHelpers::GetSpectatorScreenController();
314 Если (Controller)
316   Вызывает Controller->SetSpectatorScreenMode(Mode)
318 Иначе
320   Вызывает UE_LOGF(LogHMD, Warning, "SetSpectatorScreenMode called, but the SpectatorScreenController was not found.  Perhaps this platform does not support spectator screen?  Ignoring this call.")
```

<a id="sym-795922"></a>

## UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenTexture

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 324 · function

```
void UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenTexture(UTexture * InTexture)
```

AST · строки 324–336

```
326 Объявляет — ISpectatorScreenController* const Controller = HMDFunctionLibraryHelpers::GetSpectatorScreenController();
327 Если (Controller)
329   Если (!InTexture)
331     Вызывает UE_LOGF(LogHMD, Warning, "SetSpectatorScreenTexture blueprint function called with null Texture!")
334   Вызывает Controller->SetSpectatorScreenTexture(InTexture)
```

<a id="sym-795923"></a>

## UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenModeTexturePlusEyeLayout

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 338 · function

```
void UHeadMountedDisplayFunctionLibrary::SetSpectatorScreenModeTexturePlusEyeLayout(FVector2D EyeRectMin,FVector2D EyeRectMax,FVector2D TextureRectMin,FVector2D TextureRectMax,bool bDrawEyeFirst,bool bClearBlack,bool bUseAlpha)
```

AST · строки 338–345

```
340 Объявляет — ISpectatorScreenController* const Controller = HMDFunctionLibraryHelpers::GetSpectatorScreenController();
341 Если (Controller)
343   Вызывает Controller->SetSpectatorScreenModeTexturePlusEyeLayout(FSpectatorScreenModeTexturePlusEyeLayout(EyeRectMin, EyeRectMax, TextureRectMin, TextureRectMax, bDrawEyeFirst, bClearBlack, bUseAlpha))
```

<a id="sym-795924"></a>

## UHeadMountedDisplayFunctionLibrary::EnumerateTrackedDevices

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 347 · function

```
TArray<FXRDeviceId> UHeadMountedDisplayFunctionLibrary::EnumerateTrackedDevices(const FName SystemId,EXRTrackedDeviceType DeviceType)
```

AST · строки 347–369

```
349 Объявляет — TArray<FXRDeviceId> DeviceListOut;
352 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
353 Если (TrackingSys)
355   Если (SystemId.IsNone() || TrackingSys->GetSystemName() == SystemId)
357     Объявляет — TArray<int32> DeviceIds;
358     Вызывает TrackingSys->EnumerateTrackedDevices(DeviceIds, DeviceType)
360     Вызывает DeviceListOut.Reserve(DeviceListOut.Num() + DeviceIds.Num())
361     Перебор — for (const int32& DeviceId : DeviceIds)
363       Вызывает DeviceListOut.Add(FXRDeviceId(TrackingSys, DeviceId))
368 Возвращает DeviceListOut
```

<a id="sym-795925"></a>

## UHeadMountedDisplayFunctionLibrary::GetDevicePose

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 371 · function

```
void UHeadMountedDisplayFunctionLibrary::GetDevicePose(const FXRDeviceId & XRDeviceId,bool & bIsTracked,FRotator & Orientation,bool & bHasPositionalTracking,FVector & Position)
```

AST · строки 371–397

```
373 Записывает в bIsTracked значение false
374 Записывает в bHasPositionalTracking значение false
377 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
378 Если (TrackingSys)
380   Если (XRDeviceId.IsOwnedBy(TrackingSys))
382     Объявляет — FQuat QuatRotation;
383     Если (TrackingSys->GetCurrentPose(XRDeviceId.DeviceId, QuatRotation, Position))
385       Записывает в bIsTracked значение true
386       Записывает в bHasPositionalTracking значение TrackingSys->HasValidTrackingPosition()
388       Записывает в Orientation значение FRotator(QuatRotation)
390     Иначе
392       Записывает в Position значение FVector::ZeroVector
393       Записывает в Orientation значение FRotator::ZeroRotator
```

<a id="sym-795926"></a>

## UHeadMountedDisplayFunctionLibrary::GetDeviceWorldPose

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 399 · function

```
void UHeadMountedDisplayFunctionLibrary::GetDeviceWorldPose(UObject * WorldContext,const FXRDeviceId & XRDeviceId,bool & bIsTracked,FRotator & Orientation,bool & bHasPositionalTracking,FVector & Position)
```

AST · строки 399–408

```
401 Вызывает GetDevicePose(XRDeviceId, bIsTracked, Orientation, bHasPositionalTracking, Position)
403 Объявляет — const FTransform TrackingToWorld = GetTrackingToWorldTransform(WorldContext);
404 Записывает в Position значение TrackingToWorld.TransformPosition(Position)
406 Объявляет — FQuat WorldOrientation = TrackingToWorld.TransformRotation(Orientation.Quaternion());
407 Записывает в Orientation значение WorldOrientation.Rotator()
```

<a id="sym-795927"></a>

## UHeadMountedDisplayFunctionLibrary::IsDeviceTracking

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 410 · function

```
bool UHeadMountedDisplayFunctionLibrary::IsDeviceTracking(const FXRDeviceId & XRDeviceId)
```

AST · строки 410–425

```
412 Объявляет — bool bIsTracked = false;
415 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
416 Если (TrackingSys)
418   Если (XRDeviceId.IsOwnedBy(TrackingSys))
420     Записывает в bIsTracked значение TrackingSys->IsTracking(XRDeviceId.DeviceId)
424 Возвращает bIsTracked
```

<a id="sym-795928"></a>

## UHeadMountedDisplayFunctionLibrary::GetHMDData

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 428 · function

```
void UHeadMountedDisplayFunctionLibrary::GetHMDData(UObject * WorldContext,FXRHMDData & HMDData)
```

AST · строки 428–437

```
430 Записывает в HMDData.bValid значение false
432 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
433 Если (TrackingSys)
435   Вызывает TrackingSys->GetHMDData(WorldContext, HMDData)
```

<a id="sym-795929"></a>

## UHeadMountedDisplayFunctionLibrary::GetMotionControllerState

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 439 · function

```
void UHeadMountedDisplayFunctionLibrary::GetMotionControllerState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,const EXRControllerPoseType ControllerPoseType,FXRMotionControllerState & MotionControllerState)
```

AST · строки 439–448

```
441 Записывает в MotionControllerState.bValid значение false
443 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
444 Если (TrackingSys)
446   Вызывает TrackingSys->GetMotionControllerState(WorldContext, XRSpaceType, Hand, ControllerPoseType, MotionControllerState)
```

<a id="sym-795930"></a>

## UHeadMountedDisplayFunctionLibrary::GetHandTrackingState

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 450 · function

```
void UHeadMountedDisplayFunctionLibrary::GetHandTrackingState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,FXRHandTrackingState & HandTrackingState)
```

AST · строки 450–459

```
452 Записывает в HandTrackingState.bValid значение false
454 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
455 Если (TrackingSys)
457   Вызывает TrackingSys->GetHandTrackingState(WorldContext, XRSpaceType, Hand, HandTrackingState)
```

<a id="sym-795931"></a>

## UHeadMountedDisplayFunctionLibrary::GetCurrentInteractionProfile

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 461 · function

```
bool UHeadMountedDisplayFunctionLibrary::GetCurrentInteractionProfile(const EControllerHand Hand,FString & InteractionProfile)
```

AST · строки 461–470

```
463 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
464 Если (TrackingSys)
466   Возвращает TrackingSys->GetCurrentInteractionProfile(Hand, InteractionProfile)
469 Возвращает false
```

<a id="sym-795932"></a>

## UHeadMountedDisplayFunctionLibrary::ConnectRemoteXRDevice

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 473 · function

```
EXRDeviceConnectionResult::Type UHeadMountedDisplayFunctionLibrary::ConnectRemoteXRDevice(const FString & IpAddress,const int32 BitRate)
```

AST · строки 473–481

```
475 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
476 Если (TrackingSys)
478   Возвращает TrackingSys->ConnectRemoteXRDevice(IpAddress, BitRate)
480 Возвращает EXRDeviceConnectionResult::NoTrackingSystem
```

<a id="sym-795933"></a>

## UHeadMountedDisplayFunctionLibrary::DisconnectRemoteXRDevice

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 483 · function

```
void UHeadMountedDisplayFunctionLibrary::DisconnectRemoteXRDevice()
```

AST · строки 483–490

```
485 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
486 Если (TrackingSys)
488   Вызывает TrackingSys->DisconnectRemoteXRDevice()
```

<a id="sym-795934"></a>

## UHeadMountedDisplayFunctionLibrary::SetXRDisconnectDelegate

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 492 · function

```
void UHeadMountedDisplayFunctionLibrary::SetXRDisconnectDelegate(const FXRDeviceOnDisconnectDelegate & InDisconnectedDelegate)
```

Выполняет присваивание OnXRDeviceOnDisconnectDelegate из InDisconnectedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 492–495

```
494 Записывает в OnXRDeviceOnDisconnectDelegate значение InDisconnectedDelegate
```

<a id="sym-795935"></a>

## UHeadMountedDisplayFunctionLibrary::SetXRTimedInputActionDelegate

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 497 · function

```
void UHeadMountedDisplayFunctionLibrary::SetXRTimedInputActionDelegate(const FName & ActionName,const FXRTimedInputActionDelegate & InDelegate)
```

Передаёт управление OnXRTimedInputActionDelegateMap.Add с аргументами ActionName, InDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает OnXRTimedInputActionDelegateMap.Add(ActionName, InDelegate)
```

<a id="sym-795936"></a>

## UHeadMountedDisplayFunctionLibrary::ClearXRTimedInputActionDelegate

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 502 · function

```
void UHeadMountedDisplayFunctionLibrary::ClearXRTimedInputActionDelegate(const FName & ActionName)
```

Передаёт управление OnXRTimedInputActionDelegateMap.Remove с аргументами ActionName. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает OnXRTimedInputActionDelegateMap.Remove(ActionName)
```

<a id="sym-795937"></a>

## UHeadMountedDisplayFunctionLibrary::GetControllerTransformForTime2

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 507 · function

```
bool UHeadMountedDisplayFunctionLibrary::GetControllerTransformForTime2(UObject * WorldContext,const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & bTimeWasUsed,FRotator & Orientation,FVector & Position,bool & bProvidedLinearVelocity,FVector & LinearVelocity,bool & bProvidedAngularVelocity,FRotator & AngularVelocity,bool & bProvidedLinearAcceleration,FVector & LinearAcceleration)
```

AST · строки 507–556

```
509 Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
510 Перебор — for (auto MotionController : MotionControllers)
512   Если (MotionController == nullptr)
514     Переходит к следующей итерации — continue;
517   Объявляет — const float WorldToMetersScale = WorldContext ? WorldContext->GetWorld()->GetWorldSettings()->WorldToMeters : 100.0f;
519   Объявляет — FVector AngularVelocityAsAxisAndLength;
520   Объявляет — const bool bGotTransform = MotionController->GetControllerOrientationAndPositionForTime(ControllerIndex, MotionSource, Time, bTimeWasUsed, Orientation, Position, bProvidedLinearVelocity, LinearVelocity, bProvidedAngularVelocity, AngularVelocityAsAxisAndLength, bProvidedLinearAcceleration, LinearAcceleration, WorldToMetersScale);
522   Если (bGotTransform)
525     Объявляет — const FTransform TrackingToWorld = GetTrackingToWorldTransform(WorldContext);
527     Записывает в Position значение TrackingToWorld.TransformPosition(Position)
528     Записывает в Orientation значение TrackingToWorld.TransformRotation(FQuat(Orientation)).Rotator()
530     Если (bProvidedLinearVelocity)
532       Записывает в LinearVelocity значение TrackingToWorld.TransformVector(LinearVelocity)
535     Если (bProvidedAngularVelocity)
537       Объявляет — FVector WorldAngularVelocityAsAxisAndLength = TrackingToWorld.TransformVector(AngularVelocityAsAxisAndLength);
539       Записывает в AngularVelocity значение IMotionController::AngularVelocityAsAxisAndLengthToRotator(WorldAngularVelocityAsAxisAndLength)
542     Если (bProvidedLinearAcceleration)
544       Записывает в LinearAcceleration значение TrackingToWorld.TransformVector(LinearAcceleration)
547     Возвращает true
549   Иначе
552     Записывает в AngularVelocity значение IMotionController::AngularVelocityAsAxisAndLengthToRotator(AngularVelocityAsAxisAndLength)
555 Возвращает false
```

<a id="sym-795938"></a>

## UHeadMountedDisplayFunctionLibrary::GetPlayAreaBounds

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 558 · function

```
FVector2D UHeadMountedDisplayFunctionLibrary::GetPlayAreaBounds(TEnumAsByte<EHMDTrackingOrigin::Type> InOrigin)
```

AST · строки 558–565

```
560 Если (GEngine->XRSystem.IsValid())
562   Возвращает GEngine->XRSystem->GetPlayAreaBounds(InOrigin)
564 Возвращает FVector2D::ZeroVector
```

<a id="sym-795939"></a>

## UHeadMountedDisplayFunctionLibrary::GetTrackingOriginTransform

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 567 · function

```
bool UHeadMountedDisplayFunctionLibrary::GetTrackingOriginTransform(TEnumAsByte<EHMDTrackingOrigin::Type> Origin,FTransform & OutTransform)
```

AST · строки 567–574

```
569 Если (GEngine->XRSystem.IsValid())
571   Возвращает GEngine->XRSystem->GetTrackingOriginTransform(Origin, OutTransform)
573 Возвращает false
```

<a id="sym-795940"></a>

## UHeadMountedDisplayFunctionLibrary::GetPlayAreaRect

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 576 · function

```
bool UHeadMountedDisplayFunctionLibrary::GetPlayAreaRect(FTransform & OutTransform,FVector2D & OutRect)
```

AST · строки 576–583

```
578 Если (GEngine->XRSystem.IsValid())
580   Возвращает GEngine->XRSystem->GetPlayAreaRect(OutTransform, OutRect)
582 Возвращает false
```

<a id="sym-795941"></a>

## UHeadMountedDisplayFunctionLibrary::BreakKey

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 586 · function

```
void UHeadMountedDisplayFunctionLibrary::BreakKey(FKey InKey,FString & InteractionProfile,EControllerHand & Hand,FName & MotionSource,FString & Indentifier,FString & Component)
```

AST · строки 586–605

```
588 Объявляет — TArray<FString> Tokens;
589 Если (InKey.ToString().ParseIntoArray(Tokens, TEXT("_")) == EKeys::NUM_XR_KEY_TOKENS)
591   Записывает в InteractionProfile значение Tokens[0]
592   Записывает в Hand значение Tokens[1] == TEXT("Right") ? EControllerHand::Right : EControllerHand::Left
593   Записывает в MotionSource значение FName(Tokens[1])
594   Записывает в Indentifier значение Tokens[2]
595   Записывает в Component значение Tokens[3]
597 Иначе
599   Вызывает InteractionProfile.Reset()
600   Записывает в Hand значение EControllerHand::AnyHand
601   Записывает в MotionSource значение NAME_None
602   Вызывает Indentifier.Reset()
603   Вызывает Component.Reset()
```

<a id="sym-795942"></a>

## UHeadMountedDisplayFunctionLibrary::SetHMDColorScaleAndBias

Plugins/Runtime/XRBase/Source/XRBase/Private/HeadMountedDisplayFunctionLibrary.cpp, строка 607 · function

```
bool UHeadMountedDisplayFunctionLibrary::SetHMDColorScaleAndBias(FLinearColor ColorScale,FLinearColor ColorBias)
```

AST · строки 607–617

```
609 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
610 Если (TrackingSys)
611   Объявляет — IHeadMountedDisplay* HMD = TrackingSys->GetHMDDevice();
612   Если (HMD)
613     Возвращает HMD->SetColorScaleAndBias(ColorScale, ColorBias)
616 Возвращает false
```

<a id="sym-795943"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMotionTracking,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-795944"></a>

## UMotionTrackedDeviceFunctionLibrary::UMotionTrackedDeviceFunctionLibrary

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 17 · function

```
UMotionTrackedDeviceFunctionLibrary::UMotionTrackedDeviceFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-795945"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackedDeviceCountManagementNecessary

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 22 · function

```
bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackedDeviceCountManagementNecessary()
```

AST · строки 22–25

```
24 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName())
```

<a id="sym-795946"></a>

## UMotionTrackedDeviceFunctionLibrary::SetIsControllerMotionTrackingEnabledByDefault

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 27 · function

```
void UMotionTrackedDeviceFunctionLibrary::SetIsControllerMotionTrackingEnabledByDefault(bool Enable)
```

AST · строки 27–34

```
29 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
31   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
32   Возвращает MotionTrackingSystemManagement.SetIsControllerMotionTrackingEnabledByDefault(Enable)
```

<a id="sym-795947"></a>

## UMotionTrackedDeviceFunctionLibrary::GetMaximumMotionTrackedControllerCount

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 36 · function

```
int32 UMotionTrackedDeviceFunctionLibrary::GetMaximumMotionTrackedControllerCount()
```

AST · строки 36–47

```
38 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
40   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
41   Возвращает MotionTrackingSystemManagement.GetMaximumMotionTrackedControllerCount()
43 Иначе
45   Возвращает -1
```

<a id="sym-795948"></a>

## UMotionTrackedDeviceFunctionLibrary::GetMotionTrackingEnabledControllerCount

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 50 · function

```
int32 UMotionTrackedDeviceFunctionLibrary::GetMotionTrackingEnabledControllerCount()
```

AST · строки 50–61

```
52 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
54   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
55   Возвращает MotionTrackingSystemManagement.GetMotionTrackingEnabledControllerCount()
57 Иначе
59   Возвращает -1
```

<a id="sym-795949"></a>

## UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfDevice

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 63 · function

```
bool UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfDevice(int32 PlayerIndex,EControllerHand Hand)
```

AST · строки 63–76

```
65 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
67   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
68   Возвращает MotionTrackingSystemManagement.EnableMotionTrackingOfDevice(PlayerIndex, Hand)
70 Иначе
74   Возвращает true
```

<a id="sym-795950"></a>

## UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfSource

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 78 · function

```
bool UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingOfSource(int32 PlayerIndex,FName SourceName)
```

AST · строки 78–93

```
80 Объявляет — EControllerHand Hand = EControllerHand::Special;
81 Если (FXRMotionControllerBase::GetHandEnumForSourceName(SourceName, Hand))
83   Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
85     Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
86     Возвращает MotionTrackingSystemManagement.EnableMotionTrackingOfDevice(PlayerIndex, Hand)
92 Возвращает true
```

<a id="sym-795951"></a>

## UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingForComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 95 · function

```
bool UMotionTrackedDeviceFunctionLibrary::EnableMotionTrackingForComponent(UMotionControllerComponent * MotionControllerComponent)
```

AST · строки 95–102

```
97 Если (MotionControllerComponent == nullptr)
99   Возвращает false
101 Возвращает EnableMotionTrackingOfSource(MotionControllerComponent->PlayerIndex, MotionControllerComponent->MotionSource)
```

<a id="sym-795952"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfDevice

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 104 · function

```
void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfDevice(int32 PlayerIndex,EControllerHand Hand)
```

AST · строки 104–111

```
106 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
108   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
109   Вызывает MotionTrackingSystemManagement.DisableMotionTrackingOfDevice(PlayerIndex, Hand)
```

<a id="sym-795953"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfSource

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 113 · function

```
void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfSource(int32 PlayerIndex,FName SourceName)
```

AST · строки 113–124

```
115 Объявляет — EControllerHand Hand = EControllerHand::Special;
116 Если (FXRMotionControllerBase::GetHandEnumForSourceName(SourceName, Hand))
118   Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
120     Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
121     Вызывает MotionTrackingSystemManagement.DisableMotionTrackingOfDevice(PlayerIndex, Hand)
```

<a id="sym-795954"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingForComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 126 · function

```
void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingForComponent(const UMotionControllerComponent * MotionControllerComponent)
```

AST · строки 126–133

```
128 Если (MotionControllerComponent == nullptr)
130   Завершает вызов без значения
132 Вызывает DisableMotionTrackingOfSource(MotionControllerComponent->PlayerIndex, MotionControllerComponent->MotionSource)
```

<a id="sym-795955"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForDevice

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 135 · function

```
bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForDevice(int32 PlayerIndex,EControllerHand Hand)
```

AST · строки 135–148

```
137 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
139   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
140   Возвращает MotionTrackingSystemManagement.IsMotionTrackingEnabledForDevice(PlayerIndex, Hand)
142 Иначе
146   Возвращает true
```

<a id="sym-795956"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForSource

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 150 · function

```
bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForSource(int32 PlayerIndex,FName SourceName)
```

AST · строки 150–165

```
152 Объявляет — EControllerHand Hand = EControllerHand::Special;
153 Если (FXRMotionControllerBase::GetHandEnumForSourceName(SourceName, Hand))
155   Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
157     Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
158     Возвращает MotionTrackingSystemManagement.IsMotionTrackingEnabledForDevice(PlayerIndex, Hand)
164 Возвращает true
```

<a id="sym-795957"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 167 · function

```
bool UMotionTrackedDeviceFunctionLibrary::IsMotionTrackingEnabledForComponent(const UMotionControllerComponent * MotionControllerComponent)
```

AST · строки 167–174

```
169 Если (MotionControllerComponent == nullptr)
171   Возвращает false
173 Возвращает IsMotionTrackingEnabledForSource(MotionControllerComponent->PlayerIndex, MotionControllerComponent->MotionSource)
```

<a id="sym-795958"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfAllControllers

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 176 · function

```
void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfAllControllers()
```

AST · строки 176–183

```
178 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
180   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
181   Возвращает MotionTrackingSystemManagement.DisableMotionTrackingOfAllControllers()
```

<a id="sym-795959"></a>

## UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfControllersForPlayer

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 185 · function

```
void UMotionTrackedDeviceFunctionLibrary::DisableMotionTrackingOfControllersForPlayer(int32 PlayerIndex)
```

AST · строки 185–192

```
187 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMotionTrackingSystemManagement::GetModularFeatureName()))
189   Объявляет — IMotionTrackingSystemManagement& MotionTrackingSystemManagement = IModularFeatures::Get().GetModularFeature<IMotionTrackingSystemManagement>(IMotionTrackingSystemManagement::GetModularFeatureName());
190   Возвращает MotionTrackingSystemManagement.DisableMotionTrackingOfControllersForPlayer(PlayerIndex)
```

<a id="sym-795960"></a>

## UMotionTrackedDeviceFunctionLibrary::EnumerateMotionSources

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 194 · function

```
TArray<FName> UMotionTrackedDeviceFunctionLibrary::EnumerateMotionSources()
```

AST · строки 194–215

```
196 Объявляет — TArray<FName> SourceList;
198 Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
199 Перебор — for (IMotionController* MotionController : MotionControllers)
201   Если (MotionController)
203     Объявляет — TArray<FMotionControllerSource> MotionSources;
204     Вызывает MotionController->EnumerateSources(MotionSources)
206     Вызывает SourceList.Reserve(SourceList.Num() + MotionSources.Num())
207     Перебор — for (const FMotionControllerSource& Source : MotionSources)
209       Вызывает SourceList.AddUnique(Source.SourceName)
214 Возвращает SourceList
```

<a id="sym-795961"></a>

## UMotionTrackedDeviceFunctionLibrary::GetActiveTrackingSystemName

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 217 · function

```
FName UMotionTrackedDeviceFunctionLibrary::GetActiveTrackingSystemName()
```

AST · строки 217–221

```
219 Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
220 Возвращает TrackingSys ? TrackingSys->GetSystemName() : NAME_None
```

<a id="sym-795962"></a>

## UMotionTrackedDeviceFunctionLibrary::IsMotionSourceTracking

Plugins/Runtime/XRBase/Source/XRBase/Private/MotionTrackedDeviceFunctionLibrary.cpp, строка 223 · function

```
bool UMotionTrackedDeviceFunctionLibrary::IsMotionSourceTracking(int32 PlayerIndex,FName SourceName)
```

AST · строки 223–252

```
225 Объявляет — bool bIsTracking = false;
227 Если (SourceName == FXRMotionControllerBase::HMDSourceId)
229   Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
230   Если (TrackingSys)
232     Записывает в bIsTracking значение TrackingSys->IsTracking(IXRTrackingSystem::HMDDeviceId)
235 Иначе
237   Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
238   Перебор — for (IMotionController* MotionController : MotionControllers)
240     Если (MotionController)
242       Если (MotionController->GetControllerTrackingStatus(PlayerIndex, SourceName) != ETrackingStatus::NotTracked)
244         Записывает в bIsTracking значение true
245         Выходит из ближайшего цикла или switch — break;
251 Возвращает bIsTracking
```

<a id="sym-795963"></a>

## UVRNotificationsComponent::UVRNotificationsComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/VRNotificationsComponent.cpp, строка 10 · function

```
UVRNotificationsComponent::UVRNotificationsComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-795964"></a>

## UVRNotificationsComponent::OnRegister

Plugins/Runtime/XRBase/Source/XRBase/Private/VRNotificationsComponent.cpp, строка 15 · function

```
void UVRNotificationsComponent::OnRegister()
```

AST · строки 15–28

```
17 Вызывает Super::OnRegister()
18 Вызывает FCoreDelegates::VRHeadsetRecenter.AddUObject(this, &UVRNotificationsComponent::HMDRecenteredDelegate_Handler)
19 Вызывает FCoreDelegates::VRHeadsetLost.AddUObject(this, &UVRNotificationsComponent::HMDLostDelegate_Handler)
20 Вызывает FCoreDelegates::VRHeadsetReconnected.AddUObject(this, &UVRNotificationsComponent::HMDReconnectedDelegate_Handler)
21 Вызывает FCoreDelegates::VRHeadsetConnectCanceled.AddUObject(this, &UVRNotificationsComponent::HMDConnectCanceledDelegate_Handler)
22 Вызывает FCoreDelegates::VRHeadsetPutOnHead.AddUObject(this, &UVRNotificationsComponent::HMDPutOnHeadDelegate_Handler)
23 Вызывает FCoreDelegates::VRHeadsetRemovedFromHead.AddUObject(this, &UVRNotificationsComponent::HMDRemovedFromHeadDelegate_Handler)
24 Вызывает FCoreDelegates::VRControllerRecentered.AddUObject(this, &UVRNotificationsComponent::VRControllerRecentered_Handler)
25 Вызывает FXRTrackingSystemDelegates::OnXRTrackingOriginChanged.AddUObject(this, &UVRNotificationsComponent::XRTrackingOriginChanged_Handler)
26 Вызывает FXRTrackingSystemDelegates::OnXRPlayAreaChanged.AddUObject(this, &UVRNotificationsComponent::XRPlayAreaChanged_Handler)
27 Вызывает FXRTrackingSystemDelegates::OnXRInteractionProfileChanged.AddUObject(this, &UVRNotificationsComponent::XRInteractionProfileChanged_Handler)
```

<a id="sym-795965"></a>

## UVRNotificationsComponent::OnUnregister

Plugins/Runtime/XRBase/Source/XRBase/Private/VRNotificationsComponent.cpp, строка 30 · function

```
void UVRNotificationsComponent::OnUnregister()
```

AST · строки 30–44

```
32 Вызывает Super::OnUnregister()
34 Вызывает FCoreDelegates::VRHeadsetRecenter.RemoveAll(this)
35 Вызывает FCoreDelegates::VRHeadsetLost.RemoveAll(this)
36 Вызывает FCoreDelegates::VRHeadsetReconnected.RemoveAll(this)
37 Вызывает FCoreDelegates::VRHeadsetConnectCanceled.RemoveAll(this)
38 Вызывает FCoreDelegates::VRHeadsetPutOnHead.RemoveAll(this)
39 Вызывает FCoreDelegates::VRHeadsetRemovedFromHead.RemoveAll(this)
40 Вызывает FCoreDelegates::VRControllerRecentered.RemoveAll(this)
41 Вызывает FXRTrackingSystemDelegates::OnXRTrackingOriginChanged.RemoveAll(this)
42 Вызывает FXRTrackingSystemDelegates::OnXRPlayAreaChanged.RemoveAll(this)
43 Вызывает FXRTrackingSystemDelegates::OnXRInteractionProfileChanged.RemoveAll(this)
```

<a id="sym-795966"></a>

## XRAssetFunctionLibrary_Impl::AddDeviceVisualizationComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 17 · prototype

```
UPrimitiveComponent * XRAssetFunctionLibrary_Impl::AddDeviceVisualizationComponent(AActor * Target,const FXRDeviceId & XRDeviceId,bool bManualAttachment,const FTransform & RelativeTransformbool,const bool bForceSynchronous=false,const FXRComponentLoadComplete & OnLoadComplete=FXRComponentLoadComplete ())
```

[Разбор связанной реализации](symbols-0796.md#sym-795969)

<a id="sym-795967"></a>

## XRAssetFunctionLibrary_Impl::AddNamedDeviceVisualizationComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 18 · prototype

```
UPrimitiveComponent * XRAssetFunctionLibrary_Impl::AddNamedDeviceVisualizationComponent(AActor * Target,const FName SystemName,const FName DeviceName,bool bManualAttachment,const FTransform & RelativeTransform,FXRDeviceId & XRDeviceIdOut,const bool bForceSynchronous=false,const FXRComponentLoadComplete & OnLoadComplete=FXRComponentLoadComplete ())
```

[Разбор связанной реализации](symbols-0796.md#sym-795970)

<a id="sym-795968"></a>

## XRAssetFunctionLibrary_Impl::SpawnDeviceComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 19 · prototype

```
UPrimitiveComponent * XRAssetFunctionLibrary_Impl::SpawnDeviceComponent(AActor * Target,IXRSystemAssets * AssetSystem,int32 DeviceId,bool bManualAttachment,const FTransform & RelativeTransform,const bool bForceSynchronous,const FXRComponentLoadComplete & OnLoadComplete)
```

[Разбор связанной реализации](symbols-0796.md#sym-795971)

<a id="sym-795969"></a>

## XRAssetFunctionLibrary_Impl::AddDeviceVisualizationComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 22 · function

```
UPrimitiveComponent * XRAssetFunctionLibrary_Impl::AddDeviceVisualizationComponent(AActor * Target,const FXRDeviceId & XRDeviceId,bool bManualAttachment,const FTransform & RelativeTransform,const bool bForceSynchronous,const FXRComponentLoadComplete & OnLoadComplete)
```

AST · строки 22–60

```
30 Объявляет — UPrimitiveComponent* NewComponent = nullptr;
32 Если (!IsValid(Target))
34   Вызывает UE_LOGF(LogHMD, Warning, "The target actor is invalid. Therefore you're unable to add a device render component to it.")
35   Возвращает nullptr
38 Объявляет — TArray<IXRSystemAssets*> XRAssetSystems = IModularFeatures::Get().GetModularFeatureImplementations<IXRSystemAssets>(IXRSystemAssets::GetModularFeatureName());
39 Перебор — for (IXRSystemAssets* AssetSys : XRAssetSystems)
41   Если (!XRDeviceId.IsOwnedBy(AssetSys))
43     Переходит к следующей итерации — continue;
46   Записывает в NewComponent значение SpawnDeviceComponent(Target, AssetSys, XRDeviceId.DeviceId, bManualAttachment, RelativeTransform, bForceSynchronous, OnLoadComplete)
47   Если (NewComponent == nullptr)
49     Вызывает UE_LOGF(LogHMD, Warning, "The specified XR device does not have an associated render model.")
51   Выходит из ближайшего цикла или switch — break;
54 Если (NewComponent == nullptr)
56   Вызывает UE_LOGF(LogHMD, Warning, "Failed to find an active XR system with a model for the requested device.")
59 Возвращает NewComponent
```

<a id="sym-795970"></a>

## XRAssetFunctionLibrary_Impl::AddNamedDeviceVisualizationComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 62 · function

```
UPrimitiveComponent * XRAssetFunctionLibrary_Impl::AddNamedDeviceVisualizationComponent(AActor * Target,const FName SystemName,const FName DeviceName,bool bManualAttachment,const FTransform & RelativeTransform,FXRDeviceId & XRDeviceIdOut,const bool bForceSynchronous,const FXRComponentLoadComplete & OnLoadComplete)
```

AST · строки 62–99

```
72 Объявляет — UPrimitiveComponent* NewComponent = nullptr;
74 Объявляет — EControllerHand HandId = EControllerHand::Special;
75 Если (FXRMotionControllerBase::GetHandEnumForSourceName(DeviceName, HandId))
77   Объявляет — TArray<IXRSystemAssets*> XRAssetSystems = IModularFeatures::Get().GetModularFeatureImplementations<IXRSystemAssets>(IXRSystemAssets::GetModularFeatureName());
78   Перебор — for (IXRSystemAssets* AssetSys : XRAssetSystems)
80     Если (SystemName.IsNone() || AssetSys->GetSystemName() == SystemName)
82       Объявляет — const int32 DeviceId = AssetSys->GetDeviceId(HandId);
84       Записывает в NewComponent значение SpawnDeviceComponent(Target, AssetSys, DeviceId, bManualAttachment, RelativeTransform, bForceSynchronous, OnLoadComplete)
85       Если (NewComponent)
87         Записывает в XRDeviceIdOut значение FXRDeviceId(AssetSys, DeviceId)
88         Выходит из ближайшего цикла или switch — break;
94 Если (NewComponent == nullptr)
96   Вызывает UE_LOGF(LogHMD, Warning, "Failed to find an active XR system with a model for the requested device: %ls.", *DeviceName.ToString())
98 Возвращает NewComponent
```

<a id="sym-795971"></a>

## XRAssetFunctionLibrary_Impl::SpawnDeviceComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 101 · function

```
UPrimitiveComponent * XRAssetFunctionLibrary_Impl::SpawnDeviceComponent(AActor * Target,IXRSystemAssets * AssetSystem,int32 DeviceId,bool bManualAttachment,const FTransform & RelativeTransform,const bool bForceSynchronous,const FXRComponentLoadComplete & OnLoadComplete)
```

AST · строки 101–136

```
110 Если (!IsValid(Target))
112   Вызывает UE_LOGF(LogHMD, Warning, "The target actor is invalid. Therefore you're unable to add a device render component to it.")
113   Возвращает nullptr
116 Объявляет — UPrimitiveComponent* DeviceProxy = AssetSystem->CreateRenderComponent(DeviceId, Target, RF_StrongRefOnFrame, bForceSynchronous, OnLoadComplete);
117 Если (DeviceProxy)
119   Вызывает DeviceProxy->RegisterComponent()
121   Если (!bManualAttachment)
123     Объявляет — USceneComponent* RootComponent = Target->GetRootComponent();
124     Если (RootComponent == nullptr)
126       Вызывает Target->SetRootComponent(DeviceProxy)
128     Иначе
130       Вызывает DeviceProxy->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
133   Вызывает DeviceProxy->SetRelativeTransform(RelativeTransform)
135 Возвращает DeviceProxy
```

<a id="sym-795972"></a>

## UXRAssetFunctionLibrary::UXRAssetFunctionLibrary

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 141 · function

```
UXRAssetFunctionLibrary::UXRAssetFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 141–144

```
142 Инициализирует — : Super(ObjectInitializer)
143 Пустое тело функции.
```

<a id="sym-795973"></a>

## UXRAssetFunctionLibrary::AddDeviceVisualizationComponentBlocking

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 146 · function

```
UPrimitiveComponent * UXRAssetFunctionLibrary::AddDeviceVisualizationComponentBlocking(AActor * Target,const FXRDeviceId & XRDeviceId,bool bManualAttachment,const FTransform & RelativeTransform)
```

AST · строки 146–150

```
148 Объявляет — UPrimitiveComponent* NewComponent = XRAssetFunctionLibrary_Impl::AddDeviceVisualizationComponent(Target, XRDeviceId, bManualAttachment, RelativeTransform, /*bForceSynchronous =*/true);
149 Возвращает NewComponent
```

<a id="sym-795974"></a>

## UXRAssetFunctionLibrary::AddNamedDeviceVisualizationComponentBlocking

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 152 · function

```
UPrimitiveComponent * UXRAssetFunctionLibrary::AddNamedDeviceVisualizationComponentBlocking(AActor * Target,const FName SystemName,const FName DeviceName,bool bManualAttachment,const FTransform & RelativeTransform,FXRDeviceId & XRDeviceId)
```

AST · строки 152–156

```
154 Объявляет — UPrimitiveComponent* NewComponent = XRAssetFunctionLibrary_Impl::AddNamedDeviceVisualizationComponent(Target, SystemName, DeviceName, bManualAttachment, RelativeTransform, XRDeviceId, /*bForceSynchronous =*/true);
155 Возвращает NewComponent
```

<a id="sym-795975"></a>

## UAsyncTask_LoadXRDeviceVisComponent::UAsyncTask_LoadXRDeviceVisComponent

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 161 · function

```
UAsyncTask_LoadXRDeviceVisComponent::UAsyncTask_LoadXRDeviceVisComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 161–163

```
162 Инициализирует — : Super(ObjectInitializer)
163 Пустое тело функции.
```

<a id="sym-795976"></a>

## UAsyncTask_LoadXRDeviceVisComponent::AddDeviceVisualizationComponentAsync

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 165 · function

```
UAsyncTask_LoadXRDeviceVisComponent * UAsyncTask_LoadXRDeviceVisComponent::AddDeviceVisualizationComponentAsync(AActor * Target,const FXRDeviceId & XRDeviceId,bool bManualAttachment,const FTransform & RelativeTransform,UPrimitiveComponent * & NewComponent)
```

AST · строки 165–180

```
167 Объявляет — UAsyncTask_LoadXRDeviceVisComponent* NewTask = NewObject<UAsyncTask_LoadXRDeviceVisComponent>();
169 Объявляет — FXRComponentLoadComplete LoadCompleteDelegate = FXRComponentLoadComplete::CreateLambda([NewTask](UPrimitiveComponent* Component) { NewTask->LoadStatus = Component ? ELoadStatus::LoadSuccess : ELoadStatus::LoadFailure; if (NewTask->SpawnedComponent != nullptr) { NewTask->OnLoadComplete(Component != nullptr); } });
177 Записывает в NewComponent значение NewTask->SpawnedComponent = XRAssetFunctionLibrary_Impl::AddDeviceVisualizationComponent(Target, XRDeviceId, bManualAttachment, RelativeTransform, /*bForceSynchronous =*/false, LoadCompleteDelegate)
179 Возвращает NewTask
```

<a id="sym-795977"></a>

## UAsyncTask_LoadXRDeviceVisComponent::AddDeviceVisualizationComponentAsync::__anonae6041510102

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 170 · function

```
UAsyncTask_LoadXRDeviceVisComponent::AddDeviceVisualizationComponentAsync::__anonae6041510102(UPrimitiveComponent* Component)
```

Лямбда AST · строки 170–176

```
169 Захват лямбды — [NewTask]
171 Записывает в NewTask->LoadStatus значение Component ? ELoadStatus::LoadSuccess : ELoadStatus::LoadFailure
172 Если (NewTask->SpawnedComponent != nullptr)
174   Вызывает NewTask->OnLoadComplete(Component != nullptr)
```

<a id="sym-795978"></a>

## UAsyncTask_LoadXRDeviceVisComponent::AddNamedDeviceVisualizationComponentAsync

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 182 · function

```
UAsyncTask_LoadXRDeviceVisComponent * UAsyncTask_LoadXRDeviceVisComponent::AddNamedDeviceVisualizationComponentAsync(AActor * Target,const FName SystemName,const FName DeviceName,bool bManualAttachment,const FTransform & RelativeTransform,FXRDeviceId & XRDeviceId,UPrimitiveComponent * & NewComponent)
```

AST · строки 182–197

```
184 Объявляет — UAsyncTask_LoadXRDeviceVisComponent* NewTask = NewObject<UAsyncTask_LoadXRDeviceVisComponent>();
186 Объявляет — FXRComponentLoadComplete LoadCompleteDelegate = FXRComponentLoadComplete::CreateLambda([NewTask](UPrimitiveComponent* Component) { NewTask->LoadStatus = Component ? ELoadStatus::LoadSuccess : ELoadStatus::LoadFailure; if (NewTask->SpawnedComponent != nullptr) { NewTask->OnLoadComplete(Component != nullptr); } });
194 Записывает в NewComponent значение NewTask->SpawnedComponent = XRAssetFunctionLibrary_Impl::AddNamedDeviceVisualizationComponent(Target, SystemName, DeviceName, bManualAttachment, RelativeTransform, XRDeviceId, /*bForceSynchronous =*/false, LoadCompleteDelegate)
196 Возвращает NewTask
```

<a id="sym-795979"></a>

## UAsyncTask_LoadXRDeviceVisComponent::AddNamedDeviceVisualizationComponentAsync::__anonae6041510202

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 187 · function

```
UAsyncTask_LoadXRDeviceVisComponent::AddNamedDeviceVisualizationComponentAsync::__anonae6041510202(UPrimitiveComponent* Component)
```

Лямбда AST · строки 187–193

```
186 Захват лямбды — [NewTask]
188 Записывает в NewTask->LoadStatus значение Component ? ELoadStatus::LoadSuccess : ELoadStatus::LoadFailure
189 Если (NewTask->SpawnedComponent != nullptr)
191   Вызывает NewTask->OnLoadComplete(Component != nullptr)
```

<a id="sym-795980"></a>

## UAsyncTask_LoadXRDeviceVisComponent::Activate

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 199 · function

```
void UAsyncTask_LoadXRDeviceVisComponent::Activate()
```

AST · строки 199–206

```
201 Вызывает Super::Activate()
202 Если (LoadStatus != ELoadStatus::Pending || SpawnedComponent == nullptr)
204   Вызывает OnLoadComplete(LoadStatus == ELoadStatus::LoadSuccess)
```

<a id="sym-795981"></a>

## UAsyncTask_LoadXRDeviceVisComponent::OnLoadComplete

Plugins/Runtime/XRBase/Source/XRBase/Private/XRAssetFunctionLibrary.cpp, строка 208 · function

```
void UAsyncTask_LoadXRDeviceVisComponent::OnLoadComplete(bool bSuccess)
```

AST · строки 208–219

```
210 Если (bSuccess)
212   Вызывает OnModelLoaded.Broadcast(SpawnedComponent)
214 Иначе
216   Вызывает OnLoadFailure.Broadcast(SpawnedComponent)
218 Вызывает SetReadyToDestroy()
```

<a id="sym-795982"></a>

## FXRBaseModule::FXRBaseModule

Plugins/Runtime/XRBase/Source/XRBase/Private/XRBaseModule.cpp, строка 16 · function

```
FXRBaseModule::FXRBaseModule()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-795983"></a>

## FXRBaseModule::~FXRBaseModule

Plugins/Runtime/XRBase/Source/XRBase/Private/XRBaseModule.cpp, строка 20 · function

```
FXRBaseModule::~FXRBaseModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-795984"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/XRBase/Source/XRBase/Private/XRBaseModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FXRBaseModule,XRBase)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-795985"></a>

## FDisplayMappingPS::DECLARE_SHADER_TYPE

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 21 · prototype

```
FDisplayMappingPS::DECLARE_SHADER_TYPE(FDisplayMappingPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-795986"></a>

## FDisplayMappingPS::ShouldCompilePermutation

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 28 · function

```
bool FDisplayMappingPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-795987"></a>

## FDisplayMappingPS::FDisplayMappingPS

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 33 · function

```
FDisplayMappingPS::FDisplayMappingPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 33–42

```
33 Инициализирует — : FGlobalShader(Initializer)
36 Вызывает OutputDevice.Bind(Initializer.ParameterMap, TEXT("OutputDevice"))
37 Вызывает OutputGamut.Bind(Initializer.ParameterMap, TEXT("OutputGamut"))
38 Вызывает SceneTexture.Bind(Initializer.ParameterMap, TEXT("SceneTexture"))
39 Вызывает SceneSampler.Bind(Initializer.ParameterMap, TEXT("SceneSampler"))
40 Вызывает TextureToOutputGamutMatrix.Bind(Initializer.ParameterMap, TEXT("TextureToOutputGamutMatrix"))
41 Вызывает ArraySlice.Bind(Initializer.ParameterMap, TEXT("ArraySlice"))
```

<a id="sym-795988"></a>

## FDisplayMappingPS::FDisplayMappingPS

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 43 · prototype

```
FDisplayMappingPS::FDisplayMappingPS()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-795989"></a>

## FDisplayMappingPS::GamutToXYZMatrix

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 45 · function

```
FMatrix44f FDisplayMappingPS::GamutToXYZMatrix(EDisplayColorGamut ColorGamut)
```

AST · строки 45–77

```
47 Объявляет — static const FMatrix44f sRGB_2_XYZ_MAT( FVector3f( 0.4124564f, 0.3575761f, 0.1804375f), FVector3f( 0.2126729f, 0.7151522f, 0.0721750f), FVector3f( 0.0193339f, 0.1191920f, 0.9503041f), FVector3f( 0 , 0, 0) );
54 Объявляет — static const FMatrix44f Rec2020_2_XYZ_MAT( FVector3f( 0.6369736f, 0.1446172f, 0.1688585f), FVector3f( 0.2627066f, 0.6779996f, 0.0592938f), FVector3f( 0.0000000f, 0.0280728f, 1.0608437f), FVector3f( 0 , 0, 0) );
61 Объявляет — static const FMatrix44f P3D65_2_XYZ_MAT( FVector3f( 0.4865906f, 0.2656683f, 0.1981905f), FVector3f( 0.2289838f, 0.6917402f, 0.0792762f), FVector3f( 0.0000000f, 0.0451135f, 1.0438031f), FVector3f( 0 , 0, 0) );
67 Выбор ветви — switch (ColorGamut)
69   Ветка EDisplayColorGamut::sRGB_D65
69     Возвращает sRGB_2_XYZ_MAT
70   Ветка EDisplayColorGamut::Rec2020_D65
70     Возвращает Rec2020_2_XYZ_MAT
71   Ветка EDisplayColorGamut::DCIP3_D65
71     Возвращает P3D65_2_XYZ_MAT
72   Ветка default
73     Вызывает checkNoEntry()
74     Возвращает FMatrix44f::Identity
```

<a id="sym-795990"></a>

## FDisplayMappingPS::XYZToGamutMatrix

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 79 · function

```
FMatrix44f FDisplayMappingPS::XYZToGamutMatrix(EDisplayColorGamut ColorGamut)
```

AST · строки 79–112

```
81 Объявляет — static const FMatrix44f XYZ_2_sRGB_MAT( FVector3f( 3.2409699419f, -1.5373831776f, -0.4986107603f), FVector3f( -0.9692436363f, 1.8759675015f, 0.0415550574f), FVector3f( 0.0556300797f, -0.2039769589f, 1.0569715142f), FVector3f( 0 , 0, 0) );
88 Объявляет — static const FMatrix44f XYZ_2_Rec2020_MAT( FVector3f(1.7166084f, -0.3556621f, -0.2533601f), FVector3f(-0.6666829f, 1.6164776f, 0.0157685f), FVector3f(0.0176422f, -0.0427763f, 0.94222867f), FVector3f(0, 0, 0) );
95 Объявляет — static const FMatrix44f XYZ_2_P3D65_MAT( FVector3f( 2.4933963f, -0.9313459f, -0.4026945f), FVector3f( -0.8294868f, 1.7626597f, 0.0236246f), FVector3f( 0.0358507f, -0.0761827f, 0.9570140f), FVector3f( 0 , 0, 0 ) );
102 Выбор ветви — switch (ColorGamut)
104   Ветка EDisplayColorGamut::sRGB_D65
104     Возвращает XYZ_2_sRGB_MAT
105   Ветка EDisplayColorGamut::Rec2020_D65
105     Возвращает XYZ_2_Rec2020_MAT
106   Ветка EDisplayColorGamut::DCIP3_D65
106     Возвращает XYZ_2_P3D65_MAT
107   Ветка default
108     Вызывает checkNoEntry()
109     Возвращает FMatrix44f::Identity
```

<a id="sym-795991"></a>

## FDisplayMappingPS::SetParameters

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 114 · function

```
void FDisplayMappingPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,EDisplayOutputFormat DisplayOutputFormat,EDisplayColorGamut DisplayColorGamut,EDisplayColorGamut TextureColorGamut,FRHITexture * SceneTextureRHI,FRHISamplerState * SamplerStateRHI,uint32 InArraySlice=0)
```

AST · строки 114–131

```
116 Объявляет — int32 OutputDeviceValue = (int32)DisplayOutputFormat;
117 Объявляет — int32 OutputGamutValue = (int32)DisplayColorGamut;
119 Вызывает SetShaderValue(BatchedParameters, OutputDevice, OutputDeviceValue)
120 Вызывает SetShaderValue(BatchedParameters, OutputGamut, OutputGamutValue)
122 Объявляет — const FMatrix44f TextureGamutMatrixToXYZ = GamutToXYZMatrix(TextureColorGamut);
123 Объявляет — const FMatrix44f XYZToDisplayMatrix = XYZToGamutMatrix(DisplayColorGamut);
125 Объявляет — const FMatrix44f CombinedMatrix = XYZToDisplayMatrix * TextureGamutMatrixToXYZ;
127 Вызывает SetShaderValue(BatchedParameters, TextureToOutputGamutMatrix, CombinedMatrix)
128 Вызывает SetTextureParameter(BatchedParameters, SceneTexture, SceneSampler, SamplerStateRHI, SceneTextureRHI)
130 Вызывает SetShaderValue(BatchedParameters, ArraySlice, InArraySlice)
```

<a id="sym-795992"></a>

## FDisplayMappingPS::GetSourceFilename

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 133 · function

```
const TCHAR * FDisplayMappingPS::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/DisplayMappingPixelShader.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает TEXT("/Engine/Private/DisplayMappingPixelShader.usf")
```

<a id="sym-795993"></a>

## FDisplayMappingPS::GetFunctionName

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 138 · function

```
const TCHAR * FDisplayMappingPS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "DisplayMappingPS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает TEXT("DisplayMappingPS")
```

<a id="sym-795994"></a>

## FDisplayMappingPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 144 · prototype

```
FDisplayMappingPS::LAYOUT_FIELD(FShaderParameter,OutputDevice)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-795995"></a>

## FDisplayMappingPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 145 · prototype

```
FDisplayMappingPS::LAYOUT_FIELD(FShaderParameter,OutputGamut)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-795996"></a>

## FDisplayMappingPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 146 · prototype

```
FDisplayMappingPS::LAYOUT_FIELD(FShaderParameter,TextureToOutputGamutMatrix)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-795997"></a>

## FDisplayMappingPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 147 · prototype

```
FDisplayMappingPS::LAYOUT_FIELD(FShaderParameter,ArraySlice)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-795998"></a>

## FDisplayMappingPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 148 · prototype

```
FDisplayMappingPS::LAYOUT_FIELD(FShaderResourceParameter,SceneTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-795999"></a>

## FDisplayMappingPS::LAYOUT_FIELD

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 149 · prototype

```
FDisplayMappingPS::LAYOUT_FIELD(FShaderResourceParameter,SceneSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-796000"></a>

## FXRCopyTextureOptions::SetDisplayMappingOptions

Plugins/Runtime/XRBase/Source/XRBase/Private/XRCopyTexture.cpp, строка 154 · function

```
void FXRCopyTextureOptions::SetDisplayMappingOptions(IStereoRenderTargetManager * HDRManager)
```

AST · строки 154–182

```
156 Записывает в bSrcIsLinear значение false
157 Записывает в bSrcSupportsHDR значение false
158 Записывает в bDstSupportsHDR значение false
159 Записывает в SrcColorGamut значение EDisplayColorGamut::sRGB_D65
160 Записывает в DstColorGamut значение EDisplayColorGamut::sRGB_D65
161 Записывает в SrcDisplayFormat значение EDisplayOutputFormat::SDR_ExplicitGammaMapping
162 Записывает в DstDisplayFormat значение EDisplayOutputFormat::SDR_ExplicitGammaMapping
164 Объявляет — bool bHasSrcFormats = HDRManager && HDRManager->HDRGetMetaDataForStereo(SrcDisplayFormat, SrcColorGamut, bSrcSupportsHDR);
165 Вызывает HDRGetMetaData(DstDisplayFormat, DstColorGamut, bDstSupportsHDR, FVector2D(0, 0), FVector2D(0, 0), nullptr)
167 Если (bHasSrcFormats && (DstDisplayFormat != SrcDisplayFormat || DstColorGamut != SrcColorGamut || bDstSupportsHDR != bSrcSupportsHDR))
169   Записывает в bNeedsDisplayMapping значение true
174 Если (!IsMobileHDR() && IsMobilePlatform(ShaderPlatform) && IsSimulatedPlatform(ShaderPlatform))
176   Записывает в bNeedsDisplayMapping значение true
177   Записывает в DstDisplayFormat значение EDisplayOutputFormat::SDR_sRGB
178   Записывает в bSrcIsLinear значение true
181 Обновляет bNeedsDisplayMapping операцией &= с IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::ES3_1)
```

