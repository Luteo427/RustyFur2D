# Записи 52001–53000

[По модулям](README.md) · [Предыдущий том](symbols-0052.md) · [Следующий том](symbols-0054.md)

<a id="sym-52001"></a>

## GetTransformFrames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 477 · function

```
void GetTransformFrames(TSharedPtr<ISequencer> & Sequencer,const FControlRigSnapperSelection & SnapItem,FFrameNumber StartFrame,FFrameNumber EndFrame,TSortedMap<FFrameNumber,FFrameNumber> & OutFrameMap)
```

AST · строки 477–543

```
479 Объявляет — TArray<FFrameNumber> FramesToUse;
480 Объявляет — TArray<FActorForWorldTransforms> ParentActors;
481 Объявляет — TArray<FControlRigForWorldTransforms> ParentControlRigs;
483 Перебор — for (const FActorForWorldTransforms& ActorsFor : SnapItem.Actors)
485   Вызывает FramesToUse.Reset()
486   Вызывает ParentActors.Reset()
487   Вызывает ParentControlRigs.Reset()
488   Вызывает ParentActors.Add(ActorsFor)
489   Вызывает MovieSceneToolHelpers::GetActorParents(ActorsFor, ParentActors)
491 Перебор — for (const FControlRigForWorldTransforms& ControlRigsFor : SnapItem.ControlRigs)
493   Вызывает FramesToUse.Reset()
494   Вызывает ParentActors.Reset()
495   Вызывает ParentControlRigs.Reset()
496   Вызывает ParentControlRigs.Add(ControlRigsFor)
497   Вызывает GetControlRigParents(ControlRigsFor, ParentActors, ParentControlRigs)
500 Перебор — for (FActorForWorldTransforms& Actor : ParentActors)
502   Объявляет — FGuid Guid;
503   Если (Actor.Component.Get())
505     Записывает в Guid значение Sequencer->GetHandleToObject(Actor.Component.Get(), false)
507   Если (!Guid.IsValid())
509     Записывает в Guid значение Sequencer->GetHandleToObject(Actor.Actor.Get(), false)
511   Если (Guid.IsValid())
513     Если (UMovieScene3DTransformSection* TransformSection = MovieSceneToolHelpers::GetTransformSection(Sequencer.Get(), Guid))
515       Объявляет — TArrayView<FMovieSceneDoubleChannel*> Channels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
516       Объявляет — TArray<FFrameNumber> TransformFrameTimes = FMovieSceneConstraintChannelHelper::GetTransformTimes( Channels, StartFrame, EndFrame);
518       Перебор — for (FFrameNumber& FrameNumber : TransformFrameTimes)
520         Вызывает OutFrameMap.Add(FrameNumber)
525 Перебор — for (FControlRigForWorldTransforms& ControlRig : ParentControlRigs)
527   Перебор — for (FName& ControlName : ControlRig.ControlNames)
529     Объявляет — UMovieSceneControlRigParameterSection* Section = GetControlRigSection(Sequencer.Get(), ControlRig.ControlRig.Get(), ControlName);
530     Если (Section)
532       Объявляет — TArrayView<FMovieSceneFloatChannel*> Channels = FControlRigSequencerHelpers::GetFloatChannels(ControlRig.ControlRig.Get(), ControlName, Section);
534       Объявляет — TArray<FFrameNumber> TransformFrameTimes = FMovieSceneConstraintChannelHelper::GetTransformTimes( Channels, StartFrame, EndFrame);
536       Перебор — for (FFrameNumber& FrameNumber : TransformFrameTimes)
538         Вызывает OutFrameMap.Add(FrameNumber)
```

<a id="sym-52002"></a>

## FControlRigSnapper::SnapIt

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/ControlRigSnapper.cpp, строка 545 · function

```
bool FControlRigSnapper::SnapIt(FFrameNumber StartFrame,FFrameNumber EndFrame,const FControlRigSnapperSelection & ActorToSnap,const FControlRigSnapperSelection & ParentToSnap,const UControlRigSnapSettings * SnapSettings)
```

AST · строки 545–800

```
548 Объявляет — TWeakPtr<ISequencer> InSequencer = GetSequencer();
549 Если (InSequencer.IsValid() && InSequencer.Pin()->GetFocusedMovieSceneSequence() && ActorToSnap.IsValid())
551   Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer.Pin();
552   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
555   Объявляет — TArray<FFrameNumber> Frames;
556   Если (SnapSettings && SnapSettings->BakingKeySettings == EBakingKeySettings::AllFrames)
558     Вызывает MovieSceneToolHelpers::CalculateFramesBetween(MovieScene, StartFrame, EndFrame, SnapSettings->FrameIncrement,Frames)
560   Иначе
562     Объявляет — TSortedMap<FFrameNumber, FFrameNumber> FrameMap;
563     Объявляет — FFrameNumber LocalStartFrame = StartFrame;
564     Объявляет — FFrameNumber LocalEndFrame = EndFrame;
565     Если (EndFrame < StartFrame)
567       Вызывает Swap<FFrameNumber>(LocalStartFrame, LocalEndFrame)
569     Вызывает GetTransformFrames(Sequencer, ParentToSnap, LocalStartFrame, LocalEndFrame, FrameMap)
570     Вызывает GetTransformFrames(Sequencer, ActorToSnap, LocalStartFrame, LocalEndFrame, FrameMap)
571     Вызывает FrameMap.GenerateKeyArray(Frames)
572     Если (LocalStartFrame == EndFrame)
574       Вызывает Algo::Reverse(Frames)
578   Если (Frames.Num() == 0)
580     Вызывает UE_LOGF(LogControlRig, Error, "No Frames To Snap, probably no keys within time range")
581     Возвращает false
586   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SnapAnimation", "Snap Animation"));
588   Объявляет — FAllSpawnableRestoreState SpawnableRestoreState(Sequencer->GetSharedPlaybackState().ToSharedPtr());
590   Объявляет — TArray<FTransform> WorldTransformToSnap;
591   Объявляет — bool bSnapToFirstFrameNotParents = !CalculateWorldTransformsFromParents(Sequencer.Get(), ParentToSnap, Frames, WorldTransformToSnap);
592   Если (Frames.Num() != WorldTransformToSnap.Num())
594     Вызывает UE_LOGF(LogControlRig, Error, "Number of Frames %d to Snap different than Parent Frames %d", Frames.Num(),WorldTransformToSnap.Num())
595     Вызывает ScopedTransaction.Cancel()
596     Возвращает false
599   Объявляет — const bool bAvoidEvaluates = (Frames.Num() == 0) || (Frames.Num() == 1 && Frames[0] == Sequencer->GetLocalTime().Time.RoundToFrame());
602   Если (bAvoidEvaluates == false)
604     Вызывает Sequencer->ForceEvaluate()
607   Объявляет — TArray<FGuidAndActor > ActorsToSnap;
609   Перебор — for (const FActorForWorldTransforms& ActorSelection : ActorToSnap.Actors)
611     Если (ActorSelection.Actor.IsValid())
613       Объявляет — AActor* Actor = ActorSelection.Actor.Get();
614       Объявляет — FGuid ObjectHandle = Sequencer->GetHandleToObject(Actor,false);
615       Если (ObjectHandle.IsValid() == false)
617         Объявляет — TArray<TWeakObjectPtr<AActor> > ActorsToAdd;
618         Вызывает ActorsToAdd.Add(Actor)
619         Объявляет — TArray<FGuid> ActorTracks = Sequencer->AddActors(ActorsToAdd, false);
620         Если (ActorTracks[0].IsValid())
622           Вызывает ActorsToSnap.Add(FGuidAndActor(ActorTracks[0], Actor))
625       Иначе
627         Вызывает ActorsToSnap.Add(FGuidAndActor(ObjectHandle, Actor))
632   Объявляет — const bool bKeepOffset = SnapSettings && SnapSettings->bKeepOffset;
635   Перебор — for (FGuidAndActor& GuidActor : ActorsToSnap)
637     Если (bSnapToFirstFrameNotParents || bKeepOffset)
639       Объявляет — TArray<FFrameNumber> OneFrame;
640       Вызывает OneFrame.Add(Frames[0])
641       Объявляет — TArray<FTransform> OneTransform;
642       Объявляет — FActorForWorldTransforms ActorSelection;
643       Записывает в ActorSelection.Actor значение GuidActor.Actor
644       Вызывает MovieSceneToolHelpers::GetActorWorldTransforms(Sequencer.Get(), ActorSelection, OneFrame, OneTransform)
645       Если (bSnapToFirstFrameNotParents)
647         Перебор — for (FTransform& Transform : WorldTransformToSnap)
649           Записывает в Transform значение OneTransform[0]
652       Иначе
654         Объявляет — FTransform FirstWorld = WorldTransformToSnap[0];
655         Перебор — for (FTransform& Transform : WorldTransformToSnap)
657           Записывает в Transform значение OneTransform[0].GetRelativeTransform(FirstWorld) * Transform
662     Вызывает GuidActor.SetTransform(Sequencer, Frames, WorldTransformToSnap, SnapSettings)
666   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
667   Объявляет — FRigControlModifiedContext Context;
668   Записывает в Context.SetKey значение EControlRigSetKey::Always
670   Объявляет — TSet<UMovieSceneControlRigParameterSection*> ControlRigSections;
671   Перебор — for (const FControlRigForWorldTransforms& ControlRigAndSelection : ActorToSnap.ControlRigs)
674     Объявляет — UControlRig* ControlRig = ControlRigAndSelection.ControlRig.Get();
676     Если (ControlRig)
678       Если (TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding())
680         Объявляет — USceneComponent* Component = Cast<USceneComponent>(ObjectBinding->GetBoundObject());
681         Если (!Component)
683           Переходит к следующей итерации — continue;
685         Объявляет — AActor* Actor = Component->GetTypedOuter< AActor >();
686         Если (!Actor)
688           Переходит к следующей итерации — continue;
690         Вызывает ControlRig->Modify()
691         Объявляет — TArray<FTransform> ControlRigParentWorldTransforms;
692         Объявляет — FActorForWorldTransforms ControlRigActorSelection;
693         Записывает в ControlRigActorSelection.Actor значение Actor
694         Вызывает MovieSceneToolHelpers::GetActorWorldTransforms(Sequencer.Get(), ControlRigActorSelection, Frames, ControlRigParentWorldTransforms)
695         Объявляет — FControlRigSnapper Snapper;
696         Перебор — for (const FName& Name : ControlRigAndSelection.ControlNames)
698           Объявляет — TArray<FFrameNumber> OneFrame;
699           Вызывает OneFrame.SetNum(1)
700           Объявляет — TArray<FTransform> CurrentControlRigTransform, CurrentParentWorldTransform;
701           Вызывает CurrentControlRigTransform.SetNum(1)
702           Вызывает CurrentParentWorldTransform.SetNum(1)
703           Если (bSnapToFirstFrameNotParents || bKeepOffset)
705             Записывает в OneFrame[0] значение Frames[0]
706             Записывает в CurrentParentWorldTransform[0] значение ControlRigParentWorldTransforms[0]
707             Вызывает Snapper.GetControlRigControlTransforms(Sequencer.Get(), ControlRig, Name, OneFrame, CurrentParentWorldTransform, CurrentControlRigTransform)
708             Если (bSnapToFirstFrameNotParents)
710               Перебор — for (FTransform& Transform : WorldTransformToSnap)
712                 Записывает в Transform значение CurrentControlRigTransform[0]
715             Иначе
715               Если (bKeepOffset)
717                 Объявляет — FTransform FirstWorld = WorldTransformToSnap[0];
718                 Перебор — for (FTransform& Transform : WorldTransformToSnap)
720                   Записывает в Transform значение CurrentControlRigTransform[0].GetRelativeTransform(FirstWorld) * Transform
726           Если (SnapSettings)
728             Записывает в Context.KeyMask значение 0
730             Если (SnapSettings->bSnapPosition == true)
732               Обновляет Context.KeyMask операцией |= с (uint32)EControlRigContextChannelToKey::Translation
734             Если (SnapSettings->bSnapRotation == true)
736               Обновляет Context.KeyMask операцией |= с (uint32)EControlRigContextChannelToKey::Rotation
738             Если (SnapSettings->bSnapScale == true)
740               Обновляет Context.KeyMask операцией |= с (uint32)EControlRigContextChannelToKey::Scale
744           Цикл — for (int32 Index = 0; Index < WorldTransformToSnap.Num(); ++Index)
746             Записывает в OneFrame[0] значение Frames[Index]
747             Записывает в CurrentParentWorldTransform[0] значение ControlRigParentWorldTransforms[Index]
749             Вызывает GetControlRigControlTransforms(Sequencer.Get(), ControlRig, Name, OneFrame, CurrentParentWorldTransform, CurrentControlRigTransform)
750             Если (SnapSettings)
752               Объявляет — FTransform& Transform = WorldTransformToSnap[Index];
753               Объявляет — const FTransform& CurrentTransform = CurrentControlRigTransform[0];
754               Если (SnapSettings->bSnapPosition == false)
756                 Объявляет — FVector CurrentPosition = CurrentTransform.GetLocation();
757                 Вызывает Transform.SetLocation(CurrentPosition)
759               Если (SnapSettings->bSnapRotation == false)
761                 Объявляет — FQuat CurrentRotation = CurrentTransform.GetRotation();
762                 Вызывает Transform.SetRotation(CurrentRotation)
764               Если (SnapSettings->bSnapScale == false)
766                 Объявляет — FVector Scale = CurrentTransform.GetScale3D();
767                 Вызывает Transform.SetScale3D(Scale)
770             Объявляет — const FFrameNumber& FrameNumber = Frames[Index];
771             Записывает в Context.LocalTime значение TickResolution.AsSeconds(FFrameTime(FrameNumber))
772             Объявляет — FTransform GlobalTransform = WorldTransformToSnap[Index].GetRelativeTransform(ControlRigParentWorldTransforms[Index]);
773             Если (FRigControlElement* ControlElement = ControlRig->FindControl(Name))
775               Вызывает UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(GlobalTransform, ControlRig, ControlElement, Context)
777             Объявляет — UMovieSceneControlRigParameterSection* ControlRigSection = GetControlRigSection(Sequencer.Get(), ControlRig,Name);
778             Вызывает ControlRigSections.Add(ControlRigSection)
782         Если (SnapSettings && SnapSettings->BakingKeySettings != EBakingKeySettings::KeysOnly && SnapSettings->bReduceKeys == true && Frames.Num() > 2)
785           Перебор — for (UMovieSceneControlRigParameterSection* ControlRigSection : ControlRigSections)
787             Объявляет — FKeyDataOptimizationParams Param;
788             Записывает в Param.bAutoSetInterpolation значение true
789             Записывает в Param.Tolerance значение SnapSettings->Tolerance
790             Объявляет — TRange<FFrameNumber> Range(Frames[0], Frames[Frames.Num() - 1]);
791             Записывает в Param.Range значение Range
792             Вызывает MovieSceneToolHelpers::OptimizeSection(Param, ControlRigSection)
799 Возвращает true
```

<a id="sym-52003"></a>

## UCreateControlPoseAssetRigSettings::UCreateControlPoseAssetRigSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/CreateControlAssetRigSettings.cpp, строка 10 · function

```
UCreateControlPoseAssetRigSettings::UCreateControlPoseAssetRigSettings(const FObjectInitializer & Initializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(Initializer)
13 Записывает в AssetName значение FString("ControlRigPose")
```

<a id="sym-52004"></a>

## UE::AIE::FArrayOfTransforms::Interp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 50 · function

```
FTransform UE::AIE::FArrayOfTransforms::Interp(const FFrameNumber & InTime,const TArray<int32> & TransformIndices,const TArray<FFrameNumber> & CurrentFrames)
```

AST · строки 50–89

```
52 Объявляет — FTransform Value = FTransform::Identity;
53 Объявляет — const int32 StartIndex = Algo::LowerBound(CurrentFrames, InTime);
54 Если (StartIndex != INDEX_NONE)
56   Если (StartIndex >= CurrentFrames.Num())
58     Объявляет — const int32 Index = TransformIndices[CurrentFrames.Num() -1];
59     Записывает в Value значение Transforms[Index]
61   Иначе
61     Если (InTime == CurrentFrames[StartIndex] || (StartIndex + 1) == CurrentFrames.Num())
64       Объявляет — const int32 Index = TransformIndices[StartIndex];
65       Записывает в Value значение Transforms[Index]
67     Иначе
69       Объявляет — const FFrameNumber Frame1 = CurrentFrames[StartIndex];
70       Объявляет — const FFrameNumber Frame2 = CurrentFrames[StartIndex + 1];
71       Если (Frame1 != Frame2)
73         Объявляет — const double FrameDiff = (double)(Frame2.Value - Frame1.Value);
74         Объявляет — const double T = (double)(InTime.Value - Frame1.Value) / FrameDiff;
75         Объявляет — const int32 Index1 = TransformIndices[StartIndex];
76         Объявляет — const int32 Index2 = TransformIndices[StartIndex + 1];
78         Объявляет — FTransform KeyAtom1 = Transforms[Index1];
79         Объявляет — FTransform KeyAtom2 = Transforms[Index1];
81         Вызывает KeyAtom1.NormalizeRotation()
82         Вызывает KeyAtom2.NormalizeRotation()
84         Вызывает Value.Blend(KeyAtom1, KeyAtom2, T)
88 Возвращает Value
```

<a id="sym-52005"></a>

## UE::AIE::GetActorWorldTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 92 · function

```
bool UE::AIE::GetActorWorldTransform(const FActorForWorldTransforms & ActorSelection,FTransform & OutTransform,FTransform & OutParentTransform,bool bUpdateAnimation,float InDeltaTime)
```

AST · строки 92–164

```
94 Объявляет — USceneComponent* SceneComponent = nullptr;
95 Объявляет — AActor* Actor = ActorSelection.Actor.Get();
96 Если (Actor)
98   Записывает в SceneComponent значение Actor->GetRootComponent()
100 Иначе
102   Записывает в SceneComponent значение ActorSelection.Component.IsValid() ? Cast<USceneComponent>(ActorSelection.Component.Get()) : nullptr
103   Если (SceneComponent)
105     Записывает в Actor значение SceneComponent->GetTypedOuter<AActor>()
109 Если (Actor && SceneComponent)
111   Объявляет — USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(SceneComponent);
112   Если (!SkelMeshComp)
114     Записывает в SkelMeshComp значение MovieSceneToolHelpers::AcquireSkeletalMeshFromObject(Actor)
117   Если (bUpdateAnimation)
119     Объявляет — AActor* Parent = Actor;
120     Цикл с условием — while (Parent)
122       Объявляет — TArray<USkeletalMeshComponent*> MeshComps;
123       Вызывает Parent->GetComponents(MeshComps, true)
124       Перебор — for (USkeletalMeshComponent* MeshComp : MeshComps)
126         Вызывает MeshComp->TickAnimation(InDeltaTime, false)
127         Вызывает MeshComp->RefreshBoneTransforms()
128         Вызывает MeshComp->RefreshFollowerComponents()
129         Вызывает MeshComp->UpdateComponentToWorld()
130         Вызывает MeshComp->FinalizeBoneTransform()
133       Записывает в Parent значение Parent->GetAttachParentActor()
137   Записывает в OutTransform значение (SkelMeshComp && ActorSelection.SocketName != NAME_None) ? SkelMeshComp->GetSocketTransform(ActorSelection.SocketName) : SceneComponent->GetComponentToWorld()
141   Объявляет — AActor* ParentActor = Actor->GetAttachParentActor();
142   Если (ParentActor)
144     Записывает в SceneComponent значение ParentActor->GetRootComponent()
145     Записывает в SkelMeshComp значение Cast<USkeletalMeshComponent>(SceneComponent)
147     Если (!SkelMeshComp)
149       Записывает в SkelMeshComp значение MovieSceneToolHelpers::AcquireSkeletalMeshFromObject(Actor)
151     Объявляет — FName SocketName = Actor->GetAttachParentSocketName();
153     Записывает в OutParentTransform значение (SkelMeshComp && SocketName != NAME_None) ? SkelMeshComp->GetSocketTransform(SocketName) : SceneComponent->GetComponentToWorld()
157   Иначе
159     Записывает в OutParentTransform значение FTransform::Identity
161   Возвращает true
163 Возвращает false
```

<a id="sym-52006"></a>

## UE::AIE::FEvalHelpers::EvaluateSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 166 · function

```
bool UE::AIE::FEvalHelpers::EvaluateSequencer(UWorld * World,ISequencer * Sequencer,const TSet<const UMovieSceneTrack * > & RelevantTracks)
```

AST · строки 166–208

```
168 Если (World == nullptr || Sequencer == nullptr || Sequencer->GetFocusedMovieSceneSequence() == nullptr || Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene() == nullptr)
171   Возвращает false
174 Объявляет — FAllSpawnableRestoreState SpawnableRestoreState(Sequencer->GetSharedPlaybackState().ToSharedPtr());
176 Объявляет — const FQualifiedFrameTime QFrameTime = Sequencer->GetGlobalTime();
177 Объявляет — FMovieSceneContext Context = FMovieSceneContext(FMovieSceneEvaluationRange(QFrameTime.Time, QFrameTime.Rate), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
180 Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
181 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
182 Вызывает Controller.EvaluateAllConstraints()
184 Перебор — for (const UMovieSceneTrack* Track : RelevantTracks)
186   Если (const UMovieSceneControlRigParameterTrack* CRTrack = Cast<UMovieSceneControlRigParameterTrack>(Track))
188     Если (UControlRig* ControlRig = CRTrack->GetControlRig())
190       Вызывает ControlRig->Evaluate_AnyThread()
191       Если (ControlRig->GetObjectBinding())
193         Объявляет — const TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding();
194         Объявляет — USceneComponent* Component = ObjectBinding ? Cast<USceneComponent>(ObjectBinding->GetBoundObject()) : nullptr;
195         Если (AActor* Actor = Component ? Component->GetTypedOuter< AActor >() : nullptr)
197           Объявляет — constexpr bool bUpdateAnimation = true;
198           Объявляет — constexpr float DeltaTime = 0.0f;
199           Объявляет — FControlRigWorldTransformProvider Provider(Actor, Component, ControlRig, DeltaTime);
201           Вызывает Provider.GetComponentTransform(bUpdateAnimation)
207 Возвращает true
```

<a id="sym-52007"></a>

## UE::AIE::FEvalHelpers::CalculateWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 211 · function

```
bool UE::AIE::FEvalHelpers::CalculateWorldTransforms(UWorld * World,ISequencer * Sequencer,const UE::AIE::FFrameTimeByIndex & FrameTimeByIndex,const TArray<int32> & Indices,TArray<UE::AIE::FActorAndWorldTransforms> & Actors,TMap<UControlRig *,UE::AIE::FControlRigAndWorldTransforms> & ControlRigs)
```

AST · строки 211–330

```
214 Если (World == nullptr || Sequencer == nullptr || Sequencer->GetFocusedMovieSceneSequence() == nullptr || Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene() == nullptr)
217   Возвращает false
219 Объявляет — FMovieSceneSequenceIDRef Template = Sequencer->GetFocusedTemplateID();
220 Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped();
221 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToLocalTransform.Inverse();
222 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
223 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
224 Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
226 Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = Sequencer->GetSubSequenceRange();
227 Объявляет — const FFrameNumber StartFrame = OptionalRange.IsSet() ? OptionalRange.GetValue().GetLowerBoundValue() : MovieScene->GetPlaybackRange().GetLowerBoundValue();
228 Объявляет — const FFrameNumber EndFrame = OptionalRange.IsSet() ? OptionalRange.GetValue().GetUpperBoundValue() : MovieScene->GetPlaybackRange().GetUpperBoundValue();
230 Объявляет — FAllSpawnableRestoreState SpawnableRestoreState(Sequencer->GetSharedPlaybackState().ToSharedPtr());
232 Объявляет — const FControlRigEditMode::FTurnOffPosePoseUpdate TurnOff;
234 Объявляет — const float DisplayRate = static_cast<float>(MovieScene->GetDisplayRate().AsDecimal());
235 Объявляет — const float DeltaTime = DisplayRate > 0.f ? 1.f / DisplayRate : 1.f / 30.f;
238 Объявляет — TSet<AActor*> CachedActors;
239 Объявляет — auto ShouldUpdateAnimation = [&CachedActors](AActor* Actor) { AActor* Parent = Actor; while (Parent) { if (CachedActors.Contains(Parent)) { return false; } Parent = Parent->GetAttachParentActor(); } return true; };
253 Перебор — for (int32 Index : Indices)
255   Вызывает CachedActors.Reset()
257   Объявляет — FFrameNumber FrameNumber = FrameTimeByIndex.CalculateFrame(Index);
258   Если (FrameNumber < StartFrame || FrameNumber > EndFrame)
260     Переходит к следующей итерации — continue;
262   Если (FrameNumber == EndFrame && FrameNumber != StartFrame)
264     Операция — --FrameNumber
266   Объявляет — FFrameTime GlobalTime = LocalToRootTransform.TryTransformTime(FrameNumber).Get(FrameNumber);
268   Объявляет — FMovieSceneContext Context = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
269   Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
271   Объявляет — const Anim::FEvaluationForCachingScope CachingScope(DeltaTime);
272   Вызывает Controller.EvaluateAllConstraints()
275   Перебор — for (FActorAndWorldTransforms& ActorAndTransforms : Actors)
277     Объявляет — const FActorForWorldTransforms& ActorData = ActorAndTransforms.Actor;
278     Объявляет — auto GetResolvedActor = [&ActorData]() -> AActor* { if (AActor* Actor = ActorData.Actor.Get()) { return Actor; } if (USceneComponent* Component = ActorData.Component.Get()) { return Component->GetTypedOuter<AActor>(); } return nullptr; };
291     Если (AActor* Actor = GetResolvedActor())
293       Объявляет — FTransform& Transform = ActorAndTransforms.WorldTransforms->Transforms[Index];
294       Объявляет — FTransform& ParentTransform = ActorAndTransforms.ParentTransforms->Transforms[Index];
296       Объявляет — const bool bUpdateAnimation = ShouldUpdateAnimation(Actor);
297       Вызывает GetActorWorldTransform(ActorData, Transform, ParentTransform, bUpdateAnimation, DeltaTime)
298       Вызывает CachedActors.Add(Actor)
302   Перебор — for (TPair<UControlRig*, FControlRigAndWorldTransforms>& CR : ControlRigs)
304     Если (UControlRig* ControlRig = CR.Value.ControlRig.Get())
306       Объявляет — const TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding();
307       Объявляет — USceneComponent* Component = ObjectBinding ? Cast<USceneComponent>(ObjectBinding->GetBoundObject()) : nullptr;
308       Если (AActor* Actor = Component ? Component->GetTypedOuter< AActor >() : nullptr)
310         Объявляет — bool bUpdateAnimation = ShouldUpdateAnimation(Actor);
312         Объявляет — FControlRigWorldTransformProvider Provider(Actor, Component, ControlRig, DeltaTime);
313         Перебор — for (TPair<FName, TSharedPtr<FArrayOfTransforms>>& Pair : CR.Value.ControlAndWorldTransforms)
315           Объявляет — const FName ControlName = Pair.Key;
316           Объявляет — FTransform& Transform = Pair.Value->Transforms[Index];
317           Записывает в Transform значение Provider.GetTransform(ControlName, bUpdateAnimation)
318           Записывает в bUpdateAnimation значение false
321         Объявляет — FTransform& ParentTransform = CR.Value.ParentTransforms->Transforms[Index];
322         Записывает в ParentTransform значение Provider.GetComponentTransform(bUpdateAnimation)
324         Вызывает CachedActors.Add(Actor)
329 Возвращает true
```

<a id="sym-52008"></a>

## UE::AIE::FEvalHelpers::CalculateWorldTransforms::__anon31b2f01e0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 240 · function

```
UE::AIE::FEvalHelpers::CalculateWorldTransforms::__anon31b2f01e0102(AActor* Actor)
```

Лямбда AST · строки 240–251

```
239 Захват лямбды — [&CachedActors]
241 Объявляет — AActor* Parent = Actor;
242 Цикл с условием — while (Parent)
244   Если (CachedActors.Contains(Parent))
246     Возвращает false
248   Записывает в Parent значение Parent->GetAttachParentActor()
250 Возвращает true
```

<a id="sym-52009"></a>

## UE::AIE::FEvalHelpers::CalculateWorldTransforms::__anon31b2f01e0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 279 · function

```
AActor * UE::AIE::FEvalHelpers::CalculateWorldTransforms::__anon31b2f01e0202()
```

Лямбда AST · строки 279–289

```
278 Захват лямбды — [&ActorData]
280 Если (AActor* Actor = ActorData.Actor.Get())
282   Возвращает Actor
284 Если (USceneComponent* Component = ActorData.Component.Get())
286   Возвращает Component->GetTypedOuter<AActor>()
288 Возвращает nullptr
```

<a id="sym-52010"></a>

## UE::AIE::GetThisControlRigComponentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 332 · function

```
FTransform UE::AIE::GetThisControlRigComponentTransform(UControlRig * ControlRig)
```

AST · строки 332–344

```
334 Объявляет — FTransform Transform = FTransform::Identity;
335 Объявляет — TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding();
336 Если (ObjectBinding.IsValid())
338   Если (USceneComponent* BoundSceneComponent = Cast<USceneComponent>(ObjectBinding->GetBoundObject()))
340     Возвращает BoundSceneComponent->GetComponentTransform()
343 Возвращает Transform
```

<a id="sym-52011"></a>

## UE::AIE::FSetTransformHelpers::SetConstrainedTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 346 · function

```
bool UE::AIE::FSetTransformHelpers::SetConstrainedTransform(FTransform LocalTransform,UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & InContext)
```

AST · строки 346–395

```
348 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(ControlRig->GetWorld());
349 Объявляет — const uint32 ControlHash = UTransformableControlHandle::ComputeHash(ControlRig, ControlElement->GetFName());
350 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> > Constraints = Controller.GetParentConstraints(ControlHash, true);
351 Если (Constraints.IsEmpty())
353   Возвращает false
355 Объявляет — const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(Constraints);
356 Объявляет — const bool bNeedsConstraintPostProcess = Constraints.IsValidIndex(LastActiveIndex);
358 Если (!bNeedsConstraintPostProcess)
360   Возвращает false
362 Объявляет — static constexpr bool bNotify = true, bFixEuler = true, bUndo = true;
363 Объявляет — FRigControlModifiedContext Context = InContext;
364 Записывает в Context.EventName значение FRigUnit_BeginExecution::EventName
365 Записывает в Context.bConstraintUpdate значение true
366 Записывает в Context.SetKey значение EControlRigSetKey::Never
371 Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
372 Вызывает ControlRig->SetControlLocalTransform( ControlElement->GetKey().Name, LocalTransform, bNotify, Context, bUndo, bFixEuler)
375 Объявляет — FTransform GlobalTransform = ControlRig->GetControlGlobalTransform(ControlElement->GetKey().Name);
378 Объявляет — FTransform ToWorldTransform = GetThisControlRigComponentTransform(ControlRig);
379 Объявляет — const FTransform WorldTransform = GlobalTransform * ToWorldTransform;
381 Объявляет — const TOptional<FTransform> RelativeTransform = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(Constraints, LocalTransform, WorldTransform);
383 Если (RelativeTransform)
385   Записывает в LocalTransform значение *RelativeTransform
388 Записывает в Context.bConstraintUpdate значение false
389 Записывает в Context.SetKey значение InContext.SetKey
390 Вызывает ControlRig->SetControlLocalTransform(ControlElement->GetKey().Name, LocalTransform, bNotify, Context, bUndo, bFixEuler)
391 Вызывает ControlRig->Evaluate_AnyThread()
392 Вызывает Controller.EvaluateAllConstraints()
394 Возвращает true
```

<a id="sym-52012"></a>

## UE::AIE::FSetTransformHelpers::SetControlTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 398 · function

```
void UE::AIE::FSetTransformHelpers::SetControlTransform(const FEulerTransform & InLocalEulerTransform,UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

AST · строки 398–414

```
400 Если (ControlElement && ControlRig)
402   Объявляет — FVector TLocation = InLocalEulerTransform.GetLocation();
403   Объявляет — FRotator TRotation = InLocalEulerTransform.Rotation;
404   Объявляет — FVector TScale = InLocalEulerTransform.Scale;
405   Объявляет — FTransform LocalTransform(TRotation, TLocation, TScale);
406   Если (SetConstrainedTransform(LocalTransform, ControlRig, ControlElement, Context))
408     Завершает вызов без значения
411   Вызывает ControlRig->SetControlLocalTransform(ControlElement->GetKey().Name, LocalTransform, true, Context, false /*undo*/, true/* bFixEulerFlips*/)
412   Вызывает ControlRig->Evaluate_AnyThread()
```

<a id="sym-52013"></a>

## UE::AIE::FSetTransformHelpers::SetControlGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 416 · function

```
void UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(const FTransform & GlobalTransform,UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

AST · строки 416–427

```
418 Если (ControlElement && ControlRig)
420   Объявляет — FTransform LocalGlobal = GlobalTransform;
421   Объявляет — constexpr ERigTransformType::Type TransformType = ERigTransformType::CurrentGlobal;
422   Объявляет — FRigControlValue RigValue = ControlRig->GetControlValueFromGlobalTransform(ControlElement->GetKey().Name, LocalGlobal, TransformType);
423   Записывает в LocalGlobal значение RigValue.GetAsTransform(ControlElement->Settings.ControlType, ControlElement->Settings.PrimaryAxis)
424   Объявляет — FEulerTransform EulerTransform(LocalGlobal);
425   Вызывает UE::AIE::FSetTransformHelpers::SetControlTransform(EulerTransform, ControlRig, ControlElement, Context)
```

<a id="sym-52014"></a>

## UE::AIE::FSetTransformHelpers::SetActorTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 430 · function

```
bool UE::AIE::FSetTransformHelpers::SetActorTransform(ISequencer * Sequencer,USceneComponent * SceneComponent,UMovieScene3DTransformSection * TransformSection,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & WorldTransformsToSnapTo,const TArray<FTransform> & ParentWorldTransforms)
```

AST · строки 430–520

```
434 Если (!Sequencer || !Sequencer->GetFocusedMovieSceneSequence())
436   Возвращает false
438 Если (!TransformSection)
440   Возвращает false
442 Если (!SceneComponent)
444   Возвращает false
447 Объявляет — AActor* Actor = SceneComponent->GetTypedOuter<AActor>();
449 Вызывает TransformSection->Modify()
451 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped().Inverse();
452 Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
455 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(Actor->GetWorld());
456 Объявляет — TArrayView<FMovieSceneDoubleChannel*> Channels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
457 Объявляет — const bool bhasContraint = TransformSection->GetConstraintsChannels().Num() > 0;
458 Объявляет — FControlRigEditMode::FTurnOffPosePoseUpdate TurnOff;
460 Цикл — for (int32 Index = 0; Index < Frames.Num(); ++Index)
462   Объявляет — const FFrameNumber& Frame = Frames[Index];
463   Объявляет — FTransform ParentTransform = ParentWorldTransforms.Num() > 0 ? ParentWorldTransforms[Index] : FTransform::Identity;
464   Объявляет — FTransform WorldTransform = WorldTransformsToSnapTo[Index];
465   Объявляет — FTransform LocalTransform = WorldTransform.GetRelativeTransform(ParentTransform);
468   Объявляет — FFrameTime GlobalTime(Frame);
469   Объявляет — const FFrameNumber GlobalFrame = GlobalTime.GetFrame();
479   Если (bhasContraint)
481     Объявляет — FMovieSceneContext Context = FMovieSceneContext(FMovieSceneEvaluationRange(GlobalTime, TickResolution), Sequencer->GetPlaybackStatus()).SetHasJumped(true);
482     Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
483     Вызывает Controller.EvaluateAllConstraints()
487     Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> > Constraints;
488     Вызывает UE::TransformConstraintUtil::GetParentConstraints(SceneComponent->GetWorld(), Actor, Constraints)
490     Объявляет — const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(Constraints);
491     Если (Constraints.IsValidIndex(LastActiveIndex))
494       Объявляет — const TOptional<FTransform> RelativeTransform = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(Constraints, LocalTransform, WorldTransform);
495       Если (RelativeTransform)
497         Записывает в LocalTransform значение *RelativeTransform
503   Объявляет — FVector Location = LocalTransform.GetLocation();
504   Объявляет — FRotator Rotation = LocalTransform.GetRotation().Rotator();
506   Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channels[0]->GetData();
507   Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, GlobalFrame, Location.X)
508   Записывает в ChannelData значение Channels[1]->GetData()
509   Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, GlobalFrame, Location.Y)
510   Записывает в ChannelData значение Channels[2]->GetData()
511   Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, GlobalFrame, Location.Z)
514 Вызывает Channels[0]->AutoSetTangents()
515 Вызывает Channels[1]->AutoSetTangents()
516 Вызывает Channels[2]->AutoSetTangents()
518 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
519 Возвращает true
```

<a id="sym-52015"></a>

## UE::AIE::FSequencerTransformDependencies::GetBindingFromTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 522 · function

```
FMovieSceneBinding UE::AIE::FSequencerTransformDependencies::GetBindingFromTrack(UMovieScene * InMovieScene,UMovieSceneTrack * Track)
```

AST · строки 522–537

```
524 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)InMovieScene)->GetBindings();
525 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
527   Перебор — for (UMovieSceneTrack* PossibleTrack : Binding.GetTracks())
529     Если (PossibleTrack == Track)
531       Возвращает Binding
535 Объявляет — FMovieSceneBinding EmptyBinding;
536 Возвращает EmptyBinding
```

<a id="sym-52016"></a>

## UE::AIE::FSequencerTransformDependencies::GetTransformAffectingTracks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 539 · function

```
TArray<UMovieSceneTrack * > UE::AIE::FSequencerTransformDependencies::GetTransformAffectingTracks(UMovieScene * InMovieScene,const FMovieSceneBinding & Binding)
```

AST · строки 539–558

```
541 Объявляет — TArray<UMovieSceneTrack*> TransformTracks;
542 Перебор — for (UMovieSceneTrack* PossibleTrack : Binding.GetTracks())
544   Если (PossibleTrack)
546     Если (PossibleTrack->GetClass() == UMovieScene3DTransformTrack::StaticClass() || PossibleTrack->GetClass() == UMovieSceneControlRigParameterTrack::StaticClass() || PossibleTrack->GetClass() == UMovieScene3DAttachTrack::StaticClass() || PossibleTrack->GetClass() == UMovieScene3DPathTrack::StaticClass() || PossibleTrack->GetClass() == UMovieSceneSkeletalAnimationTrack::StaticClass() )
553       Вызывает TransformTracks.Add(PossibleTrack)
557 Возвращает TransformTracks
```

<a id="sym-52017"></a>

## UE::AIE::FSequencerTransformDependencies::CalculateDependencies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 560 · function

```
void UE::AIE::FSequencerTransformDependencies::CalculateDependencies(ISequencer * InSequencer,AActor * InActor,TArray<UMovieSceneTrack * > & InTracks)
```

AST · строки 560–631

```
562 Вызывает Tracks.Reset()
563 Вызывает SequencerActors.Reset()
564 Вызывает NonSequencerActors.Reset()
565 Если (InSequencer == nullptr)
567   Завершает вызов без значения
569 Объявляет — UMovieSceneSequence* Sequence = InSequencer->GetFocusedMovieSceneSequence();
570 Если (Sequence == nullptr || Sequence->GetMovieScene() == nullptr)
572   Завершает вызов без значения
575 Объявляет — TArray<const UObject*> Parents;
576 Вызывает MovieSceneToolHelpers::GetParents(Parents, InActor)
578 Перебор — for (const UObject* Parent : Parents)
581   Если (Parent != InActor)
583     Объявляет — UObject* NonConstObj = const_cast<UObject*>(Parent);
584     Объявляет — FGuid Binding = Sequence->FindBindingFromObject(NonConstObj, InSequencer->GetSharedPlaybackState());
585     Если (Binding.IsValid() == false)
587       Если (AActor* Actor = Cast<AActor>(NonConstObj))
589         Вызывает NonSequencerActors.Add(Actor)
591       Иначе
591         Если (AActor* OuterActor = NonConstObj->GetTypedOuter<AActor>())
593           Вызывает NonSequencerActors.Add(OuterActor)
596     Иначе
598       Если (AActor* Actor = Cast<AActor>(NonConstObj))
600         Вызывает SequencerActors.Add(Actor, Binding)
602       Иначе
602         Если (AActor* OuterActor = NonConstObj->GetTypedOuter<AActor>())
604           Вызывает SequencerActors.Add(OuterActor, Binding)
610 Перебор — for (UMovieSceneTrack* Track : InTracks)
612   Вызывает AddTrack(InSequencer, Track)
615 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
617 Перебор — for (TPair<AActor*,FGuid>& Pair : SequencerActors)
619   Если (FMovieSceneBinding* Binding = MovieScene->FindBinding(Pair.Value))
621     Объявляет — TArray<UMovieSceneTrack*> TransformTracks = GetTransformAffectingTracks(MovieScene, *Binding);
622     Перебор — for (UMovieSceneTrack* PossibleTrack : TransformTracks)
624       Если (Tracks.Contains(PossibleTrack) == false)
626         Вызывает AddTrack(InSequencer, PossibleTrack)
```

<a id="sym-52018"></a>

## UE::AIE::FSequencerTransformDependencies::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 633 · function

```
void UE::AIE::FSequencerTransformDependencies::CopyFrom(const FSequencerTransformDependencies & Other)
```

AST · строки 633–638

```
635 Записывает в SequencerActors значение Other.SequencerActors
636 Записывает в NonSequencerActors значение Other.NonSequencerActors
637 Записывает в Tracks значение Other.Tracks
```

<a id="sym-52019"></a>

## UE::AIE::FSequencerTransformDependencies::Compare

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 641 · function

```
bool UE::AIE::FSequencerTransformDependencies::Compare(FSequencerTransformDependencies & Other) const
```

AST · строки 641–695

```
643 Если (SequencerActors.Num() != Other.SequencerActors.Num())
645   Возвращает false
647 Иначе
649   Перебор — for (TPair<AActor*, FGuid>& Pair : Other.SequencerActors)
651     Если (SequencerActors.Contains(Pair.Key) == false)
653       Возвращает false
657 Если (NonSequencerActors.Num() != Other.NonSequencerActors.Num())
659   Возвращает false
661 Иначе
663   Перебор — for (AActor* Actor : Other.NonSequencerActors)
665     Если (NonSequencerActors.Contains(Actor) == false)
667       Возвращает false
671 Если (Tracks.Num() != Other.Tracks.Num())
673   Возвращает false
675 Иначе
677   Перебор — for (TPair<TWeakObjectPtr<UMovieSceneTrack>,FGuid>& Pair : Other.Tracks)
679     Объявляет — const FGuid* Guid = Tracks.Find(Pair.Key);
680     Если (Guid == nullptr)
682       Возвращает false
684     Иначе
686       Если (*Guid != Pair.Value)
688         Возвращает false
694 Возвращает true
```

<a id="sym-52020"></a>

## UE::AIE::FSequencerTransformDependencies::CalculateTrackDependents

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 698 · function

```
void UE::AIE::FSequencerTransformDependencies::CalculateTrackDependents(ISequencer * InSequencer,UMovieSceneTrack * InTrack)
```

AST · строки 698–750

```
700 Объявляет — UMovieScene* MovieScene = InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
701 Если (UMovieScene3DConstraintTrack* ConstraintTrack = Cast<UMovieScene3DConstraintTrack>(InTrack))
703   Перебор — for (UMovieSceneSection* ConstraintSection : ConstraintTrack->GetAllSections())
705     Объявляет — FMovieSceneObjectBindingID ConstraintBindingID = (Cast<UMovieScene3DConstraintSection>(ConstraintSection))->GetConstraintBindingID();
706     Если (FMovieSceneBinding* Binding = MovieScene->FindBinding(ConstraintBindingID.GetGuid()))
708       Объявляет — TArray<UMovieSceneTrack*> TransformTracks = GetTransformAffectingTracks(MovieScene,*Binding);
709       Перебор — for (UMovieSceneTrack* PossibleTrack : TransformTracks)
711         Вызывает AddTrack(InSequencer, PossibleTrack)
717 Перебор — for (UMovieSceneSection* Section : InTrack->GetAllSections())
719   Если (IMovieSceneConstrainedSection* ConstrainedSection = Cast<IMovieSceneConstrainedSection>(Section))
721     Перебор — for (FConstraintAndActiveChannel& ConstraintChannel : ConstrainedSection->GetConstraintsChannels())
723       Если (UTickableTransformConstraint* TransformConstraint = Cast< UTickableTransformConstraint>(ConstraintChannel.GetConstraint()))
725         Объявляет — const FConstraintChannelInterfaceRegistry& InterfaceRegistry = FConstraintChannelInterfaceRegistry::Get();
726         Объявляет — ITransformConstraintChannelInterface* ParentInterface = InterfaceRegistry.FindConstraintChannelInterface(TransformConstraint->ParentTRSHandle->GetClass());
727         Если (ParentInterface)
729           Если (UMovieSceneSection* ParentSection = ParentInterface->GetHandleSection(TransformConstraint->ParentTRSHandle, InSequencer->AsShared()))
731             Если (UMovieSceneTrack* ParentTrack = ParentSection->GetTypedOuter<UMovieSceneTrack>())
733               Вызывает AddTrack(InSequencer, ParentTrack)
734               Объявляет — FMovieSceneBinding Binding = GetBindingFromTrack(MovieScene, ParentTrack);
735               Если (Binding.GetObjectGuid().IsValid())
737                 Объявляет — TArray<UMovieSceneTrack*> TransformTracks = GetTransformAffectingTracks(MovieScene, Binding);
738                 Перебор — for (UMovieSceneTrack* PossibleTrack : TransformTracks)
740                   Вызывает AddTrack(InSequencer, PossibleTrack)
```

<a id="sym-52021"></a>

## UE::AIE::FSequencerTransformDependencies::AddTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 751 · function

```
void UE::AIE::FSequencerTransformDependencies::AddTrack(ISequencer * InSequencer,UMovieSceneTrack * InTrack)
```

AST · строки 751–758

```
753 Если (Tracks.Contains(InTrack) == false)
755   Вызывает Tracks.Add(InTrack, InTrack->GetSignature())
756   Вызывает CalculateTrackDependents(InSequencer, InTrack)
```

<a id="sym-52022"></a>

## UE::AIE::FSequencerSelected::GetSelectedOutlinerGuids

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 760 · function

```
TArray<FGuid> UE::AIE::FSequencerSelected::GetSelectedOutlinerGuids(ISequencer * SequencerPtr)
```

AST · строки 760–771

```
762 Объявляет — using namespace UE::Sequencer;
763 Объявляет — TArray<FGuid> SelectedObjects;
765 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : SequencerPtr->GetViewModel()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
767   Объявляет — FGuid Guid = ObjectBindingNode->GetObjectGuid();
768   Вызывает SelectedObjects.Add(Guid)
770 Возвращает SelectedObjects
```

<a id="sym-52023"></a>

## UE::AIE::FSequencerSelected::GetSelectedControlRigsAndBoundObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 773 · function

```
void UE::AIE::FSequencerSelected::GetSelectedControlRigsAndBoundObjects(ISequencer * SequencerPtr,TArray<FControlRigAndControlsAndTrack> & OutSelectedCRs,TArray<FObjectAndTrack> & OutBoundObjects)
```

AST · строки 773–850

```
775 Если (SequencerPtr == nullptr || SequencerPtr->GetViewModel() == nullptr)
777   Завершает вызов без значения
779 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
780 Если (LevelSequence == nullptr)
782   Завершает вызов без значения
785 Объявляет — using namespace UE::Sequencer;
786 Объявляет — TArray<FGuid> SelectedObjects = GetSelectedOutlinerGuids(SequencerPtr);
786 Операция — ;
788 Объявляет — const UMovieScene* MovieScene = LevelSequence->GetMovieScene();
789 Если (MovieScene)
791   Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
792   Перебор — for (const FMovieSceneBinding& Binding : Bindings)
794     Объявляет — bool bHaveControlRig = false;
795     Объявляет — TArray<UMovieSceneTrack*> CRTracks = MovieScene->FindTracks(UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None);
796     Перебор — for (UMovieSceneTrack* AnyOleTrack : CRTracks)
798       Если (UMovieSceneControlRigParameterTrack* Track = Cast<UMovieSceneControlRigParameterTrack>(AnyOleTrack))
800         Если (UControlRig* ControlRig = Track->GetControlRig())
802           Объявляет — FControlRigAndControlsAndTrack CRControls;
803           Записывает в CRControls.ControlRig значение ControlRig
804           Записывает в CRControls.Track значение Track
805           Записывает в CRControls.Controls значение ControlRig->CurrentControlSelection()
806           Если (CRControls.Controls.Num() > 0)
808             Записывает в bHaveControlRig значение true
809             Вызывает OutSelectedCRs.Add(CRControls)
815     Если (bHaveControlRig == false && SelectedObjects.Contains(Binding.GetObjectGuid()))
817       Объявляет — TArray<UMovieSceneTrack*> Tracks = MovieScene->FindTracks(UMovieScenePropertyTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None);
818       Если (Tracks.Num() < 1)
820         Переходит к следующей итерации — continue;
822       Объявляет — const FMovieSceneSequenceID& SequenceID = SequencerPtr->GetEvaluationState()->FindSequenceId(LevelSequence);
824       Перебор — for (UMovieSceneTrack* AnyOleTrack : Tracks)
826         Если (UMovieScenePropertyTrack* Track = Cast<UMovieScenePropertyTrack>(AnyOleTrack))
828           Объявляет — const FMovieSceneBlendTypeField SupportedBlendTypes = Track->GetSupportedBlendTypes();
829           Если (SupportedBlendTypes.Num() == 0)
831             Переходит к следующей итерации — continue;
833           Объявляет — const TArrayView<TWeakObjectPtr<UObject>>& BoundObjects = SequencerPtr->FindBoundObjects(Binding.GetObjectGuid(), SequenceID);
834           Перебор — for (const TWeakObjectPtr<UObject> CurrentBoundObject : BoundObjects)
836             Если (UObject* BoundObject = CurrentBoundObject.Get())
838               Объявляет — FObjectAndTrack ObjectAndTrack;
839               Записывает в ObjectAndTrack.BoundObject значение BoundObject
840               Записывает в ObjectAndTrack.Track значение Track
841               Записывает в ObjectAndTrack.SequencerGuid значение Binding.GetObjectGuid()
842               Вызывает OutBoundObjects.Add(ObjectAndTrack)
```

<a id="sym-52024"></a>

## UE::AIE::FControlRigKeys::GetStartEndIndicesForControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 853 · function

```
bool UE::AIE::FControlRigKeys::GetStartEndIndicesForControl(UMovieSceneControlRigParameterSection * BaseSection,const FRigControlElement * ControlElement,int & OutStartIndex,int & OutEndIndex)
```

AST · строки 853–907

```
855 Если (FChannelMapInfo* pChannelIndex = BaseSection->ControlChannelMap.Find(ControlElement->GetFName()))
857   Объявляет — const int32 ChannelIndex = pChannelIndex->ChannelIndex;
858   Выбор ветви — switch (ControlElement->Settings.ControlType)
860     Ветка ERigControlType::Bool
861     Ветка ERigControlType::Integer
862     Ветка ERigControlType::Float
863     Ветка ERigControlType::ScaleFloat
865       Записывает в OutStartIndex значение ChannelIndex
866       Записывает в OutEndIndex значение ChannelIndex
867       Выходит из ближайшего цикла или switch — break;
869     Ветка ERigControlType::Vector2D
871       Записывает в OutStartIndex значение ChannelIndex
872       Записывает в OutEndIndex значение ChannelIndex + 1
873       Выходит из ближайшего цикла или switch — break;
875     Ветка ERigControlType::Position
876     Ветка ERigControlType::Scale
877     Ветка ERigControlType::Rotator
879       Записывает в OutStartIndex значение ChannelIndex
880       Записывает в OutEndIndex значение ChannelIndex + 2
881       Выходит из ближайшего цикла или switch — break;
884     Ветка ERigControlType::Transform
885     Ветка ERigControlType::TransformNoScale
886     Ветка ERigControlType::EulerTransform
888       Если (ControlElement->Settings.ControlType == ERigControlType::TransformNoScale)
890         Записывает в OutStartIndex значение ChannelIndex
891         Записывает в OutEndIndex значение ChannelIndex + 5
894       Иначе
896         Записывает в OutStartIndex значение ChannelIndex
897         Записывает в OutEndIndex значение ChannelIndex + 8
899       Выходит из ближайшего цикла или switch — break;
901     Ветка default
902       Выходит из ближайшего цикла или switch — break;
904   Возвращает true
906 Возвращает false
```

<a id="sym-52025"></a>

## UE::AIE::FControlRigWorldTransformProvider::FControlRigWorldTransformProvider

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 909 · function

```
UE::AIE::FControlRigWorldTransformProvider::FControlRigWorldTransformProvider(AActor * InActor,USceneComponent * InComponent,UControlRig * InControlRig,float InDeltaTime)
```

AST · строки 909–917

```
911 Инициализирует — : Actor(InActor) , Component(InComponent) , ControlRig(InControlRig) , DeltaTime(InDeltaTime)
916 Вызывает ensure(IsValid())
```

<a id="sym-52026"></a>

## UE::AIE::FControlRigWorldTransformProvider::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 919 · function

```
bool UE::AIE::FControlRigWorldTransformProvider::IsValid() const
```

AST · строки 919–922

```
921 Возвращает Actor.IsValid() && Component.IsValid() && ControlRig.IsValid()
```

<a id="sym-52027"></a>

## UE::AIE::FControlRigWorldTransformProvider::GetTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 924 · function

```
FTransform UE::AIE::FControlRigWorldTransformProvider::GetTransform(const FName & InControlName,const bool bUpdateAnimation) const
```

AST · строки 924–932

```
926 Если (IsValid() && ControlRig->FindControl(InControlName))
928   Объявляет — const FTransform ComponentTransform = GetComponentTransform(bUpdateAnimation);
929   Возвращает ControlRig->GetControlGlobalTransform(InControlName) * ComponentTransform
931 Возвращает FTransform::Identity
```

<a id="sym-52028"></a>

## UE::AIE::FControlRigWorldTransformProvider::GetComponentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Tools/EvaluateSequencerTools.cpp, строка 934 · function

```
FTransform UE::AIE::FControlRigWorldTransformProvider::GetComponentTransform(const bool bUpdateAnimation) const
```

AST · строки 934–962

```
936 Если (IsValid())
938   Если (bUpdateAnimation)
940     Объявляет — AActor* Parent = Actor.Get();
941     Цикл с условием — while (Parent)
943       Объявляет — TArray<USkeletalMeshComponent*> MeshComps;
944       Вызывает Parent->GetComponents(MeshComps, true)
946       Перебор — for (USkeletalMeshComponent* MeshComp : MeshComps)
948         Вызывает MeshComp->TickAnimation(DeltaTime, false)
949         Вызывает MeshComp->RefreshBoneTransforms()
950         Вызывает MeshComp->RefreshFollowerComponents()
951         Вызывает MeshComp->UpdateComponentToWorld()
952         Вызывает MeshComp->FinalizeBoneTransform()
955       Записывает в Parent значение Parent->GetAttachParentActor()
959   Возвращает Component->GetComponentToWorld()
961 Возвращает FTransform::Identity
```

<a id="sym-52029"></a>

## UE::ControlRig::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/BakeToControlRigHelper.h, строка 43 · prototype

```
UE::ControlRig::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FPopulateAnimSequenceDelegate,UAnimSequence *,UAnimSeqExportOption *,USkeletalMeshComponent *)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPopulateAnimSequenceDelegate,UAnimSequence *,UAnimSeqExportOption *,USkeletalMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-52030"></a>

## UE::ControlRig::InitControlRigFromAnimSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/BakeToControlRigHelper.h, строка 56 · prototype

```
UE_API FBakeToControlRigResult UE::ControlRig::InitControlRigFromAnimSequence(const TSharedPtr<ISequencer> & Sequencer,UMovieScene * MovieScene,UMovieSceneControlRigParameterTrack * Track,const FControlRigAssetStrongReference & AssetReference,UObject * BoundActor,USkeletalMeshComponent * SkelMeshComp,UAnimSequence * AnimSequence,bool bReduceKeys,const FSmartReduceParams & SmartReduceParams)
```

[Разбор связанной реализации](symbols-0045.md#sym-44889)

Комментарий исходника

```
Low-level helper: given an already-created track and a pre-populated anim sequence,
creates the control rig instance, validates it, initializes it, creates the section,
loads the animation, and optionally reduces keys.

Callers are responsible for creating/placing the track, managing edit mode,
binding delegates, disabling source tracks, and notifying sequencer.
```

<a id="sym-52031"></a>

## UE::ControlRig::BuildBakeToControlRigMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/BakeToControlRigHelper.h, строка 79 · prototype

```
UE_API void UE::ControlRig::BuildBakeToControlRigMenu(FMenuBuilder & MenuBuilder,USkeleton * Skeleton,bool & bFilterAssetBySkeleton,const FPopulateAnimSequenceDelegate & PopulateDelegate,const TSharedPtr<ISequencer> & Sequencer,FGuid ObjectBinding,UObject * BoundActor,USkeletalMeshComponent * SkelMeshComp,TFunction<UMovieSceneControlRigParameterTrack * (UMovieScene *)> TrackFactory,TFunction<void (const FBakeToControlRigResult &)> OnComplete=nullptr,const FText & SubmenuLabelOverride=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0045.md#sym-44891)

Комментарий исходника

```
Builds the "Filter Asset By Skeleton" toggle and "Bake To Control Rig" submenu
into the provided MenuBuilder. When the user picks a rig, the full bake flow
runs automatically: options dialog, PopulateDelegate to fill the anim sequence,
TrackFactory to create/place the track, InitControlRigFromAnimSequence, then OnComplete.

@param bFilterAssetBySkeleton  Mutable reference — caller owns the bool (persists across menu opens).
@param PopulateDelegate        Fills the temp anim sequence (caller-specific).
@param TrackFactory            Creates and returns the CR track (standalone AddTrack or mixer AddChildTrack).
@param OnComplete              Called after successful bake for caller-specific post-processing
                               (edit mode, BindControlRig, muting source tracks, etc.).
```

<a id="sym-52032"></a>

## UE::ControlRig::HandleBakeToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/BakeToControlRigHelper.h, строка 97 · prototype

```
UE_API FBakeToControlRigResult UE::ControlRig::HandleBakeToControlRig(const FControlRigAssetStrongReference & AssetReference,const TSharedPtr<ISequencer> & Sequencer,FGuid ObjectBinding,UObject * BoundActor,USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,const FPopulateAnimSequenceDelegate & PopulateDelegate,TFunction<UMovieSceneControlRigParameterTrack * (UMovieScene *)> TrackFactory)
```

[Разбор связанной реализации](symbols-0045.md#sym-44890)

Комментарий исходника

```
Full bake flow: shows options dialog, calls PopulateDelegate, creates track via
TrackFactory, initializes rig via InitControlRigFromAnimSequence.
Called internally by BuildBakeToControlRigMenu, but also usable directly.
```

<a id="sym-52033"></a>

## FControlConstraintChannelInterface::~FControlConstraintChannelInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 26 · prototype

```
FControlConstraintChannelInterface::~FControlConstraintChannelInterface()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52034"></a>

## FControlConstraintChannelInterface::GetHandleSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 30 · prototype

```
UMovieSceneSection * FControlConstraintChannelInterface::GetHandleSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0051.md#sym-50707)

<a id="sym-52035"></a>

## FControlConstraintChannelInterface::GetHandleConstraintSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 31 · prototype

```
UMovieSceneSection * FControlConstraintChannelInterface::GetHandleConstraintSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0051.md#sym-50708)

<a id="sym-52036"></a>

## FControlConstraintChannelInterface::GetHandleWorld

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 34 · prototype

```
UWorld * FControlConstraintChannelInterface::GetHandleWorld(UTransformableHandle * InHandle)
```

[Разбор связанной реализации](symbols-0051.md#sym-50709)

Комментарий исходника

```
Get the world from the ControlRig.
```

<a id="sym-52037"></a>

## FControlConstraintChannelInterface::SmartConstraintKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 37 · prototype

```
bool FControlConstraintChannelInterface::SmartConstraintKey(UTickableTransformConstraint * InConstraint,const TOptional<bool> & InOptActive,const TRange<FFrameNumber> & InTimeRange,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0051.md#sym-50710)

Комментарий исходника

```
Add an active/inactive key to the constraint channel if needed and does the transform compensation on the control's transform channels.
```

<a id="sym-52038"></a>

## FControlConstraintChannelInterface::AddHandleTransformKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 42 · prototype

```
void FControlConstraintChannelInterface::AddHandleTransformKeys(const TSharedPtr<ISequencer> & InSequencer,const UTransformableHandle * InHandle,const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InLocalTransforms,const EMovieSceneTransformChannel & InChannels)
```

[Разбор связанной реализации](symbols-0051.md#sym-50711)

Комментарий исходника

```
Add keys on the controls's transform channels.
```

<a id="sym-52039"></a>

## FControlConstraintChannelInterface::UnregisterTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 50 · prototype

```
void FControlConstraintChannelInterface::UnregisterTrack(UMovieSceneTrack * InTrack,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0051.md#sym-50714)

<a id="sym-52040"></a>

## FControlConstraintChannelInterface::GetControlSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlConstraintChannelInterface.h, строка 53 · prototype

```
UMovieSceneControlRigParameterSection * FControlConstraintChannelInterface::GetControlSection(const UTransformableControlHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer,const bool bIsConstraint)
```

[Разбор связанной реализации](symbols-0051.md#sym-50712)

<a id="sym-52041"></a>

## UControlRigAssetFactory::UControlRigAssetFactory

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigAssetFactory.h, строка 23 · prototype

```
UE_API UControlRigAssetFactory::UControlRigAssetFactory()
```

[Разбор связанной реализации](symbols-0045.md#sym-44970)

<a id="sym-52042"></a>

## UControlRigAssetFactory::ConfigureProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigAssetFactory.h, строка 34 · prototype

```
UE_API bool UControlRigAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0045.md#sym-44971)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-52043"></a>

## UControlRigAssetFactory::FactoryCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigAssetFactory.h, строка 35 · prototype

```
UE_API UObject * UControlRigAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0045.md#sym-44972)

<a id="sym-52044"></a>

## UControlRigAssetFactory::FactoryCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigAssetFactory.h, строка 36 · prototype

```
UE_API UObject * UControlRigAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0045.md#sym-44973)

<a id="sym-52045"></a>

## UControlRigAssetFactory::CanCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigAssetFactory.h, строка 37 · prototype

```
bool UControlRigAssetFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44974)

<a id="sym-52046"></a>

## UControlRigAssetFactory::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigAssetFactory.h, строка 45 · prototype

```
UE_API UControlRigRuntimeAsset * UControlRigAssetFactory::CreateNewControlRigAsset(const FString & InDesiredPackagePath,const bool bModularRig=false)
```

[Разбор связанной реализации](symbols-0045.md#sym-44975)

Комментарий исходника

```
Create a new control rig asset within the contents space of the project.
@param InDesiredPackagePath The package path to use for the control rig asset
@param bModularRig If true the rig will be created as a modular rig
```

<a id="sym-52047"></a>

## UControlRigAssetFactory::CreateControlRigFromSkeletalMeshOrSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigAssetFactory.h, строка 54 · prototype

```
UE_API UControlRigRuntimeAsset * UControlRigAssetFactory::CreateControlRigFromSkeletalMeshOrSkeleton(UObject * InSelectedObject,const bool bModularRig=false)
```

[Разбор связанной реализации](symbols-0045.md#sym-44976)

Комментарий исходника

```
Create a new control rig asset within the contents space of the project
based on a skeletal mesh or skeleton object.
@param InSelectedObject The SkeletalMesh / Skeleton object to base the control rig asset on
@param bModularRig If true the rig will be created as a modular rig
```

<a id="sym-52048"></a>

## UControlRigBlueprintEditorLibrary::CastToControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 33 · prototype

```
UE_API void UControlRigBlueprintEditorLibrary::CastToControlRigBlueprint(UObject * Object,ECastToControlRigBlueprintCases & Branches,UControlRigBlueprint * & AsControlRigBlueprint)
```

[Разбор связанной реализации](symbols-0046.md#sym-45028)

<a id="sym-52049"></a>

## UControlRigBlueprintEditorLibrary::SetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 39 · prototype

```
UE_API void UControlRigBlueprintEditorLibrary::SetPreviewMesh(UControlRigBlueprint * InRigBlueprint,USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45029)

<a id="sym-52050"></a>

## UControlRigBlueprintEditorLibrary::GetPreviewMesh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 42 · prototype

```
UE_API USkeletalMesh * UControlRigBlueprintEditorLibrary::GetPreviewMesh(UControlRigBlueprint * InRigBlueprint)
```

[Разбор связанной реализации](symbols-0046.md#sym-45030)

<a id="sym-52051"></a>

## UControlRigBlueprintEditorLibrary::RequestControlRigInit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 45 · prototype

```
UE_API void UControlRigBlueprintEditorLibrary::RequestControlRigInit(UControlRigBlueprint * InRigBlueprint)
```

[Разбор связанной реализации](symbols-0046.md#sym-45031)

<a id="sym-52052"></a>

## UControlRigBlueprintEditorLibrary::GetCurrentlyOpenRigBlueprints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 48 · prototype

```
UE_API TArray<UControlRigBlueprint * > UControlRigBlueprintEditorLibrary::GetCurrentlyOpenRigBlueprints()
```

[Разбор связанной реализации](symbols-0046.md#sym-45032)

<a id="sym-52053"></a>

## UControlRigBlueprintEditorLibrary::GetAvailableRigUnits

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 51 · prototype

```
UE_API TArray<UStruct * > UControlRigBlueprintEditorLibrary::GetAvailableRigUnits()
```

[Разбор связанной реализации](symbols-0046.md#sym-45033)

<a id="sym-52054"></a>

## UControlRigBlueprintEditorLibrary::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 54 · prototype

```
UE_API URigHierarchy * UControlRigBlueprintEditorLibrary::GetHierarchy(UControlRigBlueprint * InRigBlueprint)
```

[Разбор связанной реализации](symbols-0046.md#sym-45034)

<a id="sym-52055"></a>

## UControlRigBlueprintEditorLibrary::GetHierarchyController

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 57 · prototype

```
UE_API URigHierarchyController * UControlRigBlueprintEditorLibrary::GetHierarchyController(UControlRigBlueprint * InRigBlueprint)
```

[Разбор связанной реализации](symbols-0046.md#sym-45035)

<a id="sym-52056"></a>

## UControlRigBlueprintEditorLibrary::SetupAllEditorMenus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 60 · prototype

```
UE_API void UControlRigBlueprintEditorLibrary::SetupAllEditorMenus()
```

[Разбор связанной реализации](symbols-0046.md#sym-45036)

<a id="sym-52057"></a>

## UControlRigBlueprintEditorLibrary::GetAvailableRigModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 63 · prototype

```
UE_API TArray<FRigModuleDescription> UControlRigBlueprintEditorLibrary::GetAvailableRigModules()
```

[Разбор связанной реализации](symbols-0046.md#sym-45037)

<a id="sym-52058"></a>

## UControlRigBlueprintEditorLibrary::CreateControlRigAssetFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintEditorLibrary.h, строка 66 · prototype

```
UE_API UControlRigRuntimeAsset * UControlRigBlueprintEditorLibrary::CreateControlRigAssetFromBlueprint(UControlRigBlueprint * InRigBlueprint)
```

[Разбор связанной реализации](symbols-0046.md#sym-45038)

<a id="sym-52059"></a>

## UControlRigBlueprintFactory::UControlRigBlueprintFactory

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintFactory.h, строка 22 · prototype

```
UE_API UControlRigBlueprintFactory::UControlRigBlueprintFactory()
```

[Разбор связанной реализации](symbols-0046.md#sym-45058)

<a id="sym-52060"></a>

## UControlRigBlueprintFactory::ConfigureProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintFactory.h, строка 33 · prototype

```
UE_API bool UControlRigBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0046.md#sym-45059)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-52061"></a>

## UControlRigBlueprintFactory::FactoryCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintFactory.h, строка 34 · prototype

```
UE_API UObject * UControlRigBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0046.md#sym-45060)

<a id="sym-52062"></a>

## UControlRigBlueprintFactory::FactoryCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintFactory.h, строка 35 · prototype

```
UE_API UObject * UControlRigBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0046.md#sym-45061)

<a id="sym-52063"></a>

## UControlRigBlueprintFactory::CanCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintFactory.h, строка 36 · prototype

```
UE_API bool UControlRigBlueprintFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0046.md#sym-45062)

<a id="sym-52064"></a>

## UControlRigBlueprintFactory::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintFactory.h, строка 44 · prototype

```
UE_API UControlRigBlueprint * UControlRigBlueprintFactory::CreateNewControlRigAsset(const FString & InDesiredPackagePath,const bool bModularRig=false)
```

[Разбор связанной реализации](symbols-0046.md#sym-45063)

Комментарий исходника

```
Create a new control rig asset within the contents space of the project.
@param InDesiredPackagePath The package path to use for the control rig asset
@param bModularRig If true the rig will be created as a modular rig
```

<a id="sym-52065"></a>

## UControlRigBlueprintFactory::CreateControlRigFromSkeletalMeshOrSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigBlueprintFactory.h, строка 53 · prototype

```
UE_API UControlRigBlueprint * UControlRigBlueprintFactory::CreateControlRigFromSkeletalMeshOrSkeleton(UObject * InSelectedObject,const bool bModularRig=false)
```

[Разбор связанной реализации](symbols-0046.md#sym-45064)

Комментарий исходника

```
Create a new control rig asset within the contents space of the project
based on a skeletal mesh or skeleton object.
@param InSelectedObject The SkeletalMesh / Skeleton object to base the control rig asset on
@param bModularRig If true the rig will be created as a modular rig
```

<a id="sym-52066"></a>

## FControlRigSequencerBindingProxy::FControlRigSequencerBindingProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 44 · function

```
FControlRigSequencerBindingProxy::FControlRigSequencerBindingProxy()
```

AST · строки 44–47

```
45 Инициализирует — : ControlRig(nullptr) , Track(nullptr)
47 Пустое тело функции.
```

<a id="sym-52067"></a>

## FControlRigSequencerBindingProxy::FControlRigSequencerBindingProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 49 · function

```
FControlRigSequencerBindingProxy::FControlRigSequencerBindingProxy(const FMovieSceneBindingProxy & InProxy,UControlRig * InControlRig,UMovieSceneControlRigParameterTrack * InTrack)
```

AST · строки 49–53

```
50 Инициализирует — : Proxy(InProxy) , ControlRig(InControlRig) , Track(InTrack)
53 Пустое тело функции.
```

<a id="sym-52068"></a>

## UControlRigSequencerEditorLibrary::GetVisibleControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 135 · prototype

```
UE_API TArray<UControlRig * > UControlRigSequencerEditorLibrary::GetVisibleControlRigs()
```

[Разбор связанной реализации](symbols-0046.md#sym-45818)

Комментарий исходника

```
Get all of the visible control rigs in the level
@return returns list of visible Control Rigs
```

<a id="sym-52069"></a>

## UControlRigSequencerEditorLibrary::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 143 · prototype

```
UE_API TArray<FControlRigSequencerBindingProxy> UControlRigSequencerEditorLibrary::GetControlRigs(ULevelSequence * LevelSequence)
```

[Разбор связанной реализации](symbols-0046.md#sym-45819)

Комментарий исходника

```
Get all of the control rigs and their bindings in the level sequence
@param LevelSequence The movie scene sequence to look for Control Rigs
@return returns list of Control Rigs in the level sequence.
```

<a id="sym-52070"></a>

## UControlRigSequencerEditorLibrary::FindOrCreateControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 154 · prototype

```
UE_API UMovieSceneTrack * UControlRigSequencerEditorLibrary::FindOrCreateControlRigTrack(UWorld * World,ULevelSequence * LevelSequence,const UClass * ControlRigClass,const FMovieSceneBindingProxy & InBinding,bool bIsLayeredControlRig=false)
```

[Разбор связанной реализации](symbols-0046.md#sym-45824)

Комментарий исходника

```
Find or create a Control Rig track of a specific class based upon the binding
@param World The world used to spawn into temporarily if binding is a spawnable
@param LevelSequence The LevelSequence to find or create
@param ControlRigClass The class of the Control Rig
@param InBinding The binding (actor or component binding) to find or create the Control Rig track
@return returns Return the found or created track
```

<a id="sym-52071"></a>

## UControlRigSequencerEditorLibrary::FindOrCreateControlRigComponentTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 164 · prototype

```
UE_API TArray<UMovieSceneTrack * > UControlRigSequencerEditorLibrary::FindOrCreateControlRigComponentTrack(UWorld * World,ULevelSequence * LevelSequence,const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0046.md#sym-45825)

Комментарий исходника

```
Find or create a Control Rig Component
@param World The world used to spawn into temporarily if binding is a spawnable
@param LevelSequence The LevelSequence to find or create
@param InBinding The binding (actor or component binding) to find or create the Control Rig tracks
@return returns Find array of component Control Rigs that were found or created
```

<a id="sym-52072"></a>

## UControlRigSequencerEditorLibrary::ExportAnimSequenceFromSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 178 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::ExportAnimSequenceFromSequencer(UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOption,const FMovieSceneBindingProxy & Binding,bool bCreateLink)
```

[Разбор связанной реализации](symbols-0046.md#sym-45852)

Комментарий исходника

```
Export Passed in Binding as an Anim Sequence, using open Level Sequence in Sequencer. Use this instead of
USequencerToolsFunctionLibrary::ExportAnimSequence when you may be exporting an anim sequence from a Spawnable that can't be created dynamically
in a closed system.

@AnimSequence The AnimSequence to save into.
@ExportOption The export options for the sequence.
@InBinding Binding to export that has a skelmesh component on it
@InAnimSequenceFilename File to create
@bCreateLink If true will create a link between the animation sequence and the level sequence
```

<a id="sym-52073"></a>

## UControlRigSequencerEditorLibrary::DeleteLinkedAnimSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 186 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::DeleteLinkedAnimSequence(const FMovieSceneBindingProxy & Binding)
```

[Разбор связанной реализации](symbols-0046.md#sym-45853)

Комментарий исходника

```
Remove the bidirectional link between the AnimSequence owned by the given binding and its LevelSequence.
@param Binding The binding whose linked AnimSequence should be unlinked
@return True if a linked AnimSequence was found and unlinked
```

<a id="sym-52074"></a>

## UControlRigSequencerEditorLibrary::DeleteLinkedAnimTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 194 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::DeleteLinkedAnimTrack(const FMovieSceneBindingProxy & Binding)
```

[Разбор связанной реализации](symbols-0046.md#sym-45854)

Комментарий исходника

```
Remove the linked animation track and its linked animation sequence for the given binding.
@param Binding The binding whose linked track and anim sequence should be removed
@return True if a linked track was found and removed
```

<a id="sym-52075"></a>

## UControlRigSequencerEditorLibrary::GetLinkedAnimTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 202 · prototype

```
UE_API UMovieSceneTrack * UControlRigSequencerEditorLibrary::GetLinkedAnimTrack(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0046.md#sym-45855)

Комментарий исходника

```
Get the linked animation track for the given binding (read-only lookup).
@param InBinding The binding to look up
@return The linked UMovieSceneTrack, or nullptr if none exists
```

<a id="sym-52076"></a>

## UControlRigSequencerEditorLibrary::GetOrCreateLinkedAnimTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 211 · prototype

```
UE_API UMovieSceneTrack * UControlRigSequencerEditorLibrary::GetOrCreateLinkedAnimTrack(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0046.md#sym-45856)

Комментарий исходника

```
Find or create the linked animation track for the given binding. Same as Configure AutoBake in the UI.
Creates the necessary track structure, linked anim sequence, and section if none exist.
@param InBinding The binding to find or create the linked track for
@return The linked UMovieSceneTrack, or nullptr on failure
```

<a id="sym-52077"></a>

## UControlRigSequencerEditorLibrary::AddAutoBake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 219 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::AddAutoBake(const TArray<FMovieSceneBindingProxy> & InBindings)
```

[Разбор связанной реализации](symbols-0046.md#sym-45857)

Комментарий исходника

```
Set up auto-bake recorders for the linked anim sequences on the given bindings.
Equivalent to the "Add AutoBake" context-menu entry in the Sequencer UI.
@param InBindings The bindings to configure for auto-baking
```

<a id="sym-52078"></a>

## UControlRigSequencerEditorLibrary::IsolateLinkedAnimTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 230 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::IsolateLinkedAnimTrack(const FMovieSceneBindingProxy & InBinding,bool bIsolate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45858)

Комментарий исходника

```
Isolate or un-isolate the linked animation track for the given binding.
When isolating: enables the linked anim track and disables other anim/control rig tracks.
When un-isolating: restores the previous evaluation state.
@param InBinding The binding whose linked track to isolate
@param bIsolate True to isolate, false to un-isolate
@return True if any track evaluation state was changed
```

<a id="sym-52079"></a>

## UControlRigSequencerEditorLibrary::IsolateLinkedAnimTracksForAllBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 238 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::IsolateLinkedAnimTracksForAllBindings(bool bIsolate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45859)

Комментарий исходника

```
Isolate or un-isolate the linked animation tracks for every binding in the focused Sequencer movie scene.
@param bIsolate True to isolate, false to un-isolate
@return True if any track evaluation state was changed
```

<a id="sym-52080"></a>

## UControlRigSequencerEditorLibrary::LoadAnimSequenceIntoControlRigSectionWithRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 259 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::LoadAnimSequenceIntoControlRigSectionWithRange(UMovieSceneSection * MovieSceneSection,UAnimSequence * AnimSequence,USkeletalMeshComponent * SkelMeshComp,FFrameNumber InStartFrame,bool bUseCustomAnimRange,FFrameNumber AnimStartRange,FFrameNumber AnimEndRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bKeyReduce=false,float Tolerance=0.001f,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::SmartAuto,bool bResetControls=true,bool bOntoSelectedControls=false)
```

[Разбор связанной реализации](symbols-0046.md#sym-45862)

Комментарий исходника

```
Load anim sequence into this control rig section
@param MovieSceneSection The MovieSceneSectionto load into
@param AnimSequence The Sequence to load
@param MovieScene The MovieScene getting loaded into
@param SkelMeshComponent The Skeletal Mesh component getting loaded into.
@param InStartFrame Frame to insert the animation
@param bUseCustomAnimRange If true we will load in a specific animation range from the anim sequence
@param AnimStartRange  The start of the animation in the anim sequence frame rate that we load the animation from, used if bUseCustomAnimRange is true
@param AnimEndRange The end of the animation in the anim sequence frame rate we load the animation from, used if bUseCustomAnimRange is true
@param TimeUnit Unit for all frame and time values, either in display rate or tick resolution
@param bKeyReduce If true do key reduction based upon Tolerance, if false don't
@param Tolerance If reducing keys, tolerance about which keys will be removed, smaller tolerance, more keys usually.
@param Interpolation The key interpolation type to set the keys, defaults to EMovieSceneKeyInterpolation::SmartAuto
@param bResetControls If true will reset all controls to initial value on every frame
@param bOntoSelectedControls if true will only load onto selected controls on the Control Rig, otherwise will load onto all controls that aren't masked out
@return returns True if successful, False otherwise
```

<a id="sym-52081"></a>

## UControlRigSequencerEditorLibrary::LoadAnimSequenceIntoControlRigSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 267 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::LoadAnimSequenceIntoControlRigSection(UMovieSceneSection * MovieSceneSection,UAnimSequence * AnimSequence,USkeletalMeshComponent * SkelMeshComp,FFrameNumber InStartFrame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bKeyReduce=false,float Tolerance=0.001f,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::SmartAuto,bool bResetControls=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45861)

<a id="sym-52082"></a>

## UControlRigSequencerEditorLibrary::ControlRigCopyVectorParameterCurvesToTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 279 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::ControlRigCopyVectorParameterCurvesToTransform(UMovieSceneControlRigParameterTrack * InTrack,const FName & InControlName,ERigControlType InType)
```

[Разбор связанной реализации](symbols-0046.md#sym-45925)

Комментарий исходника

```
Copy the internal parameter curves from vector control rig curves to transform curves, this is needed if a vector type is changed to transform type
You would run this script first, resave, and then on next reload the curves should now show up on correct curves in the transform control
@param InTrack Control Rig track to convert
@param InControlName The name of the existing Vector type control
@param InType The type of the control to convert, ERigControlType::Position,Rotator, or Scale
@param returns true if at least one section was converted, false if nothing was converted
```

<a id="sym-52083"></a>

## UControlRigSequencerEditorLibrary::BakeToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 295 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::BakeToControlRig(UWorld * World,ULevelSequence * LevelSequence,UClass * ControlRigClass,UAnimSeqExportOption * ExportOptions,bool bReduceKeys,float Tolerance,const FMovieSceneBindingProxy & Binding,bool bResetControls=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45860)

Комментарий исходника

```
Bake the current animation in the binding to a Control Rig track
@param World The active world
@param LevelSequence The LevelSequence we are baking
@param ControlRigClass The class of the Control Rig
@param ExportOptions Export options for creating an animation sequence
@param bKeyReduce If true do key reduction based upon Tolerance, if false don't
@param Tolerance If reducing keys, tolerance about which keys will be removed, smaller tolerance, more keys usually.
@param Binding The binding upon which to bake
@param bResetControls If true will reset all controls to initial value on every frame
@return returns True if successful, False otherwise
```

<a id="sym-52084"></a>

## UControlRigSequencerEditorLibrary::SmartReduce

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 308 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SmartReduce(FSmartReduceParams & ReduceParams,UMovieSceneSection * MovieSceneSection)
```

[Разбор связанной реализации](symbols-0046.md#sym-45851)

Комментарий исходника

```
Peform new Smart Reduce filter over the specified control rig section in the current open level sequence. Note existing
functions like LoadAnimSequenceIntoControlRigSection and BakeToControlRig, will still use the old key reduction algorithm,
so if you want to bake and then key reduce with the new function, set the bKeyReduce param as false with those functions,
but then call this function after.
@param ReduceParams Key reduction parameters
@param MovieSceneSection The Control rig section we want to reduce
@return returns True if successful, False otherwise
```

<a id="sym-52085"></a>

## UControlRigSequencerEditorLibrary::BakeConstraint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 320 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::BakeConstraint(UWorld * World,UTickableConstraint * Constraint,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45837)

Комментарий исходника

```
Bake the constraint to keys based on the passed in frames. This will use the open sequencer to bake. See ConstraintsScriptingLibrary to get the list of available constraints
@param World The active world
@param Constraint The Constraint to bake. After baking it will be keyed to be inactive of the range of frames that are baked
@param Frames The frames to bake, if the array is empty it will use the active time ranges of the constraint to determine where it should bake
@param TimeUnit Unit for all frame and time values, either in display rate or tick resolution
@return Returns True if successful, False otherwise
```

<a id="sym-52086"></a>

## UControlRigSequencerEditorLibrary::BakeConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 330 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::BakeConstraints(UWorld * World,TArray<UTickableConstraint * > & InConstraints,const FBakingAnimationKeySettings & InSettings)
```

[Разбор связанной реализации](symbols-0046.md#sym-45838)

Комментарий исходника

```
Bake the constraint to keys based on the passed in settings. This will use the open sequencer to bake. See ConstraintsScriptingLibrary to get the list of available constraints
@param World The active world
@param InConstraints The Constraints tobake.  After baking they will be keyed to be inactive of the range of frames that are baked
@param InSettings Settings to use for baking
@return Returns True if successful, False otherwise
```

<a id="sym-52087"></a>

## UControlRigSequencerEditorLibrary::AddConstraint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 341 · prototype

```
UE_API UTickableConstraint * UControlRigSequencerEditorLibrary::AddConstraint(UWorld * World,ETransformConstraintType InType,UTransformableHandle * InChild,UTransformableHandle * InParent,const bool bMaintainOffset)
```

[Разбор связанной реализации](symbols-0046.md#sym-45829)

Комментарий исходника

```
Add a constraint possibly adding to sequencer also if one is open.
@param World The active world
@param InType Type of constraint to create
@param InChild The handle to the transormable to be constrainted
@param InParent The handle to the parent of the constraint
@param bMaintainOffset Whether to maintain offset between child and parent when setting the constraint
@return Returns the constraint if created all nullptr if not
```

<a id="sym-52088"></a>

## UControlRigSequencerEditorLibrary::GetConstraintKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 353 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::GetConstraintKeys(UTickableConstraint * InConstraint,UMovieSceneSection * ConstraintSection,TArray<bool> & OutBools,TArray<FFrameNumber> & OutFrames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45834)

Комментарий исходника

```
Get the constraint keys for the specified constraint
@param InConstraint The constraint to get
@param ConstraintSection Section containing Cosntraint Key
@param OutBools Array of whether or not it's active at the specified times
@param OutFrames The Times for the keys
@param TimeUnit Unit for the time params, either in display rate or tick resolution
@return Returns true if we got the keys from this constraint
```

<a id="sym-52089"></a>

## UControlRigSequencerEditorLibrary::SetConstraintActiveKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 364 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SetConstraintActiveKey(UTickableConstraint * InConstraint,bool bActive,FFrameNumber InFrame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45833)

Комментарий исходника

```
Set the constraint active key in the current open Sequencer
@param InConstraint The constraint to set the key
@param bActive Whether or not it's active
@param FrameTime Time to set the value
@param TimeUnit Unit for the time params, either in display rate or tick resolution
@return Returns true if we set the constraint to be the passed in value, false if not. We may not do so if the value is the same.
```

<a id="sym-52090"></a>

## UControlRigSequencerEditorLibrary::GetConstraintsForHandle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 372 · prototype

```
UE_API TArray<UTickableConstraint * > UControlRigSequencerEditorLibrary::GetConstraintsForHandle(UWorld * InWorld,const UTransformableHandle * InChild)
```

[Разбор связанной реализации](symbols-0046.md#sym-45830)

Комментарий исходника

```
Get all constraints for this object, which is described by a transformable handle
@param InChild The handle to look for constraints controlling it
@return Returns array of Constraints this handle is constrained to.
```

<a id="sym-52091"></a>

## UControlRigSequencerEditorLibrary::MoveConstraintKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 383 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::MoveConstraintKey(UTickableConstraint * Constraint,UMovieSceneSection * ConstraintSection,FFrameNumber InTime,FFrameNumber InNewTime,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45835)

Комментарий исходника

```
Move the constraint active key in the current open Sequencer
@param InConstraint The constraint whose key to move
@param ConstraintSection Section containing Cosntraint Key
@param InTime Original time of the constraint key
@param InNewTime New time for the constraint key
@param TimeUnit Unit for the time params, either in display rate or tick resolution
@return Will return false if function fails, for example if there is no key at this time it will fail, or if the new time is invalid it could fail also
```

<a id="sym-52092"></a>

## UControlRigSequencerEditorLibrary::DeleteConstraintKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 393 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::DeleteConstraintKey(UTickableConstraint * Constraint,UMovieSceneSection * ConstraintSection,FFrameNumber InTime,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45836)

Комментарий исходника

```
Delete the Key for the Constraint at the specified time. 
@param InConstraint The constraint whose key to move
@param ConstraintSection Section containing Cosntraint Key
@param InTime Time to delete the constraint.
@param TimeUnit Unit for the InTime, either in display rate or tick resolution
@return Will return false if function fails,  for example if there is no key at this time it will fail.
```

<a id="sym-52093"></a>

## UControlRigSequencerEditorLibrary::Compensate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 402 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::Compensate(UTickableConstraint * InConstraint,FFrameNumber InTime,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45831)

Комментарий исходника

```
Compensate constraint at the specfied time 
@param InConstraint The constraint to compensate
@param InTime Time to compensate
@param TimeUnit Unit for the InTime, either in display rate or tick resolution
@return Returns true if it can compensate
```

<a id="sym-52094"></a>

## UControlRigSequencerEditorLibrary::CompensateAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 410 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::CompensateAll(UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-0046.md#sym-45832)

Комментарий исходника

```
Compensate constraint at all keys
@param InConstraint The constraint to compensate
@return Returns true if it can compensate
```

<a id="sym-52095"></a>

## UControlRigSequencerEditorLibrary::TweenControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 419 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::TweenControlRig(ULevelSequence * LevelSequence,UControlRig * ControlRig,float TweenValue)
```

[Разбор связанной реализации](symbols-0046.md#sym-45826)

Комментарий исходника

```
Peform a Tween operation on the current active sequencer time(must be visible).
@param LevelSequence The LevelSequence that's loaded in the editor
@param ControlRig The Control Rig to tween.
@param TweenValue The tween value to use, range from -1(blend to previous) to 1(blend to next)
```

<a id="sym-52096"></a>

## UControlRigSequencerEditorLibrary::BlendValuesOnSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 428 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::BlendValuesOnSelected(ULevelSequence * LevelSequence,EAnimToolBlendOperation BlendOperation,float BlendValue)
```

[Разбор связанной реализации](symbols-0046.md#sym-45828)

Комментарий исходника

```
Peform specified blend operation based upon selected keys in the curve editor or selected control rig controls
@param LevelSequence The LevelSequence that's loaded in the editor
@param EAnimToolBlendOperation The operation to perform
@param BlendValue The blend value to use, range from -1(blend to previous) to 1(blend to next)
```

<a id="sym-52097"></a>

## UControlRigSequencerEditorLibrary::SnapControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 443 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SnapControlRig(ULevelSequence * LevelSequence,FFrameNumber StartFrame,FFrameNumber EndFrame,const FControlRigSnapperSelection & ChildrenToSnap,const FControlRigSnapperSelection & ParentToSnap,const UControlRigSnapSettings * SnapSettings,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45839)

Комментарий исходника

```
Peform a Snap operation to snap the children to the parent. 
@param LevelSequence Active Sequence to snap
@param StartFrame Beginning of the snap
@param EndFrame End of the snap
@param ChildrenToSnap The children objects that snap and get keys set onto. They need to live in an active Sequencer in the level editor
@param ParentToSnap The parent object to snap relative to. If animated, it needs to live in an active Sequencer in the level editor
@param SnapSettings Settings to use
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param Returns True if successful
```

<a id="sym-52098"></a>

## UControlRigSequencerEditorLibrary::GetActorWorldTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 455 · prototype

```
UE_API FTransform UControlRigSequencerEditorLibrary::GetActorWorldTransform(ULevelSequence * LevelSequence,AActor * Actor,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45840)

Комментарий исходника

```
Get Actors World Transform at a specific time
@param LevelSequence Active Sequence to get transform for
@param Actor The actor
@param Frame Time to get the transform
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns World Transform
```

<a id="sym-52099"></a>

## UControlRigSequencerEditorLibrary::GetActorWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 466 · prototype

```
UE_API TArray<FTransform> UControlRigSequencerEditorLibrary::GetActorWorldTransforms(ULevelSequence * LevelSequence,AActor * Actor,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45842)

Комментарий исходника

```
Get Actors World Transforms at specific times
@param LevelSequence Active Sequence to get transform for
@param Actor The actor
@param Frames Times to get the transform
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns World Transforms
```

<a id="sym-52100"></a>

## UControlRigSequencerEditorLibrary::GetSkeletalMeshComponentWorldTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 478 · prototype

```
UE_API FTransform UControlRigSequencerEditorLibrary::GetSkeletalMeshComponentWorldTransform(ULevelSequence * LevelSequence,USkeletalMeshComponent * SkeletalMeshComponent,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,FName ReferenceName=NAME_None)
```

[Разбор связанной реализации](symbols-0046.md#sym-45843)

Комментарий исходника

```
Get SkeletalMeshComponent World Transform at a specific time
@param LevelSequence Active Sequence to get transform for
@param SkeletalMeshComponent The SkeletalMeshComponent
@param Frame Time to get the transform
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param ReferenceName Optional name of the referencer
@return Returns World Transform
```

<a id="sym-52101"></a>

## UControlRigSequencerEditorLibrary::GetSkeletalMeshComponentWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 491 · prototype

```
UE_API TArray<FTransform> UControlRigSequencerEditorLibrary::GetSkeletalMeshComponentWorldTransforms(ULevelSequence * LevelSequence,USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,FName ReferenceName=NAME_None)
```

[Разбор связанной реализации](symbols-0046.md#sym-45844)

Комментарий исходника

```
Get SkeletalMeshComponents World Transforms at specific times
@param LevelSequence Active Sequence to get transform for
@param SkeletalMeshComponent The SkeletalMeshComponent
@param Frames Times to get the transform
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param ReferenceName Optional name of the referencer
@return Returns World Transforms
```

<a id="sym-52102"></a>

## UControlRigSequencerEditorLibrary::SetInteraction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 499 · prototype

```
void UControlRigSequencerEditorLibrary::SetInteraction(bool bIsInteracting)
```

[Разбор связанной реализации](symbols-0046.md#sym-45883)

Комментарий исходника

```
Sets the interaction state of the following SetLocalControlRig* functions (default is False).
@param bIsInteracting If True the SetLocalControlRig* functions will be treated as if the ControlRig was interacting to react to interaction events.
```

<a id="sym-52103"></a>

## UControlRigSequencerEditorLibrary::GetControlValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 513 · prototype

```
UE_API TArray<FArrayOfRigControlValues> UControlRigSequencerEditorLibrary::GetControlValues(ULevelSequence * LevelSequence,UControlRig * ControlRig,const TArray<FName> & ControlNames,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45866)

Комментарий исходника

```
Get an array per frame of specified control rig values for the specified control names. Use URigHierarchy::Get*FromControlValue functions to convert these
FRigControlValue to Bool,Rotator,EulerTransform, etc..
@param LevelSequence Active Sequence to get values for, if not set will use the level sequence open in Sequencer
@param ControlRig The ControlRig
@param ControlNames Names of the Controls
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns an array per control containing control values for each frame. Note that that lhe length of this array may not be equal to the length of the Control Names array
if there are invalid ControlNames
```

<a id="sym-52104"></a>

## UControlRigSequencerEditorLibrary::BatchGetControlTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 529 · prototype

```
UE_API TArray<FArrayOfRigControlTransforms> UControlRigSequencerEditorLibrary::BatchGetControlTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,const TArray<FName> & ControlNames,const TArray<FFrameNumber> & Frames,EControlRigTransformSpace Space,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45870)

Комментарий исходника

```
Get an array per frame of specified control rig transforms for the specified control names. 
@param LevelSequence Active Sequence to get values for, if not set will use the level sequence open in Sequencer
@param ControlRig The ControlRig
@param ControlNames Names of the Controls
@param Frames Times to get the values
@param Space The space (Local or Global) the transforms will be in
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns an array per control containing transforms for each frame. Note that that lhe length of this array may not be equal to the length of the ControlNames array
if there are invalid Control names
```

<a id="sym-52105"></a>

## UControlRigSequencerEditorLibrary::BatchSetControlTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 544 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::BatchSetControlTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,const TArray<FArrayOfRigControlTransforms> & Controls,const TArray<FFrameNumber> & Frames,EControlRigTransformSpace Space,UMovieSceneControlRigParameterSection * OptionalSectionToSet=nullptr,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45871)

Комментарий исходника

```
Set from Control transforms for different controls in the specified space at different frames
@param LevelSequence Active Sequence to get values for, if not set will use the level sequence open in Sequencer
@param ControlRig The ControlRig
@param Controls The set of Controls with their transforms, the CachedElements may get set on this if not set
@param Frames Times to get the values
@param Space The space (Local or Global) the transforms will be in
@param OptionalSectionToSet The section that should get the keys, if not set, it will use the current section to key setup on the track.
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns true if successful, false otherwise
```

<a id="sym-52106"></a>

## UControlRigSequencerEditorLibrary::GetControlRigWorldTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 557 · prototype

```
UE_API FTransform UControlRigSequencerEditorLibrary::GetControlRigWorldTransform(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45845)

Комментарий исходника

```
Get ControlRig Control's World Transform at a specific time
@param LevelSequence Active Sequence to get transform for
@param ControlRig The ControlRig
@param ControlName Name of the Control
@param Frame Time to get the transform
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns World Transform
```

<a id="sym-52107"></a>

## UControlRigSequencerEditorLibrary::GetControlRigWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 570 · prototype

```
UE_API TArray<FTransform> UControlRigSequencerEditorLibrary::GetControlRigWorldTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45846)

Комментарий исходника

```
Get ControlRig Control's World Transforms at specific times
@param LevelSequence Active Sequence to get transform for
@param ControlRig The ControlRig
@param ControlName Name of the Control 
@param Frames Times to get the transform
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns World Transforms
```

<a id="sym-52108"></a>

## UControlRigSequencerEditorLibrary::SetControlRigWorldTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 584 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetControlRigWorldTransform(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,const FTransform & WorldTransform,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45849)

Комментарий исходника

```
Set ControlRig Control's World Transform at a specific time
@param LevelSequence Active Sequence to set transforms for. Must be loaded in Level Editor.
@param ControlRig The ControlRig
@param ControlName Name of the Control
@param Frame Time to set the transform
@param WorldTransform World Transform to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey Whether or not to set a key.
```

<a id="sym-52109"></a>

## UControlRigSequencerEditorLibrary::SetControlRigWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 597 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetControlRigWorldTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & WorldTransforms,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45850)

Комментарий исходника

```
Set ControlRig Control's World Transforms at a specific times.
@param LevelSequence Active Sequence to set transforms for. Must be loaded in Level Editor.
@param ControlRig The ControlRig
@param ControlName Name of the Control
@param Frames Times to set the transform
@param WorldTransform World Transform to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52110"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigFloat

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 610 · prototype

```
UE_API float UControlRigSequencerEditorLibrary::GetLocalControlRigFloat(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45876)

Комментарий исходника

```
Get ControlRig Control's float value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a float control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52111"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigFloats

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 623 · prototype

```
UE_API TArray<float> UControlRigSequencerEditorLibrary::GetLocalControlRigFloats(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45877)

Комментарий исходника

```
Get ControlRig Control's float values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a float control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52112"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigFloat

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 637 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigFloat(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,float Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45884)

Комментарий исходника

```
Set ControlRig Control's float value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a float control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52113"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigFloats

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 650 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigFloats(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<float> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45886)

Комментарий исходника

```
Set ControlRig Control's float values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a float control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52114"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigBool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 663 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::GetLocalControlRigBool(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45888)

Комментарий исходника

```
Get ControlRig Control's bool value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a bool control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52115"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigBools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 676 · prototype

```
UE_API TArray<bool> UControlRigSequencerEditorLibrary::GetLocalControlRigBools(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45889)

Комментарий исходника

```
Get ControlRig Control's bool values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a bool control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52116"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigBool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 690 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigBool(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,bool Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45890)

Комментарий исходника

```
Set ControlRig Control's bool value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a bool control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52117"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigBools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 703 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigBools(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<bool> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45891)

Комментарий исходника

```
Set ControlRig Control's bool values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a bool control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52118"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigInt

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 716 · prototype

```
UE_API int32 UControlRigSequencerEditorLibrary::GetLocalControlRigInt(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45892)

Комментарий исходника

```
Get ControlRig Control's integer value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a integer control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52119"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigInts

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 729 · prototype

```
UE_API TArray<int32> UControlRigSequencerEditorLibrary::GetLocalControlRigInts(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45893)

Комментарий исходника

```
Get ControlRig Control's integer values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a intteger control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52120"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigInt

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 743 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigInt(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,int32 Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45894)

Комментарий исходника

```
Set ControlRig Control's int value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a int control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52121"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigInts

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 757 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigInts(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<int32> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45895)

Комментарий исходника

```
Set ControlRig Control's int values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a int control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52122"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigVector2D

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 770 · prototype

```
UE_API FVector2D UControlRigSequencerEditorLibrary::GetLocalControlRigVector2D(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45896)

Комментарий исходника

```
Get ControlRig Control's Vector2D value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Vector2D control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52123"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigVector2Ds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 783 · prototype

```
UE_API TArray<FVector2D> UControlRigSequencerEditorLibrary::GetLocalControlRigVector2Ds(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45897)

Комментарий исходника

```
Get ControlRig Control's Vector2D values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Vector2D control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52124"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigVector2D

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 797 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigVector2D(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,FVector2D Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45898)

Комментарий исходника

```
Set ControlRig Control's Vector2D value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Vector2D control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52125"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigVector2Ds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 811 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigVector2Ds(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FVector2D> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45899)

Комментарий исходника

```
Set ControlRig Control's Vector2D values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Vector2D control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52126"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 824 · prototype

```
UE_API FVector UControlRigSequencerEditorLibrary::GetLocalControlRigPosition(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45900)

Комментарий исходника

```
Get ControlRig Control's Position value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Position control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52127"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigPositions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 837 · prototype

```
UE_API TArray<FVector> UControlRigSequencerEditorLibrary::GetLocalControlRigPositions(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45901)

Комментарий исходника

```
Get ControlRig Control's Position values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Position control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52128"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 851 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigPosition(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,FVector Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45902)

Комментарий исходника

```
Set ControlRig Control's Position value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Position control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52129"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigPositions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 864 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigPositions(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FVector> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45903)

Комментарий исходника

```
Set ControlRig Control's Position values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Position control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52130"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigRotator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 877 · prototype

```
UE_API FRotator UControlRigSequencerEditorLibrary::GetLocalControlRigRotator(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45904)

Комментарий исходника

```
Get ControlRig Control's Rotator value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Rotator control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52131"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigRotators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 890 · prototype

```
UE_API TArray<FRotator> UControlRigSequencerEditorLibrary::GetLocalControlRigRotators(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45905)

Комментарий исходника

```
Get ControlRig Control's Rotator values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Rotator control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52132"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigRotator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 904 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigRotator(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,FRotator Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45906)

Комментарий исходника

```
Set ControlRig Control's Rotator value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Rotator control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52133"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigRotators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 917 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigRotators(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FRotator> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45907)

Комментарий исходника

```
Set ControlRig Control's Rotator values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Rotator control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52134"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 930 · prototype

```
UE_API FVector UControlRigSequencerEditorLibrary::GetLocalControlRigScale(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45908)

Комментарий исходника

```
Get ControlRig Control's Scale value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Scale control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52135"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigScales

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 943 · prototype

```
UE_API TArray<FVector> UControlRigSequencerEditorLibrary::GetLocalControlRigScales(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45909)

Комментарий исходника

```
Get ControlRig Control's Scale values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Scale control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52136"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 957 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigScale(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,FVector Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45910)

Комментарий исходника

```
Set ControlRig Control's Scale value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Scale control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52137"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigScales

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 970 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigScales(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FVector> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45911)

Комментарий исходника

```
Set ControlRig Control's Scale values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Scale control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52138"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigEulerTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 984 · prototype

```
UE_API FEulerTransform UControlRigSequencerEditorLibrary::GetLocalControlRigEulerTransform(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45912)

Комментарий исходника

```
Get ControlRig Control's EulerTransform value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a EulerTransfom control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52139"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigEulerTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 997 · prototype

```
UE_API TArray<FEulerTransform> UControlRigSequencerEditorLibrary::GetLocalControlRigEulerTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45913)

Комментарий исходника

```
Get ControlRig Control's EulerTransform values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a EulerTransform control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52140"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigEulerTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1011 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigEulerTransform(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,FEulerTransform Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45914)

Комментарий исходника

```
Set ControlRig Control's EulerTransform value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a EulerTransform control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52141"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigEulerTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1024 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigEulerTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FEulerTransform> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45915)

Комментарий исходника

```
Set ControlRig Control's EulerTransform values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a EulerTransform control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52142"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigTransformNoScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1037 · prototype

```
UE_API FTransformNoScale UControlRigSequencerEditorLibrary::GetLocalControlRigTransformNoScale(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45916)

Комментарий исходника

```
Get ControlRig Control's TransformNoScale value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a TransformNoScale control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52143"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigTransformNoScales

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1050 · prototype

```
UE_API TArray<FTransformNoScale> UControlRigSequencerEditorLibrary::GetLocalControlRigTransformNoScales(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45917)

Комментарий исходника

```
Get ControlRig Control's TransformNoScale values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a TransformNoScale control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52144"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigTransformNoScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1064 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigTransformNoScale(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,FTransformNoScale Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45918)

Комментарий исходника

```
Set ControlRig Control's TransformNoScale value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a TransformNoScale control
@param Frame Time to set the value
@param Value The value to set
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52145"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigTransformNoScales

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1077 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigTransformNoScales(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransformNoScale> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45919)

Комментарий исходника

```
Set ControlRig Control's TransformNoScale values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a TransformNoScale control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52146"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1090 · prototype

```
UE_API FTransform UControlRigSequencerEditorLibrary::GetLocalControlRigTransform(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45920)

Комментарий исходника

```
Get ControlRig Control's Transform value at a specific time
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Transform control
@param Frame Time to get the value
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Value at that time
```

<a id="sym-52147"></a>

## UControlRigSequencerEditorLibrary::GetLocalControlRigTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1103 · prototype

```
UE_API TArray<FTransform> UControlRigSequencerEditorLibrary::GetLocalControlRigTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45921)

Комментарий исходника

```
Get ControlRig Control's Transform values at specific times
@param LevelSequence Active Sequence to get value for
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Transform control
@param Frames Times to get the values
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@return Returns Values at those times
```

<a id="sym-52148"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1117 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigTransform(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,FFrameNumber Frame,FTransform Value,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bSetKey=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45922)

Комментарий исходника

```
Set ControlRig Control's Transform value at specific time
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Transform control
@param Frame Time to set the value
@param Value The value to set 
@param TimeUnit Unit for frame values, either in display rate or tick resolution
@param bSetKey If True set a key, if not just set the value
```

<a id="sym-52149"></a>

## UControlRigSequencerEditorLibrary::SetLocalControlRigTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1130 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetLocalControlRigTransforms(ULevelSequence * LevelSequence,UControlRig * ControlRig,FName ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransform> Values,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45923)

Комментарий исходника

```
Set ControlRig Control's Transform values at specific times
@param LevelSequence Active Sequence to set value on
@param ControlRig The ControlRig
@param ControlName Name of the Control, should be a Transform control
@param Frames Times to set the values
@param Values The values to set at those times
@param TimeUnit Unit for frame values, either in display rate or tick resolution
```

<a id="sym-52150"></a>

## UControlRigSequencerEditorLibrary::ImportFBXToControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1145 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::ImportFBXToControlRigTrack(UWorld * World,ULevelSequence * InSequence,UMovieSceneControlRigParameterTrack * InTrack,UMovieSceneControlRigParameterSection * InSection,const TArray<FString> & SelectedControlRigNames,UMovieSceneUserImportFBXControlRigSettings * ImportFBXControlRigSettings,const FString & ImportFilename)
```

[Разбор связанной реализации](symbols-0046.md#sym-45924)

Комментарий исходника

```
Import FBX onto a control rig with the specified track and section

@param InWorld World to import to
@param InSequence Sequence to import
@param InTrack Track to import onto
@param InSection Section to import onto, may be null in which case we use the track's section to key
@param SelectedControlRigNames  List of selected control rig names. Will use them if  ImportFBXControlRigSettings->bImportOntoSelectedControls is true
@param ImportFBXControlRigSettings Settings to control import.
@param InImportFileName Path to fbx file to create
```

<a id="sym-52151"></a>

## UControlRigSequencerEditorLibrary::ExportFBXFromControlRigSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1152 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::ExportFBXFromControlRigSection(ULevelSequence * Sequence,const UMovieSceneControlRigParameterSection * Section,const UMovieSceneUserExportFBXControlRigSettings * ExportFBXControlRigSettings)
```

[Разбор связанной реализации](symbols-0046.md#sym-45926)

Комментарий исходника

```
Exports an FBX from the given control rig section.
```

<a id="sym-52152"></a>

## UControlRigSequencerEditorLibrary::CollapseControlRigAnimLayers

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1164 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::CollapseControlRigAnimLayers(ULevelSequence * InSequence,UMovieSceneControlRigParameterTrack * InTrack,bool bKeyReduce=false,float Tolerance=0.001f)
```

[Разбор связанной реализации](symbols-0046.md#sym-45928)

Комментарий исходника

```
Collapse and bake all sections and layers on a control rig track to just one section.

@param InSequence Sequence that has track to collapse
@param InTrack Track for layers to collapse
@param bKeyReduce If true do key reduction based upon Tolerance, if false don't
@param Tolerance If reducing keys, tolerance about which keys will be removed, smaller tolerance, more keys usually.
```

<a id="sym-52153"></a>

## UControlRigSequencerEditorLibrary::CollapseControlRigAnimLayersWithSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1174 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::CollapseControlRigAnimLayersWithSettings(ULevelSequence * InSequence,UMovieSceneControlRigParameterTrack * InTrack,const FBakingAnimationKeySettings & InSettings)
```

[Разбор связанной реализации](symbols-0046.md#sym-45927)

Комментарий исходника

```
Collapse and bake all sections and layers on a control rig track to just one section using passed in settings.

@param InSequence Sequence that has track to collapse
@param InTrack Track for layers to collapse
@param InSettings Settings that determine how to collapse
```

<a id="sym-52154"></a>

## UControlRigSequencerEditorLibrary::DeleteTimeWarp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1183 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::DeleteTimeWarp(UMovieSceneControlRigParameterSection * InSection)
```

[Разбор связанной реализации](symbols-0046.md#sym-45929)

Комментарий исходника

```
Remove any timewarp from section

@param InSection Section to remove time warp from
@return true if successful false otherwise
```

<a id="sym-52155"></a>

## UControlRigSequencerEditorLibrary::BakeTimeWarp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1192 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::BakeTimeWarp(UMovieSceneControlRigParameterSection * InSection)
```

[Разбор связанной реализации](symbols-0046.md#sym-45930)

Комментарий исходника

```
Bake any timewarp from section

@param InSection Section to bake time warp from
@return true if successful false otherwise
```

<a id="sym-52156"></a>

## UControlRigSequencerEditorLibrary::GetSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1204 · prototype

```
UMovieSceneScriptingChannel * UControlRigSequencerEditorLibrary::GetSpaceChannel(UMovieSceneSequence * InSequence,UControlRig * InControlRig,FName InControlName,bool bCreateIfNeeded=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45931)

Комментарий исходника

```
Get the space channel for the specified control rig and control name. Will create it if needed. Note spaces will always live on the first section.

@param InSequence Sequence that to get space channel
@param InControlRig ControlRig with the Control
@param InControlName Name of control to have space channel
@param bCreateIfNeeded Create the channel if it doesn't exist
@return return the space channel if one exists or was created based upon bCreateIfNeeded
```

<a id="sym-52157"></a>

## UControlRigSequencerEditorLibrary::GetDefaultParentKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1211 · prototype

```
UE_API FRigElementKey UControlRigSequencerEditorLibrary::GetDefaultParentKey()
```

[Разбор связанной реализации](symbols-0046.md#sym-45940)

Комментарий исходника

```
Get the default parent key, can be used a parent space.
```

<a id="sym-52158"></a>

## UControlRigSequencerEditorLibrary::GetWorldSpaceReferenceKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1218 · prototype

```
UE_API FRigElementKey UControlRigSequencerEditorLibrary::GetWorldSpaceReferenceKey()
```

[Разбор связанной реализации](symbols-0046.md#sym-45941)

Комментарий исходника

```
Get the default world space key, can be used a world space.
```

<a id="sym-52159"></a>

## UControlRigSequencerEditorLibrary::SetControlRigSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1231 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SetControlRigSpace(ULevelSequence * InSequence,UControlRig * InControlRig,FName InControlName,const FRigElementKey & InSpaceKey,FFrameNumber InTime,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45932)

Комментарий исходника

```
Set the a key for the Control Rig Space for the Control at the specified time. If space is the same as the current no key will be set.

@param InSequence Sequence to set the space
@param InControlRig ControlRig with the Control
@param InControlName The name of the Control
@param InSpaceKey  The new space for the Control
@param InTime Time to change the space.
@param TimeUnit Unit for the InTime, either in display rate or tick resolution
```

<a id="sym-52160"></a>

## UControlRigSequencerEditorLibrary::BakeControlRigSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1241 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::BakeControlRigSpace(ULevelSequence * InSequence,UControlRig * InControlRig,const TArray<FName> & InControlNames,FRigSpacePickerBakeSettings InSettings,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45935)

Комментарий исходника

```
Bake specified Control Rig Controls to a specified Space based upon the current settings
@param InSequence Sequence to bake
@param InControlRig ControlRig to bake
@param InControlNames The name of the Controls to bake
@param InSettings  The settings for the bake, e.g, how long to bake, to key reduce etc.
@param TimeUnit Unit for the start and end times in the InSettings parameter.
```

<a id="sym-52161"></a>

## UControlRigSequencerEditorLibrary::SpaceCompensate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1250 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SpaceCompensate(UControlRig * InControlRig,FFrameNumber InTime,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45933)

Комментарий исходника

```
Perform compensation for any spaces at the specified time for the specified control rig
@param InControlRig Control Rig to compensate
@param InTime  The time to look for a space key to compensate
@param TimeUnit Unit for the InTime
@return Will return false if function fails
```

<a id="sym-52162"></a>

## UControlRigSequencerEditorLibrary::SpaceCompensateAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1256 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SpaceCompensateAll(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0046.md#sym-45934)

Комментарий исходника

```
Perform compensation for all spaces for the specified control rig
@param InControlRig Control Rig to compensate
@return Will return false if function fails
```

<a id="sym-52163"></a>

## UControlRigSequencerEditorLibrary::DeleteControlRigSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1268 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::DeleteControlRigSpace(ULevelSequence * InSequence,UControlRig * InControlRig,FName InControlName,FFrameNumber InTime,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45936)

Комментарий исходника

```
Delete the Control Rig Space Key for the Control at the specified time. This will delete any attached Control Rig keys at this time and will perform any needed compensation to the new space.

@param InSequence Sequence to set the space
@param InControlRig ControlRig with the Control
@param InControlName The name of the Control
@param InTime Time to delete the space.
@param TimeUnit Unit for the InTime, either in display rate or tick resolution
@return Will return false if function fails,  for example if there is no key at this time it will fail.
```

<a id="sym-52164"></a>

## UControlRigSequencerEditorLibrary::MoveControlRigSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1281 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::MoveControlRigSpace(ULevelSequence * InSequence,UControlRig * InControlRig,FName InControlName,FFrameNumber InTime,FFrameNumber InNewTime,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45937)

Комментарий исходника

```
Move the Control Rig Space Key for the Control at the specified time to the new time. This will also move any Control Rig keys at this space switch boundary.

@param InSequence Sequence to set the space
@param InControlRig ControlRig with the Control
@param InControlName The name of the Control
@param InTime Original time of the space key
@param InNewTime New time for the space key
@param TimeUnit Unit for the time params, either in display rate or tick resolution
@return Will return false if function fails, for example if there is no key at this time it will fail, or if the new time is invalid it could fail also
```

<a id="sym-52165"></a>

## UControlRigSequencerEditorLibrary::ReplaceControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1289 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::ReplaceControlRig(UMovieSceneTrack * InControlRigTrack,UControlRig * NewControlRig)
```

[Разбор связанной реализации](symbols-0046.md#sym-45938)

Комментарий исходника

```
Replace the Control Rig on the track with a new Control Rig. Note it will now be owned by the track
@param InControlRigTrack ControlRigTrack to replace
@param NewControlRig ControlRig to put on track
@return Return true if the function succeeds, false if it doesn't
```

<a id="sym-52166"></a>

## UControlRigSequencerEditorLibrary::RenameControlRigControlChannels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1299 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::RenameControlRigControlChannels(ULevelSequence * InSequence,UControlRig * InControlRig,const TArray<FName> & InOldControlNames,const TArray<FName> & InNewControlNames)
```

[Разбор связанной реализации](symbols-0046.md#sym-45939)

Комментарий исходника

```
Rename the Control Rig Channels in Sequencer to the specified new control names, which should be present on the Control Rig
@param InSequence Sequence to rename controls
@param InControlRig ControlRig to rename controls
@param InOldControlNames The name of the old Control Rig Control Channels to change. Will be replaced by the corresponding name in the InNewControlNames array
@param InNewControlNames  The name of the new Control Rig Channels
@return Return true if the function succeeds, false if it doesn't which can happen if the name arrays don't match in size or any of the new Control Names aren't valid
```

<a id="sym-52167"></a>

## UControlRigSequencerEditorLibrary::GetControlsMask

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1303 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::GetControlsMask(UMovieSceneSection * InSection,FName ControlName)
```

[Разбор связанной реализации](symbols-0046.md#sym-45944)

Комментарий исходника

```
Get the controls mask for the given ControlName
```

<a id="sym-52168"></a>

## UControlRigSequencerEditorLibrary::SetControlsMask

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1307 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetControlsMask(UMovieSceneSection * InSection,const TArray<FName> & ControlNames,bool bVisible)
```

[Разбор связанной реализации](symbols-0046.md#sym-45945)

Комментарий исходника

```
Set the controls mask for the given ControlNames
```

<a id="sym-52169"></a>

## UControlRigSequencerEditorLibrary::ClearSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1311 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::ClearSelection()
```

[Разбор связанной реализации](symbols-0046.md#sym-45946)

Комментарий исходника

```
Clear Selection
```

<a id="sym-52170"></a>

## UControlRigSequencerEditorLibrary::FrameSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1315 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::FrameSelection()
```

[Разбор связанной реализации](symbols-0046.md#sym-45947)

Комментарий исходника

```
Frame to current Control Selection
```

<a id="sym-52171"></a>

## UControlRigSequencerEditorLibrary::SelectMirroredControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1319 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SelectMirroredControls()
```

[Разбор связанной реализации](symbols-0046.md#sym-45948)

Комментарий исходника

```
Select Mirrored Controls on Current Selection
```

<a id="sym-52172"></a>

## UControlRigSequencerEditorLibrary::AddMirroredControlsToSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1323 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::AddMirroredControlsToSelection()
```

[Разбор связанной реализации](symbols-0046.md#sym-45949)

Комментарий исходника

```
Select Mirrored Controls on Current Selection, keeping current selection
```

<a id="sym-52173"></a>

## UControlRigSequencerEditorLibrary::MirrorSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1327 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::MirrorSelectedControls()
```

[Разбор связанной реализации](symbols-0046.md#sym-45950)

Комментарий исходника

```
Put Selected Controls To Mirrored Pose
```

<a id="sym-52174"></a>

## UControlRigSequencerEditorLibrary::MirrorUnselectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1331 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::MirrorUnselectedControls()
```

[Разбор связанной реализации](symbols-0046.md#sym-45953)

Комментарий исходника

```
Put Unselected Controls To Mirrored Pose
```

<a id="sym-52175"></a>

## UControlRigSequencerEditorLibrary::ZeroTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1338 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::ZeroTransforms(bool bSelectionOnly,bool bIncludeChannels)
```

[Разбор связанной реализации](symbols-0046.md#sym-45951)

Комментарий исходника

```
Reset Transforms to default values, usually zero values but which may not be zero if initial values are present
@param bSelectionOnly Only onto rigs with selected controls
@param bIncludeChannels Include channels in addition to parent controls
```

<a id="sym-52176"></a>

## UControlRigSequencerEditorLibrary::InvertInputPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1345 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::InvertInputPose(bool bSelectionOnly,bool bIncludeChannels)
```

[Разбор связанной реализации](symbols-0046.md#sym-45952)

Комментарий исходника

```
Invert Input Pose, this will set layered controls rigs to default pose, for non-layered same as ZeroTransforms
@param bSelectionOnly Only onto rigs with selected controls
@param bIncludeChannels Include channels in addition to parent controls
```

<a id="sym-52177"></a>

## UControlRigSequencerEditorLibrary::OpenPoseLibraryTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1349 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::OpenPoseLibraryTab()
```

[Разбор связанной реализации](symbols-0046.md#sym-45954)

Комментарий исходника

```
Opens the Control Rig Pose Library panel.
```

<a id="sym-52178"></a>

## UControlRigSequencerEditorLibrary::ClosePoseLibraryTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1353 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::ClosePoseLibraryTab()
```

[Разбор связанной реализации](symbols-0046.md#sym-45955)

Комментарий исходника

```
Closes the Control Rig Pose Library panel.
```

<a id="sym-52179"></a>

## UControlRigSequencerEditorLibrary::KeyControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1359 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::KeyControls(UMovieSceneSection * InSection,const TArray<FName> & ControlNames)
```

[Разбор связанной реализации](symbols-0046.md#sym-45956)

Комментарий исходника

```
Key Controls On Section at the current frame
```

<a id="sym-52180"></a>

## UControlRigSequencerEditorLibrary::KeyControlsAtFrames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1365 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::KeyControlsAtFrames(UMovieSceneSection * InSection,const TArray<FName> & ControlNames,const TArray<FFrameNumber> & AtTimes,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0046.md#sym-45957)

Комментарий исходника

```
Key Controls On Section at the specified frame
```

<a id="sym-52181"></a>

## UControlRigSequencerEditorLibrary::ShowAllControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1369 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::ShowAllControls(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0046.md#sym-45958)

Комментарий исходника

```
Shows all of the controls for the given section
```

<a id="sym-52182"></a>

## UControlRigSequencerEditorLibrary::HideAllControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1373 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::HideAllControls(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0046.md#sym-45959)

Комментарий исходника

```
Hides all of the controls for the given section
```

<a id="sym-52183"></a>

## UControlRigSequencerEditorLibrary::SetControlRigPriorityOrder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1377 · prototype

```
UE_API void UControlRigSequencerEditorLibrary::SetControlRigPriorityOrder(UMovieSceneTrack * InTrack,int32 PriorityOrder)
```

[Разбор связанной реализации](symbols-0046.md#sym-45942)

Комментарий исходника

```
Set Control Rig priority order
```

<a id="sym-52184"></a>

## UControlRigSequencerEditorLibrary::GetControlRigPriorityOrder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1381 · prototype

```
UE_API int32 UControlRigSequencerEditorLibrary::GetControlRigPriorityOrder(UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0046.md#sym-45943)

Комментарий исходника

```
Get Control Rig prirority order
```

<a id="sym-52185"></a>

## UControlRigSequencerEditorLibrary::IsFKControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1387 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::IsFKControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0046.md#sym-45960)

Комментарий исходника

```
Whether or not the control rig is an FK Control Rig.
@param InControlRig Rig to test to see if FK Control Rig
```

<a id="sym-52186"></a>

## UControlRigSequencerEditorLibrary::IsLayeredControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1393 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::IsLayeredControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0046.md#sym-45961)

Комментарий исходника

```
Whether or not the control rig is an Layered Control Rig.
@param InControlRig Rig to test to see if Layered Control Rig
```

<a id="sym-52187"></a>

## UControlRigSequencerEditorLibrary::MarkLayeredModeOnTrackDisplay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1399 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::MarkLayeredModeOnTrackDisplay(UMovieSceneControlRigParameterTrack * InTrack)
```

[Разбор связанной реализации](symbols-0046.md#sym-45962)

Комментарий исходника

```
Mark the layered mode of a control rig on the color and display name of a track
@param InTrack The track to modify the color and display name if necessary
```

<a id="sym-52188"></a>

## UControlRigSequencerEditorLibrary::SetControlRigLayeredMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1408 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SetControlRigLayeredMode(UMovieSceneControlRigParameterTrack * InTrack,bool bSetIsLayered)
```

[Разбор связанной реализации](symbols-0046.md#sym-45963)

Комментарий исходника

```
Convert the control rig track into absolute or layered rig

@param InTrack Control rig track to convert 
@param bSetIsLayered Convert to layered rig if true, or absolute if false
```

<a id="sym-52189"></a>

## UControlRigSequencerEditorLibrary::GetFKControlRigApplyMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1415 · prototype

```
UE_API EControlRigFKRigExecuteMode UControlRigSequencerEditorLibrary::GetFKControlRigApplyMode(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0046.md#sym-45964)

Комментарий исходника

```
Get FKControlRig Apply Mode.
@param InControlRig Rig to test
@return The EControlRigFKRigExecuteMode mode it is in, either Replace,Additive or Direct
```

<a id="sym-52190"></a>

## UControlRigSequencerEditorLibrary::SetControlRigApplyMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1423 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::SetControlRigApplyMode(UControlRig * InControlRig,EControlRigFKRigExecuteMode InApplyMode)
```

[Разбор связанной реализации](symbols-0046.md#sym-45965)

Комментарий исходника

```
Set the FK Control Rig to apply mode
@param InControlRig Rig to set 
@param InApplyMode Set the EControlRigFKRigExecuteMode mode (Replace,Addtiive or Direct)
@return returns True if the mode was set, may not be set if the Control Rig doesn't support these modes currently only FKControlRig's do.
```

<a id="sym-52191"></a>

## UControlRigSequencerEditorLibrary::RecreateControlRigWithNewSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1432 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::RecreateControlRigWithNewSettings(UMovieSceneControlRigParameterTrack * InTrack,const TMap<FName,FString> & InSettingsToOverride)
```

[Разбор связанной реализации](symbols-0046.md#sym-45975)

Комментарий исходника

```
Recreate a control rig track with new settings

@param InTrack Track to recreate Control Rig
@param InSettingsToOverride Map of public variable name and value strings that should be applied to the rig.
```

<a id="sym-52192"></a>

## UControlRigSequencerEditorLibrary::DeleteAnimLayer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1440 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::DeleteAnimLayer(int32 Index)
```

[Разбор связанной реализации](symbols-0046.md#sym-45966)

Комментарий исходника

```
Delete anim layer at specified index
@param Index The index where the anim layer exists
@return Returns true if successful, false otherwise
```

<a id="sym-52193"></a>

## UControlRigSequencerEditorLibrary::DuplicateAnimLayer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1448 · prototype

```
UE_API int32 UControlRigSequencerEditorLibrary::DuplicateAnimLayer(int32 Index)
```

[Разбор связанной реализации](symbols-0046.md#sym-45967)

Комментарий исходника

```
Duplicate anim layer at specified index
@param Index The index where the anim layer exists
@return Returns index of new layer, -1 if none created
```

<a id="sym-52194"></a>

## UControlRigSequencerEditorLibrary::AddAnimLayerFromSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1455 · prototype

```
UE_API int32 UControlRigSequencerEditorLibrary::AddAnimLayerFromSelection()
```

[Разбор связанной реализации](symbols-0046.md#sym-45968)

Комментарий исходника

```
Add anim layer from objects selected in Sequencer
@return Returns Index of created anim layer
```

<a id="sym-52195"></a>

## UControlRigSequencerEditorLibrary::ReorderAnimLayers

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1464 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::ReorderAnimLayers(int32 OldIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0046.md#sym-45969)

Комментарий исходника

```
Move Anim Layer to new index, this will also change evaluation order
@param OldIndex The old index where the anim layer exists, can not be zero, can not move the base layer
@param NewIndex The new where the anim layer exists, can not be zero, can not move into the base layer.
@return Returns true if successful, false if not, for example if the indices are invalid, or if you are trying to move the base layer
```

<a id="sym-52196"></a>

## UControlRigSequencerEditorLibrary::MergeAnimLayers

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1469 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::MergeAnimLayers(const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-0046.md#sym-45970)

<a id="sym-52197"></a>

## UControlRigSequencerEditorLibrary::MergeAnimLayersWithSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1479 · prototype

```
UE_API bool UControlRigSequencerEditorLibrary::MergeAnimLayersWithSettings(const TArray<int32> & Indices,const FMergeAnimLayerSettings & MergeAnimLayerSettings)
```

[Разбор связанной реализации](symbols-0046.md#sym-45971)

<a id="sym-52198"></a>

## UControlRigSequencerEditorLibrary::GetAnimLayers

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1487 · prototype

```
UE_API TArray<UAnimLayer * > UControlRigSequencerEditorLibrary::GetAnimLayers(bool bAddIfDoesNotExist=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45972)

Комментарий исходника

```
Get the animation layer objects, will create it bAddIfDoesNotExist is set to true
@param bAddIfDoesNotExist If it doesn't exist create it
@return Returns array of anim layer objects if they exist on active Sequencer
```

<a id="sym-52199"></a>

## UControlRigSequencerEditorLibrary::GetAnimLayerIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1495 · prototype

```
UE_API int32 UControlRigSequencerEditorLibrary::GetAnimLayerIndex(UAnimLayer * AnimLayer)
```

[Разбор связанной реализации](symbols-0046.md#sym-45973)

Комментарий исходника

```
Helper function to get the index in the anim layer array from the anim layer
@param Anim Layer to get the index for
@return Returns index for the anim layer or INDEX_NONE(-1) if it doesn't exist
```

<a id="sym-52200"></a>

## UControlRigSequencerEditorLibrary::GetSelectionSets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSequencerEditorLibrary.h, строка 1503 · prototype

```
UE_API UAIESelectionSets * UControlRigSequencerEditorLibrary::GetSelectionSets(bool bAddIfDoesNotExist=true)
```

[Разбор связанной реализации](symbols-0046.md#sym-45974)

Комментарий исходника

```
Get the selection set objects, will create it bAddIfDoesNotExist is set to true
@param bAddIfDoesNotExist If it doesn't exist create it
@return Returns main selection set object that contains operations you can perform to create and use selection sets
```

<a id="sym-52201"></a>

## FControlRigSpaceChannelCurveModel::FControlRigSpaceChannelCurveModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 21 · prototype

```
FControlRigSpaceChannelCurveModel::FControlRigSpaceChannelCurveModel(TMovieSceneChannelHandle<FMovieSceneControlRigSpaceChannel> InChannel,UMovieSceneSection * InOwningSection,TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-0046.md#sym-45999)

<a id="sym-52202"></a>

## FControlRigSpaceChannelCurveModel::~FControlRigSpaceChannelCurveModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 22 · prototype

```
FControlRigSpaceChannelCurveModel::~FControlRigSpaceChannelCurveModel()
```

[Разбор связанной реализации](symbols-0047.md#sym-46002)

<a id="sym-52203"></a>

## FControlRigSpaceChannelCurveModel::GetCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 24 · prototype

```
const void * FControlRigSpaceChannelCurveModel::GetCurve() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46005)

Комментарий исходника

```
FCurveModel
```

<a id="sym-52204"></a>

## FControlRigSpaceChannelCurveModel::Modify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 26 · prototype

```
void FControlRigSpaceChannelCurveModel::Modify()
```

[Разбор связанной реализации](symbols-0047.md#sym-46006)

<a id="sym-52205"></a>

## FControlRigSpaceChannelCurveModel::DrawCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 28 · prototype

```
void FControlRigSpaceChannelCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46010)

<a id="sym-52206"></a>

## FControlRigSpaceChannelCurveModel::GetKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 29 · prototype

```
void FControlRigSpaceChannelCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46011)

<a id="sym-52207"></a>

## FControlRigSpaceChannelCurveModel::GetKeyDrawInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 30 · prototype

```
void FControlRigSpaceChannelCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46012)

<a id="sym-52208"></a>

## FControlRigSpaceChannelCurveModel::GetKeyPositions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 32 · prototype

```
void FControlRigSpaceChannelCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46013)

<a id="sym-52209"></a>

## FControlRigSpaceChannelCurveModel::SetKeyPositions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 33 · prototype

```
void FControlRigSpaceChannelCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0047.md#sym-46014)

<a id="sym-52210"></a>

## FControlRigSpaceChannelCurveModel::GetKeyAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 35 · prototype

```
void FControlRigSpaceChannelCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46015)

<a id="sym-52211"></a>

## FControlRigSpaceChannelCurveModel::SetKeyAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 36 · prototype

```
void FControlRigSpaceChannelCurveModel::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-0047.md#sym-46016)

<a id="sym-52212"></a>

## FControlRigSpaceChannelCurveModel::GetCurveAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 38 · prototype

```
void FControlRigSpaceChannelCurveModel::GetCurveAttributes(FCurveAttributes & OutCurveAttributes) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46017)

<a id="sym-52213"></a>

## FControlRigSpaceChannelCurveModel::SetCurveAttributes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 39 · prototype

```
void FControlRigSpaceChannelCurveModel::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

[Разбор связанной реализации](symbols-0047.md#sym-46018)

<a id="sym-52214"></a>

## FControlRigSpaceChannelCurveModel::GetTimeRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 40 · prototype

```
void FControlRigSpaceChannelCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46020)

<a id="sym-52215"></a>

## FControlRigSpaceChannelCurveModel::GetValueRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 41 · prototype

```
void FControlRigSpaceChannelCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46021)

<a id="sym-52216"></a>

## FControlRigSpaceChannelCurveModel::GetNumKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 42 · prototype

```
int32 FControlRigSpaceChannelCurveModel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46022)

<a id="sym-52217"></a>

## FControlRigSpaceChannelCurveModel::GetNeighboringKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 43 · function

```
void FControlRigSpaceChannelCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-52218"></a>

## FControlRigSpaceChannelCurveModel::Evaluate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 44 · prototype

```
bool FControlRigSpaceChannelCurveModel::Evaluate(double ProspectiveTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46008)

<a id="sym-52219"></a>

## FControlRigSpaceChannelCurveModel::AddKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 45 · prototype

```
void FControlRigSpaceChannelCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-0047.md#sym-46007)

<a id="sym-52220"></a>

## FControlRigSpaceChannelCurveModel::RemoveKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 46 · prototype

```
void FControlRigSpaceChannelCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

[Разбор связанной реализации](symbols-0047.md#sym-46009)

<a id="sym-52221"></a>

## FControlRigSpaceChannelCurveModel::CreateKeyProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 48 · prototype

```
void FControlRigSpaceChannelCurveModel::CreateKeyProxies(TWeakPtr<FCurveEditor> InWeakCurveEditor,FCurveModelID InCurveModelID,TArrayView<const FKeyHandle> InKeyHandles,TArrayView<UObject * > OutObjects)
```

[Разбор связанной реализации](symbols-0047.md#sym-46019)

<a id="sym-52222"></a>

## FControlRigSpaceChannelCurveModel::GetOwningObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 50 · prototype

```
UObject * FControlRigSpaceChannelCurveModel::GetOwningObject() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46001)

<a id="sym-52223"></a>

## FControlRigSpaceChannelCurveModel::HasChangedAndResetTest

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 51 · prototype

```
bool FControlRigSpaceChannelCurveModel::HasChangedAndResetTest()
```

[Разбор связанной реализации](symbols-0046.md#sym-46000)

<a id="sym-52224"></a>

## FControlRigSpaceChannelCurveModel::BuildContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 54 · prototype

```
void FControlRigSpaceChannelCurveModel::BuildContextMenu(const FCurveEditor & CurveEditor,FMenuBuilder & MenuBuilder,TOptional<FCurvePointHandle> ClickedPoint)
```

[Разбор связанной реализации](symbols-0047.md#sym-46023)

Комментарий исходника

```
FKeyBarCurveModel
```

<a id="sym-52225"></a>

## FControlRigSpaceChannelCurveModel::FindRanges

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 55 · prototype

```
TArray<FKeyBarCurveModel::FBarRange> FControlRigSpaceChannelCurveModel::FindRanges()
```

[Разбор связанной реализации](symbols-0047.md#sym-46004)

<a id="sym-52226"></a>

## FControlRigSpaceChannelCurveModel::FixupCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelCurveModel.h, строка 59 · prototype

```
void FControlRigSpaceChannelCurveModel::FixupCurve()
```

[Разбор связанной реализации](symbols-0047.md#sym-46003)

<a id="sym-52227"></a>

## FSpaceChannelAndSection::FSpaceChannelAndSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 36 · function

```
FSpaceChannelAndSection::FSpaceChannelAndSection()
```

AST · строки 36–36

```
36 Инициализирует — : SectionToKey(nullptr), SpaceChannel(nullptr)
36 Пустое тело функции.
```

<a id="sym-52228"></a>

## FControlRigSpaceChannelHelpers::SequencerKeyControlRigSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 47 · prototype

```
FKeyHandle FControlRigSpaceChannelHelpers::SequencerKeyControlRigSpaceChannel(UControlRig * ControlRig,ISequencer * Sequencer,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,URigHierarchy * RigHierarchy,const FRigElementKey & ControlKey,const FRigElementKey & SpaceKey)
```

[Разбор связанной реализации](symbols-0052.md#sym-51158)

<a id="sym-52229"></a>

## FControlRigSpaceChannelHelpers::SequencerSpaceChannelKeyDeleted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 48 · prototype

```
void FControlRigSpaceChannelHelpers::SequencerSpaceChannelKeyDeleted(UControlRig * ControlRig,ISequencer * Sequencer,FName ControlName,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneControlRigParameterSection * SectionToKey,FFrameNumber TimeOfDeletion)
```

[Разбор связанной реализации](symbols-0052.md#sym-51161)

<a id="sym-52230"></a>

## FControlRigSpaceChannelHelpers::GetControlRigSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 49 · prototype

```
UMovieSceneControlRigParameterSection * FControlRigSpaceChannelHelpers::GetControlRigSection(ISequencer * Sequencer,const UControlRig * ControlRig)
```

[Разбор связанной реализации](symbols-0052.md#sym-51166)

<a id="sym-52231"></a>

## FControlRigSpaceChannelHelpers::CompensateIfNeeded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 50 · prototype

```
void FControlRigSpaceChannelHelpers::CompensateIfNeeded(UControlRig * ControlRig,ISequencer * Sequencer,UMovieSceneControlRigParameterSection * Section,const TOptional<FFrameNumber> & Time,bool bCompPreviousTick)
```

[Разбор связанной реализации](symbols-0052.md#sym-51167)

<a id="sym-52232"></a>

## FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 51 · prototype

```
FSpaceChannelAndSection FControlRigSpaceChannelHelpers::FindSpaceChannelAndSectionForControl(UControlRig * ControlRig,FName ControlName,ISequencer * Sequencer,bool bCreateIfNeeded)
```

[Разбор связанной реализации](symbols-0052.md#sym-51155)

<a id="sym-52233"></a>

## FControlRigSpaceChannelHelpers::SequencerBakeControlInSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 52 · prototype

```
void FControlRigSpaceChannelHelpers::SequencerBakeControlInSpace(UControlRig * ControlRig,ISequencer * Sequencer,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,URigHierarchy * RigHierarchy,const FRigElementKey & ControlKey,FRigSpacePickerBakeSettings InSettings)
```

[Разбор связанной реализации](symbols-0052.md#sym-51164)

<a id="sym-52234"></a>

## FControlRigSpaceChannelHelpers::GetFramesInThisSpaceAfterThisTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 54 · prototype

```
void FControlRigSpaceChannelHelpers::GetFramesInThisSpaceAfterThisTime(UControlRig * ControlRig,FName ControlName,FMovieSceneControlRigSpaceBaseKey CurrentValue,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,TSortedMap<FFrameNumber,FFrameNumber> & OutMoreFrames)
```

[Разбор связанной реализации](symbols-0052.md#sym-51163)

<a id="sym-52235"></a>

## FControlRigSpaceChannelHelpers::HandleSpaceKeyTimeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 57 · prototype

```
void FControlRigSpaceChannelHelpers::HandleSpaceKeyTimeChanged(UControlRig * ControlRig,FName ControlName,FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber CurrentFrame,FFrameNumber NextFrame)
```

[Разбор связанной реализации](symbols-0052.md#sym-51165)

<a id="sym-52236"></a>

## FControlRigSpaceChannelHelpers::DeleteTransformKeysAtThisTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 59 · prototype

```
void FControlRigSpaceChannelHelpers::DeleteTransformKeysAtThisTime(UControlRig * ControlRig,UMovieSceneControlRigParameterSection * Section,FName ControlName,FFrameNumber Time)
```

[Разбор связанной реализации](symbols-0052.md#sym-51162)

<a id="sym-52237"></a>

## FControlRigSpaceChannelHelpers::GetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 60 · prototype

```
FLinearColor FControlRigSpaceChannelHelpers::GetColor(const FMovieSceneControlRigSpaceBaseKey & Key)
```

[Разбор связанной реализации](symbols-0052.md#sym-51169)

<a id="sym-52238"></a>

## FControlRigSpaceChannelHelpers::OpenBakeDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 61 · prototype

```
FReply FControlRigSpaceChannelHelpers::OpenBakeDialog(ISequencer * Sequencer,FMovieSceneControlRigSpaceChannel * Channel,int32 KeyIndex,UMovieSceneSection * SectionToKey)
```

[Разбор связанной реализации](symbols-0052.md#sym-51170)

<a id="sym-52239"></a>

## FControlRigSpaceChannelHelpers::FindRanges

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 62 · prototype

```
TArray<FKeyBarCurveModel::FBarRange> FControlRigSpaceChannelHelpers::FindRanges(FMovieSceneControlRigSpaceChannel * Channel,const UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0052.md#sym-51172)

<a id="sym-52240"></a>

## FControlRigSpaceChannelHelpers::GetControlAndChannelInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 64 · prototype

```
TPair<FRigControlElement *,FChannelMapInfo * > FControlRigSpaceChannelHelpers::GetControlAndChannelInfo(UControlRig * ControlRig,UMovieSceneControlRigParameterSection * Section,FName ControlName)
```

[Разбор связанной реализации](symbols-0052.md#sym-51173)

Комментарий исходника

```
retrieve the control and the channel infos for that ControlRig/Section.
```

<a id="sym-52241"></a>

## FControlRigSpaceChannelHelpers::GetNumFloatChannels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 66 · prototype

```
int32 FControlRigSpaceChannelHelpers::GetNumFloatChannels(const ERigControlType InControlType)
```

[Разбор связанной реализации](symbols-0052.md#sym-51174)

Комментарий исходника

```
retrieve the number of float channels based on the control type.
```

<a id="sym-52242"></a>

## AddOrUpdateKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 70 · prototype

```
FKeyHandle AddOrUpdateKey(FMovieSceneControlRigSpaceChannel * Channel,UMovieSceneSection * SectionToKey,FFrameNumber Time,ISequencer & Sequencer,const FGuid & ObjectBindingID,FTrackInstancePropertyBindings * PropertyBindings)
```

[Разбор связанной реализации](symbols-0052.md#sym-51152)

Комментарий исходника

```
template specialization
```

<a id="sym-52243"></a>

## CanCreateKeyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 73 · prototype

```
bool CanCreateKeyEditor(const FMovieSceneControlRigSpaceChannel * Channel)
```

[Разбор связанной реализации](symbols-0052.md#sym-51153)

Комментарий исходника

```
Key editor overrides
```

<a id="sym-52244"></a>

## CreateKeyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 74 · prototype

```
TSharedRef<SWidget> CreateKeyEditor(const TMovieSceneChannelHandle<FMovieSceneControlRigSpaceChannel> & Channel,const UE::Sequencer::FCreateKeyEditorParams & Params)
```

[Разбор связанной реализации](symbols-0052.md#sym-51154)

<a id="sym-52245"></a>

## DrawKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 77 · prototype

```
void DrawKeys(FMovieSceneControlRigSpaceChannel * Channel,TArrayView<const FKeyHandle> InKeyHandles,const UMovieSceneSection * InOwner,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

[Разбор связанной реализации](symbols-0052.md#sym-51176)

Комментарий исходника

```
Key drawing overrides
```

<a id="sym-52246"></a>

## DrawExtra

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 78 · prototype

```
int32 DrawExtra(FMovieSceneControlRigSpaceChannel * Channel,const UMovieSceneSection * Owner,const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId)
```

[Разбор связанной реализации](symbols-0052.md#sym-51175)

<a id="sym-52247"></a>

## SupportsCurveEditorModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 89 · function

```
bool SupportsCurveEditorModels(const TMovieSceneChannelHandle<FMovieSceneControlRigSpaceChannel> & Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-52248"></a>

## CreateCurveEditorModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigSpaceChannelEditors.h, строка 90 · prototype

```
TUniquePtr<FCurveModel> CreateCurveEditorModel(const TMovieSceneChannelHandle<FMovieSceneControlRigSpaceChannel> & Channel,const UE::Sequencer::FCreateCurveEditorModelParams & Params)
```

[Разбор связанной реализации](symbols-0052.md#sym-51171)

<a id="sym-52249"></a>

## UControlRigThumbnailRenderer::CanVisualizeAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigThumbnailRenderer.h, строка 26 · prototype

```
bool UControlRigThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0047.md#sym-46025)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-52250"></a>

## UControlRigThumbnailRenderer::Draw

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigThumbnailRenderer.h, строка 27 · prototype

```
void UControlRigThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0047.md#sym-46027)

<a id="sym-52251"></a>

## UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/ControlRigThumbnailRenderer.h, строка 31 · prototype

```
void UControlRigThumbnailRenderer::AddAdditionalPreviewSceneContent(UObject * Object,UWorld * PreviewWorld)
```

[Разбор связанной реализации](symbols-0047.md#sym-46028)

Комментарий исходника

```
USkeletalMeshThumbnailRenderer implementation
```

<a id="sym-52252"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 65 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FTransform,FOnGetRigElementTransform,const FRigElementKey &,bool,bool)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FTransform,FOnGetRigElementTransform,const FRigElementKey &,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-52253"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 66 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnSetRigElementTransform,const FRigElementKey &,const FTransform &,bool)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetRigElementTransform,const FRigElementKey &,const FTransform &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-52254"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 67 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedPtr<FUICommandList>,FNewMenuCommandsDelegate)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<FUICommandList>,FNewMenuCommandsDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-52255"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 68 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FControlRigAddedOrRemoved,UControlRig *,bool)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigAddedOrRemoved,UControlRig *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-52256"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 69 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FControlRigSelected,UControlRig *,const FRigElementKey &,const bool)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigSelected,UControlRig *,const FRigElementKey &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-52257"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 70 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnControlRigVisibilityChanged,TArray<UControlRig * >)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControlRigVisibilityChanged,TArray<UControlRig * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-52258"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 71 · prototype

```
DECLARE_DELEGATE_RetVal(UToolMenu *,FOnGetContextMenu)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (UToolMenu *,FOnGetContextMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-52259"></a>

## UControlRigEditModeDelegateHelper::OnPoseInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 91 · prototype

```
void UControlRigEditModeDelegateHelper::OnPoseInitialized()
```

[Разбор связанной реализации](symbols-0047.md#sym-46123)

<a id="sym-52260"></a>

## UControlRigEditModeDelegateHelper::PostPoseUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 94 · prototype

```
void UControlRigEditModeDelegateHelper::PostPoseUpdate()
```

[Разбор связанной реализации](symbols-0047.md#sym-46124)

<a id="sym-52261"></a>

## UControlRigEditModeDelegateHelper::AddDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 96 · prototype

```
void UControlRigEditModeDelegateHelper::AddDelegates(USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46125)

<a id="sym-52262"></a>

## UControlRigEditModeDelegateHelper::RemoveDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 97 · prototype

```
void UControlRigEditModeDelegateHelper::RemoveDelegates()
```

[Разбор связанной реализации](symbols-0047.md#sym-46126)

<a id="sym-52263"></a>

## FDetailKeyFrameCacheAndHandler::FDetailKeyFrameCacheAndHandler

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 109 · function

```
FDetailKeyFrameCacheAndHandler::FDetailKeyFrameCacheAndHandler()
```

Передаёт управление UnsetDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает UnsetDelegates()
```

<a id="sym-52264"></a>

## FDetailKeyFrameCacheAndHandler::IsPropertyKeyable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 112 · prototype

```
bool FDetailKeyFrameCacheAndHandler::IsPropertyKeyable(const UClass * InObjectClass,const class IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46358)

Комментарий исходника

```
IDetailKeyframeHandler interface
```

<a id="sym-52265"></a>

## FDetailKeyFrameCacheAndHandler::IsPropertyKeyingEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 113 · prototype

```
bool FDetailKeyFrameCacheAndHandler::IsPropertyKeyingEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46359)

<a id="sym-52266"></a>

## FDetailKeyFrameCacheAndHandler::OnKeyPropertyClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 114 · prototype

```
void FDetailKeyFrameCacheAndHandler::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

[Разбор связанной реализации](symbols-0047.md#sym-46361)

<a id="sym-52267"></a>

## FDetailKeyFrameCacheAndHandler::IsPropertyAnimated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 115 · prototype

```
bool FDetailKeyFrameCacheAndHandler::IsPropertyAnimated(const class IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46360)

<a id="sym-52268"></a>

## FDetailKeyFrameCacheAndHandler::GetPropertyKeyedStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 116 · prototype

```
EPropertyKeyedStatus FDetailKeyFrameCacheAndHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46362)

<a id="sym-52269"></a>

## FDetailKeyFrameCacheAndHandler::OnGlobalTimeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 119 · prototype

```
void FDetailKeyFrameCacheAndHandler::OnGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0047.md#sym-46365)

Комментарий исходника

```
Delegates Resetting Cached Data
```

<a id="sym-52270"></a>

## FDetailKeyFrameCacheAndHandler::OnMovieSceneDataChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 120 · prototype

```
void FDetailKeyFrameCacheAndHandler::OnMovieSceneDataChanged(EMovieSceneDataChangeType)
```

[Разбор связанной реализации](symbols-0047.md#sym-46366)

<a id="sym-52271"></a>

## FDetailKeyFrameCacheAndHandler::OnChannelChangedWithTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 121 · prototype

```
void FDetailKeyFrameCacheAndHandler::OnChannelChangedWithTime(const TArray<FFrameNumber> &,const FMovieSceneChannelMetaData *,UMovieSceneSection *)
```

[Разбор связанной реализации](symbols-0047.md#sym-46367)

<a id="sym-52272"></a>

## FDetailKeyFrameCacheAndHandler::SetDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 123 · prototype

```
void FDetailKeyFrameCacheAndHandler::SetDelegates(TWeakPtr<ISequencer> & InWeakSequencer,FControlRigEditMode * InEditMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46363)

<a id="sym-52273"></a>

## FDetailKeyFrameCacheAndHandler::UnsetDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 124 · prototype

```
void FDetailKeyFrameCacheAndHandler::UnsetDelegates()
```

[Разбор связанной реализации](symbols-0047.md#sym-46364)

<a id="sym-52274"></a>

## FDetailKeyFrameCacheAndHandler::ResetCachedData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 125 · prototype

```
void FDetailKeyFrameCacheAndHandler::ResetCachedData()
```

[Разбор связанной реализации](symbols-0047.md#sym-46368)

<a id="sym-52275"></a>

## FDetailKeyFrameCacheAndHandler::UpdateIfDirty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 126 · prototype

```
void FDetailKeyFrameCacheAndHandler::UpdateIfDirty()
```

[Разбор связанной реализации](symbols-0047.md#sym-46369)

<a id="sym-52276"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 150 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FControlRigEditModeInteractionStartedEvent,FMultiControlRigElementSelection,InteractionKeys,EControlRigInteractionType,InteractionType)
```

Явное объявление · строки 150–150

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigEditModeInteractionStartedEvent,FMultiControlRigElementSelection,InteractionKeys,EControlRigInteractionType,InteractionType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-52277"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 151 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FControlRigEditModeInteractionEndedEvent,FMultiControlRigElementSelection,InteractionKeys)
```

Явное объявление · строки 151–151

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigEditModeInteractionEndedEvent,FMultiControlRigElementSelection,InteractionKeys). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-52278"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 152 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FControlRigEditModeInteractionUpdatedEvent,FMultiControlRigElementSelection,InteractionKeys,FControlRigInteractionTransformContext,TransformContext)
```

Явное объявление · строки 152–152

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigEditModeInteractionUpdatedEvent,FMultiControlRigElementSelection,InteractionKeys,FControlRigInteractionTransformContext,TransformContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-52279"></a>

## FControlRigEditMode::FControlRigEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 159 · prototype

```
UE_API FControlRigEditMode::FControlRigEditMode()
```

[Разбор связанной реализации](symbols-0047.md#sym-46127)

<a id="sym-52280"></a>

## FControlRigEditMode::~FControlRigEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 160 · prototype

```
UE_API FControlRigEditMode::~FControlRigEditMode()
```

[Разбор связанной реализации](symbols-0047.md#sym-46128)

<a id="sym-52281"></a>

## FControlRigEditMode::SetObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 164 · prototype

```
UE_API void FControlRigEditMode::SetObjects(UControlRig * InControlRig,UObject * BindingObject,const TWeakPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0047.md#sym-46131)

Комментарий исходника

```
Set the Control Rig Object to be active in the edit mode. You set both the Control Rig and a possible binding together with an optional Sequencer
This will remove all other control rigs present and should be called for stand alone editors, like the Control Rig Editor
```

<a id="sym-52282"></a>

## FControlRigEditMode::AddControlRigObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 167 · prototype

```
UE_API bool FControlRigEditMode::AddControlRigObject(UControlRig * InControlRig,const TWeakPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0047.md#sym-46130)

Комментарий исходника

```
Add a Control Rig object if it doesn't exist, will return true if it was added, false if it wasn't since it's already there. You can also set the Sequencer.
```

<a id="sym-52283"></a>

## FControlRigEditMode::RemoveControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 170 · prototype

```
UE_API void FControlRigEditMode::RemoveControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46318)

Комментарий исходника

```
Remove control rig
```

<a id="sym-52284"></a>

## FControlRigEditMode::ReplaceControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 173 · prototype

```
UE_API void FControlRigEditMode::ReplaceControlRig(UControlRig * OldControlRig,UControlRig * NewControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46287)

Комментарий исходника

```
Replace old Control Rig with the New Control Rig, perhaps from a recompile in the level editor
```

<a id="sym-52285"></a>

## FControlRigEditMode::IsInLevelEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 176 · prototype

```
UE_API bool FControlRigEditMode::IsInLevelEditor() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46132)

Комментарий исходника

```
This edit mode is re-used between the level editor and the asset editors (control rig editor etc.). Calling this indicates which context we are in
```

<a id="sym-52286"></a>

## FControlRigEditMode::AreEditingControlRigDirectly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 178 · function

```
bool FControlRigEditMode::AreEditingControlRigDirectly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–178

```
178 Возвращает false
```

<a id="sym-52287"></a>

## FControlRigEditMode::UsesToolkits

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 181 · prototype

```
UE_API bool FControlRigEditMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46135)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-52288"></a>

## FControlRigEditMode::Enter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 182 · prototype

```
UE_API void FControlRigEditMode::Enter()
```

[Разбор связанной реализации](symbols-0047.md#sym-46136)

<a id="sym-52289"></a>

## FControlRigEditMode::Exit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 183 · prototype

```
UE_API void FControlRigEditMode::Exit()
```

[Разбор связанной реализации](symbols-0047.md#sym-46139)

<a id="sym-52290"></a>

## FControlRigEditMode::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 184 · prototype

```
UE_API void FControlRigEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0047.md#sym-46140)

<a id="sym-52291"></a>

## FControlRigEditMode::Render

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 185 · prototype

```
UE_API void FControlRigEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0047.md#sym-46146)

<a id="sym-52292"></a>

## FControlRigEditMode::DrawHUD

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 186 · prototype

```
UE_API void FControlRigEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0047.md#sym-46150)

<a id="sym-52293"></a>

## FControlRigEditMode::EndTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 187 · prototype

```
UE_API bool FControlRigEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0047.md#sym-46152)

<a id="sym-52294"></a>

## FControlRigEditMode::StartTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 188 · prototype

```
UE_API bool FControlRigEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0047.md#sym-46151)

<a id="sym-52295"></a>

## FControlRigEditMode::BeginTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 189 · prototype

```
UE_API bool FControlRigEditMode::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0047.md#sym-46153)

<a id="sym-52296"></a>

## FControlRigEditMode::EndTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 190 · prototype

```
UE_API bool FControlRigEditMode::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0047.md#sym-46154)

<a id="sym-52297"></a>

## FControlRigEditMode::HandleClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 191 · prototype

```
UE_API bool FControlRigEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0047.md#sym-46165)

<a id="sym-52298"></a>

## FControlRigEditMode::BoxSelect

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 192 · prototype

```
UE_API bool FControlRigEditMode::BoxSelect(FBox & InBox,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0047.md#sym-46168)

<a id="sym-52299"></a>

## FControlRigEditMode::FrustumSelect

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 193 · prototype

```
UE_API bool FControlRigEditMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0047.md#sym-46169)

<a id="sym-52300"></a>

## FControlRigEditMode::SelectNone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 194 · prototype

```
UE_API void FControlRigEditMode::SelectNone()
```

[Разбор связанной реализации](symbols-0047.md#sym-46170)

<a id="sym-52301"></a>

## FControlRigEditMode::InputDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 195 · prototype

```
UE_API bool FControlRigEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0047.md#sym-46173)

<a id="sym-52302"></a>

## FControlRigEditMode::UsesTransformWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 196 · prototype

```
UE_API bool FControlRigEditMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46158)

<a id="sym-52303"></a>

## FControlRigEditMode::GetPivotForOrbit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 197 · prototype

```
UE_API bool FControlRigEditMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46161)

<a id="sym-52304"></a>

## FControlRigEditMode::UsesTransformWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 198 · prototype

```
UE_API bool FControlRigEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46159)

<a id="sym-52305"></a>

## FControlRigEditMode::GetWidgetLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 199 · prototype

```
UE_API FVector FControlRigEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46160)

<a id="sym-52306"></a>

## FControlRigEditMode::GetCustomDrawingCoordinateSystem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 200 · prototype

```
UE_API bool FControlRigEditMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46162)

<a id="sym-52307"></a>

## FControlRigEditMode::GetCustomInputCoordinateSystem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 201 · prototype

```
UE_API bool FControlRigEditMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0047.md#sym-46163)

<a id="sym-52308"></a>

## FControlRigEditMode::ShouldDrawWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 202 · prototype

```
UE_API bool FControlRigEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46177)

<a id="sym-52309"></a>

## FControlRigEditMode::IsCompatibleWith

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 203 · prototype

```
UE_API bool FControlRigEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46178)

<a id="sym-52310"></a>

## FControlRigEditMode::GetCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 204 · prototype

```
UE_API bool FControlRigEditMode::GetCursor(EMouseCursor::Type & OutCursor) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46164)

<a id="sym-52311"></a>

## FControlRigEditMode::MouseMove

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 205 · prototype

```
UE_API bool FControlRigEditMode::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-0047.md#sym-46253)

<a id="sym-52312"></a>

## FControlRigEditMode::MouseEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 206 · prototype

```
UE_API bool FControlRigEditMode::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-0047.md#sym-46256)

<a id="sym-52313"></a>

## FControlRigEditMode::MouseLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 207 · prototype

```
UE_API bool FControlRigEditMode::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0047.md#sym-46257)

<a id="sym-52314"></a>

## FControlRigEditMode::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 208 · prototype

```
UE_API void FControlRigEditMode::PostUndo()
```

[Разбор связанной реализации](symbols-0047.md#sym-46266)

<a id="sym-52315"></a>

## FControlRigEditMode::GetActionDragDuplicate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 209 · prototype

```
EEditAction::Type FControlRigEditMode::GetActionDragDuplicate()
```

[Разбор связанной реализации](symbols-0047.md#sym-46268)

<a id="sym-52316"></a>

## FControlRigEditMode::GetCameraTarget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 212 · function

```
bool FControlRigEditMode::GetCameraTarget(FSphere & OutTarget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–212

```
212 Возвращает false
```

<a id="sym-52317"></a>

## FControlRigEditMode::GetAnimPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 213 · function

```
class:IPersonaPreviewScene & FControlRigEditMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 213–213

```
213 Вызывает check(false)
213 Возвращает *(IPersonaPreviewScene*)this
```

<a id="sym-52318"></a>

## FControlRigEditMode::GetOnScreenDebugInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 214 · function

```
void FControlRigEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-52319"></a>

## FControlRigEditMode::AddReferencedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 217 · prototype

```
UE_API void FControlRigEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0047.md#sym-46179)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-52320"></a>

## FControlRigEditMode::RefreshObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 220 · prototype

```
UE_API void FControlRigEditMode::RefreshObjects()
```

[Разбор связанной реализации](symbols-0047.md#sym-46191)

Комментарий исходника

```
Refresh our internal object list (they may have changed)
```

<a id="sym-52321"></a>

## FControlRigEditMode::GetEditModeFromWorldContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 223 · prototype

```
UE_API FControlRigEditMode * FControlRigEditMode::GetEditModeFromWorldContext(UWorld * InWorldContext)
```

[Разбор связанной реализации](symbols-0047.md#sym-46277)

Комментарий исходника

```
Find the edit mode corresponding to the specified world context
```

<a id="sym-52322"></a>

## FControlRigEditMode::OnGetRigElementTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 226 · function

```
FOnGetRigElementTransform & FControlRigEditMode::OnGetRigElementTransform()
```

Границы Ctags · строки 226–226

```
226 Возвращает OnGetRigElementTransformDelegate
```

<a id="sym-52323"></a>

## FControlRigEditMode::OnSetRigElementTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 227 · function

```
FOnSetRigElementTransform & FControlRigEditMode::OnSetRigElementTransform()
```

Границы Ctags · строки 227–227

```
227 Возвращает OnSetRigElementTransformDelegate
```

<a id="sym-52324"></a>

## FControlRigEditMode::OnGetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 230 · function

```
FOnGetContextMenu & FControlRigEditMode::OnGetContextMenu()
```

Границы Ctags · строки 230–230

```
230 Возвращает OnGetContextMenuDelegate
```

<a id="sym-52325"></a>

## FControlRigEditMode::OnContextMenuCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 231 · function

```
FNewMenuCommandsDelegate & FControlRigEditMode::OnContextMenuCommands()
```

Границы Ctags · строки 231–231

```
231 Возвращает OnContextMenuCommandsDelegate
```

<a id="sym-52326"></a>

## FControlRigEditMode::OnAnimSystemInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 232 · function

```
FSimpleMulticastDelegate & FControlRigEditMode::OnAnimSystemInitialized()
```

Границы Ctags · строки 232–232

```
232 Возвращает OnAnimSystemInitializedDelegate
```

<a id="sym-52327"></a>

## FControlRigEditMode::OnControlRigAddedOrRemoved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 235 · function

```
FControlRigAddedOrRemoved & FControlRigEditMode::OnControlRigAddedOrRemoved()
```

Границы Ctags · строки 235–235

```
235 Возвращает OnControlRigAddedOrRemovedDelegate
```

<a id="sym-52328"></a>

## FControlRigEditMode::OnControlRigSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 238 · function

```
FControlRigSelected & FControlRigEditMode::OnControlRigSelected()
```

Границы Ctags · строки 238–238

```
238 Возвращает OnControlRigSelectedDelegate
```

<a id="sym-52329"></a>

## FControlRigEditMode::OnControlRigVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 241 · function

```
FOnControlRigVisibilityChanged & FControlRigEditMode::OnControlRigVisibilityChanged()
```

Границы Ctags · строки 241–241

```
241 Возвращает OnControlRigVisibilityChangedDelegate
```

<a id="sym-52330"></a>

## FControlRigEditMode::OnGizmoInteractionStarted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 244 · function

```
FControlRigEditModeInteractionStartedEvent & FControlRigEditMode::OnGizmoInteractionStarted()
```

Границы Ctags · строки 244–244

```
244 Возвращает OnGizmoInteractionStartedDelegate
```

<a id="sym-52331"></a>

## FControlRigEditMode::OnControlRigShapeActorsRecreated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 247 · function

```
FSimpleMulticastDelegate & FControlRigEditMode::OnControlRigShapeActorsRecreated()
```

Границы Ctags · строки 247–247

```
247 Возвращает OnControlRigShapeActorsRecreatedDelegate
```

<a id="sym-52332"></a>

## FControlRigEditMode::OnGizmoInteractionEnded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 250 · function

```
FControlRigEditModeInteractionEndedEvent & FControlRigEditMode::OnGizmoInteractionEnded()
```

Границы Ctags · строки 250–250

```
250 Возвращает OnGizmoInteractionEndedDelegate
```

<a id="sym-52333"></a>

## FControlRigEditMode::OnGizmoInteractionPreUpdated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 253 · function

```
FControlRigEditModeInteractionUpdatedEvent & FControlRigEditMode::OnGizmoInteractionPreUpdated()
```

Границы Ctags · строки 253–253

```
253 Возвращает OnGizmoInteractionPreUpdatedDelegate
```

<a id="sym-52334"></a>

## FControlRigEditMode::OnGizmoInteractionPostUpdated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 255 · function

```
FControlRigEditModeInteractionUpdatedEvent & FControlRigEditMode::OnGizmoInteractionPostUpdated()
```

Границы Ctags · строки 255–255

```
255 Возвращает OnGizmoInteractionPostUpdatedDelegate
```

<a id="sym-52335"></a>

## FControlRigEditMode::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 258 · prototype

```
UE_API void FControlRigEditMode::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0047.md#sym-46288)

Комментарий исходника

```
callback that gets called when rig element is selected in other view
```

<a id="sym-52336"></a>

## FControlRigEditMode::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 259 · prototype

```
UE_API void FControlRigEditMode::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0047.md#sym-46289)

<a id="sym-52337"></a>

## FControlRigEditMode::OnControlModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 260 · prototype

```
UE_API void FControlRigEditMode::OnControlModified(UControlRig * Subject,FRigControlElement * InControlElement,const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0047.md#sym-46291)

<a id="sym-52338"></a>

## FControlRigEditMode::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 261 · prototype

```
UE_API void FControlRigEditMode::OnPreConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0047.md#sym-46292)

<a id="sym-52339"></a>

## FControlRigEditMode::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 262 · prototype

```
UE_API void FControlRigEditMode::OnPostConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0047.md#sym-46293)

<a id="sym-52340"></a>

## FControlRigEditMode::CanRemoveFromPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 266 · prototype

```
UE_API bool FControlRigEditMode::CanRemoveFromPreviewScene(const USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46192)

Комментарий исходника

```
return true if it can be removed from preview scene 
- this is to ensure preview scene doesn't remove shape actors
```

<a id="sym-52341"></a>

## FControlRigEditMode::GetCommandBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 268 · function

```
TSharedPtr<FUICommandList> FControlRigEditMode::GetCommandBindings() const
```

AST · строки 268–268

```
268 Возвращает CommandBindings
```

<a id="sym-52342"></a>

## FControlRigEditMode::RequestToRecreateControlShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 272 · prototype

```
UE_API void FControlRigEditMode::RequestToRecreateControlShapeActors(UControlRig * ControlRig=nullptr)
```

[Разбор связанной реализации](symbols-0047.md#sym-46271)

Комментарий исходника

```
Requests to recreate the shape actors in the next tick. Will recreate only the ones for the specified
Control Rig, otherwise will recreate all of them
```

<a id="sym-52343"></a>

## FControlRigEditMode::ValidControlTypeMask

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 274 · function

```
uint32 FControlRigEditMode::ValidControlTypeMask()
```

Возвращает результат FRigElementTypeHelper::ToMask с аргументами ERigElementType::Control. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает FRigElementTypeHelper::ToMask(ERigElementType::Control)
```

<a id="sym-52344"></a>

## FControlRigEditMode::ShowControlRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 280 · prototype

```
UE_API void FControlRigEditMode::ShowControlRigControls(UControlRig * InControlRig,const TSet<FString> & Names,bool bVal)
```

[Разбор связанной реализации](symbols-0047.md#sym-46270)

Комментарий исходника

```
show or hide the specified Controls on this Control Rig;
```

<a id="sym-52345"></a>

## FControlRigEditMode::ClearOutHidden

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 281 · prototype

```
UE_API void FControlRigEditMode::ClearOutHidden(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46269)

<a id="sym-52346"></a>

## FControlRigEditMode::GetTransformSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 285 · prototype

```
UE_API EControlRigInteractionTransformSpace FControlRigEditMode::GetTransformSpace() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46196)

<a id="sym-52347"></a>

## FControlRigEditMode::GetControlShapeFromControlName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 289 · prototype

```
UE_API AControlRigShapeActor * FControlRigEditMode::GetControlShapeFromControlName(UControlRig * InControlRig,const FName & InControlName) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46311)

Комментарий исходника

```
Get the node name from the property path
```

<a id="sym-52348"></a>

## FControlRigEditMode::SetObjects_Internal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 292 · prototype

```
UE_API void FControlRigEditMode::SetObjects_Internal()
```

[Разбор связанной реализации](symbols-0047.md#sym-46134)

Комментарий исходника

```
Helper function: set ControlRigs array to the details panel
```

<a id="sym-52349"></a>

## FControlRigEditMode::SetUpDetailPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 295 · prototype

```
UE_API void FControlRigEditMode::SetUpDetailPanel() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46133)

Комментарий исходника

```
Set up Details Panel based upon Selected Objects
```

<a id="sym-52350"></a>

## FControlRigEditMode::UpdatePivotTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 298 · prototype

```
UE_API void FControlRigEditMode::UpdatePivotTransforms()
```

[Разбор связанной реализации](symbols-0047.md#sym-46200)

Комментарий исходника

```
Updates cached pivot transforms
```

<a id="sym-52351"></a>

## FControlRigEditMode::ComputePivotFromEditedShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 299 · prototype

```
UE_API bool FControlRigEditMode::ComputePivotFromEditedShape(UControlRig * InControlRig,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46194)

<a id="sym-52352"></a>

## FControlRigEditMode::ComputePivotFromShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 300 · prototype

```
UE_API bool FControlRigEditMode::ComputePivotFromShapeActors(UControlRig * InControlRig,const bool bEachLocalSpace,const EControlRigInteractionTransformSpace InSpace,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46198)

<a id="sym-52353"></a>

## FControlRigEditMode::ComputePivotFromElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 301 · prototype

```
UE_API bool FControlRigEditMode::ComputePivotFromElements(UControlRig * InControlRig,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46199)

<a id="sym-52354"></a>

## FControlRigEditMode::GetPivotOrientation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 302 · prototype

```
UE_API FTransform FControlRigEditMode::GetPivotOrientation(const FRigElementKey & InControlKey,const UControlRig * InControlRig,URigHierarchy * InHierarchy,const EControlRigInteractionTransformSpace InSpace,const FTransform & InComponentTransform) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46197)

<a id="sym-52355"></a>

## FControlRigEditMode::GetCoordSystemSpace

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 305 · prototype

```
UE_API ECoordSystem FControlRigEditMode::GetCoordSystemSpace() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46193)

Комментарий исходника

```
Get the current coordinate system space
```

<a id="sym-52356"></a>

## FControlRigEditMode::HandleSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 308 · prototype

```
UE_API void FControlRigEditMode::HandleSelectionChanged()
```

[Разбор связанной реализации](symbols-0047.md#sym-46204)

Комментарий исходника

```
Handle selection internally
```

<a id="sym-52357"></a>

## FControlRigEditMode::ToggleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 311 · prototype

```
UE_API void FControlRigEditMode::ToggleManipulators()
```

[Разбор связанной реализации](symbols-0047.md#sym-46227)

Комментарий исходника

```
Toggles visibility of acive control rig shapes in the viewport
```

<a id="sym-52358"></a>

## FControlRigEditMode::ToggleAllManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 314 · prototype

```
UE_API void FControlRigEditMode::ToggleAllManipulators()
```

[Разбор связанной реализации](symbols-0047.md#sym-46231)

Комментарий исходника

```
Toggles visibility of all  control rig shapes in the viewport
```

<a id="sym-52359"></a>

## FControlRigEditMode::AreControlsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 317 · prototype

```
UE_API bool FControlRigEditMode::AreControlsVisible() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46244)

Комментарий исходника

```
Returns true if all control rig shapes are visible in the viewport
```

<a id="sym-52360"></a>

## FControlRigEditMode::HandleBeginTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 319 · prototype

```
UE_API bool FControlRigEditMode::HandleBeginTransform(const FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0047.md#sym-46155)

<a id="sym-52361"></a>

## FControlRigEditMode::HandleEndTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 320 · prototype

```
UE_API bool FControlRigEditMode::HandleEndTransform(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0047.md#sym-46157)

<a id="sym-52362"></a>

## FControlRigEditMode::IsDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 323 · prototype

```
UE_API bool FControlRigEditMode::IsDisplayControlsEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46233)

<a id="sym-52363"></a>

## FControlRigEditMode::ToggleDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 324 · prototype

```
UE_API void FControlRigEditMode::ToggleDisplayControlsEnabled()
```

[Разбор связанной реализации](symbols-0047.md#sym-46234)

<a id="sym-52364"></a>

## FControlRigEditMode::IsControlsAsOverlayEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 326 · prototype

```
UE_API bool FControlRigEditMode::IsControlsAsOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46235)

<a id="sym-52365"></a>

## FControlRigEditMode::ToggleControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 327 · prototype

```
UE_API void FControlRigEditMode::ToggleControlsAsOverlay()
```

[Разбор связанной реализации](symbols-0047.md#sym-46236)

<a id="sym-52366"></a>

## FControlRigEditMode::IsDisplayNullsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 329 · prototype

```
UE_API bool FControlRigEditMode::IsDisplayNullsEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46237)

<a id="sym-52367"></a>

## FControlRigEditMode::ToggleDisplayNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 330 · prototype

```
UE_API void FControlRigEditMode::ToggleDisplayNulls()
```

[Разбор связанной реализации](symbols-0047.md#sym-46238)

<a id="sym-52368"></a>

## FControlRigEditMode::IsDisplaySocketsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 332 · prototype

```
UE_API bool FControlRigEditMode::IsDisplaySocketsEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46239)

<a id="sym-52369"></a>

## FControlRigEditMode::ToggleDisplaySockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 333 · prototype

```
UE_API void FControlRigEditMode::ToggleDisplaySockets()
```

[Разбор связанной реализации](symbols-0047.md#sym-46240)

<a id="sym-52370"></a>

## FControlRigEditMode::IsDisplayAxesOnSelectionEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 335 · prototype

```
UE_API bool FControlRigEditMode::IsDisplayAxesOnSelectionEnabled() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46241)

<a id="sym-52371"></a>

## FControlRigEditMode::ToggleDisplayAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 336 · prototype

```
UE_API void FControlRigEditMode::ToggleDisplayAxesOnSelection()
```

[Разбор связанной реализации](symbols-0047.md#sym-46242)

<a id="sym-52372"></a>

## FControlRigEditMode::GetAxesOnSelectionScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 338 · prototype

```
UE_API float FControlRigEditMode::GetAxesOnSelectionScale() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46243)

<a id="sym-52373"></a>

## FControlRigEditMode::ToggleModuleManipulators

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 341 · prototype

```
UE_API void FControlRigEditMode::ToggleModuleManipulators()
```

[Разбор связанной реализации](symbols-0047.md#sym-46228)

Комментарий исходника

```
Toggles visibility of acive control rig shapes inside the selected module in the viewport
```

<a id="sym-52374"></a>

## FControlRigEditMode::OpenPoseLibraryTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 344 · prototype

```
UE_API void FControlRigEditMode::OpenPoseLibraryTab()
```

[Разбор связанной реализации](symbols-0047.md#sym-46229)

Комментарий исходника

```
Opens the Control Rig Pose Library panel
```

<a id="sym-52375"></a>

## FControlRigEditMode::ClosePoseLibraryTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 347 · prototype

```
UE_API void FControlRigEditMode::ClosePoseLibraryTab()
```

[Разбор связанной реализации](symbols-0047.md#sym-46230)

Комментарий исходника

```
Closes the Control Rig Pose Library panel
```

<a id="sym-52376"></a>

## FControlRigEditMode::ClearSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 350 · prototype

```
UE_API void FControlRigEditMode::ClearSelection()
```

[Разбор связанной реализации](symbols-0047.md#sym-46210)

Комментарий исходника

```
Clear Selection
```

<a id="sym-52377"></a>

## FControlRigEditMode::FrameSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 353 · prototype

```
UE_API void FControlRigEditMode::FrameSelection()
```

[Разбор связанной реализации](symbols-0047.md#sym-46211)

Комментарий исходника

```
Frame to current Control Selection
```

<a id="sym-52378"></a>

## FControlRigEditMode::FrameItems

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 356 · prototype

```
UE_API void FControlRigEditMode::FrameItems(const TArray<FRigElementKey> & InItems)
```

[Разбор связанной реализации](symbols-0047.md#sym-46212)

Комментарий исходника

```
Frame a list of provided items
```

<a id="sym-52379"></a>

## FControlRigEditMode::SetAnimLayerPassthroughKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 359 · prototype

```
UE_API void FControlRigEditMode::SetAnimLayerPassthroughKey()
```

[Разбор связанной реализации](symbols-0047.md#sym-46216)

Комментарий исходника

```
Sets Passthrough Key on selected anim layers
```

<a id="sym-52380"></a>

## FControlRigEditMode::SelectAnimLayerWeightChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 362 · prototype

```
UE_API void FControlRigEditMode::SelectAnimLayerWeightChannel()
```

[Разбор связанной реализации](symbols-0047.md#sym-46217)

Комментарий исходника

```
Select weight channel on selected anim layers
```

<a id="sym-52381"></a>

## FControlRigEditMode::SelectMirroredControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 365 · prototype

```
UE_API void FControlRigEditMode::SelectMirroredControls()
```

[Разбор связанной реализации](symbols-0047.md#sym-46345)

Комментарий исходника

```
Select Mirrored Controls on Current Selection
```

<a id="sym-52382"></a>

## FControlRigEditMode::AddMirroredControlsToSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 368 · prototype

```
UE_API void FControlRigEditMode::AddMirroredControlsToSelection()
```

[Разбор связанной реализации](symbols-0047.md#sym-46346)

Комментарий исходника

```
Select Mirrored Controls on Current Selection, keeping current selection
```

<a id="sym-52383"></a>

## FControlRigEditMode::MirrorSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 371 · prototype

```
UE_API void FControlRigEditMode::MirrorSelectedControls()
```

[Разбор связанной реализации](symbols-0047.md#sym-46347)

Комментарий исходника

```
Put Selected Controls To Mirrored Pose
```

<a id="sym-52384"></a>

## FControlRigEditMode::MirrorUnselectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 374 · prototype

```
UE_API void FControlRigEditMode::MirrorUnselectedControls()
```

[Разбор связанной реализации](symbols-0047.md#sym-46348)

Комментарий исходника

```
Put Unselected Controls To Mirrored Pose
```

<a id="sym-52385"></a>

## FControlRigEditMode::SelectAllControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 377 · prototype

```
UE_API void FControlRigEditMode::SelectAllControls()
```

[Разбор связанной реализации](symbols-0047.md#sym-46349)

Комментарий исходника

```
Select All Controls
```

<a id="sym-52386"></a>

## FControlRigEditMode::SavePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 382 · prototype

```
UE_API void FControlRigEditMode::SavePose(int32 PoseNum=0)
```

[Разбор связанной реализации](symbols-0047.md#sym-46350)

Комментарий исходника

```
Save a pose of selected controls
```

<a id="sym-52387"></a>

## FControlRigEditMode::SelectPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 385 · prototype

```
UE_API void FControlRigEditMode::SelectPose(bool bDoMirror,int32 PoseNum=0)
```

[Разбор связанной реализации](symbols-0047.md#sym-46351)

Комментарий исходника

```
Select controls in saved pose
```

<a id="sym-52388"></a>

## FControlRigEditMode::PastePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 388 · prototype

```
UE_API void FControlRigEditMode::PastePose(bool bDoMirror,int32 PoseNum=0)
```

[Разбор связанной реализации](symbols-0047.md#sym-46352)

Комментарий исходника

```
Paste saved pose
```

<a id="sym-52389"></a>

## FControlRigEditMode::OpenSpacePickerWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 391 · prototype

```
UE_API void FControlRigEditMode::OpenSpacePickerWidget()
```

[Разбор связанной реализации](symbols-0047.md#sym-46221)

Комментарий исходника

```
Opens up the space picker widget
```

<a id="sym-52390"></a>

## FControlRigEditMode::ZeroTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 394 · prototype

```
UE_API void FControlRigEditMode::ZeroTransforms(bool bSelectionOnly,bool bIncludeChannels=true,UControlRig * InControlRig=nullptr)
```

[Разбор связанной реализации](symbols-0047.md#sym-46248)

Комментарий исходника

```
Reset Transforms to Default(which may not be zero if initial values are present
```

<a id="sym-52391"></a>

## FControlRigEditMode::InvertInputPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 397 · prototype

```
UE_API void FControlRigEditMode::InvertInputPose(bool bSelectionOnly,bool bIncludeChannels=true)
```

[Разбор связанной реализации](symbols-0047.md#sym-46251)

Комментарий исходника

```
Invert Input Pose, this will set layered controls rigs to default pose, for non-layered same as ZeroTransforms
```

<a id="sym-52392"></a>

## FControlRigEditMode::ZeroTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 400 · prototype

```
UE_API void FControlRigEditMode::ZeroTransforms(UControlRig * ControlRig,const FRigControlModifiedContext & Context,bool bSelectionOnly,bool bIncludeChannels)
```

[Разбор связанной реализации](symbols-0047.md#sym-46249)

Комментарий исходника

```
Reset Transforms for this Control Rig Controls based upon selection and channel states
```

<a id="sym-52393"></a>

## FControlRigEditMode::InvertInputPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 403 · prototype

```
UE_API void FControlRigEditMode::InvertInputPose(UControlRig * ControlRig,const FRigControlModifiedContext & Context,bool bSelectionOnly,bool bIncludeChannels)
```

[Разбор связанной реализации](symbols-0047.md#sym-46252)

Комментарий исходника

```
Invert Input Pose for this Control Rig Controls based upon selection and channel states
```

<a id="sym-52394"></a>

## FControlRigEditMode::ToggleMotionTrails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 406 · prototype

```
UE_API void FControlRigEditMode::ToggleMotionTrails()
```

[Разбор связанной реализации](symbols-0047.md#sym-46225)

Комментарий исходника

```
Toggle Motion Trail Mode
```

<a id="sym-52395"></a>

## FControlRigEditMode::TogglePivotMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 409 · prototype

```
UE_API void FControlRigEditMode::TogglePivotMode()
```

[Разбор связанной реализации](symbols-0047.md#sym-46224)

Комментарий исходника

```
Toggle Pivot Mode
```

<a id="sym-52396"></a>

## FControlRigEditMode::IsolateLinkedAnimTracksForAllBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 412 · prototype

```
UE_API void FControlRigEditMode::IsolateLinkedAnimTracksForAllBindings(bool bIsolate)
```

[Разбор связанной реализации](symbols-0047.md#sym-46207)

Комментарий исходника

```
Isolate or un-isolate linked anim tracks for every binding in the current Sequencer
```

<a id="sym-52397"></a>

## FControlRigEditMode::OpenTabMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 417 · prototype

```
void FControlRigEditMode::OpenTabMenu()
```

[Разбор связанной реализации](symbols-0047.md#sym-46218)

Комментарий исходника

```
Opens the space picker or a contextual menu with the picker and utility actions if any.
```

<a id="sym-52398"></a>

## FControlRigEditMode::CanFrameSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 420 · prototype

```
UE_API bool FControlRigEditMode::CanFrameSelection()
```

[Разбор связанной реализации](symbols-0047.md#sym-46209)

Комментарий исходника

```
Whether or not we should Frame Selection or not
```

<a id="sym-52399"></a>

## FControlRigEditMode::RegisterPendingFocusMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 426 · prototype

```
UE_API void FControlRigEditMode::RegisterPendingFocusMode()
```

[Разбор связанной реализации](symbols-0047.md#sym-46258)

Комментарий исходника

```
Pending focus cvar binding functions to enable/disable pending focus mode
```

<a id="sym-52400"></a>

## FControlRigEditMode::UnregisterPendingFocusMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 427 · prototype

```
UE_API void FControlRigEditMode::UnregisterPendingFocusMode()
```

[Разбор связанной реализации](symbols-0047.md#sym-46260)

<a id="sym-52401"></a>

## FControlRigEditMode::SetSequencerDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 431 · prototype

```
UE_API void FControlRigEditMode::SetSequencerDelegates(const TWeakPtr<ISequencer> & InWeakSequencer)
```

[Разбор связанной реализации](symbols-0047.md#sym-46261)

Комментарий исходника

```
Listen to sequencer and optimize notifications and performances when playing.
```

<a id="sym-52402"></a>

## FControlRigEditMode::UnsetSequencerDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 432 · prototype

```
UE_API void FControlRigEditMode::UnsetSequencerDelegates() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46263)

<a id="sym-52403"></a>

## FControlRigEditMode::UpdateSequencerStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 433 · prototype

```
UE_API void FControlRigEditMode::UpdateSequencerStatus()
```

[Разбор связанной реализации](symbols-0047.md#sym-46264)

<a id="sym-52404"></a>

## FControlRigEditMode::ToggleControlShapeTransformEdit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 439 · prototype

```
UE_API void FControlRigEditMode::ToggleControlShapeTransformEdit()
```

[Разбор связанной реализации](symbols-0047.md#sym-46214)

Комментарий исходника

```
Toggle Shape Transform Edit
```

<a id="sym-52405"></a>

## FControlRigEditMode::GetToggleControlShapeTransformEditHotKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 444 · prototype

```
UE_API FText FControlRigEditMode::GetToggleControlShapeTransformEditHotKey() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46226)

Комментарий исходника

```
The hotkey text is passed to a viewport notification to inform users how to toggle shape edit
```

<a id="sym-52406"></a>

## FControlRigEditMode::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 447 · prototype

```
UE_API void FControlRigEditMode::BindCommands()
```

[Разбор связанной реализации](symbols-0047.md#sym-46206)

Комментарий исходника

```
Bind our keyboard commands
```

<a id="sym-52407"></a>

## FControlRigEditMode::RecreateControlShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 450 · prototype

```
UE_API void FControlRigEditMode::RecreateControlShapeActors()
```

[Разбор связанной реализации](symbols-0047.md#sym-46274)

Комментарий исходника

```
It creates if it doesn't have it
```

<a id="sym-52408"></a>

## FControlRigEditMode::ShapeSelectionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 453 · prototype

```
UE_API bool FControlRigEditMode::ShapeSelectionOverride(const UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46278)

Комментарий исходника

```
Let the preview scene know how we want to select components
```

<a id="sym-52409"></a>

## FControlRigEditMode::GetSpacePickerManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 467 · prototype

```
UE::ControlRigEditor::FRigFloatingSpacePickerManager & FControlRigEditMode::GetSpacePickerManager()
```

[Разбор связанной реализации](symbols-0047.md#sym-46222)

Комментарий исходника

```
Lazy creation of the picker manager.
```

<a id="sym-52410"></a>

## FControlRigEditMode::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 494 · prototype

```
UE_API void FControlRigEditMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0047.md#sym-46279)

Комментарий исходника

```
Called from the editor when a blueprint object replacement has occurred
```

<a id="sym-52411"></a>

## FControlRigEditMode::CopyControlsVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 497 · prototype

```
UE_API void FControlRigEditMode::CopyControlsVisibility(const UControlRig * SourceRig,UControlRig * TargetRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46280)

Комментарий исходника

```
Copy control visibility from the source rig (and its modules if necessary) to the target rig
```

<a id="sym-52412"></a>

## FControlRigEditMode::IsTransformDelegateAvailable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 500 · prototype

```
UE_API bool FControlRigEditMode::IsTransformDelegateAvailable() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46281)

Комментарий исходника

```
Return true if transform setter/getter delegates are available
```

<a id="sym-52413"></a>

## FControlRigEditMode::GetSelectedRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 527 · prototype

```
UE_API TArray<FRigElementKey> FControlRigEditMode::GetSelectedRigElements() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46187)

Комментарий исходника

```
GetSelectedRigElements, if InControlRig is nullptr get the first one
```

<a id="sym-52414"></a>

## FControlRigEditMode::GetSelectedRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 528 · prototype

```
UE_API TArray<FRigElementKey> FControlRigEditMode::GetSelectedRigElements(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46188)

<a id="sym-52415"></a>

## FControlRigEditMode::GetRigElementsForSettingTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 531 · prototype

```
UE_API TArray<FRigElementKey> FControlRigEditMode::GetRigElementsForSettingTransforms(UControlRig * InControlRig,bool bSelectionOnly,bool bIncludeChannels)
```

[Разбор связанной реализации](symbols-0047.md#sym-46245)

Комментарий исходника

```
Get the rig elements, based upon the selection or if it's a channel, also will do internal additive filters(like no bools)
```

<a id="sym-52416"></a>

## FControlRigEditMode::IsControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 549 · prototype

```
UE_API bool FControlRigEditMode::IsControlSelected(const bool bUseShapes=false) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46208)

Комментарий исходника

```
Utility functions for UI/Some other viewport manipulation
```

<a id="sym-52417"></a>

## FControlRigEditMode::AreRigElementSelectedAndMovable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 550 · prototype

```
UE_API bool FControlRigEditMode::AreRigElementSelectedAndMovable(UControlRig * InControlRig) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46283)

<a id="sym-52418"></a>

## FControlRigEditMode::OpenContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 553 · prototype

```
UE_API void FControlRigEditMode::OpenContextMenu(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0047.md#sym-46166)

Комментарий исходника

```
Set initial transform handlers
```

<a id="sym-52419"></a>

## FControlRigEditMode::GetInteractionDependencies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 563 · prototype

```
UE_API UE::ControlRigEditMode::FInteractionDependencyCache & FControlRigEditMode::GetInteractionDependencies(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46357)

Комментарий исходника

```
Returns the interaction dependencies of that ControlRig.
```

<a id="sym-52420"></a>

## FControlRigEditMode::ClearRigElementSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 567 · prototype

```
UE_API void FControlRigEditMode::ClearRigElementSelection(uint32 InTypes)
```

[Разбор связанной реализации](symbols-0047.md#sym-46180)

Комментарий исходника

```
Clear all selected RigElements
```

<a id="sym-52421"></a>

## FControlRigEditMode::SetRigElementSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 570 · prototype

```
UE_API void FControlRigEditMode::SetRigElementSelection(UControlRig * ControlRig,ERigElementType Type,const FName & InRigElementName,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46183)

Комментарий исходника

```
Set a RigElement's selection state
```

<a id="sym-52422"></a>

## FControlRigEditMode::SetRigElementSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 573 · prototype

```
UE_API void FControlRigEditMode::SetRigElementSelection(UControlRig * ControlRig,ERigElementType Type,const TArray<FName> & InRigElementNames,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46184)

Комментарий исходника

```
Set multiple RigElement's selection states
```

<a id="sym-52423"></a>

## FControlRigEditMode::AreRigElementsSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 576 · prototype

```
UE_API bool FControlRigEditMode::AreRigElementsSelected(uint32 InTypes,UControlRig * InControlRig) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46189)

Комментарий исходника

```
Check if any RigElements are selected
```

<a id="sym-52424"></a>

## FControlRigEditMode::GetAllSelectedControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 579 · prototype

```
UE_API void FControlRigEditMode::GetAllSelectedControls(TMap<UControlRig *,TArray<FRigElementKey>> & OutSelectedControls) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46215)

Комментарий исходника

```
Get all of the selected Controls
```

<a id="sym-52425"></a>

## FControlRigEditMode::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 582 · prototype

```
UE_API TArrayView<const TWeakObjectPtr<UControlRig>> FControlRigEditMode::GetControlRigs() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46314)

Комментарий исходника

```
Get all of the ControlRigs, maybe not valid anymore
```

<a id="sym-52426"></a>

## FControlRigEditMode::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 583 · prototype

```
UE_API TArrayView<TWeakObjectPtr<UControlRig>> FControlRigEditMode::GetControlRigs()
```

[Разбор связанной реализации](symbols-0047.md#sym-46315)

<a id="sym-52427"></a>

## FControlRigEditMode::GetControlRigsArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 585 · prototype

```
UE_API TArray<UControlRig * > FControlRigEditMode::GetControlRigsArray(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0047.md#sym-46316)

Комментарий исходника

```
Get valid  Control Rigs possibly just visible
```

<a id="sym-52428"></a>

## FControlRigEditMode::GetControlRigsArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 586 · prototype

```
UE_API TArray<const UControlRig * > FControlRigEditMode::GetControlRigsArray(bool bIsVisible) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46317)

<a id="sym-52429"></a>

## FControlRigEditMode::GetAnimDetailsProxyManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 589 · function

```
UAnimDetailsProxyManager * FControlRigEditMode::GetAnimDetailsProxyManager() const
```

AST · строки 589–589

```
589 Возвращает AnimDetailsProxyManager
```

<a id="sym-52430"></a>

## FControlRigEditMode::GetWeakSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 592 · function

```
TWeakPtr<ISequencer> FControlRigEditMode::GetWeakSequencer()
```

AST · строки 592–592

```
592 Возвращает WeakSequencer
```

<a id="sym-52431"></a>

## FControlRigEditMode::SuspendHierarchyNotifs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 595 · function

```
void FControlRigEditMode::SuspendHierarchyNotifs(bool bVal)
```

Выполняет присваивание bSuspendHierarchyNotifs из bVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–595

```
595 Записывает в bSuspendHierarchyNotifs значение bVal
```

<a id="sym-52432"></a>

## FControlRigEditMode::RequestTransformWidgetMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 598 · prototype

```
UE_API void FControlRigEditMode::RequestTransformWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46201)

Комментарий исходника

```
Request a certain transform widget for the next update
```

<a id="sym-52433"></a>

## FControlRigEditMode::IsViewportHitProxySelectable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 602 · prototype

```
UE_API bool FControlRigEditMode::IsViewportHitProxySelectable(HHitProxy * const InHitProxy) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46340)

Комментарий исходника

```
Adapts hovered viewport hit proxies to the controls-only selectability policy used for cursor feedback.
```

<a id="sym-52434"></a>

## FControlRigEditMode::IsViewportObjectSelectable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 605 · prototype

```
UE_API bool FControlRigEditMode::IsViewportObjectSelectable(UObject * const InObject) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46341)

Комментарий исходника

```
Returns whether an object is selectable under the current Control Rig viewport policy, including controls-only mode.
```

<a id="sym-52435"></a>

## FControlRigEditMode::SetRigElementSelectionInternal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 608 · prototype

```
UE_API void FControlRigEditMode::SetRigElementSelectionInternal(UControlRig * ControlRig,ERigElementType Type,const FName & InRigElementName,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46182)

Комментарий исходника

```
Set a RigElement's selection state.
```

<a id="sym-52436"></a>

## FControlRigEditMode::SetRigElementsSelectionInternal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 611 · prototype

```
UE_API void FControlRigEditMode::SetRigElementsSelectionInternal(const TMap<TWeakObjectPtr<UControlRig>,TArray<FRigElementKey>> & InRigElementsToSelect,bool bSelected)
```

[Разбор связанной реализации](symbols-0047.md#sym-46186)

Комментарий исходника

```
Set multiple RigElements' selection states.
```

<a id="sym-52437"></a>

## FControlRigEditMode::HasPivotTransformsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 614 · prototype

```
UE_API bool FControlRigEditMode::HasPivotTransformsChanged() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46202)

Комментарий исходника

```
Whether or not Pivot Transforms have changed, in which case we need to redraw viewport.
```

<a id="sym-52438"></a>

## FControlRigEditMode::UpdatePivotTransformsIfNeeded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 617 · prototype

```
UE_API void FControlRigEditMode::UpdatePivotTransformsIfNeeded(UControlRig * InControlRig,FTransform & InOutTransform) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46203)

Комментарий исходника

```
Updates the pivot transforms before ticking to ensure that they are up-to-date when needed.
```

<a id="sym-52439"></a>

## FControlRigEditMode::OnWidgetModeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 626 · prototype

```
UE_API void FControlRigEditMode::OnWidgetModeChanged(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-0047.md#sym-46296)

<a id="sym-52440"></a>

## FControlRigEditMode::OnCoordSystemChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 627 · prototype

```
UE_API void FControlRigEditMode::OnCoordSystemChanged(ECoordSystem InCoordSystem)
```

[Разбор связанной реализации](symbols-0047.md#sym-46297)

<a id="sym-52441"></a>

## FControlRigEditMode::CanChangeControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 631 · prototype

```
UE_API bool FControlRigEditMode::CanChangeControlShapeTransform()
```

[Разбор связанной реализации](symbols-0047.md#sym-46298)

<a id="sym-52442"></a>

## FControlRigEditMode::OnSettingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 633 · prototype

```
UE_API void FControlRigEditMode::OnSettingsChanged(const UControlRigEditModeSettings * InSettings)
```

[Разбор связанной реализации](symbols-0047.md#sym-46299)

<a id="sym-52443"></a>

## FControlRigEditMode::OnSettingsPropertyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 634 · prototype

```
UE_API void FControlRigEditMode::OnSettingsPropertyChanged(UObject * InObject,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0047.md#sym-46300)

<a id="sym-52444"></a>

## FControlRigEditMode::SetOnlySelectRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 638 · prototype

```
UE_API void FControlRigEditMode::SetOnlySelectRigControls(bool val)
```

[Разбор связанной реализации](symbols-0047.md#sym-46342)

Комментарий исходника

```
Toolbar functions
```

<a id="sym-52445"></a>

## FControlRigEditMode::GetOnlySelectRigControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 639 · prototype

```
UE_API bool FControlRigEditMode::GetOnlySelectRigControls() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46343)

<a id="sym-52446"></a>

## FControlRigEditMode::SetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 640 · prototype

```
UE_API bool FControlRigEditMode::SetSequencer(TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0047.md#sym-46129)

<a id="sym-52447"></a>

## FControlRigEditMode::GetActiveControlsFromSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 643 · prototype

```
UE_API TSet<FName> FControlRigEditMode::GetActiveControlsFromSequencer(UControlRig * ControlRig)
```

Реализация для этой записи пока не установлена.

<a id="sym-52448"></a>

## FControlRigEditMode::CreateShapeActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 646 · prototype

```
UE_API void FControlRigEditMode::CreateShapeActors(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46275)

Комментарий исходника

```
Create/Delete/Update shape actors for the specified ControlRig
```

<a id="sym-52449"></a>

## FControlRigEditMode::DestroyShapesActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 647 · prototype

```
UE_API void FControlRigEditMode::DestroyShapesActors(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46331)

<a id="sym-52450"></a>

## FControlRigEditMode::TryUpdatingControlsShapes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 648 · prototype

```
UE_API bool FControlRigEditMode::TryUpdatingControlsShapes(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46272)

<a id="sym-52451"></a>

## FControlRigEditMode::AddControlRigInternal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 651 · prototype

```
UE_API void FControlRigEditMode::AddControlRigInternal(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46312)

Комментарий исходника

```
Internal function for adding ControlRig
```

<a id="sym-52452"></a>

## FControlRigEditMode::TickManipulatableObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 657 · prototype

```
UE_API void FControlRigEditMode::TickManipulatableObjects(const TArray<TWeakObjectPtr<UControlRig>> & InRigs=TArray<TWeakObjectPtr<UControlRig>> ()) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46319)

Комментарий исходника

```
Updates the bound components (skeletal meshes or control rig component) and the control shapes so that all transform data are updated.
if InRig is empty, all rigs / control shapes will be updated.
```

<a id="sym-52453"></a>

## FControlRigEditMode::CheckMovieSceneSig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 660 · prototype

```
UE_API bool FControlRigEditMode::CheckMovieSceneSig()
```

[Разбор связанной реализации](symbols-0047.md#sym-46265)

Комментарий исходника

```
Check on tick to see if movie scene has changed, returns true if it has
```

<a id="sym-52454"></a>

## FControlRigEditMode::SetControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 661 · prototype

```
UE_API void FControlRigEditMode::SetControlShapeTransform(const AControlRigShapeActor * InShapeActor,const FTransform & InGlobalTransform,const FTransform & InToWorldTransform,const FRigControlModifiedContext & InContext,const bool bPrintPython,const FControlRigInteractionTransformContext & InTransformContext,const bool bFixEulerFlips=true) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46301)

<a id="sym-52455"></a>

## FControlRigEditMode::GetControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 664 · prototype

```
UE_API FTransform FControlRigEditMode::GetControlShapeTransform(const AControlRigShapeActor * ShapeActor)
```

[Разбор связанной реализации](symbols-0047.md#sym-46303)

<a id="sym-52456"></a>

## FControlRigEditMode::ChangeControlShapeTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 666 · prototype

```
UE_API void FControlRigEditMode::ChangeControlShapeTransform(AControlRigShapeActor * ShapeActor,const FControlRigInteractionTransformContext & InContext,const FTransform & ToWorldTransform)
```

[Разбор связанной реализации](symbols-0047.md#sym-46308)

<a id="sym-52457"></a>

## FControlRigEditMode::ModeSupportedByShapeActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 668 · prototype

```
UE_API bool FControlRigEditMode::ModeSupportedByShapeActor(const AControlRigShapeActor * ShapeActor,UE::Widget::EWidgetMode InMode) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46309)

<a id="sym-52458"></a>

## FControlRigEditMode::NotifyDrivenControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 672 · prototype

```
UE_API void FControlRigEditMode::NotifyDrivenControls(UControlRig * InControlRig,const FRigElementKey & InKey,const FRigControlModifiedContext & InContext)
```

[Разбор связанной реализации](symbols-0047.md#sym-46338)

Комментарий исходника

```
notify driven controls, should this be inside CR instead?
```

<a id="sym-52459"></a>

## FControlRigEditMode::MoveControlShapeLocally

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 676 · prototype

```
UE_API bool FControlRigEditMode::MoveControlShapeLocally(AControlRigShapeActor * ShapeActor,const FControlRigInteractionTransformContext & InTransformContext,const FTransform & ToWorldTransform,const FTransform & InLocal)
```

[Разбор связанной реализации](symbols-0047.md#sym-46304)

<a id="sym-52460"></a>

## FControlRigEditMode::MoveControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 680 · prototype

```
UE_API void FControlRigEditMode::MoveControlShape(AControlRigShapeActor * ShapeActor,const FControlRigInteractionTransformContext & InContext,const FTransform & ToWorldTransform,const bool bUseLocal,const bool bCalcLocal,FTransform * InOutLocal,TArray<TFunction<void ()>> & OutTasks)
```

[Разбор связанной реализации](symbols-0047.md#sym-46305)

<a id="sym-52461"></a>

## FControlRigEditMode::GetHostingSceneComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 686 · prototype

```
UE_API USceneComponent * FControlRigEditMode::GetHostingSceneComponent(const UControlRig * ControlRig=nullptr) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46332)

Комментарий исходника

```
If the passed in ControlRig is nullptr we use the first Control Rig(this can happen from the BP Editors).
```

<a id="sym-52462"></a>

## FControlRigEditMode::GetHostingSceneComponentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 687 · prototype

```
UE_API FTransform FControlRigEditMode::GetHostingSceneComponentTransform(const UControlRig * ControlRig=nullptr) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46334)

<a id="sym-52463"></a>

## FControlRigEditMode::IsControlRigSkelMeshVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 690 · prototype

```
UE_API bool FControlRigEditMode::IsControlRigSkelMeshVisible(const UControlRig * InControlRig) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46310)

Комментарий исходника

```
Get if the hosted component is visible
```

<a id="sym-52464"></a>

## FControlRigEditMode::OnPoseInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 698 · prototype

```
UE_API void FControlRigEditMode::OnPoseInitialized()
```

[Разбор связанной реализации](symbols-0047.md#sym-46335)

Комментарий исходника

```
Post pose update handler
```

<a id="sym-52465"></a>

## FControlRigEditMode::PostPoseUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 704 · prototype

```
UE_API void FControlRigEditMode::PostPoseUpdate(const FEditorViewportClient * InViewportClient=nullptr,const TArray<TWeakObjectPtr<UControlRig>> & InRigs=TArray<TWeakObjectPtr<UControlRig>> ()) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46336)

Комментарий исходника

```
Updates the control shapes properties (transform, visibility, ...) depending on the current viewport state.
If InRig is empty, all control shapes will be updated.
```

<a id="sym-52466"></a>

## FControlRigEditMode::UpdateSelectabilityOnSkeletalMeshes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 706 · prototype

```
UE_API void FControlRigEditMode::UpdateSelectabilityOnSkeletalMeshes(UControlRig * InControlRig,bool bEnabled)
```

[Разбор связанной реализации](symbols-0047.md#sym-46339)

<a id="sym-52467"></a>

## FControlRigEditMode::IsMovingCamera

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 708 · prototype

```
UE_API bool FControlRigEditMode::IsMovingCamera(const FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46171)

<a id="sym-52468"></a>

## FControlRigEditMode::IsDoingDrag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 709 · prototype

```
UE_API bool FControlRigEditMode::IsDoingDrag(const FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46172)

<a id="sym-52469"></a>

## FControlRigEditMode::OnWorldCleanup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 713 · prototype

```
UE_API void FControlRigEditMode::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0047.md#sym-46321)

<a id="sym-52470"></a>

## FControlRigEditMode::OnEditorClosed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 716 · prototype

```
UE_API void FControlRigEditMode::OnEditorClosed()
```

[Разбор связанной реализации](symbols-0047.md#sym-46322)

<a id="sym-52471"></a>

## FControlRigEditMode::FMarqueeDragTool::FMarqueeDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 720 · prototype

```
FControlRigEditMode::FMarqueeDragTool::FMarqueeDragTool()
```

[Разбор связанной реализации](symbols-0047.md#sym-46323)

<a id="sym-52472"></a>

## FControlRigEditMode::FMarqueeDragTool::~FMarqueeDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 721 · prototype

```
FControlRigEditMode::FMarqueeDragTool::~FMarqueeDragTool()
```

Явное объявление · строки 721–721

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52473"></a>

## FControlRigEditMode::FMarqueeDragTool::StartTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 723 · prototype

```
bool FControlRigEditMode::FMarqueeDragTool::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0047.md#sym-46324)

<a id="sym-52474"></a>

## FControlRigEditMode::FMarqueeDragTool::EndTracking

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 724 · prototype

```
bool FControlRigEditMode::FMarqueeDragTool::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0047.md#sym-46325)

<a id="sym-52475"></a>

## FControlRigEditMode::FMarqueeDragTool::MakeDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 725 · prototype

```
void FControlRigEditMode::FMarqueeDragTool::MakeDragTool(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0047.md#sym-46326)

<a id="sym-52476"></a>

## FControlRigEditMode::FMarqueeDragTool::InputDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 726 · prototype

```
bool FControlRigEditMode::FMarqueeDragTool::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0047.md#sym-46327)

<a id="sym-52477"></a>

## FControlRigEditMode::FMarqueeDragTool::UsingDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 728 · prototype

```
bool FControlRigEditMode::FMarqueeDragTool::UsingDragTool() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46328)

<a id="sym-52478"></a>

## FControlRigEditMode::FMarqueeDragTool::Render3DDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 729 · prototype

```
void FControlRigEditMode::FMarqueeDragTool::Render3DDragTool(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0047.md#sym-46329)

<a id="sym-52479"></a>

## FControlRigEditMode::FMarqueeDragTool::RenderDragTool

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 730 · prototype

```
void FControlRigEditMode::FMarqueeDragTool::RenderDragTool(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0047.md#sym-46330)

<a id="sym-52480"></a>

## FControlRigEditMode::GetControlRigsBasedOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 753 · prototype

```
TArray<UControlRig * > FControlRigEditMode::GetControlRigsBasedOnSelection(bool bSelectionOnly) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46250)

Комментарий исходника

```
if selection flag is set, get control rigs with selected controls, if not get all control rigs if there are none selected
```

<a id="sym-52481"></a>

## FControlRigEditMode::GetInteractionType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 761 · prototype

```
UE_API uint8 FControlRigEditMode::GetInteractionType(const FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0047.md#sym-46213)

Комментарий исходника

```
Computes the current interaction types based on the widget mode
```

<a id="sym-52482"></a>

## FControlRigEditMode::FPendingControlRigEvaluator::FPendingControlRigEvaluator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 778 · function

```
FControlRigEditMode::FPendingControlRigEvaluator::FPendingControlRigEvaluator(FControlRigEditMode * InEditMode)
```

AST · строки 778–782

```
779 Инициализирует — : EditMode(InEditMode)
781 Операция — EditMode->RigEvaluationBracket++
```

<a id="sym-52483"></a>

## FControlRigEditMode::FPendingControlRigEvaluator::~FPendingControlRigEvaluator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 784 · prototype

```
FControlRigEditMode::FPendingControlRigEvaluator::~FPendingControlRigEvaluator()
```

[Разбор связанной реализации](symbols-0047.md#sym-46370)

<a id="sym-52484"></a>

## FControlRigEditMode::EvaluateRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 791 · prototype

```
UE_API void FControlRigEditMode::EvaluateRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0047.md#sym-46371)

<a id="sym-52485"></a>

## FControlRigEditMode::GetSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 801 · prototype

```
UE_API const UControlRigEditModeSettings * FControlRigEditMode::GetSettings() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46353)

Комментарий исходника

```
get default/mutable settings
todo: have a local setting object that listen to property changes to send updates
instead of getting data directly from the CDO
```

<a id="sym-52486"></a>

## FControlRigEditMode::GetMutableSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 802 · prototype

```
UE_API UControlRigEditModeSettings * FControlRigEditMode::GetMutableSettings() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46354)

<a id="sym-52487"></a>

## FControlRigEditMode::GetRotationContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 809 · prototype

```
UE_API FRotationContext & FControlRigEditMode::GetRotationContext() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46355)

<a id="sym-52488"></a>

## FControlRigEditMode::UpdateRotationContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 810 · prototype

```
UE_API void FControlRigEditMode::UpdateRotationContext()
```

[Разбор связанной реализации](symbols-0047.md#sym-46356)

<a id="sym-52489"></a>

## FControlRigEditMode::GetConstraintParentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 812 · prototype

```
UE_API TOptional<FTransform> FControlRigEditMode::GetConstraintParentTransform(const UControlRig * InControlRig,const FName & InControlName) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46372)

<a id="sym-52490"></a>

## FControlRigEditMode::CacheAnyOtherSelectedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 821 · prototype

```
void FControlRigEditMode::CacheAnyOtherSelectedObjects()
```

[Разбор связанной реализации](symbols-0047.md#sym-46375)

<a id="sym-52491"></a>

## FControlRigEditMode::HandleActorMoving

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 823 · prototype

```
void FControlRigEditMode::HandleActorMoving(AActor * InMovedActor)
```

[Разбор связанной реализации](symbols-0047.md#sym-46373)

<a id="sym-52492"></a>

## FControlRigEditMode::CacheNonInteractingRigsToUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 825 · prototype

```
void FControlRigEditMode::CacheNonInteractingRigsToUpdate()
```

[Разбор связанной реализации](symbols-0047.md#sym-46377)

<a id="sym-52493"></a>

## FControlRigEditMode::BindDirectControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 834 · prototype

```
void FControlRigEditMode::BindDirectControl()
```

[Разбор связанной реализации](symbols-0047.md#sym-46379)

Комментарий исходника

```
binds the direct control system to the gizmo
```

<a id="sym-52494"></a>

## FControlRigEditMode::FMouseMoveCache::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 840 · function

```
bool FControlRigEditMode::FMouseMoveCache::Update(const FViewport * InViewport,const int32 InX,const int32 InY)
```

AST · строки 840–850

```
842 Объявляет — const bool bUpdated = InViewport != Viewport || InX != X || InY != Y;
843 Если (bUpdated)
845   Записывает в Viewport значение InViewport
846   Записывает в X значение InX
847   Записывает в Y значение InY
849 Возвращает bUpdated
```

<a id="sym-52495"></a>

## FControlRigEditMode::FTurnOffPosePoseUpdate::FTurnOffPosePoseUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 873 · function

```
FControlRigEditMode::FTurnOffPosePoseUpdate::FTurnOffPosePoseUpdate()
```

AST · строки 873–877

```
875 Записывает в bLastVal значение FControlRigEditMode::bDoPostPoseUpdate
876 Записывает в FControlRigEditMode::bDoPostPoseUpdate значение false
```

<a id="sym-52496"></a>

## FControlRigEditMode::FTurnOffPosePoseUpdate::~FTurnOffPosePoseUpdate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditMode.h, строка 878 · function

```
FControlRigEditMode::FTurnOffPosePoseUpdate::~FTurnOffPosePoseUpdate()
```

Выполняет присваивание FControlRigEditMode::bDoPostPoseUpdate из bLastVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 878–881

```
880 Записывает в FControlRigEditMode::bDoPostPoseUpdate значение bLastVal
```

<a id="sym-52497"></a>

## FControlRigInteractionTransformContext::FControlRigInteractionTransformContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 44 · prototype

```
FControlRigInteractionTransformContext::FControlRigInteractionTransformContext()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52498"></a>

## FControlRigInteractionTransformContext::FControlRigInteractionTransformContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 46 · function

```
FControlRigInteractionTransformContext::FControlRigInteractionTransformContext(const UE::Widget::EWidgetMode & InWidgetMode)
```

AST · строки 46–50

```
47 Инициализирует — : bTranslation(InWidgetMode == UE::Widget::WM_Translate || InWidgetMode == UE::Widget::WM_TranslateRotateZ) , bRotation(InWidgetMode == UE::Widget::WM_Rotate || InWidgetMode == UE::Widget::WM_TranslateRotateZ) , bScale(InWidgetMode == UE::Widget::WM_Scale)
50 Пустое тело функции.
```

<a id="sym-52499"></a>

## FControlRigInteractionTransformContext::CanTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 52 · function

```
bool FControlRigInteractionTransformContext::CanTransform() const
```

AST · строки 52–55

```
54 Возвращает bTranslation || bRotation || bScale
```

<a id="sym-52500"></a>

## UE::ControlRigEditMode::FInteractionDependencyCache::HasDownwardDependencies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 85 · function

```
bool UE::ControlRigEditMode::FInteractionDependencyCache::HasDownwardDependencies(const FRigElementKey & InKey) const
```

Возвращает результат Parents.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Parents.Contains(InKey)
```

<a id="sym-52501"></a>

## UE::ControlRigEditMode::FInteractionDependencyCache::HasUpwardDependencies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 90 · function

```
bool UE::ControlRigEditMode::FInteractionDependencyCache::HasUpwardDependencies(const FRigElementKey & InKey) const
```

Возвращает результат Children.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Children.Contains(InKey)
```

<a id="sym-52502"></a>

## UE::ControlRigEditMode::FInteractionDependencyCache::CheckAndUpdateParentsPoseVersion

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 95 · function

```
bool UE::ControlRigEditMode::FInteractionDependencyCache::CheckAndUpdateParentsPoseVersion()
```

AST · строки 95–119

```
97 Если (ParentsPoseVersion.IsEmpty())
99   Возвращает false
102 Если (URigHierarchy* Hierarchy = WeakHierarchy.Get())
104   Объявляет — bool bHasChanged = false;
106   Перебор — for (auto&[ElementIndex, PoseVersion]: ParentsPoseVersion)
108     Объявляет — const int32 NewPoseVersion = Hierarchy->GetPoseVersion(Hierarchy->Get<FRigTransformElement>(ElementIndex));
109     Если (NewPoseVersion != PoseVersion)
111       Записывает в PoseVersion значение NewPoseVersion
112       Записывает в bHasChanged значение true
116   Возвращает bHasChanged
118 Возвращает false
```

<a id="sym-52503"></a>

## UE::ControlRigEditMode::FExplicitRotationInteraction::FExplicitRotationInteraction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 133 · prototype

```
UE::ControlRigEditMode::FExplicitRotationInteraction::FExplicitRotationInteraction(const FControlRigInteractionTransformContext & InContext,UControlRig * InControlRig,URigHierarchy * InHierarchy,FRigControlElement * InControlElement,const FTransform & InComponentWorldTransform)
```

[Разбор связанной реализации](symbols-0047.md#sym-46456)

<a id="sym-52504"></a>

## UE::ControlRigEditMode::FExplicitRotationInteraction::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 139 · prototype

```
bool UE::ControlRigEditMode::FExplicitRotationInteraction::IsValid() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46457)

<a id="sym-52505"></a>

## UE::ControlRigEditMode::FExplicitRotationInteraction::Apply

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 141 · prototype

```
void UE::ControlRigEditMode::FExplicitRotationInteraction::Apply(const FTransform & InGlobalTransform,const FRigControlModifiedContext & InContext,const bool bPrintPython,const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints=TArray<TWeakObjectPtr<UTickableConstraint>> ()) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46458)

<a id="sym-52506"></a>

## UE::ControlRigEditMode::FSelectionHelper::FSelectionHelper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 158 · prototype

```
UE::ControlRigEditMode::FSelectionHelper::FSelectionHelper(FEditorViewportClient * InViewportClient,const TMap<TWeakObjectPtr<UControlRig>,TArray<TObjectPtr<AControlRigShapeActor>>> & InControlRigShapeActors,TMap<TWeakObjectPtr<UControlRig>,TArray<FRigElementKey>> & OutElements)
```

[Разбор связанной реализации](symbols-0047.md#sym-46459)

<a id="sym-52507"></a>

## UE::ControlRigEditMode::FSelectionHelper::GetFromFrustum

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 167 · prototype

```
void UE::ControlRigEditMode::FSelectionHelper::GetFromFrustum(const FConvexVolume & InFrustum) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46461)

Комментарий исходника

```
Gets the elements contained in the frustum.
Note that the function will actually use a screen space rectangle selection if occluded objects must be skipped.
```

<a id="sym-52508"></a>

## UE::ControlRigEditMode::FSelectionHelper::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 172 · prototype

```
bool UE::ControlRigEditMode::FSelectionHelper::IsValid() const
```

[Разбор связанной реализации](symbols-0047.md#sym-46460)

Комментарий исходника

```
Returns true if the viewport to select into is not null.
```

<a id="sym-52509"></a>

## UE::ControlRigEditMode::FSelectionHelper::RectangleFromFrustum

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 175 · prototype

```
TOptional<FIntRect> UE::ControlRigEditMode::FSelectionHelper::RectangleFromFrustum(const FConvexVolume & InFrustum) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46463)

Комментарий исходника

```
Returns a screen space rectangle based of the frustum. (it assumes that there's a valid near plane)
```

<a id="sym-52510"></a>

## UE::ControlRigEditMode::FSelectionHelper::GetNonOccludedElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/EditMode/ControlRigEditModeUtil.h, строка 178 · prototype

```
void UE::ControlRigEditMode::FSelectionHelper::GetNonOccludedElements(const FIntRect & InRect) const
```

[Разбор связанной реализации](symbols-0047.md#sym-46464)

Комментарий исходника

```
Gets the no-occluded elements contained in the screen space rectangle.
```

<a id="sym-52511"></a>

## IControlRigEditMode::SetObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditMode.h, строка 13 · prototype

```
void IControlRigEditMode::SetObjects(const TWeakObjectPtr<> & InSelectedObject,UObject * BindingObject,TWeakPtr<ISequencer> InSequencer)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52512"></a>

## IControlRigEditor::GetRigVMHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditor.h, строка 18 · prototype

```
URigVMHost * IControlRigEditor::GetRigVMHost() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52513"></a>

## IControlRigEditor::IsEditorInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditor.h, строка 19 · prototype

```
bool IControlRigEditor::IsEditorInitialized() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52514"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlRigEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-52515"></a>

## FControlRigClassFilter::FControlRigClassFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 27 · prototype

```
UE_API FControlRigClassFilter::FControlRigClassFilter(bool bInCheckSkeleton,bool bInCheckAnimatable,bool bInCheckInversion,USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-0046.md#sym-45168)

<a id="sym-52516"></a>

## FControlRigClassFilter::IsClassAllowed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 28 · prototype

```
UE_API bool FControlRigClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-0046.md#sym-45170)

<a id="sym-52517"></a>

## FControlRigClassFilter::IsUnloadedClassAllowed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 29 · prototype

```
UE_API bool FControlRigClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-0046.md#sym-45171)

<a id="sym-52518"></a>

## FControlRigClassFilter::MatchesFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 31 · prototype

```
UE_API bool FControlRigClassFilter::MatchesFilter(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0046.md#sym-45169)

<a id="sym-52519"></a>

## IControlRigEditorModule::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 46 · function

```
IControlRigEditorModule & IControlRigEditorModule::Get()
```

Границы Ctags · строки 46–49

```
48 Возвращает FModuleManager::LoadModuleChecked< IControlRigEditorModule >(TEXT("ControlRigEditor"))
```

<a id="sym-52520"></a>

## IControlRigEditorModule::CreateControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 60 · prototype

```
TSharedRef<IControlRigEditor> IControlRigEditorModule::CreateControlRigEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UControlRigBlueprint * Blueprint)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52521"></a>

## IControlRigEditorModule::CreateControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/IControlRigEditorModule.h, строка 71 · prototype

```
TSharedRef<IControlRigEditor> IControlRigEditorModule::CreateControlRigEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UControlRigRuntimeAsset * Asset)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52522"></a>

## FRigSpacePickerBakeSettings::FRigSpacePickerBakeSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/RigSpacePickerBakeSettings.h, строка 16 · function

```
FRigSpacePickerBakeSettings::FRigSpacePickerBakeSettings()
```

AST · строки 16–24

```
18 Записывает в TargetSpace значение FRigElementKey()
19 Записывает в Settings значение FBakingAnimationKeySettings()
20 Записывает в StartFrame_DEPRECATED значение 0
21 Записывает в EndFrame_DEPRECATED значение 100
22 Записывает в bReduceKeys_DEPRECATED значение false
23 Записывает в Tolerance_DEPRECATED значение 0.001f
```

<a id="sym-52523"></a>

## UAnimationAuthoringSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/AnimationAuthoringSettings.h, строка 23 · prototype

```
UAnimationAuthoringSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdateSettings,const UAnimationAuthoringSettings *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettings,const UAnimationAuthoringSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-52524"></a>

## UAnimationAuthoringSettings::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/AnimationAuthoringSettings.h, строка 26 · prototype

```
UE_API void UAnimationAuthoringSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0051.md#sym-50705)

<a id="sym-52525"></a>

## UE::AnimationEditMode::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 39 · prototype

```
TWeakPtr<ISequencer> UE::AnimationEditMode::GetSequencer()
```

[Разбор связанной реализации](symbols-0052.md#sym-51177)

Комментарий исходника

```
Returns the current sequencer.
```

<a id="sym-52526"></a>

## UE::AnimationEditMode::FCustomMovieSceneRegistry::~FCustomMovieSceneRegistry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 52 · prototype

```
UE::AnimationEditMode::FCustomMovieSceneRegistry::~FCustomMovieSceneRegistry()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52527"></a>

## UE::AnimationEditMode::FCustomMovieSceneRegistry::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 54 · prototype

```
FCustomMovieSceneRegistry & UE::AnimationEditMode::FCustomMovieSceneRegistry::Get()
```

[Разбор связанной реализации](symbols-0052.md#sym-51179)

<a id="sym-52528"></a>

## UE::AnimationEditMode::FCustomMovieSceneRegistry::RegisterSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 58 · function

```
void UE::AnimationEditMode::FCustomMovieSceneRegistry::RegisterSequence()
```

AST · строки 58–68

```
60 Операция — static_assert(TIsDerivedFrom<SequenceType, UMovieSceneSequence>::Value, "The template class SequenceType must be a subclass of UMovieSceneSequence.");
63 Объявляет — UClass* SequenceClass = SequenceType::StaticClass();
64 Если (ensureAlways(!SequenceClass->HasAnyClassFlags(CLASS_Abstract)))
66   Вызывает SupportedSequenceTypes.Add(SequenceClass)
```

<a id="sym-52529"></a>

## UE::AnimationEditMode::FCustomMovieSceneRegistry::IsSequenceSupported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 71 · prototype

```
bool UE::AnimationEditMode::FCustomMovieSceneRegistry::IsSequenceSupported(const UClass * InSequenceClass) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51180)

Комментарий исходника

```
Whether a particular UMovieSceneSequence subclass is supported.
```

<a id="sym-52530"></a>

## UE::AnimationEditMode::FCustomMovieSceneRegistry::FCustomMovieSceneRegistry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 74 · prototype

```
UE::AnimationEditMode::FCustomMovieSceneRegistry::FCustomMovieSceneRegistry()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52531"></a>

## UE::AnimationEditMode::FControlRigKeyframer::~FControlRigKeyframer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 103 · prototype

```
UE_API UE::AnimationEditMode::FControlRigKeyframer::~FControlRigKeyframer()
```

[Разбор связанной реализации](symbols-0052.md#sym-51182)

<a id="sym-52532"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 106 · prototype

```
UE_API void UE::AnimationEditMode::FControlRigKeyframer::Initialize()
```

[Разбор связанной реализации](symbols-0052.md#sym-51183)

Комментарий исходника

```
Initializes this keyframer and bounds it to the animation authoring settings.
```

<a id="sym-52533"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Enable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 109 · prototype

```
UE_API void UE::AnimationEditMode::FControlRigKeyframer::Enable(const bool InEnabled)
```

[Разбор связанной реализации](symbols-0052.md#sym-51184)

Комментарий исходника

```
Resets the data storage and enable/disable the keyframer.
```

<a id="sym-52534"></a>

## UE::AnimationEditMode::FControlRigKeyframer::IsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 112 · prototype

```
UE_API bool UE::AnimationEditMode::FControlRigKeyframer::IsEnabled() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51190)

Комментарий исходника

```
Returns true if enabled.
```

<a id="sym-52535"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Store

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 115 · prototype

```
UE_API void UE::AnimationEditMode::FControlRigKeyframer::Store(const uint32 InControlHash,FControlKeyframeData && InData)
```

[Разбор связанной реализации](symbols-0052.md#sym-51186)

Комментарий исходника

```
Stores the keyframe data for a specific control.
```

<a id="sym-52536"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Apply

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 118 · prototype

```
UE_API void UE::AnimationEditMode::FControlRigKeyframer::Apply(const FControlRigInteractionScope & InInteractionScope,const FControlRigInteractionTransformContext & InTransformContext)
```

[Разбор связанной реализации](symbols-0052.md#sym-51187)

Комментарий исходника

```
Does the actual work off adding keyframes to the controls currently interacting.
```

<a id="sym-52537"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Finalize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 121 · prototype

```
UE_API void UE::AnimationEditMode::FControlRigKeyframer::Finalize(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0052.md#sym-51188)

Комментарий исходника

```
Updates whatever needs to once the keyframes have been added (updating constraints is one of them).
```

<a id="sym-52538"></a>

## UE::AnimationEditMode::FControlRigKeyframer::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 124 · prototype

```
UE_API void UE::AnimationEditMode::FControlRigKeyframer::Reset()
```

[Разбор связанной реализации](symbols-0052.md#sym-51185)

Комментарий исходника

```
Empties the storage.
```

<a id="sym-52539"></a>

## UE::AnimationEditMode::FControlRigKeyframer::FRIEND_ENUM_CLASS_FLAGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 140 · prototype

```
UE::AnimationEditMode::FControlRigKeyframer::FRIEND_ENUM_CLASS_FLAGS(EEnableState)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-52540"></a>

## UE::AnimationEditMode::FControlRigKeyframer::OnSettingsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 149 · prototype

```
void UE::AnimationEditMode::FControlRigKeyframer::OnSettingsChanged(const UAnimationAuthoringSettings * InSettings)
```

[Разбор связанной реализации](symbols-0052.md#sym-51191)

Комментарий исходника

```
Used to track changes to animation authoring settings.
```

<a id="sym-52541"></a>

## UE::AnimationEditMode::FComponentDependency::FComponentDependency

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 158 · prototype

```
UE::AnimationEditMode::FComponentDependency::FComponentDependency(USceneComponent * InComponent,UWorld * InWorld,TransformConstraintUtil::FConstraintsInteractionCache & InCacheRef)
```

[Разбор связанной реализации](symbols-0052.md#sym-51192)

<a id="sym-52542"></a>

## UE::AnimationEditMode::FComponentDependency::DependsOn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 163 · prototype

```
bool UE::AnimationEditMode::FComponentDependency::DependsOn(UObject * InObject)
```

[Разбор связанной реализации](symbols-0052.md#sym-51193)

Комментарий исходника

```
Returns true if the stored component depends on InObject or one of its children if it's a scene component.
```

<a id="sym-52543"></a>

## UE::AnimationEditMode::FComponentDependency::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 167 · prototype

```
bool UE::AnimationEditMode::FComponentDependency::IsValid(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51194)

<a id="sym-52544"></a>

## UE::AnimationEditMode::FDirectControl::~FDirectControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 186 · prototype

```
UE::AnimationEditMode::FDirectControl::~FDirectControl()
```

[Разбор связанной реализации](symbols-0052.md#sym-51198)

<a id="sym-52545"></a>

## UE::AnimationEditMode::FDirectControl::Bind

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 189 · prototype

```
void UE::AnimationEditMode::FDirectControl::Bind(const FEditorModeTools * InModeTools)
```

[Разбор связанной реализации](symbols-0052.md#sym-51199)

Комментарий исходника

```
Binds to the given editor mode tools (stores a weak reference to the gizmo context).
```

<a id="sym-52546"></a>

## UE::AnimationEditMode::FDirectControl::UnBind

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 192 · prototype

```
void UE::AnimationEditMode::FDirectControl::UnBind()
```

[Разбор связанной реализации](symbols-0052.md#sym-51202)

Комментарий исходника

```
Removes all delegates and resets all states.
```

<a id="sym-52547"></a>

## UE::AnimationEditMode::FDirectControl::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 204 · prototype

```
void UE::AnimationEditMode::FDirectControl::Reset(const bool bAlsoResetHit=true)
```

[Разбор связанной реализации](symbols-0052.md#sym-51207)

Комментарий исходника

```
Clears transient interaction state flags (bAlsoResetHit is true (default), also clears CachedId).
```

<a id="sym-52548"></a>

## UE::AnimationEditMode::FDirectControl::UnselectAll

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 209 · prototype

```
void UE::AnimationEditMode::FDirectControl::UnselectAll()
```

[Разбор связанной реализации](symbols-0052.md#sym-51208)

Комментарий исходника

```
Deselects all actors.
```

<a id="sym-52549"></a>

## UE::AnimationEditMode::FDirectControl::IsAnythingSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 212 · prototype

```
bool UE::AnimationEditMode::FDirectControl::IsAnythingSelected() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51209)

Комментарий исходника

```
Returns true if any actor is currently selected.
```

<a id="sym-52550"></a>

## UE::AnimationEditMode::FDirectControl::RequestNewHitProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 215 · prototype

```
HHitProxy * UE::AnimationEditMode::FDirectControl::RequestNewHitProxy(const FInputDeviceRay & InRay) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51211)

Комментарий исходника

```
Queries and returns the hit proxy at the given screen-space ray position from the focused viewport.
```

<a id="sym-52551"></a>

## UE::AnimationEditMode::FDirectControl::ProcessClick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 218 · prototype

```
void UE::AnimationEditMode::FDirectControl::ProcessClick(const FKey & InKey,const EInputEvent & InEvent,const FInputDeviceRay & InRay,HHitProxy * InHitProxy) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51212)

Комментарий исходника

```
Forwards a click event to the viewport client at the given ray's screen position.
```

<a id="sym-52552"></a>

## UE::AnimationEditMode::FDirectControl::FindGizmo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 230 · prototype

```
UTransformGizmo * UE::AnimationEditMode::FDirectControl::FindGizmo() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51203)

Комментарий исходника

```
Finds and returns the default transform gizmo from the mode tools' interactive tools context, or nullptr if not found.
```

<a id="sym-52553"></a>

## UE::AnimationEditMode::FDirectControl::BindGizmo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 233 · prototype

```
void UE::AnimationEditMode::FDirectControl::BindGizmo(UTransformGizmo * InGizmo)
```

[Разбор связанной реализации](symbols-0052.md#sym-51204)

Комментарий исходника

```
Registers pre and post-interaction delegates.
```

<a id="sym-52554"></a>

## UE::AnimationEditMode::FDirectControl::GetModeTools

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 236 · prototype

```
FEditorModeTools * UE::AnimationEditMode::FDirectControl::GetModeTools() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51214)

Комментарий исходника

```
Returns the editor mode tools pointer (or nullptr if no longer valid).
```

<a id="sym-52555"></a>

## UE::AnimationEditMode::FDirectControl::GetViewportClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 239 · prototype

```
FEditorViewportClient * UE::AnimationEditMode::FDirectControl::GetViewportClient() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51215)

Комментарий исходника

```
Returns the focused viewport client from the editor mode tools (or nullptr if unavailable).
```

<a id="sym-52556"></a>

## UE::AnimationEditMode::FDirectControl::IsHitProxyValidForSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 242 · prototype

```
bool UE::AnimationEditMode::FDirectControl::IsHitProxyValidForSelection(HHitProxy * InHitProxy) const
```

[Разбор связанной реализации](symbols-0052.md#sym-51213)

Комментарий исходника

```
Returns true if the hit proxy represents a selectable element.
```

<a id="sym-52557"></a>

## UE::AnimationEditMode::FDirectControl::OnPreCanGizmoInteract

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 251 · prototype

```
void UE::AnimationEditMode::FDirectControl::OnPreCanGizmoInteract(const FGizmoInteractionDescription & InDesc)
```

[Разбор связанной реализации](symbols-0052.md#sym-51205)

Комментарий исходника

```
Function bound to the transform gizmo's OnPreCanInteract event, used to trigger selection before the gizmo begins interacting.
```

<a id="sym-52558"></a>

## UE::AnimationEditMode::FDirectControl::OnGizmoPostInteract

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Sequencer/EditModeAnimationUtil.h, строка 257 · prototype

```
void UE::AnimationEditMode::FDirectControl::OnGizmoPostInteract(const FGizmoInteractionDescription & InDesc)
```

[Разбор связанной реализации](symbols-0052.md#sym-51206)

Комментарий исходника

```
Function bound to the transform gizmo's OnPostInteraction event, used to clean up selection state after the gizmo finishes interacting.
```

<a id="sym-52559"></a>

## FConstraintBaker::Bake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ConstraintBaker.h, строка 24 · prototype

```
void FConstraintBaker::Bake(UWorld * InWorld,UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer,const TOptional<FBakingAnimationKeySettings> & InSettings,const TOptional<TArray<FFrameNumber>> & InFrames)
```

[Разбор связанной реализации](symbols-0052.md#sym-51959)

Комментарий исходника

```
Bake constraint over specified frames, frames must be in order
```

<a id="sym-52560"></a>

## FConstraintBaker::BakeMultiple

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ConstraintBaker.h, строка 32 · prototype

```
bool FConstraintBaker::BakeMultiple(UWorld * InWorld,TArray<UTickableTransformConstraint * > & InConstraints,const TSharedPtr<ISequencer> & InSequencer,const FBakingAnimationKeySettings & Settings)
```

[Разбор связанной реализации](symbols-0052.md#sym-51958)

Комментарий исходника

```
Bake Multiple Constraints using settings
```

<a id="sym-52561"></a>

## FConstraintBaker::GetMinimalFramesToBake

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ConstraintBaker.h, строка 41 · prototype

```
void FConstraintBaker::GetMinimalFramesToBake(UWorld * InWorld,const UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection,const TOptional<FBakingAnimationKeySettings> & Settings,TArray<FFrameNumber> & OutFramesToBake)
```

[Разбор связанной реализации](symbols-0052.md#sym-51955)

Комментарий исходника

```
Computes the minimal frames to bake for that constraint.
```

<a id="sym-52562"></a>

## FConstraintBaker::DeleteTransformKeysInActiveRanges

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ConstraintBaker.h, строка 50 · prototype

```
void FConstraintBaker::DeleteTransformKeysInActiveRanges(const TArrayView<FMovieSceneFloatChannel * > & InFloatTransformChannels,const TArrayView<FMovieSceneDoubleChannel * > & InDoubleTransformChannels,const EMovieSceneTransformChannel & InChannels,const TArray<FFrameNumber> & InFramesToBake,const TArrayView<const FFrameNumber> & InConstraintFrames,const TArray<bool> & InConstraintValues)
```

[Разбор связанной реализации](symbols-0052.md#sym-51960)

Комментарий исходника

```
Delete the handle's transform keys within active ranges.
```

<a id="sym-52563"></a>

## FConstraintBaker::CleanupConstraintKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ConstraintBaker.h, строка 59 · prototype

```
void FConstraintBaker::CleanupConstraintKeys(FConstraintAndActiveChannel & InOutActiveChannel)
```

[Разбор связанной реализации](symbols-0052.md#sym-51963)

Комментарий исходника

```
Removes unnecessary inactive keys to ensure the cleanest possible active channel once baked
```

<a id="sym-52564"></a>

## UControlRigPoseThumbnailRenderer::CanVisualizeAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigPoseThumbnailRenderer.h, строка 25 · prototype

```
bool UControlRigPoseThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0052.md#sym-51984)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-52565"></a>

## UControlRigPoseThumbnailRenderer::Draw

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigPoseThumbnailRenderer.h, строка 26 · prototype

```
void UControlRigPoseThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0052.md#sym-51985)

<a id="sym-52566"></a>

## UControlRigPoseThumbnailRenderer::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigPoseThumbnailRenderer.h, строка 30 · prototype

```
void UControlRigPoseThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0052.md#sym-51986)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-52567"></a>

## UControlRigSnapSettings::UControlRigSnapSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapSettings.h, строка 22 · prototype

```
UE_API UControlRigSnapSettings::UControlRigSnapSettings()
```

[Разбор связанной реализации](symbols-0052.md#sym-51987)

<a id="sym-52568"></a>

## UControlRigSnapSettings::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapSettings.h, строка 56 · prototype

```
UE_API void UControlRigSnapSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0052.md#sym-51988)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-52569"></a>

## FControlRigForWorldTransforms::FControlRigForWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 24 · function

```
FControlRigForWorldTransforms::FControlRigForWorldTransforms()
```

AST · строки 24–24

```
24 Инициализирует — : ControlRig(nullptr)
24 Пустое тело функции.
```

<a id="sym-52570"></a>

## FControlRigSnapperSelection::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 42 · function

```
bool FControlRigSnapperSelection::IsValid() const
```

AST · строки 42–42

```
42 Возвращает (NumSelected() > 0)
```

<a id="sym-52571"></a>

## FControlRigSnapperSelection::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 43 · prototype

```
FText FControlRigSnapperSelection::GetName() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51989)

<a id="sym-52572"></a>

## FControlRigSnapperSelection::NumSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 44 · prototype

```
int32 FControlRigSnapperSelection::NumSelected() const
```

[Разбор связанной реализации](symbols-0052.md#sym-51990)

<a id="sym-52573"></a>

## FControlRigSnapperSelection::Clear

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 45 · function

```
void FControlRigSnapperSelection::Clear()
```

AST · строки 45–45

```
45 Вызывает Actors.SetNum(0)
45 Вызывает ControlRigs.SetNum(0)
```

<a id="sym-52574"></a>

## FControlRigSnapper::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 55 · prototype

```
TWeakPtr<ISequencer> FControlRigSnapper::GetSequencer()
```

[Разбор связанной реализации](symbols-0052.md#sym-51991)

Комментарий исходника

```
Get Current Active Sequencer in the Level.
```

<a id="sym-52575"></a>

## FControlRigSnapper::SnapIt

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 65 · prototype

```
bool FControlRigSnapper::SnapIt(FFrameNumber StartFrame,FFrameNumber EndFrame,const FControlRigSnapperSelection & ChildrenToSnap,const FControlRigSnapperSelection & ParentToSnap,const UControlRigSnapSettings * SnapSettings)
```

[Разбор связанной реализации](symbols-0053.md#sym-52002)

Комментарий исходника

```
Snap the passed in children over the start and end frames.
@param StartFrame Start of the snap interval.
@param EndFrame End of the snap interval.
@param ChildrenToSnap The children to snap over the interval. Will set a key per frame on them.
@param ParentToSnap  The parent to snap to.
@param SnapSettings The settings to use.
```

<a id="sym-52576"></a>

## FControlRigSnapper::GetControlRigControlTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 78 · prototype

```
bool FControlRigSnapper::GetControlRigControlTransforms(ISequencer * Sequencer,UControlRig * ControlRig,const FName & ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & ParentTransforms,TArray<FTransform> & OutTransforms)
```

[Разбор связанной реализации](symbols-0052.md#sym-51993)

Комментарий исходника

```
Get the ControlRig Transforms for current Sequencer
@param Sequencer Sequencer Evaluating
@param ControlRig The Control Rig to evaluate
@param ControlName The name of the Control to get.
@param Frames  The times to get the transforms.
@param ParentTransforms List of Parent Transforms for each time that the resulting transforms will be concatenated to.
@param OutTransforms  Results
```

<a id="sym-52577"></a>

## FControlRigSnapper::GetControlRigControlTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/ControlRigSnapper.h, строка 92 · prototype

```
bool FControlRigSnapper::GetControlRigControlTransforms(UWorld * World,ULevelSequence * LevelSequence,UControlRig * ControlRig,const FName & ControlName,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & ParentTransforms,TArray<FTransform> & OutTransforms)
```

[Разбор связанной реализации](symbols-0052.md#sym-51994)

Комментарий исходника

```
Get the ControlRig Transforms from specified MovieSceneSequence. This will create a new player to evalaute so can be used on MovieSceneSequence that isn't in the scene
@param World Active World
@param LevelSequence LevelSequence Evaluating
@param ControlRig The Control Rig to evaluate
@param ControlName The name of the Control to get.
@param Frames  The times to get the transforms.
@param ParentTransforms List of Parent Transforms for each time that the resulting transforms will be concatenated to.
@param OutTransforms  Results
```

<a id="sym-52578"></a>

## UCreateControlPoseAssetRigSettings::UCreateControlPoseAssetRigSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/CreateControlAssetRigSettings.h, строка 18 · prototype

```
UCreateControlPoseAssetRigSettings::UCreateControlPoseAssetRigSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0053.md#sym-52003)

<a id="sym-52579"></a>

## UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 49 · function

```
UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex()
```

AST · строки 49–54

```
49 Инициализирует — : StartFrame(0), EndFrame(0), FrameStep(0), NumFrames(0)
54 Пустое тело функции.
```

<a id="sym-52580"></a>

## UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 55 · prototype

```
UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex(const FFrameTimeByIndex & Index)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52581"></a>

## UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 57 · function

```
UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex(const FFrameNumber & InStartFrame,const FFrameNumber & InFrameStep,const int32 InNumFrames)
```

AST · строки 57–63

```
57 Инициализирует — : StartFrame(InStartFrame), FrameStep(InFrameStep), NumFrames(InNumFrames)
62 Записывает в EndFrame значение StartFrame + FrameStep * (NumFrames - 1)
```

<a id="sym-52582"></a>

## UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 65 · function

```
UE::AIE::FFrameTimeByIndex::FFrameTimeByIndex(const FFrameNumber & InStartFrame,const FFrameNumber & InEndFrame,const FFrameNumber & InFrameStep)
```

AST · строки 65–72

```
65 Инициализирует — : StartFrame(InStartFrame), FrameStep(InFrameStep)
70 Записывает в NumFrames значение (InEndFrame.Value - StartFrame.Value) / (FrameStep.Value) + 1
71 Записывает в EndFrame.Value значение StartFrame.Value + (NumFrames * FrameStep.Value)
```

<a id="sym-52583"></a>

## UE::AIE::FFrameTimeByIndex::CalculateFrame

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 74 · function

```
FFrameNumber UE::AIE::FFrameTimeByIndex::CalculateFrame(int32 Index) const
```

AST · строки 74–77

```
76 Возвращает StartFrame + FrameStep * Index
```

<a id="sym-52584"></a>

## UE::AIE::FFrameTimeByIndex::CalculateIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 79 · function

```
int32 UE::AIE::FFrameTimeByIndex::CalculateIndex(const FFrameNumber & InCurrentFrame) const
```

AST · строки 79–94

```
81 Если (InCurrentFrame > StartFrame && InCurrentFrame < EndFrame)
83   Возвращает ((InCurrentFrame.Value - StartFrame.Value) / (FrameStep.Value))
85 Иначе
85   Если (InCurrentFrame <= StartFrame)
87     Возвращает 0
89   Иначе
89     Если (InCurrentFrame >= EndFrame)
91       Возвращает NumFrames - 1
93 Возвращает INDEX_NONE
```

<a id="sym-52585"></a>

## UE::AIE::FFrameTimeByIndex::GetFullIndexArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 95 · function

```
TArray<int32> UE::AIE::FFrameTimeByIndex::GetFullIndexArray() const
```

AST · строки 95–107

```
97 Объявляет — TArray<int32> IndexArray;
98 Если (NumFrames > 0)
100   Вызывает IndexArray.SetNum(NumFrames)
101   Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
103     Записывает в IndexArray[Index] значение Index
106 Возвращает IndexArray
```

<a id="sym-52586"></a>

## UE::AIE::FFrameTimeByIndex::GetFullFrameArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 108 · function

```
TArray<FFrameNumber> UE::AIE::FFrameTimeByIndex::GetFullFrameArray() const
```

AST · строки 108–120

```
110 Объявляет — TArray<FFrameNumber> FrameArray;
111 Если (NumFrames > 0)
113   Вызывает FrameArray.SetNum(NumFrames)
114   Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
116     Записывает в FrameArray[Index] значение CalculateFrame(Index)
119 Возвращает FrameArray
```

<a id="sym-52587"></a>

## UE::AIE::FArrayOfTransforms::SetNum

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 127 · function

```
void UE::AIE::FArrayOfTransforms::SetNum(int32 InNum)
```

Передаёт управление Transforms.SetNum с аргументами InNum. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Transforms.SetNum(InNum)
```

<a id="sym-52588"></a>

## UE::AIE::FArrayOfTransforms::Num

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 131 · function

```
int32 UE::AIE::FArrayOfTransforms::Num() const
```

Возвращает результат Transforms.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Transforms.Num()
```

<a id="sym-52589"></a>

## UE::AIE::FArrayOfTransforms::operator []

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 135 · function

```
FTransform & UE::AIE::FArrayOfTransforms::operator [](int32 Index)
```

Возвращает результат индексирования Transforms значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 135–138

```
137 Возвращает Transforms[Index]
```

<a id="sym-52590"></a>

## UE::AIE::FArrayOfTransforms::Interp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 140 · prototype

```
UE_API FTransform UE::AIE::FArrayOfTransforms::Interp(const FFrameNumber & InTime,const TArray<int32> & ValidIndices,const TArray<FFrameNumber> & ValidTimes)
```

[Разбор связанной реализации](symbols-0053.md#sym-52004)

Комментарий исходника

```
interpolate with sparse set of indices
```

<a id="sym-52591"></a>

## UE::AIE::FActorAndWorldTransforms::FActorAndWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 146 · function

```
UE::AIE::FActorAndWorldTransforms::FActorAndWorldTransforms()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-52592"></a>

## UE::AIE::FActorAndWorldTransforms::FActorAndWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 148 · function

```
UE::AIE::FActorAndWorldTransforms::FActorAndWorldTransforms(TSharedPtr<FArrayOfTransforms> & InWorldTransforms,TSharedPtr<FArrayOfTransforms> & InParentTransforms)
```

AST · строки 148–150

```
149 Инициализирует — : WorldTransforms(InWorldTransforms), ParentTransforms(InParentTransforms)
150 Пустое тело функции.
```

<a id="sym-52593"></a>

## UE::AIE::FActorAndWorldTransforms::MakeCopy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 155 · function

```
void UE::AIE::FActorAndWorldTransforms::MakeCopy(FActorAndWorldTransforms & OutCopy) const
```

AST · строки 155–164

```
157 Записывает в OutCopy.Actor значение Actor
158 Записывает в OutCopy.WorldTransforms значение MakeShared<FArrayOfTransforms>()
159 Записывает в OutCopy.ParentTransforms значение MakeShared<FArrayOfTransforms>()
160 Если (WorldTransforms.IsValid())
162   Вызывает OutCopy.SetNumOfTransforms(WorldTransforms->Num())
```

<a id="sym-52594"></a>

## UE::AIE::FActorAndWorldTransforms::SetNumOfTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 167 · function

```
void UE::AIE::FActorAndWorldTransforms::SetNumOfTransforms(int32 Num)
```

AST · строки 167–177

```
169 Если (WorldTransforms)
171   Вызывает WorldTransforms->SetNum(Num)
173 Если (ParentTransforms)
175   Вызывает ParentTransforms->SetNum(Num)
```

<a id="sym-52595"></a>

## UE::AIE::FControlRigAndWorldTransforms::AddWorldTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 183 · function

```
void UE::AIE::FControlRigAndWorldTransforms::AddWorldTransform(bool but,TSharedPtr<FArrayOfTransforms> & InWorldTransforms)
```

Выполняет присваивание ParentTransforms из InWorldTransforms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в ParentTransforms значение InWorldTransforms
```

<a id="sym-52596"></a>

## UE::AIE::FControlRigAndWorldTransforms::AddWorldTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 187 · function

```
void UE::AIE::FControlRigAndWorldTransforms::AddWorldTransform(const FName & InName,TSharedPtr<FArrayOfTransforms> & InWorldTransforms)
```

Передаёт управление ControlAndWorldTransforms.Add с аргументами InName, InWorldTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает ControlAndWorldTransforms.Add(InName, InWorldTransforms)
```

<a id="sym-52597"></a>

## UE::AIE::FControlRigAndWorldTransforms::SetNumOfTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 192 · function

```
void UE::AIE::FControlRigAndWorldTransforms::SetNumOfTransforms(int32 Num)
```

AST · строки 192–205

```
194 Если (ParentTransforms)
196   Вызывает ParentTransforms->SetNum(Num)
198 Перебор — for (TPair<FName, TSharedPtr<FArrayOfTransforms>>& Pair : ControlAndWorldTransforms)
200   Если (Pair.Value)
202     Вызывает Pair.Value->SetNum(Num)
```

<a id="sym-52598"></a>

## UE::AIE::FControlRigAndWorldTransforms::MakeCopy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 207 · function

```
void UE::AIE::FControlRigAndWorldTransforms::MakeCopy(FControlRigAndWorldTransforms & OutCopy) const
```

AST · строки 207–220

```
209 Записывает в OutCopy.ControlRig значение ControlRig
210 Записывает в OutCopy.ParentTransforms значение MakeShared<FArrayOfTransforms>()
211 Перебор — for (const TPair<FName, TSharedPtr<FArrayOfTransforms>>& Pair : ControlAndWorldTransforms)
213   Объявляет — TSharedPtr<FArrayOfTransforms> SharedPtr = MakeShared<FArrayOfTransforms>();
214   Вызывает OutCopy.AddWorldTransform(Pair.Key, SharedPtr)
216 Если (ParentTransforms.IsValid())
218   Вызывает OutCopy.SetNumOfTransforms(ParentTransforms->Num())
```

<a id="sym-52599"></a>

## UE::AIE::FSetTransformHelpers::SetConstrainedTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 231 · prototype

```
UE_API bool UE::AIE::FSetTransformHelpers::SetConstrainedTransform(FTransform LocalTransform,UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0053.md#sym-52011)

Комментарий исходника

```
get a copy of a transform and possibly use it to set a constrainted transform on a control, if this happens it returns true
```

<a id="sym-52600"></a>

## UE::AIE::FSetTransformHelpers::SetControlTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 233 · prototype

```
UE_API void UE::AIE::FSetTransformHelpers::SetControlTransform(const FEulerTransform & LocalTransform,UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0053.md#sym-52012)

Комментарий исходника

```
set a control transform from a local transform, will set a constrainted transform if one is needed, otherwise will just set a normal one.
```

<a id="sym-52601"></a>

## UE::AIE::FSetTransformHelpers::SetControlGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 235 · prototype

```
UE_API void UE::AIE::FSetTransformHelpers::SetControlGlobalTransform(const FTransform & GlobalTransform,UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0053.md#sym-52013)

Комментарий исходника

```
set a control transform from a global transform, will call SetControlTransform but handles doing the converstion to local space
```

<a id="sym-52602"></a>

## UE::AIE::FSetTransformHelpers::SetActorTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 239 · prototype

```
UE_API bool UE::AIE::FSetTransformHelpers::SetActorTransform(ISequencer * Sequencer,USceneComponent * SceneComponent,UMovieScene3DTransformSection * TransformSection,const TArray<FFrameNumber> & Frames,const TArray<FTransform> & WorldTransformsToSnapTo,const TArray<FTransform> & ParentWorldTransforms)
```

[Разбор связанной реализации](symbols-0053.md#sym-52014)

Комментарий исходника

```
set a set of tranfsorms on an scene component, will handle constraints
```

<a id="sym-52603"></a>

## UE::AIE::FSequencerTransformDependencies::GetTransformAffectingTracks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 252 · prototype

```
UE_API TArray<UMovieSceneTrack * > UE::AIE::FSequencerTransformDependencies::GetTransformAffectingTracks(UMovieScene * InMovieScene,const FMovieSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0053.md#sym-52016)

Комментарий исходника

```
Get the list of tracks in the moviescene with this binding that may effect the final transform of something in the binding.
Currently it will return a set of transform, control rig, attachment, path and  skeletal anim tracks.
```

<a id="sym-52604"></a>

## UE::AIE::FSequencerTransformDependencies::CalculateDependencies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 255 · prototype

```
UE_API void UE::AIE::FSequencerTransformDependencies::CalculateDependencies(ISequencer * InSequencer,AActor * InActor,TArray<UMovieSceneTrack * > & InTracks)
```

[Разбор связанной реализации](symbols-0053.md#sym-52017)

Комментарий исходника

```
Main function to calculate the dependencies for an actor and a set of tracks under that actor
```

<a id="sym-52605"></a>

## UE::AIE::FSequencerTransformDependencies::Compare

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 257 · prototype

```
UE_API bool UE::AIE::FSequencerTransformDependencies::Compare(FSequencerTransformDependencies & CopyInIfDifferent) const
```

[Разбор связанной реализации](symbols-0053.md#sym-52019)

Комментарий исходника

```
Compare 2 set of dependencies to see if they have changed.
```

<a id="sym-52606"></a>

## UE::AIE::FSequencerTransformDependencies::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 259 · prototype

```
UE_API void UE::AIE::FSequencerTransformDependencies::CopyFrom(const FSequencerTransformDependencies & Other)
```

[Разбор связанной реализации](symbols-0053.md#sym-52018)

Комментарий исходника

```
Copy other set of dependencies to this one
```

<a id="sym-52607"></a>

## UE::AIE::FSequencerTransformDependencies::IsEmpty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 261 · function

```
bool UE::AIE::FSequencerTransformDependencies::IsEmpty() const
```

AST · строки 261–261

```
261 Возвращает Tracks.Num() == 0
```

<a id="sym-52608"></a>

## UE::AIE::FSequencerTransformDependencies::GetBindingFromTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 271 · prototype

```
UE_API FMovieSceneBinding UE::AIE::FSequencerTransformDependencies::GetBindingFromTrack(UMovieScene * InMovieScene,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0053.md#sym-52015)

<a id="sym-52609"></a>

## UE::AIE::FSequencerTransformDependencies::CalculateTrackDependents

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 272 · prototype

```
UE_API void UE::AIE::FSequencerTransformDependencies::CalculateTrackDependents(ISequencer * InSequencer,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0053.md#sym-52020)

<a id="sym-52610"></a>

## UE::AIE::FSequencerTransformDependencies::AddTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 274 · prototype

```
UE_API void UE::AIE::FSequencerTransformDependencies::AddTrack(ISequencer * InSequencer,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0053.md#sym-52021)

Комментарий исходника

```
Add a track to the set of calculated onces and recursively get it's dependencies
```

<a id="sym-52611"></a>

## UE::AIE::FEvalHelpers::CalculateWorldTransforms

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 281 · prototype

```
UE_API bool UE::AIE::FEvalHelpers::CalculateWorldTransforms(UWorld * World,ISequencer * Sequencer,const FFrameTimeByIndex & FrameTimeByIndex,const TArray<int32> & Indices,TArray<FActorAndWorldTransforms> & Actors,TMap<UControlRig *,FControlRigAndWorldTransforms> & ControlRigs)
```

Комментарий исходника

```
The main evaluation function to use a sparse set of times and caclculate their world transforms for a set of sequencer actors/control rigs.
```

<a id="sym-52612"></a>

## UE::AIE::FEvalHelpers::EvaluateSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 285 · prototype

```
UE_API bool UE::AIE::FEvalHelpers::EvaluateSequencer(UWorld * World,ISequencer * Sequencer,const TSet<const UMovieSceneTrack * > & RelevantTracks)
```

[Разбор связанной реализации](symbols-0053.md#sym-52006)

Комментарий исходника

```
Evaluate sequencer for the relevant tracks, making sure depencencies such as constraints and control rigs also tick
```

<a id="sym-52613"></a>

## UE::AIE::FSequencerSelected::GetSelectedOutlinerGuids

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 305 · prototype

```
UE_API TArray<FGuid> UE::AIE::FSequencerSelected::GetSelectedOutlinerGuids(ISequencer * SequencerPtr)
```

[Разбор связанной реализации](symbols-0053.md#sym-52022)

<a id="sym-52614"></a>

## UE::AIE::FSequencerSelected::GetSelectedControlRigsAndBoundObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 306 · prototype

```
UE_API void UE::AIE::FSequencerSelected::GetSelectedControlRigsAndBoundObjects(ISequencer * SequencerPtr,TArray<FControlRigAndControlsAndTrack> & OutSelectedCRs,TArray<FObjectAndTrack> & OutBoundObjects)
```

[Разбор связанной реализации](symbols-0053.md#sym-52023)

<a id="sym-52615"></a>

## UE::AIE::FControlRigKeys::GetStartEndIndicesForControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 312 · prototype

```
UE_API bool UE::AIE::FControlRigKeys::GetStartEndIndicesForControl(UMovieSceneControlRigParameterSection * BaseSection,const FRigControlElement * ControlElement,int & OutStartIndex,int & OutEndIndex)
```

[Разбор связанной реализации](symbols-0053.md#sym-52024)

<a id="sym-52616"></a>

## UE::AIE::AssigneOrSetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 316 · function

```
void UE::AIE::AssigneOrSetValue(ChannelType * Channel,ValueType Value,const FFrameNumber & FrameNumber,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 316–331

```
318 Объявляет — using namespace UE::MovieScene;
320 Объявляет — TArray<FKeyHandle> KeysAtCurrentTime;
321 Вызывает Channel->GetKeys(TRange<FFrameNumber>(FrameNumber), nullptr, &KeysAtCurrentTime)
322 Если (KeysAtCurrentTime.Num() > 0)
324   Вызывает AssignValue(Channel, KeysAtCurrentTime[0], Value)
326 Иначе
328   Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(Channel, FrameNumber, DefaultInterpolation);
329   Вызывает AddKeyToChannel(Channel, FrameNumber, Value, Interpolation)
```

<a id="sym-52617"></a>

## UE::AIE::SetCurrentKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 336 · function

```
void UE::AIE::SetCurrentKeys(TArrayView<ChannelType * > Channels,int32 StartIndex,int32 EndIndex,EMovieSceneKeyInterpolation DefaultInterpolation,const FFrameNumber & FrameNumber)
```

AST · строки 336–348

```
338 Объявляет — ValueType Value = 0.0;
339 Объявляет — FFrameTime FrameTime(FrameNumber);
340 Цикл — for (int32 Index = StartIndex; Index <= EndIndex; ++Index)
342   Объявляет — ChannelType* Channel = Channels[Index];
343   Если (Channel->Evaluate(FrameTime, Value))
345     Вызывает AssigneOrSetValue(Channel, Value, FrameNumber, DefaultInterpolation)
```

<a id="sym-52618"></a>

## UE::AIE::FControlRigWorldTransformProvider::FControlRigWorldTransformProvider

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 352 · prototype

```
UE::AIE::FControlRigWorldTransformProvider::FControlRigWorldTransformProvider(AActor * InActor,USceneComponent * InComponent,UControlRig * InControlRig,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0053.md#sym-52025)

<a id="sym-52619"></a>

## UE::AIE::FControlRigWorldTransformProvider::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 354 · prototype

```
bool UE::AIE::FControlRigWorldTransformProvider::IsValid() const
```

[Разбор связанной реализации](symbols-0053.md#sym-52026)

<a id="sym-52620"></a>

## UE::AIE::FControlRigWorldTransformProvider::GetTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 355 · prototype

```
FTransform UE::AIE::FControlRigWorldTransformProvider::GetTransform(const FName & InControlName,const bool bUpdateAnimation=false) const
```

[Разбор связанной реализации](symbols-0053.md#sym-52027)

<a id="sym-52621"></a>

## UE::AIE::FControlRigWorldTransformProvider::GetComponentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Public/Tools/EvaluateSequencerTools.h, строка 356 · prototype

```
FTransform UE::AIE::FControlRigWorldTransformProvider::GetComponentTransform(const bool bUpdateAnimation=false) const
```

[Разбор связанной реализации](symbols-0053.md#sym-52028)

<a id="sym-52622"></a>

## FControlRigSplineModule::StartupModule

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineModule.cpp, строка 5 · function

```
void FControlRigSplineModule::StartupModule()
```

AST · строки 5–8

```
6 Пустое тело функции.
```

<a id="sym-52623"></a>

## FControlRigSplineModule::ShutdownModule

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineModule.cpp, строка 10 · function

```
void FControlRigSplineModule::ShutdownModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-52624"></a>

## ControlRigBaseSpline::ControlRigBaseSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 9 · function

```
ControlRigBaseSpline::ControlRigBaseSpline(const TArrayView<const FVector> & InControlPoints,const uint16 InDegree,bool bInClosed)
```

AST · строки 9–29

```
10 Инициализирует — : Degree(InDegree) , bClosed(bInClosed)
13 Если (bClosed)
15   Объявляет — int32 NumPoints = InControlPoints.Num() + Degree;
16   Вызывает ControlPoints.Reserve(NumPoints)
18   Объявляет — int32 Index = InControlPoints.Num() - FMath::RoundToPositiveInfinity((float)Degree/2);
19   Цикл с условием — while (ControlPoints.Num() < NumPoints)
21     Записывает в Index значение (Index+1)%InControlPoints.Num()
22     Вызывает ControlPoints.Add(InControlPoints[Index])
25 Иначе
27   Записывает в ControlPoints значение InControlPoints
```

<a id="sym-52625"></a>

## ControlRigBaseSpline::GetControlPointsWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 31 · function

```
TArray<FVector> ControlRigBaseSpline::GetControlPointsWithoutDuplicates()
```

AST · строки 31–48

```
33 Если (bClosed)
35   Объявляет — const int32 NumPoints = ControlPoints.Num() - Degree;
36   Объявляет — const int32 NumInitPointsToIgnore = FMath::RoundToPositiveInfinity((float)Degree/2) - 1;
38   Объявляет — TArray<FVector> ReducedControlPoints;
39   Вызывает ReducedControlPoints.Reserve(NumPoints)
40   Цикл — for (int32 i=0; i<NumPoints; ++i)
42     Вызывает ReducedControlPoints.Add(ControlPoints[i+NumInitPointsToIgnore])
44   Возвращает ReducedControlPoints
47 Возвращает ControlPoints
```

<a id="sym-52626"></a>

## ControlRigBaseSpline::GetControlIndicesWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 50 · function

```
TArray<uint16> ControlRigBaseSpline::GetControlIndicesWithoutDuplicates()
```

AST · строки 50–73

```
52 Если (bClosed)
54   Объявляет — const int32 NumPoints = ControlPoints.Num() - Degree;
55   Объявляет — const int32 NumInitPointsToIgnore = FMath::RoundToPositiveInfinity((float)Degree/2) - 1;
57   Объявляет — TArray<uint16> ReducedControlIndices;
58   Вызывает ReducedControlIndices.Reserve(NumPoints)
59   Цикл — for (int32 i=0; i<NumPoints; ++i)
61     Вызывает ReducedControlIndices.Add(i+NumInitPointsToIgnore)
63   Возвращает ReducedControlIndices
66 Объявляет — TArray<uint16> ControlIndices;
67 Вызывает ControlIndices.SetNumUninitialized(ControlPoints.Num())
68 Цикл — for(int32 i = 0; i<ControlPoints.Num(); ++i)
70   Записывает в ControlIndices[i] значение i
72 Возвращает ControlIndices
```

<a id="sym-52627"></a>

## ControlRigBaseSpline::SetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 75 · function

```
void ControlRigBaseSpline::SetControlPoints(const TArrayView<const FVector> & InControlPoints)
```

AST · строки 75–91

```
77 Если (bClosed)
79   Объявляет — int32 CurIndex = 0;
80   Объявляет — int32 Index = InControlPoints.Num() - FMath::RoundToPositiveInfinity((float)Degree/2);
81   Цикл с условием — while (CurIndex < ControlPoints.Num())
83     Записывает в Index значение (Index+1)%InControlPoints.Num()
84     Записывает в ControlPoints[CurIndex++] значение InControlPoints[Index]
87 Иначе
89   Записывает в ControlPoints значение InControlPoints
```

<a id="sym-52628"></a>

## ControlRigBSpline::ControlRigBSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 93 · function

```
ControlRigBSpline::ControlRigBSpline(const TArrayView<const FVector> & InControlPoints,const uint16 InDegree,const bool bInClosed,bool bInClamped)
```

AST · строки 93–123

```
94 Инициализирует — : ControlRigBaseSpline(InControlPoints, InDegree, bInClosed)
96 Объявляет — const uint16 N = ControlPoints.Num() - 1;
97 Объявляет — const uint16 P = Degree;
98 Объявляет — const uint16 M = N + P + 1;
99 Вызывает KnotVector.SetNumZeroed(M+1)
102 Если (bInClamped && !bInClosed)
104   Цикл — for (int32 i=M-P; i<=M; ++i)
106     Записывает в KnotVector[i] значение 1.f
109   Объявляет — float Dk = 1.f/(M-P - (P+1) +1);
110   Цикл — for (int32 i=P+1; i<M-P; ++i)
112     Записывает в KnotVector[i] значение (i-P)*Dk
115 Иначе
117   Объявляет — float Dk = 1.f / M;
118   Цикл — for (int32 i = 0; i<M+1; ++i)
120     Записывает в KnotVector[i] значение i*Dk
```

<a id="sym-52629"></a>

## ControlRigBSpline::GetPointAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 125 · function

```
FVector ControlRigBSpline::GetPointAtParam(float Param)
```

AST · строки 125–181

```
130 Объявляет — const float ClampedU = FMath::Clamp(Param, 0.f, 1.f);
132 Объявляет — const uint16 N = ControlPoints.Num() - 1;
133 Объявляет — const uint16 P = Degree;
134 Объявляет — const uint16 M = N + P + 1;
137 Объявляет — const float Min = KnotVector[P] + KINDA_SMALL_NUMBER;
138 Объявляет — const float Max = KnotVector[M-P] - KINDA_SMALL_NUMBER;
139 Объявляет — const float U = Min + ClampedU*(Max-Min);
142 Объявляет — uint16 K = 0;
145 Цикл — for (uint16 i=0; i<KnotVector.Num()-1; ++i)
147   Если ((FMath::IsNearlyEqual(KnotVector[i], U)) || (KnotVector[i] < U && KnotVector[i+1] > U))
150     Записывает в K значение i
151     Выходит из ближайшего цикла или switch — break;
156 Объявляет — TArray<FVector> WorkingPoints;
157 Вызывает WorkingPoints.SetNum(P+1)
158 Цикл — for (int32 i=K-P; i<=K; ++i)
160   Записывает в WorkingPoints[i-(K-P)] значение ControlPoints[i]
163 Цикл — for (uint16 R = 1; R <= Degree; ++R)
165   Объявляет — uint16 StartCPIndex = K-P+R;
166   Объявляет — uint16 EndCPIndex = K;
167   Если (FMath::IsNearlyEqual(KnotVector[StartCPIndex], U))
169     Переходит к следующей итерации — continue;
172   Объявляет — uint16 Index = 0;
173   Цикл — for (uint16 i = StartCPIndex; i <= EndCPIndex; ++i, ++Index)
175     Объявляет — float Air = (U - KnotVector[i]) / (KnotVector[i+P-R+1] - KnotVector[i]);
176     Записывает в WorkingPoints[Index] значение (1-Air) * WorkingPoints[Index] + Air * WorkingPoints[Index+1]
180 Возвращает WorkingPoints[0]
```

<a id="sym-52630"></a>

## ControlRigHermite::ControlRigHermite

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 183 · function

```
ControlRigHermite::ControlRigHermite(const TArrayView<const FVector> & InControlPoints,const bool bInClosed)
```

AST · строки 183–199

```
184 Инициализирует — : ControlRigBaseSpline(InControlPoints, 4, bInClosed)
186 Если (bClosed)
188   Вызывает SegmentPoints.Append(ControlPoints)
189   Записывает в NumSegments значение SegmentPoints.Num() - 4
191 Иначе
193   Вызывает SegmentPoints.Reserve(ControlPoints.Num()+2)
194   Вызывает SegmentPoints.Add(ControlPoints[0] + ControlPoints[0] - ControlPoints[1])
195   Вызывает SegmentPoints.Append(ControlPoints)
196   Вызывает SegmentPoints.Add(ControlPoints.Last() + ControlPoints.Last() - ControlPoints[ControlPoints.Num()-2])
197   Записывает в NumSegments значение SegmentPoints.Num() - 3
```

<a id="sym-52631"></a>

## ControlRigHermite::SetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 201 · function

```
void ControlRigHermite::SetControlPoints(const TArrayView<const FVector> & InControlPoints)
```

AST · строки 201–217

```
203 Вызывает ControlRigBaseSpline::SetControlPoints(InControlPoints)
205 Вызывает SegmentPoints.Reset()
206 Если (bClosed)
208   Вызывает SegmentPoints.Append(ControlPoints)
210 Иначе
212   Вызывает SegmentPoints.Reserve(ControlPoints.Num()+2)
213   Вызывает SegmentPoints.Add(ControlPoints[0] + ControlPoints[0] - ControlPoints[1])
214   Вызывает SegmentPoints.Append(ControlPoints)
215   Вызывает SegmentPoints.Add(ControlPoints.Last() + ControlPoints.Last() - ControlPoints[ControlPoints.Num()-2])
```

<a id="sym-52632"></a>

## Hermite

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 219 · function

```
FVector Hermite(const FVector & P0,const FVector & P1,const FVector & M0,const FVector & M1,float Param)
```

AST · строки 219–233

```
223 Объявляет — const float T = Param;
224 Объявляет — const float T2 = T*T;
225 Объявляет — const float T3 = T2*T;
227 Объявляет — const float H00 = 2*T3 - 3*T2 + 1;
228 Объявляет — const float H10 = T3 - 2*T2 + T;
229 Объявляет — const float H01 = -2*T3 + 3*T2;
230 Объявляет — const float H11 = T3 - T2;
232 Возвращает H00*P0 + H10*M0 + H01*P1 + H11*M1
```

<a id="sym-52633"></a>

## ControlRigHermite::GetPointAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 235 · function

```
FVector ControlRigHermite::GetPointAtParam(float Param)
```

AST · строки 235–265

```
237 Объявляет — const float ClampedParam = FMath::Clamp(Param, 0.f, 1.f);
239 Объявляет — const float ParamIntervals = 1.f / (float) NumSegments;
240 Объявляет — uint16 SegmentIndex = FMath::Floor(ClampedParam / ParamIntervals);
241 Если (SegmentIndex >= NumSegments)
243   Записывает в SegmentIndex значение NumSegments-1
246 Объявляет — uint16 P3Index = SegmentIndex + 3;
247 Записывает в P3Index значение (P3Index < SegmentPoints.Num()) ? P3Index : SegmentPoints.Num()-1
248 Объявляет — const uint16 P0Index = P3Index - 3;
249 Объявляет — const uint16 P1Index = P3Index - 2;
250 Объявляет — const uint16 P2Index = P3Index - 1;
252 Объявляет — const float StartSegmentParam = SegmentIndex * ParamIntervals;
253 Объявляет — const float T = FMath::Clamp((ClampedParam-StartSegmentParam)/ParamIntervals, 0.f, 1.f);
255 Объявляет — const FVector& P0 = SegmentPoints[P0Index];
256 Объявляет — const FVector& P1 = SegmentPoints[P1Index];
257 Объявляет — const FVector& P2 = SegmentPoints[P2Index];
258 Объявляет — const FVector& P3 = SegmentPoints[P3Index];
261 Объявляет — static const float Tension = 0.5f;
262 Объявляет — const FVector M1 = Tension * (P2 - P0);
263 Объявляет — const FVector M2 = Tension * (P3 - P1);
264 Возвращает Hermite(P1, P2, M1, M2, T)
```

<a id="sym-52634"></a>

## FControlRigSplineImpl::~FControlRigSplineImpl

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 267 · function

```
FControlRigSplineImpl::~FControlRigSplineImpl()
```

AST · строки 267–274

```
269 Если (Spline)
271   Операция — delete Spline
272   Записывает в Spline значение nullptr
```

<a id="sym-52635"></a>

## FControlRigSplineImpl::GetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 276 · function

```
TArray<FVector> & FControlRigSplineImpl::GetControlPoints()
```

Границы Ctags · строки 276–280

```
278 Вызывает check(Spline)
279 Возвращает Spline->GetControlPoints()
```

<a id="sym-52636"></a>

## FControlRigSplineImpl::GetControlTransforms

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 282 · function

```
TArray<FTransform> & FControlRigSplineImpl::GetControlTransforms()
```

Границы Ctags · строки 282–285

```
284 Возвращает ControlTransforms
```

<a id="sym-52637"></a>

## FControlRigSplineImpl::GetControlPointsWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 287 · function

```
TArray<FVector> FControlRigSplineImpl::GetControlPointsWithoutDuplicates()
```

AST · строки 287–291

```
289 Вызывает check(Spline)
290 Возвращает Spline->GetControlPointsWithoutDuplicates()
```

<a id="sym-52638"></a>

## FControlRigSplineImpl::GetControlTransformsWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 293 · function

```
TArray<FTransform> FControlRigSplineImpl::GetControlTransformsWithoutDuplicates()
```

AST · строки 293–312

```
295 Вызывает check(Spline)
296 Объявляет — TArray<uint16> ControlIndices = Spline->GetControlIndicesWithoutDuplicates();
297 Объявляет — TArray<FTransform> Transforms;
298 Вызывает Transforms.Reserve(ControlIndices.Num())
299 Перебор — for (const uint16& Index : ControlIndices)
301   Объявляет — int32 WrappedIndex = int32(Index);
305   Если (!ControlTransforms.IsValidIndex(WrappedIndex))
307     Записывает в WrappedIndex значение WrappedIndex % ControlTransforms.Num()
309   Вызывает Transforms.Add(ControlTransforms[WrappedIndex])
311 Возвращает Transforms
```

<a id="sym-52639"></a>

## FControlRigSplineImpl::GetDegree

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 314 · function

```
uint8 FControlRigSplineImpl::GetDegree() const
```

AST · строки 314–318

```
316 Вызывает check(Spline)
317 Возвращает Spline->GetDegree()
```

<a id="sym-52640"></a>

## FControlRigSplineImpl::NumSamples

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 320 · function

```
uint16 FControlRigSplineImpl::NumSamples() const
```

Возвращает результат SamplesArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает SamplesArray.Num()
```

<a id="sym-52641"></a>

## FControlRigSpline::FControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 325 · function

```
FControlRigSpline::FControlRigSpline(const FControlRigSpline & InOther)
```

Выполняет присваивание SplineData из InOther.SplineData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–328

```
327 Записывает в SplineData значение InOther.SplineData
```

<a id="sym-52642"></a>

## FControlRigSpline::operator =

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 330 · function

```
FControlRigSpline & FControlRigSpline::operator =(const FControlRigSpline & InOther)
```

Границы Ctags · строки 330–334

```
332 Записывает в SplineData значение InOther.SplineData
333 Возвращает *this
```

<a id="sym-52643"></a>

## FControlRigSpline::GetDegree

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 336 · function

```
uint8 FControlRigSpline::GetDegree() const
```

AST · строки 336–343

```
338 Если (!SplineData.IsValid())
340   Возвращает 0
342 Возвращает SplineData->GetDegree()
```

<a id="sym-52644"></a>

## FControlRigSpline::SetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 345 · function

```
void FControlRigSpline::SetControlPoints(const TArrayView<const FVector> & InPoints,const ESplineType SplineMode,const bool bInClosed,const int32 SamplesPerSegment,const float Compression,const float Stretch)
```

AST · строки 345–356

```
347 Объявляет — TArray<FTransform> Transforms;
348 Вызывает Transforms.Reserve(InPoints.Num())
349 Перебор — for (const FVector& Point : InPoints)
351   Объявляет — FTransform Transform = FTransform::Identity;
352   Вызывает Transform.SetTranslation(Point)
353   Вызывает Transforms.Add(Transform)
355 Возвращает SetControlTransforms(Transforms, SplineMode, bInClosed, SamplesPerSegment, Compression, Stretch)
```

<a id="sym-52645"></a>

## FControlRigSpline::SetControlTransforms

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 358 · function

```
void FControlRigSpline::SetControlTransforms(const TArrayView<const FTransform> & InTransforms,const ESplineType SplineMode,const bool bInClosed,const int32 SamplesPerSegment,const float Compression,const float Stretch)
```

AST · строки 358–577

```
360 Объявляет — const int32 ControlPointsCount = InTransforms.Num();
361 Если (ControlPointsCount < 4)
363   Завершает вызов без значения
366 Если (SamplesPerSegment < 1)
368   Завершает вызов без значения
371 Если (!SplineData.IsValid())
373   Записывает в SplineData значение MakeShared<FControlRigSplineImpl>()
376 Объявляет — TArray<FTransform> OldControlTransforms;
377 Если (SplineData->Spline)
379   Записывает в OldControlTransforms значение SplineData->GetControlTransformsWithoutDuplicates()
382 Объявляет — bool bControlPointsChanged = false;
383 Объявляет — const bool bNumControlPointsChanged = (SplineData->Spline) ? OldControlTransforms.Num() != ControlPointsCount : true;
384 Если (!bNumControlPointsChanged)
386   Цикл — for (int32 i=0; i<ControlPointsCount; ++i)
388     Если (!InTransforms[i].Equals(OldControlTransforms[i]))
390       Записывает в bControlPointsChanged значение true
391       Выходит из ближайшего цикла или switch — break;
395 Иначе
397   Записывает в bControlPointsChanged значение true
400 Объявляет — const bool bSplineModeChanged = SplineMode != SplineData->SplineMode;
401 Объявляет — const bool bSamplesCountChanged = SamplesPerSegment != SplineData->SamplesPerSegment;
402 Объявляет — const bool bStretchChanged = Stretch != SplineData->Stretch || Compression != SplineData->Compression;
403 Объявляет — const bool bClosedChanged = bInClosed != SplineData->bClosed;
404 Если (!bSplineModeChanged && !bControlPointsChanged && !bSamplesCountChanged && !bStretchChanged && !bClosedChanged)
406   Завершает вызов без значения
409 Записывает в SplineData->ControlTransforms значение InTransforms
410 Записывает в SplineData->SplineMode значение SplineMode
411 Записывает в SplineData->bClosed значение bInClosed
412 Записывает в SplineData->SamplesPerSegment значение SamplesPerSegment
413 Записывает в SplineData->Compression значение Compression
414 Записывает в SplineData->Stretch значение Stretch
417 Если (bControlPointsChanged || bSplineModeChanged || bClosedChanged)
419   Объявляет — TArray<FVector> ControlPoints;
420   Вызывает ControlPoints.Reserve(InTransforms.Num())
421   Перебор — for (const FTransform& Transform : InTransforms)
423     Вызывает ControlPoints.Add(Transform.GetTranslation())
426   Если (bNumControlPointsChanged || bSplineModeChanged || bClosedChanged)
429     Если (SplineData->Spline)
431       Операция — delete SplineData->Spline
432       Записывает в SplineData->Spline значение nullptr
435     Выбор ветви — switch (SplineMode)
437       Ветка ESplineType::BSpline
439         Записывает в SplineData->Spline значение new ControlRigBSpline(ControlPoints, 3, bInClosed, true)
440         Выходит из ближайшего цикла или switch — break;
442       Ветка ESplineType::Hermite
445         Записывает в SplineData->Spline значение new ControlRigHermite(ControlPoints, bInClosed)
446         Выходит из ближайшего цикла или switch — break;
448       Ветка default
450         Вызывает checkNoEntry()
451         Выходит из ближайшего цикла или switch — break;
455   Иначе
455     Если (bControlPointsChanged)
457       Вызывает SplineData->Spline->SetControlPoints(ControlPoints)
462 Если (bControlPointsChanged || bSplineModeChanged || bSamplesCountChanged || bStretchChanged || bClosedChanged)
465   Объявляет — const int32 NumSamples = (ControlPointsCount-1) * SamplesPerSegment;
466   Вызывает SplineData->SamplesArray.SetNumUninitialized(NumSamples, EAllowShrinking::No)
469   Объявляет — float U = 0.f;
470   Объявляет — const float DeltaU = 1.f/(NumSamples-1);
471   Цикл — for (int32 i=0; i<NumSamples; ++i, U+=DeltaU)
473     Вызывает SplineData->SamplesArray[i].SetTranslation(SplineData->Spline->GetPointAtParam(U))
477   Записывает в U значение 0.f
478   Цикл — for (int32 i=0; i<NumSamples; ++i, U+=DeltaU)
481     Объявляет — FVector Tangent = TangentAtParam(U);
482     Вызывает Tangent.Normalize()
484     Объявляет — FVector UpVector = FVector::UnitY();
485     Объявляет — FVector Binormal = Tangent.Cross(UpVector);
486     Вызывает Binormal.Normalize()
487     Записывает в UpVector значение Binormal.Cross(Tangent)
488     Вызывает UpVector.Normalize()
490     Объявляет — FMatrix Matrix(Tangent, UpVector, Binormal, FVector::ZeroVector);
491     Вызывает SplineData->SamplesArray[i].SetRotation(Matrix.ToQuat())
492     Вызывает SplineData->SamplesArray[i].SetScale3D(FVector(1.f,1.f,1.f))
494     Объявляет — FTransform& ParallelTransform = SplineData->SamplesArray[i];
496     Объявляет — int32 PrevIndex = U*(ControlPointsCount-1);
497     Объявляет — int32 NextIndex = PrevIndex+1;
498     Если (!InTransforms.IsValidIndex(NextIndex))
500       Операция — PrevIndex--
501       Операция — NextIndex--
505     Объявляет — const float UPrev = PrevIndex / (float)(ControlPointsCount-1);
506     Объявляет — const float UNext = NextIndex / (float)(ControlPointsCount-1);
507     Объявляет — const float Interp = (U - UPrev) / (UNext - UPrev);
509     Объявляет — const FTransform TransportedTransformPrev = ParallelTransform * InTransforms[PrevIndex];
510     Объявляет — const FTransform TransportedTransformNext = ParallelTransform * InTransforms[NextIndex];
511     Объявляет — const FQuat DiffRotation = FQuat::Slerp(InTransforms[PrevIndex].GetRotation(), InTransforms[NextIndex].GetRotation(), Interp);
513     Объявляет — FVector UpVectorRotated = DiffRotation.RotateVector(FVector::UnitY());
514     Объявляет — FVector BinormalRotated = Tangent.Cross(UpVectorRotated);
515     Вызывает BinormalRotated.Normalize()
516     Записывает в UpVectorRotated значение BinormalRotated.Cross(Tangent)
517     Вызывает UpVectorRotated.Normalize()
518     Объявляет — FMatrix MatrixRotated(Tangent, UpVectorRotated, BinormalRotated, FVector::ZeroVector);
519     Вызывает SplineData->SamplesArray[i].SetRotation(MatrixRotated.ToQuat())
520     Вызывает SplineData->SamplesArray[i].SetScale3D(FVector(1.f,1.f,1.f))
524   Если (!bSplineModeChanged && !bSamplesCountChanged && !bNumControlPointsChanged && !bClosedChanged)
526     Если (SplineData->InitialLengths.Num() > 0)
528       Объявляет — const TArray<FTransform> SamplesBeforeCorrect = SplineData->SamplesArray;
529       Цикл — for (int32 i = 0; i < ControlPointsCount - 1; ++i)
531         Цикл — for (int32 j = (i == 0) ? 1 : 0; j < SamplesPerSegment; ++j)
533           Объявляет — const int32 CurSampleIndex = i * SamplesPerSegment + j;
534           Объявляет — const int32 PrevSampleIndex = CurSampleIndex - 1;
535           Если (!SplineData->InitialLengths.IsValidIndex(PrevSampleIndex))
537             Выходит из ближайшего цикла или switch — break;
541           Объявляет — FVector Dir = SamplesBeforeCorrect[CurSampleIndex].GetTranslation() - SamplesBeforeCorrect[PrevSampleIndex].GetTranslation();
542           Вызывает Dir.Normalize()
544           Объявляет — float InitialLength = SplineData->InitialLengths[PrevSampleIndex];
546           Объявляет — float CurrentLength = (SplineData->SamplesArray[CurSampleIndex].GetTranslation() - SplineData->SamplesArray[PrevSampleIndex].GetTranslation()).Dot(Dir);
547           Объявляет — float FixedLength = FMath::Clamp(CurrentLength, (Compression > 0.f) ? InitialLength * Compression : CurrentLength, (Stretch > 0.f) ? InitialLength * Stretch : CurrentLength);
551           Вызывает SplineData->SamplesArray[CurSampleIndex].SetTranslation(SplineData->SamplesArray[PrevSampleIndex].GetTranslation() + Dir * FixedLength)
558   Если (SplineData->SamplesArray.Num() > 0)
560     Вызывает SplineData->AccumulatedLenth.SetNumUninitialized(SplineData->SamplesArray.Num(), EAllowShrinking::No)
561     Записывает в SplineData->AccumulatedLenth[0] значение 0.f
562     Если (bSplineModeChanged || bClosedChanged || bSamplesCountChanged || bNumControlPointsChanged)
564       Вызывает SplineData->InitialLengths.SetNumUninitialized(SplineData->SamplesArray.Num() - 1)
566     Цикл — for (int32 i = 1; i < SplineData->SamplesArray.Num(); ++i)
568       Объявляет — float CurrentLength = FVector::Distance(SplineData->SamplesArray[i - 1].GetTranslation(), SplineData->SamplesArray[i].GetTranslation());
569       Если (bSplineModeChanged || bClosedChanged || bSamplesCountChanged || bNumControlPointsChanged)
571         Записывает в SplineData->InitialLengths[i-1] значение CurrentLength
573       Записывает в SplineData->AccumulatedLenth[i] значение SplineData->AccumulatedLenth[i - 1] + CurrentLength
```

<a id="sym-52646"></a>

## FControlRigSpline::PositionAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 579 · function

```
FVector FControlRigSpline::PositionAtParam(const float InParam) const
```

AST · строки 579–595

```
581 Если (!SplineData.IsValid())
583   Возвращает FVector()
586 Объявляет — const float ClampedU = FMath::Clamp<float>(InParam, 0.f, 1.f);
588 Объявляет — const int32 LastIndex = SplineData->SamplesArray.Num() - 1;
589 Объявляет — const float fIndexPrev = ClampedU * LastIndex;
590 Объявляет — const int32 IndexPrev = FMath::Floor<int32>(fIndexPrev);
591 Объявляет — const float ULocal = fIndexPrev - IndexPrev;
592 Объявляет — const int32 IndexNext = (IndexPrev < LastIndex) ? IndexPrev + 1 : IndexPrev;
594 Возвращает SplineData->SamplesArray[IndexPrev].GetTranslation() * (1.f - ULocal) + SplineData->SamplesArray[IndexNext].GetTranslation() * ULocal
```

<a id="sym-52647"></a>

## FControlRigSpline::TransformAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 597 · function

```
FTransform FControlRigSpline::TransformAtParam(const float InParam) const
```

AST · строки 597–618

```
599 Если (!SplineData.IsValid())
601   Возвращает FTransform()
604 Объявляет — const float ClampedU = FMath::Clamp<float>(InParam, 0.f, 1.f);
606 Объявляет — const int32 LastIndex = SplineData->SamplesArray.Num() - 1;
607 Объявляет — const float fIndexPrev = ClampedU * LastIndex;
608 Объявляет — const int32 IndexPrev = FMath::Floor<int32>(fIndexPrev);
609 Объявляет — const float ULocal = fIndexPrev - IndexPrev;
610 Объявляет — const int32 IndexNext = (IndexPrev < LastIndex) ? IndexPrev + 1 : IndexPrev;
612 Объявляет — FTransform Result;
613 Объявляет — FQuat Rotation = FQuat::Slerp(SplineData->SamplesArray[IndexPrev].GetRotation(), SplineData->SamplesArray[IndexNext].GetRotation(), ULocal);
614 Вызывает Rotation.Normalize()
615 Вызывает Result.SetRotation(Rotation)
616 Вызывает Result.LerpTranslationScale3D(SplineData->SamplesArray[IndexPrev], SplineData->SamplesArray[IndexNext], ScalarRegister(ULocal))
617 Возвращает Result
```

<a id="sym-52648"></a>

## FControlRigSpline::TangentAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 620 · function

```
FVector FControlRigSpline::TangentAtParam(const float InParam) const
```

AST · строки 620–655

```
622 Если (!SplineData.IsValid())
624   Возвращает FVector()
627 Объявляет — const float ClampedU = FMath::Clamp<float>(InParam, 0.f, 1.f);
629 Объявляет — const int32 LastIndex = SplineData->SamplesArray.Num() - 1;
630 Объявляет — const float fIndexPrev = ClampedU * LastIndex;
631 Объявляет — int32 IndexPrev = FMath::Floor<int32>(fIndexPrev);
632 Объявляет — const float ULocal = fIndexPrev - IndexPrev;
633 Объявляет — int32 IndexNext = IndexPrev + 1;
635 Если (IndexNext > LastIndex)
637   Операция — IndexPrev--
638   Операция — IndexNext--
641 Объявляет — const FVector TangentStart = SplineData->SamplesArray[IndexNext].GetTranslation() - SplineData->SamplesArray[IndexPrev].GetTranslation();
642 Если (IndexNext + 1 < SplineData->SamplesArray.Num())
644   Объявляет — const FVector TangentEnd = SplineData->SamplesArray[IndexNext+1].GetTranslation() - SplineData->SamplesArray[IndexNext].GetTranslation();
646   Объявляет — const FQuat FullQuat = FRigVMMathLibrary::FindQuatBetweenVectors(TangentStart, TangentEnd);
647   Объявляет — const FQuat PartialQuat = FQuat::Slerp(FQuat::Identity, FullQuat, ULocal);
649   Объявляет — const FVector Result = PartialQuat.RotateVector(TangentStart);
651   Возвращает Result
654 Возвращает TangentStart
```

<a id="sym-52649"></a>

## FControlRigSpline::LengthAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineTypes.cpp, строка 657 · function

```
float FControlRigSpline::LengthAtParam(const float InParam) const
```

AST · строки 657–673

```
659 Если (!SplineData.IsValid())
661   Возвращает 0.f
664 Объявляет — const float ClampedU = FMath::Clamp<float>(InParam, 0.f, 1.f);
666 Объявляет — const int32 LastIndex = SplineData->SamplesArray.Num() - 1;
667 Объявляет — const float fIndexPrev = ClampedU * LastIndex;
668 Объявляет — const int32 IndexPrev = FMath::Floor<int32>(fIndexPrev);
669 Объявляет — const float ULocal = fIndexPrev - IndexPrev;
670 Объявляет — const int32 IndexNext = (IndexPrev < LastIndex) ? IndexPrev + 1 : IndexPrev;
672 Возвращает SplineData->AccumulatedLenth[IndexPrev] * (1.f - ULocal) + SplineData->AccumulatedLenth[IndexNext] * ULocal
```

<a id="sym-52650"></a>

## ApplyPrimarySecondaryAxis

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 12 · function

```
FTransform ApplyPrimarySecondaryAxis(const FTransform & OriginalTransform,const FVector & PrimaryAxis,const FVector & SecondaryAxis)
```

AST · строки 12–32

```
14 Объявляет — FTransform Transform = OriginalTransform;
15 Если (!PrimaryAxis.IsNearlyZero())
17   Объявляет — FVector Axis = Transform.TransformVectorNoScale(PrimaryAxis);
18   Объявляет — FVector Target1 = Transform.GetRotation().GetForwardVector();
19   Объявляет — FQuat Rotation1 = FQuat::FindBetweenNormals(Axis, Target1);
20   Вызывает Transform.SetRotation((Rotation1 * Transform.GetRotation()).GetNormalized())
23 Если (!SecondaryAxis.IsNearlyZero())
25   Объявляет — FVector Axis = Transform.TransformVectorNoScale(SecondaryAxis);
26   Объявляет — FVector Target1 = Transform.GetRotation().GetUpVector();
27   Объявляет — FQuat Rotation1 = FQuat::FindBetweenNormals(Axis, Target1);
28   Вызывает Transform.SetRotation((Rotation1 * Transform.GetRotation()).GetNormalized())
31 Возвращает Transform
```

<a id="sym-52651"></a>

## FRigUnit_ControlRigSplineFromPoints_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 34 · function

```
FRigUnit_ControlRigSplineFromPoints_Execute()
```

AST · строки 34–47

```
37 Записывает в Spline значение FControlRigSpline()
39 Если (Points.Num() < 4)
41   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Cannot create a spline with less than 4 points (%d received)."), Points.Num())
42   Завершает вызов без значения
45 Объявляет — const TArrayView<const FVector> PointsView(Points.GetData(), Points.Num());
46 Вызывает Spline.SetControlPoints(PointsView, SplineMode, bClosed, SamplesPerSegment, Compression, Stretch)
```

<a id="sym-52652"></a>

## FRigUnit_ControlRigSplineFromTransforms_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 49 · function

```
FRigUnit_ControlRigSplineFromTransforms_Execute()
```

AST · строки 49–62

```
52 Записывает в Spline значение FControlRigSpline()
54 Если (Transforms.Num() < 4)
56   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Cannot create a spline with less than 4 transforms (%d received)."), Transforms.Num())
57   Завершает вызов без значения
60 Объявляет — const TArrayView<const FTransform> TransformsView(Transforms.GetData(), Transforms.Num());
61 Вызывает Spline.SetControlTransforms(TransformsView, SplineMode, bClosed, SamplesPerSegment, Compression, Stretch)
```

<a id="sym-52653"></a>

## FRigUnit_SetSplinePoints_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 64 · function

```
FRigUnit_SetSplinePoints_Execute()
```

AST · строки 64–97

```
66 Если (!Spline.SplineData.IsValid())
68   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline.")
69   Завершает вызов без значения
72 Если (Spline.SplineData->Spline == nullptr)
74   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
75   Завершает вызов без значения
78 Если (!Spline.SplineData->bClosed)
80   Если (Points.Num() != Spline.SplineData->GetControlTransforms().Num())
82     Вызывает UE_LOGF(LogControlRig, Error, "Number of input points does not match the number of point in the spline.")
83     Завершает вызов без значения
86 Иначе
86   Если (Points.Num() != Spline.SplineData->GetControlTransforms().Num() - Spline.GetDegree())
88     Если (Points.Num() != Spline.SplineData->GetControlTransforms().Num())
90       Вызывает UE_LOGF(LogControlRig, Error, "Number of input points does not match the number of point in the spline.")
91       Завершает вызов без значения
95 Объявляет — const TArrayView<const FVector> PointsView(Points.GetData(), Points.Num());
96 Вызывает Spline.SetControlPoints(PointsView, Spline.SplineData->SplineMode, Spline.SplineData->bClosed, Spline.SplineData->SamplesPerSegment, Spline.SplineData->Compression, Spline.SplineData->Stretch)
```

<a id="sym-52654"></a>

## FRigUnit_SetSplineTransforms_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 99 · function

```
FRigUnit_SetSplineTransforms_Execute()
```

AST · строки 99–132

```
101 Если (!Spline.SplineData.IsValid())
103   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline.")
104   Завершает вызов без значения
107 Если (Spline.SplineData->Spline == nullptr)
109   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
110   Завершает вызов без значения
113 Если (!Spline.SplineData->bClosed)
115   Если (Transforms.Num() != Spline.SplineData->GetControlTransforms().Num())
117     Вызывает UE_LOGF(LogControlRig, Error, "Number of input points does not match the number of point in the spline.")
118     Завершает вызов без значения
121 Иначе
121   Если (Transforms.Num() != Spline.SplineData->GetControlTransforms().Num() - Spline.GetDegree())
123     Если (Transforms.Num() != Spline.SplineData->GetControlTransforms().Num())
125       Вызывает UE_LOGF(LogControlRig, Error, "Number of input points does not match the number of point in the spline.")
126       Завершает вызов без значения
130 Объявляет — const TArrayView<const FTransform> TransformsView(Transforms.GetData(), Transforms.Num());
131 Вызывает Spline.SetControlTransforms(TransformsView, Spline.SplineData->SplineMode, Spline.SplineData->bClosed, Spline.SplineData->SamplesPerSegment, Spline.SplineData->Compression, Spline.SplineData->Stretch)
```

<a id="sym-52655"></a>

## FRigUnit_PositionFromControlRigSpline_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 134 · function

```
FRigUnit_PositionFromControlRigSpline_Execute()
```

AST · строки 134–148

```
136 Если (!Spline.SplineData.IsValid())
138   Завершает вызов без значения
141 Если (Spline.SplineData->Spline == nullptr)
143   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
144   Завершает вызов без значения
147 Записывает в Position значение Spline.PositionAtParam(U)
```

<a id="sym-52656"></a>

## FRigUnit_TransformFromControlRigSpline_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 150 · function

```
FRigUnit_TransformFromControlRigSpline_Execute()
```

AST · строки 150–183

```
152 Если (!Spline.SplineData.IsValid())
154   Завершает вызов без значения
157 Если (Spline.SplineData->Spline == nullptr)
159   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
160   Завершает вызов без значения
163 Объявляет — FVector UpVectorNormalized = UpVector;
164 Вызывает UpVectorNormalized.Normalize()
166 Объявляет — const float ClampedU = FMath::Clamp<float>(U, 0.f, 1.f);
167 Объявляет — const float ClampedRoll = FMath::Clamp<float>(Roll, -180.f, 180.f);
169 Объявляет — FVector Tangent = Spline.TangentAtParam(ClampedU);
172 Если (!Tangent.Normalize())
174   Записывает в Tangent значение Transform.ToMatrixNoScale().GetUnitAxis(EAxis::X)
176 Объявляет — FVector Binormal = FVector::CrossProduct(Tangent, UpVectorNormalized);
177 Записывает в Binormal значение Binormal.RotateAngleAxis(ClampedRoll * ClampedU, Tangent)
179 Объявляет — FMatrix RotationMatrix = FRotationMatrix::MakeFromXZ(Tangent, Binormal);
181 Вызывает Transform.SetFromMatrix(RotationMatrix)
182 Вызывает Transform.SetTranslation(Spline.PositionAtParam(U))
```

<a id="sym-52657"></a>

## FRigUnit_TransformFromControlRigSpline2_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 185 · function

```
FRigUnit_TransformFromControlRigSpline2_Execute()
```

AST · строки 185–202

```
187 Если (!Spline.SplineData.IsValid())
189   Завершает вызов без значения
192 Если (Spline.SplineData->Spline == nullptr)
194   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
195   Завершает вызов без значения
198 Объявляет — const float ClampedU = FMath::Clamp<float>(U, 0.f, 1.f);
199 Записывает в Transform значение Spline.TransformAtParam(ClampedU)
201 Записывает в Transform значение ApplyPrimarySecondaryAxis(Transform, PrimaryAxis, SecondaryAxis)
```

<a id="sym-52658"></a>

## FRigUnit_TangentFromControlRigSpline_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 204 · function

```
FRigUnit_TangentFromControlRigSpline_Execute()
```

AST · строки 204–230

```
206 Если (!Spline.SplineData.IsValid())
208   Завершает вызов без значения
211 Если (Spline.SplineData->Spline == nullptr)
213   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
214   Завершает вызов без значения
217 Объявляет — const float ClampedU = FMath::Clamp<float>(U, 0.f, 1.f);
219 Объявляет — FVector NewTangent = Spline.TangentAtParam(ClampedU);
222 Если (!NewTangent.Normalize())
224   Записывает в NewTangent значение Tangent
226 Иначе
228   Записывает в Tangent значение NewTangent
```

<a id="sym-52659"></a>

## FRigUnit_DrawControlRigSpline_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 232 · function

```
FRigUnit_DrawControlRigSpline_Execute()
```

AST · строки 232–264

```
234 Если (ExecuteContext.GetDrawInterface() == nullptr)
236   Завершает вызов без значения
239 Если (!Spline.SplineData.IsValid())
241   Завершает вызов без значения
244 Если (Spline.SplineData->Spline == nullptr)
246   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
247   Завершает вызов без значения
250 Объявляет — int32 Count = FMath::Clamp<int32>(Detail, 4, 64);
251 Объявляет — FRigVMDrawInstruction Instruction(ERigVMDrawSettings::LineStrip, Color, Thickness);
252 Вызывает Instruction.Positions.SetNumUninitialized(Count)
254 Объявляет — float T = 0;
255 Объявляет — float Step = 1.f / float(Count-1);
256 Цикл — for(int32 Index=0; Index<Count; ++Index)
259   Записывает в Instruction.Positions[Index] значение Spline.PositionAtParam(T)
260   Обновляет T операцией += с Step
263 Вызывает ExecuteContext.GetDrawInterface()->Instructions.Add(Instruction)
```

<a id="sym-52660"></a>

## FRigUnit_GetLengthControlRigSpline_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 266 · function

```
FRigUnit_GetLengthControlRigSpline_Execute()
```

AST · строки 266–282

```
268 Если (!Spline.SplineData.IsValid())
270   Записывает в Length значение 0
271   Завершает вызов без значения
274 Если (Spline.SplineData->Spline == nullptr)
276   Записывает в Length значение 0
277   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
278   Завершает вызов без значения
281 Записывает в Length значение Spline.SplineData->AccumulatedLenth.Last()
```

<a id="sym-52661"></a>

## FRigUnit_GetLengthAtParamControlRigSpline_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 284 · function

```
FRigUnit_GetLengthAtParamControlRigSpline_Execute()
```

AST · строки 284–298

```
286 Если (!Spline.SplineData.IsValid())
288   Завершает вызов без значения
291 Если (Spline.SplineData->Spline == nullptr)
293   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
294   Завершает вызов без значения
297 Записывает в Length значение Spline.LengthAtParam(U)
```

<a id="sym-52662"></a>

## FRigUnit_FitChainToSplineCurve_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 300 · function

```
FRigUnit_FitChainToSplineCurve_Execute()
```

Передаёт управление FRigUnit_FitChainToSplineCurveItemArray::StaticExecute с аргументами  ExecuteContext, Items.Keys, Spline, Alignment, Minimum, Maximum, SamplingPrecision, PrimaryAxis, SecondaryAxis, PoleVectorPosition, Rotations, RotationEaseType, Weight, bPropagateToChildren, DebugSettings, WorkData. Сам вызов записан как отдельная инструкция.

AST · строки 300–319

```
302 Вызывает FRigUnit_FitChainToSplineCurveItemArray::StaticExecute( ExecuteContext, Items.Keys, Spline, Alignment, Minimum, Maximum, SamplingPrecision, PrimaryAxis, SecondaryAxis, PoleVectorPosition, Rotations, RotationEaseType, Weight, bPropagateToChildren, DebugSettings, WorkData)
```

<a id="sym-52663"></a>

## FRigUnit_FitChainToSplineCurve::GetUpgradeInfo

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 321 · function

```
FRigVMStructUpgradeInfo FRigUnit_FitChainToSplineCurve::GetUpgradeInfo() const
```

AST · строки 321–341

```
323 Объявляет — FRigUnit_FitChainToSplineCurveItemArray NewNode;
324 Записывает в NewNode.Items значение Items.GetKeys()
325 Записывает в NewNode.Spline значение Spline
326 Записывает в NewNode.Alignment значение Alignment
327 Записывает в NewNode.Minimum значение Minimum
328 Записывает в NewNode.Maximum значение Maximum
329 Записывает в NewNode.SamplingPrecision значение SamplingPrecision
330 Записывает в NewNode.PrimaryAxis значение PrimaryAxis
331 Записывает в NewNode.SecondaryAxis значение SecondaryAxis
332 Записывает в NewNode.PoleVectorPosition значение PoleVectorPosition
333 Записывает в NewNode.Rotations значение Rotations
334 Записывает в NewNode.RotationEaseType значение RotationEaseType
335 Записывает в NewNode.Weight значение Weight
336 Записывает в NewNode.bPropagateToChildren значение bPropagateToChildren
337 Записывает в NewNode.DebugSettings значение DebugSettings
338 Записывает в NewNode.WorkData значение WorkData
340 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-52664"></a>

## FRigUnit_FitSplineCurveToChain_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 343 · function

```
FRigUnit_FitSplineCurveToChain_Execute()
```

Передаёт управление FRigUnit_FitSplineCurveToChainItemArray::StaticExecute с аргументами ExecuteContext, Items.Keys, Spline. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает FRigUnit_FitSplineCurveToChainItemArray::StaticExecute(ExecuteContext, Items.Keys, Spline)
```

<a id="sym-52665"></a>

## FRigUnit_FitChainToSplineCurveItemArray_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 348 · function

```
FRigUnit_FitChainToSplineCurveItemArray_Execute()
```

AST с фрагментами · строки 348–753

```
350 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
352 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
353 Если (Hierarchy == nullptr)
355   Завершает вызов без значения
358 Если (!Spline.SplineData.IsValid())
360   Завершает вызов без значения
363 Если (Spline.SplineData->Spline == nullptr)
365   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
366   Завершает вызов без значения
369 Объявляет — float& ChainLength = WorkData.ChainLength;
370 Объявляет — TArray<FVector>& ItemPositions = WorkData.ItemPositions;
371 Объявляет — TArray<float>& ItemSegments = WorkData.ItemSegments;
372 Объявляет — TArray<FVector>& CurvePositions = WorkData.CurvePositions;
373 Объявляет — TArray<float>& CurveSegments = WorkData.CurveSegments;
374 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
375 Объявляет — TArray<int32>& ItemRotationA = WorkData.ItemRotationA;
376 Объявляет — TArray<int32>& ItemRotationB = WorkData.ItemRotationB;
377 Объявляет — TArray<float>& ItemRotationT = WorkData.ItemRotationT;
378 Объявляет — TArray<FTransform>& ItemLocalTransforms = WorkData.ItemLocalTransforms;
380 Если (CachedItems.Num() == 0 && Items.Num() > 1)
382   Вызывает CurvePositions.Reset()
383   Вызывает ItemPositions.Reset()
384   Вызывает ItemSegments.Reset()
385   Вызывает CurveSegments.Reset()
386   Вызывает ItemRotationA.Reset()
387   Вызывает ItemRotationB.Reset()
388   Вызывает ItemRotationT.Reset()
389   Вызывает ItemLocalTransforms.Reset()
390   Записывает в ChainLength значение 0.f
392   Перебор — for (FRigElementKey Item : Items)
394     Вызывает CachedItems.Add(FCachedRigElement(Item, Hierarchy))
397   Если (CachedItems.Num() < 2)
399     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Didn't find enough bones. You need at least two in the chain!"))
400     Завершает вызов без значения
403   Вызывает ItemPositions.SetNumZeroed(CachedItems.Num())
404   Вызывает ItemSegments.SetNumZeroed(CachedItems.Num())
405   Записывает в ItemSegments[0] значение 0
406   Цикл — for (int32 Index = 1; Index < CachedItems.Num(); Index++)
408     Объявляет — FVector A = Hierarchy->GetGlobalTransform(CachedItems[Index - 1]).GetLocation();
409     Объявляет — FVector B = Hierarchy->GetGlobalTransform(CachedItems[Index]).GetLocation();
410     Записывает в ItemSegments[Index] значение (A - B).Size()
411     Обновляет ChainLength операцией += с ItemSegments[Index]
414   Вызывает ItemRotationA.SetNumZeroed(CachedItems.Num())
415   Вызывает ItemRotationB.SetNumZeroed(CachedItems.Num())
416   Вызывает ItemRotationT.SetNumZeroed(CachedItems.Num())
417   Вызывает ItemLocalTransforms.SetNumZeroed(CachedItems.Num())
419   Если (Rotations.Num() > 1)
421     Объявляет — TArray<float> RotationRatios;
422     Объявляет — TArray<int32> RotationIndices;
424     Перебор — for (const FRigUnit_FitChainToCurve_Rotation& Rotation : Rotations)
426       Вызывает RotationIndices.Add(RotationIndices.Num())
427       Вызывает RotationRatios.Add(FMath::Clamp<float>(Rotation.Ratio, 0.f, 1.f))
430     Объявляет — TLess<> Predicate;
431     Объявляет — auto Projection = [RotationRatios](int32 Val) -> float { return RotationRatios[Val]; };
435     Вызывает Algo::SortBy(RotationIndices, Projection, Predicate)
437     Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
439       Объявляет — float T = 0.f;
440       Если (CachedItems.Num() > 1)
442         Записывает в T значение float(Index) / float(CachedItems.Num() - 1)
445       Если (T <= RotationRatios[RotationIndices[0]])
447         Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = RotationIndices[0]
448         Записывает в ItemRotationT[Index] значение 0.f
450       Иначе
450         Если (T >= RotationRatios[RotationIndices.Last()])
452           Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = RotationIndices.Last()
453           Записывает в ItemRotationT[Index] значение 0.f
455         Иначе
457           Цикл — for (int32 RotationIndex = 1; RotationIndex < RotationIndices.Num(); RotationIndex++)
459             Объявляет — int32 A = RotationIndices[RotationIndex - 1];
460             Объявляет — int32 B = RotationIndices[RotationIndex];
462             Если (FMath::IsNearlyEqual(Rotations[A].Ratio, T))
464               Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = A
465               Записывает в ItemRotationT[Index] значение 0.f
466               Выходит из ближайшего цикла или switch — break;
468             Иначе
468               Если (FMath::IsNearlyEqual(Rotations[B].Ratio, T))
470                 Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = B
471                 Записывает в ItemRotationT[Index] значение 0.f
472                 Выходит из ближайшего цикла или switch — break;
474               Иначе
474                 Если (Rotations[B].Ratio > T)
476                   Если (FMath::IsNearlyEqual(RotationRatios[A], RotationRatios[B]))
478                     Записывает в ItemRotationA[Index] значение ItemRotationB[Index] = A
479                     Записывает в ItemRotationT[Index] значение 0.f
481                   Иначе
483                     Записывает в ItemRotationA[Index] значение A
484                     Записывает в ItemRotationB[Index] значение B
485                     Записывает в ItemRotationT[Index] значение (T - RotationRatios[A]) / (RotationRatios[B] - RotationRatios[A])
486                     Записывает в ItemRotationT[Index] значение FControlRigMathLibrary::EaseFloat(ItemRotationT[Index], RotationEaseType)
488                   Выходит из ближайшего цикла или switch — break;
496 Если (CachedItems.Num() < 2)
498   Завершает вызов без значения
501 Объявляет — int32 Samples = FMath::Clamp<int32>(SamplingPrecision, 4, 64);
502 Если (CurvePositions.Num() != Samples)
504   Вызывает CurvePositions.SetNum(Samples + 1)
505   Вызывает CurveSegments.SetNum(Samples + 1)
508 Объявляет — FVector StartTangent = FVector::ZeroVector;
509 Объявляет — FVector EndTangent = FVector::ZeroVector;
511 Объявляет — float CurveLength = 0.f;
512 Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples; SampleIndex++)
514   Объявляет — float T = float(SampleIndex) / float(Samples - 1);
515   Записывает в T значение FMath::Lerp<float>(Minimum, Maximum, T)
517   Записывает в CurvePositions[SampleIndex] значение Spline.PositionAtParam(T)
518   Объявляет — FVector Tangent = Spline.TangentAtParam(T);
519   Если (SampleIndex == 0)
521     Записывает в StartTangent значение Tangent
523   Иначе
523     Если (SampleIndex == Samples - 1)
525       Записывает в EndTangent значение Tangent
528   Если (SampleIndex > 0)
530     Записывает в CurveSegments[SampleIndex] значение (CurvePositions[SampleIndex] - CurvePositions[SampleIndex - 1]).Size()
531     Обновляет CurveLength операцией += с CurveSegments[SampleIndex]
533   Иначе
535     Записывает в CurveSegments[SampleIndex] значение 0.f
539 Записывает в CurvePositions[Samples] значение CurvePositions[Samples - 1] + EndTangent * ChainLength
540 Записывает в CurveSegments[Samples] значение ChainLength
542 Если (ChainLength < SMALL_NUMBER)
544   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("The chain has no length - all of the bones are in the sample place!"))
545   Завершает вызов без значения
548 Если (CurveLength < SMALL_NUMBER)
550   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("The curve has no length - all of the points are in the sample place!"))
551   Завершает вызов без значения
554 Объявляет — int32 CurveIndex = 1;
555 Записывает в ItemPositions[0] значение CurvePositions[0]
557 Цикл — for (int32 Index = 1; Index < CachedItems.Num(); Index++)
559   Объявляет — const FVector& LastPosition = ItemPositions[Index - 1];
561   Объявляет — float BoneLength = ItemSegments[Index];
562   Выбор ветви — switch (Alignment)
564     Ветка EControlRigCurveAlignment::Front
566       Выходит из ближайшего цикла или switch — break;
568     Ветка EControlRigCurveAlignment::Stretched
570       Записывает в BoneLength значение BoneLength * CurveLength / ChainLength
571       Выходит из ближайшего цикла или switch — break;
575   Объявляет — FVector A = FVector::ZeroVector;
576   Объявляет — FVector B = FVector::ZeroVector;
577   Записывает в A значение CurvePositions[CurveIndex - 1]
578   Записывает в B значение CurvePositions[CurveIndex]
580   Объявляет — float DistanceA = (LastPosition - A).Size();
581   Объявляет — float DistanceB = (LastPosition - B).Size();
583   Если (DistanceB > BoneLength)
585     Объявляет — float Ratio = BoneLength / DistanceB;
586     Записывает в ItemPositions[Index] значение FMath::Lerp<FVector>(LastPosition, B, Ratio)
587     Переходит к следующей итерации — continue;
590   Цикл с условием — while (CurveIndex < CurvePositions.Num() - 1)
592     Операция — CurveIndex++
593     Записывает в A значение B
594     Записывает в B значение CurvePositions[CurveIndex]
595     Записывает в DistanceA значение DistanceB
596     Записывает в DistanceB значение (B - LastPosition).Size()
598     Если ((DistanceA < BoneLength) != (DistanceB < BoneLength))
600       Выходит из ближайшего цикла или switch — break;
604   Если (DistanceB < DistanceA)
606     Объявляет — FVector TempV = A;
607     Записывает в A значение B
608     Записывает в B значение TempV
609     Объявляет — float TempF = DistanceA;
610     Записывает в DistanceA значение DistanceB
611     Записывает в DistanceB значение TempF
614   Если (FMath::IsNearlyEqual(DistanceA, DistanceB))
616     Записывает в ItemPositions[Index] значение A
617     Переходит к следующей итерации — continue;
620   Объявляет — float Ratio = (BoneLength - DistanceA) / (DistanceB - DistanceA);
621   Записывает в ItemPositions[Index] значение FMath::Lerp<FVector>(A, B, Ratio)
624 Объявляет — TArray<FTransform> BoneGlobalTransforms;
625 Если (Weight < 1.f - SMALL_NUMBER)
627   Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
629     Вызывает BoneGlobalTransforms.Add(Hierarchy->GetGlobalTransform(CachedItems[Index]))
633 Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
635   Объявляет — FTransform Transform = Hierarchy->GetGlobalTransform(CachedItems[Index]);
637   Вызывает Transform.SetTranslation(ItemPositions[Index])
639   Объявляет — FVector Target = FVector::ZeroVector;
640   Если (Index < CachedItems.Num() - 1)
642     Записывает в Target значение ItemPositions[Index + 1] - ItemPositions[Index]
644   Иначе
646     Записывает в Target значение ItemPositions.Last() - ItemPositions[ItemPositions.Num() - 2]
649   Если (!Target.IsNearlyZero() && !PrimaryAxis.IsNearlyZero())
651     Записывает в Target значение Target.GetSafeNormal()
652     Объявляет — FVector Axis = Transform.TransformVectorNoScale(PrimaryAxis).GetSafeNormal();
653     Объявляет — FQuat Rotation = FQuat::FindBetweenNormals(Axis, Target);
654     Вызывает Transform.SetRotation((Rotation * Transform.GetRotation()).GetNormalized())
657   Записывает в Target значение PoleVectorPosition - ItemPositions[Index]
658   Если (!SecondaryAxis.IsNearlyZero())
660     Если (!PrimaryAxis.IsNearlyZero())
662       Объявляет — FVector Axis = Transform.TransformVectorNoScale(PrimaryAxis).GetSafeNormal();
663       Записывает в Target значение Target - FVector::DotProduct(Target, Axis) * Axis
666     Если (!Target.IsNearlyZero() && !SecondaryAxis.IsNearlyZero())
668       Записывает в Target значение Target.GetSafeNormal()
669       Объявляет — FVector Axis = Transform.TransformVectorNoScale(SecondaryAxis).GetSafeNormal();
670       Объявляет — FQuat Rotation = FQuat::FindBetweenNormals(Axis, Target);
671       Вызывает Transform.SetRotation((Rotation * Transform.GetRotation()).GetNormalized())
675   Если (Weight >= 1.f - SMALL_NUMBER)
677     Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], Transform, bPropagateToChildren && Rotations.Num() == 0)
679   Иначе
681     Записывает в Transform значение FControlRigMathLibrary::LerpTransform(BoneGlobalTransforms[Index], Transform, FMath::Clamp<float>(Weight, 0.f, 1.f))
682     Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], Transform, bPropagateToChildren && Rotations.Num() == 0)
686 Если (Rotations.Num() > 0)
688   Объявляет — FTransform BaseTransform = FTransform::Identity;
689   Объявляет — FRigElementKey ParentKey = Hierarchy->GetFirstParent(CachedItems[0].GetKey());
690   Если (ParentKey.IsValid())
692     Записывает в BaseTransform значение Hierarchy->GetGlobalTransform(ParentKey)
695   Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
697     Записывает в ItemLocalTransforms[Index] значение Hierarchy->GetLocalTransform(CachedItems[Index])
700   Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
702     Если (ItemRotationA[Index] >= Rotations.Num() || ItemRotationB[Index] >= Rotations.Num())
705       Переходит к следующей итерации — continue;
708     Объявляет — FQuat Rotation = Rotations[ItemRotationA[Index]].Rotation;
709     Объявляет — FQuat RotationB = Rotations[ItemRotationB[Index]].Rotation;
710     Если (ItemRotationA[Index] != ItemRotationB[Index])
712       Если (ItemRotationT[Index] > 1.f - SMALL_NUMBER)
714         Записывает в Rotation значение RotationB
716       Иначе
716         Если (ItemRotationT[Index] > SMALL_NUMBER)
718           Записывает в Rotation значение FQuat::Slerp(Rotation, RotationB, ItemRotationT[Index]).GetNormalized()
722     Записывает в BaseTransform значение ItemLocalTransforms[Index] * BaseTransform
723     Записывает в Rotation значение FQuat::Slerp(BaseTransform.GetRotation(), BaseTransform.GetRotation() * Rotation, FMath::Clamp<float>(Weight, 0.f, 1.f))
724     Вызывает BaseTransform.SetRotation(Rotation)
725     Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], BaseTransform, bPropagateToChildren)
729 Если (ExecuteContext.GetDrawInterface() != nullptr && DebugSettings.bEnabled)
731   Объявляет — int32 Count = 64;
732   Объявляет — FRigVMDrawInstruction Instruction(ERigVMDrawSettings::LineStrip, DebugSettings.CurveColor, DebugSettings.Scale, DebugSettings.WorldOffset);
733   Вызывает Instruction.Positions.SetNumUninitialized(Count)
735   Объявляет — float T = 0;
736   Объявляет — float Step = 1.f / float(Count-1);
737   Цикл — for(int32 Index=0; Index<Count; ++Index)
740     Записывает в Instruction.Positions[Index] значение Spline.PositionAtParam(T)
741     Обновляет T операцией += с Step
743   Вызывает ExecuteContext.GetDrawInterface()->Instructions.Add(Instruction)
745   Перебор — for (auto Point : Spline.SplineData->GetControlPoints())
747     Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(DebugSettings.WorldOffset, Point, DebugSettings.Scale * 6, DebugSettings.CurveColor)
750   Вызывает ExecuteContext.GetDrawInterface()->DrawLineStrip(DebugSettings.WorldOffset, CurvePositions, DebugSettings.SegmentsColor, DebugSettings.Scale)
751   Вызывает ExecuteContext.GetDrawInterface()->DrawPoints(DebugSettings.WorldOffset, CurvePositions, DebugSettings.Scale * 4.f, DebugSettings.SegmentsColor)
```

<a id="sym-52666"></a>

## FRigUnit_FitChainToSplineCurveItemArray_Execute::__anon3678071b0102

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 432 · function

```
float FRigUnit_FitChainToSplineCurveItemArray_Execute::__anon3678071b0102(int32 Val)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — [RotationRatios]
433 Возвращает RotationRatios[Val]
```

<a id="sym-52667"></a>

## FRigUnit_SplineConstraint_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 755 · function

```
FRigUnit_SplineConstraint_Execute()
```

AST с фрагментами · строки 755–896

```
757 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
759 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
760 Если (Hierarchy == nullptr)
762   Завершает вызов без значения
765 Если (!Spline.SplineData.IsValid())
767   Завершает вызов без значения
770 Если (Spline.SplineData->Spline == nullptr)
772   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
773   Завершает вызов без значения
776 Объявляет — const float ClampedMin = FMath::Min(FMath::Max(Minimum, 0.f), 1.f);
777 Объявляет — float ClampedMax = FMath::Min(FMath::Max(Maximum, 0.f), 1.f);
778 Записывает в ClampedMax значение FMath::Max(ClampedMax, ClampedMin)
780 Объявляет — float& ChainLength = WorkData.ChainLength;
781 Объявляет — TArray<FTransform>& ItemTransforms = WorkData.ItemTransforms;
782 Объявляет — TArray<float>& ItemSegments = WorkData.ItemSegments;
783 Объявляет — TArray<FCachedRigElement>& CachedItems = WorkData.CachedItems;
785 Если (CachedItems.Num() == 0 && Items.Num() > 1)
787   Вызывает ItemTransforms.Reset()
788   Вызывает ItemSegments.Reset()
790   Перебор — for (FRigElementKey Item : Items)
792     Вызывает CachedItems.Add(FCachedRigElement(Item, Hierarchy))
795   Если (CachedItems.Num() < 2)
797     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Didn't find enough bones. You need at least two in the chain!"))
798     Завершает вызов без значения
801   Вызывает ItemTransforms.SetNumZeroed(CachedItems.Num())
802   Вызывает ItemSegments.SetNumZeroed(CachedItems.Num())
803   Записывает в ChainLength значение 0.f
804   Записывает в ItemSegments[0] значение 0.f
805   Цикл — for (int32 Index = 1; Index < CachedItems.Num(); Index++)
807     Объявляет — FVector A = Hierarchy->GetGlobalTransform(CachedItems[Index - 1]).GetLocation();
808     Объявляет — FVector B = Hierarchy->GetGlobalTransform(CachedItems[Index]).GetLocation();
809     Записывает в ItemSegments[Index] значение (A - B).Size()
810     Обновляет ChainLength операцией += с ItemSegments[Index]
814 Если (CachedItems.Num() < 2)
816   Завершает вызов без значения
819 Объявляет — TArray<float> InitialLengths;
820 Если (Alignment == EControlRigCurveAlignment::Front)
822   Записывает в ItemTransforms[0] значение Spline.TransformAtParam(ClampedMin)
823   Объявляет — float PrevParam = ClampedMin;
824   Объявляет — float PrevLength = Spline.LengthAtParam(PrevParam);
825   Объявляет — const float TotalSplineLength = Spline.LengthAtParam(1.f);
826   Объявляет — const int32 LastIndex = Spline.SplineData->NumSamples() - 1;
827   Объявляет — float AccumulatedLength = Spline.LengthAtParam(ClampedMin);
828   Цикл — for (int32 SegmentIndex = 1; SegmentIndex < ItemSegments.Num(); ++SegmentIndex)
830     Объявляет — const float& SegmentLenth = ItemSegments[SegmentIndex];
831     Обновляет AccumulatedLength операцией += с SegmentLenth
832     Объявляет — FTransform& Transform = ItemTransforms[SegmentIndex];
833     Объявляет — bool bFoundSample = false;
834     Если (AccumulatedLength < TotalSplineLength)
836       Объявляет — const float fStartSampleSearch = PrevParam * LastIndex;
837       Объявляет — const int32 StartSampleSearch = FMath::Floor<int32>(fStartSampleSearch);
840       Цикл — for(int32 SampleIndex = StartSampleSearch; SampleIndex <= LastIndex; SampleIndex++)
842         Объявляет — const float CurrentSegmentLength = Spline.SplineData->AccumulatedLenth[SampleIndex];
843         Если (CurrentSegmentLength > AccumulatedLength)
845           Объявляет — const int32 IndexPrev = SampleIndex-1;
846           Объявляет — const int32 IndexNext = SampleIndex;
847           Объявляет — const float& IndexPrevLength = Spline.SplineData->AccumulatedLenth[IndexPrev];
848           Объявляет — const float& IndexNextLength = Spline.SplineData->AccumulatedLenth[IndexNext];
849           Объявляет — const float ULocal = (AccumulatedLength - IndexPrevLength) / (IndexNextLength - IndexPrevLength);
850           Вызывает check(ULocal >= 0.f && ULocal <= 1.f)
851           Объявляет — const float UPrev = IndexPrev / (float)LastIndex;
852           Объявляет — const float UNext = IndexNext / (float)LastIndex;
853           Записывает в PrevParam значение UPrev + (ULocal * (UNext - UPrev))
854           Вызывает check(PrevParam >= ClampedMin && PrevParam <= 1.f)
855           Записывает в PrevLength значение (ULocal-1.f) * IndexPrevLength + ULocal * IndexNextLength
857           Записывает в Transform значение Spline.TransformAtParam(PrevParam)
858           Записывает в bFoundSample значение true
859           Выходит из ближайшего цикла или switch — break;
863     Если (!bFoundSample)
865       Записывает в Transform значение ItemTransforms.IsValidIndex(SegmentIndex-1) ? ItemTransforms[SegmentIndex-1] : FTransform::Identity
866       Вызывает Transform.SetLocation(Transform.GetLocation() + SegmentLenth*Transform.GetRotation().GetForwardVector())
868     Вызывает check(Transform.GetRotation().IsNormalized())
871 Иначе
871   Если (Alignment == EControlRigCurveAlignment::Stretched)
873     Записывает в ItemTransforms[0] значение Spline.TransformAtParam(ClampedMin)
874     Записывает в ItemTransforms.Last() значение Spline.TransformAtParam(ClampedMax)
876     Объявляет — float AccumulatedLength = 0.f;
877     Цикл — for (int32 SegmentIndex=0; SegmentIndex < ItemSegments.Num(); ++SegmentIndex)
879       Обновляет AccumulatedLength операцией += с ItemSegments[SegmentIndex]
880       Объявляет — const float U = AccumulatedLength*ClampedMax/ChainLength;
881       Объявляет — const float LocalParam = (1.f - U)*ClampedMin + U*ClampedMax;
882       Записывает в ItemTransforms[SegmentIndex] значение Spline.TransformAtParam(LocalParam)
886 Цикл — for (int32 Index = 0; Index < ItemTransforms.Num(); Index++)
888   Объявляет — FTransform& Transform = ItemTransforms[Index];
889   Записывает в Transform значение ApplyPrimarySecondaryAxis(Transform, PrimaryAxis, SecondaryAxis)
892 Цикл — for (int32 Index = 0; Index < CachedItems.Num(); Index++)
894   Вызывает Hierarchy->SetGlobalTransform(CachedItems[Index], ItemTransforms[Index], bPropagateToChildren)
```

<a id="sym-52668"></a>

## FRigUnit_FitSplineCurveToChain::GetUpgradeInfo

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 898 · function

```
FRigVMStructUpgradeInfo FRigUnit_FitSplineCurveToChain::GetUpgradeInfo() const
```

AST · строки 898–905

```
900 Объявляет — FRigUnit_FitSplineCurveToChainItemArray NewNode;
901 Записывает в NewNode.Items значение Items.GetKeys()
902 Записывает в NewNode.Spline значение Spline
904 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-52669"></a>

## FRigUnit_FitSplineCurveToChainItemArray_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 907 · function

```
FRigUnit_FitSplineCurveToChainItemArray_Execute()
```

AST с фрагментами · строки 907–967

```
909 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
911 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
912 Если (Hierarchy == nullptr)
914   Завершает вызов без значения
917 Если (!Spline.SplineData.IsValid())
919   Завершает вызов без значения
922 Если (Spline.SplineData->Spline == nullptr)
924   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
925   Завершает вызов без значения
928 Если (Items.Num() < 4)
930   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("Cannot create a spline with less than 4 points (%d received)."), Items.Num())
931   Завершает вызов без значения
934 Объявляет — const bool bClosed = Spline.SplineData->bClosed;
937 Объявляет — TArray<FTransform> AuxControlTransforms;
938 Вызывает AuxControlTransforms.SetNumUninitialized(Items.Num())
939 Цикл — for (int32 i = 0; i < Items.Num(); ++i)
941   Объявляет — const FRigElementKey& Key = Items[i];
942   Записывает в AuxControlTransforms[i] значение Hierarchy->GetGlobalTransform(Key)
944 Объявляет — FControlRigSpline AuxSpline;
945 Объявляет — const TArrayView<const FTransform> TransformsView(AuxControlTransforms.GetData(), AuxControlTransforms.Num());
946 Вызывает AuxSpline.SetControlTransforms(TransformsView, ESplineType::Hermite, bClosed, Spline.SplineData->SamplesPerSegment)
952 Объявляет — const TArray<FTransform> ControlTransforms = Spline.SplineData->GetControlTransformsWithoutDuplicates();
953 Объявляет — const int32 NumControlPoints = ControlTransforms.Num();
954 Объявляет — TArray<FTransform> NewControlTransforms;
955 Вызывает NewControlTransforms.SetNumUninitialized(NumControlPoints)
956 Объявляет — float U = 0;
957 Объявляет — const float DeltaU = bClosed ? 1 / (float)(NumControlPoints) : 1 / (float)(NumControlPoints - 1);
958 Цикл — for (int32 i = 0; i < NumControlPoints; ++i)
960   Объявляет — FTransform NewPosition = AuxSpline.TransformAtParam(U);
961   Записывает в NewControlTransforms[i] значение NewPosition
962   Обновляет U операцией += с DeltaU
965 Объявляет — const TArrayView<const FTransform> NewTransformsView(NewControlTransforms.GetData(), NewControlTransforms.Num());
966 Вызывает Spline.SetControlTransforms(NewTransformsView, Spline.SplineData->SplineMode, bClosed, Spline.SplineData->SamplesPerSegment, Spline.SplineData->Compression, Spline.SplineData->Stretch)
```

<a id="sym-52670"></a>

## FRigUnit_ClosestParameterFromControlRigSpline_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 969 · function

```
FRigUnit_ClosestParameterFromControlRigSpline_Execute()
```

AST · строки 969–1023

```
971 Если (!Spline.SplineData.IsValid())
973   Завершает вызов без значения
976 Если (Spline.SplineData->Spline == nullptr)
978   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
979   Завершает вызов без значения
982 Объявляет — const int32 SampleCount = Spline.SplineData->SamplesArray.Num();
984 Объявляет — auto DistanceToSegment = [&](int32 Index0, int32 Index1, float& OutParam) -> float { const int32 MaxIndex = Spline.SplineData->SamplesArray.Num()-1; const FVector& P0 = Spline.SplineData->SamplesArray[Index0].GetTranslation(); const FVector& P1 = Spline.SplineData->SamplesArray[Index1].GetTranslation(); const FVector V = P1 - P0; const FVector U = P0 - Position; const float T = - U.Dot(V) / V.Dot(V); if (T > 0 && T < 1) { OutParam = (1-T)*(Index0/(float)MaxIndex) + T*(Index1/(float)MaxIndex); return U.Cross(V).Length() / V.Length(); } const float D0 = FVector::Distance(P0, Position); const float D1 = FVector::Distance(P1, Position); if (D0 < D1) { OutParam = Index0/(float)MaxIndex; return D0; } OutParam = Index1/(float)MaxIndex; return D1; };
1011 Объявляет — float ClosestDistance = TNumericLimits<float>::Max();
1012 Цикл — for (int32 i=1; i<SampleCount; ++i)
1014   Объявляет — float Param;
1015   Объявляет — float Distance = DistanceToSegment(i-1, i, Param);
1017   Если (Distance < ClosestDistance)
1019     Записывает в ClosestDistance значение Distance
1020     Записывает в U значение Param
```

<a id="sym-52671"></a>

## FRigUnit_ClosestParameterFromControlRigSpline_Execute::__anon3678071b0202

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 985 · function

```
float FRigUnit_ClosestParameterFromControlRigSpline_Execute::__anon3678071b0202(int32 Index0, int32 Index1, float& OutParam)
```

Лямбда AST · строки 985–1009

```
984 Захват лямбды — [&]
986 Объявляет — const int32 MaxIndex = Spline.SplineData->SamplesArray.Num()-1;
987 Объявляет — const FVector& P0 = Spline.SplineData->SamplesArray[Index0].GetTranslation();
988 Объявляет — const FVector& P1 = Spline.SplineData->SamplesArray[Index1].GetTranslation();
990 Объявляет — const FVector V = P1 - P0;
991 Объявляет — const FVector U = P0 - Position;
992 Объявляет — const float T = - U.Dot(V) / V.Dot(V);
993 Если (T > 0 && T < 1)
995   Записывает в OutParam значение (1-T)*(Index0/(float)MaxIndex) + T*(Index1/(float)MaxIndex)
996   Возвращает U.Cross(V).Length() / V.Length()
999 Объявляет — const float D0 = FVector::Distance(P0, Position);
1000 Объявляет — const float D1 = FVector::Distance(P1, Position);
1001 Если (D0 < D1)
1003   Записывает в OutParam значение Index0/(float)MaxIndex
1004   Возвращает D0
1007 Записывает в OutParam значение Index1/(float)MaxIndex
1008 Возвращает D1
```

<a id="sym-52672"></a>

## FRigUnit_ParameterAtPercentage_Execute

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Private/ControlRigSplineUnits.cpp, строка 1025 · function

```
FRigUnit_ParameterAtPercentage_Execute()
```

AST · строки 1025–1066

```
1027 Если (!Spline.SplineData.IsValid())
1029   Завершает вызов без значения
1032 Если (Spline.SplineData->Spline == nullptr)
1034   Вызывает UE_LOGF(LogControlRig, Error, "Invalid input spline implementation.")
1035   Завершает вызов без значения
1038 Объявляет — const int32 SampleCount = Spline.SplineData->SamplesArray.Num();
1040 Объявляет — float Length = Spline.SplineData->AccumulatedLenth.Last();
1041 Объявляет — float ClampedPercentage = FMath::Clamp(Percentage, 0.f, 1.f);
1043 Объявляет — float SearchLength = Length * ClampedPercentage;
1044 Объявляет — int32 NextIndex = Algo::LowerBound(Spline.SplineData->AccumulatedLenth, SearchLength);
1046 Если (NextIndex >= SampleCount)
1048   Записывает в U значение 1.f
1049   Завершает вызов без значения
1052 Если (NextIndex <= 0)
1054   Записывает в U значение 0.f
1055   Завершает вызов без значения
1058 Объявляет — float UPrev = (NextIndex - 1) / (float) (SampleCount - 1);
1059 Объявляет — float UNext = NextIndex / (float) (SampleCount - 1);
1061 Объявляет — float LengthPrev = Spline.SplineData->AccumulatedLenth[NextIndex-1];
1062 Объявляет — float LengthNext = Spline.SplineData->AccumulatedLenth[NextIndex];
1064 Объявляет — float Interp = (SearchLength - LengthPrev) / (LengthNext - LengthPrev);
1065 Записывает в U значение (1 - Interp) * UPrev + Interp * UNext
```

<a id="sym-52673"></a>

## FControlRigSplineModule::StartupModule

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineModule.h, строка 10 · prototype

```
void FControlRigSplineModule::StartupModule()
```

[Разбор связанной реализации](symbols-0053.md#sym-52622)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-52674"></a>

## FControlRigSplineModule::ShutdownModule

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineModule.h, строка 11 · prototype

```
void FControlRigSplineModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0053.md#sym-52623)

<a id="sym-52675"></a>

## ControlRigBaseSpline::ControlRigBaseSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 48 · prototype

```
ControlRigBaseSpline::ControlRigBaseSpline(const TArrayView<const FVector> & InControlPoints,uint16 InDegree,bool bInClosed)
```

[Разбор связанной реализации](symbols-0053.md#sym-52624)

<a id="sym-52676"></a>

## ControlRigBaseSpline::~ControlRigBaseSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 49 · prototype

```
ControlRigBaseSpline::~ControlRigBaseSpline()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52677"></a>

## ControlRigBaseSpline::GetPointAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 51 · prototype

```
FVector ControlRigBaseSpline::GetPointAtParam(float Param)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52678"></a>

## ControlRigBaseSpline::SetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 53 · prototype

```
void ControlRigBaseSpline::SetControlPoints(const TArrayView<const FVector> & InControlPoints)
```

[Разбор связанной реализации](symbols-0053.md#sym-52627)

<a id="sym-52679"></a>

## ControlRigBaseSpline::GetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 55 · function

```
TArray<FVector> & ControlRigBaseSpline::GetControlPoints()
```

Границы Ctags · строки 55–55

```
55 Возвращает ControlPoints
```

<a id="sym-52680"></a>

## ControlRigBaseSpline::GetControlPointsWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 57 · prototype

```
TArray<FVector> ControlRigBaseSpline::GetControlPointsWithoutDuplicates()
```

[Разбор связанной реализации](symbols-0053.md#sym-52625)

<a id="sym-52681"></a>

## ControlRigBaseSpline::GetControlIndicesWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 59 · prototype

```
TArray<uint16> ControlRigBaseSpline::GetControlIndicesWithoutDuplicates()
```

[Разбор связанной реализации](symbols-0053.md#sym-52626)

<a id="sym-52682"></a>

## ControlRigBaseSpline::GetDegree

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 61 · function

```
uint8 ControlRigBaseSpline::GetDegree() const
```

AST · строки 61–61

```
61 Возвращает Degree
```

<a id="sym-52683"></a>

## ControlRigBSpline::ControlRigBSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 69 · prototype

```
ControlRigBSpline::ControlRigBSpline(const TArrayView<const FVector> & InControlPoints,const uint16 InDegree,const bool bInClosed,const bool bInClamped)
```

[Разбор связанной реализации](symbols-0053.md#sym-52628)

<a id="sym-52684"></a>

## ControlRigBSpline::GetPointAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 71 · prototype

```
FVector ControlRigBSpline::GetPointAtParam(float Param)
```

[Разбор связанной реализации](symbols-0053.md#sym-52629)

<a id="sym-52685"></a>

## ControlRigHermite::ControlRigHermite

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 82 · prototype

```
ControlRigHermite::ControlRigHermite(const TArrayView<const FVector> & InControlPoints,const bool bInClosed)
```

[Разбор связанной реализации](symbols-0053.md#sym-52630)

<a id="sym-52686"></a>

## ControlRigHermite::SetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 84 · prototype

```
void ControlRigHermite::SetControlPoints(const TArrayView<const FVector> & InControlPoints)
```

[Разбор связанной реализации](symbols-0053.md#sym-52631)

<a id="sym-52687"></a>

## ControlRigHermite::GetPointAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 86 · prototype

```
FVector ControlRigHermite::GetPointAtParam(float Param)
```

[Разбор связанной реализации](symbols-0053.md#sym-52633)

<a id="sym-52688"></a>

## FControlRigSplineImpl::FControlRigSplineImpl

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 96 · function

```
FControlRigSplineImpl::FControlRigSplineImpl()
```

AST · строки 96–102

```
98 Записывает в SplineMode значение ESplineType::BSpline
99 Записывает в Spline значение nullptr
100 Записывает в bClosed значение false
101 Записывает в SamplesPerSegment значение 16
```

<a id="sym-52689"></a>

## FControlRigSplineImpl::~FControlRigSplineImpl

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 104 · prototype

```
UE_API FControlRigSplineImpl::~FControlRigSplineImpl()
```

[Разбор связанной реализации](symbols-0053.md#sym-52634)

<a id="sym-52690"></a>

## FControlRigSplineImpl::GetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 137 · prototype

```
UE_API TArray<FVector> & FControlRigSplineImpl::GetControlPoints()
```

[Разбор связанной реализации](symbols-0053.md#sym-52635)

Комментарий исходника

```
Returns a reference to the control points that were used to create this spline
```

<a id="sym-52691"></a>

## FControlRigSplineImpl::GetControlTransforms

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 140 · prototype

```
UE_API TArray<FTransform> & FControlRigSplineImpl::GetControlTransforms()
```

[Разбор связанной реализации](symbols-0053.md#sym-52636)

Комментарий исходника

```
Returns a reference to the control transforms that were used to create this spline
```

<a id="sym-52692"></a>

## FControlRigSplineImpl::GetControlPointsWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 143 · prototype

```
UE_API TArray<FVector> FControlRigSplineImpl::GetControlPointsWithoutDuplicates()
```

[Разбор связанной реализации](symbols-0053.md#sym-52637)

Комментарий исходника

```
Returns the control points that were used to create this spline, removing the duplicates in case of a closed spline
```

<a id="sym-52693"></a>

## FControlRigSplineImpl::GetControlTransformsWithoutDuplicates

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 146 · prototype

```
UE_API TArray<FTransform> FControlRigSplineImpl::GetControlTransformsWithoutDuplicates()
```

[Разбор связанной реализации](symbols-0053.md#sym-52638)

Комментарий исходника

```
Returns the control transforms that were used to create this spline, removing the duplicates in case of a closed spline
```

<a id="sym-52694"></a>

## FControlRigSplineImpl::GetDegree

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 149 · prototype

```
UE_API uint8 FControlRigSplineImpl::GetDegree() const
```

[Разбор связанной реализации](symbols-0053.md#sym-52639)

Комментарий исходника

```
Returns the degree of the curve
```

<a id="sym-52695"></a>

## FControlRigSplineImpl::NumSamples

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 152 · prototype

```
UE_API uint16 FControlRigSplineImpl::NumSamples() const
```

[Разбор связанной реализации](symbols-0053.md#sym-52640)

Комментарий исходника

```
Returns the total number of samples cached
```

<a id="sym-52696"></a>

## FControlRigSpline::FControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 160 · function

```
FControlRigSpline::FControlRigSpline()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-52697"></a>

## FControlRigSpline::~FControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 162 · prototype

```
FControlRigSpline::~FControlRigSpline()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52698"></a>

## FControlRigSpline::FControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 164 · prototype

```
UE_API FControlRigSpline::FControlRigSpline(const FControlRigSpline & InOther)
```

[Разбор связанной реализации](symbols-0053.md#sym-52641)

<a id="sym-52699"></a>

## FControlRigSpline::operator =

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 165 · prototype

```
UE_API FControlRigSpline & FControlRigSpline::operator =(const FControlRigSpline & InOther)
```

[Разбор связанной реализации](symbols-0053.md#sym-52642)

<a id="sym-52700"></a>

## FControlRigSpline::GetDegree

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 174 · prototype

```
UE_API uint8 FControlRigSpline::GetDegree() const
```

[Разбор связанной реализации](symbols-0053.md#sym-52643)

Комментарий исходника

```
Returns the degree of the spline

@return			The degree of the spline.
```

<a id="sym-52701"></a>

## FControlRigSpline::SetControlPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 188 · prototype

```
UE_API void FControlRigSpline::SetControlPoints(const TArrayView<const FVector> & InPoints,const ESplineType SplineMode=ESplineType::BSpline,const bool bInClosed=false,const int32 SamplesPerSegment=16,const float Compression=1.f,const float Stretch=1.f)
```

[Разбор связанной реализации](symbols-0053.md#sym-52644)

Комментарий исходника

```
Sets the control points in the spline. It will build the spline if needed, 
or will update the points if building from scratch is not necessary. The type of spline to build will
depend on what is set in SplineMode.

@param InPoints	The control points to set.
@param SplineMode	The type of spline
@param bInClosed	If the spline should be closed
@param SamplesPerSegment The samples to cache for every segment defined between two control rig
@param Compression The allowed length compression (1.f being do not allow compression`). If 0, no restriction wil be applied.
@param Stretch The allowed length stretch (1.f being do not allow stretch). If 0, no restriction wil be applied.
```

<a id="sym-52702"></a>

## FControlRigSpline::SetControlTransforms

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 202 · prototype

```
UE_API void FControlRigSpline::SetControlTransforms(const TArrayView<const FTransform> & InTransforms,const ESplineType SplineMode=ESplineType::BSpline,const bool bInClosed=false,const int32 SamplesPerSegment=16,const float Compression=1.f,const float Stretch=1.f)
```

[Разбор связанной реализации](symbols-0053.md#sym-52645)

Комментарий исходника

```
Sets the control transforms in the spline. It will build the spline if needed, 
or will update the transforms if building from scratch is not necessary. The type of spline to build will
depend on what is set in SplineMode.

@param InTransforms	The control transforms to set.
@param SplineMode	The type of spline
@param bInClosed	If the spline should be closed
@param SamplesPerSegment The samples to cache for every segment defined between two control rig
@param Compression The allowed length compression (1.f being do not allow compression`). If 0, no restriction wil be applied.
@param Stretch The allowed length stretch (1.f being do not allow stretch). If 0, no restriction wil be applied.
```

<a id="sym-52703"></a>

## FControlRigSpline::PositionAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 210 · prototype

```
UE_API FVector FControlRigSpline::PositionAtParam(const float InParam) const
```

[Разбор связанной реализации](symbols-0053.md#sym-52646)

Комментарий исходника

```
Given an InParam float in [0, 1], will return the position of the spline at that point.

@param InParam	The parameter between [0, 1] to query.
@return			The position in the spline.
```

<a id="sym-52704"></a>

## FControlRigSpline::TransformAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 218 · prototype

```
UE_API FTransform FControlRigSpline::TransformAtParam(const float InParam) const
```

[Разбор связанной реализации](symbols-0053.md#sym-52647)

Комментарий исходника

```
Given an InParam float in [0, 1], will return the transform of the spline at that point.

@param InParam	The parameter between [0, 1] to query.
@return			The transform in the spline.
```

<a id="sym-52705"></a>

## FControlRigSpline::TangentAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 227 · prototype

```
UE_API FVector FControlRigSpline::TangentAtParam(const float InParam) const
```

[Разбор связанной реализации](symbols-0053.md#sym-52648)

Комментарий исходника

```
Given an InParam float in [0, 1], will return the tangent vector of the spline at that point. 
Note that this vector is not normalized.

@param InParam	The parameter between [0, 1] to query.
@return			The tangent of the spline at InParam.
```

<a id="sym-52706"></a>

## FControlRigSpline::LengthAtParam

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineTypes.h, строка 235 · prototype

```
UE_API float FControlRigSpline::LengthAtParam(const float InParam) const
```

[Разбор связанной реализации](symbols-0053.md#sym-52649)

Комментарий исходника

```
Given an InParam float in [0, 1], will return the length of the spline at that point. 

@param InParam	The parameter between [0, 1] to query.
@return			The length of the spline at InParam.
```

<a id="sym-52707"></a>

## FRigUnit_ControlRigSplineFromPoints::FRigUnit_ControlRigSplineFromPoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 38 · function

```
FRigUnit_ControlRigSplineFromPoints::FRigUnit_ControlRigSplineFromPoints()
```

AST · строки 38–45

```
40 Записывает в SplineMode значение ESplineType::Hermite
41 Записывает в bClosed значение false
42 Записывает в SamplesPerSegment значение 16
43 Записывает в Compression значение 0.f
44 Записывает в Stretch значение 0.f
```

<a id="sym-52708"></a>

## FRigUnit_ControlRigSplineFromPoints::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 48 · prototype

```
FRigUnit_ControlRigSplineFromPoints::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52709"></a>

## FRigUnit_ControlRigSplineFromTransforms::FRigUnit_ControlRigSplineFromTransforms

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 88 · function

```
FRigUnit_ControlRigSplineFromTransforms::FRigUnit_ControlRigSplineFromTransforms()
```

AST · строки 88–95

```
90 Записывает в SplineMode значение ESplineType::Hermite
91 Записывает в bClosed значение false
92 Записывает в SamplesPerSegment значение 16
93 Записывает в Compression значение 0.f
94 Записывает в Stretch значение 0.f
```

<a id="sym-52710"></a>

## FRigUnit_ControlRigSplineFromTransforms::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 98 · prototype

```
FRigUnit_ControlRigSplineFromTransforms::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52711"></a>

## FRigUnit_SetSplinePoints::FRigUnit_SetSplinePoints

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 138 · function

```
FRigUnit_SetSplinePoints::FRigUnit_SetSplinePoints()
```

AST · строки 138–141

```
139 Пустое тело функции.
```

<a id="sym-52712"></a>

## FRigUnit_SetSplinePoints::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 144 · prototype

```
FRigUnit_SetSplinePoints::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52713"></a>

## FRigUnit_SetSplineTransforms::FRigUnit_SetSplineTransforms

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 165 · function

```
FRigUnit_SetSplineTransforms::FRigUnit_SetSplineTransforms()
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-52714"></a>

## FRigUnit_SetSplineTransforms::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 171 · prototype

```
FRigUnit_SetSplineTransforms::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52715"></a>

## FRigUnit_PositionFromControlRigSpline::FRigUnit_PositionFromControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 192 · function

```
FRigUnit_PositionFromControlRigSpline::FRigUnit_PositionFromControlRigSpline()
```

AST · строки 192–196

```
194 Записывает в U значение 0.f
195 Записывает в Position значение FVector::ZeroVector
```

<a id="sym-52716"></a>

## FRigUnit_PositionFromControlRigSpline::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 199 · prototype

```
FRigUnit_PositionFromControlRigSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52717"></a>

## FRigUnit_TransformFromControlRigSpline::FRigUnit_TransformFromControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 223 · function

```
FRigUnit_TransformFromControlRigSpline::FRigUnit_TransformFromControlRigSpline()
```

AST · строки 223–229

```
225 Записывает в UpVector значение FVector::UpVector
226 Записывает в Roll значение 0.f
227 Записывает в U значение 0.f
228 Записывает в Transform значение FTransform::Identity
```

<a id="sym-52718"></a>

## FRigUnit_TransformFromControlRigSpline::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 232 · prototype

```
FRigUnit_TransformFromControlRigSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52719"></a>

## FRigUnit_TransformFromControlRigSpline2::FRigUnit_TransformFromControlRigSpline2

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 264 · function

```
FRigUnit_TransformFromControlRigSpline2::FRigUnit_TransformFromControlRigSpline2()
```

AST · строки 264–270

```
266 Записывает в U значение 0.f
267 Записывает в Transform значение FTransform::Identity
268 Записывает в PrimaryAxis значение FVector::ZeroVector
269 Записывает в SecondaryAxis значение FVector::ZeroVector
```

<a id="sym-52720"></a>

## FRigUnit_TransformFromControlRigSpline2::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 273 · prototype

```
FRigUnit_TransformFromControlRigSpline2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52721"></a>

## FRigUnit_TangentFromControlRigSpline::FRigUnit_TangentFromControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 305 · function

```
FRigUnit_TangentFromControlRigSpline::FRigUnit_TangentFromControlRigSpline()
```

AST · строки 305–309

```
307 Записывает в U значение 0.f
308 Записывает в Tangent значение FVector::ZeroVector
```

<a id="sym-52722"></a>

## FRigUnit_TangentFromControlRigSpline::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 312 · prototype

```
FRigUnit_TangentFromControlRigSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52723"></a>

## FRigUnit_DrawControlRigSpline::FRigUnit_DrawControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 336 · function

```
FRigUnit_DrawControlRigSpline::FRigUnit_DrawControlRigSpline()
```

AST · строки 336–341

```
338 Записывает в Color значение FLinearColor::Red
339 Записывает в Thickness значение 1.f
340 Записывает в Detail значение 16.f
```

<a id="sym-52724"></a>

## FRigUnit_DrawControlRigSpline::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 344 · prototype

```
FRigUnit_DrawControlRigSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52725"></a>

## FRigUnit_GetLengthControlRigSpline::FRigUnit_GetLengthControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 372 · function

```
FRigUnit_GetLengthControlRigSpline::FRigUnit_GetLengthControlRigSpline()
```

AST · строки 372–375

```
374 Записывает в Length значение 0.f
```

<a id="sym-52726"></a>

## FRigUnit_GetLengthControlRigSpline::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 378 · prototype

```
FRigUnit_GetLengthControlRigSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52727"></a>

## FRigUnit_GetLengthAtParamControlRigSpline::FRigUnit_GetLengthAtParamControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 398 · function

```
FRigUnit_GetLengthAtParamControlRigSpline::FRigUnit_GetLengthAtParamControlRigSpline()
```

AST · строки 398–402

```
400 Записывает в U значение 0.f
401 Записывает в Length значение 0.f
```

<a id="sym-52728"></a>

## FRigUnit_GetLengthAtParamControlRigSpline::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 405 · prototype

```
FRigUnit_GetLengthAtParamControlRigSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52729"></a>

## FRigUnit_FitChainToSplineCurve::FRigUnit_FitChainToSplineCurve

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 430 · function

```
FRigUnit_FitChainToSplineCurve::FRigUnit_FitChainToSplineCurve()
```

AST · строки 430–443

```
432 Записывает в Alignment значение EControlRigCurveAlignment::Stretched
433 Записывает в Minimum значение 0.f
434 Записывает в Maximum значение 1.f
435 Записывает в SamplingPrecision значение 12
436 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
437 Записывает в SecondaryAxis значение FVector(0.f, 0.f, 0.f)
438 Записывает в PoleVectorPosition значение FVector::ZeroVector
439 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
440 Записывает в Weight значение 1.f
441 Записывает в bPropagateToChildren значение true
442 Записывает в DebugSettings значение FRigUnit_FitChainToCurve_DebugSettings()
```

<a id="sym-52730"></a>

## FRigUnit_FitChainToSplineCurve::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 445 · prototype

```
FRigUnit_FitChainToSplineCurve::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-52731"></a>

## FRigUnit_FitChainToSplineCurve::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 537 · prototype

```
FRigUnit_FitChainToSplineCurve::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-52732"></a>

## FRigUnit_FitChainToSplineCurveItemArray::FRigUnit_FitChainToSplineCurveItemArray

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 550 · function

```
FRigUnit_FitChainToSplineCurveItemArray::FRigUnit_FitChainToSplineCurveItemArray()
```

AST · строки 550–563

```
552 Записывает в Alignment значение EControlRigCurveAlignment::Stretched
553 Записывает в Minimum значение 0.f
554 Записывает в Maximum значение 1.f
555 Записывает в SamplingPrecision значение 12
556 Записывает в PrimaryAxis значение FVector(1.f, 0.f, 0.f)
557 Записывает в SecondaryAxis значение FVector(0.f, 0.f, 0.f)
558 Записывает в PoleVectorPosition значение FVector::ZeroVector
559 Записывает в RotationEaseType значение ERigVMAnimEasingType::Linear
560 Записывает в Weight значение 1.f
561 Записывает в bPropagateToChildren значение true
562 Записывает в DebugSettings значение FRigUnit_FitChainToCurve_DebugSettings()
```

<a id="sym-52733"></a>

## FRigUnit_FitChainToSplineCurveItemArray::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 565 · prototype

```
FRigUnit_FitChainToSplineCurveItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-52734"></a>

## FRigUnit_SplineConstraint_WorkData::FRigUnit_SplineConstraint_WorkData

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 663 · function

```
FRigUnit_SplineConstraint_WorkData::FRigUnit_SplineConstraint_WorkData()
```

AST · строки 663–666

```
665 Записывает в ChainLength значение 0.f
```

<a id="sym-52735"></a>

## FRigUnit_SplineConstraint::FRigUnit_SplineConstraint

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 691 · function

```
FRigUnit_SplineConstraint::FRigUnit_SplineConstraint()
```

AST · строки 691–699

```
693 Записывает в Alignment значение EControlRigCurveAlignment::Stretched
694 Записывает в Minimum значение 0.f
695 Записывает в Maximum значение 1.f
696 Записывает в bPropagateToChildren значение true
697 Записывает в PrimaryAxis значение FVector::ZeroVector
698 Записывает в SecondaryAxis значение FVector::ZeroVector
```

<a id="sym-52736"></a>

## FRigUnit_SplineConstraint::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 701 · prototype

```
FRigUnit_SplineConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-52737"></a>

## FRigUnit_FitSplineCurveToChain::FRigUnit_FitSplineCurveToChain

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 763 · function

```
FRigUnit_FitSplineCurveToChain::FRigUnit_FitSplineCurveToChain()
```

AST · строки 763–766

```
764 Пустое тело функции.
```

<a id="sym-52738"></a>

## FRigUnit_FitSplineCurveToChain::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 768 · prototype

```
FRigUnit_FitSplineCurveToChain::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-52739"></a>

## FRigUnit_FitSplineCurveToChain::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 783 · prototype

```
FRigUnit_FitSplineCurveToChain::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-52740"></a>

## FRigUnit_FitSplineCurveToChainItemArray::FRigUnit_FitSplineCurveToChainItemArray

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 795 · function

```
FRigUnit_FitSplineCurveToChainItemArray::FRigUnit_FitSplineCurveToChainItemArray()
```

AST · строки 795–798

```
796 Пустое тело функции.
```

<a id="sym-52741"></a>

## FRigUnit_FitSplineCurveToChainItemArray::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 800 · prototype

```
FRigUnit_FitSplineCurveToChainItemArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-52742"></a>

## FRigUnit_ClosestParameterFromControlRigSpline::FRigUnit_ClosestParameterFromControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 824 · function

```
FRigUnit_ClosestParameterFromControlRigSpline::FRigUnit_ClosestParameterFromControlRigSpline()
```

AST · строки 824–828

```
826 Записывает в Position значение FVector::ZeroVector
827 Записывает в U значение 0.f
```

<a id="sym-52743"></a>

## FRigUnit_ClosestParameterFromControlRigSpline::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 831 · prototype

```
FRigUnit_ClosestParameterFromControlRigSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52744"></a>

## FRigUnit_ParameterAtPercentage::FRigUnit_ParameterAtPercentage

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 856 · function

```
FRigUnit_ParameterAtPercentage::FRigUnit_ParameterAtPercentage()
```

AST · строки 856–860

```
858 Записывает в Percentage значение 0.f
859 Записывает в U значение 0.f
```

<a id="sym-52745"></a>

## FRigUnit_ParameterAtPercentage::RIGVM_METHOD

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/Public/ControlRigSplineUnits.h, строка 863 · prototype

```
FRigUnit_ParameterAtPercentage::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-52746"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/DNACalibLib.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogDNACalibLib)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-52747"></a>

## FDNACalibLib::StartupModule

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/DNACalibLib.cpp, строка 14 · function

```
void FDNACalibLib::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-52748"></a>

## FDNACalibLib::ShutdownModule

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/DNACalibLib.cpp, строка 18 · function

```
void FDNACalibLib::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-52749"></a>

## dnac::Command::~Command

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/Command.cpp, строка 7 · prototype

```
dnac::Command::~Command()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52750"></a>

## dnac::CommandImplBase::CommandImplBase

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/CommandImplBase.h, строка 13 · function

```
dnac::CommandImplBase::CommandImplBase(MemoryResource * memRes_)
```

AST · строки 13–15

```
13 Инициализирует — : memRes{memRes_}
14 Пустое тело функции.
```

<a id="sym-52751"></a>

## dnac::CommandImplBase::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/CommandImplBase.h, строка 18 · function

```
TCommand * dnac::CommandImplBase::create(MemoryResource * memRes)
```

AST · строки 18–21

```
19 Объявляет — PolyAllocator<TCommand> alloc{memRes};
20 Возвращает alloc.newObject(memRes)
```

<a id="sym-52752"></a>

## dnac::CommandImplBase::destroy

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/CommandImplBase.h, строка 23 · function

```
void dnac::CommandImplBase::destroy(TCommand * instance)
```

AST · строки 23–26

```
24 Объявляет — PolyAllocator<TCommand> alloc{instance->getMemoryResource()};
25 Вызывает alloc.deleteObject(instance)
```

<a id="sym-52753"></a>

## dnac::CommandImplBase::getMemoryResource

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/CommandImplBase.h, строка 28 · function

```
MemoryResource * dnac::CommandImplBase::getMemoryResource()
```

AST · строки 28–30

```
29 Возвращает memRes
```

<a id="sym-52754"></a>

## dnac::CalculateMeshLowerLODsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 32 · function

```
dnac::CalculateMeshLowerLODsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 32–35

```
32 Инициализирует — : Super{memRes_}, meshIndex{}
34 Пустое тело функции.
```

<a id="sym-52755"></a>

## dnac::CalculateMeshLowerLODsCommand::Impl::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 37 · function

```
void dnac::CalculateMeshLowerLODsCommand::Impl::setMeshIndex(std::uint16_t meshIndex_)
```

Выполняет присваивание meshIndex из meshIndex_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–39

```
38 Записывает в meshIndex значение meshIndex_
```

<a id="sym-52756"></a>

## dnac::CalculateMeshLowerLODsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 41 · function

```
void dnac::CalculateMeshLowerLODsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 41–140

```
42 Объявляет — auto faceGetter = std::bind(&dna::Reader::getFaceVertexLayoutIndices, output, meshIndex, std::placeholders::_1);
43 Объявляет — const auto layoutPositions = output->getVertexLayoutPositionIndices(meshIndex);
44 Объявляет — const auto layoutTexCoords = output->getVertexLayoutTextureCoordinateIndices(meshIndex);
45 Объявляет — const auto origMappingUs = output->getVertexTextureCoordinateUs(meshIndex);
46 Объявляет — const auto mappingVs = output->getVertexTextureCoordinateVs(meshIndex);
47 Объявляет — const auto mappingUs = deduplicateTextureCoordinates(origMappingUs, mappingVs);
48 Объявляет — const auto faceCount = output->getFaceCount(meshIndex);
50 Объявляет — UVBarycentricMapping mapping{faceGetter, layoutPositions, layoutTexCoords, mappingUs, mappingVs, faceCount, getMemoryResource()};
53 Объявляет — auto srcMeshXs = output->getVertexPositionXs(meshIndex);
54 Объявляет — auto srcMeshYs = output->getVertexPositionYs(meshIndex);
55 Объявляет — auto srcMeshZs = output->getVertexPositionZs(meshIndex);
57 Объявляет — const auto getSrcVertex = [srcMeshXs, srcMeshYs, srcMeshZs](std::uint32_t positionIndex) { return fvec3{srcMeshXs[positionIndex], srcMeshYs[positionIndex], srcMeshZs[positionIndex]}; };
61 Перебор — for (std::uint16_t mi : findIndicesOfMeshLowerLODs(output))
62   Объявляет — const auto vertexLayoutPositionIndices = output->getVertexLayoutPositionIndices(mi);
63   Объявляет — const auto vertexLayoutTextureCoordinateIndices = output->getVertexLayoutTextureCoordinateIndices(mi);
64   Объявляет — const auto vs = output->getVertexTextureCoordinateVs(mi);
65   Объявляет — const auto us = deduplicateTextureCoordinates(output->getVertexTextureCoordinateUs(mi), vs);
66   Объявляет — const std::uint32_t positionCount = output->getVertexPositionCount(mi);
67   Объявляет — RawVector3Vector destVertexPositions{positionCount, {}, getMemoryResource()};
69   Объявляет — Vector<std::uint8_t> vertexLayoutsPerPosition{positionCount, {}, getMemoryResource()};
71   Цикл — for (std::uint32_t vli = 0u; vli < vertexLayoutPositionIndices.size(); ++vli)
72     Объявляет — std::uint32_t uvIndex = vertexLayoutTextureCoordinateIndices[vli];
73     Объявляет — const fvec2 uvs = {us[uvIndex], vs[uvIndex]};
74     Объявляет — const auto weightsIndicesPair = mapping.getBarycentric(uvs);
75     Объявляет — fvec3 barycentric = std::get<0>(weightsIndicesPair);
76     Объявляет — auto srcVtxIndices = std::get<1>(weightsIndicesPair);
78     Если (srcVtxIndices.size() == 0)
82       Объявляет — float minDistance = std::numeric_limits<float>::max();
83       Объявляет — std::uint32_t sourceTriangleIndex = std::numeric_limits<std::uint32_t>::max();
85       Цикл — for (std::uint32_t fi = 0u; fi < output->getFaceCount(mi); fi++)
86         Объявляет — const auto face = output->getFaceVertexLayoutIndices(mi, fi);
87         Если (std::find(face.begin(), face.end(), vli) == face.end())
88           Переходит к следующей итерации — continue;
92         Объявляет — Vector<fvec2> UVs{getMemoryResource()};
93         Перебор — for (const auto vertexLayoutIndex : face)
94           Записывает в uvIndex значение vertexLayoutTextureCoordinateIndices[vertexLayoutIndex]
95           Вызывает UVs.emplace_back(us[uvIndex], vs[uvIndex])
97         Объявляет — const BoundingBox faceBoundingBox{UVs};
100         Объявляет — auto bBoxes = mapping.getBoundingBoxes();
101         Цикл — for (std::uint32_t bi = 0u; bi < bBoxes.size(); bi++)
102           Объявляет — const auto& bBox = bBoxes[bi];
103           Если (bBox.overlaps(faceBoundingBox))
104             Объявляет — const float distance = bBox.distance(uvs);
105             Если (distance < minDistance)
106               Записывает в minDistance значение distance
107               Записывает в sourceTriangleIndex значение bi
113       Если (sourceTriangleIndex != std::numeric_limits<std::uint32_t>::max())
114         Записывает в barycentric значение mapping.getTriangle(sourceTriangleIndex).getBarycentricCoords(uvs)
115         Записывает в srcVtxIndices значение mapping.getTrianglePositionIndices(sourceTriangleIndex)
116       Иначе
117         Вызывает assert(false && "Could not map a vertex. It is not within a face of higher lod.")
118         Переходит к следующей итерации — continue;
121     Объявляет — const fvec3 src = getSrcVertex(srcVtxIndices[0]) * barycentric[0] + getSrcVertex(srcVtxIndices[1]) * barycentric[1] + getSrcVertex(srcVtxIndices[2]) * barycentric[2];
125     Объявляет — const uint32_t positionIndex = vertexLayoutPositionIndices[vli];
126     Объявляет — float& destX = destVertexPositions.xs[positionIndex];
127     Объявляет — float& destY = destVertexPositions.ys[positionIndex];
128     Объявляет — float& destZ = destVertexPositions.zs[positionIndex];
130     Объявляет — const auto vtxLayoutCount = ++vertexLayoutsPerPosition[positionIndex];
132     Объявляет — const auto lastDenominator = static_cast<float>(vtxLayoutCount - 1u);
133     Объявляет — const auto newDenominator = static_cast<float>(vtxLayoutCount);
134     Записывает в destX значение (destX * lastDenominator + src[0]) / newDenominator
135     Записывает в destY значение (destY * lastDenominator + src[1]) / newDenominator
136     Записывает в destZ значение (destZ * lastDenominator + src[2]) / newDenominator
138   Вызывает output->setVertexPositions(mi, std::move(destVertexPositions))
```

<a id="sym-52757"></a>

## dnac::CalculateMeshLowerLODsCommand::Impl::run::__anonefd0c9840102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 57 · function

```
dnac::CalculateMeshLowerLODsCommand::Impl::run::__anonefd0c9840102(std::uint32_t positionIndex)
```

Лямбда AST · строки 57–59

```
57 Захват лямбды — [srcMeshXs, srcMeshYs, srcMeshZs]
58 Возвращает fvec3{srcMeshXs[positionIndex], srcMeshYs[positionIndex], srcMeshZs[positionIndex]}
```

<a id="sym-52758"></a>

## dnac::CalculateMeshLowerLODsCommand::Impl::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 146 · function

```
StringView dnac::CalculateMeshLowerLODsCommand::Impl::getMeshName(DNACalibDNAReaderImpl * output,std::uint16_t mi)
```

AST · строки 146–153

```
147 Объявляет — const auto meshName = output->getMeshName(mi);
148 Объявляет — const auto underscoreIter = std::find(meshName.begin(), meshName.end(), '_');
149 Вызывает assert(underscoreIter != meshName.end() && "Mesh naming does not follow convention.")
151 Объявляет — auto length = static_cast<size_t>(std::distance(meshName.begin(), underscoreIter));
152 Возвращает {meshName.data(), length}
```

<a id="sym-52759"></a>

## dnac::CalculateMeshLowerLODsCommand::Impl::findIndicesOfMeshLowerLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 155 · function

```
Vector<std::uint16_t> dnac::CalculateMeshLowerLODsCommand::Impl::findIndicesOfMeshLowerLODs(DNACalibDNAReaderImpl * output)
```

AST · строки 155–173

```
156 Объявляет — Vector<std::uint16_t> lowerLODIndices{getMemoryResource()};
157 Объявляет — bool isLowerLOD = false;
158 Объявляет — auto meshName = getMeshName(output, meshIndex);
159 Цикл — for (std::uint16_t lodIndex = 0u; lodIndex < output->getLODCount(); ++lodIndex)
160   Объявляет — auto lodMeshIndices = output->getMeshIndicesForLOD(lodIndex);
161   Если (isLowerLOD)
162     Перебор — for (std::uint16_t mi : lodMeshIndices)
163       Если (meshName == getMeshName(output, mi))
164         Вызывает lowerLODIndices.push_back(mi)
165         Выходит из ближайшего цикла или switch — break;
168   Иначе
169     Записывает в isLowerLOD значение std::find(lodMeshIndices.begin(), lodMeshIndices.end(), meshIndex) != lodMeshIndices.end()
172 Возвращает lowerLODIndices
```

<a id="sym-52760"></a>

## dnac::CalculateMeshLowerLODsCommand::Impl::deduplicateTextureCoordinates

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 175 · function

```
Vector<float> dnac::CalculateMeshLowerLODsCommand::Impl::deduplicateTextureCoordinates(ConstArrayView<float> us,ConstArrayView<float> vs)
```

AST · строки 175–183

```
176 Объявляет — Vector<float> usCopy{us.begin(), us.end(), getMemoryResource()};
177 Если (isUVMapOverlapping(us, vs))
180   Вызывает offsetOverlappingUVMapRegion(usCopy, {const_cast<float*>(vs.data()), vs.size()}, 1.0f, 0.0f)
182 Возвращает usCopy
```

<a id="sym-52761"></a>

## dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 189 · function

```
dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand(MemoryResource * memRes)
```

AST · строки 189–191

```
189 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
190 Пустое тело функции.
```

<a id="sym-52762"></a>

## dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 193 · function

```
dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand(std::uint16_t meshIndex,MemoryResource * memRes)
```

AST · строки 193–197

```
193 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
196 Вызывает pImpl->setMeshIndex(meshIndex)
```

<a id="sym-52763"></a>

## dnac::CalculateMeshLowerLODsCommand::~CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 199 · prototype

```
dnac::CalculateMeshLowerLODsCommand::~CalculateMeshLowerLODsCommand()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52764"></a>

## dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 200 · prototype

```
dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand(CalculateMeshLowerLODsCommand &&)
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52765"></a>

## dnac::CalculateMeshLowerLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 201 · prototype

```
CalculateMeshLowerLODsCommand & dnac::CalculateMeshLowerLODsCommand::operator =(CalculateMeshLowerLODsCommand &&)
```

Явное объявление · строки 201–201

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52766"></a>

## dnac::CalculateMeshLowerLODsCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 203 · function

```
void dnac::CalculateMeshLowerLODsCommand::setMeshIndex(std::uint16_t meshIndex)
```

Передаёт управление pImpl->setMeshIndex с аргументами meshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 203–205

```
204 Вызывает pImpl->setMeshIndex(meshIndex)
```

<a id="sym-52767"></a>

## dnac::CalculateMeshLowerLODsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommand.cpp, строка 207 · function

```
void dnac::CalculateMeshLowerLODsCommand::run(DNACalibDNAReader * output)
```

AST · строки 207–209

```
208 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52768"></a>

## dnac::near

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommandImpl.cpp, строка 11 · function

```
bool dnac::near(float a,float b,float threshold)
```

AST · строки 11–13

```
12 Возвращает std::fabs(a - b) < threshold
```

<a id="sym-52769"></a>

## dnac::isUVMapOverlapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommandImpl.cpp, строка 15 · function

```
bool dnac::isUVMapOverlapping(ConstArrayView<float> us,ConstArrayView<float> vs,std::size_t overlapCountThreshold,float uvCompareThreshold)
```

AST · строки 15–41

```
21 Вызывает assert(us.size() == vs.size())
23 Если ((us.size() % 2ul) != 0ul)
24   Возвращает false
27 Объявляет — const std::size_t half = (us.size() / 2ul);
28 Цикл — for (std::size_t i = {}; i < std::min(half, overlapCountThreshold); ++i)
29   Объявляет — bool found = false;
30   Цикл — for (std::size_t j = half; j < us.size(); ++j)
31     Если (near(us[i], us[j], uvCompareThreshold) && near(vs[i], vs[j], uvCompareThreshold))
32       Записывает в found значение true
33       Выходит из ближайшего цикла или switch — break;
36   Если (!found)
37     Возвращает false
40 Возвращает true
```

<a id="sym-52770"></a>

## dnac::offsetOverlappingUVMapRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommandImpl.cpp, строка 44 · function

```
void dnac::offsetOverlappingUVMapRegion(ArrayView<float> us,ArrayView<float> vs,float uOffset,float vOffset,float uvCompareThreshold)
```

AST · строки 44–60

```
45 Вызывает assert(us.size() == vs.size())
46 Объявляет — const std::size_t half = (us.size() / 2ul);
47 Цикл — for (std::size_t i = {}; i < half; ++i)
48   Цикл — for (std::size_t j = half; j < us.size(); ++j)
49     Если (near(us[i], us[j], uvCompareThreshold) && near(vs[i], vs[j], uvCompareThreshold))
50       Если (uOffset != 0.0f)
51         Обновляет us[i] операцией += с uOffset
53       Если (vOffset != 0.0f)
54         Обновляет vs[i] операцией += с vOffset
56       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-52771"></a>

## dnac::isUVMapOverlapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommandImpl.h, строка 9 · prototype

```
bool dnac::isUVMapOverlapping(ConstArrayView<float> us,ConstArrayView<float> vs,std::size_t overlapCountThreshold=10ul,float uvCompareThreshold=0.0002f)
```

[Разбор связанной реализации](symbols-0053.md#sym-52769)

<a id="sym-52772"></a>

## dnac::offsetOverlappingUVMapRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CalculateMeshLowerLODsCommandImpl.h, строка 13 · prototype

```
void dnac::offsetOverlappingUVMapRegion(ArrayView<float> us,ArrayView<float> vs,float uOffset=1.0f,float vOffset=0.0f,float uvCompareThreshold=0.0002f)
```

[Разбор связанной реализации](symbols-0053.md#sym-52770)

<a id="sym-52773"></a>

## dnac::ClearBlendShapesCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ClearBlendShapesCommand.cpp, строка 17 · function

```
dnac::ClearBlendShapesCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–19

```
17 Инициализирует — : Super{memRes_}
18 Пустое тело функции.
```

<a id="sym-52774"></a>

## dnac::ClearBlendShapesCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ClearBlendShapesCommand.cpp, строка 21 · function

```
void dnac::ClearBlendShapesCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 21–33

```
22 Вызывает output->clearBlendShapeChannelNames()
23 Вызывает output->clearBlendShapeChannelIndices()
24 Вызывает output->clearLODBlendShapeChannelMappings()
25 Вызывает output->clearMeshBlendShapeChannelMappings()
26 Цикл — for (std::uint16_t i = 0; i < output->getMeshCount(); ++i)
27   Вызывает output->clearBlendShapeTargets(i)
29 Объявляет — Vector<std::uint16_t> lods{output->getLODCount(), 0u, getMemoryResource()};
30 Вызывает output->setBlendShapeChannelLODs(lods.data(), static_cast<std::uint16_t>(lods.size()))
31 Вызывает output->setBlendShapeChannelInputIndices(nullptr, 0)
32 Вызывает output->setBlendShapeChannelOutputIndices(nullptr, 0)
```

<a id="sym-52775"></a>

## dnac::ClearBlendShapesCommand::ClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ClearBlendShapesCommand.cpp, строка 36 · function

```
dnac::ClearBlendShapesCommand::ClearBlendShapesCommand(MemoryResource * memRes)
```

AST · строки 36–38

```
36 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
37 Пустое тело функции.
```

<a id="sym-52776"></a>

## dnac::ClearBlendShapesCommand::~ClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ClearBlendShapesCommand.cpp, строка 40 · prototype

```
dnac::ClearBlendShapesCommand::~ClearBlendShapesCommand()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52777"></a>

## dnac::ClearBlendShapesCommand::ClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ClearBlendShapesCommand.cpp, строка 41 · prototype

```
dnac::ClearBlendShapesCommand::ClearBlendShapesCommand(ClearBlendShapesCommand &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52778"></a>

## dnac::ClearBlendShapesCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ClearBlendShapesCommand.cpp, строка 42 · prototype

```
ClearBlendShapesCommand & dnac::ClearBlendShapesCommand::operator =(ClearBlendShapesCommand &&)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52779"></a>

## dnac::ClearBlendShapesCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ClearBlendShapesCommand.cpp, строка 44 · function

```
void dnac::ClearBlendShapesCommand::run(DNACalibDNAReader * output)
```

AST · строки 44–46

```
45 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52780"></a>

## dnac::CommandSequence::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 15 · function

```
dnac::CommandSequence::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 15–18

```
15 Инициализирует — : Super{memRes_}, commands{memRes_}
17 Пустое тело функции.
```

<a id="sym-52781"></a>

## dnac::CommandSequence::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 20 · function

```
void dnac::CommandSequence::Impl::run(DNACalibDNAReader * output)
```

AST · строки 20–24

```
21 Перебор — for (auto& cmd : commands)
22   Вызывает cmd->run(output)
```

<a id="sym-52782"></a>

## dnac::CommandSequence::Impl::add

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 26 · function

```
void dnac::CommandSequence::Impl::add(Command * command)
```

Передаёт управление commands.push_back с аргументами command. Сам вызов записан как отдельная инструкция.

AST · строки 26–28

```
27 Вызывает commands.push_back(command)
```

<a id="sym-52783"></a>

## dnac::CommandSequence::Impl::remove

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 30 · function

```
void dnac::CommandSequence::Impl::remove(Command * command)
```

AST · строки 30–35

```
31 Объявляет — auto it = std::find(commands.begin(), commands.end(), command);
32 Если (it != commands.end())
33   Вызывает commands.erase(it)
```

<a id="sym-52784"></a>

## dnac::CommandSequence::Impl::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 37 · function

```
bool dnac::CommandSequence::Impl::contains(Command * command) const
```

AST · строки 37–39

```
38 Возвращает (std::find(commands.begin(), commands.end(), command) != commands.end())
```

<a id="sym-52785"></a>

## dnac::CommandSequence::Impl::size

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 41 · function

```
std::size_t dnac::CommandSequence::Impl::size() const
```

Возвращает результат commands.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает commands.size()
```

<a id="sym-52786"></a>

## dnac::CommandSequence::CommandSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 49 · function

```
dnac::CommandSequence::CommandSequence(MemoryResource * memRes)
```

AST · строки 49–51

```
49 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
50 Пустое тело функции.
```

<a id="sym-52787"></a>

## dnac::CommandSequence::~CommandSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 53 · prototype

```
dnac::CommandSequence::~CommandSequence()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52788"></a>

## dnac::CommandSequence::CommandSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 54 · prototype

```
dnac::CommandSequence::CommandSequence(CommandSequence &&)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52789"></a>

## dnac::CommandSequence::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 55 · prototype

```
CommandSequence & dnac::CommandSequence::operator =(CommandSequence &&)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52790"></a>

## dnac::CommandSequence::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 57 · function

```
void dnac::CommandSequence::run(DNACalibDNAReader * output)
```

Передаёт управление pImpl->run с аргументами output. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает pImpl->run(output)
```

<a id="sym-52791"></a>

## dnac::CommandSequence::add

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 61 · function

```
void dnac::CommandSequence::add(Command * command)
```

Передаёт управление pImpl->add с аргументами command. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает pImpl->add(command)
```

<a id="sym-52792"></a>

## dnac::CommandSequence::add

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 65 · function

```
void dnac::CommandSequence::add(ArrayView<Command> commands)
```

AST · строки 65–69

```
66 Перебор — for (auto& cmd : commands)
67   Вызывает pImpl->add(&cmd)
```

<a id="sym-52793"></a>

## dnac::CommandSequence::remove

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 71 · function

```
void dnac::CommandSequence::remove(Command * command)
```

Передаёт управление pImpl->remove с аргументами command. Сам вызов записан как отдельная инструкция.

AST · строки 71–73

```
72 Вызывает pImpl->remove(command)
```

<a id="sym-52794"></a>

## dnac::CommandSequence::remove

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 75 · function

```
void dnac::CommandSequence::remove(ArrayView<Command> commands)
```

AST · строки 75–79

```
76 Перебор — for (auto& cmd : commands)
77   Вызывает pImpl->remove(&cmd)
```

<a id="sym-52795"></a>

## dnac::CommandSequence::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 81 · function

```
bool dnac::CommandSequence::contains(Command * command) const
```

Возвращает результат pImpl->contains с аргументами command. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает pImpl->contains(command)
```

<a id="sym-52796"></a>

## dnac::CommandSequence::size

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/CommandSequence.cpp, строка 85 · function

```
std::size_t dnac::CommandSequence::size() const
```

Возвращает результат pImpl->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает pImpl->size()
```

<a id="sym-52797"></a>

## dnac::ConvertUnitsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 17 · function

```
dnac::ConvertUnitsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–19

```
17 Инициализирует — : Super{memRes_}
18 Пустое тело функции.
```

<a id="sym-52798"></a>

## dnac::ConvertUnitsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 21 · function

```
void dnac::ConvertUnitsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 21–24

```
22 Вызывает output->convertToTranslationUnit(translationUnit)
23 Вызывает output->convertToRotationUnit(rotationUnit)
```

<a id="sym-52799"></a>

## dnac::ConvertUnitsCommand::Impl::setTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 26 · function

```
void dnac::ConvertUnitsCommand::Impl::setTranslationUnit(TranslationUnit translationUnit_)
```

Выполняет присваивание translationUnit из translationUnit_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–28

```
27 Записывает в translationUnit значение translationUnit_
```

<a id="sym-52800"></a>

## dnac::ConvertUnitsCommand::Impl::setRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 30 · function

```
void dnac::ConvertUnitsCommand::Impl::setRotationUnit(RotationUnit rotationUnit_)
```

Выполняет присваивание rotationUnit из rotationUnit_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–32

```
31 Записывает в rotationUnit значение rotationUnit_
```

<a id="sym-52801"></a>

## dnac::ConvertUnitsCommand::ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 39 · function

```
dnac::ConvertUnitsCommand::ConvertUnitsCommand(MemoryResource * memRes)
```

AST · строки 39–41

```
39 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
40 Пустое тело функции.
```

<a id="sym-52802"></a>

## dnac::ConvertUnitsCommand::ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 43 · function

```
dnac::ConvertUnitsCommand::ConvertUnitsCommand(TranslationUnit translationUnit,RotationUnit rotationUnit,MemoryResource * memRes)
```

AST · строки 43–47

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
45 Вызывает pImpl->setTranslationUnit(translationUnit)
46 Вызывает pImpl->setRotationUnit(rotationUnit)
```

<a id="sym-52803"></a>

## dnac::ConvertUnitsCommand::~ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 49 · prototype

```
dnac::ConvertUnitsCommand::~ConvertUnitsCommand()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52804"></a>

## dnac::ConvertUnitsCommand::ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 50 · prototype

```
dnac::ConvertUnitsCommand::ConvertUnitsCommand(ConvertUnitsCommand &&)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52805"></a>

## dnac::ConvertUnitsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 51 · prototype

```
ConvertUnitsCommand & dnac::ConvertUnitsCommand::operator =(ConvertUnitsCommand &&)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52806"></a>

## dnac::ConvertUnitsCommand::setTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 53 · function

```
void dnac::ConvertUnitsCommand::setTranslationUnit(TranslationUnit translationUnit)
```

Передаёт управление pImpl->setTranslationUnit с аргументами translationUnit. Сам вызов записан как отдельная инструкция.

AST · строки 53–55

```
54 Вызывает pImpl->setTranslationUnit(translationUnit)
```

<a id="sym-52807"></a>

## dnac::ConvertUnitsCommand::setRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 57 · function

```
void dnac::ConvertUnitsCommand::setRotationUnit(RotationUnit rotationUnit)
```

Передаёт управление pImpl->setRotationUnit с аргументами rotationUnit. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает pImpl->setRotationUnit(rotationUnit)
```

<a id="sym-52808"></a>

## dnac::ConvertUnitsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ConvertUnitsCommand.cpp, строка 61 · function

```
void dnac::ConvertUnitsCommand::run(DNACalibDNAReader * output)
```

AST · строки 61–63

```
62 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52809"></a>

## dnac::PruneBlendShapeTargetsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 17 · function

```
dnac::PruneBlendShapeTargetsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, threshold{}
19 Пустое тело функции.
```

<a id="sym-52810"></a>

## dnac::PruneBlendShapeTargetsCommand::Impl::setThreshold

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 22 · function

```
void dnac::PruneBlendShapeTargetsCommand::Impl::setThreshold(float threshold_)
```

Выполняет присваивание threshold из threshold_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–24

```
23 Записывает в threshold значение threshold_
```

<a id="sym-52811"></a>

## dnac::PruneBlendShapeTargetsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 26 · function

```
void dnac::PruneBlendShapeTargetsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->pruneBlendShapeTargets с аргументами threshold. Сам вызов записан как отдельная инструкция.

AST · строки 26–28

```
27 Вызывает output->pruneBlendShapeTargets(threshold)
```

<a id="sym-52812"></a>

## dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 34 · function

```
dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand(MemoryResource * memRes)
```

AST · строки 34–36

```
34 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
35 Пустое тело функции.
```

<a id="sym-52813"></a>

## dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 38 · function

```
dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand(float threshold,MemoryResource * memRes)
```

AST · строки 38–42

```
38 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
41 Вызывает pImpl->setThreshold(threshold)
```

<a id="sym-52814"></a>

## dnac::PruneBlendShapeTargetsCommand::~PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 44 · prototype

```
dnac::PruneBlendShapeTargetsCommand::~PruneBlendShapeTargetsCommand()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52815"></a>

## dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 45 · prototype

```
dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand(PruneBlendShapeTargetsCommand &&)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52816"></a>

## dnac::PruneBlendShapeTargetsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 46 · prototype

```
PruneBlendShapeTargetsCommand & dnac::PruneBlendShapeTargetsCommand::operator =(PruneBlendShapeTargetsCommand &&)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52817"></a>

## dnac::PruneBlendShapeTargetsCommand::setThreshold

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 48 · function

```
void dnac::PruneBlendShapeTargetsCommand::setThreshold(float threshold)
```

Передаёт управление pImpl->setThreshold с аргументами threshold. Сам вызов записан как отдельная инструкция.

AST · строки 48–50

```
49 Вызывает pImpl->setThreshold(threshold)
```

<a id="sym-52818"></a>

## dnac::PruneBlendShapeTargetsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/PruneBlendShapeTargetsCommand.cpp, строка 52 · function

```
void dnac::PruneBlendShapeTargetsCommand::run(DNACalibDNAReader * output)
```

AST · строки 52–54

```
53 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52819"></a>

## dnac::RemoveAnimatedMapCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 17 · function

```
dnac::RemoveAnimatedMapCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, animatedMapIndices{memRes_}
19 Пустое тело функции.
```

<a id="sym-52820"></a>

## dnac::RemoveAnimatedMapCommand::Impl::setAnimatedMapIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 22 · function

```
void dnac::RemoveAnimatedMapCommand::Impl::setAnimatedMapIndex(std::uint16_t animatedMapIndex_)
```

AST · строки 22–25

```
23 Вызывает animatedMapIndices.resize(1)
24 Записывает в animatedMapIndices[0] значение animatedMapIndex_
```

<a id="sym-52821"></a>

## dnac::RemoveAnimatedMapCommand::Impl::setAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 27 · function

```
void dnac::RemoveAnimatedMapCommand::Impl::setAnimatedMapIndices(ConstArrayView<std::uint16_t> animatedMapIndices_)
```

AST · строки 27–29

```
28 Вызывает animatedMapIndices.assign(animatedMapIndices_.begin(), animatedMapIndices_.end())
```

<a id="sym-52822"></a>

## dnac::RemoveAnimatedMapCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 31 · function

```
void dnac::RemoveAnimatedMapCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->removeAnimatedMaps с аргументами ConstArrayView<std::uint16_t>{animatedMapIndices}. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает output->removeAnimatedMaps(ConstArrayView<std::uint16_t>{animatedMapIndices})
```

<a id="sym-52823"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 39 · function

```
dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(MemoryResource * memRes)
```

AST · строки 39–41

```
39 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
40 Пустое тело функции.
```

<a id="sym-52824"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 43 · function

```
dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(std::uint16_t animatedMapIndex,MemoryResource * memRes)
```

AST · строки 43–47

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
46 Вызывает pImpl->setAnimatedMapIndex(animatedMapIndex)
```

<a id="sym-52825"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 49 · function

```
dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(ConstArrayView<std::uint16_t> animatedMapIndices,MemoryResource * memRes)
```

AST · строки 49–53

```
49 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
52 Вызывает pImpl->setAnimatedMapIndices(animatedMapIndices)
```

<a id="sym-52826"></a>

## dnac::RemoveAnimatedMapCommand::~RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 55 · prototype

```
dnac::RemoveAnimatedMapCommand::~RemoveAnimatedMapCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52827"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 56 · prototype

```
dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(RemoveAnimatedMapCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52828"></a>

## dnac::RemoveAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 57 · prototype

```
RemoveAnimatedMapCommand & dnac::RemoveAnimatedMapCommand::operator =(RemoveAnimatedMapCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52829"></a>

## dnac::RemoveAnimatedMapCommand::setAnimatedMapIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 59 · function

```
void dnac::RemoveAnimatedMapCommand::setAnimatedMapIndex(std::uint16_t animatedMapIndex)
```

Передаёт управление pImpl->setAnimatedMapIndex с аргументами animatedMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает pImpl->setAnimatedMapIndex(animatedMapIndex)
```

<a id="sym-52830"></a>

## dnac::RemoveAnimatedMapCommand::setAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 63 · function

```
void dnac::RemoveAnimatedMapCommand::setAnimatedMapIndices(ConstArrayView<std::uint16_t> animatedMapIndices)
```

Передаёт управление pImpl->setAnimatedMapIndices с аргументами animatedMapIndices. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setAnimatedMapIndices(animatedMapIndices)
```

<a id="sym-52831"></a>

## dnac::RemoveAnimatedMapCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveAnimatedMapCommand.cpp, строка 67 · function

```
void dnac::RemoveAnimatedMapCommand::run(DNACalibDNAReader * output)
```

AST · строки 67–69

```
68 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52832"></a>

## dnac::RemoveBlendShapeCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 17 · function

```
dnac::RemoveBlendShapeCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, blendShapeIndices{memRes_}
19 Пустое тело функции.
```

<a id="sym-52833"></a>

## dnac::RemoveBlendShapeCommand::Impl::setBlendShapeIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 22 · function

```
void dnac::RemoveBlendShapeCommand::Impl::setBlendShapeIndex(std::uint16_t blendShapeIndex_)
```

AST · строки 22–25

```
23 Вызывает blendShapeIndices.resize(1)
24 Записывает в blendShapeIndices[0] значение blendShapeIndex_
```

<a id="sym-52834"></a>

## dnac::RemoveBlendShapeCommand::Impl::setBlendShapeIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 27 · function

```
void dnac::RemoveBlendShapeCommand::Impl::setBlendShapeIndices(ConstArrayView<std::uint16_t> blendShapeIndices_)
```

AST · строки 27–29

```
28 Вызывает blendShapeIndices.assign(blendShapeIndices_.begin(), blendShapeIndices_.end())
```

<a id="sym-52835"></a>

## dnac::RemoveBlendShapeCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 31 · function

```
void dnac::RemoveBlendShapeCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->removeBlendShapes с аргументами ConstArrayView<std::uint16_t>{blendShapeIndices}. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает output->removeBlendShapes(ConstArrayView<std::uint16_t>{blendShapeIndices})
```

<a id="sym-52836"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 39 · function

```
dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(MemoryResource * memRes)
```

AST · строки 39–41

```
39 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
40 Пустое тело функции.
```

<a id="sym-52837"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 43 · function

```
dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(std::uint16_t blendShapeIndex,MemoryResource * memRes)
```

AST · строки 43–47

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
46 Вызывает pImpl->setBlendShapeIndex(blendShapeIndex)
```

<a id="sym-52838"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 49 · function

```
dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(ConstArrayView<std::uint16_t> blendShapeIndices,MemoryResource * memRes)
```

AST · строки 49–53

```
49 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
52 Вызывает pImpl->setBlendShapeIndices(blendShapeIndices)
```

<a id="sym-52839"></a>

## dnac::RemoveBlendShapeCommand::~RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 55 · prototype

```
dnac::RemoveBlendShapeCommand::~RemoveBlendShapeCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52840"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 56 · prototype

```
dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(RemoveBlendShapeCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52841"></a>

## dnac::RemoveBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 57 · prototype

```
RemoveBlendShapeCommand & dnac::RemoveBlendShapeCommand::operator =(RemoveBlendShapeCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52842"></a>

## dnac::RemoveBlendShapeCommand::setBlendShapeIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 59 · function

```
void dnac::RemoveBlendShapeCommand::setBlendShapeIndex(std::uint16_t blendShapeIndex)
```

Передаёт управление pImpl->setBlendShapeIndex с аргументами blendShapeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает pImpl->setBlendShapeIndex(blendShapeIndex)
```

<a id="sym-52843"></a>

## dnac::RemoveBlendShapeCommand::setBlendShapeIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 63 · function

```
void dnac::RemoveBlendShapeCommand::setBlendShapeIndices(ConstArrayView<std::uint16_t> blendShapeIndices)
```

Передаёт управление pImpl->setBlendShapeIndices с аргументами blendShapeIndices. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setBlendShapeIndices(blendShapeIndices)
```

<a id="sym-52844"></a>

## dnac::RemoveBlendShapeCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveBlendShapeCommand.cpp, строка 67 · function

```
void dnac::RemoveBlendShapeCommand::run(DNACalibDNAReader * output)
```

AST · строки 67–69

```
68 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52845"></a>

## dnac::RemoveJointAnimationCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 17 · function

```
dnac::RemoveJointAnimationCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, jointIndices{memRes_}
19 Пустое тело функции.
```

<a id="sym-52846"></a>

## dnac::RemoveJointAnimationCommand::Impl::setJointIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 22 · function

```
void dnac::RemoveJointAnimationCommand::Impl::setJointIndex(std::uint16_t jointIndex_)
```

AST · строки 22–25

```
23 Вызывает jointIndices.resize(1)
24 Записывает в jointIndices[0] значение jointIndex_
```

<a id="sym-52847"></a>

## dnac::RemoveJointAnimationCommand::Impl::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 27 · function

```
void dnac::RemoveJointAnimationCommand::Impl::setJointIndices(ConstArrayView<std::uint16_t> jointIndices_)
```

AST · строки 27–29

```
28 Вызывает jointIndices.assign(jointIndices_.begin(), jointIndices_.end())
```

<a id="sym-52848"></a>

## dnac::RemoveJointAnimationCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 31 · function

```
void dnac::RemoveJointAnimationCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->removeJointAnimations с аргументами ConstArrayView<std::uint16_t>{jointIndices}. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает output->removeJointAnimations(ConstArrayView<std::uint16_t>{jointIndices})
```

<a id="sym-52849"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 39 · function

```
dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(MemoryResource * memRes)
```

AST · строки 39–41

```
39 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
40 Пустое тело функции.
```

<a id="sym-52850"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 43 · function

```
dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(std::uint16_t jointIndex,MemoryResource * memRes)
```

AST · строки 43–47

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
46 Вызывает pImpl->setJointIndex(jointIndex)
```

<a id="sym-52851"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 49 · function

```
dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(ConstArrayView<std::uint16_t> jointIndices,MemoryResource * memRes)
```

AST · строки 49–53

```
49 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
52 Вызывает pImpl->setJointIndices(jointIndices)
```

<a id="sym-52852"></a>

## dnac::RemoveJointAnimationCommand::~RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 55 · prototype

```
dnac::RemoveJointAnimationCommand::~RemoveJointAnimationCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52853"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 56 · prototype

```
dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(RemoveJointAnimationCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52854"></a>

## dnac::RemoveJointAnimationCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 57 · prototype

```
RemoveJointAnimationCommand & dnac::RemoveJointAnimationCommand::operator =(RemoveJointAnimationCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52855"></a>

## dnac::RemoveJointAnimationCommand::setJointIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 59 · function

```
void dnac::RemoveJointAnimationCommand::setJointIndex(std::uint16_t jointIndex)
```

Передаёт управление pImpl->setJointIndex с аргументами jointIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает pImpl->setJointIndex(jointIndex)
```

<a id="sym-52856"></a>

## dnac::RemoveJointAnimationCommand::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 63 · function

```
void dnac::RemoveJointAnimationCommand::setJointIndices(ConstArrayView<std::uint16_t> jointIndices)
```

Передаёт управление pImpl->setJointIndices с аргументами jointIndices. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setJointIndices(jointIndices)
```

<a id="sym-52857"></a>

## dnac::RemoveJointAnimationCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointAnimationCommand.cpp, строка 67 · function

```
void dnac::RemoveJointAnimationCommand::run(DNACalibDNAReader * output)
```

AST · строки 67–69

```
68 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52858"></a>

## dnac::RemoveJointCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 17 · function

```
dnac::RemoveJointCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, jointIndices{memRes_}
19 Пустое тело функции.
```

<a id="sym-52859"></a>

## dnac::RemoveJointCommand::Impl::setJointIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 22 · function

```
void dnac::RemoveJointCommand::Impl::setJointIndex(std::uint16_t jointIndex_)
```

AST · строки 22–25

```
23 Вызывает jointIndices.resize(1)
24 Записывает в jointIndices[0] значение jointIndex_
```

<a id="sym-52860"></a>

## dnac::RemoveJointCommand::Impl::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 27 · function

```
void dnac::RemoveJointCommand::Impl::setJointIndices(ConstArrayView<std::uint16_t> jointIndices_)
```

AST · строки 27–29

```
28 Вызывает jointIndices.assign(jointIndices_.begin(), jointIndices_.end())
```

<a id="sym-52861"></a>

## dnac::RemoveJointCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 31 · function

```
void dnac::RemoveJointCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->removeJoints с аргументами ConstArrayView<std::uint16_t>{jointIndices}. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает output->removeJoints(ConstArrayView<std::uint16_t>{jointIndices})
```

<a id="sym-52862"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 39 · function

```
dnac::RemoveJointCommand::RemoveJointCommand(MemoryResource * memRes)
```

AST · строки 39–41

```
39 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
40 Пустое тело функции.
```

<a id="sym-52863"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 43 · function

```
dnac::RemoveJointCommand::RemoveJointCommand(std::uint16_t jointIndex,MemoryResource * memRes)
```

AST · строки 43–47

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
46 Вызывает pImpl->setJointIndex(jointIndex)
```

<a id="sym-52864"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 49 · function

```
dnac::RemoveJointCommand::RemoveJointCommand(ConstArrayView<std::uint16_t> jointIndices,MemoryResource * memRes)
```

AST · строки 49–53

```
49 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
52 Вызывает pImpl->setJointIndices(jointIndices)
```

<a id="sym-52865"></a>

## dnac::RemoveJointCommand::~RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 55 · prototype

```
dnac::RemoveJointCommand::~RemoveJointCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52866"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 56 · prototype

```
dnac::RemoveJointCommand::RemoveJointCommand(RemoveJointCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52867"></a>

## dnac::RemoveJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 57 · prototype

```
RemoveJointCommand & dnac::RemoveJointCommand::operator =(RemoveJointCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52868"></a>

## dnac::RemoveJointCommand::setJointIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 59 · function

```
void dnac::RemoveJointCommand::setJointIndex(std::uint16_t jointIndex)
```

Передаёт управление pImpl->setJointIndex с аргументами jointIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает pImpl->setJointIndex(jointIndex)
```

<a id="sym-52869"></a>

## dnac::RemoveJointCommand::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 63 · function

```
void dnac::RemoveJointCommand::setJointIndices(ConstArrayView<std::uint16_t> jointIndices)
```

Передаёт управление pImpl->setJointIndices с аргументами jointIndices. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setJointIndices(jointIndices)
```

<a id="sym-52870"></a>

## dnac::RemoveJointCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveJointCommand.cpp, строка 67 · function

```
void dnac::RemoveJointCommand::run(DNACalibDNAReader * output)
```

AST · строки 67–69

```
68 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52871"></a>

## dnac::RemoveMeshCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 17 · function

```
dnac::RemoveMeshCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, meshIndices{memRes_}
19 Пустое тело функции.
```

<a id="sym-52872"></a>

## dnac::RemoveMeshCommand::Impl::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 22 · function

```
void dnac::RemoveMeshCommand::Impl::setMeshIndex(std::uint16_t meshIndex_)
```

AST · строки 22–25

```
23 Вызывает meshIndices.resize(1)
24 Записывает в meshIndices[0] значение meshIndex_
```

<a id="sym-52873"></a>

## dnac::RemoveMeshCommand::Impl::setMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 27 · function

```
void dnac::RemoveMeshCommand::Impl::setMeshIndices(ConstArrayView<std::uint16_t> meshIndices_)
```

AST · строки 27–29

```
28 Вызывает meshIndices.assign(meshIndices_.begin(), meshIndices_.end())
```

<a id="sym-52874"></a>

## dnac::RemoveMeshCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 31 · function

```
void dnac::RemoveMeshCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->removeMeshes с аргументами ConstArrayView<std::uint16_t>{meshIndices}. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает output->removeMeshes(ConstArrayView<std::uint16_t>{meshIndices})
```

<a id="sym-52875"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 39 · function

```
dnac::RemoveMeshCommand::RemoveMeshCommand(MemoryResource * memRes)
```

AST · строки 39–41

```
39 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
40 Пустое тело функции.
```

<a id="sym-52876"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 43 · function

```
dnac::RemoveMeshCommand::RemoveMeshCommand(std::uint16_t meshIndex,MemoryResource * memRes)
```

AST · строки 43–47

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
46 Вызывает pImpl->setMeshIndex(meshIndex)
```

<a id="sym-52877"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 49 · function

```
dnac::RemoveMeshCommand::RemoveMeshCommand(ConstArrayView<std::uint16_t> meshIndices,MemoryResource * memRes)
```

AST · строки 49–53

```
49 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
52 Вызывает pImpl->setMeshIndices(meshIndices)
```

<a id="sym-52878"></a>

## dnac::RemoveMeshCommand::~RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 55 · prototype

```
dnac::RemoveMeshCommand::~RemoveMeshCommand()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52879"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 56 · prototype

```
dnac::RemoveMeshCommand::RemoveMeshCommand(RemoveMeshCommand &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52880"></a>

## dnac::RemoveMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 57 · prototype

```
RemoveMeshCommand & dnac::RemoveMeshCommand::operator =(RemoveMeshCommand &&)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52881"></a>

## dnac::RemoveMeshCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 59 · function

```
void dnac::RemoveMeshCommand::setMeshIndex(std::uint16_t meshIndex)
```

Передаёт управление pImpl->setMeshIndex с аргументами meshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает pImpl->setMeshIndex(meshIndex)
```

<a id="sym-52882"></a>

## dnac::RemoveMeshCommand::setMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 63 · function

```
void dnac::RemoveMeshCommand::setMeshIndices(ConstArrayView<std::uint16_t> meshIndices)
```

Передаёт управление pImpl->setMeshIndices с аргументами meshIndices. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setMeshIndices(meshIndices)
```

<a id="sym-52883"></a>

## dnac::RemoveMeshCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RemoveMeshCommand.cpp, строка 67 · function

```
void dnac::RemoveMeshCommand::run(DNACalibDNAReader * output)
```

AST · строки 67–69

```
68 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52884"></a>

## dnac::RenameAnimatedMapCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 22 · function

```
dnac::RenameAnimatedMapCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 22–24

```
22 Инициализирует — : Super{memRes_}
23 Пустое тело функции.
```

<a id="sym-52885"></a>

## dnac::RenameAnimatedMapCommand::Impl::getNameCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 27 · function

```
std::uint16_t dnac::RenameAnimatedMapCommand::Impl::getNameCount(const dna::Reader * input) const
```

Возвращает результат input->getAnimatedMapCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает input->getAnimatedMapCount()
```

<a id="sym-52886"></a>

## dnac::RenameAnimatedMapCommand::Impl::getNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 31 · function

```
StringView dnac::RenameAnimatedMapCommand::Impl::getNameByIndex(const dna::Reader * input,std::uint16_t index_) const
```

Возвращает результат input->getAnimatedMapName с аргументами index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает input->getAnimatedMapName(index_)
```

<a id="sym-52887"></a>

## dnac::RenameAnimatedMapCommand::Impl::setNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 35 · function

```
void dnac::RenameAnimatedMapCommand::Impl::setNameByIndex(dna::Writer * output,std::uint16_t index_,const char * name)
```

Передаёт управление output->setAnimatedMapName с аргументами index_, name. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает output->setAnimatedMapName(index_, name)
```

<a id="sym-52888"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 43 · function

```
dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(MemoryResource * memRes)
```

AST · строки 43–45

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
44 Пустое тело функции.
```

<a id="sym-52889"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 47 · function

```
dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(std::uint16_t animatedMapIndex,const char * newName,MemoryResource * memRes)
```

AST · строки 47–51

```
47 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
50 Вызывает pImpl->setName(animatedMapIndex, newName)
```

<a id="sym-52890"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 53 · function

```
dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(const char * oldName,const char * newName,MemoryResource * memRes)
```

AST · строки 53–57

```
53 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
56 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52891"></a>

## dnac::RenameAnimatedMapCommand::~RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 59 · prototype

```
dnac::RenameAnimatedMapCommand::~RenameAnimatedMapCommand()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52892"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 60 · prototype

```
dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(RenameAnimatedMapCommand &&)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52893"></a>

## dnac::RenameAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 61 · prototype

```
RenameAnimatedMapCommand & dnac::RenameAnimatedMapCommand::operator =(RenameAnimatedMapCommand &&)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52894"></a>

## dnac::RenameAnimatedMapCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 63 · function

```
void dnac::RenameAnimatedMapCommand::setName(std::uint16_t animatedMapIndex,const char * newName)
```

Передаёт управление pImpl->setName с аргументами animatedMapIndex, newName. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setName(animatedMapIndex, newName)
```

<a id="sym-52895"></a>

## dnac::RenameAnimatedMapCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 67 · function

```
void dnac::RenameAnimatedMapCommand::setName(const char * oldName,const char * newName)
```

Передаёт управление pImpl->setName с аргументами oldName, newName. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52896"></a>

## dnac::RenameAnimatedMapCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameAnimatedMapCommand.cpp, строка 71 · function

```
void dnac::RenameAnimatedMapCommand::run(DNACalibDNAReader * output)
```

AST · строки 71–73

```
72 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52897"></a>

## dnac::RenameBlendShapeCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 22 · function

```
dnac::RenameBlendShapeCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 22–24

```
22 Инициализирует — : Super{memRes_}
23 Пустое тело функции.
```

<a id="sym-52898"></a>

## dnac::RenameBlendShapeCommand::Impl::getNameCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 27 · function

```
std::uint16_t dnac::RenameBlendShapeCommand::Impl::getNameCount(const dna::Reader * input) const
```

Возвращает результат input->getBlendShapeChannelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает input->getBlendShapeChannelCount()
```

<a id="sym-52899"></a>

## dnac::RenameBlendShapeCommand::Impl::getNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 31 · function

```
StringView dnac::RenameBlendShapeCommand::Impl::getNameByIndex(const dna::Reader * input,std::uint16_t index_) const
```

Возвращает результат input->getBlendShapeChannelName с аргументами index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает input->getBlendShapeChannelName(index_)
```

<a id="sym-52900"></a>

## dnac::RenameBlendShapeCommand::Impl::setNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 35 · function

```
void dnac::RenameBlendShapeCommand::Impl::setNameByIndex(dna::Writer * output,std::uint16_t index_,const char * name)
```

Передаёт управление output->setBlendShapeChannelName с аргументами index_, name. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает output->setBlendShapeChannelName(index_, name)
```

<a id="sym-52901"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 43 · function

```
dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(MemoryResource * memRes)
```

AST · строки 43–45

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
44 Пустое тело функции.
```

<a id="sym-52902"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 47 · function

```
dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(std::uint16_t blendShapeIndex,const char * newName,MemoryResource * memRes)
```

AST · строки 47–51

```
47 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
50 Вызывает pImpl->setName(blendShapeIndex, newName)
```

<a id="sym-52903"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 53 · function

```
dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(const char * oldName,const char * newName,MemoryResource * memRes)
```

AST · строки 53–57

```
53 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
56 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52904"></a>

## dnac::RenameBlendShapeCommand::~RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 59 · prototype

```
dnac::RenameBlendShapeCommand::~RenameBlendShapeCommand()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52905"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 60 · prototype

```
dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(RenameBlendShapeCommand &&)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52906"></a>

## dnac::RenameBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 61 · prototype

```
RenameBlendShapeCommand & dnac::RenameBlendShapeCommand::operator =(RenameBlendShapeCommand &&)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52907"></a>

## dnac::RenameBlendShapeCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 63 · function

```
void dnac::RenameBlendShapeCommand::setName(std::uint16_t blendShapeIndex,const char * newName)
```

Передаёт управление pImpl->setName с аргументами blendShapeIndex, newName. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setName(blendShapeIndex, newName)
```

<a id="sym-52908"></a>

## dnac::RenameBlendShapeCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 67 · function

```
void dnac::RenameBlendShapeCommand::setName(const char * oldName,const char * newName)
```

Передаёт управление pImpl->setName с аргументами oldName, newName. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52909"></a>

## dnac::RenameBlendShapeCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameBlendShapeCommand.cpp, строка 71 · function

```
void dnac::RenameBlendShapeCommand::run(DNACalibDNAReader * output)
```

AST · строки 71–73

```
72 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52910"></a>

## dnac::RenameJointCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 22 · function

```
dnac::RenameJointCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 22–24

```
22 Инициализирует — : Super{memRes_}
23 Пустое тело функции.
```

<a id="sym-52911"></a>

## dnac::RenameJointCommand::Impl::getNameCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 27 · function

```
std::uint16_t dnac::RenameJointCommand::Impl::getNameCount(const dna::Reader * input) const
```

Возвращает результат input->getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает input->getJointCount()
```

<a id="sym-52912"></a>

## dnac::RenameJointCommand::Impl::getNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 31 · function

```
StringView dnac::RenameJointCommand::Impl::getNameByIndex(const dna::Reader * input,std::uint16_t index_) const
```

Возвращает результат input->getJointName с аргументами index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает input->getJointName(index_)
```

<a id="sym-52913"></a>

## dnac::RenameJointCommand::Impl::setNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 35 · function

```
void dnac::RenameJointCommand::Impl::setNameByIndex(dna::Writer * output,std::uint16_t index_,const char * name)
```

Передаёт управление output->setJointName с аргументами index_, name. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает output->setJointName(index_, name)
```

<a id="sym-52914"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 43 · function

```
dnac::RenameJointCommand::RenameJointCommand(MemoryResource * memRes)
```

AST · строки 43–45

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
44 Пустое тело функции.
```

<a id="sym-52915"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 47 · function

```
dnac::RenameJointCommand::RenameJointCommand(std::uint16_t jointIndex,const char * newName,MemoryResource * memRes)
```

AST · строки 47–51

```
47 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
50 Вызывает pImpl->setName(jointIndex, newName)
```

<a id="sym-52916"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 53 · function

```
dnac::RenameJointCommand::RenameJointCommand(const char * oldName,const char * newName,MemoryResource * memRes)
```

AST · строки 53–57

```
53 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
56 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52917"></a>

## dnac::RenameJointCommand::~RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 59 · prototype

```
dnac::RenameJointCommand::~RenameJointCommand()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52918"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 60 · prototype

```
dnac::RenameJointCommand::RenameJointCommand(RenameJointCommand &&)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52919"></a>

## dnac::RenameJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 61 · prototype

```
RenameJointCommand & dnac::RenameJointCommand::operator =(RenameJointCommand &&)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52920"></a>

## dnac::RenameJointCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 63 · function

```
void dnac::RenameJointCommand::setName(std::uint16_t jointIndex,const char * newName)
```

Передаёт управление pImpl->setName с аргументами jointIndex, newName. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setName(jointIndex, newName)
```

<a id="sym-52921"></a>

## dnac::RenameJointCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 67 · function

```
void dnac::RenameJointCommand::setName(const char * oldName,const char * newName)
```

Передаёт управление pImpl->setName с аргументами oldName, newName. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52922"></a>

## dnac::RenameJointCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameJointCommand.cpp, строка 71 · function

```
void dnac::RenameJointCommand::run(DNACalibDNAReader * output)
```

AST · строки 71–73

```
72 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52923"></a>

## dnac::RenameMeshCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 22 · function

```
dnac::RenameMeshCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 22–24

```
22 Инициализирует — : Super{memRes_}
23 Пустое тело функции.
```

<a id="sym-52924"></a>

## dnac::RenameMeshCommand::Impl::getNameCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 27 · function

```
std::uint16_t dnac::RenameMeshCommand::Impl::getNameCount(const dna::Reader * input) const
```

Возвращает результат input->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает input->getMeshCount()
```

<a id="sym-52925"></a>

## dnac::RenameMeshCommand::Impl::getNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 31 · function

```
StringView dnac::RenameMeshCommand::Impl::getNameByIndex(const dna::Reader * input,std::uint16_t index_) const
```

Возвращает результат input->getMeshName с аргументами index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает input->getMeshName(index_)
```

<a id="sym-52926"></a>

## dnac::RenameMeshCommand::Impl::setNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 35 · function

```
void dnac::RenameMeshCommand::Impl::setNameByIndex(dna::Writer * output,std::uint16_t index_,const char * name)
```

Передаёт управление output->setMeshName с аргументами index_, name. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает output->setMeshName(index_, name)
```

<a id="sym-52927"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 43 · function

```
dnac::RenameMeshCommand::RenameMeshCommand(MemoryResource * memRes)
```

AST · строки 43–45

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
44 Пустое тело функции.
```

<a id="sym-52928"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 47 · function

```
dnac::RenameMeshCommand::RenameMeshCommand(std::uint16_t meshIndex,const char * newName,MemoryResource * memRes)
```

AST · строки 47–51

```
47 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
50 Вызывает pImpl->setName(meshIndex, newName)
```

<a id="sym-52929"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 53 · function

```
dnac::RenameMeshCommand::RenameMeshCommand(const char * oldName,const char * newName,MemoryResource * memRes)
```

AST · строки 53–57

```
53 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
56 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52930"></a>

## dnac::RenameMeshCommand::~RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 59 · prototype

```
dnac::RenameMeshCommand::~RenameMeshCommand()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52931"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 60 · prototype

```
dnac::RenameMeshCommand::RenameMeshCommand(RenameMeshCommand &&)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52932"></a>

## dnac::RenameMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 61 · prototype

```
RenameMeshCommand & dnac::RenameMeshCommand::operator =(RenameMeshCommand &&)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52933"></a>

## dnac::RenameMeshCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 63 · function

```
void dnac::RenameMeshCommand::setName(std::uint16_t meshIndex,const char * newName)
```

Передаёт управление pImpl->setName с аргументами meshIndex, newName. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает pImpl->setName(meshIndex, newName)
```

<a id="sym-52934"></a>

## dnac::RenameMeshCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 67 · function

```
void dnac::RenameMeshCommand::setName(const char * oldName,const char * newName)
```

Передаёт управление pImpl->setName с аргументами oldName, newName. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает pImpl->setName(oldName, newName)
```

<a id="sym-52935"></a>

## dnac::RenameMeshCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameMeshCommand.cpp, строка 71 · function

```
void dnac::RenameMeshCommand::run(DNACalibDNAReader * output)
```

AST · строки 71–73

```
72 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52936"></a>

## dnac::RenameResourceCommand::RenameResourceCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 26 · function

```
dnac::RenameResourceCommand::RenameResourceCommand(MemoryResource * memRes_)
```

AST · строки 26–32

```
26 Инициализирует — : Super{memRes_}, oldName{memRes_}, newName{memRes_}, index{}, config{Configuration::Unconfigured}
31 Пустое тело функции.
```

<a id="sym-52937"></a>

## dnac::RenameResourceCommand::~RenameResourceCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 34 · prototype

```
dnac::RenameResourceCommand::~RenameResourceCommand()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52938"></a>

## dnac::RenameResourceCommand::RenameResourceCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 36 · prototype

```
dnac::RenameResourceCommand::RenameResourceCommand(const RenameResourceCommand &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52939"></a>

## dnac::RenameResourceCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 37 · prototype

```
RenameResourceCommand & dnac::RenameResourceCommand::operator =(const RenameResourceCommand &)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52940"></a>

## dnac::RenameResourceCommand::RenameResourceCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 39 · prototype

```
dnac::RenameResourceCommand::RenameResourceCommand(RenameResourceCommand &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52941"></a>

## dnac::RenameResourceCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 40 · prototype

```
RenameResourceCommand & dnac::RenameResourceCommand::operator =(RenameResourceCommand &&)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52942"></a>

## dnac::RenameResourceCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 42 · function

```
void dnac::RenameResourceCommand::setName(std::uint16_t index_,const char * newName_)
```

AST · строки 42–46

```
43 Записывает в index значение index_
44 Записывает в newName значение newName_
45 Записывает в config значение Configuration::RenameByIndex
```

<a id="sym-52943"></a>

## dnac::RenameResourceCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 48 · function

```
void dnac::RenameResourceCommand::setName(const char * oldName_,const char * newName_)
```

AST · строки 48–52

```
49 Записывает в oldName значение oldName_
50 Записывает в newName значение newName_
51 Записывает в config значение Configuration::SearchAndRename
```

<a id="sym-52944"></a>

## dnac::RenameResourceCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 54 · function

```
void dnac::RenameResourceCommand::run(DNACalibDNAReaderImpl * output)
```

AST · строки 54–60

```
55 Если (config == Configuration::RenameByIndex)
56   Вызывает rename(output)
57 Иначе
57   Если (config == Configuration::SearchAndRename)
58     Вызывает searchAndRename(output)
```

<a id="sym-52945"></a>

## dnac::RenameResourceCommand::searchAndRename

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 63 · function

```
void dnac::RenameResourceCommand::searchAndRename(DNACalibDNAReaderImpl * output)
```

AST · строки 63–71

```
64 Цикл — for (std::uint16_t i = 0u; i < getNameCount(output); ++i)
65   Объявляет — const auto name = getNameByIndex(output, i);
66   Если (name == oldName)
67     Вызывает setNameByIndex(output, i, newName.c_str())
68     Завершает вызов без значения
```

<a id="sym-52946"></a>

## dnac::RenameResourceCommand::rename

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 73 · function

```
void dnac::RenameResourceCommand::rename(DNACalibDNAReaderImpl * output)
```

AST · строки 73–75

```
74 Вызывает setNameByIndex(output, index, newName.c_str())
```

<a id="sym-52947"></a>

## dnac::RenameResourceCommand::getNameCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 77 · prototype

```
std::uint16_t dnac::RenameResourceCommand::getNameCount(const dna::Reader * input) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52948"></a>

## dnac::RenameResourceCommand::getNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 78 · prototype

```
StringView dnac::RenameResourceCommand::getNameByIndex(const dna::Reader * input,std::uint16_t index_) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52949"></a>

## dnac::RenameResourceCommand::setNameByIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RenameResourceCommand.h, строка 79 · prototype

```
void dnac::RenameResourceCommand::setNameByIndex(dna::Writer * output,std::uint16_t index_,const char * name)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-52950"></a>

## dnac::RotateCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 20 · function

```
dnac::RotateCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 20–24

```
20 Инициализирует — : Super{memRes_}, degrees{}, origin{}
23 Пустое тело функции.
```

<a id="sym-52951"></a>

## dnac::RotateCommand::Impl::setRotation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 26 · function

```
void dnac::RotateCommand::Impl::setRotation(Vector3 degrees_)
```

Выполняет присваивание degrees из degrees_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–28

```
27 Записывает в degrees значение degrees_
```

<a id="sym-52952"></a>

## dnac::RotateCommand::Impl::setOrigin

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 30 · function

```
void dnac::RotateCommand::Impl::setOrigin(Vector3 origin_)
```

Выполняет присваивание origin из origin_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–32

```
31 Записывает в origin значение origin_
```

<a id="sym-52953"></a>

## dnac::RotateCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 34 · function

```
void dnac::RotateCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 34–40

```
35 Если (degrees != Vector3{})
36   Вызывает rotateNeutralJoints(output)
37   Вызывает rotateVertexPositions(output)
38   Вызывает rotateBlendShapeTargetDeltas(output)
```

<a id="sym-52954"></a>

## dnac::RotateCommand::Impl::getRotationTransformationMatrix

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 43 · function

```
tdm::mat4<float> dnac::RotateCommand::Impl::getRotationTransformationMatrix(tdm::rot_seq rotationSequence,const tdm::rot_sign & rotationSigns) const
```

AST · строки 43–52

```
44 Объявляет — const auto inverseTranslationMatrix = tdm::translate(tdm::fvec3{-origin.x, -origin.y, -origin.z});
45 Объявляет — const auto rotationMatrix = tdm::rotate(tdm::frad{tdm::fdeg{degrees.x}}, tdm::frad{tdm::fdeg{degrees.y}}, tdm::frad{tdm::fdeg{degrees.z}}, rotationSequence, rotationSigns);
50 Объявляет — const auto translationMatrix = tdm::translate(tdm::fvec3{origin.x, origin.y, origin.z});
51 Возвращает inverseTranslationMatrix * rotationMatrix * translationMatrix
```

<a id="sym-52955"></a>

## dnac::RotateCommand::Impl::rotateNeutralJoints

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 54 · function

```
void dnac::RotateCommand::Impl::rotateNeutralJoints(DNACalibDNAReaderImpl * output)
```

AST · строки 54–88

```
55 Объявляет — const auto rotationUnit = output->getRotationUnit();
56 Объявляет — const auto rotationSequence = output->getRotationSequence();
57 Объявляет — const auto rotationSigns = output->getRotationSign();
58 Объявляет — const auto rotationMatrix = getRotationTransformationMatrix(rotationSequence, rotationSigns);
59 Цикл — for (std::uint16_t jointIndex = 0u; jointIndex < output->getJointCount(); ++jointIndex)
60   Объявляет — const auto parentIndex = output->getJointParentIndex(jointIndex);
62   Если (jointIndex == parentIndex)
63     Объявляет — const auto jointNeutralRotation = output->getNeutralJointRotation(jointIndex);
64     Объявляет — const auto jointNeutralTranslation = output->getNeutralJointTranslation(jointIndex);
65     Объявляет — const auto angle2rad = [rotationUnit](float a) { return (rotationUnit == RotationUnit::degrees) ? tdm::frad(tdm::fdeg(a)) : tdm::frad(a); };
68     Объявляет — const auto rad2angle = [rotationUnit](tdm::frad r) { return (rotationUnit == dna::RotationUnit::degrees) ? tdm::fdeg(r).value : r.value; };
72     Объявляет — const auto jointRotationMatrix = tdm::rotate(angle2rad(jointNeutralRotation.x), angle2rad(jointNeutralRotation.y), angle2rad(jointNeutralRotation.z), rotationSequence, rotationSigns);
77     Объявляет — const auto jointTranslationMatrix = tdm::translate(fvec3{jointNeutralTranslation.x, jointNeutralTranslation.y, jointNeutralTranslation.z});
80     Объявляет — const auto transformMatrix = jointRotationMatrix * jointTranslationMatrix * rotationMatrix;
81     Объявляет — const auto t = extractTranslationVector(transformMatrix);
82     Объявляет — const auto r = extractRotationVector(transformMatrix);
84     Вызывает output->setNeutralJointRotation(jointIndex, Vector3{rad2angle(r[0]), rad2angle(r[1]), rad2angle(r[2])})
85     Вызывает output->setNeutralJointTranslation(jointIndex, Vector3{t[0], t[1], t[2]})
```

<a id="sym-52956"></a>

## dnac::RotateCommand::Impl::rotateNeutralJoints::__anonb840593d0102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 65 · function

```
dnac::RotateCommand::Impl::rotateNeutralJoints::__anonb840593d0102(float a)
```

Лямбда AST · строки 65–67

```
65 Захват лямбды — [rotationUnit]
66 Возвращает (rotationUnit == RotationUnit::degrees) ? tdm::frad(tdm::fdeg(a)) : tdm::frad(a)
```

<a id="sym-52957"></a>

## dnac::RotateCommand::Impl::rotateNeutralJoints::__anonb840593d0202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 68 · function

```
dnac::RotateCommand::Impl::rotateNeutralJoints::__anonb840593d0202(tdm::frad r)
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — [rotationUnit]
69 Возвращает (rotationUnit == dna::RotationUnit::degrees) ? tdm::fdeg(r).value : r.value
```

<a id="sym-52958"></a>

## dnac::RotateCommand::Impl::rotateVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 90 · function

```
void dnac::RotateCommand::Impl::rotateVertexPositions(DNACalibDNAReaderImpl * output)
```

AST · строки 90–109

```
91 Объявляет — const auto rotationSequence = output->getRotationSequence();
92 Объявляет — const auto rotationSigns = output->getRotationSign();
93 Объявляет — const auto rotationMatrix = getRotationTransformationMatrix(rotationSequence, rotationSigns);
94 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < output->getMeshCount(); ++meshIndex)
95   Объявляет — const auto xs = output->getVertexPositionXs(meshIndex);
96   Объявляет — const auto ys = output->getVertexPositionYs(meshIndex);
97   Объявляет — const auto zs = output->getVertexPositionZs(meshIndex);
98   Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()))
99   Объявляет — RawVector3Vector mesh{xs, ys, zs, output->getMemoryResource()};
100   Цикл — for (std::size_t i = 0ul; i < mesh.size(); ++i)
101     Объявляет — const tdm::fvec4 vertex{mesh.xs[i], mesh.ys[i], mesh.zs[i], 1.0f};
102     Объявляет — const tdm::fvec4 rotatedVertex = vertex * rotationMatrix;
103     Записывает в mesh.xs[i] значение rotatedVertex[0]
104     Записывает в mesh.ys[i] значение rotatedVertex[1]
105     Записывает в mesh.zs[i] значение rotatedVertex[2]
107   Вызывает output->setVertexPositions(meshIndex, std::move(mesh))
```

<a id="sym-52959"></a>

## dnac::RotateCommand::Impl::rotateBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 111 · function

```
void dnac::RotateCommand::Impl::rotateBlendShapeTargetDeltas(DNACalibDNAReaderImpl * output)
```

AST · строки 111–133

```
112 Объявляет — const auto rotationSequence = output->getRotationSequence();
113 Объявляет — const auto rotationSigns = output->getRotationSign();
114 Объявляет — const auto rotationMatrix = getRotationTransformationMatrix(rotationSequence, rotationSigns);
115 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < output->getMeshCount(); ++meshIndex)
116   Цикл — for (std::uint16_t blendShapeTargetIndex = 0u; blendShapeTargetIndex < output->getBlendShapeTargetCount(meshIndex); ++blendShapeTargetIndex)
118     Объявляет — const auto xs = output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex);
119     Объявляет — const auto ys = output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex);
120     Объявляет — const auto zs = output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex);
121     Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()))
122     Объявляет — RawVector3Vector deltas{xs, ys, zs, output->getMemoryResource()};
123     Цикл — for (std::size_t i = 0ul; i < deltas.size(); ++i)
124       Объявляет — const tdm::fvec4 delta{deltas.xs[i], deltas.ys[i], deltas.zs[i], 1.0f};
125       Объявляет — const tdm::fvec4 rotatedDelta = delta * rotationMatrix;
126       Записывает в deltas.xs[i] значение rotatedDelta[0]
127       Записывает в deltas.ys[i] значение rotatedDelta[1]
128       Записывает в deltas.zs[i] значение rotatedDelta[2]
130     Вызывает output->setBlendShapeTargetDeltas(meshIndex, blendShapeTargetIndex, std::move(deltas))
```

<a id="sym-52960"></a>

## dnac::RotateCommand::RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 140 · function

```
dnac::RotateCommand::RotateCommand(MemoryResource * memRes)
```

AST · строки 140–142

```
140 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
141 Пустое тело функции.
```

<a id="sym-52961"></a>

## dnac::RotateCommand::RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 144 · function

```
dnac::RotateCommand::RotateCommand(Vector3 degrees,Vector3 origin,MemoryResource * memRes)
```

AST · строки 144–149

```
144 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
147 Вызывает pImpl->setRotation(degrees)
148 Вызывает pImpl->setOrigin(origin)
```

<a id="sym-52962"></a>

## dnac::RotateCommand::~RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 151 · prototype

```
dnac::RotateCommand::~RotateCommand()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52963"></a>

## dnac::RotateCommand::RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 152 · prototype

```
dnac::RotateCommand::RotateCommand(RotateCommand &&)
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52964"></a>

## dnac::RotateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 153 · prototype

```
RotateCommand & dnac::RotateCommand::operator =(RotateCommand &&)
```

Явное объявление · строки 153–153

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52965"></a>

## dnac::RotateCommand::setRotation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 155 · function

```
void dnac::RotateCommand::setRotation(Vector3 degrees)
```

Передаёт управление pImpl->setRotation с аргументами degrees. Сам вызов записан как отдельная инструкция.

AST · строки 155–157

```
156 Вызывает pImpl->setRotation(degrees)
```

<a id="sym-52966"></a>

## dnac::RotateCommand::setOrigin

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 159 · function

```
void dnac::RotateCommand::setOrigin(Vector3 origin)
```

Передаёт управление pImpl->setOrigin с аргументами origin. Сам вызов записан как отдельная инструкция.

AST · строки 159–161

```
160 Вызывает pImpl->setOrigin(origin)
```

<a id="sym-52967"></a>

## dnac::RotateCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/RotateCommand.cpp, строка 163 · function

```
void dnac::RotateCommand::run(DNACalibDNAReader * output)
```

AST · строки 163–165

```
164 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52968"></a>

## dnac::ScaleCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 19 · function

```
dnac::ScaleCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 19–23

```
19 Инициализирует — : Super{memRes_}, origin{}, scale{1.0f}
22 Пустое тело функции.
```

<a id="sym-52969"></a>

## dnac::ScaleCommand::Impl::setScale

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 25 · function

```
void dnac::ScaleCommand::Impl::setScale(float scale_)
```

Выполняет присваивание scale из scale_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–27

```
26 Записывает в scale значение scale_
```

<a id="sym-52970"></a>

## dnac::ScaleCommand::Impl::setOrigin

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 29 · function

```
void dnac::ScaleCommand::Impl::setOrigin(Vector3 origin_)
```

Выполняет присваивание origin из origin_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–31

```
30 Записывает в origin значение origin_
```

<a id="sym-52971"></a>

## dnac::ScaleCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 33 · function

```
void dnac::ScaleCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 33–39

```
34 Если (scale != 1.0f)
35   Вызывает scaleNeutralJoints(output)
36   Вызывает scaleJointBehavior(output)
37   Вызывает scaleGeometry(output)
```

<a id="sym-52972"></a>

## dnac::ScaleCommand::Impl::scaleNeutralJoints

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 42 · function

```
void dnac::ScaleCommand::Impl::scaleNeutralJoints(DNACalibDNAReaderImpl * output)
```

AST · строки 42–69

```
43 Объявляет — const auto xs = output->getNeutralJointTranslationXs();
44 Объявляет — const auto ys = output->getNeutralJointTranslationYs();
45 Объявляет — const auto zs = output->getNeutralJointTranslationZs();
46 Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()))
47 Объявляет — RawVector3Vector translations{xs, ys, zs, output->getMemoryResource()};
48 Цикл — for (std::uint16_t i = 0ul; i < translations.size(); ++i)
49   Объявляет — const bool isRootJoint = (output->getJointParentIndex(i) == i);
50   Если (isRootJoint)
51     Обновляет translations.xs[i] операцией -= с origin.x
52     Обновляет translations.ys[i] операцией -= с origin.y
53     Обновляет translations.zs[i] операцией -= с origin.z
55     Обновляет translations.xs[i] операцией *= с scale
56     Обновляет translations.ys[i] операцией *= с scale
57     Обновляет translations.zs[i] операцией *= с scale
59     Обновляет translations.xs[i] операцией += с origin.x
60     Обновляет translations.ys[i] операцией += с origin.y
61     Обновляет translations.zs[i] операцией += с origin.z
62   Иначе
63     Обновляет translations.xs[i] операцией *= с scale
64     Обновляет translations.ys[i] операцией *= с scale
65     Обновляет translations.zs[i] операцией *= с scale
68 Вызывает output->setNeutralJointTranslations(std::move(translations))
```

<a id="sym-52973"></a>

## dnac::ScaleCommand::Impl::scaleJointBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 71 · function

```
void dnac::ScaleCommand::Impl::scaleJointBehavior(DNACalibDNAReaderImpl * output)
```

AST · строки 71–92

```
72 Объявляет — constexpr std::uint16_t jointAttributeCount = 9u;
73 Объявляет — constexpr std::uint16_t rotationOffset = 3u;
75 Цикл — for (std::uint16_t jointGroupIndex = 0u; jointGroupIndex < output->getJointGroupCount(); ++jointGroupIndex)
76   Объявляет — const auto values = output->getJointGroupValues(jointGroupIndex);
77   Объявляет — const auto outputIndices = output->getJointGroupOutputIndices(jointGroupIndex);
78   Объявляет — const auto inputIndices = output->getJointGroupInputIndices(jointGroupIndex);
79   Объявляет — const auto columnCount = inputIndices.size();
80   Объявляет — AlignedDynArray<float> newValues{values.begin(), values.end(), output->getMemoryResource()};
81   Цикл — for (std::size_t row = 0ul; row < outputIndices.size(); ++row)
83     Объявляет — const auto relAttributeIndex = (outputIndices[row] % jointAttributeCount);
84     Если (relAttributeIndex < rotationOffset)
85       Цикл — for (std::size_t column = 0ul; column < columnCount; ++column)
86         Обновляет newValues[row * columnCount + column] операцией *= с scale
90   Вызывает output->setJointGroupValues(jointGroupIndex, std::move(newValues))
```

<a id="sym-52974"></a>

## dnac::ScaleCommand::Impl::scaleGeometry

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 94 · function

```
void dnac::ScaleCommand::Impl::scaleGeometry(DNACalibDNAReaderImpl * output)
```

AST · строки 94–99

```
95 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < output->getMeshCount(); ++meshIndex)
96   Вызывает scaleVertexPositions(output, meshIndex)
97   Вызывает scaleBlendShapeTargetDeltas(output, meshIndex)
```

<a id="sym-52975"></a>

## dnac::ScaleCommand::Impl::scaleVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 101 · function

```
void dnac::ScaleCommand::Impl::scaleVertexPositions(DNACalibDNAReaderImpl * output,std::uint16_t meshIndex)
```

AST · строки 101–121

```
102 Объявляет — const auto xs = output->getVertexPositionXs(meshIndex);
103 Объявляет — const auto ys = output->getVertexPositionYs(meshIndex);
104 Объявляет — const auto zs = output->getVertexPositionZs(meshIndex);
105 Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()))
106 Объявляет — RawVector3Vector vertices{xs, ys, zs, output->getMemoryResource()};
107 Цикл — for (std::uint32_t i = 0u; i < vertices.size(); ++i)
108   Обновляет vertices.xs[i] операцией -= с origin.x
109   Обновляет vertices.ys[i] операцией -= с origin.y
110   Обновляет vertices.zs[i] операцией -= с origin.z
112   Обновляет vertices.xs[i] операцией *= с scale
113   Обновляет vertices.ys[i] операцией *= с scale
114   Обновляет vertices.zs[i] операцией *= с scale
116   Обновляет vertices.xs[i] операцией += с origin.x
117   Обновляет vertices.ys[i] операцией += с origin.y
118   Обновляет vertices.zs[i] операцией += с origin.z
120 Вызывает output->setVertexPositions(meshIndex, std::move(vertices))
```

<a id="sym-52976"></a>

## dnac::ScaleCommand::Impl::scaleBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 123 · function

```
void dnac::ScaleCommand::Impl::scaleBlendShapeTargetDeltas(DNACalibDNAReaderImpl * output,std::uint16_t meshIndex)
```

AST · строки 123–138

```
124 Цикл — for (std::uint16_t blendShapeTargetIndex = 0u; blendShapeTargetIndex < output->getBlendShapeTargetCount(meshIndex); ++blendShapeTargetIndex)
126   Объявляет — const auto xs = output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex);
127   Объявляет — const auto ys = output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex);
128   Объявляет — const auto zs = output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex);
129   Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()))
130   Объявляет — RawVector3Vector deltas{xs, ys, zs, output->getMemoryResource()};
131   Цикл — for (std::uint32_t i = 0u; i < deltas.size(); ++i)
132     Обновляет deltas.xs[i] операцией *= с scale
133     Обновляет deltas.ys[i] операцией *= с scale
134     Обновляет deltas.zs[i] операцией *= с scale
136   Вызывает output->setBlendShapeTargetDeltas(meshIndex, blendShapeTargetIndex, std::move(deltas))
```

<a id="sym-52977"></a>

## dnac::ScaleCommand::ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 145 · function

```
dnac::ScaleCommand::ScaleCommand(MemoryResource * memRes)
```

AST · строки 145–147

```
145 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
146 Пустое тело функции.
```

<a id="sym-52978"></a>

## dnac::ScaleCommand::ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 149 · function

```
dnac::ScaleCommand::ScaleCommand(float scale,Vector3 origin,MemoryResource * memRes)
```

AST · строки 149–154

```
149 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
152 Вызывает pImpl->setScale(scale)
153 Вызывает pImpl->setOrigin(origin)
```

<a id="sym-52979"></a>

## dnac::ScaleCommand::~ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 156 · prototype

```
dnac::ScaleCommand::~ScaleCommand()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52980"></a>

## dnac::ScaleCommand::ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 157 · prototype

```
dnac::ScaleCommand::ScaleCommand(ScaleCommand &&)
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-52981"></a>

## dnac::ScaleCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 158 · prototype

```
ScaleCommand & dnac::ScaleCommand::operator =(ScaleCommand &&)
```

Явное объявление · строки 158–158

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-52982"></a>

## dnac::ScaleCommand::setScale

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 160 · function

```
void dnac::ScaleCommand::setScale(float scale)
```

Передаёт управление pImpl->setScale с аргументами scale. Сам вызов записан как отдельная инструкция.

AST · строки 160–162

```
161 Вызывает pImpl->setScale(scale)
```

<a id="sym-52983"></a>

## dnac::ScaleCommand::setOrigin

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 164 · function

```
void dnac::ScaleCommand::setOrigin(Vector3 origin)
```

Передаёт управление pImpl->setOrigin с аргументами origin. Сам вызов записан как отдельная инструкция.

AST · строки 164–166

```
165 Вызывает pImpl->setOrigin(origin)
```

<a id="sym-52984"></a>

## dnac::ScaleCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/ScaleCommand.cpp, строка 168 · function

```
void dnac::ScaleCommand::run(DNACalibDNAReader * output)
```

AST · строки 168–170

```
169 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-52985"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 23 · function

```
dnac::SetBlendShapeTargetDeltasCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 23–31

```
23 Инициализирует — : Super{memRes_}, deltas{memRes_}, vertexIndices{memRes_}, masks{memRes_}, operation{VectorOperation::Interpolate}, meshIndex{}, blendShapeTargetIndex{}
30 Пустое тело функции.
```

<a id="sym-52986"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 33 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::setMeshIndex(std::uint16_t meshIndex_)
```

Выполняет присваивание meshIndex из meshIndex_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–35

```
34 Записывает в meshIndex значение meshIndex_
```

<a id="sym-52987"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::setBlendShapeTargetIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 37 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::setBlendShapeTargetIndex(std::uint16_t blendShapeTargetIndex_)
```

Выполняет присваивание blendShapeTargetIndex из blendShapeTargetIndex_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–39

```
38 Записывает в blendShapeTargetIndex значение blendShapeTargetIndex_
```

<a id="sym-52988"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::setDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 41 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::setDeltas(ConstArrayView<Vector3> deltas_)
```

AST · строки 41–43

```
42 Вызывает deltas.assign(deltas_.begin(), deltas_.end())
```

<a id="sym-52989"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::setDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 45 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::setDeltas(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 45–49

```
46 Вызывает deltas.xs.assign(xs.begin(), xs.end())
47 Вызывает deltas.ys.assign(ys.begin(), ys.end())
48 Вызывает deltas.zs.assign(zs.begin(), zs.end())
```

<a id="sym-52990"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::setVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 51 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::setVertexIndices(ConstArrayView<std::uint32_t> vertexIndices_)
```

AST · строки 51–53

```
52 Вызывает vertexIndices.assign(vertexIndices_.begin(), vertexIndices_.end())
```

<a id="sym-52991"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::setMasks

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 55 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::setMasks(ConstArrayView<float> masks_)
```

AST · строки 55–57

```
56 Вызывает masks.assign(masks_.begin(), masks_.end())
```

<a id="sym-52992"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::setOperation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 59 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::setOperation(VectorOperation operation_)
```

Выполняет присваивание operation из operation_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–61

```
60 Записывает в operation значение operation_
```

<a id="sym-52993"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 63 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 63–68

```
64 Вызывает status.reset()
65 Объявляет — auto getWeight = WeightGetterFactory::create(masks);
66 Объявляет — auto op = OperationFactory::create(operation);
67 Вызывает computeBlendShapeTargetDeltas(op, getWeight, output)
```

<a id="sym-52994"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::densify

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 71 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::densify(RawVector3Vector & bsDeltas,Vector<std::uint32_t> & bsVertexIndices,std::uint32_t vertexCount)
```

AST · строки 71–86

```
72 Объявляет — const auto deltaCount = static_cast<std::uint32_t>(bsDeltas.size());
73 Вызывает bsDeltas.resize(vertexCount)
74 Вызывает bsVertexIndices.resize(vertexCount)
75 Цикл — for (std::uint32_t j = deltaCount; j > 0; --j)
76   Объявляет — const auto i = j - 1;
77   Объявляет — const auto srcDelta = Vector3{bsDeltas.xs[i], bsDeltas.ys[i], bsDeltas.zs[i]};
78   Записывает в bsDeltas.xs[i] значение {}
79   Записывает в bsDeltas.ys[i] значение {}
80   Записывает в bsDeltas.zs[i] значение {}
81   Записывает в bsDeltas.xs[bsVertexIndices[i]] значение srcDelta.x
82   Записывает в bsDeltas.ys[bsVertexIndices[i]] значение srcDelta.y
83   Записывает в bsDeltas.zs[bsVertexIndices[i]] значение srcDelta.z
85 Вызывает std::iota(bsVertexIndices.begin(), bsVertexIndices.end(), 0u)
```

<a id="sym-52995"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::sparsify

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 88 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::sparsify(RawVector3Vector & bsDeltas,Vector<std::uint32_t> & bsVertexIndices,float threshold)
```

AST · строки 88–104

```
89 Объявляет — const float threshold2 = threshold * threshold;
90 Объявляет — std::uint32_t di = 0u;
91 Цикл — for (std::uint32_t si = 0u; si < bsVertexIndices.size(); si++)
92   Объявляет — const auto sourceDelta = tdm::fvec3{bsDeltas.xs[si], bsDeltas.ys[si], bsDeltas.zs[si]};
93   Объявляет — const float magnitude2 = tdm::dot(sourceDelta, sourceDelta);
94   Если (magnitude2 > threshold2)
95     Записывает в bsVertexIndices[di] значение bsVertexIndices[si]
96     Записывает в bsDeltas.xs[di] значение sourceDelta[0]
97     Записывает в bsDeltas.ys[di] значение sourceDelta[1]
98     Записывает в bsDeltas.zs[di] значение sourceDelta[2]
99     Операция — ++di
102 Вызывает bsDeltas.resize(di)
103 Вызывает bsVertexIndices.resize(di)
```

<a id="sym-52996"></a>

## dnac::SetBlendShapeTargetDeltasCommand::Impl::computeBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 107 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::Impl::computeBlendShapeTargetDeltas(FOperation op,FWeightGetter getWeight,DNACalibDNAReaderImpl * output)
```

AST · строки 107–182

```
108 Объявляет — const auto xs = output->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex);
109 Объявляет — const auto ys = output->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex);
110 Объявляет — const auto zs = output->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex);
111 Объявляет — const auto vtxIndices = output->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex);
112 Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()) && (xs.size() == vtxIndices.size()))
113 Объявляет — RawVector3Vector bsDeltas{xs, ys, zs, output->getMemoryResource()};
114 Объявляет — Vector<std::uint32_t> bsVertexIndices{output->getMemoryResource()};
115 Вызывает bsVertexIndices.assign(vtxIndices.begin(), vtxIndices.end())
119 Если (vertexIndices.empty())
120   Если (deltas.size() != bsVertexIndices.size())
121     Объявляет — const auto message = formatString(output->getMemoryResource(), "No vertex indices set. Current vertex indices in DNA will not be used, as " "their number (%hu) differs from the number of set deltas (%hu).", bsVertexIndices.size(), deltas.size());
126     Вызывает status.set(NoVertexIndicesSetError, message.c_str())
127     Завершает вызов без значения
129   Вызывает vertexIndices.assign(bsVertexIndices.begin(), bsVertexIndices.end())
132 Объявляет — const auto vertexCount = output->getVertexPositionCount(meshIndex);
133 Перебор — for (const auto vi : vertexIndices)
134   Если (vi >= vertexCount)
135     Объявляет — const auto message = formatString(output->getMemoryResource(), "Vertex index (%hu) is out of bounds. Vertex count is (%hu).", vi, vertexCount);
139     Вызывает status.set(VertexIndicesOutOfBoundsError, message.c_str())
140     Завершает вызов без значения
145 Вызывает densify(bsDeltas, bsVertexIndices, vertexCount)
147 Если (deltas.size() != vertexIndices.size())
148   Объявляет — const auto message = formatString(output->getMemoryResource(), "Number of set deltas (%hu) differs from number of set vertex indices (%hu).", deltas.size(), vertexIndices.size());
152   Вызывает status.set(DeltasVertexIndicesCountMismatch, message.c_str())
153   Завершает вызов без значения
155 Если (!masks.empty() && (deltas.size() != masks.size()))
156   Объявляет — const auto message = formatString(output->getMemoryResource(), "Number of set deltas (%hu) differs from number of set masks (%hu).", deltas.size(), masks.size());
160   Вызывает status.set(DeltasMasksCountMismatch, message.c_str())
161   Завершает вызов без значения
165 Вызывает assert(bsDeltas.size() == vertexCount)
166 Цикл — for (std::uint32_t i = 0u; i < vertexIndices.size(); ++i)
167   Объявляет — const auto index = vertexIndices[i];
168   Объявляет — const float weight = getWeight(masks.data(), i);
169   Записывает в bsDeltas.xs[index] значение op(bsDeltas.xs[index], deltas.xs[i], weight)
170   Записывает в bsDeltas.ys[index] значение op(bsDeltas.ys[index], deltas.ys[i], weight)
171   Записывает в bsDeltas.zs[index] значение op(bsDeltas.zs[index], deltas.zs[i], weight)
175 Вызывает sparsify(bsDeltas, bsVertexIndices, 0.0f)
178 Вызывает output->setBlendShapeTargetDeltas(meshIndex, blendShapeTargetIndex, std::move(bsDeltas))
179 Вызывает output->setBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex, ConstArrayView<std::uint32_t>{bsVertexIndices})
```

<a id="sym-52997"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 212 · function

```
dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(MemoryResource * memRes)
```

AST · строки 212–214

```
212 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
213 Пустое тело функции.
```

<a id="sym-52998"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 216 · function

```
dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<Vector3> deltas,ConstArrayView<std::uint32_t> vertexIndices,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 216–229

```
221 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
224 Вызывает pImpl->setMeshIndex(meshIndex)
225 Вызывает pImpl->setBlendShapeTargetIndex(blendShapeTargetIndex)
226 Вызывает pImpl->setDeltas(deltas)
227 Вызывает pImpl->setVertexIndices(vertexIndices)
228 Вызывает pImpl->setOperation(operation)
```

<a id="sym-52999"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 231 · function

```
dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,ConstArrayView<std::uint32_t> vertexIndices,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 231–246

```
238 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
241 Вызывает pImpl->setMeshIndex(meshIndex)
242 Вызывает pImpl->setBlendShapeTargetIndex(blendShapeTargetIndex)
243 Вызывает pImpl->setDeltas(xs, ys, zs)
244 Вызывает pImpl->setVertexIndices(vertexIndices)
245 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53000"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 248 · function

```
dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<Vector3> deltas,ConstArrayView<std::uint32_t> vertexIndices,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 248–263

```
254 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
257 Вызывает pImpl->setMeshIndex(meshIndex)
258 Вызывает pImpl->setBlendShapeTargetIndex(blendShapeTargetIndex)
259 Вызывает pImpl->setDeltas(deltas)
260 Вызывает pImpl->setVertexIndices(vertexIndices)
261 Вызывает pImpl->setMasks(masks)
262 Вызывает pImpl->setOperation(operation)
```

