# Записи 62001–63000

[По модулям](README.md) · [Предыдущий том](symbols-0062.md) · [Следующий том](symbols-0064.md)

<a id="sym-62001"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 192 · function

```
void FAnimNotifiesTrack::FindAnimNotifyMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FAnimNotifyMessage &)> InFoundPredicate) const
```

AST · строки 192–238

```
194 Вызывает TTimingEventSearch<FAnimNotifyMessage>::Search( InParameters, [this](TTimingEventSearch<FAnimNotifyMessage>::FContext& InContext) { const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { if(bHasNotifies) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); AnimationProvider->ReadNotifyTimeline(GetGameplayTrack().GetObjectId(), [this, &InContext](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [this, &InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } if(IdToDepthMap.Num() > 0) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); AnimationProvider->EnumerateNotifyStateTimelines(GetGameplayTrack().GetObjectId(), [this, &InContext](uint32 InNotifyNameId, const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [this, &InContext, InNotifyNameId](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if(const uint32* FoundDepthPtr = IdToDepthMap.Find(InMessage.NotifyId)) { InContext.Check(InEventStartTime, InEventEndTime, *FoundDepthPtr, InMessage); } return TraceServices::EEventEnumerate::Continue; }); }); } } }, [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimNotifyMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); })
```

<a id="sym-62002"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 198 · function

```
FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802(TTimingEventSearch<FAnimNotifyMessage>::FContext& InContext)
```

Лямбда AST · строки 198–232

```
197 Захват лямбды — [this]
199 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
201 Если (AnimationProvider)
203   Если (bHasNotifies)
205     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
206     Вызывает AnimationProvider->ReadNotifyTimeline(GetGameplayTrack().GetObjectId(), [this, &InContext](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [this, &InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
216   Если (IdToDepthMap.Num() > 0)
218     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
219     Вызывает AnimationProvider->EnumerateNotifyStateTimelines(GetGameplayTrack().GetObjectId(), [this, &InContext](uint32 InNotifyNameId, const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [this, &InContext, InNotifyNameId](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if(const uint32* FoundDepthPtr = IdToDepthMap.Find(InMessage.NotifyId)) { InContext.Check(InEventStartTime, InEventEndTime, *FoundDepthPtr, InMessage); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62003"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 207 · function

```
FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0902(const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 207–213

```
206 Захват лямбды — [this, &InContext]
208 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [this, &InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62004"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0902::__anon84a5ee8b0a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 209 · function

```
FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0902::__anon84a5ee8b0a02(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 209–212

```
208 Захват лямбды — [this, &InContext]
210 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
211 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62005"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 220 · function

```
FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0b02(uint32 InNotifyNameId, const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 220–229

```
219 Захват лямбды — [this, &InContext]
221 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [this, &InContext, InNotifyNameId](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if(const uint32* FoundDepthPtr = IdToDepthMap.Find(InMessage.NotifyId)) { InContext.Check(InEventStartTime, InEventEndTime, *FoundDepthPtr, InMessage); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62006"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0b02::__anon84a5ee8b0c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 222 · function

```
FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0802::__anon84a5ee8b0b02::__anon84a5ee8b0c02(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 222–228

```
221 Захват лямбды — [this, &InContext, InNotifyNameId]
223 Если (const uint32* FoundDepthPtr = IdToDepthMap.Find(InMessage.NotifyId))
225   Вызывает InContext.Check(InEventStartTime, InEventEndTime, *FoundDepthPtr, InMessage)
227 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62007"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 235 · function

```
FAnimNotifiesTrack::FindAnimNotifyMessage::__anon84a5ee8b0d02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimNotifyMessage& InEvent)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [&InFoundPredicate]
236 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-62008"></a>

## FAnimNotifiesTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 240 · function

```
void FAnimNotifiesTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 240–290

```
242 Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(LOCTEXT("AnimNotifiesHeader", "Notifies and Sync Markers"), 0));
244 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData.GetAnalysisSession());
245 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
246 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
248 Если (AnimationProvider && GameplayProvider)
250   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
252   Объявляет — bool bForEvent = true;
253   Объявляет — auto ProcessEvent = [this, &AnimationProvider, &GameplayProvider, &Header, &bForEvent](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { const TCHAR* Name = AnimationProvider->GetName(InMessage.NameId); TSharedRef<FVariantTreeNode> NotifyHeader = Header->AddChild(FVariantTreeNode::MakeHeader(FText::FromString(Name), InMessage.NameId)); NotifyHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("EventType", "Type"), GetMessageType(InMessage.NotifyEventType, bForEvent))); NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDuration", "Duration"), InEndTime - InStartTime)); NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventTime", "Time"), InStartTime)); if (InMessage.NotifyEventType != EAnimNotifyMessageType::SyncMarker) { NotifyHeader->AddChild(FVariantTreeNode::MakeObject(LOCTEXT("Asset", "Asset"), InMessage.AssetId)); uint64 NotifyInfoClassId; { TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider); const FObjectInfo& NotifyInfo = GameplayProvider->GetObjectInfo(InMessage.NotifyId); NotifyInfoClassId = NotifyInfo.ClassId; } const bool bIsState = InMessage.NotifyEventType == EAnimNotifyMessageType::Begin || InMessage.NotifyEventType == EAnimNotifyMessageType::End || InMessage.NotifyEventType == EAnimNotifyMessageType::Tick; NotifyHeader->AddChild(FVariantTreeNode::MakeClass((bIsState ? LOCTEXT("Notify State Class", "Notify State Class") : LOCTEXT("NotifyClass", "Notify Class")), NotifyInfoClassId)); } return TraceServices::EEventEnumerate::Continue; };
279   Вызывает AnimationProvider->ReadNotifyTimeline(GetGameplayTrack().GetObjectId(), [&InFrame, &ProcessEvent](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent); })
284   Записывает в bForEvent значение false
285   Вызывает AnimationProvider->EnumerateNotifyStateTimelines(GetGameplayTrack().GetObjectId(), [&InFrame, &ProcessEvent](uint32 InNotifyNameId, const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent); })
```

<a id="sym-62009"></a>

## FAnimNotifiesTrack::GetVariantsAtFrame::__anon84a5ee8b0e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 254 · function

```
FAnimNotifiesTrack::GetVariantsAtFrame::__anon84a5ee8b0e02(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 254–277

```
253 Захват лямбды — [this, &AnimationProvider, &GameplayProvider, &Header, &bForEvent]
255 Объявляет — const TCHAR* Name = AnimationProvider->GetName(InMessage.NameId);
256 Объявляет — TSharedRef<FVariantTreeNode> NotifyHeader = Header->AddChild(FVariantTreeNode::MakeHeader(FText::FromString(Name), InMessage.NameId));
258 Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("EventType", "Type"), GetMessageType(InMessage.NotifyEventType, bForEvent)))
259 Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDuration", "Duration"), InEndTime - InStartTime))
260 Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventTime", "Time"), InStartTime))
262 Если (InMessage.NotifyEventType != EAnimNotifyMessageType::SyncMarker)
264   Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeObject(LOCTEXT("Asset", "Asset"), InMessage.AssetId))
266   Объявляет — uint64 NotifyInfoClassId;
268   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
269   Объявляет — const FObjectInfo& NotifyInfo = GameplayProvider->GetObjectInfo(InMessage.NotifyId);
270   Записывает в NotifyInfoClassId значение NotifyInfo.ClassId
272   Объявляет — const bool bIsState = InMessage.NotifyEventType == EAnimNotifyMessageType::Begin || InMessage.NotifyEventType == EAnimNotifyMessageType::End || InMessage.NotifyEventType == EAnimNotifyMessageType::Tick;
273   Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeClass((bIsState ? LOCTEXT("Notify State Class", "Notify State Class") : LOCTEXT("NotifyClass", "Notify Class")), NotifyInfoClassId))
276 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62010"></a>

## FAnimNotifiesTrack::GetVariantsAtFrame::__anon84a5ee8b0f02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 280 · function

```
FAnimNotifiesTrack::GetVariantsAtFrame::__anon84a5ee8b0f02(const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [&InFrame, &ProcessEvent]
281 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent)
```

<a id="sym-62011"></a>

## FAnimNotifiesTrack::GetVariantsAtFrame::__anon84a5ee8b1002

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.cpp, строка 286 · function

```
FAnimNotifiesTrack::GetVariantsAtFrame::__anon84a5ee8b1002(uint32 InNotifyNameId, const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [&InFrame, &ProcessEvent]
287 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent)
```

<a id="sym-62012"></a>

## FAnimNotifiesTrack::FAnimNotifiesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.h, строка 17 · prototype

```
FAnimNotifiesTrack::FAnimNotifiesTrack(const FAnimationSharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-62013"></a>

## FAnimNotifiesTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.h, строка 19 · prototype

```
void FAnimNotifiesTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0062.md#sym-61989)

<a id="sym-62014"></a>

## FAnimNotifiesTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.h, строка 20 · prototype

```
void FAnimNotifiesTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61994)

<a id="sym-62015"></a>

## FAnimNotifiesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.h, строка 21 · prototype

```
void FAnimNotifiesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61996)

<a id="sym-62016"></a>

## FAnimNotifiesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.h, строка 22 · prototype

```
const TSharedPtr<const ITimingEvent> FAnimNotifiesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0062.md#sym-61999)

<a id="sym-62017"></a>

## FAnimNotifiesTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.h, строка 23 · prototype

```
void FAnimNotifiesTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62008)

<a id="sym-62018"></a>

## FAnimNotifiesTrack::FindAnimNotifyMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimNotifiesTrack.h, строка 27 · prototype

```
void FAnimNotifiesTrack::FindAnimNotifyMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FAnimNotifyMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62001)

Комментарий исходника

```
Helper function used to find an anim notify message
```

<a id="sym-62019"></a>

## FAnimationAnalyzer::FAnimationAnalyzer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationAnalyzer.cpp, строка 11 · function

```
FAnimationAnalyzer::FAnimationAnalyzer(TraceServices::IAnalysisSession & InSession,FAnimationProvider & InAnimationProvider)
```

AST · строки 11–15

```
12 Инициализирует — : Session(InSession) , AnimationProvider(InAnimationProvider)
14 Пустое тело функции.
```

<a id="sym-62020"></a>

## FAnimationAnalyzer::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationAnalyzer.cpp, строка 17 · function

```
void FAnimationAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 17–58

```
19 Объявляет — auto& Builder = Context.InterfaceBuilder;
21 Вызывает Builder.RouteEvent(RouteId_TickRecord, "Animation", "TickRecord")
22 Вызывает Builder.RouteEvent(RouteId_TickRecord2, "Animation", "TickRecord2")
23 Вызывает Builder.RouteEvent(RouteId_TickRecord3, "Animation", "TickRecord3")
24 Вызывает Builder.RouteEvent(RouteId_SkeletalMesh, "Animation", "SkeletalMesh")
25 Вызывает Builder.RouteEvent(RouteId_SkeletalMesh2, "Animation", "SkeletalMesh2")
26 Вызывает Builder.RouteEvent(RouteId_SkeletalMesh3, "Animation", "SkeletalMesh3")
27 Вызывает Builder.RouteEvent(RouteId_SkeletalMeshComponent, "Animation", "SkeletalMeshComponent")
28 Вызывает Builder.RouteEvent(RouteId_SkeletalMeshComponent2, "Animation", "SkeletalMeshComponent2")
29 Вызывает Builder.RouteEvent(RouteId_SkeletalMeshComponent3, "Animation", "SkeletalMeshComponent3")
30 Вызывает Builder.RouteEvent(RouteId_SkeletalMeshComponent4, "Animation", "SkeletalMeshComponent4")
31 Вызывает Builder.RouteEvent(RouteId_SkeletalMeshFrame, "Animation", "SkeletalMeshFrame")
32 Вызывает Builder.RouteEvent(RouteId_AnimGraph, "Animation", "AnimGraph")
33 Вызывает Builder.RouteEvent(RouteId_AnimNodeStart, "Animation", "AnimNodeStart")
34 Вызывает Builder.RouteEvent(RouteId_AnimNodeAttribute, "Animation", "AnimNodeAttribute")
35 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueBool, "Animation", "AnimNodeValueBool")
36 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueInt, "Animation", "AnimNodeValueInt")
37 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueFloat, "Animation", "AnimNodeValueFloat")
38 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueVector2D, "Animation", "AnimNodeValueVector2D")
39 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueVector, "Animation", "AnimNodeValueVector")
40 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueString, "Animation", "AnimNodeValueString")
41 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueObject, "Animation", "AnimNodeValueObject")
42 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueClass, "Animation", "AnimNodeValueClass")
43 Вызывает Builder.RouteEvent(RouteId_AnimNodeValueAnimNode, "Animation", "AnimNodeValueAnimNode")
44 Вызывает Builder.RouteEvent(RouteId_AnimSequencePlayer, "Animation", "AnimSequencePlayer")
45 Вызывает Builder.RouteEvent(RouteId_BlendSpacePlayer, "Animation", "BlendSpacePlayer")
46 Вызывает Builder.RouteEvent(RouteId_StateMachineState, "Animation", "StateMachineState")
47 Вызывает Builder.RouteEvent(RouteId_Name, "Animation", "Name")
48 Вызывает Builder.RouteEvent(RouteId_Notify, "Animation", "Notify")
49 Вызывает Builder.RouteEvent(RouteId_Notify2, "Animation", "Notify2")
50 Вызывает Builder.RouteEvent(RouteId_SyncMarker, "Animation", "SyncMarker")
51 Вызывает Builder.RouteEvent(RouteId_SyncMarker2, "Animation", "SyncMarker2")
52 Вызывает Builder.RouteEvent(RouteId_Montage, "Animation", "Montage")
53 Вызывает Builder.RouteEvent(RouteId_Montage2, "Animation", "Montage2")
54 Вызывает Builder.RouteEvent(RouteId_Sync, "Animation", "Sync")
55 Вызывает Builder.RouteEvent(RouteId_PoseWatch, "Animation", "PoseWatch")
56 Вызывает Builder.RouteEvent(RouteId_PoseWatch2, "Animation", "PoseWatch2")
57 Вызывает Builder.RouteEvent(RouteId_Inertialization, "Animation", "Inertialization")
```

<a id="sym-62021"></a>

## FAnimationAnalyzer::OnEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationAnalyzer.cpp, строка 60 · function

```
bool FAnimationAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 60–556

```
62 Объявляет — using namespace TraceServices;
64 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FAnimationAnalyzer"))
66 Объявляет — FProviderEditScopeLock ProviderEditScope(AnimationProvider);
68 Объявляет — const auto& EventData = Context.EventData;
69 Выбор ветви — switch (RouteId)
71   Ветка RouteId_TickRecord3
73     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
74     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
75     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
76     Объявляет — uint64 AssetId = EventData.GetValue<uint64>("AssetId");
77     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
78     Объявляет — float BlendWeight = EventData.GetValue<float>("BlendWeight");
79     Объявляет — float PlaybackTime = EventData.GetValue<float>("PlaybackTime");
80     Объявляет — float RootMotionWeight = EventData.GetValue<float>("RootMotionWeight");
81     Объявляет — float PlayRate = EventData.GetValue<float>("PlayRate");
82     Объявляет — float BlendSpacePositionX = EventData.GetValue<float>("BlendSpacePositionX");
83     Объявляет — float BlendSpacePositionY = EventData.GetValue<float>("BlendSpacePositionY");
84     Объявляет — float BlendSpaceFilteredPositionX = EventData.GetValue<float>("BlendSpaceFilteredPositionX");
85     Объявляет — float BlendSpaceFilteredPositionY = EventData.GetValue<float>("BlendSpaceFilteredPositionY");
86     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
87     Объявляет — bool bLooping = EventData.GetValue<bool>("Looping");
88     Объявляет — bool bIsBlendSpace = EventData.GetValue<bool>("IsBlendSpace");
89     Объявляет — uint32 SyncGroupNameId = EventData.GetValue<uint32>("SyncGroupNameId");
90     Объявляет — bool IsSyncGroupLeader = EventData.GetValue<bool>("IsSyncGroupLeader");
91     Объявляет — float SyncLeaderScore = EventData.GetValue<float>("SyncLeaderScore");
92     Объявляет — float TimeToPrevMarker = EventData.GetValue<float>("TimeToPrevMarker");
93     Объявляет — float TimeToNextMarker = EventData.GetValue<float>("TimeToNextMarker");
94     Объявляет — int32 PrevMarkerIndex = EventData.GetValue<int32>("PrevMarkerIndex");
95     Объявляет — int32 NextMarkerIndex = EventData.GetValue<int32>("NextMarkerIndex");
97     Вызывает AnimationProvider.AppendTickRecord(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, AssetId, NodeId, BlendWeight, PlaybackTime, RootMotionWeight, PlayRate, BlendSpacePositionX, BlendSpacePositionY, BlendSpaceFilteredPositionX, BlendSpaceFilteredPositionY, FrameCounter, bLooping, bIsBlendSpace, SyncGroupNameId, IsSyncGroupLeader, SyncLeaderScore, TimeToPrevMarker, TimeToNextMarker, PrevMarkerIndex, NextMarkerIndex)
98     Выходит из ближайшего цикла или switch — break;
100   Ветка RouteId_TickRecord2
102     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
103     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
104     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
105     Объявляет — uint64 AssetId = EventData.GetValue<uint64>("AssetId");
106     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
107     Объявляет — float BlendWeight = EventData.GetValue<float>("BlendWeight");
108     Объявляет — float PlaybackTime = EventData.GetValue<float>("PlaybackTime");
109     Объявляет — float RootMotionWeight = EventData.GetValue<float>("RootMotionWeight");
110     Объявляет — float PlayRate = EventData.GetValue<float>("PlayRate");
111     Объявляет — float BlendSpacePositionX = EventData.GetValue<float>("BlendSpacePositionX");
112     Объявляет — float BlendSpacePositionY = EventData.GetValue<float>("BlendSpacePositionY");
113     Объявляет — float BlendSpaceFilteredPositionX = EventData.GetValue<float>("BlendSpaceFilteredPositionX");
114     Объявляет — float BlendSpaceFilteredPositionY = EventData.GetValue<float>("BlendSpaceFilteredPositionY");
115     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
116     Объявляет — bool bLooping = EventData.GetValue<bool>("Looping");
117     Объявляет — bool bIsBlendSpace = EventData.GetValue<bool>("IsBlendSpace");
118     Вызывает AnimationProvider.AppendTickRecord(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, AssetId, NodeId, BlendWeight, PlaybackTime, RootMotionWeight, PlayRate, BlendSpacePositionX, BlendSpacePositionY, BlendSpaceFilteredPositionX, BlendSpaceFilteredPositionY, FrameCounter, bLooping, bIsBlendSpace)
119     Выходит из ближайшего цикла или switch — break;
122   Ветка RouteId_TickRecord
124     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
125     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
126     Объявляет — uint64 AssetId = EventData.GetValue<uint64>("AssetId");
127     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
128     Объявляет — float BlendWeight = EventData.GetValue<float>("BlendWeight");
129     Объявляет — float PlaybackTime = EventData.GetValue<float>("PlaybackTime");
130     Объявляет — float RootMotionWeight = EventData.GetValue<float>("RootMotionWeight");
131     Объявляет — float PlayRate = EventData.GetValue<float>("PlayRate");
132     Объявляет — float BlendSpacePositionX = EventData.GetValue<float>("BlendSpacePositionX");
133     Объявляет — float BlendSpacePositionY = EventData.GetValue<float>("BlendSpacePositionY");
134     Объявляет — float BlendSpaceFilteredPositionX = EventData.GetValue<float>("BlendSpaceFilteredPositionX");
135     Объявляет — float BlendSpaceFilteredPositionY = EventData.GetValue<float>("BlendSpaceFilteredPositionY");
136     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
137     Объявляет — bool bLooping = EventData.GetValue<bool>("Looping");
138     Объявляет — bool bIsBlendSpace = EventData.GetValue<bool>("IsBlendSpace");
139     Вызывает AnimationProvider.AppendTickRecord(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), 0.0, AssetId, NodeId, BlendWeight, PlaybackTime, RootMotionWeight, PlayRate, BlendSpacePositionX, BlendSpacePositionY, BlendSpaceFilteredPositionX, BlendSpaceFilteredPositionY, FrameCounter, bLooping, bIsBlendSpace)
140     Выходит из ближайшего цикла или switch — break;
142   Ветка RouteId_SkeletalMesh
144     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
145     Объявляет — uint32 BoneCount = EventData.GetValue<uint32>("BoneCount");
146     Объявляет — TArrayView<const int32> ParentIndices(reinterpret_cast<const int32*>(EventData.GetAttachment()), BoneCount);
147     Объявляет — uint64 SkeletonId = 0;
148     Вызывает AnimationProvider.AppendSkeletalMesh(Id, SkeletonId, ParentIndices)
149     Выходит из ближайшего цикла или switch — break;
151   Ветка RouteId_SkeletalMesh2
153     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
154     Объявляет — uint32 BoneCount = EventData.GetValue<uint32>("BoneCount");
155     Объявляет — TArrayView<const int32> ParentIndices = EventData.GetArrayView<int32>("ParentIndices");
156     Объявляет — uint64 SkeletonId = 0;
157     Вызывает AnimationProvider.AppendSkeletalMesh(Id, SkeletonId, ParentIndices)
158     Выходит из ближайшего цикла или switch — break;
160   Ветка RouteId_SkeletalMesh3
162     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
163     Объявляет — uint32 BoneCount = EventData.GetValue<uint32>("BoneCount");
164     Объявляет — TArrayView<const int32> ParentIndices = EventData.GetArrayView<int32>("ParentIndices");
165     Объявляет — uint64 SkeletonId = EventData.GetValue<uint64>("SkeletonId");
166     Вызывает AnimationProvider.AppendSkeletalMesh(Id, SkeletonId, ParentIndices)
167     Выходит из ближайшего цикла или switch — break;
169   Ветка RouteId_SkeletalMeshComponent
171     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
172     Объявляет — uint64 ComponentId = EventData.GetValue<uint64>("ComponentId");
173     Объявляет — uint64 MeshId = EventData.GetValue<uint64>("MeshId");
174     Объявляет — uint32 BoneCount = EventData.GetValue<uint32>("BoneCount");
175     Объявляет — uint32 CurveCount = EventData.GetValue<uint32>("CurveCount");
176     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
177     Объявляет — uint16 LodIndex = EventData.GetValue<uint16>("LodIndex");
178     Объявляет — TArrayView<const FTransform> Pose(reinterpret_cast<const FTransform*>(EventData.GetAttachment()), BoneCount);
179     Объявляет — TArrayView<const FSkeletalMeshNamedCurve> Curves(reinterpret_cast<const FSkeletalMeshNamedCurve*>(EventData.GetAttachment() + (sizeof(FTransform) * BoneCount)), CurveCount);
180     Вызывает AnimationProvider.AppendSkeletalMeshComponent(ComponentId, MeshId, Context.EventTime.AsSeconds(Cycle), 0.0, LodIndex, FrameCounter, Pose, Curves)
181     Выходит из ближайшего цикла или switch — break;
183   Ветка RouteId_SkeletalMeshComponent2
185     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
186     Объявляет — uint64 ComponentId = EventData.GetValue<uint64>("ComponentId");
187     Объявляет — uint64 MeshId = EventData.GetValue<uint64>("MeshId");
188     Объявляет — uint32 BoneCount = EventData.GetValue<uint32>("BoneCount");
189     Объявляет — uint32 CurveCount = EventData.GetValue<uint32>("CurveCount");
190     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
191     Объявляет — uint16 LodIndex = EventData.GetValue<uint16>("LodIndex");
193     Объявляет — TArrayView<const float> ComponentToWorldFloatArray = EventData.GetArrayView<float>("ComponentToWorld");
194     Объявляет — TArrayView<const float> PoseFloatArray = EventData.GetArrayView<float>("Pose");
195     Объявляет — TArrayView<const uint32> CurveIds = EventData.GetArrayView<uint32>("CurveIds");
196     Объявляет — TArrayView<const float> CurveValues = EventData.GetArrayView<float>("CurveValues");
197     Вызывает check(CurveIds.Num() == CurveValues.Num())
199     Вызывает AnimationProvider.AppendSkeletalMeshComponent(ComponentId, MeshId, Context.EventTime.AsSeconds(Cycle), 0.0, LodIndex, FrameCounter, ComponentToWorldFloatArray, PoseFloatArray, CurveIds, CurveValues)
200     Выходит из ближайшего цикла или switch — break;
202   Ветка RouteId_SkeletalMeshComponent3
204     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
205     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
207     Объявляет — uint64 ComponentId = EventData.GetValue<uint64>("ComponentId");
208     Объявляет — uint64 MeshId = EventData.GetValue<uint64>("MeshId");
209     Объявляет — uint32 BoneCount = EventData.GetValue<uint32>("BoneCount");
210     Объявляет — uint32 CurveCount = EventData.GetValue<uint32>("CurveCount");
211     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
212     Объявляет — uint16 LodIndex = EventData.GetValue<uint16>("LodIndex");
214     Объявляет — TArrayView<const float> ComponentToWorldFloatArray = EventData.GetArrayView<float>("ComponentToWorld");
215     Объявляет — TArrayView<const float> PoseFloatArray = EventData.GetArrayView<float>("Pose");
216     Объявляет — TArrayView<const uint32> CurveIds = EventData.GetArrayView<uint32>("CurveIds");
217     Объявляет — TArrayView<const float> CurveValues = EventData.GetArrayView<float>("CurveValues");
218     Вызывает check(CurveIds.Num() == CurveValues.Num())
220     Вызывает AnimationProvider.AppendSkeletalMeshComponent(ComponentId, MeshId, Context.EventTime.AsSeconds(Cycle), RecordingTime, LodIndex, FrameCounter, ComponentToWorldFloatArray, PoseFloatArray, CurveIds, CurveValues)
221     Выходит из ближайшего цикла или switch — break;
223   Ветка RouteId_SkeletalMeshComponent4
225     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
226     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
227     Объявляет — bool bIsVisible = EventData.GetValue<bool>("IsVisible", true);
228     Объявляет — uint64 ComponentId = EventData.GetValue<uint64>("ComponentId");
229     Объявляет — uint64 MeshId = EventData.GetValue<uint64>("MeshId");
230     Объявляет — uint32 BoneCount = EventData.GetValue<uint32>("BoneCount");
231     Объявляет — uint32 CurveCount = EventData.GetValue<uint32>("CurveCount");
232     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
233     Объявляет — uint16 LodIndex = EventData.GetValue<uint16>("LodIndex");
235     Объявляет — TArrayView<const float> ComponentToWorldFloatArray = EventData.GetArrayView<float>("ComponentToWorld");
236     Объявляет — TArrayView<const float> PoseFloatArray = EventData.GetArrayView<float>("Pose");
237     Объявляет — TArrayView<const uint32> CurveIds = EventData.GetArrayView<uint32>("CurveIds");
238     Объявляет — TArrayView<const float> CurveValues = EventData.GetArrayView<float>("CurveValues");
239     Вызывает check(CurveIds.Num() == CurveValues.Num())
241     Вызывает AnimationProvider.AppendSkeletalMeshComponent( ComponentId, MeshId, Context.EventTime.AsSeconds(Cycle), RecordingTime, LodIndex, FrameCounter, bIsVisible, ComponentToWorldFloatArray, PoseFloatArray, CurveIds, CurveValues, EventData.GetArrayView<float>("ExternalMorphSetWeights"), EventData.GetArrayView<int32>("ExternalMorphSetWeightCounts"))
255     Выходит из ближайшего цикла или switch — break;
257   Ветка RouteId_Name
259     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
260     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
261     Вызывает AnimationProvider.AppendName(Id, *Name)
262     Выходит из ближайшего цикла или switch — break;
264   Ветка RouteId_SkeletalMeshFrame
266     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
267     Объявляет — uint64 ComponentId = EventData.GetValue<uint64>("ComponentId");
268     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
269     Вызывает AnimationProvider.AppendSkeletalMeshFrame(ComponentId, Context.EventTime.AsSeconds(Cycle), FrameCounter)
270     Выходит из ближайшего цикла или switch — break;
272   Ветка RouteId_AnimGraph
274     Объявляет — uint64 StartCycle = EventData.GetValue<uint64>("StartCycle");
275     Объявляет — uint64 EndCycle = EventData.GetValue<uint64>("EndCycle");
276     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
277     Объявляет — int32 NodeCount = EventData.GetValue<int32>("NodeCount");
278     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
279     Объявляет — uint8 Phase = EventData.GetValue<uint8>("Phase");
280     Вызывает AnimationProvider.AppendAnimGraph(AnimInstanceId, Context.EventTime.AsSeconds(StartCycle), Context.EventTime.AsSeconds(EndCycle), NodeCount, FrameCounter, Phase)
281     Выходит из ближайшего цикла или switch — break;
283   Ветка RouteId_AnimNodeStart
285     Объявляет — uint64 StartCycle = EventData.GetValue<uint64>("StartCycle");
286     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
287     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
288     Объявляет — int32 PreviousNodeId = EventData.GetValue<int32>("PreviousNodeId");
289     Объявляет — FString NodeName = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
290     Объявляет — float Weight = EventData.GetValue<float>("Weight");
291     Объявляет — float RootMotionWeight = EventData.GetValue<float>("RootMotionWeight");
292     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
293     Объявляет — uint8 Phase = EventData.GetValue<uint8>("Phase");
294     Объявляет — FString NodeDisplayName = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("DisplayName", Context);
295     Вызывает AnimationProvider.AppendAnimNodeStart(AnimInstanceId, Context.EventTime.AsSeconds(StartCycle), FrameCounter, NodeId, PreviousNodeId, *NodeName, Weight, RootMotionWeight, *NodeDisplayName, Phase)
296     Выходит из ближайшего цикла или switch — break;
298   Ветка RouteId_AnimNodeAttribute
300     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
301     Объявляет — uint64 SourceAnimInstanceId = EventData.GetValue<uint64>("SourceAnimInstanceId");
302     Объявляет — uint64 TargetAnimInstanceId = EventData.GetValue<uint64>("TargetAnimInstanceId");
303     Объявляет — int32 SourceNodeId = EventData.GetValue<int32>("SourceNodeId");
304     Объявляет — int32 TargetNodeId = EventData.GetValue<int32>("TargetNodeId");
305     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
306     Вызывает AnimationProvider.AppendAnimGraphAttribute(SourceAnimInstanceId, TargetAnimInstanceId, Context.EventTime.AsSeconds(Cycle), SourceNodeId, TargetNodeId, NameId)
307     Выходит из ближайшего цикла или switch — break;
309   Ветка RouteId_AnimNodeValueBool
310   Ветка RouteId_AnimNodeValueInt
311   Ветка RouteId_AnimNodeValueFloat
312   Ветка RouteId_AnimNodeValueVector2D
313   Ветка RouteId_AnimNodeValueVector
314   Ветка RouteId_AnimNodeValueString
315   Ветка RouteId_AnimNodeValueObject
316   Ветка RouteId_AnimNodeValueClass
317   Ветка RouteId_AnimNodeValueAnimNode
319     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
320     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
322     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
323     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
324     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
325     Объявляет — FString Key = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Key", Context);
327     Выбор ветви — switch (RouteId)
329       Ветка RouteId_AnimNodeValueBool
331         Объявляет — bool Value = EventData.GetValue<bool>("Value");
332         Вызывает AnimationProvider.AppendAnimNodeValue(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value)
333         Выходит из ближайшего цикла или switch — break;
335       Ветка RouteId_AnimNodeValueInt
337         Объявляет — int32 Value = EventData.GetValue<int32>("Value");
338         Вызывает AnimationProvider.AppendAnimNodeValue(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value)
339         Выходит из ближайшего цикла или switch — break;
341       Ветка RouteId_AnimNodeValueFloat
343         Объявляет — float Value = EventData.GetValue<float>("Value");
344         Вызывает AnimationProvider.AppendAnimNodeValue(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value)
345         Выходит из ближайшего цикла или switch — break;
347       Ветка RouteId_AnimNodeValueVector2D
349         Объявляет — FVector2D Value(EventData.GetValue<float>("ValueX"), EventData.GetValue<float>("ValueY"));
350         Вызывает AnimationProvider.AppendAnimNodeValue(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value)
351         Выходит из ближайшего цикла или switch — break;
353       Ветка RouteId_AnimNodeValueVector
355         Объявляет — FVector Value(EventData.GetValue<float>("ValueX"), EventData.GetValue<float>("ValueY"), EventData.GetValue<float>("ValueZ"));
356         Вызывает AnimationProvider.AppendAnimNodeValue(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value)
357         Выходит из ближайшего цикла или switch — break;
359       Ветка RouteId_AnimNodeValueString
361         Объявляет — FString Value;
362         Если (!EventData.GetString("Value", Value))
364           Объявляет — int32 KeyLength = EventData.GetValue<uint32>("KeyLength");
365           Записывает в Value значение reinterpret_cast<const TCHAR*>(EventData.GetAttachment()) + KeyLength
367         Вызывает AnimationProvider.AppendAnimNodeValue(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, *Value)
368         Выходит из ближайшего цикла или switch — break;
370       Ветка RouteId_AnimNodeValueObject
372         Объявляет — uint64 Value = EventData.GetValue<uint64>("Value");
373         Вызывает AnimationProvider.AppendAnimNodeValueObject(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value)
374         Выходит из ближайшего цикла или switch — break;
376       Ветка RouteId_AnimNodeValueClass
378         Объявляет — uint64 Value = EventData.GetValue<uint64>("Value");
379         Вызывает AnimationProvider.AppendAnimNodeValueClass(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value)
380         Выходит из ближайшего цикла или switch — break;
382       Ветка RouteId_AnimNodeValueAnimNode
384         Объявляет — int32 Value = EventData.GetValue<int32>("Value");
385         Объявляет — uint64 ValueAnimInstanceId = EventData.GetValue<uint64>("ValueAnimInstanceId");
386         Вызывает AnimationProvider.AppendAnimNodeValueAnimNode(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, FrameCounter, NodeId, *Key, Value, ValueAnimInstanceId)
387         Выходит из ближайшего цикла или switch — break;
390     Выходит из ближайшего цикла или switch — break;
392   Ветка RouteId_AnimSequencePlayer
394     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
395     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
396     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
397     Объявляет — float Position = EventData.GetValue<float>("Position");
398     Объявляет — float Length = EventData.GetValue<float>("Length");
399     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
400     Вызывает AnimationProvider.AppendAnimSequencePlayer(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), NodeId, Position, Length, FrameCounter)
401     Выходит из ближайшего цикла или switch — break;
403   Ветка RouteId_BlendSpacePlayer
405     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
406     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
407     Объявляет — uint64 BlendSpaceId = EventData.GetValue<uint64>("BlendSpaceId");
408     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
409     Объявляет — FVector BlendPosition(EventData.GetValue<float>("PositionX"), EventData.GetValue<float>("PositionY"), EventData.GetValue<float>("PositionZ"));
410     Объявляет — FVector FilteredBlendPosition(EventData.GetValue<float>("FilteredPositionX"), EventData.GetValue<float>("FilteredPositionY"), EventData.GetValue<float>("FilteredPositionZ"));
411     Вызывает AnimationProvider.AppendBlendSpacePlayer(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), NodeId, BlendSpaceId, BlendPosition, FilteredBlendPosition)
412     Выходит из ближайшего цикла или switch — break;
414   Ветка RouteId_StateMachineState
416     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
417     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
418     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
419     Объявляет — int32 StateMachineIndex = EventData.GetValue<int32>("StateMachineIndex");
420     Объявляет — int32 StateIndex = EventData.GetValue<int32>("StateIndex");
421     Объявляет — float StateWeight = EventData.GetValue<float>("StateWeight");
422     Объявляет — float ElapsedTime = EventData.GetValue<float>("ElapsedTime");
423     Вызывает AnimationProvider.AppendStateMachineState(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), NodeId, StateMachineIndex, StateIndex, StateWeight, ElapsedTime)
424     Выходит из ближайшего цикла или switch — break;
426   Ветка RouteId_Notify
428     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
429     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
430     Объявляет — uint64 AssetId = EventData.GetValue<uint64>("AssetId");
431     Объявляет — uint64 NotifyId = EventData.GetValue<uint64>("NotifyId");
432     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
433     Объявляет — float Time = EventData.GetValue<float>("Time");
434     Объявляет — float Duration = EventData.GetValue<float>("Duration");
435     Объявляет — uint8 NotifyEventType = EventData.GetValue<uint8>("NotifyEventType");
436     Вызывает AnimationProvider.AppendNotify(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), 0.0, AssetId, NotifyId, NameId, Time, Duration, (EAnimNotifyMessageType)NotifyEventType)
437     Выходит из ближайшего цикла или switch — break;
439   Ветка RouteId_Notify2
441     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
442     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
443     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
444     Объявляет — uint64 AssetId = EventData.GetValue<uint64>("AssetId");
445     Объявляет — uint64 NotifyId = EventData.GetValue<uint64>("NotifyId");
446     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
447     Объявляет — float Time = EventData.GetValue<float>("Time");
448     Объявляет — float Duration = EventData.GetValue<float>("Duration");
449     Объявляет — uint8 NotifyEventType = EventData.GetValue<uint8>("NotifyEventType");
450     Вызывает AnimationProvider.AppendNotify(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, AssetId, NotifyId, NameId, Time, Duration, (EAnimNotifyMessageType)NotifyEventType)
451     Выходит из ближайшего цикла или switch — break;
453   Ветка RouteId_SyncMarker
455     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
456     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
457     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
458     Вызывает AnimationProvider.AppendNotify(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), 0.0, 0, 0, NameId, 0.0f, 0.0f, EAnimNotifyMessageType::SyncMarker)
459     Выходит из ближайшего цикла или switch — break;
461   Ветка RouteId_SyncMarker2
463     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
464     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
465     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
466     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
467     Вызывает AnimationProvider.AppendNotify(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, 0, 0, NameId, 0.0f, 0.0f, EAnimNotifyMessageType::SyncMarker)
468     Выходит из ближайшего цикла или switch — break;
470   Ветка RouteId_Montage
472     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
473     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
474     Объявляет — uint64 MontageId = EventData.GetValue<uint64>("MontageId");
475     Объявляет — uint32 CurrentSectionNameId = EventData.GetValue<uint32>("CurrentSectionNameId");
476     Объявляет — uint32 NextSectionNameId = EventData.GetValue<uint32>("NextSectionNameId");
477     Объявляет — float Weight = EventData.GetValue<float>("Weight");
478     Объявляет — float DesiredWeight = EventData.GetValue<float>("DesiredWeight");
479     Объявляет — float Position = EventData.GetValue<float>("Position");
480     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
481     Вызывает AnimationProvider.AppendMontage(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), 0.0, MontageId, CurrentSectionNameId, NextSectionNameId, Weight, DesiredWeight, Position, FrameCounter)
482     Выходит из ближайшего цикла или switch — break;
484   Ветка RouteId_Montage2
486     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
487     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
488     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
489     Объявляет — uint64 MontageId = EventData.GetValue<uint64>("MontageId");
490     Объявляет — uint32 CurrentSectionNameId = EventData.GetValue<uint32>("CurrentSectionNameId");
491     Объявляет — uint32 NextSectionNameId = EventData.GetValue<uint32>("NextSectionNameId");
492     Объявляет — float Weight = EventData.GetValue<float>("Weight");
493     Объявляет — float DesiredWeight = EventData.GetValue<float>("DesiredWeight");
494     Объявляет — float Position = EventData.GetValue<float>("Position");
495     Объявляет — uint16 FrameCounter = EventData.GetValue<uint16>("FrameCounter");
496     Вызывает AnimationProvider.AppendMontage(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, MontageId, CurrentSectionNameId, NextSectionNameId, Weight, DesiredWeight, Position, FrameCounter)
497     Выходит из ближайшего цикла или switch — break;
499   Ветка RouteId_Sync
501     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
502     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
503     Объявляет — int32 SourceNodeId = EventData.GetValue<int32>("SourceNodeId");
504     Объявляет — uint32 GroupNameId = EventData.GetValue<uint32>("GroupNameId");
505     Вызывает AnimationProvider.AppendSync(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), SourceNodeId, GroupNameId)
506     Выходит из ближайшего цикла или switch — break;
508   Ветка RouteId_PoseWatch
510     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
511     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
512     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
513     Объявляет — uint64 PoseWatchId = EventData.GetValue<uint64>("PoseWatchId");
514     Объявляет — bool bIsEnabled = EventData.GetValue<bool>("bIsEnabled");
515     Объявляет — TArrayView<const float> WorldTransformFloatArray = EventData.GetArrayView<float>("WorldTransform");
516     Объявляет — TArrayView<const uint16> RequiredBonesIntArray = EventData.GetArrayView<uint16>("RequiredBones");
517     Объявляет — TArrayView<const float> BoneTransformsFloatArray = EventData.GetArrayView<float>("BoneTransforms");
518     Вызывает AnimationProvider.AppendPoseWatch(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, PoseWatchId, BoneTransformsFloatArray, RequiredBonesIntArray, WorldTransformFloatArray, bIsEnabled)
519     Выходит из ближайшего цикла или switch — break;
521   Ветка RouteId_PoseWatch2
523     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
524     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
525     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
526     Объявляет — uint64 ComponentId = EventData.GetValue<uint64>("ComponentId");
527     Объявляет — uint64 PoseWatchId = EventData.GetValue<uint64>("PoseWatchId");
528     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
529     Объявляет — uint32 Color = EventData.GetValue<uint32>("Color");
530     Объявляет — bool bIsEnabled = EventData.GetValue<bool>("bIsEnabled");
531     Объявляет — TArrayView<const float> WorldTransformFloatArray = EventData.GetArrayView<float>("WorldTransform");
532     Объявляет — TArrayView<const uint16> RequiredBonesIntArray = EventData.GetArrayView<uint16>("RequiredBones");
533     Объявляет — TArrayView<const float> BoneTransformsFloatArray = EventData.GetArrayView<float>("BoneTransforms");
534     Объявляет — TArrayView<const uint32> CurveIds = EventData.GetArrayView<uint32>("CurveIds");
535     Объявляет — TArrayView<const float> CurveValues = EventData.GetArrayView<float>("CurveValues");
536     Вызывает check(CurveIds.Num() == CurveValues.Num())
538     Вызывает AnimationProvider.AppendPoseWatch(ComponentId, AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, PoseWatchId, NameId, FColor(Color), BoneTransformsFloatArray, CurveIds, CurveValues, RequiredBonesIntArray, WorldTransformFloatArray, bIsEnabled)
539     Выходит из ближайшего цикла или switch — break;
541   Ветка RouteId_Inertialization
543     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
544     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
545     Объявляет — uint64 AnimInstanceId = EventData.GetValue<uint64>("AnimInstanceId");
546     Объявляет — int32 NodeId = EventData.GetValue<int32>("NodeId");
547     Объявляет — float Weight = EventData.GetValue<float>("Weight");
548     Объявляет — EInertializationType Type = static_cast<EInertializationType>(EventData.GetValue<uint8>("Type"));
550     Вызывает AnimationProvider.AppendInertialization(AnimInstanceId, Context.EventTime.AsSeconds(Cycle), RecordingTime, NodeId, Weight, Type)
551     Выходит из ближайшего цикла или switch — break;
555 Возвращает true
```

<a id="sym-62022"></a>

## FAnimationAnalyzer::FAnimationAnalyzer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationAnalyzer.h, строка 14 · prototype

```
FAnimationAnalyzer::FAnimationAnalyzer(TraceServices::IAnalysisSession & InSession,FAnimationProvider & InAnimationProvider)
```

[Разбор связанной реализации](symbols-0063.md#sym-62019)

<a id="sym-62023"></a>

## FAnimationAnalyzer::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationAnalyzer.h, строка 16 · prototype

```
void FAnimationAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62020)

<a id="sym-62024"></a>

## FAnimationAnalyzer::OnAnalysisEnd

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationAnalyzer.h, строка 17 · function

```
void FAnimationAnalyzer::OnAnalysisEnd()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-62025"></a>

## FAnimationAnalyzer::OnEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationAnalyzer.h, строка 18 · prototype

```
bool FAnimationAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62021)

<a id="sym-62026"></a>

## FAnimationProvider::FAnimationProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 17 · function

```
FAnimationProvider::FAnimationProvider(TraceServices::IAnalysisSession & InSession,FGameplayProvider & InGameplayProvider)
```

AST · строки 17–28

```
18 Инициализирует — : Session(InSession) , GameplayProvider(InGameplayProvider) , SkeletalMeshPoseTransforms(InSession.GetLinearAllocator(), 256) , SkeletalMeshCurves(InSession.GetLinearAllocator(), 256) , ExternalMorphWeights(InSession.GetLinearAllocator(), 256) , SkeletalMeshParentIndices(InSession.GetLinearAllocator(), 256) , PoseWatchRequiredBones(InSession.GetLinearAllocator(), 256) , bHasAnyData(false)
27 Вызывает GameplayProvider.OnObjectEndPlay().AddRaw(this, &FAnimationProvider::HandleObjectEndPlay)
```

<a id="sym-62027"></a>

## FAnimationProvider::UpdateSessionDurationSeconds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 30 · function

```
void FAnimationProvider::UpdateSessionDurationSeconds(const double InTime) const
```

AST · строки 30–34

```
32 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
33 Вызывает Session.UpdateDurationSeconds(InTime)
```

<a id="sym-62028"></a>

## FAnimationProvider::EnumerateSkeletalMeshPoseTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 36 · function

```
void FAnimationProvider::EnumerateSkeletalMeshPoseTimelines(TFunctionRef<void (uint64 ObjectId,const SkeletalMeshPoseTimeline &)> Callback) const
```

AST · строки 36–48

```
38 Вызывает ReadAccessCheck()
40 Перебор — for(auto& IndexMapping : ObjectIdToSkeletalMeshPoseTimelines)
42   Объявляет — const TSharedPtr<FSkeletalMeshTimelineStorage>& TimelineStorage = SkeletalMeshPoseTimelineStorage[IndexMapping.Value];
43   Если (TimelineStorage->Timeline.IsValid())
45     Вызывает Callback(IndexMapping.Key, *TimelineStorage->Timeline)
```

<a id="sym-62029"></a>

## FAnimationProvider::ReadSkeletalMeshPoseTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 50 · function

```
bool FAnimationProvider::ReadSkeletalMeshPoseTimeline(uint64 InObjectId,TFunctionRef<void (const SkeletalMeshPoseTimeline &,bool)> Callback) const
```

AST · строки 50–66

```
52 Вызывает ReadAccessCheck()
54 Объявляет — const uint32* IndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InObjectId);
55 Если (IndexPtr != nullptr)
57   Если (*IndexPtr < uint32(SkeletalMeshPoseTimelineStorage.Num()))
59     Объявляет — const TSharedRef<FSkeletalMeshTimelineStorage>& SkeletalMeshTimelineStorage = SkeletalMeshPoseTimelineStorage[*IndexPtr];
60     Вызывает Callback(*SkeletalMeshTimelineStorage->Timeline, SkeletalMeshTimelineStorage->AllCurveIds.Num() > 0)
61     Возвращает true
65 Возвращает false
```

<a id="sym-62030"></a>

## FAnimationProvider::GetSkeletalMeshComponentSpacePose

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 68 · function

```
void FAnimationProvider::GetSkeletalMeshComponentSpacePose(const FSkeletalMeshPoseMessage & InMessage,const FSkeletalMeshInfo & InMeshInfo,FTransform & OutComponentToWorld,TArray<FTransform> & OutTransforms) const
```

AST · строки 68–88

```
70 Вызывает ReadAccessCheck()
72 Если (InMeshInfo.BoneCount == InMessage.NumTransforms)
75   Вызывает OutTransforms.SetNumUninitialized(InMessage.NumTransforms)
78   Записывает в OutComponentToWorld значение InMessage.ComponentToWorld
79   Объявляет — uint64 StartTransformIndex = InMessage.TransformStartIndex;
80   Объявляет — uint64 EndTransformIndex = InMessage.TransformStartIndex + InMessage.NumTransforms;
81   Объявляет — uint64 SourceTransformIndex;
82   Объявляет — int32 TargetTransformIndex = 0;
83   Цикл — for(SourceTransformIndex = StartTransformIndex; SourceTransformIndex < EndTransformIndex; ++SourceTransformIndex, ++TargetTransformIndex)
85     Записывает в OutTransforms[TargetTransformIndex] значение SkeletalMeshPoseTransforms[SourceTransformIndex]
```

<a id="sym-62031"></a>

## FAnimationProvider::GetPoseWatchData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 90 · function

```
void FAnimationProvider::GetPoseWatchData(const FPoseWatchMessage & InMessage,TArray<FTransform> & BoneTransforms,TArray<uint16> & RequiredBones) const
```

AST · строки 90–122

```
92 Вызывает ReadAccessCheck()
95 Вызывает BoneTransforms.Empty()
96 Вызывает BoneTransforms.SetNumUninitialized(InMessage.NumBoneTransforms)
98 Вызывает RequiredBones.Empty()
99 Вызывает RequiredBones.SetNumUninitialized(InMessage.NumRequiredBones)
103 Объявляет — uint64 StartTransformIndex = InMessage.BoneTransformsStartIndex;
104 Объявляет — uint64 EndTransformIndex = InMessage.BoneTransformsStartIndex + InMessage.NumBoneTransforms;
105 Объявляет — int32 TargetTransformIndex = 0;
106 Цикл — for (uint64 SourceTransformIndex = StartTransformIndex; SourceTransformIndex < EndTransformIndex; ++SourceTransformIndex, ++TargetTransformIndex)
108   Записывает в BoneTransforms[TargetTransformIndex] значение SkeletalMeshPoseTransforms[SourceTransformIndex]
114 Объявляет — uint64 StartIndex = InMessage.RequiredBonesStartIndex;
115 Объявляет — uint64 EndIndex = InMessage.RequiredBonesStartIndex + InMessage.NumRequiredBones;
116 Объявляет — int32 TargetIndex = 0;
117 Цикл — for (uint64 SourceIndex = StartIndex; SourceIndex < EndIndex; ++SourceIndex, ++TargetIndex)
119   Записывает в RequiredBones[TargetIndex] значение PoseWatchRequiredBones[SourceIndex]
```

<a id="sym-62032"></a>

## FAnimationProvider::EnumerateSkeletalMeshCurveIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 124 · function

```
void FAnimationProvider::EnumerateSkeletalMeshCurveIds(uint64 InObjectId,TFunctionRef<void (uint32)> Callback) const
```

AST · строки 124–140

```
126 Вызывает ReadAccessCheck()
128 Объявляет — const uint32* IndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InObjectId);
129 Если (IndexPtr != nullptr)
131   Если (*IndexPtr < uint32(SkeletalMeshPoseTimelineStorage.Num()))
133     Объявляет — const TSharedRef<FSkeletalMeshTimelineStorage>& TimelineStorage = SkeletalMeshPoseTimelineStorage[*IndexPtr];
134     Перебор — for(uint32 Id : TimelineStorage->AllCurveIds)
136       Вызывает Callback(Id)
```

<a id="sym-62033"></a>

## FAnimationProvider::EnumerateSkeletalMeshCurves

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 142 · function

```
void FAnimationProvider::EnumerateSkeletalMeshCurves(const FSkeletalMeshPoseMessage & InMessage,TFunctionRef<void (const FSkeletalMeshNamedCurve &)> Callback) const
```

AST · строки 142–153

```
144 Вызывает ReadAccessCheck()
146 Объявляет — uint64 StartCurveIndex = InMessage.CurveStartIndex;
147 Объявляет — uint64 EndCurveIndex = InMessage.CurveStartIndex + InMessage.NumCurves;
149 Цикл — for(uint64 CurveIndex = StartCurveIndex; CurveIndex < EndCurveIndex; ++CurveIndex)
151   Вызывает Callback(SkeletalMeshCurves[CurveIndex])
```

<a id="sym-62034"></a>

## FAnimationProvider::EnumeratePoseWatchCurves

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 155 · function

```
void FAnimationProvider::EnumeratePoseWatchCurves(const FPoseWatchMessage & InMessage,TFunctionRef<void (const FSkeletalMeshNamedCurve &)> Callback) const
```

AST · строки 155–166

```
157 Вызывает ReadAccessCheck()
159 Объявляет — uint64 StartCurveIndex = InMessage.CurveStartIndex;
160 Объявляет — uint64 EndCurveIndex = InMessage.CurveStartIndex + InMessage.NumCurves;
162 Цикл — for(uint64 CurveIndex = StartCurveIndex; CurveIndex < EndCurveIndex; ++CurveIndex)
164   Вызывает Callback(SkeletalMeshCurves[CurveIndex])
```

<a id="sym-62035"></a>

## FAnimationProvider::EnumerateExternalMorphSets

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 168 · function

```
void FAnimationProvider::EnumerateExternalMorphSets(const FSkeletalMeshPoseMessage & InMessage,TFunctionRef<void (const FExternalMorphWeightMessage &)> Callback) const
```

AST · строки 168–178

```
170 Вызывает ReadAccessCheck()
172 Объявляет — const uint64 StartIndex = InMessage.ExternalMorphStartIndex;
173 Объявляет — const uint64 EndIndex = StartIndex + InMessage.NumExternalMorphSets;
174 Цикл — for (uint64 Index = StartIndex; Index < EndIndex; ++Index)
176   Вызывает Callback(ExternalMorphWeights[Index])
```

<a id="sym-62036"></a>

## FAnimationProvider::EnumerateTickRecordIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 180 · function

```
void FAnimationProvider::EnumerateTickRecordIds(uint64 InObjectId,TFunctionRef<void (uint64,int32)> Callback) const
```

AST · строки 180–196

```
182 Вызывает ReadAccessCheck()
184 Объявляет — const uint32* IndexPtr = ObjectIdToTickRecordTimelineStorage.Find(InObjectId);
185 Если (IndexPtr != nullptr)
187   Если (*IndexPtr < uint32(TickRecordTimelineStorage.Num()))
189     Объявляет — const TSharedRef<FTickRecordTimelineStorage>& TimelineStorage = TickRecordTimelineStorage[*IndexPtr];
190     Перебор — for (auto AssetIdPair : TimelineStorage->AssetIdAndPlayers)
192       Вызывает Callback(AssetIdPair.Key, AssetIdPair.Value)
```

<a id="sym-62037"></a>

## FAnimationProvider::ReadTickRecordTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 198 · function

```
bool FAnimationProvider::ReadTickRecordTimeline(uint64 InObjectId,TFunctionRef<void (const TickRecordTimeline &)> Callback) const
```

AST · строки 198–213

```
200 Вызывает ReadAccessCheck()
202 Объявляет — const uint32* IndexPtr = ObjectIdToTickRecordTimelineStorage.Find(InObjectId);
203 Если (IndexPtr != nullptr)
205   Если (*IndexPtr < uint32(TickRecordTimelineStorage.Num()))
207     Вызывает Callback(*TickRecordTimelineStorage[*IndexPtr]->Timeline.Get())
208     Возвращает true
212 Возвращает false
```

<a id="sym-62038"></a>

## FAnimationProvider::ReadInertializationTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 215 · function

```
bool FAnimationProvider::ReadInertializationTimeline(uint64 InObjectId,TFunctionRef<void (const InertializationTimeline &)> Callback) const
```

AST · строки 215–230

```
217 Вызывает ReadAccessCheck()
219 Объявляет — const uint32* IndexPtr = ObjectIdToInertializationTimelines.Find(InObjectId);
220 Если (IndexPtr != nullptr)
222   Если (*IndexPtr < uint32(InertializationTimelineStorage.Num()))
224     Вызывает Callback(*InertializationTimelineStorage[*IndexPtr]->Timeline.Get())
225     Возвращает true
229 Возвращает false
```

<a id="sym-62039"></a>

## FAnimationProvider::EnumerateInertializationNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 232 · function

```
void FAnimationProvider::EnumerateInertializationNodes(uint64 InObjectId,TFunctionRef<void (int32 NodeId,EInertializationType Type)> Callback) const
```

AST · строки 232–247

```
234 Вызывает ReadAccessCheck()
236 Объявляет — const uint32* IndexPtr = ObjectIdToInertializationTimelines.Find(InObjectId);
237 Если (IndexPtr != nullptr)
239   Если (*IndexPtr < uint32(InertializationTimelineStorage.Num()))
241     Перебор — for(auto& Entry : InertializationTimelineStorage[*IndexPtr]->NodeTypes)
243       Вызывает Callback(Entry.Key, Entry.Value)
```

<a id="sym-62040"></a>

## FAnimationProvider::EnumerateAnimGraphTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 249 · function

```
void FAnimationProvider::EnumerateAnimGraphTimelines(TFunctionRef<void (uint64 ObjectId,const AnimGraphTimeline &)> Callback) const
```

AST · строки 249–257

```
251 Вызывает ReadAccessCheck()
253 Перебор — for(auto& IndexMapping : ObjectIdToAnimGraphTimelines)
255   Вызывает Callback(IndexMapping.Key, AnimGraphTimelines[IndexMapping.Value].Get())
```

<a id="sym-62041"></a>

## FAnimationProvider::ReadAnimGraphTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 259 · function

```
bool FAnimationProvider::ReadAnimGraphTimeline(uint64 InObjectId,TFunctionRef<void (const AnimGraphTimeline &)> Callback) const
```

AST · строки 259–274

```
261 Вызывает ReadAccessCheck()
263 Объявляет — const uint32* IndexPtr = ObjectIdToAnimGraphTimelines.Find(InObjectId);
264 Если (IndexPtr != nullptr)
266   Если (*IndexPtr < uint32(AnimGraphTimelines.Num()))
268     Вызывает Callback(*AnimGraphTimelines[*IndexPtr])
269     Возвращает true
273 Возвращает false
```

<a id="sym-62042"></a>

## FAnimationProvider::ReadAnimNodesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 276 · function

```
bool FAnimationProvider::ReadAnimNodesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNodesTimeline &)> Callback) const
```

AST · строки 276–291

```
278 Вызывает ReadAccessCheck()
280 Объявляет — const uint32* IndexPtr = ObjectIdToAnimNodeTimelines.Find(InObjectId);
281 Если (IndexPtr != nullptr)
283   Если (*IndexPtr < uint32(AnimNodeTimelines.Num()))
285     Вызывает Callback(*AnimNodeTimelines[*IndexPtr])
286     Возвращает true
290 Возвращает false
```

<a id="sym-62043"></a>

## FAnimationProvider::ReadAnimNodeValuesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 293 · function

```
bool FAnimationProvider::ReadAnimNodeValuesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNodeValuesTimeline &)> Callback) const
```

AST · строки 293–308

```
295 Вызывает ReadAccessCheck()
297 Объявляет — const uint32* IndexPtr = ObjectIdToAnimNodeValueTimelines.Find(InObjectId);
298 Если (IndexPtr != nullptr)
300   Если (*IndexPtr < uint32(AnimNodeValueTimelines.Num()))
302     Вызывает Callback(*AnimNodeValueTimelines[*IndexPtr])
303     Возвращает true
307 Возвращает false
```

<a id="sym-62044"></a>

## FAnimationProvider::ReadAnimAttributesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 310 · function

```
bool FAnimationProvider::ReadAnimAttributesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimAttributeTimeline &)> Callback) const
```

AST · строки 310–325

```
312 Вызывает ReadAccessCheck()
314 Объявляет — const uint32* IndexPtr = ObjectIdToAnimAttributeTimelines.Find(InObjectId);
315 Если (IndexPtr != nullptr)
317   Если (*IndexPtr < uint32(AnimAttributeTimelines.Num()))
319     Вызывает Callback(*AnimAttributeTimelines[*IndexPtr])
320     Возвращает true
324 Возвращает false
```

<a id="sym-62045"></a>

## FAnimationProvider::ReadAnimSequencePlayersTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 327 · function

```
bool FAnimationProvider::ReadAnimSequencePlayersTimeline(uint64 InObjectId,TFunctionRef<void (const AnimSequencePlayersTimeline &)> Callback) const
```

AST · строки 327–342

```
329 Вызывает ReadAccessCheck()
331 Объявляет — const uint32* IndexPtr = ObjectIdToAnimSequencePlayerTimelines.Find(InObjectId);
332 Если (IndexPtr != nullptr)
334   Если (*IndexPtr < uint32(AnimSequencePlayerTimelines.Num()))
336     Вызывает Callback(*AnimSequencePlayerTimelines[*IndexPtr])
337     Возвращает true
341 Возвращает false
```

<a id="sym-62046"></a>

## FAnimationProvider::ReadAnimBlendSpacePlayersTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 344 · function

```
bool FAnimationProvider::ReadAnimBlendSpacePlayersTimeline(uint64 InObjectId,TFunctionRef<void (const BlendSpacePlayersTimeline &)> Callback) const
```

AST · строки 344–359

```
346 Вызывает ReadAccessCheck()
348 Объявляет — const uint32* IndexPtr = ObjectIdToBlendSpacePlayerTimelines.Find(InObjectId);
349 Если (IndexPtr != nullptr)
351   Если (*IndexPtr < uint32(BlendSpacePlayerTimelines.Num()))
353     Вызывает Callback(*BlendSpacePlayerTimelines[*IndexPtr])
354     Возвращает true
358 Возвращает false
```

<a id="sym-62047"></a>

## FAnimationProvider::ReadStateMachinesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 361 · function

```
bool FAnimationProvider::ReadStateMachinesTimeline(uint64 InObjectId,TFunctionRef<void (const StateMachinesTimeline &)> Callback) const
```

AST · строки 361–376

```
363 Вызывает ReadAccessCheck()
365 Объявляет — const uint32* IndexPtr = ObjectIdToStateMachineTimelines.Find(InObjectId);
366 Если (IndexPtr != nullptr)
368   Если (*IndexPtr < uint32(StateMachineTimelines.Num()))
370     Вызывает Callback(*StateMachineTimelines[*IndexPtr])
371     Возвращает true
375 Возвращает false
```

<a id="sym-62048"></a>

## FAnimationProvider::ReadNotifyTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 378 · function

```
bool FAnimationProvider::ReadNotifyTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNotifyTimeline &)> Callback) const
```

AST · строки 378–393

```
380 Вызывает ReadAccessCheck()
382 Объявляет — const uint32* IndexPtr = ObjectIdToAnimNotifyTimelines.Find(InObjectId);
383 Если (IndexPtr != nullptr)
385   Если (*IndexPtr < uint32(AnimNotifyTimelines.Num()))
387     Вызывает Callback(*AnimNotifyTimelines[*IndexPtr])
388     Возвращает true
392 Возвращает false
```

<a id="sym-62049"></a>

## FAnimationProvider::EnumerateNotifyStateTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 395 · function

```
void FAnimationProvider::EnumerateNotifyStateTimelines(uint64 InObjectId,TFunctionRef<void (uint64,const AnimNotifyTimeline &)> Callback) const
```

AST · строки 395–411

```
397 Вызывает ReadAccessCheck()
399 Объявляет — const uint32* IndexPtr = ObjectIdToAnimNotifyStateTimelines.Find(InObjectId);
400 Если (IndexPtr != nullptr)
402   Если (*IndexPtr < uint32(AnimNotifyStateTimelineStorage.Num()))
404     Объявляет — const TSharedRef<FAnimNotifyStateTimelineStorage>& TimelineStorage = AnimNotifyStateTimelineStorage[*IndexPtr];
405     Перебор — for(auto NotifyIdPair : TimelineStorage->NotifyIdToAnimNotifyStateTimeline)
407       Вызывает Callback(NotifyIdPair.Key, TimelineStorage->Timelines[NotifyIdPair.Value].Get())
```

<a id="sym-62050"></a>

## FAnimationProvider::ReadMontageTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 413 · function

```
bool FAnimationProvider::ReadMontageTimeline(uint64 InObjectId,TFunctionRef<void (const AnimMontageTimeline &)> Callback) const
```

AST · строки 413–428

```
415 Вызывает ReadAccessCheck()
417 Объявляет — const uint32* IndexPtr = ObjectIdToAnimMontageTimelines.Find(InObjectId);
418 Если (IndexPtr != nullptr)
420   Если (*IndexPtr < uint32(AnimMontageTimelineStorage.Num()))
422     Вызывает Callback(*AnimMontageTimelineStorage[*IndexPtr]->Timeline.Get())
423     Возвращает true
427 Возвращает false
```

<a id="sym-62051"></a>

## FAnimationProvider::EnumerateMontageIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 430 · function

```
void FAnimationProvider::EnumerateMontageIds(uint64 InObjectId,TFunctionRef<void (uint64)> Callback) const
```

AST · строки 430–446

```
432 Вызывает ReadAccessCheck()
434 Объявляет — const uint32* IndexPtr = ObjectIdToAnimMontageTimelines.Find(InObjectId);
435 Если (IndexPtr != nullptr)
437   Если (*IndexPtr < uint32(AnimMontageTimelineStorage.Num()))
439     Объявляет — const TSharedRef<FMontageTimelineStorage>& TimelineStorage = AnimMontageTimelineStorage[*IndexPtr];
440     Перебор — for(uint64 Id : TimelineStorage->AllMontageIds)
442       Вызывает Callback(Id)
```

<a id="sym-62052"></a>

## FAnimationProvider::ReadAnimSyncTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 448 · function

```
bool FAnimationProvider::ReadAnimSyncTimeline(uint64 InObjectId,TFunctionRef<void (const AnimSyncTimeline &)> Callback) const
```

AST · строки 448–463

```
450 Вызывает ReadAccessCheck()
452 Объявляет — const uint32* IndexPtr = ObjectIdToAnimSyncTimelines.Find(InObjectId);
453 Если (IndexPtr != nullptr)
455   Если (*IndexPtr < uint32(AnimSyncTimelines.Num()))
457     Вызывает Callback(*AnimSyncTimelines[*IndexPtr])
458     Возвращает true
462 Возвращает false
```

<a id="sym-62053"></a>

## FAnimationProvider::ReadPoseWatchTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 465 · function

```
bool FAnimationProvider::ReadPoseWatchTimeline(uint64 InObjectId,TFunctionRef<void (const PoseWatchTimeline &)> Callback) const
```

AST · строки 465–480

```
467 Вызывает ReadAccessCheck()
469 Объявляет — const uint32* IndexPtr = ObjectIdToPoseWatchTimelines.Find(InObjectId);
470 Если (IndexPtr != nullptr)
472   Если (*IndexPtr < uint32(PoseWatchTimelines.Num()))
474     Вызывает Callback(*PoseWatchTimelines[*IndexPtr])
475     Возвращает true
479 Возвращает false
```

<a id="sym-62054"></a>

## FAnimationProvider::FindSkeletalMeshInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 482 · function

```
const FSkeletalMeshInfo * FAnimationProvider::FindSkeletalMeshInfo(uint64 InObjectId) const
```

AST · строки 482–496

```
484 Вызывает ReadAccessCheck()
486 Объявляет — const uint32* IndexPtr = SkeletalMeshIdToIndexMap.Find(InObjectId);
487 Если (IndexPtr != nullptr)
489   Если (*IndexPtr < uint32(SkeletalMeshInfos.Num()))
491     Возвращает &SkeletalMeshInfos[*IndexPtr]
495 Возвращает nullptr
```

<a id="sym-62055"></a>

## FAnimationProvider::FindAnimNodeInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 498 · function

```
const FAnimNodeInfo * FAnimationProvider::FindAnimNodeInfo(int32 InAnimNodeId,uint64 InAnimInstanceId) const
```

AST · строки 498–512

```
500 Вызывает ReadAccessCheck()
502 Объявляет — const uint32* IndexPtr = AnimNodeIdToIndexMap.Find({ InAnimNodeId, InAnimInstanceId });
503 Если (IndexPtr != nullptr)
505   Если (*IndexPtr < uint32(AnimNodeInfos.Num()))
507     Возвращает &AnimNodeInfos[*IndexPtr]
511 Возвращает nullptr
```

<a id="sym-62056"></a>

## FAnimationProvider::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 514 · function

```
const TCHAR * FAnimationProvider::GetName(uint32 InId) const
```

AST · строки 514–526

```
516 Вызывает ReadAccessCheck()
518 Объявляет — const TCHAR* const* FoundName = NameMap.Find(InId);
519 Если (FoundName != nullptr)
521   Возвращает *FoundName
524 Объявляет — static FText UnknownText(LOCTEXT("UnknownName", "Unknown"));
525 Возвращает *UnknownText.ToString()
```

<a id="sym-62057"></a>

## FAnimationProvider::FormatNodeKeyValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 528 · function

```
FText FAnimationProvider::FormatNodeKeyValue(const FAnimNodeValueMessage & InMessage) const
```

AST · строки 528–533

```
530 Вызывает ReadAccessCheck()
532 Возвращает FText::Format(LOCTEXT("KeyValueFormat", "{0} = {1}"), FText::FromString(InMessage.Key), FormatNodeValue(InMessage))
```

<a id="sym-62058"></a>

## FAnimationProvider::FormatNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 535 · function

```
FText FAnimationProvider::FormatNodeValue(const FAnimNodeValueMessage & InMessage) const
```

AST · строки 535–584

```
537 Вызывает ReadAccessCheck()
539 Объявляет — FText Text;
541 Выбор ветви — switch(InMessage.Value.Type)
543   Ветка EAnimNodeValueType::Bool
544     Записывает в Text значение InMessage.Value.Bool.bValue ? LOCTEXT("True", "true") : LOCTEXT("False", "false")
545     Выходит из ближайшего цикла или switch — break;
546   Ветка EAnimNodeValueType::Int32
547     Записывает в Text значение FText::AsNumber(InMessage.Value.Int32.Value)
548     Выходит из ближайшего цикла или switch — break;
549   Ветка EAnimNodeValueType::Float
550     Записывает в Text значение FText::AsNumber(InMessage.Value.Float.Value)
551     Выходит из ближайшего цикла или switch — break;
552   Ветка EAnimNodeValueType::Vector2D
553     Записывает в Text значение FText::Format(LOCTEXT("Vector2Format", "({0}, {1})"), FText::AsNumber(InMessage.Value.Vector.Value.X), FText::AsNumber(InMessage.Value.Vector.Value.Y))
554     Выходит из ближайшего цикла или switch — break;
555   Ветка EAnimNodeValueType::Vector
556     Записывает в Text значение FText::Format(LOCTEXT("VectorFormat", "({0}, {1}, {2})"), FText::AsNumber(InMessage.Value.Vector.Value.X), FText::AsNumber(InMessage.Value.Vector.Value.Y), FText::AsNumber(InMessage.Value.Vector.Value.Z))
557     Выходит из ближайшего цикла или switch — break;
558   Ветка EAnimNodeValueType::String
559     Записывает в Text значение FText::FromString(InMessage.Value.String.Value)
560     Выходит из ближайшего цикла или switch — break;
561   Ветка EAnimNodeValueType::Object
563     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(GameplayProvider);
564     Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider.GetObjectInfo(InMessage.Value.Object.Value);
565     Записывает в Text значение FText::FromString(ObjectInfo.Name)
566     Выходит из ближайшего цикла или switch — break;
568   Ветка EAnimNodeValueType::Class
570     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(GameplayProvider);
571     Объявляет — const FClassInfo& ClassInfo = GameplayProvider.GetClassInfo(InMessage.Value.Class.Value);
572     Записывает в Text значение FText::FromString(ClassInfo.PathName)
573     Выходит из ближайшего цикла или switch — break;
575   Ветка EAnimNodeValueType::AnimNode
577     Объявляет — const FAnimNodeInfo* AnimNodeInfo = FindAnimNodeInfo(InMessage.Value.AnimNode.Value, InMessage.Value.AnimNode.AnimInstanceId);
578     Записывает в Text значение FText::FromString(AnimNodeInfo ? AnimNodeInfo->Name : TEXT(""))
579     Выходит из ближайшего цикла или switch — break;
583 Возвращает Text
```

<a id="sym-62059"></a>

## FAnimationProvider::HasExternalMorphSets

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 586 · function

```
bool FAnimationProvider::HasExternalMorphSets(uint64 InObjectId) const
```

AST · строки 586–602

```
589 Вызывает ReadAccessCheck()
591 Объявляет — const uint32* IndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InObjectId);
592 Если (IndexPtr != nullptr)
594   Если (*IndexPtr < uint32(SkeletalMeshPoseTimelineStorage.Num()))
596     Объявляет — const TSharedRef<FSkeletalMeshTimelineStorage>& SkeletalMeshTimelineStorage = SkeletalMeshPoseTimelineStorage[*IndexPtr];
597     Возвращает (SkeletalMeshTimelineStorage->NumExternalMorphSets > 0)
601 Возвращает false
```

<a id="sym-62060"></a>

## FAnimationProvider::HasAnyData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 604 · function

```
bool FAnimationProvider::HasAnyData() const
```

AST · строки 604–609

```
606 Вызывает ReadAccessCheck()
608 Возвращает bHasAnyData
```

<a id="sym-62061"></a>

## FAnimationProvider::AppendTickRecord

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 611 · function

```
void FAnimationProvider::AppendTickRecord(uint64 InAnimInstanceId,double InProfileTime,double InRecordingTime,uint64 InAssetId,int32 InNodeId,float InBlendWeight,float InPlaybackTime,float InRootMotionWeight,float InPlayRate,float InBlendSpacePositionX,float InBlendSpacePositionY,float InBlendSpaceFilteredPositionX,float InBlendSpaceFilteredPositionY,uint16 InFrameCounter,bool bInLooping,bool bInIsBlendSpace)
```

AST · строки 611–655

```
613 Вызывает EditAccessCheck()
615 Записывает в bHasAnyData значение true
617 Объявляет — TSharedPtr<FTickRecordTimelineStorage> TimelineStorage;
618 Объявляет — uint32* TimelineStorageIndexPtr = ObjectIdToTickRecordTimelineStorage.Find(InAnimInstanceId);
619 Если (TimelineStorageIndexPtr != nullptr)
621   Записывает в TimelineStorage значение TickRecordTimelineStorage[*TimelineStorageIndexPtr]
623 Иначе
625   Вызывает ObjectIdToTickRecordTimelineStorage.Add(InAnimInstanceId, TickRecordTimelineStorage.Num())
626   Записывает в TimelineStorage значение TickRecordTimelineStorage.Add_GetRef(MakeShared<FTickRecordTimelineStorage>())
627   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TPointTimeline<FTickRecordMessage>>(Session.GetLinearAllocator())
628   Вызывает TimelineStorage->Timeline->SetEnumerateOutsideRange(true)
631 Вызывает check(TimelineStorage.IsValid())
633 Вызывает TimelineStorage->AssetIdAndPlayers.Add(TTuple<uint64, int32>(InAssetId, InNodeId))
635 Объявляет — FTickRecordMessage Message;
636 Записывает в Message.AnimInstanceId значение InAnimInstanceId
637 Записывает в Message.AssetId значение InAssetId
638 Записывает в Message.RecordingTime значение InRecordingTime
639 Записывает в Message.NodeId значение InNodeId
640 Записывает в Message.BlendWeight значение InBlendWeight
641 Записывает в Message.PlaybackTime значение InPlaybackTime
642 Записывает в Message.RootMotionWeight значение InRootMotionWeight
643 Записывает в Message.PlayRate значение InPlayRate
644 Записывает в Message.BlendSpacePositionX значение InBlendSpacePositionX
645 Записывает в Message.BlendSpacePositionY значение InBlendSpacePositionY
646 Записывает в Message.BlendSpaceFilteredPositionX значение InBlendSpaceFilteredPositionX
647 Записывает в Message.BlendSpaceFilteredPositionY значение InBlendSpaceFilteredPositionY
648 Записывает в Message.FrameCounter значение InFrameCounter
649 Записывает в Message.bLooping значение bInLooping
650 Записывает в Message.bIsBlendSpace значение bInIsBlendSpace
652 Вызывает TimelineStorage->Timeline->AppendEvent(InProfileTime, Message)
654 Вызывает UpdateSessionDurationSeconds(InProfileTime)
```

<a id="sym-62062"></a>

## FAnimationProvider::AppendTickRecord

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 657 · function

```
void FAnimationProvider::AppendTickRecord(uint64 InAnimInstanceId,double InProfileTime,double InRecordingTime,uint64 InAssetId,int32 InNodeId,float InBlendWeight,float InPlaybackTime,float InRootMotionWeight,float InPlayRate,float InBlendSpacePositionX,float InBlendSpacePositionY,float InBlendSpaceFilteredPositionX,float InBlendSpaceFilteredPositionY,uint16 InFrameCounter,bool bInLooping,bool bInIsBlendSpace,uint32 InSyncGroupName,bool bInIsSyncGroupLeader,float InSyncLeaderScore,float TimeToPrevMarker,float TimeToNextMarker,int32 PrevMarkerIndex,int32 NextMarkerIndex)
```

AST · строки 657–708

```
659 Вызывает EditAccessCheck()
661 Записывает в bHasAnyData значение true
663 Объявляет — TSharedPtr<FTickRecordTimelineStorage> TimelineStorage;
664 Объявляет — uint32* TimelineStorageIndexPtr = ObjectIdToTickRecordTimelineStorage.Find(InAnimInstanceId);
665 Если (TimelineStorageIndexPtr != nullptr)
667   Записывает в TimelineStorage значение TickRecordTimelineStorage[*TimelineStorageIndexPtr]
669 Иначе
671   Вызывает ObjectIdToTickRecordTimelineStorage.Add(InAnimInstanceId, TickRecordTimelineStorage.Num())
672   Записывает в TimelineStorage значение TickRecordTimelineStorage.Add_GetRef(MakeShared<FTickRecordTimelineStorage>())
673   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TPointTimeline<FTickRecordMessage>>(Session.GetLinearAllocator())
674   Вызывает TimelineStorage->Timeline->SetEnumerateOutsideRange(true)
677 Вызывает check(TimelineStorage.IsValid())
679 Вызывает TimelineStorage->AssetIdAndPlayers.Add(TTuple<uint64, int32>(InAssetId, InNodeId))
681 Объявляет — FTickRecordMessage Message;
682 Записывает в Message.AnimInstanceId значение InAnimInstanceId
683 Записывает в Message.AssetId значение InAssetId
684 Записывает в Message.RecordingTime значение InRecordingTime
685 Записывает в Message.NodeId значение InNodeId
686 Записывает в Message.BlendWeight значение InBlendWeight
687 Записывает в Message.PlaybackTime значение InPlaybackTime
688 Записывает в Message.RootMotionWeight значение InRootMotionWeight
689 Записывает в Message.PlayRate значение InPlayRate
690 Записывает в Message.BlendSpacePositionX значение InBlendSpacePositionX
691 Записывает в Message.BlendSpacePositionY значение InBlendSpacePositionY
692 Записывает в Message.BlendSpaceFilteredPositionX значение InBlendSpaceFilteredPositionX
693 Записывает в Message.BlendSpaceFilteredPositionY значение InBlendSpaceFilteredPositionY
694 Записывает в Message.FrameCounter значение InFrameCounter
695 Записывает в Message.bLooping значение bInLooping
696 Записывает в Message.bIsBlendSpace значение bInIsBlendSpace
697 Записывает в Message.bSyncGroupNameId значение InSyncGroupName
698 Записывает в Message.bIsSyncGroupLeader значение bInIsSyncGroupLeader
699 Записывает в Message.SyncLeaderScore значение InSyncLeaderScore
700 Записывает в Message.PrevMarkerIndex значение PrevMarkerIndex
701 Записывает в Message.NextMarkerIndex значение NextMarkerIndex
702 Записывает в Message.TimeToNextMarker значение TimeToNextMarker
703 Записывает в Message.TimeToPrevMarker значение TimeToPrevMarker
705 Вызывает TimelineStorage->Timeline->AppendEvent(InProfileTime, Message)
707 Вызывает UpdateSessionDurationSeconds(InProfileTime)
```

<a id="sym-62063"></a>

## FAnimationProvider::AppendSkeletalMesh

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 710 · function

```
void FAnimationProvider::AppendSkeletalMesh(uint64 InObjectId,uint64 SkeletonId,const TArrayView<const int32> & InParentIndices)
```

AST · строки 710–732

```
712 Вызывает EditAccessCheck()
714 Если (SkeletalMeshIdToIndexMap.Find(InObjectId) == nullptr)
716   Записывает в bHasAnyData значение true
718   Объявляет — FSkeletalMeshInfo NewSkeletalMeshInfo;
719   Записывает в NewSkeletalMeshInfo.Id значение InObjectId
720   Записывает в NewSkeletalMeshInfo.BoneCount значение (uint32)InParentIndices.Num()
721   Записывает в NewSkeletalMeshInfo.ParentIndicesStartIndex значение SkeletalMeshParentIndices.Num()
722   Записывает в NewSkeletalMeshInfo.SkeletonId значение SkeletonId
724   Перебор — for(const int32& ParentIndex : InParentIndices)
726     Записывает в SkeletalMeshParentIndices.PushBack() значение ParentIndex
729   Объявляет — uint32 NewSkeletalMeshInfoIndex = SkeletalMeshInfos.Add(NewSkeletalMeshInfo);
730   Вызывает SkeletalMeshIdToIndexMap.Add(InObjectId, NewSkeletalMeshInfoIndex)
```

<a id="sym-62064"></a>

## FAnimationProvider::AppendSkeletalMeshComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 734 · function

```
void FAnimationProvider::AppendSkeletalMeshComponent(uint64 InObjectId,uint64 InMeshId,double InProfileTime,double InRecordingTime,uint16 InLodIndex,uint16 InFrameCounter,const TArrayView<const FTransform> & InPose,const TArrayView<const FSkeletalMeshNamedCurve> & InCurves)
```

AST · строки 734–792

```
736 Вызывает EditAccessCheck()
738 Записывает в bHasAnyData значение true
740 Объявляет — TSharedPtr<FSkeletalMeshTimelineStorage> TimelineStorage;
741 Объявляет — uint32* IndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InObjectId);
742 Если (IndexPtr != nullptr)
744   Записывает в TimelineStorage значение SkeletalMeshPoseTimelineStorage[*IndexPtr]
746 Иначе
748   Записывает в TimelineStorage значение MakeShared<FSkeletalMeshTimelineStorage>()
749   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TIntervalTimeline<FSkeletalMeshPoseMessage>>(Session.GetLinearAllocator())
750   Вызывает ObjectIdToSkeletalMeshPoseTimelines.Add(InObjectId, SkeletalMeshPoseTimelineStorage.Num())
751   Вызывает SkeletalMeshPoseTimelineStorage.Add(TimelineStorage.ToSharedRef())
755 Объявляет — uint64 NumEvents = TimelineStorage->Timeline->GetEventCount();
756 Если (NumEvents > 0)
759   Вызывает TimelineStorage->Timeline->EndEvent(NumEvents - 1, InProfileTime)
762 Объявляет — FSkeletalMeshPoseMessage Message;
763 Записывает в Message.RecordingTime значение InRecordingTime
764 Записывает в Message.ComponentToWorld значение InPose[0]
765 Записывает в Message.TransformStartIndex значение SkeletalMeshPoseTransforms.Num()
766 Записывает в Message.CurveStartIndex значение SkeletalMeshCurves.Num()
767 Записывает в Message.ComponentId значение InObjectId
768 Записывает в Message.MeshId значение InMeshId
770 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(GameplayProvider);
771 Записывает в Message.MeshName значение GameplayProvider.GetObjectInfo(Message.MeshId).Name
773 Записывает в Message.NumTransforms значение (uint16)InPose.Num() - 1
774 Записывает в Message.NumCurves значение (uint16)InCurves.Num()
775 Записывает в Message.LodIndex значение InLodIndex
776 Записывает в Message.FrameCounter значение InFrameCounter
778 Вызывает TimelineStorage->Timeline->AppendBeginEvent(InProfileTime, Message)
780 Цикл — for(int32 TransformIndex = 1; TransformIndex < InPose.Num(); ++TransformIndex)
782   Записывает в SkeletalMeshPoseTransforms.PushBack() значение InPose[TransformIndex]
785 Перебор — for(const FSkeletalMeshNamedCurve& Curve : InCurves)
787   Записывает в SkeletalMeshCurves.PushBack() значение Curve
788   Вызывает TimelineStorage->AllCurveIds.Add(Curve.Id)
791 Вызывает UpdateSessionDurationSeconds(InProfileTime)
```

<a id="sym-62065"></a>

## ConvertTransform

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 795 · function

```
FTransform ConvertTransform(int TransformSize,const float * TransformFloats)
```

AST · строки 795–837

```
797 Объявляет — FQuat Rotation;
798 Объявляет — FVector Translation;
799 Объявляет — FVector Scale3D;
801 Объявляет — static const int LWCSize = 4 + 8 * 2;
802 Объявляет — static const int NonLWCSize = 12;
804 Вызывает check (TransformSize == NonLWCSize || TransformSize == LWCSize)
806 Если (TransformSize == NonLWCSize)
809   Записывает в Rotation.X значение TransformFloats[0]
810   Записывает в Rotation.Y значение TransformFloats[1]
811   Записывает в Rotation.Z значение TransformFloats[2]
812   Записывает в Rotation.W значение TransformFloats[3]
813   Записывает в Translation.X значение TransformFloats[4]
814   Записывает в Translation.Y значение TransformFloats[5]
815   Записывает в Translation.Z значение TransformFloats[6]
816   Записывает в Scale3D.X значение TransformFloats[8]
817   Записывает в Scale3D.Y значение TransformFloats[9]
818   Записывает в Scale3D.Z значение TransformFloats[10]
820 Если (TransformSize == LWCSize)
823   Записывает в Rotation.X значение TransformFloats[0]
824   Записывает в Rotation.Y значение TransformFloats[1]
825   Записывает в Rotation.Z значение TransformFloats[2]
826   Записывает в Rotation.W значение TransformFloats[3]
827   Объявляет — const double* TransformDoubles = reinterpret_cast<const double*>((void*)(TransformFloats + 4));
828   Записывает в Translation.X значение TransformDoubles[0]
829   Записывает в Translation.Y значение TransformDoubles[1]
830   Записывает в Translation.Z значение TransformDoubles[2]
831   Записывает в Scale3D.X значение TransformDoubles[4]
832   Записывает в Scale3D.Y значение TransformDoubles[5]
833   Записывает в Scale3D.Z значение TransformDoubles[6]
836 Возвращает FTransform(Rotation, Translation, Scale3D)
```

<a id="sym-62066"></a>

## FAnimationProvider::AppendSkeletalMeshComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 839 · function

```
void FAnimationProvider::AppendSkeletalMeshComponent(uint64 InObjectId,uint64 InMeshId,double InProfileTime,double InRecordingTime,uint16 InLodIndex,uint16 InFrameCounter,const TArrayView<const float> & InComponentToWorldRaw,const TArrayView<const float> & InPoseRaw,const TArrayView<const uint32> & InCurveIds,const TArrayView<const float> & InCurveValues)
```

AST · строки 839–939

```
852 Вызывает EditAccessCheck()
854 Записывает в bHasAnyData значение true
856 Объявляет — TSharedPtr<FSkeletalMeshTimelineStorage> TimelineStorage;
857 Объявляет — uint32* IndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InObjectId);
858 Если (IndexPtr != nullptr)
860   Записывает в TimelineStorage значение SkeletalMeshPoseTimelineStorage[*IndexPtr]
862 Иначе
864   Записывает в TimelineStorage значение MakeShared<FSkeletalMeshTimelineStorage>()
865   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TIntervalTimeline<FSkeletalMeshPoseMessage>>(Session.GetLinearAllocator())
866   Вызывает ObjectIdToSkeletalMeshPoseTimelines.Add(InObjectId, SkeletalMeshPoseTimelineStorage.Num())
867   Вызывает SkeletalMeshPoseTimelineStorage.Add(TimelineStorage.ToSharedRef())
871 Объявляет — uint64 NumEvents = TimelineStorage->Timeline->GetEventCount();
872 Если (NumEvents > 0)
875   Если (TimelineStorage->Timeline->GetEventEndTime(NumEvents - 1) > InProfileTime)
877     Вызывает TimelineStorage->Timeline->EndEvent(NumEvents - 1, InProfileTime)
881 Объявляет — const int32 NumCurves = InCurveIds.Num();
883 Объявляет — const int CaptureTransformSize = InComponentToWorldRaw.Num();
884 Объявляет — const int LocalTransformSize = sizeof (FTransform) / sizeof(float);
886 Объявляет — FTransform ComponentToWorld;
888 Если (CaptureTransformSize == LocalTransformSize)
890   Вызывает FMemory::Memcpy(&ComponentToWorld, &InComponentToWorldRaw[0], sizeof(FTransform))
892 Иначе
894   Записывает в ComponentToWorld значение ConvertTransform(CaptureTransformSize, &InComponentToWorldRaw[0])
897 Объявляет — const int PoseTransformCount = InPoseRaw.Num()/CaptureTransformSize;
899 Объявляет — FSkeletalMeshPoseMessage Message;
900 Записывает в Message.RecordingTime значение InRecordingTime
901 Записывает в Message.ComponentToWorld значение ComponentToWorld
902 Записывает в Message.TransformStartIndex значение SkeletalMeshPoseTransforms.Num()
903 Записывает в Message.CurveStartIndex значение SkeletalMeshCurves.Num()
904 Записывает в Message.ComponentId значение InObjectId
905 Записывает в Message.MeshId значение InMeshId
907 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(GameplayProvider);
908 Записывает в Message.MeshName значение GameplayProvider.GetObjectInfo(Message.MeshId).Name
910 Записывает в Message.NumTransforms значение (uint16)PoseTransformCount
911 Записывает в Message.NumCurves значение (uint16)NumCurves
912 Записывает в Message.LodIndex значение InLodIndex
913 Записывает в Message.FrameCounter значение InFrameCounter
915 Вызывает TimelineStorage->Timeline->AppendBeginEvent(InProfileTime, Message)
917 Если (CaptureTransformSize == LocalTransformSize)
919   Цикл — for(int i=0; i<PoseTransformCount; i++)
921     Вызывает FMemory::Memcpy(&SkeletalMeshPoseTransforms.PushBack(), &InPoseRaw[CaptureTransformSize * i], sizeof(FTransform))
924 Иначе
926   Цикл — for(int i=0; i<PoseTransformCount; i++)
928     Записывает в SkeletalMeshPoseTransforms.PushBack() значение ConvertTransform(CaptureTransformSize, &InPoseRaw[CaptureTransformSize * i])
932 Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
934   Записывает в SkeletalMeshCurves.PushBack() значение { InCurveIds[CurveIndex], InCurveValues[CurveIndex] }
935   Вызывает TimelineStorage->AllCurveIds.Add(InCurveIds[CurveIndex])
938 Вызывает UpdateSessionDurationSeconds(InProfileTime)
```

<a id="sym-62067"></a>

## FAnimationProvider::AppendSkeletalMeshComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 941 · function

```
void FAnimationProvider::AppendSkeletalMeshComponent(uint64 InObjectId,uint64 InMeshId,double InProfileTime,double InRecordingTime,uint16 InLodIndex,uint16 InFrameCounter,bool bInIsVisible,const TArrayView<const float> & InComponentToWorldRaw,const TArrayView<const float> & InPoseRaw,const TArrayView<const uint32> & InCurveIds,const TArrayView<const float> & InCurveValues,const TArrayView<const float> & InExternalMorphWeights,const TArrayView<const int32> & InExternalMorphCounts)
```

AST · строки 941–1065

```
956 Вызывает EditAccessCheck()
958 Записывает в bHasAnyData значение true
960 Объявляет — TSharedPtr<FSkeletalMeshTimelineStorage> TimelineStorage;
961 Объявляет — uint32* IndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InObjectId);
962 Если (IndexPtr != nullptr)
964   Записывает в TimelineStorage значение SkeletalMeshPoseTimelineStorage[*IndexPtr]
966 Иначе
968   Записывает в TimelineStorage значение MakeShared<FSkeletalMeshTimelineStorage>()
969   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TIntervalTimeline<FSkeletalMeshPoseMessage>>(Session.GetLinearAllocator())
970   Вызывает ObjectIdToSkeletalMeshPoseTimelines.Add(InObjectId, SkeletalMeshPoseTimelineStorage.Num())
971   Вызывает SkeletalMeshPoseTimelineStorage.Add(TimelineStorage.ToSharedRef())
975 Объявляет — uint64 NumEvents = TimelineStorage->Timeline->GetEventCount();
976 Если (NumEvents > 0)
979   Если (TimelineStorage->Timeline->GetEventEndTime(NumEvents - 1) > InProfileTime)
981     Вызывает TimelineStorage->Timeline->EndEvent(NumEvents - 1, InProfileTime)
985 Объявляет — const int32 NumCurves = InCurveIds.Num();
987 Объявляет — const int CaptureTransformSize = InComponentToWorldRaw.Num();
988 Объявляет — const int LocalTransformSize = sizeof (FTransform) / sizeof(float);
990 Объявляет — FTransform ComponentToWorld;
992 Если (CaptureTransformSize == LocalTransformSize)
994   Вызывает FMemory::Memcpy(&ComponentToWorld, &InComponentToWorldRaw[0], sizeof(FTransform))
996 Иначе
998   Записывает в ComponentToWorld значение ConvertTransform(CaptureTransformSize, &InComponentToWorldRaw[0])
1001 Объявляет — const int PoseTransformCount = InPoseRaw.Num()/CaptureTransformSize;
1003 Объявляет — FSkeletalMeshPoseMessage Message;
1004 Записывает в Message.RecordingTime значение InRecordingTime
1005 Записывает в Message.bIsVisible значение bInIsVisible
1006 Записывает в Message.ComponentToWorld значение ComponentToWorld
1007 Записывает в Message.TransformStartIndex значение SkeletalMeshPoseTransforms.Num()
1008 Записывает в Message.CurveStartIndex значение SkeletalMeshCurves.Num()
1009 Записывает в Message.ComponentId значение InObjectId
1010 Записывает в Message.MeshId значение InMeshId
1012 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(GameplayProvider);
1013 Записывает в Message.MeshName значение GameplayProvider.GetObjectInfo(Message.MeshId).Name
1015 Записывает в Message.NumTransforms значение (uint16)PoseTransformCount
1016 Записывает в Message.NumCurves значение (uint16)NumCurves
1017 Записывает в Message.LodIndex значение InLodIndex
1018 Записывает в Message.FrameCounter значение InFrameCounter
1019 Записывает в Message.ExternalMorphStartIndex значение static_cast<uint64>(ExternalMorphWeights.Num())
1020 Записывает в Message.NumExternalMorphSets значение static_cast<uint16>(InExternalMorphCounts.Num())
1022 Вызывает TimelineStorage->Timeline->AppendBeginEvent(InProfileTime, Message)
1024 Если (CaptureTransformSize == LocalTransformSize)
1026   Цикл — for(int i=0; i<PoseTransformCount; i++)
1028     Вызывает FMemory::Memcpy(&SkeletalMeshPoseTransforms.PushBack(), &InPoseRaw[CaptureTransformSize * i], sizeof(FTransform))
1031 Иначе
1033   Цикл — for(int i=0; i<PoseTransformCount; i++)
1035     Записывает в SkeletalMeshPoseTransforms.PushBack() значение ConvertTransform(CaptureTransformSize, &InPoseRaw[CaptureTransformSize * i])
1039 Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
1041   Записывает в SkeletalMeshCurves.PushBack() значение { InCurveIds[CurveIndex], InCurveValues[CurveIndex] }
1042   Вызывает TimelineStorage->AllCurveIds.Add(InCurveIds[CurveIndex])
1046 Объявляет — int32 WeightOffset = 0;
1047 Цикл — for (int32 MorphSetIndex = 0; MorphSetIndex < InExternalMorphCounts.Num(); ++MorphSetIndex)
1050   Объявляет — const int32 NumWeightsInMorphSet = InExternalMorphCounts[MorphSetIndex];
1051   Объявляет — const TConstArrayView<float> SetWeights(&InExternalMorphWeights[WeightOffset], NumWeightsInMorphSet);
1054   Объявляет — FExternalMorphWeightMessage& NewWeights = ExternalMorphWeights.PushBack();
1055   Записывает в NewWeights.Weights значение SetWeights
1056   Записывает в NewWeights.NumMorphs значение NumWeightsInMorphSet
1057   Записывает в NewWeights.Index значение MorphSetIndex
1059   Обновляет WeightOffset операцией += с NumWeightsInMorphSet
1062 Записывает в TimelineStorage->NumExternalMorphSets значение InExternalMorphCounts.Num()
1064 Вызывает UpdateSessionDurationSeconds(InProfileTime)
```

<a id="sym-62068"></a>

## FAnimationProvider::AppendName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1067 · function

```
void FAnimationProvider::AppendName(uint32 InId,const TCHAR * InName)
```

AST · строки 1067–1074

```
1069 Вызывает EditAccessCheck()
1071 Записывает в bHasAnyData значение true
1073 Вызывает NameMap.Add(InId, Session.StoreString(InName))
```

<a id="sym-62069"></a>

## FAnimationProvider::HandleObjectEndPlay

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1076 · function

```
void FAnimationProvider::HandleObjectEndPlay(uint64 InObjectId,double InTime,const FObjectInfo & InObjectInfo)
```

AST · строки 1076–1089

```
1079 Объявляет — uint32* SkelMeshPoseIndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InObjectId);
1080 Если (SkelMeshPoseIndexPtr != nullptr)
1082   Объявляет — TSharedPtr<TraceServices::TIntervalTimeline<FSkeletalMeshPoseMessage>> Timeline = SkeletalMeshPoseTimelineStorage[*SkelMeshPoseIndexPtr]->Timeline;
1083   Объявляет — uint64 NumEvents = Timeline->GetEventCount();
1084   Если (NumEvents > 0)
1086     Вызывает Timeline->EndEvent(NumEvents - 1, InTime)
```

<a id="sym-62070"></a>

## FAnimationProvider::AppendSkeletalMeshFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1091 · function

```
void FAnimationProvider::AppendSkeletalMeshFrame(uint64 InObjectId,double InTime,uint16 InFrameCounter)
```

AST · строки 1091–1126

```
1093 Вызывает EditAccessCheck()
1095 Записывает в bHasAnyData значение true
1097 Объявляет — TSharedPtr<TraceServices::TIntervalTimeline<FSkeletalMeshFrameMessage>> Timeline;
1098 Объявляет — uint32* IndexPtr = ObjectIdToSkeletalMeshFrameTimelines.Find(InObjectId);
1099 Если (IndexPtr != nullptr)
1101   Вызывает check(SkeletalMeshFrameTimelines.IsValidIndex(*IndexPtr))
1102   Записывает в Timeline значение SkeletalMeshFrameTimelines[*IndexPtr]
1104 Иначе
1106   Записывает в Timeline значение MakeShared<TraceServices::TIntervalTimeline<FSkeletalMeshFrameMessage>>(Session.GetLinearAllocator())
1107   Вызывает ObjectIdToSkeletalMeshFrameTimelines.Add(InObjectId, SkeletalMeshFrameTimelines.Num())
1108   Вызывает SkeletalMeshFrameTimelines.Add(Timeline.ToSharedRef())
1112 Объявляет — uint64 NumEvents = Timeline->GetEventCount();
1113 Если (NumEvents > 0)
1116   Вызывает Timeline->EndEvent(NumEvents - 1, InTime)
1119 Объявляет — FSkeletalMeshFrameMessage Message;
1120 Записывает в Message.ComponentId значение InObjectId
1121 Записывает в Message.FrameCounter значение InFrameCounter
1123 Вызывает Timeline->AppendBeginEvent(InTime, Message)
1125 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62071"></a>

## FAnimationProvider::AppendAnimGraph

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1128 · function

```
void FAnimationProvider::AppendAnimGraph(uint64 InAnimInstanceId,double InStartTime,double InEndTime,int32 InNodeCount,uint16 InFrameCounter,uint8 InPhase)
```

AST · строки 1128–1158

```
1130 Вызывает EditAccessCheck()
1132 Записывает в bHasAnyData значение true
1134 Объявляет — TSharedPtr<TraceServices::TIntervalTimeline<FAnimGraphMessage>> Timeline;
1135 Объявляет — uint32* IndexPtr = ObjectIdToAnimGraphTimelines.Find(InAnimInstanceId);
1136 Если (IndexPtr != nullptr)
1138   Вызывает check(AnimGraphTimelines.IsValidIndex(*IndexPtr))
1139   Записывает в Timeline значение AnimGraphTimelines[*IndexPtr]
1141 Иначе
1143   Записывает в Timeline значение MakeShared<TraceServices::TIntervalTimeline<FAnimGraphMessage>>(Session.GetLinearAllocator())
1144   Вызывает ObjectIdToAnimGraphTimelines.Add(InAnimInstanceId, AnimGraphTimelines.Num())
1145   Вызывает AnimGraphTimelines.Add(Timeline.ToSharedRef())
1148 Объявляет — FAnimGraphMessage Message;
1149 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1150 Записывает в Message.NodeCount значение InNodeCount
1151 Записывает в Message.FrameCounter значение InFrameCounter
1152 Записывает в Message.Phase значение (EAnimGraphPhase)InPhase
1154 Объявляет — uint64 EventIndex = Timeline->AppendBeginEvent(InStartTime, Message);
1155 Вызывает Timeline->EndEvent(EventIndex, InEndTime)
1157 Вызывает UpdateSessionDurationSeconds(InStartTime)
```

<a id="sym-62072"></a>

## FAnimationProvider::AppendAnimNodeStart

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1160 · function

```
void FAnimationProvider::AppendAnimNodeStart(uint64 InAnimInstanceId,double InStartTime,uint16 InFrameCounter,int32 InNodeId,int32 PreviousNodeId,const TCHAR * InTargetNodeName,float InWeight,float InRootMotionWeight,const TCHAR * InTargetNodeDisplayName,uint8 InPhase)
```

AST · строки 1160–1208

```
1162 Вызывает EditAccessCheck()
1164 Записывает в bHasAnyData значение true
1166 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimNodeMessage>> Timeline;
1167 Объявляет — uint32* IndexPtr = ObjectIdToAnimNodeTimelines.Find(InAnimInstanceId);
1168 Если (IndexPtr != nullptr)
1170   Вызывает check(AnimNodeTimelines.IsValidIndex(*IndexPtr))
1171   Записывает в Timeline значение AnimNodeTimelines[*IndexPtr]
1173 Иначе
1175   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimNodeMessage>>(Session.GetLinearAllocator())
1176   Вызывает ObjectIdToAnimNodeTimelines.Add(InAnimInstanceId, AnimNodeTimelines.Num())
1177   Вызывает AnimNodeTimelines.Add(Timeline.ToSharedRef())
1180 Объявляет — FAnimNodeMessage Message;
1181 Записывает в Message.NodeName значение Session.StoreString(InTargetNodeDisplayName)
1182 Записывает в Message.NodeTypeName значение Session.StoreString(InTargetNodeName)
1183 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1184 Записывает в Message.PreviousNodeId значение PreviousNodeId
1185 Записывает в Message.NodeId значение InNodeId
1186 Записывает в Message.Weight значение InWeight
1187 Записывает в Message.RootMotionWeight значение InRootMotionWeight
1188 Записывает в Message.FrameCounter значение InFrameCounter
1189 Записывает в Message.Phase значение (EAnimGraphPhase)InPhase
1191 Вызывает Timeline->AppendEvent(InStartTime, Message)
1193 Если (AnimNodeIdToIndexMap.Find({ InNodeId, InAnimInstanceId }) == nullptr)
1195   Записывает в bHasAnyData значение true
1197   Объявляет — FAnimNodeInfo NewAnimNodeInfo;
1198   Записывает в NewAnimNodeInfo.Id значение Message.NodeId
1199   Записывает в NewAnimNodeInfo.AnimInstanceId значение Message.AnimInstanceId
1200   Записывает в NewAnimNodeInfo.Name значение Message.NodeName
1201   Записывает в NewAnimNodeInfo.TypeName значение Message.NodeTypeName
1203   Объявляет — uint32 NewAnimNodeInfoIndex = AnimNodeInfos.Add(NewAnimNodeInfo);
1204   Вызывает AnimNodeIdToIndexMap.Add({ InNodeId, InAnimInstanceId }, NewAnimNodeInfoIndex)
1207 Вызывает UpdateSessionDurationSeconds(InStartTime)
```

<a id="sym-62073"></a>

## FAnimationProvider::AppendAnimSequencePlayer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1210 · function

```
void FAnimationProvider::AppendAnimSequencePlayer(uint64 InAnimInstanceId,double InTime,int32 InNodeId,float InPosition,float InLength,uint16 InFrameCounter)
```

AST · строки 1210–1240

```
1212 Вызывает EditAccessCheck()
1214 Записывает в bHasAnyData значение true
1216 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimSequencePlayerMessage>> Timeline;
1217 Объявляет — uint32* IndexPtr = ObjectIdToAnimSequencePlayerTimelines.Find(InAnimInstanceId);
1218 Если (IndexPtr != nullptr)
1220   Вызывает check(AnimSequencePlayerTimelines.IsValidIndex(*IndexPtr))
1221   Записывает в Timeline значение AnimSequencePlayerTimelines[*IndexPtr]
1223 Иначе
1225   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimSequencePlayerMessage>>(Session.GetLinearAllocator())
1226   Вызывает ObjectIdToAnimSequencePlayerTimelines.Add(InAnimInstanceId, AnimSequencePlayerTimelines.Num())
1227   Вызывает AnimSequencePlayerTimelines.Add(Timeline.ToSharedRef())
1230 Объявляет — FAnimSequencePlayerMessage Message;
1231 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1232 Записывает в Message.NodeId значение InNodeId
1233 Записывает в Message.Position значение InPosition
1234 Записывает в Message.Length значение InLength
1235 Записывает в Message.FrameCounter значение InFrameCounter
1237 Вызывает Timeline->AppendEvent(InTime, Message)
1239 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62074"></a>

## FAnimationProvider::AppendBlendSpacePlayer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1242 · function

```
void FAnimationProvider::AppendBlendSpacePlayer(uint64 InAnimInstanceId,double InTime,int32 InNodeId,uint64 InBlendSpaceId,const FVector & InBlendPosition,const FVector & InFilteredBlendPosition)
```

AST · строки 1242–1276

```
1244 Вызывает EditAccessCheck()
1246 Записывает в bHasAnyData значение true
1248 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FBlendSpacePlayerMessage>> Timeline;
1249 Объявляет — uint32* IndexPtr = ObjectIdToBlendSpacePlayerTimelines.Find(InAnimInstanceId);
1250 Если (IndexPtr != nullptr)
1252   Вызывает check(BlendSpacePlayerTimelines.IsValidIndex(*IndexPtr))
1253   Записывает в Timeline значение BlendSpacePlayerTimelines[*IndexPtr]
1255 Иначе
1257   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FBlendSpacePlayerMessage>>(Session.GetLinearAllocator())
1258   Вызывает ObjectIdToBlendSpacePlayerTimelines.Add(InAnimInstanceId, BlendSpacePlayerTimelines.Num())
1259   Вызывает BlendSpacePlayerTimelines.Add(Timeline.ToSharedRef())
1262 Объявляет — FBlendSpacePlayerMessage Message;
1263 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1264 Записывает в Message.BlendSpaceId значение InBlendSpaceId
1265 Записывает в Message.NodeId значение InNodeId
1266 Записывает в Message.PositionX значение InBlendPosition.X
1267 Записывает в Message.PositionY значение InBlendPosition.Y
1268 Записывает в Message.PositionZ значение InBlendPosition.Z
1269 Записывает в Message.FilteredPositionX значение InFilteredBlendPosition.X
1270 Записывает в Message.FilteredPositionY значение InFilteredBlendPosition.Y
1271 Записывает в Message.FilteredPositionZ значение InFilteredBlendPosition.Z
1273 Вызывает Timeline->AppendEvent(InTime, Message)
1275 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62075"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1278 · function

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,bool bInValue)
```

AST · строки 1278–1285

```
1280 Объявляет — FAnimNodeValueMessage Message;
1281 Записывает в Message.Value.Bool.bValue значение bInValue
1282 Записывает в Message.Value.Type значение EAnimNodeValueType::Bool
1284 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62076"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1287 · function

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,int32 InValue)
```

AST · строки 1287–1294

```
1289 Объявляет — FAnimNodeValueMessage Message;
1290 Записывает в Message.Value.Int32.Value значение InValue
1291 Записывает в Message.Value.Type значение EAnimNodeValueType::Int32
1293 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62077"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1296 · function

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,float InValue)
```

AST · строки 1296–1303

```
1298 Объявляет — FAnimNodeValueMessage Message;
1299 Записывает в Message.Value.Float.Value значение InValue
1300 Записывает в Message.Value.Type значение EAnimNodeValueType::Float
1302 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62078"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1305 · function

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,const FVector2D & InValue)
```

AST · строки 1305–1312

```
1307 Объявляет — FAnimNodeValueMessage Message;
1308 Записывает в Message.Value.Vector2D.Value значение InValue
1309 Записывает в Message.Value.Type значение EAnimNodeValueType::Vector2D
1311 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62079"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1314 · function

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,const FVector & InValue)
```

AST · строки 1314–1321

```
1316 Объявляет — FAnimNodeValueMessage Message;
1317 Записывает в Message.Value.Vector.Value значение InValue
1318 Записывает в Message.Value.Type значение EAnimNodeValueType::Vector
1320 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62080"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1323 · function

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,const TCHAR * InValue)
```

AST · строки 1323–1330

```
1325 Объявляет — FAnimNodeValueMessage Message;
1326 Записывает в Message.Value.String.Value значение Session.StoreString(InValue)
1327 Записывает в Message.Value.Type значение EAnimNodeValueType::String
1329 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62081"></a>

## FAnimationProvider::AppendAnimNodeValueObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1332 · function

```
void FAnimationProvider::AppendAnimNodeValueObject(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,uint64 InValue)
```

AST · строки 1332–1339

```
1334 Объявляет — FAnimNodeValueMessage Message;
1335 Записывает в Message.Value.Object.Value значение InValue
1336 Записывает в Message.Value.Type значение EAnimNodeValueType::Object
1338 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62082"></a>

## FAnimationProvider::AppendAnimNodeValueClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1341 · function

```
void FAnimationProvider::AppendAnimNodeValueClass(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,uint64 InValue)
```

AST · строки 1341–1348

```
1343 Объявляет — FAnimNodeValueMessage Message;
1344 Записывает в Message.Value.Class.Value значение InValue
1345 Записывает в Message.Value.Type значение EAnimNodeValueType::Class
1347 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62083"></a>

## FAnimationProvider::AppendAnimNodeValueAnimNode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1350 · function

```
void FAnimationProvider::AppendAnimNodeValueAnimNode(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,int32 InValue,uint64 InValueAnimInstanceId)
```

AST · строки 1350–1358

```
1352 Объявляет — FAnimNodeValueMessage Message;
1353 Записывает в Message.Value.AnimNode.Value значение InValue
1354 Записывает в Message.Value.AnimNode.AnimInstanceId значение InValueAnimInstanceId
1355 Записывает в Message.Value.Type значение EAnimNodeValueType::AnimNode
1357 Вызывает AppendAnimNodeValue(InAnimInstanceId, InTime, InRecordingTime, InFrameCounter, InNodeId, InKey, Message)
```

<a id="sym-62084"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1360 · function

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,FAnimNodeValueMessage & InMessage)
```

AST · строки 1360–1388

```
1362 Вызывает EditAccessCheck()
1364 Записывает в bHasAnyData значение true
1366 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimNodeValueMessage>> Timeline;
1367 Объявляет — uint32* IndexPtr = ObjectIdToAnimNodeValueTimelines.Find(InAnimInstanceId);
1368 Если (IndexPtr != nullptr)
1370   Записывает в Timeline значение AnimNodeValueTimelines[*IndexPtr]
1372 Иначе
1374   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimNodeValueMessage>>(Session.GetLinearAllocator())
1375   Вызывает ObjectIdToAnimNodeValueTimelines.Add(InAnimInstanceId, AnimNodeValueTimelines.Num())
1376   Вызывает AnimNodeValueTimelines.Add(Timeline.ToSharedRef())
1379 Записывает в InMessage.Key значение Session.StoreString(InKey)
1380 Записывает в InMessage.AnimInstanceId значение InAnimInstanceId
1381 Записывает в InMessage.NodeId значение InNodeId
1382 Записывает в InMessage.FrameCounter значение InFrameCounter
1383 Записывает в InMessage.RecordingTime значение InRecordingTime
1385 Вызывает Timeline->AppendEvent(InTime, InMessage)
1387 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62085"></a>

## FAnimationProvider::AppendAnimGraphAttribute

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1390 · function

```
void FAnimationProvider::AppendAnimGraphAttribute(uint64 InSourceAnimInstanceId,uint64 InTargetAnimInstanceId,double InTime,int32 InSourceNodeId,int32 InTargetNodeId,uint32 InAttributeNameId)
```

AST · строки 1390–1463

```
1392 Вызывает EditAccessCheck()
1394 Записывает в bHasAnyData значение true
1396 Если (InSourceAnimInstanceId == InTargetAnimInstanceId)
1398   Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimAttributeMessage>> Timeline;
1399   Объявляет — uint32* IndexPtr = ObjectIdToAnimAttributeTimelines.Find(InSourceAnimInstanceId);
1400   Если (IndexPtr != nullptr)
1402     Записывает в Timeline значение AnimAttributeTimelines[*IndexPtr]
1404   Иначе
1406     Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimAttributeMessage>>(Session.GetLinearAllocator())
1407     Вызывает ObjectIdToAnimAttributeTimelines.Add(InSourceAnimInstanceId, AnimAttributeTimelines.Num())
1408     Вызывает AnimAttributeTimelines.Add(Timeline.ToSharedRef())
1411   Объявляет — FAnimAttributeMessage Message;
1412   Записывает в Message.SourceNodeId значение InSourceNodeId
1413   Записывает в Message.TargetNodeId значение InTargetNodeId
1414   Записывает в Message.AttributeNameId значение InAttributeNameId
1416   Вызывает Timeline->AppendEvent(InTime, Message)
1418 Иначе
1421   Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimAttributeMessage>> SourceTimeline;
1422   Объявляет — uint32* SourceIndexPtr = ObjectIdToAnimAttributeTimelines.Find(InSourceAnimInstanceId);
1423   Если (SourceIndexPtr != nullptr)
1425     Записывает в SourceTimeline значение AnimAttributeTimelines[*SourceIndexPtr]
1427   Иначе
1429     Записывает в SourceTimeline значение MakeShared<TraceServices::TPointTimeline<FAnimAttributeMessage>>(Session.GetLinearAllocator())
1430     Вызывает ObjectIdToAnimAttributeTimelines.Add(InSourceAnimInstanceId, AnimAttributeTimelines.Num())
1431     Вызывает AnimAttributeTimelines.Add(SourceTimeline.ToSharedRef())
1434   Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimAttributeMessage>> TargetTimeline;
1435   Объявляет — uint32* TargetIndexPtr = ObjectIdToAnimAttributeTimelines.Find(InTargetAnimInstanceId);
1436   Если (TargetIndexPtr != nullptr)
1438     Записывает в TargetTimeline значение AnimAttributeTimelines[*TargetIndexPtr]
1440   Иначе
1442     Записывает в TargetTimeline значение MakeShared<TraceServices::TPointTimeline<FAnimAttributeMessage>>(Session.GetLinearAllocator())
1443     Вызывает ObjectIdToAnimAttributeTimelines.Add(InTargetAnimInstanceId, AnimAttributeTimelines.Num())
1444     Вызывает AnimAttributeTimelines.Add(TargetTimeline.ToSharedRef())
1447   Объявляет — FAnimAttributeMessage TargetMessage;
1448   Записывает в TargetMessage.SourceNodeId значение INDEX_NONE
1449   Записывает в TargetMessage.TargetNodeId значение InTargetNodeId
1450   Записывает в TargetMessage.AttributeNameId значение InAttributeNameId
1452   Вызывает TargetTimeline->AppendEvent(InTime, TargetMessage)
1454   Объявляет — FAnimAttributeMessage SourceMessage;
1455   Записывает в SourceMessage.SourceNodeId значение InSourceNodeId
1456   Записывает в SourceMessage.TargetNodeId значение INDEX_NONE
1457   Записывает в SourceMessage.AttributeNameId значение InAttributeNameId
1459   Вызывает SourceTimeline->AppendEvent(InTime, SourceMessage)
1462 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62086"></a>

## FAnimationProvider::AppendStateMachineState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1465 · function

```
void FAnimationProvider::AppendStateMachineState(uint64 InAnimInstanceId,double InTime,int32 InNodeId,int32 InStateMachineIndex,int32 InStateIndex,float InStateWeight,float InElapsedTime)
```

AST · строки 1465–1495

```
1467 Вызывает EditAccessCheck()
1469 Записывает в bHasAnyData значение true
1471 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimStateMachineMessage>> Timeline;
1472 Объявляет — uint32* IndexPtr = ObjectIdToStateMachineTimelines.Find(InAnimInstanceId);
1473 Если (IndexPtr != nullptr)
1475   Записывает в Timeline значение StateMachineTimelines[*IndexPtr]
1477 Иначе
1479   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimStateMachineMessage>>(Session.GetLinearAllocator())
1480   Вызывает ObjectIdToStateMachineTimelines.Add(InAnimInstanceId, StateMachineTimelines.Num())
1481   Вызывает StateMachineTimelines.Add(Timeline.ToSharedRef())
1484 Объявляет — FAnimStateMachineMessage Message;
1485 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1486 Записывает в Message.NodeId значение InNodeId
1487 Записывает в Message.StateMachineIndex значение InStateMachineIndex
1488 Записывает в Message.StateIndex значение InStateIndex
1489 Записывает в Message.StateWeight значение InStateWeight
1490 Записывает в Message.ElapsedTime значение InElapsedTime
1492 Вызывает Timeline->AppendEvent(InTime, Message)
1494 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62087"></a>

## FAnimationProvider::AppendNotify

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1497 · function

```
void FAnimationProvider::AppendNotify(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint64 InAssetId,uint64 InNotifyId,uint32 InNameId,float InNotifyTime,float InNotifyDuration,EAnimNotifyMessageType InNotifyEventType)
```

AST · строки 1497–1583

```
1499 Вызывает EditAccessCheck()
1501 Записывает в bHasAnyData значение true
1504 Если (InNotifyEventType == EAnimNotifyMessageType::Begin || InNotifyEventType == EAnimNotifyMessageType::End)
1506   Объявляет — TSharedPtr<TraceServices::TIntervalTimeline<FAnimNotifyMessage>> Timeline;
1507   Объявляет — TSharedPtr<FAnimNotifyStateTimelineStorage> TimelineStorage;
1508   Объявляет — uint32* TimelineStorageIndexPtr = ObjectIdToAnimNotifyStateTimelines.Find(InAnimInstanceId);
1509   Если (TimelineStorageIndexPtr != nullptr)
1511     Записывает в TimelineStorage значение AnimNotifyStateTimelineStorage[*TimelineStorageIndexPtr]
1513   Иначе
1515     Вызывает ObjectIdToAnimNotifyStateTimelines.Add(InAnimInstanceId, AnimNotifyStateTimelineStorage.Num())
1516     Записывает в TimelineStorage значение AnimNotifyStateTimelineStorage.Add_GetRef(MakeShared<FAnimNotifyStateTimelineStorage>())
1519   Вызывает check(TimelineStorage.IsValid())
1521   Объявляет — uint32* TimelineIndexPtr = TimelineStorage->NotifyIdToAnimNotifyStateTimeline.Find(InNotifyId);
1522   Если (TimelineIndexPtr != nullptr)
1524     Записывает в Timeline значение TimelineStorage->Timelines[*TimelineIndexPtr]
1526   Иначе
1528     Записывает в Timeline значение MakeShared<TraceServices::TIntervalTimeline<FAnimNotifyMessage>>(Session.GetLinearAllocator())
1529     Вызывает TimelineStorage->NotifyIdToAnimNotifyStateTimeline.Add(InNotifyId, TimelineStorage->Timelines.Num())
1530     Вызывает TimelineStorage->Timelines.Add(Timeline.ToSharedRef())
1533   Если (InNotifyEventType == EAnimNotifyMessageType::Begin)
1535     Объявляет — FAnimNotifyMessage Message;
1536     Записывает в Message.RecordingTime значение InRecordingTime
1537     Записывает в Message.AnimInstanceId значение InAnimInstanceId
1538     Записывает в Message.AssetId значение InAssetId
1539     Записывает в Message.NotifyId значение InNotifyId
1540     Записывает в Message.NameId значение InNameId
1541     Записывает в Message.Name значение GetName(InNameId)
1542     Записывает в Message.Time значение InNotifyTime
1543     Записывает в Message.Duration значение InNotifyDuration
1544     Записывает в Message.NotifyEventType значение InNotifyEventType
1546     Вызывает Timeline->AppendBeginEvent(InTime, Message)
1548   Иначе
1548     Если (Timeline->GetEventCount() > 0)
1550       Вызывает Timeline->EndEvent(Timeline->GetEventCount() - 1, InTime)
1553 Иначе
1555   Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimNotifyMessage>> Timeline;
1556   Объявляет — uint32* IndexPtr = ObjectIdToAnimNotifyTimelines.Find(InAnimInstanceId);
1557   Если (IndexPtr != nullptr)
1559     Записывает в Timeline значение AnimNotifyTimelines[*IndexPtr]
1561   Иначе
1563     Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimNotifyMessage>>(Session.GetLinearAllocator())
1564     Вызывает ObjectIdToAnimNotifyTimelines.Add(InAnimInstanceId, AnimNotifyTimelines.Num())
1565     Вызывает AnimNotifyTimelines.Add(Timeline.ToSharedRef())
1568   Объявляет — FAnimNotifyMessage Message;
1569   Записывает в Message.AnimInstanceId значение InAnimInstanceId
1570   Записывает в Message.RecordingTime значение InRecordingTime
1571   Записывает в Message.AssetId значение InAssetId
1572   Записывает в Message.NotifyId значение InNotifyId
1573   Записывает в Message.NameId значение InNameId
1574   Записывает в Message.Name значение GetName(InNameId)
1575   Записывает в Message.Time значение InNotifyTime
1576   Записывает в Message.Duration значение InNotifyDuration
1577   Записывает в Message.NotifyEventType значение InNotifyEventType
1579   Вызывает Timeline->AppendEvent(InTime, Message)
1582 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62088"></a>

## FAnimationProvider::AppendMontage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1585 · function

```
void FAnimationProvider::AppendMontage(uint64 InAnimInstanceId,double InProfileTime,double InRecoringTime,uint64 InMontageId,uint32 InCurrentSectionNameId,uint32 InNextSectionNameId,float InWeight,float InDesiredWeight,float InPosition,uint16 InFrameCounter)
```

AST · строки 1585–1622

```
1587 Вызывает EditAccessCheck()
1589 Записывает в bHasAnyData значение true
1591 Объявляет — TSharedPtr<FMontageTimelineStorage> TimelineStorage;
1592 Объявляет — uint32* IndexPtr = ObjectIdToAnimMontageTimelines.Find(InAnimInstanceId);
1593 Если (IndexPtr != nullptr)
1595   Записывает в TimelineStorage значение AnimMontageTimelineStorage[*IndexPtr]
1597 Иначе
1599   Записывает в TimelineStorage значение MakeShared<FMontageTimelineStorage>()
1600   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimMontageMessage>>(Session.GetLinearAllocator())
1601   Вызывает TimelineStorage->Timeline->SetEnumerateOutsideRange(true)
1602   Вызывает ObjectIdToAnimMontageTimelines.Add(InAnimInstanceId, AnimMontageTimelineStorage.Num())
1603   Вызывает AnimMontageTimelineStorage.Add(TimelineStorage.ToSharedRef())
1606 Вызывает TimelineStorage->AllMontageIds.Add(InMontageId)
1608 Объявляет — FAnimMontageMessage Message;
1609 Записывает в Message.RecordingTime значение InRecoringTime
1610 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1611 Записывает в Message.MontageId значение InMontageId
1612 Записывает в Message.CurrentSectionNameId значение InCurrentSectionNameId
1613 Записывает в Message.NextSectionNameId значение InNextSectionNameId
1614 Записывает в Message.Weight значение InWeight
1615 Записывает в Message.DesiredWeight значение InDesiredWeight
1616 Записывает в Message.Position значение InPosition
1617 Записывает в Message.FrameCounter значение InFrameCounter
1619 Вызывает TimelineStorage->Timeline->AppendEvent(InProfileTime, Message)
1621 Вызывает UpdateSessionDurationSeconds(InProfileTime)
```

<a id="sym-62089"></a>

## FAnimationProvider::AppendSync

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1624 · function

```
void FAnimationProvider::AppendSync(uint64 InAnimInstanceId,double InTime,int32 InSourceNodeId,uint32 InGroupNameId)
```

AST · строки 1624–1651

```
1626 Вызывает EditAccessCheck()
1628 Записывает в bHasAnyData значение true
1630 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FAnimSyncMessage>> Timeline;
1631 Объявляет — uint32* IndexPtr = ObjectIdToAnimSyncTimelines.Find(InAnimInstanceId);
1632 Если (IndexPtr != nullptr)
1634   Вызывает check(AnimSyncTimelines.IsValidIndex(*IndexPtr))
1635   Записывает в Timeline значение AnimSyncTimelines[*IndexPtr]
1637 Иначе
1639   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FAnimSyncMessage>>(Session.GetLinearAllocator())
1640   Вызывает ObjectIdToAnimSyncTimelines.Add(InAnimInstanceId, AnimSyncTimelines.Num())
1641   Вызывает AnimSyncTimelines.Add(Timeline.ToSharedRef())
1644 Объявляет — FAnimSyncMessage Message;
1645 Записывает в Message.SourceNodeId значение InSourceNodeId
1646 Записывает в Message.GroupNameId значение InGroupNameId
1648 Вызывает Timeline->AppendEvent(InTime, Message)
1650 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62090"></a>

## FAnimationProvider::AppendPoseWatch

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1653 · function

```
void FAnimationProvider::AppendPoseWatch(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint64 PoseWatchId,const TArrayView<const float> & BoneTransformsRaw,const TArrayView<const uint16> & RequiredBones,const TArrayView<const float> & WorldTransformRaw,const bool bIsEnabled)
```

AST · строки 1653–1719

```
1655 Вызывает EditAccessCheck()
1657 Записывает в bHasAnyData значение true
1659 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FPoseWatchMessage>> Timeline;
1660 Объявляет — uint32* PoseWatchIndexPtr = ObjectIdToPoseWatchTimelines.Find(InAnimInstanceId);
1661 Если (PoseWatchIndexPtr != nullptr)
1663   Вызывает check(PoseWatchTimelines.IsValidIndex(*PoseWatchIndexPtr))
1664   Записывает в Timeline значение PoseWatchTimelines[*PoseWatchIndexPtr]
1666 Иначе
1668   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FPoseWatchMessage>>(Session.GetLinearAllocator())
1669   Вызывает ObjectIdToPoseWatchTimelines.Add(InAnimInstanceId, PoseWatchTimelines.Num())
1670   Вызывает PoseWatchTimelines.Add(Timeline.ToSharedRef())
1673 Объявляет — FTransform WorldTransform;
1674 Вызывает FMemory::Memcpy(&WorldTransform, &WorldTransformRaw[0], sizeof(FTransform))
1676 Объявляет — FPoseWatchMessage Message;
1677 Записывает в Message.RecordingTime значение InRecordingTime
1678 Записывает в Message.ComponentId значение 0
1679 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1680 Записывает в Message.PoseWatchId значение PoseWatchId
1681 Записывает в Message.BoneTransformsStartIndex значение SkeletalMeshPoseTransforms.Num()
1682 Записывает в Message.CurveStartIndex значение SkeletalMeshCurves.Num()
1683 Записывает в Message.NumBoneTransforms значение BoneTransformsRaw.Num() / (sizeof(FTransform) / sizeof(float))
1684 Записывает в Message.WorldTransform значение WorldTransform
1685 Записывает в Message.RequiredBonesStartIndex значение PoseWatchRequiredBones.Num()
1686 Записывает в Message.NumRequiredBones значение RequiredBones.Num()
1687 Записывает в Message.NumCurves значение 0
1688 Записывает в Message.bIsEnabled значение bIsEnabled
1690 Вызывает Timeline->AppendEvent(InTime, Message)
1692 Объявляет — const int CaptureTransformSize = sizeof(FTransform) / sizeof(float);
1693 Объявляет — const int LocalTransformSize = sizeof(FTransform) / sizeof(float);
1694 Объявляет — const int PoseTransformCount = BoneTransformsRaw.Num() / CaptureTransformSize;
1697 Если (CaptureTransformSize == LocalTransformSize)
1699   Цикл — for (int i = 0; i < PoseTransformCount; i++)
1701     Вызывает FMemory::Memcpy(&SkeletalMeshPoseTransforms.PushBack(), &BoneTransformsRaw[CaptureTransformSize * i], sizeof(FTransform))
1704 Иначе
1706   Цикл — for (int i = 0; i < PoseTransformCount; i++)
1708     Записывает в SkeletalMeshPoseTransforms.PushBack() значение ConvertTransform(CaptureTransformSize, &BoneTransformsRaw[CaptureTransformSize * i])
1713 Перебор — for (const uint16 RequiredBone : RequiredBones)
1715   Записывает в PoseWatchRequiredBones.PushBack() значение RequiredBone
1718 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62091"></a>

## FAnimationProvider::AppendPoseWatch

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1721 · function

```
void FAnimationProvider::AppendPoseWatch(uint64 InComponentId,uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint64 PoseWatchId,uint32 NameId,FColor Color,const TArrayView<const float> & BoneTransformsRaw,const TArrayView<const uint32> & CurveIds,const TArrayView<const float> & CurveValues,const TArrayView<const uint16> & RequiredBones,const TArrayView<const float> & WorldTransformRaw,const bool bIsEnabled)
```

AST · строки 1721–1811

```
1723 Вызывает EditAccessCheck()
1725 Записывает в bHasAnyData значение true
1727 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FPoseWatchMessage>> Timeline;
1728 Объявляет — uint32* PoseWatchIndexPtr = ObjectIdToPoseWatchTimelines.Find(InAnimInstanceId);
1729 Если (PoseWatchIndexPtr != nullptr)
1731   Вызывает check(PoseWatchTimelines.IsValidIndex(*PoseWatchIndexPtr))
1732   Записывает в Timeline значение PoseWatchTimelines[*PoseWatchIndexPtr]
1734 Иначе
1736   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FPoseWatchMessage>>(Session.GetLinearAllocator())
1737   Вызывает ObjectIdToPoseWatchTimelines.Add(InAnimInstanceId, PoseWatchTimelines.Num())
1738   Вызывает PoseWatchTimelines.Add(Timeline.ToSharedRef())
1741 Объявляет — TSharedPtr<FSkeletalMeshTimelineStorage> TimelineStorage;
1742 Объявляет — uint32* SkeletalMeshIndexPtr = ObjectIdToSkeletalMeshPoseTimelines.Find(InComponentId);
1743 Если (SkeletalMeshIndexPtr != nullptr)
1745   Записывает в TimelineStorage значение SkeletalMeshPoseTimelineStorage[*SkeletalMeshIndexPtr]
1747 Иначе
1749   Записывает в TimelineStorage значение MakeShared<FSkeletalMeshTimelineStorage>()
1750   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TIntervalTimeline<FSkeletalMeshPoseMessage>>(Session.GetLinearAllocator())
1751   Вызывает ObjectIdToSkeletalMeshPoseTimelines.Add(InComponentId, SkeletalMeshPoseTimelineStorage.Num())
1752   Вызывает SkeletalMeshPoseTimelineStorage.Add(TimelineStorage.ToSharedRef())
1755 Объявляет — const int32 NumCurves = CurveIds.Num();
1757 Объявляет — FTransform WorldTransform;
1758 Вызывает FMemory::Memcpy(&WorldTransform, &WorldTransformRaw[0], sizeof(FTransform))
1760 Объявляет — FPoseWatchMessage Message;
1761 Записывает в Message.RecordingTime значение InRecordingTime
1762 Записывает в Message.ComponentId значение InComponentId
1763 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1764 Записывает в Message.PoseWatchId значение PoseWatchId
1765 Записывает в Message.NameId значение NameId
1766 Записывает в Message.Color значение Color
1767 Записывает в Message.BoneTransformsStartIndex значение SkeletalMeshPoseTransforms.Num()
1768 Записывает в Message.CurveStartIndex значение SkeletalMeshCurves.Num()
1769 Записывает в Message.NumBoneTransforms значение BoneTransformsRaw.Num() / (sizeof(FTransform) / sizeof(float))
1770 Записывает в Message.WorldTransform значение WorldTransform
1771 Записывает в Message.RequiredBonesStartIndex значение PoseWatchRequiredBones.Num()
1772 Записывает в Message.NumRequiredBones значение RequiredBones.Num()
1773 Записывает в Message.NumCurves значение NumCurves
1774 Записывает в Message.bIsEnabled значение bIsEnabled
1776 Вызывает Timeline->AppendEvent(InTime, Message)
1778 Объявляет — const int CaptureTransformSize = sizeof(FTransform) / sizeof(float);
1779 Объявляет — const int LocalTransformSize = sizeof(FTransform) / sizeof(float);
1780 Объявляет — const int PoseTransformCount = BoneTransformsRaw.Num() / CaptureTransformSize;
1783 Если (CaptureTransformSize == LocalTransformSize)
1785   Цикл — for (int i = 0; i < PoseTransformCount; i++)
1787     Вызывает FMemory::Memcpy(&SkeletalMeshPoseTransforms.PushBack(), &BoneTransformsRaw[CaptureTransformSize * i], sizeof(FTransform))
1790 Иначе
1792   Цикл — for (int i = 0; i < PoseTransformCount; i++)
1794     Записывает в SkeletalMeshPoseTransforms.PushBack() значение ConvertTransform(CaptureTransformSize, &BoneTransformsRaw[CaptureTransformSize * i])
1798 Цикл — for(int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
1800   Записывает в SkeletalMeshCurves.PushBack() значение { CurveIds[CurveIndex], CurveValues[CurveIndex] }
1801   Вызывает TimelineStorage->AllCurveIds.Add(CurveIds[CurveIndex])
1805 Перебор — for (const uint16 RequiredBone : RequiredBones)
1807   Записывает в PoseWatchRequiredBones.PushBack() значение RequiredBone
1810 Вызывает UpdateSessionDurationSeconds(InTime)
```

<a id="sym-62092"></a>

## FAnimationProvider::AppendInertialization

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.cpp, строка 1813 · function

```
void FAnimationProvider::AppendInertialization(uint64 InAnimInstanceId,double InProfileTime,double InRecordingTime,int32 InNodeId,float InWeight,EInertializationType InType)
```

AST · строки 1813–1841

```
1815 Вызывает EditAccessCheck()
1817 Объявляет — TSharedPtr<FInertializationTimelineStorage> TimelineStorage;
1818 Объявляет — uint32* IndexPtr = ObjectIdToInertializationTimelines.Find(InAnimInstanceId);
1819 Если (IndexPtr != nullptr)
1821   Записывает в TimelineStorage значение InertializationTimelineStorage[*IndexPtr]
1823 Иначе
1825   Записывает в TimelineStorage значение MakeShared<FInertializationTimelineStorage>()
1826   Записывает в TimelineStorage->Timeline значение MakeShared<TraceServices::TPointTimeline<FInertializationMessage>>(Session.GetLinearAllocator())
1827   Вызывает TimelineStorage->Timeline->SetEnumerateOutsideRange(true)
1828   Вызывает ObjectIdToInertializationTimelines.Add(InAnimInstanceId, InertializationTimelineStorage.Num())
1829   Вызывает InertializationTimelineStorage.Add(TimelineStorage.ToSharedRef())
1833 Объявляет — FInertializationMessage Message;
1834 Записывает в Message.AnimInstanceId значение InAnimInstanceId
1835 Записывает в Message.RecordingTime значение InRecordingTime
1836 Записывает в Message.NodeId значение InNodeId
1837 Записывает в Message.Weight значение InWeight
1838 Записывает в Message.Type значение InType
1839 Вызывает TimelineStorage->Timeline->AppendEvent(InProfileTime, Message)
1840 Вызывает TimelineStorage->NodeTypes.Add(InNodeId, InType)
```

<a id="sym-62093"></a>

## FAnimationProvider::FAnimationProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 28 · prototype

```
FAnimationProvider::FAnimationProvider(TraceServices::IAnalysisSession & InSession,FGameplayProvider & InGameplayProvider)
```

[Разбор связанной реализации](symbols-0063.md#sym-62026)

<a id="sym-62094"></a>

## FAnimationProvider::BeginRead

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 31 · function

```
void FAnimationProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GAnimationProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Lock.BeginRead(TraceServices::GAnimationProviderLockState)
```

<a id="sym-62095"></a>

## FAnimationProvider::EndRead

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 36 · function

```
void FAnimationProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GAnimationProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Lock.EndRead(TraceServices::GAnimationProviderLockState)
```

<a id="sym-62096"></a>

## FAnimationProvider::ReadAccessCheck

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 41 · function

```
void FAnimationProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GAnimationProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Lock.ReadAccessCheck(TraceServices::GAnimationProviderLockState)
```

<a id="sym-62097"></a>

## FAnimationProvider::BeginEdit

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 47 · function

```
void FAnimationProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GAnimationProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Lock.BeginWrite(TraceServices::GAnimationProviderLockState)
```

<a id="sym-62098"></a>

## FAnimationProvider::EndEdit

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 52 · function

```
void FAnimationProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GAnimationProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Lock.EndWrite(TraceServices::GAnimationProviderLockState)
```

<a id="sym-62099"></a>

## FAnimationProvider::EditAccessCheck

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 57 · function

```
void FAnimationProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GAnimationProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Lock.WriteAccessCheck(TraceServices::GAnimationProviderLockState)
```

<a id="sym-62100"></a>

## FAnimationProvider::EnumerateSkeletalMeshPoseTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 63 · prototype

```
void FAnimationProvider::EnumerateSkeletalMeshPoseTimelines(TFunctionRef<void (uint64 ObjectId,const SkeletalMeshPoseTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62028)

Комментарий исходника

```
IAnimationProvider interface
```

<a id="sym-62101"></a>

## FAnimationProvider::ReadSkeletalMeshPoseTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 64 · prototype

```
bool FAnimationProvider::ReadSkeletalMeshPoseTimeline(uint64 InObjectId,TFunctionRef<void (const SkeletalMeshPoseTimeline &,bool)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62029)

<a id="sym-62102"></a>

## FAnimationProvider::GetSkeletalMeshComponentSpacePose

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 65 · prototype

```
void FAnimationProvider::GetSkeletalMeshComponentSpacePose(const FSkeletalMeshPoseMessage & InMessage,const FSkeletalMeshInfo & InMeshInfo,FTransform & OutComponentToWorld,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62030)

<a id="sym-62103"></a>

## FAnimationProvider::GetPoseWatchData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 66 · prototype

```
void FAnimationProvider::GetPoseWatchData(const FPoseWatchMessage & InMessage,TArray<FTransform> & BoneTransforms,TArray<uint16> & RequiredBones) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62031)

<a id="sym-62104"></a>

## FAnimationProvider::EnumerateSkeletalMeshCurveIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 67 · prototype

```
void FAnimationProvider::EnumerateSkeletalMeshCurveIds(uint64 InObjectId,TFunctionRef<void (uint32)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62032)

<a id="sym-62105"></a>

## FAnimationProvider::EnumerateSkeletalMeshCurves

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 68 · prototype

```
void FAnimationProvider::EnumerateSkeletalMeshCurves(const FSkeletalMeshPoseMessage & InMessage,TFunctionRef<void (const FSkeletalMeshNamedCurve &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62033)

<a id="sym-62106"></a>

## FAnimationProvider::EnumeratePoseWatchCurves

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 69 · prototype

```
void FAnimationProvider::EnumeratePoseWatchCurves(const FPoseWatchMessage & InMessage,TFunctionRef<void (const FSkeletalMeshNamedCurve &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62034)

<a id="sym-62107"></a>

## FAnimationProvider::EnumerateExternalMorphSets

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 70 · prototype

```
void FAnimationProvider::EnumerateExternalMorphSets(const FSkeletalMeshPoseMessage & InMessage,TFunctionRef<void (const FExternalMorphWeightMessage &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62035)

<a id="sym-62108"></a>

## FAnimationProvider::ReadTickRecordTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 71 · prototype

```
bool FAnimationProvider::ReadTickRecordTimeline(uint64 InObjectId,TFunctionRef<void (const TickRecordTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62037)

<a id="sym-62109"></a>

## FAnimationProvider::ReadInertializationTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 72 · prototype

```
bool FAnimationProvider::ReadInertializationTimeline(uint64 InObjectId,TFunctionRef<void (const InertializationTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62038)

<a id="sym-62110"></a>

## FAnimationProvider::EnumerateInertializationNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 73 · prototype

```
void FAnimationProvider::EnumerateInertializationNodes(uint64 InObjectId,TFunctionRef<void (int32 NodeId,EInertializationType Type)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62039)

<a id="sym-62111"></a>

## FAnimationProvider::EnumerateTickRecordIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 74 · prototype

```
void FAnimationProvider::EnumerateTickRecordIds(uint64 InObjectId,TFunctionRef<void (uint64,int32)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62036)

<a id="sym-62112"></a>

## FAnimationProvider::EnumerateAnimGraphTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 75 · prototype

```
void FAnimationProvider::EnumerateAnimGraphTimelines(TFunctionRef<void (uint64 ObjectId,const AnimGraphTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62040)

<a id="sym-62113"></a>

## FAnimationProvider::ReadAnimGraphTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 76 · prototype

```
bool FAnimationProvider::ReadAnimGraphTimeline(uint64 InObjectId,TFunctionRef<void (const AnimGraphTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62041)

<a id="sym-62114"></a>

## FAnimationProvider::ReadAnimNodesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 77 · prototype

```
bool FAnimationProvider::ReadAnimNodesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNodesTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62042)

<a id="sym-62115"></a>

## FAnimationProvider::ReadAnimNodeValuesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 78 · prototype

```
bool FAnimationProvider::ReadAnimNodeValuesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNodeValuesTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62043)

<a id="sym-62116"></a>

## FAnimationProvider::ReadAnimAttributesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 79 · prototype

```
bool FAnimationProvider::ReadAnimAttributesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimAttributeTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62044)

<a id="sym-62117"></a>

## FAnimationProvider::ReadAnimSequencePlayersTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 80 · prototype

```
bool FAnimationProvider::ReadAnimSequencePlayersTimeline(uint64 InObjectId,TFunctionRef<void (const AnimSequencePlayersTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62045)

<a id="sym-62118"></a>

## FAnimationProvider::ReadAnimBlendSpacePlayersTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 81 · prototype

```
bool FAnimationProvider::ReadAnimBlendSpacePlayersTimeline(uint64 InObjectId,TFunctionRef<void (const BlendSpacePlayersTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62046)

<a id="sym-62119"></a>

## FAnimationProvider::ReadStateMachinesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 82 · prototype

```
bool FAnimationProvider::ReadStateMachinesTimeline(uint64 InObjectId,TFunctionRef<void (const StateMachinesTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62047)

<a id="sym-62120"></a>

## FAnimationProvider::ReadNotifyTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 83 · prototype

```
bool FAnimationProvider::ReadNotifyTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNotifyTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62048)

<a id="sym-62121"></a>

## FAnimationProvider::EnumerateNotifyStateTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 84 · prototype

```
void FAnimationProvider::EnumerateNotifyStateTimelines(uint64 InObjectId,TFunctionRef<void (uint64,const AnimNotifyTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62049)

<a id="sym-62122"></a>

## FAnimationProvider::ReadMontageTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 85 · prototype

```
bool FAnimationProvider::ReadMontageTimeline(uint64 InObjectId,TFunctionRef<void (const AnimMontageTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62050)

<a id="sym-62123"></a>

## FAnimationProvider::EnumerateMontageIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 86 · prototype

```
void FAnimationProvider::EnumerateMontageIds(uint64 InObjectId,TFunctionRef<void (uint64)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62051)

<a id="sym-62124"></a>

## FAnimationProvider::ReadAnimSyncTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 87 · prototype

```
bool FAnimationProvider::ReadAnimSyncTimeline(uint64 InObjectId,TFunctionRef<void (const AnimSyncTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62052)

<a id="sym-62125"></a>

## FAnimationProvider::ReadPoseWatchTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 88 · prototype

```
bool FAnimationProvider::ReadPoseWatchTimeline(uint64 InObjectId,TFunctionRef<void (const PoseWatchTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62053)

<a id="sym-62126"></a>

## FAnimationProvider::FindSkeletalMeshInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 89 · prototype

```
const FSkeletalMeshInfo * FAnimationProvider::FindSkeletalMeshInfo(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62054)

<a id="sym-62127"></a>

## FAnimationProvider::FindAnimNodeInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 90 · prototype

```
const FAnimNodeInfo * FAnimationProvider::FindAnimNodeInfo(int32 InNodeId,uint64 InAnimInstanceId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62055)

<a id="sym-62128"></a>

## FAnimationProvider::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 91 · prototype

```
const TCHAR * FAnimationProvider::GetName(uint32 InId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62056)

<a id="sym-62129"></a>

## FAnimationProvider::FormatNodeKeyValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 92 · prototype

```
FText FAnimationProvider::FormatNodeKeyValue(const FAnimNodeValueMessage & InMessage) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62057)

<a id="sym-62130"></a>

## FAnimationProvider::FormatNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 93 · prototype

```
FText FAnimationProvider::FormatNodeValue(const FAnimNodeValueMessage & InMessage) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62058)

<a id="sym-62131"></a>

## FAnimationProvider::HasExternalMorphSets

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 96 · prototype

```
bool FAnimationProvider::HasExternalMorphSets(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62059)

Комментарий исходника

```
Does the given object have external morph sets?
```

<a id="sym-62132"></a>

## FAnimationProvider::HasAnyData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 99 · prototype

```
bool FAnimationProvider::HasAnyData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62060)

Комментарий исходника

```
Check to see if any data is present for this provider. Used as an early-out when processing.
```

<a id="sym-62133"></a>

## FAnimationProvider::AppendTickRecord

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 102 · prototype

```
void FAnimationProvider::AppendTickRecord(uint64 InAnimInstanceId,double InProfileTime,double InRecordingTime,uint64 InAssetId,int32 InNodeId,float InBlendWeight,float InPlaybackTime,float InRootMotionWeight,float InPlayRate,float InBlendSpacePositionX,float InBlendSpacePositionY,float InBlendSpaceFilteredPositionX,float InBlendSpaceFilteredPositionY,uint16 InFrameCounter,bool bInLooping,bool bInIsBlendSpace)
```

[Разбор связанной реализации](symbols-0063.md#sym-62061)

Комментарий исходника

```
Add a tick record
```

<a id="sym-62134"></a>

## FAnimationProvider::AppendTickRecord

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 103 · prototype

```
void FAnimationProvider::AppendTickRecord(uint64 InAnimInstanceId,double InProfileTime,double InRecordingTime,uint64 InAssetId,int32 InNodeId,float InBlendWeight,float InPlaybackTime,float InRootMotionWeight,float InPlayRate,float InBlendSpacePositionX,float InBlendSpacePositionY,float InBlendSpaceFilteredPositionX,float InBlendSpaceFilteredPositionY,uint16 InFrameCounter,bool bInLooping,bool bInIsBlendSpace,uint32 InSyncGroupName,bool bInIsSyncGroupLeader,float InSyncLeaderScore,float TimeToPrevMarker,float TimeToNextMarker,int32 PrevMarkerIndex,int32 NextMarkerIndex)
```

[Разбор связанной реализации](symbols-0063.md#sym-62062)

<a id="sym-62135"></a>

## FAnimationProvider::AppendSkeletalMesh

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 106 · prototype

```
void FAnimationProvider::AppendSkeletalMesh(uint64 InObjectId,uint64 SkeletonId,const TArrayView<const int32> & ParentIndices)
```

[Разбор связанной реализации](symbols-0063.md#sym-62063)

Комментарий исходника

```
Add a skeletal mesh
```

<a id="sym-62136"></a>

## FAnimationProvider::AppendSkeletalMeshComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 109 · prototype

```
void FAnimationProvider::AppendSkeletalMeshComponent(uint64 InObjectId,uint64 InMeshId,double InProfileTime,double InRecordingTime,uint16 InLodIndex,uint16 InFrameCounter,const TArrayView<const FTransform> & InPose,const TArrayView<const FSkeletalMeshNamedCurve> & InCurves)
```

[Разбор связанной реализации](symbols-0063.md#sym-62064)

Комментарий исходника

```
Add a skeletal mesh pose/curves etc.
```

<a id="sym-62137"></a>

## FAnimationProvider::AppendSkeletalMeshComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 110 · prototype

```
void FAnimationProvider::AppendSkeletalMeshComponent(uint64 InObjectId,uint64 InMeshId,double InProfileTime,double InRecordingTime,uint16 InLodIndex,uint16 InFrameCounter,const TArrayView<const float> & InComponentToWorldRaw,const TArrayView<const float> & InPoseRaw,const TArrayView<const uint32> & InCurveIds,const TArrayView<const float> & InCurveValues)
```

[Разбор связанной реализации](symbols-0063.md#sym-62066)

<a id="sym-62138"></a>

## FAnimationProvider::AppendSkeletalMeshComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 111 · prototype

```
void FAnimationProvider::AppendSkeletalMeshComponent(uint64 InObjectId,uint64 InMeshId,double InProfileTime,double InRecordingTime,uint16 InLodIndex,uint16 InFrameCounter,bool bInIsVisible,const TArrayView<const float> & InComponentToWorldRaw,const TArrayView<const float> & InPoseRaw,const TArrayView<const uint32> & InCurveIds,const TArrayView<const float> & InCurveValues,const TArrayView<const float> & InExternalMorphWeights,const TArrayView<const int32> & InExternalMorphCounts)
```

[Разбор связанной реализации](symbols-0063.md#sym-62067)

<a id="sym-62139"></a>

## FAnimationProvider::GetSkeletalMesh

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 114 · prototype

```
USkeletalMesh * FAnimationProvider::GetSkeletalMesh(const TCHAR * InPath)
```

Комментарий исходника

```
Get a skeletal mesh for a specified path. If the mesh no longer exists, make a fake one
```

<a id="sym-62140"></a>

## FAnimationProvider::AppendName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 117 · prototype

```
void FAnimationProvider::AppendName(uint32 InId,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0063.md#sym-62068)

Комментарий исходника

```
Add a name, referenced by ID (for curves etc.)
```

<a id="sym-62141"></a>

## FAnimationProvider::AppendSkeletalMeshFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 120 · prototype

```
void FAnimationProvider::AppendSkeletalMeshFrame(uint64 InObjectId,double InTime,uint16 InFrameCounter)
```

[Разбор связанной реализации](symbols-0063.md#sym-62070)

Комментарий исходника

```
Add a skeletal mesh frame
```

<a id="sym-62142"></a>

## FAnimationProvider::AppendAnimGraph

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 123 · prototype

```
void FAnimationProvider::AppendAnimGraph(uint64 InAnimInstanceId,double InStartTime,double InEndTime,int32 InNodeCount,uint16 InFrameCounter,uint8 InPhase)
```

[Разбор связанной реализации](symbols-0063.md#sym-62071)

Комментарий исходника

```
Add an anim graph
```

<a id="sym-62143"></a>

## FAnimationProvider::AppendAnimNodeStart

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 126 · prototype

```
void FAnimationProvider::AppendAnimNodeStart(uint64 InAnimInstanceId,double InStartTime,uint16 InFrameCounter,int32 InTargetLinkId,int32 InSourceLinkId,const TCHAR * InTargetNodeName,float InWeight,float InRootMotionWeight,const TCHAR * InTargetNodeDisplayName,uint8 InPhase)
```

[Разбор связанной реализации](symbols-0063.md#sym-62072)

Комментарий исходника

```
Add an anim node
```

<a id="sym-62144"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 129 · prototype

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,bool bInValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62075)

Комментарий исходника

```
Add anim node values
```

<a id="sym-62145"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 130 · prototype

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,int32 InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62076)

<a id="sym-62146"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 131 · prototype

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,float InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62077)

<a id="sym-62147"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 132 · prototype

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,const FVector2D & InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62078)

<a id="sym-62148"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 133 · prototype

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,const FVector & InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62079)

<a id="sym-62149"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 134 · prototype

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62080)

<a id="sym-62150"></a>

## FAnimationProvider::AppendAnimNodeValueObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 135 · prototype

```
void FAnimationProvider::AppendAnimNodeValueObject(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,uint64 InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62081)

<a id="sym-62151"></a>

## FAnimationProvider::AppendAnimNodeValueClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 136 · prototype

```
void FAnimationProvider::AppendAnimNodeValueClass(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,uint64 InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62082)

<a id="sym-62152"></a>

## FAnimationProvider::AppendAnimNodeValueAnimNode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 137 · prototype

```
void FAnimationProvider::AppendAnimNodeValueAnimNode(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,int32 InValue,uint64 InValueAnimInstanceId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62083)

<a id="sym-62153"></a>

## FAnimationProvider::AppendAnimGraphAttribute

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 140 · prototype

```
void FAnimationProvider::AppendAnimGraphAttribute(uint64 InSourceAnimInstanceId,uint64 InTargetAnimInstanceId,double InTime,int32 InSourceNodeId,int32 InTargetNodeId,uint32 InAttributeNameId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62085)

Комментарий исходника

```
Add anim graph attribute
```

<a id="sym-62154"></a>

## FAnimationProvider::AppendAnimSequencePlayer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 143 · prototype

```
void FAnimationProvider::AppendAnimSequencePlayer(uint64 InAnimInstanceId,double InTime,int32 InNodeId,float InPosition,float InLength,uint16 InFrameCounter)
```

[Разбор связанной реализации](symbols-0063.md#sym-62073)

Комментарий исходника

```
Add a sequence player record
```

<a id="sym-62155"></a>

## FAnimationProvider::AppendBlendSpacePlayer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 146 · prototype

```
void FAnimationProvider::AppendBlendSpacePlayer(uint64 InAnimInstanceId,double InTime,int32 InNodeId,uint64 InBlendSpaceId,const FVector & InBlendPosition,const FVector & InFilteredBlendPosition)
```

[Разбор связанной реализации](symbols-0063.md#sym-62074)

Комментарий исходника

```
Add a blend space player record
```

<a id="sym-62156"></a>

## FAnimationProvider::AppendStateMachineState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 149 · prototype

```
void FAnimationProvider::AppendStateMachineState(uint64 InAnimInstanceId,double InTime,int32 InNodeId,int32 InStateMachineIndex,int32 InStateIndex,float InStateWeight,float InElapsedTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62086)

Комментарий исходника

```
Add a state machine state
```

<a id="sym-62157"></a>

## FAnimationProvider::AppendNotify

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 152 · prototype

```
void FAnimationProvider::AppendNotify(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint64 InAssetId,uint64 InNotifyId,uint32 InNameId,float InNotifyTime,float InNotifyDuration,EAnimNotifyMessageType InNotifyEventType)
```

[Разбор связанной реализации](symbols-0063.md#sym-62087)

Комментарий исходника

```
Add an anim notify
```

<a id="sym-62158"></a>

## FAnimationProvider::AppendMontage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 155 · prototype

```
void FAnimationProvider::AppendMontage(uint64 InAnimInstanceId,double InProfileTime,double InRecordingTime,uint64 InMontageId,uint32 InCurrentSectionNameId,uint32 InNextSectionNameId,float InWeight,float InDesiredWeight,float InPosition,uint16 InFrameCounter)
```

[Разбор связанной реализации](symbols-0063.md#sym-62088)

Комментарий исходника

```
Append montage data
```

<a id="sym-62159"></a>

## FAnimationProvider::AppendSync

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 158 · prototype

```
void FAnimationProvider::AppendSync(uint64 InAnimInstanceId,double InTime,int32 InSourceNodeId,uint32 InGroupNameId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62089)

Комментарий исходника

```
Append sync data
```

<a id="sym-62160"></a>

## FAnimationProvider::AppendPoseWatch

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 161 · prototype

```
void FAnimationProvider::AppendPoseWatch(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint64 PoseWatchId,const TArrayView<const float> & BoneTransformsRaw,const TArrayView<const uint16> & RequiredBones,const TArrayView<const float> & WorldTransformRaw,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0063.md#sym-62090)

Комментарий исходника

```
Append pose watch data
```

<a id="sym-62161"></a>

## FAnimationProvider::AppendPoseWatch

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 162 · prototype

```
void FAnimationProvider::AppendPoseWatch(uint64 InComponentId,uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint64 PoseWatchId,uint32 NameId,FColor Color,const TArrayView<const float> & BoneTransformsRaw,const TArrayView<const uint32> & CurveIds,const TArrayView<const float> & CurveValues,const TArrayView<const uint16> & RequiredBones,const TArrayView<const float> & WorldTransformRaw,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0063.md#sym-62091)

<a id="sym-62162"></a>

## FAnimationProvider::AppendInertialization

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 165 · prototype

```
void FAnimationProvider::AppendInertialization(uint64 InAnimInstanceId,double InProfileTime,double InRecordingTime,int32 NodeId,float InWeight,EInertializationType InType)
```

[Разбор связанной реализации](symbols-0063.md#sym-62092)

Комментарий исходника

```
Append Inertialization data
```

<a id="sym-62163"></a>

## FAnimationProvider::AppendAnimNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 169 · prototype

```
void FAnimationProvider::AppendAnimNodeValue(uint64 InAnimInstanceId,double InTime,double InRecordingTime,uint16 InFrameCounter,int32 InNodeId,const TCHAR * InKey,FAnimNodeValueMessage & InMessage)
```

[Разбор связанной реализации](symbols-0063.md#sym-62084)

Комментарий исходника

```
Add anim node values helper
```

<a id="sym-62164"></a>

## FAnimationProvider::HandleObjectEndPlay

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 172 · prototype

```
void FAnimationProvider::HandleObjectEndPlay(uint64 InObjectId,double InTime,const FObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0063.md#sym-62069)

Комментарий исходника

```
Handle an object ending play - terminate existing scopes
```

<a id="sym-62165"></a>

## FAnimationProvider::UpdateSessionDurationSeconds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationProvider.h, строка 174 · prototype

```
void FAnimationProvider::UpdateSessionDurationSeconds(double InTime) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62027)

<a id="sym-62166"></a>

## FAnimationSharedData::FAnimationSharedData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 35 · function

```
FAnimationSharedData::FAnimationSharedData(FGameplaySharedData & InGameplaySharedData)
```

AST · строки 35–49

```
36 Инициализирует — : GameplaySharedData(InGameplaySharedData) , AnalysisSession(nullptr) , MarkerTime(0.0) , bTimeMarkerValid(false) , bMarkerFrameValid(false) , bSkeletalMeshPoseTracksEnabled(true) , bSkeletalMeshCurveTracksEnabled(true) , bTickRecordTracksEnabled(true) , bAnimNodeTracksEnabled(true) , bAnimNotifyTracksEnabled(true) , bMontageTracksEnabled(true) , bShowTransportControls(false)
48 Пустое тело функции.
```

<a id="sym-62167"></a>

## FAnimationSharedData::OnBeginSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 51 · function

```
void FAnimationSharedData::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 51–59

```
53 Записывает в TimingViewSession значение &InTimingViewSession
55 Вызывает SkeletalMeshPoseTracks.Reset()
56 Вызывает AnimationTickRecordsTracks.Reset()
58 Записывает в TimeMarkerChangedHandle значение InTimingViewSession.OnTimeMarkerChanged().AddRaw(this, &FAnimationSharedData::OnTimeMarkerChanged)
```

<a id="sym-62168"></a>

## FAnimationSharedData::OnEndSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 61 · function

```
void FAnimationSharedData::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 61–69

```
63 Вызывает SkeletalMeshPoseTracks.Reset()
64 Вызывает AnimationTickRecordsTracks.Reset()
66 Вызывает InTimingViewSession.OnTimeMarkerChanged().Remove(TimeMarkerChangedHandle)
68 Записывает в TimingViewSession значение nullptr
```

<a id="sym-62169"></a>

## FAnimationSharedData::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 71 · function

```
void FAnimationSharedData::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 71–278

```
73 Записывает в AnalysisSession значение &InAnalysisSession
75 Объявляет — const FAnimationProvider* AnimationProvider = InAnalysisSession.ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
76 Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
78 Если (AnimationProvider && GameplayProvider)
80   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
82   Если (AnimationProvider->HasAnyData() && AreAnyAnimationTracksEnabled())
85     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
86     Вызывает GameplayProvider->EnumerateObjects([this, &InTimingViewSession, &InAnalysisSession, &AnimationProvider](const FObjectInfo& InObjectInfo) { TSharedPtr<FObjectEventsTrack> ObjectEventsTrack; const uint64 ObjectId = InObjectInfo.GetUObjectId(); AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindSkeletalMeshPoseTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FSkeletalMeshPoseTrack>(); }; TSharedPtr<FSkeletalMeshPoseTrack> ExistingSkeletalMeshPoseTrack = StaticCastSharedPtr<FSkeletalMeshPoseTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindSkeletalMeshPoseTrack)); if(!ExistingSkeletalMeshPoseTrack.IsValid()) { TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = MakeShared<FSkeletalMeshPoseTrack>(*this, ObjectId, InObjectInfo.Name); SkeletalMeshPoseTrack->SetVisibilityFlag(bSkeletalMeshPoseTracksEnabled); SkeletalMeshPoseTracks.Add(SkeletalMeshPoseTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(SkeletalMeshPoseTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(SkeletalMeshPoseTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } if(bInHasCurves) { auto FindSkeletalMeshCurvesTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FSkeletalMeshCurvesTrack>(); }; TSharedPtr<FSkeletalMeshCurvesTrack> ExistingSkeletalMeshCurvesTrack = StaticCastSharedPtr<FSkeletalMeshCurvesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindSkeletalMeshCurvesTrack)); if(!ExistingSkeletalMeshCurvesTrack.IsValid()) { TSharedPtr<FSkeletalMeshCurvesTrack> SkeletalMeshCurvesTrack = MakeShared<FSkeletalMeshCurvesTrack>(*this, ObjectId, InObjectInfo.Name); SkeletalMeshCurvesTrack->SetVisibilityFlag(bSkeletalMeshCurveTracksEnabled); SkeletalMeshCurvesTracks.Add(SkeletalMeshCurvesTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(SkeletalMeshCurvesTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(SkeletalMeshCurvesTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } } }); AnimationProvider->ReadTickRecordTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::TickRecordTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindTickRecordTrackWithAssetId = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimationTickRecordsTrack>(); }; TSharedPtr<FAnimationTickRecordsTrack> ExistingAnimationTickRecordsTrack = StaticCastSharedPtr<FAnimationTickRecordsTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindTickRecordTrackWithAssetId)); if(!ExistingAnimationTickRecordsTrack.IsValid()) { TSharedPtr<FAnimationTickRecordsTrack> AnimationTickRecordsTrack = MakeShared<FAnimationTickRecordsTrack>(*this, ObjectId, InObjectInfo.Name); AnimationTickRecordsTrack->SetVisibilityFlag(bTickRecordTracksEnabled); AnimationTickRecordsTracks.Add(AnimationTickRecordsTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(AnimationTickRecordsTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimationTickRecordsTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } }); AnimationProvider->ReadAnimGraphTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::AnimGraphTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindAnimNodesTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimNodesTrack>(); }; TSharedPtr<FAnimNodesTrack> ExistingAnimNodesTrack = StaticCastSharedPtr<FAnimNodesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindAnimNodesTrack)); if(!ExistingAnimNodesTrack.IsValid()) { TSharedPtr<FAnimNodesTrack> AnimNodesTrack = MakeShared<FAnimNodesTrack>(*this, ObjectId, InObjectInfo.Name); AnimNodesTrack->SetVisibilityFlag(bAnimNodeTracksEnabled); AnimNodesTracks.Add(AnimNodesTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(AnimNodesTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimNodesTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } }); auto ProcessNotifyTimeline = [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]() { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindAnimNotifyTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimNotifiesTrack>(); }; TSharedPtr<FAnimNotifiesTrack> ExistingAnimNotifyTrack = StaticCastSharedPtr<FAnimNotifiesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindAnimNotifyTrack)); if(!ExistingAnimNotifyTrack.IsValid()) { TSharedPtr<FAnimNotifiesTrack> AnimNotifyTrack = MakeShared<FAnimNotifiesTrack>(*this, ObjectId, InObjectInfo.Name); AnimNotifyTrack->SetVisibilityFlag(bAnimNotifyTracksEnabled); AnimNotifyTracks.Add(AnimNotifyTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(AnimNotifyTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimNotifyTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } }; AnimationProvider->ReadNotifyTimeline(ObjectId, [&ProcessNotifyTimeline](const IAnimationProvider::AnimNotifyTimeline& InTimeline) { ProcessNotifyTimeline(); }); AnimationProvider->EnumerateNotifyStateTimelines(ObjectId, [&ProcessNotifyTimeline](uint32 InNotifyNameId, const IAnimationProvider::AnimNotifyTimeline& InTimeline) { ProcessNotifyTimeline(); }); AnimationProvider->ReadMontageTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::AnimMontageTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindMontageTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FMontageTrack>(); }; TSharedPtr<FMontageTrack> ExistingMontageTrack = StaticCastSharedPtr<FMontageTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindMontageTrack)); if(!ExistingMontageTrack.IsValid()) { TSharedPtr<FMontageTrack> MontageTrack = MakeShared<FMontageTrack>(*this, ObjectId, InObjectInfo.Name); MontageTrack->SetVisibilityFlag(bMontageTracksEnabled); MontageTracks.Add(MontageTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(MontageTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(MontageTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } }); })
267 Перебор — for(TSharedRef<FSkeletalMeshPoseTrack> PoseTrack : SkeletalMeshPoseTracks)
269   Если (PoseTrack->IsVisible())
271     Если (PoseTrack->ShouldDrawPose())
273       Вызывает InTimingViewSession.PreventThrottling()
274       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-62170"></a>

## FAnimationSharedData::Tick::__anon5523cea10102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 87 · function

```
FAnimationSharedData::Tick::__anon5523cea10102(const FObjectInfo& InObjectInfo)
```

Лямбда AST · строки 87–262

```
86 Захват лямбды — [this, &InTimingViewSession, &InAnalysisSession, &AnimationProvider]
88 Объявляет — TSharedPtr<FObjectEventsTrack> ObjectEventsTrack;
89 Объявляет — const uint64 ObjectId = InObjectInfo.GetUObjectId();
90 Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindSkeletalMeshPoseTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FSkeletalMeshPoseTrack>(); }; TSharedPtr<FSkeletalMeshPoseTrack> ExistingSkeletalMeshPoseTrack = StaticCastSharedPtr<FSkeletalMeshPoseTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindSkeletalMeshPoseTrack)); if(!ExistingSkeletalMeshPoseTrack.IsValid()) { TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = MakeShared<FSkeletalMeshPoseTrack>(*this, ObjectId, InObjectInfo.Name); SkeletalMeshPoseTrack->SetVisibilityFlag(bSkeletalMeshPoseTracksEnabled); SkeletalMeshPoseTracks.Add(SkeletalMeshPoseTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(SkeletalMeshPoseTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(SkeletalMeshPoseTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } if(bInHasCurves) { auto FindSkeletalMeshCurvesTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FSkeletalMeshCurvesTrack>(); }; TSharedPtr<FSkeletalMeshCurvesTrack> ExistingSkeletalMeshCurvesTrack = StaticCastSharedPtr<FSkeletalMeshCurvesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindSkeletalMeshCurvesTrack)); if(!ExistingSkeletalMeshCurvesTrack.IsValid()) { TSharedPtr<FSkeletalMeshCurvesTrack> SkeletalMeshCurvesTrack = MakeShared<FSkeletalMeshCurvesTrack>(*this, ObjectId, InObjectInfo.Name); SkeletalMeshCurvesTrack->SetVisibilityFlag(bSkeletalMeshCurveTracksEnabled); SkeletalMeshCurvesTracks.Add(SkeletalMeshCurvesTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(SkeletalMeshCurvesTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(SkeletalMeshCurvesTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } } })
141 Вызывает AnimationProvider->ReadTickRecordTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::TickRecordTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindTickRecordTrackWithAssetId = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimationTickRecordsTrack>(); }; TSharedPtr<FAnimationTickRecordsTrack> ExistingAnimationTickRecordsTrack = StaticCastSharedPtr<FAnimationTickRecordsTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindTickRecordTrackWithAssetId)); if(!ExistingAnimationTickRecordsTrack.IsValid()) { TSharedPtr<FAnimationTickRecordsTrack> AnimationTickRecordsTrack = MakeShared<FAnimationTickRecordsTrack>(*this, ObjectId, InObjectInfo.Name); AnimationTickRecordsTrack->SetVisibilityFlag(bTickRecordTracksEnabled); AnimationTickRecordsTracks.Add(AnimationTickRecordsTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(AnimationTickRecordsTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimationTickRecordsTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } })
169 Вызывает AnimationProvider->ReadAnimGraphTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::AnimGraphTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindAnimNodesTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimNodesTrack>(); }; TSharedPtr<FAnimNodesTrack> ExistingAnimNodesTrack = StaticCastSharedPtr<FAnimNodesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindAnimNodesTrack)); if(!ExistingAnimNodesTrack.IsValid()) { TSharedPtr<FAnimNodesTrack> AnimNodesTrack = MakeShared<FAnimNodesTrack>(*this, ObjectId, InObjectInfo.Name); AnimNodesTrack->SetVisibilityFlag(bAnimNodeTracksEnabled); AnimNodesTracks.Add(AnimNodesTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(AnimNodesTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimNodesTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } })
197 Объявляет — auto ProcessNotifyTimeline = [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]() { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindAnimNotifyTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimNotifiesTrack>(); }; TSharedPtr<FAnimNotifiesTrack> ExistingAnimNotifyTrack = StaticCastSharedPtr<FAnimNotifiesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindAnimNotifyTrack)); if(!ExistingAnimNotifyTrack.IsValid()) { TSharedPtr<FAnimNotifiesTrack> AnimNotifyTrack = MakeShared<FAnimNotifiesTrack>(*this, ObjectId, InObjectInfo.Name); AnimNotifyTrack->SetVisibilityFlag(bAnimNotifyTracksEnabled); AnimNotifyTracks.Add(AnimNotifyTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(AnimNotifyTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimNotifyTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } };
225 Вызывает AnimationProvider->ReadNotifyTimeline(ObjectId, [&ProcessNotifyTimeline](const IAnimationProvider::AnimNotifyTimeline& InTimeline) { ProcessNotifyTimeline(); })
230 Вызывает AnimationProvider->EnumerateNotifyStateTimelines(ObjectId, [&ProcessNotifyTimeline](uint32 InNotifyNameId, const IAnimationProvider::AnimNotifyTimeline& InTimeline) { ProcessNotifyTimeline(); })
235 Вызывает AnimationProvider->ReadMontageTimeline(ObjectId, [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IAnimationProvider::AnimMontageTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindMontageTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FMontageTrack>(); }; TSharedPtr<FMontageTrack> ExistingMontageTrack = StaticCastSharedPtr<FMontageTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindMontageTrack)); if(!ExistingMontageTrack.IsValid()) { TSharedPtr<FMontageTrack> MontageTrack = MakeShared<FMontageTrack>(*this, ObjectId, InObjectInfo.Name); MontageTrack->SetVisibilityFlag(bMontageTracksEnabled); MontageTracks.Add(MontageTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(MontageTrack); GameplaySharedData.InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(MontageTrack->GetGameplayTrack()); GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } })
```

<a id="sym-62171"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 91 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10202(const IAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 91–139

```
90 Захват лямбды — [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]
92 Если (!ObjectEventsTrack.IsValid())
94   Записывает в ObjectEventsTrack значение GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo)
97 Объявляет — auto FindSkeletalMeshPoseTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FSkeletalMeshPoseTrack>(); };
102 Объявляет — TSharedPtr<FSkeletalMeshPoseTrack> ExistingSkeletalMeshPoseTrack = StaticCastSharedPtr<FSkeletalMeshPoseTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindSkeletalMeshPoseTrack));
103 Если (!ExistingSkeletalMeshPoseTrack.IsValid())
105   Объявляет — TSharedPtr<FSkeletalMeshPoseTrack> SkeletalMeshPoseTrack = MakeShared<FSkeletalMeshPoseTrack>(*this, ObjectId, InObjectInfo.Name);
106   Вызывает SkeletalMeshPoseTrack->SetVisibilityFlag(bSkeletalMeshPoseTracksEnabled)
107   Вызывает SkeletalMeshPoseTracks.Add(SkeletalMeshPoseTrack.ToSharedRef())
109   Вызывает InTimingViewSession.AddScrollableTrack(SkeletalMeshPoseTrack)
110   Вызывает GameplaySharedData.InvalidateObjectTracksOrder()
112   Вызывает ObjectEventsTrack->GetGameplayTrack().AddChildTrack(SkeletalMeshPoseTrack->GetGameplayTrack())
114   Вызывает GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true)
117 Если (bInHasCurves)
119   Объявляет — auto FindSkeletalMeshCurvesTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FSkeletalMeshCurvesTrack>(); };
124   Объявляет — TSharedPtr<FSkeletalMeshCurvesTrack> ExistingSkeletalMeshCurvesTrack = StaticCastSharedPtr<FSkeletalMeshCurvesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindSkeletalMeshCurvesTrack));
125   Если (!ExistingSkeletalMeshCurvesTrack.IsValid())
127     Объявляет — TSharedPtr<FSkeletalMeshCurvesTrack> SkeletalMeshCurvesTrack = MakeShared<FSkeletalMeshCurvesTrack>(*this, ObjectId, InObjectInfo.Name);
128     Вызывает SkeletalMeshCurvesTrack->SetVisibilityFlag(bSkeletalMeshCurveTracksEnabled)
129     Вызывает SkeletalMeshCurvesTracks.Add(SkeletalMeshCurvesTrack.ToSharedRef())
131     Вызывает InTimingViewSession.AddScrollableTrack(SkeletalMeshCurvesTrack)
132     Вызывает GameplaySharedData.InvalidateObjectTracksOrder()
134     Вызывает ObjectEventsTrack->GetGameplayTrack().AddChildTrack(SkeletalMeshCurvesTrack->GetGameplayTrack())
136     Вызывает GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true)
```

<a id="sym-62172"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10202::__anon5523cea10302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 98 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10202::__anon5523cea10302(const FBaseTimingTrack& InTrack)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает InTrack.Is<FSkeletalMeshPoseTrack>()
```

<a id="sym-62173"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10202::__anon5523cea10402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 120 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10202::__anon5523cea10402(const FBaseTimingTrack& InTrack)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — []
121 Возвращает InTrack.Is<FSkeletalMeshCurvesTrack>()
```

<a id="sym-62174"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 142 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10502(const IAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 142–167

```
141 Захват лямбды — [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]
143 Если (!ObjectEventsTrack.IsValid())
145   Записывает в ObjectEventsTrack значение GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo)
148 Объявляет — auto FindTickRecordTrackWithAssetId = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimationTickRecordsTrack>(); };
153 Объявляет — TSharedPtr<FAnimationTickRecordsTrack> ExistingAnimationTickRecordsTrack = StaticCastSharedPtr<FAnimationTickRecordsTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindTickRecordTrackWithAssetId));
154 Если (!ExistingAnimationTickRecordsTrack.IsValid())
156   Объявляет — TSharedPtr<FAnimationTickRecordsTrack> AnimationTickRecordsTrack = MakeShared<FAnimationTickRecordsTrack>(*this, ObjectId, InObjectInfo.Name);
157   Вызывает AnimationTickRecordsTrack->SetVisibilityFlag(bTickRecordTracksEnabled)
158   Вызывает AnimationTickRecordsTracks.Add(AnimationTickRecordsTrack.ToSharedRef())
160   Вызывает InTimingViewSession.AddScrollableTrack(AnimationTickRecordsTrack)
161   Вызывает GameplaySharedData.InvalidateObjectTracksOrder()
163   Вызывает ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimationTickRecordsTrack->GetGameplayTrack())
165   Вызывает GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true)
```

<a id="sym-62175"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10502::__anon5523cea10602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 149 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10502::__anon5523cea10602(const FBaseTimingTrack& InTrack)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — []
150 Возвращает InTrack.Is<FAnimationTickRecordsTrack>()
```

<a id="sym-62176"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 170 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10702(const IAnimationProvider::AnimGraphTimeline& InTimeline)
```

Лямбда AST · строки 170–195

```
169 Захват лямбды — [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]
171 Если (!ObjectEventsTrack.IsValid())
173   Записывает в ObjectEventsTrack значение GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo)
176 Объявляет — auto FindAnimNodesTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimNodesTrack>(); };
181 Объявляет — TSharedPtr<FAnimNodesTrack> ExistingAnimNodesTrack = StaticCastSharedPtr<FAnimNodesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindAnimNodesTrack));
182 Если (!ExistingAnimNodesTrack.IsValid())
184   Объявляет — TSharedPtr<FAnimNodesTrack> AnimNodesTrack = MakeShared<FAnimNodesTrack>(*this, ObjectId, InObjectInfo.Name);
185   Вызывает AnimNodesTrack->SetVisibilityFlag(bAnimNodeTracksEnabled)
186   Вызывает AnimNodesTracks.Add(AnimNodesTrack.ToSharedRef())
188   Вызывает InTimingViewSession.AddScrollableTrack(AnimNodesTrack)
189   Вызывает GameplaySharedData.InvalidateObjectTracksOrder()
191   Вызывает ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimNodesTrack->GetGameplayTrack())
193   Вызывает GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true)
```

<a id="sym-62177"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10702::__anon5523cea10802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 177 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10702::__anon5523cea10802(const FBaseTimingTrack& InTrack)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Возвращает InTrack.Is<FAnimNodesTrack>()
```

<a id="sym-62178"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 198 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10902()
```

Лямбда AST · строки 198–223

```
197 Захват лямбды — [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]
199 Если (!ObjectEventsTrack.IsValid())
201   Записывает в ObjectEventsTrack значение GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo)
204 Объявляет — auto FindAnimNotifyTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FAnimNotifiesTrack>(); };
209 Объявляет — TSharedPtr<FAnimNotifiesTrack> ExistingAnimNotifyTrack = StaticCastSharedPtr<FAnimNotifiesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindAnimNotifyTrack));
210 Если (!ExistingAnimNotifyTrack.IsValid())
212   Объявляет — TSharedPtr<FAnimNotifiesTrack> AnimNotifyTrack = MakeShared<FAnimNotifiesTrack>(*this, ObjectId, InObjectInfo.Name);
213   Вызывает AnimNotifyTrack->SetVisibilityFlag(bAnimNotifyTracksEnabled)
214   Вызывает AnimNotifyTracks.Add(AnimNotifyTrack.ToSharedRef())
216   Вызывает InTimingViewSession.AddScrollableTrack(AnimNotifyTrack)
217   Вызывает GameplaySharedData.InvalidateObjectTracksOrder()
219   Вызывает ObjectEventsTrack->GetGameplayTrack().AddChildTrack(AnimNotifyTrack->GetGameplayTrack())
221   Вызывает GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true)
```

<a id="sym-62179"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10902::__anon5523cea10a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 205 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10902::__anon5523cea10a02(const FBaseTimingTrack& InTrack)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — []
206 Возвращает InTrack.Is<FAnimNotifiesTrack>()
```

<a id="sym-62180"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 226 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10b02(const IAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&ProcessNotifyTimeline]
227 Вызывает ProcessNotifyTimeline()
```

<a id="sym-62181"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 231 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10c02(uint32 InNotifyNameId, const IAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [&ProcessNotifyTimeline]
232 Вызывает ProcessNotifyTimeline()
```

<a id="sym-62182"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 236 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10d02(const IAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 236–261

```
235 Захват лямбды — [this, ObjectId, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]
237 Если (!ObjectEventsTrack.IsValid())
239   Записывает в ObjectEventsTrack значение GameplaySharedData.GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo)
242 Объявляет — auto FindMontageTrack = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FMontageTrack>(); };
247 Объявляет — TSharedPtr<FMontageTrack> ExistingMontageTrack = StaticCastSharedPtr<FMontageTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(ObjectId, FindMontageTrack));
248 Если (!ExistingMontageTrack.IsValid())
250   Объявляет — TSharedPtr<FMontageTrack> MontageTrack = MakeShared<FMontageTrack>(*this, ObjectId, InObjectInfo.Name);
251   Вызывает MontageTrack->SetVisibilityFlag(bMontageTracksEnabled)
252   Вызывает MontageTracks.Add(MontageTrack.ToSharedRef())
254   Вызывает InTimingViewSession.AddScrollableTrack(MontageTrack)
255   Вызывает GameplaySharedData.InvalidateObjectTracksOrder()
257   Вызывает ObjectEventsTrack->GetGameplayTrack().AddChildTrack(MontageTrack->GetGameplayTrack())
259   Вызывает GameplaySharedData.MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true)
```

<a id="sym-62183"></a>

## FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10d02::__anon5523cea10e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 243 · function

```
FAnimationSharedData::Tick::__anon5523cea10102::__anon5523cea10d02::__anon5523cea10e02(const FBaseTimingTrack& InTrack)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — []
244 Возвращает InTrack.Is<FMontageTrack>()
```

<a id="sym-62184"></a>

## FAnimationSharedData::ExtendFilterMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 280 · function

```
void FAnimationSharedData::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 280–403

```
282 Вызывает InMenuBuilder.BeginSection("AnimationTracks", LOCTEXT("AnimationHeader", "Animation"))
284 Ветка препроцессора — #if WITH_EDITOR
285   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ShowAllMeshes", "Show All Mesh Poses"), LOCTEXT("ShowAllMeshes_Tooltip", "Show all skeletal mesh poses"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ShowAllMeshes)), NAME_None, EUserInterfaceActionType::Button )
295   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("HideAllMeshes", "Hide All Mesh Poses"), LOCTEXT("HideAllMeshes_Tooltip", "Hide all skeletal mesh poses"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::HideAllMeshes)), NAME_None, EUserInterfaceActionType::Button )
306 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleAnimationTracks", "Animation Tracks"), LOCTEXT("ToggleAnimationTracks_Tooltip", "Show/hide all animation tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleAnimationTracks), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FAnimationSharedData::AreAllAnimationTracksEnabled)), NAME_None, EUserInterfaceActionType::ToggleButton )
318 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleSkelMeshPoseTracks", "Pose Tracks"), LOCTEXT("ToggleSkelMeshPoseTracks_Tooltip", "Show/hide the skeletal mesh pose tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleSkeletalMeshPoseTracks), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bSkeletalMeshPoseTracksEnabled; })), NAME_None, EUserInterfaceActionType::ToggleButton )
330 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleSkelMeshCurveTracks", "Curve Tracks"), LOCTEXT("ToggleSkelMeshCurveTracks_Tooltip", "Show/hide the skeletal mesh curve tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleSkeletalMeshCurveTracks), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bSkeletalMeshCurveTracksEnabled; })), NAME_None, EUserInterfaceActionType::ToggleButton )
342 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleAnimTickRecordTracks", "Blend Weights Tracks"), LOCTEXT("ToggleAnimTickRecordTracks_Tooltip", "Show/hide the blend weights (tick records) tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleTickRecordTracks), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bTickRecordTracksEnabled; })), NAME_None, EUserInterfaceActionType::ToggleButton )
354 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleAnimNodeTracks", "Graph Tracks"), LOCTEXT("ToggleAnimNodeTracks_Tooltip", "Show/hide the animation graph tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleAnimNodeTracks), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bAnimNodeTracksEnabled; })), NAME_None, EUserInterfaceActionType::ToggleButton )
366 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleAnimNotifyTracks", "Notify Tracks"), LOCTEXT("ToggleAnimNotifyTracks_Tooltip", "Show/hide the animation notify/sync marker tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleAnimNotifyTracks), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bAnimNotifyTracksEnabled; })), NAME_None, EUserInterfaceActionType::ToggleButton )
378 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleMontageTracks", "Montage Tracks"), LOCTEXT("ToggleMontageTracks_Tooltip", "Show/hide the montage tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleMontageTracks), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bMontageTracksEnabled; })), NAME_None, EUserInterfaceActionType::ToggleButton )
390 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ShowTransportControls", "Show Transport Controls"), LOCTEXT("ShowTransportControls_Tooltip", "Show the transport controls"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FAnimationSharedData::ToggleTransportControls), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FAnimationSharedData::ShouldShowTransportControls)), NAME_None, EUserInterfaceActionType::ToggleButton )
402 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-62185"></a>

## FAnimationSharedData::ExtendFilterMenu::__anon5523cea10f02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 325 · function

```
FAnimationSharedData::ExtendFilterMenu::__anon5523cea10f02()
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [this]
325 Возвращает bSkeletalMeshPoseTracksEnabled
```

<a id="sym-62186"></a>

## FAnimationSharedData::ExtendFilterMenu::__anon5523cea11002

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 337 · function

```
FAnimationSharedData::ExtendFilterMenu::__anon5523cea11002()
```

Лямбда AST · строки 337–337

```
337 Захват лямбды — [this]
337 Возвращает bSkeletalMeshCurveTracksEnabled
```

<a id="sym-62187"></a>

## FAnimationSharedData::ExtendFilterMenu::__anon5523cea11102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 349 · function

```
FAnimationSharedData::ExtendFilterMenu::__anon5523cea11102()
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [this]
349 Возвращает bTickRecordTracksEnabled
```

<a id="sym-62188"></a>

## FAnimationSharedData::ExtendFilterMenu::__anon5523cea11202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 361 · function

```
FAnimationSharedData::ExtendFilterMenu::__anon5523cea11202()
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [this]
361 Возвращает bAnimNodeTracksEnabled
```

<a id="sym-62189"></a>

## FAnimationSharedData::ExtendFilterMenu::__anon5523cea11302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 373 · function

```
FAnimationSharedData::ExtendFilterMenu::__anon5523cea11302()
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [this]
373 Возвращает bAnimNotifyTracksEnabled
```

<a id="sym-62190"></a>

## FAnimationSharedData::ExtendFilterMenu::__anon5523cea11402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 385 · function

```
FAnimationSharedData::ExtendFilterMenu::__anon5523cea11402()
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [this]
385 Возвращает bMontageTracksEnabled
```

<a id="sym-62191"></a>

## FAnimationSharedData::ToggleAnimationTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 405 · function

```
void FAnimationSharedData::ToggleAnimationTracks()
```

AST · строки 405–445

```
407 Объявляет — bool bAnimationTracksEnabled = !AreAllAnimationTracksEnabled();
409 Записывает в bSkeletalMeshPoseTracksEnabled значение bAnimationTracksEnabled
410 Записывает в bSkeletalMeshCurveTracksEnabled значение bAnimationTracksEnabled
411 Записывает в bTickRecordTracksEnabled значение bAnimationTracksEnabled
412 Записывает в bAnimNodeTracksEnabled значение bAnimationTracksEnabled
413 Записывает в bAnimNotifyTracksEnabled значение bAnimationTracksEnabled
414 Записывает в bMontageTracksEnabled значение bAnimNotifyTracksEnabled
416 Перебор — for(TSharedRef<FSkeletalMeshPoseTrack> PoseTrack : SkeletalMeshPoseTracks)
418   Вызывает PoseTrack->SetVisibilityFlag(bAnimationTracksEnabled)
421 Перебор — for(TSharedRef<FSkeletalMeshCurvesTrack> CurvesTrack : SkeletalMeshCurvesTracks)
423   Вызывает CurvesTrack->SetVisibilityFlag(bAnimationTracksEnabled)
426 Перебор — for(TSharedRef<FAnimationTickRecordsTrack> TickRecordTrack : AnimationTickRecordsTracks)
428   Вызывает TickRecordTrack->SetVisibilityFlag(bAnimationTracksEnabled)
431 Перебор — for(TSharedRef<FAnimNodesTrack> AnimNodesTrack : AnimNodesTracks)
433   Вызывает AnimNodesTrack->SetVisibilityFlag(bAnimationTracksEnabled)
436 Перебор — for(TSharedRef<FAnimNotifiesTrack> AnimNotifyTrack : AnimNotifyTracks)
438   Вызывает AnimNotifyTrack->SetVisibilityFlag(bAnimationTracksEnabled)
441 Перебор — for(TSharedRef<FMontageTrack> MontageTrack : MontageTracks)
443   Вызывает MontageTrack->SetVisibilityFlag(bAnimationTracksEnabled)
```

<a id="sym-62192"></a>

## FAnimationSharedData::AreAllAnimationTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 447 · function

```
bool FAnimationSharedData::AreAllAnimationTracksEnabled() const
```

AST · строки 447–450

```
449 Возвращает bSkeletalMeshPoseTracksEnabled && bSkeletalMeshCurveTracksEnabled && bTickRecordTracksEnabled && bAnimNodeTracksEnabled && bAnimNotifyTracksEnabled && bMontageTracksEnabled
```

<a id="sym-62193"></a>

## FAnimationSharedData::AreAnyAnimationTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 452 · function

```
bool FAnimationSharedData::AreAnyAnimationTracksEnabled() const
```

AST · строки 452–455

```
454 Возвращает bSkeletalMeshPoseTracksEnabled || bSkeletalMeshCurveTracksEnabled || bTickRecordTracksEnabled || bAnimNodeTracksEnabled || bAnimNotifyTracksEnabled || bMontageTracksEnabled
```

<a id="sym-62194"></a>

## FAnimationSharedData::ToggleSkeletalMeshPoseTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 457 · function

```
void FAnimationSharedData::ToggleSkeletalMeshPoseTracks()
```

AST · строки 457–465

```
459 Записывает в bSkeletalMeshPoseTracksEnabled значение !bSkeletalMeshPoseTracksEnabled
461 Перебор — for(TSharedRef<FSkeletalMeshPoseTrack> PoseTrack : SkeletalMeshPoseTracks)
463   Вызывает PoseTrack->SetVisibilityFlag(bSkeletalMeshPoseTracksEnabled)
```

<a id="sym-62195"></a>

## FAnimationSharedData::ToggleSkeletalMeshCurveTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 467 · function

```
void FAnimationSharedData::ToggleSkeletalMeshCurveTracks()
```

AST · строки 467–475

```
469 Записывает в bSkeletalMeshCurveTracksEnabled значение !bSkeletalMeshCurveTracksEnabled
471 Перебор — for(TSharedRef<FSkeletalMeshCurvesTrack> CurvesTrack : SkeletalMeshCurvesTracks)
473   Вызывает CurvesTrack->SetVisibilityFlag(bSkeletalMeshCurveTracksEnabled)
```

<a id="sym-62196"></a>

## FAnimationSharedData::ToggleTickRecordTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 477 · function

```
void FAnimationSharedData::ToggleTickRecordTracks()
```

AST · строки 477–485

```
479 Записывает в bTickRecordTracksEnabled значение !bTickRecordTracksEnabled
481 Перебор — for(TSharedRef<FAnimationTickRecordsTrack> TickRecordsTrack : AnimationTickRecordsTracks)
483   Вызывает TickRecordsTrack->SetVisibilityFlag(bTickRecordTracksEnabled)
```

<a id="sym-62197"></a>

## FAnimationSharedData::ToggleAnimNodeTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 487 · function

```
void FAnimationSharedData::ToggleAnimNodeTracks()
```

AST · строки 487–495

```
489 Записывает в bAnimNodeTracksEnabled значение !bAnimNodeTracksEnabled
491 Перебор — for(TSharedRef<FAnimNodesTrack> AnimNodesTrack : AnimNodesTracks)
493   Вызывает AnimNodesTrack->SetVisibilityFlag(bAnimNodeTracksEnabled)
```

<a id="sym-62198"></a>

## FAnimationSharedData::ToggleAnimNotifyTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 497 · function

```
void FAnimationSharedData::ToggleAnimNotifyTracks()
```

AST · строки 497–505

```
499 Записывает в bAnimNotifyTracksEnabled значение !bAnimNotifyTracksEnabled
501 Перебор — for(TSharedRef<FAnimNotifiesTrack> AnimNotifyTrack : AnimNotifyTracks)
503   Вызывает AnimNotifyTrack->SetVisibilityFlag(bAnimNotifyTracksEnabled)
```

<a id="sym-62199"></a>

## FAnimationSharedData::ToggleMontageTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 507 · function

```
void FAnimationSharedData::ToggleMontageTracks()
```

AST · строки 507–515

```
509 Записывает в bMontageTracksEnabled значение !bMontageTracksEnabled
511 Перебор — for(TSharedRef<FMontageTrack> MontageTrack : MontageTracks)
513   Вызывает MontageTrack->SetVisibilityFlag(bMontageTracksEnabled)
```

<a id="sym-62200"></a>

## FAnimationSharedData::ToggleTransportControls

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 517 · function

```
void FAnimationSharedData::ToggleTransportControls()
```

AST · строки 517–520

```
519 Записывает в bShowTransportControls значение !bShowTransportControls
```

<a id="sym-62201"></a>

## FAnimationSharedData::OnTimeMarkerChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 522 · function

```
void FAnimationSharedData::OnTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

AST · строки 522–558

```
524 Записывает в bTimeMarkerValid значение InTimeMarker != std::numeric_limits<double>::infinity()
525 Записывает в MarkerTime значение InTimeMarker
527 Если (bTimeMarkerValid && AnalysisSession != nullptr)
529   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
531   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
532   Записывает в bMarkerFrameValid значение FramesProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, MarkerTime, MarkerFrame)
534 Иначе
536   Записывает в MarkerFrame значение TraceServices::FFrame()
537   Записывает в bMarkerFrameValid значение false
540 Ветка препроцессора — #if WITH_EDITOR
541   Перебор — for(const TSharedRef<FAnimNodesTrack>& AnimNodesTrack : AnimNodesTracks)
543     Вызывает AnimNodesTrack->UpdateDebugData(MarkerFrame)
546   Вызывает InvalidateViewports()
549   Объявляет — UWorld* WorldToUse = FGameplayTimingViewExtender::GetWorldToVisualize();
550   Перебор — for(TSharedRef<FSkeletalMeshPoseTrack> PoseTrack : SkeletalMeshPoseTracks)
552     Если (bTimeMarkerValid && PoseTrack->IsPotentiallyDebugged())
554       Вызывает PoseTrack->DrawPoses(WorldToUse, MarkerTime, MarkerFrame.StartTime, MarkerFrame.EndTime)
```

<a id="sym-62202"></a>

## FAnimationSharedData::InvalidateViewports

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 561 · function

```
void FAnimationSharedData::InvalidateViewports() const
```

AST · строки 561–574

```
563 Объявляет — UEditorEngine* Engine = Cast<UEditorEngine>(GEngine);
564 Если (GIsEditor && Engine != nullptr)
566   Перебор — for (FEditorViewportClient* ViewportClient : Engine->GetAllViewportClients())
568     Если (ViewportClient)
570       Вызывает ViewportClient->Invalidate()
```

<a id="sym-62203"></a>

## FAnimationSharedData::EnumerateSkeletalMeshPoseTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 577 · function

```
void FAnimationSharedData::EnumerateSkeletalMeshPoseTracks(TFunctionRef<void (const TSharedRef<FSkeletalMeshPoseTrack> &)> InCallback) const
```

AST · строки 577–583

```
579 Перебор — for(const TSharedRef<FSkeletalMeshPoseTrack>& Track : SkeletalMeshPoseTracks)
581   Вызывает InCallback(Track)
```

<a id="sym-62204"></a>

## FAnimationSharedData::FindSkeletalMeshPoseTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 585 · function

```
TSharedPtr<FSkeletalMeshPoseTrack> FAnimationSharedData::FindSkeletalMeshPoseTrack(uint64 InComponentId) const
```

AST · строки 585–598

```
587 Объявляет — TSharedPtr<FSkeletalMeshPoseTrack> FoundTrack;
589 Вызывает EnumerateSkeletalMeshPoseTracks([&FoundTrack, InComponentId](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { if(InTrack->GetGameplayTrack().GetObjectId() == InComponentId) { FoundTrack = InTrack; } })
597 Возвращает FoundTrack
```

<a id="sym-62205"></a>

## FAnimationSharedData::FindSkeletalMeshPoseTrack::__anon5523cea11502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 590 · function

```
FAnimationSharedData::FindSkeletalMeshPoseTrack::__anon5523cea11502(const TSharedRef<FSkeletalMeshPoseTrack>& InTrack)
```

Лямбда AST · строки 590–595

```
589 Захват лямбды — [&FoundTrack, InComponentId]
591 Если (InTrack->GetGameplayTrack().GetObjectId() == InComponentId)
593   Записывает в FoundTrack значение InTrack
```

<a id="sym-62206"></a>

## FAnimationSharedData::EnumerateAnimNodesTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 600 · function

```
void FAnimationSharedData::EnumerateAnimNodesTracks(TFunctionRef<void (const TSharedRef<FAnimNodesTrack> &)> InCallback) const
```

AST · строки 600–606

```
602 Перебор — for(const TSharedRef<FAnimNodesTrack>& Track : AnimNodesTracks)
604   Вызывает InCallback(Track)
```

<a id="sym-62207"></a>

## FAnimationSharedData::FindAnimNodesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 608 · function

```
TSharedPtr<FAnimNodesTrack> FAnimationSharedData::FindAnimNodesTrack(uint64 InAnimInstanceId) const
```

AST · строки 608–621

```
610 Объявляет — TSharedPtr<FAnimNodesTrack> FoundTrack;
612 Вызывает EnumerateAnimNodesTracks([&FoundTrack, InAnimInstanceId](const TSharedRef<FAnimNodesTrack>& InTrack) { if(InTrack->GetGameplayTrack().GetObjectId() == InAnimInstanceId) { FoundTrack = InTrack; } })
620 Возвращает FoundTrack
```

<a id="sym-62208"></a>

## FAnimationSharedData::FindAnimNodesTrack::__anon5523cea11602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 613 · function

```
FAnimationSharedData::FindAnimNodesTrack::__anon5523cea11602(const TSharedRef<FAnimNodesTrack>& InTrack)
```

Лямбда AST · строки 613–618

```
612 Захват лямбды — [&FoundTrack, InAnimInstanceId]
614 Если (InTrack->GetGameplayTrack().GetObjectId() == InAnimInstanceId)
616   Записывает в FoundTrack значение InTrack
```

<a id="sym-62209"></a>

## FAnimationSharedData::DrawPoses

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 625 · function

```
void FAnimationSharedData::DrawPoses(UWorld * InWorld)
```

AST · строки 625–637

```
627 Перебор — for(TSharedRef<FSkeletalMeshPoseTrack> PoseTrack : SkeletalMeshPoseTracks)
629   Если (PoseTrack->IsVisible())
631     Если (bTimeMarkerValid && bMarkerFrameValid && PoseTrack->ShouldDrawPose())
633       Вызывает PoseTrack->DrawPoses(InWorld, MarkerTime, MarkerFrame.StartTime, MarkerFrame.EndTime)
```

<a id="sym-62210"></a>

## FAnimationSharedData::GetCustomDebugObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 643 · function

```
void FAnimationSharedData::GetCustomDebugObjects(const IAnimationBlueprintEditor & InAnimationBlueprintEditor,TArray<FCustomDebugObject> & OutDebugList)
```

AST · строки 643–652

```
645 Перебор — for(const TSharedRef<FAnimNodesTrack>& AnimNodesTrack : AnimNodesTracks)
647   Если (AnimNodesTrack->IsVisible())
649     Вызывает AnimNodesTrack->GetCustomDebugObjects(InAnimationBlueprintEditor, OutDebugList)
```

<a id="sym-62211"></a>

## FAnimationSharedData::ShowAllMeshes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 654 · function

```
void FAnimationSharedData::ShowAllMeshes()
```

AST · строки 654–662

```
656 Перебор — for(TSharedRef<FSkeletalMeshPoseTrack> PoseTrack : SkeletalMeshPoseTracks)
658   Вызывает PoseTrack->SetDrawPose(true)
661 Вызывает InvalidateViewports()
```

<a id="sym-62212"></a>

## FAnimationSharedData::HideAllMeshes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 664 · function

```
void FAnimationSharedData::HideAllMeshes()
```

AST · строки 664–672

```
666 Перебор — for(TSharedRef<FSkeletalMeshPoseTrack> PoseTrack : SkeletalMeshPoseTracks)
668   Вызывает PoseTrack->SetDrawPose(false)
671 Вызывает InvalidateViewports()
```

<a id="sym-62213"></a>

## FAnimationSharedData::OpenAnimGraphTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 676 · function

```
void FAnimationSharedData::OpenAnimGraphTab(uint64 InAnimInstanceId) const
```

AST · строки 676–715

```
678 Если (TimingViewSession && AnalysisSession)
680   Объявляет — FGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<FGameplayInsightsModule>("GameplayInsights");
681   Объявляет — TSharedRef<SDockTab> Tab = GameplayInsightsModule.SpawnTimingProfilerDocumentTab( FGameplaySharedData::FSearchForTab([this, InAnimInstanceId]() { return FGameplaySharedData::FindDocumentTab(WeakAnimGraphDocumentTabs, [InAnimInstanceId](const TSharedRef<SDockTab>& InDockTab) { return StaticCastSharedRef<SAnimGraphSchematicView>(InDockTab->GetContent())->GetAnimInstanceId() == InAnimInstanceId; }); }) );
691   Объявляет — TSharedPtr<SAnimGraphSchematicView> AnimGraphView = SNew(SAnimGraphSchematicView, InAnimInstanceId, TimingViewSession->GetTimeMarker(), *AnalysisSession);
692   Вызывает TimingViewSession->OnTimeMarkerChanged().AddLambda( [AnimGraphViewWeakPtr = TWeakPtr<SAnimGraphSchematicView>(AnimGraphView)](UE::Insights::Timing::ETimeChangedFlags InFlags, double TimeMarker) { if (AnimGraphViewWeakPtr.IsValid()) { AnimGraphViewWeakPtr.Pin()->SetTimeMarker(TimeMarker); } })
701   Вызывает Tab->SetContent(AnimGraphView.ToSharedRef())
702   Вызывает WeakAnimGraphDocumentTabs.Add(Tab)
704   Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
705   Если (GameplayProvider)
707     Объявляет — FString ObjectName;
709     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
710     Записывает в ObjectName значение GameplayProvider->GetObjectInfo(InAnimInstanceId).Name
712     Вызывает Tab->SetLabel(FText::FromString(ObjectName))
```

<a id="sym-62214"></a>

## FAnimationSharedData::OpenAnimGraphTab::__anon5523cea11702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 683 · function

```
FAnimationSharedData::OpenAnimGraphTab::__anon5523cea11702()
```

Лямбда AST · строки 683–688

```
682 Захват лямбды — [this, InAnimInstanceId]
684 Возвращает FGameplaySharedData::FindDocumentTab(WeakAnimGraphDocumentTabs, [InAnimInstanceId](const TSharedRef<SDockTab>& InDockTab) { return StaticCastSharedRef<SAnimGraphSchematicView>(InDockTab->GetContent())->GetAnimInstanceId() == InAnimInstanceId; })
```

<a id="sym-62215"></a>

## FAnimationSharedData::OpenAnimGraphTab::__anon5523cea11702::__anon5523cea11802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 685 · function

```
FAnimationSharedData::OpenAnimGraphTab::__anon5523cea11702::__anon5523cea11802(const TSharedRef<SDockTab>& InDockTab)
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [InAnimInstanceId]
686 Возвращает StaticCastSharedRef<SAnimGraphSchematicView>(InDockTab->GetContent())->GetAnimInstanceId() == InAnimInstanceId
```

<a id="sym-62216"></a>

## FAnimationSharedData::OpenAnimGraphTab::__anon5523cea11902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.cpp, строка 694 · function

```
FAnimationSharedData::OpenAnimGraphTab::__anon5523cea11902(UE::Insights::Timing::ETimeChangedFlags InFlags, double TimeMarker)
```

Лямбда AST · строки 694–699

```
693 Захват лямбды — [AnimGraphViewWeakPtr = TWeakPtr<SAnimGraphSchematicView>(AnimGraphView)]
695 Если (AnimGraphViewWeakPtr.IsValid())
697   Вызывает AnimGraphViewWeakPtr.Pin()->SetTimeMarker(TimeMarker)
```

<a id="sym-62217"></a>

## FAnimationSharedData::FAnimationSharedData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 28 · prototype

```
FAnimationSharedData::FAnimationSharedData(FGameplaySharedData & InGameplaySharedData)
```

[Разбор связанной реализации](symbols-0063.md#sym-62166)

<a id="sym-62218"></a>

## FAnimationSharedData::OnBeginSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 30 · prototype

```
void FAnimationSharedData::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62167)

<a id="sym-62219"></a>

## FAnimationSharedData::OnEndSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 31 · prototype

```
void FAnimationSharedData::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62168)

<a id="sym-62220"></a>

## FAnimationSharedData::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 32 · prototype

```
void FAnimationSharedData::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62169)

<a id="sym-62221"></a>

## FAnimationSharedData::ExtendFilterMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 33 · prototype

```
void FAnimationSharedData::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0063.md#sym-62184)

<a id="sym-62222"></a>

## FAnimationSharedData::DrawPoses

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 36 · prototype

```
void FAnimationSharedData::DrawPoses(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0063.md#sym-62209)

<a id="sym-62223"></a>

## FAnimationSharedData::GetCustomDebugObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 41 · prototype

```
void FAnimationSharedData::GetCustomDebugObjects(const IAnimationBlueprintEditor & InAnimationBlueprintEditor,TArray<FCustomDebugObject> & OutDebugList)
```

[Разбор связанной реализации](symbols-0063.md#sym-62210)

Комментарий исходника

```
Get the debug objects to plug into the anim BP debugger
```

<a id="sym-62224"></a>

## FAnimationSharedData::InvalidateViewports

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 44 · prototype

```
void FAnimationSharedData::InvalidateViewports() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62202)

Комментарий исходника

```
Helper function to invalidate all viewports so non-realtime viewports update correctly.
```

<a id="sym-62225"></a>

## FAnimationSharedData::ShowAllMeshes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 47 · prototype

```
void FAnimationSharedData::ShowAllMeshes()
```

[Разбор связанной реализации](symbols-0063.md#sym-62211)

Комментарий исходника

```
Show all the meshes
```

<a id="sym-62226"></a>

## FAnimationSharedData::HideAllMeshes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 50 · prototype

```
void FAnimationSharedData::HideAllMeshes()
```

[Разбор связанной реализации](symbols-0063.md#sym-62212)

Комментарий исходника

```
Hide all the meshes
```

<a id="sym-62227"></a>

## FAnimationSharedData::AreAllAnimationTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 54 · prototype

```
bool FAnimationSharedData::AreAllAnimationTracksEnabled() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62192)

Комментарий исходника

```
Check whether all animation tracks are enabled
```

<a id="sym-62228"></a>

## FAnimationSharedData::AreAnyAnimationTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 57 · prototype

```
bool FAnimationSharedData::AreAnyAnimationTracksEnabled() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62193)

Комментарий исходника

```
Check whether any animation tracks are enabled
```

<a id="sym-62229"></a>

## FAnimationSharedData::GetAnalysisSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 60 · function

```
const TraceServices::IAnalysisSession & FAnimationSharedData::GetAnalysisSession() const
```

Границы Ctags · строки 60–60

```
60 Возвращает *AnalysisSession
```

<a id="sym-62230"></a>

## FAnimationSharedData::IsAnalysisSessionValid

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 63 · function

```
bool FAnimationSharedData::IsAnalysisSessionValid() const
```

Результат определяет оператор != для левого операнда AnalysisSession и правого операнда nullptr.

AST · строки 63–63

```
63 Возвращает AnalysisSession != nullptr
```

<a id="sym-62231"></a>

## FAnimationSharedData::GetGameplaySharedData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 66 · function

```
const FGameplaySharedData & FAnimationSharedData::GetGameplaySharedData() const
```

Границы Ctags · строки 66–66

```
66 Возвращает GameplaySharedData
```

<a id="sym-62232"></a>

## FAnimationSharedData::EnumerateSkeletalMeshPoseTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 69 · prototype

```
void FAnimationSharedData::EnumerateSkeletalMeshPoseTracks(TFunctionRef<void (const TSharedRef<FSkeletalMeshPoseTrack> &)> InCallback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62203)

Комментарий исходника

```
Enumerate skeletal mesh pose tracks
```

<a id="sym-62233"></a>

## FAnimationSharedData::FindSkeletalMeshPoseTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 72 · prototype

```
TSharedPtr<FSkeletalMeshPoseTrack> FAnimationSharedData::FindSkeletalMeshPoseTrack(uint64 InComponentId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62204)

Комментарий исходника

```
Find a skeletal mesh track with the specified component ID
```

<a id="sym-62234"></a>

## FAnimationSharedData::EnumerateAnimNodesTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 75 · prototype

```
void FAnimationSharedData::EnumerateAnimNodesTracks(TFunctionRef<void (const TSharedRef<FAnimNodesTrack> &)> InCallback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62206)

Комментарий исходника

```
Enumerate anim nodes tracks
```

<a id="sym-62235"></a>

## FAnimationSharedData::FindAnimNodesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 78 · prototype

```
TSharedPtr<FAnimNodesTrack> FAnimationSharedData::FindAnimNodesTrack(uint64 InAnimInstanceId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62207)

Комментарий исходника

```
Find an anim nodes track with the specified anim instance ID
```

<a id="sym-62236"></a>

## FAnimationSharedData::OpenAnimGraphTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 81 · prototype

```
void FAnimationSharedData::OpenAnimGraphTab(uint64 InAnimInstanceId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62213)

Комментарий исходника

```
Open an anim graph tab to see its schematic view
```

<a id="sym-62237"></a>

## FAnimationSharedData::GetCurrentMarkerFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 84 · function

```
bool FAnimationSharedData::GetCurrentMarkerFrame(TraceServices::FFrame & OutFrame) const
```

AST · строки 84–84

```
84 Записывает в OutFrame значение MarkerFrame
84 Возвращает bMarkerFrameValid
```

<a id="sym-62238"></a>

## FAnimationSharedData::ShouldShowTransportControls

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 87 · function

```
bool FAnimationSharedData::ShouldShowTransportControls()
```

AST · строки 87–87

```
87 Возвращает bShowTransportControls
```

<a id="sym-62239"></a>

## FAnimationSharedData::ToggleAnimationTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 91 · prototype

```
void FAnimationSharedData::ToggleAnimationTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62191)

Комментарий исходника

```
UI handlers
```

<a id="sym-62240"></a>

## FAnimationSharedData::OnTimeMarkerChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 92 · prototype

```
void FAnimationSharedData::OnTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

[Разбор связанной реализации](symbols-0063.md#sym-62201)

<a id="sym-62241"></a>

## FAnimationSharedData::ToggleSkeletalMeshPoseTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 93 · prototype

```
void FAnimationSharedData::ToggleSkeletalMeshPoseTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62194)

<a id="sym-62242"></a>

## FAnimationSharedData::ToggleSkeletalMeshCurveTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 94 · prototype

```
void FAnimationSharedData::ToggleSkeletalMeshCurveTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62195)

<a id="sym-62243"></a>

## FAnimationSharedData::ToggleTickRecordTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 95 · prototype

```
void FAnimationSharedData::ToggleTickRecordTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62196)

<a id="sym-62244"></a>

## FAnimationSharedData::ToggleAnimNodeTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 96 · prototype

```
void FAnimationSharedData::ToggleAnimNodeTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62197)

<a id="sym-62245"></a>

## FAnimationSharedData::ToggleAnimNotifyTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 97 · prototype

```
void FAnimationSharedData::ToggleAnimNotifyTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62198)

<a id="sym-62246"></a>

## FAnimationSharedData::ToggleMontageTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 98 · prototype

```
void FAnimationSharedData::ToggleMontageTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62199)

<a id="sym-62247"></a>

## FAnimationSharedData::ToggleTransportControls

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationSharedData.h, строка 99 · prototype

```
void FAnimationSharedData::ToggleTransportControls()
```

[Разбор связанной реализации](symbols-0063.md#sym-62200)

<a id="sym-62248"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 35 · function

```
INSIGHTS_IMPLEMENT_RTTI(FAnimationTickRecordsTrack)
```

Границы Ctags · строки 35–54

```
39 Выбор ветви — switch (Type)
41   Ветка ESeriesType::PlaybackTime
42     Возвращает UE::Insights::FormatTimeAuto(Value)
43   Ветка ESeriesType::BlendWeight
44   Ветка ESeriesType::RootMotionWeight
45   Ветка ESeriesType::PlayRate
46   Ветка ESeriesType::BlendSpacePositionX
47   Ветка ESeriesType::BlendSpacePositionY
48   Ветка ESeriesType::BlendSpaceFilteredPositionX
49   Ветка ESeriesType::BlendSpaceFilteredPositionY
50     Возвращает FText::AsNumber(Value).ToString()
53 Возвращает FGraphSeries::FormatValue(Value)
```

<a id="sym-62249"></a>

## MakeSeriesColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 56 · function

```
FLinearColor MakeSeriesColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 56–62

```
58 Объявляет — FRandomStream Stream(InSeed);
59 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
60 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
61 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-62250"></a>

## MakeSeriesColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 64 · function

```
FLinearColor MakeSeriesColor(FTickRecordSeries::ESeriesType InSeed,bool bInLine=false)
```

AST · строки 64–67

```
66 Возвращает MakeSeriesColor((uint32)InSeed, bInLine)
```

<a id="sym-62251"></a>

## FAnimationTickRecordsTrack::FAnimationTickRecordsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 69 · function

```
FAnimationTickRecordsTrack::FAnimationTickRecordsTrack(const FAnimationSharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

AST · строки 69–93

```
70 Инициализирует — : FGameplayGraphTrack(InSharedData.GetGameplaySharedData(), InObjectID, FText::Format(LOCTEXT("AnimationTickRecordsTrackName", "Blend Weights - {0}"), FText::FromString(InName))) , SharedData(InSharedData)
73 Вызывает EnableOptions(ShowLabelsOption)
74 Записывает в Layout значение EGameplayGraphLayout::Stack
76 Ветка препроцессора — #if WITH_EDITOR
77   Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
79   Если (GameplayProvider)
81     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
82     Объявляет — const FObjectInfo* AnimInstanceInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetObjectId());
83     Если (AnimInstanceInfo)
85       Объявляет — const FClassInfo* AnimInstanceClassInfo = GameplayProvider->FindClassInfo(AnimInstanceInfo->ClassId);
86       Если (AnimInstanceClassInfo)
88         Записывает в InstanceClass значение FSoftObjectPath(AnimInstanceClassInfo->PathName)
```

<a id="sym-62252"></a>

## FAnimationTickRecordsTrack::AddAllSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 95 · function

```
void FAnimationTickRecordsTrack::AddAllSeries()
```

AST · строки 95–217

```
97 Операция — struct FSeriesDescription { FText Name; FText Description; FTickRecordSeries::ESeriesType Type; bool bEnabled; }
105 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
106 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
107 Если (GameplayProvider && AnimationProvider)
109   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
110   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
112   Вызывает AnimationProvider->EnumerateTickRecordIds(GetGameplayTrack().GetObjectId(), [this, &GameplayProvider](uint64 InAssetId, int32 InNodeId) { auto CheckExistingSeries = [InAssetId, InNodeId](const TSharedPtr<FGraphSeries>& InSeries) { TSharedPtr<FTickRecordSeries> TickRecordSeries = StaticCastSharedPtr<FTickRecordSeries>(InSeries); return TickRecordSeries->AssetId == InAssetId && TickRecordSeries->NodeId == InNodeId; }; if (!AllSeries.ContainsByPredicate(CheckExistingSeries)) { static const FSeriesDescription SeriesDescriptions[] = { { LOCTEXT("SeriesNameBlendWeight", "Blend Weight"), LOCTEXT("SeriesDescBlendWeight", "The final effective weight that this animation sequence was played at"), FTickRecordSeries::ESeriesType::BlendWeight, true }, { LOCTEXT("SeriesNamePlaybackTime", "Playback Time"), LOCTEXT("SeriesDescPlaybackTime", "The playback time of this animation sequence"), FTickRecordSeries::ESeriesType::PlaybackTime, false }, { LOCTEXT("SeriesNameRootMotionWeight", "Root Motion Weight"), LOCTEXT("SeriesDescRootMotionWeight", "The final effective root motion weight that this animation sequence was played at"), FTickRecordSeries::ESeriesType::RootMotionWeight, false }, { LOCTEXT("SeriesNamePlayRate", "Play Rate"), LOCTEXT("SeriesDescPlayRate", "The play rate/speed of this animation sequence"), FTickRecordSeries::ESeriesType::PlayRate, false }, }; static const FSeriesDescription BlendSpaceSeriesDescriptions[] = { { LOCTEXT("SeriesNameBlendSpacePositionX", "BlendSpace Position X"), LOCTEXT("SeriesDescBlendSpacePositionX", "The X value used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpacePositionX, false }, { LOCTEXT("SeriesNameBlendSpacePositionY", "BlendSpace Position Y"), LOCTEXT("SeriesDescBlendSpacePositionY", "The Y value used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpacePositionY, false }, { LOCTEXT("SeriesNameBlendSpaceFilteredPositionX", "BlendSpace Filtered Position X"), LOCTEXT("SeriesDescBlendSpaceFilteredPositionX", "The X value after filtering used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionX, false }, { LOCTEXT("SeriesNameBlendSpaceFilteredPositionY", "BlendSpace Filtered Position Y"), LOCTEXT("SeriesDescBlendSpaceFilteredPositionY", "The Y value after filtering used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionY, false }, }; const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InAssetId); const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(InAssetId); auto AddSeries = [this, GameplayProvider](const FSeriesDescription& InSeriesDescription, const TCHAR* InAssetName, uint64 InAssetId, int32 InNodeId) { FString Name = FText::Format(LOCTEXT("SeriesNameFormat", "{0} - {1}"), FText::FromString(InAssetName), InSeriesDescription.Name).ToString(); uint32 Hash = GetTypeHash(Name); FLinearColor LineColor = MakeSeriesColor(Hash, true); FLinearColor FillColor = MakeSeriesColor(Hash); TSharedRef<FTickRecordSeries> Series = MakeShared<FTickRecordSeries>(); Series->SetName(Name); Series->SetDescription(InSeriesDescription.Description.ToString()); Series->SetColor(LineColor, LineColor, FillColor); Series->Type = InSeriesDescription.Type; Series->SetVisibility(InSeriesDescription.bEnabled); Series->SetBaselineY(25.0f); Series->SetScaleY(20.0f); Series->EnableAutoZoom(); Series->AssetId = InAssetId; Series->NodeId = InNodeId; AllSeries.Add(Series); }; for (const FSeriesDescription& SeriesDescription : SeriesDescriptions) { AddSeries(SeriesDescription, ObjectInfo.Name, InAssetId, InNodeId); } if (FCString::Stristr(ClassInfo.Name, TEXT("BlendSpace")) != nullptr) { for (const FSeriesDescription& BlendSpaceSeriesDescription : BlendSpaceSeriesDescriptions) { AddSeries(BlendSpaceSeriesDescription, ObjectInfo.Name, InAssetId, InNodeId); } } } })
```

<a id="sym-62253"></a>

## FAnimationTickRecordsTrack::AddAllSeries::__anon74602bc20102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 113 · function

```
FAnimationTickRecordsTrack::AddAllSeries::__anon74602bc20102(uint64 InAssetId, int32 InNodeId)
```

Лямбда AST · строки 113–215

```
112 Захват лямбды — [this, &GameplayProvider]
114 Объявляет — auto CheckExistingSeries = [InAssetId, InNodeId](const TSharedPtr<FGraphSeries>& InSeries) { TSharedPtr<FTickRecordSeries> TickRecordSeries = StaticCastSharedPtr<FTickRecordSeries>(InSeries); return TickRecordSeries->AssetId == InAssetId && TickRecordSeries->NodeId == InNodeId; };
120 Если (!AllSeries.ContainsByPredicate(CheckExistingSeries))
122   Объявляет — static const FSeriesDescription SeriesDescriptions[] = { { LOCTEXT("SeriesNameBlendWeight", "Blend Weight"), LOCTEXT("SeriesDescBlendWeight", "The final effective weight that this animation sequence was played at"), FTickRecordSeries::ESeriesType::BlendWeight, true }, { LOCTEXT("SeriesNamePlaybackTime", "Playback Time"), LOCTEXT("SeriesDescPlaybackTime", "The playback time of this animation sequence"), FTickRecordSeries::ESeriesType::PlaybackTime, false }, { LOCTEXT("SeriesNameRootMotionWeight", "Root Motion Weight"), LOCTEXT("SeriesDescRootMotionWeight", "The final effective root motion weight that this animation sequence was played at"), FTickRecordSeries::ESeriesType::RootMotionWeight, false }, { LOCTEXT("SeriesNamePlayRate", "Play Rate"), LOCTEXT("SeriesDescPlayRate", "The play rate/speed of this animation sequence"), FTickRecordSeries::ESeriesType::PlayRate, false }, };
150   Объявляет — static const FSeriesDescription BlendSpaceSeriesDescriptions[] = { { LOCTEXT("SeriesNameBlendSpacePositionX", "BlendSpace Position X"), LOCTEXT("SeriesDescBlendSpacePositionX", "The X value used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpacePositionX, false }, { LOCTEXT("SeriesNameBlendSpacePositionY", "BlendSpace Position Y"), LOCTEXT("SeriesDescBlendSpacePositionY", "The Y value used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpacePositionY, false }, { LOCTEXT("SeriesNameBlendSpaceFilteredPositionX", "BlendSpace Filtered Position X"), LOCTEXT("SeriesDescBlendSpaceFilteredPositionX", "The X value after filtering used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionX, false }, { LOCTEXT("SeriesNameBlendSpaceFilteredPositionY", "BlendSpace Filtered Position Y"), LOCTEXT("SeriesDescBlendSpaceFilteredPositionY", "The Y value after filtering used to sample this blend space"), FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionY, false }, };
178   Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InAssetId);
179   Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(InAssetId);
181   Объявляет — auto AddSeries = [this, GameplayProvider](const FSeriesDescription& InSeriesDescription, const TCHAR* InAssetName, uint64 InAssetId, int32 InNodeId) { FString Name = FText::Format(LOCTEXT("SeriesNameFormat", "{0} - {1}"), FText::FromString(InAssetName), InSeriesDescription.Name).ToString(); uint32 Hash = GetTypeHash(Name); FLinearColor LineColor = MakeSeriesColor(Hash, true); FLinearColor FillColor = MakeSeriesColor(Hash); TSharedRef<FTickRecordSeries> Series = MakeShared<FTickRecordSeries>(); Series->SetName(Name); Series->SetDescription(InSeriesDescription.Description.ToString()); Series->SetColor(LineColor, LineColor, FillColor); Series->Type = InSeriesDescription.Type; Series->SetVisibility(InSeriesDescription.bEnabled); Series->SetBaselineY(25.0f); Series->SetScaleY(20.0f); Series->EnableAutoZoom(); Series->AssetId = InAssetId; Series->NodeId = InNodeId; AllSeries.Add(Series); };
202   Перебор — for (const FSeriesDescription& SeriesDescription : SeriesDescriptions)
204     Вызывает AddSeries(SeriesDescription, ObjectInfo.Name, InAssetId, InNodeId)
207   Если (FCString::Stristr(ClassInfo.Name, TEXT("BlendSpace")) != nullptr)
209     Перебор — for (const FSeriesDescription& BlendSpaceSeriesDescription : BlendSpaceSeriesDescriptions)
211       Вызывает AddSeries(BlendSpaceSeriesDescription, ObjectInfo.Name, InAssetId, InNodeId)
```

<a id="sym-62254"></a>

## FAnimationTickRecordsTrack::AddAllSeries::__anon74602bc20102::__anon74602bc20202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 115 · function

```
FAnimationTickRecordsTrack::AddAllSeries::__anon74602bc20102::__anon74602bc20202(const TSharedPtr<FGraphSeries>& InSeries)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [InAssetId, InNodeId]
116 Объявляет — TSharedPtr<FTickRecordSeries> TickRecordSeries = StaticCastSharedPtr<FTickRecordSeries>(InSeries);
117 Возвращает TickRecordSeries->AssetId == InAssetId && TickRecordSeries->NodeId == InNodeId
```

<a id="sym-62255"></a>

## FAnimationTickRecordsTrack::AddAllSeries::__anon74602bc20102::__anon74602bc20302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 182 · function

```
FAnimationTickRecordsTrack::AddAllSeries::__anon74602bc20102::__anon74602bc20302(const FSeriesDescription& InSeriesDescription, const TCHAR* InAssetName, uint64 InAssetId, int32 InNodeId)
```

Лямбда AST · строки 182–200

```
181 Захват лямбды — [this, GameplayProvider]
183 Объявляет — FString Name = FText::Format(LOCTEXT("SeriesNameFormat", "{0} - {1}"), FText::FromString(InAssetName), InSeriesDescription.Name).ToString();
184 Объявляет — uint32 Hash = GetTypeHash(Name);
185 Объявляет — FLinearColor LineColor = MakeSeriesColor(Hash, true);
186 Объявляет — FLinearColor FillColor = MakeSeriesColor(Hash);
188 Объявляет — TSharedRef<FTickRecordSeries> Series = MakeShared<FTickRecordSeries>();
189 Вызывает Series->SetName(Name)
190 Вызывает Series->SetDescription(InSeriesDescription.Description.ToString())
191 Вызывает Series->SetColor(LineColor, LineColor, FillColor)
192 Записывает в Series->Type значение InSeriesDescription.Type
193 Вызывает Series->SetVisibility(InSeriesDescription.bEnabled)
194 Вызывает Series->SetBaselineY(25.0f)
195 Вызывает Series->SetScaleY(20.0f)
196 Вызывает Series->EnableAutoZoom()
197 Записывает в Series->AssetId значение InAssetId
198 Записывает в Series->NodeId значение InNodeId
199 Вызывает AllSeries.Add(Series)
```

<a id="sym-62256"></a>

## FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 220 · function

```
bool FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper(FTickRecordSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

AST · строки 220–249

```
222 Объявляет — bool bFoundEvents = false;
224 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
226 Если (AnimationProvider)
228   Записывает в InSeries.CurrentMin значение 0.0
229   Записывает в InSeries.CurrentMax значение 0.0
231   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
232   Вызывает AnimationProvider->ReadTickRecordTimeline(GetGameplayTrack().GetObjectId(), [&bFoundEvents, &InViewport, &InSeries, &Projection](const FAnimationProvider::TickRecordTimeline& InTimeline) { InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [&bFoundEvents, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if (InMessage.AssetId == InSeries.AssetId && InMessage.NodeId == InSeries.NodeId) { const float Value = Invoke(Projection, InMessage); InSeries.CurrentMin = FMath::Min(InSeries.CurrentMin, Value); InSeries.CurrentMax = FMath::Max(InSeries.CurrentMax, Value); bFoundEvents = true; } return TraceServices::EEventEnumerate::Continue; }); })
248 Возвращает bFoundEvents
```

<a id="sym-62257"></a>

## FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper::__anon74602bc20402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 233 · function

```
FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper::__anon74602bc20402(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 233–245

```
232 Захват лямбды — [&bFoundEvents, &InViewport, &InSeries, &Projection]
234 Вызывает InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [&bFoundEvents, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if (InMessage.AssetId == InSeries.AssetId && InMessage.NodeId == InSeries.NodeId) { const float Value = Invoke(Projection, InMessage); InSeries.CurrentMin = FMath::Min(InSeries.CurrentMin, Value); InSeries.CurrentMax = FMath::Max(InSeries.CurrentMax, Value); bFoundEvents = true; } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62258"></a>

## FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper::__anon74602bc20402::__anon74602bc20502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 235 · function

```
FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper::__anon74602bc20402::__anon74602bc20502(double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 235–244

```
234 Захват лямбды — [&bFoundEvents, &InSeries, &Projection]
236 Если (InMessage.AssetId == InSeries.AssetId && InMessage.NodeId == InSeries.NodeId)
238   Объявляет — const float Value = Invoke(Projection, InMessage);
239   Записывает в InSeries.CurrentMin значение FMath::Min(InSeries.CurrentMin, Value)
240   Записывает в InSeries.CurrentMax значение FMath::Max(InSeries.CurrentMax, Value)
241   Записывает в bFoundEvents значение true
243 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62259"></a>

## FAnimationTickRecordsTrack::UpdateSeriesHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 252 · function

```
void FAnimationTickRecordsTrack::UpdateSeriesHelper(FTickRecordSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

AST · строки 252–280

```
254 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
256 Если (AnimationProvider)
258   Объявляет — FGraphTrackBuilder Builder(*this, InSeries, InViewport);
260   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
261   Вызывает AnimationProvider->ReadTickRecordTimeline(GetGameplayTrack().GetObjectId(), [this, &AnimationProvider, &Builder, &InViewport, &InSeries, &Projection](const FAnimationProvider::TickRecordTimeline& InTimeline) { uint16 FrameCounter = 0; uint16 LastFrameWithTickRecord = 0; InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [this, &FrameCounter, &LastFrameWithTickRecord, &Builder, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { FrameCounter = InMessage.FrameCounter; if (InMessage.AssetId == InSeries.AssetId && InMessage.NodeId == InSeries.NodeId) { Builder.AddEvent(InStartTime, InEndTime - InStartTime, Invoke(Projection, InMessage), LastFrameWithTickRecord == FrameCounter - 1); LastFrameWithTickRecord = InMessage.FrameCounter; } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62260"></a>

## FAnimationTickRecordsTrack::UpdateSeriesHelper::__anon74602bc20602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 262 · function

```
FAnimationTickRecordsTrack::UpdateSeriesHelper::__anon74602bc20602(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 262–278

```
261 Захват лямбды — [this, &AnimationProvider, &Builder, &InViewport, &InSeries, &Projection]
263 Объявляет — uint16 FrameCounter = 0;
264 Объявляет — uint16 LastFrameWithTickRecord = 0;
266 Вызывает InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [this, &FrameCounter, &LastFrameWithTickRecord, &Builder, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { FrameCounter = InMessage.FrameCounter; if (InMessage.AssetId == InSeries.AssetId && InMessage.NodeId == InSeries.NodeId) { Builder.AddEvent(InStartTime, InEndTime - InStartTime, Invoke(Projection, InMessage), LastFrameWithTickRecord == FrameCounter - 1); LastFrameWithTickRecord = InMessage.FrameCounter; } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62261"></a>

## FAnimationTickRecordsTrack::UpdateSeriesHelper::__anon74602bc20602::__anon74602bc20702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 267 · function

```
FAnimationTickRecordsTrack::UpdateSeriesHelper::__anon74602bc20602::__anon74602bc20702(double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 267–277

```
266 Захват лямбды — [this, &FrameCounter, &LastFrameWithTickRecord, &Builder, &InSeries, &Projection]
268 Записывает в FrameCounter значение InMessage.FrameCounter
270 Если (InMessage.AssetId == InSeries.AssetId && InMessage.NodeId == InSeries.NodeId)
272   Вызывает Builder.AddEvent(InStartTime, InEndTime - InStartTime, Invoke(Projection, InMessage), LastFrameWithTickRecord == FrameCounter - 1)
274   Записывает в LastFrameWithTickRecord значение InMessage.FrameCounter
276 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62262"></a>

## FAnimationTickRecordsTrack::UpdateSeriesBounds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 282 · function

```
bool FAnimationTickRecordsTrack::UpdateSeriesBounds(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 282–306

```
284 Объявляет — FTickRecordSeries& TickRecordSeries = *static_cast<FTickRecordSeries*>(&InSeries);
285 Выбор ветви — switch (TickRecordSeries.Type)
287   Ветка FTickRecordSeries::ESeriesType::BlendWeight
288     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendWeight)
289   Ветка FTickRecordSeries::ESeriesType::PlaybackTime
290     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::PlaybackTime)
291   Ветка FTickRecordSeries::ESeriesType::RootMotionWeight
292     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::RootMotionWeight)
293   Ветка FTickRecordSeries::ESeriesType::PlayRate
294     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::PlayRate)
295   Ветка FTickRecordSeries::ESeriesType::BlendSpacePositionX
296     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpacePositionX)
297   Ветка FTickRecordSeries::ESeriesType::BlendSpacePositionY
298     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpacePositionY)
299   Ветка FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionX
300     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpaceFilteredPositionX)
301   Ветка FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionY
302     Возвращает UpdateSeriesBoundsHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpaceFilteredPositionY)
305 Возвращает false
```

<a id="sym-62263"></a>

## FAnimationTickRecordsTrack::UpdateSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 308 · function

```
void FAnimationTickRecordsTrack::UpdateSeries(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 308–338

```
310 Объявляет — FTickRecordSeries& TickRecordSeries = *static_cast<FTickRecordSeries*>(&InSeries);
311 Выбор ветви — switch (TickRecordSeries.Type)
313   Ветка FTickRecordSeries::ESeriesType::BlendWeight
314     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendWeight)
315     Выходит из ближайшего цикла или switch — break;
316   Ветка FTickRecordSeries::ESeriesType::PlaybackTime
317     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::PlaybackTime)
318     Выходит из ближайшего цикла или switch — break;
319   Ветка FTickRecordSeries::ESeriesType::RootMotionWeight
320     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::RootMotionWeight)
321     Выходит из ближайшего цикла или switch — break;
322   Ветка FTickRecordSeries::ESeriesType::PlayRate
323     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::PlayRate)
324     Выходит из ближайшего цикла или switch — break;
325   Ветка FTickRecordSeries::ESeriesType::BlendSpacePositionX
326     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpacePositionX)
327     Выходит из ближайшего цикла или switch — break;
328   Ветка FTickRecordSeries::ESeriesType::BlendSpacePositionY
329     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpacePositionY)
330     Выходит из ближайшего цикла или switch — break;
331   Ветка FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionX
332     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpaceFilteredPositionX)
333     Выходит из ближайшего цикла или switch — break;
334   Ветка FTickRecordSeries::ESeriesType::BlendSpaceFilteredPositionY
335     Вызывает UpdateSeriesHelper(TickRecordSeries, InViewport, &FTickRecordMessage::BlendSpaceFilteredPositionY)
336     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-62264"></a>

## FAnimationTickRecordsTrack::PostUpdate

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 340 · function

```
void FAnimationTickRecordsTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 340–352

```
342 Вызывает FGameplayGraphTrack::PostUpdate(Context)
344 Если (Context.GetHoveredEvent().IsValid() && Context.GetHoveredEvent()->Is<FGraphTrackEvent>())
346   Объявляет — TSharedPtr<const FGraphTrackEvent> HoveredEvent = StaticCastSharedPtr<const FGraphTrackEvent>(Context.GetHoveredEvent());
347   Если (HoveredEvent->GetTrack() == SharedThis(this))
349     Записывает в CachedHoveredEvent значение HoveredEvent
```

<a id="sym-62265"></a>

## FAnimationTickRecordsTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 354 · function

```
void FAnimationTickRecordsTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 354–372

```
356 Объявляет — const FGraphTrackEvent& GraphTrackEvent = *static_cast<const FGraphTrackEvent*>(&HoveredTimingEvent);
358 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch);
360 Вызывает FindTickRecordMessage(SearchParameters, [this, &GraphTrackEvent, &Tooltip](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(GetName()); Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString()); Tooltip.AddNameValueTextLine(GraphTrackEvent.GetSeries()->GetName().ToString(), FText::AsNumber(GraphTrackEvent.GetValue()).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-62266"></a>

## FAnimationTickRecordsTrack::InitTooltip::__anon74602bc20802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 361 · function

```
FAnimationTickRecordsTrack::InitTooltip::__anon74602bc20802(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 361–371

```
360 Захват лямбды — [this, &GraphTrackEvent, &Tooltip]
362 Вызывает Tooltip.ResetContent()
364 Вызывает Tooltip.AddTitle(GetName())
366 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString())
367 Вызывает Tooltip.AddNameValueTextLine(GraphTrackEvent.GetSeries()->GetName().ToString(), FText::AsNumber(GraphTrackEvent.GetValue()).ToString())
368 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString())
370 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-62267"></a>

## FAnimationTickRecordsTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 374 · function

```
const TSharedPtr<const ITimingEvent> FAnimationTickRecordsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 374–384

```
376 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
378 Вызывает FindTickRecordMessage(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
383 Возвращает FoundEvent
```

<a id="sym-62268"></a>

## FAnimationTickRecordsTrack::SearchEvent::__anon74602bc20902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 379 · function

```
FAnimationTickRecordsTrack::SearchEvent::__anon74602bc20902(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InFoundMessage)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [this, &FoundEvent]
380 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-62269"></a>

## FAnimationTickRecordsTrack::FindTickRecordMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 386 · function

```
void FAnimationTickRecordsTrack::FindTickRecordMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FTickRecordMessage &)> InFoundPredicate) const
```

AST · строки 386–422

```
388 Вызывает TTimingEventSearch<FTickRecordMessage>::Search( InParameters, [this](TTimingEventSearch<FTickRecordMessage>::FContext& InContext) { const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); AnimationProvider->ReadTickRecordTimeline(GetGameplayTrack().GetObjectId(), [this, &InContext](const FAnimationProvider::TickRecordTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } }, [&InParameters](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InEvent) { // Match the start time exactly here return InFoundStartTime == InParameters.StartTime; }, [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); }, TTimingEventSearch<FTickRecordMessage>::NoMatch)
```

<a id="sym-62270"></a>

## FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 392 · function

```
FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20a02(TTimingEventSearch<FTickRecordMessage>::FContext& InContext)
```

Лямбда AST · строки 392–408

```
391 Захват лямбды — [this]
393 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
395 Если (AnimationProvider)
397   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
399   Вызывает AnimationProvider->ReadTickRecordTimeline(GetGameplayTrack().GetObjectId(), [this, &InContext](const FAnimationProvider::TickRecordTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62271"></a>

## FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20a02::__anon74602bc20b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 400 · function

```
FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20a02::__anon74602bc20b02(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 400–406

```
399 Захват лямбды — [this, &InContext]
401 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62272"></a>

## FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20a02::__anon74602bc20b02::__anon74602bc20c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 402 · function

```
FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20a02::__anon74602bc20b02::__anon74602bc20c02(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 402–405

```
401 Захват лямбды — [&InContext]
403 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
404 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62273"></a>

## FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 411 · function

```
FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20d02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InEvent)
```

Лямбда AST · строки 411–414

```
410 Захват лямбды — [&InParameters]
413 Возвращает InFoundStartTime == InParameters.StartTime
```

<a id="sym-62274"></a>

## FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 417 · function

```
FAnimationTickRecordsTrack::FindTickRecordMessage::__anon74602bc20e02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FTickRecordMessage& InEvent)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [&InFoundPredicate]
418 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-62275"></a>

## FAnimationTickRecordsTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 424 · function

```
void FAnimationTickRecordsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 424–469

```
426 Ветка препроцессора — #if WITH_EDITOR
427   Если (CachedHoveredEvent.IsValid())
429     Объявляет — int32 NodeId = StaticCastSharedRef<const FTickRecordSeries>(CachedHoveredEvent.Pin()->GetSeries())->NodeId;
431     Вызывает MenuBuilder.BeginSection("TrackActions", LOCTEXT("TrackActionsMenuHeader", "Track Actions"))
433     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("FindAssetPlayerNode", "Find Asset Player Node"), LOCTEXT("FindAssetPlayerNode_Tooltip", "Open the animation blueprint that this animation was played from."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, NodeId]() { if(InstanceClass.LoadSynchronous()) { if(UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy)) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint); if(IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true))) { int32 AnimNodeIndex = InstanceClass.Get()->GetAnimNodeProperties().Num() - NodeId - 1; TWeakObjectPtr<const UEdGraphNode>* GraphNode = InstanceClass.Get()->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(AnimNodeIndex); if(GraphNode != nullptr && GraphNode->Get()) { AnimBlueprintEditor->JumpToHyperlink(GraphNode->Get()); } } } } }) ), NAME_None, EUserInterfaceActionType::Button )
464     Вызывает MenuBuilder.EndSection()
468 Вызывает FGameplayGraphTrack::BuildContextMenu(MenuBuilder)
```

<a id="sym-62276"></a>

## FAnimationTickRecordsTrack::BuildContextMenu::__anon74602bc20f02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 440 · function

```
FAnimationTickRecordsTrack::BuildContextMenu::__anon74602bc20f02()
```

Лямбда AST · строки 440–458

```
439 Захват лямбды — [this, NodeId]
441 Если (InstanceClass.LoadSynchronous())
443   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy))
445     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
447     Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
449       Объявляет — int32 AnimNodeIndex = InstanceClass.Get()->GetAnimNodeProperties().Num() - NodeId - 1;
450       Объявляет — TWeakObjectPtr<const UEdGraphNode>* GraphNode = InstanceClass.Get()->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(AnimNodeIndex);
451       Если (GraphNode != nullptr && GraphNode->Get())
453         Вызывает AnimBlueprintEditor->JumpToHyperlink(GraphNode->Get())
```

<a id="sym-62277"></a>

## FAnimationTickRecordsTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 471 · function

```
void FAnimationTickRecordsTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 471–505

```
473 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
474 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
475 Если (GameplayProvider && AnimationProvider)
477   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
478   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
480   Вызывает AnimationProvider->ReadTickRecordTimeline(GetGameplayTrack().GetObjectId(), [&GameplayProvider, &OutVariants, &InFrame](const FAnimationProvider::TickRecordTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [&GameplayProvider, &OutVariants, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InMessage.AssetId); TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(ClassInfo.Name), InMessage.AssetId, InMessage.AssetId)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendWeight", "Blend Weight"), InMessage.BlendWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlaybackTime", "Playback Time"), InMessage.PlaybackTime)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("RootMotionWeight", "Root Motion Weight"), InMessage.RootMotionWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlayRate", "Play Rate"), InMessage.PlayRate)); if(InMessage.bIsBlendSpace) { Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionX", "Blend Space Position X"), InMessage.BlendSpacePositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionY", "Blend Space Position Y"), InMessage.BlendSpacePositionY)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionX", "Blend Space Filtered Position X"), InMessage.BlendSpaceFilteredPositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionY", "Blend Space Filtered Position Y"), InMessage.BlendSpaceFilteredPositionY)); } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62278"></a>

## FAnimationTickRecordsTrack::GetVariantsAtFrame::__anon74602bc21002

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 481 · function

```
FAnimationTickRecordsTrack::GetVariantsAtFrame::__anon74602bc21002(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 481–503

```
480 Захват лямбды — [&GameplayProvider, &OutVariants, &InFrame]
482 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [&GameplayProvider, &OutVariants, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InMessage.AssetId); TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(ClassInfo.Name), InMessage.AssetId, InMessage.AssetId)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendWeight", "Blend Weight"), InMessage.BlendWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlaybackTime", "Playback Time"), InMessage.PlaybackTime)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("RootMotionWeight", "Root Motion Weight"), InMessage.RootMotionWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlayRate", "Play Rate"), InMessage.PlayRate)); if(InMessage.bIsBlendSpace) { Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionX", "Blend Space Position X"), InMessage.BlendSpacePositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionY", "Blend Space Position Y"), InMessage.BlendSpacePositionY)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionX", "Blend Space Filtered Position X"), InMessage.BlendSpaceFilteredPositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionY", "Blend Space Filtered Position Y"), InMessage.BlendSpaceFilteredPositionY)); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62279"></a>

## FAnimationTickRecordsTrack::GetVariantsAtFrame::__anon74602bc21002::__anon74602bc21102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.cpp, строка 483 · function

```
FAnimationTickRecordsTrack::GetVariantsAtFrame::__anon74602bc21002::__anon74602bc21102(double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 483–502

```
482 Захват лямбды — [&GameplayProvider, &OutVariants, &InFrame]
484 Если (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime)
486   Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InMessage.AssetId);
487   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(ClassInfo.Name), InMessage.AssetId, InMessage.AssetId));
489   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendWeight", "Blend Weight"), InMessage.BlendWeight))
490   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlaybackTime", "Playback Time"), InMessage.PlaybackTime))
491   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("RootMotionWeight", "Root Motion Weight"), InMessage.RootMotionWeight))
492   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlayRate", "Play Rate"), InMessage.PlayRate))
493   Если (InMessage.bIsBlendSpace)
495     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionX", "Blend Space Position X"), InMessage.BlendSpacePositionX))
496     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionY", "Blend Space Position Y"), InMessage.BlendSpacePositionY))
497     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionX", "Blend Space Filtered Position X"), InMessage.BlendSpaceFilteredPositionX))
498     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionY", "Blend Space Filtered Position Y"), InMessage.BlendSpaceFilteredPositionY))
501 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62280"></a>

## FTickRecordSeries::FormatValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 33 · prototype

```
FString FTickRecordSeries::FormatValue(double Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62281"></a>

## FAnimationTickRecordsTrack::FAnimationTickRecordsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 50 · prototype

```
FAnimationTickRecordsTrack::FAnimationTickRecordsTrack(const FAnimationSharedData & InSharedData,uint64 InObjectId,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0063.md#sym-62251)

<a id="sym-62282"></a>

## FAnimationTickRecordsTrack::PostUpdate

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 52 · prototype

```
void FAnimationTickRecordsTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62264)

<a id="sym-62283"></a>

## FAnimationTickRecordsTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 53 · prototype

```
void FAnimationTickRecordsTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62265)

<a id="sym-62284"></a>

## FAnimationTickRecordsTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 54 · prototype

```
const TSharedPtr<const ITimingEvent> FAnimationTickRecordsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62267)

<a id="sym-62285"></a>

## FAnimationTickRecordsTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 55 · prototype

```
void FAnimationTickRecordsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0063.md#sym-62275)

<a id="sym-62286"></a>

## FAnimationTickRecordsTrack::UpdateSeriesBounds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 56 · prototype

```
bool FAnimationTickRecordsTrack::UpdateSeriesBounds(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0063.md#sym-62262)

<a id="sym-62287"></a>

## FAnimationTickRecordsTrack::UpdateSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 57 · prototype

```
void FAnimationTickRecordsTrack::UpdateSeries(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0063.md#sym-62263)

<a id="sym-62288"></a>

## FAnimationTickRecordsTrack::AddAllSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 58 · prototype

```
void FAnimationTickRecordsTrack::AddAllSeries()
```

[Разбор связанной реализации](symbols-0063.md#sym-62252)

<a id="sym-62289"></a>

## FAnimationTickRecordsTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 59 · prototype

```
void FAnimationTickRecordsTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62277)

<a id="sym-62290"></a>

## FAnimationTickRecordsTrack::FindTickRecordMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 63 · prototype

```
void FAnimationTickRecordsTrack::FindTickRecordMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FTickRecordMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62269)

Комментарий исходника

```
Helper function used to find a tick record
```

<a id="sym-62291"></a>

## FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 67 · prototype

```
bool FAnimationTickRecordsTrack::UpdateSeriesBoundsHelper(FTickRecordSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

[Разбор связанной реализации](symbols-0063.md#sym-62256)

Комментарий исходника

```
Helper function for series bounds update
```

<a id="sym-62292"></a>

## FAnimationTickRecordsTrack::UpdateSeriesHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/AnimationTickRecordsTrack.h, строка 71 · prototype

```
void FAnimationTickRecordsTrack::UpdateSeriesHelper(FTickRecordSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

[Разбор связанной реализации](symbols-0063.md#sym-62259)

Комментарий исходника

```
Helper function for series update
```

<a id="sym-62293"></a>

## RewindDebugger::FBlendWeightsTrack::FBlendWeightsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 29 · function

```
RewindDebugger::FBlendWeightsTrack::FBlendWeightsTrack(uint64 InObjectId)
```

AST · строки 29–34

```
29 Инициализирует — : ObjectId(InObjectId)
31 Ветка препроцессора — #if WITH_EDITOR
32   Записывает в Icon значение FSlateIconFinder::FindIconForClass(UAnimSequence::StaticClass())
```

<a id="sym-62294"></a>

## RewindDebugger::FBlendWeightsTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 36 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FBlendWeightsTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 36–39

```
38 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62295"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 41 · function

```
bool RewindDebugger::FBlendWeightsTrack::UpdateInternal()
```

AST · строки 41–123

```
43 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlendWeights::UpdateInternal)
44 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
46 Операция — struct TrackId { TrackId() : AssetId(0), NodeId(0) {} TrackId(uint64 InAssetId, uint32 InNodeId) : AssetId(InAssetId), NodeId(InNodeId) { } bool operator ==(const TrackId& Other) const { return AssetId == Other.AssetId && NodeId == Other.NodeId; } uint64 AssetId; uint32 NodeId; }
56 Объявляет — TArray<TrackId> UniqueTrackIds;
58 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
60 Объявляет — bool bChanged = false;
63 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
64 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
65 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
68 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
70 Объявляет — int AnimationCount = 0;
72 Если (AnimationProvider)
74   Вызывает UniqueTrackIds.SetNum(0, EAllowShrinking::No)
77   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
78   Вызывает AnimationProvider->ReadTickRecordTimeline(ObjectId, [&UniqueTrackIds, StartTime, EndTime](const FAnimationProvider::TickRecordTimeline& InTimeline) { // this isn't very efficient, and it gets called every frame. will need optimizing InTimeline.EnumerateEvents(StartTime, EndTime, [&UniqueTrackIds, StartTime, EndTime](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { UniqueTrackIds.AddUnique(TrackId(InMessage.AssetId, InMessage.NodeId)); } return TraceServices::EEventEnumerate::Continue; }); })
92   Вызывает UniqueTrackIds.StableSort([](const TrackId &A, const TrackId &B) { if (A.NodeId == B.NodeId) { return A.AssetId > B.AssetId; } return A.NodeId > B.NodeId; })
101   Записывает в AnimationCount значение UniqueTrackIds.Num()
103   Если (Children.Num()!=AnimationCount)
104     Записывает в bChanged значение true
106   Вызывает Children.SetNum(AnimationCount)
107   Цикл — for(int i = 0; i < AnimationCount; i++)
109     Если (!Children[i].IsValid() || Children[i].Get()->GetAssetId() != UniqueTrackIds[i].AssetId)
111       Записывает в Children[i] значение MakeShared<FBlendWeightTrack>(ObjectId, UniqueTrackIds[i].AssetId, UniqueTrackIds[i].NodeId)
112       Записывает в bChanged значение true
115     Если (Children[i]->Update())
117       Записывает в bChanged значение true
122 Возвращает bChanged
```

<a id="sym-62296"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal::TrackId::TrackId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 48 · function

```
RewindDebugger::FBlendWeightsTrack::UpdateInternal::TrackId::TrackId()
```

AST · строки 48–48

```
48 Инициализирует — : AssetId(0), NodeId(0)
48 Пустое тело функции.
```

<a id="sym-62297"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal::TrackId::TrackId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 49 · function

```
RewindDebugger::FBlendWeightsTrack::UpdateInternal::TrackId::TrackId(uint64 InAssetId,uint32 InNodeId)
```

AST · строки 49–49

```
49 Инициализирует — : AssetId(InAssetId), NodeId(InNodeId)
49 Пустое тело функции.
```

<a id="sym-62298"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal::TrackId::operator ==

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 50 · function

```
bool RewindDebugger::FBlendWeightsTrack::UpdateInternal::TrackId::operator ==(const TrackId & Other) const
```

AST · строки 50–50

```
50 Возвращает AssetId == Other.AssetId && NodeId == Other.NodeId
```

<a id="sym-62299"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal::__anon3f79d1050102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 79 · function

```
RewindDebugger::FBlendWeightsTrack::UpdateInternal::__anon3f79d1050102(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 79–89

```
78 Захват лямбды — [&UniqueTrackIds, StartTime, EndTime]
81 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [&UniqueTrackIds, StartTime, EndTime](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { UniqueTrackIds.AddUnique(TrackId(InMessage.AssetId, InMessage.NodeId)); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62300"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal::__anon3f79d1050102::__anon3f79d1050202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 82 · function

```
RewindDebugger::FBlendWeightsTrack::UpdateInternal::__anon3f79d1050102::__anon3f79d1050202(double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — [&UniqueTrackIds, StartTime, EndTime]
83 Если (InEndTime > StartTime && InStartTime < EndTime)
85   Вызывает UniqueTrackIds.AddUnique(TrackId(InMessage.AssetId, InMessage.NodeId))
87 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62301"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal::__anon3f79d1050302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 93 · function

```
RewindDebugger::FBlendWeightsTrack::UpdateInternal::__anon3f79d1050302(const TrackId &A, const TrackId &B)
```

Лямбда AST · строки 93–99

```
92 Захват лямбды — []
94 Если (A.NodeId == B.NodeId)
96   Возвращает A.AssetId > B.AssetId
98 Возвращает A.NodeId > B.NodeId
```

<a id="sym-62302"></a>

## RewindDebugger::FBlendWeightsTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 125 · function

```
TSharedPtr<SWidget> RewindDebugger::FBlendWeightsTrack::GetDetailsViewInternal()
```

AST · строки 125–130

```
127 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
128 Возвращает SNew(SBlendWeightsView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); })
```

<a id="sym-62303"></a>

## RewindDebugger::FBlendWeightsTrack::GetDetailsViewInternal::__anon3f79d1050402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 129 · function

```
RewindDebugger::FBlendWeightsTrack::GetDetailsViewInternal::__anon3f79d1050402
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [RewindDebugger]
129 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62304"></a>

## RewindDebugger::FBlendWeightTrack::FBlendWeightTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 133 · function

```
RewindDebugger::FBlendWeightTrack::FBlendWeightTrack(uint64 InObjectId,uint64 InAssetId,uint32 InNodeId,FBlendWeightTrack::ECurveType InCurveType)
```

AST · строки 133–140

```
133 Инициализирует — : AssetId(InAssetId) , NodeId(InNodeId) , CurveType(InCurveType) , ObjectId(InObjectId)
139 Вызывает SetIsExpanded(false)
```

<a id="sym-62305"></a>

## RewindDebugger::FBlendWeightTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 142 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FBlendWeightTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 142–145

```
144 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62306"></a>

## RewindDebugger::FBlendWeightTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 147 · function

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FBlendWeightTrack::GetCurveData() const
```

AST · строки 147–157

```
149 Если (!CurveData.IsValid())
151   Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
154 Операция — CurvesUpdateRequested++
156 Возвращает CurveData
```

<a id="sym-62307"></a>

## RewindDebugger::FBlendWeightTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 159 · function

```
bool RewindDebugger::FBlendWeightTrack::UpdateInternal()
```

AST · строки 159–280

```
161 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
164 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
165 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
166 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
168 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
169 Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
170 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
172 Объявляет — int AnimationCount = 0;
174 Если (CurvesUpdateRequested > 10 && GameplayProvider && AnimationProvider)
176   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlendWeightTrack::UpdateCurvePointsInternal)
177   Объявляет — auto& CurvePoints = CurveData->Points;
178   Вызывает CurvePoints.SetNum(0,EAllowShrinking::No)
180   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
181   Вызывает AnimationProvider->ReadTickRecordTimeline(ObjectId, [AnalysisSession, StartTime, EndTime, &CurvePoints, this](const FAnimationProvider::TickRecordTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [&CurvePoints, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if (InMessage.AssetId == AssetId && InMessage.NodeId == NodeId) { float Weight = 0; switch (CurveType) { case ECurveType::BlendWeight: Weight = InMessage.BlendWeight; break; case ECurveType::PlaybackTime: Weight = InMessage.PlaybackTime; break; case ECurveType::RootMotionWeight: Weight = InMessage.RootMotionWeight; break; case ECurveType::PlayRate: Weight = InMessage.PlayRate; break; case ECurveType::BlendSpacePositionX: Weight = InMessage.BlendSpacePositionX; break; case ECurveType::BlendSpacePositionY: Weight = InMessage.BlendSpacePositionY; break; case ECurveType::BlendSpaceFilteredPositionX: Weight = InMessage.BlendSpaceFilteredPositionX; break; case ECurveType::BlendSpaceFilteredPositionY: Weight = InMessage.BlendSpaceFilteredPositionY; break; } CurvePoints.Add({ InMessage.RecordingTime, Weight }); } return TraceServices::EEventEnumerate::Continue; }); })
207   Записывает в CurvesUpdateRequested значение 0
212 Объявляет — bool bChanged = false;
214 Если (CurveType == ECurveType::BlendWeight)
217   Если (CurveName.IsEmpty() && GameplayProvider)
219     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
220     Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(AssetId))
222       Записывает в CurveName значение FText::FromString(ObjectInfo->Name)
223       Записывает в bChanged значение true
224       Объявляет — bool bIsBlendSpace = false;
226       Если (const UStruct* FoundType = GameplayProvider->FindType(ObjectInfo->ClassId))
228         Записывает в Icon значение FSlateIconFinder::FindIconForClass(FoundType)
229         Ветка препроцессора — #if WITH_EDITOR
230           Если (FoundType->IsChildOf(UBlendSpace::StaticClass()))
232             Записывает в bIsBlendSpace значение true
238       Если (Children.Num() == 0)
240         Объявляет — int MaxCurve = static_cast<int>(bIsBlendSpace ? ECurveType::BlendSpaceFilteredPositionY : ECurveType::PlayRate);
241         Цикл — for (int i = static_cast<int>(ECurveType::BlendWeight) + 1; i <= MaxCurve; i++)
243           Вызывает Children.Add(MakeShared<FBlendWeightTrack>(ObjectId, AssetId, NodeId, static_cast<ECurveType>(i)))
250 Иначе
254   Если (CurveName.IsEmpty())
256     Выбор ветви — switch (CurveType)
258       Ветка ECurveType::BlendWeight
258         Выходит из ближайшего цикла или switch — break;
259       Ветка ECurveType::PlaybackTime
259         Записывает в CurveName значение LOCTEXT("PlaybackTime", "Playback Time")
259         Выходит из ближайшего цикла или switch — break;
260       Ветка ECurveType::RootMotionWeight
260         Записывает в CurveName значение LOCTEXT("RootMotionWeight", "Root Motion Weight")
260         Выходит из ближайшего цикла или switch — break;
261       Ветка ECurveType::PlayRate
261         Записывает в CurveName значение LOCTEXT("PlaybackRate", "Playback Rate")
261         Выходит из ближайшего цикла или switch — break;
262       Ветка ECurveType::BlendSpacePositionX
262         Записывает в CurveName значение LOCTEXT("BlendSpaceX", "X")
262         Выходит из ближайшего цикла или switch — break;
263       Ветка ECurveType::BlendSpacePositionY
263         Записывает в CurveName значение LOCTEXT("BlendSpaceY", "Y")
263         Выходит из ближайшего цикла или switch — break;
264       Ветка ECurveType::BlendSpaceFilteredPositionX
264         Записывает в CurveName значение LOCTEXT("BlendSpaceXF", "X (Filtered)")
264         Выходит из ближайшего цикла или switch — break;
265       Ветка ECurveType::BlendSpaceFilteredPositionY
265         Записывает в CurveName значение LOCTEXT("BlendSpaceYF", "Y (Filtered)")
265         Выходит из ближайшего цикла или switch — break;
268     Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.Curves.Icon", "AnimGraph.Attribute.Curves.Icon")
270     Записывает в bChanged значение true
274 Перебор — for (auto& Child : Children)
276   Обновляет bChanged операцией |= с Child->Update()
279 Возвращает bChanged
```

<a id="sym-62308"></a>

## RewindDebugger::FBlendWeightTrack::UpdateInternal::__anon3f79d1050502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 182 · function

```
RewindDebugger::FBlendWeightTrack::UpdateInternal::__anon3f79d1050502(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 182–205

```
181 Захват лямбды — [AnalysisSession, StartTime, EndTime, &CurvePoints, this]
183 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [&CurvePoints, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if (InMessage.AssetId == AssetId && InMessage.NodeId == NodeId) { float Weight = 0; switch (CurveType) { case ECurveType::BlendWeight: Weight = InMessage.BlendWeight; break; case ECurveType::PlaybackTime: Weight = InMessage.PlaybackTime; break; case ECurveType::RootMotionWeight: Weight = InMessage.RootMotionWeight; break; case ECurveType::PlayRate: Weight = InMessage.PlayRate; break; case ECurveType::BlendSpacePositionX: Weight = InMessage.BlendSpacePositionX; break; case ECurveType::BlendSpacePositionY: Weight = InMessage.BlendSpacePositionY; break; case ECurveType::BlendSpaceFilteredPositionX: Weight = InMessage.BlendSpaceFilteredPositionX; break; case ECurveType::BlendSpaceFilteredPositionY: Weight = InMessage.BlendSpaceFilteredPositionY; break; } CurvePoints.Add({ InMessage.RecordingTime, Weight }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62309"></a>

## RewindDebugger::FBlendWeightTrack::UpdateInternal::__anon3f79d1050502::__anon3f79d1050602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 184 · function

```
RewindDebugger::FBlendWeightTrack::UpdateInternal::__anon3f79d1050502::__anon3f79d1050602(double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 184–204

```
183 Захват лямбды — [&CurvePoints, AnalysisSession, this]
185 Если (InMessage.AssetId == AssetId && InMessage.NodeId == NodeId)
187   Объявляет — float Weight = 0;
188   Выбор ветви — switch (CurveType)
190     Ветка ECurveType::BlendWeight
190       Записывает в Weight значение InMessage.BlendWeight
190       Выходит из ближайшего цикла или switch — break;
191     Ветка ECurveType::PlaybackTime
191       Записывает в Weight значение InMessage.PlaybackTime
191       Выходит из ближайшего цикла или switch — break;
192     Ветка ECurveType::RootMotionWeight
192       Записывает в Weight значение InMessage.RootMotionWeight
192       Выходит из ближайшего цикла или switch — break;
193     Ветка ECurveType::PlayRate
193       Записывает в Weight значение InMessage.PlayRate
193       Выходит из ближайшего цикла или switch — break;
194     Ветка ECurveType::BlendSpacePositionX
194       Записывает в Weight значение InMessage.BlendSpacePositionX
194       Выходит из ближайшего цикла или switch — break;
195     Ветка ECurveType::BlendSpacePositionY
195       Записывает в Weight значение InMessage.BlendSpacePositionY
195       Выходит из ближайшего цикла или switch — break;
196     Ветка ECurveType::BlendSpaceFilteredPositionX
196       Записывает в Weight значение InMessage.BlendSpaceFilteredPositionX
196       Выходит из ближайшего цикла или switch — break;
197     Ветка ECurveType::BlendSpaceFilteredPositionY
197       Записывает в Weight значение InMessage.BlendSpaceFilteredPositionY
197       Выходит из ближайшего цикла или switch — break;
200   Вызывает CurvePoints.Add({ InMessage.RecordingTime, Weight })
203 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62310"></a>

## RewindDebugger::MakeBlendWeightCurveColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 282 · function

```
FLinearColor RewindDebugger::MakeBlendWeightCurveColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 282–288

```
284 Объявляет — FRandomStream Stream(InSeed);
285 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
286 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
287 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-62311"></a>

## RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 290 · function

```
TSharedPtr<SWidget> RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal()
```

AST · строки 290–327

```
292 Объявляет — FLinearColor FillColor;
293 Объявляет — FLinearColor CurveColor;
294 Объявляет — FLinearColor SelectedColor;
296 Выбор ветви — switch(CurveType)
298   Ветка ECurveType::BlendWeight
299     Записывает в FillColor значение MakeBlendWeightCurveColor(CityHash32(reinterpret_cast<char*>(&AssetId), 8))
300     Записывает в FillColor.A значение 0.5f
301     Записывает в CurveColor значение FillColor
302     Обновляет CurveColor.R операцией *= с 0.5
303     Обновляет CurveColor.G операцией *= с 0.5
304     Обновляет CurveColor.B операцией *= с 0.5
305     Записывает в SelectedColor значение CurveColor
306     Выходит из ближайшего цикла или switch — break;
307   Ветка default
308     Записывает в CurveColor значение FLinearColor::MakeFromHSV8(100, 50, 65)
309     Записывает в SelectedColor значение FLinearColor::MakeFromHSV8(100, 50, 130)
310     Выходит из ближайшего цикла или switch — break;
313 Объявляет — TSharedPtr<SCurveTimelineView> CurveTimelineView = SNew(SCurveTimelineView) .TrackName(GetDisplayNameInternal()) .FillColor(FillColor) .CurveColor_Lambda([CurveColor, SelectedColor, this]() { return GetIsSelected() ? SelectedColor : CurveColor; }) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(CurveType == ECurveType::BlendWeight) .CurveData_Raw(this, &FBlendWeightTrack::GetCurveData);
321 Если (CurveType == ECurveType::BlendWeight)
323   Вызывает CurveTimelineView->SetFixedRange(0, 1)
326 Возвращает CurveTimelineView
```

<a id="sym-62312"></a>

## RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal::__anon3f79d1050702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 316 · function

```
RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal::__anon3f79d1050702()
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [CurveColor, SelectedColor, this]
316 Возвращает GetIsSelected() ? SelectedColor : CurveColor
```

<a id="sym-62313"></a>

## RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal::__anon3f79d1050802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 317 · function

```
RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal::__anon3f79d1050802()
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — []
317 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62314"></a>

## RewindDebugger::FBlendWeightTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 329 · function

```
TSharedPtr<SWidget> RewindDebugger::FBlendWeightTrack::GetDetailsViewInternal()
```

AST · строки 329–336

```
331 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
332 Объявляет — TSharedPtr<SBlendWeightsView> BlendWeightsView = SNew(SBlendWeightsView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
334 Вызывает BlendWeightsView->SetAssetFilter(AssetId,NodeId)
335 Возвращает BlendWeightsView
```

<a id="sym-62315"></a>

## RewindDebugger::FBlendWeightTrack::GetDetailsViewInternal::__anon3f79d1050902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 333 · function

```
RewindDebugger::FBlendWeightTrack::GetDetailsViewInternal::__anon3f79d1050902
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [RewindDebugger]
333 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62316"></a>

## RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 338 · function

```
bool RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal()
```

AST · строки 338–443

```
340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlendWeightsTrack::UpdateInternal)
341 Ветка препроцессора — #if WITH_EDITOR
342   Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
343   Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
345     Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
346     Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
348     Если (!GameplayProvider || !AnimationProvider)
350       Возвращает false
353     Объявляет — bool bMessageFound = false;
354     Объявляет — float PlaybackTime = 0;
355     Объявляет — float BlendSpaceX = 0;
356     Объявляет — float BlendSpaceY = 0;
358     Объявляет — FString AssetPathName;
360     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
361     Объявляет — const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(GetAssetId());
362     Записывает в AssetPathName значение AssetInfo.PathName
365     Объявляет — const float CurrentTraceTime = IRewindDebugger::Instance()->CurrentTraceTime();
367     Объявляет — bool bFrameFound;
368     Объявляет — TraceServices::FFrame Frame;
370     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
371     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
372     Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentTraceTime, Frame)
375     Если (bFrameFound)
377       Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
378       Вызывает AnimationProvider->ReadTickRecordTimeline(ObjectId, [this, &bMessageFound, &PlaybackTime, &BlendSpaceX, &BlendSpaceY, &Frame](const FAnimationProvider::TickRecordTimeline& InTimeline) { InTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [this, &bMessageFound, &PlaybackTime, &BlendSpaceX, &BlendSpaceY, &Frame](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if(InStartTime >= Frame.StartTime && InEndTime <= Frame.EndTime) { if (InMessage.NodeId == NodeId && InMessage.AssetId == AssetId) { bMessageFound = true; PlaybackTime = InMessage.PlaybackTime; BlendSpaceX = InMessage.BlendSpacePositionX; BlendSpaceY = InMessage.BlendSpacePositionY; return TraceServices::EEventEnumerate::Stop; } } return TraceServices::EEventEnumerate::Continue; }); })
398     Объявляет — UObject* Asset = nullptr;
399     Объявляет — FString PackagePathString = FPackageName::ObjectPathToPackageName(AssetPathName);
401     Объявляет — UPackage* Package = LoadPackage(NULL, ToCStr(PackagePathString), LOAD_NoRedirects);
402     Если (Package)
404       Вызывает Package->FullyLoad()
406       Объявляет — FString AssetName = FPaths::GetBaseFilename(AssetPathName);
407       Записывает в Asset значение FindObject<UObject>(Package, *AssetName)
409     Иначе
412       Записывает в Asset значение FindObject<UObject>(nullptr, *AssetPathName)
415     Если (Asset != nullptr)
417       Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
419         Вызывает AssetEditorSS->OpenEditorForAsset(Asset)
421         Если (bMessageFound)
424           Если (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Asset, true))
426             Если (Editor->GetEditorName()=="AnimationEditor")
428               Объявляет — IAnimationEditor* AnimationEditor = static_cast<IAnimationEditor*>(Editor);
429               Объявляет — UDebugSkelMeshComponent* PreviewComponent = AnimationEditor->GetPersonaToolkit()->GetPreviewMeshComponent();
430               Вызывает PreviewComponent->PreviewInstance->SetPosition(PlaybackTime)
431               Вызывает PreviewComponent->PreviewInstance->SetPlaying(false)
432               Вызывает PreviewComponent->PreviewInstance->SetBlendSpacePosition(FVector(BlendSpaceX, BlendSpaceY, 0.0f))
439     Возвращает true
442 Возвращает false
```

<a id="sym-62317"></a>

## RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal::__anon3f79d1050a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 379 · function

```
RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal::__anon3f79d1050a02(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 379–395

```
378 Захват лямбды — [this, &bMessageFound, &PlaybackTime, &BlendSpaceX, &BlendSpaceY, &Frame]
380 Вызывает InTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [this, &bMessageFound, &PlaybackTime, &BlendSpaceX, &BlendSpaceY, &Frame](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if(InStartTime >= Frame.StartTime && InEndTime <= Frame.EndTime) { if (InMessage.NodeId == NodeId && InMessage.AssetId == AssetId) { bMessageFound = true; PlaybackTime = InMessage.PlaybackTime; BlendSpaceX = InMessage.BlendSpacePositionX; BlendSpaceY = InMessage.BlendSpacePositionY; return TraceServices::EEventEnumerate::Stop; } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62318"></a>

## RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal::__anon3f79d1050a02::__anon3f79d1050b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 381 · function

```
RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal::__anon3f79d1050a02::__anon3f79d1050b02(double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 381–394

```
380 Захват лямбды — [this, &bMessageFound, &PlaybackTime, &BlendSpaceX, &BlendSpaceY, &Frame]
382 Если (InStartTime >= Frame.StartTime && InEndTime <= Frame.EndTime)
384   Если (InMessage.NodeId == NodeId && InMessage.AssetId == AssetId)
386     Записывает в bMessageFound значение true
387     Записывает в PlaybackTime значение InMessage.PlaybackTime
388     Записывает в BlendSpaceX значение InMessage.BlendSpacePositionX
389     Записывает в BlendSpaceY значение InMessage.BlendSpacePositionY
390     Возвращает TraceServices::EEventEnumerate::Stop
393 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62319"></a>

## RewindDebugger::FBlendWeightsTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 446 · function

```
FName RewindDebugger::FBlendWeightsTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 446–449

```
448 Возвращает UAnimInstance::StaticClass()->GetFName()
```

<a id="sym-62320"></a>

## RewindDebugger::FBlendWeightsTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 453 · function

```
FName RewindDebugger::FBlendWeightsTrackCreator::GetNameInternal() const
```

AST · строки 453–456

```
455 Возвращает BlendWeightsName
```

<a id="sym-62321"></a>

## RewindDebugger::FBlendWeightsTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 458 · function

```
void RewindDebugger::FBlendWeightsTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 458–461

```
460 Вызывает Types.Add({BlendWeightsName, LOCTEXT("Blend Weights", "Blend Weights")})
```

<a id="sym-62322"></a>

## RewindDebugger::FBlendWeightsTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 463 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::FBlendWeightsTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 463–466

```
465 Возвращает MakeShared<RewindDebugger::FBlendWeightsTrack>(InObjectId.GetMainId())
```

<a id="sym-62323"></a>

## RewindDebugger::FBlendWeightsTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 468 · function

```
bool RewindDebugger::FBlendWeightsTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 468–483

```
470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlendWeightsTrack::HasDebugInfoInternal)
471 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
472 Объявляет — bool bHasData = false;
473 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
475   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
476   Вызывает AnimationProvider->ReadTickRecordTimeline(InObjectId.GetMainId(), [&bHasData](const FAnimationProvider::TickRecordTimeline& InGraphTimeline) { bHasData = true; })
482 Возвращает bHasData
```

<a id="sym-62324"></a>

## RewindDebugger::FBlendWeightsTrackCreator::HasDebugInfoInternal::__anon3f79d1050c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.cpp, строка 477 · function

```
RewindDebugger::FBlendWeightsTrackCreator::HasDebugInfoInternal::__anon3f79d1050c02(const FAnimationProvider::TickRecordTimeline& InGraphTimeline)
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [&bHasData]
478 Записывает в bHasData значение true
```

<a id="sym-62325"></a>

## RewindDebugger::FBlendWeightTrack::FBlendWeightTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 29 · prototype

```
RewindDebugger::FBlendWeightTrack::FBlendWeightTrack(uint64 InObjectId,uint64 AssetId,uint32 NodeId,ECurveType CurveType=ECurveType::BlendWeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-62326"></a>

## RewindDebugger::FBlendWeightTrack::GetNodeId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 31 · function

```
uint32 RewindDebugger::FBlendWeightTrack::GetNodeId() const
```

AST · строки 31–31

```
31 Возвращает NodeId
```

<a id="sym-62327"></a>

## RewindDebugger::FBlendWeightTrack::GetAssetId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 32 · function

```
uint64 RewindDebugger::FBlendWeightTrack::GetAssetId() const
```

AST · строки 32–32

```
32 Возвращает AssetId
```

<a id="sym-62328"></a>

## RewindDebugger::FBlendWeightTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 35 · prototype

```
bool RewindDebugger::FBlendWeightTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62307)

<a id="sym-62329"></a>

## RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 36 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FBlendWeightTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62311)

<a id="sym-62330"></a>

## RewindDebugger::FBlendWeightTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 37 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FBlendWeightTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62314)

<a id="sym-62331"></a>

## RewindDebugger::FBlendWeightTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 38 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FBlendWeightTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62305)

<a id="sym-62332"></a>

## RewindDebugger::FBlendWeightTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 40 · function

```
FSlateIcon RewindDebugger::FBlendWeightTrack::GetIconInternal()
```

AST · строки 40–40

```
40 Возвращает Icon
```

<a id="sym-62333"></a>

## RewindDebugger::FBlendWeightTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 41 · function

```
FName RewindDebugger::FBlendWeightTrack::GetNameInternal() const
```

AST · строки 41–41

```
41 Возвращает "BlendWeight"
```

<a id="sym-62334"></a>

## RewindDebugger::FBlendWeightTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 42 · function

```
FText RewindDebugger::FBlendWeightTrack::GetDisplayNameInternal() const
```

AST · строки 42–42

```
42 Возвращает CurveName
```

<a id="sym-62335"></a>

## RewindDebugger::FBlendWeightTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 43 · function

```
uint64 RewindDebugger::FBlendWeightTrack::GetObjectIdInternal() const
```

AST · строки 43–43

```
43 Возвращает ObjectId
```

<a id="sym-62336"></a>

## RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 44 · prototype

```
bool RewindDebugger::FBlendWeightTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62316)

<a id="sym-62337"></a>

## RewindDebugger::FBlendWeightTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 46 · prototype

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FBlendWeightTrack::GetCurveData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62306)

<a id="sym-62338"></a>

## RewindDebugger::FBlendWeightsTrack::FBlendWeightsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 66 · prototype

```
RewindDebugger::FBlendWeightsTrack::FBlendWeightsTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62293)

<a id="sym-62339"></a>

## RewindDebugger::FBlendWeightsTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 69 · prototype

```
bool RewindDebugger::FBlendWeightsTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62295)

<a id="sym-62340"></a>

## RewindDebugger::FBlendWeightsTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 70 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FBlendWeightsTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62302)

<a id="sym-62341"></a>

## RewindDebugger::FBlendWeightsTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 71 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FBlendWeightsTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62294)

<a id="sym-62342"></a>

## RewindDebugger::FBlendWeightsTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 73 · function

```
FName RewindDebugger::FBlendWeightsTrack::GetNameInternal() const
```

AST · строки 73–73

```
73 Возвращает "BlendWeights"
```

<a id="sym-62343"></a>

## RewindDebugger::FBlendWeightsTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 74 · function

```
FText RewindDebugger::FBlendWeightsTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "Blend Weights Track Name", "Blend Weights". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает NSLOCTEXT("RewindDebugger", "Blend Weights Track Name", "Blend Weights")
```

<a id="sym-62344"></a>

## RewindDebugger::FBlendWeightsTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 75 · function

```
uint64 RewindDebugger::FBlendWeightsTrack::GetObjectIdInternal() const
```

AST · строки 75–75

```
75 Возвращает ObjectId
```

<a id="sym-62345"></a>

## RewindDebugger::FBlendWeightsTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 77 · function

```
FSlateIcon RewindDebugger::FBlendWeightsTrack::GetIconInternal()
```

AST · строки 77–77

```
77 Возвращает Icon
```

<a id="sym-62346"></a>

## RewindDebugger::FBlendWeightsTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 88 · prototype

```
FName RewindDebugger::FBlendWeightsTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62319)

<a id="sym-62347"></a>

## RewindDebugger::FBlendWeightsTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 89 · prototype

```
FName RewindDebugger::FBlendWeightsTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62320)

<a id="sym-62348"></a>

## RewindDebugger::FBlendWeightsTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 90 · prototype

```
void RewindDebugger::FBlendWeightsTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62321)

<a id="sym-62349"></a>

## RewindDebugger::FBlendWeightsTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 91 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FBlendWeightsTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62350"></a>

## RewindDebugger::FBlendWeightsTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BlendWeightsTrack.h, строка 92 · prototype

```
bool RewindDebugger::FBlendWeightsTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62323)

<a id="sym-62351"></a>

## RewindDebugger::FBoolPropertyTrack::FBoolPropertyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.cpp, строка 15 · function

```
RewindDebugger::FBoolPropertyTrack::FBoolPropertyTrack(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

AST · строки 15–18

```
15 Инициализирует — : FPropertyTrack(InObjectId, InObjectProperty, InParentTrack)
17 Записывает в EnabledSegments значение MakeShared<SSegmentedTimelineView::FSegmentData>()
```

<a id="sym-62352"></a>

## RewindDebugger::FBoolPropertyTrack::CanBeCreated

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.cpp, строка 20 · function

```
bool RewindDebugger::FBoolPropertyTrack::CanBeCreated(const FObjectPropertyInfo & InObjectProperty)
```

AST с фрагментами · строки 20–35

```
22 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
23 Вызывает check(RewindDebugger)
25 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
27   Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
29     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
30     Возвращает FObjectPropertyHelpers::IsBoolProperty(InObjectProperty.Property.Value, GameplayProvider->GetPropertyName(InObjectProperty.Property.TypeStringId))
34 Возвращает false
```

<a id="sym-62353"></a>

## RewindDebugger::FBoolPropertyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.cpp, строка 37 · function

```
bool RewindDebugger::FBoolPropertyTrack::UpdateInternal()
```

AST с фрагментами · строки 37–85

```
39 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
40 Фрагмент с неоднозначным синтаксисом — check(RewindDebugger) // Convert time range to from rewind debugger times to profiler times const
43 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
44 Объявляет — const double StartTime = TraceTimeRange.GetLowerBoundValue();
45 Объявляет — const double EndTime = TraceTimeRange.GetUpperBoundValue();
48 Объявляет — TArray<TRange<double>> & Segments = EnabledSegments->Segments;
49 Вызывает Segments.SetNum(0, EAllowShrinking::No)
51 Объявляет — bool bPrevValue = false;
52 Объявляет — double SegmentStartTime = 0.0;
53 Объявляет — double PrevTime = 0.0f;
55 Вызывает ReadObjectPropertyValueOverTime(StartTime, EndTime, [&Segments, &SegmentStartTime, &bPrevValue, &PrevTime](const FObjectPropertyValue& InValue, uint32 InValueIndex, const FObjectPropertiesMessage& InMessage, const IGameplayProvider::ObjectPropertiesTimeline & InTimeline , double InStart, double InEndTime) { PrevTime = InMessage.ElapsedTime; const bool CurrentValue = FString(InValue.Value).ToBool(); // From false to true (Start) if (!bPrevValue && CurrentValue) { SegmentStartTime = InMessage.ElapsedTime; bPrevValue = true; } // From true to false (End) else if (bPrevValue && !CurrentValue) { bPrevValue = false; Segments.Add(TRange<double>(SegmentStartTime, InMessage.ElapsedTime)); } })
78 Если (bPrevValue)
80   Вызывает Segments.Add(TRange<double>(SegmentStartTime, PrevTime))
84 Возвращает FPropertyTrack::UpdateInternal()
```

<a id="sym-62354"></a>

## RewindDebugger::FBoolPropertyTrack::UpdateInternal::__anone36f43960102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.cpp, строка 56 · function

```
RewindDebugger::FBoolPropertyTrack::UpdateInternal::__anone36f43960102(const FObjectPropertyValue& InValue, uint32 InValueIndex, const FObjectPropertiesMessage& InMessage, const IGameplayProvider::ObjectPropertiesTimeline & InTimeline , double InStart, double InEndTime)
```

Лямбда AST · строки 56–75

```
55 Захват лямбды — [&Segments, &SegmentStartTime, &bPrevValue, &PrevTime]
57 Записывает в PrevTime значение InMessage.ElapsedTime
59 Объявляет — const bool CurrentValue = FString(InValue.Value).ToBool();
62 Если (!bPrevValue && CurrentValue)
64   Записывает в SegmentStartTime значение InMessage.ElapsedTime
65   Записывает в bPrevValue значение true
69 Иначе
69   Если (bPrevValue && !CurrentValue)
71     Записывает в bPrevValue значение false
73     Вызывает Segments.Add(TRange<double>(SegmentStartTime, InMessage.ElapsedTime))
```

<a id="sym-62355"></a>

## RewindDebugger::FBoolPropertyTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.cpp, строка 87 · function

```
TSharedPtr<SWidget> RewindDebugger::FBoolPropertyTrack::GetTimelineViewInternal()
```

AST · строки 87–95

```
89 Объявляет — const auto TimelineView = SNew(SSegmentedTimelineView) .FillColor(FObjectPropertyHelpers::GetPropertyColor(ObjectProperty->Property)) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .SegmentData_Raw(this, &FBoolPropertyTrack::GetSegmentData);
94 Возвращает TimelineView
```

<a id="sym-62356"></a>

## RewindDebugger::FBoolPropertyTrack::GetTimelineViewInternal::__anone36f43960202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.cpp, строка 91 · function

```
RewindDebugger::FBoolPropertyTrack::GetTimelineViewInternal::__anone36f43960202()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62357"></a>

## RewindDebugger::FBoolPropertyTrack::GetSegmentData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.cpp, строка 97 · function

```
TSharedPtr<SSegmentedTimelineView::FSegmentData> RewindDebugger::FBoolPropertyTrack::GetSegmentData() const
```

AST · строки 97–100

```
99 Возвращает EnabledSegments
```

<a id="sym-62358"></a>

## RewindDebugger::FBoolPropertyTrack::FBoolPropertyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.h, строка 20 · prototype

```
BASE_PROPERTY_TRACK () RewindDebugger::FBoolPropertyTrack::FBoolPropertyTrack(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

Комментарий исходника

```
Constructor
```

<a id="sym-62359"></a>

## RewindDebugger::FBoolPropertyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.h, строка 25 · prototype

```
bool RewindDebugger::FBoolPropertyTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62353)

Комментарий исходника

```
Begin IRewindDebuggerTrack interface
```

<a id="sym-62360"></a>

## RewindDebugger::FBoolPropertyTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.h, строка 26 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FBoolPropertyTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62355)

<a id="sym-62361"></a>

## RewindDebugger::FBoolPropertyTrack::GetSegmentData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/BoolPropertyTrack.h, строка 30 · prototype

```
TSharedPtr<SSegmentedTimelineView::FSegmentData> RewindDebugger::FBoolPropertyTrack::GetSegmentData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62357)

Комментарий исходника

```
@return Segmented boolean data for watched property
```

<a id="sym-62362"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::FExternalMorphSetGroupTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 18 · function

```
RewindDebugger::FExternalMorphSetGroupTrack::FExternalMorphSetGroupTrack(uint64 InObjectId)
```

AST · строки 18–23

```
19 Инициализирует — : ObjectId(InObjectId)
21 Вызывает SetIsExpanded(false)
22 Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.Curves.Icon", "AnimGraph.Attribute.Curves.Icon")
```

<a id="sym-62363"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 25 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FExternalMorphSetGroupTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 25–28

```
27 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62364"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 30 · function

```
bool RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal()
```

AST · строки 30–84

```
32 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
33 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
34 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
35 Если (AnimationProvider == nullptr)
37   Возвращает false
41 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
42 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
43 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
45 Объявляет — TArray<int32> MorphSetIndexValues;
46 Объявляет — bool bChanged = false;
48 Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
49 Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [this, AnimationProvider, StartTime, EndTime, &MorphSetIndexValues](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, &MorphSetIndexValues](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, &MorphSetIndexValues](const FExternalMorphWeightMessage& InSet) { MorphSetIndexValues.AddUnique(InSet.Index); }); } return TraceServices::EEventEnumerate::Continue; }); })
65 Если (MorphSetIndexValues.Num() != Children.Num() || PrevMorphSetIndexValues != MorphSetIndexValues)
67   Записывает в bChanged значение true
68   Вызывает Children.SetNum(MorphSetIndexValues.Num())
69   Цикл — for (int32 Index = 0; Index < MorphSetIndexValues.Num(); ++Index)
71     Объявляет — TSharedPtr<FExternalMorphSetTrack> NewTrack = MakeShared<FExternalMorphSetTrack>(ObjectId, MorphSetIndexValues[Index]);
72     Записывает в Children[Index] значение NewTrack
76 Цикл — for (int32 Index = 0; Index < Children.Num(); ++Index)
78   Обновляет bChanged операцией |= с Children[Index]->Update()
81 Записывает в PrevMorphSetIndexValues значение MorphSetIndexValues
83 Возвращает bChanged
```

<a id="sym-62365"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal::__anone90626ee0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 50 · function

```
RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal::__anone90626ee0102(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves)
```

Лямбда AST · строки 50–62

```
49 Захват лямбды — [this, AnimationProvider, StartTime, EndTime, &MorphSetIndexValues]
51 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, &MorphSetIndexValues](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, &MorphSetIndexValues](const FExternalMorphWeightMessage& InSet) { MorphSetIndexValues.AddUnique(InSet.Index); }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62366"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal::__anone90626ee0102::__anone90626ee0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 52 · function

```
RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal::__anone90626ee0102::__anone90626ee0202(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 52–61

```
51 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, &MorphSetIndexValues]
53 Если (InEndTime > StartTime && InStartTime < EndTime)
55   Вызывает AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, &MorphSetIndexValues](const FExternalMorphWeightMessage& InSet) { MorphSetIndexValues.AddUnique(InSet.Index); })
60 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62367"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal::__anone90626ee0102::__anone90626ee0202::__anone90626ee0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 56 · function

```
RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal::__anone90626ee0102::__anone90626ee0202::__anone90626ee0302(const FExternalMorphWeightMessage& InSet)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [this, &MorphSetIndexValues]
57 Вызывает MorphSetIndexValues.AddUnique(InSet.Index)
```

<a id="sym-62368"></a>

## RewindDebugger::FExternalMorphSetTrack::FExternalMorphSetTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 88 · function

```
RewindDebugger::FExternalMorphSetTrack::FExternalMorphSetTrack(uint64 InObjectId,int32 InMorphSetIndex)
```

AST · строки 88–94

```
89 Инициализирует — : ObjectId(InObjectId) , MorphSetIndex(InMorphSetIndex)
92 Вызывает SetIsExpanded(false)
93 Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.Curves.Icon", "AnimGraph.Attribute.Curves.Icon")
```

<a id="sym-62369"></a>

## RewindDebugger::FExternalMorphSetTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 96 · function

```
TSharedPtr<SWidget> RewindDebugger::FExternalMorphSetTrack::GetDetailsViewInternal()
```

AST · строки 96–102

```
98 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
99 Возвращает SNew(SAnimationCurvesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); })
```

<a id="sym-62370"></a>

## RewindDebugger::FExternalMorphSetTrack::GetDetailsViewInternal::__anone90626ee0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 100 · function

```
RewindDebugger::FExternalMorphSetTrack::GetDetailsViewInternal::__anone90626ee0402
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [RewindDebugger]
100 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62371"></a>

## RewindDebugger::FExternalMorphSetTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 104 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FExternalMorphSetTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 104–107

```
106 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62372"></a>

## RewindDebugger::FExternalMorphSetTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 109 · function

```
bool RewindDebugger::FExternalMorphSetTrack::UpdateInternal()
```

AST · строки 109–165

```
111 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
112 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
113 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
114 Если (AnimationProvider == nullptr)
116   Возвращает false
120 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
121 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
122 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
124 Объявляет — int32 NumMorphTracks = 0;
125 Объявляет — bool bChanged = false;
127 Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
128 Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [this, AnimationProvider, StartTime, EndTime, &NumMorphTracks](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, &NumMorphTracks](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, &NumMorphTracks](const FExternalMorphWeightMessage& InSet) { if (InSet.Index == MorphSetIndex) { NumMorphTracks = InSet.Weights.Num(); } }); } return TraceServices::EEventEnumerate::Continue; }); })
147 Если (NumMorphTracks != Children.Num())
149   Записывает в bChanged значение true
150   Вызывает Children.SetNum(NumMorphTracks)
151   Цикл — for (int32 Index = 0; Index < NumMorphTracks; ++Index)
153     Объявляет — TSharedPtr<FExternalMorphTrack> NewTrack = MakeShared<FExternalMorphTrack>(ObjectId, Index, MorphSetIndex);
154     Записывает в Children[Index] значение NewTrack
158 Вызывает check(Children.Num() == NumMorphTracks)
159 Цикл — for (int32 Index = 0; Index < NumMorphTracks; ++Index)
161   Обновляет bChanged операцией |= с Children[Index]->Update()
164 Возвращает bChanged
```

<a id="sym-62373"></a>

## RewindDebugger::FExternalMorphSetTrack::UpdateInternal::__anone90626ee0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 129 · function

```
RewindDebugger::FExternalMorphSetTrack::UpdateInternal::__anone90626ee0502(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves)
```

Лямбда AST · строки 129–144

```
128 Захват лямбды — [this, AnimationProvider, StartTime, EndTime, &NumMorphTracks]
130 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, &NumMorphTracks](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, &NumMorphTracks](const FExternalMorphWeightMessage& InSet) { if (InSet.Index == MorphSetIndex) { NumMorphTracks = InSet.Weights.Num(); } }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62374"></a>

## RewindDebugger::FExternalMorphSetTrack::UpdateInternal::__anone90626ee0502::__anone90626ee0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 131 · function

```
RewindDebugger::FExternalMorphSetTrack::UpdateInternal::__anone90626ee0502::__anone90626ee0602(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 131–143

```
130 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, &NumMorphTracks]
132 Если (InEndTime > StartTime && InStartTime < EndTime)
134   Вызывает AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, &NumMorphTracks](const FExternalMorphWeightMessage& InSet) { if (InSet.Index == MorphSetIndex) { NumMorphTracks = InSet.Weights.Num(); } })
142 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62375"></a>

## RewindDebugger::FExternalMorphSetTrack::UpdateInternal::__anone90626ee0502::__anone90626ee0602::__anone90626ee0702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 135 · function

```
RewindDebugger::FExternalMorphSetTrack::UpdateInternal::__anone90626ee0502::__anone90626ee0602::__anone90626ee0702(const FExternalMorphWeightMessage& InSet)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [this, &NumMorphTracks]
136 Если (InSet.Index == MorphSetIndex)
138   Записывает в NumMorphTracks значение InSet.Weights.Num()
```

<a id="sym-62376"></a>

## RewindDebugger::FExternalMorphTrack::FExternalMorphTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 169 · function

```
RewindDebugger::FExternalMorphTrack::FExternalMorphTrack(uint64 InObjectId,int32 InMorphIndex,int32 InMorphSetIndex)
```

AST · строки 169–175

```
169 Инициализирует — : MorphIndex(InMorphIndex), MorphSetIndex(InMorphSetIndex), ObjectId(InObjectId)
174 Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.Curves.Icon", "AnimGraph.Attribute.Curves.Icon")
```

<a id="sym-62377"></a>

## RewindDebugger::FExternalMorphTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 177 · function

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FExternalMorphTrack::GetCurveData() const
```

AST · строки 177–186

```
179 Если (!CurveData.IsValid())
181   Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
184 Операция — CurvesUpdateRequested++
185 Возвращает CurveData
```

<a id="sym-62378"></a>

## RewindDebugger::FExternalMorphTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 188 · function

```
bool RewindDebugger::FExternalMorphTrack::UpdateInternal()
```

AST · строки 188–208

```
190 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
191 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
192 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
194 Если (CurvesUpdateRequested > 25 && AnimationProvider)
196   Записывает в CurvesUpdateRequested значение 0
197   Вызывает UpdateCurvePointsInternal()
200 Объявляет — bool bChanged = false;
201 Если (Name.IsEmpty())
203   Записывает в Name значение FText::Format(LOCTEXT("MorphNameFormat", "Morph Target {0}"), MorphIndex)
204   Записывает в bChanged значение true
207 Возвращает bChanged
```

<a id="sym-62379"></a>

## RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 210 · function

```
void RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal()
```

AST · строки 210–244

```
212 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
213 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
214 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
217 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
218 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
219 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
221 Объявляет — TArray<SCurveTimelineView::FTimelineCurveData::CurvePoint>& CurvePoints = CurveData->Points;
222 Вызывает CurvePoints.Reset()
223 Вызывает CurvePoints.Reserve(256)
225 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
226 Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [this, AnimationProvider, StartTime, EndTime, AnalysisSession, &CurvePoints](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &CurvePoints](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { const double Time = InMessage.RecordingTime; AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, Time, &CurvePoints](const FExternalMorphWeightMessage& InWeight) { if (InWeight.Index == MorphSetIndex) { CurvePoints.Add({Time, InWeight.Weights[MorphIndex]}); } }); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62380"></a>

## RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal::__anone90626ee0802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 227 · function

```
RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal::__anone90626ee0802(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bHasCurves)
```

Лямбда AST · строки 227–243

```
226 Захват лямбды — [this, AnimationProvider, StartTime, EndTime, AnalysisSession, &CurvePoints]
228 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &CurvePoints](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { const double Time = InMessage.RecordingTime; AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, Time, &CurvePoints](const FExternalMorphWeightMessage& InWeight) { if (InWeight.Index == MorphSetIndex) { CurvePoints.Add({Time, InWeight.Weights[MorphIndex]}); } }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62381"></a>

## RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal::__anone90626ee0802::__anone90626ee0902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 229 · function

```
RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal::__anone90626ee0802::__anone90626ee0902(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 229–242

```
228 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &CurvePoints]
230 Если (InEndTime > StartTime && InStartTime < EndTime)
232   Объявляет — const double Time = InMessage.RecordingTime;
233   Вызывает AnimationProvider->EnumerateExternalMorphSets(InMessage, [this, Time, &CurvePoints](const FExternalMorphWeightMessage& InWeight) { if (InWeight.Index == MorphSetIndex) { CurvePoints.Add({Time, InWeight.Weights[MorphIndex]}); } })
241 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62382"></a>

## RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal::__anone90626ee0802::__anone90626ee0902::__anone90626ee0a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 234 · function

```
RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal::__anone90626ee0802::__anone90626ee0902::__anone90626ee0a02(const FExternalMorphWeightMessage& InWeight)
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — [this, Time, &CurvePoints]
235 Если (InWeight.Index == MorphSetIndex)
237   Вызывает CurvePoints.Add({Time, InWeight.Weights[MorphIndex]})
```

<a id="sym-62383"></a>

## RewindDebugger::FExternalMorphTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 246 · function

```
TSharedPtr<SWidget> RewindDebugger::FExternalMorphTrack::GetDetailsViewInternal()
```

AST · строки 246–252

```
248 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
249 Объявляет — TSharedPtr<SAnimationCurvesView> AnimationCurvesView = SNew(SAnimationCurvesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
251 Возвращает AnimationCurvesView
```

<a id="sym-62384"></a>

## RewindDebugger::FExternalMorphTrack::GetDetailsViewInternal::__anone90626ee0b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 250 · function

```
RewindDebugger::FExternalMorphTrack::GetDetailsViewInternal::__anone90626ee0b02
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [RewindDebugger]
250 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62385"></a>

## RewindDebugger::FExternalMorphTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 254 · function

```
TSharedPtr<SWidget> RewindDebugger::FExternalMorphTrack::GetTimelineViewInternal()
```

AST · строки 254–263

```
256 Объявляет — FLinearColor CurveColor(0.5,0.5,0.5);
258 Возвращает SNew(SCurveTimelineView) .CurveColor(CurveColor) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(false) .CurveData_Raw(this, &FExternalMorphTrack::GetCurveData)
```

<a id="sym-62386"></a>

## RewindDebugger::FExternalMorphTrack::GetTimelineViewInternal::__anone90626ee0c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 260 · function

```
RewindDebugger::FExternalMorphTrack::GetTimelineViewInternal::__anone90626ee0c02()
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — []
260 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62387"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 267 · function

```
FName RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 267–270

```
269 Возвращает USkeletalMeshComponent::StaticClass()->GetFName()
```

<a id="sym-62388"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 274 · function

```
FName RewindDebugger::FExternalMorphSetGroupTrackCreator::GetNameInternal() const
```

AST · строки 274–277

```
276 Возвращает ExternalMorphSetName
```

<a id="sym-62389"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 279 · function

```
void RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 279–282

```
281 Вызывает Types.Add({ExternalMorphSetName, LOCTEXT("External Morph Sets", "External Morph Sets")})
```

<a id="sym-62390"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 284 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::FExternalMorphSetGroupTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 284–287

```
286 Возвращает MakeShared<RewindDebugger::FExternalMorphSetGroupTrack>(InObjectId.GetMainId())
```

<a id="sym-62391"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.cpp, строка 289 · function

```
bool RewindDebugger::FExternalMorphSetGroupTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 289–298

```
291 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
292 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
294   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
295   Возвращает AnimationProvider->HasExternalMorphSets(InObjectId.GetMainId())
297 Возвращает false
```

<a id="sym-62392"></a>

## RewindDebugger::FExternalMorphTrack::FExternalMorphTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 17 · prototype

```
RewindDebugger::FExternalMorphTrack::FExternalMorphTrack(uint64 InObjectId,int32 InMorphIndex,int32 InMorphSetIndex)
```

[Разбор связанной реализации](symbols-0063.md#sym-62376)

<a id="sym-62393"></a>

## RewindDebugger::FExternalMorphTrack::GetMorphIndex

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 19 · function

```
int32 RewindDebugger::FExternalMorphTrack::GetMorphIndex() const
```

AST · строки 19–19

```
19 Возвращает MorphIndex
```

<a id="sym-62394"></a>

## RewindDebugger::FExternalMorphTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 23 · prototype

```
bool RewindDebugger::FExternalMorphTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62378)

Комментарий исходника

```
FRewindDebuggerTrack overrides.
```

<a id="sym-62395"></a>

## RewindDebugger::FExternalMorphTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 24 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FExternalMorphTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62383)

<a id="sym-62396"></a>

## RewindDebugger::FExternalMorphTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 25 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FExternalMorphTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62385)

<a id="sym-62397"></a>

## RewindDebugger::FExternalMorphTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 26 · function

```
FSlateIcon RewindDebugger::FExternalMorphTrack::GetIconInternal()
```

AST · строки 26–26

```
26 Возвращает Icon
```

<a id="sym-62398"></a>

## RewindDebugger::FExternalMorphTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 27 · function

```
FName RewindDebugger::FExternalMorphTrack::GetNameInternal() const
```

AST · строки 27–27

```
27 Возвращает "ExternalMorphTarget"
```

<a id="sym-62399"></a>

## RewindDebugger::FExternalMorphTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 28 · function

```
FText RewindDebugger::FExternalMorphTrack::GetDisplayNameInternal() const
```

AST · строки 28–28

```
28 Возвращает Name
```

<a id="sym-62400"></a>

## RewindDebugger::FExternalMorphTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 29 · function

```
uint64 RewindDebugger::FExternalMorphTrack::GetObjectIdInternal() const
```

AST · строки 29–29

```
29 Возвращает ObjectId
```

<a id="sym-62401"></a>

## RewindDebugger::FExternalMorphTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 32 · prototype

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FExternalMorphTrack::GetCurveData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62377)

<a id="sym-62402"></a>

## RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 35 · prototype

```
void RewindDebugger::FExternalMorphTrack::UpdateCurvePointsInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62379)

<a id="sym-62403"></a>

## RewindDebugger::FExternalMorphSetTrack::FExternalMorphSetTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 54 · prototype

```
RewindDebugger::FExternalMorphSetTrack::FExternalMorphSetTrack(uint64 InObjectId,int32 InMorphSetIndex)
```

[Разбор связанной реализации](symbols-0063.md#sym-62368)

<a id="sym-62404"></a>

## RewindDebugger::FExternalMorphSetTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 58 · prototype

```
bool RewindDebugger::FExternalMorphSetTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62372)

Комментарий исходника

```
FRewindDebuggerTrack overrides.
```

<a id="sym-62405"></a>

## RewindDebugger::FExternalMorphSetTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 59 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FExternalMorphSetTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62369)

<a id="sym-62406"></a>

## RewindDebugger::FExternalMorphSetTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 60 · function

```
FSlateIcon RewindDebugger::FExternalMorphSetTrack::GetIconInternal()
```

AST · строки 60–60

```
60 Возвращает Icon
```

<a id="sym-62407"></a>

## RewindDebugger::FExternalMorphSetTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 61 · function

```
FName RewindDebugger::FExternalMorphSetTrack::GetNameInternal() const
```

AST · строки 61–61

```
61 Возвращает "ExternalMorphSet"
```

<a id="sym-62408"></a>

## RewindDebugger::FExternalMorphSetTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 62 · function

```
FText RewindDebugger::FExternalMorphSetTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "ExternalMorphSetTrackName", "External Morph Set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает NSLOCTEXT("RewindDebugger", "ExternalMorphSetTrackName", "External Morph Set")
```

<a id="sym-62409"></a>

## RewindDebugger::FExternalMorphSetTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 63 · function

```
uint64 RewindDebugger::FExternalMorphSetTrack::GetObjectIdInternal() const
```

AST · строки 63–63

```
63 Возвращает ObjectId
```

<a id="sym-62410"></a>

## RewindDebugger::FExternalMorphSetTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 64 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FExternalMorphSetTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62371)

<a id="sym-62411"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::FExternalMorphSetGroupTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 80 · prototype

```
RewindDebugger::FExternalMorphSetGroupTrack::FExternalMorphSetGroupTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62362)

<a id="sym-62412"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 84 · prototype

```
bool RewindDebugger::FExternalMorphSetGroupTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62364)

Комментарий исходника

```
FRewindDebuggerTrack overrides.
```

<a id="sym-62413"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 85 · function

```
FSlateIcon RewindDebugger::FExternalMorphSetGroupTrack::GetIconInternal()
```

AST · строки 85–85

```
85 Возвращает Icon
```

<a id="sym-62414"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 86 · function

```
FName RewindDebugger::FExternalMorphSetGroupTrack::GetNameInternal() const
```

AST · строки 86–86

```
86 Возвращает "ExternalMorphSetGroup"
```

<a id="sym-62415"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 87 · function

```
FText RewindDebugger::FExternalMorphSetGroupTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "ExternalMorphSetGroupTrackName", "External Morph Sets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает NSLOCTEXT("RewindDebugger", "ExternalMorphSetGroupTrackName", "External Morph Sets")
```

<a id="sym-62416"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 88 · function

```
uint64 RewindDebugger::FExternalMorphSetGroupTrack::GetObjectIdInternal() const
```

AST · строки 88–88

```
88 Возвращает ObjectId
```

<a id="sym-62417"></a>

## RewindDebugger::FExternalMorphSetGroupTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 89 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FExternalMorphSetGroupTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62363)

<a id="sym-62418"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 107 · prototype

```
FName RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62387)

Комментарий исходника

```
IRewindDebuggerTrackCreator overrides.
```

<a id="sym-62419"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 108 · prototype

```
FName RewindDebugger::FExternalMorphSetGroupTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62388)

<a id="sym-62420"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 109 · prototype

```
void RewindDebugger::FExternalMorphSetGroupTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62389)

<a id="sym-62421"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 110 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FExternalMorphSetGroupTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62422"></a>

## RewindDebugger::FExternalMorphSetGroupTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ExternalMorphTrack.h, строка 111 · prototype

```
bool RewindDebugger::FExternalMorphSetGroupTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62391)

<a id="sym-62423"></a>

## FGameplayAnalyzer::FGameplayAnalyzer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayAnalyzer.cpp, строка 10 · function

```
FGameplayAnalyzer::FGameplayAnalyzer(TraceServices::IAnalysisSession & InSession,FGameplayProvider & InGameplayProvider)
```

AST · строки 10–14

```
11 Инициализирует — : Session(InSession) , GameplayProvider(InGameplayProvider)
13 Пустое тело функции.
```

<a id="sym-62424"></a>

## FGameplayAnalyzer::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayAnalyzer.cpp, строка 16 · function

```
void FGameplayAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 16–39

```
18 Объявляет — auto& Builder = Context.InterfaceBuilder;
20 Вызывает Builder.RouteEvent(RouteId_RecordingInfo, "Object", "RecordingInfo")
21 Вызывает Builder.RouteEvent(RouteId_Type, "Object", "Class")
22 Вызывает Builder.RouteEvent(RouteId_Type, "Object", "Type")
23 Вызывает Builder.RouteEvent(RouteId_Object, "Object", "Object")
24 Вызывает Builder.RouteEvent(RouteId_ObjectTransform, "Object", "ObjectTransform")
25 Вызывает Builder.RouteEvent(RouteId_ObjectEvent, "Object", "ObjectEvent")
26 Вызывает Builder.RouteEvent(RouteId_ObjectLifetimeBegin, "Object", "ObjectLifetimeBegin")
27 Вызывает Builder.RouteEvent(RouteId_ObjectLifetimeBegin2, "Object", "ObjectLifetimeBegin2")
28 Вызывает Builder.RouteEvent(RouteId_ObjectLifetimeEnd, "Object", "ObjectLifetimeEnd")
29 Вызывает Builder.RouteEvent(RouteId_ObjectLifetimeEnd2, "Object", "ObjectLifetimeEnd2")
30 Вызывает Builder.RouteEvent(RouteId_PawnPossess, "Object", "PawnPossess")
31 Вызывает Builder.RouteEvent(RouteId_World, "Object", "World")
32 Вызывает Builder.RouteEvent(RouteId_View, "Object", "View")
33 Вызывает Builder.RouteEvent(RouteId_ClassPropertyStringId, "Object", "ClassPropertyStringId")
34 Вызывает Builder.RouteEvent(RouteId_PropertiesStart, "Object", "PropertiesStart")
35 Вызывает Builder.RouteEvent(RouteId_PropertiesStart2, "Object", "PropertiesStart2")
36 Вызывает Builder.RouteEvent(RouteId_PropertiesEnd, "Object", "PropertiesEnd")
37 Вызывает Builder.RouteEvent(RouteId_PropertyValue2, "Object", "PropertyValue2")
38 Вызывает Builder.RouteEvent(RouteId_PropertyValue3, "Object", "PropertyValue3")
```

<a id="sym-62425"></a>

## FGameplayAnalyzer::OnEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayAnalyzer.cpp, строка 41 · function

```
bool FGameplayAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 41–236

```
43 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FGameplayAnalyzer"))
45 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(GameplayProvider);
47 Объявляет — const auto& EventData = Context.EventData;
48 Выбор ветви — switch (RouteId)
50   Ветка RouteId_World
52     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
53     Объявляет — int32 PIEInstanceId = EventData.GetValue<int32>("PIEInstanceId");
54     Объявляет — uint8 Type = EventData.GetValue<uint8>("Type");
55     Объявляет — uint8 NetMode = EventData.GetValue<uint8>("NetMode");
56     Объявляет — bool bIsSimulating = EventData.GetValue<bool>("IsSimulating");
57     Вызывает GameplayProvider.AppendWorld(Id, PIEInstanceId, Type, NetMode, bIsSimulating)
58     Выходит из ближайшего цикла или switch — break;
60   Ветка RouteId_RecordingInfo
62     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
63     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
64     Объявляет — uint32 RecordingIndex = EventData.GetValue<uint32>("RecordingIndex");
65     Объявляет — uint32 FrameIndex = EventData.GetValue<uint32>("FrameIndex");
66     Объявляет — double ElapsedTime = EventData.GetValue<double>("ElapsedTime");
67     Вызывает GameplayProvider.AppendRecordingInfo(WorldId, Context.EventTime.AsSeconds(Cycle), RecordingIndex, FrameIndex, ElapsedTime)
68     Выходит из ближайшего цикла или switch — break;
70   Ветка RouteId_Type
72     Объявляет — FString TypeName, TypePathName;
73     Если (EventData.GetString("Name", TypeName))
75       Вызывает EventData.GetString("Path", TypePathName)
77     Иначе
79       Объявляет — const TCHAR* TypeNameAndPathName = reinterpret_cast<const TCHAR*>(EventData.GetAttachment());
80       Записывает в TypeName значение TypeNameAndPathName
81       Объявляет — int32 TypeNameStringLength = EventData.GetValue<int32>("TypeNameStringLength");
82       Записывает в TypePathName значение TypeNameAndPathName + TypeNameStringLength
85     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
86     Объявляет — uint64 SuperId = EventData.GetValue<uint64>("SuperId");
87     Вызывает GameplayProvider.AppendClass(Id, SuperId, *TypeName, *TypePathName)
88     Выходит из ближайшего цикла или switch — break;
90   Ветка RouteId_Object
92     Объявляет — FString ObjectName, ObjectPathName;
93     Если (EventData.GetString("Name", ObjectName))
95       Вызывает EventData.GetString("Path", ObjectPathName)
97     Иначе
99       Объявляет — const TCHAR* ObjectNameAndPathName = reinterpret_cast<const TCHAR*>(EventData.GetAttachment());
100       Записывает в ObjectName значение ObjectNameAndPathName
101       Объявляет — int32 NameStringLength = EventData.GetValue<int32>("ObjectNameStringLength");
102       Записывает в ObjectPathName значение ObjectNameAndPathName + NameStringLength
104     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
105     Объявляет — uint64 OuterId = EventData.GetValue<uint64>("OuterId");
106     Объявляет — uint64 ClassId = EventData.GetValue<uint64>("ClassId");
107     Объявляет — EObjectInfoFlags Flags = static_cast<EObjectInfoFlags>(EventData.GetValue<uint8>("Flags", 0));
108     Вызывает GameplayProvider.AppendObject(RewindDebugger::FObjectId{Id}, RewindDebugger::FObjectId{OuterId}, ClassId, *ObjectName, *ObjectPathName, Flags)
109     Выходит из ближайшего цикла или switch — break;
111   Ветка RouteId_ObjectTransform
113     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
114     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
115     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
116     Объявляет — TArrayView<const double> TransformArray = EventData.GetArrayView<double>("Transform");
117     Объявляет — FTransform Transform;
118     Вызывает FMemory::Memcpy(&Transform, &TransformArray[0], sizeof(FTransform))
119     Вызывает GameplayProvider.AppendObjectTransform(Id, Context.EventTime.AsSeconds(Cycle), RecordingTime, Transform)
120     Выходит из ближайшего цикла или switch — break;
122   Ветка RouteId_ObjectEvent
124     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
125     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
126     Объявляет — FString Event = TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Event", Context);
127     Вызывает GameplayProvider.AppendObjectEvent(RewindDebugger::FObjectId{Id}, Context.EventTime.AsSeconds(Cycle), *Event)
128     Выходит из ближайшего цикла или switch — break;
130   Ветка RouteId_ObjectLifetimeBegin
132     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
133     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
134     Вызывает GameplayProvider.AppendObjectLifetimeBegin(RewindDebugger::FObjectId{Id}, Context.EventTime.AsSeconds(Cycle), 0.0)
135     Выходит из ближайшего цикла или switch — break;
137   Ветка RouteId_ObjectLifetimeBegin2
139     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
140     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
141     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
142     Вызывает GameplayProvider.AppendObjectLifetimeBegin(RewindDebugger::FObjectId{Id}, Context.EventTime.AsSeconds(Cycle), RecordingTime)
143     Выходит из ближайшего цикла или switch — break;
145   Ветка RouteId_ObjectLifetimeEnd
147     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
148     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
149     Вызывает GameplayProvider.AppendObjectLifetimeEnd(RewindDebugger::FObjectId{Id}, Context.EventTime.AsSeconds(Cycle), 0.0)
150     Выходит из ближайшего цикла или switch — break;
152   Ветка RouteId_ObjectLifetimeEnd2
154     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
155     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
156     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
157     Вызывает GameplayProvider.AppendObjectLifetimeEnd(RewindDebugger::FObjectId{Id}, Context.EventTime.AsSeconds(Cycle), RecordingTime)
158     Выходит из ближайшего цикла или switch — break;
160   Ветка RouteId_PawnPossess
162     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
163     Объявляет — uint64 ControllerId = EventData.GetValue<uint64>("ControllerId");
164     Объявляет — uint64 PawnId = EventData.GetValue<uint64>("PawnId");
165     Вызывает GameplayProvider.AppendPawnPossess(ControllerId, PawnId, Context.EventTime.AsSeconds(Cycle))
166     Выходит из ближайшего цикла или switch — break;
168   Ветка RouteId_View
170     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
171     Объявляет — uint64 PlayerId = EventData.GetValue<uint64>("PlayerId");
172     Объявляет — FVector Position( EventData.GetValue<double>("PosX"), EventData.GetValue<double>("PosY"), EventData.GetValue<double>("PosZ"));
173     Объявляет — FRotator Rotation( EventData.GetValue<float>("Pitch"), EventData.GetValue<float>("Yaw"), EventData.GetValue<float>("Roll"));
174     Объявляет — float Fov = EventData.GetValue<float>("Fov");
175     Объявляет — float AspectRatio = EventData.GetValue<float>("AspectRatio");
176     Вызывает GameplayProvider.AppendView(PlayerId, Context.EventTime.AsSeconds(Cycle), Position, Rotation, Fov, AspectRatio)
177     Выходит из ближайшего цикла или switch — break;
179   Ветка RouteId_ClassPropertyStringId
181     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
182     Объявляет — FStringView Value;
182     Вызывает EventData.GetString("Value", Value)
183     Вызывает GameplayProvider.AppendClassPropertyStringId(Id, Value)
184     Выходит из ближайшего цикла или switch — break;
186   Ветка RouteId_PropertiesStart
188     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
189     Объявляет — uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
190     Вызывает GameplayProvider.AppendPropertiesStart(ObjectId, Context.EventTime.AsSeconds(Cycle), Cycle, 0)
191     Выходит из ближайшего цикла или switch — break;
193   Ветка RouteId_PropertiesStart2
195     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
196     Объявляет — uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
197     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
198     Вызывает GameplayProvider.AppendPropertiesStart(ObjectId, Context.EventTime.AsSeconds(Cycle), Cycle, RecordingTime)
199     Выходит из ближайшего цикла или switch — break;
201   Ветка RouteId_PropertiesEnd
203     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
204     Объявляет — uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
205     Вызывает GameplayProvider.AppendPropertiesEnd(ObjectId, Context.EventTime.AsSeconds(Cycle))
206     Выходит из ближайшего цикла или switch — break;
208   Ветка RouteId_PropertyValue2
210     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
211     Объявляет — uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
212     Объявляет — int32 ParentId = EventData.GetValue<int32>("ParentId");
213     Объявляет — uint32 TypeId = EventData.GetValue<uint32>("TypeId");
214     Объявляет — uint32 KeyId = EventData.GetValue<uint32>("KeyId");
216     Объявляет — FStringView Value;
216     Вызывает EventData.GetString("Value", Value)
217     Вызывает GameplayProvider.AppendPropertyValue(ObjectId, Context.EventTime.AsSeconds(Cycle), Cycle, ParentId, TypeId, KeyId, 0, Value)
218     Выходит из ближайшего цикла или switch — break;
220   Ветка RouteId_PropertyValue3
222     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
223     Объявляет — uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
224     Объявляет — int32 ParentId = EventData.GetValue<int32>("ParentId");
225     Объявляет — uint32 TypeId = EventData.GetValue<uint32>("TypeId");
226     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
227     Объявляет — uint32 ParentNameId = EventData.GetValue<uint32>("ParentNameId");
229     Объявляет — FStringView Value;
229     Вызывает EventData.GetString("Value", Value)
230     Вызывает GameplayProvider.AppendPropertyValue(ObjectId, Context.EventTime.AsSeconds(Cycle), Cycle, ParentId, TypeId, NameId, ParentNameId, Value)
231     Выходит из ближайшего цикла или switch — break;
235 Возвращает true
```

<a id="sym-62426"></a>

## FGameplayAnalyzer::FGameplayAnalyzer

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayAnalyzer.h, строка 13 · prototype

```
FGameplayAnalyzer::FGameplayAnalyzer(TraceServices::IAnalysisSession & InSession,FGameplayProvider & InGameplayProvider)
```

[Разбор связанной реализации](symbols-0063.md#sym-62423)

<a id="sym-62427"></a>

## FGameplayAnalyzer::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayAnalyzer.h, строка 15 · prototype

```
void FGameplayAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62424)

<a id="sym-62428"></a>

## FGameplayAnalyzer::OnAnalysisEnd

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayAnalyzer.h, строка 16 · function

```
void FGameplayAnalyzer::OnAnalysisEnd()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-62429"></a>

## FGameplayAnalyzer::OnEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayAnalyzer.h, строка 17 · prototype

```
bool FGameplayAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62425)

<a id="sym-62430"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 28 · function

```
INSIGHTS_IMPLEMENT_RTTI(FGameplayGraphTrack)
```

Границы Ctags · строки 28–34

```
33 Возвращает (InLayout.EventDY + InLayout.EventH)
```

<a id="sym-62431"></a>

## FGameplayGraphSeries::ComputePosition

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 36 · function

```
void FGameplayGraphSeries::ComputePosition(const FTimingTrackViewport & InViewport,const FGameplayGraphTrack & InTrack,int32 InActiveSeriesIndex,float & OutTopY,float & OutBottomY) const
```

AST · строки 36–47

```
38 Объявляет — const float ActiveSeriesIndex = InTrack.GetLayout() == EGameplayGraphLayout::Overlay ? 0.0f : (float)InActiveSeriesIndex;
39 Объявляет — const float TimelineDY = FMath::Max(1.0f, InViewport.GetLayout().TimelineDY);
40 Объявляет — const float TopY = FMath::Max(1.0f, TimelineDY);
41 Объявляет — const float SeriesHeight = FMath::Max(0.0f, GetSeriesHeight(InViewport.GetLayout())) * InTrack.GetRequestedTrackSizeScale();
42 Объявляет — const float BottomY = TopY + SeriesHeight;
43 Объявляет — const float OffsetY = SeriesHeight * ActiveSeriesIndex;
45 Записывает в OutTopY значение OffsetY + TopY
46 Записывает в OutBottomY значение OffsetY + BottomY
```

<a id="sym-62432"></a>

## FGameplayGraphSeries::UpdateAutoZoom

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 49 · function

```
void FGameplayGraphSeries::UpdateAutoZoom(const FTimingTrackViewport & InViewport,const FGameplayGraphTrack & InTrack,int32 InActiveSeriesIndex)
```

AST · строки 49–55

```
51 Объявляет — float TopY, BottomY;
52 Вызывает ComputePosition(InViewport, InTrack, InActiveSeriesIndex, TopY, BottomY)
54 Вызывает FGraphSeries::UpdateAutoZoom(TopY, BottomY, CurrentMin, CurrentMax, false)
```

<a id="sym-62433"></a>

## FGameplayGraphTrack::FGameplayGraphTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 57 · function

```
FGameplayGraphTrack::FGameplayGraphTrack(const FGameplaySharedData & InGameplaySharedData,uint64 InObjectID,const FText & InName)
```

AST · строки 57–79

```
58 Инициализирует — : TGameplayTrackMixin<FGraphTrack>(InObjectID, InName) , GameplaySharedData(InGameplaySharedData) , RequestedTrackSizeScale(1.0f) , BorderY(0.0f) , NumActiveSeries(0) , Layout(EGameplayGraphLayout::Stack)
65 Обновляет EnabledOptions операцией = //EGraphOptions::ShowDebugInfo | //EGraphOptions::ShowPoints | с EGraphOptions::ShowPointsWithBorder | EGraphOptions::ShowLines | EGraphOptions::ShowPolygon | //EGraphOptions::UseEventDuration | //EGraphOptions::ShowBars | //EGraphOptions::ShowBaseline | //EGraphOptions::ShowVerticalAxisGrid | //EGraphOptions::ShowHeader | //ShowLabelsOption | EGraphOptions::None
78 Обновляет VisibleOptions операцией &= с ~(EGraphOptions::ShowBars | EGraphOptions::UseEventDuration)
```

<a id="sym-62434"></a>

## FGameplayGraphTrack::UpdateTrackHeight

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 81 · function

```
void FGameplayGraphTrack::UpdateTrackHeight(const ITimingTrackUpdateContext & Context)
```

AST · строки 81–101

```
83 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
85 Объявляет — int32 NumLanes = 0;
86 Если (Layout == EGameplayGraphLayout::Overlay)
88   Записывает в NumLanes значение (NumActiveSeries > 0 ? 1 : 0)
90 Иначе
92   Записывает в NumLanes значение NumActiveSeries
95 Объявляет — const float CurrentTrackHeight = GetHeight();
96 Объявляет — const float TimelineDY2 = 2.0f * Viewport.GetLayout().TimelineDY;
97 Объявляет — const float DesiredTrackHeight = FMath::Max(0.0f, ((Viewport.GetLayout().ComputeTrackHeight(NumLanes) - TimelineDY2) * RequestedTrackSizeScale) + TimelineDY2);
100 Вызывает SetHeight(DesiredTrackHeight)
```

<a id="sym-62435"></a>

## FGameplayGraphTrack::UpdateSeriesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 103 · function

```
void FGameplayGraphTrack::UpdateSeriesInternal(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport,int32 InActiveSeriesIndex)
```

AST · строки 103–111

```
105 Если (UpdateSeriesBounds(InSeries, InViewport))
107   Вызывает InSeries.UpdateAutoZoom(InViewport, *this, InActiveSeriesIndex)
110 Вызывает UpdateSeries(InSeries, InViewport)
```

<a id="sym-62436"></a>

## FGameplayGraphTrack::PreUpdate

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 113 · function

```
void FGameplayGraphTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 113–168

```
115 Вызывает AddAllSeries()
117 Вызывает FGraphTrack::PreUpdate(Context)
120 Записывает в BorderY значение Context.GetViewport().GetLayout().TimelineDY
122 Объявляет — const bool bIsEntireGraphTrackDirty = IsDirty() || Context.GetViewport().IsHorizontalViewportDirty() || Context.GetViewport().IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged);
123 Объявляет — bool bNeedsUpdate = bIsEntireGraphTrackDirty;
125 Если (!bNeedsUpdate)
127   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
129     Если (Series->IsVisible() && Series->IsDirty())
132       Записывает в bNeedsUpdate значение true
133       Выходит из ближайшего цикла или switch — break;
138 Если (bNeedsUpdate)
140   Вызывает ClearDirtyFlag()
142   Записывает в NumActiveSeries значение 0
144   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
146   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
148     Объявляет — FGameplayGraphSeries& GameplayGraphSeries = *StaticCastSharedPtr<FGameplayGraphSeries>(Series);
150     Если (Series->IsVisible() && (bIsEntireGraphTrackDirty || Series->IsDirty()))
153       Вызывает Series->ClearDirtyFlag()
155       Вызывает UpdateSeriesInternal(GameplayGraphSeries, Viewport, NumActiveSeries)
158     Если (GameplayGraphSeries.IsDrawn())
160       Операция — NumActiveSeries++
164   Вызывает UpdateStats()
167 Вызывает UpdateTrackHeight(Context)
```

<a id="sym-62437"></a>

## FGameplayGraphTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 170 · function

```
void FGameplayGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 170–204

```
172 Вызывает FGraphTrack::Draw(Context)
173 Вызывает GetGameplayTrack().DrawHeaderForTimingTrack(Context, *this, false)
175 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
176 Если (IsAnyOptionEnabled(ShowLabelsOption) && !Viewport.GetLayout().bIsCompactMode)
178   Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
179   Объявляет — const ITimingViewDrawHelper& DrawHelper = Context.GetHelper();
181   Объявляет — int32 ActiveSeriesIndex = 0;
182   Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
184     Объявляет — FGameplayGraphSeries& GameplayGraphSeries = *StaticCastSharedPtr<FGameplayGraphSeries>(Series);
186     Если (GameplayGraphSeries.IsDrawn())
188       Объявляет — const FString NameString = Series->GetName().ToString();
189       Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
190       Объявляет — const float NameHeight = FontMeasureService->Measure(NameString, DrawHelper.GetEventFont()).Y;
192       Объявляет — const float LocalPosY = FMath::RoundToFloat(GetPosY());
193       Объявляет — float TopY, BottomY;
194       Вызывает GameplayGraphSeries.ComputePosition(Viewport, *this, ActiveSeriesIndex, TopY, BottomY)
195       Объявляет — const float BaselineY = ((TopY + BottomY) * 0.5f) - (NameHeight * 0.5f);
196       Объявляет — const float X = ((float)GetGameplayTrack().GetIndent() * GameplayTrackConstants::IndentSize) + 2.0f;
197       Вызывает DrawContext.DrawText(DrawHelper.GetHeaderBackgroundLayerId(), X + 1.0f, BaselineY + LocalPosY + 1.0f, NameString, DrawHelper.GetEventFont(), FLinearColor::Black)
198       Вызывает DrawContext.DrawText(DrawHelper.GetHeaderBackgroundLayerId() + 1, X, BaselineY + LocalPosY, NameString, DrawHelper.GetEventFont(), Series->GetColor())
200       Операция — ActiveSeriesIndex++
```

<a id="sym-62438"></a>

## FGameplayGraphTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 206 · function

```
void FGameplayGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 206–317

```
208 Вызывает MenuBuilder.BeginSection("View", LOCTEXT("ViewHeader", "View"))
210 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ViewProperties", "View Properties"), LOCTEXT("ViewProperties_Tooltip", "Open a window to view the properties of this track. You can scrub the timeline to see properties change in real-time."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ GameplaySharedData.OpenTrackVariantsTab(GetGameplayTrack()); }) ), NAME_None, EUserInterfaceActionType::Button )
222 Вызывает MenuBuilder.EndSection()
224 Вызывает FGraphTrack::BuildContextMenu(MenuBuilder)
226 Вызывает MenuBuilder.BeginSection("Layout", LOCTEXT("TrackLayoutMenuHeader", "Track Layout"))
228 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("OverlayLayout", "Overlay"), LOCTEXT("OverlayLayout_Tooltip", "Draw series overlaid one on top of the other."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ Layout = EGameplayGraphLayout::Overlay; DisableOptions(ShowLabelsOption); SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return Layout == EGameplayGraphLayout::Overlay; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
242 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("StackLayout", "Stack"), LOCTEXT("StackLayout_Tooltip", "Draw series in a vertical stack."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ Layout = EGameplayGraphLayout::Stack; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return Layout == EGameplayGraphLayout::Stack; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
256 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("DrawLabels", "Labels"), LOCTEXT("DrawLabels_Tooltip", "Draw series labels (stack view only)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ ToggleOptions(ShowLabelsOption); }), FCanExecuteAction::CreateLambda([this](){ return Layout == EGameplayGraphLayout::Stack; }), FIsActionChecked::CreateLambda([this](){ return IsAnyOptionEnabled(ShowLabelsOption); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
270 Вызывает MenuBuilder.EndSection()
272 Вызывает MenuBuilder.BeginSection("TrackSize", LOCTEXT("TrackSizeMenuHeader", "Track Size"))
274 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("NormalTrack", "Normal"), LOCTEXT("NormalTrack_Tooltip", "Draw this track at the standard size."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ RequestedTrackSizeScale = 1.0f; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return RequestedTrackSizeScale == 1.0f; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
288 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("LargeTrack", "Large"), LOCTEXT("LargeTrack_Tooltip", "Make this track larger than normal."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ RequestedTrackSizeScale = 2.0f; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return RequestedTrackSizeScale == 2.0f; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
302 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ExtraLargeTrack", "Extra Large"), LOCTEXT("ExtraLargeTrack_Tooltip", "Make this track much larger than normal."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ RequestedTrackSizeScale = 4.0f; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return RequestedTrackSizeScale == 4.0f; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
316 Вызывает MenuBuilder.EndSection()
```

<a id="sym-62439"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 216 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70102()
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [this]
216 Вызывает GameplaySharedData.OpenTrackVariantsTab(GetGameplayTrack())
```

<a id="sym-62440"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 234 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70202()
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Записывает в Layout значение EGameplayGraphLayout::Overlay
234 Вызывает DisableOptions(ShowLabelsOption)
234 Вызывает SetDirtyFlag()
```

<a id="sym-62441"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 236 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70302()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [this]
236 Возвращает Layout == EGameplayGraphLayout::Overlay
```

<a id="sym-62442"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 248 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70402()
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Записывает в Layout значение EGameplayGraphLayout::Stack
248 Вызывает SetDirtyFlag()
```

<a id="sym-62443"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 250 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70502()
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [this]
250 Возвращает Layout == EGameplayGraphLayout::Stack
```

<a id="sym-62444"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 262 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70602()
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [this]
262 Вызывает ToggleOptions(ShowLabelsOption)
```

<a id="sym-62445"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 263 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70702()
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Возвращает Layout == EGameplayGraphLayout::Stack
```

<a id="sym-62446"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 264 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70802()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Возвращает IsAnyOptionEnabled(ShowLabelsOption)
```

<a id="sym-62447"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 280 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70902()
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [this]
280 Записывает в RequestedTrackSizeScale значение 1.0f
280 Вызывает SetDirtyFlag()
```

<a id="sym-62448"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 282 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70a02()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Возвращает RequestedTrackSizeScale == 1.0f
```

<a id="sym-62449"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 294 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70b02()
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [this]
294 Записывает в RequestedTrackSizeScale значение 2.0f
294 Вызывает SetDirtyFlag()
```

<a id="sym-62450"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 296 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70c02()
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [this]
296 Возвращает RequestedTrackSizeScale == 2.0f
```

<a id="sym-62451"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 308 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70d02()
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [this]
308 Записывает в RequestedTrackSizeScale значение 4.0f
308 Вызывает SetDirtyFlag()
```

<a id="sym-62452"></a>

## FGameplayGraphTrack::BuildContextMenu::__anon84550fc70e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 310 · function

```
FGameplayGraphTrack::BuildContextMenu::__anon84550fc70e02()
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — [this]
310 Возвращает RequestedTrackSizeScale == 4.0f
```

<a id="sym-62453"></a>

## FGameplayGraphTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.cpp, строка 319 · function

```
void FGameplayGraphTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

Передаёт управление GetVariantsAtTime с аргументами InFrame.StartTime, OutVariants. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает GetVariantsAtTime(InFrame.StartTime, OutVariants)
```

<a id="sym-62454"></a>

## FGameplayGraphSeries::UpdateAutoZoom

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 29 · prototype

```
void FGameplayGraphSeries::UpdateAutoZoom(const FTimingTrackViewport & InViewport,const FGameplayGraphTrack & InTrack,int32 InActiveSeriesIndex)
```

[Разбор связанной реализации](symbols-0063.md#sym-62432)

Комментарий исходника

```
Custom overload for auto zoom
```

<a id="sym-62455"></a>

## FGameplayGraphSeries::IsDrawn

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 32 · function

```
bool FGameplayGraphSeries::IsDrawn() const
```

AST · строки 32–32

```
32 Возвращает IsVisible() && (Events.Num() > 0 || (LinePoints.Num() > 0 && LinePoints[0].Num() > 0) || Points.Num() > 0 || Boxes.Num() > 0)
```

<a id="sym-62456"></a>

## FGameplayGraphSeries::ComputePosition

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 35 · prototype

```
void FGameplayGraphSeries::ComputePosition(const FTimingTrackViewport & InViewport,const FGameplayGraphTrack & InTrack,int32 InActiveSeriesIndex,float & OutTopY,float & OutBottomY) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62431)

Комментарий исходника

```
Helper for auto-zoom and drawing
```

<a id="sym-62457"></a>

## FGameplayGraphTrack::FGameplayGraphTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 52 · prototype

```
FGameplayGraphTrack::FGameplayGraphTrack(const FGameplaySharedData & InGameplaySharedData,uint64 InObjectID,const FText & InName)
```

[Разбор связанной реализации](symbols-0063.md#sym-62433)

<a id="sym-62458"></a>

## FGameplayGraphTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 54 · prototype

```
void FGameplayGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62437)

<a id="sym-62459"></a>

## FGameplayGraphTrack::PreUpdate

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 55 · prototype

```
void FGameplayGraphTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62436)

<a id="sym-62460"></a>

## FGameplayGraphTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 56 · prototype

```
void FGameplayGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0063.md#sym-62438)

<a id="sym-62461"></a>

## FGameplayGraphTrack::GetVariantsAtTime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 59 · function

```
void FGameplayGraphTrack::GetVariantsAtTime(double InTime,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-62462"></a>

## FGameplayGraphTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 60 · prototype

```
void FGameplayGraphTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62453)

<a id="sym-62463"></a>

## FGameplayGraphTrack::GetRequestedTrackSizeScale

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 63 · function

```
float FGameplayGraphTrack::GetRequestedTrackSizeScale() const
```

AST · строки 63–63

```
63 Возвращает RequestedTrackSizeScale
```

<a id="sym-62464"></a>

## FGameplayGraphTrack::GetNumActiveSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 66 · function

```
int32 FGameplayGraphTrack::GetNumActiveSeries() const
```

AST · строки 66–66

```
66 Возвращает NumActiveSeries
```

<a id="sym-62465"></a>

## FGameplayGraphTrack::GetLayout

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 69 · function

```
EGameplayGraphLayout FGameplayGraphTrack::GetLayout() const
```

AST · строки 69–69

```
69 Возвращает Layout
```

<a id="sym-62466"></a>

## FGameplayGraphTrack::AddAllSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 73 · function

```
void FGameplayGraphTrack::AddAllSeries()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-62467"></a>

## FGameplayGraphTrack::UpdateSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 76 · function

```
void FGameplayGraphTrack::UpdateSeries(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-62468"></a>

## FGameplayGraphTrack::UpdateSeriesBounds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 80 · function

```
bool FGameplayGraphTrack::UpdateSeriesBounds(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-62469"></a>

## FGameplayGraphTrack::UpdateTrackHeight

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 84 · prototype

```
void FGameplayGraphTrack::UpdateTrackHeight(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62434)

Комментарий исходника

```
Helper for PreUpdate to update the track height
```

<a id="sym-62470"></a>

## FGameplayGraphTrack::UpdateSeriesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayGraphTrack.h, строка 87 · prototype

```
void FGameplayGraphTrack::UpdateSeriesInternal(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport,int32 InActiveSeriesIndex)
```

[Разбор связанной реализации](symbols-0063.md#sym-62435)

Комментарий исходника

```
Helper to update and zoom series
```

<a id="sym-62471"></a>

## FGameplayInsightsModule::StartupModule

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 48 · function

```
void FGameplayInsightsModule::StartupModule()
```

AST · строки 48–123

```
50 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/GameplayInsights"))
52 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &GameplayTraceModule)
53 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &GameplayTimingViewExtender)
55 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("GameplayInsights"), 0.0f, [this](float DeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FGameplayInsightsModule_TickVisualizers); GameplayTimingViewExtender.TickVisualizers(DeltaTime); return true; })
63 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
64 Вызывает UnrealInsightsModule.OnMajorTabCreated().AddLambda([this](const FName& InMajorTabId, TSharedPtr<FTabManager> InTabManager) { if (InMajorTabId == FInsightsManagerTabs::TimingProfilerTabId) { WeakTimingProfilerTabManager = InTabManager; } })
72 Ветка препроцессора — #if WITH_EDITOR
74   Объявляет — static FAnimGraphSchematicTrackCreator AnimGraphSchematicTrackCreator;
75   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &AnimGraphSchematicTrackCreator)
76   Объявляет — static RewindDebugger::FAnimationCurvesTrackCreator AnimationCurvesTrackCreator;
77   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &AnimationCurvesTrackCreator)
78   Объявляет — static RewindDebugger::FInertializationsTrackCreator InertializationsTrackCreator;
79   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &InertializationsTrackCreator)
80   Объявляет — static RewindDebugger::FBlendWeightsTrackCreator BlendWeightsTrackCreator;
81   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &BlendWeightsTrackCreator)
82   Объявляет — static RewindDebugger::FMontagesTrackCreator MontagesTrackCreator;
83   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &MontagesTrackCreator)
84   Объявляет — static RewindDebugger::FNotifiesTrackCreator NotifiesTrackCreator;
85   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &NotifiesTrackCreator)
86   Объявляет — static RewindDebugger::FPoseWatchesTrackCreator PoseWatchesTrackCreator;
87   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &PoseWatchesTrackCreator)
88   Объявляет — static RewindDebugger::FPropertiesTrackCreator PropertyTrackCreator;
89   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &PropertyTrackCreator)
90   Объявляет — static RewindDebugger::FExternalMorphSetGroupTrackCreator ExternalMorphSetGroupTrackCreator;
91   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &ExternalMorphSetGroupTrackCreator)
93   Вызывает FPropertyWatchManager::Initialize()
95   Если (!IsRunningCommandlet())
97     Объявляет — IAnimationBlueprintEditorModule& AnimationBlueprintEditorModule = FModuleManager::LoadModuleChecked<IAnimationBlueprintEditorModule>("AnimationBlueprintEditor");
98     Записывает в CustomDebugObjectHandle значение AnimationBlueprintEditorModule.OnGetCustomDebugObjects().AddLambda([this](const IAnimationBlueprintEditor& InAnimationBlueprintEditor, TArray<FCustomDebugObject>& OutDebugList) { GameplayTimingViewExtender.GetCustomDebugObjects(InAnimationBlueprintEditor, OutDebugList); })
103     Объявляет — const float DPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(10.0f, 10.0f);
105     Объявляет — TSharedRef<FTabManager::FLayout> MajorTabsLayout = FTabManager::NewLayout("GameplayInsightsMajorLayout_v1.0") ->AddArea ( FTabManager::NewArea(1280.f * DPIScaleFactor, 720.0f * DPIScaleFactor) ->Split ( FTabManager::NewStack() ->AddTab(FInsightsManagerTabs::TimingProfilerTabId, ETabState::ClosedTab) ) );
117   Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FGameplayInsightsModule::RegisterMenus))
119   Ветка препроцессора — #else
120     Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerExtension = UnrealInsightsModule.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
121     Вызывает TimingProfilerExtension.AddRaw(this, &FGameplayInsightsModule::RegisterTimingProfilerLayoutExtensions)
```

<a id="sym-62472"></a>

## FGameplayInsightsModule::StartupModule::__anon22feb46f0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 56 · function

```
FGameplayInsightsModule::StartupModule::__anon22feb46f0102(float DeltaTime)
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — [this]
57 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGameplayInsightsModule_TickVisualizers)
59 Вызывает GameplayTimingViewExtender.TickVisualizers(DeltaTime)
60 Возвращает true
```

<a id="sym-62473"></a>

## FGameplayInsightsModule::StartupModule::__anon22feb46f0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 65 · function

```
FGameplayInsightsModule::StartupModule::__anon22feb46f0202(const FName& InMajorTabId, TSharedPtr<FTabManager> InTabManager)
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — [this]
66 Если (InMajorTabId == FInsightsManagerTabs::TimingProfilerTabId)
68   Записывает в WeakTimingProfilerTabManager значение InTabManager
```

<a id="sym-62474"></a>

## FGameplayInsightsModule::StartupModule::__anon22feb46f0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 99 · function

```
FGameplayInsightsModule::StartupModule::__anon22feb46f0302(const IAnimationBlueprintEditor& InAnimationBlueprintEditor, TArray<FCustomDebugObject>& OutDebugList)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this]
100 Вызывает GameplayTimingViewExtender.GetCustomDebugObjects(InAnimationBlueprintEditor, OutDebugList)
```

<a id="sym-62475"></a>

## FGameplayInsightsModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 125 · function

```
void FGameplayInsightsModule::ShutdownModule()
```

AST · строки 125–146

```
127 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/GameplayInsights"))
129 Ветка препроцессора — #if WITH_EDITOR
130   Объявляет — IAnimationBlueprintEditorModule* AnimationBlueprintEditorModule = FModuleManager::GetModulePtr<IAnimationBlueprintEditorModule>("AnimationBlueprintEditor");
131   Если (AnimationBlueprintEditorModule)
133     Вызывает AnimationBlueprintEditorModule->OnGetCustomDebugObjects().Remove(CustomDebugObjectHandle)
135   Вызывает FPropertyWatchManager::Shutdown()
136   Ветка препроцессора — #else
137     Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
138     Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerLayoutExtension = UnrealInsightsModule.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
139     Вызывает TimingProfilerLayoutExtension.RemoveAll(this)
142 Вызывает FTSTicker::RemoveTicker(TickerHandle)
144 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &GameplayTraceModule)
145 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &GameplayTimingViewExtender)
```

<a id="sym-62476"></a>

## FGameplayInsightsModule::SpawnTimingProfilerDocumentTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 148 · function

```
TSharedRef<SDockTab> FGameplayInsightsModule::SpawnTimingProfilerDocumentTab(const FTabManager::FSearchPreference & InSearchPreference)
```

AST · строки 148–157

```
150 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab);
151 Объявляет — TSharedPtr<FTabManager> TimingProfilerTabManager = WeakTimingProfilerTabManager.Pin();
152 Если (TimingProfilerTabManager.IsValid())
154   Вызывает TimingProfilerTabManager->InsertNewDocumentTab(GameplayInsightsTabs::DocumentTab, InSearchPreference, NewTab)
156 Возвращает NewTab
```

<a id="sym-62477"></a>

## FGameplayInsightsModule::RegisterTimingProfilerLayoutExtensions

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 159 · function

```
void FGameplayInsightsModule::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 159–162

```
161 Вызывает InOutExtender.GetLayoutExtender().ExtendLayout(FTimingProfilerTabs::TimersID, ELayoutExtensionPosition::Before, FTabManager::FTab(GameplayInsightsTabs::DocumentTab, ETabState::ClosedTab))
```

<a id="sym-62478"></a>

## FGameplayInsightsModule::RegisterMenus

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 165 · function

```
void FGameplayInsightsModule::RegisterMenus()
```

AST · строки 165–291

```
167 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
169 Ветка препроцессора — #if OBJECT_PROPERTY_TRACE_ENABLED
171   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("Kismet.SubobjectEditorContextMenu");
173   Объявляет — FToolMenuSection& Section = Menu->AddSection("GameplayInsights", LOCTEXT("GameplayInsights", "Gameplay Insights"));
175   Объявляет — auto GetCheckState = [](const TSharedPtr<SSubobjectEditor>& InSubobjectEditor) { if (InSubobjectEditor->GetNumSelectedNodes() > 0 && FObjectPropertyTrace::IsEnabled()) { TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = InSubobjectEditor->GetSelectedNodes(); int32 TotalObjectCount = SelectedNodes.Num(); int32 RegisteredObjectCount = 0; for (FSubobjectEditorTreeNodePtrType SubobjectNode : SelectedNodes) { const UObject* SelectedComponent = SubobjectNode->GetObject(); if (FObjectPropertyTrace::IsObjectRegistered(SelectedComponent)) { RegisteredObjectCount++; } else { break; } } if (RegisteredObjectCount == TotalObjectCount) { return ECheckBoxState::Checked; } else { return ECheckBoxState::Unchecked; } } return ECheckBoxState::Unchecked; };
209   Объявляет — FToolUIAction Action;
210   Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([&GetCheckState](const FToolMenuContext& InContext) { if (FObjectPropertyTrace::IsEnabled()) { USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>(); TSharedPtr<SSubobjectEditor> SubobjectEditor = ContextObject ? ContextObject->SubobjectEditor.Pin() : nullptr; if (SubobjectEditor.IsValid() && StaticCastSharedPtr<SSubobjectInstanceEditor>(SubobjectEditor)) { ECheckBoxState CheckState = GetCheckState(SubobjectEditor); for(FSubobjectEditorTreeNodePtrType Node : SubobjectEditor->GetSelectedNodes()) { const UObject* SelectedComponent = Node->GetObject(); if(CheckState == ECheckBoxState::Unchecked) { FObjectPropertyTrace::RegisterObject(SelectedComponent); } else { FObjectPropertyTrace::UnregisterObject(SelectedComponent); } } } } })
236   Записывает в Action.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (FObjectPropertyTrace::IsEnabled()) { USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>(); if (ContextObject && ContextObject->SubobjectEditor.IsValid() && StaticCastSharedPtr<SSubobjectInstanceEditor>(ContextObject->SubobjectEditor.Pin())) { TSharedPtr<SSubobjectEditor> SubobjectEditor = ContextObject->SubobjectEditor.Pin(); if (SubobjectEditor.IsValid()) { return SubobjectEditor->GetNumSelectedNodes() > 0; } } } return false; })
253   Записывает в Action.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([&GetCheckState](const FToolMenuContext& InContext) { USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>(); if (ContextObject && StaticCastSharedPtr<SSubobjectInstanceEditor>(ContextObject->SubobjectEditor.Pin())) { TSharedPtr<SSubobjectEditor> SubobjectEditor = ContextObject->SubobjectEditor.Pin(); if (SubobjectEditor.IsValid()) { return GetCheckState(SubobjectEditor); } } return ECheckBoxState::Unchecked; })
268   Записывает в Action.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateLambda([](const FToolMenuContext& InContext) { if (FObjectPropertyTrace::IsEnabled()) { USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>(); if (ContextObject && ContextObject->SubobjectEditor.IsValid() && StaticCastSharedPtr<SSubobjectInstanceEditor>(ContextObject->SubobjectEditor.Pin())) { return true; } } return false; })
282   Объявляет — FToolMenuEntry& Entry = Section.AddMenuEntry( "TraceComponentProperties", LOCTEXT("TraceComponentProperties", "Trace Component Properties"), LOCTEXT("TraceComponentPropertiesTooltip", "Trace the properties of this component to be viewed in Insights"), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton);
```

<a id="sym-62479"></a>

## FGameplayInsightsModule::RegisterMenus::__anon22feb46f0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 176 · function

```
FGameplayInsightsModule::RegisterMenus::__anon22feb46f0402(const TSharedPtr<SSubobjectEditor>& InSubobjectEditor)
```

Лямбда AST · строки 176–207

```
175 Захват лямбды — []
177 Если (InSubobjectEditor->GetNumSelectedNodes() > 0 && FObjectPropertyTrace::IsEnabled())
179   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = InSubobjectEditor->GetSelectedNodes();
180   Объявляет — int32 TotalObjectCount = SelectedNodes.Num();
181   Объявляет — int32 RegisteredObjectCount = 0;
183   Перебор — for (FSubobjectEditorTreeNodePtrType SubobjectNode : SelectedNodes)
185     Объявляет — const UObject* SelectedComponent = SubobjectNode->GetObject();
186     Если (FObjectPropertyTrace::IsObjectRegistered(SelectedComponent))
188       Операция — RegisteredObjectCount++
190     Иначе
192       Выходит из ближайшего цикла или switch — break;
196   Если (RegisteredObjectCount == TotalObjectCount)
198     Возвращает ECheckBoxState::Checked
200   Иначе
202     Возвращает ECheckBoxState::Unchecked
206 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-62480"></a>

## FGameplayInsightsModule::RegisterMenus::__anon22feb46f0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 211 · function

```
FGameplayInsightsModule::RegisterMenus::__anon22feb46f0502(const FToolMenuContext& InContext)
```

Лямбда AST · строки 211–235

```
210 Захват лямбды — [&GetCheckState]
212 Если (FObjectPropertyTrace::IsEnabled())
214   Объявляет — USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>();
215   Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = ContextObject ? ContextObject->SubobjectEditor.Pin() : nullptr;
217   Если (SubobjectEditor.IsValid() && StaticCastSharedPtr<SSubobjectInstanceEditor>(SubobjectEditor))
219     Объявляет — ECheckBoxState CheckState = GetCheckState(SubobjectEditor);
221     Перебор — for(FSubobjectEditorTreeNodePtrType Node : SubobjectEditor->GetSelectedNodes())
223       Объявляет — const UObject* SelectedComponent = Node->GetObject();
224       Если (CheckState == ECheckBoxState::Unchecked)
226         Вызывает FObjectPropertyTrace::RegisterObject(SelectedComponent)
228       Иначе
230         Вызывает FObjectPropertyTrace::UnregisterObject(SelectedComponent)
```

<a id="sym-62481"></a>

## FGameplayInsightsModule::RegisterMenus::__anon22feb46f0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 237 · function

```
FGameplayInsightsModule::RegisterMenus::__anon22feb46f0602(const FToolMenuContext& InContext)
```

Лямбда AST · строки 237–252

```
236 Захват лямбды — []
238 Если (FObjectPropertyTrace::IsEnabled())
240   Объявляет — USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>();
241   Если (ContextObject && ContextObject->SubobjectEditor.IsValid() && StaticCastSharedPtr<SSubobjectInstanceEditor>(ContextObject->SubobjectEditor.Pin()))
243     Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = ContextObject->SubobjectEditor.Pin();
244     Если (SubobjectEditor.IsValid())
246       Возвращает SubobjectEditor->GetNumSelectedNodes() > 0
251 Возвращает false
```

<a id="sym-62482"></a>

## FGameplayInsightsModule::RegisterMenus::__anon22feb46f0702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 254 · function

```
FGameplayInsightsModule::RegisterMenus::__anon22feb46f0702(const FToolMenuContext& InContext)
```

Лямбда AST · строки 254–267

```
253 Захват лямбды — [&GetCheckState]
255 Объявляет — USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>();
256 Если (ContextObject && StaticCastSharedPtr<SSubobjectInstanceEditor>(ContextObject->SubobjectEditor.Pin()))
258   Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = ContextObject->SubobjectEditor.Pin();
260   Если (SubobjectEditor.IsValid())
262     Возвращает GetCheckState(SubobjectEditor)
266 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-62483"></a>

## FGameplayInsightsModule::RegisterMenus::__anon22feb46f0802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 269 · function

```
FGameplayInsightsModule::RegisterMenus::__anon22feb46f0802(const FToolMenuContext& InContext)
```

Лямбда AST · строки 269–280

```
268 Захват лямбды — []
270 Если (FObjectPropertyTrace::IsEnabled())
272   Объявляет — USubobjectEditorMenuContext* ContextObject = InContext.FindContext<USubobjectEditorMenuContext>();
273   Если (ContextObject && ContextObject->SubobjectEditor.IsValid() && StaticCastSharedPtr<SSubobjectInstanceEditor>(ContextObject->SubobjectEditor.Pin()))
275     Возвращает true
279 Возвращает false
```

<a id="sym-62484"></a>

## FGameplayInsightsModule::EnableObjectPropertyTrace

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 293 · function

```
void FGameplayInsightsModule::EnableObjectPropertyTrace(UObject * Object,bool bEnable)
```

AST · строки 293–305

```
295 Ветка препроцессора — #if OBJECT_PROPERTY_TRACE_ENABLED
296   Если (bEnable)
298     Вызывает FObjectPropertyTrace::RegisterObject(Object)
300   Иначе
302     Вызывает FObjectPropertyTrace::UnregisterObject(Object)
```

<a id="sym-62485"></a>

## FGameplayInsightsModule::IsObjectPropertyTraceEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 307 · function

```
bool FGameplayInsightsModule::IsObjectPropertyTraceEnabled(UObject * Object)
```

AST · строки 307–314

```
309 Ветка препроцессора — #if OBJECT_PROPERTY_TRACE_ENABLED
310   Возвращает FObjectPropertyTrace::IsObjectRegistered(Object)
311   Ветка препроцессора — #else
312     Возвращает false
```

<a id="sym-62486"></a>

## IMPLEMENT_MODULE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.cpp, строка 318 · prototype

```
IMPLEMENT_MODULE(FGameplayInsightsModule,GameplayInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-62487"></a>

## FGameplayInsightsModule::StartupModule

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 27 · prototype

```
void FGameplayInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0063.md#sym-62471)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-62488"></a>

## FGameplayInsightsModule::ShutdownModule

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 28 · prototype

```
void FGameplayInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0063.md#sym-62475)

<a id="sym-62489"></a>

## FGameplayInsightsModule::EnableObjectPropertyTrace

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 31 · prototype

```
void FGameplayInsightsModule::EnableObjectPropertyTrace(UObject * Object,bool bEnable=true)
```

[Разбор связанной реализации](symbols-0063.md#sym-62484)

<a id="sym-62490"></a>

## FGameplayInsightsModule::IsObjectPropertyTraceEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 32 · prototype

```
bool FGameplayInsightsModule::IsObjectPropertyTraceEnabled(UObject * Object)
```

[Разбор связанной реализации](symbols-0063.md#sym-62485)

<a id="sym-62491"></a>

## FGameplayInsightsModule::StartTrace

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 33 · function

```
void FGameplayInsightsModule::StartTrace()
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-62492"></a>

## FGameplayInsightsModule::SpawnTimingProfilerDocumentTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 37 · prototype

```
TSharedRef<SDockTab> FGameplayInsightsModule::SpawnTimingProfilerDocumentTab(const FTabManager::FSearchPreference & InSearchPreference)
```

[Разбор связанной реализации](symbols-0063.md#sym-62476)

Комментарий исходника

```
Spawn a document tab
```

<a id="sym-62493"></a>

## FGameplayInsightsModule::RegisterTimingProfilerLayoutExtensions

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 40 · prototype

```
void FGameplayInsightsModule::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0063.md#sym-62477)

<a id="sym-62494"></a>

## FGameplayInsightsModule::RegisterMenus

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsModule.h, строка 42 · prototype

```
void FGameplayInsightsModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0063.md#sym-62478)

<a id="sym-62495"></a>

## FGameplayInsightsStyle::FGameplayInsightsStyle

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsStyle.h, строка 14 · function

```
FGameplayInsightsStyle::FGameplayInsightsStyle()
```

AST · строки 14–57

```
15 Инициализирует — : FSlateStyleSet("GameplayInsightsStyle") , SelectionColor_LinearRef(MakeShareable(new FLinearColor( 0.728f, 0.364f, 0.003f))) , SelectionColor_Pressed_LinearRef(MakeShareable(new FLinearColor( 0.701f, 0.225f, 0.003f))) , SelectionColor(SelectionColor_LinearRef) , SelectionColor_Pressed(SelectionColor_Pressed_LinearRef)
21 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
22 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
24 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
25 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
26 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
27 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Animation/GameplayInsights/Content"))
29 Объявляет — const FSlateColor DefaultForeground(FLinearColor(0.72f, 0.72f, 0.72f, 1.f));
31 Вызывает Set("AnimationInsights.TabIcon", new IMAGE_BRUSH_SVG("AnimationProfiler", Icon16x16))
33 Вызывает Set("SchematicViewRootLeft", new BOX_BRUSH("SchematicViewRootLeft", FMargin(4/16.0f, 8.0f/16.0f, 4/16.0f, 4/16.0f)))
34 Вызывает Set("SchematicViewRootMid", new BOX_BRUSH("SchematicViewRootMid", FMargin(4/16.0f, 8.0f/16.0f, 4/16.0f, 4/16.0f)))
36 Вызывает Set("SchematicViewViewButton", FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(BOX_BRUSH("RoundedSelection_16x", 4.0f/16.0f, SelectionColor)) .SetPressed(BOX_BRUSH("RoundedSelection_16x", 4.0f/16.0f, SelectionColor_Pressed)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1)) )
44 Вызывает Set("SchematicViewViewButtonIcon", new IMAGE_BRUSH("view_button", Icon20x20))
46 Вызывает Set("TransportControls.HyperlinkSpinBox", FSpinBoxStyle() .SetTextPadding(FMargin(0)) .SetBackgroundBrush(BORDER_BRUSH("HyperlinkDotted", FMargin(0, 0, 0, 3 / 16.0f), FSlateColor::UseSubduedForeground())) .SetHoveredBackgroundBrush(FSlateNoResource()) .SetInactiveFillBrush(FSlateNoResource()) .SetActiveFillBrush(FSlateNoResource()) .SetForegroundColor(FSlateColor::UseSubduedForeground()) .SetArrowsImage(FSlateNoResource()) )
56 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-62496"></a>

## FGameplayInsightsStyle::Get

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsStyle.h, строка 59 · function

```
FGameplayInsightsStyle & FGameplayInsightsStyle::Get()
```

Границы Ctags · строки 59–63

```
61 Объявляет — static FGameplayInsightsStyle Inst;
62 Возвращает Inst
```

<a id="sym-62497"></a>

## FGameplayInsightsStyle::~FGameplayInsightsStyle

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayInsightsStyle.h, строка 65 · function

```
FGameplayInsightsStyle::~FGameplayInsightsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-62498"></a>

## FindBlueprintClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 21 · function

```
UClass * FindBlueprintClass(const FString & TargetNameRaw)
```

AST · строки 21–55

```
23 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
24 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
25 Если (AssetRegistry.IsLoadingAssets())
27   Вызывает AssetRegistry.SearchAllAssets(true)
30 Объявляет — FString TargetName = TargetNameRaw;
31 Вызывает TargetName.RemoveFromEnd(TEXT("_C"), ESearchCase::CaseSensitive)
33 Объявляет — FARFilter Filter;
34 Записывает в Filter.bRecursiveClasses значение true
35 Вызывает Filter.ClassPaths.Add(UBlueprintCore::StaticClass()->GetClassPathName())
39 Объявляет — UClass* FoundClass = nullptr;
40 Вызывает AssetRegistry.EnumerateAssets(Filter, [&FoundClass, TargetName](const FAssetData& AssetData) { if ((AssetData.AssetName.ToString() == TargetName) || (AssetData.GetObjectPathString() == TargetName)) { if (UBlueprint* BP = Cast<UBlueprint>(AssetData.GetAsset())) { FoundClass = BP->GeneratedClass; return false; } } return true; })
54 Возвращает FoundClass
```

<a id="sym-62499"></a>

## FindBlueprintClass::__anon6837812b0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 41 · function

```
FindBlueprintClass::__anon6837812b0102(const FAssetData& AssetData)
```

Лямбда AST · строки 41–52

```
40 Захват лямбды — [&FoundClass, TargetName]
42 Если ((AssetData.AssetName.ToString() == TargetName) || (AssetData.GetObjectPathString() == TargetName))
44   Если (UBlueprint* BP = Cast<UBlueprint>(AssetData.GetAsset()))
46     Записывает в FoundClass значение BP->GeneratedClass
47     Возвращает false
51 Возвращает true
```

<a id="sym-62500"></a>

## FindTypeByPathName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 59 · function

```
UStruct * FindTypeByPathName(const FString & RawTargetPathName,const bool bCheckBlueprintClasses)
```

AST · строки 59–106

```
61 Объявляет — FString TargetName = RawTargetPathName;
64 Объявляет — bool bIsValidClassName = true;
65 Если (TargetName.IsEmpty() || TargetName.Contains(TEXT(" ")))
67   Записывает в bIsValidClassName значение false
69 Иначе
69   Если (!FPackageName::IsShortPackageName(TargetName))
71     Если (TargetName.Contains(TEXT(".")))
74       Записывает в TargetName значение FPackageName::ExportTextPathToObjectPath(TargetName)
76       Объявляет — FString PackageName;
77       Объявляет — FString ObjectName;
78       Вызывает TargetName.Split(TEXT("."), &PackageName, &ObjectName)
80       Объявляет — constexpr bool bIncludeReadOnlyRoots = true;
81       Объявляет — FText Reason;
82       Если (!FPackageName::IsValidLongPackageName(PackageName, bIncludeReadOnlyRoots, &Reason))
84         Записывает в bIsValidClassName значение false
87     Иначе
89       Записывает в bIsValidClassName значение false
93 Объявляет — UStruct* ResultClass = nullptr;
94 Если (bIsValidClassName)
96   Записывает в ResultClass значение FindObject<UStruct>(nullptr, *TargetName)
100 Если (ResultClass == nullptr && bCheckBlueprintClasses)
102   Записывает в ResultClass значение FindBlueprintClass(TargetName)
105 Возвращает ResultClass
```

<a id="sym-62501"></a>

## FGameplayProvider::FGameplayProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 114 · function

```
FGameplayProvider::FGameplayProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 114–122

```
115 Инициализирует — : Session(InSession) , TransformTimeline(InSession.GetLinearAllocator()) , EndPlayEvent(nullptr) , PawnPossession(InSession.GetLinearAllocator()) , ObjectLifetimes(InSession.GetLinearAllocator()) , ObjectRecordingLifetimes(InSession.GetLinearAllocator())
121 Пустое тело функции.
```

<a id="sym-62502"></a>

## FGameplayProvider::ReadObjectEventsTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 124 · function

```
bool FGameplayProvider::ReadObjectEventsTimeline(const RewindDebugger::FObjectId & InObjectId,TFunctionRef<void (const ObjectEventsTimeline &)> Callback) const
```

AST · строки 124–139

```
126 Вызывает ReadAccessCheck()
128 Объявляет — const uint32* IndexPtr = ObjectIdToEventTimelines.Find(InObjectId);
129 Если (IndexPtr != nullptr)
131   Если (*IndexPtr < static_cast<uint32>(EventTimelines.Num()))
133     Вызывает Callback(*EventTimelines[*IndexPtr])
134     Возвращает true
138 Возвращает false
```

<a id="sym-62503"></a>

## FGameplayProvider::ReadObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 141 · function

```
bool FGameplayProvider::ReadObjectEvent(const RewindDebugger::FObjectId & InObjectId,uint64 InMessageId,TFunctionRef<void (const FObjectEventMessage &)> Callback) const
```

AST · строки 141–152

```
143 Вызывает ReadAccessCheck()
145 Возвращает ReadObjectEventsTimeline(InObjectId, [&Callback, &InMessageId](const ObjectEventsTimeline& InTimeline) { if (InMessageId < InTimeline.GetEventCount()) { Callback(InTimeline.GetEvent(InMessageId)); } })
```

<a id="sym-62504"></a>

## FGameplayProvider::ReadObjectEvent::__anon6837812b0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 146 · function

```
FGameplayProvider::ReadObjectEvent::__anon6837812b0202(const ObjectEventsTimeline& InTimeline)
```

Лямбда AST · строки 146–151

```
145 Захват лямбды — [&Callback, &InMessageId]
147 Если (InMessageId < InTimeline.GetEventCount())
149   Вызывает Callback(InTimeline.GetEvent(InMessageId))
```

<a id="sym-62505"></a>

## FGameplayProvider::ReadObjectPropertiesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 154 · function

```
bool FGameplayProvider::ReadObjectPropertiesTimeline(const uint64 InObjectId,TFunctionRef<void (const ObjectPropertiesTimeline &)> Callback) const
```

AST · строки 154–169

```
156 Вызывает ReadAccessCheck()
158 Объявляет — const uint32* IndexPtr = ObjectIdToPropertiesStorage.Find(InObjectId);
159 Если (IndexPtr != nullptr)
161   Если (*IndexPtr < static_cast<uint32>(ObjectIdToPropertiesStorage.Num()))
163     Вызывает Callback(*PropertiesStorage[*IndexPtr]->Timeline)
164     Возвращает true
168 Возвращает false
```

<a id="sym-62506"></a>

## FGameplayProvider::ReadObjectPropertiesStorage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 171 · function

```
bool FGameplayProvider::ReadObjectPropertiesStorage(const uint64 InObjectId,const FObjectPropertiesMessage & InMessage,TFunctionRef<void (const TConstArrayView<FObjectPropertyValue> &)> Callback) const
```

AST · строки 171–187

```
173 Вызывает ReadAccessCheck()
175 Объявляет — const uint32* IndexPtr = ObjectIdToPropertiesStorage.Find(InObjectId);
176 Если (IndexPtr != nullptr)
178   Если (*IndexPtr < static_cast<uint32>(ObjectIdToPropertiesStorage.Num()))
180     Объявляет — const TSharedRef<FObjectPropertiesStorage> Storage = PropertiesStorage[*IndexPtr];
181     Вызывает Callback(MakeArrayView(Storage->Values.GetData() + InMessage.PropertyValueStartIndex, InMessage.PropertyValueEndIndex - InMessage.PropertyValueStartIndex))
182     Возвращает true
186 Возвращает false
```

<a id="sym-62507"></a>

## FGameplayProvider::EnumerateObjectPropertyValues

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 189 · function

```
void FGameplayProvider::EnumerateObjectPropertyValues(const uint64 InObjectId,const FObjectPropertiesMessage & InMessage,TFunctionRef<void (const FObjectPropertyValue &)> Callback) const
```

AST · строки 189–205

```
191 Вызывает ReadAccessCheck()
193 Объявляет — const uint32* IndexPtr = ObjectIdToPropertiesStorage.Find(InObjectId);
194 Если (IndexPtr != nullptr)
196   Если (*IndexPtr < static_cast<uint32>(ObjectIdToPropertiesStorage.Num()))
198     Объявляет — TSharedRef<FObjectPropertiesStorage> Storage = PropertiesStorage[*IndexPtr];
199     Цикл — for (int64 ValueIndex = InMessage.PropertyValueStartIndex; ValueIndex < InMessage.PropertyValueEndIndex; ++ValueIndex)
201       Вызывает Callback(Storage->Values[ValueIndex])
```

<a id="sym-62508"></a>

## FGameplayProvider::EnumerateObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 207 · function

```
void FGameplayProvider::EnumerateObjects(TFunctionRef<void (const FObjectInfo &)> Callback) const
```

AST · строки 207–215

```
209 Вызывает ReadAccessCheck()
211 Перебор — for (const FObjectInfo& ObjectInfo : ObjectInfos)
213   Вызывает Callback(ObjectInfo)
```

<a id="sym-62509"></a>

## FGameplayProvider::EnumerateObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 217 · function

```
void FGameplayProvider::EnumerateObjects(double StartTime,double EndTime,TFunctionRef<void (const FObjectInfo &)> Callback) const
```

AST · строки 217–231

```
219 Вызывает ReadAccessCheck()
221 Вызывает ObjectLifetimes.EnumerateEvents(StartTime, EndTime, [this, Callback](double InStartTime, double InEndTime, uint32 InDepth, const FObjectExistsMessage& ExistsMessage) { checkSlow(ObjectIdToIndexMap.Contains(ExistsMessage.ObjectId)); if (const int32* ObjectInfoIndex = ObjectIdToIndexMap.Find(ExistsMessage.ObjectId)) { Callback(ObjectInfos[*ObjectInfoIndex]); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62510"></a>

## FGameplayProvider::EnumerateObjects::__anon6837812b0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 223 · function

```
FGameplayProvider::EnumerateObjects::__anon6837812b0302(double InStartTime, double InEndTime, uint32 InDepth, const FObjectExistsMessage& ExistsMessage)
```

Лямбда AST · строки 223–230

```
222 Захват лямбды — [this, Callback]
224 Вызывает checkSlow(ObjectIdToIndexMap.Contains(ExistsMessage.ObjectId))
225 Если (const int32* ObjectInfoIndex = ObjectIdToIndexMap.Find(ExistsMessage.ObjectId))
227   Вызывает Callback(ObjectInfos[*ObjectInfoIndex])
229 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62511"></a>

## FGameplayProvider::EnumerateWorlds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 233 · function

```
void FGameplayProvider::EnumerateWorlds(TFunctionRef<void (const FWorldInfo &)> Callback) const
```

AST · строки 233–241

```
235 Вызывает ReadAccessCheck()
237 Перебор — for (const FWorldInfo& WorldInfo : WorldInfos)
239   Вызывает Callback(WorldInfo)
```

<a id="sym-62512"></a>

## FGameplayProvider::FindPropertyValueFromStorageIndex

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 243 · function

```
const FObjectPropertyValue * FGameplayProvider::FindPropertyValueFromStorageIndex(const uint64 InObjectId,int64 InStorageIndex) const
```

AST · строки 243–262

```
245 Вызывает ReadAccessCheck()
247 Объявляет — const uint32* IndexPtr = ObjectIdToPropertiesStorage.Find(InObjectId);
248 Если (IndexPtr != nullptr)
250   Если (*IndexPtr < static_cast<uint32>(ObjectIdToPropertiesStorage.Num()))
252     Объявляет — const TSharedRef<FObjectPropertiesStorage> Storage = PropertiesStorage[*IndexPtr];
254     Если (Storage->Values.IsValidIndex(InStorageIndex))
256       Возвращает &Storage->Values[InStorageIndex]
261 Возвращает nullptr
```

<a id="sym-62513"></a>

## FGameplayProvider::EnumerateSubobjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 264 · function

```
void FGameplayProvider::EnumerateSubobjects(const RewindDebugger::FObjectId & InObjectId,TFunctionRef<void (const RewindDebugger::FObjectId & SubObjectId)> Callback) const
```

AST · строки 264–274

```
266 Вызывает ReadAccessCheck()
267 Объявляет — TArray<RewindDebugger::FObjectId, TInlineAllocator<32>> SubObjectIds;
268 Вызывает ObjectHierarchy.MultiFind(InObjectId, SubObjectIds)
270 Перебор — for (const RewindDebugger::FObjectId& SubObjectId : SubObjectIds)
272   Вызывает Callback(SubObjectId)
```

<a id="sym-62514"></a>

## FGameplayProvider::FindClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 277 · function

```
const FClassInfo * FGameplayProvider::FindClassInfo(uint64 InClassId) const
```

AST · строки 277–288

```
279 Вызывает ReadAccessCheck()
281 Объявляет — const int32* ClassIndex = ClassIdToIndexMap.Find(InClassId);
282 Если (ClassIndex != nullptr)
284   Возвращает &ClassInfos[*ClassIndex]
287 Возвращает nullptr
```

<a id="sym-62515"></a>

## FGameplayProvider::FindType

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 290 · function

```
const UStruct * FGameplayProvider::FindType(uint64 InTypeId,bool bSearchBlueprints) const
```

AST · строки 290–301

```
292 Ветка препроцессора — #if WITH_EDITOR
293   Если (const FClassInfo* ClassInfo = FindClassInfo(InTypeId))
295     Возвращает FindTypeByPathName(ClassInfo->PathName, bSearchBlueprints)
297   Возвращает nullptr
298   Ветка препроцессора — #else
299     Возвращает nullptr
```

<a id="sym-62516"></a>

## FGameplayProvider::FindClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 303 · function

```
const FClassInfo * FGameplayProvider::FindClassInfo(const TCHAR * InClassPath) const
```

AST · строки 303–314

```
305 Вызывает ReadAccessCheck()
307 Объявляет — const int32* ClassIndex = ClassPathNameToIndexMap.Find(InClassPath);
308 Если (ClassIndex != nullptr)
310   Возвращает &ClassInfos[*ClassIndex]
313 Возвращает nullptr
```

<a id="sym-62517"></a>

## FGameplayProvider::IsSubClassOf

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 316 · function

```
bool FGameplayProvider::IsSubClassOf(uint64 InSubClassId,uint64 InParentClassId) const
```

AST · строки 316–340

```
318 Вызывает ReadAccessCheck()
320 Объявляет — uint64 ClassId = InSubClassId;
321 Цикл с условием — while (true)
323   Если (ClassId == InParentClassId)
325     Возвращает true
327   Иначе
329     Объявляет — const FClassInfo& ClassInfo = GetClassInfo(ClassId);
330     Если (ClassInfo.SuperId != 0)
332       Записывает в ClassId значение ClassInfo.SuperId
334     Иначе
336       Возвращает false
```

<a id="sym-62518"></a>

## FGameplayProvider::FindObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 342 · function

```
const FObjectInfo * FGameplayProvider::FindObjectInfo(uint64 InObjectId) const
```

Возвращает результат FindObjectInfo с аргументами RewindDebugger::FObjectId{InObjectId}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает FindObjectInfo(RewindDebugger::FObjectId{InObjectId})
```

<a id="sym-62519"></a>

## FGameplayProvider::FindObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 347 · function

```
const FObjectInfo * FGameplayProvider::FindObjectInfo(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 347–358

```
349 Вызывает ReadAccessCheck()
351 Объявляет — const int32* ObjectIndex = ObjectIdToIndexMap.Find(InObjectId);
352 Если (ObjectIndex != nullptr)
354   Возвращает &ObjectInfos[*ObjectIndex]
357 Возвращает nullptr
```

<a id="sym-62520"></a>

## FGameplayProvider::FindWorldInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 360 · function

```
const FWorldInfo * FGameplayProvider::FindWorldInfo(const uint64 InObjectId) const
```

AST · строки 360–371

```
362 Вызывает ReadAccessCheck()
364 Объявляет — const int32* WorldIndex = WorldIdToIndexMap.Find(InObjectId);
365 Если (WorldIndex != nullptr)
367   Возвращает &WorldInfos[*WorldIndex]
370 Возвращает nullptr
```

<a id="sym-62521"></a>

## FGameplayProvider::FindWorldInfoFromObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 373 · function

```
const FWorldInfo * FGameplayProvider::FindWorldInfoFromObject(const uint64 InObjectId) const
```

AST · строки 373–391

```
375 Если (const FClassInfo* WorldClass = FindClassInfo(TEXT("/Script/Engine.World")))
378   Объявляет — const FObjectInfo* ObjectInfo = FindObjectInfo(InObjectId);
379   Цикл с условием — while (ObjectInfo != nullptr)
381     Если (ObjectInfo->ClassId == WorldClass->Id)
383       Возвращает FindWorldInfo(ObjectInfo->GetUObjectId())
386     Записывает в ObjectInfo значение FindObjectInfo(ObjectInfo->GetOuterId())
390 Возвращает nullptr
```

<a id="sym-62522"></a>

## FGameplayProvider::IsWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 393 · function

```
bool FGameplayProvider::IsWorld(const uint64 InObjectId) const
```

AST · строки 393–404

```
395 Если (const FClassInfo* WorldClass = FindClassInfo(TEXT("/Script/Engine.World")))
397   Если (const FObjectInfo* ObjectInfo = FindObjectInfo(InObjectId))
399     Возвращает ObjectInfo->ClassId == WorldClass->Id
403 Возвращает false
```

<a id="sym-62523"></a>

## FGameplayProvider::GetClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 406 · function

```
const FClassInfo & FGameplayProvider::GetClassInfo(uint64 InClassId) const
```

Границы Ctags · строки 406–416

```
408 Если (const FClassInfo* ClassInfo = FindClassInfo(InClassId))
410   Возвращает *ClassInfo
413 Объявляет — static FText UnknownText(LOCTEXT("Unknown", "Unknown"));
414 Объявляет — static FClassInfo DefaultClassInfo = { 0, 0, *UnknownText.ToString(), *UnknownText.ToString() };
415 Возвращает DefaultClassInfo
```

<a id="sym-62524"></a>

## FGameplayProvider::GetClassInfoFromObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 418 · function

```
const FClassInfo & FGameplayProvider::GetClassInfoFromObject(const uint64 InObjectId) const
```

Границы Ctags · строки 418–431

```
420 Если (const FObjectInfo* ObjectInfo = FindObjectInfo(InObjectId))
422   Если (const FClassInfo* ClassInfo = FindClassInfo(ObjectInfo->ClassId))
424     Возвращает *ClassInfo
428 Объявляет — static FText UnknownText(LOCTEXT("Unknown", "Unknown"));
429 Объявляет — static FClassInfo DefaultClassInfo = { 0, 0, *UnknownText.ToString(), *UnknownText.ToString() };
430 Возвращает DefaultClassInfo
```

<a id="sym-62525"></a>

## FGameplayProvider::GetObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 433 · function

```
const FObjectInfo & FGameplayProvider::GetObjectInfo(uint64 InObjectId) const
```

Возвращает результат GetObjectInfo с аргументами RewindDebugger::FObjectId{InObjectId}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 433–436

```
435 Возвращает GetObjectInfo(RewindDebugger::FObjectId{InObjectId})
```

<a id="sym-62526"></a>

## FGameplayProvider::GetObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 438 · function

```
const FObjectInfo & FGameplayProvider::GetObjectInfo(const RewindDebugger::FObjectId & InObjectId) const
```

Границы Ctags · строки 438–455

```
440 Если (const FObjectInfo* ObjectInfo = FindObjectInfo(InObjectId))
442   Возвращает *ObjectInfo
445 Объявляет — static FText UnknownText(LOCTEXT("Unknown", "Unknown"));
446 Объявляет — static FObjectInfo DefaultObjectInfo = { RewindDebugger::FObjectId() , RewindDebugger::FObjectId() , /*ClassId*/0 , *UnknownText.ToString() , *UnknownText.ToString() , EObjectInfoFlags::None };
454 Возвращает DefaultObjectInfo
```

<a id="sym-62527"></a>

## FGameplayProvider::GetPropertyName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 457 · function

```
const TCHAR * FGameplayProvider::GetPropertyName(uint32 InPropertyStringId) const
```

AST · строки 457–467

```
459 Вызывает ReadAccessCheck()
460 Если (const TCHAR* const* FoundString = PropertyStrings.Find(InPropertyStringId))
462   Возвращает *FoundString
465 Объявляет — static FText UnknownText(LOCTEXT("Unknown", "Unknown"));
466 Возвращает *UnknownText.ToString()
```

<a id="sym-62528"></a>

## FGameplayProvider::AppendClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 469 · function

```
void FGameplayProvider::AppendClass(uint64 InClassId,uint64 InSuperId,const TCHAR * InClassName,const TCHAR * InClassPathName)
```

AST · строки 469–490

```
471 Вызывает EditAccessCheck()
473 Записывает в bHasAnyData значение true
475 Если (ClassIdToIndexMap.Find(InClassId) == nullptr)
477   Объявляет — const TCHAR* NewClassName = Session.StoreString(InClassName);
478   Объявляет — const TCHAR* NewClassPathName = Session.StoreString(InClassPathName);
480   Объявляет — FClassInfo NewClassInfo;
481   Записывает в NewClassInfo.Id значение InClassId
482   Записывает в NewClassInfo.SuperId значение InSuperId
483   Записывает в NewClassInfo.Name значение NewClassName
484   Записывает в NewClassInfo.PathName значение NewClassPathName
486   Объявляет — int32 NewClassInfoIndex = ClassInfos.Add(NewClassInfo);
487   Вызывает ClassIdToIndexMap.Add(InClassId, NewClassInfoIndex)
488   Вызывает ClassPathNameToIndexMap.Add(NewClassPathName, NewClassInfoIndex)
```

<a id="sym-62529"></a>

## FGameplayProvider::AppendObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 492 · function

```
void FGameplayProvider::AppendObject(const RewindDebugger::FObjectId & InObjectId,const RewindDebugger::FObjectId & InOuterId,uint64 InClassId,const TCHAR * InObjectName,const TCHAR * InObjectPathName,EObjectInfoFlags Flags)
```

AST · строки 492–507

```
494 Вызывает EditAccessCheck()
496 Записывает в bHasAnyData значение true
498 Если (ObjectIdToIndexMap.Find(InObjectId) == nullptr)
500   Объявляет — const TCHAR* NewObjectName = Session.StoreString(InObjectName);
501   Объявляет — const TCHAR* NewObjectPathName = Session.StoreString(InObjectPathName);
503   Вызывает ObjectIdToIndexMap.Add(InObjectId, ObjectInfos.Add({ InObjectId, InOuterId, InClassId, NewObjectName, NewObjectPathName, Flags }))
505   Вызывает ObjectHierarchy.AddUnique(InOuterId, InObjectId)
```

<a id="sym-62530"></a>

## FGameplayProvider::AppendObjectTransform

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 509 · function

```
void FGameplayProvider::AppendObjectTransform(uint64 InObjectId,double InProfileTime,double InRecordingTime,const FTransform & Transform)
```

AST · строки 509–521

```
511 Вызывает EditAccessCheck()
513 Записывает в bHasAnyData значение true
515 Объявляет — FObjectTransformMessage Message;
516 Записывает в Message.ObjectId значение InObjectId
517 Записывает в Message.RecordingTime значение InRecordingTime
518 Записывает в Message.Transform значение Transform
520 Вызывает TransformTimeline.AppendEvent(InProfileTime, Message)
```

<a id="sym-62531"></a>

## FGameplayProvider::AppendObjectLifetimeBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 523 · function

```
void FGameplayProvider::AppendObjectLifetimeBegin(const RewindDebugger::FObjectId & InObjectId,double InProfileTime,double InRecordingTime)
```

AST · строки 523–535

```
525 Вызывает EditAccessCheck()
526 Записывает в bHasAnyData значение true
528 Если (InObjectId.IsSet())
530   Объявляет — FObjectExistsMessage Message;
531   Записывает в Message.ObjectId значение InObjectId
532   Вызывает ActiveObjectLifetimes.Add(InObjectId, ObjectLifetimes.AppendBeginEvent(InProfileTime, Message))
533   Вызывает ActiveObjectRecordingLifetimes.Add(InObjectId, ObjectRecordingLifetimes.AppendBeginEvent(InRecordingTime, Message))
```

<a id="sym-62532"></a>

## FGameplayProvider::AppendObjectLifetimeEnd

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 537 · function

```
void FGameplayProvider::AppendObjectLifetimeEnd(const RewindDebugger::FObjectId & InObjectId,double InProfileTime,double InRecordingTime)
```

AST · строки 537–561

```
539 Вызывает EditAccessCheck()
540 Записывает в bHasAnyData значение true
542 Если (const uint64* FoundIndex = ActiveObjectLifetimes.Find(InObjectId))
544   Вызывает ObjectLifetimes.EndEvent(*FoundIndex, InProfileTime)
545   Вызывает ActiveObjectLifetimes.Remove(InObjectId)
548 Если (const uint64* FoundIndex = ActiveObjectRecordingLifetimes.Find(InObjectId))
550   Если (ObjectRecordingLifetimes.GetEventEndTime(*FoundIndex) > InRecordingTime)
552     Вызывает ObjectRecordingLifetimes.EndEvent(*FoundIndex, InRecordingTime)
557 Если (const int32* ObjectInfoIndex = ObjectIdToIndexMap.Find(InObjectId))
559   Вызывает OnObjectEndPlayDelegate.Broadcast(InObjectId.GetMainId(), InProfileTime, ObjectInfos[*ObjectInfoIndex])
```

<a id="sym-62533"></a>

## FGameplayProvider::AppendObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 563 · function

```
void FGameplayProvider::AppendObjectEvent(const RewindDebugger::FObjectId & InObjectId,double InTime,const TCHAR * InEventName)
```

AST · строки 563–607

```
565 Вызывает EditAccessCheck()
567 Записывает в bHasAnyData значение true
570 Если (EndPlayEvent == nullptr)
572   Записывает в EndPlayEvent значение Session.StoreString(TEXT("EndPlay"))
575 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FObjectEventMessage>> Timeline;
576 Объявляет — uint32* IndexPtr = ObjectIdToEventTimelines.Find(InObjectId);
577 Если (IndexPtr != nullptr)
579   Записывает в Timeline значение EventTimelines[*IndexPtr]
581 Иначе
583   Записывает в Timeline значение MakeShared<TraceServices::TPointTimeline<FObjectEventMessage>>(Session.GetLinearAllocator())
584   Вызывает ObjectIdToEventTimelines.Add(InObjectId, EventTimelines.Num())
585   Вызывает EventTimelines.Add(Timeline.ToSharedRef())
588 Объявляет — FObjectEventMessage Message;
589 Записывает в Message.ObjectId значение InObjectId
590 Записывает в Message.Name значение Session.StoreString(InEventName)
593 Если (Message.Name == EndPlayEvent)
595   Если (const int32* ObjectInfoIndex = ObjectIdToIndexMap.Find(InObjectId))
597     Вызывает OnObjectEndPlayDelegate.Broadcast(InObjectId.GetMainId(), InTime, ObjectInfos[*ObjectInfoIndex])
601 Вызывает Timeline->AppendEvent(InTime, Message)
604 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
605 Вызывает Session.UpdateDurationSeconds(InTime)
```

<a id="sym-62534"></a>

## FGameplayProvider::AppendPawnPossess

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 609 · function

```
void FGameplayProvider::AppendPawnPossess(uint64 InControllerId,uint64 InPawnId,double InTime)
```

AST · строки 609–628

```
611 Вызывает EditAccessCheck()
612 Записывает в bHasAnyData значение true
615 Если (const uint64* FoundIndex = ActivePawnPossession.Find(InControllerId))
617   Вызывает PawnPossession.EndEvent(*FoundIndex, InTime)
618   Вызывает ActivePawnPossession.Remove(InControllerId)
621 Если (InPawnId)
623   Объявляет — FPawnPossessMessage Message;
624   Записывает в Message.ControllerId значение InControllerId
625   Записывает в Message.PawnId значение InPawnId
626   Вызывает ActivePawnPossession.Add(InControllerId, PawnPossession.AppendBeginEvent(InTime, Message))
```

<a id="sym-62535"></a>

## FGameplayProvider::FindPossessingController

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 630 · function

```
uint64 FGameplayProvider::FindPossessingController(uint64 PawnId,double Time) const
```

AST · строки 630–644

```
632 Вызывает ReadAccessCheck()
633 Объявляет — uint64 ControllerId = 0;
634 Вызывает PawnPossession.EnumerateEvents(Time, Time, [&ControllerId, PawnId](double StartTime, double EndTime, const FPawnPossessMessage Message) { if (Message.PawnId == PawnId) { ControllerId = Message.ControllerId; return TraceServices::EEventEnumerate::Stop; } return TraceServices::EEventEnumerate::Continue; })
643 Возвращает ControllerId
```

<a id="sym-62536"></a>

## FGameplayProvider::FindPossessingController::__anon6837812b0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 635 · function

```
FGameplayProvider::FindPossessingController::__anon6837812b0402(double StartTime, double EndTime, const FPawnPossessMessage Message)
```

Лямбда AST · строки 635–642

```
634 Захват лямбды — [&ControllerId, PawnId]
636 Если (Message.PawnId == PawnId)
638   Записывает в ControllerId значение Message.ControllerId
639   Возвращает TraceServices::EEventEnumerate::Stop
641 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62537"></a>

## FGameplayProvider::GetObjectTransform

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 646 · function

```
bool FGameplayProvider::GetObjectTransform(uint64 InObjectId,double InStartTime,double InEndTime,FTransform & OutTransform) const
```

AST · строки 646–661

```
648 Вызывает ReadAccessCheck()
649 Объявляет — bool bSuccess = false;
650 Вызывает TransformTimeline.EnumerateEvents(InStartTime, InEndTime, [&OutTransform, InObjectId, &bSuccess](bool bStart, double Time, const FObjectTransformMessage& TransformMessage) { if (TransformMessage.ObjectId == InObjectId) { bSuccess = true; OutTransform = TransformMessage.Transform; } return TraceServices::EEventEnumerate::Continue; })
660 Возвращает bSuccess
```

<a id="sym-62538"></a>

## FGameplayProvider::GetObjectTransform::__anon6837812b0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 651 · function

```
FGameplayProvider::GetObjectTransform::__anon6837812b0502(bool bStart, double Time, const FObjectTransformMessage& TransformMessage)
```

Лямбда AST · строки 651–659

```
650 Захват лямбды — [&OutTransform, InObjectId, &bSuccess]
652 Если (TransformMessage.ObjectId == InObjectId)
654   Записывает в bSuccess значение true
655   Записывает в OutTransform значение TransformMessage.Transform
658 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62539"></a>

## FGameplayProvider::GetObjectTraceLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 663 · function

```
TRange<double> FGameplayProvider::GetObjectTraceLifetime(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 663–675

```
665 Вызывает ReadAccessCheck()
667 Если (const uint64* FoundIndex = ActiveObjectLifetimes.Find(InObjectId))
669   Возвращает TRange<double>(ObjectLifetimes.GetEventStartTime(*FoundIndex), ObjectLifetimes.GetEventEndTime(*FoundIndex))
671 Иначе
673   Возвращает TRange<double>(0, 0)
```

<a id="sym-62540"></a>

## FGameplayProvider::GetObjectRecordingLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 677 · function

```
TRange<double> FGameplayProvider::GetObjectRecordingLifetime(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 677–690

```
679 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGameplayProvider::GetObjectRecordingLifetime)
680 Вызывает ReadAccessCheck()
682 Если (const uint64 *FoundIndex = ActiveObjectRecordingLifetimes.Find(InObjectId))
684   Возвращает TRange<double>(ObjectRecordingLifetimes.GetEventStartTime(*FoundIndex), ObjectRecordingLifetimes.GetEventEndTime(*FoundIndex))
686 Иначе
688   Возвращает TRange<double>(0, 0)
```

<a id="sym-62541"></a>

## FGameplayProvider::ReadViewTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 692 · function

```
void FGameplayProvider::ReadViewTimeline(TFunctionRef<void (const IGameplayProvider::ViewTimeline &)> Callback) const
```

AST · строки 692–700

```
694 Вызывает ReadAccessCheck()
696 Если (ViewTimeline.IsValid())
698   Вызывает Callback(*ViewTimeline)
```

<a id="sym-62542"></a>

## FGameplayProvider::GetRecordingDuration

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 702 · function

```
double FGameplayProvider::GetRecordingDuration() const
```

AST · строки 702–706

```
704 Вызывает ReadAccessCheck()
705 Возвращает RecordingDuration
```

<a id="sym-62543"></a>

## FGameplayProvider::FindIconForClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 708 · function

```
FSlateIcon FGameplayProvider::FindIconForClass(uint64 ClassId) const
```

AST · строки 708–734

```
710 Объявляет — FSlateIcon Icon;
711 Ветка препроцессора — #if WITH_EDITOR
715   Цикл с условием — while (ClassId)
718     Если (const UStruct* FoundType = FindType(ClassId, false))
720       Записывает в Icon значение FSlateIconFinder::FindIconForClass(FoundType)
721       Выходит из ближайшего цикла или switch — break;
724     Объявляет — const FClassInfo& ClassInfo = GetClassInfo(ClassId);
725     Записывает в ClassId значение ClassInfo.SuperId
728   Если (!Icon.IsSet())
730     Записывает в Icon значение FSlateIconFinder::FindIconForClass(UObject::StaticClass())
733 Возвращает Icon
```

<a id="sym-62544"></a>

## FGameplayProvider::AppendView

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 736 · function

```
void FGameplayProvider::AppendView(uint64 InPlayerId,double InTime,const FVector & InPosition,const FRotator & InRotation,float InFov,float InAspectRatio)
```

AST · строки 736–760

```
738 Вызывает EditAccessCheck()
740 Если (!ViewTimeline.IsValid())
742   Записывает в ViewTimeline значение MakeShared<TraceServices::TPointTimeline<FViewMessage>>(Session.GetLinearAllocator())
745 Записывает в bHasAnyData значение true
747 Объявляет — FViewMessage Message;
748 Записывает в Message.PlayerId значение InPlayerId
749 Записывает в Message.Position значение InPosition
750 Записывает в Message.Rotation значение InRotation
751 Записывает в Message.Fov значение InFov
752 Записывает в Message.AspectRatio значение InAspectRatio
754 Вызывает ViewTimeline->AppendEvent(InTime, Message)
757 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
758 Вызывает Session.UpdateDurationSeconds(InTime)
```

<a id="sym-62545"></a>

## FGameplayProvider::AppendWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 762 · function

```
void FGameplayProvider::AppendWorld(uint64 InWorldId,int32 InPIEInstanceId,uint8 InType,uint8 InNetMode,bool bInIsSimulating)
```

AST · строки 762–780

```
764 Вызывает EditAccessCheck()
766 Записывает в bHasAnyData значение true
768 Если (WorldIdToIndexMap.Find(InWorldId) == nullptr)
770   Объявляет — FWorldInfo NewWorldInfo;
771   Записывает в NewWorldInfo.Id значение InWorldId
772   Записывает в NewWorldInfo.PIEInstanceId значение InPIEInstanceId
773   Записывает в NewWorldInfo.Type значение static_cast<FWorldInfo::EType>(InType)
774   Записывает в NewWorldInfo.NetMode значение static_cast<FWorldInfo::ENetMode>(InNetMode)
775   Записывает в NewWorldInfo.bIsSimulating значение bInIsSimulating
777   Объявляет — int32 NewWorldInfoIndex = WorldInfos.Add(NewWorldInfo);
778   Вызывает WorldIdToIndexMap.Add(InWorldId, NewWorldInfoIndex)
```

<a id="sym-62546"></a>

## FGameplayProvider::AppendRecordingInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 782 · function

```
void FGameplayProvider::AppendRecordingInfo(uint64 InWorldId,double InProfileTime,uint32 InRecordingIndex,uint32 InFrameIndex,double InElapsedTime)
```

AST · строки 782–832

```
784 Вызывает EditAccessCheck()
786 Если (!TargetType.IsSet())
788   Записывает в TargetType значение EBuildTargetType::Unknown
790   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
791   Вызывает Session.EnumerateMetadata( [&TargetType = TargetType](const TraceServices::FTraceSessionMetadata& Metadata) { if (Metadata.Name == FName("TargetType")) { TargetType = static_cast<EBuildTargetType>(Metadata.Int64Value); } })
801 Если (const int32* WorldIndex = WorldIdToIndexMap.Find(InWorldId))
803   Если (WorldInfos.IsValidIndex(*WorldIndex))
806     Если (WorldInfos[*WorldIndex].NetMode == FWorldInfo::ENetMode::Standalone || WorldInfos[*WorldIndex].NetMode == FWorldInfo::ENetMode::Client || (TargetType == EBuildTargetType::Server && WorldInfos[*WorldIndex].NetMode == FWorldInfo::ENetMode::DedicatedServer))
811       Объявляет — FRecordingInfoMessage NewRecordingInfo;
812       Записывает в NewRecordingInfo.WorldId значение InWorldId
813       Записывает в NewRecordingInfo.ProfileTime значение InProfileTime
814       Записывает в NewRecordingInfo.RecordingIndex значение InRecordingIndex
815       Записывает в NewRecordingInfo.FrameIndex значение InFrameIndex
816       Записывает в NewRecordingInfo.ElapsedTime значение InElapsedTime
817       Записывает в RecordingDuration значение FMath::Max(RecordingDuration, InElapsedTime)
819       Если (TSharedRef<TraceServices::TPointTimeline<FRecordingInfoMessage>>* ExistingRecording = Recordings.Find(InRecordingIndex))
821         Вызывает (*ExistingRecording)->AppendEvent(InProfileTime, NewRecordingInfo)
823       Иначе
825         Объявляет — TSharedPtr<TraceServices::TPointTimeline<FRecordingInfoMessage>> NewRecording = MakeShared<TraceServices::TPointTimeline<FRecordingInfoMessage>>(Session.GetLinearAllocator());
826         Вызывает NewRecording->AppendEvent(InProfileTime, NewRecordingInfo)
827         Вызывает Recordings.Add(InRecordingIndex, NewRecording.ToSharedRef())
```

<a id="sym-62547"></a>

## FGameplayProvider::AppendRecordingInfo::__anon6837812b0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 793 · function

```
FGameplayProvider::AppendRecordingInfo::__anon6837812b0602(const TraceServices::FTraceSessionMetadata& Metadata)
```

Лямбда AST · строки 793–798

```
792 Захват лямбды — [&TargetType = TargetType]
794 Если (Metadata.Name == FName("TargetType"))
796   Записывает в TargetType значение static_cast<EBuildTargetType>(Metadata.Int64Value)
```

<a id="sym-62548"></a>

## FGameplayProvider::GetRecordingInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 835 · function

```
const FGameplayProvider::RecordingInfoTimeline * FGameplayProvider::GetRecordingInfo(uint32 RecordingId) const
```

AST · строки 835–845

```
837 Вызывает ReadAccessCheck()
839 Если (const TSharedRef<TraceServices::TPointTimeline<FRecordingInfoMessage>>* Recording = Recordings.Find(RecordingId))
841   Возвращает &(*Recording).Get()
844 Возвращает nullptr
```

<a id="sym-62549"></a>

## FGameplayProvider::AppendClassPropertyStringId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 847 · function

```
void FGameplayProvider::AppendClassPropertyStringId(uint32 InStringId,const FStringView & InString)
```

AST · строки 847–856

```
849 Вызывает EditAccessCheck()
851 Записывает в bHasAnyData значение true
853 Объявляет — const TCHAR* StoredString = Session.StoreString(InString);
855 Вызывает PropertyStrings.Add(InStringId, StoredString)
```

<a id="sym-62550"></a>

## FGameplayProvider::AppendPropertiesStart

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 858 · function

```
void FGameplayProvider::AppendPropertiesStart(const uint64 InObjectId,double InTime,uint64 InEventId,double InRecordingTime)
```

AST · строки 858–887

```
860 Вызывает EditAccessCheck()
862 Записывает в bHasAnyData значение true
863 Записывает в bHasObjectProperties значение true
865 Объявляет — TSharedPtr<FObjectPropertiesStorage> Storage;
866 Объявляет — uint32* IndexPtr = ObjectIdToPropertiesStorage.Find(InObjectId);
867 Если (IndexPtr != nullptr)
869   Записывает в Storage значение PropertiesStorage[*IndexPtr]
871 Иначе
873   Записывает в Storage значение MakeShared<FObjectPropertiesStorage>()
874   Записывает в Storage->Timeline значение MakeShared<TraceServices::TIntervalTimeline<FObjectPropertiesMessage>>(Session.GetLinearAllocator())
875   Вызывает ObjectIdToPropertiesStorage.Add(InObjectId, PropertiesStorage.Num())
876   Вызывает PropertiesStorage.Add(Storage.ToSharedRef())
879 Записывает в Storage->OpenEventId значение InEventId
880 Записывает в Storage->OpenStartTime значение InTime
882 Объявляет — FObjectPropertiesMessage& Message = Storage->OpenEvent;
883 Записывает в Message.PropertyValueStartIndex значение Storage->Values.Num()
884 Записывает в Message.PropertyValueEndIndex значение Storage->Values.Num()
885 Записывает в Message.ProfileTime значение InTime
886 Записывает в Message.ElapsedTime значение InRecordingTime
```

<a id="sym-62551"></a>

## FGameplayProvider::AppendPropertiesEnd

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 889 · function

```
void FGameplayProvider::AppendPropertiesEnd(const uint64 InObjectId,double InTime)
```

AST · строки 889–917

```
891 Вызывает EditAccessCheck()
893 Записывает в bHasAnyData значение true
894 Записывает в bHasObjectProperties значение true
896 Объявляет — TSharedPtr<FObjectPropertiesStorage> Storage;
897 Объявляет — uint32* IndexPtr = ObjectIdToPropertiesStorage.Find(InObjectId);
898 Если (IndexPtr != nullptr)
900   Записывает в Storage значение PropertiesStorage[*IndexPtr]
902 Иначе
904   Записывает в Storage значение MakeShared<FObjectPropertiesStorage>()
905   Записывает в Storage->Timeline значение MakeShared<TraceServices::TIntervalTimeline<FObjectPropertiesMessage>>(Session.GetLinearAllocator())
906   Вызывает ObjectIdToPropertiesStorage.Add(InObjectId, PropertiesStorage.Num())
907   Вызывает PropertiesStorage.Add(Storage.ToSharedRef())
910 Если (Storage->OpenEventId != 0)
912   Объявляет — uint64 EventIndex = Storage->Timeline->AppendBeginEvent(Storage->OpenStartTime, Storage->OpenEvent);
913   Вызывает Storage->Timeline->EndEvent(EventIndex, InTime)
915   Записывает в Storage->OpenEventId значение 0
```

<a id="sym-62552"></a>

## FGameplayProvider::AppendPropertyValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 919 · function

```
void FGameplayProvider::AppendPropertyValue(const uint64 InObjectId,double InTime,uint64 InEventId,int32 InParentId,uint32 InTypeStringId,uint32 InNameId,uint32 InParentNameId,const FStringView & InValue)
```

AST · строки 919–952

```
921 Вызывает EditAccessCheck()
923 Записывает в bHasAnyData значение true
924 Записывает в bHasObjectProperties значение true
926 Объявляет — TSharedPtr<FObjectPropertiesStorage> Storage;
927 Если (const uint32* IndexPtr = ObjectIdToPropertiesStorage.Find(InObjectId))
929   Записывает в Storage значение PropertiesStorage[*IndexPtr]
931 Иначе
933   Записывает в Storage значение MakeShared<FObjectPropertiesStorage>()
934   Записывает в Storage->Timeline значение MakeShared<TraceServices::TIntervalTimeline<FObjectPropertiesMessage>>(Session.GetLinearAllocator())
935   Вызывает ObjectIdToPropertiesStorage.Add(InObjectId, PropertiesStorage.Num())
936   Вызывает PropertiesStorage.Add(Storage.ToSharedRef())
939 Если (Storage->OpenEventId == InEventId)
941   Объявляет — FObjectPropertyValue& Message = Storage->Values.AddDefaulted_GetRef();
943   Записывает в Message.Value значение Session.StoreString(InValue)
944   Записывает в Message.ValueAsFloat значение FCString::Atof(Message.Value)
945   Записывает в Message.ParentId значение InParentId
946   Записывает в Message.TypeStringId значение InTypeStringId
947   Записывает в Message.NameId значение InNameId
948   Записывает в Message.ParentNameId значение InParentNameId
950   Записывает в Storage->OpenEvent.PropertyValueEndIndex значение Storage->Values.Num()
```

<a id="sym-62553"></a>

## FGameplayProvider::HasAnyData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 954 · function

```
bool FGameplayProvider::HasAnyData() const
```

AST · строки 954–959

```
956 Вызывает ReadAccessCheck()
958 Возвращает bHasAnyData
```

<a id="sym-62554"></a>

## FGameplayProvider::HasObjectProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.cpp, строка 961 · function

```
bool FGameplayProvider::HasObjectProperties() const
```

AST · строки 961–966

```
963 Вызывает ReadAccessCheck()
965 Возвращает bHasObjectProperties
```

<a id="sym-62555"></a>

## FGameplayProvider::FGameplayProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 30 · prototype

```
FGameplayProvider::FGameplayProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62501)

<a id="sym-62556"></a>

## FGameplayProvider::BeginRead

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 33 · function

```
void FGameplayProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GGameplayProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Lock.BeginRead(TraceServices::GGameplayProviderLockState)
```

<a id="sym-62557"></a>

## FGameplayProvider::EndRead

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 38 · function

```
void FGameplayProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GGameplayProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Lock.EndRead(TraceServices::GGameplayProviderLockState)
```

<a id="sym-62558"></a>

## FGameplayProvider::ReadAccessCheck

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 43 · function

```
void FGameplayProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GGameplayProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Lock.ReadAccessCheck(TraceServices::GGameplayProviderLockState)
```

<a id="sym-62559"></a>

## FGameplayProvider::BeginEdit

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 49 · function

```
void FGameplayProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GGameplayProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Lock.BeginWrite(TraceServices::GGameplayProviderLockState)
```

<a id="sym-62560"></a>

## FGameplayProvider::EndEdit

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 54 · function

```
void FGameplayProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GGameplayProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Lock.EndWrite(TraceServices::GGameplayProviderLockState)
```

<a id="sym-62561"></a>

## FGameplayProvider::EditAccessCheck

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 59 · function

```
void FGameplayProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GGameplayProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Lock.WriteAccessCheck(TraceServices::GGameplayProviderLockState)
```

<a id="sym-62562"></a>

## FGameplayProvider::ReadObjectEventsTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 65 · prototype

```
bool FGameplayProvider::ReadObjectEventsTimeline(const RewindDebugger::FObjectId & InObjectId,TFunctionRef<void (const ObjectEventsTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62502)

Комментарий исходника

```
~ IGameplayProvider
```

<a id="sym-62563"></a>

## FGameplayProvider::ReadObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 66 · prototype

```
bool FGameplayProvider::ReadObjectEvent(const RewindDebugger::FObjectId & InObjectId,uint64 InMessageId,TFunctionRef<void (const FObjectEventMessage &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62503)

<a id="sym-62564"></a>

## FGameplayProvider::ReadObjectPropertiesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 67 · prototype

```
bool FGameplayProvider::ReadObjectPropertiesTimeline(uint64 InObjectId,TFunctionRef<void (const ObjectPropertiesTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62505)

<a id="sym-62565"></a>

## FGameplayProvider::ReadObjectPropertiesStorage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 68 · prototype

```
bool FGameplayProvider::ReadObjectPropertiesStorage(uint64 InObjectId,const FObjectPropertiesMessage & InMessage,TFunctionRef<void (const TConstArrayView<FObjectPropertyValue> &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62506)

<a id="sym-62566"></a>

## FGameplayProvider::EnumerateObjectPropertyValues

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 69 · prototype

```
void FGameplayProvider::EnumerateObjectPropertyValues(uint64 InObjectId,const FObjectPropertiesMessage & InMessage,TFunctionRef<void (const FObjectPropertyValue &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62507)

<a id="sym-62567"></a>

## FGameplayProvider::EnumerateObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 70 · prototype

```
void FGameplayProvider::EnumerateObjects(TFunctionRef<void (const FObjectInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62508)

<a id="sym-62568"></a>

## FGameplayProvider::EnumerateObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 71 · prototype

```
void FGameplayProvider::EnumerateObjects(double StartTime,double EndTime,TFunctionRef<void (const FObjectInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62509)

<a id="sym-62569"></a>

## FGameplayProvider::EnumerateWorlds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 72 · prototype

```
void FGameplayProvider::EnumerateWorlds(TFunctionRef<void (const FWorldInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62511)

<a id="sym-62570"></a>

## FGameplayProvider::EnumerateSubobjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 73 · prototype

```
void FGameplayProvider::EnumerateSubobjects(const RewindDebugger::FObjectId & InObjectId,TFunctionRef<void (const RewindDebugger::FObjectId & SubObjectId)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62513)

<a id="sym-62571"></a>

## FGameplayProvider::FindPropertyValueFromStorageIndex

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 74 · prototype

```
const FObjectPropertyValue * FGameplayProvider::FindPropertyValueFromStorageIndex(uint64 InObjectId,int64 InStorageIndex) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62512)

<a id="sym-62572"></a>

## FGameplayProvider::FindClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 75 · prototype

```
const FClassInfo * FGameplayProvider::FindClassInfo(uint64 InClassId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62514)

<a id="sym-62573"></a>

## FGameplayProvider::FindType

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 76 · prototype

```
const UStruct * FGameplayProvider::FindType(uint64 InTypeId,bool bSearchBlueprints=true) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62515)

<a id="sym-62574"></a>

## FGameplayProvider::FindClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 77 · prototype

```
const FClassInfo * FGameplayProvider::FindClassInfo(const TCHAR * InClassPath) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62516)

<a id="sym-62575"></a>

## FGameplayProvider::IsSubClassOf

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 78 · prototype

```
bool FGameplayProvider::IsSubClassOf(uint64 InSubClassId,uint64 InParentClassId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62517)

<a id="sym-62576"></a>

## FGameplayProvider::FindObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 79 · prototype

```
const FObjectInfo * FGameplayProvider::FindObjectInfo(const uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62518)

<a id="sym-62577"></a>

## FGameplayProvider::FindObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 80 · prototype

```
const FObjectInfo * FGameplayProvider::FindObjectInfo(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62519)

<a id="sym-62578"></a>

## FGameplayProvider::FindWorldInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 81 · prototype

```
const FWorldInfo * FGameplayProvider::FindWorldInfo(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62520)

<a id="sym-62579"></a>

## FGameplayProvider::FindWorldInfoFromObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 82 · prototype

```
const FWorldInfo * FGameplayProvider::FindWorldInfoFromObject(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62521)

<a id="sym-62580"></a>

## FGameplayProvider::IsWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 83 · prototype

```
bool FGameplayProvider::IsWorld(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62522)

<a id="sym-62581"></a>

## FGameplayProvider::GetClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 84 · prototype

```
const FClassInfo & FGameplayProvider::GetClassInfo(uint64 InClassId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62523)

<a id="sym-62582"></a>

## FGameplayProvider::GetClassInfoFromObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 85 · prototype

```
const FClassInfo & FGameplayProvider::GetClassInfoFromObject(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62524)

<a id="sym-62583"></a>

## FGameplayProvider::GetObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 86 · prototype

```
const FObjectInfo & FGameplayProvider::GetObjectInfo(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62525)

<a id="sym-62584"></a>

## FGameplayProvider::GetObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 87 · prototype

```
const FObjectInfo & FGameplayProvider::GetObjectInfo(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62526)

<a id="sym-62585"></a>

## FGameplayProvider::OnObjectEndPlay

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 88 · function

```
FOnObjectEndPlay & FGameplayProvider::OnObjectEndPlay()
```

Границы Ctags · строки 88–91

```
90 Возвращает OnObjectEndPlayDelegate
```

<a id="sym-62586"></a>

## FGameplayProvider::GetPropertyName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 92 · prototype

```
const TCHAR * FGameplayProvider::GetPropertyName(uint32 InPropertyStringId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62527)

<a id="sym-62587"></a>

## FGameplayProvider::GetRecordingInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 93 · prototype

```
const RecordingInfoTimeline * FGameplayProvider::GetRecordingInfo(uint32 RecordingId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62588"></a>

## FGameplayProvider::ReadViewTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 94 · prototype

```
void FGameplayProvider::ReadViewTimeline(TFunctionRef<void (const ViewTimeline &)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62589"></a>

## FGameplayProvider::GetRecordingDuration

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 95 · prototype

```
double FGameplayProvider::GetRecordingDuration() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62542)

<a id="sym-62590"></a>

## FGameplayProvider::FindIconForClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 96 · prototype

```
FSlateIcon FGameplayProvider::FindIconForClass(uint64 ClassId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62543)

<a id="sym-62591"></a>

## FGameplayProvider::AppendClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 99 · prototype

```
void FGameplayProvider::AppendClass(uint64 InClassId,uint64 InSuperId,const TCHAR * InClassName,const TCHAR * InClassPathName)
```

[Разбор связанной реализации](symbols-0063.md#sym-62528)

Комментарий исходника

```
Add a class message
```

<a id="sym-62592"></a>

## FGameplayProvider::AppendObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 102 · prototype

```
void FGameplayProvider::AppendObject(const RewindDebugger::FObjectId & InObjectId,const RewindDebugger::FObjectId & InOuterId,uint64 InClassId,const TCHAR * InObjectName,const TCHAR * InObjectPathName,EObjectInfoFlags Flags)
```

[Разбор связанной реализации](symbols-0063.md#sym-62529)

Комментарий исходника

```
Add an object message
```

<a id="sym-62593"></a>

## FGameplayProvider::AppendObjectTransform

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 105 · prototype

```
void FGameplayProvider::AppendObjectTransform(uint64 InObjectId,double InProfileTime,double InRecordingTime,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0063.md#sym-62530)

Комментарий исходника

```
Add an object transform
```

<a id="sym-62594"></a>

## FGameplayProvider::AppendObjectLifetimeBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 108 · prototype

```
void FGameplayProvider::AppendObjectLifetimeBegin(const RewindDebugger::FObjectId & InObjectId,double InProfileTime,double InRecordingTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62531)

Комментарий исходника

```
Add an object create message
```

<a id="sym-62595"></a>

## FGameplayProvider::AppendObjectLifetimeEnd

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 111 · prototype

```
void FGameplayProvider::AppendObjectLifetimeEnd(const RewindDebugger::FObjectId & InObjectId,double InProfileTime,double InRecordingTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62532)

Комментарий исходника

```
Add an object destroy message
```

<a id="sym-62596"></a>

## FGameplayProvider::AppendObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 114 · prototype

```
void FGameplayProvider::AppendObjectEvent(const RewindDebugger::FObjectId & InObjectId,double InTime,const TCHAR * InEvent)
```

[Разбор связанной реализации](symbols-0063.md#sym-62533)

Комментарий исходника

```
Add an object event message
```

<a id="sym-62597"></a>

## FGameplayProvider::AppendPawnPossess

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 117 · prototype

```
void FGameplayProvider::AppendPawnPossess(uint64 InControllerId,uint64 InPawnId,double InTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62534)

Комментарий исходника

```
Add a Controller Attach message
```

<a id="sym-62598"></a>

## FGameplayProvider::AppendView

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 120 · prototype

```
void FGameplayProvider::AppendView(uint64 InPlayerId,double InTime,const FVector & InPosition,const FRotator & InRotation,float InFov,float InAspectRatio)
```

[Разбор связанной реализации](symbols-0063.md#sym-62544)

Комментарий исходника

```
Add a view message
```

<a id="sym-62599"></a>

## FGameplayProvider::AppendWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 123 · prototype

```
void FGameplayProvider::AppendWorld(uint64 InWorldId,int32 InPIEInstanceId,uint8 InType,uint8 InNetMode,bool bInIsSimulating)
```

[Разбор связанной реализации](symbols-0063.md#sym-62545)

Комментарий исходника

```
Add a world message
```

<a id="sym-62600"></a>

## FGameplayProvider::AppendRecordingInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 126 · prototype

```
void FGameplayProvider::AppendRecordingInfo(uint64 InWorldId,double InProfileTime,uint32 InRecordingIndex,uint32 InFrameIndex,double InElapsedTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62546)

Комментарий исходника

```
Add a recording info message
```

<a id="sym-62601"></a>

## FGameplayProvider::AppendClassPropertyStringId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 129 · prototype

```
void FGameplayProvider::AppendClassPropertyStringId(uint32 InStringId,const FStringView & InString)
```

[Разбор связанной реализации](symbols-0063.md#sym-62549)

Комментарий исходника

```
Add a class property string ID message
```

<a id="sym-62602"></a>

## FGameplayProvider::AppendPropertiesStart

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 132 · prototype

```
void FGameplayProvider::AppendPropertiesStart(uint64 InObjectId,double InTime,uint64 InEventId,double InRecordingTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62550)

Комментарий исходника

```
Add a 'properties start' message
```

<a id="sym-62603"></a>

## FGameplayProvider::AppendPropertiesEnd

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 135 · prototype

```
void FGameplayProvider::AppendPropertiesEnd(uint64 InObjectId,double InTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62551)

Комментарий исходника

```
Add a 'properties end' message
```

<a id="sym-62604"></a>

## FGameplayProvider::AppendPropertyValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 138 · prototype

```
void FGameplayProvider::AppendPropertyValue(uint64 InObjectId,double InTime,uint64 InEventId,int32 InParentId,uint32 InTypeStringId,uint32 InNameId,uint32 InParentNameId,const FStringView & InValue)
```

[Разбор связанной реализации](symbols-0063.md#sym-62552)

Комментарий исходника

```
Add a property value message
```

<a id="sym-62605"></a>

## FGameplayProvider::HasAnyData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 141 · prototype

```
bool FGameplayProvider::HasAnyData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62553)

Комментарий исходника

```
Check whether we have any data
```

<a id="sym-62606"></a>

## FGameplayProvider::HasObjectProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 144 · prototype

```
bool FGameplayProvider::HasObjectProperties() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62554)

Комментарий исходника

```
Check whether we have any object property data
```

<a id="sym-62607"></a>

## FGameplayProvider::FindPossessingController

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 147 · prototype

```
uint64 FGameplayProvider::FindPossessingController(uint64 Pawn,double Time) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62535)

Комментарий исходника

```
Search PawnPossession timeline to find the Controller Object Id for a Pawn (or 0 if none)
```

<a id="sym-62608"></a>

## FGameplayProvider::GetObjectTransform

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 150 · prototype

```
bool FGameplayProvider::GetObjectTransform(uint64 InObjectId,double InStartTime,double InEndTime,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62537)

Комментарий исходника

```
find the Transform of an object within a frame that Starts at InStartTime, and ends at InEndTime
```

<a id="sym-62609"></a>

## FGameplayProvider::GetObjectTraceLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 153 · prototype

```
TRange<double> FGameplayProvider::GetObjectTraceLifetime(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62539)

Комментарий исходника

```
find the Trace time range for which an object existed
```

<a id="sym-62610"></a>

## FGameplayProvider::GetObjectRecordingLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayProvider.h, строка 156 · prototype

```
TRange<double> FGameplayProvider::GetObjectRecordingLifetime(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62540)

Комментарий исходника

```
find the Recording time range for which an object existed
```

<a id="sym-62611"></a>

## FGameplaySharedData::FGameplaySharedData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 26 · function

```
FGameplaySharedData::FGameplaySharedData()
```

AST · строки 26–33

```
27 Инициализирует — : AnalysisSession(nullptr) , TimingViewSession(nullptr) , bObjectTracksDirty(false) , bObjectTracksEnabled(false) , bObjectPropertyTracksEnabled(true)
32 Пустое тело функции.
```

<a id="sym-62612"></a>

## FGameplaySharedData::OnBeginSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 35 · function

```
void FGameplaySharedData::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 35–40

```
37 Записывает в TimingViewSession значение &InTimingViewSession
39 Вызывает ObjectTracks.Reset()
```

<a id="sym-62613"></a>

## FGameplaySharedData::OnEndSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 42 · function

```
void FGameplaySharedData::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 42–47

```
44 Вызывает ObjectTracks.Reset()
46 Записывает в TimingViewSession значение nullptr
```

<a id="sym-62614"></a>

## FGameplaySharedData::GetObjectEventsTrackForId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 49 · function

```
TSharedRef<FObjectEventsTrack> FGameplaySharedData::GetObjectEventsTrackForId(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession,const FObjectInfo & InObjectInfo)
```

AST · строки 49–96

```
51 Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
52 Вызывает check(GameplayProvider)
54 Объявляет — const uint64 ObjectId = InObjectInfo.GetUObjectId();
55 Объявляет — TSharedPtr<FObjectEventsTrack> LeafObjectEventsTrack = ObjectTracks.FindRef(ObjectId);
56 Если (!LeafObjectEventsTrack.IsValid())
58   Записывает в LeafObjectEventsTrack значение MakeShared<FObjectEventsTrack>(*this, ObjectId, InObjectInfo.Name)
59   Вызывает LeafObjectEventsTrack->SetVisibilityFlag(bObjectTracksEnabled)
60   Вызывает ObjectTracks.Add(ObjectId, LeafObjectEventsTrack)
62   Вызывает InTimingViewSession.AddScrollableTrack(LeafObjectEventsTrack)
63   Вызывает InvalidateObjectTracksOrder()
67 Если (InObjectInfo.GetOuterId().IsSet())
69   Объявляет — TSharedPtr<FObjectEventsTrack> ObjectEventsTrack = LeafObjectEventsTrack;
70   Объявляет — uint64 OuterId = InObjectInfo.GetOuterUObjectId();
71   Цикл с условием — while(const FObjectInfo* OuterInfo = GameplayProvider->FindObjectInfo(OuterId))
73     Объявляет — TSharedPtr<FObjectEventsTrack> OuterEventsTrack = ObjectTracks.FindRef(OuterId);
74     Если (!OuterEventsTrack.IsValid())
76       Записывает в OuterEventsTrack значение MakeShared<FObjectEventsTrack>(*this, OuterId, OuterInfo->Name)
77       Вызывает OuterEventsTrack->SetVisibilityFlag(bObjectTracksEnabled)
78       Вызывает ObjectTracks.Add(OuterId, OuterEventsTrack)
80       Вызывает InTimingViewSession.AddScrollableTrack(OuterEventsTrack)
81       Вызывает InvalidateObjectTracksOrder()
85     Если (ObjectEventsTrack->GetGameplayTrack().GetParentTrack() == nullptr)
87       Вызывает OuterEventsTrack->GetGameplayTrack().AddChildTrack(ObjectEventsTrack->GetGameplayTrack())
90     Записывает в ObjectEventsTrack значение OuterEventsTrack
91     Записывает в OuterId значение OuterInfo->GetOuterUObjectId()
95 Возвращает LeafObjectEventsTrack.ToSharedRef()
```

<a id="sym-62615"></a>

## UpdateTrackOrderRecursive

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 98 · function

```
void UpdateTrackOrderRecursive(TSharedRef<FBaseTimingTrack> InTrack,int32 & InOutOrder)
```

AST · строки 98–127

```
100 Если (InTrack->Is<FObjectEventsTrack>())
102   Объявляет — TSharedRef<FObjectEventsTrack> ObjectEventsTrack = StaticCastSharedRef<FObjectEventsTrack>(InTrack);
107   Вызывает ObjectEventsTrack->SetOrder(InOutOrder++)
109   Перебор — for(FGameplayTrack* ChildTrack : ObjectEventsTrack->GetGameplayTrack().GetChildTracks())
111     Если (ChildTrack->GetTimingTrack()->Is<FObjectEventsTrack>())
113       Вызывает ChildTrack->SetIndent(ObjectEventsTrack->GetGameplayTrack().GetIndent() + 1)
114       Вызывает UpdateTrackOrderRecursive(StaticCastSharedRef<FObjectEventsTrack>(ChildTrack->GetTimingTrack()), InOutOrder)
118   Перебор — for(FGameplayTrack* ChildTrack : ObjectEventsTrack->GetGameplayTrack().GetChildTracks())
120     Если (!ChildTrack->GetTimingTrack()->Is<FObjectEventsTrack>())
122       Вызывает ChildTrack->SetIndent(ObjectEventsTrack->GetGameplayTrack().GetIndent() + 1)
123       Вызывает ChildTrack->GetTimingTrack()->SetOrder(InOutOrder++)
```

<a id="sym-62616"></a>

## FGameplaySharedData::MakeTrackAndAncestorsVisible

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 129 · function

```
void FGameplaySharedData::MakeTrackAndAncestorsVisible(const TSharedRef<FObjectEventsTrack> & InObjectEventsTrack,bool bInVisible)
```

AST · строки 129–146

```
131 Объявляет — TSharedPtr<FObjectEventsTrack> CurrentTrack = InObjectEventsTrack;
132 Цикл с условием — while(CurrentTrack.IsValid())
134   Вызывает CurrentTrack->SetVisibilityFlag(bInVisible)
136   Объявляет — FGameplayTrack* ParentGameplayTrack = CurrentTrack->GetGameplayTrack().GetParentTrack();
137   Объявляет — TSharedPtr<FBaseTimingTrack> BaseParentTrack = ParentGameplayTrack != nullptr ? ParentGameplayTrack->GetTimingTrack() : TSharedPtr<FBaseTimingTrack>();
138   Если (BaseParentTrack.IsValid())
140     Вызывает check(BaseParentTrack->Is<FObjectEventsTrack>())
142   Записывает в CurrentTrack значение StaticCastSharedPtr<FObjectEventsTrack>(BaseParentTrack)
145 Вызывает InvalidateObjectTracksOrder()
```

<a id="sym-62617"></a>

## FGameplaySharedData::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 148 · function

```
void FGameplaySharedData::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 148–213

```
150 Записывает в AnalysisSession значение &InAnalysisSession
152 Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
154 Если (GameplayProvider)
156   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
158   Если (GameplayProvider->HasAnyData())
161     Вызывает GameplayProvider->EnumerateObjects([this, &InTimingViewSession, &InAnalysisSession, &GameplayProvider](const FObjectInfo& InObjectInfo) { if(bObjectTracksEnabled || bObjectPropertyTracksEnabled) { TSharedPtr<FObjectEventsTrack> ObjectEventsTrack; GameplayProvider->ReadObjectEventsTimeline(InObjectInfo.GetId(), [this, &InTimingViewSession, &InAnalysisSession, &InObjectInfo, &ObjectEventsTrack](const IGameplayProvider::ObjectEventsTimeline& InTimeline) { if(bObjectTracksEnabled) { ObjectEventsTrack = GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } }); GameplayProvider->ReadObjectPropertiesTimeline(InObjectInfo.GetUObjectId(), [this, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IGameplayProvider::ObjectPropertiesTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindObjectProperties = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FObjectPropertiesTrack>(); }; TSharedPtr<FObjectPropertiesTrack> ExistingObjectPropertiesTrack = StaticCastSharedPtr<FObjectPropertiesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(InObjectInfo.GetUObjectId(), FindObjectProperties)); if(!ExistingObjectPropertiesTrack.IsValid()) { TSharedPtr<FObjectPropertiesTrack> ObjectPropertiesTrack = MakeShared<FObjectPropertiesTrack>(*this, InObjectInfo.GetUObjectId(), InObjectInfo.Name); ObjectPropertiesTrack->SetVisibilityFlag(bObjectPropertyTracksEnabled); ObjectPropertyTracks.Add(ObjectPropertiesTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(ObjectPropertiesTrack); InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(ObjectPropertiesTrack->GetGameplayTrack()); MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } }); } })
206   Если (bObjectTracksDirty)
208     Вызывает SortTracks()
209     Вызывает InTimingViewSession.InvalidateScrollableTracksOrder()
210     Записывает в bObjectTracksDirty значение false
```

<a id="sym-62618"></a>

## FGameplaySharedData::Tick::__anon2b20a8b10102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 162 · function

```
FGameplaySharedData::Tick::__anon2b20a8b10102(const FObjectInfo& InObjectInfo)
```

Лямбда AST · строки 162–203

```
161 Захват лямбды — [this, &InTimingViewSession, &InAnalysisSession, &GameplayProvider]
163 Если (bObjectTracksEnabled || bObjectPropertyTracksEnabled)
165   Объявляет — TSharedPtr<FObjectEventsTrack> ObjectEventsTrack;
167   Вызывает GameplayProvider->ReadObjectEventsTimeline(InObjectInfo.GetId(), [this, &InTimingViewSession, &InAnalysisSession, &InObjectInfo, &ObjectEventsTrack](const IGameplayProvider::ObjectEventsTimeline& InTimeline) { if(bObjectTracksEnabled) { ObjectEventsTrack = GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } })
175   Вызывает GameplayProvider->ReadObjectPropertiesTimeline(InObjectInfo.GetUObjectId(), [this, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession](const IGameplayProvider::ObjectPropertiesTimeline& InTimeline) { if(!ObjectEventsTrack.IsValid()) { ObjectEventsTrack = GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo); } auto FindObjectProperties = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FObjectPropertiesTrack>(); }; TSharedPtr<FObjectPropertiesTrack> ExistingObjectPropertiesTrack = StaticCastSharedPtr<FObjectPropertiesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(InObjectInfo.GetUObjectId(), FindObjectProperties)); if(!ExistingObjectPropertiesTrack.IsValid()) { TSharedPtr<FObjectPropertiesTrack> ObjectPropertiesTrack = MakeShared<FObjectPropertiesTrack>(*this, InObjectInfo.GetUObjectId(), InObjectInfo.Name); ObjectPropertiesTrack->SetVisibilityFlag(bObjectPropertyTracksEnabled); ObjectPropertyTracks.Add(ObjectPropertiesTrack.ToSharedRef()); InTimingViewSession.AddScrollableTrack(ObjectPropertiesTrack); InvalidateObjectTracksOrder(); ObjectEventsTrack->GetGameplayTrack().AddChildTrack(ObjectPropertiesTrack->GetGameplayTrack()); MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true); } })
```

<a id="sym-62619"></a>

## FGameplaySharedData::Tick::__anon2b20a8b10102::__anon2b20a8b10202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 168 · function

```
FGameplaySharedData::Tick::__anon2b20a8b10102::__anon2b20a8b10202(const IGameplayProvider::ObjectEventsTimeline& InTimeline)
```

Лямбда AST · строки 168–173

```
167 Захват лямбды — [this, &InTimingViewSession, &InAnalysisSession, &InObjectInfo, &ObjectEventsTrack]
169 Если (bObjectTracksEnabled)
171   Записывает в ObjectEventsTrack значение GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo)
```

<a id="sym-62620"></a>

## FGameplaySharedData::Tick::__anon2b20a8b10102::__anon2b20a8b10302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 176 · function

```
FGameplaySharedData::Tick::__anon2b20a8b10102::__anon2b20a8b10302(const IGameplayProvider::ObjectPropertiesTimeline& InTimeline)
```

Лямбда AST · строки 176–201

```
175 Захват лямбды — [this, &InObjectInfo, &ObjectEventsTrack, &InTimingViewSession, &InAnalysisSession]
177 Если (!ObjectEventsTrack.IsValid())
179   Записывает в ObjectEventsTrack значение GetObjectEventsTrackForId(InTimingViewSession, InAnalysisSession, InObjectInfo)
182 Объявляет — auto FindObjectProperties = [](const FBaseTimingTrack& InTrack) { return InTrack.Is<FObjectPropertiesTrack>(); };
187 Объявляет — TSharedPtr<FObjectPropertiesTrack> ExistingObjectPropertiesTrack = StaticCastSharedPtr<FObjectPropertiesTrack>(ObjectEventsTrack->GetGameplayTrack().FindChildTrack(InObjectInfo.GetUObjectId(), FindObjectProperties));
188 Если (!ExistingObjectPropertiesTrack.IsValid())
190   Объявляет — TSharedPtr<FObjectPropertiesTrack> ObjectPropertiesTrack = MakeShared<FObjectPropertiesTrack>(*this, InObjectInfo.GetUObjectId(), InObjectInfo.Name);
191   Вызывает ObjectPropertiesTrack->SetVisibilityFlag(bObjectPropertyTracksEnabled)
192   Вызывает ObjectPropertyTracks.Add(ObjectPropertiesTrack.ToSharedRef())
194   Вызывает InTimingViewSession.AddScrollableTrack(ObjectPropertiesTrack)
195   Вызывает InvalidateObjectTracksOrder()
197   Вызывает ObjectEventsTrack->GetGameplayTrack().AddChildTrack(ObjectPropertiesTrack->GetGameplayTrack())
199   Вызывает MakeTrackAndAncestorsVisible(ObjectEventsTrack.ToSharedRef(), true)
```

<a id="sym-62621"></a>

## FGameplaySharedData::Tick::__anon2b20a8b10102::__anon2b20a8b10302::__anon2b20a8b10402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 183 · function

```
FGameplaySharedData::Tick::__anon2b20a8b10102::__anon2b20a8b10302::__anon2b20a8b10402(const FBaseTimingTrack& InTrack)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает InTrack.Is<FObjectPropertiesTrack>()
```

<a id="sym-62622"></a>

## FGameplaySharedData::ExtendFilterMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 215 · function

```
void FGameplaySharedData::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 215–261

```
217 Вызывает InMenuBuilder.BeginSection("GameplayTracks", LOCTEXT("GameplayTracksSection", "Gameplay Tracks"))
219 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("ToggleGameplayTracks", "Gameplay Tracks"), LOCTEXT("ToggleGameplayTracks_Tooltip", "Show/hide individual gameplay tracks"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(300.0f) .MinDesiredWidth(300.0f) .MaxDesiredWidth(300.0f) [ SNew(SGameplayTrackTree, *this) ], FText(), true); }) )
236 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ToggleEventTracks", "Event Tracks"), LOCTEXT("ToggleEventTracks_Tooltip", "Show/hide the gameplay event tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FGameplaySharedData::ToggleGameplayTracks), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FGameplaySharedData::AreGameplayTracksEnabled)), NAME_None, EUserInterfaceActionType::ToggleButton )
248 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("TogglePropertyTracks", "Property Tracks"), LOCTEXT("TogglePropertyTracks_Tooltip", "Show/hide the object property tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FGameplaySharedData::ToggleObjectPropertyTracks), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FGameplaySharedData::AreObjectPropertyTracksEnabled)), NAME_None, EUserInterfaceActionType::ToggleButton )
260 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-62623"></a>

## FGameplaySharedData::ExtendFilterMenu::__anon2b20a8b10502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 223 · function

```
FGameplaySharedData::ExtendFilterMenu::__anon2b20a8b10502(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 223–233

```
222 Захват лямбды — [this]
224 Вызывает InSubMenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(300.0f) .MinDesiredWidth(300.0f) .MaxDesiredWidth(300.0f) [ SNew(SGameplayTrackTree, *this) ], FText(), true)
```

<a id="sym-62624"></a>

## FGameplaySharedData::SortTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 263 · function

```
void FGameplaySharedData::SortTracks()
```

AST · строки 263–291

```
265 Объявляет — int32 Order = 10000;
268 Вызывает RootTracks.Reset()
270 Перебор — for(auto ObjectTrackPair : ObjectTracks)
272   Если (ObjectTrackPair.Value->GetGameplayTrack().GetParentTrack() == nullptr)
274     Вызывает RootTracks.Add(ObjectTrackPair.Value.ToSharedRef())
279 Вызывает Algo::Sort(RootTracks, [](TSharedPtr<FBaseTimingTrack> InTrack0, TSharedPtr<FBaseTimingTrack> InTrack1) { return InTrack0->GetName() < InTrack1->GetName(); })
285 Перебор — for(TSharedPtr<FBaseTimingTrack> RootTrack : RootTracks)
287   Вызывает UpdateTrackOrderRecursive(RootTrack.ToSharedRef(), Order)
290 Вызывает OnTracksChangedDelegate.Broadcast()
```

<a id="sym-62625"></a>

## FGameplaySharedData::SortTracks::__anon2b20a8b10602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 280 · function

```
FGameplaySharedData::SortTracks::__anon2b20a8b10602(TSharedPtr<FBaseTimingTrack> InTrack0, TSharedPtr<FBaseTimingTrack> InTrack1)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — []
281 Возвращает InTrack0->GetName() < InTrack1->GetName()
```

<a id="sym-62626"></a>

## FGameplaySharedData::ToggleGameplayTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 293 · function

```
void FGameplaySharedData::ToggleGameplayTracks()
```

AST · строки 293–301

```
295 Записывает в bObjectTracksEnabled значение !bObjectTracksEnabled
297 Перебор — for(auto ObjectTrackPair : ObjectTracks)
299   Вызывает ObjectTrackPair.Value->SetVisibilityFlag(bObjectTracksEnabled)
```

<a id="sym-62627"></a>

## FGameplaySharedData::AreGameplayTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 303 · function

```
bool FGameplaySharedData::AreGameplayTracksEnabled() const
```

AST · строки 303–306

```
305 Возвращает bObjectTracksEnabled
```

<a id="sym-62628"></a>

## FGameplaySharedData::ToggleObjectPropertyTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 308 · function

```
void FGameplaySharedData::ToggleObjectPropertyTracks()
```

AST · строки 308–316

```
310 Записывает в bObjectPropertyTracksEnabled значение !bObjectPropertyTracksEnabled
312 Перебор — for(TSharedRef<FObjectPropertiesTrack>& ObjectPropertyTrack : ObjectPropertyTracks)
314   Вызывает ObjectPropertyTrack->SetVisibilityFlag(bObjectPropertyTracksEnabled)
```

<a id="sym-62629"></a>

## FGameplaySharedData::AreObjectPropertyTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 318 · function

```
bool FGameplaySharedData::AreObjectPropertyTracksEnabled() const
```

AST · строки 318–321

```
320 Возвращает bObjectPropertyTracksEnabled
```

<a id="sym-62630"></a>

## FGameplaySharedData::EnumerateObjectTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 323 · function

```
void FGameplaySharedData::EnumerateObjectTracks(TFunctionRef<void (const TSharedRef<FObjectEventsTrack> &)> InCallback) const
```

AST · строки 323–329

```
325 Перебор — for(const auto& TrackPair : ObjectTracks)
327   Вызывает InCallback(TrackPair.Value.ToSharedRef())
```

<a id="sym-62631"></a>

## FGameplaySharedData::FindDocumentTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 331 · function

```
TSharedPtr<SDockTab> FGameplaySharedData::FindDocumentTab(const TArray<TWeakPtr<SDockTab>> & InWeakDocumentTabs,TFunction<bool (const TSharedRef<SDockTab> &)> InSearchFunction)
```

AST · строки 331–346

```
333 Перебор — for(TWeakPtr<SDockTab> WeakTab : InWeakDocumentTabs)
335   Объявляет — TSharedPtr<SDockTab> PinnedTab = WeakTab.Pin();
336   Если (PinnedTab.IsValid())
338     Если (InSearchFunction(PinnedTab.ToSharedRef()))
340       Возвращает PinnedTab
345 Возвращает nullptr
```

<a id="sym-62632"></a>

## FGameplaySharedData::OpenTrackVariantsTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 348 · function

```
void FGameplaySharedData::OpenTrackVariantsTab(const FGameplayTrack & InGameplayTrack) const
```

AST · строки 348–367

```
350 Если (TimingViewSession && AnalysisSession)
352   Объявляет — FGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<FGameplayInsightsModule>("GameplayInsights");
353   Объявляет — TSharedRef<SDockTab> Tab = GameplayInsightsModule.SpawnTimingProfilerDocumentTab( FSearchForTab([this, &InGameplayTrack]() { return FindDocumentTab(WeakTrackVariantsDocumentTabs, [&InGameplayTrack](const TSharedRef<SDockTab>& InDockTab) { return StaticCastSharedRef<STrackVariantValueView>(InDockTab->GetContent())->GetTimingTrack() == InGameplayTrack.GetTimingTrack(); }); }) );
363   Вызывает Tab->SetContent(SNew(STrackVariantValueView, InGameplayTrack.GetTimingTrack(), *TimingViewSession, *AnalysisSession))
364   Вызывает WeakTrackVariantsDocumentTabs.Add(Tab)
365   Вызывает Tab->SetLabel(FText::FromString(InGameplayTrack.GetTimingTrack()->GetName()))
```

<a id="sym-62633"></a>

## FGameplaySharedData::OpenTrackVariantsTab::__anon2b20a8b10702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 355 · function

```
FGameplaySharedData::OpenTrackVariantsTab::__anon2b20a8b10702()
```

Лямбда AST · строки 355–360

```
354 Захват лямбды — [this, &InGameplayTrack]
356 Возвращает FindDocumentTab(WeakTrackVariantsDocumentTabs, [&InGameplayTrack](const TSharedRef<SDockTab>& InDockTab) { return StaticCastSharedRef<STrackVariantValueView>(InDockTab->GetContent())->GetTimingTrack() == InGameplayTrack.GetTimingTrack(); })
```

<a id="sym-62634"></a>

## FGameplaySharedData::OpenTrackVariantsTab::__anon2b20a8b10702::__anon2b20a8b10802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.cpp, строка 357 · function

```
FGameplaySharedData::OpenTrackVariantsTab::__anon2b20a8b10702::__anon2b20a8b10802(const TSharedRef<SDockTab>& InDockTab)
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [&InGameplayTrack]
358 Возвращает StaticCastSharedRef<STrackVariantValueView>(InDockTab->GetContent())->GetTimingTrack() == InGameplayTrack.GetTimingTrack()
```

<a id="sym-62635"></a>

## FGameplaySharedData::FGameplaySharedData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 20 · prototype

```
FGameplaySharedData::FGameplaySharedData()
```

[Разбор связанной реализации](symbols-0063.md#sym-62611)

<a id="sym-62636"></a>

## FGameplaySharedData::OnBeginSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 22 · prototype

```
void FGameplaySharedData::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62612)

<a id="sym-62637"></a>

## FGameplaySharedData::OnEndSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 23 · prototype

```
void FGameplaySharedData::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62613)

<a id="sym-62638"></a>

## FGameplaySharedData::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 24 · prototype

```
void FGameplaySharedData::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62617)

<a id="sym-62639"></a>

## FGameplaySharedData::ExtendFilterMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 25 · prototype

```
void FGameplaySharedData::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0063.md#sym-62622)

<a id="sym-62640"></a>

## FGameplaySharedData::GetObjectEventsTrackForId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 28 · prototype

```
TSharedRef<FObjectEventsTrack> FGameplaySharedData::GetObjectEventsTrackForId(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession,const FObjectInfo & InObjectInfo)
```

[Разбор связанной реализации](symbols-0063.md#sym-62614)

Комментарий исходника

```
Helper function. Builds object track hierarchy on-demand and returns a track for the supplied object info.
```

<a id="sym-62641"></a>

## FGameplaySharedData::MakeTrackAndAncestorsVisible

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 31 · prototype

```
void FGameplaySharedData::MakeTrackAndAncestorsVisible(const TSharedRef<FObjectEventsTrack> & InObjectEventsTrack,bool bInVisible)
```

[Разбор связанной реализации](symbols-0063.md#sym-62616)

Комментарий исходника

```
Helper function to make tracks visible when children are first added
```

<a id="sym-62642"></a>

## FGameplaySharedData::AreGameplayTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 34 · prototype

```
bool FGameplaySharedData::AreGameplayTracksEnabled() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62627)

Комментарий исходника

```
Check whether gameplay tacks are enabled
```

<a id="sym-62643"></a>

## FGameplaySharedData::InvalidateObjectTracksOrder

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 37 · function

```
void FGameplaySharedData::InvalidateObjectTracksOrder()
```

Выполняет присваивание bObjectTracksDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bObjectTracksDirty значение true
```

<a id="sym-62644"></a>

## FGameplaySharedData::GetAnalysisSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 40 · function

```
const TraceServices::IAnalysisSession & FGameplaySharedData::GetAnalysisSession() const
```

Границы Ctags · строки 40–40

```
40 Возвращает *AnalysisSession
```

<a id="sym-62645"></a>

## FGameplaySharedData::GetTimingViewSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 43 · function

```
UE::Insights::Timing::ITimingViewSession & FGameplaySharedData::GetTimingViewSession()
```

Границы Ctags · строки 43–43

```
43 Возвращает *TimingViewSession
```

<a id="sym-62646"></a>

## FGameplaySharedData::IsAnalysisSessionValid

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 46 · function

```
bool FGameplaySharedData::IsAnalysisSessionValid() const
```

Результат определяет оператор != для левого операнда AnalysisSession и правого операнда nullptr.

AST · строки 46–46

```
46 Возвращает AnalysisSession != nullptr
```

<a id="sym-62647"></a>

## FGameplaySharedData::EnumerateObjectTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 49 · prototype

```
void FGameplaySharedData::EnumerateObjectTracks(TFunctionRef<void (const TSharedRef<FObjectEventsTrack> &)> InCallback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62630)

Комментарий исходника

```
Enumerate object tracks
```

<a id="sym-62648"></a>

## FGameplaySharedData::GetRootTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 52 · function

```
const TArray<TSharedRef<FBaseTimingTrack>> & FGameplaySharedData::GetRootTracks() const
```

Границы Ctags · строки 52–52

```
52 Возвращает RootTracks
```

<a id="sym-62649"></a>

## FGameplaySharedData::OnTracksChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 55 · function

```
FSimpleMulticastDelegate & FGameplaySharedData::OnTracksChanged()
```

Границы Ctags · строки 55–55

```
55 Возвращает OnTracksChangedDelegate
```

<a id="sym-62650"></a>

## FGameplaySharedData::FSearchForTab::FSearchForTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 60 · function

```
FGameplaySharedData::FSearchForTab::FSearchForTab(TFunction<TSharedPtr<SDockTab> (void)> InSearchFunction)
```

Границы Ctags · строки 60–63

```
62 Пустое тело функции.
```

<a id="sym-62651"></a>

## FGameplaySharedData::FSearchForTab::Search

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 65 · function

```
TSharedPtr<SDockTab> FGameplaySharedData::FSearchForTab::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

Возвращает результат SearchFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает SearchFunction()
```

<a id="sym-62652"></a>

## FGameplaySharedData::FindDocumentTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 74 · prototype

```
TSharedPtr<SDockTab> FGameplaySharedData::FindDocumentTab(const TArray<TWeakPtr<SDockTab>> & InWeakDocumentTabs,TFunction<bool (const TSharedRef<SDockTab> &)> InSearchFunction)
```

[Разбор связанной реализации](symbols-0063.md#sym-62631)

Комментарий исходника

```
Helper function to find an existing document tab
```

<a id="sym-62653"></a>

## FGameplaySharedData::OpenTrackVariantsTab

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 77 · prototype

```
void FGameplaySharedData::OpenTrackVariantsTab(const FGameplayTrack & InGameplayTrack) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62632)

Комментарий исходника

```
Open a tab to see a track's variants
```

<a id="sym-62654"></a>

## FGameplaySharedData::SortTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 81 · prototype

```
void FGameplaySharedData::SortTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62624)

Комментарий исходника

```
Re-sort tracks if track ordering has changed
```

<a id="sym-62655"></a>

## FGameplaySharedData::ToggleGameplayTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 84 · prototype

```
void FGameplaySharedData::ToggleGameplayTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62626)

Комментарий исходника

```
UI handlers
```

<a id="sym-62656"></a>

## FGameplaySharedData::ToggleObjectPropertyTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 85 · prototype

```
void FGameplaySharedData::ToggleObjectPropertyTracks()
```

[Разбор связанной реализации](symbols-0063.md#sym-62628)

<a id="sym-62657"></a>

## FGameplaySharedData::AreObjectPropertyTracksEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplaySharedData.h, строка 86 · prototype

```
bool FGameplaySharedData::AreObjectPropertyTracksEnabled() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62629)

<a id="sym-62658"></a>

## FGameplayTimingViewExtender::OnBeginSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 23 · function

```
void FGameplayTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 23–62

```
25 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
27   Завершает вызов без значения
30 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
31 Если (PerSessionData == nullptr)
33   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
34   Записывает в PerSessionData->GameplaySharedData значение new FGameplaySharedData()
35   Записывает в PerSessionData->AnimationSharedData значение new FAnimationSharedData(*PerSessionData->GameplaySharedData)
37   Вызывает PerSessionData->GameplaySharedData->OnBeginSession(InSession)
38   Вызывает PerSessionData->AnimationSharedData->OnBeginSession(InSession)
40   Ветка препроцессора — #if WITH_EDITOR
41     Вызывает InSession.AddOverlayWidget( SNew(SOverlay) .Visibility_Lambda([PerSessionData](){ return PerSessionData->GameplaySharedData->IsAnalysisSessionValid() && PerSessionData->AnimationSharedData->ShouldShowTransportControls() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(20.0f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(PerSessionData->TransportControls, SGameplayInsightsTransportControls, *PerSessionData->GameplaySharedData) ] ])
57 Иначе
59   Вызывает PerSessionData->GameplaySharedData->OnBeginSession(InSession)
60   Вызывает PerSessionData->AnimationSharedData->OnBeginSession(InSession)
```

<a id="sym-62659"></a>

## FGameplayTimingViewExtender::OnBeginSession::__anonf2fec2c20102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 43 · function

```
FGameplayTimingViewExtender::OnBeginSession::__anonf2fec2c20102()
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [PerSessionData]
43 Возвращает PerSessionData->GameplaySharedData->IsAnalysisSessionValid() && PerSessionData->AnimationSharedData->ShouldShowTransportControls() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-62660"></a>

## FGameplayTimingViewExtender::OnEndSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 64 · function

```
void FGameplayTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 64–87

```
66 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
68   Завершает вызов без значения
71 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
72 Если (PerSessionData != nullptr)
74   Вызывает PerSessionData->GameplaySharedData->OnEndSession(InSession)
75   Вызывает PerSessionData->AnimationSharedData->OnEndSession(InSession)
77   Операция — delete PerSessionData->GameplaySharedData
78   Записывает в PerSessionData->GameplaySharedData значение nullptr
79   Операция — delete PerSessionData->AnimationSharedData
80   Записывает в PerSessionData->AnimationSharedData значение nullptr
81   Ветка препроцессора — #if WITH_EDITOR
82     Вызывает PerSessionData->TransportControls.Reset()
86 Вызывает PerSessionDataMap.Remove(&InSession)
```

<a id="sym-62661"></a>

## FGameplayTimingViewExtender::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 89 · function

```
void FGameplayTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 89–102

```
91 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
93   Завершает вызов без значения
96 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
97 Если (PerSessionData != nullptr)
99   Вызывает PerSessionData->GameplaySharedData->Tick(InSession, InAnalysisSession)
100   Вызывает PerSessionData->AnimationSharedData->Tick(InSession, InAnalysisSession)
```

<a id="sym-62662"></a>

## FGameplayTimingViewExtender::ExtendFilterMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 104 · function

```
void FGameplayTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 104–117

```
106 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
108   Завершает вызов без значения
111 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
112 Если (PerSessionData != nullptr)
114   Вызывает PerSessionData->GameplaySharedData->ExtendFilterMenu(InMenuBuilder)
115   Вызывает PerSessionData->AnimationSharedData->ExtendFilterMenu(InMenuBuilder)
```

<a id="sym-62663"></a>

## FGameplayTimingViewExtender::GetWorldToVisualize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 121 · function

```
UWorld * FGameplayTimingViewExtender::GetWorldToVisualize()
```

AST · строки 121–140

```
123 Объявляет — UWorld* World = nullptr;
125 Ветка препроцессора — #if WITH_EDITOR
126   Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
127   Если (GIsEditor && EditorEngine != nullptr && World == nullptr)
130     Записывает в World значение EditorEngine->PlayWorld != nullptr ? ToRawPtr(EditorEngine->PlayWorld) : EditorEngine->GetEditorWorldContext().World()
134 Если (!GIsEditor && World == nullptr)
136   Записывает в World значение GEngine->GetWorld()
139 Возвращает World
```

<a id="sym-62664"></a>

## FGameplayTimingViewExtender::TickVisualizers

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 144 · function

```
void FGameplayTimingViewExtender::TickVisualizers(float DeltaTime)
```

AST · строки 144–156

```
146 Ветка препроцессора — #if WITH_ENGINE
147   Объявляет — UWorld* WorldToVisualize = GetWorldToVisualize();
148   Если (WorldToVisualize)
150     Перебор — for(auto& PerSessionData : PerSessionDataMap)
152       Вызывает PerSessionData.Value.AnimationSharedData->DrawPoses(WorldToVisualize)
```

<a id="sym-62665"></a>

## FGameplayTimingViewExtender::GetCustomDebugObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.cpp, строка 160 · function

```
void FGameplayTimingViewExtender::GetCustomDebugObjects(const IAnimationBlueprintEditor & InAnimationBlueprintEditor,TArray<FCustomDebugObject> & OutDebugList)
```

AST · строки 160–166

```
162 Перебор — for(auto& PerSessionData : PerSessionDataMap)
164   Вызывает PerSessionData.Value.AnimationSharedData->GetCustomDebugObjects(InAnimationBlueprintEditor, OutDebugList)
```

<a id="sym-62666"></a>

## FGameplayTimingViewExtender::OnBeginSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.h, строка 19 · prototype

```
void FGameplayTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62658)

Комментарий исходника

```
Insights::ITimingViewExtender interface
```

<a id="sym-62667"></a>

## FGameplayTimingViewExtender::OnEndSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.h, строка 20 · prototype

```
void FGameplayTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62660)

<a id="sym-62668"></a>

## FGameplayTimingViewExtender::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.h, строка 21 · prototype

```
void FGameplayTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0063.md#sym-62661)

<a id="sym-62669"></a>

## FGameplayTimingViewExtender::ExtendFilterMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.h, строка 22 · prototype

```
void FGameplayTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0063.md#sym-62662)

<a id="sym-62670"></a>

## FGameplayTimingViewExtender::GetWorldToVisualize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.h, строка 26 · prototype

```
UWorld * FGameplayTimingViewExtender::GetWorldToVisualize()
```

[Разбор связанной реализации](symbols-0063.md#sym-62663)

Комментарий исходника

```
Gets a world to perform visualizations within, depending on context
```

<a id="sym-62671"></a>

## FGameplayTimingViewExtender::GetCustomDebugObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.h, строка 29 · prototype

```
void FGameplayTimingViewExtender::GetCustomDebugObjects(const IAnimationBlueprintEditor & InAnimationBlueprintEditor,TArray<FCustomDebugObject> & OutDebugList)
```

[Разбор связанной реализации](symbols-0063.md#sym-62665)

Комментарий исходника

```
Get custom debug objects for integration with anim blueprint debugging
```

<a id="sym-62672"></a>

## FGameplayTimingViewExtender::TickVisualizers

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTimingViewExtender.h, строка 33 · prototype

```
void FGameplayTimingViewExtender::TickVisualizers(float DeltaTime)
```

[Разбор связанной реализации](symbols-0063.md#sym-62664)

Комментарий исходника

```
Tick the visualizers
```

<a id="sym-62673"></a>

## FGameplayTraceModule::GetModuleInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.cpp, строка 11 · function

```
void FGameplayTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 11–15

```
13 Записывает в OutModuleInfo.Name значение ModuleName
14 Записывает в OutModuleInfo.DisplayName значение TEXT("Gameplay")
```

<a id="sym-62674"></a>

## FGameplayTraceModule::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.cpp, строка 17 · function

```
void FGameplayTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 17–26

```
19 Объявляет — TSharedPtr<FGameplayProvider> GameplayProvider = MakeShared<FGameplayProvider>(InSession);
20 Вызывает InSession.AddProvider(FGameplayProvider::ProviderName, GameplayProvider, GameplayProvider)
21 Объявляет — TSharedPtr<FAnimationProvider> AnimationProvider = MakeShared<FAnimationProvider>(InSession, *GameplayProvider);
22 Вызывает InSession.AddProvider(FAnimationProvider::ProviderName, AnimationProvider)
24 Вызывает InSession.AddAnalyzer(new FAnimationAnalyzer(InSession, *AnimationProvider))
25 Вызывает InSession.AddAnalyzer(new FGameplayAnalyzer(InSession, *GameplayProvider))
```

<a id="sym-62675"></a>

## FGameplayTraceModule::GetLoggers

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.cpp, строка 28 · function

```
void FGameplayTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 28–32

```
30 Вызывает OutLoggers.Add(TEXT("Object"))
31 Вызывает OutLoggers.Add(TEXT("Animation"))
```

<a id="sym-62676"></a>

## FGameplayTraceModule::GenerateReports

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.cpp, строка 34 · function

```
void FGameplayTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-62677"></a>

## ReadAnimationProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.cpp, строка 39 · function

```
const IAnimationProvider * ReadAnimationProvider(const TraceServices::IAnalysisSession & Session)
```

AST · строки 39–42

```
41 Возвращает Session.ReadProvider<IAnimationProvider>(FAnimationProvider::ProviderName)
```

<a id="sym-62678"></a>

## FGameplayTraceModule::GetModuleInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.h, строка 14 · prototype

```
void FGameplayTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0063.md#sym-62673)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-62679"></a>

## FGameplayTraceModule::OnAnalysisBegin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.h, строка 15 · prototype

```
void FGameplayTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0063.md#sym-62674)

<a id="sym-62680"></a>

## FGameplayTraceModule::GetLoggers

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.h, строка 16 · prototype

```
void FGameplayTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0063.md#sym-62675)

<a id="sym-62681"></a>

## FGameplayTraceModule::GenerateReports

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.h, строка 17 · prototype

```
void FGameplayTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0063.md#sym-62676)

<a id="sym-62682"></a>

## FGameplayTraceModule::GetCommandLineArgument

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.h, строка 18 · function

```
const TCHAR * FGameplayTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "objecttrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("objecttrace")
```

<a id="sym-62683"></a>

## ReadAnimationProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTraceModule.h, строка 24 · prototype

```
const IAnimationProvider * ReadAnimationProvider(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0063.md#sym-62677)

<a id="sym-62684"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 26 · prototype

```
INSIGHTS_IMPLEMENT_RTTI(FGameplayTimingEventsTrack)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-62685"></a>

## FGameplayTrack::GetAssociatedObjectId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 30 · function

```
RewindDebugger::FObjectId FGameplayTrack::GetAssociatedObjectId() const
```

AST · строки 30–33

```
32 Возвращает RewindDebugger::FObjectId{ ObjectId }
```

<a id="sym-62686"></a>

## FGameplayTrack::AddChildTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 35 · function

```
void FGameplayTrack::AddChildTrack(FGameplayTrack & InChildTrack)
```

AST · строки 35–46

```
37 Вызывает check(InChildTrack.Parent == nullptr)
38 Записывает в InChildTrack.Parent значение this
40 Вызывает Children.Add(&InChildTrack)
42 Вызывает Algo::Sort(Children, [](FGameplayTrack* InTrack0, FGameplayTrack* InTrack1) { return InTrack0->GetTimingTrack()->GetName() < InTrack1->GetTimingTrack()->GetName(); })
```

<a id="sym-62687"></a>

## FGameplayTrack::AddChildTrack::__anon92f397b50102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 43 · function

```
FGameplayTrack::AddChildTrack::__anon92f397b50102(FGameplayTrack* InTrack0, FGameplayTrack* InTrack1)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает InTrack0->GetTimingTrack()->GetName() < InTrack1->GetTimingTrack()->GetName()
```

<a id="sym-62688"></a>

## FGameplayTrack::FindChildTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 48 · function

```
TSharedPtr<FBaseTimingTrack> FGameplayTrack::FindChildTrack(uint64 InObjectId,TFunctionRef<bool (const FBaseTimingTrack & InTrack)> Callback) const
```

AST · строки 48–61

```
50 Перебор — for(const FGameplayTrack* ChildTrack : Children)
52   Если ( ChildTrack != nullptr && ChildTrack->ObjectId == InObjectId && Callback(ChildTrack->GetTimingTrack().Get()))
56     Возвращает ChildTrack->GetTimingTrack()
60 Возвращает nullptr
```

<a id="sym-62689"></a>

## IntervalsIntersect

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 63 · function

```
bool IntervalsIntersect(float Min1,float Max1,float Min2,float Max2)
```

AST · строки 63–66

```
65 Возвращает !(Max2 < Min1 || Max1 < Min2)
```

<a id="sym-62690"></a>

## FGameplayTrack::DrawHeaderForTimingTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 68 · function

```
void FGameplayTrack::DrawHeaderForTimingTrack(const ITimingTrackDrawContext & InContext,const FBaseTimingTrack & InTrack,bool bUsePreallocatedLayers) const
```

AST · строки 68–109

```
70 Объявляет — const float X = (float)Indent * GameplayTrackConstants::IndentSize;
71 Объявляет — const float Y = InTrack.GetPosY();
72 Объявляет — const float H = InTrack.GetHeight();
73 Объявляет — const float TrackNameH = H > 7.0f ? 12.0f : H;
74 Объявляет — const int32 HeaderBackgroundLayerId = bUsePreallocatedLayers ? InContext.GetHelper().GetHeaderBackgroundLayerId() : InContext.GetDrawContext().LayerId++;
75 Объявляет — const int32 HeaderTextLayerId = bUsePreallocatedLayers ? InContext.GetHelper().GetHeaderTextLayerId() : InContext.GetDrawContext().LayerId++;
77 Если (H > 0.0f && Y + H > InContext.GetViewport().GetTopOffset() && Y < InContext.GetViewport().GetHeight() - InContext.GetViewport().GetBottomOffset())
82   Вызывает InContext.GetDrawContext().DrawBox(HeaderBackgroundLayerId, X, Y, InContext.GetViewport().GetWidth(), 1.0f, InContext.GetHelper().GetWhiteBrush(), InContext.GetHelper().GetEdgeColor())
84   Если (H > 7.0f)
86     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
87     Объявляет — const float NameWidth = FontMeasureService->Measure(InTrack.GetName(), InContext.GetHelper().GetEventFont()).X;
88     Вызывает InContext.GetDrawContext().DrawBox(HeaderBackgroundLayerId, X, Y + 1.0f, NameWidth + 4.0f, TrackNameH, InContext.GetHelper().GetWhiteBrush(), InContext.GetHelper().GetEdgeColor())
89     Вызывает InContext.GetDrawContext().DrawText(HeaderTextLayerId, X + 2.0f, Y, InTrack.GetName(), InContext.GetHelper().GetEventFont(), InContext.GetHelper().GetTrackNameTextColor(InTrack))
91   Иначе
93     Вызывает InContext.GetDrawContext().DrawBox(HeaderBackgroundLayerId, X, Y + 1.0f, H, H, InContext.GetHelper().GetWhiteBrush(), InContext.GetHelper().GetEdgeColor())
98 Если (Parent && Parent->GetTimingTrack()->IsVisible())
100   Объявляет — const float ParentX = (float)Parent->GetIndent() * GameplayTrackConstants::IndentSize;
101   Объявляет — const float ParentY = FMath::Max(InContext.GetViewport().GetTopOffset(), Parent->GetTimingTrack()->GetPosY());
103   Если (IntervalsIntersect(ParentY, Y, InContext.GetViewport().GetTopOffset(), InContext.GetViewport().GetHeight() - InContext.GetViewport().GetBottomOffset()))
105     Вызывает InContext.GetDrawContext().DrawBox(HeaderBackgroundLayerId, ParentX, Y + (TrackNameH * 0.5f), X - ParentX, 1.0f, InContext.GetHelper().GetWhiteBrush(), InContext.GetHelper().GetEdgeColor())
106     Вызывает InContext.GetDrawContext().DrawBox(HeaderBackgroundLayerId, ParentX, ParentY, 1.0f, (Y - ParentY) + (TrackNameH * 0.5f), InContext.GetHelper().GetWhiteBrush(), InContext.GetHelper().GetEdgeColor())
```

<a id="sym-62691"></a>

## FGameplayTrack::GetWorldPostFix

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 111 · function

```
FText FGameplayTrack::GetWorldPostFix(const FWorldInfo & InWorldInfo)
```

AST · строки 111–143

```
113 Выбор ветви — switch (InWorldInfo.Type)
115   Ветка default
116     Возвращает LOCTEXT("Unknown", "Unknown")
117   Ветка FWorldInfo::EType::None
118     Возвращает LOCTEXT("None", "None")
119   Ветка FWorldInfo::EType::PIE
121     Выбор ветви — switch (InWorldInfo.NetMode)
123       Ветка FWorldInfo::ENetMode::Client
124         Возвращает FText::Format(LOCTEXT("ClientIndexFormat", "Client {0}"), InWorldInfo.PIEInstanceId - 1)
125       Ветка FWorldInfo::ENetMode::DedicatedServer
126         Возвращает LOCTEXT("ServerPostfix", "Server")
127       Ветка FWorldInfo::ENetMode::ListenServer
128         Возвращает LOCTEXT("ListenServerPostfix", "Listen Server")
129       Ветка FWorldInfo::ENetMode::Standalone
130         Возвращает InWorldInfo.bIsSimulating ? LOCTEXT("SimulateInEditorPostfix", "Simulate") : LOCTEXT("PlayInEditorPostfix", "PIE")
133   Ветка FWorldInfo::EType::Editor
134   Ветка FWorldInfo::EType::EditorPreview
135     Возвращает LOCTEXT("EditorPostfix", "Editor")
136   Ветка FWorldInfo::EType::Game
137   Ветка FWorldInfo::EType::GamePreview
138   Ветка FWorldInfo::EType::GameRPC
139     Возвращает LOCTEXT("GamePostfix", "Game")
140   Ветка FWorldInfo::EType::Inactive
141     Возвращает LOCTEXT("InactivePostfix", "Inactive")
```

<a id="sym-62692"></a>

## FGameplayTrack::GetWorldName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 145 · function

```
FText FGameplayTrack::GetWorldName(const TraceServices::IAnalysisSession & InAnalysisSession) const
```

AST · строки 145–160

```
147 Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
148 Если (GameplayProvider)
150   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
152   Если (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(ObjectId))
154     Объявляет — const FObjectInfo& WorldObjectInfo = GameplayProvider->GetObjectInfo(WorldInfo->Id);
155     Возвращает FText::Format(LOCTEXT("WorldNameFormat", "{0} ({1})"), FText::FromString(WorldObjectInfo.Name), GetWorldPostFix(*WorldInfo))
159 Возвращает LOCTEXT("UnknownWorld", "Unknown")
```

<a id="sym-62693"></a>

## FGameplayTimingEventsTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 162 · function

```
void FGameplayTimingEventsTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

Передаёт управление GetVariantsAtTime с аргументами InFrame.StartTime, OutVariants. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает GetVariantsAtTime(InFrame.StartTime, OutVariants)
```

<a id="sym-62694"></a>

## FGameplayTimingEventsTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 167 · function

```
void FGameplayTimingEventsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 167–184

```
169 Вызывает MenuBuilder.BeginSection("View", LOCTEXT("ViewHeader", "View"))
171 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ViewProperties", "View Properties"), LOCTEXT("ViewProperties_Tooltip", "Open a window to view the properties of this track. You can scrub the timeline to see properties change in real-time."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ GameplaySharedData.OpenTrackVariantsTab(GetGameplayTrack()); }) ), NAME_None, EUserInterfaceActionType::Button )
183 Вызывает MenuBuilder.EndSection()
```

<a id="sym-62695"></a>

## FGameplayTimingEventsTrack::BuildContextMenu::__anon92f397b50202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.cpp, строка 177 · function

```
FGameplayTimingEventsTrack::BuildContextMenu::__anon92f397b50202()
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Вызывает GameplaySharedData.OpenTrackVariantsTab(GetGameplayTrack())
```

<a id="sym-62696"></a>

## FGameplayTrack::FGameplayTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 31 · function

```
FGameplayTrack::FGameplayTrack(FBaseTimingTrack & InTimingTrack,uint64 InObjectId)
```

AST · строки 31–37

```
32 Инициализирует — : TimingTrack(InTimingTrack) , ObjectId(InObjectId) , Parent(nullptr) , Indent(0)
36 Пустое тело функции.
```

<a id="sym-62697"></a>

## FGameplayTrack::GetObjectId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 40 · function

```
uint64 FGameplayTrack::GetObjectId() const
```

AST · строки 40–40

```
40 Возвращает ObjectId
```

<a id="sym-62698"></a>

## FGameplayTrack::GetAssociatedObjectId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 42 · prototype

```
RewindDebugger::FObjectId FGameplayTrack::GetAssociatedObjectId() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62685)

<a id="sym-62699"></a>

## FGameplayTrack::GetParentTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 45 · function

```
FGameplayTrack * FGameplayTrack::GetParentTrack()
```

AST · строки 45–45

```
45 Возвращает Parent
```

<a id="sym-62700"></a>

## FGameplayTrack::GetChildTracks

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 48 · function

```
TArrayView<FGameplayTrack * > FGameplayTrack::GetChildTracks()
```

AST · строки 48–48

```
48 Возвращает Children
```

<a id="sym-62701"></a>

## FGameplayTrack::AddChildTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 51 · prototype

```
void FGameplayTrack::AddChildTrack(FGameplayTrack & InChildTrack)
```

[Разбор связанной реализации](symbols-0063.md#sym-62686)

Комментарий исходника

```
Add a child track
```

<a id="sym-62702"></a>

## FGameplayTrack::FindChildTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 54 · prototype

```
TSharedPtr<FBaseTimingTrack> FGameplayTrack::FindChildTrack(uint64 InObjectId,TFunctionRef<bool (const FBaseTimingTrack & InTrack)> Callback) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62688)

Комментарий исходника

```
Find a child track using the specified callback
```

<a id="sym-62703"></a>

## FGameplayTrack::DrawHeaderForTimingTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 57 · prototype

```
void FGameplayTrack::DrawHeaderForTimingTrack(const ITimingTrackDrawContext & InContext,const FBaseTimingTrack & InTrack,bool bUsePreallocatedLayers) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62690)

Комментарий исходника

```
Helper to draw the name for a timing track (uses indentation etc.)
```

<a id="sym-62704"></a>

## FGameplayTrack::GetTimingTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 60 · function

```
TSharedRef<FBaseTimingTrack> FGameplayTrack::GetTimingTrack() const
```

Возвращает результат TimingTrack.AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает TimingTrack.AsShared()
```

<a id="sym-62705"></a>

## FGameplayTrack::SetIndent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 63 · function

```
void FGameplayTrack::SetIndent(uint32 InIndent)
```

Выполняет присваивание Indent из InIndent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в Indent значение InIndent
```

<a id="sym-62706"></a>

## FGameplayTrack::GetIndent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 66 · function

```
uint32 FGameplayTrack::GetIndent() const
```

AST · строки 66–66

```
66 Возвращает Indent
```

<a id="sym-62707"></a>

## FGameplayTrack::GetWorldName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 69 · prototype

```
FText FGameplayTrack::GetWorldName(const TraceServices::IAnalysisSession & InAnalysisSession) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62692)

Комментарий исходника

```
Get the world name for this object
```

<a id="sym-62708"></a>

## FGameplayTrack::GetWorldPostFix

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 72 · prototype

```
FText FGameplayTrack::GetWorldPostFix(const FWorldInfo & InWorldInfo)
```

[Разбор связанной реализации](symbols-0063.md#sym-62691)

Комментарий исходника

```
Helper function to find a postfix for a world (e.g. "Client 0", "Server" etc.)
```

<a id="sym-62709"></a>

## TGameplayTrackMixin::TGameplayTrackMixin

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 97 · function

```
TGameplayTrackMixin::TGameplayTrackMixin(uint64 InObjectId,const FText & InName)
```

AST · строки 97–101

```
98 Инициализирует — : Base(InName.ToString()) , GameplayTrack(*this, InObjectId)
100 Пустое тело функции.
```

<a id="sym-62710"></a>

## TGameplayTrackMixin::GetGameplayTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 104 · function

```
FGameplayTrack & TGameplayTrackMixin::GetGameplayTrack()
```

Границы Ctags · строки 104–104

```
104 Возвращает GameplayTrack
```

<a id="sym-62711"></a>

## TGameplayTrackMixin::GetGameplayTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 107 · function

```
const FGameplayTrack & TGameplayTrackMixin::GetGameplayTrack() const
```

Границы Ctags · строки 107–107

```
107 Возвращает GameplayTrack
```

<a id="sym-62712"></a>

## FGameplayTimingEventsTrack::FGameplayTimingEventsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 119 · function

```
FGameplayTimingEventsTrack::FGameplayTimingEventsTrack(const FGameplaySharedData & InGameplaySharedData,uint64 InObjectId,const FText & InName)
```

AST · строки 119–122

```
120 Инициализирует — : TGameplayTrackMixin<FTimingEventsTrack>(InObjectId, InName) , GameplaySharedData(InGameplaySharedData)
122 Пустое тело функции.
```

<a id="sym-62713"></a>

## FGameplayTimingEventsTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 124 · prototype

```
void FGameplayTimingEventsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0063.md#sym-62694)

<a id="sym-62714"></a>

## FGameplayTimingEventsTrack::GetVariantsAtTime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 127 · function

```
void FGameplayTimingEventsTrack::GetVariantsAtTime(double InTime,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-62715"></a>

## FGameplayTimingEventsTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/GameplayTrack.h, строка 128 · prototype

```
void FGameplayTimingEventsTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62693)

<a id="sym-62716"></a>

## RewindDebugger::FInertializationsTrack::FInertializationsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 26 · function

```
RewindDebugger::FInertializationsTrack::FInertializationsTrack(uint64 InObjectId)
```

AST · строки 26–29

```
26 Инициализирует — : ObjectId(InObjectId)
28 Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.InertialBlending.Icon", "AnimGraph.Attribute.InertialBlending.Icon")
```

<a id="sym-62717"></a>

## RewindDebugger::FInertializationsTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 31 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FInertializationsTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 31–34

```
33 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62718"></a>

## RewindDebugger::FInertializationsTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 36 · function

```
bool RewindDebugger::FInertializationsTrack::UpdateInternal()
```

AST · строки 36–87

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInertializationsTrack::UpdateInternal)
39 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
41 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
43 Объявляет — bool bChanged = false;
46 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
47 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
48 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
51 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
53 Если (AnimationProvider)
55   Объявляет — TArray<TPair<int32,EInertializationType>, TInlineAllocator<8>> Nodes;
57   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
58   Вызывает AnimationProvider->EnumerateInertializationNodes(ObjectId, [&Nodes] (uint32 NodeId, EInertializationType Type) { Nodes.Add({ NodeId, Type }); })
64   Если (Children.Num() != Nodes.Num())
66     Записывает в bChanged значение true
69   Вызывает Children.SetNum(Nodes.Num())
70   Цикл — for(int32 NodeIdx = 0; NodeIdx < Nodes.Num(); NodeIdx++)
72     Если (!Children[NodeIdx].IsValid() || Children[NodeIdx]->GetNodeId() != Nodes[NodeIdx].Key)
74       Записывает в Children[NodeIdx] значение MakeShared<FInertializationTrack>(ObjectId, Nodes[NodeIdx].Key, Nodes[NodeIdx].Value == EInertializationType::DeadBlending ? LOCTEXT("DeadBlending","DeadBlending") : LOCTEXT("Inertialization","Inertialization"))
76       Записывает в bChanged значение true
79     Если (Children[NodeIdx]->Update())
81       Записывает в bChanged значение true
86 Возвращает bChanged
```

<a id="sym-62719"></a>

## RewindDebugger::FInertializationsTrack::UpdateInternal::__anon5067a6ee0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 59 · function

```
RewindDebugger::FInertializationsTrack::UpdateInternal::__anon5067a6ee0102(uint32 NodeId, EInertializationType Type)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [&Nodes]
60 Вызывает Nodes.Add({ NodeId, Type })
```

<a id="sym-62720"></a>

## RewindDebugger::FInertializationsTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 89 · function

```
TSharedPtr<SWidget> RewindDebugger::FInertializationsTrack::GetDetailsViewInternal()
```

AST · строки 89–94

```
91 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
92 Возвращает SNew(SInertializationDetailsView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); })
```

<a id="sym-62721"></a>

## RewindDebugger::FInertializationsTrack::GetDetailsViewInternal::__anon5067a6ee0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 93 · function

```
RewindDebugger::FInertializationsTrack::GetDetailsViewInternal::__anon5067a6ee0202
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [RewindDebugger]
93 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62722"></a>

## RewindDebugger::FInertializationTrack::FInertializationTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 97 · function

```
RewindDebugger::FInertializationTrack::FInertializationTrack(uint64 InObjectId,int32 InNodeId,const FText & Name)
```

AST · строки 97–104

```
98 Инициализирует — : NodeId(InNodeId) , CurveName(Name) , ObjectId(InObjectId)
102 Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.InertialBlending.Icon", "AnimGraph.Attribute.InertialBlending.Icon")
103 Вызывает SetIsExpanded(false)
```

<a id="sym-62723"></a>

## RewindDebugger::FInertializationTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 106 · function

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FInertializationTrack::GetCurveData() const
```

AST · строки 106–116

```
108 Если (!CurveData.IsValid())
110   Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
113 Операция — CurvesUpdateRequested++
115 Возвращает CurveData
```

<a id="sym-62724"></a>

## RewindDebugger::FInertializationTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 118 · function

```
bool RewindDebugger::FInertializationTrack::UpdateInternal()
```

AST · строки 118–152

```
120 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
123 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
124 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
125 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
127 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
128 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
130 Если (CurvesUpdateRequested > 10 && AnimationProvider)
132   Объявляет — auto& CurvePoints = CurveData->Points;
133   Вызывает CurvePoints.SetNum(0,EAllowShrinking::No)
135   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
136   Вызывает AnimationProvider->ReadInertializationTimeline(ObjectId, [AnalysisSession, StartTime, EndTime, &CurvePoints, this](const IAnimationProvider::InertializationTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [&CurvePoints, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FInertializationMessage& InMessage) { if (InMessage.NodeId == NodeId) { CurvePoints.Add({ InMessage.RecordingTime,InMessage.Weight }); } return TraceServices::EEventEnumerate::Continue; }); })
148   Записывает в CurvesUpdateRequested значение 0
151 Возвращает false
```

<a id="sym-62725"></a>

## RewindDebugger::FInertializationTrack::UpdateInternal::__anon5067a6ee0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 137 · function

```
RewindDebugger::FInertializationTrack::UpdateInternal::__anon5067a6ee0302(const IAnimationProvider::InertializationTimeline& InTimeline)
```

Лямбда AST · строки 137–146

```
136 Захват лямбды — [AnalysisSession, StartTime, EndTime, &CurvePoints, this]
138 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [&CurvePoints, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FInertializationMessage& InMessage) { if (InMessage.NodeId == NodeId) { CurvePoints.Add({ InMessage.RecordingTime,InMessage.Weight }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62726"></a>

## RewindDebugger::FInertializationTrack::UpdateInternal::__anon5067a6ee0302::__anon5067a6ee0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 139 · function

```
RewindDebugger::FInertializationTrack::UpdateInternal::__anon5067a6ee0302::__anon5067a6ee0402(double InStartTime, double InEndTime, uint32 InDepth, const FInertializationMessage& InMessage)
```

Лямбда AST · строки 139–145

```
138 Захват лямбды — [&CurvePoints, AnalysisSession, this]
140 Если (InMessage.NodeId == NodeId)
142   Вызывает CurvePoints.Add({ InMessage.RecordingTime,InMessage.Weight })
144 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62727"></a>

## RewindDebugger::MakeInertializationCurveColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 154 · function

```
FLinearColor RewindDebugger::MakeInertializationCurveColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 154–160

```
156 Объявляет — FRandomStream Stream(InSeed);
157 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
158 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
159 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-62728"></a>

## RewindDebugger::FInertializationTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 162 · function

```
TSharedPtr<SWidget> RewindDebugger::FInertializationTrack::GetTimelineViewInternal()
```

AST · строки 162–184

```
164 Объявляет — FLinearColor Color;
165 Записывает в Color значение MakeInertializationCurveColor(CityHash32(reinterpret_cast<char*>(&NodeId), 8))
166 Записывает в Color.A значение 0.5f
168 Объявляет — FLinearColor CurveColor = Color;
169 Обновляет CurveColor.R операцией *= с 0.5
170 Обновляет CurveColor.G операцией *= с 0.5
171 Обновляет CurveColor.B операцией *= с 0.5
173 Объявляет — TSharedPtr<SCurveTimelineView> CurveTimelineView = SNew(SCurveTimelineView) .TrackName(GetDisplayNameInternal()) .FillColor(Color) .CurveColor(CurveColor) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(true) .CurveData_Raw(this, &FInertializationTrack::GetCurveData);
181 Вызывает CurveTimelineView->SetFixedRange(0, 1)
183 Возвращает CurveTimelineView
```

<a id="sym-62729"></a>

## RewindDebugger::FInertializationTrack::GetTimelineViewInternal::__anon5067a6ee0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 177 · function

```
RewindDebugger::FInertializationTrack::GetTimelineViewInternal::__anon5067a6ee0502()
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — []
177 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62730"></a>

## RewindDebugger::FInertializationTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 186 · function

```
TSharedPtr<SWidget> RewindDebugger::FInertializationTrack::GetDetailsViewInternal()
```

AST · строки 186–193

```
188 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
189 Объявляет — TSharedPtr<SInertializationDetailsView> InertializationDetailsView = SNew(SInertializationDetailsView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
191 Вызывает InertializationDetailsView->SetFilter(NodeId)
192 Возвращает InertializationDetailsView
```

<a id="sym-62731"></a>

## RewindDebugger::FInertializationTrack::GetDetailsViewInternal::__anon5067a6ee0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 190 · function

```
RewindDebugger::FInertializationTrack::GetDetailsViewInternal::__anon5067a6ee0602
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [RewindDebugger]
190 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62732"></a>

## RewindDebugger::FInertializationTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 195 · function

```
bool RewindDebugger::FInertializationTrack::HandleDoubleClickInternal()
```

AST · строки 195–251

```
198 Ветка препроцессора — #if WITH_EDITOR
199   Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
200   Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
202     Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
204       Объявляет — FString AnimInstanceClassPathName;
206       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
207       Если (const FObjectInfo* AnimInstanceInfo = GameplayProvider->FindObjectInfo(ObjectId))
209         Если (const FClassInfo* AnimInstanceClassInfo = GameplayProvider->FindClassInfo(AnimInstanceInfo->ClassId))
211           Записывает в AnimInstanceClassPathName значение AnimInstanceClassInfo->PathName
216       Если (!AnimInstanceClassPathName.IsEmpty())
218         Объявляет — TSoftObjectPtr<UAnimBlueprintGeneratedClass> InstanceClass;
219         Записывает в InstanceClass значение FSoftObjectPath(AnimInstanceClassPathName)
221         Если (InstanceClass.LoadSynchronous())
223           Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy))
225             Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
227             Если (UObject* SelectedInstance = FObjectTrace::GetObjectFromId(ObjectId))
229               Вызывает AnimBlueprint->SetObjectBeingDebugged(SelectedInstance)
232             Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
234               Объявляет — int32 AnimNodeIndex = InstanceClass.Get()->GetAnimNodeProperties().Num() - NodeId - 1;
235               Объявляет — TWeakObjectPtr<const UEdGraphNode>* GraphNode = InstanceClass.Get()->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(AnimNodeIndex);
236               Если (GraphNode != nullptr && GraphNode->Get())
238                 Вызывает AnimBlueprintEditor->JumpToHyperlink(GraphNode->Get())
242             Возвращает true
250 Возвращает false
```

<a id="sym-62733"></a>

## RewindDebugger::FInertializationsTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 254 · function

```
FName RewindDebugger::FInertializationsTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 254–257

```
256 Возвращает UAnimInstance::StaticClass()->GetFName()
```

<a id="sym-62734"></a>

## RewindDebugger::FInertializationsTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 260 · function

```
FName RewindDebugger::FInertializationsTrackCreator::GetNameInternal() const
```

AST · строки 260–263

```
262 Возвращает InertializationsName
```

<a id="sym-62735"></a>

## RewindDebugger::FInertializationsTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 265 · function

```
void RewindDebugger::FInertializationsTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 265–268

```
267 Вызывает Types.Add({InertializationsName, LOCTEXT("Inertializations", "Inertializations")})
```

<a id="sym-62736"></a>

## RewindDebugger::FInertializationsTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 270 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::FInertializationsTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 270–273

```
272 Возвращает MakeShared<RewindDebugger::FInertializationsTrack>(InObjectId.GetMainId())
```

<a id="sym-62737"></a>

## RewindDebugger::FInertializationsTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 275 · function

```
bool RewindDebugger::FInertializationsTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 275–289

```
277 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInertializationsTrack::HasDebugInfoInternal)
278 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
279 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
281   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
282   Если (AnimationProvider->ReadInertializationTimeline(InObjectId.GetMainId(), [](const IAnimationProvider::InertializationTimeline& InTimeline){}))
284     Возвращает true
288 Возвращает false
```

<a id="sym-62738"></a>

## RewindDebugger::FInertializationsTrackCreator::HasDebugInfoInternal::__anon5067a6ee0702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.cpp, строка 282 · function

```
RewindDebugger::FInertializationsTrackCreator::HasDebugInfoInternal::__anon5067a6ee0702(const IAnimationProvider::InertializationTimeline& InTimeline)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — []
282 Пустое тело функции.
```

<a id="sym-62739"></a>

## RewindDebugger::FInertializationTrack::FInertializationTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 18 · prototype

```
RewindDebugger::FInertializationTrack::FInertializationTrack(uint64 InObjectId,int32 NodeId,const FText & Name)
```

[Разбор связанной реализации](symbols-0063.md#sym-62722)

<a id="sym-62740"></a>

## RewindDebugger::FInertializationTrack::GetNodeId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 19 · function

```
int32 RewindDebugger::FInertializationTrack::GetNodeId() const
```

AST · строки 19–19

```
19 Возвращает NodeId
```

<a id="sym-62741"></a>

## RewindDebugger::FInertializationTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 22 · prototype

```
bool RewindDebugger::FInertializationTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62724)

<a id="sym-62742"></a>

## RewindDebugger::FInertializationTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 23 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FInertializationTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62728)

<a id="sym-62743"></a>

## RewindDebugger::FInertializationTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 24 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FInertializationTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62730)

<a id="sym-62744"></a>

## RewindDebugger::FInertializationTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 26 · function

```
FName RewindDebugger::FInertializationTrack::GetNameInternal() const
```

AST · строки 26–26

```
26 Возвращает "Inertialization"
```

<a id="sym-62745"></a>

## RewindDebugger::FInertializationTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 27 · function

```
FSlateIcon RewindDebugger::FInertializationTrack::GetIconInternal()
```

AST · строки 27–27

```
27 Возвращает Icon
```

<a id="sym-62746"></a>

## RewindDebugger::FInertializationTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 28 · function

```
FText RewindDebugger::FInertializationTrack::GetDisplayNameInternal() const
```

AST · строки 28–28

```
28 Возвращает CurveName
```

<a id="sym-62747"></a>

## RewindDebugger::FInertializationTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 29 · function

```
uint64 RewindDebugger::FInertializationTrack::GetObjectIdInternal() const
```

AST · строки 29–29

```
29 Возвращает ObjectId
```

<a id="sym-62748"></a>

## RewindDebugger::FInertializationTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 30 · prototype

```
bool RewindDebugger::FInertializationTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62732)

<a id="sym-62749"></a>

## RewindDebugger::FInertializationTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 32 · prototype

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FInertializationTrack::GetCurveData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62723)

<a id="sym-62750"></a>

## RewindDebugger::FInertializationsTrack::FInertializationsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 47 · prototype

```
RewindDebugger::FInertializationsTrack::FInertializationsTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62716)

<a id="sym-62751"></a>

## RewindDebugger::FInertializationsTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 50 · prototype

```
bool RewindDebugger::FInertializationsTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62718)

<a id="sym-62752"></a>

## RewindDebugger::FInertializationsTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 51 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FInertializationsTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62720)

<a id="sym-62753"></a>

## RewindDebugger::FInertializationsTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 52 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FInertializationsTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62717)

<a id="sym-62754"></a>

## RewindDebugger::FInertializationsTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 54 · function

```
FName RewindDebugger::FInertializationsTrack::GetNameInternal() const
```

AST · строки 54–54

```
54 Возвращает "Inertializations"
```

<a id="sym-62755"></a>

## RewindDebugger::FInertializationsTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 55 · function

```
FText RewindDebugger::FInertializationsTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "Inertializations Track Name", "Inertializations". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает NSLOCTEXT("RewindDebugger", "Inertializations Track Name", "Inertializations")
```

<a id="sym-62756"></a>

## RewindDebugger::FInertializationsTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 56 · function

```
uint64 RewindDebugger::FInertializationsTrack::GetObjectIdInternal() const
```

AST · строки 56–56

```
56 Возвращает ObjectId
```

<a id="sym-62757"></a>

## RewindDebugger::FInertializationsTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 58 · function

```
FSlateIcon RewindDebugger::FInertializationsTrack::GetIconInternal()
```

AST · строки 58–58

```
58 Возвращает Icon
```

<a id="sym-62758"></a>

## RewindDebugger::FInertializationsTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 69 · prototype

```
FName RewindDebugger::FInertializationsTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62733)

<a id="sym-62759"></a>

## RewindDebugger::FInertializationsTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 70 · prototype

```
FName RewindDebugger::FInertializationsTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62734)

<a id="sym-62760"></a>

## RewindDebugger::FInertializationsTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 71 · prototype

```
void RewindDebugger::FInertializationsTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62735)

<a id="sym-62761"></a>

## RewindDebugger::FInertializationsTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 72 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FInertializationsTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62762"></a>

## RewindDebugger::FInertializationsTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/InertializationsTrack.h, строка 73 · prototype

```
bool RewindDebugger::FInertializationsTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62737)

<a id="sym-62763"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 21 · function

```
INSIGHTS_IMPLEMENT_RTTI(FMontageTrack)
```

Границы Ctags · строки 21–29

```
27 Вызывает EnableOptions(ShowLabelsOption)
28 Записывает в Layout значение EGameplayGraphLayout::Stack
```

<a id="sym-62764"></a>

## FMontageTrack::AddAllSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 31 · function

```
void FMontageTrack::AddAllSeries()
```

AST · строки 31–107

```
33 Операция — struct FSeriesDescription { FText Name; FText Description; FMontageSeries::ESeriesType Type; bool bEnabled; }
41 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
42 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
44 Если (AnimationProvider && GameplayProvider)
46   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
47   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
49   Вызывает AnimationProvider->EnumerateMontageIds(GetGameplayTrack().GetObjectId(), [this, &AnimationProvider, &GameplayProvider](uint64 InMontageId) { if(!AllSeries.ContainsByPredicate([InMontageId](const TSharedPtr<FGraphSeries>& InSeries){ return StaticCastSharedPtr<FMontageSeries>(InSeries)->MontageId == InMontageId; })) { static const FSeriesDescription SeriesDescriptions[] = { { LOCTEXT("SeriesNameWeight", "Weight"), LOCTEXT("SeriesDescWeight", "The final effective weight that this montage was played at"), FMontageSeries::ESeriesType::Weight, true }, { LOCTEXT("SeriesNamePosition", "Position"), LOCTEXT("SeriesDescPosition", "The playback position of this montage"), FMontageSeries::ESeriesType::Position, false }, }; auto MakeCurveSeriesColor = [](uint32 Hash, bool bInLine) { FRandomStream Stream(Hash); const uint8 Hue = (uint8)Stream.RandHelper(255); const uint8 SatVal = bInLine ? 196 : 128; return FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal); }; const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMontageId); auto AddSeries = [this, GameplayProvider, MakeCurveSeriesColor](const FSeriesDescription& InSeriesDescription, const TCHAR* InAssetName, uint64 InMontageId) { FString SeriesName = FText::Format(LOCTEXT("SeriesNameFormat", "{0} - {1}"), FText::FromString(InAssetName), InSeriesDescription.Name).ToString(); TSharedRef<FMontageSeries> Series = MakeShared<FMontageSeries>(); Series->SetName(SeriesName); Series->SetDescription(InSeriesDescription.Description.ToString()); uint32 Hash = GetTypeHash(SeriesName) % 255; const FLinearColor LineColor = MakeCurveSeriesColor(Hash, true); const FLinearColor FillColor = MakeCurveSeriesColor(Hash, false); Series->SetColor(LineColor, LineColor, FillColor); Series->MontageId = InMontageId; Series->Type = InSeriesDescription.Type; Series->SetVisibility(true); Series->SetBaselineY(25.0f); Series->SetScaleY(20.0f); Series->EnableAutoZoom(); AllSeries.Add(Series); }; for (const FSeriesDescription& SeriesDescription : SeriesDescriptions) { AddSeries(SeriesDescription, MontageInfo.Name, InMontageId); } } })
```

<a id="sym-62765"></a>

## FMontageTrack::AddAllSeries::__anond3d349f00102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 50 · function

```
FMontageTrack::AddAllSeries::__anond3d349f00102(uint64 InMontageId)
```

Лямбда AST · строки 50–105

```
49 Захват лямбды — [this, &AnimationProvider, &GameplayProvider]
51 Если (!AllSeries.ContainsByPredicate([InMontageId](const TSharedPtr<FGraphSeries>& InSeries){ return StaticCastSharedPtr<FMontageSeries>(InSeries)->MontageId == InMontageId; }))
53   Объявляет — static const FSeriesDescription SeriesDescriptions[] = { { LOCTEXT("SeriesNameWeight", "Weight"), LOCTEXT("SeriesDescWeight", "The final effective weight that this montage was played at"), FMontageSeries::ESeriesType::Weight, true }, { LOCTEXT("SeriesNamePosition", "Position"), LOCTEXT("SeriesDescPosition", "The playback position of this montage"), FMontageSeries::ESeriesType::Position, false }, };
68   Объявляет — auto MakeCurveSeriesColor = [](uint32 Hash, bool bInLine) { FRandomStream Stream(Hash); const uint8 Hue = (uint8)Stream.RandHelper(255); const uint8 SatVal = bInLine ? 196 : 128; return FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal); };
76   Объявляет — const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMontageId);
78   Объявляет — auto AddSeries = [this, GameplayProvider, MakeCurveSeriesColor](const FSeriesDescription& InSeriesDescription, const TCHAR* InAssetName, uint64 InMontageId) { FString SeriesName = FText::Format(LOCTEXT("SeriesNameFormat", "{0} - {1}"), FText::FromString(InAssetName), InSeriesDescription.Name).ToString(); TSharedRef<FMontageSeries> Series = MakeShared<FMontageSeries>(); Series->SetName(SeriesName); Series->SetDescription(InSeriesDescription.Description.ToString()); uint32 Hash = GetTypeHash(SeriesName) % 255; const FLinearColor LineColor = MakeCurveSeriesColor(Hash, true); const FLinearColor FillColor = MakeCurveSeriesColor(Hash, false); Series->SetColor(LineColor, LineColor, FillColor); Series->MontageId = InMontageId; Series->Type = InSeriesDescription.Type; Series->SetVisibility(true); Series->SetBaselineY(25.0f); Series->SetScaleY(20.0f); Series->EnableAutoZoom(); AllSeries.Add(Series); };
100   Перебор — for (const FSeriesDescription& SeriesDescription : SeriesDescriptions)
102     Вызывает AddSeries(SeriesDescription, MontageInfo.Name, InMontageId)
```

<a id="sym-62766"></a>

## FMontageTrack::AddAllSeries::__anond3d349f00102::__anond3d349f00202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 51 · function

```
FMontageTrack::AddAllSeries::__anond3d349f00102::__anond3d349f00202(const TSharedPtr<FGraphSeries>& InSeries)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [InMontageId]
51 Возвращает StaticCastSharedPtr<FMontageSeries>(InSeries)->MontageId == InMontageId
```

<a id="sym-62767"></a>

## FMontageTrack::AddAllSeries::__anond3d349f00102::__anond3d349f00302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 69 · function

```
FMontageTrack::AddAllSeries::__anond3d349f00102::__anond3d349f00302(uint32 Hash, bool bInLine)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — []
70 Объявляет — FRandomStream Stream(Hash);
71 Объявляет — const uint8 Hue = (uint8)Stream.RandHelper(255);
72 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
73 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-62768"></a>

## FMontageTrack::AddAllSeries::__anond3d349f00102::__anond3d349f00402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 79 · function

```
FMontageTrack::AddAllSeries::__anond3d349f00102::__anond3d349f00402(const FSeriesDescription& InSeriesDescription, const TCHAR* InAssetName, uint64 InMontageId)
```

Лямбда AST · строки 79–98

```
78 Захват лямбды — [this, GameplayProvider, MakeCurveSeriesColor]
80 Объявляет — FString SeriesName = FText::Format(LOCTEXT("SeriesNameFormat", "{0} - {1}"), FText::FromString(InAssetName), InSeriesDescription.Name).ToString();
82 Объявляет — TSharedRef<FMontageSeries> Series = MakeShared<FMontageSeries>();
84 Вызывает Series->SetName(SeriesName)
85 Вызывает Series->SetDescription(InSeriesDescription.Description.ToString())
86 Объявляет — uint32 Hash = GetTypeHash(SeriesName) % 255;
87 Объявляет — const FLinearColor LineColor = MakeCurveSeriesColor(Hash, true);
88 Объявляет — const FLinearColor FillColor = MakeCurveSeriesColor(Hash, false);
89 Вызывает Series->SetColor(LineColor, LineColor, FillColor)
91 Записывает в Series->MontageId значение InMontageId
92 Записывает в Series->Type значение InSeriesDescription.Type
93 Вызывает Series->SetVisibility(true)
94 Вызывает Series->SetBaselineY(25.0f)
95 Вызывает Series->SetScaleY(20.0f)
96 Вызывает Series->EnableAutoZoom()
97 Вызывает AllSeries.Add(Series)
```

<a id="sym-62769"></a>

## FMontageTrack::UpdateSeriesBoundsHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 110 · function

```
bool FMontageTrack::UpdateSeriesBoundsHelper(FMontageSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

AST · строки 110–139

```
112 Объявляет — bool bFoundEvents = false;
114 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
116 Если (AnimationProvider)
118   Записывает в InSeries.CurrentMin значение 0.0
119   Записывает в InSeries.CurrentMax значение 0.0
121   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
122   Вызывает AnimationProvider->ReadMontageTimeline(GetGameplayTrack().GetObjectId(), [&bFoundEvents, &InViewport, &InSeries, &Projection](const FAnimationProvider::AnimMontageTimeline& InTimeline) { InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [&bFoundEvents, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if (InMessage.MontageId == InSeries.MontageId ) { const float Value = Invoke(Projection, InMessage); InSeries.CurrentMin = FMath::Min(InSeries.CurrentMin, Value); InSeries.CurrentMax = FMath::Max(InSeries.CurrentMax, Value); bFoundEvents = true; } return TraceServices::EEventEnumerate::Continue; }); })
138 Возвращает bFoundEvents
```

<a id="sym-62770"></a>

## FMontageTrack::UpdateSeriesBoundsHelper::__anond3d349f00502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 123 · function

```
FMontageTrack::UpdateSeriesBoundsHelper::__anond3d349f00502(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 123–135

```
122 Захват лямбды — [&bFoundEvents, &InViewport, &InSeries, &Projection]
124 Вызывает InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [&bFoundEvents, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if (InMessage.MontageId == InSeries.MontageId ) { const float Value = Invoke(Projection, InMessage); InSeries.CurrentMin = FMath::Min(InSeries.CurrentMin, Value); InSeries.CurrentMax = FMath::Max(InSeries.CurrentMax, Value); bFoundEvents = true; } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62771"></a>

## FMontageTrack::UpdateSeriesBoundsHelper::__anond3d349f00502::__anond3d349f00602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 125 · function

```
FMontageTrack::UpdateSeriesBoundsHelper::__anond3d349f00502::__anond3d349f00602(double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 125–134

```
124 Захват лямбды — [&bFoundEvents, &InSeries, &Projection]
126 Если (InMessage.MontageId == InSeries.MontageId )
128   Объявляет — const float Value = Invoke(Projection, InMessage);
129   Записывает в InSeries.CurrentMin значение FMath::Min(InSeries.CurrentMin, Value)
130   Записывает в InSeries.CurrentMax значение FMath::Max(InSeries.CurrentMax, Value)
131   Записывает в bFoundEvents значение true
133 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62772"></a>

## FMontageTrack::UpdateSeriesBounds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 142 · function

```
bool FMontageTrack::UpdateSeriesBounds(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 142–153

```
144 Объявляет — FMontageSeries& MontageSeries = *static_cast<FMontageSeries*>(&InSeries);
145 Выбор ветви — switch (MontageSeries.Type)
147   Ветка FMontageSeries::ESeriesType::Weight
148     Возвращает UpdateSeriesBoundsHelper(MontageSeries, InViewport, &FAnimMontageMessage::Weight)
149   Ветка FMontageSeries::ESeriesType::Position
150     Возвращает UpdateSeriesBoundsHelper(MontageSeries, InViewport, &FAnimMontageMessage::Position)
152 Возвращает false
```

<a id="sym-62773"></a>

## FMontageTrack::UpdateSeriesHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 156 · function

```
void FMontageTrack::UpdateSeriesHelper(FMontageSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

AST · строки 156–184

```
158 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
160 Если (AnimationProvider)
162   Объявляет — FGraphTrackBuilder Builder(*this, InSeries, InViewport);
164   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
165   Вызывает AnimationProvider->ReadMontageTimeline(GetGameplayTrack().GetObjectId(), [this, &AnimationProvider, &Builder, &InViewport, &InSeries, &Projection](const FAnimationProvider::AnimMontageTimeline& InTimeline) { uint16 FrameCounter = 0; uint16 LastFrameWithMontage = 0; InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [this, &FrameCounter, &LastFrameWithMontage, &Builder, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { FrameCounter = InMessage.FrameCounter; if (InMessage.MontageId == InSeries.MontageId) { Builder.AddEvent(InStartTime, InEndTime - InStartTime, Invoke(Projection, InMessage), LastFrameWithMontage == FrameCounter - 1); LastFrameWithMontage = InMessage.FrameCounter; } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62774"></a>

## FMontageTrack::UpdateSeriesHelper::__anond3d349f00702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 166 · function

```
FMontageTrack::UpdateSeriesHelper::__anond3d349f00702(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 166–182

```
165 Захват лямбды — [this, &AnimationProvider, &Builder, &InViewport, &InSeries, &Projection]
167 Объявляет — uint16 FrameCounter = 0;
168 Объявляет — uint16 LastFrameWithMontage = 0;
170 Вызывает InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [this, &FrameCounter, &LastFrameWithMontage, &Builder, &InSeries, &Projection](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { FrameCounter = InMessage.FrameCounter; if (InMessage.MontageId == InSeries.MontageId) { Builder.AddEvent(InStartTime, InEndTime - InStartTime, Invoke(Projection, InMessage), LastFrameWithMontage == FrameCounter - 1); LastFrameWithMontage = InMessage.FrameCounter; } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62775"></a>

## FMontageTrack::UpdateSeriesHelper::__anond3d349f00702::__anond3d349f00802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 171 · function

```
FMontageTrack::UpdateSeriesHelper::__anond3d349f00702::__anond3d349f00802(double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 171–181

```
170 Захват лямбды — [this, &FrameCounter, &LastFrameWithMontage, &Builder, &InSeries, &Projection]
172 Записывает в FrameCounter значение InMessage.FrameCounter
174 Если (InMessage.MontageId == InSeries.MontageId)
176   Вызывает Builder.AddEvent(InStartTime, InEndTime - InStartTime, Invoke(Projection, InMessage), LastFrameWithMontage == FrameCounter - 1)
178   Записывает в LastFrameWithMontage значение InMessage.FrameCounter
180 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62776"></a>

## FMontageTrack::UpdateSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 186 · function

```
void FMontageTrack::UpdateSeries(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 186–198

```
188 Объявляет — FMontageSeries& MontageSeries = *static_cast<FMontageSeries*>(&InSeries);
189 Выбор ветви — switch (MontageSeries.Type)
191   Ветка FMontageSeries::ESeriesType::Weight
192     Вызывает UpdateSeriesHelper(MontageSeries, InViewport, &FAnimMontageMessage::Weight)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка FMontageSeries::ESeriesType::Position
195     Вызывает UpdateSeriesHelper(MontageSeries, InViewport, &FAnimMontageMessage::Position)
196     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-62777"></a>

## FMontageTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 200 · function

```
void FMontageTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 200–239

```
202 Объявляет — const FGraphTrackEvent& GraphTrackEvent = *static_cast<const FGraphTrackEvent*>(&HoveredTimingEvent);
204 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch);
206 Вызывает FindMontageMessage(SearchParameters, [this, &Tooltip, &GraphTrackEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(GetName()); Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventWeight", "Weight").ToString(), FText::AsNumber(GraphTrackEvent.GetValue()).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventDesiredWeight", "Desired Weight").ToString(), FText::AsNumber(InMessage.DesiredWeight).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventPosition", "Position").ToString(), FText::AsNumber(InMessage.Position).ToString()); const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName); if(GameplayProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId); Tooltip.AddNameValueTextLine(LOCTEXT("MontageName", "Montage").ToString(), MontageInfo.PathName); } const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if (AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId); Tooltip.AddNameValueTextLine(LOCTEXT("CurrentSectionName", "Current Section").ToString(), FText::FromString(CurrentSectionName).ToString()); const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId); Tooltip.AddNameValueTextLine(LOCTEXT("NextSectionName", "Next Section").ToString(), FText::FromString(NextSectionName).ToString()); } Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-62778"></a>

## FMontageTrack::InitTooltip::__anond3d349f00902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 207 · function

```
FMontageTrack::InitTooltip::__anond3d349f00902(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 207–238

```
206 Захват лямбды — [this, &Tooltip, &GraphTrackEvent]
208 Вызывает Tooltip.ResetContent()
210 Вызывает Tooltip.AddTitle(GetName())
212 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString())
213 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWeight", "Weight").ToString(), FText::AsNumber(GraphTrackEvent.GetValue()).ToString())
214 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventDesiredWeight", "Desired Weight").ToString(), FText::AsNumber(InMessage.DesiredWeight).ToString())
215 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventPosition", "Position").ToString(), FText::AsNumber(InMessage.Position).ToString())
217 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
218 Если (GameplayProvider)
220   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
221   Объявляет — const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId);
222   Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("MontageName", "Montage").ToString(), MontageInfo.PathName)
225 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
226 Если (AnimationProvider)
228   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
229   Объявляет — const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId);
230   Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("CurrentSectionName", "Current Section").ToString(), FText::FromString(CurrentSectionName).ToString())
231   Объявляет — const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId);
232   Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("NextSectionName", "Next Section").ToString(), FText::FromString(NextSectionName).ToString())
235 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString())
237 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-62779"></a>

## FMontageTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 241 · function

```
const TSharedPtr<const ITimingEvent> FMontageTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 241–251

```
243 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
245 Вызывает FindMontageMessage(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
250 Возвращает FoundEvent
```

<a id="sym-62780"></a>

## FMontageTrack::SearchEvent::__anond3d349f00a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 246 · function

```
FMontageTrack::SearchEvent::__anond3d349f00a02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InFoundMessage)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [this, &FoundEvent]
247 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-62781"></a>

## FMontageTrack::FindMontageMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 253 · function

```
void FMontageTrack::FindMontageMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FAnimMontageMessage &)> InFoundPredicate) const
```

AST · строки 253–289

```
255 Вызывает TTimingEventSearch<FAnimMontageMessage>::Search( InParameters, [this](TTimingEventSearch<FAnimMontageMessage>::FContext& InContext) { const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); AnimationProvider->ReadMontageTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::AnimMontageTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } }, [&InParameters](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InEvent) { // Match the start time exactly here return InFoundStartTime == InParameters.StartTime; }, [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); }, TTimingEventSearch<FAnimMontageMessage>::NoMatch)
```

<a id="sym-62782"></a>

## FMontageTrack::FindMontageMessage::__anond3d349f00b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 259 · function

```
FMontageTrack::FindMontageMessage::__anond3d349f00b02(TTimingEventSearch<FAnimMontageMessage>::FContext& InContext)
```

Лямбда AST · строки 259–275

```
258 Захват лямбды — [this]
260 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
262 Если (AnimationProvider)
264   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
266   Вызывает AnimationProvider->ReadMontageTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::AnimMontageTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62783"></a>

## FMontageTrack::FindMontageMessage::__anond3d349f00b02::__anond3d349f00c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 267 · function

```
FMontageTrack::FindMontageMessage::__anond3d349f00b02::__anond3d349f00c02(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 267–273

```
266 Захват лямбды — [&InContext]
268 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62784"></a>

## FMontageTrack::FindMontageMessage::__anond3d349f00b02::__anond3d349f00c02::__anond3d349f00d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 269 · function

```
FMontageTrack::FindMontageMessage::__anond3d349f00b02::__anond3d349f00c02::__anond3d349f00d02(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 269–272

```
268 Захват лямбды — [&InContext]
270 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
271 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62785"></a>

## FMontageTrack::FindMontageMessage::__anond3d349f00e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 278 · function

```
FMontageTrack::FindMontageMessage::__anond3d349f00e02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InEvent)
```

Лямбда AST · строки 278–281

```
277 Захват лямбды — [&InParameters]
280 Возвращает InFoundStartTime == InParameters.StartTime
```

<a id="sym-62786"></a>

## FMontageTrack::FindMontageMessage::__anond3d349f00f02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 284 · function

```
FMontageTrack::FindMontageMessage::__anond3d349f00f02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FAnimMontageMessage& InEvent)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&InFoundPredicate]
285 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-62787"></a>

## FMontageTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 291 · function

```
void FMontageTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 291–325

```
293 Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(LOCTEXT("MontagesHeader", "Montages"), 0));
295 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData.GetAnalysisSession());
296 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
297 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
299 Если (AnimationProvider && GameplayProvider)
301   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
302   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
304   Вызывает AnimationProvider->ReadMontageTimeline(GetGameplayTrack().GetObjectId(), [this, &InFrame, &AnimationProvider, &GameplayProvider, &Header](const FAnimationProvider::AnimMontageTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &AnimationProvider, &GameplayProvider, &Header, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId); TSharedRef<FVariantTreeNode> MontageHeader = Header->AddChild(FVariantTreeNode::MakeObject(FText::FromString(MontageInfo.Name), InMessage.MontageId)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventWeight", "Weight"), InMessage.Weight)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDesiredWeight", "Desired Weight"), InMessage.DesiredWeight)); const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("CurrentSectionName", "Current Section"), CurrentSectionName)); const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("NextSectionName", "Next Section"), NextSectionName)); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62788"></a>

## FMontageTrack::GetVariantsAtFrame::__anond3d349f01002

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 305 · function

```
FMontageTrack::GetVariantsAtFrame::__anond3d349f01002(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 305–323

```
304 Захват лямбды — [this, &InFrame, &AnimationProvider, &GameplayProvider, &Header]
306 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &AnimationProvider, &GameplayProvider, &Header, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId); TSharedRef<FVariantTreeNode> MontageHeader = Header->AddChild(FVariantTreeNode::MakeObject(FText::FromString(MontageInfo.Name), InMessage.MontageId)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventWeight", "Weight"), InMessage.Weight)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDesiredWeight", "Desired Weight"), InMessage.DesiredWeight)); const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("CurrentSectionName", "Current Section"), CurrentSectionName)); const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("NextSectionName", "Next Section"), NextSectionName)); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62789"></a>

## FMontageTrack::GetVariantsAtFrame::__anond3d349f01002::__anond3d349f01102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.cpp, строка 307 · function

```
FMontageTrack::GetVariantsAtFrame::__anond3d349f01002::__anond3d349f01102(double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 307–322

```
306 Захват лямбды — [this, &AnimationProvider, &GameplayProvider, &Header, &InFrame]
308 Если (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime)
310   Объявляет — const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId);
311   Объявляет — TSharedRef<FVariantTreeNode> MontageHeader = Header->AddChild(FVariantTreeNode::MakeObject(FText::FromString(MontageInfo.Name), InMessage.MontageId));
313   Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventWeight", "Weight"), InMessage.Weight))
314   Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDesiredWeight", "Desired Weight"), InMessage.DesiredWeight))
316   Объявляет — const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId);
317   Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("CurrentSectionName", "Current Section"), CurrentSectionName))
318   Объявляет — const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId);
319   Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("NextSectionName", "Next Section"), NextSectionName))
321 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62790"></a>

## FMontageTrack::FMontageTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 32 · prototype

```
FMontageTrack::FMontageTrack(const FAnimationSharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-62791"></a>

## FMontageTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 34 · prototype

```
void FMontageTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62777)

<a id="sym-62792"></a>

## FMontageTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 35 · prototype

```
const TSharedPtr<const ITimingEvent> FMontageTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62779)

<a id="sym-62793"></a>

## FMontageTrack::AddAllSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 36 · prototype

```
void FMontageTrack::AddAllSeries()
```

[Разбор связанной реализации](symbols-0063.md#sym-62764)

<a id="sym-62794"></a>

## FMontageTrack::UpdateSeriesBounds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 37 · prototype

```
bool FMontageTrack::UpdateSeriesBounds(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0063.md#sym-62772)

<a id="sym-62795"></a>

## FMontageTrack::UpdateSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 38 · prototype

```
void FMontageTrack::UpdateSeries(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0063.md#sym-62776)

<a id="sym-62796"></a>

## FMontageTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 39 · prototype

```
void FMontageTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62787)

<a id="sym-62797"></a>

## FMontageTrack::FindMontageMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 43 · prototype

```
void FMontageTrack::FindMontageMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FAnimMontageMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62781)

Комментарий исходника

```
Helper function used to find a montage message
```

<a id="sym-62798"></a>

## FMontageTrack::UpdateSeriesBoundsHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 47 · prototype

```
bool FMontageTrack::UpdateSeriesBoundsHelper(FMontageSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

[Разбор связанной реализации](symbols-0063.md#sym-62769)

Комментарий исходника

```
Helper function for series bounds update
```

<a id="sym-62799"></a>

## FMontageTrack::UpdateSeriesHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontageTrack.h, строка 51 · prototype

```
void FMontageTrack::UpdateSeriesHelper(FMontageSeries & InSeries,const FTimingTrackViewport & InViewport,ProjectionType Projection)
```

[Разбор связанной реализации](symbols-0063.md#sym-62773)

Комментарий исходника

```
Helper function for series update
```

<a id="sym-62800"></a>

## RewindDebugger::FMontagesTrack::FMontagesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 26 · function

```
RewindDebugger::FMontagesTrack::FMontagesTrack(uint64 InObjectId)
```

AST · строки 26–31

```
26 Инициализирует — : ObjectId(InObjectId)
28 Ветка препроцессора — #if WITH_EDITOR
29   Записывает в Icon значение FSlateIconFinder::FindIconForClass(UAnimMontage::StaticClass())
```

<a id="sym-62801"></a>

## RewindDebugger::FMontagesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 33 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FMontagesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 33–36

```
35 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62802"></a>

## RewindDebugger::FMontagesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 38 · function

```
bool RewindDebugger::FMontagesTrack::UpdateInternal()
```

AST · строки 38–100

```
40 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMontagesTrack::UpdateInternal)
41 Объявляет — TArray<uint64> UniqueTrackIds;
43 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
44 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
46 Объявляет — bool bChanged = false;
49 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
50 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
51 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
54 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
56 Объявляет — int AnimationCount = 0;
58 Если (AnimationProvider)
60   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
61   Вызывает UniqueTrackIds.SetNum(0, EAllowShrinking::No)
63   Вызывает AnimationProvider->ReadMontageTimeline(ObjectId, [&UniqueTrackIds, StartTime, EndTime](const FAnimationProvider::AnimMontageTimeline& InTimeline) { // this isn't very efficient, and it gets called every frame. will need optimizing InTimeline.EnumerateEvents(StartTime, EndTime, [&UniqueTrackIds, StartTime, EndTime](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { UniqueTrackIds.AddUnique(InMessage.MontageId); } return TraceServices::EEventEnumerate::Continue; }); })
76   Вызывает UniqueTrackIds.StableSort()
78   Записывает в AnimationCount значение UniqueTrackIds.Num()
80   Если (Children.Num()!=AnimationCount)
81     Записывает в bChanged значение true
83   Вызывает Children.SetNum(AnimationCount)
84   Цикл — for(int i = 0; i < AnimationCount; i++)
86     Если (!Children[i].IsValid() || Children[i].Get()->GetAssetId() != UniqueTrackIds[i])
88       Записывает в Children[i] значение MakeShared<FMontageTrack>(ObjectId, UniqueTrackIds[i])
89       Записывает в bChanged значение true
92     Если (Children[i]->Update())
94       Записывает в bChanged значение true
99 Возвращает bChanged
```

<a id="sym-62803"></a>

## RewindDebugger::FMontagesTrack::UpdateInternal::__anon2ce2d1030102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 64 · function

```
RewindDebugger::FMontagesTrack::UpdateInternal::__anon2ce2d1030102(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 64–74

```
63 Захват лямбды — [&UniqueTrackIds, StartTime, EndTime]
66 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [&UniqueTrackIds, StartTime, EndTime](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { UniqueTrackIds.AddUnique(InMessage.MontageId); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62804"></a>

## RewindDebugger::FMontagesTrack::UpdateInternal::__anon2ce2d1030102::__anon2ce2d1030202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 67 · function

```
RewindDebugger::FMontagesTrack::UpdateInternal::__anon2ce2d1030102::__anon2ce2d1030202(double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 67–73

```
66 Захват лямбды — [&UniqueTrackIds, StartTime, EndTime]
68 Если (InEndTime > StartTime && InStartTime < EndTime)
70   Вызывает UniqueTrackIds.AddUnique(InMessage.MontageId)
72 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62805"></a>

## RewindDebugger::FMontagesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 102 · function

```
TSharedPtr<SWidget> RewindDebugger::FMontagesTrack::GetDetailsViewInternal()
```

AST · строки 102–107

```
104 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
105 Возвращает SNew(SMontageView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); })
```

<a id="sym-62806"></a>

## RewindDebugger::FMontagesTrack::GetDetailsViewInternal::__anon2ce2d1030302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 106 · function

```
RewindDebugger::FMontagesTrack::GetDetailsViewInternal::__anon2ce2d1030302
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [RewindDebugger]
106 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62807"></a>

## RewindDebugger::FMontageTrack::FMontageTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 110 · function

```
RewindDebugger::FMontageTrack::FMontageTrack(uint64 InObjectId,uint64 InAssetId,FMontageTrack::ECurveType InCurveType)
```

AST · строки 110–116

```
110 Инициализирует — : AssetId(InAssetId) , CurveType(InCurveType) , ObjectId(InObjectId)
115 Вызывает SetIsExpanded(false)
```

<a id="sym-62808"></a>

## RewindDebugger::FMontageTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 118 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FMontageTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 118–121

```
120 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62809"></a>

## RewindDebugger::FMontageTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 123 · function

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FMontageTrack::GetCurveData() const
```

AST · строки 123–133

```
125 Если (!CurveData.IsValid())
127   Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
130 Операция — CurvesUpdateRequested++
132 Возвращает CurveData
```

<a id="sym-62810"></a>

## RewindDebugger::FMontageTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 135 · function

```
bool RewindDebugger::FMontageTrack::UpdateInternal()
```

AST · строки 135–235

```
137 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
140 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
141 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
142 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
144 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
145 Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
146 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
148 Объявляет — int AnimationCount = 0;
150 Если (CurvesUpdateRequested > 10 && GameplayProvider && AnimationProvider)
152   Объявляет — auto& CurvePoints = CurveData->Points;
153   Вызывает CurvePoints.SetNum(0,EAllowShrinking::No)
155   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
156   Вызывает AnimationProvider->ReadMontageTimeline(ObjectId, [AnalysisSession, StartTime, EndTime, &CurvePoints, this](const FAnimationProvider::AnimMontageTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [&CurvePoints, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if (InMessage.MontageId == AssetId) { float Weight = 0; switch (CurveType) { case ECurveType::BlendWeight: Weight = InMessage.Weight; break; case ECurveType::DesiredWeight: Weight = InMessage.DesiredWeight; break; case ECurveType::Position: Weight = InMessage.Position; break; } CurvePoints.Add({ InMessage.RecordingTime, Weight }); } return TraceServices::EEventEnumerate::Continue; }); })
177   Записывает в CurvesUpdateRequested значение 0
182 Объявляет — bool bChanged = false;
184 Если (CurveType == ECurveType::BlendWeight)
187   Если (CurveName.IsEmpty() && GameplayProvider)
189     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
190     Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(AssetId))
192       Записывает в CurveName значение FText::FromString(ObjectInfo->Name)
193       Записывает в bChanged значение true
195       Если (const UStruct* FoundType = GameplayProvider->FindType(ObjectInfo->ClassId))
197         Записывает в Icon значение FSlateIconFinder::FindIconForClass(FoundType)
200       Если (Children.Num() == 0)
202         Цикл — for (int i = static_cast<int>(ECurveType::BlendWeight) + 1; i <= static_cast<int>(ECurveType::Position); i++)
204           Вызывает Children.Add(MakeShared<FMontageTrack>(ObjectId, AssetId, static_cast<ECurveType>(i)))
210 Иначе
214   Если (CurveName.IsEmpty())
216     Выбор ветви — switch (CurveType)
218       Ветка ECurveType::BlendWeight
218         Выходит из ближайшего цикла или switch — break;
219       Ветка ECurveType::DesiredWeight
219         Записывает в CurveName значение LOCTEXT("Desired Weight", "Desired Weight")
219         Выходит из ближайшего цикла или switch — break;
220       Ветка ECurveType::Position
220         Записывает в CurveName значение LOCTEXT("Position", "Position")
220         Выходит из ближайшего цикла или switch — break;
223     Записывает в Icon значение FSlateIcon("EditorStyle", "AnimGraph.Attribute.Curves.Icon", "AnimGraph.Attribute.Curves.Icon")
225     Записывает в bChanged значение true
229 Перебор — for (auto& Child : Children)
231   Обновляет bChanged операцией |= с Child->Update()
234 Возвращает bChanged
```

<a id="sym-62811"></a>

## RewindDebugger::FMontageTrack::UpdateInternal::__anon2ce2d1030402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 157 · function

```
RewindDebugger::FMontageTrack::UpdateInternal::__anon2ce2d1030402(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 157–175

```
156 Захват лямбды — [AnalysisSession, StartTime, EndTime, &CurvePoints, this]
158 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [&CurvePoints, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if (InMessage.MontageId == AssetId) { float Weight = 0; switch (CurveType) { case ECurveType::BlendWeight: Weight = InMessage.Weight; break; case ECurveType::DesiredWeight: Weight = InMessage.DesiredWeight; break; case ECurveType::Position: Weight = InMessage.Position; break; } CurvePoints.Add({ InMessage.RecordingTime, Weight }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62812"></a>

## RewindDebugger::FMontageTrack::UpdateInternal::__anon2ce2d1030402::__anon2ce2d1030502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 159 · function

```
RewindDebugger::FMontageTrack::UpdateInternal::__anon2ce2d1030402::__anon2ce2d1030502(double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 159–174

```
158 Захват лямбды — [&CurvePoints, AnalysisSession, this]
160 Если (InMessage.MontageId == AssetId)
162   Объявляет — float Weight = 0;
163   Выбор ветви — switch (CurveType)
165     Ветка ECurveType::BlendWeight
165       Записывает в Weight значение InMessage.Weight
165       Выходит из ближайшего цикла или switch — break;
166     Ветка ECurveType::DesiredWeight
166       Записывает в Weight значение InMessage.DesiredWeight
166       Выходит из ближайшего цикла или switch — break;
167     Ветка ECurveType::Position
167       Записывает в Weight значение InMessage.Position
167       Выходит из ближайшего цикла или switch — break;
170   Вызывает CurvePoints.Add({ InMessage.RecordingTime, Weight })
173 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62813"></a>

## RewindDebugger::MakeMontageCurveColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 237 · function

```
FLinearColor RewindDebugger::MakeMontageCurveColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 237–243

```
239 Объявляет — FRandomStream Stream(InSeed);
240 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
241 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
242 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-62814"></a>

## RewindDebugger::FMontageTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 245 · function

```
TSharedPtr<SWidget> RewindDebugger::FMontageTrack::GetTimelineViewInternal()
```

AST · строки 245–280

```
247 Объявляет — FLinearColor Color = FLinearColor::Black;
248 Выбор ветви — switch(CurveType)
250   Ветка ECurveType::BlendWeight
251     Записывает в Color значение MakeMontageCurveColor(CityHash32(reinterpret_cast<char*>(&AssetId), 8))
252     Записывает в Color.A значение 0.5f
253     Выходит из ближайшего цикла или switch — break;
254   Ветка ECurveType::DesiredWeight
255     Записывает в Color значение FLinearColor::MakeFromHSV8(0, 50, 50)
256     Выходит из ближайшего цикла или switch — break;
257   Ветка ECurveType::Position
258     Записывает в Color значение FLinearColor::MakeFromHSV8(0, 50, 50)
259     Выходит из ближайшего цикла или switch — break;
262 Объявляет — FLinearColor CurveColor = Color;
263 Обновляет CurveColor.R операцией *= с 0.5
264 Обновляет CurveColor.G операцией *= с 0.5
265 Обновляет CurveColor.B операцией *= с 0.5
267 Объявляет — TSharedPtr<SCurveTimelineView> CurveTimelineView = SNew(SCurveTimelineView) .FillColor(Color) .CurveColor(CurveColor) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(CurveType == ECurveType::BlendWeight) .CurveData_Raw(this, &FMontageTrack::GetCurveData);
274 Если (CurveType == ECurveType::BlendWeight || CurveType == ECurveType::DesiredWeight)
276   Вызывает CurveTimelineView->SetFixedRange(0, 1)
279 Возвращает CurveTimelineView
```

<a id="sym-62815"></a>

## RewindDebugger::FMontageTrack::GetTimelineViewInternal::__anon2ce2d1030602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 270 · function

```
RewindDebugger::FMontageTrack::GetTimelineViewInternal::__anon2ce2d1030602()
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — []
270 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62816"></a>

## RewindDebugger::FMontageTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 282 · function

```
TSharedPtr<SWidget> RewindDebugger::FMontageTrack::GetDetailsViewInternal()
```

AST · строки 282–289

```
284 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
285 Объявляет — TSharedPtr<SMontageView> MontageView = SNew(SMontageView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
287 Вызывает MontageView->SetAssetFilter(AssetId)
288 Возвращает MontageView
```

<a id="sym-62817"></a>

## RewindDebugger::FMontageTrack::GetDetailsViewInternal::__anon2ce2d1030702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 286 · function

```
RewindDebugger::FMontageTrack::GetDetailsViewInternal::__anon2ce2d1030702
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [RewindDebugger]
286 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62818"></a>

## RewindDebugger::FMontageTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 291 · function

```
bool RewindDebugger::FMontageTrack::HandleDoubleClickInternal()
```

AST · строки 291–392

```
293 Ветка препроцессора — #if WITH_EDITOR
294   Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
295   Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
297     Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
298     Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
300     Если (!GameplayProvider || !AnimationProvider)
302       Возвращает false
305     Объявляет — bool bMessageFound = false;
306     Объявляет — float PlaybackTime = 0;
308     Объявляет — FString AssetPathName;
310     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
311     Объявляет — const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(GetAssetId());
312     Записывает в AssetPathName значение AssetInfo.PathName
315     Объявляет — const float CurrentTraceTime = RewindDebugger->CurrentTraceTime();
317     Объявляет — bool bFrameFound;
318     Объявляет — TraceServices::FFrame Frame;
320     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
321     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
322     Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentTraceTime, Frame)
325     Если (bFrameFound)
327       Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
328       Вызывает AnimationProvider->ReadMontageTimeline(ObjectId, [this, &bMessageFound, &PlaybackTime, &Frame](const FAnimationProvider::AnimMontageTimeline& InTimeline) { InTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [this, &bMessageFound, &PlaybackTime, &Frame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if(InStartTime >= Frame.StartTime && InEndTime <= Frame.EndTime) { if (InMessage.MontageId == AssetId) { bMessageFound = true; PlaybackTime = InMessage.Position; return TraceServices::EEventEnumerate::Stop; } } return TraceServices::EEventEnumerate::Continue; }); })
346     Объявляет — UObject* Asset = nullptr;
347     Объявляет — FString PackagePathString = FPackageName::ObjectPathToPackageName(AssetPathName);
349     Объявляет — UPackage* Package = LoadPackage(NULL, ToCStr(PackagePathString), LOAD_NoRedirects);
350     Если (Package)
352       Вызывает Package->FullyLoad()
354       Объявляет — FString AssetName = FPaths::GetBaseFilename(AssetPathName);
355       Записывает в Asset значение FindObject<UObject>(Package, *AssetName)
357     Иначе
360       Записывает в Asset значение FindObject<UObject>(nullptr, *AssetPathName)
363     Если (Asset != nullptr)
365       Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
367         Вызывает AssetEditorSS->OpenEditorForAsset(Asset)
369         Если (bMessageFound)
372           Если (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Asset, true))
374             Если (Editor->GetEditorName()=="AnimationEditor")
376               Объявляет — IAnimationEditor* AnimationEditor = static_cast<IAnimationEditor*>(Editor);
377               Объявляет — UDebugSkelMeshComponent* PreviewComponent = AnimationEditor->GetPersonaToolkit()->GetPreviewMeshComponent();
378               Вызывает PreviewComponent->PreviewInstance->SetPosition(PlaybackTime)
379               Вызывает PreviewComponent->PreviewInstance->SetPlaying(false)
388     Возвращает true
391 Возвращает false
```

<a id="sym-62819"></a>

## RewindDebugger::FMontageTrack::HandleDoubleClickInternal::__anon2ce2d1030802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 329 · function

```
RewindDebugger::FMontageTrack::HandleDoubleClickInternal::__anon2ce2d1030802(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 329–343

```
328 Захват лямбды — [this, &bMessageFound, &PlaybackTime, &Frame]
330 Вызывает InTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [this, &bMessageFound, &PlaybackTime, &Frame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if(InStartTime >= Frame.StartTime && InEndTime <= Frame.EndTime) { if (InMessage.MontageId == AssetId) { bMessageFound = true; PlaybackTime = InMessage.Position; return TraceServices::EEventEnumerate::Stop; } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62820"></a>

## RewindDebugger::FMontageTrack::HandleDoubleClickInternal::__anon2ce2d1030802::__anon2ce2d1030902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 331 · function

```
RewindDebugger::FMontageTrack::HandleDoubleClickInternal::__anon2ce2d1030802::__anon2ce2d1030902(double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 331–342

```
330 Захват лямбды — [this, &bMessageFound, &PlaybackTime, &Frame]
332 Если (InStartTime >= Frame.StartTime && InEndTime <= Frame.EndTime)
334   Если (InMessage.MontageId == AssetId)
336     Записывает в bMessageFound значение true
337     Записывает в PlaybackTime значение InMessage.Position
338     Возвращает TraceServices::EEventEnumerate::Stop
341 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62821"></a>

## RewindDebugger::FMontagesTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 395 · function

```
FName RewindDebugger::FMontagesTrack::GetNameInternal() const
```

AST · строки 395–398

```
397 Возвращает MontagesName
```

<a id="sym-62822"></a>

## RewindDebugger::FMontagesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 401 · function

```
FName RewindDebugger::FMontagesTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 401–404

```
403 Возвращает UAnimInstance::StaticClass()->GetFName()
```

<a id="sym-62823"></a>

## RewindDebugger::FMontagesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 406 · function

```
FName RewindDebugger::FMontagesTrackCreator::GetNameInternal() const
```

AST · строки 406–409

```
408 Возвращает MontagesName
```

<a id="sym-62824"></a>

## RewindDebugger::FMontagesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 411 · function

```
void RewindDebugger::FMontagesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 411–414

```
413 Вызывает Types.Add({MontagesName, LOCTEXT("Montages", "Montages")})
```

<a id="sym-62825"></a>

## RewindDebugger::FMontagesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 416 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::FMontagesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 416–419

```
418 Возвращает MakeShared<RewindDebugger::FMontagesTrack>(InObjectId.GetMainId())
```

<a id="sym-62826"></a>

## RewindDebugger::FMontagesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 421 · function

```
bool RewindDebugger::FMontagesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 421–436

```
423 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMontagesTrack::HasDebugInfoInternal)
424 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
425 Объявляет — bool bHasData = false;
426 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
428   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
429   Вызывает AnimationProvider->ReadMontageTimeline(InObjectId.GetMainId(), [&bHasData](const FAnimationProvider::AnimMontageTimeline& InTimeline) { bHasData = true; })
435 Возвращает bHasData
```

<a id="sym-62827"></a>

## RewindDebugger::FMontagesTrackCreator::HasDebugInfoInternal::__anon2ce2d1030a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.cpp, строка 430 · function

```
RewindDebugger::FMontagesTrackCreator::HasDebugInfoInternal::__anon2ce2d1030a02(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [&bHasData]
431 Записывает в bHasData значение true
```

<a id="sym-62828"></a>

## RewindDebugger::FMontageTrack::FMontageTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 24 · prototype

```
RewindDebugger::FMontageTrack::FMontageTrack(uint64 InObjectId,uint64 AssetId,ECurveType CurveType=ECurveType::BlendWeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-62829"></a>

## RewindDebugger::FMontageTrack::GetAssetId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 26 · function

```
uint64 RewindDebugger::FMontageTrack::GetAssetId() const
```

AST · строки 26–26

```
26 Возвращает AssetId
```

<a id="sym-62830"></a>

## RewindDebugger::FMontageTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 29 · prototype

```
bool RewindDebugger::FMontageTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62810)

<a id="sym-62831"></a>

## RewindDebugger::FMontageTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 30 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FMontageTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62814)

<a id="sym-62832"></a>

## RewindDebugger::FMontageTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 31 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FMontageTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62816)

<a id="sym-62833"></a>

## RewindDebugger::FMontageTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 32 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FMontageTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62808)

<a id="sym-62834"></a>

## RewindDebugger::FMontageTrack::HandleDoubleClickInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 33 · prototype

```
bool RewindDebugger::FMontageTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62818)

<a id="sym-62835"></a>

## RewindDebugger::FMontageTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 35 · function

```
FSlateIcon RewindDebugger::FMontageTrack::GetIconInternal()
```

AST · строки 35–35

```
35 Возвращает Icon
```

<a id="sym-62836"></a>

## RewindDebugger::FMontageTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 36 · function

```
FName RewindDebugger::FMontageTrack::GetNameInternal() const
```

AST · строки 36–36

```
36 Возвращает "Montage"
```

<a id="sym-62837"></a>

## RewindDebugger::FMontageTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 37 · function

```
FText RewindDebugger::FMontageTrack::GetDisplayNameInternal() const
```

AST · строки 37–37

```
37 Возвращает CurveName
```

<a id="sym-62838"></a>

## RewindDebugger::FMontageTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 38 · function

```
uint64 RewindDebugger::FMontageTrack::GetObjectIdInternal() const
```

AST · строки 38–38

```
38 Возвращает ObjectId
```

<a id="sym-62839"></a>

## RewindDebugger::FMontageTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 40 · prototype

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FMontageTrack::GetCurveData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62809)

<a id="sym-62840"></a>

## RewindDebugger::FMontagesTrack::FMontagesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 59 · prototype

```
RewindDebugger::FMontagesTrack::FMontagesTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62800)

<a id="sym-62841"></a>

## RewindDebugger::FMontagesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 62 · prototype

```
bool RewindDebugger::FMontagesTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62802)

<a id="sym-62842"></a>

## RewindDebugger::FMontagesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 63 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FMontagesTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62805)

<a id="sym-62843"></a>

## RewindDebugger::FMontagesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 64 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FMontagesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62801)

<a id="sym-62844"></a>

## RewindDebugger::FMontagesTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 66 · prototype

```
FName RewindDebugger::FMontagesTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62821)

<a id="sym-62845"></a>

## RewindDebugger::FMontagesTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 67 · function

```
FText RewindDebugger::FMontagesTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "Montages Track Name", "Montages". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает NSLOCTEXT("RewindDebugger", "Montages Track Name", "Montages")
```

<a id="sym-62846"></a>

## RewindDebugger::FMontagesTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 68 · function

```
uint64 RewindDebugger::FMontagesTrack::GetObjectIdInternal() const
```

AST · строки 68–68

```
68 Возвращает ObjectId
```

<a id="sym-62847"></a>

## RewindDebugger::FMontagesTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 70 · function

```
FSlateIcon RewindDebugger::FMontagesTrack::GetIconInternal()
```

AST · строки 70–70

```
70 Возвращает Icon
```

<a id="sym-62848"></a>

## RewindDebugger::FMontagesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 81 · prototype

```
FName RewindDebugger::FMontagesTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62822)

<a id="sym-62849"></a>

## RewindDebugger::FMontagesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 82 · prototype

```
FName RewindDebugger::FMontagesTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62823)

<a id="sym-62850"></a>

## RewindDebugger::FMontagesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 83 · prototype

```
void RewindDebugger::FMontagesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62824)

<a id="sym-62851"></a>

## RewindDebugger::FMontagesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 84 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FMontagesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62852"></a>

## RewindDebugger::FMontagesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/MontagesTrack.h, строка 85 · prototype

```
bool RewindDebugger::FMontagesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62826)

<a id="sym-62853"></a>

## RewindDebugger::FNotifyTrack::FNotifyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 19 · function

```
RewindDebugger::FNotifyTrack::FNotifyTrack(uint64 InObjectId,const FNotifyTrack::FNotifyTrackId & InNotifyTrackId)
```

AST · строки 19–25

```
19 Инициализирует — : ObjectId(InObjectId), NotifyTrackId(InNotifyTrackId)
23 Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
24 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
```

<a id="sym-62854"></a>

## RewindDebugger::FNotifyTrack::GetEventData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 27 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> RewindDebugger::FNotifyTrack::GetEventData() const
```

AST · строки 27–37

```
29 Если (!EventData.IsValid())
31   Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
34 Операция — EventUpdateRequested++
36 Возвращает EventData
```

<a id="sym-62855"></a>

## RewindDebugger::MakeNotifyColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 39 · function

```
FLinearColor RewindDebugger::MakeNotifyColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 39–45

```
41 Объявляет — FRandomStream Stream(InSeed);
42 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
43 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
44 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-62856"></a>

## RewindDebugger::MakeTrackType

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 47 · function

```
FNotifyTrack::ENotifyTrackType RewindDebugger::MakeTrackType(EAnimNotifyMessageType MessageType)
```

AST · строки 47–55

```
49 Выбор ветви — switch (MessageType)
51   Ветка EAnimNotifyMessageType::Begin
51     Возвращает FNotifyTrack::ENotifyTrackType::NotifyState
52   Ветка EAnimNotifyMessageType::SyncMarker
52     Возвращает FNotifyTrack::ENotifyTrackType::SyncMarker
53   Ветка default
53     Возвращает FNotifyTrack::ENotifyTrackType::Notify
```

<a id="sym-62857"></a>

## RewindDebugger::FNotifyTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 57 · function

```
TSharedPtr<SWidget> RewindDebugger::FNotifyTrack::GetDetailsViewInternal()
```

AST · строки 57–65

```
59 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
61 Объявляет — TSharedPtr<SNotifiesView> NotifiesView = SNew(SNotifiesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
63 Вызывает NotifiesView->SetNotifyFilter(NotifyTrackId.NameId)
64 Возвращает NotifiesView
```

<a id="sym-62858"></a>

## RewindDebugger::FNotifyTrack::GetDetailsViewInternal::__anonf668b5e60102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 62 · function

```
RewindDebugger::FNotifyTrack::GetDetailsViewInternal::__anonf668b5e60102
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [RewindDebugger]
62 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62859"></a>

## RewindDebugger::FNotifyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 67 · function

```
bool RewindDebugger::FNotifyTrack::UpdateInternal()
```

AST · строки 67–139

```
69 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
71 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
72 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
73 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
75 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
76 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
78 Если (EventUpdateRequested > 10 && AnimationProvider)
80   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNotifiesTrack::UpdateEventPointsInternal)
81   Записывает в EventUpdateRequested значение 0
83   Объявляет — auto& EventPoints = EventData->EventPoints;
84   Вызывает EventPoints.SetNum(0,EAllowShrinking::No)
85   Вызывает EventData->EventWindows.SetNum(0)
87   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
89   Вызывает AnimationProvider->ReadNotifyTimeline(ObjectId, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { if (InMessage.NameId == NotifyTrackId.NameId && MakeTrackType(InMessage.NotifyEventType) == NotifyTrackId.Type) { SEventTimelineView::FTimelineEventData::FEventPoint Point; Point.Time = InMessage.RecordingTime; Point.Color = MakeNotifyColor(InMessage.NameId); EventPoints.Add(Point); } } return TraceServices::EEventEnumerate::Continue; }); })
107   Вызывает AnimationProvider->EnumerateNotifyStateTimelines(ObjectId, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints](uint64 InNotifyId, const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { if (InMessage.NameId == NotifyTrackId.NameId && MakeTrackType(InMessage.NotifyEventType) == NotifyTrackId.Type) { SEventTimelineView::FTimelineEventData::FEventWindow Window; Window.TimeStart = InMessage.RecordingTime; Window.TimeEnd = InMessage.RecordingTime + InMessage.Duration; Window.Color = MakeNotifyColor(InMessage.NameId); EventData->EventWindows.Add(Window); } } return TraceServices::EEventEnumerate::Continue; }); })
129 Объявляет — bool bChanged = false;
131 Если (TrackName.IsEmpty() && AnimationProvider)
133   Записывает в TrackName значение FText::FromString(AnimationProvider->GetName(NotifyTrackId.NameId))
134   Записывает в bChanged значение true
137 Возвращает bChanged
```

<a id="sym-62860"></a>

## RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 90 · function

```
RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60202(const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 90–105

```
89 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints]
91 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { if (InMessage.NameId == NotifyTrackId.NameId && MakeTrackType(InMessage.NotifyEventType) == NotifyTrackId.Type) { SEventTimelineView::FTimelineEventData::FEventPoint Point; Point.Time = InMessage.RecordingTime; Point.Color = MakeNotifyColor(InMessage.NameId); EventPoints.Add(Point); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62861"></a>

## RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60202::__anonf668b5e60302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 92 · function

```
RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60202::__anonf668b5e60302(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 92–104

```
91 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints]
93 Если (InEndTime > StartTime && InStartTime < EndTime)
95   Если (InMessage.NameId == NotifyTrackId.NameId && MakeTrackType(InMessage.NotifyEventType) == NotifyTrackId.Type)
97     Объявляет — SEventTimelineView::FTimelineEventData::FEventPoint Point;
98     Записывает в Point.Time значение InMessage.RecordingTime
99     Записывает в Point.Color значение MakeNotifyColor(InMessage.NameId)
100     Вызывает EventPoints.Add(Point)
103 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62862"></a>

## RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 108 · function

```
RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60402(uint64 InNotifyId, const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 108–125

```
107 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints]
109 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { if (InMessage.NameId == NotifyTrackId.NameId && MakeTrackType(InMessage.NotifyEventType) == NotifyTrackId.Type) { SEventTimelineView::FTimelineEventData::FEventWindow Window; Window.TimeStart = InMessage.RecordingTime; Window.TimeEnd = InMessage.RecordingTime + InMessage.Duration; Window.Color = MakeNotifyColor(InMessage.NameId); EventData->EventWindows.Add(Window); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62863"></a>

## RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60402::__anonf668b5e60502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 110 · function

```
RewindDebugger::FNotifyTrack::UpdateInternal::__anonf668b5e60402::__anonf668b5e60502(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 110–124

```
109 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &EventPoints]
111 Если (InEndTime > StartTime && InStartTime < EndTime)
113   Если (InMessage.NameId == NotifyTrackId.NameId && MakeTrackType(InMessage.NotifyEventType) == NotifyTrackId.Type)
115     Объявляет — SEventTimelineView::FTimelineEventData::FEventWindow Window;
116     Записывает в Window.TimeStart значение InMessage.RecordingTime
117     Записывает в Window.TimeEnd значение InMessage.RecordingTime + InMessage.Duration
118     Записывает в Window.Color значение MakeNotifyColor(InMessage.NameId)
119     Вызывает EventData->EventWindows.Add(Window)
123 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62864"></a>

## RewindDebugger::FNotifiesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 141 · function

```
TSharedPtr<SWidget> RewindDebugger::FNotifiesTrack::GetDetailsViewInternal()
```

AST · строки 141–147

```
143 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
144 Объявляет — TSharedPtr<SNotifiesView> NotifiesView = SNew(SNotifiesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
146 Возвращает NotifiesView
```

<a id="sym-62865"></a>

## RewindDebugger::FNotifiesTrack::GetDetailsViewInternal::__anonf668b5e60602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 145 · function

```
RewindDebugger::FNotifiesTrack::GetDetailsViewInternal::__anonf668b5e60602
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [RewindDebugger]
145 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62866"></a>

## RewindDebugger::FNotifyTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 149 · function

```
TSharedPtr<SWidget> RewindDebugger::FNotifyTrack::GetTimelineViewInternal()
```

AST · строки 149–154

```
151 Возвращает SNew(SEventTimelineView) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .EventData_Raw(this, &FNotifyTrack::GetEventData)
```

<a id="sym-62867"></a>

## RewindDebugger::FNotifyTrack::GetTimelineViewInternal::__anonf668b5e60702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 152 · function

```
RewindDebugger::FNotifyTrack::GetTimelineViewInternal::__anonf668b5e60702()
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62868"></a>

## RewindDebugger::FNotifiesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 158 · function

```
FName RewindDebugger::FNotifiesTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 158–161

```
160 Возвращает UAnimInstance::StaticClass()->GetFName()
```

<a id="sym-62869"></a>

## RewindDebugger::FNotifiesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 163 · function

```
FName RewindDebugger::FNotifiesTrackCreator::GetNameInternal() const
```

AST · строки 163–166

```
165 Возвращает NotifiesName
```

<a id="sym-62870"></a>

## RewindDebugger::FNotifiesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 168 · function

```
void RewindDebugger::FNotifiesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 168–171

```
170 Вызывает Types.Add({ NotifiesName, LOCTEXT("Notifies", "Notifies") })
```

<a id="sym-62871"></a>

## RewindDebugger::FNotifiesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 173 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::FNotifiesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 173–176

```
175 Возвращает MakeShared<RewindDebugger::FNotifiesTrack>(InObjectId.GetMainId())
```

<a id="sym-62872"></a>

## RewindDebugger::FNotifiesTrack::FNotifiesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 179 · function

```
RewindDebugger::FNotifiesTrack::FNotifiesTrack(uint64 InObjectId)
```

AST · строки 179–183

```
179 Инициализирует — : ObjectId(InObjectId)
182 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
```

<a id="sym-62873"></a>

## RewindDebugger::FNotifiesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 186 · function

```
bool RewindDebugger::FNotifiesTrack::UpdateInternal()
```

AST · строки 186–257

```
188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNotifiesTrack::UpdateInternal)
189 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
191 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
192 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
193 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
195 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
196 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
198 Объявляет — bool bChanged = false;
200 Если (AnimationProvider)
202   Объявляет — TArray<FNotifyTrack::FNotifyTrackId> UniqueTrackIds;
204   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
206   Вызывает AnimationProvider->ReadNotifyTimeline(ObjectId, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InMessage.NotifyEventType != EAnimNotifyMessageType::Tick) { UniqueTrackIds.AddUnique({InMessage.NameId, MakeTrackType(InMessage.NotifyEventType)}); } return TraceServices::EEventEnumerate::Continue; }); })
218   Вызывает AnimationProvider->EnumerateNotifyStateTimelines(ObjectId, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds](uint64 InNotifyId, const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { if (InMessage.NotifyEventType == EAnimNotifyMessageType::Begin) { UniqueTrackIds.AddUnique({InMessage.NameId, MakeTrackType(InMessage.NotifyEventType)}); } } return TraceServices::EEventEnumerate::Continue; }); })
234   Вызывает UniqueTrackIds.StableSort()
235   Объявляет — const int32 TrackCount = UniqueTrackIds.Num();
237   Если (Children.Num() != TrackCount)
238     Записывает в bChanged значение true
240   Вызывает Children.SetNum(UniqueTrackIds.Num())
241   Цикл — for(int i = 0; i < TrackCount; i++)
243     Если (!Children[i].IsValid() || !(Children[i].Get()->GetNotifyTrackId() == UniqueTrackIds[i]))
245       Записывает в Children[i] значение MakeShared<FNotifyTrack>(ObjectId, UniqueTrackIds[i])
246       Записывает в bChanged значение true
249     Если (Children[i]->Update())
251       Записывает в bChanged значение true
256 Возвращает bChanged
```

<a id="sym-62874"></a>

## RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 207 · function

```
RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60802(const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 207–216

```
206 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds]
208 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InMessage.NotifyEventType != EAnimNotifyMessageType::Tick) { UniqueTrackIds.AddUnique({InMessage.NameId, MakeTrackType(InMessage.NotifyEventType)}); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62875"></a>

## RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60802::__anonf668b5e60902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 209 · function

```
RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60802::__anonf668b5e60902(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 209–215

```
208 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds]
210 Если (InMessage.NotifyEventType != EAnimNotifyMessageType::Tick)
212   Вызывает UniqueTrackIds.AddUnique({InMessage.NameId, MakeTrackType(InMessage.NotifyEventType)})
214 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62876"></a>

## RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 219 · function

```
RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60a02(uint64 InNotifyId, const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 219–232

```
218 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds]
220 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (InEndTime > StartTime && InStartTime < EndTime) { if (InMessage.NotifyEventType == EAnimNotifyMessageType::Begin) { UniqueTrackIds.AddUnique({InMessage.NameId, MakeTrackType(InMessage.NotifyEventType)}); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62877"></a>

## RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60a02::__anonf668b5e60b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 221 · function

```
RewindDebugger::FNotifiesTrack::UpdateInternal::__anonf668b5e60a02::__anonf668b5e60b02(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 221–231

```
220 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, AnalysisSession, &UniqueTrackIds]
222 Если (InEndTime > StartTime && InStartTime < EndTime)
224   Если (InMessage.NotifyEventType == EAnimNotifyMessageType::Begin)
226     Вызывает UniqueTrackIds.AddUnique({InMessage.NameId, MakeTrackType(InMessage.NotifyEventType)})
230 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62878"></a>

## RewindDebugger::FNotifiesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 259 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FNotifiesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 259–262

```
261 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-62879"></a>

## RewindDebugger::FNotifiesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 265 · function

```
bool RewindDebugger::FNotifiesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 265–280

```
267 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNotifiesTrack::HasDebugInfoInternal)
268 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
270 Объявляет — bool bHasData = false;
271 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
273   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
274   Вызывает AnimationProvider->ReadNotifyTimeline(InObjectId.GetMainId(), [&bHasData](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { bHasData = true; })
279 Возвращает bHasData
```

<a id="sym-62880"></a>

## RewindDebugger::FNotifiesTrackCreator::HasDebugInfoInternal::__anonf668b5e60c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.cpp, строка 275 · function

```
RewindDebugger::FNotifiesTrackCreator::HasDebugInfoInternal::__anonf668b5e60c02(const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [&bHasData]
276 Записывает в bHasData значение true
```

<a id="sym-62881"></a>

## RewindDebugger::FNotifyTrack::FNotifyTrackId::operator ==

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 28 · function

```
bool RewindDebugger::FNotifyTrack::FNotifyTrackId::operator ==(const FNotifyTrackId & Other) const
```

AST · строки 28–31

```
30 Возвращает NameId == Other.NameId && Type == Other.Type
```

<a id="sym-62882"></a>

## RewindDebugger::FNotifyTrack::FNotifyTrackId::operator <

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 33 · function

```
bool RewindDebugger::FNotifyTrack::FNotifyTrackId::operator <(const FNotifyTrack::FNotifyTrackId & Other) const
```

AST · строки 33–41

```
35 Если (Type == Other.Type)
37   Возвращает NameId < Other.NameId
40 Возвращает static_cast<int>(Type) < static_cast<int>(Other.Type)
```

<a id="sym-62883"></a>

## RewindDebugger::FNotifyTrack::FNotifyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 44 · prototype

```
RewindDebugger::FNotifyTrack::FNotifyTrack(uint64 InObjectId,const FNotifyTrackId & TrackId)
```

Реализация для этой записи пока не установлена.

<a id="sym-62884"></a>

## RewindDebugger::FNotifyTrack::GetNotifyTrackId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 45 · function

```
const FNotifyTrackId & RewindDebugger::FNotifyTrack::GetNotifyTrackId() const
```

Границы Ctags · строки 45–45

```
45 Возвращает NotifyTrackId
```

<a id="sym-62885"></a>

## RewindDebugger::FNotifyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 47 · prototype

```
bool RewindDebugger::FNotifyTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62859)

<a id="sym-62886"></a>

## RewindDebugger::FNotifyTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 48 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FNotifyTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62857)

<a id="sym-62887"></a>

## RewindDebugger::FNotifyTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 49 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FNotifyTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62866)

<a id="sym-62888"></a>

## RewindDebugger::FNotifyTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 50 · function

```
FSlateIcon RewindDebugger::FNotifyTrack::GetIconInternal()
```

AST · строки 50–50

```
50 Возвращает Icon
```

<a id="sym-62889"></a>

## RewindDebugger::FNotifyTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 51 · function

```
FText RewindDebugger::FNotifyTrack::GetDisplayNameInternal() const
```

AST · строки 51–51

```
51 Возвращает TrackName
```

<a id="sym-62890"></a>

## RewindDebugger::FNotifyTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 52 · function

```
uint64 RewindDebugger::FNotifyTrack::GetObjectIdInternal() const
```

AST · строки 52–52

```
52 Возвращает ObjectId
```

<a id="sym-62891"></a>

## RewindDebugger::FNotifyTrack::GetEventData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 54 · prototype

```
TSharedPtr<SEventTimelineView::FTimelineEventData> RewindDebugger::FNotifyTrack::GetEventData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62854)

<a id="sym-62892"></a>

## RewindDebugger::FNotifiesTrack::FNotifiesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 80 · prototype

```
RewindDebugger::FNotifiesTrack::FNotifiesTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62872)

<a id="sym-62893"></a>

## RewindDebugger::FNotifiesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 83 · prototype

```
bool RewindDebugger::FNotifiesTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62873)

<a id="sym-62894"></a>

## RewindDebugger::FNotifiesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 84 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FNotifiesTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62864)

<a id="sym-62895"></a>

## RewindDebugger::FNotifiesTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 86 · function

```
FSlateIcon RewindDebugger::FNotifiesTrack::GetIconInternal()
```

AST · строки 86–86

```
86 Возвращает Icon
```

<a id="sym-62896"></a>

## RewindDebugger::FNotifiesTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 87 · function

```
FName RewindDebugger::FNotifiesTrack::GetNameInternal() const
```

AST · строки 87–87

```
87 Возвращает "Notifies"
```

<a id="sym-62897"></a>

## RewindDebugger::FNotifiesTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 88 · function

```
FText RewindDebugger::FNotifiesTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "NotifiesTrackName", "Notifies". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает NSLOCTEXT("RewindDebugger", "NotifiesTrackName", "Notifies")
```

<a id="sym-62898"></a>

## RewindDebugger::FNotifiesTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 89 · function

```
uint64 RewindDebugger::FNotifiesTrack::GetObjectIdInternal() const
```

AST · строки 89–89

```
89 Возвращает ObjectId
```

<a id="sym-62899"></a>

## RewindDebugger::FNotifiesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 90 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FNotifiesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62878)

<a id="sym-62900"></a>

## RewindDebugger::FNotifiesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 102 · prototype

```
FName RewindDebugger::FNotifiesTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62868)

<a id="sym-62901"></a>

## RewindDebugger::FNotifiesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 103 · prototype

```
FName RewindDebugger::FNotifiesTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62869)

<a id="sym-62902"></a>

## RewindDebugger::FNotifiesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 104 · prototype

```
void RewindDebugger::FNotifiesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62870)

<a id="sym-62903"></a>

## RewindDebugger::FNotifiesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 105 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FNotifiesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-62904"></a>

## RewindDebugger::FNotifiesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NotifiesTrack.h, строка 106 · prototype

```
bool RewindDebugger::FNotifiesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62879)

<a id="sym-62905"></a>

## RewindDebugger::FNumericPropertyTrack::FNumericPropertyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.cpp, строка 12 · function

```
RewindDebugger::FNumericPropertyTrack::FNumericPropertyTrack(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

AST · строки 12–14

```
12 Инициализирует — : FPropertyTrack(InObjectId, InObjectProperty, InParentTrack)
13 Пустое тело функции.
```

<a id="sym-62906"></a>

## RewindDebugger::FNumericPropertyTrack::CanBeCreated

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.cpp, строка 16 · function

```
bool RewindDebugger::FNumericPropertyTrack::CanBeCreated(const FObjectPropertyInfo & InObjectProperty)
```

AST · строки 16–20

```
18 Объявляет — const FString ValueString = { InObjectProperty.Property.Value };
19 Возвращает !ValueString.IsEmpty() && ValueString.IsNumeric()
```

<a id="sym-62907"></a>

## RewindDebugger::FNumericPropertyTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.cpp, строка 22 · function

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FNumericPropertyTrack::GetCurveData() const
```

AST · строки 22–32

```
24 Если (!CurveData.IsValid())
26   Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
29 Операция — CurvesUpdateRequested++
31 Возвращает CurveData
```

<a id="sym-62908"></a>

## RewindDebugger::FNumericPropertyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.cpp, строка 34 · function

```
bool RewindDebugger::FNumericPropertyTrack::UpdateInternal()
```

AST с фрагментами · строки 34–65

```
36 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
37 Фрагмент с неоднозначным синтаксисом — check(RewindDebugger) // Convert time range to from rewind debugger times to profiler times const
40 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
41 Объявляет — const double StartTime = TraceTimeRange.GetLowerBoundValue();
42 Объявляет — const double EndTime = TraceTimeRange.GetUpperBoundValue();
47 Если (CurvesUpdateRequested > 10)
50   Объявляет — TArray<SCurveTimelineView::FTimelineCurveData::CurvePoint> & CurvePoints = CurveData->Points;
51   Вызывает CurvePoints.SetNum(0, EAllowShrinking::No)
54   Вызывает ReadObjectPropertyValueOverTime(StartTime, EndTime, [&CurvePoints](const FObjectPropertyValue& InValue, uint32 InValueIndex, const FObjectPropertiesMessage& InMessage, const IGameplayProvider::ObjectPropertiesTimeline & InTimeline , double InStart, double InEndTime) { CurvePoints.Add({InMessage.ElapsedTime, InValue.ValueAsFloat}); })
60   Записывает в CurvesUpdateRequested значение 0
64 Возвращает FPropertyTrack::UpdateInternal()
```

<a id="sym-62909"></a>

## RewindDebugger::FNumericPropertyTrack::UpdateInternal::__anon6369829d0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.cpp, строка 55 · function

```
RewindDebugger::FNumericPropertyTrack::UpdateInternal::__anon6369829d0102(const FObjectPropertyValue& InValue, uint32 InValueIndex, const FObjectPropertiesMessage& InMessage, const IGameplayProvider::ObjectPropertiesTimeline & InTimeline , double InStart, double InEndTime)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&CurvePoints]
56 Вызывает CurvePoints.Add({InMessage.ElapsedTime, InValue.ValueAsFloat})
```

<a id="sym-62910"></a>

## RewindDebugger::FNumericPropertyTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.cpp, строка 67 · function

```
TSharedPtr<SWidget> RewindDebugger::FNumericPropertyTrack::GetTimelineViewInternal()
```

AST · строки 67–84

```
69 Объявляет — const FLinearColor Color = FObjectPropertyHelpers::GetPropertyColor(ObjectProperty->Property);
71 Объявляет — FLinearColor CurveColor = Color;
72 Обновляет CurveColor.R операцией *= с 0.25
73 Обновляет CurveColor.G операцией *= с 0.25
74 Обновляет CurveColor.B операцией *= с 0.25
76 Объявляет — TSharedPtr<SCurveTimelineView> CurveTimelineView = SNew(SCurveTimelineView) .FillColor(Color) .CurveColor(CurveColor) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(false) .CurveData_Raw(this, &FNumericPropertyTrack::GetCurveData);
83 Возвращает CurveTimelineView
```

<a id="sym-62911"></a>

## RewindDebugger::FNumericPropertyTrack::GetTimelineViewInternal::__anon6369829d0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.cpp, строка 79 · function

```
RewindDebugger::FNumericPropertyTrack::GetTimelineViewInternal::__anon6369829d0202()
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62912"></a>

## RewindDebugger::FNumericPropertyTrack::FNumericPropertyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.h, строка 20 · prototype

```
BASE_PROPERTY_TRACK () RewindDebugger::FNumericPropertyTrack::FNumericPropertyTrack(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

Комментарий исходника

```
Constructor
```

<a id="sym-62913"></a>

## RewindDebugger::FNumericPropertyTrack::GetCurveData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.h, строка 23 · prototype

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> RewindDebugger::FNumericPropertyTrack::GetCurveData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62907)

Комментарий исходника

```
@return Property's timeline view curve data
```

<a id="sym-62914"></a>

## RewindDebugger::FNumericPropertyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.h, строка 28 · prototype

```
bool RewindDebugger::FNumericPropertyTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62908)

Комментарий исходника

```
Begin IRewindDebuggerTrack interface
```

<a id="sym-62915"></a>

## RewindDebugger::FNumericPropertyTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/NumericPropertyTrack.h, строка 29 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FNumericPropertyTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62910)

<a id="sym-62916"></a>

## FObjectAsTraceIdProxyArchiveReader::FObjectAsTraceIdProxyArchiveReader

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectAsTraceIdProxyArchiveReader.cpp, строка 26 · function

```
FObjectAsTraceIdProxyArchiveReader::FObjectAsTraceIdProxyArchiveReader(FArchive & InInnerArchive,const IGameplayProvider * InGameplayProvider)
```

AST · строки 26–30

```
27 Инициализирует — : FObjectAsTraceIdProxyArchive(InInnerArchive), GameplayProvider(InGameplayProvider)
29 Пустое тело функции.
```

<a id="sym-62917"></a>

## FObjectAsTraceIdProxyArchiveReader::~FObjectAsTraceIdProxyArchiveReader

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectAsTraceIdProxyArchiveReader.cpp, строка 32 · prototype

```
FObjectAsTraceIdProxyArchiveReader::~FObjectAsTraceIdProxyArchiveReader()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-62918"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectAsTraceIdProxyArchiveReader.cpp, строка 38 · function

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 38–89

```
40 Если (IsLoading())
42   Объявляет — uint64 Id = 0;
43   Операция — InnerArchive << Id
45   Объявляет — const TCHAR* ClassPathName = nullptr;
46   Объявляет — const TCHAR* ObjectPathName = nullptr;
48   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
49   Если (const FClassInfo* ClassInfo = GameplayProvider->FindClassInfo(Id))
51     Записывает в ClassPathName значение ClassInfo->PathName
53   Иначе
53     Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(Id))
55       Записывает в ObjectPathName значение ObjectInfo->PathName
59   Если (ClassPathName != nullptr)
61     Объявляет — TSoftObjectPtr<UClass> Class;
62     Записывает в Class значение FSoftObjectPath(ClassPathName)
64     Если (Class.LoadSynchronous())
66       Записывает в Obj значение Class.Get()
69   Иначе
69     Если (ObjectPathName != nullptr)
72       Записывает в Obj значение FindObject<UObject>(nullptr, ObjectPathName)
74       Если (!Obj)
76         Записывает в Obj значение LoadObject<UObject>(nullptr, ObjectPathName)
79     Иначе
81       Записывает в Obj значение nullptr
84 Иначе
86   Вызывает Write(Obj)
88 Возвращает *this
```

<a id="sym-62919"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectAsTraceIdProxyArchiveReader.cpp, строка 92 · function

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FWeakObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–95

```
94 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Obj)
```

<a id="sym-62920"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectAsTraceIdProxyArchiveReader.cpp, строка 97 · function

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 97–106

```
99 Если (IsLoading())
102   Вызывает Value.ResetWeakPtr()
104 Операция — *this << Value.GetUniqueID()
105 Возвращает *this
```

<a id="sym-62921"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectAsTraceIdProxyArchiveReader.cpp, строка 108 · function

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 108–112

```
110 Вызывает Value.SerializePath(*this)
111 Возвращает *this
```

<a id="sym-62922"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectAsTraceIdProxyArchiveReader.cpp, строка 114 · function

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–117

```
116 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Obj)
```

<a id="sym-62923"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 22 · function

```
INSIGHTS_IMPLEMENT_RTTI(FObjectEventsTrack)
```

Границы Ctags · строки 22–29

```
28 Вызывает SetName(MakeTrackName(InSharedData, InObjectID, InName).ToString())
```

<a id="sym-62924"></a>

## FObjectEventsTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 31 · function

```
void FObjectEventsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 31–47

```
33 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
35 Если (GameplayProvider)
37   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
38   Вызывает GameplayProvider->ReadObjectEventsTimeline(GetGameplayTrack().GetAssociatedObjectId(), [&Context, &Builder](const FGameplayProvider::ObjectEventsTimeline& InTimeline) { InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder](double InStartTime, double InEndTime, uint32 InDepth, const FObjectEventMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.Name); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62925"></a>

## FObjectEventsTrack::BuildDrawState::__anon688e40b10102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 39 · function

```
FObjectEventsTrack::BuildDrawState::__anon688e40b10102(const FGameplayProvider::ObjectEventsTimeline& InTimeline)
```

Лямбда AST · строки 39–45

```
38 Захват лямбды — [&Context, &Builder]
40 Вызывает InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder](double InStartTime, double InEndTime, uint32 InDepth, const FObjectEventMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.Name); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62926"></a>

## FObjectEventsTrack::BuildDrawState::__anon688e40b10102::__anon688e40b10202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 41 · function

```
FObjectEventsTrack::BuildDrawState::__anon688e40b10102::__anon688e40b10202(double InStartTime, double InEndTime, uint32 InDepth, const FObjectEventMessage& InMessage)
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [&Builder]
42 Вызывает Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.Name)
43 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62927"></a>

## FObjectEventsTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 50 · function

```
void FObjectEventsTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 50–54

```
52 Вызывает DrawEvents(Context)
53 Вызывает GetGameplayTrack().DrawHeaderForTimingTrack(Context, *this, false)
```

<a id="sym-62928"></a>

## FObjectEventsTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 56 · function

```
void FObjectEventsTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 56–70

```
58 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch);
60 Вызывает FindObjectEvent(SearchParameters, [this, &Tooltip, &HoveredTimingEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectEventMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(FText::FromString(FString(InMessage.Name)).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(HoveredTimingEvent.GetStartTime()).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-62929"></a>

## FObjectEventsTrack::InitTooltip::__anon688e40b10302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 61 · function

```
FObjectEventsTrack::InitTooltip::__anon688e40b10302(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectEventMessage& InMessage)
```

Лямбда AST · строки 61–69

```
60 Захват лямбды — [this, &Tooltip, &HoveredTimingEvent]
62 Вызывает Tooltip.ResetContent()
64 Вызывает Tooltip.AddTitle(FText::FromString(FString(InMessage.Name)).ToString())
65 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(HoveredTimingEvent.GetStartTime()).ToString())
66 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString())
68 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-62930"></a>

## FObjectEventsTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 72 · function

```
const TSharedPtr<const ITimingEvent> FObjectEventsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 72–82

```
74 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
76 Вызывает FindObjectEvent(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectEventMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
81 Возвращает FoundEvent
```

<a id="sym-62931"></a>

## FObjectEventsTrack::SearchEvent::__anon688e40b10402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 77 · function

```
FObjectEventsTrack::SearchEvent::__anon688e40b10402(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectEventMessage& InFoundMessage)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this, &FoundEvent]
78 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-62932"></a>

## FObjectEventsTrack::FindObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 84 · function

```
void FObjectEventsTrack::FindObjectEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FObjectEventMessage &)> InFoundPredicate) const
```

AST · строки 84–113

```
86 Вызывает TTimingEventSearch<FObjectEventMessage>::Search( InParameters, // Search... [this](TTimingEventSearch<FObjectEventMessage>::FContext& InContext) { const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName); if(GameplayProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); GameplayProvider->ReadObjectEventsTimeline(GetGameplayTrack().GetAssociatedObjectId(), [&InContext](const FGameplayProvider::ObjectEventsTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectEventMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } }, // Found! [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectEventMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); })
```

<a id="sym-62933"></a>

## FObjectEventsTrack::FindObjectEvent::__anon688e40b10502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 91 · function

```
FObjectEventsTrack::FindObjectEvent::__anon688e40b10502(TTimingEventSearch<FObjectEventMessage>::FContext& InContext)
```

Лямбда AST · строки 91–106

```
90 Захват лямбды — [this]
92 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
94 Если (GameplayProvider)
96   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
97   Вызывает GameplayProvider->ReadObjectEventsTimeline(GetGameplayTrack().GetAssociatedObjectId(), [&InContext](const FGameplayProvider::ObjectEventsTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectEventMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62934"></a>

## FObjectEventsTrack::FindObjectEvent::__anon688e40b10502::__anon688e40b10602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 98 · function

```
FObjectEventsTrack::FindObjectEvent::__anon688e40b10502::__anon688e40b10602(const FGameplayProvider::ObjectEventsTimeline& InTimeline)
```

Лямбда AST · строки 98–104

```
97 Захват лямбды — [&InContext]
99 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectEventMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62935"></a>

## FObjectEventsTrack::FindObjectEvent::__anon688e40b10502::__anon688e40b10602::__anon688e40b10702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 100 · function

```
FObjectEventsTrack::FindObjectEvent::__anon688e40b10502::__anon688e40b10602::__anon688e40b10702(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectEventMessage& InMessage)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [&InContext]
101 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
102 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62936"></a>

## FObjectEventsTrack::FindObjectEvent::__anon688e40b10802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 110 · function

```
FObjectEventsTrack::FindObjectEvent::__anon688e40b10802(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectEventMessage& InEvent)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [&InFoundPredicate]
111 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-62937"></a>

## FObjectEventsTrack::MakeTrackName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 116 · function

```
FText FObjectEventsTrack::MakeTrackName(const FGameplaySharedData & InSharedData,uint64 InObjectID,const TCHAR * InName) const
```

AST · строки 116–151

```
118 Объявляет — FText ClassName = LOCTEXT("UnknownClass", "Unknown");
120 Объявляет — const FGameplayProvider* GameplayProvider = InSharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
121 Если (GameplayProvider)
123   Объявляет — bool bIsWorld = false;
125   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
126   Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(InObjectID))
128     Если (const FClassInfo* ClassInfo = GameplayProvider->FindClassInfo(ObjectInfo->ClassId))
130       Записывает в ClassName значение FText::FromString(ClassInfo->Name)
134   Записывает в bIsWorld значение GameplayProvider->IsWorld(InObjectID)
137   Объявляет — FText ObjectName;
138   Если (bIsWorld)
140     Записывает в ObjectName значение GetGameplayTrack().GetWorldName(InSharedData.GetAnalysisSession())
142   Иначе
144     Записывает в ObjectName значение FText::FromString(InName)
147   Возвращает FText::Format(LOCTEXT("ObjectEventsTrackName", "{0} - {1}"), ClassName, ObjectName)
150 Возвращает ClassName
```

<a id="sym-62938"></a>

## FObjectEventsTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 153 · function

```
void FObjectEventsTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 153–171

```
155 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
156 Если (GameplayProvider)
158   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(FText::FromString(GetName()), 0));
161   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
162   Вызывает GameplayProvider->ReadObjectEventsTimeline(GetGameplayTrack().GetAssociatedObjectId(), [&InFrame, &Header](const FGameplayProvider::ObjectEventsTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [&Header](double InStartTime, double InEndTime, uint32 InDepth, const FObjectEventMessage& InMessage) { Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(InMessage.Name), InStartTime)); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62939"></a>

## FObjectEventsTrack::GetVariantsAtFrame::__anon688e40b10902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 163 · function

```
FObjectEventsTrack::GetVariantsAtFrame::__anon688e40b10902(const FGameplayProvider::ObjectEventsTimeline& InTimeline)
```

Лямбда AST · строки 163–169

```
162 Захват лямбды — [&InFrame, &Header]
164 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [&Header](double InStartTime, double InEndTime, uint32 InDepth, const FObjectEventMessage& InMessage) { Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(InMessage.Name), InStartTime)); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62940"></a>

## FObjectEventsTrack::GetVariantsAtFrame::__anon688e40b10902::__anon688e40b10a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 165 · function

```
FObjectEventsTrack::GetVariantsAtFrame::__anon688e40b10902::__anon688e40b10a02(double InStartTime, double InEndTime, uint32 InDepth, const FObjectEventMessage& InMessage)
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — [&Header]
166 Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(InMessage.Name), InStartTime))
167 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62941"></a>

## FObjectEventsTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 173 · function

```
void FObjectEventsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 173–229

```
175 Вызывает FGameplayTimingEventsTrack::BuildContextMenu(MenuBuilder)
177 Ветка препроцессора — #if WITH_EDITOR
178   Ветка препроцессора — #if OBJECT_PROPERTY_TRACE_ENABLED
179     Вызывает MenuBuilder.BeginSection("Trace", LOCTEXT("TraceHeader", "Trace"))
181     Объявляет — TWeakObjectPtr<UObject> WeakObject = nullptr;
182     Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
183     Если (GameplayProvider)
185       Объявляет — FString ObjectPathName;
187       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
188       Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetObjectId()))
190         Записывает в ObjectPathName значение ObjectInfo->PathName
194       Если (!ObjectPathName.IsEmpty())
196         Записывает в WeakObject значение FindObject<UObject>(nullptr, *ObjectPathName)
200     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("TraceProperties", "Trace Object Properties"), LOCTEXT("TraceProperties_Tooltip", "Enable object property tracing for this object."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakObject]() { if(UObject* Object = WeakObject.Get()) { FObjectPropertyTrace::ToggleObjectRegistration(Object); } }), FCanExecuteAction::CreateLambda([WeakObject]() { return FObjectPropertyTrace::IsEnabled() && WeakObject.IsValid(); }), FGetActionCheckState::CreateLambda([WeakObject]() { return FObjectPropertyTrace::IsEnabled() && FObjectPropertyTrace::IsObjectRegistered(WeakObject.Get()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
226     Вызывает MenuBuilder.EndSection()
```

<a id="sym-62942"></a>

## FObjectEventsTrack::BuildContextMenu::__anon688e40b10b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 207 · function

```
FObjectEventsTrack::BuildContextMenu::__anon688e40b10b02()
```

Лямбда AST · строки 207–212

```
206 Захват лямбды — [WeakObject]
208 Если (UObject* Object = WeakObject.Get())
210   Вызывает FObjectPropertyTrace::ToggleObjectRegistration(Object)
```

<a id="sym-62943"></a>

## FObjectEventsTrack::BuildContextMenu::__anon688e40b10c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 214 · function

```
FObjectEventsTrack::BuildContextMenu::__anon688e40b10c02()
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [WeakObject]
215 Возвращает FObjectPropertyTrace::IsEnabled() && WeakObject.IsValid()
```

<a id="sym-62944"></a>

## FObjectEventsTrack::BuildContextMenu::__anon688e40b10d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.cpp, строка 218 · function

```
FObjectEventsTrack::BuildContextMenu::__anon688e40b10d02()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [WeakObject]
219 Возвращает FObjectPropertyTrace::IsEnabled() && FObjectPropertyTrace::IsObjectRegistered(WeakObject.Get()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-62945"></a>

## FObjectEventsTrack::FObjectEventsTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 19 · prototype

```
FObjectEventsTrack::FObjectEventsTrack(const FGameplaySharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-62946"></a>

## FObjectEventsTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 21 · prototype

```
void FObjectEventsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62924)

<a id="sym-62947"></a>

## FObjectEventsTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 22 · prototype

```
void FObjectEventsTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62927)

<a id="sym-62948"></a>

## FObjectEventsTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 23 · prototype

```
void FObjectEventsTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62928)

<a id="sym-62949"></a>

## FObjectEventsTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 24 · prototype

```
const TSharedPtr<const ITimingEvent> FObjectEventsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62930)

<a id="sym-62950"></a>

## FObjectEventsTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 25 · prototype

```
void FObjectEventsTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62938)

<a id="sym-62951"></a>

## FObjectEventsTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 26 · prototype

```
void FObjectEventsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0063.md#sym-62941)

<a id="sym-62952"></a>

## FObjectEventsTrack::FindObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 30 · prototype

```
void FObjectEventsTrack::FindObjectEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FObjectEventMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62932)

Комментарий исходника

```
Helper function used to find an object event
```

<a id="sym-62953"></a>

## FObjectEventsTrack::MakeTrackName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectEventsTrack.h, строка 33 · prototype

```
FText FObjectEventsTrack::MakeTrackName(const FGameplaySharedData & InSharedData,uint64 InObjectID,const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62937)

Комментарий исходника

```
Helper function to build the track's name
```

<a id="sym-62954"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 17 · function

```
INSIGHTS_IMPLEMENT_RTTI(FObjectPropertiesTrack)
```

Границы Ctags · строки 17–24

```
23 Вызывает SetName(MakeTrackName(InSharedData, InObjectID, InName).ToString())
```

<a id="sym-62955"></a>

## FObjectPropertiesTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 26 · function

```
void FObjectPropertiesTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 26–46

```
28 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
30 Если (GameplayProvider)
32   Объявляет — const FText PropertiesText(LOCTEXT("PropertiesEventLabel", "Properties"));
33   Объявляет — const TCHAR* PropertiesString = *PropertiesText.ToString();
36   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
37   Вызывает GameplayProvider->ReadObjectPropertiesTimeline(GetGameplayTrack().GetObjectId(), [&Context, &Builder, &PropertiesString](const FGameplayProvider::ObjectPropertiesTimeline& InTimeline) { InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder, &PropertiesString](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, PropertiesString); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62956"></a>

## FObjectPropertiesTrack::BuildDrawState::__anon96eea2090102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 38 · function

```
FObjectPropertiesTrack::BuildDrawState::__anon96eea2090102(const FGameplayProvider::ObjectPropertiesTimeline& InTimeline)
```

Лямбда AST · строки 38–44

```
37 Захват лямбды — [&Context, &Builder, &PropertiesString]
39 Вызывает InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder, &PropertiesString](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, PropertiesString); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62957"></a>

## FObjectPropertiesTrack::BuildDrawState::__anon96eea2090102::__anon96eea2090202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 40 · function

```
FObjectPropertiesTrack::BuildDrawState::__anon96eea2090102::__anon96eea2090202(double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage)
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [&Builder, &PropertiesString]
41 Вызывает Builder.AddEvent(InStartTime, InEndTime, 0, PropertiesString)
42 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62958"></a>

## FObjectPropertiesTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 49 · function

```
void FObjectPropertiesTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 49–53

```
51 Вызывает DrawEvents(Context)
52 Вызывает GetGameplayTrack().DrawHeaderForTimingTrack(Context, *this, false)
```

<a id="sym-62959"></a>

## FObjectPropertiesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 55 · function

```
void FObjectPropertiesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 55–69

```
57 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch);
59 Вызывает FindObjectEvent(SearchParameters, [this, &Tooltip, &HoveredTimingEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectPropertiesMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(FText::Format(LOCTEXT("PropertiesEventFormat", "{0} Properties"), FText::AsNumber(InMessage.PropertyValueEndIndex - InMessage.PropertyValueStartIndex)).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(HoveredTimingEvent.GetStartTime()).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-62960"></a>

## FObjectPropertiesTrack::InitTooltip::__anon96eea2090302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 60 · function

```
FObjectPropertiesTrack::InitTooltip::__anon96eea2090302(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectPropertiesMessage& InMessage)
```

Лямбда AST · строки 60–68

```
59 Захват лямбды — [this, &Tooltip, &HoveredTimingEvent]
61 Вызывает Tooltip.ResetContent()
63 Вызывает Tooltip.AddTitle(FText::Format(LOCTEXT("PropertiesEventFormat", "{0} Properties"), FText::AsNumber(InMessage.PropertyValueEndIndex - InMessage.PropertyValueStartIndex)).ToString())
64 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(HoveredTimingEvent.GetStartTime()).ToString())
65 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString())
67 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-62961"></a>

## FObjectPropertiesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 71 · function

```
const TSharedPtr<const ITimingEvent> FObjectPropertiesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 71–81

```
73 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
75 Вызывает FindObjectEvent(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectPropertiesMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
80 Возвращает FoundEvent
```

<a id="sym-62962"></a>

## FObjectPropertiesTrack::SearchEvent::__anon96eea2090402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 76 · function

```
FObjectPropertiesTrack::SearchEvent::__anon96eea2090402(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectPropertiesMessage& InFoundMessage)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this, &FoundEvent]
77 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-62963"></a>

## FObjectPropertiesTrack::FindObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 83 · function

```
void FObjectPropertiesTrack::FindObjectEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FObjectPropertiesMessage &)> InFoundPredicate) const
```

AST · строки 83–113

```
85 Вызывает TTimingEventSearch<FObjectPropertiesMessage>::Search( InParameters, // Search... [this](TTimingEventSearch<FObjectPropertiesMessage>::FContext& InContext) { const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName); if(GameplayProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); GameplayProvider->ReadObjectPropertiesTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FGameplayProvider::ObjectPropertiesTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } }, // Found! [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectPropertiesMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); })
```

<a id="sym-62964"></a>

## FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 90 · function

```
FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090502(TTimingEventSearch<FObjectPropertiesMessage>::FContext& InContext)
```

Лямбда AST · строки 90–106

```
89 Захват лямбды — [this]
91 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
93 Если (GameplayProvider)
95   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
97   Вызывает GameplayProvider->ReadObjectPropertiesTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FGameplayProvider::ObjectPropertiesTimeline& InTimeline) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62965"></a>

## FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090502::__anon96eea2090602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 98 · function

```
FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090502::__anon96eea2090602(const FGameplayProvider::ObjectPropertiesTimeline& InTimeline)
```

Лямбда AST · строки 98–104

```
97 Захват лямбды — [&InContext]
99 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62966"></a>

## FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090502::__anon96eea2090602::__anon96eea2090702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 100 · function

```
FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090502::__anon96eea2090602::__anon96eea2090702(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [&InContext]
101 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
102 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62967"></a>

## FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 110 · function

```
FObjectPropertiesTrack::FindObjectEvent::__anon96eea2090802(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FObjectPropertiesMessage& InEvent)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [&InFoundPredicate]
111 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-62968"></a>

## FObjectPropertiesTrack::MakeTrackName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 116 · function

```
FText FObjectPropertiesTrack::MakeTrackName(const FGameplaySharedData & InSharedData,uint64 InObjectID,const TCHAR * InName) const
```

AST · строки 116–143

```
118 Объявляет — FText ClassName = LOCTEXT("UnknownClass", "Unknown");
120 Объявляет — const FGameplayProvider* GameplayProvider = InSharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
121 Если (GameplayProvider)
123   Объявляет — bool bIsWorld = false;
125   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
126   Записывает в bIsWorld значение GameplayProvider->IsWorld(InObjectID)
129   Объявляет — FText ObjectName;
130   Если (bIsWorld)
132     Записывает в ObjectName значение GetGameplayTrack().GetWorldName(InSharedData.GetAnalysisSession())
134   Иначе
136     Записывает в ObjectName значение FText::FromString(InName)
139   Возвращает FText::Format(LOCTEXT("ObjectPropertiesTrackName", "Properties - {0}"), ObjectName)
142 Возвращает ClassName
```

<a id="sym-62969"></a>

## FObjectPropertiesTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 145 · function

```
void FObjectPropertiesTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 145–179

```
147 Если (const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
149   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(FText::FromString(GetName()), INDEX_NONE));
150   Объявляет — TArray<TSharedPtr<FVariantTreeNode>> PropertyVariants;
152   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
153   Вызывает GameplayProvider->ReadObjectPropertiesTimeline(GetGameplayTrack().GetObjectId(), [this, &InFrame, GameplayProvider, &Header, &PropertyVariants](const FGameplayProvider::ObjectPropertiesTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, GameplayProvider, &Header, &PropertyVariants](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { GameplayProvider->ReadObjectPropertiesStorage(GetGameplayTrack().GetObjectId(), InMessage, [GameplayProvider, &Header, &PropertyVariants](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if(InStorage[i].ParentId != INDEX_NONE) { PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } }); return TraceServices::EEventEnumerate::Stop; }); })
```

<a id="sym-62970"></a>

## FObjectPropertiesTrack::GetVariantsAtFrame::__anon96eea2090902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 154 · function

```
FObjectPropertiesTrack::GetVariantsAtFrame::__anon96eea2090902(const FGameplayProvider::ObjectPropertiesTimeline& InTimeline)
```

Лямбда AST · строки 154–177

```
153 Захват лямбды — [this, &InFrame, GameplayProvider, &Header, &PropertyVariants]
155 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, GameplayProvider, &Header, &PropertyVariants](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { GameplayProvider->ReadObjectPropertiesStorage(GetGameplayTrack().GetObjectId(), InMessage, [GameplayProvider, &Header, &PropertyVariants](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if(InStorage[i].ParentId != INDEX_NONE) { PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } }); return TraceServices::EEventEnumerate::Stop; })
```

<a id="sym-62971"></a>

## FObjectPropertiesTrack::GetVariantsAtFrame::__anon96eea2090902::__anon96eea2090a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 156 · function

```
FObjectPropertiesTrack::GetVariantsAtFrame::__anon96eea2090902::__anon96eea2090a02(double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage)
```

Лямбда AST · строки 156–176

```
155 Захват лямбды — [this, GameplayProvider, &Header, &PropertyVariants]
157 Вызывает GameplayProvider->ReadObjectPropertiesStorage(GetGameplayTrack().GetObjectId(), InMessage, [GameplayProvider, &Header, &PropertyVariants](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if(InStorage[i].ParentId != INDEX_NONE) { PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } })
175 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-62972"></a>

## FObjectPropertiesTrack::GetVariantsAtFrame::__anon96eea2090902::__anon96eea2090a02::__anon96eea2090b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.cpp, строка 158 · function

```
FObjectPropertiesTrack::GetVariantsAtFrame::__anon96eea2090902::__anon96eea2090a02::__anon96eea2090b02(const TConstArrayView<FObjectPropertyValue> & InStorage)
```

Лямбда AST · строки 158–173

```
157 Захват лямбды — [GameplayProvider, &Header, &PropertyVariants]
159 Цикл — for (int32 i = 0; i < InStorage.Num(); ++i)
161   Вызывает PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage))
164   Если (InStorage[i].ParentId != INDEX_NONE)
166     Вызывает PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef())
168   Иначе
170     Вызывает Header->AddChild(PropertyVariants.Last().ToSharedRef())
```

<a id="sym-62973"></a>

## FObjectPropertiesTrack::FObjectPropertiesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 19 · prototype

```
FObjectPropertiesTrack::FObjectPropertiesTrack(const FGameplaySharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-62974"></a>

## FObjectPropertiesTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 21 · prototype

```
void FObjectPropertiesTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0063.md#sym-62955)

<a id="sym-62975"></a>

## FObjectPropertiesTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 22 · prototype

```
void FObjectPropertiesTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62958)

<a id="sym-62976"></a>

## FObjectPropertiesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 23 · prototype

```
void FObjectPropertiesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62959)

<a id="sym-62977"></a>

## FObjectPropertiesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 24 · prototype

```
const TSharedPtr<const ITimingEvent> FObjectPropertiesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62961)

<a id="sym-62978"></a>

## FObjectPropertiesTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 25 · prototype

```
void FObjectPropertiesTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62969)

<a id="sym-62979"></a>

## FObjectPropertiesTrack::FindObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 29 · prototype

```
void FObjectPropertiesTrack::FindObjectEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FObjectPropertiesMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62963)

Комментарий исходника

```
Helper function used to find an object event
```

<a id="sym-62980"></a>

## FObjectPropertiesTrack::MakeTrackName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/ObjectPropertiesTrack.h, строка 32 · prototype

```
FText FObjectPropertiesTrack::MakeTrackName(const FGameplaySharedData & InSharedData,uint64 InObjectID,const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62968)

Комментарий исходника

```
Helper function to build the track's name
```

<a id="sym-62981"></a>

## RewindDebugger::FPoseWatchCurveTrack::FPoseWatchCurveTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 25 · function

```
RewindDebugger::FPoseWatchCurveTrack::FPoseWatchCurveTrack(uint64 InObjectId,uint32 InCurveId,uint64 InPoseWatchTrackId)
```

AST · строки 25–29

```
26 Инициализирует — : FAnimCurveTrack(InObjectId, InCurveId) , PostWatchTrackId(InPoseWatchTrackId)
28 Пустое тело функции.
```

<a id="sym-62982"></a>

## RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 31 · function

```
void RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal()
```

AST · строки 31–71

```
33 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
34 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
35 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
38 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
39 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
40 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
42 Объявляет — auto& CurvePoints = CurveData->Points;
43 Вызывает CurvePoints.SetNum(0,EAllowShrinking::No)
45 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
47 Вызывает AnimationProvider->ReadPoseWatchTimeline(ObjectId, [this, StartTime, EndTime, AnimationProvider, &CurvePoints](const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline) { InPoseWatchTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, &CurvePoints](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { if (InMessage.PoseWatchId == PostWatchTrackId) { if (InEndTime > StartTime && InStartTime < EndTime) { if(InMessage.bIsEnabled) { double Time = InMessage.RecordingTime; AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, Time, &CurvePoints](const FSkeletalMeshNamedCurve& InCurve) { if (InCurve.Id == CurveId) { CurvePoints.Add({Time,InCurve.Value}); } }); } } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-62983"></a>

## RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal::__anon4d465ed30102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 48 · function

```
RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal::__anon4d465ed30102(const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline)
```

Лямбда AST · строки 48–70

```
47 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, &CurvePoints]
49 Вызывает InPoseWatchTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, AnimationProvider, &CurvePoints](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { if (InMessage.PoseWatchId == PostWatchTrackId) { if (InEndTime > StartTime && InStartTime < EndTime) { if(InMessage.bIsEnabled) { double Time = InMessage.RecordingTime; AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, Time, &CurvePoints](const FSkeletalMeshNamedCurve& InCurve) { if (InCurve.Id == CurveId) { CurvePoints.Add({Time,InCurve.Value}); } }); } } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62984"></a>

## RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal::__anon4d465ed30102::__anon4d465ed30202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 50 · function

```
RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal::__anon4d465ed30102::__anon4d465ed30202(double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage)
```

Лямбда AST · строки 50–69

```
49 Захват лямбды — [this, StartTime, EndTime, AnimationProvider, &CurvePoints]
51 Если (InMessage.PoseWatchId == PostWatchTrackId)
53   Если (InEndTime > StartTime && InStartTime < EndTime)
55     Если (InMessage.bIsEnabled)
57       Объявляет — double Time = InMessage.RecordingTime;
58       Вызывает AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, Time, &CurvePoints](const FSkeletalMeshNamedCurve& InCurve) { if (InCurve.Id == CurveId) { CurvePoints.Add({Time,InCurve.Value}); } })
68 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62985"></a>

## RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal::__anon4d465ed30102::__anon4d465ed30202::__anon4d465ed30302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 59 · function

```
RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal::__anon4d465ed30102::__anon4d465ed30202::__anon4d465ed30302(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — [this, Time, &CurvePoints]
60 Если (InCurve.Id == CurveId)
62   Вызывает CurvePoints.Add({Time,InCurve.Value})
```

<a id="sym-62986"></a>

## RewindDebugger::FPoseWatchCurveTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 73 · function

```
TSharedPtr<SWidget> RewindDebugger::FPoseWatchCurveTrack::GetDetailsViewInternal()
```

AST · строки 73–80

```
75 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
76 Объявляет — TSharedPtr<SPoseWatchCurvesView> PoseWatchCurvesView = SNew(SPoseWatchCurvesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Lambda([RewindDebugger]{ return RewindDebugger->CurrentTraceTime(); });
78 Вызывает PoseWatchCurvesView->SetPoseWatchCurveFilter(PostWatchTrackId, CurveId)
79 Возвращает PoseWatchCurvesView
```

<a id="sym-62987"></a>

## RewindDebugger::FPoseWatchCurveTrack::GetDetailsViewInternal::__anon4d465ed30402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 77 · function

```
RewindDebugger::FPoseWatchCurveTrack::GetDetailsViewInternal::__anon4d465ed30402
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [RewindDebugger]
77 Возвращает RewindDebugger->CurrentTraceTime()
```

<a id="sym-62988"></a>

## RewindDebugger::FPoseWatchTrack::FPoseWatchTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 82 · function

```
RewindDebugger::FPoseWatchTrack::FPoseWatchTrack(uint64 InObjectId,uint64 InPoseWatchTrackId,FColor InColor,uint32 InNameId)
```

AST · строки 82–90

```
83 Инициализирует — : ObjectId(InObjectId) , PoseWatchTrackId(InPoseWatchTrackId) , Color(InColor) , NameId(InNameId)
88 Записывает в EnabledSegments значение MakeShared<SSegmentedTimelineView::FSegmentData>()
89 Записывает в Icon значение UPoseWatchPoseElement::StaticGetIcon()
```

<a id="sym-62989"></a>

## RewindDebugger::FPoseWatchTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 92 · function

```
FText RewindDebugger::FPoseWatchTrack::GetDisplayNameInternal() const
```

AST · строки 92–95

```
94 Возвращает TrackName
```

<a id="sym-62990"></a>

## RewindDebugger::FPoseWatchTrack::GetSegmentData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 97 · function

```
TSharedPtr<SSegmentedTimelineView::FSegmentData> RewindDebugger::FPoseWatchTrack::GetSegmentData() const
```

AST · строки 97–100

```
99 Возвращает EnabledSegments
```

<a id="sym-62991"></a>

## RewindDebugger::FPoseWatchTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 102 · function

```
bool RewindDebugger::FPoseWatchTrack::UpdateInternal()
```

AST · строки 102–224

```
104 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
106 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
107 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
108 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
110 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
111 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
113 Объявляет — bool bChanged = false;
115 Если (AnimationProvider && EnabledSegments.IsValid())
117   Вызывает EnabledSegments->Segments.SetNum(0, EAllowShrinking::No)
119   Операция — struct FPoseWatchEnabledTime { double RecordingTime; bool bIsEnabled; bool operator <(const FPoseWatchEnabledTime& Other) const { return RecordingTime < Other.RecordingTime; } }
130   Объявляет — TArray<FPoseWatchEnabledTime> RecordingTimes;
132   Объявляет — TArray<uint64> UniqueCurveIds;
135   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
137   Вызывает AnimationProvider->ReadPoseWatchTimeline(ObjectId, [this, StartTime, EndTime, &RecordingTimes, &UniqueCurveIds, AnimationProvider](const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline) { InPoseWatchTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, &RecordingTimes, &UniqueCurveIds, AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { if (InMessage.PoseWatchId == PoseWatchTrackId) { Color = InMessage.Color; NameId = InMessage.NameId; FPoseWatchEnabledTime EnabledTime; EnabledTime.RecordingTime = InMessage.RecordingTime; EnabledTime.bIsEnabled = InMessage.bIsEnabled; RecordingTimes.Add(EnabledTime); AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, &UniqueCurveIds](const FSkeletalMeshNamedCurve& InCurve) { UniqueCurveIds.AddUnique(InCurve.Id); }); } return TraceServices::EEventEnumerate::Continue; }); })
161   Если (const TCHAR* FoundName = AnimationProvider->GetName(NameId))
163     Записывает в bChanged значение bChanged || TrackName.ToString().Compare(FoundName) != 0
164     Записывает в TrackName значение FText::FromString(FoundName)
168   Если (!RecordingTimes.IsEmpty())
170     Вызывает RecordingTimes.Sort()
171     Объявляет — double RangeStart = 0.0;
173     Объявляет — bool bIsEnabled = RecordingTimes[0].bIsEnabled;
174     Цикл — for (int32 Index = 1; Index < RecordingTimes.Num(); ++Index)
177       Если (!bIsEnabled && RecordingTimes[Index].bIsEnabled)
179         Записывает в RangeStart значение RecordingTimes[Index].RecordingTime
180         Записывает в bIsEnabled значение true
184       Иначе
184         Если (bIsEnabled && !RecordingTimes[Index].bIsEnabled)
186           Объявляет — double RangeEnd = RecordingTimes[Index].RecordingTime;
187           Записывает в bIsEnabled значение false
188           Вызывает EnabledSegments->Segments.Add(TRange<double>(RangeStart, RangeEnd))
192     Если (bIsEnabled)
195       Вызывает EnabledSegments->Segments.Add(TRange<double>(RangeStart, RecordingTimes.Last().RecordingTime))
199   Вызывает UniqueCurveIds.StableSort()
200   Объявляет — const int32 TrackCount = UniqueCurveIds.Num();
202   Если (Children.Num() != TrackCount)
204     Записывает в bChanged значение true
207   Вызывает Children.SetNum(UniqueCurveIds.Num())
208   Цикл — for(int i = 0; i < TrackCount; i++)
210     Если (!Children[i].IsValid() || !(Children[i].Get()->GetCurveId() == UniqueCurveIds[i]))
212       Записывает в Children[i] значение MakeShared<FPoseWatchCurveTrack>(ObjectId, UniqueCurveIds[i], PoseWatchTrackId)
213       Записывает в bChanged значение true
216     Если (Children[i]->Update())
218       Записывает в bChanged значение true
223 Возвращает bChanged
```

<a id="sym-62992"></a>

## RewindDebugger::FPoseWatchTrack::UpdateInternal::FPoseWatchEnabledTime::operator <

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 124 · function

```
bool RewindDebugger::FPoseWatchTrack::UpdateInternal::FPoseWatchEnabledTime::operator <(const FPoseWatchEnabledTime & Other) const
```

Результат определяет оператор < для левого операнда RecordingTime и правого операнда Other.RecordingTime.

AST · строки 124–127

```
126 Возвращает RecordingTime < Other.RecordingTime
```

<a id="sym-62993"></a>

## RewindDebugger::FPoseWatchTrack::UpdateInternal::__anon4d465ed30502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 138 · function

```
RewindDebugger::FPoseWatchTrack::UpdateInternal::__anon4d465ed30502(const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline)
```

Лямбда AST · строки 138–159

```
137 Захват лямбды — [this, StartTime, EndTime, &RecordingTimes, &UniqueCurveIds, AnimationProvider]
139 Вызывает InPoseWatchTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime, &RecordingTimes, &UniqueCurveIds, AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { if (InMessage.PoseWatchId == PoseWatchTrackId) { Color = InMessage.Color; NameId = InMessage.NameId; FPoseWatchEnabledTime EnabledTime; EnabledTime.RecordingTime = InMessage.RecordingTime; EnabledTime.bIsEnabled = InMessage.bIsEnabled; RecordingTimes.Add(EnabledTime); AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, &UniqueCurveIds](const FSkeletalMeshNamedCurve& InCurve) { UniqueCurveIds.AddUnique(InCurve.Id); }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-62994"></a>

## RewindDebugger::FPoseWatchTrack::UpdateInternal::__anon4d465ed30502::__anon4d465ed30602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 140 · function

```
RewindDebugger::FPoseWatchTrack::UpdateInternal::__anon4d465ed30502::__anon4d465ed30602(double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage)
```

Лямбда AST · строки 140–158

```
139 Захват лямбды — [this, StartTime, EndTime, &RecordingTimes, &UniqueCurveIds, AnimationProvider]
141 Если (InMessage.PoseWatchId == PoseWatchTrackId)
143   Записывает в Color значение InMessage.Color
144   Записывает в NameId значение InMessage.NameId
146   Объявляет — FPoseWatchEnabledTime EnabledTime;
147   Записывает в EnabledTime.RecordingTime значение InMessage.RecordingTime
148   Записывает в EnabledTime.bIsEnabled значение InMessage.bIsEnabled
150   Вызывает RecordingTimes.Add(EnabledTime)
152   Вызывает AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, &UniqueCurveIds](const FSkeletalMeshNamedCurve& InCurve) { UniqueCurveIds.AddUnique(InCurve.Id); })
157 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-62995"></a>

## RewindDebugger::FPoseWatchTrack::UpdateInternal::__anon4d465ed30502::__anon4d465ed30602::__anon4d465ed30702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 153 · function

```
RewindDebugger::FPoseWatchTrack::UpdateInternal::__anon4d465ed30502::__anon4d465ed30602::__anon4d465ed30702(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [this, &UniqueCurveIds]
154 Вызывает UniqueCurveIds.AddUnique(InCurve.Id)
```

<a id="sym-62996"></a>

## RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 226 · function

```
TSharedPtr<SWidget> RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal()
```

AST · строки 226–236

```
228 Объявляет — const auto GetPoseWatchColorLambda = [this]() -> FLinearColor { return FLinearColor(Color); };
230 Объявляет — const auto TimelineView = SNew(SSegmentedTimelineView) .FillColor_Lambda(GetPoseWatchColorLambda) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .SegmentData_Raw(this, &FPoseWatchTrack::GetSegmentData);
235 Возвращает TimelineView
```

<a id="sym-62997"></a>

## RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal::__anon4d465ed30802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 228 · function

```
FLinearColor RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal::__anon4d465ed30802()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает FLinearColor(Color)
```

<a id="sym-62998"></a>

## RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal::__anon4d465ed30902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 232 · function

```
RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal::__anon4d465ed30902()
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-62999"></a>

## RewindDebugger::FPoseWatchTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 238 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPoseWatchTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 238–241

```
240 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-63000"></a>

## RewindDebugger::FPoseWatchesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 243 · function

```
FName RewindDebugger::FPoseWatchesTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 243–246

```
245 Возвращает UAnimInstance::StaticClass()->GetFName()
```

