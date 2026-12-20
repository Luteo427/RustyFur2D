# Записи 64001–65000

[По модулям](README.md) · [Предыдущий том](symbols-0064.md) · [Следующий том](symbols-0066.md)

<a id="sym-64001"></a>

## FRewindDebugger::OnPIEPaused

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 347 · prototype

```
void FRewindDebugger::OnPIEPaused(bool bSimulating)
```

[Разбор связанной реализации](symbols-0064.md#sym-63763)

<a id="sym-64002"></a>

## FRewindDebugger::OnPIEResumed

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 348 · prototype

```
void FRewindDebugger::OnPIEResumed(bool bSimulating)
```

[Разбор связанной реализации](symbols-0064.md#sym-63764)

<a id="sym-64003"></a>

## FRewindDebugger::OnPIEStopped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 349 · prototype

```
void FRewindDebugger::OnPIEStopped(bool bSimulating)
```

[Разбор связанной реализации](symbols-0064.md#sym-63767)

<a id="sym-64004"></a>

## FRewindDebugger::OnPIESingleStepped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 350 · prototype

```
void FRewindDebugger::OnPIESingleStepped(bool bSimulating)
```

[Разбор связанной реализации](symbols-0064.md#sym-63765)

<a id="sym-64005"></a>

## FRewindDebugger::OnSIESwitch

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 351 · prototype

```
void FRewindDebugger::OnSIESwitch(bool bSimulating)
```

[Разбор связанной реализации](symbols-0064.md#sym-63766)

<a id="sym-64006"></a>

## FRewindDebugger::CanUsePlaybackControls

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 353 · prototype

```
bool FRewindDebugger::CanUsePlaybackControls() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63801)

<a id="sym-64007"></a>

## FRewindDebugger::SetCurrentScrubTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 370 · prototype

```
void FRewindDebugger::SetCurrentScrubTime(double Time,EAutoScrollChange AutoScrollChange)
```

[Разбор связанной реализации](symbols-0064.md#sym-63822)

<a id="sym-64008"></a>

## FRewindDebugger::GetScrubTimeInformation

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 404 · prototype

```
void FRewindDebugger::GetScrubTimeInformation(double InDebugTime,FScrubTimeInformation & InOutTimeInformation,uint16 InRecordingIndex,const TraceServices::IAnalysisSession * AnalysisSession)
```

[Разбор связанной реализации](symbols-0064.md#sym-63823)

<a id="sym-64009"></a>

## FRewindDebuggerAnimation::FRewindDebuggerAnimation

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 27 · function

```
FRewindDebuggerAnimation::FRewindDebuggerAnimation()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-64010"></a>

## FRewindDebuggerAnimation::ClearSpawnedComponents

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 31 · function

```
void FRewindDebuggerAnimation::ClearSpawnedComponents()
```

AST · строки 31–50

```
33 Перебор — for(auto& MeshComponentInfo : SpawnedMeshComponents)
35   Если (MeshComponentInfo.Value.Actor.IsValid())
37     Если (MeshComponentInfo.Value.Component)
39       Вызывает MeshComponentInfo.Value.Component->UnregisterComponent()
40       Вызывает MeshComponentInfo.Value.Component->MarkAsGarbage()
41       Записывает в MeshComponentInfo.Value.Component значение nullptr
44     Вызывает MeshComponentInfo.Value.Actor->Destroy()
45     Записывает в MeshComponentInfo.Value.Actor значение nullptr
48 Вызывает SpawnedMeshComponents.Empty()
49 Вызывает SpawnedAnimInstances.Empty()
```

<a id="sym-64011"></a>

## FRewindDebuggerAnimation::Clear

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 52 · function

```
void FRewindDebuggerAnimation::Clear(IRewindDebugger * RewindDebugger)
```

AST · строки 52–56

```
54 Вызывает ClearSpawnedComponents()
55 Записывает в LastScrubTime значение -1
```

<a id="sym-64012"></a>

## FRewindDebuggerAnimation::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 58 · function

```
void FRewindDebuggerAnimation::Initialize()
```

AST · строки 58–65

```
60 Вызывает FEditorDelegates::ResumePIE.AddRaw(this, &FRewindDebuggerAnimation::OnPIEResumed)
61 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FRewindDebuggerAnimation::OnPIEStopped)
62 Вызывает FEditorDelegates::SingleStepPIE.AddRaw(this, &FRewindDebuggerAnimation::OnPIESingleStepped)
64 Записывает в Instance значение this
```

<a id="sym-64013"></a>

## FRewindDebuggerAnimation::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 67 · function

```
void FRewindDebuggerAnimation::Shutdown()
```

AST · строки 67–74

```
69 Вызывает FEditorDelegates::ResumePIE.RemoveAll(this)
70 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
71 Вызывает FEditorDelegates::SingleStepPIE.RemoveAll(this)
73 Записывает в Instance значение nullptr
```

<a id="sym-64014"></a>

## FRewindDebuggerAnimation::OnPIEResumed

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 76 · function

```
void FRewindDebuggerAnimation::OnPIEResumed(bool bSimulating)
```

AST · строки 76–90

```
79 Перебор — for (TTuple<uint64, FMeshComponentResetData>& MeshData : MeshComponentsToReset)
81   Если (USkeletalMeshComponent* MeshComponent = MeshData.Value.Component.Get())
83     Вызывает MeshComponent->SetRelativeTransform(MeshData.Value.RelativeTransform, false, nullptr, ETeleportType::TeleportPhysics)
84     Вызывает MeshComponent->SetForcedLOD(MeshData.Value.ForcedLod)
85     Вызывает MeshComponent->SetVisibility(MeshData.Value.bIsVisible)
89 Вызывает MeshComponentsToReset.Empty()
```

<a id="sym-64015"></a>

## FRewindDebuggerAnimation::OnPIESingleStepped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 92 · function

```
void FRewindDebuggerAnimation::OnPIESingleStepped(bool bSimulating)
```

AST · строки 92–104

```
95 Перебор — for (TTuple<uint64, FMeshComponentResetData>& MeshData : MeshComponentsToReset)
97   Если (USkeletalMeshComponent* MeshComponent = MeshData.Value.Component.Get())
99     Вызывает MeshComponent->SetRelativeTransform(MeshData.Value.RelativeTransform, false, nullptr, ETeleportType::TeleportPhysics)
103 Вызывает MeshComponentsToReset.Empty()
```

<a id="sym-64016"></a>

## FRewindDebuggerAnimation::OnPIEStopped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 107 · function

```
void FRewindDebuggerAnimation::OnPIEStopped(bool bSimulating)
```

AST · строки 107–113

```
109 Вызывает MeshComponentsToReset.Empty()
112 Записывает в LastScrubTime значение -1
```

<a id="sym-64017"></a>

## FRewindDebuggerAnimation::ApplyPoseToMesh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 116 · function

```
void FRewindDebuggerAnimation::ApplyPoseToMesh(const IAnimationProvider * AnimationProvider,const IGameplayProvider * GameplayProvider,const TraceServices::FFrame & Frame,const IAnimationProvider::SkeletalMeshPoseTimeline & TimelineData,USkeletalMeshComponent * MeshComponent,uint64 ObjectId,bool bQueueForReset,bool bApplyMesh)
```

AST · строки 116–190

```
119 Объявляет — const FSkeletalMeshPoseMessage * PoseMessage = nullptr;
122 Вызывает TimelineData.EnumerateEvents(Frame.StartTime, Frame.EndTime, [&PoseMessage](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage) { PoseMessage = &InPoseMessage; return TraceServices::EEventEnumerate::Continue; })
130 Если (PoseMessage)
132   Если (const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(PoseMessage->MeshId))
134     Если (bApplyMesh)
136       Если (const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(PoseMessage->MeshId))
138         Объявляет — USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(FSoftObjectPath(SkeletalMeshObjectInfo->PathName)).LoadSynchronous();
140         Если (SkeletalMesh == nullptr)
143           Если (SkeletalMeshInfo->SkeletonId != 0)
145             Объявляет — const FObjectInfo& SkeletonInfo = GameplayProvider->GetObjectInfo(SkeletalMeshInfo->SkeletonId);
147             Объявляет — USkeleton* Skeleton = TSoftObjectPtr<USkeleton>(FSoftObjectPath(SkeletonInfo.PathName)).LoadSynchronous();
148             Если (Skeleton)
150               Записывает в SkeletalMesh значение Skeleton->GetPreviewMesh(true)
155         Если (SkeletalMesh)
157           Вызывает MeshComponent->SetSkeletalMesh(SkeletalMesh)
162     Объявляет — FTransform ComponentWorldTransform;
163     Вызывает AnimationProvider->GetSkeletalMeshComponentSpacePose(*PoseMessage, *SkeletalMeshInfo, ComponentWorldTransform, MeshComponent->GetEditableComponentSpaceTransforms())
164     Вызывает MeshComponent->ApplyEditedComponentSpaceTransforms()
166     Вызывает GameplayProvider->GetObjectTransform(ObjectId, Frame.StartTime, Frame.EndTime, ComponentWorldTransform)
168     Если (bQueueForReset)
170       Если (MeshComponentsToReset.Find(ObjectId) == nullptr)
172         Объявляет — FMeshComponentResetData ResetData;
173         Записывает в ResetData.Component значение MeshComponent
174         Записывает в ResetData.RelativeTransform значение MeshComponent->GetRelativeTransform()
175         Записывает в ResetData.ForcedLod значение MeshComponent->GetForcedLOD()
176         Записывает в ResetData.bIsVisible значение MeshComponent->GetVisibleFlag()
177         Вызывает MeshComponentsToReset.Add(ObjectId, ResetData)
181     Вызывает MeshComponent->SetWorldTransform(ComponentWorldTransform, false, nullptr, ETeleportType::TeleportPhysics)
183     Вызывает MeshComponent->SetForcedLOD(PoseMessage->LodIndex + 1)
184     Вызывает MeshComponent->UpdateLODStatus()
185     Вызывает MeshComponent->UpdateChildTransforms(EUpdateTransformFlags::None, ETeleportType::TeleportPhysics)
186     Вызывает MeshComponent->SetVisibility(PoseMessage->bIsVisible)
187     Вызывает MeshComponent->MarkRenderStateDirty()
```

<a id="sym-64018"></a>

## FRewindDebuggerAnimation::ApplyPoseToMesh::__anon99d4e1930102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 124 · function

```
FRewindDebuggerAnimation::ApplyPoseToMesh::__anon99d4e1930102(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage)
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [&PoseMessage]
125 Записывает в PoseMessage значение &InPoseMessage
126 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64019"></a>

## FRewindDebuggerAnimation::SpawnMesh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 192 · function

```
FRewindDebuggerAnimation::FSpawnedMeshComponentInfo * FRewindDebuggerAnimation::SpawnMesh(uint64 ObjectId,const IGameplayProvider * GameplayProvider)
```

AST · строки 192–228

```
194 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
195 Вызывает check(RewindDebugger)
196 Если (UWorld* World = RewindDebugger->GetWorldToVisualize())
198   Объявляет — FSpawnedMeshComponentInfo* MeshComponentInfo = &SpawnedMeshComponents.Add(ObjectId);
200   Объявляет — FActorSpawnParameters ActorSpawnParameters;
201   Записывает в ActorSpawnParameters.bHideFromSceneOutliner значение true
202   Обновляет ActorSpawnParameters.ObjectFlags операцией |= с RF_Transient
204   Записывает в MeshComponentInfo->Actor значение World->SpawnActor<AActor>(ActorSpawnParameters)
206   Если (const FObjectInfo* ActorInfo = RewindDebugger->FindTypedOuterInfo<AActor>(GameplayProvider, ObjectId))
208     Вызывает MeshComponentInfo->Actor->SetActorLabel(FString(TEXT("RewindDebugger: ") + FString(ActorInfo->Name)))
211   Объявляет — FName ComponentName = NAME_None;
212   Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(ObjectId))
214     Записывает в ComponentName значение ObjectInfo->Name
217   Записывает в MeshComponentInfo->Component значение NewObject<USkeletalMeshComponent>(MeshComponentInfo->Actor.Get(), ComponentName)
218   Записывает в MeshComponentInfo->Component->PrimaryComponentTick.bStartWithTickEnabled значение false
219   Записывает в MeshComponentInfo->Component->PrimaryComponentTick.bCanEverTick значение false
221   Вызывает MeshComponentInfo->Actor->AddInstanceComponent(MeshComponentInfo->Component)
223   Вызывает MeshComponentInfo->Component->SetAnimationMode(EAnimationMode::AnimationCustomMode)
224   Вызывает MeshComponentInfo->Component->RegisterComponentWithWorld(World)
225   Возвращает MeshComponentInfo
227 Возвращает nullptr
```

<a id="sym-64020"></a>

## FRewindDebuggerAnimation::SpawnAnimInstance

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 230 · function

```
UAnimInstance * FRewindDebuggerAnimation::SpawnAnimInstance(uint64 ObjectId,const IGameplayProvider * GameplayProvider)
```

AST · строки 230–264

```
232 Объявляет — FSpawnedAnimInstanceInfo* AnimInstanceInfo = SpawnedAnimInstances.Find(ObjectId);
233 Если (AnimInstanceInfo)
235   Если (AnimInstanceInfo->AnimInstance.IsValid())
237     Возвращает AnimInstanceInfo->AnimInstance.Get()
241 Если (AnimInstanceInfo == nullptr)
243   Записывает в AnimInstanceInfo значение &SpawnedAnimInstances.Add(ObjectId)
246 Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(ObjectId))
248   Если (const FClassInfo* ClassInfo = GameplayProvider->FindClassInfo(ObjectInfo->ClassId))
250     Объявляет — TSoftObjectPtr<UAnimBlueprintGeneratedClass> ClassPtr = TSoftObjectPtr<UAnimBlueprintGeneratedClass>(FSoftObjectPath(FStringView(ClassInfo->PathName)));
251     Если (ClassPtr.LoadSynchronous())
253       Если (const FSpawnedMeshComponentInfo* MeshInfo = SpawnedMeshComponents.Find(ObjectInfo->GetOuterUObjectId()))
255         Записывает в AnimInstanceInfo->AnimInstance значение NewObject<UAnimInstance>(MeshInfo->Component, ClassPtr.Get())
256         Возвращает AnimInstanceInfo->AnimInstance.Get()
262 Вызывает SpawnedAnimInstances.Remove(ObjectId)
263 Возвращает nullptr
```

<a id="sym-64021"></a>

## FRewindDebuggerAnimation::GetDebugAnimInstance

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 266 · function

```
UAnimInstance * FRewindDebuggerAnimation::GetDebugAnimInstance(uint64 ObjectId)
```

AST · строки 266–273

```
268 Если (FSpawnedAnimInstanceInfo* FoundInfo = SpawnedAnimInstances.Find(ObjectId))
270   Возвращает FoundInfo->AnimInstance.Get()
272 Возвращает nullptr
```

<a id="sym-64022"></a>

## FRewindDebuggerAnimation::Update

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 276 · function

```
void FRewindDebuggerAnimation::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 276–644

```
278 Вызывает check(RewindDebugger)
280 Если (RewindDebugger->IsPIESimulating() || RewindDebugger->GetRecordingDuration() == 0.0)
282   Завершает вызов без значения
285 Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
287   Объявляет — const double CurrentTraceTime = RewindDebugger->CurrentTraceTime();
288   Если (CurrentTraceTime != LastScrubTime)
290     Объявляет — bool bFrameFound;
291     Объявляет — TraceServices::FFrame Frame;
293     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
294     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session);
295     Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentTraceTime, Frame)
298     Если (bFrameFound)
300       Объявляет — const IAnimationProvider* AnimationProvider = Session->ReadProvider<IAnimationProvider>("AnimationProvider");
301       Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
303       Если (AnimationProvider && GameplayProvider)
305         Объявляет — const TArray<TSharedPtr<FDebugObjectInfo>>& DebuggedObjects = RewindDebugger->GetDebuggedObjects();
306         Объявляет — bool bSearchForActor = !TargetActorIdForMesh.IsSet() || !DebuggedObjects.ContainsByPredicate( [Id = TargetActorIdForMesh](const TSharedPtr<FDebugObjectInfo>& ObjectInfo) { return ObjectInfo->Id == Id; });
311         Объявляет — bool bNewActor = false;
312         Вызывает TargetActorPosition.Reset()
319         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::Tick_UpdatePoses)
321         Объявляет — const bool ResetOrSpawnMeshes = !RewindDebugger->IsPIESimulating() && RewindDebugger->GetAnalysisSession() != nullptr;
323         Объявляет — TraceServices::FProviderReadScopeLock AnimProviderReadScope(*AnimationProvider);
324         Объявляет — TraceServices::FProviderReadScopeLock GameProviderReadScope(*GameplayProvider);
325         Вызывает AnimationProvider->EnumerateSkeletalMeshPoseTimelines( [this, ResetOrSpawnMeshes, RewindDebugger, &Frame, AnimationProvider, GameplayProvider, &bSearchForActor, &DebuggedObjects, &bNewActor](uint64 ObjectId, const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData) { if (bSearchForActor) { // until we have actor transforms traced out, the first (from a non-server) skeletal mesh component transform on the target actor be used as the actor position if (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(ObjectId)) { if (WorldInfo->NetMode != FWorldInfo::ENetMode::DedicatedServer) { if (const FObjectInfo* ActorInfo = RewindDebugger->FindTypedOuterInfo<AActor>(GameplayProvider, ObjectId)) { if (DebuggedObjects.ContainsByPredicate([Id = ActorInfo->GetId()](const TSharedPtr<FDebugObjectInfo>& ObjectInfo) { return ObjectInfo->Id == Id; })) { bSearchForActor = false; bNewActor = true; TargetActorIdForMesh = ActorInfo->GetId(); TargetActorMeshId = RewindDebugger::FObjectId{ ObjectId }; } } } } } USkeletalMeshComponent* MeshComponent = nullptr; bool bQueueForReset = false; bool bLoadMesh = false; #if OBJECT_TRACE_ENABLED if (ResetOrSpawnMeshes) { if(UObject* ObjectInstance = FObjectTrace::GetObjectFromId(ObjectId)) { MeshComponent = Cast<USkeletalMeshComponent>(ObjectInstance); if (MeshComponent) { bQueueForReset = true; } } } #endif // OBJECT_TRACE_ENABLED if (MeshComponent == nullptr) { // display pose on a spawned mesh component FSpawnedMeshComponentInfo* MeshComponentInfo = SpawnedMeshComponents.Find(ObjectId); if (MeshComponentInfo) { if (!MeshComponentInfo->Actor.IsValid()) { // if the actor has been deleted, clear cached data and create it again SpawnedMeshComponents.Remove(ObjectId); MeshComponentInfo = nullptr; } } if (MeshComponentInfo == nullptr) { if (ResetOrSpawnMeshes) { if (const FWorldInfo* ObjectWorldInfo = GameplayProvider->FindWorldInfoFromObject(ObjectId)) { if (RewindDebugger->ShouldDisplayWorld(ObjectWorldInfo->Id)) { MeshComponentInfo = SpawnMesh(ObjectId, GameplayProvider); } } } bLoadMesh = true; LastScrubTime = -1; } if (MeshComponentInfo) { MeshComponent = MeshComponentInfo->Component; } } if (MeshComponent) { ApplyPoseToMesh(AnimationProvider, GameplayProvider, Frame, TimelineData, MeshComponent, ObjectId, bQueueForReset, bLoadMesh); } } )
413         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerAnimation::UpdateActorPosition)
416         Если (!bNewActor)
418           Объявляет — TraceServices::FProviderReadScopeLock AnimProviderReadScope(*AnimationProvider);
419           Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(TargetActorMeshId.GetMainId(), [this, &Frame, bNewActor](const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData, bool bHasCurves) { const FSkeletalMeshPoseMessage* PoseMessage = nullptr; // Get last pose in frame TimelineData.EnumerateEvents(Frame.StartTime, Frame.EndTime, [&PoseMessage](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage) { PoseMessage = &InPoseMessage; return TraceServices::EEventEnumerate::Continue; }); // Update position based on pose if (PoseMessage) { TargetActorPosition = PoseMessage->ComponentToWorld.GetTranslation(); } })
439         Вызывает RewindDebugger->SetRootObjectPosition(TargetActorPosition)
443         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::Tick_AnimBlueprintsDebug)
449         Объявляет — TraceServices::FProviderReadScopeLock AnimProviderReadScope(*AnimationProvider);
450         Объявляет — TraceServices::FProviderReadScopeLock GameProviderReadScope(*GameplayProvider);
451         Вызывает AnimationProvider->EnumerateAnimGraphTimelines([this, &Frame, AnimationProvider, GameplayProvider](uint64 ObjectId, const IAnimationProvider::AnimGraphTimeline& AnimGraphTimeline) { UAnimInstance* AnimInstance = nullptr; #if OBJECT_TRACE_ENABLED if(UObject* ObjectInstance = FObjectTrace::GetObjectFromId(ObjectId)) { AnimInstance = Cast<UAnimInstance>(ObjectInstance); } #endif if (AnimInstance == nullptr) { AnimInstance = SpawnAnimInstance(ObjectId, GameplayProvider); } if (AnimInstance) { if(UAnimBlueprintGeneratedClass* InstanceClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass())) { if(UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass->ClassGeneratedBy)) { // for child Animation Blueprints, we actually want to debug the root blueprint (since the child doesn't contain any anim graphs)
										if (UAnimBlueprint* RootAnimBP = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint))
										{
											if (UAnimBlueprintGeneratedClass* RootInstanceClass = Cast<UAnimBlueprintGeneratedClass>(RootAnimBP->GeneratedClass))
											{
												AnimBlueprint = RootAnimBP;
												InstanceClass = RootInstanceClass;
											}
										}

										if(AnimBlueprint->IsObjectBeingDebugged(AnimInstance))
										{
											TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::Tick_UpdateBlueprintDebug);
											// update debug info for attached Animation Blueprint editors
											const int32 NodeCount = InstanceClass->GetAnimNodeProperties().Num();
					
											FAnimBlueprintDebugData& DebugData = InstanceClass->GetAnimBlueprintDebugData();
											{
												TRACE_CPUPROFILER_EVENT_SCOPE(ResetNodeVisitStates);
												DebugData.ResetNodeVisitSites();
											}
											
											// Anim node values can come from all phases
											AnimationProvider->ReadAnimNodeValuesTimeline(ObjectId, [&Frame,AnimationProvider, &DebugData](const IAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline)
											{
												TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphNodeValues);
												InNodeValuesTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage)
												{
													// don't send "Name" Node value for display in the graph if (FPlatformString::Strcmp(InMessage.Key, TEXT("Name")) != 0) { FText Text = AnimationProvider->FormatNodeKeyValue(InMessage); DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString()); } return TraceServices::EEventEnumerate::Continue; }); }); DebugData.DisableAllPoseWatches(); AnimGraphTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [ObjectId, AnimationProvider, GameplayProvider, &DebugData, NodeCount](double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphTimelineEvent); // Basic verification - check node count is the same // @TODO: could add some form of node hash/CRC to the class to improve this if(InMessage.NodeCount == NodeCount) { // Check for an update phase (which contains weights) if(InMessage.Phase == EAnimGraphPhase::Update) { AnimationProvider->ReadAnimNodesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, &DebugData](const IAnimationProvider::AnimNodesTimeline& InNodesTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugNodeVisits); InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadStateMachinesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, &DebugData](const IAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugStateMachine); InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSequencePlayersTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const IAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugSequencePlayers); InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimBlendSpacePlayersTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const IAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphBlendSpaces); InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSyncTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAnimSync); InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; }); }); } // Some traces come from both update and evaluate phases if(InMessage.Phase == EAnimGraphPhase::Update || InMessage.Phase == EAnimGraphPhase::Evaluate) { AnimationProvider->ReadAnimAttributesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAttributes); InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadPoseWatchTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline) { InPoseWatchTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { for (FAnimNodePoseWatch& PoseWatch : DebugData.AnimNodePoseWatch) { if (PoseWatch.NodeID == InMessage.PoseWatchId) { TArray<FBoneIndexType> RequiredBones; TArray<FTransform> BoneTransforms; AnimationProvider->GetPoseWatchData(InMessage, BoneTransforms, RequiredBones); PoseWatch.SetPose(RequiredBones, BoneTransforms); PoseWatch.SetWorldTransform(InMessage.WorldTransform); PoseWatch.PoseWatch->SetIsNodeEnabled(true); break; } } return TraceServices::EEventEnumerate::Continue; }); }); } } return TraceServices::EEventEnumerate::Continue; }); } } } } return TraceServices::EEventEnumerate::Continue; })
641     Записывает в LastScrubTime значение CurrentTraceTime
```

<a id="sym-64023"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 308 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930202(const TSharedPtr<FDebugObjectInfo>& ObjectInfo)
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [Id = TargetActorIdForMesh]
309 Возвращает ObjectInfo->Id == Id
```

<a id="sym-64024"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 327 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930302(uint64 ObjectId, const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData)
```

Лямбда AST · строки 327–408

```
326 Захват лямбды — [this, ResetOrSpawnMeshes, RewindDebugger, &Frame, AnimationProvider, GameplayProvider, &bSearchForActor, &DebuggedObjects, &bNewActor]
328 Если (bSearchForActor)
331   Если (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(ObjectId))
333     Если (WorldInfo->NetMode != FWorldInfo::ENetMode::DedicatedServer)
335       Если (const FObjectInfo* ActorInfo = RewindDebugger->FindTypedOuterInfo<AActor>(GameplayProvider, ObjectId))
337         Если (DebuggedObjects.ContainsByPredicate([Id = ActorInfo->GetId()](const TSharedPtr<FDebugObjectInfo>& ObjectInfo) { return ObjectInfo->Id == Id; }))
342           Записывает в bSearchForActor значение false
343           Записывает в bNewActor значение true
344           Записывает в TargetActorIdForMesh значение ActorInfo->GetId()
345           Записывает в TargetActorMeshId значение RewindDebugger::FObjectId{ ObjectId }
352 Объявляет — USkeletalMeshComponent* MeshComponent = nullptr;
353 Объявляет — bool bQueueForReset = false;
354 Объявляет — bool bLoadMesh = false;
355 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
356   Если (ResetOrSpawnMeshes)
358     Если (UObject* ObjectInstance = FObjectTrace::GetObjectFromId(ObjectId))
360       Записывает в MeshComponent значение Cast<USkeletalMeshComponent>(ObjectInstance)
361       Если (MeshComponent)
363         Записывает в bQueueForReset значение true
368 Если (MeshComponent == nullptr)
371   Объявляет — FSpawnedMeshComponentInfo* MeshComponentInfo = SpawnedMeshComponents.Find(ObjectId);
372   Если (MeshComponentInfo)
374     Если (!MeshComponentInfo->Actor.IsValid())
377       Вызывает SpawnedMeshComponents.Remove(ObjectId)
378       Записывает в MeshComponentInfo значение nullptr
382   Если (MeshComponentInfo == nullptr)
384     Если (ResetOrSpawnMeshes)
386       Если (const FWorldInfo* ObjectWorldInfo = GameplayProvider->FindWorldInfoFromObject(ObjectId))
388         Если (RewindDebugger->ShouldDisplayWorld(ObjectWorldInfo->Id))
390           Записывает в MeshComponentInfo значение SpawnMesh(ObjectId, GameplayProvider)
394     Записывает в bLoadMesh значение true
395     Записывает в LastScrubTime значение -1
398   Если (MeshComponentInfo)
400     Записывает в MeshComponent значение MeshComponentInfo->Component
404 Если (MeshComponent)
406   Вызывает ApplyPoseToMesh(AnimationProvider, GameplayProvider, Frame, TimelineData, MeshComponent, ObjectId, bQueueForReset, bLoadMesh)
```

<a id="sym-64025"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930302::__anon99d4e1930402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 338 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930302::__anon99d4e1930402(const TSharedPtr<FDebugObjectInfo>& ObjectInfo)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [Id = ActorInfo->GetId()]
339 Возвращает ObjectInfo->Id == Id
```

<a id="sym-64026"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 420 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930502(const IAnimationProvider::SkeletalMeshPoseTimeline& TimelineData, bool bHasCurves)
```

Лямбда AST · строки 420–436

```
419 Захват лямбды — [this, &Frame, bNewActor]
421 Объявляет — const FSkeletalMeshPoseMessage* PoseMessage = nullptr;
424 Вызывает TimelineData.EnumerateEvents(Frame.StartTime, Frame.EndTime, [&PoseMessage](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage) { PoseMessage = &InPoseMessage; return TraceServices::EEventEnumerate::Continue; })
432 Если (PoseMessage)
434   Записывает в TargetActorPosition значение PoseMessage->ComponentToWorld.GetTranslation()
```

<a id="sym-64027"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930502::__anon99d4e1930602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 426 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930502::__anon99d4e1930602(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InPoseMessage)
```

Лямбда AST · строки 426–429

```
425 Захват лямбды — [&PoseMessage]
427 Записывает в PoseMessage значение &InPoseMessage
428 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64028"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 452 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702(uint64 ObjectId, const IAnimationProvider::AnimGraphTimeline& AnimGraphTimeline)
```

Лямбда AST · строки 452–637

```
451 Захват лямбды — [this, &Frame, AnimationProvider, GameplayProvider]
453 Объявляет — UAnimInstance* AnimInstance = nullptr;
454 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
455   Если (UObject* ObjectInstance = FObjectTrace::GetObjectFromId(ObjectId))
457     Записывает в AnimInstance значение Cast<UAnimInstance>(ObjectInstance)
460 Если (AnimInstance == nullptr)
462   Записывает в AnimInstance значение SpawnAnimInstance(ObjectId, GameplayProvider)
465 Если (AnimInstance)
467   Если (UAnimBlueprintGeneratedClass* InstanceClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()))
469     Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass->ClassGeneratedBy))
472       Если (UAnimBlueprint* RootAnimBP = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint))
474         Если (UAnimBlueprintGeneratedClass* RootInstanceClass = Cast<UAnimBlueprintGeneratedClass>(RootAnimBP->GeneratedClass))
476           Записывает в AnimBlueprint значение RootAnimBP
477           Записывает в InstanceClass значение RootInstanceClass
481       Если (AnimBlueprint->IsObjectBeingDebugged(AnimInstance))
483         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::Tick_UpdateBlueprintDebug)
485         Объявляет — const int32 NodeCount = InstanceClass->GetAnimNodeProperties().Num();
487         Объявляет — FAnimBlueprintDebugData& DebugData = InstanceClass->GetAnimBlueprintDebugData();
489         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResetNodeVisitStates)
490         Вызывает DebugData.ResetNodeVisitSites()
494         Вызывает AnimationProvider->ReadAnimNodeValuesTimeline(ObjectId, [&Frame,AnimationProvider, &DebugData](const IAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphNodeValues); InNodeValuesTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { // don't send "Name" Node value for display in the graph if (FPlatformString::Strcmp(InMessage.Key, TEXT("Name")) != 0) { FText Text = AnimationProvider->FormatNodeKeyValue(InMessage); DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString()); } return TraceServices::EEventEnumerate::Continue; }); })
509         Вызывает DebugData.DisableAllPoseWatches()
511         Вызывает AnimGraphTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [ObjectId, AnimationProvider, GameplayProvider, &DebugData, NodeCount](double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphTimelineEvent); // Basic verification - check node count is the same // @TODO: could add some form of node hash/CRC to the class to improve this if(InMessage.NodeCount == NodeCount) { // Check for an update phase (which contains weights) if(InMessage.Phase == EAnimGraphPhase::Update) { AnimationProvider->ReadAnimNodesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, &DebugData](const IAnimationProvider::AnimNodesTimeline& InNodesTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugNodeVisits); InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadStateMachinesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, &DebugData](const IAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugStateMachine); InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSequencePlayersTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const IAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugSequencePlayers); InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimBlendSpacePlayersTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const IAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphBlendSpaces); InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadAnimSyncTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAnimSync); InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; }); }); } // Some traces come from both update and evaluate phases if(InMessage.Phase == EAnimGraphPhase::Update || InMessage.Phase == EAnimGraphPhase::Evaluate) { AnimationProvider->ReadAnimAttributesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAttributes); InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; }); }); AnimationProvider->ReadPoseWatchTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline) { InPoseWatchTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { for (FAnimNodePoseWatch& PoseWatch : DebugData.AnimNodePoseWatch) { if (PoseWatch.NodeID == InMessage.PoseWatchId) { TArray<FBoneIndexType> RequiredBones; TArray<FTransform> BoneTransforms; AnimationProvider->GetPoseWatchData(InMessage, BoneTransforms, RequiredBones); PoseWatch.SetPose(RequiredBones, BoneTransforms); PoseWatch.SetWorldTransform(InMessage.WorldTransform); PoseWatch.PoseWatch->SetIsNodeEnabled(true); break; } } return TraceServices::EEventEnumerate::Continue; }); }); } } return TraceServices::EEventEnumerate::Continue; })
636 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64029"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 495 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930802(const IAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline)
```

Лямбда AST · строки 495–507

```
494 Захват лямбды — [&Frame,AnimationProvider, &DebugData]
496 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphNodeValues)
497 Вызывает InNodeValuesTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { // don't send "Name" Node value for display in the graph if (FPlatformString::Strcmp(InMessage.Key, TEXT("Name")) != 0) { FText Text = AnimationProvider->FormatNodeKeyValue(InMessage); DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString()); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64030"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930802::__anon99d4e1930902

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 498 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930802::__anon99d4e1930902(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage)
```

Лямбда AST · строки 498–506

```
497 Захват лямбды — [AnimationProvider, &DebugData]
500 Если (FPlatformString::Strcmp(InMessage.Key, TEXT("Name")) != 0)
502   Объявляет — FText Text = AnimationProvider->FormatNodeKeyValue(InMessage);
503   Вызывает DebugData.RecordNodeValue(InMessage.NodeId, Text.ToString())
505 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64031"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 512 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02(double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage)
```

Лямбда AST · строки 512–631

```
511 Захват лямбды — [ObjectId, AnimationProvider, GameplayProvider, &DebugData, NodeCount]
513 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphTimelineEvent)
517 Если (InMessage.NodeCount == NodeCount)
520   Если (InMessage.Phase == EAnimGraphPhase::Update)
522     Вызывает AnimationProvider->ReadAnimNodesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, &DebugData](const IAnimationProvider::AnimNodesTimeline& InNodesTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugNodeVisits); InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; }); })
532     Вызывает AnimationProvider->ReadStateMachinesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, &DebugData](const IAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugStateMachine); InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; }); })
542     Вызывает AnimationProvider->ReadAnimSequencePlayersTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const IAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugSequencePlayers); InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; }); })
552     Вызывает AnimationProvider->ReadAnimBlendSpacePlayersTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData](const IAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphBlendSpaces); InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; }); })
569     Вызывает AnimationProvider->ReadAnimSyncTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAnimSync); InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; }); })
586   Если (InMessage.Phase == EAnimGraphPhase::Update || InMessage.Phase == EAnimGraphPhase::Evaluate)
588     Вызывает AnimationProvider->ReadAnimAttributesTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline) { TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAttributes); InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; }); })
604     Вызывает AnimationProvider->ReadPoseWatchTimeline(ObjectId, [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData](const IAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline) { InPoseWatchTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { for (FAnimNodePoseWatch& PoseWatch : DebugData.AnimNodePoseWatch) { if (PoseWatch.NodeID == InMessage.PoseWatchId) { TArray<FBoneIndexType> RequiredBones; TArray<FTransform> BoneTransforms; AnimationProvider->GetPoseWatchData(InMessage, BoneTransforms, RequiredBones); PoseWatch.SetPose(RequiredBones, BoneTransforms); PoseWatch.SetWorldTransform(InMessage.WorldTransform); PoseWatch.PoseWatch->SetIsNodeEnabled(true); break; } } return TraceServices::EEventEnumerate::Continue; }); })
630 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64032"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930b02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 523 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930b02(const IAnimationProvider::AnimNodesTimeline& InNodesTimeline)
```

Лямбда AST · строки 523–530

```
522 Захват лямбды — [InGraphStartTime, InGraphEndTime, &DebugData]
524 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugNodeVisits)
525 Вызывает InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64033"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930b02::__anon99d4e1930c02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 526 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930b02::__anon99d4e1930c02(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage)
```

Лямбда AST · строки 526–529

```
525 Захват лямбды — [&DebugData]
527 Вызывает DebugData.RecordNodeVisit(InMessage.NodeId, InMessage.PreviousNodeId, InMessage.Weight)
528 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64034"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930d02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 533 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930d02(const IAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline)
```

Лямбда AST · строки 533–540

```
532 Захват лямбды — [InGraphStartTime, InGraphEndTime, &DebugData]
534 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugStateMachine)
535 Вызывает InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) { DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64035"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930d02::__anon99d4e1930e02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 536 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930d02::__anon99d4e1930e02(double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage)
```

Лямбда AST · строки 536–539

```
535 Захват лямбды — [&DebugData]
537 Вызывает DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime)
538 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64036"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930f02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 543 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930f02(const IAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline)
```

Лямбда AST · строки 543–550

```
542 Захват лямбды — [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData]
544 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphDebugSequencePlayers)
545 Вызывает InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [&DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) { DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64037"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930f02::__anon99d4e1931002

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 546 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1930f02::__anon99d4e1931002(double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage)
```

Лямбда AST · строки 546–549

```
545 Захват лямбды — [&DebugData]
547 Вызывает DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCounter)
548 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64038"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 553 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931102(const IAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline)
```

Лямбда AST · строки 553–567

```
552 Захват лямбды — [InGraphStartTime, InGraphEndTime, GameplayProvider, &DebugData]
554 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphBlendSpaces)
555 Вызывает InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) { UBlendSpace* BlendSpace = nullptr; const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); if(BlendSpaceInfo) { BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); } DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ)); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64039"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931102::__anon99d4e1931202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 556 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931102::__anon99d4e1931202(double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage)
```

Лямбда AST · строки 556–566

```
555 Захват лямбды — [GameplayProvider, &DebugData]
557 Объявляет — UBlendSpace* BlendSpace = nullptr;
558 Объявляет — const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId);
559 Если (BlendSpaceInfo)
561   Записывает в BlendSpace значение TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous()
564 Вызывает DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, FVector(InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ), FVector(InMessage.FilteredPositionX, InMessage.FilteredPositionY, InMessage.FilteredPositionZ))
565 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64040"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 570 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931302(const IAnimationProvider::AnimSyncTimeline& InAnimSyncTimeline)
```

Лямбда AST · строки 570–582

```
569 Захват лямбды — [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData]
571 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAnimSync)
572 Вызывает InAnimSyncTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage) { const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId); if(GroupName) { DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName)); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64041"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931302::__anon99d4e1931402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 573 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931302::__anon99d4e1931402(double InStartTime, double InEndTime, uint32 InDepth, const FAnimSyncMessage& InMessage)
```

Лямбда AST · строки 573–581

```
572 Захват лямбды — [AnimationProvider, &DebugData]
574 Объявляет — const TCHAR* GroupName = AnimationProvider->GetName(InMessage.GroupNameId);
575 Если (GroupName)
577   Вызывает DebugData.RecordNodeSync(InMessage.SourceNodeId, FName(GroupName))
580 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64042"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 589 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931502(const IAnimationProvider::AnimAttributeTimeline& InAnimAttributeTimeline)
```

Лямбда AST · строки 589–601

```
588 Захват лямбды — [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData]
590 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimGraphAttributes)
591 Вызывает InAnimAttributeTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage) { const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId); if(AttributeName) { DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName)); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64043"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931502::__anon99d4e1931602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 592 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931502::__anon99d4e1931602(double InStartTime, double InEndTime, uint32 InDepth, const FAnimAttributeMessage& InMessage)
```

Лямбда AST · строки 592–600

```
591 Захват лямбды — [AnimationProvider, &DebugData]
593 Объявляет — const TCHAR* AttributeName = AnimationProvider->GetName(InMessage.AttributeNameId);
594 Если (AttributeName)
596   Вызывает DebugData.RecordNodeAttribute(InMessage.TargetNodeId, InMessage.SourceNodeId, FName(AttributeName))
599 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64044"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 605 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931702(const IAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline)
```

Лямбда AST · строки 605–625

```
604 Захват лямбды — [InGraphStartTime, InGraphEndTime, AnimationProvider, &DebugData]
606 Вызывает InPoseWatchTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [AnimationProvider, &DebugData](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { for (FAnimNodePoseWatch& PoseWatch : DebugData.AnimNodePoseWatch) { if (PoseWatch.NodeID == InMessage.PoseWatchId) { TArray<FBoneIndexType> RequiredBones; TArray<FTransform> BoneTransforms; AnimationProvider->GetPoseWatchData(InMessage, BoneTransforms, RequiredBones); PoseWatch.SetPose(RequiredBones, BoneTransforms); PoseWatch.SetWorldTransform(InMessage.WorldTransform); PoseWatch.PoseWatch->SetIsNodeEnabled(true); break; } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64045"></a>

## FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931702::__anon99d4e1931802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.cpp, строка 607 · function

```
FRewindDebuggerAnimation::Update::__anon99d4e1930702::__anon99d4e1930a02::__anon99d4e1931702::__anon99d4e1931802(double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage)
```

Лямбда AST · строки 607–624

```
606 Захват лямбды — [AnimationProvider, &DebugData]
608 Перебор — for (FAnimNodePoseWatch& PoseWatch : DebugData.AnimNodePoseWatch)
610   Если (PoseWatch.NodeID == InMessage.PoseWatchId)
612     Объявляет — TArray<FBoneIndexType> RequiredBones;
613     Объявляет — TArray<FTransform> BoneTransforms;
614     Вызывает AnimationProvider->GetPoseWatchData(InMessage, BoneTransforms, RequiredBones)
616     Вызывает PoseWatch.SetPose(RequiredBones, BoneTransforms)
617     Вызывает PoseWatch.SetWorldTransform(InMessage.WorldTransform)
619     Вызывает PoseWatch.PoseWatch->SetIsNodeEnabled(true)
620     Выходит из ближайшего цикла или switch — break;
623 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64046"></a>

## FRewindDebuggerAnimation::FRewindDebuggerAnimation

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 26 · prototype

```
FRewindDebuggerAnimation::FRewindDebuggerAnimation()
```

[Разбор связанной реализации](symbols-0065.md#sym-64009)

<a id="sym-64047"></a>

## FRewindDebuggerAnimation::~FRewindDebuggerAnimation

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 27 · prototype

```
FRewindDebuggerAnimation::~FRewindDebuggerAnimation()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-64048"></a>

## FRewindDebuggerAnimation::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 28 · prototype

```
void FRewindDebuggerAnimation::Initialize()
```

[Разбор связанной реализации](symbols-0065.md#sym-64012)

<a id="sym-64049"></a>

## FRewindDebuggerAnimation::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 29 · prototype

```
void FRewindDebuggerAnimation::Shutdown()
```

[Разбор связанной реализации](symbols-0065.md#sym-64013)

<a id="sym-64050"></a>

## FRewindDebuggerAnimation::Update

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 31 · prototype

```
void FRewindDebuggerAnimation::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0065.md#sym-64022)

<a id="sym-64051"></a>

## FRewindDebuggerAnimation::Clear

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 32 · prototype

```
void FRewindDebuggerAnimation::Clear(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0065.md#sym-64011)

<a id="sym-64052"></a>

## FRewindDebuggerAnimation::GetName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 33 · function

```
FString FRewindDebuggerAnimation::GetName()
```

Возвращает результат TEXT с аргументами "RewindDebuggerAnimation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("RewindDebuggerAnimation")
```

<a id="sym-64053"></a>

## FRewindDebuggerAnimation::OnPIEResumed

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 35 · prototype

```
void FRewindDebuggerAnimation::OnPIEResumed(bool bSimulating)
```

[Разбор связанной реализации](symbols-0065.md#sym-64014)

<a id="sym-64054"></a>

## FRewindDebuggerAnimation::OnPIEStopped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 36 · prototype

```
void FRewindDebuggerAnimation::OnPIEStopped(bool bSimulating)
```

[Разбор связанной реализации](symbols-0065.md#sym-64016)

<a id="sym-64055"></a>

## FRewindDebuggerAnimation::OnPIESingleStepped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 37 · prototype

```
void FRewindDebuggerAnimation::OnPIESingleStepped(bool bSimulating)
```

[Разбор связанной реализации](symbols-0065.md#sym-64015)

<a id="sym-64056"></a>

## FRewindDebuggerAnimation::GetDebugAnimInstance

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 39 · prototype

```
UAnimInstance * FRewindDebuggerAnimation::GetDebugAnimInstance(uint64 ObjectId)
```

[Разбор связанной реализации](symbols-0065.md#sym-64021)

<a id="sym-64057"></a>

## FRewindDebuggerAnimation::GetInstance

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 41 · function

```
FRewindDebuggerAnimation * FRewindDebuggerAnimation::GetInstance()
```

AST · строки 41–41

```
41 Возвращает Instance
```

<a id="sym-64058"></a>

## FRewindDebuggerAnimation::ClearSpawnedComponents

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 43 · prototype

```
void FRewindDebuggerAnimation::ClearSpawnedComponents()
```

[Разбор связанной реализации](symbols-0065.md#sym-64010)

<a id="sym-64059"></a>

## FRewindDebuggerAnimation::ApplyPoseToMesh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 44 · prototype

```
void FRewindDebuggerAnimation::ApplyPoseToMesh(const class IAnimationProvider * AnimationProvider,const IGameplayProvider * GameplayProvider,const TraceServices::FFrame & Frame,const IAnimationProvider::SkeletalMeshPoseTimeline & TimelineData,USkeletalMeshComponent * MeshComponent,uint64 ObjectId,bool bQueueForReset,bool bApplyMesh)
```

[Разбор связанной реализации](symbols-0065.md#sym-64017)

<a id="sym-64060"></a>

## FRewindDebuggerAnimation::SpawnMesh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 73 · prototype

```
FSpawnedMeshComponentInfo * FRewindDebuggerAnimation::SpawnMesh(uint64 ObjectId,const IGameplayProvider * GameplayProvider)
```

[Разбор связанной реализации](symbols-0065.md#sym-64019)

<a id="sym-64061"></a>

## FRewindDebuggerAnimation::SpawnAnimInstance

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerAnimation.h, строка 74 · prototype

```
UAnimInstance * FRewindDebuggerAnimation::SpawnAnimInstance(uint64 ObjectId,const IGameplayProvider * GameplayProvider)
```

[Разбор связанной реализации](symbols-0065.md#sym-64020)

<a id="sym-64062"></a>

## FRewindDebuggerCamera::FRewindDebuggerCamera

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 21 · function

```
FRewindDebuggerCamera::FRewindDebuggerCamera()
```

AST · строки 21–25

```
22 Инициализирует — : bLastPositionValid(false) , LastPosition()
24 Пустое тело функции.
```

<a id="sym-64063"></a>

## FRewindDebuggerCamera::~FRewindDebuggerCamera

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 27 · function

```
FRewindDebuggerCamera::~FRewindDebuggerCamera()
```

AST · строки 27–36

```
29 Если (UToolMenus* Menus = UToolMenus::Get())
31   Если (UToolMenu* Menu = Menus->FindMenu(FRewindDebuggerModule::MainToolBarName))
33     Вызывает Menu->RemoveSection("CameraControls")
```

<a id="sym-64064"></a>

## FRewindDebuggerCamera::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 38 · function

```
void FRewindDebuggerCamera::Initialize()
```

AST · строки 38–51

```
40 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->ExtendMenu(FRewindDebuggerModule::MainToolBarName);
41 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("CameraControls", FText::GetEmpty(), FToolMenuInsert("CategoriesControls", EToolMenuInsertType::Before));
43 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton( "CameraMode", FUIAction(), FNewToolMenuDelegate::CreateRaw(this, &FRewindDebuggerCamera::MakeCameraModeMenu), TAttribute<FText>(), LOCTEXT("CameraModeTooltip", "Choose how the viewport camera behaves during playback"), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.Camera") ))
```

<a id="sym-64065"></a>

## FRewindDebuggerCamera::MakeCameraModeMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 53 · function

```
void FRewindDebuggerCamera::MakeCameraModeMenu(UToolMenu * InMenu)
```

AST · строки 53–104

```
55 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("CameraMode", LOCTEXT("CameraModeLabel", "Camera Mode"));
57 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry("CameraModeDisabled", LOCTEXT("Camera Mode Disabled", "Disabled"), LOCTEXT("CameraModeDisabledTooltip", "Camera moves freely, no automatic tracking"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRewindDebuggerCamera::SetCameraMode, ERewindDebuggerCameraMode::Disabled), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this] { return CameraMode() == ERewindDebuggerCameraMode::Disabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) ), EUserInterfaceActionType::Check ))
73 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry("CameraModeFollow", LOCTEXT("Camera Mode Follow", "Follow Target Actor"), LOCTEXT("CameraModeFollowTooltip", "Camera offset stays fixed relative to the selected actor as it moves through the recording"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRewindDebuggerCamera::SetCameraMode, ERewindDebuggerCameraMode::FollowTargetActor), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this] { return CameraMode() == ERewindDebuggerCameraMode::FollowTargetActor ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) ), EUserInterfaceActionType::Check ))
89 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry("CameraModeReplay", LOCTEXT("Camera Mode Recorded", "Replay Recorded Camera"), LOCTEXT("CameraModeReplayTooltip", "Locks the viewport to the recorded in-game camera, replaying its exact position and rotation"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRewindDebuggerCamera::SetCameraMode, ERewindDebuggerCameraMode::Replay), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this] { return CameraMode() == ERewindDebuggerCameraMode::Replay ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) ), EUserInterfaceActionType::Check ))
```

<a id="sym-64066"></a>

## FRewindDebuggerCamera::MakeCameraModeMenu::__anon773fbe7c0102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 65 · function

```
FRewindDebuggerCamera::MakeCameraModeMenu::__anon773fbe7c0102
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this]
66 Возвращает CameraMode() == ERewindDebuggerCameraMode::Disabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-64067"></a>

## FRewindDebuggerCamera::MakeCameraModeMenu::__anon773fbe7c0202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 81 · function

```
FRewindDebuggerCamera::MakeCameraModeMenu::__anon773fbe7c0202
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Возвращает CameraMode() == ERewindDebuggerCameraMode::FollowTargetActor ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-64068"></a>

## FRewindDebuggerCamera::MakeCameraModeMenu::__anon773fbe7c0302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 97 · function

```
FRewindDebuggerCamera::MakeCameraModeMenu::__anon773fbe7c0302
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this]
98 Возвращает CameraMode() == ERewindDebuggerCameraMode::Replay ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-64069"></a>

## FRewindDebuggerCamera::CameraMode

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 106 · function

```
ERewindDebuggerCameraMode FRewindDebuggerCamera::CameraMode() const
```

AST · строки 106–109

```
108 Возвращает URewindDebuggerSettings::Get().CameraMode
```

<a id="sym-64070"></a>

## FRewindDebuggerCamera::SetCameraMode

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 111 · function

```
void FRewindDebuggerCamera::SetCameraMode(ERewindDebuggerCameraMode InMode)
```

AST · строки 111–134

```
113 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
114 Объявляет — SLevelViewport* LevelViewport = LevelEditor.GetFirstActiveLevelViewport().Get();
115 Объявляет — FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
117 Объявляет — URewindDebuggerSettings& RewindDebuggerSettings = URewindDebuggerSettings::Get();
119 Если (RewindDebuggerSettings.CameraMode == ERewindDebuggerCameraMode::Replay && InMode != ERewindDebuggerCameraMode::Replay)
121   Вызывает LevelViewportClient.SetActorLock(nullptr)
123 Иначе
123   Если (RewindDebuggerSettings.CameraMode == ERewindDebuggerCameraMode::Replay)
125     Если (CameraActor.IsValid())
127       Вызывает LevelViewportClient.SetActorLock(CameraActor.Get())
131 Записывает в RewindDebuggerSettings.CameraMode значение InMode
132 Вызывает RewindDebuggerSettings.Modify()
133 Вызывает RewindDebuggerSettings.SaveConfig()
```

<a id="sym-64071"></a>

## FRewindDebuggerCamera::Update

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 136 · function

```
void FRewindDebuggerCamera::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 136–238

```
138 Если (RewindDebugger->IsPIESimulating() || RewindDebugger->GetRecordingDuration() == 0.0)
140   Записывает в bLastPositionValid значение false
141   Завершает вызов без значения
144 Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
146   Объявляет — double CurrentTraceTime = RewindDebugger->CurrentTraceTime();
148   Объявляет — static double LastCameraScrubTime = 0.0f;
149   Если (CurrentTraceTime != LastCameraScrubTime)
151     Объявляет — bool bCameraTraceDataFound = false;
153     Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
154     Если (SLevelViewport* LevelViewport = LevelEditor.GetFirstActiveLevelViewport().Get())
156       Объявляет — FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
158       Объявляет — FVector TargetActorPosition;
159       Объявляет — const bool bTargetActorPositionValid = RewindDebugger->GetRootObjectPosition(TargetActorPosition);
161       Если (CameraMode() == ERewindDebuggerCameraMode::FollowTargetActor)
164         Если (bTargetActorPositionValid)
166           Если (bLastPositionValid)
168             Вызывает LevelViewportClient.SetViewLocation(LevelViewportClient.GetViewLocation() + TargetActorPosition - LastPosition)
174       Если (const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider"))
176         Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
177         Вызывает GameplayProvider->ReadViewTimeline([&bCameraTraceDataFound, this, RewindDebugger, CurrentTraceTime, Session](const IGameplayProvider::ViewTimeline& TimelineData) { bool bFrameFound; TraceServices::FFrame Frame; { TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session); const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session); bFrameFound = FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentTraceTime, Frame); } if (bFrameFound) { TimelineData.EnumerateEvents(Frame.StartTime, Frame.EndTime, [&bCameraTraceDataFound, this, RewindDebugger](double InStartTime, double InEndTime, uint32 InDepth, const FViewMessage& ViewMessage) { if (!CameraActor.IsValid()) { FActorSpawnParameters SpawnParameters; SpawnParameters.ObjectFlags |= RF_Transient; if (UWorld* World = RewindDebugger->GetWorldToVisualize()) { CameraActor = World->SpawnActor<ACameraActor>(ViewMessage.Position, ViewMessage.Rotation, SpawnParameters); CameraActor->SetActorLabel("RewindDebuggerCamera"); } } if (CameraActor.IsValid()) { UCameraComponent* Camera = CameraActor->GetCameraComponent(); Camera->SetWorldLocationAndRotation(ViewMessage.Position, ViewMessage.Rotation); Camera->SetFieldOfView(ViewMessage.Fov); Camera->SetAspectRatio(ViewMessage.AspectRatio); } bCameraTraceDataFound = true; return TraceServices::EEventEnumerate::Stop; }); } })
219       Если (CameraMode() == ERewindDebuggerCameraMode::Replay)
221         Если (CameraActor.IsValid())
223           Вызывает LevelViewportClient.SetActorLock(CameraActor.Get())
227       Записывает в LastPosition значение TargetActorPosition
228       Записывает в bLastPositionValid значение bTargetActorPositionValid
230       Если (bCameraTraceDataFound)
233         Записывает в LastCameraScrubTime значение CurrentTraceTime
```

<a id="sym-64072"></a>

## FRewindDebuggerCamera::Update::__anon773fbe7c0402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 178 · function

```
FRewindDebuggerCamera::Update::__anon773fbe7c0402(const IGameplayProvider::ViewTimeline& TimelineData)
```

Лямбда AST · строки 178–216

```
177 Захват лямбды — [&bCameraTraceDataFound, this, RewindDebugger, CurrentTraceTime, Session]
179 Объявляет — bool bFrameFound;
180 Объявляет — TraceServices::FFrame Frame;
182 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
183 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session);
184 Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentTraceTime, Frame)
187 Если (bFrameFound)
189   Вызывает TimelineData.EnumerateEvents(Frame.StartTime, Frame.EndTime, [&bCameraTraceDataFound, this, RewindDebugger](double InStartTime, double InEndTime, uint32 InDepth, const FViewMessage& ViewMessage) { if (!CameraActor.IsValid()) { FActorSpawnParameters SpawnParameters; SpawnParameters.ObjectFlags |= RF_Transient; if (UWorld* World = RewindDebugger->GetWorldToVisualize()) { CameraActor = World->SpawnActor<ACameraActor>(ViewMessage.Position, ViewMessage.Rotation, SpawnParameters); CameraActor->SetActorLabel("RewindDebuggerCamera"); } } if (CameraActor.IsValid()) { UCameraComponent* Camera = CameraActor->GetCameraComponent(); Camera->SetWorldLocationAndRotation(ViewMessage.Position, ViewMessage.Rotation); Camera->SetFieldOfView(ViewMessage.Fov); Camera->SetAspectRatio(ViewMessage.AspectRatio); } bCameraTraceDataFound = true; return TraceServices::EEventEnumerate::Stop; })
```

<a id="sym-64073"></a>

## FRewindDebuggerCamera::Update::__anon773fbe7c0402::__anon773fbe7c0502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.cpp, строка 191 · function

```
FRewindDebuggerCamera::Update::__anon773fbe7c0402::__anon773fbe7c0502(double InStartTime, double InEndTime, uint32 InDepth, const FViewMessage& ViewMessage)
```

Лямбда AST · строки 191–214

```
190 Захват лямбды — [&bCameraTraceDataFound, this, RewindDebugger]
192 Если (!CameraActor.IsValid())
194   Объявляет — FActorSpawnParameters SpawnParameters;
195   Обновляет SpawnParameters.ObjectFlags операцией |= с RF_Transient
196   Если (UWorld* World = RewindDebugger->GetWorldToVisualize())
198     Записывает в CameraActor значение World->SpawnActor<ACameraActor>(ViewMessage.Position, ViewMessage.Rotation, SpawnParameters)
199     Вызывает CameraActor->SetActorLabel("RewindDebuggerCamera")
203 Если (CameraActor.IsValid())
205   Объявляет — UCameraComponent* Camera = CameraActor->GetCameraComponent();
206   Вызывает Camera->SetWorldLocationAndRotation(ViewMessage.Position, ViewMessage.Rotation)
207   Вызывает Camera->SetFieldOfView(ViewMessage.Fov)
208   Вызывает Camera->SetAspectRatio(ViewMessage.AspectRatio)
211 Записывает в bCameraTraceDataFound значение true
213 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-64074"></a>

## FRewindDebuggerCamera::FRewindDebuggerCamera

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 21 · prototype

```
FRewindDebuggerCamera::FRewindDebuggerCamera()
```

[Разбор связанной реализации](symbols-0065.md#sym-64062)

<a id="sym-64075"></a>

## FRewindDebuggerCamera::~FRewindDebuggerCamera

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 22 · prototype

```
FRewindDebuggerCamera::~FRewindDebuggerCamera()
```

[Разбор связанной реализации](symbols-0065.md#sym-64063)

<a id="sym-64076"></a>

## FRewindDebuggerCamera::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 23 · prototype

```
void FRewindDebuggerCamera::Initialize()
```

[Разбор связанной реализации](symbols-0065.md#sym-64064)

<a id="sym-64077"></a>

## FRewindDebuggerCamera::Update

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 25 · prototype

```
void FRewindDebuggerCamera::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0065.md#sym-64071)

<a id="sym-64078"></a>

## FRewindDebuggerCamera::GetName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 26 · function

```
FString FRewindDebuggerCamera::GetName()
```

Возвращает результат TEXT с аргументами "RewindDebuggerCamera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("RewindDebuggerCamera")
```

<a id="sym-64079"></a>

## FRewindDebuggerCamera::CameraMode

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 28 · prototype

```
ERewindDebuggerCameraMode FRewindDebuggerCamera::CameraMode() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64069)

<a id="sym-64080"></a>

## FRewindDebuggerCamera::SetCameraMode

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 29 · prototype

```
void FRewindDebuggerCamera::SetCameraMode(ERewindDebuggerCameraMode Mode)
```

[Разбор связанной реализации](symbols-0065.md#sym-64070)

<a id="sym-64081"></a>

## FRewindDebuggerCamera::MakeCameraModeMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCamera.h, строка 33 · prototype

```
void FRewindDebuggerCamera::MakeCameraModeMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0065.md#sym-64065)

<a id="sym-64082"></a>

## FRewindDebuggerCommands::FRewindDebuggerCommands

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCommands.h, строка 16 · function

```
FRewindDebuggerCommands::FRewindDebuggerCommands()
```

AST · строки 16–18

```
17 Инициализирует — : TCommands<FRewindDebuggerCommands>(TEXT("RewindDebugger"), LOCTEXT("RewindDebugger", "Rewind Debugger"), NAME_None, "RewindDebuggerStyle")
18 Пустое тело функции.
```

<a id="sym-64083"></a>

## FRewindDebuggerCommands::RegisterCommands

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerCommands.h, строка 21 · function

```
void FRewindDebuggerCommands::RegisterCommands()
```

AST · строки 21–38

```
23 Вызывает UI_COMMAND(PauseOrPlay, "Pause or Play Recording", "Toggle recording playing", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar) )
24 Вызывает UI_COMMAND(StartRecording, "Start Recording", "Start recording gameplay data", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::R))
25 Вызывает UI_COMMAND(StopRecording, "Stop Recording", "Stop recording gameplay data", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::S))
26 Вызывает UI_COMMAND(FirstFrame, "First Frame", "Jump to first recorded frame", EUserInterfaceActionType::Button, FInputChord(EKeys::Up))
27 Вызывает UI_COMMAND(PreviousFrame, "Previous Frame", "Step one frame back", EUserInterfaceActionType::Button, FInputChord(EKeys::Left))
28 Вызывает UI_COMMAND(ReversePlay, "Reverse Play", "Playback recorded data in reverse", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::SpaceBar))
29 Вызывает UI_COMMAND(Pause, "Pause", "Pause playback", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(Play, "Play", "Playback recorded data", EUserInterfaceActionType::Button, FInputChord(EKeys::Down))
31 Вызывает UI_COMMAND(NextFrame, "Next Frame", "Step one frame forward", EUserInterfaceActionType::Button, FInputChord(EKeys::Right))
32 Вызывает UI_COMMAND(LastFrame, "Last Frame", "Jump to last recorded frame", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Up))
33 Вызывает UI_COMMAND(AutoEject, "Auto Eject", "Automatically detach player control when PIE is paused", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(AutoRecord, "Auto Record", "Automatically start recording when PIE is started", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(OpenTrace, "Open Recording", "Open a Trace file containing a Rewind Debugger recording", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(ClearAnalysis, "Clear Analysis", "Stop current analysis and clear related debugger data", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(AutoScroll, "AutoScroll", "Maintains the cursor on the last recorded event", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-64084"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.cpp, строка 14 · function

```
FSlateIcon RewindDebugger::FRewindDebuggerFallbackTrack::GetIconInternal()
```

Возвращает результат ViewCreator->GetIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает ViewCreator->GetIcon()
```

<a id="sym-64085"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.cpp, строка 19 · function

```
bool RewindDebugger::FRewindDebuggerFallbackTrack::UpdateInternal()
```

AST · строки 19–29

```
21 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
22 Объявляет — TSharedPtr<IRewindDebuggerView> PinnedView = View.Pin();
23 Если (PinnedView.IsValid())
25   Вызывает PinnedView->SetTimeMarker(RewindDebugger->CurrentTraceTime())
28 Возвращает false
```

<a id="sym-64086"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.cpp, строка 32 · function

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerFallbackTrack::GetDetailsViewInternal()
```

AST · строки 32–38

```
34 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
35 Объявляет — TSharedPtr<IRewindDebuggerView> RewindDebuggerView = ViewCreator->CreateDebugView(ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession());
36 Записывает в View значение RewindDebuggerView
37 Возвращает RewindDebuggerView
```

<a id="sym-64087"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::FRewindDebuggerFallbackTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.h, строка 14 · function

```
RewindDebugger::FRewindDebuggerFallbackTrack::FRewindDebuggerFallbackTrack(uint64 InObjectId,const IRewindDebuggerViewCreator * InViewCreator)
```

AST · строки 14–17

```
15 Инициализирует — : ViewCreator(InViewCreator), ObjectId(InObjectId)
16 Пустое тело функции.
```

<a id="sym-64088"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.h, строка 20 · prototype

```
FSlateIcon RewindDebugger::FRewindDebuggerFallbackTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64084)

<a id="sym-64089"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.h, строка 21 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerFallbackTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64086)

<a id="sym-64090"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.h, строка 22 · function

```
FName RewindDebugger::FRewindDebuggerFallbackTrack::GetNameInternal() const
```

Возвращает результат ViewCreator->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает ViewCreator->GetName()
```

<a id="sym-64091"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.h, строка 23 · function

```
FText RewindDebugger::FRewindDebuggerFallbackTrack::GetDisplayNameInternal() const
```

Возвращает результат ViewCreator->GetTitle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает ViewCreator->GetTitle()
```

<a id="sym-64092"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.h, строка 24 · function

```
uint64 RewindDebugger::FRewindDebuggerFallbackTrack::GetObjectIdInternal() const
```

AST · строки 24–24

```
24 Возвращает ObjectId
```

<a id="sym-64093"></a>

## RewindDebugger::FRewindDebuggerFallbackTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerFallbackTrack.h, строка 25 · prototype

```
bool RewindDebugger::FRewindDebuggerFallbackTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64085)

<a id="sym-64094"></a>

## FRewindDebuggerModule::Get

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 39 · function

```
FRewindDebuggerModule & FRewindDebuggerModule::Get()
```

Границы Ctags · строки 39–42

```
41 Возвращает FModuleManager::Get().LoadModuleChecked<FRewindDebuggerModule>(TEXT("RewindDebugger"))
```

<a id="sym-64095"></a>

## FRewindDebuggerModule::GetMainTabName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 44 · function

```
FName FRewindDebuggerModule::GetMainTabName() const
```

AST · строки 44–47

```
46 Возвращает MainTabName
```

<a id="sym-64096"></a>

## FRewindDebuggerModule::GetDetailsTabName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 49 · function

```
FName FRewindDebuggerModule::GetDetailsTabName() const
```

AST · строки 49–52

```
51 Возвращает DetailsTabName
```

<a id="sym-64097"></a>

## FRewindDebuggerModule::GetMainToolbarName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 54 · function

```
FName FRewindDebuggerModule::GetMainToolbarName() const
```

AST · строки 54–57

```
56 Возвращает MainToolBarName
```

<a id="sym-64098"></a>

## FRewindDebuggerModule::GetPreviewMenuName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 59 · function

```
FName FRewindDebuggerModule::GetPreviewMenuName() const
```

AST · строки 59–62

```
61 Возвращает PreviewMenuName
```

<a id="sym-64099"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 64 · function

```
TSharedRef<SDockTab> FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 64–83

```
66 Если (FRewindDebugger::Instance() == nullptr)
68   Вызывает FRewindDebugger::Initialize()
71 Объявляет — FRewindDebugger* RewindDebugger = FRewindDebugger::Instance();
73 Вызывает RewindDebugger->SetIsDetailsPanelOpen(true)
75 Объявляет — TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(PanelTab);
78 Вызывает MajorTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda( [](TSharedRef<SDockTab>) { FRewindDebugger::Instance()->SetIsDetailsPanelOpen(false); }))
80 Вызывает RewindDebugger->UpdateDetailsPanel(MajorTab)
82 Возвращает MajorTab
```

<a id="sym-64100"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab::__anon721456390102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 78 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab::__anon721456390102(TSharedRef<SDockTab>)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Вызывает FRewindDebugger::Instance()->SetIsDetailsPanelOpen(false)
```

<a id="sym-64101"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 85 · function

```
TSharedRef<SDockTab> FRewindDebuggerModule::SpawnRewindDebuggerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 85–244

```
87 Если (FRewindDebugger::Instance() == nullptr)
89   Вызывает FRewindDebugger::Initialize()
92 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(PanelTab) .OnTabClosed_Lambda([this](TSharedRef<SDockTab>) { // clear reference to widget so it will be destroyed RewindDebuggerWidget = nullptr; });
100 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
101 Объявляет — const FRewindDebuggerCommands& Commands = FRewindDebuggerCommands::Get();
103 Объявляет — FRewindDebugger* DebuggerInstance = FRewindDebugger::Instance();
105 Вызывает CommandList->MapAction(Commands.Play, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::Play), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanPlay), FIsActionChecked(), FIsActionButtonVisible())
111 Вызывает CommandList->MapAction(Commands.Pause, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::Pause), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanPause), FIsActionChecked(), FIsActionButtonVisible())
117 Вызывает CommandList->MapAction(Commands.PauseOrPlay, FExecuteAction::CreateLambda([DebuggerInstance]() { if (DebuggerInstance->CanPause()) { DebuggerInstance->Pause(); } else if (DebuggerInstance->CanPlay()) { DebuggerInstance->Play(); } }), FCanExecuteAction::CreateLambda([DebuggerInstance]() { return DebuggerInstance->CanPause() || DebuggerInstance->CanPlay(); }), FIsActionChecked(), FIsActionButtonVisible())
136 Вызывает CommandList->MapAction(Commands.ReversePlay, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::PlayReverse), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanPlayReverse), FIsActionChecked(), FIsActionButtonVisible())
142 Вызывает CommandList->MapAction(Commands.PreviousFrame, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::StepBackward), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanScrub), FIsActionChecked(), FIsActionButtonVisible())
149 Вызывает CommandList->MapAction(Commands.FirstFrame, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::ScrubToStart), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanScrub), FIsActionChecked(), FIsActionButtonVisible())
155 Вызывает CommandList->MapAction(Commands.LastFrame, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::ScrubToEnd), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanScrub), FIsActionChecked(), FIsActionButtonVisible())
161 Вызывает CommandList->MapAction(Commands.NextFrame, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::StepForward), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanScrub), FIsActionChecked(), FIsActionButtonVisible())
167 Вызывает CommandList->MapAction(Commands.AutoEject, FExecuteAction::CreateLambda([DebuggerInstance]() { DebuggerInstance->SetShouldAutoEject(!DebuggerInstance->ShouldAutoEject()); }), FCanExecuteAction(), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::ShouldAutoEject), FIsActionButtonVisible())
173 Вызывает CommandList->MapAction(Commands.AutoRecord, FExecuteAction::CreateLambda([DebuggerInstance]() { DebuggerInstance->SetShouldAutoRecordOnPIE(!DebuggerInstance->ShouldAutoRecordOnPIE()); }), FCanExecuteAction(), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::ShouldAutoRecordOnPIE), FIsActionButtonVisible())
179 Вызывает CommandList->MapAction(Commands.OpenTrace, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::OpenTrace), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanOpenTrace), FIsActionChecked(), FIsActionButtonVisible())
185 Вызывает CommandList->MapAction(Commands.ClearAnalysis, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::ClearAnalysis), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanClearAnalysis), FIsActionChecked(), FIsActionButtonVisible())
191 Вызывает CommandList->MapAction(Commands.AutoScroll, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::ToggleAutoScroll), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanEnableAutoScroll), FIsActionChecked::CreateRaw(DebuggerInstance, &FRewindDebugger::IsAutoScrollEnabled), FIsActionButtonVisible())
198 Если (GEditor != nullptr)
200   Вызывает check(FPlayWorldCommands::GlobalPlayWorldActions.IsValid())
206   Вызывает FPlayWorldCommands::GlobalPlayWorldActions->MapAction(Commands.StartRecording, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::StartRecording), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanStartRecording), FIsActionChecked(), FIsActionButtonVisible())
212   Вызывает FPlayWorldCommands::GlobalPlayWorldActions->MapAction(Commands.StopRecording, FExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::StopRecordingLocalSession), FCanExecuteAction::CreateRaw(DebuggerInstance, &FRewindDebugger::CanStopRecordingLocalSession), FIsActionChecked(), FIsActionButtonVisible())
219 Записывает в RewindDebuggerWidget значение SNew(SRewindDebugger, CommandList.ToSharedRef(), MajorTab, SpawnTabArgs.GetOwnerWindow()) .DebuggedObjectName({ DebuggerInstance->GetRootObjectNameProperty(), URewindDebuggerSettings::Get().DebugTargetActor}) .RecordingDuration(DebuggerInstance->GetRecordingDurationProperty()) .Tracks(&DebuggerInstance->GetTracks()) .TraceTime(DebuggerInstance->GetTraceTimeProperty()) .OnScrubPositionChanged_Raw(DebuggerInstance,&FRewindDebugger::ScrubToTime) .OnViewRangeChanged_Raw(DebuggerInstance,&FRewindDebugger::SetCurrentViewRange) .OnTrackDoubleClicked_Raw(DebuggerInstance, &FRewindDebugger::TrackDoubleClicked) .OnTrackSelectionChanged_Raw(DebuggerInstance, &FRewindDebugger::TrackSelectionChanged) .BuildTrackContextMenu_Raw(DebuggerInstance, &FRewindDebugger::BuildTrackContextMenu) .TrackTypes_Lambda([]() { return FRewindDebugger::Instance()->GetTrackTypes(); }) .ScrubTime_Lambda([]() { return FRewindDebugger::Instance()->GetScrubTime(); }) .ForceRefreshTracks_Lambda([] { FRewindDebugger::Instance()->ClearTrackData(); FRewindDebugger::Instance()->RefreshDebugTracks(); })
237 Вызывает DebuggerInstance->SetTrackCursorDelegate(FRewindDebugger::FOnTrackCursor::CreateSP(RewindDebuggerWidget.Get(), &SRewindDebugger::TrackCursor))
238 Вызывает DebuggerInstance->SetCenterViewOnTimeDelegate(FRewindDebugger::FOnCenterViewOnTime::CreateSP(RewindDebuggerWidget.Get(), &SRewindDebugger::CenterView))
239 Вызывает DebuggerInstance->SetTrackListChangedDelegate(FRewindDebugger::FOnTrackListChanged::CreateSP(RewindDebuggerWidget.Get(), &SRewindDebugger::RefreshTracks))
241 Вызывает MajorTab->SetContent(RewindDebuggerWidget.ToSharedRef())
243 Возвращает MajorTab
```

<a id="sym-64102"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 95 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390202(TSharedRef<SDockTab>)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — [this]
97 Записывает в RewindDebuggerWidget значение nullptr
```

<a id="sym-64103"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 119 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390302()
```

Лямбда AST · строки 119–128

```
118 Захват лямбды — [DebuggerInstance]
120 Если (DebuggerInstance->CanPause())
122   Вызывает DebuggerInstance->Pause()
124 Иначе
124   Если (DebuggerInstance->CanPlay())
126     Вызывает DebuggerInstance->Play()
```

<a id="sym-64104"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 130 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390402()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [DebuggerInstance]
131 Возвращает DebuggerInstance->CanPause() || DebuggerInstance->CanPlay()
```

<a id="sym-64105"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 168 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390502()
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [DebuggerInstance]
168 Вызывает DebuggerInstance->SetShouldAutoEject(!DebuggerInstance->ShouldAutoEject())
```

<a id="sym-64106"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 174 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390602()
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [DebuggerInstance]
174 Вызывает DebuggerInstance->SetShouldAutoRecordOnPIE(!DebuggerInstance->ShouldAutoRecordOnPIE())
```

<a id="sym-64107"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 229 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390702()
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — []
229 Возвращает FRewindDebugger::Instance()->GetTrackTypes()
```

<a id="sym-64108"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 230 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390802()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Возвращает FRewindDebugger::Instance()->GetScrubTime()
```

<a id="sym-64109"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390902

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 232 · function

```
FRewindDebuggerModule::SpawnRewindDebuggerTab::__anon721456390902
```

Лямбда AST · строки 232–235

```
231 Захват лямбды — []
233 Вызывает FRewindDebugger::Instance()->ClearTrackData()
234 Вызывает FRewindDebugger::Instance()->RefreshDebugTracks()
```

<a id="sym-64110"></a>

## FRewindDebuggerModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 249 · function

```
void FRewindDebuggerModule::StartupModule()
```

AST · строки 249–311

```
255 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS && WITH_TRACE_BASED_DEBUGGERS
256   Записывает в TraceSessionsManager значение MakeShared<UE::TraceBasedDebuggers::FTraceSessionsManager>( *RewindDebugger::FRewindDebuggerRuntime::Instance() , UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get() , /*TraceModule*/nullptr , /*SaveDirectorySubPathInUserDir*/TEXT("RewindDebugger"))
263 Вызывает UToolMenus::Get()->RegisterMenu(TrackContextMenuName)
264 Вызывает UToolMenus::Get()->RegisterMenu(CategoriesMenuName)
266 Вызывает FRewindDebuggerStyle::Initialize()
267 Вызывает FRewindDebuggerCommands::Register()
269 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
271 Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda([this]() { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner( MainTabName, FOnSpawnTab::CreateRaw(this, &FRewindDebuggerModule::SpawnRewindDebuggerTab)) .SetDisplayName(LOCTEXT("TabTitle", "Rewind Debugger")) .SetIcon(FSlateIcon("RewindDebuggerStyle", "RewindDebugger.RewindIcon")) .SetTooltipText(LOCTEXT("TooltipText", "Opens Rewind Debugger.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()); LevelEditorTabManager->RegisterTabSpawner( DetailsTabName, FOnSpawnTab::CreateRaw(this, &FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab)) .SetDisplayName(LOCTEXT("DetailsTabTitle", "Rewind Debugger Details")) .SetIcon(FSlateIcon("RewindDebuggerStyle", "RewindDebugger.RewindDetailsIcon")) .SetTooltipText(LOCTEXT("DetailsWindowTooltipText", "Opens Rewind Debugger Details Window.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()); })
292 Записывает в LevelEditorLayoutExtensionHandle значение LevelEditorModule.OnRegisterLayoutExtensions().AddLambda( [this](FLayoutExtender& Extender) { Extender.ExtendLayout(FName("LevelEditorSelectionDetails"), ELayoutExtensionPosition::After, FTabManager::FTab(DetailsTabName, ETabState::ClosedTab)); Extender.ExtendLayout(FName("Sequencer"), ELayoutExtensionPosition::After, FTabManager::FTab(MainTabName, ETabState::ClosedTab)); } )
300 Вызывает RewindDebuggerCameraExtension.Initialize()
301 Вызывает RewindDebuggerAnimationExtension.Initialize()
302 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerCameraExtension)
303 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerAnimationExtension)
304 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerDoubleClickHandler::ModularFeatureName, &AnimInstanceDoubleClickHandler)
305 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerDoubleClickHandler::ModularFeatureName, &BlueprintDoubleClickHandler)
307 Вызывает FPropertyTraceMenu::Register()
308 Вызывает FAnimInstanceMenu::Register()
309 Вызывает FRewindDebugger::RegisterTrackContextMenu()
310 Вызывает FRewindDebugger::RegisterToolBar()
```

<a id="sym-64111"></a>

## FRewindDebuggerModule::StartupModule::__anon721456390a02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 272 · function

```
FRewindDebuggerModule::StartupModule::__anon721456390a02()
```

Лямбда AST · строки 272–290

```
271 Захват лямбды — [this]
273 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
274 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
276 Вызывает LevelEditorTabManager->RegisterTabSpawner( MainTabName, FOnSpawnTab::CreateRaw(this, &FRewindDebuggerModule::SpawnRewindDebuggerTab)) .SetDisplayName(LOCTEXT("TabTitle", "Rewind Debugger")) .SetIcon(FSlateIcon("RewindDebuggerStyle", "RewindDebugger.RewindIcon")) .SetTooltipText(LOCTEXT("TooltipText", "Opens Rewind Debugger.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory())
283 Вызывает LevelEditorTabManager->RegisterTabSpawner( DetailsTabName, FOnSpawnTab::CreateRaw(this, &FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab)) .SetDisplayName(LOCTEXT("DetailsTabTitle", "Rewind Debugger Details")) .SetIcon(FSlateIcon("RewindDebuggerStyle", "RewindDebugger.RewindDetailsIcon")) .SetTooltipText(LOCTEXT("DetailsWindowTooltipText", "Opens Rewind Debugger Details Window.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory())
```

<a id="sym-64112"></a>

## FRewindDebuggerModule::StartupModule::__anon721456390b02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 294 · function

```
FRewindDebuggerModule::StartupModule::__anon721456390b02(FLayoutExtender& Extender)
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — [this]
295 Вызывает Extender.ExtendLayout(FName("LevelEditorSelectionDetails"), ELayoutExtensionPosition::After, FTabManager::FTab(DetailsTabName, ETabState::ClosedTab))
296 Вызывает Extender.ExtendLayout(FName("Sequencer"), ELayoutExtensionPosition::After, FTabManager::FTab(MainTabName, ETabState::ClosedTab))
```

<a id="sym-64113"></a>

## FRewindDebuggerModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 313 · function

```
void FRewindDebuggerModule::ShutdownModule()
```

AST · строки 313–338

```
315 Вызывает RewindDebuggerAnimationExtension.Shutdown()
317 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
319   Вызывает LevelEditorModule->OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
320   Вызывает LevelEditorModule->OnRegisterLayoutExtensions().Remove(LevelEditorLayoutExtensionHandle)
322   Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule->GetLevelEditorTabManager())
324     Вызывает LevelEditorTabManager->UnregisterTabSpawner(MainTabName)
325     Вызывает LevelEditorTabManager->UnregisterTabSpawner(DetailsTabName)
329 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerCameraExtension)
330 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerAnimationExtension)
331 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerDoubleClickHandler::ModularFeatureName, &AnimInstanceDoubleClickHandler)
332 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerDoubleClickHandler::ModularFeatureName, &BlueprintDoubleClickHandler)
334 Вызывает FRewindDebuggerCommands::Unregister()
335 Вызывает FRewindDebuggerStyle::Shutdown()
336 Вызывает FRewindDebugger::Shutdown()
```

<a id="sym-64114"></a>

## IMPLEMENT_MODULE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.cpp, строка 340 · prototype

```
IMPLEMENT_MODULE(FRewindDebuggerModule,RewindDebugger)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-64115"></a>

## FRewindDebuggerModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 22 · prototype

```
void FRewindDebuggerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64110)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-64116"></a>

## FRewindDebuggerModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 23 · prototype

```
void FRewindDebuggerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64113)

<a id="sym-64117"></a>

## FRewindDebuggerModule::Get

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 25 · prototype

```
FRewindDebuggerModule & FRewindDebuggerModule::Get()
```

[Разбор связанной реализации](symbols-0065.md#sym-64094)

<a id="sym-64118"></a>

## FRewindDebuggerModule::GetMainTabName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 26 · prototype

```
FName FRewindDebuggerModule::GetMainTabName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64095)

<a id="sym-64119"></a>

## FRewindDebuggerModule::GetMainToolbarName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 27 · prototype

```
FName FRewindDebuggerModule::GetMainToolbarName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64097)

<a id="sym-64120"></a>

## FRewindDebuggerModule::GetPreviewMenuName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 28 · prototype

```
FName FRewindDebuggerModule::GetPreviewMenuName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64098)

<a id="sym-64121"></a>

## FRewindDebuggerModule::GetDetailsTabName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 29 · prototype

```
FName FRewindDebuggerModule::GetDetailsTabName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64096)

<a id="sym-64122"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerTab

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 30 · prototype

```
TSharedRef<SDockTab> FRewindDebuggerModule::SpawnRewindDebuggerTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0065.md#sym-64101)

<a id="sym-64123"></a>

## FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 31 · prototype

```
TSharedRef<SDockTab> FRewindDebuggerModule::SpawnRewindDebuggerDetailsTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0065.md#sym-64099)

<a id="sym-64124"></a>

## FRewindDebuggerModule::GetTraceSessionsManager

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerModule.h, строка 45 · function

```
TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager> & FRewindDebuggerModule::GetTraceSessionsManager()
```

Границы Ctags · строки 45–48

```
47 Возвращает TraceSessionsManager
```

<a id="sym-64125"></a>

## RewindDebugger::GetTypeHierarchyNames

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 25 · function

```
bool RewindDebugger::GetTypeHierarchyNames(const RewindDebugger::FObjectId InObjectId,const TraceServices::IAnalysisSession & InSession,TArray<const TCHAR * > & OutTypeNames)
```

AST · строки 25–41

```
27 Объявляет — const IGameplayProvider* GameplayProvider = InSession.ReadProvider<IGameplayProvider>("GameplayProvider");
29 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
30 Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(InObjectId);
31 Объявляет — uint64 ClassId = ObjectInfo.ClassId;
33 Цикл с условием — while (ClassId != FObjectId::InvalidId)
35   Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfo(ClassId);
36   Вызывает OutTypeNames.Add(ClassInfo.Name)
37   Записывает в ClassId значение ClassInfo.SuperId
40 Возвращает !OutTypeNames.IsEmpty()
```

<a id="sym-64126"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 43 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack(const FObjectId & InObjectId,const FString & InObjectName,bool bInAddController)
```

AST · строки 43–79

```
44 Инициализирует — : ObjectName(InObjectName) , ObjectId(InObjectId) , bAddController(bInAddController) , bDisplayNameValid(false) , bIconSearched(false)
50 Записывает в ExistenceRange значение MakeShared<SEventTimelineView::FTimelineEventData>()
52 Объявляет — const TraceServices::IAnalysisSession* Session = IRewindDebugger::Instance()->GetAnalysisSession();
54 Если (TArray<const TCHAR*> TypeNames; GetTypeHierarchyNames(InObjectId, *Session, TypeNames))
56   Вызывает FRewindDebuggerTrackCreators::EnumerateCreators([&Creators = ChildTrackCreators, &TypeNames](const IRewindDebuggerTrackCreator* Creator) { if (TypeNames.FindByPredicate([TargetTypeName = Creator->GetTargetTypeName()](const TCHAR* TypeName) { return TargetTypeName == TypeName; })) { Creators.Push({ Creator, /*Track*/nullptr }); } })
67 Вызывает ChildTrackCreators.Sort([](const FTrackCreatorAndTrack& A, const FTrackCreatorAndTrack& B) { const int32 SortOrderPriorityA = A.Creator->GetSortOrderPriority(); const int32 SortOrderPriorityB = B.Creator->GetSortOrderPriority(); if (SortOrderPriorityA != SortOrderPriorityB) { return SortOrderPriorityA > SortOrderPriorityB; } return A.Creator->GetName().ToString() < B.Creator->GetName().ToString(); })
```

<a id="sym-64127"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack::__anon25df5fff0102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 57 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack::__anon25df5fff0102(const IRewindDebuggerTrackCreator* Creator)
```

Лямбда AST · строки 57–63

```
56 Захват лямбды — [&Creators = ChildTrackCreators, &TypeNames]
59 Если (TypeNames.FindByPredicate([TargetTypeName = Creator->GetTargetTypeName()](const TCHAR* TypeName) { return TargetTypeName == TypeName; }))
61   Вызывает Creators.Push({ Creator, /*Track*/nullptr })
```

<a id="sym-64128"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack::__anon25df5fff0102::__anon25df5fff0202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 59 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack::__anon25df5fff0102::__anon25df5fff0202(const TCHAR* TypeName)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [TargetTypeName = Creator->GetTargetTypeName()]
59 Возвращает TargetTypeName == TypeName
```

<a id="sym-64129"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack::__anon25df5fff0302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 68 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack::__anon25df5fff0302(const FTrackCreatorAndTrack& A, const FTrackCreatorAndTrack& B)
```

Лямбда AST · строки 68–78

```
67 Захват лямбды — []
69 Объявляет — const int32 SortOrderPriorityA = A.Creator->GetSortOrderPriority();
70 Объявляет — const int32 SortOrderPriorityB = B.Creator->GetSortOrderPriority();
72 Если (SortOrderPriorityA != SortOrderPriorityB)
74   Возвращает SortOrderPriorityA > SortOrderPriorityB
77 Возвращает A.Creator->GetName().ToString() < B.Creator->GetName().ToString()
```

<a id="sym-64130"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 81 · function

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerObjectTrack::GetDetailsViewInternal()
```

AST · строки 81–92

```
83 Если (PrimaryChildTrack.IsValid())
85   Если (TSharedPtr<SWidget> DetailsViewOverride = PrimaryChildTrack->GetDetailsView())
87     Возвращает DetailsViewOverride
91 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-64131"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 94 · function

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerObjectTrack::GetTimelineViewInternal()
```

AST · строки 94–107

```
96 Если (PrimaryChildTrack.IsValid())
98   Если (TSharedPtr<SWidget> TimelineViewOverride = PrimaryChildTrack->GetTimelineView())
100     Возвращает TimelineViewOverride
104 Возвращает SNew(SEventTimelineView) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .EventData_Raw(this, &FRewindDebuggerObjectTrack::GetExistenceRange)
```

<a id="sym-64132"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetTimelineViewInternal::__anon25df5fff0402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 105 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::GetTimelineViewInternal::__anon25df5fff0402()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-64133"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 109 · function

```
bool RewindDebugger::FRewindDebuggerObjectTrack::HandleDoubleClickInternal()
```

AST · строки 109–166

```
112 Если (PrimaryChildTrack.IsValid())
114   Если (PrimaryChildTrack->HandleDoubleClick())
116     Возвращает true
120 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
121 Объявляет — static const FName HandlerFeatureName = IRewindDebuggerDoubleClickHandler::ModularFeatureName;
123 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
125 Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
127   Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
130   Объявляет — TArray<FName> ClassHierarchyNames;
132   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
133   Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(ObjectId);
134   Объявляет — uint64 ClassId = ObjectInfo.ClassId;
136   Цикл с условием — while (ClassId != 0)
138     Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfo(ClassId);
139     Вызывает ClassHierarchyNames.Add(ClassInfo.Name)
140     Записывает в ClassId значение ClassInfo.SuperId
145   Объявляет — bool bHandled = false;
146   Объявляет — const int32 NumExtensions = ModularFeatures.GetModularFeatureImplementationCount(HandlerFeatureName);
148   Цикл — for (int32 HierarchyIndex = 0; HierarchyIndex < ClassHierarchyNames.Num() && !bHandled; ++HierarchyIndex)
150     Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < NumExtensions; ++ExtensionIndex)
152       Объявляет — IRewindDebuggerDoubleClickHandler* Handler = static_cast<IRewindDebuggerDoubleClickHandler*>(ModularFeatures.GetModularFeatureImplementation(HandlerFeatureName, ExtensionIndex));
153       Если (Handler->GetTargetTypeName() == ClassHierarchyNames[HierarchyIndex])
155         Если (Handler->HandleDoubleClick(RewindDebugger))
157           Записывает в bHandled значение true
158           Выходит из ближайшего цикла или switch — break;
165 Возвращает true
```

<a id="sym-64134"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetStepCommandTooltipInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 168 · function

```
FText RewindDebugger::FRewindDebuggerObjectTrack::GetStepCommandTooltipInternal(const EStepMode StepMode) const
```

AST · строки 168–177

```
171 Если (PrimaryChildTrack.IsValid())
173   Возвращает PrimaryChildTrack->GetStepCommandTooltip(StepMode)
176 Возвращает {}
```

<a id="sym-64135"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetStepFrameTimeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 179 · function

```
TOptional<double> RewindDebugger::FRewindDebuggerObjectTrack::GetStepFrameTimeInternal(const EStepMode StepMode,const FScrubTimeInformation & CurrentScrubTime) const
```

AST · строки 179–188

```
182 Если (PrimaryChildTrack.IsValid())
184   Возвращает PrimaryChildTrack->GetStepFrameTime(StepMode, CurrentScrubTime)
187 Возвращает {}
```

<a id="sym-64136"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 190 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FRewindDebuggerObjectTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 190–201

```
192 Перебор — for (const FTrackCreatorAndTrack& Creator : ChildTrackCreators)
194   Если (Creator.Track.IsValid())
196     Вызывает OutTracks.Push(Creator.Track)
200 Возвращает Children
```

<a id="sym-64137"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 203 · function

```
FName RewindDebugger::FRewindDebuggerObjectTrack::GetNameInternal() const
```

AST · строки 203–215

```
205 Если (PrimaryChildTrack.IsValid())
207   Объявляет — const FName NameOverride = PrimaryChildTrack->GetName();
208   Если (!NameOverride.IsNone())
210     Возвращает NameOverride
214 Возвращает NAME_None
```

<a id="sym-64138"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 217 · function

```
FSlateIcon RewindDebugger::FRewindDebuggerObjectTrack::GetIconInternal()
```

AST · строки 217–229

```
219 Если (PrimaryChildTrack.IsValid())
221   Объявляет — const FSlateIcon IconOverride = PrimaryChildTrack->GetIcon();
222   Если (IconOverride.IsSet())
224     Возвращает IconOverride
228 Возвращает Icon
```

<a id="sym-64139"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 231 · function

```
FText RewindDebugger::FRewindDebuggerObjectTrack::GetDisplayNameInternal() const
```

AST · строки 231–272

```
233 Если (PrimaryChildTrack.IsValid())
235   Объявляет — const FText DisplayNameOverride = PrimaryChildTrack->GetDisplayName();
236   Если (!DisplayNameOverride.IsEmpty())
238     Возвращает DisplayNameOverride
242 Если (!bDisplayNameValid)
244   Если (ObjectId.IsSet())
246     Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
247     Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession();
248     Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
249     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
251     Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(ObjectId);
253     Записывает в DisplayName значение FText::FromString(ObjectInfo.Name)
255     Если (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(ObjectId.GetMainId()))
257       Если (WorldInfo->NetMode == FWorldInfo::ENetMode::DedicatedServer)
259         Записывает в DisplayName значение FText::Format(NSLOCTEXT("RewindDebuggerTrack", " (Server)", "{0} (Server)"), FText::FromString(ObjectInfo.Name))
263   Иначе
265     Записывает в DisplayName значение FText::FromString(ObjectName)
268   Записывает в bDisplayNameValid значение true
271 Возвращает DisplayName
```

<a id="sym-64140"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 274 · function

```
uint64 RewindDebugger::FRewindDebuggerObjectTrack::GetObjectIdInternal() const
```

Возвращает результат ObjectId.GetMainId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает ObjectId.GetMainId()
```

<a id="sym-64141"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::HasDebugDataInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 279 · function

```
bool RewindDebugger::FRewindDebuggerObjectTrack::HasDebugDataInternal() const
```

AST · строки 279–286

```
281 Если (PrimaryChildTrack.IsValid())
283   Возвращает PrimaryChildTrack->HasDebugData()
285 Возвращает false
```

<a id="sym-64142"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 288 · function

```
bool RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal()
```

AST · строки 288–558

```
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerObjectTrack::UpdateInternal)
291 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
293 Объявляет — bool bChanged = false;
295 Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession();
296 Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
298 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
300 Объявляет — const TRange<double> Existence = GameplayProvider->GetObjectRecordingLifetime(ObjectId);
302 Вызывает ExistenceRange->EventWindows.SetNum(0, EAllowShrinking::No)
303 Если (Existence.HasLowerBound() && Existence.HasUpperBound())
305   Объявляет — double EndTime = Existence.GetUpperBoundValue();
306   Если (EndTime == std::numeric_limits<double>::infinity())
308     Записывает в EndTime значение GameplayProvider->GetRecordingDuration()
310   Вызывает ExistenceRange->EventWindows.Add({ Existence.GetLowerBoundValue(), EndTime, LOCTEXT("Object Existence","Object Existence"), LOCTEXT("Object Existence","Object Existence"), FLinearColor(0.1f,0.11f,0.1f) })
313 Если (!bIconSearched)
315   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerObjectTrack::FindIcon)
316   Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(ObjectId))
318     Записывает в Icon значение GameplayProvider->FindIconForClass(ObjectInfo->ClassId)
321   Если (!Icon.IsSet())
323     Записывает в Icon значение FSlateIconFinder::FindIconForClass(UObject::StaticClass())
325   Записывает в bIconSearched значение true
326   Записывает в bChanged значение true
330 Объявляет — TArray<FObjectId, TInlineAllocator<32>> FoundObjects;
332 Вызывает FoundObjects.Add(ObjectId)
335 Вызывает PrimaryChildTrack.Reset()
337 Перебор — for (FTrackCreatorAndTrack& CreatorAndTrack : ChildTrackCreators)
339   Объявляет — const bool bHasDebugInfo = CreatorAndTrack.Creator->HasDebugInfo(ObjectId);
341   Если (CreatorAndTrack.Track.IsValid())
343     Если (!bHasDebugInfo)
345       Записывает в bChanged значение true
346       Вызывает CreatorAndTrack.Track.Reset()
349   Иначе
351     Если (bHasDebugInfo)
353       Записывает в bChanged значение true
354       Записывает в CreatorAndTrack.Track значение CreatorAndTrack.Creator->CreateTrack(ObjectId)
358   Если (CreatorAndTrack.Track.IsValid() && CreatorAndTrack.Creator->IsCreatingPrimaryChildTrack())
361     Вызывает ensureMsgf(!PrimaryChildTrack.IsValid(), TEXT("Multiple primary tracks is not supported yet."))
362     Записывает в PrimaryChildTrack значение CreatorAndTrack.Track
364     Вызывает PrimaryChildTrack->SetHiddenFlag(ETrackHiddenFlags::HiddenByCode)
370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerObjectTrack::UpdateInternal_AddViews)
372 Если (TArray<const TCHAR*> TypeNames; GetTypeHierarchyNames(ObjectId, *Session, TypeNames))
374   Вызывает FRewindDebuggerViewCreators::EnumerateCreators([ObjectId = ObjectId.GetMainId(), &Children = Children, &bChanged, &TypeNames](const IRewindDebuggerViewCreator* Creator) { const int32 FoundIndex = Children.FindLastByPredicate([Creator](const TSharedPtr<FRewindDebuggerTrack>& Track) { return Track->GetName() == Creator->GetName(); }); const bool bHasDebugInfo = Creator->HasDebugInfo(ObjectId) && TypeNames.FindByPredicate([TargetTypeName = Creator->GetTargetTypeName()](const TCHAR* TypeName) { return TargetTypeName == TypeName; }); if (FoundIndex >= 0) { if (!bHasDebugInfo) { bChanged = true; Children.RemoveAt(FoundIndex); } } else { if (bHasDebugInfo) { bChanged = true; const TSharedPtr<FRewindDebuggerTrack> Track = MakeShared<FRewindDebuggerFallbackTrack>(ObjectId, Creator); Children.Add(Track); } } })
404 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerObjectTrack::UpdateInternal_AddChildComponents)
406 Объявляет — TRange<double> ViewRange = RewindDebugger->GetCurrentViewRange();
408 Объявляет — auto AddChildObject = [this, &FoundObjects, &bChanged, &ViewRange, GameplayProvider](const FObjectId& SubObjectId) { const TRange<double> Lifetime = GameplayProvider->GetObjectRecordingLifetime(SubObjectId); const TRange<double> Overlap = TRange<double>::Intersection(Lifetime, ViewRange); // only display the track if the lifetime of the object and the view range overlap if (!Overlap.IsEmpty()) { const int32 FoundIndex = Children.FindLastByPredicate([SubObjectId](const TSharedPtr<FRewindDebuggerTrack>& Track) { return Track->GetAssociatedObjectId() == SubObjectId; }); if (FoundIndex == INDEX_NONE) { const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(SubObjectId); Children.Add(MakeShared<FRewindDebuggerObjectTrack>(SubObjectId, ObjectInfo.Name)); bChanged = true; } FoundObjects.Add(FObjectId{SubObjectId}); } };
431 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
432 Вызывает GameplayProvider->EnumerateSubobjects(ObjectId, [this, AddChildObject](const FObjectId& SubObjectId) { AddChildObject(SubObjectId); })
437 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
442   Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(ObjectId))
444     Если (const FClassInfo* LevelSequenceActorClassInfo = GameplayProvider->FindClassInfo(*ALevelSequenceActor::StaticClass()->GetPathName()))
446       Объявляет — const uint64 LevelSequenceActorClassId = LevelSequenceActorClassInfo->Id;
447       Объявляет — bool bIsLevelSequenceActor = false;
449       Объявляет — uint64 ClassId = ObjectInfo->ClassId;
450       Цикл с условием — while (ClassId != FObjectId::InvalidId)
452         Если (ClassId == LevelSequenceActorClassId)
454           Записывает в bIsLevelSequenceActor значение true
455           Выходит из ближайшего цикла или switch — break;
457         Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfo(ClassId);
458         Записывает в ClassId значение ClassInfo.SuperId
461       Если (bIsLevelSequenceActor)
463         Объявляет — const ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(FObjectTrace::GetObjectFromId(ObjectId.GetMainId()));
464         Если (LevelSequenceActor)
466           Объявляет — const FObjectId LevelSequenceObjectId(FObjectTrace::GetObjectId(LevelSequenceActor->LevelSequenceAsset));
467           Вызывает AddChildObject(LevelSequenceObjectId)
476 Если (bAddController)
478   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerObjectTrack::FindController)
479   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
481   Если (uint64 ControllerId = GameplayProvider->FindPossessingController(ObjectId.GetMainId(), RewindDebugger->CurrentTraceTime()))
483     Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(ControllerId);
484     Объявляет — const int32 FoundIndex = Children.FindLastByPredicate([ObjectInfo](const TSharedPtr<FRewindDebuggerTrack>& Track) { return Track->GetAssociatedObjectId() == ObjectInfo.GetId(); });
489     Если (FoundIndex < 0)
491       Записывает в bChanged значение true
492       Вызывает Children.Add(MakeShared<FRewindDebuggerObjectTrack>(ObjectInfo.GetId(), ObjectInfo.Name))
495     Вызывает FoundObjects.Add(FObjectId{ControllerId})
500 Цикл — for (int Index = Children.Num() - 1; Index >= 0; Index--)
502   Если (!FoundObjects.Contains(Children[Index]->GetAssociatedObjectId()))
504     Записывает в bChanged значение true
505     Вызывает Children.RemoveAt(Index)
509 Если (bChanged)
511   Объявляет — const URewindDebuggerSettings* UserSettings = GetDefault<URewindDebuggerSettings>();
512   Если (UserSettings->ObjectTrackSortMode == ERewindDebuggerObjectSortMode::Name)
516     Вызывает Children.Sort([](const TSharedPtr<FRewindDebuggerTrack>& A, const TSharedPtr<FRewindDebuggerTrack>& B) { return A->GetDisplayName().ToString() < B->GetDisplayName().ToString(); })
521   Иначе
524     Вызывает Children.Sort([](const TSharedPtr<FRewindDebuggerTrack>& A, const TSharedPtr<FRewindDebuggerTrack>& B) { return A->GetUObjectId() < B->GetUObjectId(); })
532 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerObjectTrack::UpdateChilden)
533 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Child : Children)
535   Если (Child->Update())
537     Вызывает UE_LOGF(LogRewindDebugger, Verbose, "List changed by: '%ls'", *Child->GetDisplayName().ToString())
538     Записывает в bChanged значение true
543 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebuggerObjectTrack::UpdateTrackChilden)
544 Перебор — for (FTrackCreatorAndTrack& Creator : ChildTrackCreators)
546   Если (Creator.Track.IsValid())
548     Если (Creator.Track->Update())
550       Вызывает UE_LOGF(LogRewindDebugger, Verbose, "List changed by: '%ls'", *Creator.Track->GetDisplayName().ToString())
551       Записывает в bChanged значение true
557 Возвращает bChanged
```

<a id="sym-64143"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 375 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0502(const IRewindDebuggerViewCreator* Creator)
```

Лямбда AST · строки 375–398

```
374 Захват лямбды — [ObjectId = ObjectId.GetMainId(), &Children = Children, &bChanged, &TypeNames]
376 Объявляет — const int32 FoundIndex = Children.FindLastByPredicate([Creator](const TSharedPtr<FRewindDebuggerTrack>& Track) { return Track->GetName() == Creator->GetName(); });
378 Объявляет — const bool bHasDebugInfo = Creator->HasDebugInfo(ObjectId) && TypeNames.FindByPredicate([TargetTypeName = Creator->GetTargetTypeName()](const TCHAR* TypeName) { return TargetTypeName == TypeName; });
381 Если (FoundIndex >= 0)
383   Если (!bHasDebugInfo)
385     Записывает в bChanged значение true
386     Вызывает Children.RemoveAt(FoundIndex)
389 Иначе
391   Если (bHasDebugInfo)
393     Записывает в bChanged значение true
394     Объявляет — const TSharedPtr<FRewindDebuggerTrack> Track = MakeShared<FRewindDebuggerFallbackTrack>(ObjectId, Creator);
395     Вызывает Children.Add(Track)
```

<a id="sym-64144"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0502::__anon25df5fff0602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 376 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0502::__anon25df5fff0602(const TSharedPtr<FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [Creator]
376 Возвращает Track->GetName() == Creator->GetName()
```

<a id="sym-64145"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0502::__anon25df5fff0702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 379 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0502::__anon25df5fff0702(const TCHAR* TypeName)
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — [TargetTypeName = Creator->GetTargetTypeName()]
379 Возвращает TargetTypeName == TypeName
```

<a id="sym-64146"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 409 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0802(const FObjectId& SubObjectId)
```

Лямбда AST · строки 409–429

```
408 Захват лямбды — [this, &FoundObjects, &bChanged, &ViewRange, GameplayProvider]
410 Объявляет — const TRange<double> Lifetime = GameplayProvider->GetObjectRecordingLifetime(SubObjectId);
411 Объявляет — const TRange<double> Overlap = TRange<double>::Intersection(Lifetime, ViewRange);
413 Если (!Overlap.IsEmpty())
415   Объявляет — const int32 FoundIndex = Children.FindLastByPredicate([SubObjectId](const TSharedPtr<FRewindDebuggerTrack>& Track) { return Track->GetAssociatedObjectId() == SubObjectId; });
420   Если (FoundIndex == INDEX_NONE)
422     Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(SubObjectId);
423     Вызывает Children.Add(MakeShared<FRewindDebuggerObjectTrack>(SubObjectId, ObjectInfo.Name))
424     Записывает в bChanged значение true
427   Вызывает FoundObjects.Add(FObjectId{SubObjectId})
```

<a id="sym-64147"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0802::__anon25df5fff0902

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 416 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0802::__anon25df5fff0902(const TSharedPtr<FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [SubObjectId]
417 Возвращает Track->GetAssociatedObjectId() == SubObjectId
```

<a id="sym-64148"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0a02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 433 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0a02(const FObjectId& SubObjectId)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this, AddChildObject]
434 Вызывает AddChildObject(SubObjectId)
```

<a id="sym-64149"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0b02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 485 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0b02(const TSharedPtr<FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 485–487

```
484 Захват лямбды — [ObjectInfo]
486 Возвращает Track->GetAssociatedObjectId() == ObjectInfo.GetId()
```

<a id="sym-64150"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0c02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 517 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0c02(const TSharedPtr<FRewindDebuggerTrack>& A, const TSharedPtr<FRewindDebuggerTrack>& B)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — []
518 Возвращает A->GetDisplayName().ToString() < B->GetDisplayName().ToString()
```

<a id="sym-64151"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0d02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.cpp, строка 525 · function

```
RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal::__anon25df5fff0d02(const TSharedPtr<FRewindDebuggerTrack>& A, const TSharedPtr<FRewindDebuggerTrack>& B)
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — []
526 Возвращает A->GetUObjectId() < B->GetUObjectId()
```

<a id="sym-64152"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 23 · prototype

```
RewindDebugger::FRewindDebuggerObjectTrack::FRewindDebuggerObjectTrack(const FObjectId & InObjectId,const FString & InObjectName,bool bInAddController=false)
```

[Разбор связанной реализации](symbols-0065.md#sym-64126)

<a id="sym-64153"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetExistenceRange

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 25 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> RewindDebugger::FRewindDebuggerObjectTrack::GetExistenceRange() const
```

AST · строки 25–28

```
27 Возвращает ExistenceRange
```

<a id="sym-64154"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 31 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerObjectTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64130)

<a id="sym-64155"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 32 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerObjectTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64131)

<a id="sym-64156"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 33 · prototype

```
bool RewindDebugger::FRewindDebuggerObjectTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64142)

<a id="sym-64157"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 34 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FRewindDebuggerObjectTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64136)

<a id="sym-64158"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 35 · prototype

```
FName RewindDebugger::FRewindDebuggerObjectTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64137)

<a id="sym-64159"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 36 · prototype

```
FSlateIcon RewindDebugger::FRewindDebuggerObjectTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64138)

<a id="sym-64160"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 37 · prototype

```
FText RewindDebugger::FRewindDebuggerObjectTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64139)

<a id="sym-64161"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 38 · prototype

```
uint64 RewindDebugger::FRewindDebuggerObjectTrack::GetObjectIdInternal() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64140)

<a id="sym-64162"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::HasDebugDataInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 39 · prototype

```
bool RewindDebugger::FRewindDebuggerObjectTrack::HasDebugDataInternal() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64141)

<a id="sym-64163"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 40 · prototype

```
bool RewindDebugger::FRewindDebuggerObjectTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64133)

<a id="sym-64164"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetStepCommandTooltipInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 41 · prototype

```
FText RewindDebugger::FRewindDebuggerObjectTrack::GetStepCommandTooltipInternal(EStepMode) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64134)

<a id="sym-64165"></a>

## RewindDebugger::FRewindDebuggerObjectTrack::GetStepFrameTimeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerObjectTrack.h, строка 42 · prototype

```
TOptional<double> RewindDebugger::FRewindDebuggerObjectTrack::GetStepFrameTimeInternal(EStepMode,const FScrubTimeInformation &) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64135)

<a id="sym-64166"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 27 · function

```
UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls(const FName & InStatusBarId,const TSharedRef<TraceBasedDebuggers::FRemoteSessionsManager> & InRemoteSessionManager,const FGuid & InDebuggerId,const FLogCategoryBase & InLogCategory)
```

AST · строки 27–80

```
31 Инициализирует — : FRecordingControls(InStatusBarId, InRemoteSessionManager, InDebuggerId, InLogCategory)
33 Записывает в StartRecordingBrush значение FRewindDebuggerStyle::Get().GetBrush("RewindDebugger.StartRecording")
34 Записывает в StopRecordingBrush значение FRewindDebuggerStyle::Get().GetBrush("RewindDebugger.StopRecording")
35 Записывает в StatusBarRecordingBrush значение FRewindDebuggerStyle::Get().GetBrush("RewindDebugger.StartRecording.StatusBar")
36 Записывает в RecordingSessionIcon значение FSlateIcon("RewindDebuggerStyle", FName("RewindDebugger.StartRecording"), FName("RewindDebugger.StartRecording"))
38 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
39   Записывает в TraceRelayTransportInstanceWeakPtr значение FRewindDebuggerEngineEditorBridge::Get().GetTraceRelayTransportInstance().ToWeakPtr()
43 Если (!UToolMenus::Get()->IsMenuRegistered(RecordingOptionsMenuName))
45   Объявляет — UToolMenu* OptionsMenu = UToolMenus::Get()->RegisterMenu(RecordingOptionsMenuName, FRecordingControls::BaseRecordingOptionsMenuName);
46   Объявляет — FToolMenuSection& ActionsSection = OptionsMenu->FindOrAddSection("FolderActions", LOCTEXT("FolderOptionsLabel", "Folder Actions"));
47   Вызывает ActionsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "OpenRecordingsFolder", LOCTEXT("OpenRecordingsFolderLabel", "Open Recordings Folder"), LOCTEXT("OpenRecordingsFolderTooltip", "Open trace analysis recordings folder"), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.OpenRecordingDirectory"), FUIAction(FExecuteAction::CreateLambda([]() { if (const TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager()) { FPlatformProcess::ExploreFolder(*TraceSessionsManager->GetSaveDirPath()); } })) ))
60   Вызывает ActionsSection.AddEntry(FToolMenuEntry::InitMenuEntry( "DeleteAllRecordings", LOCTEXT("DeleteAllRecordingsLabel", "Delete Old Recordings"), LOCTEXT("DeleteAllRecordingsTooltip", "Delete all old trace analysis files"), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.DeleteOldTraces"), FUIAction(FExecuteAction::CreateLambda([]() { if (const TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager()) { const FString Dir = TraceSessionsManager->GetSaveDirPath(); TArray<FString> Files; IFileManager::Get().FindFiles(Files, *Dir, TEXT("utrace")); for (const FString& File : Files) { IFileManager::Get().Delete(*FString::Printf(TEXT("%s/%s"), *Dir, *File)); } } })) ))
```

<a id="sym-64167"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls::__anon9a96cd440102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 53 · function

```
UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls::__anon9a96cd440102()
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — []
54 Если (const TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
56   Вызывает FPlatformProcess::ExploreFolder(*TraceSessionsManager->GetSaveDirPath())
```

<a id="sym-64168"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls::__anon9a96cd440202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 66 · function

```
UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls::__anon9a96cd440202()
```

Лямбда AST · строки 66–77

```
65 Захват лямбды — []
67 Если (const TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
69   Объявляет — const FString Dir = TraceSessionsManager->GetSaveDirPath();
70   Объявляет — TArray<FString> Files;
71   Вызывает IFileManager::Get().FindFiles(Files, *Dir, TEXT("utrace"))
72   Перебор — for (const FString& File : Files)
74     Вызывает IFileManager::Get().Delete(*FString::Printf(TEXT("%s/%s"), *Dir, *File))
```

<a id="sym-64169"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 82 · function

```
bool UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingLocalSession() const
```

AST · строки 82–91

```
84 Объявляет — using namespace UE::TraceBasedDebuggers;
85 Если (const TSharedPtr<FSessionInfo> SessionInfo = GetLocalSessionInfo())
87   Возвращает SessionInfo->IsRecording(DebuggerGuid)
90 Возвращает false
```

<a id="sym-64170"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetLocalSessionInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 93 · function

```
TSharedPtr<TraceBasedDebuggers::FSessionInfo> UE::RewindDebugger::FDebuggerRecordingControls::GetLocalSessionInfo() const
```

AST · строки 93–112

```
95 Объявляет — using namespace UE::TraceBasedDebuggers;
96 Объявляет — TSharedPtr<FSessionInfo> LocalSessionInfo;
97 Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = RemoteSessionManagerWeakPtr.Pin())
99   Вызывает RemoteSessionManager->EnumerateActiveSessions([&LocalSessionInfo](const TSharedRef<FSessionInfo>& InSessionInfoRef) { bool bKeepIterating = true; if (InSessionInfoRef->SessionName == FRemoteSessionsManager::LocalEditorSessionName) { LocalSessionInfo = InSessionInfoRef; bKeepIterating = false; } return bKeepIterating; })
111 Возвращает LocalSessionInfo
```

<a id="sym-64171"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetLocalSessionInfo::__anon9a96cd440302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 100 · function

```
UE::RewindDebugger::FDebuggerRecordingControls::GetLocalSessionInfo::__anon9a96cd440302(const TSharedRef<FSessionInfo>& InSessionInfoRef)
```

Лямбда AST · строки 100–108

```
99 Захват лямбды — [&LocalSessionInfo]
101 Объявляет — bool bKeepIterating = true;
102 Если (InSessionInfoRef->SessionName == FRemoteSessionsManager::LocalEditorSessionName)
104   Записывает в LocalSessionInfo значение InSessionInfoRef
105   Записывает в bKeepIterating значение false
107 Возвращает bKeepIterating
```

<a id="sym-64172"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetControlsConfig

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 114 · function

```
TraceBasedDebuggers::FRecordingControlsConfig UE::RewindDebugger::FDebuggerRecordingControls::GetControlsConfig() const
```

AST · строки 114–121

```
116 Возвращает { .OptionsMenuName = RecordingOptionsMenuName, .bHasRecordingLabel = false, .SectionInsertPosition = FToolMenuInsert("PlaybackControls", EToolMenuInsertType::After), }
```

<a id="sym-64173"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::AddToMenuInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 123 · function

```
void UE::RewindDebugger::FDebuggerRecordingControls::AddToMenuInternal(FToolMenuSection & InSection)
```

AST · строки 123–128

```
125 Объявляет — FToolMenuEntry Separator = FToolMenuEntry::InitSeparator(NAME_None);
126 Записывает в Separator.InsertPosition значение FToolMenuInsert("AvailableSessions", EToolMenuInsertType::Before)
127 Вызывает InSection.AddEntry(Separator)
```

<a id="sym-64174"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 130 · function

```
TSharedRef<SWidget> UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector()
```

AST · строки 130–166

```
132 Возвращает SNew(SComboButton) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar").ComboButtonStyle) .OnGetMenuContent(FOnGetContent::CreateSPLambda(this, [this]() { return GenerateTargetSessionDropdown(); })) .HasDownArrow(true) .ToolTipText(MakeAttributeSPLambda(this, [this]() -> FText { if (const TSharedPtr<TraceBasedDebuggers::FSessionInfo> SessionInfo = GetCurrentSessionInfo()) { return FText::Format(LOCTEXT("SessionSelectorCurrentTarget", "Target: {0}"), FText::AsCultureInvariant(SessionInfo->SessionName)); } return LOCTEXT("SessionSelectorNoTarget", "No target session selected\nOpen to select a session"); })) .ButtonContent() [ SNew(SImage) .Image(FRewindDebuggerStyle::Get().GetBrush("RewindDebugger.ConnectToSession")) .ColorAndOpacity(MakeAttributeSPLambda(this, [this]() -> FSlateColor { if (const TSharedPtr<TraceBasedDebuggers::FSessionInfo> SessionInfo = GetCurrentSessionInfo()) { // Accent color only for non-editor targets (standalone, game, device) if (SessionInfo->BuildTargetType != EBuildTargetType::Editor) { return FStyleColors::AccentBlue; } } return FSlateColor::UseStyle(); })) ]
```

<a id="sym-64175"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector::__anon9a96cd440402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 136 · function

```
UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector::__anon9a96cd440402()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Возвращает GenerateTargetSessionDropdown()
```

<a id="sym-64176"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector::__anon9a96cd440502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 141 · function

```
FText UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector::__anon9a96cd440502()
```

Лямбда AST · строки 141–147

```
140 Захват лямбды — [this]
142 Если (const TSharedPtr<TraceBasedDebuggers::FSessionInfo> SessionInfo = GetCurrentSessionInfo())
144   Возвращает FText::Format(LOCTEXT("SessionSelectorCurrentTarget", "Target: {0}"), FText::AsCultureInvariant(SessionInfo->SessionName))
146 Возвращает LOCTEXT("SessionSelectorNoTarget", "No target session selected\nOpen to select a session")
```

<a id="sym-64177"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector::__anon9a96cd440602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 153 · function

```
FSlateColor UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector::__anon9a96cd440602()
```

Лямбда AST · строки 153–164

```
152 Захват лямбды — [this]
154 Если (const TSharedPtr<TraceBasedDebuggers::FSessionInfo> SessionInfo = GetCurrentSessionInfo())
157   Если (SessionInfo->BuildTargetType != EBuildTargetType::Editor)
159     Возвращает FStyleColors::AccentBlue
163 Возвращает FSlateColor::UseStyle()
```

<a id="sym-64178"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetSaveDirPath

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 168 · function

```
FString UE::RewindDebugger::FDebuggerRecordingControls::GetSaveDirPath() const
```

AST · строки 168–175

```
170 Если (const TSharedPtr<TraceBasedDebuggers::FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
172   Возвращает TraceSessionsManager->GetSaveDirPath()
174 Возвращает TEXT("")
```

<a id="sym-64179"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::CanStartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 177 · function

```
bool UE::RewindDebugger::FDebuggerRecordingControls::CanStartRecordingLocalSession() const
```

AST · строки 177–184

```
179 Объявляет — using namespace UE::TraceBasedDebuggers;
180 Объявляет — const TSharedPtr<FSessionInfo> LocalSessionInfo = GetLocalSessionInfo();
181 Возвращает LocalSessionInfo && !LocalSessionInfo->IsRecording(DebuggerGuid) && IsRecordingAvailableForSessionInternal(LocalSessionInfo.ToSharedRef())
```

<a id="sym-64180"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::StartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 186 · function

```
void UE::RewindDebugger::FDebuggerRecordingControls::StartRecordingLocalSession()
```

AST · строки 186–198

```
188 Объявляет — using namespace UE::TraceBasedDebuggers;
189 Если (const TSharedPtr<FSessionInfo> LocalSessionInfo = GetLocalSessionInfo())
191   Если (!LocalSessionInfo->IsRecording(DebuggerGuid))
193     Вызывает ToggleRecordingState(LocalSessionInfo.ToSharedRef())
196   Вызывает SelectTargetSession(LocalSessionInfo->InstanceId)
```

<a id="sym-64181"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::StopRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 200 · function

```
void UE::RewindDebugger::FDebuggerRecordingControls::StopRecordingLocalSession()
```

AST · строки 200–209

```
202 Объявляет — using namespace TraceBasedDebuggers;
203 Объявляет — const TSharedPtr<FSessionInfo> LocalSessionInfo = GetLocalSessionInfo();
204 Если (LocalSessionInfo && LocalSessionInfo->IsRecording(DebuggerGuid))
207   Вызывает ToggleRecordingState(LocalSessionInfo.ToSharedRef())
```

<a id="sym-64182"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetTransportModeOverrideForTargetTypeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 211 · function

```
UE::TraceBasedDebuggers::ETraceTransportMode UE::RewindDebugger::FDebuggerRecordingControls::GetTransportModeOverrideForTargetTypeInternal(const EBuildTargetType InBuildTarget) const
```

AST · строки 211–214

```
213 Возвращает URewindDebuggerSettings::Get().GetTransportModeForTargetType(InBuildTarget)
```

<a id="sym-64183"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_RelayInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 216 · function

```
bool UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_RelayInternal(const FGuid & InSessionId)
```

AST · строки 216–223

```
218 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS
219   Возвращает FRewindDebugger::Instance()->ConnectToLiveSession_Relay(InSessionId)
220   Ветка препроцессора — #else
221     Возвращает false
```

<a id="sym-64184"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_DirectInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 225 · function

```
bool UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_DirectInternal(const FGuid & InSessionId)
```

AST · строки 225–232

```
227 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS
228   Возвращает FRewindDebugger::Instance()->ConnectToLiveSession_Direct(InSessionId)
229   Ветка препроцессора — #else
230     Возвращает false
```

<a id="sym-64185"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingAvailableForSessionInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 234 · function

```
bool UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingAvailableForSessionInternal(const TSharedRef<TraceBasedDebuggers::FSessionInfo> & InSessionInfo) const
```

AST · строки 234–239

```
236 Возвращает (InSessionInfo->BuildTargetType == EBuildTargetType::Editor && (FRewindDebugger::Instance()->IsPIEStarted())) || InSessionInfo->BuildTargetType != EBuildTargetType::Editor
```

<a id="sym-64186"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::ShouldFilterOutSessionInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 241 · function

```
bool UE::RewindDebugger::FDebuggerRecordingControls::ShouldFilterOutSessionInternal(const TSharedRef<TraceBasedDebuggers::FSessionInfo> & InSessionInfo) const
```

AST · строки 241–246

```
244 Возвращает (InSessionInfo->InstanceId != TraceBasedDebuggers::FRemoteSessionsManager::LocalEditorSessionID && InSessionInfo->BuildTargetType == EBuildTargetType::Editor)
```

<a id="sym-64187"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::BuildStartRecordingParamsInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 248 · function

```
TNotNull<TUniquePtr<TraceBasedDebuggers::FStartRecordingCommandMessage>> UE::RewindDebugger::FDebuggerRecordingControls::BuildStartRecordingParamsInternal()
```

AST · строки 248–251

```
250 Возвращает MakeUnique<FStartRecordingCommand>()
```

<a id="sym-64188"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::SendStartRecordingCommandInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 253 · function

```
void UE::RewindDebugger::FDebuggerRecordingControls::SendStartRecordingCommandInternal(const FMessageAddress & InAddress,TUniquePtr<TraceBasedDebuggers::FStartRecordingCommandMessage> InStartRecordingCommand)
```

AST · строки 253–260

```
255 Если (const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> SessionsManager = RemoteSessionManagerWeakPtr.Pin())
257   Объявляет — const FStartRecordingCommand* StartRecordingCommand = static_cast<FStartRecordingCommand*>(InStartRecordingCommand.Get());
258   Вызывает SessionsManager->SendCommand(InAddress, *StartRecordingCommand)
```

<a id="sym-64189"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::SendStopRecordingCommandInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 262 · function

```
void UE::RewindDebugger::FDebuggerRecordingControls::SendStopRecordingCommandInternal(const FMessageAddress & InAddress)
```

AST · строки 262–268

```
264 Если (const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> SessionsManager = RemoteSessionManagerWeakPtr.Pin())
266   Вызывает SessionsManager->SendCommand(InAddress, FStopRecordingCommand{})
```

<a id="sym-64190"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::OnToggleRecordingStateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 270 · function

```
void UE::RewindDebugger::FDebuggerRecordingControls::OnToggleRecordingStateInternal(const TSharedRef<TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

Передаёт управление ToggleSingleSessionRecordingState с аргументами InSessionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает ToggleSingleSessionRecordingState(InSessionInfo)
```

<a id="sym-64191"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::CloseSessionByRemoteSessionIDInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 275 · function

```
void UE::RewindDebugger::FDebuggerRecordingControls::CloseSessionByRemoteSessionIDInternal(const FGuid & InSessionId)
```

AST · строки 275–280

```
277 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS
278   Вызывает FRewindDebugger::Instance()->ClearAnalysisSessionLinkedToRemoteSessionID(InSessionId)
```

<a id="sym-64192"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetCurrentSessionDescriptorInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.cpp, строка 282 · function

```
const TraceBasedDebuggers::FTraceSessionDescriptor & UE::RewindDebugger::FDebuggerRecordingControls::GetCurrentSessionDescriptorInternal()
```

Границы Ctags · строки 282–287

```
284 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS
285   Возвращает FRewindDebugger::Instance()->GetCurrentSessionDescriptor()
```

<a id="sym-64193"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 12 · prototype

```
UE::RewindDebugger::FDebuggerRecordingControls::FDebuggerRecordingControls(const FName & InStatusBarId,const TSharedRef<TraceBasedDebuggers::FRemoteSessionsManager> & InRemoteSessionManager,const FGuid & InDebuggerId,const FLogCategoryBase & InLogCategory)
```

[Разбор связанной реализации](symbols-0065.md#sym-64166)

<a id="sym-64194"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 18 · prototype

```
bool UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingLocalSession() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64169)

<a id="sym-64195"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::CanStartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 20 · prototype

```
bool UE::RewindDebugger::FDebuggerRecordingControls::CanStartRecordingLocalSession() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64179)

<a id="sym-64196"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::StartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 23 · prototype

```
void UE::RewindDebugger::FDebuggerRecordingControls::StartRecordingLocalSession()
```

[Разбор связанной реализации](symbols-0065.md#sym-64180)

Комментарий исходника

```
Starts recording in the local session and makes it the selected session.
```

<a id="sym-64197"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::StopRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 25 · prototype

```
void UE::RewindDebugger::FDebuggerRecordingControls::StopRecordingLocalSession()
```

[Разбор связанной реализации](symbols-0065.md#sym-64181)

<a id="sym-64198"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetLocalSessionInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 28 · prototype

```
TSharedPtr<TraceBasedDebuggers::FSessionInfo> UE::RewindDebugger::FDebuggerRecordingControls::GetLocalSessionInfo() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64170)

<a id="sym-64199"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetControlsConfig

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 30 · prototype

```
TraceBasedDebuggers::FRecordingControlsConfig UE::RewindDebugger::FDebuggerRecordingControls::GetControlsConfig() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64172)

<a id="sym-64200"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::RewindDebugger::FDebuggerRecordingControls::GenerateTargetSessionSelector()
```

[Разбор связанной реализации](symbols-0065.md#sym-64174)

<a id="sym-64201"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::AddToMenuInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 32 · prototype

```
void UE::RewindDebugger::FDebuggerRecordingControls::AddToMenuInternal(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0065.md#sym-64173)

<a id="sym-64202"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetSaveDirPath

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 33 · prototype

```
FString UE::RewindDebugger::FDebuggerRecordingControls::GetSaveDirPath() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64178)

<a id="sym-64203"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetTransportModeOverrideForTargetTypeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 35 · prototype

```
UE::TraceBasedDebuggers::ETraceTransportMode UE::RewindDebugger::FDebuggerRecordingControls::GetTransportModeOverrideForTargetTypeInternal(EBuildTargetType InBuildTarget) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64182)

<a id="sym-64204"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_RelayInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 36 · prototype

```
bool UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_RelayInternal(const FGuid & InSessionId)
```

[Разбор связанной реализации](symbols-0065.md#sym-64183)

<a id="sym-64205"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_DirectInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 37 · prototype

```
bool UE::RewindDebugger::FDebuggerRecordingControls::ConnectToLiveSession_DirectInternal(const FGuid & InSessionId)
```

[Разбор связанной реализации](symbols-0065.md#sym-64184)

<a id="sym-64206"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingAvailableForSessionInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 38 · prototype

```
bool UE::RewindDebugger::FDebuggerRecordingControls::IsRecordingAvailableForSessionInternal(const TSharedRef<TraceBasedDebuggers::FSessionInfo> & InSessionInfo) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64185)

<a id="sym-64207"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::ShouldFilterOutSessionInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 39 · prototype

```
bool UE::RewindDebugger::FDebuggerRecordingControls::ShouldFilterOutSessionInternal(const TSharedRef<TraceBasedDebuggers::FSessionInfo> & InSessionInfo) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64186)

<a id="sym-64208"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::BuildStartRecordingParamsInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 41 · prototype

```
TNotNull<TUniquePtr<TraceBasedDebuggers::FStartRecordingCommandMessage>> UE::RewindDebugger::FDebuggerRecordingControls::BuildStartRecordingParamsInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64187)

<a id="sym-64209"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::SendStartRecordingCommandInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 42 · prototype

```
void UE::RewindDebugger::FDebuggerRecordingControls::SendStartRecordingCommandInternal(const FMessageAddress & InAddress,TUniquePtr<TraceBasedDebuggers::FStartRecordingCommandMessage> InStartRecordingCommand)
```

[Разбор связанной реализации](symbols-0065.md#sym-64188)

<a id="sym-64210"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::SendStopRecordingCommandInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 43 · prototype

```
void UE::RewindDebugger::FDebuggerRecordingControls::SendStopRecordingCommandInternal(const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-0065.md#sym-64189)

<a id="sym-64211"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::OnToggleRecordingStateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 45 · prototype

```
void UE::RewindDebugger::FDebuggerRecordingControls::OnToggleRecordingStateInternal(const TSharedRef<TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-0065.md#sym-64190)

<a id="sym-64212"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::CloseSessionByRemoteSessionIDInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 46 · prototype

```
void UE::RewindDebugger::FDebuggerRecordingControls::CloseSessionByRemoteSessionIDInternal(const FGuid & InSessionId)
```

[Разбор связанной реализации](symbols-0065.md#sym-64191)

<a id="sym-64213"></a>

## UE::RewindDebugger::FDebuggerRecordingControls::GetCurrentSessionDescriptorInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerRecordingControls.h, строка 47 · prototype

```
const TraceBasedDebuggers::FTraceSessionDescriptor & UE::RewindDebugger::FDebuggerRecordingControls::GetCurrentSessionDescriptorInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64192)

<a id="sym-64214"></a>

## URewindDebuggerProjectSettings::URewindDebuggerProjectSettings

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 15 · function

```
URewindDebuggerProjectSettings::URewindDebuggerProjectSettings()
```

AST · строки 15–18

```
17 Вызывает SelectorAllowedTypes.Add(FSoftClassPath(AActor::StaticClass()))
```

<a id="sym-64215"></a>

## URewindDebuggerProjectSettings::GetCategoryName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 20 · function

```
FName URewindDebuggerProjectSettings::GetCategoryName() const
```

AST · строки 20–23

```
22 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-64216"></a>

## URewindDebuggerSettings::URewindDebuggerSettings

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 25 · function

```
URewindDebuggerSettings::URewindDebuggerSettings()
```

AST · строки 25–36

```
26 Инициализирует — : CameraMode(ERewindDebuggerCameraMode::Replay) , bShouldAutoEject(false) , bShouldAutoRecordOnPIE(false) , GameServerDataTransportMode(UE::TraceBasedDebuggers::ETraceTransportMode::Direct) , GameClientDataTransportMode(UE::TraceBasedDebuggers::ETraceTransportMode::Direct)
32 Записывает в OnPreExitHandle значение FCoreDelegates::OnPreExit.AddLambda([]() { GetMutableDefault<URewindDebuggerSettings>()->SaveConfig(); })
```

<a id="sym-64217"></a>

## URewindDebuggerSettings::URewindDebuggerSettings::__anon7abe63e40102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 33 · function

```
URewindDebuggerSettings::URewindDebuggerSettings::__anon7abe63e40102()
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — []
34 Вызывает GetMutableDefault<URewindDebuggerSettings>()->SaveConfig()
```

<a id="sym-64218"></a>

## URewindDebuggerSettings::~URewindDebuggerSettings

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 38 · function

```
URewindDebuggerSettings::~URewindDebuggerSettings()
```

Передаёт управление FCoreDelegates::OnPreExit.Remove с аргументами OnPreExitHandle. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FCoreDelegates::OnPreExit.Remove(OnPreExitHandle)
```

<a id="sym-64219"></a>

## URewindDebuggerProjectSettings::GetSectionDescription

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 45 · function

```
FText URewindDebuggerProjectSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "RewindDebuggerProjectSettingsDescription", "Configure project options for the Rewind Debugger.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("RewindDebuggerProjectSettingsDescription", "Configure project options for the Rewind Debugger.")
```

<a id="sym-64220"></a>

## URewindDebuggerSettings::GetSectionText

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 50 · function

```
FText URewindDebuggerSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "RewindDebuggerSettingsName", "Rewind Debugger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("RewindDebuggerSettingsName", "Rewind Debugger")
```

<a id="sym-64221"></a>

## URewindDebuggerSettings::GetSectionDescription

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 55 · function

```
FText URewindDebuggerSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "RewindDebuggerSettingsDescription", "Configure user options for the Rewind Debugger.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("RewindDebuggerSettingsDescription", "Configure user options for the Rewind Debugger.")
```

<a id="sym-64222"></a>

## URewindDebuggerSettings::GetCategoryName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 62 · function

```
FName URewindDebuggerSettings::GetCategoryName() const
```

AST · строки 62–65

```
64 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-64223"></a>

## URewindDebuggerSettings::GetTransportModeForTargetType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 67 · function

```
UE::TraceBasedDebuggers::ETraceTransportMode URewindDebuggerSettings::GetTransportModeForTargetType(const EBuildTargetType InTargetType) const
```

AST · строки 67–82

```
69 Выбор ветви — switch (InTargetType)
71   Ветка EBuildTargetType::Server
72     Возвращает GameServerDataTransportMode
73   Ветка EBuildTargetType::Game
74   Ветка EBuildTargetType::Client
75     Возвращает GameClientDataTransportMode
76   Ветка EBuildTargetType::Editor
77   Ветка EBuildTargetType::Unknown
78   Ветка EBuildTargetType::Program
79   Ветка default
80     Возвращает UE::TraceBasedDebuggers::ETraceTransportMode::Direct
```

<a id="sym-64224"></a>

## URewindDebuggerSettings::SetTransportModeForTargetType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 84 · function

```
void URewindDebuggerSettings::SetTransportModeForTargetType(const EBuildTargetType InTargetType,const UE::TraceBasedDebuggers::ETraceTransportMode InTransportMode)
```

AST · строки 84–101

```
86 Выбор ветви — switch (InTargetType)
88   Ветка EBuildTargetType::Server
89     Записывает в GameServerDataTransportMode значение InTransportMode
90     Выходит из ближайшего цикла или switch — break;
91   Ветка EBuildTargetType::Game
92   Ветка EBuildTargetType::Client
93     Записывает в GameClientDataTransportMode значение InTransportMode
94     Выходит из ближайшего цикла или switch — break;
95   Ветка EBuildTargetType::Editor
96   Ветка EBuildTargetType::Unknown
97   Ветка EBuildTargetType::Program
98   Ветка default
99     Вызывает UE_LOGF(LogRewindDebugger, Error, "%s Changing transport mode in the selected target type is not supported. Target type [%ls]", __func__, LexToString(InTargetType))
```

<a id="sym-64225"></a>

## URewindDebuggerSettings::Get

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerSettings.cpp, строка 103 · function

```
URewindDebuggerSettings & URewindDebuggerSettings::Get()
```

Границы Ctags с фрагментами · строки 103–108

```
105 Объявляет — URewindDebuggerSettings* MutableCDO = GetMutableDefault<URewindDebuggerSettings>();
106 Операция — check(MutableCDO != nullptr) return *MutableCDO
```

<a id="sym-64226"></a>

## FRewindDebuggerStyle::FRewindDebuggerStyle

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.cpp, строка 15 · function

```
FRewindDebuggerStyle::FRewindDebuggerStyle()
```

AST · строки 15–96

```
15 Инициализирует — : FSlateStyleSet("RewindDebuggerStyle")
18 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
19 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
20 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
21 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
23 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Animation/GameplayInsights/Content"))
24 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT(""))
27 Вызывает Set("RewindDebugger.StartRecording", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsRecord", Icon20x20))
28 Вызывает Set("RewindDebugger.StartRecording.StatusBar", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsRecord", Icon12x12))
29 Вызывает Set("RewindDebugger.StopRecording", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsStop", Icon20x20))
30 Вызывает Set("RewindDebugger.FirstFrame", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsToFront", Icon20x20))
31 Вызывает Set("RewindDebugger.PreviousFrame", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsToPrevious", Icon20x20))
32 Вызывает Set("RewindDebugger.ReversePlay", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsPlayReverse", Icon20x20))
33 Вызывает Set("RewindDebugger.Pause", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsPause", Icon20x20))
34 Вызывает Set("RewindDebugger.Play", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsPlayForward", Icon20x20))
35 Вызывает Set("RewindDebugger.NextFrame", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsToNext", Icon20x20))
36 Вызывает Set("RewindDebugger.LastFrame", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Sequencer/PlaybackControls/PlayControlsToEnd", Icon20x20))
37 Вызывает Set("RewindDebugger.AutoScroll", new CORE_IMAGE_BRUSH_SVG("Slate/Starship/Insights/AutoScrollRight_20", Icon20x20))
40 Вызывает Set("RewindDebugger.AutoEject", new IMAGE_BRUSH_SVG("autoeject", Icon20x20))
41 Вызывает Set("RewindDebugger.AutoRecord", new IMAGE_BRUSH_SVG("autorecord", Icon20x20))
44 Вызывает Set("RewindDebugger.ConnectToSession", new IMAGE_BRUSH_SVG("Session_20", {20.f, 20.f}))
45 Вызывает Set("RewindDebugger.ClearAnalysis", new CORE_IMAGE_BRUSH_SVG("Slate/Starship/Common/delete-outline", Icon16x16))
46 Вызывает Set("RewindDebugger.DeleteOldTraces", new CORE_IMAGE_BRUSH_SVG("Slate/Starship/Common/delete-outline", Icon16x16))
47 Вызывает Set("RewindDebugger.OpenRecordingDirectory", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Starship/Common/BrowseContent", Icon16x16))
50 Вызывает Set("RewindDebugger.SelectActor", new CORE_IMAGE_BRUSH("Editor/Slate/Icons/eyedropper_16px", Icon16x16))
53 Вызывает Set("RewindDebugger.RewindIcon", new IMAGE_BRUSH("Rewind_24x", Icon16x16))
54 Вызывает Set("RewindDebugger.RewindDetailsIcon", new IMAGE_BRUSH("RewindDetails_24x", Icon16x16))
57 Вызывает Set("RewindDebugger.Camera", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Starship/AssetIcons/CameraActor_16", Icon16x16))
60 Вызывает Set("RewindDebugger.Filter", new CORE_IMAGE_BRUSH_SVG("Slate/Starship/Common/filter", Icon16x16))
61 Вызывает Set("RewindDebugger.Filter.Recording", new IMAGE_BRUSH_SVG("record_filter", Icon12x12))
62 Вызывает Set("RewindDebugger.Preview", new CORE_IMAGE_BRUSH_SVG("Slate/Starship/Common/visible", Icon16x16))
64 Объявляет — FTableRowStyle TableRowStyle = FTableRowStyle(FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
65 Вызывает Set("RewindDebugger.TableRow", TableRowStyle)
69 Объявляет — FToolBarStyle CompactToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
72 Объявляет — FButtonStyle CompactButton = CompactToolbarStyle.ButtonStyle;
73 Вызывает CompactButton.SetNormalPadding(FMargin(2.f, 4.f, 2.f, 4.f))
74 Вызывает CompactButton.SetPressedPadding(FMargin(2.f, 5.f, 2.f, 3.f))
75 Вызывает CompactToolbarStyle.SetButtonStyle(CompactButton)
78 Объявляет — FCheckBoxStyle CompactToggle = CompactToolbarStyle.ToggleButton;
79 Вызывает CompactToggle.SetPadding(FMargin(2.f, 4.f, 2.f, 4.f))
80 Вызывает CompactToolbarStyle.SetToggleButtonStyle(CompactToggle)
83 Объявляет — FButtonStyle CompactSettingsButton = CompactToolbarStyle.SettingsButtonStyle;
84 Вызывает CompactSettingsButton.SetNormalPadding(FMargin(2.f, 4.f, 2.f, 4.f))
85 Вызывает CompactSettingsButton.SetPressedPadding(FMargin(2.f, 5.f, 2.f, 3.f))
86 Вызывает CompactToolbarStyle.SetSettingsButtonStyle(CompactSettingsButton)
88 Вызывает Set("RewindDebugger.Toolbar", CompactToolbarStyle)
91 Объявляет — FToolBarStyle PrimaryStyle = CompactToolbarStyle;
92 Вызывает PrimaryStyle.SetShowLabels(true)
93 Вызывает PrimaryStyle.SetLabelPadding(FMargin(2.f, 0.f, 0.f, 0.f))
94 Вызывает Set("RewindDebugger.Toolbar.Primary", PrimaryStyle)
```

<a id="sym-64227"></a>

## FRewindDebuggerStyle::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.cpp, строка 98 · function

```
void FRewindDebuggerStyle::Initialize()
```

AST · строки 98–105

```
100 Если (!StyleInstance.IsValid())
102   Записывает в StyleInstance значение MakeShared<FRewindDebuggerStyle>()
103   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-64228"></a>

## FRewindDebuggerStyle::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.cpp, строка 107 · function

```
void FRewindDebuggerStyle::Shutdown()
```

AST · строки 107–112

```
109 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
110 Вызывает ensure(StyleInstance.IsUnique())
111 Вызывает StyleInstance.Reset()
```

<a id="sym-64229"></a>

## FRewindDebuggerStyle::Get

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.cpp, строка 114 · function

```
const ISlateStyle & FRewindDebuggerStyle::Get()
```

Границы Ctags · строки 114–117

```
116 Возвращает *StyleInstance
```

<a id="sym-64230"></a>

## FRewindDebuggerStyle::FRewindDebuggerStyle

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.h, строка 13 · prototype

```
FRewindDebuggerStyle::FRewindDebuggerStyle()
```

[Разбор связанной реализации](symbols-0065.md#sym-64226)

<a id="sym-64231"></a>

## FRewindDebuggerStyle::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.h, строка 14 · prototype

```
void FRewindDebuggerStyle::Initialize()
```

[Разбор связанной реализации](symbols-0065.md#sym-64227)

<a id="sym-64232"></a>

## FRewindDebuggerStyle::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.h, строка 15 · prototype

```
void FRewindDebuggerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0065.md#sym-64228)

<a id="sym-64233"></a>

## FRewindDebuggerStyle::Get

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerStyle.h, строка 17 · prototype

```
const ISlateStyle & FRewindDebuggerStyle::Get()
```

[Разбор связанной реализации](symbols-0065.md#sym-64229)

<a id="sym-64234"></a>

## RewindDebugger::FRewindDebuggerTrackCreators::EnumerateCreators

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerTrackCreators.cpp, строка 11 · function

```
void RewindDebugger::FRewindDebuggerTrackCreators::EnumerateCreators(TFunctionRef<void (const IRewindDebuggerTrackCreator *)> Callback)
```

AST · строки 11–22

```
13 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
14 Объявляет — static const FName CreatorFeatureName = IRewindDebuggerTrackCreator::ModularFeatureName;
16 Объявляет — const int32 NumExtensions = ModularFeatures.GetModularFeatureImplementationCount(CreatorFeatureName);
17 Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < NumExtensions; ++ExtensionIndex)
19   Объявляет — IRewindDebuggerTrackCreator* TrackCreator = static_cast<IRewindDebuggerTrackCreator*>(ModularFeatures.GetModularFeatureImplementation(CreatorFeatureName, ExtensionIndex));
20   Вызывает Callback(TrackCreator)
```

<a id="sym-64235"></a>

## RewindDebugger::FRewindDebuggerTrackCreators::GetCreator

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerTrackCreators.cpp, строка 24 · function

```
const IRewindDebuggerTrackCreator * RewindDebugger::FRewindDebuggerTrackCreators::GetCreator(FName CreatorName)
```

AST · строки 24–41

```
26 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
27 Объявляет — static const FName CreatorFeatureName = IRewindDebuggerTrackCreator::ModularFeatureName;
29 Объявляет — const int32 NumExtensions = ModularFeatures.GetModularFeatureImplementationCount(CreatorFeatureName);
30 Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < NumExtensions; ++ExtensionIndex)
32   Объявляет — IRewindDebuggerTrackCreator* TrackCreator = static_cast<IRewindDebuggerTrackCreator*>(ModularFeatures.GetModularFeatureImplementation(CreatorFeatureName, ExtensionIndex));
33   Если (TrackCreator->GetName() == CreatorName)
35     Возвращает TrackCreator
39 Возвращает nullptr
```

<a id="sym-64236"></a>

## RewindDebugger::FRewindDebuggerTrackCreators::EnumerateCreators

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerTrackCreators.h, строка 14 · prototype

```
void RewindDebugger::FRewindDebuggerTrackCreators::EnumerateCreators(TFunctionRef<void (const IRewindDebuggerTrackCreator *)> Callback)
```

[Разбор связанной реализации](symbols-0065.md#sym-64234)

<a id="sym-64237"></a>

## RewindDebugger::FRewindDebuggerTrackCreators::GetCreator

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerTrackCreators.h, строка 15 · prototype

```
const IRewindDebuggerTrackCreator * RewindDebugger::FRewindDebuggerTrackCreators::GetCreator(FName CreatorName)
```

[Разбор связанной реализации](symbols-0065.md#sym-64235)

<a id="sym-64238"></a>

## FRewindDebuggerViewCreators::EnumerateCreators

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerViewCreators.cpp, строка 8 · function

```
void FRewindDebuggerViewCreators::EnumerateCreators(TFunctionRef<void (const IRewindDebuggerViewCreator *)> Callback)
```

AST · строки 8–19

```
10 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
11 Объявляет — static const FName CreatorFeatureName = IRewindDebuggerViewCreator::ModularFeatureName;
13 Объявляет — const int32 NumExtensions = ModularFeatures.GetModularFeatureImplementationCount(CreatorFeatureName);
14 Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < NumExtensions; ++ExtensionIndex)
16   Объявляет — IRewindDebuggerViewCreator* ViewCreator = static_cast<IRewindDebuggerViewCreator*>(ModularFeatures.GetModularFeatureImplementation(CreatorFeatureName, ExtensionIndex));
17   Вызывает Callback(ViewCreator)
```

<a id="sym-64239"></a>

## FRewindDebuggerViewCreators::GetCreator

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerViewCreators.cpp, строка 21 · function

```
const IRewindDebuggerViewCreator * FRewindDebuggerViewCreators::GetCreator(FName CreatorName)
```

AST · строки 21–37

```
23 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
24 Объявляет — static const FName CreatorFeatureName = IRewindDebuggerViewCreator::ModularFeatureName;
26 Объявляет — const int32 NumExtensions = ModularFeatures.GetModularFeatureImplementationCount(CreatorFeatureName);
27 Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < NumExtensions; ++ExtensionIndex)
29   Объявляет — IRewindDebuggerViewCreator* ViewCreator = static_cast<IRewindDebuggerViewCreator*>(ModularFeatures.GetModularFeatureImplementation(CreatorFeatureName, ExtensionIndex));
30   Если (ViewCreator->GetName() == CreatorName)
32     Возвращает ViewCreator
36 Возвращает nullptr
```

<a id="sym-64240"></a>

## FRewindDebuggerViewCreators::EnumerateCreators

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerViewCreators.h, строка 17 · prototype

```
void FRewindDebuggerViewCreators::EnumerateCreators(TFunctionRef<void (const IRewindDebuggerViewCreator *)> Callback)
```

[Разбор связанной реализации](symbols-0065.md#sym-64238)

<a id="sym-64241"></a>

## FRewindDebuggerViewCreators::GetCreator

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebuggerViewCreators.h, строка 18 · prototype

```
const IRewindDebuggerViewCreator * FRewindDebuggerViewCreators::GetCreator(FName CreatorName)
```

[Разбор связанной реализации](symbols-0065.md#sym-64239)

<a id="sym-64242"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSessionBrowser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-64243"></a>

## FCVDIPv4Address::FCVDIPv4Address

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 55 · function

```
FCVDIPv4Address::FCVDIPv4Address(uint8 InA,uint8 InB,uint8 InC,uint8 InD)
```

Границы Ctags · строки 55–67

```
67 Пустое тело функции.
```

<a id="sym-64244"></a>

## FCVDIPv4Address::FCVDIPv4Address

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 74 · function

```
FCVDIPv4Address::FCVDIPv4Address(uint32 InValue)
```

AST · строки 74–76

```
75 Инициализирует — : Value(InValue)
76 Пустое тело функции.
```

<a id="sym-64245"></a>

## FCVDIPv4Address::ToString

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 78 · function

```
FString FCVDIPv4Address::ToString() const
```

AST · строки 78–78

```
78 Возвращает FString::Printf(TEXT("%i.%i.%i.%i"), A, B, C, D)
```

<a id="sym-64246"></a>

## SModalSessionBrowser::~SModalSessionBrowser

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 81 · function

```
SModalSessionBrowser::~SModalSessionBrowser()
```

AST · строки 81–90

```
83 Если (FSlateApplication::IsInitialized())
85   Если (ModalTickHandle.IsValid())
87     Вызывает FSlateApplication::Get().GetOnModalLoopTickEvent().Remove(ModalTickHandle)
```

<a id="sym-64247"></a>

## SModalSessionBrowser::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 92 · function

```
void SModalSessionBrowser::Construct(const FArguments & InArgs)
```

AST · строки 92–191

```
94 Записывает в CurrentTraceStoreAddress значение TEXT("127.0.0.1")
96 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SModalSessionBrowser_Title", "Live Session Browser")) .SupportsMinimize(false) .SupportsMaximize(false) .UserResizeBorder(0) .ClientSize(FVector2D(450, 120)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TraceStoreAddress", "Trace Store Address")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(TraceStoreAddressWidget, SEditableTextBox) .Text(FText::AsCultureInvariant(CurrentTraceStoreAddress)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) .OnTextCommitted_Raw(this, &SModalSessionBrowser::OnTraceStoreAddressUpdated) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectedLiveSession", "Selected Live Session")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(NamePickerWidget, SModalSessionNameListPicker) .OnNameSleceted_Raw(this, &SModalSessionBrowser::HandleSessionNameSelected) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ConnectToSession", "Connect to Session")) .IsEnabled_Raw(this, &SModalSessionBrowser::CanOpenSession) .OnClicked(this, &SModalSessionBrowser::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SModalSessionBrowser::OnButtonClick, EAppReturnType::Cancel) ] ] ])
185 Вызывает UpdateCurrentSessionInfoMap()
187 Если (FSlateApplication::IsInitialized())
189   Записывает в ModalTickHandle значение FSlateApplication::Get().GetOnModalLoopTickEvent().AddRaw(this, &SModalSessionBrowser::ModalTick)
```

<a id="sym-64248"></a>

## SModalSessionBrowser::ShowModal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 193 · function

```
EAppReturnType::Type SModalSessionBrowser::ShowModal()
```

AST · строки 193–197

```
195 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
196 Возвращает UserResponse
```

<a id="sym-64249"></a>

## SModalSessionBrowser::GetSelectedTraceInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 199 · function

```
SModalSessionBrowser::FTraceSessionInfo SModalSessionBrowser::GetSelectedTraceInfo()
```

AST с фрагментами · строки 199–218

```
201 Если (ensure(CurrentTraceSessionSelected.IsValid()))
203   Если (const FTraceSessionInfo* SessionInfoPtr = CurrentSessionInfosMap.Find(CurrentTraceSessionSelected))
205     Возвращает *SessionInfoPtr
207   Иначе
209     Вызывает UE_LOGF(LogSessionBrowser, Error, "Selected session [%ls] is no longer available", *CurrentTraceSessionSelected.ToString())
212 Иначе
214   Вызывает UE_LOGF(LogSessionBrowser, Error, "Selected session [%ls] is invalid", *CurrentTraceSessionSelected.ToString())
217 Возвращает FTraceSessionInfo()
```

<a id="sym-64250"></a>

## SModalSessionBrowser::ModalTick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 220 · function

```
void SModalSessionBrowser::ModalTick(float InDeltaTime)
```

AST · строки 220–231

```
222 Обновляет AccumulatedTimeBetweenTicks операцией += с InDeltaTime
225 Объявляет — constexpr float PollingInterval = 1.0f;
226 Если (AccumulatedTimeBetweenTicks > PollingInterval)
228   Вызывает UpdateCurrentSessionInfoMap()
229   Записывает в AccumulatedTimeBetweenTicks значение 0.0f
```

<a id="sym-64251"></a>

## SModalSessionBrowser::CanOpenSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 233 · function

```
bool SModalSessionBrowser::CanOpenSession() const
```

AST · строки 233–236

```
235 Возвращает !CurrentTraceSessionSelected.IsNone()
```

<a id="sym-64252"></a>

## SModalSessionBrowser::UpdateCurrentSessionInfoMap

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 238 · function

```
void SModalSessionBrowser::UpdateCurrentSessionInfoMap()
```

AST с фрагментами · строки 238–274

```
240 Объявляет — using namespace UE::Trace;
241 Объявляет — const TUniquePtr<FStoreClient> StoreClient = FStoreClient::Create(*CurrentTraceStoreAddress);
243 Если (!StoreClient)
245   Вызывает UE_LOGF(LogSessionBrowser, Error, "Failed to connect to trace store at [%ls]", *CurrentTraceStoreAddress)
249 Объявляет — const uint32 SessionCount = StoreClient->GetSessionCount();
250 Вызывает CurrentSessionInfosMap.Empty(SessionCount)
252 Цикл — for (uint32 SessionIndex = 0; SessionIndex < SessionCount; SessionIndex++)
254   Если (const FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(SessionIndex))
257     Объявляет — FCVDIPv4Address IP(SessionInfo->GetIpAddress());
259     Объявляет — FStringFormatOrderedArguments Args {IP.ToString(), FString::FromInt(SessionInfo->GetId()) };
260     Объявляет — FString SessionDisplayNameString = FString::Format(TEXT("IP: {0} + {1}"), Args);
262     Объявляет — FTraceSessionInfo CVDSessionInfo { SessionInfo->GetTraceId(), SessionInfo->GetIpAddress(), SessionInfo->GetControlPort(), true };
264     Вызывает CurrentSessionInfosMap.Add(FName(SessionDisplayNameString), CVDSessionInfo)
268 Объявляет — TArray<TSharedPtr<FName>> NewNameList;
269 Вызывает NewNameList.Reserve(CurrentSessionInfosMap.Num())
271 Вызывает Algo::Transform(CurrentSessionInfosMap, NewNameList, [](const TPair<FName, FTraceSessionInfo>& TransformData){ return MakeShared<FName>(TransformData.Key);})
273 Вызывает NamePickerWidget->UpdateNameList(MoveTemp(NewNameList))
```

<a id="sym-64253"></a>

## SModalSessionBrowser::UpdateCurrentSessionInfoMap::__anon141fab8d0302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 271 · function

```
SModalSessionBrowser::UpdateCurrentSessionInfoMap::__anon141fab8d0302(const TPair<FName, FTraceSessionInfo>& TransformData)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — []
271 Возвращает MakeShared<FName>(TransformData.Key)
```

<a id="sym-64254"></a>

## SModalSessionBrowser::OnButtonClick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 276 · function

```
FReply SModalSessionBrowser::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 276–281

```
278 Записывает в UserResponse значение ButtonID
279 Вызывает RequestDestroyWindow()
280 Возвращает FReply::Handled()
```

<a id="sym-64255"></a>

## SModalSessionBrowser::HandleSessionNameSelected

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 283 · function

```
void SModalSessionBrowser::HandleSessionNameSelected(TSharedPtr<FName> SelectedName)
```

AST · строки 283–286

```
285 Записывает в CurrentTraceSessionSelected значение SelectedName.IsValid() ? *SelectedName : FName()
```

<a id="sym-64256"></a>

## SModalSessionBrowser::OnTraceStoreAddressUpdated

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.cpp, строка 288 · function

```
void SModalSessionBrowser::OnTraceStoreAddressUpdated(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 288–296

```
290 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::Default)
292   Записывает в CurrentTraceStoreAddress значение InText.ToString()
295 Вызывает UpdateCurrentSessionInfoMap()
```

<a id="sym-64257"></a>

## SModalSessionBrowser::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 34 · function

```
SModalSessionBrowser::SLATE_BEGIN_ARGS(SModalSessionBrowser)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-64258"></a>

## SModalSessionBrowser::~SModalSessionBrowser

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 39 · prototype

```
SLATE_END_ARGS () SModalSessionBrowser::~SModalSessionBrowser()
```

Реализация для этой записи пока не установлена.

<a id="sym-64259"></a>

## SModalSessionBrowser::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 41 · prototype

```
void SModalSessionBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0065.md#sym-64247)

<a id="sym-64260"></a>

## SModalSessionBrowser::ShowModal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 44 · prototype

```
EAppReturnType::Type SModalSessionBrowser::ShowModal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64248)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-64261"></a>

## SModalSessionBrowser::GetResponse

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 47 · function

```
EAppReturnType::Type SModalSessionBrowser::GetResponse() const
```

AST · строки 47–47

```
47 Возвращает UserResponse
```

<a id="sym-64262"></a>

## SModalSessionBrowser::GetSelectedTraceInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 50 · prototype

```
FTraceSessionInfo SModalSessionBrowser::GetSelectedTraceInfo()
```

[Разбор связанной реализации](symbols-0065.md#sym-64249)

Комментарий исходника

```
Returns information about the active trace session selected
```

<a id="sym-64263"></a>

## SModalSessionBrowser::GetSelectedTraceStoreAddress

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 53 · function

```
FString SModalSessionBrowser::GetSelectedTraceStoreAddress() const
```

AST · строки 53–53

```
53 Возвращает CurrentTraceStoreAddress
```

<a id="sym-64264"></a>

## SModalSessionBrowser::ModalTick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 55 · prototype

```
void SModalSessionBrowser::ModalTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0065.md#sym-64250)

<a id="sym-64265"></a>

## SModalSessionBrowser::CanOpenSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 59 · prototype

```
bool SModalSessionBrowser::CanOpenSession() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64251)

<a id="sym-64266"></a>

## SModalSessionBrowser::UpdateCurrentSessionInfoMap

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 61 · prototype

```
void SModalSessionBrowser::UpdateCurrentSessionInfoMap()
```

[Разбор связанной реализации](symbols-0065.md#sym-64252)

<a id="sym-64267"></a>

## SModalSessionBrowser::OnButtonClick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 63 · prototype

```
FReply SModalSessionBrowser::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0065.md#sym-64254)

<a id="sym-64268"></a>

## SModalSessionBrowser::HandleSessionNameSelected

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 65 · prototype

```
void SModalSessionBrowser::HandleSessionNameSelected(TSharedPtr<FName> SelectedName)
```

[Разбор связанной реализации](symbols-0065.md#sym-64255)

<a id="sym-64269"></a>

## SModalSessionBrowser::OnTraceStoreAddressUpdated

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionBrowser.h, строка 67 · prototype

```
void SModalSessionBrowser::OnTraceStoreAddressUpdated(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0065.md#sym-64256)

<a id="sym-64270"></a>

## SModalSessionNameListPicker::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 13 · function

```
void SModalSessionNameListPicker::Construct(const FArguments & InArgs)
```

AST · строки 13–66

```
15 Записывает в NameSelectedDelegate значение InArgs._OnNameSleceted
18 Вызывает SAssignNew(DropDownButtonLabelTextBox, STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SModalSessionNameListPicker::GetCurrentDropDownButtonLabel)
23 Вызывает SAssignNew(NameListWidget, SListView<TSharedPtr<FName>>) .ListItemsSource(&CachedNameList) .SelectionMode( ESelectionMode::Single ) .OnMouseButtonClick(this, &SModalSessionNameListPicker::OnClickItem) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnGenerateRow(this, &SModalSessionNameListPicker::MakeNameItemForList)
31 Операция — SAssignNew(NamesListDropdown, SListViewSelectorDropdownMenu< TSharedPtr<FName> >, nullptr, NameListWidget) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(200.0f) [ NameListWidget.ToSharedRef() ] ] ] ]
49 Операция — ChildSlot [ // Combo button that summons the dropdown menu SAssignNew(PickerComboButton, SComboButton) .IsEnabled_Raw(this, &SModalSessionNameListPicker::HasElements) .ButtonContent() [ DropDownButtonLabelTextBox.ToSharedRef() ] .MenuContent() [ NamesListDropdown.ToSharedRef() ] .IsFocusable(true) .ContentPadding(2.0f) .OnComboBoxOpened(this, &SModalSessionNameListPicker::OnListOpened) ]
```

<a id="sym-64271"></a>

## SModalSessionNameListPicker::UpdateNameList

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 68 · function

```
void SModalSessionNameListPicker::UpdateNameList(TArray<TSharedPtr<FName>> && NewNameList)
```

AST · строки 68–79

```
71 Записывает в CachedNameList значение MoveTemp(NewNameList)
73 Если (!HasElements())
75   Записывает в CurrentSelectedName значение nullptr
78 Вызывает NameListWidget->RebuildList()
```

<a id="sym-64272"></a>

## SModalSessionNameListPicker::SelectName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 81 · function

```
void SModalSessionNameListPicker::SelectName(const TSharedPtr<FName> & NameToSelect,ESelectInfo::Type SelectionInfo)
```

AST · строки 81–86

```
83 Вызывает NameListWidget->SetSelection(NameToSelect, ESelectInfo::OnMouseClick)
84 Вызывает NameListWidget->RequestListRefresh()
85 Вызывает OnClickItem(NameToSelect)
```

<a id="sym-64273"></a>

## SModalSessionNameListPicker::HasElements

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 88 · function

```
bool SModalSessionNameListPicker::HasElements() const
```

AST · строки 88–91

```
90 Возвращает CachedNameList.Num() > 0
```

<a id="sym-64274"></a>

## SModalSessionNameListPicker::GetCurrentDropDownButtonLabel

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 93 · function

```
FText SModalSessionNameListPicker::GetCurrentDropDownButtonLabel() const
```

AST · строки 93–103

```
95 Если (CurrentSelectedName.IsValid())
97   Возвращает FText::FromName(*CurrentSelectedName)
99 Иначе
101   Возвращает HasElements() ? LOCTEXT("NameList", "Pick an element...") : LOCTEXT("EmptyList", "Empty...")
```

<a id="sym-64275"></a>

## SModalSessionNameListPicker::OnClickItem

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 105 · function

```
void SModalSessionNameListPicker::OnClickItem(TSharedPtr<FName> Item)
```

AST · строки 105–115

```
107 Записывает в CurrentSelectedName значение Item
109 Если (PickerComboButton.IsValid())
111   Вызывает PickerComboButton->SetIsOpen(false)
114 Вызывает NameSelectedDelegate.ExecuteIfBound(Item)
```

<a id="sym-64276"></a>

## SModalSessionNameListPicker::OnListOpened

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 117 · function

```
void SModalSessionNameListPicker::OnListOpened()
```

AST · строки 117–124

```
119 Если (NameListWidget.IsValid())
121   Вызывает NameListWidget->SetSelection(CurrentSelectedName, ESelectInfo::OnKeyPress)
122   Вызывает NameListWidget->RequestScrollIntoView(CurrentSelectedName)
```

<a id="sym-64277"></a>

## SModalSessionNameListPicker::MakeNameItemForList

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.cpp, строка 126 · function

```
TSharedRef<ITableRow> SModalSessionNameListPicker::MakeNameItemForList(TSharedPtr<FName> Name,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 126–143

```
128 Объявляет — TSharedPtr<STableRow<TSharedPtr<FString>>> ListTableRow;
130 Операция — SAssignNew(ListTableRow, STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(20.0f, 1.0f, 20.0f, 1.0f) [ SNew(STextBlock) .Text(FText::FromName(Name.IsValid() ? *Name.Get() : FName("Invalid"))) ] ]
142 Возвращает ListTableRow.ToSharedRef()
```

<a id="sym-64278"></a>

## SModalSessionNameListPicker::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 19 · function

```
SModalSessionNameListPicker::SLATE_BEGIN_ARGS(SModalSessionNameListPicker)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-64279"></a>

## SModalSessionNameListPicker::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 20 · prototype

```
SModalSessionNameListPicker::SLATE_EVENT(FModalSessionNameListSelected,OnNameSleceted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64280"></a>

## SModalSessionNameListPicker::UpdateNameList

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 29 · prototype

```
void SModalSessionNameListPicker::UpdateNameList(TArray<TSharedPtr<FName>> && NewNameList)
```

[Разбор связанной реализации](symbols-0065.md#sym-64271)

Комментарий исходника

```
Replaces the names in the list view
@param NewNameList Array of Name to represent.
```

<a id="sym-64281"></a>

## SModalSessionNameListPicker::SelectName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 31 · prototype

```
void SModalSessionNameListPicker::SelectName(const TSharedPtr<FName> & NameToSelect,ESelectInfo::Type SelectionInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0065.md#sym-64272)

<a id="sym-64282"></a>

## SModalSessionNameListPicker::HasElements

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 35 · prototype

```
bool SModalSessionNameListPicker::HasElements() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64273)

<a id="sym-64283"></a>

## SModalSessionNameListPicker::GetCurrentDropDownButtonLabel

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 37 · prototype

```
FText SModalSessionNameListPicker::GetCurrentDropDownButtonLabel() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64274)

<a id="sym-64284"></a>

## SModalSessionNameListPicker::OnClickItem

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 39 · prototype

```
void SModalSessionNameListPicker::OnClickItem(TSharedPtr<FName> Item)
```

[Разбор связанной реализации](symbols-0065.md#sym-64275)

<a id="sym-64285"></a>

## SModalSessionNameListPicker::OnListOpened

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 41 · prototype

```
void SModalSessionNameListPicker::OnListOpened()
```

[Разбор связанной реализации](symbols-0065.md#sym-64276)

<a id="sym-64286"></a>

## SModalSessionNameListPicker::MakeNameItemForList

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SModalSessionNameListPicker.h, строка 43 · prototype

```
TSharedRef<ITableRow> SModalSessionNameListPicker::MakeNameItemForList(TSharedPtr<FName> Name,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0065.md#sym-64277)

<a id="sym-64287"></a>

## SRewindDebugger::SRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 40 · function

```
SRewindDebugger::SRewindDebugger()
```

AST · строки 40–45

```
41 Инициализирует — : ViewRange(0, 10) , Commands(FRewindDebuggerCommands::Get()) , Settings(URewindDebuggerSettings::Get())
44 Пустое тело функции.
```

<a id="sym-64288"></a>

## SRewindDebugger::~SRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 47 · function

```
SRewindDebugger::~SRewindDebugger()
```

AST · строки 47–57

```
49 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
51   Объявляет — using namespace UE::RewindDebugger;
52   Если (TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> RemoteSessionManager = FRewindDebuggerEngineEditorBridge::Get().GetSessionsManager())
54     Вызывает RemoteSessionManager->StopSessionDiscovery(DebuggerGuid)
```

<a id="sym-64289"></a>

## SRewindDebugger::TrackCursor

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 59 · function

```
void SRewindDebugger::TrackCursor(const bool bReverse)
```

AST · строки 59–98

```
61 Объявляет — const float ScrubTime = ScrubTimeAttribute.Get();
62 Объявляет — TRange<double> CurrentViewRange = ViewRange;
63 Объявляет — const float ViewSize = CurrentViewRange.GetUpperBoundValue() - CurrentViewRange.GetLowerBoundValue();
65 Объявляет — static constexpr double LeadingEdgeSize = 0.05;
66 Объявляет — static constexpr double TrailingEdgeThreshold = 0.01;
68 Если (bReverse)
71   Если (ScrubTime < CurrentViewRange.GetLowerBoundValue() + ViewSize * LeadingEdgeSize)
73     Вызывает CurrentViewRange.SetLowerBound(ScrubTime - ViewSize * LeadingEdgeSize)
74     Вызывает CurrentViewRange.SetUpperBound(CurrentViewRange.GetLowerBoundValue() + ViewSize)
76   Если (ScrubTime > CurrentViewRange.GetUpperBoundValue() + ViewSize * TrailingEdgeThreshold)
78     Вызывает CurrentViewRange.SetUpperBound(ScrubTime)
79     Вызывает CurrentViewRange.SetLowerBound(CurrentViewRange.GetUpperBoundValue() - ViewSize)
82 Иначе
85   Если (ScrubTime > CurrentViewRange.GetUpperBoundValue() - ViewSize * LeadingEdgeSize)
87     Вызывает CurrentViewRange.SetUpperBound(ScrubTime + ViewSize * LeadingEdgeSize)
88     Вызывает CurrentViewRange.SetLowerBound(CurrentViewRange.GetUpperBoundValue() - ViewSize)
90   Если (ScrubTime < CurrentViewRange.GetLowerBoundValue() - ViewSize * TrailingEdgeThreshold)
92     Вызывает CurrentViewRange.SetLowerBound(ScrubTime)
93     Вызывает CurrentViewRange.SetUpperBound(CurrentViewRange.GetLowerBoundValue() + ViewSize)
97 Вызывает SetViewRange(CurrentViewRange)
```

<a id="sym-64290"></a>

## SRewindDebugger::CenterView

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 100 · function

```
void SRewindDebugger::CenterView(const double Time)
```

AST · строки 100–105

```
102 Объявляет — const double ViewSize = ViewRange.GetUpperBoundValue() - ViewRange.GetLowerBoundValue();
103 Объявляет — const double HalfViewSize = ViewSize * 0.5;
104 Вызывает SetViewRange(TRange<double>(Time - HalfViewSize, Time + HalfViewSize))
```

<a id="sym-64291"></a>

## SRewindDebugger::SetViewRange

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 107 · function

```
void SRewindDebugger::SetViewRange(TRange<double> NewRange)
```

AST · строки 107–111

```
109 Записывает в ViewRange значение NewRange
110 Вызывает OnViewRangeChanged.ExecuteIfBound(NewRange)
```

<a id="sym-64292"></a>

## SRewindDebugger::ToggleHideTrackType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 113 · function

```
void SRewindDebugger::ToggleHideTrackType(const FName & TrackType)
```

AST · строки 113–126

```
115 Объявляет — const int32 Index = Settings.HiddenTrackTypes.Find(TrackType);
117 Если (Index >= 0)
119   Вызывает Settings.HiddenTrackTypes.RemoveAtSwap(Index)
121 Иначе
123   Вызывает Settings.HiddenTrackTypes.Add(TrackType)
125 Вызывает RefreshTracks()
```

<a id="sym-64293"></a>

## SRewindDebugger::ShouldHideTrackType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 128 · function

```
bool SRewindDebugger::ShouldHideTrackType(const FName & TrackType) const
```

Возвращает результат Settings.HiddenTrackTypes.Contains с аргументами TrackType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает Settings.HiddenTrackTypes.Contains(TrackType)
```

<a id="sym-64294"></a>

## SRewindDebugger::ToggleDisplayEmptyTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 133 · function

```
void SRewindDebugger::ToggleDisplayEmptyTracks()
```

AST · строки 133–137

```
135 Записывает в Settings.bShowEmptyObjectTracks значение !Settings.bShowEmptyObjectTracks
136 Вызывает RefreshTracks()
```

<a id="sym-64295"></a>

## SRewindDebugger::ShouldDisplayEmptyTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 139 · function

```
bool SRewindDebugger::ShouldDisplayEmptyTracks() const
```

AST · строки 139–142

```
141 Возвращает Settings.bShowEmptyObjectTracks
```

<a id="sym-64296"></a>

## SRewindDebugger::SortObjectsByName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 144 · function

```
void SRewindDebugger::SortObjectsByName()
```

AST · строки 144–148

```
146 Записывает в Settings.ObjectTrackSortMode значение ERewindDebuggerObjectSortMode::Name
147 Вызывает ForceRefreshTracks.ExecuteIfBound()
```

<a id="sym-64297"></a>

## SRewindDebugger::ShouldSortObjectsByName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 150 · function

```
bool SRewindDebugger::ShouldSortObjectsByName() const
```

Результат определяет оператор == для левого операнда Settings.ObjectTrackSortMode и правого операнда ERewindDebuggerObjectSortMode::Name.

AST · строки 150–153

```
152 Возвращает Settings.ObjectTrackSortMode == ERewindDebuggerObjectSortMode::Name
```

<a id="sym-64298"></a>

## SRewindDebugger::SortObjectsByTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 155 · function

```
void SRewindDebugger::SortObjectsByTime()
```

AST · строки 155–159

```
157 Записывает в Settings.ObjectTrackSortMode значение ERewindDebuggerObjectSortMode::Time
158 Вызывает ForceRefreshTracks.ExecuteIfBound()
```

<a id="sym-64299"></a>

## SRewindDebugger::ShouldSortObjectsByTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 161 · function

```
bool SRewindDebugger::ShouldSortObjectsByTime() const
```

Результат определяет оператор == для левого операнда Settings.ObjectTrackSortMode и правого операнда ERewindDebuggerObjectSortMode::Time.

AST · строки 161–164

```
163 Возвращает Settings.ObjectTrackSortMode == ERewindDebuggerObjectSortMode::Time
```

<a id="sym-64300"></a>

## SRewindDebugger::OnPreviewKeyDown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 166 · function

```
FReply SRewindDebugger::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 166–184

```
168 Объявляет — const FInputChord KeyEventAsInputChord = FInputChord(InKeyEvent.GetKey(), EModifierKey::FromBools(InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown()));
169 Объявляет — FReply Reply = FReply::Unhandled();
172 Если (CommandList->ProcessCommandBindings(InKeyEvent))
174   Записывает в Reply значение FReply::Handled()
178 Если (Commands.ReversePlay->HasDefaultChord(KeyEventAsInputChord) && !IsPIESimulating.Get())
180   Записывает в Reply значение FReply::Handled()
183 Возвращает Reply
```

<a id="sym-64301"></a>

## SRewindDebugger::SetDebuggedObject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 186 · function

```
void SRewindDebugger::SetDebuggedObject(const UObject * Object)
```

AST · строки 186–200

```
189 Объявляет — const AActor* Actor = Cast<AActor>(Object);
190 Если (Actor != nullptr && Actor->GetActorLabel().StartsWith("RewindDebugger: "))
192   Объявляет — FString ActorLabel = Actor->GetActorLabel();
193   Вызывает ActorLabel.RemoveFromStart("RewindDebugger: ")
194   Вызывает DebuggedObjectName.Set(ActorLabel)
196 Иначе
198   Вызывает DebuggedObjectName.Set(Object->GetName())
```

<a id="sym-64302"></a>

## SRewindDebugger::MakeObjectSelectionMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 202 · function

```
TSharedRef<SWidget> SRewindDebugger::MakeObjectSelectionMenu()
```

AST · строки 202–332

```
204 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
206 Вызывает MenuBuilder.AddSearchWidget()
209 Вызывает MenuBuilder.BeginSection("From Selection Section", LOCTEXT("FromSelection", "From Scene Selection"))
211 Объявляет — TArray<AActor*> SelectedActors;
212 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
213 Если (SelectedActors.Num() > 0)
215   Перебор — for (AActor* SelectedActor : SelectedActors)
217     Объявляет — FText SelectedLabel = FText::FromString(SelectedActor->GetActorLabel());
218     Объявляет — FSlateIcon ActorIcon = FSlateIconFinder::FindIconForClass(SelectedActors[0]->GetClass());
220     Вызывает MenuBuilder.AddMenuEntry(SelectedLabel, FText(), ActorIcon, FExecuteAction::CreateLambda([this, SelectedActor] { FSlateApplication::Get().DismissAllMenus(); SetDebuggedObject(SelectedActor); }))
226 Иначе
228   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("No scene selection", "No scene selection"), LOCTEXT("SceneSelectionToolTip", "If you select an object in the scene, then it will be listed here"), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() {return false; })))
234 Вызывает MenuBuilder.EndSection()
237 Вызывает MenuBuilder.BeginSection("From Recording Section", LOCTEXT("FromRecording", "From Recording:"))
239 Если (const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
241   Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
243     Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
244     Если (GameplayProvider)
247       Объявляет — TArray<FString> AllowedTypeNames;
249       Объявляет — const URewindDebuggerProjectSettings* ProjectSettings = GetDefault<URewindDebuggerProjectSettings>();
250       Вызывает Algo::Transform(ProjectSettings->SelectorAllowedTypes, AllowedTypeNames, [](const FSoftClassPath& Path) { return Path.ToString(); })
251       Вызывает Algo::Transform(ProjectSettings->SelectorAllowedStructTypes, AllowedTypeNames, [](const FInstancedStruct& Type) { return GetPathNameSafe(Type.GetScriptStruct()); })
253       Объявляет — const URewindDebuggerSettings* UserSettings = GetDefault<URewindDebuggerSettings>();
254       Вызывает Algo::Transform(UserSettings->SelectorAllowedTypes, AllowedTypeNames, [](const FSoftClassPath& Path) { return Path.ToString(); })
255       Вызывает Algo::Transform(UserSettings->SelectorAllowedStructTypes, AllowedTypeNames, [](const FInstancedStruct& Type) { return GetPathNameSafe(Type.GetScriptStruct()); })
258       Операция — struct FCachedObjectEntry { FString Name; FSlateIcon Icon; }
263       Объявляет — TArray<FCachedObjectEntry> CachedObjects;
266       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
268       Объявляет — TArray<const uint64> AllowedTypeIds;
269       Вызывает AllowedTypeIds.Reserve(AllowedTypeNames.Num())
270       Перебор — for (const FString& AllowedTypeName : AllowedTypeNames)
272         Если (const FClassInfo* ClassInfo = GameplayProvider->FindClassInfo(*AllowedTypeName))
274           Вызывает AllowedTypeIds.AddUnique(ClassInfo->Id)
278       Объявляет — auto IsClassOrChildOfAllowed = [&AllowedTypeIds, GameplayProvider](const uint64 ClassId) { if (AllowedTypeIds.Num() > 0) { for (const uint64 AllowedTypeId : AllowedTypeIds) { if (GameplayProvider->IsSubClassOf(ClassId, AllowedTypeId)) { return true; } } return false; } // Allow everything if allowed class list is not used return true; };
296       Вызывает GameplayProvider->EnumerateObjects([&CachedObjects, GameplayProvider, &IsClassOrChildOfAllowed](const FObjectInfo& ObjectInfo) { if (!IsClassOrChildOfAllowed(ObjectInfo.ClassId)) { return; } CachedObjects.Add({ ObjectInfo.Name, GameplayProvider->FindIconForClass(ObjectInfo.ClassId) }); })
308       Перебор — for (const FCachedObjectEntry& Entry : CachedObjects)
310         Объявляет — const FText SelectedLabel = FText::FromString(Entry.Name);
312         Вызывает MenuBuilder.AddMenuEntry(SelectedLabel, FText(), Entry.Icon, FExecuteAction::CreateLambda([this, Name = Entry.Name]() { FSlateApplication::Get().DismissAllMenus(); DebuggedObjectName.Set(Name); }))
320   Иначе
322     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("No recording loaded", "No recording loaded"), LOCTEXT("NoRecordingToolTip", "Start or load a recording, and the recorded actors will be listed here"), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() {return false; })))
331 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-64303"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 220 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060102
```

Лямбда AST · строки 220–223

```
220 Захват лямбды — [this, SelectedActor]
221 Вызывает FSlateApplication::Get().DismissAllMenus()
222 Вызывает SetDebuggedObject(SelectedActor)
```

<a id="sym-64304"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 232 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060202()
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает false
```

<a id="sym-64305"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 250 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060302(const FSoftClassPath& Path)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — []
250 Возвращает Path.ToString()
```

<a id="sym-64306"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 251 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060402(const FInstancedStruct& Type)
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — []
251 Возвращает GetPathNameSafe(Type.GetScriptStruct())
```

<a id="sym-64307"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 254 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060502(const FSoftClassPath& Path)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — []
254 Возвращает Path.ToString()
```

<a id="sym-64308"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 255 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060602(const FInstancedStruct& Type)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — []
255 Возвращает GetPathNameSafe(Type.GetScriptStruct())
```

<a id="sym-64309"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 279 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060702(const uint64 ClassId)
```

Лямбда AST · строки 279–294

```
278 Захват лямбды — [&AllowedTypeIds, GameplayProvider]
280 Если (AllowedTypeIds.Num() > 0)
282   Перебор — for (const uint64 AllowedTypeId : AllowedTypeIds)
284     Если (GameplayProvider->IsSubClassOf(ClassId, AllowedTypeId))
286       Возвращает true
289   Возвращает false
293 Возвращает true
```

<a id="sym-64310"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 297 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060802(const FObjectInfo& ObjectInfo)
```

Лямбда AST · строки 297–304

```
296 Захват лямбды — [&CachedObjects, GameplayProvider, &IsClassOrChildOfAllowed]
298 Если (!IsClassOrChildOfAllowed(ObjectInfo.ClassId))
300   Завершает вызов без значения
303 Вызывает CachedObjects.Add({ ObjectInfo.Name, GameplayProvider->FindIconForClass(ObjectInfo.ClassId) })
```

<a id="sym-64311"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060902

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 313 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060902()
```

Лямбда AST · строки 313–316

```
312 Захват лямбды — [this, Name = Entry.Name]
314 Вызывает FSlateApplication::Get().DismissAllMenus()
315 Вызывает DebuggedObjectName.Set(Name)
```

<a id="sym-64312"></a>

## SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060a02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 326 · function

```
SRewindDebugger::MakeObjectSelectionMenu::__anon497de5060a02()
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — []
326 Возвращает false
```

<a id="sym-64313"></a>

## SRewindDebugger::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 334 · function

```
void SRewindDebugger::Construct(const FArguments & InArgs,TSharedRef<FUICommandList> InCommandList,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 334–621

```
336 Записывает в ForceRefreshTracks значение InArgs._ForceRefreshTracks
337 Записывает в OnScrubPositionChanged значение InArgs._OnScrubPositionChanged
338 Записывает в OnViewRangeChanged значение InArgs._OnViewRangeChanged
339 Записывает в OnTrackSelectionChanged значение InArgs._OnTrackSelectionChanged
340 Записывает в BuildTrackContextMenu значение InArgs._BuildTrackContextMenu
341 Записывает в TrackTypesAttribute значение InArgs._TrackTypes
342 Записывает в ScrubTimeAttribute значение InArgs._ScrubTime
343 Записывает в Tracks значение InArgs._Tracks
344 Вызывает TraceTime.Initialize(InArgs._TraceTime)
345 Вызывает RecordingDuration.Initialize(InArgs._RecordingDuration)
346 Вызывает DebuggedObjectName.Initialize(InArgs._DebuggedObjectName)
347 Записывает в IsPIESimulating значение InArgs._IsPIESimulating
348 Записывает в CommandList значение InCommandList
350 Записывает в TrackFilterBox значение SNew(SSearchBox).HintText(LOCTEXT("Filter Tracks", "Filter Tracks")).OnTextChanged_Lambda([this](const FText&) { RefreshTracks(); })
355 Объявляет — const TSharedPtr<SScrollBar> ScrollBar = SNew(SScrollBar);
356 Объявляет — const FToolMenuContext ToolMenuContext(CommandList);
358 Записывает в TrackTreeView значение SNew(SRewindDebuggerTrackTree) .ExternalScrollBar(ScrollBar) .OnExpansionChanged_Lambda([this]() { if (!bInExpansionChanged) { bInExpansionChanged = true; TimelinesView->RestoreExpansion(); bInExpansionChanged = false; } }) .OnScrolled_Lambda([this](double ScrollOffset) { TimelinesView->ScrollTo(ScrollOffset); }) .Tracks(InArgs._Tracks) .OnMouseButtonDoubleClick(InArgs._OnTrackDoubleClicked) .OnContextMenuOpening(this, &SRewindDebugger::OnContextMenuOpening) .OnSelectionChanged_Lambda( [this](TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem, ESelectInfo::Type SelectInfo) { if (!bInSelectionChanged) { bInSelectionChanged = true; TimelinesView->SetSelection(SelectedItem); OnSelectedTrackChanged(SelectedItem, SelectInfo); bInSelectionChanged = false; } })
385 Записывает в TimelinesView значение SNew(SRewindDebuggerTimelines) .ExternalScrollbar(ScrollBar) .OnExpansionChanged_Lambda( [this]() { if (!bInExpansionChanged) { bInExpansionChanged = true; TrackTreeView->RestoreExpansion(); bInExpansionChanged = false; } }) .OnScrolled_Lambda([this](double ScrollOffset) { TrackTreeView->ScrollTo(ScrollOffset); }) .Tracks(InArgs._Tracks) .ViewRange_Lambda([this]() {return ViewRange; }) .ClampRange_Lambda( [this]() { return TRange<double>(0.0f, RecordingDuration.Get()); }) .OnViewRangeChanged(this, &SRewindDebugger::SetViewRange) .ScrubPosition(ScrubTimeAttribute) .OnScrubPositionChanged_Lambda( [this](double NewScrubTime, bool bIsScrubbing) { OnScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing); }) .OnSelectionChanged_Lambda( [this](TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem, ESelectInfo::Type SelectInfo) { if (!bInSelectionChanged) { bInSelectionChanged = true; TrackTreeView->SetSelection(SelectedItem); OnSelectedTrackChanged(SelectedItem, SelectInfo); bInSelectionChanged = false; } })
424 Объявляет — TSharedPtr<SWidget> StatusBarWidget = SNullWidget::NullWidget;
426 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
427   Объявляет — using namespace UE::RewindDebugger;
428   Объявляет — using namespace UE::TraceBasedDebuggers;
429   Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FRewindDebuggerEngineEditorBridge::Get().GetSessionsManager())
432     Вызывает RemoteSessionManager->StartSessionDiscovery(DebuggerGuid)
435     Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor ? GEditor->GetEditorSubsystem<UStatusBarSubsystem>() : nullptr)
437       Объявляет — using namespace UE::Editor::Toolbars;
438       Объявляет — constexpr ECreateStatusBarOptions StatusBarOptions = ECreateStatusBarOptions::HideContentBrowser | ECreateStatusBarOptions::HideOutputLog | ECreateStatusBarOptions::HideSourceControl;
443       Записывает в StatusBarWidget значение StatusBarSubsystem->MakeStatusBarWidget(FRewindDebuggerModule::MainStatusBarName, ConstructUnderMajorTab, StatusBarOptions)
445       Объявляет — const FName StatusBarToolbarID = FName(FRewindDebuggerModule::MainStatusBarName.ToString() + TEXT(".Toolbar"));
446       Если (UToolMenu* StatusToolBarMenu = UToolMenus::Get()->ExtendMenu(StatusBarToolbarID))
448         Объявляет — FToolMenuSection& ConnectionStatusSection = StatusToolBarMenu->AddSection("ConnectionStatus");
450         Объявляет — constexpr bool bNoIndent = true;
451         Объявляет — constexpr bool bSearchable = false;
452         Вызывает ConnectionStatusSection.AddEntry(FToolMenuEntry::InitWidget("ConnectionStatusBar" , SNew(SConnectionStatusBar, UE::RewindDebugger::DebuggerGuid, RemoteSessionManager.ToSharedRef()) , FText::GetEmpty() , bNoIndent , bSearchable))
462 Объявляет — const TSharedRef<SWidget> ToolBar = UToolMenus::Get()->GenerateWidget(FRewindDebuggerModule::MainToolBarName, ToolMenuContext);
463 Объявляет — const TSharedRef<SWidget> RightToolBar = UToolMenus::Get()->GenerateWidget(FRewindDebuggerModule::RightToolBarName, ToolMenuContext);
465 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot().MaxHeight(48) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ ToolBar ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillContentWidth(1.f) [ RightToolBar ] ] ] + SVerticalBox::Slot().FillHeight(1.0) [ SNew(SSplitter) + SSplitter::Slot().MinSize(280).Value(0) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.0f) [ // SNew(SRewindDebuggerTargetSelector) SNew(SComboButton) .OnGetMenuContent(this, &SRewindDebugger::MakeObjectSelectionMenu) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(3) [ SNew(SImage) .Image_Lambda([this] { if (Tracks != nullptr && Tracks->Num() > 0) { return (*Tracks)[0]->GetIcon().GetIcon(); } return FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetIcon(); } ) ] + SHorizontalBox::Slot().Padding(3) [ SNew(STextBlock) .Text_Lambda([this]() { if (Tracks == nullptr || Tracks->Num() == 0) { return LOCTEXT("Select Actor", "Debug Target Actor"); } FText ReadableName = (*Tracks)[0]->GetDisplayName(); #if OBJECT_TRACE_ENABLED const RewindDebugger::FObjectId ObjectId = (*Tracks)[0]->GetAssociatedObjectId(); if (UObject* Object = FObjectTrace::GetObjectFromId(ObjectId.GetMainId())) { if (const AActor* Actor = Cast<AActor>(Object)) { ReadableName = FText::FromString(Actor->GetActorLabel()); } } #endif // OBJECT_TRACE_ENABLED return ReadableName; }) ] ] ] + SHorizontalBox::Slot().AutoWidth().HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SRewindDebugger::OnSelectActorClicked) .ToolTipText(LOCTEXT("SelectActorTooltip", "Select Target Actor in Scene")) [ SNew(SImage) .Image(FRewindDebuggerStyle::Get().GetBrush("RewindDebugger.SelectActor")) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SRewindDebugger::MakeFilterMenu) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) ] ] ] + SVerticalBox::Slot().FillHeight(1.0f) [ TrackTreeView.ToSharedRef() ] ] + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(SSimpleTimeSlider) .DesiredSize({ 100,24 }) .ClampRangeHighlightSize(0.15f) .ClampRangeHighlightColor(FLinearColor::Red.CopyWithNewOpacity(0.5f)) .ScrubPosition(ScrubTimeAttribute) .ViewRange_Lambda([this]() { return ViewRange; }) .OnViewRangeChanged(this, &SRewindDebugger::SetViewRange) .ClampRange_Lambda( [this]() { return TRange<double>(0.0f, RecordingDuration.Get()); }) .OnScrubPositionChanged_Lambda( [this](double NewScrubTime, bool bIsScrubbing) { if (bIsScrubbing) { OnScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing); } }) ] + SVerticalBox::Slot().FillHeight(1.0f) [ SNew(SOverlay) + SOverlay::Slot() [ TimelinesView.ToSharedRef() ] + SOverlay::Slot().HAlign(HAlign_Right) [ ScrollBar.ToSharedRef() ] ] ] ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoHeight() [ StatusBarWidget.ToSharedRef() ] ]
```

<a id="sym-64314"></a>

## SRewindDebugger::Construct::__anon497de5060b02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 351 · function

```
SRewindDebugger::Construct::__anon497de5060b02(const FText&)
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — [this]
352 Вызывает RefreshTracks()
```

<a id="sym-64315"></a>

## SRewindDebugger::Construct::__anon497de5060c02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 361 · function

```
SRewindDebugger::Construct::__anon497de5060c02()
```

Лямбда AST · строки 361–368

```
360 Захват лямбды — [this]
362 Если (!bInExpansionChanged)
364   Записывает в bInExpansionChanged значение true
365   Вызывает TimelinesView->RestoreExpansion()
366   Записывает в bInExpansionChanged значение false
```

<a id="sym-64316"></a>

## SRewindDebugger::Construct::__anon497de5060d02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 369 · function

```
SRewindDebugger::Construct::__anon497de5060d02(double ScrollOffset)
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [this]
369 Вызывает TimelinesView->ScrollTo(ScrollOffset)
```

<a id="sym-64317"></a>

## SRewindDebugger::Construct::__anon497de5060e02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 375 · function

```
SRewindDebugger::Construct::__anon497de5060e02(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 375–383

```
374 Захват лямбды — [this]
376 Если (!bInSelectionChanged)
378   Записывает в bInSelectionChanged значение true
379   Вызывает TimelinesView->SetSelection(SelectedItem)
380   Вызывает OnSelectedTrackChanged(SelectedItem, SelectInfo)
381   Записывает в bInSelectionChanged значение false
```

<a id="sym-64318"></a>

## SRewindDebugger::Construct::__anon497de5060f02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 389 · function

```
SRewindDebugger::Construct::__anon497de5060f02()
```

Лямбда AST · строки 389–396

```
388 Захват лямбды — [this]
390 Если (!bInExpansionChanged)
392   Записывает в bInExpansionChanged значение true
393   Вызывает TrackTreeView->RestoreExpansion()
394   Записывает в bInExpansionChanged значение false
```

<a id="sym-64319"></a>

## SRewindDebugger::Construct::__anon497de5061002

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 397 · function

```
SRewindDebugger::Construct::__anon497de5061002(double ScrollOffset)
```

Лямбда AST · строки 397–397

```
397 Захват лямбды — [this]
397 Вызывает TrackTreeView->ScrollTo(ScrollOffset)
```

<a id="sym-64320"></a>

## SRewindDebugger::Construct::__anon497de5061102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 399 · function

```
SRewindDebugger::Construct::__anon497de5061102()
```

Лямбда AST · строки 399–399

```
399 Захват лямбды — [this]
399 Возвращает ViewRange
```

<a id="sym-64321"></a>

## SRewindDebugger::Construct::__anon497de5061202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 402 · function

```
SRewindDebugger::Construct::__anon497de5061202()
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this]
403 Возвращает TRange<double>(0.0f, RecordingDuration.Get())
```

<a id="sym-64322"></a>

## SRewindDebugger::Construct::__anon497de5061302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 409 · function

```
SRewindDebugger::Construct::__anon497de5061302(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [this]
410 Вызывает OnScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing)
```

<a id="sym-64323"></a>

## SRewindDebugger::Construct::__anon497de5061402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 414 · function

```
SRewindDebugger::Construct::__anon497de5061402(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 414–422

```
413 Захват лямбды — [this]
415 Если (!bInSelectionChanged)
417   Записывает в bInSelectionChanged значение true
418   Вызывает TrackTreeView->SetSelection(SelectedItem)
419   Вызывает OnSelectedTrackChanged(SelectedItem, SelectInfo)
420   Записывает в bInSelectionChanged значение false
```

<a id="sym-64324"></a>

## SRewindDebugger::Construct::__anon497de5061502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 509 · function

```
SRewindDebugger::Construct::__anon497de5061502
```

Лямбда AST · строки 509–516

```
508 Захват лямбды — [this]
510 Если (Tracks != nullptr && Tracks->Num() > 0)
512   Возвращает (*Tracks)[0]->GetIcon().GetIcon()
515 Возвращает FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetIcon()
```

<a id="sym-64325"></a>

## SRewindDebugger::Construct::__anon497de5061602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 523 · function

```
SRewindDebugger::Construct::__anon497de5061602()
```

Лямбда AST · строки 523–542

```
522 Захват лямбды — [this]
524 Если (Tracks == nullptr || Tracks->Num() == 0)
526   Возвращает LOCTEXT("Select Actor", "Debug Target Actor")
529 Объявляет — FText ReadableName = (*Tracks)[0]->GetDisplayName();
530 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
531   Объявляет — const RewindDebugger::FObjectId ObjectId = (*Tracks)[0]->GetAssociatedObjectId();
533   Если (UObject* Object = FObjectTrace::GetObjectFromId(ObjectId.GetMainId()))
535     Если (const AActor* Actor = Cast<AActor>(Object))
537       Записывает в ReadableName значение FText::FromString(Actor->GetActorLabel())
541 Возвращает ReadableName
```

<a id="sym-64326"></a>

## SRewindDebugger::Construct::__anon497de5061702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 584 · function

```
SRewindDebugger::Construct::__anon497de5061702()
```

Лямбда AST · строки 584–584

```
584 Захват лямбды — [this]
584 Возвращает ViewRange
```

<a id="sym-64327"></a>

## SRewindDebugger::Construct::__anon497de5061802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 588 · function

```
SRewindDebugger::Construct::__anon497de5061802()
```

Лямбда AST · строки 588–590

```
587 Захват лямбды — [this]
589 Возвращает TRange<double>(0.0f, RecordingDuration.Get())
```

<a id="sym-64328"></a>

## SRewindDebugger::Construct::__anon497de5061902

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 593 · function

```
SRewindDebugger::Construct::__anon497de5061902(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 593–598

```
592 Захват лямбды — [this]
594 Если (bIsScrubbing)
596   Вызывает OnScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing)
```

<a id="sym-64329"></a>

## FilterTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 623 · function

```
bool FilterTrack(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & Track,const FString & FilterString,bool bRemoveNoData,const TArray<FName> & FilteredTrackTypes,bool bParentFilterPassed=false)
```

AST · строки 623–661

```
625 Объявляет — using namespace RewindDebugger;
626 Если (FilteredTrackTypes.Contains(Track->GetName()))
628   Вызывает Track->SetHiddenFlag(ETrackHiddenFlags::HiddenByUI)
629   Возвращает false
633 Если (Track->HasAnyFlags(ETrackHiddenFlags::AnyFlag & ~ETrackHiddenFlags::HiddenByUI))
635   Возвращает false
638 Объявляет — const bool bStringFilterEmpty = FilterString.IsEmpty();
639 Объявляет — const bool bStringFilterPassed = bParentFilterPassed || bStringFilterEmpty || Track->GetDisplayName().ToString().Contains(FilterString);
641 Объявляет — const bool bThisFilterPassed = (!bStringFilterEmpty && bStringFilterPassed);
643 Объявляет — bool bAnyChildVisible = false;
644 Вызывает Track->IterateSubTracks([&bAnyChildVisible, bThisFilterPassed, FilterString, bRemoveNoData, FilteredTrackTypes](const TSharedPtr<FRewindDebuggerTrack>& ChildTrack) { const bool bChildIsVisible = FilterTrack(ChildTrack, FilterString, bRemoveNoData, FilteredTrackTypes, bThisFilterPassed); bAnyChildVisible |= bChildIsVisible; })
650 Объявляет — const bool bVisible = bAnyChildVisible || ((!bRemoveNoData || Track->HasDebugData()) && bStringFilterPassed);
651 Если (bVisible)
653   Вызывает Track->UnsetHiddenFlag(ETrackHiddenFlags::HiddenByUI)
655 Иначе
657   Вызывает Track->SetHiddenFlag(ETrackHiddenFlags::HiddenByUI)
660 Возвращает Track->IsVisible()
```

<a id="sym-64330"></a>

## FilterTrack::__anon497de5061a02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 645 · function

```
FilterTrack::__anon497de5061a02(const TSharedPtr<FRewindDebuggerTrack>& ChildTrack)
```

Лямбда AST · строки 645–648

```
644 Захват лямбды — [&bAnyChildVisible, bThisFilterPassed, FilterString, bRemoveNoData, FilteredTrackTypes]
646 Объявляет — const bool bChildIsVisible = FilterTrack(ChildTrack, FilterString, bRemoveNoData, FilteredTrackTypes, bThisFilterPassed);
647 Обновляет bAnyChildVisible операцией |= с bChildIsVisible
```

<a id="sym-64331"></a>

## SRewindDebugger::RefreshTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 663 · function

```
void SRewindDebugger::RefreshTracks()
```

AST · строки 663–675

```
665 Если (Tracks)
667   Перебор — for (TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& DebugComponent : *Tracks)
669     Вызывает FilterTrack(DebugComponent, TrackFilterBox->GetText().ToString(), !ShouldDisplayEmptyTracks(), Settings.HiddenTrackTypes)
673 Вызывает TrackTreeView->Refresh()
674 Вызывает TimelinesView->Refresh()
```

<a id="sym-64332"></a>

## SRewindDebugger::MakeFilterMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 678 · function

```
TSharedRef<SWidget> SRewindDebugger::MakeFilterMenu()
```

AST · строки 678–741

```
680 Объявляет — FMenuBuilder Builder(true, nullptr);
681 Вызывает Builder.AddWidget(TrackFilterBox.ToSharedRef(), FText(), true, false)
683 Вызывает Builder.BeginSection("TrackTypes", LOCTEXT("Track Types", "Track Types"))
685 Объявляет — const TArrayView<RewindDebugger::FRewindDebuggerTrackType> TrackTypes = TrackTypesAttribute.Get();
687 Перебор — for (const RewindDebugger::FRewindDebuggerTrackType& TrackType : TrackTypes)
689   Вызывает Builder.AddMenuEntry( TrackType.DisplayName, FText::Format(LOCTEXT("FilterTrackToolTip", "Show tracks of type {0}"), { TrackType.DisplayName }), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, TrackType]() { ToggleHideTrackType(TrackType.Name); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, TrackType]() { return !ShouldHideTrackType(TrackType.Name); })), NAME_None, EUserInterfaceActionType::ToggleButton )
701 Вызывает Builder.AddSeparator()
703 Вызывает Builder.AddMenuEntry( LOCTEXT("DisplayEmptyTracks", "Show Empty Object Tracks"), LOCTEXT("DisplayEmptyTracksToolTip", "Show Object/Component tracks which have no sub tracks with any debug data"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SRewindDebugger::ToggleDisplayEmptyTracks), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &SRewindDebugger::ShouldDisplayEmptyTracks)), NAME_None, EUserInterfaceActionType::ToggleButton )
715 Вызывает Builder.AddSeparator()
717 Вызывает Builder.AddMenuEntry( LOCTEXT("Sort Objects By Name", "Sort Objects By Name"), LOCTEXT("Sort Objects By Name Tooltip", "Object Tracks will be sorted alphabetically"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SRewindDebugger::SortObjectsByName), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &SRewindDebugger::ShouldSortObjectsByName)), NAME_None, EUserInterfaceActionType::ToggleButton )
728 Вызывает Builder.AddMenuEntry( LOCTEXT("Sort Objects By Id", "Sort Objects By Time"), LOCTEXT("Sort Objects By Id Tooltip", "Object Tracks will be sorted by Id, making older objects display first"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SRewindDebugger::SortObjectsByTime), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &SRewindDebugger::ShouldSortObjectsByTime)), NAME_None, EUserInterfaceActionType::ToggleButton )
740 Возвращает Builder.MakeWidget()
```

<a id="sym-64333"></a>

## SRewindDebugger::MakeFilterMenu::__anon497de5061b02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 693 · function

```
SRewindDebugger::MakeFilterMenu::__anon497de5061b02()
```

Лямбда AST · строки 693–693

```
693 Захват лямбды — [this, TrackType]
693 Вызывает ToggleHideTrackType(TrackType.Name)
```

<a id="sym-64334"></a>

## SRewindDebugger::MakeFilterMenu::__anon497de5061c02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 695 · function

```
SRewindDebugger::MakeFilterMenu::__anon497de5061c02()
```

Лямбда AST · строки 695–695

```
695 Захват лямбды — [this, TrackType]
695 Возвращает !ShouldHideTrackType(TrackType.Name)
```

<a id="sym-64335"></a>

## SRewindDebugger::OnSelectedTrackChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 743 · function

```
void SRewindDebugger::OnSelectedTrackChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 743–758

```
745 Если (SelectedComponent)
747   Вызывает SelectedComponent->SetIsSelected(false)
750 Записывает в SelectedComponent значение SelectedItem
752 Если (SelectedComponent)
754   Вызывает SelectedComponent->SetIsSelected(true)
757 Вызывает OnTrackSelectionChanged.ExecuteIfBound(SelectedItem)
```

<a id="sym-64336"></a>

## SRewindDebugger::OnContextMenuOpening

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 760 · function

```
TSharedPtr<SWidget> SRewindDebugger::OnContextMenuOpening()
```

Возвращает результат BuildTrackContextMenu.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает BuildTrackContextMenu.Execute()
```

<a id="sym-64337"></a>

## SRewindDebugger::OnSelectActorClicked

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 765 · function

```
FReply SRewindDebugger::OnSelectActorClicked()
```

AST · строки 765–790

```
767 Объявляет — const FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
769 Объявляет — const bool bShouldForceEject = GEditor->PlayWorld && !GEditor->bIsSimulatingInEditor;
770 Если (bShouldForceEject)
773   Вызывает GEditor->RequestToggleBetweenPIEandSIE()
776 Вызывает ActorPickerMode.BeginActorPickingMode( FOnGetAllowedClasses(), FOnShouldFilterActor(), FOnActorSelected::CreateLambda([this, bShouldForceEject](const AActor* InActor) { SetDebuggedObject(InActor); if (bShouldForceEject && GEditor->bIsSimulatingInEditor) { // If we force ejected PIE, revert this after actor selection. GEditor->RequestToggleBetweenPIEandSIE(); } }))
789 Возвращает FReply::Handled()
```

<a id="sym-64338"></a>

## SRewindDebugger::OnSelectActorClicked::__anon497de5061d02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.cpp, строка 780 · function

```
SRewindDebugger::OnSelectActorClicked::__anon497de5061d02(const AActor* InActor)
```

Лямбда AST · строки 780–787

```
779 Захват лямбды — [this, bShouldForceEject]
781 Вызывает SetDebuggedObject(InActor)
782 Если (bShouldForceEject && GEditor->bIsSimulatingInEditor)
785   Вызывает GEditor->RequestToggleBetweenPIEandSIE()
```

<a id="sym-64339"></a>

## SRewindDebugger::DECLARE_DELEGATE_TwoParams

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 25 · function

```
SRewindDebugger::DECLARE_DELEGATE_TwoParams(FOnScrubPositionChanged,double,bool)
```

Границы Ctags · строки 25–33

```
33 Пустое тело функции.
```

<a id="sym-64340"></a>

## SRewindDebugger::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 34 · prototype

```
SRewindDebugger::SLATE_ARGUMENT(TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> *,Tracks)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64341"></a>

## SRewindDebugger::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 35 · prototype

```
SRewindDebugger::SLATE_ARGUMENT(DebugTargetInitializer,DebuggedObjectName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64342"></a>

## SRewindDebugger::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 36 · prototype

```
SRewindDebugger::SLATE_ARGUMENT(TBindablePropertyInitializer<double>,TraceTime)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64343"></a>

## SRewindDebugger::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 37 · prototype

```
SRewindDebugger::SLATE_ARGUMENT(TBindablePropertyInitializer<double>,RecordingDuration)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64344"></a>

## SRewindDebugger::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 38 · prototype

```
SRewindDebugger::SLATE_ATTRIBUTE(TArrayView<RewindDebugger::FRewindDebuggerTrackType>,TrackTypes)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-64345"></a>

## SRewindDebugger::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 39 · prototype

```
SRewindDebugger::SLATE_ATTRIBUTE(double,ScrubTime)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-64346"></a>

## SRewindDebugger::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 40 · prototype

```
SRewindDebugger::SLATE_ATTRIBUTE(bool,IsPIESimulating)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-64347"></a>

## SRewindDebugger::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 41 · prototype

```
SRewindDebugger::SLATE_EVENT(FOnScrubPositionChanged,OnScrubPositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64348"></a>

## SRewindDebugger::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 42 · prototype

```
SRewindDebugger::SLATE_EVENT(FOnViewRangeChanged,OnViewRangeChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64349"></a>

## SRewindDebugger::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 43 · prototype

```
SRewindDebugger::SLATE_EVENT(FBuildTrackContextMenu,BuildTrackContextMenu)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64350"></a>

## SRewindDebugger::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 44 · prototype

```
SRewindDebugger::SLATE_EVENT(FOnTrackDoubleClicked,OnTrackDoubleClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64351"></a>

## SRewindDebugger::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 45 · prototype

```
SRewindDebugger::SLATE_EVENT(FOnTrackSelectionChanged,OnTrackSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64352"></a>

## SRewindDebugger::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 46 · prototype

```
SRewindDebugger::SLATE_EVENT(FForceRefreshTracks,ForceRefreshTracks)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64353"></a>

## SRewindDebugger::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 47 · prototype

```
SRewindDebugger::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-64354"></a>

## SRewindDebugger::SRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 59 · prototype

```
SRewindDebugger::SRewindDebugger()
```

[Разбор связанной реализации](symbols-0065.md#sym-64287)

<a id="sym-64355"></a>

## SRewindDebugger::~SRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 60 · prototype

```
SRewindDebugger::~SRewindDebugger()
```

[Разбор связанной реализации](symbols-0065.md#sym-64288)

<a id="sym-64356"></a>

## SRewindDebugger::TrackCursor

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 61 · prototype

```
void SRewindDebugger::TrackCursor(bool bReverse)
```

[Разбор связанной реализации](symbols-0065.md#sym-64289)

<a id="sym-64357"></a>

## SRewindDebugger::CenterView

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 62 · prototype

```
void SRewindDebugger::CenterView(double Time)
```

[Разбор связанной реализации](symbols-0065.md#sym-64290)

<a id="sym-64358"></a>

## SRewindDebugger::RefreshTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 63 · prototype

```
void SRewindDebugger::RefreshTracks()
```

[Разбор связанной реализации](symbols-0065.md#sym-64331)

<a id="sym-64359"></a>

## SRewindDebugger::SetViewRange

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 66 · prototype

```
void SRewindDebugger::SetViewRange(TRange<double> NewRange)
```

[Разбор связанной реализации](symbols-0065.md#sym-64291)

<a id="sym-64360"></a>

## SRewindDebugger::ToggleHideTrackType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 68 · prototype

```
void SRewindDebugger::ToggleHideTrackType(const FName & TrackType)
```

[Разбор связанной реализации](symbols-0065.md#sym-64292)

<a id="sym-64361"></a>

## SRewindDebugger::ShouldHideTrackType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 69 · prototype

```
bool SRewindDebugger::ShouldHideTrackType(const FName & TrackType) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64293)

<a id="sym-64362"></a>

## SRewindDebugger::ToggleDisplayEmptyTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 70 · prototype

```
void SRewindDebugger::ToggleDisplayEmptyTracks()
```

[Разбор связанной реализации](symbols-0065.md#sym-64294)

<a id="sym-64363"></a>

## SRewindDebugger::ShouldDisplayEmptyTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 71 · prototype

```
bool SRewindDebugger::ShouldDisplayEmptyTracks() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64295)

<a id="sym-64364"></a>

## SRewindDebugger::SortObjectsByName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 73 · prototype

```
void SRewindDebugger::SortObjectsByName()
```

[Разбор связанной реализации](symbols-0065.md#sym-64296)

<a id="sym-64365"></a>

## SRewindDebugger::ShouldSortObjectsByName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 74 · prototype

```
bool SRewindDebugger::ShouldSortObjectsByName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64297)

<a id="sym-64366"></a>

## SRewindDebugger::SortObjectsByTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 75 · prototype

```
void SRewindDebugger::SortObjectsByTime()
```

[Разбор связанной реализации](symbols-0065.md#sym-64298)

<a id="sym-64367"></a>

## SRewindDebugger::ShouldSortObjectsByTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 76 · prototype

```
bool SRewindDebugger::ShouldSortObjectsByTime() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64299)

<a id="sym-64368"></a>

## SRewindDebugger::OnPreviewKeyDown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 78 · prototype

```
FReply SRewindDebugger::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0065.md#sym-64300)

<a id="sym-64369"></a>

## SRewindDebugger::SupportsKeyboardFocus

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 79 · function

```
bool SRewindDebugger::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-64370"></a>

## SRewindDebugger::MakeObjectSelectionMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 97 · prototype

```
TSharedRef<SWidget> SRewindDebugger::MakeObjectSelectionMenu()
```

[Разбор связанной реализации](symbols-0065.md#sym-64302)

Комментарий исходника

```
debug object selector
```

<a id="sym-64371"></a>

## SRewindDebugger::SetDebuggedObject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 98 · prototype

```
void SRewindDebugger::SetDebuggedObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-0065.md#sym-64301)

<a id="sym-64372"></a>

## SRewindDebugger::OnSelectActorClicked

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 100 · prototype

```
FReply SRewindDebugger::OnSelectActorClicked()
```

[Разбор связанной реализации](symbols-0065.md#sym-64337)

<a id="sym-64373"></a>

## SRewindDebugger::MakeFilterMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 104 · prototype

```
TSharedRef<SWidget> SRewindDebugger::MakeFilterMenu()
```

[Разбор связанной реализации](symbols-0065.md#sym-64332)

<a id="sym-64374"></a>

## SRewindDebugger::OnSelectedTrackChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 110 · prototype

```
void SRewindDebugger::OnSelectedTrackChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0065.md#sym-64335)

<a id="sym-64375"></a>

## SRewindDebugger::OnContextMenuOpening

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebugger.h, строка 116 · prototype

```
TSharedPtr<SWidget> SRewindDebugger::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0065.md#sym-64336)

<a id="sym-64376"></a>

## SRewindDebuggerDetails::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerDetails.cpp, строка 7 · function

```
void SRewindDebuggerDetails::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-64377"></a>

## SRewindDebuggerDetails::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerDetails.h, строка 16 · function

```
SRewindDebuggerDetails::SLATE_BEGIN_ARGS(SRewindDebuggerDetails)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-64378"></a>

## SRewindDebuggerDetails::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerDetails.h, строка 17 · prototype

```
SRewindDebuggerDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-64379"></a>

## SRewindDebuggerTimelineTableRow::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 17 · function

```
SRewindDebuggerTimelineTableRow::SLATE_BEGIN_ARGS(SRewindDebuggerTimelineTableRow)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-64380"></a>

## SRewindDebuggerTimelineTableRow::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 18 · function

```
SRewindDebuggerTimelineTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 18–38

```
22 Вызывает STableRow::Construct(STableRow::FArguments(), InOwnerTableView)
23 Записывает в Style значение &FRewindDebuggerStyle::Get().GetWidgetStyle<FTableRowStyle>("RewindDebugger.TableRow")
25 Вызывает SetExpanderArrowVisibility(EVisibility::Collapsed)
27 Вызывает SetHover(TAttribute<bool>::CreateLambda([this]() { if (auto TableView = OwnerTablePtr.Pin()) { if (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef())) { return (*Track)->GetIsHovered(); } } return false; }))
```

<a id="sym-64381"></a>

## SRewindDebuggerTimelineTableRow::SLATE_END_ARGS::__anon164f37900102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 28 · function

```
SRewindDebuggerTimelineTableRow::SLATE_END_ARGS::__anon164f37900102()
```

Лямбда AST · строки 28–37

```
27 Захват лямбды — [this]
29 Если (auto TableView = OwnerTablePtr.Pin())
31   Если (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef()))
33     Возвращает (*Track)->GetIsHovered()
36 Возвращает false
```

<a id="sym-64382"></a>

## SRewindDebuggerTimelineTableRow::GetIndentLevel

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 40 · function

```
int32 SRewindDebuggerTimelineTableRow::GetIndentLevel() const
```

AST · строки 40–44

```
43 Возвращает 0
```

<a id="sym-64383"></a>

## SRewindDebuggerTimelineTableRow::OnMouseEnter

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 46 · function

```
void SRewindDebuggerTimelineTableRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 46–56

```
48 Если (auto TableView = OwnerTablePtr.Pin())
50   Если (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef()))
52     Вызывает (*Track)->SetIsTrackHovered(true)
55 Вызывает STableRow::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-64384"></a>

## SRewindDebuggerTimelineTableRow::OnMouseLeave

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 58 · function

```
void SRewindDebuggerTimelineTableRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 58–69

```
60 Вызывает STableRow::OnMouseLeave(MouseEvent)
62 Если (auto TableView = OwnerTablePtr.Pin())
64   Если (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef()))
66     Вызывает (*Track)->SetIsTrackHovered(false)
```

<a id="sym-64385"></a>

## SRewindDebuggerTimelines::SetSelection

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 72 · function

```
void SRewindDebuggerTimelines::SetSelection(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem) const
```

Передаёт управление TreeView->SetSelection с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает TreeView->SetSelection(SelectedItem)
```

<a id="sym-64386"></a>

## SRewindDebuggerTimelines::ScrollTo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 77 · function

```
void SRewindDebuggerTimelines::ScrollTo(double ScrollOffset) const
```

Передаёт управление TreeView->SetScrollOffset с аргументами ScrollOffset. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает TreeView->SetScrollOffset(ScrollOffset)
```

<a id="sym-64387"></a>

## SRewindDebuggerTimelines::TreeViewGenerateRow

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 83 · function

```
TSharedRef<ITableRow> SRewindDebuggerTimelines::TreeViewGenerateRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 83–96

```
85 Объявляет — TSharedPtr<SRewindDebuggerTimelineTableRow> Track = SNew(SRewindDebuggerTimelineTableRow, OwnerTable);
86 Объявляет — TSharedPtr<SWidget> TimelineView = InItem->GetTimelineView();
88 Если (!TimelineView.IsValid())
90   Записывает в TimelineView значение SNew(SSpacer).Size(FVector2D(100, 20))
93 Вызывает Track->SetContent(TimelineView.ToSharedRef())
95 Возвращает Track.ToSharedRef()
```

<a id="sym-64388"></a>

## TimelineViewGetChildren

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 98 · function

```
void TimelineViewGetChildren(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> & OutChildren)
```

AST · строки 98–107

```
100 Вызывает InItem->IterateSubTracks([&OutChildren](TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Track) { if (Track->IsVisible()) { OutChildren.Add(Track); } })
```

<a id="sym-64389"></a>

## TimelineViewGetChildren::__anon164f37900202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 101 · function

```
TimelineViewGetChildren::__anon164f37900202(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Track)
```

Лямбда AST · строки 101–106

```
100 Захват лямбды — [&OutChildren]
102 Если (Track->IsVisible())
104   Вызывает OutChildren.Add(Track)
```

<a id="sym-64390"></a>

## SRewindDebuggerTimelines::TimelineViewExpansionChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 109 · function

```
void SRewindDebuggerTimelines::TimelineViewExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,bool bShouldBeExpanded) const
```

AST · строки 109–113

```
111 Вызывает InItem->SetIsExpanded(bShouldBeExpanded)
112 Вызывает OnExpansionChanged.ExecuteIfBound()
```

<a id="sym-64391"></a>

## SRewindDebuggerTimelines::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 115 · function

```
void SRewindDebuggerTimelines::Construct(const FArguments & InArgs)
```

AST · строки 115–143

```
117 Вызывает SSimpleTimeSlider::Construct(SSimpleTimeSlider::FArguments() .ViewRange(InArgs._ViewRange) .OnViewRangeChanged(InArgs._OnViewRangeChanged) .ClampRange(InArgs._ClampRange) .ScrubPosition(InArgs._ScrubPosition) .OnScrubPositionChanged(InArgs._OnScrubPositionChanged))
124 Записывает в Tracks значение InArgs._Tracks
126 Записывает в OnExpansionChanged значение InArgs._OnExpansionChanged
128 Записывает в TreeView значение SNew(STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>) .OnSelectionChanged(InArgs._OnSelectionChanged) .TreeItemsSource(Tracks) .OnGenerateRow(this, &SRewindDebuggerTimelines::TreeViewGenerateRow) .OnGetChildren_Static(&TimelineViewGetChildren) .OnExpansionChanged(this, &SRewindDebuggerTimelines::TimelineViewExpansionChanged) .SelectionMode(ESelectionMode::Single) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(InArgs._ExternalScrollbar) .OnTreeViewScrolled(InArgs._OnScrolled)
139 Операция — ChildSlot [ TreeView.ToSharedRef() ]
```

<a id="sym-64392"></a>

## SRewindDebuggerTimelines::OnPaint

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 145 · function

```
int32 SRewindDebuggerTimelines::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 145–181

```
147 Объявляет — TRange<double> LocalViewRange = ViewRange.Get();
148 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.GetLocalSize());
151 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
154 Объявляет — FDrawTickArgs TickArgs;
155 Записывает в TickArgs.AllottedGeometry значение AllottedGeometry
156 Записывает в TickArgs.bOnlyDrawMajorTicks значение true
157 Записывает в TickArgs.TickColor значение FLinearColor(0.2f, 0.2f, 0.2f, 0.2f)
158 Записывает в TickArgs.ClippingRect значение MyCullingRect
159 Записывает в TickArgs.DrawEffects значение ESlateDrawEffect::None
160 Записывает в TickArgs.StartLayer значение ++LayerId
161 Записывает в TickArgs.TickOffset значение 0
162 Записывает в TickArgs.MajorTickHeight значение AllottedGeometry.Size.Y
163 Вызывает DrawTicks(OutDrawElements, RangeToScreen, TickArgs)
166 Объявляет — const float XPos = RangeToScreen.InputToLocalX(ScrubPosition.Get());
168 Объявляет — TArray<FVector2D> Points{ {XPos, 0}, { XPos, AllottedGeometry.Size.Y} };
170 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, FLinearColor::White, false )
180 Возвращает LayerId
```

<a id="sym-64393"></a>

## RestoreTimelineExpansion

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 183 · function

```
void RestoreTimelineExpansion(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> Track,TSharedPtr<STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> & TreeView)
```

AST · строки 183–193

```
185 Вызывает TreeView->SetItemExpansion(Track, Track->GetIsExpanded())
186 Если (Track->IsVisible())
188   Вызывает Track->IterateSubTracks([&TreeView](TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SubTrack) { RestoreTimelineExpansion(SubTrack, TreeView); })
```

<a id="sym-64394"></a>

## RestoreTimelineExpansion::__anon164f37900302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 189 · function

```
RestoreTimelineExpansion::__anon164f37900302(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SubTrack)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [&TreeView]
190 Вызывает RestoreTimelineExpansion(SubTrack, TreeView)
```

<a id="sym-64395"></a>

## SRewindDebuggerTimelines::RestoreExpansion

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 195 · function

```
void SRewindDebuggerTimelines::RestoreExpansion()
```

AST · строки 195–201

```
197 Перебор — for (auto& Track : *Tracks)
199   Вызывает ::RestoreTimelineExpansion(Track, TreeView)
```

<a id="sym-64396"></a>

## SRewindDebuggerTimelines::Refresh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.cpp, строка 203 · function

```
void SRewindDebuggerTimelines::Refresh()
```

AST · строки 203–212

```
205 Вызывает TreeView->RebuildList()
207 Если (Tracks)
210   Вызывает RestoreExpansion()
```

<a id="sym-64397"></a>

## SRewindDebuggerTimelines::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 15 · function

```
SRewindDebuggerTimelines::SLATE_BEGIN_ARGS(SRewindDebuggerTimelines)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-64398"></a>

## SRewindDebuggerTimelines::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 17 · prototype

```
SRewindDebuggerTimelines::SLATE_ARGUMENT(TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> *,Tracks)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64399"></a>

## SRewindDebuggerTimelines::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 18 · prototype

```
SRewindDebuggerTimelines::SLATE_ARGUMENT(TSharedPtr<SScrollBar>,ExternalScrollbar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64400"></a>

## SRewindDebuggerTimelines::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 28 · prototype

```
SRewindDebuggerTimelines::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-64401"></a>

## SRewindDebuggerTimelines::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 31 · prototype

```
SRewindDebuggerTimelines::SLATE_ATTRIBUTE(TRange<double>,ClampRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Clamp time range
```

<a id="sym-64402"></a>

## SRewindDebuggerTimelines::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 34 · prototype

```
SRewindDebuggerTimelines::SLATE_EVENT(FOnScrubPositionChanged,OnScrubPositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the scrub position changes
```

<a id="sym-64403"></a>

## SRewindDebuggerTimelines::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 37 · prototype

```
SRewindDebuggerTimelines::SLATE_EVENT(FSimpleDelegate,OnBeginScrubberMovement)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called right before the scrubber begins to move
```

<a id="sym-64404"></a>

## SRewindDebuggerTimelines::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 40 · prototype

```
SRewindDebuggerTimelines::SLATE_EVENT(FSimpleDelegate,OnEndScrubberMovement)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called right after the scrubber handle is released by the user
```

<a id="sym-64405"></a>

## SRewindDebuggerTimelines::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 43 · prototype

```
SRewindDebuggerTimelines::SLATE_EVENT(FOnRangeChanged,OnViewRangeChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the view range changes
```

<a id="sym-64406"></a>

## SRewindDebuggerTimelines::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 45 · prototype

```
SRewindDebuggerTimelines::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-64407"></a>

## SRewindDebuggerTimelines::Refresh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 54 · prototype

```
void SRewindDebuggerTimelines::Refresh()
```

[Разбор связанной реализации](symbols-0065.md#sym-64396)

<a id="sym-64408"></a>

## SRewindDebuggerTimelines::RestoreExpansion

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 55 · prototype

```
void SRewindDebuggerTimelines::RestoreExpansion()
```

[Разбор связанной реализации](symbols-0065.md#sym-64395)

<a id="sym-64409"></a>

## SRewindDebuggerTimelines::SetSelection

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 57 · prototype

```
void SRewindDebuggerTimelines::SetSelection(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> SelectedItem) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64385)

<a id="sym-64410"></a>

## SRewindDebuggerTimelines::ScrollTo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 58 · prototype

```
void SRewindDebuggerTimelines::ScrollTo(double ScrollOffset) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64386)

<a id="sym-64411"></a>

## SRewindDebuggerTimelines::OnPaint

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 60 · prototype

```
int32 SRewindDebuggerTimelines::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64392)

<a id="sym-64412"></a>

## SRewindDebuggerTimelines::TreeViewGenerateRow

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 63 · prototype

```
TSharedRef<ITableRow> SRewindDebuggerTimelines::TreeViewGenerateRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0065.md#sym-64387)

<a id="sym-64413"></a>

## SRewindDebuggerTimelines::TimelineViewExpansionChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTimelines.h, строка 64 · prototype

```
void SRewindDebuggerTimelines::TimelineViewExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,bool bShouldBeExpanded) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64390)

<a id="sym-64414"></a>

## SRewindDebuggerComponentTreeTableRow::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 17 · function

```
SRewindDebuggerComponentTreeTableRow::SLATE_BEGIN_ARGS(SRewindDebuggerComponentTreeTableRow)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-64415"></a>

## SRewindDebuggerComponentTreeTableRow::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 18 · function

```
SRewindDebuggerComponentTreeTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 18–37

```
22 Вызывает STableRow<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>::Construct(STableRow<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>::FArguments(), InOwnerTableView)
23 Записывает в Style значение &FRewindDebuggerStyle::Get().GetWidgetStyle<FTableRowStyle>("RewindDebugger.TableRow")
25 Вызывает SetHover(TAttribute<bool>::CreateLambda([this]() { if (TSharedPtr<ITypedTableView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> TableView = OwnerTablePtr.Pin()) { if (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef())) { return (*Track)->GetIsHovered(); } } return false; }))
```

<a id="sym-64416"></a>

## SRewindDebuggerComponentTreeTableRow::SLATE_END_ARGS::__anone378932b0102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 26 · function

```
SRewindDebuggerComponentTreeTableRow::SLATE_END_ARGS::__anone378932b0102()
```

Лямбда AST · строки 26–36

```
25 Захват лямбды — [this]
27 Если (TSharedPtr<ITypedTableView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> TableView = OwnerTablePtr.Pin())
29   Если (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef()))
31     Возвращает (*Track)->GetIsHovered()
35 Возвращает false
```

<a id="sym-64417"></a>

## SRewindDebuggerComponentTreeTableRow::OnMouseEnter

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 39 · function

```
void SRewindDebuggerComponentTreeTableRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 39–49

```
41 Если (TSharedPtr<ITypedTableView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> TableView = OwnerTablePtr.Pin())
43   Если (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef()))
45     Вызывает (*Track)->SetIsTreeHovered(true)
48 Вызывает STableRow<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-64418"></a>

## SRewindDebuggerComponentTreeTableRow::OnMouseLeave

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 51 · function

```
void SRewindDebuggerComponentTreeTableRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 51–62

```
53 Вызывает STableRow<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>::OnMouseLeave(MouseEvent)
55 Если (TSharedPtr<ITypedTableView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> TableView = OwnerTablePtr.Pin())
57   Если (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* Track = GetItemForThis(TableView.ToSharedRef()))
59     Вызывает (*Track)->SetIsTreeHovered(false)
```

<a id="sym-64419"></a>

## SRewindDebuggerTrackTree::TreeViewGenerateRow

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 66 · function

```
TSharedRef<ITableRow> SRewindDebuggerTrackTree::TreeViewGenerateRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 66–100

```
68 Объявляет — const FSlateIcon ObjectIcon = InItem->GetIcon();
70 Объявляет — const TSharedRef<SLayeredImage> LayeredIcons = SNew(SLayeredImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(ObjectIcon.GetIcon());
74 Если (ObjectIcon.GetOverlayIcon())
76   Вызывает LayeredIcons->AddLayer(ObjectIcon.GetOverlayIcon())
79 Объявляет — TSharedRef<SRewindDebuggerComponentTreeTableRow> Row = SNew(SRewindDebuggerComponentTreeTableRow, OwnerTable);
82 Вызывает Row->SetContent( SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(2) [ LayeredIcons ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(1.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InItem->GetDisplayName()) .Font_Lambda([this, InItem]() { return InItem->GetIsHovered() ? FCoreStyle::GetDefaultFontStyle("Bold", 10) : FCoreStyle::GetDefaultFontStyle("Regular", 10); }) ] )
99 Возвращает Row
```

<a id="sym-64420"></a>

## SRewindDebuggerTrackTree::TreeViewGenerateRow::__anone378932b0202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 95 · function

```
SRewindDebuggerTrackTree::TreeViewGenerateRow::__anone378932b0202()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this, InItem]
95 Возвращает InItem->GetIsHovered() ? FCoreStyle::GetDefaultFontStyle("Bold", 10) : FCoreStyle::GetDefaultFontStyle("Regular", 10)
```

<a id="sym-64421"></a>

## TreeViewGetChildren

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 102 · function

```
void TreeViewGetChildren(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> & OutChildren)
```

AST · строки 102–111

```
104 Вызывает InItem->IterateSubTracks([&OutChildren](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track) { if (Track->IsVisible()) { OutChildren.Add(Track); } })
```

<a id="sym-64422"></a>

## TreeViewGetChildren::__anone378932b0302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 105 · function

```
TreeViewGetChildren::__anone378932b0302(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [&OutChildren]
106 Если (Track->IsVisible())
108   Вызывает OutChildren.Add(Track)
```

<a id="sym-64423"></a>

## SRewindDebuggerTrackTree::TreeViewExpansionChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 113 · function

```
void SRewindDebuggerTrackTree::TreeViewExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,const bool bShouldBeExpanded) const
```

AST · строки 113–117

```
115 Вызывает InItem->SetIsExpanded(bShouldBeExpanded)
116 Вызывает OnExpansionChanged.ExecuteIfBound()
```

<a id="sym-64424"></a>

## SRewindDebuggerTrackTree::SetSelection

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 119 · function

```
void SRewindDebuggerTrackTree::SetSelection(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem) const
```

Передаёт управление TreeView->SetSelection с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает TreeView->SetSelection(SelectedItem)
```

<a id="sym-64425"></a>

## SRewindDebuggerTrackTree::ScrollTo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 124 · function

```
void SRewindDebuggerTrackTree::ScrollTo(const double ScrollOffset) const
```

Передаёт управление TreeView->SetScrollOffset с аргументами ScrollOffset. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает TreeView->SetScrollOffset(ScrollOffset)
```

<a id="sym-64426"></a>

## SRewindDebuggerTrackTree::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 129 · function

```
void SRewindDebuggerTrackTree::Construct(const FArguments & InArgs)
```

AST · строки 129–153

```
131 Записывает в Tracks значение InArgs._Tracks
133 Записывает в TreeView значение SNew(STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>) .TreeItemsSource(Tracks) .OnGenerateRow(this, &SRewindDebuggerTrackTree::TreeViewGenerateRow) .OnGetChildren_Static(&TreeViewGetChildren) .OnExpansionChanged(this, &SRewindDebuggerTrackTree::TreeViewExpansionChanged) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnMouseButtonDoubleClick(InArgs._OnMouseButtonDoubleClick) .ExternalScrollbar(InArgs._ExternalScrollBar) .AllowOverscroll(EAllowOverscroll::No) .OnTreeViewScrolled(InArgs._OnScrolled) .ScrollbarDragFocusCause(EFocusCause::SetDirectly) .OnContextMenuOpening(InArgs._OnContextMenuOpening)
147 Операция — ChildSlot [ TreeView.ToSharedRef() ]
152 Записывает в OnExpansionChanged значение InArgs._OnExpansionChanged
```

<a id="sym-64427"></a>

## RestoreExpansion

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 155 · function

```
void RestoreExpansion(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & Track,TSharedPtr<STreeView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>>> & TreeView)
```

AST · строки 155–162

```
157 Вызывает TreeView->SetItemExpansion(Track, Track->GetIsExpanded())
158 Вызывает Track->IterateSubTracks([&TreeView](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& SubTrack) { RestoreExpansion(SubTrack, TreeView); })
```

<a id="sym-64428"></a>

## RestoreExpansion::__anone378932b0402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 159 · function

```
RestoreExpansion::__anone378932b0402(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& SubTrack)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [&TreeView]
160 Вызывает RestoreExpansion(SubTrack, TreeView)
```

<a id="sym-64429"></a>

## SRewindDebuggerTrackTree::RestoreExpansion

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 164 · function

```
void SRewindDebuggerTrackTree::RestoreExpansion()
```

AST · строки 164–170

```
166 Перебор — for (TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track : *Tracks)
168   Вызывает ::RestoreExpansion(Track, TreeView)
```

<a id="sym-64430"></a>

## SRewindDebuggerTrackTree::Refresh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.cpp, строка 172 · function

```
void SRewindDebuggerTrackTree::Refresh()
```

AST · строки 172–181

```
174 Вызывает TreeView->RebuildList()
176 Если (Tracks)
179   Вызывает RestoreExpansion()
```

<a id="sym-64431"></a>

## SRewindDebuggerTrackTree::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 16 · function

```
SRewindDebuggerTrackTree::SLATE_BEGIN_ARGS(SRewindDebuggerTrackTree)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-64432"></a>

## SRewindDebuggerTrackTree::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 17 · prototype

```
SRewindDebuggerTrackTree::SLATE_ARGUMENT(TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> *,Tracks)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64433"></a>

## SRewindDebuggerTrackTree::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 18 · prototype

```
SRewindDebuggerTrackTree::SLATE_ARGUMENT(TSharedPtr<SScrollBar>,ExternalScrollBar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-64434"></a>

## SRewindDebuggerTrackTree::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 19 · prototype

```
SRewindDebuggerTrackTree::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-64435"></a>

## SRewindDebuggerTrackTree::Refresh

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 33 · prototype

```
void SRewindDebuggerTrackTree::Refresh()
```

[Разбор связанной реализации](symbols-0065.md#sym-64430)

<a id="sym-64436"></a>

## SRewindDebuggerTrackTree::RestoreExpansion

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 34 · prototype

```
void SRewindDebuggerTrackTree::RestoreExpansion()
```

[Разбор связанной реализации](symbols-0065.md#sym-64429)

<a id="sym-64437"></a>

## SRewindDebuggerTrackTree::SetSelection

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 36 · prototype

```
void SRewindDebuggerTrackTree::SetSelection(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> & SelectedItem) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64424)

<a id="sym-64438"></a>

## SRewindDebuggerTrackTree::ScrollTo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 37 · prototype

```
void SRewindDebuggerTrackTree::ScrollTo(double ScrollOffset) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64425)

<a id="sym-64439"></a>

## SRewindDebuggerTrackTree::TreeViewGenerateRow

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 40 · prototype

```
TSharedRef<ITableRow> SRewindDebuggerTrackTree::TreeViewGenerateRow(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64419)

<a id="sym-64440"></a>

## SRewindDebuggerTrackTree::TreeViewExpansionChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/SRewindDebuggerTrackTree.h, строка 41 · prototype

```
void SRewindDebuggerTrackTree::TreeViewExpansionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InItem,bool bShouldBeExpanded) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64423)

<a id="sym-64441"></a>

## URewindDebuggerProjectSettings::URewindDebuggerProjectSettings

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 47 · prototype

```
URewindDebuggerProjectSettings::URewindDebuggerProjectSettings()
```

[Разбор связанной реализации](symbols-0065.md#sym-64214)

<a id="sym-64442"></a>

## URewindDebuggerProjectSettings::GetSectionDescription

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 50 · prototype

```
FText URewindDebuggerProjectSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64219)

<a id="sym-64443"></a>

## URewindDebuggerProjectSettings::GetCategoryName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 53 · prototype

```
FName URewindDebuggerProjectSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64215)

<a id="sym-64444"></a>

## URewindDebuggerSettings::URewindDebuggerSettings

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 79 · prototype

```
URewindDebuggerSettings::URewindDebuggerSettings()
```

[Разбор связанной реализации](symbols-0065.md#sym-64216)

<a id="sym-64445"></a>

## URewindDebuggerSettings::~URewindDebuggerSettings

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 80 · prototype

```
URewindDebuggerSettings::~URewindDebuggerSettings()
```

[Разбор связанной реализации](symbols-0065.md#sym-64218)

<a id="sym-64446"></a>

## URewindDebuggerSettings::GetSectionText

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 83 · prototype

```
FText URewindDebuggerSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64220)

<a id="sym-64447"></a>

## URewindDebuggerSettings::GetSectionDescription

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 84 · prototype

```
FText URewindDebuggerSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64221)

<a id="sym-64448"></a>

## URewindDebuggerSettings::GetCategoryName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 87 · prototype

```
FName URewindDebuggerSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64222)

<a id="sym-64449"></a>

## URewindDebuggerSettings::GetTransportModeForTargetType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 92 · prototype

```
UE_API UE::TraceBasedDebuggers::ETraceTransportMode URewindDebuggerSettings::GetTransportModeForTargetType(EBuildTargetType InTargetType) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64223)

Комментарий исходника

```
Returns the configured transport mode for the provided target type
@param InTargetType Build target type to evaluate
```

<a id="sym-64450"></a>

## URewindDebuggerSettings::SetTransportModeForTargetType

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 98 · prototype

```
UE_API void URewindDebuggerSettings::SetTransportModeForTargetType(EBuildTargetType InTargetType,UE::TraceBasedDebuggers::ETraceTransportMode InTransportMode)
```

[Разбор связанной реализации](symbols-0065.md#sym-64224)

Комментарий исходника

```
Sets a specific transport mode for the provided target type
@param InTargetType Build target type to evaluate
@param InTransportMode New transport mode to use for the provided target
```

<a id="sym-64451"></a>

## URewindDebuggerSettings::Get

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Public/RewindDebuggerSettings.h, строка 147 · prototype

```
UE_API URewindDebuggerSettings & URewindDebuggerSettings::Get()
```

[Разбор связанной реализации](symbols-0065.md#sym-64225)

Комментарий исходника

```
Get Mutable CDO of URewindDebuggerSettings
```

<a id="sym-64452"></a>

## UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Internal/RewindDebuggerRemoteSessionsHandler.h, строка 31 · prototype

```
UE_API void UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint(const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> &,FMessageEndpointBuilder &)
```

[Разбор связанной реализации](symbols-0065.md#sym-64473)

<a id="sym-64453"></a>

## UE::RewindDebugger::FSessionsHandler::OnSubscribingMessageTypes

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Internal/RewindDebuggerRemoteSessionsHandler.h, строка 32 · prototype

```
UE_API void UE::RewindDebugger::FSessionsHandler::OnSubscribingMessageTypes(const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> &,FMessageEndpoint &)
```

[Разбор связанной реализации](symbols-0065.md#sym-64477)

<a id="sym-64454"></a>

## UE::RewindDebugger::FSessionsHandler::OnBuildingFullSessionInfoResponseMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Internal/RewindDebuggerRemoteSessionsHandler.h, строка 33 · prototype

```
UE_API void UE::RewindDebugger::FSessionsHandler::OnBuildingFullSessionInfoResponseMessage(TraceBasedDebuggers::FFullSessionInfoResponseMessage &)
```

[Разбор связанной реализации](symbols-0065.md#sym-64479)

<a id="sym-64455"></a>

## UE::RewindDebugger::FSessionsHandler::OnHandlingFullSessionInfoResponseMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Internal/RewindDebuggerRemoteSessionsHandler.h, строка 34 · prototype

```
UE_API void UE::RewindDebugger::FSessionsHandler::OnHandlingFullSessionInfoResponseMessage(const TraceBasedDebuggers::FFullSessionInfoResponseMessage &,const TSharedPtr<TraceBasedDebuggers::FSessionInfo> &)
```

[Разбор связанной реализации](symbols-0065.md#sym-64480)

<a id="sym-64456"></a>

## RewindDebugger::FRewindDebuggerAnimationRuntime::RecordingStarted

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerAnimationRuntime.h, строка 16 · function

```
void RewindDebugger::FRewindDebuggerAnimationRuntime::RecordingStarted()
```

AST · строки 16–19

```
18 Вызывает UE::Trace::ToggleChannel(TEXT("Animation"), true)
```

<a id="sym-64457"></a>

## RewindDebugger::FRewindDebuggerAnimationRuntime::RecordingStopped

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerAnimationRuntime.h, строка 21 · function

```
void RewindDebugger::FRewindDebuggerAnimationRuntime::RecordingStopped()
```

AST · строки 21–24

```
23 Вызывает UE::Trace::ToggleChannel(TEXT("Animation"), false)
```

<a id="sym-64458"></a>

## RewindDebugger::FRewindDebuggerAnimationRuntime::Clear

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerAnimationRuntime.h, строка 26 · function

```
void RewindDebugger::FRewindDebuggerAnimationRuntime::Clear()
```

AST · строки 26–31

```
28 Ветка препроцессора — #if ANIM_TRACE_ENABLED
29   Вызывает FAnimTrace::Reset()
```

<a id="sym-64459"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::FRewindDebuggerEngineEditorBridge

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 20 · function

```
UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::FRewindDebuggerEngineEditorBridge()
```

AST · строки 20–23

```
20 Инициализирует — : FEngineEditorBridge(LogRewindDebuggerRuntime)
22 Вызывает RegisterRemoteSessionsHandler(MakeShared<FSessionsHandler>())
```

<a id="sym-64460"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 25 · function

```
FRewindDebuggerEngineEditorBridge & UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TRACE_BASED_DEBUGGERS
```

Границы Ctags · строки 25–34

```
27 Объявляет — static FRewindDebuggerEngineEditorBridge EngineEditorBridge;
32 Записывает в bIsInstantiated значение true
33 Возвращает EngineEditorBridge
```

<a id="sym-64461"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::IsInstantiated

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 36 · function

```
bool UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::IsInstantiated()
```

AST · строки 36–39

```
38 Возвращает bIsInstantiated
```

<a id="sym-64462"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnInitializeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 41 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnInitializeInternal()
```

AST · строки 41–64

```
43 Объявляет — using namespace UE::TraceBasedDebuggers;
45 Ветка препроцессора — #if WITH_EDITOR
46   Записывает в PIEStartedHandle значение FWorldDelegates::OnPIEStarted.AddRaw(this, &FRewindDebuggerEngineEditorBridge::HandlePIEStarted)
49 Если (FRewindDebuggerRuntime* Runtime = FRewindDebuggerRuntime::Instance())
51   Записывает в RecordingStartedHandle значение Runtime->RecordingStarted.AddRaw(this, &FRewindDebuggerEngineEditorBridge::HandleRecordingStarted)
52   Записывает в RecordingStartFailedHandle значение Runtime->RecordingStartFailed.AddRaw(this, &FRewindDebuggerEngineEditorBridge::HandleRecordingStartFailed)
53   Записывает в RecordingStoppedHandle значение Runtime->RecordingStopped.AddRaw(this, &FRewindDebuggerEngineEditorBridge::HandleRecordingStopped)
55   Вызывает Runtime->OnTraceConnectionDetailsUpdated().AddRaw(this, &FRewindDebuggerEngineEditorBridge::HandleTraceConnectionDetailsUpdated)
59   Если (Runtime->IsRecording())
61     Вызывает HandleRecordingStarted()
```

<a id="sym-64463"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnTearDownInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 66 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnTearDownInternal()
```

AST · строки 66–87

```
68 Ветка препроцессора — #if WITH_EDITOR
69   Вызывает FWorldDelegates::OnPIEStarted.Remove(PIEStartedHandle)
72 Вызывает FTSTicker::RemoveTicker(DeferredShowMessageOnScreenHandle)
74 Если (FRewindDebuggerRuntime* Runtime = FRewindDebuggerRuntime::Instance())
76   Вызывает Runtime->RecordingStarted.Remove(RecordingStartedHandle)
77   Вызывает Runtime->RecordingStartFailed.Remove(RecordingStartFailedHandle)
78   Вызывает Runtime->RecordingStopped.Remove(RecordingStoppedHandle)
79   Вызывает Runtime->OnTraceConnectionDetailsUpdated().RemoveAll(this)
82   Если (Runtime->IsRecording())
84     Вызывает HandleRecordingStopped()
```

<a id="sym-64464"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::AddOnScreenRecordingMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 89 · function

```
bool UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::AddOnScreenRecordingMessage(float DummyDeltaTime)
```

AST · строки 89–122

```
91 Объявляет — constexpr bool bContinueLooping = false;
92 Если (!GEngine)
94   Возвращает bContinueLooping
97 Если (!IsInGameThread())
99   Если (!DeferredShowMessageOnScreenHandle.IsValid())
101     Записывает в DeferredShowMessageOnScreenHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FRewindDebuggerEngineEditorBridge::AddOnScreenRecordingMessage))
104   Возвращает bContinueLooping
107 Вызывает DeferredShowMessageOnScreenHandle.Reset()
109 Объявляет — const FText RecordingStartedMessage = NSLOCTEXT("RewindDebugger", "OnScreenRecordingStartedMessage", "Rewind Debugger recording in progress...");
111 Если (RecordingMessageKey == 0)
113   Записывает в RecordingMessageKey значение GetTypeHash(RecordingStartedMessage.ToString())
118 Объявляет — constexpr float MessageDurationSeconds = 3600.0f;
119 Вызывает GEngine->AddOnScreenDebugMessage(RecordingMessageKey, MessageDurationSeconds, FColor::Red, RecordingStartedMessage.ToString())
121 Возвращает bContinueLooping
```

<a id="sym-64465"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::RemoveOnScreenRecordingMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 124 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::RemoveOnScreenRecordingMessage()
```

AST · строки 124–142

```
126 Вызывает ensure(IsInGameThread())
128 Если (!GEngine)
130   Завершает вызов без значения
133 Если (DeferredShowMessageOnScreenHandle.IsValid())
135   Вызывает FTSTicker::RemoveTicker(DeferredShowMessageOnScreenHandle)
136   Вызывает DeferredShowMessageOnScreenHandle.Reset()
138 Иначе
138   Если (RecordingMessageKey != 0)
140     Вызывает GEngine->RemoveOnScreenDebugMessage(RecordingMessageKey)
```

<a id="sym-64466"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStartedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 144 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStartedInternal()
```

Передаёт управление AddOnScreenRecordingMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает AddOnScreenRecordingMessage()
```

<a id="sym-64467"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStoppedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 149 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStoppedInternal()
```

Передаёт управление RemoveOnScreenRecordingMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает RemoveOnScreenRecordingMessage()
```

<a id="sym-64468"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::BuildRecordingStatusInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 154 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::BuildRecordingStatusInternal(TraceBasedDebuggers::FRecordingStatusMessage & OutStatusMessage) const
```

AST · строки 154–163

```
156 Если (const FRewindDebuggerRuntime* Runtime = FRewindDebuggerRuntime::Instance())
158   Записывает в OutStatusMessage.DebuggerId значение Runtime->GetDebuggerId()
159   Записывает в OutStatusMessage.RequesterId значение Runtime->GetRecordingRequesterId()
160   Записывает в OutStatusMessage.ElapsedTime значение Runtime->GetAccumulatedRecordingTime()
161   Записывает в OutStatusMessage.BufferedDataBytesSize значение Runtime->GetBufferedDataBytesSize()
```

<a id="sym-64469"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleTraceConnectionDetailsUpdated

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 165 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleTraceConnectionDetailsUpdated() const
```

AST · строки 165–176

```
167 Объявляет — TraceBasedDebuggers::FTraceConnectionDetailsMessage ConnectionDetailsMessage;
168 Записывает в ConnectionDetailsMessage.InstanceId значение FApp::GetInstanceId()
170 Если (const FRewindDebuggerRuntime* Runtime = FRewindDebuggerRuntime::Instance())
172   Записывает в ConnectionDetailsMessage.TraceDetails значение Runtime->GetCurrentTraceConnectionDetails()
175 Вызывает GetSessionsManager()->PublishMessage(ConnectionDetailsMessage)
```

<a id="sym-64470"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleRecordingStartFailed

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 178 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleRecordingStartFailed(const FText & InFailureReason) const
```

AST · строки 178–190

```
180 Ветка препроцессора — #if !WITH_EDITOR
181   Если (GEngine)
184     Объявляет — const FText ErrorMessage = FText::FormatOrdered(NSLOCTEXT("RewindDebugger", "StartRecordingFailedOnScreenMessage", "Failed to start debug trace recording. {0}"), InFailureReason);
186     Объявляет — constexpr float MessageDurationSeconds = 4.0f;
187     Вызывает GEngine->AddOnScreenDebugMessage(RecordingMessageKey, MessageDurationSeconds, FColor::Red, ErrorMessage.ToString())
```

<a id="sym-64471"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandlePIEStarted

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 192 · function

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandlePIEStarted(UGameInstance * GameInstance)
```

AST · строки 192–201

```
194 Если (const FRewindDebuggerRuntime* Runtime = FRewindDebuggerRuntime::Instance())
196   Если (Runtime->IsRecording())
198     Вызывает AddOnScreenRecordingMessage()
```

<a id="sym-64472"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerEngineEditorBridge.cpp, строка 210 · function

```
FRewindDebuggerEngineEditorBridge & UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TRACE_BASED_DEBUGGERS → #else
```

Границы Ctags · строки 210–214

```
212 Объявляет — static FRewindDebuggerEngineEditorBridge EngineEditorBridge;
213 Возвращает EngineEditorBridge
```

<a id="sym-64473"></a>

## UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 16 · function

```
void UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint(const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> & InSessionsManager,FMessageEndpointBuilder & InEndPointBuilder)
```

AST · строки 16–49

```
20 Вызывает InEndPointBuilder .Handling<FStartRecordingCommand>([](const FStartRecordingCommand& InMessage, const TSharedRef<IMessageContext>& InContext) { UE_AUTORTFM_ONCOMMIT(InMessage, InContext) { if (::RewindDebugger::FRewindDebuggerRuntime* Runtime = ::RewindDebugger::FRewindDebuggerRuntime::Instance()) { Runtime->StartRecording(InMessage); } }; }) .Handling<FStopRecordingCommand>([](const FStopRecordingCommand&, const TSharedRef<IMessageContext>&) { UE_AUTORTFM_ONCOMMIT() { if (::RewindDebugger::FRewindDebuggerRuntime* Runtime = ::RewindDebugger::FRewindDebuggerRuntime::Instance()) { Runtime->StopRecording(); } }; })
43 Вызывает ::RewindDebugger::IterateExtensions([&InSessionsManager, &InEndPointBuilder](IRewindDebuggerRuntimeExtension* Extension) { Extension->RegisterMessageHandlers(InSessionsManager, InEndPointBuilder); } )
```

<a id="sym-64474"></a>

## UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint::__anon47317e180102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 22 · function

```
UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint::__anon47317e180102(const FStartRecordingCommand& InMessage, const TSharedRef<IMessageContext>& InContext)
```

Лямбда AST · строки 22–30

```
21 Захват лямбды — []
23 Вложенное определение — UE_AUTORTFM_ONCOMMIT(InMessage, InContext)
29 Операция — ;
```

<a id="sym-64475"></a>

## UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint::__anon47317e180202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 32 · function

```
UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint::__anon47317e180202(const FStopRecordingCommand&, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 32–40

```
31 Захват лямбды — []
33 Вложенное определение — UE_AUTORTFM_ONCOMMIT()
39 Операция — ;
```

<a id="sym-64476"></a>

## UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint::__anon47317e180302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 44 · function

```
UE::RewindDebugger::FSessionsHandler::OnCreatingMessageEndpoint::__anon47317e180302(IRewindDebuggerRuntimeExtension* Extension)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&InSessionsManager, &InEndPointBuilder]
45 Вызывает Extension->RegisterMessageHandlers(InSessionsManager, InEndPointBuilder)
```

<a id="sym-64477"></a>

## UE::RewindDebugger::FSessionsHandler::OnSubscribingMessageTypes

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 51 · function

```
void UE::RewindDebugger::FSessionsHandler::OnSubscribingMessageTypes(const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> & InSessionsManager,FMessageEndpoint & InMessageEndpoint)
```

AST · строки 51–71

```
55 Если (InSessionsManager)
57   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FStartRecordingCommand>()
58   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FStopRecordingCommand>()
61 Вызывает InMessageEndpoint.Subscribe<FStartRecordingCommand>()
62 Вызывает InMessageEndpoint.Subscribe<FStopRecordingCommand>()
65 Вызывает ::RewindDebugger::IterateExtensions([&InSessionsManager, &InMessageEndpoint](IRewindDebuggerRuntimeExtension* Extension) { Extension->RegisterMessageTypes(InSessionsManager, InMessageEndpoint); } )
```

<a id="sym-64478"></a>

## UE::RewindDebugger::FSessionsHandler::OnSubscribingMessageTypes::__anon47317e180402

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 66 · function

```
UE::RewindDebugger::FSessionsHandler::OnSubscribingMessageTypes::__anon47317e180402(IRewindDebuggerRuntimeExtension* Extension)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [&InSessionsManager, &InMessageEndpoint]
67 Вызывает Extension->RegisterMessageTypes(InSessionsManager, InMessageEndpoint)
```

<a id="sym-64479"></a>

## UE::RewindDebugger::FSessionsHandler::OnBuildingFullSessionInfoResponseMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 73 · function

```
void UE::RewindDebugger::FSessionsHandler::OnBuildingFullSessionInfoResponseMessage(TraceBasedDebuggers::FFullSessionInfoResponseMessage & InMessage)
```

AST · строки 73–87

```
76 Если (const ::RewindDebugger::FRewindDebuggerRuntime* Runtime = ::RewindDebugger::FRewindDebuggerRuntime::Instance())
78   Записывает в InMessage.RecordingRequesterId значение Runtime->GetRecordingRequesterId()
79   Записывает в InMessage.DebuggerId значение DebuggerGuid
```

<a id="sym-64480"></a>

## UE::RewindDebugger::FSessionsHandler::OnHandlingFullSessionInfoResponseMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRemoteSessionsHandler.cpp, строка 89 · function

```
void UE::RewindDebugger::FSessionsHandler::OnHandlingFullSessionInfoResponseMessage(const TraceBasedDebuggers::FFullSessionInfoResponseMessage & InMessage,const TSharedPtr<TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

AST · строки 89–102

```
92 Пустое тело функции.
```

<a id="sym-64481"></a>

## RewindDebugger::FRewindDebuggerRuntime::FRewindDebuggerRuntime

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 22 · function

```
RewindDebugger::FRewindDebuggerRuntime::FRewindDebuggerRuntime()
```

AST · строки 22–28

```
23 Инициализирует — : FRuntimeModule(LogRewindDebuggerRuntime, UE::RewindDebugger::DebuggerGuid)
25 Записывает в DebuggerName значение TEXT("RewindDebugger")
26 Записывает в AutoRecordCommand значение TEXT("StartRewindDebuggerRecording")
27 Записывает в HostAddressCommand значение TEXT("HostAddress")
```

<a id="sym-64482"></a>

## RewindDebugger::FRewindDebuggerRuntime::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 30 · function

```
void RewindDebugger::FRewindDebuggerRuntime::Initialize()
```

AST · строки 30–33

```
32 Записывает в InternalInstance значение new FRewindDebuggerRuntime()
```

<a id="sym-64483"></a>

## RewindDebugger::FRewindDebuggerRuntime::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 35 · function

```
void RewindDebugger::FRewindDebuggerRuntime::Shutdown()
```

AST · строки 35–39

```
37 Операция — delete InternalInstance
38 Записывает в InternalInstance значение nullptr
```

<a id="sym-64484"></a>

## RewindDebugger::FRewindDebuggerRuntime::StartRecording

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 41 · function

```
void RewindDebugger::FRewindDebuggerRuntime::StartRecording()
```

AST · строки 41–51

```
43 Объявляет — using namespace UE::TraceBasedDebuggers;
44 Вызывает FRuntimeModule::StartRecording(FStartRecordingCommandMessage { .InstanceId = FApp::GetInstanceId(), .Target = TEXT("127.0.0.1"), .RecordingMode = ERecordingMode::Live, .TransportMode = ETraceTransportMode::TraceServer })
```

<a id="sym-64485"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnEnableRequiredTraceChannelsInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 53 · function

```
void RewindDebugger::FRewindDebuggerRuntime::OnEnableRequiredTraceChannelsInternal()
```

AST · строки 53–58

```
55 Вызывает UE::Trace::ToggleChannel(TEXT("Object"), true)
56 Вызывает UE::Trace::ToggleChannel(TEXT("ObjectProperties"), true)
57 Вызывает UE::Trace::ToggleChannel(TEXT("Frame"), true)
```

<a id="sym-64486"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartingInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 60 · function

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartingInternal()
```

AST · строки 60–83

```
62 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
63   Вызывает FObjectTrace::Reset()
66 Вызывает ClearRecording.Broadcast()
69 Вызывает IterateExtensions([](IRewindDebuggerRuntimeExtension* Extension) { Extension->Clear(); } )
77 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
78   Цикл — for (TObjectIterator<UWorld> World; World; ++World)
80     Вызывает FObjectTrace::ResetWorldElapsedTime(*World)
```

<a id="sym-64487"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartingInternal::__anond358139b0102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 70 · function

```
RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartingInternal::__anond358139b0102(IRewindDebuggerRuntimeExtension* Extension)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Вызывает Extension->Clear()
```

<a id="sym-64488"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 85 · function

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal()
```

AST · строки 85–112

```
88 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { // trace each play-in-editor world, and all the actors in it. for (TObjectIterator<UWorld> World; World; ++World) { TRACE_WORLD(*World); for (TActorIterator<AController> Iterator(*World); Iterator; ++Iterator) { if (APawn* Pawn = Iterator->GetPawn()) { TRACE_PAWN_POSSESS(static_cast<UObject*>(*Iterator), static_cast<UObject*>(Pawn)); } } } })
106 Вызывает IterateExtensions([](IRewindDebuggerRuntimeExtension* Extension) { Extension->RecordingStarted(); })
111 Вызывает RecordingStarted.Broadcast()
```

<a id="sym-64489"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal::__anond358139b0202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 89 · function

```
RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal::__anond358139b0202
```

Лямбда AST · строки 89–103

```
88 Захват лямбды — [this]
91 Цикл — for (TObjectIterator<UWorld> World; World; ++World)
93   Вызывает TRACE_WORLD(*World)
95   Цикл — for (TActorIterator<AController> Iterator(*World); Iterator; ++Iterator)
97     Если (APawn* Pawn = Iterator->GetPawn())
99       Вызывает TRACE_PAWN_POSSESS(static_cast<UObject*>(*Iterator), static_cast<UObject*>(Pawn))
```

<a id="sym-64490"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal::__anond358139b0302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 107 · function

```
RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal::__anond358139b0302(IRewindDebuggerRuntimeExtension* Extension)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Вызывает Extension->RecordingStarted()
```

<a id="sym-64491"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartFailedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 114 · function

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartFailedInternal(const FText & FailureReason)
```

Передаёт управление RecordingStartFailed.Broadcast с аргументами FailureReason. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает RecordingStartFailed.Broadcast(FailureReason)
```

<a id="sym-64492"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStoppedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 119 · function

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStoppedInternal()
```

AST · строки 119–129

```
122 Вызывает IterateExtensions([](IRewindDebuggerRuntimeExtension* Extension) { Extension->RecordingStopped(); } )
128 Вызывает RecordingStopped.Broadcast()
```

<a id="sym-64493"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStoppedInternal::__anond358139b0402

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntime.cpp, строка 123 · function

```
RewindDebugger::FRewindDebuggerRuntime::OnRecordingStoppedInternal::__anond358139b0402(IRewindDebuggerRuntimeExtension* Extension)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — []
124 Вызывает Extension->RecordingStopped()
```

<a id="sym-64494"></a>

## FRewindDebuggerRuntimeModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 19 · prototype

```
void FRewindDebuggerRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64496)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-64495"></a>

## FRewindDebuggerRuntimeModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 20 · prototype

```
void FRewindDebuggerRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64500)

<a id="sym-64496"></a>

## FRewindDebuggerRuntimeModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 28 · function

```
void FRewindDebuggerRuntimeModule::StartupModule()
```

AST · строки 28–73

```
30 Если (RewindDebugger::FRewindDebuggerRuntime::Instance() == nullptr)
32   Вызывает RewindDebugger::FRewindDebuggerRuntime::Initialize()
35 Вызывает ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("RewindDebugger.StartRecording"), TEXT("Starts making a rewind debugger recording."), FConsoleCommandWithArgsDelegate::CreateLambda([](const TArray<FString>& Args) { UE_AUTORTFM_ONCOMMIT(Args) { if (RewindDebugger::FRewindDebuggerRuntime* Runtime = RewindDebugger::FRewindDebuggerRuntime::Instance()) { Runtime->StartRecording(Args); } }; }), ECVF_Default ))
51 Вызывает ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("RewindDebugger.StopRecording"), TEXT("Stops the current rewind debugger recording."), FConsoleCommandWithArgsDelegate::CreateLambda([](const TArray<FString>& Args) { UE_AUTORTFM_ONCOMMIT(Args) { if (RewindDebugger::FRewindDebuggerRuntime* Runtime = RewindDebugger::FRewindDebuggerRuntime::Instance()) { Runtime->StopRecording(); } }; }), ECVF_Default ))
67 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &AnimationExtension)
69 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([]() { UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get().Initialize(); })
```

<a id="sym-64497"></a>

## FRewindDebuggerRuntimeModule::StartupModule::__anon8772ec610102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 39 · function

```
FRewindDebuggerRuntimeModule::StartupModule::__anon8772ec610102(const TArray<FString>& Args)
```

Лямбда AST · строки 39–47

```
38 Захват лямбды — []
40 Вложенное определение — UE_AUTORTFM_ONCOMMIT(Args)
46 Операция — ;
```

<a id="sym-64498"></a>

## FRewindDebuggerRuntimeModule::StartupModule::__anon8772ec610202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 55 · function

```
FRewindDebuggerRuntimeModule::StartupModule::__anon8772ec610202(const TArray<FString>& Args)
```

Лямбда AST · строки 55–63

```
54 Захват лямбды — []
56 Вложенное определение — UE_AUTORTFM_ONCOMMIT(Args)
62 Операция — ;
```

<a id="sym-64499"></a>

## FRewindDebuggerRuntimeModule::StartupModule::__anon8772ec610302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 70 · function

```
FRewindDebuggerRuntimeModule::StartupModule::__anon8772ec610302()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Вызывает UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get().Initialize()
```

<a id="sym-64500"></a>

## FRewindDebuggerRuntimeModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 75 · function

```
void FRewindDebuggerRuntimeModule::ShutdownModule()
```

AST · строки 75–98

```
77 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
78 Перебор — for (IConsoleObject* ConsoleObject : ConsoleObjects)
80   Если (ConsoleObject)
82     Вызывает ConsoleManager.UnregisterConsoleObject(ConsoleObject)
85 Вызывает ConsoleObjects.Empty()
87 Вызывает RewindDebugger::FRewindDebuggerRuntime::Shutdown()
89 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &AnimationExtension)
93 Объявляет — using namespace UE::RewindDebugger;
94 Если (FRewindDebuggerEngineEditorBridge::IsInstantiated())
96   Вызывает FRewindDebuggerEngineEditorBridge::Get().TearDown()
```

<a id="sym-64501"></a>

## IMPLEMENT_MODULE

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 100 · prototype

```
IMPLEMENT_MODULE(FRewindDebuggerRuntimeModule,RewindDebuggerRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-64502"></a>

## IMPLEMENT_MODULE

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Private/RewindDebuggerRuntimeModule.cpp, строка 104 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,RewindDebuggerRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-64503"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::FRewindDebuggerEngineEditorBridge

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 24 · prototype

```
UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::FRewindDebuggerEngineEditorBridge()
```

[Разбор связанной реализации](symbols-0065.md#sym-64459)

<a id="sym-64504"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::~FRewindDebuggerEngineEditorBridge

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 26 · prototype

```
UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::~FRewindDebuggerEngineEditorBridge()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-64505"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 28 · prototype

```
UE_API FRewindDebuggerEngineEditorBridge & UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0065.md#sym-64460) · [вариант 2](symbols-0065.md#sym-64472)

Употребления имени в той же области · [строка 71](symbols-0065.md#sym-64499)

<a id="sym-64506"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::IsInstantiated

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 31 · prototype

```
UE_API bool UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::IsInstantiated()
```

[Разбор связанной реализации](symbols-0065.md#sym-64461)

Комментарий исходника

```
@return Whether the static instance has been created (i.e., Get() was called and teardown is required)
```

<a id="sym-64507"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnInitializeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 34 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnInitializeInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64462)

<a id="sym-64508"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnTearDownInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 35 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnTearDownInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64463)

<a id="sym-64509"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStartedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 36 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStartedInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64466)

<a id="sym-64510"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStoppedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 37 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::OnRecordingStoppedInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64467)

<a id="sym-64511"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::BuildRecordingStatusInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 38 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::BuildRecordingStatusInternal(TraceBasedDebuggers::FRecordingStatusMessage & OutStatusMessage) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64468)

<a id="sym-64512"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::AddOnScreenRecordingMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 40 · prototype

```
bool UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::AddOnScreenRecordingMessage(float DummyDeltaTime=0.1f)
```

[Разбор связанной реализации](symbols-0065.md#sym-64464)

<a id="sym-64513"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::RemoveOnScreenRecordingMessage

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 41 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::RemoveOnScreenRecordingMessage()
```

[Разбор связанной реализации](symbols-0065.md#sym-64465)

<a id="sym-64514"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleRecordingStartFailed

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 42 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleRecordingStartFailed(const FText & InFailureReason) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64470)

<a id="sym-64515"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandlePIEStarted

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 43 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandlePIEStarted(UGameInstance * GameInstance)
```

[Разбор связанной реализации](symbols-0065.md#sym-64471)

<a id="sym-64516"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleTraceConnectionDetailsUpdated

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 45 · prototype

```
void UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::HandleTraceConnectionDetailsUpdated() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64469)

<a id="sym-64517"></a>

## UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerEngineEditorBridge.h, строка 70 · prototype

```
FRewindDebuggerEngineEditorBridge & UE::RewindDebugger::FRewindDebuggerEngineEditorBridge::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0065.md#sym-64460) · [вариант 2](symbols-0065.md#sym-64472)

Употребления имени в той же области · [строка 71](symbols-0065.md#sym-64499)

<a id="sym-64518"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRewindDebuggerRuntime,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-64519"></a>

## RewindDebugger::FRewindDebuggerRuntime::FRewindDebuggerRuntime

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 30 · prototype

```
UE_API RewindDebugger::FRewindDebuggerRuntime::FRewindDebuggerRuntime()
```

[Разбор связанной реализации](symbols-0065.md#sym-64481)

<a id="sym-64520"></a>

## RewindDebugger::FRewindDebuggerRuntime::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 32 · prototype

```
UE_API void RewindDebugger::FRewindDebuggerRuntime::Initialize()
```

[Разбор связанной реализации](symbols-0065.md#sym-64482)

<a id="sym-64521"></a>

## RewindDebugger::FRewindDebuggerRuntime::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 33 · prototype

```
UE_API void RewindDebugger::FRewindDebuggerRuntime::Shutdown()
```

[Разбор связанной реализации](symbols-0065.md#sym-64483)

<a id="sym-64522"></a>

## RewindDebugger::FRewindDebuggerRuntime::Instance

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 34 · function

```
FRewindDebuggerRuntime * RewindDebugger::FRewindDebuggerRuntime::Instance()
```

AST · строки 34–37

```
36 Возвращает InternalInstance
```

<a id="sym-64523"></a>

## RewindDebugger::FRewindDebuggerRuntime::StartRecording

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 39 · prototype

```
UE_API void RewindDebugger::FRewindDebuggerRuntime::StartRecording()
```

[Разбор связанной реализации](symbols-0065.md#sym-64484)

<a id="sym-64524"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartingInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 51 · prototype

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartingInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64486)

Комментарий исходника

```
~ Begin FRuntimeModule interface
```

<a id="sym-64525"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 52 · prototype

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartedInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64488)

<a id="sym-64526"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartFailedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 53 · prototype

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStartFailedInternal(const FText & FailureReason)
```

[Разбор связанной реализации](symbols-0065.md#sym-64491)

<a id="sym-64527"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnRecordingStoppedInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 54 · prototype

```
void RewindDebugger::FRewindDebuggerRuntime::OnRecordingStoppedInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64492)

<a id="sym-64528"></a>

## RewindDebugger::FRewindDebuggerRuntime::OnEnableRequiredTraceChannelsInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/Public/RewindDebuggerRuntime/RewindDebuggerRuntime.h, строка 55 · prototype

```
void RewindDebugger::FRewindDebuggerRuntime::OnEnableRequiredTraceChannelsInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64485)

<a id="sym-64529"></a>

## FRewindDebuggerVLog::OnShowDebugInfo

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 35 · function

```
void FRewindDebuggerVLog::OnShowDebugInfo(UCanvas * Canvas,APlayerController * Player)
```

AST · строки 35–79

```
37 Записывает в ScreenTextY значение 60
38 Если (IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
40   Если (RewindDebugger->IsPIESimulating())
43     Если (Canvas->SceneView->ViewActor)
45       Перебор — for (FVisualLogEntry& Entry : ImmediateRenderQueue)
47         Вызывает RenderLogEntry(Entry, Canvas)
50       Вызывает ImmediateRenderQueue.SetNum(0)
53   Иначе
55     Вызывает ObjectsVisited.Empty()
56     Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
58       Объявляет — const double CurrentTraceTime = RewindDebugger->CurrentTraceTime();
60       Объявляет — bool bFrameFound;
61       Объявляет — TraceServices::FFrame CurrentFrame;
63       Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
64       Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session);
65       Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentTraceTime, CurrentFrame)
68       Если (bFrameFound)
70         Если (const IVisualLoggerProvider* VisualLoggerProvider = Session->ReadProvider<IVisualLoggerProvider>("VisualLoggerProvider"))
72           Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*VisualLoggerProvider);
73           Вызывает AddLogEntries(RewindDebugger->GetDebuggedObjects(), CurrentFrame.StartTime, CurrentFrame.EndTime, VisualLoggerProvider, Canvas)
```

<a id="sym-64530"></a>

## FRewindDebuggerVLog::~FRewindDebuggerVLog

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 81 · function

```
FRewindDebuggerVLog::~FRewindDebuggerVLog()
```

AST · строки 81–97

```
83 Вызывает UDebugDrawService::Unregister(DelegateHandle)
85 Если (UToolMenus* Menus = UToolMenus::Get())
87   Если (UToolMenu* CategoriesMenu = Menus->FindMenu(UE::RewindDebugger::VLog::CategoriesMenuName))
89     Вызывает CategoriesMenu->RemoveSection(UE::RewindDebugger::VLog::MenuSectionName)
93 Если (ToolMenuRegistrationHandle.IsValid())
95   Вызывает UToolMenus::UnRegisterStartupCallback(ToolMenuRegistrationHandle)
```

<a id="sym-64531"></a>

## FRewindDebuggerVLog::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 99 · function

```
void FRewindDebuggerVLog::Initialize()
```

AST · строки 99–137

```
101 Записывает в ToolMenuRegistrationHandle значение UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([this]() { LogCategoryFilterWidget = SNew(UE::RewindDebugger::SLogCategoryFilter); UToolMenu* CategoriesMenu = UToolMenus::Get()->ExtendMenu(UE::RewindDebugger::VLog::CategoriesMenuName); TWeakPtr<UE::RewindDebugger::SLogCategoryFilter> WeakFilter = LogCategoryFilterWidget; CategoriesMenu->AddDynamicSection("Visual Logger", FNewToolMenuDelegate::CreateLambda([WeakFilter](UToolMenu* InMenu) { if (const TSharedPtr<UE::RewindDebugger::SLogCategoryFilter> Filter = WeakFilter.Pin()) { Filter->RefreshCategoryList(); FToolMenuSection& Section = InMenu->AddSection("Visual Logger"); Section.AddEntry(FToolMenuEntry::InitWidget( "VLog Category Filter", Filter.ToSharedRef(), FText::GetEmpty(), true, true, true)); } }) ); }) )
127 Объявляет — FVisualLoggerTraceDevice& TraceDevice = FVisualLoggerTraceDevice::Get();
128 Вызывает TraceDevice.ImmediateRenderDelegate.BindRaw(this, &FRewindDebuggerVLog::ImmediateRender)
130 Записывает в DelegateHandle значение UDebugDrawService::Register(TEXT("VirtualTextureResidency")/*TEXT("VisLog")*/, FDebugDrawDelegate::CreateRaw(this, &FRewindDebuggerVLog::OnShowDebugInfo))
132 Записывает в MonospaceFont значение TStrongObjectPtr<UFont>(NewObject<UFont>(GetTransientPackage(), NAME_None, RF_Transient))
133 Записывает в MonospaceFont->FontCacheType значение EFontCacheType::Runtime
134 Записывает в MonospaceFont->RuntimeFontSource значение ERuntimeFontSource::CoreStyleDefault
135 Записывает в MonospaceFont->LegacyFontName значение FName("Mono")
136 Записывает в MonospaceFont->LegacyFontSize значение 9
```

<a id="sym-64532"></a>

## FRewindDebuggerVLog::Initialize::__anonbd8b20230102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 102 · function

```
FRewindDebuggerVLog::Initialize::__anonbd8b20230102()
```

Лямбда AST · строки 102–124

```
101 Захват лямбды — [this]
103 Записывает в LogCategoryFilterWidget значение SNew(UE::RewindDebugger::SLogCategoryFilter)
105 Объявляет — UToolMenu* CategoriesMenu = UToolMenus::Get()->ExtendMenu(UE::RewindDebugger::VLog::CategoriesMenuName);
106 Объявляет — TWeakPtr<UE::RewindDebugger::SLogCategoryFilter> WeakFilter = LogCategoryFilterWidget;
107 Вызывает CategoriesMenu->AddDynamicSection("Visual Logger", FNewToolMenuDelegate::CreateLambda([WeakFilter](UToolMenu* InMenu) { if (const TSharedPtr<UE::RewindDebugger::SLogCategoryFilter> Filter = WeakFilter.Pin()) { Filter->RefreshCategoryList(); FToolMenuSection& Section = InMenu->AddSection("Visual Logger"); Section.AddEntry(FToolMenuEntry::InitWidget( "VLog Category Filter", Filter.ToSharedRef(), FText::GetEmpty(), true, true, true)); } }) )
```

<a id="sym-64533"></a>

## FRewindDebuggerVLog::Initialize::__anonbd8b20230102::__anonbd8b20230202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 108 · function

```
FRewindDebuggerVLog::Initialize::__anonbd8b20230102::__anonbd8b20230202(UToolMenu* InMenu)
```

Лямбда AST · строки 108–122

```
107 Захват лямбды — [WeakFilter]
109 Если (const TSharedPtr<UE::RewindDebugger::SLogCategoryFilter> Filter = WeakFilter.Pin())
111   Вызывает Filter->RefreshCategoryList()
113   Объявляет — FToolMenuSection& Section = InMenu->AddSection("Visual Logger");
114   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "VLog Category Filter", Filter.ToSharedRef(), FText::GetEmpty(), true, true, true))
```

<a id="sym-64534"></a>

## MatchCategoryFilters

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 139 · function

```
bool MatchCategoryFilters(const FName & CategoryName,ELogVerbosity::Type Verbosity)
```

AST · строки 139–143

```
141 Объявляет — URewindDebuggerVLogSettings& Settings = URewindDebuggerVLogSettings::Get();
142 Возвращает Settings.DisplayCategories.Contains(CategoryName) && Verbosity <= Settings.GetCategoryVerbosity(CategoryName)
```

<a id="sym-64535"></a>

## FRewindDebuggerVLog::RenderLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 145 · function

```
void FRewindDebuggerVLog::RenderLogEntry(const FVisualLogEntry & Entry,UCanvas * Canvas)
```

AST · строки 145–160

```
147 Если (UE::RewindDebugger::VLog::CVarRewindDebuggerVLogUseActor.GetValueOnAnyThread())
150   Если (AVLogRenderingActor* RenderingActor = GetRenderingActor())
152     Вызывает RenderingActor->AddLogEntry(Entry)
155 Иначе
155   Если (const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
157     Объявляет — UWorld* World = RewindDebugger->GetWorldToVisualize();
158     Вызывает FVisualLogEntryRenderer::RenderLogEntry(World, Entry, &MatchCategoryFilters, Canvas, GEngine->GetMediumFont(), MonospaceFont.Get(), ScreenTextY)
```

<a id="sym-64536"></a>

## FRewindDebuggerVLog::ImmediateRender

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 162 · function

```
void FRewindDebuggerVLog::ImmediateRender(const UObject * Object,const FVisualLogEntry & Entry)
```

AST · строки 162–171

```
164 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
165   Объявляет — uint64 ObjectId = FObjectTrace::GetObjectId(Object);
166   Если (DebuggedObjectIds.Contains(ObjectId))
168     Вызывает ImmediateRenderQueue.Add(Entry)
```

<a id="sym-64537"></a>

## FRewindDebuggerVLog::IsCategoryActive

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 173 · function

```
bool FRewindDebuggerVLog::IsCategoryActive(const FName & Category)
```

AST · строки 173–177

```
175 Объявляет — URewindDebuggerVLogSettings& Settings = URewindDebuggerVLogSettings::Get();
176 Возвращает Settings.DisplayCategories.Contains(Category)
```

<a id="sym-64538"></a>

## FRewindDebuggerVLog::ToggleCategory

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 179 · function

```
void FRewindDebuggerVLog::ToggleCategory(const FName & Category)
```

AST · строки 179–183

```
181 Вызывает URewindDebuggerVLogSettings::Get().ToggleCategory(Category)
```

<a id="sym-64539"></a>

## FRewindDebuggerVLog::AddLogEntries

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 185 · function

```
void FRewindDebuggerVLog::AddLogEntries(const TArray<TSharedPtr<FDebugObjectInfo>> & Components,float StartTime,float EndTime,const IVisualLoggerProvider * VisualLoggerProvider,UCanvas * Canvas)
```

AST · строки 185–208

```
187 Перебор — for (const TSharedPtr<FDebugObjectInfo>& ComponentInfo : Components)
189   Объявляет — const uint64 ObjectId = ComponentInfo->GetUObjectId();
190   Если (!ObjectsVisited.Contains(ObjectId))
192     Вызывает ObjectsVisited.Add(ObjectId)
193     Вызывает VisualLoggerProvider->ReadVisualLogEntryTimeline(ObjectId, [this, StartTime, EndTime, Canvas](const IVisualLoggerProvider::VisualLogEntryTimeline& TimelineData) { TimelineData.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, Canvas](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& LogEntry) { if (InStartTime >= StartTime && InStartTime <= EndTime) { RenderLogEntry(LogEntry, Canvas); } return TraceServices::EEventEnumerate::Continue; }); })
206   Вызывает AddLogEntries(ComponentInfo->Children, StartTime, EndTime, VisualLoggerProvider, Canvas)
```

<a id="sym-64540"></a>

## FRewindDebuggerVLog::AddLogEntries::__anonbd8b20230302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 194 · function

```
FRewindDebuggerVLog::AddLogEntries::__anonbd8b20230302(const IVisualLoggerProvider::VisualLogEntryTimeline& TimelineData)
```

Лямбда AST · строки 194–203

```
193 Захват лямбды — [this, StartTime, EndTime, Canvas]
195 Вызывает TimelineData.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, Canvas](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& LogEntry) { if (InStartTime >= StartTime && InStartTime <= EndTime) { RenderLogEntry(LogEntry, Canvas); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64541"></a>

## FRewindDebuggerVLog::AddLogEntries::__anonbd8b20230302::__anonbd8b20230402

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 196 · function

```
FRewindDebuggerVLog::AddLogEntries::__anonbd8b20230302::__anonbd8b20230402(double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& LogEntry)
```

Лямбда AST · строки 196–202

```
195 Захват лямбды — [this, StartTime, EndTime, Canvas]
197 Если (InStartTime >= StartTime && InStartTime <= EndTime)
199   Вызывает RenderLogEntry(LogEntry, Canvas)
201 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64542"></a>

## FRewindDebuggerVLog::GetRenderingActor

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 210 · function

```
AVLogRenderingActor * FRewindDebuggerVLog::GetRenderingActor()
```

AST · строки 210–223

```
212 Если (!VLogActor.IsValid())
214   Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
215   Если (GIsEditor && EditorEngine && EditorEngine->PlayWorld)
217     Объявляет — FActorSpawnParameters SpawnParameters;
218     Обновляет SpawnParameters.ObjectFlags операцией |= с RF_Transient
219     Записывает в VLogActor значение EditorEngine->PlayWorld->SpawnActor<AVLogRenderingActor>(SpawnParameters)
222 Возвращает VLogActor.Get()
```

<a id="sym-64543"></a>

## FRewindDebuggerVLog::Update

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 225 · function

```
void FRewindDebuggerVLog::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 225–227

```
226 Пустое тело функции.
```

<a id="sym-64544"></a>

## FRewindDebuggerVLog::OnTrackListChanged

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.cpp, строка 229 · function

```
void FRewindDebuggerVLog::OnTrackListChanged(IRewindDebugger * RewindDebugger)
```

AST · строки 229–240

```
231 Объявляет — const TArray<TSharedPtr<FDebugObjectInfo>>& DebuggedObjects = RewindDebugger->GetDebuggedObjects();
232 Вызывает DebuggedObjectIds.Reset(DebuggedObjects.Num())
233 Перебор — for (const TSharedPtr<FDebugObjectInfo>& Object : DebuggedObjects)
235   Если (Object->Id.IsSet())
237     Вызывает DebuggedObjectIds.Push(Object->GetUObjectId())
```

<a id="sym-64545"></a>

## FRewindDebuggerVLog::OnShowDebugInfo

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 31 · prototype

```
void FRewindDebuggerVLog::OnShowDebugInfo(UCanvas * Canvas,APlayerController * Player)
```

[Разбор связанной реализации](symbols-0065.md#sym-64529)

<a id="sym-64546"></a>

## FRewindDebuggerVLog::~FRewindDebuggerVLog

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 32 · prototype

```
FRewindDebuggerVLog::~FRewindDebuggerVLog()
```

[Разбор связанной реализации](symbols-0065.md#sym-64530)

<a id="sym-64547"></a>

## FRewindDebuggerVLog::GetName

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 34 · function

```
FString FRewindDebuggerVLog::GetName()
```

Возвращает результат TEXT с аргументами "FRewindDebuggerVLog". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает TEXT("FRewindDebuggerVLog")
```

<a id="sym-64548"></a>

## FRewindDebuggerVLog::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 39 · prototype

```
void FRewindDebuggerVLog::Initialize()
```

[Разбор связанной реализации](symbols-0065.md#sym-64531)

<a id="sym-64549"></a>

## FRewindDebuggerVLog::ToggleCategory

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 40 · prototype

```
void FRewindDebuggerVLog::ToggleCategory(const FName & Category)
```

[Разбор связанной реализации](symbols-0065.md#sym-64538)

<a id="sym-64550"></a>

## FRewindDebuggerVLog::IsCategoryActive

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 41 · prototype

```
bool FRewindDebuggerVLog::IsCategoryActive(const FName & Category)
```

[Разбор связанной реализации](symbols-0065.md#sym-64537)

<a id="sym-64551"></a>

## FRewindDebuggerVLog::Update

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 44 · prototype

```
void FRewindDebuggerVLog::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0065.md#sym-64543)

<a id="sym-64552"></a>

## FRewindDebuggerVLog::OnTrackListChanged

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 45 · prototype

```
void FRewindDebuggerVLog::OnTrackListChanged(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0065.md#sym-64544)

<a id="sym-64553"></a>

## FRewindDebuggerVLog::AddLogEntries

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 48 · prototype

```
void FRewindDebuggerVLog::AddLogEntries(const TArray<TSharedPtr<FDebugObjectInfo>> & Components,float StartTime,float EndTime,const class IVisualLoggerProvider * Provider,UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0065.md#sym-64539)

<a id="sym-64554"></a>

## FRewindDebuggerVLog::ImmediateRender

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 49 · prototype

```
void FRewindDebuggerVLog::ImmediateRender(const UObject * Object,const FVisualLogEntry & Entry)
```

[Разбор связанной реализации](symbols-0065.md#sym-64536)

<a id="sym-64555"></a>

## FRewindDebuggerVLog::RenderLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 50 · prototype

```
void FRewindDebuggerVLog::RenderLogEntry(const FVisualLogEntry & Entry,UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0065.md#sym-64535)

<a id="sym-64556"></a>

## FRewindDebuggerVLog::GetRenderingActor

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLog.h, строка 52 · prototype

```
AVLogRenderingActor * FRewindDebuggerVLog::GetRenderingActor()
```

[Разбор связанной реализации](symbols-0065.md#sym-64542)

<a id="sym-64557"></a>

## FRewindDebuggerVLogModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogModule.cpp, строка 21 · function

```
void FRewindDebuggerVLogModule::StartupModule()
```

AST · строки 21–30

```
23 Ветка препроцессора — #if ENABLE_REWINDDEBUGGER_VLOG_INTEGRATION
24   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerVLogExtension)
25   Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &VLogTraceModule)
26   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GVisualLogTrackCreator)
28   Вызывает RewindDebuggerVLogExtension.Initialize()
```

<a id="sym-64558"></a>

## FRewindDebuggerVLogModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogModule.cpp, строка 32 · function

```
void FRewindDebuggerVLogModule::ShutdownModule()
```

AST · строки 32–39

```
34 Ветка препроцессора — #if ENABLE_REWINDDEBUGGER_VLOG_INTEGRATION
35   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerVLogExtension)
36   Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &VLogTraceModule)
37   Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GVisualLogTrackCreator)
```

<a id="sym-64559"></a>

## IMPLEMENT_MODULE

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogModule.cpp, строка 41 · prototype

```
IMPLEMENT_MODULE(FRewindDebuggerVLogModule,RewindDebuggerVLog)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-64560"></a>

## FRewindDebuggerVLogModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogModule.h, строка 16 · prototype

```
void FRewindDebuggerVLogModule::StartupModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64557)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-64561"></a>

## FRewindDebuggerVLogModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogModule.h, строка 17 · prototype

```
void FRewindDebuggerVLogModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64558)

<a id="sym-64562"></a>

## URewindDebuggerVLogSettings::URewindDebuggerVLogSettings

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 8 · function

```
URewindDebuggerVLogSettings::URewindDebuggerVLogSettings()
```

AST · строки 8–14

```
10 Вызывает FCoreDelegates::OnPreExit.AddLambda([]() { Get().SaveConfig(); })
```

<a id="sym-64563"></a>

## URewindDebuggerVLogSettings::URewindDebuggerVLogSettings::__anon86b638940102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 11 · function

```
URewindDebuggerVLogSettings::URewindDebuggerVLogSettings::__anon86b638940102()
```

Лямбда AST · строки 11–13

```
10 Захват лямбды — []
12 Вызывает Get().SaveConfig()
```

<a id="sym-64564"></a>

## URewindDebuggerVLogSettings::GetSectionText

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 18 · function

```
FText URewindDebuggerVLogSettings::GetSectionText() const
```

AST · строки 18–21

```
20 Возвращает NSLOCTEXT("RewindDebuggerVLogSettings", "RewindDebuggerVLogSettingsName", "Rewind Debugger (Visual Log)")
```

<a id="sym-64565"></a>

## URewindDebuggerVLogSettings::GetSectionDescription

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 23 · function

```
FText URewindDebuggerVLogSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebuggerVLogSettings", "RewindDebuggerVLogSettingsDescription", "Configure options for the visual log tracks in the Rewind Debugger.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает NSLOCTEXT("RewindDebuggerVLogSettings", "RewindDebuggerVLogSettingsDescription", "Configure options for the visual log tracks in the Rewind Debugger.")
```

<a id="sym-64566"></a>

## URewindDebuggerVLogSettings::GetCategoryName

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 30 · function

```
FName URewindDebuggerVLogSettings::GetCategoryName() const
```

AST · строки 30–33

```
32 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-64567"></a>

## URewindDebuggerVLogSettings::ToggleCategory

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 35 · function

```
void URewindDebuggerVLogSettings::ToggleCategory(FName Category)
```

AST · строки 35–43

```
37 Если (DisplayCategories.Remove(Category) == 0)
39   Вызывает DisplayCategories.Add(Category)
41 Вызывает Modify()
42 Вызывает SaveConfig()
```

<a id="sym-64568"></a>

## URewindDebuggerVLogSettings::PostLoad

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 45 · function

```
void URewindDebuggerVLogSettings::PostLoad()
```

AST с фрагментами · строки 45–63

```
47 Вызывает Super::PostLoad()
49 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DisplayVerbosity != 0)
52 Перебор — for (const FName& Category : DisplayCategories)
54   Если (!DisplayCategoryVerbosities.Contains(Category))
56     Вызывает DisplayCategoryVerbosities.Add(Category, DisplayVerbosity)
59 Записывает в DisplayVerbosity значение 0
60 Вызывает SaveConfig()
62 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-64569"></a>

## URewindDebuggerVLogSettings::SetCategoryVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 65 · function

```
void URewindDebuggerVLogSettings::SetCategoryVerbosity(FName Category,ELogVerbosity::Type Verbosity)
```

AST · строки 65–70

```
67 Вызывает DisplayCategoryVerbosities.Add(Category, static_cast<uint8>(Verbosity))
68 Вызывает Modify()
69 Вызывает SaveConfig()
```

<a id="sym-64570"></a>

## URewindDebuggerVLogSettings::GetCategoryVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 72 · function

```
ELogVerbosity::Type URewindDebuggerVLogSettings::GetCategoryVerbosity(FName Category) const
```

AST · строки 72–80

```
74 Если (const uint8* Verbosity = DisplayCategoryVerbosities.Find(Category))
76   Возвращает static_cast<ELogVerbosity::Type>(*Verbosity)
79 Возвращает ELogVerbosity::Display
```

<a id="sym-64571"></a>

## URewindDebuggerVLogSettings::Get

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.cpp, строка 82 · function

```
URewindDebuggerVLogSettings & URewindDebuggerVLogSettings::Get()
```

Границы Ctags с фрагментами · строки 82–88

```
84 Объявляет — URewindDebuggerVLogSettings* MutableCDO = GetMutableDefault<URewindDebuggerVLogSettings>();
85 Операция — check(MutableCDO != nullptr) return *MutableCDO
```

<a id="sym-64572"></a>

## URewindDebuggerVLogSettings::URewindDebuggerVLogSettings

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 19 · prototype

```
URewindDebuggerVLogSettings::URewindDebuggerVLogSettings()
```

[Разбор связанной реализации](symbols-0065.md#sym-64562)

<a id="sym-64573"></a>

## URewindDebuggerVLogSettings::GetSectionText

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 22 · prototype

```
FText URewindDebuggerVLogSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64564)

<a id="sym-64574"></a>

## URewindDebuggerVLogSettings::GetSectionDescription

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 23 · prototype

```
FText URewindDebuggerVLogSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64565)

<a id="sym-64575"></a>

## URewindDebuggerVLogSettings::GetCategoryName

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 26 · prototype

```
FName URewindDebuggerVLogSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64566)

<a id="sym-64576"></a>

## URewindDebuggerVLogSettings::PostLoad

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 27 · prototype

```
void URewindDebuggerVLogSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0065.md#sym-64568)

<a id="sym-64577"></a>

## URewindDebuggerVLogSettings::ToggleCategory

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 28 · prototype

```
void URewindDebuggerVLogSettings::ToggleCategory(FName Category)
```

[Разбор связанной реализации](symbols-0065.md#sym-64567)

<a id="sym-64578"></a>

## URewindDebuggerVLogSettings::SetCategoryVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 42 · prototype

```
void URewindDebuggerVLogSettings::SetCategoryVerbosity(FName Category,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0065.md#sym-64569)

<a id="sym-64579"></a>

## URewindDebuggerVLogSettings::GetCategoryVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 43 · prototype

```
ELogVerbosity::Type URewindDebuggerVLogSettings::GetCategoryVerbosity(FName Category) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64570)

<a id="sym-64580"></a>

## URewindDebuggerVLogSettings::Get

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/RewindDebuggerVLogSettings.h, строка 45 · prototype

```
URewindDebuggerVLogSettings & URewindDebuggerVLogSettings::Get()
```

[Разбор связанной реализации](symbols-0065.md#sym-64571)

<a id="sym-64581"></a>

## AVLogRenderingActor::AVLogRenderingActor

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.cpp, строка 8 · function

```
AVLogRenderingActor::AVLogRenderingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-64582"></a>

## AVLogRenderingActor::~AVLogRenderingActor

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.cpp, строка 12 · function

```
AVLogRenderingActor::~AVLogRenderingActor()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-64583"></a>

## AVLogRenderingActor::Reset

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.cpp, строка 16 · function

```
void AVLogRenderingActor::Reset()
```

AST · строки 16–20

```
18 Вызывает DebugShapes.Reset()
19 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-64584"></a>

## AVLogRenderingActor::AddLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.cpp, строка 22 · function

```
void AVLogRenderingActor::AddLogEntry(const FVisualLogEntry & Entry)
```

AST · строки 22–26

```
24 Вызывает GetDebugShapes(Entry, false, DebugShapes)
25 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-64585"></a>

## AVLogRenderingActor::IterateDebugShapes

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.cpp, строка 28 · function

```
void AVLogRenderingActor::IterateDebugShapes(TFunction<void (const AVisualLoggerRenderingActorBase::FTimelineDebugShapes & Shapes)> Callback)
```

AST · строки 28–32

```
30 Вызывает Callback(DebugShapes)
31 Вызывает DebugShapes.Reset()
```

<a id="sym-64586"></a>

## AVLogRenderingActor::MatchCategoryFilters

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.cpp, строка 34 · function

```
bool AVLogRenderingActor::MatchCategoryFilters(const FName & CategoryName,ELogVerbosity::Type Verbosity) const
```

AST · строки 34–38

```
36 Объявляет — URewindDebuggerVLogSettings& Settings = URewindDebuggerVLogSettings::Get();
37 Возвращает Settings.DisplayCategories.Contains(CategoryName) && Verbosity <= Settings.GetCategoryVerbosity(CategoryName)
```

<a id="sym-64587"></a>

## AVLogRenderingActor::~AVLogRenderingActor

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.h, строка 21 · prototype

```
AVLogRenderingActor::~AVLogRenderingActor()
```

[Разбор связанной реализации](symbols-0065.md#sym-64582)

<a id="sym-64588"></a>

## AVLogRenderingActor::Reset

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.h, строка 22 · prototype

```
void AVLogRenderingActor::Reset()
```

[Разбор связанной реализации](symbols-0065.md#sym-64583)

<a id="sym-64589"></a>

## AVLogRenderingActor::AddLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.h, строка 23 · prototype

```
void AVLogRenderingActor::AddLogEntry(const FVisualLogEntry & LogEntry)
```

[Разбор связанной реализации](symbols-0065.md#sym-64584)

<a id="sym-64590"></a>

## AVLogRenderingActor::IterateDebugShapes

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.h, строка 25 · prototype

```
void AVLogRenderingActor::IterateDebugShapes(TFunction<void (const FTimelineDebugShapes &)> Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-64591"></a>

## AVLogRenderingActor::MatchCategoryFilters

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogRenderingActor.h, строка 26 · prototype

```
bool AVLogRenderingActor::MatchCategoryFilters(const FName & CategoryName,ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64586)

<a id="sym-64592"></a>

## FVLogTraceModule::GetModuleInfo

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.cpp, строка 9 · function

```
void FVLogTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 9–13

```
11 Записывает в OutModuleInfo.Name значение ModuleName
12 Записывает в OutModuleInfo.DisplayName значение TEXT("VisualLogger")
```

<a id="sym-64593"></a>

## FVLogTraceModule::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.cpp, строка 15 · function

```
void FVLogTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–21

```
17 Объявляет — TSharedPtr<FVisualLoggerProvider> VisualLoggerProvider = MakeShared<FVisualLoggerProvider>(InSession);
18 Вызывает InSession.AddProvider(FVisualLoggerProvider::ProviderName, VisualLoggerProvider, VisualLoggerProvider)
20 Вызывает InSession.AddAnalyzer(new FVisualLoggerAnalyzer(InSession, *VisualLoggerProvider))
```

<a id="sym-64594"></a>

## FVLogTraceModule::GetLoggers

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.cpp, строка 23 · function

```
void FVLogTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 23–26

```
25 Вызывает OutLoggers.Add(TEXT("VisualLogger"))
```

<a id="sym-64595"></a>

## FVLogTraceModule::GenerateReports

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.cpp, строка 28 · function

```
void FVLogTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-64596"></a>

## FVLogTraceModule::GetModuleInfo

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.h, строка 14 · prototype

```
void FVLogTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0065.md#sym-64592)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-64597"></a>

## FVLogTraceModule::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.h, строка 15 · prototype

```
void FVLogTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0065.md#sym-64593)

<a id="sym-64598"></a>

## FVLogTraceModule::GetLoggers

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.h, строка 16 · prototype

```
void FVLogTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0065.md#sym-64594)

<a id="sym-64599"></a>

## FVLogTraceModule::GenerateReports

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.h, строка 17 · prototype

```
void FVLogTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0065.md#sym-64595)

<a id="sym-64600"></a>

## FVLogTraceModule::GetCommandLineArgument

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VLogTraceModule.h, строка 18 · function

```
const TCHAR * FVLogTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "visuallogger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("visuallogger")
```

<a id="sym-64601"></a>

## __anon5b71be1c0111::RenderDescription

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.cpp, строка 20 · function

```
void __anon5b71be1c0111::RenderDescription(UWorld * World,UCanvas * Canvas,UFont * Font,const FVisualLogShapeElement * ElementToDraw,const FVector & Position,const FColor & Color,int Index,int Count)
```

AST · строки 20–36

```
22 Если (Canvas)
24   Если (!ElementToDraw->Description.IsEmpty())
26     Объявляет — const FSceneView* View = Canvas->SceneView;
27     Если (View->GetCullingFrustum().IntersectPoint(Position))
29       Объявляет — const FVector3f ScreenLoc = UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(Canvas, Position);
30       Вызывает Canvas->SetDrawColor(Color)
31       Объявляет — const FString PrintString = Count == 1 ? ElementToDraw->Description : FString::Printf(TEXT("%s_%d"), *ElementToDraw->Description, Index);
32       Вызывает Canvas->Canvas->DrawShadowedString(ScreenLoc.X, ScreenLoc.Y, PrintString, Font, Color)
```

<a id="sym-64602"></a>

## __anon5b71be1c0111::RenderCircle

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.cpp, строка 39 · function

```
void __anon5b71be1c0111::RenderCircle(UWorld * World,const FVector & Center,const FVector & UpAxis,float Radius,float Thickness,const FColor & Color,uint8 DepthPriority)
```

AST · строки 39–46

```
41 Объявляет — const FQuat Rotation = FQuat::FindBetweenNormals(FVector::UpVector, UpAxis);
42 Объявляет — const FVector XAxis = Rotation.RotateVector(FVector::XAxisVector);
43 Объявляет — const FVector YAxis = Rotation.RotateVector(FVector::YAxisVector);
45 Вызывает DrawCircle(World, Center, XAxis, YAxis, Color, Radius, CircleSegments, false, -1, DepthPriority, Thickness)
```

<a id="sym-64603"></a>

## __anon5b71be1c0111::IsPolygonWindingCorrect

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.cpp, строка 48 · function

```
bool __anon5b71be1c0111::IsPolygonWindingCorrect(const TArray<FVector> & Verts)
```

AST · строки 48–59

```
51 Если (Verts.Num() >= 3)
53   Объявляет — const FVector SurfaceNormal = FVector::CrossProduct(Verts[1] - Verts[0], Verts[2] - Verts[0]);
54   Объявляет — const double TestDot = FVector::DotProduct(SurfaceNormal, FVector::UpVector);
55   Возвращает TestDot > 0.
58 Возвращает false
```

<a id="sym-64604"></a>

## __anon5b71be1c0111::GetPolygonMesh

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.cpp, строка 60 · function

```
void __anon5b71be1c0111::GetPolygonMesh(const FVisualLogShapeElement * ElementToDraw,TArray<FVector> & Vertices,TArray<int32> Indices,const FVector & VertexOffset=FVector::ZeroVector)
```

AST · строки 60–104

```
62 Объявляет — FClipSMPolygon InPoly(ElementToDraw->Points.Num());
63 Записывает в InPoly.FaceNormal значение FVector::UpVector
65 Объявляет — const bool bHasCorrectWinding = IsPolygonWindingCorrect(ElementToDraw->Points);
66 Если (bHasCorrectWinding)
68   Цикл — for (int32 Index = 0; Index < ElementToDraw->Points.Num(); Index++)
70     Объявляет — FClipSMVertex v1;
71     Записывает в v1.Pos значение (FVector3f)ElementToDraw->Points[Index]
72     Вызывает InPoly.Vertices.Add(v1)
75 Иначе
77   Цикл — for (int32 Index = ElementToDraw->Points.Num() - 1; Index >= 0; Index--)
79     Объявляет — FClipSMVertex v1;
80     Записывает в v1.Pos значение (FVector3f)ElementToDraw->Points[Index]
81     Вызывает InPoly.Vertices.Add(v1)
85 Объявляет — TArray<FClipSMTriangle> OutTris;
87 Объявляет — const bool bTriangulated = FGeomTools::TriangulatePoly(OutTris, InPoly, false);
88 Если (bTriangulated)
90   Объявляет — int32 LastIndex = 0;
92   Вызывает FGeomTools::RemoveRedundantTriangles(OutTris)
93   Перебор — for (const auto& CurrentTri : OutTris)
96     Вызывает Vertices.Add(FVector(CurrentTri.Vertices[0].Pos) + VertexOffset)
97     Вызывает Vertices.Add(FVector(CurrentTri.Vertices[1].Pos) + VertexOffset)
98     Вызывает Vertices.Add(FVector(CurrentTri.Vertices[2].Pos) + VertexOffset)
99     Вызывает Indices.Add(LastIndex++)
100     Вызывает Indices.Add(LastIndex++)
101     Вызывает Indices.Add(LastIndex++)
```

<a id="sym-64605"></a>

## FVisualLogEntryRenderer::RenderLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.cpp, строка 108 · function

```
void FVisualLogEntryRenderer::RenderLogEntry(class UWorld * World,const FVisualLogEntry & Entry,TFunctionRef<bool (const FName &,ELogVerbosity::Type)> MatchCategoryFilters,UCanvas * Canvas,UFont * Font,UFont * MonospaceFont,int32 & ScreenTextY)
```

AST · строки 108–446

```
111 Объявляет — const float InverseDPI = 1.f / Canvas->GetDPIScale();
113 Перебор — for(const FVisualLogLine& LogLine : Entry.LogLines)
115   Если (MatchCategoryFilters(LogLine.Category, LogLine.Verbosity))
117     Обновляет ScreenTextY операцией += с Canvas->Canvas->DrawShadowedString(20, ScreenTextY, LogLine.Line, (LogLine.bMonospace && MonospaceFont) ? MonospaceFont : Font, LogLine.Color) * InverseDPI
121 Объявляет — const FVisualLogShapeElement* ElementToDraw = Entry.ElementsToDraw.GetData();
122 Объявляет — const int32 ElementsCount = Entry.ElementsToDraw.Num();
124 Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementsCount; ++ElementIndex, ++ElementToDraw)
126   Если (!MatchCategoryFilters(ElementToDraw->Category, ElementToDraw->Verbosity))
128     Переходит к следующей итерации — continue;
131   Объявляет — uint8 DepthPriority = SDPG_Foreground;
133   Объявляет — const FVector NavOffset(0., 0., 15.);
134   Объявляет — const FVector CorridorOffset = NavOffset * 1.25f;
135   Объявляет — const FColor Color = ElementToDraw->GetFColor();
136   Объявляет — const EVisualLoggerShapeElement ElementType = ElementToDraw->GetType();
145   Выбор ветви — switch (ElementType)
147     Ветка EVisualLoggerShapeElement::SinglePoint
148     Ветка EVisualLoggerShapeElement::Sphere
149     Ветка EVisualLoggerShapeElement::WireSphere
151       Объявляет — const float Radius = float(ElementToDraw->Radius);
152       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
153       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
155       Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
157         Объявляет — const FVector& Point = ElementToDraw->Points[Index];
159         Если (ElementType == EVisualLoggerShapeElement::WireSphere)
162           Вызывает RenderCircle(World, Point, FVector(1,0,0), Radius, 1.5, Color, DepthPriority)
163           Вызывает RenderCircle(World, Point, FVector(0,1,0), Radius, 1.5, Color, DepthPriority)
164           Вызывает RenderCircle(World, Point, FVector(0,0,1), Radius, 1.5, Color, DepthPriority)
166         Иначе
168           Если (Radius < UE_SMALL_NUMBER || ElementType == EVisualLoggerShapeElement::SinglePoint)
170             Вызывает DrawDebugPoint(World, Point, 16, Color, false, -1, DepthPriority)
172           Иначе
174             Вызывает DrawDebugSphere(World, Point, Radius, CircleSegments, Color, false, -1, DepthPriority)
178         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, Point, Color, Index, NumPoints)
181       Выходит из ближайшего цикла или switch — break;
182     Ветка EVisualLoggerShapeElement::Polygon
184       Объявляет — FDebugRenderSceneProxy::FMesh TestMesh;
185       Объявляет — TArray<FVector> Vertices;
186       Объявляет — TArray<int32> Indices;
187       Вызывает GetPolygonMesh(ElementToDraw, Vertices, Indices, CorridorOffset)
188       Вызывает DrawDebugMesh(World, Vertices, Indices, Color, false, -1, DepthPriority)
190       Выходит из ближайшего цикла или switch — break;
191     Ветка EVisualLoggerShapeElement::Mesh
193       Операция — struct FHeaderData { int32 VerticesNum, FacesNum; FHeaderData(const FVector& InVector) : VerticesNum(static_cast<int32>(InVector.X)), FacesNum(static_cast<int32>(InVector.Y)) {} }
198       Объявляет — const FHeaderData HeaderData(ElementToDraw->Points[0]);
200       Объявляет — TArray<FVector> Vertices;
201       Объявляет — TArray<int32> Indices;
202       Объявляет — int32 StartIndex = 1;
203       Объявляет — int32 EndIndex = StartIndex + HeaderData.VerticesNum;
204       Цикл — for (int32 VIdx = StartIndex; VIdx < EndIndex; VIdx++)
206         Вызывает Vertices.Add(ElementToDraw->Points[VIdx])
209       Записывает в StartIndex значение EndIndex
210       Записывает в EndIndex значение StartIndex + HeaderData.FacesNum
211       Цикл — for (int32 VIdx = StartIndex; VIdx < EndIndex; VIdx++)
213         Объявляет — const FVector &CurrentFace = ElementToDraw->Points[VIdx];
214         Вызывает Indices.Add(static_cast<int32>(CurrentFace.X))
215         Вызывает Indices.Add(static_cast<int32>(CurrentFace.Y))
216         Вызывает Indices.Add(static_cast<int32>(CurrentFace.Z))
218       Вызывает DrawDebugMesh(World, Vertices, Indices, Color, false, -1, DepthPriority)
220       Выходит из ближайшего цикла или switch — break;
221     Ветка EVisualLoggerShapeElement::Segment
223       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
224       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
225       Объявляет — const FVector* Location = ElementToDraw->Points.GetData();
226       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
228       Цикл — for (int32 Index = 0; Index + 1 < NumPoints; Index += 2, Location += 2)
230         Вызывает DrawDebugLine(World, Location[0], Location[1], Color, false, -1, DepthPriority, Thickness)
231         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, (Location[0] + Location[1])/2, Color, Index/2, NumPoints/2)
234       Выходит из ближайшего цикла или switch — break;
235     Ветка EVisualLoggerShapeElement::Path
237       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
238       Объявляет — FVector Location = ElementToDraw->Points[0];
239       Цикл — for (int32 Index = 1; Index < ElementToDraw->Points.Num(); ++Index)
241         Объявляет — const FVector CurrentLocation = ElementToDraw->Points[Index];
242         Вызывает DrawDebugLine(World, Location, CurrentLocation, Color, false, -1, DepthPriority, Thickness)
243         Записывает в Location значение CurrentLocation
246       Выходит из ближайшего цикла или switch — break;
247     Ветка EVisualLoggerShapeElement::Box
248     Ветка EVisualLoggerShapeElement::WireBox
250       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
251       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
252       Объявляет — const FVector* BoxExtent = ElementToDraw->Points.GetData();
253       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
255       Объявляет — FTransform Transform(ElementToDraw->TransformationMatrix);
256       Цикл — for (int32 Index = 0; Index + 1 < NumPoints; Index += 2, BoxExtent += 2)
258         Объявляет — const FBox Box = FBox(*BoxExtent, *(BoxExtent + 1));
260         Вызывает DrawDebugSolidBox(World, Box, Color, Transform, false, -1.f, DepthPriority)
261         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, Transform.TransformPosition(Box.GetCenter()), Color, Index/2, NumPoints/2)
264       Выходит из ближайшего цикла или switch — break;
265     Ветка EVisualLoggerShapeElement::Cone
266     Ветка EVisualLoggerShapeElement::WireCone
268       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
269       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
270       Цикл — for (int32 Index = 0; Index + 2 < ElementToDraw->Points.Num(); Index += 3)
272         Объявляет — const FVector Origin = ElementToDraw->Points[Index];
273         Объявляет — const FVector Direction = ElementToDraw->Points[Index + 1].GetSafeNormal();
274         Объявляет — const FVector Angles = ElementToDraw->Points[Index + 2];
275         Объявляет — const double Length = Angles.X;
277         Объявляет — FVector YAxis, ZAxis;
278         Вызывает Direction.FindBestAxisVectors(YAxis, ZAxis)
280         Вызывает DrawDebugCone(World, Origin, Direction, Length, Angles.Y, Angles.Z, CircleSegments, Color, false, -1.f, DepthPriority, Thickness)
281         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, Origin, Color, Index/3, ElementToDraw->Points.Num()/3)
284       Выходит из ближайшего цикла или switch — break;
285     Ветка EVisualLoggerShapeElement::Cylinder
286     Ветка EVisualLoggerShapeElement::WireCylinder
288       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
289       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
290       Цикл — for (int32 Index = 0; Index + 2 < ElementToDraw->Points.Num(); Index += 3)
292         Объявляет — const FVector Start = ElementToDraw->Points[Index];
293         Объявляет — const FVector End = ElementToDraw->Points[Index + 1];
294         Объявляет — const FVector OtherData = ElementToDraw->Points[Index + 2];
295         Объявляет — const FVector Center = 0.5 * (Start + End);
297         Вызывает DrawDebugCylinder(World, Start, End, static_cast<float>(OtherData.X), CircleSegments, Color, false, -1.f, DepthPriority, Thickness)
298         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, Center, Color, Index/3, ElementToDraw->Points.Num()/3)
301       Выходит из ближайшего цикла или switch — break;
302     Ветка EVisualLoggerShapeElement::Capsule
303     Ветка EVisualLoggerShapeElement::WireCapsule
305       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
306       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
307       Цикл — for (int32 Index = 0; Index + 2 < ElementToDraw->Points.Num(); Index += 3)
309         Объявляет — const FVector Base = ElementToDraw->Points[Index + 0];
310         Объявляет — const FVector FirstData = ElementToDraw->Points[Index + 1];
311         Объявляет — const FVector SecondData = ElementToDraw->Points[Index + 2];
312         Объявляет — const float HalfHeight = static_cast<float>(FirstData.X);
313         Объявляет — const float Radius = static_cast<float>(FirstData.Y);
314         Объявляет — const FQuat Rotation = FQuat(FirstData.Z, SecondData.X, SecondData.Y, SecondData.Z);
316         Объявляет — const FVector Center = Base + Rotation.RotateVector(FVector(0, 0, HalfHeight));
317         Вызывает DrawDebugCapsule(World, Center, HalfHeight, Radius, Rotation, Color, false, -1.f, DepthPriority, Thickness)
318         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, Center, Color, Index/3, ElementToDraw->Points.Num()/3)
321       Выходит из ближайшего цикла или switch — break;
322     Ветка EVisualLoggerShapeElement::NavAreaMesh
324       Если (ElementToDraw->Points.Num() == 0)
326         Переходит к следующей итерации — continue;
329       Операция — struct FHeaderData { float MinZ, MaxZ; FHeaderData(const FVector& InVector) : MinZ(FloatCastChecked<float>(InVector.X, UE::LWC::DefaultFloatPrecision)), MaxZ(FloatCastChecked<float>(InVector.Y, UE::LWC::DefaultFloatPrecision)) {} }
334       Объявляет — const FHeaderData HeaderData(ElementToDraw->Points[0]);
336       Объявляет — TArray<FVector> AreaMeshPoints = ElementToDraw->Points;
337       Вызывает AreaMeshPoints.RemoveAt(0, EAllowShrinking::No)
338       Вызывает AreaMeshPoints.Add(ElementToDraw->Points[1])
339       Объявляет — TNavStatArray<FVector> Faces;
340       Объявляет — int32 CurrentIndex = 0;
341       Объявляет — TArray<FVector> Vertices;
342       Объявляет — TArray<int> Indices;
343       Вызывает Vertices.Reserve((AreaMeshPoints.Num() - 1) * 6)
344       Вызывает Indices.Reserve((AreaMeshPoints.Num() - 1) * 6)
346       Цикл — for (int32 PointIndex = 0; PointIndex < AreaMeshPoints.Num() - 1; PointIndex++)
348         Объявляет — FVector Point = AreaMeshPoints[PointIndex];
349         Объявляет — FVector NextPoint = AreaMeshPoints[PointIndex + 1];
353         Объявляет — FVector P1(Point.X, Point.Y, HeaderData.MinZ);
354         Объявляет — FVector P2(Point.X, Point.Y, HeaderData.MaxZ);
355         Объявляет — FVector P3(NextPoint.X, NextPoint.Y, HeaderData.MinZ);
356         Объявляет — FVector P4(NextPoint.X, NextPoint.Y, HeaderData.MaxZ);
358         Вызывает Vertices.Add(P1)
359         Вызывает Vertices.Add(P2)
360         Вызывает Vertices.Add(P3)
362         Вызывает Indices.Add(CurrentIndex++)
363         Вызывает Indices.Add(CurrentIndex++)
364         Вызывает Indices.Add(CurrentIndex++)
366         Вызывает Vertices.Add(P3)
367         Вызывает Vertices.Add(P2)
368         Вызывает Vertices.Add(P4)
370         Вызывает Indices.Add(CurrentIndex++)
371         Вызывает Indices.Add(CurrentIndex++)
372         Вызывает Indices.Add(CurrentIndex++)
375       Вызывает DrawDebugMesh(World, Vertices, Indices, Color, false, -1, DepthPriority)
377       Цикл — for (int32 VIdx = 0; VIdx < AreaMeshPoints.Num(); VIdx++)
379         Вызывает DrawDebugLine(World, AreaMeshPoints[VIdx] + FVector(0., 0., HeaderData.MaxZ), AreaMeshPoints[(VIdx + 1) % AreaMeshPoints.Num()] + FVector(0., 0., HeaderData.MaxZ), Color, false, -1, DepthPriority, 1.5)
386       Выходит из ближайшего цикла или switch — break;
387     Ветка EVisualLoggerShapeElement::Arrow
389       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
390       Объявляет — const FVector* Location = ElementToDraw->Points.GetData();
391       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
393       Цикл — for (int32 Index = 0; Index + 1 < NumPoints; Index += 2, Location += 2)
395         Вызывает DrawDebugDirectionalArrow(World, Location[0], Location[1], 40, Color, false, -1, DepthPriority, 1.5)
396         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, (Location[0] + Location[1]) / 2, Color, Index/2, ElementToDraw->Points.Num()/2)
399       Выходит из ближайшего цикла или switch — break;
401     Ветка EVisualLoggerShapeElement::Circle
402     Ветка EVisualLoggerShapeElement::WireCircle
404       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
406       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
408       Цикл — for (int32 Index = 0; Index + 2 < NumPoints; Index += 3)
410         Объявляет — const FVector Center = ElementToDraw->Points[Index + 0];
411         Объявляет — const FVector UpAxis = ElementToDraw->Points[Index + 1];
412         Объявляет — const double Radius = ElementToDraw->Points[Index + 2].X;
413         Объявляет — const float Thickness = float(ElementToDraw->Thickness);
415         Вызывает RenderCircle(World, Center, UpAxis, Radius, Thickness, Color, DepthPriority)
416         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, Center, Color, Index/3, ElementToDraw->Points.Num()/3)
419       Выходит из ближайшего цикла или switch — break;
420     Ветка EVisualLoggerShapeElement::CoordinateSystem
422       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
423       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
424       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
426       Цикл — for (int32 Index = 0; Index + 2 < NumPoints; Index += 3)
428         Объявляет — const FVector AxisLoc = ElementToDraw->Points[Index];
429         Объявляет — const FRotator AxisRot = ElementToDraw->Points[Index + 1].ToOrientationRotator();
430         Объявляет — const float Scale = ElementToDraw->Points[Index + 2].X;
432         Вызывает DrawDebugCoordinateSystem(World, AxisLoc, AxisRot, Scale, /*bPersistentLines*/false, /*LifeTime*/-1, DepthPriority, Thickness)
433         Вызывает RenderDescription(World, Canvas, Font, ElementToDraw, AxisLoc, Color, Index/3, ElementToDraw->Points.Num()/3)
437       Выходит из ближайшего цикла или switch — break;
438     Ветка EVisualLoggerShapeElement::Invalid
439       Вызывает UE_LOGF(LogVisual, Warning, "Invalid element type")
440       Выходит из ближайшего цикла или switch — break;
442     Ветка default
443       Вызывает UE_LOGF(LogVisual, Warning, "Unhandled element type: %d", int(ElementToDraw->GetType()))
```

<a id="sym-64606"></a>

## FVisualLogEntryRenderer::RenderLogEntry::FHeaderData::FHeaderData

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.cpp, строка 196 · function

```
FVisualLogEntryRenderer::RenderLogEntry::FHeaderData::FHeaderData(const FVector & InVector)
```

AST · строки 196–196

```
196 Инициализирует — : VerticesNum(static_cast<int32>(InVector.X)), FacesNum(static_cast<int32>(InVector.Y))
196 Пустое тело функции.
```

<a id="sym-64607"></a>

## FVisualLogEntryRenderer::RenderLogEntry::FHeaderData::FHeaderData

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.cpp, строка 332 · function

```
FVisualLogEntryRenderer::RenderLogEntry::FHeaderData::FHeaderData(const FVector & InVector)
```

AST · строки 332–332

```
332 Инициализирует — : MinZ(FloatCastChecked<float>(InVector.X, UE::LWC::DefaultFloatPrecision)), MaxZ(FloatCastChecked<float>(InVector.Y, UE::LWC::DefaultFloatPrecision))
332 Пустое тело функции.
```

<a id="sym-64608"></a>

## FVisualLogEntryRenderer::RenderLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogEntryRenderer.h, строка 9 · prototype

```
void FVisualLogEntryRenderer::RenderLogEntry(class UWorld * World,const struct FVisualLogEntry & Entry,TFunctionRef<bool (const FName &,ELogVerbosity::Type)> MatchCategoryFilters,class UCanvas * Canvas,class UFont * Font,class UFont * MonospaceFont,int32 & ScreenTextY)
```

[Разбор связанной реализации](symbols-0065.md#sym-64605)

<a id="sym-64609"></a>

## RewindDebugger::GetCategoryNameAsText

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 22 · function

```
FText & RewindDebugger::GetCategoryNameAsText(FName InCategory)
```

Границы Ctags · строки 22–35

```
24 Объявляет — TPair<FName, FText>* CachedEntry = CategoryNameAsTextMappings.FindByPredicate([InCategory](const TPair<FName, FText>& Pair) { return Pair.Key == InCategory; });
29 Если (CachedEntry == nullptr)
31   Записывает в CachedEntry значение &CategoryNameAsTextMappings.Add_GetRef({ InCategory, FText::FromName(InCategory) })
34 Возвращает CachedEntry->Value
```

<a id="sym-64610"></a>

## RewindDebugger::GetCategoryNameAsText::__anonabc519e80102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 25 · function

```
RewindDebugger::GetCategoryNameAsText::__anonabc519e80102(const TPair<FName, FText>& Pair)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [InCategory]
26 Возвращает Pair.Key == InCategory
```

<a id="sym-64611"></a>

## RewindDebugger::FVisualLogCategoryTrack::FVisualLogCategoryTrack

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 42 · function

```
RewindDebugger::FVisualLogCategoryTrack::FVisualLogCategoryTrack(uint64 InObjectId,const FName & InCategory)
```

AST · строки 42–67

```
42 Инициализирует — : ObjectId(InObjectId), Category(InCategory)
46 Записывает в TrackName значение GetCategoryNameAsText(Category)
47 Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
48 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
50 Вызывает SAssignNew(ListView, SListView<TSharedPtr<FLogEntryItem>>) .ListItemsSource(&LogEntries) .SelectionMode(ESelectionMode::None) .OnGenerateRow_Lambda([](TSharedPtr<FLogEntryItem> Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SVisualLoggerTableRow, OwnerTable, Item); }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SVisualLoggerTableRow::ColumnId_VerbosityLabel) .FillWidth(0.1f) .DefaultLabel(LOCTEXT("VLoggerVerbosityLabel", "Verbosity")) + SHeaderRow::Column(SVisualLoggerTableRow::ColumnId_LogLabel) .FillWidth(0.8f) .DefaultLabel(LOCTEXT("VLoggerLogLabel", "Log")) )
```

<a id="sym-64612"></a>

## RewindDebugger::FVisualLogCategoryTrack::FVisualLogCategoryTrack::__anonabc519e80202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 54 · function

```
RewindDebugger::FVisualLogCategoryTrack::FVisualLogCategoryTrack::__anonabc519e80202(TSharedPtr<FLogEntryItem> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Возвращает SNew(SVisualLoggerTableRow, OwnerTable, Item)
```

<a id="sym-64613"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetEventData

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 69 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> RewindDebugger::FVisualLogCategoryTrack::GetEventData() const
```

AST · строки 69–79

```
71 Если (!EventData.IsValid())
73   Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
76 Операция — EventUpdateRequested++
78 Возвращает EventData
```

<a id="sym-64614"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 81 · function

```
TSharedPtr<SWidget> RewindDebugger::FVisualLogCategoryTrack::GetDetailsViewInternal()
```

AST · строки 81–84

```
83 Возвращает ListView
```

<a id="sym-64615"></a>

## RewindDebugger::FVisualLogCategoryTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 86 · function

```
bool RewindDebugger::FVisualLogCategoryTrack::UpdateInternal()
```

AST · строки 86–197

```
88 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
90 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
91 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
92 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
94 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
96 Если (const FVisualLoggerProvider* VisLogProvider = AnalysisSession->ReadProvider<FVisualLoggerProvider>(FVisualLoggerProvider::ProviderName))
98   Если (EventUpdateRequested > 10)
100     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVisualLogTrack::UpdateEventPointsInternal)
101     Записывает в EventUpdateRequested значение 0
103     Вызывает EventData->EventPoints.SetNum(0, EAllowShrinking::No)
104     Вызывает EventData->EventWindows.SetNum(0)
106     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*VisLogProvider);
108     Вызывает VisLogProvider->ReadVisualLogEntryTimeline(ObjectId, [this, StartTime, EndTime, VisLogProvider, AnalysisSession](const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, VisLogProvider, AnalysisSession](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { if (Element.Category == Category) { EventData->EventPoints.Add({ InMessage.TimeStamp,GetCategoryNameAsText(Element.Category), FText::FromString(Element.Description),Element.GetFColor() }); } } for (const FVisualLogLine& Line : InMessage.LogLines) { if (Line.Category == Category) { // No Description from log lines. EventData->EventPoints.Add({ InMessage.TimeStamp, GetCategoryNameAsText(Line.Category), FText::GetEmpty(), Line.Color }); } } return TraceServices::EEventEnumerate::Continue; }); })
133   Объявляет — double CurrentScrubTime = IRewindDebugger::Instance()->CurrentTraceTime();
134   Если (PreviousScrubTime != CurrentScrubTime)
136     Записывает в PreviousScrubTime значение CurrentScrubTime
137     Вызывает LogEntries.Reset()
139     Объявляет — bool bFrameFound;
140     Объявляет — TraceServices::FFrame MarkerFrame;
142     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
143     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
144     Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentScrubTime, MarkerFrame)
147     Если (bFrameFound)
149       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*VisLogProvider);
150       Вызывает VisLogProvider->ReadVisualLogEntryTimeline(ObjectId, [this, &Entries = LogEntries, &MarkerFrame, EndTime, VisLogProvider, AnalysisSession](const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline) { InTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [this, &Entries, VisLogProvider, AnalysisSession](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { if (Element.Category == Category && !Element.Description.IsEmpty()) { Entries.Add(MakeShared<FLogEntryItem>( FLogEntryItem { .Category = Element.Category.ToString(), .CategoryColor = Element.GetFColor(), .Verbosity = Element.Verbosity, .Line = Element.Description })); } } for (const FVisualLogLine& Line : InMessage.LogLines) { if (Line.Category == Category) { Entries.Add(MakeShared<FLogEntryItem>( FLogEntryItem { .Category = Line.Category.ToString(), .CategoryColor = Line.Color, .Verbosity = Line.Verbosity, .Line = Line.Line, .UserData = Line.UserData, .TagName = Line.TagName })); } } return TraceServices::EEventEnumerate::Continue; }); })
191     Вызывает ListView->RebuildList()
195 Объявляет — constexpr bool bChanged = false;
196 Возвращает bChanged
```

<a id="sym-64616"></a>

## RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 109 · function

```
RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80302(const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline)
```

Лямбда AST · строки 109–129

```
108 Захват лямбды — [this, StartTime, EndTime, VisLogProvider, AnalysisSession]
110 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, VisLogProvider, AnalysisSession](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { if (Element.Category == Category) { EventData->EventPoints.Add({ InMessage.TimeStamp,GetCategoryNameAsText(Element.Category), FText::FromString(Element.Description),Element.GetFColor() }); } } for (const FVisualLogLine& Line : InMessage.LogLines) { if (Line.Category == Category) { // No Description from log lines. EventData->EventPoints.Add({ InMessage.TimeStamp, GetCategoryNameAsText(Line.Category), FText::GetEmpty(), Line.Color }); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64617"></a>

## RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80302::__anonabc519e80402

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 111 · function

```
RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80302::__anonabc519e80402(double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage)
```

Лямбда AST · строки 111–128

```
110 Захват лямбды — [this, StartTime, EndTime, VisLogProvider, AnalysisSession]
112 Перебор — for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw)
114   Если (Element.Category == Category)
116     Вызывает EventData->EventPoints.Add({ InMessage.TimeStamp,GetCategoryNameAsText(Element.Category), FText::FromString(Element.Description),Element.GetFColor() })
119 Перебор — for (const FVisualLogLine& Line : InMessage.LogLines)
121   Если (Line.Category == Category)
124     Вызывает EventData->EventPoints.Add({ InMessage.TimeStamp, GetCategoryNameAsText(Line.Category), FText::GetEmpty(), Line.Color })
127 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64618"></a>

## RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80502

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 152 · function

```
RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80502(const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline)
```

Лямбда AST · строки 152–189

```
151 Захват лямбды — [this, &Entries = LogEntries, &MarkerFrame, EndTime, VisLogProvider, AnalysisSession]
153 Вызывает InTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [this, &Entries, VisLogProvider, AnalysisSession](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { if (Element.Category == Category && !Element.Description.IsEmpty()) { Entries.Add(MakeShared<FLogEntryItem>( FLogEntryItem { .Category = Element.Category.ToString(), .CategoryColor = Element.GetFColor(), .Verbosity = Element.Verbosity, .Line = Element.Description })); } } for (const FVisualLogLine& Line : InMessage.LogLines) { if (Line.Category == Category) { Entries.Add(MakeShared<FLogEntryItem>( FLogEntryItem { .Category = Line.Category.ToString(), .CategoryColor = Line.Color, .Verbosity = Line.Verbosity, .Line = Line.Line, .UserData = Line.UserData, .TagName = Line.TagName })); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64619"></a>

## RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80502::__anonabc519e80602

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 155 · function

```
RewindDebugger::FVisualLogCategoryTrack::UpdateInternal::__anonabc519e80502::__anonabc519e80602(double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage)
```

Лямбда AST · строки 155–188

```
154 Захват лямбды — [this, &Entries, VisLogProvider, AnalysisSession]
156 Перебор — for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw)
158   Если (Element.Category == Category && !Element.Description.IsEmpty())
161     Вызывает Entries.Add(MakeShared<FLogEntryItem>( FLogEntryItem { .Category = Element.Category.ToString(), .CategoryColor = Element.GetFColor(), .Verbosity = Element.Verbosity, .Line = Element.Description }))
171 Перебор — for (const FVisualLogLine& Line : InMessage.LogLines)
173   Если (Line.Category == Category)
175     Вызывает Entries.Add(MakeShared<FLogEntryItem>( FLogEntryItem { .Category = Line.Category.ToString(), .CategoryColor = Line.Color, .Verbosity = Line.Verbosity, .Line = Line.Line, .UserData = Line.UserData, .TagName = Line.TagName }))
187 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64620"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 199 · function

```
TSharedPtr<SWidget> RewindDebugger::FVisualLogCategoryTrack::GetTimelineViewInternal()
```

AST · строки 199–204

```
201 Возвращает SNew(SEventTimelineView) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .EventData_Raw(this, &FVisualLogCategoryTrack::GetEventData)
```

<a id="sym-64621"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetTimelineViewInternal::__anonabc519e80702

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 202 · function

```
RewindDebugger::FVisualLogCategoryTrack::GetTimelineViewInternal::__anonabc519e80702()
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-64622"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetStepCommandTooltipInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 206 · function

```
FText RewindDebugger::FVisualLogCategoryTrack::GetStepCommandTooltipInternal(const RewindDebugger::EStepMode StepMode) const
```

AST · строки 206–217

```
208 Выбор ветви — switch (StepMode)
210   Ветка RewindDebugger::EStepMode::Forward
211     Возвращает LOCTEXT("StepForwardTooltip", "Step to next event in Logging track")
212   Ветка RewindDebugger::EStepMode::Backward
213     Возвращает LOCTEXT("StepBackwardTooltip", "Step to previous event in Logging track")
216 Возвращает {}
```

<a id="sym-64623"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 219 · function

```
TOptional<double> RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal(const EStepMode StepMode,const FScrubTimeInformation & CurrentScrubTime) const
```

AST · строки 219–326

```
221 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
222 Если (RewindDebugger == nullptr)
224   Возвращает {}
227 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
228 Если (AnalysisSession == nullptr)
230   Возвращает {}
233 Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
234 Если (GameplayProvider == nullptr)
236   Возвращает {}
239 Объявляет — const FVisualLoggerProvider* VisLogProvider = AnalysisSession->ReadProvider<FVisualLoggerProvider>(FVisualLoggerProvider::ProviderName);
240 Если (VisLogProvider == nullptr)
242   Возвращает {}
245 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
246 Объявляет — TraceServices::FProviderReadScopeLock GameProviderReadScope(*GameplayProvider);
249 Объявляет — constexpr int32 RecordingIndex = 0;
250 Объявляет — const IGameplayProvider::RecordingInfoTimeline* Recording = GameplayProvider->GetRecordingInfo(RecordingIndex);
251 Если (Recording == nullptr)
253   Возвращает {}
256 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
257 Объявляет — TraceServices::FFrame Frame;
258 Если (FramesProvider.GetFrameFromTime(TraceFrameType_Game, CurrentScrubTime.ProfileTime, Frame))
260   Объявляет — TraceServices::FProviderReadScopeLock VisLogProviderReadScope(*VisLogProvider);
262   Объявляет — bool bEventFound = false;
265   Объявляет — const int32 FrameInc = (StepMode == EStepMode::Backward) ? -1 : 1;
269   Объявляет — uint64 CandidateFrameIndex = Frame.Index + FrameInc;
271   Цикл с условием — while (const TraceServices::FFrame* CandidateFrame = FramesProvider.GetFrame(TraceFrameType_Game, CandidateFrameIndex))
274     Вызывает VisLogProvider->ReadVisualLogEntryTimeline(ObjectId, [&CandidateFrame, &bEventFound, Category = Category](const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline) { InTimeline.EnumerateEvents(CandidateFrame->StartTime, CandidateFrame->EndTime, [&bEventFound, Category](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { if (Element.Category == Category) { bEventFound = true; break; } } for (const FVisualLogLine& Line : InMessage.LogLines) { if (Line.Category == Category) { bEventFound = true; } } return bEventFound ? TraceServices::EEventEnumerate::Stop : TraceServices::EEventEnumerate::Continue; }); })
300     Если (bEventFound)
302       Объявляет — const FRecordingInfoMessage* MatchingRecordingInfo = nullptr;
303       Вызывает Recording->EnumerateEvents(CandidateFrame->StartTime, CandidateFrame->EndTime, [&MatchingRecordingInfo](double InStartTime, double InEndTime, uint32 InDepth, const FRecordingInfoMessage& InMessage) { MatchingRecordingInfo = &InMessage; return TraceServices::EEventEnumerate::Stop; })
310       Если (!ensureMsgf(MatchingRecordingInfo, TEXT("We expect to always have recording info for any frame with events")))
313         Возвращает {}
316       Возвращает MatchingRecordingInfo->ElapsedTime
320     Обновляет CandidateFrameIndex операцией += с FrameInc
325 Возвращает CurrentScrubTime.ElapsedTime
```

<a id="sym-64624"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal::__anonabc519e80802

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 276 · function

```
RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal::__anonabc519e80802(const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline)
```

Лямбда AST · строки 276–297

```
275 Захват лямбды — [&CandidateFrame, &bEventFound, Category = Category]
277 Вызывает InTimeline.EnumerateEvents(CandidateFrame->StartTime, CandidateFrame->EndTime, [&bEventFound, Category](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { if (Element.Category == Category) { bEventFound = true; break; } } for (const FVisualLogLine& Line : InMessage.LogLines) { if (Line.Category == Category) { bEventFound = true; } } return bEventFound ? TraceServices::EEventEnumerate::Stop : TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64625"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal::__anonabc519e80802::__anonabc519e80902

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 279 · function

```
RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal::__anonabc519e80802::__anonabc519e80902(double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage)
```

Лямбда AST · строки 279–296

```
278 Захват лямбды — [&bEventFound, Category]
280 Перебор — for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw)
282   Если (Element.Category == Category)
284     Записывает в bEventFound значение true
285     Выходит из ближайшего цикла или switch — break;
288 Перебор — for (const FVisualLogLine& Line : InMessage.LogLines)
290   Если (Line.Category == Category)
292     Записывает в bEventFound значение true
295 Возвращает bEventFound ? TraceServices::EEventEnumerate::Stop : TraceServices::EEventEnumerate::Continue
```

<a id="sym-64626"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal::__anonabc519e80a02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 305 · function

```
RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal::__anonabc519e80a02(double InStartTime, double InEndTime, uint32 InDepth, const FRecordingInfoMessage& InMessage)
```

Лямбда AST · строки 305–308

```
304 Захват лямбды — [&MatchingRecordingInfo]
306 Записывает в MatchingRecordingInfo значение &InMessage
307 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-64627"></a>

## RewindDebugger::FVisualLogTrack::FVisualLogTrack

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 332 · function

```
RewindDebugger::FVisualLogTrack::FVisualLogTrack(const uint64 InObjectId)
```

AST · строки 332–336

```
332 Инициализирует — : ObjectId(InObjectId)
335 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
```

<a id="sym-64628"></a>

## RewindDebugger::FVisualLogTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 338 · function

```
bool RewindDebugger::FVisualLogTrack::UpdateInternal()
```

AST · строки 338–405

```
340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVisualLogTrack::UpdateInternal)
341 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
343 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
344 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
345 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
347 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
348 Объявляет — const FVisualLoggerProvider* VisLogProvider = AnalysisSession->ReadProvider<FVisualLoggerProvider>(FVisualLoggerProvider::ProviderName);
350 Объявляет — bool bChanged = false;
352 Если (VisLogProvider)
354   Объявляет — TArray<FName> UniqueTrackIds;
357   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*VisLogProvider);
359   Вызывает VisLogProvider->ReadVisualLogEntryTimeline(ObjectId, [this, StartTime, EndTime, VisLogProvider, AnalysisSession, &UniqueTrackIds](const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, VisLogProvider, AnalysisSession, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { if (InMessage.LogLines.Num() > 0) { for (const FVisualLogLine& Line : InMessage.LogLines) { UniqueTrackIds.AddUnique(Line.Category); } } for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { UniqueTrackIds.AddUnique(Element.Category); } return TraceServices::EEventEnumerate::Continue; }); })
379   Вызывает UniqueTrackIds.StableSort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
380   Объявляет — const int32 TrackCount = UniqueTrackIds.Num();
382   Если (Children.Num() != TrackCount)
384     Вызывает UE_LOGF(LogRewindDebugger, Verbose, "List changed because track count (%d) != current number of children (%d)", TrackCount, Children.Num())
385     Записывает в bChanged значение true
388   Вызывает Children.SetNum(UniqueTrackIds.Num())
389   Цикл — for (int i = 0; i < TrackCount; i++)
391     Если (!Children[i].IsValid() || Children[i].Get()->GetName() != UniqueTrackIds[i])
393       Записывает в Children[i] значение MakeShared<FVisualLogCategoryTrack>(ObjectId, UniqueTrackIds[i])
394       Записывает в bChanged значение true
397     Если (Children[i]->Update())
399       Записывает в bChanged значение true
404 Возвращает bChanged
```

<a id="sym-64629"></a>

## RewindDebugger::FVisualLogTrack::UpdateInternal::__anonabc519e80b02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 360 · function

```
RewindDebugger::FVisualLogTrack::UpdateInternal::__anonabc519e80b02(const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline)
```

Лямбда AST · строки 360–376

```
359 Захват лямбды — [this, StartTime, EndTime, VisLogProvider, AnalysisSession, &UniqueTrackIds]
361 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, VisLogProvider, AnalysisSession, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage) { if (InMessage.LogLines.Num() > 0) { for (const FVisualLogLine& Line : InMessage.LogLines) { UniqueTrackIds.AddUnique(Line.Category); } } for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw) { UniqueTrackIds.AddUnique(Element.Category); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-64630"></a>

## RewindDebugger::FVisualLogTrack::UpdateInternal::__anonabc519e80b02::__anonabc519e80c02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 362 · function

```
RewindDebugger::FVisualLogTrack::UpdateInternal::__anonabc519e80b02::__anonabc519e80c02(double InStartTime, double InEndTime, uint32 InDepth, const FVisualLogEntry& InMessage)
```

Лямбда AST · строки 362–375

```
361 Захват лямбды — [this, StartTime, EndTime, VisLogProvider, AnalysisSession, &UniqueTrackIds]
363 Если (InMessage.LogLines.Num() > 0)
365   Перебор — for (const FVisualLogLine& Line : InMessage.LogLines)
367     Вызывает UniqueTrackIds.AddUnique(Line.Category)
370 Перебор — for (const FVisualLogShapeElement& Element : InMessage.ElementsToDraw)
372   Вызывает UniqueTrackIds.AddUnique(Element.Category)
374 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-64631"></a>

## RewindDebugger::FVisualLogTrack::UpdateInternal::__anonabc519e80d02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 379 · function

```
RewindDebugger::FVisualLogTrack::UpdateInternal::__anonabc519e80d02(const FName& A, const FName& B)
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — []
379 Возвращает A.ToString() < B.ToString()
```

<a id="sym-64632"></a>

## RewindDebugger::FVisualLogTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 407 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FVisualLogTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 407–410

```
409 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-64633"></a>

## RewindDebugger::FVisualLogTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 412 · function

```
TSharedPtr<SWidget> RewindDebugger::FVisualLogTrack::GetDetailsViewInternal()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 412–415

```
414 Возвращает nullptr
```

<a id="sym-64634"></a>

## RewindDebugger::FVisualLogTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 420 · function

```
FName RewindDebugger::FVisualLogTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 420–423

```
422 Возвращает UObject::StaticClass()->GetFName()
```

<a id="sym-64635"></a>

## RewindDebugger::FVisualLogTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 425 · function

```
FName RewindDebugger::FVisualLogTrackCreator::GetNameInternal() const
```

AST · строки 425–428

```
427 Возвращает VisualLogName
```

<a id="sym-64636"></a>

## RewindDebugger::FVisualLogTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 430 · function

```
void RewindDebugger::FVisualLogTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 430–433

```
432 Вызывает Types.Add({VisualLogName, LOCTEXT("Visual Logging", "Visual Logging")})
```

<a id="sym-64637"></a>

## RewindDebugger::FVisualLogTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 435 · function

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FVisualLogTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 435–438

```
437 Возвращает MakeShared<FVisualLogTrack>(InObjectId.GetMainId())
```

<a id="sym-64638"></a>

## RewindDebugger::FVisualLogTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 440 · function

```
bool RewindDebugger::FVisualLogTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 440–455

```
442 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVisualLogTrack::HasDebugInfoInternal)
443 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
445 Объявляет — bool bHasData = false;
446 Если (const FVisualLoggerProvider* VLogProvider = AnalysisSession->ReadProvider<FVisualLoggerProvider>(FVisualLoggerProvider::ProviderName))
448   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*VLogProvider);
449   Вызывает VLogProvider->ReadVisualLogEntryTimeline(InObjectId.GetMainId(), [&bHasData](const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline) { bHasData = true; })
454 Возвращает bHasData
```

<a id="sym-64639"></a>

## RewindDebugger::FVisualLogTrackCreator::HasDebugInfoInternal::__anonabc519e80e02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.cpp, строка 450 · function

```
RewindDebugger::FVisualLogTrackCreator::HasDebugInfoInternal::__anonabc519e80e02(const FVisualLoggerProvider::VisualLogEntryTimeline& InTimeline)
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [&bHasData]
451 Записывает в bHasData значение true
```

<a id="sym-64640"></a>

## RewindDebugger::FVisualLogCategoryTrack::FVisualLogCategoryTrack

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 21 · prototype

```
RewindDebugger::FVisualLogCategoryTrack::FVisualLogCategoryTrack(uint64 InObjectId,const FName & Category)
```

[Разбор связанной реализации](symbols-0065.md#sym-64611)

<a id="sym-64641"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetCategory

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 22 · function

```
FName RewindDebugger::FVisualLogCategoryTrack::GetCategory() const
```

AST · строки 22–25

```
24 Возвращает Category
```

<a id="sym-64642"></a>

## RewindDebugger::FVisualLogCategoryTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 28 · prototype

```
bool RewindDebugger::FVisualLogCategoryTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64615)

<a id="sym-64643"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 29 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FVisualLogCategoryTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64614)

<a id="sym-64644"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 30 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FVisualLogCategoryTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64620)

<a id="sym-64645"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetStepCommandTooltipInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 31 · prototype

```
FText RewindDebugger::FVisualLogCategoryTrack::GetStepCommandTooltipInternal(EStepMode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-64646"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 32 · prototype

```
TOptional<double> RewindDebugger::FVisualLogCategoryTrack::GetStepFrameTimeInternal(EStepMode,const FScrubTimeInformation &) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64623)

<a id="sym-64647"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 34 · function

```
FSlateIcon RewindDebugger::FVisualLogCategoryTrack::GetIconInternal()
```

AST · строки 34–37

```
36 Возвращает Icon
```

<a id="sym-64648"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 39 · function

```
FText RewindDebugger::FVisualLogCategoryTrack::GetDisplayNameInternal() const
```

AST · строки 39–42

```
41 Возвращает TrackName
```

<a id="sym-64649"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 44 · function

```
uint64 RewindDebugger::FVisualLogCategoryTrack::GetObjectIdInternal() const
```

AST · строки 44–47

```
46 Возвращает ObjectId
```

<a id="sym-64650"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 49 · function

```
FName RewindDebugger::FVisualLogCategoryTrack::GetNameInternal() const
```

AST · строки 49–52

```
51 Возвращает Category
```

<a id="sym-64651"></a>

## RewindDebugger::FVisualLogCategoryTrack::GetEventData

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 54 · prototype

```
TSharedPtr<SEventTimelineView::FTimelineEventData> RewindDebugger::FVisualLogCategoryTrack::GetEventData() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64613)

<a id="sym-64652"></a>

## RewindDebugger::FVisualLogTrack::FVisualLogTrack

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 82 · prototype

```
RewindDebugger::FVisualLogTrack::FVisualLogTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0065.md#sym-64627)

<a id="sym-64653"></a>

## RewindDebugger::FVisualLogTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 85 · prototype

```
bool RewindDebugger::FVisualLogTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64628)

<a id="sym-64654"></a>

## RewindDebugger::FVisualLogTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 86 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FVisualLogTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0065.md#sym-64633)

<a id="sym-64655"></a>

## RewindDebugger::FVisualLogTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 88 · function

```
FSlateIcon RewindDebugger::FVisualLogTrack::GetIconInternal()
```

AST · строки 88–88

```
88 Возвращает Icon
```

<a id="sym-64656"></a>

## RewindDebugger::FVisualLogTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 89 · function

```
FName RewindDebugger::FVisualLogTrack::GetNameInternal() const
```

AST · строки 89–89

```
89 Возвращает "Visual Logging"
```

<a id="sym-64657"></a>

## RewindDebugger::FVisualLogTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 90 · function

```
FText RewindDebugger::FVisualLogTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "VisualLoggerTrackName", "Visual Logging". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает NSLOCTEXT("RewindDebugger", "VisualLoggerTrackName", "Visual Logging")
```

<a id="sym-64658"></a>

## RewindDebugger::FVisualLogTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 91 · function

```
uint64 RewindDebugger::FVisualLogTrack::GetObjectIdInternal() const
```

AST · строки 91–91

```
91 Возвращает ObjectId
```

<a id="sym-64659"></a>

## RewindDebugger::FVisualLogTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 92 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FVisualLogTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64632)

<a id="sym-64660"></a>

## RewindDebugger::FVisualLogTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 106 · prototype

```
FName RewindDebugger::FVisualLogTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64634)

<a id="sym-64661"></a>

## RewindDebugger::FVisualLogTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 107 · prototype

```
FName RewindDebugger::FVisualLogTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64635)

<a id="sym-64662"></a>

## RewindDebugger::FVisualLogTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 108 · prototype

```
void RewindDebugger::FVisualLogTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64636)

<a id="sym-64663"></a>

## RewindDebugger::FVisualLogTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 109 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FVisualLogTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64637)

<a id="sym-64664"></a>

## RewindDebugger::FVisualLogTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLogTrack.h, строка 110 · prototype

```
bool RewindDebugger::FVisualLogTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64638)

<a id="sym-64665"></a>

## FVisualLoggerAnalyzer::FVisualLoggerAnalyzer

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerAnalyzer.cpp, строка 10 · function

```
FVisualLoggerAnalyzer::FVisualLoggerAnalyzer(TraceServices::IAnalysisSession & InSession,FVisualLoggerProvider & InProvider)
```

AST · строки 10–14

```
11 Инициализирует — : Session(InSession) , Provider(InProvider)
13 Пустое тело функции.
```

<a id="sym-64666"></a>

## FVisualLoggerAnalyzer::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerAnalyzer.cpp, строка 16 · function

```
void FVisualLoggerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST с фрагментами · строки 16–26

```
18 Объявляет — auto& Builder = Context.InterfaceBuilder;
20 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Builder.RouteEvent(RouteId_VisualLogEntry, "VisualLogger", "VisualLogEntry");
22 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Builder.RouteEvent(RouteId_VisualLogEntryHeader, "VisualLogger", "VisualLogEntryHeader");
25 Вызывает Builder.RouteEvent(RouteId_VisualLogEntryChunk, "VisualLogger", "VisualLogEntryChunk")
```

<a id="sym-64667"></a>

## FVisualLoggerAnalyzer::OnEvent

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerAnalyzer.cpp, строка 28 · function

```
bool FVisualLoggerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST с фрагментами · строки 28–82

```
30 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FVisualLoggerAnalyzer"))
32 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(Provider);
34 Объявляет — const auto& EventData = Context.EventData;
35 Выбор ветви — switch (RouteId)
37   Ветка RouteId_VisualLogEntryHeader
39     Объявляет — FVLogEntry& LogEntry = Provider.AddLogEntry();
40     Записывает в LogEntry.EntryID значение EventData.GetValue<uint32>("ID")
41     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
42     Записывает в LogEntry.RecordingTime значение Context.EventTime.AsSeconds(Cycle)
43     Записывает в LogEntry.RecordingWorldTime значение EventData.GetValue<double>("RecordingTime")
44     Записывает в LogEntry.OwnerID значение EventData.GetValue<uint64>("OwnerID")
45     Записывает в LogEntry.ChunkNum значение EventData.GetValue<uint16>("TotalChunkNum")
46     Записывает в LogEntry.Size значение EventData.GetValue<uint32>("Size")
47     Вызывает LogEntry.Data.Reserve(LogEntry.Size)
49     Выходит из ближайшего цикла или switch — break;
52   Ветка RouteId_VisualLogEntryChunk
54     Объявляет — const uint32 ID = EventData.GetValue<uint32>("ID");
55     Объявляет — const uint16 ChunkNum = EventData.GetValue<uint16>("ChunkNum");
56     Объявляет — const uint16 Size = EventData.GetValue<uint16>("Size");
57     Объявляет — TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data");
59     Вызывает Provider.AddLogEntryChunk(ID, ChunkNum, Size, Data)
61     Выходит из ближайшего цикла или switch — break;
64     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case RouteId_VisualLogEntry: { uint64 OwnerId = EventData.GetValue<uint64>("OwnerId");
68     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
69     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
70     Объявляет — TArrayView<const uint8> SerializedData = EventData.GetArrayView<uint8>("LogEntry");
71     Объявляет — FMemoryReaderView Archive(SerializedData);
72     Объявляет — FVisualLogEntry Entry;
73     Операция — Archive << Entry
74     Записывает в Entry.TimeStamp значение RecordingTime
75     Вызывает Provider.AppendVisualLogEntry(OwnerId, Context.EventTime.AsSeconds(Cycle), Entry)
76     Выходит из ближайшего цикла или switch — break;
78 Фрагмент с неоднозначным синтаксисом — PRAGMA_ENABLE_DEPRECATION_WARNINGS }
81 Возвращает true
```

<a id="sym-64668"></a>

## FVisualLoggerAnalyzer::FVisualLoggerAnalyzer

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerAnalyzer.h, строка 13 · prototype

```
FVisualLoggerAnalyzer::FVisualLoggerAnalyzer(TraceServices::IAnalysisSession & InSession,FVisualLoggerProvider & InProvider)
```

[Разбор связанной реализации](symbols-0065.md#sym-64665)

<a id="sym-64669"></a>

## FVisualLoggerAnalyzer::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerAnalyzer.h, строка 15 · prototype

```
void FVisualLoggerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0065.md#sym-64666)

<a id="sym-64670"></a>

## FVisualLoggerAnalyzer::OnAnalysisEnd

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerAnalyzer.h, строка 16 · function

```
void FVisualLoggerAnalyzer::OnAnalysisEnd()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-64671"></a>

## FVisualLoggerAnalyzer::OnEvent

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerAnalyzer.h, строка 17 · prototype

```
bool FVisualLoggerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0065.md#sym-64667)

<a id="sym-64672"></a>

## FVisualLoggerProvider::FVisualLoggerProvider

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.cpp, строка 15 · function

```
FVisualLoggerProvider::FVisualLoggerProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–18

```
16 Инициализирует — : Session(InSession)
17 Пустое тело функции.
```

<a id="sym-64673"></a>

## FVisualLoggerProvider::ReadVisualLogEntryTimeline

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.cpp, строка 20 · function

```
bool FVisualLoggerProvider::ReadVisualLogEntryTimeline(uint64 InObjectId,TFunctionRef<void (const VisualLogEntryTimeline &)> Callback) const
```

AST · строки 20–35

```
22 Вызывает ReadAccessCheck()
24 Объявляет — const uint32* IndexPtr = ObjectIdToLogEntryTimelines.Find(InObjectId);
25 Если (IndexPtr != nullptr)
27   Если (*IndexPtr < uint32(LogEntryTimelines.Num()))
29     Вызывает Callback(*LogEntryTimelines[*IndexPtr])
30     Возвращает true
34 Возвращает false
```

<a id="sym-64674"></a>

## FVisualLoggerProvider::EnumerateCategories

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.cpp, строка 37 · function

```
void FVisualLoggerProvider::EnumerateCategories(TFunctionRef<void (const FName &)> Callback) const
```

AST · строки 37–45

```
39 Вызывает ReadAccessCheck()
41 Перебор — for(const FName& Category : Categories)
43   Вызывает Callback(Category)
```

<a id="sym-64675"></a>

## FVisualLoggerProvider::AppendVisualLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.cpp, строка 47 · function

```
void FVisualLoggerProvider::AppendVisualLogEntry(uint64 InObjectId,double InTime,const FVisualLogEntry & Entry)
```

AST · строки 47–75

```
49 Вызывает EditAccessCheck()
51 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FVisualLogEntry, FVLogTimelineSettings>> Timeline;
52 Объявляет — uint32* IndexPtr = ObjectIdToLogEntryTimelines.Find(InObjectId);
53 Если (IndexPtr != nullptr)
55   Записывает в Timeline значение LogEntryTimelines[*IndexPtr]
57 Иначе
59   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FVisualLogEntry, FVLogTimelineSettings>>(Session.GetLinearAllocator())
60   Вызывает ObjectIdToLogEntryTimelines.Add(InObjectId, LogEntryTimelines.Num())
61   Вызывает LogEntryTimelines.Add(Timeline.ToSharedRef())
64 Вызывает Timeline->AppendEvent(InTime, Entry)
66 Перебор — for (const FVisualLogLine& Line : Entry.LogLines)
68   Вызывает Categories.AddUnique(Line.Category)
71 Перебор — for (const FVisualLogShapeElement& Shape : Entry.ElementsToDraw)
73   Вызывает Categories.AddUnique(Shape.Category)
```

<a id="sym-64676"></a>

## FVisualLoggerProvider::AddLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.cpp, строка 77 · function

```
FVLogEntry & FVisualLoggerProvider::AddLogEntry()
```

Границы Ctags · строки 77–82

```
79 Вызывает EditAccessCheck()
81 Возвращает LogEntries.AddDefaulted_GetRef()
```

<a id="sym-64677"></a>

## FVisualLoggerProvider::AddLogEntryChunk

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.cpp, строка 84 · function

```
void FVisualLoggerProvider::AddLogEntryChunk(const uint32 ID,const uint32 ChunkNum,const uint16 Size,const TArrayView<const uint8> & ChunkData)
```

AST · строки 84–109

```
86 Вызывает EditAccessCheck()
88 Объявляет — const int32 Index = LogEntries.IndexOfByPredicate([ID](const FVLogEntry& Entry) { return Entry.EntryID == ID; });
89 Если (Index == INDEX_NONE)
91   Завершает вызов без значения
94 Объявляет — FVLogEntry& LogEntry = LogEntries[Index];
95 Объявляет — constexpr uint32 ChunkSize = TNumericLimits<uint16>::Max();
96 Вызывает check(LogEntry.Data.Num() == ChunkNum * ChunkSize)
98 Вызывает LogEntry.Data.Append(ChunkData.GetData(), Size)
100 Если (LogEntry.Size == LogEntry.Data.Num())
102   Объявляет — FMemoryReaderView Archive(LogEntry.Data);
103   Объявляет — FVisualLogEntry Entry;
104   Операция — Archive << Entry
105   Записывает в Entry.TimeStamp значение LogEntry.RecordingWorldTime
106   Вызывает AppendVisualLogEntry(LogEntry.OwnerID, LogEntry.RecordingTime, Entry)
107   Вызывает LogEntries.RemoveAtSwap(Index)
```

<a id="sym-64678"></a>

## FVisualLoggerProvider::AddLogEntryChunk::__anond13437dc0102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.cpp, строка 88 · function

```
FVisualLoggerProvider::AddLogEntryChunk::__anond13437dc0102(const FVLogEntry& Entry)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [ID]
88 Возвращает Entry.EntryID == ID
```

<a id="sym-64679"></a>

## FVisualLoggerProvider::FVisualLoggerProvider

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 42 · prototype

```
FVisualLoggerProvider::FVisualLoggerProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0065.md#sym-64672)

<a id="sym-64680"></a>

## FVisualLoggerProvider::BeginRead

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 45 · function

```
void FVisualLoggerProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GVisualLoggerProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Lock.BeginRead(TraceServices::GVisualLoggerProviderLockState)
```

<a id="sym-64681"></a>

## FVisualLoggerProvider::EndRead

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 49 · function

```
void FVisualLoggerProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GVisualLoggerProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Lock.EndRead(TraceServices::GVisualLoggerProviderLockState)
```

<a id="sym-64682"></a>

## FVisualLoggerProvider::ReadAccessCheck

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 53 · function

```
void FVisualLoggerProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GVisualLoggerProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Lock.ReadAccessCheck(TraceServices::GVisualLoggerProviderLockState)
```

<a id="sym-64683"></a>

## FVisualLoggerProvider::BeginEdit

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 59 · function

```
void FVisualLoggerProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GVisualLoggerProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Lock.BeginWrite(TraceServices::GVisualLoggerProviderLockState)
```

<a id="sym-64684"></a>

## FVisualLoggerProvider::EndEdit

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 63 · function

```
void FVisualLoggerProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GVisualLoggerProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Lock.EndWrite(TraceServices::GVisualLoggerProviderLockState)
```

<a id="sym-64685"></a>

## FVisualLoggerProvider::EditAccessCheck

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 67 · function

```
void FVisualLoggerProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GVisualLoggerProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Lock.WriteAccessCheck(TraceServices::GVisualLoggerProviderLockState)
```

<a id="sym-64686"></a>

## FVisualLoggerProvider::ReadVisualLogEntryTimeline

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 73 · prototype

```
bool FVisualLoggerProvider::ReadVisualLogEntryTimeline(uint64 InObjectId,TFunctionRef<void (const VisualLogEntryTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64673)

Комментарий исходника

```
~ IVisualLoggerProvider interface
```

<a id="sym-64687"></a>

## FVisualLoggerProvider::EnumerateCategories

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 74 · prototype

```
void FVisualLoggerProvider::EnumerateCategories(TFunctionRef<void (const FName &)> Callback) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64674)

<a id="sym-64688"></a>

## FVisualLoggerProvider::AppendVisualLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 77 · prototype

```
void FVisualLoggerProvider::AppendVisualLogEntry(uint64 InObjectId,double InTime,const FVisualLogEntry & Entry)
```

[Разбор связанной реализации](symbols-0065.md#sym-64675)

Комментарий исходника

```
Add an object event message
```

<a id="sym-64689"></a>

## FVisualLoggerProvider::AddLogEntry

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 79 · prototype

```
FVLogEntry & FVisualLoggerProvider::AddLogEntry()
```

[Разбор связанной реализации](symbols-0065.md#sym-64676)

<a id="sym-64690"></a>

## FVisualLoggerProvider::AddLogEntryChunk

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/VisualLoggerProvider.h, строка 80 · prototype

```
void FVisualLoggerProvider::AddLogEntryChunk(uint32 ID,uint32 ChunkNum,uint16 Size,const TArrayView<const uint8> & ChunkData)
```

[Разбор связанной реализации](symbols-0065.md#sym-64677)

<a id="sym-64691"></a>

## UE::RewindDebugger::GetVLogExtensionData

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 53 · function

```
FVLogExtensionSessionData * UE::RewindDebugger::GetVLogExtensionData()
```

AST · строки 53–77

```
55 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
56   Объявляет — using namespace UE::TraceBasedDebuggers;
57   Если (const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
59     Объявляет — const TSharedPtr<FRemoteSessionsManager> RemoteSessionsManager = FRewindDebuggerEngineEditorBridge::Get().GetSessionsManager();
60     Объявляет — const TSharedPtr<FSessionInfo> SessionInfo = RewindDebugger->GetSelectedDebugSessionInfo();
61     Если (SessionInfo && RemoteSessionsManager)
63       Объявляет — FVLogExtensionSessionData* DebuggerData = SessionInfo->GetDebuggerData<FVLogExtensionSessionData>();
66       Если (DebuggerData == nullptr)
68         Вызывает SessionInfo->SetDebuggerData(FVLogExtensionSessionData{})
69         Записывает в DebuggerData значение SessionInfo->GetDebuggerData<FVLogExtensionSessionData>()
71       Возвращает DebuggerData
76 Возвращает nullptr
```

<a id="sym-64692"></a>

## UE::RewindDebugger::GetVerbosityAsText

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 79 · function

```
FText UE::RewindDebugger::GetVerbosityAsText(const ELogVerbosity::Type InVerbosity)
```

AST · строки 79–93

```
81 Если (InVerbosity == UnknownVerbosity)
83   Возвращает LOCTEXT("UnknownVerbosity", "(unknown)")
87 Если (InVerbosity == ELogVerbosity::NoLogging)
89   Возвращает LOCTEXT("NoneVerbosity", "None")
92 Возвращает FText::FromString(ToString(InVerbosity))
```

<a id="sym-64693"></a>

## UE::RewindDebugger::GetVerbosityFont

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 95 · function

```
FSlateFontInfo UE::RewindDebugger::GetVerbosityFont(const ELogVerbosity::Type InVerbosity)
```

AST · строки 95–103

```
97 Если (InVerbosity == UnknownVerbosity)
99   Возвращает FAppStyle::GetFontStyle("NormalFontItalic")
102 Возвращает FAppStyle::GetFontStyle("BoldFont")
```

<a id="sym-64694"></a>

## UE::RewindDebugger::GetVerbosityColor

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 105 · function

```
FSlateColor UE::RewindDebugger::GetVerbosityColor(const ELogVerbosity::Type InVerbosity)
```

AST · строки 105–130

```
108 Объявляет — static FLinearColor Colors[] = { FLinearColor(0.0f, 0.0f, 0.0f, 1.0f), // NoLogging FLinearColor(1.0f, 0.0f, 0.0f, 1.0f), // Fatal FLinearColor(1.0f, 0.1f, 0.1f, 1.0f), // Error FLinearColor(0.7f, 0.5f, 0.0f, 1.0f), // Warning FLinearColor(0.0f, 0.7f, 0.0f, 1.0f), // Display FLinearColor(0.0f, 0.7f, 1.0f, 1.0f), // Log FLinearColor(0.7f, 0.7f, 0.7f, 1.0f), // Verbose FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), // VeryVerbose };
122 Объявляет — static FLinearColor UnknownVerbosityColor(0.3f, 0.3f, 0.3f, 1.0f);
123 Если (InVerbosity == UnknownVerbosity)
125   Возвращает UnknownVerbosityColor
128 Операция — static_assert(sizeof(Colors) / sizeof(FLinearColor) == static_cast<int>(ELogVerbosity::Type::NumVerbosity), "ELogVerbosity::Type has changed!?");
129 Возвращает Colors[InVerbosity & ELogVerbosity::VerbosityMask]
```

<a id="sym-64695"></a>

## UE::RewindDebugger::SLogCategoryFilter::Construct

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 132 · function

```
void UE::RewindDebugger::SLogCategoryFilter::Construct(const FArguments & InArgs)
```

AST · строки 132–149

```
135 Записывает в VerbosityOptions значение { MakeShared<ELogVerbosity::Type>(ELogVerbosity::Error), MakeShared<ELogVerbosity::Type>(ELogVerbosity::Warning), MakeShared<ELogVerbosity::Type>(ELogVerbosity::Display), MakeShared<ELogVerbosity::Type>(ELogVerbosity::Log), MakeShared<ELogVerbosity::Type>(ELogVerbosity::Verbose), MakeShared<ELogVerbosity::Type>(ELogVerbosity::VeryVerbose), }
145 Операция — ChildSlot [ BuildContent() ]
```

<a id="sym-64696"></a>

## UE::RewindDebugger::SLogCategoryFilter::OnSearchTextChanged

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 151 · function

```
void UE::RewindDebugger::SLogCategoryFilter::OnSearchTextChanged(const FText & InText)
```

AST · строки 151–175

```
153 Записывает в SearchText значение InText
154 Вызывает FilteredCategories.Empty(AllCategories.Num())
156 Если (SearchText.IsEmpty())
158   Записывает в FilteredCategories значение AllCategories
160 Иначе
162   Перебор — for (const TSharedPtr<FLogCategoryVerbosity>& Item : AllCategories)
164     Если (Item->CategoryName.ToString().Contains(SearchText.ToString()))
166       Вызывает FilteredCategories.Add(Item)
171 Если (ListView)
173   Вызывает ListView->RequestListRefresh()
```

<a id="sym-64697"></a>

## UE::RewindDebugger::SLogCategoryFilter::MeasureCategoryColumnWidth

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 177 · function

```
void UE::RewindDebugger::SLogCategoryFilter::MeasureCategoryColumnWidth()
```

AST · строки 177–206

```
179 Объявляет — constexpr float CategoryCellPadding = 40.f;
180 Объявляет — constexpr float MinCategoryWidth = 120.f;
182 Объявляет — const FSlateFontInfo NormalFont = FAppStyle::GetFontStyle("NormalFont");
183 Объявляет — float MaxWidth = MinCategoryWidth;
186 Если (const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
188   Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
190     Если (const IVisualLoggerProvider* VisualLoggerProvider = Session->ReadProvider<IVisualLoggerProvider>("VisualLoggerProvider"))
192       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*VisualLoggerProvider);
194       Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
195       Вызывает VisualLoggerProvider->EnumerateCategories([&MaxWidth, &FontMeasure, &NormalFont](const FName& Category) { const FVector2D TextSize(FontMeasure->Measure(Category.ToString(), NormalFont)); MaxWidth = FMath::Max(MaxWidth, static_cast<float>(TextSize.X)); })
205 Записывает в CategoryColumnWidth значение FMath::Max(CategoryColumnWidth, MaxWidth + CategoryCellPadding)
```

<a id="sym-64698"></a>

## UE::RewindDebugger::SLogCategoryFilter::MeasureCategoryColumnWidth::__anon4279d1eb0102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 196 · function

```
UE::RewindDebugger::SLogCategoryFilter::MeasureCategoryColumnWidth::__anon4279d1eb0102(const FName& Category)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [&MaxWidth, &FontMeasure, &NormalFont]
197 Объявляет — const FVector2D TextSize(FontMeasure->Measure(Category.ToString(), NormalFont));
198 Записывает в MaxWidth значение FMath::Max(MaxWidth, static_cast<float>(TextSize.X))
```

<a id="sym-64699"></a>

## UE::RewindDebugger::SLogCategoryFilter::GetTotalWidth

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 208 · function

```
FOptionalSize UE::RewindDebugger::SLogCategoryFilter::GetTotalWidth() const
```

AST · строки 208–213

```
210 Объявляет — using namespace LogCategoryFilterLayout;
211 Объявляет — const float RecordingWidth = bUsingVerbosityFilterWhenRecording ? RecordingColumnWidth : 0.f;
212 Возвращает FOptionalSize(CategoryColumnWidth + RecordingWidth + DisplayColumnWidth + ScrollbarAllowance)
```

<a id="sym-64700"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildContent

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 215 · function

```
TSharedRef<SWidget> UE::RewindDebugger::SLogCategoryFilter::BuildContent()
```

AST · строки 215–260

```
217 Вызывает MeasureCategoryColumnWidth()
219 Записывает в HeaderRowStyle значение FAppStyle::Get().GetWidgetStyle<FHeaderRowStyle>("TableView.Header")
220 Записывает в HeaderRowStyle.BackgroundBrush значение HeaderRowStyle.ColumnStyle.NormalBrush
221 Записывает в HeaderRowStyle.SplitterHandleSize значение 0.f
222 Записывает в HeaderRowStyle.HorizontalSeparatorBrush значение FSlateNoResource()
223 Записывает в HeaderRowStyle.HorizontalSeparatorThickness значение 0.f
225 Записывает в RowStyle значение FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")
226 Вызывает RowStyle.SetEvenRowBackgroundBrush(HeaderRowStyle.ColumnStyle.NormalBrush)
227 Вызывает RowStyle.SetOddRowBackgroundBrush(HeaderRowStyle.ColumnStyle.NormalBrush)
229 Вызывает BuildHeaderRow()
230 Вызывает BuildSwitcher()
232 Вызывает RefreshCategoryList()
233 Вызывает HeaderRow->SetShowGeneratedColumn(ColumnIds::Recording, bUsingVerbosityFilterWhenRecording)
235 Возвращает SNew(SBox) .WidthOverride(MakeAttributeSP(this, &SLogCategoryFilter::GetTotalWidth)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SLogCategoryFilter::OnSearchTextChanged) .InitialText(SearchText) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SImage).Image(FAppStyle::GetBrush("Menu.Separator")) ] + SVerticalBox::Slot() .AutoHeight() [ Switcher.ToSharedRef() ] ]
```

<a id="sym-64701"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildHeaderRow

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 262 · function

```
void UE::RewindDebugger::SLogCategoryFilter::BuildHeaderRow()
```

AST · строки 262–343

```
264 Объявляет — using namespace LogCategoryFilterLayout;
266 Объявляет — constexpr float ColumnGap = 16.f;
267 Объявляет — constexpr float RecordingDisplayGap = 32.f;
268 Объявляет — constexpr float DisplayRightPad = 8.f;
270 Объявляет — const FSlateFontInfo BoldFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
272 Операция — SAssignNew(HeaderRow, SHeaderRow) .Style(&HeaderRowStyle) + SHeaderRow::Column(ColumnIds::Category) .FixedWidth(CategoryColumnWidth) .HeaderContentPadding(FMargin(6.f, 5.f)) [ SNew(STextBlock) .Text(LOCTEXT("CategoryColumnLabel", "Category")) .Font(BoldFont) ] + SHeaderRow::Column(ColumnIds::Recording) .FixedWidth(RecordingColumnWidth) .HeaderContentPadding(FMargin(6.f + ColumnGap, 5.f, 6.f, 5.f)) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("RecordingColumnTooltip", "Minimum severity level to record for each category.")) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) .Padding(2.f) [ SNew(SImage) .Image(FSlateStyleRegistry::FindSlateStyle("RewindDebuggerStyle")->GetBrush("RewindDebugger.Filter.Recording")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RecordingColumnLabel", "Recording")) .Font(BoldFont) ] ] + SHeaderRow::Column(ColumnIds::Display) .FixedWidth(DisplayColumnWidth) .HeaderContentPadding(FMargin(6.f + RecordingDisplayGap, 5.f, 6.f + DisplayRightPad, 5.f)) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("DisplayColumnTooltip", "Minimum severity level to show in the viewport when scrubbing the timeline.")) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Visible")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DisplayColumnLabel", "Display")) .TextStyle(FAppStyle::Get(), "Graph.Node.NodeTitle") .Font(BoldFont) ] ]
```

<a id="sym-64702"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 345 · function

```
void UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher()
```

AST · строки 345–427

```
348 Операция — SAssignNew(Switcher, SWidgetSwitcher) // Slot 0 - Waiting state: throbber while fetching verbosity levels from the remote process. + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCircularThrobber) ] ] // Slot 1 - Ready state: recording filter checkbox + category list. + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(4.f, 3.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(FMargin(2.f, 0.f)) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("VerbosityFilteringTooltip", "Whether logging functions based on LogCategories should record an entry based on the category active verbosity level.")) .IsChecked_Lambda([this]() { return bUsingVerbosityFilterWhenRecording ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { SetUseVerbosityLevelFiltering(InCheckBoxState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FilteringEnabled", "Use recording filters")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MaxDesiredHeight(250.f) [ SAssignNew(ListView, SListView<TSharedPtr<FLogCategoryVerbosity>>) .ListItemsSource(&FilteredCategories) .HeaderRow(HeaderRow.ToSharedRef()) .OnGenerateRow(this, &SLogCategoryFilter::OnGenerateRow) .ScrollbarVisibility(EVisibility::Visible) .SelectionMode(ESelectionMode::None) ] ] ] // Slot 2 - No-connection state: shown when no remote session is established. + SWidgetSwitcher::Slot() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(10.0f)) [ SNew(STextBlock) .Text(LOCTEXT("NoRemoteSessionConnected", "No remote session connected.\nConnect to a remote session to manage verbosity filters.")) .AutoWrapText(true) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
```

<a id="sym-64703"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher::__anon4279d1eb0202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 380 · function

```
UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher::__anon4279d1eb0202()
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [this]
381 Возвращает bUsingVerbosityFilterWhenRecording ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-64704"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher::__anon4279d1eb0302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 384 · function

```
UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher::__anon4279d1eb0302(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [this]
385 Вызывает SetUseVerbosityLevelFiltering(InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-64705"></a>

## UE::RewindDebugger::MakeVerbosityCell

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 429 · function

```
TSharedRef<SWidget> UE::RewindDebugger::MakeVerbosityCell(const TArray<TSharedPtr<ELogVerbosity::Type>> & VerbosityOptions,const TFunction<ELogVerbosity::Type ()> & GetVerbosity,const TFunction<void (ELogVerbosity::Type)> & SetVerbosity,const TFunction<bool ()> & IsComboEnabled,const TFunction<bool ()> & IsCheckboxEnabled)
```

AST · строки 429–515

```
436 Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) // Enable/Disable checkbox + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2, 0, 2, 0)) [ SNew(SCheckBox) .IsEnabled(IsCheckboxEnabled) .IsChecked_Lambda([GetVerbosity]() { const ELogVerbosity::Type Verbosity = GetVerbosity(); return (Verbosity != ELogVerbosity::NoLogging && Verbosity != UnknownVerbosity) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .OnCheckStateChanged_Lambda([GetVerbosity, SetVerbosity](ECheckBoxState InState) { if (InState == ECheckBoxState::Checked) { const ELogVerbosity::Type Current = GetVerbosity(); // Treat UnknownVerbosity the same as NoLogging: default to Warning when enabling const bool bCurrentIsOff = (Current == ELogVerbosity::NoLogging || Current == UnknownVerbosity); SetVerbosity(bCurrentIsOff ? ELogVerbosity::Warning : Current); } else { SetVerbosity(ELogVerbosity::NoLogging); } } ) ] // Category log picker + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SComboBox<TSharedPtr<ELogVerbosity::Type>>) .IsEnabled(IsComboEnabled) .OptionsSource(&VerbosityOptions) .OnGenerateWidget_Lambda([](TSharedPtr<ELogVerbosity::Type> InOption) { return SNew(STextBlock) .Text(GetVerbosityAsText(*InOption)) .ColorAndOpacity(GetVerbosityColor(*InOption)) .Font(GetVerbosityFont(*InOption)); } ) .OnSelectionChanged_Lambda([SetVerbosity, GetVerbosity](TSharedPtr<ELogVerbosity::Type> InNewValue, ESelectInfo::Type) { if (InNewValue && GetVerbosity() != ELogVerbosity::NoLogging) { SetVerbosity(*InNewValue); } } ) [ SNew(STextBlock) .Text_Lambda([GetVerbosity]() { const ELogVerbosity::Type Verbosity = GetVerbosity(); return Verbosity == ELogVerbosity::NoLogging ? LOCTEXT("NoneVerbositySelected", "None") : GetVerbosityAsText(Verbosity); } ) .ColorAndOpacity_Lambda([GetVerbosity]() { const ELogVerbosity::Type Verbosity = GetVerbosity(); return Verbosity == ELogVerbosity::NoLogging ? FSlateColor(FLinearColor(0.3f, 0.3f, 0.3f, 1.f)) : GetVerbosityColor(Verbosity); } ) .Font_Lambda([GetVerbosity]() { const ELogVerbosity::Type Verbosity = GetVerbosity(); return Verbosity == ELogVerbosity::NoLogging ? FAppStyle::GetFontStyle("NormalFont") : GetVerbosityFont(Verbosity); } ) ] ]
```

<a id="sym-64706"></a>

## UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0402

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 448 · function

```
UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0402()
```

Лямбда AST · строки 448–451

```
447 Захват лямбды — [GetVerbosity]
449 Объявляет — const ELogVerbosity::Type Verbosity = GetVerbosity();
450 Возвращает (Verbosity != ELogVerbosity::NoLogging && Verbosity != UnknownVerbosity) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-64707"></a>

## UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0502

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 454 · function

```
UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0502(ECheckBoxState InState)
```

Лямбда AST · строки 454–466

```
453 Захват лямбды — [GetVerbosity, SetVerbosity]
455 Если (InState == ECheckBoxState::Checked)
457   Объявляет — const ELogVerbosity::Type Current = GetVerbosity();
459   Объявляет — const bool bCurrentIsOff = (Current == ELogVerbosity::NoLogging || Current == UnknownVerbosity);
460   Вызывает SetVerbosity(bCurrentIsOff ? ELogVerbosity::Warning : Current)
462 Иначе
464   Вызывает SetVerbosity(ELogVerbosity::NoLogging)
```

<a id="sym-64708"></a>

## UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0602

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 478 · function

```
UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0602(TSharedPtr<ELogVerbosity::Type> InOption)
```

Лямбда AST · строки 478–483

```
477 Захват лямбды — []
479 Возвращает SNew(STextBlock) .Text(GetVerbosityAsText(*InOption)) .ColorAndOpacity(GetVerbosityColor(*InOption)) .Font(GetVerbosityFont(*InOption))
```

<a id="sym-64709"></a>

## UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0702

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 486 · function

```
UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0702(TSharedPtr<ELogVerbosity::Type> InNewValue, ESelectInfo::Type)
```

Лямбда AST · строки 486–491

```
485 Захват лямбды — [SetVerbosity, GetVerbosity]
487 Если (InNewValue && GetVerbosity() != ELogVerbosity::NoLogging)
489   Вызывает SetVerbosity(*InNewValue)
```

<a id="sym-64710"></a>

## UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0802

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 496 · function

```
UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0802()
```

Лямбда AST · строки 496–499

```
495 Захват лямбды — [GetVerbosity]
497 Объявляет — const ELogVerbosity::Type Verbosity = GetVerbosity();
498 Возвращает Verbosity == ELogVerbosity::NoLogging ? LOCTEXT("NoneVerbositySelected", "None") : GetVerbosityAsText(Verbosity)
```

<a id="sym-64711"></a>

## UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0902

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 502 · function

```
UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0902()
```

Лямбда AST · строки 502–505

```
501 Захват лямбды — [GetVerbosity]
503 Объявляет — const ELogVerbosity::Type Verbosity = GetVerbosity();
504 Возвращает Verbosity == ELogVerbosity::NoLogging ? FSlateColor(FLinearColor(0.3f, 0.3f, 0.3f, 1.f)) : GetVerbosityColor(Verbosity)
```

<a id="sym-64712"></a>

## UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0a02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 508 · function

```
UE::RewindDebugger::MakeVerbosityCell::__anon4279d1eb0a02()
```

Лямбда AST · строки 508–511

```
507 Захват лямбды — [GetVerbosity]
509 Объявляет — const ELogVerbosity::Type Verbosity = GetVerbosity();
510 Возвращает Verbosity == ELogVerbosity::NoLogging ? FAppStyle::GetFontStyle("NormalFont") : GetVerbosityFont(Verbosity)
```

<a id="sym-64713"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 520 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::SLATE_BEGIN_ARGS(SLogCategoryFilterRow)
```

AST · строки 520–520

```
520 Пустое тело функции.
```

<a id="sym-64714"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 521 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::SLATE_ARGUMENT(TSharedPtr<FLogCategoryVerbosity>,Item)
```

Границы Ctags · строки 521–538

```
529 Записывает в Item значение InArgs._Item
530 Записывает в VerbosityOptions значение InArgs._VerbosityOptions
531 Записывает в OnSetRecordingVerbosity значение InArgs._OnSetRecordingVerbosity
533 Вызывает SMultiColumnTableRow::Construct( SMultiColumnTableRow::FArguments() .Padding(FMargin(5, 2)) .Style(InArgs._RowStyle), InOwnerTable)
```

<a id="sym-64715"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 540 · function

```
TSharedRef<SWidget> UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn(const FName & InColumnId)
```

AST · строки 540–633

```
542 Объявляет — const FName CategoryName = Item->CategoryName;
544 Если (InColumnId == ColumnIds::Category)
546   Возвращает SNew(SBox) .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Text(FText::FromName(CategoryName)) .ToolTipText(FText::FromName(CategoryName)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(FAppStyle::GetFontStyle("NormalFont")) ]
557 Если (InColumnId == ColumnIds::Recording)
559   Объявляет — auto GetRecordingVerbosity = [Item = Item]() { return Item->GetVerbosity(); };
564   Объявляет — auto SetRecordingVerbosity = [Item = Item, OnSet = OnSetRecordingVerbosity](ELogVerbosity::Type InVerbosity) { // No optimistic local write — the row's verbosity is only updated once the server response arrives (via the Sync callback). if (OnSet) { OnSet(Item->CategoryName, InVerbosity); } };
573   Объявляет — auto CategoryRecordingEnabled = [Item = Item]() { const ELogVerbosity::Type Verbosity = Item->GetVerbosity(); return Verbosity != ELogVerbosity::NoLogging && Verbosity != UnknownVerbosity; };
579   Объявляет — auto IsCategoryKnown = [Item = Item]() { return Item->GetVerbosity() != UnknownVerbosity; };
584   Возвращает SNew(SBox) .Padding(FMargin(16.f, 0.f, 0.f, 0.f)) [ MakeVerbosityCell(VerbosityOptions, GetRecordingVerbosity, SetRecordingVerbosity, CategoryRecordingEnabled, IsCategoryKnown) ]
593 Объявляет — auto GetDisplayVerbosity = [CategoryName]() { URewindDebuggerVLogSettings& Settings = URewindDebuggerVLogSettings::Get(); return Settings.DisplayCategories.Contains(CategoryName) ? Settings.GetCategoryVerbosity(CategoryName) : ELogVerbosity::NoLogging; };
601 Объявляет — auto SetDisplayVerbosity = [CategoryName](ELogVerbosity::Type InVerbosity) { URewindDebuggerVLogSettings& Settings = URewindDebuggerVLogSettings::Get(); if (InVerbosity == ELogVerbosity::NoLogging) { Settings.DisplayCategories.Remove(CategoryName); Settings.Modify(); Settings.SaveConfig(); } else { if (!Settings.DisplayCategories.Contains(CategoryName)) { Settings.ToggleCategory(CategoryName); } Settings.SetCategoryVerbosity(CategoryName, InVerbosity); } };
620 Объявляет — auto CategoryDisplayEnabled = [CategoryName]() { return URewindDebuggerVLogSettings::Get().DisplayCategories.Contains(CategoryName); };
625 Объявляет — auto IsDisplayCheckboxEnabled = []() { return true; };
627 Возвращает SNew(SBox) .Padding(FMargin(32.f, 0.f, 8.f, 0.f)) [ MakeVerbosityCell(VerbosityOptions, GetDisplayVerbosity, SetDisplayVerbosity, CategoryDisplayEnabled, IsDisplayCheckboxEnabled) ]
```

<a id="sym-64716"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0b02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 560 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0b02()
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [Item = Item]
561 Возвращает Item->GetVerbosity()
```

<a id="sym-64717"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0c02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 565 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0c02(ELogVerbosity::Type InVerbosity)
```

Лямбда AST · строки 565–571

```
564 Захват лямбды — [Item = Item, OnSet = OnSetRecordingVerbosity]
567 Если (OnSet)
569   Вызывает OnSet(Item->CategoryName, InVerbosity)
```

<a id="sym-64718"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0d02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 574 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0d02()
```

Лямбда AST · строки 574–577

```
573 Захват лямбды — [Item = Item]
575 Объявляет — const ELogVerbosity::Type Verbosity = Item->GetVerbosity();
576 Возвращает Verbosity != ELogVerbosity::NoLogging && Verbosity != UnknownVerbosity
```

<a id="sym-64719"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0e02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 580 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0e02()
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — [Item = Item]
581 Возвращает Item->GetVerbosity() != UnknownVerbosity
```

<a id="sym-64720"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0f02

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 594 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb0f02()
```

Лямбда AST · строки 594–599

```
593 Захват лямбды — [CategoryName]
595 Объявляет — URewindDebuggerVLogSettings& Settings = URewindDebuggerVLogSettings::Get();
596 Возвращает Settings.DisplayCategories.Contains(CategoryName) ? Settings.GetCategoryVerbosity(CategoryName) : ELogVerbosity::NoLogging
```

<a id="sym-64721"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb1002

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 602 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb1002(ELogVerbosity::Type InVerbosity)
```

Лямбда AST · строки 602–618

```
601 Захват лямбды — [CategoryName]
603 Объявляет — URewindDebuggerVLogSettings& Settings = URewindDebuggerVLogSettings::Get();
604 Если (InVerbosity == ELogVerbosity::NoLogging)
606   Вызывает Settings.DisplayCategories.Remove(CategoryName)
607   Вызывает Settings.Modify()
608   Вызывает Settings.SaveConfig()
610 Иначе
612   Если (!Settings.DisplayCategories.Contains(CategoryName))
614     Вызывает Settings.ToggleCategory(CategoryName)
616   Вызывает Settings.SetCategoryVerbosity(CategoryName, InVerbosity)
```

<a id="sym-64722"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb1102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 621 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb1102()
```

Лямбда AST · строки 621–623

```
620 Захват лямбды — [CategoryName]
622 Возвращает URewindDebuggerVLogSettings::Get().DisplayCategories.Contains(CategoryName)
```

<a id="sym-64723"></a>

## UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb1202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 625 · function

```
UE::RewindDebugger::SLogCategoryFilterRow::GenerateWidgetForColumn::__anon4279d1eb1202()
```

Лямбда AST · строки 625–625

```
625 Захват лямбды — []
625 Возвращает true
```

<a id="sym-64724"></a>

## UE::RewindDebugger::SLogCategoryFilter::OnGenerateRow

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 641 · function

```
TSharedRef<ITableRow> UE::RewindDebugger::SLogCategoryFilter::OnGenerateRow(TSharedPtr<FLogCategoryVerbosity> InItem,const TSharedRef<STableViewBase> & InTable)
```

AST · строки 641–651

```
643 Возвращает SNew(SLogCategoryFilterRow, InTable) .Item(InItem) .VerbosityOptions(VerbosityOptions) .RowStyle(&RowStyle) .OnSetRecordingVerbosity([this](FName InName, ELogVerbosity::Type InVerbosity) { SetCategoryRecordingVerbosity(InName, InVerbosity); })
```

<a id="sym-64725"></a>

## UE::RewindDebugger::SLogCategoryFilter::OnGenerateRow::__anon4279d1eb1302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 648 · function

```
UE::RewindDebugger::SLogCategoryFilter::OnGenerateRow::__anon4279d1eb1302(FName InName, ELogVerbosity::Type InVerbosity)
```

Лямбда AST · строки 648–650

```
647 Захват лямбды — [this]
649 Вызывает SetCategoryRecordingVerbosity(InName, InVerbosity)
```

<a id="sym-64726"></a>

## UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 653 · function

```
void UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList()
```

AST · строки 653–703

```
655 Вызывает AllCategories.Empty()
657 Объявляет — auto InsertFunc = [&AllCategories = AllCategories](const FName& LogCategory) { int32 InsertIndex = 0; for (InsertIndex = AllCategories.Num() - 1; InsertIndex >= 0; --InsertIndex) { TSharedPtr<FLogCategoryVerbosity> CheckCategory = AllCategories[InsertIndex]; // No duplicates if (!CheckCategory.IsValid() || CheckCategory->CategoryName == LogCategory) { return; } if (CheckCategory->CategoryName.Compare(LogCategory) < 0) { break; } } AllCategories.Insert(MakeShareable(new FLogCategoryVerbosity{ LogCategory, UnknownVerbosity }), InsertIndex + 1); };
677 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
678 Если (const TraceServices::IAnalysisSession* Session = RewindDebugger ? RewindDebugger->GetAnalysisSession() : nullptr)
680   Если (const IVisualLoggerProvider* VisualLoggerProvider = Session->ReadProvider<IVisualLoggerProvider>("VisualLoggerProvider"))
682     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*VisualLoggerProvider);
683     Вызывает VisualLoggerProvider->EnumerateCategories([InsertFunc](const FName& Category) { InsertFunc(Category); })
691 Объявляет — const float PreviousWidth = CategoryColumnWidth;
692 Вызывает MeasureCategoryColumnWidth()
693 Если (HeaderRow && CategoryColumnWidth != PreviousWidth)
695   Вызывает HeaderRow->SetColumnWidth(ColumnIds::Category, CategoryColumnWidth)
699 Вызывает SyncVerbosityLevels()
702 Вызывает OnSearchTextChanged(SearchText)
```

<a id="sym-64727"></a>

## UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList::__anon4279d1eb1402

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 658 · function

```
UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList::__anon4279d1eb1402(const FName& LogCategory)
```

Лямбда AST · строки 658–675

```
657 Захват лямбды — [&AllCategories = AllCategories]
659 Объявляет — int32 InsertIndex = 0;
660 Цикл — for (InsertIndex = AllCategories.Num() - 1; InsertIndex >= 0; --InsertIndex)
662   Объявляет — TSharedPtr<FLogCategoryVerbosity> CheckCategory = AllCategories[InsertIndex];
664   Если (!CheckCategory.IsValid() || CheckCategory->CategoryName == LogCategory)
666     Завершает вызов без значения
669   Если (CheckCategory->CategoryName.Compare(LogCategory) < 0)
671     Выходит из ближайшего цикла или switch — break;
674 Вызывает AllCategories.Insert(MakeShareable(new FLogCategoryVerbosity{ LogCategory, UnknownVerbosity }), InsertIndex + 1)
```

<a id="sym-64728"></a>

## UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList::__anon4279d1eb1502

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 684 · function

```
UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList::__anon4279d1eb1502(const FName& Category)
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — [InsertFunc]
685 Вызывает InsertFunc(Category)
```

<a id="sym-64729"></a>

## UE::RewindDebugger::SLogCategoryFilter::SyncVerbosityLevels

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 705 · function

```
void UE::RewindDebugger::SLogCategoryFilter::SyncVerbosityLevels()
```

AST с фрагментами · строки 705–805

```
707 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
709   Объявляет — int32 SwitcherStateIndex = SwitcherSlotIndexForReadyState;
710   Операция — ON_SCOPE_EXIT { if (Switcher) { Switcher->SetActiveWidgetIndex(SwitcherStateIndex); } }
718   Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
720   Объявляет — using namespace UE::TraceBasedDebuggers;
721   Объявляет — const TSharedPtr<FRemoteSessionsManager> RemoteSessionsManager = FRewindDebuggerEngineEditorBridge::Get().GetSessionsManager();
722   Объявляет — const TSharedPtr<FSessionInfo> SessionInfo = RewindDebugger ? RewindDebugger->GetSelectedDebugSessionInfo() : nullptr;
724   Если (!SessionInfo.IsValid() || !RemoteSessionsManager.IsValid())
728     Объявляет — const bool bHasDisplayableCategories = RewindDebugger && (RewindDebugger->GetAnalysisSession() != nullptr) && !AllCategories.IsEmpty();
729     Вызывает SetRecordingColumnVisibility(false)
730     Записывает в SwitcherStateIndex значение bHasDisplayableCategories ? SwitcherSlotIndexForReadyState : SwitcherSlotIndexForNoConnectionState
731     Завершает вызов без значения
735   Если (AllCategories.IsEmpty())
737     Завершает вызов без значения
740   Объявляет — FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData();
741   Если (DebuggerData == nullptr)
743     Завершает вызов без значения
747   Объявляет — FLogCategoryStatusQueryMessage Query;
748   Вызывает Query.Categories.Reserve(AllCategories.Num())
749   Перебор — for (const TSharedPtr<FLogCategoryVerbosity>& Item : AllCategories)
751     Вызывает Query.Categories.Push(*Item)
753     Объявляет — FLogCategoryVerbosity* CategoryState = DebuggerData->LogCategoriesStatesByName.Find(Item->CategoryName);
754     Если (CategoryState == nullptr)
756       Записывает в CategoryState значение &DebuggerData->LogCategoriesStatesByName.Add(Item->CategoryName)
757       Записывает в CategoryState->CategoryName значение Item->CategoryName
758       Записывает в CategoryState->Verbosity значение UnknownVerbosity
763   Записывает в DebuggerData->bPendingRefresh значение true
766   Записывает в SwitcherStateIndex значение SwitcherSlotIndexForWaitingState
769   Вызывает DebuggerData->OnDataUpdated.BindSPLambda(this, [this]() { // Update our list from the updated session data if (FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData()) { for (const TSharedPtr<FLogCategoryVerbosity>& Item : AllCategories) { if (const FLogCategoryVerbosity* State = DebuggerData->LogCategoriesStatesByName.Find(Item->CategoryName)) { Item->Verbosity = State->Verbosity; continue; } ensureMsgf(false, TEXT("The response message should contain the verbosity levels for all our current known categories.")); } bUsingVerbosityFilterWhenRecording = DebuggerData->bUsingVerbosityFilterWhenRecording; } SetRecordingColumnVisibility(bUsingVerbosityFilterWhenRecording); // We can now display the refreshed categories if (Switcher) { Switcher->SetActiveWidgetIndex(SwitcherSlotIndexForReadyState); } // Force row repaint after the switcher flip so mutated Item data is visible. if (ListView) { ListView->RequestListRefresh(); } })
803   Вызывает RemoteSessionsManager->SendCommand(SessionInfo->Address, Query)
```

<a id="sym-64730"></a>

## UE::RewindDebugger::SLogCategoryFilter::SyncVerbosityLevels::__anon4279d1eb1602

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 770 · function

```
UE::RewindDebugger::SLogCategoryFilter::SyncVerbosityLevels::__anon4279d1eb1602()
```

Лямбда AST · строки 770–800

```
769 Захват лямбды — [this]
772 Если (FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData())
774   Перебор — for (const TSharedPtr<FLogCategoryVerbosity>& Item : AllCategories)
776     Если (const FLogCategoryVerbosity* State = DebuggerData->LogCategoriesStatesByName.Find(Item->CategoryName))
778       Записывает в Item->Verbosity значение State->Verbosity
779       Переходит к следующей итерации — continue;
782     Вызывает ensureMsgf(false, TEXT("The response message should contain the verbosity levels for all our current known categories."))
784   Записывает в bUsingVerbosityFilterWhenRecording значение DebuggerData->bUsingVerbosityFilterWhenRecording
787 Вызывает SetRecordingColumnVisibility(bUsingVerbosityFilterWhenRecording)
790 Если (Switcher)
792   Вызывает Switcher->SetActiveWidgetIndex(SwitcherSlotIndexForReadyState)
796 Если (ListView)
798   Вызывает ListView->RequestListRefresh()
```

<a id="sym-64731"></a>

## UE::RewindDebugger::SLogCategoryFilter::SetUseVerbosityLevelFiltering

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 807 · function

```
void UE::RewindDebugger::SLogCategoryFilter::SetUseVerbosityLevelFiltering(const bool bEnable)
```

AST · строки 807–861

```
809 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
810   Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
811   Если (RewindDebugger == nullptr)
813     Завершает вызов без значения
816   Объявляет — using namespace UE::TraceBasedDebuggers;
817   Объявляет — const TSharedPtr<FRemoteSessionsManager> RemoteSessionsManager = FRewindDebuggerEngineEditorBridge::Get().GetSessionsManager();
818   Объявляет — const TSharedPtr<FSessionInfo> SessionInfo = RewindDebugger->GetSelectedDebugSessionInfo();
819   Если (!SessionInfo.IsValid() || !RemoteSessionsManager.IsValid())
822     Завершает вызов без значения
825   Объявляет — FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData();
826   Если (DebuggerData == nullptr)
828     Завершает вызов без значения
832   Записывает в DebuggerData->bPendingRefresh значение true
835   Если (Switcher)
837     Вызывает Switcher->SetActiveWidgetIndex(SwitcherSlotIndexForWaitingState)
841   Вызывает DebuggerData->OnDataUpdated.BindSPLambda(this, [this]() { // Update our local flag from the updated session data if (FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData()) { bUsingVerbosityFilterWhenRecording = DebuggerData->bUsingVerbosityFilterWhenRecording; } SetRecordingColumnVisibility(bUsingVerbosityFilterWhenRecording); // We can now display the refreshed state if (Switcher) { Switcher->SetActiveWidgetIndex(SwitcherSlotIndexForReadyState); } })
859   Вызывает RemoteSessionsManager->SendCommand(SessionInfo->Address, FVerbosityFilteringStateChangeCommandMessage{ .bEnableFiltering = bEnable })
```

<a id="sym-64732"></a>

## UE::RewindDebugger::SLogCategoryFilter::SetUseVerbosityLevelFiltering::__anon4279d1eb1702

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 842 · function

```
UE::RewindDebugger::SLogCategoryFilter::SetUseVerbosityLevelFiltering::__anon4279d1eb1702()
```

Лямбда AST · строки 842–856

```
841 Захват лямбды — [this]
844 Если (FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData())
846   Записывает в bUsingVerbosityFilterWhenRecording значение DebuggerData->bUsingVerbosityFilterWhenRecording
849 Вызывает SetRecordingColumnVisibility(bUsingVerbosityFilterWhenRecording)
852 Если (Switcher)
854   Вызывает Switcher->SetActiveWidgetIndex(SwitcherSlotIndexForReadyState)
```

<a id="sym-64733"></a>

## UE::RewindDebugger::SLogCategoryFilter::SetRecordingColumnVisibility

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 863 · function

```
void UE::RewindDebugger::SLogCategoryFilter::SetRecordingColumnVisibility(const bool bVisible)
```

AST · строки 863–874

```
865 Если (HeaderRow)
867   Вызывает HeaderRow->SetShowGeneratedColumn(ColumnIds::Recording, bVisible)
870 Если (ListView)
872   Вызывает ListView->RequestListRefresh()
```

<a id="sym-64734"></a>

## UE::RewindDebugger::SLogCategoryFilter::SetCategoryRecordingVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 876 · function

```
void UE::RewindDebugger::SLogCategoryFilter::SetCategoryRecordingVerbosity(const FName InCategoryName,const ELogVerbosity::Type InVerbosity) const
```

AST · строки 876–931

```
878 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
879   Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
880   Если (RewindDebugger == nullptr)
882     Завершает вызов без значения
885   Объявляет — using namespace UE::TraceBasedDebuggers;
886   Объявляет — const TSharedPtr<FRemoteSessionsManager> RemoteSessionsManager = FRewindDebuggerEngineEditorBridge::Get().GetSessionsManager();
887   Объявляет — const TSharedPtr<FSessionInfo> SessionInfo = RewindDebugger->GetSelectedDebugSessionInfo();
889   Если (!SessionInfo.IsValid() || !RemoteSessionsManager.IsValid())
892     Завершает вызов без значения
895   Объявляет — FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData();
896   Если (DebuggerData == nullptr)
898     Завершает вызов без значения
901   Объявляет — FLogCategoryVerbosity* CategoryState = DebuggerData->LogCategoriesStatesByName.Find(InCategoryName);
902   Если (CategoryState == nullptr)
904     Записывает в CategoryState значение &DebuggerData->LogCategoriesStatesByName.Add(InCategoryName)
905     Записывает в CategoryState->CategoryName значение InCategoryName
908   Записывает в CategoryState->Verbosity значение UnknownVerbosity
911   Записывает в DebuggerData->bPendingRefresh значение true
914   Если (Switcher)
916     Вызывает Switcher->SetActiveWidgetIndex(SwitcherSlotIndexForWaitingState)
925   Вызывает RemoteSessionsManager->SendCommand(SessionInfo->Address, FLogCategoryStateChangeCommandMessage { FLogCategoryVerbosity{.CategoryName = CategoryState->CategoryName, .Verbosity = InVerbosity} })
```

<a id="sym-64735"></a>

## UE::RewindDebugger::SLogCategoryFilter::GetCategoryRecordingVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 933 · function

```
ELogVerbosity::Type UE::RewindDebugger::SLogCategoryFilter::GetCategoryRecordingVerbosity(const FName InCategoryName) const
```

AST · строки 933–944

```
935 Если (FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData())
937   Если (const FLogCategoryVerbosity* CategoryState = DebuggerData->LogCategoriesStatesByName.Find(InCategoryName))
939     Возвращает CategoryState->GetVerbosity()
943 Возвращает UnknownVerbosity
```

<a id="sym-64736"></a>

## UE::RewindDebugger::SLogCategoryFilter::CanChangeCategoryVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.cpp, строка 946 · function

```
bool UE::RewindDebugger::SLogCategoryFilter::CanChangeCategoryVerbosity(const FName InCategoryName) const
```

AST · строки 946–960

```
949 Если (const FVLogExtensionSessionData* DebuggerData = GetVLogExtensionData())
951   Если (DebuggerData->bPendingRefresh)
953     Возвращает false
956   Возвращает true
959 Возвращает false
```

<a id="sym-64737"></a>

## UE::RewindDebugger::SLogCategoryFilter::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 25 · function

```
UE::RewindDebugger::SLogCategoryFilter::SLATE_BEGIN_ARGS(SLogCategoryFilter)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-64738"></a>

## UE::RewindDebugger::SLogCategoryFilter::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 26 · prototype

```
UE::RewindDebugger::SLogCategoryFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-64739"></a>

## UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 29 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::RefreshCategoryList()
```

[Разбор связанной реализации](symbols-0065.md#sym-64726)

<a id="sym-64740"></a>

## UE::RewindDebugger::SLogCategoryFilter::OnGenerateRow

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 33 · prototype

```
TSharedRef<ITableRow> UE::RewindDebugger::SLogCategoryFilter::OnGenerateRow(TSharedPtr<FLogCategoryVerbosity> InItem,const TSharedRef<STableViewBase> & InTable)
```

[Разбор связанной реализации](symbols-0065.md#sym-64724)

<a id="sym-64741"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildContent

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::RewindDebugger::SLogCategoryFilter::BuildContent()
```

[Разбор связанной реализации](symbols-0065.md#sym-64700)

<a id="sym-64742"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildHeaderRow

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 36 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::BuildHeaderRow()
```

[Разбор связанной реализации](symbols-0065.md#sym-64701)

<a id="sym-64743"></a>

## UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 37 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::BuildSwitcher()
```

[Разбор связанной реализации](symbols-0065.md#sym-64702)

<a id="sym-64744"></a>

## UE::RewindDebugger::SLogCategoryFilter::OnSearchTextChanged

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 38 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0065.md#sym-64696)

<a id="sym-64745"></a>

## UE::RewindDebugger::SLogCategoryFilter::MeasureCategoryColumnWidth

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 39 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::MeasureCategoryColumnWidth()
```

[Разбор связанной реализации](symbols-0065.md#sym-64697)

<a id="sym-64746"></a>

## UE::RewindDebugger::SLogCategoryFilter::GetTotalWidth

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 40 · prototype

```
FOptionalSize UE::RewindDebugger::SLogCategoryFilter::GetTotalWidth() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64699)

<a id="sym-64747"></a>

## UE::RewindDebugger::SLogCategoryFilter::SetUseVerbosityLevelFiltering

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 42 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::SetUseVerbosityLevelFiltering(bool bEnable)
```

[Разбор связанной реализации](symbols-0065.md#sym-64731)

<a id="sym-64748"></a>

## UE::RewindDebugger::SLogCategoryFilter::SetRecordingColumnVisibility

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 43 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::SetRecordingColumnVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0065.md#sym-64733)

<a id="sym-64749"></a>

## UE::RewindDebugger::SLogCategoryFilter::SyncVerbosityLevels

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 45 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::SyncVerbosityLevels()
```

[Разбор связанной реализации](symbols-0065.md#sym-64729)

<a id="sym-64750"></a>

## UE::RewindDebugger::SLogCategoryFilter::CanChangeCategoryVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 46 · prototype

```
bool UE::RewindDebugger::SLogCategoryFilter::CanChangeCategoryVerbosity(FName InCategoryName) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64736)

<a id="sym-64751"></a>

## UE::RewindDebugger::SLogCategoryFilter::SetCategoryRecordingVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 47 · prototype

```
void UE::RewindDebugger::SLogCategoryFilter::SetCategoryRecordingVerbosity(FName InCategoryName,ELogVerbosity::Type InVerbosity) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64734)

<a id="sym-64752"></a>

## UE::RewindDebugger::SLogCategoryFilter::GetCategoryRecordingVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Private/Widgets/LogCategoryVerbositySelector.h, строка 48 · prototype

```
ELogVerbosity::Type UE::RewindDebugger::SLogCategoryFilter::GetCategoryRecordingVerbosity(FName InCategoryName) const
```

[Разбор связанной реализации](symbols-0065.md#sym-64735)

<a id="sym-64753"></a>

## IVisualLoggerProvider::ReadVisualLogEntryTimeline

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Public/IVisualLoggerProvider.h, строка 25 · prototype

```
bool IVisualLoggerProvider::ReadVisualLogEntryTimeline(uint64 InObjectId,TFunctionRef<void (const VisualLogEntryTimeline &)> Callback) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-64754"></a>

## IVisualLoggerProvider::EnumerateCategories

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/Public/IVisualLoggerProvider.h, строка 26 · prototype

```
void IVisualLoggerProvider::EnumerateCategories(TFunctionRef<void (const FName &)> Callback) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-64755"></a>

## UE::RewindDebugger::GetSessionData

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 22 · function

```
FVLogExtensionSessionData * UE::RewindDebugger::GetSessionData(const TSharedPtr<FRemoteSessionsManager> & InSessionManager,const FGuid InSessionId)
```

AST · строки 22–32

```
24 Если (InSessionManager)
26   Если (const TSharedPtr<FSessionInfo> SessionInfoPtr = InSessionManager->GetSessionInfo(InSessionId).Pin())
28     Возвращает SessionInfoPtr->GetDebuggerData<FVLogExtensionSessionData>()
31 Возвращает nullptr
```

<a id="sym-64756"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStarted

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 34 · function

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStarted()
```

AST · строки 34–39

```
37 Записывает в bWasRecording значение FVisualLogger::Get().IsRecording()
38 Вызывает FVisualLogger::Get().SetIsRecordingToTrace(true)
```

<a id="sym-64757"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStopped

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 41 · function

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStopped()
```

AST · строки 41–49

```
44 Вызывает FVisualLogger::Get().SetIsRecordingToTrace(false)
45 Если (!bWasRecording)
47   Вызывает FVisualLogger::Get().SetIsRecording(false)
```

<a id="sym-64758"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 51 · function

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers(const TSharedPtr<FRemoteSessionsManager> & InSessionsManager,FMessageEndpointBuilder & InEndPointBuilder)
```

AST · строки 51–204

```
54 Объявляет — using namespace UE::TraceBasedDebuggers;
56 Вызывает InEndPointBuilder .Handling<FVerbosityFilteringStateChangeCommandMessage>( [WeakSessionsManager = InSessionsManager.ToWeakPtr()](const FVerbosityFilteringStateChangeCommandMessage& InMessage, const TSharedRef<IMessageContext>&) { UE_AUTORTFM_ONCOMMIT(InMessage, WeakSessionsManager) { const TSharedPtr<FRemoteSessionsManager> SessionsManager = WeakSessionsManager.Pin(); if (!SessionsManager.IsValid()) { return; } FVerbosityFilteringStateChangeResponseMessage ResponseMessage; ResponseMessage.InstanceID = FApp::GetInstanceId(); UVisualLoggerSettings* Settings = GetMutableDefault<UVisualLoggerSettings>(); Settings->SetUseVerbosityFilterWhenRecording(InMessage.bEnableFiltering); ResponseMessage.bFilteringEnabled = Settings->bUseVerbosityFilterWhenRecording; SessionsManager->PublishMessage(ResponseMessage); }; }) .Handling<FLogCategoryStateChangeCommandMessage>( [WeakSessionsManager = InSessionsManager.ToWeakPtr()](const FLogCategoryStateChangeCommandMessage& InMessage, const TSharedRef<IMessageContext>&) { UE_AUTORTFM_ONCOMMIT(InMessage, WeakSessionsManager) { const TSharedPtr<FRemoteSessionsManager> SessionsManager = WeakSessionsManager.Pin(); if (!SessionsManager.IsValid()) { return; } FLogCategoryStateChangeResponseMessage ResponseMessage; ResponseMessage.InstanceID = FApp::GetInstanceId(); ResponseMessage.NewState.CategoryName = InMessage.NewState.CategoryName; // Default to UnknownVerbosity so the editor side knows the category was not found. // The editor callback distinguishes "found and set to X" from "not found" by checking // for UnknownVerbosity in the response. ResponseMessage.NewState.Verbosity = UnknownVerbosity; // Make sure the category exists FStringOutputDevice OutputDevice; GEngine->Exec(/*World*/nullptr, TEXT("Log list"), OutputDevice); TArray<FString> AllCategories; OutputDevice.ParseIntoArrayWS(AllCategories); const int32 CategoryIndex = AllCategories.IndexOfByKey(InMessage.NewState.CategoryName); // If it exists we can then execute the command and send confirmation of the new verbosity level if (CategoryIndex != INDEX_NONE) { // "Log" command parser does not accept "NoLogging"; map it to "None". const ELogVerbosity::Type RequestedVerbosity = InMessage.NewState.GetVerbosity(); const TCHAR* VerbosityArg = (RequestedVerbosity == ELogVerbosity::NoLogging) ? TEXT("None") : ToString(RequestedVerbosity); const FString Command = FString::Printf(TEXT("Log %s %s") , *InMessage.NewState.CategoryName.ToString() , VerbosityArg); GEngine->Exec(/*World*/nullptr, *Command); ResponseMessage.NewState.Verbosity = InMessage.NewState.Verbosity; } SessionsManager->PublishMessage(ResponseMessage); }; }) .Handling<FLogCategoryStatusQueryMessage>( [WeakSessionsManager = InSessionsManager.ToWeakPtr()](const FLogCategoryStatusQueryMessage& InMessage, const TSharedRef<IMessageContext>&) { UE_AUTORTFM_ONCOMMIT(InMessage, WeakSessionsManager) { if (const TSharedPtr<FRemoteSessionsManager> SessionsManager = WeakSessionsManager.Pin()) { FStringOutputDevice OutputDevice; GEngine->Exec(/*World*/nullptr, TEXT("Log list"), OutputDevice); FLogCategoryStatusQueryResponseMessage ResponseMessage; ResponseMessage.InstanceID = FApp::GetInstanceId(); ResponseMessage.Categories = InMessage.Categories; ResponseMessage.bUsingVerbosityFilterWhenRecording = FVisualLogger::bUseVerbosityFilterWhenRecording; TArray<FString> AllCategories; OutputDevice.ParseIntoArrayWS(AllCategories); for (FLogCategoryVerbosity& CategoryInfo : ResponseMessage.Categories) { CategoryInfo.Verbosity = UnknownVerbosity; const int32 CategoryIndex = AllCategories.IndexOfByKey(CategoryInfo.CategoryName); if (CategoryIndex != INDEX_NONE) { const int32 VerbosityIndex = CategoryIndex + 1; if (AllCategories.IsValidIndex(VerbosityIndex)) { // "None" collapses to Fatal on the remote; fold it back so the UI round-trips cleanly. const ELogVerbosity::Type Verbosity = ParseLogVerbosityFromString(AllCategories[VerbosityIndex]); CategoryInfo.Verbosity = (Verbosity == ELogVerbosity::Fatal) ? ELogVerbosity::NoLogging : Verbosity; } } } SessionsManager->PublishMessage(ResponseMessage); } }; })
162 Если (InSessionsManager && InSessionsManager->IsController())
164   Вызывает InEndPointBuilder .Handling<FVerbosityFilteringStateChangeResponseMessage>( [WeakSessionsManager = InSessionsManager.ToWeakPtr()](const FVerbosityFilteringStateChangeResponseMessage& InMessage, const TSharedRef<IMessageContext>&) { if (FVLogExtensionSessionData* DebuggerData = GetSessionData(WeakSessionsManager.Pin(), InMessage.InstanceID)) { DebuggerData->bUsingVerbosityFilterWhenRecording = InMessage.bFilteringEnabled; DebuggerData->NotifyDataUpdated(); } }) .Handling<FLogCategoryStateChangeResponseMessage>( [WeakSessionsManager = InSessionsManager.ToWeakPtr()](const FLogCategoryStateChangeResponseMessage& InMessage, const TSharedRef<IMessageContext>&) { if (FVLogExtensionSessionData* DebuggerData = GetSessionData(WeakSessionsManager.Pin(), InMessage.InstanceID)) { if (FLogCategoryVerbosity* FoundState = DebuggerData->LogCategoriesStatesByName.Find(InMessage.NewState.CategoryName)) { *FoundState = InMessage.NewState; } DebuggerData->NotifyDataUpdated(); } }) .Handling<FLogCategoryStatusQueryResponseMessage>( [WeakSessionsManager = InSessionsManager.ToWeakPtr()](const FLogCategoryStatusQueryResponseMessage& InMessage, const TSharedRef<IMessageContext>&) { if (FVLogExtensionSessionData* DebuggerData = GetSessionData(WeakSessionsManager.Pin(), InMessage.InstanceID)) { for (const FLogCategoryVerbosity& Category : InMessage.Categories) { if (FLogCategoryVerbosity* FoundState = DebuggerData->LogCategoriesStatesByName.Find(Category.CategoryName)) { *FoundState = Category; } } DebuggerData->bUsingVerbosityFilterWhenRecording = InMessage.bUsingVerbosityFilterWhenRecording; DebuggerData->NotifyDataUpdated(); } })
```

<a id="sym-64759"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0102

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 59 · function

```
UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0102(const FVerbosityFilteringStateChangeCommandMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 59–77

```
58 Захват лямбды — [WeakSessionsManager = InSessionsManager.ToWeakPtr()]
60 Вложенное определение — UE_AUTORTFM_ONCOMMIT(InMessage, WeakSessionsManager)
76 Операция — ;
```

<a id="sym-64760"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0202

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 80 · function

```
UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0202(const FLogCategoryStateChangeCommandMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 80–124

```
79 Захват лямбды — [WeakSessionsManager = InSessionsManager.ToWeakPtr()]
81 Вложенное определение — UE_AUTORTFM_ONCOMMIT(InMessage, WeakSessionsManager)
123 Операция — ;
```

<a id="sym-64761"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0302

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 127 · function

```
UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0302(const FLogCategoryStatusQueryMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 127–160

```
126 Захват лямбды — [WeakSessionsManager = InSessionsManager.ToWeakPtr()]
128 Вложенное определение — UE_AUTORTFM_ONCOMMIT(InMessage, WeakSessionsManager)
159 Операция — ;
```

<a id="sym-64762"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0402

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 167 · function

```
UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0402(const FVerbosityFilteringStateChangeResponseMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 167–173

```
166 Захват лямбды — [WeakSessionsManager = InSessionsManager.ToWeakPtr()]
168 Если (FVLogExtensionSessionData* DebuggerData = GetSessionData(WeakSessionsManager.Pin(), InMessage.InstanceID))
170   Записывает в DebuggerData->bUsingVerbosityFilterWhenRecording значение InMessage.bFilteringEnabled
171   Вызывает DebuggerData->NotifyDataUpdated()
```

<a id="sym-64763"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0502

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 176 · function

```
UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0502(const FLogCategoryStateChangeResponseMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 176–186

```
175 Захват лямбды — [WeakSessionsManager = InSessionsManager.ToWeakPtr()]
177 Если (FVLogExtensionSessionData* DebuggerData = GetSessionData(WeakSessionsManager.Pin(), InMessage.InstanceID))
179   Если (FLogCategoryVerbosity* FoundState = DebuggerData->LogCategoriesStatesByName.Find(InMessage.NewState.CategoryName))
181     Записывает в *FoundState значение InMessage.NewState
184   Вызывает DebuggerData->NotifyDataUpdated()
```

<a id="sym-64764"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0602

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 189 · function

```
UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers::__anon25c4694b0602(const FLogCategoryStatusQueryResponseMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 189–202

```
188 Захват лямбды — [WeakSessionsManager = InSessionsManager.ToWeakPtr()]
190 Если (FVLogExtensionSessionData* DebuggerData = GetSessionData(WeakSessionsManager.Pin(), InMessage.InstanceID))
192   Перебор — for (const FLogCategoryVerbosity& Category : InMessage.Categories)
194     Если (FLogCategoryVerbosity* FoundState = DebuggerData->LogCategoriesStatesByName.Find(Category.CategoryName))
196       Записывает в *FoundState значение Category
199   Записывает в DebuggerData->bUsingVerbosityFilterWhenRecording значение InMessage.bUsingVerbosityFilterWhenRecording
200   Вызывает DebuggerData->NotifyDataUpdated()
```

<a id="sym-64765"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageTypes

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.cpp, строка 206 · function

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageTypes(const TSharedPtr<FRemoteSessionsManager> & InSessionsManager,FMessageEndpoint & InMessageEndpoint)
```

AST · строки 206–229

```
209 Если (InSessionsManager)
211   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FVerbosityFilteringStateChangeCommandMessage>()
212   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FVerbosityFilteringStateChangeResponseMessage>()
213   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FLogCategoryStateChangeCommandMessage>()
214   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FLogCategoryStateChangeResponseMessage>()
215   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FLogCategoryStatusQueryMessage>()
216   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FLogCategoryStatusQueryResponseMessage>()
218   Если (InSessionsManager->IsController())
220     Вызывает InMessageEndpoint.Subscribe<FVerbosityFilteringStateChangeResponseMessage>()
221     Вызывает InMessageEndpoint.Subscribe<FLogCategoryStateChangeResponseMessage>()
222     Вызывает InMessageEndpoint.Subscribe<FLogCategoryStatusQueryResponseMessage>()
226 Вызывает InMessageEndpoint.Subscribe<FVerbosityFilteringStateChangeCommandMessage>()
227 Вызывает InMessageEndpoint.Subscribe<FLogCategoryStateChangeCommandMessage>()
228 Вызывает InMessageEndpoint.Subscribe<FLogCategoryStatusQueryMessage>()
```

<a id="sym-64766"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStarted

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.h, строка 18 · prototype

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStarted()
```

[Разбор связанной реализации](symbols-0065.md#sym-64756)

<a id="sym-64767"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStopped

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.h, строка 19 · prototype

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RecordingStopped()
```

[Разбор связанной реализации](symbols-0065.md#sym-64757)

<a id="sym-64768"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.h, строка 20 · prototype

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageHandlers(const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> &,FMessageEndpointBuilder &)
```

Реализация для этой записи пока не установлена.

<a id="sym-64769"></a>

## UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageTypes

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntime.h, строка 21 · prototype

```
void UE::RewindDebugger::FRewindDebuggerVLogRuntime::RegisterMessageTypes(const TSharedPtr<TraceBasedDebuggers::FRemoteSessionsManager> &,FMessageEndpoint &)
```

Реализация для этой записи пока не установлена.

<a id="sym-64770"></a>

## FRewindDebuggerVLogRuntimeModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntimeModule.cpp, строка 9 · function

```
void FRewindDebuggerVLogRuntimeModule::StartupModule()
```

AST · строки 9–12

```
11 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &VLogExtension)
```

<a id="sym-64771"></a>

## FRewindDebuggerVLogRuntimeModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntimeModule.cpp, строка 14 · function

```
void FRewindDebuggerVLogRuntimeModule::ShutdownModule()
```

AST · строки 14–17

```
16 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &VLogExtension)
```

<a id="sym-64772"></a>

## IMPLEMENT_MODULE

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntimeModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FRewindDebuggerVLogRuntimeModule,RewindDebuggerVLogRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-64773"></a>

## FRewindDebuggerVLogRuntimeModule::StartupModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntimeModule.h, строка 17 · prototype

```
void FRewindDebuggerVLogRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64770)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-64774"></a>

## FRewindDebuggerVLogRuntimeModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Private/RewindDebuggerVLogRuntimeModule.h, строка 18 · prototype

```
void FRewindDebuggerVLogRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64771)

<a id="sym-64775"></a>

## UE::RewindDebugger::FLogCategoryVerbosity::GetVerbosity

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Public/RewindDebuggerVLogRuntimeTypes.h, строка 29 · function

```
ELogVerbosity::Type UE::RewindDebugger::FLogCategoryVerbosity::GetVerbosity() const
```

AST · строки 29–32

```
31 Возвращает static_cast<ELogVerbosity::Type>(Verbosity)
```

<a id="sym-64776"></a>

## UE::RewindDebugger::FVLogExtensionSessionData::NotifyDataUpdated

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/Public/RewindDebuggerVLogRuntimeTypes.h, строка 117 · function

```
void UE::RewindDebugger::FVLogExtensionSessionData::NotifyDataUpdated()
```

AST · строки 117–121

```
119 Записывает в bPendingRefresh значение false
120 Вызывает OnDataUpdated.ExecuteIfBound()
```

<a id="sym-64777"></a>

## FGenePoolAssetTypeActions::GetSupportedClass

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetActions.cpp, строка 7 · function

```
UClass * FGenePoolAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UGenePoolAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает UGenePoolAsset::StaticClass()
```

<a id="sym-64778"></a>

## FGenePoolAssetTypeActions::GetName

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetActions.cpp, строка 12 · function

```
FText FGenePoolAssetTypeActions::GetName() const
```

Возвращает результат INVTEXT с аргументами "Gene Pool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает INVTEXT("Gene Pool")
```

<a id="sym-64779"></a>

## FGenePoolAssetTypeActions::GetTypeColor

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetActions.cpp, строка 17 · function

```
FColor FGenePoolAssetTypeActions::GetTypeColor() const
```

AST · строки 17–20

```
19 Возвращает FColor::Cyan
```

<a id="sym-64780"></a>

## FGenePoolAssetTypeActions::GetCategories

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetActions.cpp, строка 22 · function

```
uint32 FGenePoolAssetTypeActions::GetCategories()
```

AST · строки 22–25

```
24 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-64781"></a>

## UGenePoolAssetFactory::UGenePoolAssetFactory

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetFactory.cpp, строка 7 · function

```
UGenePoolAssetFactory::UGenePoolAssetFactory()
```

AST · строки 7–12

```
9 Записывает в SupportedClass значение UGenePoolAsset::StaticClass()
10 Записывает в bCreateNew значение true
```

<a id="sym-64782"></a>

## UGenePoolAssetFactory::FactoryCreateNew

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetFactory.cpp, строка 14 · function

```
UObject * UGenePoolAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 14–17

```
16 Возвращает NewObject<UGenePoolAsset>(InParent, Class, Name, Flags, Context)
```

<a id="sym-64783"></a>

## UGenePoolAssetImportFactory::UGenePoolAssetImportFactory

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetImportFactory.cpp, строка 8 · function

```
UGenePoolAssetImportFactory::UGenePoolAssetImportFactory()
```

AST · строки 8–15

```
10 Записывает в bCreateNew значение false
11 Записывает в SupportedClass значение UGenePoolAsset::StaticClass()
13 Записывает в bEditorImport значение true
14 Вызывает Formats.Add(TEXT("gp;GenePool file"))
```

<a id="sym-64784"></a>

## UGenePoolAssetImportFactory::FactoryCreateFile

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetImportFactory.cpp, строка 18 · function

```
UObject * UGenePoolAssetImportFactory::FactoryCreateFile(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 18–31

```
20 Если (bOutOperationCanceled)
22   Возвращает nullptr
25 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, TEXT("gp"))
26 Объявляет — UGenePoolAsset* GPAsset = NewObject<UGenePoolAsset>(InParent, Class, Name, Flags);
27 Объявляет — auto GenePoolPtr = MakeShared<FGenePool>(Filename);
28 Вызывает GPAsset->SetGenePoolPtr(GenePoolPtr)
29 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, GPAsset)
30 Возвращает GPAsset
```

<a id="sym-64785"></a>

## UGenePoolAssetImportFactory::FactoryCanImport

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GenePoolAssetImportFactory.cpp, строка 33 · function

```
bool UGenePoolAssetImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 33–43

```
35 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
37 Если (Extension == TEXT("gp"))
39   Возвращает true
42 Возвращает false
```

<a id="sym-64786"></a>

## FGeneSplicerEditorModule::StartupModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GeneSplicerEditor.cpp, строка 7 · function

```
void FGeneSplicerEditorModule::StartupModule()
```

AST · строки 7–11

```
9 Записывает в GenePoolAssetTypeActions значение MakeShared<FGenePoolAssetTypeActions>()
10 Вызывает FAssetToolsModule::GetModule().Get().RegisterAssetTypeActions(GenePoolAssetTypeActions.ToSharedRef())
```

<a id="sym-64787"></a>

## FGeneSplicerEditorModule::ShutdownModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/GeneSplicerEditor.cpp, строка 13 · function

```
void FGeneSplicerEditorModule::ShutdownModule()
```

AST · строки 13–17

```
15 Если (!FModuleManager::Get().IsModuleLoaded("AssetTools"))
15   Завершает вызов без значения
16 Вызывает FAssetToolsModule::GetModule().Get().UnregisterAssetTypeActions(GenePoolAssetTypeActions.ToSharedRef())
```

<a id="sym-64788"></a>

## FRegionAffiliationAssetTypeActions::GetSupportedClass

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/RegionAffiliationAssetActions.cpp, строка 7 · function

```
UClass * FRegionAffiliationAssetTypeActions::GetSupportedClass() const
```

Возвращает результат URegionAffiliationAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает URegionAffiliationAsset::StaticClass()
```

<a id="sym-64789"></a>

## FRegionAffiliationAssetTypeActions::GetName

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/RegionAffiliationAssetActions.cpp, строка 12 · function

```
FText FRegionAffiliationAssetTypeActions::GetName() const
```

Возвращает результат INVTEXT с аргументами "Region Affiliation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает INVTEXT("Region Affiliation")
```

<a id="sym-64790"></a>

## FRegionAffiliationAssetTypeActions::GetTypeColor

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/RegionAffiliationAssetActions.cpp, строка 17 · function

```
FColor FRegionAffiliationAssetTypeActions::GetTypeColor() const
```

AST · строки 17–20

```
19 Возвращает FColor::Cyan
```

<a id="sym-64791"></a>

## FRegionAffiliationAssetTypeActions::GetCategories

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/RegionAffiliationAssetActions.cpp, строка 22 · function

```
uint32 FRegionAffiliationAssetTypeActions::GetCategories()
```

AST · строки 22–25

```
24 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-64792"></a>

## URegionAffiliationAssetImportFactory::URegionAffiliationAssetImportFactory

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/RegionAffiliationAssetImportFactory.cpp, строка 8 · function

```
URegionAffiliationAssetImportFactory::URegionAffiliationAssetImportFactory()
```

AST · строки 8–15

```
10 Записывает в bCreateNew значение false
11 Записывает в SupportedClass значение URegionAffiliationAsset::StaticClass()
13 Записывает в bEditorImport значение true
14 Вызывает Formats.Add(TEXT("raf;RegionAffiliation file"))
```

<a id="sym-64793"></a>

## URegionAffiliationAssetImportFactory::FactoryCreateFile

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/RegionAffiliationAssetImportFactory.cpp, строка 17 · function

```
UObject * URegionAffiliationAssetImportFactory::FactoryCreateFile(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 17–29

```
19 Если (bOutOperationCanceled)
21   Возвращает nullptr
23 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, TEXT("gp"))
24 Объявляет — URegionAffiliationAsset* RAFAsset = NewObject<URegionAffiliationAsset>(InParent, Class, Name, Flags);
25 Объявляет — auto RegionAffiliationReaderPtr = MakeShared<FRegionAffiliationReader>(Filename);
26 Вызывает RAFAsset->SetRegionAffiliationPtr(RegionAffiliationReaderPtr)
27 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, RAFAsset)
28 Возвращает RAFAsset
```

<a id="sym-64794"></a>

## URegionAffiliationAssetImportFactory::FactoryCanImport

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Private/RegionAffiliationAssetImportFactory.cpp, строка 31 · function

```
bool URegionAffiliationAssetImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 31–41

```
33 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
35 Если (Extension == TEXT("raf"))
37   Возвращает true
40 Возвращает false
```

<a id="sym-64795"></a>

## FGenePoolAssetTypeActions::GetSupportedClass

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetActions.h, строка 11 · prototype

```
UClass * FGenePoolAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64777)

<a id="sym-64796"></a>

## FGenePoolAssetTypeActions::GetName

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetActions.h, строка 12 · prototype

```
FText FGenePoolAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64778)

<a id="sym-64797"></a>

## FGenePoolAssetTypeActions::GetTypeColor

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetActions.h, строка 13 · prototype

```
FColor FGenePoolAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64779)

<a id="sym-64798"></a>

## FGenePoolAssetTypeActions::GetCategories

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetActions.h, строка 14 · prototype

```
uint32 FGenePoolAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0065.md#sym-64780)

<a id="sym-64799"></a>

## UGenePoolAssetFactory::UGenePoolAssetFactory

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetFactory.h, строка 17 · prototype

```
UGenePoolAssetFactory::UGenePoolAssetFactory()
```

[Разбор связанной реализации](symbols-0065.md#sym-64781)

<a id="sym-64800"></a>

## UGenePoolAssetFactory::FactoryCreateNew

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetFactory.h, строка 18 · prototype

```
UObject * UGenePoolAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0065.md#sym-64782)

<a id="sym-64801"></a>

## UGenePoolAssetImportFactory::UGenePoolAssetImportFactory

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetImportFactory.h, строка 16 · prototype

```
UGenePoolAssetImportFactory::UGenePoolAssetImportFactory()
```

[Разбор связанной реализации](symbols-0065.md#sym-64783)

<a id="sym-64802"></a>

## UGenePoolAssetImportFactory::FactoryCreateFile

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetImportFactory.h, строка 18 · prototype

```
UObject * UGenePoolAssetImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0065.md#sym-64784)

Комментарий исходника

```
UFactory interface
```

<a id="sym-64803"></a>

## UGenePoolAssetImportFactory::FactoryCanImport

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetImportFactory.h, строка 19 · prototype

```
bool UGenePoolAssetImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0065.md#sym-64785)

<a id="sym-64804"></a>

## UGenePoolAssetImportFactory::CleanUp

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GenePoolAssetImportFactory.h, строка 20 · function

```
void UGenePoolAssetImportFactory::CleanUp()
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-64805"></a>

## FGeneSplicerEditorModule::StartupModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GeneSplicerEditor.h, строка 14 · prototype

```
void FGeneSplicerEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64786)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-64806"></a>

## FGeneSplicerEditorModule::ShutdownModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/GeneSplicerEditor.h, строка 15 · prototype

```
void FGeneSplicerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0065.md#sym-64787)

<a id="sym-64807"></a>

## FRegionAffiliationAssetTypeActions::GetSupportedClass

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetActions.h, строка 12 · prototype

```
UClass * FRegionAffiliationAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64788)

<a id="sym-64808"></a>

## FRegionAffiliationAssetTypeActions::GetName

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetActions.h, строка 13 · prototype

```
FText FRegionAffiliationAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64789)

<a id="sym-64809"></a>

## FRegionAffiliationAssetTypeActions::GetTypeColor

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetActions.h, строка 14 · prototype

```
FColor FRegionAffiliationAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0065.md#sym-64790)

<a id="sym-64810"></a>

## FRegionAffiliationAssetTypeActions::GetCategories

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetActions.h, строка 15 · prototype

```
uint32 FRegionAffiliationAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0065.md#sym-64791)

<a id="sym-64811"></a>

## URegionAffiliationAssetImportFactory::URegionAffiliationAssetImportFactory

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetImportFactory.h, строка 16 · prototype

```
URegionAffiliationAssetImportFactory::URegionAffiliationAssetImportFactory()
```

[Разбор связанной реализации](symbols-0065.md#sym-64792)

<a id="sym-64812"></a>

## URegionAffiliationAssetImportFactory::FactoryCreateFile

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetImportFactory.h, строка 18 · prototype

```
UObject * URegionAffiliationAssetImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0065.md#sym-64793)

Комментарий исходника

```
UFactory interface
```

<a id="sym-64813"></a>

## URegionAffiliationAssetImportFactory::FactoryCanImport

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetImportFactory.h, строка 19 · prototype

```
bool URegionAffiliationAssetImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0065.md#sym-64794)

<a id="sym-64814"></a>

## URegionAffiliationAssetImportFactory::CleanUp

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/Public/RegionAffiliationAssetImportFactory.h, строка 20 · function

```
void URegionAffiliationAssetImportFactory::CleanUp()
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-64815"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/GeneSplicerLib.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogGeneSplicerLib)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-64816"></a>

## FGeneSplicerLib::StartupModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/GeneSplicerLib.cpp, строка 14 · function

```
void FGeneSplicerLib::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-64817"></a>

## FGeneSplicerLib::ShutdownModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/GeneSplicerLib.cpp, строка 18 · function

```
void FGeneSplicerLib::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-64818"></a>

## gs4::GeneSplicer::GeneSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 11 · function

```
gs4::GeneSplicer::GeneSplicer(CalculationType calculationType,MemoryResource * memRes)
```

AST · строки 11–24

```
12 Выбор ветви — switch (calculationType)
13   Ветка CalculationType::SSE
14     Записывает в pImpl значение ScopedPtr<Impl, FactoryDestroy<Impl>>(Impl::create<CalculationType::SSE>(memRes))
15     Выходит из ближайшего цикла или switch — break;
16   Ветка CalculationType::AVX
17     Записывает в pImpl значение ScopedPtr<Impl, FactoryDestroy<Impl>>(Impl::create<CalculationType::AVX>(memRes))
18     Выходит из ближайшего цикла или switch — break;
19   Ветка CalculationType::Scalar
20   Ветка default
21     Записывает в pImpl значение ScopedPtr<Impl, FactoryDestroy<Impl>>(Impl::create<CalculationType::Scalar>(memRes))
22     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-64819"></a>

## gs4::GeneSplicer::~GeneSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 26 · prototype

```
gs4::GeneSplicer::~GeneSplicer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-64820"></a>

## gs4::GeneSplicer::GeneSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 28 · prototype

```
gs4::GeneSplicer::GeneSplicer(GeneSplicer && rhs)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-64821"></a>

## gs4::GeneSplicer::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 29 · prototype

```
GeneSplicer & gs4::GeneSplicer::operator =(GeneSplicer && rhs)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-64822"></a>

## gs4::GeneSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 31 · function

```
void gs4::GeneSplicer::splice(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Передаёт управление pImpl->splice с аргументами *spliceData, output. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает pImpl->splice(*spliceData, output)
```

<a id="sym-64823"></a>

## gs4::GeneSplicer::spliceNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 35 · function

```
void gs4::GeneSplicer::spliceNeutralMeshes(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Передаёт управление pImpl->spliceNeutralMeshes с аргументами *spliceData, output. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает pImpl->spliceNeutralMeshes(*spliceData, output)
```

<a id="sym-64824"></a>

## gs4::GeneSplicer::spliceBlendShapes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 39 · function

```
void gs4::GeneSplicer::spliceBlendShapes(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Передаёт управление pImpl->spliceBlendShapes с аргументами *spliceData, output. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает pImpl->spliceBlendShapes(*spliceData, output)
```

<a id="sym-64825"></a>

## gs4::GeneSplicer::spliceNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 43 · function

```
void gs4::GeneSplicer::spliceNeutralJoints(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Передаёт управление pImpl->spliceNeutralJoints с аргументами *spliceData, output. Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
44 Вызывает pImpl->spliceNeutralJoints(*spliceData, output)
```

<a id="sym-64826"></a>

## gs4::GeneSplicer::spliceJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 47 · function

```
void gs4::GeneSplicer::spliceJointBehavior(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Передаёт управление pImpl->spliceJointBehavior с аргументами *spliceData, output. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает pImpl->spliceJointBehavior(*spliceData, output)
```

<a id="sym-64827"></a>

## gs4::GeneSplicer::spliceSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicer.cpp, строка 51 · function

```
void gs4::GeneSplicer::spliceSkinWeights(const SpliceData * spliceData,GeneSplicerDNAReader * output)
```

Передаёт управление pImpl->spliceSkinWeights с аргументами *spliceData, output. Сам вызов записан как отдельная инструкция.

AST · строки 51–53

```
52 Вызывает pImpl->spliceSkinWeights(*spliceData, output)
```

<a id="sym-64828"></a>

## gs4::GeneSplicerDNAReader::~GeneSplicerDNAReader

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 29 · prototype

```
gs4::GeneSplicerDNAReader::~GeneSplicerDNAReader()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-64829"></a>

## gs4::GeneSplicerDNAReader::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 31 · function

```
GeneSplicerDNAReader * gs4::GeneSplicerDNAReader::create(const Reader * reader,MemoryResource * memRes)
```

AST · строки 31–36

```
32 Объявляет — PolyAllocator<GeneSplicerDNAReaderImpl> alloc{memRes};
33 Объявляет — auto instance = alloc.newObject(memRes);
34 Вызывает instance->setFrom(reader, DataLayer::All, UnknownLayerPolicy::Preserve, memRes)
35 Возвращает instance
```

<a id="sym-64830"></a>

## gs4::GeneSplicerDNAReader::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 38 · function

```
void gs4::GeneSplicerDNAReader::destroy(GeneSplicerDNAReader * instance)
```

AST · строки 38–43

```
40 Объявляет — auto reader = static_cast<GeneSplicerDNAReaderImpl*>(instance);
41 Объявляет — PolyAllocator<GeneSplicerDNAReaderImpl> alloc{reader->getMemoryResource()};
42 Вызывает alloc.deleteObject(reader)
```

<a id="sym-64831"></a>

## gs4::GeneSplicerDNAReaderImpl::GeneSplicerDNAReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 45 · function

```
gs4::GeneSplicerDNAReaderImpl::GeneSplicerDNAReaderImpl(MemoryResource * memRes_)
```

AST · строки 45–49

```
45 Инициализирует — : BaseImpl{memRes_}, ReaderImpl{memRes_}, WriterImpl{memRes_}
48 Пустое тело функции.
```

<a id="sym-64832"></a>

## gs4::GeneSplicerDNAReaderImpl::setJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 51 · function

```
void gs4::GeneSplicerDNAReaderImpl::setJointGroups(Vector<RawJointGroup> && jointGroups)
```

AST · строки 51–53

```
52 Записывает в dna.behavior.joints.jointGroups значение std::move(jointGroups)
```

<a id="sym-64833"></a>

## gs4::GeneSplicerDNAReaderImpl::setVertexPositions

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 55 · function

```
void gs4::GeneSplicerDNAReaderImpl::setVertexPositions(std::uint16_t meshIndex,RawVector3Vector && positions)
```

AST · строки 55–58

```
56 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
57 Записывает в dna.geometry.meshes[meshIndex].positions значение std::move(positions)
```

<a id="sym-64834"></a>

## gs4::GeneSplicerDNAReaderImpl::setVertexNormals

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 60 · function

```
void gs4::GeneSplicerDNAReaderImpl::setVertexNormals(std::uint16_t meshIndex,RawVector3Vector && normals)
```

AST · строки 60–63

```
61 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
62 Записывает в dna.geometry.meshes[meshIndex].normals значение std::move(normals)
```

<a id="sym-64835"></a>

## gs4::GeneSplicerDNAReaderImpl::setNeutralJointTranslations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 65 · function

```
void gs4::GeneSplicerDNAReaderImpl::setNeutralJointTranslations(RawVector3Vector && translations)
```

AST · строки 65–67

```
66 Записывает в dna.definition.neutralJointTranslations значение std::move(translations)
```

<a id="sym-64836"></a>

## gs4::GeneSplicerDNAReaderImpl::setNeutralJointRotations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 69 · function

```
void gs4::GeneSplicerDNAReaderImpl::setNeutralJointRotations(RawVector3Vector && rotations)
```

AST · строки 69–71

```
70 Записывает в dna.definition.neutralJointRotations значение std::move(rotations)
```

<a id="sym-64837"></a>

## gs4::GeneSplicerDNAReaderImpl::setSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 73 · function

```
void gs4::GeneSplicerDNAReaderImpl::setSkinWeights(std::uint16_t meshIndex,Vector<RawVertexSkinWeights> && rawSkinWeights)
```

AST · строки 73–76

```
74 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
75 Записывает в dna.geometry.meshes[meshIndex].skinWeights значение std::move(rawSkinWeights)
```

<a id="sym-64838"></a>

## gs4::GeneSplicerDNAReaderImpl::setBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 78 · function

```
void gs4::GeneSplicerDNAReaderImpl::setBlendShapeTargets(std::uint16_t meshIndex,Vector<RawBlendShapeTarget> && blendShapeTargets)
```

AST · строки 78–81

```
79 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
80 Записывает в dna.geometry.meshes[meshIndex].blendShapeTargets значение std::move(blendShapeTargets)
```

<a id="sym-64839"></a>

## gs4::GeneSplicerDNAReaderImpl::unload

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.cpp, строка 83 · function

```
void gs4::GeneSplicerDNAReaderImpl::unload(DataLayer layer)
```

AST · строки 83–108

```
84 Если ((layer == DataLayer::All) || (layer == DataLayer::Descriptor))
85   Записывает в dna значение DNA{dna.layers.unknownPolicy, dna.layers.upgradePolicy, memRes}
86 Иначе
86   Если (layer == DataLayer::TwistSwingBehavior)
87     Вызывает dna.unloadTwistSwingBehavior()
88   Иначе
88     Если (layer == DataLayer::RBFBehavior)
89       Вызывает dna.unloadRBFBehavior()
90     Иначе
90       Если (layer == DataLayer::JointBehaviorMetadata)
91         Вызывает dna.unloadJointBehaviorMetadata()
92       Иначе
92         Если (layer == DataLayer::MachineLearnedBehavior)
93           Вызывает dna.unloadMachineLearnedBehavior()
94         Иначе
94           Если ((layer == DataLayer::Geometry) || (layer == DataLayer::GeometryWithoutBlendShapes))
95             Вызывает dna.unloadGeometry()
96           Иначе
96             Если (layer == DataLayer::Behavior)
97               Вызывает dna.unloadRBFBehavior()
98               Вызывает dna.unloadBehavior()
99             Иначе
99               Если (layer == DataLayer::Definition)
100                 Вызывает dna.unloadJointBehaviorMetadata()
101                 Вызывает dna.unloadTwistSwingBehavior()
102                 Вызывает dna.unloadRBFBehavior()
103                 Вызывает dna.unloadMachineLearnedBehavior()
104                 Вызывает dna.unloadGeometry()
105                 Вызывает dna.unloadBehavior()
106                 Вызывает dna.unloadDefinition()
```

<a id="sym-64840"></a>

## gs4::GeneSplicerDNAReaderImpl::GeneSplicerDNAReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 24 · prototype

```
gs4::GeneSplicerDNAReaderImpl::GeneSplicerDNAReaderImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0065.md#sym-64831)

<a id="sym-64841"></a>

## gs4::GeneSplicerDNAReaderImpl::unload

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 27 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::unload(DataLayer layer)
```

[Разбор связанной реализации](symbols-0065.md#sym-64839)

Комментарий исходника

```
Reader methods
```

<a id="sym-64842"></a>

## gs4::GeneSplicerDNAReaderImpl::setJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 30 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::setJointGroups(Vector<RawJointGroup> && jointGroups)
```

[Разбор связанной реализации](symbols-0065.md#sym-64832)

Комментарий исходника

```
GSWriter methods
```

<a id="sym-64843"></a>

## gs4::GeneSplicerDNAReaderImpl::setVertexPositions

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 33 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::setVertexPositions(std::uint16_t meshIndex,RawVector3Vector && positions)
```

[Разбор связанной реализации](symbols-0065.md#sym-64833)

<a id="sym-64844"></a>

## gs4::GeneSplicerDNAReaderImpl::setVertexNormals

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 36 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::setVertexNormals(std::uint16_t meshIndex,RawVector3Vector && normals)
```

[Разбор связанной реализации](symbols-0065.md#sym-64834)

<a id="sym-64845"></a>

## gs4::GeneSplicerDNAReaderImpl::setNeutralJointTranslations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 39 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::setNeutralJointTranslations(RawVector3Vector && translations)
```

[Разбор связанной реализации](symbols-0065.md#sym-64835)

<a id="sym-64846"></a>

## gs4::GeneSplicerDNAReaderImpl::setNeutralJointRotations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 42 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::setNeutralJointRotations(RawVector3Vector && rotations)
```

[Разбор связанной реализации](symbols-0065.md#sym-64836)

<a id="sym-64847"></a>

## gs4::GeneSplicerDNAReaderImpl::setSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 44 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::setSkinWeights(std::uint16_t meshIndex,Vector<RawVertexSkinWeights> && rawSkinWeights)
```

[Разбор связанной реализации](symbols-0065.md#sym-64837)

<a id="sym-64848"></a>

## gs4::GeneSplicerDNAReaderImpl::setBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerDNAReaderImpl.h, строка 45 · prototype

```
void gs4::GeneSplicerDNAReaderImpl::setBlendShapeTargets(std::uint16_t meshIndex,Vector<RawBlendShapeTarget> && blendShapeTargets)
```

[Разбор связанной реализации](symbols-0065.md#sym-64838)

<a id="sym-64849"></a>

## gs4::GeneSplicer::Impl::Impl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 12 · function

```
gs4::GeneSplicer::Impl::Impl(SplicerPtr neutralJointSplicer_,SplicerPtr jointBehaviorSplicer_,SplicerPtr blendShapeSplicer_,SplicerPtr neutralMeshSplicer_,SplicerPtr skinWeightSplicer_,MemoryResource * memRes_)
```

Границы Ctags · строки 12–24

```
23 Пустое тело функции.
```

<a id="sym-64850"></a>

## gs4::GeneSplicer::Impl::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 26 · function

```
void gs4::GeneSplicer::Impl::destroy(GeneSplicer::Impl * instance)
```

Границы Ctags · строки 26–29

```
27 Объявляет — PolyAllocator<GeneSplicer::Impl> alloc{instance->memRes};
28 Вызывает alloc.deleteObject(instance)
```

<a id="sym-64851"></a>

## gs4::GeneSplicer::Impl::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 31 · function

```
void gs4::GeneSplicer::Impl::splice(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

Границы Ctags · строки 31–37

```
32 Вызывает spliceNeutralMeshes(spliceData, output)
33 Вызывает spliceBlendShapes(spliceData, output)
34 Вызывает spliceNeutralJoints(spliceData, output)
35 Вызывает spliceJointBehavior(spliceData, output)
36 Вызывает spliceSkinWeights(spliceData, output)
```

<a id="sym-64852"></a>

## gs4::GeneSplicer::Impl::spliceNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 39 · function

```
void gs4::GeneSplicer::Impl::spliceNeutralMeshes(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

Границы Ctags · строки 39–41

```
40 Вызывает neutralMeshSplicer.get()->splice(PImplExtractor<SpliceData>::get(spliceData), output)
```

<a id="sym-64853"></a>

## gs4::GeneSplicer::Impl::spliceBlendShapes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 43 · function

```
void gs4::GeneSplicer::Impl::spliceBlendShapes(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

Границы Ctags · строки 43–45

```
44 Вызывает blendShapeSplicer.get()->splice(PImplExtractor<SpliceData>::get(spliceData), output)
```

<a id="sym-64854"></a>

## gs4::GeneSplicer::Impl::spliceNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 47 · function

```
void gs4::GeneSplicer::Impl::spliceNeutralJoints(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

Границы Ctags · строки 47–49

```
48 Вызывает neutralJointSplicer.get()->splice(PImplExtractor<SpliceData>::get(spliceData), output)
```

<a id="sym-64855"></a>

## gs4::GeneSplicer::Impl::spliceJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 51 · function

```
void gs4::GeneSplicer::Impl::spliceJointBehavior(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

Границы Ctags · строки 51–53

```
52 Вызывает jointBehaviorSplicer.get()->splice(PImplExtractor<SpliceData>::get(spliceData), output)
```

<a id="sym-64856"></a>

## gs4::GeneSplicer::Impl::spliceSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.cpp, строка 55 · function

```
void gs4::GeneSplicer::Impl::spliceSkinWeights(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

Границы Ctags · строки 55–57

```
56 Вызывает skinWeightSplicer.get()->splice(PImplExtractor<SpliceData>::get(spliceData), output)
```

<a id="sym-64857"></a>

## gs4::GeneSplicer::Impl::Impl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 24 · prototype

```
gs4::GeneSplicer::Impl::Impl(SplicerPtr neutralJointSplicer_,SplicerPtr jointBehaviorSplicer_,SplicerPtr blendShapeSplicer_,SplicerPtr neutralMeshSplicer_,SplicerPtr skinWeightSplicer_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0065.md#sym-64849)

<a id="sym-64858"></a>

## gs4::GeneSplicer::Impl::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 32 · function

```
Impl * gs4::GeneSplicer::Impl::create(MemoryResource * memRes)
```

AST · строки 32–45

```
33 Объявляет — PolyAllocator<GeneSplicer::Impl> alloc{memRes};
34 Объявляет — SplicerPtr neutralJointSplicer = pma::UniqueInstance<NeutralJointSplicer<CT>, Splicer>::with(memRes).create(memRes);
35 Объявляет — SplicerPtr jointBehaviorSplicer = pma::UniqueInstance<JointBehaviorSplicer<CT>, Splicer>::with(memRes).create(memRes);
36 Объявляет — SplicerPtr blendShapeSplicer = pma::UniqueInstance<BlendShapeSplicer<CT>, Splicer>::with(memRes).create(memRes);
37 Объявляет — SplicerPtr neutralMeshSplicer = pma::UniqueInstance<NeutralMeshSplicer<CT>, Splicer>::with(memRes).create(memRes);
38 Объявляет — SplicerPtr skinWeightSplicer = pma::UniqueInstance<SkinWeightSplicer<CT>, Splicer>::with(memRes).create(memRes);
39 Возвращает alloc.newObject(std::move(neutralJointSplicer), std::move(jointBehaviorSplicer), std::move(blendShapeSplicer), std::move(neutralMeshSplicer), std::move(skinWeightSplicer), memRes)
```

<a id="sym-64859"></a>

## gs4::GeneSplicer::Impl::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 47 · prototype

```
void gs4::GeneSplicer::Impl::destroy(Impl * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-64860"></a>

## gs4::GeneSplicer::Impl::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 48 · prototype

```
void gs4::GeneSplicer::Impl::splice(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0065.md#sym-64851)

<a id="sym-64861"></a>

## gs4::GeneSplicer::Impl::spliceNeutralJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 49 · prototype

```
void gs4::GeneSplicer::Impl::spliceNeutralJoints(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0065.md#sym-64854)

<a id="sym-64862"></a>

## gs4::GeneSplicer::Impl::spliceNeutralMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 50 · prototype

```
void gs4::GeneSplicer::Impl::spliceNeutralMeshes(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0065.md#sym-64852)

<a id="sym-64863"></a>

## gs4::GeneSplicer::Impl::spliceBlendShapes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 51 · prototype

```
void gs4::GeneSplicer::Impl::spliceBlendShapes(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0065.md#sym-64853)

<a id="sym-64864"></a>

## gs4::GeneSplicer::Impl::spliceJointBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 52 · prototype

```
void gs4::GeneSplicer::Impl::spliceJointBehavior(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0065.md#sym-64855)

<a id="sym-64865"></a>

## gs4::GeneSplicer::Impl::spliceSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/GeneSplicerImpl.h, строка 53 · prototype

```
void gs4::GeneSplicer::Impl::spliceSkinWeights(const SpliceData & spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0065.md#sym-64856)

<a id="sym-64866"></a>

## gs4::Splicer::~Splicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/Splicer.cpp, строка 7 · prototype

```
gs4::Splicer::~Splicer()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-64867"></a>

## gs4::Splicer::Splicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/Splicer.cpp, строка 9 · function

```
gs4::Splicer::Splicer(MemoryResource * memRes_)
```

AST · строки 9–11

```
9 Инициализирует — : memRes{memRes_}
10 Пустое тело функции.
```

<a id="sym-64868"></a>

## gs4::Splicer::Splicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/Splicer.h, строка 19 · prototype

```
gs4::Splicer::Splicer(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0065.md#sym-64867)

<a id="sym-64869"></a>

## gs4::Splicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/Splicer.h, строка 20 · prototype

```
void gs4::Splicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-64870"></a>

## gs4::Splicer::~Splicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/Splicer.h, строка 21 · prototype

```
gs4::Splicer::~Splicer()
```

[Разбор связанной реализации](symbols-0065.md#sym-64866)

<a id="sym-64871"></a>

## gs4::__anon133b7ed60111::constructBlendShapeTargetsWithPadding

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.cpp, строка 35 · function

```
Vector<RawBlendShapeTarget> gs4::__anon133b7ed60111::constructBlendShapeTargetsWithPadding(ConstArrayView<RawBlendShapeTarget> sourceBlendShapeTargets,MemoryResource * memRes)
```

AST · строки 35–50

```
38 Объявляет — auto bsCount = static_cast<std::uint16_t>(sourceBlendShapeTargets.size());
39 Объявляет — Vector<RawBlendShapeTarget> resultingBlendShapeTargets{memRes};
40 Вызывает resultingBlendShapeTargets.reserve(bsCount)
42 Перебор — for (const auto& blendShapeTarget : sourceBlendShapeTargets)
43   Объявляет — RawBlendShapeTarget paddedBlendShape{memRes};
44   Записывает в paddedBlendShape.blendShapeChannelIndex значение blendShapeTarget.blendShapeChannelIndex
45   Записывает в paddedBlendShape.deltas значение constructWithPadding(blendShapeTarget.deltas, memRes, 4)
46   Вызывает paddedBlendShape.vertexIndices.assign(blendShapeTarget.vertexIndices.begin(), blendShapeTarget.vertexIndices.end())
47   Вызывает resultingBlendShapeTargets.push_back(std::move(paddedBlendShape))
49 Возвращает resultingBlendShapeTargets
```

<a id="sym-64872"></a>

## gs4::__anon133b7ed60111::FilteredIterator::FilteredIterator

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.cpp, строка 54 · function

```
gs4::__anon133b7ed60111::FilteredIterator::FilteredIterator(ConstArrayView<std::uint16_t> blockDnaIndices_,ConstArrayView<std::uint16_t> dnaFilter_)
```

AST · строки 54–58

```
54 Инициализирует — : blockDnaIndices{blockDnaIndices_}, dnaFilter{dnaFilter_}
57 Вызывает advance()
```

<a id="sym-64873"></a>

## gs4::__anon133b7ed60111::FilteredIterator::advance

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.cpp, строка 60 · function

```
void gs4::__anon133b7ed60111::FilteredIterator::advance()
```

AST · строки 60–70

```
61 Цикл с условием — while (i < blockDnaIndices.size() && j < dnaFilter.size())
62   Если (blockDnaIndices[i] < dnaFilter[j])
63     Операция — i++
64   Иначе
64     Если (dnaFilter[j] < blockDnaIndices[i])
65       Операция — j++
66     Иначе
67       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-64874"></a>

## gs4::__anon133b7ed60111::FilteredIterator::getIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.cpp, строка 72 · function

```
std::uint16_t gs4::__anon133b7ed60111::FilteredIterator::getIndex()
```

AST · строки 72–74

```
73 Возвращает i
```

<a id="sym-64875"></a>

## gs4::__anon133b7ed60111::FilteredIterator::consumeIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.cpp, строка 76 · function

```
std::uint16_t gs4::__anon133b7ed60111::FilteredIterator::consumeIndex()
```

AST · строки 76–78

```
77 Возвращает i++
```

<a id="sym-64876"></a>

## gs4::BlendShapeSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.cpp, строка 90 · function

```
void gs4::BlendShapeSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output_)
```

AST · строки 90–181

```
91 Объявляет — auto output = static_cast<GeneSplicerDNAReaderImpl*>(output_);
92 Объявляет — auto outputMemRes = output->getMemoryResource();
94 Объявляет — const auto& baseArch = spliceData->getBaseArchetype();
95 Объявляет — auto baseArchBlendShapes = baseArch.getBlendShapeTargets();
97 Объявляет — auto blendShapePredicate = [](const RawGenes& baseArchetype, const PoolSpliceParamsImpl* pool, std::uint16_t meshIndex) { return pool->getGenePool()->getBlendShapeTargetCount(meshIndex) == baseArchetype.getBlendShapeTargets()[meshIndex].size(); };
100 Объявляет — auto poolsToSplicePerMesh = filterPoolSpliceParamsPerMesh(spliceData, blendShapePredicate, outputMemRes);
102 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < poolsToSplicePerMesh.rowCount(); meshIdx++)
103   Объявляет — Vector<RawBlendShapeTarget> resultingBlendShapeTargets = constructBlendShapeTargetsWithPadding(baseArchBlendShapes[meshIdx], outputMemRes);
106   Объявляет — auto poolParams = poolsToSplicePerMesh[meshIdx];
108   Цикл — for (std::uint16_t bsIdx = 0u; bsIdx < resultingBlendShapeTargets.size(); bsIdx++)
109     Объявляет — auto& resultDeltas = resultingBlendShapeTargets[bsIdx].deltas;
110     Перебор — for (const auto& pool : poolParams)
111       Объявляет — const auto& deltas = pool->getGenePool()->getBlendShapeTargetDeltas();
113       Объявляет — const auto& vertexWeights = pool->getVertexWeightsData()[meshIdx];
114       Объявляет — auto dnaFilter = pool->getDNAIndices();
115       Объявляет — float scale = pool->getScale();
117       Операция — using TF128 = typename GetTF128<CT>::type;
118       Объявляет — const TF128 scale128(scale);
121       Объявляет — const std::size_t* bucketOffsetPtr = &deltas.bucketOffsets[meshIdx][bsIdx];
122       Объявляет — std::size_t bucketIndex = *bucketOffsetPtr;
123       Объявляет — const std::size_t endBucketIndex = *std::next(bucketOffsetPtr);
125       Цикл — for (; bucketIndex < endBucketIndex; bucketIndex++)
126         Объявляет — const std::uint32_t vertexIndex = deltas.bucketVertexIndices[bucketIndex];
128         Объявляет — const auto blocksOffset = deltas.bucketDNABlockOffsets[bucketIndex];
129         Объявляет — const auto blockCount = deltas.bucketDNABlockOffsets[bucketIndex + 1u] - blocksOffset;
130         Объявляет — ConstArrayView<std::uint16_t> dnaIndices{&deltas.dnaIndices[blocksOffset], blockCount};
131         Объявляет — ConstArrayView<XYZBlock<4>> dnaBlocks{&deltas.dnaBlocks[blocksOffset], blockCount};
134         Вызывает assert(vertexIndex % 4u == 0u)
135         Объявляет — float* destX = resultDeltas.xs.data() + vertexIndex;
136         Объявляет — float* destY = resultDeltas.ys.data() + vertexIndex;
137         Объявляет — float* destZ = resultDeltas.zs.data() + vertexIndex;
139         Объявляет — auto sumX = TF128::fromAlignedSource(destX);
140         Объявляет — auto sumY = TF128::fromAlignedSource(destY);
141         Объявляет — auto sumZ = TF128::fromAlignedSource(destZ);
143         Объявляет — auto weightBlock = vertexWeights[vertexIndex / 16];
145         Объявляет — const auto weightOffset = static_cast<std::uint16_t>(vertexIndex % 16);
146         Цикл — for (FilteredIterator iter{dnaIndices, dnaFilter}; iter.getIndex() < dnaIndices.size(); iter.advance())
147           Объявляет — const std::uint16_t i = iter.consumeIndex();
148           Объявляет — const std::uint16_t dnaIdx = dnaIndices[i];
149           Объявляет — const auto& dna = dnaBlocks[i];
150           Объявляет — const auto weight = scale128 * TF128::fromAlignedSource(weightBlock[dnaIdx].v + weightOffset);
151           Обновляет sumX операцией += с TF128::fromAlignedSource(dna.Xs) * weight
152           Обновляет sumY операцией += с TF128::fromAlignedSource(dna.Ys) * weight
153           Обновляет sumZ операцией += с TF128::fromAlignedSource(dna.Zs) * weight
156         Объявляет — auto weightSum = TF128{};
157         Перебор — for (const auto dnaIndex : dnaFilter)
158           Обновляет weightSum операцией += с scale128 * TF128::fromAlignedSource(weightBlock[dnaIndex].v + weightOffset)
161         Объявляет — const auto& arch = deltas.archBlocks[bucketIndex];
162         Обновляет sumX операцией -= с TF128::fromAlignedSource(arch.Xs) * weightSum
163         Обновляет sumY операцией -= с TF128::fromAlignedSource(arch.Ys) * weightSum
164         Обновляет sumZ операцией -= с TF128::fromAlignedSource(arch.Zs) * weightSum
165         Вызывает sumX.alignedStore(destX)
166         Вызывает sumY.alignedStore(destY)
167         Вызывает sumZ.alignedStore(destZ)
170     Объявляет — const auto& resultIndices = resultingBlendShapeTargets[bsIdx].vertexIndices;
171     Цикл — for (std::uint32_t i = 0u; i < resultIndices.size(); i++)
172       Объявляет — const auto index = resultIndices[i];
173       Записывает в resultDeltas.xs[i] значение resultDeltas.xs[index]
174       Записывает в resultDeltas.ys[i] значение resultDeltas.ys[index]
175       Записывает в resultDeltas.zs[i] значение resultDeltas.zs[index]
177     Вызывает resultDeltas.resize(resultIndices.size())
179   Вызывает output->setBlendShapeTargets(meshIdx, std::move(resultingBlendShapeTargets))
```

<a id="sym-64877"></a>

## gs4::BlendShapeSplicer::splice::__anon133b7ed60202

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.cpp, строка 97 · function

```
gs4::BlendShapeSplicer::splice::__anon133b7ed60202(const RawGenes& baseArchetype, const PoolSpliceParamsImpl* pool, std::uint16_t meshIndex)
```

Лямбда AST · строки 97–99

```
97 Захват лямбды — []
98 Возвращает pool->getGenePool()->getBlendShapeTargetCount(meshIndex) == baseArchetype.getBlendShapeTargets()[meshIndex].size()
```

<a id="sym-64878"></a>

## gs4::BlendShapeSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/blendshapesplicer/BlendShapeSplicer.h, строка 20 · prototype

```
void gs4::BlendShapeSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0065.md#sym-64876)

<a id="sym-64879"></a>

## gs4::BaseImpl::BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 12 · function

```
gs4::BaseImpl::BaseImpl(MemoryResource * memRes_)
```

AST · строки 12–15

```
12 Инициализирует — : memRes{memRes_}, dna{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes}
14 Пустое тело функции.
```

<a id="sym-64880"></a>

## gs4::BaseImpl::BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 17 · function

```
gs4::BaseImpl::BaseImpl(UnknownLayerPolicy unknownPolicy,UpgradeFormatPolicy upgradePolicy,MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : memRes{memRes_}, dna{unknownPolicy, upgradePolicy, memRes}
19 Пустое тело функции.
```

<a id="sym-64881"></a>

## gs4::BaseImpl::~BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 22 · prototype

```
gs4::BaseImpl::~BaseImpl()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-64882"></a>

## gs4::BaseImpl::BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 24 · prototype

```
gs4::BaseImpl::BaseImpl(const BaseImpl &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-64883"></a>

## gs4::BaseImpl::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 25 · prototype

```
BaseImpl & gs4::BaseImpl::operator =(const BaseImpl &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-64884"></a>

## gs4::BaseImpl::BaseImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 27 · prototype

```
gs4::BaseImpl::BaseImpl(BaseImpl && rhs)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-64885"></a>

## gs4::BaseImpl::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 28 · prototype

```
BaseImpl & gs4::BaseImpl::operator =(BaseImpl &&)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-64886"></a>

## gs4::BaseImpl::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/BaseImpl.h, строка 31 · function

```
MemoryResource * gs4::BaseImpl::getMemoryResource()
```

AST · строки 31–33

```
32 Возвращает memRes
```

<a id="sym-64887"></a>

## tdm::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 42 · function

```
void tdm::load(Archive & archive,tdm::rot_seq & value)
```

AST · строки 42–47

```
43 Вызывает archive.label("value")
44 Объявляет — std::uint32_t tmp = {};
45 Вызывает archive(tmp)
46 Записывает в value значение static_cast<tdm::rot_seq>(tmp)
```

<a id="sym-64888"></a>

## tdm::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 50 · function

```
void tdm::save(Archive & archive,tdm::rot_seq & value)
```

AST · строки 50–53

```
51 Вызывает archive.label("value")
52 Вызывает archive(static_cast<std::uint32_t>(value))
```

<a id="sym-64889"></a>

## tdm::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 61 · function

```
void tdm::load(Archive & archive,tdm::rot_sign & value)
```

AST · строки 61–75

```
62 Объявляет — std::uint32_t tmp = {};
64 Вызывает archive.label("x")
65 Вызывает archive(tmp)
66 Записывает в value.x значение static_cast<tdm::rot_dir>(tmp)
68 Вызывает archive.label("y")
69 Вызывает archive(tmp)
70 Записывает в value.y значение static_cast<tdm::rot_dir>(tmp)
72 Вызывает archive.label("z")
73 Вызывает archive(tmp)
74 Записывает в value.z значение static_cast<tdm::rot_dir>(tmp)
```

<a id="sym-64890"></a>

## tdm::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 78 · function

```
void tdm::save(Archive & archive,tdm::rot_sign & value)
```

AST · строки 78–87

```
79 Вызывает archive.label("x")
80 Вызывает archive(static_cast<std::uint32_t>(value.x))
82 Вызывает archive.label("y")
83 Вызывает archive(static_cast<std::uint32_t>(value.y))
85 Вызывает archive.label("z")
86 Вызывает archive(static_cast<std::uint32_t>(value.z))
```

<a id="sym-64891"></a>

## gs4::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 102 · function

```
void gs4::load(Archive & archive,FaceWindingOrder & value)
```

AST · строки 102–107

```
103 Вызывает archive.label("value")
104 Объявляет — std::uint8_t tmp = {};
105 Вызывает archive(tmp)
106 Записывает в value значение static_cast<FaceWindingOrder>(tmp)
```

<a id="sym-64892"></a>

## gs4::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 110 · function

```
void gs4::save(Archive & archive,FaceWindingOrder & value)
```

AST · строки 110–113

```
111 Вызывает archive.label("value")
112 Вызывает archive(static_cast<std::uint8_t>(value))
```

<a id="sym-64893"></a>

## gs4::Dispatcher::operator ()

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 122 · function

```
void gs4::Dispatcher::operator ()(Archive & archive,TSerializable & object,TVersion,bool transparent)
```

AST · строки 122–133

```
127 Объявляет — auto versionedObject = terse::versioned(object, terse::Version<Fallback>{});
128 Если (transparent)
129   Вызывает archive(terse::transparent(versionedObject))
130 Иначе
131   Вызывает archive(versionedObject)
```

<a id="sym-64894"></a>

## gs4::Dispatcher::operator ()

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 141 · function

```
void gs4::Dispatcher::operator ()(Archive & archive,TSerializable & object,TVersion version,bool transparent)
```

AST · строки 141–152

```
142 Если (version == Expected)
143   Объявляет — auto versionedObject = terse::versioned(object, terse::Version<Expected>{});
144   Если (transparent)
145     Вызывает archive(terse::transparent(versionedObject))
146   Иначе
147     Вызывает archive(versionedObject)
149 Иначе
150   Вызывает Super::operator()(archive, object, version, transparent)
```

<a id="sym-64895"></a>

## gs4::sid4

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 155 · function

```
std::uint32_t gs4::sid4(const char * name)
```

AST · строки 155–158

```
156 Возвращает ((static_cast<std::uint32_t>(name[0]) << 24u) + (static_cast<std::uint32_t>(name[1]) << 16u) + (static_cast<std::uint32_t>(name[2]) << 8u) + (static_cast<std::uint32_t>(name[3]) << 0u))
```

<a id="sym-64896"></a>

## gs4::rev

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 160 · function

```
std::uint32_t gs4::rev(std::uint16_t generation,std::uint16_t version)
```

AST · строки 160–162

```
161 Возвращает (static_cast<std::uint32_t>(generation) << 16u) + static_cast<std::uint32_t>(version)
```

<a id="sym-64897"></a>

## gs4::high16

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 164 · function

```
std::uint16_t gs4::high16(std::uint32_t packed)
```

AST · строки 164–166

```
165 Возвращает static_cast<std::uint16_t>(packed >> 16u)
```

<a id="sym-64898"></a>

## gs4::low16

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 168 · function

```
std::uint16_t gs4::low16(std::uint32_t packed)
```

AST · строки 168–170

```
169 Возвращает static_cast<std::uint16_t>(packed & 0x0000FFFFu)
```

<a id="sym-64899"></a>

## gs4::Version::Version

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 215 · function

```
gs4::Version::Version(FileVersion fileVersion)
```

AST · строки 215–218

```
215 Инициализирует — : generation{high16(static_cast<std::uint32_t>(fileVersion))}, version{low16(static_cast<std::uint32_t>(fileVersion))}
217 Пустое тело функции.
```

<a id="sym-64900"></a>

## gs4::Version::operator FileVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 220 · function

```
gs4::Version::operator FileVersion() const
```

Границы Ctags · строки 220–222

```
221 Возвращает static_cast<FileVersion>(rev(generation, version))
```

<a id="sym-64901"></a>

## gs4::Version::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 225 · function

```
void gs4::Version::serialize(Archive & archive)
```

AST · строки 225–230

```
226 Вызывает archive.label("generation")
227 Вызывает archive(generation)
228 Вызывает archive.label("version")
229 Вызывает archive(version)
```

<a id="sym-64902"></a>

## gs4::Version::matches

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 232 · function

```
bool gs4::Version::matches(FileVersion fileVersion) const
```

AST · строки 232–235

```
233 Объявляет — const Version expected{fileVersion};
234 Возвращает (generation == expected.generation) && (version == expected.version)
```

<a id="sym-64903"></a>

## gs4::Version::supported

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 237 · function

```
bool gs4::Version::supported() const
```

AST · строки 237–239

```
238 Возвращает (generation == Version{FileVersion::latest}.generation)
```

<a id="sym-64904"></a>

## gs4::SectionLookupTable::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 253 · function

```
void gs4::SectionLookupTable::serialize(Archive & archive)
```

AST · строки 253–270

```
254 Вызывает archive.label("descriptor")
255 Вызывает archive(descriptor)
256 Вызывает archive.label("definition")
257 Вызывает archive(definition)
258 Вызывает archive.label("behavior")
259 Вызывает archive(behavior)
260 Вызывает archive.label("controls")
261 Вызывает archive(controls)
262 Вызывает archive.label("joints")
263 Вызывает archive(joints)
264 Вызывает archive.label("blendShapeChannels")
265 Вызывает archive(blendShapeChannels)
266 Вызывает archive.label("animatedMaps")
267 Вызывает archive(animatedMaps)
268 Вызывает archive.label("geometry")
269 Вызывает archive(geometry)
```

<a id="sym-64905"></a>

## gs4::Index::label

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 280 · function

```
std::array<char,Length> gs4::Index::label()
```

AST · строки 280–288

```
281 Объявляет — std::array<char, Length> output;
282 Вызывает std::memcpy(output.data(), &id, sizeof(id))
283 Вызывает std::reverse(output.begin(), extd::advanced(output.begin(), sizeof(id)))
284 Объявляет — const std::uint32_t major = version >> 16u;
285 Объявляет — const std::uint32_t minor = version & 0x0000FFFFu;
286 Вызывает std::snprintf(output.data() + sizeof(id), output.size() - sizeof(id), "%u.%u", major, minor)
287 Возвращает output
```

<a id="sym-64906"></a>

## gs4::Index::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 291 · function

```
void gs4::Index::serialize(Archive & archive)
```

AST · строки 291–300

```
292 Вызывает archive.label("id")
293 Вызывает archive(id)
294 Вызывает archive.label("version")
295 Вызывает archive(version)
296 Вызывает archive.label("offset")
297 Вызывает archive(offset)
298 Вызывает archive.label("size")
299 Вызывает archive(size)
```

<a id="sym-64907"></a>

## gs4::IndexTable::IndexTable

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 306 · function

```
gs4::IndexTable::IndexTable(MemoryResource * memRes)
```

AST · строки 306–308

```
306 Инициализирует — : entries{memRes}
307 Пустое тело функции.
```

<a id="sym-64908"></a>

## gs4::IndexTable::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 310 · function

```
Index * gs4::IndexTable::get(std::uint32_t id,std::uint32_t version)
```

AST · строки 310–317

```
311 Перебор — for (auto& index : entries)
312   Если ((index.id == id) && (index.version == version))
313     Возвращает &index
316 Возвращает nullptr
```

<a id="sym-64909"></a>

## gs4::IndexTable::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 319 · function

```
const Index * gs4::IndexTable::get(std::uint32_t id,std::uint32_t version) const
```

AST · строки 319–321

```
320 Возвращает const_cast<IndexTable*>(this)->get(id, version)
```

<a id="sym-64910"></a>

## gs4::IndexTable::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 323 · function

```
Index * gs4::IndexTable::create(std::uint32_t id,std::uint32_t version)
```

AST · строки 323–327

```
324 Вызывает assert(get(id, version) == nullptr)
325 Вызывает entries.push_back({id, version, {}, {}})
326 Возвращает &entries.back()
```

<a id="sym-64911"></a>

## gs4::IndexTable::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 329 · function

```
void gs4::IndexTable::destroy(std::uint32_t id,std::uint32_t version)
```

AST · строки 329–335

```
330 Вызывает entries.erase( std::remove_if(entries.begin(), entries.end(), [id, version](const Index& index) { return (index.id == id) && (index.version == version); }), entries.end())
```

<a id="sym-64912"></a>

## gs4::IndexTable::destroy::__anonf5e0dcd10102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 333 · function

```
gs4::IndexTable::destroy::__anonf5e0dcd10102(const Index& index)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [id, version]
333 Возвращает (index.id == id) && (index.version == version)
```

<a id="sym-64913"></a>

## gs4::IndexTable::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 338 · function

```
void gs4::IndexTable::serialize(Archive & archive)
```

AST · строки 338–341

```
339 Вызывает archive.label("entries")
340 Вызывает archive(entries)
```

<a id="sym-64914"></a>

## gs4::UnknownLayer::UnknownLayer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 349 · function

```
gs4::UnknownLayer::UnknownLayer(std::uint32_t id_,std::uint32_t version_,MemoryResource * memRes)
```

AST · строки 349–353

```
349 Инициализирует — : id{id_}, version{version_}, data{memRes}
352 Пустое тело функции.
```

<a id="sym-64915"></a>

## gs4::UnknownLayer::layerId

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 355 · function

```
std::uint32_t gs4::UnknownLayer::layerId()
```

AST · строки 355–357

```
356 Возвращает id
```

<a id="sym-64916"></a>

## gs4::UnknownLayer::layerVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 359 · function

```
std::uint32_t gs4::UnknownLayer::layerVersion()
```

AST · строки 359–361

```
360 Возвращает version
```

<a id="sym-64917"></a>

## gs4::UnknownLayer::layerSupported

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 363 · function

```
bool gs4::UnknownLayer::layerSupported(FileVersion)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 363–365

```
364 Возвращает true
```

<a id="sym-64918"></a>

## gs4::UnknownLayer::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 368 · function

```
void gs4::UnknownLayer::serialize(Archive & archive)
```

AST · строки 368–385

```
371 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
372 Объявляет — auto index = static_cast<Index*>(context->data);
374 Объявляет — const auto layerName = index->label();
375 Вызывает archive.label(layerName.data())
377 Вызывает archive(terse::proxy(index->offset))
378 Объявляет — terse::Anchor<std::uint32_t> base;
379 Вызывает archive(base)
382 Вызывает data.setSize(archive.boundSize(static_cast<std::size_t>(index->size.value)))
383 Вызывает archive(data)
384 Вызывает archive(terse::proxy(index->size, base))
```

<a id="sym-64919"></a>

## gs4::Layer::Layer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 392 · function

```
gs4::Layer::Layer(Args &&...args)
```

AST · строки 392–394

```
392 Инициализирует — : TData{std::forward<Args>(args)...}
393 Пустое тело функции.
```

<a id="sym-64920"></a>

## gs4::Layer::layerId

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 396 · function

```
std::uint32_t gs4::Layer::layerId()
```

AST · строки 396–398

```
397 Возвращает Id
```

<a id="sym-64921"></a>

## gs4::Layer::layerVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 400 · function

```
std::uint32_t gs4::Layer::layerVersion()
```

AST · строки 400–402

```
401 Возвращает Version
```

<a id="sym-64922"></a>

## gs4::Layer::layerSupported

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 404 · function

```
bool gs4::Layer::layerSupported(FileVersion inVersion)
```

AST · строки 404–406

```
405 Возвращает (inVersion >= AvailableFromFileVersion)
```

<a id="sym-64923"></a>

## gs4::Layer::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 409 · function

```
void gs4::Layer::serialize(Archive & archive)
```

AST · строки 409–423

```
412 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
413 Объявляет — auto index = static_cast<Index*>(context->data);
415 Объявляет — const auto layerName = index->label();
416 Вызывает archive.label(layerName.data())
418 Вызывает archive(terse::proxy(index->offset))
419 Объявляет — terse::Anchor<std::uint32_t> base;
420 Вызывает archive(base)
421 Вызывает Dispatch()(archive, static_cast<TData&>(*this), context->version, false)
422 Вызывает archive(terse::proxy(index->size, base))
```

<a id="sym-64924"></a>

## gs4::LayerContainer::LayerContainer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 435 · function

```
gs4::LayerContainer::LayerContainer(UnknownLayerPolicy unknownPolicy_,UpgradeFormatPolicy upgradePolicy_,MemoryResource * memRes)
```

AST · строки 435–439

```
435 Инициализирует — : unknownPolicy{unknownPolicy_}, upgradePolicy{upgradePolicy_}, unknownLayers{memRes}
438 Пустое тело функции.
```

<a id="sym-64925"></a>

## gs4::LayerContainer::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 442 · function

```
void gs4::LayerContainer::serialize(TArchive & archive)
```

AST · строки 442–464

```
443 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
444 Объявляет — auto index = static_cast<Index*>(context->data);
446 Перебор — for (auto& layer : unknownLayers)
447   Если ((index->id == layer.layerId()) && (index->version == layer.layerVersion()))
448     Вызывает archive(terse::transparent(layer))
449     Завершает вызов без значения
456 Если (unknownPolicy == UnknownLayerPolicy::Preserve)
457   Объявляет — auto memRes = unknownLayers.get_allocator().getMemoryResource();
458   Вызывает unknownLayers.push_back(UnknownLayer{index->id, index->version, memRes})
459   Вызывает archive(terse::transparent(unknownLayers.back()))
460 Иначе
462   Записывает в context->data значение nullptr
```

<a id="sym-64926"></a>

## gs4::LayerContainer::updateIndexTable

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 466 · function

```
void gs4::LayerContainer::updateIndexTable(IndexTable &,FileVersion)
```

AST · строки 466–468

```
466 Пустое тело функции.
```

<a id="sym-64927"></a>

## gs4::LayerContainer::LayerContainer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 477 · function

```
gs4::LayerContainer::LayerContainer(UnknownLayerPolicy unknownPolicy_,UpgradeFormatPolicy upgradePolicy_,MemoryResource * memRes,TLayer * layer_,TRest * ...rest)
```

AST · строки 477–484

```
481 Инициализирует — : Super{unknownPolicy_, upgradePolicy_, memRes, std::forward<TRest*>(rest)...}, layer{layer_}
483 Пустое тело функции.
```

<a id="sym-64928"></a>

## gs4::LayerContainer::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 487 · function

```
void gs4::LayerContainer::serialize(TArchive & archive)
```

AST · строки 487–495

```
488 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
489 Объявляет — auto index = static_cast<Index*>(context->data);
490 Если ((index->id == layer->layerId()) && (index->version == layer->layerVersion()))
491   Вызывает archive(terse::transparent(*layer))
492 Иначе
493   Вызывает archive(terse::transparent(static_cast<Super&>(*this)))
```

<a id="sym-64929"></a>

## gs4::LayerContainer::updateIndexTable

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 497 · function

```
void gs4::LayerContainer::updateIndexTable(IndexTable & indexTable,FileVersion fileVersion)
```

AST · строки 497–511

```
498 Объявляет — const bool exists = (indexTable.get(layer->layerId(), layer->layerVersion()) != nullptr);
499 Если (layer->layerSupported(fileVersion))
502   Если (!exists && (this->upgradePolicy == UpgradeFormatPolicy::Allowed))
503     Вызывает indexTable.create(layer->layerId(), layer->layerVersion())
505 Иначе
506   Если (exists && (this->unknownPolicy == UnknownLayerPolicy::Ignore))
507     Вызывает indexTable.destroy(layer->layerId(), layer->layerVersion())
510 Вызывает Super::updateIndexTable(indexTable, fileVersion)
```

<a id="sym-64930"></a>

## gs4::RawSurjectiveMapping::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 519 · function

```
void gs4::RawSurjectiveMapping::serialize(Archive & archive)
```

AST · строки 519–524

```
520 Вызывает archive.label("from")
521 Вызывает archive(this->from)
522 Вызывает archive.label("to")
523 Вызывает archive(this->to)
```

<a id="sym-64931"></a>

## gs4::RawCoordinateSystem::operator ==

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 532 · function

```
bool gs4::RawCoordinateSystem::operator ==(const CoordinateSystem & coordinateSystem) const
```

AST · строки 532–536

```
533 Возвращает (static_cast<std::uint16_t>(coordinateSystem.x) == xAxis && static_cast<std::uint16_t>(coordinateSystem.y) == yAxis && static_cast<std::uint16_t>(coordinateSystem.z) == zAxis)
```

<a id="sym-64932"></a>

## gs4::RawCoordinateSystem::operator !=

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 538 · function

```
bool gs4::RawCoordinateSystem::operator !=(const CoordinateSystem & coordinateSystem) const
```

AST · строки 538–540

```
539 Возвращает !(*this == coordinateSystem)
```

<a id="sym-64933"></a>

## gs4::RawCoordinateSystem::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 543 · function

```
void gs4::RawCoordinateSystem::serialize(Archive & archive)
```

AST · строки 543–550

```
544 Вызывает archive.label("xAxis")
545 Вызывает archive(xAxis)
546 Вызывает archive.label("yAxis")
547 Вызывает archive(yAxis)
548 Вызывает archive.label("zAxis")
549 Вызывает archive(zAxis)
```

<a id="sym-64934"></a>

## gs4::RawLODMapping::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 557 · function

```
void gs4::RawLODMapping::serialize(Archive & archive)
```

AST · строки 557–562

```
558 Вызывает archive.label("lods")
559 Вызывает archive(lods)
560 Вызывает archive.label("indices")
561 Вызывает archive(indices)
```

<a id="sym-64935"></a>

## gs4::RawDescriptor::RawDescriptor

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 581 · function

```
gs4::RawDescriptor::RawDescriptor(MemoryResource * memRes)
```

AST · строки 581–594

```
581 Инициализирует — : name{memRes}, archetype{}, gender{}, age{}, metadata{memRes}, translationUnit{}, rotationUnit{}, coordinateSystem{}, lodCount{}, maxLOD{}, complexity{memRes}, dbName{memRes}
593 Пустое тело функции.
```

<a id="sym-64936"></a>

## gs4::RawDescriptor::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 597 · function

```
void gs4::RawDescriptor::serialize(Archive & archive)
```

AST · строки 597–622

```
598 Вызывает archive.label("name")
599 Вызывает archive(name)
600 Вызывает archive.label("archetype")
601 Вызывает archive(archetype)
602 Вызывает archive.label("gender")
603 Вызывает archive(gender)
604 Вызывает archive.label("age")
605 Вызывает archive(age)
606 Вызывает archive.label("metadata")
607 Вызывает archive(metadata)
608 Вызывает archive.label("translationUnit")
609 Вызывает archive(translationUnit)
610 Вызывает archive.label("rotationUnit")
611 Вызывает archive(rotationUnit)
612 Вызывает archive.label("coordinateSystem")
613 Вызывает archive(coordinateSystem)
614 Вызывает archive.label("lodCount")
615 Вызывает archive(lodCount)
616 Вызывает archive.label("maxLOD")
617 Вызывает archive(maxLOD)
618 Вызывает archive.label("complexity")
619 Вызывает archive(complexity)
620 Вызывает archive.label("dbName")
621 Вызывает archive(dbName)
```

<a id="sym-64937"></a>

## gs4::RawDescriptorExt::RawDescriptorExt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 630 · function

```
gs4::RawDescriptorExt::RawDescriptorExt(MemoryResource * memRes)
```

AST · строки 630–635

```
630 Инициализирует — : rotationSequence{RotationSequence::xyz}, rotationSign{RotationDirection::positive, RotationDirection::positive, RotationDirection::positive}, faceWindingOrder{FaceWindingOrder::ccw}
634 Вызывает UNUSED(memRes)
```

<a id="sym-64938"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 638 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 638–643

```
639 Вызывает archive.label("rotationSequence")
640 Вызывает archive(rotationSequence)
641 Вызывает archive.label("rotationSign")
642 Вызывает archive(rotationSign)
```

<a id="sym-64939"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 646 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v22>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 646–648

```
647 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-64940"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 651 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v23>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 651–653

```
652 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-64941"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 656 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v24>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 656–658

```
657 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-64942"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 661 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v25>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 661–663

```
662 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-64943"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 666 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v26>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 666–668

```
667 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-64944"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 671 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v27>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 671–673

```
672 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-64945"></a>

## gs4::RawDescriptorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 676 · function

```
void gs4::RawDescriptorExt::serialize(Archive & archive,AnyVersion)
```

AST · строки 676–683

```
677 Вызывает archive.label("rotationSequence")
678 Вызывает archive(rotationSequence)
679 Вызывает archive.label("rotationSign")
680 Вызывает archive(rotationSign)
681 Вызывает archive.label("faceWindingOrder")
682 Вызывает archive(faceWindingOrder)
```

<a id="sym-64946"></a>

## gs4::RawVector3Vector::RawVector3Vector

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 691 · function

```
gs4::RawVector3Vector::RawVector3Vector(MemoryResource * memRes)
```

AST · строки 691–695

```
691 Инициализирует — : xs{memRes}, ys{memRes}, zs{memRes}
694 Пустое тело функции.
```

<a id="sym-64947"></a>

## gs4::RawVector3Vector::RawVector3Vector

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 697 · function

```
gs4::RawVector3Vector::RawVector3Vector(std::size_t size_,float initial,MemoryResource * memRes)
```

AST · строки 697–701

```
697 Инициализирует — : xs{size_, initial, memRes}, ys{size_, initial, memRes}, zs{size_, initial, memRes}
700 Пустое тело функции.
```

<a id="sym-64948"></a>

## gs4::RawVector3Vector::RawVector3Vector

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 703 · function

```
gs4::RawVector3Vector::RawVector3Vector(ConstArrayView<float> xs_,ConstArrayView<float> ys_,ConstArrayView<float> zs_,MemoryResource * memRes)
```

AST · строки 703–707

```
703 Инициализирует — : xs{xs_.begin(), xs_.end(), memRes}, ys{ys_.begin(), ys_.end(), memRes}, zs{zs_.begin(), zs_.end(), memRes}
706 Пустое тело функции.
```

<a id="sym-64949"></a>

## gs4::RawVector3Vector::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 710 · function

```
void gs4::RawVector3Vector::serialize(Archive & archive)
```

AST · строки 710–717

```
711 Вызывает archive.label("xs")
712 Вызывает archive(xs)
713 Вызывает archive.label("ys")
714 Вызывает archive(ys)
715 Вызывает archive.label("zs")
716 Вызывает archive(zs)
```

<a id="sym-64950"></a>

## gs4::RawVector3Vector::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 719 · function

```
std::size_t gs4::RawVector3Vector::size() const
```

AST · строки 719–722

```
720 Вызывает assert(xs.size() == ys.size() && ys.size() == zs.size())
721 Возвращает xs.size()
```

<a id="sym-64951"></a>

## gs4::RawVector3Vector::reserve

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 724 · function

```
void gs4::RawVector3Vector::reserve(std::size_t count)
```

AST · строки 724–728

```
725 Вызывает xs.resize_uninitialized(count)
726 Вызывает ys.resize_uninitialized(count)
727 Вызывает zs.resize_uninitialized(count)
```

<a id="sym-64952"></a>

## gs4::RawVector3Vector::resize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 730 · function

```
void gs4::RawVector3Vector::resize(std::size_t count)
```

AST · строки 730–734

```
731 Вызывает xs.resize(count)
732 Вызывает ys.resize(count)
733 Вызывает zs.resize(count)
```

<a id="sym-64953"></a>

## gs4::RawVector3Vector::resize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 736 · function

```
void gs4::RawVector3Vector::resize(std::size_t count,float value)
```

AST · строки 736–740

```
737 Вызывает xs.resize(count, value)
738 Вызывает ys.resize(count, value)
739 Вызывает zs.resize(count, value)
```

<a id="sym-64954"></a>

## gs4::RawVector3Vector::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 742 · function

```
void gs4::RawVector3Vector::clear()
```

AST · строки 742–746

```
743 Вызывает xs.clear()
744 Вызывает ys.clear()
745 Вызывает zs.clear()
```

<a id="sym-64955"></a>

## gs4::RawVector3Vector::assign

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 749 · function

```
void gs4::RawVector3Vector::assign(Iterator start,Iterator end)
```

AST · строки 749–757

```
750 Вызывает reserve(static_cast<std::size_t>(std::distance(start, end)))
751 Объявляет — std::size_t i{};
752 Цикл — for (auto it = start; it != end; ++it, ++i)
753   Записывает в xs[i] значение it->x
754   Записывает в ys[i] значение it->y
755   Записывает в zs[i] значение it->z
```

<a id="sym-64956"></a>

## gs4::RawDefinition::RawDefinition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 776 · function

```
gs4::RawDefinition::RawDefinition(MemoryResource * memRes)
```

AST · строки 776–791

```
776 Инициализирует — : lodJointMapping{memRes}, lodBlendShapeMapping{memRes}, lodAnimatedMapMapping{memRes}, lodMeshMapping{memRes}, guiControlNames{memRes}, rawControlNames{memRes}, jointNames{memRes}, blendShapeChannelNames{memRes}, animatedMapNames{memRes}, meshNames{memRes}, meshBlendShapeChannelMapping{memRes}, jointHierarchy{memRes}, neutralJointTranslations{memRes}, neutralJointRotations{memRes}
790 Пустое тело функции.
```

<a id="sym-64957"></a>

## gs4::RawDefinition::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 794 · function

```
void gs4::RawDefinition::serialize(Archive & archive)
```

AST · строки 794–823

```
795 Вызывает archive.label("lodJointMapping")
796 Вызывает archive(lodJointMapping)
797 Вызывает archive.label("lodBlendShapeMapping")
798 Вызывает archive(lodBlendShapeMapping)
799 Вызывает archive.label("lodAnimatedMapMapping")
800 Вызывает archive(lodAnimatedMapMapping)
801 Вызывает archive.label("lodMeshMapping")
802 Вызывает archive(lodMeshMapping)
803 Вызывает archive.label("guiControlNames")
804 Вызывает archive(guiControlNames)
805 Вызывает archive.label("rawControlNames")
806 Вызывает archive(rawControlNames)
807 Вызывает archive.label("jointNames")
808 Вызывает archive(jointNames)
809 Вызывает archive.label("blendShapeChannelNames")
810 Вызывает archive(blendShapeChannelNames)
811 Вызывает archive.label("animatedMapNames")
812 Вызывает archive(animatedMapNames)
813 Вызывает archive.label("meshNames")
814 Вызывает archive(meshNames)
815 Вызывает archive.label("meshBlendShapeChannelMapping")
816 Вызывает archive(meshBlendShapeChannelMapping)
817 Вызывает archive.label("jointHierarchy")
818 Вызывает archive(jointHierarchy)
819 Вызывает archive.label("neutralJointTranslations")
820 Вызывает archive(neutralJointTranslations)
821 Вызывает archive.label("neutralJointRotations")
822 Вызывает archive(neutralJointRotations)
```

<a id="sym-64958"></a>

## gs4::RawConditionalTable::RawConditionalTable

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 834 · function

```
gs4::RawConditionalTable::RawConditionalTable(MemoryResource * memRes)
```

AST · строки 834–841

```
834 Инициализирует — : inputIndices{memRes}, outputIndices{memRes}, fromValues{memRes}, toValues{memRes}, slopeValues{memRes}, cutValues{memRes}
840 Пустое тело функции.
```

<a id="sym-64959"></a>

## gs4::RawConditionalTable::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 844 · function

```
void gs4::RawConditionalTable::serialize(Archive & archive)
```

AST · строки 844–857

```
845 Вызывает archive.label("inputIndices")
846 Вызывает archive(inputIndices)
847 Вызывает archive.label("outputIndices")
848 Вызывает archive(outputIndices)
849 Вызывает archive.label("fromValues")
850 Вызывает archive(fromValues)
851 Вызывает archive.label("toValues")
852 Вызывает archive(toValues)
853 Вызывает archive.label("slopeValues")
854 Вызывает archive(slopeValues)
855 Вызывает archive.label("cutValues")
856 Вызывает archive(cutValues)
```

<a id="sym-64960"></a>

## gs4::RawPSDMatrix::RawPSDMatrix

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 865 · function

```
gs4::RawPSDMatrix::RawPSDMatrix(MemoryResource * memRes)
```

AST · строки 865–869

```
865 Инициализирует — : rows{memRes}, columns{memRes}, values{memRes}
868 Пустое тело функции.
```

<a id="sym-64961"></a>

## gs4::RawPSDMatrix::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 872 · function

```
void gs4::RawPSDMatrix::serialize(Archive & archive)
```

AST · строки 872–879

```
873 Вызывает archive.label("rows")
874 Вызывает archive(rows)
875 Вызывает archive.label("columns")
876 Вызывает archive(columns)
877 Вызывает archive.label("values")
878 Вызывает archive(values)
```

<a id="sym-64962"></a>

## gs4::RawControls::RawControls

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 887 · function

```
gs4::RawControls::RawControls(MemoryResource * memRes)
```

AST · строки 887–891

```
887 Инициализирует — : psdCount{}, conditionals{memRes}, psds{memRes}
890 Пустое тело функции.
```

<a id="sym-64963"></a>

## gs4::RawControls::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 894 · function

```
void gs4::RawControls::serialize(Archive & archive)
```

AST · строки 894–901

```
895 Вызывает archive.label("psdCount")
896 Вызывает archive(psdCount)
897 Вызывает archive.label("conditionals")
898 Вызывает archive(conditionals)
899 Вызывает archive.label("psds")
900 Вызывает archive(psds)
```

<a id="sym-64964"></a>

## gs4::RawJointGroup::RawJointGroup

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 920 · function

```
gs4::RawJointGroup::RawJointGroup(MemoryResource * memRes)
```

AST · строки 920–926

```
920 Инициализирует — : lods{memRes}, inputIndices{memRes}, outputIndices{memRes}, values{memRes}, jointIndices{memRes}
925 Пустое тело функции.
```

<a id="sym-64965"></a>

## gs4::RawJointGroup::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 929 · function

```
void gs4::RawJointGroup::serialize(Archive & archive)
```

AST · строки 929–940

```
930 Вызывает archive.label("lods")
931 Вызывает archive(lods)
932 Вызывает archive.label("inputIndices")
933 Вызывает archive(inputIndices)
934 Вызывает archive.label("outputIndices")
935 Вызывает archive(outputIndices)
936 Вызывает archive.label("values")
937 Вызывает archive(values)
938 Вызывает archive.label("jointIndices")
939 Вызывает archive(jointIndices)
```

<a id="sym-64966"></a>

## gs4::RawJoints::RawJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 948 · function

```
gs4::RawJoints::RawJoints(MemoryResource * memRes)
```

AST · строки 948–952

```
948 Инициализирует — : rowCount{}, colCount{}, jointGroups{memRes}
951 Пустое тело функции.
```

<a id="sym-64967"></a>

## gs4::RawJoints::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 955 · function

```
void gs4::RawJoints::serialize(Archive & archive)
```

AST · строки 955–962

```
956 Вызывает archive.label("rowCount")
957 Вызывает archive(rowCount)
958 Вызывает archive.label("colCount")
959 Вызывает archive(colCount)
960 Вызывает archive.label("jointGroups")
961 Вызывает archive(jointGroups)
```

<a id="sym-64968"></a>

## gs4::RawBlendShapeChannels::RawBlendShapeChannels

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 970 · function

```
gs4::RawBlendShapeChannels::RawBlendShapeChannels(MemoryResource * memRes)
```

AST · строки 970–974

```
970 Инициализирует — : lods{memRes}, inputIndices{memRes}, outputIndices{memRes}
973 Пустое тело функции.
```

<a id="sym-64969"></a>

## gs4::RawBlendShapeChannels::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 977 · function

```
void gs4::RawBlendShapeChannels::serialize(Archive & archive)
```

AST · строки 977–984

```
978 Вызывает archive.label("lods")
979 Вызывает archive(lods)
980 Вызывает archive.label("inputIndices")
981 Вызывает archive(inputIndices)
982 Вызывает archive.label("outputIndices")
983 Вызывает archive(outputIndices)
```

<a id="sym-64970"></a>

## gs4::RawAnimatedMaps::RawAnimatedMaps

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 991 · function

```
gs4::RawAnimatedMaps::RawAnimatedMaps(MemoryResource * memRes)
```

AST · строки 991–994

```
991 Инициализирует — : lods{memRes}, conditionals{memRes}
993 Пустое тело функции.
```

<a id="sym-64971"></a>

## gs4::RawAnimatedMaps::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 997 · function

```
void gs4::RawAnimatedMaps::serialize(Archive & archive)
```

AST · строки 997–1002

```
998 Вызывает archive.label("lods")
999 Вызывает archive(lods)
1000 Вызывает archive.label("conditionals")
1001 Вызывает archive(conditionals)
```

<a id="sym-64972"></a>

## gs4::RawBehavior::RawBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1011 · function

```
gs4::RawBehavior::RawBehavior(MemoryResource * memRes)
```

AST · строки 1011–1016

```
1011 Инициализирует — : controls{memRes}, joints{memRes}, blendShapeChannels{memRes}, animatedMaps{memRes}
1015 Пустое тело функции.
```

<a id="sym-64973"></a>

## gs4::RawBehavior::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1019 · function

```
void gs4::RawBehavior::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 1019–1038

```
1020 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1021 Объявляет — auto sections = static_cast<SectionLookupTable*>(context->data);
1023 Вызывает archive(terse::proxy(sections->controls))
1024 Вызывает archive.label("controls")
1025 Вызывает archive(controls)
1027 Вызывает archive(terse::proxy(sections->joints))
1028 Вызывает archive.label("joints")
1029 Вызывает archive(joints)
1031 Вызывает archive(terse::proxy(sections->blendShapeChannels))
1032 Вызывает archive.label("blendShapeChannels")
1033 Вызывает archive(blendShapeChannels)
1035 Вызывает archive(terse::proxy(sections->animatedMaps))
1036 Вызывает archive.label("animatedMaps")
1037 Вызывает archive(animatedMaps)
```

<a id="sym-64974"></a>

## gs4::RawBehavior::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1041 · function

```
void gs4::RawBehavior::serialize(Archive & archive,AnyVersion)
```

AST · строки 1041–1050

```
1042 Вызывает archive.label("controls")
1043 Вызывает archive(controls)
1044 Вызывает archive.label("joints")
1045 Вызывает archive(joints)
1046 Вызывает archive.label("blendShapeChannels")
1047 Вызывает archive(blendShapeChannels)
1048 Вызывает archive.label("animatedMaps")
1049 Вызывает archive(animatedMaps)
```

<a id="sym-64975"></a>

## gs4::RawTextureCoordinateVector::RawTextureCoordinateVector

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1057 · function

```
gs4::RawTextureCoordinateVector::RawTextureCoordinateVector(MemoryResource * memRes)
```

AST · строки 1057–1060

```
1057 Инициализирует — : us{memRes}, vs{memRes}
1059 Пустое тело функции.
```

<a id="sym-64976"></a>

## gs4::RawTextureCoordinateVector::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1063 · function

```
void gs4::RawTextureCoordinateVector::serialize(Archive & archive)
```

AST · строки 1063–1068

```
1064 Вызывает archive.label("us")
1065 Вызывает archive(us)
1066 Вызывает archive.label("vs")
1067 Вызывает archive(vs)
```

<a id="sym-64977"></a>

## gs4::RawTextureCoordinateVector::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1070 · function

```
std::size_t gs4::RawTextureCoordinateVector::size() const
```

AST · строки 1070–1073

```
1071 Вызывает assert(us.size() == vs.size())
1072 Возвращает us.size()
```

<a id="sym-64978"></a>

## gs4::RawTextureCoordinateVector::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1075 · function

```
void gs4::RawTextureCoordinateVector::clear()
```

AST · строки 1075–1078

```
1076 Вызывает us.clear()
1077 Вызывает vs.clear()
```

<a id="sym-64979"></a>

## gs4::RawVertexLayoutVector::RawVertexLayoutVector

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1086 · function

```
gs4::RawVertexLayoutVector::RawVertexLayoutVector(MemoryResource * memRes)
```

AST · строки 1086–1090

```
1086 Инициализирует — : positions{memRes}, textureCoordinates{memRes}, normals{memRes}
1089 Пустое тело функции.
```

<a id="sym-64980"></a>

## gs4::RawVertexLayoutVector::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1093 · function

```
void gs4::RawVertexLayoutVector::serialize(Archive & archive)
```

AST · строки 1093–1100

```
1094 Вызывает archive.label("positions")
1095 Вызывает archive(positions)
1096 Вызывает archive.label("textureCoordinates")
1097 Вызывает archive(textureCoordinates)
1098 Вызывает archive.label("normals")
1099 Вызывает archive(normals)
```

<a id="sym-64981"></a>

## gs4::RawVertexLayoutVector::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1102 · function

```
std::size_t gs4::RawVertexLayoutVector::size() const
```

AST · строки 1102–1105

```
1103 Вызывает assert(positions.size() == textureCoordinates.size() && textureCoordinates.size() == normals.size())
1104 Возвращает positions.size()
```

<a id="sym-64982"></a>

## gs4::RawVertexLayoutVector::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1107 · function

```
void gs4::RawVertexLayoutVector::clear()
```

AST · строки 1107–1111

```
1108 Вызывает positions.clear()
1109 Вызывает textureCoordinates.clear()
1110 Вызывает normals.clear()
```

<a id="sym-64983"></a>

## gs4::RawFace::RawFace

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1117 · function

```
gs4::RawFace::RawFace(MemoryResource * memRes)
```

AST · строки 1117–1119

```
1117 Инициализирует — : layoutIndices{memRes}
1118 Пустое тело функции.
```

<a id="sym-64984"></a>

## gs4::RawFace::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1122 · function

```
void gs4::RawFace::serialize(Archive & archive)
```

AST · строки 1122–1125

```
1123 Вызывает archive.label("layoutIndices")
1124 Вызывает archive(layoutIndices)
```

<a id="sym-64985"></a>

## gs4::RawVertexSkinWeights::RawVertexSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1132 · function

```
gs4::RawVertexSkinWeights::RawVertexSkinWeights(MemoryResource * memRes)
```

AST · строки 1132–1135

```
1132 Инициализирует — : weights{memRes}, jointIndices{memRes}
1134 Пустое тело функции.
```

<a id="sym-64986"></a>

## gs4::RawVertexSkinWeights::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1138 · function

```
void gs4::RawVertexSkinWeights::serialize(Archive & archive)
```

AST · строки 1138–1143

```
1139 Вызывает archive.label("weights")
1140 Вызывает archive(weights)
1141 Вызывает archive.label("jointIndices")
1142 Вызывает archive(jointIndices)
```

<a id="sym-64987"></a>

## gs4::RawBlendShapeTarget::RawBlendShapeTarget

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1151 · function

```
gs4::RawBlendShapeTarget::RawBlendShapeTarget(MemoryResource * memRes)
```

AST · строки 1151–1155

```
1151 Инициализирует — : deltas{memRes}, vertexIndices{memRes}, blendShapeChannelIndex{}
1154 Пустое тело функции.
```

<a id="sym-64988"></a>

## gs4::RawBlendShapeTarget::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1158 · function

```
void gs4::RawBlendShapeTarget::serialize(Archive & archive)
```

AST · строки 1158–1165

```
1159 Вызывает archive.label("deltas")
1160 Вызывает archive(deltas)
1161 Вызывает archive.label("vertexIndices")
1162 Вызывает archive(vertexIndices)
1163 Вызывает archive.label("blendShapeChannelIndex")
1164 Вызывает archive(blendShapeChannelIndex)
```

<a id="sym-64989"></a>

## gs4::RawMesh::RawMesh

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1183 · function

```
gs4::RawMesh::RawMesh(MemoryResource * memRes)
```

AST · строки 1183–1197

```
1183 Инициализирует — : offset{}, size{}, baseMarker{}, positions{memRes}, textureCoordinates{memRes}, normals{memRes}, layouts{memRes}, faces{memRes}, maximumInfluencePerVertex{}, skinWeights{memRes}, blendShapeTargets{memRes}, offsetMarker{offset}, sizeMarker{size, baseMarker}
1196 Пустое тело функции.
```

<a id="sym-64990"></a>

## gs4::RawMesh::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1200 · function

```
void gs4::RawMesh::serialize(Archive & archive)
```

AST · строки 1200–1203

```
1201 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1202 Вызывает Dispatch()(archive, *this, context->version, true)
```

<a id="sym-64991"></a>

## gs4::RawMesh::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1206 · function

```
void gs4::RawMesh::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 1206–1229

```
1208 Вызывает archive.label("offset")
1209 Вызывает archive(offset)
1211 Вызывает archive.label("positions")
1212 Вызывает archive(positions)
1213 Вызывает archive.label("textureCoordinates")
1214 Вызывает archive(textureCoordinates)
1215 Вызывает archive.label("normals")
1216 Вызывает archive(normals)
1217 Вызывает archive.label("layouts")
1218 Вызывает archive(layouts)
1219 Вызывает archive.label("faces")
1220 Вызывает archive(faces)
1221 Вызывает archive.label("maximumInfluencePerVertex")
1222 Вызывает archive(maximumInfluencePerVertex)
1223 Вызывает archive.label("skinWeights")
1224 Вызывает archive(skinWeights)
1225 Вызывает archive.label("blendShapeTargets")
1226 Вызывает archive(blendShapeTargets)
1228 Вызывает archive(offsetMarker)
```

<a id="sym-64992"></a>

## gs4::RawMesh::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1232 · function

```
void gs4::RawMesh::serialize(Archive & archive,AnyVersion)
```

AST · строки 1232–1258

```
1235 Вызывает archive.label("size")
1236 Вызывает archive(size)
1237 Вызывает archive(baseMarker)
1239 Вызывает archive.label("positions")
1240 Вызывает archive(positions)
1241 Вызывает archive.label("textureCoordinates")
1242 Вызывает archive(textureCoordinates)
1243 Вызывает archive.label("normals")
1244 Вызывает archive(normals)
1245 Вызывает archive.label("layouts")
1246 Вызывает archive(layouts)
1247 Вызывает archive.label("faces")
1248 Вызывает archive(faces)
1249 Вызывает archive.label("maximumInfluencePerVertex")
1250 Вызывает archive(maximumInfluencePerVertex)
1251 Вызывает archive.label("skinWeights")
1252 Вызывает archive(skinWeights)
1253 Вызывает archive.label("blendShapeTargets")
1254 Вызывает archive(blendShapeTargets)
1257 Вызывает archive(sizeMarker)
```

<a id="sym-64993"></a>

## gs4::RawGeometry::RawGeometry

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1264 · function

```
gs4::RawGeometry::RawGeometry(MemoryResource * memRes)
```

AST · строки 1264–1266

```
1264 Инициализирует — : meshes{memRes}
1265 Пустое тело функции.
```

<a id="sym-64994"></a>

## gs4::RawGeometry::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1269 · function

```
void gs4::RawGeometry::serialize(Archive & archive)
```

AST · строки 1269–1272

```
1270 Вызывает archive.label("meshes")
1271 Вызывает archive(meshes)
```

<a id="sym-64995"></a>

## gs4::RawActivationFunction::RawActivationFunction

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1279 · function

```
gs4::RawActivationFunction::RawActivationFunction(MemoryResource * memRes)
```

AST · строки 1279–1282

```
1279 Инициализирует — : functionId{}, parameters{memRes}
1281 Пустое тело функции.
```

<a id="sym-64996"></a>

## gs4::RawActivationFunction::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1285 · function

```
void gs4::RawActivationFunction::serialize(Archive & archive)
```

AST · строки 1285–1290

```
1286 Вызывает archive.label("functionId")
1287 Вызывает archive(functionId)
1288 Вызывает archive.label("parameters")
1289 Вызывает archive(parameters)
```

<a id="sym-64997"></a>

## gs4::RawNeuralNetworkLayer::RawNeuralNetworkLayer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1298 · function

```
gs4::RawNeuralNetworkLayer::RawNeuralNetworkLayer(MemoryResource * memRes)
```

AST · строки 1298–1302

```
1298 Инициализирует — : biases{memRes}, weights{memRes}, activationFunction{memRes}
1301 Пустое тело функции.
```

<a id="sym-64998"></a>

## gs4::RawNeuralNetworkLayer::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1305 · function

```
void gs4::RawNeuralNetworkLayer::serialize(Archive & archive)
```

AST · строки 1305–1312

```
1306 Вызывает archive.label("biases")
1307 Вызывает archive(biases)
1308 Вызывает archive.label("weights")
1309 Вызывает archive(weights)
1310 Вызывает archive.label("activationFunction")
1311 Вызывает archive(activationFunction)
```

<a id="sym-64999"></a>

## gs4::RawNeuralNetwork::RawNeuralNetwork

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1323 · function

```
gs4::RawNeuralNetwork::RawNeuralNetwork(MemoryResource * memRes)
```

AST · строки 1323–1330

```
1323 Инициализирует — : size{}, baseMarker{}, outputIndices{memRes}, inputIndices{memRes}, layers{memRes}, sizeMarker{size, baseMarker}
1329 Пустое тело функции.
```

<a id="sym-65000"></a>

## gs4::RawNeuralNetwork::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1333 · function

```
void gs4::RawNeuralNetwork::serialize(Archive & archive)
```

AST · строки 1333–1344

```
1334 Вызывает archive.label("size")
1335 Вызывает archive(size)
1336 Вызывает archive(baseMarker)
1337 Вызывает archive.label("outputIndices")
1338 Вызывает archive(outputIndices)
1339 Вызывает archive.label("inputIndices")
1340 Вызывает archive(inputIndices)
1341 Вызывает archive.label("layers")
1342 Вызывает archive(layers)
1343 Вызывает archive(sizeMarker)
```

