# Записи 1313001–1314000

[По модулям](README.md) · [Предыдущий том](symbols-1313.md) · [Следующий том](symbols-1315.md)

<a id="sym-1313001"></a>

## FAnimTrack::GetTrackAdditiveType

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 372 · function

```
int32 FAnimTrack::GetTrackAdditiveType() const
```

AST · строки 372–389

```
380 Если ( AnimSegments.Num() > 0 )
382   Объявляет — const FAnimSegment& AnimSegment = AnimSegments[0];
383   Если (const UAnimSequenceBase* AnimReference = AnimSegment.GetAnimReference())
385     Возвращает AnimReference->GetAdditiveAnimType()
388 Возвращает -1
```

<a id="sym-1313002"></a>

## FAnimTrack::ValidateSegmentTimes

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 391 · function

```
void FAnimTrack::ValidateSegmentTimes()
```

AST · строки 391–412

```
394 Если (AnimSegments.Num() > 0)
396   Записывает в AnimSegments[0].StartPos значение 0.0f
397   Цикл — for(int32 SegmentIndex = 0; SegmentIndex < AnimSegments.Num(); SegmentIndex++)
399     Объявляет — FAnimSegment& AnimSegment = AnimSegments[SegmentIndex];
400     Если (SegmentIndex > 0)
402       Записывает в AnimSegment.StartPos значение AnimSegments[SegmentIndex - 1].StartPos + AnimSegments[SegmentIndex - 1].GetLength()
405     Объявляет — const UAnimSequenceBase* AnimReference = AnimSegment.GetAnimReference();
406     Если (AnimReference && AnimSegment.AnimEndTime > AnimReference->GetPlayLength())
408       Записывает в AnimSegment.AnimEndTime значение AnimReference->GetPlayLength()
```

<a id="sym-1313003"></a>

## FAnimTrack::GetSegmentAtTime

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 414 · function

```
FAnimSegment * FAnimTrack::GetSegmentAtTime(float InTime)
```

AST · строки 414–418

```
416 Объявляет — const int32 SegmentIndex = GetSegmentIndexAtTime(InTime);
417 Возвращает (SegmentIndex != INDEX_NONE) ? &(AnimSegments[SegmentIndex]) : nullptr
```

<a id="sym-1313004"></a>

## FAnimTrack::GetSegmentAtTime

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 420 · function

```
const FAnimSegment * FAnimTrack::GetSegmentAtTime(float InTime) const
```

AST · строки 420–424

```
422 Объявляет — const int32 SegmentIndex = GetSegmentIndexAtTime(InTime);
423 Возвращает (SegmentIndex != INDEX_NONE) ? &(AnimSegments[SegmentIndex]) : nullptr
```

<a id="sym-1313005"></a>

## FAnimTrack::GetSegmentIndexAtTime

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 426 · function

```
int32 FAnimTrack::GetSegmentIndexAtTime(float InTime) const
```

AST · строки 426–442

```
433 Цикл — for(int32 Idx = AnimSegments.Num()-1; Idx >= 0; Idx--)
435   Объявляет — const FAnimSegment& Segment = AnimSegments[Idx];
436   Если (Segment.IsInRange(InTime))
438     Возвращает Idx
441 Возвращает INDEX_NONE
```

<a id="sym-1313006"></a>

## FAnimTrack::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 445 · function

```
bool FAnimTrack::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive) const
```

AST · строки 445–457

```
447 Перебор — for (const FAnimSegment& AnimSegment : AnimSegments)
449   Объявляет — UAnimSequenceBase* AnimSeqBase = AnimSegment.GetAnimReference();
450   Если ( AnimSegment.bValid && AnimSeqBase )
452     Вызывает AnimSeqBase->HandleAnimReferenceCollection(AnimationAssets, bRecursive)
456 Возвращает (AnimationAssets.Num() > 0 )
```

<a id="sym-1313007"></a>

## FAnimTrack::ReplaceReferredAnimations

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 459 · function

```
void FAnimTrack::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 459–480

```
461 Объявляет — TArray<FAnimSegment> NewAnimSegments;
462 Перебор — for (FAnimSegment& AnimSegment : AnimSegments)
464   Если (AnimSegment.IsValid())
466     Если (UAnimSequenceBase* SequenceBase = AnimSegment.GetAnimReference())
468       Если (UAnimationAsset* const* ReplacementAsset = ReplacementMap.Find(SequenceBase))
470         Вызывает AnimSegment.SetAnimReference(Cast<UAnimSequenceBase>(*ReplacementAsset))
471         Вызывает NewAnimSegments.Add(AnimSegment)
474       Вызывает SequenceBase->ReplaceReferredAnimations(ReplacementMap)
479 Записывает в AnimSegments значение NewAnimSegments
```

<a id="sym-1313008"></a>

## FAnimTrack::CollapseAnimSegments

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 482 · function

```
void FAnimTrack::CollapseAnimSegments()
```

AST · строки 482–514

```
484 Если (AnimSegments.Num() > 0)
487   Операция — struct FSortFloatInt { bool operator()( const TKeyValuePair<float, int32> &A, const TKeyValuePair<float, int32>&B ) const { return A.Key < B.Key; } }
496   Объявляет — TArray<TKeyValuePair<float, int32>> m;
497   Цикл — for( int32 SegmentInd=0; SegmentInd < AnimSegments.Num(); ++SegmentInd )
499     Вызывает m.Add(TKeyValuePair<float, int32>(AnimSegments[SegmentInd].StartPos, SegmentInd))
501   Вызывает m.Sort(FSortFloatInt())
504   Объявляет — FAnimSegment* PrevSegment = &AnimSegments[m[0].Value];
505   Записывает в PrevSegment->StartPos значение 0.0f
507   Цикл — for ( int32 SegmentInd=1; SegmentInd < m.Num(); ++SegmentInd )
509     Объявляет — FAnimSegment* CurrSegment = &AnimSegments[m[SegmentInd].Value];
510     Записывает в CurrSegment->StartPos значение PrevSegment->StartPos + PrevSegment->GetLength()
511     Записывает в PrevSegment значение CurrSegment
```

<a id="sym-1313009"></a>

## FAnimTrack::CollapseAnimSegments::FSortFloatInt::operator ()

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 489 · function

```
bool FAnimTrack::CollapseAnimSegments::FSortFloatInt::operator ()(const TKeyValuePair<float,int32> & A,const TKeyValuePair<float,int32> & B) const
```

Результат определяет оператор < для левого операнда A.Key и правого операнда B.Key.

AST · строки 489–492

```
491 Возвращает A.Key < B.Key
```

<a id="sym-1313010"></a>

## FAnimTrack::SortAnimSegments

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 516 · function

```
void FAnimTrack::SortAnimSegments()
```

AST · строки 516–532

```
518 Если (AnimSegments.Num() > 0)
520   Операция — struct FCompareSegments { bool operator()( const FAnimSegment &A, const FAnimSegment&B ) const { return A.StartPos < B.StartPos; } }
528   Вызывает AnimSegments.Sort( FCompareSegments() )
530   Вызывает ValidateSegmentTimes()
```

<a id="sym-1313011"></a>

## FAnimTrack::SortAnimSegments::FCompareSegments::operator ()

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 522 · function

```
bool FAnimTrack::SortAnimSegments::FCompareSegments::operator ()(const FAnimSegment & A,const FAnimSegment & B) const
```

Результат определяет оператор < для левого операнда A.StartPos и правого операнда B.StartPos.

AST · строки 522–525

```
524 Возвращает A.StartPos < B.StartPos
```

<a id="sym-1313012"></a>

## FAnimTrack::GetAnimationPose

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 535 · function

```
void FAnimTrack::GetAnimationPose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

AST · строки 535–564

```
537 Объявляет — bool bExtractedPose = false;
538 Объявляет — const float ClampedTime = FMath::Clamp(ExtractionContext.CurrentTime, 0.f, GetLength());
540 Если (const FAnimSegment* const AnimSegment = GetSegmentAtTime(ClampedTime))
542   Если (AnimSegment->bValid)
545     Объявляет — float PositionInAnim = 0.f;
546     Если (const UAnimSequenceBase* const AnimRef = AnimSegment->GetAnimationData(ClampedTime, PositionInAnim))
548       Объявляет — FAnimExtractContext SequenceExtractionContext(ExtractionContext);
549       Записывает в SequenceExtractionContext.CurrentTime значение static_cast<double>(PositionInAnim)
550       Вызывает SequenceExtractionContext.DeltaTimeRecord.SetPrevious( SequenceExtractionContext.CurrentTime - SequenceExtractionContext.DeltaTimeRecord.Delta)
552       Обновляет SequenceExtractionContext.bExtractRootMotion операцией &= с AnimRef->HasRootMotion()
553       Записывает в SequenceExtractionContext.bLooping значение AnimSegment->LoopingCount > 1
554       Вызывает AnimRef->GetAnimationPose(OutAnimationPoseData, SequenceExtractionContext)
555       Записывает в bExtractedPose значение true
560 Если (!bExtractedPose)
562   Вызывает OutAnimationPoseData.GetPose().ResetToRefPose()
```

<a id="sym-1313013"></a>

## FAnimTrack::EnableRootMotionSettingFromMontage

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 566 · function

```
void FAnimTrack::EnableRootMotionSettingFromMontage(bool bInEnableRootMotion,const ERootMotionRootLock::Type InRootMotionRootLock)
```

AST · строки 566–575

```
568 Перебор — for (const FAnimSegment& AnimSegment : AnimSegments)
570   Если (UAnimSequenceBase* AnimReference = AnimSegment.GetAnimReference())
572     Вызывает AnimReference->EnableRootMotionSettingFromMontage(bInEnableRootMotion, InRootMotionRootLock)
```

<a id="sym-1313014"></a>

## FAnimTrack::InvalidateRecursiveAsset

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 579 · function

```
void FAnimTrack::InvalidateRecursiveAsset(class UAnimCompositeBase * CheckAsset)
```

AST · строки 579–605

```
581 Перебор — for (FAnimSegment& AnimSegment : AnimSegments)
583   Объявляет — UAnimSequenceBase* SequenceBase = AnimSegment.GetAnimReference();
584   Объявляет — UAnimCompositeBase* CompositeBase = Cast<UAnimCompositeBase>(SequenceBase);
585   Если (CompositeBase)
588     Объявляет — TArray<UAnimCompositeBase*> CompositeBaseRecurisve;
589     Вызывает CompositeBaseRecurisve.Add(CheckAsset)
591     Если (CompositeBase->ContainRecursive(CompositeBaseRecurisve))
593       Записывает в AnimSegment.bValid значение false
595     Иначе
597       Записывает в AnimSegment.bValid значение IsValidToAdd(CompositeBase)
600   Иначе
602     Записывает в AnimSegment.bValid значение IsValidToAdd(SequenceBase)
```

<a id="sym-1313015"></a>

## FAnimTrack::ContainRecursive

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 609 · function

```
bool FAnimTrack::ContainRecursive(const TArray<UAnimCompositeBase * > & CurrentAccumulatedList)
```

AST · строки 609–624

```
611 Перебор — for (const FAnimSegment& AnimSegment : AnimSegments)
615   Объявляет — TArray<UAnimCompositeBase*> LocalCurrentAccumulatedList = CurrentAccumulatedList;
616   Объявляет — UAnimCompositeBase* CompositeBase = Cast<UAnimCompositeBase>(AnimSegment.GetAnimReference());
617   Если (CompositeBase && CompositeBase->ContainRecursive(LocalCurrentAccumulatedList))
619     Возвращает true
623 Возвращает false
```

<a id="sym-1313016"></a>

## FAnimTrack::GetAnimNotifiesFromTrackPositions

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 626 · function

```
void FAnimTrack::GetAnimNotifiesFromTrackPositions(const float & PreviousTrackPosition,const float & CurrentTrackPosition,FAnimNotifyContext & NotifyContext) const
```

AST · строки 626–635

```
628 Цикл — for (int32 SegmentIndex = 0; SegmentIndex<AnimSegments.Num(); ++SegmentIndex)
630   Если (AnimSegments[SegmentIndex].IsValid())
632     Вызывает AnimSegments[SegmentIndex].GetAnimNotifiesFromTrackPositions(PreviousTrackPosition, CurrentTrackPosition, NotifyContext)
```

<a id="sym-1313017"></a>

## FAnimTrack::IsNotifyAvailable

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 637 · function

```
bool FAnimTrack::IsNotifyAvailable() const
```

AST · строки 637–648

```
639 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < AnimSegments.Num(); ++SegmentIndex)
641   Если (AnimSegments[SegmentIndex].IsNotifyAvailable())
643     Возвращает true
647 Возвращает false
```

<a id="sym-1313018"></a>

## FAnimTrack::GetTotalBytesUsed

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 650 · function

```
int32 FAnimTrack::GetTotalBytesUsed() const
```

Возвращает результат AnimSegments.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает AnimSegments.GetAllocatedSize()
```

<a id="sym-1313019"></a>

## FAnimTrack::IsValidToAdd

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 655 · function

```
bool FAnimTrack::IsValidToAdd(const UAnimSequenceBase * SequenceBase,FText * OutReason) const
```

AST · строки 655–700

```
657 Объявляет — bool bValid = false;
659 Если (SequenceBase)
661   Объявляет — const float PlayLength = SequenceBase->GetPlayLength();
662   Если (PlayLength <= 0.f)
664     Вызывает UE_LOGF(LogAnimation, Warning, "Remove Empty Sequence (%ls)", *SequenceBase->GetFullName())
666     Если (OutReason)
668       Записывает в *OutReason значение FText::FromString(FString::Printf(TEXT("Animation Asset %s has invalid playable length of %f"), *SequenceBase->GetName(), PlayLength))
671     Возвращает false
674   Если (!SequenceBase->CanBeUsedInComposition())
676     Вызывает UE_LOGF(LogAnimation, Warning, "Remove Invalid Sequence (%ls)", *SequenceBase->GetFullName())
677     Если (OutReason)
679       Записывает в *OutReason значение FText::FromString(FString::Printf(TEXT("Animation Asset %s cannot be used in an Animation Composite/Montage"), *SequenceBase->GetName()))
681     Возвращает false
684   Объявляет — const int32 TrackType = GetTrackAdditiveType();
685   Объявляет — const EAdditiveAnimationType AnimAdditiveType = SequenceBase->GetAdditiveAnimType();
686   Если (TrackType != AnimAdditiveType && TrackType != INDEX_NONE)
688     Объявляет — const UEnum* TypeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/Engine.EAdditiveAnimationType"));
689     Если (OutReason)
691       Записывает в *OutReason значение FText::FromString(FString::Printf(TEXT("Animation Asset %s has an additive type %s that does not match the target's %s"), *SequenceBase->GetName(), *TypeEnum->GetNameStringByValue(AnimAdditiveType), *TypeEnum->GetNameStringByValue(TrackType)))
693     Возвращает false
696   Возвращает true
699 Возвращает true
```

<a id="sym-1313020"></a>

## UAnimCompositeBase::UAnimCompositeBase

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 705 · function

```
UAnimCompositeBase::UAnimCompositeBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 705–708

```
706 Инициализирует — : Super(ObjectInitializer)
707 Пустое тело функции.
```

<a id="sym-1313021"></a>

## UAnimCompositeBase::ExtractRootMotionFromTrack

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 710 · function

```
void UAnimCompositeBase::ExtractRootMotionFromTrack(const FAnimTrack & SlotAnimTrack,float StartTrackPosition,float EndTrackPosition,const FAnimExtractContext & Context,FRootMotionMovementParams & RootMotion) const
```

AST · строки 710–733

```
712 Объявляет — TArray<FRootMotionExtractionStep> RootMotionExtractionSteps;
713 Вызывает SlotAnimTrack.GetRootMotionExtractionStepsForTrackRange(RootMotionExtractionSteps, StartTrackPosition, EndTrackPosition)
715 Вызывает UE_LOGF(LogRootMotion, Verbose, "\tUAnimCompositeBase::ExtractRootMotionFromTrack, NumSteps: %d, StartTrackPosition: %.3f, EndTrackPosition: %.3f", RootMotionExtractionSteps.Num(), StartTrackPosition, EndTrackPosition)
720 Цикл — for (int32 StepIndex = 0; StepIndex < RootMotionExtractionSteps.Num(); StepIndex++)
722   Объявляет — const FRootMotionExtractionStep & CurrentStep = RootMotionExtractionSteps[StepIndex];
723   Если (CurrentStep.AnimSequence->bEnableRootMotion)
725     Объявляет — FTransform DeltaTransform = CurrentStep.AnimSequence->ExtractRootMotionFromRange(CurrentStep.StartPosition, CurrentStep.EndPosition, Context);
726     Вызывает RootMotion.Accumulate(DeltaTransform)
728     Вызывает UE_LOGF(LogRootMotion, Log, "\t\tCurrentStep: %d, StartPos: %.3f, EndPos: %.3f, Anim: %ls DeltaTransform Translation: %ls, Rotation: %ls", StepIndex, CurrentStep.StartPosition, CurrentStep.EndPosition, *CurrentStep.AnimSequence->GetName(), *DeltaTransform.GetTranslation().ToCompactString(), *DeltaTransform.GetRotation().Rotator().ToCompactString())
```

<a id="sym-1313022"></a>

## UAnimCompositeBase::GetSamplingFrameRate

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 735 · function

```
FFrameRate UAnimCompositeBase::GetSamplingFrameRate() const
```

AST · строки 735–740

```
738 Объявляет — static const FFrameRate CompositeFrameRate(100000, 1);
739 Возвращает CompositeFrameRate
```

<a id="sym-1313023"></a>

## UAnimCompositeBase::PostLoad

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 742 · function

```
void UAnimCompositeBase::PostLoad()
```

AST · строки 742–751

```
744 Вызывает Super::PostLoad()
746 Ветка препроцессора — #if WITH_EDITOR
747   Вызывает UpdateCommonTargetFrameRate()
750 Вызывает InvalidateRecursiveAsset()
```

<a id="sym-1313024"></a>

## FAnimSegment::SetAnimReference

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 753 · function

```
void FAnimSegment::SetAnimReference(UAnimSequenceBase * InAnimReference,bool bInitialize)
```

AST · строки 753–769

```
755 Записывает в AnimReference значение InAnimReference
757 Ветка препроцессора — #if WITH_EDITOR
758   Вызывает UpdateCachedPlayLength()
761 Если (AnimReference && bInitialize)
763   Записывает в AnimStartTime значение 0.f
764   Записывает в AnimEndTime значение AnimReference->GetPlayLength()
765   Записывает в AnimPlayRate значение 1.f
766   Записывает в LoopingCount значение 1
767   Записывает в StartPos значение 0.f
```

<a id="sym-1313025"></a>

## FAnimSegment::IsPlayLengthOutOfDate

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 772 · function

```
bool FAnimSegment::IsPlayLengthOutOfDate() const
```

AST · строки 772–783

```
774 Если (AnimReference && !FMath::IsNearlyZero(CachedPlayLength))
778   Объявляет — const float PlayableLength = (AnimEndTime - AnimStartTime);
779   Возвращает FMath::IsNearlyEqual(PlayableLength, CachedPlayLength, UE_KINDA_SMALL_NUMBER) && !FMath::IsNearlyEqual(AnimReference->GetPlayLength(), CachedPlayLength, UE_KINDA_SMALL_NUMBER)
782 Возвращает false
```

<a id="sym-1313026"></a>

## FAnimSegment::UpdateCachedPlayLength

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 785 · function

```
void FAnimSegment::UpdateCachedPlayLength()
```

AST · строки 785–793

```
787 Записывает в CachedPlayLength значение 0.f
788 Объявляет — const IAnimationDataModel* DataModel = AnimReference ? AnimReference->GetDataModel() : nullptr;
789 Если (DataModel)
791   Записывает в CachedPlayLength значение DataModel->GetPlayLength()
```

<a id="sym-1313027"></a>

## UAnimCompositeBase::PopulateWithExistingModel

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 795 · function

```
void UAnimCompositeBase::PopulateWithExistingModel(TScriptInterface<IAnimationDataModel> ExistingDataModel)
```

AST · строки 795–799

```
797 Вызывает Super::PopulateWithExistingModel(ExistingDataModel)
798 Вызывает Controller->SetFrameRate(GetSamplingFrameRate())
```

<a id="sym-1313028"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimationCompression)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1313029"></a>

## UAnimCompress::UAnimCompress

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 33 · function

```
UAnimCompress::UAnimCompress(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–38

```
34 Инициализирует — : Super(ObjectInitializer)
36 Записывает в TranslationCompressionFormat значение ACF_None
37 Записывает в RotationCompressionFormat значение ACF_Float96NoW
```

<a id="sym-1313030"></a>

## FCompressionMemorySummary::GatherPostCompressionStats

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 40 · function

```
void FCompressionMemorySummary::GatherPostCompressionStats(const FCompressedAnimSequence & CompressedData,const TArray<FBoneData> & BoneData,const FName AnimFName,double CompressionTime,bool bInPerformedCompression)
```

AST · строки 40–61

```
42 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Если (bEnabled && CompressedData.CompressedDataStructure)
45     Обновляет bPerformedCompression операцией |= с bInPerformedCompression
47     Обновляет TotalAfterCompressed операцией += с CompressedData.CompressedDataStructure->GetApproxCompressedSize()
48     Обновляет TotalCompressionExecutionTime операцией += с CompressionTime
50     Объявляет — const AnimationErrorStats& ErrorStats = CompressedData.CompressedDataStructure->BoneCompressionErrorStats;
52     Обновляет ErrorTotal операцией += с ErrorStats.AverageError
53     Обновляет ErrorCount операцией += с 1.0f
54     Записывает в AverageError значение ErrorTotal / ErrorCount
56     Вызывает WorstBoneError.StoreErrorStat(ErrorStats.MaxError, ErrorStats.MaxError, ErrorStats.MaxErrorTime, ErrorStats.MaxErrorBone, BoneData[ErrorStats.MaxErrorBone].Name, AnimFName)
58     Вызывает WorstAnimationError.StoreErrorStat(ErrorStats.AverageError, ErrorStats.AverageError, AnimFName)
```

<a id="sym-1313031"></a>

## FCompressionMemorySummary::FCompressionMemorySummary

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 64 · function

```
FCompressionMemorySummary::FCompressionMemorySummary(bool bInEnabled)
```

AST · строки 64–77

```
65 Инициализирует — : bEnabled(bInEnabled) , bUsed(false) , bPerformedCompression(false) , TotalRaw(0) , TotalBeforeCompressed(0) , TotalAfterCompressed(0) , NumberOfAnimations(0) , TotalCompressionExecutionTime(0.0) , ErrorTotal(0) , ErrorCount(0) , AverageError(0)
76 Пустое тело функции.
```

<a id="sym-1313032"></a>

## FCompressionMemorySummary::~FCompressionMemorySummary

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 79 · function

```
FCompressionMemorySummary::~FCompressionMemorySummary()
```

AST · строки 79–135

```
81 Если (bEnabled && bUsed)
83   Объявляет — const int32 TotalBeforeSaving = TotalRaw - TotalBeforeCompressed;
84   Объявляет — const int32 TotalAfterSaving = TotalRaw - TotalAfterCompressed;
85   Объявляет — const float OldCompressionRatio = (TotalBeforeCompressed > 0.f) ? (static_cast<float>(TotalRaw) / TotalBeforeCompressed) : 0.f;
86   Объявляет — const float NewCompressionRatio = (TotalAfterCompressed > 0.f) ? (static_cast<float>(TotalRaw) / TotalAfterCompressed) : 0.f;
88   Объявляет — FNumberFormattingOptions Options;
89   Записывает в Options.MinimumIntegralDigits значение 7
90   Записывает в Options.MinimumFractionalDigits значение 2
92   Объявляет — FFormatNamedArguments Args;
93   Вызывает Args.Add(TEXT("TotalRaw"), FText::AsMemory(TotalRaw, &Options))
94   Вызывает Args.Add(TEXT("TotalBeforeCompressed"), FText::AsMemory(TotalBeforeCompressed, &Options))
95   Вызывает Args.Add(TEXT("TotalBeforeSaving"), FText::AsMemory(TotalBeforeSaving, &Options))
96   Вызывает Args.Add(TEXT("NumberOfAnimations"), FText::AsNumber(NumberOfAnimations))
97   Вызывает Args.Add(TEXT("OldCompressionRatio"), OldCompressionRatio)
99   Вызывает Args.Add(TEXT("TotalAfterCompressed"), FText::AsMemory(TotalAfterCompressed, &Options))
100   Вызывает Args.Add(TEXT("TotalAfterSaving"), FText::AsMemory(TotalAfterSaving, &Options))
101   Вызывает Args.Add(TEXT("NewCompressionRatio"), NewCompressionRatio)
102   Вызывает Args.Add(TEXT("TotalTimeSpentCompressingPretty"), FText::FromString(FPlatformTime::PrettyTime(TotalCompressionExecutionTime)))
103   Вызывает Args.Add(TEXT("TotalTimeSpentCompressingRawSeconds"), FText::AsNumber((float)TotalCompressionExecutionTime, &Options))
105   Вызывает Args.Add(TEXT("AverageError"), FText::AsNumber(AverageError, &Options))
106   Если (WorstBoneError.IsValid())
108     Объявляет — const FErrorTrackerWorstBone WorstBone = WorstBoneError.GetMaxErrorItem();
109     Объявляет — const FErrorTrackerWorstAnimation WorstAnimation = WorstAnimationError.GetMaxErrorItem();
110     Вызывает Args.Add(TEXT("WorstBoneError"), WorstBone.ToText())
111     Вызывает Args.Add(TEXT("WorstAnimationError"), WorstAnimation.ToText())
113   Иначе
115     Вызывает Args.Add(TEXT("WorstBoneError"), FText::FromName(NAME_None))
116     Вызывает Args.Add(TEXT("WorstAnimationError"), FText::FromName(NAME_None))
119   Объявляет — FText Message;
120   Если (!bPerformedCompression)
122     Записывает в Message значение FText::Format(NSLOCTEXT("Engine", "CompressionMemorySummaryNoChange", "Fetched compressed data for {NumberOfAnimations} Animation(s)\n\nRaw: {TotalRaw} - Compressed: {TotalAfterCompressed}\nSaving: {TotalAfterSaving} ({NewCompressionRatio})\n\nEnd Effector Translation Added By Compression:\n Average: {AverageError} Max:\n{WorstBoneError}\n\nWorst Animation Error Seen:\n{WorstAnimationError}"), Args)
124   Иначе
126     Записывает в Message значение FText::Format(NSLOCTEXT("Engine", "CompressionMemorySummary", "Compressed {NumberOfAnimations} Animation(s)\n\nPre Compression:\n\nRaw: {TotalRaw} - Compressed: {TotalBeforeCompressed}\nSaving: {TotalBeforeSaving} ({OldCompressionRatio})\n\nPost Compression:\n\nRaw: {TotalRaw} - Compressed: {TotalAfterCompressed}\nSaving: {TotalAfterSaving} ({NewCompressionRatio})\n\nTotal Compression Time: {TotalTimeSpentCompressingPretty} (Seconds: {TotalTimeSpentCompressingRawSeconds})\n\nEnd Effector Translation Added By Compression:\n Average: {AverageError} Max:\n{WorstBoneError}\n\nWorst Animation Error Seen:\n{WorstAnimationError}"), Args)
129   Вызывает UE_LOGF(LogAnimationCompression, Display, "Top 10 Worst Bone Errors:")
130   Вызывает WorstBoneError.LogErrorStat()
131   Вызывает UE_LOGF(LogAnimationCompression, Display, "Top 10 Worst Average Animation Errors:")
132   Вызывает WorstAnimationError.LogErrorStat()
133   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
```

<a id="sym-1313033"></a>

## UAnimCompress::UnalignedWriteToStream

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 139 · function

```
void UAnimCompress::UnalignedWriteToStream(TArray<uint8> & ByteStream,const void * Src,SIZE_T Len)
```

AST · строки 139–143

```
141 Объявляет — const int32 Offset = ByteStream.AddUninitialized(Len);
142 Вызывает FMemory::Memcpy(ByteStream.GetData() + Offset, Src, Len)
```

<a id="sym-1313034"></a>

## UAnimCompress::UnalignedWriteToStream

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 145 · function

```
void UAnimCompress::UnalignedWriteToStream(TArray<uint8> & ByteStream,int32 & StreamOffset,const void * Src,SIZE_T Len)
```

AST · строки 145–149

```
147 Вызывает FMemory::Memcpy(ByteStream.GetData() + StreamOffset, Src, Len)
148 Обновляет StreamOffset операцией += с static_cast<int32>(Len)
```

<a id="sym-1313035"></a>

## UAnimCompress::PackVectorToStream

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 152 · function

```
void UAnimCompress::PackVectorToStream(TArray<uint8> & ByteStream,AnimationCompressionFormat Format,const FVector3f & Vec,const float * Mins,const float * Ranges)
```

AST · строки 152–173

```
159 Если ( Format == ACF_None )
161   Вызывает UnalignedWriteToStream( ByteStream, &Vec, sizeof(Vec) )
163 Иначе
163   Если ( Format == ACF_Float96NoW )
165     Вызывает UnalignedWriteToStream( ByteStream, &Vec, sizeof(Vec) )
167   Иначе
167     Если ( Format == ACF_IntervalFixed32NoW )
169       Объявляет — const FVectorIntervalFixed32NoW CompressedVec( Vec, Mins, Ranges );
171       Вызывает UnalignedWriteToStream( ByteStream, &CompressedVec, sizeof(CompressedVec) )
```

<a id="sym-1313036"></a>

## UAnimCompress::PackQuaternionToStream

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 175 · function

```
void UAnimCompress::PackQuaternionToStream(TArray<uint8> & ByteStream,AnimationCompressionFormat Format,const FQuat4f & Quat,const float * Mins,const float * Ranges)
```

AST · строки 175–211

```
182 Если ( Format == ACF_None )
184   Вызывает UnalignedWriteToStream( ByteStream, &Quat, sizeof(Quat) )
186 Иначе
186   Если ( Format == ACF_Float96NoW )
188     Объявляет — const FQuatFloat96NoW QuatFloat96NoW( Quat );
189     Вызывает UnalignedWriteToStream( ByteStream, &QuatFloat96NoW, sizeof(FQuatFloat96NoW) )
191   Иначе
191     Если ( Format == ACF_Fixed32NoW )
193       Объявляет — const FQuatFixed32NoW QuatFixed32NoW( Quat );
194       Вызывает UnalignedWriteToStream( ByteStream, &QuatFixed32NoW, sizeof(FQuatFixed32NoW) )
196     Иначе
196       Если ( Format == ACF_Fixed48NoW )
198         Объявляет — const FQuatFixed48NoW QuatFixed48NoW( Quat );
199         Вызывает UnalignedWriteToStream( ByteStream, &QuatFixed48NoW, sizeof(FQuatFixed48NoW) )
201       Иначе
201         Если ( Format == ACF_IntervalFixed32NoW )
203           Объявляет — const FQuatIntervalFixed32NoW QuatIntervalFixed32NoW( Quat, Mins, Ranges );
204           Вызывает UnalignedWriteToStream( ByteStream, &QuatIntervalFixed32NoW, sizeof(FQuatIntervalFixed32NoW) )
206         Иначе
206           Если ( Format == ACF_Float32NoW )
208             Объявляет — const FQuatFloat32NoW QuatFloat32NoW( Quat );
209             Вызывает UnalignedWriteToStream( ByteStream, &QuatFloat32NoW, sizeof(FQuatFloat32NoW) )
```

<a id="sym-1313037"></a>

## MakeBitForFlag

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 213 · function

```
uint8 MakeBitForFlag(uint32 Item,uint32 Position)
```

AST · строки 213–217

```
215 Вызывает checkSlow(Item < 2)
216 Возвращает Item << Position
```

<a id="sym-1313038"></a>

## FCompressionMemorySummary::GatherPreCompressionStats

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 221 · function

```
void FCompressionMemorySummary::GatherPreCompressionStats(int32 RawSize,int32 PreCompressedSize)
```

AST · строки 221–227

```
223 Записывает в bUsed значение true
224 Обновляет TotalRaw операцией += с RawSize
225 Обновляет TotalBeforeCompressed операцией += с PreCompressedSize
226 Операция — ++NumberOfAnimations
```

<a id="sym-1313039"></a>

## UAnimCompress::PrecalculateShortestQuaternionRoutes

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 234 · function

```
void UAnimCompress::PrecalculateShortestQuaternionRoutes(TArray<struct FRotationTrack> & RotationData)
```

AST · строки 234–254

```
237 Объявляет — const int32 NumTracks = RotationData.Num();
238 Цикл — for ( int32 TrackIndex = 0 ; TrackIndex < NumTracks ; ++TrackIndex )
240   Объявляет — FRotationTrack& SrcRot = RotationData[TrackIndex];
241   Цикл — for ( int32 KeyIndex = 1 ; KeyIndex < SrcRot.RotKeys.Num() ; ++KeyIndex )
243     Объявляет — const FQuat4f& R0 = SrcRot.RotKeys[KeyIndex-1];
244     Объявляет — FQuat4f& R1 = SrcRot.RotKeys[KeyIndex];
246     Если ( (R0 | R1) < 0.f )
250       Записывает в R1 значение (R1 * -1)
```

<a id="sym-1313040"></a>

## UAnimCompress::PadByteStream

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 256 · function

```
void UAnimCompress::PadByteStream(TArray<uint8> & ByteStream,const int32 Alignment,uint8 Sentinel)
```

AST · строки 256–263

```
258 Объявляет — int32 Pad = Align( ByteStream.Num(), Alignment ) - ByteStream.Num();
259 Цикл — for ( int32 i = 0 ; i < Pad ; ++i )
261   Вызывает ByteStream.Add(Sentinel)
```

<a id="sym-1313041"></a>

## UE::Anim::Compression::Private::ShouldCompressScale

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 267 · function

```
bool UE::Anim::Compression::Private::ShouldCompressScale(const FCompressibleAnimData & CompressibleAnimData,const TArray<FScaleTrack> & ScaleData)
```

AST · строки 267–304

```
269 Если (CompressibleAnimData.bIsValidAdditive)
272   Возвращает true
275 Цикл — for (int32 TrackIndex = 0; TrackIndex < ScaleData.Num(); TrackIndex++)
277   Объявляет — const FScaleTrack& ScaleTrack = ScaleData[TrackIndex];
278   Если (ScaleTrack.ScaleKeys.Num() != 1)
282     Возвращает true
285   Объявляет — const int32 BoneIndex = CompressibleAnimData.TrackToSkeletonMapTable[TrackIndex].BoneTreeIndex;
286   Если (!CompressibleAnimData.RefSkeleton.IsValidIndex(BoneIndex))
289     Переходит к следующей итерации — continue;
292   Объявляет — const FVector3f RefScale(CompressibleAnimData.RefSkeleton.GetRefBonePose()[BoneIndex].GetScale3D());
293   Если (!RefScale.Equals(ScaleTrack.ScaleKeys[0]))
296     Возвращает true
303 Возвращает false
```

<a id="sym-1313042"></a>

## UAnimCompress::BitwiseCompressAnimationTracks

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 307 · function

```
void UAnimCompress::BitwiseCompressAnimationTracks(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,AnimationCompressionFormat TargetTranslationFormat,AnimationCompressionFormat TargetRotationFormat,AnimationCompressionFormat TargetScaleFormat,const TArray<FTranslationTrack> & TranslationData,const TArray<FRotationTrack> & RotationData,const TArray<FScaleTrack> & ScaleData,bool IncludeKeyTable)
```

AST · строки 307–655

```
318 Объявляет — FUECompressedAnimDataMutable& AnimData = static_cast<FUECompressedAnimDataMutable&>(*OutCompressedData.AnimData);
321 Объявляет — bool bInvalidCompressionFormat = false;
322 Если (!(TargetTranslationFormat == ACF_None) && !(TargetTranslationFormat == ACF_IntervalFixed32NoW) && !(TargetTranslationFormat == ACF_Float96NoW))
324   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("Engine", "UnknownTranslationCompressionFormat", "Unknown or unsupported translation compression format ({0})"), FText::AsNumber((int32)TargetTranslationFormat)))
325   Записывает в bInvalidCompressionFormat значение true
327 Если (!(TargetRotationFormat >= ACF_None && TargetRotationFormat < ACF_MAX))
329   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("Engine", "UnknownRotationCompressionFormat", "Unknown or unsupported rotation compression format ({0})"), FText::AsNumber((int32)TargetRotationFormat)))
330   Записывает в bInvalidCompressionFormat значение true
332 Если (!(TargetScaleFormat == ACF_None) && !(TargetScaleFormat == ACF_IntervalFixed32NoW) && !(TargetScaleFormat == ACF_Float96NoW))
334   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("Engine", "UnknownScaleCompressionFormat", "Unknown or unsupported Scale compression format ({0})"), FText::AsNumber((int32)TargetScaleFormat)))
335   Записывает в bInvalidCompressionFormat значение true
337 Если (bInvalidCompressionFormat)
339   Записывает в AnimData.TranslationCompressionFormat значение ACF_None
340   Записывает в AnimData.RotationCompressionFormat значение ACF_None
341   Записывает в AnimData.ScaleCompressionFormat значение ACF_None
342   Вызывает AnimData.CompressedTrackOffsets.Empty()
343   Вызывает AnimData.CompressedScaleOffsets.Empty()
344   Вызывает AnimData.CompressedByteStream.Empty()
346 Иначе
348   Записывает в AnimData.RotationCompressionFormat значение TargetRotationFormat
349   Записывает в AnimData.TranslationCompressionFormat значение TargetTranslationFormat
350   Записывает в AnimData.ScaleCompressionFormat значение TargetScaleFormat
352   Вызывает check(TranslationData.Num() == RotationData.Num())
353   Объявляет — const int32 NumTracks = RotationData.Num();
354   Объявляет — const bool bHasScale = UE::Anim::Compression::Private::ShouldCompressScale(CompressibleAnimData, ScaleData);
356   Если (NumTracks == 0)
358     Вызывает UE_LOGF(LogAnimationCompression, Warning, "When compressing %ls: no key-reduced data", *CompressibleAnimData.Name)
361   Вызывает AnimData.CompressedTrackOffsets.SetNumUninitialized(NumTracks * 4)
364   Вызывает AnimData.CompressedScaleOffsets.Empty()
366   Если (bHasScale)
368     Вызывает AnimData.CompressedScaleOffsets.SetStripSize(2)
369     Вызывает AnimData.CompressedScaleOffsets.AddUninitialized(NumTracks)
372   Объявляет — const int32 MaxSize = CompressibleAnimData.RawAnimationData.Num() * CompressibleAnimData.NumberOfKeys * (sizeof(FVector3f) + sizeof(FQuat4f) + sizeof(FVector3f));
373   Вызывает AnimData.CompressedByteStream.Reset(MaxSize)
375   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
378     Объявляет — const FTranslationTrack& SrcTrans = TranslationData[TrackIndex];
380     Объявляет — const int32 OffsetTrans = AnimData.CompressedByteStream.Num();
381     Объявляет — const int32 NumKeysTrans = SrcTrans.PosKeys.Num();
384     Если (NumKeysTrans == 0)
386       Вызывает UE_LOGF(LogAnimationCompression, Warning, "When compressing %ls track %i: no translation keys", *CompressibleAnimData.Name, TrackIndex)
389     Вызывает checkf((OffsetTrans % 4) == 0, TEXT("CompressedByteStream not aligned to four bytes"))
390     Записывает в AnimData.CompressedTrackOffsets[TrackIndex * 4] значение OffsetTrans
391     Записывает в AnimData.CompressedTrackOffsets[TrackIndex * 4 + 1] значение NumKeysTrans
394     Объявляет — FBox3f PositionBounds(SrcTrans.PosKeys);
396     Объявляет — float TransMins[3] = { (float)PositionBounds.Min.X, (float)PositionBounds.Min.Y, (float)PositionBounds.Min.Z };
397     Объявляет — float TransRanges[3] = { float(PositionBounds.Max.X - PositionBounds.Min.X), float(PositionBounds.Max.Y - PositionBounds.Min.Y), float(PositionBounds.Max.Z - PositionBounds.Min.Z) };
398     Если (TransRanges[0] == 0.f)
398       Записывает в TransRanges[0] значение 1.f
399     Если (TransRanges[1] == 0.f)
399       Записывает в TransRanges[1] значение 1.f
400     Если (TransRanges[2] == 0.f)
400       Записывает в TransRanges[2] значение 1.f
402     Если (NumKeysTrans > 1)
405       Если (TargetTranslationFormat == ACF_IntervalFixed32NoW)
407         Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, TransMins, sizeof(float) * 3)
408         Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, TransRanges, sizeof(float) * 3)
412       Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeysTrans; ++KeyIndex)
414         Объявляет — const FVector3f& Vec = SrcTrans.PosKeys[KeyIndex];
415         Вызывает PackVectorToStream(AnimData.CompressedByteStream, TargetTranslationFormat, Vec, TransMins, TransRanges)
418       Если (IncludeKeyTable)
421         Вызывает PadByteStream(AnimData.CompressedByteStream, 4, AnimationPadSentinel)
424         Объявляет — const int32 NumKeys = CompressibleAnimData.NumberOfKeys;
425         Объявляет — const int32 LastFrame = NumKeys-1;
426         Объявляет — const size_t FrameSize = NumKeys > 0xff ? sizeof(uint16) : sizeof(uint8);
427         Объявляет — const float FrameRate = LastFrame / CompressibleAnimData.SequenceLength;
429         Объявляет — const int32 TableSize = NumKeysTrans*FrameSize;
430         Объявляет — const int32 TableDwords = (TableSize + 3) >> 2;
431         Объявляет — const int32 StartingOffset = AnimData.CompressedByteStream.Num();
433         Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeysTrans; ++KeyIndex)
436           Объявляет — float KeyTime = SrcTrans.Times[KeyIndex];
437           Объявляет — float FrameTime = KeyTime * FrameRate;
438           Объявляет — int32 FrameIndex = FMath::Clamp(FMath::TruncToInt(FrameTime + 0.5f), 0, LastFrame);
439           Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, &FrameIndex, FrameSize)
443         Вызывает PadByteStream(AnimData.CompressedByteStream, 4, 0)
445         Объявляет — const int32 EndingOffset = AnimData.CompressedByteStream.Num();
446         Вызывает check((EndingOffset - StartingOffset) == (TableDwords * 4))
449     Иначе
449       Если (NumKeysTrans == 1)
452         Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, &(SrcTrans.PosKeys[0]), sizeof(FVector3f))
454       Иначе
456         Вызывает UE_LOGF(LogAnimationCompression, Warning, "When compressing %ls track %i: no translation keys", *CompressibleAnimData.Name, TrackIndex)
460     Вызывает PadByteStream(AnimData.CompressedByteStream, 4, AnimationPadSentinel)
463     Объявляет — const FRotationTrack& SrcRot = RotationData[TrackIndex];
464     Объявляет — const int32 OffsetRot = AnimData.CompressedByteStream.Num();
465     Объявляет — const int32 NumKeysRot = SrcRot.RotKeys.Num();
467     Вызывает checkf((OffsetRot % 4) == 0, TEXT("CompressedByteStream not aligned to four bytes"))
468     Записывает в AnimData.CompressedTrackOffsets[TrackIndex * 4 + 2] значение OffsetRot
469     Записывает в AnimData.CompressedTrackOffsets[TrackIndex * 4 + 3] значение NumKeysRot
471     Если (NumKeysRot > 1)
474       Объявляет — float MinX = 1.f;
475       Объявляет — float MinY = 1.f;
476       Объявляет — float MinZ = 1.f;
477       Объявляет — float MaxX = -1.f;
478       Объявляет — float MaxY = -1.f;
479       Объявляет — float MaxZ = -1.f;
480       Цикл — for (int32 KeyIndex = 0; KeyIndex < SrcRot.RotKeys.Num(); ++KeyIndex)
482         Объявляет — FQuat4f Quat(SrcRot.RotKeys[KeyIndex]);
483         Если (Quat.W < 0.f)
485           Записывает в Quat.X значение -Quat.X
486           Записывает в Quat.Y значение -Quat.Y
487           Записывает в Quat.Z значение -Quat.Z
488           Записывает в Quat.W значение -Quat.W
490         Вызывает Quat.Normalize()
492         Записывает в MinX значение FMath::Min(MinX, Quat.X)
493         Записывает в MaxX значение FMath::Max(MaxX, Quat.X)
494         Записывает в MinY значение FMath::Min(MinY, Quat.Y)
495         Записывает в MaxY значение FMath::Max(MaxY, Quat.Y)
496         Записывает в MinZ значение FMath::Min(MinZ, Quat.Z)
497         Записывает в MaxZ значение FMath::Max(MaxZ, Quat.Z)
499       Объявляет — const float Mins[3] = { MinX, MinY, MinZ };
500       Объявляет — float Ranges[3] = { MaxX - MinX, MaxY - MinY, MaxZ - MinZ };
501       Если (Ranges[0] == 0.f)
501         Записывает в Ranges[0] значение 1.f
502       Если (Ranges[1] == 0.f)
502         Записывает в Ranges[1] значение 1.f
503       Если (Ranges[2] == 0.f)
503         Записывает в Ranges[2] значение 1.f
506       Если (TargetRotationFormat == ACF_IntervalFixed32NoW)
508         Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, Mins, sizeof(float) * 3)
509         Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, Ranges, sizeof(float) * 3)
513       Цикл — for (int32 KeyIndex = 0; KeyIndex < SrcRot.RotKeys.Num(); ++KeyIndex)
515         Объявляет — const FQuat4f& Quat = SrcRot.RotKeys[KeyIndex];
516         Вызывает PackQuaternionToStream(AnimData.CompressedByteStream, TargetRotationFormat, Quat, Mins, Ranges)
520       Если (IncludeKeyTable)
523         Вызывает PadByteStream(AnimData.CompressedByteStream, 4, AnimationPadSentinel)
526         Объявляет — const int32 NumKeys = CompressibleAnimData.NumberOfKeys;
527         Объявляет — const int32 LastFrame= NumKeys-1;
528         Объявляет — const size_t FrameSize= NumKeys > 0xff ? sizeof(uint16) : sizeof(uint8);
529         Объявляет — const float FrameRate = LastFrame / CompressibleAnimData.SequenceLength;
531         Объявляет — const int32 TableSize = NumKeysRot*FrameSize;
532         Объявляет — const int32 TableDwords = (TableSize + 3) >> 2;
533         Объявляет — const int32 StartingOffset = AnimData.CompressedByteStream.Num();
535         Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeysRot; ++KeyIndex)
538           Объявляет — float KeyTime = SrcRot.Times[KeyIndex];
539           Объявляет — float FrameTime = KeyTime * FrameRate;
540           Объявляет — int32 FrameIndex = FMath::Clamp(FMath::TruncToInt(FrameTime + 0.5f), 0, LastFrame);
541           Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, &FrameIndex, FrameSize)
545         Вызывает PadByteStream(AnimData.CompressedByteStream, 4, 0)
547         Объявляет — const int32 EndingOffset = AnimData.CompressedByteStream.Num();
548         Вызывает check((EndingOffset - StartingOffset) == (TableDwords * 4))
552     Иначе
552       Если (NumKeysRot == 1)
555         Объявляет — const FQuat4f& Quat = SrcRot.RotKeys[0];
556         Объявляет — const FQuatFloat96NoW QuatFloat96NoW(Quat);
557         Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, &QuatFloat96NoW, sizeof(FQuatFloat96NoW))
559       Иначе
561         Вызывает UE_LOGF(LogAnimationCompression, Warning, "When compressing %ls track %i: no rotation keys", *CompressibleAnimData.Name, TrackIndex)
566     Вызывает PadByteStream(AnimData.CompressedByteStream, 4, AnimationPadSentinel)
569     Если (bHasScale)
571       Объявляет — const FScaleTrack& SrcScale = ScaleData[TrackIndex];
573       Объявляет — const int32 OffsetScale = AnimData.CompressedByteStream.Num();
574       Объявляет — const int32 NumKeysScale = SrcScale.ScaleKeys.Num();
576       Вызывает checkf((OffsetScale % 4) == 0, TEXT("CompressedByteStream not aligned to four bytes"))
577       Вызывает AnimData.CompressedScaleOffsets.SetOffsetData(TrackIndex, 0, OffsetScale)
578       Вызывает AnimData.CompressedScaleOffsets.SetOffsetData(TrackIndex, 1, NumKeysScale)
581       Объявляет — FBox3f ScaleBoundsBounds(SrcScale.ScaleKeys);
583       Объявляет — float ScaleMins[3] = { (float)ScaleBoundsBounds.Min.X, (float)ScaleBoundsBounds.Min.Y, (float)ScaleBoundsBounds.Min.Z };
584       Объявляет — float ScaleRanges[3] = { float(ScaleBoundsBounds.Max.X - ScaleBoundsBounds.Min.X), float(ScaleBoundsBounds.Max.Y - ScaleBoundsBounds.Min.Y), float(ScaleBoundsBounds.Max.Z - ScaleBoundsBounds.Min.Z) };
590       Если (NumKeysScale > 1)
593         Если (TargetScaleFormat == ACF_IntervalFixed32NoW)
595           Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, ScaleMins, sizeof(float) * 3)
596           Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, ScaleRanges, sizeof(float) * 3)
600         Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeysScale; ++KeyIndex)
602           Объявляет — const FVector3f& Vec = SrcScale.ScaleKeys[KeyIndex];
603           Вызывает PackVectorToStream(AnimData.CompressedByteStream, TargetScaleFormat, Vec, ScaleMins, ScaleRanges)
606         Если (IncludeKeyTable)
609           Вызывает PadByteStream(AnimData.CompressedByteStream, 4, AnimationPadSentinel)
612           Объявляет — const int32 NumKeys = CompressibleAnimData.NumberOfKeys;
613           Объявляет — const int32 LastFrame = NumKeys-1;
614           Объявляет — const size_t FrameSize = NumKeys > 0xff ? sizeof(uint16) : sizeof(uint8);
615           Объявляет — const float FrameRate = LastFrame / CompressibleAnimData.SequenceLength;
617           Объявляет — const int32 TableSize = NumKeysScale*FrameSize;
618           Объявляет — const int32 TableDwords = (TableSize + 3) >> 2;
619           Объявляет — const int32 StartingOffset = AnimData.CompressedByteStream.Num();
621           Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeysScale; ++KeyIndex)
624             Объявляет — float KeyTime = SrcScale.Times[KeyIndex];
625             Объявляет — float FrameTime = KeyTime * FrameRate;
626             Объявляет — int32 FrameIndex = FMath::Clamp(FMath::TruncToInt(FrameTime + 0.5f), 0, LastFrame);
627             Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, &FrameIndex, FrameSize)
631           Вызывает PadByteStream(AnimData.CompressedByteStream, 4, 0)
633           Объявляет — const int32 EndingOffset = AnimData.CompressedByteStream.Num();
634           Вызывает check((EndingOffset - StartingOffset) == (TableDwords * 4))
637       Иначе
637         Если (NumKeysScale == 1)
640           Вызывает UnalignedWriteToStream(AnimData.CompressedByteStream, &(SrcScale.ScaleKeys[0]), sizeof(FVector3f))
642         Иначе
644           Вызывает UE_LOGF(LogAnimationCompression, Warning, "When compressing %ls track %i: no Scale keys", *CompressibleAnimData.Name, TrackIndex)
648       Вызывает PadByteStream(AnimData.CompressedByteStream, 4, AnimationPadSentinel)
653   Вызывает AnimData.CompressedByteStream.Shrink()
```

<a id="sym-1313043"></a>

## UAnimCompress::Compress

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 660 · function

```
bool UAnimCompress::Compress(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

AST · строки 660–688

```
662 Объявляет — FUECompressedAnimDataMutable AnimDataMutable;
663 Записывает в AnimDataMutable.CompressedNumberOfKeys значение CompressibleAnimData.NumberOfKeys
665 Записывает в OutResult.Codec значение this
666 Записывает в OutResult.AnimData значение TUniquePtr<ICompressedAnimData>(&AnimDataMutable)
668 Объявляет — const bool bSuccess = DoReduction(CompressibleAnimData, OutResult);
671 Операция — (void)OutResult.AnimData.Release()
673 Если (bSuccess)
676   Вызывает AnimDataMutable.BuildFinalBuffer(OutResult.CompressedByteStream)
679   Объявляет — TUniquePtr<FUECompressedAnimData> AnimData = MakeUnique<FUECompressedAnimData>(AnimDataMutable);
682   Вызывает AnimData->InitViewsFromBuffer(OutResult.CompressedByteStream)
684   Записывает в OutResult.AnimData значение MoveTemp(AnimData)
687 Возвращает bSuccess
```

<a id="sym-1313044"></a>

## UAnimCompress::AllocateAnimData

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 691 · function

```
TUniquePtr<ICompressedAnimData> UAnimCompress::AllocateAnimData() const
```

AST · строки 691–694

```
693 Возвращает MakeUnique<FUECompressedAnimData>()
```

<a id="sym-1313045"></a>

## UAnimCompress::ByteSwapIn

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 696 · function

```
void UAnimCompress::ByteSwapIn(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream) const
```

AST · строки 696–699

```
698 Вызывает static_cast<FUECompressedAnimData&>(AnimData).ByteSwapIn(CompressedData, MemoryStream)
```

<a id="sym-1313046"></a>

## UAnimCompress::ByteSwapOut

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 701 · function

```
void UAnimCompress::ByteSwapOut(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream) const
```

AST · строки 701–704

```
703 Вызывает static_cast<FUECompressedAnimData&>(AnimData).ByteSwapOut(CompressedData, MemoryStream)
```

<a id="sym-1313047"></a>

## UAnimCompress::DecompressPose

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 706 · function

```
void UAnimCompress::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

AST · строки 706–720

```
708 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
710 Вызывает AnimData.TranslationCodec->GetPoseTranslations(OutAtoms, TranslationPairs, DecompContext)
712 Вызывает AnimData.RotationCodec->GetPoseRotations(OutAtoms, RotationPairs, DecompContext)
716 Если (AnimData.CompressedScaleOffsets.IsValid())
718   Вызывает AnimData.ScaleCodec->GetPoseScales(OutAtoms, ScalePairs, DecompContext)
```

<a id="sym-1313048"></a>

## UAnimCompress::DecompressBone

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 722 · function

```
void UAnimCompress::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

AST · строки 722–760

```
725 Вызывает OutAtom.SetIdentity()
727 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
730 Вызывает ((AnimEncodingLegacyBase*)AnimData.TranslationCodec)->GetBoneAtomTranslation(OutAtom, DecompContext, TrackIndex)
733 Вызывает ((AnimEncodingLegacyBase*)AnimData.RotationCodec)->GetBoneAtomRotation(OutAtom, DecompContext, TrackIndex)
736 Если (AnimData.CompressedScaleOffsets.IsValid())
739   Вызывает ((AnimEncodingLegacyBase*)AnimData.ScaleCodec)->GetBoneAtomScale(OutAtom, DecompContext, TrackIndex)
741 Иначе
744   Если (DecompContext.IsAdditiveAnimation())
747     Вызывает OutAtom.SetScale3D(FVector::ZeroVector)
749   Иначе
751     Вызывает checkf(DecompContext.GetRefLocalPoses().Num() > 0, TEXT("Reference pose must be provided in the FAnimSequenceDecompressionContext constructor"))
752     Вызывает checkf(DecompContext.GetTrackToSkeletonMap().Num() > 0, TEXT("TrackToSkeletonMap must be provided in the FAnimSequenceDecompressionContext constructor"))
754     Объявляет — const int32 BoneIndex = DecompContext.GetTrackToSkeletonMap()[TrackIndex].BoneTreeIndex;
755     Объявляет — const FTransform& BindTransform = DecompContext.GetRefLocalPoses()[BoneIndex];
757     Вызывает OutAtom.SetScale3D(BindTransform.GetScale3D())
```

<a id="sym-1313049"></a>

## UAnimCompress::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 764 · function

```
void UAnimCompress::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 764–793

```
766 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
768 Объявляет — uint8 TCF, RCF, SCF;
769 Записывает в TCF значение (uint8)TranslationCompressionFormat.GetValue()
770 Записывает в RCF значение (uint8)RotationCompressionFormat.GetValue()
771 Записывает в SCF значение (uint8)ScaleCompressionFormat.GetValue()
773 Операция — Ar << TCF << RCF << SCF
776 Если (!KeyArgs.AnimSequence.IsValidAdditive())
783   Объявляет — const USkeleton* Skeleton = KeyArgs.AnimSequence.GetSkeleton();
784   Объявляет — const TArray<FTransform>& BindPose = Skeleton->GetRefLocalPoses();
785   Перебор — for (const FTransform& BoneBindTransform : BindPose)
789     Объявляет — FVector Scale = BoneBindTransform.GetScale3D();
790     Операция — Ar << Scale
```

<a id="sym-1313050"></a>

## UAnimCompress::FilterTrivialPositionKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 795 · function

```
void UAnimCompress::FilterTrivialPositionKeys(FTranslationTrack & Track,float MaxPosDelta)
```

AST · строки 795–831

```
799 Объявляет — const int32 KeyCount = Track.Times.Num();
800 Вызывает check( Track.PosKeys.Num() == Track.Times.Num() )
803 Если ( KeyCount > 1 )
805   Объявляет — const FVector3f& FirstPos = Track.PosKeys[0];
807   Объявляет — bool bFramesIdentical = true;
808   Цикл — for(int32 KeyIndex=1; KeyIndex < KeyCount; ++KeyIndex)
810     Объявляет — const FVector3f& ThisPos = Track.PosKeys[KeyIndex];
812     Если ( FMath::Abs(ThisPos.X - FirstPos.X) > MaxPosDelta || FMath::Abs(ThisPos.Y - FirstPos.Y) > MaxPosDelta || FMath::Abs(ThisPos.Z - FirstPos.Z) > MaxPosDelta )
816       Записывает в bFramesIdentical значение false
817       Выходит из ближайшего цикла или switch — break;
822   Если ( bFramesIdentical )
824     Вызывает Track.PosKeys.RemoveAt(1, Track.PosKeys.Num()- 1)
825     Вызывает Track.PosKeys.Shrink()
826     Вызывает Track.Times.RemoveAt(1, Track.Times.Num()- 1)
827     Вызывает Track.Times.Shrink()
828     Записывает в Track.Times[0] значение 0.0f
```

<a id="sym-1313051"></a>

## UAnimCompress::FilterTrivialPositionKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 833 · function

```
void UAnimCompress::FilterTrivialPositionKeys(TArray<FTranslationTrack> & InputTracks,float MaxPosDelta)
```

AST · строки 833–843

```
837 Объявляет — const int32 NumTracks = InputTracks.Num();
838 Цикл — for( int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex )
840   Объявляет — FTranslationTrack& Track = InputTracks[TrackIndex];
841   Вызывает FilterTrivialPositionKeys(Track, MaxPosDelta)
```

<a id="sym-1313052"></a>

## UAnimCompress::FilterTrivialScaleKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 846 · function

```
void UAnimCompress::FilterTrivialScaleKeys(FScaleTrack & Track,float MaxScaleDelta)
```

AST · строки 846–882

```
850 Объявляет — const int32 KeyCount = Track.Times.Num();
851 Вызывает check( Track.ScaleKeys.Num() == Track.Times.Num() )
854 Если ( KeyCount > 1 )
856   Объявляет — const FVector3f& FirstPos = Track.ScaleKeys[0];
858   Объявляет — bool bFramesIdentical = true;
859   Цикл — for(int32 KeyIndex=1; KeyIndex < KeyCount; ++KeyIndex)
861     Объявляет — const FVector3f& ThisPos = Track.ScaleKeys[KeyIndex];
863     Если ( FMath::Abs(ThisPos.X - FirstPos.X) > MaxScaleDelta || FMath::Abs(ThisPos.Y - FirstPos.Y) > MaxScaleDelta || FMath::Abs(ThisPos.Z - FirstPos.Z) > MaxScaleDelta )
867       Записывает в bFramesIdentical значение false
868       Выходит из ближайшего цикла или switch — break;
873   Если ( bFramesIdentical )
875     Вызывает Track.ScaleKeys.RemoveAt(1, Track.ScaleKeys.Num()- 1)
876     Вызывает Track.ScaleKeys.Shrink()
877     Вызывает Track.Times.RemoveAt(1, Track.Times.Num()- 1)
878     Вызывает Track.Times.Shrink()
879     Записывает в Track.Times[0] значение 0.0f
```

<a id="sym-1313053"></a>

## UAnimCompress::FilterTrivialScaleKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 884 · function

```
void UAnimCompress::FilterTrivialScaleKeys(TArray<FScaleTrack> & InputTracks,float MaxScaleDelta)
```

AST · строки 884–894

```
888 Объявляет — const int32 NumTracks = InputTracks.Num();
889 Цикл — for( int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex )
891   Объявляет — FScaleTrack& Track = InputTracks[TrackIndex];
892   Вызывает FilterTrivialScaleKeys(Track, MaxScaleDelta)
```

<a id="sym-1313054"></a>

## UAnimCompress::FilterTrivialRotationKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 896 · function

```
void UAnimCompress::FilterTrivialRotationKeys(FRotationTrack & Track,float MaxRotDelta)
```

AST · строки 896–926

```
900 Объявляет — const int32 KeyCount = Track.Times.Num();
901 Вызывает check( Track.RotKeys.Num() == Track.Times.Num() )
904 Если (KeyCount > 1)
906   Объявляет — const FQuat4f& FirstRot = Track.RotKeys[0];
907   Объявляет — bool bFramesIdentical = true;
908   Цикл — for(int32 KeyIndex=1; KeyIndex<KeyCount; ++KeyIndex)
910     Если ( FQuat4f::Error(FirstRot, Track.RotKeys[KeyIndex]) > MaxRotDelta )
912       Записывает в bFramesIdentical значение false
913       Выходит из ближайшего цикла или switch — break;
917   Если (bFramesIdentical)
919     Вызывает Track.RotKeys.RemoveAt(1, Track.RotKeys.Num()- 1)
920     Вызывает Track.RotKeys.Shrink()
921     Вызывает Track.Times.RemoveAt(1, Track.Times.Num()- 1)
922     Вызывает Track.Times.Shrink()
923     Записывает в Track.Times[0] значение 0.0f
```

<a id="sym-1313055"></a>

## UAnimCompress::FilterTrivialRotationKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 929 · function

```
void UAnimCompress::FilterTrivialRotationKeys(TArray<FRotationTrack> & InputTracks,float MaxRotDelta)
```

AST · строки 929–939

```
933 Объявляет — const int32 NumTracks = InputTracks.Num();
934 Цикл — for( int32 TrackIndex = 0 ; TrackIndex < NumTracks ; ++TrackIndex )
936   Объявляет — FRotationTrack& Track = InputTracks[TrackIndex];
937   Вызывает FilterTrivialRotationKeys(Track, MaxRotDelta)
```

<a id="sym-1313056"></a>

## UAnimCompress::FilterTrivialKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 942 · function

```
void UAnimCompress::FilterTrivialKeys(TArray<FTranslationTrack> & PositionTracks,TArray<FRotationTrack> & RotationTracks,TArray<FScaleTrack> & ScaleTracks,float MaxPosDelta,float MaxRotDelta,float MaxScaleDelta)
```

AST · строки 942–953

```
950 Вызывает FilterTrivialRotationKeys(RotationTracks, MaxRotDelta)
951 Вызывает FilterTrivialPositionKeys(PositionTracks, MaxPosDelta)
952 Вызывает FilterTrivialScaleKeys(ScaleTracks, MaxScaleDelta)
```

<a id="sym-1313057"></a>

## UAnimCompress::FilterIntermittentPositionKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 956 · function

```
void UAnimCompress::FilterIntermittentPositionKeys(FTranslationTrack & Track,int32 StartIndex,int32 Interval)
```

AST · строки 956–985

```
961 Объявляет — const int32 KeyCount = Track.Times.Num();
962 Объявляет — const int32 FinalIndex = KeyCount - 1;
963 Записывает в StartIndex значение FMath::Min(StartIndex, FinalIndex)
965 Вызывает check(Track.Times.Num() == Track.PosKeys.Num())
967 Объявляет — TArray<FVector3f> NewPosKeys;
968 Объявляет — TArray<float> NewTimes;
970 Вызывает NewTimes.Empty(KeyCount)
971 Вызывает NewPosKeys.Empty(KeyCount)
974 Цикл — for (int32 KeyIndex = StartIndex; KeyIndex < KeyCount; KeyIndex += Interval )
976   Вызывает NewTimes.Add( Track.Times[KeyIndex] )
977   Вызывает NewPosKeys.Add( Track.PosKeys[KeyIndex] )
980 Вызывает NewTimes.Shrink()
981 Вызывает NewPosKeys.Shrink()
983 Записывает в Track.Times значение NewTimes
984 Записывает в Track.PosKeys значение NewPosKeys
```

<a id="sym-1313058"></a>

## UAnimCompress::FilterIntermittentPositionKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 988 · function

```
void UAnimCompress::FilterIntermittentPositionKeys(TArray<FTranslationTrack> & PositionTracks,int32 StartIndex,int32 Interval)
```

AST · строки 988–1001

```
993 Объявляет — const int32 NumPosTracks = PositionTracks.Num();
996 Цикл — for( int32 TrackIndex = 0; TrackIndex < NumPosTracks; ++TrackIndex )
998   Объявляет — FTranslationTrack& OldTrack = PositionTracks[TrackIndex];
999   Вызывает FilterIntermittentPositionKeys(OldTrack, StartIndex, Interval)
```

<a id="sym-1313059"></a>

## UAnimCompress::FilterIntermittentRotationKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 1004 · function

```
void UAnimCompress::FilterIntermittentRotationKeys(FRotationTrack & Track,int32 StartIndex,int32 Interval)
```

AST · строки 1004–1032

```
1009 Объявляет — const int32 KeyCount = Track.Times.Num();
1010 Объявляет — const int32 FinalIndex = KeyCount-1;
1011 Записывает в StartIndex значение FMath::Min(StartIndex, FinalIndex)
1013 Вызывает check(Track.Times.Num() == Track.RotKeys.Num())
1015 Объявляет — TArray<FQuat4f> NewRotKeys;
1016 Объявляет — TArray<float> NewTimes;
1018 Вызывает NewTimes.Empty(KeyCount)
1019 Вызывает NewRotKeys.Empty(KeyCount)
1022 Цикл — for (int32 KeyIndex = StartIndex; KeyIndex < KeyCount; KeyIndex += Interval )
1024   Вызывает NewTimes.Add( Track.Times[KeyIndex] )
1025   Вызывает NewRotKeys.Add( Track.RotKeys[KeyIndex] )
1028 Вызывает NewTimes.Shrink()
1029 Вызывает NewRotKeys.Shrink()
1030 Записывает в Track.Times значение NewTimes
1031 Записывает в Track.RotKeys значение NewRotKeys
```

<a id="sym-1313060"></a>

## UAnimCompress::FilterIntermittentRotationKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 1035 · function

```
void UAnimCompress::FilterIntermittentRotationKeys(TArray<FRotationTrack> & RotationTracks,int32 StartIndex,int32 Interval)
```

AST · строки 1035–1048

```
1040 Объявляет — const int32 NumRotTracks = RotationTracks.Num();
1043 Цикл — for( int32 TrackIndex = 0; TrackIndex < NumRotTracks; ++TrackIndex )
1045   Объявляет — FRotationTrack& OldTrack = RotationTracks[TrackIndex];
1046   Вызывает FilterIntermittentRotationKeys(OldTrack, StartIndex, Interval)
```

<a id="sym-1313061"></a>

## UAnimCompress::FilterIntermittentKeys

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 1051 · function

```
void UAnimCompress::FilterIntermittentKeys(TArray<FTranslationTrack> & PositionTracks,TArray<FRotationTrack> & RotationTracks,int32 StartIndex,int32 Interval)
```

AST · строки 1051–1059

```
1057 Вызывает FilterIntermittentPositionKeys(PositionTracks, StartIndex, Interval)
1058 Вызывает FilterIntermittentRotationKeys(RotationTracks, StartIndex, Interval)
```

<a id="sym-1313062"></a>

## UAnimCompress::SeparateRawDataIntoTracks

Source/Runtime/Engine/Private/Animation/AnimCompress.cpp, строка 1062 · function

```
void UAnimCompress::SeparateRawDataIntoTracks(const TArray<FRawAnimSequenceTrack> & RawAnimData,float SequenceLength,TArray<FTranslationTrack> & OutTranslationData,TArray<FRotationTrack> & OutRotationData,TArray<FScaleTrack> & OutScaleData)
```

AST · строки 1062–1190

```
1069 Объявляет — const int32 NumTracks = RawAnimData.Num();
1071 Вызывает OutTranslationData.Reset( NumTracks )
1072 Вызывает OutRotationData.Reset( NumTracks )
1073 Вызывает OutScaleData.Reset( NumTracks )
1074 Вызывает OutTranslationData.SetNumZeroed( NumTracks )
1075 Вызывает OutRotationData.SetNumZeroed( NumTracks )
1076 Вызывает OutScaleData.SetNumZeroed( NumTracks )
1079 Объявляет — bool bCompressScaleKeys = false;
1081 Цикл — for ( int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex )
1083   Объявляет — const FRawAnimSequenceTrack& RawTrack = RawAnimData[TrackIndex];
1084   Объявляет — FTranslationTrack& TranslationTrack = OutTranslationData[TrackIndex];
1085   Объявляет — FRotationTrack& RotationTrack = OutRotationData[TrackIndex];
1086   Объявляет — FScaleTrack& ScaleTrack = OutScaleData[TrackIndex];
1088   Объявляет — const int32 PrevNumPosKeys = RawTrack.PosKeys.Num();
1089   Объявляет — const int32 PrevNumRotKeys = RawTrack.RotKeys.Num();
1090   Объявляет — const bool bHasScale = (RawTrack.ScaleKeys.Num() != 0);
1091   Обновляет bCompressScaleKeys операцией |= с bHasScale
1094   Если ( PrevNumPosKeys == 0 || PrevNumRotKeys == 0 )
1096     Переходит к следующей итерации — continue;
1100   Записывает в TranslationTrack.PosKeys значение RawTrack.PosKeys
1103   Записывает в RotationTrack.RotKeys значение RawTrack.RotKeys
1106   Объявляет — const int32 NumPosKeys = TranslationTrack.PosKeys.Num();
1107   Вызывает TranslationTrack.Times.SetNumUninitialized(NumPosKeys)
1108   Если ( NumPosKeys > 1 )
1110     Объявляет — const float PosFrameInterval = SequenceLength / static_cast<float>(NumPosKeys-1);
1111     Цикл — for ( int32 PosIndex = 0; PosIndex < NumPosKeys; ++PosIndex )
1113       Записывает в TranslationTrack.Times[PosIndex] значение PosIndex * PosFrameInterval
1116   Иначе
1118     Записывает в TranslationTrack.Times[0] значение 0.f
1122   Объявляет — const int32 NumRotKeys = RotationTrack.RotKeys.Num();
1123   Вызывает RotationTrack.Times.SetNumUninitialized(NumRotKeys)
1124   Если ( NumRotKeys > 1 )
1127     Если (NumRotKeys == NumPosKeys)
1129       Записывает в RotationTrack.Times значение TranslationTrack.Times
1131     Иначе
1133       Объявляет — const float RotFrameInterval = SequenceLength / static_cast<float>(NumRotKeys-1);
1134       Цикл — for ( int32 RotIndex = 0; RotIndex < NumRotKeys; ++RotIndex )
1136         Записывает в RotationTrack.Times[RotIndex] значение RotIndex * RotFrameInterval
1141   Иначе
1143     Записывает в RotationTrack.Times[0] значение 0.f
1146   Если (bHasScale)
1149     Записывает в ScaleTrack.ScaleKeys значение RawTrack.ScaleKeys
1151     Объявляет — const int32 NumScaleKeys = ScaleTrack.ScaleKeys.Num();
1152     Вызывает ScaleTrack.Times.SetNumUninitialized(NumScaleKeys)
1153     Если ( NumScaleKeys > 1 )
1156       Если (NumScaleKeys == NumPosKeys)
1158         Записывает в ScaleTrack.Times значение TranslationTrack.Times
1160       Иначе
1162         Объявляет — const float ScaleFrameInterval = SequenceLength / static_cast<float>(NumScaleKeys-1);
1163         Цикл — for ( int32 ScaleIndex = 0; ScaleIndex < NumScaleKeys; ++ScaleIndex )
1165           Записывает в ScaleTrack.Times[ScaleIndex] значение ScaleIndex * ScaleFrameInterval
1169     Иначе
1171       Записывает в ScaleTrack.Times[0] значение 0.f
1176   Вызывает TranslationTrack.PosKeys.Shrink()
1177   Вызывает TranslationTrack.Times.Shrink()
1178   Вызывает RotationTrack.RotKeys.Shrink()
1179   Вызывает RotationTrack.Times.Shrink()
1180   Вызывает ScaleTrack.ScaleKeys.Shrink()
1181   Вызывает ScaleTrack.Times.Shrink()
1186 Если (!bCompressScaleKeys)
1188   Вызывает OutScaleData.Empty()
```

<a id="sym-1313063"></a>

## UAnimCompress_BitwiseCompressOnly::UAnimCompress_BitwiseCompressOnly

Source/Runtime/Engine/Private/Animation/AnimCompress_BitwiseCompressOnly.cpp, строка 12 · function

```
UAnimCompress_BitwiseCompressOnly::UAnimCompress_BitwiseCompressOnly(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в Description значение TEXT("Bitwise Compress Only")
```

<a id="sym-1313064"></a>

## UAnimCompress_BitwiseCompressOnly::DoReduction

Source/Runtime/Engine/Private/Animation/AnimCompress_BitwiseCompressOnly.cpp, строка 19 · function

```
bool UAnimCompress_BitwiseCompressOnly::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

AST · строки 19–54

```
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — TArray<FTranslationTrack> TranslationData;
24   Объявляет — TArray<FRotationTrack> RotationData;
25   Объявляет — TArray<FScaleTrack> ScaleData;
26   Вызывает SeparateRawDataIntoTracks( CompressibleAnimData.RawAnimationData, CompressibleAnimData.SequenceLength, TranslationData, RotationData, ScaleData )
29   Вызывает FilterTrivialKeys(TranslationData, RotationData, ScaleData, TRANSLATION_ZEROING_THRESHOLD, QUATERNION_ZEROING_THRESHOLD, SCALE_ZEROING_THRESHOLD)
32   Объявляет — FUECompressedAnimDataMutable& AnimData = static_cast<FUECompressedAnimDataMutable&>(*OutResult.AnimData);
33   Записывает в AnimData.KeyEncodingFormat значение AKF_ConstantKeyLerp
34   Записывает в AnimData.RotationCompressionFormat значение RotationCompressionFormat
35   Записывает в AnimData.TranslationCompressionFormat значение TranslationCompressionFormat
36   Записывает в AnimData.ScaleCompressionFormat значение ScaleCompressionFormat
37   Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
40   Вызывает BitwiseCompressAnimationTracks( CompressibleAnimData, OutResult, static_cast<AnimationCompressionFormat>(TranslationCompressionFormat), static_cast<AnimationCompressionFormat>(RotationCompressionFormat), static_cast<AnimationCompressionFormat>(ScaleCompressionFormat), TranslationData, RotationData, ScaleData)
51   Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
53 Возвращает true
```

<a id="sym-1313065"></a>

## UAnimCompress_LeastDestructive::UAnimCompress_LeastDestructive

Source/Runtime/Engine/Private/Animation/AnimCompress_LeastDestructive.cpp, строка 11 · function

```
UAnimCompress_LeastDestructive::UAnimCompress_LeastDestructive(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в Description значение TEXT("Least Destructive")
15 Записывает в TranslationCompressionFormat значение ACF_None
16 Записывает в RotationCompressionFormat значение ACF_Float96NoW
```

<a id="sym-1313066"></a>

## FPerTrackCompressor::Reset

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 65 · function

```
void FPerTrackCompressor::Reset()
```

AST · строки 65–73

```
67 Записывает в MaxError значение 0.0f
68 Записывает в SumError значение 0.0
69 Записывает в bReallyNeedsFrameTable значение false
70 Записывает в ActualCompressionMode значение ACF_None
71 Записывает в ActualKeyFlags значение 0
72 Вызывает CompressedBytes.Reset()
```

<a id="sym-1313067"></a>

## FPerTrackCompressor::MakeHeader

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 84 · function

```
int32 FPerTrackCompressor::MakeHeader(const int32 NumKeys,const AnimationCompressionFormat KeyFormat,const int32 KeyFlags)
```

AST · строки 84–89

```
86 Записывает в ActualCompressionMode значение KeyFormat
87 Записывает в ActualKeyFlags значение KeyFlags
88 Возвращает FAnimationCompression_PerTrackUtils::MakeHeader(NumKeys, (int32)KeyFormat, KeyFlags, bReallyNeedsFrameTable)
```

<a id="sym-1313068"></a>

## FPerTrackCompressor::PadOutputStream

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 92 · function

```
void FPerTrackCompressor::PadOutputStream()
```

AST · строки 92–101

```
94 Объявляет — const uint8 PadSentinel = 85;
96 Объявляет — const int32 PadLength = Align(CompressedBytes.Num(), 4) - CompressedBytes.Num();
97 Цикл — for (int32 i = 0; i < PadLength; ++i)
99   Вызывает CompressedBytes.Add(PadSentinel)
```

<a id="sym-1313069"></a>

## FPerTrackCompressor::AppendBytes

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 104 · function

```
void FPerTrackCompressor::AppendBytes(const void * Data,int32 Length)
```

AST · строки 104–108

```
106 Объявляет — const int32 Offset = CompressedBytes.AddUninitialized(Length);
107 Вызывает FMemory::Memcpy(CompressedBytes.GetData() + Offset, Data, Length)
```

<a id="sym-1313070"></a>

## FPerTrackCompressor::CompressTranslation_Identity

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 110 · function

```
void FPerTrackCompressor::CompressTranslation_Identity(const FTranslationTrack & TranslationData)
```

AST · строки 110–123

```
113 Объявляет — const int32 NumKeys = TranslationData.PosKeys.Num();
114 Цикл — for (int32 i = 0; i < NumKeys; ++i)
116   Объявляет — float Error = TranslationData.PosKeys[i].Size();
117   Записывает в MaxError значение FMath::Max(MaxError, Error)
118   Обновляет SumError операцией += с Error
120 Записывает в ActualCompressionMode значение ACF_Identity
```

<a id="sym-1313071"></a>

## FPerTrackCompressor::CompressTranslation_16_16_16

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 125 · function

```
void FPerTrackCompressor::CompressTranslation_16_16_16(const FTranslationTrack & TranslationData,float ZeroingThreshold)
```

AST · строки 125–180

```
127 Объявляет — const int32 NumKeys = TranslationData.PosKeys.Num();
130 Объявляет — const FBox3f KeyBounds(TranslationData.PosKeys.GetData(), NumKeys);
131 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
132 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
133 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
135 Если (!bHasX && !bHasY && !bHasZ)
138   Вызывает CompressTranslation_Identity(TranslationData)
139   Завершает вызов без значения
143 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_Fixed48NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
144 Вызывает AppendBytes(&Header, sizeof(Header))
147 Цикл — for (int32 i = 0; i < NumKeys; ++i)
149   Объявляет — const FVector3f& V = TranslationData.PosKeys[i];
151   Объявляет — uint16 X = 0;
152   Объявляет — uint16 Y = 0;
153   Объявляет — uint16 Z = 0;
155   Если (bHasX)
157     Записывает в X значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.X, AnimationCompressionUtils::LogScale)
158     Вызывает AppendBytes(&X, sizeof(X))
160   Если (bHasY)
162     Записывает в Y значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.Y, AnimationCompressionUtils::LogScale)
163     Вызывает AppendBytes(&Y, sizeof(Y))
165   Если (bHasZ)
167     Записывает в Z значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.Z, AnimationCompressionUtils::LogScale)
168     Вызывает AppendBytes(&Z, sizeof(Z))
171   Объявляет — const FVector3f DecompressedV( bHasX ? FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(X) : 0.0f, bHasY ? FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(Y) : 0.0f, bHasZ ? FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(Z) : 0.0f);
176   Объявляет — const float Error = (V - DecompressedV).Size();
177   Записывает в MaxError значение FMath::Max(MaxError, Error)
178   Обновляет SumError операцией += с Error
```

<a id="sym-1313072"></a>

## FPerTrackCompressor::CompressTranslation_Uncompressed

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 182 · function

```
void FPerTrackCompressor::CompressTranslation_Uncompressed(const FTranslationTrack & TranslationData,float ZeroingThreshold)
```

AST · строки 182–224

```
184 Объявляет — const int32 NumKeys = TranslationData.PosKeys.Num();
187 Объявляет — const FBox3f KeyBounds(TranslationData.PosKeys.GetData(), NumKeys);
188 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
189 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
190 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
192 Если ( !bHasX && !bHasY && !bHasZ )
195   Вызывает CompressTranslation_Identity(TranslationData)
196   Завершает вызов без значения
200 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_Float96NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
201 Вызывает AppendBytes(&Header, sizeof(Header))
204 Цикл — for (int32 i = 0; i < NumKeys; ++i)
206   Объявляет — const FVector3f& V = TranslationData.PosKeys[i];
207   Если ( bHasX )
209     Вызывает AppendBytes(&(V.X), sizeof(float))
211   Если ( bHasY )
213     Вызывает AppendBytes(&(V.Y), sizeof(float))
215   Если ( bHasZ )
217     Вызывает AppendBytes(&(V.Z), sizeof(float))
222 Записывает в MaxError значение 0.0f
223 Записывает в SumError значение 0.0
```

<a id="sym-1313073"></a>

## FPerTrackCompressor::CompressTranslation_10_11_11

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 228 · function

```
void FPerTrackCompressor::CompressTranslation_10_11_11(const FTranslationTrack & TranslationData,float ZeroingThreshold)
```

AST · строки 228–304

```
230 Объявляет — const int32 NumKeys = TranslationData.PosKeys.Num();
233 Объявляет — const FBox3f KeyBounds(TranslationData.PosKeys.GetData(), NumKeys);
234 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
235 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
236 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
238 Если (!bHasX && !bHasY && !bHasZ)
241   Вызывает CompressTranslation_Identity(TranslationData)
242   Завершает вызов без значения
246 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_IntervalFixed32NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
247 Вызывает AppendBytes(&Header, sizeof(Header))
250 Объявляет — float Mins[3];
251 Объявляет — float Ranges[3];
252 Объявляет — FVector3f Range(KeyBounds.Max - KeyBounds.Min);
253 Записывает в Mins[0] значение KeyBounds.Min.X
254 Записывает в Mins[1] значение KeyBounds.Min.Y
255 Записывает в Mins[2] значение KeyBounds.Min.Z
256 Записывает в Ranges[0] значение Range.X
257 Записывает в Ranges[1] значение Range.Y
258 Записывает в Ranges[2] значение Range.Z
259 Если (bHasX)
261   Вызывает AppendBytes(Mins + 0, sizeof(float))
262   Вызывает AppendBytes(Ranges + 0, sizeof(float))
264 Иначе
266   Записывает в Ranges[0] значение Mins[0] = 0.0f
269 Если (bHasY)
271   Вызывает AppendBytes(Mins + 1, sizeof(float))
272   Вызывает AppendBytes(Ranges + 1, sizeof(float))
274 Иначе
276   Записывает в Ranges[1] значение Mins[1] = 0.0f
279 Если (bHasZ)
281   Вызывает AppendBytes(Mins + 2, sizeof(float))
282   Вызывает AppendBytes(Ranges + 2, sizeof(float))
284 Иначе
286   Записывает в Ranges[2] значение Mins[2] = 0.0f
290 Цикл — for (int32 i = 0; i < NumKeys; ++i)
292   Объявляет — const FVector3f& V = TranslationData.PosKeys[i];
293   Объявляет — const FVectorIntervalFixed32NoW Compressor(V, Mins, Ranges);
294   Вызывает AppendBytes(&Compressor, sizeof(Compressor))
297   Объявляет — FVector3f DecompressedV;
298   Вызывает Compressor.ToVector(DecompressedV, Mins, Ranges)
300   Объявляет — const float Error = (DecompressedV - V).Size();
301   Записывает в MaxError значение FMath::Max(MaxError, Error)
302   Обновляет SumError операцией += с Error
```

<a id="sym-1313074"></a>

## FPerTrackCompressor::CalculateQuatACF96Bounds

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 307 · function

```
FBox FPerTrackCompressor::CalculateQuatACF96Bounds(const UE::Math::TQuat<T> * Points,int32 NumPoints)
```

AST · строки 307–320

```
309 Объявляет — FBox Results(ForceInitToZero);
311 Цикл — for (int32 i = 0; i < NumPoints; ++i)
313   Объявляет — const FQuatFloat96NoW Converter(Points[i]);
315   Обновляет Results операцией += с FVector(Converter.X, Converter.Y, Converter.Z)
319 Возвращает Results
```

<a id="sym-1313075"></a>

## FPerTrackCompressor::CompressRotation_Identity

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 322 · function

```
void FPerTrackCompressor::CompressRotation_Identity(const FRotationTrack & RotationData)
```

AST · строки 322–335

```
325 Объявляет — const int32 NumKeys = RotationData.RotKeys.Num();
326 Цикл — for (int32 i = 0; i < NumKeys; ++i)
328   Объявляет — const float Error = FQuat4f::ErrorAutoNormalize(RotationData.RotKeys[i], FQuat4f::Identity);
329   Записывает в MaxError значение FMath::Max(MaxError, Error)
330   Обновляет SumError операцией += с Error
332 Записывает в ActualCompressionMode значение ACF_Identity
```

<a id="sym-1313076"></a>

## FPerTrackCompressor::InnerCompressRotation

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 338 · function

```
void FPerTrackCompressor::InnerCompressRotation(const FRotationTrack & RotationData)
```

AST · строки 338–360

```
341 Объявляет — const int32 NumKeys = RotationData.RotKeys.Num();
342 Цикл — for (int32 i = 0; i < NumKeys; ++i)
344   Объявляет — const FQuat4f& Q = RotationData.RotKeys[i];
345   Вызывает check(Q.IsNormalized())
348   Объявляет — const CompressorType Compressor(Q);
349   Вызывает AppendBytes(&Compressor, sizeof(Compressor))
352   Объявляет — FQuat4f DecompressedQ;
353   Вызывает Compressor.ToQuat(DecompressedQ)
355   Вызывает check(DecompressedQ.IsNormalized())
356   Объявляет — const float Error = FQuat4f::ErrorAutoNormalize(Q, DecompressedQ);
357   Записывает в MaxError значение FMath::Max(MaxError, Error)
358   Обновляет SumError операцией += с Error
```

<a id="sym-1313077"></a>

## FPerTrackCompressor::CompressRotation_Uncompressed

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 363 · function

```
void FPerTrackCompressor::CompressRotation_Uncompressed(const FRotationTrack & RotationData)
```

AST · строки 363–373

```
365 Объявляет — const int32 NumKeys = RotationData.RotKeys.Num();
368 Объявляет — int32 Header = MakeHeader(NumKeys, ACF_Float96NoW, 7);
369 Вызывает AppendBytes(&Header, sizeof(Header))
372 Вызывает InnerCompressRotation<FQuatFloat96NoW>(RotationData)
```

<a id="sym-1313078"></a>

## FPerTrackCompressor::CompressRotation_16_16_16

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 375 · function

```
void FPerTrackCompressor::CompressRotation_16_16_16(const FRotationTrack & RotationData,float ZeroingThreshold)
```

AST · строки 375–461

```
377 Объявляет — const int32 NumKeys = RotationData.RotKeys.Num();
380 Объявляет — const FBox KeyBounds = CalculateQuatACF96Bounds(RotationData.RotKeys.GetData(), NumKeys);
381 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
382 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
383 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
385 Если (!bHasX && !bHasY && !bHasZ)
388   Вызывает CompressRotation_Identity(RotationData)
389   Завершает вызов без значения
394 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_Fixed48NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
395 Вызывает AppendBytes(&Header, sizeof(Header))
398 Цикл — for (int32 i = 0; i < NumKeys; ++i)
400   Объявляет — const FQuat4f& Q = RotationData.RotKeys[i];
402   Объявляет — FQuat4f QRenorm(Q);
403   Если (!bHasX)
405     Записывает в QRenorm.X значение 0
407   Если (!bHasY)
409     Записывает в QRenorm.Y значение 0
411   Если (!bHasZ)
413     Записывает в QRenorm.Z значение 0
415   Вызывает QRenorm.Normalize()
417   Объявляет — const FQuatFloat96NoW V(QRenorm);
419   Объявляет — uint16 X = 0;
420   Объявляет — uint16 Y = 0;
421   Объявляет — uint16 Z = 0;
423   Если (bHasX)
425     Записывает в X значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.X)
426     Вызывает AppendBytes(&X, sizeof(X))
428   Если (bHasY)
430     Записывает в Y значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.Y)
431     Вызывает AppendBytes(&Y, sizeof(Y))
433   Если (bHasZ)
435     Записывает в Z значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.Z)
436     Вызывает AppendBytes(&Z, sizeof(Z))
439   Объявляет — FQuatFloat96NoW Decompressor;
440   Записывает в Decompressor.X значение bHasX ? FAnimationCompression_PerTrackUtils::DecompressFixed16<0>(X) : 0.0f
441   Записывает в Decompressor.Y значение bHasY ? FAnimationCompression_PerTrackUtils::DecompressFixed16<0>(Y) : 0.0f
442   Записывает в Decompressor.Z значение bHasZ ? FAnimationCompression_PerTrackUtils::DecompressFixed16<0>(Z) : 0.0f
444   Объявляет — FQuat4f DecompressedQ;
445   Вызывает Decompressor.ToQuat(DecompressedQ)
447   Если (!DecompressedQ.IsNormalized())
449     Вызывает UE_LOGF(LogAnimationCompression, Log, "Error: Loss of normalization!")
450     Вызывает UE_LOGF(LogAnimationCompression, Log, "  Track: %i, Key: %i", 0, i)
451     Вызывает UE_LOGF(LogAnimationCompression, Log, "  Q : %ls", *Q.ToString())
452     Вызывает UE_LOGF(LogAnimationCompression, Log, "  Q': %ls", *DecompressedQ.ToString())
453     Вызывает UE_LOGF(LogAnimationCompression, Log, " XYZ: %i, %i, %i", X, Y, Z)
456   Вызывает check(DecompressedQ.IsNormalized())
457   Объявляет — const float Error = FQuat4f::ErrorAutoNormalize(Q, DecompressedQ);
458   Записывает в MaxError значение FMath::Max(MaxError, Error)
459   Обновляет SumError операцией += с Error
```

<a id="sym-1313079"></a>

## FPerTrackCompressor::CompressRotation_11_11_10

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 463 · function

```
void FPerTrackCompressor::CompressRotation_11_11_10(const FRotationTrack & RotationData,float ZeroingThreshold)
```

AST · строки 463–569

```
465 Объявляет — const int32 NumKeys = RotationData.RotKeys.Num();
468 Объявляет — const FBox KeyBounds = CalculateQuatACF96Bounds(RotationData.RotKeys.GetData(), NumKeys);
469 Объявляет — FVector3f Range(KeyBounds.Max - KeyBounds.Min);
471 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
472 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
473 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
475 Если ((!bHasX && !bHasY && !bHasZ) || (Range.SizeSquared() > 16.0f))
479   Вызывает CompressRotation_Identity(RotationData)
480   Завершает вызов без значения
484 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_IntervalFixed32NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
485 Вызывает AppendBytes(&Header, sizeof(Header))
488 Объявляет — float Mins[3];
489 Объявляет — float Ranges[3];
490 Записывает в Mins[0] значение KeyBounds.Min.X
491 Записывает в Mins[1] значение KeyBounds.Min.Y
492 Записывает в Mins[2] значение KeyBounds.Min.Z
493 Записывает в Ranges[0] значение Range.X
494 Записывает в Ranges[1] значение Range.Y
495 Записывает в Ranges[2] значение Range.Z
496 Если (bHasX)
498   Вызывает AppendBytes(Mins + 0, sizeof(float))
499   Вызывает AppendBytes(Ranges + 0, sizeof(float))
501 Иначе
503   Записывает в Ranges[0] значение Mins[0] = 0.0f
506 Если (bHasY)
508   Вызывает AppendBytes(Mins + 1, sizeof(float))
509   Вызывает AppendBytes(Ranges + 1, sizeof(float))
511 Иначе
513   Записывает в Ranges[1] значение Mins[1] = 0.0f
516 Если (bHasZ)
518   Вызывает AppendBytes(Mins + 2, sizeof(float))
519   Вызывает AppendBytes(Ranges + 2, sizeof(float))
521 Иначе
523   Записывает в Ranges[2] значение Mins[2] = 0.0f
527 Цикл — for (int32 i = 0; i < NumKeys; ++i)
529   Объявляет — const FQuat4f& Q = RotationData.RotKeys[i];
531   Объявляет — FQuat4f QRenorm(Q);
532   Если (!bHasX)
534     Записывает в QRenorm.X значение 0
536   Если (!bHasY)
538     Записывает в QRenorm.Y значение 0
540   Если (!bHasZ)
542     Записывает в QRenorm.Z значение 0
544   Вызывает QRenorm.Normalize()
548   Объявляет — const FQuatIntervalFixed32NoW Compressor(QRenorm, Mins, Ranges);
549   Вызывает AppendBytes(&Compressor, sizeof(Compressor))
552   Объявляет — FQuat4f DecompressedQ;
553   Вызывает Compressor.ToQuat(DecompressedQ, Mins, Ranges)
555   Если (!DecompressedQ.IsNormalized())
557     Вызывает UE_LOGF(LogAnimationCompression, Log, "Error: Loss of normalization!")
558     Вызывает UE_LOGF(LogAnimationCompression, Log, "  Track: %i, Key: %i", 0, i)
559     Вызывает UE_LOGF(LogAnimationCompression, Log, "  Q : %ls", *Q.ToString())
560     Вызывает UE_LOGF(LogAnimationCompression, Log, "  Q': %ls", *DecompressedQ.ToString())
561     Вызывает UE_LOGF(LogAnimationCompression, Log, " XYZ: %f, %f, %f, %f", QRenorm.X, QRenorm.Y, QRenorm.Z, QRenorm.W)
562     Вызывает UE_LOGF(LogAnimationCompression, Log, " Mins(%f, %f, %f)   Maxs(%f, %f,%f)", KeyBounds.Min.X, KeyBounds.Min.Y, KeyBounds.Min.Z, KeyBounds.Max.X, KeyBounds.Max.Y, KeyBounds.Max.Z)
564   Вызывает check(DecompressedQ.IsNormalized())
565   Объявляет — const float Error = FQuat4f::ErrorAutoNormalize(Q, DecompressedQ);
566   Записывает в MaxError значение FMath::Max(MaxError, Error)
567   Обновляет SumError операцией += с Error
```

<a id="sym-1313080"></a>

## FPerTrackCompressor::CompressRotation_Fixed32

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 571 · function

```
void FPerTrackCompressor::CompressRotation_Fixed32(const FRotationTrack & RotationData)
```

AST · строки 571–580

```
574 Объявляет — const int32 NumKeys = RotationData.RotKeys.Num();
575 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_Fixed32NoW, 7);
576 Вызывает AppendBytes(&Header, sizeof(Header))
579 Вызывает InnerCompressRotation<FQuatFixed32NoW>(RotationData)
```

<a id="sym-1313081"></a>

## FPerTrackCompressor::CompressRotation_Float32

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 582 · function

```
void FPerTrackCompressor::CompressRotation_Float32(const FRotationTrack & RotationData)
```

AST · строки 582–591

```
585 Объявляет — const int32 NumKeys = RotationData.RotKeys.Num();
586 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_Float32NoW, 7);
587 Вызывает AppendBytes(&Header, sizeof(Header))
590 Вызывает InnerCompressRotation<FQuatFloat32NoW>(RotationData)
```

<a id="sym-1313082"></a>

## FPerTrackCompressor::CompressScale_Identity

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 593 · function

```
void FPerTrackCompressor::CompressScale_Identity(const FScaleTrack & ScaleData)
```

AST · строки 593–606

```
596 Объявляет — const int32 NumKeys = ScaleData.ScaleKeys.Num();
597 Цикл — for (int32 i = 0; i < NumKeys; ++i)
599   Объявляет — float Error = ScaleData.ScaleKeys[i].Size();
600   Записывает в MaxError значение FMath::Max(MaxError, Error)
601   Обновляет SumError операцией += с Error
603 Записывает в ActualCompressionMode значение ACF_Identity
```

<a id="sym-1313083"></a>

## FPerTrackCompressor::CompressScale_16_16_16

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 608 · function

```
void FPerTrackCompressor::CompressScale_16_16_16(const FScaleTrack & ScaleData,float ZeroingThreshold)
```

AST · строки 608–663

```
610 Объявляет — const int32 NumKeys = ScaleData.ScaleKeys.Num();
613 Объявляет — const FBox3f KeyBounds(ScaleData.ScaleKeys.GetData(), NumKeys);
614 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
615 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
616 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
618 Если (!bHasX && !bHasY && !bHasZ)
621   Вызывает CompressScale_Identity(ScaleData)
622   Завершает вызов без значения
626 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_Fixed48NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
627 Вызывает AppendBytes(&Header, sizeof(Header))
630 Цикл — for (int32 i = 0; i < NumKeys; ++i)
632   Объявляет — const FVector3f& V = ScaleData.ScaleKeys[i];
634   Объявляет — uint16 X = 0;
635   Объявляет — uint16 Y = 0;
636   Объявляет — uint16 Z = 0;
638   Если (bHasX)
640     Записывает в X значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.X, AnimationCompressionUtils::LogScale)
641     Вызывает AppendBytes(&X, sizeof(X))
643   Если (bHasY)
645     Записывает в Y значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.Y, AnimationCompressionUtils::LogScale)
646     Вызывает AppendBytes(&Y, sizeof(Y))
648   Если (bHasZ)
650     Записывает в Z значение FAnimationCompression_PerTrackUtils::CompressFixed16(V.Z, AnimationCompressionUtils::LogScale)
651     Вызывает AppendBytes(&Z, sizeof(Z))
654   Объявляет — const FVector3f DecompressedV( bHasX ? FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(X) : 0.0f, bHasY ? FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(Y) : 0.0f, bHasZ ? FAnimationCompression_PerTrackUtils::DecompressFixed16<AnimationCompressionUtils::LogScale>(Z) : 0.0f);
659   Объявляет — const float Error = (V - DecompressedV).Size();
660   Записывает в MaxError значение FMath::Max(MaxError, Error)
661   Обновляет SumError операцией += с Error
```

<a id="sym-1313084"></a>

## FPerTrackCompressor::CompressScale_Uncompressed

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 665 · function

```
void FPerTrackCompressor::CompressScale_Uncompressed(const FScaleTrack & ScaleData,float ZeroingThreshold)
```

AST · строки 665–707

```
667 Объявляет — const int32 NumKeys = ScaleData.ScaleKeys.Num();
670 Объявляет — const FBox3f KeyBounds(ScaleData.ScaleKeys.GetData(), NumKeys);
671 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
672 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
673 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
675 Если ( !bHasX && !bHasY && !bHasZ )
678   Вызывает CompressScale_Identity(ScaleData)
679   Завершает вызов без значения
683 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_Float96NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
684 Вызывает AppendBytes(&Header, sizeof(Header))
687 Цикл — for (int32 i = 0; i < NumKeys; ++i)
689   Объявляет — const FVector3f& V = ScaleData.ScaleKeys[i];
690   Если ( bHasX )
692     Вызывает AppendBytes(&(V.X), sizeof(float))
694   Если ( bHasY )
696     Вызывает AppendBytes(&(V.Y), sizeof(float))
698   Если ( bHasZ )
700     Вызывает AppendBytes(&(V.Z), sizeof(float))
705 Записывает в MaxError значение 0.0f
706 Записывает в SumError значение 0.0
```

<a id="sym-1313085"></a>

## FPerTrackCompressor::CompressScale_10_11_11

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 711 · function

```
void FPerTrackCompressor::CompressScale_10_11_11(const FScaleTrack & ScaleData,float ZeroingThreshold)
```

AST · строки 711–787

```
713 Объявляет — const int32 NumKeys = ScaleData.ScaleKeys.Num();
716 Объявляет — const FBox3f KeyBounds(ScaleData.ScaleKeys.GetData(), NumKeys);
717 Объявляет — const bool bHasX = (FMath::Abs(KeyBounds.Max.X) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.X) >= ZeroingThreshold);
718 Объявляет — const bool bHasY = (FMath::Abs(KeyBounds.Max.Y) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Y) >= ZeroingThreshold);
719 Объявляет — const bool bHasZ = (FMath::Abs(KeyBounds.Max.Z) >= ZeroingThreshold) || (FMath::Abs(KeyBounds.Min.Z) >= ZeroingThreshold);
721 Если (!bHasX && !bHasY && !bHasZ)
724   Вызывает CompressScale_Identity(ScaleData)
725   Завершает вызов без значения
729 Объявляет — const int32 Header = MakeHeader(NumKeys, ACF_IntervalFixed32NoW, (bHasX ? 1 : 0) | ((bHasY ? 1 : 0)<<1) | ((bHasZ ? 1 : 0)<<2));
730 Вызывает AppendBytes(&Header, sizeof(Header))
733 Объявляет — float Mins[3];
734 Объявляет — float Ranges[3];
735 Объявляет — FVector3f Range(KeyBounds.Max - KeyBounds.Min);
736 Записывает в Mins[0] значение KeyBounds.Min.X
737 Записывает в Mins[1] значение KeyBounds.Min.Y
738 Записывает в Mins[2] значение KeyBounds.Min.Z
739 Записывает в Ranges[0] значение Range.X
740 Записывает в Ranges[1] значение Range.Y
741 Записывает в Ranges[2] значение Range.Z
742 Если (bHasX)
744   Вызывает AppendBytes(Mins + 0, sizeof(float))
745   Вызывает AppendBytes(Ranges + 0, sizeof(float))
747 Иначе
749   Записывает в Ranges[0] значение Mins[0] = 0.0f
752 Если (bHasY)
754   Вызывает AppendBytes(Mins + 1, sizeof(float))
755   Вызывает AppendBytes(Ranges + 1, sizeof(float))
757 Иначе
759   Записывает в Ranges[1] значение Mins[1] = 0.0f
762 Если (bHasZ)
764   Вызывает AppendBytes(Mins + 2, sizeof(float))
765   Вызывает AppendBytes(Ranges + 2, sizeof(float))
767 Иначе
769   Записывает в Ranges[2] значение Mins[2] = 0.0f
773 Цикл — for (int32 i = 0; i < NumKeys; ++i)
775   Объявляет — const FVector3f& V = ScaleData.ScaleKeys[i];
776   Объявляет — const FVectorIntervalFixed32NoW Compressor(V, Mins, Ranges);
777   Вызывает AppendBytes(&Compressor, sizeof(Compressor))
780   Объявляет — FVector3f DecompressedV;
781   Вызывает Compressor.ToVector(DecompressedV, Mins, Ranges)
783   Объявляет — const float Error = (DecompressedV - V).Size();
784   Записывает в MaxError значение FMath::Max(MaxError, Error)
785   Обновляет SumError операцией += с Error
```

<a id="sym-1313086"></a>

## FPerTrackCompressor::EmitKeyToFrameTable

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 791 · function

```
void FPerTrackCompressor::EmitKeyToFrameTable(int32 NumFrames,float FramesPerSecond,const TArray<float> & Times)
```

AST · строки 791–805

```
793 Вызывает PadOutputStream()
796 Объявляет — const int32 NumKeys = Times.Num();
797 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
800   Объявляет — FrameIndexType FrameIndex = (FrameIndexType)FMath::Clamp(FMath::TruncToInt((Times[KeyIndex] * FramesPerSecond) + 0.5f), 0, NumFrames - 1);
801   Вызывает AppendBytes(&FrameIndex, sizeof(FrameIndexType))
804 Вызывает PadOutputStream()
```

<a id="sym-1313087"></a>

## FPerTrackCompressor::ProcessKeyToFrameTable

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 808 · function

```
void FPerTrackCompressor::ProcessKeyToFrameTable(const FPerTrackParams & Params,const TArray<float> & FrameTimes)
```

AST · строки 808–825

```
810 Если (bReallyNeedsFrameTable && (CompressedBytes.Num() > 0))
812   Объявляет — const int32 NumFrames = Params.NumberOfKeys;
813   Объявляет — const float SequenceLength = Params.SequenceLength;
814   Объявляет — const float FramesPerSecond = (NumFrames - 1) / SequenceLength;
816   Если (NumFrames <= 0xFF)
818     Вызывает EmitKeyToFrameTable<uint8>(NumFrames, FramesPerSecond, FrameTimes)
820   Иначе
822     Вызывает EmitKeyToFrameTable<uint16>(NumFrames, FramesPerSecond, FrameTimes)
```

<a id="sym-1313088"></a>

## FPerTrackCompressor::FPerTrackCompressor

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 829 · function

```
FPerTrackCompressor::FPerTrackCompressor(int32 InCompressionType,const FTranslationTrack & TranslationData,const FPerTrackParams & Params)
```

AST · строки 829–863

```
831 Вызывает Reset()
832 Записывает в bReallyNeedsFrameTable значение Params.bIncludeKeyTable && (TranslationData.PosKeys.Num() > 1) && (TranslationData.PosKeys.Num() < Params.NumberOfKeys)
834 Объявляет — const int32 MaxSize = TranslationData.Times.Num() * sizeof(FVector3f);
835 Вызывает CompressedBytes.Reset(MaxSize)
837 Выбор ветви — switch (InCompressionType)
839   Ветка ACF_Identity
840     Вызывает CompressTranslation_Identity(TranslationData)
841     Выходит из ближайшего цикла или switch — break;
842   Ветка ACF_None
843   Ветка ACF_Float96NoW
844     Вызывает CompressTranslation_Uncompressed(TranslationData, Params.MaxZeroingThreshold)
845     Выходит из ближайшего цикла или switch — break;
846   Ветка ACF_Fixed48NoW
847     Вызывает CompressTranslation_16_16_16(TranslationData, Params.MaxZeroingThreshold)
848     Выходит из ближайшего цикла или switch — break;
849   Ветка ACF_IntervalFixed32NoW
850     Вызывает CompressTranslation_10_11_11(TranslationData, Params.MaxZeroingThreshold)
851     Выходит из ближайшего цикла или switch — break;
855   Ветка default
856     Вызывает UE_LOGF(LogAnimationCompression, Fatal,"Unsupported translation compression format")
857     Выходит из ближайшего цикла или switch — break;
860 Вызывает PadOutputStream()
862 Вызывает ProcessKeyToFrameTable(Params, TranslationData.Times)
```

<a id="sym-1313089"></a>

## FPerTrackCompressor::FPerTrackCompressor

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 866 · function

```
FPerTrackCompressor::FPerTrackCompressor(int32 InCompressionType,const FRotationTrack & RotationData,const FPerTrackParams & Params)
```

AST · строки 866–903

```
868 Вызывает Reset()
869 Записывает в bReallyNeedsFrameTable значение Params.bIncludeKeyTable && (RotationData.RotKeys.Num() > 1) && (RotationData.RotKeys.Num() < Params.NumberOfKeys)
871 Объявляет — const int32 MaxSize = RotationData.Times.Num() * sizeof(FQuat4f);
872 Вызывает CompressedBytes.Reset(MaxSize)
874 Выбор ветви — switch (InCompressionType)
876   Ветка ACF_Identity
877     Вызывает CompressRotation_Identity(RotationData)
878     Выходит из ближайшего цикла или switch — break;
879   Ветка ACF_None
880   Ветка ACF_Float96NoW
881     Вызывает CompressRotation_Uncompressed(RotationData)
882     Выходит из ближайшего цикла или switch — break;
883   Ветка ACF_Fixed48NoW
884     Вызывает CompressRotation_16_16_16(RotationData, Params.MaxZeroingThreshold)
885     Выходит из ближайшего цикла или switch — break;
886   Ветка ACF_IntervalFixed32NoW
887     Вызывает CompressRotation_11_11_10(RotationData, Params.MaxZeroingThreshold)
888     Выходит из ближайшего цикла или switch — break;
889   Ветка ACF_Fixed32NoW
890     Вызывает CompressRotation_Fixed32(RotationData)
891     Выходит из ближайшего цикла или switch — break;
892   Ветка ACF_Float32NoW
893     Вызывает CompressRotation_Float32(RotationData)
894     Выходит из ближайшего цикла или switch — break;
895   Ветка default
896     Вызывает UE_LOGF(LogAnimationCompression, Fatal,"Unsupported rotation compression format")
897     Выходит из ближайшего цикла или switch — break;
900 Вызывает PadOutputStream()
902 Вызывает ProcessKeyToFrameTable(Params, RotationData.Times)
```

<a id="sym-1313090"></a>

## FPerTrackCompressor::FPerTrackCompressor

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 906 · function

```
FPerTrackCompressor::FPerTrackCompressor(int32 InCompressionType,const FScaleTrack & ScaleData,const FPerTrackParams & Params)
```

AST · строки 906–937

```
908 Вызывает Reset()
909 Записывает в bReallyNeedsFrameTable значение Params.bIncludeKeyTable && (ScaleData.ScaleKeys.Num() > 1) && (ScaleData.ScaleKeys.Num() < Params.NumberOfKeys)
911 Выбор ветви — switch (InCompressionType)
913   Ветка ACF_Identity
914     Вызывает CompressScale_Identity(ScaleData)
915     Выходит из ближайшего цикла или switch — break;
916   Ветка ACF_None
917   Ветка ACF_Float96NoW
918     Вызывает CompressScale_Uncompressed(ScaleData, Params.MaxZeroingThreshold)
919     Выходит из ближайшего цикла или switch — break;
920   Ветка ACF_Fixed48NoW
921     Вызывает CompressScale_16_16_16(ScaleData, Params.MaxZeroingThreshold)
922     Выходит из ближайшего цикла или switch — break;
923   Ветка ACF_IntervalFixed32NoW
924     Вызывает CompressScale_10_11_11(ScaleData, Params.MaxZeroingThreshold)
925     Выходит из ближайшего цикла или switch — break;
929   Ветка default
930     Вызывает UE_LOGF(LogAnimationCompression, Fatal,"Unsupported Scale compression format")
931     Выходит из ближайшего цикла или switch — break;
934 Вызывает PadOutputStream()
936 Вызывает ProcessKeyToFrameTable(Params, ScaleData.Times)
```

<a id="sym-1313091"></a>

## UAnimCompress_PerTrackCompression::UAnimCompress_PerTrackCompression

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 940 · function

```
UAnimCompress_PerTrackCompression::UAnimCompress_PerTrackCompression(const FObjectInitializer & ObjectInitializer)
```

AST · строки 940–975

```
941 Инициализирует — : Super(ObjectInitializer)
943 Записывает в Description значение TEXT("Compress each track independently")
944 Записывает в MaxPosDiffBitwise значение 0.007f
945 Записывает в MaxAngleDiffBitwise значение 0.002f
946 Записывает в MaxScaleDiffBitwise значение 0.0007f
947 Записывает в MaxZeroingThreshold значение 0.0002f
948 Записывает в ResampledFramerate значение 15.0f
949 Записывает в bResampleAnimation значение false
950 Записывает в MinKeysForResampling значение 10
951 Записывает в bRetarget значение false
952 Записывает в bActuallyFilterLinearKeys значение false
953 Записывает в bUseAdaptiveError значение false
954 Записывает в ParentingDivisor значение 1.0f
955 Записывает в ParentingDivisorExponent значение 1.0f
956 Записывает в TrackHeightBias значение 1
957 Записывает в bUseOverrideForEndEffectors значение false
958 Записывает в bUseAdaptiveError2 значение false
959 Записывает в RotationErrorSourceRatio значение 0.8f
960 Записывает в TranslationErrorSourceRatio значение 0.8f
961 Записывает в ScaleErrorSourceRatio значение 0.001f
962 Записывает в MaxErrorPerTrackRatio значение 0.3f
963 Записывает в PerturbationProbeSize значение 0.001f
965 Вызывает AllowedRotationFormats.Add(ACF_Identity)
966 Вызывает AllowedRotationFormats.Add(ACF_Fixed48NoW)
968 Вызывает AllowedTranslationFormats.Add(ACF_Identity)
969 Вызывает AllowedTranslationFormats.Add(ACF_IntervalFixed32NoW)
970 Вызывает AllowedTranslationFormats.Add(ACF_Fixed48NoW)
972 Вызывает AllowedScaleFormats.Add(ACF_Identity)
973 Вызывает AllowedScaleFormats.Add(ACF_IntervalFixed32NoW)
974 Вызывает AllowedScaleFormats.Add(ACF_Fixed48NoW)
```

<a id="sym-1313092"></a>

## UAnimCompress_PerTrackCompression::CompressUsingUnderlyingCompressor

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 978 · function

```
void UAnimCompress_PerTrackCompression::CompressUsingUnderlyingCompressor(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTranslationTrack> & TranslationData,const TArray<FRotationTrack> & RotationData,const TArray<FScaleTrack> & ScaleData,const bool bFinalPass)
```

AST · строки 978–1218

```
988 Если ( !bFinalPass )
990   Вызывает UAnimCompress_RemoveLinearKeys::CompressUsingUnderlyingCompressor( CompressibleAnimData, OutCompressedData, TranslationData, RotationData, ScaleData, bFinalPass)
997   Завершает вызов без значения
1001 Вызывает check(OutCompressedData.CompressionUserData)
1002 Объявляет — FPerTrackCachedInfo* Cache = (FPerTrackCachedInfo*)OutCompressedData.CompressionUserData;
1005 Объявляет — FUECompressedAnimDataMutable& AnimData = static_cast<FUECompressedAnimDataMutable&>(*OutCompressedData.AnimData);
1006 Записывает в AnimData.KeyEncodingFormat значение AKF_PerTrackCompression
1007 Записывает в AnimData.RotationCompressionFormat значение ACF_Identity
1008 Записывает в AnimData.TranslationCompressionFormat значение ACF_Identity
1009 Записывает в AnimData.ScaleCompressionFormat значение ACF_Identity
1010 Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
1013 Вызывает check(TranslationData.Num() == RotationData.Num())
1014 Объявляет — const int32 NumTracks = TranslationData.Num();
1015 Объявляет — const bool bHasScale = ScaleData.Num() > 0;
1017 Вызывает AnimData.CompressedTrackOffsets.Empty(NumTracks*2)
1018 Вызывает AnimData.CompressedTrackOffsets.AddUninitialized(NumTracks*2)
1019 Вызывает AnimData.CompressedScaleOffsets.Empty(0)
1021 Если ( bHasScale )
1023   Вызывает AnimData.CompressedScaleOffsets.SetStripSize(1)
1024   Вызывает AnimData.CompressedScaleOffsets.AddUninitialized(NumTracks)
1027 Вызывает AnimData.CompressedByteStream.Empty()
1030 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
1032   Если (CompressibleAnimData.IsCancelled())
1034     Завершает вызов без значения
1037   Объявляет — FPerTrackParams Params;
1038   Записывает в Params.NumberOfKeys значение CompressibleAnimData.NumberOfKeys
1039   Записывает в Params.SequenceLength значение CompressibleAnimData.SequenceLength
1040   Записывает в Params.MaxZeroingThreshold значение MaxZeroingThreshold
1043   Объявляет — float MaxPositionErrorCutoff = MaxPosDiffBitwise;
1044   Объявляет — float MaxAngleErrorCutoff = MaxAngleDiffBitwise;
1045   Объявляет — float MaxScaleErrorCutoff = MaxScaleDiffBitwise;
1047   Если (bUseAdaptiveError)
1051     Объявляет — const int32 PureTrackHeight = Cache->TrackHeights[TrackIndex];
1052     Объявляет — const int32 EffectiveTrackHeight = FMath::Max(0, PureTrackHeight + TrackHeightBias);
1054     Объявляет — const float Scaler = 1.0f / FMath::Pow(FMath::Max(ParentingDivisor, 1.0f), EffectiveTrackHeight * FMath::Max(0.0f, ParentingDivisorExponent));
1056     Записывает в MaxPositionErrorCutoff значение FMath::Max<float>(MaxZeroingThreshold, MaxPosDiff * Scaler)
1057     Записывает в MaxAngleErrorCutoff значение FMath::Max<float>(MaxZeroingThreshold, MaxAngleDiff * Scaler)
1058     Записывает в MaxScaleErrorCutoff значение FMath::Max<float>(MaxZeroingThreshold, MaxScaleDiff * Scaler)
1060     Если (bUseOverrideForEndEffectors && (PureTrackHeight == 0))
1062       Записывает в MaxPositionErrorCutoff значение MinEffectorDiff
1065   Иначе
1065     Если (bUseAdaptiveError2)
1067       Объявляет — const FAnimPerturbationError& TrackError = Cache->PerTrackErrors[TrackIndex];
1069       Объявляет — float ThresholdT_DueR = (TrackError.MaxErrorInTransDueToRot > UE_SMALL_NUMBER) ? (PerturbationProbeSize / TrackError.MaxErrorInTransDueToRot) : 1.0f;
1070       Объявляет — float ThresholdT_DueT = (TrackError.MaxErrorInTransDueToTrans > UE_SMALL_NUMBER) ? (PerturbationProbeSize / TrackError.MaxErrorInTransDueToTrans) : 1.0f;
1071       Объявляет — float ThresholdT_DueS = (TrackError.MaxErrorInTransDueToScale > UE_SMALL_NUMBER) ? (PerturbationProbeSize / TrackError.MaxErrorInTransDueToScale) : 1.0f;
1074       Объявляет — float ThresholdR_DueR = (TrackError.MaxErrorInRotDueToRot > UE_SMALL_NUMBER) ? (PerturbationProbeSize / TrackError.MaxErrorInRotDueToRot) : 1.0f;
1075       Объявляет — float ThresholdR_DueT = (TrackError.MaxErrorInRotDueToTrans > UE_SMALL_NUMBER) ? (PerturbationProbeSize / TrackError.MaxErrorInRotDueToTrans) : 1.0f;
1076       Объявляет — float ThresholdR_DueS = (TrackError.MaxErrorInRotDueToScale > UE_SMALL_NUMBER) ? (PerturbationProbeSize / TrackError.MaxErrorInRotDueToScale) : 1.0f;
1084       Записывает в MaxAngleErrorCutoff значение FMath::Min(MaxAngleDiffBitwise, MaxErrorPerTrackRatio * MaxAngleDiff * FMath::Lerp(ThresholdR_DueR, ThresholdT_DueR, RotationErrorSourceRatio))
1085       Записывает в MaxPositionErrorCutoff значение FMath::Min(MaxPosDiffBitwise, MaxErrorPerTrackRatio * MaxPosDiff * FMath::Lerp(ThresholdR_DueT, ThresholdT_DueT, TranslationErrorSourceRatio))
1086       Записывает в MaxScaleErrorCutoff значение FMath::Min(MaxScaleDiffBitwise, MaxErrorPerTrackRatio * MaxScaleDiff * FMath::Lerp(ThresholdR_DueS, ThresholdT_DueS, ScaleErrorSourceRatio))
1090   Объявляет — const FTranslationTrack& TranslationTrack = TranslationData[TrackIndex];
1092   Записывает в Params.bIncludeKeyTable значение bActuallyFilterLinearKeys && !FAnimationUtils::HasUniformKeySpacing(CompressibleAnimData.NumberOfKeys, TranslationTrack.Times)
1093   Объявляет — FPerTrackCompressor BestTranslation(ACF_Float96NoW, TranslationTrack, Params);
1096   Цикл — for (int32 FormatIndex = 0; FormatIndex < AllowedTranslationFormats.Num(); ++FormatIndex)
1098     Объявляет — FPerTrackCompressor TrialCompression(AllowedTranslationFormats[FormatIndex], TranslationTrack, Params);
1100     Если (TrialCompression.MaxError <= MaxPositionErrorCutoff)
1103       Объявляет — const int32 BytesSaved = BestTranslation.CompressedBytes.Num() - TrialCompression.CompressedBytes.Num();
1104       Объявляет — const bool bIsImprovement = (BytesSaved > 0) || ((BytesSaved == 0) && (TrialCompression.MaxError < BestTranslation.MaxError));
1106       Если (bIsImprovement)
1108         Записывает в BestTranslation значение TrialCompression
1114   Объявляет — const FRotationTrack& RotationTrack = RotationData[TrackIndex];
1116   Записывает в Params.bIncludeKeyTable значение bActuallyFilterLinearKeys && !FAnimationUtils::HasUniformKeySpacing(CompressibleAnimData.NumberOfKeys, RotationTrack.Times)
1117   Объявляет — FPerTrackCompressor BestRotation(ACF_Float96NoW, RotationTrack, Params);
1123   Цикл — for (int32 FormatIndex = 0; FormatIndex < AllowedRotationFormats.Num(); ++FormatIndex)
1125     Объявляет — FPerTrackCompressor TrialCompression(AllowedRotationFormats[FormatIndex], RotationTrack, Params);
1127     Если (TrialCompression.MaxError <= MaxAngleErrorCutoff)
1130       Объявляет — const int32 BytesSaved = BestRotation.CompressedBytes.Num() - TrialCompression.CompressedBytes.Num();
1131       Объявляет — const bool bIsImprovement = (BytesSaved > 0) || ((BytesSaved == 0) && (TrialCompression.MaxError < BestRotation.MaxError));
1133       Если (bIsImprovement)
1135         Записывает в BestRotation значение TrialCompression
1142   Если (bHasScale)
1144     Объявляет — const FScaleTrack& ScaleTrack = ScaleData[TrackIndex];
1146     Записывает в Params.bIncludeKeyTable значение bActuallyFilterLinearKeys && !FAnimationUtils::HasUniformKeySpacing(CompressibleAnimData.NumberOfKeys, ScaleTrack.Times)
1147     Объявляет — FPerTrackCompressor BestScale(ACF_Float96NoW, ScaleTrack, Params);
1153     Цикл — for (int32 FormatIndex = 0; FormatIndex < AllowedScaleFormats.Num(); ++FormatIndex)
1155       Объявляет — FPerTrackCompressor TrialCompression(AllowedScaleFormats[FormatIndex], ScaleTrack, Params);
1157       Если (TrialCompression.MaxError <= MaxAngleErrorCutoff)
1160         Объявляет — const int32 BytesSaved = BestScale.CompressedBytes.Num() - TrialCompression.CompressedBytes.Num();
1161         Объявляет — const bool bIsImprovement = (BytesSaved > 0) || ((BytesSaved == 0) && (TrialCompression.MaxError < BestScale.MaxError));
1163         Если (bIsImprovement)
1165           Записывает в BestScale значение TrialCompression
1171     Объявляет — int32 ScaleOffset = INDEX_NONE;
1172     Если (BestScale.CompressedBytes.Num() > 0)
1174       Вызывает check(BestScale.ActualCompressionMode < ACF_MAX)
1175       Записывает в ScaleOffset значение AnimData.CompressedByteStream.Num()
1176       Вызывает AnimData.CompressedByteStream.Append(BestScale.CompressedBytes)
1178     Вызывает AnimData.CompressedScaleOffsets.SetOffsetData(TrackIndex, 0, ScaleOffset)
1182   Объявляет — int32 TranslationOffset = INDEX_NONE;
1183   Если (BestTranslation.CompressedBytes.Num() > 0 )
1185     Вызывает check(BestTranslation.ActualCompressionMode < ACF_MAX)
1186     Записывает в TranslationOffset значение AnimData.CompressedByteStream.Num()
1187     Вызывает AnimData.CompressedByteStream.Append(BestTranslation.CompressedBytes)
1189   Записывает в AnimData.CompressedTrackOffsets[TrackIndex*2 + 0] значение TranslationOffset
1191   Объявляет — int32 RotationOffset = INDEX_NONE;
1192   Если (BestRotation.CompressedBytes.Num() > 0)
1194     Вызывает check(BestRotation.ActualCompressionMode < ACF_MAX)
1195     Записывает в RotationOffset значение AnimData.CompressedByteStream.Num()
1196     Вызывает AnimData.CompressedByteStream.Append(BestRotation.CompressedBytes)
1198   Записывает в AnimData.CompressedTrackOffsets[TrackIndex*2 + 1] значение RotationOffset
1200   Ветка препроцессора — #if 0
1202     Вызывает UE_LOGF(LogAnimationCompression, Warning, "   Compressed track %i, Trans=%ls_%i (#keys=%i, err=%f), Rot=%ls_%i (#keys=%i, err=%f)  (height=%i max pos=%f, angle=%f)", TrackIndex, *FAnimationUtils::GetAnimationCompressionFormatString(static_cast<AnimationCompressionFormat>(BestTranslation.ActualCompressionMode)), BestTranslation.ActualCompressionMode != ACF_Identity ? ( ( *( (const int32*)BestTranslation.CompressedBytes.GetTypedData() ) ) >> 24) & 0xF : 0, TranslationTrack.PosKeys.Num(), BestTranslation.MaxError, *FAnimationUtils::GetAnimationCompressionFormatString(static_cast<AnimationCompressionFormat>(BestRotation.ActualCompressionMode)), BestRotation.ActualCompressionMode != ACF_Identity ? ( ( *( (const int32*)BestRotation.CompressedBytes.GetTypedData() ) ) >> 24) & 0xF : 0, RotationTrack.RotKeys.Num(), BestRotation.MaxError, (bUseAdaptiveError)? (Cache->TrackHeights(TrackIndex)): -1, MaxPositionErrorCutoff, MaxAngleErrorCutoff )
```

<a id="sym-1313093"></a>

## ResamplePositionKeys

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1221 · function

```
void ResamplePositionKeys(FTranslationTrack & Track,float StartTime,float IntervalTime)
```

AST · строки 1221–1289

```
1226 Объявляет — const int32 KeyCount = Track.Times.Num();
1230 Если (KeyCount > 1)
1232   Записывает в IntervalTime значение IntervalTime * (KeyCount / (float)(KeyCount - 1))
1235 Вызывает check(Track.Times.Num() == Track.PosKeys.Num())
1237 Объявляет — TArray<FVector3f> NewPosKeys;
1238 Объявляет — TArray<float> NewTimes;
1240 Вызывает NewTimes.Empty(KeyCount)
1241 Вызывает NewPosKeys.Empty(KeyCount)
1243 Объявляет — float FinalTime = Track.Times[KeyCount - 1];
1246 Объявляет — int32 CachedIndex = 0;
1248 Объявляет — float Time = StartTime;
1249 Цикл с условием — while (Time <= FinalTime)
1252   Если (CachedIndex < KeyCount - 1)
1254     Цикл с условием — while ((CachedIndex < KeyCount - 1) && (Track.Times[CachedIndex+1] < Time))
1256       Операция — CachedIndex++
1260   Объявляет — FVector3f Value;
1262   Вызывает check(Track.Times[CachedIndex] <= Time)
1263   Если (CachedIndex + 1 < KeyCount)
1265     Вызывает check(Track.Times[CachedIndex+1] >= Time)
1267     Объявляет — FVector3f A = Track.PosKeys[CachedIndex];
1268     Объявляет — FVector3f B = Track.PosKeys[CachedIndex + 1];
1270     Объявляет — float Alpha = (Time - Track.Times[CachedIndex]) / (Track.Times[CachedIndex+1] - Track.Times[CachedIndex]);
1271     Записывает в Value значение FMath::Lerp(A, B, Alpha)
1273   Иначе
1275     Записывает в Value значение Track.PosKeys[CachedIndex]
1278   Вызывает NewPosKeys.Add(Value)
1279   Вызывает NewTimes.Add(Time)
1281   Обновляет Time операцией += с IntervalTime
1284 Вызывает NewTimes.Shrink()
1285 Вызывает NewPosKeys.Shrink()
1287 Записывает в Track.Times значение NewTimes
1288 Записывает в Track.PosKeys значение NewPosKeys
```

<a id="sym-1313094"></a>

## ResampleScaleKeys

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1292 · function

```
void ResampleScaleKeys(FScaleTrack & Track,float StartTime,float IntervalTime)
```

AST · строки 1292–1360

```
1297 Объявляет — const int32 KeyCount = Track.Times.Num();
1301 Если (KeyCount > 1)
1303   Записывает в IntervalTime значение IntervalTime * (KeyCount / (float)(KeyCount - 1))
1306 Вызывает check(Track.Times.Num() == Track.ScaleKeys.Num())
1308 Объявляет — TArray<FVector3f> NewScaleKeys;
1309 Объявляет — TArray<float> NewTimes;
1311 Вызывает NewTimes.Empty(KeyCount)
1312 Вызывает NewScaleKeys.Empty(KeyCount)
1314 Объявляет — float FinalTime = Track.Times[KeyCount - 1];
1317 Объявляет — int32 CachedIndex = 0;
1319 Объявляет — float Time = StartTime;
1320 Цикл с условием — while (Time <= FinalTime)
1323   Если (CachedIndex < KeyCount - 1)
1325     Цикл с условием — while ((CachedIndex < KeyCount - 1) && (Track.Times[CachedIndex+1] < Time))
1327       Операция — CachedIndex++
1331   Объявляет — FVector3f Value;
1333   Вызывает check(Track.Times[CachedIndex] <= Time)
1334   Если (CachedIndex + 1 < KeyCount)
1336     Вызывает check(Track.Times[CachedIndex+1] >= Time)
1338     Объявляет — FVector3f A = Track.ScaleKeys[CachedIndex];
1339     Объявляет — FVector3f B = Track.ScaleKeys[CachedIndex + 1];
1341     Объявляет — float Alpha = (Time - Track.Times[CachedIndex]) / (Track.Times[CachedIndex+1] - Track.Times[CachedIndex]);
1342     Записывает в Value значение FMath::Lerp(A, B, Alpha)
1344   Иначе
1346     Записывает в Value значение Track.ScaleKeys[CachedIndex]
1349   Вызывает NewScaleKeys.Add(Value)
1350   Вызывает NewTimes.Add(Time)
1352   Обновляет Time операцией += с IntervalTime
1355 Вызывает NewTimes.Shrink()
1356 Вызывает NewScaleKeys.Shrink()
1358 Записывает в Track.Times значение NewTimes
1359 Записывает в Track.ScaleKeys значение NewScaleKeys
```

<a id="sym-1313095"></a>

## ResampleRotationKeys

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1364 · function

```
void ResampleRotationKeys(FRotationTrack & Track,float StartTime,float IntervalTime)
```

AST · строки 1364–1432

```
1369 Объявляет — const int32 KeyCount = Track.Times.Num();
1370 Вызывает check(Track.Times.Num() == Track.RotKeys.Num())
1374 Если (KeyCount > 1)
1376   Записывает в IntervalTime значение IntervalTime * (KeyCount / (float)(KeyCount - 1))
1379 Объявляет — TArray<FQuat4f> NewRotKeys;
1380 Объявляет — TArray<float> NewTimes;
1382 Вызывает NewTimes.Empty(KeyCount)
1383 Вызывает NewRotKeys.Empty(KeyCount)
1385 Объявляет — float FinalTime = Track.Times[KeyCount - 1];
1388 Объявляет — int32 CachedIndex = 0;
1390 Объявляет — float Time = StartTime;
1391 Цикл с условием — while (Time <= FinalTime)
1394   Если (CachedIndex < KeyCount - 1)
1396     Цикл с условием — while ((CachedIndex < KeyCount - 1) && (Track.Times[CachedIndex+1] < Time))
1398       Операция — CachedIndex++
1402   Объявляет — FQuat4f Value;
1404   Вызывает check(Track.Times[CachedIndex] <= Time)
1405   Если (CachedIndex + 1 < KeyCount)
1407     Вызывает check(Track.Times[CachedIndex+1] >= Time)
1409     Объявляет — FQuat4f A = Track.RotKeys[CachedIndex];
1410     Объявляет — FQuat4f B = Track.RotKeys[CachedIndex + 1];
1412     Объявляет — float Alpha = (Time - Track.Times[CachedIndex]) / (Track.Times[CachedIndex+1] - Track.Times[CachedIndex]);
1413     Записывает в Value значение FMath::Lerp(A, B, Alpha)
1414     Вызывает Value.Normalize()
1416   Иначе
1418     Записывает в Value значение Track.RotKeys[CachedIndex]
1421   Вызывает NewRotKeys.Add(Value)
1422   Вызывает NewTimes.Add(Time)
1424   Обновляет Time операцией += с IntervalTime
1427 Вызывает NewTimes.Shrink()
1428 Вызывает NewRotKeys.Shrink()
1430 Записывает в Track.Times значение NewTimes
1431 Записывает в Track.RotKeys значение NewRotKeys
```

<a id="sym-1313096"></a>

## ResampleKeys

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1437 · function

```
void ResampleKeys(TArray<FTranslationTrack> & PositionTracks,TArray<FRotationTrack> & RotationTracks,TArray<FScaleTrack> & ScaleTracks,float Interval,float Time0=0.0f)
```

AST · строки 1437–1457

```
1444 Вызывает check(PositionTracks.Num() == RotationTracks.Num())
1445 Вызывает check((Time0 >= 0.0f) && (Interval > 0.0f))
1446 Объявляет — const bool bHasScaleTracks = ScaleTracks.Num() > 0;
1448 Цикл — for (int32 TrackIndex = 0; TrackIndex < PositionTracks.Num(); ++TrackIndex)
1450   Вызывает ResamplePositionKeys(PositionTracks[TrackIndex], Time0, Interval)
1451   Вызывает ResampleRotationKeys(RotationTracks[TrackIndex], Time0, Interval)
1452   Если (bHasScaleTracks)
1454     Вызывает ResampleScaleKeys(ScaleTracks[TrackIndex], Time0, Interval)
```

<a id="sym-1313097"></a>

## UAnimCompress_PerTrackCompression::FilterBeforeMainKeyRemoval

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1462 · function

```
void * UAnimCompress_PerTrackCompression::FilterBeforeMainKeyRemoval(const FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData)
```

AST · строки 1462–1514

```
1468 Объявляет — const int32 NumTracks = TranslationData.Num();
1471 Если ((CompressibleAnimData.NumberOfKeys >= MinKeysForResampling) && bResampleAnimation)
1473   Если (CompressibleAnimData.SequenceLength > 0)
1476     Объявляет — const float CurrentFramerate = (CompressibleAnimData.NumberOfKeys - 1) / CompressibleAnimData.SequenceLength;
1477     Если (CurrentFramerate > ResampledFramerate)
1479       Вызывает ResampleKeys(TranslationData, RotationData, ScaleData, 1.0f / ResampledFramerate, 0.0f)
1486 Объявляет — FPerTrackCachedInfo* Cache = new FPerTrackCachedInfo();
1489 Если (bUseAdaptiveError)
1491   Вызывает FAnimationUtils::CalculateTrackHeights(CompressibleAnimData, NumTracks, /*OUT*/ Cache->TrackHeights)
1495 Если (bUseAdaptiveError2)
1497   Объявляет — FVector TranslationProbe(PerturbationProbeSize, PerturbationProbeSize, PerturbationProbeSize);
1498   Объявляет — FQuat RotationProbe(PerturbationProbeSize, PerturbationProbeSize, PerturbationProbeSize, PerturbationProbeSize);
1499   Объявляет — FVector ScaleProbe(PerturbationProbeSize, PerturbationProbeSize, PerturbationProbeSize);
1501   Вызывает FAnimationUtils::TallyErrorsFromPerturbation( CompressibleAnimData, NumTracks, TranslationProbe, RotationProbe, ScaleProbe, /*OUT*/ Cache->PerTrackErrors)
1511 Вызывает FilterTrivialKeys(TranslationData, RotationData, ScaleData, TRANSLATION_ZEROING_THRESHOLD, QUATERNION_ZEROING_THRESHOLD, SCALE_ZEROING_THRESHOLD)
1513 Возвращает Cache
```

<a id="sym-1313098"></a>

## UAnimCompress_PerTrackCompression::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1516 · function

```
void UAnimCompress_PerTrackCompression::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1516–1562

```
1518 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1520 Если (PropertyChangedEvent.Property)
1522   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
1527   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimCompress_PerTrackCompression, bUseAdaptiveError))
1531     Записывает в bUseAdaptiveError2 значение (!bUseAdaptiveError) && bUseAdaptiveError2
1534   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimCompress_PerTrackCompression, bUseAdaptiveError2))
1538     Записывает в bUseAdaptiveError значение (!bUseAdaptiveError2) && bUseAdaptiveError
1541   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimCompress_PerTrackCompression, MaxZeroingThreshold) || PropertyName == GET_MEMBER_NAME_CHECKED(UAnimCompress_PerTrackCompression, MaxPosDiffBitwise))
1545     Если (MaxZeroingThreshold > MaxPosDiffBitwise)
1547       Записывает в MaxZeroingThreshold значение MaxPosDiffBitwise
1551   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimCompress_PerTrackCompression, AllowedScaleFormats))
1553     Перебор — for (TEnumAsByte<enum AnimationCompressionFormat>& ScaleFormat : AllowedScaleFormats)
1555       Если (ScaleFormat == ACF_Fixed32NoW || ScaleFormat == ACF_Float32NoW)
1557         Записывает в ScaleFormat значение ACF_None
```

<a id="sym-1313099"></a>

## UAnimCompress_PerTrackCompression::DoReduction

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1564 · function

```
bool UAnimCompress_PerTrackCompression::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

AST · строки 1564–1586

```
1566 Если (!FPlatformProperties::HasEditorOnlyData())
1568   Возвращает false
1571 Вызывает ensure((MaxPosDiffBitwise > 0.0f) && (MaxAngleDiffBitwise > 0.0f) && (MaxScaleDiffBitwise > 0.0f) && (MaxZeroingThreshold >= 0.0f))
1572 Вызывает ensure(MaxZeroingThreshold <= MaxPosDiffBitwise)
1573 Вызывает ensure(!(bUseAdaptiveError2 && bUseAdaptiveError))
1576 Объявляет — bool bSuccess = UAnimCompress_RemoveLinearKeys::DoReduction(CompressibleAnimData, OutResult);
1579 Если (OutResult.CompressionUserData != nullptr)
1581   Операция — delete (FPerTrackCachedInfo*)OutResult.CompressionUserData
1582   Записывает в OutResult.CompressionUserData значение nullptr
1585 Возвращает bSuccess
```

<a id="sym-1313100"></a>

## WriteEnumArrayToKey

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1588 · function

```
void WriteEnumArrayToKey(FArchive & Ar,TArray<TEnumAsByte<enum AnimationCompressionFormat>> & EnumArray)
```

AST · строки 1588–1595

```
1590 Перебор — for (TEnumAsByte<enum AnimationCompressionFormat>& EnumVal : EnumArray)
1592   Объявляет — uint8 Val = EnumVal.GetValue();
1593   Операция — Ar << Val
```

<a id="sym-1313101"></a>

## UAnimCompress_PerTrackCompression::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1596 · function

```
void UAnimCompress_PerTrackCompression::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 1596–1627

```
1598 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
1600 Операция — Ar << MaxZeroingThreshold
1601 Операция — Ar << MaxPosDiffBitwise
1602 Операция — Ar << MaxAngleDiffBitwise
1603 Операция — Ar << MaxScaleDiffBitwise
1605 Вызывает WriteEnumArrayToKey(Ar, AllowedRotationFormats)
1606 Вызывает WriteEnumArrayToKey(Ar, AllowedTranslationFormats)
1607 Вызывает WriteEnumArrayToKey(Ar, AllowedScaleFormats)
1609 Операция — Ar << ResampledFramerate
1610 Операция — Ar << MinKeysForResampling
1611 Операция — Ar << TrackHeightBias
1612 Операция — Ar << ParentingDivisor
1613 Операция — Ar << ParentingDivisorExponent
1614 Операция — Ar << RotationErrorSourceRatio
1616 Операция — Ar << TranslationErrorSourceRatio
1617 Операция — Ar << ScaleErrorSourceRatio
1618 Операция — Ar << MaxErrorPerTrackRatio
1619 Операция — Ar << PerturbationProbeSize
1622 Объявляет — uint8 Flags = MakeBitForFlag(bResampleAnimation, 0) + MakeBitForFlag(bUseAdaptiveError, 1) + MakeBitForFlag(bUseOverrideForEndEffectors, 2) + MakeBitForFlag(bUseAdaptiveError2, 3);
1626 Операция — Ar << Flags
```

<a id="sym-1313102"></a>

## UAnimCompress_PerTrackCompression::DecompressBone

Source/Runtime/Engine/Private/Animation/AnimCompress_PerTrackCompression.cpp, строка 1630 · function

```
void UAnimCompress_PerTrackCompression::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

AST · строки 1630–1658

```
1632 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
1634 Ветка препроцессора — #if WITH_EDITOR
1635   Если (AnimData.KeyEncodingFormat == AKF_VariableKeyLerp)
1638     Вызывает Super::DecompressBone(DecompContext, TrackIndex, OutAtom)
1639     Завершает вызов без значения
1644 Вызывает OutAtom.SetIdentity()
1647 Вызывает AEFPerTrackCompressionCodec::GetBoneAtomTranslation(OutAtom, DecompContext, TrackIndex)
1650 Вызывает AEFPerTrackCompressionCodec::GetBoneAtomRotation(OutAtom, DecompContext, TrackIndex)
1653 Если (AnimData.CompressedScaleOffsets.IsValid())
1656   Вызывает AEFPerTrackCompressionCodec::GetBoneAtomScale(OutAtom, DecompContext, TrackIndex)
```

<a id="sym-1313103"></a>

## UAnimCompress_RemoveEverySecondKey::UAnimCompress_RemoveEverySecondKey

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveEverySecondKey.cpp, строка 12 · function

```
UAnimCompress_RemoveEverySecondKey::UAnimCompress_RemoveEverySecondKey(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в Description значение TEXT("Remove Every Second Key")
16 Записывает в MinKeys значение 10
```

<a id="sym-1313104"></a>

## UAnimCompress_RemoveEverySecondKey::DoReduction

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveEverySecondKey.cpp, строка 20 · function

```
bool UAnimCompress_RemoveEverySecondKey::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

AST · строки 20–61

```
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — const int32 StartIndex = bStartAtSecondKey ? 1 : 0;
24   Объявляет — const int32 Interval = 2;
27   Объявляет — TArray<FTranslationTrack> TranslationData;
28   Объявляет — TArray<FRotationTrack> RotationData;
29   Объявляет — TArray<FScaleTrack> ScaleData;
30   Вызывает SeparateRawDataIntoTracks(CompressibleAnimData.RawAnimationData, CompressibleAnimData.SequenceLength, TranslationData, RotationData, ScaleData )
33   Вызывает FilterTrivialKeys(TranslationData, RotationData, ScaleData, TRANSLATION_ZEROING_THRESHOLD, QUATERNION_ZEROING_THRESHOLD, SCALE_ZEROING_THRESHOLD)
36   Вызывает FilterIntermittentKeys(TranslationData, RotationData, StartIndex, Interval)
39   Объявляет — FUECompressedAnimDataMutable& AnimData = static_cast<FUECompressedAnimDataMutable&>(*OutResult.AnimData);
40   Записывает в AnimData.KeyEncodingFormat значение AKF_ConstantKeyLerp
41   Записывает в AnimData.RotationCompressionFormat значение RotationCompressionFormat
42   Записывает в AnimData.TranslationCompressionFormat значение TranslationCompressionFormat
43   Записывает в AnimData.ScaleCompressionFormat значение ScaleCompressionFormat
44   Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
47   Вызывает BitwiseCompressAnimationTracks( CompressibleAnimData, OutResult, static_cast<AnimationCompressionFormat>(TranslationCompressionFormat), static_cast<AnimationCompressionFormat>(RotationCompressionFormat), static_cast<AnimationCompressionFormat>(ScaleCompressionFormat), TranslationData, RotationData, ScaleData)
58   Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
60 Возвращает true
```

<a id="sym-1313105"></a>

## UAnimCompress_RemoveEverySecondKey::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveEverySecondKey.cpp, строка 63 · function

```
void UAnimCompress_RemoveEverySecondKey::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 63–69

```
65 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
66 Операция — Ar << MinKeys
67 Объявляет — bool bVal = bStartAtSecondKey;
68 Операция — Ar << bVal
```

<a id="sym-1313106"></a>

## EnforceShortestArc

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 22 · function

```
UE::Math::TQuat<T> EnforceShortestArc(const UE::Math::TQuat<T> & A,const UE::Math::TQuat<T> & B)
```

AST · строки 22–27

```
24 Объявляет — const float DotResult = (A | B);
25 Объявляет — const float Bias = FMath::FloatSelect(DotResult, 1.0f, -1.0f);
26 Возвращает B*Bias
```

<a id="sym-1313107"></a>

## CalcDelta

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 35 · function

```
float CalcDelta(const FVector3f & A,const FVector3f & B)
```

AST · строки 35–38

```
37 Возвращает (A - B).Size()
```

<a id="sym-1313108"></a>

## CalcDelta

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 41 · function

```
float CalcDelta(const FQuat4f & A,const FQuat4f & B)
```

Возвращает результат FQuat4f::Error с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FQuat4f::Error(A, B)
```

<a id="sym-1313109"></a>

## UAnimCompress_RemoveLinearKeys::UAnimCompress_RemoveLinearKeys

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 46 · function

```
UAnimCompress_RemoveLinearKeys::UAnimCompress_RemoveLinearKeys(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–60

```
47 Инициализирует — : Super(ObjectInitializer)
49 Записывает в bNeedsSkeleton значение true
50 Записывает в Description значение TEXT("Remove Linear Keys")
51 Записывает в MaxPosDiff значение 0.001f
52 Записывает в MaxAngleDiff значение 0.00075f
53 Записывает в MaxScaleDiff значение 0.000001f
54 Записывает в MaxEffectorDiff значение 0.001f
55 Записывает в MinEffectorDiff значение 0.001f
56 Записывает в EffectorDiffSocket значение 0.001f
57 Записывает в ParentKeyScale значение 2.0f
58 Записывает в bRetarget значение true
59 Записывает в bActuallyFilterLinearKeys значение true
```

<a id="sym-1313110"></a>

## UAnimCompress_RemoveLinearKeys::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 63 · function

```
int64 UAnimCompress_RemoveLinearKeys::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

AST · строки 63–71

```
65 Объявляет — int64 BaseSize = AnimSequence.GetApproxRawSize();
66 Если (const IAnimationDataModel* DataModel = AnimSequence.GetDataModel())
68   Возвращает BaseSize + 3 * DataModel->GetNumberOfKeys() * DataModel->GetNumBoneTracks() * sizeof(FTransform)
70 Возвращает BaseSize
```

<a id="sym-1313111"></a>

## RotationAdapter::UpdateBoneAtom

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 79 · function

```
FTransform RotationAdapter::UpdateBoneAtom(const FTransform & Atom,const FQuat4f & Component)
```

AST · строки 79–79

```
79 Возвращает FTransform(FQuat(Component), Atom.GetTranslation(), Atom.GetScale3D())
```

<a id="sym-1313112"></a>

## TranslationAdapter::UpdateBoneAtom

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 86 · function

```
FTransform TranslationAdapter::UpdateBoneAtom(const FTransform & Atom,const FVector3f & Component)
```

AST · строки 86–86

```
86 Возвращает FTransform(Atom.GetRotation(), (FVector)Component, Atom.GetScale3D())
```

<a id="sym-1313113"></a>

## ScaleAdapter::UpdateBoneAtom

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 93 · function

```
FTransform ScaleAdapter::UpdateBoneAtom(const FTransform & Atom,const FVector3f & Component)
```

AST · строки 93–93

```
93 Возвращает FTransform(Atom.GetRotation(), Atom.GetTranslation(), (FVector)Component)
```

<a id="sym-1313114"></a>

## FilterLinearKeysTemplate

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 102 · function

```
void FilterLinearKeysTemplate(TArray<typename AdapterType::KeyType> & Keys,TArray<float> & Times,TArray<FTransform> & BoneAtoms,const TArray<float> * ParentTimes,const TArray<FTransform> & RawWorldBones,const TArray<FTransform> & NewWorldBones,const TArray<int32> & TargetBoneIndices,int32 NumFrames,int32 BoneIndex,int32 ParentBoneIndex,float ParentScale,float MaxDelta,float MaxTargetDelta,float EffectorDiffSocket,const TArray<FBoneData> & BoneData)
```

AST · строки 102–307

```
120 Операция — typedef typename AdapterType::KeyType KeyType;
122 Объявляет — const int32 KeyCount = Keys.Num();
123 Вызывает check( Keys.Num() == Times.Num() )
124 Вызывает check( KeyCount >= 1 )
127 Объявляет — TArray<KeyType> NewKeys;
128 Объявляет — TArray<float> NewTimes;
129 Вызывает NewKeys.Reset(KeyCount)
130 Вызывает NewTimes.Reset(KeyCount)
133 Если (KeyCount > 0)
135   Объявляет — int32 LowKey = 0;
136   Объявляет — int32 HighKey = KeyCount-1;
138   Объявляет — TArray<bool> KnownParentTimes;
139   Вызывает KnownParentTimes.SetNumUninitialized(KeyCount)
140   Объявляет — const int32 ParentKeyCount = ParentTimes ? ParentTimes->Num() : 0;
141   Цикл — for (int32 TimeIndex = 0, ParentTimeIndex = 0; TimeIndex < KeyCount; TimeIndex++)
143     Цикл с условием — while ((ParentTimeIndex < ParentKeyCount) && (Times[TimeIndex] > (*ParentTimes)[ParentTimeIndex]))
145       Операция — ParentTimeIndex++
148     Записывает в KnownParentTimes[TimeIndex] значение (ParentTimeIndex < ParentKeyCount) && (Times[TimeIndex] == (*ParentTimes)[ParentTimeIndex])
151   Объявляет — TArray<FTransform> CachedInvRawBases;
152   Вызывает CachedInvRawBases.SetNumUninitialized(KeyCount)
153   Цикл — for (int32 FrameIndex = 0; FrameIndex < KeyCount; ++FrameIndex)
155     Объявляет — const FTransform& RawBase = RawWorldBones[(BoneIndex*NumFrames) + FrameIndex];
156     Записывает в CachedInvRawBases[FrameIndex] значение RawBase.Inverse()
160   Вызывает NewTimes.Add(Times[0])
161   Вызывает NewKeys.Add(Keys[0])
163   Объявляет — const FTransform EndEffectorDummyBoneSocket(FQuat::Identity, FVector(END_EFFECTOR_DUMMY_BONE_LENGTH_SOCKET));
164   Объявляет — const FTransform EndEffectorDummyBone(FQuat::Identity, FVector(END_EFFECTOR_DUMMY_BONE_LENGTH));
166   Объявляет — const float DeltaThreshold = (BoneData[BoneIndex].IsEndEffector() && (BoneData[BoneIndex].bHasSocket || BoneData[BoneIndex].bKeyEndEffector)) ? EffectorDiffSocket : MaxTargetDelta;
170   Цикл с условием — while (LowKey + 1 < KeyCount)
172     Объявляет — int32 GoodHighKey = LowKey + 1;
173     Объявляет — int32 BadHighKey = KeyCount;
176     Цикл с условием — while (BadHighKey - GoodHighKey >= 2)
178       Записывает в HighKey значение GoodHighKey + (BadHighKey - GoodHighKey) / 2
181       Объявляет — const float LowTime = Times[LowKey];
182       Объявляет — const float HighTime = Times[HighKey];
183       Объявляет — const KeyType& LowValue = Keys[LowKey];
184       Объявляет — const KeyType& HighValue = Keys[HighKey];
185       Объявляет — const float Range = HighTime - LowTime;
186       Объявляет — const float InvRange = 1.0f/Range;
190       Объявляет — float MaxLerpError = 0.0f;
191       Объявляет — float MaxTargetError = 0.0f;
192       Цикл — for (int32 TestKey = LowKey+1; TestKey< HighKey; ++TestKey)
195         Объявляет — float TestTime = Times[TestKey];
196         Объявляет — const KeyType& TestValue = Keys[TestKey];
199         Объявляет — const float Alpha = (TestTime - LowTime) * InvRange;
200         Объявляет — const KeyType LerpValue = AnimationCompressionUtils::Interpolate(LowValue, HighValue, Alpha);
203         Объявляет — float LerpError = CalcDelta(TestValue, LerpValue);
207         Объявляет — float TargetError = -1.0f;
208         Если (LerpError <= MaxDelta)
211           Объявляет — const int32 FrameIndex = TestKey;
212           Объявляет — const FTransform& InvRawBase = CachedInvRawBases[FrameIndex];
215           Объявляет — FTransform ProposedTM = AdapterType::UpdateBoneAtom(BoneAtoms[FrameIndex], LerpValue);
218           Объявляет — const FTransform& CurrentParent = ParentBoneIndex != INDEX_NONE ? NewWorldBones[(ParentBoneIndex*NumFrames) + FrameIndex] : FTransform::Identity;
219           Объявляет — FTransform ProposedBase = ProposedTM * CurrentParent;
222           Цикл — for (int32 TargetIndex=0; TargetIndex<TargetBoneIndices.Num(); ++TargetIndex)
225             Объявляет — const int32 TargetBoneIndex = TargetBoneIndices[TargetIndex];
226             Объявляет — FTransform RawTarget = RawWorldBones[(TargetBoneIndex*NumFrames) + FrameIndex];
227             Объявляет — const FTransform RelTM = RawTarget * InvRawBase;
230             Объявляет — FTransform ProposedTarget = RelTM * ProposedBase;
234             Если (BoneData[TargetIndex].bHasSocket || BoneData[TargetIndex].bKeyEndEffector)
236               Записывает в ProposedTarget значение EndEffectorDummyBoneSocket * ProposedTarget
237               Записывает в RawTarget значение EndEffectorDummyBoneSocket * RawTarget
239             Иначе
241               Записывает в ProposedTarget значение EndEffectorDummyBone * ProposedTarget
242               Записывает в RawTarget значение EndEffectorDummyBone * RawTarget
246             Объявляет — const float ThisError = (ProposedTarget.GetTranslation() - RawTarget.GetTranslation()).Size();
247             Записывает в TargetError значение FMath::Max(TargetError, ThisError)
250             Объявляет — const float TargetDeltaThreshold = BoneData[TargetIndex].bHasSocket ? EffectorDiffSocket : DeltaThreshold;
251             Если ( TargetError > TargetDeltaThreshold )
253               Выходит из ближайшего цикла или switch — break;
261         Если (ParentTimes)
263           Если (KnownParentTimes[TestKey])
268             Обновляет LerpError операцией *= с ParentScale
269             Обновляет TargetError операцией *= с ParentScale
275         Записывает в MaxLerpError значение FMath::Max(MaxLerpError, LerpError)
276         Записывает в MaxTargetError значение FMath::Max(MaxTargetError, TargetError)
279         Если (MaxLerpError > MaxDelta || MaxTargetError > DeltaThreshold)
282           Выходит из ближайшего цикла или switch — break;
287       Если ((MaxLerpError <= MaxDelta) && (MaxTargetError <= DeltaThreshold))
289         Записывает в GoodHighKey значение HighKey
291       Иначе
293         Записывает в BadHighKey значение HighKey
297     Вызывает NewTimes.Add(Times[GoodHighKey])
298     Вызывает NewKeys.Add(Keys[GoodHighKey])
300     Записывает в LowKey значение GoodHighKey
304   Записывает в Times значение NewTimes
305   Записывает в Keys значение NewKeys
```

<a id="sym-1313115"></a>

## UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformTable

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 310 · function

```
void UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformTable(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTransform> & RefPose,int32 BoneIndex,bool UseRaw,TArray<FTransform> & OutputWorldBones)
```

AST · строки 310–370

```
318 Объявляет — const FBoneData& Bone = CompressibleAnimData.BoneData[BoneIndex];
319 Объявляет — const int32 NumKeys = CompressibleAnimData.NumberOfKeys;
320 Объявляет — const int32 FrameStart = (BoneIndex*NumKeys);
321 Объявляет — const int32 TrackIndex = FAnimationUtils::GetAnimTrackIndexForSkeletonBone(BoneIndex, CompressibleAnimData.TrackToSkeletonMapTable);
323 Вызывает check(OutputWorldBones.Num() >= (FrameStart+NumKeys))
325 Объявляет — const FFrameRate& SamplingRate = CompressibleAnimData.SampledFrameRate;
327 Если ( TrackIndex != INDEX_NONE )
330   Цикл — for ( int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex )
332     Объявляет — const double Time = SamplingRate.AsSeconds(KeyIndex);
333     Объявляет — FTransform LocalAtom;
335     Вызывает FAnimationUtils::ExtractTransformFromCompressionData(CompressibleAnimData, OutCompressedData, Time, TrackIndex, UseRaw, LocalAtom)
337     Объявляет — FQuat Rot = LocalAtom.GetRotation();
338     Вызывает LocalAtom.SetRotation(EnforceShortestArc(FQuat::Identity, Rot))
340     Вызывает LocalAtom.NormalizeRotation()
342     Записывает в OutputWorldBones[(BoneIndex*NumKeys) + KeyIndex] значение LocalAtom
345 Иначе
348   Объявляет — FTransform DefaultTransform;
349   Объявляет — FTransform LocalAtom = RefPose[BoneIndex];
350   Вызывает LocalAtom.SetRotation(EnforceShortestArc(FQuat::Identity, LocalAtom.GetRotation()))
351   Записывает в DefaultTransform значение LocalAtom
354   Цикл — for ( int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex )
356     Записывает в OutputWorldBones[(BoneIndex*NumKeys) + KeyIndex] значение DefaultTransform
361 Объявляет — const int32 ParentIndex = Bone.GetParent();
362 Если (ParentIndex != INDEX_NONE)
364   Вызывает check (ParentIndex < BoneIndex)
365   Цикл — for ( int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex )
367     Записывает в OutputWorldBones[(BoneIndex*NumKeys) + KeyIndex] значение OutputWorldBones[(BoneIndex*NumKeys) + KeyIndex] * OutputWorldBones[(ParentIndex*NumKeys) + KeyIndex]
```

<a id="sym-1313116"></a>

## UAnimCompress_RemoveLinearKeys::FilterBeforeMainKeyRemoval

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 373 · function

```
void * UAnimCompress_RemoveLinearKeys::FilterBeforeMainKeyRemoval(const FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData)
```

AST · строки 373–382

```
380 Вызывает FilterTrivialKeys(TranslationData, RotationData, ScaleData, TRANSLATION_ZEROING_THRESHOLD, QUATERNION_ZEROING_THRESHOLD, SCALE_ZEROING_THRESHOLD)
381 Возвращает nullptr
```

<a id="sym-1313117"></a>

## UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformRange

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 386 · function

```
void UAnimCompress_RemoveLinearKeys::UpdateWorldBoneTransformRange(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTransform> & RefPose,const TArray<FTranslationTrack> & PositionTracks,const TArray<FRotationTrack> & RotationTracks,const TArray<FScaleTrack> & ScaleTracks,int32 StartingBoneIndex,int32 EndingBoneIndex,bool UseRaw,TArray<FTransform> & OutputWorldBones)
```

AST · строки 386–420

```
400 Вызывает CompressUsingUnderlyingCompressor( CompressibleAnimData, OutCompressedData, PositionTracks, RotationTracks, ScaleTracks, false)
410 Цикл — for ( int32 Index = StartingBoneIndex; Index <= EndingBoneIndex; ++Index )
412   Вызывает UpdateWorldBoneTransformTable( CompressibleAnimData, OutCompressedData, RefPose, Index, UseRaw, OutputWorldBones)
```

<a id="sym-1313118"></a>

## UAnimCompress_RemoveLinearKeys::UpdateBoneAtomList

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 422 · function

```
void UAnimCompress_RemoveLinearKeys::UpdateBoneAtomList(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,int32 BoneIndex,int32 TrackIndex,int32 NumFrames,float TimePerFrame,TArray<FTransform> & BoneAtoms)
```

AST · строки 422–443

```
431 Вызывает BoneAtoms.Reset(NumFrames)
432 Объявляет — const FFrameRate& SamplingRate = CompressibleAnimData.SampledFrameRate;
433 Цикл — for ( int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex )
435   Объявляет — const double Time = SamplingRate.AsSeconds(FrameIndex);
436   Объявляет — FTransform LocalAtom;
437   Вызывает FAnimationUtils::ExtractTransformFromCompressionData(CompressibleAnimData, OutCompressedData, Time, TrackIndex, false, LocalAtom)
439   Объявляет — FQuat Rot = LocalAtom.GetRotation();
440   Вызывает LocalAtom.SetRotation( EnforceShortestArc(FQuat::Identity, Rot) )
441   Вызывает BoneAtoms.Add(LocalAtom)
```

<a id="sym-1313119"></a>

## UAnimCompress_RemoveLinearKeys::ConvertFromRelativeSpace

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 445 · function

```
void UAnimCompress_RemoveLinearKeys::ConvertFromRelativeSpace(FCompressibleAnimData & CompressibleAnimData)
```

AST · строки 445–488

```
448 Вызывает check(CompressibleAnimData.bIsValidAdditive)
450 Объявляет — const int32 NumTracks = CompressibleAnimData.RawAnimationData.Num();
451 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
454   Объявляет — int32 const BoneIndex = CompressibleAnimData.TrackToSkeletonMapTable[TrackIndex].BoneTreeIndex;
455   Объявляет — bool const bIsRootBone = (BoneIndex == 0);
457   Объявляет — const FRawAnimSequenceTrack& BasePoseTrack = CompressibleAnimData.AdditiveBaseAnimationData[TrackIndex];
458   Объявляет — FRawAnimSequenceTrack& RawTrack = CompressibleAnimData.RawAnimationData[TrackIndex];
462   Объявляет — const FVector3f& RefBonePos = BasePoseTrack.PosKeys[0];
463   Объявляет — const FQuat4f& RefBoneRotation = BasePoseTrack.RotKeys[0];
466   Цикл — for (int32 PosIndex = 0; PosIndex < RawTrack.PosKeys.Num(); ++PosIndex)
468     Обновляет RawTrack.PosKeys[PosIndex] операцией += с RefBonePos
472   Цикл — for (int32 RotIndex = 0; RotIndex < RawTrack.RotKeys.Num(); ++RotIndex)
474     Записывает в RawTrack.RotKeys[RotIndex] значение RawTrack.RotKeys[RotIndex] * RefBoneRotation
475     Вызывает RawTrack.RotKeys[RotIndex].Normalize()
479   Если (RawTrack.ScaleKeys.Num() > 0)
481     Объявляет — const FVector3f& RefBoneScale = (BasePoseTrack.ScaleKeys.Num() > 0)? BasePoseTrack.ScaleKeys[0] : FVector3f::OneVector;
482     Цикл — for (int32 ScaleIndex = 0; ScaleIndex < RawTrack.ScaleKeys.Num(); ++ScaleIndex)
484       Записывает в RawTrack.ScaleKeys[ScaleIndex] значение RefBoneScale * (FVector3f::OneVector + RawTrack.ScaleKeys[ScaleIndex])
```

<a id="sym-1313120"></a>

## UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpaceBoth

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 490 · function

```
void UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpaceBoth(FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData)
```

AST · строки 490–498

```
496 Вызывает ConvertToRelativeSpace(CompressibleAnimData)
497 Вызывает ConvertToRelativeSpace(CompressibleAnimData, TranslationData, RotationData, ScaleData)
```

<a id="sym-1313121"></a>

## UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 500 · function

```
void UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace(FCompressibleAnimData & CompressibleAnimData) const
```

AST · строки 500–542

```
503 Объявляет — const int32 NumTracks = CompressibleAnimData.RawAnimationData.Num();
504 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
506   Объявляет — const FRawAnimSequenceTrack& BasePoseTrack = CompressibleAnimData.AdditiveBaseAnimationData[TrackIndex];
507   Объявляет — FRawAnimSequenceTrack& RawTrack = CompressibleAnimData.RawAnimationData[TrackIndex];
511   Объявляет — const FQuat4f InvRefBoneRotation = BasePoseTrack.RotKeys[0].Inverse();
512   Объявляет — const FVector3f InvRefBoneTranslation = -BasePoseTrack.PosKeys[0];
515   Цикл — for (int32 PosIndex = 0; PosIndex < RawTrack.PosKeys.Num(); ++PosIndex)
517     Обновляет RawTrack.PosKeys[PosIndex] операцией += с InvRefBoneTranslation
521   Цикл — for (int32 RotIndex = 0; RotIndex < RawTrack.RotKeys.Num(); ++RotIndex)
523     Записывает в RawTrack.RotKeys[RotIndex] значение RawTrack.RotKeys[RotIndex] * InvRefBoneRotation
524     Вызывает RawTrack.RotKeys[RotIndex].Normalize()
528   Если (RawTrack.ScaleKeys.Num() > 0)
530     Объявляет — const FVector3f& RefBoneScale = (BasePoseTrack.ScaleKeys.Num() > 0)? BasePoseTrack.ScaleKeys[0] : FVector3f::OneVector;
531     Объявляет — const FVector3f InvRefBoneScale = (FVector3f)FTransform::GetSafeScaleReciprocal((FVector)RefBoneScale);
534     Цикл — for (int32 ScaleIndex = 0; ScaleIndex < RawTrack.ScaleKeys.Num(); ++ScaleIndex)
538       Записывает в RawTrack.ScaleKeys[ScaleIndex] значение (RawTrack.ScaleKeys[ScaleIndex] * InvRefBoneScale) - 1.f
```

<a id="sym-1313122"></a>

## UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 544 · function

```
void UAnimCompress_RemoveLinearKeys::ConvertToRelativeSpace(const FCompressibleAnimData & CompressibleAnimData,TArray<FTranslationTrack> & TranslationData,TArray<FRotationTrack> & RotationData,TArray<FScaleTrack> & ScaleData) const
```

AST · строки 544–590

```
551 Объявляет — const int32 NumTracks = CompressibleAnimData.RawAnimationData.Num();
552 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
554   Объявляет — const FRawAnimSequenceTrack& BasePoseTrack = CompressibleAnimData.AdditiveBaseAnimationData[TrackIndex];
558   Объявляет — const FQuat4f InvRefBoneRotation = BasePoseTrack.RotKeys[0].Inverse();
559   Объявляет — const FVector3f InvRefBoneTranslation = -BasePoseTrack.PosKeys[0];
562   Объявляет — FTranslationTrack& TranslationTrack = TranslationData[TrackIndex];
563   Цикл — for (int32 KeyIndex = 0; KeyIndex < TranslationTrack.PosKeys.Num(); ++KeyIndex)
565     Обновляет TranslationTrack.PosKeys[KeyIndex] операцией += с InvRefBoneTranslation
569   Объявляет — FRotationTrack& RotationTrack = RotationData[TrackIndex];
570   Цикл — for (int32 KeyIndex = 0; KeyIndex < RotationTrack.RotKeys.Num(); ++KeyIndex)
572     Записывает в RotationTrack.RotKeys[KeyIndex] значение RotationTrack.RotKeys[KeyIndex] * InvRefBoneRotation
573     Вызывает RotationTrack.RotKeys[KeyIndex].Normalize()
577   Если (ScaleData.Num() > 0)
579     Объявляет — const FVector3f& RefBoneScale = (BasePoseTrack.ScaleKeys.Num() > 0)? BasePoseTrack.ScaleKeys[0] : FVector3f::OneVector;
580     Объявляет — const FVector3f InvRefBoneScale = (FVector3f)FTransform::GetSafeScaleReciprocal((FVector)RefBoneScale);
583     Объявляет — FScaleTrack& ScaleTrack = ScaleData[TrackIndex];
584     Цикл — for (int32 KeyIndex = 0; KeyIndex < ScaleTrack.ScaleKeys.Num(); ++KeyIndex)
586       Записывает в ScaleTrack.ScaleKeys[KeyIndex] значение (ScaleTrack.ScaleKeys[KeyIndex] * InvRefBoneScale) - 1.f
```

<a id="sym-1313123"></a>

## UAnimCompress_RemoveLinearKeys::ProcessAnimationTracks

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 592 · function

```
void UAnimCompress_RemoveLinearKeys::ProcessAnimationTracks(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,TArray<FTranslationTrack> & PositionTracks,TArray<FRotationTrack> & RotationTracks,TArray<FScaleTrack> & ScaleTracks)
```

AST · строки 592–1019

```
600 Объявляет — const int32 NumBones = CompressibleAnimData.BoneData.Num();
601 Объявляет — const int32 NumKeys = CompressibleAnimData.NumberOfKeys;
602 Объявляет — const float SequenceLength = CompressibleAnimData.SequenceLength;
603 Объявляет — const int32 LastFrame = NumKeys-1;
604 Объявляет — const float FrameRate = (float)(LastFrame) / SequenceLength;
605 Объявляет — const float TimePerFrame = SequenceLength / (float)(LastFrame);
607 Объявляет — const TArray<FTransform>& RefPose = CompressibleAnimData.RefLocalPoses;
608 Объявляет — const bool bHasScale = (ScaleTracks.Num() > 0);
611 Объявляет — const float ClampedParentKeyScale = FMath::Max(ParentKeyScale, 1.0f);
614 Объявляет — TArray<FTransform> RawWorldBones;
615 Объявляет — TArray<FTransform> NewWorldBones;
616 Вызывает RawWorldBones.Empty(NumBones * NumKeys)
617 Вызывает NewWorldBones.Empty(NumBones * NumKeys)
618 Вызывает RawWorldBones.AddZeroed(NumBones * NumKeys)
619 Вызывает NewWorldBones.AddZeroed(NumBones * NumKeys)
622 Объявляет — TArray<int32> EndEffectors;
623 Вызывает EndEffectors.Empty(NumBones)
626 Объявляет — TArray<FTransform> BoneAtoms;
629 Цикл — for ( int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex )
631   Если (CompressibleAnimData.IsCancelled())
633     Завершает вызов без значения
636   Вызывает UpdateWorldBoneTransformTable( CompressibleAnimData, OutCompressedData, RefPose, BoneIndex, true, RawWorldBones)
645   Объявляет — const FBoneData& Bone = CompressibleAnimData.BoneData[BoneIndex];
646   Если (Bone.IsEndEffector())
648     Вызывает EndEffectors.Add(BoneIndex)
652 Объявляет — TArray<int32> TargetBoneIndices;
654 Цикл — for ( int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex )
656   Если (CompressibleAnimData.IsCancelled())
658     Завершает вызов без значения
660   Объявляет — const FBoneData& Bone = CompressibleAnimData.BoneData[BoneIndex];
661   Объявляет — const int32 ParentBoneIndex = Bone.GetParent();
663   Объявляет — const int32 TrackIndex = FAnimationUtils::GetAnimTrackIndexForSkeletonBone(BoneIndex, CompressibleAnimData.TrackToSkeletonMapTable);
665   Если (TrackIndex != INDEX_NONE)
668     Объявляет — FRotationTrack& RotTrack = RotationTracks[TrackIndex];
669     Объявляет — FTranslationTrack& TransTrack = PositionTracks[TrackIndex];
670     Объявляет — const int32 NumRotKeys = RotTrack.RotKeys.Num();
671     Объявляет — const int32 NumPosKeys = TransTrack.PosKeys.Num();
672     Объявляет — const int32 NumScaleKeys = (bHasScale)? ScaleTracks[TrackIndex].ScaleKeys.Num() : 0;
674     Вызывает check( (NumPosKeys == 1) || (NumRotKeys == 1) || (NumPosKeys == NumRotKeys) )
677     Вызывает TargetBoneIndices.Reset(NumBones)
679     Объявляет — int32 HighestTargetBoneIndex = BoneIndex;
680     Объявляет — int32 FurthestTargetBoneIndex = BoneIndex;
681     Объявляет — int32 ShortestChain = 0;
682     Объявляет — float OffsetLength= -1.0f;
683     Цикл — for (int32 EffectorIndex=0; EffectorIndex < EndEffectors.Num(); ++EffectorIndex)
685       Объявляет — const int32 EffectorBoneIndex = EndEffectors[EffectorIndex];
686       Объявляет — const FBoneData& EffectorBoneData = CompressibleAnimData.BoneData[EffectorBoneIndex];
688       Объявляет — int32 RootIndex = EffectorBoneData.BonesToRoot.Find(BoneIndex);
689       Если (RootIndex != INDEX_NONE)
691         Если (ShortestChain == 0 || (RootIndex+1) < ShortestChain)
693           Записывает в ShortestChain значение (RootIndex+1)
695         Вызывает TargetBoneIndices.Add(EffectorBoneIndex)
696         Записывает в HighestTargetBoneIndex значение FMath::Max(HighestTargetBoneIndex, EffectorBoneIndex)
697         Объявляет — float ChainLength= 0.0f;
698         Цикл — for (long FamilyIndex=0; FamilyIndex < RootIndex; ++FamilyIndex)
700           Объявляет — const int32 NextParentBoneIndex= EffectorBoneData.BonesToRoot[FamilyIndex];
701           Обновляет ChainLength операцией += с RefPose[NextParentBoneIndex].GetTranslation().Size()
704         Если (ChainLength > OffsetLength)
706           Записывает в FurthestTargetBoneIndex значение EffectorBoneIndex
707           Записывает в OffsetLength значение ChainLength
714     Если (bRetarget)
716       Если (NumScaleKeys > 0 && ParentBoneIndex != INDEX_NONE)
719         Вызывает UpdateWorldBoneTransformRange( CompressibleAnimData, OutCompressedData, RefPose, PositionTracks, RotationTracks, ScaleTracks, BoneIndex, HighestTargetBoneIndex, false, NewWorldBones)
731         Объявляет — FScaleTrack& ScaleTrack = ScaleTracks[TrackIndex];
734         Цикл — for ( int32 KeyIndex = 0; KeyIndex < NumScaleKeys; ++KeyIndex )
736           Объявляет — FVector3f& Key= ScaleTrack.ScaleKeys[KeyIndex];
738           Объявляет — const int32 FrameIndex= FMath::Clamp(KeyIndex, 0, LastFrame);
739           Объявляет — const FTransform& NewWorldParent = NewWorldBones[(ParentBoneIndex*NumKeys) + FrameIndex];
740           Объявляет — const FTransform& RawWorldChild = RawWorldBones[(BoneIndex*NumKeys) + FrameIndex];
741           Объявляет — const FTransform& RelTM = (RawWorldChild.GetRelativeTransform(NewWorldParent));
742           Объявляет — const FTransform Delta = FTransform(RelTM);
744           Записывает в Key значение (FVector3f)Delta.GetScale3D()
748       Если (NumRotKeys > 0 && ParentBoneIndex != INDEX_NONE)
750         Если (HighestTargetBoneIndex == BoneIndex)
752           Цикл — for ( int32 KeyIndex = 0; KeyIndex < NumRotKeys; ++KeyIndex )
754             Объявляет — FQuat4f& Key = RotTrack.RotKeys[KeyIndex];
756             Вызывает check(ParentBoneIndex != INDEX_NONE)
757             Объявляет — const int32 FrameIndex = FMath::Clamp(KeyIndex, 0, LastFrame);
758             Объявляет — FTransform NewWorldParent = NewWorldBones[(ParentBoneIndex*NumKeys) + FrameIndex];
759             Объявляет — FTransform RawWorldChild = RawWorldBones[(BoneIndex*NumKeys) + FrameIndex];
760             Объявляет — const FTransform& RelTM = (RawWorldChild.GetRelativeTransform(NewWorldParent));
761             Объявляет — FQuat Rot = FTransform(RelTM).GetRotation();
763             Объявляет — const FQuat4f& AlignedKey = EnforceShortestArc(Key,FQuat4f(Rot));
764             Записывает в Key значение AlignedKey
767         Иначе
770           Вызывает UpdateWorldBoneTransformRange( CompressibleAnimData, OutCompressedData, RefPose, PositionTracks, RotationTracks, ScaleTracks, BoneIndex, HighestTargetBoneIndex, false, NewWorldBones)
783           Цикл — for ( int32 KeyIndex = 0; KeyIndex < NumRotKeys; ++KeyIndex )
785             Объявляет — FQuat4f& Key = RotTrack.RotKeys[KeyIndex];
787             Объявляет — const int32 FrameIndex = FMath::Clamp(KeyIndex, 0, LastFrame);
789             Объявляет — const FTransform& NewWorldTransform = NewWorldBones[(BoneIndex*NumKeys) + FrameIndex];
791             Объявляет — const FTransform& DesiredChildTransform = RawWorldBones[(FurthestTargetBoneIndex*NumKeys) + FrameIndex].GetRelativeTransform(NewWorldTransform);
792             Объявляет — const FTransform& CurrentChildTransform = NewWorldBones[(FurthestTargetBoneIndex*NumKeys) + FrameIndex].GetRelativeTransform(NewWorldTransform);
795             Объявляет — const FVector& CurrentHeading = CurrentChildTransform.GetTranslation();
796             Объявляет — const FVector& DesiredHeading = DesiredChildTransform.GetTranslation();
799             Если (!CurrentHeading.IsNearlyZero() && !DesiredHeading.IsNearlyZero())
801               Объявляет — const float DotResult = CurrentHeading.GetSafeNormal() | DesiredHeading.GetSafeNormal();
804               Если (DotResult < 1.0f && DotResult > 0.5f)
806                 Объявляет — FQuat4f Adjustment= FQuat4f::FindBetweenVectors((FVector3f)CurrentHeading, (FVector3f)DesiredHeading);
807                 Записывает в Adjustment значение EnforceShortestArc(FQuat4f::Identity, Adjustment)
809                 Объявляет — const FVector3f Test = Adjustment.RotateVector((FVector3f)CurrentHeading);
810                 Объявляет — const float DeltaSqr = (Test - (FVector3f)DesiredHeading).SizeSquared();
811                 Если (DeltaSqr < FMath::Square(0.001f))
813                   Объявляет — FQuat4f NewKey = Adjustment * Key;
814                   Вызывает NewKey.Normalize()
816                   Объявляет — const FQuat4f& AlignedKey = EnforceShortestArc(Key, NewKey);
817                   Записывает в Key значение AlignedKey
825       Если (NumPosKeys > 0 && ParentBoneIndex != INDEX_NONE)
828         Вызывает UpdateWorldBoneTransformRange( CompressibleAnimData, OutCompressedData, RefPose, PositionTracks, RotationTracks, ScaleTracks, BoneIndex, HighestTargetBoneIndex, false, NewWorldBones)
841         Цикл — for ( int32 KeyIndex = 0; KeyIndex < NumPosKeys; ++KeyIndex )
843           Объявляет — FVector3f& Key= TransTrack.PosKeys[KeyIndex];
845           Объявляет — const int32 FrameIndex= FMath::Clamp(KeyIndex, 0, LastFrame);
846           Объявляет — FTransform NewWorldParent = NewWorldBones[(ParentBoneIndex*NumKeys) + FrameIndex];
847           Объявляет — FTransform RawWorldChild = RawWorldBones[(BoneIndex*NumKeys) + FrameIndex];
848           Объявляет — const FTransform& RelTM = RawWorldChild.GetRelativeTransform(NewWorldParent);
849           Объявляет — const FTransform Delta = FTransform(RelTM);
850           Вызывает ensure (!Delta.ContainsNaN())
852           Записывает в Key значение (FVector3f)Delta.GetTranslation()
859     Объявляет — int32 GuideTrackIndex = INDEX_NONE;
860     Если (ClampedParentKeyScale > 1.0f)
862       Цикл — for (long FamilyIndex=0; (FamilyIndex < Bone.BonesToRoot.Num()) && (GuideTrackIndex == INDEX_NONE); ++FamilyIndex)
864         Объявляет — const int32 NextParentBoneIndex= Bone.BonesToRoot[FamilyIndex];
866         Записывает в GuideTrackIndex значение FAnimationUtils::GetAnimTrackIndexForSkeletonBone(NextParentBoneIndex, CompressibleAnimData.TrackToSkeletonMapTable)
871     Вызывает UpdateWorldBoneTransformRange( CompressibleAnimData, OutCompressedData, RefPose, PositionTracks, RotationTracks, ScaleTracks, BoneIndex, HighestTargetBoneIndex, false, NewWorldBones)
884     Вызывает UpdateBoneAtomList(CompressibleAnimData, OutCompressedData, BoneIndex, TrackIndex, NumKeys, TimePerFrame, BoneAtoms)
889     Объявляет — float EndEffectorTolerance = MaxEffectorDiff;
890     Если (ShortestChain <= 1)
892       Записывает в EndEffectorTolerance значение MinEffectorDiff
896     Объявляет — TArray<float>* GuidanceTrack = nullptr;
897     Объявляет — float GuidanceScale = 1.0f;
898     Если (GuideTrackIndex != INDEX_NONE)
900       Объявляет — FTranslationTrack& GuideTransTrack = PositionTracks[GuideTrackIndex];
901       Записывает в GuidanceTrack значение &GuideTransTrack.Times
902       Записывает в GuidanceScale значение ClampedParentKeyScale
907     Если (TargetBoneIndices.Num() == 0)
909       Вызывает TargetBoneIndices.Add(BoneIndex)
912     Если (bActuallyFilterLinearKeys)
914       Если (bHasScale)
916         Объявляет — FScaleTrack& ScaleTrack = ScaleTracks[TrackIndex];
918         Вызывает FilterLinearKeysTemplate<ScaleAdapter>( ScaleTrack.ScaleKeys, ScaleTrack.Times, BoneAtoms, GuidanceTrack, RawWorldBones, NewWorldBones, TargetBoneIndices, NumKeys, BoneIndex, ParentBoneIndex, GuidanceScale, MaxScaleDiff, EndEffectorTolerance, EffectorDiffSocket, CompressibleAnimData.BoneData)
936         Вызывает UpdateWorldBoneTransformRange( CompressibleAnimData, OutCompressedData, RefPose, PositionTracks, RotationTracks, ScaleTracks, BoneIndex, HighestTargetBoneIndex, false, NewWorldBones)
949         Вызывает UpdateBoneAtomList(CompressibleAnimData, OutCompressedData, BoneIndex, TrackIndex, NumKeys, TimePerFrame, BoneAtoms)
953       Вызывает FilterLinearKeysTemplate<TranslationAdapter>( TransTrack.PosKeys, TransTrack.Times, BoneAtoms, GuidanceTrack, RawWorldBones, NewWorldBones, TargetBoneIndices, NumKeys, BoneIndex, ParentBoneIndex, GuidanceScale, MaxPosDiff, EndEffectorTolerance, EffectorDiffSocket, CompressibleAnimData.BoneData)
971       Вызывает UpdateWorldBoneTransformRange( CompressibleAnimData, OutCompressedData, RefPose, PositionTracks, RotationTracks, ScaleTracks, BoneIndex, HighestTargetBoneIndex, false, NewWorldBones)
984       Вызывает UpdateBoneAtomList(CompressibleAnimData, OutCompressedData, BoneIndex, TrackIndex, NumKeys, TimePerFrame, BoneAtoms)
987       Вызывает FilterLinearKeysTemplate<RotationAdapter>( RotTrack.RotKeys, RotTrack.Times, BoneAtoms, GuidanceTrack, RawWorldBones, NewWorldBones, TargetBoneIndices, NumKeys, BoneIndex, ParentBoneIndex, GuidanceScale, MaxAngleDiff, EndEffectorTolerance, EffectorDiffSocket, CompressibleAnimData.BoneData)
1007   Вызывает UpdateWorldBoneTransformRange( CompressibleAnimData, OutCompressedData, RefPose, PositionTracks, RotationTracks, ScaleTracks, BoneIndex, BoneIndex, false, NewWorldBones)
```

<a id="sym-1313124"></a>

## UAnimCompress_RemoveLinearKeys::CompressUsingUnderlyingCompressor

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 1021 · function

```
void UAnimCompress_RemoveLinearKeys::CompressUsingUnderlyingCompressor(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutCompressedData,const TArray<FTranslationTrack> & TranslationData,const TArray<FRotationTrack> & RotationData,const TArray<FScaleTrack> & ScaleData,const bool bFinalPass)
```

AST · строки 1021–1044

```
1029 Вызывает BitwiseCompressAnimationTracks( CompressibleAnimData, OutCompressedData, static_cast<AnimationCompressionFormat>(TranslationCompressionFormat), static_cast<AnimationCompressionFormat>(RotationCompressionFormat), static_cast<AnimationCompressionFormat>(ScaleCompressionFormat), TranslationData, RotationData, ScaleData, true)
1041 Объявляет — FUECompressedAnimDataMutable& AnimData = static_cast<FUECompressedAnimDataMutable&>(*OutCompressedData.AnimData);
1042 Записывает в AnimData.KeyEncodingFormat значение AKF_VariableKeyLerp
1043 Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
```

<a id="sym-1313125"></a>

## UAnimCompress_RemoveLinearKeys::DoReduction

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 1046 · function

```
bool UAnimCompress_RemoveLinearKeys::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

AST · строки 1046–1119

```
1048 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1051   Объявляет — const bool bRunningProcessor = bRetarget || bActuallyFilterLinearKeys;
1054   Объявляет — const bool bNeedToConvertBackToAdditive = bRunningProcessor ? CompressibleAnimData.bIsValidAdditive : false;
1056   Объявляет — TUniquePtr<FCompressibleAnimData> TempConvertedAnimData;
1058   Если (bNeedToConvertBackToAdditive)
1060     Записывает в TempConvertedAnimData значение MakeUnique<FCompressibleAnimData>(CompressibleAnimData)
1061     Вызывает ConvertFromRelativeSpace(*TempConvertedAnimData)
1064   Объявляет — const FCompressibleAnimData& CompressibleDataToOperateOn = bNeedToConvertBackToAdditive ? *TempConvertedAnimData : CompressibleAnimData;
1067   Объявляет — TArray<FTranslationTrack> TranslationData;
1068   Объявляет — TArray<FRotationTrack> RotationData;
1069   Объявляет — TArray<FScaleTrack> ScaleData;
1070   Вызывает SeparateRawDataIntoTracks(CompressibleDataToOperateOn.RawAnimationData, CompressibleDataToOperateOn.SequenceLength, TranslationData, RotationData, ScaleData)
1072   Вызывает check(OutResult.CompressionUserData == nullptr)
1073   Записывает в OutResult.CompressionUserData значение FilterBeforeMainKeyRemoval(CompressibleDataToOperateOn, TranslationData, RotationData, ScaleData)
1075   Если (bRunningProcessor)
1077     Ветка препроцессора — #if TIME_LINEAR_KEY_REMOVAL
1078       Объявляет — double TimeStart = FPlatformTime::Seconds();
1081     Вызывает CompressUsingUnderlyingCompressor( CompressibleDataToOperateOn, OutResult, TranslationData, RotationData, ScaleData, false)
1090     Вызывает ProcessAnimationTracks( CompressibleDataToOperateOn, OutResult, TranslationData, RotationData, ScaleData)
1097     Ветка препроцессора — #if TIME_LINEAR_KEY_REMOVAL
1098       Объявляет — double ElapsedTime = FPlatformTime::Seconds() - TimeStart;
1099       Вызывает UE_LOGF(LogAnimationCompression, Log, "ProcessAnimationTracks time is (%f) seconds",ElapsedTime)
1102     Если (bNeedToConvertBackToAdditive)
1104       Вызывает ConvertToRelativeSpace(CompressibleDataToOperateOn, TranslationData, RotationData, ScaleData)
1109   Вызывает CompressUsingUnderlyingCompressor( CompressibleAnimData, OutResult, TranslationData, RotationData, ScaleData, true)
1118 Возвращает true
```

<a id="sym-1313126"></a>

## UAnimCompress_RemoveLinearKeys::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveLinearKeys.cpp, строка 1121 · function

```
void UAnimCompress_RemoveLinearKeys::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 1121–1134

```
1123 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
1124 Операция — Ar << MaxPosDiff
1125 Операция — Ar << MaxAngleDiff
1126 Операция — Ar << MaxScaleDiff
1127 Операция — Ar << MaxEffectorDiff
1128 Операция — Ar << MinEffectorDiff
1129 Операция — Ar << EffectorDiffSocket
1130 Операция — Ar << ParentKeyScale
1131 Объявляет — uint8 Flags = MakeBitForFlag(bRetarget, 0) + MakeBitForFlag(bActuallyFilterLinearKeys, 1);
1133 Операция — Ar << Flags
```

<a id="sym-1313127"></a>

## UAnimCompress_RemoveTrivialKeys::UAnimCompress_RemoveTrivialKeys

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveTrivialKeys.cpp, строка 12 · function

```
UAnimCompress_RemoveTrivialKeys::UAnimCompress_RemoveTrivialKeys(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в Description значение TEXT("Remove Trivial Keys")
16 Записывает в MaxPosDiff значение TRANSLATION_ZEROING_THRESHOLD
17 Записывает в MaxAngleDiff значение QUATERNION_ZEROING_THRESHOLD
18 Записывает в MaxScaleDiff значение SCALE_ZEROING_THRESHOLD
```

<a id="sym-1313128"></a>

## UAnimCompress_RemoveTrivialKeys::DoReduction

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveTrivialKeys.cpp, строка 22 · function

```
bool UAnimCompress_RemoveTrivialKeys::DoReduction(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

AST · строки 22–55

```
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Объявляет — TArray<FTranslationTrack> TranslationData;
27   Объявляет — TArray<FRotationTrack> RotationData;
28   Объявляет — TArray<FScaleTrack> ScaleData;
29   Вызывает SeparateRawDataIntoTracks( CompressibleAnimData.RawAnimationData, CompressibleAnimData.SequenceLength, TranslationData, RotationData, ScaleData )
32   Вызывает FilterTrivialKeys(TranslationData, RotationData, ScaleData, MaxPosDiff, MaxAngleDiff, MaxScaleDiff)
35   Объявляет — FUECompressedAnimDataMutable& AnimData = static_cast<FUECompressedAnimDataMutable&>(*OutResult.AnimData);
36   Записывает в AnimData.KeyEncodingFormat значение AKF_ConstantKeyLerp
37   Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
40   Вызывает BitwiseCompressAnimationTracks( CompressibleAnimData, OutResult, static_cast<AnimationCompressionFormat>(TranslationCompressionFormat), static_cast<AnimationCompressionFormat>(RotationCompressionFormat), static_cast<AnimationCompressionFormat>(ScaleCompressionFormat), TranslationData, RotationData, ScaleData)
51   Вызывает AnimationFormat_SetInterfaceLinks(AnimData)
54 Возвращает true
```

<a id="sym-1313129"></a>

## UAnimCompress_RemoveTrivialKeys::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCompress_RemoveTrivialKeys.cpp, строка 57 · function

```
void UAnimCompress_RemoveTrivialKeys::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 57–63

```
59 Вызывает Super::PopulateDDCKey(KeyArgs, Ar)
60 Операция — Ar << MaxPosDiff
61 Операция — Ar << MaxAngleDiff
62 Операция — Ar << MaxScaleDiff
```

<a id="sym-1313130"></a>

## FDerivedDataAnimationCompression::FDerivedDataAnimationCompression

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.cpp, строка 19 · function

```
FDerivedDataAnimationCompression::FDerivedDataAnimationCompression(const TCHAR * InTypeName,const FString & InAssetDDCKey)
```

AST · строки 19–24

```
20 Инициализирует — : TypeName(InTypeName) , AssetDDCKey(InAssetDDCKey)
22 Пустое тело функции.
```

<a id="sym-1313131"></a>

## FDerivedDataAnimationCompression::~FDerivedDataAnimationCompression

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.cpp, строка 26 · function

```
FDerivedDataAnimationCompression::~FDerivedDataAnimationCompression()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1313132"></a>

## FDerivedDataAnimationCompression::GetVersionString

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.cpp, строка 30 · function

```
const TCHAR * FDerivedDataAnimationCompression::GetVersionString() const
```

AST · строки 30–33

```
32 Возвращает *UE::Anim::Compression::AnimationCompressionVersionString
```

<a id="sym-1313133"></a>

## FDerivedDataAnimationCompression::GetDebugContextString

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.cpp, строка 35 · function

```
FString FDerivedDataAnimationCompression::GetDebugContextString() const
```

AST · строки 35–39

```
37 Вызывает check(DataToCompressPtr.IsValid())
38 Возвращает DataToCompressPtr->FullName
```

<a id="sym-1313134"></a>

## FDerivedDataAnimationCompression::Build

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.cpp, строка 41 · function

```
bool FDerivedDataAnimationCompression::Build(TArray<uint8> & OutDataArray)
```

AST · строки 41–105

```
43 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDerivedDataAnimationCompression::Build)
45 Объявляет — const double CompressionStartTime = FPlatformTime::Seconds();
47 Вызывает check(DataToCompressPtr.IsValid())
48 Объявляет — FCompressibleAnimData& DataToCompress = *DataToCompressPtr.Get();
49 Объявляет — FCompressedAnimSequence OutData;
51 Если (DataToCompress.IsCancelled())
53   Возвращает false
56 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimCompressionDerivedData)
57 Вызывает UE_LOGF(LogAnimationCompression, Log, "Building Anim DDC data for %ls", *DataToCompress.FullName)
59 Объявляет — FCompressibleAnimDataResult CompressionResult;
61 Объявляет — bool bCompressionSuccessful = false;
63 Если (DataToCompress.FetchData(DataToCompress.TargetPlatform))
65   Вызывает DataToCompress.Update(OutData)
67   Объявляет — const bool bBoneCompressionOk = FAnimationUtils::CompressAnimBones(DataToCompress, CompressionResult);
68   Если (DataToCompress.IsCancelled())
70     Возвращает false
72   Объявляет — const bool bCurveCompressionOk = FAnimationUtils::CompressAnimCurves(DataToCompress, OutData);
74   Записывает в bCompressionSuccessful значение bBoneCompressionOk && bCurveCompressionOk
76   Ветка препроцессора — #if DO_CHECK
77     Объявляет — FString CompressionName = DataToCompress.BoneCompressionSettings->GetFullName();
79     Вызывает ensureMsgf(bCompressionSuccessful, TEXT("Anim Compression failed for Sequence '%s' with compression scheme '%s': compressed data empty"), *DataToCompress.FullName, *CompressionName)
84 Иначе
86   Вызывает UE_LOGF(LogAnimationCompression, Log, "Failed to fetch FCompressibleAnimData data for %ls", *DataToCompress.FullName)
90 Записывает в bCompressionSuccessful значение bCompressionSuccessful && !DataToCompress.IsCancelled()
92 Если (bCompressionSuccessful)
94   Записывает в OutData.CompressedByteStream значение MoveTemp(CompressionResult.CompressedByteStream)
95   Записывает в OutData.CompressedDataStructure значение MoveTemp(CompressionResult.AnimData)
96   Записывает в OutData.BoneCompressionCodec значение CompressionResult.Codec
98   Объявляет — FMemoryWriter Ar(OutDataArray, true);
99   Записывает в OutData.CompressedRawData значение DataToCompress.RawAnimationData
100   Записывает в OutData.OwnerName значение DataToCompress.AnimFName
101   Вызывает OutData.SerializeCompressedData(Ar, true, nullptr, nullptr, DataToCompress.BoneCompressionSettings, DataToCompress.CurveCompressionSettings)
104 Возвращает bCompressionSuccessful
```

<a id="sym-1313135"></a>

## FDerivedDataAnimationCompression::FDerivedDataAnimationCompression

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 32 · prototype

```
FDerivedDataAnimationCompression::FDerivedDataAnimationCompression(const TCHAR * InTypeName,const FString & InAssetDDCKey)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313130)

<a id="sym-1313136"></a>

## FDerivedDataAnimationCompression::~FDerivedDataAnimationCompression

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 33 · prototype

```
FDerivedDataAnimationCompression::~FDerivedDataAnimationCompression()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313131)

<a id="sym-1313137"></a>

## FDerivedDataAnimationCompression::SetCompressibleData

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 35 · function

```
void FDerivedDataAnimationCompression::SetCompressibleData(FCompressibleAnimRef InCompressibleAnimData)
```

Выполняет присваивание DataToCompressPtr из InCompressibleAnimData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в DataToCompressPtr значение InCompressibleAnimData
```

<a id="sym-1313138"></a>

## FDerivedDataAnimationCompression::GetCompressibleData

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 40 · function

```
FCompressibleAnimPtr FDerivedDataAnimationCompression::GetCompressibleData() const
```

AST · строки 40–40

```
40 Возвращает DataToCompressPtr
```

<a id="sym-1313139"></a>

## FDerivedDataAnimationCompression::GetMemoryUsage

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 42 · function

```
uint64 FDerivedDataAnimationCompression::GetMemoryUsage() const
```

AST · строки 42–45

```
44 Возвращает DataToCompressPtr.IsValid() ? DataToCompressPtr->GetApproxMemoryUsage() : 0
```

<a id="sym-1313140"></a>

## FDerivedDataAnimationCompression::GetPluginName

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 47 · function

```
const TCHAR * FDerivedDataAnimationCompression::GetPluginName() const
```

AST · строки 47–50

```
49 Возвращает TypeName
```

<a id="sym-1313141"></a>

## FDerivedDataAnimationCompression::GetVersionString

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 52 · prototype

```
const TCHAR * FDerivedDataAnimationCompression::GetVersionString() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313132)

<a id="sym-1313142"></a>

## FDerivedDataAnimationCompression::GetPluginSpecificCacheKeySuffix

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 54 · function

```
FString FDerivedDataAnimationCompression::GetPluginSpecificCacheKeySuffix() const
```

AST · строки 54–57

```
56 Возвращает AssetDDCKey
```

<a id="sym-1313143"></a>

## FDerivedDataAnimationCompression::GetDebugContextString

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 59 · prototype

```
FString FDerivedDataAnimationCompression::GetDebugContextString() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313133)

<a id="sym-1313144"></a>

## FDerivedDataAnimationCompression::IsBuildThreadsafe

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 61 · function

```
bool FDerivedDataAnimationCompression::IsBuildThreadsafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-1313145"></a>

## FDerivedDataAnimationCompression::Build

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 66 · prototype

```
bool FDerivedDataAnimationCompression::Build(TArray<uint8> & OutDataArray)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313134)

<a id="sym-1313146"></a>

## FDerivedDataAnimationCompression::CanBuild

Source/Runtime/Engine/Private/Animation/AnimCompressionDerivedData.h, строка 69 · function

```
bool FDerivedDataAnimationCompression::CanBuild()
```

Возвращает результат DataToCompressPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает DataToCompressPtr.IsValid()
```

<a id="sym-1313147"></a>

## ICompressedAnimData::ICompressedAnimData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 46 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ICompressedAnimData::ICompressedAnimData(const ICompressedAnimData &)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1313148"></a>

## ICompressedAnimData::operator =

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 47 · prototype

```
ICompressedAnimData & ICompressedAnimData::operator =(const ICompressedAnimData &)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1313149"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 55 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCompressibleAnimData::FCompressibleAnimData(const FCompressibleAnimData &)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1313150"></a>

## FCompressibleAnimData::operator =

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 56 · prototype

```
FCompressibleAnimData & FCompressibleAnimData::operator =(const FCompressibleAnimData &)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1313151"></a>

## StripFramesEven

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 60 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void StripFramesEven(TArray<ArrayValue> & Keys,const int32 NumFrames)
```

AST · строки 60–76

```
62 Если (Keys.Num() > 1)
64   Вызывает check(Keys.Num() == NumFrames)
66   Цикл — for (int32 DstKey = 1, SrcKey = 2; SrcKey < NumFrames; ++DstKey, SrcKey += 2)
68     Записывает в Keys[DstKey] значение Keys[SrcKey]
71   Объявляет — const int32 HalfSize = (NumFrames - 1) / 2;
72   Объявляет — const int32 StartRemoval = HalfSize + 1;
74   Вызывает Keys.RemoveAt(StartRemoval, NumFrames - StartRemoval)
```

<a id="sym-1313152"></a>

## StripFramesOdd

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 79 · function

```
void StripFramesOdd(TArray<ArrayValue> & Keys,const int32 NumFrames)
```

AST · строки 79–115

```
81 Если (Keys.Num() > 1)
83   Объявляет — const int32 NewNumFrames = NumFrames / 2;
85   Объявляет — TArray<ArrayValue> NewKeys;
86   Вызывает NewKeys.Reserve(NewNumFrames)
88   Вызывает check(Keys.Num() == NumFrames)
90   Вызывает NewKeys.Add(Keys[0])
93   Объявляет — const int32 NumFramesToCalculate = NewNumFrames - 2;
96   Объявляет — const double FrameIncrement = (double)(NumFrames - 1) / (double)(NewNumFrames - 1);
98   Цикл — for (int32 Frame = 0; Frame < NumFramesToCalculate; ++Frame)
100     Объявляет — const double NextFramePosition = FrameIncrement * (Frame + 1);
101     Объявляет — const int32 Frame1 = (int32)NextFramePosition;
102     Объявляет — const float Alpha = (NextFramePosition - (double)Frame1);
104     Вызывает NewKeys.Add(AnimationCompressionUtils::Interpolate(Keys[Frame1], Keys[Frame1 + 1], Alpha))
108   Вызывает NewKeys.Add(Keys.Last())
110   Объявляет — const int32 HalfSize = (NumFrames - 1) / 2;
111   Объявляет — const int32 StartRemoval = HalfSize + 1;
113   Записывает в Keys значение MoveTemp(NewKeys)
```

<a id="sym-1313153"></a>

## StripFramesMultipler

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 118 · function

```
void StripFramesMultipler(TArray<ArrayValue> & Keys,const int32 NumFrames,int32 Rate)
```

AST · строки 118–151

```
120 Если (Keys.Num() > Rate && Rate > 1)
122   Объявляет — const int32 NewNumFrames = NumFrames / Rate;
124   Объявляет — TArray<ArrayValue> NewKeys;
125   Вызывает NewKeys.Reserve(NewNumFrames)
127   Вызывает check(Keys.Num() == NumFrames)
129   Вызывает NewKeys.Add(Keys[0])
132   Объявляет — const int32 NumFramesToCalculate = NewNumFrames - 2;
135   Объявляет — const double FrameIncrement = (double)(NumFrames - 1) / (double)(NewNumFrames - 1);
137   Цикл — for (int32 Frame = 0; Frame < NumFramesToCalculate; ++Frame)
139     Объявляет — const double NextFramePosition = FrameIncrement * (Frame + 1);
140     Объявляет — const int32 Frame1 = (int32)NextFramePosition;
141     Объявляет — const float Alpha = (NextFramePosition - (double)Frame1);
143     Вызывает NewKeys.Add(AnimationCompressionUtils::Interpolate(Keys[Frame1], Keys[Frame1 + 1], Alpha))
146   Вызывает NewKeys.Add(Keys.Last())
148   Записывает в Keys значение MoveTemp(NewKeys)
```

<a id="sym-1313154"></a>

## FByFramePoseEvalContext::FByFramePoseEvalContext

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 160 · function

```
FByFramePoseEvalContext::FByFramePoseEvalContext(const UAnimSequence * InAnimToEval)
```

AST · строки 160–162

```
161 Инициализирует — : FByFramePoseEvalContext(InAnimToEval->GetSkeleton())
162 Пустое тело функции.
```

<a id="sym-1313155"></a>

## FByFramePoseEvalContext::FByFramePoseEvalContext

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 164 · function

```
FByFramePoseEvalContext::FByFramePoseEvalContext(USkeleton * InSkeleton)
```

AST · строки 164–178

```
167 Вызывает RequiredBones.SetUseRAWData(true)
169 Вызывает check(InSkeleton)
171 Вызывает RequiredBoneIndexArray.AddUninitialized(InSkeleton->GetReferenceSkeleton().GetNum())
172 Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndexArray.Num(); ++BoneIndex)
174   Записывает в RequiredBoneIndexArray[BoneIndex] значение BoneIndex
177 Вызывает RequiredBones.InitializeTo(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::None), *InSkeleton)
```

<a id="sym-1313156"></a>

## CopyTransformToRawAnimationData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 182 · function

```
void CopyTransformToRawAnimationData(const FTransform & BoneTransform,FRawAnimSequenceTrack & Track,int32 Frame)
```

AST · строки 182–188

```
184 Записывает в Track.PosKeys[Frame] значение FVector3f(BoneTransform.GetTranslation())
185 Записывает в Track.RotKeys[Frame] значение FQuat4f(BoneTransform.GetRotation())
186 Вызывает Track.RotKeys[Frame].Normalize()
187 Записывает в Track.ScaleKeys[Frame] значение FVector3f(BoneTransform.GetScale3D())
```

<a id="sym-1313157"></a>

## GetFloatCurve

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 190 · function

```
FFloatCurve * GetFloatCurve(TArray<FFloatCurve> & FloatCurves,const FName & CurveName)
```

AST · строки 190–201

```
192 Перебор — for (FFloatCurve& Curve : FloatCurves)
194   Если (Curve.GetName() == CurveName)
196     Возвращает &Curve
200 Возвращает nullptr
```

<a id="sym-1313158"></a>

## FindOrAddCurve

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 203 · function

```
FFloatCurve * FindOrAddCurve(TArray<FFloatCurve> & FloatCurves,const FName & CurveName)
```

AST · строки 203–213

```
205 Объявляет — FFloatCurve* ReturnCurve = GetFloatCurve(FloatCurves, CurveName);
206 Если (ReturnCurve == nullptr)
208   Объявляет — FFloatCurve& NewCurve = FloatCurves.Add_GetRef(FFloatCurve(CurveName, 0));
209   Записывает в ReturnCurve значение &NewCurve
212 Возвращает ReturnCurve
```

<a id="sym-1313159"></a>

## IsNewKeyDifferent

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 215 · function

```
bool IsNewKeyDifferent(const FRichCurveKey & LastKey,float NewValue)
```

Результат определяет оператор != для левого операнда LastKey.Value и правого операнда NewValue.

AST · строки 215–218

```
217 Возвращает LastKey.Value != NewValue
```

<a id="sym-1313160"></a>

## FCompressibleAnimData::BakeOutAdditiveIntoRawData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 220 · function

```
void FCompressibleAnimData::BakeOutAdditiveIntoRawData(const FFrameRate & SampleRate,TArray<FBoneAnimationTrack> & ResampledTrackData,TArray<FFloatCurve> & FloatCurves)
```

AST · строки 220–517

```
222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompressibleAnimData::BakeOutAdditiveIntoRawData)
223 Объявляет — const UAnimSequence* AnimSequence = WeakSequence.GetEvenIfUnreachable();
224 Вызывает checkf(AnimSequence, TEXT("Animation Sequence is invalid"))
226 Объявляет — const USkeleton* Skeleton = AnimSequence->GetSkeleton();
227 Вызывает checkf(Skeleton, TEXT("No valid skeleton found"))
229 Объявляет — const bool bSelfAdditiveType = AnimSequence->RefPoseType == EAdditiveBasePoseType::ABPT_RefPose || AnimSequence->RefPoseType == EAdditiveBasePoseType::ABPT_LocalAnimFrame;
230 Объявляет — const UAnimSequence* AdditiveBaseAnimation = AnimSequence->RefPoseSeq.Get();
231 Вызывает checkf(bSelfAdditiveType || (AdditiveBaseAnimation && !AdditiveBaseAnimation->HasAnyFlags(EObjectFlags::RF_NeedPostLoad)), TEXT("Invalid additive base animation state"))
234 Объявляет — IAnimationDataModel::FEvaluationAndModificationLock Lock(*AnimSequence->GetDataModelInterface(), [this]() -> bool { return !IsCancelled(); });
239 Объявляет — TUniquePtr<IAnimationDataModel::FEvaluationAndModificationLock> AdditiveBaseLock = nullptr;
240 Если (!bSelfAdditiveType)
243   Записывает в AdditiveBaseLock значение MakeUnique<IAnimationDataModel::FEvaluationAndModificationLock>(*AdditiveBaseAnimation->GetDataModelInterface(), [this]() -> bool { return !IsCancelled(); })
249 Если (IsCancelled())
251   Завершает вызов без значения
254 Объявляет — FMemMark Mark(FMemStack::Get());
256 Объявляет — FByFramePoseEvalContext EvalContext(AnimSequence);
259 Вызывает EvalContext.RequiredBones.SetDisableRetargeting(false)
260 Вызывает EvalContext.RequiredBones.SetUseRAWData(true)
261 Вызывает EvalContext.RequiredBones.SetUseSourceData(false)
263 Объявляет — TScriptInterface<IAnimationDataModel> DataModelInterface = AnimSequence->GetDataModelInterface();
265 Объявляет — const FFrameNumber ModelNumberOfFrames = DataModelInterface->GetNumberOfFrames();
266 Объявляет — const FFrameTime ResampledFrameTime = FFrameRate::TransformTime(ModelNumberOfFrames, DataModelInterface->GetFrameRate(), SampleRate);
267 Вызывает ensureMsgf(FMath::IsNearlyZero(ResampledFrameTime.GetSubFrame()), TEXT("Incompatible resampling frame rate for animation sequence %s, frame remainder of %1.8f"), *AnimSequence->GetName(), ResampledFrameTime.GetSubFrame())
269 Объявляет — const int32 SampledFrames = ResampledFrameTime.FloorToFrame().Value;
270 Объявляет — const int32 SampledKeys = SampledFrames + 1;
272 Вызывает ResampledTrackData.SetNum(EvalContext.RequiredBoneIndexArray.Num())
273 Вызывает AdditiveBaseAnimationData.SetNum(EvalContext.RequiredBoneIndexArray.Num())
275 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
278 Цикл — for (int32 TrackIndex = 0; TrackIndex < EvalContext.RequiredBoneIndexArray.Num(); ++TrackIndex)
280   Объявляет — FBoneAnimationTrack& Track = ResampledTrackData[TrackIndex];
282   Вызывает Track.InternalTrackData.PosKeys.SetNumUninitialized(SampledKeys)
283   Вызывает Track.InternalTrackData.RotKeys.SetNumUninitialized(SampledKeys)
284   Вызывает Track.InternalTrackData.ScaleKeys.SetNumUninitialized(SampledKeys)
286   Записывает в Track.BoneTreeIndex значение TrackIndex
287   Записывает в Track.Name значение ReferenceSkeleton.GetBoneName(TrackIndex)
289   Вызывает AdditiveBaseAnimationData[TrackIndex].PosKeys.SetNumUninitialized(SampledKeys)
290   Вызывает AdditiveBaseAnimationData[TrackIndex].RotKeys.SetNumUninitialized(SampledKeys)
291   Вызывает AdditiveBaseAnimationData[TrackIndex].ScaleKeys.SetNumUninitialized(SampledKeys)
296 Объявляет — FCompactPose Pose;
297 Вызывает Pose.SetBoneContainer(&EvalContext.RequiredBones)
298 Объявляет — FCompactPose BasePose;
299 Вызывает BasePose.SetBoneContainer(&EvalContext.RequiredBones)
301 Объявляет — FAnimExtractContext ExtractContext;
303 Объявляет — FBlendedCurve Curve;
304 Объявляет — FBlendedCurve DummyBaseCurve;
306 Объявляет — TMap<FName, TArray<float, FAnimStackAllocator>> PerFrameCurveValues;
307 Цикл — for (int32 KeyIndex = 0; KeyIndex < SampledKeys; ++KeyIndex)
310   Вызывает Curve.InitFrom(EvalContext.RequiredBones)
311   Вызывает DummyBaseCurve.InitFrom(EvalContext.RequiredBones)
314   Объявляет — const double CurrentKeyTime = SampleRate.AsSeconds(KeyIndex);
316   Записывает в ExtractContext.CurrentTime значение CurrentKeyTime
318   Объявляет — UE::Anim::FStackAttributeContainer BaseAttributes;
319   Объявляет — FAnimationPoseData AnimPoseData(Pose, Curve, BaseAttributes);
320   Вызывает AnimSequence->GetAnimationPose(AnimPoseData, ExtractContext)
322   Объявляет — UE::Anim::FStackAttributeContainer AdditiveAttributes;
323   Объявляет — FAnimationPoseData AnimBasePoseData(BasePose, DummyBaseCurve, AdditiveAttributes);
324   Вызывает AnimSequence->GetAdditiveBasePose(AnimBasePoseData, ExtractContext)
327   Цикл — for (FCompactPoseBoneIndex TrackIndex(0); TrackIndex < ResampledTrackData.Num(); ++TrackIndex)
329     Вызывает CopyTransformToRawAnimationData(Pose[TrackIndex], ResampledTrackData[TrackIndex.GetInt()].InternalTrackData, KeyIndex)
330     Вызывает CopyTransformToRawAnimationData(BasePose[TrackIndex], AdditiveBaseAnimationData[TrackIndex.GetInt()], KeyIndex)
333   Если (GUseHighFidelityAdditiveCurveCompression && AnimSequence->RefPoseType == EAdditiveBasePoseType::ABPT_AnimScaled)
336     Вызывает Curve.ForEachElement([&PerFrameCurveValues, KeyIndex, SampledKeys](const UE::Anim::FCurveElement& InElement) { TArray<float, FAnimStackAllocator>& Values = PerFrameCurveValues.FindOrAdd(InElement.Name); if (Values.IsEmpty()) { Values.SetNumZeroed(SampledKeys); } Values[KeyIndex] = InElement.Value; })
346   Иначе
348     Объявляет — const double PreviousKeyTime = SampleRate.AsSeconds(KeyIndex - 1);
349     Объявляет — const FFrameTime CurrentFrameTime = KeyIndex;
351     Вызывает Curve.ForEachElement([this, &FloatCurves, KeyIndex, PreviousKeyTime, CurrentKeyTime, CurrentFrameTime, &SampleRate](const UE::Anim::FCurveElement& InElement) { const float CurveWeight = InElement.Value; FFloatCurve* RawCurve = GetFloatCurve(FloatCurves, InElement.Name); if (!RawCurve && !FMath::IsNearlyZero(CurveWeight)) //Only make a new curve if we are going to give it data { // curve flags don't matter much for compressed curves RawCurve = FindOrAddCurve(FloatCurves, InElement.Name); } if (RawCurve) { const bool bHasKeys = RawCurve->FloatCurve.GetNumKeys() > 0; if (!bHasKeys) { //Add pre key of 0 if (KeyIndex > 0) { RawCurve->UpdateOrAddKey(0.f, PreviousKeyTime); } } if (!bHasKeys || IsNewKeyDifferent(RawCurve->FloatCurve.GetLastKey(), CurveWeight)) { RawCurve->UpdateOrAddKey(CurveWeight, CurrentKeyTime); TArray<FRichCurveKey>& CurveKeys = RawCurve->FloatCurve.Keys; if (CurveKeys.Num() > 1) { FRichCurveKey& PrevKey = CurveKeys.Last(1); // Round to frame here as it would have been added at a specific frame boundary (though float->double conversion might mean the value is off) const FFrameTime PrevKeyTime = SampleRate.AsFrameTime(PrevKey.Time).RoundToFrame(); if (PrevKeyTime < CurrentFrameTime - 1) // Did we skip a frame, if so need to make previous key const { PrevKey.InterpMode = RCIM_Constant; } } } } })
393 Если (GUseHighFidelityAdditiveCurveCompression)
396   Если (AnimSequence->RefPoseType != EAdditiveBasePoseType::ABPT_AnimScaled)
398     Объявляет — const TArray<FFloatCurve>& SourceCurves = DataModelInterface->GetFloatCurves();
399     Перебор — for (const FFloatCurve& SourceCurve : SourceCurves)
401       Объявляет — FFloatCurve* RawCurve = FindOrAddCurve(FloatCurves, SourceCurve.GetName());
402       Записывает в RawCurve->FloatCurve значение SourceCurve.FloatCurve
404       Если (AnimSequence->RefPoseType == EAdditiveBasePoseType::ABPT_LocalAnimFrame)
406         Объявляет — const double BaseTime = AnimSequence->GetTimeAtFrame(AnimSequence->RefFrameIndex);
407         Объявляет — const float BaseValue = AnimSequence->EvaluateCurveData(SourceCurve.GetName(), BaseTime, true);
408         Если (!FMath::IsNearlyZero(BaseValue))
410           Перебор — for (FRichCurveKey& Key : RawCurve->FloatCurve.Keys)
412             Обновляет Key.Value операцией -= с BaseValue
416       Иначе
416         Если (AnimSequence->RefPoseType == EAdditiveBasePoseType::ABPT_AnimFrame && AdditiveBaseAnimation)
418           Объявляет — const double BaseTime = AdditiveBaseAnimation->GetTimeAtFrame(AnimSequence->RefFrameIndex);
419           Объявляет — const float BaseValue = AdditiveBaseAnimation->EvaluateCurveData(SourceCurve.GetName(), BaseTime, true);
420           Если (!FMath::IsNearlyZero(BaseValue))
422             Перебор — for (FRichCurveKey& Key : RawCurve->FloatCurve.Keys)
424               Обновляет Key.Value операцией -= с BaseValue
431   Иначе
431     Если (AnimSequence->RefPoseType == EAdditiveBasePoseType::ABPT_AnimScaled)
434       Объявляет — auto EvaluateAdditiveCurveAtTime = [AnimSequence, AdditiveBaseAnimation](FName CurveName, double Time) -> float { constexpr bool bEvaluateRawCurveData = true; const float SourceValue = AnimSequence->EvaluateCurveData(CurveName, Time, bEvaluateRawCurveData); check(AdditiveBaseAnimation); const double Fraction = AnimSequence->GetPlayLength() > 0.0 ? FMath::Clamp(Time / AnimSequence->GetPlayLength(), 0.0, 1.0) : 0.0; const double BaseTime = AdditiveBaseAnimation->GetPlayLength() * Fraction; return SourceValue - AdditiveBaseAnimation->EvaluateCurveData(CurveName, BaseTime, bEvaluateRawCurveData); };
444       Перебор — for (const TPair<FName, TArray<float, FAnimStackAllocator>>& Pair : PerFrameCurveValues)
446         Объявляет — const FName& CurveName = Pair.Key;
447         Объявляет — const TArray<float, FAnimStackAllocator>& FrameValues = Pair.Value;
449         Объявляет — FFloatCurve* RawCurve = nullptr;
451         Цикл — for (int32 SampledFrameIndex = 0; SampledFrameIndex < FrameValues.Num(); ++SampledFrameIndex)
453           Объявляет — const float CurveWeight = FrameValues[SampledFrameIndex];
454           Объявляет — const double CurrentKeyTime = SampleRate.AsSeconds(SampledFrameIndex);
455           Объявляет — const double PreviousKeyTime = SampleRate.AsSeconds(SampledFrameIndex - 1);
457           Если (!RawCurve && !FMath::IsNearlyZero(CurveWeight))
459             Записывает в RawCurve значение FindOrAddCurve(FloatCurves, CurveName)
462           Если (RawCurve)
464             Объявляет — const bool bHasKeys = RawCurve->FloatCurve.GetNumKeys() > 0;
465             Если (!bHasKeys)
468               Если (SampledFrameIndex > 0)
470                 Вызывает RawCurve->UpdateOrAddKey(0.f, PreviousKeyTime)
474               Вызывает RawCurve->UpdateOrAddKey(CurveWeight, CurrentKeyTime)
478             Иначе
478               Если (IsNewKeyDifferent(RawCurve->FloatCurve.GetLastKey(), CurveWeight))
480                 Вызывает RawCurve->UpdateOrAddKey(CurveWeight, CurrentKeyTime)
481                 Объявляет — TArray<FRichCurveKey>& CurveKeys = RawCurve->FloatCurve.Keys;
482                 Если (CurveKeys.Num() > 1)
484                   Объявляет — FRichCurveKey& PrevKey = CurveKeys.Last(1);
487                   Объявляет — const double KeySpan = CurrentKeyTime - PrevKey.Time;
488                   Объявляет — const double QuarterTime = PrevKey.Time + KeySpan * 0.25;
489                   Объявляет — const double ThreeQuarterTime = PrevKey.Time + KeySpan * 0.75;
491                   Объявляет — const float QuarterSample = EvaluateAdditiveCurveAtTime(CurveName, QuarterTime);
492                   Объявляет — const float ThreeQuarterSample = EvaluateAdditiveCurveAtTime(CurveName, ThreeQuarterTime);
494                   Объявляет — const bool bQuarterIsConstant = FMath::IsNearlyEqual(QuarterSample, PrevKey.Value, UE_KINDA_SMALL_NUMBER);
495                   Объявляет — const bool bThreeQuarterIsConstant = FMath::IsNearlyEqual(ThreeQuarterSample, PrevKey.Value, UE_KINDA_SMALL_NUMBER);
497                   Если (bQuarterIsConstant && bThreeQuarterIsConstant)
499                     Записывает в PrevKey.InterpMode значение RCIM_Constant
501                   Иначе
503                     Записывает в PrevKey.InterpMode значение RCIM_Linear
511     Иначе
513       Вызывает ensureAlwaysMsgf(false, TEXT("Invalid additive animation type value %i"), (int32)AnimSequence->RefPoseType)
```

<a id="sym-1313161"></a>

## FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30102

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 235 · function

```
bool FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30102()
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [this]
236 Возвращает !IsCancelled()
```

<a id="sym-1313162"></a>

## FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30202

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 244 · function

```
bool FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30202()
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [this]
245 Возвращает !IsCancelled()
```

<a id="sym-1313163"></a>

## FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30302

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 337 · function

```
FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30302(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 337–344

```
336 Захват лямбды — [&PerFrameCurveValues, KeyIndex, SampledKeys]
338 Объявляет — TArray<float, FAnimStackAllocator>& Values = PerFrameCurveValues.FindOrAdd(InElement.Name);
339 Если (Values.IsEmpty())
341   Вызывает Values.SetNumZeroed(SampledKeys)
343 Записывает в Values[KeyIndex] значение InElement.Value
```

<a id="sym-1313164"></a>

## FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30402

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 352 · function

```
FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30402(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 352–389

```
351 Захват лямбды — [this, &FloatCurves, KeyIndex, PreviousKeyTime, CurrentKeyTime, CurrentFrameTime, &SampleRate]
353 Объявляет — const float CurveWeight = InElement.Value;
354 Объявляет — FFloatCurve* RawCurve = GetFloatCurve(FloatCurves, InElement.Name);
355 Если (!RawCurve && !FMath::IsNearlyZero(CurveWeight))
358   Записывает в RawCurve значение FindOrAddCurve(FloatCurves, InElement.Name)
361 Если (RawCurve)
363   Объявляет — const bool bHasKeys = RawCurve->FloatCurve.GetNumKeys() > 0;
364   Если (!bHasKeys)
367     Если (KeyIndex > 0)
369       Вызывает RawCurve->UpdateOrAddKey(0.f, PreviousKeyTime)
373   Если (!bHasKeys || IsNewKeyDifferent(RawCurve->FloatCurve.GetLastKey(), CurveWeight))
375     Вызывает RawCurve->UpdateOrAddKey(CurveWeight, CurrentKeyTime)
376     Объявляет — TArray<FRichCurveKey>& CurveKeys = RawCurve->FloatCurve.Keys;
377     Если (CurveKeys.Num() > 1)
379       Объявляет — FRichCurveKey& PrevKey = CurveKeys.Last(1);
381       Объявляет — const FFrameTime PrevKeyTime = SampleRate.AsFrameTime(PrevKey.Time).RoundToFrame();
382       Если (PrevKeyTime < CurrentFrameTime - 1)
384         Записывает в PrevKey.InterpMode значение RCIM_Constant
```

<a id="sym-1313165"></a>

## FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30502

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 435 · function

```
float FCompressibleAnimData::BakeOutAdditiveIntoRawData::__anon28236ab30502(FName CurveName, double Time)
```

Лямбда AST · строки 435–442

```
434 Захват лямбды — [AnimSequence, AdditiveBaseAnimation]
436 Объявляет — constexpr bool bEvaluateRawCurveData = true;
437 Объявляет — const float SourceValue = AnimSequence->EvaluateCurveData(CurveName, Time, bEvaluateRawCurveData);
438 Вызывает check(AdditiveBaseAnimation)
439 Объявляет — const double Fraction = AnimSequence->GetPlayLength() > 0.0 ? FMath::Clamp(Time / AnimSequence->GetPlayLength(), 0.0, 1.0) : 0.0;
440 Объявляет — const double BaseTime = AdditiveBaseAnimation->GetPlayLength() * Fraction;
441 Возвращает SourceValue - AdditiveBaseAnimation->EvaluateCurveData(CurveName, BaseTime, bEvaluateRawCurveData)
```

<a id="sym-1313166"></a>

## FindAnimatedVirtualBones

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 519 · function

```
void FindAnimatedVirtualBones(const TArray<FBoneAnimationTrack> & AnimatedBoneTracks,const USkeleton * Skeleton,TArray<int32> & OutVirtualBoneIndices)
```

AST · строки 519–578

```
521 Объявляет — TArray<int32> SourceParents;
522 Объявляет — const TArray<FVirtualBone>& VirtualBones = Skeleton->GetVirtualBones();
523 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
524 Цикл — for (int32 VBIndex = 0; VBIndex < VirtualBones.Num(); ++VBIndex)
526   Объявляет — const FVirtualBone& VirtualBone = VirtualBones[VBIndex];
527   Если (Algo::FindBy(AnimatedBoneTracks, VirtualBone.VirtualBoneName, &FBoneAnimationTrack::Name) == nullptr)
533     Вызывает SourceParents.Reset()
534     Объявляет — bool bBuildVirtualBone = false;
537     Объявляет — int32 CurrentBone = ReferenceSkeleton.FindBoneIndex(VirtualBone.SourceBoneName);
538     Цикл с условием — while (CurrentBone != INDEX_NONE)
540       Вызывает SourceParents.Add(CurrentBone)
541       Записывает в CurrentBone значение ReferenceSkeleton.GetParentIndex(CurrentBone)
545     Записывает в CurrentBone значение ReferenceSkeleton.FindBoneIndex(VirtualBone.TargetBoneName)
547     Цикл с условием — while (!SourceParents.Contains(CurrentBone))
549       Если (Algo::FindBy(AnimatedBoneTracks, CurrentBone, &FBoneAnimationTrack::BoneTreeIndex) != nullptr)
552         Записывает в bBuildVirtualBone значение true
553         Выходит из ближайшего цикла или switch — break;
556       Записывает в CurrentBone значение ReferenceSkeleton.GetParentIndex(CurrentBone)
557       Вызывает check(CurrentBone != INDEX_NONE)
561     Объявляет — const int32 FirstCommon = SourceParents.IndexOfByKey(CurrentBone);
562     Цикл — for (int32 i = FirstCommon - 1; i >= 0; --i)
564       Если (Algo::FindBy(AnimatedBoneTracks, i, &FBoneAnimationTrack::BoneTreeIndex) != nullptr)
567         Записывает в bBuildVirtualBone значение true
568         Выходит из ближайшего цикла или switch — break;
572     Если (bBuildVirtualBone)
574       Вызывает OutVirtualBoneIndices.Add(VBIndex)
```

<a id="sym-1313167"></a>

## FCompressibleAnimData::ResampleAnimationTrackData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 580 · function

```
void FCompressibleAnimData::ResampleAnimationTrackData(const FFrameRate & SampleRate,TArray<FBoneAnimationTrack> & ResampledTrackData) const
```

AST · строки 580–712

```
582 Объявляет — UAnimSequence* AnimSequence = WeakSequence.GetEvenIfUnreachable();
583 Вызывает checkf(AnimSequence, TEXT("Animation Sequence is invalid"))
585 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ResampleAnimationTrackData)
587 Если (AnimSequence->ShouldDataModelBeValid())
589   Объявляет — TScriptInterface<IAnimationDataModel> DataModelInterface = AnimSequence->GetDataModelInterface();
590   Вызывает ensure(DataModelInterface != nullptr)
592   Объявляет — IAnimationDataModel::FEvaluationAndModificationLock Lock(*DataModelInterface, [this]() -> bool { return !IsCancelled(); });
597   Если (IsCancelled())
599     Завершает вызов без значения
602   Объявляет — FMemMark Mark(FMemStack::Get());
604   Объявляет — FByFramePoseEvalContext EvalContext(AnimSequence);
607   Вызывает EvalContext.RequiredBones.SetDisableRetargeting(true)
608   Вызывает EvalContext.RequiredBones.SetUseRAWData(true)
609   Вызывает EvalContext.RequiredBones.SetUseSourceData(false)
611   Объявляет — TArray<FName> BoneTrackNames;
612   Вызывает BoneTrackNames.Reserve(DataModelInterface->GetNumBoneTracks())
613   Вызывает DataModelInterface->GetBoneTrackNames(BoneTrackNames)
614   Объявляет — const USkeleton* MySkeleton = AnimSequence->GetSkeleton();
618   Объявляет — const FFrameNumber ModelNumberOfFrames = DataModelInterface->GetNumberOfFrames();
619   Объявляет — const FFrameTime ResampledFrameTime = FFrameRate::TransformTime(ModelNumberOfFrames, DataModelInterface->GetFrameRate(), SampleRate);
620   Вызывает ensureMsgf(FMath::IsNearlyZero(ResampledFrameTime.GetSubFrame()), TEXT("Incompatible resampling frame rate for animation sequence %s, frame remainder of %1.8f"), *AnimSequence->GetName(), ResampledFrameTime.GetSubFrame())
622   Объявляет — const int32 SampledFrames = ResampledFrameTime.FloorToFrame().Value;
623   Объявляет — const int32 SampledKeys = SampledFrames + 1;
625   Вызывает ResampledTrackData.Reset(BoneTrackNames.Num())
627   Объявляет — const FReferenceSkeleton& ReferenceSkeleton = MySkeleton->GetReferenceSkeleton();
628   Цикл — for (int32 TrackIndex = 0; TrackIndex < BoneTrackNames.Num(); ++TrackIndex)
630     Объявляет — const int32 BoneIndex = ReferenceSkeleton.FindBoneIndex(BoneTrackNames[TrackIndex]);
631     Если (BoneIndex != INDEX_NONE)
633       Объявляет — FBoneAnimationTrack& TrackData = ResampledTrackData.AddDefaulted_GetRef();
634       Записывает в TrackData.Name значение BoneTrackNames[TrackIndex]
635       Записывает в TrackData.BoneTreeIndex значение BoneIndex
637       Вызывает TrackData.InternalTrackData.PosKeys.SetNumUninitialized(SampledKeys)
638       Вызывает TrackData.InternalTrackData.RotKeys.SetNumUninitialized(SampledKeys)
639       Вызывает TrackData.InternalTrackData.ScaleKeys.SetNumUninitialized(SampledKeys)
643   Объявляет — const TArray<FVirtualBone>& VirtualBones = MySkeleton->GetVirtualBones();
644   Если (VirtualBones.Num())
646     Объявляет — TArray<int32> VirtualBoneIndices;
647     Вызывает FindAnimatedVirtualBones(ResampledTrackData, MySkeleton, VirtualBoneIndices)
649     Перебор — for (int32 VBIndex : VirtualBoneIndices)
651       Объявляет — const FVirtualBone& VirtualBone = VirtualBones[VBIndex];
652       Объявляет — FBoneAnimationTrack& TrackData = ResampledTrackData.AddDefaulted_GetRef();
654       Записывает в TrackData.Name значение VirtualBone.VirtualBoneName
656       Объявляет — const int32 VirtualBoneSkeletonIndex = ReferenceSkeleton.GetRequiredVirtualBones()[VBIndex];
657       Записывает в TrackData.BoneTreeIndex значение VirtualBoneSkeletonIndex
659       Вызывает TrackData.InternalTrackData.PosKeys.SetNumUninitialized(SampledKeys)
660       Вызывает TrackData.InternalTrackData.RotKeys.SetNumUninitialized(SampledKeys)
661       Вызывает TrackData.InternalTrackData.ScaleKeys.SetNumUninitialized(SampledKeys)
665   Объявляет — const TArray<FTransformCurve>& TransformCurves = DataModelInterface->GetTransformCurves();
666   Перебор — for (const FTransformCurve& Curve : TransformCurves)
668     Объявляет — const int32 CurveBoneIndex = ReferenceSkeleton.FindBoneIndex(Curve.GetName());
669     Если (CurveBoneIndex != INDEX_NONE && !ResampledTrackData.ContainsByPredicate([CurveBoneIndex](const FBoneAnimationTrack& Track) { return Track.BoneTreeIndex == CurveBoneIndex; }))
671       Объявляет — FBoneAnimationTrack& TrackData = ResampledTrackData.AddDefaulted_GetRef();
672       Записывает в TrackData.Name значение Curve.GetName()
673       Записывает в TrackData.BoneTreeIndex значение CurveBoneIndex
675       Вызывает TrackData.InternalTrackData.PosKeys.SetNumUninitialized(SampledKeys)
676       Вызывает TrackData.InternalTrackData.RotKeys.SetNumUninitialized(SampledKeys)
677       Вызывает TrackData.InternalTrackData.ScaleKeys.SetNumUninitialized(SampledKeys)
681   Объявляет — FCompactPose Pose;
682   Вызывает Pose.SetBoneContainer(&EvalContext.RequiredBones)
684   Объявляет — FBlendedCurve Curve;
685   Вызывает Curve.InitFrom(EvalContext.RequiredBones)
687   Объявляет — UE::Anim::FStackAttributeContainer AttributeContainer;
689   Объявляет — const FName RetargetTransformsSourceName = AnimSequence->GetRetargetTransformsSourceName();
690   Объявляет — const TArray<FTransform>& RetargetTransforms = AnimSequence->GetRetargetTransforms();
692   Цикл — for (int32 FrameIndex = 0; FrameIndex < SampledKeys; ++FrameIndex)
694     Объявляет — UE::Anim::DataModel::FEvaluationContext EvaluationContext(FFrameTime(FrameIndex), SampleRate, RetargetTransformsSourceName, RetargetTransforms);
696     Объявляет — FAnimationPoseData PoseData(Pose, Curve, AttributeContainer);
697     Вызывает DataModelInterface->Evaluate(PoseData, EvaluationContext)
699     Цикл — for (int32 TrackIndex = 0; TrackIndex < ResampledTrackData.Num(); ++TrackIndex)
701       Объявляет — FBoneAnimationTrack& TrackData = ResampledTrackData[TrackIndex];
702       Объявляет — const FTransform& Transform = Pose[EvalContext.RequiredBones.GetCompactPoseIndexFromSkeletonIndex(TrackData.BoneTreeIndex)];
704       Записывает в TrackData.InternalTrackData.PosKeys[FrameIndex] значение FVector3f(Transform.GetLocation())
705       Записывает в TrackData.InternalTrackData.RotKeys[FrameIndex] значение FQuat4f(Transform.GetRotation())
706       Вызывает TrackData.InternalTrackData.RotKeys[FrameIndex].Normalize()
707       Записывает в TrackData.InternalTrackData.ScaleKeys[FrameIndex] значение FVector3f(Transform.GetScale3D())
```

<a id="sym-1313168"></a>

## FCompressibleAnimData::ResampleAnimationTrackData::__anon28236ab30602

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 593 · function

```
bool FCompressibleAnimData::ResampleAnimationTrackData::__anon28236ab30602()
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [this]
594 Возвращает !IsCancelled()
```

<a id="sym-1313169"></a>

## FCompressibleAnimData::ResampleAnimationTrackData::__anon28236ab30702

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 669 · function

```
FCompressibleAnimData::ResampleAnimationTrackData::__anon28236ab30702(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 669–669

```
669 Захват лямбды — [CurveBoneIndex]
669 Возвращает Track.BoneTreeIndex == CurveBoneIndex
```

<a id="sym-1313170"></a>

## FCompressibleAnimData::WriteCompressionDataToJSON

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 714 · function

```
void FCompressibleAnimData::WriteCompressionDataToJSON(TArrayView<FName> OriginalTrackNames,TArrayView<FRawAnimSequenceTrack> FinalRawAnimationData,TArrayView<FName> FinalTrackNames) const
```

AST · строки 714–921

```
716 Объявляет — const bool bPositionalData = GCompressionJsonOutput.Contains(TEXT("position"));
717 Объявляет — const bool bRotationalData = GCompressionJsonOutput.Contains(TEXT("rotation"));
718 Объявляет — const bool bScalingData = GCompressionJsonOutput.Contains(TEXT("scale"));
719 Объявляет — const bool bCurveData = GCompressionJsonOutput.Contains(TEXT("curve"));
721 Если (bPositionalData || bRotationalData || bScalingData || bCurveData)
723   Объявляет — FString JSONString;
724   Объявляет — TSharedRef<TJsonStringWriter<>> Writer = TJsonStringWriter<>::Create(&JSONString);
725   Объявляет — const UEnum* InterpolationEnum = FindObject<UEnum>(nullptr, TEXT("/Script/Engine.EAnimInterpolationType"), EFindObjectFlags::ExactClass);
727   Вызывает Writer->WriteObjectStart()
730   Вызывает Writer->WriteValue(TEXT("name"), Name)
733   Вызывает Writer->WriteValue(TEXT("interpolation"), InterpolationEnum->GetValueAsString(Interpolation))
736   Вызывает Writer->WriteValue(TEXT("number_of_keys"), NumberOfKeys)
739   Вызывает Writer->WriteValue(TEXT("length_in_seconds"), SequenceLength)
742   Если ((bPositionalData || bRotationalData || bScalingData) && FinalRawAnimationData.Num())
744     Вызывает Writer->WriteArrayStart(TEXT("animation_tracks"))
746     Цикл — for (int32 TrackIndex = 0; TrackIndex < FinalRawAnimationData.Num(); ++TrackIndex)
748       Вызывает Writer->WriteObjectStart()
751       Вызывает Writer->WriteValue(TEXT("name"), FinalTrackNames[TrackIndex].ToString())
753       Объявляет — const FRawAnimSequenceTrack& Track = FinalRawAnimationData[TrackIndex];
756       Если (bPositionalData)
758         Вызывает Writer->WriteArrayStart(TEXT("positional_data"))
760         Цикл — for (int32 KeyIndex = 0; KeyIndex < Track.PosKeys.Num(); ++KeyIndex)
762           Вызывает Writer->WriteValue(Track.PosKeys[KeyIndex].ToString())
765         Вызывает Writer->WriteArrayEnd()
770       Если (bRotationalData)
772         Вызывает Writer->WriteArrayStart(TEXT("rotational_data"))
774         Цикл — for (int32 KeyIndex = 0; KeyIndex < Track.RotKeys.Num(); ++KeyIndex)
776           Вызывает Writer->WriteValue(Track.RotKeys[KeyIndex].ToString())
779         Вызывает Writer->WriteArrayEnd()
783       Если (bScalingData)
785         Вызывает Writer->WriteArrayStart(TEXT("scaling_data"))
787         Цикл — for (int32 KeyIndex = 0; KeyIndex < Track.ScaleKeys.Num(); ++KeyIndex)
789           Вызывает Writer->WriteValue(Track.ScaleKeys[KeyIndex].ToString())
792         Вызывает Writer->WriteArrayEnd()
795       Вызывает Writer->WriteObjectEnd()
798     Вызывает Writer->WriteArrayEnd()
801     Если (bIsValidAdditive && AdditiveBaseAnimationData.Num())
803       Вызывает Writer->WriteArrayStart(TEXT("additive_base_tracks"))
805       Цикл — for (int32 TrackIndex = 0; TrackIndex < AdditiveBaseAnimationData.Num(); ++TrackIndex)
807         Объявляет — const FRawAnimSequenceTrack& Track = AdditiveBaseAnimationData[TrackIndex];
808         Вызывает Writer->WriteObjectStart()
811         Вызывает Writer->WriteValue(TEXT("name"), OriginalTrackNames[TrackIndex].ToString())
814         Если (bPositionalData)
816           Вызывает Writer->WriteArrayStart(TEXT("positional_data"))
818           Цикл — for (int32 KeyIndex = 0; KeyIndex < Track.PosKeys.Num(); ++KeyIndex)
820             Вызывает Writer->WriteValue(Track.PosKeys[KeyIndex].ToString())
823           Вызывает Writer->WriteArrayEnd()
828         Если (bRotationalData)
830           Вызывает Writer->WriteArrayStart(TEXT("rotational_data"))
832           Цикл — for (int32 KeyIndex = 0; KeyIndex < Track.RotKeys.Num(); ++KeyIndex)
834             Вызывает Writer->WriteValue(Track.RotKeys[KeyIndex].ToString())
837           Вызывает Writer->WriteArrayEnd()
841         Если (bScalingData)
843           Вызывает Writer->WriteArrayStart(TEXT("scaling_data"))
845           Цикл — for (int32 KeyIndex = 0; KeyIndex < Track.ScaleKeys.Num(); ++KeyIndex)
847             Вызывает Writer->WriteValue(Track.ScaleKeys[KeyIndex].ToString())
850           Вызывает Writer->WriteArrayEnd()
853         Вызывает Writer->WriteObjectEnd()
856       Вызывает Writer->WriteArrayEnd()
860   Если (bCurveData && RawFloatCurves.Num())
863     Вызывает Writer->WriteValue(TEXT("number_of_curves"), RawFloatCurves.Num())
865     Вызывает Writer->WriteArrayStart(TEXT("curve_data"))
866     Перебор — for (const FFloatCurve& FloatCurve : RawFloatCurves)
868       Вызывает Writer->WriteObjectStart()
870       Вызывает Writer->WriteValue(TEXT("curve_name"), FloatCurve.GetName().ToString())
871       Вызывает Writer->WriteValue(TEXT("number_of_keys"), FloatCurve.FloatCurve.GetNumKeys())
873       Если (FloatCurve.FloatCurve.GetConstRefOfKeys().Num())
875         Объявляет — const UEnum* CurveInterpolationEnum = FindObject<UEnum>(nullptr, TEXT("/Script/Engine.ERichCurveInterpMode"), EFindObjectFlags::ExactClass);
876         Объявляет — const UEnum* TangentModeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/Engine.ERichCurveTangentMode"), EFindObjectFlags::ExactClass);
877         Объявляет — const UEnum* TangentWeightModeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/Engine.ERichCurveTangentWeightMode"), EFindObjectFlags::ExactClass);
879         Вызывает Writer->WriteArrayStart(TEXT("key_data"))
880         Перебор — for (const FRichCurveKey& Key : FloatCurve.FloatCurve.GetConstRefOfKeys())
882           Вызывает Writer->WriteObjectStart()
884           Вызывает Writer->WriteValue(TEXT("time"), Key.Time)
885           Вызывает Writer->WriteValue(TEXT("value"), Key.Value)
887           Вызывает Writer->WriteValue(TEXT("arrive_tangent"), Key.ArriveTangent)
888           Вызывает Writer->WriteValue(TEXT("arrive_tangent_weight"), Key.ArriveTangentWeight)
889           Вызывает Writer->WriteValue(TEXT("leave_tangent"), Key.LeaveTangent)
890           Вызывает Writer->WriteValue(TEXT("leave_tangent_weight"), Key.LeaveTangentWeight)
892           Вызывает Writer->WriteValue(TEXT("interpolation_mode"), CurveInterpolationEnum->GetNameStringByValue(Key.InterpMode))
893           Вызывает Writer->WriteValue(TEXT("tangent_mode"), TangentModeEnum->GetNameStringByValue(Key.TangentMode))
894           Вызывает Writer->WriteValue(TEXT("tangent_weight_mode"), TangentWeightModeEnum->GetNameStringByValue(Key.TangentWeightMode))
896           Вызывает Writer->WriteObjectEnd()
898         Вызывает Writer->WriteArrayEnd()
901       Вызывает Writer->WriteObjectEnd()
903     Вызывает Writer->WriteArrayEnd()
906   Вызывает Writer->WriteObjectEnd()
907   Вызывает Writer->Close()
909   Объявляет — const FString BasePath = FPaths::ProjectSavedDir();
910   Объявляет — const FString FolderPath = BasePath + TEXT("/CompressibleData/");
911   Объявляет — FString NameAsFileName = FullName;
912   Записывает в NameAsFileName значение NameAsFileName.Replace(TEXT("/"), TEXT("_"))
913   Объявляет — int32 LastFullStop = INDEX_NONE;
914   Вызывает NameAsFileName.FindLastChar('.', LastFullStop)
915   Вызывает ensure(LastFullStop != INDEX_NONE)
916   Вызывает NameAsFileName.RemoveAt(LastFullStop, NameAsFileName.Len() - LastFullStop)
918   Объявляет — const FString FilePath = FolderPath + NameAsFileName + TEXT(".json");
919   Вызывает FFileHelper::SaveStringToFile(JSONString, *FilePath)
```

<a id="sym-1313171"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 923 · function

```
FCompressibleAnimData::FCompressibleAnimData(class UAnimSequence * InSeq,const bool bPerformStripping,const ITargetPlatform * InTargetPlatform)
```

AST · строки 923–942

```
924 Инициализирует — : CurveCompressionSettings(InSeq->CurveCompressionSettings) , BoneCompressionSettings(InSeq->BoneCompressionSettings) , Interpolation(InSeq->Interpolation) , SequenceLength(InSeq->GetDataModelInterface()->GetPlayLength()) , AdditiveType(InSeq->GetAdditiveAnimType()) , bIsValidAdditive(InSeq->IsValidAdditive()) #if WITH_EDITORONLY_DATA , ErrorThresholdScale(InSeq->CompressionErrorThresholdScale) #else , ErrorThresholdScale(1.f) #endif , Name(InSeq->GetName()) , FullName(InSeq->GetFullName()) , AnimFName(InSeq->GetFName()) , bShouldPerformStripping(bPerformStripping) , WeakSequence(InSeq) , TargetPlatform(InTargetPlatform)
941 Пустое тело функции.
```

<a id="sym-1313172"></a>

## FCompressibleAnimData::FetchData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 944 · function

```
bool FCompressibleAnimData::FetchData(const ITargetPlatform * InPlatform)
```

AST · строки 944–1195

```
946 Ветка препроцессора — #if WITH_EDITOR
947   Если (bDataFetched)
949     Возвращает true
953   Объявляет — FGCScopeGuard GCScopeGuard;
956   Если (IsCancelled())
958     Возвращает false
961   Вызывает checkf(InPlatform, TEXT("Invalid target platform while trying to fetch to-compress animation data"))
963   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompressibleAnimData::FetchData)
966   Объявляет — const UAnimSequence* AnimSequence = WeakSequence.Get();
967   Если (!AnimSequence)
969     Если ( WeakSequence.GetEvenIfUnreachable() != nullptr)
971       Вызывает UE_LOGF(LogAnimation, Display, "%ls was marked as garbage, but compression task has not been cancelled yet - skipping.", *FullName)
973     Иначе
975       Вызывает UE_LOGF(LogAnimation, Display, "%ls became null, invalid state - skipping.", *FullName)
978     Возвращает false
981   Объявляет — USkeleton* Skeleton = AnimSequence->GetSkeleton();
982   Если (!Skeleton)
984     Вызывает UE_LOGF(LogAnimation, Display, "Invalid Skeleton while trying to fetch to-compress animation data - skipping %ls.", *AnimSequence->GetPathName())
985     Возвращает false
988   Вызывает FAnimationUtils::BuildSkeletonMetaData(Skeleton, BoneData)
990   Объявляет — const FFrameRate FrameRateToSampleWith = UE::Anim::Compression::GetCompressionFrameRate(*AnimSequence, InPlatform);
992   Объявляет — const FFrameTime SampleFrameTime = FrameRateToSampleWith.AsFrameTime(SequenceLength);
993   Вызывает check(FMath::IsNearlyZero(SampleFrameTime.GetSubFrame()))
994   Записывает в NumberOfKeys значение SampleFrameTime.FrameNumber.Value + 1
996   Записывает в RefLocalPoses значение Skeleton->GetRefLocalPoses()
997   Записывает в RefSkeleton значение Skeleton->GetReferenceSkeleton()
999   Объявляет — const bool bHasVirtualBones = Skeleton->GetVirtualBones().Num() > 0;
1002   Объявляет — TArray<FBoneAnimationTrack> ResampledTrackData;
1004   Записывает в SampledFrameRate значение FrameRateToSampleWith
1006   Объявляет — TArray<FName> OriginalTrackNames;
1007   Вызывает RawAnimationData.Empty(ResampledTrackData.Num())
1008   Вызывает TrackToSkeletonMapTable.Empty(ResampledTrackData.Num())
1009   Вызывает OriginalTrackNames.Empty(ResampledTrackData.Num())
1010   Объявляет — const bool bIsAdditiveAnimation = AnimSequence->CanBakeAdditive();
1011   Если (bIsAdditiveAnimation)
1013     Вызывает BakeOutAdditiveIntoRawData(SampledFrameRate, ResampledTrackData, RawFloatCurves)
1015   Иначе
1017     Вызывает ResampleAnimationTrackData(SampledFrameRate, ResampledTrackData)
1018     Записывает в RawFloatCurves значение AnimSequence->GetDataModelInterface()->GetFloatCurves()
1021   Если (IsCancelled())
1023     Возвращает false
1026   Перебор — for (const FBoneAnimationTrack& AnimTrack : ResampledTrackData)
1028     Объявляет — FRawAnimSequenceTrack& Track = RawAnimationData.Add_GetRef(AnimTrack.InternalTrackData);
1029     Вызывает UE::Anim::Compression::SanitizeRawAnimSequenceTrack(Track)
1030     Вызывает TrackToSkeletonMapTable.Add(AnimTrack.BoneTreeIndex)
1031     Вызывает OriginalTrackNames.Add(AnimTrack.Name)
1036   Вызывает RawFloatCurves.Sort([](const FFloatCurve& InLHS, const FFloatCurve& InRHS) { return InLHS.GetName().LexicalLess(InRHS.GetName()); })
1042   Объявляет — const bool bIsHighFidelity = BoneCompressionSettings->IsHighFidelity(*this);
1045   Если (RawAnimationData.Num())
1048     Вызывает UE::Anim::Compression::CompressAnimationDataTracks(Skeleton, TrackToSkeletonMapTable, RawAnimationData, NumberOfKeys, AnimSequence->GetFName(), -1.f, -1.f, -1.f)
1050     Если (!bIsHighFidelity)
1053       Вызывает UE::Anim::Compression::CompressAnimationDataTracks(Skeleton, TrackToSkeletonMapTable, RawAnimationData, NumberOfKeys, AnimSequence->GetFName())
1057   Объявляет — auto IsKeyArrayValidForRemoval = [](const auto& Keys, const auto& IdentityValue) -> bool { return Keys.Num() == 0 || (Keys.Num() == 1 && Keys[0].Equals(IdentityValue)); };
1062   Объявляет — auto IsRawTrackZeroAdditive = [IsKeyArrayValidForRemoval](const FRawAnimSequenceTrack& Track) -> bool { return IsKeyArrayValidForRemoval(Track.PosKeys, FVector3f::ZeroVector) && IsKeyArrayValidForRemoval(Track.RotKeys, FQuat4f::Identity) && IsKeyArrayValidForRemoval(Track.ScaleKeys, FVector3f::ZeroVector); };
1072   Объявляет — TArray<FName> FinalTrackNames;
1075   Если (OriginalTrackNames.Num())
1077     Объявляет — TArray<FRawAnimSequenceTrack> TempRawAnimationData;
1078     Объявляет — TArray<FRawAnimSequenceTrack> TempAdditiveBaseAnimationData;
1079     Объявляет — TArray<FTrackToSkeletonMap> TempTrackToSkeletonMapTable;
1080     Вызывает TempTrackToSkeletonMapTable.Reserve(OriginalTrackNames.Num())
1081     Вызывает TempRawAnimationData.Reserve(OriginalTrackNames.Num())
1082     Вызывает FinalTrackNames.Reserve(ResampledTrackData.Num())
1083     Вызывает TempAdditiveBaseAnimationData.Reserve(AdditiveBaseAnimationData.Num() ? AdditiveBaseAnimationData.Num() : 0)
1086     Вызывает FinalTrackNames.Add(OriginalTrackNames[0])
1087     Вызывает TempTrackToSkeletonMapTable.Add(TrackToSkeletonMapTable[0])
1088     Вызывает TempRawAnimationData.Add(RawAnimationData[0])
1089     Если (AdditiveBaseAnimationData.Num())
1091       Вызывает TempAdditiveBaseAnimationData.Add(AdditiveBaseAnimationData[0])
1094     Объявляет — const int32 NumTracks = RawAnimationData.Num();
1095     Цикл — for (int32 TrackIndex = 1; TrackIndex < NumTracks; ++TrackIndex)
1097       Объявляет — const FRawAnimSequenceTrack& Track = RawAnimationData[TrackIndex];
1099       Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(OriginalTrackNames[TrackIndex]);
1101       Объявляет — const bool bValidBoneIndex = BoneIndex != INDEX_NONE;
1104       Объявляет — const bool bValidAdditiveTrack = bIsHighFidelity || !IsRawTrackZeroAdditive(Track);
1107       Если ((!bIsAdditiveAnimation || bValidAdditiveTrack) && bValidBoneIndex)
1109         Вызывает FinalTrackNames.Add(OriginalTrackNames[TrackIndex])
1110         Вызывает TempTrackToSkeletonMapTable.Add(TrackToSkeletonMapTable[TrackIndex])
1111         Вызывает TempRawAnimationData.Add(RawAnimationData[TrackIndex])
1113         Если (AdditiveBaseAnimationData.Num())
1115           Вызывает TempAdditiveBaseAnimationData.Add(AdditiveBaseAnimationData[TrackIndex])
1121     Вызывает Swap(RawAnimationData, TempRawAnimationData)
1122     Вызывает Swap(TrackToSkeletonMapTable, TempTrackToSkeletonMapTable)
1124     Если (AdditiveBaseAnimationData.Num())
1126       Вызывает Swap(AdditiveBaseAnimationData, TempAdditiveBaseAnimationData)
1130   Если (bShouldPerformStripping)
1132     Объявляет — const FName TargetPlatformName = InPlatform->GetPlatformInfo().IniPlatformName;
1133     Объявляет — const TObjectPtr<class UVariableFrameStrippingSettings> VarFrameStrippingSettings = AnimSequence->VariableFrameStrippingSettings;
1134     Объявляет — const FPerPlatformBool PlatformBool = VarFrameStrippingSettings->UseVariableFrameStripping;
1135     Объявляет — const bool bUseMultiplier = PlatformBool.GetValueForPlatform(TargetPlatformName);
1137     Объявляет — const int32 NumTracks = RawAnimationData.Num();
1139     Если (bUseMultiplier)
1141       Объявляет — int32 Rate = AnimSequence->VariableFrameStrippingSettings->FrameStrippingRate.GetValueForPlatform(TargetPlatformName);
1142       Перебор — for (FRawAnimSequenceTrack& Track : RawAnimationData)
1144         Вызывает StripFramesMultipler(Track.PosKeys, NumberOfKeys, Rate)
1145         Вызывает StripFramesMultipler(Track.RotKeys, NumberOfKeys, Rate)
1146         Вызывает StripFramesMultipler(Track.ScaleKeys, NumberOfKeys, Rate)
1149       Объявляет — const int32 ActualKeys = NumberOfKeys - 1;
1151       Записывает в NumberOfKeys значение (ActualKeys * Rate) + 1
1153     Иначе
1156       Объявляет — const bool bIsEvenFramed = ((NumberOfKeys - 1) % 2) == 0;
1159       Если (bIsEvenFramed)
1161         Перебор — for (FRawAnimSequenceTrack& Track : RawAnimationData)
1163           Вызывает StripFramesEven(Track.PosKeys, NumberOfKeys)
1164           Вызывает StripFramesEven(Track.RotKeys, NumberOfKeys)
1165           Вызывает StripFramesEven(Track.ScaleKeys, NumberOfKeys)
1168         Объявляет — const int32 ActualKeys = NumberOfKeys - 1;
1169         Записывает в NumberOfKeys значение (ActualKeys / 2) + 1
1171       Иначе
1173         Перебор — for (FRawAnimSequenceTrack& Track : RawAnimationData)
1175           Вызывает StripFramesOdd(Track.PosKeys, NumberOfKeys)
1176           Вызывает StripFramesOdd(Track.RotKeys, NumberOfKeys)
1177           Вызывает StripFramesOdd(Track.ScaleKeys, NumberOfKeys)
1180         Объявляет — const int32 ActualKeys = NumberOfKeys;
1181         Записывает в NumberOfKeys значение (ActualKeys / 2)
1186   Если (GCompressionJsonOutput.Len())
1188     Вызывает WriteCompressionDataToJSON(MakeArrayView(OriginalTrackNames), MakeArrayView(RawAnimationData), MakeArrayView(FinalTrackNames))
1191   Записывает в bDataFetched значение true
1194 Возвращает bDataFetched
```

<a id="sym-1313173"></a>

## FCompressibleAnimData::FetchData::__anon28236ab30802

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1037 · function

```
FCompressibleAnimData::FetchData::__anon28236ab30802(const FFloatCurve& InLHS, const FFloatCurve& InRHS)
```

Лямбда AST · строки 1037–1039

```
1036 Захват лямбды — []
1038 Возвращает InLHS.GetName().LexicalLess(InRHS.GetName())
```

<a id="sym-1313174"></a>

## FCompressibleAnimData::FetchData::__anon28236ab30902

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1058 · function

```
bool FCompressibleAnimData::FetchData::__anon28236ab30902(const auto& Keys, const auto& IdentityValue)
```

Лямбда AST · строки 1058–1060

```
1057 Захват лямбды — []
1059 Возвращает Keys.Num() == 0 || (Keys.Num() == 1 && Keys[0].Equals(IdentityValue))
```

<a id="sym-1313175"></a>

## FCompressibleAnimData::FetchData::__anon28236ab30a02

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1063 · function

```
bool FCompressibleAnimData::FetchData::__anon28236ab30a02(const FRawAnimSequenceTrack& Track)
```

Лямбда AST · строки 1063–1067

```
1062 Захват лямбды — [IsKeyArrayValidForRemoval]
1064 Возвращает IsKeyArrayValidForRemoval(Track.PosKeys, FVector3f::ZeroVector) && IsKeyArrayValidForRemoval(Track.RotKeys, FQuat4f::Identity) && IsKeyArrayValidForRemoval(Track.ScaleKeys, FVector3f::ZeroVector)
```

<a id="sym-1313176"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1196 · function

```
FCompressibleAnimData::FCompressibleAnimData(UAnimBoneCompressionSettings * InBoneCompressionSettings,UAnimCurveCompressionSettings * InCurveCompressionSettings,USkeleton * InSkeleton,EAnimInterpolationType InInterpolation,float InSequenceLength,int32 InNumberOfKeys,const ITargetPlatform * InTargetPlatform)
```

AST · строки 1196–1212

```
1197 Инициализирует — : CurveCompressionSettings(InCurveCompressionSettings) , BoneCompressionSettings(InBoneCompressionSettings) , Interpolation(InInterpolation) , SequenceLength(InSequenceLength) , NumberOfKeys(InNumberOfKeys) , AdditiveType(AAT_None) , bIsValidAdditive(false) , ErrorThresholdScale(1.f) , TargetPlatform(InTargetPlatform)
1207 Ветка препроцессора — #if WITH_EDITOR
1208   Записывает в RefLocalPoses значение InSkeleton->GetRefLocalPoses()
1209   Записывает в RefSkeleton значение InSkeleton->GetReferenceSkeleton()
1210   Вызывает FAnimationUtils::BuildSkeletonMetaData(InSkeleton, BoneData)
```

<a id="sym-1313177"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1214 · function

```
FCompressibleAnimData::FCompressibleAnimData()
```

AST · строки 1214–1225

```
1215 Инициализирует — : CurveCompressionSettings(nullptr) , BoneCompressionSettings(nullptr) , Interpolation((EAnimInterpolationType)0) , SequenceLength(0.f) , NumberOfKeys(0) , AdditiveType(AAT_None) , bIsValidAdditive(false) , ErrorThresholdScale(1.f) , TargetPlatform(nullptr)
1224 Пустое тело функции.
```

<a id="sym-1313178"></a>

## FCompressibleAnimData::Update

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1227 · function

```
void FCompressibleAnimData::Update(FCompressedAnimSequence & InOutCompressedData) const
```

AST · строки 1227–1242

```
1229 Записывает в InOutCompressedData.CompressedTrackToSkeletonMapTable значение TrackToSkeletonMapTable
1230 Записывает в InOutCompressedData.CompressedRawDataSize значение GetApproxRawSize()
1232 Объявляет — const int32 NumCurves = RawFloatCurves.Num();
1233 Вызывает InOutCompressedData.IndexedCurveNames.Reset(NumCurves)
1234 Вызывает InOutCompressedData.IndexedCurveNames.AddUninitialized(NumCurves)
1235 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
1237   Объявляет — const FFloatCurve& Curve = RawFloatCurves[CurveIndex];
1238   Записывает в InOutCompressedData.IndexedCurveNames[CurveIndex].CurveName значение Curve.GetName()
1241 Вызывает InOutCompressedData.RebuildCurveIndexTable()
```

<a id="sym-1313179"></a>

## WriteArray

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1247 · function

```
void WriteArray(FMemoryWriter & MemoryWriter,TArray<T> & Array)
```

AST · строки 1247–1251

```
1249 Объявляет — const int64 NumBytes = (Array.GetTypeSize() * Array.Num());
1250 Вызывает MemoryWriter.Serialize(Array.GetData(), NumBytes)
```

<a id="sym-1313180"></a>

## InitArrayView

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1254 · function

```
void InitArrayView(TArrayView<T> & View,uint8 * & DataPtr)
```

AST · строки 1254–1258

```
1256 Записывает в View значение TArrayView<T>((T*)DataPtr, View.Num())
1257 Обновляет DataPtr операцией += с (View.Num() * View.GetTypeSize())
```

<a id="sym-1313181"></a>

## FUECompressedAnimData::InitViewsFromBuffer

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1260 · function

```
void FUECompressedAnimData::InitViewsFromBuffer(const TArrayView<uint8> BulkData)
```

AST · строки 1260–1271

```
1262 Вызывает check(BulkData.Num() > 0)
1264 Объявляет — uint8* BulkDataPtr = BulkData.GetData();
1266 Вызывает InitArrayView(CompressedTrackOffsets, BulkDataPtr)
1267 Вызывает InitArrayView(CompressedScaleOffsets.OffsetData, BulkDataPtr)
1268 Вызывает InitArrayView(CompressedByteStream, BulkDataPtr)
1270 Вызывает check((BulkDataPtr - BulkData.GetData()) == BulkData.Num())
```

<a id="sym-1313182"></a>

## SerializeView

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1274 · function

```
void SerializeView(class FArchive & Ar,TArrayView<T> & View)
```

AST · строки 1274–1286

```
1276 Объявляет — int32 Size = View.Num();
1277 Если (Ar.IsLoading())
1279   Операция — Ar << Size
1280   Записывает в View значение TArrayView<T>((T*)nullptr, Size)
1282 Иначе
1284   Операция — Ar << Size
```

<a id="sym-1313183"></a>

## SerializeEnum

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1289 · function

```
void SerializeEnum(FArchive & Ar,EnumType & Val)
```

AST · строки 1289–1301

```
1291 Объявляет — uint8 Temp = (uint8)Val;
1292 Если (Ar.IsLoading())
1294   Операция — Ar << Temp
1295   Записывает в Val значение (EnumType)Temp
1297 Иначе
1299   Операция — Ar << Temp
```

<a id="sym-1313184"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1303 · function

```
FArchive & operator <<(FArchive & Ar,AnimationCompressionFormat & Fmt)
```

Границы Ctags · строки 1303–1307

```
1305 Вызывает SerializeEnum(Ar, Fmt)
1306 Возвращает Ar
```

<a id="sym-1313185"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1309 · function

```
FArchive & operator <<(FArchive & Ar,AnimationKeyFormat & Fmt)
```

Границы Ctags · строки 1309–1313

```
1311 Вызывает SerializeEnum(Ar, Fmt)
1312 Возвращает Ar
```

<a id="sym-1313186"></a>

## FUECompressedAnimData::SerializeCompressedData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1315 · function

```
void FUECompressedAnimData::SerializeCompressedData(FArchive & Ar)
```

AST с фрагментами · строки 1315–1332

```
1317 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ICompressedAnimData::SerializeCompressedData(Ar);
1319 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Ar << KeyEncodingFormat;
1322 Операция — Ar << TranslationCompressionFormat
1323 Операция — Ar << RotationCompressionFormat
1324 Операция — Ar << ScaleCompressionFormat
1326 Вызывает SerializeView(Ar, CompressedByteStream)
1327 Вызывает SerializeView(Ar, CompressedTrackOffsets)
1328 Вызывает SerializeView(Ar, CompressedScaleOffsets.OffsetData)
1329 Операция — Ar << CompressedScaleOffsets.StripSize
1331 Вызывает AnimationFormat_SetInterfaceLinks(*this)
```

<a id="sym-1313187"></a>

## FUECompressedAnimData::GetDebugString

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1334 · function

```
FString FUECompressedAnimData::GetDebugString() const
```

AST · строки 1334–1340

```
1336 Объявляет — FString TranslationFormat = FAnimationUtils::GetAnimationCompressionFormatString(TranslationCompressionFormat);
1337 Объявляет — FString RotationFormat = FAnimationUtils::GetAnimationCompressionFormatString(RotationCompressionFormat);
1338 Объявляет — FString ScaleFormat = FAnimationUtils::GetAnimationCompressionFormatString(ScaleCompressionFormat);
1339 Возвращает FString::Printf(TEXT("[%s, %s, %s]"), *TranslationFormat, *RotationFormat, *ScaleFormat)
```

<a id="sym-1313188"></a>

## ByteSwapArray

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1343 · function

```
void ByteSwapArray(TArchive & MemoryStream,uint8 * & StartOfArray,TArrayView<T> & ArrayView)
```

AST · строки 1343–1349

```
1345 Цикл — for (int32 ItemIndex = 0; ItemIndex < ArrayView.Num(); ++ItemIndex)
1347   Вызывает AC_UnalignedSwap(MemoryStream, StartOfArray, ArrayView.GetTypeSize())
```

<a id="sym-1313189"></a>

## ByteSwapCodecData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1352 · function

```
void ByteSwapCodecData(class AnimEncoding & Codec,TArchive & MemoryStream,FUECompressedAnimData & CompressedData)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1352–1355

```
1354 Вызывает check(false)
```

<a id="sym-1313190"></a>

## ByteSwapCodecData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1358 · function

```
void ByteSwapCodecData(class AnimEncoding & Codec,FMemoryWriter & MemoryStream,FUECompressedAnimData & CompressedData)
```

Передаёт управление Codec.ByteSwapOut с аргументами CompressedData, MemoryStream. Сам вызов записан как отдельная инструкция.

AST · строки 1358–1361

```
1360 Вызывает Codec.ByteSwapOut(CompressedData, MemoryStream)
```

<a id="sym-1313191"></a>

## ByteSwapCodecData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1364 · function

```
void ByteSwapCodecData(class AnimEncoding & Codec,FMemoryReader & MemoryStream,FUECompressedAnimData & CompressedData)
```

Передаёт управление Codec.ByteSwapIn с аргументами CompressedData, MemoryStream. Сам вызов записан как отдельная инструкция.

AST · строки 1364–1367

```
1366 Вызывает Codec.ByteSwapIn(CompressedData, MemoryStream)
```

<a id="sym-1313192"></a>

## FUECompressedAnimData::ByteSwapData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1370 · function

```
void FUECompressedAnimData::ByteSwapData(TArrayView<uint8> CompressedData,TArchive & MemoryStream)
```

AST · строки 1370–1382

```
1373 Объявляет — uint8* MovingCompressedDataPtr = CompressedData.GetData();
1375 Вызывает ByteSwapArray(MemoryStream, MovingCompressedDataPtr, CompressedTrackOffsets)
1376 Вызывает ByteSwapArray(MemoryStream, MovingCompressedDataPtr, CompressedScaleOffsets.OffsetData)
1378 Вызывает AnimationFormat_SetInterfaceLinks(*this)
1379 Вызывает check(RotationCodec)
1381 Вызывает ByteSwapCodecData(*RotationCodec, MemoryStream, *this)
```

<a id="sym-1313193"></a>

## ValidateUObjectLoaded

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1387 · function

```
void ValidateUObjectLoaded(UObject * Obj,UObject * Source)
```

AST · строки 1387–1394

```
1391 Вызывает Obj->ConditionalPreload()
1393 Вызывает checkf(!Obj->HasAnyFlags(RF_NeedLoad), TEXT("Failed to load %s in %s"), *Obj->GetFullName(), *Source->GetFullName())
```

<a id="sym-1313194"></a>

## FUECompressedAnimDataMutable::BuildFinalBuffer

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1396 · function

```
void FUECompressedAnimDataMutable::BuildFinalBuffer(TArray<uint8> & OutCompressedByteStream)
```

AST · строки 1396–1405

```
1398 Вызывает OutCompressedByteStream.Reset()
1400 Объявляет — FMemoryWriter MemoryWriter(OutCompressedByteStream);
1402 Вызывает WriteArray(MemoryWriter, CompressedTrackOffsets)
1403 Вызывает WriteArray(MemoryWriter, CompressedScaleOffsets.OffsetData)
1404 Вызывает WriteArray(MemoryWriter, CompressedByteStream)
```

<a id="sym-1313195"></a>

## ICompressedAnimData::SerializeCompressedData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1407 · function

```
void ICompressedAnimData::SerializeCompressedData(FArchive & Ar)
```

AST · строки 1407–1417

```
1409 Операция — Ar << CompressedNumberOfKeys
1411 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1412   Если (!Ar.IsFilterEditorOnly())
1414     Операция — Ar << BoneCompressionErrorStats
```

<a id="sym-1313196"></a>

## ICompressedAnimData::SerializeCompressedData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1419 · function

```
void ICompressedAnimData::SerializeCompressedData(UObject * DataOwner,FArchive & Ar)
```

AST с фрагментами · строки 1419–1425

```
1421 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // When we remove the deprecated function, we can inline it here SerializeCompressedData(Ar);
1424 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313197"></a>

## FAnimDDCDebugData::FAnimDDCDebugData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1431 · function

```
FAnimDDCDebugData::FAnimDDCDebugData()
```

AST · строки 1431–1431

```
1431 Пустое тело функции.
```

<a id="sym-1313198"></a>

## FAnimDDCDebugData::FAnimDDCDebugData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1432 · function

```
FAnimDDCDebugData::FAnimDDCDebugData(FName InOwnerName,const TArray<FRawAnimSequenceTrack> & RawData)
```

AST · строки 1432–1442

```
1434 Записывает в CompressedRawData значение RawData
1436 Записывает в OwnerName значение InOwnerName
1438 Записывает в MachineName значение FPlatformProcess::ComputerName()
1439 Записывает в BuildTime значение FPlatformTime::StrTimestamp()
1440 Записывает в ExeName значение FPlatformProcess::ExecutablePath()
1441 Записывает в CmdLine значение FCommandLine::Get()
```

<a id="sym-1313199"></a>

## FAnimDDCDebugData::Display

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1444 · function

```
void FAnimDDCDebugData::Display()
```

AST · строки 1444–1453

```
1446 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("\n ANIM DDC DEBUG DATA\nOwner Name:%s\n"), *OwnerName.ToString())
1447 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Build Machine:%s\n"), *MachineName)
1448 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Build At:%s\n"), *BuildTime)
1449 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Executable:%s\n"), *ExeName)
1450 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Cmd Line:%s\n"), *CmdLine)
1452 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Source Raw Tracks:%i\n"), CompressedRawData.Num())
```

<a id="sym-1313200"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1463 · function

```
FArchive & operator <<(FArchive & Ar,FAnimDDCDebugData & DebugData)
```

Границы Ctags · строки 1463–1473

```
1465 Операция — Ar << DebugData.OwnerName
1466 Операция — Ar << DebugData.MachineName
1467 Операция — Ar << DebugData.BuildTime
1468 Операция — Ar << DebugData.ExeName
1469 Операция — Ar << DebugData.CmdLine
1470 Операция — Ar << DebugData.CompressedRawData
1472 Возвращает Ar
```

<a id="sym-1313201"></a>

## FCompressedAnimSequence::SerializeCompressedData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1476 · function

```
void FCompressedAnimSequence::SerializeCompressedData(FArchive & Ar,bool bDDCData,UObject * DataOwner,USkeleton * Skeleton,UAnimBoneCompressionSettings * BoneCompressionSettings,UAnimCurveCompressionSettings * CurveCompressionSettings,bool bCanUseBulkData)
```

AST с фрагментами · строки 1476–1777

```
1478 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1480 Операция — Ar << CompressedRawDataSize
1481 Операция — Ar << CompressedTrackToSkeletonMapTable
1482 Операция — Ar << IndexedCurveNames
1485 Объявляет — int32 NumBytes = CompressedByteStream.Num();
1486 Операция — Ar << NumBytes
1488 Если (Ar.IsLoading())
1490   Объявляет — bool bUseBulkDataForLoad = false;
1491   Если (!bDDCData && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::FortMappedCookedAnimation)
1493     Операция — Ar << bUseBulkDataForLoad
1496   Объявляет — bool bBoneDataLoadSuccessful = true;
1498   Объявляет — TArray<uint8> SerializedData;
1499   Если (bUseBulkDataForLoad)
1501     Ветка препроцессора — #if !WITH_EDITOR
1502       Объявляет — FByteBulkData OptionalBulk;
1504     Объявляет — bool bUseMapping = FPlatformProperties::SupportsMemoryMappedFiles() && FPlatformProperties::SupportsMemoryMappedAnimation();
1505     Вызывает OptionalBulk.Serialize(Ar, DataOwner, -1, bUseMapping)
1507     Если (!bUseMapping)
1509       Вызывает OptionalBulk.ForceBulkDataResident()
1512     Объявляет — size_t Size = OptionalBulk.GetBulkDataSize();
1514     Объявляет — FOwnedBulkDataPtr* OwnedPtr = OptionalBulk.StealFileMapping();
1516     Объявляет — bool bIsDataPresent;
1517     Если (Size == 0)
1520       Записывает в bIsDataPresent значение true
1522     Иначе
1525       Записывает в bIsDataPresent значение OwnedPtr->GetPointer() != nullptr
1528     Если (ensureMsgf(bIsDataPresent, TEXT("Compressed animation data failed to load")))
1530       Ветка препроцессора — #if WITH_EDITOR
1531         Вызывает check(!bUseMapping && !OwnedPtr->GetMappedHandle())
1532         Вызывает CompressedByteStream.Empty(Size)
1533         Вызывает CompressedByteStream.AddUninitialized(Size)
1534         Если (Size)
1536           Вызывает FMemory::Memcpy(&CompressedByteStream[0], OwnedPtr->GetPointer(), Size)
1538         Ветка препроцессора — #else
1539           Вызывает CompressedByteStream.AcceptOwnedBulkDataPtr(OwnedPtr, Size)
1542     Иначе
1546       Записывает в bBoneDataLoadSuccessful значение false
1549     Операция — delete OwnedPtr
1551   Иначе
1553     Вызывает CompressedByteStream.Empty(NumBytes)
1554     Вызывает CompressedByteStream.AddUninitialized(NumBytes)
1556     Если (FPlatformProperties::RequiresCookedData())
1558       Вызывает Ar.Serialize(CompressedByteStream.GetData(), NumBytes)
1560     Иначе
1562       Вызывает SerializedData.Empty(NumBytes)
1563       Вызывает SerializedData.AddUninitialized(NumBytes)
1564       Вызывает Ar.Serialize(SerializedData.GetData(), NumBytes)
1568   Объявляет — FString BoneCodecDDCHandle;
1569   Объявляет — FString CurveCodecPath;
1571   Операция — Ar << BoneCodecDDCHandle
1572   Операция — Ar << CurveCodecPath
1574   Вызывает check(!BoneCodecDDCHandle.Equals(TEXT("None"), ESearchCase::IgnoreCase))
1576   Объявляет — int32 NumCurveBytes;
1577   Операция — Ar << NumCurveBytes
1579   Вызывает CompressedCurveByteStream.Empty(NumCurveBytes)
1580   Вызывает CompressedCurveByteStream.AddUninitialized(NumCurveBytes)
1581   Вызывает Ar.Serialize(CompressedCurveByteStream.GetData(), NumCurveBytes)
1587   Вызывает ValidateUObjectLoaded(BoneCompressionSettings, DataOwner)
1588   Вызывает ValidateUObjectLoaded(CurveCompressionSettings, DataOwner)
1589   Записывает в BoneCompressionCodec значение BoneCompressionSettings->GetCodec(BoneCodecDDCHandle)
1590   Записывает в CurveCompressionCodec значение CurveCompressionSettings->GetCodec(CurveCodecPath)
1592   Если (!BoneCompressionCodec && BoneCodecDDCHandle.Len() > 0)
1594     Вызывает UE_LOGF(LogAnimation, Warning, "%ls: Failed to find bone compression codec for DDC handle '%ls'. Compressed bone data will not be available.", *DataOwner->GetPathName(), *BoneCodecDDCHandle)
1597   Если (!CurveCompressionCodec && CurveCodecPath.Len() > 0)
1599     Вызывает UE_LOGF(LogAnimation, Warning, "%ls: Failed to find curve compression codec for codec path '%ls'. Compressed curve data will not be available.", *DataOwner->GetPathName(), *CurveCodecPath)
1602   Если (BoneCompressionCodec != nullptr && bBoneDataLoadSuccessful)
1604     Записывает в CompressedDataStructure значение BoneCompressionCodec->AllocateAnimData()
1605     Вызывает CompressedDataStructure->SerializeCompressedData(DataOwner, Ar)
1606     Вызывает CompressedDataStructure->Bind(CompressedByteStream)
1610     Если (SerializedData.Num() != 0)
1613       Объявляет — FMemoryReader MemoryReader(SerializedData, true);
1614       Вызывает MemoryReader.SetByteSwapping(Ar.ForceByteSwapping())
1615       Вызывает BoneCompressionCodec->ByteSwapIn(*CompressedDataStructure, CompressedByteStream, MemoryReader)
1619   Вызывает RebuildCurveIndexTable()
1621   Если (!bBoneDataLoadSuccessful)
1625     Объявляет — TUniquePtr<ICompressedAnimData> Throwaway(BoneCompressionCodec->AllocateAnimData());
1626     Вызывает Throwaway->SerializeCompressedData(DataOwner, Ar)
1629     Записывает в CompressedDataStructure значение nullptr
1630     Записывает в BoneCompressionCodec значение nullptr
1631     Вызывает CompressedByteStream.Empty(0)
1632     Вызывает CompressedTrackToSkeletonMapTable.Empty(0)
1634     Ветка препроцессора — #if !NO_LOGGING
1636       Объявляет — static bool bHasWarnedMissingCompressedData = false;
1637       Если (!bHasWarnedMissingCompressedData)
1639         Записывает в bHasWarnedMissingCompressedData значение true
1640         Вызывает UE_LOG(LogAnimation, Error, TEXT("Failed to serialize bone data on load for AnimSequence '%s'; returning ref pose. ") TEXT("Likely cause: a memory-mapped bulk-data chunk failed to install (IoStore On-Demand). ") TEXT("Subsequent occurrences this session will be suppressed."), *DataOwner->GetPathName())
1649   Ветка препроцессора — #if WITH_EDITOR
1651     Записывает в bHasValidCompressedData значение true
1654 Иначе
1654   Если (Ar.IsSaving() || Ar.IsCountingMemory())
1657     Объявляет — TArray<uint8> SerializedData;
1659     Объявляет — const bool bIsCooking = !bDDCData && Ar.IsCooking();
1662     Если (BoneCompressionCodec != nullptr)
1664       Объявляет — FMemoryWriter MemoryWriter(SerializedData, true);
1665       Вызывает MemoryWriter.SetByteSwapping(Ar.ForceByteSwapping())
1666       Вызывает BoneCompressionCodec->ByteSwapOut(*CompressedDataStructure, CompressedByteStream, MemoryWriter)
1670     Вызывает check(NumBytes == SerializedData.Num())
1672     Объявляет — bool bUseBulkDataForSave = bCanUseBulkData && NumBytes && bIsCooking && Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::MemoryMappedFiles) && Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::MemoryMappedAnimation);
1674     Объявляет — bool bSavebUseBulkDataForSave = false;
1675     Если (!bDDCData)
1677       Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FortMappedCookedAnimation)
1679         Записывает в bUseBulkDataForSave значение false
1681       Иначе
1683         Записывает в bSavebUseBulkDataForSave значение true
1688     Вызывает Ar.CountBytes(SerializedData.Num(), SerializedData.Num())
1690     Если (bSavebUseBulkDataForSave)
1692       Операция — Ar << bUseBulkDataForSave
1694     Иначе
1696       Вызывает check(!bUseBulkDataForSave)
1699     Операция — #define TEST_IS_CORRECTLY_FORMATTED_FOR_MEMORY_MAPPING 0 //Need to fix this
1700     Ветка препроцессора — #if TEST_IS_CORRECTLY_FORMATTED_FOR_MEMORY_MAPPING
1701       Если (!IsTemplate() && bIsCooking)
1703         Объявляет — TArray<uint8> TempSerialized;
1704         Объявляет — FMemoryWriter MemoryWriter(TempSerialized, true);
1705         Вызывает MemoryWriter.SetByteSwapping(Ar.ForceByteSwapping())
1707         Вызывает check(RotationCodec != nullptr)
1709         Объявляет — FMemoryReader MemoryReader(TempSerialized, true);
1710         Вызывает MemoryReader.SetByteSwapping(Ar.ForceByteSwapping())
1712         Объявляет — TArray<uint8> SavedCompressedByteStream = CompressedByteStream;
1713         Вызывает CompressedByteStream.Empty()
1715         Вызывает check(CompressedByteStream.Num() == Num)
1717         Вызывает check(FMemory::Memcmp(SerializedData.GetData(), CompressedByteStream.GetData(), Num) == 0)
1719         Записывает в CompressedByteStream значение SavedCompressedByteStream
1723     Если (bUseBulkDataForSave)
1725       Ветка препроцессора — #if WITH_EDITOR
1726         Вызывает OptionalBulk.Lock(LOCK_READ_WRITE)
1727         Объявляет — void* Dest = OptionalBulk.Realloc(NumBytes);
1728         Вызывает FMemory::Memcpy(Dest, &(SerializedData[0]), NumBytes)
1729         Вызывает OptionalBulk.Unlock()
1730         Вызывает OptionalBulk.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload | BULKDATA_MemoryMappedPayload)
1731         Вызывает OptionalBulk.ClearBulkDataFlags(BULKDATA_ForceInlinePayload)
1732         Вызывает OptionalBulk.Serialize(Ar, DataOwner)
1733         Ветка препроцессора — #else
1734           Вызывает UE_LOGF(LogAnimation, Fatal, "Can't save animation as bulk data in non-editor builds!")
1737     Иначе
1739       Вызывает Ar.Serialize(SerializedData.GetData(), SerializedData.Num())
1742     Объявляет — FString BoneCodecDDCHandle = BoneCompressionCodec != nullptr ? BoneCompressionCodec->GetCodecDDCHandle() : TEXT("");
1743     Вызывает check(!BoneCodecDDCHandle.Equals(TEXT("None"), ESearchCase::IgnoreCase))
1744     Операция — Ar << BoneCodecDDCHandle
1746     Объявляет — FString CurveCodecPath = CurveCompressionCodec->GetPathName();
1747     Операция — Ar << CurveCodecPath
1749     Объявляет — int32 NumCurveBytes = CompressedCurveByteStream.Num();
1750     Операция — Ar << NumCurveBytes
1751     Вызывает Ar.Serialize(CompressedCurveByteStream.GetData(), NumCurveBytes)
1753     Если (BoneCompressionCodec != nullptr)
1755       Вызывает CompressedDataStructure->SerializeCompressedData(DataOwner, Ar)
1759 Если (Ar.IsLoading() || Ar.IsCooking())
1761   Если (CurveCompressionCodec != nullptr)
1763     Вызывает CurveCompressionCodec->ValidateCompressedData(DataOwner, *this)
1767 Ветка препроцессора — #if WITH_EDITOR
1768   Если (bDDCData)
1770     Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimationSequenceCompressedDataRemoveDebugData)
1772       Объявляет — FAnimDDCDebugData DebugData;
1773       Операция — Ar << DebugData
```

<a id="sym-1313202"></a>

## FCompressedAnimSequence::RebuildCurveIndexTable

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1779 · function

```
void FCompressedAnimSequence::RebuildCurveIndexTable()
```

AST · строки 1779–1803

```
1781 Объявляет — FMemMark Mark(FMemStack::Get());
1783 Объявляет — TArray<int32, TMemStackAllocator<>> IndexArray;
1784 Вызывает IndexArray.SetNumUninitialized(IndexedCurveNames.Num())
1787 Цикл — for(int32 NameIndex = 0; NameIndex < IndexArray.Num(); ++NameIndex)
1789   Записывает в IndexArray[NameIndex] значение NameIndex
1793 Вызывает IndexArray.Sort([&IndexedCurveNames = IndexedCurveNames](int32 LHS, int32 RHS) { return IndexedCurveNames[LHS].CurveName.FastLess(IndexedCurveNames[RHS].CurveName); })
1799 Цикл — for(int32 NameIndex = 0; NameIndex < IndexedCurveNames.Num(); ++NameIndex)
1801   Записывает в IndexedCurveNames[NameIndex].CurveIndex значение IndexArray[NameIndex]
```

<a id="sym-1313203"></a>

## FCompressedAnimSequence::RebuildCurveIndexTable::__anon28236ab30b02

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1794 · function

```
FCompressedAnimSequence::RebuildCurveIndexTable::__anon28236ab30b02(int32 LHS, int32 RHS)
```

Лямбда AST · строки 1794–1796

```
1793 Захват лямбды — [&IndexedCurveNames = IndexedCurveNames]
1795 Возвращает IndexedCurveNames[LHS].CurveName.FastLess(IndexedCurveNames[RHS].CurveName)
```

<a id="sym-1313204"></a>

## FCompressedAnimSequence::GetMemorySize

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1805 · function

```
SIZE_T FCompressedAnimSequence::GetMemorySize() const
```

AST · строки 1805–1812

```
1807 Возвращает CompressedTrackToSkeletonMapTable.GetAllocatedSize() + IndexedCurveNames.GetAllocatedSize() + CompressedCurveByteStream.GetAllocatedSize() + CompressedDataStructure->GetApproxCompressedSize() + sizeof(FCompressedAnimSequence)
```

<a id="sym-1313205"></a>

## FCompressedAnimSequence::Reset

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1814 · function

```
void FCompressedAnimSequence::Reset()
```

AST · строки 1814–1826

```
1816 Вызывает CompressedTrackToSkeletonMapTable.Empty()
1817 Вызывает IndexedCurveNames.Empty()
1818 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClearCompressedBoneData();
1820 Вызывает ClearCompressedCurveData()
1821 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CompressedRawDataSize = 0;
1823 Ветка препроцессора — #if WITH_EDITOR
1824   Записывает в bHasValidCompressedData значение false
```

<a id="sym-1313206"></a>

## FCompressedAnimSequence::ClearCompressedBoneData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1828 · function

```
void FCompressedAnimSequence::ClearCompressedBoneData()
```

AST · строки 1828–1833

```
1830 Вызывает CompressedByteStream.Empty(0)
1831 Вызывает CompressedDataStructure.Reset()
1832 Записывает в BoneCompressionCodec значение nullptr
```

<a id="sym-1313207"></a>

## FCompressedAnimSequence::ClearCompressedCurveData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1835 · function

```
void FCompressedAnimSequence::ClearCompressedCurveData()
```

AST · строки 1835–1839

```
1837 Вызывает CompressedCurveByteStream.Empty(0)
1838 Записывает в CurveCompressionCodec значение nullptr
```

<a id="sym-1313208"></a>

## FCompressedAnimSequence::IsValid

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1841 · function

```
bool FCompressedAnimSequence::IsValid(const UAnimSequence * AnimSequence,bool bLogInformation) const
```

AST · строки 1841–1849

```
1843 Ветка препроцессора — #if WITH_EDITOR
1845   Возвращает (bHasValidCompressedData || AnimSequence->GetOutermost()->HasAnyPackageFlags(PKG_Cooked)) && IsBoneDataValid(AnimSequence, bLogInformation) && IsCurveDataValid(AnimSequence, bLogInformation)
1846   Ветка препроцессора — #else
1847     Возвращает true
```

<a id="sym-1313209"></a>

## FCompressedAnimSequence::IsBoneDataValid

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1851 · function

```
bool FCompressedAnimSequence::IsBoneDataValid(const UAnimSequence * AnimSequence,bool bLogInformation) const
```

AST · строки 1851–1865

```
1853 Ветка препроцессора — #if WITH_EDITOR
1854   Объявляет — const bool bHasBoneTracks = !AnimSequence->GetOutermost()->HasAnyPackageFlags(PKG_Cooked) && AnimSequence->GetDataModelInterface()->GetNumBoneTracks() != 0;
1855   Объявляет — const bool bHasValidCompressedBoneData = CompressedDataStructure != nullptr || CompressedTrackToSkeletonMapTable.Num() == 0;
1856   Объявляет — const bool bValidCompressedData = !bHasBoneTracks || bHasValidCompressedBoneData;
1857   Если (bLogInformation && !bValidCompressedData)
1859     Вызывает UE_LOGF(LogAnimation, Warning, "%ls: Num Bone Tracks: %i\nNum Curves: %i\nCompressed bone data: %i (%i)\nCompressed curve data %i\nValid additive: %i", *AnimSequence->GetName(), AnimSequence->GetDataModelInterface()->GetNumBoneTracks(), AnimSequence->GetDataModelInterface()->GetNumberOfFloatCurves(), CompressedDataStructure != nullptr ? 1 : 0, CompressedTrackToSkeletonMapTable.Num(), CompressedCurveByteStream.Num() != 0 ? 1 : 0, AnimSequence->IsValidAdditive() ? 1 : 0)
1861   Возвращает bValidCompressedData
1862   Ветка препроцессора — #else
1863     Возвращает true
```

<a id="sym-1313210"></a>

## FCompressedAnimSequence::IsCurveDataValid

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1867 · function

```
bool FCompressedAnimSequence::IsCurveDataValid(const UAnimSequence * AnimSequence,bool bLogInformation) const
```

AST · строки 1867–1883

```
1869 Ветка препроцессора — #if WITH_EDITOR
1870   Объявляет — const bool bHasCurveData = !AnimSequence->GetOutermost()->HasAnyPackageFlags(PKG_Cooked) && AnimSequence->GetDataModelInterface()->GetNumberOfFloatCurves() != 0;
1871   Объявляет — const bool bHasValidCompressedCurveData = CompressedCurveByteStream.Num() != 0;
1872   Объявляет — const bool bValidCompressedData = (!bHasCurveData || bHasValidCompressedCurveData || AnimSequence->IsValidAdditive());
1874   Если (bLogInformation && !bValidCompressedData)
1876     Вызывает UE_LOGF(LogAnimation, Warning, "Num Curves: %i\nCompressed curve data %i\nValid additive: %i", AnimSequence->GetDataModelInterface()->GetNumberOfFloatCurves(), CompressedCurveByteStream.Num() != 0 ? 1 : 0, AnimSequence->IsValidAdditive() ? 1 : 0)
1879   Возвращает bValidCompressedData
1880   Ветка препроцессора — #else
1881     Возвращает true
```

<a id="sym-1313211"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1885 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedOffsetData & D)
```

Границы Ctags · строки 1885–1889

```
1887 Операция — Ar << D.OffsetData << D.StripSize
1888 Возвращает Ar
```

<a id="sym-1313212"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1891 · function

```
FArchive & operator <<(FArchive & Ar,FAnimationErrorStats & ErrorStats)
```

Границы Ctags · строки 1891–1898

```
1893 Операция — Ar << ErrorStats.AverageError
1894 Операция — Ar << ErrorStats.MaxError
1895 Операция — Ar << ErrorStats.MaxErrorTime
1896 Операция — Ar << ErrorStats.MaxErrorBone
1897 Возвращает Ar
```

<a id="sym-1313213"></a>

## UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1901 · function

```
UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs(const UAnimSequenceBase & AnimSequence)
```

Границы Ctags · строки 1901–1905

```
1904 Пустое тело функции.
```

<a id="sym-1313214"></a>

## UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1907 · function

```
UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs(const UAnimSequenceBase & AnimSequence,const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 1907–1911

```
1910 Пустое тело функции.
```

<a id="sym-1313215"></a>

## UE::Anim::Compression::GetCompressionFrameRate

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1915 · function

```
FFrameRate UE::Anim::Compression::GetCompressionFrameRate(const UAnimSequence & AnimSequence,const ITargetPlatform * TargetPlatform)
```

AST · строки 1915–1923

```
1917 Объявляет — const FFrameRate DefaultSamplingFrameRate = AnimSequence.GetSamplingFrameRate();
1918 Объявляет — const FFrameRate PlatformSamplingFrameRate = TargetPlatform ? AnimSequence.GetTargetSamplingFrameRate(TargetPlatform) : FFrameRate(0, 0);
1920 Объявляет — const bool bValidTargetSampleRate = PlatformSamplingFrameRate.IsValid() && (PlatformSamplingFrameRate.IsMultipleOf(DefaultSamplingFrameRate) || PlatformSamplingFrameRate.IsFactorOf(DefaultSamplingFrameRate));
1922 Возвращает DefaultSamplingFrameRate != PlatformSamplingFrameRate && bValidTargetSampleRate ? PlatformSamplingFrameRate : DefaultSamplingFrameRate
```

<a id="sym-1313216"></a>

## UpdateSHAWithArray

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1929 · function

```
void UpdateSHAWithArray(FSHA1 & Sha,const TArray<ArrayType> & Array)
```

AST · строки 1929–1932

```
1931 Вызывает Sha.Update((uint8*)Array.GetData(), Array.Num() * Array.GetTypeSize())
```

<a id="sym-1313217"></a>

## UpdateSHAWithRawTrack

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1934 · function

```
void UpdateSHAWithRawTrack(FSHA1 & Sha,const FRawAnimSequenceTrack & RawTrack)
```

AST · строки 1934–1939

```
1936 Вызывает UpdateSHAWithArray(Sha, RawTrack.PosKeys)
1937 Вызывает UpdateSHAWithArray(Sha, RawTrack.RotKeys)
1938 Вызывает UpdateSHAWithArray(Sha, RawTrack.ScaleKeys)
```

<a id="sym-1313218"></a>

## UpdateWithData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1942 · function

```
void UpdateWithData(FSHA1 & Sha,const DataType & Data)
```

AST · строки 1942–1945

```
1944 Вызывает Sha.Update((uint8*)(&Data), sizeof(DataType))
```

<a id="sym-1313219"></a>

## UpdateSHAWithCurves

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1947 · function

```
void UpdateSHAWithCurves(FSHA1 & Sha,const FRawCurveTracks & InRawCurveData)
```

AST · строки 1947–1979

```
1949 Объявляет — auto UpdateWithFloatCurve = [&Sha](const FRichCurve& Curve) { UpdateWithData(Sha, Curve.DefaultValue); UpdateSHAWithArray(Sha, Curve.GetConstRefOfKeys()); UpdateWithData(Sha, Curve.PreInfinityExtrap); UpdateWithData(Sha, Curve.PostInfinityExtrap); };
1957 Перебор — for (const FFloatCurve& Curve : InRawCurveData.FloatCurves)
1959   Вызывает UpdateWithData(Sha, Curve.GetName())
1960   Вызывает UpdateWithFloatCurve(Curve.FloatCurve)
1963 Перебор — for (const FTransformCurve& Curve : InRawCurveData.TransformCurves)
1965   Вызывает UpdateWithData(Sha, Curve.GetName())
1967   Объявляет — auto UpdateWithComponent = [&Sha, &UpdateWithFloatCurve](const FVectorCurve& VectorCurve) { for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex) { UpdateWithFloatCurve(VectorCurve.FloatCurves[ChannelIndex]); } };
1975   Вызывает UpdateWithComponent(Curve.TranslationCurve)
1976   Вызывает UpdateWithComponent(Curve.RotationCurve)
1977   Вызывает UpdateWithComponent(Curve.ScaleCurve)
```

<a id="sym-1313220"></a>

## UpdateSHAWithCurves::__anon28236ab30c02

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1950 · function

```
UpdateSHAWithCurves::__anon28236ab30c02(const FRichCurve& Curve)
```

Лямбда AST · строки 1950–1955

```
1949 Захват лямбды — [&Sha]
1951 Вызывает UpdateWithData(Sha, Curve.DefaultValue)
1952 Вызывает UpdateSHAWithArray(Sha, Curve.GetConstRefOfKeys())
1953 Вызывает UpdateWithData(Sha, Curve.PreInfinityExtrap)
1954 Вызывает UpdateWithData(Sha, Curve.PostInfinityExtrap)
```

<a id="sym-1313221"></a>

## UpdateSHAWithCurves::__anon28236ab30d02

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1968 · function

```
UpdateSHAWithCurves::__anon28236ab30d02(const FVectorCurve& VectorCurve)
```

Лямбда AST · строки 1968–1973

```
1967 Захват лямбды — [&Sha, &UpdateWithFloatCurve]
1969 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
1971   Вызывает UpdateWithFloatCurve(VectorCurve.FloatCurves[ChannelIndex])
```

<a id="sym-1313222"></a>

## GenerateGuidFromRawAnimData

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 1981 · function

```
FGuid GenerateGuidFromRawAnimData(const TArray<FRawAnimSequenceTrack> & RawAnimationData,const FRawCurveTracks & RawCurveData)
```

AST · строки 1981–1998

```
1983 Объявляет — FSHA1 Sha;
1985 Перебор — for (const FRawAnimSequenceTrack& Track : RawAnimationData)
1987   Вызывает UpdateSHAWithRawTrack(Sha, Track)
1990 Вызывает UpdateSHAWithCurves(Sha, RawCurveData)
1992 Вызывает Sha.Final()
1994 Объявляет — uint32 Hash[5];
1995 Вызывает Sha.GetHash((uint8*)Hash)
1996 Объявляет — FGuid Guid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]);
1997 Возвращает Guid
```

<a id="sym-1313223"></a>

## UE::Animation::Private::OnInvalidMaybeMappedAllocatorNum

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 2003 · function

```
FORCENOINLINE void UE::Animation::Private::OnInvalidMaybeMappedAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 2003–2007

```
2005 Вызывает UE_LOG(LogAnimation, Fatal, TEXT("Trying to resize TMaybeMappedAllocator to an invalid size of %d with element size %" SIZE_T_FMT), NewNum, NumBytesPerElement)
2006 Цикл — for (;;)
2006   Операция — ;
```

<a id="sym-1313224"></a>

## TMaybeMappedAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Engine/Private/Animation/AnimCompressionTypes.cpp, строка 2009 · prototype

```
void TMaybeMappedAllocator::ForAnyElementType::ResizeAllocation(SizeType PreviousNumElements,SizeType NumElements,SIZE_T NumBytesPerElement)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364924)

<a id="sym-1313225"></a>

## UAnimCurveCompressionCodec::UAnimCurveCompressionCodec

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec.cpp, строка 12 · function

```
UAnimCurveCompressionCodec::UAnimCurveCompressionCodec(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1313226"></a>

## UAnimCurveCompressionCodec::Serialize

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec.cpp, строка 17 · function

```
void UAnimCurveCompressionCodec::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 17–36

```
19 Вызывает Super::Serialize(Ar)
21 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
22 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
24 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::RemoveAnimCurveCompressionCodecInstanceGuid)
26   Ветка препроцессора — #if !WITH_EDITOR
27     Если (Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) >= FFortniteReleaseBranchCustomObjectVersion::SerializeAnimCurveCompressionCodecGuidOnCook)
27       Операция — 
31   Вызывает check(Ar.IsLoading())
32   Объявляет — FGuid InstanceGuid;
33   Операция — Ar << InstanceGuid
```

<a id="sym-1313227"></a>

## UAnimCurveCompressionCodec::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec.cpp, строка 39 · function

```
int64 UAnimCurveCompressionCodec::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

AST · строки 39–47

```
41 Ветка препроцессора — #if WITH_EDITOR
43   Возвращает 2 * int64(AnimSequence.GetApproxCurveRawSize())
44   Ветка препроцессора — #else
45     Возвращает -1
```

<a id="sym-1313228"></a>

## UAnimCurveCompressionCodec::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec.cpp, строка 49 · function

```
void UAnimCurveCompressionCodec::PopulateDDCKey(FArchive & Ar)
```

AST · строки 49–57

```
55 Объявляет — FString ClassName = GetClass()->GetName();
56 Операция — Ar << ClassName
```

<a id="sym-1313229"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::UAnimCurveCompressionCodec_CompressedRichCurve

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_CompressedRichCurve.cpp, строка 11 · function

```
UAnimCurveCompressionCodec_CompressedRichCurve::UAnimCurveCompressionCodec_CompressedRichCurve(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в MaxCurveError значение 0.0f
16   Записывает в UseAnimSequenceSampleRate значение true
17   Записывает в ErrorSampleRate значение 60.0f
```

<a id="sym-1313230"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::Compress

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_CompressedRichCurve.cpp, строка 40 · function

```
bool UAnimCurveCompressionCodec_CompressedRichCurve::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

AST · строки 40–113

```
42 Объявляет — int32 NumCurves = AnimSeq.RawFloatCurves.Num();
44 Объявляет — TArray<FCurveDesc> Curves;
45 Вызывает Curves.Reserve(NumCurves)
46 Вызывает Curves.AddUninitialized(NumCurves)
48 Объявляет — int32 KeyDataOffset = 0;
49 Обновляет KeyDataOffset операцией += с sizeof(FCurveDesc) * NumCurves
51 Объявляет — const FFrameRate& SamplingFrameRate = AnimSeq.SampledFrameRate;
52 Объявляет — const double SampleRate = AnimSeq.SampledFrameRate.AsDecimal();
54 Объявляет — TArray<uint8> KeyData;
56 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
58   Объявляет — const FFloatCurve& Curve = AnimSeq.RawFloatCurves[CurveIndex];
60   Объявляет — FRichCurve RawCurve = Curve.FloatCurve;
61   Вызывает RawCurve.RemoveRedundantAutoTangentKeys(MaxCurveError)
63   Объявляет — FCompressedRichCurve CompressedCurve;
64   Вызывает RawCurve.CompressCurve(CompressedCurve, MaxCurveError, SampleRate)
66   Объявляет — FCurveDesc& CurveDesc = Curves[CurveIndex];
67   Записывает в CurveDesc.CompressionFormat значение CompressedCurve.CompressionFormat
68   Записывает в CurveDesc.KeyTimeCompressionFormat значение CompressedCurve.KeyTimeCompressionFormat
69   Записывает в CurveDesc.PreInfinityExtrap значение CompressedCurve.PreInfinityExtrap
70   Записывает в CurveDesc.PostInfinityExtrap значение CompressedCurve.PostInfinityExtrap
71   Записывает в CurveDesc.ConstantValueNumKeys значение CompressedCurve.ConstantValueNumKeys
72   Записывает в CurveDesc.KeyDataOffset значение KeyDataOffset
74   Обновляет KeyDataOffset операцией += с CompressedCurve.CompressedKeys.Num()
75   Вызывает KeyData.Append(CompressedCurve.CompressedKeys)
78   Если (!!ValidateCompressedRichCurveEvaluation)
80     Объявляет — const int32 SamplesToTake = AnimSeq.NumberOfKeys;
81     Цикл — for (int32 KeyIndex = 0; KeyIndex < SamplesToTake; ++KeyIndex)
84       Объявляет — const double EvalTime = SamplingFrameRate.AsSeconds(KeyIndex);
85       Объявляет — const float RawValue = Curve.FloatCurve.Eval(EvalTime);
86       Объявляет — const float CompressedValue = CompressedCurve.Eval(EvalTime);
88       Объявляет — const float AbsDelta = FMath::Abs(CompressedValue - RawValue);
89       Если (!FMath::IsNearlyZero(AbsDelta, MaxCurveError + UE_KINDA_SMALL_NUMBER))
92         Вызывает UE_LOGF(LogAnimationCompression, Warning, "Curve %ls: delta too large %f, between %f and %f, at %f", *Curve.GetName().ToString(), AbsDelta, RawValue, CompressedValue, EvalTime)
98 Объявляет — TArray<uint8> TempBytes;
99 Вызывает TempBytes.Reserve(KeyDataOffset)
104 Объявляет — FMemoryWriter Ar(TempBytes, /*bIsPersistent=*/ true);
106 Вызывает Ar.Serialize(Curves.GetData(), sizeof(FCurveDesc) * NumCurves)
107 Вызывает Ar.Serialize(KeyData.GetData(), KeyData.Num())
109 Записывает в OutResult.CompressedBytes значение TempBytes
110 Записывает в OutResult.Codec значение this
112 Возвращает true
```

<a id="sym-1313231"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_CompressedRichCurve.cpp, строка 115 · function

```
void UAnimCurveCompressionCodec_CompressedRichCurve::PopulateDDCKey(FArchive & Ar)
```

AST · строки 115–125

```
117 Вызывает Super::PopulateDDCKey(Ar)
119 Объявляет — int32 CodecVersion = 0;
121 Операция — Ar << CodecVersion
122 Операция — Ar << MaxCurveError
123 Операция — Ar << UseAnimSequenceSampleRate
124 Операция — Ar << ErrorSampleRate
```

<a id="sym-1313232"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_CompressedRichCurve.cpp, строка 128 · function

```
void UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

AST · строки 128–168

```
130 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
131 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
133 Если (NumCurves == 0)
135   Завершает вызов без значения
138 Объявляет — const uint8* Buffer = AnimSeq.CompressedCurveByteStream.GetData();
140 Объявляет — auto GetNameFromIndex = [&IndexedCurveNames](int32 InCurveIndex) { return IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName; };
146 Объявляет — FCompressedRichCurve::FStaticEvalArgs Args;
147 Записывает в Args.Time значение CurrentTime
148 Записывает в Args.DefaultValue значение 0.0f
150 Объявляет — auto GetValueFromIndex = [&IndexedCurveNames, Buffer, &Args](int32 InCurveIndex) { const FCurveDesc* CurveDescriptions = (const FCurveDesc*)(Buffer); const FCurveDesc& Curve = CurveDescriptions[IndexedCurveNames[InCurveIndex].CurveIndex]; const uint8* CompressedKeys = Buffer + Curve.KeyDataOffset; Args.CompressionFormat = Curve.CompressionFormat; Args.KeyTimeCompressionFormat = Curve.KeyTimeCompressionFormat; Args.PreInfinityExtrap = Curve.PreInfinityExtrap; Args.PostInfinityExtrap = Curve.PostInfinityExtrap; Args.ConstantValueNumKeys = Curve.ConstantValueNumKeys; Args.CompressedKeys = CompressedKeys; const float Value = FCompressedRichCurve::StaticEval(Args); return Value; };
167 Вызывает UE::Anim::FCurveUtils::BuildSorted(Curves, NumCurves, GetNameFromIndex, GetValueFromIndex, Curves.GetFilter())
```

<a id="sym-1313233"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves::__anon7e4506400102

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_CompressedRichCurve.cpp, строка 141 · function

```
UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves::__anon7e4506400102(int32 InCurveIndex)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [&IndexedCurveNames]
142 Возвращает IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName
```

<a id="sym-1313234"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves::__anon7e4506400202

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_CompressedRichCurve.cpp, строка 151 · function

```
UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurves::__anon7e4506400202(int32 InCurveIndex)
```

Лямбда AST · строки 151–165

```
150 Захват лямбды — [&IndexedCurveNames, Buffer, &Args]
152 Объявляет — const FCurveDesc* CurveDescriptions = (const FCurveDesc*)(Buffer);
153 Объявляет — const FCurveDesc& Curve = CurveDescriptions[IndexedCurveNames[InCurveIndex].CurveIndex];
154 Объявляет — const uint8* CompressedKeys = Buffer + Curve.KeyDataOffset;
156 Записывает в Args.CompressionFormat значение Curve.CompressionFormat
157 Записывает в Args.KeyTimeCompressionFormat значение Curve.KeyTimeCompressionFormat
158 Записывает в Args.PreInfinityExtrap значение Curve.PreInfinityExtrap
159 Записывает в Args.PostInfinityExtrap значение Curve.PostInfinityExtrap
160 Записывает в Args.ConstantValueNumKeys значение Curve.ConstantValueNumKeys
161 Записывает в Args.CompressedKeys значение CompressedKeys
163 Объявляет — const float Value = FCompressedRichCurve::StaticEval(Args);
164 Возвращает Value
```

<a id="sym-1313235"></a>

## UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurve

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_CompressedRichCurve.cpp, строка 170 · function

```
float UAnimCurveCompressionCodec_CompressedRichCurve::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName InCurveName,float CurrentTime) const
```

AST · строки 170–201

```
172 Объявляет — const uint8* Buffer = AnimSeq.CompressedCurveByteStream.GetData();
173 Объявляет — const FCurveDesc* CurveDescriptions = (const FCurveDesc*)(Buffer);
175 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
176 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
177 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
179   Объявляет — const FName& CurveName = IndexedCurveNames[CurveIndex].CurveName;
180   Если (CurveName == InCurveName)
182     Объявляет — const FCurveDesc& Curve = CurveDescriptions[CurveIndex];
183     Объявляет — const uint8* CompressedKeys = Buffer + Curve.KeyDataOffset;
185     Объявляет — FCompressedRichCurve::FStaticEvalArgs Args;
186     Записывает в Args.CompressionFormat значение Curve.CompressionFormat
187     Записывает в Args.KeyTimeCompressionFormat значение Curve.KeyTimeCompressionFormat
188     Записывает в Args.PreInfinityExtrap значение Curve.PreInfinityExtrap
189     Записывает в Args.PostInfinityExtrap значение Curve.PostInfinityExtrap
190     Записывает в Args.ConstantValueNumKeys значение Curve.ConstantValueNumKeys
191     Записывает в Args.CompressedKeys значение CompressedKeys
192     Записывает в Args.Time значение CurrentTime
193     Записывает в Args.DefaultValue значение 0.0f
195     Объявляет — const float Value = FCompressedRichCurve::StaticEval(Args);
196     Возвращает Value
200 Возвращает 0.0f
```

<a id="sym-1313236"></a>

## FAnimCurveBufferAccess::FAnimCurveBufferAccess

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 12 · function

```
FAnimCurveBufferAccess::FAnimCurveBufferAccess(const UAnimSequenceBase * InSequenceBase,FName InName)
```

AST · строки 12–47

```
13 Инициализирует — : NumSamples(INDEX_NONE) , SampleRate(0.f) , CompressedBuffer(nullptr) , RawCurve(nullptr) , bUseCompressedData(false)
19 Если (InSequenceBase->HasCurveData(InName, false))
21   Если (const UAnimSequence* InSequence = Cast<UAnimSequence>(InSequenceBase))
23     Если (InSequence->IsCurveCompressedDataValid())
25       Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = InSequence->GetCompressedData();
26       Если (UAnimCurveCompressionCodec_UniformIndexable* IndexableCompressedCurve = Cast<UAnimCurveCompressionCodec_UniformIndexable>(CompressedAnimSequence.Get().CurveCompressionCodec))
28         Записывает в bUseCompressedData значение IndexableCompressedCurve->GetCurveBufferAndSamples(CompressedAnimSequence.Get(), InName, CompressedBuffer, NumSamples, SampleRate)
30       Иначе
32         Вызывает UE_LOGF(LogAnimation, Warning, "Trying to use FAnimCurveBufferAccess on an animation that is not compressed with UniformIndexable, this is not supported and will not work in cooked builds. Animation: %ls", *InSequence->GetFullName())
37   Если (!CompressedBuffer)
39     Записывает в RawCurve значение (const FFloatCurve*)InSequenceBase->GetCurveData().GetCurveData(InName)
41     Если (RawCurve)
43       Записывает в NumSamples значение RawCurve->FloatCurve.GetNumKeys()
```

<a id="sym-1313237"></a>

## FAnimCurveBufferAccess::GetValue

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 49 · function

```
float FAnimCurveBufferAccess::GetValue(int32 SampleIndex) const
```

AST · строки 49–66

```
51 Если (IsValid())
53   Вызывает check(SampleIndex >= 0 && SampleIndex <= NumSamples)
55   Если (bUseCompressedData)
57     Возвращает CompressedBuffer[SampleIndex]
59   Иначе
61     Объявляет — const TArray<FRichCurveKey>& Keys = RawCurve->FloatCurve.GetConstRefOfKeys();
62     Возвращает Keys[SampleIndex].Value
65 Возвращает 0.f
```

<a id="sym-1313238"></a>

## FAnimCurveBufferAccess::GetTime

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 68 · function

```
float FAnimCurveBufferAccess::GetTime(int32 SampleIndex) const
```

AST · строки 68–86

```
70 Если (IsValid())
72   Вызывает check(SampleIndex >= 0 && SampleIndex <= NumSamples)
74   Если (bUseCompressedData)
76     Объявляет — const float InvSampleRate = 1.0f / SampleRate;
77     Возвращает SampleIndex * InvSampleRate
79   Иначе
81     Объявляет — const TArray<FRichCurveKey>& Keys = RawCurve->FloatCurve.GetConstRefOfKeys();
82     Возвращает Keys[SampleIndex].Time
85 Возвращает 0.f
```

<a id="sym-1313239"></a>

## UAnimCurveCompressionCodec_UniformIndexable::UAnimCurveCompressionCodec_UniformIndexable

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 88 · function

```
UAnimCurveCompressionCodec_UniformIndexable::UAnimCurveCompressionCodec_UniformIndexable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 88–92

```
89 Инициализирует — : Super(ObjectInitializer)
90 Пустое тело функции.
```

<a id="sym-1313240"></a>

## UAnimCurveCompressionCodec_UniformIndexable::Compress

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 95 · function

```
bool UAnimCurveCompressionCodec_UniformIndexable::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

AST · строки 95–148

```
97 Объявляет — const int32 NumCurves = AnimSeq.RawFloatCurves.Num();
98 Объявляет — const int32 NumSamples = AnimSeq.NumberOfKeys;
100 Объявляет — int32 BufferSize = 0;
101 Обновляет BufferSize операцией += с sizeof(int32)
102 Обновляет BufferSize операцией += с sizeof(float)
103 Обновляет BufferSize операцией += с sizeof(float) * NumCurves * NumSamples
105 Объявляет — TArray<uint8> Buffer;
106 Вызывает Buffer.Reserve(BufferSize)
107 Вызывает Buffer.AddUninitialized(BufferSize)
109 Объявляет — int32 BufferOffset = 0;
111 Объявляет — int32* NumSamplesPtr = (int32*)&Buffer[BufferOffset];
112 Обновляет BufferOffset операцией += с sizeof(int32)
114 Объявляет — float* SampleRatePtr = (float*)&Buffer[BufferOffset];
115 Обновляет BufferOffset операцией += с sizeof(float)
117 Записывает в *NumSamplesPtr значение NumSamples
118 Записывает в *SampleRatePtr значение AnimSeq.SampledFrameRate.AsDecimal()
120 Если (NumCurves > 0 && NumSamples > 0)
122   Объявляет — float* AnimatedSamplesPtr = (float*)&Buffer[BufferOffset];
123   Обновляет BufferOffset операцией += с sizeof(float) * NumCurves * NumSamples
128   Перебор — for (const FFloatCurve& Curve : AnimSeq.RawFloatCurves)
130     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
132       Объявляет — const double FrameSampleTime = AnimSeq.SampledFrameRate.AsSeconds(SampleIndex);
133       Объявляет — const float SampleTime = FMath::Clamp(FrameSampleTime, 0.0f, AnimSeq.SequenceLength);
134       Объявляет — const float SampleValue = Curve.FloatCurve.Eval(SampleTime);
136       Записывает в (*AnimatedSamplesPtr) значение SampleValue
137       Операция — ++AnimatedSamplesPtr
142 Вызывает check(BufferOffset == BufferSize)
144 Записывает в OutResult.CompressedBytes значение Buffer
145 Записывает в OutResult.Codec значение this
147 Возвращает true
```

<a id="sym-1313241"></a>

## UAnimCurveCompressionCodec_UniformIndexable::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 150 · function

```
int64 UAnimCurveCompressionCodec_UniformIndexable::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

AST · строки 150–161

```
152 Объявляет — const int64 NumCurves = AnimSequence.GetDataModelInterface()->GetFloatCurves().Num();
153 Объявляет — const int64 NumSamples = AnimSequence.GetNumberOfSampledKeys();
155 Объявляет — int64 BufferSize = 0;
156 Обновляет BufferSize операцией += с sizeof(int32)
157 Обновляет BufferSize операцией += с sizeof(float)
158 Обновляет BufferSize операцией += с sizeof(float) * NumCurves * NumSamples
160 Возвращает BufferSize
```

<a id="sym-1313242"></a>

## UAnimCurveCompressionCodec_UniformIndexable::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 163 · function

```
void UAnimCurveCompressionCodec_UniformIndexable::PopulateDDCKey(FArchive & Ar)
```

AST · строки 163–170

```
165 Вызывает Super::PopulateDDCKey(Ar)
167 Объявляет — int32 CodecVersion = 0;
169 Операция — Ar << CodecVersion
```

<a id="sym-1313243"></a>

## UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 173 · function

```
void UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

AST · строки 173–223

```
175 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
176 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
178 Если (NumCurves == 0)
180   Завершает вызов без значения
183 Объявляет — const uint8* Buffer = AnimSeq.CompressedCurveByteStream.GetData();
185 Объявляет — int32 BufferOffset = 0;
187 Объявляет — const int32 NumSamples = *(const int32*)&Buffer[BufferOffset];
188 Обновляет BufferOffset операцией += с sizeof(int32)
190 Если (NumSamples == 0)
192   Завершает вызов без значения
195 Объявляет — const float SampleRate = *(const float*)&Buffer[BufferOffset];
196 Обновляет BufferOffset операцией += с sizeof(float)
198 Объявляет — const float* AnimatedSamplesPtr = (const float*)&Buffer[BufferOffset];
199 Обновляет BufferOffset операцией += с sizeof(float) * NumCurves * NumSamples
201 Объявляет — const float SamplePoint = CurrentTime * SampleRate;
202 Объявляет — const int32 SampleIndex0 = FMath::Clamp(FMath::FloorToInt(SamplePoint), 0, NumSamples - 1);
203 Объявляет — const int32 SampleIndex1 = FMath::Min(SampleIndex0 + 1, NumSamples - 1);
204 Объявляет — const float InterpolationAlpha = SamplePoint - float(SampleIndex0);
206 Объявляет — auto GetNameFromIndex = [&IndexedCurveNames](int32 InCurveIndex) { return IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName; };
211 Объявляет — auto GetValueFromIndex = [&IndexedCurveNames, AnimatedSamplesPtr, NumSamples, SampleIndex0, SampleIndex1, InterpolationAlpha](int32 InCurveIndex) { const int32 CurveIndex = IndexedCurveNames[InCurveIndex].CurveIndex; const float* CurveSamplesPtr = AnimatedSamplesPtr + (CurveIndex * NumSamples); const float Sample0 = CurveSamplesPtr[SampleIndex0]; const float Sample1 = CurveSamplesPtr[SampleIndex1]; const float Sample = FMath::Lerp(Sample0, Sample1, InterpolationAlpha); return Sample; };
222 Вызывает UE::Anim::FCurveUtils::BuildSorted(Curves, NumCurves, GetNameFromIndex, GetValueFromIndex, Curves.GetFilter())
```

<a id="sym-1313244"></a>

## UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves::__anon7349e30c0102

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 207 · function

```
UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves::__anon7349e30c0102(int32 InCurveIndex)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [&IndexedCurveNames]
208 Возвращает IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName
```

<a id="sym-1313245"></a>

## UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves::__anon7349e30c0202

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 212 · function

```
UAnimCurveCompressionCodec_UniformIndexable::DecompressCurves::__anon7349e30c0202(int32 InCurveIndex)
```

Лямбда AST · строки 212–220

```
211 Захват лямбды — [&IndexedCurveNames, AnimatedSamplesPtr, NumSamples, SampleIndex0, SampleIndex1, InterpolationAlpha]
213 Объявляет — const int32 CurveIndex = IndexedCurveNames[InCurveIndex].CurveIndex;
214 Объявляет — const float* CurveSamplesPtr = AnimatedSamplesPtr + (CurveIndex * NumSamples);
216 Объявляет — const float Sample0 = CurveSamplesPtr[SampleIndex0];
217 Объявляет — const float Sample1 = CurveSamplesPtr[SampleIndex1];
218 Объявляет — const float Sample = FMath::Lerp(Sample0, Sample1, InterpolationAlpha);
219 Возвращает Sample
```

<a id="sym-1313246"></a>

## UAnimCurveCompressionCodec_UniformIndexable::DecompressCurve

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 225 · function

```
float UAnimCurveCompressionCodec_UniformIndexable::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName InCurveName,float CurrentTime) const
```

AST · строки 225–274

```
227 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
228 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
230 Если (NumCurves == 0)
232   Возвращает 0.0f
235 Объявляет — const uint8* Buffer = AnimSeq.CompressedCurveByteStream.GetData();
237 Объявляет — int32 BufferOffset = 0;
239 Объявляет — const int32 NumSamples = *(const int32*)&Buffer[BufferOffset];
240 Обновляет BufferOffset операцией += с sizeof(int32)
242 Если (NumSamples == 0)
244   Возвращает 0.0f
247 Объявляет — const float SampleRate = *(const float*)&Buffer[BufferOffset];
248 Обновляет BufferOffset операцией += с sizeof(float)
250 Объявляет — const float* AnimatedSamplesPtr = (const float*)&Buffer[BufferOffset];
251 Обновляет BufferOffset операцией += с sizeof(float) * NumCurves * NumSamples
253 Объявляет — const float SamplePoint = CurrentTime * SampleRate;
254 Объявляет — const int32 SampleIndex0 = FMath::Clamp(FMath::FloorToInt(SamplePoint), 0, NumSamples - 1);
255 Объявляет — const int32 SampleIndex1 = FMath::Min(SampleIndex0 + 1, NumSamples - 1);
256 Объявляет — const float InterpolationAlpha = SamplePoint - float(SampleIndex0);
258 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
260   Объявляет — const FName& CurveName = IndexedCurveNames[CurveIndex].CurveName;
261   Если (CurveName == InCurveName)
263     Объявляет — const float* CurveSamplesPtr = AnimatedSamplesPtr + (CurveIndex * NumSamples);
265     Объявляет — const float Sample0 = CurveSamplesPtr[SampleIndex0];
266     Объявляет — const float Sample1 = CurveSamplesPtr[SampleIndex1];
267     Объявляет — const float Sample = FMath::Lerp(Sample0, Sample1, InterpolationAlpha);
269     Возвращает Sample
273 Возвращает 0.0f
```

<a id="sym-1313247"></a>

## UAnimCurveCompressionCodec_UniformIndexable::GetCurveBufferAndSamples

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformIndexable.cpp, строка 276 · function

```
bool UAnimCurveCompressionCodec_UniformIndexable::GetCurveBufferAndSamples(const FCompressedAnimSequence & AnimSeq,FName CurveName,const float * & OutCurveBuffer,int32 & OutSamples,float & OutSampleRate)
```

AST · строки 276–313

```
278 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
279 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
281 Если (NumCurves == 0)
283   Возвращает false
286 Объявляет — const uint8* Buffer = AnimSeq.CompressedCurveByteStream.GetData();
288 Объявляет — int32 BufferOffset = 0;
290 Записывает в OutSamples значение *(const int32*)&Buffer[BufferOffset]
291 Обновляет BufferOffset операцией += с sizeof(int32)
293 Если (OutSamples == 0)
295   Возвращает false
298 Записывает в OutSampleRate значение *(const float*)&Buffer[BufferOffset]
299 Обновляет BufferOffset операцией += с sizeof(float)
301 Объявляет — const float* AnimatedSamplesPtr = (const float*)&Buffer[BufferOffset];
302 Обновляет BufferOffset операцией += с sizeof(float) * NumCurves * OutSamples
304 Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
306   Если (IndexedCurveNames[CurveIndex].CurveName == CurveName)
308     Записывает в OutCurveBuffer значение AnimatedSamplesPtr + (CurveIndex * OutSamples)
309     Возвращает true
312 Возвращает false
```

<a id="sym-1313248"></a>

## UAnimCurveCompressionCodec_UniformlySampled::UAnimCurveCompressionCodec_UniformlySampled

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 10 · function

```
UAnimCurveCompressionCodec_UniformlySampled::UAnimCurveCompressionCodec_UniformlySampled(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14   Записывает в UseAnimSequenceSampleRate значение true
15   Записывает в SampleRate значение 30.0f
```

<a id="sym-1313249"></a>

## UAnimCurveCompressionCodec_UniformlySampled::Compress

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 20 · function

```
bool UAnimCurveCompressionCodec_UniformlySampled::Compress(const FCompressibleAnimData & AnimSeq,FAnimCurveCompressionResult & OutResult)
```

AST · строки 20–151

```
22 Объявляет — const int32 NumCurves = AnimSeq.RawFloatCurves.Num();
23 Объявляет — const float Duration = AnimSeq.SequenceLength;
25 Объявляет — int32 NumSamples;
26 Объявляет — float SampleRate_;
27 Если (UseAnimSequenceSampleRate)
29   Записывает в NumSamples значение AnimSeq.NumberOfKeys
30   Записывает в SampleRate_ значение AnimSeq.SampledFrameRate.AsDecimal()
32 Иначе
37   Записывает в NumSamples значение FMath::RoundToInt(Duration * SampleRate) + 1
38   Записывает в SampleRate_ значение (NumSamples - 1) / Duration
41 Объявляет — int32 NumConstantCurves = 0;
42 Перебор — for (const FFloatCurve& Curve : AnimSeq.RawFloatCurves)
44   Если (Curve.FloatCurve.IsConstant())
46     Операция — NumConstantCurves++
50 Объявляет — const int32 NumAnimatedCurves = NumCurves - NumConstantCurves;
53 Объявляет — const int32 ConstantBitsetSize = sizeof(uint32) * ((NumCurves + 31) / 32);
55 Объявляет — int32 BufferSize = 0;
56 Обновляет BufferSize операцией += с sizeof(int32)
57 Обновляет BufferSize операцией += с sizeof(int32)
58 Обновляет BufferSize операцией += с sizeof(float)
59 Обновляет BufferSize операцией += с ConstantBitsetSize
60 Обновляет BufferSize операцией += с sizeof(float) * NumConstantCurves
61 Обновляет BufferSize операцией += с sizeof(float) * NumAnimatedCurves * NumSamples
63 Объявляет — TArray<uint8> Buffer;
64 Вызывает Buffer.Reserve(BufferSize)
65 Вызывает Buffer.AddUninitialized(BufferSize)
67 Объявляет — int32 BufferOffset = 0;
68 Объявляет — int32* NumConstantCurvesPtr = (int32*)&Buffer[BufferOffset];
69 Обновляет BufferOffset операцией += с sizeof(int32)
71 Объявляет — int32* NumSamplesPtr = (int32*)&Buffer[BufferOffset];
72 Обновляет BufferOffset операцией += с sizeof(int32)
74 Объявляет — float* SampleRatePtr = (float*)&Buffer[BufferOffset];
75 Обновляет BufferOffset операцией += с sizeof(float)
77 Записывает в *NumConstantCurvesPtr значение NumConstantCurves
78 Записывает в *NumSamplesPtr значение NumSamples
79 Записывает в *SampleRatePtr значение SampleRate_
81 Если (NumCurves > 0 && NumSamples > 0)
83   Объявляет — uint32* ConstantCurvesBitsetPtr = (uint32*)&Buffer[BufferOffset];
84   Обновляет BufferOffset операцией += с ConstantBitsetSize
85   Вызывает FMemory::Memzero(ConstantCurvesBitsetPtr, ConstantBitsetSize)
87   Объявляет — float* ConstantSamplesPtr = NumConstantCurves > 0 ? (float*)&Buffer[BufferOffset] : nullptr;
88   Обновляет BufferOffset операцией += с sizeof(float) * NumConstantCurves
90   Объявляет — float* AnimatedSamplesPtr = NumAnimatedCurves > 0 ? (float*)&Buffer[BufferOffset] : nullptr;
91   Обновляет BufferOffset операцией += с sizeof(float) * NumAnimatedCurves * NumSamples
93   Если (ConstantSamplesPtr)
95     Цикл — for (int32 CurveIndex = 0, ConstantCurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
97       Объявляет — const FFloatCurve& Curve = AnimSeq.RawFloatCurves[CurveIndex];
98       Если (Curve.FloatCurve.IsConstant())
100         Если (Curve.FloatCurve.IsEmpty())
102           Записывает в ConstantSamplesPtr[ConstantCurveIndex] значение Curve.FloatCurve.DefaultValue
104         Иначе
106           Записывает в ConstantSamplesPtr[ConstantCurveIndex] значение Curve.FloatCurve.Keys[0].Value
110         Обновляет ConstantCurvesBitsetPtr[CurveIndex / 32] операцией |= с 1 << (CurveIndex % 32)
111         Операция — ConstantCurveIndex++
116   Если (AnimatedSamplesPtr)
121     Объявляет — const float InvSampleRate = 1.0f / SampleRate_;
122     Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
124       Объявляет — const float SampleTime = FMath::Clamp(SampleIndex * InvSampleRate, 0.0f, Duration);
125       Объявляет — float* AnimatedSamples = AnimatedSamplesPtr + (SampleIndex * NumAnimatedCurves);
127       Цикл — for (int32 CurveIndex = 0, AnimatedCurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
129         Объявляет — const FFloatCurve& Curve = AnimSeq.RawFloatCurves[CurveIndex];
130         Если (Curve.FloatCurve.IsConstant())
133           Переходит к следующей итерации — continue;
136         Объявляет — const float SampleValue = Curve.FloatCurve.Eval(SampleTime);
138         Записывает в AnimatedSamples[AnimatedCurveIndex] значение SampleValue
139         Операция — AnimatedCurveIndex++
145 Вызывает check(BufferOffset == BufferSize)
147 Записывает в OutResult.CompressedBytes значение Buffer
148 Записывает в OutResult.Codec значение this
150 Возвращает true
```

<a id="sym-1313250"></a>

## UAnimCurveCompressionCodec_UniformlySampled::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 153 · function

```
int64 UAnimCurveCompressionCodec_UniformlySampled::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

AST · строки 153–183

```
156 Объявляет — int64 NumSamples;
157 Если (UseAnimSequenceSampleRate)
159   Записывает в NumSamples значение AnimSequence.GetNumberOfSampledKeys()
161 Иначе
163   Записывает в NumSamples значение FMath::RoundToInt(AnimSequence.GetPlayLength() * SampleRate) + 1
166 Объявляет — const int64 NumCurves = AnimSequence.GetDataModelInterface()->GetFloatCurves().Num();
168 Объявляет — const int64 ConstantBitsetSize = sizeof(uint32) * ((NumCurves + 31) / 32);
171 Объявляет — const int64 NumConstantCurves = 0;
172 Объявляет — const int64 NumAnimatedCurves = NumCurves;
174 Объявляет — int64 BufferSize = 0;
175 Обновляет BufferSize операцией += с sizeof(int32)
176 Обновляет BufferSize операцией += с sizeof(int32)
177 Обновляет BufferSize операцией += с sizeof(float)
178 Обновляет BufferSize операцией += с ConstantBitsetSize
179 Обновляет BufferSize операцией += с sizeof(float) * NumConstantCurves
180 Обновляет BufferSize операцией += с sizeof(float) * NumAnimatedCurves * NumSamples
182 Возвращает BufferSize
```

<a id="sym-1313251"></a>

## UAnimCurveCompressionCodec_UniformlySampled::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 185 · function

```
void UAnimCurveCompressionCodec_UniformlySampled::PopulateDDCKey(FArchive & Ar)
```

AST · строки 185–194

```
187 Вызывает Super::PopulateDDCKey(Ar)
189 Объявляет — int32 CodecVersion = 0;
191 Операция — Ar << CodecVersion
192 Операция — Ar << UseAnimSequenceSampleRate
193 Операция — Ar << SampleRate
```

<a id="sym-1313252"></a>

## UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 197 · function

```
void UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves(const FCompressedAnimSequence & AnimSeq,FBlendedCurve & Curves,float CurrentTime) const
```

AST · строки 197–274

```
199 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
200 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
202 Если (NumCurves == 0)
204   Завершает вызов без значения
207 Объявляет — const uint8* Buffer = AnimSeq.CompressedCurveByteStream.GetData();
209 Объявляет — int32 BufferOffset = 0;
210 Объявляет — const int32 NumConstantCurves = *(const int32*)&Buffer[BufferOffset];
211 Обновляет BufferOffset операцией += с sizeof(int32)
213 Объявляет — const int32 NumAnimatedCurves = NumCurves - NumConstantCurves;
215 Объявляет — const int32 NumSamples = *(const int32*)&Buffer[BufferOffset];
216 Обновляет BufferOffset операцией += с sizeof(int32)
218 Если (NumSamples == 0)
220   Завершает вызов без значения
223 Объявляет — const float SampleRate_ = *(const float*)&Buffer[BufferOffset];
224 Обновляет BufferOffset операцией += с sizeof(float)
226 Объявляет — const uint32* ConstantCurvesBitsetPtr = (const uint32*)&Buffer[BufferOffset];
227 Объявляет — const int32 ConstantBitsetSize = sizeof(uint32) * ((NumCurves + 31) / 32);
228 Обновляет BufferOffset операцией += с ConstantBitsetSize
230 Объявляет — const float* ConstantSamplesPtr = (const float*)&Buffer[BufferOffset];
231 Обновляет BufferOffset операцией += с sizeof(float) * NumConstantCurves
233 Объявляет — const float* AnimatedSamplesPtr = (const float*)&Buffer[BufferOffset];
234 Обновляет BufferOffset операцией += с sizeof(float) * NumAnimatedCurves * NumSamples
236 Объявляет — const float SamplePoint = CurrentTime * SampleRate_;
237 Объявляет — const int32 SampleIndex0 = FMath::Clamp(FMath::FloorToInt(SamplePoint), 0, NumSamples - 1);
238 Объявляет — const int32 SampleIndex1 = FMath::Min(SampleIndex0 + 1, NumSamples - 1);
239 Объявляет — const float InterpolationAlpha = SamplePoint - float(SampleIndex0);
241 Объявляет — const float* AnimatedSamples0 = AnimatedSamplesPtr + (SampleIndex0 * NumAnimatedCurves);
242 Объявляет — const float* AnimatedSamples1 = AnimatedSamplesPtr + (SampleIndex1 * NumAnimatedCurves);
244 Объявляет — int32 ConstantCurveIndex = 0, AnimatedCurveIndex = 0;
246 Объявляет — auto GetNameFromIndex = [&IndexedCurveNames](int32 InCurveIndex) { return IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName; };
251 Объявляет — auto GetValueFromIndex = [&IndexedCurveNames, ConstantCurvesBitsetPtr, &ConstantCurveIndex, &AnimatedCurveIndex, ConstantSamplesPtr, AnimatedSamples0, AnimatedSamples1, InterpolationAlpha](int32 InCurveIndex) { const int32 CurveIndex = IndexedCurveNames[InCurveIndex].CurveIndex; const bool bIsConstant = (ConstantCurvesBitsetPtr[CurveIndex / 32] & (1 << (CurveIndex % 32))) != 0; float Sample; if (bIsConstant) { Sample = ConstantSamplesPtr[ConstantCurveIndex]; } else { const float Sample0 = AnimatedSamples0[AnimatedCurveIndex]; const float Sample1 = AnimatedSamples1[AnimatedCurveIndex]; Sample = FMath::Lerp(Sample0, Sample1, InterpolationAlpha); } (bIsConstant ? ConstantCurveIndex : AnimatedCurveIndex)++; return Sample; };
273 Вызывает UE::Anim::FCurveUtils::BuildSorted(Curves, NumCurves, GetNameFromIndex, GetValueFromIndex, Curves.GetFilter())
```

<a id="sym-1313253"></a>

## UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves::__anon444dadcb0102

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 247 · function

```
UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves::__anon444dadcb0102(int32 InCurveIndex)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&IndexedCurveNames]
248 Возвращает IndexedCurveNames[IndexedCurveNames[InCurveIndex].CurveIndex].CurveName
```

<a id="sym-1313254"></a>

## UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves::__anon444dadcb0202

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 252 · function

```
UAnimCurveCompressionCodec_UniformlySampled::DecompressCurves::__anon444dadcb0202(int32 InCurveIndex)
```

Лямбда AST · строки 252–271

```
251 Захват лямбды — [&IndexedCurveNames, ConstantCurvesBitsetPtr, &ConstantCurveIndex, &AnimatedCurveIndex, ConstantSamplesPtr, AnimatedSamples0, AnimatedSamples1, InterpolationAlpha]
253 Объявляет — const int32 CurveIndex = IndexedCurveNames[InCurveIndex].CurveIndex;
254 Объявляет — const bool bIsConstant = (ConstantCurvesBitsetPtr[CurveIndex / 32] & (1 << (CurveIndex % 32))) != 0;
256 Объявляет — float Sample;
257 Если (bIsConstant)
259   Записывает в Sample значение ConstantSamplesPtr[ConstantCurveIndex]
261 Иначе
263   Объявляет — const float Sample0 = AnimatedSamples0[AnimatedCurveIndex];
264   Объявляет — const float Sample1 = AnimatedSamples1[AnimatedCurveIndex];
265   Записывает в Sample значение FMath::Lerp(Sample0, Sample1, InterpolationAlpha)
268 Операция — (bIsConstant ? ConstantCurveIndex : AnimatedCurveIndex)++
270 Возвращает Sample
```

<a id="sym-1313255"></a>

## UAnimCurveCompressionCodec_UniformlySampled::DecompressCurve

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionCodec_UniformlySampled.cpp, строка 276 · function

```
float UAnimCurveCompressionCodec_UniformlySampled::DecompressCurve(const FCompressedAnimSequence & AnimSeq,FName InCurveName,float CurrentTime) const
```

AST · строки 276–339

```
278 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedCurveNames = AnimSeq.IndexedCurveNames;
279 Объявляет — const int32 NumCurves = IndexedCurveNames.Num();
281 Если (NumCurves == 0)
283   Возвращает 0.0f
286 Объявляет — const uint8* Buffer = AnimSeq.CompressedCurveByteStream.GetData();
288 Объявляет — int32 BufferOffset = 0;
289 Объявляет — const int32 NumConstantCurves = *(const int32*)&Buffer[BufferOffset];
290 Обновляет BufferOffset операцией += с sizeof(int32)
292 Объявляет — const int32 NumSamples = *(const int32*)&Buffer[BufferOffset];
293 Обновляет BufferOffset операцией += с sizeof(int32)
295 Объявляет — const float SampleRate_ = *(const float*)&Buffer[BufferOffset];
296 Обновляет BufferOffset операцией += с sizeof(float)
298 Объявляет — const uint32* ConstantCurvesBitsetPtr = (const uint32*)&Buffer[BufferOffset];
299 Объявляет — const int32 ConstantBitsetSize = sizeof(uint32) * ((NumCurves + 31) / 32);
300 Обновляет BufferOffset операцией += с ConstantBitsetSize
302 Объявляет — const float* ConstantSamplesPtr = (const float*)&Buffer[BufferOffset];
303 Обновляет BufferOffset операцией += с sizeof(float) * NumConstantCurves
305 Объявляет — const float* AnimatedSamplesPtr = (const float*)&Buffer[BufferOffset];
306 Объявляет — const int32 NumAnimatedCurves = NumCurves - NumConstantCurves;
307 Обновляет BufferOffset операцией += с sizeof(float) * NumAnimatedCurves * NumSamples
309 Цикл — for (int32 CurveIndex = 0, ConstantCurveIndex = 0, AnimatedCurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
311   Объявляет — const FName& CurveName = IndexedCurveNames[CurveIndex].CurveName;
312   Объявляет — const bool bIsConstant = (ConstantCurvesBitsetPtr[CurveIndex / 32] & (1 << (CurveIndex % 32))) != 0;
313   Если (CurveName == InCurveName)
315     Объявляет — float Sample;
316     Если (bIsConstant)
318       Записывает в Sample значение ConstantSamplesPtr[ConstantCurveIndex]
320     Иначе
322       Объявляет — const float SamplePoint = CurrentTime * SampleRate_;
323       Объявляет — const int32 SampleIndex0 = FMath::Clamp(FMath::FloorToInt(SamplePoint), 0, NumSamples - 1);
324       Объявляет — const int32 SampleIndex1 = FMath::Min(SampleIndex0 + 1, NumSamples - 1);
325       Объявляет — const float InterpolationAlpha = SamplePoint - float(SampleIndex0);
327       Объявляет — const float Sample0 = AnimatedSamplesPtr[(SampleIndex0 * NumAnimatedCurves) + CurveIndex];
328       Объявляет — const float Sample1 = AnimatedSamplesPtr[(SampleIndex1 * NumAnimatedCurves) + CurveIndex];
329       Записывает в Sample значение FMath::Lerp(Sample0, Sample1, InterpolationAlpha)
332     Возвращает Sample
335   Операция — (bIsConstant ? ConstantCurveIndex : AnimatedCurveIndex)++
338 Возвращает 0.0f
```

<a id="sym-1313256"></a>

## UAnimCurveCompressionSettings::UAnimCurveCompressionSettings

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionSettings.cpp, строка 9 · function

```
UAnimCurveCompressionSettings::UAnimCurveCompressionSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1313257"></a>

## UAnimCurveCompressionSettings::GetCodec

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionSettings.cpp, строка 14 · function

```
UAnimCurveCompressionCodec * UAnimCurveCompressionSettings::GetCodec(const FString & Path)
```

Возвращает результат Codec->GetCodec с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Codec->GetCodec(Path)
```

<a id="sym-1313258"></a>

## UAnimCurveCompressionSettings::GetPreloadDependencies

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionSettings.cpp, строка 20 · function

```
void UAnimCurveCompressionSettings::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 20–28

```
22 Вызывает Super::GetPreloadDependencies(OutDeps)
24 Если (Codec != nullptr)
26   Вызывает OutDeps.Add(Codec)
```

<a id="sym-1313259"></a>

## UAnimCurveCompressionSettings::AreSettingsValid

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionSettings.cpp, строка 30 · function

```
bool UAnimCurveCompressionSettings::AreSettingsValid() const
```

AST · строки 30–33

```
32 Возвращает Codec != nullptr && Codec->IsCodecValid()
```

<a id="sym-1313260"></a>

## UAnimCurveCompressionSettings::Compress

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionSettings.cpp, строка 35 · function

```
bool UAnimCurveCompressionSettings::Compress(const FCompressibleAnimData & AnimSeq,FCompressedAnimSequence & OutCompressedData) const
```

AST · строки 35–51

```
37 Если (Codec == nullptr || !AreSettingsValid())
39   Возвращает false
42 Объявляет — FAnimCurveCompressionResult CompressionResult;
43 Объявляет — bool Success = Codec->Compress(AnimSeq, CompressionResult);
44 Если (Success)
46   Записывает в OutCompressedData.CompressedCurveByteStream значение CompressionResult.CompressedBytes
47   Записывает в OutCompressedData.CurveCompressionCodec значение CompressionResult.Codec
50 Возвращает Success
```

<a id="sym-1313261"></a>

## UAnimCurveCompressionSettings::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimCurveCompressionSettings.cpp, строка 53 · function

```
void UAnimCurveCompressionSettings::PopulateDDCKey(FArchive & Ar)
```

AST · строки 53–64

```
55 Если (Codec)
57   Вызывает Codec->PopulateDDCKey(Ar)
59 Иначе
61   Объявляет — static FString NoCodecString("<Missing Codec>");
62   Операция — Ar << NoCodecString
```

<a id="sym-1313262"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 13 · function

```
FArchive & operator <<(FArchive & Ar,FCurveMetaData & B)
```

Границы Ctags · строки 13–27

```
15 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
17 Операция — Ar << B.Type.bMaterial
18 Операция — Ar << B.Type.bMorphtarget
19 Операция — Ar << B.LinkedBones
21 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) >= FAnimPhysObjectVersion::AddLODToCurveMetaData)
23   Операция — Ar << B.MaxLOD
26 Возвращает Ar
```

<a id="sym-1313263"></a>

## FCurveMetaData::Serialize

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 29 · function

```
bool FCurveMetaData::Serialize(FArchive & Ar)
```

AST · строки 29–33

```
31 Операция — Ar << *this
32 Возвращает true
```

<a id="sym-1313264"></a>

## FCurveMetaData::FCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 35 · function

```
FCurveMetaData::FCurveMetaData()
```

AST · строки 35–38

```
36 Инициализирует — : MaxLOD(0xFF)
37 Пустое тело функции.
```

<a id="sym-1313265"></a>

## UAnimCurveMetaData::GetAssetRegistryTags

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 42 · function

```
void UAnimCurveMetaData::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 42–47

```
44 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
45 Вызывает Super::GetAssetRegistryTags(OutTags)
46 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313266"></a>

## UAnimCurveMetaData::GetAssetRegistryTags

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 49 · function

```
void UAnimCurveMetaData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 49–65

```
51 Вызывает Super::GetAssetRegistryTags(Context)
55 Объявляет — TStringBuilder<256> CurvesBuilder;
56 Операция — CurvesBuilder << USkeleton::CurveTagDelimiter
58 Вызывает ForEachCurveMetaData([&CurvesBuilder](FName InCurveName, const FCurveMetaData&) { CurvesBuilder << InCurveName; CurvesBuilder << USkeleton::CurveTagDelimiter; })
64 Вызывает Context.AddTag(FAssetRegistryTag(USkeleton::CurveNameTag, CurvesBuilder.ToString(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1313267"></a>

## UAnimCurveMetaData::GetAssetRegistryTags::__anon1cceb0320102

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 59 · function

```
UAnimCurveMetaData::GetAssetRegistryTags::__anon1cceb0320102(FName InCurveName, const FCurveMetaData&)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [&CurvesBuilder]
60 Операция — CurvesBuilder << InCurveName
61 Операция — CurvesBuilder << USkeleton::CurveTagDelimiter
```

<a id="sym-1313268"></a>

## UAnimCurveMetaData::ForEachCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 69 · function

```
void UAnimCurveMetaData::ForEachCurveMetaData(const TFunctionRef<void (FName,const FCurveMetaData &)> & InFunction) const
```

AST · строки 69–75

```
71 Перебор — for(const TPair<FName, FCurveMetaData>& MetaDataPair : CurveMetaData)
73   Вызывает InFunction(MetaDataPair.Key, MetaDataPair.Value)
```

<a id="sym-1313269"></a>

## UAnimCurveMetaData::GetCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 77 · function

```
const FCurveMetaData * UAnimCurveMetaData::GetCurveMetaData(FName InCurveName) const
```

Возвращает результат CurveMetaData.Find с аргументами InCurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает CurveMetaData.Find(InCurveName)
```

<a id="sym-1313270"></a>

## UAnimCurveMetaData::AddCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 82 · function

```
bool UAnimCurveMetaData::AddCurveMetaData(FName InCurveName,bool bInTransact)
```

AST · строки 82–108

```
84 Если (!CurveMetaData.Contains(InCurveName))
86   Ветка препроцессора — #if WITH_EDITOR
87     Если (bInTransact)
89       Вызывает GEditor->BeginTransaction(LOCTEXT("AddCurveMetaData", "Add Curve Metadata"))
91     Вызывает Modify()
94   Вызывает CurveMetaData.Add(InCurveName)
96   Вызывает IncreaseVersionNumber()
97   Вызывает OnCurveMetaDataChanged.Broadcast()
99   Ветка препроцессора — #if WITH_EDITOR
100     Если (bInTransact)
102       Вызывает GEditor->EndTransaction()
105   Возвращает true
107 Возвращает false
```

<a id="sym-1313271"></a>

## UAnimCurveMetaData::GetCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 110 · function

```
FCurveMetaData * UAnimCurveMetaData::GetCurveMetaData(FName InCurveName)
```

Возвращает результат CurveMetaData.Find с аргументами InCurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает CurveMetaData.Find(InCurveName)
```

<a id="sym-1313272"></a>

## UAnimCurveMetaData::GetCurveMetaDataNames

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 115 · function

```
void UAnimCurveMetaData::GetCurveMetaDataNames(TArray<FName> & OutNames) const
```

Передаёт управление CurveMetaData.GenerateKeyArray с аргументами OutNames. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает CurveMetaData.GenerateKeyArray(OutNames)
```

<a id="sym-1313273"></a>

## UAnimCurveMetaData::RefreshBoneIndices

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 120 · function

```
void UAnimCurveMetaData::RefreshBoneIndices(USkeleton * InSkeleton)
```

AST · строки 120–132

```
123 Перебор — for (TPair<FName, FCurveMetaData>& CurveMetaDataPair : CurveMetaData)
125   Перебор — for (FBoneReference& LinkedBone : CurveMetaDataPair.Value.LinkedBones)
127     Вызывает LinkedBone.Initialize(InSkeleton)
131 Вызывает IncreaseVersionNumber()
```

<a id="sym-1313274"></a>

## UAnimCurveMetaData::GetVersionNumber

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 134 · function

```
uint16 UAnimCurveMetaData::GetVersionNumber() const
```

AST · строки 134–137

```
136 Возвращает VersionNumber
```

<a id="sym-1313275"></a>

## UAnimCurveMetaData::RenameCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 141 · function

```
bool UAnimCurveMetaData::RenameCurveMetaData(FName OldName,FName NewName)
```

AST · строки 141–167

```
143 Если (OldName != NewName)
146   Если (CurveMetaData.Contains(NewName))
148     Возвращает false
151   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCurveMetaData", "Rename Curve Metadata"));
152   Вызывает Modify()
155   Объявляет — FCurveMetaData ExistingCopy;
156   Если (CurveMetaData.RemoveAndCopyValue(OldName, ExistingCopy))
158     Вызывает CurveMetaData.Add(NewName, ExistingCopy)
160     Вызывает IncreaseVersionNumber()
161     Вызывает OnCurveMetaDataChanged.Broadcast()
162     Возвращает true
166 Возвращает false
```

<a id="sym-1313276"></a>

## UAnimCurveMetaData::RemoveCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 169 · function

```
bool UAnimCurveMetaData::RemoveCurveMetaData(FName CurveName)
```

AST · строки 169–181

```
171 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveCurveMetaData", "Remove Curve Metadata"));
172 Вызывает Modify()
174 Объявляет — bool bChanged = CurveMetaData.Remove(CurveName) > 0;
175 Если (bChanged)
177   Вызывает IncreaseVersionNumber()
178   Вызывает OnCurveMetaDataChanged.Broadcast()
180 Возвращает bChanged
```

<a id="sym-1313277"></a>

## UAnimCurveMetaData::RemoveCurveMetaData

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 183 · function

```
bool UAnimCurveMetaData::RemoveCurveMetaData(TArrayView<FName> CurveNames)
```

AST · строки 183–199

```
185 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveCurveMetaData", "Remove Curve Metadata"));
186 Вызывает Modify()
188 Объявляет — bool bChanged = false;
189 Перебор — for(const FName& CurveName : CurveNames)
191   Обновляет bChanged операцией |= с RemoveCurveMetaData(CurveName)
193 Если (bChanged)
195   Вызывает IncreaseVersionNumber()
196   Вызывает OnCurveMetaDataChanged.Broadcast()
198 Возвращает bChanged
```

<a id="sym-1313278"></a>

## UAnimCurveMetaData::GetCurveMetaDataMaterial

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 202 · function

```
bool UAnimCurveMetaData::GetCurveMetaDataMaterial(FName CurveName) const
```

AST · строки 202–211

```
204 Объявляет — const FCurveMetaData* MetaData = GetCurveMetaData(CurveName);
205 Если (MetaData)
207   Возвращает MetaData->Type.bMaterial
210 Возвращает false
```

<a id="sym-1313279"></a>

## UAnimCurveMetaData::GetCurveMetaDataMorphTarget

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 213 · function

```
bool UAnimCurveMetaData::GetCurveMetaDataMorphTarget(FName CurveName) const
```

AST · строки 213–222

```
215 Объявляет — const FCurveMetaData* MetaData = GetCurveMetaData(CurveName);
216 Если (MetaData)
218   Возвращает MetaData->Type.bMorphtarget
221 Возвращает false
```

<a id="sym-1313280"></a>

## UAnimCurveMetaData::SetCurveMetaDataMaterial

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 224 · function

```
void UAnimCurveMetaData::SetCurveMetaDataMaterial(FName CurveName,bool bOverrideMaterial)
```

AST · строки 224–238

```
226 Объявляет — FCurveMetaData* MetaData = GetCurveMetaData(CurveName);
227 Если (MetaData)
229   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCurveMaterialFlag", "Set Curve Material Flag"));
230   Вызывает Modify()
233   Записывает в MetaData->Type.bMaterial значение bOverrideMaterial
235   Вызывает IncreaseVersionNumber()
236   Вызывает OnCurveMetaDataChanged.Broadcast()
```

<a id="sym-1313281"></a>

## UAnimCurveMetaData::SetCurveMetaDataMorphTarget

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 240 · function

```
void UAnimCurveMetaData::SetCurveMetaDataMorphTarget(FName CurveName,bool bOverrideMorphTarget)
```

AST · строки 240–254

```
242 Объявляет — FCurveMetaData* MetaData = GetCurveMetaData(CurveName);
243 Если (MetaData)
245   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCurveMoprhTargetFlag", "Set Curve Morph Target Flag"));
246   Вызывает Modify()
249   Записывает в MetaData->Type.bMorphtarget значение bOverrideMorphTarget
251   Вызывает IncreaseVersionNumber()
252   Вызывает OnCurveMetaDataChanged.Broadcast()
```

<a id="sym-1313282"></a>

## UAnimCurveMetaData::SetCurveMetaDataBoneLinks

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 256 · function

```
void UAnimCurveMetaData::SetCurveMetaDataBoneLinks(FName CurveName,const TArray<FBoneReference> & BoneLinks,uint8 InMaxLOD,USkeleton * InSkeleton)
```

AST · строки 256–279

```
258 Объявляет — FCurveMetaData* MetaData = GetCurveMetaData(CurveName);
259 Если (MetaData)
261   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCurveBoneLinksFlag", "Set Curve Bone Links"));
262   Вызывает Modify()
265   Записывает в MetaData->LinkedBones значение BoneLinks
266   Записывает в MetaData->MaxLOD значение InMaxLOD
268   Если (InSkeleton)
270     Перебор — for (FBoneReference& BoneReference : MetaData->LinkedBones)
272       Вызывает BoneReference.Initialize(InSkeleton)
276   Вызывает IncreaseVersionNumber()
277   Вызывает OnCurveMetaDataChanged.Broadcast()
```

<a id="sym-1313283"></a>

## UAnimCurveMetaData::RegisterOnCurveMetaDataChanged

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 281 · function

```
FDelegateHandle UAnimCurveMetaData::RegisterOnCurveMetaDataChanged(const FSimpleMulticastDelegate::FDelegate & InOnCurveMetaDataChanged)
```

Возвращает результат OnCurveMetaDataChanged.Add с аргументами InOnCurveMetaDataChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает OnCurveMetaDataChanged.Add(InOnCurveMetaDataChanged)
```

<a id="sym-1313284"></a>

## UAnimCurveMetaData::UnregisterOnCurveMetaDataChanged

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 286 · function

```
void UAnimCurveMetaData::UnregisterOnCurveMetaDataChanged(FDelegateHandle InHandle)
```

Передаёт управление OnCurveMetaDataChanged.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает OnCurveMetaDataChanged.Remove(InHandle)
```

<a id="sym-1313285"></a>

## UAnimCurveMetaData::IncreaseVersionNumber

Source/Runtime/Engine/Private/Animation/AnimCurveMetaData.cpp, строка 293 · function

```
void UAnimCurveMetaData::IncreaseVersionNumber()
```

AST · строки 293–302

```
295 Операция — VersionNumber++
298 Если (VersionNumber == 0)
300   Операция — VersionNumber++
```

<a id="sym-1313286"></a>

## FAnimCurveBase::PostSerializeFixup

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 34 · function

```
void FAnimCurveBase::PostSerializeFixup(FArchive & Ar)
```

AST с фрагментами · строки 34–49

```
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
37   Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::SmartNameRefactor)
39     Если (Ar.UEVer() >= VER_UE4_SKELETON_ADD_SMARTNAMES)
41       Объявляет — SmartName::UID_Type CurveUid = SmartName::MaxUID;
42       Операция — Ar << CurveUid
43       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Name_DEPRECATED.UID = CurveUid;
45       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313287"></a>

## FAnimCurveBase::Serialize

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 51 · function

```
bool FAnimCurveBase::Serialize(FArchive & Ar)
```

AST · строки 51–59

```
53 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
54 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
55 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
58 Возвращает false
```

<a id="sym-1313288"></a>

## FAnimCurveBase::PostSerialize

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 61 · function

```
void FAnimCurveBase::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 61–92

```
63 Ветка препроцессора — #if WITH_EDITORONLY_DATA
64   Если (Ar.IsLoading())
66     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::SmartNameRefactor)
72     Если (LastObservedName_DEPRECATED != NAME_None)
74       Записывает в Name_DEPRECATED.DisplayName значение LastObservedName_DEPRECATED
78     Если (Ar.CustomVer(FAnimObjectVersion::GUID) < FAnimObjectVersion::AnimSequenceCurveColors)
81       Записывает в CurveName значение Name_DEPRECATED.DisplayName
82       Записывает в Color значение MakeColor(CurveName)
85     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimationRemoveSmartNames)
87       Записывает в CurveName значение Name_DEPRECATED.DisplayName
89     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313289"></a>

## FAnimCurveBase::SetCurveTypeFlag

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 94 · function

```
void FAnimCurveBase::SetCurveTypeFlag(EAnimAssetCurveFlags InFlag,bool bValue)
```

AST · строки 94–104

```
96 Если (bValue)
98   Обновляет CurveTypeFlags операцией |= с InFlag
100 Иначе
102   Обновляет CurveTypeFlags операцией &= с ~InFlag
```

<a id="sym-1313290"></a>

## FAnimCurveBase::ToggleCurveTypeFlag

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 106 · function

```
void FAnimCurveBase::ToggleCurveTypeFlag(EAnimAssetCurveFlags InFlag)
```

AST · строки 106–110

```
108 Объявляет — bool Current = GetCurveTypeFlag(InFlag);
109 Вызывает SetCurveTypeFlag(InFlag, !Current)
```

<a id="sym-1313291"></a>

## FAnimCurveBase::GetCurveTypeFlag

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 112 · function

```
bool FAnimCurveBase::GetCurveTypeFlag(EAnimAssetCurveFlags InFlag) const
```

AST · строки 112–115

```
114 Возвращает (CurveTypeFlags & InFlag) != 0
```

<a id="sym-1313292"></a>

## FAnimCurveBase::SetCurveTypeFlags

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 118 · function

```
void FAnimCurveBase::SetCurveTypeFlags(int32 NewCurveTypeFlags)
```

Выполняет присваивание CurveTypeFlags из NewCurveTypeFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в CurveTypeFlags значение NewCurveTypeFlags
```

<a id="sym-1313293"></a>

## FAnimCurveBase::GetCurveTypeFlags

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 123 · function

```
int32 FAnimCurveBase::GetCurveTypeFlags() const
```

AST · строки 123–126

```
125 Возвращает CurveTypeFlags
```

<a id="sym-1313294"></a>

## FAnimCurveBase::MakeColor

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 129 · function

```
FLinearColor FAnimCurveBase::MakeColor(const FName & CurveName)
```

AST · строки 129–135

```
132 Объявляет — FRandomStream Stream(GetTypeHash(CurveName));
133 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
134 Возвращает FLinearColor::MakeFromHSV8(Hue, 196, 196)
```

<a id="sym-1313295"></a>

## FFloatCurve::CopyCurve

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 142 · function

```
void FFloatCurve::CopyCurve(const FFloatCurve & SourceCurve)
```

Выполняет присваивание FloatCurve из SourceCurve.FloatCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в FloatCurve значение SourceCurve.FloatCurve
```

<a id="sym-1313296"></a>

## FFloatCurve::Evaluate

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 147 · function

```
float FFloatCurve::Evaluate(float CurrentTime) const
```

Возвращает результат FloatCurve.Eval с аргументами CurrentTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FloatCurve.Eval(CurrentTime)
```

<a id="sym-1313297"></a>

## FFloatCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 152 · function

```
void FFloatCurve::UpdateOrAddKey(float NewKey,float CurrentTime)
```

Передаёт управление FloatCurve.UpdateOrAddKey с аргументами CurrentTime, NewKey. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает FloatCurve.UpdateOrAddKey(CurrentTime, NewKey)
```

<a id="sym-1313298"></a>

## FFloatCurve::GetKeys

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 157 · function

```
void FFloatCurve::GetKeys(TArray<float> & OutTimes,TArray<float> & OutValues) const
```

AST · строки 157–171

```
159 Объявляет — const int32 NumKeys = FloatCurve.GetNumKeys();
160 Вызывает OutTimes.Empty(NumKeys)
161 Вызывает OutValues.Empty(NumKeys)
162 Цикл — for (auto It = FloatCurve.GetKeyHandleIterator(); It; ++It)
164   Объявляет — const FKeyHandle KeyHandle = *It;
165   Объявляет — const float KeyTime = FloatCurve.GetKeyTime(KeyHandle);
166   Объявляет — const float Value = FloatCurve.Eval(KeyTime);
168   Вызывает OutTimes.Add(KeyTime)
169   Вызывает OutValues.Add(Value)
```

<a id="sym-1313299"></a>

## FFloatCurve::Resize

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 173 · function

```
void FFloatCurve::Resize(float NewLength,bool bInsert,float OldStartTime,float OldEndTime)
```

Передаёт управление FloatCurve.ReadjustTimeRange с аргументами 0, NewLength, bInsert, OldStartTime, OldEndTime. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает FloatCurve.ReadjustTimeRange(0, NewLength, bInsert, OldStartTime, OldEndTime)
```

<a id="sym-1313300"></a>

## FVectorCurve::CopyCurve

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 181 · function

```
void FVectorCurve::CopyCurve(const FVectorCurve & SourceCurve)
```

AST · строки 181–186

```
183 Записывает в FloatCurves[0] значение SourceCurve.FloatCurves[0]
184 Записывает в FloatCurves[1] значение SourceCurve.FloatCurves[1]
185 Записывает в FloatCurves[2] значение SourceCurve.FloatCurves[2]
```

<a id="sym-1313301"></a>

## FVectorCurve::Evaluate

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 188 · function

```
FVector FVectorCurve::Evaluate(float CurrentTime,float BlendWeight) const
```

AST · строки 188–197

```
190 Объявляет — FVector Value;
192 Записывает в Value.X значение FloatCurves[(int32)EIndex::X].Eval(CurrentTime)*BlendWeight
193 Записывает в Value.Y значение FloatCurves[(int32)EIndex::Y].Eval(CurrentTime)*BlendWeight
194 Записывает в Value.Z значение FloatCurves[(int32)EIndex::Z].Eval(CurrentTime)*BlendWeight
196 Возвращает Value
```

<a id="sym-1313302"></a>

## FVectorCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 199 · function

```
void FVectorCurve::UpdateOrAddKey(const FVector & NewKey,float CurrentTime)
```

AST · строки 199–204

```
201 Вызывает FloatCurves[(int32)EIndex::X].UpdateOrAddKey(CurrentTime, NewKey.X)
202 Вызывает FloatCurves[(int32)EIndex::Y].UpdateOrAddKey(CurrentTime, NewKey.Y)
203 Вызывает FloatCurves[(int32)EIndex::Z].UpdateOrAddKey(CurrentTime, NewKey.Z)
```

<a id="sym-1313303"></a>

## FVectorCurve::GetKeys

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 206 · function

```
void FVectorCurve::GetKeys(TArray<float> & OutTimes,TArray<FVector> & OutValues) const
```

AST · строки 206–235

```
209 Объявляет — int32 MaxNumKeys = 0;
210 Объявляет — int32 UsedCurveIndex = INDEX_NONE;
211 Цикл — for (int32 CurveIndex = 0; CurveIndex < 3; ++CurveIndex)
213   Объявляет — const int32 NumKeys = FloatCurves[CurveIndex].GetNumKeys();
214   Если (NumKeys > MaxNumKeys)
216     Записывает в MaxNumKeys значение NumKeys
217     Записывает в UsedCurveIndex значение CurveIndex
221 Если (UsedCurveIndex != INDEX_NONE)
223   Вызывает OutTimes.Empty(MaxNumKeys)
224   Вызывает OutValues.Empty(MaxNumKeys)
225   Цикл — for (auto It = FloatCurves[UsedCurveIndex].GetKeyHandleIterator(); It; ++It)
227     Объявляет — const FKeyHandle KeyHandle = *It;
228     Объявляет — const float KeyTime = FloatCurves[UsedCurveIndex].GetKeyTime(KeyHandle);
229     Объявляет — const FVector Value = Evaluate(KeyTime, 1.0f);
231     Вызывает OutTimes.Add(KeyTime)
232     Вызывает OutValues.Add(Value)
```

<a id="sym-1313304"></a>

## FVectorCurve::Resize

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 237 · function

```
void FVectorCurve::Resize(float NewLength,bool bInsert,float OldStartTime,float OldEndTime)
```

AST · строки 237–242

```
239 Вызывает FloatCurves[(int32)EIndex::X].ReadjustTimeRange(0, NewLength, bInsert, OldStartTime, OldEndTime)
240 Вызывает FloatCurves[(int32)EIndex::Y].ReadjustTimeRange(0, NewLength, bInsert, OldStartTime, OldEndTime)
241 Вызывает FloatCurves[(int32)EIndex::Z].ReadjustTimeRange(0, NewLength, bInsert, OldStartTime, OldEndTime)
```

<a id="sym-1313305"></a>

## FVectorCurve::GetNumKeys

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 244 · function

```
int32 FVectorCurve::GetNumKeys() const
```

AST · строки 244–254

```
246 Объявляет — int32 MaxNumKeys = 0;
247 Цикл — for (int32 CurveIndex = 0; CurveIndex < 3; ++CurveIndex)
249   Объявляет — const int32 NumKeys = FloatCurves[CurveIndex].GetNumKeys();
250   Записывает в MaxNumKeys значение FMath::Max(MaxNumKeys, NumKeys)
253 Возвращает MaxNumKeys
```

<a id="sym-1313306"></a>

## FTransformCurve::CopyCurve

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 260 · function

```
void FTransformCurve::CopyCurve(const FTransformCurve & SourceCurve)
```

AST · строки 260–265

```
262 Вызывает TranslationCurve.CopyCurve(SourceCurve.TranslationCurve)
263 Вызывает RotationCurve.CopyCurve(SourceCurve.RotationCurve)
264 Вызывает ScaleCurve.CopyCurve(SourceCurve.ScaleCurve)
```

<a id="sym-1313307"></a>

## FTransformCurve::Evaluate

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 267 · function

```
FTransform FTransformCurve::Evaluate(float CurrentTime,float BlendWeight) const
```

AST · строки 267–287

```
269 Объявляет — FTransform Value;
270 Вызывает Value.SetTranslation(TranslationCurve.Evaluate(CurrentTime, BlendWeight))
271 Если (ScaleCurve.DoesContainKey())
273   Вызывает Value.SetScale3D(ScaleCurve.Evaluate(CurrentTime, BlendWeight))
275 Иначе
277   Вызывает Value.SetScale3D(FVector(1.f))
281 Объявляет — FVector RotationAsVector = RotationCurve.Evaluate(CurrentTime, BlendWeight);
283 Объявляет — FRotator Rotator(RotationAsVector.Y, RotationAsVector.Z, RotationAsVector.X);
284 Вызывает Value.SetRotation(FQuat(Rotator))
286 Возвращает Value
```

<a id="sym-1313308"></a>

## FTransformCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 289 · function

```
void FTransformCurve::UpdateOrAddKey(const FTransform & NewKey,float CurrentTime)
```

AST · строки 289–301

```
291 Вызывает TranslationCurve.UpdateOrAddKey(NewKey.GetTranslation(), CurrentTime)
293 Объявляет — FVector RotationAsVector;
294 Объявляет — FRotator Rotator = NewKey.GetRotation().Rotator();
295 Записывает в RotationAsVector.X значение Rotator.Roll
296 Записывает в RotationAsVector.Y значение Rotator.Pitch
297 Записывает в RotationAsVector.Z значение Rotator.Yaw
299 Вызывает RotationCurve.UpdateOrAddKey(RotationAsVector, CurrentTime)
300 Вызывает ScaleCurve.UpdateOrAddKey(NewKey.GetScale3D(), CurrentTime)
```

<a id="sym-1313309"></a>

## FTransformCurve::GetKeys

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 303 · function

```
void FTransformCurve::GetKeys(TArray<float> & OutTimes,TArray<FTransform> & OutValues) const
```

AST · строки 303–353

```
305 Объявляет — const FVectorCurve* UsedCurve = nullptr;
306 Объявляет — int32 MaxNumKeys = 0;
308 Объявляет — int32 NumKeys = TranslationCurve.GetNumKeys();
309 Если (NumKeys > MaxNumKeys)
311   Записывает в UsedCurve значение &TranslationCurve
312   Записывает в MaxNumKeys значение NumKeys
315 Записывает в NumKeys значение RotationCurve.GetNumKeys()
316 Если (NumKeys > MaxNumKeys)
318   Записывает в UsedCurve значение &RotationCurve
319   Записывает в MaxNumKeys значение NumKeys
322 Записывает в NumKeys значение ScaleCurve.GetNumKeys()
323 Если (NumKeys > MaxNumKeys)
325   Записывает в UsedCurve значение &ScaleCurve
326   Записывает в MaxNumKeys значение NumKeys
329 Если (UsedCurve != nullptr)
331   Объявляет — int32 UsedChannelIndex = 0;
332   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
334     Если (UsedCurve->FloatCurves[ChannelIndex].GetNumKeys() == MaxNumKeys)
336       Записывает в UsedChannelIndex значение ChannelIndex
337       Выходит из ближайшего цикла или switch — break;
341   Вызывает OutTimes.Empty(MaxNumKeys)
342   Вызывает OutValues.Empty(MaxNumKeys)
343   Цикл — for (auto It = UsedCurve->FloatCurves[UsedChannelIndex].GetKeyHandleIterator(); It; ++It)
345     Объявляет — const FKeyHandle KeyHandle = *It;
346     Объявляет — const float KeyTime = UsedCurve->FloatCurves[UsedChannelIndex].GetKeyTime(KeyHandle);
347     Объявляет — const FTransform Value = Evaluate(KeyTime, 1.0f);
349     Вызывает OutTimes.Add(KeyTime)
350     Вызывает OutValues.Add(Value)
```

<a id="sym-1313310"></a>

## FTransformCurve::Resize

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 355 · function

```
void FTransformCurve::Resize(float NewLength,bool bInsert,float OldStartTime,float OldEndTime)
```

AST · строки 355–360

```
357 Вызывает TranslationCurve.Resize(NewLength, bInsert, OldStartTime, OldEndTime)
358 Вызывает RotationCurve.Resize(NewLength, bInsert, OldStartTime, OldEndTime)
359 Вызывает ScaleCurve.Resize(NewLength, bInsert, OldStartTime, OldEndTime)
```

<a id="sym-1313311"></a>

## FTransformCurve::GetVectorCurveByIndex

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 362 · function

```
const FVectorCurve * FTransformCurve::GetVectorCurveByIndex(int32 Index) const
```

AST · строки 362–380

```
364 Объявляет — const FVectorCurve* Curve = nullptr;
366 Если (Index == 0)
368   Записывает в Curve значение &TranslationCurve
370 Иначе
370   Если (Index == 1)
372     Записывает в Curve значение &RotationCurve
374   Иначе
374     Если (Index == 2)
376       Записывает в Curve значение &ScaleCurve
379 Возвращает Curve
```

<a id="sym-1313312"></a>

## FTransformCurve::GetVectorCurveByIndex

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 382 · function

```
FVectorCurve * FTransformCurve::GetVectorCurveByIndex(int32 Index)
```

AST · строки 382–400

```
384 Объявляет — FVectorCurve* Curve = nullptr;
386 Если (Index == 0)
388   Записывает в Curve значение &TranslationCurve
390 Иначе
390   Если (Index == 1)
392     Записывает в Curve значение &RotationCurve
394   Иначе
394     Если (Index == 2)
396       Записывает в Curve значение &ScaleCurve
399 Возвращает Curve
```

<a id="sym-1313313"></a>

## FCachedFloatCurve::IsValid

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 405 · function

```
bool FCachedFloatCurve::IsValid(const UAnimSequenceBase * InAnimSequence) const
```

AST · строки 405–408

```
407 Возвращает ((CurveName != NAME_None) && InAnimSequence->HasCurveData(CurveName))
```

<a id="sym-1313314"></a>

## FCachedFloatCurve::GetValueAtPosition

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 410 · function

```
float FCachedFloatCurve::GetValueAtPosition(const UAnimSequenceBase * InAnimSequence,const float & InPosition) const
```

AST · строки 410–413

```
412 Возвращает InAnimSequence->EvaluateCurveData(CurveName, FAnimExtractContext(static_cast<const double>(InPosition)))
```

<a id="sym-1313315"></a>

## FCachedFloatCurve::GetFloatCurve

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 415 · function

```
const FFloatCurve * FCachedFloatCurve::GetFloatCurve(const UAnimSequenceBase * InAnimSequence) const
```

AST · строки 415–423

```
417 Если (InAnimSequence)
419   Возвращает static_cast<const FFloatCurve*>(InAnimSequence->GetCurveData().GetCurveData(CurveName))
422 Возвращает nullptr
```

<a id="sym-1313316"></a>

## FRawCurveTracks::EvaluateCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 428 · function

```
void FRawCurveTracks::EvaluateCurveData(FBlendedCurve & Curves,float CurrentTime) const
```

AST · строки 428–444

```
430 Вызывает SCOPE_CYCLE_COUNTER(STAT_EvalRawCurveData)
432 Объявляет — auto GetNameFromIndex = [this](int32 InCurveIndex) { return FloatCurves[InCurveIndex].GetName(); };
437 Объявляет — auto GetValueFromIndex = [this, CurrentTime](int32 InCurveIndex) { return FloatCurves[InCurveIndex].Evaluate(CurrentTime); };
443 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(Curves, FloatCurves.Num(), GetNameFromIndex, GetValueFromIndex, Curves.GetFilter())
```

<a id="sym-1313317"></a>

## FRawCurveTracks::EvaluateCurveData::__anoncde57ce60102

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 433 · function

```
FRawCurveTracks::EvaluateCurveData::__anoncde57ce60102(int32 InCurveIndex)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this]
434 Возвращает FloatCurves[InCurveIndex].GetName()
```

<a id="sym-1313318"></a>

## FRawCurveTracks::EvaluateCurveData::__anoncde57ce60202

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 438 · function

```
FRawCurveTracks::EvaluateCurveData::__anoncde57ce60202(int32 InCurveIndex)
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — [this, CurrentTime]
439 Возвращает FloatCurves[InCurveIndex].Evaluate(CurrentTime)
```

<a id="sym-1313319"></a>

## FRawCurveTracks::EvaluateTransformCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 451 · function

```
void FRawCurveTracks::EvaluateTransformCurveData(USkeleton * Skeleton,TMap<FName,FTransform> & OutCurves,float CurrentTime,float BlendWeight) const
```

AST · строки 451–472

```
453 Вызывает check (Skeleton)
455 Цикл — for(auto CurveIter = TransformCurves.CreateConstIterator(); CurveIter; ++CurveIter)
457   Объявляет — const FTransformCurve& Curve = *CurveIter;
460   Если (Curve.GetCurveTypeFlag(AACF_Disabled))
462     Переходит к следующей итерации — continue;
466   Объявляет — FName CurveName = Curve.GetName();
469   Объявляет — FTransform & Value = OutCurves.FindOrAdd(CurveName);
470   Записывает в Value значение Curve.Evaluate(CurrentTime, BlendWeight)
```

<a id="sym-1313320"></a>

## FRawCurveTracks::GetCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 475 · function

```
const FAnimCurveBase * FRawCurveTracks::GetCurveData(FName Name,ERawCurveTrackTypes SupportedCurveType) const
```

AST · строки 475–489

```
477 Выбор ветви — switch (SupportedCurveType)
479   Ветка препроцессора — #if WITH_EDITOR
480     Ветка ERawCurveTrackTypes::RCT_Vector
481       Возвращает GetCurveDataImpl<FVectorCurve>(VectorCurves, Name)
482     Ветка ERawCurveTrackTypes::RCT_Transform
483       Возвращает GetCurveDataImpl<FTransformCurve>(TransformCurves, Name)
485   Ветка ERawCurveTrackTypes::RCT_Float
486   Ветка default
487     Возвращает GetCurveDataImpl<FFloatCurve>(FloatCurves, Name)
```

<a id="sym-1313321"></a>

## FRawCurveTracks::GetCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 491 · function

```
FAnimCurveBase * FRawCurveTracks::GetCurveData(FName Name,ERawCurveTrackTypes SupportedCurveType)
```

AST · строки 491–505

```
493 Выбор ветви — switch (SupportedCurveType)
495   Ветка препроцессора — #if WITH_EDITOR
496     Ветка ERawCurveTrackTypes::RCT_Vector
497       Возвращает GetCurveDataImpl<FVectorCurve>(VectorCurves, Name)
498     Ветка ERawCurveTrackTypes::RCT_Transform
499       Возвращает GetCurveDataImpl<FTransformCurve>(TransformCurves, Name)
501   Ветка ERawCurveTrackTypes::RCT_Float
502   Ветка default
503     Возвращает GetCurveDataImpl<FFloatCurve>(FloatCurves, Name)
```

<a id="sym-1313322"></a>

## FRawCurveTracks::DeleteCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 507 · function

```
bool FRawCurveTracks::DeleteCurveData(const FName & CurveToDelete,ERawCurveTrackTypes SupportedCurveType)
```

AST · строки 507–521

```
509 Выбор ветви — switch(SupportedCurveType)
511   Ветка препроцессора — #if WITH_EDITOR
512     Ветка ERawCurveTrackTypes::RCT_Vector
513       Возвращает DeleteCurveDataImpl<FVectorCurve>(VectorCurves, CurveToDelete)
514     Ветка ERawCurveTrackTypes::RCT_Transform
515       Возвращает DeleteCurveDataImpl<FTransformCurve>(TransformCurves, CurveToDelete)
517   Ветка ERawCurveTrackTypes::RCT_Float
518   Ветка default
519     Возвращает DeleteCurveDataImpl<FFloatCurve>(FloatCurves, CurveToDelete)
```

<a id="sym-1313323"></a>

## FRawCurveTracks::DeleteAllCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 523 · function

```
void FRawCurveTracks::DeleteAllCurveData(ERawCurveTrackTypes SupportedCurveType)
```

AST · строки 523–540

```
525 Выбор ветви — switch(SupportedCurveType)
527   Ветка препроцессора — #if WITH_EDITOR
528     Ветка ERawCurveTrackTypes::RCT_Vector
529       Вызывает VectorCurves.Empty()
530       Выходит из ближайшего цикла или switch — break;
531     Ветка ERawCurveTrackTypes::RCT_Transform
532       Вызывает TransformCurves.Empty()
533       Выходит из ближайшего цикла или switch — break;
535   Ветка ERawCurveTrackTypes::RCT_Float
536   Ветка default
537     Вызывает FloatCurves.Empty()
538     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1313324"></a>

## FRawCurveTracks::AddFloatCurveKey

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 543 · function

```
void FRawCurveTracks::AddFloatCurveKey(const FName & NewCurve,int32 CurveFlags,float Time,float Value)
```

AST · строки 543–558

```
545 Объявляет — FFloatCurve* FloatCurve = GetCurveDataImpl<FFloatCurve>(FloatCurves, NewCurve);
546 Если (FloatCurve == nullptr)
548   Вызывает AddCurveData(NewCurve, CurveFlags, ERawCurveTrackTypes::RCT_Float)
549   Записывает в FloatCurve значение GetCurveDataImpl<FFloatCurve>(FloatCurves, NewCurve)
552 Если (FloatCurve->GetCurveTypeFlags() != CurveFlags)
554   Вызывает FloatCurve->SetCurveTypeFlags(FloatCurve->GetCurveTypeFlags() | CurveFlags)
557 Вызывает FloatCurve->UpdateOrAddKey(Value, Time)
```

<a id="sym-1313325"></a>

## FRawCurveTracks::RemoveRedundantKeys

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 560 · function

```
void FRawCurveTracks::RemoveRedundantKeys(float Tolerance,FFrameRate SampleRate)
```

AST · строки 560–567

```
562 Цикл — for (auto CurveIter = FloatCurves.CreateIterator(); CurveIter; ++CurveIter)
564   Объявляет — FFloatCurve& Curve = *CurveIter;
565   Вызывает Curve.FloatCurve.RemoveRedundantKeys(Tolerance, SampleRate)
```

<a id="sym-1313326"></a>

## FRawCurveTracks::AddCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 570 · function

```
bool FRawCurveTracks::AddCurveData(const FName & NewCurve,int32 CurveFlags,ERawCurveTrackTypes SupportedCurveType)
```

AST · строки 570–584

```
572 Выбор ветви — switch(SupportedCurveType)
574   Ветка препроцессора — #if WITH_EDITOR
575     Ветка ERawCurveTrackTypes::RCT_Vector
576       Возвращает AddCurveDataImpl<FVectorCurve>(VectorCurves, NewCurve, CurveFlags)
577     Ветка ERawCurveTrackTypes::RCT_Transform
578       Возвращает AddCurveDataImpl<FTransformCurve>(TransformCurves, NewCurve, CurveFlags)
580   Ветка ERawCurveTrackTypes::RCT_Float
581   Ветка default
582     Возвращает AddCurveDataImpl<FFloatCurve>(FloatCurves, NewCurve, CurveFlags)
```

<a id="sym-1313327"></a>

## FRawCurveTracks::Resize

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 586 · function

```
void FRawCurveTracks::Resize(float TotalLength,bool bInsert,float OldStartTime,float OldEndTime)
```

AST · строки 586–604

```
588 Перебор — for (auto& Curve: FloatCurves)
590   Вызывает Curve.Resize(TotalLength, bInsert, OldStartTime, OldEndTime)
593 Ветка препроцессора — #if WITH_EDITORONLY_DATA
594   Перебор — for(auto& Curve: VectorCurves)
596     Вызывает Curve.Resize(TotalLength, bInsert, OldStartTime, OldEndTime)
599   Перебор — for(auto& Curve: TransformCurves)
601     Вызывает Curve.Resize(TotalLength, bInsert, OldStartTime, OldEndTime)
```

<a id="sym-1313328"></a>

## FRawCurveTracks::PostSerializeFixup

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 606 · function

```
void FRawCurveTracks::PostSerializeFixup(FArchive & Ar)
```

AST · строки 606–625

```
609 Перебор — for(FFloatCurve& Curve : FloatCurves)
611   Вызывает Curve.PostSerializeFixup(Ar)
613 Ветка препроцессора — #if WITH_EDITORONLY_DATA
614   Если ( !Ar.IsCooking() )
616     Если ( Ar.UEVer() >= VER_UE4_ANIMATION_ADD_TRACKCURVES )
618       Перебор — for( FTransformCurve& Curve : TransformCurves )
620         Вызывает Curve.PostSerializeFixup( Ar )
```

<a id="sym-1313329"></a>

## FRawCurveTracks::DuplicateCurveData

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 627 · function

```
bool FRawCurveTracks::DuplicateCurveData(const FName & CurveToCopy,const FName & NewCurve,ERawCurveTrackTypes SupportedCurveType)
```

AST · строки 627–641

```
629 Выбор ветви — switch(SupportedCurveType)
631   Ветка препроцессора — #if WITH_EDITOR
632     Ветка ERawCurveTrackTypes::RCT_Vector
633       Возвращает DuplicateCurveDataImpl<FVectorCurve>(VectorCurves, CurveToCopy, NewCurve)
634     Ветка ERawCurveTrackTypes::RCT_Transform
635       Возвращает DuplicateCurveDataImpl<FTransformCurve>(TransformCurves, CurveToCopy, NewCurve)
637   Ветка ERawCurveTrackTypes::RCT_Float
638   Ветка default
639     Возвращает DuplicateCurveDataImpl<FFloatCurve>(FloatCurves, CurveToCopy, NewCurve)
```

<a id="sym-1313330"></a>

## FRawCurveTracks::GetCurveDataImpl

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 654 · function

```
DataType * FRawCurveTracks::GetCurveDataImpl(TArray<DataType> & Curves,FName Name)
```

AST · строки 654–665

```
656 Перебор — for (DataType& Curve : Curves)
658   Если (Curve.GetName() == Name)
660     Возвращает &Curve
664 Возвращает nullptr
```

<a id="sym-1313331"></a>

## FRawCurveTracks::GetCurveDataImpl

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 668 · function

```
const DataType * FRawCurveTracks::GetCurveDataImpl(const TArray<DataType> & Curves,FName Name) const
```

AST · строки 668–679

```
670 Перебор — for (const DataType& Curve : Curves)
672   Если (Curve.GetName() == Name)
674     Возвращает &Curve
678 Возвращает nullptr
```

<a id="sym-1313332"></a>

## FRawCurveTracks::DeleteCurveDataImpl

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 682 · function

```
bool FRawCurveTracks::DeleteCurveDataImpl(TArray<DataType> & Curves,const FName & CurveToDelete)
```

AST · строки 682–694

```
684 Цикл — for(int32 Idx = 0; Idx < Curves.Num(); ++Idx)
686   Если (Curves[Idx].GetName() == CurveToDelete)
688     Вызывает Curves.RemoveAt(Idx)
689     Возвращает true
693 Возвращает false
```

<a id="sym-1313333"></a>

## FRawCurveTracks::AddCurveDataImpl

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 697 · function

```
bool FRawCurveTracks::AddCurveDataImpl(TArray<DataType> & Curves,const FName & NewCurve,int32 CurveFlags)
```

AST · строки 697–705

```
699 Если (GetCurveDataImpl<DataType>(Curves, NewCurve) == NULL)
701   Вызывает Curves.Add(DataType(NewCurve, CurveFlags))
702   Возвращает true
704 Возвращает false
```

<a id="sym-1313334"></a>

## FRawCurveTracks::DuplicateCurveDataImpl

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 708 · function

```
bool FRawCurveTracks::DuplicateCurveDataImpl(TArray<DataType> & Curves,const FName & CurveToCopy,const FName & NewCurve)
```

AST · строки 708–720

```
710 Объявляет — DataType* ExistingCurve = GetCurveDataImpl<DataType>(Curves, CurveToCopy);
711 Если (ExistingCurve && GetCurveDataImpl<DataType>(Curves, NewCurve) == NULL)
714   Вызывает Curves.Add(DataType(NewCurve, ExistingCurve->GetCurveTypeFlags()))
715   Вызывает Curves.Last().CopyCurve(*ExistingCurve)
717   Возвращает true
719 Возвращает false
```

<a id="sym-1313335"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 722 · function

```
FArchive & operator <<(FArchive & Ar,FRawCurveTracks & D)
```

Границы Ctags · строки 722–728

```
724 Объявляет — UScriptStruct* StaticStruct = FRawCurveTracks::StaticStruct();
725 Вызывает StaticStruct->SerializeTaggedProperties(Ar, (uint8*)&D, StaticStruct, nullptr)
727 Возвращает Ar
```

<a id="sym-1313336"></a>

## FBlendedCurve::InitFrom

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 730 · function

```
void FBlendedCurve::InitFrom(const FBoneContainer & InBoneContainer)
```

AST · строки 730–733

```
732 Вызывает TBaseBlendedCurve<FAnimStackAllocator>::SetFilter(&InBoneContainer.GetCurveFilter())
```

<a id="sym-1313337"></a>

## FBlendedHeapCurve::InitFrom

Source/Runtime/Engine/Private/Animation/AnimCurveTypes.cpp, строка 735 · function

```
void FBlendedHeapCurve::InitFrom(const FBoneContainer & InBoneContainer)
```

AST · строки 735–738

```
737 Вызывает TBaseBlendedCurve<FDefaultAllocator>::SetFilter(&InBoneContainer.GetCurveFilter())
```

<a id="sym-1313338"></a>

## IAnimationDataController::ReportMessage

Source/Runtime/Engine/Private/Animation/AnimData/IAnimationDataController.cpp, строка 8 · function

```
void IAnimationDataController::ReportMessage(const UObject * ErrorObject,const FText & InMessage,ELogVerbosity::Type LogVerbosity)
```

AST · строки 8–22

```
10 Ветка препроцессора — #if WITH_EDITOR
11   Объявляет — FString Message = InMessage.ToString();
12   Если (ErrorObject != nullptr)
14     Если (const UPackage* Package = Cast<UPackage>(ErrorObject->GetOutermost()))
16       Записывает в Message значение FString::Printf(TEXT("%s : %s"), *Package->GetPathName(), *Message)
20   Вызывает FScriptExceptionHandler::Get().HandleException(LogVerbosity, *Message, *FString())
```

<a id="sym-1313339"></a>

## UE::Anim::DataModel::IAnimationDataModels::FindClassForAnimationAsset

Source/Runtime/Engine/Private/Animation/AnimData/IAnimationDataModel.cpp, строка 11 · function

```
UClass * UE::Anim::DataModel::IAnimationDataModels::FindClassForAnimationAsset(UAnimSequenceBase * AnimSequenceBase)
```

AST · строки 11–28

```
13 Объявляет — TArray<IAnimationDataModels*> DataModels = IModularFeatures::Get().GetModularFeatureImplementations<IAnimationDataModels>(IAnimationDataModels::GetModularFeatureName());
14 Объявляет — UClass* TargetClass = UAnimDataModel::StaticClass();
16 Перебор — for (const IAnimationDataModels* Model : DataModels)
18   Если (Model)
20     Если (UClass* SubClass = Model->GetModelClass(AnimSequenceBase))
22       Записывает в TargetClass значение SubClass
27 Возвращает TargetClass
```

<a id="sym-1313340"></a>

## UAnimDataModel::PostLoad

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 28 · function

```
void UAnimDataModel::PostLoad()
```

AST с фрагментами · строки 28–104

```
30 Вызывает UObject::PostLoad()
32 Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::ForceUpdateAnimationAssetCurveTangents)
35   Вызывает GetNotifier().Notify(EAnimDataModelNotifyType::BracketOpened)
36   Перебор — for (FFloatCurve& FloatCurve : CurveData.FloatCurves)
38     Вызывает FloatCurve.FloatCurve.AutoSetTangents()
39     Объявляет — FCurvePayload Payload;
40     Записывает в Payload.Identifier значение FAnimationCurveIdentifier(FloatCurve.GetName(), ERawCurveTrackTypes::RCT_Float)
41     Вызывает GetNotifier().Notify(EAnimDataModelNotifyType::CurveChanged, Payload)
43   Вызывает GetNotifier().Notify(EAnimDataModelNotifyType::BracketClosed)
46 Объявляет — const bool bHasBoneTracks = BoneAnimationTracks.Num() > 0;
48 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SingleFrameAndKeyAnimModel)
50   Если (bHasBoneTracks)
53     Объявляет — const int32 ActualNumKeys = BoneAnimationTracks[0].InternalTrackData.PosKeys.Num();
54     Если (ActualNumKeys == 1 && NumberOfKeys == 2)
56       Объявляет — auto AddKey = [this](auto& Keys) { const auto KeyZero = Keys[0]; Keys.Add(KeyZero); ensure(Keys.Num() == NumberOfKeys); };
63       Перебор — for (FBoneAnimationTrack& BoneTrack : BoneAnimationTracks)
65         Вызывает AddKey(BoneTrack.InternalTrackData.PosKeys)
66         Вызывает AddKey(BoneTrack.InternalTrackData.RotKeys)
67         Вызывает AddKey(BoneTrack.InternalTrackData.ScaleKeys)
70       Вызывает GetNotifier().Notify(EAnimDataModelNotifyType::TrackChanged)
75 Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::ReintroduceAnimationDataModelInterface)
77   Объявляет — const double NumFramesAsSeconds = FrameRate.AsSeconds(NumberOfFrames);
78   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const float CachedPlayLength = PlayLength;
80   Если (static_cast<float>(NumFramesAsSeconds) != PlayLength)
82     Если (bHasBoneTracks)
85       Объявляет — const int32 ActualNumKeys = bHasBoneTracks ? FMath::Min(BoneAnimationTracks[0].InternalTrackData.PosKeys.Num(), NumberOfKeys) : NumberOfKeys;
86       Если (ActualNumKeys != NumberOfKeys)
88         Записывает в PlayLength значение FrameRate.AsSeconds(ActualNumKeys - 1)
89         Записывает в NumberOfFrames значение ActualNumKeys - 1
90         Записывает в NumberOfKeys значение ActualNumKeys
92         Вызывает IAnimationDataController::ReportObjectWarningf(this, LOCTEXT("AnimDataModelPlayLengthAlteredToBones", "Playable length {0} has been updated according to number of frames {1} and frame-rate {2}, new length: {3}"), FText::AsNumber(CachedPlayLength), FText::AsNumber(GetNumberOfFrames()), FrameRate.ToPrettyText(), FText::AsNumber(PlayLength))
95     Иначе
98       Записывает в PlayLength значение FrameRate.AsSeconds(NumberOfFrames)
100     Вызывает GetNotifier().Notify(EAnimDataModelNotifyType::Populated)
102   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313341"></a>

## UAnimDataModel::PostLoad::__anon0bf4dfd70102

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 57 · function

```
UAnimDataModel::PostLoad::__anon0bf4dfd70102(auto& Keys)
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [this]
58 Объявляет — const auto KeyZero = Keys[0];
59 Вызывает Keys.Add(KeyZero)
60 Вызывает ensure(Keys.Num() == NumberOfKeys)
```

<a id="sym-1313342"></a>

## UAnimDataModel::PostDuplicate

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 106 · function

```
void UAnimDataModel::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 106–111

```
108 Вызывает UObject::PostDuplicate(bDuplicateForPIE)
110 Вызывает GetNotifier().Notify(EAnimDataModelNotifyType::Populated)
```

<a id="sym-1313343"></a>

## UAnimDataModel::GetBoneAnimationTracks

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 113 · function

```
const TArray<FBoneAnimationTrack> & UAnimDataModel::GetBoneAnimationTracks() const
```

Границы Ctags · строки 113–116

```
115 Возвращает BoneAnimationTracks
```

<a id="sym-1313344"></a>

## UAnimDataModel::GetBoneTrackByIndex

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 118 · function

```
const FBoneAnimationTrack & UAnimDataModel::GetBoneTrackByIndex(int32 TrackIndex) const
```

Границы Ctags · строки 118–122

```
120 Вызывает checkf(BoneAnimationTracks.IsValidIndex(TrackIndex), TEXT("Unable to find animation track by index"))
121 Возвращает BoneAnimationTracks[TrackIndex]
```

<a id="sym-1313345"></a>

## UAnimDataModel::GetBoneTrackByName

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 124 · function

```
const FBoneAnimationTrack & UAnimDataModel::GetBoneTrackByName(FName TrackName) const
```

Границы Ctags · строки 124–134

```
126 Объявляет — const FBoneAnimationTrack* TrackPtr = BoneAnimationTracks.FindByPredicate([TrackName](const FBoneAnimationTrack& Track) { return Track.Name == TrackName; });
131 Вызывает checkf(TrackPtr != nullptr, TEXT("Unable to find animation track by name"))
133 Возвращает *TrackPtr
```

<a id="sym-1313346"></a>

## UAnimDataModel::GetBoneTrackByName::__anon0bf4dfd70202

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 127 · function

```
UAnimDataModel::GetBoneTrackByName::__anon0bf4dfd70202(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [TrackName]
128 Возвращает Track.Name == TrackName
```

<a id="sym-1313347"></a>

## UAnimDataModel::GetBoneTrackIndex

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 136 · function

```
int32 UAnimDataModel::GetBoneTrackIndex(const FBoneAnimationTrack & Track) const
```

AST · строки 136–142

```
138 Возвращает BoneAnimationTracks.IndexOfByPredicate([&Track](const FBoneAnimationTrack& SearchTrack) { return SearchTrack.Name == Track.Name; })
```

<a id="sym-1313348"></a>

## UAnimDataModel::GetBoneTrackIndex::__anon0bf4dfd70302

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 139 · function

```
UAnimDataModel::GetBoneTrackIndex::__anon0bf4dfd70302(const FBoneAnimationTrack& SearchTrack)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [&Track]
140 Возвращает SearchTrack.Name == Track.Name
```

<a id="sym-1313349"></a>

## UAnimDataModel::GetBoneTrackIndexByName

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 144 · function

```
int32 UAnimDataModel::GetBoneTrackIndexByName(FName TrackName) const
```

AST · строки 144–150

```
146 Возвращает BoneAnimationTracks.IndexOfByPredicate([TrackName](const FBoneAnimationTrack& SearchTrack) { return SearchTrack.Name == TrackName; })
```

<a id="sym-1313350"></a>

## UAnimDataModel::GetBoneTrackIndexByName::__anon0bf4dfd70402

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 147 · function

```
UAnimDataModel::GetBoneTrackIndexByName::__anon0bf4dfd70402(const FBoneAnimationTrack& SearchTrack)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [TrackName]
148 Возвращает SearchTrack.Name == TrackName
```

<a id="sym-1313351"></a>

## UAnimDataModel::GetPlayLength

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 152 · function

```
double UAnimDataModel::GetPlayLength() const
```

Возвращает результат FrameRate.AsSeconds с аргументами NumberOfFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FrameRate.AsSeconds(NumberOfFrames)
```

<a id="sym-1313352"></a>

## UAnimDataModel::GetNumberOfFrames

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 157 · function

```
int32 UAnimDataModel::GetNumberOfFrames() const
```

AST · строки 157–160

```
159 Возвращает NumberOfFrames
```

<a id="sym-1313353"></a>

## UAnimDataModel::GetNumberOfKeys

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 162 · function

```
int32 UAnimDataModel::GetNumberOfKeys() const
```

AST · строки 162–165

```
164 Возвращает NumberOfKeys
```

<a id="sym-1313354"></a>

## UAnimDataModel::GetFrameRate

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 167 · function

```
FFrameRate UAnimDataModel::GetFrameRate() const
```

AST · строки 167–170

```
169 Возвращает FrameRate
```

<a id="sym-1313355"></a>

## UAnimDataModel::IsValidBoneTrackIndex

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 172 · function

```
bool UAnimDataModel::IsValidBoneTrackIndex(int32 TrackIndex) const
```

Возвращает результат BoneAnimationTracks.IsValidIndex с аргументами TrackIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает BoneAnimationTracks.IsValidIndex(TrackIndex)
```

<a id="sym-1313356"></a>

## UAnimDataModel::GetNumBoneTracks

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 177 · function

```
int32 UAnimDataModel::GetNumBoneTracks() const
```

Возвращает результат BoneAnimationTracks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает BoneAnimationTracks.Num()
```

<a id="sym-1313357"></a>

## UAnimDataModel::GetAnimationSequence

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 182 · function

```
UAnimSequence * UAnimDataModel::GetAnimationSequence() const
```

AST · строки 182–186

```
184 Объявляет — UObject* AnimObject = static_cast<UObject*>(FindObjectWithOuter(GetOuter(), UAnimSequence::StaticClass()));
185 Возвращает CastChecked<UAnimSequence>(AnimObject ? AnimObject : GetOuter())
```

<a id="sym-1313358"></a>

## UAnimDataModel::GetBoneTrackNames

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 188 · function

```
void UAnimDataModel::GetBoneTrackNames(TArray<FName> & OutNames) const
```

AST · строки 188–194

```
190 Вызывает Algo::Transform(BoneAnimationTracks, OutNames, [](const FBoneAnimationTrack& Track) { return Track.Name; })
```

<a id="sym-1313359"></a>

## UAnimDataModel::GetBoneTrackNames::__anon0bf4dfd70502

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 191 · function

```
UAnimDataModel::GetBoneTrackNames::__anon0bf4dfd70502(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — []
192 Возвращает Track.Name
```

<a id="sym-1313360"></a>

## UAnimDataModel::GetBoneTrackTransform

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 196 · function

```
FTransform UAnimDataModel::GetBoneTrackTransform(FName TrackName,const FFrameNumber & FrameNumber) const
```

AST · строки 196–218

```
198 Объявляет — const FBoneAnimationTrack* Track = GetBoneAnimationTracks().FindByPredicate([TrackName](const FBoneAnimationTrack& Track) { return Track.Name == TrackName; });
203 Если (Track)
205   Объявляет — const int32 KeyIndex = FrameNumber.Value;
206   Если (Track->InternalTrackData.PosKeys.IsValidIndex(KeyIndex) && Track->InternalTrackData.RotKeys.IsValidIndex(KeyIndex) && Track->InternalTrackData.ScaleKeys.IsValidIndex(KeyIndex))
210     Возвращает FTransform(FQuat(Track->InternalTrackData.RotKeys[KeyIndex]), FVector(Track->InternalTrackData.PosKeys[KeyIndex]), FVector(Track->InternalTrackData.ScaleKeys[KeyIndex]) )
217 Возвращает FTransform::Identity
```

<a id="sym-1313361"></a>

## UAnimDataModel::GetBoneTrackTransform::__anon0bf4dfd70602

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 199 · function

```
UAnimDataModel::GetBoneTrackTransform::__anon0bf4dfd70602(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [TrackName]
200 Возвращает Track.Name == TrackName
```

<a id="sym-1313362"></a>

## UAnimDataModel::GetBoneTrackTransforms

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 220 · function

```
void UAnimDataModel::GetBoneTrackTransforms(FName TrackName,const TArray<FFrameNumber> & FrameNumbers,TArray<FTransform> & OutTransforms) const
```

AST · строки 220–236

```
222 Объявляет — const FBoneAnimationTrack* Track = GetBoneAnimationTracks().FindByPredicate([TrackName](const FBoneAnimationTrack& Track) { return Track.Name == TrackName; });
227 Вызывает OutTransforms.SetNum(FrameNumbers.Num())
229 Если (Track)
231   Цикл — for (int32 EntryIndex = 0; EntryIndex < FrameNumbers.Num(); ++EntryIndex)
233     Записывает в OutTransforms[EntryIndex] значение GetBoneTrackTransform(TrackName, FrameNumbers[EntryIndex])
```

<a id="sym-1313363"></a>

## UAnimDataModel::GetBoneTrackTransforms::__anon0bf4dfd70702

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 223 · function

```
UAnimDataModel::GetBoneTrackTransforms::__anon0bf4dfd70702(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [TrackName]
224 Возвращает Track.Name == TrackName
```

<a id="sym-1313364"></a>

## UAnimDataModel::GetBoneTrackTransforms

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 238 · function

```
void UAnimDataModel::GetBoneTrackTransforms(FName TrackName,TArray<FTransform> & OutTransforms) const
```

AST · строки 238–254

```
240 Объявляет — const FBoneAnimationTrack* Track = GetBoneAnimationTracks().FindByPredicate([TrackName](const FBoneAnimationTrack& Track) { return Track.Name == TrackName; });
245 Вызывает OutTransforms.SetNum(NumberOfKeys)
247 Если (Track)
249   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumberOfKeys; ++KeyIndex)
251     Записывает в OutTransforms[KeyIndex] значение GetBoneTrackTransform(TrackName, FFrameNumber(KeyIndex))
```

<a id="sym-1313365"></a>

## UAnimDataModel::GetBoneTrackTransforms::__anon0bf4dfd70802

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 241 · function

```
UAnimDataModel::GetBoneTrackTransforms::__anon0bf4dfd70802(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [TrackName]
242 Возвращает Track.Name == TrackName
```

<a id="sym-1313366"></a>

## UAnimDataModel::GetBoneTracksTransform

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 256 · function

```
void UAnimDataModel::GetBoneTracksTransform(const TArray<FName> & TrackNames,const FFrameNumber & FrameNumber,TArray<FTransform> & OutTransforms) const
```

AST · строки 256–263

```
258 Вызывает OutTransforms.SetNum(TrackNames.Num())
259 Цикл — for (int32 EntryIndex = 0; EntryIndex < TrackNames.Num(); ++EntryIndex)
261   Записывает в OutTransforms[EntryIndex] значение GetBoneTrackTransform(TrackNames[EntryIndex], FrameNumber)
```

<a id="sym-1313367"></a>

## UAnimDataModel::EvaluateBoneTrackTransform

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 265 · function

```
FTransform UAnimDataModel::EvaluateBoneTrackTransform(FName TrackName,const FFrameTime & FrameTime,const EAnimInterpolationType & Interpolation) const
```

AST · строки 265–284

```
267 Объявляет — const float Alpha = Interpolation == EAnimInterpolationType::Step ? FMath::RoundToFloat(FrameTime.GetSubFrame()) : FrameTime.GetSubFrame();
269 Если (FMath::IsNearlyEqual(Alpha, 1.0f))
271   Возвращает GetBoneTrackTransform(TrackName, FrameTime.CeilToFrame())
273 Иначе
273   Если (FMath::IsNearlyZero(Alpha))
275     Возвращает GetBoneTrackTransform(TrackName, FrameTime.FloorToFrame())
278 Объявляет — const FTransform From = GetBoneTrackTransform(TrackName, FrameTime.FloorToFrame());
279 Объявляет — const FTransform To = GetBoneTrackTransform(TrackName, FrameTime.CeilToFrame());
281 Объявляет — FTransform Blend;
282 Вызывает Blend.Blend(From, To, Alpha)
283 Возвращает Blend
```

<a id="sym-1313368"></a>

## UAnimDataModel::IsValidBoneTrackName

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 286 · function

```
bool UAnimDataModel::IsValidBoneTrackName(const FName & TrackName) const
```

AST · строки 286–292

```
288 Возвращает BoneAnimationTracks.ContainsByPredicate([&TrackName](const FBoneAnimationTrack& SearchTrack) { return SearchTrack.Name == TrackName; })
```

<a id="sym-1313369"></a>

## UAnimDataModel::IsValidBoneTrackName::__anon0bf4dfd70902

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 289 · function

```
UAnimDataModel::IsValidBoneTrackName::__anon0bf4dfd70902(const FBoneAnimationTrack& SearchTrack)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [&TrackName]
290 Возвращает SearchTrack.Name == TrackName
```

<a id="sym-1313370"></a>

## UAnimDataModel::GetCurveData

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 294 · function

```
const FAnimationCurveData & UAnimDataModel::GetCurveData() const
```

Границы Ctags · строки 294–297

```
296 Возвращает CurveData
```

<a id="sym-1313371"></a>

## UAnimDataModel::IterateBoneKeys

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 299 · function

```
void UAnimDataModel::IterateBoneKeys(const FName & BoneName,TFunction<bool (const FVector3f & Pos,const FQuat4f &,const FVector3f,const FFrameNumber &)> IterationFunction) const
```

AST · строки 299–311

```
301 Если (const FBoneAnimationTrack* Track = BoneAnimationTracks.FindByPredicate([BoneName](const FBoneAnimationTrack& SearchTrack) { return SearchTrack.Name == BoneName; }))
303   Цикл — for (int32 KeyIndex = 0; KeyIndex < GetNumberOfKeys(); ++KeyIndex)
305     Если (!IterationFunction(Track->InternalTrackData.PosKeys[KeyIndex], Track->InternalTrackData.RotKeys[KeyIndex], Track->InternalTrackData.ScaleKeys[KeyIndex], KeyIndex))
307       Завершает вызов без значения
```

<a id="sym-1313372"></a>

## UAnimDataModel::IterateBoneKeys::__anon0bf4dfd70a02

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 301 · function

```
UAnimDataModel::IterateBoneKeys::__anon0bf4dfd70a02(const FBoneAnimationTrack& SearchTrack)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [BoneName]
301 Возвращает SearchTrack.Name == BoneName
```

<a id="sym-1313373"></a>

## UAnimDataModel::GetNotifier

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 313 · function

```
IAnimationDataModel::FModelNotifier & UAnimDataModel::GetNotifier()
```

Границы Ctags · строки 313–321

```
315 Если (!Notifier)
317   Вызывает Notifier.Reset(new IAnimationDataModel::FModelNotifier(this))
320 Возвращает *Notifier.Get()
```

<a id="sym-1313374"></a>

## UAnimDataModel::GetNumberOfTransformCurves

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 323 · function

```
int32 UAnimDataModel::GetNumberOfTransformCurves() const
```

Возвращает результат CurveData.TransformCurves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает CurveData.TransformCurves.Num()
```

<a id="sym-1313375"></a>

## UAnimDataModel::GetNumberOfFloatCurves

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 328 · function

```
int32 UAnimDataModel::GetNumberOfFloatCurves() const
```

Возвращает результат CurveData.FloatCurves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает CurveData.FloatCurves.Num()
```

<a id="sym-1313376"></a>

## UAnimDataModel::GetFloatCurves

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 333 · function

```
const TArray<FFloatCurve> & UAnimDataModel::GetFloatCurves() const
```

Границы Ctags · строки 333–336

```
335 Возвращает CurveData.FloatCurves
```

<a id="sym-1313377"></a>

## UAnimDataModel::GetTransformCurves

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 338 · function

```
const TArray<struct FTransformCurve> & UAnimDataModel::GetTransformCurves() const
```

Границы Ctags · строки 338–341

```
340 Возвращает CurveData.TransformCurves
```

<a id="sym-1313378"></a>

## UAnimDataModel::FindFloatCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 343 · function

```
const FFloatCurve * UAnimDataModel::FindFloatCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

AST · строки 343–355

```
345 Вызывает ensure(CurveIdentifier.CurveType == ERawCurveTrackTypes::RCT_Float)
346 Перебор — for (const FFloatCurve& FloatCurve : CurveData.FloatCurves)
348   Если (FloatCurve.GetName() == CurveIdentifier.CurveName)
350     Возвращает &FloatCurve
354 Возвращает nullptr
```

<a id="sym-1313379"></a>

## UAnimDataModel::FindTransformCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 357 · function

```
const FTransformCurve * UAnimDataModel::FindTransformCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

AST · строки 357–369

```
359 Вызывает ensure(CurveIdentifier.CurveType == ERawCurveTrackTypes::RCT_Transform)
360 Перебор — for (const FTransformCurve& TransformCurve : CurveData.TransformCurves)
362   Если (TransformCurve.GetName() == CurveIdentifier.CurveName)
364     Возвращает &TransformCurve
368 Возвращает nullptr
```

<a id="sym-1313380"></a>

## UAnimDataModel::FindRichCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 371 · function

```
const FRichCurve * UAnimDataModel::FindRichCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

AST · строки 371–405

```
373 Объявляет — const FRichCurve* RichCurve = nullptr;
375 Если (CurveIdentifier.IsValid())
377   Если (CurveIdentifier.CurveType == ERawCurveTrackTypes::RCT_Float)
379     Объявляет — const FFloatCurve* Curve = FindFloatCurve(CurveIdentifier);
380     Если (Curve)
382       Записывает в RichCurve значение &Curve->FloatCurve
385   Иначе
385     Если (CurveIdentifier.CurveType == ERawCurveTrackTypes::RCT_Transform)
387       Если (CurveIdentifier.Channel != ETransformCurveChannel::Invalid && CurveIdentifier.Axis != EVectorCurveChannel::Invalid)
390         Объявляет — const FTransformCurve* TransformCurve = FindTransformCurve(CurveIdentifier);
391         Если (TransformCurve)
393           Объявляет — const FVectorCurve* VectorCurve = TransformCurve->GetVectorCurveByIndex((int32)CurveIdentifier.Channel);
394           Если (VectorCurve)
396             Записывает в RichCurve значение &VectorCurve->FloatCurves[(int32)CurveIdentifier.Axis]
404 Возвращает RichCurve
```

<a id="sym-1313381"></a>

## UAnimDataModel::GetCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 407 · function

```
const FAnimCurveBase & UAnimDataModel::GetCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Границы Ctags · строки 407–412

```
409 Объявляет — const FAnimCurveBase* CurvePtr = FindCurve(CurveIdentifier);
410 Вызывает checkf(CurvePtr, TEXT("Tried to retrieve non-existing curve"))
411 Возвращает *CurvePtr
```

<a id="sym-1313382"></a>

## UAnimDataModel::GetFloatCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 414 · function

```
const FFloatCurve & UAnimDataModel::GetFloatCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Границы Ctags · строки 414–419

```
416 Объявляет — const FFloatCurve* CurvePtr = FindFloatCurve(CurveIdentifier);
417 Вызывает checkf(CurvePtr, TEXT("Tried to retrieve non-existing curve"))
418 Возвращает *CurvePtr
```

<a id="sym-1313383"></a>

## UAnimDataModel::GetTransformCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 421 · function

```
const FTransformCurve & UAnimDataModel::GetTransformCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Границы Ctags · строки 421–426

```
423 Объявляет — const FTransformCurve* CurvePtr = FindTransformCurve(CurveIdentifier);
424 Вызывает checkf(CurvePtr, TEXT("Tried to retrieve non-existing curve"))
425 Возвращает *CurvePtr
```

<a id="sym-1313384"></a>

## UAnimDataModel::GetRichCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 428 · function

```
const FRichCurve & UAnimDataModel::GetRichCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Границы Ctags · строки 428–433

```
430 Объявляет — const FRichCurve* CurvePtr = FindRichCurve(CurveIdentifier);
431 Вызывает checkf(CurvePtr, TEXT("Tried to retrieve non-existing curve"))
432 Возвращает *CurvePtr
```

<a id="sym-1313385"></a>

## UAnimDataModel::GetAttributes

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 435 · function

```
TArrayView<const FAnimatedBoneAttribute> UAnimDataModel::GetAttributes() const
```

AST · строки 435–438

```
437 Возвращает AnimatedBoneAttributes
```

<a id="sym-1313386"></a>

## UAnimDataModel::GetNumberOfAttributes

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 440 · function

```
int32 UAnimDataModel::GetNumberOfAttributes() const
```

Возвращает результат AnimatedBoneAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает AnimatedBoneAttributes.Num()
```

<a id="sym-1313387"></a>

## UAnimDataModel::GetNumberOfAttributesForBoneIndex

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 445 · function

```
int32 UAnimDataModel::GetNumberOfAttributesForBoneIndex(const int32 BoneIndex) const
```

AST · строки 445–454

```
448 Объявляет — const int32 NumberOfBoneAttributes = Algo::Accumulate<int32>(AnimatedBoneAttributes, 0, [BoneIndex](int32 Sum, const FAnimatedBoneAttribute& Attribute) -> int32 { Sum += Attribute.Identifier.GetBoneIndex() == BoneIndex ? 1 : 0; return Sum; });
453 Возвращает NumberOfBoneAttributes
```

<a id="sym-1313388"></a>

## UAnimDataModel::GetNumberOfAttributesForBoneIndex::__anon0bf4dfd70b02

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 449 · function

```
int32 UAnimDataModel::GetNumberOfAttributesForBoneIndex::__anon0bf4dfd70b02(int32 Sum, const FAnimatedBoneAttribute& Attribute)
```

Лямбда AST · строки 449–452

```
448 Захват лямбды — [BoneIndex]
450 Обновляет Sum операцией += с Attribute.Identifier.GetBoneIndex() == BoneIndex ? 1 : 0
451 Возвращает Sum
```

<a id="sym-1313389"></a>

## UAnimDataModel::GetAttributesForBone

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 456 · function

```
void UAnimDataModel::GetAttributesForBone(const FName & BoneName,TArray<const FAnimatedBoneAttribute * > & OutBoneAttributes) const
```

AST · строки 456–466

```
458 Вызывает Algo::TransformIf(AnimatedBoneAttributes, OutBoneAttributes, [BoneName](const FAnimatedBoneAttribute& Attribute) -> bool { return Attribute.Identifier.GetBoneName() == BoneName; }, [](const FAnimatedBoneAttribute& Attribute) { return &Attribute; })
```

<a id="sym-1313390"></a>

## UAnimDataModel::GetAttributesForBone::__anon0bf4dfd70c02

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 459 · function

```
bool UAnimDataModel::GetAttributesForBone::__anon0bf4dfd70c02(const FAnimatedBoneAttribute& Attribute)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [BoneName]
460 Возвращает Attribute.Identifier.GetBoneName() == BoneName
```

<a id="sym-1313391"></a>

## UAnimDataModel::GetAttributesForBone::__anon0bf4dfd70d02

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 463 · function

```
UAnimDataModel::GetAttributesForBone::__anon0bf4dfd70d02(const FAnimatedBoneAttribute& Attribute)
```

Лямбда AST · строки 463–465

```
462 Захват лямбды — []
464 Возвращает &Attribute
```

<a id="sym-1313392"></a>

## UAnimDataModel::GetAttribute

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 468 · function

```
const FAnimatedBoneAttribute & UAnimDataModel::GetAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier) const
```

Границы Ctags · строки 468–474

```
470 Объявляет — const FAnimatedBoneAttribute* AttributePtr = FindAttribute(AttributeIdentifier);
471 Вызывает checkf(AttributePtr, TEXT("Unable to find attribute for provided identifier"))
473 Возвращает *AttributePtr
```

<a id="sym-1313393"></a>

## UAnimDataModel::FindAttribute

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 476 · function

```
const FAnimatedBoneAttribute * UAnimDataModel::FindAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier) const
```

AST · строки 476–482

```
478 Возвращает AnimatedBoneAttributes.FindByPredicate([AttributeIdentifier](const FAnimatedBoneAttribute& Attribute) { return Attribute.Identifier == AttributeIdentifier; })
```

<a id="sym-1313394"></a>

## UAnimDataModel::FindAttribute::__anon0bf4dfd70e02

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 479 · function

```
UAnimDataModel::FindAttribute::__anon0bf4dfd70e02(const FAnimatedBoneAttribute& Attribute)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — [AttributeIdentifier]
480 Возвращает Attribute.Identifier == AttributeIdentifier
```

<a id="sym-1313395"></a>

## UAnimDataModel::FindCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 484 · function

```
const FAnimCurveBase * UAnimDataModel::FindCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

AST · строки 484–495

```
486 Выбор ветви — switch (CurveIdentifier.CurveType)
488   Ветка ERawCurveTrackTypes::RCT_Float
489     Возвращает FindFloatCurve(CurveIdentifier)
490   Ветка ERawCurveTrackTypes::RCT_Transform
491     Возвращает FindTransformCurve(CurveIdentifier)
494 Возвращает nullptr
```

<a id="sym-1313396"></a>

## UAnimDataModel::GenerateStateHash

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 498 · function

```
void UAnimDataModel::GenerateStateHash(HasherType & Hasher,const FGuidGenerationSettings & InSettings) const
```

AST · строки 498–538

```
500 Если (InSettings.bIncludeTimingData)
502   Вызывает Hasher.UpdateData(GetNumberOfFrames(), TEXT("FR"))
505 Если (InSettings.bIncludeBoneData)
507   Вызывает Hasher.BeginObject(TEXT("BAT"))
508   Перебор — for (const FBoneAnimationTrack& Track : BoneAnimationTracks)
510     Вызывает Hasher.BeginObject()
511     Вызывает Hasher.UpdateArray(Track.InternalTrackData.PosKeys, TEXT("P"))
512     Вызывает Hasher.UpdateArray(Track.InternalTrackData.RotKeys, TEXT("R"))
513     Вызывает Hasher.UpdateArray(Track.InternalTrackData.ScaleKeys, TEXT("S"))
514     Вызывает Hasher.EndObject()
516   Вызывает Hasher.EndObject()
519 Если (InSettings.bIncludeCurveData)
521   Вызывает Hasher.BeginObject(TEXT("FC"))
522   Перебор — for (const FFloatCurve& Curve : CurveData.FloatCurves)
524     Вызывает Hasher.BeginObject()
525     Вызывает Hasher.UpdateLegacyString(Curve.GetName().ToString(), TEXT("N"))
526     Вызывает Hasher.UpdateRichCurve(Curve.FloatCurve, TEXT("C"))
527     Вызывает Hasher.EndObject()
529   Вызывает Hasher.EndObject()
531   Вызывает Hasher.UpdateTransformCurves(CurveData.TransformCurves, TEXT("TC"))
534 Если (InSettings.bIncludeAttributeData)
536   Вызывает Hasher.UpdateAnimatedBoneAttributes(AnimatedBoneAttributes, TEXT("ABA"))
```

<a id="sym-1313397"></a>

## UAnimDataModel::GenerateGuid

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 540 · function

```
FGuid UAnimDataModel::GenerateGuid(const FGuidGenerationSettings & InSettings) const
```

AST · строки 540–545

```
542 Объявляет — UE::Anim::DataModel::FHasherSha Hasher;
543 Вызывает GenerateStateHash(Hasher, InSettings)
544 Возвращает Hasher.FinalGuid()
```

<a id="sym-1313398"></a>

## UAnimDataModel::GenerateDebugStateString

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 548 · function

```
FString UAnimDataModel::GenerateDebugStateString() const
```

AST · строки 548–553

```
550 Объявляет — UE::Anim::DataModel::FHasherCopyToText Hasher;
551 Вызывает GenerateStateHash(Hasher, FGuidGenerationSettings())
552 Возвращает Hasher.GetString()
```

<a id="sym-1313399"></a>

## UAnimDataModel::GetController

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 556 · function

```
TScriptInterface<IAnimationDataController> UAnimDataModel::GetController()
```

AST · строки 556–566

```
558 Объявляет — TScriptInterface<IAnimationDataController> Controller = nullptr;
559 Ветка препроцессора — #if WITH_EDITOR
560   Объявляет — IAnimationDataControllerModule& ControllerModule = FModuleManager::Get().GetModuleChecked<IAnimationDataControllerModule>("AnimationDataController");
561   Записывает в Controller значение ControllerModule.GetController()
562   Вызывает Controller->SetModel(this)
565 Возвращает Controller
```

<a id="sym-1313400"></a>

## ExtractTransformForKeyIndex

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 569 · function

```
FTransform ExtractTransformForKeyIndex(int32 Key,const FRawAnimSequenceTrack & TrackToExtract)
```

AST · строки 569–585

```
571 Объявляет — static const FVector DefaultScale3D = FVector(1.f);
572 Объявляет — const bool bHasScaleKey = TrackToExtract.ScaleKeys.Num() > 0;
574 Объявляет — const int32 PosKeyIndex = FMath::Min(Key, TrackToExtract.PosKeys.Num() - 1);
575 Объявляет — const int32 RotKeyIndex = FMath::Min(Key, TrackToExtract.RotKeys.Num() - 1);
576 Если (bHasScaleKey)
578   Объявляет — const int32 ScaleKeyIndex = FMath::Min(Key, TrackToExtract.ScaleKeys.Num() - 1);
579   Возвращает FTransform(FQuat(TrackToExtract.RotKeys[RotKeyIndex]), FVector(TrackToExtract.PosKeys[PosKeyIndex]), FVector(TrackToExtract.ScaleKeys[ScaleKeyIndex]))
581 Иначе
583   Возвращает FTransform(FQuat(TrackToExtract.RotKeys[RotKeyIndex]), FVector(TrackToExtract.PosKeys[PosKeyIndex]), DefaultScale3D)
```

<a id="sym-1313401"></a>

## ExtractPose

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 588 · function

```
void ExtractPose(const TArray<FBoneAnimationTrack> & BoneAnimationTracks,const TMap<FName,const FTransformCurve * > & OverrideBoneTransforms,FCompactPose & InOutPose,const int32 KeyIndex1,const int32 KeyIndex2,float Alpha,float TimePerKey,UE::Anim::Retargeting::FRetargetingScope & RetargetingScope)
```

AST · строки 588–706

```
590 Объявляет — const int32 NumAnimationTracks = BoneAnimationTracks.Num();
591 Объявляет — const FBoneContainer& RequiredBones = InOutPose.GetBoneContainer();
593 Объявляет — TArray<FVirtualBoneCompactPoseData>& VBCompactPoseData = UE::Anim::FBuildRawPoseScratchArea::Get().VirtualBoneCompactPoseData;
594 Записывает в VBCompactPoseData значение RequiredBones.GetVirtualBoneCompactPoseData()
596 Объявляет — FCompactPose Key2Pose;
597 Если (bInterpolateT)
599   Вызывает Key2Pose.CopyBonesFrom(InOutPose)
602 Перебор — for (const FBoneAnimationTrack& AnimationTrack : BoneAnimationTracks)
604   Объявляет — const int32 SkeletonBoneIndex = AnimationTrack.BoneTreeIndex;
606   Если ((SkeletonBoneIndex != INDEX_NONE) && (SkeletonBoneIndex < MAX_BONES))
608     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = RequiredBones.GetCompactPoseIndexFromSkeletonIndex(SkeletonBoneIndex);
609     Если (PoseBoneIndex != INDEX_NONE)
611       Цикл — for (int32 Idx = 0; Idx < VBCompactPoseData.Num(); ++Idx)
613         Объявляет — FVirtualBoneCompactPoseData& VB = VBCompactPoseData[Idx];
614         Если (PoseBoneIndex == VB.VBIndex)
617           Вызывает VBCompactPoseData.RemoveAtSwap(Idx, EAllowShrinking::No)
618           Выходит из ближайшего цикла или switch — break;
623       Объявляет — const FRawAnimSequenceTrack& TrackToExtract = AnimationTrack.InternalTrackData;
624       Объявляет — auto OverrideTransform = OverrideBoneTransforms.Find(AnimationTrack.Name);
627       Если (TrackToExtract.PosKeys.Num() == 0 || TrackToExtract.RotKeys.Num() == 0)
629         Вызывает InOutPose[PoseBoneIndex].SetIdentity()
631         Если (bInterpolateT)
633           Вызывает Key2Pose[PoseBoneIndex].SetIdentity()
636       Иначе
638         Записывает в InOutPose[PoseBoneIndex] значение ExtractTransformForKeyIndex(KeyIndex1, TrackToExtract)
640         Если (bInterpolateT)
642           Записывает в Key2Pose[PoseBoneIndex] значение ExtractTransformForKeyIndex(KeyIndex2, TrackToExtract)
647       Если (OverrideTransform)
650         Объявляет — const FTransform PoseOneAdditive = (*OverrideTransform)->Evaluate(KeyIndex1 * TimePerKey, 1.f);
651         Объявляет — const FTransform PoseOneLocalTransform = InOutPose[PoseBoneIndex];
652         Вызывает InOutPose[PoseBoneIndex].SetRotation(PoseOneLocalTransform.GetRotation() * PoseOneAdditive.GetRotation())
653         Вызывает InOutPose[PoseBoneIndex].SetTranslation(PoseOneLocalTransform.TransformPosition(PoseOneAdditive.GetTranslation()))
654         Вызывает InOutPose[PoseBoneIndex].SetScale3D(PoseOneLocalTransform.GetScale3D() * PoseOneAdditive.GetScale3D())
658         Если (bInterpolateT)
660           Объявляет — const FTransform PoseTwoAdditive = (*OverrideTransform)->Evaluate(KeyIndex2 * TimePerKey, 1.f);
661           Объявляет — const FTransform PoseTwoLocalTransform = Key2Pose[PoseBoneIndex];
662           Вызывает Key2Pose[PoseBoneIndex].SetRotation(PoseTwoLocalTransform.GetRotation() * PoseTwoAdditive.GetRotation())
663           Вызывает Key2Pose[PoseBoneIndex].SetTranslation(PoseTwoLocalTransform.TransformPosition(PoseTwoAdditive.GetTranslation()))
664           Вызывает Key2Pose[PoseBoneIndex].SetScale3D(PoseTwoLocalTransform.GetScale3D() * PoseTwoAdditive.GetScale3D())
667       Вызывает RetargetingScope.AddTrackedBone(PoseBoneIndex, SkeletonBoneIndex)
673 Если (VBCompactPoseData.Num() > 0)
675   Объявляет — FCSPose<FCompactPose> CSPose1;
676   Вызывает CSPose1.InitPose(InOutPose)
678   Объявляет — FCSPose<FCompactPose> CSPose2;
679   Если (bInterpolateT)
681     Вызывает CSPose2.InitPose(Key2Pose)
684   Перебор — for (FVirtualBoneCompactPoseData& VB : VBCompactPoseData)
686     Объявляет — FTransform Source = CSPose1.GetComponentSpaceTransform(VB.SourceIndex);
687     Объявляет — FTransform Target = CSPose1.GetComponentSpaceTransform(VB.TargetIndex);
688     Записывает в InOutPose[VB.VBIndex] значение Target.GetRelativeTransform(Source)
690     Если (bInterpolateT)
692       Объявляет — FTransform Source2 = CSPose2.GetComponentSpaceTransform(VB.SourceIndex);
693       Объявляет — FTransform Target2 = CSPose2.GetComponentSpaceTransform(VB.TargetIndex);
694       Записывает в Key2Pose[VB.VBIndex] значение Target2.GetRelativeTransform(Source2)
699 Если (bInterpolateT)
701   Перебор — for (FCompactPoseBoneIndex BoneIndex : InOutPose.ForEachBoneIndex())
703     Вызывает InOutPose[BoneIndex].Blend(InOutPose[BoneIndex], Key2Pose[BoneIndex], Alpha)
```

<a id="sym-1313402"></a>

## UAnimDataModel::Evaluate

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 708 · function

```
void UAnimDataModel::Evaluate(FAnimationPoseData & InOutPoseData,const UE::Anim::DataModel::FEvaluationContext & EvaluationContext) const
```

AST · строки 708–784

```
710 Объявляет — const float SequenceLength = GetPlayLength();
712 Объявляет — const double Time = EvaluationContext.SampleFrameRate.AsSeconds(EvaluationContext.SampleTime);
713 Объявляет — const EAnimInterpolationType& InterpolationType = EvaluationContext.InterpolationType;
714 Объявляет — FCompactPose& OutPose = InOutPoseData.GetPose();
717 Объявляет — int32 KeyIndex1, KeyIndex2;
718 Объявляет — float Alpha;
719 Вызывает FAnimationRuntime::GetKeyIndicesFromTime(KeyIndex1, KeyIndex2, Alpha, Time, FrameRate, NumberOfKeys)
721 Если (InterpolationType == EAnimInterpolationType::Step)
724   Записывает в Alpha значение 0.f
727 Объявляет — bool bShouldInterpolate = true;
729 Если (Alpha < UE_KINDA_SMALL_NUMBER)
731   Записывает в Alpha значение 0.f
732   Записывает в bShouldInterpolate значение false
734 Иначе
734   Если (Alpha > 1.f - UE_KINDA_SMALL_NUMBER)
736     Записывает в bShouldInterpolate значение false
737     Записывает в KeyIndex1 значение KeyIndex2
741 Вызывает UE::Anim::EvaluateFloatCurvesFromModel(this, InOutPoseData.GetCurve(), Time)
743 Объявляет — const double TimePerFrame = FrameRate.AsInterval();
744 Объявляет — TMap<FName, const FTransformCurve*> ActiveCurves;
746 Если (!OutPose.GetBoneContainer().ShouldUseSourceData())
748   Перебор — for (const FTransformCurve& Curve : GetTransformCurves())
751     Если (Curve.GetCurveTypeFlag(AACF_Disabled))
753       Переходит к следующей итерации — continue;
757     Вызывает ActiveCurves.FindOrAdd(Curve.GetName(), &Curve)
762 Объявляет — UE::Anim::Retargeting::FRetargetingScope RetargetingScope(GetSkeleton(), OutPose, EvaluationContext);
763 Если (bShouldInterpolate)
765   Вызывает ExtractPose<true>(BoneAnimationTracks, ActiveCurves, OutPose, KeyIndex1, KeyIndex2, Alpha, TimePerFrame, RetargetingScope)
767 Иначе
769   Вызывает ExtractPose<false>(BoneAnimationTracks, ActiveCurves, OutPose, KeyIndex1, KeyIndex2, Alpha, TimePerFrame, RetargetingScope)
774 Объявляет — const FBoneContainer& RequiredBones = InOutPoseData.GetPose().GetBoneContainer();
775 Перебор — for (const FAnimatedBoneAttribute& Attribute : AnimatedBoneAttributes)
777   Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = RequiredBones.GetCompactPoseIndexFromSkeletonIndex(Attribute.Identifier.GetBoneIndex());
779   Если (PoseBoneIndex.IsValid())
781     Вызывает UE::Anim::Attributes::GetAttributeValue(InOutPoseData.GetAttributes(), PoseBoneIndex, Attribute, EvaluationContext.SampleFrameRate.AsSeconds(EvaluationContext.SampleTime))
```

<a id="sym-1313403"></a>

## UAnimDataModel::GetMutableRichCurve

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 787 · function

```
FRichCurve * UAnimDataModel::GetMutableRichCurve(const FAnimationCurveIdentifier & CurveIdentifier)
```

AST · строки 787–821

```
789 Объявляет — FRichCurve* RichCurve = nullptr;
791 Если (CurveIdentifier.IsValid())
793   Если (CurveIdentifier.CurveType == ERawCurveTrackTypes::RCT_Float)
795     Объявляет — FFloatCurve* Curve = FindMutableFloatCurveById(CurveIdentifier);
796     Если (Curve)
798       Записывает в RichCurve значение &Curve->FloatCurve
801   Иначе
801     Если (CurveIdentifier.CurveType == ERawCurveTrackTypes::RCT_Transform)
803       Если (CurveIdentifier.Channel != ETransformCurveChannel::Invalid && CurveIdentifier.Axis != EVectorCurveChannel::Invalid)
806         Объявляет — FTransformCurve* TransformCurve = FindMutableTransformCurveById(CurveIdentifier);
807         Если (TransformCurve)
809           Объявляет — FVectorCurve* VectorCurve = TransformCurve->GetVectorCurveByIndex((int32)CurveIdentifier.Channel);
810           Если (VectorCurve)
812             Записывает в RichCurve значение &VectorCurve->FloatCurves[(int32)CurveIdentifier.Axis]
820 Возвращает RichCurve
```

<a id="sym-1313404"></a>

## UAnimDataModel::GetSkeleton

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 823 · function

```
USkeleton * UAnimDataModel::GetSkeleton() const
```

AST · строки 823–835

```
825 Объявляет — const UAnimationAsset* AnimationAsset = CastChecked<UAnimationAsset>(GetOuter());
826 Вызывает checkf(AnimationAsset, TEXT("Unable to retrieve owning AnimationAsset"))
828 Объявляет — USkeleton* Skeleton = AnimationAsset->GetSkeleton();
829 Если (Skeleton == nullptr)
831   Вызывает IAnimationDataController::ReportObjectErrorf(this, LOCTEXT("UnableToFindSkeleton", "Unable to retrieve target USkeleton for Animation Asset ({0})"), FText::FromString(*AnimationAsset->GetPathName()))
834 Возвращает Skeleton
```

<a id="sym-1313405"></a>

## UAnimDataModel::FindMutableBoneTrackByName

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 837 · function

```
FBoneAnimationTrack * UAnimDataModel::FindMutableBoneTrackByName(FName Name)
```

AST · строки 837–843

```
839 Возвращает BoneAnimationTracks.FindByPredicate([Name](const FBoneAnimationTrack& Track) { return Track.Name == Name; })
```

<a id="sym-1313406"></a>

## UAnimDataModel::FindMutableBoneTrackByName::__anon0bf4dfd70f02

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 840 · function

```
UAnimDataModel::FindMutableBoneTrackByName::__anon0bf4dfd70f02(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 840–842

```
839 Захват лямбды — [Name]
841 Возвращает Track.Name == Name
```

<a id="sym-1313407"></a>

## UAnimDataModel::GetMutableBoneTrackByName

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 845 · function

```
FBoneAnimationTrack & UAnimDataModel::GetMutableBoneTrackByName(FName Name)
```

Границы Ctags · строки 845–855

```
847 Объявляет — FBoneAnimationTrack* TrackPtr = BoneAnimationTracks.FindByPredicate([Name](const FBoneAnimationTrack& Track) { return Track.Name == Name; });
852 Вызывает checkf(TrackPtr, TEXT("Failed to find track by name"))
854 Возвращает *TrackPtr
```

<a id="sym-1313408"></a>

## UAnimDataModel::GetMutableBoneTrackByName::__anon0bf4dfd71002

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 848 · function

```
UAnimDataModel::GetMutableBoneTrackByName::__anon0bf4dfd71002(const FBoneAnimationTrack& Track)
```

Лямбда AST · строки 848–850

```
847 Захват лямбды — [Name]
849 Возвращает Track.Name == Name
```

<a id="sym-1313409"></a>

## UAnimDataModel::FindMutableTransformCurveById

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 857 · function

```
FTransformCurve * UAnimDataModel::FindMutableTransformCurveById(const FAnimationCurveIdentifier & CurveIdentifier)
```

AST · строки 857–868

```
859 Перебор — for (FTransformCurve& TransformCurve : CurveData.TransformCurves)
861   Если (TransformCurve.GetName() == CurveIdentifier.CurveName)
863     Возвращает &TransformCurve
867 Возвращает nullptr
```

<a id="sym-1313410"></a>

## UAnimDataModel::FindMutableFloatCurveById

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 870 · function

```
FFloatCurve * UAnimDataModel::FindMutableFloatCurveById(const FAnimationCurveIdentifier & CurveIdentifier)
```

AST · строки 870–881

```
872 Перебор — for (FFloatCurve& FloatCurve : CurveData.FloatCurves)
874   Если (FloatCurve.GetName() == CurveIdentifier.CurveName)
876     Возвращает &FloatCurve
880 Возвращает nullptr
```

<a id="sym-1313411"></a>

## UAnimDataModel::FindMutableCurveById

Source/Runtime/Engine/Private/Animation/AnimDataModel.cpp, строка 883 · function

```
FAnimCurveBase * UAnimDataModel::FindMutableCurveById(const FAnimationCurveIdentifier & CurveIdentifier)
```

AST · строки 883–894

```
885 Выбор ветви — switch (CurveIdentifier.CurveType)
887   Ветка ERawCurveTrackTypes::RCT_Float
888     Возвращает FindMutableFloatCurveById(CurveIdentifier)
889   Ветка ERawCurveTrackTypes::RCT_Transform
890     Возвращает FindMutableTransformCurveById(CurveIdentifier)
893 Возвращает nullptr
```

<a id="sym-1313412"></a>

## GetCompressedTranslationStride

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 102 · function

```
int32 GetCompressedTranslationStride(AnimationCompressionFormat TranslationCompressionFormat)
```

Возвращает результат индексирования CompressedTranslationStrides значением TranslationCompressionFormat. Проверка допустимости индекса внутри оператора [] зависит от типа CompressedTranslationStrides.

AST · строки 102–105

```
104 Возвращает CompressedTranslationStrides[TranslationCompressionFormat]
```

<a id="sym-1313413"></a>

## GetCompressedRotationStride

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 110 · function

```
int32 GetCompressedRotationStride(AnimationCompressionFormat RotationCompressionFormat)
```

Возвращает результат индексирования CompressedRotationStrides значением RotationCompressionFormat. Проверка допустимости индекса внутри оператора [] зависит от типа CompressedRotationStrides.

AST · строки 110–113

```
112 Возвращает CompressedRotationStrides[RotationCompressionFormat]
```

<a id="sym-1313414"></a>

## GetCompressedScaleStride

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 118 · function

```
int32 GetCompressedScaleStride(AnimationCompressionFormat ScaleCompressionFormat)
```

Возвращает результат индексирования CompressedScaleStrides значением ScaleCompressionFormat. Проверка допустимости индекса внутри оператора [] зависит от типа CompressedScaleStrides.

AST · строки 118–122

```
121 Возвращает CompressedScaleStrides[ScaleCompressionFormat]
```

<a id="sym-1313415"></a>

## GetCompressedTranslationStride

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 127 · function

```
int32 GetCompressedTranslationStride(const FUECompressedAnimData & CompressedData)
```

AST · строки 127–130

```
129 Возвращает CompressedTranslationStrides[static_cast<AnimationCompressionFormat>(CompressedData.TranslationCompressionFormat)]
```

<a id="sym-1313416"></a>

## GetCompressedRotationStride

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 135 · function

```
int32 GetCompressedRotationStride(const FUECompressedAnimData & CompressedData)
```

AST · строки 135–138

```
137 Возвращает CompressedRotationStrides[static_cast<AnimationCompressionFormat>(CompressedData.RotationCompressionFormat)]
```

<a id="sym-1313417"></a>

## GetCompressedScaleStride

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 143 · function

```
int32 GetCompressedScaleStride(const FUECompressedAnimData & CompressedData)
```

AST · строки 143–147

```
146 Возвращает CompressedScaleStrides[static_cast<AnimationCompressionFormat>(CompressedData.ScaleCompressionFormat)]
```

<a id="sym-1313418"></a>

## PadMemoryWriter

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 153 · function

```
void PadMemoryWriter(FMemoryWriter * MemoryWriter,uint8 * & TrackData,const int32 Alignment)
```

AST · строки 153–164

```
155 Объявляет — const PTRINT ByteStreamLoc = (PTRINT) TrackData;
156 Объявляет — const int32 Pad = static_cast<int32>( Align( ByteStreamLoc, Alignment ) - ByteStreamLoc );
157 Объявляет — const uint8 PadSentinel = 85;
159 Цикл — for ( int32 PadByteIndex = 0; PadByteIndex < Pad; ++PadByteIndex )
161   Вызывает MemoryWriter->Serialize( (void*)&PadSentinel, sizeof(uint8) )
163 Обновляет TrackData операцией += с Pad
```

<a id="sym-1313419"></a>

## PadMemoryReader

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 169 · function

```
void PadMemoryReader(FMemoryReader * MemoryReader,uint8 * & TrackData,const int32 Alignment)
```

AST · строки 169–175

```
171 Объявляет — const PTRINT ByteStreamLoc = (PTRINT) TrackData;
172 Объявляет — const int32 Pad = static_cast<int32>( Align( ByteStreamLoc, Alignment ) - ByteStreamLoc );
173 Вызывает MemoryReader->Serialize( TrackData, Pad )
174 Обновляет TrackData операцией += с Pad
```

<a id="sym-1313420"></a>

## AnimEncodingLegacyBase::ByteSwapIn

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 183 · function

```
void AnimEncodingLegacyBase::ByteSwapIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader)
```

AST · строки 183–241

```
187 Объявляет — const int32 BufferStart = MemoryReader.Tell();
189 Объявляет — const int32 NumTracks = CompressedData.CompressedTrackOffsets.Num() / 4;
191 Объявляет — int32 OriginalNumBytes = MemoryReader.TotalSize() - BufferStart;
192 Вызывает check(CompressedData.CompressedByteStream.Num() == OriginalNumBytes)
195 Объявляет — uint8* StreamBase = CompressedData.CompressedByteStream.GetData();
196 Объявляет — bool bHasValidScale = CompressedData.CompressedScaleOffsets.IsValid();
198 Цикл — for ( int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex )
200   Объявляет — const int32 OffsetTrans = CompressedData.CompressedTrackOffsets[TrackIndex*4+0];
201   Объявляет — const int32 NumKeysTrans = CompressedData.CompressedTrackOffsets[TrackIndex*4+1];
202   Объявляет — const int32 OffsetRot = CompressedData.CompressedTrackOffsets[TrackIndex*4+2];
203   Объявляет — const int32 NumKeysRot = CompressedData.CompressedTrackOffsets[TrackIndex*4+3];
206   Вызывает checkSlow( (OffsetTrans % 4) == 0 && "CompressedByteStream not aligned to four bytes" )
207   Объявляет — uint8* TransTrackData = StreamBase + OffsetTrans;
208   Вызывает checkSlow(CompressedData.TranslationCodec != NULL)
209   Вызывает ((AnimEncodingLegacyBase*)CompressedData.TranslationCodec)->ByteSwapTranslationIn(CompressedData, MemoryReader, TransTrackData, NumKeysTrans)
213   Вызывает PadMemoryReader(&MemoryReader, TransTrackData, 4)
216   Вызывает checkSlow( (OffsetRot % 4) == 0 && "CompressedByteStream not aligned to four bytes" )
217   Объявляет — uint8* RotTrackData = StreamBase + OffsetRot;
218   Вызывает checkSlow(CompressedData.RotationCodec != NULL)
219   Вызывает ((AnimEncodingLegacyBase*)CompressedData.RotationCodec)->ByteSwapRotationIn(CompressedData, MemoryReader, RotTrackData, NumKeysRot)
223   Вызывает PadMemoryReader(&MemoryReader, RotTrackData, 4)
225   Если (bHasValidScale)
227     Объявляет — const int32 OffsetScale = CompressedData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 0);
228     Объявляет — const int32 NumKeysScale = CompressedData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 1);
231     Вызывает checkSlow( (OffsetScale % 4) == 0 && "CompressedByteStream not aligned to four bytes" )
232     Объявляет — uint8* ScaleTrackData = StreamBase + OffsetScale;
233     Вызывает checkSlow(CompressedData.ScaleCodec != NULL)
234     Вызывает ((AnimEncodingLegacyBase*)CompressedData.ScaleCodec)->ByteSwapScaleIn(CompressedData, MemoryReader, ScaleTrackData, NumKeysScale)
238     Вызывает PadMemoryReader(&MemoryReader, ScaleTrackData, 4)
```

<a id="sym-1313421"></a>

## AnimEncodingLegacyBase::ByteSwapOut

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 250 · function

```
void AnimEncodingLegacyBase::ByteSwapOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter)
```

AST · строки 250–319

```
254 Объявляет — const int32 BufferStart = MemoryWriter.Tell();
256 Объявляет — uint8* StreamBase = CompressedData.CompressedByteStream.GetData();
257 Объявляет — const int32 NumTracks = CompressedData.CompressedTrackOffsets.Num()/4;
259 Объявляет — bool bHasValidScale = CompressedData.CompressedScaleOffsets.IsValid();
261 Цикл — for ( int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex )
263   Объявляет — const int32 OffsetTrans = CompressedData.CompressedTrackOffsets[TrackIndex*4];
264   Объявляет — const int32 NumKeysTrans = CompressedData.CompressedTrackOffsets[TrackIndex*4+1];
265   Объявляет — const int32 OffsetRot = CompressedData.CompressedTrackOffsets[TrackIndex*4+2];
266   Объявляет — const int32 NumKeysRot = CompressedData.CompressedTrackOffsets[TrackIndex*4+3];
268   Вызывает MemoryWriter.Seek(BufferStart + OffsetTrans)
271   Вызывает checkSlow( (OffsetTrans % 4) == 0 && "CompressedByteStream not aligned to four bytes" )
272   Объявляет — uint8* TransTrackData = StreamBase + OffsetTrans;
273   Если (CompressedData.TranslationCodec != NULL)
275     Вызывает ((AnimEncodingLegacyBase*)CompressedData.TranslationCodec)->ByteSwapTranslationOut(CompressedData, MemoryWriter, TransTrackData, NumKeysTrans)
277   Иначе
279     Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported animation format", (int32)CompressedData.KeyEncodingFormat )
280   Операция — ;
283   Вызывает PadMemoryWriter(&MemoryWriter, TransTrackData, 4)
285   Вызывает MemoryWriter.Seek(BufferStart + OffsetRot)
288   Вызывает checkSlow( (OffsetRot % 4) == 0 && "CompressedByteStream not aligned to four bytes" )
289   Объявляет — uint8* RotTrackData = StreamBase + OffsetRot;
290   Вызывает checkSlow(CompressedData.RotationCodec != NULL)
291   Вызывает ((AnimEncodingLegacyBase*)CompressedData.RotationCodec)->ByteSwapRotationOut(CompressedData, MemoryWriter, RotTrackData, NumKeysRot)
294   Вызывает PadMemoryWriter(&MemoryWriter, RotTrackData, 4)
296   Если (bHasValidScale)
298     Объявляет — const int32 OffsetScale = CompressedData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 0);
299     Объявляет — const int32 NumKeysScale = CompressedData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 1);
301     Вызывает MemoryWriter.Seek(BufferStart + OffsetScale)
304     Вызывает checkSlow( (OffsetScale % 4) == 0 && "CompressedByteStream not aligned to four bytes" )
305     Объявляет — uint8* ScaleTrackData = StreamBase + OffsetScale;
306     Если (CompressedData.ScaleCodec != NULL)
308       Вызывает ((AnimEncodingLegacyBase*)CompressedData.ScaleCodec)->ByteSwapScaleOut(CompressedData, MemoryWriter, ScaleTrackData, NumKeysScale)
310     Иначе
312       Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported animation format", (int32)CompressedData.KeyEncodingFormat )
313     Операция — ;
316     Вызывает PadMemoryWriter(&MemoryWriter, ScaleTrackData, 4)
```

<a id="sym-1313422"></a>

## AnimationFormat_GetStats

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 335 · function

```
void AnimationFormat_GetStats(const FUECompressedAnimData & CompressedData,int32 & NumTransTracks,int32 & NumRotTracks,int32 & NumScaleTracks,int32 & TotalNumTransKeys,int32 & TotalNumRotKeys,int32 & TotalNumScaleKeys,float & TranslationKeySize,float & RotationKeySize,float & ScaleKeySize,int32 & OverheadSize,int32 & NumTransTracksWithOneKey,int32 & NumRotTracksWithOneKey,int32 & NumScaleTracksWithOneKey)
```

AST · строки 335–573

```
351 Записывает в OverheadSize значение CompressedData.CompressedTrackOffsets.Num() * sizeof(int32)
352 Объявляет — const size_t KeyFrameLookupSize = (CompressedData.CompressedNumberOfKeys > 0xFF) ? sizeof(uint16) : sizeof(uint8);
354 Если (CompressedData.KeyEncodingFormat != AKF_PerTrackCompression)
356   Объявляет — const int32 TransStride = GetCompressedTranslationStride(CompressedData);
357   Объявляет — const int32 RotStride = GetCompressedRotationStride(CompressedData);
358   Объявляет — const int32 ScaleStride = GetCompressedScaleStride(CompressedData);
359   Объявляет — const int32 TransNum = CompressedTranslationNum[CompressedData.TranslationCompressionFormat];
360   Объявляет — const int32 RotNum = CompressedRotationNum[CompressedData.RotationCompressionFormat];
361   Объявляет — const int32 ScaleNum = CompressedScaleNum[CompressedData.ScaleCompressionFormat];
363   Записывает в TranslationKeySize значение TransStride * TransNum
364   Записывает в RotationKeySize значение RotStride * RotNum
365   Записывает в ScaleKeySize значение ScaleStride * ScaleNum
368   Записывает в NumTransTracks значение CompressedData.CompressedTrackOffsets.Num()/4
369   Записывает в NumRotTracks значение CompressedData.CompressedTrackOffsets.Num()/4
370   Записывает в NumScaleTracks значение CompressedData.CompressedScaleOffsets.GetNumTracks()
373   Записывает в TotalNumTransKeys значение 0
374   Записывает в TotalNumRotKeys значение 0
375   Записывает в TotalNumScaleKeys значение 0
378   Записывает в NumTransTracksWithOneKey значение 0
379   Записывает в NumRotTracksWithOneKey значение 0
380   Записывает в NumScaleTracksWithOneKey значение 0
383   Цикл — for ( int32 TrackIndex = 0; TrackIndex < NumTransTracks; ++TrackIndex )
385     Объявляет — const int32 NumKeys = CompressedData.CompressedTrackOffsets[TrackIndex*4+1];
386     Обновляет TotalNumTransKeys операцией += с NumKeys
387     Если ( NumKeys == 1 )
389       Операция — ++NumTransTracksWithOneKey
391     Иначе
393       Обновляет OverheadSize операцией += с (CompressedData.KeyEncodingFormat == AKF_VariableKeyLerp) ? NumKeys * KeyFrameLookupSize : 0
398   Цикл — for ( int32 TrackIndex = 0; TrackIndex < NumRotTracks; ++TrackIndex )
400     Объявляет — const int32 NumKeys = CompressedData.CompressedTrackOffsets[TrackIndex*4+3];
401     Обновляет TotalNumRotKeys операцией += с NumKeys
402     Если ( NumKeys == 1 )
404       Операция — ++NumRotTracksWithOneKey
406     Иначе
408       Обновляет OverheadSize операцией += с (CompressedData.KeyEncodingFormat == AKF_VariableKeyLerp) ? NumKeys * KeyFrameLookupSize : 0
413   Цикл — for ( int32 ScaleIndex = 0; ScaleIndex < NumScaleTracks; ++ScaleIndex )
415     Объявляет — const int32 NumKeys = CompressedData.CompressedScaleOffsets.GetOffsetData(ScaleIndex, 1);
416     Обновляет TotalNumScaleKeys операцией += с NumKeys
417     Если ( NumKeys == 1 )
419       Операция — ++NumScaleTracksWithOneKey
421     Иначе
423       Обновляет OverheadSize операцией += с (CompressedData.KeyEncodingFormat == AKF_VariableKeyLerp) ? NumKeys * KeyFrameLookupSize : 0
428   Обновляет OverheadSize операцией += с (CompressedData.RotationCompressionFormat == ACF_IntervalFixed32NoW) ? (NumRotTracks - NumRotTracksWithOneKey) * sizeof(float) * 6 : 0
429   Обновляет OverheadSize операцией += с (CompressedData.TranslationCompressionFormat == ACF_IntervalFixed32NoW) ? (NumTransTracks - NumTransTracksWithOneKey) * sizeof(float) * 6 : 0
430   Обновляет OverheadSize операцией += с (CompressedData.ScaleCompressionFormat == ACF_IntervalFixed32NoW) ? (NumScaleTracks - NumScaleTracksWithOneKey) * sizeof(float) * 6 : 0
432 Иначе
434   Объявляет — int32 TotalTransKeysThatContributedSize = 0;
435   Объявляет — int32 TotalRotKeysThatContributedSize = 0;
436   Объявляет — int32 TotalScaleKeysThatContributedSize = 0;
438   Записывает в TranslationKeySize значение 0
439   Записывает в RotationKeySize значение 0
440   Записывает в ScaleKeySize значение 0
443   Записывает в NumTransTracks значение CompressedData.CompressedTrackOffsets.Num() / 2
444   Записывает в NumRotTracks значение CompressedData.CompressedTrackOffsets.Num() / 2
446   Записывает в NumScaleTracks значение CompressedData.CompressedScaleOffsets.GetNumTracks()
449   Записывает в TotalNumTransKeys значение 0
450   Записывает в TotalNumRotKeys значение 0
451   Записывает в TotalNumScaleKeys значение 0
454   Записывает в NumTransTracksWithOneKey значение 0
455   Записывает в NumRotTracksWithOneKey значение 0
456   Записывает в NumScaleTracksWithOneKey значение 0
459   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTransTracks; ++TrackIndex)
461     Объявляет — const int32 TransOffset = CompressedData.CompressedTrackOffsets[TrackIndex*2+0];
462     Если (TransOffset == INDEX_NONE)
464       Операция — ++TotalNumTransKeys
465       Операция — ++NumTransTracksWithOneKey
467     Иначе
469       Объявляет — const int32 Header = *((int32*)(CompressedData.CompressedByteStream.GetData() + TransOffset));
471       Объявляет — int32 KeyFormat;
472       Объявляет — int32 FormatFlags;
473       Объявляет — int32 TrackBytesPerKey;
474       Объявляет — int32 TrackFixedBytes;
475       Объявляет — int32 NumKeys;
477       Вызывает FAnimationCompression_PerTrackUtils::DecomposeHeader(Header, /*OUT*/ KeyFormat, /*OUT*/ NumKeys, /*OUT*/ FormatFlags, /*OUT*/ TrackBytesPerKey, /*OUT*/ TrackFixedBytes)
478       Обновляет TranslationKeySize операцией += с TrackBytesPerKey * NumKeys
479       Обновляет TotalTransKeysThatContributedSize операцией += с NumKeys
480       Обновляет OverheadSize операцией += с TrackFixedBytes
481       Обновляет OverheadSize операцией += с ((FormatFlags & 0x08) != 0) ? NumKeys * KeyFrameLookupSize : 0
483       Обновляет TotalNumTransKeys операцией += с NumKeys
484       Если (NumKeys <= 1)
486         Операция — ++NumTransTracksWithOneKey
492   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumRotTracks; ++TrackIndex)
494     Объявляет — const int32 RotOffset = CompressedData.CompressedTrackOffsets[TrackIndex*2+1];
495     Если (RotOffset == INDEX_NONE)
497       Операция — ++TotalNumRotKeys
498       Операция — ++NumRotTracksWithOneKey
500     Иначе
502       Объявляет — const int32 Header = *((int32*)(CompressedData.CompressedByteStream.GetData() + RotOffset));
504       Объявляет — int32 KeyFormat;
505       Объявляет — int32 FormatFlags;
506       Объявляет — int32 TrackBytesPerKey;
507       Объявляет — int32 TrackFixedBytes;
508       Объявляет — int32 NumKeys;
510       Вызывает FAnimationCompression_PerTrackUtils::DecomposeHeader(Header, /*OUT*/ KeyFormat, /*OUT*/ NumKeys, /*OUT*/ FormatFlags, /*OUT*/ TrackBytesPerKey, /*OUT*/ TrackFixedBytes)
511       Обновляет RotationKeySize операцией += с TrackBytesPerKey * NumKeys
512       Обновляет TotalRotKeysThatContributedSize операцией += с NumKeys
513       Обновляет OverheadSize операцией += с TrackFixedBytes
514       Обновляет OverheadSize операцией += с ((FormatFlags & 0x08) != 0) ? NumKeys * KeyFrameLookupSize : 0
516       Обновляет TotalNumRotKeys операцией += с NumKeys
517       Если (NumKeys <= 1)
519         Операция — ++NumRotTracksWithOneKey
525   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumScaleTracks; ++TrackIndex)
527     Объявляет — const int32 ScaleOffset = CompressedData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 0);
528     Если (ScaleOffset == INDEX_NONE)
530       Операция — ++TotalNumScaleKeys
531       Операция — ++NumScaleTracksWithOneKey
533     Иначе
535       Объявляет — const int32 Header = *((int32*)(CompressedData.CompressedByteStream.GetData() + ScaleOffset));
537       Объявляет — int32 KeyFormat;
538       Объявляет — int32 FormatFlags;
539       Объявляет — int32 TrackBytesPerKey;
540       Объявляет — int32 TrackFixedBytes;
541       Объявляет — int32 NumKeys;
543       Вызывает FAnimationCompression_PerTrackUtils::DecomposeHeader(Header, /*OUT*/ KeyFormat, /*OUT*/ NumKeys, /*OUT*/ FormatFlags, /*OUT*/ TrackBytesPerKey, /*OUT*/ TrackFixedBytes)
544       Обновляет ScaleKeySize операцией += с TrackBytesPerKey * NumKeys
545       Обновляет TotalScaleKeysThatContributedSize операцией += с NumKeys
546       Обновляет OverheadSize операцией += с TrackFixedBytes
547       Обновляет OverheadSize операцией += с ((FormatFlags & 0x08) != 0) ? NumKeys * KeyFrameLookupSize : 0
549       Обновляет TotalNumScaleKeys операцией += с NumKeys
550       Если (NumKeys <= 1)
552         Операция — ++NumScaleTracksWithOneKey
558   Если (TotalRotKeysThatContributedSize > 0)
560     Записывает в RotationKeySize значение RotationKeySize / TotalRotKeysThatContributedSize
563   Если (TotalTransKeysThatContributedSize > 0)
565     Записывает в TranslationKeySize значение TranslationKeySize / TotalTransKeysThatContributedSize
568   Если (TotalScaleKeysThatContributedSize > 0)
570     Записывает в ScaleKeySize значение ScaleKeySize / TotalScaleKeysThatContributedSize
```

<a id="sym-1313423"></a>

## AnimationFormat_SetInterfaceLinks

Source/Runtime/Engine/Private/Animation/AnimEncoding.cpp, строка 581 · function

```
void AnimationFormat_SetInterfaceLinks(CompressedDataType & CompressedData)
```

AST · строки 581–764

```
583 Записывает в CompressedData.TranslationCodec значение NULL
584 Записывает в CompressedData.RotationCodec значение NULL
585 Записывает в CompressedData.ScaleCodec значение NULL
587 Если (CompressedData.KeyEncodingFormat == AKF_ConstantKeyLerp)
589   Объявляет — static AEFConstantKeyLerp<ACF_None> AEFConstantKeyLerp_None;
590   Объявляет — static AEFConstantKeyLerp<ACF_Float96NoW> AEFConstantKeyLerp_Float96NoW;
591   Объявляет — static AEFConstantKeyLerp<ACF_Fixed48NoW> AEFConstantKeyLerp_Fixed48NoW;
592   Объявляет — static AEFConstantKeyLerp<ACF_IntervalFixed32NoW> AEFConstantKeyLerp_IntervalFixed32NoW;
593   Объявляет — static AEFConstantKeyLerp<ACF_Fixed32NoW> AEFConstantKeyLerp_Fixed32NoW;
594   Объявляет — static AEFConstantKeyLerp<ACF_Float32NoW> AEFConstantKeyLerp_Float32NoW;
595   Объявляет — static AEFConstantKeyLerp<ACF_Identity> AEFConstantKeyLerp_Identity;
598   Выбор ветви — switch(CompressedData.TranslationCompressionFormat)
600     Ветка ACF_None
601       Записывает в CompressedData.TranslationCodec значение &AEFConstantKeyLerp_None
602       Выходит из ближайшего цикла или switch — break;
603     Ветка ACF_Float96NoW
604       Записывает в CompressedData.TranslationCodec значение &AEFConstantKeyLerp_Float96NoW
605       Выходит из ближайшего цикла или switch — break;
606     Ветка ACF_IntervalFixed32NoW
607       Записывает в CompressedData.TranslationCodec значение &AEFConstantKeyLerp_IntervalFixed32NoW
608       Выходит из ближайшего цикла или switch — break;
609     Ветка ACF_Identity
610       Записывает в CompressedData.TranslationCodec значение &AEFConstantKeyLerp_Identity
611       Выходит из ближайшего цикла или switch — break;
613     Ветка default
614       Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported translation compression", (int32)CompressedData.TranslationCompressionFormat )
615   Операция — ;
618   Выбор ветви — switch(CompressedData.RotationCompressionFormat)
620     Ветка ACF_None
621       Записывает в CompressedData.RotationCodec значение &AEFConstantKeyLerp_None
622       Выходит из ближайшего цикла или switch — break;
623     Ветка ACF_Float96NoW
624       Записывает в CompressedData.RotationCodec значение &AEFConstantKeyLerp_Float96NoW
625       Выходит из ближайшего цикла или switch — break;
626     Ветка ACF_Fixed48NoW
627       Записывает в CompressedData.RotationCodec значение &AEFConstantKeyLerp_Fixed48NoW
628       Выходит из ближайшего цикла или switch — break;
629     Ветка ACF_IntervalFixed32NoW
630       Записывает в CompressedData.RotationCodec значение &AEFConstantKeyLerp_IntervalFixed32NoW
631       Выходит из ближайшего цикла или switch — break;
632     Ветка ACF_Fixed32NoW
633       Записывает в CompressedData.RotationCodec значение &AEFConstantKeyLerp_Fixed32NoW
634       Выходит из ближайшего цикла или switch — break;
635     Ветка ACF_Float32NoW
636       Записывает в CompressedData.RotationCodec значение &AEFConstantKeyLerp_Float32NoW
637       Выходит из ближайшего цикла или switch — break;
638     Ветка ACF_Identity
639       Записывает в CompressedData.RotationCodec значение &AEFConstantKeyLerp_Identity
640       Выходит из ближайшего цикла или switch — break;
642     Ветка default
643       Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported rotation compression", (int32)CompressedData.RotationCompressionFormat )
644   Операция — ;
647   Выбор ветви — switch(CompressedData.ScaleCompressionFormat)
649     Ветка ACF_None
650       Записывает в CompressedData.ScaleCodec значение &AEFConstantKeyLerp_None
651       Выходит из ближайшего цикла или switch — break;
652     Ветка ACF_Float96NoW
653       Записывает в CompressedData.ScaleCodec значение &AEFConstantKeyLerp_Float96NoW
654       Выходит из ближайшего цикла или switch — break;
655     Ветка ACF_IntervalFixed32NoW
656       Записывает в CompressedData.ScaleCodec значение &AEFConstantKeyLerp_IntervalFixed32NoW
657       Выходит из ближайшего цикла или switch — break;
658     Ветка ACF_Identity
659       Записывает в CompressedData.ScaleCodec значение &AEFConstantKeyLerp_Identity
660       Выходит из ближайшего цикла или switch — break;
662     Ветка default
663       Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported Scale compression", (int32)CompressedData.ScaleCompressionFormat )
664   Операция — ;
666 Иначе
666   Если (CompressedData.KeyEncodingFormat == AKF_VariableKeyLerp)
668     Объявляет — static AEFVariableKeyLerp<ACF_None> AEFVariableKeyLerp_None;
669     Объявляет — static AEFVariableKeyLerp<ACF_Float96NoW> AEFVariableKeyLerp_Float96NoW;
670     Объявляет — static AEFVariableKeyLerp<ACF_Fixed48NoW> AEFVariableKeyLerp_Fixed48NoW;
671     Объявляет — static AEFVariableKeyLerp<ACF_IntervalFixed32NoW> AEFVariableKeyLerp_IntervalFixed32NoW;
672     Объявляет — static AEFVariableKeyLerp<ACF_Fixed32NoW> AEFVariableKeyLerp_Fixed32NoW;
673     Объявляет — static AEFVariableKeyLerp<ACF_Float32NoW> AEFVariableKeyLerp_Float32NoW;
674     Объявляет — static AEFVariableKeyLerp<ACF_Identity> AEFVariableKeyLerp_Identity;
677     Выбор ветви — switch(CompressedData.TranslationCompressionFormat)
679       Ветка ACF_None
680         Записывает в CompressedData.TranslationCodec значение &AEFVariableKeyLerp_None
681         Выходит из ближайшего цикла или switch — break;
682       Ветка ACF_Float96NoW
683         Записывает в CompressedData.TranslationCodec значение &AEFVariableKeyLerp_Float96NoW
684         Выходит из ближайшего цикла или switch — break;
685       Ветка ACF_IntervalFixed32NoW
686         Записывает в CompressedData.TranslationCodec значение &AEFVariableKeyLerp_IntervalFixed32NoW
687         Выходит из ближайшего цикла или switch — break;
688       Ветка ACF_Identity
689         Записывает в CompressedData.TranslationCodec значение &AEFVariableKeyLerp_Identity
690         Выходит из ближайшего цикла или switch — break;
692       Ветка default
693         Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported translation compression", (int32)CompressedData.TranslationCompressionFormat )
694     Операция — ;
697     Выбор ветви — switch(CompressedData.RotationCompressionFormat)
699       Ветка ACF_None
700         Записывает в CompressedData.RotationCodec значение &AEFVariableKeyLerp_None
701         Выходит из ближайшего цикла или switch — break;
702       Ветка ACF_Float96NoW
703         Записывает в CompressedData.RotationCodec значение &AEFVariableKeyLerp_Float96NoW
704         Выходит из ближайшего цикла или switch — break;
705       Ветка ACF_Fixed48NoW
706         Записывает в CompressedData.RotationCodec значение &AEFVariableKeyLerp_Fixed48NoW
707         Выходит из ближайшего цикла или switch — break;
708       Ветка ACF_IntervalFixed32NoW
709         Записывает в CompressedData.RotationCodec значение &AEFVariableKeyLerp_IntervalFixed32NoW
710         Выходит из ближайшего цикла или switch — break;
711       Ветка ACF_Fixed32NoW
712         Записывает в CompressedData.RotationCodec значение &AEFVariableKeyLerp_Fixed32NoW
713         Выходит из ближайшего цикла или switch — break;
714       Ветка ACF_Float32NoW
715         Записывает в CompressedData.RotationCodec значение &AEFVariableKeyLerp_Float32NoW
716         Выходит из ближайшего цикла или switch — break;
717       Ветка ACF_Identity
718         Записывает в CompressedData.RotationCodec значение &AEFVariableKeyLerp_Identity
719         Выходит из ближайшего цикла или switch — break;
721       Ветка default
722         Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported rotation compression", (int32)CompressedData.RotationCompressionFormat )
723     Операция — ;
726     Выбор ветви — switch(CompressedData.ScaleCompressionFormat)
728       Ветка ACF_None
729         Записывает в CompressedData.ScaleCodec значение &AEFVariableKeyLerp_None
730         Выходит из ближайшего цикла или switch — break;
731       Ветка ACF_Float96NoW
732         Записывает в CompressedData.ScaleCodec значение &AEFVariableKeyLerp_Float96NoW
733         Выходит из ближайшего цикла или switch — break;
734       Ветка ACF_IntervalFixed32NoW
735         Записывает в CompressedData.ScaleCodec значение &AEFVariableKeyLerp_IntervalFixed32NoW
736         Выходит из ближайшего цикла или switch — break;
737       Ветка ACF_Identity
738         Записывает в CompressedData.ScaleCodec значение &AEFVariableKeyLerp_Identity
739         Выходит из ближайшего цикла или switch — break;
741       Ветка default
742         Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported Scale compression", (int32)CompressedData.ScaleCompressionFormat )
743     Операция — ;
745   Иначе
745     Если (CompressedData.KeyEncodingFormat == AKF_PerTrackCompression)
747       Объявляет — static AEFPerTrackCompressionCodec StaticCodec;
749       Записывает в CompressedData.RotationCodec значение &StaticCodec
750       Записывает в CompressedData.TranslationCodec значение &StaticCodec
751       Записывает в CompressedData.ScaleCodec значение &StaticCodec
753       Вызывает check(CompressedData.RotationCompressionFormat == ACF_Identity)
754       Вызывает check(CompressedData.TranslationCompressionFormat == ACF_Identity)
760     Иначе
762       Вызывает UE_LOGF(LogAnimationCompression, Fatal, "%i: unknown or unsupported animation format", (int32)CompressedData.KeyEncodingFormat )
```

<a id="sym-1313424"></a>

## AEFConstantKeyLerpShared::ByteSwapRotationIn

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 37 · function

```
void AEFConstantKeyLerpShared::ByteSwapRotationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 37–65

```
44 Объявляет — const int32 EffectiveFormat = (NumKeys == 1) ? ACF_Float96NoW : (int32)CompressedData.RotationCompressionFormat;
45 Объявляет — const int32 KeyComponentSize = CompressedRotationStrides[EffectiveFormat];
46 Объявляет — const int32 KeyNumComponents = CompressedRotationNum[EffectiveFormat];
49 Если (EffectiveFormat == ACF_IntervalFixed32NoW)
51   Цикл — for (int32 i = 0; i < 6; ++i)
53     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, sizeof(float))
58 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
60   Цикл — for (int32 i = 0; i < KeyNumComponents; ++i)
62     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, KeyComponentSize)
```

<a id="sym-1313425"></a>

## AEFConstantKeyLerpShared::ByteSwapTranslationIn

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 75 · function

```
void AEFConstantKeyLerpShared::ByteSwapTranslationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 75–103

```
82 Объявляет — const int32 EffectiveFormat = (NumKeys == 1) ? ACF_None : (int32) CompressedData.TranslationCompressionFormat;
83 Объявляет — const int32 KeyComponentSize = CompressedTranslationStrides[EffectiveFormat];
84 Объявляет — const int32 KeyNumComponents = CompressedTranslationNum[EffectiveFormat];
87 Если (EffectiveFormat == ACF_IntervalFixed32NoW)
89   Цикл — for (int32 i = 0; i < 6; ++i)
91     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, sizeof(float))
96 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
98   Цикл — for (int32 i = 0; i < KeyNumComponents; ++i)
100     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, KeyComponentSize)
```

<a id="sym-1313426"></a>

## AEFConstantKeyLerpShared::ByteSwapScaleIn

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 113 · function

```
void AEFConstantKeyLerpShared::ByteSwapScaleIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 113–141

```
120 Объявляет — const int32 EffectiveFormat = (NumKeys == 1) ? ACF_None : (int32)CompressedData.ScaleCompressionFormat;
121 Объявляет — const int32 KeyComponentSize = CompressedScaleStrides[EffectiveFormat];
122 Объявляет — const int32 KeyNumComponents = CompressedScaleNum[EffectiveFormat];
125 Если (EffectiveFormat == ACF_IntervalFixed32NoW)
127   Цикл — for (int32 i = 0; i < 6; ++i)
129     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, sizeof(float))
134 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
136   Цикл — for (int32 i = 0; i < KeyNumComponents; ++i)
138     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, KeyComponentSize)
```

<a id="sym-1313427"></a>

## AEFConstantKeyLerpShared::ByteSwapRotationOut

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 150 · function

```
void AEFConstantKeyLerpShared::ByteSwapRotationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 150–178

```
157 Объявляет — const int32 EffectiveFormat = (NumKeys == 1) ? ACF_Float96NoW : (int32) CompressedData.RotationCompressionFormat;
158 Объявляет — const int32 KeyComponentSize = CompressedRotationStrides[EffectiveFormat];
159 Объявляет — const int32 KeyNumComponents = CompressedRotationNum[EffectiveFormat];
162 Если (EffectiveFormat == ACF_IntervalFixed32NoW)
164   Цикл — for (int32 i = 0; i < 6; ++i)
166     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, sizeof(float))
171 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
173   Цикл — for (int32 i = 0; i < KeyNumComponents; ++i)
175     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, KeyComponentSize)
```

<a id="sym-1313428"></a>

## AEFConstantKeyLerpShared::ByteSwapTranslationOut

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 188 · function

```
void AEFConstantKeyLerpShared::ByteSwapTranslationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 188–216

```
195 Объявляет — const int32 EffectiveFormat = (NumKeys == 1) ? ACF_None : (int32) CompressedData.TranslationCompressionFormat;
196 Объявляет — const int32 KeyComponentSize = CompressedTranslationStrides[EffectiveFormat];
197 Объявляет — const int32 KeyNumComponents = CompressedTranslationNum[EffectiveFormat];
200 Если (EffectiveFormat == ACF_IntervalFixed32NoW)
202   Цикл — for (int32 i = 0; i < 6; ++i)
204     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, sizeof(float))
209 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
211   Цикл — for (int32 i = 0; i < KeyNumComponents; ++i)
213     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, KeyComponentSize)
```

<a id="sym-1313429"></a>

## AEFConstantKeyLerpShared::ByteSwapScaleOut

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 226 · function

```
void AEFConstantKeyLerpShared::ByteSwapScaleOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 226–254

```
233 Объявляет — const int32 EffectiveFormat = (NumKeys == 1) ? ACF_None : (int32) CompressedData.ScaleCompressionFormat;
234 Объявляет — const int32 KeyComponentSize = CompressedScaleStrides[EffectiveFormat];
235 Объявляет — const int32 KeyNumComponents = CompressedScaleNum[EffectiveFormat];
238 Если (EffectiveFormat == ACF_IntervalFixed32NoW)
240   Цикл — for (int32 i = 0; i < 6; ++i)
242     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, sizeof(float))
247 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
249   Цикл — for (int32 i = 0; i < KeyNumComponents; ++i)
251     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, KeyComponentSize)
```

<a id="sym-1313430"></a>

## AEFConstantKeyLerp::GetPoseRotations

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 266 · function

```
void AEFConstantKeyLerp::GetPoseRotations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 266–314

```
271 Объявляет — const int32 PairCount = DesiredPairs.Num();
273 Если (PairCount == 0)
275   Завершает вызов без значения
278 Если (bAnim_ConstantKeyLerp_ISPC_Enabled)
280   Ветка препроцессора — #if INTEL_ISPC
281     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData); AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes()); ispc::GetConstantKeyLerpPoseRotations( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), AnimData.CompressedTrackOffsets.GetData(), AnimData.CompressedByteStream.GetData(), DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, FORMAT, PairCount); }
301 Иначе
303   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
305     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
306     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
307     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
308     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
311     Вызывает AEFConstantKeyLerp<FORMAT>::GetBoneAtomRotation(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313431"></a>

## AEFConstantKeyLerp::GetPoseTranslations

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 324 · function

```
void AEFConstantKeyLerp::GetPoseTranslations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 324–388

```
329 Объявляет — const int32 PairCount = DesiredPairs.Num();
331 Если (PairCount == 0)
333   Завершает вызов без значения
336 Если (bAnim_ConstantKeyLerp_ISPC_Enabled)
338   Ветка препроцессора — #if INTEL_ISPC
339     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData); AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes()); ispc::GetConstantKeyLerpPoseTranslations( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), AnimData.CompressedTrackOffsets.GetData(), AnimData.CompressedByteStream.GetData(), DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, FORMAT, PairCount); }
359 Иначе
363   Вызывает FPlatformMisc::Prefetch(&(DesiredPairs[0]))
364   Объявляет — const int32 PrefetchCount = FMath::Min(PairCount, 1);
365   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
367     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
368     Вызывает FPlatformMisc::Prefetch(Atoms.GetData() + Pair.AtomIndex)
371   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
373     Объявляет — int32 PrefetchIndex = PairIndex + PrefetchCount;
374     Если (PrefetchIndex < PairCount)
376       Вызывает FPlatformMisc::Prefetch(Atoms.GetData() + DesiredPairs[PrefetchIndex].AtomIndex)
379     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
380     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
381     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
382     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
385     Вызывает AEFConstantKeyLerp<FORMAT>::GetBoneAtomTranslation(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313432"></a>

## AEFConstantKeyLerp::GetPoseScales

Source/Runtime/Engine/Private/Animation/AnimEncoding_ConstantKeyLerp.cpp, строка 398 · function

```
void AEFConstantKeyLerp::GetPoseScales(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 398–466

```
403 Объявляет — const int32 PairCount = DesiredPairs.Num();
405 Если (PairCount == 0)
407   Завершает вызов без значения
410 Если (bAnim_ConstantKeyLerp_ISPC_Enabled)
412   Ветка препроцессора — #if INTEL_ISPC
413     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData)
417     Объявляет — const TArrayView<int32> ScaleOffsets = AnimData.CompressedScaleOffsets.OffsetData;
418     Объявляет — const int32 StripSize = AnimData.CompressedScaleOffsets.StripSize;
420     Вызывает AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes())
423     Вызывает ispc::GetConstantKeyLerpPoseScales( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), ScaleOffsets.GetData(), StripSize, AnimData.CompressedByteStream.GetData(), DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, FORMAT, PairCount)
434     Фрагмент с неоднозначным синтаксисом — }
434     Операция — ;
437 Иначе
441   Вызывает FPlatformMisc::Prefetch(&(DesiredPairs[0]))
442   Объявляет — const int32 PrefetchCount = FMath::Min(PairCount, 1);
443   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
445     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
446     Вызывает FPlatformMisc::Prefetch(Atoms.GetData() + Pair.AtomIndex)
449   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
451     Объявляет — int32 PrefetchIndex = PairIndex + PrefetchCount;
452     Если (PrefetchIndex < PairCount)
454       Вызывает FPlatformMisc::Prefetch(Atoms.GetData() + DesiredPairs[PrefetchIndex].AtomIndex)
457     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
458     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
459     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
460     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
463     Вызывает AEFConstantKeyLerp<FORMAT>::GetBoneAtomScale(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313433"></a>

## DecompressSingleTrackTranslationVectorized

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 114 · function

```
VectorRegister DecompressSingleTrackTranslationVectorized(int32 Format,int32 FormatFlags,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 114–165

```
116 Если ( Format == ACF_Float96NoW )
118   Объявляет — const VectorRegister KeyJumbled = VectorLoadNPlusOneUnalignedBytes(KeyData, Float96KeyBytesMinusOne[FormatFlags]);
119   Объявляет — const VectorRegister XYZ = VectorPermute(KeyJumbled, VectorZero(), Trans96OptionalFormatPermMasks[FormatFlags & 7]);
121   Возвращает XYZ
123 Иначе
123   Если (Format == ACF_Fixed48NoW)
125     Объявляет — const VectorRegister KeyJumbled = VectorLoadNPlusOneUnalignedBytes(KeyData, Fixed48KeyBytesMinusOne[FormatFlags]);
126     Объявляет — const VectorRegister Key = VectorPermute(KeyJumbled, DecompressPTCTransConstants, Fix48FormatPermMasks[FormatFlags & 7]);
127     Объявляет — const VectorRegister FPKey = VectorUitof(Key);
129     Объявляет — const VectorRegister BiasedData = VectorAdd(FPKey, BiasTransData);
131     Объявляет — const VectorRegister XYZ = BiasedData;
133     Возвращает XYZ
135   Иначе
135     Если (Format == ACF_IntervalFixed32NoW)
137       Объявляет — const float* RESTRICT SourceBounds = (float*)TopOfStream;
139       Объявляет — float Mins[3] = {0.0f, 0.0f, 0.0f};
140       Объявляет — float Ranges[3] = {0.0f, 0.0f, 0.0f};
142       Если (FormatFlags & 1)
144         Записывает в Mins[0] значение *SourceBounds++
145         Записывает в Ranges[0] значение *SourceBounds++
147       Если (FormatFlags & 2)
149         Записывает в Mins[1] значение *SourceBounds++
150         Записывает в Ranges[1] значение *SourceBounds++
152       Если (FormatFlags & 4)
154         Записывает в Mins[2] значение *SourceBounds++
155         Записывает в Ranges[2] значение *SourceBounds++
159       Объявляет — FVector Out;
160       Вызывает ((FVectorIntervalFixed32NoW*)KeyData)->ToVector(Out, Mins, Ranges)
161       Возвращает VectorLoadAligned(&Out)
164 Возвращает VectorZero()
```

<a id="sym-1313434"></a>

## DecompressSingleTrackScaleVectorized

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 168 · function

```
VectorRegister DecompressSingleTrackScaleVectorized(int32 Format,int32 FormatFlags,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 168–219

```
170 Если ( Format == ACF_Float96NoW )
172   Объявляет — const VectorRegister KeyJumbled = VectorLoadNPlusOneUnalignedBytes(KeyData, Float96KeyBytesMinusOne[FormatFlags]);
173   Объявляет — const VectorRegister XYZ = VectorPermute(KeyJumbled, VectorZero(), Trans96OptionalFormatPermMasks[FormatFlags & 7]);
175   Возвращает XYZ
177 Иначе
177   Если (Format == ACF_Fixed48NoW)
179     Объявляет — const VectorRegister KeyJumbled = VectorLoadNPlusOneUnalignedBytes(KeyData, Fixed48KeyBytesMinusOne[FormatFlags]);
180     Объявляет — const VectorRegister Key = VectorPermute(KeyJumbled, DecompressPTCTransConstants, Fix48FormatPermMasks[FormatFlags & 7]);
181     Объявляет — const VectorRegister FPKey = VectorUitof(Key);
183     Объявляет — const VectorRegister BiasedData = VectorAdd(FPKey, BiasTransData);
185     Объявляет — const VectorRegister XYZ = BiasedData;
187     Возвращает XYZ
189   Иначе
189     Если (Format == ACF_IntervalFixed32NoW)
191       Объявляет — const float* RESTRICT SourceBounds = (float*)TopOfStream;
193       Объявляет — float Mins[3] = {0.0f, 0.0f, 0.0f};
194       Объявляет — float Ranges[3] = {0.0f, 0.0f, 0.0f};
196       Если (FormatFlags & 1)
198         Записывает в Mins[0] значение *SourceBounds++
199         Записывает в Ranges[0] значение *SourceBounds++
201       Если (FormatFlags & 2)
203         Записывает в Mins[1] значение *SourceBounds++
204         Записывает в Ranges[1] значение *SourceBounds++
206       Если (FormatFlags & 4)
208         Записывает в Mins[2] значение *SourceBounds++
209         Записывает в Ranges[2] значение *SourceBounds++
213       Объявляет — FVector Out;
214       Вызывает ((FVectorIntervalFixed32NoW*)KeyData)->ToVector(Out, Mins, Ranges)
215       Возвращает VectorLoadAligned(&Out)
218 Возвращает VectorZero()
```

<a id="sym-1313435"></a>

## DecompressSingleTrackRotationVectorized

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 222 · function

```
VectorRegister DecompressSingleTrackRotationVectorized(int32 Format,int32 FormatFlags,const uint8 * RESTRICT TopOfStream,const uint8 * RESTRICT KeyData)
```

AST с фрагментами · строки 222–299

```
224 Если (Format == ACF_Fixed48NoW)
226   Объявляет — const VectorRegister KeyJumbled = VectorLoadNPlusOneUnalignedBytes(KeyData, Fixed48KeyBytesMinusOne[FormatFlags]);
227   Объявляет — const VectorRegister Key = VectorPermute(KeyJumbled, DecompressPTCConstants, Fix48FormatPermMasks[FormatFlags & 7]);
228   Объявляет — const VectorRegister FPKey = VectorUitof(Key);
230   Объявляет — const VectorRegister BiasedData = VectorAdd(FPKey, BiasFix48Data);
231   Объявляет — const VectorRegister XYZ = VectorMultiply(BiasedData, ScaleRotData);
232   Объявляет — const VectorRegister LengthSquared = VectorDot3(XYZ, XYZ);
234   Объявляет — const VectorRegister WSquared = VectorSubtract(VectorOne(), LengthSquared);
235   Объявляет — const VectorRegister WSquaredSqrt = VectorReciprocal(VectorReciprocalSqrt(WSquared));
236   Объявляет — const VectorRegister WWWW = VectorSelect(VectorCompareGT(WSquared, VectorZero()), WSquaredSqrt, VectorZero());
238   Объявляет — const VectorRegister XYZW = VectorMergeVecXYZ_VecW(XYZ, WWWW);
240   Возвращает XYZW
242 Иначе
242   Если (Format == ACF_Float96NoW)
244     Объявляет — const VectorRegister XYZ = VectorLoadFloat3(KeyData);
245     Объявляет — const VectorRegister LengthSquared = VectorDot3(XYZ, XYZ);
247     Объявляет — const VectorRegister WSquared = VectorSubtract(VectorOne(), LengthSquared);
248     Объявляет — const VectorRegister WSquaredSqrt = VectorReciprocal(VectorReciprocalSqrt(WSquared));
249     Объявляет — const VectorRegister WWWW = VectorSelect(VectorCompareGT(WSquared, VectorZero()), WSquaredSqrt, VectorZero());
251     Объявляет — const VectorRegister XYZW = VectorMergeVecXYZ_VecW(XYZ, WWWW);
253     Возвращает XYZW
255   Иначе
255     Если ( Format == ACF_IntervalFixed32NoW )
257       Объявляет — const float* RESTRICT SourceBounds = (float*)TopOfStream;
259       Объявляет — float Mins[3] = {0.0f, 0.0f, 0.0f};
260       Объявляет — float Ranges[3] = {0.0f, 0.0f, 0.0f};
262       Если (FormatFlags & 1)
264         Записывает в Mins[0] значение *SourceBounds++
265         Записывает в Ranges[0] значение *SourceBounds++
267       Если (FormatFlags & 2)
269         Записывает в Mins[1] значение *SourceBounds++
270         Записывает в Ranges[1] значение *SourceBounds++
272       Если (FormatFlags & 4)
274         Записывает в Mins[2] значение *SourceBounds++
275         Записывает в Ranges[2] значение *SourceBounds++
279       Объявляет — FQuat Out;
280       Вызывает ((FQuatIntervalFixed32NoW*)KeyData)->ToQuat( Out, Mins, Ranges )
281       Возвращает VectorLoadAligned(&Out)
283     Иначе
283       Если ( Format == ACF_Float32NoW )
286         Объявляет — FQuat Out;
287         Вызывает ((FQuatFloat32NoW*)KeyData)->ToQuat( Out )
288         Возвращает VectorLoadAligned(&Out)
290       Иначе
290         Если (Format == ACF_Fixed32NoW)
293           Объявляет — FQuat Out;
294           Вызывает ((FQuatFixed32NoW*)KeyData)->ToQuat(Out)
295           Возвращает VectorLoadAligned(&Out)
298 Возвращает VectorLoadAligned(&(FQuat::Identity))
```

<a id="sym-1313436"></a>

## AEFPerTrackCompressionCodec::ByteSwapOneTrack

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 304 · function

```
void AEFPerTrackCompressionCodec::ByteSwapOneTrack(FUECompressedAnimData & CompressedData,TArchive & MemoryStream,int32 BufferStart,int32 Offset)
```

AST · строки 304–366

```
307 Если (Offset != INDEX_NONE)
309   Вызывает checkSlow( (Offset % 4) == 0 && "CompressedByteStream not aligned to four bytes" )
311   Вызывает MemoryStream.Seek(BufferStart+Offset)
313   Объявляет — uint8* TrackData = CompressedData.CompressedByteStream.GetData() + Offset;
316   Вызывает AC_UnalignedSwap(MemoryStream, TrackData, sizeof(int32))
318   Объявляет — const int32 Header = *(reinterpret_cast<int32*>(TrackData - sizeof(int32)));
321   Объявляет — int32 KeyFormat;
322   Объявляет — int32 NumKeys;
323   Объявляет — int32 FormatFlags;
324   Вызывает FAnimationCompression_PerTrackUtils::DecomposeHeader(Header, /*OUT*/ KeyFormat, /*OUT*/ NumKeys, /*OUT*/ FormatFlags)
326   Объявляет — int32 FixedComponentSize = 0;
327   Объявляет — int32 FixedComponentCount = 0;
328   Объявляет — int32 KeyComponentSize = 0;
329   Объявляет — int32 KeyComponentCount = 0;
330   Вызывает FAnimationCompression_PerTrackUtils::GetAllSizesFromFormat(KeyFormat, FormatFlags, /*OUT*/ KeyComponentCount, /*OUT*/ KeyComponentSize, /*OUT*/ FixedComponentCount, /*OUT*/ FixedComponentSize)
332   Вызывает check(FixedComponentSize != 0)
333   Вызывает check(KeyComponentSize != 0)
336   Цикл — for (int32 i = 0; i < FixedComponentCount; ++i)
338     Вызывает AC_UnalignedSwap(MemoryStream, TrackData, FixedComponentSize)
342   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
344     Цикл — for (int32 i = 0; i < KeyComponentCount; ++i)
346       Вызывает AC_UnalignedSwap(MemoryStream, TrackData, KeyComponentSize)
351   Если ((FormatFlags & 0x8) != 0)
354     Вызывает PreservePadding(TrackData, MemoryStream)
356     Объявляет — const int32 FrameTableEntrySize = (CompressedData.CompressedNumberOfKeys <= 0xFF) ? sizeof(uint8) : sizeof(uint16);
357     Цикл — for (int32 i = 0; i < NumKeys; ++i)
359       Вызывает AC_UnalignedSwap(MemoryStream, TrackData, FrameTableEntrySize)
364   Вызывает PreservePadding(TrackData, MemoryStream)
```

<a id="sym-1313437"></a>

## AEFPerTrackCompressionCodec::PreservePadding

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 378 · function

```
void AEFPerTrackCompressionCodec::PreservePadding(uint8 * & TrackData,FMemoryArchive & MemoryStream)
```

AST · строки 378–398

```
381 Объявляет — const PTRINT ByteStreamLoc = (PTRINT) TrackData;
382 Объявляет — const int32 PadCount = static_cast<int32>( Align(ByteStreamLoc, 4) - ByteStreamLoc );
383 Если (MemoryStream.IsSaving())
385   Объявляет — const uint8 PadSentinel = 85;
387   Цикл — for (int32 PadByteIndex = 0; PadByteIndex < PadCount; ++PadByteIndex)
389     Вызывает MemoryStream.Serialize( (void*)&PadSentinel, sizeof(uint8) )
391   Обновляет TrackData операцией += с PadCount
393 Иначе
395   Вызывает MemoryStream.Serialize(TrackData, PadCount)
396   Обновляет TrackData операцией += с PadCount
```

<a id="sym-1313438"></a>

## AEFPerTrackCompressionCodec::ByteSwapIn

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 406 · function

```
void AEFPerTrackCompressionCodec::ByteSwapIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader)
```

AST · строки 406–432

```
410 Объявляет — const int64 BufferStart = MemoryReader.Tell();
411 Объявляет — int64 OriginalNumBytes = MemoryReader.TotalSize() - BufferStart;
412 Вызывает check(OriginalNumBytes < INT_MAX)
413 Объявляет — int32 OriginalNumBytes32 = (int32)OriginalNumBytes;
414 Вызывает check(CompressedData.CompressedByteStream.Num() == OriginalNumBytes)
416 Объявляет — const int32 NumTracks = CompressedData.CompressedTrackOffsets.Num() / 2;
417 Объявляет — const bool bHasScaleData = CompressedData.CompressedScaleOffsets.IsValid();
419 Цикл — for ( int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex )
421   Объявляет — const int32 OffsetTrans = CompressedData.CompressedTrackOffsets[TrackIndex*2+0];
422   Вызывает ByteSwapOneTrack(CompressedData, MemoryReader, BufferStart, OffsetTrans)
424   Объявляет — const int32 OffsetRot = CompressedData.CompressedTrackOffsets[TrackIndex*2+1];
425   Вызывает ByteSwapOneTrack(CompressedData, MemoryReader, BufferStart, OffsetRot)
426   Если (bHasScaleData)
428     Объявляет — const int32 OffsetScale = CompressedData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 0);
429     Вызывает ByteSwapOneTrack(CompressedData, MemoryReader, BufferStart, OffsetScale)
```

<a id="sym-1313439"></a>

## AEFPerTrackCompressionCodec::ByteSwapOut

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 442 · function

```
void AEFPerTrackCompressionCodec::ByteSwapOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter)
```

AST · строки 442–464

```
446 Объявляет — const int32 BufferStart = MemoryWriter.Tell();
448 Объявляет — const int32 NumTracks = CompressedData.CompressedTrackOffsets.Num() / 2;
449 Объявляет — const bool bHasScaleData = CompressedData.CompressedScaleOffsets.IsValid();
450 Цикл — for ( int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex )
452   Объявляет — const int32 OffsetTrans = CompressedData.CompressedTrackOffsets[TrackIndex*2+0];
453   Вызывает ByteSwapOneTrack(CompressedData, MemoryWriter, BufferStart, OffsetTrans)
455   Объявляет — const int32 OffsetRot = CompressedData.CompressedTrackOffsets[TrackIndex*2+1];
456   Вызывает ByteSwapOneTrack(CompressedData, MemoryWriter, BufferStart, OffsetRot)
458   Если (bHasScaleData)
460     Объявляет — const int32 OffsetScale = CompressedData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 0);
461     Вызывает ByteSwapOneTrack(CompressedData, MemoryWriter, BufferStart, OffsetScale)
```

<a id="sym-1313440"></a>

## AEFPerTrackCompressionCodec::GetBoneAtomRotation

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 467 · function

```
void AEFPerTrackCompressionCodec::GetBoneAtomRotation(FTransform & OutAtom,FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 467–552

```
472 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
473 Объявляет — const int32* RESTRICT TrackOffsetData = AnimData.CompressedTrackOffsets.GetData() + (TrackIndex * 2);
474 Объявляет — const int32 RotKeysOffset = TrackOffsetData[1];
476 Если (RotKeysOffset != INDEX_NONE)
478   Объявляет — const uint8* RESTRICT TrackData = AnimData.CompressedByteStream.GetData() + RotKeysOffset + 4;
479   Объявляет — const int32 Header = *((int32*)(AnimData.CompressedByteStream.GetData() + RotKeysOffset));
481   Объявляет — int32 KeyFormat;
482   Объявляет — int32 NumKeys;
483   Объявляет — int32 FormatFlags;
484   Объявляет — int32 BytesPerKey;
485   Объявляет — int32 FixedBytes;
486   Вызывает FAnimationCompression_PerTrackUtils::DecomposeHeader(Header, /*OUT*/ KeyFormat, /*OUT*/ NumKeys, /*OUT*/ FormatFlags, /*OUT*/BytesPerKey, /*OUT*/ FixedBytes)
489   Объявляет — int32 Index0 = 0;
490   Объявляет — int32 Index1 = 0;
493   Объявляет — volatile float Alpha = 0.0f;
495   Если (NumKeys > 1)
497     Если ((FormatFlags & 0x8) == 0)
499       Записывает в Alpha значение TimeToIndex(DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), NumKeys, DecompContext.Interpolation, Index0, Index1)
501     Иначе
503       Объявляет — const uint8* RESTRICT FrameTable = Align(TrackData + FixedBytes + BytesPerKey * NumKeys, 4);
504       Записывает в Alpha значение TimeToIndex(DecompContext.Interpolation, AnimData.CompressedNumberOfKeys, FrameTable, DecompContext.GetRelativePosition(), NumKeys, Index0, Index1)
509   Объявляет — const uint8* RESTRICT KeyData0 = TrackData + FixedBytes + (Index0 * BytesPerKey);
511   Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
512     Объявляет — const VectorRegister R0 = DecompressSingleTrackRotationVectorized(KeyFormat, FormatFlags, TrackData, KeyData0);
513     Ветка препроцессора — #else
514       Объявляет — FQuat4f R0;
515       Вызывает FAnimationCompression_PerTrackUtils::DecompressRotation(KeyFormat, FormatFlags, R0, TrackData, KeyData0)
519   Если (Index0 != Index1)
521     Объявляет — const uint8* RESTRICT KeyData1 = TrackData + FixedBytes + (Index1 * BytesPerKey);
523     Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
524       Объявляет — ScalarRegister VAlpha(static_cast<float>(Alpha));
526       Объявляет — const VectorRegister R1 = DecompressSingleTrackRotationVectorized(KeyFormat, FormatFlags, TrackData, KeyData1);
528       Объявляет — const VectorRegister BlendedQuat = VectorLerpQuat(R0, R1, VAlpha);
529       Объявляет — const VectorRegister BlendedNormalizedQuat = VectorNormalizeQuaternion(BlendedQuat);
530       Вызывает OutAtom.SetRotation(BlendedNormalizedQuat)
531       Ветка препроцессора — #else
532         Объявляет — FQuat4f R1;
533         Вызывает FAnimationCompression_PerTrackUtils::DecompressRotation(KeyFormat, FormatFlags, R1, TrackData, KeyData1)
536         Объявляет — FQuat4f BlendedQuat = FQuat4f::FastLerp(R0, R1, Alpha);
537         Вызывает OutAtom.SetRotation( FQuat(BlendedQuat) )
538         Вызывает OutAtom.NormalizeRotation()
541   Иначе
543     Вызывает OutAtom.SetRotation( FQuat(R0) )
544     Вызывает OutAtom.NormalizeRotation()
547 Иначе
550   Вызывает OutAtom.SetRotation(FQuat::Identity)
```

<a id="sym-1313441"></a>

## AEFPerTrackCompressionCodec::GetBoneAtomTranslation

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 555 · function

```
void AEFPerTrackCompressionCodec::GetBoneAtomTranslation(FTransform & OutAtom,FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 555–642

```
560 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
561 Объявляет — const int32* RESTRICT TrackOffsetData = AnimData.CompressedTrackOffsets.GetData() + (TrackIndex * 2);
562 Объявляет — const int32 PosKeysOffset = TrackOffsetData[0];
564 Если (PosKeysOffset != INDEX_NONE)
566   Объявляет — const uint8* RESTRICT TrackData = AnimData.CompressedByteStream.GetData() + PosKeysOffset + 4;
567   Объявляет — const int32 Header = *((int32*)(AnimData.CompressedByteStream.GetData() + PosKeysOffset));
569   Объявляет — int32 KeyFormat;
570   Объявляет — int32 NumKeys;
571   Объявляет — int32 FormatFlags;
572   Объявляет — int32 BytesPerKey;
573   Объявляет — int32 FixedBytes;
574   Вызывает FAnimationCompression_PerTrackUtils::DecomposeHeader(Header, /*OUT*/ KeyFormat, /*OUT*/ NumKeys, /*OUT*/ FormatFlags, /*OUT*/BytesPerKey, /*OUT*/ FixedBytes)
576   Вызывает checkf(KeyFormat != ACF_None, TEXT("[%s] contians invalid keyformat. NumKeys (%d), FormatFlags (%d), BytesPerKeys (%d), FixedBytes (%d)"), *DecompContext.AnimName.ToString(), NumKeys, FormatFlags, BytesPerKey, FixedBytes)
578   Вызывает checkf(KeyFormat < ACF_MAX, TEXT("[%s] contians invalid keyformat. NumKeys (%d), FormatFlags (%d), BytesPerKeys (%d), FixedBytes (%d), PosKeysOffset (%d), TrackIndex (%d)"), *DecompContext.AnimName.ToString(), NumKeys, FormatFlags, BytesPerKey, FixedBytes, PosKeysOffset, TrackIndex)
580   Объявляет — int32 Index0 = 0;
581   Объявляет — int32 Index1 = 0;
584   Объявляет — volatile float Alpha = 0.0f;
586   Если (NumKeys > 1)
588     Если ((FormatFlags & 0x8) == 0)
590       Записывает в Alpha значение TimeToIndex(DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), NumKeys, DecompContext.Interpolation, Index0, Index1)
592     Иначе
594       Объявляет — const uint8* RESTRICT FrameTable = Align(TrackData + FixedBytes + BytesPerKey * NumKeys, 4);
595       Записывает в Alpha значение TimeToIndex(DecompContext.Interpolation, AnimData.CompressedNumberOfKeys, FrameTable, DecompContext.GetRelativePosition(), NumKeys, Index0, Index1)
600   Объявляет — const uint8* RESTRICT KeyData0 = TrackData + FixedBytes + (Index0 * BytesPerKey);
602   Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
603     Объявляет — const VectorRegister R0 = DecompressSingleTrackTranslationVectorized(KeyFormat, FormatFlags, TrackData, KeyData0);
604     Ветка препроцессора — #else
605       Объявляет — FVector3f R0;
606       Вызывает FAnimationCompression_PerTrackUtils::DecompressTranslation(KeyFormat, FormatFlags, R0, TrackData, KeyData0)
610   Если (Index0 != Index1)
612     Объявляет — const uint8* RESTRICT KeyData1 = TrackData + FixedBytes + (Index1 * BytesPerKey);
614     Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
615       Объявляет — ScalarRegister VAlpha(static_cast<float>(Alpha));
617       Объявляет — const VectorRegister R1 = DecompressSingleTrackTranslationVectorized(KeyFormat, FormatFlags, TrackData, KeyData1);
619       Объявляет — const VectorRegister BlendedTranslation = FMath::Lerp(R0, R1, VAlpha);
620       Вызывает OutAtom.SetTranslation(BlendedTranslation)
621       Ветка препроцессора — #else
622         Объявляет — FVector3f R1;
623         Вызывает FAnimationCompression_PerTrackUtils::DecompressTranslation(KeyFormat, FormatFlags, R1, TrackData, KeyData1)
625         Вызывает OutAtom.SetTranslation((FVector)FMath::Lerp(R0, R1, Alpha))
628   Иначе
630     Вызывает OutAtom.SetTranslation((FVector)R0)
633 Иначе
636   Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
637     Вызывает OutAtom.SetTranslation(VectorZero())
638     Ветка препроцессора — #else
639       Вызывает OutAtom.SetTranslation(FVector::ZeroVector)
```

<a id="sym-1313442"></a>

## AEFPerTrackCompressionCodec::GetBoneAtomScale

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 645 · function

```
void AEFPerTrackCompressionCodec::GetBoneAtomScale(FTransform & OutAtom,FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 645–728

```
650 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
651 Объявляет — const int32 ScaleKeysOffset = AnimData.CompressedScaleOffsets.GetOffsetData( TrackIndex, 0 );
653 Если (ScaleKeysOffset != INDEX_NONE)
655   Объявляет — const uint8* RESTRICT TrackData = AnimData.CompressedByteStream.GetData() + ScaleKeysOffset + 4;
656   Объявляет — const int32 Header = *((int32*)(AnimData.CompressedByteStream.GetData() + ScaleKeysOffset));
658   Объявляет — int32 KeyFormat;
659   Объявляет — int32 NumKeys;
660   Объявляет — int32 FormatFlags;
661   Объявляет — int32 BytesPerKey;
662   Объявляет — int32 FixedBytes;
663   Вызывает FAnimationCompression_PerTrackUtils::DecomposeHeader(Header, /*OUT*/ KeyFormat, /*OUT*/ NumKeys, /*OUT*/ FormatFlags, /*OUT*/BytesPerKey, /*OUT*/ FixedBytes)
666   Объявляет — int32 Index0 = 0;
667   Объявляет — int32 Index1 = 0;
670   Объявляет — volatile float Alpha = 0.0f;
672   Если (NumKeys > 1)
674     Если ((FormatFlags & 0x8) == 0)
676       Записывает в Alpha значение TimeToIndex(DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), NumKeys, DecompContext.Interpolation, Index0, Index1)
678     Иначе
680       Объявляет — const uint8* RESTRICT FrameTable = Align(TrackData + FixedBytes + BytesPerKey * NumKeys, 4);
681       Записывает в Alpha значение TimeToIndex(DecompContext.Interpolation, AnimData.CompressedNumberOfKeys, FrameTable, DecompContext.GetRelativePosition(), NumKeys, Index0, Index1)
686   Объявляет — const uint8* RESTRICT KeyData0 = TrackData + FixedBytes + (Index0 * BytesPerKey);
688   Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
689     Объявляет — const VectorRegister R0 = DecompressSingleTrackScaleVectorized(KeyFormat, FormatFlags, TrackData, KeyData0);
690     Ветка препроцессора — #else
691       Объявляет — FVector3f R0;
692       Вызывает FAnimationCompression_PerTrackUtils::DecompressScale(KeyFormat, FormatFlags, R0, TrackData, KeyData0)
696   Если (Index0 != Index1)
698     Объявляет — const uint8* RESTRICT KeyData1 = TrackData + FixedBytes + (Index1 * BytesPerKey);
700     Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
701       Объявляет — ScalarRegister VAlpha(static_cast<float>(Alpha));
703       Объявляет — const VectorRegister R1 = DecompressSingleTrackScaleVectorized(KeyFormat, FormatFlags, TrackData, KeyData1);
705       Объявляет — const VectorRegister BlendedScale = FMath::Lerp(R0, R1, VAlpha);
706       Вызывает OutAtom.SetScale(BlendedScale)
707       Ветка препроцессора — #else
708         Объявляет — FVector3f R1;
709         Вызывает FAnimationCompression_PerTrackUtils::DecompressScale(KeyFormat, FormatFlags, R1, TrackData, KeyData1)
711         Вызывает OutAtom.SetScale3D((FVector)FMath::Lerp(R0, R1, Alpha))
714   Иначе
716     Вызывает OutAtom.SetScale3D((FVector)R0)
719 Иначе
722   Ветка препроцессора — #if USE_VECTOR_PTC_DECOMPRESSOR
723     Вызывает OutAtom.SetScale(VectorZero())
724     Ветка препроцессора — #else
725       Вызывает OutAtom.SetScale3D(FVector::ZeroVector)
```

<a id="sym-1313443"></a>

## AEFPerTrackCompressionCodec::GetPoseRotations

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 739 · function

```
void AEFPerTrackCompressionCodec::GetPoseRotations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 739–786

```
744 Объявляет — const int32 PairCount = DesiredPairs.Num();
746 Если (PairCount == 0)
748   Завершает вызов без значения
751 Если (bAnim_PerTrackCompression_ISPC_Enabled)
753   Ветка препроцессора — #if INTEL_ISPC
754     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData); AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes()); ispc::GetPerTrackCompressionPoseRotations( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), AnimData.CompressedTrackOffsets.GetData(), AnimData.CompressedByteStream.GetData(), AnimData.CompressedNumberOfKeys, DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, PairCount); }
774 Иначе
776   Цикл — for( int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex )
778     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
779     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
780     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
781     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
783     Вызывает GetBoneAtomRotation(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313444"></a>

## AEFPerTrackCompressionCodec::GetPoseTranslations

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 795 · function

```
void AEFPerTrackCompressionCodec::GetPoseTranslations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 795–840

```
800 Объявляет — const int32 PairCount = DesiredPairs.Num();
801 Если (PairCount == 0)
803   Завершает вызов без значения
805 Если (bAnim_PerTrackCompression_ISPC_Enabled)
807   Ветка препроцессора — #if INTEL_ISPC
808     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData); AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes()); ispc::GetPerTrackCompressionPoseTranslations( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), AnimData.CompressedTrackOffsets.GetData(), AnimData.CompressedByteStream.GetData(), AnimData.CompressedNumberOfKeys, DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, PairCount); }
828 Иначе
830   Цикл — for( int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex )
832     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
833     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
834     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
835     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
837     Вызывает GetBoneAtomTranslation(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313445"></a>

## AEFPerTrackCompressionCodec::GetPoseScales

Source/Runtime/Engine/Private/Animation/AnimEncoding_PerTrackCompression.cpp, строка 849 · function

```
void AEFPerTrackCompressionCodec::GetPoseScales(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 849–900

```
854 Объявляет — const int32 PairCount = DesiredPairs.Num();
856 Если (PairCount == 0)
858   Завершает вызов без значения
861 Если (bAnim_PerTrackCompression_ISPC_Enabled)
863   Ветка препроцессора — #if INTEL_ISPC
864     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData)
868     Объявляет — const TArrayView<int32> ScaleOffsets = AnimData.CompressedScaleOffsets.OffsetData;
869     Объявляет — const int32 StripSize = AnimData.CompressedScaleOffsets.StripSize;
871     Вызывает AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes())
874     Вызывает ispc::GetPerTrackCompressionPoseScales( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), ScaleOffsets.GetData(), StripSize, AnimData.CompressedByteStream.GetData(), AnimData.CompressedNumberOfKeys, DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, PairCount)
885     Фрагмент с неоднозначным синтаксисом — }
885     Операция — ;
888 Иначе
890   Цикл — for( int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex )
892     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
893     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
894     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
895     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
897     Вызывает GetBoneAtomScale(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313446"></a>

## AEFVariableKeyLerpShared::ByteSwapRotationIn

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 37 · function

```
void AEFVariableKeyLerpShared::ByteSwapRotationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 37–59

```
43 Вызывает AEFConstantKeyLerpShared::ByteSwapRotationIn(CompressedData, MemoryReader, TrackData, NumKeys)
46 Если (NumKeys > 1)
50   Вызывает PadMemoryReader(&MemoryReader, TrackData, 4)
53   Объявляет — const size_t EntryStride = (CompressedData.CompressedNumberOfKeys > 0xFF) ? sizeof(uint16) : sizeof(uint8);
54   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
56     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, EntryStride)
```

<a id="sym-1313447"></a>

## AEFVariableKeyLerpShared::ByteSwapTranslationIn

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 69 · function

```
void AEFVariableKeyLerpShared::ByteSwapTranslationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 69–91

```
75 Вызывает AEFConstantKeyLerpShared::ByteSwapTranslationIn(CompressedData, MemoryReader, TrackData, NumKeys)
78 Если (NumKeys > 1)
82   Вызывает PadMemoryReader(&MemoryReader, TrackData, 4)
85   Объявляет — const size_t EntryStride = (CompressedData.CompressedNumberOfKeys > 0xFF) ? sizeof(uint16) : sizeof(uint8);
86   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
88     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, EntryStride)
```

<a id="sym-1313448"></a>

## AEFVariableKeyLerpShared::ByteSwapScaleIn

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 101 · function

```
void AEFVariableKeyLerpShared::ByteSwapScaleIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 101–123

```
107 Вызывает AEFConstantKeyLerpShared::ByteSwapScaleIn(CompressedData, MemoryReader, TrackData, NumKeys)
110 Если (NumKeys > 1)
114   Вызывает PadMemoryReader(&MemoryReader, TrackData, 4)
117   Объявляет — const size_t EntryStride = (CompressedData.CompressedNumberOfKeys > 0xFF) ? sizeof(uint16) : sizeof(uint8);
118   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
120     Вызывает AC_UnalignedSwap(MemoryReader, TrackData, EntryStride)
```

<a id="sym-1313449"></a>

## AEFVariableKeyLerpShared::ByteSwapRotationOut

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 132 · function

```
void AEFVariableKeyLerpShared::ByteSwapRotationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 132–154

```
138 Вызывает AEFConstantKeyLerpShared::ByteSwapRotationOut(CompressedData, MemoryWriter, TrackData, NumKeys)
141 Если (NumKeys > 1)
145   Вызывает PadMemoryWriter(&MemoryWriter, TrackData, 4)
148   Объявляет — const size_t EntryStride = (CompressedData.CompressedNumberOfKeys > 0xFF) ? sizeof(uint16) : sizeof(uint8);
149   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
151     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, EntryStride)
```

<a id="sym-1313450"></a>

## AEFVariableKeyLerpShared::ByteSwapTranslationOut

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 164 · function

```
void AEFVariableKeyLerpShared::ByteSwapTranslationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 164–186

```
170 Вызывает AEFConstantKeyLerpShared::ByteSwapTranslationOut(CompressedData, MemoryWriter, TrackData, NumKeys)
173 Если (NumKeys > 1)
177   Вызывает PadMemoryWriter(&MemoryWriter, TrackData, 4)
180   Объявляет — const size_t EntryStride = (CompressedData.CompressedNumberOfKeys > 0xFF) ? sizeof(uint16) : sizeof(uint8);
181   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
183     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, EntryStride)
```

<a id="sym-1313451"></a>

## AEFVariableKeyLerpShared::ByteSwapScaleOut

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 197 · function

```
void AEFVariableKeyLerpShared::ByteSwapScaleOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TrackData,int32 NumKeys)
```

AST · строки 197–219

```
203 Вызывает AEFConstantKeyLerpShared::ByteSwapScaleOut(CompressedData, MemoryWriter, TrackData, NumKeys)
206 Если (NumKeys > 1)
210   Вызывает PadMemoryWriter(&MemoryWriter, TrackData, 4)
213   Объявляет — const size_t EntryStride = (CompressedData.CompressedNumberOfKeys > 0xFF) ? sizeof(uint16) : sizeof(uint8);
214   Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
216     Вызывает AC_UnalignedSwap(MemoryWriter, TrackData, EntryStride)
```

<a id="sym-1313452"></a>

## AEFVariableKeyLerp::GetPoseRotations

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 231 · function

```
void AEFVariableKeyLerp::GetPoseRotations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 231–279

```
236 Объявляет — const int32 PairCount = DesiredPairs.Num();
238 Если (PairCount == 0)
240   Завершает вызов без значения
243 Если (bAnim_VariableKeyLerp_ISPC_Enabled)
245   Ветка препроцессора — #if INTEL_ISPC
246     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData); AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes()); ispc::GetVariableKeyLerpPoseRotations( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), AnimData.CompressedTrackOffsets.GetData(), AnimData.CompressedByteStream.GetData(), AnimData.CompressedNumberOfKeys, DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, FORMAT, PairCount); }
266 Иначе
268   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
270     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
271     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
272     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
273     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
276     Вызывает AEFVariableKeyLerp<FORMAT>::GetBoneAtomRotation(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313453"></a>

## AEFVariableKeyLerp::GetPoseTranslations

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 289 · function

```
void AEFVariableKeyLerp::GetPoseTranslations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 289–337

```
294 Объявляет — const int32 PairCount = DesiredPairs.Num();
296 Если (PairCount == 0)
298   Завершает вызов без значения
301 Если (bAnim_VariableKeyLerp_ISPC_Enabled)
303   Ветка препроцессора — #if INTEL_ISPC
304     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData); AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes()); ispc::GetVariableKeyLerpPoseTranslations( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), AnimData.CompressedTrackOffsets.GetData(), AnimData.CompressedByteStream.GetData(), AnimData.CompressedNumberOfKeys, DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, FORMAT, PairCount); }
324 Иначе
326   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
328     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
329     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
330     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
331     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
334     Вызывает AEFVariableKeyLerp<FORMAT>::GetBoneAtomTranslation(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313454"></a>

## AEFVariableKeyLerp::GetPoseScales

Source/Runtime/Engine/Private/Animation/AnimEncoding_VariableKeyLerp.cpp, строка 347 · function

```
void AEFVariableKeyLerp::GetPoseScales(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

AST с фрагментами · строки 347–399

```
352 Объявляет — const int32 PairCount = DesiredPairs.Num();
354 Если (PairCount == 0)
356   Завершает вызов без значения
359 Если (bAnim_VariableKeyLerp_ISPC_Enabled)
361   Ветка препроцессора — #if INTEL_ISPC
362     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData)
366     Объявляет — const TArrayView<int32> ScaleOffsets = AnimData.CompressedScaleOffsets.OffsetData;
367     Объявляет — const int32 StripSize = AnimData.CompressedScaleOffsets.StripSize;
369     Вызывает AutoRTFM::RecordOpenWrite( Atoms.GetData(), Atoms.NumBytes())
372     Вызывает ispc::GetVariableKeyLerpPoseScales( reinterpret_cast<ispc::FTransform*>(Atoms.GetData()), reinterpret_cast<const ispc::BoneTrackPair*>(DesiredPairs.GetData()), ScaleOffsets.GetData(), StripSize, AnimData.CompressedByteStream.GetData(), AnimData.CompressedNumberOfKeys, DecompContext.GetRelativePosition(), (uint8)DecompContext.Interpolation, FORMAT, PairCount)
383     Фрагмент с неоднозначным синтаксисом — }
383     Операция — ;
386 Иначе
388   Цикл — for (int32 PairIndex = 0; PairIndex < PairCount; ++PairIndex)
390     Объявляет — const BoneTrackPair& Pair = DesiredPairs[PairIndex];
391     Объявляет — const int32 TrackIndex = Pair.TrackIndex;
392     Объявляет — const int32 AtomIndex = Pair.AtomIndex;
393     Объявляет — FTransform& BoneAtom = Atoms[AtomIndex];
396     Вызывает AEFVariableKeyLerp<FORMAT>::GetBoneAtomScale(BoneAtom, DecompContext, TrackIndex)
```

<a id="sym-1313455"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 8 · function

```
FAnimExecutionContext::FData::FData(const FAnimationBaseContext & InContext)
```

Границы Ctags · строки 8–12

```
10 Записывает в Context значение const_cast<FAnimationBaseContext*>(&InContext)
11 Записывает в ContextType значение EContextType::Base
```

<a id="sym-1313456"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 14 · function

```
FAnimExecutionContext::FData::FData(const FAnimationInitializeContext & InContext)
```

Границы Ctags · строки 14–18

```
16 Записывает в Context значение const_cast<FAnimationInitializeContext*>(&InContext)
17 Записывает в ContextType значение EContextType::Initialize
```

<a id="sym-1313457"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 20 · function

```
FAnimExecutionContext::FData::FData(const FAnimationUpdateContext & InContext)
```

Границы Ctags · строки 20–24

```
22 Записывает в Context значение const_cast<FAnimationUpdateContext*>(&InContext)
23 Записывает в ContextType значение EContextType::Update
```

<a id="sym-1313458"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 26 · function

```
FAnimExecutionContext::FData::FData(FPoseContext & InContext)
```

Границы Ctags · строки 26–30

```
28 Записывает в Context значение &InContext
29 Записывает в ContextType значение EContextType::Pose
```

<a id="sym-1313459"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 32 · function

```
FAnimExecutionContext::FData::FData(FComponentSpacePoseContext & InContext)
```

Границы Ctags · строки 32–36

```
34 Записывает в Context значение &InContext
35 Записывает в ContextType значение EContextType::ComponentSpacePose
```

<a id="sym-1313460"></a>

## FAnimInitializationContext::GetContext

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 38 · function

```
FAnimationInitializeContext * FAnimInitializationContext::GetContext() const
```

AST · строки 38–41

```
40 Возвращает GetInternalContext<FAnimInitializationContext, FAnimationInitializeContext>()
```

<a id="sym-1313461"></a>

## FAnimUpdateContext::GetContext

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 43 · function

```
FAnimationUpdateContext * FAnimUpdateContext::GetContext() const
```

AST · строки 43–46

```
45 Возвращает GetInternalContext<FAnimUpdateContext, FAnimationUpdateContext>()
```

<a id="sym-1313462"></a>

## FAnimPoseContext::GetContext

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 48 · function

```
FPoseContext * FAnimPoseContext::GetContext() const
```

AST · строки 48–51

```
50 Возвращает GetInternalContext<FAnimPoseContext, FPoseContext>()
```

<a id="sym-1313463"></a>

## FAnimComponentSpacePoseContext::GetContext

Source/Runtime/Engine/Private/Animation/AnimExecutionContext.cpp, строка 53 · function

```
FComponentSpacePoseContext * FAnimComponentSpacePoseContext::GetContext() const
```

AST · строки 53–56

```
55 Возвращает GetInternalContext<FAnimPoseContext, FComponentSpacePoseContext>()
```

<a id="sym-1313464"></a>

## IMPLEMENT_ANIMGRAPH_MESSAGE

Source/Runtime/Engine/Private/Animation/AnimInertializationSyncScope.cpp, строка 5 · prototype

```
IMPLEMENT_ANIMGRAPH_MESSAGE(UE::Anim::FAnimInertializationSyncScope)
```

[Одноимённые определения макроса](macros.md#macro-628)

<a id="sym-1313465"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 51 · prototype

```
DEFINE_STAT(STAT_CalcSkelMeshBounds)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313466"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 52 · prototype

```
DEFINE_STAT(STAT_MeshObjectUpdate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313467"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 53 · prototype

```
DEFINE_STAT(STAT_BlendInPhysics)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313468"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 54 · prototype

```
DEFINE_STAT(STAT_SkelCompUpdateTransform)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313469"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 56 · prototype

```
DEFINE_STAT(STAT_UpdateRBBones)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
-->  Physics Engine here <--
```

<a id="sym-1313470"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 57 · prototype

```
DEFINE_STAT(STAT_UpdateRBJoints)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313471"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 58 · prototype

```
DEFINE_STAT(STAT_FinalizeAnimationUpdate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313472"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 59 · prototype

```
DEFINE_STAT(STAT_GetAnimationPose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313473"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_AnimTriggerAnimNotifies)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313474"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 61 · prototype

```
DEFINE_STAT(STAT_RefreshBoneTransforms)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313475"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 62 · prototype

```
DEFINE_STAT(STAT_InterpolateSkippedFrames)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313476"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 63 · prototype

```
DEFINE_STAT(STAT_AnimTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313477"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 64 · prototype

```
DEFINE_STAT(STAT_SkinnedMeshCompTick)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313478"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 65 · prototype

```
DEFINE_STAT(STAT_TickUpdateRate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313479"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 66 · prototype

```
DEFINE_STAT(STAT_UpdateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313480"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 67 · prototype

```
DEFINE_STAT(STAT_PreUpdateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313481"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 68 · prototype

```
DEFINE_STAT(STAT_PostUpdateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313482"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 69 · prototype

```
DEFINE_STAT(STAT_BlueprintUpdateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313483"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 70 · prototype

```
DEFINE_STAT(STAT_BlueprintPostEvaluateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313484"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 71 · prototype

```
DEFINE_STAT(STAT_NativeUpdateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313485"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 72 · prototype

```
DEFINE_STAT(STAT_NativeThreadSafeUpdateAnimation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313486"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 73 · prototype

```
DEFINE_STAT(STAT_Montage_Advance)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313487"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 74 · prototype

```
DEFINE_STAT(STAT_Montage_UpdateWeight)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313488"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 75 · prototype

```
DEFINE_STAT(STAT_UpdateCurves)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313489"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 76 · prototype

```
DEFINE_STAT(STAT_UpdateCurvesToEvaluationContext)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313490"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 77 · prototype

```
DEFINE_STAT(STAT_UpdateCurvesPostEvaluation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313491"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 80 · prototype

```
DEFINE_STAT(STAT_AnimInitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313492"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 82 · prototype

```
DEFINE_STAT(STAT_AnimStateMachineUpdate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313493"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 83 · prototype

```
DEFINE_STAT(STAT_AnimStateMachineFindTransition)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313494"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 85 · prototype

```
DEFINE_STAT(STAT_SkinPerPolyVertices)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313495"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 86 · prototype

```
DEFINE_STAT(STAT_UpdateTriMeshVertices)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313496"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 88 · prototype

```
DEFINE_STAT(STAT_AnimGameThreadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313497"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 90 · prototype

```
DEFINE_STAT(STAT_TickAssetPlayerInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313498"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 91 · prototype

```
DEFINE_STAT(STAT_TickAssetPlayerInstance)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1313499"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 96 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimNotify)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Define AnimNotify
```

<a id="sym-1313500"></a>

## UE::Anim::Private::GetNextNotifyInstanceID

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 134 · function

```
int32 UE::Anim::Private::GetNextNotifyInstanceID()
```

AST · строки 134–145

```
136 Если (NextNotifyInstanceID == TNumericLimits<int32>::Max())
138   Записывает в NextNotifyInstanceID значение 0
139   Возвращает NextNotifyInstanceID
141 Иначе
143   Возвращает NextNotifyInstanceID++
```

<a id="sym-1313501"></a>

## UE::Anim::Private::GetNextAnimInstanceID

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 148 · function

```
uint32 UE::Anim::Private::GetNextAnimInstanceID()
```

AST · строки 148–151

```
150 Возвращает NextAnimInstanceID++
```

<a id="sym-1313502"></a>

## UAnimInstance::UAnimInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 195 · function

```
UAnimInstance::UAnimInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 195–235

```
196 Инициализирует — : Super(ObjectInitializer) #if DO_CHECK , bPostUpdatingAnimation(false) , bUpdatingAnimation(false)
202 Записывает в RootMotionMode значение ERootMotionMode::RootMotionFromMontagesOnly
204 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bNeedsUpdate = false;
206 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Default to using threaded animation update. bUseMultiThreadedAnimationUpdate = true;
210 Записывает в bCreatedByLinkedAnimGraph значение false
211 Записывает в PendingDynamicResetTeleportType значение ETeleportType::None
213 Записывает в bReceiveNotifiesFromLinkedInstances значение false
214 Записывает в bPropagateNotifiesToLinkedInstances значение false
215 Записывает в bUseMainInstanceMontageEvaluationData значение false
217 Записывает в bUninitialized значение true
219 Записывает в bUpdateAnimationEnabled значение true
220 Ветка препроцессора — #if DO_CHECK
221   Записывает в bInitializing значение false
222   Записывает в bPostUpdatingAnimation значение false
223   Записывает в bUpdatingAnimation значение false
226 Записывает в bHasDispatchedAnimGraphNotifiesThisTick значение false
227 Записывает в bHasDispatchedMontageNotifiesThisTick значение false
229 Ветка препроцессора — #if WITH_EDITOR
230   Если (!HasAnyFlags(RF_ClassDefaultObject) && !GetClass()->HasAnyClassFlags(CLASS_Native))
232     Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.AddUObject(this, &UAnimInstance::HandleObjectsReinstanced)
```

<a id="sym-1313503"></a>

## UAnimInstance::~UAnimInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 239 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UAnimInstance::~UAnimInstance()
```

Явное объявление · строки 239–239

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1313504"></a>

## UAnimInstance::MakeMontageTickRecord

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 243 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UAnimInstance::MakeMontageTickRecord(FAnimTickRecord & TickRecord,class UAnimMontage * Montage,float CurrentPosition,float Weight,TArray<FPassedMarker> & MarkersPassedThisTick,FMarkerTickRecord & MarkerTickRecord)
```

AST · строки 243–252

```
245 Записывает в TickRecord.SourceAsset значение Montage
246 Записывает в TickRecord.Montage.CurrentPosition значение CurrentPosition
247 Записывает в TickRecord.Montage.MarkersPassedThisTick значение &MarkersPassedThisTick
248 Записывает в TickRecord.MarkerTickRecord значение &MarkerTickRecord
249 Записывает в TickRecord.PlayRateMultiplier значение 1.f
250 Записывает в TickRecord.EffectiveBlendWeight значение Weight
251 Записывает в TickRecord.bLooping значение false
```

<a id="sym-1313505"></a>

## UAnimInstance::GetOwningActor

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 254 · function

```
AActor * UAnimInstance::GetOwningActor() const
```

AST · строки 254–258

```
256 Объявляет — USkeletalMeshComponent* OwnerComponent = GetSkelMeshComponent();
257 Возвращает OwnerComponent->GetOwner()
```

<a id="sym-1313506"></a>

## UAnimInstance::TryGetPawnOwner

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 260 · function

```
APawn * UAnimInstance::TryGetPawnOwner() const
```

AST · строки 260–269

```
262 Объявляет — USkeletalMeshComponent* OwnerComponent = GetSkelMeshComponent();
263 Если (AActor* OwnerActor = OwnerComponent->GetOwner())
265   Возвращает Cast<APawn>(OwnerActor)
268 Возвращает NULL
```

<a id="sym-1313507"></a>

## UAnimInstance::SavePoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 271 · function

```
void UAnimInstance::SavePoseSnapshot(FName SnapshotName)
```

AST · строки 271–278

```
273 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
274 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetSkelMeshComponent())
276   Вызывает Proxy.SavePoseSnapshot(SkeletalMeshComponent, SnapshotName)
```

<a id="sym-1313508"></a>

## UAnimInstance::AddPoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 280 · function

```
FPoseSnapshot & UAnimInstance::AddPoseSnapshot(FName SnapshotName)
```

Границы Ctags · строки 280–284

```
282 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
283 Возвращает Proxy.AddPoseSnapshot(SnapshotName)
```

<a id="sym-1313509"></a>

## UAnimInstance::RemovePoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 286 · function

```
void UAnimInstance::RemovePoseSnapshot(FName SnapshotName)
```

AST · строки 286–290

```
288 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
289 Вызывает Proxy.RemovePoseSnapshot(SnapshotName)
```

<a id="sym-1313510"></a>

## UAnimInstance::GetPoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 292 · function

```
const FPoseSnapshot * UAnimInstance::GetPoseSnapshot(FName SnapshotName) const
```

AST · строки 292–296

```
294 Объявляет — const FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
295 Возвращает Proxy.GetPoseSnapshot(SnapshotName)
```

<a id="sym-1313511"></a>

## UAnimInstance::SnapshotPose

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 298 · function

```
void UAnimInstance::SnapshotPose(FPoseSnapshot & Snapshot)
```

AST · строки 298–304

```
300 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetSkelMeshComponent())
302   Вызывает SkeletalMeshComponent->SnapshotPose(Snapshot)
```

<a id="sym-1313512"></a>

## UAnimInstance::GetSyncGroupMapRead

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 306 · function

```
const TMap<FName,FAnimGroupInstance> & UAnimInstance::GetSyncGroupMapRead() const
```

Границы Ctags · строки 306–310

```
308 Объявляет — const FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
309 Возвращает Proxy.GetSyncGroupMapRead()
```

<a id="sym-1313513"></a>

## UAnimInstance::GetUngroupedActivePlayersRead

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 312 · function

```
const TArray<FAnimTickRecord> & UAnimInstance::GetUngroupedActivePlayersRead()
```

Границы Ctags · строки 312–316

```
314 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
315 Возвращает Proxy.GetUngroupedActivePlayersRead()
```

<a id="sym-1313514"></a>

## UAnimInstance::GetAnimationCurves

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 318 · function

```
const TMap<FName,float> & UAnimInstance::GetAnimationCurves(EAnimCurveType InCurveType) const
```

Границы Ctags · строки 318–322

```
320 Объявляет — const FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
321 Возвращает Proxy.GetAnimationCurves(InCurveType)
```

<a id="sym-1313515"></a>

## UAnimInstance::GatherDebugData

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 324 · function

```
void UAnimInstance::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 324–328

```
326 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
327 Вызывает Proxy.GatherDebugData(DebugData)
```

<a id="sym-1313516"></a>

## UAnimInstance::GetOwningComponent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 330 · function

```
USkeletalMeshComponent * UAnimInstance::GetOwningComponent() const
```

Возвращает результат GetSkelMeshComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает GetSkelMeshComponent()
```

<a id="sym-1313517"></a>

## UAnimInstance::Blueprint_GetMainAnimInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 335 · function

```
UAnimInstance * UAnimInstance::Blueprint_GetMainAnimInstance() const
```

AST · строки 335–338

```
337 Возвращает GetSkelMeshComponent()->GetAnimInstance()
```

<a id="sym-1313518"></a>

## UAnimInstance::GetWorld

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 340 · function

```
UWorld * UAnimInstance::GetWorld() const
```

AST · строки 340–344

```
343 Возвращает (HasAnyFlags(RF_ClassDefaultObject) ? nullptr : GetSkelMeshComponent()->GetWorld())
```

<a id="sym-1313519"></a>

## UAnimInstance::InitializeMontageOnly

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 346 · function

```
void UAnimInstance::InitializeMontageOnly()
```

AST · строки 346–361

```
348 Записывает в bUninitialized значение false
349 Записывает в AnimInstanceID значение UE::Anim::Private::GetNextAnimInstanceID()
350 Объявляет — USkeletalMeshComponent* OwnerComponent = GetSkelMeshComponent();
351 Если (OwnerComponent->GetSkeletalMeshAsset() != NULL)
353   Записывает в CurrentSkeleton значение OwnerComponent->GetSkeletalMeshAsset()->GetSkeleton()
355 Иначе
357   Записывает в CurrentSkeleton значение NULL
360 Вызывает RecalcRequiredBones()
```

<a id="sym-1313520"></a>

## UAnimInstance::InitializeAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 363 · function

```
void UAnimInstance::InitializeAnimation(bool bInDeferRootNodeInitialization)
```

AST · строки 363–444

```
365 Объявляет — FScopeCycleCounterUObject ContextScope(this);
366 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimInitTime)
367 Вызывает LLM_SCOPE(ELLMTag::Animation)
369 Вызывает UninitializeAnimation()
370 Записывает в bUninitialized значение false
372 Вызывает TRACE_OBJECT_LIFETIME_BEGIN(this)
374 Записывает в AnimInstanceID значение UE::Anim::Private::GetNextAnimInstanceID()
378 Объявляет — USkeletalMeshComponent* OwnerComponent = GetSkelMeshComponent();
379 Если (OwnerComponent->GetSkeletalMeshAsset() != NULL)
381   Записывает в CurrentSkeleton значение OwnerComponent->GetSkeletalMeshAsset()->GetSkeleton()
383 Иначе
385   Записывает в CurrentSkeleton значение NULL
388 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
390   Ветка препроцессора — #if WITH_EDITOR
391     Записывает в LifeTimer значение 0.0
392     Записывает в CurrentLifeTimerScrubPosition значение 0.0
394     Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(Cast<UAnimBlueprintGeneratedClass>(AnimBlueprintClass)->ClassGeneratedBy))
396       Если (Blueprint->GetObjectBeingDebugged() == this)
399         Вызывает Cast<UAnimBlueprintGeneratedClass>(AnimBlueprintClass)->GetAnimBlueprintDebugData().ResetSnapshotBuffer()
406   Вызывает AnimBlueprintClass->ForEachSubsystem(this, [this](const FAnimSubsystemInstanceContext& InContext) { if (InContext.SubsystemStruct == FAnimSubsystem_PropertyAccess::StaticStruct()) { FAnimSubsystemUpdateContext UpdateContext(InContext, this, 0.f); InContext.Subsystem.OnPreUpdate_GameThread(UpdateContext); return EAnimSubsystemEnumeration::Stop; } return EAnimSubsystemEnumeration::Continue; })
421 Вызывает RecalcRequiredBones()
423 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().Initialize(this)
426 Ветка препроцессора — #if DO_CHECK
428   Вызывает FGuardValue_Bitfield(bInitializing, true)
431 Вызывает NativeInitializeAnimation()
432 Вызывает BlueprintInitializeAnimation()
435 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().InitializeRootNode(bInDeferRootNodeInitialization)
438 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().BindNativeDelegates()
440 Вызывает InitializeGroupedLayers(bInDeferRootNodeInitialization)
442 Вызывает NativeLinkedAnimationLayersInitialized()
443 Вызывает BlueprintLinkedAnimationLayersInitialized()
```

<a id="sym-1313521"></a>

## UAnimInstance::InitializeAnimation::__anon5aef07810102

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 407 · function

```
UAnimInstance::InitializeAnimation::__anon5aef07810102(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 407–417

```
406 Захват лямбды — [this]
408 Если (InContext.SubsystemStruct == FAnimSubsystem_PropertyAccess::StaticStruct())
410   Объявляет — FAnimSubsystemUpdateContext UpdateContext(InContext, this, 0.f);
411   Вызывает InContext.Subsystem.OnPreUpdate_GameThread(UpdateContext)
413   Возвращает EAnimSubsystemEnumeration::Stop
416 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1313522"></a>

## UAnimInstance::UninitializeAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 446 · function

```
void UAnimInstance::UninitializeAnimation()
```

AST с фрагментами · строки 446–533

```
448 Записывает в bUninitialized значение true
450 Вызывает NativeUninitializeAnimation()
452 Если (AnimInstanceProxy != nullptr)
454   Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().Uninitialize(this)
457 Вызывает StopAllMontages(0.f)
459 Если (MontageInstances.Num() > 0)
461   Цикл — for (int32 Index = 0; Index < MontageInstances.Num(); ++Index)
463     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[Index];
464     Если (ensure(MontageInstance != nullptr))
466       Вызывает ClearMontageInstanceReferences(*MontageInstance)
467       Операция — delete MontageInstance
471   Вызывает MontageInstances.Empty()
472   Вызывает ActiveMontagesMap.Empty()
474   Вызывает OnAllMontageInstancesEnded.Broadcast()
477 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent();
481 Если (!GIsReinstancing)
483   Если (SkelMeshComp)
486     Цикл — for(int32 Index=0; Index<ActiveAnimNotifyState.Num(); Index++)
488       Объявляет — const FAnimNotifyEvent& AnimNotifyEvent = ActiveAnimNotifyState[Index];
489       Объявляет — const FAnimNotifyEventReference& EventReference = ActiveAnimNotifyEventReference[Index];
490       Если (ShouldTriggerAnimNotifyState(AnimNotifyEvent.NotifyStateClass) && !AnimNotifyEvent.NotifyStateClass->IsUnreachable())
492         Ветка препроцессора — #if WITH_EDITOR
494           Если (!SkelMeshComp->IsA<UDebugSkelMeshComponent>() || AnimNotifyEvent.NotifyStateClass->ShouldFireInEditor())
494             Операция — 
497         Вызывает TRACE_ANIM_NOTIFY(this, AnimNotifyEvent, End)
498         Вызывает AnimNotifyEvent.NotifyStateClass->NotifyEnd(SkelMeshComp, Cast<UAnimSequenceBase>(AnimNotifyEvent.NotifyStateClass->GetOuter()), EventReference)
505 Вызывает ActiveAnimNotifyState.Reset()
506 Вызывает ActiveAnimNotifyEventReference.Reset()
507 Вызывает NotifyQueue.Reset(SkelMeshComp)
509 Вызывает SlotGroupInertializationRequestDataMap.Reset()
512 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
514   Перебор — for (FStructProperty* LayerNodeProperty : AnimBlueprintClass->GetLinkedAnimLayerNodeProperties())
516     Если (FAnimNode_LinkedAnimLayer* Layer = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(this))
518       Вызывает Layer->OnUninitializeAnimInstance(this)
523 Если (!GIsReinstancing)
526   Если (FAnimSubsystem_SharedLinkedAnimLayers* SharedLinkedAnimLayers = FindSubsystem<FAnimSubsystem_SharedLinkedAnimLayers>())
530     Вызывает SharedLinkedAnimLayers->Reset()
```

<a id="sym-1313523"></a>

## UAnimInstance::UpdateSnapshotAndSkipRemainingUpdate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 536 · function

```
bool UAnimInstance::UpdateSnapshotAndSkipRemainingUpdate()
```

AST · строки 536–558

```
538 Ветка препроцессора — #if WITH_EDITOR
540   Если (UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(GetClass()))
542     Объявляет — FAnimBlueprintDebugData& DebugData = AnimBlueprintClass->GetAnimBlueprintDebugData();
543     Если (DebugData.IsReplayingSnapshot())
545       Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(AnimBlueprintClass->ClassGeneratedBy))
547         Если (Blueprint->GetObjectBeingDebugged() == this)
550           Вызывает DebugData.SetSnapshotIndexByTime(this, CurrentLifeTimerScrubPosition)
551           Возвращает true
557 Возвращает false
```

<a id="sym-1313524"></a>

## UAnimInstance::UpdateMontage

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 561 · function

```
void UAnimInstance::UpdateMontage(float DeltaSeconds)
```

AST · строки 561–586

```
564 Если (IsUsingMainInstanceMontageEvaluationData())
566   Если (GetOwningComponent()->GetAnimInstance() != this)
568     Завершает вызов без значения
573 Вызывает Montage_UpdateWeight(DeltaSeconds)
578 Вызывает Montage_Advance(DeltaSeconds)
580 Ветка препроцессора — #if ANIM_TRACE_ENABLED
581   Перебор — for (FAnimMontageInstance* MontageInstance : MontageInstances)
583     Вызывает TRACE_ANIM_MONTAGE(this, *MontageInstance)
```

<a id="sym-1313525"></a>

## UAnimInstance::UpdateMontageSyncGroup

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 588 · function

```
void UAnimInstance::UpdateMontageSyncGroup()
```

AST · строки 588–626

```
590 Перебор — for (FAnimMontageInstance* MontageInstance : MontageInstances)
592   Объявляет — bool bRecordNeedsResetting = true;
593   Если (MontageInstance->bDidUseMarkerSyncThisTick)
595     Объявляет — const FName GroupNameToUse = MontageInstance->GetSyncGroupName();
598     Если (ensure(GroupNameToUse != NAME_None))
600       Записывает в bRecordNeedsResetting значение false
601       Объявляет — FAnimTickRecord TickRecord( MontageInstance->Montage, MontageInstance->GetPosition(), MontageInstance->GetWeight(), MontageInstance->MarkersPassedThisTick, MontageInstance->MarkerTickRecord );
608       Записывает в TickRecord.DeltaTimeRecord значение &MontageInstance->DeltaTimeRecord
609       Ветка препроцессора — #if ANIM_TRACE_ENABLED
610         Записывает в TickRecord.SourceProxy значение &GetProxyOnAnyThread<FAnimInstanceProxy>()
612       Объявляет — UE::Anim::FAnimSyncParams Params(GroupNameToUse);
613       Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().AddTickRecord(TickRecord, Params)
615       Ветка препроцессора — #if ANIM_TRACE_ENABLED
616         Объявляет — FAnimationUpdateContext UpdateContext(&GetProxyOnGameThread<FAnimInstanceProxy>());
619     Записывает в MontageInstance->bDidUseMarkerSyncThisTick значение false
621   Если (bRecordNeedsResetting)
623     Вызывает MontageInstance->MarkerTickRecord.Reset()
```

<a id="sym-1313526"></a>

## UAnimInstance::TickMontageOnly

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 628 · function

```
void UAnimInstance::TickMontageOnly(float DeltaSeconds)
```

AST · строки 628–667

```
630 Вызывает ClearQueuedAnimEvents(true)
633 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
636   Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
637   Вызывает ensure(MontageInstance)
638   Если (MontageInstance && !MontageInstance->IsValid())
641     Вызывает ClearMontageInstanceReferences(*MontageInstance)
643     Операция — delete MontageInstance
644     Вызывает MontageInstances.RemoveAt(InstanceIndex)
645     Операция — --InstanceIndex
647     Если (MontageInstances.Num() == 0)
649       Вызывает OnAllMontageInstancesEnded.Broadcast()
654 Вызывает UpdateMontage(DeltaSeconds)
655 Вызывает TriggerQueuedMontageEvents()
656 Перебор — for (FAnimMontageInstance* MontageInstance : MontageInstances)
658   Если (!MontageInstance)
660     Переходит к следующей итерации — continue;
663   Записывает в MontageInstance->bDidUseMarkerSyncThisTick значение false
664   Вызывает MontageInstance->MarkerTickRecord.Reset()
665   Вызывает MontageInstance->MarkersPassedThisTick.Reset()
666 Операция — ;
```

<a id="sym-1313527"></a>

## UAnimInstance::UpdateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 669 · function

```
void UAnimInstance::UpdateAnimation(float DeltaSeconds,bool bNeedsValidRootMotion,EUpdateAnimationFlag UpdateFlag)
```

AST · строки 669–830

```
671 Вызывает LLM_SCOPE(ELLMTag::Animation)
673 Ветка препроцессора — #if WITH_EDITOR
674   Если (GIsReinstancing)
676     Завершает вызов без значения
680 Ветка препроцессора — #if DO_CHECK
681   Вызывает checkf(!bUpdatingAnimation, TEXT("UpdateAnimation already in progress, circular detected for SkeletalMeshComponent [%s], AnimInstance [%s]"), *GetNameSafe(GetOwningComponent()), *GetName())
682   Вызывает FGuardValue_Bitfield(bUpdatingAnimation, true)
685 Если (!IsUpdateAnimationEnabled())
687   Завершает вызов без значения
690 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateAnimation)
691 Объявляет — FScopeCycleCounterUObject AnimScope(this);
694 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
697 Если (PendingDynamicResetTeleportType != ETeleportType::None)
699   Вызывает Proxy.ResetDynamics(PendingDynamicResetTeleportType)
700   Записывает в PendingDynamicResetTeleportType значение ETeleportType::None
703 Если (const USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent())
709   Если (SkelMeshComp->ShouldOnlyTickMontages(DeltaSeconds) || (SkelMeshComp->ShouldOnlyTickMontagesAndRefreshBones(DeltaSeconds) && !IsAnyMontagePlaying()))
717     Вызывает ClearQueuedAnimEvents(true)
723     Вызывает Proxy.ResetUpdateCounter()
725     Вызывает UpdateMontage(DeltaSeconds)
731     Перебор — for (FAnimMontageInstance* MontageInstance : MontageInstances)
733       Записывает в MontageInstance->bDidUseMarkerSyncThisTick значение false
734       Вызывает MontageInstance->MarkerTickRecord.Reset()
735       Вызывает MontageInstance->MarkersPassedThisTick.Reset()
736     Операция — ;
746     Завершает вызов без значения
750 Ветка препроцессора — #if WITH_EDITOR
751   Если (GIsEditor)
754     Обновляет CurrentLifeTimerScrubPosition операцией += с DeltaSeconds
755     Записывает в LifeTimer значение FMath::Max<double>(CurrentLifeTimerScrubPosition, LifeTimer)
757     Если (UpdateSnapshotAndSkipRemainingUpdate())
759       Завершает вызов без значения
764 Вызывает PreUpdateAnimation(DeltaSeconds)
769 Вызывает UpdateMontage(DeltaSeconds)
773 Вызывает UpdateMontageSyncGroup()
776 Вызывает UpdateMontageEvaluationData()
779 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
781   Вызывает AnimBlueprintClass->ForEachSubsystem(this, [this, DeltaSeconds](const FAnimSubsystemInstanceContext& InContext) { FAnimSubsystemUpdateContext Context(InContext, this, DeltaSeconds); InContext.Subsystem.OnPreUpdate_GameThread(Context); return EAnimSubsystemEnumeration::Continue; })
790 Вызывает SCOPE_CYCLE_COUNTER(STAT_NativeUpdateAnimation)
791 Вызывает CSV_SCOPED_TIMING_STAT(Animation, NativeUpdate)
792 Вызывает NativeUpdateAnimation(DeltaSeconds)
795 Вызывает SCOPE_CYCLE_COUNTER(STAT_BlueprintUpdateAnimation)
796 Вызывает CSV_SCOPED_TIMING_STAT(Animation, BlueprintUpdate)
797 Вызывает BlueprintUpdateAnimation(DeltaSeconds)
800 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
802   Вызывает AnimBlueprintClass->ForEachSubsystem(this, [this, DeltaSeconds](const FAnimSubsystemInstanceContext& InContext) { FAnimSubsystemUpdateContext Context(InContext, this, DeltaSeconds); InContext.Subsystem.OnPostUpdate_GameThread(Context); return EAnimSubsystemEnumeration::Continue; })
811 Объявляет — const bool bWantsImmediateUpdate = NeedsImmediateUpdate(DeltaSeconds, bNeedsValidRootMotion);
814 Объявляет — bool bShouldImmediateUpdate = bWantsImmediateUpdate;
815 Выбор ветви — switch (UpdateFlag)
817   Ветка EUpdateAnimationFlag::ForceParallelUpdate
819     Записывает в bShouldImmediateUpdate значение false
820     Выходит из ближайшего цикла или switch — break;
824 Если (bShouldImmediateUpdate)
827   Вызывает ParallelUpdateAnimation()
828   Вызывает PostUpdateAnimation()
```

<a id="sym-1313528"></a>

## UAnimInstance::UpdateAnimation::__anon5aef07810202

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 782 · function

```
UAnimInstance::UpdateAnimation::__anon5aef07810202(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 782–786

```
781 Захват лямбды — [this, DeltaSeconds]
783 Объявляет — FAnimSubsystemUpdateContext Context(InContext, this, DeltaSeconds);
784 Вызывает InContext.Subsystem.OnPreUpdate_GameThread(Context)
785 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1313529"></a>

## UAnimInstance::UpdateAnimation::__anon5aef07810302

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 803 · function

```
UAnimInstance::UpdateAnimation::__anon5aef07810302(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 803–807

```
802 Захват лямбды — [this, DeltaSeconds]
804 Объявляет — FAnimSubsystemUpdateContext Context(InContext, this, DeltaSeconds);
805 Вызывает InContext.Subsystem.OnPostUpdate_GameThread(Context)
806 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1313530"></a>

## UAnimInstance::PreUpdateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 832 · function

```
void UAnimInstance::PreUpdateAnimation(float DeltaSeconds)
```

AST с фрагментами · строки 832–852

```
834 Вызывает LLM_SCOPE(ELLMTag::Animation)
835 Вызывает SCOPE_CYCLE_COUNTER(STAT_PreUpdateAnimation)
837 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bNeedsUpdate = true;
839 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent();
841 Фрагмент с неоднозначным синтаксисом — SkelMeshComp && !SkelMeshComp->PoseTickedThisFrame())
843 Записывает в bHasDispatchedMontageNotifiesThisTick значение false
844 Записывает в bHasDispatchedAnimGraphNotifiesThisTick значение false
847 Вызывает ClearQueuedAnimEvents(true)
849 Вызывает RootMotionBlendQueue.Reset()
851 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().PreUpdate(this, DeltaSeconds)
```

<a id="sym-1313531"></a>

## UAnimInstance::PostUpdateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 854 · function

```
void UAnimInstance::PostUpdateAnimation()
```

AST с фрагментами · строки 854–945

```
856 Вызывает LLM_SCOPE(ELLMTag::Animation)
857 Ветка препроцессора — #if DO_CHECK
858   Вызывает checkf(!bPostUpdatingAnimation, TEXT("PostUpdateAnimation already in progress, recursion detected for SkeletalMeshComponent [%s], AnimInstance [%s]"), *GetNameSafe(GetOwningComponent()), *GetName())
859   Вызывает FGuardValue_Bitfield(bPostUpdatingAnimation, true)
862 Вызывает SCOPE_CYCLE_COUNTER(STAT_PostUpdateAnimation)
863 Вызывает check(!IsRunningParallelEvaluation())
874 Если (GetSkelMeshComponent()->GetAnimInstance() == this)
876   Перебор — for (UAnimInstance* LinkedInstance : GetSkelMeshComponent()->GetLinkedAnimInstances())
878     Если (LinkedInstance->NeedsUpdate())
880       Вызывает LinkedInstance->PostUpdateAnimation()
886 Если (!NeedsUpdate())
888   Завершает вызов без значения
891 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bNeedsUpdate = false;
893 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // acquire the proxy as we need to update FAnimInstanceProxy
896 Записывает в & Proxy значение GetProxyOnGameThread<FAnimInstanceProxy>()
900 Вызывает Proxy.FlipBufferWriteIndex()
902 Вызывает Proxy.PostUpdate(this)
904 Если (Proxy.GetExtractedRootMotion().bHasRootMotion)
906   Объявляет — FTransform ProxyTransform = Proxy.GetExtractedRootMotion().GetRootMotionTransform();
907   Вызывает ProxyTransform.NormalizeRotation()
908   Вызывает ExtractedRootMotion.Accumulate(ProxyTransform)
909   Вызывает Proxy.GetExtractedRootMotion().Clear()
913 Перебор — for(const FQueuedRootMotionBlend& RootMotionBlend : RootMotionBlendQueue)
915   Объявляет — const float RootMotionSlotWeight = GetSlotNodeGlobalWeight(RootMotionBlend.SlotName);
916   Объявляет — const float RootMotionInstanceWeight = RootMotionBlend.Weight * RootMotionSlotWeight;
917   Вызывает ExtractedRootMotion.AccumulateWithBlend(RootMotionBlend.Transform, RootMotionInstanceWeight)
922 Если (ExtractedRootMotion.bHasRootMotion)
924   Вызывает ExtractedRootMotion.MakeUpToFullWeight()
927 Ветка препроцессора — #if WITH_EDITOR && 0
930   Если (UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(GetClass()))
932     Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(AnimBlueprintClass->ClassGeneratedBy))
934       Если (Blueprint->GetObjectBeingDebugged() == this)
936         Если ((CurrentLifeTimerScrubPosition == LifeTimer) && (Proxy.GetDeltaSeconds() > 0.0f))
938           Вызывает AnimBlueprintClass->GetAnimBlueprintDebugData().TakeSnapshot(this)
```

<a id="sym-1313532"></a>

## UAnimInstance::DispatchQueuedAnimEvents

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 947 · function

```
void UAnimInstance::DispatchQueuedAnimEvents()
```

AST · строки 947–995

```
950 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
951 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent();
954 Если (SkelMeshComp && SkelMeshComp->bIsAutonomousTickPose && AnimNotifyCVars::bApplyUnfilteredMontageAnimNotifiesOnAutonomousTickPose)
956   Вызывает NotifyQueue.ApplyMontageNotifies(Proxy)
960 Вызывает TriggerAnimNotifies(Proxy.GetDeltaSeconds())
963 Вызывает TriggerQueuedMontageEvents()
967 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
970   Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
971   Вызывает ensure(MontageInstance)
972   Если (MontageInstance && !MontageInstance->IsValid())
975     Вызывает ClearMontageInstanceReferences(*MontageInstance)
977     Операция — delete MontageInstance
978     Вызывает MontageInstances.RemoveAt(InstanceIndex)
979     Операция — --InstanceIndex
981     Если (MontageInstances.Num() == 0)
983       Вызывает OnAllMontageInstancesEnded.Broadcast()
990 Если (SkelMeshComp)
992   Записывает в bHasDispatchedMontageNotifiesThisTick значение SkelMeshComp->bIsAutonomousTickPose && SkelMeshComp->PoseTickedThisFrame()
993   Записывает в bHasDispatchedAnimGraphNotifiesThisTick значение SkelMeshComp->bIsAutonomousTickPose && !NeedsUpdate() && SkelMeshComp->PoseTickedThisFrame()
```

<a id="sym-1313533"></a>

## UAnimInstance::ClearQueuedAnimEvents

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 997 · function

```
void UAnimInstance::ClearQueuedAnimEvents(bool bShouldUpdateActiveAnimNotifiesSinceLastTick)
```

AST · строки 997–1013

```
999 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
1001 Если (bShouldUpdateActiveAnimNotifiesSinceLastTick)
1004   Вызывает Proxy.UpdateActiveAnimNotifiesSinceLastTick(NotifyQueue)
1006 Иначе
1009   Вызывает Proxy.ActiveAnimNotifiesSinceLastTick.Append(NotifyQueue.AnimNotifies)
1012 Вызывает NotifyQueue.Reset(GetSkelMeshComponent())
```

<a id="sym-1313534"></a>

## UAnimInstance::ParallelUpdateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1015 · function

```
void UAnimInstance::ParallelUpdateAnimation()
```

AST · строки 1015–1018

```
1017 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().UpdateAnimation()
```

<a id="sym-1313535"></a>

## UAnimInstance::NeedsImmediateUpdate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1020 · function

```
bool UAnimInstance::NeedsImmediateUpdate(float DeltaSeconds,bool bNeedsValidRootMotion) const
```

AST с фрагментами · строки 1020–1044

```
1022 Объявляет — const bool bUseParallelUpdateAnimation = (GetDefault<UEngine>()->bAllowMultiThreadedAnimationUpdate && bUseMultiThreadedAnimationUpdate) || (CVarForceUseParallelAnimUpdate.GetValueOnGameThread() != 0);
1023 Ветка препроцессора — #if WITH_EDITOR
1024   Объявляет — UAnimBlueprintGeneratedClass* GeneratedClass = Cast<UAnimBlueprintGeneratedClass>(GetClass());
1025   Объявляет — UBlueprint* Blueprint = GeneratedClass ? Cast<UBlueprint>(GeneratedClass->ClassGeneratedBy) : nullptr;
1028 Возвращает (bNeedsValidRootMotion && RootMotionMode == ERootMotionMode::RootMotionFromEverything) || !CanRunParallelWork() || GIntraFrameDebuggingGameThread || #if WITH_EDITOR // Force the debugged object to run its anim graph on the game thread if it is being debugged // Also force onto the game thread if breakpoints are set. This will force the anim BP to break even if // the target object is not set for debug // This ensures that it uses the persistent ubergraph frame and debugging facilities are available like // watches, breakpoints etc. (Blueprint && (Blueprint->GetObjectBeingDebugged() == this || FKismetDebugUtilities::BlueprintHasBreakpoints(Blueprint))) || #endif CVarUseParallelAnimUpdate.GetValueOnGameThread() == 0 || CVarUseParallelAnimationEvaluation.GetValueOnGameThread() == 0 || !bUseParallelUpdateAnimation || DeltaSeconds == 0.0f
```

<a id="sym-1313536"></a>

## UAnimInstance::NeedsUpdate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1046 · function

```
bool UAnimInstance::NeedsUpdate() const
```

AST с фрагментами · строки 1046–1051

```
1048 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bNeedsUpdate;
1050 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313537"></a>

## UAnimInstance::IsInitialized

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1053 · function

```
bool UAnimInstance::IsInitialized() const
```

Возвращает результат применения оператора ! к bUninitialized.

AST · строки 1053–1056

```
1055 Возвращает !bUninitialized
```

<a id="sym-1313538"></a>

## UAnimInstance::PreEvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1058 · function

```
void UAnimInstance::PreEvaluateAnimation()
```

AST · строки 1058–1061

```
1060 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().PreEvaluateAnimation(this)
```

<a id="sym-1313539"></a>

## UAnimInstance::ParallelCanEvaluate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1063 · function

```
bool UAnimInstance::ParallelCanEvaluate(const USkeletalMesh * InSkeletalMesh) const
```

AST · строки 1063–1067

```
1065 Объявляет — const FAnimInstanceProxy& Proxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
1066 Возвращает Proxy.GetRequiredBones().IsValid() && (Proxy.GetRequiredBones().GetAsset() == InSkeletalMesh)
```

<a id="sym-1313540"></a>

## UAnimInstance::ParallelEvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1069 · function

```
void UAnimInstance::ParallelEvaluateAnimation(bool bForceRefPose,const USkeletalMesh * InSkeletalMesh,FBlendedHeapCurve & OutCurve,FCompactPose & OutPose)
```

AST · строки 1069–1074

```
1071 Объявляет — UE::Anim::FHeapAttributeContainer Attributes;
1072 Объявляет — FParallelEvaluationData EvalData = { OutCurve, OutPose, Attributes };
1073 Вызывает ParallelEvaluateAnimation(bForceRefPose, InSkeletalMesh, EvalData)
```

<a id="sym-1313541"></a>

## UAnimInstance::ParallelEvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1076 · function

```
void UAnimInstance::ParallelEvaluateAnimation(bool bForceRefPose,const USkeletalMesh * InSkeletalMesh,FParallelEvaluationData & OutEvaluationData)
```

AST · строки 1076–1106

```
1078 Вызывает LLM_SCOPE(ELLMTag::Animation)
1079 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
1080 Вызывает OutEvaluationData.OutPose.SetBoneContainer(&Proxy.GetRequiredBones())
1082 Объявляет — FMemMark Mark(FMemStack::Get());
1085 Объявляет — UE::Anim::FCachedPoseScope CachedPoseScope;
1087 Если ( !bForceRefPose )
1090   Объявляет — FPoseContext EvaluationContext(&Proxy);
1091   Вызывает EvaluationContext.ResetToRefPose()
1094   Вызывает Proxy.EvaluateAnimation(EvaluationContext)
1097   Вызывает OutEvaluationData.OutCurve.CopyFrom(EvaluationContext.Curve)
1098   Вызывает OutEvaluationData.OutPose.CopyBonesFrom(EvaluationContext.Pose)
1100   Вызывает OutEvaluationData.OutAttributes.CopyFrom(EvaluationContext.CustomAttributes)
1102 Иначе
1104   Вызывает OutEvaluationData.OutPose.ResetToRefPose()
```

<a id="sym-1313542"></a>

## UAnimInstance::PostEvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1108 · function

```
void UAnimInstance::PostEvaluateAnimation()
```

AST · строки 1108–1119

```
1110 Вызывает LLM_SCOPE(ELLMTag::Animation)
1111 Вызывает NativePostEvaluateAnimation()
1114 Вызывает SCOPE_CYCLE_COUNTER(STAT_BlueprintPostEvaluateAnimation)
1115 Вызывает BlueprintPostEvaluateAnimation()
1118 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().PostEvaluate(this)
```

<a id="sym-1313543"></a>

## UAnimInstance::FinalizeAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1121 · function

```
void UAnimInstance::FinalizeAnimation(bool bWasEvaluated)
```

AST · строки 1121–1125

```
1123 Вызывает LLM_SCOPE(ELLMTag::Animation)
1124 Вызывает NativeFinalizeAnimation(bWasEvaluated)
```

<a id="sym-1313544"></a>

## UAnimInstance::NativeInitializeAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1127 · function

```
void UAnimInstance::NativeInitializeAnimation()
```

AST · строки 1127–1129

```
1128 Пустое тело функции.
```

<a id="sym-1313545"></a>

## UAnimInstance::NativeLinkedAnimationLayersInitialized

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1131 · function

```
void UAnimInstance::NativeLinkedAnimationLayersInitialized()
```

AST · строки 1131–1133

```
1132 Пустое тело функции.
```

<a id="sym-1313546"></a>

## UAnimInstance::NativeUpdateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1135 · function

```
void UAnimInstance::NativeUpdateAnimation(float DeltaSeconds)
```

AST · строки 1135–1137

```
1136 Пустое тело функции.
```

<a id="sym-1313547"></a>

## UAnimInstance::NativeThreadSafeUpdateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1139 · function

```
void UAnimInstance::NativeThreadSafeUpdateAnimation(float DeltaSeconds)
```

AST · строки 1139–1141

```
1140 Пустое тело функции.
```

<a id="sym-1313548"></a>

## UAnimInstance::NativePostEvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1143 · function

```
void UAnimInstance::NativePostEvaluateAnimation()
```

AST · строки 1143–1145

```
1144 Пустое тело функции.
```

<a id="sym-1313549"></a>

## UAnimInstance::NativeFinalizeAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1147 · function

```
void UAnimInstance::NativeFinalizeAnimation(bool bWasEvaluated)
```

AST · строки 1147–1149

```
1148 Пустое тело функции.
```

<a id="sym-1313550"></a>

## UAnimInstance::NativeUninitializeAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1151 · function

```
void UAnimInstance::NativeUninitializeAnimation()
```

AST · строки 1151–1153

```
1152 Пустое тело функции.
```

<a id="sym-1313551"></a>

## UAnimInstance::NativeBeginPlay

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1155 · function

```
void UAnimInstance::NativeBeginPlay()
```

AST · строки 1155–1158

```
1156 Пустое тело функции.
```

<a id="sym-1313552"></a>

## UAnimInstance::AddNativeTransitionBinding

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1160 · function

```
void UAnimInstance::AddNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,const FCanTakeTransition & NativeTransitionDelegate,const FName & TransitionName)
```

AST · строки 1160–1163

```
1162 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().AddNativeTransitionBinding(MachineName, PrevStateName, NextStateName, NativeTransitionDelegate, TransitionName)
```

<a id="sym-1313553"></a>

## UAnimInstance::HasNativeTransitionBinding

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1165 · function

```
bool UAnimInstance::HasNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,FName & OutBindingName)
```

AST · строки 1165–1168

```
1167 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().HasNativeTransitionBinding(MachineName, PrevStateName, NextStateName, OutBindingName)
```

<a id="sym-1313554"></a>

## UAnimInstance::AddNativeStateEntryBinding

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1170 · function

```
void UAnimInstance::AddNativeStateEntryBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeEnteredDelegate)
```

AST · строки 1170–1173

```
1172 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().AddNativeStateEntryBinding(MachineName, StateName, NativeEnteredDelegate)
```

<a id="sym-1313555"></a>

## UAnimInstance::HasNativeStateEntryBinding

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1175 · function

```
bool UAnimInstance::HasNativeStateEntryBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

AST · строки 1175–1178

```
1177 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().HasNativeStateEntryBinding(MachineName, StateName, OutBindingName)
```

<a id="sym-1313556"></a>

## UAnimInstance::AddNativeStateExitBinding

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1180 · function

```
void UAnimInstance::AddNativeStateExitBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeExitedDelegate)
```

AST · строки 1180–1183

```
1182 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().AddNativeStateExitBinding(MachineName, StateName, NativeExitedDelegate)
```

<a id="sym-1313557"></a>

## UAnimInstance::HasNativeStateExitBinding

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1185 · function

```
bool UAnimInstance::HasNativeStateExitBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

AST · строки 1185–1188

```
1187 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().HasNativeStateExitBinding(MachineName, StateName, OutBindingName)
```

<a id="sym-1313558"></a>

## OutputCurveMap

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1190 · function

```
void OutputCurveMap(TMap<FName,float> & CurveMap,UCanvas * Canvas,FDisplayDebugManager & DisplayDebugManager,float Indent)
```

AST · строки 1190–1200

```
1192 Объявляет — TArray<FName> Names;
1193 Вызывает CurveMap.GetKeys(Names)
1194 Вызывает Names.Sort(FNameLexicalLess())
1195 Перебор — for (FName CurveName : Names)
1197   Объявляет — FString CurveEntry = FString::Printf(TEXT("%s: %.3f"), *CurveName.ToString(), CurveMap[CurveName]);
1198   Вызывает DisplayDebugManager.DrawString(CurveEntry, Indent)
```

<a id="sym-1313559"></a>

## OutputTickRecords

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1202 · function

```
void OutputTickRecords(const TArray<FAnimTickRecord> & Records,UCanvas * Canvas,float Indent,const int32 HighlightIndex,FLinearColor TextColor,FLinearColor HighlightColor,FLinearColor InactiveColor,FDisplayDebugManager & DisplayDebugManager,bool bFullBlendspaceDisplay)
```

AST · строки 1202–1320

```
1204 Цикл — for (int32 PlayerIndex = 0; PlayerIndex < Records.Num(); ++PlayerIndex)
1206   Объявляет — const FAnimTickRecord& Player = Records[PlayerIndex];
1209   Если (HighlightIndex != INDEX_NONE && Player.bIsExclusiveLeader && PlayerIndex != HighlightIndex)
1211     Вызывает DisplayDebugManager.SetLinearDrawColor(FLinearColor::Red)
1212     Объявляет — FString PlayerEntry = FString::Printf(TEXT("%i) %s (%s) W(%.f%%) - Push to ungrouped as it failed to be leader."), PlayerIndex, *Player.SourceAsset->GetName(), *Player.SourceAsset->GetClass()->GetName(), Player.EffectiveBlendWeight*100.f);
1214     Вызывает DisplayDebugManager.DrawString(PlayerEntry, Indent)
1215     Переходит к следующей итерации — continue;
1218   Вызывает DisplayDebugManager.SetLinearDrawColor((PlayerIndex == HighlightIndex) ? HighlightColor : TextColor)
1220   Объявляет — FString PlayerEntry = FString::Printf(TEXT("%i) %s (%s) W(%.f%%)"), PlayerIndex, *Player.SourceAsset->GetName(), *Player.SourceAsset->GetClass()->GetName(), Player.EffectiveBlendWeight*100.f);
1224   Если (UAnimSequenceBase* AnimSeqBase = Cast<UAnimSequenceBase>(Player.SourceAsset))
1226     Обновляет PlayerEntry операцией += с FString::Printf(TEXT(" P(%.2f/%.2f)"), Player.TimeAccumulator != nullptr ? *Player.TimeAccumulator : 0.f, AnimSeqBase->GetPlayLength())
1229   Иначе
1231     Обновляет PlayerEntry операцией += с FString::Printf(TEXT(" P(%.2f)"), Player.TimeAccumulator != nullptr ? *Player.TimeAccumulator : 0.f)
1236   Если (HighlightIndex != INDEX_NONE)
1238     Объявляет — FName PrevMarkerName = NAME_None;
1239     Объявляет — FName NextMarkerName = NAME_None;
1241     Объявляет — TConstArrayView<FAnimSyncMarker> AuthoredMarkerNames;
1243     Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Player.SourceAsset))
1245       Записывает в AuthoredMarkerNames значение AnimSequence->AuthoredSyncMarkers
1247     Иначе
1247       Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(Player.SourceAsset))
1249         Записывает в AuthoredMarkerNames значение AnimMontage->MarkerData.AuthoredSyncMarkers
1251       Иначе
1251         Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(Player.SourceAsset))
1253           Записывает в AuthoredMarkerNames значение BlendSpace->GetAuthoredSyncMarkers()
1256     Если (!AuthoredMarkerNames.IsEmpty())
1258       Если (AuthoredMarkerNames.IsValidIndex(Player.MarkerTickRecord->PreviousMarker.MarkerIndex))
1260         Записывает в PrevMarkerName значение AuthoredMarkerNames[Player.MarkerTickRecord->PreviousMarker.MarkerIndex].MarkerName
1263       Если (AuthoredMarkerNames.IsValidIndex(Player.MarkerTickRecord->NextMarker.MarkerIndex))
1265         Записывает в NextMarkerName значение AuthoredMarkerNames[Player.MarkerTickRecord->NextMarker.MarkerIndex].MarkerName
1269     Обновляет PlayerEntry операцией += с FString::Printf(TEXT(" Prev(%s, i:%d, t:%.3f) Next(%s, i:%d, t:%.3f)"), *PrevMarkerName.ToString(), Player.MarkerTickRecord->PreviousMarker.MarkerIndex, Player.MarkerTickRecord->PreviousMarker.TimeToMarker, *NextMarkerName.ToString(), Player.MarkerTickRecord->NextMarker.MarkerIndex, Player.MarkerTickRecord->NextMarker.TimeToMarker)
1274   Вызывает DisplayDebugManager.DrawString(PlayerEntry, Indent)
1276   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Player.SourceAsset))
1278     Если (bFullBlendspaceDisplay && Player.BlendSpace.BlendSampleDataCache && Player.BlendSpace.BlendSampleDataCache->Num() > 0)
1280       Объявляет — TArray<FBlendSampleData> SampleData = *Player.BlendSpace.BlendSampleDataCache;
1281       Вызывает SampleData.Sort([](const FBlendSampleData& L, const FBlendSampleData& R) { return L.SampleDataIndex < R.SampleDataIndex; })
1283       Объявляет — FIndenter BlendspaceIndent(Indent);
1284       Объявляет — const FVector BlendSpacePosition(Player.BlendSpace.BlendSpacePositionX, Player.BlendSpace.BlendSpacePositionY, 0.f);
1285       Объявляет — FString BlendspaceHeader = FString::Printf(TEXT("Blendspace Input (%s)"), *BlendSpacePosition.ToString());
1286       Вызывает DisplayDebugManager.DrawString(BlendspaceHeader, Indent)
1288       Объявляет — const TArray<FBlendSample>& BlendSamples = BlendSpace->GetBlendSamples();
1290       Объявляет — int32 WeightedSampleIndex = 0;
1292       Цикл — for (int32 SampleIndex = 0; SampleIndex < BlendSamples.Num(); ++SampleIndex)
1294         Объявляет — const FBlendSample& BlendSample = BlendSamples[SampleIndex];
1296         Объявляет — float Weight = 0.f;
1297         Цикл — for (; WeightedSampleIndex < SampleData.Num(); ++WeightedSampleIndex)
1299           Объявляет — FBlendSampleData& WeightedSample = SampleData[WeightedSampleIndex];
1300           Если (WeightedSample.SampleDataIndex == SampleIndex)
1302             Обновляет Weight операцией += с WeightedSample.GetClampedWeight()
1304           Иначе
1304             Если (WeightedSample.SampleDataIndex > SampleIndex)
1306               Выходит из ближайшего цикла или switch — break;
1310         Объявляет — FIndenter SampleIndent(Indent);
1312         Вызывает DisplayDebugManager.SetLinearDrawColor((Weight > 0.f) ? TextColor : InactiveColor)
1314         Объявляет — FString SampleEntry = FString::Printf(TEXT("%s W:%.1f%%"), *BlendSample.Animation->GetName(), Weight*100.f);
1315         Вызывает DisplayDebugManager.DrawString(SampleEntry, Indent)
```

<a id="sym-1313560"></a>

## OutputTickRecords::__anon5aef07810402

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1281 · function

```
OutputTickRecords::__anon5aef07810402(const FBlendSampleData& L, const FBlendSampleData& R)
```

Лямбда AST · строки 1281–1281

```
1281 Захват лямбды — []
1281 Возвращает L.SampleDataIndex < R.SampleDataIndex
```

<a id="sym-1313561"></a>

## UAnimInstance::DisplayDebugInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1322 · function

```
void UAnimInstance::DisplayDebugInstance(FDisplayDebugManager & DisplayDebugManager,float & Indent)
```

AST · строки 1322–1349

```
1324 Вызывает DisplayDebugManager.SetLinearDrawColor(FLinearColor::Green)
1326 Если (USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent())
1328   Объявляет — const int32 MaxLODIndex = SkelMeshComp->MeshObject ? (SkelMeshComp->MeshObject->GetSkeletalMeshRenderData().LODRenderData.Num() - 1) : INDEX_NONE;
1329   Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
1331   Объявляет — FString DebugText = FString::Printf(TEXT("LOD(%d/%d) UpdateCounter(%d) EvalCounter(%d) CacheBoneCounter(%d) InitCounter(%d) DeltaSeconds(%.3f)"), SkelMeshComp->GetPredictedLODLevel(), MaxLODIndex, Proxy.GetUpdateCounter().Get(), Proxy.GetEvaluationCounter().Get(), Proxy.GetCachedBonesCounter().Get(), Proxy.GetInitializationCounter().Get(), Proxy.GetDeltaSeconds());
1335   Вызывает DisplayDebugManager.DrawString(DebugText, Indent)
1337   Если (SkelMeshComp->ShouldUseUpdateRateOptimizations())
1339     Если (FAnimUpdateRateParameters* UROParams = SkelMeshComp->AnimUpdateRateParams)
1341       Записывает в DebugText значение FString::Printf(TEXT("URO Rate(%d) SkipUpdate(%d) SkipEval(%d) Interp(%d)"), UROParams->UpdateRate, UROParams->ShouldSkipUpdate(), UROParams->ShouldSkipEvaluation(), UROParams->ShouldInterpolateSkippedFrames())
1345       Вызывает DisplayDebugManager.DrawString(DebugText, Indent)
```

<a id="sym-1313562"></a>

## UAnimInstance::DisplayDebug

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1351 · function

```
void UAnimInstance::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 1351–1593

```
1353 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
1355 Объявляет — float Indent = 0.f;
1357 Объявляет — FLinearColor TextYellow(0.86f, 0.69f, 0.f);
1358 Объявляет — FLinearColor TextWhite(0.9f, 0.9f, 0.9f);
1359 Объявляет — FLinearColor ActiveColor(0.1f, 0.6f, 0.1f);
1360 Объявляет — FLinearColor InactiveColor(0.2f, 0.2f, 0.2f);
1361 Объявляет — FLinearColor PoseSourceColor(0.5f, 0.25f, 0.5f);
1363 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1364 Вызывает DisplayDebugManager.SetFont(GEngine->GetSmallFont())
1365 Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1367 Объявляет — static FName CAT_SyncGroups("SyncGroups");
1368 Объявляет — static FName CAT_Montages("Montages");
1369 Объявляет — static FName CAT_Graph("Graph");
1370 Объявляет — static FName CAT_Curves("Curves");
1371 Объявляет — static FName CAT_Notifies("Notifies");
1372 Объявляет — static FName CAT_FullAnimGraph("FullGraph");
1373 Объявляет — static FName CAT_FullBlendspaceDisplay("FullBlendspaceDisplay");
1375 Объявляет — const bool bShowSyncGroups = DebugDisplay.IsCategoryToggledOn(CAT_SyncGroups, true);
1376 Объявляет — const bool bShowMontages = DebugDisplay.IsCategoryToggledOn(CAT_Montages, true);
1377 Объявляет — const bool bShowGraph = DebugDisplay.IsCategoryToggledOn(CAT_Graph, true);
1378 Объявляет — const bool bShowCurves = DebugDisplay.IsCategoryToggledOn(CAT_Curves, true);
1379 Объявляет — const bool bShowNotifies = DebugDisplay.IsCategoryToggledOn(CAT_Notifies, true);
1380 Объявляет — const bool bFullGraph = DebugDisplay.IsCategoryToggledOn(CAT_FullAnimGraph, false);
1381 Объявляет — const bool bFullBlendspaceDisplay = DebugDisplay.IsCategoryToggledOn(CAT_FullBlendspaceDisplay, true);
1383 Объявляет — FString Heading = FString::Printf(TEXT("Animation: %s"), *GetName());
1384 Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1387 Объявляет — FIndenter CustomDebugIndent(Indent);
1388 Вызывает DisplayDebugInstance(DisplayDebugManager, Indent)
1391 Если (bShowGraph && Proxy.HasRootNode())
1393   Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1395   Записывает в Heading значение FString::Printf(TEXT("Anim Node Tree"))
1396   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1398   Объявляет — const float NodeIndent = 8.f;
1399   Объявляет — const float LineIndent = 4.f;
1400   Объявляет — const float AttachLineLength = NodeIndent - LineIndent;
1402   Объявляет — FIndenter AnimNodeTreeIndent(Indent);
1404   Вызывает DebugDataCounter.Increment()
1405   Объявляет — FNodeDebugData NodeDebugData(this);
1406   Вызывает Proxy.GatherDebugData(NodeDebugData)
1408   Объявляет — TArray<FNodeDebugData::FFlattenedDebugData> FlattenedData = NodeDebugData.GetFlattenedDebugData();
1410   Объявляет — TArray<FVector2D> IndentLineStartCoord;
1412   Объявляет — int32 PrevChainID = -1;
1414   Перебор — for (FNodeDebugData::FFlattenedDebugData& Line : FlattenedData)
1416     Если (!Line.IsOnActiveBranch() && !bFullGraph)
1418       Переходит к следующей итерации — continue;
1420     Объявляет — float CurrIndent = Indent + (Line.Indent * NodeIndent);
1421     Объявляет — float CurrLineYBase = DisplayDebugManager.GetYPos() + DisplayDebugManager.GetMaxCharHeight();
1423     Если (PrevChainID != Line.ChainID)
1425       Объявляет — const int32 HalfStep = int32(DisplayDebugManager.GetMaxCharHeight() / 2);
1426       Вызывает DisplayDebugManager.ShiftYDrawPosition(float(HalfStep))
1430       Объявляет — int32 VerticalLineIndex = Line.Indent - 1;
1431       Если (IndentLineStartCoord.IsValidIndex(VerticalLineIndex))
1433         Объявляет — FVector2D LineStartCoord = IndentLineStartCoord[VerticalLineIndex];
1434         Записывает в IndentLineStartCoord[VerticalLineIndex] значение FVector2D(DisplayDebugManager.GetXPos(), CurrLineYBase)
1437         Если (FMath::IsNearlyEqual(LineStartCoord.X, DisplayDebugManager.GetXPos()))
1439           Объявляет — float EndX = DisplayDebugManager.GetXPos() + CurrIndent;
1440           Объявляет — float StartX = EndX - AttachLineLength;
1443           Вызывает Canvas->K2_DrawLine(FVector2D(StartX, CurrLineYBase), FVector2D(EndX, CurrLineYBase), 1.0f, ActiveColor)
1446           Вызывает Canvas->K2_DrawLine(FVector2D(StartX, LineStartCoord.Y), FVector2D(StartX, CurrLineYBase), 1.0f, ActiveColor)
1450       Обновляет CurrLineYBase операцией += с HalfStep
1454     Если (!IndentLineStartCoord.IsValidIndex(Line.Indent))
1456       Вызывает IndentLineStartCoord.AddZeroed(Line.Indent + 1 - IndentLineStartCoord.Num())
1458     Записывает в IndentLineStartCoord[Line.Indent] значение FVector2D(DisplayDebugManager.GetXPos(), CurrLineYBase)
1460     Записывает в PrevChainID значение Line.ChainID
1461     Объявляет — FLinearColor ItemColor = Line.bPoseSource ? PoseSourceColor : ActiveColor;
1462     Вызывает DisplayDebugManager.SetLinearDrawColor(Line.IsOnActiveBranch() ? ItemColor : InactiveColor)
1463     Вызывает DisplayDebugManager.DrawString(Line.DebugLine, CurrIndent)
1467 Если (bShowSyncGroups)
1469   Объявляет — FIndenter AnimIndent(Indent);
1472   Объявляет — const FAnimInstanceProxy::FSyncGroupMap& SyncGroupMap = GetProxyOnGameThread<FAnimInstanceProxy>().GetSyncGroupMapRead();
1473   Объявляет — const TArray<FAnimTickRecord>& UngroupedActivePlayers = GetProxyOnGameThread<FAnimInstanceProxy>().GetUngroupedActivePlayersRead();
1475   Записывает в Heading значение FString::Printf(TEXT("SyncGroups: %i"), SyncGroupMap.Num())
1476   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1478   Перебор — for (const auto& SyncGroupPair : SyncGroupMap)
1480     Объявляет — FIndenter GroupIndent(Indent);
1481     Объявляет — const FAnimGroupInstance& SyncGroup = SyncGroupPair.Value;
1483     Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1485     Объявляет — FString GroupLabel = FString::Printf(TEXT("Group %s - Players %i"), *SyncGroupPair.Key.ToString(), SyncGroup.ActivePlayers.Num());
1486     Вызывает DisplayDebugManager.DrawString(GroupLabel, Indent)
1488     Если (SyncGroup.ActivePlayers.Num() > 0)
1490       Вызывает check(SyncGroup.GroupLeaderIndex != -1)
1491       Вызывает OutputTickRecords(SyncGroup.ActivePlayers, Canvas, Indent, SyncGroup.GroupLeaderIndex, TextWhite, ActiveColor, InactiveColor, DisplayDebugManager, bFullBlendspaceDisplay)
1495   Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1497   Записывает в Heading значение FString::Printf(TEXT("Ungrouped: %i"), UngroupedActivePlayers.Num())
1498   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1500   Вызывает DisplayDebugManager.SetLinearDrawColor(TextWhite)
1502   Вызывает OutputTickRecords(UngroupedActivePlayers, Canvas, Indent, -1, TextWhite, ActiveColor, InactiveColor, DisplayDebugManager, bFullBlendspaceDisplay)
1505 Если (bShowMontages)
1507   Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1509   Записывает в Heading значение FString::Printf(TEXT("Montages: %i"), MontageInstances.Num())
1510   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1512   Цикл — for (int32 MontageIndex = 0; MontageIndex < MontageInstances.Num(); ++MontageIndex)
1514     Объявляет — FIndenter PlayerIndent(Indent);
1516     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[MontageIndex];
1518     Если (MontageInstance != nullptr && MontageInstance->Montage != nullptr)
1520       Вызывает DisplayDebugManager.SetLinearDrawColor((MontageInstance->IsActive()) ? ActiveColor : TextWhite)
1522       Объявляет — FString MontageEntry = FString::Printf(TEXT("%i) %s CurrSec: %s NextSec: %s W:%.2f DW:%.2f"), MontageIndex, *MontageInstance->Montage->GetName(), *MontageInstance->GetCurrentSection().ToString(), *MontageInstance->GetNextSection().ToString(), MontageInstance->GetWeight(), MontageInstance->GetDesiredWeight());
1523       Вызывает DisplayDebugManager.DrawString(MontageEntry, Indent)
1528 Если (bShowNotifies)
1530   Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1532   Записывает в Heading значение FString::Printf(TEXT("Active Notify States: %i"), ActiveAnimNotifyState.Num())
1533   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1535   Вызывает DisplayDebugManager.SetLinearDrawColor(TextWhite)
1537   Цикл — for (int32 NotifyIndex = 0; NotifyIndex < ActiveAnimNotifyState.Num(); ++NotifyIndex)
1539     Объявляет — FIndenter NotifyIndent(Indent);
1541     Объявляет — const FAnimNotifyEvent& NotifyState = ActiveAnimNotifyState[NotifyIndex];
1543     Объявляет — FString NotifyEntry = FString::Printf(TEXT("%i) %s Class: %s Dur:%.3f"), NotifyIndex, *NotifyState.NotifyName.ToString(), *NotifyState.NotifyStateClass->GetName(), NotifyState.GetDuration());
1544     Вызывает DisplayDebugManager.DrawString(NotifyEntry, Indent)
1548 Если (bShowCurves)
1550   Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1552   Записывает в Heading значение FString::Printf(TEXT("Curves"))
1553   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1556   Объявляет — FIndenter CurveIndent(Indent);
1558   Записывает в Heading значение FString::Printf(TEXT("Morph Curves: %i"), Proxy.GetAnimationCurves(EAnimCurveType::MorphTargetCurve).Num())
1559   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1561   Вызывает DisplayDebugManager.SetLinearDrawColor(TextWhite)
1564   Объявляет — FIndenter MorphCurveIndent(Indent);
1565   Вызывает OutputCurveMap(Proxy.GetAnimationCurves(EAnimCurveType::MorphTargetCurve), Canvas, DisplayDebugManager, Indent)
1568   Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1570   Записывает в Heading значение FString::Printf(TEXT("Material Curves: %i"), Proxy.GetAnimationCurves(EAnimCurveType::MaterialCurve).Num())
1571   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1573   Вызывает DisplayDebugManager.SetLinearDrawColor(TextWhite)
1576   Объявляет — FIndenter MaterialCurveIndent(Indent);
1577   Вызывает OutputCurveMap(Proxy.GetAnimationCurves(EAnimCurveType::MaterialCurve), Canvas, DisplayDebugManager, Indent)
1580   Вызывает DisplayDebugManager.SetLinearDrawColor(TextYellow)
1582   Записывает в Heading значение FString::Printf(TEXT("Event Curves: %i"), Proxy.GetAnimationCurves(EAnimCurveType::AttributeCurve).Num())
1583   Вызывает DisplayDebugManager.DrawString(Heading, Indent)
1585   Вызывает DisplayDebugManager.SetLinearDrawColor(TextWhite)
1588   Объявляет — FIndenter EventCurveIndent(Indent);
1589   Вызывает OutputCurveMap(Proxy.GetAnimationCurves(EAnimCurveType::AttributeCurve), Canvas, DisplayDebugManager, Indent)
```

<a id="sym-1313563"></a>

## UAnimInstance::ResetDynamics

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1595 · function

```
void UAnimInstance::ResetDynamics(ETeleportType InTeleportType)
```

AST · строки 1595–1598

```
1597 Записывает в PendingDynamicResetTeleportType значение FMath::Max(InTeleportType, PendingDynamicResetTeleportType)
```

<a id="sym-1313564"></a>

## UAnimInstance::ResetDynamics

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1600 · function

```
void UAnimInstance::ResetDynamics()
```

AST · строки 1600–1604

```
1602 Вызывает LLM_SCOPE(ELLMTag::Animation)
1603 Вызывает ResetDynamics(ETeleportType::ResetPhysics)
```

<a id="sym-1313565"></a>

## UAnimInstance::GetLODLevel

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1607 · function

```
int32 UAnimInstance::GetLODLevel() const
```

AST с фрагментами · строки 1607–1613

```
1609 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent();
1610 Вызывает check(SkelMeshComp)
1612 Возвращает SkelMeshComp->GetPredictedLODLevel()
```

<a id="sym-1313566"></a>

## UAnimInstance::RecalcRequiredBones

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1615 · function

```
void UAnimInstance::RecalcRequiredBones()
```

AST с фрагментами · строки 1615–1629

```
1617 Вызывает LLM_SCOPE(ELLMTag::Animation)
1618 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent();
1619 Вызывает check( SkelMeshComp )
1621 Если ( SkelMeshComp->GetSkeletalMeshAsset() && SkelMeshComp->GetSkeletalMeshAsset()->GetSkeleton() )
1623   Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().RecalcRequiredBones(SkelMeshComp, SkelMeshComp->GetSkeletalMeshAsset())
1625 Иначе
1625   Если ( CurrentSkeleton != NULL )
1627     Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().RecalcRequiredBones(SkelMeshComp, CurrentSkeleton)
```

<a id="sym-1313567"></a>

## UAnimInstance::RecalcRequiredCurves

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1631 · function

```
void UAnimInstance::RecalcRequiredCurves(const UE::Anim::FCurveFilterSettings & InCurveFilterSettings)
```

AST · строки 1631–1634

```
1633 Вызывает GetProxyOnGameThread<FAnimInstanceProxy>().RecalcRequiredCurves(InCurveFilterSettings)
```

<a id="sym-1313568"></a>

## UAnimInstance::GetSkelMeshComponentChecked

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1636 · function

```
USkeletalMeshComponent * UAnimInstance::GetSkelMeshComponentChecked() const
```

AST · строки 1636–1639

```
1638 Возвращает CastChecked<USkeletalMeshComponent>(GetOuter())
```

<a id="sym-1313569"></a>

## UAnimInstance::GetSkelMeshComponentUnchecked

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1641 · function

```
USkeletalMeshComponent * UAnimInstance::GetSkelMeshComponentUnchecked() const
```

AST · строки 1641–1644

```
1643 Возвращает Cast<USkeletalMeshComponent>(GetOuter())
```

<a id="sym-1313570"></a>

## UAnimInstance::Serialize

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1646 · function

```
void UAnimInstance::Serialize(FArchive & Ar)
```

AST · строки 1646–1678

```
1648 Вызывает Super::Serialize(Ar)
1653 Операция — Ar << GetProxyOnAnyThread<FAnimInstanceProxy>().GetRequiredBones()
1655 Если (Ar.IsMigratingRemoteObjects())
1657   Объявляет — uint8 BitFields = 0;
1658   Обновляет BitFields операцией |= с (bUpdateAnimationEnabled << 0)
1659   Обновляет BitFields операцией |= с (bUninitialized << 1)
1660   Обновляет BitFields операцией |= с (bHasDispatchedAnimGraphNotifiesThisTick << 2)
1661   Обновляет BitFields операцией |= с (bHasDispatchedMontageNotifiesThisTick << 3)
1663   Операция — Ar << BitFields
1665   Если (Ar.IsLoading())
1667     Записывает в bUpdateAnimationEnabled значение (BitFields & (1 << 0)) ? 1 : 0
1668     Записывает в bUninitialized значение (BitFields & (1 << 1)) ? 1 : 0
1669     Записывает в bHasDispatchedAnimGraphNotifiesThisTick значение (BitFields & (1 << 2)) ? 1 : 0
1670     Записывает в bHasDispatchedMontageNotifiesThisTick значение (BitFields & (1 << 3)) ? 1 : 0
```

<a id="sym-1313571"></a>

## UAnimInstance::CanTransitionSignature

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1680 · function

```
bool UAnimInstance::CanTransitionSignature() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1680–1683

```
1682 Возвращает false
```

<a id="sym-1313572"></a>

## UAnimInstance::BeginDestroy

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1685 · function

```
void UAnimInstance::BeginDestroy()
```

AST · строки 1685–1728

```
1687 Ветка препроцессора — #if DO_CHECK
1688   Если (GetOuter() && GetOuter()->IsA<USkeletalMeshComponent>())
1690     Вызывает check(!IsRunningParallelEvaluation())
1693 Если (AnimInstanceProxy != nullptr)
1695   Вызывает DestroyAnimInstanceProxy(AnimInstanceProxy)
1696   Записывает в AnimInstanceProxy значение nullptr
1699 Ветка препроцессора — #if WITH_EDITOR
1700   Если (!HasAnyFlags(RF_ClassDefaultObject))
1702     Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.RemoveAll(this)
1706 Если (MontageCVars::bCleanupMontageInstancesOnDestroy)
1708   Если (MontageInstances.Num() > 0)
1710     Цикл — for (int32 Index = 0; Index < MontageInstances.Num(); ++Index)
1712       Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[Index];
1713       Если (ensure(MontageInstance != nullptr))
1715         Вызывает ClearMontageInstanceReferences(*MontageInstance)
1716         Операция — delete MontageInstance
1720     Вызывает MontageInstances.Empty()
1721     Вызывает ActiveMontagesMap.Empty()
1725 Вызывает Super::BeginDestroy()
1727 Вызывает TRACE_OBJECT_LIFETIME_END(this)
```

<a id="sym-1313573"></a>

## UAnimInstance::PostInitProperties

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1730 · function

```
void UAnimInstance::PostInitProperties()
```

AST · строки 1730–1739

```
1732 Вызывает Super::PostInitProperties()
1734 Если (AnimInstanceProxy == nullptr)
1736   Записывает в AnimInstanceProxy значение CreateAnimInstanceProxy()
1737   Вызывает check(AnimInstanceProxy != nullptr)
```

<a id="sym-1313574"></a>

## UAnimInstance::AddCurveValue

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1741 · function

```
void UAnimInstance::AddCurveValue(const FName & CurveName,float Value,bool bMorphtarget,bool bMaterial)
```

AST · строки 1741–1744

```
1743 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AddCurveValue(CurveName, Value, bMorphtarget, bMaterial)
```

<a id="sym-1313575"></a>

## UAnimInstance::UpdateCurvesToComponents

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1746 · function

```
void UAnimInstance::UpdateCurvesToComponents(USkeletalMeshComponent * Component)
```

AST · строки 1746–1757

```
1749 Если (Component)
1754   Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
1755   Вызывает Component->ApplyAnimationCurvesToComponent(&Proxy.GetAnimationCurves(EAnimCurveType::MaterialCurve), &Proxy.GetAnimationCurves(EAnimCurveType::MorphTargetCurve))
```

<a id="sym-1313576"></a>

## UAnimInstance::AppendAnimationCurveList

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1759 · function

```
void UAnimInstance::AppendAnimationCurveList(EAnimCurveType Type,TMap<FName,float> & InOutCurveList) const
```

AST · строки 1759–1762

```
1761 Вызывает InOutCurveList.Append(GetProxyOnAnyThread<FAnimInstanceProxy>().GetAnimationCurves(Type))
```

<a id="sym-1313577"></a>

## UAnimInstance::GetAnimationCurveList

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1764 · function

```
void UAnimInstance::GetAnimationCurveList(EAnimCurveType Type,TMap<FName,float> & InOutCurveList) const
```

Передаёт управление AppendAnimationCurveList с аргументами Type, InOutCurveList. Сам вызов записан как отдельная инструкция.

AST · строки 1764–1767

```
1766 Вызывает AppendAnimationCurveList(Type, InOutCurveList)
```

<a id="sym-1313578"></a>

## UAnimInstance::GetAnimationCurveList

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1769 · function

```
const TMap<FName,float> & UAnimInstance::GetAnimationCurveList(EAnimCurveType Type) const
```

Границы Ctags · строки 1769–1772

```
1771 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetAnimationCurves(Type)
```

<a id="sym-1313579"></a>

## UAnimInstance::RefreshCurves

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1774 · function

```
void UAnimInstance::RefreshCurves(USkeletalMeshComponent * Component)
```

Передаёт управление UpdateCurvesToComponents с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 1774–1777

```
1776 Вызывает UpdateCurvesToComponents(Component)
```

<a id="sym-1313580"></a>

## UAnimInstance::ResetAnimationCurves

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1779 · function

```
void UAnimInstance::ResetAnimationCurves()
```

AST · строки 1779–1782

```
1781 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().ResetAnimationCurves()
```

<a id="sym-1313581"></a>

## UAnimInstance::CopyCurveValues

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1784 · function

```
void UAnimInstance::CopyCurveValues(const UAnimInstance & InSourceInstance)
```

AST · строки 1784–1793

```
1786 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
1787 Объявляет — const FAnimInstanceProxy& SourceProxy = InSourceInstance.GetProxyOnAnyThread<FAnimInstanceProxy>();
1789 Цикл — for (uint8 i = 0; i < (uint8)EAnimCurveType::MaxAnimCurveType; i++)
1791   Записывает в Proxy.GetAnimationCurves((EAnimCurveType)i) значение SourceProxy.GetAnimationCurves((EAnimCurveType)i)
```

<a id="sym-1313582"></a>

## UAnimInstance::UpdateCurvesToEvaluationContext

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1795 · function

```
void UAnimInstance::UpdateCurvesToEvaluationContext(const FAnimationEvaluationContext & InContext)
```

AST · строки 1795–1798

```
1797 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().UpdateCurvesToEvaluationContext(InContext)
```

<a id="sym-1313583"></a>

## UAnimInstance::UpdateCurvesPostEvaluation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1800 · function

```
void UAnimInstance::UpdateCurvesPostEvaluation()
```

AST · строки 1800–1803

```
1802 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().UpdateCurvesPostEvaluation(GetSkelMeshComponent())
```

<a id="sym-1313584"></a>

## UAnimInstance::HasMorphTargetCurves

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1805 · function

```
bool UAnimInstance::HasMorphTargetCurves() const
```

AST · строки 1805–1808

```
1807 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetAnimationCurves(EAnimCurveType::MorphTargetCurve).Num() > 0
```

<a id="sym-1313585"></a>

## UAnimInstance::HasActiveCurves

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1810 · function

```
bool UAnimInstance::HasActiveCurves() const
```

AST · строки 1810–1813

```
1812 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().HasActiveCurves()
```

<a id="sym-1313586"></a>

## UAnimInstance::GetDeltaSeconds

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1815 · function

```
float UAnimInstance::GetDeltaSeconds() const
```

AST · строки 1815–1818

```
1817 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetDeltaSeconds()
```

<a id="sym-1313587"></a>

## UAnimInstance::TriggerAnimNotifies

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 1820 · function

```
void UAnimInstance::TriggerAnimNotifies(float DeltaSeconds,ENotifyTriggerMode Mode)
```

AST с фрагментами · строки 1820–2038

```
1822 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimTriggerAnimNotifies)
1823 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent();
1827 Объявляет — TOptional<FMemMark> MaybeMark;
1828 Объявляет — FMemStack& MemStack = FMemStack::Get();
1829 Если (MemStack.GetNumMarks() == 0)
1831   Вызывает MaybeMark.Emplace(MemStack)
1835 Объявляет — TArray<FAnimNotifyEvent> NewActiveAnimNotifyState;
1836 Вызывает NewActiveAnimNotifyState.Reserve(NotifyQueue.AnimNotifies.Num())
1838 Объявляет — TArray<FAnimNotifyEventReference> NewActiveAnimNotifyEventReference;
1839 Вызывает NewActiveAnimNotifyEventReference.Reserve(NotifyQueue.AnimNotifies.Num())
1842 Объявляет — const bool bForceMontageOnly = Mode == ENotifyTriggerMode::ForceMontageOnly;
1843 Объявляет — const bool bForceAnimGraphOnly = Mode == ENotifyTriggerMode::ForceAnimGraphOnly;
1846 Если (bForceMontageOnly || bForceAnimGraphOnly)
1848   Объявляет — TArray<FAnimNotifyEventReference, FAnimStackAllocator> FilteredAnimNotifies;
1849   Вызывает FilteredAnimNotifies.Reserve(NotifyQueue.AnimNotifies.Num())
1851   Перебор — for (FAnimNotifyEventReference& Notify : NotifyQueue.AnimNotifies)
1853     Объявляет — const bool bIsFromMontage = Notify.GetContextData<UE::Anim::FAnimNotifyMontageInstanceContext>() != nullptr;
1854     Объявляет — const bool bFilterGraphNotify = !bIsFromMontage && bForceMontageOnly;
1855     Объявляет — const bool bFilterMontageNotify = bIsFromMontage && bForceAnimGraphOnly;
1857     Если (bFilterGraphNotify || bFilterMontageNotify)
1859       Переходит к следующей итерации — continue;
1862     Вызывает FilteredAnimNotifies.Push(Notify)
1865   Записывает в NotifyQueue.AnimNotifies значение MoveTemp(FilteredAnimNotifies)
1868 Объявляет — const bool bDispatchFromSourcesOnly = static_cast<EAnimNotifyDispatchPolicy>(AnimNotifyCVars::NotifiesDispatchPolicy) == EAnimNotifyDispatchPolicy::UpdatedSourcesOnly && Mode == ENotifyTriggerMode::Default;
1871 Объявляет — const bool bSkipNotifiesSourcedFromAnimGraph = bDispatchFromSourcesOnly && (NeedsUpdate() || (bHasDispatchedAnimGraphNotifiesThisTick && !SkelMeshComp->bIsAutonomousTickPose));
1872 Объявляет — const bool bSkipNotifiesSourcedFromMontages = bDispatchFromSourcesOnly && (bHasDispatchedMontageNotifiesThisTick && !SkelMeshComp->bIsAutonomousTickPose);
1875 Объявляет — TArray<const FAnimNotifyEvent *> NotifyStateBeginEvent;
1876 Объявляет — TArray<const FAnimNotifyEventReference *> NotifyStateBeginEventReference;
1878 Цикл — for (int32 Index=0; Index<NotifyQueue.AnimNotifies.Num(); Index++)
1880   Если (const FAnimNotifyEvent* AnimNotifyEvent = NotifyQueue.AnimNotifies[Index].GetNotify())
1883     Если (AnimNotifyEvent->NotifyStateClass)
1885       Объявляет — const UE::Anim::FAnimNotifyMontageInstanceContext* QueuedMontageNotifyContext = NotifyQueue.AnimNotifies[Index].GetContextData<UE::Anim::FAnimNotifyMontageInstanceContext>();
1886       Объявляет — const UE::Anim::FAnimNotifyAssetPlayerInstanceContext* QueuedAssetPlayerNotifyContext = NotifyQueue.AnimNotifies[Index].GetContextData<UE::Anim::FAnimNotifyAssetPlayerInstanceContext>();
1888       Объявляет — bool bFoundAlreadyActiveNotify = false;
1889       Цикл — for (int32 ActiveNotifyStateIndex = 0; ActiveNotifyStateIndex < ActiveAnimNotifyState.Num(); ++ActiveNotifyStateIndex)
1892         Объявляет — const bool bIsMatchingNotifyEvent = ActiveAnimNotifyState[ActiveNotifyStateIndex] == *AnimNotifyEvent;
1893         Если (bIsMatchingNotifyEvent)
1895           Вызывает check(ActiveAnimNotifyState.Num() == ActiveAnimNotifyEventReference.Num())
1896           Объявляет — const FAnimNotifyEventReference& ActiveEventReference = ActiveAnimNotifyEventReference[ActiveNotifyStateIndex];
1899           Объявляет — const bool bRequiresSourceInstanceIDMatching = (AnimNotifyEvent->NotifyStateClass->NotifyStateBehaviorFlags & static_cast<uint8>(EAnimNotifyStateBehaviorFlags::NoMergeOnConcurrentPlay)) != 0;
1900           Объявляет — bool bHasMatchingSourceInstanceID = false;
1901           Если (bRequiresSourceInstanceIDMatching)
1903             Если (QueuedMontageNotifyContext)
1905               Если (const UE::Anim::FAnimNotifyMontageInstanceContext* ActiveMontageNotifyContext = ActiveEventReference.GetContextData<UE::Anim::FAnimNotifyMontageInstanceContext>())
1907                 Записывает в bHasMatchingSourceInstanceID значение QueuedMontageNotifyContext->MontageInstanceID == ActiveMontageNotifyContext->MontageInstanceID
1910             Иначе
1910               Если (QueuedAssetPlayerNotifyContext)
1912                 Если (const UE::Anim::FAnimNotifyAssetPlayerInstanceContext* ActiveAssetInstanceNotifyContext = ActiveEventReference.GetContextData<UE::Anim::FAnimNotifyAssetPlayerInstanceContext>())
1914                   Записывает в bHasMatchingSourceInstanceID значение QueuedAssetPlayerNotifyContext->AssetPlayerInstanceID == ActiveAssetInstanceNotifyContext->AssetPlayerInstanceID
1919           Если (!bRequiresSourceInstanceIDMatching || (bRequiresSourceInstanceIDMatching && bHasMatchingSourceInstanceID))
1922             Вызывает NotifyQueue.AnimNotifies[Index].SetNotifyInstanceID(ActiveAnimNotifyEventReference[ActiveNotifyStateIndex].GetNotifyInstanceID())
1923             Вызывает ActiveAnimNotifyState.RemoveAtSwap(ActiveNotifyStateIndex, EAllowShrinking::No)
1924             Вызывает ActiveAnimNotifyEventReference.RemoveAtSwap(ActiveNotifyStateIndex, EAllowShrinking::No)
1925             Записывает в bFoundAlreadyActiveNotify значение true
1926             Выходит из ближайшего цикла или switch — break;
1931       Если (!bFoundAlreadyActiveNotify)
1934         Вызывает NotifyQueue.AnimNotifies[Index].SetNotifyInstanceID(UE::Anim::Private::GetNextNotifyInstanceID())
1936         Вызывает NotifyStateBeginEvent.Add(AnimNotifyEvent)
1937         Вызывает NotifyStateBeginEventReference.Add(&NotifyQueue.AnimNotifies[Index])
1940       Вызывает NewActiveAnimNotifyState.Add(*AnimNotifyEvent)
1941       Объявляет — FAnimNotifyEventReference& EventRef = NewActiveAnimNotifyEventReference.Add_GetRef(NotifyQueue.AnimNotifies[Index]);
1942       Вызывает EventRef.SetNotify(&NewActiveAnimNotifyState.Top())
1943       Переходит к следующей итерации — continue;
1947     Вызывает TriggerSingleAnimNotify(NotifyQueue.AnimNotifies[Index])
1952 Цикл — for (int32 Index = 0; Index < ActiveAnimNotifyState.Num(); ++Index)
1954   Объявляет — const FAnimNotifyEvent& AnimNotifyEvent = ActiveAnimNotifyState[Index];
1955   Объявляет — const FAnimNotifyEventReference& EventReference = ActiveAnimNotifyEventReference[Index];
1957   Объявляет — const bool bIsFromMontage = EventReference.GetContextData<UE::Anim::FAnimNotifyMontageInstanceContext>() != nullptr;
1958   Объявляет — const bool bShouldSkipAnimGraphNotify = bSkipNotifiesSourcedFromAnimGraph && !bIsFromMontage;
1959   Объявляет — const bool bShouldSkipMontageNotify = bSkipNotifiesSourcedFromMontages && bIsFromMontage;
1962   Если (bShouldSkipAnimGraphNotify || bShouldSkipMontageNotify)
1964     Вызывает NewActiveAnimNotifyState.Add(AnimNotifyEvent)
1965     Объявляет — FAnimNotifyEventReference& NewEventRef = NewActiveAnimNotifyEventReference.Add_GetRef(EventReference);
1966     Вызывает NewEventRef.SetNotify(&NewActiveAnimNotifyState.Top())
1968   Иначе
1970     Если (AnimNotifyEvent.NotifyStateClass && ShouldTriggerAnimNotifyState(AnimNotifyEvent.NotifyStateClass))
1972       Ветка препроцессора — #if WITH_EDITOR
1974         Если ((SkelMeshComp && !SkelMeshComp->IsA<UDebugSkelMeshComponent>()) || AnimNotifyEvent.NotifyStateClass->ShouldFireInEditor())
1974           Операция — 
1977       Вызывает TRACE_ANIM_NOTIFY(this, AnimNotifyEvent, End)
1978       Вызывает AnimNotifyEvent.NotifyStateClass->NotifyEnd(SkelMeshComp, Cast<UAnimSequenceBase>(AnimNotifyEvent.NotifyStateClass->GetOuter()), EventReference)
1984     Если (ActiveAnimNotifyState.IsValidIndex(Index) == false)
1986       Вызывает ensureMsgf(false, TEXT("UAnimInstance::ActiveAnimNotifyState has been invalidated by NotifyEnd. AnimInstance: %s, Owning Component: %s, Owning Actor: %s "), *GetNameSafe(this), *GetNameSafe(GetOwningComponent()), *GetNameSafe(GetOwningActor()))
1987       Завершает вызов без значения
1992 Вызывает check(NotifyStateBeginEventReference.Num() == NotifyStateBeginEvent.Num())
1993 Цикл — for (int32 Index = 0; Index < NotifyStateBeginEvent.Num(); Index++)
1995   Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = NotifyStateBeginEvent[Index];
1996   Объявляет — const FAnimNotifyEventReference * AnimNotifyEventReference = NotifyStateBeginEventReference[Index];
1997   Если (ShouldTriggerAnimNotifyState(AnimNotifyEvent->NotifyStateClass))
1999     Ветка препроцессора — #if WITH_EDITOR
2001       Если ((SkelMeshComp && !SkelMeshComp->IsA<UDebugSkelMeshComponent>()) || AnimNotifyEvent->NotifyStateClass->ShouldFireInEditor())
2001         Операция — 
2004     Вызывает TRACE_ANIM_NOTIFY(this, *AnimNotifyEvent, Begin)
2005     Вызывает AnimNotifyEvent->NotifyStateClass->NotifyBegin(SkelMeshComp, Cast<UAnimSequenceBase>(AnimNotifyEvent->NotifyStateClass->GetOuter()), AnimNotifyEvent->GetDuration(), *AnimNotifyEventReference)
2011 Записывает в ActiveAnimNotifyState значение MoveTemp(NewActiveAnimNotifyState)
2012 Записывает в ActiveAnimNotifyEventReference значение MoveTemp(NewActiveAnimNotifyEventReference)
2015 Цикл — for (int32 Index = 0; Index < ActiveAnimNotifyState.Num(); Index++)
2017   Объявляет — const FAnimNotifyEvent& AnimNotifyEvent = ActiveAnimNotifyState[Index];
2018   Объявляет — const FAnimNotifyEventReference& EventReference = ActiveAnimNotifyEventReference[Index];
2021   Объявляет — const bool bIsFromMontage = EventReference.GetContextData<UE::Anim::FAnimNotifyMontageInstanceContext>() != nullptr;
2022   Объявляет — const bool bShouldSkipAnimGraphNotify = bSkipNotifiesSourcedFromAnimGraph && !bIsFromMontage;
2023   Объявляет — const bool bShouldSkipMontageNotify = bSkipNotifiesSourcedFromMontages && bIsFromMontage;
2024   Объявляет — const bool bShouldTickNotifyState = !bShouldSkipMontageNotify || !bShouldSkipAnimGraphNotify;
2026   Если (ShouldTriggerAnimNotifyState(AnimNotifyEvent.NotifyStateClass) && bShouldTickNotifyState)
2028     Ветка препроцессора — #if WITH_EDITOR
2030       Если ((SkelMeshComp && !SkelMeshComp->IsA<UDebugSkelMeshComponent>()) || AnimNotifyEvent.NotifyStateClass->ShouldFireInEditor())
2030         Операция — 
2033     Вызывает TRACE_ANIM_NOTIFY(this, AnimNotifyEvent, Tick)
2034     Вызывает AnimNotifyEvent.NotifyStateClass->NotifyTick(SkelMeshComp, Cast<UAnimSequenceBase>(AnimNotifyEvent.NotifyStateClass->GetOuter()), DeltaSeconds, EventReference)
```

<a id="sym-1313588"></a>

## UAnimInstance::TriggerSingleAnimNotify

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2040 · function

```
void UAnimInstance::TriggerSingleAnimNotify(const FAnimNotifyEvent * AnimNotifyEvent)
```

AST · строки 2040–2045

```
2042 Объявляет — FAnimNotifyEventReference EventReference(AnimNotifyEvent, this);
2044 Вызывает TriggerSingleAnimNotify(EventReference)
```

<a id="sym-1313589"></a>

## UAnimInstance::TriggerSingleAnimNotify

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2047 · function

```
void UAnimInstance::TriggerSingleAnimNotify(FAnimNotifyEventReference & EventReference)
```

AST с фрагментами · строки 2047–2128

```
2050 Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = EventReference.GetNotify();
2051 Если (AnimNotifyEvent && (AnimNotifyEvent->NotifyStateClass == NULL))
2053   Если (HandleNotify(*AnimNotifyEvent))
2055     Завершает вызов без значения
2058   Если (AnimNotifyEvent->Notify != nullptr)
2060     Ветка препроцессора — #if WITH_EDITOR
2062       Если (!GetSkelMeshComponent()->IsA<UDebugSkelMeshComponent>() || AnimNotifyEvent->Notify->ShouldFireInEditor())
2062         Операция — 
2066     Вызывает TRACE_ANIM_NOTIFY(this, *AnimNotifyEvent, Event)
2067     Вызывает EventReference.SetNotifyInstanceID(UE::Anim::Private::GetNextNotifyInstanceID())
2068     Вызывает AnimNotifyEvent->Notify->Notify(GetSkelMeshComponent(), Cast<UAnimSequenceBase>(AnimNotifyEvent->Notify->GetOuter()), EventReference)
2071   Иначе
2071     Если (AnimNotifyEvent->NotifyName != NAME_None)
2074       Объявляет — FName FuncName = AnimNotifyEvent->GetNotifyEventName(EventReference.GetMirrorDataTable());
2076       Объявляет — auto NotifyAnimInstance = [this, AnimNotifyEvent, FuncName](UAnimInstance* InAnimInstance) { check(InAnimInstance); if (InAnimInstance == this || InAnimInstance->bReceiveNotifiesFromLinkedInstances) { TRACE_ANIM_NOTIFY(this, *AnimNotifyEvent, Event); UFunction* Function = InAnimInstance->FindFunction(FuncName); if (Function) { // if parameter is none, add event if (Function->NumParms == 0) { InAnimInstance->ProcessEvent(Function, nullptr); } else if ((Function->NumParms == 1) && (CastField<FObjectProperty>(Function->PropertyLink) != nullptr)) { struct FAnimNotifierHandler_Parms { UAnimNotify* Notify; }; FAnimNotifierHandler_Parms Parms; Parms.Notify = AnimNotifyEvent->Notify; InAnimInstance->ProcessEvent(Function, &Parms); } else { // Actor has event, but with different parameters. Print warning UE_LOGF(LogAnimNotify, Warning, "Anim notifier named %ls, but the parameter number does not match or not of the correct type", *FuncName.ToString()); } } } };
2113       Если (FSimpleMulticastDelegate* ExistingDelegate = ExternalNotifyHandlers.Find(FuncName))
2115         Вызывает ExistingDelegate->Broadcast()
2118       Если (bPropagateNotifiesToLinkedInstances)
2120         Вызывает GetSkelMeshComponent()->ForEachAnimInstance(NotifyAnimInstance)
2122       Иначе
2124         Вызывает NotifyAnimInstance(this)
```

<a id="sym-1313590"></a>

## UAnimInstance::TriggerSingleAnimNotify::__anon5aef07810502

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2077 · function

```
UAnimInstance::TriggerSingleAnimNotify::__anon5aef07810502(UAnimInstance* InAnimInstance)
```

Лямбда AST · строки 2077–2110

```
2076 Захват лямбды — [this, AnimNotifyEvent, FuncName]
2078 Вызывает check(InAnimInstance)
2080 Если (InAnimInstance == this || InAnimInstance->bReceiveNotifiesFromLinkedInstances)
2082   Вызывает TRACE_ANIM_NOTIFY(this, *AnimNotifyEvent, Event)
2084   Объявляет — UFunction* Function = InAnimInstance->FindFunction(FuncName);
2085   Если (Function)
2088     Если (Function->NumParms == 0)
2090       Вызывает InAnimInstance->ProcessEvent(Function, nullptr)
2092     Иначе
2092       Если ((Function->NumParms == 1) && (CastField<FObjectProperty>(Function->PropertyLink) != nullptr))
2094         Операция — struct FAnimNotifierHandler_Parms { UAnimNotify* Notify; }
2099         Объявляет — FAnimNotifierHandler_Parms Parms;
2100         Записывает в Parms.Notify значение AnimNotifyEvent->Notify
2101         Вызывает InAnimInstance->ProcessEvent(Function, &Parms)
2103       Иначе
2106         Вызывает UE_LOGF(LogAnimNotify, Warning, "Anim notifier named %ls, but the parameter number does not match or not of the correct type", *FuncName.ToString())
```

<a id="sym-1313591"></a>

## UAnimInstance::EndNotifyStates

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2130 · function

```
void UAnimInstance::EndNotifyStates()
```

AST с фрагментами · строки 2130–2152

```
2132 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetSkelMeshComponent();
2134 Цикл — for (int32 Index = 0; Index < ActiveAnimNotifyState.Num(); Index++)
2136   Объявляет — const FAnimNotifyEvent& Event = ActiveAnimNotifyState[Index];
2137   Объявляет — const FAnimNotifyEventReference& EventReference = ActiveAnimNotifyEventReference[Index];
2138   Если (UAnimNotifyState* NotifyState = Event.NotifyStateClass)
2140     Ветка препроцессора — #if WITH_EDITOR
2142       Если (!SkelMeshComp->IsA<UDebugSkelMeshComponent>() || NotifyState->ShouldFireInEditor())
2142         Операция — 
2145     Вызывает TRACE_ANIM_NOTIFY(this, Event, End)
2146     Вызывает NotifyState->NotifyEnd(SkelMeshComp, Cast<UAnimSequenceBase>(NotifyState->GetOuter()), EventReference)
2150 Вызывает ActiveAnimNotifyState.Reset()
2151 Вызывает ActiveAnimNotifyEventReference.Reset()
```

<a id="sym-1313592"></a>

## UAnimInstance::GetSlotNodeGlobalWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2157 · function

```
float UAnimInstance::GetSlotNodeGlobalWeight(const FName & SlotNodeName) const
```

AST · строки 2157–2160

```
2159 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().GetSlotNodeGlobalWeight(SlotNodeName)
```

<a id="sym-1313593"></a>

## UAnimInstance::GetSlotMontageGlobalWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2162 · function

```
float UAnimInstance::GetSlotMontageGlobalWeight(const FName & SlotNodeName) const
```

AST · строки 2162–2165

```
2164 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetSlotMontageGlobalWeight(SlotNodeName)
```

<a id="sym-1313594"></a>

## UAnimInstance::GetSlotMontageLocalWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2167 · function

```
float UAnimInstance::GetSlotMontageLocalWeight(const FName & SlotNodeName) const
```

AST · строки 2167–2170

```
2169 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetSlotMontageLocalWeight(SlotNodeName)
```

<a id="sym-1313595"></a>

## UAnimInstance::CalcSlotMontageLocalWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2172 · function

```
float UAnimInstance::CalcSlotMontageLocalWeight(const FName & SlotNodeName) const
```

AST · строки 2172–2175

```
2174 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().CalcSlotMontageLocalWeight(SlotNodeName)
```

<a id="sym-1313596"></a>

## UAnimInstance::GetCurveValue

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2177 · function

```
float UAnimInstance::GetCurveValue(FName CurveName) const
```

AST · строки 2177–2182

```
2179 Объявляет — float Value = 0.f;
2180 Вызывает GetCurveValue(CurveName, Value)
2181 Возвращает Value
```

<a id="sym-1313597"></a>

## UAnimInstance::GetCurveValue

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2184 · function

```
bool UAnimInstance::GetCurveValue(FName CurveName,float & OutValue) const
```

AST · строки 2184–2196

```
2186 Объявляет — const FAnimInstanceProxy& Proxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
2188 Объявляет — const float* Value = Proxy.GetAnimationCurves(EAnimCurveType::AttributeCurve).Find(CurveName);
2189 Если (Value)
2191   Записывает в OutValue значение *Value
2192   Возвращает true
2195 Возвращает false
```

<a id="sym-1313598"></a>

## UAnimInstance::GetCurveValueWithDefault

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2198 · function

```
bool UAnimInstance::GetCurveValueWithDefault(FName CurveName,float DefaultValue,float & OutValue) const
```

AST · строки 2198–2202

```
2200 Записывает в OutValue значение DefaultValue
2201 Возвращает GetCurveValue(CurveName, OutValue)
```

<a id="sym-1313599"></a>

## UAnimInstance::GetActiveCurveNames

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2204 · function

```
void UAnimInstance::GetActiveCurveNames(EAnimCurveType CurveType,TArray<FName> & OutNames) const
```

AST · строки 2204–2210

```
2206 Объявляет — TMap<FName, float> ActiveCurves;
2208 Вызывает AppendAnimationCurveList(CurveType, ActiveCurves)
2209 Вызывает ActiveCurves.GetKeys(OutNames)
```

<a id="sym-1313600"></a>

## UAnimInstance::GetAllCurveNames

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2212 · function

```
void UAnimInstance::GetAllCurveNames(TArray<FName> & OutNames) const
```

Передаёт управление GetActiveCurveNames с аргументами EAnimCurveType::AttributeCurve, OutNames. Сам вызов записан как отдельная инструкция.

AST · строки 2212–2215

```
2214 Вызывает GetActiveCurveNames(EAnimCurveType::AttributeCurve, OutNames)
```

<a id="sym-1313601"></a>

## UAnimInstance::OverrideCurveValue

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2217 · function

```
void UAnimInstance::OverrideCurveValue(FName CurveName,float Value)
```

AST · строки 2217–2223

```
2219 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
2221 Объявляет — TMap<FName, float>& AnimationCurves = Proxy.GetAnimationCurves(EAnimCurveType::AttributeCurve);
2222 Записывает в AnimationCurves.FindOrAdd(CurveName) значение Value
```

<a id="sym-1313602"></a>

## UAnimInstance::SetRootMotionMode

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2225 · function

```
void UAnimInstance::SetRootMotionMode(TEnumAsByte<ERootMotionMode::Type> Value)
```

Выполняет присваивание RootMotionMode из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2225–2228

```
2227 Записывает в RootMotionMode значение Value
```

<a id="sym-1313603"></a>

## UAnimInstance::GetCurrentStateName

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2231 · function

```
FName UAnimInstance::GetCurrentStateName(int32 MachineIndex) const
```

AST · строки 2231–2250

```
2233 Если (const IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
2235   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimBlueprintClass->GetAnimNodeProperties();
2236   Если ((MachineIndex >= 0) && (MachineIndex < AnimNodeProperties.Num()))
2238     Объявляет — const int32 InstancePropertyIndex = AnimNodeProperties.Num() - 1 - MachineIndex;
2240     Объявляет — const FStructProperty* MachineInstanceProperty = AnimNodeProperties[InstancePropertyIndex];
2241     Вызывает checkSlow(MachineInstanceProperty->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
2243     Объявляет — const FAnimNode_StateMachine* MachineInstance = MachineInstanceProperty->ContainerPtrToValuePtr<FAnimNode_StateMachine>(this);
2245     Возвращает MachineInstance->GetCurrentStateName()
2249 Возвращает NAME_None
```

<a id="sym-1313604"></a>

## UAnimInstance::Montage_UpdateWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2252 · function

```
void UAnimInstance::Montage_UpdateWeight(float DeltaSeconds)
```

AST · строки 2252–2270

```
2254 Если (MontageInstances.IsEmpty())
2256   Завершает вызов без значения
2259 Вызывает SCOPE_CYCLE_COUNTER(STAT_Montage_UpdateWeight)
2263 Цикл — for (int32 I=0; I<MontageInstances.Num(); ++I)
2265   Если ( MontageInstances[I] )
2267     Вызывает MontageInstances[I]->UpdateWeight(DeltaSeconds)
```

<a id="sym-1313605"></a>

## UAnimInstance::Montage_Advance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2272 · function

```
void UAnimInstance::Montage_Advance(float DeltaSeconds)
```

AST · строки 2272–2334

```
2275 Записывает в bQueueMontageEvents значение true
2277 Если (MontageInstances.IsEmpty())
2279   Завершает вызов без значения
2282 Вызывает SCOPE_CYCLE_COUNTER(STAT_Montage_Advance)
2286 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2288   Объявляет — FAnimMontageInstance* const MontageInstance = MontageInstances[InstanceIndex];
2290   Вызывает ensure(MontageInstance)
2291   Если (MontageInstance && IsValid(MontageInstance->Montage))
2293     Объявляет — bool const bUsingBlendedRootMotion = (RootMotionMode == ERootMotionMode::RootMotionFromEverything);
2294     Объявляет — bool const bNoRootMotionExtraction = (RootMotionMode == ERootMotionMode::NoRootMotionExtraction);
2299     Объявляет — bool const bExtractRootMotion = !MontageInstance->IsRootMotionDisabled() && (bUsingBlendedRootMotion || (!bNoRootMotionExtraction && (MontageInstance == GetRootMotionMontageInstance())));
2301     Объявляет — FRootMotionMovementParams LocalExtractedRootMotion;
2302     Объявляет — FRootMotionMovementParams* RootMotionParams = nullptr;
2303     Если (bExtractRootMotion)
2305       Записывает в RootMotionParams значение (RootMotionMode != ERootMotionMode::IgnoreRootMotion) ? &ExtractedRootMotion : &LocalExtractedRootMotion
2308     Вызывает MontageInstance->MontageSync_PreUpdate()
2309     Вызывает MontageInstance->Advance(DeltaSeconds, RootMotionParams, bUsingBlendedRootMotion)
2315     Если (!MontageInstances.IsValidIndex(InstanceIndex) || MontageInstances[InstanceIndex] != MontageInstance)
2317       Выходит из ближайшего цикла или switch — break;
2320     Вызывает MontageInstance->MontageSync_PostUpdate()
2322     Ветка препроцессора — #if DO_CHECK && WITH_EDITORONLY_DATA && 0
2324       Если (MontageInstance.IsValid())
2327         Вызывает UE_LOGF(LogAnimMontage, Warning, "%d. Montage (%ls), DesiredWeight(%0.2f), CurrentWeight(%0.2f), BlendingTime(%0.2f)", I + 1, *MontageInstance->Montage->GetName(), MontageInstance->GetDesiredWeight(), MontageInstance->GetWeight(), MontageInstance->GetBlendTime())
```

<a id="sym-1313606"></a>

## UAnimInstance::RequestSlotGroupInertialization

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2336 · function

```
void UAnimInstance::RequestSlotGroupInertialization(FName InSlotGroupName,float Duration,const UBlendProfile * BlendProfile)
```

AST · строки 2336–2345

```
2338 Объявляет — FInertializationRequest Request;
2339 Записывает в Request.Duration значение Duration
2340 Записывает в Request.BlendProfile значение BlendProfile
2343 Записывает в SlotGroupInertializationRequestDataMap.FindOrAdd(InSlotGroupName) значение Request
2344 Записывает в GetProxyOnAnyThread<FAnimInstanceProxy>().GetSlotGroupInertializationRequestDataMap().FindOrAdd(InSlotGroupName) значение Request
```

<a id="sym-1313607"></a>

## UAnimInstance::GetActiveInertializationRequests

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2347 · function

```
const TMap<FName,FInertializationRequest> & UAnimInstance::GetActiveInertializationRequests() const
```

Границы Ctags · строки 2347–2350

```
2349 Возвращает SlotGroupInertializationRequestDataMap
```

<a id="sym-1313608"></a>

## UAnimInstance::ClearActiveInertializationRequests

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2352 · function

```
void UAnimInstance::ClearActiveInertializationRequests()
```

Передаёт управление SlotGroupInertializationRequestDataMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2352–2355

```
2354 Вызывает SlotGroupInertializationRequestDataMap.Reset()
```

<a id="sym-1313609"></a>

## UAnimInstance::ConditionalFlushCompletedMontages

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2357 · function

```
void UAnimInstance::ConditionalFlushCompletedMontages()
```

AST · строки 2357–2431

```
2359 Если (MontageInstances.IsEmpty())
2362   Завершает вызов без значения
2365 Объявляет — const USkeletalMeshComponent* MeshComp = GetSkelMeshComponent();
2366 Вызывает check(MeshComp)
2371 Объявляет — const bool bTickedThisFrame = MeshComp->PoseTickedThisFrame();
2372 Объявляет — const bool bShouldTickAnimation = MeshComp->ShouldTickAnimation();
2373 Объявляет — const bool bShouldTickPose = MeshComp->ShouldTickPose();
2374 Объявляет — const bool bShouldFlush = !bTickedThisFrame && (!bShouldTickAnimation || !bShouldTickPose);
2376 Если (bShouldFlush)
2378   Объявляет — uint32 PrevMontageFlushFrame = LastMontageFlushFrame;
2381   Записывает в LastMontageFlushFrame значение static_cast<uint32>(GFrameCounter)
2384   Объявляет — const bool bFlushedMontagesThisFrame = LastMontageFlushFrame == PrevMontageFlushFrame;
2386   Если (!bFlushedMontagesThisFrame)
2388     Цикл — for (int32 InstanceIndex = MontageInstances.Num() - 1; InstanceIndex >= 0; InstanceIndex--)
2390       Если (MontageInstances.IsValidIndex(InstanceIndex))
2392         Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2393         Если (MontageInstance && MontageInstance->IsValid() && MontageInstance->IsStopped() && MontageInstance->GetBlend().IsComplete())
2396           Вызывает MontageInstance->Terminate()
2399           Если (bUninitialized && MontageCVars::bEarlyOutMontageWhenUninitialized)
2401             Завершает вызов без значения
2409     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2412       Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2413       Вызывает ensure(MontageInstance)
2414       Если (MontageInstance && !MontageInstance->IsValid())
2417         Вызывает ClearMontageInstanceReferences(*MontageInstance)
2419         Операция — delete MontageInstance
2420         Вызывает MontageInstances.RemoveAt(InstanceIndex)
2421         Операция — --InstanceIndex
2423         Если (MontageInstances.Num() == 0)
2425           Вызывает OnAllMontageInstancesEnded.Broadcast()
```

<a id="sym-1313610"></a>

## UAnimInstance::RequestMontageInertialization

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2433 · function

```
void UAnimInstance::RequestMontageInertialization(const UAnimMontage * Montage,const FInertializationRequest & Request)
```

AST · строки 2433–2441

```
2435 Если (Montage)
2439   Записывает в SlotGroupInertializationRequestDataMap.FindOrAdd(Montage->GetGroupName()) значение Request
```

<a id="sym-1313611"></a>

## UAnimInstance::RequestMontageInertialization

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2443 · function

```
void UAnimInstance::RequestMontageInertialization(const UAnimMontage * Montage,float Duration,const UBlendProfile * BlendProfile)
```

AST · строки 2443–2450

```
2445 Объявляет — FInertializationRequest Request;
2446 Записывает в Request.Duration значение Duration
2447 Записывает в Request.BlendProfile значение BlendProfile
2449 Вызывает RequestMontageInertialization(Montage, Request)
```

<a id="sym-1313612"></a>

## UAnimInstance::QueueMontageBlendingOutEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2452 · function

```
void UAnimInstance::QueueMontageBlendingOutEvent(const FQueuedMontageBlendingOutEvent & MontageBlendingOutEvent)
```

AST · строки 2452–2462

```
2454 Если (bQueueMontageEvents)
2456   Вызывает QueuedMontageBlendingOutEvents.Add(MontageBlendingOutEvent)
2458 Иначе
2460   Вызывает TriggerMontageBlendingOutEvent(MontageBlendingOutEvent)
```

<a id="sym-1313613"></a>

## UAnimInstance::QueueMontageBlendedInEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2464 · function

```
void UAnimInstance::QueueMontageBlendedInEvent(const FQueuedMontageBlendedInEvent & MontageBlendedInEvent)
```

AST · строки 2464–2474

```
2466 Если (bQueueMontageEvents)
2468   Вызывает QueuedMontageBlendedInEvents.Add(MontageBlendedInEvent)
2470 Иначе
2472   Вызывает TriggerMontageBlendedInEvent(MontageBlendedInEvent)
```

<a id="sym-1313614"></a>

## UAnimInstance::TriggerMontageBlendingOutEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2476 · function

```
void UAnimInstance::TriggerMontageBlendingOutEvent(const FQueuedMontageBlendingOutEvent & MontageBlendingOutEvent)
```

AST · строки 2476–2480

```
2478 Вызывает MontageBlendingOutEvent.Delegate.ExecuteIfBound(MontageBlendingOutEvent.Montage, MontageBlendingOutEvent.bInterrupted)
2479 Вызывает OnMontageBlendingOut.Broadcast(MontageBlendingOutEvent.Montage, MontageBlendingOutEvent.bInterrupted)
```

<a id="sym-1313615"></a>

## UAnimInstance::TriggerMontageBlendedInEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2482 · function

```
void UAnimInstance::TriggerMontageBlendedInEvent(const FQueuedMontageBlendedInEvent & MontageBlendedInEvent)
```

AST · строки 2482–2486

```
2484 Вызывает MontageBlendedInEvent.Delegate.ExecuteIfBound(MontageBlendedInEvent.Montage)
2485 Вызывает OnMontageBlendedIn.Broadcast(MontageBlendedInEvent.Montage)
```

<a id="sym-1313616"></a>

## UAnimInstance::QueueMontageEndedEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2488 · function

```
void UAnimInstance::QueueMontageEndedEvent(const FQueuedMontageEndedEvent & MontageEndedEvent)
```

AST · строки 2488–2498

```
2490 Если (bQueueMontageEvents)
2492   Вызывает QueuedMontageEndedEvents.Add(MontageEndedEvent)
2494 Иначе
2496   Вызывает TriggerMontageEndedEvent(MontageEndedEvent)
```

<a id="sym-1313617"></a>

## UAnimInstance::QueueMontageSectionChangedEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2500 · function

```
void UAnimInstance::QueueMontageSectionChangedEvent(const FQueuedMontageSectionChangedEvent & MontageSectionChangedEvent)
```

AST · строки 2500–2510

```
2502 Если (bQueueMontageEvents)
2504   Вызывает QueuedMontageSectionChangedEvents.Add(MontageSectionChangedEvent)
2506 Иначе
2508   Вызывает TriggerMontageSectionChangedEvent(MontageSectionChangedEvent)
```

<a id="sym-1313618"></a>

## UAnimInstance::TriggerMontageEndedEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2512 · function

```
void UAnimInstance::TriggerMontageEndedEvent(const FQueuedMontageEndedEvent & MontageEndedEvent)
```

AST с фрагментами · строки 2512–2568

```
2515 Объявляет — USkeletalMeshComponent* SkelMeshComp = GetOwningComponent();
2517 Если (SkelMeshComp != nullptr)
2519   Цикл — for (int32 Index = ActiveAnimNotifyState.Num() - 1; ActiveAnimNotifyState.IsValidIndex(Index); --Index)
2521     Объявляет — const FAnimNotifyEvent& AnimNotifyEvent = ActiveAnimNotifyState[Index];
2522     Объявляет — const FAnimNotifyEventReference& EventReference = ActiveAnimNotifyEventReference[Index];
2523     Объявляет — UAnimMontage* NotifyMontage = Cast<UAnimMontage>(AnimNotifyEvent.NotifyStateClass->GetOuter());
2526     Объявляет — int32 EventReferenceMontageInstanceID = INDEX_NONE;
2527     Объявляет — const UE::Anim::FAnimNotifyMontageInstanceContext* ActiveMontageContext = EventReference.GetContextData<UE::Anim::FAnimNotifyMontageInstanceContext>();
2528     Если (ActiveMontageContext)
2530       Записывает в EventReferenceMontageInstanceID значение ActiveMontageContext->MontageInstanceID
2534     Если (NotifyMontage && (EventReferenceMontageInstanceID == MontageEndedEvent.MontageInstanceID))
2536       Если (ShouldTriggerAnimNotifyState(AnimNotifyEvent.NotifyStateClass))
2538         Ветка препроцессора — #if WITH_EDITOR
2540           Если (!SkelMeshComp->IsA<UDebugSkelMeshComponent>() || AnimNotifyEvent.NotifyStateClass->ShouldFireInEditor())
2540             Операция — 
2543         Вызывает TRACE_ANIM_NOTIFY(this, AnimNotifyEvent, End)
2544         Вызывает AnimNotifyEvent.NotifyStateClass->NotifyEnd(SkelMeshComp, NotifyMontage, EventReference)
2548       Если (ActiveAnimNotifyState.IsValidIndex(Index))
2550         Вызывает check(ActiveAnimNotifyState.Num() == ActiveAnimNotifyEventReference.Num())
2551         Вызывает ActiveAnimNotifyState.RemoveAtSwap(Index)
2552         Вызывает ActiveAnimNotifyEventReference.RemoveAtSwap(Index)
2554       Иначе
2560         Завершает вызов без значения
2566 Вызывает MontageEndedEvent.Delegate.ExecuteIfBound(MontageEndedEvent.Montage, MontageEndedEvent.bInterrupted)
2567 Вызывает OnMontageEnded.Broadcast(MontageEndedEvent.Montage, MontageEndedEvent.bInterrupted)
```

<a id="sym-1313619"></a>

## UAnimInstance::TriggerMontageSectionChangedEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2570 · function

```
void UAnimInstance::TriggerMontageSectionChangedEvent(const FQueuedMontageSectionChangedEvent & MontageSectionChangedEvent)
```

AST · строки 2570–2574

```
2572 Вызывает MontageSectionChangedEvent.Delegate.ExecuteIfBound(MontageSectionChangedEvent.Montage, MontageSectionChangedEvent.SectionName, MontageSectionChangedEvent.bLooped)
2573 Вызывает OnMontageSectionChanged.Broadcast(MontageSectionChangedEvent.Montage, MontageSectionChangedEvent.SectionName, MontageSectionChangedEvent.bLooped)
```

<a id="sym-1313620"></a>

## UAnimInstance::TriggerQueuedMontageEvents

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2576 · function

```
void UAnimInstance::TriggerQueuedMontageEvents()
```

AST · строки 2576–2632

```
2579 Записывает в bQueueMontageEvents значение false
2587 Объявляет — constexpr int32 PreallocatedEvents = 4;
2589 Если (QueuedMontageBlendingOutEvents.Num() > 0)
2591   Объявляет — TArray<FQueuedMontageBlendingOutEvent, TInlineAllocator<PreallocatedEvents>> QueuedMontageBlendingOutEventsCopy(QueuedMontageBlendingOutEvents);
2592   Вызывает QueuedMontageBlendingOutEvents.Reset()
2594   Перебор — for (const FQueuedMontageBlendingOutEvent& MontageBlendingOutEvent : QueuedMontageBlendingOutEventsCopy)
2596     Вызывает TriggerMontageBlendingOutEvent(MontageBlendingOutEvent)
2600 Если (QueuedMontageBlendedInEvents.Num() > 0)
2602   Объявляет — TArray<FQueuedMontageBlendedInEvent, TInlineAllocator<PreallocatedEvents>> QueuedMontageBlendedInEventsCopy(QueuedMontageBlendedInEvents);
2603   Вызывает QueuedMontageBlendedInEvents.Reset()
2605   Перебор — for (const FQueuedMontageBlendedInEvent& MontageBlendedInEvent : QueuedMontageBlendedInEventsCopy)
2607     Вызывает TriggerMontageBlendedInEvent(MontageBlendedInEvent)
2611 Если (QueuedMontageSectionChangedEvents.Num() > 0)
2613   Объявляет — TArray<FQueuedMontageSectionChangedEvent, TInlineAllocator<PreallocatedEvents>> QueuedMontageSectionChangedEventsCopy(QueuedMontageSectionChangedEvents);
2614   Вызывает QueuedMontageSectionChangedEvents.Reset()
2616   Перебор — for (const FQueuedMontageSectionChangedEvent& MontageSectionChangedEvent : QueuedMontageSectionChangedEventsCopy)
2618     Вызывает TriggerMontageSectionChangedEvent(MontageSectionChangedEvent)
2622 Если (QueuedMontageEndedEvents.Num() > 0)
2624   Объявляет — TArray<FQueuedMontageEndedEvent, TInlineAllocator<PreallocatedEvents>> QueuedMontageEndedEventsCopy(QueuedMontageEndedEvents);
2625   Вызывает QueuedMontageEndedEvents.Reset()
2627   Перебор — for (const FQueuedMontageEndedEvent& MontageEndedEvent : QueuedMontageEndedEventsCopy)
2629     Вызывает TriggerMontageEndedEvent(MontageEndedEvent)
```

<a id="sym-1313621"></a>

## UAnimInstance::PlaySlotAnimationAsDynamicMontage

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2634 · function

```
UAnimMontage * UAnimInstance::PlaySlotAnimationAsDynamicMontage(UAnimSequenceBase * Asset,FName SlotNodeName,float BlendInTime,float BlendOutTime,float InPlayRate,int32 LoopCount,float BlendOutTriggerTime,float InTimeToStartMontageAt)
```

AST · строки 2634–2639

```
2636 Объявляет — FMontageBlendSettings BlendInSettings(BlendInTime);
2637 Объявляет — FMontageBlendSettings BlendOutSettings(BlendOutTime);
2638 Возвращает PlaySlotAnimationAsDynamicMontage_WithBlendSettings(Asset, SlotNodeName, BlendInSettings, BlendOutSettings, InPlayRate, LoopCount, BlendOutTriggerTime, InTimeToStartMontageAt)
```

<a id="sym-1313622"></a>

## UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendArgs

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2641 · function

```
UAnimMontage * UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendArgs(UAnimSequenceBase * Asset,FName SlotNodeName,const FAlphaBlendArgs & BlendIn,const FAlphaBlendArgs & BlendOut,float InPlayRate,int32 LoopCount,float BlendOutTriggerTime,float InTimeToStartMontageAt)
```

AST · строки 2641–2646

```
2643 Объявляет — FMontageBlendSettings BlendInSettings(BlendIn);
2644 Объявляет — FMontageBlendSettings BlendOutSettings(BlendOut);
2645 Возвращает PlaySlotAnimationAsDynamicMontage_WithBlendSettings(Asset, SlotNodeName, BlendInSettings, BlendOutSettings, InPlayRate, LoopCount, BlendOutTriggerTime, InTimeToStartMontageAt)
```

<a id="sym-1313623"></a>

## UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendSettings

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2648 · function

```
UAnimMontage * UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendSettings(UAnimSequenceBase * Asset,FName SlotNodeName,const FMontageBlendSettings & BlendInSettings,const FMontageBlendSettings & BlendOutSettings,float InPlayRate,int32 LoopCount,float BlendOutTriggerTime,float InTimeToStartMontageAt)
```

AST · строки 2648–2664

```
2650 Если (Asset && Asset->GetSkeleton())
2653   Объявляет — UAnimMontage* NewMontage = UAnimMontage::CreateSlotAnimationAsDynamicMontage_WithBlendSettings(Asset, SlotNodeName, BlendInSettings, BlendOutSettings, InPlayRate, LoopCount, BlendOutTriggerTime);
2655   Если (NewMontage)
2658     Объявляет — float PlayTime = Montage_Play(NewMontage, InPlayRate, EMontagePlayReturnType::MontageLength, InTimeToStartMontageAt);
2659     Возвращает PlayTime > 0.0f ? NewMontage : nullptr
2663 Возвращает nullptr
```

<a id="sym-1313624"></a>

## UAnimInstance::StopSlotAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2666 · function

```
void UAnimInstance::StopSlotAnimation(float InBlendOutTime,FName SlotNodeName)
```

AST · строки 2666–2702

```
2670 Если (SlotNodeName != NAME_None)
2672   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2675     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2677     Если (MontageInstance && MontageInstance->IsActive() && MontageInstance->IsPlaying())
2679       Объявляет — UAnimMontage* CurMontage = MontageInstance->Montage;
2680       Если (CurMontage && CurMontage->GetOuter() == GetTransientPackage())
2683         Цикл — for (int32 SlotTrackIndex = 0; SlotTrackIndex < CurMontage->SlotAnimTracks.Num(); SlotTrackIndex++)
2685           Объявляет — const FSlotAnimationTrack* AnimTrack = &CurMontage->SlotAnimTracks[SlotTrackIndex];
2686           Если (AnimTrack && AnimTrack->SlotName == SlotNodeName)
2689             Вызывает MontageInstance->Stop(FAlphaBlend(InBlendOutTime))
2690             Выходит из ближайшего цикла или switch — break;
2697 Иначе
2700   Вызывает Montage_Stop(InBlendOutTime)
```

<a id="sym-1313625"></a>

## UAnimInstance::IsPlayingSlotAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2704 · function

```
bool UAnimInstance::IsPlayingSlotAnimation(const UAnimSequenceBase * Asset,FName SlotNodeName) const
```

AST · строки 2704–2708

```
2706 Объявляет — UAnimMontage* Montage = nullptr;
2707 Возвращает IsPlayingSlotAnimation(Asset, SlotNodeName, Montage)
```

<a id="sym-1313626"></a>

## UAnimInstance::IsPlayingSlotAnimation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2710 · function

```
bool UAnimInstance::IsPlayingSlotAnimation(const UAnimSequenceBase * Asset,FName SlotNodeName,UAnimMontage * & OutMontage) const
```

AST · строки 2710–2733

```
2712 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2715   Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2717   Если (MontageInstance && MontageInstance->IsActive() && MontageInstance->IsPlaying())
2719     Объявляет — UAnimMontage* CurMontage = MontageInstance->Montage;
2720     Если (CurMontage && CurMontage->GetOuter() == GetTransientPackage())
2722       Объявляет — const FAnimTrack* AnimTrack = CurMontage->GetAnimationData(SlotNodeName);
2723       Если (AnimTrack && AnimTrack->AnimSegments.Num() == 1)
2725         Записывает в OutMontage значение CurMontage
2726         Возвращает (AnimTrack->AnimSegments[0].GetAnimReference() == Asset)
2732 Возвращает false
```

<a id="sym-1313627"></a>

## UAnimInstance::IsSlotActive

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2735 · function

```
bool UAnimInstance::IsSlotActive(FName SlotNodeName) const
```

AST · строки 2735–2751

```
2737 Если (SlotNodeName != NAME_None)
2739   Объявляет — const FAnimInstanceProxy& Proxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
2741   Перебор — for (const FMontageEvaluationState & EvaluationState : Proxy.GetMontageEvaluationData())
2743     Если (EvaluationState.Montage.IsValid() && EvaluationState.Montage->IsValidSlot(SlotNodeName) && EvaluationState.bIsActive)
2745       Возвращает true
2750 Возвращает false
```

<a id="sym-1313628"></a>

## UAnimInstance::Blueprint_GetSlotMontageLocalWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2753 · function

```
float UAnimInstance::Blueprint_GetSlotMontageLocalWeight(FName SlotNodeName) const
```

AST · строки 2753–2756

```
2755 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetSlotMontageLocalWeight(SlotNodeName)
```

<a id="sym-1313629"></a>

## UAnimInstance::Montage_PlayInternal

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2758 · function

```
float UAnimInstance::Montage_PlayInternal(UAnimMontage * MontageToPlay,const FMontageBlendSettings & BlendInSettings,float InPlayRate,EMontagePlayReturnType ReturnValueType,float InTimeToStartMontageAt,bool bStopAllMontages)
```

AST · строки 2758–2832

```
2760 Вызывает LLM_SCOPE(ELLMTag::Animation)
2762 Если (MontageToPlay && (MontageToPlay->GetPlayLength() > 0.f) && MontageToPlay->HasValidSlotSetup())
2764   Если (CurrentSkeleton && MontageToPlay->GetSkeleton())
2766     Объявляет — const FName NewMontageGroupName = MontageToPlay->GetGroupName();
2767     Если (bStopAllMontages)
2770       Вызывает StopAllMontagesByGroupName(NewMontageGroupName, BlendInSettings)
2773       Если (bUninitialized && MontageCVars::bEarlyOutMontageWhenUninitialized)
2775         Возвращает 0.0f
2778       Если (MontageCVars::bFlushCompletedMontagesOnPlay)
2780         Вызывает ConditionalFlushCompletedMontages()
2785     Если (MontageToPlay->bEnableRootMotionTranslation || MontageToPlay->bEnableRootMotionRotation)
2787       Объявляет — FAnimMontageInstance* ActiveRootMotionMontageInstance = GetRootMotionMontageInstance();
2788       Если (ActiveRootMotionMontageInstance)
2790         Вызывает ActiveRootMotionMontageInstance->Stop(BlendInSettings)
2793         Если (bUninitialized && MontageCVars::bEarlyOutMontageWhenUninitialized)
2795           Возвращает 0.0f
2800     Объявляет — FAnimMontageInstance* NewInstance = new FAnimMontageInstance(this);
2801     Вызывает check(NewInstance)
2803     Объявляет — const float MontageLength = MontageToPlay->GetPlayLength();
2805     Вызывает NewInstance->Initialize(MontageToPlay)
2806     Вызывает NewInstance->Play(InPlayRate, BlendInSettings)
2807     Вызывает NewInstance->SetPosition(FMath::Clamp(InTimeToStartMontageAt, 0.f, MontageLength))
2808     Вызывает MontageInstances.Add(NewInstance)
2809     Вызывает ActiveMontagesMap.Add(MontageToPlay, NewInstance)
2812     Если (MontageToPlay->HasRootMotion())
2814       Записывает в RootMotionMontageInstance значение NewInstance
2817     Вызывает OnMontageStarted.Broadcast(MontageToPlay)
2819     Вызывает UE_LOGF(LogAnimMontage, Verbose, "Montage_Play: AnimMontage: %ls,  (DesiredWeight:%0.2f, Weight:%0.2f)", *NewInstance->Montage->GetName(), NewInstance->GetDesiredWeight(), NewInstance->GetWeight())
2822     Возвращает (ReturnValueType == EMontagePlayReturnType::MontageLength) ? MontageLength : (MontageLength / (InPlayRate*MontageToPlay->RateScale))
2824   Иначе
2826     Вызывает UE_LOGF(LogAnimMontage, Warning, "Playing a Montage (%ls) for the wrong Skeleton (%ls) instead of (%ls).", *GetNameSafe(MontageToPlay), *GetNameSafe(CurrentSkeleton), *GetNameSafe(MontageToPlay->GetSkeleton()))
2831 Возвращает 0.f
```

<a id="sym-1313630"></a>

## UAnimInstance::Montage_Play

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2835 · function

```
float UAnimInstance::Montage_Play(UAnimMontage * MontageToPlay,float InPlayRate,EMontagePlayReturnType ReturnValueType,float InTimeToStartMontageAt,bool bStopAllMontages)
```

AST · строки 2835–2846

```
2837 Объявляет — FMontageBlendSettings BlendSettings;
2838 Если (MontageToPlay)
2840   Записывает в BlendSettings.Blend значение MontageToPlay->BlendIn
2841   Записывает в BlendSettings.BlendMode значение MontageToPlay->BlendModeIn
2842   Записывает в BlendSettings.BlendProfile значение MontageToPlay->BlendProfileIn
2845 Возвращает Montage_PlayInternal(MontageToPlay, BlendSettings, InPlayRate, ReturnValueType, InTimeToStartMontageAt, bStopAllMontages)
```

<a id="sym-1313631"></a>

## UAnimInstance::Montage_PlayWithBlendIn

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2848 · function

```
float UAnimInstance::Montage_PlayWithBlendIn(UAnimMontage * MontageToPlay,const FAlphaBlendArgs & BlendIn,float InPlayRate,EMontagePlayReturnType ReturnValueType,float InTimeToStartMontageAt,bool bStopAllMontages)
```

AST · строки 2848–2860

```
2850 Объявляет — FMontageBlendSettings BlendSettings;
2851 Записывает в BlendSettings.Blend значение BlendIn
2853 Если (MontageToPlay)
2855   Записывает в BlendSettings.BlendMode значение MontageToPlay->BlendModeIn
2856   Записывает в BlendSettings.BlendProfile значение MontageToPlay->BlendProfileIn
2859 Возвращает Montage_PlayInternal(MontageToPlay, BlendSettings, InPlayRate, ReturnValueType, InTimeToStartMontageAt, bStopAllMontages)
```

<a id="sym-1313632"></a>

## UAnimInstance::Montage_PlayWithBlendSettings

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2862 · function

```
float UAnimInstance::Montage_PlayWithBlendSettings(UAnimMontage * MontageToPlay,const FMontageBlendSettings & BlendInSettings,float InPlayRate,EMontagePlayReturnType ReturnValueType,float InTimeToStartMontageAt,bool bStopAllMontages)
```

Возвращает результат Montage_PlayInternal с аргументами MontageToPlay, BlendInSettings, InPlayRate, ReturnValueType, InTimeToStartMontageAt, bStopAllMontages. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2862–2865

```
2864 Возвращает Montage_PlayInternal(MontageToPlay, BlendInSettings, InPlayRate, ReturnValueType, InTimeToStartMontageAt, bStopAllMontages)
```

<a id="sym-1313633"></a>

## UAnimInstance::Montage_StopInternal

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2867 · function

```
void UAnimInstance::Montage_StopInternal(TFunctionRef<FMontageBlendSettings (const FAnimMontageInstance *)> AlphaBlendSelectorFunction,const UAnimMontage * Montage)
```

AST · строки 2867–2895

```
2869 Если (Montage)
2871   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
2872   Если (MontageInstance)
2874     Вызывает MontageInstance->Stop(AlphaBlendSelectorFunction(MontageInstance))
2877 Иначе
2880   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2882     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2883     Если (MontageInstance && MontageInstance->IsActive())
2885       Вызывает MontageInstance->Stop(AlphaBlendSelectorFunction(MontageInstance))
2888       Если (bUninitialized && MontageCVars::bEarlyOutMontageWhenUninitialized)
2890         Завершает вызов без значения
```

<a id="sym-1313634"></a>

## UAnimInstance::Montage_Stop

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2897 · function

```
void UAnimInstance::Montage_Stop(float InBlendOutTime,const UAnimMontage * Montage)
```

AST · строки 2897–2915

```
2899 Объявляет — auto AlphaBlendFromInstanceAndInBlendOutTime = [InBlendOutTime](const FAnimMontageInstance* InMontageInstance) { FMontageBlendSettings BlendOutSettings; if (const UAnimMontage* InstanceMontage = InMontageInstance->Montage) { //Grab all settings from the montage, except BlendTime BlendOutSettings.Blend = InstanceMontage->BlendOut; BlendOutSettings.Blend.BlendTime = InBlendOutTime; BlendOutSettings.BlendMode = InstanceMontage->BlendModeOut; BlendOutSettings.BlendProfile = InstanceMontage->BlendProfileOut; } return BlendOutSettings; };
2914 Вызывает Montage_StopInternal(AlphaBlendFromInstanceAndInBlendOutTime, Montage)
```

<a id="sym-1313635"></a>

## UAnimInstance::Montage_Stop::__anon5aef07810602

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2900 · function

```
UAnimInstance::Montage_Stop::__anon5aef07810602(const FAnimMontageInstance* InMontageInstance)
```

Лямбда AST · строки 2900–2912

```
2899 Захват лямбды — [InBlendOutTime]
2901 Объявляет — FMontageBlendSettings BlendOutSettings;
2902 Если (const UAnimMontage* InstanceMontage = InMontageInstance->Montage)
2905   Записывает в BlendOutSettings.Blend значение InstanceMontage->BlendOut
2906   Записывает в BlendOutSettings.Blend.BlendTime значение InBlendOutTime
2907   Записывает в BlendOutSettings.BlendMode значение InstanceMontage->BlendModeOut
2908   Записывает в BlendOutSettings.BlendProfile значение InstanceMontage->BlendProfileOut
2911 Возвращает BlendOutSettings
```

<a id="sym-1313636"></a>

## UAnimInstance::Montage_StopWithBlendOut

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2917 · function

```
void UAnimInstance::Montage_StopWithBlendOut(const FAlphaBlendArgs & BlendOutArgs,const UAnimMontage * Montage)
```

AST · строки 2917–2934

```
2919 Объявляет — auto AlphaBlendPassthrough = [BlendOutArgs](const FAnimMontageInstance* InMontageInstance) { FMontageBlendSettings BlendOutSettings; if (const UAnimMontage* InstanceMontage = InMontageInstance->Montage) { //Grab all settings from the montage, except the FAlphaBlend BlendOutSettings.Blend = BlendOutArgs; BlendOutSettings.BlendMode = InstanceMontage->BlendModeOut; BlendOutSettings.BlendProfile = InstanceMontage->BlendProfileOut; } return BlendOutSettings; };
2933 Вызывает Montage_StopInternal(AlphaBlendPassthrough, Montage)
```

<a id="sym-1313637"></a>

## UAnimInstance::Montage_StopWithBlendOut::__anon5aef07810702

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2920 · function

```
UAnimInstance::Montage_StopWithBlendOut::__anon5aef07810702(const FAnimMontageInstance* InMontageInstance)
```

Лямбда AST · строки 2920–2931

```
2919 Захват лямбды — [BlendOutArgs]
2921 Объявляет — FMontageBlendSettings BlendOutSettings;
2922 Если (const UAnimMontage* InstanceMontage = InMontageInstance->Montage)
2925   Записывает в BlendOutSettings.Blend значение BlendOutArgs
2926   Записывает в BlendOutSettings.BlendMode значение InstanceMontage->BlendModeOut
2927   Записывает в BlendOutSettings.BlendProfile значение InstanceMontage->BlendProfileOut
2930 Возвращает BlendOutSettings
```

<a id="sym-1313638"></a>

## UAnimInstance::Montage_StopWithBlendSettings

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2936 · function

```
void UAnimInstance::Montage_StopWithBlendSettings(const FMontageBlendSettings & BlendOutSettings,const UAnimMontage * Montage)
```

AST · строки 2936–2944

```
2938 Объявляет — auto AlphaBlendPassthrough = [BlendOutSettings](const FAnimMontageInstance* InMontageInstance) { return BlendOutSettings; };
2943 Вызывает Montage_StopInternal(AlphaBlendPassthrough, Montage)
```

<a id="sym-1313639"></a>

## UAnimInstance::Montage_StopWithBlendSettings::__anon5aef07810802

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2939 · function

```
UAnimInstance::Montage_StopWithBlendSettings::__anon5aef07810802(const FAnimMontageInstance* InMontageInstance)
```

Лямбда AST · строки 2939–2941

```
2938 Захват лямбды — [BlendOutSettings]
2940 Возвращает BlendOutSettings
```

<a id="sym-1313640"></a>

## UAnimInstance::Montage_StopGroupByName

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2946 · function

```
void UAnimInstance::Montage_StopGroupByName(float InBlendOutTime,FName GroupName)
```

AST · строки 2946–2956

```
2948 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2950   Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2951   Если (MontageInstance && MontageInstance->Montage && MontageInstance->IsActive() && (MontageInstance->Montage->GetGroupName() == GroupName))
2953     Вызывает MontageInstances[InstanceIndex]->Stop(FAlphaBlend(MontageInstance->Montage->BlendOut, InBlendOutTime))
```

<a id="sym-1313641"></a>

## UAnimInstance::Montage_Pause

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2958 · function

```
void UAnimInstance::Montage_Pause(const UAnimMontage * Montage)
```

AST · строки 2958–2980

```
2960 Если (Montage)
2962   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
2963   Если (MontageInstance)
2965     Вызывает MontageInstance->Pause()
2968 Иначе
2971   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2973     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2974     Если (MontageInstance && MontageInstance->IsActive())
2976       Вызывает MontageInstance->Pause()
```

<a id="sym-1313642"></a>

## UAnimInstance::Montage_Resume

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 2982 · function

```
void UAnimInstance::Montage_Resume(const UAnimMontage * Montage)
```

AST · строки 2982–3004

```
2984 Если (Montage)
2986   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
2987   Если (MontageInstance && !MontageInstance->IsPlaying())
2989     Вызывает MontageInstance->SetPlaying(true)
2992 Иначе
2995   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
2997     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
2998     Если (MontageInstance && MontageInstance->IsActive() && !MontageInstance->IsPlaying())
3000       Вызывает MontageInstance->SetPlaying(true)
```

<a id="sym-1313643"></a>

## UAnimInstance::Montage_JumpToSection

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3006 · function

```
void UAnimInstance::Montage_JumpToSection(FName SectionName,const UAnimMontage * Montage)
```

AST · строки 3006–3030

```
3008 Если (Montage)
3010   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3011   Если (MontageInstance)
3013     Объявляет — bool const bEndOfSection = (MontageInstance->GetPlayRate() < 0.f);
3014     Вызывает MontageInstance->JumpToSectionName(SectionName, bEndOfSection)
3017 Иначе
3020   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3022     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3023     Если (MontageInstance && MontageInstance->IsActive())
3025       Объявляет — bool const bEndOfSection = (MontageInstance->GetPlayRate() < 0.f);
3026       Вызывает MontageInstance->JumpToSectionName(SectionName, bEndOfSection)
```

<a id="sym-1313644"></a>

## UAnimInstance::Montage_JumpToSectionsEnd

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3032 · function

```
void UAnimInstance::Montage_JumpToSectionsEnd(FName SectionName,const UAnimMontage * Montage)
```

AST · строки 3032–3056

```
3034 Если (Montage)
3036   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3037   Если (MontageInstance)
3039     Объявляет — bool const bEndOfSection = (MontageInstance->GetPlayRate() >= 0.f);
3040     Вызывает MontageInstance->JumpToSectionName(SectionName, bEndOfSection)
3043 Иначе
3046   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3048     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3049     Если (MontageInstance && MontageInstance->IsActive())
3051       Объявляет — bool const bEndOfSection = (MontageInstance->GetPlayRate() >= 0.f);
3052       Вызывает MontageInstance->JumpToSectionName(SectionName, bEndOfSection)
```

<a id="sym-1313645"></a>

## UAnimInstance::Montage_SetNextSection

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3058 · function

```
void UAnimInstance::Montage_SetNextSection(FName SectionNameToChange,FName NextSection,const UAnimMontage * Montage)
```

AST · строки 3058–3088

```
3060 Если (Montage)
3062   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3063   Если (MontageInstance)
3065     Вызывает MontageInstance->SetNextSectionName(SectionNameToChange, NextSection)
3068 Иначе
3070   Объявляет — bool bFoundOne = false;
3073   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3075     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3076     Если (MontageInstance && MontageInstance->IsActive())
3078       Вызывает MontageInstance->SetNextSectionName(SectionNameToChange, NextSection)
3079       Записывает в bFoundOne значение true
3083   Если (!bFoundOne)
3085     Записывает в bFoundOne значение true
```

<a id="sym-1313646"></a>

## UAnimInstance::Montage_SetPlayRate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3090 · function

```
void UAnimInstance::Montage_SetPlayRate(const UAnimMontage * Montage,float NewPlayRate)
```

AST · строки 3090–3112

```
3092 Если (Montage)
3094   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3095   Если (MontageInstance)
3097     Вызывает MontageInstance->SetPlayRate(NewPlayRate)
3100 Иначе
3103   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3105     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3106     Если (MontageInstance && MontageInstance->IsActive())
3108       Вызывает MontageInstance->SetPlayRate(NewPlayRate)
```

<a id="sym-1313647"></a>

## UAnimInstance::Montage_IsActive

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3114 · function

```
bool UAnimInstance::Montage_IsActive(const UAnimMontage * Montage) const
```

AST · строки 3114–3138

```
3116 Если (Montage)
3118   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3119   Если (MontageInstance)
3121     Возвращает true
3124 Иначе
3127   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3129     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3130     Если (MontageInstance && MontageInstance->IsActive())
3132       Возвращает true
3137 Возвращает false
```

<a id="sym-1313648"></a>

## UAnimInstance::Montage_IsPlaying

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3140 · function

```
bool UAnimInstance::Montage_IsPlaying(const UAnimMontage * Montage) const
```

AST · строки 3140–3164

```
3142 Если (Montage)
3144   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3145   Если (MontageInstance)
3147     Возвращает MontageInstance->IsPlaying()
3150 Иначе
3153   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3155     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3156     Если (MontageInstance && MontageInstance->IsActive() && MontageInstance->IsPlaying())
3158       Возвращает true
3163 Возвращает false
```

<a id="sym-1313649"></a>

## UAnimInstance::Montage_GetCurrentSection

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3166 · function

```
FName UAnimInstance::Montage_GetCurrentSection(const UAnimMontage * Montage) const
```

AST · строки 3166–3190

```
3168 Если (Montage)
3170   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3171   Если (MontageInstance)
3173     Возвращает MontageInstance->GetCurrentSection()
3176 Иначе
3179   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3181     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3182     Если (MontageInstance && MontageInstance->IsActive())
3184       Возвращает MontageInstance->GetCurrentSection()
3189 Возвращает NAME_None
```

<a id="sym-1313650"></a>

## UAnimInstance::Montage_SetEndDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3192 · function

```
void UAnimInstance::Montage_SetEndDelegate(FOnMontageEnded & InOnMontageEnded,UAnimMontage * Montage)
```

AST · строки 3192–3214

```
3194 Если (Montage)
3196   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3197   Если (MontageInstance)
3199     Записывает в MontageInstance->OnMontageEnded значение InOnMontageEnded
3202 Иначе
3205   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3207     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3208     Если (MontageInstance && MontageInstance->IsActive())
3210       Записывает в MontageInstance->OnMontageEnded значение InOnMontageEnded
```

<a id="sym-1313651"></a>

## UAnimInstance::Montage_SetBlendingOutDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3216 · function

```
void UAnimInstance::Montage_SetBlendingOutDelegate(FOnMontageBlendingOutStarted & InOnMontageBlendingOut,UAnimMontage * Montage)
```

AST · строки 3216–3238

```
3218 Если (Montage)
3220   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3221   Если (MontageInstance)
3223     Записывает в MontageInstance->OnMontageBlendingOutStarted значение InOnMontageBlendingOut
3226 Иначе
3229   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3231     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3232     Если (MontageInstance && MontageInstance->IsActive())
3234       Записывает в MontageInstance->OnMontageBlendingOutStarted значение InOnMontageBlendingOut
```

<a id="sym-1313652"></a>

## UAnimInstance::Montage_SetBlendedInDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3241 · function

```
void UAnimInstance::Montage_SetBlendedInDelegate(FOnMontageBlendedInEnded & InOnMontageBlendedIn,UAnimMontage * Montage)
```

AST · строки 3241–3263

```
3243 Если (Montage)
3245   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3246   Если (MontageInstance)
3248     Записывает в MontageInstance->OnMontageBlendedInEnded значение InOnMontageBlendedIn
3251 Иначе
3254   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3256     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3257     Если (MontageInstance && MontageInstance->IsActive())
3259       Записывает в MontageInstance->OnMontageBlendedInEnded значение InOnMontageBlendedIn
```

<a id="sym-1313653"></a>

## UAnimInstance::Montage_GetEndedDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3265 · function

```
FOnMontageEnded * UAnimInstance::Montage_GetEndedDelegate(UAnimMontage * Montage)
```

AST · строки 3265–3289

```
3267 Если (Montage)
3269   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3270   Если (MontageInstance)
3272     Возвращает &MontageInstance->OnMontageEnded
3275 Иначе
3278   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3280     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3281     Если (MontageInstance && MontageInstance->IsActive())
3283       Возвращает &MontageInstance->OnMontageEnded
3288 Возвращает nullptr
```

<a id="sym-1313654"></a>

## UAnimInstance::Montage_GetBlendingOutDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3291 · function

```
FOnMontageBlendingOutStarted * UAnimInstance::Montage_GetBlendingOutDelegate(UAnimMontage * Montage)
```

AST · строки 3291–3315

```
3293 Если (Montage)
3295   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3296   Если (MontageInstance)
3298     Возвращает &MontageInstance->OnMontageBlendingOutStarted
3301 Иначе
3304   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3306     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3307     Если (MontageInstance && MontageInstance->IsActive())
3309       Возвращает &MontageInstance->OnMontageBlendingOutStarted
3314 Возвращает NULL
```

<a id="sym-1313655"></a>

## UAnimInstance::Montage_GetComputeFrameDeltaTimeDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3317 · function

```
FComputeDeltaFrameTime * UAnimInstance::Montage_GetComputeFrameDeltaTimeDelegate(const UAnimMontage * Montage)
```

AST · строки 3317–3341

```
3319 Если (Montage)
3321   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3322   Если (MontageInstance)
3324     Возвращает &MontageInstance->OnComputeDeltaFrameTime
3327 Иначе
3330   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3332     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3333     Если (MontageInstance && MontageInstance->IsActive())
3335       Возвращает &MontageInstance->OnComputeDeltaFrameTime
3340 Возвращает nullptr
```

<a id="sym-1313656"></a>

## UAnimInstance::Montage_SetSectionChangedDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3343 · function

```
void UAnimInstance::Montage_SetSectionChangedDelegate(FOnMontageSectionChanged & InOnMontageSectionChanged,UAnimMontage * Montage)
```

AST · строки 3343–3365

```
3345 Если (Montage)
3347   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3348   Если (MontageInstance)
3350     Записывает в MontageInstance->OnMontageSectionChanged значение InOnMontageSectionChanged
3353 Иначе
3356   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3358     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3359     Если (MontageInstance && MontageInstance->IsActive())
3361       Записывает в MontageInstance->OnMontageSectionChanged значение InOnMontageSectionChanged
```

<a id="sym-1313657"></a>

## UAnimInstance::Montage_GetSectionChangedDelegate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3367 · function

```
FOnMontageSectionChanged * UAnimInstance::Montage_GetSectionChangedDelegate(UAnimMontage * Montage)
```

AST · строки 3367–3391

```
3369 Если (Montage)
3371   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3372   Если (MontageInstance)
3374     Возвращает &MontageInstance->OnMontageSectionChanged
3377 Иначе
3380   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3382     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3383     Если (MontageInstance && MontageInstance->IsActive())
3385       Возвращает &MontageInstance->OnMontageSectionChanged
3390 Возвращает NULL
```

<a id="sym-1313658"></a>

## UAnimInstance::Montage_SetPosition

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3393 · function

```
void UAnimInstance::Montage_SetPosition(const UAnimMontage * Montage,float NewPosition)
```

AST · строки 3393–3415

```
3395 Если (Montage)
3397   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3398   Если (MontageInstance)
3400     Вызывает MontageInstance->SetPosition(NewPosition)
3403 Иначе
3406   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3408     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3409     Если (MontageInstance && MontageInstance->IsActive())
3411       Вызывает MontageInstance->SetPosition(NewPosition)
```

<a id="sym-1313659"></a>

## UAnimInstance::Montage_GetPosition

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3417 · function

```
float UAnimInstance::Montage_GetPosition(const UAnimMontage * Montage) const
```

AST · строки 3417–3441

```
3419 Если (Montage)
3421   Объявляет — const FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3422   Если (MontageInstance)
3424     Возвращает MontageInstance->GetPosition()
3427 Иначе
3430   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3432     Объявляет — const FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3433     Если (MontageInstance && MontageInstance->IsActive())
3435       Возвращает MontageInstance->GetPosition()
3440 Возвращает 0.f
```

<a id="sym-1313660"></a>

## UAnimInstance::Montage_GetIsStopped

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3443 · function

```
bool UAnimInstance::Montage_GetIsStopped(const UAnimMontage * Montage) const
```

AST · строки 3443–3451

```
3445 Если (Montage)
3447   Объявляет — const FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3448   Возвращает (!MontageInstance)
3450 Возвращает true
```

<a id="sym-1313661"></a>

## UAnimInstance::Montage_GetBlendTime

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3453 · function

```
float UAnimInstance::Montage_GetBlendTime(const UAnimMontage * Montage) const
```

AST · строки 3453–3477

```
3455 Если (Montage)
3457   Объявляет — const FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3458   Если (MontageInstance)
3460     Возвращает MontageInstance->GetBlendTime()
3463 Иначе
3466   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3468     Объявляет — const FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3469     Если (MontageInstance && MontageInstance->IsActive())
3471       Возвращает MontageInstance->GetBlendTime()
3476 Возвращает 0.f
```

<a id="sym-1313662"></a>

## UAnimInstance::Montage_GetPlayRate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3479 · function

```
float UAnimInstance::Montage_GetPlayRate(const UAnimMontage * Montage) const
```

AST · строки 3479–3503

```
3481 Если (Montage)
3483   Объявляет — const FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3484   Если (MontageInstance)
3486     Возвращает MontageInstance->GetPlayRate()
3489 Иначе
3492   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3494     Объявляет — const FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3495     Если (MontageInstance && MontageInstance->IsActive())
3497       Возвращает MontageInstance->GetPlayRate()
3502 Возвращает 0.f
```

<a id="sym-1313663"></a>

## UAnimInstance::Montage_GetEffectivePlayRate

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3505 · function

```
float UAnimInstance::Montage_GetEffectivePlayRate(const UAnimMontage * Montage) const
```

AST · строки 3505–3529

```
3507 Если (Montage)
3509   Объявляет — const FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3510   Если (MontageInstance)
3512     Возвращает MontageInstance->GetPlayRate() * Montage->RateScale
3515 Иначе
3518   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3520     Объявляет — const FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3521     Если (MontageInstance && MontageInstance->IsActive() && MontageInstance->Montage)
3523       Возвращает MontageInstance->GetPlayRate() * MontageInstance->Montage->RateScale
3528 Возвращает 0.f
```

<a id="sym-1313664"></a>

## UAnimInstance::DynamicMontage_IsPlayingFrom

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3531 · function

```
bool UAnimInstance::DynamicMontage_IsPlayingFrom(const UAnimSequenceBase * Animation) const
```

AST · строки 3531–3552

```
3533 Если (!Animation)
3535   Возвращает false
3538 Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(Animation))
3540   Возвращает Montage_IsPlaying(AnimMontage)
3543 Перебор — for (const TPair<UAnimMontage*, FAnimMontageInstance*>& ActiveMontage : ActiveMontagesMap)
3545   Если (ActiveMontage.Key->IsDynamicMontage() && ActiveMontage.Key->GetFirstAnimReference() == Animation)
3547     Возвращает ActiveMontage.Value->IsPlaying()
3551 Возвращает false
```

<a id="sym-1313665"></a>

## UAnimInstance::MontageSync_Follow

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3554 · function

```
void UAnimInstance::MontageSync_Follow(const UAnimMontage * MontageFollower,const UAnimInstance * OtherAnimInstance,const UAnimMontage * MontageLeader)
```

AST · строки 3554–3569

```
3556 Если (!MontageFollower || !OtherAnimInstance || !MontageLeader)
3558   Завершает вызов без значения
3561 Объявляет — FAnimMontageInstance* FollowerMontageInstance = GetActiveInstanceForMontage(MontageFollower);
3562 Объявляет — FAnimMontageInstance* LeaderMontageInstance = OtherAnimInstance->GetActiveInstanceForMontage(MontageLeader);
3563 Если (!FollowerMontageInstance || !LeaderMontageInstance)
3565   Завершает вызов без значения
3568 Вызывает FollowerMontageInstance->MontageSync_Follow(LeaderMontageInstance)
```

<a id="sym-1313666"></a>

## UAnimInstance::MontageSync_StopFollowing

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3571 · function

```
void UAnimInstance::MontageSync_StopFollowing(const UAnimMontage * MontageFollower)
```

AST · строки 3571–3585

```
3573 Если (!MontageFollower)
3575   Завершает вызов без значения
3578 Объявляет — FAnimMontageInstance* FollowerMontageInstance = GetActiveInstanceForMontage(MontageFollower);
3579 Если (!FollowerMontageInstance)
3581   Завершает вызов без значения
3584 Вызывает FollowerMontageInstance->MontageSync_StopFollowing()
```

<a id="sym-1313667"></a>

## UAnimInstance::Montage_GetNextSectionID

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3587 · function

```
int32 UAnimInstance::Montage_GetNextSectionID(UAnimMontage const * const Montage,int32 const & CurrentSectionID) const
```

AST · строки 3587–3611

```
3589 Если (Montage)
3591   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveInstanceForMontage(Montage);
3592   Если (MontageInstance)
3594     Возвращает MontageInstance->GetNextSectionID(CurrentSectionID)
3597 Иначе
3600   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
3602     Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3603     Если (MontageInstance && MontageInstance->IsActive())
3605       Возвращает MontageInstance->GetNextSectionID(CurrentSectionID)
3610 Возвращает INDEX_NONE
```

<a id="sym-1313668"></a>

## UAnimInstance::IsAnyMontagePlaying

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3613 · function

```
bool UAnimInstance::IsAnyMontagePlaying() const
```

AST · строки 3613–3616

```
3615 Возвращает (MontageInstances.Num() > 0)
```

<a id="sym-1313669"></a>

## UAnimInstance::GetCurrentActiveMontage

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3618 · function

```
UAnimMontage * UAnimInstance::GetCurrentActiveMontage() const
```

AST · строки 3618–3632

```
3621 Объявляет — int32 const NumInstances = MontageInstances.Num();
3622 Цикл — for (int32 InstanceIndex = NumInstances - 1; InstanceIndex >= 0; InstanceIndex--)
3624   Объявляет — const FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3625   Если (MontageInstance && MontageInstance->IsActive())
3627     Возвращает MontageInstance->Montage
3631 Возвращает NULL
```

<a id="sym-1313670"></a>

## UAnimInstance::GetActiveMontageInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3634 · function

```
FAnimMontageInstance * UAnimInstance::GetActiveMontageInstance() const
```

AST · строки 3634–3648

```
3637 Объявляет — int32 const NumInstances = MontageInstances.Num();
3638 Цикл — for (int32 InstanceIndex = NumInstances - 1; InstanceIndex >= 0; InstanceIndex--)
3640   Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3641   Если (MontageInstance && MontageInstance->IsActive())
3643     Возвращает MontageInstance
3647 Возвращает NULL
```

<a id="sym-1313671"></a>

## UAnimInstance::StopAllMontages

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3650 · function

```
void UAnimInstance::StopAllMontages(float BlendOut)
```

AST · строки 3650–3669

```
3652 Цикл — for (int32 Index = MontageInstances.Num() - 1; Index >= 0; Index--)
3654   Если (!MontageInstances.IsValidIndex(Index))
3658     Переходит к следующей итерации — continue;
3661   Вызывает MontageInstances[Index]->Stop(FAlphaBlend(BlendOut), true)
3664   Если (bUninitialized && MontageCVars::bEarlyOutMontageWhenUninitialized)
3666     Завершает вызов без значения
```

<a id="sym-1313672"></a>

## UAnimInstance::StopAllMontagesByGroupName

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3671 · function

```
void UAnimInstance::StopAllMontagesByGroupName(FName InGroupName,const FMontageBlendSettings & BlendOutSettings)
```

AST · строки 3671–3694

```
3673 Цикл — for (int32 InstanceIndex = MontageInstances.Num() - 1; InstanceIndex >= 0; InstanceIndex--)
3675   Если (!MontageInstances.IsValidIndex(InstanceIndex))
3679     Переходит к следующей итерации — continue;
3682   Объявляет — FAnimMontageInstance* MontageInstance = MontageInstances[InstanceIndex];
3683   Если (MontageInstance && MontageInstance->Montage && (MontageInstance->Montage->GetGroupName() == InGroupName))
3685     Вызывает MontageInstance->Stop(BlendOutSettings, true)
3688     Если (bUninitialized && MontageCVars::bEarlyOutMontageWhenUninitialized)
3690       Завершает вызов без значения
```

<a id="sym-1313673"></a>

## UAnimInstance::OnMontageInstanceStopped

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3696 · function

```
void UAnimInstance::OnMontageInstanceStopped(FAnimMontageInstance & StoppedMontageInstance)
```

Передаёт управление ClearMontageInstanceReferences с аргументами StoppedMontageInstance. Сам вызов записан как отдельная инструкция.

AST · строки 3696–3699

```
3698 Вызывает ClearMontageInstanceReferences(StoppedMontageInstance)
```

<a id="sym-1313674"></a>

## UAnimInstance::ClearMontageInstanceReferences

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3701 · function

```
void UAnimInstance::ClearMontageInstanceReferences(FAnimMontageInstance & InMontageInstance)
```

AST · строки 3701–3731

```
3703 Если (UAnimMontage* MontageStopped = InMontageInstance.Montage)
3706   Объявляет — FAnimMontageInstance** AnimInstancePtr = ActiveMontagesMap.Find(MontageStopped);
3707   Если (AnimInstancePtr && (*AnimInstancePtr == &InMontageInstance))
3709     Вызывает ActiveMontagesMap.Remove(MontageStopped)
3712 Иначе
3716   Если (ActiveMontagesMap.FindKey(&InMontageInstance) != nullptr)
3718     Вызывает UE_LOGF(LogAnimation, Warning, "%ls: null montage found in the montage instance array!!", *GetName())
3723 Если (RootMotionMontageInstance == &InMontageInstance)
3725   Записывает в RootMotionMontageInstance значение nullptr
3729 Вызывает InMontageInstance.MontageSync_StopFollowing()
3730 Вызывает InMontageInstance.MontageSync_StopLeading()
```

<a id="sym-1313675"></a>

## UAnimInstance::GetLinkedInputPoseNode

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3733 · function

```
FAnimNode_LinkedInputPose * UAnimInstance::GetLinkedInputPoseNode(FName InLinkedInputName,FName InGraph)
```

AST · строки 3733–3769

```
3735 Объявляет — const FAnimInstanceProxy& Proxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
3736 Если (InLinkedInputName == NAME_None && InGraph == NAME_None)
3738   Возвращает Proxy.DefaultLinkedInstanceInputNode
3740 Иначе
3740   Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
3742     Если (InLinkedInputName == NAME_None)
3744       Записывает в InLinkedInputName значение FAnimNode_LinkedInputPose::DefaultInputPoseName
3746     Если (InGraph == NAME_None)
3748       Записывает в InGraph значение NAME_AnimGraph
3750     Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimBlueprintClass->GetAnimBlueprintFunctions())
3752       Если (AnimBlueprintFunction.Name == InGraph)
3754         Вызывает check(AnimBlueprintFunction.InputPoseNames.Num() == AnimBlueprintFunction.InputPoseNodeProperties.Num())
3755         Цикл — for(int32 InputIndex = 0; InputIndex < AnimBlueprintFunction.InputPoseNames.Num(); ++InputIndex)
3757           Если (AnimBlueprintFunction.InputPoseNames[InputIndex] == InLinkedInputName && AnimBlueprintFunction.InputPoseNodeProperties[InputIndex] != nullptr)
3759             Объявляет — FAnimNode_LinkedInputPose* LinkedInput = AnimBlueprintFunction.InputPoseNodeProperties[InputIndex]->ContainerPtrToValuePtr<FAnimNode_LinkedInputPose>(this);
3760             Вызывает check(LinkedInput->Name == InLinkedInputName)
3761             Возвращает LinkedInput
3768 Возвращает nullptr
```

<a id="sym-1313676"></a>

## UAnimInstance::GetLinkedAnimGraphInstanceByTag

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3771 · function

```
UAnimInstance * UAnimInstance::GetLinkedAnimGraphInstanceByTag(FName InTag) const
```

AST · строки 3771–3786

```
3773 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
3775   Если (const FAnimSubsystem_Tag* TagSubsystem = AnimBlueprintClass->FindSubsystem<FAnimSubsystem_Tag>())
3777     Объявляет — const FAnimNode_LinkedAnimGraph* LinkedAnimGraph = TagSubsystem->FindNodeByTag<FAnimNode_LinkedAnimGraph>(InTag, this);
3778     Если (LinkedAnimGraph)
3780       Возвращает LinkedAnimGraph->GetTargetInstance<UAnimInstance>()
3785 Возвращает nullptr
```

<a id="sym-1313677"></a>

## UAnimInstance::GetLinkedAnimGraphInstancesByTag

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3788 · function

```
void UAnimInstance::GetLinkedAnimGraphInstancesByTag(FName InTag,TArray<UAnimInstance * > & OutLinkedInstances) const
```

AST · строки 3788–3794

```
3790 Если (UAnimInstance* Instance = GetLinkedAnimGraphInstanceByTag(InTag))
3792   Вызывает OutLinkedInstances.Add(Instance)
```

<a id="sym-1313678"></a>

## UAnimInstance::LinkAnimGraphByTag

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3796 · function

```
void UAnimInstance::LinkAnimGraphByTag(FName InTag,TSubclassOf<UAnimInstance> InClass)
```

AST · строки 3796–3815

```
3799 Если (USkeletalMeshComponent* MeshComp = GetSkelMeshComponent())
3801   Вызывает HandleExistingParallelEvaluationTask(MeshComp)
3804 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
3806   Если (const FAnimSubsystem_Tag* TagSubsystem = AnimBlueprintClass->FindSubsystem<FAnimSubsystem_Tag>())
3808     Объявляет — FAnimNode_LinkedAnimGraph* LinkedAnimGraph = TagSubsystem->FindNodeByTag<FAnimNode_LinkedAnimGraph>(InTag, this);
3809     Если (LinkedAnimGraph)
3811       Вызывает LinkedAnimGraph->SetAnimClass(InClass, this)
```

<a id="sym-1313679"></a>

## UAnimInstance::PerformLinkedLayerOverlayOperation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3817 · function

```
void UAnimInstance::PerformLinkedLayerOverlayOperation(TSubclassOf<UAnimInstance> InClass,TFunctionRef<UClass * (UClass * InClass,FAnimNode_LinkedAnimLayer *)> InClassSelectorFunction,bool bInDeferSubGraphInitialization)
```

AST · строки 3817–4140

```
3819 Ветка препроцессора — #if DO_CHECK
3820   Если (bInitializing)
3822     Вызывает UE_LOGF(LogAnimation, Warning, "Performing linked layer operations in initialization may produce unexpected results, please use the BlueprintLinkedAnimationLayersInitialized event to perform linked layer operations.")
3827 Если (USkeletalMeshComponent* MeshComp = GetSkelMeshComponent())
3829   Вызывает HandleExistingParallelEvaluationTask(MeshComp)
3832 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
3834   Объявляет — UClass* NewClass = InClass.Get();
3835   Если (NewClass && IAnimClassInterface::GetFromClass(NewClass) == nullptr)
3838     Вызывает UE_LOGF(LogAnimation, Warning, "Performing linked layer operations with an invalid layer class: %ls", *NewClass->GetName())
3839     Завершает вызов без значения
3842   Объявляет — USkeletalMeshComponent* MeshComp = GetSkelMeshComponent();
3844   Вызывает MeshComp->ForEachAnimInstance([](UAnimInstance* InInstance) { // Make sure we have valid objects on all instances as initialization can route back // out of linked instances into other graphs, including 'this' InInstance->GetProxyOnAnyThread<FAnimInstanceProxy>().InitializeObjects(InInstance); })
3852   Объявляет — TMap<UClass*, TMap<FName, TArray<FAnimNode_LinkedAnimLayer*, TInlineAllocator<4>>, TInlineSetAllocator<4>>, TInlineSetAllocator<4>> LayerNodesToSet;
3854   Перебор — for(const FStructProperty* LayerNodeProperty : AnimBlueprintClass->GetLinkedAnimLayerNodeProperties())
3856     Объявляет — FAnimNode_LinkedAnimLayer* Layer = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(this);
3859     Объявляет — UClass* ClassToEvaluate = NewClass != nullptr ? NewClass : Layer->InstanceClass.Get();
3861     Если (ClassToEvaluate != nullptr)
3864       Объявляет — IAnimClassInterface* NewAnimClassInterface = IAnimClassInterface::GetFromClass(ClassToEvaluate);
3865       Если (const FAnimBlueprintFunction* FoundFunction = IAnimClassInterface::FindAnimBlueprintFunction(NewAnimClassInterface, Layer->Layer))
3867         Если (FoundFunction->bImplemented)
3869           Объявляет — UClass* ClassToSet = InClassSelectorFunction(NewClass, Layer);
3870           Объявляет — TMap<FName, TArray<FAnimNode_LinkedAnimLayer*, TInlineAllocator<4>>, TInlineSetAllocator<4>>& ClassLayerNodesToSet = LayerNodesToSet.FindOrAdd(ClassToSet);
3871           Объявляет — TArray<FAnimNode_LinkedAnimLayer*, TInlineAllocator<4>>& LayerNodes = ClassLayerNodesToSet.FindOrAdd(FoundFunction->Group);
3872           Вызывает LayerNodes.Add(Layer)
3876     Иначе
3879       Объявляет — UClass* ClassToSet = InClassSelectorFunction(NewClass, Layer);
3880       Объявляет — TMap<FName, TArray<FAnimNode_LinkedAnimLayer*, TInlineAllocator<4>>, TInlineSetAllocator<4>>& ClassLayerNodesToSet = LayerNodesToSet.FindOrAdd(ClassToSet);
3881       Объявляет — TArray<FAnimNode_LinkedAnimLayer*, TInlineAllocator<4>>& LayerNodes = ClassLayerNodesToSet.FindOrAdd(NAME_None);
3882       Вызывает LayerNodes.Add(Layer)
3886   Объявляет — auto UnlinkLayerNodesInInstance = [](UAnimInstance* InAnimInstance, TArrayView<FAnimNode_LinkedAnimLayer*> InLayerNodes) { const IAnimClassInterface* const NewLinkedInstanceClass = IAnimClassInterface::GetFromClass(InAnimInstance->GetClass()); for (const FStructProperty* const LayerNodeProperty : NewLinkedInstanceClass->GetLinkedAnimLayerNodeProperties()) { FAnimNode_LinkedAnimLayer* const LinkedAnimLayerNode = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(InAnimInstance); const bool bExternalLink = InLayerNodes.ContainsByPredicate([LinkedAnimLayerNode](const FAnimNode_LinkedAnimLayer* Layer) { return Layer->Layer == LinkedAnimLayerNode->Layer; }); if (bExternalLink) { LinkedAnimLayerNode->DynamicUnlink(InAnimInstance); } } };
3900   Объявляет — auto InitializeAndCacheBonesForLinkedRoot = [](FAnimNode_LinkedAnimLayer* InLayerNode, FAnimInstanceProxy& InThisProxy, UAnimInstance* InLinkedInstance, FAnimInstanceProxy& InLinkedProxy) { InLinkedProxy.InitializeObjects(InLinkedInstance); if (InLinkedInstance->GetSkelMeshComponent()->GetSkeletalMeshAsset() != nullptr) { FAnimationInitializeContext InitContext(&InThisProxy); InLayerNode->InitializeSubGraph_AnyThread(InitContext); FAnimationCacheBonesContext CacheBonesContext(&InThisProxy); InLayerNode->CacheBonesSubGraph_AnyThread(CacheBonesContext); } };
3913   Перебор — for (TPair<UClass*, TMap<FName, TArray<FAnimNode_LinkedAnimLayer*, TInlineAllocator<4>>, TInlineSetAllocator<4>>> ClassLayerNodesToSet : LayerNodesToSet)
3915     Перебор — for (TPair<FName, TArray<FAnimNode_LinkedAnimLayer*, TInlineAllocator<4>>> LayerPair : ClassLayerNodesToSet.Value)
3917       Если (FAnimSubsystem_SharedLinkedAnimLayers* SharedLinkedAnimLayers = FAnimSubsystem_SharedLinkedAnimLayers::GetFromMesh(MeshComp))
3920         Объявляет — UClass* ClassToSet = ClassLayerNodesToSet.Key;
3921         Перебор — for (FAnimNode_LinkedAnimLayer* LayerNode : LayerPair.Value)
3924           Если (ClassToSet != nullptr && ClassToSet != GetClass())
3926             Объявляет — UAnimInstance* TargetInstance = LayerNode->GetTargetInstance<UAnimInstance>();
3929             Если (TargetInstance == nullptr || ClassToSet != TargetInstance->GetClass())
3931               Объявляет — bool bIsNewInstance;
3932               Объявляет — const FName FunctionToLink = LayerNode->GetDynamicLinkFunctionName();
3933               Объявляет — UAnimInstance* LinkedInstance = SharedLinkedAnimLayers->AddLinkedFunction(this, ClassToSet, FunctionToLink, bIsNewInstance);
3935               Если (bIsNewInstance)
3938                 Вызывает UnlinkLayerNodesInInstance(LinkedInstance, LayerPair.Value)
3942               Вызывает LayerNode->SetLinkedLayerInstance(this, LinkedInstance)
3945               Обновляет LinkedInstance->bPropagateNotifiesToLinkedInstances операцией |= с LayerNode->bPropagateNotifiesToLinkedInstances
3946               Обновляет LinkedInstance->bReceiveNotifiesFromLinkedInstances операцией |= с LayerNode->bReceiveNotifiesFromLinkedInstances
3948               Если (!bInDeferSubGraphInitialization)
3950                 Объявляет — FAnimInstanceProxy& ThisProxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
3951                 Объявляет — FAnimInstanceProxy& LinkedProxy = LinkedInstance->GetProxyOnAnyThread<FAnimInstanceProxy>();
3954                 Вызывает InitializeAndCacheBonesForLinkedRoot(LayerNode, ThisProxy, LinkedInstance, LinkedProxy)
3958           Иначе
3960             Вызывает LayerNode->SetLinkedLayerInstance(this, nullptr)
3962             Если (!bInDeferSubGraphInitialization)
3964               Объявляет — UAnimInstance* LinkedInstance = LayerNode->GetTargetInstance<UAnimInstance>();
3965               Если (LayerNode->LinkedRoot && LinkedInstance)
3967                 Объявляет — FAnimInstanceProxy& ThisProxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
3968                 Объявляет — FAnimInstanceProxy& LinkedProxy = LinkedInstance->GetProxyOnAnyThread<FAnimInstanceProxy>();
3969                 Вызывает InitializeAndCacheBonesForLinkedRoot(LayerNode, ThisProxy, LinkedInstance, LinkedProxy)
3975       Иначе
3975         Если (LayerPair.Key == NAME_None)
3978           Перебор — for (FAnimNode_LinkedAnimLayer* LayerNode : LayerPair.Value)
3980             Объявляет — UClass* ClassToSet = ClassLayerNodesToSet.Key;
3983             Если (ClassToSet != nullptr && ClassToSet != GetClass())
3985               Объявляет — UAnimInstance* TargetInstance = LayerNode->GetTargetInstance<UAnimInstance>();
3988               Если (TargetInstance == nullptr || ClassToSet != TargetInstance->GetClass())
3990                 Объявляет — UAnimInstance* NewLinkedInstance = NewObject<UAnimInstance>(MeshComp, ClassToSet);
3991                 Записывает в NewLinkedInstance->bCreatedByLinkedAnimGraph значение true
3992                 Записывает в NewLinkedInstance->bPropagateNotifiesToLinkedInstances значение LayerNode->bPropagateNotifiesToLinkedInstances
3993                 Записывает в NewLinkedInstance->bReceiveNotifiesFromLinkedInstances значение LayerNode->bReceiveNotifiesFromLinkedInstances
3994                 Вызывает NewLinkedInstance->InitializeAnimation()
3996                 Если (MeshComp->HasBegunPlay())
3998                   Вызывает NewLinkedInstance->NativeBeginPlay()
3999                   Вызывает NewLinkedInstance->BlueprintBeginPlay()
4003                 Вызывает UnlinkLayerNodesInInstance(NewLinkedInstance, LayerPair.Value)
4005                 Вызывает LayerNode->SetLinkedLayerInstance(this, NewLinkedInstance)
4007                 Если (!bInDeferSubGraphInitialization)
4010                   Если (LayerNode->LinkedRoot)
4012                     Объявляет — FAnimInstanceProxy& ThisProxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
4013                     Объявляет — FAnimInstanceProxy& LinkedProxy = NewLinkedInstance->GetProxyOnAnyThread<FAnimInstanceProxy>();
4014                     Вызывает InitializeAndCacheBonesForLinkedRoot(LayerNode, ThisProxy, NewLinkedInstance, LinkedProxy)
4018                 Вызывает MeshComp->GetLinkedAnimInstances().Add(NewLinkedInstance)
4021             Иначе
4023               Вызывает LayerNode->SetLinkedLayerInstance(this, nullptr)
4025               Если (!bInDeferSubGraphInitialization)
4027                 Объявляет — UAnimInstance* LinkedInstance = LayerNode->GetTargetInstance<UAnimInstance>();
4028                 Если (LayerNode->LinkedRoot && LinkedInstance)
4030                   Объявляет — FAnimInstanceProxy& ThisProxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
4031                   Объявляет — FAnimInstanceProxy& LinkedProxy = LinkedInstance->GetProxyOnAnyThread<FAnimInstanceProxy>();
4032                   Вызывает InitializeAndCacheBonesForLinkedRoot(LayerNode, ThisProxy, LinkedInstance, LinkedProxy)
4038         Иначе
4042           Объявляет — FAnimNode_LinkedAnimLayer* FirstLayerNode = LayerPair.Value[0];
4043           Объявляет — UClass* ClassToSet = ClassLayerNodesToSet.Key;
4046           Если (ClassToSet != nullptr && ClassToSet != GetClass())
4048             Объявляет — UAnimInstance* TargetInstance = FirstLayerNode->GetTargetInstance<UAnimInstance>();
4051             Если (TargetInstance == nullptr || ClassToSet != TargetInstance->GetClass())
4054               Объявляет — UAnimInstance* NewLinkedInstance = NewObject<UAnimInstance>(MeshComp, ClassToSet);
4055               Записывает в NewLinkedInstance->bCreatedByLinkedAnimGraph значение true
4056               Вызывает NewLinkedInstance->InitializeAnimation()
4058               Если (MeshComp->HasBegunPlay())
4060                 Вызывает NewLinkedInstance->NativeBeginPlay()
4061                 Вызывает NewLinkedInstance->BlueprintBeginPlay()
4065               Вызывает UnlinkLayerNodesInInstance(NewLinkedInstance, LayerPair.Value)
4067               Перебор — for(FAnimNode_LinkedAnimLayer* LayerNode : LayerPair.Value)
4069                 Вызывает LayerNode->SetLinkedLayerInstance(this, NewLinkedInstance)
4072                 Обновляет NewLinkedInstance->bPropagateNotifiesToLinkedInstances операцией |= с LayerNode->bPropagateNotifiesToLinkedInstances
4073                 Обновляет NewLinkedInstance->bReceiveNotifiesFromLinkedInstances операцией |= с LayerNode->bReceiveNotifiesFromLinkedInstances
4076               Если (!bInDeferSubGraphInitialization)
4078                 Объявляет — FAnimInstanceProxy& ThisProxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
4079                 Объявляет — FAnimInstanceProxy& LinkedProxy = NewLinkedInstance->GetProxyOnAnyThread<FAnimInstanceProxy>();
4082                 Перебор — for (FAnimNode_LinkedAnimLayer* LayerNode : LayerPair.Value)
4084                   Если (LayerNode->LinkedRoot)
4086                     Вызывает InitializeAndCacheBonesForLinkedRoot(LayerNode, ThisProxy, NewLinkedInstance, LinkedProxy)
4091               Вызывает MeshComp->GetLinkedAnimInstances().Add(NewLinkedInstance)
4094           Иначе
4097             Перебор — for (FAnimNode_LinkedAnimLayer* LayerNode : LayerPair.Value)
4099               Вызывает LayerNode->SetLinkedLayerInstance(this, nullptr)
4101               Если (!bInDeferSubGraphInitialization)
4103                 Объявляет — UAnimInstance* LinkedInstance = LayerNode->GetTargetInstance<UAnimInstance>();
4104                 Если (LayerNode->LinkedRoot && LinkedInstance)
4106                   Объявляет — FAnimInstanceProxy& ThisProxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
4107                   Объявляет — FAnimInstanceProxy& LinkedProxy = LinkedInstance->GetProxyOnAnyThread<FAnimInstanceProxy>();
4108                   Вызывает InitializeAndCacheBonesForLinkedRoot(LayerNode, ThisProxy, LinkedInstance, LinkedProxy)
4117   Ветка препроцессора — #if DO_CHECK && !UE_WITH_REMOTE_OBJECT_HANDLE
4125     Если (!GIsReinstancing && MeshComp->GetAnimInstance() && MeshComp->bRequiredBonesUpToDate)
4127       Объявляет — const int32 RootLOD = MeshComp->GetAnimInstance()->GetRequiredBones().GetCalculatedForLOD();
4128       Перебор — for(UAnimInstance* LinkedInstance : MeshComp->GetLinkedAnimInstances())
4130         Вызывает check(RootLOD == LinkedInstance->GetRequiredBones().GetCalculatedForLOD())
4133       Если (MeshComp->GetPostProcessInstance())
4135         Вызывает check(RootLOD == MeshComp->GetPostProcessInstance()->GetRequiredBones().GetCalculatedForLOD())
```

<a id="sym-1313680"></a>

## UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810902

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3845 · function

```
UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810902(UAnimInstance* InInstance)
```

Лямбда AST · строки 3845–3849

```
3844 Захват лямбды — []
3848 Вызывает InInstance->GetProxyOnAnyThread<FAnimInstanceProxy>().InitializeObjects(InInstance)
```

<a id="sym-1313681"></a>

## UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810a02

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3887 · function

```
UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810a02(UAnimInstance* InAnimInstance, TArrayView<FAnimNode_LinkedAnimLayer*> InLayerNodes)
```

Лямбда AST · строки 3887–3898

```
3886 Захват лямбды — []
3888 Объявляет — const IAnimClassInterface* const NewLinkedInstanceClass = IAnimClassInterface::GetFromClass(InAnimInstance->GetClass());
3889 Перебор — for (const FStructProperty* const LayerNodeProperty : NewLinkedInstanceClass->GetLinkedAnimLayerNodeProperties())
3891   Объявляет — FAnimNode_LinkedAnimLayer* const LinkedAnimLayerNode = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(InAnimInstance);
3892   Объявляет — const bool bExternalLink = InLayerNodes.ContainsByPredicate([LinkedAnimLayerNode](const FAnimNode_LinkedAnimLayer* Layer) { return Layer->Layer == LinkedAnimLayerNode->Layer; });
3893   Если (bExternalLink)
3895     Вызывает LinkedAnimLayerNode->DynamicUnlink(InAnimInstance)
```

<a id="sym-1313682"></a>

## UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810a02::__anon5aef07810b02

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3892 · function

```
UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810a02::__anon5aef07810b02(const FAnimNode_LinkedAnimLayer* Layer)
```

Лямбда AST · строки 3892–3892

```
3892 Захват лямбды — [LinkedAnimLayerNode]
3892 Возвращает Layer->Layer == LinkedAnimLayerNode->Layer
```

<a id="sym-1313683"></a>

## UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810c02

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 3901 · function

```
UAnimInstance::PerformLinkedLayerOverlayOperation::__anon5aef07810c02(FAnimNode_LinkedAnimLayer* InLayerNode, FAnimInstanceProxy& InThisProxy, UAnimInstance* InLinkedInstance, FAnimInstanceProxy& InLinkedProxy)
```

Лямбда AST · строки 3901–3911

```
3900 Захват лямбды — []
3902 Вызывает InLinkedProxy.InitializeObjects(InLinkedInstance)
3904 Если (InLinkedInstance->GetSkelMeshComponent()->GetSkeletalMeshAsset() != nullptr)
3906   Объявляет — FAnimationInitializeContext InitContext(&InThisProxy);
3907   Вызывает InLayerNode->InitializeSubGraph_AnyThread(InitContext)
3908   Объявляет — FAnimationCacheBonesContext CacheBonesContext(&InThisProxy);
3909   Вызывает InLayerNode->CacheBonesSubGraph_AnyThread(CacheBonesContext)
```

<a id="sym-1313684"></a>

## UAnimInstance::LinkAnimClassLayers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4142 · function

```
void UAnimInstance::LinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

AST · строки 4142–4162

```
4144 Объявляет — auto SelectResolvedClassIfValid = [](UClass* InResolvedClass, FAnimNode_LinkedAnimLayer* InLayerNode) { if(InResolvedClass != nullptr) { // If we have a valid resolved class, use that as an overlay return InResolvedClass; } else { // Otherwise use the default (which can be null) return InLayerNode->InstanceClass.Get(); } };
4158 Если (GetSkelMeshComponent()->IsRegistered())
4160   Вызывает PerformLinkedLayerOverlayOperation(InClass, SelectResolvedClassIfValid)
```

<a id="sym-1313685"></a>

## UAnimInstance::LinkAnimClassLayers::__anon5aef07810d02

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4145 · function

```
UAnimInstance::LinkAnimClassLayers::__anon5aef07810d02(UClass* InResolvedClass, FAnimNode_LinkedAnimLayer* InLayerNode)
```

Лямбда AST · строки 4145–4156

```
4144 Захват лямбды — []
4146 Если (InResolvedClass != nullptr)
4149   Возвращает InResolvedClass
4151 Иначе
4154   Возвращает InLayerNode->InstanceClass.Get()
```

<a id="sym-1313686"></a>

## UAnimInstance::UnlinkAnimClassLayers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4164 · function

```
void UAnimInstance::UnlinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

AST · строки 4164–4189

```
4166 Объявляет — auto ConditionallySelectDefaultClass = [](UClass* InResolvedClass, FAnimNode_LinkedAnimLayer* InLayerNode) -> UClass* { if (InLayerNode->GetTargetInstance<UAnimInstance>() == nullptr) { return nullptr; } if (InResolvedClass != nullptr && InLayerNode->GetTargetInstance<UAnimInstance>()->GetClass() == InResolvedClass) { // Reset to default if the classes match return InLayerNode->InstanceClass.Get(); } else { // No change return InLayerNode->GetTargetInstance<UAnimInstance>()->GetClass(); } };
4185 Если (GetSkelMeshComponent()->IsRegistered())
4187   Вызывает PerformLinkedLayerOverlayOperation(InClass, ConditionallySelectDefaultClass)
```

<a id="sym-1313687"></a>

## UAnimInstance::UnlinkAnimClassLayers::__anon5aef07810e02

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4167 · function

```
UClass * UAnimInstance::UnlinkAnimClassLayers::__anon5aef07810e02(UClass* InResolvedClass, FAnimNode_LinkedAnimLayer* InLayerNode)
```

Лямбда AST · строки 4167–4183

```
4166 Захват лямбды — []
4168 Если (InLayerNode->GetTargetInstance<UAnimInstance>() == nullptr)
4170   Возвращает nullptr
4173 Если (InResolvedClass != nullptr && InLayerNode->GetTargetInstance<UAnimInstance>()->GetClass() == InResolvedClass)
4176   Возвращает InLayerNode->InstanceClass.Get()
4178 Иначе
4181   Возвращает InLayerNode->GetTargetInstance<UAnimInstance>()->GetClass()
```

<a id="sym-1313688"></a>

## UAnimInstance::InitializeGroupedLayers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4192 · function

```
void UAnimInstance::InitializeGroupedLayers(bool bInDeferSubGraphInitialization)
```

AST · строки 4192–4212

```
4194 Объявляет — auto SelectResolvedClassIfValid = [](UClass* InResolvedClass, FAnimNode_LinkedAnimLayer* InLayerNode) { if(InResolvedClass != nullptr) { // If we have a valid resolved class, use that as an overlay return InResolvedClass; } else { // Otherwise use the default (which can be null) return InLayerNode->InstanceClass.Get(); } };
4208 Если (GetSkelMeshComponent()->IsRegistered())
4210   Вызывает PerformLinkedLayerOverlayOperation(nullptr, SelectResolvedClassIfValid, bInDeferSubGraphInitialization)
```

<a id="sym-1313689"></a>

## UAnimInstance::InitializeGroupedLayers::__anon5aef07810f02

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4195 · function

```
UAnimInstance::InitializeGroupedLayers::__anon5aef07810f02(UClass* InResolvedClass, FAnimNode_LinkedAnimLayer* InLayerNode)
```

Лямбда AST · строки 4195–4206

```
4194 Захват лямбды — []
4196 Если (InResolvedClass != nullptr)
4199   Возвращает InResolvedClass
4201 Иначе
4204   Возвращает InLayerNode->InstanceClass.Get()
```

<a id="sym-1313690"></a>

## UAnimInstance::AddExternalNotifyHandler

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4214 · function

```
void UAnimInstance::AddExternalNotifyHandler(UObject * ExternalHandlerObject,FName NotifyEventName)
```

AST · строки 4214–4221

```
4216 Если (ExternalHandlerObject)
4218   Вызывает check (ExternalHandlerObject->FindFunction(NotifyEventName))
4219   Вызывает ExternalNotifyHandlers.FindOrAdd(NotifyEventName).AddUFunction(ExternalHandlerObject, NotifyEventName)
```

<a id="sym-1313691"></a>

## UAnimInstance::RemoveExternalNotifyHandler

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4223 · function

```
void UAnimInstance::RemoveExternalNotifyHandler(UObject * ExternalHandlerObject,FName NotifyEventName)
```

AST · строки 4223–4229

```
4225 Если (FSimpleMulticastDelegate* ExistingDelegate = ExternalNotifyHandlers.Find(NotifyEventName))
4227   Вызывает ExistingDelegate->RemoveAll(ExternalHandlerObject)
```

<a id="sym-1313692"></a>

## UAnimInstance::FindSubsystem

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4231 · function

```
FAnimSubsystemInstance * UAnimInstance::FindSubsystem(UScriptStruct * InSubsystemType)
```

AST · строки 4231–4252

```
4233 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
4235   Объявляет — FAnimSubsystemInstance* Subsystem = nullptr;
4237   Вызывает AnimBlueprintClass->ForEachSubsystem(this, [&Subsystem, InSubsystemType](const FAnimSubsystemInstanceContext& InContext) { if(InContext.SubsystemInstanceStruct == InSubsystemType) { Subsystem = &InContext.SubsystemInstance; return EAnimSubsystemEnumeration::Stop; } return EAnimSubsystemEnumeration::Continue; })
4248   Возвращает Subsystem
4251 Возвращает nullptr
```

<a id="sym-1313693"></a>

## UAnimInstance::FindSubsystem::__anon5aef07811002

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4238 · function

```
UAnimInstance::FindSubsystem::__anon5aef07811002(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 4238–4246

```
4237 Захват лямбды — [&Subsystem, InSubsystemType]
4239 Если (InContext.SubsystemInstanceStruct == InSubsystemType)
4241   Записывает в Subsystem значение &InContext.SubsystemInstance
4242   Возвращает EAnimSubsystemEnumeration::Stop
4245 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1313694"></a>

## UAnimInstance::AnimDrawDebugOnScreenMessage

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4256 · function

```
void UAnimInstance::AnimDrawDebugOnScreenMessage(const FString & DebugMessage,const FColor & Color,const FVector2D & TextScale,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4256–4259

```
4258 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugOnScreenMessage(DebugMessage, Color, TextScale, DepthPriority)
```

<a id="sym-1313695"></a>

## UAnimInstance::AnimDrawDebugInWorldMessage

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4261 · function

```
void UAnimInstance::AnimDrawDebugInWorldMessage(const FString & DebugMessage,const FVector & TextLocation,const FColor & Color,float TextScale)
```

AST · строки 4261–4264

```
4263 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugInWorldMessage(DebugMessage, TextLocation, Color, TextScale)
```

<a id="sym-1313696"></a>

## UAnimInstance::AnimDrawDebugLine

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4266 · function

```
void UAnimInstance::AnimDrawDebugLine(const FVector & StartLoc,const FVector & EndLoc,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4266–4269

```
4268 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugLine(StartLoc, EndLoc, Color, bPersistentLines, LifeTime, Thickness, DepthPriority)
```

<a id="sym-1313697"></a>

## UAnimInstance::AnimDrawDebugDirectionalArrow

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4271 · function

```
void UAnimInstance::AnimDrawDebugDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4271–4274

```
4273 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugDirectionalArrow(LineStart, LineEnd, ArrowSize, Color, bPersistentLines, LifeTime, Thickness, DepthPriority)
```

<a id="sym-1313698"></a>

## UAnimInstance::AnimDrawDebugSphere

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4276 · function

```
void UAnimInstance::AnimDrawDebugSphere(const FVector & Center,float Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4276–4279

```
4278 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugSphere(Center, Radius, Segments, Color, bPersistentLines, LifeTime, Thickness, DepthPriority)
```

<a id="sym-1313699"></a>

## UAnimInstance::AnimDrawDebugCoordinateSystem

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4281 · function

```
void UAnimInstance::AnimDrawDebugCoordinateSystem(FVector const & AxisLoc,FRotator const & AxisRot,float Scale,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4281–4284

```
4283 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugCoordinateSystem(AxisLoc, AxisRot, Scale, bPersistentLines, LifeTime, Thickness, DepthPriority)
```

<a id="sym-1313700"></a>

## UAnimInstance::AnimDrawDebugPlane

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4286 · function

```
void UAnimInstance::AnimDrawDebugPlane(const FTransform & BaseTransform,float Radii,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4286–4289

```
4288 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugPlane(BaseTransform, Radii, Color, bPersistentLines, LifeTime, Thickness, DepthPriority)
```

<a id="sym-1313701"></a>

## UAnimInstance::AnimDrawDebugPoint

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4291 · function

```
void UAnimInstance::AnimDrawDebugPoint(const FVector & Loc,float Size,const FColor & Color,bool bPersistentLines,float LifeTime,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4291–4294

```
4293 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugPoint(Loc, Size, Color, bPersistentLines, LifeTime, DepthPriority)
```

<a id="sym-1313702"></a>

## UAnimInstance::AnimDrawDebugCircle

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4296 · function

```
void UAnimInstance::AnimDrawDebugCircle(const FVector & Center,float Radius,int32 Segments,const FColor & Color,const FVector & UpVector,bool bPersistentLines,float LifeTime,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 4296–4299

```
4298 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugCircle(Center, Radius, Segments, Color, UpVector, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1313703"></a>

## UAnimInstance::AnimDrawDebugCone

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4301 · function

```
void UAnimInstance::AnimDrawDebugCone(const FVector & Center,float Radius,const FVector & Direction,float AngleWidth,float AngleHeight,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 4301–4304

```
4303 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugCone(Center, Radius, Direction, AngleWidth, AngleHeight, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1313704"></a>

## UAnimInstance::AnimDrawDebugCapsule

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4306 · function

```
void UAnimInstance::AnimDrawDebugCapsule(const FVector & Center,float HalfHeight,float Radius,const FRotator & Rotation,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 4306–4309

```
4308 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().AnimDrawDebugCapsule(Center, HalfHeight, Radius, Rotation, Color, bPersistentLines, LifeTime, Thickness, DepthPriority)
```

<a id="sym-1313705"></a>

## UAnimInstance::GetLinkedAnimLayerInstanceByGroup

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4313 · function

```
UAnimInstance * UAnimInstance::GetLinkedAnimLayerInstanceByGroup(FName InGroup) const
```

AST · строки 4313–4352

```
4315 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
4317   Перебор — for(const FStructProperty* LayerNodeProperty : AnimBlueprintClass->GetLinkedAnimLayerNodeProperties())
4319     Объявляет — const FAnimNode_LinkedAnimLayer* Layer = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(this);
4321     Объявляет — TArray<UClass*, TInlineAllocator<4>> ClassesForGroups;
4322     Если (UAnimInstance* LayerInstance = Layer->GetTargetInstance<UAnimInstance>())
4324       Вызывает ClassesForGroups.Add(LayerInstance->GetClass())
4326     Если (UClass* InstanceClass = Layer->InstanceClass.Get())
4328       Вызывает ClassesForGroups.Add(InstanceClass)
4330     Если (UClass* InterfaceClass = Layer->Interface.Get())
4332       Вызывает ClassesForGroups.Add(InterfaceClass)
4335     Вызывает ClassesForGroups.Add(GetClass())
4337     Перебор — for(UClass* ClassForGroups : ClassesForGroups)
4339       Объявляет — IAnimClassInterface* AnimClassInterfaceForGroups = IAnimClassInterface::GetFromClass(ClassForGroups);
4340       Если (const FAnimBlueprintFunction* FoundFunction = IAnimClassInterface::FindAnimBlueprintFunction(AnimClassInterfaceForGroups, Layer->Layer))
4342         Если (InGroup == FoundFunction->Group)
4344           Возвращает Layer->GetTargetInstance<UAnimInstance>()
4351 Возвращает nullptr
```

<a id="sym-1313706"></a>

## UAnimInstance::GetLinkedAnimLayerInstancesByGroup

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4354 · function

```
void UAnimInstance::GetLinkedAnimLayerInstancesByGroup(FName InGroup,TArray<UAnimInstance * > & OutLinkedInstances) const
```

AST · строки 4354–4392

```
4356 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
4358   Перебор — for (const FStructProperty* LayerNodeProperty : AnimBlueprintClass->GetLinkedAnimLayerNodeProperties())
4360     Объявляет — const FAnimNode_LinkedAnimLayer* Layer = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(this);
4362     Объявляет — TArray<UClass*, TInlineAllocator<4>> ClassesForGroups;
4363     Если (UAnimInstance* LayerInstance = Layer->GetTargetInstance<UAnimInstance>())
4365       Вызывает ClassesForGroups.Add(LayerInstance->GetClass())
4367     Если (UClass* InstanceClass = Layer->InstanceClass.Get())
4369       Вызывает ClassesForGroups.Add(InstanceClass)
4371     Если (UClass* InterfaceClass = Layer->Interface.Get())
4373       Вызывает ClassesForGroups.Add(InterfaceClass)
4376     Вызывает ClassesForGroups.Add(GetClass())
4378     Перебор — for (UClass* ClassForGroups : ClassesForGroups)
4380       Объявляет — IAnimClassInterface* AnimClassInterfaceForGroups = IAnimClassInterface::GetFromClass(ClassForGroups);
4381       Если (const FAnimBlueprintFunction* FoundFunction = IAnimClassInterface::FindAnimBlueprintFunction(AnimClassInterfaceForGroups, Layer->Layer))
4383         Объявляет — UAnimInstance* TargetInstance = Layer->GetTargetInstance<UAnimInstance>();
4384         Если (InGroup == FoundFunction->Group && !OutLinkedInstances.Contains(TargetInstance))
4386           Вызывает OutLinkedInstances.Add(TargetInstance)
```

<a id="sym-1313707"></a>

## UAnimInstance::GetLinkedAnimLayerInstanceByGroupAndClass

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4394 · function

```
UAnimInstance * UAnimInstance::GetLinkedAnimLayerInstanceByGroupAndClass(FName InGroup,TSubclassOf<UAnimInstance> InClass) const
```

AST · строки 4394–4427

```
4396 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
4398   Перебор — for (const FStructProperty* LayerNodeProperty : AnimBlueprintClass->GetLinkedAnimLayerNodeProperties())
4400     Объявляет — const FAnimNode_LinkedAnimLayer* Layer = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(this);
4401     Объявляет — UAnimInstance* TargetInstance = Layer->GetTargetInstance<UAnimInstance>();
4402     Если (TargetInstance && TargetInstance->GetClass() == InClass.Get())
4404       Объявляет — UClass* ClassForGroups;
4405       Если (UClass* InterfaceClass = Layer->Interface.Get())
4407         Записывает в ClassForGroups значение InterfaceClass
4409       Иначе
4411         Записывает в ClassForGroups значение GetClass()
4414       Объявляет — IAnimClassInterface* AnimClassInterfaceForGroups = IAnimClassInterface::GetFromClass(ClassForGroups);
4415       Если (const FAnimBlueprintFunction* FoundFunction = IAnimClassInterface::FindAnimBlueprintFunction(AnimClassInterfaceForGroups, Layer->Layer))
4417         Если (InGroup == FoundFunction->Group)
4419           Возвращает TargetInstance
4426 Возвращает nullptr
```

<a id="sym-1313708"></a>

## UAnimInstance::GetLinkedAnimLayerInstanceByClass

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4429 · function

```
UAnimInstance * UAnimInstance::GetLinkedAnimLayerInstanceByClass(TSubclassOf<UAnimInstance> InClass,bool bCheckForChildClass) const
```

AST · строки 4429–4449

```
4431 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
4433   Перебор — for(const FStructProperty* LayerNodeProperty : AnimBlueprintClass->GetLinkedAnimLayerNodeProperties())
4435     Объявляет — const FAnimNode_LinkedAnimLayer* Layer = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(this);
4436     Объявляет — UAnimInstance* TargetInstance = Layer->GetTargetInstance<UAnimInstance>();
4438     Если (TargetInstance && TargetInstance->GetClass())
4440       Если ((bCheckForChildClass && TargetInstance->GetClass()->IsChildOf(InClass)) || (!bCheckForChildClass && TargetInstance->GetClass() == InClass.Get()))
4442         Возвращает TargetInstance
4448 Возвращает nullptr
```

<a id="sym-1313709"></a>

## UAnimInstance::GetActiveInstanceForMontage

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4451 · function

```
FAnimMontageInstance * UAnimInstance::GetActiveInstanceForMontage(const UAnimMontage * Montage) const
```

AST · строки 4451–4455

```
4453 Объявляет — FAnimMontageInstance* const* FoundInstancePtr = ActiveMontagesMap.Find(Montage);
4454 Возвращает FoundInstancePtr ? *FoundInstancePtr : nullptr
```

<a id="sym-1313710"></a>

## UAnimInstance::GetInstanceForMontage

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4457 · function

```
FAnimMontageInstance * UAnimInstance::GetInstanceForMontage(const UAnimMontage * Montage) const
```

AST · строки 4457–4468

```
4459 Перебор — for (FAnimMontageInstance* MontageInstance : MontageInstances)
4461   Если (MontageInstance && MontageInstance->Montage == Montage)
4463     Возвращает MontageInstance
4467 Возвращает nullptr
```

<a id="sym-1313711"></a>

## UAnimInstance::GetMontageInstanceForID

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4470 · function

```
FAnimMontageInstance * UAnimInstance::GetMontageInstanceForID(int32 MontageInstanceID)
```

AST · строки 4470–4481

```
4472 Перебор — for (FAnimMontageInstance* MontageInstance : MontageInstances)
4474   Если (MontageInstance && MontageInstance->GetInstanceID() == MontageInstanceID)
4476     Возвращает MontageInstance
4480 Возвращает nullptr
```

<a id="sym-1313712"></a>

## UAnimInstance::GetRootMotionMontageInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4483 · function

```
FAnimMontageInstance * UAnimInstance::GetRootMotionMontageInstance() const
```

AST · строки 4483–4486

```
4485 Возвращает RootMotionMontageInstance
```

<a id="sym-1313713"></a>

## UAnimInstance::ConsumeExtractedRootMotion

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4488 · function

```
FRootMotionMovementParams UAnimInstance::ConsumeExtractedRootMotion(float Alpha)
```

AST · строки 4488–4504

```
4490 Если (Alpha < ZERO_ANIMWEIGHT_THRESH)
4492   Возвращает FRootMotionMovementParams()
4494 Иначе
4494   Если (Alpha > (1.f - ZERO_ANIMWEIGHT_THRESH))
4496     Объявляет — FRootMotionMovementParams RootMotion = ExtractedRootMotion;
4497     Вызывает ExtractedRootMotion.Clear()
4498     Возвращает RootMotion
4500   Иначе
4502     Возвращает ExtractedRootMotion.ConsumeRootMotion(Alpha)
```

<a id="sym-1313714"></a>

## UAnimInstance::SetMorphTarget

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4506 · function

```
void UAnimInstance::SetMorphTarget(FName MorphTargetName,float Value)
```

AST · строки 4506–4513

```
4508 Объявляет — USkeletalMeshComponent* Component = GetOwningComponent();
4509 Если (Component)
4511   Вызывает Component->SetMorphTarget(MorphTargetName, Value)
```

<a id="sym-1313715"></a>

## UAnimInstance::ClearMorphTargets

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4515 · function

```
void UAnimInstance::ClearMorphTargets()
```

AST · строки 4515–4522

```
4517 Объявляет — USkeletalMeshComponent* Component = GetOwningComponent();
4518 Если (Component)
4520   Вызывает Component->ClearMorphTargets()
```

<a id="sym-1313716"></a>

## UAnimInstance::CalculateDirection

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4524 · function

```
float UAnimInstance::CalculateDirection(const FVector & Velocity,const FRotator & BaseRotation) const
```

AST · строки 4524–4549

```
4526 Если (!Velocity.IsNearlyZero())
4528   Объявляет — FMatrix RotMatrix = FRotationMatrix(BaseRotation);
4529   Объявляет — FVector ForwardVector = RotMatrix.GetScaledAxis(EAxis::X);
4530   Объявляет — FVector RightVector = RotMatrix.GetScaledAxis(EAxis::Y);
4531   Объявляет — FVector NormalizedVel = Velocity.GetSafeNormal2D();
4534   Объявляет — float ForwardCosAngle = FVector::DotProduct(ForwardVector, NormalizedVel);
4536   Объявляет — float ForwardDeltaDegree = FMath::RadiansToDegrees(FMath::Acos(ForwardCosAngle));
4539   Объявляет — float RightCosAngle = FVector::DotProduct(RightVector, NormalizedVel);
4540   Если (RightCosAngle < 0)
4542     Обновляет ForwardDeltaDegree операцией *= с -1
4545   Возвращает ForwardDeltaDegree
4548 Возвращает 0.f
```

<a id="sym-1313717"></a>

## UAnimInstance::AddReferencedObjects

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4551 · function

```
void UAnimInstance::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 4551–4592

```
4553 Объявляет — UAnimInstance* This = CastChecked<UAnimInstance>(InThis);
4557 Цикл — for (int32 I=0; I<This->MontageInstances.Num(); ++I)
4559   Если ( This->MontageInstances[I] )
4561     Вызывает This->MontageInstances[I]->AddReferencedObjects(Collector)
4566 Цикл — for (int32 I = 0; I < This->QueuedMontageBlendingOutEvents.Num(); ++I)
4568   Вызывает Collector.AddReferencedObject(This->QueuedMontageBlendingOutEvents[I].Montage)
4571 Цикл — for (int32 I = 0; I < This->QueuedMontageBlendedInEvents.Num(); ++I)
4573   Вызывает Collector.AddReferencedObject(This->QueuedMontageBlendedInEvents[I].Montage)
4576 Цикл — for (int32 I = 0; I < This->QueuedMontageEndedEvents.Num(); ++I)
4578   Вызывает Collector.AddReferencedObject(This->QueuedMontageEndedEvents[I].Montage)
4581 Цикл — for (int32 I = 0; I < This->QueuedMontageSectionChangedEvents.Num(); ++I)
4583   Вызывает Collector.AddReferencedObject(This->QueuedMontageSectionChangedEvents[I].Montage)
4586 Если (This->AnimInstanceProxy)
4588   Вызывает This->AnimInstanceProxy->AddReferencedObjects(This, Collector)
4591 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1313718"></a>

## UAnimInstance::LockAIResources

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4594 · function

```
void UAnimInstance::LockAIResources(bool bLockMovement,bool LockAILogic)
```

AST · строки 4594–4597

```
4596 Вызывает UE_LOGF(LogAnimation, Error, "%ls: LockAIResources is no longer supported. Please use LockAIResourcesWithAnimation instead.", *GetName())
```

<a id="sym-1313719"></a>

## UAnimInstance::UnlockAIResources

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4599 · function

```
void UAnimInstance::UnlockAIResources(bool bUnlockMovement,bool UnlockAILogic)
```

AST · строки 4599–4602

```
4601 Вызывает UE_LOGF(LogAnimation, Error, "%ls: UnlockAIResources is no longer supported. Please use UnlockAIResourcesWithAnimation instead.", *GetName())
```

<a id="sym-1313720"></a>

## UAnimInstance::ResetSync

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4604 · function

```
void UAnimInstance::ResetSync()
```

AST · строки 4604–4607

```
4606 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().ResetSync()
```

<a id="sym-1313721"></a>

## UAnimInstance::GetTimeToClosestMarker

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4609 · function

```
bool UAnimInstance::GetTimeToClosestMarker(FName SyncGroup,FName MarkerName,float & OutMarkerTime) const
```

AST · строки 4609–4612

```
4611 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetTimeToClosestMarker(SyncGroup, MarkerName, OutMarkerTime)
```

<a id="sym-1313722"></a>

## UAnimInstance::HasMarkerBeenHitThisFrame

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4614 · function

```
bool UAnimInstance::HasMarkerBeenHitThisFrame(FName SyncGroup,FName MarkerName) const
```

AST · строки 4614–4617

```
4616 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().HasMarkerBeenHitThisFrame(SyncGroup, MarkerName)
```

<a id="sym-1313723"></a>

## UAnimInstance::IsSyncGroupBetweenMarkers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4619 · function

```
bool UAnimInstance::IsSyncGroupBetweenMarkers(FName InSyncGroupName,FName PreviousMarker,FName NextMarker,bool bRespectMarkerOrder) const
```

AST · строки 4619–4622

```
4621 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().IsSyncGroupBetweenMarkers(InSyncGroupName, PreviousMarker, NextMarker, bRespectMarkerOrder)
```

<a id="sym-1313724"></a>

## UAnimInstance::GetSyncGroupPosition

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4624 · function

```
FMarkerSyncAnimPosition UAnimInstance::GetSyncGroupPosition(FName InSyncGroupName) const
```

AST · строки 4624–4627

```
4626 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetSyncGroupPosition(InSyncGroupName)
```

<a id="sym-1313725"></a>

## UAnimInstance::UpdateMontageEvaluationData

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4629 · function

```
void UAnimInstance::UpdateMontageEvaluationData()
```

AST · строки 4629–4676

```
4631 Если (IsUsingMainInstanceMontageEvaluationData())
4633   Объявляет — const USkeletalMeshComponent* Comp = GetOwningComponent();
4634   Если (Comp && Comp->GetAnimInstance() != this)
4638     Завершает вызов без значения
4642 Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
4644 Вызывает Proxy.GetMontageEvaluationData().Reset(MontageInstances.Num())
4645 Вызывает UE_LOGF(LogAnimMontage, Verbose, "UpdateMontageEvaluationData Starting: Owner: %ls", *GetNameSafe(GetOwningActor()))
4647 Перебор — for (FAnimMontageInstance* MontageInstance : MontageInstances)
4651   Если (MontageInstance->Montage && MontageInstance->GetWeight() > ZERO_ANIMWEIGHT_THRESH)
4653     Вызывает UE_LOGF(LogAnimMontage, Verbose, "UpdateMontageEvaluationData : AnimMontage: %ls,  (DesiredWeight:%0.2f, Weight:%0.2f)", *MontageInstance->Montage->GetName(), MontageInstance->GetDesiredWeight(), MontageInstance->GetWeight())
4656     Вызывает Proxy.GetMontageEvaluationData().Add( FMontageEvaluationState ( MontageInstance->Montage, MontageInstance->GetPosition(), MontageInstance->DeltaTimeRecord, MontageInstance->bPlaying, MontageInstance->IsActive(), MontageInstance->GetBlend(), MontageInstance->GetActiveBlendProfile(), MontageInstance->GetBlendStartAlpha() ))
4671 Записывает в Proxy.GetSlotGroupInertializationRequestDataMap() значение SlotGroupInertializationRequestDataMap
4675 Вызывает SlotGroupInertializationRequestDataMap.Reset()
```

<a id="sym-1313726"></a>

## UAnimInstance::GetInstanceAssetPlayerLength

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4678 · function

```
float UAnimInstance::GetInstanceAssetPlayerLength(int32 AssetPlayerIndex)
```

AST · строки 4678–4681

```
4680 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceAssetPlayerLength(AssetPlayerIndex)
```

<a id="sym-1313727"></a>

## UAnimInstance::GetInstanceAssetPlayerTime

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4683 · function

```
float UAnimInstance::GetInstanceAssetPlayerTime(int32 AssetPlayerIndex)
```

AST · строки 4683–4686

```
4685 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceAssetPlayerTime(AssetPlayerIndex)
```

<a id="sym-1313728"></a>

## UAnimInstance::GetInstanceAssetPlayerTimeFraction

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4688 · function

```
float UAnimInstance::GetInstanceAssetPlayerTimeFraction(int32 AssetPlayerIndex)
```

AST · строки 4688–4691

```
4690 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceAssetPlayerTimeFraction(AssetPlayerIndex)
```

<a id="sym-1313729"></a>

## UAnimInstance::GetInstanceAssetPlayerTimeFromEndFraction

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4693 · function

```
float UAnimInstance::GetInstanceAssetPlayerTimeFromEndFraction(int32 AssetPlayerIndex)
```

AST · строки 4693–4696

```
4695 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceAssetPlayerTimeFromEndFraction(AssetPlayerIndex)
```

<a id="sym-1313730"></a>

## UAnimInstance::GetInstanceAssetPlayerTimeFromEnd

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4698 · function

```
float UAnimInstance::GetInstanceAssetPlayerTimeFromEnd(int32 AssetPlayerIndex)
```

AST · строки 4698–4701

```
4700 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceAssetPlayerTimeFromEnd(AssetPlayerIndex)
```

<a id="sym-1313731"></a>

## UAnimInstance::GetInstanceMachineWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4703 · function

```
float UAnimInstance::GetInstanceMachineWeight(int32 MachineIndex)
```

AST · строки 4703–4706

```
4705 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceMachineWeight(MachineIndex)
```

<a id="sym-1313732"></a>

## UAnimInstance::GetInstanceStateWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4708 · function

```
float UAnimInstance::GetInstanceStateWeight(int32 MachineIndex,int32 StateIndex)
```

AST · строки 4708–4711

```
4710 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceStateWeight(MachineIndex, StateIndex)
```

<a id="sym-1313733"></a>

## UAnimInstance::GetInstanceCurrentStateElapsedTime

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4713 · function

```
float UAnimInstance::GetInstanceCurrentStateElapsedTime(int32 MachineIndex)
```

AST · строки 4713–4716

```
4715 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceCurrentStateElapsedTime(MachineIndex)
```

<a id="sym-1313734"></a>

## UAnimInstance::GetInstanceTransitionCrossfadeDuration

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4718 · function

```
float UAnimInstance::GetInstanceTransitionCrossfadeDuration(int32 MachineIndex,int32 TransitionIndex)
```

AST · строки 4718–4721

```
4720 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceTransitionCrossfadeDuration(MachineIndex, TransitionIndex)
```

<a id="sym-1313735"></a>

## UAnimInstance::GetInstanceTransitionTimeElapsed

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4723 · function

```
float UAnimInstance::GetInstanceTransitionTimeElapsed(int32 MachineIndex,int32 TransitionIndex)
```

AST · строки 4723–4726

```
4725 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceTransitionTimeElapsed(MachineIndex, TransitionIndex)
```

<a id="sym-1313736"></a>

## UAnimInstance::GetInstanceTransitionTimeElapsedFraction

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4728 · function

```
float UAnimInstance::GetInstanceTransitionTimeElapsedFraction(int32 MachineIndex,int32 TransitionIndex)
```

AST · строки 4728–4731

```
4730 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceTransitionTimeElapsedFraction(MachineIndex, TransitionIndex)
```

<a id="sym-1313737"></a>

## UAnimInstance::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4733 · function

```
float UAnimInstance::GetRelevantAnimTimeRemaining(int32 MachineIndex,int32 StateIndex)
```

AST · строки 4733–4736

```
4735 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetRelevantAnimTimeRemaining(MachineIndex, StateIndex)
```

<a id="sym-1313738"></a>

## UAnimInstance::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4738 · function

```
float UAnimInstance::GetRelevantAnimTimeRemainingFraction(int32 MachineIndex,int32 StateIndex)
```

AST · строки 4738–4741

```
4740 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetRelevantAnimTimeRemainingFraction(MachineIndex, StateIndex)
```

<a id="sym-1313739"></a>

## UAnimInstance::GetRelevantAnimLength

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4743 · function

```
float UAnimInstance::GetRelevantAnimLength(int32 MachineIndex,int32 StateIndex)
```

AST · строки 4743–4746

```
4745 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetRelevantAnimLength(MachineIndex, StateIndex)
```

<a id="sym-1313740"></a>

## UAnimInstance::GetRelevantAnimTime

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4748 · function

```
float UAnimInstance::GetRelevantAnimTime(int32 MachineIndex,int32 StateIndex)
```

AST · строки 4748–4751

```
4750 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetRelevantAnimTime(MachineIndex, StateIndex)
```

<a id="sym-1313741"></a>

## UAnimInstance::GetRelevantAnimTimeFraction

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4753 · function

```
float UAnimInstance::GetRelevantAnimTimeFraction(int32 MachineIndex,int32 StateIndex)
```

AST · строки 4753–4756

```
4755 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetRelevantAnimTimeFraction(MachineIndex, StateIndex)
```

<a id="sym-1313742"></a>

## UAnimInstance::CheckOnInstanceAndMainInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4758 · function

```
bool UAnimInstance::CheckOnInstanceAndMainInstance(TFunctionRef<bool (FAnimInstanceProxy *)> ProxyLambdaFunc)
```

AST · строки 4758–4772

```
4760 Объявляет — FAnimInstanceProxy& InstanceProxy = GetProxyOnAnyThread<FAnimInstanceProxy>();
4761 Если (ProxyLambdaFunc(&InstanceProxy))
4763   Возвращает true
4766 Объявляет — FAnimInstanceProxy* MainInstanceProxy = InstanceProxy.GetMainInstanceProxy();
4767 Если (MainInstanceProxy && MainInstanceProxy != &InstanceProxy)
4769   Возвращает ProxyLambdaFunc(MainInstanceProxy)
4771 Возвращает false
```

<a id="sym-1313743"></a>

## UAnimInstance::GetLastMontageFlushFrame

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4774 · function

```
uint32 UAnimInstance::GetLastMontageFlushFrame() const
```

AST · строки 4774–4777

```
4776 Возвращает LastMontageFlushFrame
```

<a id="sym-1313744"></a>

## UAnimInstance::WasAnimNotifyStateActiveInAnyState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4779 · function

```
bool UAnimInstance::WasAnimNotifyStateActiveInAnyState(TSubclassOf<UAnimNotifyState> AnimNotifyStateType)
```

AST · строки 4779–4786

```
4781 Возвращает CheckOnInstanceAndMainInstance([&AnimNotifyStateType](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyStateActiveInAnyState(AnimNotifyStateType); } )
```

<a id="sym-1313745"></a>

## UAnimInstance::WasAnimNotifyStateActiveInAnyState::__anon5aef07811102

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4782 · function

```
UAnimInstance::WasAnimNotifyStateActiveInAnyState::__anon5aef07811102(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4782–4784

```
4781 Захват лямбды — [&AnimNotifyStateType]
4783 Возвращает Proxy->WasAnimNotifyStateActiveInAnyState(AnimNotifyStateType)
```

<a id="sym-1313746"></a>

## UAnimInstance::WasAnimNotifyStateActiveInStateMachine

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4788 · function

```
bool UAnimInstance::WasAnimNotifyStateActiveInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType)
```

AST · строки 4788–4795

```
4790 Возвращает CheckOnInstanceAndMainInstance([&MachineIndex, &AnimNotifyStateType](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyStateActiveInStateMachine(MachineIndex, AnimNotifyStateType); } )
```

<a id="sym-1313747"></a>

## UAnimInstance::WasAnimNotifyStateActiveInStateMachine::__anon5aef07811202

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4791 · function

```
UAnimInstance::WasAnimNotifyStateActiveInStateMachine::__anon5aef07811202(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4791–4793

```
4790 Захват лямбды — [&MachineIndex, &AnimNotifyStateType]
4792 Возвращает Proxy->WasAnimNotifyStateActiveInStateMachine(MachineIndex, AnimNotifyStateType)
```

<a id="sym-1313748"></a>

## UAnimInstance::WasAnimNotifyStateActiveInSourceState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4797 · function

```
bool UAnimInstance::WasAnimNotifyStateActiveInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType)
```

AST · строки 4797–4804

```
4799 Возвращает CheckOnInstanceAndMainInstance([&MachineIndex, &StateIndex, &AnimNotifyStateType](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyStateActiveInSourceState(MachineIndex, StateIndex, AnimNotifyStateType); } )
```

<a id="sym-1313749"></a>

## UAnimInstance::WasAnimNotifyStateActiveInSourceState::__anon5aef07811302

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4800 · function

```
UAnimInstance::WasAnimNotifyStateActiveInSourceState::__anon5aef07811302(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4800–4802

```
4799 Захват лямбды — [&MachineIndex, &StateIndex, &AnimNotifyStateType]
4801 Возвращает Proxy->WasAnimNotifyStateActiveInSourceState(MachineIndex, StateIndex, AnimNotifyStateType)
```

<a id="sym-1313750"></a>

## UAnimInstance::WasAnimNotifyTriggeredInSourceState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4806 · function

```
bool UAnimInstance::WasAnimNotifyTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotify> AnimNotifyType)
```

AST · строки 4806–4813

```
4808 Возвращает CheckOnInstanceAndMainInstance([&MachineIndex, &StateIndex, &AnimNotifyType](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyTriggeredInSourceState(MachineIndex, StateIndex, AnimNotifyType); } )
```

<a id="sym-1313751"></a>

## UAnimInstance::WasAnimNotifyTriggeredInSourceState::__anon5aef07811402

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4809 · function

```
UAnimInstance::WasAnimNotifyTriggeredInSourceState::__anon5aef07811402(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4809–4811

```
4808 Захват лямбды — [&MachineIndex, &StateIndex, &AnimNotifyType]
4810 Возвращает Proxy->WasAnimNotifyTriggeredInSourceState(MachineIndex, StateIndex, AnimNotifyType)
```

<a id="sym-1313752"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInSourceState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4815 · function

```
bool UAnimInstance::WasAnimNotifyNameTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,FName NotifyName)
```

AST · строки 4815–4822

```
4817 Возвращает CheckOnInstanceAndMainInstance([&MachineIndex, &StateIndex, &NotifyName](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyNameTriggeredInSourceState(MachineIndex, StateIndex, NotifyName); } )
```

<a id="sym-1313753"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInSourceState::__anon5aef07811502

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4818 · function

```
UAnimInstance::WasAnimNotifyNameTriggeredInSourceState::__anon5aef07811502(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4818–4820

```
4817 Захват лямбды — [&MachineIndex, &StateIndex, &NotifyName]
4819 Возвращает Proxy->WasAnimNotifyNameTriggeredInSourceState(MachineIndex, StateIndex, NotifyName)
```

<a id="sym-1313754"></a>

## UAnimInstance::WasAnimNotifyTriggeredInStateMachine

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4824 · function

```
bool UAnimInstance::WasAnimNotifyTriggeredInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotify> AnimNotifyType)
```

AST · строки 4824–4831

```
4826 Возвращает CheckOnInstanceAndMainInstance([&MachineIndex, &AnimNotifyType](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyTriggeredInStateMachine(MachineIndex, AnimNotifyType); } )
```

<a id="sym-1313755"></a>

## UAnimInstance::WasAnimNotifyTriggeredInStateMachine::__anon5aef07811602

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4827 · function

```
UAnimInstance::WasAnimNotifyTriggeredInStateMachine::__anon5aef07811602(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4827–4829

```
4826 Захват лямбды — [&MachineIndex, &AnimNotifyType]
4828 Возвращает Proxy->WasAnimNotifyTriggeredInStateMachine(MachineIndex, AnimNotifyType)
```

<a id="sym-1313756"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInStateMachine

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4833 · function

```
bool UAnimInstance::WasAnimNotifyNameTriggeredInStateMachine(int32 MachineIndex,FName NotifyName)
```

AST · строки 4833–4840

```
4835 Возвращает CheckOnInstanceAndMainInstance([&MachineIndex, &NotifyName](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyNameTriggeredInStateMachine(MachineIndex, NotifyName); } )
```

<a id="sym-1313757"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInStateMachine::__anon5aef07811702

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4836 · function

```
UAnimInstance::WasAnimNotifyNameTriggeredInStateMachine::__anon5aef07811702(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4836–4838

```
4835 Захват лямбды — [&MachineIndex, &NotifyName]
4837 Возвращает Proxy->WasAnimNotifyNameTriggeredInStateMachine(MachineIndex, NotifyName)
```

<a id="sym-1313758"></a>

## UAnimInstance::WasAnimNotifyTriggeredInAnyState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4842 · function

```
bool UAnimInstance::WasAnimNotifyTriggeredInAnyState(TSubclassOf<UAnimNotify> AnimNotifyType)
```

AST · строки 4842–4849

```
4844 Возвращает CheckOnInstanceAndMainInstance([&AnimNotifyType](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyTriggeredInAnyState(AnimNotifyType); } )
```

<a id="sym-1313759"></a>

## UAnimInstance::WasAnimNotifyTriggeredInAnyState::__anon5aef07811802

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4845 · function

```
UAnimInstance::WasAnimNotifyTriggeredInAnyState::__anon5aef07811802(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4845–4847

```
4844 Захват лямбды — [&AnimNotifyType]
4846 Возвращает Proxy->WasAnimNotifyTriggeredInAnyState(AnimNotifyType)
```

<a id="sym-1313760"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInAnyState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4851 · function

```
bool UAnimInstance::WasAnimNotifyNameTriggeredInAnyState(FName NotifyName)
```

AST · строки 4851–4858

```
4853 Возвращает CheckOnInstanceAndMainInstance([&NotifyName](FAnimInstanceProxy* Proxy) { return Proxy->WasAnimNotifyNameTriggeredInAnyState(NotifyName); } )
```

<a id="sym-1313761"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInAnyState::__anon5aef07811902

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4854 · function

```
UAnimInstance::WasAnimNotifyNameTriggeredInAnyState::__anon5aef07811902(FAnimInstanceProxy* Proxy)
```

Лямбда AST · строки 4854–4856

```
4853 Захват лямбды — [&NotifyName]
4855 Возвращает Proxy->WasAnimNotifyNameTriggeredInAnyState(NotifyName)
```

<a id="sym-1313762"></a>

## UAnimInstance::GetStateMachineInstance

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4860 · function

```
const FAnimNode_StateMachine * UAnimInstance::GetStateMachineInstance(int32 MachineIndex) const
```

AST · строки 4860–4863

```
4862 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetStateMachineInstance(MachineIndex)
```

<a id="sym-1313763"></a>

## UAnimInstance::GetStateMachineInstanceFromName

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4865 · function

```
const FAnimNode_StateMachine * UAnimInstance::GetStateMachineInstanceFromName(FName MachineName) const
```

AST · строки 4865–4868

```
4867 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetStateMachineInstanceFromName(MachineName)
```

<a id="sym-1313764"></a>

## UAnimInstance::GetStateMachineInstanceDesc

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4870 · function

```
const FBakedAnimationStateMachine * UAnimInstance::GetStateMachineInstanceDesc(FName MachineName) const
```

AST · строки 4870–4873

```
4872 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetStateMachineInstanceDesc(MachineName)
```

<a id="sym-1313765"></a>

## UAnimInstance::GetRelevantAssetPlayerInterfaceFromState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4875 · function

```
const FAnimNode_AssetPlayerRelevancyBase * UAnimInstance::GetRelevantAssetPlayerInterfaceFromState(int32 MachineIndex,int32 StateIndex) const
```

AST · строки 4875–4878

```
4877 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetRelevantAssetPlayerInterfaceFromState(MachineIndex, StateIndex)
```

<a id="sym-1313766"></a>

## UAnimInstance::GetBlendProfileByName

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4880 · function

```
const UBlendProfile * UAnimInstance::GetBlendProfileByName(FName InBlendProfileName) const
```

AST · строки 4880–4888

```
4882 Если (CurrentSkeleton)
4884   Возвращает CurrentSkeleton->GetBlendProfile(InBlendProfileName)
4887 Возвращает nullptr
```

<a id="sym-1313767"></a>

## UAnimInstance::GetStateMachineIndex

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4890 · function

```
int32 UAnimInstance::GetStateMachineIndex(FName MachineName) const
```

AST · строки 4890–4893

```
4892 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetStateMachineIndex(MachineName)
```

<a id="sym-1313768"></a>

## UAnimInstance::GetStateMachineIndexAndDescription

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4895 · function

```
void UAnimInstance::GetStateMachineIndexAndDescription(FName InMachineName,int32 & OutMachineIndex,const FBakedAnimationStateMachine ** OutMachineDescription)
```

AST · строки 4895–4898

```
4897 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetStateMachineIndexAndDescription(InMachineName, OutMachineIndex, OutMachineDescription)
```

<a id="sym-1313769"></a>

## UAnimInstance::GetMachineDescription

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4900 · function

```
const FBakedAnimationStateMachine * UAnimInstance::GetMachineDescription(IAnimClassInterface * AnimBlueprintClass,FAnimNode_StateMachine * MachineInstance)
```

AST · строки 4900–4903

```
4902 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().GetMachineDescription(AnimBlueprintClass, MachineInstance)
```

<a id="sym-1313770"></a>

## UAnimInstance::GetInstanceAssetPlayerIndex

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4905 · function

```
int32 UAnimInstance::GetInstanceAssetPlayerIndex(FName MachineName,FName StateName,FName AssetName) const
```

AST · строки 4905–4908

```
4907 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().GetInstanceAssetPlayerIndex(MachineName, StateName, AssetName)
```

<a id="sym-1313771"></a>

## UAnimInstance::GetInstanceAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4910 · function

```
TArray<const FAnimNode_AssetPlayerBase * > UAnimInstance::GetInstanceAssetPlayers(const FName & GraphName) const
```

AST · строки 4910–4913

```
4912 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceAssetPlayers(GraphName)
```

<a id="sym-1313772"></a>

## UAnimInstance::GetMutableInstanceAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4915 · function

```
TArray<FAnimNode_AssetPlayerBase * > UAnimInstance::GetMutableInstanceAssetPlayers(const FName & GraphName)
```

AST · строки 4915–4918

```
4917 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetMutableInstanceAssetPlayers(GraphName)
```

<a id="sym-1313773"></a>

## UAnimInstance::GetInstanceRelevantAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4920 · function

```
TArray<const FAnimNode_AssetPlayerRelevancyBase * > UAnimInstance::GetInstanceRelevantAssetPlayers(const FName & GraphName) const
```

AST · строки 4920–4923

```
4922 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetInstanceRelevantAssetPlayers(GraphName)
```

<a id="sym-1313774"></a>

## UAnimInstance::GetMutableInstanceRelevantAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4925 · function

```
TArray<FAnimNode_AssetPlayerRelevancyBase * > UAnimInstance::GetMutableInstanceRelevantAssetPlayers(const FName & GraphName)
```

AST · строки 4925–4928

```
4927 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetMutableInstanceRelevantAssetPlayers(GraphName)
```

<a id="sym-1313775"></a>

## UAnimInstance::GetSyncGroupIndexFromName

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4930 · function

```
int32 UAnimInstance::GetSyncGroupIndexFromName(FName SyncGroupName) const
```

AST · строки 4930–4933

```
4932 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().GetSyncGroupIndexFromName(SyncGroupName)
```

<a id="sym-1313776"></a>

## UAnimInstance::HandleNotify

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4935 · function

```
bool UAnimInstance::HandleNotify(const FAnimNotifyEvent & AnimNotifyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4935–4938

```
4937 Возвращает false
```

<a id="sym-1313777"></a>

## UAnimInstance::IsRunningParallelEvaluation

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4940 · function

```
bool UAnimInstance::IsRunningParallelEvaluation() const
```

AST · строки 4940–4948

```
4942 Объявляет — USkeletalMeshComponent* Comp = GetOwningComponent();
4943 Если (Comp && Comp->GetAnimInstance() == this)
4945   Возвращает Comp->IsRunningParallelEvaluation()
4947 Возвращает false
```

<a id="sym-1313778"></a>

## UAnimInstance::CreateAnimInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4950 · function

```
FAnimInstanceProxy * UAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 4950–4953

```
4952 Возвращает new FAnimInstanceProxy(this)
```

<a id="sym-1313779"></a>

## UAnimInstance::DestroyAnimInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4955 · function

```
void UAnimInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

AST · строки 4955–4958

```
4957 Операция — delete InProxy
```

<a id="sym-1313780"></a>

## UAnimInstance::ShouldTriggerAnimNotifyState

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4960 · function

```
bool UAnimInstance::ShouldTriggerAnimNotifyState(const UAnimNotifyState * AnimNotifyState) const
```

AST · строки 4960–4967

```
4962 Если (ensureMsgf(AnimNotifyState != nullptr, TEXT("UAnimInstance::ShouldTriggerAnimNotifyState: AnimNotifyState is null on AnimInstance %s. ActiveAnimNotifyState array size is: %d"), *GetNameSafe(this), ActiveAnimNotifyState.Num()))
4964   Возвращает true
4966 Возвращает false
```

<a id="sym-1313781"></a>

## UAnimInstance::IsSkeletalMeshComponent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4969 · function

```
bool UAnimInstance::IsSkeletalMeshComponent(const UObject * Object)
```

AST · строки 4969–4972

```
4971 Возвращает Object && Object->IsA<USkeletalMeshComponent>()
```

<a id="sym-1313782"></a>

## UAnimInstance::HandleExistingParallelEvaluationTask

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4974 · function

```
void UAnimInstance::HandleExistingParallelEvaluationTask(USkeletalMeshComponent * Component)
```

AST · строки 4974–4979

```
4976 Объявляет — bool bBlockOnTask = true;
4977 Объявляет — bool bPerformPostAnimEvaluation = true;
4978 Вызывает Component->HandleExistingParallelEvaluationTask(bBlockOnTask, bPerformPostAnimEvaluation)
```

<a id="sym-1313783"></a>

## UAnimInstance::RecordMachineWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4981 · function

```
void UAnimInstance::RecordMachineWeight(const int32 InMachineClassIndex,const float InMachineWeight)
```

AST · строки 4981–4984

```
4983 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().RecordMachineWeight(InMachineClassIndex, InMachineWeight)
```

<a id="sym-1313784"></a>

## UAnimInstance::RecordStateWeight

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4986 · function

```
void UAnimInstance::RecordStateWeight(const int32 InMachineClassIndex,const int32 InStateIndex,const float InStateWeight,const float InElapsedTime)
```

AST · строки 4986–4989

```
4988 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().RecordStateWeight(InMachineClassIndex, InStateIndex, InStateWeight, InElapsedTime)
```

<a id="sym-1313785"></a>

## UAnimInstance::GetUpdateCounter

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4991 · function

```
const FGraphTraversalCounter & UAnimInstance::GetUpdateCounter() const
```

Границы Ctags · строки 4991–4994

```
4993 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().GetUpdateCounter()
```

<a id="sym-1313786"></a>

## UAnimInstance::GetRequiredBones

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 4996 · function

```
FBoneContainer & UAnimInstance::GetRequiredBones()
```

Границы Ctags · строки 4996–4999

```
4998 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().GetRequiredBones()
```

<a id="sym-1313787"></a>

## UAnimInstance::GetRequiredBones

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5001 · function

```
const FBoneContainer & UAnimInstance::GetRequiredBones() const
```

Границы Ctags · строки 5001–5004

```
5003 Возвращает GetProxyOnGameThread<FAnimInstanceProxy>().GetRequiredBones()
```

<a id="sym-1313788"></a>

## UAnimInstance::GetRequiredBonesOnAnyThread

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5006 · function

```
const FBoneContainer & UAnimInstance::GetRequiredBonesOnAnyThread() const
```

Границы Ctags · строки 5006–5009

```
5008 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().GetRequiredBones()
```

<a id="sym-1313789"></a>

## UAnimInstance::QueueRootMotionBlend

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5011 · function

```
void UAnimInstance::QueueRootMotionBlend(const FTransform & RootTransform,const FName & SlotName,float Weight)
```

AST · строки 5011–5014

```
5013 Вызывает RootMotionBlendQueue.Add(FQueuedRootMotionBlend(RootTransform, SlotName, Weight))
```

<a id="sym-1313790"></a>

## UAnimInstance::HandleObjectsReinstanced

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5017 · function

```
void UAnimInstance::HandleObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 5017–5084

```
5019 Объявляет — static IConsoleVariable* UseLegacyAnimInstanceReinstancingBehavior = IConsoleManager::Get().FindConsoleVariable(TEXT("bp.UseLegacyAnimInstanceReinstancingBehavior"));
5020 Если (UseLegacyAnimInstanceReinstancingBehavior == nullptr || !UseLegacyAnimInstanceReinstancingBehavior->GetBool())
5022   Объявляет — bool bThisObjectWasReinstanced = false;
5024   Перебор — for(const TPair<UObject*, UObject*>& ObjectPair : OldToNewInstanceMap)
5026     Если (ObjectPair.Value == this)
5028       Записывает в bThisObjectWasReinstanced значение true
5029       Выходит из ближайшего цикла или switch — break;
5033   Если (bThisObjectWasReinstanced)
5035     Объявляет — USkeletalMeshComponent* MeshComponent = GetSkelMeshComponent();
5036     Если (MeshComponent && MeshComponent->GetSkeletalMeshAsset())
5038       Если (UWorld* World = GetWorld())
5040         Вызывает TRACE_OBJECT_LIFETIME_BEGIN(this)
5042         Если (World->WorldType == EWorldType::EditorPreview)
5044           Вызывает InitializeAnimation(false)
5046         Иначе
5048           Вызывает RecalcRequiredBones()
5050           Объявляет — FAnimInstanceProxy& Proxy = GetProxyOnGameThread<FAnimInstanceProxy>();
5051           Вызывает Proxy.Initialize(this)
5052           Вызывает Proxy.InitializeCachedClassData()
5053           Вызывает Proxy.InitializeRootNode_WithRoot(Proxy.RootNode)
5056         Вызывает MeshComponent->ClearMotionVector()
5059         Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : MeshComponent->GetClothingSimulationInstances())
5061           Если (UClothingSimulationInteractor* const ClothingSimulationInteractor = ClothingSimulationInstance.GetClothingSimulationInteractor())
5063             Вызывает ClothingSimulationInteractor->ClothConfigUpdated()
5072   Если (IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(GetClass()))
5074     Перебор — for(const FStructProperty* NodeProperty : AnimClassInterface->GetAnimNodeProperties())
5076       Если (NodeProperty && NodeProperty->Struct && NodeProperty->Struct->IsChildOf(FAnimNode_CustomProperty::StaticStruct()))
5078         Объявляет — FAnimNode_CustomProperty* CustomPropertyNode = NodeProperty->ContainerPtrToValuePtr<FAnimNode_CustomProperty>(this);
5079         Вызывает CustomPropertyNode->HandleObjectsReinstanced(OldToNewInstanceMap)
```

<a id="sym-1313791"></a>

## UAnimInstance::RequestTransitionEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5087 · function

```
bool UAnimInstance::RequestTransitionEvent(const FName EventName,const double RequestTimeout,const ETransitionRequestQueueMode QueueMode,const ETransitionRequestOverwriteMode OverwriteMode)
```

AST · строки 5087–5090

```
5089 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().RequestTransitionEvent(EventName, RequestTimeout, QueueMode, OverwriteMode)
```

<a id="sym-1313792"></a>

## UAnimInstance::ClearTransitionEvents

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5092 · function

```
void UAnimInstance::ClearTransitionEvents(const FName EventName)
```

AST · строки 5092–5095

```
5094 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().ClearTransitionEvents(EventName)
```

<a id="sym-1313793"></a>

## UAnimInstance::ClearAllTransitionEvents

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5097 · function

```
void UAnimInstance::ClearAllTransitionEvents()
```

AST · строки 5097–5100

```
5099 Вызывает GetProxyOnAnyThread<FAnimInstanceProxy>().ClearAllTransitionEvents()
```

<a id="sym-1313794"></a>

## UAnimInstance::QueryTransitionEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5102 · function

```
bool UAnimInstance::QueryTransitionEvent(int32 MachineIndex,int32 TransitionIndex,FName EventName)
```

AST · строки 5102–5105

```
5104 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().QueryTransitionEvent(MachineIndex, TransitionIndex, EventName)
```

<a id="sym-1313795"></a>

## UAnimInstance::QueryAndMarkTransitionEvent

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5107 · function

```
bool UAnimInstance::QueryAndMarkTransitionEvent(int32 MachineIndex,int32 TransitionIndex,FName EventName)
```

AST · строки 5107–5110

```
5109 Возвращает GetProxyOnAnyThread<FAnimInstanceProxy>().QueryAndMarkTransitionEvent(MachineIndex, TransitionIndex, EventName)
```

<a id="sym-1313796"></a>

## UAnimInstance::IsBeingDebugged

Source/Runtime/Engine/Private/Animation/AnimInstance.cpp, строка 5113 · function

```
bool UAnimInstance::IsBeingDebugged() const
```

AST · строки 5113–5124

```
5115 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(GetClass()))
5117   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Cast<UAnimBlueprintGeneratedClass>(AnimBlueprintClass)->ClassGeneratedBy))
5119     Возвращает AnimBlueprint->IsObjectBeingDebugged(this)
5123 Возвращает false
```

<a id="sym-1313797"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 48 · prototype

```
LLM_DEFINE_TAG(Animation_Graph)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1313798"></a>

## FAnimInstanceProxy::FAnimInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 64 · function

```
FAnimInstanceProxy::FAnimInstanceProxy()
```

AST · строки 64–91

```
65 Инициализирует — : AnimInstanceObject(nullptr) , AnimClassInterface(nullptr) , Skeleton(nullptr) , SkeletalMeshComponent(nullptr) , MainInstanceProxy(nullptr) , CurrentDeltaSeconds(0.0f) , CurrentTimeDilation(1.0f) , RootNode(nullptr) , DefaultLinkedInstanceInputNode(nullptr) , BufferWriteIndex(0) , RootMotionMode(ERootMotionMode::NoRootMotionExtraction) , FrameCounterForUpdate(0) , FrameCounterForNodeUpdate(0) , RequiredBones(MakeShared<FBoneContainer>()) // We sometime query for this before RecalcRequiredBones has been called , CacheBonesRecursionCounter(0) , bUpdatingRoot(false) , bBoneCachesInvalidated(false) , bShouldExtractRootMotion(false) , bDeferRootNodeInitialization(false) #if WITH_EDITORONLY_DATA , bIsBeingDebugged(false) , bIsGameWorld(false) #endif , bInitializeSubsystems(false) , bUseMainInstanceMontageEvaluationData(false)
90 Пустое тело функции.
```

<a id="sym-1313799"></a>

## FAnimInstanceProxy::FAnimInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 93 · function

```
FAnimInstanceProxy::FAnimInstanceProxy(UAnimInstance * Instance)
```

AST · строки 93–119

```
94 Инициализирует — : AnimInstanceObject(Instance) , AnimClassInterface(IAnimClassInterface::GetFromClass(Instance->GetClass())) , Skeleton(nullptr) , SkeletalMeshComponent(nullptr) , MainInstanceProxy(nullptr) , CurrentDeltaSeconds(0.0f) , CurrentTimeDilation(1.0f) , RootNode(nullptr) , DefaultLinkedInstanceInputNode(nullptr) , BufferWriteIndex(0) , RootMotionMode(ERootMotionMode::NoRootMotionExtraction) , FrameCounterForUpdate(0) , FrameCounterForNodeUpdate(0) , RequiredBones(MakeShared<FBoneContainer>()) // We sometime query for this before RecalcRequiredBones has been called , CacheBonesRecursionCounter(0) , bUpdatingRoot(false) , bBoneCachesInvalidated(false) , bShouldExtractRootMotion(false) , bDeferRootNodeInitialization(false) #if WITH_EDITORONLY_DATA , bIsBeingDebugged(false) #endif , bInitializeSubsystems(false) , bUseMainInstanceMontageEvaluationData(false)
118 Пустое тело функции.
```

<a id="sym-1313800"></a>

## FAnimInstanceProxy::FAnimInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 121 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimInstanceProxy::FAnimInstanceProxy(const FAnimInstanceProxy &)
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1313801"></a>

## FAnimInstanceProxy::operator =

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 122 · prototype

```
FAnimInstanceProxy & FAnimInstanceProxy::operator =(FAnimInstanceProxy &&)
```

Явное объявление · строки 122–122

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1313802"></a>

## FAnimInstanceProxy::operator =

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 123 · prototype

```
FAnimInstanceProxy & FAnimInstanceProxy::operator =(const FAnimInstanceProxy &)
```

Явное объявление · строки 123–123

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1313803"></a>

## FAnimInstanceProxy::~FAnimInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 124 · prototype

```
FAnimInstanceProxy::~FAnimInstanceProxy()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1313804"></a>

## FAnimInstanceProxy::UpdateAnimationNode

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 127 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

Передаёт управление UpdateAnimationNode_WithRoot с аргументами InContext, RootNode, NAME_AnimGraph. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает UpdateAnimationNode_WithRoot(InContext, RootNode, NAME_AnimGraph)
```

<a id="sym-1313805"></a>

## FAnimInstanceProxy::UpdateAnimationNode_WithRoot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 132 · function

```
void FAnimInstanceProxy::UpdateAnimationNode_WithRoot(const FAnimationUpdateContext & InContext,FAnimNode_Base * InRootNode,FName InLayerName)
```

AST с фрагментами · строки 132–162

```
134 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
136 Вызывает TRACE_SCOPED_ANIM_GRAPH(InContext)
137 Вызывает TRACE_SCOPED_ANIM_NODE(InContext)
139 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
140 Если (InRootNode != nullptr)
142   Если (InRootNode == RootNode)
144     Вызывает UpdateCounter.Increment()
147   Вызывает UE::Anim::FNodeFunctionCaller::InitialUpdate(InContext, *InRootNode)
148   Вызывает UE::Anim::FNodeFunctionCaller::BecomeRelevant(InContext, *InRootNode)
149   Вызывает UE::Anim::FNodeFunctionCaller::Update(InContext, *InRootNode)
150   Вызывает InRootNode->Update_AnyThread(InContext)
154   Если (TArray<FAnimNode_SaveCachedPose*>* SavedPoseQueue = SavedPoseQueueMap.Find(InLayerName))
156     Перебор — for(FAnimNode_SaveCachedPose* PoseNode : *SavedPoseQueue)
158       Вызывает PoseNode->PostGraphUpdate()
```

<a id="sym-1313806"></a>

## FAnimInstanceProxy::AddReferencedObjects

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 164 · function

```
void FAnimInstanceProxy::AddReferencedObjects(UAnimInstance * InAnimInstance,FReferenceCollector & Collector)
```

AST с фрагментами · строки 164–169

```
166 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() Sync.AddReferencedObjects(InAnimInstance, Collector)
```

<a id="sym-1313807"></a>

## FAnimInstanceProxy::Initialize

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 171 · function

```
void FAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 171–273

```
173 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
176 Записывает в AnimInstanceObject значение InAnimInstance
178 Записывает в AnimClassInterface значение IAnimClassInterface::GetFromClass(InAnimInstance->GetClass())
180 Вызывает InitializeObjects(InAnimInstance)
182 Если (AnimClassInterface)
184   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
187   Записывает в RootNode значение nullptr
188   Если (AnimClassInterface->GetAnimBlueprintFunctions().Num() > 0)
190     Если (FProperty* RootNodeProperty = AnimClassInterface->GetAnimBlueprintFunctions()[0].OutputPoseNodeProperty)
192       Записывает в RootNode значение RootNodeProperty->ContainerPtrToValuePtr<FAnimNode_Root>(InAnimInstance)
197   Объявляет — const TMap<FName, FCachedPoseIndices>& PoseNodeIndicesMap = AnimClassInterface->GetOrderedSavedPoseNodeIndicesMap();
198   Вызывает SavedPoseQueueMap.Reset()
199   Перебор — for(const TPair<FName, FCachedPoseIndices>& Pair : PoseNodeIndicesMap)
201     Объявляет — TArray<FAnimNode_SaveCachedPose*>& SavedPoseQueue = SavedPoseQueueMap.Add(Pair.Key);
202     Перебор — for(int32 Idx : Pair.Value.OrderedSavedPoseNodeIndices)
204       Объявляет — int32 ActualPropertyIdx = AnimNodeProperties.Num() - 1 - Idx;
205       Объявляет — FAnimNode_SaveCachedPose* ActualPoseNode = AnimNodeProperties[ActualPropertyIdx]->ContainerPtrToValuePtr<FAnimNode_SaveCachedPose>(InAnimInstance);
206       Вызывает SavedPoseQueue.Add(ActualPoseNode)
211   Если (Skeleton == nullptr)
213     Записывает в Skeleton значение AnimClassInterface->GetTargetSkeleton()
217   Объявляет — int32 NumStates = 0;
218   Объявляет — const TArray<FBakedAnimationStateMachine>& BakedMachines = AnimClassInterface->GetBakedStateMachines();
219   Объявляет — const int32 NumMachines = BakedMachines.Num();
220   Цикл — for(int32 MachineClassIndex = 0; MachineClassIndex < NumMachines; ++MachineClassIndex)
222     Объявляет — const FBakedAnimationStateMachine& Machine = BakedMachines[MachineClassIndex];
223     Вызывает StateMachineClassIndexToWeightOffset.Add(MachineClassIndex, NumStates)
224     Обновляет NumStates операцией += с Machine.States.Num()
226   Вызывает StateWeightArrays[0].Reset(NumStates)
227   Вызывает StateWeightArrays[0].AddZeroed(NumStates)
228   Вызывает StateWeightArrays[1].Reset(NumStates)
229   Вызывает StateWeightArrays[1].AddZeroed(NumStates)
231   Вызывает MachineWeightArrays[0].Reset(NumMachines)
232   Вызывает MachineWeightArrays[0].AddZeroed(NumMachines)
233   Вызывает MachineWeightArrays[1].Reset(NumMachines)
234   Вызывает MachineWeightArrays[1].AddZeroed(NumMachines)
236   Ветка препроцессора — #if WITH_EDITORONLY_DATA
237     Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(InAnimInstance->GetClass()->ClassGeneratedBy))
240       Если ((Blueprint->Status == BS_Error) || (Blueprint->Status == BS_Dirty))
242         Записывает в RootNode значение nullptr
247 Иначе
249   Записывает в RootNode значение (FAnimNode_Base*) GetCustomRootNode()
252 Ветка препроцессора — #if ENABLE_ANIM_LOGGING
253   Записывает в ActorName значение GetNameSafe(InAnimInstance->GetOwningActor())
256 Вызывает UpdateCounter.Reset()
257 Вызывает ReinitializeSlotNodes()
259 Если (const USkeletalMeshComponent* SkelMeshComp = InAnimInstance->GetOwningComponent())
261   Записывает в ComponentTransform значение SkelMeshComp->GetComponentTransform()
262   Записывает в ComponentRelativeTransform значение SkeletalMeshComponent->GetRelativeTransform()
264   Объявляет — const AActor* OwningActor = SkeletalMeshComponent->GetOwner();
265   Записывает в ActorTransform значение OwningActor ? OwningActor->GetActorTransform() : FTransform::Identity
267 Иначе
269   Записывает в ComponentTransform значение FTransform::Identity
270   Записывает в ComponentRelativeTransform значение FTransform::Identity
271   Записывает в ActorTransform значение FTransform::Identity
```

<a id="sym-1313808"></a>

## FAnimInstanceProxy::InitializeCachedClassData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 275 · function

```
void FAnimInstanceProxy::InitializeCachedClassData()
```

AST с фрагментами · строки 275–323

```
277 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
279 Вызывает LODDisabledGameThreadPreUpdateNodes.Reset()
280 Вызывает GameThreadPreUpdateNodes.Reset()
281 Вызывает DynamicResetNodes.Reset()
283 Если (AnimClassInterface)
286   Перебор — for (const FStructProperty* Property : AnimClassInterface->GetStateMachineNodeProperties())
288     Объявляет — FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
289     Вызывает StateMachine->CacheMachineDescription(AnimClassInterface)
293   Перебор — for (const FStructProperty* Property : AnimClassInterface->GetPreUpdateNodeProperties())
295     Объявляет — FAnimNode_Base* AnimNode = Property->ContainerPtrToValuePtr<FAnimNode_Base>(AnimInstanceObject);
296     Вызывает GameThreadPreUpdateNodes.Add(AnimNode)
300   Перебор — for (const FStructProperty* Property : AnimClassInterface->GetDynamicResetNodeProperties())
302     Объявляет — FAnimNode_Base* AnimNode = Property->ContainerPtrToValuePtr<FAnimNode_Base>(AnimInstanceObject);
303     Вызывает DynamicResetNodes.Add(AnimNode)
307   Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
309     Если (AnimBlueprintFunction.Name == NAME_AnimGraph)
311       Вызывает check(AnimBlueprintFunction.InputPoseNames.Num() == AnimBlueprintFunction.InputPoseNodeProperties.Num())
312       Цикл — for(int32 InputIndex = 0; InputIndex < AnimBlueprintFunction.InputPoseNames.Num(); ++InputIndex)
314         Если (AnimBlueprintFunction.InputPoseNames[InputIndex] == FAnimNode_LinkedInputPose::DefaultInputPoseName && AnimBlueprintFunction.InputPoseNodeProperties[InputIndex] != nullptr)
316           Записывает в DefaultLinkedInstanceInputNode значение AnimBlueprintFunction.InputPoseNodeProperties[InputIndex]->ContainerPtrToValuePtr<FAnimNode_LinkedInputPose>(CastChecked<UAnimInstance>(GetAnimInstanceObject()))
317           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1313809"></a>

## FAnimInstanceProxy::InitializeRootNode

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 325 · function

```
void FAnimInstanceProxy::InitializeRootNode(bool bInDeferRootNodeInitialization)
```

AST с фрагментами · строки 325–383

```
327 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
329 Вызывает InitializeCachedClassData()
331 Если (AnimClassInterface)
334   Объявляет — UAnimInstance* AnimInstance = CastChecked<UAnimInstance>(GetAnimInstanceObject());
335   Перебор — for (const FStructProperty* Property : AnimClassInterface->GetInitializationNodeProperties())
337     Объявляет — FAnimNode_Base* AnimNode = Property->ContainerPtrToValuePtr<FAnimNode_Base>(AnimInstanceObject);
338     Вызывает AnimNode->OnInitializeAnimInstance(this, AnimInstance)
341 Иначе
343   Объявляет — auto InitializeNode = [this](FAnimNode_Base* AnimNode) { if(AnimNode->NeedsOnInitializeAnimInstance()) { AnimNode->OnInitializeAnimInstance(this, CastChecked<UAnimInstance>(GetAnimInstanceObject())); } if (AnimNode->HasPreUpdate()) { GameThreadPreUpdateNodes.Add(AnimNode); } if (AnimNode->NeedsDynamicReset()) { DynamicResetNodes.Add(AnimNode); } };
362   Объявляет — TArray<FAnimNode_Base*> CustomNodes;
363   Вызывает GetCustomNodes(CustomNodes)
364   Перебор — for(FAnimNode_Base* Node : CustomNodes)
366     Если (Node)
368       Вызывает InitializeNode(Node)
373 Если (!bInDeferRootNodeInitialization)
375   Вызывает InitializeRootNode_WithRoot(RootNode)
377 Иначе
379   Записывает в bDeferRootNodeInitialization значение true
382 Записывает в bInitializeSubsystems значение true
```

<a id="sym-1313810"></a>

## FAnimInstanceProxy::InitializeRootNode::__anon280ee6230102

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 344 · function

```
FAnimInstanceProxy::InitializeRootNode::__anon280ee6230102(FAnimNode_Base* AnimNode)
```

Лямбда AST · строки 344–359

```
343 Захват лямбды — [this]
345 Если (AnimNode->NeedsOnInitializeAnimInstance())
347   Вызывает AnimNode->OnInitializeAnimInstance(this, CastChecked<UAnimInstance>(GetAnimInstanceObject()))
350 Если (AnimNode->HasPreUpdate())
352   Вызывает GameThreadPreUpdateNodes.Add(AnimNode)
355 Если (AnimNode->NeedsDynamicReset())
357   Вызывает DynamicResetNodes.Add(AnimNode)
```

<a id="sym-1313811"></a>

## FAnimInstanceProxy::InitializeRootNode_WithRoot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 385 · function

```
void FAnimInstanceProxy::InitializeRootNode_WithRoot(FAnimNode_Base * InRootNode)
```

AST с фрагментами · строки 385–409

```
387 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
389 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
391 Если (InRootNode != nullptr)
393   Объявляет — FAnimationUpdateSharedContext SharedContext;
394   Объявляет — FAnimationInitializeContext InitContext(this, &SharedContext);
396   Если (InRootNode == RootNode)
398     Вызывает InitializationCounter.Increment()
400     Вызывает TRACE_SCOPED_ANIM_GRAPH(InitContext)
402     Вызывает InRootNode->Initialize_AnyThread(InitContext)
404   Иначе
406     Вызывает InRootNode->Initialize_AnyThread(InitContext)
```

<a id="sym-1313812"></a>

## MakeGuidForMessage

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 411 · function

```
FGuid MakeGuidForMessage(const FText & Message)
```

AST · строки 411–425

```
413 Объявляет — FString MessageString = Message.ToString();
414 Объявляет — const TArray<TCHAR, FString::AllocatorType> CharArray = MessageString.GetCharArray();
416 Объявляет — FSHA1 Sha;
418 Вызывает Sha.Update((uint8*)CharArray.GetData(), CharArray.Num() * CharArray.GetTypeSize())
420 Вызывает Sha.Final()
422 Объявляет — uint32 Hash[5];
423 Вызывает Sha.GetHash((uint8*)Hash)
424 Возвращает FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
```

<a id="sym-1313813"></a>

## FAnimInstanceProxy::GetTargetLogNameForCurrentWorldType

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 427 · function

```
FName FAnimInstanceProxy::GetTargetLogNameForCurrentWorldType() const
```

AST · строки 427–434

```
429 Ветка препроцессора — #if WITH_EDITORONLY_DATA
430   Возвращает bIsGameWorld ? NAME_PIELog : NAME_AnimBlueprintLog
431   Ветка препроцессора — #else
432     Возвращает NAME_AnimBlueprintLog
```

<a id="sym-1313814"></a>

## FAnimInstanceProxy::LogMessage

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 436 · function

```
void FAnimInstanceProxy::LogMessage(FName InLogType,const TSharedRef<FTokenizedMessage> & InMessage) const
```

AST · строки 436–449

```
438 Ветка препроцессора — #if ENABLE_ANIM_LOGGING
439   Объявляет — FGuid CurrentMessageGuid = MakeGuidForMessage(InMessage->ToText());
440   Если (!PreviouslyLoggedMessages.Contains(CurrentMessageGuid))
442     Вызывает PreviouslyLoggedMessages.Add(CurrentMessageGuid)
443     Если (TArray<FLogMessageEntry>* LoggedMessages = LoggedMessagesMap.Find(InLogType))
445       Вызывает LoggedMessages->Emplace(InMessage)
```

<a id="sym-1313815"></a>

## FAnimInstanceProxy::LogMessage

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 451 · function

```
void FAnimInstanceProxy::LogMessage(FName InLogType,EMessageSeverity::Type InSeverity,const FText & InMessage) const
```

AST · строки 451–454

```
453 Вызывает LogMessage(InLogType, FTokenizedMessage::Create(InSeverity, InMessage))
```

<a id="sym-1313816"></a>

## FAnimInstanceProxy::Uninitialize

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 456 · function

```
void FAnimInstanceProxy::Uninitialize(UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 456–467

```
458 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
460 Вызывает MontageEvaluationData.Reset()
461 Вызывает SlotGroupInertializationRequestDataMap.Reset()
462 Записывает в DefaultLinkedInstanceInputNode значение nullptr
463 Вызывает ResetAnimationCurves()
464 Вызывает MaterialParametersToClear.Reset()
465 Вызывает ActiveAnimNotifiesSinceLastTick.Reset()
466 Вызывает Sync.ResetAll()
```

<a id="sym-1313817"></a>

## FAnimInstanceProxy::UpdateActiveAnimNotifiesSinceLastTick

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 469 · function

```
void FAnimInstanceProxy::UpdateActiveAnimNotifiesSinceLastTick(const FAnimNotifyQueue & AnimInstanceQueue)
```

AST · строки 469–473

```
471 Вызывает ActiveAnimNotifiesSinceLastTick.Reset(AnimInstanceQueue.AnimNotifies.Num())
472 Вызывает ActiveAnimNotifiesSinceLastTick.Append(AnimInstanceQueue.AnimNotifies)
```

<a id="sym-1313818"></a>

## FAnimInstanceProxy::PreUpdate

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 475 · function

```
void FAnimInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST с фрагментами · строки 475–558

```
477 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
479 Вызывает InitializeObjects(InAnimInstance)
481 Объявляет — UWorld* World = SkeletalMeshComponent ? SkeletalMeshComponent->GetWorld() : nullptr;
482 Объявляет — AWorldSettings* WorldSettings = World ? World->GetWorldSettings() : nullptr;
484 Записывает в CurrentDeltaSeconds значение DeltaSeconds
485 Записывает в CurrentTimeDilation значение WorldSettings ? WorldSettings->GetEffectiveTimeDilation() : 1.0f
486 Записывает в RootMotionMode значение InAnimInstance->RootMotionMode
487 Записывает в bShouldExtractRootMotion значение InAnimInstance->ShouldExtractRootMotion()
489 Ветка препроцессора — #if WITH_EDITORONLY_DATA
490   Записывает в bIsGameWorld значение World ? World->IsGameWorld() : false
492   Вызывает UpdatedNodesThisFrame.Reset()
493   Вызывает NodeInputAttributesThisFrame.Reset()
494   Вызывает NodeOutputAttributesThisFrame.Reset()
495   Вызывает NodeSyncsThisFrame.Reset()
497   Если (FAnimBlueprintDebugData* DebugData = GetAnimBlueprintDebugData())
499     Вызывает DebugData->ResetNodeVisitSites()
503 Если (SkeletalMeshComponent)
506   Объявляет — const int32 PreviousLODLevel = LODLevel;
507   Записывает в LODLevel значение InAnimInstance->GetLODLevel()
508   Если (LODLevel != PreviousLODLevel)
510     Вызывает OnPreUpdateLODChanged(PreviousLODLevel, LODLevel)
514 Вызывает NotifyQueue.Reset(SkeletalMeshComponent)
516 Ветка препроцессора — #if ENABLE_ANIM_DRAW_DEBUG
517   Вызывает QueuedDrawDebugItems.Reset()
520 Ветка препроцессора — #if ENABLE_ANIM_LOGGING
522   Вызывает LoggedMessagesMap.FindOrAdd(NAME_Update).Reset()
525 Вызывает ClearSlotNodeWeights()
528 Вызывает Sync.Reset()
530 Объявляет — TArray<float>& StateWeights = StateWeightArrays[GetBufferWriteIndex()];
531 Вызывает FMemory::Memset(StateWeights.GetData(), 0, StateWeights.Num() * sizeof(float))
533 Объявляет — TArray<float>& MachineWeights = MachineWeightArrays[GetBufferWriteIndex()];
534 Вызывает FMemory::Memset(MachineWeights.GetData(), 0, MachineWeights.Num() * sizeof(float))
536 Ветка препроцессора — #if WITH_EDITORONLY_DATA
537   Объявляет — UAnimBlueprint* AnimBP = GetAnimBlueprint();
538   Записывает в bIsBeingDebugged значение AnimBP ? AnimBP->IsObjectBeingDebugged(InAnimInstance) : false
539   Если (bIsBeingDebugged)
541     Объявляет — FAnimBlueprintDebugData* DebugData = AnimBP->GetDebugData();
542     Если (DebugData)
544       Вызывает DebugData->DisableAllPoseWatches()
549 Записывает в ComponentTransform значение SkeletalMeshComponent->GetComponentTransform()
550 Записывает в ComponentRelativeTransform значение SkeletalMeshComponent->GetRelativeTransform()
551 Записывает в ActorTransform значение SkeletalMeshComponent->GetOwner() ? SkeletalMeshComponent->GetOwner()->GetActorTransform() : FTransform::Identity
554 Перебор — for (FAnimNode_Base* Node : GameThreadPreUpdateNodes)
556   Вызывает Node->PreUpdate(InAnimInstance)
```

<a id="sym-1313819"></a>

## FAnimInstanceProxy::OnPreUpdateLODChanged

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 560 · function

```
void FAnimInstanceProxy::OnPreUpdateLODChanged(const int32 PreviousLODIndex,const int32 NewLODIndex)
```

AST с фрагментами · строки 560–600

```
562 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
565 Если (NewLODIndex > PreviousLODIndex)
569   Цикл — for (int32 NodeIndex = 0; NodeIndex < GameThreadPreUpdateNodes.Num(); NodeIndex++)
571     Объявляет — FAnimNode_Base* AnimNodePtr = static_cast<FAnimNode_Base*>(GameThreadPreUpdateNodes[NodeIndex]);
572     Если (AnimNodePtr)
574       Если (!AnimNodePtr->IsLODEnabled(this))
576         Вызывает LODDisabledGameThreadPreUpdateNodes.Add(AnimNodePtr)
577         Вызывает GameThreadPreUpdateNodes.RemoveAt(NodeIndex, EAllowShrinking::No)
578         Операция — NodeIndex--
584 Иначе
586   Цикл — for (int32 NodeIndex = 0; NodeIndex < LODDisabledGameThreadPreUpdateNodes.Num(); NodeIndex++)
588     Объявляет — FAnimNode_Base* AnimNodePtr = static_cast<FAnimNode_Base*>(LODDisabledGameThreadPreUpdateNodes[NodeIndex]);
589     Если (AnimNodePtr)
591       Если (AnimNodePtr->IsLODEnabled(this))
593         Вызывает GameThreadPreUpdateNodes.Add(AnimNodePtr)
594         Вызывает LODDisabledGameThreadPreUpdateNodes.RemoveAt(NodeIndex, EAllowShrinking::No)
595         Операция — NodeIndex--
```

<a id="sym-1313820"></a>

## FAnimInstanceProxy::SavePoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 602 · function

```
void FAnimInstanceProxy::SavePoseSnapshot(USkeletalMeshComponent * InSkeletalMeshComponent,FName SnapshotName)
```

AST с фрагментами · строки 602–608

```
604 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
606 Объявляет — FPoseSnapshot& PoseSnapshot = AddPoseSnapshot(SnapshotName);
607 Вызывает InSkeletalMeshComponent->SnapshotPose(PoseSnapshot)
```

<a id="sym-1313821"></a>

## FAnimInstanceProxy::PostUpdate

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 610 · function

```
void FAnimInstanceProxy::PostUpdate(UAnimInstance * InAnimInstance) const
```

AST с фрагментами · строки 610–688

```
612 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
614 Ветка препроцессора — #if WITH_EDITORONLY_DATA
615   Если (FAnimBlueprintDebugData* DebugData = GetAnimBlueprintDebugData())
617     Вызывает DebugData->RecordNodeVisitArray(UpdatedNodesThisFrame)
618     Вызывает DebugData->RecordNodeSyncsArray(NodeSyncsThisFrame)
622 Ветка препроцессора — #if WITH_EDITORONLY_DATA
623   Если (bIsBeingDebugged)
625     Объявляет — FAnimBlueprintDebugData* DebugData = GetAnimBlueprintDebugData();
626     Если (DebugData)
628       Перебор — for (const FAnimNodePoseWatch& PoseWatch : DebugData->AnimNodePoseWatch)
630         Если (!PoseWatch.PoseWatchPoseElement->GetIsEnabled())
632           Вызывает TRACE_ANIM_POSE_WATCH(*this, PoseWatch.PoseWatchPoseElement, PoseWatch.NodeID, TArray<FTransform>(), FBlendedHeapCurve(), TArray<uint16>(), FTransform::Identity, false)
641 Если (bUseMainInstanceMontageEvaluationData && GetMainInstanceProxy() && GetMainInstanceProxy() != this)
643   Объявляет — FAnimInstanceProxy& MainProxy = *GetMainInstanceProxy();
645   Перебор — for (const TTuple<FName, int> & LinkedSlotTrackerPair : SlotNameToTrackerIndex)
647     Объявляет — const int* MainTrackerIndexPtr = MainProxy.SlotNameToTrackerIndex.Find(LinkedSlotTrackerPair.Key);
650     Если (!MainTrackerIndexPtr)
652       Вызывает MainProxy.RegisterSlotNodeWithAnimInstance(LinkedSlotTrackerPair.Key)
653       Записывает в MainTrackerIndexPtr значение MainProxy.SlotNameToTrackerIndex.Find(LinkedSlotTrackerPair.Key)
658     Объявляет — const FMontageActiveSlotTracker & LinkedTracker = SlotWeightTracker[GetBufferReadIndex()][LinkedSlotTrackerPair.Value];
659     Объявляет — FMontageActiveSlotTracker& MainTracker = MainProxy.SlotWeightTracker[MainProxy.GetBufferWriteIndex()][*MainTrackerIndexPtr];
661     Записывает в MainTracker.MontageLocalWeight значение FMath::Max(MainTracker.MontageLocalWeight, LinkedTracker.MontageLocalWeight)
662     Записывает в MainTracker.NodeGlobalWeight значение FMath::Max(MainTracker.NodeGlobalWeight, LinkedTracker.NodeGlobalWeight)
664     Записывает в MainTracker.bIsRelevantThisTick значение MainTracker.bIsRelevantThisTick || LinkedTracker.bIsRelevantThisTick
665     Записывает в MainTracker.bWasRelevantOnPreviousTick значение MainTracker.bWasRelevantOnPreviousTick || LinkedTracker.bWasRelevantOnPreviousTick
670 Вызывает InAnimInstance->NotifyQueue.Append(NotifyQueue)
671 Вызывает InAnimInstance->NotifyQueue.ApplyMontageNotifies(*this)
673 Ветка препроцессора — #if ENABLE_ANIM_DRAW_DEBUG
674   Вызывает FlushQueuedDebugDrawItems(InAnimInstance->GetSkelMeshComponent()->GetOwner(), InAnimInstance->GetSkelMeshComponent()->GetWorld())
677 Ветка препроцессора — #if ENABLE_ANIM_LOGGING
678   Объявляет — FMessageLog MessageLog(GetTargetLogNameForCurrentWorldType());
679   Объявляет — const TArray<FLogMessageEntry>* Messages = LoggedMessagesMap.Find(NAME_Update);
680   Если (ensureMsgf(Messages, TEXT("PreUpdate isn't called. This could potentially cause other issues.")))
682     Перебор — for (const FLogMessageEntry& Message : *Messages)
684       Вызывает MessageLog.AddMessage(Message)
```

<a id="sym-1313822"></a>

## FAnimInstanceProxy::FlushQueuedDebugDrawItems

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 691 · function

```
void FAnimInstanceProxy::FlushQueuedDebugDrawItems(AActor * InActor,UWorld * InWorld) const
```

AST · строки 691–721

```
693 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
695   Перебор — for (const FQueuedDrawDebugItem& DebugItem : QueuedDrawDebugItems)
697     Выбор ветви — switch (DebugItem.ItemType)
699       Ветка EDrawDebugItemType::OnScreenMessage
699         Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.f, DebugItem.Color, DebugItem.Message, false, DebugItem.TextScale)
699         Выходит из ближайшего цикла или switch — break;
700       Ветка EDrawDebugItemType::InWorldMessage
700         Вызывает DrawDebugString(InWorld, DebugItem.StartLoc, DebugItem.Message, InActor, DebugItem.Color, DebugItem.LifeTime, false /*bDrawShadow*/, DebugItem.TextScale.X)
700         Выходит из ближайшего цикла или switch — break;
701       Ветка EDrawDebugItemType::DirectionalArrow
701         Вызывает DrawDebugDirectionalArrow(InWorld, DebugItem.StartLoc, DebugItem.EndLoc.Value, DebugItem.Size, DebugItem.Color, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority, DebugItem.Thickness)
701         Выходит из ближайшего цикла или switch — break;
702       Ветка EDrawDebugItemType::Sphere
702         Вызывает DrawDebugSphere(InWorld, DebugItem.Center, DebugItem.Radius, DebugItem.Segments, DebugItem.Color, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority, DebugItem.Thickness)
702         Выходит из ближайшего цикла или switch — break;
703       Ветка EDrawDebugItemType::Line
703         Вызывает DrawDebugLine(InWorld, DebugItem.StartLoc, DebugItem.EndLoc.Value, DebugItem.Color, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority, DebugItem.Thickness)
703         Выходит из ближайшего цикла или switch — break;
704       Ветка EDrawDebugItemType::CoordinateSystem
704         Вызывает DrawDebugCoordinateSystem(InWorld, DebugItem.StartLoc, DebugItem.Rotation, DebugItem.Size, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority, DebugItem.Thickness)
704         Выходит из ближайшего цикла или switch — break;
705       Ветка EDrawDebugItemType::Point
705         Вызывает DrawDebugPoint(InWorld, DebugItem.StartLoc, DebugItem.Size, DebugItem.Color, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority)
705         Выходит из ближайшего цикла или switch — break;
706       Ветка EDrawDebugItemType::Circle
708         Объявляет — const FMatrix RotationMatrix = FRotationMatrix::MakeFromZ(DebugItem.Direction.Value);
709         Объявляет — const FVector ForwardVector = RotationMatrix.GetScaledAxis(EAxis::X);
710         Объявляет — const FVector RightVector = RotationMatrix.GetScaledAxis(EAxis::Y);
711         Вызывает DrawDebugCircle(InWorld, DebugItem.Center, DebugItem.Radius, DebugItem.Segments, DebugItem.Color, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority, DebugItem.Thickness, ForwardVector, RightVector, false)
712         Выходит из ближайшего цикла или switch — break;
714       Ветка EDrawDebugItemType::Cone
714         Вызывает DrawDebugCone(InWorld, DebugItem.Center, DebugItem.Direction.Value, DebugItem.Length, DebugItem.AngleWidth, DebugItem.AngleHeight, DebugItem.Segments, DebugItem.Color, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority, DebugItem.Thickness)
714         Выходит из ближайшего цикла или switch — break;
715       Ветка EDrawDebugItemType::Capsule
715         Вызывает DrawDebugCapsule(InWorld, DebugItem.Center, DebugItem.Size, DebugItem.Radius, DebugItem.Rotation.Quaternion(), DebugItem.Color, DebugItem.bPersistentLines, DebugItem.LifeTime, DebugItem.DepthPriority, DebugItem.Thickness)
715         Выходит из ближайшего цикла или switch — break;
720 Вызывает QueuedDrawDebugItems.Reset()
```

<a id="sym-1313823"></a>

## FAnimInstanceProxy::PostEvaluate

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 724 · function

```
void FAnimInstanceProxy::PostEvaluate(UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 724–751

```
726 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
728 Ветка препроцессора — #if WITH_EDITORONLY_DATA
729   Если (FAnimBlueprintDebugData* DebugData = GetAnimBlueprintDebugData())
731     Вызывает DebugData->RecordNodeAttributeMaps(NodeInputAttributesThisFrame, NodeOutputAttributesThisFrame)
735 Вызывает ClearObjects()
737 Ветка препроцессора — #if ENABLE_ANIM_DRAW_DEBUG
738   Вызывает FlushQueuedDebugDrawItems(InAnimInstance->GetSkelMeshComponent()->GetOwner(), InAnimInstance->GetSkelMeshComponent()->GetWorld())
741 Ветка препроцессора — #if ENABLE_ANIM_LOGGING
742   Объявляет — FMessageLog MessageLog(GetTargetLogNameForCurrentWorldType());
743   Если (const TArray<FLogMessageEntry>* Messages = LoggedMessagesMap.Find(NAME_Evaluate))
745     Перебор — for (const FLogMessageEntry& Message : *Messages)
747       Вызывает MessageLog.AddMessage(Message)
```

<a id="sym-1313824"></a>

## FAnimInstanceProxy::InitializeObjects

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 753 · function

```
void FAnimInstanceProxy::InitializeObjects(UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 753–799

```
755 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
757 Записывает в SkeletalMeshComponent значение InAnimInstance->GetSkelMeshComponent()
758 Если (UAnimInstance* MainAnimInstance = SkeletalMeshComponent->GetAnimInstance())
760   Записывает в MainInstanceProxy значение &MainAnimInstance->GetProxyOnAnyThread<FAnimInstanceProxy>()
761   Записывает в bUseMainInstanceMontageEvaluationData значение InAnimInstance->IsUsingMainInstanceMontageEvaluationData()
764 Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
766   Записывает в Skeleton значение SkeletalMeshComponent->GetSkeletalMeshAsset()->GetSkeleton()
768 Иначе
770   Записывает в Skeleton значение nullptr
774 Объявляет — const FAnimUpdateRateParameters* RateParams = SkeletalMeshComponent->AnimUpdateRateParams;
776 Записывает в NumUroSkippedFrames_Update значение 0
777 Записывает в NumUroSkippedFrames_Eval значение 0
778 Если (RateParams)
780   Объявляет — const bool bDoUro = SkeletalMeshComponent->ShouldUseUpdateRateOptimizations();
781   Если (bDoUro)
783     Записывает в NumUroSkippedFrames_Update значение RateParams->UpdateRate - 1
785     Объявляет — const bool bDoEvalOptimization = RateParams->DoEvaluationRateOptimizations();
786     Если (bDoEvalOptimization)
788       Записывает в NumUroSkippedFrames_Eval значение RateParams->EvaluationRate - 1
791   Иначе
791     Если (SkeletalMeshComponent->IsUsingExternalTickRateControl())
793       Записывает в NumUroSkippedFrames_Update значение NumUroSkippedFrames_Eval = SkeletalMeshComponent->GetExternalTickRate()
797 Вызывает UpdateCounter.SetMaxSkippedFrames(NumUroSkippedFrames_Update)
798 Вызывает EvaluationCounter.SetMaxSkippedFrames(NumUroSkippedFrames_Eval)
```

<a id="sym-1313825"></a>

## FAnimInstanceProxy::ClearObjects

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 801 · function

```
void FAnimInstanceProxy::ClearObjects()
```

AST · строки 801–806

```
803 Записывает в SkeletalMeshComponent значение nullptr
804 Записывает в MainInstanceProxy значение nullptr
805 Записывает в Skeleton значение nullptr
```

<a id="sym-1313826"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecord

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 808 · function

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecord(FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName)
```

Границы Ctags с фрагментами · строки 808–813

```
810 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Sync.CreateUninitializedTickRecord(OutSyncGroupPtr, GroupName);
812 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313827"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecordInScope

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 815 · function

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecordInScope(FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName,EAnimSyncGroupScope Scope)
```

Границы Ctags с фрагментами · строки 815–820

```
817 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Sync.CreateUninitializedTickRecordInScope(*this, OutSyncGroupPtr, GroupName, Scope);
819 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313828"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecord

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 822 · function

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecord(int32 GroupIndex,FAnimGroupInstance * & OutSyncGroupPtr)
```

Границы Ctags с фрагментами · строки 822–833

```
824 Объявляет — FName SyncGroupName = NAME_None;
825 Если (GroupIndex >= 0)
827   Записывает в SyncGroupName значение GetAnimClassInterface()->GetSyncGroupNames()[GroupIndex]
830 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateUninitializedTickRecord(OutSyncGroupPtr, SyncGroupName);
832 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313829"></a>

## FAnimInstanceProxy::CreateUninitializedTickRecordInScope

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 835 · function

```
FAnimTickRecord & FAnimInstanceProxy::CreateUninitializedTickRecordInScope(int32 GroupIndex,EAnimSyncGroupScope Scope,FAnimGroupInstance * & OutSyncGroupPtr)
```

Границы Ctags с фрагментами · строки 835–846

```
837 Объявляет — FName SyncGroupName = NAME_None;
838 Если (GroupIndex >= 0)
840   Записывает в SyncGroupName значение GetAnimClassInterface()->GetSyncGroupNames()[GroupIndex]
843 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateUninitializedTickRecordInScope(OutSyncGroupPtr, SyncGroupName, Scope);
845 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313830"></a>

## FAnimInstanceProxy::MakeSequenceTickRecord

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 848 · function

```
void FAnimInstanceProxy::MakeSequenceTickRecord(FAnimTickRecord & TickRecord,class UAnimSequenceBase * Sequence,bool bLooping,float PlayRate,float FinalBlendWeight,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord) const
```

AST · строки 848–857

```
850 Записывает в TickRecord.SourceAsset значение Sequence
851 Записывает в TickRecord.TimeAccumulator значение &CurrentTime
852 Записывает в TickRecord.MarkerTickRecord значение &MarkerTickRecord
853 Записывает в TickRecord.PlayRateMultiplier значение PlayRate
854 Записывает в TickRecord.EffectiveBlendWeight значение FinalBlendWeight
855 Записывает в TickRecord.bLooping значение bLooping
856 Записывает в TickRecord.bIsEvaluator значение false
```

<a id="sym-1313831"></a>

## FAnimInstanceProxy::MakeBlendSpaceTickRecord

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 859 · function

```
void FAnimInstanceProxy::MakeBlendSpaceTickRecord(FAnimTickRecord & TickRecord,class UBlendSpace * BlendSpace,const FVector & BlendInput,TArray<FBlendSampleData> & BlendSampleDataCache,FBlendFilter & BlendFilter,bool bLooping,float PlayRate,float FinalBlendWeight,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord) const
```

AST · строки 859–876

```
863 Записывает в TickRecord.SourceAsset значение BlendSpace
864 Записывает в TickRecord.BlendSpace.BlendSpacePositionX значение BlendInput.X
865 Записывает в TickRecord.BlendSpace.BlendSpacePositionY значение BlendInput.Y
867 Записывает в TickRecord.BlendSpace.bTeleportToTime значение false
868 Записывает в TickRecord.BlendSpace.BlendSampleDataCache значение &BlendSampleDataCache
869 Записывает в TickRecord.BlendSpace.BlendFilter значение &BlendFilter
870 Записывает в TickRecord.TimeAccumulator значение &CurrentTime
871 Записывает в TickRecord.MarkerTickRecord значение &MarkerTickRecord
872 Записывает в TickRecord.PlayRateMultiplier значение PlayRate
873 Записывает в TickRecord.EffectiveBlendWeight значение FinalBlendWeight
874 Записывает в TickRecord.bLooping значение bLooping
875 Записывает в TickRecord.bIsEvaluator значение false
```

<a id="sym-1313832"></a>

## FAnimInstanceProxy::MakePoseAssetTickRecord

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 878 · function

```
void FAnimInstanceProxy::MakePoseAssetTickRecord(FAnimTickRecord & TickRecord,class UPoseAsset * PoseAsset,float FinalBlendWeight) const
```

AST · строки 878–882

```
880 Записывает в TickRecord.SourceAsset значение PoseAsset
881 Записывает в TickRecord.EffectiveBlendWeight значение FinalBlendWeight
```

<a id="sym-1313833"></a>

## FAnimInstanceProxy::SequenceAdvanceImmediate

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 884 · function

```
void FAnimInstanceProxy::SequenceAdvanceImmediate(UAnimSequenceBase * Sequence,bool bLooping,float PlayRate,float DeltaSeconds,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord)
```

AST с фрагментами · строки 884–896

```
886 Объявляет — FAnimTickRecord TickRecord;
887 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MakeSequenceTickRecord(TickRecord, Sequence, bLooping, PlayRate, /*FinalBlendWeight=*/ 1.0f, CurrentTime, MarkerTickRecord);
889 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FDeltaTimeRecord DeltaTimeRecord;
892 Записывает в TickRecord.DeltaTimeRecord значение &DeltaTimeRecord
894 Объявляет — FAnimAssetTickContext TickContext(DeltaSeconds, RootMotionMode, true);
895 Вызывает TickRecord.SourceAsset->TickAssetPlayer(TickRecord, NotifyQueue, TickContext)
```

<a id="sym-1313834"></a>

## FAnimInstanceProxy::BlendSpaceAdvanceImmediate

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 898 · function

```
void FAnimInstanceProxy::BlendSpaceAdvanceImmediate(class UBlendSpace * BlendSpace,const FVector & BlendInput,TArray<FBlendSampleData> & BlendSampleDataCache,FBlendFilter & BlendFilter,bool bLooping,float PlayRate,float DeltaSeconds,float & CurrentTime,FMarkerTickRecord & MarkerTickRecord)
```

AST с фрагментами · строки 898–910

```
900 Объявляет — FAnimTickRecord TickRecord;
901 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MakeBlendSpaceTickRecord(TickRecord, BlendSpace, BlendInput, BlendSampleDataCache, BlendFilter, bLooping, PlayRate, /*FinalBlendWeight=*/ 1.0f, CurrentTime, MarkerTickRecord);
903 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FDeltaTimeRecord DeltaTimeRecord;
906 Записывает в TickRecord.DeltaTimeRecord значение &DeltaTimeRecord
908 Объявляет — FAnimAssetTickContext TickContext(DeltaSeconds, RootMotionMode, true);
909 Вызывает TickRecord.SourceAsset->TickAssetPlayer(TickRecord, NotifyQueue, TickContext)
```

<a id="sym-1313835"></a>

## FAnimInstanceProxy::TickAssetPlayerInstances

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 912 · function

```
void FAnimInstanceProxy::TickAssetPlayerInstances()
```

AST с фрагментами · строки 912–917

```
914 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TickAssetPlayerInstances(CurrentDeltaSeconds);
916 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1313836"></a>

## FAnimInstanceProxy::TickAssetPlayerInstances

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 919 · function

```
void FAnimInstanceProxy::TickAssetPlayerInstances(float InDeltaSeconds)
```

AST · строки 919–923

```
921 Вызывает Sync.TickAssetPlayerInstances(*this, InDeltaSeconds)
922 Вызывает Sync.TickSyncGroupWriteIndex()
```

<a id="sym-1313837"></a>

## FAnimInstanceProxy::AddAnimNotifies

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 925 · function

```
void FAnimInstanceProxy::AddAnimNotifies(const TArray<FAnimNotifyEventReference> & NewNotifies,const float InstanceWeight)
```

Передаёт управление NotifyQueue.AddAnimNotifies с аргументами true, NewNotifies, InstanceWeight. Сам вызов записан как отдельная инструкция.

AST · строки 925–928

```
927 Вызывает NotifyQueue.AddAnimNotifies(true, NewNotifies, InstanceWeight)
```

<a id="sym-1313838"></a>

## FAnimInstanceProxy::GetSyncGroupIndexFromName

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 930 · function

```
int32 FAnimInstanceProxy::GetSyncGroupIndexFromName(FName SyncGroupName) const
```

AST · строки 930–937

```
932 Если (AnimClassInterface)
934   Возвращает AnimClassInterface->GetSyncGroupIndex(SyncGroupName)
936 Возвращает INDEX_NONE
```

<a id="sym-1313839"></a>

## FAnimInstanceProxy::GetTimeToClosestMarker

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 939 · function

```
bool FAnimInstanceProxy::GetTimeToClosestMarker(FName SyncGroup,FName MarkerName,float & OutMarkerTime) const
```

Возвращает результат Sync.GetTimeToClosestMarker с аргументами SyncGroup, MarkerName, OutMarkerTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–942

```
941 Возвращает Sync.GetTimeToClosestMarker(SyncGroup, MarkerName, OutMarkerTime)
```

<a id="sym-1313840"></a>

## FAnimInstanceProxy::AddAnimNotifyFromGeneratedClass

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 944 · function

```
void FAnimInstanceProxy::AddAnimNotifyFromGeneratedClass(int32 NotifyIndex)
```

AST · строки 944–957

```
946 Если (NotifyIndex==INDEX_NONE)
948   Завершает вызов без значения
951 Если (AnimClassInterface)
953   Вызывает check(AnimClassInterface->GetAnimNotifies().IsValidIndex(NotifyIndex))
954   Объявляет — const FAnimNotifyEvent* Notify = &AnimClassInterface->GetAnimNotifies()[NotifyIndex];
955   Вызывает NotifyQueue.AddAnimNotify(Notify, IAnimClassInterface::GetActualAnimClass(AnimClassInterface))
```

<a id="sym-1313841"></a>

## FAnimInstanceProxy::HasMarkerBeenHitThisFrame

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 959 · function

```
bool FAnimInstanceProxy::HasMarkerBeenHitThisFrame(FName SyncGroup,FName MarkerName) const
```

Возвращает результат Sync.HasMarkerBeenHitThisFrame с аргументами SyncGroup, MarkerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 959–962

```
961 Возвращает Sync.HasMarkerBeenHitThisFrame(SyncGroup, MarkerName)
```

<a id="sym-1313842"></a>

## FAnimInstanceProxy::IsSyncGroupBetweenMarkers

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 964 · function

```
bool FAnimInstanceProxy::IsSyncGroupBetweenMarkers(FName InSyncGroupName,FName PreviousMarker,FName NextMarker,bool bRespectMarkerOrder) const
```

Возвращает результат Sync.IsSyncGroupBetweenMarkers с аргументами InSyncGroupName, PreviousMarker, NextMarker, bRespectMarkerOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–967

```
966 Возвращает Sync.IsSyncGroupBetweenMarkers(InSyncGroupName, PreviousMarker, NextMarker, bRespectMarkerOrder)
```

<a id="sym-1313843"></a>

## FAnimInstanceProxy::GetSyncGroupPosition

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 969 · function

```
FMarkerSyncAnimPosition FAnimInstanceProxy::GetSyncGroupPosition(FName InSyncGroupName) const
```

Возвращает результат Sync.GetSyncGroupPosition с аргументами InSyncGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает Sync.GetSyncGroupPosition(InSyncGroupName)
```

<a id="sym-1313844"></a>

## FAnimInstanceProxy::IsSyncGroupValid

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 974 · function

```
bool FAnimInstanceProxy::IsSyncGroupValid(FName InSyncGroupName) const
```

Возвращает результат Sync.IsSyncGroupValid с аргументами InSyncGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает Sync.IsSyncGroupValid(InSyncGroupName)
```

<a id="sym-1313845"></a>

## FAnimInstanceProxy::ReinitializeSlotNodes

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 980 · function

```
void FAnimInstanceProxy::ReinitializeSlotNodes()
```

AST · строки 980–988

```
982 Вызывает SlotNameToTrackerIndex.Reset()
983 Вызывает SlotWeightTracker[0].Reset()
984 Вызывает SlotWeightTracker[1].Reset()
987 Вызывает SlotNodeInitializationCounter.Increment()
```

<a id="sym-1313846"></a>

## FAnimInstanceProxy::RegisterSlotNodeWithAnimInstance

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 990 · function

```
void FAnimInstanceProxy::RegisterSlotNodeWithAnimInstance(const FName & SlotNodeName)
```

AST · строки 990–1018

```
994 Если (SlotNameToTrackerIndex.Contains(SlotNodeName))
996   Если (GWarnOnDuplicateSlotNode)
998     Объявляет — UClass* ActualAnimClass = IAnimClassInterface::GetActualAnimClass(GetAnimClassInterface());
999     Объявляет — FString ClassNameString = ActualAnimClass ? ActualAnimClass->GetName() : FString("Unavailable");
1000     Если (IsInGameThread())
1003       Вызывает FMessageLog("AnimBlueprintLog").Warning(FText::Format(LOCTEXT("AnimInstance_SlotNode", "SLOTNODE: '{0}' in animation instance class {1} already exists. Remove duplicates from the animation graph for this class."), FText::FromString(SlotNodeName.ToString()), FText::FromString(ClassNameString)))
1005     Иначе
1007       Вызывает UE_LOGF(LogAnimation, Warning, "SLOTNODE: '%ls' in animation instance class %ls already exists. Remove duplicates from the animation graph for this class.", *SlotNodeName.ToString(), *ClassNameString)
1010   Завершает вызов без значения
1013 Объявляет — int32 SlotIndex = SlotWeightTracker[0].Num();
1015 Вызывает SlotNameToTrackerIndex.Add(SlotNodeName, SlotIndex)
1016 Вызывает SlotWeightTracker[0].Add(FMontageActiveSlotTracker())
1017 Вызывает SlotWeightTracker[1].Add(FMontageActiveSlotTracker())
```

<a id="sym-1313847"></a>

## FAnimInstanceProxy::UpdateSlotNodeWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1020 · function

```
void FAnimInstanceProxy::UpdateSlotNodeWeight(const FName & SlotNodeName,float InMontageLocalWeight,float InNodeGlobalWeight)
```

AST · строки 1020–1032

```
1022 Объявляет — const int32* TrackerIndexPtr = SlotNameToTrackerIndex.Find(SlotNodeName);
1023 Если (TrackerIndexPtr)
1025   Объявляет — FMontageActiveSlotTracker& Tracker = SlotWeightTracker[GetBufferWriteIndex()][*TrackerIndexPtr];
1026   Записывает в Tracker.MontageLocalWeight значение InMontageLocalWeight
1027   Записывает в Tracker.NodeGlobalWeight значение InNodeGlobalWeight
1030   Записывает в Tracker.bIsRelevantThisTick значение Tracker.bIsRelevantThisTick || FAnimWeight::IsRelevant(InMontageLocalWeight)
```

<a id="sym-1313848"></a>

## FAnimInstanceProxy::GetSlotInertializationRequest

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1034 · function

```
bool FAnimInstanceProxy::GetSlotInertializationRequest(const FName & SlotName,UE::Anim::FSlotInertializationRequest & OutRequest)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1034–1037

```
1036 Возвращает false
```

<a id="sym-1313849"></a>

## FAnimInstanceProxy::GetSlotInertializationRequestData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1039 · function

```
bool FAnimInstanceProxy::GetSlotInertializationRequestData(const FName & SlotName,FInertializationRequest & OutRequest)
```

AST · строки 1039–1049

```
1041 Объявляет — const FName GroupName = Skeleton ? Skeleton->GetSlotGroupName(SlotName) : NAME_None;
1042 Если (const FInertializationRequest* FoundRequest = GetSlotGroupInertializationRequestDataMap().Find(GroupName))
1044   Записывает в OutRequest значение *FoundRequest
1045   Возвращает true
1048 Возвращает false
```

<a id="sym-1313850"></a>

## FAnimInstanceProxy::ClearSlotNodeWeights

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1051 · function

```
void FAnimInstanceProxy::ClearSlotNodeWeights()
```

AST · строки 1051–1061

```
1053 Объявляет — TArray<FMontageActiveSlotTracker>& SlotWeightTracker_Read = SlotWeightTracker[GetBufferReadIndex()];
1054 Объявляет — TArray<FMontageActiveSlotTracker>& SlotWeightTracker_Write = SlotWeightTracker[GetBufferWriteIndex()];
1056 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < SlotWeightTracker_Write.Num(); TrackerIndex++)
1058   Записывает в SlotWeightTracker_Write[TrackerIndex] значение FMontageActiveSlotTracker()
1059   Записывает в SlotWeightTracker_Write[TrackerIndex].bWasRelevantOnPreviousTick значение SlotWeightTracker_Read[TrackerIndex].bIsRelevantThisTick
```

<a id="sym-1313851"></a>

## FAnimInstanceProxy::IsSlotNodeRelevantForNotifies

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1063 · function

```
bool FAnimInstanceProxy::IsSlotNodeRelevantForNotifies(const FName & SlotNodeName) const
```

AST · строки 1063–1073

```
1065 Объявляет — const int32* TrackerIndexPtr = SlotNameToTrackerIndex.Find(SlotNodeName);
1066 Если (TrackerIndexPtr)
1068   Объявляет — const FMontageActiveSlotTracker& Tracker = SlotWeightTracker[GetBufferReadIndex()][*TrackerIndexPtr];
1069   Возвращает (Tracker.bIsRelevantThisTick || Tracker.bWasRelevantOnPreviousTick)
1072 Возвращает false
```

<a id="sym-1313852"></a>

## FAnimInstanceProxy::GetSlotNodeGlobalWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1075 · function

```
float FAnimInstanceProxy::GetSlotNodeGlobalWeight(const FName & SlotNodeName) const
```

AST · строки 1075–1085

```
1077 Объявляет — const int32* TrackerIndexPtr = SlotNameToTrackerIndex.Find(SlotNodeName);
1078 Если (TrackerIndexPtr)
1080   Объявляет — const FMontageActiveSlotTracker& Tracker = SlotWeightTracker[GetBufferReadIndex()][*TrackerIndexPtr];
1081   Возвращает Tracker.NodeGlobalWeight
1084 Возвращает 0.f
```

<a id="sym-1313853"></a>

## FAnimInstanceProxy::GetSlotMontageGlobalWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1087 · function

```
float FAnimInstanceProxy::GetSlotMontageGlobalWeight(const FName & SlotNodeName) const
```

AST · строки 1087–1097

```
1089 Объявляет — const int32* TrackerIndexPtr = SlotNameToTrackerIndex.Find(SlotNodeName);
1090 Если (TrackerIndexPtr)
1092   Объявляет — const FMontageActiveSlotTracker& Tracker = SlotWeightTracker[GetBufferReadIndex()][*TrackerIndexPtr];
1093   Возвращает Tracker.MontageLocalWeight * Tracker.NodeGlobalWeight
1096 Возвращает 0.f
```

<a id="sym-1313854"></a>

## FAnimInstanceProxy::GetSlotMontageLocalWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1099 · function

```
float FAnimInstanceProxy::GetSlotMontageLocalWeight(const FName & SlotNodeName) const
```

AST · строки 1099–1109

```
1101 Объявляет — const int32* TrackerIndexPtr = SlotNameToTrackerIndex.Find(SlotNodeName);
1102 Если (TrackerIndexPtr)
1104   Объявляет — const FMontageActiveSlotTracker& Tracker = SlotWeightTracker[GetBufferReadIndex()][*TrackerIndexPtr];
1105   Возвращает Tracker.MontageLocalWeight
1108 Возвращает 0.f
```

<a id="sym-1313855"></a>

## FAnimInstanceProxy::CalcSlotMontageLocalWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1111 · function

```
float FAnimInstanceProxy::CalcSlotMontageLocalWeight(const FName & SlotNodeName) const
```

AST · строки 1111–1117

```
1113 Объявляет — float out_SlotNodeLocalWeight, out_SourceWeight, out_TotalNodeWeight;
1114 Вызывает GetSlotWeight(SlotNodeName, out_SlotNodeLocalWeight, out_SourceWeight, out_TotalNodeWeight)
1116 Возвращает out_SlotNodeLocalWeight
```

<a id="sym-1313856"></a>

## FAnimInstanceProxy::GetCheckedNodeFromIndexUntyped

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1119 · function

```
const FAnimNode_Base * FAnimInstanceProxy::GetCheckedNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType) const
```

AST · строки 1119–1149

```
1121 Объявляет — const FAnimNode_Base* NodePtr = nullptr;
1122 Если (AnimClassInterface)
1124   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
1125   Объявляет — const int32 InstanceIdx = AnimNodeProperties.Num() - 1 - NodeIdx;
1127   Если (AnimNodeProperties.IsValidIndex(InstanceIdx))
1129     Объявляет — FStructProperty* NodeProperty = AnimNodeProperties[InstanceIdx];
1131     Если (NodeProperty->Struct->IsChildOf(RequiredStructType))
1133       Записывает в NodePtr значение NodeProperty->ContainerPtrToValuePtr<FAnimNode_Base>(AnimInstanceObject)
1135     Иначе
1137       Вызывает checkfSlow(false, TEXT("Requested a node of type %s but found node of type %s"), *RequiredStructType->GetName(), *NodeProperty->Struct->GetName())
1140   Иначе
1142     Вызывает checkfSlow(false, TEXT("Requested node of type %s at index %d/%d, index out of bounds."), *RequiredStructType->GetName(), NodeIdx, InstanceIdx)
1146 Вызывает checkfSlow(NodePtr, TEXT("Requested node at index %d not found!"), NodeIdx)
1148 Возвращает NodePtr
```

<a id="sym-1313857"></a>

## FAnimInstanceProxy::GetCheckedMutableNodeFromIndexUntyped

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1151 · function

```
FAnimNode_Base * FAnimInstanceProxy::GetCheckedMutableNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType)
```

AST · строки 1151–1154

```
1153 Возвращает const_cast<FAnimNode_Base*>(GetCheckedNodeFromIndexUntyped(NodeIdx, RequiredStructType))
```

<a id="sym-1313858"></a>

## FAnimInstanceProxy::GetNodeFromIndexUntyped

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1156 · function

```
const FAnimNode_Base * FAnimInstanceProxy::GetNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType) const
```

AST · строки 1156–1176

```
1158 Объявляет — const FAnimNode_Base* NodePtr = nullptr;
1159 Если (AnimClassInterface)
1161   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
1162   Объявляет — const int32 InstanceIdx = AnimNodeProperties.Num() - 1 - NodeIdx;
1164   Если (AnimNodeProperties.IsValidIndex(InstanceIdx))
1166     Объявляет — FStructProperty* NodeProperty = AnimNodeProperties[InstanceIdx];
1168     Если (NodeProperty->Struct->IsChildOf(RequiredStructType))
1170       Записывает в NodePtr значение NodeProperty->ContainerPtrToValuePtr<FAnimNode_Base>(AnimInstanceObject)
1175 Возвращает NodePtr
```

<a id="sym-1313859"></a>

## FAnimInstanceProxy::GetMutableNodeFromIndexUntyped

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1178 · function

```
FAnimNode_Base * FAnimInstanceProxy::GetMutableNodeFromIndexUntyped(int32 NodeIdx,UScriptStruct * RequiredStructType)
```

AST · строки 1178–1181

```
1180 Возвращает const_cast<FAnimNode_Base*>(GetNodeFromIndexUntyped(NodeIdx, RequiredStructType))
```

<a id="sym-1313860"></a>

## FAnimInstanceProxy::RecalcRequiredBones

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1183 · function

```
void FAnimInstanceProxy::RecalcRequiredBones(USkeletalMeshComponent * Component,UObject * Asset)
```

AST с фрагментами · строки 1183–1211

```
1185 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1188 Записывает в RequiredBones значение Component->GetSharedRequiredBones()
1191 Если (!RequiredBones->IsValid())
1193   Вызывает RequiredBones->InitializeTo(Component->RequiredBones, Component->GetCurveFilterSettings(), *Asset)
1197   Вызывает RequiredBones->SetRefPoseOverride(Component->GetRefPoseOverride())
1201 Если (DefaultLinkedInstanceInputNode)
1203   Вызывает DefaultLinkedInstanceInputNode->CachedInputPose.SetBoneContainer(RequiredBones.Get())
1206   Записывает в DefaultLinkedInstanceInputNode->bIsCachedInputPoseInitialized значение false
1210 Записывает в bBoneCachesInvalidated значение true
```

<a id="sym-1313861"></a>

## FAnimInstanceProxy::RecalcRequiredCurves

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1213 · function

```
void FAnimInstanceProxy::RecalcRequiredCurves(const UE::Anim::FCurveFilterSettings & CurveFilterSettings)
```

AST с фрагментами · строки 1213–1219

```
1215 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1217 Вызывает RequiredBones->CacheRequiredAnimCurves(CurveFilterSettings)
1218 Записывает в bBoneCachesInvalidated значение true
```

<a id="sym-1313862"></a>

## FAnimInstanceProxy::RecalcRequiredCurves

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1221 · function

```
void FAnimInstanceProxy::RecalcRequiredCurves(const FCurveEvaluationOption & CurveEvalOption)
```

AST с фрагментами · строки 1221–1229

```
1223 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() PRAGMA_DISABLE_DEPRECATION_WARNINGS
1226 Вызывает RequiredBones->CacheRequiredAnimCurveUids(CurveEvalOption)
1227 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bBoneCachesInvalidated = true;
```

<a id="sym-1313863"></a>

## FAnimInstanceProxy::UpdateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1231 · function

```
void FAnimInstanceProxy::UpdateAnimation()
```

AST с фрагментами · строки 1231–1268

```
1233 Вызывает LLM_SCOPE(ELLMTag::Animation)
1234 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1236 Объявляет — FMemMark Mark(FMemStack::Get());
1237 Объявляет — FAnimationUpdateSharedContext SharedContext;
1238 Объявляет — FAnimationUpdateContext Context(this, CurrentDeltaSeconds, &SharedContext);
1239 Вызывает UE_LOG_CONTEXT("AnimBlueprint", FTopLevelAssetPath(GetAnimInstanceObject() ? GetAnimInstanceObject()->GetClass() : nullptr))
1241 Если (AnimClassInterface && AnimClassInterface->GetAnimBlueprintFunctions().Num() > 0)
1243   Вызывает Context.SetNodeId(AnimClassInterface->GetAnimBlueprintFunctions()[0].OutputPoseNodeIndex)
1246 Вызывает UpdateAnimation_WithRoot(Context, RootNode, NAME_AnimGraph)
1249 Вызывает Sync.TickAssetPlayerInstances(*this, CurrentDeltaSeconds)
1252 Ветка препроцессора — #if ANIM_TRACE_ENABLED
1254   Перебор — for (const TTuple<FName, FAnimGroupInstance>& TickRecordGroup : Sync.GetSyncGroupMapRead())
1256     Перебор — for (const FAnimTickRecord& TickRecord : TickRecordGroup.Value.ActivePlayers)
1258       Вызывает TRACE_ANIM_TICK_RECORD(Context, TickRecord)
1262   Перебор — for (const FAnimTickRecord& TickRecord : Sync.GetUngroupedActivePlayersRead())
1264     Вызывает TRACE_ANIM_TICK_RECORD(Context, TickRecord)
```

<a id="sym-1313864"></a>

## FAnimInstanceProxy::UpdateAnimation_WithRoot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1270 · function

```
void FAnimInstanceProxy::UpdateAnimation_WithRoot(const FAnimationUpdateContext & InContext,FAnimNode_Base * InRootNode,FName InLayerName)
```

AST с фрагментами · строки 1270–1402

```
1272 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1274 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(ProxyUpdateAnimation, !IsInGameThread())
1275 Объявляет — FScopeCycleCounterUObject AnimScope(bUpdatingRoot ? nullptr : GetAnimInstanceObject());
1278 Ветка препроцессора — #if DO_CHECK
1279   Вызывает ensureMsgf(CastChecked<UAnimInstance>(GetAnimInstanceObject())->IsUpdateAnimationEnabled(), TEXT("Updating AnimInstance with UpdateAnimation disabled: %s"), *CastChecked<UAnimInstance>(GetAnimInstanceObject())->GetName())
1281 Если (!CastChecked<UAnimInstance>(GetAnimInstanceObject())->IsUpdateAnimationEnabled())
1283   Завершает вызов без значения
1286 Если (InRootNode == RootNode)
1288   Если (bInitializeSubsystems && AnimClassInterface)
1290     Вызывает AnimClassInterface->ForEachSubsystem(GetAnimInstanceObject(), [this](const FAnimSubsystemInstanceContext& InContext) { InContext.SubsystemInstance.Initialize_WorkerThread(); return EAnimSubsystemEnumeration::Continue; })
1295     Записывает в bInitializeSubsystems значение false
1298   Если (bDeferRootNodeInitialization)
1300     Вызывает InitializeRootNode_WithRoot(RootNode)
1302     Если (AnimClassInterface)
1305       Перебор — for(const FStructProperty* LayerNodeProperty : AnimClassInterface->GetLinkedAnimLayerNodeProperties())
1307         Если (FAnimNode_LinkedAnimLayer* LayerNode = LayerNodeProperty->ContainerPtrToValuePtr<FAnimNode_LinkedAnimLayer>(AnimInstanceObject))
1309           Если (UAnimInstance* LinkedInstance = LayerNode->GetTargetInstance<UAnimInstance>())
1311             Объявляет — FAnimationInitializeContext InitContext(this);
1312             Вызывает LayerNode->InitializeSubGraph_AnyThread(InitContext)
1313             Объявляет — FAnimationCacheBonesContext CacheBonesContext(this);
1314             Вызывает LayerNode->CacheBonesSubGraph_AnyThread(CacheBonesContext)
1320     Записывает в bDeferRootNodeInitialization значение false
1324   Вызывает CacheBones()
1326 Иначе
1328   Вызывает CacheBones_WithRoot(InRootNode)
1332 Если (!bUpdatingRoot)
1336   Если (FrameCounterForUpdate != GFrameCounter)
1338     Если (AnimClassInterface)
1340       Вызывает AnimClassInterface->ForEachSubsystem(GetAnimInstanceObject(), [this](const FAnimSubsystemInstanceContext& InContext) { FAnimSubsystemParallelUpdateContext Context(InContext, *this, CurrentDeltaSeconds); InContext.Subsystem.OnPreUpdate_WorkerThread(Context); return EAnimSubsystemEnumeration::Continue; })
1349     Вызывает SCOPE_CYCLE_COUNTER(STAT_NativeThreadSafeUpdateAnimation)
1350     Вызывает CastChecked<UAnimInstance>(GetAnimInstanceObject())->NativeThreadSafeUpdateAnimation(CurrentDeltaSeconds)
1354     Вызывает SCOPE_CYCLE_COUNTER(STAT_BlueprintUpdateAnimation)
1355     Вызывает CastChecked<UAnimInstance>(GetAnimInstanceObject())->BlueprintThreadSafeUpdateAnimation(CurrentDeltaSeconds)
1359     Вызывает SCOPE_CYCLE_COUNTER(STAT_NativeUpdateAnimation)
1360     Вызывает Update(CurrentDeltaSeconds)
1363     Если (AnimClassInterface)
1365       Вызывает AnimClassInterface->ForEachSubsystem(GetAnimInstanceObject(), [this](const FAnimSubsystemInstanceContext& InContext) { FAnimSubsystemParallelUpdateContext Context(InContext, *this, CurrentDeltaSeconds); InContext.Subsystem.OnPostUpdate_WorkerThread(Context); return EAnimSubsystemEnumeration::Continue; })
1373     Записывает в FrameCounterForUpdate значение GFrameCounter
1381 Объявляет — TGuardValue<bool> ScopeGuard(bUpdatingRoot, true);
1386 Объявляет — const bool bEnableSyncScope = GetAnimInstanceObject() == GetSkelMeshComponent()->GetAnimInstance() || GetAnimInstanceObject() == GetSkelMeshComponent()->GetPostProcessInstance() || InContext.GetMessage<UE::Anim::FAnimSyncGroupScope>() == nullptr;
1389 Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimSyncGroupScope> Message(bEnableSyncScope, InContext, InContext);
1392 Если (InRootNode == RootNode)
1395   Вызывает UpdateAnimationNode(InContext)
1397 Иначе
1399   Вызывает UpdateAnimationNode_WithRoot(InContext, InRootNode, InLayerName)
```

<a id="sym-1313865"></a>

## FAnimInstanceProxy::UpdateAnimation_WithRoot::__anon280ee6230202

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1291 · function

```
FAnimInstanceProxy::UpdateAnimation_WithRoot::__anon280ee6230202(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 1291–1294

```
1290 Захват лямбды — [this]
1292 Вызывает InContext.SubsystemInstance.Initialize_WorkerThread()
1293 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1313866"></a>

## FAnimInstanceProxy::UpdateAnimation_WithRoot::__anon280ee6230302

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1341 · function

```
FAnimInstanceProxy::UpdateAnimation_WithRoot::__anon280ee6230302(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 1341–1345

```
1340 Захват лямбды — [this]
1342 Объявляет — FAnimSubsystemParallelUpdateContext Context(InContext, *this, CurrentDeltaSeconds);
1343 Вызывает InContext.Subsystem.OnPreUpdate_WorkerThread(Context)
1344 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1313867"></a>

## FAnimInstanceProxy::UpdateAnimation_WithRoot::__anon280ee6230402

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1366 · function

```
FAnimInstanceProxy::UpdateAnimation_WithRoot::__anon280ee6230402(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 1366–1370

```
1365 Захват лямбды — [this]
1367 Объявляет — FAnimSubsystemParallelUpdateContext Context(InContext, *this, CurrentDeltaSeconds);
1368 Вызывает InContext.Subsystem.OnPostUpdate_WorkerThread(Context)
1369 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1313868"></a>

## FAnimInstanceProxy::PreEvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1404 · function

```
void FAnimInstanceProxy::PreEvaluateAnimation(UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 1404–1423

```
1406 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1408 Вызывает InitializeObjects(InAnimInstance)
1413 Если (SkeletalMeshComponent && SkeletalMeshComponent->IsPlayingRootMotion())
1415   Записывает в ComponentTransform значение SkeletalMeshComponent->GetComponentTransform()
1416   Записывает в ComponentRelativeTransform значение SkeletalMeshComponent->GetRelativeTransform()
1417   Записывает в ActorTransform значение SkeletalMeshComponent->GetOwner() ? SkeletalMeshComponent->GetOwner()->GetActorTransform() : FTransform::Identity
1420 Ветка препроцессора — #if ENABLE_ANIM_LOGGING
1421   Вызывает LoggedMessagesMap.FindOrAdd(NAME_Evaluate).Reset()
```

<a id="sym-1313869"></a>

## FAnimInstanceProxy::EvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1425 · function

```
void FAnimInstanceProxy::EvaluateAnimation(FPoseContext & Output)
```

Передаёт управление EvaluateAnimation_WithRoot с аргументами Output, RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 1425–1428

```
1427 Вызывает EvaluateAnimation_WithRoot(Output, RootNode)
```

<a id="sym-1313870"></a>

## FAnimInstanceProxy::EvaluateAnimation_WithRoot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1430 · function

```
void FAnimInstanceProxy::EvaluateAnimation_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

AST с фрагментами · строки 1430–1452

```
1432 Вызывает TRACE_SCOPED_ANIM_GRAPH(Output)
1433 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1435 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(EvaluateAnimInstance, !IsInGameThread())
1437 Если (InRootNode == RootNode)
1440   Вызывает CacheBones()
1442 Иначе
1444   Вызывает CacheBones_WithRoot(InRootNode)
1448 Если (!Evaluate_WithRoot(Output, InRootNode))
1450   Вызывает EvaluateAnimationNode_WithRoot(Output, InRootNode)
```

<a id="sym-1313871"></a>

## FAnimInstanceProxy::CacheBones

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1454 · function

```
void FAnimInstanceProxy::CacheBones()
```

AST с фрагментами · строки 1454–1481

```
1456 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
1458 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1461 Если (bBoneCachesInvalidated && RootNode)
1463   Операция — CacheBonesRecursionCounter++
1465   Вызывает CachedBonesCounter.Increment()
1466   Объявляет — FAnimationCacheBonesContext Context(this);
1468   Вызывает TRACE_SCOPED_ANIM_GRAPH(Context)
1470   Вызывает RootNode->CacheBones_AnyThread(Context)
1472   Операция — CacheBonesRecursionCounter--
1474   Вызывает check(CacheBonesRecursionCounter >= 0)
1476   Если (CacheBonesRecursionCounter == 0)
1478     Записывает в bBoneCachesInvalidated значение false
```

<a id="sym-1313872"></a>

## FAnimInstanceProxy::CacheBones_WithRoot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1483 · function

```
void FAnimInstanceProxy::CacheBones_WithRoot(FAnimNode_Base * InRootNode)
```

AST · строки 1483–1508

```
1485 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
1488 Если (bBoneCachesInvalidated && InRootNode)
1490   Операция — CacheBonesRecursionCounter++
1492   Если (InRootNode == RootNode)
1494     Вызывает CachedBonesCounter.Increment()
1496   Объявляет — FAnimationCacheBonesContext Context(this);
1497   Вызывает InRootNode->CacheBones_AnyThread(Context)
1499   Операция — CacheBonesRecursionCounter--
1501   Вызывает check(CacheBonesRecursionCounter >= 0)
1503   Если (CacheBonesRecursionCounter == 0)
1505     Записывает в bBoneCachesInvalidated значение false
```

<a id="sym-1313873"></a>

## FAnimInstanceProxy::EvaluateAnimationNode

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1510 · function

```
void FAnimInstanceProxy::EvaluateAnimationNode(FPoseContext & Output)
```

Передаёт управление EvaluateAnimationNode_WithRoot с аргументами Output, RootNode. Сам вызов записан как отдельная инструкция.

AST · строки 1510–1513

```
1512 Вызывает EvaluateAnimationNode_WithRoot(Output, RootNode)
```

<a id="sym-1313874"></a>

## FAnimInstanceProxy::EvaluateAnimationNode_WithRoot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1515 · function

```
void FAnimInstanceProxy::EvaluateAnimationNode_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

AST · строки 1515–1541

```
1517 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
1519 Если (InRootNode != nullptr)
1521   Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(EvaluateAnimGraph, !IsInGameThread())
1522   Если (InRootNode == RootNode)
1524     Вызывает EvaluationCounter.Increment()
1526     Если (AnimClassInterface && AnimClassInterface->GetAnimBlueprintFunctions().Num() > 0)
1528       Вызывает Output.SetNodeId(INDEX_NONE)
1529       Вызывает Output.SetNodeId(AnimClassInterface->GetAnimBlueprintFunctions()[0].OutputPoseNodeIndex)
1533   Вызывает TRACE_SCOPED_ANIM_NODE(Output)
1535   Вызывает InRootNode->Evaluate_AnyThread(Output)
1537 Иначе
1539   Вызывает Output.ResetToRefPose()
```

<a id="sym-1313875"></a>

## FAnimInstanceProxy::SlotEvaluatePose

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1550 · function

```
void FAnimInstanceProxy::SlotEvaluatePose(const FName & SlotNodeName,const FCompactPose & SourcePose,const FBlendedCurve & SourceCurve,float InSourceWeight,FCompactPose & BlendedPose,FBlendedCurve & BlendedCurve,float InBlendWeight,float InTotalNodeWeight)
```

AST · строки 1550–1558

```
1552 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
1554 Объявляет — const FAnimationPoseData SourceAnimationPoseData(*const_cast<FCompactPose*>(&SourcePose), *const_cast<FBlendedCurve*>(&SourceCurve), TempAttributes);
1555 Объявляет — FAnimationPoseData BlendedAnimationPoseData(BlendedPose, BlendedCurve, TempAttributes);
1557 Вызывает SlotEvaluatePose(SlotNodeName, SourceAnimationPoseData, InSourceWeight, BlendedAnimationPoseData, InBlendWeight, InTotalNodeWeight)
```

<a id="sym-1313876"></a>

## FAnimInstanceProxy::SlotEvaluatePoseWithBlendProfiles

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1560 · function

```
void FAnimInstanceProxy::SlotEvaluatePoseWithBlendProfiles(const FName & SlotNodeName,const FAnimationPoseData & SourceAnimationPoseData,float InSourceWeight,FAnimationPoseData & OutBlendedAnimationPoseData,float InBlendWeight)
```

AST · строки 1560–1883

```
1562 Объявляет — const FCompactPose& SourcePose = SourceAnimationPoseData.GetPose();
1563 Объявляет — const FBlendedCurve& SourceCurve = SourceAnimationPoseData.GetCurve();
1564 Объявляет — const UE::Anim::FStackAttributeContainer& SourceAttributes = SourceAnimationPoseData.GetAttributes();
1566 Объявляет — FCompactPose& BlendedPose = OutBlendedAnimationPoseData.GetPose();
1567 Объявляет — FBlendedCurve& BlendedCurve = OutBlendedAnimationPoseData.GetCurve();
1568 Объявляет — UE::Anim::FStackAttributeContainer& BlendedAttributes = OutBlendedAnimationPoseData.GetAttributes();
1570 Если (InBlendWeight <= ZERO_ANIMWEIGHT_THRESH)
1572   Записывает в BlendedPose значение SourcePose
1573   Записывает в BlendedCurve значение SourceCurve
1574   Записывает в BlendedAttributes значение SourceAttributes
1575   Завершает вызов без значения
1579 Объявляет — FBlendProfileScratchData& BlendProfileScratchData = FBlendProfileScratchData::Get();
1580 Объявляет — TArray<TArray<float>>& PerBoneWeights = BlendProfileScratchData.PerBoneWeights;
1581 Объявляет — TArray<float>& PerBoneWeightTotals = BlendProfileScratchData.PerBoneWeightTotals;
1582 Объявляет — TArray<float>& BoneBlendProfileScales = BlendProfileScratchData.BoneBlendProfileScales;
1583 Вызывает check(BlendProfileScratchData.IsEmpty())
1585 Объявляет — const int32 NumBones = RequiredBones->GetCompactPoseNumBones();
1586 Вызывает PerBoneWeightTotals.AddUninitialized(NumBones)
1587 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1589   Записывает в PerBoneWeightTotals[BoneIndex] значение 0.0f
1591 Вызывает PerBoneWeights.Reset(GetMontageEvaluationData().Num())
1598 Вызывает check(GetMontageEvaluationData().Num() < 255)
1599 Объявляет — TArray<FSlotEvaluationPose>& Poses = BlendProfileScratchData.Poses;
1600 Объявляет — TArray<FSlotEvaluationPose>& AdditivePoses = BlendProfileScratchData.AdditivePoses;
1601 Объявляет — TArray<uint8, TInlineAllocator<8>>& PoseIndices = BlendProfileScratchData.PoseIndices;
1602 Объявляет — TArray<uint8, TInlineAllocator<8>>& AdditivePoseIndices = BlendProfileScratchData.AdditivePoseIndices;
1603 Объявляет — TArray<float, TInlineAllocator<8>>& BlendingWeights = BlendProfileScratchData.BlendingWeights;
1604 Объявляет — TArray<const FCompactPose*, TInlineAllocator<8>>& BlendingPoses = BlendProfileScratchData.BlendingPoses;
1605 Объявляет — TArray<const FBlendedCurve*, TInlineAllocator<8>>& BlendingCurves = BlendProfileScratchData.BlendingCurves;
1606 Объявляет — TArray<const UE::Anim::FStackAttributeContainer*, TInlineAllocator<8>>& BlendingAttributes = BlendProfileScratchData.BlendingAttributes;
1609 Объявляет — int32 CurrentPoseIndex = 0;
1610 Объявляет — float NonAdditiveTotalWeight = 0.0f;
1611 Объявляет — float AdditiveTotalWeight = 0.0f;
1612 Цикл — for (int32 Index = 0; Index < GetMontageEvaluationData().Num(); ++Index)
1614   Объявляет — const FMontageEvaluationState& EvalState = GetMontageEvaluationData()[Index];
1615   Объявляет — const UAnimMontage* Montage = EvalState.Montage.Get();
1616   Если (Montage && Montage->IsValidSlot(SlotNodeName))
1618     Объявляет — const UBlendProfile* BlendProfile = EvalState.ActiveBlendProfile;
1619     Объявляет — const FAnimTrack* AnimTrack = Montage->GetAnimationData(SlotNodeName);
1620     Объявляет — const EAdditiveAnimationType AdditiveAnimType = AnimTrack->IsAdditive() ? (AnimTrack->IsRotationOffsetAdditive() ? AAT_RotationOffsetMeshSpace : AAT_LocalSpaceBase) : AAT_None;
1625     Объявляет — FSlotEvaluationPose NewPose(EvalState.BlendInfo.GetBlendedValue(), AdditiveAnimType);
1626     Вызывает NewPose.Pose.SetBoneContainer(RequiredBones.Get())
1627     Вызывает NewPose.Curve.InitFrom(*RequiredBones)
1630     Объявляет — FAnimExtractContext ExtractionContext(static_cast<double>(EvalState.MontagePosition), Montage->HasRootMotion() && RootMotionMode != ERootMotionMode::NoRootMotionExtraction, EvalState.DeltaTimeRecord);
1631     Записывает в ExtractionContext.InterpolationOverride значение InterpolationOverride
1632     Объявляет — FAnimationPoseData NewAnimationPoseData(NewPose);
1633     Вызывает AnimTrack->GetAnimationPose(NewAnimationPoseData, ExtractionContext)
1636     Объявляет — FBlendedCurve MontageCurve;
1637     Вызывает MontageCurve.InitFrom(*RequiredBones)
1638     Объявляет — const FAnimExtractContext Context(static_cast<double>(EvalState.MontagePosition));
1639     Вызывает Montage->EvaluateCurveData(MontageCurve, Context)
1640     Вызывает NewPose.Curve.Combine(MontageCurve)
1643     Если (AdditiveAnimType == AAT_None)
1645       Вызывает Poses.Add(FSlotEvaluationPose(MoveTemp(NewPose)))
1646       Вызывает PoseIndices.Add(static_cast<uint8>(CurrentPoseIndex))
1647       Обновляет NonAdditiveTotalWeight операцией += с NewPose.Weight
1649     Иначе
1651       Вызывает AdditivePoses.Add(FSlotEvaluationPose(MoveTemp(NewPose)))
1652       Вызывает AdditivePoseIndices.Add(static_cast<uint8>(CurrentPoseIndex))
1653       Обновляет AdditiveTotalWeight операцией += с NewPose.Weight
1656     Вызывает PerBoneWeights.AddDefaulted()
1657     Вызывает PerBoneWeights[CurrentPoseIndex].AddUninitialized(NumBones)
1659     Объявляет — const float PoseWeight = EvalState.BlendInfo.GetBlendedValue();
1660     Если (BlendProfile)
1662       Вызывает BlendProfile->FillBoneScalesArray(BoneBlendProfileScales, *RequiredBones)
1663       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1665         Записывает в PerBoneWeights[CurrentPoseIndex][BoneIndex] значение BlendProfile->CalculateBoneWeight(BoneBlendProfileScales[BoneIndex], BlendProfile->Mode, EvalState.BlendInfo, EvalState.BlendStartAlpha, NewPose.Weight, false)
1668     Иначе
1670       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1672         Записывает в PerBoneWeights[CurrentPoseIndex][BoneIndex] значение PoseWeight
1677     Если (AdditiveAnimType == AAT_None)
1679       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1681         Обновляет PerBoneWeightTotals[BoneIndex] операцией += с PerBoneWeights[CurrentPoseIndex][BoneIndex]
1685     Операция — CurrentPoseIndex++
1690 Объявляет — const float SourceWeight = FMath::Clamp(InSourceWeight, 0.0f, 1.0f);
1691 Объявляет — const bool bHasSourcePose = (SourceWeight > ZERO_ANIMWEIGHT_THRESH);
1692 Если (bHasSourcePose)
1694   Объявляет — const int32 SourcePoseIndex = PerBoneWeights.AddDefaulted();
1695   Вызывает PerBoneWeights[SourcePoseIndex].Reset(NumBones)
1696   Вызывает PerBoneWeights[SourcePoseIndex].AddUninitialized(NumBones)
1698   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1700     Записывает в PerBoneWeights[SourcePoseIndex][BoneIndex] значение SourceWeight
1703   Вызывает PoseIndices.Add(SourcePoseIndex)
1704   Операция — CurrentPoseIndex++
1708 Объявляет — const float NormalizeThreshold = bHasSourcePose ? (1.0f + ZERO_ANIMWEIGHT_THRESH) : ZERO_ANIMWEIGHT_THRESH;
1709 Объявляет — const int32 NumPosesToNormalize = Poses.Num();
1710 Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPosesToNormalize; ++PoseIndex)
1712   Объявляет — const int32 PoseWeightIndex = PoseIndices[PoseIndex];
1713   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1715     Объявляет — const float TotalWeight = PerBoneWeightTotals[BoneIndex];
1716     Если (TotalWeight > NormalizeThreshold)
1718       Обновляет PerBoneWeights[PoseWeightIndex][BoneIndex] операцией /= с TotalWeight
1720     Иначе
1722       Если (!bHasSourcePose)
1724         Записывает в PerBoneWeights[PoseWeightIndex][BoneIndex] значение 1.0f
1731 Если (bHasSourcePose)
1733   Объявляет — const int32 PoseWeightIndex = PoseIndices.Num() - 1;
1734   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1736     Объявляет — float OthersWeightSum = 0.0f;
1737     Цикл — for (int32 PoseIndex = 0; PoseIndex < PoseIndices.Num() - 1; ++PoseIndex)
1739       Обновляет OthersWeightSum операцией += с PerBoneWeights[PoseIndices[PoseIndex]][BoneIndex]
1742     Записывает в PerBoneWeights[PoseIndices[PoseWeightIndex]][BoneIndex] значение 1.0f - OthersWeightSum
1747 Если (NonAdditiveTotalWeight > 1.0f + ZERO_ANIMWEIGHT_THRESH)
1749   Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
1751     Обновляет Poses[PoseIndex].Weight операцией /= с NonAdditiveTotalWeight
1760 Объявляет — const int32 NumPoses = Poses.Num() + (bHasSourcePose ? 1 : 0);
1761 Вызывает BlendingPoses.AddUninitialized(NumPoses)
1762 Вызывает BlendingCurves.AddUninitialized(NumPoses)
1763 Вызывает BlendingAttributes.AddUninitialized(NumPoses)
1764 Вызывает BlendingWeights.AddUninitialized(NumPoses)
1766 Цикл — for (int32 Index = 0; Index < Poses.Num(); Index++)
1768   Записывает в BlendingPoses[Index] значение &Poses[Index].Pose
1769   Записывает в BlendingCurves[Index] значение &Poses[Index].Curve
1770   Записывает в BlendingAttributes[Index] значение &Poses[Index].Attributes
1771   Записывает в BlendingWeights[Index] значение Poses[Index].Weight
1775 Если (bHasSourcePose)
1777   Объявляет — const int32 SourceIndex = NumPoses - 1;
1778   Записывает в BlendingPoses[SourceIndex] значение &SourcePose
1779   Записывает в BlendingCurves[SourceIndex] значение &SourceCurve
1780   Записывает в BlendingAttributes[SourceIndex] значение &SourceAttributes
1781   Записывает в BlendingWeights[SourceIndex] значение (NonAdditiveTotalWeight > 1.0f + ZERO_ANIMWEIGHT_THRESH) ? SourceWeight / NonAdditiveTotalWeight : SourceWeight
1787 Если (Poses.Num() == 0)
1789   Вызывает check(AdditivePoseIndices.Num() > 0)
1790   Записывает в BlendedPose значение SourcePose
1791   Записывает в BlendedCurve значение SourceCurve
1792   Записывает в BlendedAttributes значение SourceAttributes
1794 Иначе
1797   Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
1799     Объявляет — const int32 WeightPoseIndex = PoseIndices[PoseIndex];
1800     Если (PoseIndex == 0)
1802       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1804         Объявляет — const FCompactPoseBoneIndex CompactBoneIndex(BoneIndex);
1805         Вызывает BlendTransform<ETransformBlendMode::Overwrite>( (*BlendingPoses[PoseIndex])[CompactBoneIndex], BlendedPose[CompactBoneIndex], PerBoneWeights[WeightPoseIndex][BoneIndex])
1811     Иначе
1813       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1815         Объявляет — const FCompactPoseBoneIndex CompactBoneIndex(BoneIndex);
1816         Вызывает BlendTransform<ETransformBlendMode::Accumulate>( (*BlendingPoses[PoseIndex])[CompactBoneIndex], BlendedPose[CompactBoneIndex], PerBoneWeights[WeightPoseIndex][BoneIndex])
1824   Вызывает BlendedPose.NormalizeRotations()
1828 Цикл — for (int32 PoseIndex = 0; PoseIndex < AdditivePoses.Num(); ++PoseIndex)
1830   Объявляет — FCompactPose& AdditivePose = AdditivePoses[PoseIndex].Pose;
1831   Объявляет — const int32 WeightPoseIndex = AdditivePoseIndices[PoseIndex];
1832   Если (AdditivePoses[PoseIndex].AdditiveType == AAT_RotationOffsetMeshSpace)
1834     Вызывает FAnimationRuntime::ConvertPoseToMeshRotation(BlendedPose)
1837     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1839       Объявляет — const FCompactPoseBoneIndex CompactBoneIndex(BoneIndex);
1840       Объявляет — FTransform Additive = AdditivePose[CompactBoneIndex];
1841       Вызывает FTransform::BlendFromIdentityAndAccumulate(BlendedPose[CompactBoneIndex], Additive, ScalarRegister(PerBoneWeights[WeightPoseIndex][BoneIndex]))
1844     Вызывает FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace(BlendedPose)
1846   Иначе
1848     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
1850       Объявляет — const FCompactPoseBoneIndex CompactBoneIndex(BoneIndex);
1851       Объявляет — FTransform Additive = AdditivePose[CompactBoneIndex];
1852       Вызывает FTransform::BlendFromIdentityAndAccumulate(BlendedPose[CompactBoneIndex], Additive, ScalarRegister(PerBoneWeights[WeightPoseIndex][BoneIndex]))
1856   Вызывает BlendedPose.NormalizeRotations()
1863 Если (BlendingCurves.Num() > 0)
1865   Вызывает BlendCurves(BlendingCurves, BlendingWeights, OutBlendedAnimationPoseData.GetCurve())
1868 Если (BlendingAttributes.Num() > 0)
1870   Вызывает UE::Anim::Attributes::BlendAttributes(BlendingAttributes, BlendingWeights, OutBlendedAnimationPoseData.GetAttributes())
1874 Цикл — for (int32 PoseIndex = 0; PoseIndex < AdditivePoses.Num(); ++PoseIndex)
1876   Объявляет — FSlotEvaluationPose& AdditivePose = AdditivePoses[PoseIndex];
1877   Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(AdditivePose);
1878   Вызывает OutBlendedAnimationPoseData.GetCurve().Accumulate(AdditiveAnimationPoseData.GetCurve(), AdditivePose.Weight)
1879   Вызывает UE::Anim::Attributes::AccumulateAttributes(AdditiveAnimationPoseData.GetAttributes(), OutBlendedAnimationPoseData.GetAttributes(), AdditivePose.Weight, AdditivePose.AdditiveType)
1882 Вызывает BlendProfileScratchData.Reset()
```

<a id="sym-1313877"></a>

## FAnimInstanceProxy::SlotEvaluatePose

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 1885 · function

```
void FAnimInstanceProxy::SlotEvaluatePose(const FName & SlotNodeName,const FAnimationPoseData & SourceAnimationPoseData,float InSourceWeight,FAnimationPoseData & OutBlendedAnimationPoseData,float InBlendWeight,float InTotalNodeWeight)
```

AST · строки 1885–2098

```
1887 Объявляет — const FCompactPose& SourcePose = SourceAnimationPoseData.GetPose();
1888 Объявляет — const FBlendedCurve& SourceCurve = SourceAnimationPoseData.GetCurve();
1889 Объявляет — const UE::Anim::FStackAttributeContainer& SourceAttributes = SourceAnimationPoseData.GetAttributes();
1891 Объявляет — FCompactPose& BlendedPose = OutBlendedAnimationPoseData.GetPose();
1892 Объявляет — FBlendedCurve& BlendedCurve = OutBlendedAnimationPoseData.GetCurve();
1893 Объявляет — UE::Anim::FStackAttributeContainer& BlendedAttributes = OutBlendedAnimationPoseData.GetAttributes();
1898 Если (InBlendWeight <= ZERO_ANIMWEIGHT_THRESH)
1900   Записывает в BlendedPose значение SourcePose
1901   Записывает в BlendedCurve значение SourceCurve
1902   Записывает в BlendedAttributes значение SourceAttributes
1903   Завершает вызов без значения
1907 Перебор — for (const FMontageEvaluationState& EvalState : GetMontageEvaluationData())
1909   Если (EvalState.Montage.IsValid() && EvalState.ActiveBlendProfile && EvalState.Montage->IsValidSlot(SlotNodeName))
1911     Вызывает SlotEvaluatePoseWithBlendProfiles(SlotNodeName, SourceAnimationPoseData, InSourceWeight, OutBlendedAnimationPoseData, InBlendWeight)
1912     Завершает вызов без значения
1917 Объявляет — FBlendProfileScratchData& BlendProfileScratchData = FBlendProfileScratchData::Get();
1918 Объявляет — TArray<FSlotEvaluationPose>& AdditivePoses = BlendProfileScratchData.Poses;
1919 Объявляет — TArray<FSlotEvaluationPose>& NonAdditivePoses = BlendProfileScratchData.AdditivePoses;
1920 Объявляет — TArray<float, TInlineAllocator<8>>& BlendingWeights = BlendProfileScratchData.BlendingWeights;
1921 Объявляет — TArray<const FCompactPose*, TInlineAllocator<8>>& BlendingPoses = BlendProfileScratchData.BlendingPoses;
1922 Объявляет — TArray<const FBlendedCurve*, TInlineAllocator<8>>& BlendingCurves = BlendProfileScratchData.BlendingCurves;
1923 Объявляет — TArray<const UE::Anim::FStackAttributeContainer*, TInlineAllocator<8>>& BlendingAttributes = BlendProfileScratchData.BlendingAttributes;
1924 Вызывает check(BlendProfileScratchData.IsEmpty())
1927 Ветка препроцессора — #if DEBUG_MONTAGEINSTANCE_WEIGHT
1928   Объявляет — float TotalWeight = 0.f;
1930 Перебор — for (const FMontageEvaluationState& EvalState : GetMontageEvaluationData())
1935   Если (!EvalState.Montage.IsValid())
1937     Записывает в BlendedPose значение SourcePose
1938     Записывает в BlendedCurve значение SourceCurve
1939     Записывает в BlendedAttributes значение SourceAttributes
1941     Вызывает BlendProfileScratchData.Reset()
1942     Завершает вызов без значения
1945   Объявляет — const UAnimMontage* const Montage = EvalState.Montage.Get();
1946   Если (Montage->IsValidSlot(SlotNodeName))
1948     Объявляет — FAnimTrack const* const AnimTrack = Montage->GetAnimationData(SlotNodeName);
1951     Объявляет — EAdditiveAnimationType const AdditiveAnimType = AnimTrack->IsAdditive() ? (AnimTrack->IsRotationOffsetAdditive() ? AAT_RotationOffsetMeshSpace : AAT_LocalSpaceBase) : AAT_None;
1955     Объявляет — const float MontageWeight = EvalState.BlendInfo.GetBlendedValue();
1956     Объявляет — FSlotEvaluationPose NewPose(MontageWeight, AdditiveAnimType);
1959     Вызывает NewPose.Pose.SetBoneContainer(RequiredBones.Get())
1960     Вызывает NewPose.Curve.InitFrom(*RequiredBones)
1963     Объявляет — FAnimExtractContext ExtractionContext(static_cast<double>(EvalState.MontagePosition), Montage->HasRootMotion() && RootMotionMode != ERootMotionMode::NoRootMotionExtraction, EvalState.DeltaTimeRecord);
1964     Записывает в ExtractionContext.InterpolationOverride значение InterpolationOverride
1966     Объявляет — FAnimationPoseData NewAnimationPoseData(NewPose);
1967     Вызывает AnimTrack->GetAnimationPose(NewAnimationPoseData, ExtractionContext)
1970     Объявляет — FBlendedCurve MontageCurve;
1971     Вызывает MontageCurve.InitFrom(*RequiredBones)
1972     Вызывает Montage->EvaluateCurveData(MontageCurve, ExtractionContext)
1973     Вызывает NewPose.Curve.Combine(MontageCurve)
1975     Ветка препроцессора — #if DEBUG_MONTAGEINSTANCE_WEIGHT
1976       Обновляет TotalWeight операцией += с MontageWeight
1979     Если (AdditiveAnimType == AAT_None)
1981       Вызывает NonAdditivePoses.Add(FSlotEvaluationPose(MoveTemp(NewPose)))
1983     Иначе
1985       Вызывает AdditivePoses.Add(FSlotEvaluationPose(MoveTemp(NewPose)))
1988     Ветка препроцессора — #if ANIM_TRACE_ENABLED
1989       Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel))
1991         Объявляет — FAnimationBaseContext Context;
1992         Записывает в Context.AnimInstanceProxy значение this
1994         Объявляет — const float ClampedTime = FMath::Clamp(ExtractionContext.CurrentTime, 0.f, AnimTrack->GetLength());
1996         Если (const FAnimSegment* const AnimSegment = AnimTrack->GetSegmentAtTime(ClampedTime))
1998           Объявляет — float CurrentTime = 0;
1999           Объявляет — FAnimTickRecord TickRecord;
2000           Записывает в TickRecord.SourceAsset значение AnimSegment->GetAnimationData(ClampedTime, CurrentTime)
2001           Записывает в TickRecord.PlayRateMultiplier значение AnimSegment->AnimPlayRate
2002           Записывает в TickRecord.TimeAccumulator значение &CurrentTime
2003           Записывает в TickRecord.DeltaTimeRecord значение &ExtractionContext.DeltaTimeRecord
2004           Записывает в TickRecord.EffectiveBlendWeight значение MontageWeight
2005           Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
2007           Вызывает TRACE_ANIM_TICK_RECORD(Context, TickRecord)
2016 Объявляет — float const SourceWeight = FMath::Clamp<float>(InSourceWeight, 0.f, 1.f);
2018 Ветка препроцессора — #if DEBUG_MONTAGEINSTANCE_WEIGHT
2019   Вызывает ensure (FMath::IsNearlyEqual(InTotalNodeWeight, TotalWeight, UE_KINDA_SMALL_NUMBER))
2021 Вызывает ensure (InTotalNodeWeight > ZERO_ANIMWEIGHT_THRESH)
2022 Если (InTotalNodeWeight > (1.f + ZERO_ANIMWEIGHT_THRESH))
2025   Цикл — for (int32 Index = 0; Index < AdditivePoses.Num(); Index++)
2027     Обновляет AdditivePoses[Index].Weight операцией /= с InTotalNodeWeight
2030   Цикл — for (int32 Index = 0; Index < NonAdditivePoses.Num(); Index++)
2032     Обновляет NonAdditivePoses[Index].Weight операцией /= с InTotalNodeWeight
2037 Вызывает ensure((AdditivePoses.Num() > 0) || (NonAdditivePoses.Num() > 0))
2042 Если (NonAdditivePoses.Num() == 0)
2045   Если (InSourceWeight > ZERO_ANIMWEIGHT_THRESH)
2047     Записывает в BlendedPose значение SourcePose
2048     Записывает в BlendedCurve значение SourceCurve
2049     Записывает в BlendedAttributes значение SourceAttributes
2051   Иначе
2053     Вызывает BlendedPose.ResetToRefPose()
2056 Иначе
2058   Объявляет — const int32 NumPoses = NonAdditivePoses.Num() + ((SourceWeight > ZERO_ANIMWEIGHT_THRESH) ? 1 : 0);
2059   Вызывает BlendingPoses.AddUninitialized(NumPoses)
2060   Вызывает BlendingWeights.AddUninitialized(NumPoses)
2061   Вызывает BlendingCurves.AddUninitialized(NumPoses)
2062   Вызывает BlendingAttributes.AddUninitialized(NumPoses)
2064   Цикл — for (int32 Index = 0; Index < NonAdditivePoses.Num(); Index++)
2066     Записывает в BlendingPoses[Index] значение &NonAdditivePoses[Index].Pose
2067     Записывает в BlendingCurves[Index] значение &NonAdditivePoses[Index].Curve
2068     Записывает в BlendingAttributes[Index] значение &NonAdditivePoses[Index].Attributes
2069     Записывает в BlendingWeights[Index] значение NonAdditivePoses[Index].Weight
2072   Если (SourceWeight > ZERO_ANIMWEIGHT_THRESH)
2074     Объявляет — const int32 SourceIndex = NumPoses - 1;
2075     Записывает в BlendingPoses[SourceIndex] значение &SourcePose
2076     Записывает в BlendingCurves[SourceIndex] значение &SourceCurve
2077     Записывает в BlendingAttributes[SourceIndex] значение &SourceAttributes
2078     Записывает в BlendingWeights[SourceIndex] значение SourceWeight
2082   Вызывает FAnimationRuntime::BlendPosesTogetherIndirect(BlendingPoses, BlendingCurves, BlendingAttributes, BlendingWeights, OutBlendedAnimationPoseData)
2087 Если (AdditivePoses.Num() > 0)
2089   Цикл — for (int32 Index = 0; Index < AdditivePoses.Num(); Index++)
2091     Объявляет — FSlotEvaluationPose& AdditivePose = AdditivePoses[Index];
2092     Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(AdditivePose);
2093     Вызывает FAnimationRuntime::AccumulateAdditivePose(OutBlendedAnimationPoseData, AdditiveAnimationPoseData, AdditivePose.Weight, AdditivePose.AdditiveType)
2097 Вызывает BlendProfileScratchData.Reset()
```

<a id="sym-1313878"></a>

## FAnimInstanceProxy::GetSlotWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2103 · function

```
void FAnimInstanceProxy::GetSlotWeight(const FName & SlotNodeName,float & out_SlotNodeWeight,float & out_SourceWeight,float & out_TotalNodeWeight) const
```

AST с фрагментами · строки 2103–2171

```
2106 Объявляет — float NewSlotNodeWeight = 0.f;
2109 Объявляет — float NonAdditiveTotalWeight = 0.f;
2111 Ветка препроцессора — #if DEBUGMONTAGEWEIGHT
2112   Объявляет — float TotalDesiredWeight = 0.f;
2116 Перебор — for (const FMontageEvaluationState& EvalState : GetMontageEvaluationData())
2118   Если (EvalState.Montage.IsValid())
2120     Объявляет — const UAnimMontage* const Montage = EvalState.Montage.Get();
2121     Если (Montage->IsValidSlot(SlotNodeName))
2123       Объявляет — const float MontageWeight = EvalState.BlendInfo.GetBlendedValue();
2124       Обновляет NewSlotNodeWeight операцией += с MontageWeight
2125       Если (!Montage->IsValidAdditiveSlot(SlotNodeName))
2127         Обновляет NonAdditiveTotalWeight операцией += с MontageWeight
2130       Ветка препроцессора — #if DEBUGMONTAGEWEIGHT
2131         Обновляет TotalDesiredWeight операцией += с EvalState->DesiredWeight
2133       Ветка препроцессора — #if ENABLE_ANIM_LOGGING
2134         Вызывает UE_LOGF(LogAnimation, Verbose, "GetSlotWeight : Owner: %ls, AnimMontage: %ls,  (DesiredWeight:%0.2f, Weight:%0.2f)", *GetActorName(), *EvalState.Montage->GetName(), EvalState.BlendInfo.GetDesiredValue(), MontageWeight)
2144 Записывает в out_TotalNodeWeight значение NewSlotNodeWeight
2149 Если (NewSlotNodeWeight > 1.f)
2155   Обновляет NonAdditiveTotalWeight операцией /= с NewSlotNodeWeight
2157   Записывает в NewSlotNodeWeight значение 1.f
2159 Ветка препроцессора — #if DEBUGMONTAGEWEIGHT
2160   Объявляет — else if (TotalDesiredWeight == 1.f && TotalSum < 1.f - ZERO_ANIMWEIGHT_THRESH)
2165   Вызывает UE_LOGF(LogAnimation, Warning, "[%ls] Montage has less weight. Blending in?(%f)", *SlotNodeName.ToString(), TotalSum)
2169 Записывает в out_SlotNodeWeight значение NewSlotNodeWeight
2170 Записывает в out_SourceWeight значение 1.f - NonAdditiveTotalWeight
```

<a id="sym-1313879"></a>

## FAnimInstanceProxy::GetActiveMontageEvaluationState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2173 · function

```
const FMontageEvaluationState * FAnimInstanceProxy::GetActiveMontageEvaluationState() const
```

AST · строки 2173–2187

```
2176 Объявляет — int32 const NumInstances = GetMontageEvaluationData().Num();
2177 Цикл — for (int32 InstanceIndex = NumInstances - 1; InstanceIndex >= 0; InstanceIndex--)
2179   Объявляет — const FMontageEvaluationState& EvaluationData = GetMontageEvaluationData()[InstanceIndex];
2180   Если (EvaluationData.bIsActive)
2182     Возвращает &EvaluationData
2186 Возвращает nullptr
```

<a id="sym-1313880"></a>

## FAnimInstanceProxy::GetSlotGroupInertializationRequestDataMap

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2190 · function

```
TMap<FName,FInertializationRequest> & FAnimInstanceProxy::GetSlotGroupInertializationRequestDataMap()
```

Границы Ctags · строки 2190–2198

```
2192 Если (bUseMainInstanceMontageEvaluationData && GetMainInstanceProxy())
2194   Возвращает GetMainInstanceProxy()->SlotGroupInertializationRequestDataMap
2197 Возвращает SlotGroupInertializationRequestDataMap
```

<a id="sym-1313881"></a>

## FAnimInstanceProxy::GatherDebugData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2200 · function

```
void FAnimInstanceProxy::GatherDebugData(FNodeDebugData & DebugData)
```

Передаёт управление GatherDebugData_WithRoot с аргументами DebugData, RootNode, NAME_AnimGraph. Сам вызов записан как отдельная инструкция.

AST · строки 2200–2203

```
2202 Вызывает GatherDebugData_WithRoot(DebugData, RootNode, NAME_AnimGraph)
```

<a id="sym-1313882"></a>

## FAnimInstanceProxy::GatherDebugData_WithRoot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2205 · function

```
void FAnimInstanceProxy::GatherDebugData_WithRoot(FNodeDebugData & DebugData,FAnimNode_Base * InRootNode,FName InLayerName)
```

AST · строки 2205–2223

```
2207 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
2210 Если (InRootNode != nullptr)
2212   Вызывает InRootNode->GatherDebugData(DebugData)
2216 Если (TArray<FAnimNode_SaveCachedPose*>* SavedPoseQueue = SavedPoseQueueMap.Find(InLayerName))
2218   Перебор — for (FAnimNode_SaveCachedPose* PoseNode : *SavedPoseQueue)
2220     Вызывает PoseNode->GatherDebugData(DebugData)
```

<a id="sym-1313883"></a>

## FAnimInstanceProxy::AnimDrawDebugOnScreenMessage

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2227 · function

```
void FAnimInstanceProxy::AnimDrawDebugOnScreenMessage(const FString & DebugMessage,const FColor & Color,const FVector2D & TextScale,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2227–2238

```
2229 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2231 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::OnScreenMessage
2232 Записывает в DrawDebugItem.Message значение DebugMessage
2233 Записывает в DrawDebugItem.Color значение Color
2234 Записывает в DrawDebugItem.TextScale значение TextScale
2235 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2237 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313884"></a>

## FAnimInstanceProxy::AnimDrawDebugInWorldMessage

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2240 · function

```
void FAnimInstanceProxy::AnimDrawDebugInWorldMessage(const FString & DebugMessage,const FVector & TextLocation,const FColor & Color,float TextScale)
```

AST · строки 2240–2251

```
2242 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2244 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::InWorldMessage
2245 Записывает в DrawDebugItem.Message значение DebugMessage
2246 Записывает в DrawDebugItem.StartLoc значение TextLocation
2247 Записывает в DrawDebugItem.Color значение Color
2248 Записывает в DrawDebugItem.TextScale.X значение TextScale
2250 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313885"></a>

## FAnimInstanceProxy::AnimDrawDebugDirectionalArrow

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2253 · function

```
void FAnimInstanceProxy::AnimDrawDebugDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2253–2268

```
2255 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2257 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::DirectionalArrow
2258 Записывает в DrawDebugItem.StartLoc значение LineStart
2259 Записывает в DrawDebugItem.EndLoc значение LineEnd
2260 Записывает в DrawDebugItem.Size значение ArrowSize
2261 Записывает в DrawDebugItem.Color значение Color
2262 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2263 Записывает в DrawDebugItem.LifeTime значение LifeTime
2264 Записывает в DrawDebugItem.Thickness значение Thickness
2265 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2267 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313886"></a>

## FAnimInstanceProxy::AnimDrawDebugSphere

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2270 · function

```
void FAnimInstanceProxy::AnimDrawDebugSphere(const FVector & Center,float Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2270–2285

```
2272 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2274 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::Sphere
2275 Записывает в DrawDebugItem.Center значение Center
2276 Записывает в DrawDebugItem.Radius значение Radius
2277 Записывает в DrawDebugItem.Segments значение Segments
2278 Записывает в DrawDebugItem.Color значение Color
2279 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2280 Записывает в DrawDebugItem.LifeTime значение LifeTime
2281 Записывает в DrawDebugItem.Thickness значение Thickness
2282 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2284 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313887"></a>

## FAnimInstanceProxy::AnimDrawDebugCoordinateSystem

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2287 · function

```
void FAnimInstanceProxy::AnimDrawDebugCoordinateSystem(FVector const & AxisLoc,FRotator const & AxisRot,float Scale,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2287–2301

```
2289 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2291 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::CoordinateSystem
2292 Записывает в DrawDebugItem.StartLoc значение AxisLoc
2293 Записывает в DrawDebugItem.Rotation значение AxisRot
2294 Записывает в DrawDebugItem.Size значение Scale
2295 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2296 Записывает в DrawDebugItem.LifeTime значение LifeTime
2297 Записывает в DrawDebugItem.Thickness значение Thickness
2298 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2300 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313888"></a>

## FAnimInstanceProxy::AnimDrawDebugLine

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2303 · function

```
void FAnimInstanceProxy::AnimDrawDebugLine(const FVector & StartLoc,const FVector & EndLoc,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2303–2317

```
2305 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2307 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::Line
2308 Записывает в DrawDebugItem.StartLoc значение StartLoc
2309 Записывает в DrawDebugItem.EndLoc значение EndLoc
2310 Записывает в DrawDebugItem.Color значение Color
2311 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2312 Записывает в DrawDebugItem.LifeTime значение LifeTime
2313 Записывает в DrawDebugItem.Thickness значение Thickness
2314 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2316 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313889"></a>

## FAnimInstanceProxy::AnimDrawDebugPlane

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2319 · function

```
void FAnimInstanceProxy::AnimDrawDebugPlane(const FTransform & BaseTransform,float Radii,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2319–2350

```
2322 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2324 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::Line
2325 Записывает в DrawDebugItem.Color значение Color
2326 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2327 Записывает в DrawDebugItem.LifeTime значение LifeTime
2328 Записывает в DrawDebugItem.Thickness значение Thickness
2329 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2331 Записывает в DrawDebugItem.StartLoc значение BaseTransform.TransformPosition(FVector(-Radii, -Radii, 0))
2332 Записывает в DrawDebugItem.EndLoc значение BaseTransform.TransformPosition(FVector(-Radii, Radii, 0))
2333 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
2335 Записывает в DrawDebugItem.StartLoc значение BaseTransform.TransformPosition(FVector(-Radii, -Radii, 0))
2336 Записывает в DrawDebugItem.EndLoc значение BaseTransform.TransformPosition(FVector(Radii, -Radii, 0))
2337 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
2339 Записывает в DrawDebugItem.StartLoc значение BaseTransform.TransformPosition(FVector(-Radii, Radii, 0))
2340 Записывает в DrawDebugItem.EndLoc значение BaseTransform.TransformPosition(FVector(-Radii, Radii, 0))
2341 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
2343 Записывает в DrawDebugItem.StartLoc значение BaseTransform.TransformPosition(FVector(Radii, Radii, 0))
2344 Записывает в DrawDebugItem.EndLoc значение BaseTransform.TransformPosition(FVector(-Radii, Radii, 0))
2345 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
2347 Записывает в DrawDebugItem.StartLoc значение BaseTransform.TransformPosition(FVector(Radii, Radii, 0))
2348 Записывает в DrawDebugItem.EndLoc значение BaseTransform.TransformPosition(FVector(Radii, -Radii, 0))
2349 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313890"></a>

## FAnimInstanceProxy::AnimDrawDebugPoint

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2352 · function

```
void FAnimInstanceProxy::AnimDrawDebugPoint(const FVector & Loc,float Size,const FColor & Color,bool bPersistentLines,float LifeTime,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2352–2365

```
2354 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2356 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::Point
2357 Записывает в DrawDebugItem.StartLoc значение Loc
2358 Записывает в DrawDebugItem.Color значение Color
2359 Записывает в DrawDebugItem.Size значение Size
2360 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2361 Записывает в DrawDebugItem.LifeTime значение LifeTime
2362 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2364 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313891"></a>

## FAnimInstanceProxy::AnimDrawDebugCircle

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2367 · function

```
void FAnimInstanceProxy::AnimDrawDebugCircle(const FVector & Center,float Radius,int32 Segments,const FColor & Color,const FVector & UpVector,bool bPersistentLines,float LifeTime,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 2367–2384

```
2369 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2371 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::Circle
2372 Записывает в DrawDebugItem.Center значение Center
2373 Записывает в DrawDebugItem.Radius значение Radius
2374 Записывает в DrawDebugItem.Segments значение Segments
2375 Записывает в DrawDebugItem.Color значение Color
2377 Записывает в DrawDebugItem.EndLoc значение UpVector.GetSafeNormal()
2378 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2379 Записывает в DrawDebugItem.LifeTime значение LifeTime
2380 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2381 Записывает в DrawDebugItem.Thickness значение Thickness
2383 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313892"></a>

## FAnimInstanceProxy::AnimDrawDebugCone

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2386 · function

```
void FAnimInstanceProxy::AnimDrawDebugCone(const FVector & Center,float Length,const FVector & Direction,float AngleWidth,float AngleHeight,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 2386–2405

```
2388 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2390 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::Cone
2391 Записывает в DrawDebugItem.Center значение Center
2392 Записывает в DrawDebugItem.Length значение Length
2393 Записывает в DrawDebugItem.AngleWidth значение AngleWidth
2394 Записывает в DrawDebugItem.AngleHeight значение AngleHeight
2396 Записывает в DrawDebugItem.Direction значение Direction.GetSafeNormal()
2397 Записывает в DrawDebugItem.Segments значение Segments
2398 Записывает в DrawDebugItem.Color значение Color
2399 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2400 Записывает в DrawDebugItem.LifeTime значение LifeTime
2401 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2402 Записывает в DrawDebugItem.Thickness значение Thickness
2404 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313893"></a>

## FAnimInstanceProxy::AnimDrawDebugCapsule

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2407 · function

```
void FAnimInstanceProxy::AnimDrawDebugCapsule(const FVector & Center,float HalfHeight,float Radius,const FRotator & Rotation,const FColor & Color,bool bPersistentLines,float LifeTime,float Thickness,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 2407–2423

```
2409 Объявляет — FQueuedDrawDebugItem DrawDebugItem;
2411 Записывает в DrawDebugItem.ItemType значение EDrawDebugItemType::Capsule
2412 Записывает в DrawDebugItem.Center значение Center
2413 Записывает в DrawDebugItem.Size значение HalfHeight
2414 Записывает в DrawDebugItem.Radius значение Radius
2415 Записывает в DrawDebugItem.Rotation значение Rotation
2416 Записывает в DrawDebugItem.Color значение Color
2417 Записывает в DrawDebugItem.bPersistentLines значение bPersistentLines
2418 Записывает в DrawDebugItem.LifeTime значение LifeTime
2419 Записывает в DrawDebugItem.Thickness значение Thickness
2420 Записывает в DrawDebugItem.DepthPriority значение DepthPriority
2422 Вызывает QueuedDrawDebugItems.Add(DrawDebugItem)
```

<a id="sym-1313894"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerLength

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2427 · function

```
float FAnimInstanceProxy::GetInstanceAssetPlayerLength(int32 AssetPlayerIndex) const
```

AST · строки 2427–2435

```
2429 Если (const FAnimNode_AssetPlayerBase* PlayerNode = GetNodeFromIndex<FAnimNode_AssetPlayerBase>(AssetPlayerIndex))
2431   Возвращает PlayerNode->GetCurrentAssetLength()
2434 Возвращает 0.0f
```

<a id="sym-1313895"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTime

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2437 · function

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTime(int32 AssetPlayerIndex) const
```

AST · строки 2437–2445

```
2439 Если (const FAnimNode_AssetPlayerBase* PlayerNode = GetNodeFromIndex<FAnimNode_AssetPlayerBase>(AssetPlayerIndex))
2441   Возвращает PlayerNode->GetCurrentAssetTimePlayRateAdjusted()
2444 Возвращает 0.0f
```

<a id="sym-1313896"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTimeFraction

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2447 · function

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTimeFraction(int32 AssetPlayerIndex) const
```

AST · строки 2447–2460

```
2449 Если (const FAnimNode_AssetPlayerBase* PlayerNode = GetNodeFromIndex<FAnimNode_AssetPlayerBase>(AssetPlayerIndex))
2451   Объявляет — float Length = PlayerNode->GetCurrentAssetLength();
2453   Если (Length > 0.0f)
2455     Возвращает PlayerNode->GetCurrentAssetTimePlayRateAdjusted() / Length
2459 Возвращает 0.0f
```

<a id="sym-1313897"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEndFraction

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2462 · function

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEndFraction(int32 AssetPlayerIndex) const
```

AST · строки 2462–2475

```
2464 Если (const FAnimNode_AssetPlayerBase* PlayerNode = GetNodeFromIndex<FAnimNode_AssetPlayerBase>(AssetPlayerIndex))
2466   Объявляет — float Length = PlayerNode->GetCurrentAssetLength();
2468   Если (Length > 0.f)
2470     Возвращает (Length - PlayerNode->GetCurrentAssetTimePlayRateAdjusted()) / Length
2474 Возвращает 1.0f
```

<a id="sym-1313898"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEnd

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2477 · function

```
float FAnimInstanceProxy::GetInstanceAssetPlayerTimeFromEnd(int32 AssetPlayerIndex) const
```

AST · строки 2477–2485

```
2479 Если (const FAnimNode_AssetPlayerBase* PlayerNode = GetNodeFromIndex<FAnimNode_AssetPlayerBase>(AssetPlayerIndex))
2481   Возвращает PlayerNode->GetCurrentAssetLength() - PlayerNode->GetCurrentAssetTimePlayRateAdjusted()
2484 Возвращает MAX_flt
```

<a id="sym-1313899"></a>

## FAnimInstanceProxy::GetInstanceMachineWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2487 · function

```
float FAnimInstanceProxy::GetInstanceMachineWeight(int32 MachineIndex) const
```

AST · строки 2487–2495

```
2489 Если (const FAnimNode_StateMachine* MachineInstance = GetStateMachineInstance(MachineIndex))
2491   Возвращает GetRecordedMachineWeight(MachineInstance->StateMachineIndexInClass)
2494 Возвращает 0.0f
```

<a id="sym-1313900"></a>

## FAnimInstanceProxy::GetInstanceStateWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2497 · function

```
float FAnimInstanceProxy::GetInstanceStateWeight(int32 MachineIndex,int32 StateIndex) const
```

AST · строки 2497–2505

```
2499 Если (const FAnimNode_StateMachine* MachineInstance = GetStateMachineInstance(MachineIndex))
2501   Возвращает GetRecordedStateWeight(MachineInstance->StateMachineIndexInClass, StateIndex)
2504 Возвращает 0.0f
```

<a id="sym-1313901"></a>

## FAnimInstanceProxy::GetInstanceCurrentStateElapsedTime

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2507 · function

```
float FAnimInstanceProxy::GetInstanceCurrentStateElapsedTime(int32 MachineIndex) const
```

AST · строки 2507–2515

```
2509 Если (const FAnimNode_StateMachine* MachineInstance = GetStateMachineInstance(MachineIndex))
2511   Возвращает MachineInstance->GetCurrentStateElapsedTime()
2514 Возвращает 0.0f
```

<a id="sym-1313902"></a>

## FAnimInstanceProxy::GetInstanceTransitionCrossfadeDuration

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2517 · function

```
float FAnimInstanceProxy::GetInstanceTransitionCrossfadeDuration(int32 MachineIndex,int32 TransitionIndex) const
```

AST · строки 2517–2528

```
2519 Если (const FAnimNode_StateMachine* MachineInstance = GetStateMachineInstance(MachineIndex))
2521   Если (MachineInstance->IsValidTransitionIndex(TransitionIndex))
2523     Возвращает MachineInstance->GetTransitionInfo(TransitionIndex).CrossfadeDuration
2527 Возвращает 0.0f
```

<a id="sym-1313903"></a>

## FAnimInstanceProxy::GetInstanceTransitionTimeElapsed

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2530 · function

```
float FAnimInstanceProxy::GetInstanceTransitionTimeElapsed(int32 MachineIndex,int32 TransitionIndex) const
```

AST · строки 2530–2547

```
2532 Если (const FAnimNode_StateMachine* MachineInstance = GetStateMachineInstance(MachineIndex))
2534   Если (MachineInstance->IsValidTransitionIndex(TransitionIndex))
2536     Перебор — for(const FAnimationActiveTransitionEntry& ActiveTransition : MachineInstance->ActiveTransitionArray)
2538       Если (ActiveTransition.SourceTransitionIndices.Contains(TransitionIndex))
2540         Возвращает ActiveTransition.ElapsedTime
2546 Возвращает 0.0f
```

<a id="sym-1313904"></a>

## FAnimInstanceProxy::GetInstanceTransitionTimeElapsedFraction

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2549 · function

```
float FAnimInstanceProxy::GetInstanceTransitionTimeElapsedFraction(int32 MachineIndex,int32 TransitionIndex) const
```

AST · строки 2549–2566

```
2551 Если (const FAnimNode_StateMachine* MachineInstance = GetStateMachineInstance(MachineIndex))
2553   Если (MachineInstance->IsValidTransitionIndex(TransitionIndex))
2555     Перебор — for(const FAnimationActiveTransitionEntry& ActiveTransition : MachineInstance->ActiveTransitionArray)
2557       Если (ActiveTransition.SourceTransitionIndices.Contains(TransitionIndex))
2559         Возвращает ActiveTransition.ElapsedTime / ActiveTransition.CrossfadeDuration
2565 Возвращает 0.0f
```

<a id="sym-1313905"></a>

## FAnimInstanceProxy::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2568 · function

```
float FAnimInstanceProxy::GetRelevantAnimTimeRemaining(int32 MachineIndex,int32 StateIndex) const
```

AST · строки 2568–2576

```
2570 Если (const FAnimNode_StateMachine* StateMachine = GetStateMachineInstance(MachineIndex))
2572   Возвращает StateMachine->GetRelevantAnimTimeRemaining(this, StateIndex)
2575 Возвращает MAX_flt
```

<a id="sym-1313906"></a>

## FAnimInstanceProxy::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2578 · function

```
float FAnimInstanceProxy::GetRelevantAnimTimeRemainingFraction(int32 MachineIndex,int32 StateIndex) const
```

AST · строки 2578–2586

```
2580 Если (const FAnimNode_StateMachine* StateMachine = GetStateMachineInstance(MachineIndex))
2582   Возвращает StateMachine->GetRelevantAnimTimeRemainingFraction(this, StateIndex)
2585 Возвращает 1.0f
```

<a id="sym-1313907"></a>

## FAnimInstanceProxy::GetRelevantAnimLength

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2588 · function

```
float FAnimInstanceProxy::GetRelevantAnimLength(int32 MachineIndex,int32 StateIndex) const
```

AST · строки 2588–2599

```
2590 Если (const FAnimNode_AssetPlayerRelevancyBase* AssetPlayer = GetRelevantAssetPlayerInterfaceFromState(MachineIndex, StateIndex))
2592   Если (AssetPlayer->GetAnimAsset())
2594     Возвращает AssetPlayer->GetCurrentAssetLength()
2598 Возвращает 0.0f
```

<a id="sym-1313908"></a>

## FAnimInstanceProxy::GetRelevantAnimTime

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2601 · function

```
float FAnimInstanceProxy::GetRelevantAnimTime(int32 MachineIndex,int32 StateIndex) const
```

AST · строки 2601–2609

```
2603 Если (const FAnimNode_AssetPlayerRelevancyBase* AssetPlayer = GetRelevantAssetPlayerInterfaceFromState(MachineIndex, StateIndex))
2605   Возвращает AssetPlayer->GetCurrentAssetTimePlayRateAdjusted()
2608 Возвращает 0.0f
```

<a id="sym-1313909"></a>

## FAnimInstanceProxy::GetRelevantAnimTimeFraction

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2611 · function

```
float FAnimInstanceProxy::GetRelevantAnimTimeFraction(int32 MachineIndex,int32 StateIndex) const
```

AST · строки 2611–2623

```
2613 Если (const FAnimNode_AssetPlayerRelevancyBase* AssetPlayer = GetRelevantAssetPlayerInterfaceFromState(MachineIndex, StateIndex))
2615   Объявляет — float Length = AssetPlayer->GetCurrentAssetLength();
2616   Если (Length > 0.0f)
2618     Возвращает AssetPlayer->GetCurrentAssetTimePlayRateAdjusted() / Length
2622 Возвращает 0.0f
```

<a id="sym-1313910"></a>

## FAnimInstanceProxy::GetMontageEvaluationData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2625 · function

```
TArray<FMontageEvaluationState> & FAnimInstanceProxy::GetMontageEvaluationData()
```

Границы Ctags · строки 2625–2633

```
2627 Если (bUseMainInstanceMontageEvaluationData && GetMainInstanceProxy())
2629   Возвращает GetMainInstanceProxy()->MontageEvaluationData
2632 Возвращает MontageEvaluationData
```

<a id="sym-1313911"></a>

## FAnimInstanceProxy::GetMontageEvaluationData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2635 · function

```
const TArray<FMontageEvaluationState> & FAnimInstanceProxy::GetMontageEvaluationData() const
```

Границы Ctags · строки 2635–2643

```
2637 Если (bUseMainInstanceMontageEvaluationData && GetMainInstanceProxy())
2639   Возвращает GetMainInstanceProxy()->MontageEvaluationData
2642 Возвращает MontageEvaluationData
```

<a id="sym-1313912"></a>

## FAnimInstanceProxy::WasAnimNotifyStateActiveInAnyState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2644 · function

```
bool FAnimInstanceProxy::WasAnimNotifyStateActiveInAnyState(TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

AST · строки 2644–2657

```
2646 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2648   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2649   Если (NotifyEvent && NotifyEvent->NotifyStateClass && NotifyEvent->NotifyStateClass->IsA(AnimNotifyStateType))
2652     Возвращает true
2656 Возвращает false
```

<a id="sym-1313913"></a>

## FAnimInstanceProxy::WasAnimNotifyStateActiveInStateMachine

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2659 · function

```
bool FAnimInstanceProxy::WasAnimNotifyStateActiveInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

AST · строки 2659–2670

```
2661 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2663   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2664   Если (NotifyEvent && NotifyEvent->NotifyStateClass && NotifyEvent->NotifyStateClass->IsA(AnimNotifyStateType))
2666     Возвращает UAnimNotifyStateMachineInspectionLibrary::IsStateMachineInEventContext(Ref, MachineIndex)
2669 Возвращает false
```

<a id="sym-1313914"></a>

## FAnimInstanceProxy::WasAnimNotifyStateActiveInSourceState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2672 · function

```
bool FAnimInstanceProxy::WasAnimNotifyStateActiveInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

AST · строки 2672–2683

```
2674 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2676   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2677   Если (NotifyEvent && NotifyEvent->NotifyStateClass && NotifyEvent->NotifyStateClass->IsA(AnimNotifyStateType))
2679     Возвращает UAnimNotifyStateMachineInspectionLibrary::IsStateInStateMachineInEventContext(Ref, MachineIndex, StateIndex)
2682 Возвращает false
```

<a id="sym-1313915"></a>

## FAnimInstanceProxy::WasAnimNotifyTriggeredInSourceState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2685 · function

```
bool FAnimInstanceProxy::WasAnimNotifyTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotify> AnimNotifyType) const
```

AST · строки 2685–2696

```
2687 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2689   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2690   Если (NotifyEvent && NotifyEvent->Notify && NotifyEvent->Notify->IsA(AnimNotifyType))
2692     Возвращает UAnimNotifyStateMachineInspectionLibrary::IsStateInStateMachineInEventContext(Ref, MachineIndex, StateIndex)
2695 Возвращает false
```

<a id="sym-1313916"></a>

## FAnimInstanceProxy::WasAnimNotifyNameTriggeredInSourceState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2698 · function

```
bool FAnimInstanceProxy::WasAnimNotifyNameTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,FName NotifyName) const
```

AST · строки 2698–2721

```
2700 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2702   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2703   Если (NotifyEvent)
2705     Объявляет — FName LookupName = NotifyEvent->NotifyName;
2706     Если (Ref.GetMirrorDataTable())
2708       Объявляет — const FName* MirroredName = Ref.GetMirrorDataTable()->AnimNotifyToMirrorAnimNotifyMap.Find(LookupName);
2709       Если (MirroredName)
2711         Записывает в LookupName значение *MirroredName
2714     Если (LookupName == NotifyName)
2716       Возвращает UAnimNotifyStateMachineInspectionLibrary::IsStateInStateMachineInEventContext(Ref, MachineIndex, StateIndex)
2720 Возвращает false
```

<a id="sym-1313917"></a>

## FAnimInstanceProxy::WasAnimNotifyTriggeredInStateMachine

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2723 · function

```
bool FAnimInstanceProxy::WasAnimNotifyTriggeredInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotify> AnimNotifyType) const
```

AST · строки 2723–2734

```
2725 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2727   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2728   Если (NotifyEvent && NotifyEvent->Notify && NotifyEvent->Notify->IsA(AnimNotifyType))
2730     Возвращает UAnimNotifyStateMachineInspectionLibrary::IsStateMachineInEventContext(Ref, MachineIndex)
2733 Возвращает false
```

<a id="sym-1313918"></a>

## FAnimInstanceProxy::WasAnimNotifyTriggeredInAnyState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2736 · function

```
bool FAnimInstanceProxy::WasAnimNotifyTriggeredInAnyState(TSubclassOf<UAnimNotify> AnimNotifyType) const
```

AST · строки 2736–2747

```
2738 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2740   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2741   Если (NotifyEvent && NotifyEvent->Notify && NotifyEvent->Notify->IsA(AnimNotifyType))
2743     Возвращает true
2746 Возвращает false
```

<a id="sym-1313919"></a>

## FAnimInstanceProxy::WasAnimNotifyNameTriggeredInAnyState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2749 · function

```
bool FAnimInstanceProxy::WasAnimNotifyNameTriggeredInAnyState(FName NotifyName) const
```

AST · строки 2749–2772

```
2751 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2753   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2754   Если (NotifyEvent)
2756     Объявляет — FName LookupName = NotifyEvent->NotifyName;
2757     Если (Ref.GetMirrorDataTable())
2759       Объявляет — const FName* MirroredName = Ref.GetMirrorDataTable()->AnimNotifyToMirrorAnimNotifyMap.Find(LookupName);
2760       Если (MirroredName)
2762         Записывает в LookupName значение *MirroredName
2765     Если (LookupName == NotifyName)
2767       Возвращает true
2771 Возвращает false
```

<a id="sym-1313920"></a>

## FAnimInstanceProxy::WasAnimNotifyNameTriggeredInStateMachine

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2774 · function

```
bool FAnimInstanceProxy::WasAnimNotifyNameTriggeredInStateMachine(int32 MachineIndex,FName NotifyName)
```

AST · строки 2774–2797

```
2776 Перебор — for (const FAnimNotifyEventReference& Ref : ActiveAnimNotifiesSinceLastTick)
2778   Объявляет — const FAnimNotifyEvent* NotifyEvent = Ref.GetNotify();
2779   Если (NotifyEvent)
2781     Объявляет — FName LookupName = NotifyEvent->NotifyName;
2782     Если (Ref.GetMirrorDataTable())
2784       Объявляет — const FName* MirroredName = Ref.GetMirrorDataTable()->AnimNotifyToMirrorAnimNotifyMap.Find(LookupName);
2785       Если (MirroredName)
2787         Записывает в LookupName значение *MirroredName
2790     Если (LookupName == NotifyName)
2792       Возвращает UAnimNotifyStateMachineInspectionLibrary::IsStateMachineInEventContext(Ref, MachineIndex)
2796 Возвращает false
```

<a id="sym-1313921"></a>

## FAnimInstanceProxy::RequestTransitionEvent

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2799 · function

```
bool FAnimInstanceProxy::RequestTransitionEvent(const FName & EventName,const double RequestTimeout,const ETransitionRequestQueueMode & QueueMode,const ETransitionRequestOverwriteMode & OverwriteMode)
```

AST · строки 2799–2814

```
2801 Объявляет — FTransitionEvent NewTransitionEvent(EventName, RequestTimeout, QueueMode, OverwriteMode);
2803 Если (!NewTransitionEvent.IsValidRequest())
2805   Возвращает false
2808 Вызывает ForEachStateMachine([NewTransitionEvent](FAnimNode_StateMachine& StateMachine) { StateMachine.RequestTransitionEvent(NewTransitionEvent); })
2813 Возвращает true
```

<a id="sym-1313922"></a>

## FAnimInstanceProxy::RequestTransitionEvent::__anon280ee6230502

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2809 · function

```
FAnimInstanceProxy::RequestTransitionEvent::__anon280ee6230502(FAnimNode_StateMachine& StateMachine)
```

Лямбда AST · строки 2809–2811

```
2808 Захват лямбды — [NewTransitionEvent]
2810 Вызывает StateMachine.RequestTransitionEvent(NewTransitionEvent)
```

<a id="sym-1313923"></a>

## FAnimInstanceProxy::QueryTransitionEvent

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2816 · function

```
bool FAnimInstanceProxy::QueryTransitionEvent(int32 NodeIndex,int32 TransitionIndex,const FName & EventName) const
```

AST · строки 2816–2824

```
2818 Объявляет — const FAnimNode_StateMachine* StateMachine = GetStateMachineInstance(NodeIndex);
2819 Если (StateMachine)
2821   Возвращает StateMachine->QueryTransitionEvent(TransitionIndex, EventName)
2823 Возвращает false
```

<a id="sym-1313924"></a>

## FAnimInstanceProxy::ClearTransitionEvents

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2826 · function

```
void FAnimInstanceProxy::ClearTransitionEvents(const FName & EventName)
```

AST · строки 2826–2832

```
2828 Вызывает ForEachStateMachine([EventName](FAnimNode_StateMachine& StateMachine) { StateMachine.ClearTransitionEvents(EventName); })
```

<a id="sym-1313925"></a>

## FAnimInstanceProxy::ClearTransitionEvents::__anon280ee6230602

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2829 · function

```
FAnimInstanceProxy::ClearTransitionEvents::__anon280ee6230602(FAnimNode_StateMachine& StateMachine)
```

Лямбда AST · строки 2829–2831

```
2828 Захват лямбды — [EventName]
2830 Вызывает StateMachine.ClearTransitionEvents(EventName)
```

<a id="sym-1313926"></a>

## FAnimInstanceProxy::ClearAllTransitionEvents

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2834 · function

```
void FAnimInstanceProxy::ClearAllTransitionEvents()
```

AST · строки 2834–2840

```
2836 Вызывает ForEachStateMachine([](FAnimNode_StateMachine& StateMachine) { StateMachine.ClearAllTransitionEvents(); })
```

<a id="sym-1313927"></a>

## FAnimInstanceProxy::ClearAllTransitionEvents::__anon280ee6230702

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2837 · function

```
FAnimInstanceProxy::ClearAllTransitionEvents::__anon280ee6230702(FAnimNode_StateMachine& StateMachine)
```

Лямбда AST · строки 2837–2839

```
2836 Захват лямбды — []
2838 Вызывает StateMachine.ClearAllTransitionEvents()
```

<a id="sym-1313928"></a>

## FAnimInstanceProxy::QueryAndMarkTransitionEvent

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2842 · function

```
bool FAnimInstanceProxy::QueryAndMarkTransitionEvent(int32 NodeIndex,int32 TransitionIndex,const FName & EventName)
```

AST · строки 2842–2860

```
2844 Если (AnimClassInterface)
2846   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
2848   Объявляет — FStructProperty* Property = AnimNodeProperties[AnimNodeProperties.Num() - 1 - NodeIndex];
2849   Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
2851     Объявляет — FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
2852     Если (StateMachine)
2854       Возвращает StateMachine->QueryAndMarkTransitionEvent(TransitionIndex, EventName)
2859 Возвращает false
```

<a id="sym-1313929"></a>

## FAnimInstanceProxy::GetRelevantAssetPlayerInterfaceFromState

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2862 · function

```
const FAnimNode_AssetPlayerRelevancyBase * FAnimInstanceProxy::GetRelevantAssetPlayerInterfaceFromState(int32 NodeIndex,int32 StateIndex) const
```

AST · строки 2862–2870

```
2864 Если (const FAnimNode_StateMachine* StateMachine = GetStateMachineInstance(NodeIndex))
2866   Возвращает StateMachine->GetRelevantAssetPlayerInterfaceFromState(this, StateMachine->GetStateInfo(StateIndex))
2869 Возвращает nullptr
```

<a id="sym-1313930"></a>

## FAnimInstanceProxy::GetStateMachineInstance

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2872 · function

```
const FAnimNode_StateMachine * FAnimInstanceProxy::GetStateMachineInstance(int32 NodeIndex) const
```

AST · строки 2872–2890

```
2874 Если (AnimClassInterface)
2876   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
2877   Если ((NodeIndex >= 0) && (NodeIndex < AnimNodeProperties.Num()))
2879     Объявляет — const int32 InstancePropertyIndex = AnimNodeProperties.Num() - 1 - NodeIndex;
2881     Объявляет — FStructProperty* MachineInstanceProperty = AnimNodeProperties[InstancePropertyIndex];
2882     Если (MachineInstanceProperty->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
2884       Возвращает MachineInstanceProperty->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject)
2889 Возвращает nullptr
```

<a id="sym-1313931"></a>

## FAnimInstanceProxy::AddNativeTransitionBinding

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2892 · function

```
void FAnimInstanceProxy::AddNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,const FCanTakeTransition & NativeTransitionDelegate,const FName & TransitionName)
```

AST · строки 2892–2895

```
2894 Вызывает NativeTransitionBindings.Add(FNativeTransitionBinding(MachineName, PrevStateName, NextStateName, NativeTransitionDelegate, TransitionName))
```

<a id="sym-1313932"></a>

## FAnimInstanceProxy::HasNativeTransitionBinding

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2897 · function

```
bool FAnimInstanceProxy::HasNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,FName & OutBindingName)
```

AST · строки 2897–2913

```
2899 Перебор — for(const auto& Binding : NativeTransitionBindings)
2901   Если (Binding.MachineName == MachineName && Binding.PreviousStateName == PrevStateName && Binding.NextStateName == NextStateName)
2903     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2904       Записывает в OutBindingName значение Binding.TransitionName
2905       Ветка препроцессора — #else
2906         Записывает в OutBindingName значение NAME_None
2908     Возвращает true
2912 Возвращает false
```

<a id="sym-1313933"></a>

## FAnimInstanceProxy::AddNativeStateEntryBinding

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2915 · function

```
void FAnimInstanceProxy::AddNativeStateEntryBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeEnteredDelegate,const FName & BindingName)
```

AST · строки 2915–2918

```
2917 Вызывает NativeStateEntryBindings.Add(FNativeStateBinding(MachineName, StateName, NativeEnteredDelegate, BindingName))
```

<a id="sym-1313934"></a>

## FAnimInstanceProxy::HasNativeStateEntryBinding

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2920 · function

```
bool FAnimInstanceProxy::HasNativeStateEntryBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

AST · строки 2920–2936

```
2922 Перебор — for(const auto& Binding : NativeStateEntryBindings)
2924   Если (Binding.MachineName == MachineName && Binding.StateName == StateName)
2926     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2927       Записывает в OutBindingName значение Binding.BindingName
2928       Ветка препроцессора — #else
2929         Записывает в OutBindingName значение NAME_None
2931     Возвращает true
2935 Возвращает false
```

<a id="sym-1313935"></a>

## FAnimInstanceProxy::AddNativeStateExitBinding

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2938 · function

```
void FAnimInstanceProxy::AddNativeStateExitBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeExitedDelegate,const FName & BindingName)
```

AST · строки 2938–2941

```
2940 Вызывает NativeStateExitBindings.Add(FNativeStateBinding(MachineName, StateName, NativeExitedDelegate, BindingName))
```

<a id="sym-1313936"></a>

## FAnimInstanceProxy::HasNativeStateExitBinding

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2943 · function

```
bool FAnimInstanceProxy::HasNativeStateExitBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

AST · строки 2943–2959

```
2945 Перебор — for(const auto& Binding : NativeStateExitBindings)
2947   Если (Binding.MachineName == MachineName && Binding.StateName == StateName)
2949     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2950       Записывает в OutBindingName значение Binding.BindingName
2951       Ветка препроцессора — #else
2952         Записывает в OutBindingName значение NAME_None
2954     Возвращает true
2958 Возвращает false
```

<a id="sym-1313937"></a>

## FAnimInstanceProxy::BindNativeDelegates

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2961 · function

```
void FAnimInstanceProxy::BindNativeDelegates()
```

AST с фрагментами · строки 2961–3053

```
2963 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
2966 Если (RootNode == nullptr)
2968   Завершает вызов без значения
2971 Объявляет — auto ForEachStateLambda = [&](IAnimClassInterface* InAnimClassInterface, const FName& MachineName, const FName& StateName, TFunctionRef<void(FAnimNode_StateMachine*, const FBakedAnimationState&, int32)> Predicate) { for (const FStructProperty* Property : InAnimClassInterface->GetAnimNodeProperties()) { if(Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct())) { FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject); if(StateMachine) { const FBakedAnimationStateMachine* MachineDescription = GetMachineDescription(InAnimClassInterface, StateMachine); if(MachineDescription && MachineName == MachineDescription->MachineName) { // check each state transition for a match int32 StateIndex = 0; for(const FBakedAnimationState& State : MachineDescription->States) { if(State.StateName == StateName) { Predicate(StateMachine, State, StateIndex); } StateIndex++; } } } } } };
2999 Если (AnimClassInterface)
3002   Перебор — for(const auto& Binding : NativeTransitionBindings)
3004     Вызывает ForEachStateLambda(AnimClassInterface, Binding.MachineName, Binding.PreviousStateName, [&](FAnimNode_StateMachine* StateMachine, const FBakedAnimationState& State, int32 StateIndex) { for(const FBakedStateExitTransition& TransitionExit : State.Transitions) { if(TransitionExit.CanTakeDelegateIndex != INDEX_NONE) { // In case the state machine hasn't been initialized, we need to re-get the desc const FBakedAnimationStateMachine* MachineDesc = GetMachineDescription(AnimClassInterface, StateMachine); const FAnimationTransitionBetweenStates& Transition = MachineDesc->Transitions[TransitionExit.TransitionIndex]; const FBakedAnimationState& BakedState = MachineDesc->States[Transition.NextState]; if (BakedState.StateName == Binding.NextStateName) { FAnimNode_TransitionResult* ResultNode = GetNodeFromPropertyIndex<FAnimNode_TransitionResult>(AnimInstanceObject, AnimClassInterface, TransitionExit.CanTakeDelegateIndex); if(ResultNode) { ResultNode->NativeTransitionDelegate = Binding.NativeTransitionDelegate; } } } } })
3030   Перебор — for(const auto& Binding : NativeStateEntryBindings)
3032     Вызывает ForEachStateLambda(AnimClassInterface, Binding.MachineName, Binding.StateName, [&](FAnimNode_StateMachine* StateMachine, const FBakedAnimationState& State, int32 StateIndex) { // allocate enough space for all our states we need so far StateMachine->OnGraphStatesEntered.SetNum(FMath::Max(StateIndex + 1, StateMachine->OnGraphStatesEntered.Num())); StateMachine->OnGraphStatesEntered[StateIndex] = Binding.NativeStateDelegate; })
3042   Перебор — for(const auto& Binding : NativeStateExitBindings)
3044     Вызывает ForEachStateLambda(AnimClassInterface, Binding.MachineName, Binding.StateName, [&](FAnimNode_StateMachine* StateMachine, const FBakedAnimationState& State, int32 StateIndex) { // allocate enough space for all our states we need so far StateMachine->OnGraphStatesExited.SetNum(FMath::Max(StateIndex + 1, StateMachine->OnGraphStatesExited.Num())); StateMachine->OnGraphStatesExited[StateIndex] = Binding.NativeStateDelegate; })
```

<a id="sym-1313938"></a>

## FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230802

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 2972 · function

```
FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230802(IAnimClassInterface* InAnimClassInterface, const FName& MachineName, const FName& StateName, TFunctionRef<void(FAnimNode_StateMachine*, const FBakedAnimationState&, int32)> Predicate)
```

Лямбда AST · строки 2972–2997

```
2971 Захват лямбды — [&]
2973 Перебор — for (const FStructProperty* Property : InAnimClassInterface->GetAnimNodeProperties())
2975   Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
2977     Объявляет — FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
2978     Если (StateMachine)
2980       Объявляет — const FBakedAnimationStateMachine* MachineDescription = GetMachineDescription(InAnimClassInterface, StateMachine);
2981       Если (MachineDescription && MachineName == MachineDescription->MachineName)
2984         Объявляет — int32 StateIndex = 0;
2985         Перебор — for(const FBakedAnimationState& State : MachineDescription->States)
2987           Если (State.StateName == StateName)
2989             Вызывает Predicate(StateMachine, State, StateIndex)
2991           Операция — StateIndex++
```

<a id="sym-1313939"></a>

## FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230902

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3006 · function

```
FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230902(FAnimNode_StateMachine* StateMachine, const FBakedAnimationState& State, int32 StateIndex)
```

Лямбда AST · строки 3006–3026

```
3005 Захват лямбды — [&]
3007 Перебор — for(const FBakedStateExitTransition& TransitionExit : State.Transitions)
3009   Если (TransitionExit.CanTakeDelegateIndex != INDEX_NONE)
3012     Объявляет — const FBakedAnimationStateMachine* MachineDesc = GetMachineDescription(AnimClassInterface, StateMachine);
3013     Объявляет — const FAnimationTransitionBetweenStates& Transition = MachineDesc->Transitions[TransitionExit.TransitionIndex];
3014     Объявляет — const FBakedAnimationState& BakedState = MachineDesc->States[Transition.NextState];
3016     Если (BakedState.StateName == Binding.NextStateName)
3018       Объявляет — FAnimNode_TransitionResult* ResultNode = GetNodeFromPropertyIndex<FAnimNode_TransitionResult>(AnimInstanceObject, AnimClassInterface, TransitionExit.CanTakeDelegateIndex);
3019       Если (ResultNode)
3021         Записывает в ResultNode->NativeTransitionDelegate значение Binding.NativeTransitionDelegate
```

<a id="sym-1313940"></a>

## FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230a02

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3034 · function

```
FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230a02(FAnimNode_StateMachine* StateMachine, const FBakedAnimationState& State, int32 StateIndex)
```

Лямбда AST · строки 3034–3038

```
3033 Захват лямбды — [&]
3036 Вызывает StateMachine->OnGraphStatesEntered.SetNum(FMath::Max(StateIndex + 1, StateMachine->OnGraphStatesEntered.Num()))
3037 Записывает в StateMachine->OnGraphStatesEntered[StateIndex] значение Binding.NativeStateDelegate
```

<a id="sym-1313941"></a>

## FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230b02

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3046 · function

```
FAnimInstanceProxy::BindNativeDelegates::__anon280ee6230b02(FAnimNode_StateMachine* StateMachine, const FBakedAnimationState& State, int32 StateIndex)
```

Лямбда AST · строки 3046–3050

```
3045 Захват лямбды — [&]
3048 Вызывает StateMachine->OnGraphStatesExited.SetNum(FMath::Max(StateIndex + 1, StateMachine->OnGraphStatesExited.Num()))
3049 Записывает в StateMachine->OnGraphStatesExited[StateIndex] значение Binding.NativeStateDelegate
```

<a id="sym-1313942"></a>

## FAnimInstanceProxy::GetMachineDescription

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3055 · function

```
const FBakedAnimationStateMachine * FAnimInstanceProxy::GetMachineDescription(IAnimClassInterface * AnimBlueprintClass,const FAnimNode_StateMachine * MachineInstance)
```

AST · строки 3055–3059

```
3057 Объявляет — const TArray<FBakedAnimationStateMachine>& BakedStateMachines = AnimBlueprintClass->GetBakedStateMachines();
3058 Возвращает BakedStateMachines.IsValidIndex(MachineInstance->StateMachineIndexInClass) ? &(BakedStateMachines[MachineInstance->StateMachineIndexInClass]) : nullptr
```

<a id="sym-1313943"></a>

## FAnimInstanceProxy::GetStateMachineInstanceFromName

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3061 · function

```
const FAnimNode_StateMachine * FAnimInstanceProxy::GetStateMachineInstanceFromName(FName MachineName) const
```

AST · строки 3061–3087

```
3063 Если (AnimClassInterface)
3065   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
3066   Цикл — for (int32 MachineIndex = 0; MachineIndex < AnimNodeProperties.Num(); MachineIndex++)
3068     Объявляет — FStructProperty* Property = AnimNodeProperties[AnimNodeProperties.Num() - 1 - MachineIndex];
3069     Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
3071       Объявляет — const FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
3072       Если (StateMachine)
3074         Если (const FBakedAnimationStateMachine* MachineDescription = GetMachineDescription(AnimClassInterface, StateMachine))
3076           Если (MachineDescription->MachineName == MachineName)
3078             Возвращает StateMachine
3086 Возвращает nullptr
```

<a id="sym-1313944"></a>

## FAnimInstanceProxy::GetStateMachineInstanceDesc

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3089 · function

```
const FBakedAnimationStateMachine * FAnimInstanceProxy::GetStateMachineInstanceDesc(FName MachineName) const
```

AST · строки 3089–3115

```
3091 Если (AnimClassInterface)
3093   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
3094   Цикл — for (int32 MachineIndex = 0; MachineIndex < AnimNodeProperties.Num(); MachineIndex++)
3096     Объявляет — FStructProperty* Property = AnimNodeProperties[AnimNodeProperties.Num() - 1 - MachineIndex];
3097     Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
3099       Объявляет — FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
3100       Если (StateMachine)
3102         Если (const FBakedAnimationStateMachine* MachineDescription = GetMachineDescription(AnimClassInterface, StateMachine))
3104           Если (MachineDescription->MachineName == MachineName)
3106             Возвращает MachineDescription
3114 Возвращает nullptr
```

<a id="sym-1313945"></a>

## FAnimInstanceProxy::GetStateMachineIndex

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3117 · function

```
int32 FAnimInstanceProxy::GetStateMachineIndex(FName MachineName) const
```

AST · строки 3117–3143

```
3119 Если (AnimClassInterface)
3121   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
3122   Цикл — for (int32 MachineIndex = 0; MachineIndex < AnimNodeProperties.Num(); MachineIndex++)
3124     Объявляет — FStructProperty* Property = AnimNodeProperties[AnimNodeProperties.Num() - 1 - MachineIndex];
3125     Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
3127       Объявляет — const FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
3128       Если (StateMachine)
3130         Если (const FBakedAnimationStateMachine* MachineDescription = GetMachineDescription(AnimClassInterface, StateMachine))
3132           Если (MachineDescription->MachineName == MachineName)
3134             Возвращает MachineIndex
3142 Возвращает INDEX_NONE
```

<a id="sym-1313946"></a>

## FAnimInstanceProxy::GetStateMachineIndex

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3145 · function

```
int32 FAnimInstanceProxy::GetStateMachineIndex(FAnimNode_StateMachine * StateMachine) const
```

AST · строки 3145–3164

```
3147 Если (AnimClassInterface)
3149   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
3150   Цикл — for (int32 NodeIndex = 0; NodeIndex < AnimNodeProperties.Num(); NodeIndex++)
3152     Объявляет — FStructProperty* Property = AnimNodeProperties[AnimNodeProperties.Num() - 1 - NodeIndex];
3153     Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
3155       Объявляет — FAnimNode_StateMachine* CurStateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
3156       Если (CurStateMachine == StateMachine)
3158         Возвращает NodeIndex
3163 Возвращает INDEX_NONE
```

<a id="sym-1313947"></a>

## FAnimInstanceProxy::GetStateMachineIndexAndDescription

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3166 · function

```
void FAnimInstanceProxy::GetStateMachineIndexAndDescription(FName InMachineName,int32 & OutNodeIndex,const FBakedAnimationStateMachine ** OutMachineDescription) const
```

AST · строки 3166–3201

```
3168 Если (AnimClassInterface)
3170   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
3171   Цикл — for (int32 NodeIndex = 0; NodeIndex < AnimNodeProperties.Num(); NodeIndex++)
3173     Объявляет — FStructProperty* Property = AnimNodeProperties[AnimNodeProperties.Num() - 1 - NodeIndex];
3174     Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
3176       Объявляет — const FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
3177       Если (StateMachine)
3179         Если (const FBakedAnimationStateMachine* MachineDescription = GetMachineDescription(AnimClassInterface, StateMachine))
3181           Если (MachineDescription->MachineName == InMachineName)
3183             Записывает в OutNodeIndex значение NodeIndex
3184             Если (OutMachineDescription)
3186               Записывает в *OutMachineDescription значение MachineDescription
3188             Завершает вызов без значения
3196 Записывает в OutNodeIndex значение INDEX_NONE
3197 Если (OutMachineDescription)
3199   Записывает в *OutMachineDescription значение nullptr
```

<a id="sym-1313948"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayerIndex

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3203 · function

```
int32 FAnimInstanceProxy::GetInstanceAssetPlayerIndex(FName MachineName,FName StateName,FName AssetName) const
```

AST · строки 3203–3237

```
3205 Если (AnimClassInterface)
3207   Если (const FBakedAnimationStateMachine* MachineDescription = GetStateMachineInstanceDesc(MachineName))
3209     Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
3210     Цикл — for(int32 StateIndex = 0; StateIndex < MachineDescription->States.Num(); StateIndex++)
3212       Объявляет — const FBakedAnimationState& State = MachineDescription->States[StateIndex];
3213       Если (State.StateName == StateName)
3215         Цикл — for(int32 PlayerIndex = 0; PlayerIndex < State.PlayerNodeIndices.Num(); PlayerIndex++)
3217           Вызывает checkSlow(State.PlayerNodeIndices[PlayerIndex] < AnimNodeProperties.Num())
3218           Объявляет — FStructProperty* AssetPlayerProperty = AnimNodeProperties[AnimNodeProperties.Num() - 1 - State.PlayerNodeIndices[PlayerIndex]];
3219           Если (AssetPlayerProperty && AssetPlayerProperty->Struct->IsChildOf(FAnimNode_AssetPlayerBase::StaticStruct()))
3221             Объявляет — const FAnimNode_AssetPlayerBase* AssetPlayer = AssetPlayerProperty->ContainerPtrToValuePtr<FAnimNode_AssetPlayerBase>(AnimInstanceObject);
3222             Если (AssetPlayer)
3224               Если (AssetName == NAME_None || AssetPlayer->GetAnimAsset()->GetFName() == AssetName)
3226                 Возвращает State.PlayerNodeIndices[PlayerIndex]
3236 Возвращает INDEX_NONE
```

<a id="sym-1313949"></a>

## FAnimInstanceProxy::GetRecordedMachineWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3239 · function

```
float FAnimInstanceProxy::GetRecordedMachineWeight(const int32 InMachineClassIndex) const
```

AST · строки 3239–3242

```
3241 Возвращает MachineWeightArrays[GetBufferReadIndex()][InMachineClassIndex]
```

<a id="sym-1313950"></a>

## FAnimInstanceProxy::RecordMachineWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3244 · function

```
void FAnimInstanceProxy::RecordMachineWeight(const int32 InMachineClassIndex,const float InMachineWeight)
```

AST · строки 3244–3247

```
3246 Записывает в MachineWeightArrays[GetBufferWriteIndex()][InMachineClassIndex] значение InMachineWeight
```

<a id="sym-1313951"></a>

## FAnimInstanceProxy::GetRecordedStateWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3249 · function

```
float FAnimInstanceProxy::GetRecordedStateWeight(const int32 InMachineClassIndex,const int32 InStateIndex) const
```

AST · строки 3249–3260

```
3251 Объявляет — const int32* BaseIndexPtr = StateMachineClassIndexToWeightOffset.Find(InMachineClassIndex);
3253 Если (BaseIndexPtr)
3255   Объявляет — const int32 StateIndex = *BaseIndexPtr + InStateIndex;
3256   Возвращает StateWeightArrays[GetBufferReadIndex()][StateIndex]
3259 Возвращает 0.0f
```

<a id="sym-1313952"></a>

## FAnimInstanceProxy::RecordStateWeight

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3262 · function

```
void FAnimInstanceProxy::RecordStateWeight(const int32 InMachineClassIndex,const int32 InStateIndex,const float InStateWeight,const float InElapsedTime)
```

AST · строки 3262–3278

```
3264 Объявляет — const int32* BaseIndexPtr = StateMachineClassIndexToWeightOffset.Find(InMachineClassIndex);
3266 Если (BaseIndexPtr)
3268   Объявляет — const int32 StateIndex = *BaseIndexPtr + InStateIndex;
3269   Записывает в StateWeightArrays[GetBufferWriteIndex()][StateIndex] значение InStateWeight
3272 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3273   Если (FAnimBlueprintDebugData* DebugData = GetAnimBlueprintDebugData())
3275     Вызывает DebugData->RecordStateData(InMachineClassIndex, InStateIndex, InStateWeight, InElapsedTime)
```

<a id="sym-1313953"></a>

## FAnimInstanceProxy::ResetDynamics

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3280 · function

```
void FAnimInstanceProxy::ResetDynamics(ETeleportType InTeleportType)
```

AST с фрагментами · строки 3280–3289

```
3282 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
3284 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3285 Перебор — for(FAnimNode_Base* Node : DynamicResetNodes)
3287   Вызывает Node->ResetDynamics(InTeleportType)
```

<a id="sym-1313954"></a>

## FAnimInstanceProxy::ResetDynamics

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3291 · function

```
void FAnimInstanceProxy::ResetDynamics()
```

AST · строки 3291–3296

```
3293 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/Graph"))
3295 Вызывает ResetDynamics(ETeleportType::ResetPhysics)
```

<a id="sym-1313955"></a>

## FAnimInstanceProxy::TraceMontageEvaluationData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3298 · function

```
void FAnimInstanceProxy::TraceMontageEvaluationData(const FAnimationUpdateContext & InContext,const FName & InSlotName)
```

AST · строки 3298–3322

```
3300 Ветка препроцессора — #if ANIM_TRACE_ENABLED
3301   Перебор — for (const FMontageEvaluationState& MontageEvaluationState : GetMontageEvaluationData())
3303     Если (MontageEvaluationState.Montage != nullptr && MontageEvaluationState.Montage->IsValidSlot(InSlotName))
3305       Если (const FAnimTrack* const Track = MontageEvaluationState.Montage->GetAnimationData(InSlotName))
3307         Если (const FAnimSegment* const Segment = Track->GetSegmentAtTime(MontageEvaluationState.MontagePosition))
3309           Объявляет — float CurrentAnimPos;
3310           Если (UAnimSequenceBase* Anim = Segment->GetAnimationData(MontageEvaluationState.MontagePosition, CurrentAnimPos))
3312             Вызывает TRACE_ANIM_NODE_VALUE(InContext, TEXT("Montage"), MontageEvaluationState.Montage.Get())
3313             Вызывает TRACE_ANIM_NODE_VALUE(InContext, TEXT("Sequence"), Anim)
3314             Вызывает TRACE_ANIM_NODE_VALUE(InContext, TEXT("Sequence Playback Time"), CurrentAnimPos)
3315             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1313956"></a>

## FAnimInstanceProxy::GetInstanceAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3324 · function

```
TArray<const FAnimNode_AssetPlayerBase * > FAnimInstanceProxy::GetInstanceAssetPlayers(const FName & GraphName) const
```

AST · строки 3324–3345

```
3326 Объявляет — TArray<const FAnimNode_AssetPlayerBase*> Nodes;
3329 Если (AnimClassInterface)
3331   Объявляет — const TMap<FName, FGraphAssetPlayerInformation>& GrapInformationMap = AnimClassInterface->GetGraphAssetPlayerInformation();
3332   Если (const FGraphAssetPlayerInformation* Information = GrapInformationMap.Find(GraphName))
3334     Перебор — for (const int32& NodeIndex : Information->PlayerNodeIndices)
3336       Если (const FAnimNode_AssetPlayerBase* Node = GetNodeFromIndex<FAnimNode_AssetPlayerBase>(NodeIndex))
3338         Вызывает Nodes.Add(Node)
3344 Возвращает Nodes
```

<a id="sym-1313957"></a>

## FAnimInstanceProxy::GetMutableInstanceAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3347 · function

```
TArray<FAnimNode_AssetPlayerBase * > FAnimInstanceProxy::GetMutableInstanceAssetPlayers(const FName & GraphName)
```

AST · строки 3347–3368

```
3349 Объявляет — TArray<FAnimNode_AssetPlayerBase*> Nodes;
3352 Если (AnimClassInterface)
3354   Объявляет — const TMap<FName, FGraphAssetPlayerInformation>& GrapInformationMap = AnimClassInterface->GetGraphAssetPlayerInformation();
3355   Если (const FGraphAssetPlayerInformation* Information = GrapInformationMap.Find(GraphName))
3357     Перебор — for (const int32& NodeIndex : Information->PlayerNodeIndices)
3359       Если (FAnimNode_AssetPlayerBase* Node = GetMutableNodeFromIndex<FAnimNode_AssetPlayerBase>(NodeIndex))
3361         Вызывает Nodes.Add(Node)
3367 Возвращает Nodes
```

<a id="sym-1313958"></a>

## FAnimInstanceProxy::GetInstanceRelevantAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3369 · function

```
TArray<const FAnimNode_AssetPlayerRelevancyBase * > FAnimInstanceProxy::GetInstanceRelevantAssetPlayers(const FName & GraphName) const
```

AST · строки 3369–3390

```
3371 Объявляет — TArray<const FAnimNode_AssetPlayerRelevancyBase*> Nodes;
3374 Если (AnimClassInterface)
3376   Объявляет — const TMap<FName, FGraphAssetPlayerInformation>& GrapInformationMap = AnimClassInterface->GetGraphAssetPlayerInformation();
3377   Если (const FGraphAssetPlayerInformation* Information = GrapInformationMap.Find(GraphName))
3379     Перебор — for (const int32& NodeIndex : Information->PlayerNodeIndices)
3381       Если (const FAnimNode_AssetPlayerRelevancyBase* Node = GetNodeFromIndex<FAnimNode_AssetPlayerRelevancyBase>(NodeIndex))
3383         Вызывает Nodes.Add(Node)
3389 Возвращает Nodes
```

<a id="sym-1313959"></a>

## FAnimInstanceProxy::GetMutableInstanceRelevantAssetPlayers

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3392 · function

```
TArray<FAnimNode_AssetPlayerRelevancyBase * > FAnimInstanceProxy::GetMutableInstanceRelevantAssetPlayers(const FName & GraphName)
```

AST · строки 3392–3413

```
3394 Объявляет — TArray<FAnimNode_AssetPlayerRelevancyBase*> Nodes;
3397 Если (AnimClassInterface)
3399   Объявляет — const TMap<FName, FGraphAssetPlayerInformation>& GrapInformationMap = AnimClassInterface->GetGraphAssetPlayerInformation();
3400   Если (const FGraphAssetPlayerInformation* Information = GrapInformationMap.Find(GraphName))
3402     Перебор — for (const int32& NodeIndex : Information->PlayerNodeIndices)
3404       Если (FAnimNode_AssetPlayerRelevancyBase* Node = GetMutableNodeFromIndex<FAnimNode_AssetPlayerRelevancyBase>(NodeIndex))
3406         Вызывает Nodes.Add(Node)
3412 Возвращает Nodes
```

<a id="sym-1313960"></a>

## FAnimInstanceProxy::RecordNodeVisit

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3416 · function

```
void FAnimInstanceProxy::RecordNodeVisit(int32 TargetNodeIndex,int32 SourceNodeIndex,float BlendWeight)
```

Передаёт управление UpdatedNodesThisFrame.Emplace с аргументами SourceNodeIndex, TargetNodeIndex, BlendWeight. Сам вызов записан как отдельная инструкция.

AST · строки 3416–3419

```
3418 Вызывает UpdatedNodesThisFrame.Emplace(SourceNodeIndex, TargetNodeIndex, BlendWeight)
```

<a id="sym-1313961"></a>

## FAnimInstanceProxy::RecordNodeAttribute

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3421 · function

```
void FAnimInstanceProxy::RecordNodeAttribute(const FAnimInstanceProxy & InSourceProxy,int32 InTargetNodeIndex,int32 InSourceNodeIndex,FName InAttribute)
```

AST · строки 3421–3431

```
3423 Объявляет — TArray<FAnimBlueprintDebugData::FAttributeRecord>& InputAttributeRecords = NodeInputAttributesThisFrame.FindOrAdd(InTargetNodeIndex);
3424 Вызывает InputAttributeRecords.Emplace(InSourceNodeIndex, InAttribute)
3426 Если (&InSourceProxy == this)
3428   Объявляет — TArray<FAnimBlueprintDebugData::FAttributeRecord>& OutputAttributeRecords = NodeOutputAttributesThisFrame.FindOrAdd(InSourceNodeIndex);
3429   Вызывает OutputAttributeRecords.Emplace(InTargetNodeIndex, InAttribute)
```

<a id="sym-1313962"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3433 · function

```
void FAnimInstanceProxy::RegisterWatchedPose(const FCompactPose & Pose,const FBlendedCurve & Curve,int32 LinkID)
```

AST · строки 3433–3440

```
3435 Объявляет — FPoseContext Context(this);
3436 Записывает в Context.Pose значение Pose
3437 Записывает в Context.Curve значение Curve
3439 Вызывает RegisterWatchedPose(Context, LinkID)
```

<a id="sym-1313963"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3442 · function

```
void FAnimInstanceProxy::RegisterWatchedPose(const FCSPose<FCompactPose> & Pose,const FBlendedCurve & Curve,int32 LinkID)
```

AST · строки 3442–3449

```
3444 Объявляет — FComponentSpacePoseContext Context(this);
3445 Записывает в Context.Pose значение Pose
3446 Записывает в Context.Curve значение Curve
3448 Вызывает RegisterWatchedPose(Context, LinkID)
```

<a id="sym-1313964"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3451 · function

```
void FAnimInstanceProxy::RegisterWatchedPose(const FPoseContext & PoseContext,int32 LinkID)
```

AST · строки 3451–3495

```
3453 Если (bIsBeingDebugged)
3455   Объявляет — FAnimBlueprintDebugData* DebugData = GetAnimBlueprintDebugData();
3456   Если (DebugData)
3458     Если (USkeletalMeshComponent* SkelMeshComponent = GetSkelMeshComponent())
3460       Перебор — for (FAnimNodePoseWatch& PoseWatch : DebugData->AnimNodePoseWatch)
3462         Если (PoseWatch.PoseWatch && PoseWatch.NodeID == LinkID)
3464           Записывает в PoseWatch.Object значение GetAnimInstanceObject()
3465           Вызывает PoseWatch.PoseWatch->SetIsNodeEnabled(true)
3467           Объявляет — TArray<FTransform> BoneTransforms;
3468           Вызывает BoneTransforms.AddUninitialized(PoseContext.Pose.GetBoneContainer().GetNumBones())
3470           Объявляет — TArray<FBoneIndexType> TmpRequiredBones;
3471           Вызывает TmpRequiredBones.Reserve(PoseContext.Pose.GetBoneContainer().GetNumBones())
3473           Перебор — for (FCompactPoseBoneIndex BoneIndex : PoseContext.Pose.ForEachBoneIndex())
3475             Объявляет — FMeshPoseBoneIndex MeshBoneIndex = PoseContext.Pose.GetBoneContainer().MakeMeshPoseIndex(BoneIndex);
3476             Записывает в BoneTransforms[MeshBoneIndex.GetInt()] значение PoseContext.Pose[BoneIndex]
3477             Вызывает TmpRequiredBones.Add(MeshBoneIndex.GetInt())
3480           Вызывает PoseWatch.SetPose(TmpRequiredBones, BoneTransforms)
3481           Вызывает PoseWatch.SetCurves(PoseContext.Curve)
3482           Вызывает PoseWatch.SetWorldTransform(SkelMeshComponent->GetComponentTransform())
3484           Объявляет — UE::Anim::FMeshAttributeContainer MeshAttributeContainer;
3485           Вызывает MeshAttributeContainer.CopyFrom(PoseContext.CustomAttributes, PoseContext.Pose.GetBoneContainer())
3486           Вызывает PoseWatch.SetAttributes(MeshAttributeContainer)
3488           Вызывает TRACE_ANIM_POSE_WATCH(*this, PoseWatch.PoseWatchPoseElement, PoseWatch.NodeID, PoseWatch.GetBoneTransforms(), PoseWatch.GetCurves(), PoseWatch.GetRequiredBones(), PoseWatch.GetWorldTransform(), PoseWatch.PoseWatchPoseElement->GetIsVisible())
3489           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1313965"></a>

## FAnimInstanceProxy::RegisterWatchedPose

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3497 · function

```
void FAnimInstanceProxy::RegisterWatchedPose(const FComponentSpacePoseContext & PoseContext,int32 LinkID)
```

AST · строки 3497–3532

```
3499 Если (bIsBeingDebugged)
3501   Объявляет — FAnimBlueprintDebugData* DebugData = GetAnimBlueprintDebugData();
3502   Если (DebugData)
3504     Если (USkeletalMeshComponent* SkelMeshComponent = GetSkelMeshComponent())
3506       Перебор — for (FAnimNodePoseWatch& PoseWatch : DebugData->AnimNodePoseWatch)
3508         Если (PoseWatch.PoseWatch && PoseWatch.NodeID == LinkID)
3510           Объявляет — FCompactPose TempPose;
3511           Вызывает FCSPose<FCompactPose>::ConvertComponentPosesToLocalPoses(PoseContext.Pose, TempPose)
3512           Записывает в PoseWatch.Object значение GetAnimInstanceObject()
3513           Вызывает PoseWatch.PoseWatch->SetIsNodeEnabled(true)
3515           Объявляет — const TArray<FTransform, FAnimStackAllocator>& BoneTransforms = TempPose.GetBones();
3516           Объявляет — const TArray<FBoneIndexType>& TmpRequiredBones = TempPose.GetBoneContainer().GetBoneIndicesArray();
3517           Вызывает PoseWatch.SetPose(TmpRequiredBones, BoneTransforms)
3518           Вызывает PoseWatch.SetCurves(PoseContext.Curve)
3519           Вызывает PoseWatch.SetWorldTransform(SkelMeshComponent->GetComponentTransform())
3521           Объявляет — UE::Anim::FMeshAttributeContainer MeshAttributeContainer;
3522           Вызывает MeshAttributeContainer.CopyFrom(PoseContext.CustomAttributes, TempPose.GetBoneContainer())
3523           Вызывает PoseWatch.SetAttributes(MeshAttributeContainer)
3525           Вызывает TRACE_ANIM_POSE_WATCH(*this, PoseWatch.PoseWatchPoseElement, PoseWatch.NodeID, PoseWatch.GetBoneTransforms(), PoseWatch.GetCurves(), PoseWatch.GetRequiredBones(), PoseWatch.GetWorldTransform(), PoseWatch.PoseWatchPoseElement->GetIsVisible())
3526           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1313966"></a>

## FAnimInstanceProxy::AddPoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3535 · function

```
FPoseSnapshot & FAnimInstanceProxy::AddPoseSnapshot(FName SnapshotName)
```

Границы Ctags · строки 3535–3550

```
3537 Объявляет — FPoseSnapshot* PoseSnapshot = PoseSnapshots.FindByPredicate([SnapshotName](const FPoseSnapshot& PoseData) { return PoseData.SnapshotName == SnapshotName; });
3538 Если (PoseSnapshot)
3541   Вызывает PoseSnapshot->Reset()
3543 Иначе
3546   Записывает в PoseSnapshot значение &PoseSnapshots[PoseSnapshots.AddDefaulted()]
3548 Записывает в PoseSnapshot->SnapshotName значение SnapshotName
3549 Возвращает *PoseSnapshot
```

<a id="sym-1313967"></a>

## FAnimInstanceProxy::AddPoseSnapshot::__anon280ee6230c02

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3537 · function

```
FAnimInstanceProxy::AddPoseSnapshot::__anon280ee6230c02(const FPoseSnapshot& PoseData)
```

Лямбда AST · строки 3537–3537

```
3537 Захват лямбды — [SnapshotName]
3537 Возвращает PoseData.SnapshotName == SnapshotName
```

<a id="sym-1313968"></a>

## FAnimInstanceProxy::RemovePoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3552 · function

```
void FAnimInstanceProxy::RemovePoseSnapshot(FName SnapshotName)
```

AST · строки 3552–3559

```
3554 Объявляет — int32 Index = PoseSnapshots.IndexOfByPredicate([SnapshotName](const FPoseSnapshot& PoseData) { return PoseData.SnapshotName == SnapshotName; });
3555 Если (Index != INDEX_NONE)
3557   Вызывает PoseSnapshots.RemoveAtSwap(Index)
```

<a id="sym-1313969"></a>

## FAnimInstanceProxy::RemovePoseSnapshot::__anon280ee6230d02

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3554 · function

```
FAnimInstanceProxy::RemovePoseSnapshot::__anon280ee6230d02(const FPoseSnapshot& PoseData)
```

Лямбда AST · строки 3554–3554

```
3554 Захват лямбды — [SnapshotName]
3554 Возвращает PoseData.SnapshotName == SnapshotName
```

<a id="sym-1313970"></a>

## FAnimInstanceProxy::GetPoseSnapshot

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3561 · function

```
const FPoseSnapshot * FAnimInstanceProxy::GetPoseSnapshot(FName SnapshotName) const
```

AST · строки 3561–3564

```
3563 Возвращает PoseSnapshots.FindByPredicate([SnapshotName](const FPoseSnapshot& PoseData) { return PoseData.SnapshotName == SnapshotName; })
```

<a id="sym-1313971"></a>

## FAnimInstanceProxy::GetPoseSnapshot::__anon280ee6230e02

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3563 · function

```
FAnimInstanceProxy::GetPoseSnapshot::__anon280ee6230e02(const FPoseSnapshot& PoseData)
```

Лямбда AST · строки 3563–3563

```
3563 Захват лямбды — [SnapshotName]
3563 Возвращает PoseData.SnapshotName == SnapshotName
```

<a id="sym-1313972"></a>

## FAnimInstanceProxy::ResetAnimationCurves

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3566 · function

```
void FAnimInstanceProxy::ResetAnimationCurves()
```

AST с фрагментами · строки 3566–3573

```
3568 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3569 Цикл — for (uint8 Index = 0; Index < (uint8)EAnimCurveType::MaxAnimCurveType; ++Index)
3571   Вызывает AnimationCurves[Index].Reset()
```

<a id="sym-1313973"></a>

## FAnimInstanceProxy::UpdateCurvesToEvaluationContext

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3575 · function

```
void FAnimInstanceProxy::UpdateCurvesToEvaluationContext(const FAnimationEvaluationContext & InContext)
```

AST с фрагментами · строки 3575–3609

```
3577 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3578 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateCurvesToEvaluationContext)
3581 Вызывает MaterialParametersToClear.Reset()
3582 Цикл — for(auto Iter = AnimationCurves[(uint8)EAnimCurveType::MaterialCurve].CreateConstIterator(); Iter; ++Iter)
3584   Вызывает MaterialParametersToClear.Add(Iter.Key())
3587 Вызывает ResetAnimationCurves()
3589 Вызывает InContext.Curve.ForEachElement([this](const UE::Anim::FCurveElement& InCurveElement) { AnimationCurves[(uint8)EAnimCurveType::AttributeCurve].Add(InCurveElement.Name, InCurveElement.Value); })
3594 Вызывает UE::Anim::FNamedValueArrayUtils::Intersection(InContext.Curve, RequiredBones->GetCurveFlags(), [this](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementFlags& InCurveFlagsElement) { if(EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget)) { AnimationCurves[(uint8)EAnimCurveType::MorphTargetCurve].Add(InCurveElement.Name, InCurveElement.Value); } if(EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::Material)) { const uint32 HashedName = GetTypeHash(InCurveElement.Name); MaterialParametersToClear.RemoveByHash(HashedName, InCurveElement.Name); AnimationCurves[(uint8)EAnimCurveType::MaterialCurve].AddByHash(HashedName, InCurveElement.Name, InCurveElement.Value); } })
```

<a id="sym-1313974"></a>

## FAnimInstanceProxy::UpdateCurvesToEvaluationContext::__anon280ee6230f02

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3590 · function

```
FAnimInstanceProxy::UpdateCurvesToEvaluationContext::__anon280ee6230f02(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 3590–3592

```
3589 Захват лямбды — [this]
3591 Вызывает AnimationCurves[(uint8)EAnimCurveType::AttributeCurve].Add(InCurveElement.Name, InCurveElement.Value)
```

<a id="sym-1313975"></a>

## FAnimInstanceProxy::UpdateCurvesToEvaluationContext::__anon280ee6231002

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3596 · function

```
FAnimInstanceProxy::UpdateCurvesToEvaluationContext::__anon280ee6231002(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementFlags& InCurveFlagsElement)
```

Лямбда AST · строки 3596–3608

```
3595 Захват лямбды — [this]
3597 Если (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget))
3599   Вызывает AnimationCurves[(uint8)EAnimCurveType::MorphTargetCurve].Add(InCurveElement.Name, InCurveElement.Value)
3602 Если (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::Material))
3604   Объявляет — const uint32 HashedName = GetTypeHash(InCurveElement.Name);
3605   Вызывает MaterialParametersToClear.RemoveByHash(HashedName, InCurveElement.Name)
3606   Вызывает AnimationCurves[(uint8)EAnimCurveType::MaterialCurve].AddByHash(HashedName, InCurveElement.Name, InCurveElement.Value)
```

<a id="sym-1313976"></a>

## FAnimInstanceProxy::UpdateCurvesPostEvaluation

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3611 · function

```
void FAnimInstanceProxy::UpdateCurvesPostEvaluation(USkeletalMeshComponent * SkelMeshComp)
```

AST с фрагментами · строки 3611–3632

```
3613 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3614 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateCurvesPostEvaluation)
3617 Перебор — for(FName MaterialParameterToClear : MaterialParametersToClear)
3620   Объявляет — float DefaultValue = SkelMeshComp->GetScalarParameterDefaultValue(MaterialParameterToClear);
3621   Вызывает AnimationCurves[(uint8)EAnimCurveType::MaterialCurve].Add(MaterialParameterToClear, DefaultValue)
3625 Вызывает SkelMeshComp->ApplyAnimationCurvesToComponent(&AnimationCurves[(uint8)EAnimCurveType::MaterialCurve], &AnimationCurves[(uint8)EAnimCurveType::MorphTargetCurve])
3628 Перебор — for(FName MaterialParameterToClear : MaterialParametersToClear)
3630   Вызывает AnimationCurves[(uint8)EAnimCurveType::MaterialCurve].Remove(MaterialParameterToClear)
```

<a id="sym-1313977"></a>

## FAnimInstanceProxy::HasActiveCurves

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3634 · function

```
bool FAnimInstanceProxy::HasActiveCurves() const
```

AST · строки 3634–3644

```
3636 Перебор — for(const TMap<FName, float>& AnimationCurveMap : AnimationCurves)
3638   Если (AnimationCurveMap.Num() > 0)
3640     Возвращает true
3643 Возвращает false
```

<a id="sym-1313978"></a>

## FAnimInstanceProxy::AddCurveValue

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3646 · function

```
void FAnimInstanceProxy::AddCurveValue(const FName & CurveName,float Value,bool bMorphtarget,bool bMaterial)
```

AST с фрагментами · строки 3646–3691

```
3648 Операция — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() // save curve value, it will overwrite if same exists, //CurveValues.Add(CurveName, Value); float* CurveValPtr = AnimationCurves[(uint8)EAnimCurveType::AttributeCurve].Find(CurveName)
3653 Если ( CurveValPtr )
3657   Записывает в *CurveValPtr значение Value
3659 Иначе
3661   Вызывает AnimationCurves[(uint8)EAnimCurveType::AttributeCurve].Add(CurveName, Value)
3664 Если (bMorphtarget)
3666   Записывает в CurveValPtr значение AnimationCurves[(uint8)EAnimCurveType::MorphTargetCurve].Find(CurveName)
3667   Если (CurveValPtr)
3671     Записывает в *CurveValPtr значение Value
3673   Иначе
3675     Вызывает AnimationCurves[(uint8)EAnimCurveType::MorphTargetCurve].Add(CurveName, Value)
3678 Если (bMaterial)
3680   Вызывает MaterialParametersToClear.Remove(CurveName)
3681   Записывает в CurveValPtr значение AnimationCurves[(uint8)EAnimCurveType::MaterialCurve].Find(CurveName)
3682   Если (CurveValPtr)
3684     Записывает в *CurveValPtr значение Value
3686   Иначе
3688     Вызывает AnimationCurves[(uint8)EAnimCurveType::MaterialCurve].Add(CurveName, Value)
```

<a id="sym-1313979"></a>

## FAnimInstanceProxy::GetAnimBlueprintDebugData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3693 · function

```
FAnimBlueprintDebugData * FAnimInstanceProxy::GetAnimBlueprintDebugData() const
```

AST · строки 3693–3704

```
3695 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3696   Если (bIsBeingDebugged)
3698     Объявляет — UAnimBlueprint* AnimBP = GetAnimBlueprint();
3699     Возвращает AnimBP ? AnimBP->GetDebugData() : nullptr
3703 Возвращает nullptr
```

<a id="sym-1313980"></a>

## FAnimInstanceProxy::InitializeInputProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3706 · function

```
void FAnimInstanceProxy::InitializeInputProxy(FAnimInstanceProxy * InputProxy,UAnimInstance * InAnimInstance)
```

AST · строки 3706–3712

```
3708 Если (InAnimInstance && InputProxy)
3710   Вызывает InputProxy->Initialize(InAnimInstance)
```

<a id="sym-1313981"></a>

## FAnimInstanceProxy::GatherInputProxyDebugData

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3714 · function

```
void FAnimInstanceProxy::GatherInputProxyDebugData(FAnimInstanceProxy * InputProxy,FNodeDebugData & DebugData)
```

AST · строки 3714–3720

```
3716 Если (InputProxy)
3718   Вызывает InputProxy->GatherDebugData(DebugData)
```

<a id="sym-1313982"></a>

## FAnimInstanceProxy::CacheBonesInputProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3722 · function

```
void FAnimInstanceProxy::CacheBonesInputProxy(FAnimInstanceProxy * InputProxy)
```

AST · строки 3722–3728

```
3724 Если (InputProxy)
3726   Вызывает InputProxy->CacheBones()
```

<a id="sym-1313983"></a>

## FAnimInstanceProxy::UpdateInputProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3730 · function

```
void FAnimInstanceProxy::UpdateInputProxy(FAnimInstanceProxy * InputProxy,const FAnimationUpdateContext & Context)
```

AST · строки 3730–3736

```
3732 Если (InputProxy)
3734   Вызывает InputProxy->UpdateAnimationNode(Context)
```

<a id="sym-1313984"></a>

## FAnimInstanceProxy::EvaluateInputProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3738 · function

```
void FAnimInstanceProxy::EvaluateInputProxy(FAnimInstanceProxy * InputProxy,FPoseContext & Output)
```

AST · строки 3738–3747

```
3740 Если (InputProxy)
3742   Если (!InputProxy->Evaluate(Output))
3744     Вызывает Output.ResetToRefPose()
```

<a id="sym-1313985"></a>

## FAnimInstanceProxy::ResetCounterInputProxy

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3749 · function

```
void FAnimInstanceProxy::ResetCounterInputProxy(FAnimInstanceProxy * InputProxy)
```

AST · строки 3749–3757

```
3751 Если (InputProxy)
3753   Вызывает InputProxy->UpdateCounter.Reset()
3754   Вызывает InputProxy->EvaluationCounter.Reset()
3755   Вызывает InputProxy->CachedBonesCounter.Reset()
```

<a id="sym-1313986"></a>

## FAnimInstanceProxy::ForEachStateMachine

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3759 · function

```
void FAnimInstanceProxy::ForEachStateMachine(const TFunctionRef<void (FAnimNode_StateMachine &)> & Functor)
```

AST · строки 3759–3777

```
3761 Если (AnimClassInterface)
3763   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
3764   Цикл — for (int32 MachineIndex = 0; MachineIndex < AnimNodeProperties.Num(); MachineIndex++)
3766     Объявляет — FStructProperty* Property = AnimNodeProperties[AnimNodeProperties.Num() - 1 - MachineIndex];
3767     Если (Property && Property->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
3769       Объявляет — FAnimNode_StateMachine* StateMachine = Property->ContainerPtrToValuePtr<FAnimNode_StateMachine>(AnimInstanceObject);
3770       Если (StateMachine)
3772         Вызывает Functor(*StateMachine)
```

<a id="sym-1313987"></a>

## FAnimInstanceProxy::SetInterpolationOverride

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3779 · function

```
void FAnimInstanceProxy::SetInterpolationOverride(TOptional<EAnimInterpolationType> InterpolationType)
```

Выполняет присваивание InterpolationOverride из InterpolationType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3779–3782

```
3781 Записывает в InterpolationOverride значение InterpolationType
```

<a id="sym-1313988"></a>

## FAnimInstanceProxy::GetInterpolationOverride

Source/Runtime/Engine/Private/Animation/AnimInstanceProxy.cpp, строка 3784 · function

```
TOptional<EAnimInterpolationType> FAnimInstanceProxy::GetInterpolationOverride() const
```

AST · строки 3784–3787

```
3786 Возвращает InterpolationOverride
```

<a id="sym-1313989"></a>

## FFIRFilter::GetInterpolationCoefficient

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 9 · function

```
float FFIRFilter::GetInterpolationCoefficient(EFilterInterpolationType InterpolationType,int32 CoefficientIndex) const
```

AST · строки 9–25

```
11 Объявляет — const float Step = GetStep();
13 Выбор ветви — switch (InterpolationType)
15   Ветка BSIT_Average
16     Возвращает Step
17   Ветка BSIT_Linear
18     Возвращает Step*CoefficientIndex
19   Ветка BSIT_Cubic
20     Возвращает Step*Step*Step*CoefficientIndex
21   Ветка default
23     Возвращает 0.f
```

<a id="sym-1313990"></a>

## FFIRFilter::CalculateCoefficient

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 27 · function

```
void FFIRFilter::CalculateCoefficient(EFilterInterpolationType InterpolationType)
```

AST · строки 27–47

```
29 Если ( IsValid() )
31   Объявляет — float Sum=0.f;
32   Цикл — for (int32 I=0; I != Coefficients.Num(); ++I)
34     Записывает в Coefficients[I] значение GetInterpolationCoefficient(InterpolationType, I)
35     Обновляет Sum операцией += с Coefficients[I]
39   Если ( fabs(Sum-1.f) > ZERO_ANIMWEIGHT_THRESH )
41     Цикл — for (int32 I=0; I != Coefficients.Num(); ++I)
43       Обновляет Coefficients[I] операцией /= с Sum
```

<a id="sym-1313991"></a>

## FFIRFilter::GetFilteredData

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 49 · function

```
float FFIRFilter::GetFilteredData(float Input)
```

AST · строки 49–66

```
51 Если ( IsValid() )
53   Записывает в FilterData[CurrentStack] значение Input
54   Объявляет — float Result = CalculateFilteredOutput();
55   Если (++CurrentStack > FilterData.Num() - 1)
57     Записывает в CurrentStack значение 0
60   Записывает в LastOutput значение Result
61   Возвращает Result
64 Записывает в LastOutput значение Input
65 Возвращает Input
```

<a id="sym-1313992"></a>

## FFIRFilter::CalculateFilteredOutput

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 68 · function

```
float FFIRFilter::CalculateFilteredOutput() const
```

AST · строки 68–83

```
70 Объявляет — float Output = 0.f;
71 Объявляет — int32 StackIndex = CurrentStack;
73 Цикл — for ( int32 I=Coefficients.Num()-1; I>=0; --I )
75   Обновляет Output операцией += с FilterData[StackIndex]*Coefficients[I]
76   Если (--StackIndex < 0)
78     Записывает в StackIndex значение FilterData.Num() - 1
82 Возвращает Output
```

<a id="sym-1313993"></a>

## FFIRFilterTimeBased::GetSafeCurrentStackIndex

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 88 · function

```
int32 FFIRFilterTimeBased::GetSafeCurrentStackIndex()
```

AST · строки 88–123

```
91 Вызывает check ( CurrentStackIndex < FilterData.Num() )
94 Если ( !FilterData[CurrentStackIndex].IsValid() )
96   Возвращает CurrentStackIndex
104 Цикл — for (int32 I=0; I != FilterData.Num(); ++I)
106   Объявляет — int32 NewIndex = CurrentStackIndex + I;
107   Если (NewIndex >= FilterData.Num())
109     Записывает в NewIndex значение NewIndex - FilterData.Num()
112   Если ( !FilterData[NewIndex].IsValid() )
114     Возвращает NewIndex
120 Объявляет — const int32 NewIndex = FilterData.Num();
121 Вызывает FilterData.AddZeroed(5)
122 Возвращает NewIndex
```

<a id="sym-1313994"></a>

## FFIRFilterTimeBased::RefreshValidFilters

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 125 · function

```
void FFIRFilterTimeBased::RefreshValidFilters()
```

AST · строки 125–141

```
127 Если (FilterData.IsEmpty())
129   Вызывает FilterData.Empty(10)
130   Вызывает FilterData.AddZeroed(10)
131   Записывает в CurrentStackIndex значение 0
133 Иначе
136   Цикл — for (int32 I=0; I != FilterData.Num(); ++I)
138     Вызывает FilterData[I].EnsureTimeIsValid(CurrentTime, WindowDuration)
```

<a id="sym-1313995"></a>

## FFIRFilterTimeBased::WrapToValue

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 143 · function

```
void FFIRFilterTimeBased::WrapToValue(float Input,float Range)
```

AST · строки 143–180

```
145 Если (Range <= 0.0f)
147   Завершает вызов без значения
149 Объявляет — float HalfRange = Range / 2.0f;
151 Выбор ветви — switch (InterpolationType)
153   Ветка BSIT_ExponentialDecay
154   Ветка BSIT_SpringDamper
156     Если (FilterData.Num() != 0)
158       Записывает в FilterData[0].Input значение FMath::Wrap(FilterData[0].Input, Input - HalfRange, Input + HalfRange)
161     Выходит из ближайшего цикла или switch — break;
162   Ветка default
164     Если (IsValid())
166       Объявляет — float NewLastOutput = FMath::Wrap(LastOutput, Input - HalfRange, Input + HalfRange);
167       Объявляет — float Delta = NewLastOutput - LastOutput;
168       Если (Delta)
170         Записывает в LastOutput значение NewLastOutput
171         Цикл — for (int32 Index = 0; Index != FilterData.Num() ; ++Index)
173           Обновляет FilterData[Index].Input операцией += с Delta
178     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1313996"></a>

## FFIRFilterTimeBased::SetToValue

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 182 · function

```
void FFIRFilterTimeBased::SetToValue(float Value)
```

AST · строки 182–190

```
184 Записывает в LastOutput значение Value
186 Если (FilterData.Num() > 0)
188   Записывает в FilterData[0].Input значение Value
```

<a id="sym-1313997"></a>

## FFIRFilterTimeBased::UpdateAndGetFilteredData

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 192 · function

```
float FFIRFilterTimeBased::UpdateAndGetFilteredData(float Input,float DeltaTime)
```

AST · строки 192–297

```
197 Если (WindowDuration <= 0.0f)
199   Записывает в LastOutput значение Input
200   Возвращает Input
203 Если (DeltaTime > UE_KINDA_SMALL_NUMBER)
205   Объявляет — float Result;
206   Обновляет CurrentTime операцией += с DeltaTime
208   Выбор ветви — switch (InterpolationType)
210     Ветка BSIT_ExponentialDecay
212       Если (FilterData.Num() != 1)
214         Вызывает FilterData.Empty(1)
215         Вызывает FilterData.Push(FFilterData(Input, 0.0f))
217       Объявляет — const float OrigValue = FilterData[0].Input;
218       Вызывает FMath::ExponentialSmoothingApprox(FilterData[0].Input, Input, DeltaTime, WindowDuration / UE_EULERS_NUMBER)
219       Если (MaxSpeed > 0.0f)
222         Записывает в FilterData[0].Input значение FMath::Clamp(FilterData[0].Input, OrigValue - MaxSpeed * DeltaTime, OrigValue + MaxSpeed * DeltaTime)
225       Записывает в Result значение FilterData[0].Input
227       Выходит из ближайшего цикла или switch — break;
228     Ветка BSIT_SpringDamper
230       Если (FilterData.Num() != 2)
232         Вызывает FilterData.Empty(2)
234         Вызывает FilterData.Push(FFilterData(Input, 0.0f))
235         Вызывает FilterData.Push(FFilterData(0.0f, 0.0f))
237       Объявляет — const float OrigValue = FilterData[0].Input;
238       Вызывает FMath::SpringDamperSmoothing(FilterData[0].Input, FilterData[1].Input, Input, 0.0f, DeltaTime, WindowDuration / UE_EULERS_NUMBER, DampingRatio)
240       Если (MaxSpeed > 0.0f)
243         Записывает в FilterData[0].Input значение FMath::Clamp(FilterData[0].Input, OrigValue - MaxSpeed * DeltaTime, OrigValue + MaxSpeed * DeltaTime)
245         Записывает в FilterData[1].Input значение FMath::Clamp(FilterData[1].Input, -MaxSpeed, MaxSpeed)
247       Если (bClamp)
250         Если (FilterData[0].Input > MaxValue)
252           Записывает в FilterData[0].Input значение MaxValue
253           Если (FilterData[1].Input > 0.0f)
255             Записывает в FilterData[1].Input значение 0.0f
258         Если (FilterData[0].Input < MinValue)
260           Записывает в FilterData[0].Input значение MinValue
261           Если (FilterData[1].Input < 0.0f)
263             Записывает в FilterData[1].Input значение 0.0f
267       Записывает в Result значение FilterData[0].Input
269       Выходит из ближайшего цикла или switch — break;
270     Ветка default
273       Если (IsValid())
275         Вызывает RefreshValidFilters()
277         Записывает в CurrentStackIndex значение GetSafeCurrentStackIndex()
278         Вызывает FilterData[CurrentStackIndex].SetInput(Input, CurrentTime)
279         Записывает в Result значение CalculateFilteredOutput()
280         Если (++CurrentStackIndex > FilterData.Num() - 1)
282           Записывает в CurrentStackIndex значение 0
285       Иначе
287         Записывает в Result значение Input
290       Выходит из ближайшего цикла или switch — break;
292   Записывает в LastOutput значение Result
293   Возвращает Result
296 Возвращает LastOutput
```

<a id="sym-1313998"></a>

## FFIRFilterTimeBased::GetInterpolationCoefficient

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 299 · function

```
float FFIRFilterTimeBased::GetInterpolationCoefficient(const FFilterData & Data) const
```

AST · строки 299–324

```
301 Если (Data.IsValid())
303   Объявляет — const float Diff = Data.Diff(CurrentTime);
304   Если (Diff<=WindowDuration)
306     Выбор ветви — switch(InterpolationType)
308       Ветка BSIT_Average
309         Возвращает 1.f
310       Ветка BSIT_Linear
311         Возвращает 1.f - Diff/WindowDuration
312       Ветка BSIT_Cubic
313         Возвращает 1.f - FMath::Cube(Diff/WindowDuration)
314       Ветка BSIT_EaseInOut
316         Возвращает 1.0f - 4.0f * FMath::Square(Diff/WindowDuration - 0.5f)
317       Ветка default
318         Выходит из ближайшего цикла или switch — break;
323 Возвращает 0.f
```

<a id="sym-1313999"></a>

## FFIRFilterTimeBased::CalculateFilteredOutput

Source/Runtime/Engine/Private/Animation/AnimInterpFilter.cpp, строка 326 · function

```
float FFIRFilterTimeBased::CalculateFilteredOutput()
```

AST · строки 326–341

```
328 Вызывает check ( IsValid() )
329 Объявляет — float SumCoefficient = 0.f;
330 Объявляет — float SumInputs = 0.f;
331 Цикл — for (int32 I=0; I != FilterData.Num(); ++I)
333   Объявляет — const float Coefficient = GetInterpolationCoefficient(FilterData[I]);
334   Если (Coefficient > 0.f)
336     Обновляет SumCoefficient операцией += с Coefficient
337     Обновляет SumInputs операцией += с Coefficient * FilterData[I].Input
340 Возвращает SumCoefficient > 0.f ? SumInputs/SumCoefficient : 0.f
```

<a id="sym-1314000"></a>

## FAnimLinkableElement::Clear

Source/Runtime/Engine/Private/Animation/AnimLinkableElement.cpp, строка 8 · function

```
void FAnimLinkableElement::Clear()
```

AST · строки 8–15

```
10 Вызывает ChangeLinkMethod(EAnimLinkMethod::Absolute)
11 Записывает в LinkedSequence значение nullptr
12 Записывает в SegmentBeginTime значение -1.0f
13 Записывает в SegmentLength значение -1.0f
14 Записывает в SegmentIndex значение INDEX_NONE
```

