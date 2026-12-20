# Записи 828001–829000

[По модулям](README.md) · [Предыдущий том](symbols-0828.md) · [Следующий том](symbols-0830.md)

<a id="sym-828001"></a>

## UActorModifierCoreStack::ContainsModifierAfter::__anon6d2d6f260b02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 467 · function

```
bool UActorModifierCoreStack::ContainsModifierAfter::__anon6d2d6f260b02(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 467–481

```
466 Захват лямбды — [InSearchName, InAfterModifier, &bFound, &bAfter]
468 Если (InModifier == InAfterModifier)
470   Записывает в bAfter значение true
471   Возвращает true
474 Если (bAfter && InModifier && InModifier->GetModifierName() == InSearchName)
476   Записывает в bFound значение true
477   Возвращает false
480 Возвращает true
```

<a id="sym-828002"></a>

## UActorModifierCoreStack::ContainsModifierAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 486 · function

```
bool UActorModifierCoreStack::ContainsModifierAfter(const UActorModifierCoreBase * InSearchModifier,const UActorModifierCoreBase * InAfterModifier) const
```

AST · строки 486–513

```
488 Если (!IsValid(InAfterModifier))
490   Возвращает ContainsModifier(InSearchModifier)
493 Объявляет — bool bFound = false;
494 Объявляет — bool bAfter = false;
495 Вызывает ProcessFunction([InSearchModifier, InAfterModifier, &bFound, &bAfter](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == InAfterModifier) { bAfter = true; return true; } if (bAfter && InModifier && InModifier == InSearchModifier) { bFound = true; return false; } return true; })
512 Возвращает bFound
```

<a id="sym-828003"></a>

## UActorModifierCoreStack::ContainsModifierAfter::__anon6d2d6f260c02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 496 · function

```
bool UActorModifierCoreStack::ContainsModifierAfter::__anon6d2d6f260c02(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 496–510

```
495 Захват лямбды — [InSearchModifier, InAfterModifier, &bFound, &bAfter]
497 Если (InModifier == InAfterModifier)
499   Записывает в bAfter значение true
500   Возвращает true
503 Если (bAfter && InModifier && InModifier == InSearchModifier)
505   Записывает в bFound значение true
506   Возвращает false
509 Возвращает true
```

<a id="sym-828004"></a>

## UActorModifierCoreStack::CloneModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 515 · function

```
UActorModifierCoreBase * UActorModifierCoreStack::CloneModifier(FActorModifierCoreStackCloneOp & InCloneOp)
```

AST · строки 515–717

```
517 Если (IsModifierStackFrozen())
519   Если (InCloneOp.FailReason)
521     Записывает в *InCloneOp.FailReason значение LOCTEXT("CloneFailed_FrozenStack", "Modifier Stack is Frozen")
523   Возвращает nullptr
526 Объявляет — UActorModifierCoreBase* NewInsertedModifier = nullptr;
528 Если (!IsValid(InCloneOp.CloneModifier) || InCloneOp.CloneModifier->GetModifiedActor() == GetModifiedActor())
530   Возвращает NewInsertedModifier
533 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
535 Если (!ModifierSubsystem)
537   Возвращает NewInsertedModifier
542 Объявляет — UActorModifierCoreBase* InsertBeforeModifier = nullptr;
545 Объявляет — int32 InsertIdx = INDEX_NONE;
547 Если (InCloneOp.ClonePosition == EActorModifierCoreStackPosition::Before)
550   Если (!IsValid(InCloneOp.ClonePositionContext))
552     Записывает в InsertIdx значение Modifiers.Num()
553     Записывает в InsertBeforeModifier значение nullptr
555   Иначе
557     Записывает в InsertIdx значение Modifiers.Find(InCloneOp.ClonePositionContext)
558     Записывает в InsertBeforeModifier значение InCloneOp.ClonePositionContext
561 Иначе
561   Если (InCloneOp.ClonePosition == EActorModifierCoreStackPosition::After)
564     Если (!IsValid(InCloneOp.ClonePositionContext))
566       Записывает в InsertIdx значение 0
567       Записывает в InsertBeforeModifier значение Modifiers.IsValidIndex(0) ? Modifiers[0] : nullptr
569     Иначе
571       Записывает в InsertIdx значение Modifiers.Find(InCloneOp.ClonePositionContext)
572       Если (InsertIdx != INDEX_NONE)
574         Обновляет InsertIdx операцией += с 1
575         Записывает в InsertBeforeModifier значение Modifiers.IsValidIndex(InsertIdx) ? Modifiers[InsertIdx] : nullptr
580 Если (InsertIdx == INDEX_NONE)
582   Если (InCloneOp.FailReason)
584     Записывает в *InCloneOp.FailReason значение FText::Format( LOCTEXT("CloneModifierNotFound", "Could not clone modifier {0} in this stack"), FText::FromName(InCloneOp.CloneModifier->GetModifierName()))
589   Возвращает NewInsertedModifier
593 Объявляет — TArray<FName> OutRequiredModifiers;
594 Если (!ModifierSubsystem->BuildModifierDependencies(InCloneOp.CloneModifier->GetModifierName(), OutRequiredModifiers) || OutRequiredModifiers.IsEmpty())
596   Если (InCloneOp.FailReason)
598     Записывает в *InCloneOp.FailReason значение FText::Format( LOCTEXT("InvalidModifierDependencies", "Could not build modifier dependencies for modifier {0}"), FText::FromName(InCloneOp.CloneModifier->GetModifierName()))
603   Возвращает NewInsertedModifier
607 Объявляет — const TSet<FName> AllowedModifiers = ModifierSubsystem->GetAllowedModifiers(GetModifiedActor(), InsertBeforeModifier, EActorModifierCoreStackPosition::Before);
610 Если (!AllowedModifiers.Contains(InCloneOp.CloneModifier->GetModifierName()))
612   Если (InCloneOp.FailReason)
614     Записывает в *InCloneOp.FailReason значение FText::Format( LOCTEXT("UnsupportedModifier", "Modifier {0} is not supported by this stack"), FText::FromName(InCloneOp.CloneModifier->GetModifierName()))
619   Возвращает NewInsertedModifier
623 Цикл — for (int32 Idx = OutRequiredModifiers.Num() - 2; Idx >= 0; Idx--)
625   Объявляет — const FName& RequiredModifier = OutRequiredModifiers[Idx];
628   Если (ContainsModifierBefore(RequiredModifier, InsertBeforeModifier))
630     Вызывает OutRequiredModifiers.RemoveAt(Idx)
631     Переходит к следующей итерации — continue;
635   Если (AllowedModifiers.Contains(RequiredModifier))
637     Переходит к следующей итерации — continue;
640   Если (InCloneOp.FailReason)
642     Записывает в *InCloneOp.FailReason значение FText::Format( LOCTEXT("UnsupportedModifierDependencies", "Required modifier {0} is not supported by this stack"), FText::FromName(RequiredModifier))
647   Возвращает NewInsertedModifier
650 Ветка препроцессора — #if WITH_EDITOR
651   Вызывает Modify()
655 Перебор — for (const FName& RequireModifier : OutRequiredModifiers)
658   Объявляет — FText FailReason;
659   Объявляет — UActorModifierCoreBase* NewModifier = nullptr;
660   Если (RequireModifier == InCloneOp.CloneModifier->GetModifierName())
662     Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(InCloneOp.CloneModifier, this);
663     Записывает в NewModifier значение Cast<UActorModifierCoreBase>(StaticDuplicateObjectEx(Parameters))
664     Записывает в NewModifier->ModifiedActor значение GetModifiedActor()
666   Иначе
668     Записывает в NewModifier значение ModifierSubsystem->CreateModifierInstance(RequireModifier, this, FailReason, InsertBeforeModifier)
671   Если (NewModifier)
673     Вызывает Modifiers.Insert(NewModifier, InsertIdx)
676     Вызывает NewModifier->InitializeModifier(EActorModifierCoreEnableReason::User)
679     Ветка препроцессора — #if WITH_EDITOR
680       Вызывает NewModifier->Modify()
683     Операция — InsertIdx++
685     Если (NewModifier->GetModifierName() == InCloneOp.CloneModifier->GetModifierName())
687       Записывает в NewInsertedModifier значение NewModifier
689     Иначе
689       Если (InCloneOp.AddedDependencies)
691         Вызывает InCloneOp.AddedDependencies->Add(NewModifier)
694   Иначе
696     Если (InCloneOp.FailReason)
698       Записывает в *InCloneOp.FailReason значение FailReason
700     Возвращает nullptr
704 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Clone modifier %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *InCloneOp.CloneModifier->GetModifierName().ToString())
711 Вызывает MarkModifierDirty()
714 Вызывает ScheduleModifierOptimization(true)
716 Возвращает NewInsertedModifier
```

<a id="sym-828005"></a>

## UActorModifierCoreStack::InsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 719 · function

```
UActorModifierCoreBase * UActorModifierCoreStack::InsertModifier(FActorModifierCoreStackInsertOp & InInsertOp)
```

AST · строки 719–909

```
721 Если (IsModifierStackFrozen())
723   Если (InInsertOp.FailReason)
725     Записывает в *InInsertOp.FailReason значение LOCTEXT("InsertFailed_FrozenStack", "Modifier Stack is Frozen")
727   Возвращает nullptr
730 Объявляет — UActorModifierCoreBase* NewInsertedModifier = nullptr;
732 Если (InInsertOp.NewModifierName.IsNone())
734   Возвращает NewInsertedModifier
737 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
739 Если (!ModifierSubsystem)
741   Возвращает NewInsertedModifier
746 Объявляет — UActorModifierCoreBase* InsertBeforeModifier = nullptr;
749 Объявляет — int32 InsertIdx = INDEX_NONE;
751 Если (InInsertOp.InsertPosition == EActorModifierCoreStackPosition::Before)
754   Если (!IsValid(InInsertOp.InsertPositionContext))
756     Записывает в InsertIdx значение Modifiers.Num()
757     Записывает в InsertBeforeModifier значение nullptr
759   Иначе
761     Записывает в InsertIdx значение Modifiers.Find(InInsertOp.InsertPositionContext)
762     Записывает в InsertBeforeModifier значение InInsertOp.InsertPositionContext
765 Иначе
765   Если (InInsertOp.InsertPosition == EActorModifierCoreStackPosition::After)
768     Если (!IsValid(InInsertOp.InsertPositionContext))
770       Записывает в InsertIdx значение 0
771       Записывает в InsertBeforeModifier значение Modifiers.IsValidIndex(0) ? Modifiers[0] : nullptr
773     Иначе
775       Записывает в InsertIdx значение Modifiers.Find(InInsertOp.InsertPositionContext)
776       Если (InsertIdx != INDEX_NONE)
778         Обновляет InsertIdx операцией += с 1
779         Записывает в InsertBeforeModifier значение Modifiers.IsValidIndex(InsertIdx) ? Modifiers[InsertIdx] : nullptr
784 Если (InsertIdx == INDEX_NONE)
786   Если (InInsertOp.FailReason)
788     Записывает в *InInsertOp.FailReason значение FText::Format( LOCTEXT("InsertModifierNotFound", "Could not insert modifier {0} in this stack"), FText::FromName(InInsertOp.NewModifierName))
793   Возвращает NewInsertedModifier
797 Объявляет — TArray<FName> OutRequiredModifiers;
798 Если (!ModifierSubsystem->BuildModifierDependencies(InInsertOp.NewModifierName, OutRequiredModifiers) || OutRequiredModifiers.IsEmpty())
800   Если (InInsertOp.FailReason)
802     Записывает в *InInsertOp.FailReason значение FText::Format( LOCTEXT("InvalidModifierDependencies", "Could not build modifier dependencies for modifier {0}"), FText::FromName(InInsertOp.NewModifierName))
807   Возвращает NewInsertedModifier
811 Объявляет — const TSet<FName> AllowedModifiers = ModifierSubsystem->GetAllowedModifiers(GetModifiedActor(), InsertBeforeModifier, EActorModifierCoreStackPosition::Before);
814 Если (!AllowedModifiers.Contains(InInsertOp.NewModifierName))
816   Если (InInsertOp.FailReason)
818     Записывает в *InInsertOp.FailReason значение FText::Format( LOCTEXT("UnsupportedModifier", "Modifier {0} is not supported by this stack"), FText::FromName(InInsertOp.NewModifierName))
823   Возвращает NewInsertedModifier
827 Цикл — for (int32 Idx = OutRequiredModifiers.Num() - 2; Idx >= 0; Idx--)
829   Объявляет — const FName& RequiredModifier = OutRequiredModifiers[Idx];
832   Если (ContainsModifierBefore(RequiredModifier, InsertBeforeModifier))
834     Вызывает OutRequiredModifiers.RemoveAt(Idx)
835     Переходит к следующей итерации — continue;
839   Если (AllowedModifiers.Contains(RequiredModifier))
841     Переходит к следующей итерации — continue;
844   Если (InInsertOp.FailReason)
846     Записывает в *InInsertOp.FailReason значение FText::Format( LOCTEXT("UnsupportedModifierDependencies", "Required modifier {0} is not supported by this stack"), FText::FromName(RequiredModifier))
851   Возвращает NewInsertedModifier
854 Ветка препроцессора — #if WITH_EDITOR
855   Вызывает Modify()
859 Перебор — for (const FName& RequireModifier : OutRequiredModifiers)
862   Объявляет — FText FailReason;
863   Если (UActorModifierCoreBase* NewModifier = ModifierSubsystem->CreateModifierInstance(RequireModifier, this, FailReason, InsertBeforeModifier))
865     Вызывает Modifiers.Insert(NewModifier, InsertIdx)
868     Вызывает NewModifier->InitializeModifier(EActorModifierCoreEnableReason::User)
871     Ветка препроцессора — #if WITH_EDITOR
872       Вызывает NewModifier->Modify()
875     Операция — InsertIdx++
877     Если (NewModifier->GetModifierName() == InInsertOp.NewModifierName)
879       Записывает в NewInsertedModifier значение NewModifier
881     Иначе
881       Если (InInsertOp.AddedDependencies)
883         Вызывает InInsertOp.AddedDependencies->Add(NewModifier)
886   Иначе
888     Если (InInsertOp.FailReason)
890       Записывает в *InInsertOp.FailReason значение FailReason
892     Возвращает nullptr
896 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Insert modifier %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *InInsertOp.NewModifierName.ToString())
903 Вызывает MarkModifierDirty()
906 Вызывает ScheduleModifierOptimization(true)
908 Возвращает NewInsertedModifier
```

<a id="sym-828006"></a>

## UActorModifierCoreStack::MoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 911 · function

```
bool UActorModifierCoreStack::MoveModifier(FActorModifierCoreStackMoveOp & InMoveOp)
```

AST · строки 911–1183

```
913 Если (IsModifierStackFrozen())
915   Если (InMoveOp.FailReason)
917     Записывает в *InMoveOp.FailReason значение LOCTEXT("MoveFailed_FrozenStack", "Modifier Stack is Frozen")
919   Возвращает false
922 Если (!IsValid(InMoveOp.MoveModifier))
924   Возвращает false
928 Если (InMoveOp.MoveModifier == InMoveOp.MovePositionContext)
930   Возвращает false
933 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
935 Если (!ModifierSubsystem)
937   Возвращает false
940 Объявляет — const int32 CurrentIdx = Modifiers.Find(InMoveOp.MoveModifier);
942 Если (CurrentIdx == INDEX_NONE)
944   Если (InMoveOp.FailReason)
946     Записывает в *InMoveOp.FailReason значение FText::Format( LOCTEXT("MoveSourceModifierNotFound", "Could not move modifier {0} in this stack"), FText::FromName(InMoveOp.MoveModifier->GetModifierName()))
951   Возвращает false
955 Объявляет — UActorModifierCoreBase* MoveBeforeModifier = nullptr;
958 Объявляет — int32 MoveIdx = INDEX_NONE;
960 Если (InMoveOp.MovePosition == EActorModifierCoreStackPosition::Before)
963   Если (!IsValid(InMoveOp.MovePositionContext))
965     Записывает в MoveIdx значение Modifiers.Num()
966     Записывает в MoveBeforeModifier значение nullptr
968   Иначе
970     Записывает в MoveIdx значение Modifiers.Find(InMoveOp.MovePositionContext)
971     Записывает в MoveBeforeModifier значение InMoveOp.MovePositionContext
974 Иначе
974   Если (InMoveOp.MovePosition == EActorModifierCoreStackPosition::After)
977     Если (!IsValid(InMoveOp.MovePositionContext))
979       Записывает в MoveIdx значение 0
980       Записывает в MoveBeforeModifier значение Modifiers.IsValidIndex(0) ? Modifiers[0] : nullptr
982     Иначе
984       Записывает в MoveIdx значение Modifiers.Find(InMoveOp.MovePositionContext)
985       Если (MoveIdx != INDEX_NONE)
987         Обновляет MoveIdx операцией += с 1
988         Записывает в MoveBeforeModifier значение Modifiers.IsValidIndex(MoveIdx) ? Modifiers[MoveIdx] : nullptr
993 Если (MoveIdx == INDEX_NONE)
995   Если (InMoveOp.FailReason)
997     Записывает в *InMoveOp.FailReason значение FText::Format( LOCTEXT("MoveTargetModifierNotFound", "Could not move modifier {0} in this stack"), FText::FromName(InMoveOp.MoveModifier->GetModifierName()))
1002   Возвращает false
1005 Если (MoveIdx == CurrentIdx)
1007   Если (InMoveOp.FailReason)
1009     Записывает в *InMoveOp.FailReason значение FText::Format( LOCTEXT("MoveModifierInvalid", "Modifier {0} is already at this position in this stack"), FText::FromName(InMoveOp.MoveModifier->GetModifierName()))
1014   Возвращает false
1018 Объявляет — TSet<UActorModifierCoreBase*> OutRequiredModifiers;
1019 Вызывает GetRequiredModifiers(InMoveOp.MoveModifier, OutRequiredModifiers)
1022 Объявляет — TSet<UActorModifierCoreBase*> OutDependentModifiers;
1023 Вызывает GetDependentModifiers(InMoveOp.MoveModifier, OutDependentModifiers)
1026 Объявляет — bool bCurrentModifierBefore = true;
1027 Объявляет — const bool bMoveAllowed = ProcessFunction([MoveBeforeModifier, &bCurrentModifierBefore, &OutRequiredModifiers, &OutDependentModifiers, &InMoveOp, ModifierSubsystem](const UActorModifierCoreBase* InModifier)->bool { if (MoveBeforeModifier && InModifier == MoveBeforeModifier) { bCurrentModifierBefore = false; } if (InModifier == InMoveOp.MoveModifier) { return true; } // is the current modifier before the MoveBeforeModifier if (bCurrentModifierBefore) { // do we allow current modifier to be before the move modifier bool bAllowedBefore = ModifierSubsystem->ProcessModifierMetadata(InModifier->GetModifierName(), [&InMoveOp](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedBefore(InMoveOp.MoveModifier->GetModifierName()); }); // do we allow the move modifier to be after the current modifier bAllowedBefore &= ModifierSubsystem->ProcessModifierMetadata(InMoveOp.MoveModifier->GetModifierName(), [InModifier](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedAfter(InModifier->GetModifierName()); }); if (!bAllowedBefore) { if (InMoveOp.FailReason) { *InMoveOp.FailReason = FText::Format( LOCTEXT("UnallowedMoveModifierBefore", "Modifier {0} is not allowed before modifier {1}"), FText::FromName(InModifier->GetModifierName()), FText::FromName(InMoveOp.MoveModifier->GetModifierName())); } return false; } OutRequiredModifiers.Remove(InModifier); } else { // do we allow current modifier to be after the move modifier bool bAllowedAfter = ModifierSubsystem->ProcessModifierMetadata(InModifier->GetModifierName(), [&InMoveOp](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedAfter(InMoveOp.MoveModifier->GetModifierName()); }); // do we allow the move modifier to be before the current modifier bAllowedAfter &= ModifierSubsystem->ProcessModifierMetadata(InMoveOp.MoveModifier->GetModifierName(), [InModifier](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedBefore(InModifier->GetModifierName()); }); if (!bAllowedAfter) { if (InMoveOp.FailReason) { *InMoveOp.FailReason = FText::Format( LOCTEXT("UnallowedMoveModifierAfter", "Modifier {0} is not allowed after modifier {1}"), FText::FromName(InModifier->GetModifierName()), FText::FromName(InMoveOp.MoveModifier->GetModifierName())); } return false; } OutDependentModifiers.Remove(InModifier); } return true; });
1102 Если (!bMoveAllowed)
1104   Возвращает false
1107 Если (!OutRequiredModifiers.IsEmpty())
1109   Объявляет — FString RequiredModifierWarning;
1111   Перебор — for (const UActorModifierCoreBase* RequiredModifier : OutRequiredModifiers)
1113     Если (!RequiredModifierWarning.IsEmpty())
1115       Обновляет RequiredModifierWarning операцией += с TEXT(", ")
1117     Обновляет RequiredModifierWarning операцией += с RequiredModifier->GetModifierName().ToString()
1120   Если (InMoveOp.FailReason)
1122     Записывает в *InMoveOp.FailReason значение FText::Format( LOCTEXT("MoveModifierRequiredLeft", "Required modifier(s) {0} should precede modifier {1}"), FText::FromString(RequiredModifierWarning), FText::FromName(InMoveOp.MoveModifier->GetModifierName()))
1128   Возвращает false
1131 Если (!OutDependentModifiers.IsEmpty())
1133   Объявляет — FString DependentModifierWarning;
1135   Перебор — for (const UActorModifierCoreBase* DependentModifier : OutDependentModifiers)
1137     Если (!DependentModifierWarning.IsEmpty())
1139       Обновляет DependentModifierWarning операцией += с TEXT(", ")
1141     Обновляет DependentModifierWarning операцией += с DependentModifier->GetModifierName().ToString()
1144   Если (InMoveOp.FailReason)
1146     Записывает в *InMoveOp.FailReason значение FText::Format( LOCTEXT("MoveModifierDependentLeft", "Dependent modifier(s) {0} should follow modifier {1}"), FText::FromString(DependentModifierWarning), FText::FromName(InMoveOp.MoveModifier->GetModifierName()))
1152   Возвращает false
1155 Ветка препроцессора — #if WITH_EDITOR
1156   Вызывает Modify()
1157   Вызывает InMoveOp.MoveModifier->Modify()
1160 Вызывает Modifiers.Remove(InMoveOp.MoveModifier)
1163 Объявляет — const bool bMoveModifierBeforeCurrentIdx = MoveIdx < CurrentIdx;
1164 Записывает в MoveIdx значение bMoveModifierBeforeCurrentIdx ? MoveIdx : MoveIdx - 1
1166 Вызывает Modifiers.Insert(InMoveOp.MoveModifier, MoveIdx)
1168 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Move modifier %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *InMoveOp.MoveModifier->GetModifierName().ToString())
1174 Вызывает OnModifierMovedDelegate.Broadcast(InMoveOp.MoveModifier)
1177 Вызывает MarkModifierDirty()
1180 Вызывает ScheduleModifierOptimization(true)
1182 Возвращает true
```

<a id="sym-828007"></a>

## UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1028 · function

```
bool UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 1028–1100

```
1027 Захват лямбды — [MoveBeforeModifier, &bCurrentModifierBefore, &OutRequiredModifiers, &OutDependentModifiers, &InMoveOp, ModifierSubsystem]
1029 Если (MoveBeforeModifier && InModifier == MoveBeforeModifier)
1031   Записывает в bCurrentModifierBefore значение false
1034 Если (InModifier == InMoveOp.MoveModifier)
1036   Возвращает true
1040 Если (bCurrentModifierBefore)
1043   Объявляет — bool bAllowedBefore = ModifierSubsystem->ProcessModifierMetadata(InModifier->GetModifierName(), [&InMoveOp](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedBefore(InMoveOp.MoveModifier->GetModifierName()); });
1049   Обновляет bAllowedBefore операцией &= с ModifierSubsystem->ProcessModifierMetadata(InMoveOp.MoveModifier->GetModifierName(), [InModifier](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedAfter(InModifier->GetModifierName()); })
1054   Если (!bAllowedBefore)
1056     Если (InMoveOp.FailReason)
1058       Записывает в *InMoveOp.FailReason значение FText::Format( LOCTEXT("UnallowedMoveModifierBefore", "Modifier {0} is not allowed before modifier {1}"), FText::FromName(InModifier->GetModifierName()), FText::FromName(InMoveOp.MoveModifier->GetModifierName()))
1064     Возвращает false
1067   Вызывает OutRequiredModifiers.Remove(InModifier)
1069 Иначе
1072   Объявляет — bool bAllowedAfter = ModifierSubsystem->ProcessModifierMetadata(InModifier->GetModifierName(), [&InMoveOp](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedAfter(InMoveOp.MoveModifier->GetModifierName()); });
1078   Обновляет bAllowedAfter операцией &= с ModifierSubsystem->ProcessModifierMetadata(InMoveOp.MoveModifier->GetModifierName(), [InModifier](const FActorModifierCoreMetadata& InModifierMetadata)->bool { return InModifierMetadata.IsAllowedBefore(InModifier->GetModifierName()); })
1083   Если (!bAllowedAfter)
1085     Если (InMoveOp.FailReason)
1087       Записывает в *InMoveOp.FailReason значение FText::Format( LOCTEXT("UnallowedMoveModifierAfter", "Modifier {0} is not allowed after modifier {1}"), FText::FromName(InModifier->GetModifierName()), FText::FromName(InMoveOp.MoveModifier->GetModifierName()))
1093     Возвращает false
1096   Вызывает OutDependentModifiers.Remove(InModifier)
1099 Возвращает true
```

<a id="sym-828008"></a>

## UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f260e02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1044 · function

```
bool UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f260e02(const FActorModifierCoreMetadata& InModifierMetadata)
```

Лямбда AST · строки 1044–1046

```
1043 Захват лямбды — [&InMoveOp]
1045 Возвращает InModifierMetadata.IsAllowedBefore(InMoveOp.MoveModifier->GetModifierName())
```

<a id="sym-828009"></a>

## UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f260f02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1050 · function

```
bool UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f260f02(const FActorModifierCoreMetadata& InModifierMetadata)
```

Лямбда AST · строки 1050–1052

```
1049 Захват лямбды — [InModifier]
1051 Возвращает InModifierMetadata.IsAllowedAfter(InModifier->GetModifierName())
```

<a id="sym-828010"></a>

## UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f261002

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1073 · function

```
bool UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f261002(const FActorModifierCoreMetadata& InModifierMetadata)
```

Лямбда AST · строки 1073–1075

```
1072 Захват лямбды — [&InMoveOp]
1074 Возвращает InModifierMetadata.IsAllowedAfter(InMoveOp.MoveModifier->GetModifierName())
```

<a id="sym-828011"></a>

## UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f261102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1079 · function

```
bool UActorModifierCoreStack::MoveModifier::__anon6d2d6f260d02::__anon6d2d6f261102(const FActorModifierCoreMetadata& InModifierMetadata)
```

Лямбда AST · строки 1079–1081

```
1078 Захват лямбды — [InModifier]
1080 Возвращает InModifierMetadata.IsAllowedBefore(InModifier->GetModifierName())
```

<a id="sym-828012"></a>

## UActorModifierCoreStack::RemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1185 · function

```
bool UActorModifierCoreStack::RemoveModifier(FActorModifierCoreStackRemoveOp & InRemoveOp)
```

AST · строки 1185–1342

```
1187 Если (IsModifierStackFrozen())
1189   Если (InRemoveOp.FailReason)
1191     Записывает в *InRemoveOp.FailReason значение LOCTEXT("RemoveFailed_FrozenStack", "Modifier Stack is Frozen")
1193   Возвращает false
1196 Если (!IsValid(InRemoveOp.RemoveModifier))
1198   Если (InRemoveOp.FailReason)
1200     Записывает в *InRemoveOp.FailReason значение LOCTEXT("InvalidModifierProvided", "Modifier provided is not valid")
1202   Возвращает false
1206 Если (InRemoveOp.RemoveModifier->GetModifierStack() != this || !Modifiers.Contains(InRemoveOp.RemoveModifier))
1208   Если (InRemoveOp.FailReason)
1210     Записывает в *InRemoveOp.FailReason значение LOCTEXT("DifferentModifierStack", "Modifier provided is not inside this stack")
1212   Возвращает false
1215 Объявляет — TSet<UActorModifierCoreBase*> RemoveModifiers;
1216 Если (InRemoveOp.bRemoveDependencies)
1218   Вызывает GetRequiredModifiers(InRemoveOp.RemoveModifier,RemoveModifiers)
1220 Вызывает RemoveModifiers.Add(InRemoveOp.RemoveModifier)
1223 Объявляет — TArray<TWeakObjectPtr<UActorModifierCoreBase>> RemoveModifiersWeak;
1224 Цикл — for (int32 ModifierIdx = Modifiers.Num() - 1; ModifierIdx >= 0; ModifierIdx--)
1226   Объявляет — TObjectPtr<UActorModifierCoreBase>& Modifier = Modifiers[ModifierIdx];
1229   Если (RemoveModifiers.Contains(Modifier))
1232     Объявляет — TSet<UActorModifierCoreBase*> OutDependentModifiers;
1233     Если (GetDependentModifiers(Modifier, OutDependentModifiers))
1236       Объявляет — const TSet<UActorModifierCoreBase*> DependentModifiersLeft = OutDependentModifiers.Difference(RemoveModifiers);
1237       Если (DependentModifiersLeft.IsEmpty())
1239         Вызывает RemoveModifiersWeak.Add(Modifier)
1241       Иначе
1243         Объявляет — FString DependentModifiersWarning;
1244         Перебор — for (const UActorModifierCoreBase* ModifierLeft : DependentModifiersLeft)
1246           Если (!DependentModifiersWarning.IsEmpty())
1248             Обновляет DependentModifiersWarning операцией += с TEXT(", ")
1250           Обновляет DependentModifiersWarning операцией += с ModifierLeft->GetModifierName().ToString()
1253         Если (InRemoveOp.FailReason)
1255           Записывает в *InRemoveOp.FailReason значение FText::Format( LOCTEXT("ModifierRequiredByModifier", "Modifier(s) ({0}) depend on modifier {1}"), FText::FromString(DependentModifiersWarning), FText::FromName(Modifier->GetModifierName()))
1260         Возвращает false
1267 Если (RemoveModifiersWeak.IsEmpty())
1269   Если (InRemoveOp.FailReason)
1271     Записывает в *InRemoveOp.FailReason значение LOCTEXT("RemoveModifiers", "Cannot remove all the modifiers provided from this stack")
1273   Возвращает false
1276 Ветка препроцессора — #if WITH_EDITOR
1277   Вызывает Modify()
1280 Перебор — for (TWeakObjectPtr<UActorModifierCoreBase>& RemoveModifier : RemoveModifiersWeak)
1283   Ветка препроцессора — #if WITH_EDITOR
1284     Вызывает RemoveModifier->Modify()
1287   Вызывает Modifiers.Remove(RemoveModifier.Get())
1289   Если (InRemoveOp.RemovedDependencies && RemoveModifier != InRemoveOp.RemoveModifier)
1291     Вызывает InRemoveOp.RemovedDependencies->Add(RemoveModifier.Get())
1295 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Remove modifier %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *InRemoveOp.RemoveModifier->GetModifierName().ToString())
1302 Вызывает MarkModifierDirty()
1305 Вызывает ScheduleModifierOptimization(true)
1308 Объявляет — TWeakObjectPtr<UActorModifierCoreStack> ThisWeak(this);
1309 Вызывает ProcessFunctionOnIdle([ThisWeak, RemoveModifiersWeak]() { UActorModifierCoreStack* This = ThisWeak.Get(); if (!IsValid(This)) { return; } for (const TWeakObjectPtr<UActorModifierCoreBase>& RemoveModifierWeak : RemoveModifiersWeak) { UActorModifierCoreBase* RemoveModifier = RemoveModifierWeak.Get(); if (This && RemoveModifier) { if (This->IsModifierStackFrozen()) { // Broadcast the removal directly without going through uninit process UActorModifierCoreStack::OnModifierRemovedDelegate.Broadcast(RemoveModifier, EActorModifierCoreDisableReason::User); } else { RemoveModifier->UninitializeModifier(EActorModifierCoreDisableReason::User); } This->ExecutionTask.RemoveModifier(*RemoveModifier); RemoveModifier->MarkAsGarbage(); } } })
1341 Возвращает RemoveModifiersWeak.Num() > 0
```

<a id="sym-828013"></a>

## UActorModifierCoreStack::RemoveModifier::__anon6d2d6f261202

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1310 · function

```
UActorModifierCoreStack::RemoveModifier::__anon6d2d6f261202()
```

Лямбда AST · строки 1310–1338

```
1309 Захват лямбды — [ThisWeak, RemoveModifiersWeak]
1311 Объявляет — UActorModifierCoreStack* This = ThisWeak.Get();
1312 Если (!IsValid(This))
1314   Завершает вызов без значения
1317 Перебор — for (const TWeakObjectPtr<UActorModifierCoreBase>& RemoveModifierWeak : RemoveModifiersWeak)
1319   Объявляет — UActorModifierCoreBase* RemoveModifier = RemoveModifierWeak.Get();
1321   Если (This && RemoveModifier)
1323     Если (This->IsModifierStackFrozen())
1326       Вызывает UActorModifierCoreStack::OnModifierRemovedDelegate.Broadcast(RemoveModifier, EActorModifierCoreDisableReason::User)
1328     Иначе
1330       Вызывает RemoveModifier->UninitializeModifier(EActorModifierCoreDisableReason::User)
1333     Вызывает This->ExecutionTask.RemoveModifier(*RemoveModifier)
1335     Вызывает RemoveModifier->MarkAsGarbage()
```

<a id="sym-828014"></a>

## UActorModifierCoreStack::GetDependentModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1344 · function

```
bool UActorModifierCoreStack::GetDependentModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutDependentModifiers) const
```

AST · строки 1344–1386

```
1346 Если (!IsValid(InModifier))
1348   Возвращает false
1352 Объявляет — const int32 ModifierIdx = Modifiers.Find(InModifier);
1353 Если (ModifierIdx == INDEX_NONE)
1355   Возвращает false
1359 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
1360 Если (!ModifierSubsystem)
1362   Возвращает false
1366 Цикл — for (int32 Idx = Modifiers.Num() - 1; Idx > ModifierIdx; Idx--)
1368   Если (const TObjectPtr<UActorModifierCoreBase>& CurModifier = Modifiers[Idx])
1370     Объявляет — const FName CurModifierName = CurModifier->GetModifierName();
1372     Объявляет — const bool bRequired = ModifierSubsystem->ProcessModifierMetadata(CurModifierName, [InModifier](const FActorModifierCoreMetadata& InMetadata)->bool { const TConstArrayView<FName> ModifierRequired = InMetadata.GetDependencies(); return ModifierRequired.Contains(InModifier->GetModifierName()); });
1378     Если (bRequired)
1380       Вызывает OutDependentModifiers.Add(CurModifier)
1385 Возвращает true
```

<a id="sym-828015"></a>

## UActorModifierCoreStack::GetDependentModifiers::__anon6d2d6f261302

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1373 · function

```
bool UActorModifierCoreStack::GetDependentModifiers::__anon6d2d6f261302(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 1373–1376

```
1372 Захват лямбды — [InModifier]
1374 Объявляет — const TConstArrayView<FName> ModifierRequired = InMetadata.GetDependencies();
1375 Возвращает ModifierRequired.Contains(InModifier->GetModifierName())
```

<a id="sym-828016"></a>

## UActorModifierCoreStack::GetRequiredModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1388 · function

```
bool UActorModifierCoreStack::GetRequiredModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutRequiredModifiers) const
```

AST · строки 1388–1428

```
1390 Если (!IsValid(InModifier))
1392   Возвращает false
1396 Объявляет — const int32 ModifierIdx = Modifiers.Find(InModifier);
1397 Если (ModifierIdx == INDEX_NONE)
1399   Возвращает false
1403 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
1404 Если (!ModifierSubsystem)
1406   Возвращает false
1409 Объявляет — TArray<FName> OutModifiersNames;
1410 Если (!ModifierSubsystem->BuildModifierDependencies(InModifier->GetModifierName(), OutModifiersNames))
1412   Возвращает false
1416 Цикл — for (int32 Idx = 0; Idx < ModifierIdx; Idx++)
1418   Если (const TObjectPtr<UActorModifierCoreBase>& CurModifier = Modifiers[Idx])
1420     Если (OutModifiersNames.Contains(CurModifier->GetModifierName()))
1422       Вызывает OutRequiredModifiers.Add(CurModifier)
1427 Возвращает true
```

<a id="sym-828017"></a>

## UActorModifierCoreStack::RemoveAllModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1430 · function

```
bool UActorModifierCoreStack::RemoveAllModifiers()
```

AST · строки 1430–1450

```
1432 Вызывает LockModifierExecution()
1437 Объявляет — TGuardValue<bool> StackUnfrozenScope(bModifierStackFrozen, false);
1439 Цикл — for (int32 ModifierIdx = Modifiers.Num() - 1; ModifierIdx >= 0; ModifierIdx--)
1441   Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
1442   Записывает в RemoveOp.RemoveModifier значение Modifiers[ModifierIdx]
1444   Вызывает RemoveModifier(RemoveOp)
1447 Вызывает UnlockModifierExecution()
1449 Возвращает Modifiers.IsEmpty()
```

<a id="sym-828018"></a>

## UActorModifierCoreStack::OnModifierDisabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1452 · function

```
void UActorModifierCoreStack::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 1452–1472

```
1454 Если (IsModifierStackFrozen())
1456   Завершает вызов без значения
1460 Цикл — for (int32 ModifierIdx = Modifiers.Num() - 1; ModifierIdx >= 0; ModifierIdx--)
1462   Если (const TObjectPtr<UActorModifierCoreBase>& Modifier = Modifiers[ModifierIdx])
1464     Вызывает Modifier->Unapply()
1466     Если (Modifier->bModifierEnabled)
1468       Вызывает Modifier->DisableModifier(InReason)
```

<a id="sym-828019"></a>

## UActorModifierCoreStack::OnModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1474 · function

```
void UActorModifierCoreStack::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 1474–1489

```
1476 Если (!IsModifierInitialized())
1478   Завершает вызов без значения
1482 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
1484   Если (Modifier && Modifier->bModifierEnabled)
1486     Вызывает Modifier->EnableModifier(InReason)
```

<a id="sym-828020"></a>

## UActorModifierCoreStack::OnModifierStackFrozenChanged

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1491 · function

```
void UActorModifierCoreStack::OnModifierStackFrozenChanged()
```

AST · строки 1491–1504

```
1493 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Modifier stack %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , IsModifierStackFrozen() ? TEXT("frozen") : TEXT("unfrozen"))
1500 Если (!IsModifierStackFrozen())
1502   Вызывает MarkModifierDirty()
```

<a id="sym-828021"></a>

## UActorModifierCoreStack::OnActorTransformUpdated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1506 · function

```
void UActorModifierCoreStack::OnActorTransformUpdated(USceneComponent *,EUpdateTransformFlags,ETeleportType)
```

AST · строки 1506–1512

```
1508 Если (IsModifierEnabled())
1510   Вызывает OnModifiedActorTransformed()
```

<a id="sym-828022"></a>

## UActorModifierCoreStack::OnModifierExecutionFinished

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1514 · function

```
void UActorModifierCoreStack::OnModifierExecutionFinished(bool bInResult)
```

AST · строки 1514–1553

```
1516 Записывает в bAllModifiersDirty значение false
1518 Если (bInResult)
1520   Вызывает Next()
1522 Иначе
1524   Вызывает Fail(LOCTEXT("ModifierStackExecutionFail", "A modifier in this stack failed to execute"))
1527 Если (IsRootStack() && RootExecutionTask.IsSet())
1529   Если (bInResult)
1531     Вызывает RootExecutionTask->Next()
1533   Иначе
1535     Вызывает RootExecutionTask->Fail()
1538   Вызывает RootExecutionTask.Reset()
1541   Если (!IsModifierExecutionLocked())
1543     Вызывает ScheduleModifierOptimization(false)
1545     Цикл — for (int32 Index = 0; Index < OnIdleFunctions.Num(); ++Index)
1547       Объявляет — OnIdleFunctions[Index]();
1550     Вызывает OnIdleFunctions.Empty()
```

<a id="sym-828023"></a>

## UActorModifierCoreStack::ScheduleModifierOptimization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1555 · function

```
void UActorModifierCoreStack::ScheduleModifierOptimization(bool bInInvalidateAll)
```

AST · строки 1555–1574

```
1557 Если (!IsRootStack())
1559   Завершает вызов без значения
1562 Объявляет — TWeakObjectPtr<UActorModifierCoreStack> ThisWeak(this);
1563 Вызывает ProcessFunctionOnIdle([ThisWeak, bInInvalidateAll]() { UActorModifierCoreStack* Stack = ThisWeak.Get(); if (!IsValid(Stack)) { return; } Stack->CheckModifierOptimization(bInInvalidateAll); })
```

<a id="sym-828024"></a>

## UActorModifierCoreStack::ScheduleModifierOptimization::__anon6d2d6f261402

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1564 · function

```
UActorModifierCoreStack::ScheduleModifierOptimization::__anon6d2d6f261402()
```

Лямбда AST · строки 1564–1573

```
1563 Захват лямбды — [ThisWeak, bInInvalidateAll]
1565 Объявляет — UActorModifierCoreStack* Stack = ThisWeak.Get();
1567 Если (!IsValid(Stack))
1569   Завершает вызов без значения
1572 Вызывает Stack->CheckModifierOptimization(bInInvalidateAll)
```

<a id="sym-828025"></a>

## UActorModifierCoreStack::CheckModifierOptimization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1576 · function

```
void UActorModifierCoreStack::CheckModifierOptimization(bool bInInvalidateAll)
```

AST · строки 1576–1689

```
1578 Если (!IsRootStack() || !IsModifierIdle())
1580   Завершает вызов без значения
1583 Если (bInInvalidateAll)
1585   Записывает в bModifierOptimized значение false
1588 Если (bModifierOptimized)
1590   Завершает вызов без значения
1593 Объявляет — TArray<UActorModifierCoreBase*> AllModifiers;
1594 Вызывает ProcessFunction([&AllModifiers, bInInvalidateAll](const UActorModifierCoreBase* InModifier) { if (!InModifier->IsModifierStack()) { UActorModifierCoreBase* Modifier = const_cast<UActorModifierCoreBase*>(InModifier); if (bInInvalidateAll) { Modifier->bModifierOptimized = false; } AllModifiers.Add(Modifier); } return true; })
1611 Объявляет — TSet<FName> Categories;
1612 Вызывает Categories.Reserve(AllModifiers.Num())
1614 Объявляет — TSet<UActorModifierCoreBase*> UnoptimizedModifiers;
1615 Вызывает UnoptimizedModifiers.Reserve(AllModifiers.Num())
1617 Перебор — for (UActorModifierCoreBase* Modifier : AllModifiers)
1619   Если (!Modifier->bModifierOptimized)
1621     Объявляет — const FActorModifierCoreMetadata& ModifierMetadata = Modifier->GetModifierMetadata();
1623     Перебор — for (const FName& Category : Categories)
1625       Если (ModifierMetadata.ShouldAvoidAfter(Category))
1627         Вызывает UnoptimizedModifiers.Add(Modifier)
1629         Объявляет — const FText Message = FText::Format(LOCTEXT("AvoidAfterCategory", "Should be moved above {0} modifiers"), FText::FromName(Category));
1630         Записывает в Modifier->Status значение FActorModifierCoreStatus(EActorModifierCoreStatus::Warning, Message)
1633         Если (bInInvalidateAll)
1635           Вызывает UE_LOGF(LogActorModifierCore, Log, "[%ls][%ls][%ls] Optimization possible for modifier %ls : %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *Modifier->GetModifierName().ToString() , *Message.ToString())
1643         Выходит из ближайшего цикла или switch — break;
1648   Вызывает Categories.Add(Modifier->GetModifierCategory())
1651 Вызывает Categories.Empty(AllModifiers.Num())
1652 Перебор — for (UActorModifierCoreBase* Modifier : ReverseIterate(AllModifiers))
1654   Если (!Modifier->bModifierOptimized)
1656     Объявляет — const FActorModifierCoreMetadata& ModifierMetadata = Modifier->GetModifierMetadata();
1658     Перебор — for (const FName& Category : Categories)
1660       Если (ModifierMetadata.ShouldAvoidBefore(Category))
1662         Вызывает UnoptimizedModifiers.Add(Modifier)
1664         Объявляет — const FText Message = FText::Format(LOCTEXT("AvoidBeforeCategory", "Should be moved below {0} modifiers"), FText::FromName(Category));
1665         Записывает в Modifier->Status значение FActorModifierCoreStatus(EActorModifierCoreStatus::Warning, Message)
1668         Если (bInInvalidateAll)
1670           Вызывает UE_LOGF(LogActorModifierCore, Log, "[%ls][%ls][%ls] Optimization possible for modifier %ls : %ls" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *Modifier->GetModifierName().ToString() , *Message.ToString())
1678         Выходит из ближайшего цикла или switch — break;
1682     Записывает в Modifier->bModifierOptimized значение !UnoptimizedModifiers.Contains(Modifier)
1685   Вызывает Categories.Add(Modifier->GetModifierCategory())
1688 Записывает в bModifierOptimized значение UnoptimizedModifiers.IsEmpty()
```

<a id="sym-828026"></a>

## UActorModifierCoreStack::CheckModifierOptimization::__anon6d2d6f261502

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1595 · function

```
UActorModifierCoreStack::CheckModifierOptimization::__anon6d2d6f261502(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 1595–1609

```
1594 Захват лямбды — [&AllModifiers, bInInvalidateAll]
1596 Если (!InModifier->IsModifierStack())
1598   Объявляет — UActorModifierCoreBase* Modifier = const_cast<UActorModifierCoreBase*>(InModifier);
1600   Если (bInInvalidateAll)
1602     Записывает в Modifier->bModifierOptimized значение false
1605   Вызывает AllModifiers.Add(Modifier)
1608 Возвращает true
```

<a id="sym-828027"></a>

## UActorModifierCoreStack::OnBlueprintModifierReplaced

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1691 · function

```
void UActorModifierCoreStack::OnBlueprintModifierReplaced(UActorModifierCoreBlueprintBase * InOldModifier,UActorModifierCoreBlueprintBase * InNewModifier)
```

AST · строки 1691–1730

```
1693 Объявляет — const int32 ModifierIndex = Modifiers.Find(InOldModifier);
1695 Если (ModifierIndex == INDEX_NONE)
1697   Завершает вызов без значения
1701 Вызывает InNewModifier->PostModifierCreation(this)
1704 Записывает в InNewModifier->bModifierApplied значение InOldModifier->bModifierApplied
1705 Записывает в InNewModifier->bModifierInitialized значение InOldModifier->bModifierInitialized
1706 Записывает в InNewModifier->bModifierOptimized значение InOldModifier->bModifierOptimized
1708 Объявляет — AActor* TargetActor = GetModifiedActor();
1711 Объявляет — const bool bActorSupported = InNewModifier->GetModifierMetadata().IsCompatibleWith(TargetActor);
1713 Если (bActorSupported)
1715   Записывает в Modifiers[ModifierIndex] значение InNewModifier
1717 Иначе
1719   Вызывает Modifiers.RemoveAt(ModifierIndex)
1723 Вызывает ExecutionTask.ReplaceModifier(*InOldModifier, *InNewModifier)
1725 Вызывает InNewModifier->OnModifierReplacedEvent(TargetActor)
1727 Вызывает OnModifierReplacedDelegate.Broadcast(InNewModifier)
1729 Вызывает InNewModifier->MarkModifierDirty()
```

<a id="sym-828028"></a>

## UActorModifierCoreStack::RestorePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1732 · function

```
void UActorModifierCoreStack::RestorePreState()
```

AST · строки 1732–1748

```
1734 Если (IsModifierStackFrozen())
1736   Завершает вызов без значения
1740 Вызывает ExecutionTask.Restore()
1743 Цикл — for (int32 Index = 0; Index < OnRestoreFunctions.Num(); ++Index)
1745   Объявляет — OnRestoreFunctions[Index]();
1747 Вызывает OnRestoreFunctions.Empty()
```

<a id="sym-828029"></a>

## UActorModifierCoreStack::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1750 · function

```
void UActorModifierCoreStack::Apply()
```

AST · строки 1750–1764

```
1752 Если (IsModifierStackFrozen())
1754   Завершает вызов без значения
1758 Вызывает RestorePreState()
1760 Если (bModifierInitialized)
1762   Вызывает ExecutionTask.Apply(GetModifiers(), this)
```

<a id="sym-828030"></a>

## UActorModifierCoreStack::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1766 · function

```
void UActorModifierCoreStack::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 1766–1810

```
1768 Если (UActorModifierCoreSubsystem* Subsystem = UActorModifierCoreSubsystem::Get())
1770   Если (IsRootStack())
1772     Если (AActor* TargetActor = GetModifiedActor())
1775       Вызывает Subsystem->UnregisterActorModifierStack(TargetActor)
1777       Если (USceneComponent* RootComponent = TargetActor->GetRootComponent())
1779         Вызывает RootComponent->TransformUpdated.RemoveAll(this)
1784   Вызывает Subsystem->OnModifierReplaced().RemoveAll(this)
1787 Если (IsModifierStackFrozen())
1789   Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
1791     Если (Modifier)
1794       Вызывает UActorModifierCoreStack::OnModifierRemovedDelegate.Broadcast(Modifier, InReason)
1798 Иначе
1801   Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
1803     Если (Modifier)
1805       Вызывает Modifier->UninitializeModifier(InReason)
```

<a id="sym-828031"></a>

## UActorModifierCoreStack::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1812 · function

```
void UActorModifierCoreStack::OnModifiedActorTransformed()
```

AST · строки 1812–1827

```
1814 Если (IsModifierStackFrozen())
1816   Завершает вызов без значения
1819 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
1822   Если (Modifier && Modifier->IsModifierEnabled() && Modifier->IsModifierIdle())
1824     Вызывает Modifier->OnModifiedActorTransformed()
```

<a id="sym-828032"></a>

## UActorModifierCoreStack::OnModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1829 · function

```
void UActorModifierCoreStack::OnModifierDirty(UActorModifierCoreBase * DirtyModifier,bool bExecute)
```

AST · строки 1829–1885

```
1832 Если (!DirtyModifier || !DirtyModifier->IsModifierInitialized() || DirtyModifier->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed) || DirtyModifier->GetRootModifierStack() != GetRootModifierStack())
1837   Завершает вызов без значения
1840 Вызывает Super::OnModifierDirty(DirtyModifier, bExecute)
1843 Записывает в bModifierDirty значение true
1846 Если (DirtyModifier == this)
1848   Записывает в bAllModifiersDirty значение true
1852 Если (!IsRootStack() || HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed) || !IsValid(GetModifiedActor()))
1856   Завершает вызов без значения
1859 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Modifier %ls marked dirty" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , *DirtyModifier->GetModifierName().ToString())
1865 Если (!bExecute || IsModifierStackFrozen() || DirtyModifier->IsModifierExecutionLocked() || !IsModifierStackInitialized() || !IsModifierDirty() || !IsModifierReady() || !IsModifierIdle() || IsModifierExecutionLocked())
1874   Завершает вызов без значения
1877 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Executing modifier root stack" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
1883 Записывает в RootExecutionTask значение FActorModifierCoreExecutionTask()
1884 Вызывает RootExecutionTask->Apply({this}, nullptr)
```

<a id="sym-828033"></a>

## UActorModifierCoreStack::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1887 · function

```
void UActorModifierCoreStack::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 1887–1893

```
1889 Вызывает Super::OnModifierCDOSetup(InMetadata)
1891 Вызывает InMetadata.AllowTick(true)
1892 Вызывает InMetadata.SetName(TEXT("Stack"))
```

<a id="sym-828034"></a>

## UActorModifierCoreStack::TickModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1895 · function

```
void UActorModifierCoreStack::TickModifier(float InDelta) const
```

AST · строки 1895–1930

```
1897 Если (IsModifierStackFrozen() || !IsRootStack() || !IsModifierEnabled() || !IsModifierInitialized() || !IsModifierIdle() || !Metadata->IsTickAllowed() || IsModifierDirty())
1905   Завершает вызов без значения
1909 Объявляет — UActorModifierCoreBase* FirstDirtyModifier = nullptr;
1910 Вызывает ProcessFunction([&FirstDirtyModifier](const UActorModifierCoreBase* InModifier)->bool { if (IsValid(InModifier) && InModifier->IsModifierEnabled() && !InModifier->IsModifierDirty() && InModifier->Metadata->IsTickAllowed() && InModifier->IsModifierDirtyable()) { FirstDirtyModifier = const_cast<UActorModifierCoreBase*>(InModifier); // break loop return false; } return true; })
1926 Если (FirstDirtyModifier)
1928   Вызывает FirstDirtyModifier->MarkModifierDirty()
```

<a id="sym-828035"></a>

## UActorModifierCoreStack::TickModifier::__anon6d2d6f261602

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierCoreStack.cpp, строка 1911 · function

```
bool UActorModifierCoreStack::TickModifier::__anon6d2d6f261602(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 1911–1924

```
1910 Захват лямбды — [&FirstDirtyModifier]
1912 Если (IsValid(InModifier) && InModifier->IsModifierEnabled() && !InModifier->IsModifierDirty() && InModifier->Metadata->IsTickAllowed() && InModifier->IsModifierDirtyable())
1918   Записывает в FirstDirtyModifier значение const_cast<UActorModifierCoreBase*>(InModifier)
1920   Возвращает false
1923 Возвращает true
```

<a id="sym-828036"></a>

## UE::ActorModifierCore::GetRenderStateDirtyReason

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierRenderStateDirtyEvent.cpp, строка 27 · function

```
ERenderStateDirtyReason UE::ActorModifierCore::GetRenderStateDirtyReason()
```

AST · строки 27–30

```
29 Возвращает Private::RenderStateDirtyReason
```

<a id="sym-828037"></a>

## UE::ActorModifierCore::IsRenderStateDirtyRelevant

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierRenderStateDirtyEvent.cpp, строка 32 · function

```
bool UE::ActorModifierCore::IsRenderStateDirtyRelevant(ERenderStateDirtyReason InReason)
```

AST · строки 32–37

```
34 Возвращает !Private::bRenderStateDirtyReasonEnabled || Private::RenderStateDirtyReason == ERenderStateDirtyReason::Unknown || EnumHasAnyFlags(Private::RenderStateDirtyReason, InReason)
```

<a id="sym-828038"></a>

## UE::ActorModifierCore::FRenderStateDirtyReasonScope::FRenderStateDirtyReasonScope

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierRenderStateDirtyEvent.cpp, строка 39 · function

```
UE::ActorModifierCore::FRenderStateDirtyReasonScope::FRenderStateDirtyReasonScope(ERenderStateDirtyReason InReason)
```

AST · строки 39–43

```
40 Инициализирует — : PreviousReason(Private::RenderStateDirtyReason)
42 Записывает в Private::RenderStateDirtyReason значение InReason
```

<a id="sym-828039"></a>

## UE::ActorModifierCore::FRenderStateDirtyReasonScope::~FRenderStateDirtyReasonScope

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/ActorModifierRenderStateDirtyEvent.cpp, строка 45 · function

```
UE::ActorModifierCore::FRenderStateDirtyReasonScope::~FRenderStateDirtyReasonScope()
```

Выполняет присваивание Private::RenderStateDirtyReason из PreviousReason. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в Private::RenderStateDirtyReason значение PreviousReason
```

<a id="sym-828040"></a>

## UActorModifierCoreBlueprintBase::FlagModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 9 · function

```
void UActorModifierCoreBlueprintBase::FlagModifierDirty()
```

AST · строки 9–20

```
11 Если (!IsTemplate())
13   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier flagged dirty" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
18   Вызывает MarkModifierDirty(/** Execute */true)
```

<a id="sym-828041"></a>

## UActorModifierCoreBlueprintBase::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 23 · function

```
void UActorModifierCoreBlueprintBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 23–35

```
25 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
28 Если (InPropertyChangedEvent.Property && InPropertyChangedEvent.Property->GetOwnerClass() && InPropertyChangedEvent.Property->GetOwnerClass()->IsChildOf<UActorModifierCoreBlueprintBase>() && InPropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
33   Вызывает FlagModifierDirty()
```

<a id="sym-828042"></a>

## UActorModifierCoreBlueprintBase::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 38 · function

```
void UActorModifierCoreBlueprintBase::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 38–57

```
40 Вызывает Super::OnModifierCDOSetup(InMetadata)
42 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier setup" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
48 Вызывает OnModifierSetupEvent(InMetadata, /** OutMetadata */InMetadata)
50 Если (InMetadata.GetName().IsNone())
52   Вызывает UE_LOGF(LogActorModifierCore, Warning, "[%ls][%ls][%ls] Blueprint modifier setup failed : Name was not defined" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
```

<a id="sym-828043"></a>

## UActorModifierCoreBlueprintBase::OnModifierAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 59 · function

```
void UActorModifierCoreBlueprintBase::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 59–75

```
61 Вызывает Super::OnModifierAdded(InReason)
63 Объявляет — AActor* TargetActor = GetModifiedActor();
65 Если (IsValid(TargetActor))
67   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier added with reason %i" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , EnumToUnderlyingType(InReason))
73   Вызывает OnModifierAddedEvent(TargetActor, InReason)
```

<a id="sym-828044"></a>

## UActorModifierCoreBlueprintBase::OnModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 77 · function

```
void UActorModifierCoreBlueprintBase::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 77–93

```
79 Вызывает Super::OnModifierEnabled(InReason)
81 Объявляет — AActor* TargetActor = GetModifiedActor();
83 Если (IsValid(TargetActor))
85   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier enabled with reason %i" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , EnumToUnderlyingType(InReason))
91   Вызывает OnModifierEnabledEvent(TargetActor, InReason)
```

<a id="sym-828045"></a>

## UActorModifierCoreBlueprintBase::OnModifierDisabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 95 · function

```
void UActorModifierCoreBlueprintBase::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 95–111

```
97 Вызывает Super::OnModifierDisabled(InReason)
99 Объявляет — AActor* TargetActor = GetModifiedActor();
101 Если (IsValid(TargetActor))
103   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier disabled with reason %i" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , EnumToUnderlyingType(InReason))
109   Вызывает OnModifierDisabledEvent(TargetActor, InReason)
```

<a id="sym-828046"></a>

## UActorModifierCoreBlueprintBase::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 113 · function

```
void UActorModifierCoreBlueprintBase::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 113–129

```
115 Вызывает Super::OnModifierRemoved(InReason)
117 Объявляет — AActor* TargetActor = GetModifiedActor();
119 Если (IsValid(TargetActor))
121   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier removed with reason %i" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString() , EnumToUnderlyingType(InReason))
127   Вызывает OnModifierRemovedEvent(TargetActor, InReason)
```

<a id="sym-828047"></a>

## UActorModifierCoreBlueprintBase::SavePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 131 · function

```
void UActorModifierCoreBlueprintBase::SavePreState()
```

AST · строки 131–146

```
133 Вызывает Super::SavePreState()
135 Объявляет — AActor* TargetActor = GetModifiedActor();
137 Если (IsValid(TargetActor))
139   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier save pre state" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
144   Вызывает OnModifierSaveStateEvent(TargetActor)
```

<a id="sym-828048"></a>

## UActorModifierCoreBlueprintBase::RestorePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 148 · function

```
void UActorModifierCoreBlueprintBase::RestorePreState()
```

AST · строки 148–163

```
150 Вызывает Super::RestorePreState()
152 Объявляет — AActor* TargetActor = GetModifiedActor();
154 Если (IsValid(TargetActor))
156   Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier restore pre state" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
161   Вызывает OnModifierRestoreStateEvent(TargetActor)
```

<a id="sym-828049"></a>

## UActorModifierCoreBlueprintBase::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.cpp, строка 165 · function

```
void UActorModifierCoreBlueprintBase::Apply()
```

AST · строки 165–189

```
167 Объявляет — FText FailReason = FText::GetEmpty();
168 Объявляет — AActor* TargetActor = GetModifiedActor();
170 Вызывает UE_LOGF(LogActorModifierCore, Verbose, "[%ls][%ls][%ls] Blueprint modifier apply" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
175 Если (IsValid(TargetActor) && OnModifierApplyEvent(TargetActor, FailReason))
177   Вызывает Next()
179 Иначе
182   Если (FailReason.IsEmpty())
184     Записывает в FailReason значение FText::Format(LOCTEXT("ApplyFailed", "{0} : Blueprint modifier {1} apply failed"), FText::FromString(TargetActor ? TargetActor->GetActorNameOrLabel() : TEXT("?")), FText::FromName(GetModifierName()))
187   Вызывает Fail(FailReason)
```

<a id="sym-828050"></a>

## UE_TRACE_EVENT_BEGIN

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 10 · function

```
ModifierChannel UE_TRACE_EVENT_BEGIN(ModifierProfiler,EndExecutionEvent)
```

Границы Ctags · строки 10–22

```
21 Пустое тело функции.
```

<a id="sym-828051"></a>

## FActorModifierCoreProfiler::SetupProfilingStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 24 · function

```
void FActorModifierCoreProfiler::SetupProfilingStats()
```

AST · строки 24–31

```
26 Вызывает ProfilerStats.AddProperty(ExecutionTimeName, EPropertyBagPropertyType::Double)
27 Вызывает ProfilerStats.AddProperty(AverageExecutionTimeName, EPropertyBagPropertyType::Double)
28 Вызывает ProfilerStats.AddProperty(TotalExecutionTimeName, EPropertyBagPropertyType::Double)
29 Вызывает ProfilerStats.AddProperty(FrameCountDeltaName, EPropertyBagPropertyType::Int64)
30 Вызывает ProfilerStats.AddProperty(FrameRateDeltaName, EPropertyBagPropertyType::Float)
```

<a id="sym-828052"></a>

## FActorModifierCoreProfiler::BeginProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 33 · function

```
void FActorModifierCoreProfiler::BeginProfiling()
```

AST с фрагментами · строки 33–46

```
36 Вызывает TRACE_BOOKMARK(TEXT("BeginProfiling_%s"), *GetProfilerTag())
37 Объявляет — TRACE_OBJECT(GetModifier())
38 Объявляет — TRACE_BEGIN_REGION(*GetProfilerTag())
41 Записывает в ExecutionTimeStart значение FPlatformTime::Cycles64()
43 Объявляет — extern ENGINE_API float GAverageFPS;
44 Записывает в FrameCountStart значение GFrameCounter
45 Записывает в FrameRateStart значение GAverageFPS
```

<a id="sym-828053"></a>

## FActorModifierCoreProfiler::EndProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 48 · function

```
void FActorModifierCoreProfiler::EndProfiling()
```

AST с фрагментами · строки 48–80

```
50 Объявляет — const double ExecutionTime = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - ExecutionTimeStart);
52 Обновляет TotalExecutionTime операцией += с ExecutionTime
53 Операция — ExecutionCount++
55 Вызывает ProfilerStats.SetValueDouble(ExecutionTimeName, ExecutionTime)
56 Вызывает ProfilerStats.SetValueDouble(TotalExecutionTimeName, TotalExecutionTime)
58 Объявляет — const double AverageExecutionTime = TotalExecutionTime / (ExecutionCount * 1.f);
59 Вызывает ProfilerStats.SetValueDouble(AverageExecutionTimeName, AverageExecutionTime)
61 Объявляет — extern ENGINE_API float GAverageFPS;
62 Объявляет — const int64 FrameCountDelta = GFrameCounter - FrameCountStart;
63 Объявляет — const int64 FrameRateDelta = GAverageFPS - FrameRateStart;
64 Вызывает ProfilerStats.SetValueInt64(FrameCountDeltaName, FrameCountDelta)
65 Вызывает ProfilerStats.SetValueFloat(FrameRateDeltaName, FrameRateDelta)
68 Объявляет — TRACE_END_REGION(*GetProfilerTag())
69 Объявляет — TRACE_OBJECT(GetModifier())
70 Операция — UE_TRACE_LOG(ModifierProfiler, EndExecutionEvent, ModifierChannel) << EndExecutionEvent.Tag(*GetProfilerTag()) << EndExecutionEvent.ExecutionTime(ExecutionTime) << EndExecutionEvent.AverageExecutionTime(AverageExecutionTime) << EndExecutionEvent.TotalExecutionTime(TotalExecutionTime) << EndExecutionEvent.ExecutionCount(ExecutionCount) << EndExecutionEvent.FrameCountDelta(FrameCountDelta) << EndExecutionEvent.FrameRateDelta(FrameRateDelta)
78 Вызывает TRACE_BOOKMARK(TEXT("EndProfiling_%s"), *GetProfilerTag())
```

<a id="sym-828054"></a>

## FActorModifierCoreProfiler::GetMainProfilingStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 82 · function

```
TSet<FName> FActorModifierCoreProfiler::GetMainProfilingStats() const
```

AST · строки 82–90

```
84 Возвращает TSet<FName> { ExecutionTimeName, AverageExecutionTimeName, TotalExecutionTimeName }
```

<a id="sym-828055"></a>

## FActorModifierCoreProfiler::GetModifierActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 92 · function

```
AActor * FActorModifierCoreProfiler::GetModifierActor() const
```

AST · строки 92–95

```
94 Возвращает GetModifier() ? GetModifier()->GetModifiedActor() : nullptr
```

<a id="sym-828056"></a>

## FActorModifierCoreProfiler::GetExecutionTime

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 97 · function

```
double FActorModifierCoreProfiler::GetExecutionTime() const
```

AST · строки 97–101

```
99 Объявляет — TValueOrError<double, EPropertyBagResult> ValueResult = ProfilerStats.GetValueDouble(ExecutionTimeName);
100 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0.f
```

<a id="sym-828057"></a>

## FActorModifierCoreProfiler::GetAverageExecutionTime

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 103 · function

```
double FActorModifierCoreProfiler::GetAverageExecutionTime() const
```

AST · строки 103–107

```
105 Объявляет — TValueOrError<double, EPropertyBagResult> ValueResult = ProfilerStats.GetValueDouble(AverageExecutionTimeName);
106 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0.f
```

<a id="sym-828058"></a>

## FActorModifierCoreProfiler::GetTotalExecutionTime

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 109 · function

```
double FActorModifierCoreProfiler::GetTotalExecutionTime() const
```

AST · строки 109–113

```
111 Объявляет — TValueOrError<double, EPropertyBagResult> ValueResult = ProfilerStats.GetValueDouble(TotalExecutionTimeName);
112 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0.f
```

<a id="sym-828059"></a>

## FActorModifierCoreProfiler::GetFrameCountDelta

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 115 · function

```
int64 FActorModifierCoreProfiler::GetFrameCountDelta() const
```

AST · строки 115–119

```
117 Объявляет — TValueOrError<int64, EPropertyBagResult> ValueResult = ProfilerStats.GetValueInt64(FrameCountDeltaName);
118 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0
```

<a id="sym-828060"></a>

## FActorModifierCoreProfiler::GetFrameRateDelta

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 121 · function

```
float FActorModifierCoreProfiler::GetFrameRateDelta() const
```

AST · строки 121–125

```
123 Объявляет — TValueOrError<float, EPropertyBagResult> ValueResult = ProfilerStats.GetValueFloat(FrameRateDeltaName);
124 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0.f
```

<a id="sym-828061"></a>

## FActorModifierCoreProfiler::ConstructInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Profiler/ActorModifierCoreProfiler.cpp, строка 127 · function

```
void FActorModifierCoreProfiler::ConstructInternal(UActorModifierCoreBase * InModifier,const FName & InProfilerType)
```

AST · строки 127–164

```
129 Записывает в ModifierWeak значение InModifier
130 Записывает в ProfilerType значение InProfilerType
135 Объявляет — FString ProfilerTypeStr = InProfilerType.ToString();
136 Если (ProfilerTypeStr.StartsWith("class "))
138   Вызывает ProfilerTypeStr.RemoveFromStart("class ")
141 Объявляет — const UActorModifierCoreBase* Modifier = GetModifier();
142 Объявляет — const AActor* Actor = GetModifierActor();
144 Объявляет — const FString ActorName = Actor ? Actor->GetActorNameOrLabel() : TEXT("");
145 Объявляет — const FString ModifierName = Modifier ? Modifier->GetModifierName().ToString() : TEXT("");
146 Объявляет — const FString Hash = FString::Printf(TEXT("%u"), HashCombine(GetTypeHash(Actor), GetTypeHash(Modifier)));
148 Записывает в ProfilerTag значение ProfilerTypeStr + TEXT("_") + ActorName + TEXT("_") + ModifierName + TEXT("_") + Hash
151 Вызывает SetupProfilingStats()
155 Объявляет — const FStructView StructView = ProfilerStats.GetMutableValue();
156 Цикл — for (TFieldIterator<FProperty> PropertyIterator(StructView.GetScriptStruct(), EFieldIteratorFlags::ExcludeSuper); PropertyIterator; ++PropertyIterator)
158   Объявляет — FProperty* Property = *PropertyIterator;
159   Вызывает Property->SetPropertyFlags(CPF_EditConst)
162 Записывает в StructProfilerStats значение MakeShared<FStructOnScope>(StructView.GetScriptStruct(), StructView.GetMemory())
```

<a id="sym-828062"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorModifierCoreLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-828063"></a>

## UActorModifierCoreLibrary::MarkModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 11 · function

```
void UActorModifierCoreLibrary::MarkModifierDirty(UActorModifierCoreBase * InModifier)
```

AST · строки 11–17

```
13 Если (InModifier)
15   Вызывает InModifier->MarkModifierDirty()
```

<a id="sym-828064"></a>

## UActorModifierCoreLibrary::FindModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 19 · function

```
bool UActorModifierCoreLibrary::FindModifierStack(AActor * InActor,UActorModifierCoreStack * & OutModifierStack,bool bInCreateIfNone)
```

AST · строки 19–37

```
21 Записывает в OutModifierStack значение nullptr
22 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
24 Если (!IsValid(InActor) || !ModifierSubsystem)
26   Возвращает false
29 Записывает в OutModifierStack значение ModifierSubsystem->GetActorModifierStack(InActor)
31 Если (!OutModifierStack && bInCreateIfNone)
33   Записывает в OutModifierStack значение ModifierSubsystem->AddActorModifierStack(InActor)
36 Возвращает !!OutModifierStack
```

<a id="sym-828065"></a>

## UActorModifierCoreLibrary::InsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 39 · function

```
bool UActorModifierCoreLibrary::InsertModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreInsertOperation & InOperation,UActorModifierCoreBase * & OutNewModifier)
```

AST с фрагментами · строки 39–68

```
41 Записывает в OutNewModifier значение nullptr
42 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
44 Если (!IsValid(InModifierStack) || !IsValid(InModifierStack->GetModifiedActor()) || !ModifierSubsystem)
46   Возвращает false
49 Объявляет — FText FailReason = FText::GetEmpty();
50 Объявляет — FActorModifierCoreStackInsertOp InsertOp;
51 Записывает в InsertOp.InsertPosition значение InOperation.InsertPosition
52 Записывает в InsertOp.InsertPositionContext значение InOperation.InsertPositionContext
53 Записывает в InsertOp.FailReason значение &FailReason
55 Если (!GetModifierNameByClass(InOperation.ModifierClass, InsertOp.NewModifierName))
57   Возвращает false
60 Записывает в OutNewModifier значение ModifierSubsystem->InsertModifier(InModifierStack, InsertOp)
62 Если (!FailReason.IsEmpty())
64   Вызывает UE_LOGF(LogActorModifierCoreLibrary, Warning, "InsertModifier %ls failing reason : %ls", *InsertOp.NewModifierName.ToString(), *FailReason.ToString())
67 Возвращает !!OutNewModifier
```

<a id="sym-828066"></a>

## UActorModifierCoreLibrary::CloneModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 70 · function

```
bool UActorModifierCoreLibrary::CloneModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreCloneOperation & InOperation,UActorModifierCoreBase * & OutNewModifier)
```

AST с фрагментами · строки 70–106

```
72 Записывает в OutNewModifier значение nullptr
73 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
75 Если (!IsValid(InModifierStack) || !IsValid(InModifierStack->GetModifiedActor()) || !ModifierSubsystem)
77   Возвращает false
80 Объявляет — FText FailReason = FText::GetEmpty();
81 Объявляет — FActorModifierCoreStackCloneOp CloneOp;
82 Записывает в CloneOp.ClonePosition значение InOperation.ClonePosition
83 Записывает в CloneOp.ClonePositionContext значение InOperation.ClonePositionContext
84 Записывает в CloneOp.FailReason значение &FailReason
86 Если (!IsValid(InOperation.CloneModifier))
88   Возвращает false
91 Объявляет — TArray<UActorModifierCoreBase*> NewModifiers = ModifierSubsystem->CloneModifiers({InOperation.CloneModifier}, InModifierStack, CloneOp);
93 Если (!FailReason.IsEmpty())
95   Вызывает UE_LOGF(LogActorModifierCoreLibrary, Warning, "CloneModifier %ls failing reason : %ls", *CloneOp.CloneModifier->GetModifierName().ToString(), *FailReason.ToString())
98 Если (NewModifiers.IsEmpty())
100   Возвращает false
103 Записывает в OutNewModifier значение NewModifiers.Last()
105 Возвращает !!OutNewModifier
```

<a id="sym-828067"></a>

## UActorModifierCoreLibrary::MoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 108 · function

```
bool UActorModifierCoreLibrary::MoveModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreMoveOperation & InOperation)
```

AST с фрагментами · строки 108–137

```
110 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
112 Если (!IsValid(InModifierStack) || !IsValid(InModifierStack->GetModifiedActor()) || !ModifierSubsystem)
114   Возвращает false
117 Объявляет — FText FailReason = FText::GetEmpty();
118 Объявляет — FActorModifierCoreStackMoveOp MoveOp;
119 Записывает в MoveOp.MoveModifier значение InOperation.MoveModifier
120 Записывает в MoveOp.MovePosition значение InOperation.MovePosition
121 Записывает в MoveOp.MovePositionContext значение InOperation.MovePositionContext
122 Записывает в MoveOp.FailReason значение &FailReason
124 Если (!IsValid(MoveOp.MoveModifier))
126   Возвращает false
129 Объявляет — const bool bModifierMoved = ModifierSubsystem->MoveModifier(InModifierStack, MoveOp);
131 Если (!FailReason.IsEmpty())
133   Вызывает UE_LOGF(LogActorModifierCoreLibrary, Warning, "MoveModifier %ls failing reason : %ls", *MoveOp.MoveModifier->GetModifierName().ToString(), *FailReason.ToString())
136 Возвращает bModifierMoved
```

<a id="sym-828068"></a>

## UActorModifierCoreLibrary::RemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 139 · function

```
bool UActorModifierCoreLibrary::RemoveModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreRemoveOperation & InOperation)
```

AST с фрагментами · строки 139–167

```
141 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
143 Если (!IsValid(InModifierStack) || !IsValid(InModifierStack->GetModifiedActor()) || !ModifierSubsystem)
145   Возвращает false
148 Объявляет — FText FailReason = FText::GetEmpty();
149 Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
150 Записывает в RemoveOp.RemoveModifier значение InOperation.RemoveModifier
151 Записывает в RemoveOp.bRemoveDependencies значение InOperation.bRemoveDependencies
152 Записывает в RemoveOp.FailReason значение &FailReason
154 Если (!IsValid(RemoveOp.RemoveModifier))
156   Возвращает false
159 Объявляет — const bool bModifierRemoved = ModifierSubsystem->RemoveModifiers({InOperation.RemoveModifier}, RemoveOp);
161 Если (!FailReason.IsEmpty())
163   Вызывает UE_LOGF(LogActorModifierCoreLibrary, Warning, "RemoveModifier %ls failing reason : %ls", *RemoveOp.RemoveModifier->GetModifierName().ToString(), *FailReason.ToString())
166 Возвращает bModifierRemoved
```

<a id="sym-828069"></a>

## UActorModifierCoreLibrary::EnableModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 169 · function

```
bool UActorModifierCoreLibrary::EnableModifier(UActorModifierCoreBase * InModifier,bool bInState)
```

AST · строки 169–179

```
171 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
173 Если (!IsValid(InModifier) || !IsValid(InModifier->GetModifiedActor()) || !ModifierSubsystem)
175   Возвращает false
178 Возвращает ModifierSubsystem->EnableModifiers({InModifier}, bInState)
```

<a id="sym-828070"></a>

## UActorModifierCoreLibrary::IsModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 181 · function

```
bool UActorModifierCoreLibrary::IsModifierEnabled(const UActorModifierCoreBase * InModifier,bool & bOutEnabled)
```

AST · строки 181–191

```
183 Если (!IsValid(InModifier) || !IsValid(InModifier->GetModifiedActor()))
185   Возвращает false
188 Записывает в bOutEnabled значение InModifier->IsModifierEnabled()
190 Возвращает true
```

<a id="sym-828071"></a>

## UActorModifierCoreLibrary::GetModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 193 · function

```
bool UActorModifierCoreLibrary::GetModifierStack(const UActorModifierCoreBase * InModifier,UActorModifierCoreStack * & OutModifierStack)
```

AST · строки 193–205

```
195 Записывает в OutModifierStack значение nullptr
197 Если (!IsValid(InModifier))
199   Возвращает false
202 Записывает в OutModifierStack значение InModifier->GetModifierStack()
204 Возвращает !!OutModifierStack
```

<a id="sym-828072"></a>

## UActorModifierCoreLibrary::GetModifierActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 207 · function

```
bool UActorModifierCoreLibrary::GetModifierActor(const UActorModifierCoreBase * InModifier,AActor * & OutModifiedActor)
```

AST · строки 207–219

```
209 Записывает в OutModifiedActor значение nullptr
211 Если (!IsValid(InModifier))
213   Возвращает false
216 Записывает в OutModifiedActor значение InModifier->GetModifiedActor()
218 Возвращает !!OutModifiedActor
```

<a id="sym-828073"></a>

## UActorModifierCoreLibrary::GetModifierName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 221 · function

```
bool UActorModifierCoreLibrary::GetModifierName(const UActorModifierCoreBase * InModifier,FName & OutModifierName)
```

AST · строки 221–233

```
223 Записывает в OutModifierName значение NAME_None
225 Если (!IsValid(InModifier))
227   Возвращает false
230 Записывает в OutModifierName значение InModifier->GetModifierName()
232 Возвращает !OutModifierName.IsNone()
```

<a id="sym-828074"></a>

## UActorModifierCoreLibrary::GetModifierNameByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 235 · function

```
bool UActorModifierCoreLibrary::GetModifierNameByClass(TSubclassOf<UActorModifierCoreBase> InModifierClass,FName & OutModifierName)
```

AST · строки 235–249

```
237 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
238 Объявляет — const UClass* ModifierClass = InModifierClass.Get();
239 Записывает в OutModifierName значение NAME_None
241 Если (!ModifierClass || !ModifierSubsystem)
243   Возвращает false
246 Записывает в OutModifierName значение ModifierSubsystem->GetRegisteredModifierName(ModifierClass)
248 Возвращает !OutModifierName.IsNone()
```

<a id="sym-828075"></a>

## UActorModifierCoreLibrary::GetModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 251 · function

```
bool UActorModifierCoreLibrary::GetModifierCategory(const UActorModifierCoreBase * InModifier,FName & OutModifierCategory)
```

AST · строки 251–263

```
253 Записывает в OutModifierCategory значение NAME_None
255 Если (!IsValid(InModifier))
257   Возвращает false
260 Записывает в OutModifierCategory значение InModifier->GetModifierCategory()
262 Возвращает !OutModifierCategory.IsNone()
```

<a id="sym-828076"></a>

## UActorModifierCoreLibrary::GetModifierCategoryByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 265 · function

```
bool UActorModifierCoreLibrary::GetModifierCategoryByClass(TSubclassOf<UActorModifierCoreBase> InModifierClass,FName & OutModifierCategory)
```

AST · строки 265–280

```
267 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
268 Объявляет — const UClass* ModifierClass = InModifierClass.Get();
269 Записывает в OutModifierCategory значение NAME_None
271 Если (!ModifierClass || !ModifierSubsystem)
273   Возвращает false
276 Объявляет — const FName ModifierName = ModifierSubsystem->GetRegisteredModifierName(ModifierClass);
277 Записывает в OutModifierCategory значение ModifierSubsystem->GetModifierCategory(ModifierName)
279 Возвращает !OutModifierCategory.IsNone()
```

<a id="sym-828077"></a>

## UActorModifierCoreLibrary::GetModifierCategories

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 282 · function

```
bool UActorModifierCoreLibrary::GetModifierCategories(TSet<FName> & OutModifierCategories)
```

AST · строки 282–295

```
284 Вызывает OutModifierCategories.Empty()
285 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
287 Если (!ModifierSubsystem)
289   Возвращает false
292 Записывает в OutModifierCategories значение ModifierSubsystem->GetModifierCategories()
294 Возвращает true
```

<a id="sym-828078"></a>

## UActorModifierCoreLibrary::GetModifiersByCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 297 · function

```
bool UActorModifierCoreLibrary::GetModifiersByCategory(FName InCategory,TSet<TSubclassOf<UActorModifierCoreBase>> & OutSupportedModifierClasses)
```

AST · строки 297–318

```
299 Вызывает OutSupportedModifierClasses.Empty()
300 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
302 Если (InCategory.IsNone() || !ModifierSubsystem)
304   Возвращает false
307 Перебор — for (const FName& ModifierName : ModifierSubsystem->GetCategoryModifiers(InCategory))
309   Объявляет — TSubclassOf<UActorModifierCoreBase> ModifierClass = ModifierSubsystem->GetRegisteredModifierClass(ModifierName);
311   Если (ModifierClass.Get())
313     Вызывает OutSupportedModifierClasses.Add(ModifierClass)
317 Возвращает true
```

<a id="sym-828079"></a>

## UActorModifierCoreLibrary::GetModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 320 · function

```
bool UActorModifierCoreLibrary::GetModifierClass(FName InModifierName,TSubclassOf<UActorModifierCoreBase> & OutModifierClass)
```

AST · строки 320–333

```
322 Записывает в OutModifierClass значение nullptr
323 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
325 Если (InModifierName.IsNone() || !ModifierSubsystem)
327   Возвращает false
330 Записывает в OutModifierClass значение ModifierSubsystem->GetRegisteredModifierClass(InModifierName)
332 Возвращает !!OutModifierClass.Get()
```

<a id="sym-828080"></a>

## UActorModifierCoreLibrary::GetStackModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 335 · function

```
bool UActorModifierCoreLibrary::GetStackModifiers(const UActorModifierCoreStack * InModifierStack,TArray<UActorModifierCoreBase * > & OutModifiers)
```

AST · строки 335–347

```
337 Вызывает OutModifiers.Empty()
339 Если (!IsValid(InModifierStack) || !IsValid(InModifierStack->GetModifiedActor()))
341   Возвращает false
344 Записывает в OutModifiers значение InModifierStack->GetModifiers()
346 Возвращает true
```

<a id="sym-828081"></a>

## UActorModifierCoreLibrary::GetDependentModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 349 · function

```
bool UActorModifierCoreLibrary::GetDependentModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutModifiers)
```

AST · строки 349–363

```
351 Вызывает OutModifiers.Empty()
353 Если (!IsValid(InModifier) || !InModifier->GetModifierStack())
355   Возвращает false
358 Объявляет — const UActorModifierCoreStack* Stack = InModifier->GetModifierStack();
360 Вызывает Stack->GetDependentModifiers(InModifier, OutModifiers)
362 Возвращает true
```

<a id="sym-828082"></a>

## UActorModifierCoreLibrary::GetRequiredModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 365 · function

```
bool UActorModifierCoreLibrary::GetRequiredModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutModifiers)
```

AST · строки 365–379

```
367 Вызывает OutModifiers.Empty()
369 Если (!IsValid(InModifier) || !InModifier->GetModifierStack())
371   Возвращает false
374 Объявляет — const UActorModifierCoreStack* Stack = InModifier->GetModifierStack();
376 Вызывает Stack->GetRequiredModifiers(InModifier, OutModifiers)
378 Возвращает true
```

<a id="sym-828083"></a>

## UActorModifierCoreLibrary::FindModifierByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 381 · function

```
UActorModifierCoreBase * UActorModifierCoreLibrary::FindModifierByClass(UActorModifierCoreStack * InModifierStack,TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

AST · строки 381–389

```
383 Если (IsValid(InModifierStack))
385   Возвращает InModifierStack->FindModifier(InModifierClass)
388 Возвращает nullptr
```

<a id="sym-828084"></a>

## UActorModifierCoreLibrary::FindModifierByName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 391 · function

```
UActorModifierCoreBase * UActorModifierCoreLibrary::FindModifierByName(const UActorModifierCoreStack * InModifierStack,FName InModifierName)
```

AST · строки 391–399

```
393 Если (IsValid(InModifierStack))
395   Возвращает InModifierStack->FindModifier(InModifierName)
398 Возвращает nullptr
```

<a id="sym-828085"></a>

## UActorModifierCoreLibrary::FindModifiersByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 401 · function

```
TArray<UActorModifierCoreBase * > UActorModifierCoreLibrary::FindModifiersByClass(UActorModifierCoreStack * InModifierStack,TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

AST · строки 401–409

```
403 Если (IsValid(InModifierStack))
405   Возвращает InModifierStack->FindModifiers(InModifierClass)
408 Возвращает {}
```

<a id="sym-828086"></a>

## UActorModifierCoreLibrary::FindModifiersByName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 411 · function

```
TArray<UActorModifierCoreBase * > UActorModifierCoreLibrary::FindModifiersByName(UActorModifierCoreStack * InModifierStack,FName InModifierName)
```

AST · строки 411–419

```
413 Если (IsValid(InModifierStack))
415   Возвращает InModifierStack->FindModifiers(InModifierName)
418 Возвращает {}
```

<a id="sym-828087"></a>

## UActorModifierCoreLibrary::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 421 · function

```
bool UActorModifierCoreLibrary::ContainsModifier(UActorModifierCoreStack * InModifierStack,UActorModifierCoreBase * InModifier)
```

AST · строки 421–429

```
423 Если (IsValid(InModifierStack))
425   Возвращает InModifierStack->ContainsModifier(InModifier)
428 Возвращает false
```

<a id="sym-828088"></a>

## UActorModifierCoreLibrary::GetSupportedModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 431 · function

```
bool UActorModifierCoreLibrary::GetSupportedModifiers(AActor * InActor,TSet<TSubclassOf<UActorModifierCoreBase>> & OutSupportedModifierClasses,EActorModifierCoreStackPosition InContextPosition,UActorModifierCoreBase * InContextModifier)
```

AST · строки 431–452

```
433 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
434 Вызывает OutSupportedModifierClasses.Empty()
436 Если (IsValid(InActor) || !ModifierSubsystem)
438   Возвращает false
441 Перебор — for (const FName& ModifierName : ModifierSubsystem->GetAllowedModifiers(InActor, InContextModifier, InContextPosition))
443   Объявляет — TSubclassOf<UActorModifierCoreBase> ModifierClass = ModifierSubsystem->GetRegisteredModifierClass(ModifierName);
445   Если (ModifierClass.Get())
447     Вызывает OutSupportedModifierClasses.Add(ModifierClass)
451 Возвращает true
```

<a id="sym-828089"></a>

## UActorModifierCoreLibrary::GetAvailableModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 454 · function

```
bool UActorModifierCoreLibrary::GetAvailableModifiers(TSet<TSubclassOf<UActorModifierCoreBase>> & OutAvailableModifierClasses)
```

AST · строки 454–467

```
456 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
457 Вызывает OutAvailableModifierClasses.Empty()
459 Если (!ModifierSubsystem)
461   Возвращает false
464 Записывает в OutAvailableModifierClasses значение ModifierSubsystem->GetRegisteredModifierClasses()
466 Возвращает true
```

<a id="sym-828090"></a>

## UActorModifierCoreLibrary::SetModifierMetadataName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 469 · function

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataName(FActorModifierCoreMetadata & InMetadata,FName InName)
```

Границы Ctags · строки 469–473

```
471 Вызывает InMetadata.SetName(InName)
472 Возвращает InMetadata
```

<a id="sym-828091"></a>

## UActorModifierCoreLibrary::SetModifierMetadataCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 475 · function

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataCategory(FActorModifierCoreMetadata & InMetadata,FName InCategory)
```

Границы Ctags · строки 475–479

```
477 Вызывает InMetadata.SetCategory(InCategory)
478 Возвращает InMetadata
```

<a id="sym-828092"></a>

## UActorModifierCoreLibrary::SetModifierMetadataDisplayName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 481 · function

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataDisplayName(FActorModifierCoreMetadata & InMetadata,const FText & InName)
```

Границы Ctags · строки 481–487

```
483 Ветка препроцессора — #if WITH_EDITOR
484   Вызывает InMetadata.SetDisplayName(InName)
486 Возвращает InMetadata
```

<a id="sym-828093"></a>

## UActorModifierCoreLibrary::SetModifierMetadataColor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 489 · function

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataColor(FActorModifierCoreMetadata & InMetadata,const FLinearColor & InColor)
```

Границы Ctags · строки 489–495

```
491 Ветка препроцессора — #if WITH_EDITOR
492   Вызывает InMetadata.SetColor(InColor)
494 Возвращает InMetadata
```

<a id="sym-828094"></a>

## UActorModifierCoreLibrary::SetModifierMetadataDescription

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 497 · function

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataDescription(FActorModifierCoreMetadata & InMetadata,const FText & InDescription)
```

Границы Ctags · строки 497–503

```
499 Ветка препроцессора — #if WITH_EDITOR
500   Вызывает InMetadata.SetDescription(InDescription)
502 Возвращает InMetadata
```

<a id="sym-828095"></a>

## UActorModifierCoreLibrary::AddModifierMetadataDependency

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 505 · function

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::AddModifierMetadataDependency(FActorModifierCoreMetadata & InMetadata,TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

Границы Ctags · строки 505–513

```
507 Если (const UActorModifierCoreBase* Modifier = InModifierClass.GetDefaultObject())
509   Вызывает InMetadata.AddDependency(Modifier->GetModifierName())
512 Возвращает InMetadata
```

<a id="sym-828096"></a>

## UActorModifierCoreLibrary::SetModifierMetadataCompatibilityRule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreLibrary.cpp, строка 515 · function

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataCompatibilityRule(FActorModifierCoreMetadata & InMetadata,const FModifierCompatibilityRule & InDelegate)
```

Границы Ctags · строки 515–519

```
517 Вызывает InMetadata.SetCompatibilityRule(InDelegate)
518 Возвращает InMetadata
```

<a id="sym-828097"></a>

## UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreUtilities.cpp, строка 11 · function

```
UActorModifierCoreBase * UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(const AActor * InStartActor,const TSubclassOf<UActorModifierCoreBase> & InModifierClass)
```

AST · строки 11–34

```
13 Объявляет — UActorModifierCoreBase* FoundModifier = nullptr;
15 Если (!InStartActor || !InModifierClass)
17   Возвращает FoundModifier
20 Если (const UActorModifierCoreComponent* ModifierComponent = InStartActor->FindComponentByClass<UActorModifierCoreComponent>())
22   Если (const UActorModifierCoreStack* ModifierStack = ModifierComponent->GetModifierStack())
24     Записывает в FoundModifier значение ModifierStack->FindModifier(InModifierClass.Get())
28 Если (FoundModifier)
30   Возвращает FoundModifier
33 Возвращает FindFirstActorModifierByClass(InStartActor->GetAttachParentActor(), InModifierClass)
```

<a id="sym-828098"></a>

## UE::ActorModifierCore::Utilities::GetActorNameSafe

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Modifiers/Utilities/ActorModifierCoreUtilities.cpp, строка 36 · function

```
FString UE::ActorModifierCore::Utilities::GetActorNameSafe(const AActor * InActor)
```

AST · строки 36–43

```
38 Если (InActor)
40   Возвращает InActor->GetActorNameOrLabel()
42 Возвращает TEXT("None")
```

<a id="sym-828099"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorModifierCoreSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-828100"></a>

## UActorModifierCoreSubsystem::UActorModifierCoreSubsystem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 34 · function

```
UActorModifierCoreSubsystem::UActorModifierCoreSubsystem()
```

AST · строки 34–37

```
35 Инициализирует — : UEngineSubsystem()
36 Пустое тело функции.
```

<a id="sym-828101"></a>

## UActorModifierCoreSubsystem::Get

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 39 · function

```
UActorModifierCoreSubsystem * UActorModifierCoreSubsystem::Get()
```

AST · строки 39–46

```
41 Если (GEngine)
43   Возвращает GEngine->GetEngineSubsystem<UActorModifierCoreSubsystem>()
45 Возвращает nullptr
```

<a id="sym-828102"></a>

## UActorModifierCoreSubsystem::GetModifierTicker

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 48 · function

```
FTSTicker & UActorModifierCoreSubsystem::GetModifierTicker()
```

Границы Ctags · строки 48–51

```
50 Возвращает ModifierTicker
```

<a id="sym-828103"></a>

## UActorModifierCoreSubsystem::Initialize

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 53 · function

```
void UActorModifierCoreSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 53–70

```
55 Вызывает Super::Initialize(Collection)
57 Вызывает ScanForModifiers()
59 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
61 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
62 Вызывает AssetRegistry.OnFilesLoaded().AddUObject(this, &UActorModifierCoreSubsystem::OnAssetRegistryFilesLoaded)
63 Вызывает AssetRegistry.OnAssetAdded().AddUObject(this, &UActorModifierCoreSubsystem::OnAssetRegistryAssetAdded)
64 Вызывает AssetRegistry.OnAssetRemoved().AddUObject(this, &UActorModifierCoreSubsystem::OnAssetRegistryAssetRemoved)
65 Вызывает AssetRegistry.OnAssetUpdated().AddUObject(this, &UActorModifierCoreSubsystem::OnAssetRegistryAssetUpdated)
67 Ветка препроцессора — #if WITH_EDITOR
68   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UActorModifierCoreSubsystem::OnBlueprintObjectsReplaced)
```

<a id="sym-828104"></a>

## UActorModifierCoreSubsystem::Deinitialize

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 72 · function

```
void UActorModifierCoreSubsystem::Deinitialize()
```

AST · строки 72–98

```
74 Вызывает ModifierTicker.Reset()
77 Объявляет — TArray<FName> ModifierNames;
78 Вызывает ModifiersMetadata.GetKeys(ModifierNames)
79 Перебор — for (FName& ModifierName : ModifierNames)
81   Вызывает UnregisterModifierClass(ModifierName)
84 Если (const FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
86   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule->Get();
87   Вызывает AssetRegistry.OnFilesLoaded().RemoveAll(this)
88   Вызывает AssetRegistry.OnAssetAdded().RemoveAll(this)
89   Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
90   Вызывает AssetRegistry.OnAssetUpdated().RemoveAll(this)
93 Ветка препроцессора — #if WITH_EDITOR
94   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
97 Вызывает Super::Deinitialize()
```

<a id="sym-828105"></a>

## UActorModifierCoreSubsystem::OnInsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 100 · function

```
void UActorModifierCoreSubsystem::OnInsertModifier(const FActorModifierCoreStackInsertOp & InInsertOp) const
```

AST · строки 100–112

```
102 Ветка препроцессора — #if WITH_EDITOR
103   Если (FEngineAnalytics::IsAvailable())
105     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
106     Вызывает Attributes.Reserve(2)
107     Вызывает Attributes.Emplace(TEXT("Action"), TEXT("Insert"))
108     Вызывает Attributes.Emplace(TEXT("Name"), InInsertOp.NewModifierName.ToString())
109     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.ActorModifiers.Modifier"), Attributes)
```

<a id="sym-828106"></a>

## UActorModifierCoreSubsystem::RegisterModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 114 · function

```
bool UActorModifierCoreSubsystem::RegisterModifierClass(const UClass * InModifierClass,bool bInOverrideIfExists)
```

AST с фрагментами · строки 114–168

```
116 Если (!InModifierClass)
118   Возвращает false
121 Если (!InModifierClass->IsChildOf(UActorModifierCoreBase::StaticClass()) || InModifierClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
124   Возвращает false
127 Если (!bInOverrideIfExists && IsRegisteredModifierClass(InModifierClass))
129   Возвращает false
132 Если (UActorModifierCoreBase* CDO = InModifierClass->GetDefaultObject<UActorModifierCoreBase>())
134   Вызывает CDO->PostModifierCDOCreation()
136   Если (!CDO->Metadata.IsValid() || !CDO->Metadata->GetClass())
138     Вызывает UE_LOGF(LogActorModifierCoreSubsystem, Warning, "[%ls] Could not register modifier class : Modifier metadata is invalid", *CDO->GetClass()->GetName())
139     Возвращает false
142   Если (CDO->IsModifierStack())
144     Возвращает false
147   Объявляет — const FName ModifierName = CDO->GetModifierName();
149   Если (ModifierName.IsNone())
151     Вызывает UE_LOGF(LogActorModifierCoreSubsystem, Warning, "[%ls] Could not register modifier class : Modifier name is invalid", *CDO->GetClass()->GetName())
152     Возвращает false
155   Если (bInOverrideIfExists && IsRegisteredModifierClass(ModifierName))
157     Вызывает UnregisterModifierClass(ModifierName)
160   Вызывает ModifiersMetadata.Add(ModifierName, CDO->Metadata.ToSharedRef())
162   Вызывает UActorModifierCoreSubsystem::OnModifierClassRegisteredDelegate.Broadcast(*CDO->Metadata)
164   Возвращает true
167 Возвращает false
```

<a id="sym-828107"></a>

## UActorModifierCoreSubsystem::UnregisterModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 170 · function

```
bool UActorModifierCoreSubsystem::UnregisterModifierClass(const FName & InName)
```

AST · строки 170–179

```
172 Если (TSharedRef<FActorModifierCoreMetadata> const* ModifierMetadata = ModifiersMetadata.Find(InName))
174   Вызывает UActorModifierCoreSubsystem::OnModifierClassUnregisteredDelegate.Broadcast(**ModifierMetadata)
175   Возвращает ModifiersMetadata.Remove(InName) != 0
178 Возвращает false
```

<a id="sym-828108"></a>

## UActorModifierCoreSubsystem::UnregisterModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 181 · function

```
bool UActorModifierCoreSubsystem::UnregisterModifierClass(const UClass * InModifierClass)
```

AST · строки 181–196

```
183 Объявляет — bool bUnregistered = false;
185 Цикл — for (TMap<FName, TSharedRef<FActorModifierCoreMetadata>>::TIterator It(ModifiersMetadata); It; ++It)
187   Если (It->Value->GetClass() == InModifierClass)
189     Вызывает UActorModifierCoreSubsystem::OnModifierClassUnregisteredDelegate.Broadcast(*It.Value())
190     Вызывает It.RemoveCurrent()
191     Записывает в bUnregistered значение true
195 Возвращает bUnregistered
```

<a id="sym-828109"></a>

## UActorModifierCoreSubsystem::IsRegisteredModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 198 · function

```
bool UActorModifierCoreSubsystem::IsRegisteredModifierClass(const FName & InName) const
```

Возвращает результат ModifiersMetadata.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает ModifiersMetadata.Contains(InName)
```

<a id="sym-828110"></a>

## UActorModifierCoreSubsystem::IsRegisteredModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 203 · function

```
bool UActorModifierCoreSubsystem::IsRegisteredModifierClass(const UClass * InClass) const
```

AST · строки 203–214

```
205 Перебор — for (const TPair<FName, TSharedRef<FActorModifierCoreMetadata>>& ModifierMetadataPair : ModifiersMetadata)
207   Если (ModifierMetadataPair.Value->GetClass() == InClass)
209     Возвращает true
213 Возвращает false
```

<a id="sym-828111"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifierName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 216 · function

```
FName UActorModifierCoreSubsystem::GetRegisteredModifierName(const UClass * InModifierClass) const
```

AST · строки 216–232

```
218 Если (!InModifierClass)
220   Возвращает NAME_None
223 Перебор — for (const TPair<FName, TSharedRef<FActorModifierCoreMetadata>>& ModifierMetadataPair : ModifiersMetadata)
225   Если (ModifierMetadataPair.Value->GetClass() == InModifierClass)
227     Возвращает ModifierMetadataPair.Key
231 Возвращает NAME_None
```

<a id="sym-828112"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 234 · function

```
TSubclassOf<UActorModifierCoreBase> UActorModifierCoreSubsystem::GetRegisteredModifierClass(FName InModifierName) const
```

AST · строки 234–249

```
236 Объявляет — TSubclassOf<UActorModifierCoreBase> ModifierClass;
238 Если (InModifierName.IsNone())
240   Возвращает ModifierClass
243 Если (TSharedRef<FActorModifierCoreMetadata> const* ModifierMetadata = ModifiersMetadata.Find(InModifierName))
245   Записывает в ModifierClass значение (*ModifierMetadata)->GetClass()
248 Возвращает ModifierClass
```

<a id="sym-828113"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifierClasses

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 251 · function

```
TSet<TSubclassOf<UActorModifierCoreBase>> UActorModifierCoreSubsystem::GetRegisteredModifierClasses() const
```

AST · строки 251–265

```
253 Объявляет — TSet<TSubclassOf<UActorModifierCoreBase>> ModifiersClass;
254 Вызывает ModifiersClass.Reserve(ModifiersMetadata.Num())
256 Перебор — for (const TPair<FName, TSharedRef<FActorModifierCoreMetadata>>& ModifierMetadataPair : ModifiersMetadata)
258   Если (ModifierMetadataPair.Value->GetClass())
260     Вызывает ModifiersClass.Add(ModifierMetadataPair.Value->GetClass())
264 Возвращает ModifiersClass
```

<a id="sym-828114"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 267 · function

```
TSet<FName> UActorModifierCoreSubsystem::GetRegisteredModifiers() const
```

AST · строки 267–272

```
269 Объявляет — TArray<FName> OutModifiers;
270 Вызывает ModifiersMetadata.GenerateKeyArray(OutModifiers)
271 Возвращает TSet<FName>(OutModifiers)
```

<a id="sym-828115"></a>

## UActorModifierCoreSubsystem::GetAllowedModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 274 · function

```
TSet<FName> UActorModifierCoreSubsystem::GetAllowedModifiers(AActor * InActor,UActorModifierCoreBase * InContextModifier,EActorModifierCoreStackPosition InContextPosition) const
```

AST · строки 274–369

```
276 Объявляет — TSet<FName> OutModifiers;
278 Если (!IsValid(InActor))
280   Возвращает OutModifiers
283 Если (IsValid(InContextModifier) && InContextModifier->IsModifierStack())
285   Возвращает OutModifiers
289 Вызывает ForEachModifierMetadata([InActor, &OutModifiers](const FActorModifierCoreMetadata& InMetadata)->bool { if (InMetadata.IsCompatibleWith(InActor)) { OutModifiers.Add(InMetadata.GetName()); } return true; })
298 Объявляет — const UActorModifierCoreStack* ActorRootStack = GetActorModifierStack(InActor);
300 Если (!IsValid(ActorRootStack))
302   Возвращает OutModifiers
305 Объявляет — UActorModifierCoreBase* BeforeModifier = InContextPosition == EActorModifierCoreStackPosition::Before ? InContextModifier : nullptr;
306 Объявляет — UActorModifierCoreBase* AfterModifier = InContextPosition == EActorModifierCoreStackPosition::After ? nullptr : InContextModifier;
309 Объявляет — bool bPrecedingContextModifier = true;
310 Вызывает ActorRootStack->ProcessFunction([this, BeforeModifier, AfterModifier, &OutModifiers, &bPrecedingContextModifier](const UActorModifierCoreBase* InModifier)->bool { TSet<FName> RemoveModifiers; if (BeforeModifier && BeforeModifier == InModifier) { bPrecedingContextModifier = false; } for (const FName& SupportedModifier : OutModifiers) { ProcessModifierMetadata(SupportedModifier, [&RemoveModifiers, bPrecedingContextModifier, InModifier](const FActorModifierCoreMetadata& InMetadata)->bool { // remove multiple modifier if not allowed if (!InMetadata.IsMultipleAllowed() && InModifier->GetModifierName() == InMetadata.GetName()) { RemoveModifiers.Add(InMetadata.GetName()); } // remove modifier if not allowed before or after this one if (bPrecedingContextModifier) { // check if we can add this modifier after this since we are preceding context modifier if (!InMetadata.IsAllowedAfter(InModifier->GetModifierName())) { RemoveModifiers.Add(InMetadata.GetName()); } } else { // check if we can add this modifier before this since we are following context modifier if (!InMetadata.IsAllowedBefore(InModifier->GetModifierName())) { RemoveModifiers.Add(InMetadata.GetName()); } } return true; }); } // supported modifiers minus remove modifiers OutModifiers = OutModifiers.Difference(RemoveModifiers); // leave loop if empty if (OutModifiers.IsEmpty()) { return false; } if (AfterModifier && AfterModifier == InModifier) { bPrecedingContextModifier = false; } return true; })
368 Возвращает OutModifiers
```

<a id="sym-828116"></a>

## UActorModifierCoreSubsystem::GetAllowedModifiers::__anon9c4a4cdf0102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 290 · function

```
bool UActorModifierCoreSubsystem::GetAllowedModifiers::__anon9c4a4cdf0102(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 290–296

```
289 Захват лямбды — [InActor, &OutModifiers]
291 Если (InMetadata.IsCompatibleWith(InActor))
293   Вызывает OutModifiers.Add(InMetadata.GetName())
295 Возвращает true
```

<a id="sym-828117"></a>

## UActorModifierCoreSubsystem::GetAllowedModifiers::__anon9c4a4cdf0202

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 311 · function

```
bool UActorModifierCoreSubsystem::GetAllowedModifiers::__anon9c4a4cdf0202(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 311–366

```
310 Захват лямбды — [this, BeforeModifier, AfterModifier, &OutModifiers, &bPrecedingContextModifier]
312 Объявляет — TSet<FName> RemoveModifiers;
314 Если (BeforeModifier && BeforeModifier == InModifier)
316   Записывает в bPrecedingContextModifier значение false
319 Перебор — for (const FName& SupportedModifier : OutModifiers)
321   Вызывает ProcessModifierMetadata(SupportedModifier, [&RemoveModifiers, bPrecedingContextModifier, InModifier](const FActorModifierCoreMetadata& InMetadata)->bool { // remove multiple modifier if not allowed if (!InMetadata.IsMultipleAllowed() && InModifier->GetModifierName() == InMetadata.GetName()) { RemoveModifiers.Add(InMetadata.GetName()); } // remove modifier if not allowed before or after this one if (bPrecedingContextModifier) { // check if we can add this modifier after this since we are preceding context modifier if (!InMetadata.IsAllowedAfter(InModifier->GetModifierName())) { RemoveModifiers.Add(InMetadata.GetName()); } } else { // check if we can add this modifier before this since we are following context modifier if (!InMetadata.IsAllowedBefore(InModifier->GetModifierName())) { RemoveModifiers.Add(InMetadata.GetName()); } } return true; })
352 Записывает в OutModifiers значение OutModifiers.Difference(RemoveModifiers)
355 Если (OutModifiers.IsEmpty())
357   Возвращает false
360 Если (AfterModifier && AfterModifier == InModifier)
362   Записывает в bPrecedingContextModifier значение false
365 Возвращает true
```

<a id="sym-828118"></a>

## UActorModifierCoreSubsystem::GetAllowedModifiers::__anon9c4a4cdf0202::__anon9c4a4cdf0302

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 322 · function

```
bool UActorModifierCoreSubsystem::GetAllowedModifiers::__anon9c4a4cdf0202::__anon9c4a4cdf0302(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 322–348

```
321 Захват лямбды — [&RemoveModifiers, bPrecedingContextModifier, InModifier]
324 Если (!InMetadata.IsMultipleAllowed() && InModifier->GetModifierName() == InMetadata.GetName())
326   Вызывает RemoveModifiers.Add(InMetadata.GetName())
330 Если (bPrecedingContextModifier)
333   Если (!InMetadata.IsAllowedAfter(InModifier->GetModifierName()))
335     Вызывает RemoveModifiers.Add(InMetadata.GetName())
338 Иначе
341   Если (!InMetadata.IsAllowedBefore(InModifier->GetModifierName()))
343     Вызывает RemoveModifiers.Add(InMetadata.GetName())
347 Возвращает true
```

<a id="sym-828119"></a>

## UActorModifierCoreSubsystem::GetCategoryModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 371 · function

```
TSet<FName> UActorModifierCoreSubsystem::GetCategoryModifiers(const FName & InCategory) const
```

AST · строки 371–382

```
373 Объявляет — TSet<FName> OutModifiers;
374 Перебор — for (const TPair<FName, TSharedRef<FActorModifierCoreMetadata>>& ModifierMetadataPair : ModifiersMetadata)
376   Если (InCategory == ModifierMetadataPair.Value->GetCategory())
378     Вызывает OutModifiers.Add(ModifierMetadataPair.Key)
381 Возвращает OutModifiers
```

<a id="sym-828120"></a>

## UActorModifierCoreSubsystem::GetModifierCategories

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 384 · function

```
TSet<FName> UActorModifierCoreSubsystem::GetModifierCategories() const
```

AST · строки 384–392

```
386 Объявляет — TSet<FName> OutCategories;
387 Перебор — for (const TPair<FName, TSharedRef<FActorModifierCoreMetadata>>& ModifierMetadataPair : ModifiersMetadata)
389   Вызывает OutCategories.Add(ModifierMetadataPair.Value->GetCategory())
391 Возвращает OutCategories
```

<a id="sym-828121"></a>

## UActorModifierCoreSubsystem::GetModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 394 · function

```
FName UActorModifierCoreSubsystem::GetModifierCategory(const FName & InModifier) const
```

AST · строки 394–402

```
396 Объявляет — FName Category;
397 Если (TSharedRef<FActorModifierCoreMetadata> const* ModifierMetadata = ModifiersMetadata.Find(InModifier))
399   Записывает в Category значение (*ModifierMetadata)->GetCategory()
401 Возвращает Category
```

<a id="sym-828122"></a>

## UActorModifierCoreSubsystem::GetHiddenModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 405 · function

```
TSet<FName> UActorModifierCoreSubsystem::GetHiddenModifiers() const
```

AST · строки 405–416

```
407 Объявляет — TSet<FName> OutModifiers;
408 Перебор — for (const TPair<FName, TSharedRef<FActorModifierCoreMetadata>>& ModifierMetadataPair : ModifiersMetadata)
410   Если (ModifierMetadataPair.Value->IsHidden())
412     Вызывает OutModifiers.Add(ModifierMetadataPair.Value->GetName())
415 Возвращает OutModifiers
```

<a id="sym-828123"></a>

## UActorModifierCoreSubsystem::GetAllowedMoveModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 419 · function

```
TArray<UActorModifierCoreBase * > UActorModifierCoreSubsystem::GetAllowedMoveModifiers(UActorModifierCoreBase * InMoveModifier) const
```

AST · строки 419–465

```
421 Объявляет — TArray<UActorModifierCoreBase*> AllowedModifiers;
423 Если (!IsValid(InMoveModifier))
425   Возвращает AllowedModifiers
428 Объявляет — const UActorModifierCoreStack* ModifierStack = InMoveModifier->GetModifierStack();
430 Объявляет — const TConstArrayView<UActorModifierCoreBase*> StackModifiers = ModifierStack->GetModifiers();
432 Если (!StackModifiers.Contains(InMoveModifier))
434   Возвращает AllowedModifiers
437 Объявляет — TSet<UActorModifierCoreBase*> OutRequiredModifiers;
438 Вызывает ModifierStack->GetRequiredModifiers(InMoveModifier, OutRequiredModifiers)
440 Объявляет — TSet<UActorModifierCoreBase*> OutDependentModifiers;
441 Вызывает ModifierStack->GetDependentModifiers(InMoveModifier, OutDependentModifiers)
443 Вызывает ModifierStack->GetRootModifierStack()->ProcessFunction([this, &OutRequiredModifiers, &OutDependentModifiers, &AllowedModifiers, InMoveModifier](const UActorModifierCoreBase* InModifier)->bool { if (OutRequiredModifiers.Contains(InModifier)) { OutRequiredModifiers.Remove(InModifier); } else if (OutDependentModifiers.Contains(InModifier)) { return false; } else if (OutRequiredModifiers.IsEmpty()) { if (InModifier != InMoveModifier) { AllowedModifiers.Add(const_cast<UActorModifierCoreBase*>(InModifier)); } } return true; })
464 Возвращает AllowedModifiers
```

<a id="sym-828124"></a>

## UActorModifierCoreSubsystem::GetAllowedMoveModifiers::__anon9c4a4cdf0402

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 444 · function

```
bool UActorModifierCoreSubsystem::GetAllowedMoveModifiers::__anon9c4a4cdf0402(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 444–462

```
443 Захват лямбды — [this, &OutRequiredModifiers, &OutDependentModifiers, &AllowedModifiers, InMoveModifier]
445 Если (OutRequiredModifiers.Contains(InModifier))
447   Вызывает OutRequiredModifiers.Remove(InModifier)
449 Иначе
449   Если (OutDependentModifiers.Contains(InModifier))
451     Возвращает false
453   Иначе
453     Если (OutRequiredModifiers.IsEmpty())
455       Если (InModifier != InMoveModifier)
457         Вызывает AllowedModifiers.Add(const_cast<UActorModifierCoreBase*>(InModifier))
461 Возвращает true
```

<a id="sym-828125"></a>

## UActorModifierCoreSubsystem::GetSortedModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 467 · function

```
void UActorModifierCoreSubsystem::GetSortedModifiers(const TSet<UActorModifierCoreBase * > & InModifiers,AActor * InTargetActor,UActorModifierCoreBase * InTargetModifier,EActorModifierCoreStackPosition InPosition,TArray<UActorModifierCoreBase * > & OutMoveModifiers,TArray<UActorModifierCoreBase * > & OutCloneModifiers) const
```

AST · строки 467–547

```
469 Объявляет — const UActorModifierCoreSubsystem* const ModifierSubsystem = UActorModifierCoreSubsystem::Get();
471 Если (!IsValid(ModifierSubsystem) || InModifiers.IsEmpty() || !IsValid(InTargetActor))
473   Завершает вызов без значения
476 Перебор — for (UActorModifierCoreBase* Modifier : InModifiers)
478   Если (!IsValid(Modifier))
480     Переходит к следующей итерации — continue;
484   Если (Modifier->GetModifiedActor() != InTargetActor)
486     Вызывает OutCloneModifiers.Add(Modifier)
489   Иначе
491     Вызывает OutMoveModifiers.Add(Modifier)
496 Если (!InTargetModifier)
498   Объявляет — const TSet<FName> AllowedModifiers = ModifierSubsystem->GetAllowedModifiers(InTargetActor, InTargetModifier, InPosition);
500   Вызывает OutMoveModifiers.RemoveAll([&AllowedModifiers](UActorModifierCoreBase* InModifier) { return !IsValid(InModifier) || !AllowedModifiers.Contains(InModifier->GetModifierName()); })
505   Вызывает OutCloneModifiers.RemoveAll([&AllowedModifiers](UActorModifierCoreBase* InModifier) { return !IsValid(InModifier) || !AllowedModifiers.Contains(InModifier->GetModifierName()); })
512 Вызывает OutMoveModifiers.Sort([InTargetModifier](const UActorModifierCoreBase& A, const UActorModifierCoreBase& B) { const FActorModifierCoreMetadata& MetadataA = A.GetModifierMetadata(); const FActorModifierCoreMetadata& MetadataB = B.GetModifierMetadata(); const bool bADependsOnB = MetadataA.DependsOn(MetadataB.GetName()); const UActorModifierCoreStack* StackA = A.GetModifierStack(); const UActorModifierCoreStack* StackB = B.GetModifierStack(); const bool bAIsBeforeB = StackA == StackB && StackA->ContainsModifierBefore(&A, &B); bool bSortOrder = bAIsBeforeB && !bADependsOnB; const UActorModifierCoreBase* DependencyModifier = bADependsOnB ? &A : &B; if (StackA->ContainsModifierAfter(InTargetModifier, DependencyModifier)) { bSortOrder = !bSortOrder; } return bSortOrder; })
533 Вызывает OutCloneModifiers.Sort([](const UActorModifierCoreBase& A, const UActorModifierCoreBase& B) { const FActorModifierCoreMetadata& MetadataA = A.GetModifierMetadata(); const FActorModifierCoreMetadata& MetadataB = B.GetModifierMetadata(); const bool bADependsOnB = MetadataA.DependsOn(MetadataB.GetName()); const UActorModifierCoreStack* StackA = A.GetModifierStack(); const UActorModifierCoreStack* StackB = B.GetModifierStack(); const bool bAIsBeforeB = StackA == StackB && StackA->ContainsModifierBefore(&A, &B); const bool bSortOrder = bAIsBeforeB && !bADependsOnB; return bSortOrder; })
```

<a id="sym-828126"></a>

## UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0502

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 501 · function

```
UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0502(UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [&AllowedModifiers]
502 Возвращает !IsValid(InModifier) || !AllowedModifiers.Contains(InModifier->GetModifierName())
```

<a id="sym-828127"></a>

## UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0602

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 506 · function

```
UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0602(UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 506–508

```
505 Захват лямбды — [&AllowedModifiers]
507 Возвращает !IsValid(InModifier) || !AllowedModifiers.Contains(InModifier->GetModifierName())
```

<a id="sym-828128"></a>

## UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0702

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 513 · function

```
UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0702(const UActorModifierCoreBase& A, const UActorModifierCoreBase& B)
```

Лямбда AST · строки 513–531

```
512 Захват лямбды — [InTargetModifier]
514 Объявляет — const FActorModifierCoreMetadata& MetadataA = A.GetModifierMetadata();
515 Объявляет — const FActorModifierCoreMetadata& MetadataB = B.GetModifierMetadata();
516 Объявляет — const bool bADependsOnB = MetadataA.DependsOn(MetadataB.GetName());
518 Объявляет — const UActorModifierCoreStack* StackA = A.GetModifierStack();
519 Объявляет — const UActorModifierCoreStack* StackB = B.GetModifierStack();
520 Объявляет — const bool bAIsBeforeB = StackA == StackB && StackA->ContainsModifierBefore(&A, &B);
522 Объявляет — bool bSortOrder = bAIsBeforeB && !bADependsOnB;
524 Объявляет — const UActorModifierCoreBase* DependencyModifier = bADependsOnB ? &A : &B;
525 Если (StackA->ContainsModifierAfter(InTargetModifier, DependencyModifier))
527   Записывает в bSortOrder значение !bSortOrder
530 Возвращает bSortOrder
```

<a id="sym-828129"></a>

## UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0802

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 534 · function

```
UActorModifierCoreSubsystem::GetSortedModifiers::__anon9c4a4cdf0802(const UActorModifierCoreBase& A, const UActorModifierCoreBase& B)
```

Лямбда AST · строки 534–546

```
533 Захват лямбды — []
535 Объявляет — const FActorModifierCoreMetadata& MetadataA = A.GetModifierMetadata();
536 Объявляет — const FActorModifierCoreMetadata& MetadataB = B.GetModifierMetadata();
537 Объявляет — const bool bADependsOnB = MetadataA.DependsOn(MetadataB.GetName());
539 Объявляет — const UActorModifierCoreStack* StackA = A.GetModifierStack();
540 Объявляет — const UActorModifierCoreStack* StackB = B.GetModifierStack();
541 Объявляет — const bool bAIsBeforeB = StackA == StackB && StackA->ContainsModifierBefore(&A, &B);
543 Объявляет — const bool bSortOrder = bAIsBeforeB && !bADependsOnB;
545 Возвращает bSortOrder
```

<a id="sym-828130"></a>

## UActorModifierCoreSubsystem::GetTickableTickType

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 549 · function

```
ETickableTickType UActorModifierCoreSubsystem::GetTickableTickType() const
```

AST · строки 549–552

```
551 Возвращает ETickableTickType::Always
```

<a id="sym-828131"></a>

## UActorModifierCoreSubsystem::IsTickableInEditor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 554 · function

```
bool UActorModifierCoreSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 554–557

```
556 Возвращает true
```

<a id="sym-828132"></a>

## UActorModifierCoreSubsystem::Tick

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 559 · function

```
void UActorModifierCoreSubsystem::Tick(float InDeltaTime)
```

AST · строки 559–563

```
561 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorModifierCoreSubsystem::Tick)
562 Вызывает ModifierTicker.Tick(InDeltaTime)
```

<a id="sym-828133"></a>

## UActorModifierCoreSubsystem::GetStatId

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 565 · function

```
TStatId UActorModifierCoreSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UActorModifierCoreSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UActorModifierCoreSubsystem, STATGROUP_Tickables)
```

<a id="sym-828134"></a>

## UActorModifierCoreSubsystem::MoveModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 570 · function

```
bool UActorModifierCoreSubsystem::MoveModifiers(const TArray<UActorModifierCoreBase * > & InModifiers,UActorModifierCoreStack * InStack,FActorModifierCoreStackMoveOp & InMoveOp) const
```

AST · строки 570–633

```
572 Если (!IsValid(InStack) || InModifiers.IsEmpty())
574   Возвращает false
577 Ветка препроцессора — #if WITH_EDITOR
578   Объявляет — static const FText TransactionText = LOCTEXT("MoveModifiers", "Moving {0} modifier(s) {1} modifier {2}");
579   Объявляет — FScopedTransaction Transaction( FText::Format(TransactionText , FText::FromString(FString::FromInt(InModifiers.Num())) , FText::FromString(InMoveOp.MovePosition == EActorModifierCoreStackPosition::After ? TEXT("after") : TEXT("before")) , FText::FromName(InMoveOp.MovePositionContext ? InMoveOp.MovePositionContext->GetModifierName() : InStack->GetModifierName())) , InMoveOp.bShouldTransact);
587 Объявляет — uint32 EditModifierCount = 0;
588 Объявляет — UActorModifierCoreBase* TargetModifier = InMoveOp.MovePositionContext;
590 Вызывает InStack->ProcessLockFunction([InStack, TargetModifier, &InModifiers, &InMoveOp, &EditModifierCount]() { UActorModifierCoreBase* OperationContext = nullptr; for (UActorModifierCoreBase* Modifier : InModifiers) { if (IsValid(Modifier)) { InMoveOp.MoveModifier = Modifier; InMoveOp.MovePositionContext = TargetModifier; // Eg 1: when moving [bend, subdivide] before target modifier X : X is after them in the stack, we want bend added before X and subdivide added before Bend // Eg 2: when moving [subdivide, bend] after target modifier X : X is before them in the stack, we want subdivide after X and bend after subdivide if (OperationContext && ((InMoveOp.MovePosition == EActorModifierCoreStackPosition::After && InStack->ContainsModifierAfter(Modifier, TargetModifier)) || (InMoveOp.MovePosition == EActorModifierCoreStackPosition::Before && InStack->ContainsModifierBefore(Modifier, TargetModifier)))) { InMoveOp.MovePositionContext = OperationContext; } if (InStack->MoveModifier(InMoveOp)) { ++EditModifierCount; OperationContext = Modifier; } else { const AActor* TargetActor = TargetModifier->GetModifiedActor(); const FText& ErrorText = InMoveOp.FailReason ? *InMoveOp.FailReason : FText::GetEmpty(); // Move modifiers on actor failed UE_LOGF(LogActorModifierCoreSubsystem, Warning, "Move modifier %ls on actor %ls failed : %ls", *InMoveOp.MoveModifier->GetModifierName().ToString(), *TargetActor->GetActorNameOrLabel(), *ErrorText.ToString()); break; } } } })
632 Возвращает EditModifierCount > 0
```

<a id="sym-828135"></a>

## UActorModifierCoreSubsystem::MoveModifiers::__anon9c4a4cdf0902

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 591 · function

```
UActorModifierCoreSubsystem::MoveModifiers::__anon9c4a4cdf0902()
```

Лямбда AST · строки 591–630

```
590 Захват лямбды — [InStack, TargetModifier, &InModifiers, &InMoveOp, &EditModifierCount]
592 Объявляет — UActorModifierCoreBase* OperationContext = nullptr;
594 Перебор — for (UActorModifierCoreBase* Modifier : InModifiers)
596   Если (IsValid(Modifier))
598     Записывает в InMoveOp.MoveModifier значение Modifier
599     Записывает в InMoveOp.MovePositionContext значение TargetModifier
603     Если (OperationContext && ((InMoveOp.MovePosition == EActorModifierCoreStackPosition::After && InStack->ContainsModifierAfter(Modifier, TargetModifier)) || (InMoveOp.MovePosition == EActorModifierCoreStackPosition::Before && InStack->ContainsModifierBefore(Modifier, TargetModifier))))
607       Записывает в InMoveOp.MovePositionContext значение OperationContext
610     Если (InStack->MoveModifier(InMoveOp))
612       Операция — ++EditModifierCount
613       Записывает в OperationContext значение Modifier
615     Иначе
617       Объявляет — const AActor* TargetActor = TargetModifier->GetModifiedActor();
618       Объявляет — const FText& ErrorText = InMoveOp.FailReason ? *InMoveOp.FailReason : FText::GetEmpty();
621       Вызывает UE_LOGF(LogActorModifierCoreSubsystem, Warning, "Move modifier %ls on actor %ls failed : %ls", *InMoveOp.MoveModifier->GetModifierName().ToString(), *TargetActor->GetActorNameOrLabel(), *ErrorText.ToString())
626       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-828136"></a>

## UActorModifierCoreSubsystem::CloneModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 635 · function

```
TArray<UActorModifierCoreBase * > UActorModifierCoreSubsystem::CloneModifiers(const TArray<UActorModifierCoreBase * > & InModifiers,UActorModifierCoreStack * InStack,FActorModifierCoreStackCloneOp & InCloneOp) const
```

AST · строки 635–699

```
637 Объявляет — TArray<UActorModifierCoreBase*> NewModifiers;
639 Если (!IsValid(InStack) || InModifiers.IsEmpty())
641   Возвращает NewModifiers
644 Ветка препроцессора — #if WITH_EDITOR
645   Объявляет — static const FText TransactionText = LOCTEXT("CloneModifiers", "Cloning {0} modifier(s) {1} modifier {2}");
646   Объявляет — FScopedTransaction Transaction( FText::Format(TransactionText , FText::FromString(FString::FromInt(InModifiers.Num())) , FText::FromString(InCloneOp.ClonePosition == EActorModifierCoreStackPosition::After ? TEXT("after") : TEXT("before")) , FText::FromName(InCloneOp.ClonePositionContext ? InCloneOp.ClonePositionContext->GetModifierName() : InStack->GetModifierName())) , InCloneOp.bShouldTransact);
654 Объявляет — uint32 EditModifierCount = 0;
655 Объявляет — UActorModifierCoreBase* TargetModifier = InCloneOp.ClonePositionContext;
657 Вызывает InStack->ProcessLockFunction([InStack, TargetModifier, &InModifiers, &InCloneOp, &EditModifierCount, &NewModifiers]() { UActorModifierCoreBase* OperationContext = nullptr; for (UActorModifierCoreBase* Modifier : InModifiers) { if (IsValid(Modifier)) { InCloneOp.ClonePositionContext = TargetModifier; InCloneOp.CloneModifier = Modifier; // When inserting A, B where B depends on A after C, clone A after C then clone B after A if (OperationContext && InCloneOp.ClonePosition == EActorModifierCoreStackPosition::After) { InCloneOp.ClonePositionContext = OperationContext; } UActorModifierCoreBase* NewClonedModifier = InStack->CloneModifier(InCloneOp); NewModifiers.Add(NewClonedModifier); if (NewClonedModifier) { ++EditModifierCount; OperationContext = NewClonedModifier; } else { const AActor* TargetActor = TargetModifier->GetModifiedActor(); const FText& ErrorText = InCloneOp.FailReason ? *InCloneOp.FailReason : FText::GetEmpty(); // Clone modifiers on actor failed UE_LOGF(LogActorModifierCoreSubsystem, Warning, "Clone modifier %ls on actor %ls failed : %ls", *InCloneOp.CloneModifier->GetModifierName().ToString(), *TargetActor->GetActorNameOrLabel(), *ErrorText.ToString()); break; } } } })
698 Возвращает NewModifiers
```

<a id="sym-828137"></a>

## UActorModifierCoreSubsystem::CloneModifiers::__anon9c4a4cdf0a02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 658 · function

```
UActorModifierCoreSubsystem::CloneModifiers::__anon9c4a4cdf0a02()
```

Лямбда AST · строки 658–696

```
657 Захват лямбды — [InStack, TargetModifier, &InModifiers, &InCloneOp, &EditModifierCount, &NewModifiers]
659 Объявляет — UActorModifierCoreBase* OperationContext = nullptr;
660 Перебор — for (UActorModifierCoreBase* Modifier : InModifiers)
662   Если (IsValid(Modifier))
664     Записывает в InCloneOp.ClonePositionContext значение TargetModifier
665     Записывает в InCloneOp.CloneModifier значение Modifier
668     Если (OperationContext && InCloneOp.ClonePosition == EActorModifierCoreStackPosition::After)
670       Записывает в InCloneOp.ClonePositionContext значение OperationContext
673     Объявляет — UActorModifierCoreBase* NewClonedModifier = InStack->CloneModifier(InCloneOp);
674     Вызывает NewModifiers.Add(NewClonedModifier)
676     Если (NewClonedModifier)
678       Операция — ++EditModifierCount
679       Записывает в OperationContext значение NewClonedModifier
681     Иначе
683       Объявляет — const AActor* TargetActor = TargetModifier->GetModifiedActor();
684       Объявляет — const FText& ErrorText = InCloneOp.FailReason ? *InCloneOp.FailReason : FText::GetEmpty();
687       Вызывает UE_LOGF(LogActorModifierCoreSubsystem, Warning, "Clone modifier %ls on actor %ls failed : %ls", *InCloneOp.CloneModifier->GetModifierName().ToString(), *TargetActor->GetActorNameOrLabel(), *ErrorText.ToString())
692       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-828138"></a>

## UActorModifierCoreSubsystem::ValidateModifierCreation

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 701 · function

```
bool UActorModifierCoreSubsystem::ValidateModifierCreation(const FName & InName,const UActorModifierCoreStack * InStack,FText & OutFailReason,UActorModifierCoreBase * InBeforeModifier) const
```

AST · строки 701–798

```
703 Если (!IsValid(InStack))
705   Записывает в OutFailReason значение LOCTEXT("InvalidStackProvided", "Modifier stack provided is invalid")
706   Возвращает false
709 Объявляет — const AActor* ModifiedActor = InStack->GetModifiedActor();
710 Если (!IsValid(ModifiedActor))
712   Записывает в OutFailReason значение LOCTEXT("InvalidActorProvided", "Modified stack actor is invalid")
713   Возвращает false
717 Объявляет — TSharedRef<FActorModifierCoreMetadata> const* ModifierMetadataPtr = ModifiersMetadata.Find(InName);
718 Если (!ModifierMetadataPtr)
720   Записывает в OutFailReason значение FText::Format(LOCTEXT("NoModifierClassRegistered", "No modifier class registered for this modifier name : {0}"), FText::FromName(InName))
721   Возвращает false
724 Объявляет — const TSharedRef<FActorModifierCoreMetadata> ModifierMetadata = *ModifierMetadataPtr;
727 Если (!ModifierMetadata->IsCompatibleWith(ModifiedActor))
729   Записывает в OutFailReason значение FText::Format(LOCTEXT("ModifierActorNotSupported", "Modifier {0} does not support this actor {1}"), FText::FromName(InName), FText::FromString(ModifiedActor->GetActorNameOrLabel()))
730   Возвращает false
734 Объявляет — TArray<FName> ModifierDependencies(ModifierMetadata->GetDependencies());
736 Объявляет — bool bCurrentModifierBefore = true;
737 Объявляет — const bool bMultipleAllowed = ModifierMetadata->IsMultipleAllowed();
738 Объявляет — const bool bResult = InStack->GetRootModifierStack()->ProcessFunction([InName, bMultipleAllowed, ModifierMetadata, &OutFailReason, InBeforeModifier, &bCurrentModifierBefore, &ModifierDependencies](const UActorModifierCoreBase* InModifier)->bool{ // check if we are after or before the last modifier if (InBeforeModifier && InModifier == InBeforeModifier) { bCurrentModifierBefore = false; } // are we creating new modifier after this one ? if (bCurrentModifierBefore) { ModifierDependencies.Remove(InModifier->GetModifierName()); // check if current modifier is allowed after new modifier we want to add if (!ModifierMetadata->IsAllowedAfter(InModifier->GetModifierName())) { OutFailReason = FText::Format(LOCTEXT("NoModifierAllowedAfter", "Modifier {0} is not allowed after modifier {1}"), FText::FromName(InName), FText::FromName(InModifier->GetModifierName())); return false; } } else { // check if current modifier is allowed before new modifier we want to add if (!ModifierMetadata->IsAllowedBefore(InModifier->GetModifierName())) { OutFailReason = FText::Format(LOCTEXT("NoModifierAllowedBefore", "Modifier {0} is not allowed before modifier {1}"), FText::FromName(InName), FText::FromName(InModifier->GetModifierName())); return false; } } // check for multiple modifier of the same type if (!bMultipleAllowed) { if (InModifier->GetModifierName() == InName) { OutFailReason = FText::Format(LOCTEXT("NoMultipleModifierAllowed", "Modifier {0} already exists in stack, unallowed multiple modifier"), FText::FromName(InName)); return false; } } return true; });
782 Если (!bResult)
784   Возвращает false
788 Перебор — for (FName& ModifierDependency : ModifierDependencies)
790   Если (!ValidateModifierCreation(ModifierDependency, InStack, OutFailReason, InBeforeModifier))
792     Записывает в OutFailReason значение FText::Format(LOCTEXT("ModifierRequiredBefore", "Modifier {0} is a dependency for {1} : {2}"), FText::FromName(ModifierDependency), FText::FromName(InName), OutFailReason)
793     Возвращает false
797 Возвращает true
```

<a id="sym-828139"></a>

## UActorModifierCoreSubsystem::ValidateModifierCreation::__anon9c4a4cdf0b02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 739 · function

```
bool UActorModifierCoreSubsystem::ValidateModifierCreation::__anon9c4a4cdf0b02(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 739–780

```
739 Захват лямбды — [InName, bMultipleAllowed, ModifierMetadata, &OutFailReason, InBeforeModifier, &bCurrentModifierBefore, &ModifierDependencies]
742 Если (InBeforeModifier && InModifier == InBeforeModifier)
744   Записывает в bCurrentModifierBefore значение false
748 Если (bCurrentModifierBefore)
750   Вызывает ModifierDependencies.Remove(InModifier->GetModifierName())
753   Если (!ModifierMetadata->IsAllowedAfter(InModifier->GetModifierName()))
755     Записывает в OutFailReason значение FText::Format(LOCTEXT("NoModifierAllowedAfter", "Modifier {0} is not allowed after modifier {1}"), FText::FromName(InName), FText::FromName(InModifier->GetModifierName()))
756     Возвращает false
759 Иначе
762   Если (!ModifierMetadata->IsAllowedBefore(InModifier->GetModifierName()))
764     Записывает в OutFailReason значение FText::Format(LOCTEXT("NoModifierAllowedBefore", "Modifier {0} is not allowed before modifier {1}"), FText::FromName(InName), FText::FromName(InModifier->GetModifierName()))
765     Возвращает false
770 Если (!bMultipleAllowed)
772   Если (InModifier->GetModifierName() == InName)
774     Записывает в OutFailReason значение FText::Format(LOCTEXT("NoMultipleModifierAllowed", "Modifier {0} already exists in stack, unallowed multiple modifier"), FText::FromName(InName))
775     Возвращает false
779 Возвращает true
```

<a id="sym-828140"></a>

## UActorModifierCoreSubsystem::CreateModifierInstance

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 800 · function

```
UActorModifierCoreBase * UActorModifierCoreSubsystem::CreateModifierInstance(const FName & InName,UActorModifierCoreStack * InStack,FText & OutFailReason,UActorModifierCoreBase * InBeforeModifier) const
```

AST · строки 800–814

```
802 Объявляет — UActorModifierCoreBase* NewModifierInstance = nullptr;
803 Если (!ValidateModifierCreation(InName, InStack, OutFailReason, InBeforeModifier))
805   Возвращает NewModifierInstance
808 Если (TSharedRef<FActorModifierCoreMetadata> const* ModifierMetadata = ModifiersMetadata.Find(InName))
810   Записывает в NewModifierInstance значение (*ModifierMetadata)->CreateModifierInstance(InStack)
813 Возвращает NewModifierInstance
```

<a id="sym-828141"></a>

## UActorModifierCoreSubsystem::BuildModifierDependencies

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 816 · function

```
bool UActorModifierCoreSubsystem::BuildModifierDependencies(const FName & InName,TArray<FName> & OutBeforeModifiers) const
```

AST · строки 816–848

```
818 Если (InName.IsNone())
820   Возвращает false
823 Если (TSharedRef<FActorModifierCoreMetadata> const* ModifierMetadata = ModifiersMetadata.Find(InName))
826   Объявляет — const TConstArrayView<FName> RequiredModifiers = (*ModifierMetadata)->GetDependencies();
829   Перебор — for(const FName& RequiredModifier : RequiredModifiers)
832     Если (!OutBeforeModifiers.Contains(RequiredModifier))
834       Если (!BuildModifierDependencies(RequiredModifier, OutBeforeModifiers))
836         Возвращает false
842   Вызывает OutBeforeModifiers.AddUnique(InName)
844   Возвращает true
847 Возвращает false
```

<a id="sym-828142"></a>

## UActorModifierCoreSubsystem::RegisterActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 850 · function

```
bool UActorModifierCoreSubsystem::RegisterActorModifierStack(UActorModifierCoreStack * InStack)
```

AST · строки 850–884

```
853 Если (!InStack || !InStack->IsRootStack())
855   Возвращает false
859 Объявляет — const AActor* Actor = InStack->GetModifiedActor();
860 Если (!Actor)
862   Возвращает false
866 Если (const TWeakObjectPtr<UActorModifierCoreStack>* ActorStack = ModifierStacks.Find(Actor))
869   Если ((*ActorStack).IsValid())
871     Возвращает false
875   Вызывает ModifierStacks.Remove(Actor)
879 Вызывает ModifierStacks.Add(Actor, InStack)
881 Вызывает UActorModifierCoreSubsystem::OnModifierStackRegisteredDelegate.Broadcast(InStack)
883 Возвращает true
```

<a id="sym-828143"></a>

## UActorModifierCoreSubsystem::UnregisterActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 886 · function

```
bool UActorModifierCoreSubsystem::UnregisterActorModifierStack(const AActor * InActor)
```

AST · строки 886–906

```
888 Если (!InActor)
890   Возвращает false
894 Если (const TWeakObjectPtr<UActorModifierCoreStack>* ActorStack = ModifierStacks.Find(InActor))
896   Если ((*ActorStack).IsValid())
898     Вызывает UActorModifierCoreSubsystem::OnModifierStackUnregisteredDelegate.Broadcast((*ActorStack).Get())
901   Вызывает ModifierStacks.Remove(InActor)
903   Возвращает true
905 Возвращает false
```

<a id="sym-828144"></a>

## UActorModifierCoreSubsystem::UnregisterActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 908 · function

```
bool UActorModifierCoreSubsystem::UnregisterActorModifierStack(const UActorModifierCoreStack * InStack)
```

AST · строки 908–915

```
910 Если (const AActor* Actor = GetModifierStackActor(InStack))
912   Возвращает UnregisterActorModifierStack(Actor)
914 Возвращает false
```

<a id="sym-828145"></a>

## UActorModifierCoreSubsystem::IsRegisteredActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 917 · function

```
bool UActorModifierCoreSubsystem::IsRegisteredActorModifierStack(const AActor * InActor) const
```

AST · строки 917–924

```
919 Если (GetActorModifierStack(InActor))
921   Возвращает true
923 Возвращает false
```

<a id="sym-828146"></a>

## UActorModifierCoreSubsystem::IsRegisteredActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 926 · function

```
bool UActorModifierCoreSubsystem::IsRegisteredActorModifierStack(const UActorModifierCoreStack * InStack) const
```

AST · строки 926–933

```
928 Если (const UActorModifierCoreStack* ActorStack = GetActorModifierStack(InStack->GetModifiedActor()))
930   Возвращает ActorStack == InStack
932 Возвращает false
```

<a id="sym-828147"></a>

## UActorModifierCoreSubsystem::GetActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 935 · function

```
UActorModifierCoreStack * UActorModifierCoreSubsystem::GetActorModifierStack(const AActor * InActor) const
```

AST · строки 935–942

```
937 Если (const TWeakObjectPtr<UActorModifierCoreStack>* ActorStack = ModifierStacks.Find(InActor))
939   Возвращает ActorStack->Get()
941 Возвращает nullptr
```

<a id="sym-828148"></a>

## UActorModifierCoreSubsystem::AddActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 944 · function

```
UActorModifierCoreStack * UActorModifierCoreSubsystem::AddActorModifierStack(AActor * InActor) const
```

AST · строки 944–959

```
947 Если (const TWeakObjectPtr<UActorModifierCoreStack>* ActorStack = ModifierStacks.Find(InActor))
949   Возвращает (*ActorStack).Get()
953 Если (const UActorModifierCoreComponent* ModifierComponent = UActorModifierCoreComponent::CreateAndExposeComponent(InActor))
955   Возвращает ModifierComponent->GetModifierStack()
958 Возвращает nullptr
```

<a id="sym-828149"></a>

## UActorModifierCoreSubsystem::GetModifierStackActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 961 · function

```
const AActor * UActorModifierCoreSubsystem::GetModifierStackActor(const UActorModifierCoreStack * InStack) const
```

AST · строки 961–971

```
963 Перебор — for (const TPair<TWeakObjectPtr<const AActor>, TWeakObjectPtr<UActorModifierCoreStack>>& ModifierStackPair : ModifierStacks)
965   Если (ModifierStackPair.Value.Get() == InStack)
967     Возвращает ModifierStackPair.Key.Get()
970 Возвращает nullptr
```

<a id="sym-828150"></a>

## UActorModifierCoreSubsystem::ForEachModifierMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 973 · function

```
bool UActorModifierCoreSubsystem::ForEachModifierMetadata(TFunctionRef<bool (const FActorModifierCoreMetadata &)> InProcessFunction) const
```

AST · строки 973–983

```
975 Перебор — for (const TPair<FName, TSharedRef<FActorModifierCoreMetadata>>& ModifierMetadataPair : ModifiersMetadata)
977   Если (!InProcessFunction(*ModifierMetadataPair.Value))
979     Возвращает false
982 Возвращает true
```

<a id="sym-828151"></a>

## UActorModifierCoreSubsystem::ProcessModifierMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 985 · function

```
bool UActorModifierCoreSubsystem::ProcessModifierMetadata(const FName & InName,TFunctionRef<bool (const FActorModifierCoreMetadata &)> InProcessFunction) const
```

AST · строки 985–992

```
987 Если (TSharedRef<FActorModifierCoreMetadata> const* ModifierMetadata = ModifiersMetadata.Find(InName))
989   Возвращает InProcessFunction(**ModifierMetadata)
991 Возвращает false
```

<a id="sym-828152"></a>

## UActorModifierCoreSubsystem::GetModifierSharedObject

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 994 · function

```
UActorModifierCoreSharedObject * UActorModifierCoreSubsystem::GetModifierSharedObject(ULevel * InLevel,TSubclassOf<UActorModifierCoreSharedObject> InClass,bool bInCreateIfNone) const
```

AST · строки 994–1014

```
996 Если (!InClass.Get())
998   Возвращает nullptr
1001 Если (AActorModifierCoreSharedActor* SharedActor = GetModifierSharedProvider(InLevel, bInCreateIfNone))
1003   Если (bInCreateIfNone)
1005     Возвращает SharedActor->FindOrAddShared(InClass)
1007   Иначе
1009     Возвращает SharedActor->FindShared(InClass)
1013 Возвращает nullptr
```

<a id="sym-828153"></a>

## UActorModifierCoreSubsystem::EnableModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1016 · function

```
bool UActorModifierCoreSubsystem::EnableModifiers(const TSet<UActorModifierCoreBase * > & InModifiers,bool bInEnabled,bool bInShouldTransact) const
```

AST · строки 1016–1084

```
1018 Если (InModifiers.IsEmpty())
1020   Возвращает false
1023 Ветка препроцессора — #if WITH_EDITOR
1025   Объявляет — FText TransactionText;
1026   Если (bInEnabled)
1028     Записывает в TransactionText значение FText::Format( LOCTEXT("EnableModifiers.Enable", "Enabling {0} modifier(s)"), FText::FromString(FString::FromInt(InModifiers.Num())))
1032   Иначе
1034     Записывает в TransactionText значение FText::Format( LOCTEXT("EnableModifiers.Disable", "Disabling {0} modifier(s)"), FText::FromString(FString::FromInt(InModifiers.Num())))
1038   Объявляет — FScopedTransaction Transaction(TransactionText, bInShouldTransact);
1041 Объявляет — TSet<UActorModifierCoreBase*> ModifiersSet = InModifiers;
1044 Цикл с условием — while (!ModifiersSet.IsEmpty())
1046   Объявляет — TSet<UActorModifierCoreBase*> StackModifiers;
1048   Объявляет — const UActorModifierCoreStack* CurrentStack = nullptr;
1050   Перебор — for (UActorModifierCoreBase* Modifier : ModifiersSet)
1052     Если (!IsValid(Modifier))
1054       Переходит к следующей итерации — continue;
1057     Объявляет — UActorModifierCoreStack* ModifierStack = Modifier->GetModifierStack();
1058     Записывает в ModifierStack значение IsValid(ModifierStack) ? ModifierStack : Modifier->GetRootModifierStack()
1060     Если (!CurrentStack)
1062       Записывает в CurrentStack значение ModifierStack
1065     Если (ModifierStack == CurrentStack)
1067       Вызывает StackModifiers.Add(Modifier)
1073   Объявляет — FActorModifierCoreScopedLock Lock(StackModifiers);
1074   Перебор — for (UActorModifierCoreBase* Modifier : StackModifiers)
1076     Вызывает Modifier->SetModifierEnabled(bInEnabled)
1080   Записывает в ModifiersSet значение ModifiersSet.Difference(StackModifiers)
1083 Возвращает true
```

<a id="sym-828154"></a>

## UActorModifierCoreSubsystem::RemoveModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1086 · function

```
bool UActorModifierCoreSubsystem::RemoveModifiers(const TSet<UActorModifierCoreBase * > & InModifiers,FActorModifierCoreStackRemoveOp & InRemoveOp) const
```

AST · строки 1086–1181

```
1088 Если (InModifiers.IsEmpty())
1090   Возвращает false
1093 Ветка препроцессора — #if WITH_EDITOR
1095   Объявляет — FText TransactionText;
1096   Объявляет — const UActorModifierCoreBase* SingleModifier = InModifiers.Array()[0];
1097   Если (InModifiers.Num() == 1 && IsValid(SingleModifier))
1099     Записывает в TransactionText значение FText::Format( LOCTEXT("RemoveSingleModifiers", "Removing {0} modifier"), FText::FromName(SingleModifier->GetModifierName()))
1103   Иначе
1105     Записывает в TransactionText значение FText::Format( LOCTEXT("RemoveMultipleModifiers", "Removing {0} modifier(s)"), FText::FromString(FString::FromInt(InModifiers.Num())))
1109   Объявляет — FScopedTransaction Transaction(TransactionText, InRemoveOp.bShouldTransact);
1112 Объявляет — TSet<UActorModifierCoreBase*> ModifiersSet = InModifiers;
1115 Цикл с условием — while (!ModifiersSet.IsEmpty())
1117   Объявляет — TSet<UActorModifierCoreBase*> StackModifiers;
1119   Объявляет — UActorModifierCoreStack* CurrentStack = nullptr;
1121   Перебор — for (UActorModifierCoreBase* Modifier : ModifiersSet)
1123     Если (!IsValid(Modifier))
1125       Переходит к следующей итерации — continue;
1128     Объявляет — UActorModifierCoreStack* ModifierStack = Modifier->GetModifierStack();
1129     Записывает в ModifierStack значение IsValid(ModifierStack) ? ModifierStack : Modifier->GetRootModifierStack()
1131     Если (!CurrentStack)
1133       Записывает в CurrentStack значение ModifierStack
1136     Если (ModifierStack == CurrentStack)
1138       Вызывает StackModifiers.Add(Modifier)
1143   Объявляет — bool bSuccess = true;
1144   Вызывает StackModifiers.Sort([CurrentStack](UActorModifierCoreBase& A, UActorModifierCoreBase& B) { bool bSortResult = true; CurrentStack->ProcessFunction([&A, &B, &bSortResult](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == &A || InModifier == &B) { bSortResult = InModifier == &A ? false : true; return false; } return true; }); return bSortResult; })
1159   Вызывает CurrentStack->ProcessLockFunction([this, &StackModifiers, CurrentStack, &bSuccess, &InRemoveOp]() { for (UActorModifierCoreBase* RemoveModifier : StackModifiers) { InRemoveOp.RemoveModifier = RemoveModifier; if (!CurrentStack->RemoveModifier(InRemoveOp)) { bSuccess = false; break; } } })
1172   Если (!bSuccess)
1174     Возвращает false
1177   Записывает в ModifiersSet значение ModifiersSet.Difference(StackModifiers)
1180 Возвращает true
```

<a id="sym-828155"></a>

## UActorModifierCoreSubsystem::RemoveModifiers::__anon9c4a4cdf0c02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1145 · function

```
UActorModifierCoreSubsystem::RemoveModifiers::__anon9c4a4cdf0c02(UActorModifierCoreBase& A, UActorModifierCoreBase& B)
```

Лямбда AST · строки 1145–1157

```
1144 Захват лямбды — [CurrentStack]
1146 Объявляет — bool bSortResult = true;
1147 Вызывает CurrentStack->ProcessFunction([&A, &B, &bSortResult](const UActorModifierCoreBase* InModifier)->bool { if (InModifier == &A || InModifier == &B) { bSortResult = InModifier == &A ? false : true; return false; } return true; })
1156 Возвращает bSortResult
```

<a id="sym-828156"></a>

## UActorModifierCoreSubsystem::RemoveModifiers::__anon9c4a4cdf0c02::__anon9c4a4cdf0d02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1148 · function

```
bool UActorModifierCoreSubsystem::RemoveModifiers::__anon9c4a4cdf0c02::__anon9c4a4cdf0d02(const UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 1148–1155

```
1147 Захват лямбды — [&A, &B, &bSortResult]
1149 Если (InModifier == &A || InModifier == &B)
1151   Записывает в bSortResult значение InModifier == &A ? false : true
1152   Возвращает false
1154 Возвращает true
```

<a id="sym-828157"></a>

## UActorModifierCoreSubsystem::RemoveModifiers::__anon9c4a4cdf0e02

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1160 · function

```
UActorModifierCoreSubsystem::RemoveModifiers::__anon9c4a4cdf0e02()
```

Лямбда AST · строки 1160–1170

```
1159 Захват лямбды — [this, &StackModifiers, CurrentStack, &bSuccess, &InRemoveOp]
1161 Перебор — for (UActorModifierCoreBase* RemoveModifier : StackModifiers)
1163   Записывает в InRemoveOp.RemoveModifier значение RemoveModifier
1164   Если (!CurrentStack->RemoveModifier(InRemoveOp))
1166     Записывает в bSuccess значение false
1167     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-828158"></a>

## UActorModifierCoreSubsystem::RemoveModifierStacks

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1183 · function

```
bool UActorModifierCoreSubsystem::RemoveModifierStacks(const TSet<UActorModifierCoreStack * > & InStacks,bool bInShouldTransact) const
```

AST · строки 1183–1228

```
1185 Если (InStacks.IsEmpty())
1187   Возвращает false
1190 Ветка препроцессора — #if WITH_EDITOR
1191   Объявляет — const FText TransactionText = LOCTEXT("RemoveModifierComponent", "Removing {0} modifier component(s)");
1192   Объявляет — const FText StackCount = FText::FromString(FString::FromInt(InStacks.Num()));
1194   Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, StackCount), bInShouldTransact);
1197 Перебор — for (UActorModifierCoreStack* ActorStack : InStacks)
1199   Если (!IsValid(ActorStack))
1201     Переходит к следующей итерации — continue;
1204   Объявляет — UActorModifierCoreComponent* Component = ActorStack->GetTypedOuter<UActorModifierCoreComponent>();
1206   Если (!IsValid(Component))
1208     Переходит к следующей итерации — continue;
1211   Объявляет — AActor* Actor = Component->GetOwner();
1213   Если (!IsValid(Actor))
1215     Переходит к следующей итерации — continue;
1218   Ветка препроцессора — #if WITH_EDITOR
1219     Вызывает Actor->Modify()
1220     Вызывает Component->Modify()
1221     Вызывает ActorStack->Modify()
1224   Вызывает Component->DestroyComponent(/** PromoteChildren */false)
1227 Возвращает true
```

<a id="sym-828159"></a>

## UActorModifierCoreSubsystem::RemoveActorsModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1230 · function

```
bool UActorModifierCoreSubsystem::RemoveActorsModifiers(const TSet<AActor * > & InActors,bool bInShouldTransact) const
```

AST · строки 1230–1271

```
1232 Если (InActors.IsEmpty())
1234   Возвращает false
1238 Объявляет — TArray<UActorModifierCoreStack*> ActorStacks;
1239 Перебор — for (const AActor* Actor : InActors)
1241   Если (!IsValid(Actor))
1243     Переходит к следующей итерации — continue;
1246   Если (UActorModifierCoreStack* ActorStack = GetActorModifierStack(Actor))
1248     Вызывает ActorStacks.Add(ActorStack)
1252 Ветка препроцессора — #if WITH_EDITOR
1254   Объявляет — const FText TransactionText = FText::Format( LOCTEXT("RemoveModifier", "Remove all modifiers from {0} actor(s)"), FText::FromString(FString::FromInt(InActors.Num())));
1257   Объявляет — FScopedTransaction Transaction(TransactionText, bInShouldTransact);
1261 Объявляет — bool bSuccess = true;
1262 Перебор — for (UActorModifierCoreStack* ActorStack : ActorStacks)
1264   Если (!ActorStack->RemoveAllModifiers())
1266     Записывает в bSuccess значение false
1270 Возвращает bSuccess
```

<a id="sym-828160"></a>

## UActorModifierCoreSubsystem::AddActorsModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1273 · function

```
TArray<UActorModifierCoreBase * > UActorModifierCoreSubsystem::AddActorsModifiers(const TSet<AActor * > & InActors,FActorModifierCoreStackInsertOp & InAddOp) const
```

AST · строки 1273–1325

```
1275 Объявляет — TArray<UActorModifierCoreBase*> NewModifiers;
1277 Если (!IsRegisteredModifierClass(InAddOp.NewModifierName))
1279   Возвращает NewModifiers
1283 Объявляет — TArray<UActorModifierCoreStack*> ActorStacks;
1284 Перебор — for (AActor* Actor : InActors)
1286   Если (!IsValid(Actor))
1288     Переходит к следующей итерации — continue;
1291   Объявляет — UActorModifierCoreStack* ActorStack = GetActorModifierStack(Actor);
1293   Если (!ActorStack)
1295     Записывает в ActorStack значение AddActorModifierStack(Actor)
1298   Если (IsValid(ActorStack))
1300     Вызывает ActorStacks.Add(ActorStack)
1304 Ветка препроцессора — #if WITH_EDITOR
1306   Объявляет — const FText TransactionText = FText::Format( LOCTEXT("AddModifier", "Add {0} modifier on {1} actor(s)"), FText::FromName(InAddOp.NewModifierName), FText::FromString(FString::FromInt(InActors.Num())));
1310   Объявляет — FScopedTransaction Transaction(TransactionText, InAddOp.bShouldTransact);
1314 Записывает в InAddOp.InsertPositionContext значение nullptr
1315 Записывает в InAddOp.InsertPosition значение EActorModifierCoreStackPosition::Before
1317 Вызывает OnInsertModifier(InAddOp)
1319 Перебор — for (UActorModifierCoreStack* ActorStack : ActorStacks)
1321   Вызывает NewModifiers.Add(ActorStack->InsertModifier(InAddOp))
1324 Возвращает NewModifiers
```

<a id="sym-828161"></a>

## UActorModifierCoreSubsystem::InsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1327 · function

```
UActorModifierCoreBase * UActorModifierCoreSubsystem::InsertModifier(UActorModifierCoreStack * InStack,FActorModifierCoreStackInsertOp & InInsertOp) const
```

AST · строки 1327–1385

```
1329 Объявляет — UActorModifierCoreBase* NewModifier = nullptr;
1331 Если (!IsRegisteredModifierClass(InInsertOp.NewModifierName))
1333   Возвращает NewModifier
1336 Если (!IsValid(InStack))
1338   Возвращает NewModifier
1341 Ветка препроцессора — #if WITH_EDITOR
1343   Объявляет — FText TransactionText;
1344   Если (InInsertOp.InsertPosition == EActorModifierCoreStackPosition::Before)
1346     Если (IsValid(InInsertOp.InsertPositionContext))
1348       Записывает в TransactionText значение FText::Format( LOCTEXT("InsertModifierBefore", "Insert {0} modifier before {1}"), FText::FromName(InInsertOp.NewModifierName), FText::FromName(InInsertOp.InsertPositionContext->GetModifierName()))
1353     Иначе
1355       Записывает в TransactionText значение FText::Format( LOCTEXT("InsertModifierAtEnd", "Insert {0} modifier at the end of stack"), FText::FromName(InInsertOp.NewModifierName))
1360   Иначе
1360     Если (InInsertOp.InsertPosition == EActorModifierCoreStackPosition::After)
1362       Если (IsValid(InInsertOp.InsertPositionContext))
1364         Записывает в TransactionText значение FText::Format( LOCTEXT("InsertModifierAfter", "Insert {0} modifier after {1}"), FText::FromName(InInsertOp.NewModifierName), FText::FromName(InInsertOp.InsertPositionContext->GetModifierName()))
1369       Иначе
1371         Записывает в TransactionText значение FText::Format( LOCTEXT("InsertModifierAtStart", "Insert {0} modifier at the start of stack"), FText::FromName(InInsertOp.NewModifierName))
1376   Объявляет — FScopedTransaction Transaction(TransactionText, InInsertOp.bShouldTransact);
1379 Вызывает OnInsertModifier(InInsertOp)
1382 Записывает в NewModifier значение InStack->InsertModifier(InInsertOp)
1384 Возвращает NewModifier
```

<a id="sym-828162"></a>

## UActorModifierCoreSubsystem::MoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1387 · function

```
bool UActorModifierCoreSubsystem::MoveModifier(UActorModifierCoreStack * InStack,FActorModifierCoreStackMoveOp & InMoveOp) const
```

AST · строки 1387–1443

```
1389 Если (!IsValid(InMoveOp.MoveModifier))
1391   Возвращает false
1394 Объявляет — UActorModifierCoreStack* ModifierStack = InMoveOp.MoveModifier->GetModifierStack();
1396 Если (!IsValid(ModifierStack) || ModifierStack != InStack)
1398   Возвращает false
1401 Объявляет — const FName& MoveModifierName = InMoveOp.MoveModifier->GetModifierName();
1403 Ветка препроцессора — #if WITH_EDITOR
1405   Объявляет — FText TransactionText;
1406   Если (InMoveOp.MovePosition == EActorModifierCoreStackPosition::Before)
1408     Если (IsValid(InMoveOp.MovePositionContext))
1410       Записывает в TransactionText значение FText::Format( LOCTEXT("MoveModifierBefore", "Move {0} modifier before {1}"), FText::FromName(MoveModifierName), FText::FromName(InMoveOp.MovePositionContext->GetModifierName()))
1415     Иначе
1417       Записывает в TransactionText значение FText::Format( LOCTEXT("MoveModifierToEnd", "Move {0} modifier at the end of stack"), FText::FromName(MoveModifierName))
1422   Иначе
1422     Если (InMoveOp.MovePosition == EActorModifierCoreStackPosition::After)
1424       Если (IsValid(InMoveOp.MovePositionContext))
1426         Записывает в TransactionText значение FText::Format( LOCTEXT("MoveModifierAfter", "Move {0} modifier after {1}"), FText::FromName(MoveModifierName), FText::FromName(InMoveOp.MovePositionContext->GetModifierName()))
1431       Иначе
1433         Записывает в TransactionText значение FText::Format( LOCTEXT("MoveModifierToStart", "Move {0} modifier at the start of stack"), FText::FromName(MoveModifierName))
1438   Объявляет — FScopedTransaction Transaction(TransactionText, InMoveOp.bShouldTransact);
1442 Возвращает ModifierStack->MoveModifier(InMoveOp)
```

<a id="sym-828163"></a>

## UActorModifierCoreSubsystem::GetModifierSharedProvider

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1445 · function

```
AActorModifierCoreSharedActor * UActorModifierCoreSubsystem::GetModifierSharedProvider(ULevel * InLevel,bool bInSpawnIfNotFound) const
```

AST · строки 1445–1492

```
1447 Если (!InLevel)
1449   Возвращает nullptr
1452 Объявляет — UWorld* World = InLevel->GetWorld();
1454 Если (!World)
1456   Возвращает nullptr
1460 Объявляет — const TWeakObjectPtr<AActorModifierCoreSharedActor>* SharedProvider = ModifierSharedProviders.Find(InLevel);
1461 Если (SharedProvider && SharedProvider->IsValid())
1463   Возвращает SharedProvider->Get()
1467 Перебор — for(AActorModifierCoreSharedActor* Actor : TActorRange<AActorModifierCoreSharedActor>(World))
1469   Если (Actor->GetLevel() == InLevel)
1471     Вызывает RegisterModifierSharedProvider(Actor)
1472     Возвращает Actor
1476 Если (!bInSpawnIfNotFound)
1478   Возвращает nullptr
1482 Объявляет — FActorSpawnParameters SpawnParameters;
1483 Записывает в SpawnParameters.OverrideLevel значение InLevel
1484 Ветка препроцессора — #if WITH_EDITOR
1485   Записывает в SpawnParameters.bHideFromSceneOutliner значение true
1488 Объявляет — AActorModifierCoreSharedActor* const NewSharedActor = World->SpawnActor<AActorModifierCoreSharedActor>(SpawnParameters);
1489 Вызывает RegisterModifierSharedProvider(NewSharedActor)
1491 Возвращает NewSharedActor
```

<a id="sym-828164"></a>

## UActorModifierCoreSubsystem::RegisterModifierSharedProvider

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1494 · function

```
bool UActorModifierCoreSubsystem::RegisterModifierSharedProvider(AActorModifierCoreSharedActor * InSharedActor) const
```

AST · строки 1494–1518

```
1496 Если (!InSharedActor)
1498   Возвращает false
1501 Объявляет — ULevel* Level = InSharedActor->GetLevel();
1502 Если (!Level)
1504   Возвращает false
1507 Если (ModifierSharedProviders.Contains(Level))
1509   Возвращает false
1512 Объявляет — UActorModifierCoreSubsystem* MutableThis = const_cast<UActorModifierCoreSubsystem*>(this);
1513 Вызывает MutableThis->ModifierSharedProviders.Add(Level, InSharedActor)
1515 Вызывает UE_LOGF(LogActorModifierCoreSubsystem, Verbose, "Modifier shared provider registered for world %ls and level %ls", *Level->GetWorld()->GetDebugDisplayName(), *Level->GetName())
1517 Возвращает true
```

<a id="sym-828165"></a>

## UActorModifierCoreSubsystem::UnregisterModifierSharedProvider

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1520 · function

```
bool UActorModifierCoreSubsystem::UnregisterModifierSharedProvider(const AActor * InSharedActor) const
```

AST · строки 1520–1548

```
1522 Если (!InSharedActor)
1524   Возвращает false
1527 Объявляет — const ULevel* Level = InSharedActor->GetLevel();
1528 Если (!Level)
1530   Возвращает false
1533 Объявляет — const TWeakObjectPtr<AActorModifierCoreSharedActor>* SharedActor = ModifierSharedProviders.Find(Level);
1534 Если (!SharedActor)
1536   Возвращает false
1539 Если (SharedActor->Get() != InSharedActor)
1541   Возвращает false
1544 Вызывает UE_LOGF(LogActorModifierCoreSubsystem, Verbose, "Modifier shared provider unregistered for world %ls and level %ls", *Level->GetWorld()->GetDebugDisplayName(), *Level->GetName())
1546 Объявляет — UActorModifierCoreSubsystem* MutableThis = const_cast<UActorModifierCoreSubsystem*>(this);
1547 Возвращает MutableThis->ModifierSharedProviders.Remove(Level) > 0
```

<a id="sym-828166"></a>

## UActorModifierCoreSubsystem::ScanForModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1550 · function

```
void UActorModifierCoreSubsystem::ScanForModifiers()
```

AST · строки 1550–1556

```
1552 Перебор — for (const UClass* const Class : TObjectRange<UClass>())
1554   Вызывает RegisterModifierClass(Class)
```

<a id="sym-828167"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryFilesLoaded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1558 · function

```
void UActorModifierCoreSubsystem::OnAssetRegistryFilesLoaded()
```

AST · строки 1558–1572

```
1560 Записывает в bFilesLoaded значение true
1562 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1564 Объявляет — TArray<FAssetData> Assets;
1565 Объявляет — const FTopLevelAssetPath BlueprintPath(BlueprintClass);
1566 Вызывает AssetRegistryModule.Get().GetAssetsByClass(BlueprintPath, Assets, /** Subclass */true)
1568 Перебор — for (const FAssetData& Asset : Assets)
1570   Вызывает RegisterModifierAsset(Asset)
```

<a id="sym-828168"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryAssetAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1574 · function

```
void UActorModifierCoreSubsystem::OnAssetRegistryAssetAdded(const FAssetData & InAssetData)
```

AST · строки 1574–1580

```
1576 Если (bFilesLoaded)
1578   Вызывает RegisterModifierAsset(InAssetData)
```

<a id="sym-828169"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryAssetUpdated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1582 · function

```
void UActorModifierCoreSubsystem::OnAssetRegistryAssetUpdated(const FAssetData & InAssetData)
```

Передаёт управление RegisterModifierAsset с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 1582–1585

```
1584 Вызывает RegisterModifierAsset(InAssetData)
```

<a id="sym-828170"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryAssetRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1587 · function

```
void UActorModifierCoreSubsystem::OnAssetRegistryAssetRemoved(const FAssetData & InAssetData)
```

Передаёт управление UnregisterModifierAsset с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 1587–1590

```
1589 Вызывает UnregisterModifierAsset(InAssetData)
```

<a id="sym-828171"></a>

## UActorModifierCoreSubsystem::OnBlueprintObjectsReplaced

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1592 · function

```
void UActorModifierCoreSubsystem::OnBlueprintObjectsReplaced(const TMap<UObject *,UObject * > & InReplacements)
```

AST · строки 1592–1615

```
1594 Перебор — for (const TPair<UObject*, UObject*>& Replacement : InReplacements)
1597   Если (!Replacement.Key || !Replacement.Value || Replacement.Key->IsTemplate() || Replacement.Value->IsTemplate())
1599     Переходит к следующей итерации — continue;
1602   Объявляет — UActorModifierCoreBlueprintBase* ReplacedModifier = Cast<UActorModifierCoreBlueprintBase>(Replacement.Key);
1603   Объявляет — UActorModifierCoreBlueprintBase* ReplacementModifier = Cast<UActorModifierCoreBlueprintBase>(Replacement.Value);
1605   Если (ReplacedModifier && ReplacementModifier)
1607     Вызывает UnregisterModifierClass(ReplacedModifier->GetClass())
1608     Вызывает UnregisterModifierClass(ReplacementModifier->GetClass())
1610     Вызывает RegisterModifierClass(ReplacementModifier->GetClass())
1612     Вызывает OnModifierReplacedDelegate.Broadcast(ReplacedModifier, ReplacementModifier)
```

<a id="sym-828172"></a>

## UActorModifierCoreSubsystem::RegisterModifierAsset

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1617 · function

```
void UActorModifierCoreSubsystem::RegisterModifierAsset(const FAssetData & InAssetData)
```

AST · строки 1617–1642

```
1619 Если (InAssetData.AssetClassPath.ToString().Equals(BlueprintClass))
1621   Объявляет — FString GeneratedClassPath;
1622   Если (InAssetData.GetTagValue(TEXT("GeneratedClass"), GeneratedClassPath))
1624     Если (const UClass* GeneratedClass = LoadObject<UClass>(nullptr, *GeneratedClassPath))
1626       Вызывает UnregisterModifierClass(GeneratedClass)
1628       Если (RegisterModifierClass(GeneratedClass))
1630         Ветка препроцессора — #if WITH_EDITOR
1631           Если (FEngineAnalytics::IsAvailable())
1633             Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1634             Вызывает Attributes.Emplace(TEXT("Class"), GeneratedClassPath)
1635             Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.ActorModifiers.RegisterBlueprintModifier"), Attributes)
```

<a id="sym-828173"></a>

## UActorModifierCoreSubsystem::UnregisterModifierAsset

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Private/Subsystems/ActorModifierCoreSubsystem.cpp, строка 1644 · function

```
void UActorModifierCoreSubsystem::UnregisterModifierAsset(const FAssetData & InAssetData)
```

AST · строки 1644–1657

```
1646 Если (InAssetData.AssetClassPath.ToString().Equals(BlueprintClass))
1648   Объявляет — FString GeneratedClassPath;
1649   Если (InAssetData.GetTagValue(TEXT("GeneratedClass"), GeneratedClassPath))
1651     Если (const UClass* GeneratedClass = LoadObject<UClass>(nullptr, *GeneratedClassPath))
1653       Вызывает UnregisterModifierClass(GeneratedClass)
```

<a id="sym-828174"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/ActorModifierCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogActorModifierCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-828175"></a>

## UActorModifierCoreBase::GetModifierMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 43 · prototype

```
const FActorModifierCoreMetadata & UActorModifierCoreBase::GetModifierMetadata() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827843)

Комментарий исходника

```
Returns modifier metadata
```

<a id="sym-828176"></a>

## UActorModifierCoreBase::GetModifierName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 46 · prototype

```
FName UActorModifierCoreBase::GetModifierName() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827844)

Комментарий исходника

```
Returns this modifier unique name
```

<a id="sym-828177"></a>

## UActorModifierCoreBase::GetModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 49 · prototype

```
FName UActorModifierCoreBase::GetModifierCategory() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827845)

Комментарий исходника

```
Returns this modifier category
```

<a id="sym-828178"></a>

## UActorModifierCoreBase::GetProfiler

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 52 · function

```
TSharedPtr<FActorModifierCoreProfiler> UActorModifierCoreBase::GetProfiler() const
```

AST · строки 52–55

```
54 Возвращает Profiler
```

<a id="sym-828179"></a>

## UActorModifierCoreBase::GetModifierLastStatus

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 58 · function

```
const FActorModifierCoreStatus & UActorModifierCoreBase::GetModifierLastStatus() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Status
```

<a id="sym-828180"></a>

## UActorModifierCoreBase::IsModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 64 · prototype

```
bool UActorModifierCoreBase::IsModifierStack() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827846)

Комментарий исходника

```
Whether this modifier is a stack to avoid casting
```

<a id="sym-828181"></a>

## UActorModifierCoreBase::GetModifiedActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 67 · prototype

```
AActor * UActorModifierCoreBase::GetModifiedActor() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827847)

Комментарий исходника

```
Returns the modified actor for this modifier
```

<a id="sym-828182"></a>

## UActorModifierCoreBase::GetModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 70 · prototype

```
UActorModifierCoreStack * UActorModifierCoreBase::GetModifierStack() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827848)

Комментарий исходника

```
Returns the stack this modifier is in
```

<a id="sym-828183"></a>

## UActorModifierCoreBase::GetRootModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 73 · prototype

```
UActorModifierCoreStack * UActorModifierCoreBase::GetRootModifierStack() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827849)

Комментарий исходника

```
Returns the top root stack this modifier is in
```

<a id="sym-828184"></a>

## UActorModifierCoreBase::GetModifierComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 76 · prototype

```
UActorModifierCoreComponent * UActorModifierCoreBase::GetModifierComponent() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827850)

Комментарий исходника

```
Returns the modifier this stack is in
```

<a id="sym-828185"></a>

## UActorModifierCoreBase::GetPreviousModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 79 · prototype

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetPreviousModifier() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827851)

Комментарий исходника

```
Returns the previous modifier found before this one, will recurse upwards, could return a stack
```

<a id="sym-828186"></a>

## UActorModifierCoreBase::GetNextModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 82 · prototype

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetNextModifier() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827853)

Комментарий исходника

```
Returns the next modifier found after this one, will recurse upwards, could return a stack
```

<a id="sym-828187"></a>

## UActorModifierCoreBase::GetPreviousNameModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 85 · prototype

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetPreviousNameModifier(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827855)

Комментарий исходника

```
Returns the first modifier before this one that matches the name, will recurse upwards, could return a stack
```

<a id="sym-828188"></a>

## UActorModifierCoreBase::GetNextNameModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 88 · prototype

```
const UActorModifierCoreBase * UActorModifierCoreBase::GetNextNameModifier(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827857)

Комментарий исходника

```
Returns the first modifier after this one that matches the name, will recurse upwards, could return a stack
```

<a id="sym-828189"></a>

## UActorModifierCoreBase::CanMarkModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 91 · prototype

```
bool UActorModifierCoreBase::CanMarkModifierDirty() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827859)

Комментарий исходника

```
Returns whether a modifier can be marked dirty
```

<a id="sym-828190"></a>

## UActorModifierCoreBase::MarkModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 97 · prototype

```
bool UActorModifierCoreBase::MarkModifierDirty(bool bExecute=true)
```

[Разбор связанной реализации](symbols-0828.md#sym-827860)

Комментарий исходника

```
Set this modifier as dirty to be able to execute only dirty modifiers 
returns true if the modifier could be marked dirty
```

<a id="sym-828191"></a>

## UActorModifierCoreBase::IsModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 100 · function

```
bool UActorModifierCoreBase::IsModifierDirty() const
```

AST · строки 100–103

```
102 Возвращает bModifierDirty
```

<a id="sym-828192"></a>

## UActorModifierCoreBase::IsModifierIdle

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 106 · function

```
bool UActorModifierCoreBase::IsModifierIdle() const
```

AST · строки 106–109

```
108 Возвращает bModifierIdle
```

<a id="sym-828193"></a>

## UActorModifierCoreBase::IsModifierExecutionLocked

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 112 · function

```
bool UActorModifierCoreBase::IsModifierExecutionLocked() const
```

AST · строки 112–115

```
114 Возвращает bModifierExecutionLocked
```

<a id="sym-828194"></a>

## UActorModifierCoreBase::IsModifierApplied

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 118 · function

```
bool UActorModifierCoreBase::IsModifierApplied() const
```

AST · строки 118–121

```
120 Возвращает bModifierApplied
```

<a id="sym-828195"></a>

## UActorModifierCoreBase::IsModifierInitialized

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 124 · function

```
bool UActorModifierCoreBase::IsModifierInitialized() const
```

AST · строки 124–127

```
126 Возвращает bModifierInitialized
```

<a id="sym-828196"></a>

## UActorModifierCoreBase::IsModifierEmpty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 130 · function

```
bool UActorModifierCoreBase::IsModifierEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-828197"></a>

## UActorModifierCoreBase::SetModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 136 · prototype

```
void UActorModifierCoreBase::SetModifierEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0828.md#sym-827866)

<a id="sym-828198"></a>

## UActorModifierCoreBase::IsModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 138 · prototype

```
bool UActorModifierCoreBase::IsModifierEnabled() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827861)

<a id="sym-828199"></a>

## UActorModifierCoreBase::ProcessLockFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 141 · prototype

```
void UActorModifierCoreBase::ProcessLockFunction(TFunctionRef<void ()> InFunction)
```

[Разбор связанной реализации](symbols-0828.md#sym-827862)

Комментарий исходника

```
Locks this modifier execution and process a function before unlocking it
```

<a id="sym-828200"></a>

## UActorModifierCoreBase::IsModifierProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 144 · prototype

```
bool UActorModifierCoreBase::IsModifierProfiling() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827867)

Комментарий исходника

```
Is this modifier in profiling mode
```

<a id="sym-828201"></a>

## UActorModifierCoreBase::ForEachComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 148 · function

```
bool UActorModifierCoreBase::ForEachComponent(TFunctionRef<bool (InComponentClass *)> InFunction,EActorModifierCoreComponentType InComponentType=EActorModifierCoreComponentType::Owned,EActorModifierCoreLookup InActorLookup=EActorModifierCoreLookup::Self,TOptional<const AActor * > InOptionalActor=TOptional<const AActor * > ()) const
```

AST · строки 148–190

```
150 Если (!InOptionalActor.IsSet())
152   Записывает в InOptionalActor значение ModifiedActor.Get()
155 Если (!InOptionalActor.GetValue())
157   Возвращает false
160 Возвращает ForEachActor<AActor>([InComponentType, &InFunction](const AActor* InActor)->bool { if (EnumHasAnyFlags(InComponentType, EActorModifierCoreComponentType::Owned)) { for (UActorComponent* ActorComponent : InActor->GetComponents()) { if (ActorComponent && ActorComponent->IsA<InComponentClass>()) { if (!InFunction(Cast<InComponentClass>(ActorComponent))) { return false; } } } } if (EnumHasAnyFlags(InComponentType, EActorModifierCoreComponentType::Instanced)) { for (UActorComponent* ActorComponent : InActor->GetInstanceComponents()) { if (ActorComponent && ActorComponent->IsA<InComponentClass>()) { if (!InFunction(Cast<InComponentClass>(ActorComponent))) { return false; } } } } return true; }, InActorLookup, InOptionalActor)
```

<a id="sym-828202"></a>

## UActorModifierCoreBase::ForEachComponent::__anon8f288a340102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 161 · function

```
bool UActorModifierCoreBase::ForEachComponent::__anon8f288a340102(const AActor* InActor)
```

Лямбда AST · строки 161–189

```
160 Захват лямбды — [InComponentType, &InFunction]
162 Если (EnumHasAnyFlags(InComponentType, EActorModifierCoreComponentType::Owned))
164   Перебор — for (UActorComponent* ActorComponent : InActor->GetComponents())
166     Если (ActorComponent && ActorComponent->IsA<InComponentClass>())
168       Если (!InFunction(Cast<InComponentClass>(ActorComponent)))
170         Возвращает false
175 Если (EnumHasAnyFlags(InComponentType, EActorModifierCoreComponentType::Instanced))
177   Перебор — for (UActorComponent* ActorComponent : InActor->GetInstanceComponents())
179     Если (ActorComponent && ActorComponent->IsA<InComponentClass>())
181       Если (!InFunction(Cast<InComponentClass>(ActorComponent)))
183         Возвращает false
188 Возвращает true
```

<a id="sym-828203"></a>

## UActorModifierCoreBase::ForEachActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 194 · function

```
bool UActorModifierCoreBase::ForEachActor(TFunctionRef<bool (InActorClass *)> InFunction,EActorModifierCoreLookup InActorLookup=EActorModifierCoreLookup::DirectChildren,TOptional<const AActor * > InOptionalActor=TOptional<const AActor * > ()) const
```

AST · строки 194–229

```
196 Если (!InOptionalActor.IsSet())
198   Записывает в InOptionalActor значение ModifiedActor.Get()
201 Если (!InOptionalActor.GetValue())
203   Возвращает false
206 Объявляет — TArray<AActor*> CheckActors;
207 Если (EnumHasAnyFlags(InActorLookup, EActorModifierCoreLookup::Self))
209   Вызывает CheckActors.Add(const_cast<AActor*>(InOptionalActor.GetValue()))
211 Если (EnumHasAnyFlags(InActorLookup, EActorModifierCoreLookup::DirectChildren))
213   Объявляет — const bool bIncludeNested = EnumHasAnyFlags(InActorLookup, EActorModifierCoreLookup::AllChildren);
214   Вызывает InOptionalActor.GetValue()->GetAttachedActors(CheckActors, false, bIncludeNested)
217 Перебор — for (AActor* Actor : CheckActors)
219   Если (Actor)
221     Если (!InFunction(Actor))
223       Возвращает false
228 Возвращает true
```

<a id="sym-828204"></a>

## UActorModifierCoreBase::UActorModifierCoreBase

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 232 · prototype

```
UActorModifierCoreBase::UActorModifierCoreBase()
```

[Разбор связанной реализации](symbols-0828.md#sym-827870)

<a id="sym-828205"></a>

## UActorModifierCoreBase::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 235 · prototype

```
void UActorModifierCoreBase::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827871)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-828206"></a>

## UActorModifierCoreBase::PostEditImport

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 236 · prototype

```
void UActorModifierCoreBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0828.md#sym-827872)

<a id="sym-828207"></a>

## UActorModifierCoreBase::PostDuplicate

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 237 · prototype

```
void UActorModifierCoreBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0828.md#sym-827873)

<a id="sym-828208"></a>

## UActorModifierCoreBase::PreEditUndo

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 239 · prototype

```
void UActorModifierCoreBase::PreEditUndo()
```

[Разбор связанной реализации](symbols-0828.md#sym-827874)

<a id="sym-828209"></a>

## UActorModifierCoreBase::PostEditUndo

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 240 · prototype

```
void UActorModifierCoreBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0828.md#sym-827875)

<a id="sym-828210"></a>

## UActorModifierCoreBase::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 241 · prototype

```
void UActorModifierCoreBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827876)

<a id="sym-828211"></a>

## UActorModifierCoreBase::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 246 · function

```
void UActorModifierCoreBase::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-828212"></a>

## UActorModifierCoreBase::IsModifierReady

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 249 · function

```
bool UActorModifierCoreBase::IsModifierReady() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–249

```
249 Возвращает true
```

<a id="sym-828213"></a>

## UActorModifierCoreBase::IsModifierDirtyable

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 252 · function

```
bool UActorModifierCoreBase::IsModifierDirtyable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–252

```
252 Возвращает false
```

<a id="sym-828214"></a>

## UActorModifierCoreBase::SavePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 255 · function

```
void UActorModifierCoreBase::SavePreState()
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-828215"></a>

## UActorModifierCoreBase::RestorePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 258 · function

```
void UActorModifierCoreBase::RestorePreState()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-828216"></a>

## UActorModifierCoreBase::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 261 · prototype

```
void UActorModifierCoreBase::Apply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827832)

Комментарий исходника

```
Override in child classes, apply this modifier on the actual actor, call Next or Fail to complete the modifier execution
```

<a id="sym-828217"></a>

## UActorModifierCoreBase::OnModifierAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 264 · function

```
void UActorModifierCoreBase::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-828218"></a>

## UActorModifierCoreBase::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 267 · function

```
void UActorModifierCoreBase::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-828219"></a>

## UActorModifierCoreBase::OnModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 270 · function

```
void UActorModifierCoreBase::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-828220"></a>

## UActorModifierCoreBase::OnModifierDisabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 273 · function

```
void UActorModifierCoreBase::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-828221"></a>

## UActorModifierCoreBase::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 276 · function

```
void UActorModifierCoreBase::OnModifiedActorTransformed()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-828222"></a>

## UActorModifierCoreBase::Next

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 279 · prototype

```
void UActorModifierCoreBase::Next()
```

[Разбор связанной реализации](symbols-0828.md#sym-827833)

Комментарий исходника

```
The modifier was executed properly, skip to the next one
```

<a id="sym-828223"></a>

## UActorModifierCoreBase::Fail

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 282 · prototype

```
void UActorModifierCoreBase::Fail(const FText & InFailReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827837)

Комментарий исходника

```
The modifier failed executing, do not continue and stop here
```

<a id="sym-828224"></a>

## UActorModifierCoreBase::GetShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 286 · function

```
InSharedClass * UActorModifierCoreBase::GetShared(bool bInCreateIfNone=false) const
```

AST · строки 286–290

```
288 Объявляет — UClass* SharedClass = InSharedClass::StaticClass();
289 Возвращает Cast<InSharedClass>(GetShared(SharedClass, bInCreateIfNone))
```

<a id="sym-828225"></a>

## UActorModifierCoreBase::GetShared

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 293 · prototype

```
UActorModifierCoreSharedObject * UActorModifierCoreBase::GetShared(TSubclassOf<UActorModifierCoreSharedObject> InClass,bool bInCreateIfNone=false) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827831)

Комментарий исходника

```
Get shared object of that specific class or create one if none was found
```

<a id="sym-828226"></a>

## UActorModifierCoreBase::AddExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 297 · function

```
InExtensionClass * UActorModifierCoreBase::AddExtension(InArgTypes &&...InArgs)
```

AST · строки 297–315

```
299 Объявляет — const FName ExtensionType = GetGeneratedTypeName<InExtensionClass>();
300 Если (ExtensionType.IsNone())
302   Возвращает nullptr
305 Если (InExtensionClass* Extension = GetExtension<InExtensionClass>())
307   Возвращает Extension
310 Объявляет — TSharedPtr<InExtensionClass> NewExtension = MakeShared<InExtensionClass>(Forward<InArgTypes>(InArgs)...);
312 Вызывает AddExtensionInternal(ExtensionType, NewExtension)
314 Возвращает NewExtension.Get()
```

<a id="sym-828227"></a>

## UActorModifierCoreBase::ProcessExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 319 · function

```
bool UActorModifierCoreBase::ProcessExtension(TFunctionRef<void (InExtensionClass *)> InFunction)
```

AST · строки 319–334

```
321 Объявляет — const FName ExtensionType = GetGeneratedTypeName<InExtensionClass>();
322 Если (ExtensionType.IsNone())
324   Возвращает false
327 Если (InExtensionClass* Extension = GetExtension<InExtensionClass>(ExtensionType))
329   Вызывает InFunction(Extension)
330   Возвращает true
333 Возвращает false
```

<a id="sym-828228"></a>

## UActorModifierCoreBase::GetExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 338 · function

```
InExtensionClass * UActorModifierCoreBase::GetExtension() const
```

AST · строки 338–352

```
340 Объявляет — const FName ExtensionType = GetGeneratedTypeName<InExtensionClass>();
341 Если (ExtensionType.IsNone())
343   Возвращает nullptr
346 Если (FActorModifierCoreExtension* Extension = GetExtension(ExtensionType))
348   Возвращает static_cast<InExtensionClass*>(Extension)
351 Возвращает nullptr
```

<a id="sym-828229"></a>

## UActorModifierCoreBase::GetExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 355 · prototype

```
FActorModifierCoreExtension * UActorModifierCoreBase::GetExtension(const FName & InExtensionType) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827877)

Комментарий исходника

```
Gets an extension of this specific type
```

<a id="sym-828230"></a>

## UActorModifierCoreBase::RemoveExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 358 · prototype

```
bool UActorModifierCoreBase::RemoveExtension(const FName & InExtensionType)
```

[Разбор связанной реализации](symbols-0828.md#sym-827878)

Комментарий исходника

```
Removes an extension of this type from this modifier
```

<a id="sym-828231"></a>

## UActorModifierCoreBase::LogModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 361 · prototype

```
void UActorModifierCoreBase::LogModifier(const FString & InLog,bool bInForce=false,EActorModifierCoreStatus InType=EActorModifierCoreStatus::Success) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827879)

<a id="sym-828232"></a>

## UActorModifierCoreBase::DeferInitializeModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 363 · prototype

```
void UActorModifierCoreBase::DeferInitializeModifier()
```

[Разбор связанной реализации](symbols-0828.md#sym-827869)

<a id="sym-828233"></a>

## UActorModifierCoreBase::OnModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 367 · prototype

```
void UActorModifierCoreBase::OnModifierDirty(UActorModifierCoreBase * DirtyModifier,bool bExecute)
```

[Разбор связанной реализации](symbols-0828.md#sym-827842)

Комментарий исходника

```
Called when modifier becomes dirty
```

<a id="sym-828234"></a>

## UActorModifierCoreBase::ProcessFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 370 · prototype

```
bool UActorModifierCoreBase::ProcessFunction(TFunctionRef<bool (const UActorModifierCoreBase *)> InFunction,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827868)

Комментарий исходника

```
Execute a const function on this modifier, only to read data
```

<a id="sym-828235"></a>

## UActorModifierCoreBase::Unapply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 373 · prototype

```
void UActorModifierCoreBase::Unapply()
```

[Разбор связанной реализации](symbols-0828.md#sym-827841)

Комментарий исходника

```
INTERNAL USE ONLY, called by the stack only to unapply this modifier if it was applied
```

<a id="sym-828236"></a>

## UActorModifierCoreBase::InitializeModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 376 · prototype

```
void UActorModifierCoreBase::InitializeModifier(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827886)

Комментарий исходника

```
INTERNAL USE ONLY, called after load or creation or duplication
```

<a id="sym-828237"></a>

## UActorModifierCoreBase::UninitializeModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 379 · prototype

```
void UActorModifierCoreBase::UninitializeModifier(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827887)

Комментарий исходника

```
INTERNAL USE ONLY, called before being destroyed or removed
```

<a id="sym-828238"></a>

## UActorModifierCoreBase::PostModifierCreation

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 382 · prototype

```
void UActorModifierCoreBase::PostModifierCreation(UActorModifierCoreStack * InStack)
```

[Разбор связанной реализации](symbols-0828.md#sym-827880)

Комментарий исходника

```
INTERNAL USE ONLY, called once after creating a modifier to set inner properties
```

<a id="sym-828239"></a>

## UActorModifierCoreBase::PostModifierCDOCreation

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 385 · prototype

```
void UActorModifierCoreBase::PostModifierCDOCreation()
```

[Разбор связанной реализации](symbols-0828.md#sym-827881)

Комментарий исходника

```
INTERNAL USE ONLY, called once after creating the CDO modifier
```

<a id="sym-828240"></a>

## UActorModifierCoreBase::PostModifierWorldLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 388 · prototype

```
void UActorModifierCoreBase::PostModifierWorldLoad(UWorld * InWorld,ELevelTick InType,float InDelta)
```

[Разбор связанной реализации](symbols-0828.md#sym-827882)

Комментарий исходника

```
INTERNAL USE ONLY, Called when the world and all its actors have loaded to execute initialized modifiers
```

<a id="sym-828241"></a>

## UActorModifierCoreBase::EnableModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 391 · prototype

```
void UActorModifierCoreBase::EnableModifier(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827884)

Комментарий исходника

```
INTERNAL USE ONLY, handles enable virtual calls and other required tasks
```

<a id="sym-828242"></a>

## UActorModifierCoreBase::DisableModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 394 · prototype

```
void UActorModifierCoreBase::DisableModifier(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827885)

Комментарий исходника

```
INTERNAL USE ONLY, handles disable virtual calls and other required tasks
```

<a id="sym-828243"></a>

## UActorModifierCoreBase::LockModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 397 · prototype

```
void UActorModifierCoreBase::LockModifierExecution()
```

[Разбор связанной реализации](symbols-0828.md#sym-827863)

Комментарий исходника

```
INTERNAL USE ONLY, locks the modifier execution to prevent the execution of the stack it is in
```

<a id="sym-828244"></a>

## UActorModifierCoreBase::UnlockModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 400 · prototype

```
void UActorModifierCoreBase::UnlockModifierExecution()
```

[Разбор связанной реализации](symbols-0828.md#sym-827864)

Комментарий исходника

```
INTERNAL USE ONLY, unlocks the modifier and executes it if marked dirty
```

<a id="sym-828245"></a>

## UActorModifierCoreBase::AddExtensionInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 403 · prototype

```
void UActorModifierCoreBase::AddExtensionInternal(const FName & InExtensionType,TSharedPtr<FActorModifierCoreExtension> InExtension)
```

[Разбор связанной реализации](symbols-0828.md#sym-827865)

Комментарий исходника

```
INTERNAL USE ONLY, add and setup a newly created extension for this modifier
```

<a id="sym-828246"></a>

## UActorModifierCoreBase::OnModifierEnabledChanged

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 406 · prototype

```
void UActorModifierCoreBase::OnModifierEnabledChanged(bool bInExecute=true)
```

[Разбор связанной реализации](symbols-0828.md#sym-827888)

Комментарий исходника

```
Called after setting the modifier enabled state
```

<a id="sym-828247"></a>

## UActorModifierCoreBase::BeginModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 409 · prototype

```
void UActorModifierCoreBase::BeginModifierExecution()
```

[Разбор связанной реализации](symbols-0828.md#sym-827889)

Комментарий исходника

```
Called before the execution of this modifier
```

<a id="sym-828248"></a>

## UActorModifierCoreBase::EndModifierExecution

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreBase.h, строка 412 · prototype

```
void UActorModifierCoreBase::EndModifierExecution()
```

[Разбор связанной реализации](symbols-0828.md#sym-827890)

Комментарий исходника

```
Called after the execution of this modifier
```

<a id="sym-828249"></a>

## UActorModifierCoreComponent::CreateAndExposeComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 20 · prototype

```
UActorModifierCoreComponent * UActorModifierCoreComponent::CreateAndExposeComponent(AActor * InParentActor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827892)

Комментарий исходника

```
Create this component for a specific actor and exposes it to the editor and for serialization
```

<a id="sym-828250"></a>

## UActorModifierCoreComponent::UActorModifierCoreComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 22 · prototype

```
UActorModifierCoreComponent::UActorModifierCoreComponent()
```

[Разбор связанной реализации](symbols-0828.md#sym-827891)

<a id="sym-828251"></a>

## UActorModifierCoreComponent::GetModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 25 · function

```
UActorModifierCoreStack * UActorModifierCoreComponent::GetModifierStack() const
```

AST · строки 25–28

```
27 Возвращает ModifierStack
```

<a id="sym-828252"></a>

## UActorModifierCoreComponent::OnComponentCreated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 32 · prototype

```
void UActorModifierCoreComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0828.md#sym-827893)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-828253"></a>

## UActorModifierCoreComponent::OnComponentDestroyed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 33 · prototype

```
void UActorModifierCoreComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0828.md#sym-827894)

<a id="sym-828254"></a>

## UActorModifierCoreComponent::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 37 · prototype

```
void UActorModifierCoreComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827895)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-828255"></a>

## UActorModifierCoreComponent::PostEditUndo

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 39 · prototype

```
void UActorModifierCoreComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0828.md#sym-827896)

<a id="sym-828256"></a>

## UActorModifierCoreComponent::TickComponent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreComponent.h, строка 43 · prototype

```
void UActorModifierCoreComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

[Разбор связанной реализации](symbols-0828.md#sym-827897)

<a id="sym-828257"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 91 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FModifierCompatibilityRule,const AActor *,InTargetActor)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FModifierCompatibilityRule,const AActor *,InTargetActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-828258"></a>

## FActorModifierCoreMetadata::FActorModifierCoreMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 105 · prototype

```
FActorModifierCoreMetadata::FActorModifierCoreMetadata()
```

[Разбор связанной реализации](symbols-0828.md#sym-827898)

<a id="sym-828259"></a>

## FActorModifierCoreMetadata::FActorModifierCoreMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 106 · prototype

```
FActorModifierCoreMetadata::FActorModifierCoreMetadata(const UActorModifierCoreBase * InModifier)
```

[Разбор связанной реализации](symbols-0828.md#sym-827899)

<a id="sym-828260"></a>

## FActorModifierCoreMetadata::SetProfilerClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 110 · function

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetProfilerClass()
```

Границы Ctags · строки 110–120

```
112 Записывает в ProfilerFunction значение [this](UActorModifierCoreBase* InModifier)->TSharedPtr<FActorModifierCoreProfiler> { TSharedPtr<FActorModifierCoreProfiler> Profiler = MakeShared<InProfilerClass>(); SetupProfilerInstanceInternal(Profiler, InModifier, GetGeneratedTypeName<InProfilerClass>()); return Profiler; }
119 Возвращает *this
```

<a id="sym-828261"></a>

## FActorModifierCoreMetadata::SetProfilerClass::__anon9414581b0102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 113 · function

```
TSharedPtr<FActorModifierCoreProfiler> FActorModifierCoreMetadata::SetProfilerClass::__anon9414581b0102(UActorModifierCoreBase* InModifier)
```

Лямбда AST · строки 113–117

```
112 Захват лямбды — [this]
114 Объявляет — TSharedPtr<FActorModifierCoreProfiler> Profiler = MakeShared<InProfilerClass>();
115 Вызывает SetupProfilerInstanceInternal(Profiler, InModifier, GetGeneratedTypeName<InProfilerClass>())
116 Возвращает Profiler
```

<a id="sym-828262"></a>

## FActorModifierCoreMetadata::SetName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 123 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetName(FName InName)
```

[Разбор связанной реализации](symbols-0828.md#sym-827917)

Комментарий исходника

```
Set name of this modifier, should only be set once
```

<a id="sym-828263"></a>

## FActorModifierCoreMetadata::SetCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 126 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetCategory(FName InCategory)
```

[Разбор связанной реализации](symbols-0828.md#sym-827918)

Комментарий исходника

```
Set Category group of this modifier, should only be set once
```

<a id="sym-828264"></a>

## FActorModifierCoreMetadata::AllowTick

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 129 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AllowTick(bool bInAllowed)
```

[Разбор связанной реализации](symbols-0828.md#sym-827919)

Комментарий исходника

```
Allow modifier to tick to update when IsModifierDirtyable returns true
```

<a id="sym-828265"></a>

## FActorModifierCoreMetadata::AllowMultiple

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 132 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AllowMultiple(bool bInAllowed)
```

[Разбор связанной реализации](symbols-0828.md#sym-827920)

Комментарий исходника

```
Allows multiple modifiers of the same type in the same stack
```

<a id="sym-828266"></a>

## FActorModifierCoreMetadata::AddDependency

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 135 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AddDependency(const FName & InModifierName)
```

[Разбор связанной реализации](symbols-0828.md#sym-827921)

Комментарий исходника

```
Add a modifier dependency for this modifier, will be added when this modifier is added
```

<a id="sym-828267"></a>

## FActorModifierCoreMetadata::DisallowBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 138 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::DisallowBefore(const FName & InModifierName)
```

[Разбор связанной реализации](symbols-0828.md#sym-827922)

Комментарий исходника

```
Disallows this modifier before another modifier
```

<a id="sym-828268"></a>

## FActorModifierCoreMetadata::DisallowAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 141 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::DisallowAfter(const FName & InModifierName)
```

[Разбор связанной реализации](symbols-0828.md#sym-827923)

Комментарий исходника

```
Disallows this modifier after another modifier
```

<a id="sym-828269"></a>

## FActorModifierCoreMetadata::AvoidBeforeCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 144 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AvoidBeforeCategory(const FName & InCategory)
```

[Разбор связанной реализации](symbols-0828.md#sym-827924)

Комментарий исходника

```
Avoid usage of this modifier before another modifier category
```

<a id="sym-828270"></a>

## FActorModifierCoreMetadata::AvoidAfterCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 147 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::AvoidAfterCategory(const FName & InCategory)
```

[Разбор связанной реализации](symbols-0828.md#sym-827925)

Комментарий исходника

```
Avoid usage of this modifier after another modifier category
```

<a id="sym-828271"></a>

## FActorModifierCoreMetadata::SetCompatibilityRule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 150 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetCompatibilityRule(const TFunction<bool (const AActor *)> & InModifierRule)
```

[Разбор связанной реализации](symbols-0828.md#sym-827926)

Комментарий исходника

```
Sets the usage rule for this modifier, if it passes it will be available for this actor
```

<a id="sym-828272"></a>

## FActorModifierCoreMetadata::SetCompatibilityRule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 153 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetCompatibilityRule(const FModifierCompatibilityRule & InModifierRule)
```

[Разбор связанной реализации](symbols-0828.md#sym-827927)

Комментарий исходника

```
Sets the usage rule for this modifier, if it passes it will be available for this actor
```

<a id="sym-828273"></a>

## FActorModifierCoreMetadata::CreateModifierInstance

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 156 · prototype

```
UActorModifierCoreBase * FActorModifierCoreMetadata::CreateModifierInstance(UActorModifierCoreStack * InStack) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827928)

Комментарий исходника

```
Create the modifier instance
```

<a id="sym-828274"></a>

## FActorModifierCoreMetadata::CreateProfilerInstance

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 159 · prototype

```
TSharedPtr<FActorModifierCoreProfiler> FActorModifierCoreMetadata::CreateProfilerInstance(UActorModifierCoreBase * InModifier) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827929)

Комментарий исходника

```
Create the profiler instance
```

<a id="sym-828275"></a>

## FActorModifierCoreMetadata::ResetDefault

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 161 · prototype

```
bool FActorModifierCoreMetadata::ResetDefault()
```

[Разбор связанной реализации](symbols-0828.md#sym-827910)

<a id="sym-828276"></a>

## FActorModifierCoreMetadata::GetName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 163 · function

```
FName FActorModifierCoreMetadata::GetName() const
```

AST · строки 163–166

```
165 Возвращает Name
```

<a id="sym-828277"></a>

## FActorModifierCoreMetadata::GetCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 168 · function

```
FName FActorModifierCoreMetadata::GetCategory() const
```

AST · строки 168–171

```
170 Возвращает Category
```

<a id="sym-828278"></a>

## FActorModifierCoreMetadata::IsTickAllowed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 173 · function

```
bool FActorModifierCoreMetadata::IsTickAllowed() const
```

AST · строки 173–176

```
175 Возвращает bTickAllowed
```

<a id="sym-828279"></a>

## FActorModifierCoreMetadata::IsMultipleAllowed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 178 · function

```
bool FActorModifierCoreMetadata::IsMultipleAllowed() const
```

AST · строки 178–181

```
180 Возвращает bMultipleAllowed
```

<a id="sym-828280"></a>

## FActorModifierCoreMetadata::IsStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 183 · function

```
bool FActorModifierCoreMetadata::IsStack() const
```

AST · строки 183–186

```
185 Возвращает bIsStack
```

<a id="sym-828281"></a>

## FActorModifierCoreMetadata::GetDependencies

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 188 · function

```
TConstArrayView<FName> FActorModifierCoreMetadata::GetDependencies() const
```

AST · строки 188–191

```
190 Возвращает Dependencies
```

<a id="sym-828282"></a>

## FActorModifierCoreMetadata::GetDisallowedBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 193 · function

```
const TSet<FName> & FActorModifierCoreMetadata::GetDisallowedBefore() const
```

Границы Ctags · строки 193–196

```
195 Возвращает DisallowedBefore
```

<a id="sym-828283"></a>

## FActorModifierCoreMetadata::GetDisallowedAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 198 · function

```
const TSet<FName> & FActorModifierCoreMetadata::GetDisallowedAfter() const
```

Границы Ctags · строки 198–201

```
200 Возвращает DisallowedAfter
```

<a id="sym-828284"></a>

## FActorModifierCoreMetadata::GetClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 203 · function

```
TSubclassOf<UActorModifierCoreBase> FActorModifierCoreMetadata::GetClass() const
```

AST · строки 203–206

```
205 Возвращает Class
```

<a id="sym-828285"></a>

## FActorModifierCoreMetadata::IsDisallowedAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 208 · prototype

```
bool FActorModifierCoreMetadata::IsDisallowedAfter(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827901)

<a id="sym-828286"></a>

## FActorModifierCoreMetadata::IsDisallowedBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 210 · prototype

```
bool FActorModifierCoreMetadata::IsDisallowedBefore(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827902)

<a id="sym-828287"></a>

## FActorModifierCoreMetadata::IsAllowedAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 212 · prototype

```
bool FActorModifierCoreMetadata::IsAllowedAfter(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827903)

<a id="sym-828288"></a>

## FActorModifierCoreMetadata::IsAllowedBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 214 · prototype

```
bool FActorModifierCoreMetadata::IsAllowedBefore(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827904)

<a id="sym-828289"></a>

## FActorModifierCoreMetadata::IsCompatibleWith

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 216 · prototype

```
bool FActorModifierCoreMetadata::IsCompatibleWith(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827905)

<a id="sym-828290"></a>

## FActorModifierCoreMetadata::DependsOn

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 219 · prototype

```
bool FActorModifierCoreMetadata::DependsOn(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827906)

Комментарий исходника

```
Checks if this modifier depends on another modifier
```

<a id="sym-828291"></a>

## FActorModifierCoreMetadata::IsRequiredBy

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 222 · prototype

```
bool FActorModifierCoreMetadata::IsRequiredBy(const FName & InModifierName) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827907)

Комментарий исходника

```
Check if this modifier is required by the other modifier
```

<a id="sym-828292"></a>

## FActorModifierCoreMetadata::ShouldAvoidBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 224 · prototype

```
bool FActorModifierCoreMetadata::ShouldAvoidBefore(FName InCategory) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827908)

<a id="sym-828293"></a>

## FActorModifierCoreMetadata::ShouldAvoidAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 226 · prototype

```
bool FActorModifierCoreMetadata::ShouldAvoidAfter(FName InCategory) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827909)

<a id="sym-828294"></a>

## FActorModifierCoreMetadata::SetDisplayName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 229 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetDisplayName(const FText & InName)
```

[Разбор связанной реализации](symbols-0828.md#sym-827911)

<a id="sym-828295"></a>

## FActorModifierCoreMetadata::SetDescription

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 231 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0828.md#sym-827912)

<a id="sym-828296"></a>

## FActorModifierCoreMetadata::SetColor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 233 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0828.md#sym-827913)

<a id="sym-828297"></a>

## FActorModifierCoreMetadata::SetIcon

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 235 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetIcon(const FSlateIcon & InIcon)
```

[Разбор связанной реализации](symbols-0828.md#sym-827914)

<a id="sym-828298"></a>

## FActorModifierCoreMetadata::SetHidden

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 237 · prototype

```
FActorModifierCoreMetadata & FActorModifierCoreMetadata::SetHidden(bool bInHidden)
```

[Разбор связанной реализации](symbols-0828.md#sym-827915)

<a id="sym-828299"></a>

## FActorModifierCoreMetadata::IsHidden

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 239 · function

```
bool FActorModifierCoreMetadata::IsHidden() const
```

AST · строки 239–242

```
241 Возвращает bHidden
```

<a id="sym-828300"></a>

## FActorModifierCoreMetadata::GetDisplayName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 244 · function

```
const FText & FActorModifierCoreMetadata::GetDisplayName() const
```

Границы Ctags · строки 244–247

```
246 Возвращает DisplayName
```

<a id="sym-828301"></a>

## FActorModifierCoreMetadata::GetDescription

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 249 · function

```
const FText & FActorModifierCoreMetadata::GetDescription() const
```

Границы Ctags · строки 249–252

```
251 Возвращает Description
```

<a id="sym-828302"></a>

## FActorModifierCoreMetadata::GetColor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 254 · function

```
const FLinearColor & FActorModifierCoreMetadata::GetColor() const
```

Границы Ctags · строки 254–257

```
256 Возвращает Color
```

<a id="sym-828303"></a>

## FActorModifierCoreMetadata::GetIcon

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 259 · function

```
const FSlateIcon & FActorModifierCoreMetadata::GetIcon() const
```

Границы Ctags · строки 259–262

```
261 Возвращает Icon
```

<a id="sym-828304"></a>

## FActorModifierCoreMetadata::SetupProfilerInstanceInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 266 · prototype

```
void FActorModifierCoreMetadata::SetupProfilerInstanceInternal(TSharedPtr<FActorModifierCoreProfiler> InProfiler,UActorModifierCoreBase * InModifier,const FName & InProfilerType) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827916)

<a id="sym-828305"></a>

## FActorModifierCoreStackSearchOp::GetDefault

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 399 · prototype

```
const FActorModifierCoreStackSearchOp & FActorModifierCoreStackSearchOp::GetDefault()
```

[Разбор связанной реализации](symbols-0828.md#sym-827930)

<a id="sym-828306"></a>

## FActorModifierCoreScopedLock::FActorModifierCoreScopedLock

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 417 · prototype

```
FActorModifierCoreScopedLock::FActorModifierCoreScopedLock(UActorModifierCoreBase * InModifier)
```

[Разбор связанной реализации](symbols-0828.md#sym-827931)

<a id="sym-828307"></a>

## FActorModifierCoreScopedLock::FActorModifierCoreScopedLock

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 418 · prototype

```
FActorModifierCoreScopedLock::FActorModifierCoreScopedLock(const TSet<UActorModifierCoreBase * > & InModifiers)
```

[Разбор связанной реализации](symbols-0828.md#sym-827932)

<a id="sym-828308"></a>

## FActorModifierCoreScopedLock::~FActorModifierCoreScopedLock

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 420 · prototype

```
FActorModifierCoreScopedLock::~FActorModifierCoreScopedLock()
```

[Разбор связанной реализации](symbols-0828.md#sym-827933)

<a id="sym-828309"></a>

## FActorModifierCoreStatus::FActorModifierCoreStatus

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 428 · function

```
FActorModifierCoreStatus::FActorModifierCoreStatus()
```

AST · строки 428–428

```
428 Пустое тело функции.
```

<a id="sym-828310"></a>

## FActorModifierCoreStatus::FActorModifierCoreStatus

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 429 · function

```
FActorModifierCoreStatus::FActorModifierCoreStatus(EActorModifierCoreStatus InStatus,const FText & InStatusMessage)
```

AST · строки 429–432

```
430 Инициализирует — : Status(InStatus) , StatusMessage(InStatusMessage)
432 Пустое тело функции.
```

<a id="sym-828311"></a>

## FActorModifierCoreStatus::GetStatus

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 434 · function

```
EActorModifierCoreStatus FActorModifierCoreStatus::GetStatus() const
```

AST · строки 434–437

```
436 Возвращает Status
```

<a id="sym-828312"></a>

## FActorModifierCoreStatus::GetStatusMessage

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 439 · function

```
const FText & FActorModifierCoreStatus::GetStatusMessage() const
```

Границы Ctags · строки 439–442

```
441 Возвращает StatusMessage
```

<a id="sym-828313"></a>

## FActorModifierCoreExecutionTask::Restore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 458 · prototype

```
void FActorModifierCoreExecutionTask::Restore()
```

[Разбор связанной реализации](symbols-0828.md#sym-827934)

Комментарий исходника

```
Restore original state until first dirty modifier, last -> first
```

<a id="sym-828314"></a>

## FActorModifierCoreExecutionTask::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 461 · prototype

```
void FActorModifierCoreExecutionTask::Apply(TConstArrayView<UActorModifierCoreBase * > InModifiers,UActorModifierCoreStack * InStack)
```

[Разбор связанной реализации](symbols-0828.md#sym-827935)

Комментарий исходника

```
Build the execution chain of dirty modifiers and execute, first -> last
```

<a id="sym-828315"></a>

## FActorModifierCoreExecutionTask::Next

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 463 · prototype

```
void FActorModifierCoreExecutionTask::Next()
```

[Разбор связанной реализации](symbols-0828.md#sym-827936)

<a id="sym-828316"></a>

## FActorModifierCoreExecutionTask::Fail

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 464 · prototype

```
void FActorModifierCoreExecutionTask::Fail()
```

[Разбор связанной реализации](symbols-0828.md#sym-827937)

<a id="sym-828317"></a>

## FActorModifierCoreExecutionTask::Skip

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 465 · prototype

```
void FActorModifierCoreExecutionTask::Skip()
```

[Разбор связанной реализации](symbols-0828.md#sym-827938)

<a id="sym-828318"></a>

## FActorModifierCoreExecutionTask::GetCurrentModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 467 · prototype

```
UActorModifierCoreBase * FActorModifierCoreExecutionTask::GetCurrentModifier() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827939)

<a id="sym-828319"></a>

## FActorModifierCoreExecutionTask::ReplaceModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 469 · prototype

```
void FActorModifierCoreExecutionTask::ReplaceModifier(UActorModifierCoreBase & InOldModifier,UActorModifierCoreBase & InNewModifier)
```

[Разбор связанной реализации](symbols-0828.md#sym-827940)

<a id="sym-828320"></a>

## FActorModifierCoreExecutionTask::RemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 470 · prototype

```
void FActorModifierCoreExecutionTask::RemoveModifier(UActorModifierCoreBase & InModifier)
```

[Разбор связанной реализации](symbols-0828.md#sym-827941)

<a id="sym-828321"></a>

## FActorModifierCoreExecutionTask::BuildExecutionChain

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 473 · prototype

```
void FActorModifierCoreExecutionTask::BuildExecutionChain(TConstArrayView<UActorModifierCoreBase * > InModifiers,UActorModifierCoreStack * InStack)
```

[Разбор связанной реализации](symbols-0828.md#sym-827942)

<a id="sym-828322"></a>

## FActorModifierCoreExecutionTask::ExecuteCurrentModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreDefs.h, строка 474 · prototype

```
void FActorModifierCoreExecutionTask::ExecuteCurrentModifier()
```

[Разбор связанной реализации](symbols-0828.md#sym-827943)

<a id="sym-828323"></a>

## FActorModifierCoreExtension::~FActorModifierCoreExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 24 · prototype

```
FActorModifierCoreExtension::~FActorModifierCoreExtension()
```

[Разбор связанной реализации](symbols-0828.md#sym-827944)

<a id="sym-828324"></a>

## FActorModifierCoreExtension::OnExtensionInitialized

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 28 · function

```
void FActorModifierCoreExtension::OnExtensionInitialized()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-828325"></a>

## FActorModifierCoreExtension::OnExtensionEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 31 · function

```
void FActorModifierCoreExtension::OnExtensionEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-828326"></a>

## FActorModifierCoreExtension::OnExtensionDisabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 34 · function

```
void FActorModifierCoreExtension::OnExtensionDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-828327"></a>

## FActorModifierCoreExtension::GetModifierActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 37 · prototype

```
AActor * FActorModifierCoreExtension::GetModifierActor() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827948)

Комментарий исходника

```
Get the modifier actor
```

<a id="sym-828328"></a>

## FActorModifierCoreExtension::GetModifierWorld

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 40 · prototype

```
UWorld * FActorModifierCoreExtension::GetModifierWorld() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827949)

Комментарий исходника

```
Get the modifier actor world
```

<a id="sym-828329"></a>

## FActorModifierCoreExtension::GetModifierLevel

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 43 · prototype

```
ULevel * FActorModifierCoreExtension::GetModifierLevel() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827950)

Комментарий исходника

```
Get the modifier actor level
```

<a id="sym-828330"></a>

## FActorModifierCoreExtension::GetModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 47 · function

```
InModifierClass * FActorModifierCoreExtension::GetModifier() const
```

AST · строки 47–50

```
49 Возвращает Cast<InModifierClass>(GetModifier())
```

<a id="sym-828331"></a>

## FActorModifierCoreExtension::GetModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 53 · function

```
UActorModifierCoreBase * FActorModifierCoreExtension::GetModifier() const
```

Возвращает результат ModifierWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает ModifierWeak.Get()
```

<a id="sym-828332"></a>

## FActorModifierCoreExtension::GetExtensionType

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 59 · function

```
FName FActorModifierCoreExtension::GetExtensionType() const
```

AST · строки 59–62

```
61 Возвращает ExtensionType
```

<a id="sym-828333"></a>

## FActorModifierCoreExtension::IsExtensionEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 65 · function

```
bool FActorModifierCoreExtension::IsExtensionEnabled() const
```

AST · строки 65–68

```
67 Возвращает bExtensionEnabled
```

<a id="sym-828334"></a>

## FActorModifierCoreExtension::ConstructInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 72 · prototype

```
void FActorModifierCoreExtension::ConstructInternal(UActorModifierCoreBase * InModifier,const FName & InExtensionType)
```

[Разбор связанной реализации](symbols-0828.md#sym-827945)

Комментарий исходника

```
INTERNAL USE ONLY, will be called right after the constructor to setup this extension
```

<a id="sym-828335"></a>

## FActorModifierCoreExtension::EnableExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 75 · prototype

```
void FActorModifierCoreExtension::EnableExtension(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827946)

Комментарий исходника

```
INTERNAL USE ONLY, will enable the extension and call virtual functions
```

<a id="sym-828336"></a>

## FActorModifierCoreExtension::DisableExtension

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreExtension.h, строка 78 · prototype

```
void FActorModifierCoreExtension::DisableExtension(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827947)

Комментарий исходника

```
INTERNAL USE ONLY, will disable the extension and call virtual functions
```

<a id="sym-828337"></a>

## UActorModifierCoreStack::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 30 · function

```
UActorModifierCoreStack::DECLARE_MULTICAST_DELEGATE_OneParam(FOnModifierUpdated,UActorModifierCoreBase *)
```

Границы Ctags · строки 30–37

```
36 Возвращает OnModifierAddedDelegate
```

<a id="sym-828338"></a>

## UActorModifierCoreStack::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 39 · function

```
FOnModifierRemoved::RegistrationType & UActorModifierCoreStack::OnModifierRemoved()
```

Границы Ctags · строки 39–42

```
41 Возвращает OnModifierRemovedDelegate
```

<a id="sym-828339"></a>

## UActorModifierCoreStack::OnModifierMoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 44 · function

```
FOnModifierUpdated::RegistrationType & UActorModifierCoreStack::OnModifierMoved()
```

Границы Ctags · строки 44–47

```
46 Возвращает OnModifierMovedDelegate
```

<a id="sym-828340"></a>

## UActorModifierCoreStack::OnModifierReplaced

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 49 · function

```
FOnModifierUpdated::RegistrationType & UActorModifierCoreStack::OnModifierReplaced()
```

Границы Ctags · строки 49–52

```
51 Возвращает OnModifierReplacedDelegate
```

<a id="sym-828341"></a>

## UActorModifierCoreStack::Create

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 55 · prototype

```
UActorModifierCoreStack * UActorModifierCoreStack::Create(UActorModifierCoreComponent * InComponent,UActorModifierCoreStack * InParentStack=nullptr)
```

[Разбор связанной реализации](symbols-0828.md#sym-827965)

Комментарий исходника

```
Create a new stack by passing the actor and the parent stack if there is one
```

<a id="sym-828342"></a>

## UActorModifierCoreStack::IsModifierStackFrozen

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 58 · prototype

```
bool UActorModifierCoreStack::IsModifierStackFrozen() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827966)

Комментарий исходника

```
Returns true if this stack is frozen
```

<a id="sym-828343"></a>

## UActorModifierCoreStack::SetModifierStackFrozen

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 64 · prototype

```
void UActorModifierCoreStack::SetModifierStackFrozen(bool bInFrozen)
```

[Разбор связанной реализации](symbols-0828.md#sym-827967)

Комментарий исходника

```
Set whether the modifier stack is frozen
@see bModifierStackFrozen
```

<a id="sym-828344"></a>

## UActorModifierCoreStack::GetModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 67 · function

```
TConstArrayView<UActorModifierCoreBase * > UActorModifierCoreStack::GetModifiers() const
```

AST · строки 67–70

```
69 Возвращает Modifiers
```

<a id="sym-828345"></a>

## UActorModifierCoreStack::GetClassModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 75 · function

```
void UActorModifierCoreStack::GetClassModifiers(TArray<InModifierType * > & OutModifiers) const
```

AST · строки 75–84

```
77 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
79   Если (InModifierType* CastedModifier = Cast<InModifierType>(Modifier))
81     Вызывает OutModifiers.Add(CastedModifier)
```

<a id="sym-828346"></a>

## UActorModifierCoreStack::GetClassModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 89 · function

```
InModifierType * UActorModifierCoreStack::GetClassModifier() const
```

AST · строки 89–99

```
91 Перебор — for (const TObjectPtr<UActorModifierCoreBase>& Modifier : Modifiers)
93   Если (InModifierType* CastedModifier = Cast<InModifierType>(Modifier))
95     Возвращает CastedModifier
98 Возвращает nullptr
```

<a id="sym-828347"></a>

## UActorModifierCoreStack::GetFirstModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 102 · prototype

```
UActorModifierCoreBase * UActorModifierCoreStack::GetFirstModifier() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827981)

Комментарий исходника

```
Gets the first modifier in this stack, does not recurse
```

<a id="sym-828348"></a>

## UActorModifierCoreStack::GetLastModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 105 · prototype

```
UActorModifierCoreBase * UActorModifierCoreStack::GetLastModifier() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827982)

Комментарий исходника

```
Gets the last modifier in this stack, does not recurse
```

<a id="sym-828349"></a>

## UActorModifierCoreStack::GetDependentModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 108 · prototype

```
bool UActorModifierCoreStack::GetDependentModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutDependentModifiers) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828014)

Комментарий исходника

```
Gets all modifiers found after this one in the stack that depends on this modifier
```

<a id="sym-828350"></a>

## UActorModifierCoreStack::GetRequiredModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 111 · prototype

```
bool UActorModifierCoreStack::GetRequiredModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutDependentModifiers) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828016)

Комментарий исходника

```
Gets all modifiers found before this one in the stack that are required by this modifier
```

<a id="sym-828351"></a>

## UActorModifierCoreStack::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 114 · prototype

```
bool UActorModifierCoreStack::ContainsModifier(const FName & InSearchName,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827983)

Комментарий исходника

```
Check that we have a modifier inside this stack, checks also nested stacks
```

<a id="sym-828352"></a>

## UActorModifierCoreStack::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 115 · prototype

```
bool UActorModifierCoreStack::ContainsModifier(const UClass * InSearchClass,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827984)

<a id="sym-828353"></a>

## UActorModifierCoreStack::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 116 · prototype

```
bool UActorModifierCoreStack::ContainsModifier(const UActorModifierCoreBase * InSearchModifier,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827985)

<a id="sym-828354"></a>

## UActorModifierCoreStack::FindModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 119 · prototype

```
UActorModifierCoreBase * UActorModifierCoreStack::FindModifier(FName InSearchName,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827987)

Комментарий исходника

```
Finds a modifier inside this stack, returns first found, checks also nested stacks
```

<a id="sym-828355"></a>

## UActorModifierCoreStack::FindModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 120 · prototype

```
UActorModifierCoreBase * UActorModifierCoreStack::FindModifier(const UClass * InSearchClass,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827989)

<a id="sym-828356"></a>

## UActorModifierCoreStack::FindModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 123 · prototype

```
TArray<UActorModifierCoreBase * > UActorModifierCoreStack::FindModifiers(FName InSearchName,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827991)

Комментарий исходника

```
Finds modifiers inside this stack, checks also nested stacks
```

<a id="sym-828357"></a>

## UActorModifierCoreStack::FindModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 124 · prototype

```
TArray<UActorModifierCoreBase * > UActorModifierCoreStack::FindModifiers(const UClass * InSearchClass,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827993)

<a id="sym-828358"></a>

## UActorModifierCoreStack::IsRootStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 127 · prototype

```
bool UActorModifierCoreStack::IsRootStack() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827995)

Комментарий исходника

```
This is the root actor stack if we do not have any parent stack
```

<a id="sym-828359"></a>

## UActorModifierCoreStack::ProcessFunctionOnRestore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 130 · prototype

```
void UActorModifierCoreStack::ProcessFunctionOnRestore(const TFunction<void ()> & InFunction)
```

[Разбор связанной реализации](symbols-0828.md#sym-827969)

Комментарий исходника

```
Execute those function when the stack is restored, before executing it again
```

<a id="sym-828360"></a>

## UActorModifierCoreStack::ProcessFunctionOnIdle

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 133 · prototype

```
void UActorModifierCoreStack::ProcessFunctionOnIdle(const TFunction<void ()> & InFunction)
```

[Разбор связанной реализации](symbols-0828.md#sym-827970)

Комментарий исходника

```
Execute those function when the stack is on idle, done with updates
```

<a id="sym-828361"></a>

## UActorModifierCoreStack::ProcessSearchFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 136 · prototype

```
bool UActorModifierCoreStack::ProcessSearchFunction(TFunctionRef<bool (const UActorModifierCoreBase *)> InFunction,const FActorModifierCoreStackSearchOp & InSearchOptions) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827978)

Комментарий исходника

```
Process a search function to use before/after position context, stops when false is returned
```

<a id="sym-828362"></a>

## UActorModifierCoreStack::IsModifierEmpty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 139 · function

```
bool UActorModifierCoreStack::IsModifierEmpty() const
```

Возвращает результат Modifiers.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Modifiers.IsEmpty()
```

<a id="sym-828363"></a>

## UActorModifierCoreStack::SetModifierProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 145 · prototype

```
void UActorModifierCoreStack::SetModifierProfiling(bool bInProfiling)
```

[Разбор связанной реализации](symbols-0828.md#sym-827972)

Комментарий исходника

```
Set profiling mode for stack and modifiers inside
```

<a id="sym-828364"></a>

## UActorModifierCoreStack::PostLoad

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 149 · prototype

```
void UActorModifierCoreStack::PostLoad()
```

[Разбор связанной реализации](symbols-0828.md#sym-827973)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-828365"></a>

## UActorModifierCoreStack::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 151 · prototype

```
void UActorModifierCoreStack::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0828.md#sym-827975)

<a id="sym-828366"></a>

## UActorModifierCoreStack::ProcessFunction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 156 · prototype

```
bool UActorModifierCoreStack::ProcessFunction(TFunctionRef<bool (const UActorModifierCoreBase *)> InFunction,const FActorModifierCoreStackSearchOp & InSearchOptions=FActorModifierCoreStackSearchOp::GetDefault ()) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827977)

Комментарий исходника

```
Process a function through each modifier in the stack and also the stacks below, stop when we return false
```

<a id="sym-828367"></a>

## UActorModifierCoreStack::ContainsModifierBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 159 · prototype

```
bool UActorModifierCoreStack::ContainsModifierBefore(const FName & InSearchName,const UActorModifierCoreBase * InBeforeModifier) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827996)

Комментарий исходника

```
Checks that we have a modifier with this name inside this stack before another modifier, checks also nested stacks
```

<a id="sym-828368"></a>

## UActorModifierCoreStack::ContainsModifierBefore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 160 · prototype

```
bool UActorModifierCoreStack::ContainsModifierBefore(const UActorModifierCoreBase * InSearchModifier,const UActorModifierCoreBase * InBeforeModifier) const
```

[Разбор связанной реализации](symbols-0828.md#sym-827998)

<a id="sym-828369"></a>

## UActorModifierCoreStack::ContainsModifierAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 163 · prototype

```
bool UActorModifierCoreStack::ContainsModifierAfter(const FName & InSearchName,const UActorModifierCoreBase * InAfterModifier) const
```

[Разбор связанной реализации](symbols-0828.md#sym-828000)

Комментарий исходника

```
Checks that we have a modifier with this name inside this stack after another modifier, checks also nested stacks
```

<a id="sym-828370"></a>

## UActorModifierCoreStack::ContainsModifierAfter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 164 · prototype

```
bool UActorModifierCoreStack::ContainsModifierAfter(const UActorModifierCoreBase * InSearchModifier,const UActorModifierCoreBase * InAfterModifier) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828002)

<a id="sym-828371"></a>

## UActorModifierCoreStack::IsModifierStackInitialized

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 167 · prototype

```
bool UActorModifierCoreStack::IsModifierStackInitialized() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827971)

Комментарий исходника

```
Checks whether all modifier in this stack are initialized
```

<a id="sym-828372"></a>

## UActorModifierCoreStack::CloneModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 170 · prototype

```
UActorModifierCoreBase * UActorModifierCoreStack::CloneModifier(FActorModifierCoreStackCloneOp & InCloneOp)
```

[Разбор связанной реализации](symbols-0829.md#sym-828004)

Комментарий исходника

```
Clone a modifier with options from another stack/actor, returns the newly inserted modifier, supports BATCH operation
```

<a id="sym-828373"></a>

## UActorModifierCoreStack::InsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 173 · prototype

```
UActorModifierCoreBase * UActorModifierCoreStack::InsertModifier(FActorModifierCoreStackInsertOp & InInsertOp)
```

[Разбор связанной реализации](symbols-0829.md#sym-828005)

Комментарий исходника

```
Insert/Add a modifier with options in the stack, returns the newly inserted modifier, supports BATCH operation
```

<a id="sym-828374"></a>

## UActorModifierCoreStack::MoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 176 · prototype

```
bool UActorModifierCoreStack::MoveModifier(FActorModifierCoreStackMoveOp & InMoveOp)
```

[Разбор связанной реализации](symbols-0829.md#sym-828006)

Комментарий исходника

```
Moves a modifier with options in the stack, if fail will return a failing reason, supports BATCH operation
```

<a id="sym-828375"></a>

## UActorModifierCoreStack::RemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 179 · prototype

```
bool UActorModifierCoreStack::RemoveModifier(FActorModifierCoreStackRemoveOp & InRemoveOp)
```

[Разбор связанной реализации](symbols-0829.md#sym-828012)

Комментарий исходника

```
Removes a modifier from this stack, supports BATCH operation
```

<a id="sym-828376"></a>

## UActorModifierCoreStack::RemoveAllModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 182 · prototype

```
bool UActorModifierCoreStack::RemoveAllModifiers()
```

[Разбор связанной реализации](symbols-0829.md#sym-828017)

Комментарий исходника

```
Removes all modifiers from this stack in one batch to reduce updates
```

<a id="sym-828377"></a>

## UActorModifierCoreStack::OnModifierAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 185 · prototype

```
void UActorModifierCoreStack::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0828.md#sym-827976)

Комментарий исходника

```
Register this stack to the subsystem to query it later only if root stack
```

<a id="sym-828378"></a>

## UActorModifierCoreStack::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 188 · prototype

```
void UActorModifierCoreStack::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828030)

Комментарий исходника

```
Unregister this stack to the subsystem and propagates to the children modifiers
```

<a id="sym-828379"></a>

## UActorModifierCoreStack::OnModifierDisabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 191 · prototype

```
void UActorModifierCoreStack::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828018)

Комментарий исходника

```
Called when the whole stack is disabled, propagates to the children modifiers
```

<a id="sym-828380"></a>

## UActorModifierCoreStack::OnModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 194 · prototype

```
void UActorModifierCoreStack::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828019)

Комментарий исходника

```
Called when the whole stack is enabled again, propagates to the children modifiers
```

<a id="sym-828381"></a>

## UActorModifierCoreStack::IsModifierReady

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 197 · prototype

```
bool UActorModifierCoreStack::IsModifierReady() const
```

[Разбор связанной реализации](symbols-0828.md#sym-827968)

Комментарий исходника

```
A stack will run if all its modifiers are ready to run
```

<a id="sym-828382"></a>

## UActorModifierCoreStack::RestorePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 200 · prototype

```
void UActorModifierCoreStack::RestorePreState()
```

[Разбор связанной реализации](symbols-0829.md#sym-828028)

Комментарий исходника

```
Restore the state before this stack was apply by reversing executed modifiers
```

<a id="sym-828383"></a>

## UActorModifierCoreStack::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 203 · prototype

```
void UActorModifierCoreStack::Apply()
```

[Разбор связанной реализации](symbols-0829.md#sym-828029)

Комментарий исходника

```
Execute this stack and the modifiers it contains
```

<a id="sym-828384"></a>

## UActorModifierCoreStack::OnModifiedActorTransformed

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 206 · prototype

```
void UActorModifierCoreStack::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0829.md#sym-828031)

Комментарий исходника

```
Calls OnModifyingActorTransformed of each modifier in the stack if enabled
```

<a id="sym-828385"></a>

## UActorModifierCoreStack::OnModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 209 · prototype

```
void UActorModifierCoreStack::OnModifierDirty(UActorModifierCoreBase * DirtyModifier,bool bExecute)
```

[Разбор связанной реализации](symbols-0829.md#sym-828032)

Комментарий исходника

```
Called when a modifier in the stack is dirty
```

<a id="sym-828386"></a>

## UActorModifierCoreStack::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 225 · prototype

```
void UActorModifierCoreStack::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0829.md#sym-828033)

Комментарий исходника

```
Sets the stack to receive tick events
```

<a id="sym-828387"></a>

## UActorModifierCoreStack::TickModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 228 · prototype

```
void UActorModifierCoreStack::TickModifier(float InDelta) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828034)

Комментарий исходника

```
INTERNAL USE ONLY, allows tickable modifier to mark themselves dirty when checking IsModifierDirtyable
```

<a id="sym-828388"></a>

## UActorModifierCoreStack::OnModifierStackFrozenChanged

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 231 · prototype

```
void UActorModifierCoreStack::OnModifierStackFrozenChanged()
```

[Разбор связанной реализации](symbols-0829.md#sym-828020)

Комментарий исходника

```
Called when the modifier stack frozen has changed
```

<a id="sym-828389"></a>

## UActorModifierCoreStack::OnActorTransformUpdated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 234 · prototype

```
void UActorModifierCoreStack::OnActorTransformUpdated(USceneComponent *,EUpdateTransformFlags,ETeleportType)
```

[Разбор связанной реализации](symbols-0829.md#sym-828021)

Комментарий исходника

```
Called when the actor transform is updated
```

<a id="sym-828390"></a>

## UActorModifierCoreStack::OnModifierExecutionFinished

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 237 · prototype

```
void UActorModifierCoreStack::OnModifierExecutionFinished(bool bInResult)
```

[Разбор связанной реализации](symbols-0829.md#sym-828022)

Комментарий исходника

```
Called when the execution task is done
```

<a id="sym-828391"></a>

## UActorModifierCoreStack::ScheduleModifierOptimization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 240 · prototype

```
void UActorModifierCoreStack::ScheduleModifierOptimization(bool bInInvalidateAll=false)
```

[Разбор связанной реализации](symbols-0829.md#sym-828023)

Комментарий исходника

```
Schedules a modifier optimization on idle
```

<a id="sym-828392"></a>

## UActorModifierCoreStack::CheckModifierOptimization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 243 · prototype

```
void UActorModifierCoreStack::CheckModifierOptimization(bool bInInvalidateAll)
```

[Разбор связанной реализации](symbols-0829.md#sym-828025)

Комментарий исходника

```
Checks for any possible modifier optimization within the stack
```

<a id="sym-828393"></a>

## UActorModifierCoreStack::OnBlueprintModifierReplaced

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierCoreStack.h, строка 246 · prototype

```
void UActorModifierCoreStack::OnBlueprintModifierReplaced(UActorModifierCoreBlueprintBase * InOldModifier,UActorModifierCoreBlueprintBase * InNewModifier)
```

[Разбор связанной реализации](symbols-0829.md#sym-828027)

Комментарий исходника

```
Replaces blueprint modifier by their new object
```

<a id="sym-828394"></a>

## UE::ActorModifierCore::ENUM_CLASS_FLAGS

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierRenderStateDirtyEvent.h, строка 31 · prototype

```
UE::ActorModifierCore::ENUM_CLASS_FLAGS(ERenderStateDirtyReason)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-828395"></a>

## UE::ActorModifierCore::GetRenderStateDirtyReason

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierRenderStateDirtyEvent.h, строка 34 · prototype

```
UE_API ERenderStateDirtyReason UE::ActorModifierCore::GetRenderStateDirtyReason()
```

[Разбор связанной реализации](symbols-0829.md#sym-828036)

Комментарий исходника

```
Get the current render state reason
```

<a id="sym-828396"></a>

## UE::ActorModifierCore::IsRenderStateDirtyRelevant

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierRenderStateDirtyEvent.h, строка 40 · prototype

```
UE_API bool UE::ActorModifierCore::IsRenderStateDirtyRelevant(ERenderStateDirtyReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828037)

Комментарий исходника

```
Determines whether the given reason is part of the current render state dirty reason
When the current reason is 'unknown' this returns true.
```

<a id="sym-828397"></a>

## UE::ActorModifierCore::FRenderStateDirtyReasonScope::FRenderStateDirtyReasonScope

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierRenderStateDirtyEvent.h, строка 48 · prototype

```
UE_API UE::ActorModifierCore::FRenderStateDirtyReasonScope::FRenderStateDirtyReasonScope(ERenderStateDirtyReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828038)

<a id="sym-828398"></a>

## UE::ActorModifierCore::FRenderStateDirtyReasonScope::~FRenderStateDirtyReasonScope

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/ActorModifierRenderStateDirtyEvent.h, строка 49 · prototype

```
UE_API UE::ActorModifierCore::FRenderStateDirtyReasonScope::~FRenderStateDirtyReasonScope()
```

[Разбор связанной реализации](symbols-0829.md#sym-828039)

<a id="sym-828399"></a>

## UActorModifierCoreBlueprintBase::OnModifierSetupEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 20 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierSetupEvent(FActorModifierCoreMetadata & InMetadata,FActorModifierCoreMetadata & OutMetadata)
```

Явное объявление · строки 20–20

```
20 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierSetupEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828400"></a>

## UActorModifierCoreBlueprintBase::OnModifierReplacedEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 24 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierReplacedEvent(AActor * InTargetActor)
```

Явное объявление · строки 24–24

```
24 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierReplacedEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828401"></a>

## UActorModifierCoreBlueprintBase::OnModifierAddedEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 28 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierAddedEvent(AActor * InTargetActor,EActorModifierCoreEnableReason InReason)
```

Явное объявление · строки 28–28

```
28 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierAddedEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828402"></a>

## UActorModifierCoreBlueprintBase::OnModifierEnabledEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 32 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierEnabledEvent(AActor * InTargetActor,EActorModifierCoreEnableReason InReason)
```

Явное объявление · строки 32–32

```
32 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierEnabledEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828403"></a>

## UActorModifierCoreBlueprintBase::OnModifierDisabledEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 36 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierDisabledEvent(AActor * InTargetActor,EActorModifierCoreDisableReason InReason)
```

Явное объявление · строки 36–36

```
36 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierDisabledEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828404"></a>

## UActorModifierCoreBlueprintBase::OnModifierRemovedEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 40 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierRemovedEvent(AActor * InTargetActor,EActorModifierCoreDisableReason InReason)
```

Явное объявление · строки 40–40

```
40 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierRemovedEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828405"></a>

## UActorModifierCoreBlueprintBase::OnModifierSaveStateEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 44 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierSaveStateEvent(AActor * InTargetActor)
```

Явное объявление · строки 44–44

```
44 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierSaveStateEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828406"></a>

## UActorModifierCoreBlueprintBase::OnModifierRestoreStateEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 48 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierRestoreStateEvent(AActor * InTargetActor)
```

Явное объявление · строки 48–48

```
48 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierRestoreStateEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828407"></a>

## UActorModifierCoreBlueprintBase::OnModifierApplyEvent

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 52 · prototype

```
bool UActorModifierCoreBlueprintBase::OnModifierApplyEvent(AActor * InTargetActor,FText & OutFailReason)
```

Явное объявление · строки 52–52

```
52 Объявляет событие UActorModifierCoreBlueprintBase::OnModifierApplyEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-828408"></a>

## UActorModifierCoreBlueprintBase::FlagModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 56 · prototype

```
void UActorModifierCoreBlueprintBase::FlagModifierDirty()
```

[Разбор связанной реализации](symbols-0829.md#sym-828040)

Комментарий исходника

```
Flag this modifier as needing an update after a property value has changed
```

<a id="sym-828409"></a>

## UActorModifierCoreBlueprintBase::PostEditChangeProperty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 61 · prototype

```
void UActorModifierCoreBlueprintBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0829.md#sym-828041)

<a id="sym-828410"></a>

## UActorModifierCoreBlueprintBase::OnModifierCDOSetup

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 66 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0829.md#sym-828042)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-828411"></a>

## UActorModifierCoreBlueprintBase::OnModifierAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 67 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828043)

<a id="sym-828412"></a>

## UActorModifierCoreBlueprintBase::OnModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 68 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828044)

<a id="sym-828413"></a>

## UActorModifierCoreBlueprintBase::OnModifierDisabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 69 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828045)

<a id="sym-828414"></a>

## UActorModifierCoreBlueprintBase::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 70 · prototype

```
void UActorModifierCoreBlueprintBase::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828046)

<a id="sym-828415"></a>

## UActorModifierCoreBlueprintBase::SavePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 71 · prototype

```
void UActorModifierCoreBlueprintBase::SavePreState()
```

[Разбор связанной реализации](symbols-0829.md#sym-828047)

<a id="sym-828416"></a>

## UActorModifierCoreBlueprintBase::RestorePreState

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 72 · prototype

```
void UActorModifierCoreBlueprintBase::RestorePreState()
```

[Разбор связанной реализации](symbols-0829.md#sym-828048)

<a id="sym-828417"></a>

## UActorModifierCoreBlueprintBase::Apply

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Blueprints/ActorModifierCoreBlueprintBase.h, строка 73 · prototype

```
void UActorModifierCoreBlueprintBase::Apply()
```

[Разбор связанной реализации](symbols-0829.md#sym-828049)

<a id="sym-828418"></a>

## FActorModifierCoreProfiler::~FActorModifierCoreProfiler

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 23 · prototype

```
FActorModifierCoreProfiler::~FActorModifierCoreProfiler()
```

Реализация для этой записи пока не установлена.

<a id="sym-828419"></a>

## FActorModifierCoreProfiler::SetupProfilingStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 26 · prototype

```
void FActorModifierCoreProfiler::SetupProfilingStats()
```

[Разбор связанной реализации](symbols-0829.md#sym-828051)

Комментарий исходника

```
Override this in child classes to setup stats being measured by the profiler
```

<a id="sym-828420"></a>

## FActorModifierCoreProfiler::BeginProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 29 · prototype

```
void FActorModifierCoreProfiler::BeginProfiling()
```

[Разбор связанной реализации](symbols-0829.md#sym-828052)

Комментарий исходника

```
Override this in child classes to measure initial stats, called before modifier is applied
```

<a id="sym-828421"></a>

## FActorModifierCoreProfiler::EndProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 32 · prototype

```
void FActorModifierCoreProfiler::EndProfiling()
```

[Разбор связанной реализации](symbols-0829.md#sym-828053)

Комментарий исходника

```
Override this in child classes to measure final stats, called after modifier is applied
```

<a id="sym-828422"></a>

## FActorModifierCoreProfiler::GetMainProfilingStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 35 · prototype

```
TSet<FName> FActorModifierCoreProfiler::GetMainProfilingStats() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828054)

Комментарий исходника

```
Gets the main stats to display and hide the others
```

<a id="sym-828423"></a>

## FActorModifierCoreProfiler::GetProfilerType

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 37 · function

```
FName FActorModifierCoreProfiler::GetProfilerType() const
```

AST · строки 37–40

```
39 Возвращает ProfilerType
```

<a id="sym-828424"></a>

## FActorModifierCoreProfiler::GetProfilerTag

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 42 · function

```
FString FActorModifierCoreProfiler::GetProfilerTag() const
```

AST · строки 42–45

```
44 Возвращает ProfilerTag
```

<a id="sym-828425"></a>

## FActorModifierCoreProfiler::GetStructProfilerStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 47 · function

```
TSharedPtr<FStructOnScope> FActorModifierCoreProfiler::GetStructProfilerStats() const
```

AST · строки 47–50

```
49 Возвращает StructProfilerStats
```

<a id="sym-828426"></a>

## FActorModifierCoreProfiler::GetModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 52 · function

```
UActorModifierCoreBase * FActorModifierCoreProfiler::GetModifier() const
```

Возвращает результат ModifierWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает ModifierWeak.Get()
```

<a id="sym-828427"></a>

## FActorModifierCoreProfiler::GetModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 58 · function

```
InModifierClass * FActorModifierCoreProfiler::GetModifier() const
```

AST · строки 58–61

```
60 Возвращает Cast<InModifierClass>(GetModifier())
```

<a id="sym-828428"></a>

## FActorModifierCoreProfiler::GetModifierActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 63 · prototype

```
AActor * FActorModifierCoreProfiler::GetModifierActor() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828055)

<a id="sym-828429"></a>

## FActorModifierCoreProfiler::GetExecutionTime

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 65 · prototype

```
double FActorModifierCoreProfiler::GetExecutionTime() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828056)

<a id="sym-828430"></a>

## FActorModifierCoreProfiler::GetAverageExecutionTime

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 66 · prototype

```
double FActorModifierCoreProfiler::GetAverageExecutionTime() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828057)

<a id="sym-828431"></a>

## FActorModifierCoreProfiler::GetTotalExecutionTime

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 67 · prototype

```
double FActorModifierCoreProfiler::GetTotalExecutionTime() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828058)

<a id="sym-828432"></a>

## FActorModifierCoreProfiler::GetFrameCountDelta

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 68 · prototype

```
int64 FActorModifierCoreProfiler::GetFrameCountDelta() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828059)

<a id="sym-828433"></a>

## FActorModifierCoreProfiler::GetFrameRateDelta

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 69 · prototype

```
float FActorModifierCoreProfiler::GetFrameRateDelta() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828060)

<a id="sym-828434"></a>

## FActorModifierCoreProfiler::ConstructInternal

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Profiler/ActorModifierCoreProfiler.h, строка 73 · prototype

```
void FActorModifierCoreProfiler::ConstructInternal(UActorModifierCoreBase * InModifier,const FName & InProfilerType)
```

[Разбор связанной реализации](symbols-0829.md#sym-828061)

Комментарий исходника

```
INTERNAL USE ONLY, called after this class instance is created
```

<a id="sym-828435"></a>

## UActorModifierCoreLibrary::MarkModifierDirty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 24 · prototype

```
void UActorModifierCoreLibrary::MarkModifierDirty(UActorModifierCoreBase * InModifier)
```

[Разбор связанной реализации](symbols-0829.md#sym-828063)

Комментарий исходника

```
Marks the modifier dirty
@param InModifier The modifier to dirty
```

<a id="sym-828436"></a>

## UActorModifierCoreLibrary::FindModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 34 · prototype

```
bool UActorModifierCoreLibrary::FindModifierStack(AActor * InActor,UActorModifierCoreStack * & OutModifierStack,bool bInCreateIfNone=false)
```

[Разбор связанной реализации](symbols-0829.md#sym-828064)

Комментарий исходника

```
Retrieves the modifier stack or create one if none is found
@param InActor The actor to get the modifier stack from
@param OutModifierStack [Out] The modifier stack for this actor
@param bInCreateIfNone Whether to create the modifier stack if none is found
@return true when a valid modifier stack is returned
```

<a id="sym-828437"></a>

## UActorModifierCoreLibrary::InsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 44 · prototype

```
bool UActorModifierCoreLibrary::InsertModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreInsertOperation & InOperation,UActorModifierCoreBase * & OutNewModifier)
```

[Разбор связанной реализации](symbols-0829.md#sym-828065)

Комментарий исходника

```
Creates and insert a new modifier into a modifier stack
@param InModifierStack The modifier stack to use for the operation
@param InOperation The data for this operation
@param OutNewModifier [Out] The newly created modifier
@return true when a valid modifier is returned
```

<a id="sym-828438"></a>

## UActorModifierCoreLibrary::CloneModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 54 · prototype

```
bool UActorModifierCoreLibrary::CloneModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreCloneOperation & InOperation,UActorModifierCoreBase * & OutNewModifier)
```

[Разбор связанной реализации](symbols-0829.md#sym-828066)

Комментарий исходника

```
Clones an existing modifier into a modifier stack
@param InModifierStack The modifier stack to use for the operation
@param InOperation The data for this operation
@param OutNewModifier [Out] The newly created modifier
@return true when a valid modifier is returned
```

<a id="sym-828439"></a>

## UActorModifierCoreLibrary::MoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 63 · prototype

```
bool UActorModifierCoreLibrary::MoveModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreMoveOperation & InOperation)
```

[Разбор связанной реализации](symbols-0829.md#sym-828067)

Комментарий исходника

```
Moves an existing modifier into a modifier stack
@param InModifierStack The modifier stack to use for the operation
@param InOperation The data for this operation
@return true when the operation was successful
```

<a id="sym-828440"></a>

## UActorModifierCoreLibrary::RemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 72 · prototype

```
bool UActorModifierCoreLibrary::RemoveModifier(UActorModifierCoreStack * InModifierStack,const FActorModifierCoreRemoveOperation & InOperation)
```

[Разбор связанной реализации](symbols-0829.md#sym-828068)

Комментарий исходника

```
Removes an existing modifier from a modifier stack
@param InModifierStack The modifier stack to use for the operation
@param InOperation The data for this operation
@return true when the operation was successful
```

<a id="sym-828441"></a>

## UActorModifierCoreLibrary::EnableModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 81 · prototype

```
bool UActorModifierCoreLibrary::EnableModifier(UActorModifierCoreBase * InModifier,bool bInState)
```

[Разбор связанной реализации](symbols-0829.md#sym-828069)

Комментарий исходника

```
Sets the state of an existing modifier
@param InModifier The modifier to use for the operation
@param bInState The new state for the modifier
@return true when the operation was successful
```

<a id="sym-828442"></a>

## UActorModifierCoreLibrary::IsModifierEnabled

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 90 · prototype

```
bool UActorModifierCoreLibrary::IsModifierEnabled(const UActorModifierCoreBase * InModifier,bool & bOutEnabled)
```

[Разбор связанной реализации](symbols-0829.md#sym-828070)

Комментарий исходника

```
Checks the state of an existing modifier
@param InModifier The modifier to read from
@param bOutEnabled The modifier enabled state
@return true when the operation was successful
```

<a id="sym-828443"></a>

## UActorModifierCoreLibrary::GetModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 99 · prototype

```
bool UActorModifierCoreLibrary::GetModifierStack(const UActorModifierCoreBase * InModifier,UActorModifierCoreStack * & OutModifierStack)
```

[Разбор связанной реализации](symbols-0829.md#sym-828071)

Комментарий исходника

```
Retrieves the modifier stack this modifier is in
@param InModifier The modifier to read from
@param OutModifierStack [Out] The modifier stack this modifier belongs to
@return true when a valid stack is returned
```

<a id="sym-828444"></a>

## UActorModifierCoreLibrary::GetModifierActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 108 · prototype

```
bool UActorModifierCoreLibrary::GetModifierActor(const UActorModifierCoreBase * InModifier,AActor * & OutModifiedActor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828072)

Комментарий исходника

```
Retrieves the actor modified by a modifier
@param InModifier The modifier to read from
@param OutModifiedActor [Out] The actor modified by this modifier
@return true when a valid actor is returned
```

<a id="sym-828445"></a>

## UActorModifierCoreLibrary::GetModifierName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 117 · prototype

```
bool UActorModifierCoreLibrary::GetModifierName(const UActorModifierCoreBase * InModifier,FName & OutModifierName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828073)

Комментарий исходника

```
Retrieves the modifier name of an existing modifier
@param InModifier The modifier to read from
@param OutModifierName [Out] The modifier name
@return true when a valid name is returned
```

<a id="sym-828446"></a>

## UActorModifierCoreLibrary::GetModifierNameByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 126 · prototype

```
bool UActorModifierCoreLibrary::GetModifierNameByClass(TSubclassOf<UActorModifierCoreBase> InModifierClass,FName & OutModifierName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828074)

Комментарий исходника

```
Retrieves the modifier name from a modifier class
@param InModifierClass The modifier class to resolve the name from
@param OutModifierName [Out] The modifier name
@return true when a valid name is returned
```

<a id="sym-828447"></a>

## UActorModifierCoreLibrary::GetModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 135 · prototype

```
bool UActorModifierCoreLibrary::GetModifierCategory(const UActorModifierCoreBase * InModifier,FName & OutModifierCategory)
```

[Разбор связанной реализации](symbols-0829.md#sym-828075)

Комментарий исходника

```
Retrieves the modifier category of an existing modifier
@param InModifier The modifier to read from
@param OutModifierCategory [Out] The modifier category
@return true when a valid category is returned
```

<a id="sym-828448"></a>

## UActorModifierCoreLibrary::GetModifierCategoryByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 144 · prototype

```
bool UActorModifierCoreLibrary::GetModifierCategoryByClass(TSubclassOf<UActorModifierCoreBase> InModifierClass,FName & OutModifierCategory)
```

[Разбор связанной реализации](symbols-0829.md#sym-828076)

Комментарий исходника

```
Retrieves the modifier category from a modifier class
@param InModifierClass The modifier class to resolve the category from
@param OutModifierCategory [Out] The modifier category
@return true when a valid category is returned
```

<a id="sym-828449"></a>

## UActorModifierCoreLibrary::GetModifierCategories

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 152 · prototype

```
bool UActorModifierCoreLibrary::GetModifierCategories(TSet<FName> & OutModifierCategories)
```

[Разбор связанной реализации](symbols-0829.md#sym-828077)

Комментарий исходника

```
Retrieves the modifier categories available
@param OutModifierCategories [Out] The modifier categories registered
@return true when the operation was successful
```

<a id="sym-828450"></a>

## UActorModifierCoreLibrary::GetModifiersByCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 161 · prototype

```
bool UActorModifierCoreLibrary::GetModifiersByCategory(FName InCategory,TSet<TSubclassOf<UActorModifierCoreBase>> & OutSupportedModifierClasses)
```

[Разбор связанной реализации](symbols-0829.md#sym-828078)

Комментарий исходника

```
Retrieves the modifiers classes by a category
@param InCategory The modifier category to match
@param OutSupportedModifierClasses [Out] The modifier classes that match the category
@return true when the operation was successful
```

<a id="sym-828451"></a>

## UActorModifierCoreLibrary::GetModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 170 · prototype

```
bool UActorModifierCoreLibrary::GetModifierClass(FName InModifierName,TSubclassOf<UActorModifierCoreBase> & OutModifierClass)
```

[Разбор связанной реализации](symbols-0829.md#sym-828079)

Комментарий исходника

```
Retrieves the modifier class from a modifier name
@param InModifierName The modifier name to resolve
@param OutModifierClass [Out] The modifier class that matches the name
@return true when the operation was successful
```

<a id="sym-828452"></a>

## UActorModifierCoreLibrary::GetStackModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 179 · prototype

```
bool UActorModifierCoreLibrary::GetStackModifiers(const UActorModifierCoreStack * InModifierStack,TArray<UActorModifierCoreBase * > & OutModifiers)
```

[Разбор связанной реализации](symbols-0829.md#sym-828080)

Комментарий исходника

```
Retrieves all modifiers from a modifier stack
@param InModifierStack The modifier stack to read from
@param OutModifiers [Out] The modifiers contained within the stack
@return true when the operation was successful
```

<a id="sym-828453"></a>

## UActorModifierCoreLibrary::GetDependentModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 188 · prototype

```
bool UActorModifierCoreLibrary::GetDependentModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutModifiers)
```

[Разбор связанной реализации](symbols-0829.md#sym-828081)

Комментарий исходника

```
Retrieves all modifiers found after this one that depends on this modifier
@param InModifier The modifier that is required by others
@param OutModifiers [Out] The dependent modifiers that required the modifier
@return true when the operation was successful
```

<a id="sym-828454"></a>

## UActorModifierCoreLibrary::GetRequiredModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 197 · prototype

```
bool UActorModifierCoreLibrary::GetRequiredModifiers(UActorModifierCoreBase * InModifier,TSet<UActorModifierCoreBase * > & OutModifiers)
```

[Разбор связанной реализации](symbols-0829.md#sym-828082)

Комментарий исходника

```
Retrieves all modifiers found before this one that are required for this modifier
@param InModifier The modifier that requires other modifiers
@param OutModifiers [Out] The required modifiers to use the modifier
@return true when the operation was successful
```

<a id="sym-828455"></a>

## UActorModifierCoreLibrary::FindModifierByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 206 · prototype

```
UActorModifierCoreBase * UActorModifierCoreLibrary::FindModifierByClass(UActorModifierCoreStack * InModifierStack,TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

[Разбор связанной реализации](symbols-0829.md#sym-828083)

Комментарий исходника

```
Returns the first modifier of a specified class in the stack
@param InModifierStack The modifier stack to search
@param InModifierClass The class of the modifier to look for
@return the modifier of the specified class, if any.
```

<a id="sym-828456"></a>

## UActorModifierCoreLibrary::FindModifierByName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 215 · prototype

```
UActorModifierCoreBase * UActorModifierCoreLibrary::FindModifierByName(const UActorModifierCoreStack * InModifierStack,FName InModifierName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828084)

Комментарий исходника

```
Returns the first modifier with specified name in the stack
@param InModifierStack The modifier stack to search
@param InModifierName The name of the modifier to look for
@return the modifier with specified name, if any.
```

<a id="sym-828457"></a>

## UActorModifierCoreLibrary::FindModifiersByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 224 · prototype

```
TArray<UActorModifierCoreBase * > UActorModifierCoreLibrary::FindModifiersByClass(UActorModifierCoreStack * InModifierStack,TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

[Разбор связанной реализации](symbols-0829.md#sym-828085)

Комментарий исходника

```
Finds all modifiers with specified class in the stack
@param InModifierStack The modifier stack to search
@param InModifierClass The class of the modifier to look for
@return the modifiers with specified class, if any.
```

<a id="sym-828458"></a>

## UActorModifierCoreLibrary::FindModifiersByName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 233 · prototype

```
TArray<UActorModifierCoreBase * > UActorModifierCoreLibrary::FindModifiersByName(UActorModifierCoreStack * InModifierStack,FName InModifierName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828086)

Комментарий исходника

```
Finds all modifiers with specified class in the stack
@param InModifierStack The modifier stack to search
@param InModifierName The name of the modifier to look for
@return the modifiers with specified name, if any.
```

<a id="sym-828459"></a>

## UActorModifierCoreLibrary::ContainsModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 242 · prototype

```
bool UActorModifierCoreLibrary::ContainsModifier(UActorModifierCoreStack * InModifierStack,UActorModifierCoreBase * InModifier)
```

[Разбор связанной реализации](symbols-0829.md#sym-828087)

Комментарий исходника

```
Checks if a modifier is contained in the stack
@param InModifierStack The modifier stack to search
@param InModifier The modifier to look for
@return true if the modifier is contained within that stack
```

<a id="sym-828460"></a>

## UActorModifierCoreLibrary::GetSupportedModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 253 · prototype

```
bool UActorModifierCoreLibrary::GetSupportedModifiers(AActor * InActor,TSet<TSubclassOf<UActorModifierCoreBase>> & OutSupportedModifierClasses,EActorModifierCoreStackPosition InContextPosition=EActorModifierCoreStackPosition::Before,UActorModifierCoreBase * InContextModifier=nullptr)
```

[Разбор связанной реализации](symbols-0829.md#sym-828088)

Комментарий исходника

```
Gets all modifier classes supported by this actor at a specific position
@param InActor The actor to check for compatibility
@param OutSupportedModifierClasses [Out] The modifier classes available
@param InContextPosition The context position to insert the modifier
@param InContextModifier The context modifier for insertion
@return true when the operation was successful
```

<a id="sym-828461"></a>

## UActorModifierCoreLibrary::GetAvailableModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 261 · prototype

```
bool UActorModifierCoreLibrary::GetAvailableModifiers(TSet<TSubclassOf<UActorModifierCoreBase>> & OutAvailableModifierClasses)
```

[Разбор связанной реализации](symbols-0829.md#sym-828089)

Комментарий исходника

```
Gets all available modifier classes registered
@param OutAvailableModifierClasses [Out] The modifier classes registered and available to use
@return true when the operation was successful
```

<a id="sym-828462"></a>

## UActorModifierCoreLibrary::SetModifierMetadataName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 270 · prototype

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataName(FActorModifierCoreMetadata & InMetadata,FName InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828090)

Комментарий исходника

```
Sets the modifier metadata name
@param InMetadata The modifier metadata to use
@param InName The modifier name to set
@return The modifier metadata to chain operations
```

<a id="sym-828463"></a>

## UActorModifierCoreLibrary::SetModifierMetadataCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 279 · prototype

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataCategory(FActorModifierCoreMetadata & InMetadata,FName InCategory)
```

[Разбор связанной реализации](symbols-0829.md#sym-828091)

Комментарий исходника

```
Sets the modifier metadata category
@param InMetadata The modifier metadata to use
@param InCategory The modifier category to set
@return The modifier metadata to chain operations
```

<a id="sym-828464"></a>

## UActorModifierCoreLibrary::SetModifierMetadataDisplayName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 288 · prototype

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataDisplayName(FActorModifierCoreMetadata & InMetadata,const FText & InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828092)

Комментарий исходника

```
Sets the modifier metadata display name (EDITOR-ONLY)
@param InMetadata The modifier metadata to use
@param InName The modifier name to set
@return The modifier metadata to chain operations
```

<a id="sym-828465"></a>

## UActorModifierCoreLibrary::SetModifierMetadataColor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 296 · prototype

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataColor(FActorModifierCoreMetadata & InMetadata,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828093)

Комментарий исходника

```
Sets the modifier metadata color (EDITOR-ONLY)
@param InMetadata The modifier metadata to use
@param InColor The modifier color to set
@return The modifier metadata to chain operations
```

<a id="sym-828466"></a>

## UActorModifierCoreLibrary::SetModifierMetadataDescription

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 305 · prototype

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataDescription(FActorModifierCoreMetadata & InMetadata,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0829.md#sym-828094)

Комментарий исходника

```
Sets the modifier metadata description (EDITOR-ONLY)
@param InMetadata The modifier metadata to use
@param InDescription The modifier description to set
@return The modifier metadata to chain operations
```

<a id="sym-828467"></a>

## UActorModifierCoreLibrary::AddModifierMetadataDependency

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 314 · prototype

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::AddModifierMetadataDependency(FActorModifierCoreMetadata & InMetadata,TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

[Разбор связанной реализации](symbols-0829.md#sym-828095)

Комментарий исходника

```
Adds a modifier metadata dependency for this modifier
@param InMetadata The modifier metadata to use
@param InModifierClass The modifier dependency to add
@return The modifier metadata to chain operations
```

<a id="sym-828468"></a>

## UActorModifierCoreLibrary::SetModifierMetadataCompatibilityRule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreLibrary.h, строка 323 · prototype

```
FActorModifierCoreMetadata & UActorModifierCoreLibrary::SetModifierMetadataCompatibilityRule(FActorModifierCoreMetadata & InMetadata,const FModifierCompatibilityRule & InDelegate)
```

[Разбор связанной реализации](symbols-0829.md#sym-828096)

Комментарий исходника

```
Sets the modifier metadata compatibility rule
@param InMetadata The modifier metadata to use
@param InDelegate The modifier rule to set
@return The modifier metadata to chain operations
```

<a id="sym-828469"></a>

## UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreUtilities.h, строка 10 · prototype

```
UActorModifierCoreBase * UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(const AActor * InStartActor,const TSubclassOf<UActorModifierCoreBase> & InModifierClass)
```

[Разбор связанной реализации](symbols-0829.md#sym-828097)

Комментарий исходника

```
Climbs up the attachment tree to find a modifier with a specific class
```

<a id="sym-828470"></a>

## UE::ActorModifierCore::Utilities::GetActorNameSafe

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Modifiers/Utilities/ActorModifierCoreUtilities.h, строка 13 · prototype

```
FString UE::ActorModifierCore::Utilities::GetActorNameSafe(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828098)

Комментарий исходника

```
Safely gets the actor label or name (if label is empty), returning an empty string if actor is null
```

<a id="sym-828471"></a>

## UActorModifierCoreSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 34 · function

```
UActorModifierCoreSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnModifierClassRegistered,const FActorModifierCoreMetadata &)
```

Границы Ctags · строки 34–41

```
40 Возвращает OnModifierClassRegisteredDelegate
```

<a id="sym-828472"></a>

## UActorModifierCoreSubsystem::OnModifierClassUnregistered

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 43 · function

```
FOnModifierClassRegistered::RegistrationType & UActorModifierCoreSubsystem::OnModifierClassUnregistered()
```

Границы Ctags · строки 43–46

```
45 Возвращает OnModifierClassUnregisteredDelegate
```

<a id="sym-828473"></a>

## UActorModifierCoreSubsystem::OnModifierReplaced

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 48 · function

```
FOnModifierReplaced::RegistrationType & UActorModifierCoreSubsystem::OnModifierReplaced()
```

Границы Ctags · строки 48–51

```
50 Возвращает OnModifierReplacedDelegate
```

<a id="sym-828474"></a>

## UActorModifierCoreSubsystem::Get

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 53 · prototype

```
UActorModifierCoreSubsystem * UActorModifierCoreSubsystem::Get()
```

[Разбор связанной реализации](symbols-0829.md#sym-828101)

<a id="sym-828475"></a>

## UActorModifierCoreSubsystem::GetModifierTicker

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 56 · prototype

```
FTSTicker & UActorModifierCoreSubsystem::GetModifierTicker()
```

[Разбор связанной реализации](symbols-0829.md#sym-828102)

Комментарий исходника

```
Gets the ticker for modifiers to use instead of CoreTicker
```

<a id="sym-828476"></a>

## UActorModifierCoreSubsystem::UActorModifierCoreSubsystem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 58 · prototype

```
UActorModifierCoreSubsystem::UActorModifierCoreSubsystem()
```

[Разбор связанной реализации](symbols-0829.md#sym-828100)

<a id="sym-828477"></a>

## UActorModifierCoreSubsystem::RegisterModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 61 · prototype

```
bool UActorModifierCoreSubsystem::RegisterModifierClass(const UClass * InModifierClass,bool bInOverrideIfExists=false)
```

[Разбор связанной реализации](symbols-0829.md#sym-828106)

Комментарий исходника

```
Register a modifier class or override an already existing one
```

<a id="sym-828478"></a>

## UActorModifierCoreSubsystem::UnregisterModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 62 · prototype

```
bool UActorModifierCoreSubsystem::UnregisterModifierClass(const FName & InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828107)

<a id="sym-828479"></a>

## UActorModifierCoreSubsystem::UnregisterModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 63 · prototype

```
bool UActorModifierCoreSubsystem::UnregisterModifierClass(const UClass * InModifierClass)
```

[Разбор связанной реализации](symbols-0829.md#sym-828108)

<a id="sym-828480"></a>

## UActorModifierCoreSubsystem::IsRegisteredModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 64 · prototype

```
bool UActorModifierCoreSubsystem::IsRegisteredModifierClass(const FName & InName) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828109)

<a id="sym-828481"></a>

## UActorModifierCoreSubsystem::IsRegisteredModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 65 · prototype

```
bool UActorModifierCoreSubsystem::IsRegisteredModifierClass(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828110)

<a id="sym-828482"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifierName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 68 · prototype

```
FName UActorModifierCoreSubsystem::GetRegisteredModifierName(const UClass * InModifierClass) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828111)

Комментарий исходника

```
Return the modifier name or none from the modifier class provided
```

<a id="sym-828483"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifierClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 71 · prototype

```
TSubclassOf<UActorModifierCoreBase> UActorModifierCoreSubsystem::GetRegisteredModifierClass(FName InModifierName) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828112)

Комментарий исходника

```
Return the modifier class from the modifier name provided
```

<a id="sym-828484"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifierClasses

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 74 · prototype

```
TSet<TSubclassOf<UActorModifierCoreBase>> UActorModifierCoreSubsystem::GetRegisteredModifierClasses() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828113)

Комментарий исходника

```
Return a set of class for all modifiers registered
```

<a id="sym-828485"></a>

## UActorModifierCoreSubsystem::GetRegisteredModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 77 · prototype

```
TSet<FName> UActorModifierCoreSubsystem::GetRegisteredModifiers() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828114)

Комментарий исходника

```
Returns the name of modifiers that are currently registered
```

<a id="sym-828486"></a>

## UActorModifierCoreSubsystem::GetAllowedModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 80 · prototype

```
TSet<FName> UActorModifierCoreSubsystem::GetAllowedModifiers(AActor * InActor,UActorModifierCoreBase * InContextModifier=nullptr,EActorModifierCoreStackPosition InContextPosition=EActorModifierCoreStackPosition::Before) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828115)

Комментарий исходника

```
Returns the modifiers names that are allowed for specific actor/stack and before another modifier
```

<a id="sym-828487"></a>

## UActorModifierCoreSubsystem::GetCategoryModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 83 · prototype

```
TSet<FName> UActorModifierCoreSubsystem::GetCategoryModifiers(const FName & InCategory) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828119)

Комментарий исходника

```
Returns the modifiers name that match a specific category
```

<a id="sym-828488"></a>

## UActorModifierCoreSubsystem::GetModifierCategories

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 86 · prototype

```
TSet<FName> UActorModifierCoreSubsystem::GetModifierCategories() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828120)

Комментарий исходника

```
Returns the categories for all registered modifiers
```

<a id="sym-828489"></a>

## UActorModifierCoreSubsystem::GetModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 89 · prototype

```
FName UActorModifierCoreSubsystem::GetModifierCategory(const FName & InModifier) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828121)

Комментарий исходника

```
Returns the category this modifier is in
```

<a id="sym-828490"></a>

## UActorModifierCoreSubsystem::GetHiddenModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 93 · prototype

```
TSet<FName> UActorModifierCoreSubsystem::GetHiddenModifiers() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828122)

Комментарий исходника

```
Returns the modifiers hidden to the user
```

<a id="sym-828491"></a>

## UActorModifierCoreSubsystem::GetAllowedMoveModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 97 · prototype

```
TArray<UActorModifierCoreBase * > UActorModifierCoreSubsystem::GetAllowedMoveModifiers(UActorModifierCoreBase * InMoveModifier) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828123)

Комментарий исходника

```
Returns modifiers from the stack where we can move the provided modifier, required and dependent modifiers from this MoveModifier will not appear in the list
```

<a id="sym-828492"></a>

## UActorModifierCoreSubsystem::GetActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 100 · prototype

```
UActorModifierCoreStack * UActorModifierCoreSubsystem::GetActorModifierStack(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828147)

Комментарий исходника

```
This is the correct way to retrieve a modifier stack for a specific actor if it has one
```

<a id="sym-828493"></a>

## UActorModifierCoreSubsystem::AddActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 103 · prototype

```
UActorModifierCoreStack * UActorModifierCoreSubsystem::AddActorModifierStack(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828148)

Комментарий исходника

```
This is the correct way to add modifier component to a specific actor if it has none
```

<a id="sym-828494"></a>

## UActorModifierCoreSubsystem::GetModifierStackActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 106 · prototype

```
const AActor * UActorModifierCoreSubsystem::GetModifierStackActor(const UActorModifierCoreStack * InStack) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828149)

Комментарий исходника

```
Return the actor this stack is linked to
```

<a id="sym-828495"></a>

## UActorModifierCoreSubsystem::ForEachModifierMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 109 · prototype

```
bool UActorModifierCoreSubsystem::ForEachModifierMetadata(TFunctionRef<bool (const FActorModifierCoreMetadata &)> InProcessFunction) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828150)

Комментарий исходника

```
Loops through each registered modifier metadata, only used to read
```

<a id="sym-828496"></a>

## UActorModifierCoreSubsystem::ProcessModifierMetadata

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 112 · prototype

```
bool UActorModifierCoreSubsystem::ProcessModifierMetadata(const FName & InName,TFunctionRef<bool (const FActorModifierCoreMetadata &)> InProcessFunction) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828151)

Комментарий исходника

```
Process this on matching registered metadata, only used to read
```

<a id="sym-828497"></a>

## UActorModifierCoreSubsystem::GetModifierSharedObject

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 115 · prototype

```
UActorModifierCoreSharedObject * UActorModifierCoreSubsystem::GetModifierSharedObject(ULevel * InLevel,TSubclassOf<UActorModifierCoreSharedObject> InClass,bool bInCreateIfNone=false) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828152)

Комментарий исходника

```
Get modifier shared object from a specific level and class, only one or none can exists per level
```

<a id="sym-828498"></a>

## UActorModifierCoreSubsystem::EnableModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 118 · prototype

```
bool UActorModifierCoreSubsystem::EnableModifiers(const TSet<UActorModifierCoreBase * > & InModifiers,bool bInEnabled,bool bInShouldTransact=false) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828153)

Комментарий исходника

```
Enable or disable modifiers, will update the original array and perform a transaction if wanted
```

<a id="sym-828499"></a>

## UActorModifierCoreSubsystem::AddActorsModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 121 · prototype

```
TArray<UActorModifierCoreBase * > UActorModifierCoreSubsystem::AddActorsModifiers(const TSet<AActor * > & InActors,FActorModifierCoreStackInsertOp & InAddOp) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828160)

Комментарий исходника

```
Add a modifier to actors, adds a stack automatically if none is found, will update the original array and perform a transaction if wanted
```

<a id="sym-828500"></a>

## UActorModifierCoreSubsystem::RemoveActorsModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 124 · prototype

```
bool UActorModifierCoreSubsystem::RemoveActorsModifiers(const TSet<AActor * > & InActors,bool bInShouldTransact=false) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828159)

Комментарий исходника

```
Remove all modifiers from actors, will update the original array and perform a transaction if wanted
```

<a id="sym-828501"></a>

## UActorModifierCoreSubsystem::RemoveModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 127 · prototype

```
bool UActorModifierCoreSubsystem::RemoveModifiers(const TSet<UActorModifierCoreBase * > & InModifiers,FActorModifierCoreStackRemoveOp & InRemoveOp) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828154)

Комментарий исходника

```
Remove modifiers from different actors or stacks, will update the original array and perform a transaction if wanted
```

<a id="sym-828502"></a>

## UActorModifierCoreSubsystem::RemoveModifierStacks

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 130 · prototype

```
bool UActorModifierCoreSubsystem::RemoveModifierStacks(const TSet<UActorModifierCoreStack * > & InStacks,bool bInShouldTransact=false) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828158)

Комментарий исходника

```
Removes modifier components and modifier stacks
```

<a id="sym-828503"></a>

## UActorModifierCoreSubsystem::InsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 133 · prototype

```
UActorModifierCoreBase * UActorModifierCoreSubsystem::InsertModifier(UActorModifierCoreStack * InStack,FActorModifierCoreStackInsertOp & InInsertOp) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828161)

Комментарий исходника

```
Insert a modifier in a stack before or after another modifier, will perform a transaction if wanted
```

<a id="sym-828504"></a>

## UActorModifierCoreSubsystem::MoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 136 · prototype

```
bool UActorModifierCoreSubsystem::MoveModifier(UActorModifierCoreStack * InStack,FActorModifierCoreStackMoveOp & InMoveOp) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828162)

Комментарий исходника

```
Moves a modifier in a stack before or after another modifier, will perform a transaction if wanted
```

<a id="sym-828505"></a>

## UActorModifierCoreSubsystem::MoveModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 139 · prototype

```
bool UActorModifierCoreSubsystem::MoveModifiers(const TArray<UActorModifierCoreBase * > & InModifiers,UActorModifierCoreStack * InStack,FActorModifierCoreStackMoveOp & InMoveOp) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828134)

Комментарий исходника

```
Move modifiers to a specific target modifier position, will perform menu action transaction if wanted
```

<a id="sym-828506"></a>

## UActorModifierCoreSubsystem::CloneModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 142 · prototype

```
TArray<UActorModifierCoreBase * > UActorModifierCoreSubsystem::CloneModifiers(const TArray<UActorModifierCoreBase * > & InModifiers,UActorModifierCoreStack * InStack,FActorModifierCoreStackCloneOp & InCloneOp) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828136)

Комментарий исходника

```
Clone modifiers to a specific target modifier position, will perform menu action transaction if wanted
```

<a id="sym-828507"></a>

## UActorModifierCoreSubsystem::GetSortedModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 145 · prototype

```
void UActorModifierCoreSubsystem::GetSortedModifiers(const TSet<UActorModifierCoreBase * > & InModifiers,AActor * InTargetActor,UActorModifierCoreBase * InTargetModifier,EActorModifierCoreStackPosition InPosition,TArray<UActorModifierCoreBase * > & OutMoveModifiers,TArray<UActorModifierCoreBase * > & OutCloneModifiers) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828125)

Комментарий исходника

```
Get order dependent modifiers in the correct order for stack operations
```

<a id="sym-828508"></a>

## UActorModifierCoreSubsystem::GetTickableTickType

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 167 · prototype

```
ETickableTickType UActorModifierCoreSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828130)

Комментарий исходника

```
~ Begin FTickableObjectBase
```

<a id="sym-828509"></a>

## UActorModifierCoreSubsystem::IsTickableInEditor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 168 · prototype

```
bool UActorModifierCoreSubsystem::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828131)

<a id="sym-828510"></a>

## UActorModifierCoreSubsystem::Tick

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 169 · prototype

```
void UActorModifierCoreSubsystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0829.md#sym-828132)

<a id="sym-828511"></a>

## UActorModifierCoreSubsystem::GetStatId

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 170 · prototype

```
TStatId UActorModifierCoreSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828133)

<a id="sym-828512"></a>

## UActorModifierCoreSubsystem::Initialize

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 174 · prototype

```
void UActorModifierCoreSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0829.md#sym-828103)

Комментарий исходника

```
~ Begin UEngineSubsystem
```

<a id="sym-828513"></a>

## UActorModifierCoreSubsystem::Deinitialize

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 175 · prototype

```
void UActorModifierCoreSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0829.md#sym-828104)

<a id="sym-828514"></a>

## UActorModifierCoreSubsystem::OnInsertModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 178 · prototype

```
void UActorModifierCoreSubsystem::OnInsertModifier(const FActorModifierCoreStackInsertOp & InInsertOp) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828105)

<a id="sym-828515"></a>

## UActorModifierCoreSubsystem::RegisterActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 181 · prototype

```
bool UActorModifierCoreSubsystem::RegisterActorModifierStack(UActorModifierCoreStack * InStack)
```

[Разбор связанной реализации](symbols-0829.md#sym-828142)

Комментарий исходника

```
Register a root actor stack to query this actor stack from everywhere, is called automatically at creation or deserialization by stack
```

<a id="sym-828516"></a>

## UActorModifierCoreSubsystem::UnregisterActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 184 · prototype

```
bool UActorModifierCoreSubsystem::UnregisterActorModifierStack(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0829.md#sym-828143)

Комментарий исходника

```
Unregister a root stack by providing the actor it is attached to
```

<a id="sym-828517"></a>

## UActorModifierCoreSubsystem::UnregisterActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 187 · prototype

```
bool UActorModifierCoreSubsystem::UnregisterActorModifierStack(const UActorModifierCoreStack * InStack)
```

[Разбор связанной реализации](symbols-0829.md#sym-828144)

Комментарий исходника

```
Unregister a root stack from an actor by providing the stack itself
```

<a id="sym-828518"></a>

## UActorModifierCoreSubsystem::IsRegisteredActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 190 · prototype

```
bool UActorModifierCoreSubsystem::IsRegisteredActorModifierStack(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828145)

Комментарий исходника

```
Do we have a root modifier stack for this actor
```

<a id="sym-828519"></a>

## UActorModifierCoreSubsystem::IsRegisteredActorModifierStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 193 · prototype

```
bool UActorModifierCoreSubsystem::IsRegisteredActorModifierStack(const UActorModifierCoreStack * InStack) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828146)

Комментарий исходника

```
Do we have a registered root stack
```

<a id="sym-828520"></a>

## UActorModifierCoreSubsystem::ValidateModifierCreation

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 196 · prototype

```
bool UActorModifierCoreSubsystem::ValidateModifierCreation(const FName & InName,const UActorModifierCoreStack * InStack,FText & OutFailReason,UActorModifierCoreBase * InBeforeModifier=nullptr) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828138)

Комментарий исходника

```
Checks whether we can add a modifier to the stack
```

<a id="sym-828521"></a>

## UActorModifierCoreSubsystem::CreateModifierInstance

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 199 · prototype

```
UActorModifierCoreBase * UActorModifierCoreSubsystem::CreateModifierInstance(const FName & InName,UActorModifierCoreStack * InStack,FText & OutFailReason,UActorModifierCoreBase * InBeforeModifier=nullptr) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828140)

Комментарий исходника

```
Creates a modifier based on a name and a stack, should be called by the stack itself
```

<a id="sym-828522"></a>

## UActorModifierCoreSubsystem::BuildModifierDependencies

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 202 · prototype

```
bool UActorModifierCoreSubsystem::BuildModifierDependencies(const FName & InName,TArray<FName> & OutBeforeModifiers) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828141)

Комментарий исходника

```
Builds a modifier dependency list, does not make additional checks
```

<a id="sym-828523"></a>

## UActorModifierCoreSubsystem::ScanForModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 205 · prototype

```
void UActorModifierCoreSubsystem::ScanForModifiers()
```

[Разбор связанной реализации](symbols-0829.md#sym-828166)

Комментарий исходника

```
Done only once at subsystem initialization
```

<a id="sym-828524"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryFilesLoaded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 207 · prototype

```
void UActorModifierCoreSubsystem::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-0829.md#sym-828167)

<a id="sym-828525"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryAssetAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 208 · prototype

```
void UActorModifierCoreSubsystem::OnAssetRegistryAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828168)

<a id="sym-828526"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryAssetUpdated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 209 · prototype

```
void UActorModifierCoreSubsystem::OnAssetRegistryAssetUpdated(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828169)

<a id="sym-828527"></a>

## UActorModifierCoreSubsystem::OnAssetRegistryAssetRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 210 · prototype

```
void UActorModifierCoreSubsystem::OnAssetRegistryAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828170)

<a id="sym-828528"></a>

## UActorModifierCoreSubsystem::OnBlueprintObjectsReplaced

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 212 · prototype

```
void UActorModifierCoreSubsystem::OnBlueprintObjectsReplaced(const TMap<UObject *,UObject * > & InReplacements)
```

[Разбор связанной реализации](symbols-0829.md#sym-828171)

<a id="sym-828529"></a>

## UActorModifierCoreSubsystem::RegisterModifierAsset

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 214 · prototype

```
void UActorModifierCoreSubsystem::RegisterModifierAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828172)

<a id="sym-828530"></a>

## UActorModifierCoreSubsystem::UnregisterModifierAsset

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 215 · prototype

```
void UActorModifierCoreSubsystem::UnregisterModifierAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828173)

<a id="sym-828531"></a>

## UActorModifierCoreSubsystem::RegisterModifierSharedProvider

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 218 · prototype

```
bool UActorModifierCoreSubsystem::RegisterModifierSharedProvider(AActorModifierCoreSharedActor * InSharedActor) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828164)

Комментарий исходника

```
Registers a modifier shared provider actor for a world
```

<a id="sym-828532"></a>

## UActorModifierCoreSubsystem::UnregisterModifierSharedProvider

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 221 · prototype

```
bool UActorModifierCoreSubsystem::UnregisterModifierSharedProvider(const AActor * InSharedActor) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828165)

Комментарий исходника

```
Unregisters a modifier shared provider actor for a world
```

<a id="sym-828533"></a>

## UActorModifierCoreSubsystem::GetModifierSharedProvider

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/Public/Subsystems/ActorModifierCoreSubsystem.h, строка 224 · prototype

```
AActorModifierCoreSharedActor * UActorModifierCoreSubsystem::GetModifierSharedProvider(ULevel * InLevel,bool bInSpawnIfNotFound=true) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828163)

Комментарий исходника

```
Gets a modifier shared provider for a world, creates one if none is found
```

<a id="sym-828534"></a>

## UActorModifierCoreBlueprint::GetBlueprintClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreBlueprint/Private/ActorModifierCoreBlueprint.cpp, строка 8 · function

```
UClass * UActorModifierCoreBlueprint::GetBlueprintClass() const
```

Возвращает результат UActorModifierCoreGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает UActorModifierCoreGeneratedClass::StaticClass()
```

<a id="sym-828535"></a>

## UActorModifierCoreBlueprint::GetReparentingRules

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreBlueprint/Private/ActorModifierCoreBlueprint.cpp, строка 13 · function

```
void UActorModifierCoreBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

AST · строки 13–16

```
15 Вызывает OutAllowedChildrenOfClasses.Add(UActorModifierCoreGeneratedClass::StaticClass())
```

<a id="sym-828536"></a>

## UActorModifierCoreBlueprint::SupportedByDefaultBlueprintFactory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreBlueprint/Private/ActorModifierCoreBlueprint.cpp, строка 18 · function

```
bool UActorModifierCoreBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–21

```
20 Возвращает false
```

<a id="sym-828537"></a>

## UActorModifierCoreBlueprint::GetBlueprintClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreBlueprint/Public/ActorModifierCoreBlueprint.h, строка 18 · prototype

```
UClass * UActorModifierCoreBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828534)

<a id="sym-828538"></a>

## UActorModifierCoreBlueprint::GetReparentingRules

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreBlueprint/Public/ActorModifierCoreBlueprint.h, строка 19 · prototype

```
void UActorModifierCoreBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828535)

<a id="sym-828539"></a>

## UActorModifierCoreBlueprint::SupportedByDefaultBlueprintFactory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreBlueprint/Public/ActorModifierCoreBlueprint.h, строка 20 · prototype

```
bool UActorModifierCoreBlueprint::SupportedByDefaultBlueprintFactory() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828536)

<a id="sym-828540"></a>

## FActorModifierCoreEditorModule::StartupModule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.cpp, строка 13 · function

```
void FActorModifierCoreEditorModule::StartupModule()
```

AST · строки 13–17

```
15 Вызывает RegisterDetailCustomizations()
16 Вызывает RegisterBlueprintCustomizations()
```

<a id="sym-828541"></a>

## FActorModifierCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.cpp, строка 19 · function

```
void FActorModifierCoreEditorModule::ShutdownModule()
```

AST · строки 19–25

```
21 Если (UObjectInitialized() && !IsEngineExitRequested())
23   Вызывает UnregisterDetailCustomizations()
```

<a id="sym-828542"></a>

## FActorModifierCoreEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.cpp, строка 27 · function

```
void FActorModifierCoreEditorModule::RegisterDetailCustomizations()
```

AST · строки 27–34

```
30 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
32 Вызывает PropertyModule.RegisterCustomClassLayout(CustomizationNames.Add_GetRef(UActorModifierCoreStack::StaticClass()->GetFName()) , FOnGetDetailCustomizationInstance::CreateStatic(&FActorModifierCoreEditorDetailCustomization::MakeInstance))
```

<a id="sym-828543"></a>

## FActorModifierCoreEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.cpp, строка 36 · function

```
void FActorModifierCoreEditorModule::UnregisterDetailCustomizations()
```

AST · строки 36–48

```
39 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
41   Перебор — for (const FName CustomizationName : CustomizationNames)
43     Вызывает PropertyModule->UnregisterCustomClassLayout(CustomizationName)
46   Вызывает CustomizationNames.Empty()
```

<a id="sym-828544"></a>

## FActorModifierCoreEditorModule::RegisterBlueprintCustomizations

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.cpp, строка 50 · function

```
void FActorModifierCoreEditorModule::RegisterBlueprintCustomizations()
```

AST · строки 50–54

```
52 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
53 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UActorModifierCoreBlueprintBase::StaticClass(), UActorModifierCoreBlueprint::StaticClass())
```

<a id="sym-828545"></a>

## FActorModifierCoreEditorModule::StartupModule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.h, строка 13 · prototype

```
void FActorModifierCoreEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0829.md#sym-828540)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-828546"></a>

## FActorModifierCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.h, строка 14 · prototype

```
void FActorModifierCoreEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0829.md#sym-828541)

<a id="sym-828547"></a>

## FActorModifierCoreEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.h, строка 18 · prototype

```
void FActorModifierCoreEditorModule::RegisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0829.md#sym-828542)

<a id="sym-828548"></a>

## FActorModifierCoreEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.h, строка 19 · prototype

```
void FActorModifierCoreEditorModule::UnregisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0829.md#sym-828543)

<a id="sym-828549"></a>

## FActorModifierCoreEditorModule::RegisterBlueprintCustomizations

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorModule.h, строка 21 · prototype

```
void FActorModifierCoreEditorModule::RegisterBlueprintCustomizations()
```

[Разбор связанной реализации](symbols-0829.md#sym-828544)

<a id="sym-828550"></a>

## FActorModifierCoreEditorStyle::FActorModifierCoreEditorStyle

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorStyle.cpp, строка 11 · function

```
FActorModifierCoreEditorStyle::FActorModifierCoreEditorStyle()
```

AST · строки 11–30

```
12 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
14 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
16 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
18 Вызывает check(Plugin.IsValid())
20 Записывает в ContentRootDir значение FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"))
23 Вызывает Set("ClassIcon.ActorModifierCoreBase", new IMAGE_BRUSH_SVG("Icons/BaseModifier", Icon16x16))
24 Вызывает Set("ClassIcon.ActorModifierCoreComponent", new IMAGE_BRUSH_SVG("Icons/BaseModifier", Icon16x16))
25 Вызывает Set("ClassIcon.ActorModifierCoreEditorStackCustomization", new IMAGE_BRUSH_SVG("Icons/BaseModifier", Icon16x16))
26 Вызывает Set("Profiling", new IMAGE_BRUSH_SVG("Icons/Profiling", Icon16x16))
27 Вызывает Set("FreezeStack", new IMAGE_BRUSH("Icons/FreezeStack", Icon16x16))
29 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-828551"></a>

## FActorModifierCoreEditorStyle::~FActorModifierCoreEditorStyle

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorStyle.cpp, строка 32 · function

```
FActorModifierCoreEditorStyle::~FActorModifierCoreEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-828552"></a>

## FActorModifierCoreEditorStyle::FActorModifierCoreEditorStyle

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorStyle.h, строка 10 · prototype

```
FActorModifierCoreEditorStyle::FActorModifierCoreEditorStyle()
```

[Разбор связанной реализации](symbols-0829.md#sym-828550)

<a id="sym-828553"></a>

## FActorModifierCoreEditorStyle::Get

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/ActorModifierCoreEditorStyle.h, строка 14 · function

```
FActorModifierCoreEditorStyle & FActorModifierCoreEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FActorModifierCoreEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-828554"></a>

## UE::ActorModifierCoreEditor::OnExtendAddModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 15 · function

```
void UE::ActorModifierCoreEditor::OnExtendAddModifierMenu(UToolMenu * InAddToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 15–88

```
17 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
18 Объявляет — const UActorModifierCoreEditorSubsystem* ModifierEditorSubsystem = UActorModifierCoreEditorSubsystem::Get();
20 Если (!ModifierSubsystem || !ModifierEditorSubsystem || !InAddToolMenu)
24   Завершает вызов без значения
27 Объявляет — TSet<FName> ShowModifiers = ModifierSubsystem->GetRegisteredModifiers();
28 Записывает в ShowModifiers значение ShowModifiers.Difference(ModifierSubsystem->GetHiddenModifiers())
29 Перебор — for (AActor* Actor : InData.Context.GetContextActors())
31   Записывает в ShowModifiers значение ShowModifiers.Intersect(ModifierSubsystem->GetAllowedModifiers(Actor))
34 Если (ShowModifiers.IsEmpty())
36   Завершает вызов без значения
39 Перебор — for (const FName& Modifier : ShowModifiers)
41   Объявляет — const FName ModifierCategory = ModifierSubsystem->GetModifierCategory(Modifier);
42   Объявляет — TSharedPtr<const FActorModifierCoreEditorCategoryMetadata> Category = ModifierEditorSubsystem->FindModifierCategory(ModifierCategory);
43   Объявляет — const FText ModifierDisplayCategory = Category ? Category->DisplayName : FText::FromName(ModifierCategory);
45   Объявляет — FText ModifierDisplayName = FText::FromName(Modifier);
46   Объявляет — FText ModifierDescription = FText::GetEmpty();
47   Объявляет — FSlateIcon ModifierIcon = FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass());
49   Вызывает ModifierSubsystem->ProcessModifierMetadata(Modifier, [&ModifierDisplayName, &ModifierIcon, &ModifierDescription](const FActorModifierCoreMetadata& InMetadata)->bool { ModifierDisplayName = InMetadata.GetDisplayName(); ModifierIcon = InMetadata.GetIcon(); ModifierDescription = InMetadata.GetDescription(); return true; })
57   Объявляет — const FName ModifierCategorySection("ContextModifierCategory" + ModifierCategory.ToString());
58   Объявляет — FToolMenuSection* CategorySection = InAddToolMenu->FindSection(ModifierCategorySection);
59   Если (!CategorySection)
61     Записывает в CategorySection значение &InAddToolMenu->AddSection( ModifierCategorySection, ModifierDisplayCategory, FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
67   Объявляет — const FText Label = FText::Format( LOCTEXT("AddModifier.Label", "{0}"), ModifierDisplayName);
71   Объявляет — const FText Tooltip = FText::Format( LOCTEXT("AddModifier.Tooltip", "Add Modifier {0} to the currently selected actors\n{1}"), ModifierDisplayName, ModifierDescription);
76   Объявляет — const FUIAction Action = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnAddModifierMenuAction, Modifier, InData));
78   Объявляет — const FName MenuEntryName(TEXT("AddModifier") + Modifier.ToString());
79   Объявляет — FToolMenuEntry AddModifierEntry = FToolMenuEntry::InitMenuEntry( MenuEntryName, Label, Tooltip, ModifierIcon, Action);
86   Вызывает CategorySection->AddEntry(AddModifierEntry)
```

<a id="sym-828555"></a>

## UE::ActorModifierCoreEditor::OnExtendAddModifierMenu::__anon3bf395330102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 50 · function

```
bool UE::ActorModifierCoreEditor::OnExtendAddModifierMenu::__anon3bf395330102(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — [&ModifierDisplayName, &ModifierIcon, &ModifierDescription]
51 Записывает в ModifierDisplayName значение InMetadata.GetDisplayName()
52 Записывает в ModifierIcon значение InMetadata.GetIcon()
53 Записывает в ModifierDescription значение InMetadata.GetDescription()
54 Возвращает true
```

<a id="sym-828556"></a>

## UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 90 · function

```
void UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu(UToolMenu * InInsertToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 90–172

```
92 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
93 Объявляет — const UActorModifierCoreEditorSubsystem* ModifierEditorSubsystem = UActorModifierCoreEditorSubsystem::Get();
95 Если (!ModifierSubsystem || !ModifierEditorSubsystem || !InInsertToolMenu)
99   Завершает вызов без значения
102 Если (InData.Context.GetContextModifiers().IsEmpty() || InData.Context.GetContextModifiers().Num() > 1)
104   Завершает вызов без значения
107 Объявляет — UActorModifierCoreBase* ContextModifier = InData.Context.GetContextModifiers().Array()[0];
109 Если (!ContextModifier)
111   Завершает вызов без значения
114 Объявляет — const EActorModifierCoreStackPosition InsertPosition = InData.Options.GetMenuType() == EActorModifierCoreEditorMenuType::InsertBefore ? EActorModifierCoreStackPosition::Before : EActorModifierCoreStackPosition::After;
115 Объявляет — TSet<FName> ShowModifiers = ModifierSubsystem->GetAllowedModifiers(ContextModifier->GetModifiedActor(), ContextModifier, InsertPosition);
116 Записывает в ShowModifiers значение ShowModifiers.Difference(ModifierSubsystem->GetHiddenModifiers())
117 Если (ShowModifiers.IsEmpty())
119   Завершает вызов без значения
122 Перебор — for (const FName& Modifier : ShowModifiers)
124   Объявляет — const FName ModifierCategory = ModifierSubsystem->GetModifierCategory(Modifier);
125   Объявляет — TSharedPtr<const FActorModifierCoreEditorCategoryMetadata> Category = ModifierEditorSubsystem->FindModifierCategory(ModifierCategory);
126   Объявляет — const FText ModifierDisplayCategory = Category ? Category->DisplayName : FText::FromName(ModifierCategory);
128   Объявляет — FText ModifierDisplayName = FText::FromName(Modifier);
129   Объявляет — FText ModifierDescription = FText::GetEmpty();
130   Объявляет — FSlateIcon ModifierIcon = FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass());
132   Вызывает ModifierSubsystem->ProcessModifierMetadata(Modifier, [&ModifierDisplayName, &ModifierIcon, &ModifierDescription](const FActorModifierCoreMetadata& InMetadata)->bool { ModifierDisplayName = InMetadata.GetDisplayName(); ModifierIcon = InMetadata.GetIcon(); ModifierDescription = InMetadata.GetDescription(); return true; })
140   Объявляет — const FName ModifierCategorySection("ContextModifierCategory" + ModifierCategory.ToString());
141   Объявляет — FToolMenuSection* CategorySection = InInsertToolMenu->FindSection(ModifierCategorySection);
142   Если (!CategorySection)
144     Записывает в CategorySection значение &InInsertToolMenu->AddSection( ModifierCategorySection, ModifierDisplayCategory, FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
150   Объявляет — const FText Label = FText::Format( LOCTEXT("InsertModifier.Label", "{0}"), ModifierDisplayName);
154   Объявляет — const FText Tooltip = FText::Format( LOCTEXT("InsertModifier.Tooltip", "Insert Modifier {0} {1} current selection\n{2}"), ModifierDisplayName, FText::FromString(InsertPosition == EActorModifierCoreStackPosition::Before ? TEXT("before") : TEXT("after")), ModifierDescription);
160   Объявляет — const FUIAction Action = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnInsertModifierMenuAction, ContextModifier, Modifier, InData));
162   Объявляет — const FName MenuEntryName(TEXT("InsertModifier") + Modifier.ToString());
163   Объявляет — FToolMenuEntry InsertModifierEntry = FToolMenuEntry::InitMenuEntry( MenuEntryName, Label, Tooltip, ModifierIcon, Action);
170   Вызывает CategorySection->AddEntry(InsertModifierEntry)
```

<a id="sym-828557"></a>

## UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu::__anon3bf395330202

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 133 · function

```
bool UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu::__anon3bf395330202(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [&ModifierDisplayName, &ModifierIcon, &ModifierDescription]
134 Записывает в ModifierDisplayName значение InMetadata.GetDisplayName()
135 Записывает в ModifierIcon значение InMetadata.GetIcon()
136 Записывает в ModifierDescription значение InMetadata.GetDescription()
137 Возвращает true
```

<a id="sym-828558"></a>

## UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 174 · function

```
void UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu(UToolMenu * InRemoveToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 174–293

```
176 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
177 Объявляет — const UActorModifierCoreEditorSubsystem* ModifierEditorSubsystem = UActorModifierCoreEditorSubsystem::Get();
179 Если (!ModifierSubsystem || !ModifierEditorSubsystem || !InRemoveToolMenu)
183   Завершает вызов без значения
186 Если (InData.Context.IsEmpty())
188   Завершает вызов без значения
192 Если (InData.Context.ContainsAnyActor())
194   Объявляет — static const FText RemoveAllLabel(LOCTEXT("RemoveAllModifiers.Label", "Remove all modifiers"));
195   Объявляет — static const FText RemoveAllTooltip(LOCTEXT("RemoveAllModifiers.Tooltip", "Remove all modifiers from the currently selected actors"));
196   Объявляет — static const FName RemoveAllEntryName(TEXT("RemoveAllModifiers"));
197   Объявляет — static const FSlateIcon RemoveAllIcon = FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass());
199   Объявляет — const FUIAction Action = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnRemoveActorModifierMenuAction, InData));
201   Объявляет — FToolMenuEntry RemoveAllModifierEntry = FToolMenuEntry::InitMenuEntry( RemoveAllEntryName, RemoveAllLabel, RemoveAllTooltip, RemoveAllIcon, Action);
208   Вызывает InRemoveToolMenu->AddMenuEntry(RemoveAllEntryName, RemoveAllModifierEntry)
212 Если (InData.Context.ContainsAnyModifier())
214   Объявляет — static const FText RemoveSelectedLabel(LOCTEXT("RemoveSelectedModifiers.Label", "Remove selected modifiers"));
215   Объявляет — static const FText RemoveSelectedTooltip(LOCTEXT("RemoveSelectedModifiers.Tooltip", "Remove selected modifiers only"));
216   Объявляет — static const FName RemoveSelectedEntryName(TEXT("RemoveSelectedModifiers"));
217   Объявляет — static const FSlateIcon RemoveSelectedIcon = FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass());
219   Объявляет — const FUIAction Action = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnRemoveModifierMenuAction, InData));
221   Объявляет — FToolMenuEntry RemoveSelectedModifierEntry = FToolMenuEntry::InitMenuEntry( RemoveSelectedEntryName, RemoveSelectedLabel, RemoveSelectedTooltip, RemoveSelectedIcon, Action);
228   Вызывает InRemoveToolMenu->AddMenuEntry(RemoveSelectedEntryName, RemoveSelectedModifierEntry)
232 Если (!InData.Context.ContainsAnyActor() || InData.Context.GetContextActors().Num() > 1)
234   Завершает вызов без значения
238 Объявляет — TWeakObjectPtr<AActor> ContextActor = InData.Context.GetContextActors().Array()[0];
239 Объявляет — const UActorModifierCoreStack* ModifierStack = ModifierSubsystem->GetActorModifierStack(ContextActor.Get());
241 Если (!ModifierStack)
243   Завершает вызов без значения
246 Объявляет — TConstArrayView<UActorModifierCoreBase*> StackModifiers = ModifierStack->GetModifiers();
248 Если (StackModifiers.IsEmpty())
250   Завершает вызов без значения
254 Объявляет — static const FName SeparatorName("RemoveAllSeparator");
255 Объявляет — FToolMenuEntry Separator = FToolMenuEntry::InitSeparator(SeparatorName);
256 Вызывает InRemoveToolMenu->AddMenuEntry(SeparatorName, Separator)
258 Перебор — for (UActorModifierCoreBase* StackModifier : StackModifiers)
260   Если (!IsValid(StackModifier))
262     Переходит к следующей итерации — continue;
265   Объявляет — const FName ModifierName = StackModifier->GetModifierName();
266   Объявляет — FText ModifierDisplayName = FText::FromName(ModifierName);
267   Объявляет — FSlateIcon ModifierIcon = FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass());
269   Вызывает ModifierSubsystem->ProcessModifierMetadata(ModifierName, [&ModifierDisplayName, &ModifierIcon](const FActorModifierCoreMetadata& InMetadata)->bool { ModifierDisplayName = InMetadata.GetDisplayName(); ModifierIcon = InMetadata.GetIcon(); return true; })
276   Объявляет — const FText Label = FText::Format(LOCTEXT("RemoveModifier.Label", "{0}"), ModifierDisplayName);
278   Объявляет — const FText Tooltip = FText::Format(LOCTEXT("RemoveModifier.Tooltip", "Remove Modifier {0} from the currently selected actor"), ModifierDisplayName);
280   Объявляет — const FName MenuEntryName(TEXT("RemoveModifier") + ModifierName.ToString());
282   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnRemoveSingleModifierMenuAction, StackModifier, InData));
284   Объявляет — FToolMenuEntry RemoveModifierEntry = FToolMenuEntry::InitMenuEntry( MenuEntryName, Label, Tooltip, ModifierIcon, Action);
291   Вызывает InRemoveToolMenu->AddMenuEntry(MenuEntryName, RemoveModifierEntry)
```

<a id="sym-828559"></a>

## UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu::__anon3bf395330302

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 270 · function

```
bool UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu::__anon3bf395330302(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 270–274

```
269 Захват лямбды — [&ModifierDisplayName, &ModifierIcon]
271 Записывает в ModifierDisplayName значение InMetadata.GetDisplayName()
272 Записывает в ModifierIcon значение InMetadata.GetIcon()
273 Возвращает true
```

<a id="sym-828560"></a>

## UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 295 · function

```
void UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu(UToolMenu * InMoveToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 295–388

```
297 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
298 Объявляет — const UActorModifierCoreEditorSubsystem* ModifierEditorSubsystem = UActorModifierCoreEditorSubsystem::Get();
300 Если (!ModifierSubsystem || !ModifierEditorSubsystem || !InMoveToolMenu)
304   Завершает вызов без значения
307 Если (InData.Context.GetContextModifiers().IsEmpty() || InData.Context.GetContextModifiers().Num() > 1)
309   Завершает вызов без значения
312 Объявляет — UActorModifierCoreBase* MoveModifier = InData.Context.GetContextModifiers().Array()[0];
314 Если (!MoveModifier)
316   Завершает вызов без значения
319 Объявляет — TArray<UActorModifierCoreBase*> StackModifiers = ModifierSubsystem->GetAllowedMoveModifiers(MoveModifier);
321 Если (StackModifiers.IsEmpty())
323   Завершает вызов без значения
326 Объявляет — const FName& MoveModifierName = MoveModifier->GetModifierName();
329 Если (StackModifiers.Contains(MoveModifier->GetRootModifierStack()->GetFirstModifier()))
331   Объявляет — static const FText StartLabel = LOCTEXT("MoveModifierStart.Label", "At the start");
332   Объявляет — static const FText StartTooltip = LOCTEXT("MoveModifierStart.Tooltip", "Move Modifier at the beginning of the stack");
333   Объявляет — static const FName StartMenuEntryName(TEXT("MoveModifierStart"));
335   Объявляет — UActorModifierCoreBase* StartPositionModifier = nullptr;
336   Объявляет — FUIAction StartAction = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnMoveModifierMenuAction, MoveModifier, StartPositionModifier, InData));
338   Объявляет — FToolMenuEntry MoveModifierEntry = FToolMenuEntry::InitMenuEntry( StartMenuEntryName, StartLabel, StartTooltip, FSlateIcon(), StartAction);
345   Вызывает InMoveToolMenu->AddMenuEntry(StartMenuEntryName, MoveModifierEntry)
348 Перебор — for (UActorModifierCoreBase* PositionModifier : StackModifiers)
350   Если (!IsValid(PositionModifier))
352     Переходит к следующей итерации — continue;
355   Если (MoveModifier == PositionModifier)
357     Переходит к следующей итерации — continue;
360   Объявляет — const FName ModifierName = PositionModifier->GetModifierName();
361   Объявляет — FText ModifierDisplayName = FText::FromName(ModifierName);
362   Объявляет — FSlateIcon ModifierIcon = FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass());
364   Вызывает ModifierSubsystem->ProcessModifierMetadata(ModifierName, [&ModifierDisplayName, &ModifierIcon](const FActorModifierCoreMetadata& InMetadata)->bool { ModifierDisplayName = InMetadata.GetDisplayName(); ModifierIcon = InMetadata.GetIcon(); return true; })
371   Объявляет — const FText Label = FText::Format(LOCTEXT("MoveModifier.Label", "After {0}"), ModifierDisplayName);
373   Объявляет — const FText Tooltip = FText::Format(LOCTEXT("MoveModifier.Tooltip", "Move Modifier {0} in the stack"), FText::FromName(MoveModifierName));
375   Объявляет — const FName MenuEntryName(TEXT("MoveModifier") + ModifierName.ToString());
377   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnMoveModifierMenuAction, MoveModifier, PositionModifier, InData));
379   Объявляет — FToolMenuEntry MoveModifierEntry = FToolMenuEntry::InitMenuEntry( MenuEntryName, Label, Tooltip, ModifierIcon, Action);
386   Вызывает InMoveToolMenu->AddMenuEntry(MenuEntryName, MoveModifierEntry)
```

<a id="sym-828561"></a>

## UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu::__anon3bf395330402

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 365 · function

```
bool UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu::__anon3bf395330402(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 365–369

```
364 Захват лямбды — [&ModifierDisplayName, &ModifierIcon]
366 Записывает в ModifierDisplayName значение InMetadata.GetDisplayName()
367 Записывает в ModifierIcon значение InMetadata.GetIcon()
368 Возвращает true
```

<a id="sym-828562"></a>

## UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 390 · function

```
void UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu(UToolMenu * InToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 390–470

```
392 Объявляет — const bool bEnableMenu = InData.Options.GetMenuType() == EActorModifierCoreEditorMenuType::Enable;
394 Если (bEnableMenu)
396   Если (InData.Context.ContainsDisabledStack())
398     Объявляет — static const FText EnableStackLabel = LOCTEXT("EnableStack.Label", "Enable selected stack");
399     Объявляет — static const FText EnableStackTooltip = LOCTEXT("EnableStack.Tooltip", "Enable selected modifier stack");
400     Объявляет — static const FName EnableStackEntryName(TEXT("EnableStack"));
402     Объявляет — const FUIAction EnableStackAction = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnEnableModifierMenuAction, InData, true, true));
404     Объявляет — const FToolMenuEntry EnableStackEntry = FToolMenuEntry::InitMenuEntry( EnableStackEntryName, EnableStackLabel, EnableStackTooltip, FSlateIcon(), EnableStackAction);
411     Вызывает InToolMenu->AddMenuEntry(EnableStackEntryName, EnableStackEntry)
414   Если (InData.Context.ContainsDisabledModifier())
416     Объявляет — static const FText EnableModifierLabel = LOCTEXT("EnableModifier.Label", "Enable selected modifier");
417     Объявляет — static const FText EnableModifierTooltip = LOCTEXT("EnableModifier.Tooltip", "Enable selected modifier");
418     Объявляет — static const FName EnableModifierEntryName(TEXT("EnableModifier"));
420     Объявляет — const FUIAction EnableModifierAction = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnEnableModifierMenuAction, InData, true, false));
422     Объявляет — const FToolMenuEntry EnableModifierEntry = FToolMenuEntry::InitMenuEntry( EnableModifierEntryName, EnableModifierLabel, EnableModifierTooltip, FSlateIcon(), EnableModifierAction);
429     Вызывает InToolMenu->AddMenuEntry(EnableModifierEntryName, EnableModifierEntry)
432 Иначе
434   Если (InData.Context.ContainsEnabledStack())
436     Объявляет — static const FText DisableStackLabel = LOCTEXT("DisableStack.Label", "Disable selected stack");
437     Объявляет — static const FText DisableStackTooltip = LOCTEXT("DisableStack.Tooltip", "Disable selected modifier stack");
438     Объявляет — static const FName DisableStackEntryName(TEXT("DisableStack"));
440     Объявляет — const FUIAction DisableStackAction = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnEnableModifierMenuAction, InData, false, true));
442     Объявляет — const FToolMenuEntry DisableStackEntry = FToolMenuEntry::InitMenuEntry( DisableStackEntryName, DisableStackLabel, DisableStackTooltip, FSlateIcon(), DisableStackAction);
449     Вызывает InToolMenu->AddMenuEntry(DisableStackEntryName, DisableStackEntry)
452   Если (InData.Context.ContainsEnabledModifier())
454     Объявляет — static const FText DisableModifierLabel = LOCTEXT("DisableModifier.Label", "Disable selected modifier");
455     Объявляет — static const FText DisableModifierTooltip = LOCTEXT("DisableModifier.Tooltip", "Disable selected modifier");
456     Объявляет — static const FName DisableModifierEntryName(TEXT("DisableModifier"));
458     Объявляет — const FUIAction DisableModifierAction = FUIAction(FExecuteAction::CreateLambda(&UE::ActorModifierCoreEditor::OnEnableModifierMenuAction, InData, false, false));
460     Объявляет — const FToolMenuEntry DisableModifierEntry = FToolMenuEntry::InitMenuEntry( DisableModifierEntryName, DisableModifierLabel, DisableModifierTooltip, FSlateIcon(), DisableModifierAction);
467     Вызывает InToolMenu->AddMenuEntry(DisableModifierEntryName, DisableModifierEntry)
```

<a id="sym-828563"></a>

## UE::ActorModifierCoreEditor::OnAddModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 472 · function

```
void UE::ActorModifierCoreEditor::OnAddModifierMenuAction(const FName & InModifier,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 472–505

```
474 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
476 Если (!IsValid(ModifierSubsystem))
478   Завершает вызов без значения
481 Объявляет — TSet<AActor*> Actors = InData.Context.GetContextActors();
482 Если (Actors.IsEmpty())
484   Завершает вызов без значения
487 Объявляет — FText OutFailReason;
488 Объявляет — FActorModifierCoreStackInsertOp InsertOp;
489 Записывает в InsertOp.bShouldTransact значение true
490 Записывает в InsertOp.FailReason значение &OutFailReason
491 Записывает в InsertOp.NewModifierName значение InModifier
493 Вызывает ModifierSubsystem->AddActorsModifiers(Actors, InsertOp)
495 Если (!OutFailReason.IsEmpty())
497   Если (InData.Options.ShouldFireNotification())
499     Объявляет — FNotificationInfo NotificationInfo(OutFailReason);
500     Записывает в NotificationInfo.ExpireDuration значение 3.f
501     Записывает в NotificationInfo.bFireAndForget значение true
502     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828564"></a>

## UE::ActorModifierCoreEditor::OnInsertModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 507 · function

```
void UE::ActorModifierCoreEditor::OnInsertModifierMenuAction(UActorModifierCoreBase * InModifier,const FName & InModifierName,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 507–537

```
509 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
511 Если (!IsValid(ModifierSubsystem))
513   Завершает вызов без значения
516 Объявляет — UActorModifierCoreStack* ModifierStack = InModifier->GetModifierStack();
518 Объявляет — FText OutFailReason;
520 Объявляет — FActorModifierCoreStackInsertOp InsertOp;
521 Записывает в InsertOp.bShouldTransact значение true
522 Записывает в InsertOp.FailReason значение &OutFailReason
523 Записывает в InsertOp.InsertPosition значение InData.Options.GetMenuType() == EActorModifierCoreEditorMenuType::InsertBefore ? EActorModifierCoreStackPosition::Before : EActorModifierCoreStackPosition::After
524 Записывает в InsertOp.InsertPositionContext значение InModifier
525 Записывает в InsertOp.NewModifierName значение InModifierName
527 Если (!ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
529   Если (InData.Options.ShouldFireNotification())
531     Объявляет — FNotificationInfo NotificationInfo(OutFailReason);
532     Записывает в NotificationInfo.ExpireDuration значение 3.f
533     Записывает в NotificationInfo.bFireAndForget значение true
534     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828565"></a>

## UE::ActorModifierCoreEditor::OnRemoveActorModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 539 · function

```
void UE::ActorModifierCoreEditor::OnRemoveActorModifierMenuAction(const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 539–565

```
541 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
543 Если (!IsValid(ModifierSubsystem))
545   Завершает вызов без значения
548 Объявляет — const TSet<AActor*> Actors = InData.Context.GetContextActors();
549 Если (Actors.IsEmpty())
551   Завершает вызов без значения
554 Если (!ModifierSubsystem->RemoveActorsModifiers(Actors, true))
556   Если (InData.Options.ShouldFireNotification())
558     Объявляет — static const FText RemoveAllModifiersWarning(LOCTEXT("RemoveAllModifiers", "Could not remove all modifiers from this actor"));
559     Объявляет — FNotificationInfo NotificationInfo(RemoveAllModifiersWarning);
560     Записывает в NotificationInfo.ExpireDuration значение 3.f
561     Записывает в NotificationInfo.bFireAndForget значение true
562     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828566"></a>

## UE::ActorModifierCoreEditor::OnRemoveModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 567 · function

```
void UE::ActorModifierCoreEditor::OnRemoveModifierMenuAction(const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 567–597

```
569 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
571 Если (!IsValid(ModifierSubsystem))
573   Завершает вызов без значения
576 Объявляет — TSet<UActorModifierCoreBase*> Modifiers = InData.Context.GetContextModifiers();
577 Если (Modifiers.IsEmpty())
579   Завершает вызов без значения
582 Объявляет — FText OutFailReason;
583 Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
584 Записывает в RemoveOp.bShouldTransact значение true
585 Записывает в RemoveOp.FailReason значение &OutFailReason
587 Если (!ModifierSubsystem->RemoveModifiers(Modifiers, RemoveOp))
589   Если (InData.Options.ShouldFireNotification())
591     Объявляет — FNotificationInfo NotificationInfo(OutFailReason);
592     Записывает в NotificationInfo.ExpireDuration значение 3.f
593     Записывает в NotificationInfo.bFireAndForget значение true
594     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828567"></a>

## UE::ActorModifierCoreEditor::OnRemoveSingleModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 599 · function

```
void UE::ActorModifierCoreEditor::OnRemoveSingleModifierMenuAction(UActorModifierCoreBase * InModifier,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 599–630

```
601 Если (!IsValid(InModifier))
603   Завершает вызов без значения
606 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
608 Если (!IsValid(ModifierSubsystem))
610   Завершает вызов без значения
613 Объявляет — FText OutFailReason;
614 Объявляет — TSet<UActorModifierCoreBase*> RemoveModifiers { InModifier };
616 Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
617 Записывает в RemoveOp.bShouldTransact значение true
618 Записывает в RemoveOp.FailReason значение &OutFailReason
620 Если (!ModifierSubsystem->RemoveModifiers(RemoveModifiers, RemoveOp))
622   Если (InData.Options.ShouldFireNotification())
624     Объявляет — FNotificationInfo NotificationInfo(OutFailReason);
625     Записывает в NotificationInfo.ExpireDuration значение 3.f
626     Записывает в NotificationInfo.bFireAndForget значение true
627     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828568"></a>

## UE::ActorModifierCoreEditor::OnMoveModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 632 · function

```
void UE::ActorModifierCoreEditor::OnMoveModifierMenuAction(UActorModifierCoreBase * InMoveModifier,UActorModifierCoreBase * InPositionModifier,const FActorModifierCoreEditorMenuData & InData)
```

Границы Ctags · строки 632–660

```
634 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
636 Если (!IsValid(ModifierSubsystem) || !IsValid(InMoveModifier))
638   Завершает вызов без значения
641 Объявляет — FText OutFailReason;
643 Объявляет — FActorModifierCoreStackMoveOp MoveOp;
644 Записывает в MoveOp.bShouldTransact значение true
645 Записывает в MoveOp.FailReason значение &OutFailReason
646 Записывает в MoveOp.MoveModifier значение InMoveModifier
647 Записывает в MoveOp.MovePosition значение EActorModifierCoreStackPosition::After
648 Записывает в MoveOp.MovePositionContext значение InPositionModifier
650 Если (!ModifierSubsystem->MoveModifier(InMoveModifier->GetModifierStack(), MoveOp))
652   Если (InData.Options.ShouldFireNotification())
654     Объявляет — FNotificationInfo NotificationInfo(OutFailReason);
655     Записывает в NotificationInfo.ExpireDuration значение 3.f
656     Записывает в NotificationInfo.bFireAndForget значение true
657     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828569"></a>

## UE::ActorModifierCoreEditor::OnEnableModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.cpp, строка 662 · function

```
void UE::ActorModifierCoreEditor::OnEnableModifierMenuAction(const FActorModifierCoreEditorMenuData & InData,bool bInEnable,bool bInStack)
```

Границы Ctags · строки 662–699

```
664 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
666 Если (!IsValid(ModifierSubsystem))
668   Завершает вызов без значения
671 Объявляет — TSet<UActorModifierCoreBase*> Modifiers;
672 Если (bInStack)
674   Записывает в Modifiers значение InData.Context.GetContextStacks()
676 Иначе
678   Записывает в Modifiers значение InData.Context.GetContextModifiers()
681 Если (Modifiers.IsEmpty())
683   Завершает вызов без значения
686 Если (!ModifierSubsystem->EnableModifiers(Modifiers, bInEnable, true))
688   Если (InData.Options.ShouldFireNotification())
690     Объявляет — static const FText EnableStacksWarning(LOCTEXT("EnableStacks", "Could not update stack(s) state"));
691     Объявляет — static const FText EnableModifiersWarning(LOCTEXT("EnableModifiers", "Could not update modifier(s) state"));
693     Объявляет — FNotificationInfo NotificationInfo(bInStack ? EnableStacksWarning : EnableModifiersWarning);
694     Записывает в NotificationInfo.ExpireDuration значение 3.f
695     Записывает в NotificationInfo.bFireAndForget значение true
696     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828570"></a>

## UE::ActorModifierCoreEditor::OnExtendAddModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 11 · prototype

```
void UE::ActorModifierCoreEditor::OnExtendAddModifierMenu(UToolMenu * InAddToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828554)

Комментарий исходника

```
For add submenu
```

<a id="sym-828571"></a>

## UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 14 · prototype

```
void UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu(UToolMenu * InInsertToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828556)

Комментарий исходника

```
For insert submenu
```

<a id="sym-828572"></a>

## UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 17 · prototype

```
void UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu(UToolMenu * InRemoveToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828558)

Комментарий исходника

```
For remove submenu
```

<a id="sym-828573"></a>

## UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 20 · prototype

```
void UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu(UToolMenu * InMoveToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828560)

Комментарий исходника

```
For move submenu
```

<a id="sym-828574"></a>

## UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 23 · prototype

```
void UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu(UToolMenu * InToolMenu,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828562)

Комментарий исходника

```
For enable/disable submenu
```

<a id="sym-828575"></a>

## UE::ActorModifierCoreEditor::OnAddModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 26 · prototype

```
void UE::ActorModifierCoreEditor::OnAddModifierMenuAction(const FName & InModifier,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828563)

Комментарий исходника

```
Add a modifier action
```

<a id="sym-828576"></a>

## UE::ActorModifierCoreEditor::OnInsertModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 29 · prototype

```
void UE::ActorModifierCoreEditor::OnInsertModifierMenuAction(UActorModifierCoreBase * InModifier,const FName & InModifierName,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828564)

Комментарий исходника

```
Insert a modifier action
```

<a id="sym-828577"></a>

## UE::ActorModifierCoreEditor::OnRemoveActorModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 32 · prototype

```
void UE::ActorModifierCoreEditor::OnRemoveActorModifierMenuAction(const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828565)

Комментарий исходника

```
Remove actor modifier action
```

<a id="sym-828578"></a>

## UE::ActorModifierCoreEditor::OnRemoveModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 35 · prototype

```
void UE::ActorModifierCoreEditor::OnRemoveModifierMenuAction(const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828566)

Комментарий исходника

```
Remove context modifier action
```

<a id="sym-828579"></a>

## UE::ActorModifierCoreEditor::OnRemoveSingleModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 38 · prototype

```
void UE::ActorModifierCoreEditor::OnRemoveSingleModifierMenuAction(UActorModifierCoreBase * InModifier,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828567)

Комментарий исходника

```
Remove single modifier action
```

<a id="sym-828580"></a>

## UE::ActorModifierCoreEditor::OnMoveModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 41 · prototype

```
void UE::ActorModifierCoreEditor::OnMoveModifierMenuAction(UActorModifierCoreBase * InMoveModifier,UActorModifierCoreBase * InPositionModifier,const FActorModifierCoreEditorMenuData & InData)
```

[Разбор связанной реализации](symbols-0829.md#sym-828568)

Комментарий исходника

```
Move a modifier action
```

<a id="sym-828581"></a>

## UE::ActorModifierCoreEditor::OnEnableModifierMenuAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenu.h, строка 44 · prototype

```
void UE::ActorModifierCoreEditor::OnEnableModifierMenuAction(const FActorModifierCoreEditorMenuData & InData,bool bInEnable,bool bInStack)
```

[Разбор связанной реализации](symbols-0829.md#sym-828569)

Комментарий исходника

```
Enable/disable modifier action
```

<a id="sym-828582"></a>

## FActorModifierCoreEditorMenuOptions::CreateSubMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 8 · function

```
FActorModifierCoreEditorMenuOptions & FActorModifierCoreEditorMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

Границы Ctags · строки 8–12

```
10 Записывает в bCreateSubMenu значение bInCreateSubMenu
11 Возвращает *this
```

<a id="sym-828583"></a>

## FActorModifierCoreEditorMenuOptions::UseTransact

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 14 · function

```
FActorModifierCoreEditorMenuOptions & FActorModifierCoreEditorMenuOptions::UseTransact(bool bInUseTransact)
```

Границы Ctags · строки 14–18

```
16 Записывает в bUseTransact значение bInUseTransact
17 Возвращает *this
```

<a id="sym-828584"></a>

## FActorModifierCoreEditorMenuOptions::FireNotification

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 20 · function

```
FActorModifierCoreEditorMenuOptions & FActorModifierCoreEditorMenuOptions::FireNotification(bool bInFireNotification)
```

Границы Ctags · строки 20–24

```
22 Записывает в bFireNotification значение bInFireNotification
23 Возвращает *this
```

<a id="sym-828585"></a>

## FActorModifierCoreEditorMenuContext::FActorModifierCoreEditorMenuContext

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 26 · function

```
FActorModifierCoreEditorMenuContext::FActorModifierCoreEditorMenuContext(const TSet<TWeakObjectPtr<UObject>> & InContextObjects)
```

AST · строки 26–65

```
28 Объявляет — static const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
30 Вызывает ContextActors.Empty()
31 Вызывает ContextModifiers.Empty()
32 Вызывает ContextStacks.Empty()
34 Перебор — for (const TWeakObjectPtr<UObject>& Object : InContextObjects)
36   Если (Object.IsValid())
38     Если (Object->IsA<AActor>())
40       Объявляет — AActor* Actor = Cast<AActor>(Object.Get());
41       Вызывает ContextActors.Add(Actor)
42       Если (ModifierSubsystem)
44         Если (UActorModifierCoreStack* Stack = ModifierSubsystem->GetActorModifierStack(Actor))
46           Вызывает ContextStacks.Add(Stack)
50     Иначе
50       Если (Object->IsA<UActorModifierCoreStack>())
52         Объявляет — UActorModifierCoreStack* Stack = Cast<UActorModifierCoreStack>(Object.Get());
53         Вызывает ContextStacks.Add(Stack)
54         Если (AActor* Actor = Stack->GetModifiedActor())
56           Вызывает ContextActors.Add(Actor)
59       Иначе
59         Если (Object->IsA<UActorModifierCoreBase>())
61           Вызывает ContextModifiers.Add(Cast<UActorModifierCoreBase>(Object.Get()))
```

<a id="sym-828586"></a>

## FActorModifierCoreEditorMenuContext::IsEmpty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 67 · function

```
bool FActorModifierCoreEditorMenuContext::IsEmpty() const
```

AST · строки 67–70

```
69 Возвращает ContextActors.IsEmpty() && ContextModifiers.IsEmpty() && ContextStacks.IsEmpty()
```

<a id="sym-828587"></a>

## FActorModifierCoreEditorMenuContext::ContainsAnyActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 72 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsAnyActor() const
```

AST · строки 72–75

```
74 Возвращает !ContextActors.IsEmpty()
```

<a id="sym-828588"></a>

## FActorModifierCoreEditorMenuContext::ContainsAnyModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 77 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsAnyModifier() const
```

AST · строки 77–80

```
79 Возвращает !ContextModifiers.IsEmpty()
```

<a id="sym-828589"></a>

## FActorModifierCoreEditorMenuContext::ContainsAnyStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 82 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsAnyStack() const
```

AST · строки 82–85

```
84 Возвращает !ContextStacks.IsEmpty()
```

<a id="sym-828590"></a>

## FActorModifierCoreEditorMenuContext::ContainsOnlyModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 87 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsOnlyModifier() const
```

AST · строки 87–90

```
89 Возвращает ContainsAnyModifier() && ContextActors.IsEmpty() && ContextStacks.IsEmpty()
```

<a id="sym-828591"></a>

## FActorModifierCoreEditorMenuContext::ContainsNonEmptyStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 92 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsNonEmptyStack() const
```

AST · строки 92–102

```
94 Перебор — for (const UActorModifierCoreBase* Stack : ContextStacks)
96   Если (Stack && !Stack->IsModifierEmpty())
98     Возвращает true
101 Возвращает false
```

<a id="sym-828592"></a>

## FActorModifierCoreEditorMenuContext::ContainsDisabledModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 104 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsDisabledModifier() const
```

AST · строки 104–114

```
106 Перебор — for (const UActorModifierCoreBase* Modifier : ContextModifiers)
108   Если (Modifier && !Modifier->IsModifierEnabled())
110     Возвращает true
113 Возвращает false
```

<a id="sym-828593"></a>

## FActorModifierCoreEditorMenuContext::ContainsDisabledStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 116 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsDisabledStack() const
```

AST · строки 116–126

```
118 Перебор — for (const UActorModifierCoreBase* Stack : ContextStacks)
120   Если (Stack && !Stack->IsModifierEnabled())
122     Возвращает true
125 Возвращает false
```

<a id="sym-828594"></a>

## FActorModifierCoreEditorMenuContext::ContainsEnabledModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 128 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsEnabledModifier() const
```

AST · строки 128–138

```
130 Перебор — for (const UActorModifierCoreBase* Modifier : ContextModifiers)
132   Если (Modifier && Modifier->IsModifierEnabled())
134     Возвращает true
137 Возвращает false
```

<a id="sym-828595"></a>

## FActorModifierCoreEditorMenuContext::ContainsEnabledStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/ActorModifierCoreEditorMenuDefs.cpp, строка 140 · function

```
bool FActorModifierCoreEditorMenuContext::ContainsEnabledStack() const
```

AST · строки 140–150

```
142 Перебор — for (const UActorModifierCoreBase* Stack : ContextStacks)
144   Если (Stack && Stack->IsModifierEnabled())
146     Возвращает true
149 Возвращает false
```

<a id="sym-828596"></a>

## UActorModifierCoreBlueprintFactory::UActorModifierCoreBlueprintFactory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintFactory.cpp, строка 13 · function

```
UActorModifierCoreBlueprintFactory::UActorModifierCoreBlueprintFactory()
```

AST · строки 13–20

```
15 Записывает в ParentClass значение UActorModifierCoreBlueprintBase::StaticClass()
16 Записывает в SupportedClass значение UActorModifierCoreBlueprint::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditorImport значение false
19 Записывает в bEditAfterNew значение true
```

<a id="sym-828597"></a>

## UActorModifierCoreBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintFactory.cpp, строка 22 · function

```
UObject * UActorModifierCoreBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn,FName InCallingContext)
```

AST · строки 22–46

```
24 Вызывает check(InClass && InClass->IsChildOf<UActorModifierCoreBlueprint>())
26 Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass) || !ParentClass->IsChildOf<UActorModifierCoreBlueprintBase>())
28   Вызывает FMessageDialog::Open(EAppMsgType::Ok , FText::Format(LOCTEXT("InvalidParentClassMessage", "Unable to create Modifier Blueprint with parent class '{0}'.") , FText::FromString(GetNameSafe(ParentClass))))
31   Возвращает nullptr
35 Объявляет — UActorModifierCoreBlueprint* Blueprint = CastChecked<UActorModifierCoreBlueprint>(FKismetEditorUtilities::CreateBlueprint( ParentClass , InParent , InName , EBlueprintType::BPTYPE_Normal , UActorModifierCoreBlueprint::StaticClass() , UActorModifierCoreGeneratedClass::StaticClass() , InCallingContext) );
45 Возвращает Blueprint
```

<a id="sym-828598"></a>

## UActorModifierCoreBlueprintFactory::UActorModifierCoreBlueprintFactory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintFactory.h, строка 18 · prototype

```
UActorModifierCoreBlueprintFactory::UActorModifierCoreBlueprintFactory()
```

[Разбор связанной реализации](symbols-0829.md#sym-828596)

<a id="sym-828599"></a>

## UActorModifierCoreBlueprintFactory::FactoryCreateNew

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/ActorModifierCoreBlueprintFactory.h, строка 21 · prototype

```
UObject * UActorModifierCoreBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn,FName InCallingContext)
```

[Разбор связанной реализации](symbols-0829.md#sym-828597)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-828600"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetDisplayName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.cpp, строка 12 · function

```
FText UAssetDefinition_ActorModifierCoreBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Actor Modifier Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("AssetDisplayName", "Actor Modifier Blueprint")
```

<a id="sym-828601"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetColor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.cpp, строка 17 · function

```
FLinearColor UAssetDefinition_ActorModifierCoreBlueprint::GetAssetColor() const
```

AST · строки 17–20

```
19 Возвращает FLinearColor::White
```

<a id="sym-828602"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.cpp, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ActorModifierCoreBlueprint::GetAssetClass() const
```

Возвращает результат UActorModifierCoreBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UActorModifierCoreBlueprint::StaticClass()
```

<a id="sym-828603"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetCategories

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.cpp, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ActorModifierCoreBlueprint::GetAssetCategories() const
```

Возвращает результат MakeArrayView с аргументами &EAssetCategoryPaths::Blueprint, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MakeArrayView(&EAssetCategoryPaths::Blueprint, 1)
```

<a id="sym-828604"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::OpenAssets

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.cpp, строка 32 · function

```
EAssetCommandResult UAssetDefinition_ActorModifierCoreBlueprint::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 32–55

```
34 Перебор — for (UActorModifierCoreBlueprint* Blueprint : InOpenArgs.LoadObjects<UActorModifierCoreBlueprint>())
36   Объявляет — bool bShouldOpen = true;
38   Если (!Blueprint->SkeletonGeneratedClass || !Blueprint->GeneratedClass)
40     Записывает в bShouldOpen значение EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("InvalidBlueprintClassPrompt", "Blueprint could not be loaded because it derives from an invalid class.\n" "Check to make sure the parent class for this blueprint hasn't been removed!\n" "Do you want to continue (it can crash the editor)?"))
47   Если (bShouldOpen)
49     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
50     Объявляет — TSharedRef<IBlueprintEditor> NewKismetEditor = BlueprintEditorModule.CreateBlueprintEditor(InOpenArgs.GetToolkitMode(), InOpenArgs.ToolkitHost, Blueprint, FBlueprintEditorUtils::ShouldOpenWithDataOnlyEditor(Blueprint));
54 Возвращает EAssetCommandResult::Handled
```

<a id="sym-828605"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetDisplayName

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.h, строка 16 · prototype

```
FText UAssetDefinition_ActorModifierCoreBlueprint::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828600)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-828606"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetColor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_ActorModifierCoreBlueprint::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828601)

<a id="sym-828607"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetClass

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ActorModifierCoreBlueprint::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828602)

<a id="sym-828608"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::GetAssetCategories

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ActorModifierCoreBlueprint::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828603)

<a id="sym-828609"></a>

## UAssetDefinition_ActorModifierCoreBlueprint::OpenAssets

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Blueprints/AssetDefinition_ActorModifierCoreBlueprint.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_ActorModifierCoreBlueprint::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828604)

<a id="sym-828610"></a>

## FActorModifierCoreEditorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorDetailCustomization.cpp, строка 13 · function

```
void FActorModifierCoreEditorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 13–82

```
15 Объявляет — UOperatorStackEditorSubsystem* OperatorStackSubsystem = UOperatorStackEditorSubsystem::Get();
17 Объявляет — const TSharedPtr<IPropertyHandle> ModifiersPropertyHandle = InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, Modifiers), UActorModifierCoreStack::StaticClass() );
22 Объявляет — const TSharedPtr<IPropertyHandle> EnablePropertyHandle = InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UActorModifierCoreBase, bModifierEnabled), UActorModifierCoreBase::StaticClass() );
27 Объявляет — const TSharedPtr<IPropertyHandle> FreezePropertyHandle = InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, bModifierStackFrozen), UActorModifierCoreStack::StaticClass() );
32 Объявляет — const TSharedPtr<IPropertyHandle> ProfilingPropertyHandle = InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, bModifierProfiling), UActorModifierCoreStack::StaticClass() );
37 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = nullptr;
38 Если (TSharedPtr<IDetailsView> DetailsView = InDetailBuilder.GetDetailsViewSharedPtr())
40   Записывает в KeyframeHandler значение DetailsView->GetKeyframeHandler()
43 Если (!ModifiersPropertyHandle.IsValid() || !EnablePropertyHandle.IsValid() || !FreezePropertyHandle.IsValid() || !ProfilingPropertyHandle.IsValid() || !KeyframeHandler.IsValid() || !OperatorStackSubsystem)
50   Завершает вызов без значения
53 Вызывает InDetailBuilder.HideProperty(EnablePropertyHandle)
54 Вызывает InDetailBuilder.HideProperty(FreezePropertyHandle)
55 Вызывает InDetailBuilder.HideProperty(ProfilingPropertyHandle)
57 Объявляет — IDetailPropertyRow* ModifiersRow = InDetailBuilder.EditDefaultProperty(ModifiersPropertyHandle);
59 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjectsWeak;
60 Вызывает InDetailBuilder.GetObjectsBeingCustomized(CustomizedObjectsWeak)
62 Объявляет — TArray<FOperatorStackEditorItemPtr> CustomizedItems;
63 Вызывает Algo::Transform(CustomizedObjectsWeak, CustomizedItems, [](const TWeakObjectPtr<UObject>& InObjectWeak) { return MakeShared<FOperatorStackEditorObjectItem>(InObjectWeak.Get()); })
68 Объявляет — const FOperatorStackEditorContext Context(CustomizedItems);
69 Объявляет — const TSharedRef<SOperatorStackEditorWidget> OperatorStackWidget = OperatorStackSubsystem->GenerateWidget();
70 Вызывает OperatorStackWidget->SetKeyframeHandler(KeyframeHandler)
71 Вызывает OperatorStackWidget->SetContext(Context)
74 Вызывает OperatorStackWidget->SetActiveCustomization(TEXT("Modifiers"))
75 Вызывает OperatorStackWidget->SetToolbarVisibility(false)
77 Операция — ModifiersRow->CustomWidget() .ShouldAutoExpand(true) [ OperatorStackWidget ]
```

<a id="sym-828611"></a>

## FActorModifierCoreEditorDetailCustomization::CustomizeDetails::__anon75c7afc50102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorDetailCustomization.cpp, строка 64 · function

```
FActorModifierCoreEditorDetailCustomization::CustomizeDetails::__anon75c7afc50102(const TWeakObjectPtr<UObject>& InObjectWeak)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — []
65 Возвращает MakeShared<FOperatorStackEditorObjectItem>(InObjectWeak.Get())
```

<a id="sym-828612"></a>

## FActorModifierCoreEditorDetailCustomization::MakeInstance

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorDetailCustomization.h, строка 14 · function

```
TSharedRef<IDetailCustomization> FActorModifierCoreEditorDetailCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FActorModifierCoreEditorDetailCustomization>()
```

<a id="sym-828613"></a>

## FActorModifierCoreEditorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorDetailCustomization.h, строка 20 · prototype

```
void FActorModifierCoreEditorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0829.md#sym-828610)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-828614"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorModifierCoreEditorStackCustomization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-828615"></a>

## UE::ActorModifierCoreEditor::Private::GetStackPropertyTooltip

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 33 · function

```
FText UE::ActorModifierCoreEditor::Private::GetStackPropertyTooltip(FName InPropertyName)
```

AST · строки 33–37

```
35 Объявляет — const FProperty* Property = FindFProperty<FProperty>(UActorModifierCoreStack::StaticClass(), InPropertyName);
36 Возвращает Property ? Property->GetToolTipText() : FText::GetEmpty()
```

<a id="sym-828616"></a>

## UActorModifierCoreEditorStackCustomization::UActorModifierCoreEditorStackCustomization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 41 · function

```
UActorModifierCoreEditorStackCustomization::UActorModifierCoreEditorStackCustomization()
```

AST · строки 41–56

```
42 Инициализирует — : UOperatorStackEditorStackCustomization( TEXT("Modifiers") , LOCTEXT("CustomizationLabel", "Modifiers") , 1 )
49 Вызывает RegisterCustomizationFor(UActorModifierCoreBase::StaticClass())
52 Вызывает UActorModifierCoreStack::OnModifierAdded().AddUObject(this, &UActorModifierCoreEditorStackCustomization::OnModifierAdded)
53 Вызывает UActorModifierCoreStack::OnModifierMoved().AddUObject(this, &UActorModifierCoreEditorStackCustomization::OnModifierUpdated)
54 Вызывает UActorModifierCoreStack::OnModifierRemoved().AddUObject(this, &UActorModifierCoreEditorStackCustomization::OnModifierRemoved)
55 Вызывает UActorModifierCoreStack::OnModifierReplaced().AddUObject(this, &UActorModifierCoreEditorStackCustomization::OnModifierUpdated)
```

<a id="sym-828617"></a>

## UActorModifierCoreEditorStackCustomization::~UActorModifierCoreEditorStackCustomization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 58 · function

```
UActorModifierCoreEditorStackCustomization::~UActorModifierCoreEditorStackCustomization()
```

AST · строки 58–64

```
60 Вызывает UActorModifierCoreStack::OnModifierAdded().RemoveAll(this)
61 Вызывает UActorModifierCoreStack::OnModifierMoved().RemoveAll(this)
62 Вызывает UActorModifierCoreStack::OnModifierRemoved().RemoveAll(this)
63 Вызывает UActorModifierCoreStack::OnModifierReplaced().RemoveAll(this)
```

<a id="sym-828618"></a>

## UActorModifierCoreEditorStackCustomization::GetRootItem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 66 · function

```
bool UActorModifierCoreEditorStackCustomization::GetRootItem(const FOperatorStackEditorContext & InContext,FOperatorStackEditorItemPtr & OutRootItem) const
```

AST · строки 66–116

```
68 Объявляет — TArray<FOperatorStackEditorItemPtr> RootItems;
71 Перебор — for (const FOperatorStackEditorItemPtr& Item : InContext.GetItems())
73   Если (!Item.IsValid())
75     Переходит к следующей итерации — continue;
78   Если (Item->IsA<AActor>())
80     Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
82     Перебор — for (const AActor* Actor : Item->GetAsArray<AActor>())
84       Если (UActorModifierCoreStack* Stack = ModifierSubsystem->GetActorModifierStack(Actor))
86         Вызывает RootItems.Add(MakeShared<FOperatorStackEditorObjectItem>(Stack))
90   Иначе
90     Если (Item->IsA<UActorModifierCoreComponent>())
92       Перебор — for (const UActorModifierCoreComponent* Component : Item->GetAsArray<UActorModifierCoreComponent>())
94         Вызывает RootItems.Add(MakeShared<FOperatorStackEditorObjectItem>(Component->GetModifierStack()))
97     Иначе
97       Если (Item->IsA<UActorModifierCoreStack>())
99         Перебор — for (UActorModifierCoreStack* ModifierStack : Item->GetAsArray<UActorModifierCoreStack>())
101           Вызывает RootItems.Add(MakeShared<FOperatorStackEditorObjectItem>(ModifierStack))
104       Иначе
104         Если (Item->IsA<UActorModifierCoreBase>())
106           Перебор — for (const UActorModifierCoreBase* Modifier : Item->GetAsArray<UActorModifierCoreBase>())
108             Вызывает RootItems.Add(MakeShared<FOperatorStackEditorObjectItem>(Modifier->GetRootModifierStack()))
113 Записывает в OutRootItem значение MakeShared<FOperatorStackEditorGroupItem>(RootItems, FOperatorStackEditorItemType(UActorModifierCoreStack::StaticClass(), EOperatorStackEditorItemType::Object))
115 Возвращает Super::GetRootItem(InContext, OutRootItem)
```

<a id="sym-828619"></a>

## UActorModifierCoreEditorStackCustomization::GetChildrenItem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 118 · function

```
bool UActorModifierCoreEditorStackCustomization::GetChildrenItem(const FOperatorStackEditorItemPtr & InItem,TArray<FOperatorStackEditorItemPtr> & OutChildrenItems) const
```

AST · строки 118–169

```
120 Если (InItem->IsA<UActorModifierCoreStack>())
122   Если (InItem->GetValueCount() > 1)
124     Объявляет — TMap<UClass*, int32> ClassToIndex;
125     Объявляет — TArray<TArray<FOperatorStackEditorItemPtr>> Modifiers;
127     Перебор — for (const UActorModifierCoreStack* ModifierStack : InItem->GetAsArray<UActorModifierCoreStack>())
129       Перебор — for (UActorModifierCoreBase* Modifier : ModifierStack->GetModifiers())
131         Если (!IsValid(Modifier))
133           Переходит к следующей итерации — continue;
136         Если (const int32* Index = ClassToIndex.Find(Modifier->GetClass()))
138           Вызывает Modifiers[*Index].Add(MakeShared<FOperatorStackEditorObjectItem>(Modifier))
140         Иначе
142           Объявляет — TArray<FOperatorStackEditorItemPtr> ModifierGroup;
143           Вызывает ModifierGroup.Add(MakeShared<FOperatorStackEditorObjectItem>(Modifier))
144           Объявляет — int32 GroupIndex = Modifiers.Add(ModifierGroup);
145           Вызывает ClassToIndex.Add(Modifier->GetClass(), GroupIndex)
150     Цикл — for (int32 Index = 0; Index < Modifiers.Num(); Index++)
152       Объявляет — const UClass* const* ModifierClass = ClassToIndex.FindKey(Index);
153       Вызывает OutChildrenItems.Add(MakeShared<FOperatorStackEditorGroupItem>(Modifiers[Index], FOperatorStackEditorItemType(*ModifierClass, EOperatorStackEditorItemType::Object)))
156   Иначе
158     Перебор — for (UActorModifierCoreBase* Modifier : InItem->Get<UActorModifierCoreStack>(0)->GetModifiers())
160       Если (IsValid(Modifier))
162         Вызывает OutChildrenItems.Add(MakeShared<FOperatorStackEditorObjectItem>(Modifier))
168 Возвращает Super::GetChildrenItem(InItem, OutChildrenItems)
```

<a id="sym-828620"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeStackHeader

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 171 · function

```
void UActorModifierCoreEditorStackCustomization::CustomizeStackHeader(const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

AST · строки 171–208

```
173 Если (!InItemTree.GetContext().GetItems().IsEmpty())
175   Объявляет — static const FName AddModifierMenuName = TEXT("AddModifierMenu");
176   Если (!UToolMenus::Get()->IsMenuRegistered(AddModifierMenuName))
178     Объявляет — UToolMenu* const AddModifierMenu = UToolMenus::Get()->RegisterMenu(AddModifierMenuName, NAME_None, EMultiBoxType::Menu);
179     Вызывает AddModifierMenu->AddDynamicSection(TEXT("PopulateAddModifierMenu"), FNewToolMenuDelegate::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::FillStackHeaderMenu))
183   Объявляет — TSet<FString> PinnedKeywords;
184   Перебор — for (FOperatorStackEditorItemPtr Item : InItemTree.GetAllItems())
186     Если (Item.IsValid() && Item->IsA<UActorModifierCoreBase>())
188       Объявляет — const UActorModifierCoreBase* Modifier = Item->Get<UActorModifierCoreBase>(0);
190       Если (Modifier && !Modifier->IsModifierStack())
192         Вызывает PinnedKeywords.Add(Modifier->GetModifierCategory().ToString())
197   Вызывает InHeaderBuilder .SetToolMenu( AddModifierMenuName , LOCTEXT("AddModifiersMenu", "Add Modifiers") , FAppStyle::GetBrush("Icons.Plus") ) .SetSearchAllowed(true) .SetSearchPinnedKeywords(PinnedKeywords)
207 Вызывает Super::CustomizeStackHeader(InItemTree, InHeaderBuilder)
```

<a id="sym-828621"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemHeader

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 210 · function

```
void UActorModifierCoreEditorStackCustomization::CustomizeItemHeader(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

AST · строки 210–347

```
212 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
215 Если (InItem->IsA<UActorModifierCoreBase>() && InItem->HasValue(0))
217   Объявляет — FBoolProperty* ModifierEnableProperty = FindFProperty<FBoolProperty>(UActorModifierCoreBase::StaticClass(), GET_MEMBER_NAME_CHECKED(UActorModifierCoreBase, bModifierEnabled));
220   Объявляет — const TSharedPtr<FUICommandList> Commands = CreateModifierCommands(InItem);
223   Объявляет — static const FName HeaderModifierMenuName = TEXT("HeaderModifierMenu");
224   Если (!UToolMenus::Get()->IsMenuRegistered(HeaderModifierMenuName))
226     Объявляет — UToolMenu* const HeaderModifierMenu = UToolMenus::Get()->RegisterMenu(HeaderModifierMenuName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
227     Вызывает HeaderModifierMenu->AddDynamicSection(TEXT("FillHeaderModifierMenu"), FNewToolMenuDelegate::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::FillItemHeaderActionMenu))
231   Объявляет — static const FName ContextModifierMenuName = TEXT("ContextModifierMenu");
232   Если (!UToolMenus::Get()->IsMenuRegistered(ContextModifierMenuName))
234     Объявляет — UToolMenu* const ContextModifierMenu = UToolMenus::Get()->RegisterMenu(ContextModifierMenuName, NAME_None, EMultiBoxType::Menu);
235     Вызывает ContextModifierMenu->AddDynamicSection(TEXT("FillContextModifierMenu"), FNewToolMenuDelegate::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::FillItemContextActionMenu))
239   Объявляет — UActorModifierCoreBase* Modifier = InItem->Get<UActorModifierCoreBase>(0);
241   Объявляет — TSet<FString> SearchKeywords { Modifier->GetModifierName().ToString(), Modifier->GetModifierCategory().ToString() };
247   Объявляет — FSlateIcon ModifierIcon = FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass());
248   Объявляет — FLinearColor ModifierColor = FLinearColor::Transparent;
249   Объявляет — FText ModifierTooltip = FText::GetEmpty();
251   Вызывает ModifierSubsystem->ProcessModifierMetadata(Modifier->GetModifierName(), [&SearchKeywords, &ModifierIcon, &ModifierColor, &ModifierTooltip](const FActorModifierCoreMetadata& InMetadata) { ModifierIcon = InMetadata.GetIcon(); ModifierColor = InMetadata.GetColor(); ModifierTooltip = InMetadata.GetDescription(); SearchKeywords.Add(InMetadata.GetDisplayName().ToString()); return true; })
260   Объявляет — const bool bIsStack = InItem->IsA<UActorModifierCoreStack>();
263   Объявляет — TAttribute<EOperatorStackEditorMessageType> MessageType = EOperatorStackEditorMessageType::None;
264   Объявляет — TAttribute<FText> MessageText = FText::GetEmpty();
265   Объявляет — FText HeaderLabel = bIsStack ? LOCTEXT("ModifierStackHeaderLabel", "Modifiers") : FText::FromName(Modifier->GetModifierName());
269   Вызывает ModifierSubsystem->ProcessModifierMetadata( Modifier->GetModifierName(), [&HeaderLabel](const FActorModifierCoreMetadata& InMetadata)->bool { HeaderLabel = InMetadata.GetDisplayName(); return true; } )
278   Если (InItem->GetValueCount() > 1)
280     Записывает в HeaderLabel значение FText::Format(LOCTEXT("ModifiersHeaderLabel", "{0} ({1})"), HeaderLabel, FText::AsNumber(InItem->GetValueCount()))
282     Если (bIsStack)
284       Записывает в MessageType значение EOperatorStackEditorMessageType::Info
285       Записывает в MessageText значение LOCTEXT("MultiModifierView", "You are viewing multiple items")
288   Иначе
288     Если (!bIsStack)
290       Объявляет — TWeakObjectPtr<UActorModifierCoreBase> ModifierWeak(Modifier);
292       Записывает в MessageType значение TAttribute<EOperatorStackEditorMessageType>::CreateLambda([ModifierWeak]() { if (const UActorModifierCoreBase* Modifier = ModifierWeak.Get()) { if (Modifier->GetModifierLastStatus().GetStatus() == EActorModifierCoreStatus::Warning) { return EOperatorStackEditorMessageType::Warning; } if (Modifier->GetModifierLastStatus().GetStatus() == EActorModifierCoreStatus::Error) { return EOperatorStackEditorMessageType::Error; } if (!Modifier->IsModifierEnabled()) { return EOperatorStackEditorMessageType::Warning; } } return EOperatorStackEditorMessageType::None; })
315       Записывает в MessageText значение TAttribute<FText>::CreateLambda([ModifierWeak]() { if (const UActorModifierCoreBase* Modifier = ModifierWeak.Get()) { if (!Modifier->IsModifierEnabled()) { return LOCTEXT("ModifierDisabled", "Modifier disabled"); } return Modifier->GetModifierLastStatus().GetStatusMessage(); } return FText::GetEmpty(); })
331   Вызывает InHeaderBuilder .SetSearchAllowed(true) .SetSearchKeywords(SearchKeywords) .SetExpandable(!bIsStack) .SetIcon(ModifierIcon.GetIcon()) .SetLabel(HeaderLabel) .SetTooltip(ModifierTooltip) .SetBorderColor(ModifierColor) .SetProperty(ModifierEnableProperty) .SetCommandList(Commands) .SetToolbarMenu(HeaderModifierMenuName) .SetContextMenu(ContextModifierMenuName) .SetMessageBox(MessageType, MessageText)
346 Вызывает Super::CustomizeItemHeader(InItem, InItemTree, InHeaderBuilder)
```

<a id="sym-828622"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 252 · function

```
UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880102(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 252–258

```
251 Захват лямбды — [&SearchKeywords, &ModifierIcon, &ModifierColor, &ModifierTooltip]
253 Записывает в ModifierIcon значение InMetadata.GetIcon()
254 Записывает в ModifierColor значение InMetadata.GetColor()
255 Записывает в ModifierTooltip значение InMetadata.GetDescription()
256 Вызывает SearchKeywords.Add(InMetadata.GetDisplayName().ToString())
257 Возвращает true
```

<a id="sym-828623"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880202

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 272 · function

```
bool UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880202(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 272–275

```
271 Захват лямбды — [&HeaderLabel]
273 Записывает в HeaderLabel значение InMetadata.GetDisplayName()
274 Возвращает true
```

<a id="sym-828624"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880302

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 293 · function

```
UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880302()
```

Лямбда AST · строки 293–313

```
292 Захват лямбды — [ModifierWeak]
294 Если (const UActorModifierCoreBase* Modifier = ModifierWeak.Get())
296   Если (Modifier->GetModifierLastStatus().GetStatus() == EActorModifierCoreStatus::Warning)
298     Возвращает EOperatorStackEditorMessageType::Warning
301   Если (Modifier->GetModifierLastStatus().GetStatus() == EActorModifierCoreStatus::Error)
303     Возвращает EOperatorStackEditorMessageType::Error
306   Если (!Modifier->IsModifierEnabled())
308     Возвращает EOperatorStackEditorMessageType::Warning
312 Возвращает EOperatorStackEditorMessageType::None
```

<a id="sym-828625"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880402

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 316 · function

```
UActorModifierCoreEditorStackCustomization::CustomizeItemHeader::__anon187a88880402()
```

Лямбда AST · строки 316–328

```
315 Захват лямбды — [ModifierWeak]
317 Если (const UActorModifierCoreBase* Modifier = ModifierWeak.Get())
319   Если (!Modifier->IsModifierEnabled())
321     Возвращает LOCTEXT("ModifierDisabled", "Modifier disabled")
324   Возвращает Modifier->GetModifierLastStatus().GetStatusMessage()
327 Возвращает FText::GetEmpty()
```

<a id="sym-828626"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemBody

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 349 · function

```
void UActorModifierCoreEditorStackCustomization::CustomizeItemBody(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorBodyBuilder & InBodyBuilder)
```

AST · строки 349–368

```
352 Если (InItem->IsA<UActorModifierCoreBase>())
354   Объявляет — FBoolProperty* ModifierEnableProperty = FindFProperty<FBoolProperty>(UActorModifierCoreBase::StaticClass(), GET_MEMBER_NAME_CHECKED(UActorModifierCoreBase, bModifierEnabled));
355   Объявляет — FBoolProperty* StackFrozenProperty = FindFProperty<FBoolProperty>(UActorModifierCoreStack::StaticClass(), GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, bModifierStackFrozen));
356   Объявляет — FBoolProperty* ProfilingEnableProperty = FindFProperty<FBoolProperty>(UActorModifierCoreStack::StaticClass(), GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, bModifierProfiling));
358   Объявляет — const bool bIsStack = InItem->IsA<UActorModifierCoreStack>();
360   Вызывает InBodyBuilder .SetShowDetailsView(!bIsStack) .DisallowProperty(ModifierEnableProperty) .DisallowProperty(StackFrozenProperty) .DisallowProperty(ProfilingEnableProperty)
367 Вызывает Super::CustomizeItemBody(InItem, InItemTree, InBodyBuilder)
```

<a id="sym-828627"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemFooter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 370 · function

```
void UActorModifierCoreEditorStackCustomization::CustomizeItemFooter(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorFooterBuilder & InFooterBuilder)
```

AST · строки 370–389

```
373 Если (InItemTree.GetRootItem()->GetValueCount() == 1 && InItem->IsA<UActorModifierCoreBase>())
375   Объявляет — const UActorModifierCoreBase* Modifier = InItem->Get<UActorModifierCoreBase>(0);
376   Объявляет — const TSharedPtr<FActorModifierCoreProfiler> Profiler = Modifier->GetProfiler();
377   Объявляет — UActorModifierCoreEditorSubsystem* ExtensionSubsystem = UActorModifierCoreEditorSubsystem::Get();
379   Если (Profiler.IsValid())
381     Объявляет — const TSharedPtr<SWidget> Widget = ExtensionSubsystem->CreateProfilerWidget(Profiler);
383     Вызывает InFooterBuilder .SetCustomWidget(Widget)
388 Вызывает Super::CustomizeItemFooter(InItem, InItemTree, InFooterBuilder)
```

<a id="sym-828628"></a>

## UActorModifierCoreEditorStackCustomization::OnIsItemDraggable

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 391 · function

```
bool UActorModifierCoreEditorStackCustomization::OnIsItemDraggable(const FOperatorStackEditorItemPtr & InDragItem)
```

AST · строки 391–400

```
393 Если (InDragItem->IsA<UActorModifierCoreBase>() && InDragItem->GetValueCount() == 1)
395   Объявляет — const bool bIsStack = InDragItem->IsA<UActorModifierCoreStack>();
396   Возвращает !bIsStack
399 Возвращает Super::OnIsItemDraggable(InDragItem)
```

<a id="sym-828629"></a>

## UActorModifierCoreEditorStackCustomization::OnItemCanAcceptDrop

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 402 · function

```
TOptional<EItemDropZone> UActorModifierCoreEditorStackCustomization::OnItemCanAcceptDrop(const TArray<FOperatorStackEditorItemPtr> & InDraggedItems,const FOperatorStackEditorItemPtr & InDropZoneItem,EItemDropZone InZone)
```

AST · строки 402–447

```
404 Если (!InDropZoneItem->IsA<UActorModifierCoreBase>() || InDropZoneItem->GetValueCount() != 1)
407   Возвращает Super::OnItemCanAcceptDrop(InDraggedItems, InDropZoneItem, InZone)
410 Объявляет — TSet<UActorModifierCoreBase*> DraggedModifiers;
411 Перебор — for (const FOperatorStackEditorItemPtr& Item : InDraggedItems)
413   Если (!Item.IsValid() || !Item->IsA<UActorModifierCoreBase>() || Item->GetValueCount() != 1)
417     Переходит к следующей итерации — continue;
420   Если (UActorModifierCoreBase* Modifier = Item->Get<UActorModifierCoreBase>(0))
422     Если (!Modifier->IsModifierStack())
424       Вызывает DraggedModifiers.Add(Modifier)
429 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
430 Объявляет — UActorModifierCoreBase* DropModifier = InDropZoneItem->Get<UActorModifierCoreBase>(0);
432 Если (IsValid(ModifierSubsystem) && IsValid(DropModifier->GetModifiedActor()))
434   Объявляет — TArray<UActorModifierCoreBase*> MoveModifiers;
435   Объявляет — TArray<UActorModifierCoreBase*> CloneModifiers;
436   Объявляет — const EActorModifierCoreStackPosition Position = InZone == EItemDropZone::AboveItem ? EActorModifierCoreStackPosition::Before : EActorModifierCoreStackPosition::After;
438   Вызывает ModifierSubsystem->GetSortedModifiers(DraggedModifiers, DropModifier->GetModifiedActor(), DropModifier, Position, MoveModifiers, CloneModifiers)
440   Если (!MoveModifiers.IsEmpty())
442     Возвращает InZone
446 Возвращает Super::OnItemCanAcceptDrop(InDraggedItems, InDropZoneItem, InZone)
```

<a id="sym-828630"></a>

## UActorModifierCoreEditorStackCustomization::OnDropItem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 449 · function

```
void UActorModifierCoreEditorStackCustomization::OnDropItem(const TArray<FOperatorStackEditorItemPtr> & InDraggedItems,const FOperatorStackEditorItemPtr & InDropZoneItem,EItemDropZone InZone)
```

AST · строки 449–513

```
451 Если (!InDropZoneItem->IsA<UActorModifierCoreBase>() || InDropZoneItem->GetValueCount() != 1)
454   Завершает вызов без значения
457 Объявляет — TSet<UActorModifierCoreBase*> DraggedModifiers;
458 Перебор — for (const FOperatorStackEditorItemPtr& Item : InDraggedItems)
460   Если (!Item.IsValid() || !Item->IsA<UActorModifierCoreBase>() || Item->GetValueCount() != 1)
464     Переходит к следующей итерации — continue;
467   Если (UActorModifierCoreBase* Modifier = Item->Get<UActorModifierCoreBase>(0))
469     Если (!Modifier->IsModifierStack())
471       Вызывает DraggedModifiers.Add(Modifier)
476 Объявляет — const UActorModifierCoreSubsystem* const ModifierSubsystem = UActorModifierCoreSubsystem::Get();
477 Объявляет — UActorModifierCoreBase* DropModifier = InDropZoneItem->Get<UActorModifierCoreBase>(0);
479 Если (!IsValid(ModifierSubsystem) || !IsValid(DropModifier->GetModifiedActor()))
481   Завершает вызов без значения
484 Объявляет — TArray<UActorModifierCoreBase*> MoveModifiers;
485 Объявляет — TArray<UActorModifierCoreBase*> CloneModifiers;
486 Объявляет — const EActorModifierCoreStackPosition Position = InZone == EItemDropZone::AboveItem ? EActorModifierCoreStackPosition::Before : EActorModifierCoreStackPosition::After;
488 Вызывает ModifierSubsystem->GetSortedModifiers(DraggedModifiers, DropModifier->GetModifiedActor(), DropModifier, Position, MoveModifiers, CloneModifiers)
490 Если (MoveModifiers.IsEmpty())
492   Завершает вызов без значения
495 Объявляет — FText FailReason;
496 Объявляет — FActorModifierCoreStackMoveOp MoveOp;
497 Записывает в MoveOp.bShouldTransact значение true
498 Записывает в MoveOp.FailReason значение &FailReason
499 Записывает в MoveOp.MovePosition значение Position
500 Записывает в MoveOp.MovePositionContext значение DropModifier
502 Вызывает ModifierSubsystem->MoveModifiers(MoveModifiers, DropModifier->GetModifierStack(), MoveOp)
504 Если (!FailReason.IsEmpty())
506   Объявляет — FNotificationInfo NotificationInfo(FailReason);
507   Записывает в NotificationInfo.ExpireDuration значение 3.f
508   Записывает в NotificationInfo.bFireAndForget значение true
509   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
512 Вызывает Super::OnDropItem(InDraggedItems, InDropZoneItem, InZone)
```

<a id="sym-828631"></a>

## UActorModifierCoreEditorStackCustomization::ShouldFocusCustomization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 515 · function

```
bool UActorModifierCoreEditorStackCustomization::ShouldFocusCustomization(const FOperatorStackEditorContext & InContext) const
```

AST · строки 515–524

```
517 Если (InContext.GetItems().IsEmpty())
519   Возвращает false
522 Возвращает InContext.GetItems().Last().IsValid() && (InContext.GetItems().Last()->IsA<UActorModifierCoreBase>() || InContext.GetItems().Last()->IsA<UActorModifierCoreComponent>())
```

<a id="sym-828632"></a>

## UActorModifierCoreEditorStackCustomization::FillStackHeaderMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 526 · function

```
void UActorModifierCoreEditorStackCustomization::FillStackHeaderMenu(UToolMenu * InToolMenu) const
```

AST · строки 526–567

```
528 Если (!InToolMenu)
530   Завершает вызов без значения
533 Объявляет — UOperatorStackEditorMenuContext* const AddModifierContext = InToolMenu->FindContext<UOperatorStackEditorMenuContext>();
534 Если (!AddModifierContext)
536   Завершает вызов без значения
539 Объявляет — FOperatorStackEditorContextPtr Context = AddModifierContext->GetContext();
540 Если (!Context)
542   Завершает вызов без значения
545 Объявляет — const UActorModifierCoreEditorSubsystem* ModifierExtensionSubsystem = UActorModifierCoreEditorSubsystem::Get();
546 Если (!IsValid(ModifierExtensionSubsystem))
548   Завершает вызов без значения
551 Объявляет — TSet<TWeakObjectPtr<UObject>> ContextObjects;
552 Перебор — for (const FOperatorStackEditorItemPtr& ContextItem : Context->GetItems())
554   Если (ContextItem->IsA<UObject>())
556     Перебор — for (UObject* ContextObject : ContextItem->GetAsArray<UObject>())
558       Вызывает ContextObjects.Add(ContextObject)
563 Объявляет — const FActorModifierCoreEditorMenuContext MenuContext(ContextObjects);
564 Объявляет — FActorModifierCoreEditorMenuOptions MenuOptions(EActorModifierCoreEditorMenuType::Add);
565 Вызывает MenuOptions.CreateSubMenu(false)
566 Вызывает ModifierExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, MenuOptions)
```

<a id="sym-828633"></a>

## UActorModifierCoreEditorStackCustomization::FillItemHeaderActionMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 569 · function

```
void UActorModifierCoreEditorStackCustomization::FillItemHeaderActionMenu(UToolMenu * InToolMenu) const
```

AST · строки 569–634

```
571 Объявляет — using namespace UE::ActorModifierCoreEditor;
573 Если (!InToolMenu)
575   Завершает вызов без значения
578 Объявляет — const UOperatorStackEditorMenuContext* const MenuContext = InToolMenu->FindContext<UOperatorStackEditorMenuContext>();
579 Если (!MenuContext)
581   Завершает вызов без значения
584 Объявляет — const FOperatorStackEditorItemPtr ItemContext = MenuContext->GetItem();
585 Если (!ItemContext)
587   Завершает вызов без значения
591 Если (ItemContext->IsA<UActorModifierCoreStack>())
593   Объявляет — const FToolMenuEntry FreezeModifierStackAction = FToolMenuEntry::InitToolBarButton( TEXT("FreezeModifierStackMenuEntry") , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::ToggleModifierStackFrozenAction, ItemContext) , FCanExecuteAction() , FIsActionChecked::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::IsModifierStackFrozen, ItemContext)) , FText::GetEmpty() , Private::GetStackPropertyTooltip(GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, bModifierStackFrozen)) , FSlateIcon(FActorModifierCoreEditorStyle::Get().GetStyleSetName(), "FreezeStack") , EUserInterfaceActionType::ToggleButton );
604   Вызывает InToolMenu->AddMenuEntry(FreezeModifierStackAction.Name, FreezeModifierStackAction)
606   Объявляет — const FToolMenuEntry EnableProfilingModifierAction = FToolMenuEntry::InitToolBarButton( TEXT("EnableProfilingModifierMenuEntry") , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::ToggleModifierProfilingAction, ItemContext) , FCanExecuteAction() , FIsActionChecked::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::IsModifierProfiling, ItemContext)) , FText::GetEmpty() , FText::GetEmpty() , FSlateIcon(FActorModifierCoreEditorStyle::Get().GetStyleSetName(), "Profiling") , EUserInterfaceActionType::ToggleButton );
618   Вызывает InToolMenu->AddMenuEntry(EnableProfilingModifierAction.Name, EnableProfilingModifierAction)
622 Объявляет — const FToolMenuEntry RemoveModifierAction = FToolMenuEntry::InitToolBarButton( TEXT("RemoveModifierMenuEntry") , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::RemoveModifierAction, ItemContext) , FCanExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::CanRemoveModifier, ItemContext) ) , FText::GetEmpty() , FText::GetEmpty() , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete") );
633 Вызывает InToolMenu->AddMenuEntry(RemoveModifierAction.Name, RemoveModifierAction)
```

<a id="sym-828634"></a>

## UActorModifierCoreEditorStackCustomization::FillItemContextActionMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 636 · function

```
void UActorModifierCoreEditorStackCustomization::FillItemContextActionMenu(UToolMenu * InToolMenu) const
```

AST · строки 636–713

```
638 Объявляет — using namespace UE::ActorModifierCoreEditor;
640 Если (!InToolMenu)
642   Завершает вызов без значения
645 Объявляет — const UOperatorStackEditorMenuContext* const MenuContext = InToolMenu->FindContext<UOperatorStackEditorMenuContext>();
646 Если (!MenuContext)
648   Завершает вызов без значения
651 Объявляет — const FOperatorStackEditorItemPtr ItemContext = MenuContext->GetItem();
652 Если (!ItemContext)
654   Завершает вызов без значения
657 Если (ItemContext->IsA<UActorModifierCoreStack>())
659   Объявляет — const FToolMenuEntry FreezeModifierStackAction = FToolMenuEntry::InitMenuEntry( TEXT("FreezeModifierStackMenuEntry") , LOCTEXT("FreezeModifierStack", "Freeze Modifier Stack") , Private::GetStackPropertyTooltip(GET_MEMBER_NAME_CHECKED(UActorModifierCoreStack, bModifierStackFrozen)) , FSlateIcon(FActorModifierCoreEditorStyle::Get().GetStyleSetName(), "FreezeStack") , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::ToggleModifierStackFrozenAction, ItemContext) , FCanExecuteAction() , FIsActionChecked::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::IsModifierStackFrozen, ItemContext)) , EUserInterfaceActionType::ToggleButton );
671   Вызывает InToolMenu->AddMenuEntry(FreezeModifierStackAction.Name, FreezeModifierStackAction)
673   Объявляет — const FToolMenuEntry EnableProfilingModifierAction = FToolMenuEntry::InitMenuEntry( TEXT("EnableProfilingModifierMenuEntry") , LOCTEXT("EnableProfilingModifier", "Toggle profiling") , FText::GetEmpty() , FSlateIcon(FActorModifierCoreEditorStyle::Get().GetStyleSetName(), "Profiling") , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::ToggleModifierProfilingAction, ItemContext) , FCanExecuteAction() , FIsActionChecked::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::IsModifierProfiling, ItemContext)) , EUserInterfaceActionType::ToggleButton);
684   Вызывает InToolMenu->AddMenuEntry(EnableProfilingModifierAction.Name, EnableProfilingModifierAction)
689 Объявляет — TSharedPtr<const FUICommandList> Commands;
690 Объявляет — const TSharedPtr<FUICommandInfo> Command = FGenericCommands::Get().Delete;
691 Вызывает InToolMenu->Context.GetActionForCommand(Command, Commands)
692 Объявляет — const FToolMenuEntry RemoveModifierMenuEntry = FToolMenuEntry::InitMenuEntryWithCommandList(Command, Commands);
693 Вызывает InToolMenu->AddMenuEntry(RemoveModifierMenuEntry.Name, RemoveModifierMenuEntry)
698 Объявляет — TSharedPtr<const FUICommandList> Commands;
699 Объявляет — const TSharedPtr<FUICommandInfo> Command = FGenericCommands::Get().Copy;
700 Вызывает InToolMenu->Context.GetActionForCommand(Command, Commands)
701 Объявляет — const FToolMenuEntry CopyModifierMenuEntry = FToolMenuEntry::InitMenuEntryWithCommandList(Command, Commands);
702 Вызывает InToolMenu->AddMenuEntry(CopyModifierMenuEntry.Name, CopyModifierMenuEntry)
707 Объявляет — TSharedPtr<const FUICommandList> Commands;
708 Объявляет — const TSharedPtr<FUICommandInfo> Command = FGenericCommands::Get().Paste;
709 Вызывает InToolMenu->Context.GetActionForCommand(Command, Commands)
710 Объявляет — const FToolMenuEntry PasteModifierMenuEntry = FToolMenuEntry::InitMenuEntryWithCommandList(Command, Commands);
711 Вызывает InToolMenu->AddMenuEntry(PasteModifierMenuEntry.Name, PasteModifierMenuEntry)
```

<a id="sym-828635"></a>

## UActorModifierCoreEditorStackCustomization::CanRemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 715 · function

```
bool UActorModifierCoreEditorStackCustomization::CanRemoveModifier(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 715–737

```
717 Если (!InItem.IsValid() || !InItem->HasValue())
719   Возвращает false
722 Перебор — for (UActorModifierCoreBase* Modifier : InItem->GetAsArray<UActorModifierCoreBase>())
724   Если (!Modifier)
726     Переходит к следующей итерации — continue;
729   Объявляет — const UActorModifierCoreStack* const ModifierStack = Modifier->GetModifierStack();
730   Если (ModifierStack && ModifierStack->IsModifierStackFrozen())
732     Возвращает false
736 Возвращает true
```

<a id="sym-828636"></a>

## UActorModifierCoreEditorStackCustomization::RemoveModifierAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 739 · function

```
void UActorModifierCoreEditorStackCustomization::RemoveModifierAction(FOperatorStackEditorItemPtr InItem) const
```

AST с фрагментами · строки 739–780

```
741 Если (!CanRemoveModifier(InItem))
743   Завершает вызов без значения
746 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
748 Если (!IsValid(ModifierSubsystem))
750   Завершает вызов без значения
753 Если (InItem->IsA<UActorModifierCoreStack>())
755   Объявляет — const TSet<UActorModifierCoreStack*> ModifierStacks(InItem->GetAsArray<UActorModifierCoreStack>());
757   Если (!ModifierSubsystem->RemoveModifierStacks(ModifierStacks, /** Transact */true))
759     Вызывает UE_LOGF(LogActorModifierCoreEditorStackCustomization, Warning, "Could not remove modifier stacks from actors")
762 Иначе
764   Объявляет — TSet<UActorModifierCoreBase*> Modifiers;
765   Вызывает Modifiers.Append(InItem->GetAsArray<UActorModifierCoreBase>())
767   Объявляет — FText OutFailReason;
768   Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
769   Записывает в RemoveOp.bShouldTransact значение true
770   Записывает в RemoveOp.FailReason значение &OutFailReason
772   Если (!ModifierSubsystem->RemoveModifiers(Modifiers, RemoveOp))
774     Объявляет — FNotificationInfo NotificationInfo(OutFailReason);
775     Записывает в NotificationInfo.ExpireDuration значение 3.0f
776     Записывает в NotificationInfo.bFireAndForget значение true
777     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-828637"></a>

## UActorModifierCoreEditorStackCustomization::CanCopyModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 782 · function

```
bool UActorModifierCoreEditorStackCustomization::CanCopyModifier(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 782–790

```
784 Если (!InItem.IsValid() || !InItem->HasValue() || InItem->GetValueCount() != 1)
786   Возвращает false
789 Возвращает true
```

<a id="sym-828638"></a>

## UActorModifierCoreEditorStackCustomization::CopyModifierAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 792 · function

```
void UActorModifierCoreEditorStackCustomization::CopyModifierAction(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 792–832

```
794 Если (!CanCopyModifier(InItem))
796   Завершает вызов без значения
800 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonModifiers;
801 Перебор — for (UActorModifierCoreBase* Modifier : InItem->GetAsArray<UActorModifierCoreBase>())
803   Объявляет — TMap<FName, FString> ModifierPropertiesHandlesMap;
804   Если (!CreatePropertiesHandlesMapFromModifier(Modifier, ModifierPropertiesHandlesMap))
806     Переходит к следующей итерации — continue;
809   Объявляет — FActorModifierCoreEditorPropertiesWrapper ModifierPropertiesWrapper;
810   Записывает в ModifierPropertiesWrapper.ModifierName значение Modifier->GetModifierName()
811   Записывает в ModifierPropertiesWrapper.PropertiesHandlesAsStringMap значение ModifierPropertiesHandlesMap
813   Объявляет — TSharedRef<FJsonObject> PropertiesJsonObject = MakeShared<FJsonObject>();
814   Вызывает FJsonObjectConverter::UStructToJsonObject(FActorModifierCoreEditorPropertiesWrapper::StaticStruct(), &ModifierPropertiesWrapper, PropertiesJsonObject, 0 /* CheckFlags */, 0 /* SkipFlags */)
815   Вызывает JsonModifiers.Add(MakeShared<FJsonValueObject>(PropertiesJsonObject))
818 Объявляет — FString SerializedString;
819 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&SerializedString);
820 Если (!FJsonSerializer::Serialize(JsonModifiers, Writer))
822   Вызывает UE_LOGF(LogActorModifierCoreEditorStackCustomization, Warning, "Unable to serialize the selected modifier(s) into Json format")
823   Завершает вызов без значения
827 Записывает в SerializedString значение *FString::Printf(TEXT("%s%s") , *PropertiesWrapperPrefix , *SerializedString)
831 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SerializedString)
```

<a id="sym-828639"></a>

## UActorModifierCoreEditorStackCustomization::CanPasteModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 834 · function

```
bool UActorModifierCoreEditorStackCustomization::CanPasteModifier(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 834–845

```
836 Если (!InItem.IsValid() || !InItem->HasValue() || InItem->GetValueCount() != 1)
838   Возвращает false
841 Объявляет — FString ClipboardContent;
842 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
844 Возвращает ClipboardContent.StartsWith(PropertiesWrapperPrefix)
```

<a id="sym-828640"></a>

## UActorModifierCoreEditorStackCustomization::PasteModifierAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 847 · function

```
void UActorModifierCoreEditorStackCustomization::PasteModifierAction(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 847–914

```
849 Если (!CanPasteModifier(InItem))
851   Завершает вызов без значения
855 Объявляет — TArray<FActorModifierCoreEditorPropertiesWrapper> ModifierPropertiesWrapper;
856 Если (!GetModifierPropertiesWrapperFromClipboard(ModifierPropertiesWrapper))
858   Завершает вызов без значения
861 Объявляет — const FName ModifierName = ModifierPropertiesWrapper[0].ModifierName;
862 Объявляет — TArray<UActorModifierCoreBase*> TargetModifiers;
864 Если (InItem->IsA<UActorModifierCoreStack>())
866   Объявляет — TSet<AActor*> Actors;
867   Перебор — for (const UActorModifierCoreStack* ModifierStack : InItem->GetAsArray<UActorModifierCoreStack>())
869     Вызывает Actors.Add(ModifierStack->GetModifiedActor())
872   Если (!AddModifierFromClipboard(Actors, ModifierName, TargetModifiers))
874     Завершает вызов без значения
877 Иначе
879   Записывает в TargetModifiers значение InItem->GetAsArray<UActorModifierCoreBase>()
882 Если (TargetModifiers.Num() != ModifierPropertiesWrapper.Num())
884   Вызывает UE_LOGF(LogActorModifierCoreEditorStackCustomization, Warning, "Unable to set properties from %ls modifier due to target modifiers (%i) and modifiers properties (%i) count mismatch", *ModifierName.ToString(), TargetModifiers.Num(), ModifierPropertiesWrapper.Num())
885   Завершает вызов без значения
888 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteModifierProperties", "Paste Modifier Properties"));
890 Цикл — for (int32 Index = 0; Index < TargetModifiers.Num(); Index++)
892   Объявляет — UActorModifierCoreBase* TargetModifier = TargetModifiers[Index];
894   Если (!IsValid(TargetModifier))
896     Переходит к следующей итерации — continue;
899   Объявляет — const FActorModifierCoreEditorPropertiesWrapper ModifierProperties = ModifierPropertiesWrapper[Index];
901   Если (ModifierName == TargetModifier->GetModifierName())
903     Вызывает TargetModifier->Modify()
904     Вызывает UpdateModifierFromPropertiesHandlesMap(TargetModifier, ModifierProperties.PropertiesHandlesAsStringMap)
906   Иначе
908     Объявляет — const FString SourceModifierName = ModifierProperties.ModifierName.ToString();
909     Объявляет — const FString DestinationModifierName = TargetModifier->GetModifierName().ToString();
911     Вызывает UE_LOGF(LogActorModifierCoreEditorStackCustomization, Warning, "Unable to copy properties from %ls modifier to %ls modifier", *SourceModifierName, *DestinationModifierName)
```

<a id="sym-828641"></a>

## UActorModifierCoreEditorStackCustomization::IsModifierStackFrozen

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 916 · function

```
bool UActorModifierCoreEditorStackCustomization::IsModifierStackFrozen(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 916–932

```
918 Если (!InItem.IsValid() || !InItem->HasValue())
920   Возвращает false
923 Перебор — for (const UActorModifierCoreStack* ModifierStack : InItem->GetAsArray<UActorModifierCoreStack>())
925   Если (ModifierStack && ModifierStack->IsModifierStackFrozen())
927     Возвращает true
931 Возвращает false
```

<a id="sym-828642"></a>

## UActorModifierCoreEditorStackCustomization::ToggleModifierStackFrozenAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 934 · function

```
void UActorModifierCoreEditorStackCustomization::ToggleModifierStackFrozenAction(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 934–949

```
936 Если (!InItem.IsValid() || !InItem->HasValue())
938   Завершает вызов без значения
941 Объявляет — const bool bIsModifierFrozen = IsModifierStackFrozen(InItem);
942 Перебор — for (UActorModifierCoreStack* ModifierStack : InItem->GetAsArray<UActorModifierCoreStack>())
944   Если (ModifierStack)
946     Вызывает ModifierStack->SetModifierStackFrozen(!bIsModifierFrozen)
```

<a id="sym-828643"></a>

## UActorModifierCoreEditorStackCustomization::IsModifierProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 951 · function

```
bool UActorModifierCoreEditorStackCustomization::IsModifierProfiling(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 951–967

```
953 Если (!InItem.IsValid() || !InItem->HasValue())
955   Возвращает false
958 Перебор — for (const UActorModifierCoreStack* ModifierStack : InItem->GetAsArray<UActorModifierCoreStack>())
960   Если (!ModifierStack->IsModifierProfiling())
962     Возвращает false
966 Возвращает true
```

<a id="sym-828644"></a>

## UActorModifierCoreEditorStackCustomization::ToggleModifierProfilingAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 969 · function

```
void UActorModifierCoreEditorStackCustomization::ToggleModifierProfilingAction(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 969–980

```
971 Если (!InItem.IsValid() || !InItem->HasValue())
973   Завершает вызов без значения
976 Перебор — for (UActorModifierCoreStack* ModifierStack : InItem->GetAsArray<UActorModifierCoreStack>())
978   Вызывает ModifierStack->SetModifierProfiling(!ModifierStack->IsModifierProfiling())
```

<a id="sym-828645"></a>

## UActorModifierCoreEditorStackCustomization::OnModifierAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 982 · function

```
void UActorModifierCoreEditorStackCustomization::OnModifierAdded(UActorModifierCoreBase * InModifier,EActorModifierCoreEnableReason InReason)
```

AST · строки 982–988

```
984 Если (InReason == EActorModifierCoreEnableReason::User)
986   Вызывает OnModifierUpdated(InModifier)
```

<a id="sym-828646"></a>

## UActorModifierCoreEditorStackCustomization::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 990 · function

```
void UActorModifierCoreEditorStackCustomization::OnModifierRemoved(UActorModifierCoreBase * InModifier,EActorModifierCoreDisableReason InReason)
```

AST · строки 990–996

```
992 Если (InModifier)
994   Вызывает RefreshActiveSelection(InModifier->GetRootModifierStack(), /** Force */true)
```

<a id="sym-828647"></a>

## UActorModifierCoreEditorStackCustomization::OnModifierUpdated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 998 · function

```
void UActorModifierCoreEditorStackCustomization::OnModifierUpdated(UActorModifierCoreBase * InModifier)
```

AST · строки 998–1005

```
1000 Если (InModifier)
1002   Вызывает RefreshActiveSelection(InModifier->GetRootModifierStack(), /** Force */false)
1003   Вызывает FocusCustomization(InModifier->GetRootModifierStack())
```

<a id="sym-828648"></a>

## UActorModifierCoreEditorStackCustomization::CreateModifierCommands

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 1007 · function

```
TSharedRef<FUICommandList> UActorModifierCoreEditorStackCustomization::CreateModifierCommands(FOperatorStackEditorItemPtr InItem)
```

AST · строки 1007–1033

```
1009 Объявляет — TSharedRef<FUICommandList> Commands = MakeShared<FUICommandList>();
1011 Вызывает Commands->MapAction(FGenericCommands::Get().Copy , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::CopyModifierAction, InItem), FCanExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::CanCopyModifier, InItem) ) )
1018 Вызывает Commands->MapAction(FGenericCommands::Get().Paste , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::PasteModifierAction, InItem), FCanExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::CanPasteModifier, InItem) ) )
1025 Вызывает Commands->MapAction(FGenericCommands::Get().Delete , FUIAction( FExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::RemoveModifierAction, InItem), FCanExecuteAction::CreateUObject(this, &UActorModifierCoreEditorStackCustomization::CanRemoveModifier, InItem) ) )
1032 Возвращает Commands
```

<a id="sym-828649"></a>

## UActorModifierCoreEditorStackCustomization::CreatePropertiesHandlesMapFromModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 1035 · function

```
bool UActorModifierCoreEditorStackCustomization::CreatePropertiesHandlesMapFromModifier(UActorModifierCoreBase * InModifier,TMap<FName,FString> & OutModifierPropertiesHandlesMap) const
```

AST · строки 1035–1076

```
1037 Если (!InModifier)
1039   Возвращает false
1042 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
1045 Объявляет — const FPropertyRowGeneratorArgs RowGeneratorArgs;
1046 Объявляет — const TSharedRef<IPropertyRowGenerator> PropertyRowGenerator = PropertyEditor.CreatePropertyRowGenerator(RowGeneratorArgs);
1048 Объявляет — UObject* ModifierAsObj = Cast<UObject>(InModifier);
1049 Вызывает check(ModifierAsObj)
1051 Вызывает PropertyRowGenerator->SetObjects({ModifierAsObj})
1053 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootTreeNodes = PropertyRowGenerator->GetRootTreeNodes();
1055 Перебор — for (const TSharedRef<IDetailTreeNode>& RootTreeNode : RootTreeNodes)
1057   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildrenNodes;
1058   Вызывает RootTreeNode->GetChildren(ChildrenNodes)
1060   Перебор — for (const TSharedRef<IDetailTreeNode>& Node : ChildrenNodes )
1062     Если (const TSharedPtr<IPropertyHandle>& PropertyHandle = Node->CreatePropertyHandle())
1064       Объявляет — FName PropertyName = PropertyHandle->GetProperty()->NamePrivate;
1066       Объявляет — FString PropertyValueAsString;
1067       Если (PropertyHandle->GetValueAsFormattedString(PropertyValueAsString, PPF_Copy) == FPropertyAccess::Success)
1069         Вызывает OutModifierPropertiesHandlesMap.Add(PropertyName, PropertyValueAsString)
1075 Возвращает true
```

<a id="sym-828650"></a>

## UActorModifierCoreEditorStackCustomization::GetModifierPropertiesWrapperFromClipboard

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 1078 · function

```
bool UActorModifierCoreEditorStackCustomization::GetModifierPropertiesWrapperFromClipboard(TArray<FActorModifierCoreEditorPropertiesWrapper> & OutModifierProperties) const
```

AST · строки 1078–1113

```
1080 Объявляет — FString ClipboardContent;
1081 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
1083 Если (!ClipboardContent.StartsWith(PropertiesWrapperPrefix))
1085   Возвращает false
1089 Вызывает ClipboardContent.RightChopInline(PropertiesWrapperPrefix.Len())
1091 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonModifiers;
1092 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ClipboardContent);
1094 Если (!FJsonSerializer::Deserialize(Reader, JsonModifiers))
1096   Вызывает UE_LOGF(LogActorModifierCoreEditorStackCustomization, Warning, "Unable to deserialize the clipboard text into Json format")
1097   Возвращает false
1100 Если (JsonModifiers.IsEmpty())
1102   Вызывает UE_LOGF(LogActorModifierCoreEditorStackCustomization, Warning, "No Json modifiers data available to paste")
1103   Возвращает false
1106 Если (!FJsonObjectConverter::JsonArrayToUStruct(JsonModifiers, &OutModifierProperties))
1108   Вызывает UE_LOGF(LogActorModifierCoreEditorStackCustomization, Warning, "Invalid Json modifiers properties found")
1109   Возвращает false
1112 Возвращает !OutModifierProperties.IsEmpty()
```

<a id="sym-828651"></a>

## UActorModifierCoreEditorStackCustomization::UpdateModifierFromPropertiesHandlesMap

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 1115 · function

```
bool UActorModifierCoreEditorStackCustomization::UpdateModifierFromPropertiesHandlesMap(UActorModifierCoreBase * InModifier,const TMap<FName,FString> & InModifierPropertiesHandlesMap) const
```

AST · строки 1115–1156

```
1117 Если (!InModifier)
1119   Возвращает false
1122 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
1125 Объявляет — const FPropertyRowGeneratorArgs RowGeneratorArgs;
1126 Объявляет — const TSharedRef<IPropertyRowGenerator> PropertyRowGenerator = PropertyEditor.CreatePropertyRowGenerator(RowGeneratorArgs);
1128 Объявляет — UObject* ModifierAsObj = Cast<UObject>(InModifier);
1129 Вызывает check(ModifierAsObj)
1131 Вызывает PropertyRowGenerator->SetObjects({ModifierAsObj})
1133 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootTreeNodes = PropertyRowGenerator->GetRootTreeNodes();
1135 Перебор — for (const TSharedRef<IDetailTreeNode>& RootTreeNode : RootTreeNodes)
1137   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildrenNodes;
1138   Вызывает RootTreeNode->GetChildren(ChildrenNodes)
1140   Перебор — for (const TSharedRef<IDetailTreeNode>& Node : ChildrenNodes )
1142     Если (const TSharedPtr<IPropertyHandle>& PropertyHandle = Node->CreatePropertyHandle())
1144       Объявляет — FName PropertyName = PropertyHandle->GetProperty()->NamePrivate;
1146       Если (InModifierPropertiesHandlesMap.Contains(PropertyName))
1148         Объявляет — FString PropertyValueAsString = InModifierPropertiesHandlesMap[PropertyName];
1149         Вызывает PropertyHandle->SetValueFromFormattedString(PropertyValueAsString, EPropertyValueSetFlags::InstanceObjects)
1155 Возвращает true
```

<a id="sym-828652"></a>

## UActorModifierCoreEditorStackCustomization::AddModifierFromClipboard

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.cpp, строка 1158 · function

```
bool UActorModifierCoreEditorStackCustomization::AddModifierFromClipboard(const TSet<AActor * > & InActors,FName InModifierName,TArray<UActorModifierCoreBase * > & OutNewModifiers) const
```

AST · строки 1158–1185

```
1160 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
1161 Если (!IsValid(ModifierSubsystem))
1163   Возвращает false
1166 Объявляет — FText OutFailReason;
1167 Объявляет — FActorModifierCoreStackInsertOp AddOp;
1168 Записывает в AddOp.bShouldTransact значение true
1169 Записывает в AddOp.FailReason значение &OutFailReason
1170 Записывает в AddOp.NewModifierName значение InModifierName
1172 Записывает в OutNewModifiers значение ModifierSubsystem->AddActorsModifiers(InActors, AddOp)
1174 Если (!OutFailReason.IsEmpty())
1176   Объявляет — FNotificationInfo NotificationInfo(OutFailReason);
1177   Записывает в NotificationInfo.ExpireDuration значение 3.0f
1178   Записывает в NotificationInfo.bFireAndForget значение true
1179   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
1181   Возвращает false
1184 Возвращает !OutNewModifiers.IsEmpty()
```

<a id="sym-828653"></a>

## UActorModifierCoreEditorStackCustomization::UActorModifierCoreEditorStackCustomization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 38 · prototype

```
UActorModifierCoreEditorStackCustomization::UActorModifierCoreEditorStackCustomization()
```

[Разбор связанной реализации](symbols-0829.md#sym-828616)

<a id="sym-828654"></a>

## UActorModifierCoreEditorStackCustomization::GetRootItem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 42 · prototype

```
bool UActorModifierCoreEditorStackCustomization::GetRootItem(const FOperatorStackEditorContext & InContext,FOperatorStackEditorItemPtr & OutRootItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828618)

Комментарий исходника

```
~ Begin UOperatorStackEditorStackCustomization
```

<a id="sym-828655"></a>

## UActorModifierCoreEditorStackCustomization::GetChildrenItem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 43 · prototype

```
bool UActorModifierCoreEditorStackCustomization::GetChildrenItem(const FOperatorStackEditorItemPtr & InItem,TArray<FOperatorStackEditorItemPtr> & OutChildrenItems) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828619)

<a id="sym-828656"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeStackHeader

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 44 · prototype

```
void UActorModifierCoreEditorStackCustomization::CustomizeStackHeader(const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

[Разбор связанной реализации](symbols-0829.md#sym-828620)

<a id="sym-828657"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemHeader

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 45 · prototype

```
void UActorModifierCoreEditorStackCustomization::CustomizeItemHeader(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

[Разбор связанной реализации](symbols-0829.md#sym-828621)

<a id="sym-828658"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemBody

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 46 · prototype

```
void UActorModifierCoreEditorStackCustomization::CustomizeItemBody(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorBodyBuilder & InBodyBuilder)
```

[Разбор связанной реализации](symbols-0829.md#sym-828626)

<a id="sym-828659"></a>

## UActorModifierCoreEditorStackCustomization::CustomizeItemFooter

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 47 · prototype

```
void UActorModifierCoreEditorStackCustomization::CustomizeItemFooter(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorFooterBuilder & InFooterBuilder)
```

[Разбор связанной реализации](symbols-0829.md#sym-828627)

<a id="sym-828660"></a>

## UActorModifierCoreEditorStackCustomization::OnIsItemDraggable

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 48 · prototype

```
bool UActorModifierCoreEditorStackCustomization::OnIsItemDraggable(const FOperatorStackEditorItemPtr & InDragItem)
```

[Разбор связанной реализации](symbols-0829.md#sym-828628)

<a id="sym-828661"></a>

## UActorModifierCoreEditorStackCustomization::OnItemCanAcceptDrop

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 49 · prototype

```
TOptional<EItemDropZone> UActorModifierCoreEditorStackCustomization::OnItemCanAcceptDrop(const TArray<FOperatorStackEditorItemPtr> & InDraggedItems,const FOperatorStackEditorItemPtr & InDropZoneItem,EItemDropZone InZone)
```

[Разбор связанной реализации](symbols-0829.md#sym-828629)

<a id="sym-828662"></a>

## UActorModifierCoreEditorStackCustomization::OnDropItem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 50 · prototype

```
void UActorModifierCoreEditorStackCustomization::OnDropItem(const TArray<FOperatorStackEditorItemPtr> & InDraggedItems,const FOperatorStackEditorItemPtr & InDropZoneItem,EItemDropZone InZone)
```

[Разбор связанной реализации](symbols-0829.md#sym-828630)

<a id="sym-828663"></a>

## UActorModifierCoreEditorStackCustomization::ShouldFocusCustomization

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 51 · prototype

```
bool UActorModifierCoreEditorStackCustomization::ShouldFocusCustomization(const FOperatorStackEditorContext & InContext) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828631)

<a id="sym-828664"></a>

## UActorModifierCoreEditorStackCustomization::FillStackHeaderMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 56 · prototype

```
void UActorModifierCoreEditorStackCustomization::FillStackHeaderMenu(UToolMenu * InToolMenu) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828632)

Комментарий исходника

```
Populates the header menu of the whole customization stack
```

<a id="sym-828665"></a>

## UActorModifierCoreEditorStackCustomization::FillItemHeaderActionMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 59 · prototype

```
void UActorModifierCoreEditorStackCustomization::FillItemHeaderActionMenu(UToolMenu * InToolMenu) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828633)

Комментарий исходника

```
Populates the header action menu for items
```

<a id="sym-828666"></a>

## UActorModifierCoreEditorStackCustomization::FillItemContextActionMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 62 · prototype

```
void UActorModifierCoreEditorStackCustomization::FillItemContextActionMenu(UToolMenu * InToolMenu) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828634)

Комментарий исходника

```
Populates the context action menu for item
```

<a id="sym-828667"></a>

## UActorModifierCoreEditorStackCustomization::CanRemoveModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 65 · prototype

```
bool UActorModifierCoreEditorStackCustomization::CanRemoveModifier(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828635)

Комментарий исходника

```
Remove modifier action
```

<a id="sym-828668"></a>

## UActorModifierCoreEditorStackCustomization::RemoveModifierAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 66 · prototype

```
void UActorModifierCoreEditorStackCustomization::RemoveModifierAction(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828636)

<a id="sym-828669"></a>

## UActorModifierCoreEditorStackCustomization::CanCopyModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 69 · prototype

```
bool UActorModifierCoreEditorStackCustomization::CanCopyModifier(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828637)

Комментарий исходника

```
Copy modifier action
```

<a id="sym-828670"></a>

## UActorModifierCoreEditorStackCustomization::CopyModifierAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 70 · prototype

```
void UActorModifierCoreEditorStackCustomization::CopyModifierAction(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828638)

<a id="sym-828671"></a>

## UActorModifierCoreEditorStackCustomization::CanPasteModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 73 · prototype

```
bool UActorModifierCoreEditorStackCustomization::CanPasteModifier(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828639)

Комментарий исходника

```
Paste modifier action
```

<a id="sym-828672"></a>

## UActorModifierCoreEditorStackCustomization::PasteModifierAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 74 · prototype

```
void UActorModifierCoreEditorStackCustomization::PasteModifierAction(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828640)

<a id="sym-828673"></a>

## UActorModifierCoreEditorStackCustomization::IsModifierStackFrozen

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 77 · prototype

```
bool UActorModifierCoreEditorStackCustomization::IsModifierStackFrozen(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828641)

Комментарий исходника

```
Toggle the frozen state for a whole stack
```

<a id="sym-828674"></a>

## UActorModifierCoreEditorStackCustomization::ToggleModifierStackFrozenAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 78 · prototype

```
void UActorModifierCoreEditorStackCustomization::ToggleModifierStackFrozenAction(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828642)

<a id="sym-828675"></a>

## UActorModifierCoreEditorStackCustomization::IsModifierProfiling

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 81 · prototype

```
bool UActorModifierCoreEditorStackCustomization::IsModifierProfiling(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828643)

Комментарий исходника

```
Toggle the profiling for a whole stack
```

<a id="sym-828676"></a>

## UActorModifierCoreEditorStackCustomization::ToggleModifierProfilingAction

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 82 · prototype

```
void UActorModifierCoreEditorStackCustomization::ToggleModifierProfilingAction(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828644)

<a id="sym-828677"></a>

## UActorModifierCoreEditorStackCustomization::OnModifierAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 84 · prototype

```
void UActorModifierCoreEditorStackCustomization::OnModifierAdded(UActorModifierCoreBase * InModifier,EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828645)

<a id="sym-828678"></a>

## UActorModifierCoreEditorStackCustomization::OnModifierRemoved

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 85 · prototype

```
void UActorModifierCoreEditorStackCustomization::OnModifierRemoved(UActorModifierCoreBase * InModifier,EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0829.md#sym-828646)

<a id="sym-828679"></a>

## UActorModifierCoreEditorStackCustomization::OnModifierUpdated

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 86 · prototype

```
void UActorModifierCoreEditorStackCustomization::OnModifierUpdated(UActorModifierCoreBase * InModifier)
```

[Разбор связанной реализации](symbols-0829.md#sym-828647)

<a id="sym-828680"></a>

## UActorModifierCoreEditorStackCustomization::CreateModifierCommands

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 88 · prototype

```
TSharedRef<FUICommandList> UActorModifierCoreEditorStackCustomization::CreateModifierCommands(FOperatorStackEditorItemPtr InItem)
```

[Разбор связанной реализации](symbols-0829.md#sym-828648)

<a id="sym-828681"></a>

## UActorModifierCoreEditorStackCustomization::CreatePropertiesHandlesMapFromModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 90 · prototype

```
bool UActorModifierCoreEditorStackCustomization::CreatePropertiesHandlesMapFromModifier(UActorModifierCoreBase * InModifier,TMap<FName,FString> & OutModifierPropertiesHandlesMap) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828649)

<a id="sym-828682"></a>

## UActorModifierCoreEditorStackCustomization::GetModifierPropertiesWrapperFromClipboard

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 91 · prototype

```
bool UActorModifierCoreEditorStackCustomization::GetModifierPropertiesWrapperFromClipboard(TArray<FActorModifierCoreEditorPropertiesWrapper> & OutModifierProperties) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828650)

<a id="sym-828683"></a>

## UActorModifierCoreEditorStackCustomization::UpdateModifierFromPropertiesHandlesMap

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 92 · prototype

```
bool UActorModifierCoreEditorStackCustomization::UpdateModifierFromPropertiesHandlesMap(UActorModifierCoreBase * InModifier,const TMap<FName,FString> & InModifierPropertiesHandlesMap) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828651)

<a id="sym-828684"></a>

## UActorModifierCoreEditorStackCustomization::AddModifierFromClipboard

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Customizations/ActorModifierCoreEditorStackCustomization.h, строка 93 · prototype

```
bool UActorModifierCoreEditorStackCustomization::AddModifierFromClipboard(const TSet<AActor * > & InActors,FName InModifierName,TArray<UActorModifierCoreBase * > & OutNewModifiers) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828652)

<a id="sym-828685"></a>

## SActorModifierCoreEditorProfiler::Construct

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 11 · function

```
void SActorModifierCoreEditorProfiler::Construct(const FArguments & InArgs,TSharedPtr<FActorModifierCoreProfiler> InProfiler)
```

AST с фрагментами · строки 11–68

```
13 Вызывает check(InProfiler.IsValid())
15 Записывает в ProfilerWeak значение InProfiler
17 Объявляет — UActorModifierCoreEditorSubsystem* ExtensionSubsystem = UActorModifierCoreEditorSubsystem::Get();
19 Если (!ExtensionSubsystem->ModifierProfilerStats.Contains(InProfiler->GetProfilerType()))
21   Вызывает ExtensionSubsystem->ModifierProfilerStats.Add(InProfiler->GetProfilerType(), InProfiler->GetMainProfilingStats())
24 Вызывает SetupProfilerStats(InProfiler)
26 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SActorModifierCoreEditorProfiler::GetProfilerVisibility))
28 Объявляет — const TSharedRef<SUniformWrapPanel> GridPanel = SNew(SUniformWrapPanel) .HAlign(HAlign_Fill) .EvenRowDistribution(true) .NumColumnsOverride(3) .SlotPadding(Padding);
34 Перебор — for (const TPair<FName, FActorModifierCoreEditorProfilerStat>& Stat : ProfilerStats)
36   Операция — GridPanel->AddSlot() [ SNew(SHorizontalBox) .Visibility(this, &SActorModifierCoreEditorProfiler::GetStatVisibility, Stat.Key) + SHorizontalBox::Slot() .Padding(Padding) .FillWidth(0.7f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(FText::FromString(FName::NameToDisplayString(Stat.Key.ToString(), false))) ] + SHorizontalBox::Slot() .Padding(Padding) .FillWidth(0.3f) [ SNew(STextBlock) .Justification(ETextJustify::Right) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(Stat.Value.ValueColor) .Text(Stat.Value.ValueText) ] ]
61 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(Padding) [ GridPanel ]
```

<a id="sym-828686"></a>

## SActorModifierCoreEditorProfiler::SetupProfilerStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 70 · function

```
void SActorModifierCoreEditorProfiler::SetupProfilerStats(TSharedPtr<FActorModifierCoreProfiler> InProfiler)
```

Передаёт управление ScanPropertiesStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ScanPropertiesStats()
```

<a id="sym-828687"></a>

## SActorModifierCoreEditorProfiler::ScanPropertiesStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 75 · function

```
void SActorModifierCoreEditorProfiler::ScanPropertiesStats()
```

AST · строки 75–126

```
77 Объявляет — const TSharedPtr<FActorModifierCoreProfiler> Profiler = ProfilerWeak.Pin();
78 Если (!Profiler.IsValid())
80   Завершает вызов без значения
83 Объявляет — const TSharedPtr<FStructOnScope> Struct = Profiler->GetStructProfilerStats();
84 Если (!Struct.IsValid())
86   Завершает вызов без значения
89 Объявляет — TFunction<void(const UStruct*, uint8*)> RecursivePropertyLookup = [this, &RecursivePropertyLookup](const UStruct* InStruct, uint8* InStructPtr) { for (FProperty* Property : TFieldRange<FProperty>(InStruct)) { if (!Property) { continue; } // Only handle primitive types or struct/object if (Property->IsA<FSetProperty>() || Property->IsA<FArrayProperty>() || Property->IsA<FMapProperty>()) { continue; } uint8* ValuePtr = Property->ContainerPtrToValuePtr<uint8>(InStructPtr); if (const FStructProperty* StructProperty = CastField<FStructProperty>(Property)) { RecursivePropertyLookup(StructProperty->Struct, ValuePtr); } else if (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property)) { RecursivePropertyLookup(ObjectProperty->PropertyClass, ValuePtr); } else { HandlePropertyStat(Property, ValuePtr); } } };
123 Объявляет — const UStruct* StructType = Struct->GetStruct();
124 Объявляет — uint8* StructPtr = Struct->GetStructMemory();
125 Вызывает RecursivePropertyLookup(StructType, StructPtr)
```

<a id="sym-828688"></a>

## SActorModifierCoreEditorProfiler::ScanPropertiesStats::__anon54922a9a0102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 90 · function

```
SActorModifierCoreEditorProfiler::ScanPropertiesStats::__anon54922a9a0102(const UStruct* InStruct, uint8* InStructPtr)
```

Лямбда AST · строки 90–121

```
89 Захват лямбды — [this, &RecursivePropertyLookup]
91 Перебор — for (FProperty* Property : TFieldRange<FProperty>(InStruct))
93   Если (!Property)
95     Переходит к следующей итерации — continue;
99   Если (Property->IsA<FSetProperty>() || Property->IsA<FArrayProperty>() || Property->IsA<FMapProperty>())
103     Переходит к следующей итерации — continue;
106   Объявляет — uint8* ValuePtr = Property->ContainerPtrToValuePtr<uint8>(InStructPtr);
108   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
110     Вызывает RecursivePropertyLookup(StructProperty->Struct, ValuePtr)
112   Иначе
112     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
114       Вызывает RecursivePropertyLookup(ObjectProperty->PropertyClass, ValuePtr)
116     Иначе
118       Вызывает HandlePropertyStat(Property, ValuePtr)
```

<a id="sym-828689"></a>

## SActorModifierCoreEditorProfiler::HandlePropertyStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 128 · function

```
void SActorModifierCoreEditorProfiler::HandlePropertyStat(FProperty * InProperty,uint8 * InValuePtr)
```

AST · строки 128–157

```
130 Объявляет — const FName PropertyName = InProperty->GetFName();
133 Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
135   Объявляет — FActorModifierCoreEditorProfilerStat* Stat = AddProfilerStat(PropertyName);
137   Если (NumericProperty->IsA<FDoubleProperty>() || NumericProperty->IsA<FFloatProperty>())
140     Записывает в Stat->ValueText значение TAttribute<FText>::CreateLambda([NumericProperty, InValuePtr, Suffix = Stat->Suffix]() { const double OutValue = NumericProperty->GetFloatingPointPropertyValue(InValuePtr); return FText::FromString(FString::Printf(TEXT("%.3f %s"), OutValue, *Suffix)); })
147   Иначе
149     Записывает в Stat->ValueText значение TAttribute<FText>::CreateLambda([NumericProperty, InValuePtr, Suffix = Stat->Suffix]() { const int64 OutValue = NumericProperty->GetSignedIntPropertyValue(InValuePtr); return FText::FromString(FString::Printf(TEXT("%lld %s"), OutValue, *Suffix)); })
```

<a id="sym-828690"></a>

## SActorModifierCoreEditorProfiler::HandlePropertyStat::__anon54922a9a0202

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 141 · function

```
SActorModifierCoreEditorProfiler::HandlePropertyStat::__anon54922a9a0202()
```

Лямбда AST · строки 141–145

```
140 Захват лямбды — [NumericProperty, InValuePtr, Suffix = Stat->Suffix]
142 Объявляет — const double OutValue = NumericProperty->GetFloatingPointPropertyValue(InValuePtr);
144 Возвращает FText::FromString(FString::Printf(TEXT("%.3f %s"), OutValue, *Suffix))
```

<a id="sym-828691"></a>

## SActorModifierCoreEditorProfiler::HandlePropertyStat::__anon54922a9a0302

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 150 · function

```
SActorModifierCoreEditorProfiler::HandlePropertyStat::__anon54922a9a0302()
```

Лямбда AST · строки 150–154

```
149 Захват лямбды — [NumericProperty, InValuePtr, Suffix = Stat->Suffix]
151 Объявляет — const int64 OutValue = NumericProperty->GetSignedIntPropertyValue(InValuePtr);
153 Возвращает FText::FromString(FString::Printf(TEXT("%lld %s"), OutValue, *Suffix))
```

<a id="sym-828692"></a>

## SActorModifierCoreEditorProfiler::OnMouseButtonUp

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 159 · function

```
FReply SActorModifierCoreEditorProfiler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 159–168

```
161 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
163   Вызывает ShowContextMenu(MouseEvent.GetLastScreenSpacePosition())
164   Возвращает FReply::Handled()
167 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-828693"></a>

## SActorModifierCoreEditorProfiler::ShowContextMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 170 · function

```
void SActorModifierCoreEditorProfiler::ShowContextMenu(const FVector2D & InPosition)
```

AST · строки 170–184

```
172 Если (ContextMenu.IsValid())
174   Вызывает ContextMenu->Dismiss()
177 Записывает в ContextMenu значение FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), OnGetContextMenuWidget(), InPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-828694"></a>

## SActorModifierCoreEditorProfiler::AddProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 186 · function

```
FActorModifierCoreEditorProfilerStat * SActorModifierCoreEditorProfiler::AddProfilerStat(const FName & InName)
```

AST · строки 186–201

```
188 Если (InName.IsNone())
190   Возвращает nullptr
193 Объявляет — FActorModifierCoreEditorProfilerStat NewStat;
194 Записывает в NewStat.Name значение InName
195 Вызывает NewStat.ValueText.Set(FText::GetEmpty())
196 Вызывает NewStat.ValueColor.Set(FLinearColor::White)
198 Вызывает OnProfilerStatAdded(NewStat)
200 Возвращает &ProfilerStats.Emplace(NewStat.Name, NewStat)
```

<a id="sym-828695"></a>

## SActorModifierCoreEditorProfiler::GetProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 203 · function

```
FActorModifierCoreEditorProfilerStat * SActorModifierCoreEditorProfiler::GetProfilerStat(const FName & InName)
```

Возвращает результат ProfilerStats.Find с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает ProfilerStats.Find(InName)
```

<a id="sym-828696"></a>

## SActorModifierCoreEditorProfiler::OnProfilerStatAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 208 · function

```
void SActorModifierCoreEditorProfiler::OnProfilerStatAdded(FActorModifierCoreEditorProfilerStat & InStat)
```

AST · строки 208–240

```
210 Объявляет — TSharedPtr<FActorModifierCoreProfiler> Profiler = ProfilerWeak.Pin();
213 Если (InStat.Name == FActorModifierCoreProfiler::ExecutionTimeName || InStat.Name == FActorModifierCoreProfiler::AverageExecutionTimeName || InStat.Name == FActorModifierCoreProfiler::TotalExecutionTimeName)
217   Записывает в InStat.Suffix значение TEXT("ms")
221 Если (InStat.Name == FActorModifierCoreProfiler::ExecutionTimeName && !Profiler->GetModifier()->IsModifierStack())
224   Записывает в InStat.ValueColor значение TAttribute<FSlateColor>::CreateLambda([Profiler]() { const TSharedPtr<FActorModifierCoreProfiler> StackProfiler = Profiler->GetModifier()->GetRootModifierStack()->GetProfiler(); const double StackExecutionTime = StackProfiler->GetExecutionTime(); const double ModifierExecutionTime = Profiler->GetExecutionTime(); if (StackExecutionTime == 0.f || ModifierExecutionTime == 0.f) { return FLinearColor::White; } return FMath::Lerp<FLinearColor>(FLinearColor::Green, FLinearColor::Red, ModifierExecutionTime / StackExecutionTime); })
```

<a id="sym-828697"></a>

## SActorModifierCoreEditorProfiler::OnProfilerStatAdded::__anon54922a9a0402

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 225 · function

```
SActorModifierCoreEditorProfiler::OnProfilerStatAdded::__anon54922a9a0402()
```

Лямбда AST · строки 225–238

```
224 Захват лямбды — [Profiler]
226 Объявляет — const TSharedPtr<FActorModifierCoreProfiler> StackProfiler = Profiler->GetModifier()->GetRootModifierStack()->GetProfiler();
228 Объявляет — const double StackExecutionTime = StackProfiler->GetExecutionTime();
229 Объявляет — const double ModifierExecutionTime = Profiler->GetExecutionTime();
231 Если (StackExecutionTime == 0.f || ModifierExecutionTime == 0.f)
234   Возвращает FLinearColor::White
237 Возвращает FMath::Lerp<FLinearColor>(FLinearColor::Green, FLinearColor::Red, ModifierExecutionTime / StackExecutionTime)
```

<a id="sym-828698"></a>

## SActorModifierCoreEditorProfiler::TogglePinProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 242 · function

```
void SActorModifierCoreEditorProfiler::TogglePinProfilerStat(FName InName)
```

AST · строки 242–245

```
244 Вызывает SetPinProfilerStat(InName, !IsProfilerStatPinned(InName))
```

<a id="sym-828699"></a>

## SActorModifierCoreEditorProfiler::SetPinProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 247 · function

```
void SActorModifierCoreEditorProfiler::SetPinProfilerStat(const FName & InName,bool bInIsPinned)
```

AST · строки 247–271

```
249 Объявляет — const TSharedPtr<FActorModifierCoreProfiler> Profiler = ProfilerWeak.Pin();
250 Объявляет — UActorModifierCoreEditorSubsystem* ExtensionSubsystem = UActorModifierCoreEditorSubsystem::Get();
252 Если (!Profiler.IsValid() || !ExtensionSubsystem)
254   Завершает вызов без значения
257 Объявляет — TSet<FName>* PinnedStats = ExtensionSubsystem->ModifierProfilerStats.Find(Profiler->GetProfilerType());
258 Если (!PinnedStats)
260   Завершает вызов без значения
263 Если (bInIsPinned)
265   Вызывает PinnedStats->Add(InName)
267 Иначе
269   Вызывает PinnedStats->Remove(InName)
```

<a id="sym-828700"></a>

## SActorModifierCoreEditorProfiler::OnGetContextMenuWidget

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 273 · function

```
TSharedRef<SWidget> SActorModifierCoreEditorProfiler::OnGetContextMenuWidget()
```

AST · строки 273–296

```
275 Объявляет — FMenuBuilder ContextMenuBuilder(true, nullptr);
277 Перебор — for (const TPair<FName, FActorModifierCoreEditorProfilerStat>& Stat : ProfilerStats)
279   Объявляет — const FName StatName = Stat.Key;
281   Вызывает ContextMenuBuilder.AddMenuEntry( FText::FromName(StatName), FText::FromName(StatName), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SActorModifierCoreEditorProfiler::TogglePinProfilerStat, StatName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SActorModifierCoreEditorProfiler::IsProfilerStatPinned, StatName) ), NAME_None, EUserInterfaceActionType::ToggleButton )
295 Возвращает ContextMenuBuilder.MakeWidget()
```

<a id="sym-828701"></a>

## SActorModifierCoreEditorProfiler::GetStatVisibility

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 298 · function

```
EVisibility SActorModifierCoreEditorProfiler::GetStatVisibility(FName InName) const
```

AST · строки 298–315

```
300 Объявляет — const TSharedPtr<FActorModifierCoreProfiler> Profiler = ProfilerWeak.Pin();
301 Объявляет — const UActorModifierCoreEditorSubsystem* ExtensionSubsystem = UActorModifierCoreEditorSubsystem::Get();
303 Если (!Profiler.IsValid() || !ExtensionSubsystem)
305   Возвращает EVisibility::Collapsed
308 Объявляет — const TSet<FName>* PinnedStats = ExtensionSubsystem->ModifierProfilerStats.Find(Profiler->GetProfilerType());
309 Если (!PinnedStats)
311   Возвращает EVisibility::Collapsed
314 Возвращает PinnedStats->Contains(InName) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-828702"></a>

## SActorModifierCoreEditorProfiler::GetProfilerVisibility

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 317 · function

```
EVisibility SActorModifierCoreEditorProfiler::GetProfilerVisibility() const
```

AST · строки 317–334

```
319 Объявляет — const TSharedPtr<FActorModifierCoreProfiler> Profiler = ProfilerWeak.Pin();
321 Если (!Profiler.IsValid())
323   Возвращает EVisibility::Collapsed
326 Объявляет — const UActorModifierCoreBase* Modifier = Profiler->GetModifier();
328 Если (!Modifier)
330   Возвращает EVisibility::Collapsed
333 Возвращает Modifier->IsModifierProfiling() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-828703"></a>

## SActorModifierCoreEditorProfiler::IsProfilerStatPinned

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Modifiers/Widgets/SActorModifierCoreEditorProfiler.cpp, строка 336 · function

```
bool SActorModifierCoreEditorProfiler::IsProfilerStatPinned(FName InName) const
```

AST · строки 336–339

```
338 Возвращает GetStatVisibility(InName) == EVisibility::Visible
```

<a id="sym-828704"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorModifierCoreEditorSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-828705"></a>

## UActorModifierCoreEditorSubsystem::UActorModifierCoreEditorSubsystem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 19 · function

```
UActorModifierCoreEditorSubsystem::UActorModifierCoreEditorSubsystem()
```

AST · строки 19–22

```
20 Инициализирует — : UEditorSubsystem()
21 Пустое тело функции.
```

<a id="sym-828706"></a>

## UActorModifierCoreEditorSubsystem::Get

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 24 · function

```
UActorModifierCoreEditorSubsystem * UActorModifierCoreEditorSubsystem::Get()
```

AST · строки 24–31

```
26 Если (GEditor)
28   Возвращает GEditor->GetEditorSubsystem<UActorModifierCoreEditorSubsystem>()
30 Возвращает nullptr
```

<a id="sym-828707"></a>

## UActorModifierCoreEditorSubsystem::Initialize

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 33 · function

```
void UActorModifierCoreEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 33–94

```
35 Вызывает Super::Initialize(Collection)
37 Записывает в EngineSubsystem значение UActorModifierCoreSubsystem::Get()
39 Вызывает check(EngineSubsystem.IsValid())
42 Вызывает FActorModifierCoreEditorStyle::Get()
46 Объявляет — const FActorModifierCoreEditorCategoryMetadata DefaultCategory { .Name = TEXT("Default"), .DisplayName = LOCTEXT("DefaultCategoryDisplayName", "Default"), };
52 Вызывает RegisterModifierCategory(DefaultCategory)
54 Объявляет — const FActorModifierCoreEditorCategoryMetadata LayoutCategory { .Name = TEXT("Layout"), .DisplayName = LOCTEXT("LayoutCategoryDisplayName", "Layout"), };
60 Вызывает RegisterModifierCategory(LayoutCategory)
62 Объявляет — const FActorModifierCoreEditorCategoryMetadata CameraCategory { .Name = TEXT("Camera"), .DisplayName = LOCTEXT("CameraCategoryDisplayName", "Camera"), };
68 Вызывает RegisterModifierCategory(CameraCategory)
70 Объявляет — const FActorModifierCoreEditorCategoryMetadata RenderingCategory { .Name = TEXT("Rendering"), .DisplayName = LOCTEXT("RenderingCategoryDisplayName", "Rendering"), };
76 Вызывает RegisterModifierCategory(RenderingCategory)
78 Объявляет — const FActorModifierCoreEditorCategoryMetadata GeometryCategory { .Name = TEXT("Geometry"), .DisplayName = LOCTEXT("GeometryCategoryDisplayName", "Geometry"), };
84 Вызывает RegisterModifierCategory(GeometryCategory)
86 Объявляет — const FActorModifierCoreEditorCategoryMetadata ConversionCategory { .Name = TEXT("Conversion"), .DisplayName = LOCTEXT("ConversionCategoryDisplayName", "Conversion"), };
92 Вызывает RegisterModifierCategory(ConversionCategory)
```

<a id="sym-828708"></a>

## UActorModifierCoreEditorSubsystem::FillModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 96 · function

```
bool UActorModifierCoreEditorSubsystem::FillModifierMenu(UToolMenu * InMenu,const FActorModifierCoreEditorMenuContext & InContext,const FActorModifierCoreEditorMenuOptions & InMenuOptions) const
```

AST · строки 96–259

```
98 Если (!InMenu || InContext.IsEmpty())
100   Возвращает false
103 Объявляет — const FActorModifierCoreEditorMenuData MenuData(InContext, InMenuOptions);
104 Объявляет — FToolMenuSection* ContextModifiersSection = nullptr;
105 Если (InMenuOptions.ShouldCreateSubMenu())
107   Объявляет — static const FName ModifierSection("ContextModifierActions");
109   Записывает в ContextModifiersSection значение InMenu->FindSection(ModifierSection)
110   Если (!ContextModifiersSection)
112     Записывает в ContextModifiersSection значение &InMenu->AddSection(ModifierSection , LOCTEXT("ContextModifierActions", "Modifiers Actions") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
118 Если (InMenuOptions.GetMenuType() == EActorModifierCoreEditorMenuType::Add)
120   Если (InContext.ContainsAnyActor())
122     Если (InMenuOptions.ShouldCreateSubMenu())
124       Вызывает ContextModifiersSection->AddSubMenu( TEXT("ContextAddModifiersActions"), LOCTEXT("AddModifiers.Label", "Add Modifiers"), LOCTEXT("AddModifiers.Tooltip", "Add modifiers to this selection"), FNewToolMenuDelegate::CreateLambda(&UE::ActorModifierCoreEditor::OnExtendAddModifierMenu, MenuData))
130     Иначе
132       Вызывает UE::ActorModifierCoreEditor::OnExtendAddModifierMenu(InMenu, MenuData)
134     Возвращает true
137 Иначе
137   Если (InMenuOptions.GetMenuType() == EActorModifierCoreEditorMenuType::Delete)
139     Если (InContext.ContainsNonEmptyStack() || InContext.ContainsAnyModifier())
141       Если (InMenuOptions.ShouldCreateSubMenu())
143         Вызывает ContextModifiersSection->AddSubMenu( TEXT("ContextRemoveModifierActions"), LOCTEXT("RemoveModifier.Label", "Remove Modifiers"), LOCTEXT("EnableModifier.Tooltip", "Remove modifiers from this selection"), FNewToolMenuDelegate::CreateLambda(&UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu, MenuData) )
150       Иначе
152         Вызывает UE::ActorModifierCoreEditor::OnExtendRemoveModifierMenu(InMenu, MenuData)
154       Возвращает true
157   Иначе
157     Если (InMenuOptions.GetMenuType() == EActorModifierCoreEditorMenuType::Move)
159       Если (InContext.ContainsOnlyModifier() && InContext.GetContextModifiers().Num() == 1)
161         Если (InMenuOptions.ShouldCreateSubMenu())
163           Вызывает ContextModifiersSection->AddSubMenu( TEXT("ContextMoveModifiersActions"), LOCTEXT("MoveModifiers.Label", "Move Modifiers"), LOCTEXT("MovModifiers.Tooltip", "Move modifiers in the stack"), FNewToolMenuDelegate::CreateLambda(&UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu, MenuData) )
170         Иначе
172           Вызывает UE::ActorModifierCoreEditor::OnExtendMoveModifierMenu(InMenu, MenuData)
174         Возвращает true
177     Иначе
177       Если (InMenuOptions.GetMenuType() == EActorModifierCoreEditorMenuType::Enable)
179         Если (InContext.ContainsDisabledModifier() || InContext.ContainsDisabledStack())
181           Если (InMenuOptions.ShouldCreateSubMenu())
183             Вызывает ContextModifiersSection->AddSubMenu( TEXT("ContextEnableModifiersAction"), LOCTEXT("EnableModifiers.Label", "Enable Modifier"), LOCTEXT("EnableModifiers.Tooltip", "Enable modifier from this selection"), FNewToolMenuDelegate::CreateLambda(&UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu, MenuData) )
190           Иначе
192             Вызывает UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu(InMenu, MenuData)
194           Возвращает true
197       Иначе
197         Если (InMenuOptions.GetMenuType() == EActorModifierCoreEditorMenuType::Disable)
199           Если (InContext.ContainsEnabledModifier() || InContext.ContainsEnabledStack())
201             Если (InMenuOptions.ShouldCreateSubMenu())
203               Вызывает ContextModifiersSection->AddSubMenu( TEXT("ContextDisableModifiersAction"), LOCTEXT("DisableModifiers.Label", "Disable Modifier"), LOCTEXT("DisableModifiers.Tooltip", "Disable modifier from this selection"), FNewToolMenuDelegate::CreateLambda(&UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu, MenuData) )
210             Иначе
212               Вызывает UE::ActorModifierCoreEditor::OnExtendEnableModifierMenu(InMenu, MenuData)
214             Возвращает true
217         Иначе
217           Если (InMenuOptions.GetMenuType() == EActorModifierCoreEditorMenuType::InsertBefore)
219             Если (InContext.ContainsOnlyModifier() && InContext.GetContextModifiers().Num() == 1)
221               Если (InMenuOptions.ShouldCreateSubMenu())
223                 Вызывает ContextModifiersSection->AddSubMenu( TEXT("ContextInsertBeforeModifiersActions"), LOCTEXT("InsertBeforeModifiers.Label", "Insert Modifiers Before"), LOCTEXT("InsertBeforeModifiers.Tooltip", "Insert modifiers before this selection"), FNewToolMenuDelegate::CreateLambda(&UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu, MenuData) )
230               Иначе
232                 Вызывает UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu(InMenu, MenuData)
234               Возвращает true
237           Иначе
237             Если (InMenuOptions.GetMenuType() == EActorModifierCoreEditorMenuType::InsertAfter)
239               Если (InContext.ContainsOnlyModifier() && InContext.GetContextModifiers().Num() == 1)
241                 Если (InMenuOptions.ShouldCreateSubMenu())
243                   Вызывает ContextModifiersSection->AddSubMenu( TEXT("ContextInsertAfterModifiersActions"), LOCTEXT("InsertAfterModifiers.Label", "Insert Modifiers After"), LOCTEXT("InsertAfterModifiers.Tooltip", "Insert modifiers after this selection"), FNewToolMenuDelegate::CreateLambda(&UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu, MenuData) )
250                 Иначе
252                   Вызывает UE::ActorModifierCoreEditor::OnExtendInsertModifierMenu(InMenu, MenuData)
254                 Возвращает true
258 Возвращает false
```

<a id="sym-828709"></a>

## UActorModifierCoreEditorSubsystem::CreateProfilerWidget

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 261 · function

```
TSharedPtr<SActorModifierCoreEditorProfiler> UActorModifierCoreEditorSubsystem::CreateProfilerWidget(TSharedPtr<FActorModifierCoreProfiler> InProfiler)
```

AST · строки 261–274

```
263 Если (!InProfiler.IsValid())
265   Возвращает nullptr
268 Если (const TFunction<TSharedRef<SActorModifierCoreEditorProfiler>(TSharedPtr<FActorModifierCoreProfiler>)>* WidgetFunction = ModifierProfilerWidgets.Find(InProfiler->GetProfilerType()))
270   Возвращает (*WidgetFunction)(InProfiler)
273 Возвращает SNew(SActorModifierCoreEditorProfiler, InProfiler)
```

<a id="sym-828710"></a>

## UActorModifierCoreEditorSubsystem::RegisterModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 276 · function

```
bool UActorModifierCoreEditorSubsystem::RegisterModifierCategory(const FActorModifierCoreEditorCategoryMetadata & InCategoryMetadata)
```

AST · строки 276–291

```
278 Если (InCategoryMetadata.Name.IsNone())
280   Возвращает false
283 Если (ModifierCategories.Contains(InCategoryMetadata.Name))
285   Возвращает false
288 Вызывает ModifierCategories.Emplace(InCategoryMetadata.Name, MakeShared<const FActorModifierCoreEditorCategoryMetadata>(InCategoryMetadata))
290 Возвращает true
```

<a id="sym-828711"></a>

## UActorModifierCoreEditorSubsystem::FindModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Private/Subsystems/ActorModifierCoreEditorSubsystem.cpp, строка 293 · function

```
TSharedPtr<const FActorModifierCoreEditorCategoryMetadata> UActorModifierCoreEditorSubsystem::FindModifierCategory(FName InCategoryIdentifier) const
```

AST · строки 293–301

```
295 Если (const TSharedRef<const FActorModifierCoreEditorCategoryMetadata>* Category = ModifierCategories.Find(InCategoryIdentifier))
297   Возвращает *Category
300 Возвращает nullptr
```

<a id="sym-828712"></a>

## FActorModifierCoreEditorMenuOptions::FActorModifierCoreEditorMenuOptions

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 34 · function

```
FActorModifierCoreEditorMenuOptions::FActorModifierCoreEditorMenuOptions(EActorModifierCoreEditorMenuType InMenuType)
```

AST · строки 34–36

```
35 Инициализирует — : MenuType(InMenuType)
36 Пустое тело функции.
```

<a id="sym-828713"></a>

## FActorModifierCoreEditorMenuOptions::CreateSubMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 38 · prototype

```
FActorModifierCoreEditorMenuOptions & FActorModifierCoreEditorMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

[Разбор связанной реализации](symbols-0829.md#sym-828582)

<a id="sym-828714"></a>

## FActorModifierCoreEditorMenuOptions::UseTransact

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 39 · prototype

```
FActorModifierCoreEditorMenuOptions & FActorModifierCoreEditorMenuOptions::UseTransact(bool bInUseTransact)
```

[Разбор связанной реализации](symbols-0829.md#sym-828583)

<a id="sym-828715"></a>

## FActorModifierCoreEditorMenuOptions::FireNotification

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 40 · prototype

```
FActorModifierCoreEditorMenuOptions & FActorModifierCoreEditorMenuOptions::FireNotification(bool bInFireNotification)
```

[Разбор связанной реализации](symbols-0829.md#sym-828584)

<a id="sym-828716"></a>

## FActorModifierCoreEditorMenuOptions::GetMenuType

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 42 · function

```
EActorModifierCoreEditorMenuType FActorModifierCoreEditorMenuOptions::GetMenuType() const
```

AST · строки 42–42

```
42 Возвращает MenuType
```

<a id="sym-828717"></a>

## FActorModifierCoreEditorMenuOptions::ShouldCreateSubMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 43 · function

```
bool FActorModifierCoreEditorMenuOptions::ShouldCreateSubMenu() const
```

AST · строки 43–43

```
43 Возвращает bCreateSubMenu
```

<a id="sym-828718"></a>

## FActorModifierCoreEditorMenuOptions::ShouldTransact

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 44 · function

```
bool FActorModifierCoreEditorMenuOptions::ShouldTransact() const
```

AST · строки 44–44

```
44 Возвращает bUseTransact
```

<a id="sym-828719"></a>

## FActorModifierCoreEditorMenuOptions::ShouldFireNotification

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 45 · function

```
bool FActorModifierCoreEditorMenuOptions::ShouldFireNotification() const
```

AST · строки 45–45

```
45 Возвращает bFireNotification
```

<a id="sym-828720"></a>

## FActorModifierCoreEditorMenuContext::FActorModifierCoreEditorMenuContext

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 66 · prototype

```
FActorModifierCoreEditorMenuContext::FActorModifierCoreEditorMenuContext(const TSet<TWeakObjectPtr<UObject>> & InContextObjects)
```

[Разбор связанной реализации](symbols-0829.md#sym-828585)

<a id="sym-828721"></a>

## FActorModifierCoreEditorMenuContext::GetContextActors

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 68 · function

```
const TSet<AActor * > & FActorModifierCoreEditorMenuContext::GetContextActors() const
```

Границы Ctags · строки 68–71

```
70 Возвращает ContextActors
```

<a id="sym-828722"></a>

## FActorModifierCoreEditorMenuContext::GetContextModifiers

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 73 · function

```
const TSet<UActorModifierCoreBase * > & FActorModifierCoreEditorMenuContext::GetContextModifiers() const
```

Границы Ctags · строки 73–76

```
75 Возвращает ContextModifiers
```

<a id="sym-828723"></a>

## FActorModifierCoreEditorMenuContext::GetContextStacks

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 78 · function

```
const TSet<UActorModifierCoreBase * > & FActorModifierCoreEditorMenuContext::GetContextStacks() const
```

Границы Ctags · строки 78–81

```
80 Возвращает ContextStacks
```

<a id="sym-828724"></a>

## FActorModifierCoreEditorMenuContext::IsEmpty

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 83 · prototype

```
bool FActorModifierCoreEditorMenuContext::IsEmpty() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828586)

<a id="sym-828725"></a>

## FActorModifierCoreEditorMenuContext::ContainsAnyActor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 84 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsAnyActor() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828587)

<a id="sym-828726"></a>

## FActorModifierCoreEditorMenuContext::ContainsAnyModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 85 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsAnyModifier() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828588)

<a id="sym-828727"></a>

## FActorModifierCoreEditorMenuContext::ContainsAnyStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 86 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsAnyStack() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828589)

<a id="sym-828728"></a>

## FActorModifierCoreEditorMenuContext::ContainsOnlyModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 87 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsOnlyModifier() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828590)

<a id="sym-828729"></a>

## FActorModifierCoreEditorMenuContext::ContainsNonEmptyStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 88 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsNonEmptyStack() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828591)

<a id="sym-828730"></a>

## FActorModifierCoreEditorMenuContext::ContainsDisabledModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 89 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsDisabledModifier() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828592)

<a id="sym-828731"></a>

## FActorModifierCoreEditorMenuContext::ContainsDisabledStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 90 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsDisabledStack() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828593)

<a id="sym-828732"></a>

## FActorModifierCoreEditorMenuContext::ContainsEnabledModifier

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 91 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsEnabledModifier() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828594)

<a id="sym-828733"></a>

## FActorModifierCoreEditorMenuContext::ContainsEnabledStack

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 92 · prototype

```
bool FActorModifierCoreEditorMenuContext::ContainsEnabledStack() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828595)

<a id="sym-828734"></a>

## FActorModifierCoreEditorMenuData::FActorModifierCoreEditorMenuData

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/ActorModifierCoreEditorMenuDefs.h, строка 103 · function

```
FActorModifierCoreEditorMenuData::FActorModifierCoreEditorMenuData(const FActorModifierCoreEditorMenuContext & InContext,const FActorModifierCoreEditorMenuOptions & InOptions)
```

AST · строки 103–106

```
104 Инициализирует — : Context(InContext) , Options(InOptions)
106 Пустое тело функции.
```

<a id="sym-828735"></a>

## SActorModifierCoreEditorProfiler::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 33 · function

```
SActorModifierCoreEditorProfiler::SLATE_BEGIN_ARGS(SActorModifierCoreEditorProfiler)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-828736"></a>

## SActorModifierCoreEditorProfiler::SLATE_END_ARGS

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 34 · prototype

```
SActorModifierCoreEditorProfiler::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-828737"></a>

## SActorModifierCoreEditorProfiler::AddProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 39 · prototype

```
FActorModifierCoreEditorProfilerStat * SActorModifierCoreEditorProfiler::AddProfilerStat(const FName & InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828694)

<a id="sym-828738"></a>

## SActorModifierCoreEditorProfiler::GetProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 40 · prototype

```
FActorModifierCoreEditorProfilerStat * SActorModifierCoreEditorProfiler::GetProfilerStat(const FName & InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828695)

<a id="sym-828739"></a>

## SActorModifierCoreEditorProfiler::OnProfilerStatAdded

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 41 · prototype

```
void SActorModifierCoreEditorProfiler::OnProfilerStatAdded(FActorModifierCoreEditorProfilerStat & InStat)
```

[Разбор связанной реализации](symbols-0829.md#sym-828696)

<a id="sym-828740"></a>

## SActorModifierCoreEditorProfiler::SetupProfilerStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 43 · prototype

```
void SActorModifierCoreEditorProfiler::SetupProfilerStats(TSharedPtr<FActorModifierCoreProfiler> InProfiler)
```

[Разбор связанной реализации](symbols-0829.md#sym-828686)

<a id="sym-828741"></a>

## SActorModifierCoreEditorProfiler::ScanPropertiesStats

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 44 · prototype

```
void SActorModifierCoreEditorProfiler::ScanPropertiesStats()
```

[Разбор связанной реализации](symbols-0829.md#sym-828687)

<a id="sym-828742"></a>

## SActorModifierCoreEditorProfiler::HandlePropertyStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 45 · prototype

```
void SActorModifierCoreEditorProfiler::HandlePropertyStat(FProperty * InProperty,uint8 * InValuePtr)
```

[Разбор связанной реализации](symbols-0829.md#sym-828689)

<a id="sym-828743"></a>

## SActorModifierCoreEditorProfiler::OnMouseButtonUp

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 47 · prototype

```
FReply SActorModifierCoreEditorProfiler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0829.md#sym-828692)

<a id="sym-828744"></a>

## SActorModifierCoreEditorProfiler::ShowContextMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 48 · prototype

```
void SActorModifierCoreEditorProfiler::ShowContextMenu(const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0829.md#sym-828693)

<a id="sym-828745"></a>

## SActorModifierCoreEditorProfiler::OnGetContextMenuWidget

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 49 · prototype

```
TSharedRef<SWidget> SActorModifierCoreEditorProfiler::OnGetContextMenuWidget()
```

[Разбор связанной реализации](symbols-0829.md#sym-828700)

<a id="sym-828746"></a>

## SActorModifierCoreEditorProfiler::TogglePinProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 51 · prototype

```
void SActorModifierCoreEditorProfiler::TogglePinProfilerStat(FName InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828698)

<a id="sym-828747"></a>

## SActorModifierCoreEditorProfiler::SetPinProfilerStat

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 52 · prototype

```
void SActorModifierCoreEditorProfiler::SetPinProfilerStat(const FName & InName,bool bInIsPinned)
```

[Разбор связанной реализации](symbols-0829.md#sym-828699)

<a id="sym-828748"></a>

## SActorModifierCoreEditorProfiler::IsProfilerStatPinned

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 53 · prototype

```
bool SActorModifierCoreEditorProfiler::IsProfilerStatPinned(FName InName) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828703)

<a id="sym-828749"></a>

## SActorModifierCoreEditorProfiler::GetStatVisibility

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 55 · prototype

```
EVisibility SActorModifierCoreEditorProfiler::GetStatVisibility(FName InName) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828701)

<a id="sym-828750"></a>

## SActorModifierCoreEditorProfiler::GetProfilerVisibility

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Modifiers/Widgets/SActorModifierCoreEditorProfiler.h, строка 56 · prototype

```
EVisibility SActorModifierCoreEditorProfiler::GetProfilerVisibility() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828702)

<a id="sym-828751"></a>

## UActorModifierCoreEditorSubsystem::UActorModifierCoreEditorSubsystem

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 35 · prototype

```
UActorModifierCoreEditorSubsystem::UActorModifierCoreEditorSubsystem()
```

[Разбор связанной реализации](symbols-0829.md#sym-828705)

<a id="sym-828752"></a>

## UActorModifierCoreEditorSubsystem::Get

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 37 · prototype

```
UActorModifierCoreEditorSubsystem * UActorModifierCoreEditorSubsystem::Get()
```

[Разбор связанной реализации](symbols-0829.md#sym-828706)

<a id="sym-828753"></a>

## UActorModifierCoreEditorSubsystem::FillModifierMenu

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 40 · prototype

```
bool UActorModifierCoreEditorSubsystem::FillModifierMenu(UToolMenu * InMenu,const FActorModifierCoreEditorMenuContext & InContext,const FActorModifierCoreEditorMenuOptions & InMenuOptions) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828708)

Комментарий исходника

```
Fills a menu based on context objects and menu options, will perform menu action transaction if wanted, returns true if the menu has been modified
```

<a id="sym-828754"></a>

## UActorModifierCoreEditorSubsystem::RegisterProfilerWidget

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 45 · function

```
void UActorModifierCoreEditorSubsystem::RegisterProfilerWidget()
```

AST · строки 45–52

```
47 Объявляет — const FName ProfilerType = GetGeneratedTypeName<InProfilerClass>();
48 Вызывает ModifierProfilerWidgets.Add(ProfilerType, [](TSharedPtr<FActorModifierCoreProfiler> InProfiler) { return SNew(InWidgetClass, InProfiler); })
```

<a id="sym-828755"></a>

## UActorModifierCoreEditorSubsystem::RegisterProfilerWidget::__anonae58c6d60102

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 49 · function

```
UActorModifierCoreEditorSubsystem::RegisterProfilerWidget::__anonae58c6d60102(TSharedPtr<FActorModifierCoreProfiler> InProfiler)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает SNew(InWidgetClass, InProfiler)
```

<a id="sym-828756"></a>

## UActorModifierCoreEditorSubsystem::UnregisterProfilerWidget

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 56 · function

```
void UActorModifierCoreEditorSubsystem::UnregisterProfilerWidget()
```

AST · строки 56–60

```
58 Объявляет — const FName ProfilerType = GetGeneratedTypeName<InProfilerClass>();
59 Вызывает ModifierProfilerWidgets.Remove(ProfilerType)
```

<a id="sym-828757"></a>

## UActorModifierCoreEditorSubsystem::CreateProfilerWidget

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 63 · prototype

```
TSharedPtr<SActorModifierCoreEditorProfiler> UActorModifierCoreEditorSubsystem::CreateProfilerWidget(TSharedPtr<FActorModifierCoreProfiler> InProfiler)
```

[Разбор связанной реализации](symbols-0829.md#sym-828709)

Комментарий исходника

```
Creates a profiler widget for a modifier profiler, returns default widget if none was registered
```

<a id="sym-828758"></a>

## UActorModifierCoreEditorSubsystem::RegisterModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 66 · prototype

```
bool UActorModifierCoreEditorSubsystem::RegisterModifierCategory(const FActorModifierCoreEditorCategoryMetadata & InCategoryMetadata)
```

[Разбор связанной реализации](symbols-0829.md#sym-828710)

Комментарий исходника

```
Register a category for modifier
```

<a id="sym-828759"></a>

## UActorModifierCoreEditorSubsystem::FindModifierCategory

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 69 · prototype

```
TSharedPtr<const FActorModifierCoreEditorCategoryMetadata> UActorModifierCoreEditorSubsystem::FindModifierCategory(FName InCategoryIdentifier) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828711)

Комментарий исходника

```
Finds a category for modifier
```

<a id="sym-828760"></a>

## UActorModifierCoreEditorSubsystem::Initialize

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/Public/Subsystems/ActorModifierCoreEditorSubsystem.h, строка 73 · prototype

```
void UActorModifierCoreEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0829.md#sym-828707)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-828761"></a>

## AAvaSplineActor::AAvaSplineActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Framework/AvaSplineActor.h, строка 19 · prototype

```
AAvaSplineActor::AAvaSplineActor()
```

[Разбор связанной реализации](symbols-0829.md#sym-828959)

<a id="sym-828762"></a>

## AAvaTestDynamicMeshActor::AAvaTestDynamicMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestDynamicMeshActor.h, строка 16 · prototype

```
AAvaTestDynamicMeshActor::AAvaTestDynamicMeshActor()
```

[Разбор связанной реализации](symbols-0830.md#sym-829041)

<a id="sym-828763"></a>

## AAvaTestDynamicMeshActor::GetMeshComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestDynamicMeshActor.h, строка 18 · function

```
UDynamicMeshComponent * AAvaTestDynamicMeshActor::GetMeshComponent() const
```

AST · строки 18–18

```
18 Возвращает ShapeDynamicMeshComponent
```

<a id="sym-828764"></a>

## AAvaTestStaticMeshActor::AAvaTestStaticMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestStaticMeshActor.h, строка 16 · prototype

```
AAvaTestStaticMeshActor::AAvaTestStaticMeshActor()
```

[Разбор связанной реализации](symbols-0830.md#sym-829042)

<a id="sym-828765"></a>

## AAvaTestStaticMeshActor::GetMeshComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestStaticMeshActor.h, строка 18 · function

```
UStaticMeshComponent * AAvaTestStaticMeshActor::GetMeshComponent() const
```

AST · строки 18–18

```
18 Возвращает StaticMeshComponent
```

<a id="sym-828766"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
General Motion Design unit test log
```

<a id="sym-828767"></a>

## FAvaTestUtils::Init

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 20 · prototype

```
void FAvaTestUtils::Init()
```

[Разбор связанной реализации](symbols-0830.md#sym-829044)

<a id="sym-828768"></a>

## FAvaTestUtils::Destroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 21 · prototype

```
void FAvaTestUtils::Destroy()
```

[Разбор связанной реализации](symbols-0830.md#sym-829045)

<a id="sym-828769"></a>

## FAvaTestUtils::CreateWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 22 · prototype

```
UWorld * FAvaTestUtils::CreateWorld()
```

[Разбор связанной реализации](symbols-0830.md#sym-829046)

<a id="sym-828770"></a>

## FAvaTestUtils::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 26 · function

```
ActorType * FAvaTestUtils::SpawnActor(const FTransform & InTransform=FTransform::Identity)
```

AST · строки 26–40

```
28 Если (UWorld* World = WorldWeak.Get())
30   Объявляет — FActorSpawnParameters Params;
31   Записывает в Params.ObjectFlags значение RF_Transactional
32   Ветка препроцессора — #if WITH_EDITOR
33     Записывает в Params.bTemporaryEditorActor значение false
35   Возвращает World->SpawnActor<ActorType>( InTransform.GetLocation(), InTransform.GetRotation().Rotator(), Params)
39 Возвращает nullptr
```

<a id="sym-828771"></a>

## FAvaTestUtils::SpawnTestDynamicMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 42 · prototype

```
AAvaTestDynamicMeshActor * FAvaTestUtils::SpawnTestDynamicMeshActor(const FTransform & InTransform=FTransform (FVector::ZeroVector))
```

[Разбор связанной реализации](symbols-0830.md#sym-829047)

<a id="sym-828772"></a>

## FAvaTestUtils::SpawnTestStaticMeshActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 44 · prototype

```
AAvaTestStaticMeshActor * FAvaTestUtils::SpawnTestStaticMeshActor()
```

[Разбор связанной реализации](symbols-0830.md#sym-829048)

<a id="sym-828773"></a>

## FAvaTestUtils::SpawnTestDynamicMeshActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 46 · prototype

```
TArray<AAvaTestDynamicMeshActor * > FAvaTestUtils::SpawnTestDynamicMeshActors(int32 InNumberOfActors,AAvaTestDynamicMeshActor * InParentActor=nullptr)
```

[Разбор связанной реализации](symbols-0830.md#sym-829049)

<a id="sym-828774"></a>

## FAvaTestUtils::GenerateRectangleForDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 50 · prototype

```
void FAvaTestUtils::GenerateRectangleForDynamicMesh(AAvaTestDynamicMeshActor * InDynamicMeshActor,double InHeight=100,double InWidth=100)
```

[Разбор связанной реализации](symbols-0830.md#sym-829050)

<a id="sym-828775"></a>

## FAvaTestUtils::LogActorLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Internal/Tests/Framework/AvaTestUtils.h, строка 55 · prototype

```
void FAvaTestUtils::LogActorLocation(AActor * InActor)
```

[Разбор связанной реализации](symbols-0830.md#sym-829052)

<a id="sym-828776"></a>

## FAvaActorUtils::MakeOrientedBox

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaActorUtils.cpp, строка 25 · function

```
FOrientedBox FAvaActorUtils::MakeOrientedBox(const FBox & InLocalBox,const FTransform & InWorldTransform)
```

AST · строки 25–40

```
27 Объявляет — FOrientedBox OutOrientedBox;
29 Записывает в OutOrientedBox.Center значение InWorldTransform.TransformPosition(InLocalBox.GetCenter())
31 Записывает в OutOrientedBox.AxisX значение InWorldTransform.TransformVector(FVector::UnitX())
32 Записывает в OutOrientedBox.AxisY значение InWorldTransform.TransformVector(FVector::UnitY())
33 Записывает в OutOrientedBox.AxisZ значение InWorldTransform.TransformVector(FVector::UnitZ())
35 Записывает в OutOrientedBox.ExtentX значение (InLocalBox.Max.X - InLocalBox.Min.X) / 2.f
36 Записывает в OutOrientedBox.ExtentY значение (InLocalBox.Max.Y - InLocalBox.Min.Y) / 2.f
37 Записывает в OutOrientedBox.ExtentZ значение (InLocalBox.Max.Z - InLocalBox.Min.Z) / 2.f
39 Возвращает OutOrientedBox
```

<a id="sym-828777"></a>

## FAvaActorUtils::GetActorLocalBoundingBox

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaActorUtils.cpp, строка 42 · function

```
FBox FAvaActorUtils::GetActorLocalBoundingBox(const AActor * InActor,bool bIncludeFromChildActors,bool bMustBeRegistered)
```

AST · строки 42–85

```
44 Объявляет — FBox Box(ForceInit);
45 Записывает в Box.IsValid значение 0
47 Если (!InActor || !InActor->GetRootComponent())
49   Возвращает Box
52 Объявляет — FTransform ActorToWorld = InActor->GetTransform();
53 Вызывает ActorToWorld.SetScale3D(FVector::OneVector)
54 Объявляет — const FTransform WorldToActor = ActorToWorld.Inverse();
56 Объявляет — uint32 FailedComponentCount = 0;
57 Вызывает InActor->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [&FailedComponentCount, bMustBeRegistered, &WorldToActor, &Box](const UPrimitiveComponent* InPrimComp) { #if WITH_EDITOR // Ignore Visualization Components, but don't consider them as failed components. if (InPrimComp->IsVisualizationComponent()) { return; } #endif if (InPrimComp->IsRegistered() || !bMustBeRegistered) { const FTransform ComponentToActor = InPrimComp->GetComponentTransform() * WorldToActor; Box += InPrimComp->CalcBounds(ComponentToActor).GetBox(); } else { FailedComponentCount++; } })
79 Если (FailedComponentCount == 0)
81   Записывает в Box.IsValid значение 1
84 Возвращает Box
```

<a id="sym-828778"></a>

## FAvaActorUtils::GetActorLocalBoundingBox::__anon5e1417b40102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaActorUtils.cpp, строка 58 · function

```
FAvaActorUtils::GetActorLocalBoundingBox::__anon5e1417b40102(const UPrimitiveComponent* InPrimComp)
```

Лямбда AST · строки 58–76

```
57 Захват лямбды — [&FailedComponentCount, bMustBeRegistered, &WorldToActor, &Box]
59 Ветка препроцессора — #if WITH_EDITOR
61   Если (InPrimComp->IsVisualizationComponent())
63     Завершает вызов без значения
67 Если (InPrimComp->IsRegistered() || !bMustBeRegistered)
69   Объявляет — const FTransform ComponentToActor = InPrimComp->GetComponentTransform() * WorldToActor;
70   Обновляет Box операцией += с InPrimComp->CalcBounds(ComponentToActor).GetBox()
72 Иначе
74   Операция — FailedComponentCount++
```

<a id="sym-828779"></a>

## FAvaActorUtils::GetComponentLocalBoundingBox

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaActorUtils.cpp, строка 87 · function

```
FBox FAvaActorUtils::GetComponentLocalBoundingBox(const USceneComponent * InComponent)
```

AST · строки 87–116

```
89 Объявляет — FBox Box(ForceInit);
90 Записывает в Box.IsValid значение 0
92 Если (!InComponent)
94   Возвращает Box
97 Если (!InComponent->IsRegistered())
99   Возвращает Box
102 Ветка препроцессора — #if WITH_EDITOR
103   Если (InComponent->IsVisualizationComponent())
105     Возвращает Box
110 Объявляет — const FTransform ComponentTransform = FTransform(FRotator::ZeroRotator, FVector::ZeroVector, InComponent->GetComponentScale());
111 Объявляет — const FBoxSphereBounds BoxSphereBounds = InComponent->CalcBounds(ComponentTransform);
112 Записывает в Box значение BoxSphereBounds.GetBox()
113 Записывает в Box.IsValid значение 1
115 Возвращает Box
```

<a id="sym-828780"></a>

## FAvaActorUtils::GetSceneInterfaceFromActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaActorUtils.cpp, строка 118 · function

```
IAvaSceneInterface * FAvaActorUtils::GetSceneInterfaceFromActor(const AActor * InActor)
```

AST · строки 118–138

```
120 Если (!InActor)
122   Возвращает nullptr
125 Объявляет — const UWorld* World = InActor->GetWorld();
126 Если (!World)
128   Возвращает nullptr
131 Объявляет — const UAvaSceneSubsystem* SceneSubsystem = World->GetSubsystem<UAvaSceneSubsystem>();
132 Если (!SceneSubsystem)
134   Возвращает nullptr
137 Возвращает SceneSubsystem->GetSceneInterface(InActor->GetLevel())
```

<a id="sym-828781"></a>

## UAvaAttributeContainer::Initialize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 11 · function

```
void UAvaAttributeContainer::Initialize(UAvaSceneSettings * InSceneSettings)
```

AST · строки 11–18

```
13 Вызывает SceneAttributes.Reset()
14 Если (InSceneSettings)
16   Записывает в SceneAttributes значение InSceneSettings->GetSceneAttributes()
```

<a id="sym-828782"></a>

## UAvaAttributeContainer::AddTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 20 · function

```
bool UAvaAttributeContainer::AddTagAttribute(const FAvaTagHandle & InTagHandle)
```

AST · строки 20–39

```
22 Если (!InTagHandle.IsValid())
24   Возвращает false
28 Если (ContainsTagAttribute(InTagHandle))
30   Возвращает true
33 Объявляет — UAvaTagAttribute* TagAttribute = NewObject<UAvaTagAttribute>(this, NAME_None, RF_Transient);
34 Вызывает check(TagAttribute)
35 Записывает в TagAttribute->Tag значение InTagHandle
37 Вызывает SceneAttributes.Add(TagAttribute)
38 Возвращает true
```

<a id="sym-828783"></a>

## UAvaAttributeContainer::RemoveTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 41 · function

```
bool UAvaAttributeContainer::RemoveTagAttribute(const FAvaTagHandle & InTagHandle)
```

AST · строки 41–62

```
43 Объявляет — uint32 TagsCleared = 0;
45 Перебор — for (UAvaAttribute* Attribute : SceneAttributes)
47   Объявляет — UAvaTagAttributeBase* TagAttribute = Cast<UAvaTagAttributeBase>(Attribute);
48   Если (!TagAttribute)
50     Переходит к следующей итерации — continue;
55   Если (TagAttribute->ClearTagHandle(InTagHandle))
57     Операция — ++TagsCleared
61 Возвращает TagsCleared > 0
```

<a id="sym-828784"></a>

## UAvaAttributeContainer::ContainsTagAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 64 · function

```
bool UAvaAttributeContainer::ContainsTagAttribute(const FAvaTagHandle & InTagHandle) const
```

AST · строки 64–72

```
66 Возвращает SceneAttributes.ContainsByPredicate( [&InTagHandle](UAvaAttribute* InAttribute) { UAvaTagAttributeBase* TagAttribute = Cast<UAvaTagAttributeBase>(InAttribute); return TagAttribute && TagAttribute->ContainsTag(InTagHandle); })
```

<a id="sym-828785"></a>

## UAvaAttributeContainer::ContainsTagAttribute::__anonb61298010102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 68 · function

```
UAvaAttributeContainer::ContainsTagAttribute::__anonb61298010102(UAvaAttribute* InAttribute)
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [&InTagHandle]
69 Объявляет — UAvaTagAttributeBase* TagAttribute = Cast<UAvaTagAttributeBase>(InAttribute);
70 Возвращает TagAttribute && TagAttribute->ContainsTag(InTagHandle)
```

<a id="sym-828786"></a>

## UAvaAttributeContainer::AddNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 74 · function

```
bool UAvaAttributeContainer::AddNameAttribute(FName InName)
```

AST · строки 74–93

```
76 Если (InName.IsNone())
78   Возвращает false
82 Если (ContainsNameAttribute(InName))
84   Возвращает true
87 Объявляет — UAvaNameAttribute* NameAttribute = NewObject<UAvaNameAttribute>(this, NAME_None, RF_Transient);
88 Вызывает check(NameAttribute)
89 Записывает в NameAttribute->Name значение InName
91 Вызывает SceneAttributes.Add(NameAttribute)
92 Возвращает true
```

<a id="sym-828787"></a>

## UAvaAttributeContainer::RemoveNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 95 · function

```
bool UAvaAttributeContainer::RemoveNameAttribute(FName InName)
```

AST · строки 95–124

```
97 Объявляет — uint32 NamesCleared = 0;
99 Цикл — for (TArray<TObjectPtr<UAvaAttribute>>::TIterator Iter(SceneAttributes); Iter; ++Iter)
101   Объявляет — UAvaNameAttribute* NameAttribute = Cast<UAvaNameAttribute>(*Iter);
102   Если (!NameAttribute || NameAttribute->Name != InName)
104     Переходит к следующей итерации — continue;
109   Если (NameAttribute->GetOuter() == this)
111     Вызывает Iter.RemoveCurrent()
115   Иначе
117     Записывает в NameAttribute->Name значение NAME_None
120   Операция — ++NamesCleared
123 Возвращает NamesCleared > 0
```

<a id="sym-828788"></a>

## UAvaAttributeContainer::ContainsNameAttribute

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 126 · function

```
bool UAvaAttributeContainer::ContainsNameAttribute(FName InName) const
```

AST · строки 126–134

```
128 Возвращает SceneAttributes.ContainsByPredicate( [InName](UAvaAttribute* InAttribute) { UAvaNameAttribute* NameAttribute = Cast<UAvaNameAttribute>(InAttribute); return NameAttribute && NameAttribute->Name == InName; })
```

<a id="sym-828789"></a>

## UAvaAttributeContainer::ContainsNameAttribute::__anonb61298010202

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaAttributeContainer.cpp, строка 130 · function

```
UAvaAttributeContainer::ContainsNameAttribute::__anonb61298010202(UAvaAttribute* InAttribute)
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [InName]
131 Объявляет — UAvaNameAttribute* NameAttribute = Cast<UAvaNameAttribute>(InAttribute);
132 Возвращает NameAttribute && NameAttribute->Name == InName
```

<a id="sym-828790"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAva)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-828791"></a>

## FAvaModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 11 · function

```
void FAvaModule::StartupModule()
```

AST · строки 11–17

```
13 Вызывает FCoreDelegates::StatCheckEnabled.AddRaw(this, &FAvaModule::HandleViewportStatCheckEnabled)
14 Вызывает FCoreDelegates::StatEnabled.AddRaw(this, &FAvaModule::HandleViewportStatEnabled)
15 Вызывает FCoreDelegates::StatDisabled.AddRaw(this, &FAvaModule::HandleViewportStatDisabled)
16 Вызывает FCoreDelegates::StatDisableAll.AddRaw(this, &FAvaModule::HandleViewportStatDisableAll)
```

<a id="sym-828792"></a>

## FAvaModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 19 · function

```
void FAvaModule::ShutdownModule()
```

AST · строки 19–25

```
21 Вызывает FCoreDelegates::StatCheckEnabled.RemoveAll(this)
22 Вызывает FCoreDelegates::StatEnabled.RemoveAll(this)
23 Вызывает FCoreDelegates::StatDisabled.RemoveAll(this)
24 Вызывает FCoreDelegates::StatDisableAll.RemoveAll(this)
```

<a id="sym-828793"></a>

## FAvaModule::SetRuntimeStatProcessingEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 27 · function

```
bool FAvaModule::SetRuntimeStatProcessingEnabled(bool bEnabled)
```

AST · строки 27–32

```
29 Объявляет — const bool bPrevious = bRuntimeStatStatProcessingEnabled;
30 Записывает в bRuntimeStatStatProcessingEnabled значение bEnabled
31 Возвращает bPrevious
```

<a id="sym-828794"></a>

## FAvaModule::IsRuntimeStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 34 · function

```
bool FAvaModule::IsRuntimeStatEnabled(const FString & InName) const
```

AST · строки 34–39

```
36 Объявляет — FString NameLowerCase(InName);
37 Вызывает NameLowerCase.ToLowerInline()
38 Возвращает EnabledStats.Contains(NameLowerCase)
```

<a id="sym-828795"></a>

## FAvaModule::SetRuntimeStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 41 · function

```
int32 FAvaModule::SetRuntimeStatEnabled(const TCHAR * InName,const bool bInEnabled)
```

AST · строки 41–56

```
44 Объявляет — FString NameLowerCase(InName);
45 Вызывает NameLowerCase.ToLowerInline()
47 Если (bInEnabled)
49   Вызывает EnabledStats.Add(MoveTemp(NameLowerCase))
51 Иначе
53   Вызывает EnabledStats.Remove(NameLowerCase)
55 Возвращает EnabledStats.Num()
```

<a id="sym-828796"></a>

## FAvaModule::GetEnabledRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 58 · function

```
TArray<FString> FAvaModule::GetEnabledRuntimeStats() const
```

Возвращает результат EnabledStats.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает EnabledStats.Array()
```

<a id="sym-828797"></a>

## FAvaModule::OverwriteEnabledRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 63 · function

```
void FAvaModule::OverwriteEnabledRuntimeStats(const TArray<FString> & InEnabledStats)
```

AST · строки 63–66

```
65 Записывает в EnabledStats значение TSet<FString>(InEnabledStats)
```

<a id="sym-828798"></a>

## FAvaModule::HandleViewportStatCheckEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 68 · function

```
void FAvaModule::HandleViewportStatCheckEnabled(const TCHAR * InName,bool & bOutCurrentEnabled,bool & bOutOthersEnabled)
```

AST · строки 68–80

```
71 Объявляет — const bool bEnabled = IsRuntimeStatEnabled(InName);
72 Если (bRuntimeStatStatProcessingEnabled)
74   Записывает в bOutCurrentEnabled значение bEnabled
76 Иначе
78   Обновляет bOutOthersEnabled операцией |= с bEnabled
```

<a id="sym-828799"></a>

## FAvaModule::HandleViewportStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 82 · function

```
void FAvaModule::HandleViewportStatEnabled(const TCHAR * InName)
```

Передаёт управление SetRuntimeStatEnabled с аргументами InName, true. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает SetRuntimeStatEnabled(InName, true)
```

<a id="sym-828800"></a>

## FAvaModule::HandleViewportStatDisabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 87 · function

```
void FAvaModule::HandleViewportStatDisabled(const TCHAR * InName)
```

Передаёт управление SetRuntimeStatEnabled с аргументами InName, false. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает SetRuntimeStatEnabled(InName, false)
```

<a id="sym-828801"></a>

## FAvaModule::HandleViewportStatDisableAll

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.cpp, строка 92 · function

```
void FAvaModule::HandleViewportStatDisableAll(const bool bInAnyViewport)
```

Передаёт управление EnabledStats.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает EnabledStats.Empty()
```

<a id="sym-828802"></a>

## FAvaModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 13 · prototype

```
void FAvaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0829.md#sym-828791)

Комментарий исходника

```
~ Begin IVPMaterialsEditorModule interface
```

<a id="sym-828803"></a>

## FAvaModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 14 · prototype

```
void FAvaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0829.md#sym-828792)

<a id="sym-828804"></a>

## FAvaModule::SetRuntimeStatProcessingEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 18 · prototype

```
bool FAvaModule::SetRuntimeStatProcessingEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0829.md#sym-828793)

Комментарий исходника

```
~ Begin IAvaModule interface
```

<a id="sym-828805"></a>

## FAvaModule::IsRuntimeStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 19 · prototype

```
bool FAvaModule::IsRuntimeStatEnabled(const FString & InName) const
```

[Разбор связанной реализации](symbols-0829.md#sym-828794)

<a id="sym-828806"></a>

## FAvaModule::SetRuntimeStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 20 · prototype

```
int32 FAvaModule::SetRuntimeStatEnabled(const TCHAR * InName,const bool bInEnabled)
```

[Разбор связанной реализации](symbols-0829.md#sym-828795)

<a id="sym-828807"></a>

## FAvaModule::ShouldShowRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 21 · function

```
bool FAvaModule::ShouldShowRuntimeStats() const
```

AST · строки 21–21

```
21 Возвращает !EnabledStats.IsEmpty()
```

<a id="sym-828808"></a>

## FAvaModule::GetEnabledRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 22 · prototype

```
TArray<FString> FAvaModule::GetEnabledRuntimeStats() const
```

[Разбор связанной реализации](symbols-0829.md#sym-828796)

<a id="sym-828809"></a>

## FAvaModule::OverwriteEnabledRuntimeStats

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 23 · prototype

```
void FAvaModule::OverwriteEnabledRuntimeStats(const TArray<FString> & InEnabledStats)
```

[Разбор связанной реализации](symbols-0829.md#sym-828797)

<a id="sym-828810"></a>

## FAvaModule::HandleViewportStatCheckEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 38 · prototype

```
void FAvaModule::HandleViewportStatCheckEnabled(const TCHAR * InName,bool & bOutCurrentEnabled,bool & bOutOthersEnabled)
```

[Разбор связанной реализации](symbols-0829.md#sym-828798)

Комментарий исходника

```
Delegate handler to see if a stat is enabled
```

<a id="sym-828811"></a>

## FAvaModule::HandleViewportStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 41 · prototype

```
void FAvaModule::HandleViewportStatEnabled(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828799)

Комментарий исходника

```
Delegate handler for when stats are enabled
```

<a id="sym-828812"></a>

## FAvaModule::HandleViewportStatDisabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 44 · prototype

```
void FAvaModule::HandleViewportStatDisabled(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0829.md#sym-828800)

Комментарий исходника

```
Delegate handler for when stats are disabled
```

<a id="sym-828813"></a>

## FAvaModule::HandleViewportStatDisableAll

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaModule.h, строка 47 · prototype

```
void FAvaModule::HandleViewportStatDisableAll(const bool bInAnyViewport)
```

[Разбор связанной реализации](symbols-0829.md#sym-828801)

Комментарий исходника

```
Delegate handler for when all stats are disabled
```

<a id="sym-828814"></a>

## FAvaOutlinerUtils::EditorGetOutliner

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaOutlinerUtils.cpp, строка 13 · function

```
TSharedPtr<IAvaOutliner> FAvaOutlinerUtils::EditorGetOutliner(const UWorld * const InWorld)
```

AST · строки 13–27

```
15 Если (!IsValid(InWorld))
17   Возвращает nullptr
20 Объявляет — UAvaOutlinerSubsystem* const OutlinerSubsystem = InWorld->GetSubsystem<UAvaOutlinerSubsystem>();
21 Если (!IsValid(OutlinerSubsystem))
23   Возвращает nullptr
26 Возвращает OutlinerSubsystem->GetOutliner()
```

<a id="sym-828815"></a>

## FAvaOutlinerUtils::EditorOutlinerItemsToActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaOutlinerUtils.cpp, строка 29 · function

```
bool FAvaOutlinerUtils::EditorOutlinerItemsToActors(const TArray<FAvaOutlinerItemPtr> & InItems,TArray<AActor * > & OutActors)
```

AST · строки 29–66

```
31 Объявляет — const int32 ItemCount = InItems.Num();
33 Вызывает OutActors.Empty()
35 Цикл — for (int32 i = 0; i < ItemCount; ++i)
37   Если (!InItems[i].IsValid())
40     Вызывает OutActors.Empty()
41     Возвращает false
45   Объявляет — const FAvaOutlinerLevel* const LevelItem = InItems[i]->CastTo<FAvaOutlinerLevel>();
46   Если (LevelItem)
48     Возвращает EditorOutlinerItemsToActors(LevelItem->GetChildren(), OutActors)
51   Объявляет — const FAvaOutlinerActor* const ActorItem = InItems[i]->CastTo<FAvaOutlinerActor>();
52   Если (ActorItem)
54     Объявляет — AActor* const ChildActor = ActorItem->GetActor();
55     Если (!IsValid(ChildActor))
57       Вызывает OutActors.Empty()
58       Возвращает false
61     Вызывает OutActors.Add(ChildActor)
65 Возвращает true
```

<a id="sym-828816"></a>

## FAvaOutlinerUtils::EditorOutlinerChildActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaOutlinerUtils.cpp, строка 68 · function

```
TArray<AActor * > FAvaOutlinerUtils::EditorOutlinerChildActors(TSharedPtr<IAvaOutliner> InOutliner,AActor * const InParentActor)
```

AST · строки 68–97

```
70 Если (!InOutliner.IsValid())
72   Возвращает {}
76 Если (!IsValid(InParentActor))
78   Объявляет — TArray<AActor*> OutActors;
79   Если (EditorOutlinerItemsToActors(InOutliner->GetTreeRoot()->GetChildrenMutable(), OutActors))
81     Возвращает OutActors
83   Возвращает {}
86 Объявляет — FAvaOutlinerItemPtr OutlinerItem = InOutliner->FindItem(InParentActor);
87 Если (OutlinerItem.IsValid())
89   Объявляет — TArray<AActor*> OutActors;
90   Если (EditorOutlinerItemsToActors(OutlinerItem->GetChildrenMutable(), OutActors))
92     Возвращает OutActors
96 Возвращает {}
```

<a id="sym-828817"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaScene,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-828818"></a>

## AAvaScene::NotifySceneEvent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 31 · function

```
void AAvaScene::NotifySceneEvent(ESceneAction InAction)
```

AST · строки 31–45

```
33 Если (FEngineAnalytics::IsAvailable())
35   Объявляет — FString ActionName;
36   Выбор ветви — switch (InAction)
38     Ветка ESceneAction::Created
38       Записывает в ActionName значение TEXT("Created")
38       Выходит из ближайшего цикла или switch — break;
39     Ветка ESceneAction::Activated
39       Записывает в ActionName значение TEXT("Activated")
39       Выходит из ближайшего цикла или switch — break;
40     Ветка ESceneAction::Deactivated
40       Записывает в ActionName значение TEXT("Deactivated")
40       Выходит из ближайшего цикла или switch — break;
42   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.Scene") , FAnalyticsEventAttribute(TEXT("Action"), MoveTemp(ActionName)))
```

<a id="sym-828819"></a>

## AAvaScene::GetScene

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 48 · function

```
AAvaScene * AAvaScene::GetScene(ULevel * InLevel,bool bInCreateSceneIfNotFound)
```

AST · строки 48–80

```
50 Если (!IsValid(InLevel))
52   Возвращает nullptr
55 Объявляет — AAvaScene* ExistingScene = nullptr;
58 Если (InLevel->Actors.FindItemByClass<AAvaScene>(&ExistingScene) || !bInCreateSceneIfNotFound)
60   Возвращает ExistingScene
63 Объявляет — UWorld* const World = InLevel->GetWorld();
64 Если (!IsValid(World))
66   Возвращает nullptr
69 Объявляет — FActorSpawnParameters SpawnParameters;
70 Записывает в SpawnParameters.OverrideLevel значение InLevel
71 Ветка препроцессора — #if WITH_EDITOR
72   Записывает в SpawnParameters.bHideFromSceneOutliner значение true
75 Объявляет — AAvaScene* const NewScene = World->SpawnActor<AAvaScene>(SpawnParameters);
76 Ветка препроцессора — #if WITH_EDITOR
77   Вызывает NotifySceneEvent(ESceneAction::Created)
79 Возвращает NewScene
```

<a id="sym-828820"></a>

## AAvaScene::AAvaScene

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 82 · function

```
AAvaScene::AAvaScene()
```

AST с фрагментами · строки 82–101

```
84 Записывает в SceneSettings значение CreateDefaultSubobject<UAvaSceneSettings>(TEXT("SceneSettings"))
86 Записывает в AttributeContainer значение CreateDefaultSubobject<UAvaAttributeContainer>(TEXT("SceneState"))
88 Ветка препроцессора — #if WITH_EDITOR
89   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SceneState = AttributeContainer;
91   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
94 Ветка препроцессора — #if WITH_EDITOR
95   Если (!HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
97     Записывает в PreWorldRenameDelegate значение FWorldDelegates::OnPostWorldRename.AddUObject(this, &AAvaScene::OnWorldRenamed)
98     Записывает в WorldTagGetterDelegate значение UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.AddUObject(this, &AAvaScene::OnGetWorldTags)
```

<a id="sym-828821"></a>

## AAvaScene::GetScenePlayback

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 103 · function

```
IAvaSequencePlaybackObject * AAvaScene::GetScenePlayback() const
```

AST · строки 103–126

```
106 Если (IAvaSequencePlaybackObject* const ScenePlayback = PlaybackObject.GetInterface())
108   Возвращает ScenePlayback
111 Объявляет — UAvaSequenceSubsystem* const SequenceSubsystem = UAvaSequenceSubsystem::Get(GetWorld());
112 Если (!SequenceSubsystem)
114   Возвращает nullptr
117 Объявляет — AAvaScene& MutableThis = *const_cast<AAvaScene*>(this);
118 Если (IAvaSequencePlaybackObject* const ScenePlayback = SequenceSubsystem->FindOrCreatePlaybackObject(GetLevel(), MutableThis))
120   Вызывает MutableThis.PlaybackObject.SetObject(ScenePlayback->ToUObject())
121   Вызывает MutableThis.PlaybackObject.SetInterface(ScenePlayback)
122   Возвращает ScenePlayback
125 Возвращает nullptr
```

<a id="sym-828822"></a>

## AAvaScene::SetAutoStartMode

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 129 · function

```
void AAvaScene::SetAutoStartMode(bool bInAutoStartMode)
```

Выполняет присваивание bAutoStartMode из bInAutoStartMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в bAutoStartMode значение bInAutoStartMode
```

<a id="sym-828823"></a>

## AAvaScene::OnWorldRenamed

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 134 · function

```
void AAvaScene::OnWorldRenamed(UWorld * InWorld)
```

AST · строки 134–148

```
136 Если (FUObjectThreadContext::Get().IsRoutingPostLoad || InWorld != GetWorld())
138   Завершает вызов без значения
141 Перебор — for (UAvaSequence* Sequence : Animations)
143   Если (Sequence)
145     Вызывает Sequence->OnOuterWorldRenamed(this)
```

<a id="sym-828824"></a>

## AAvaScene::OnGetWorldTags

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 150 · function

```
void AAvaScene::OnGetWorldTags(FAssetRegistryTagsContext Context) const
```

AST · строки 150–160

```
152 Объявляет — const UObject* InWorld = Context.GetObject();
153 Если (InWorld != GetTypedOuter<UWorld>())
155   Завершает вызов без значения
158 Объявляет — using namespace UE::Ava;
159 Вызывает Context.AddTag(UObject::FAssetRegistryTag(AssetTags::MotionDesignScene, AssetTags::Values::Enabled, UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-828825"></a>

## AAvaScene::GetSceneLevel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 163 · function

```
ULevel * AAvaScene::GetSceneLevel() const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает GetLevel()
```

<a id="sym-828826"></a>

## AAvaScene::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 168 · function

```
IAvaSequencePlaybackObject * AAvaScene::GetPlaybackObject() const
```

Возвращает результат GetScenePlayback без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает GetScenePlayback()
```

<a id="sym-828827"></a>

## AAvaScene::GetOrCreateRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 173 · function

```
URemoteControlPreset * AAvaScene::GetOrCreateRemoteControlPreset(bool bInCallModify)
```

AST · строки 173–186

```
175 Если (!RemoteControlPreset)
177   Если (bInCallModify)
179     Вызывает Modify()
181   Записывает в RemoteControlPreset значение NewObject<URemoteControlPreset>(this)
182   Записывает в bRemoteControlPresetPresent значение true
183   Вызывает FAvaRemoteControlUtils::RegisterRemoteControlPreset(RemoteControlPreset, /*bInEnsureUniqueId*/ true)
185 Возвращает RemoteControlPreset
```

<a id="sym-828828"></a>

## AAvaScene::GetRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 188 · function

```
URemoteControlPreset * AAvaScene::GetRemoteControlPreset() const
```

AST · строки 188–191

```
190 Возвращает RemoteControlPreset
```

<a id="sym-828829"></a>

## AAvaScene::DestroyRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 193 · function

```
void AAvaScene::DestroyRemoteControlPreset(bool bInCallModify)
```

AST · строки 193–205

```
195 Если (RemoteControlPreset)
197   Если (bInCallModify)
199     Вызывает Modify()
201   Вызывает FAvaRemoteControlUtils::UnregisterRemoteControlPreset(RemoteControlPreset)
202   Записывает в RemoteControlPreset значение nullptr
203   Записывает в bRemoteControlPresetPresent значение false
```

<a id="sym-828830"></a>

## AAvaScene::IsRemoteControlPresetExpectedToBePresent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 207 · function

```
bool AAvaScene::IsRemoteControlPresetExpectedToBePresent() const
```

AST · строки 207–210

```
209 Возвращает bRemoteControlPresetPresent
```

<a id="sym-828831"></a>

## AAvaScene::ToUObject

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 212 · function

```
UObject * AAvaScene::ToUObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 212–215

```
214 Возвращает this
```

<a id="sym-828832"></a>

## AAvaScene::GetContextWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 217 · function

```
UWorld * AAvaScene::GetContextWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает GetWorld()
```

<a id="sym-828833"></a>

## AAvaScene::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 222 · function

```
bool AAvaScene::CreateDirectorInstance(UAvaSequence & InSequence,IMovieScenePlayer & InPlayer,const FMovieSceneSequenceID & InSequenceID,UObject * & OutDirectorInstance)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–229

```
228 Возвращает false
```

<a id="sym-828834"></a>

## AAvaScene::AddSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 231 · function

```
bool AAvaScene::AddSequence(UAvaSequence * InSequence)
```

AST · строки 231–234

```
233 Возвращает AddSequences(MakeArrayView(&InSequence, 1)) > 0
```

<a id="sym-828835"></a>

## AAvaScene::AddSequences

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 236 · function

```
uint32 AAvaScene::AddSequences(TConstArrayView<UAvaSequence * > InSequences)
```

AST · строки 236–263

```
238 Объявляет — uint32 AddedCount = 0;
240 Перебор — for (UAvaSequence* Sequence : InSequences)
242   Если (Sequence && !Animations.Contains(Sequence))
244     Вызывает Animations.Add(Sequence)
245     Операция — ++AddedCount
249 Если (AddedCount == 0)
251   Возвращает 0
254 Вызывает ScheduleRebuildSequenceTree()
256 Ветка препроцессора — #if WITH_EDITOR
257   Если (FEngineAnalytics::IsAvailable())
259     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.Sequence"), TEXT("Action"), TEXT("AddedSequence"))
262 Возвращает AddedCount
```

<a id="sym-828836"></a>

## AAvaScene::RemoveSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 265 · function

```
void AAvaScene::RemoveSequence(UAvaSequence * InSequence)
```

AST · строки 265–274

```
267 Если (InSequence)
269   Вызывает InSequence->Cleanup()
272 Вызывает Animations.Remove(InSequence)
273 Вызывает ScheduleRebuildSequenceTree()
```

<a id="sym-828837"></a>

## AAvaScene::SetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 276 · function

```
void AAvaScene::SetDefaultSequence(UAvaSequence * InSequence)
```

AST · строки 276–283

```
278 Если (IsValid(InSequence))
280   Вызывает AddSequence(InSequence)
281   Записывает в DefaultSequenceIndex значение Animations.Find(InSequence)
```

<a id="sym-828838"></a>

## AAvaScene::GetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 285 · function

```
UAvaSequence * AAvaScene::GetDefaultSequence() const
```

AST · строки 285–292

```
287 Если (Animations.IsValidIndex(DefaultSequenceIndex))
289   Возвращает Animations[DefaultSequenceIndex]
291 Возвращает nullptr
```

<a id="sym-828839"></a>

## AAvaScene::GetSequenceProviderDebugName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 294 · function

```
FName AAvaScene::GetSequenceProviderDebugName() const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает GetFName()
```

<a id="sym-828840"></a>

## AAvaScene::OnEditorSequencerCreated

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 300 · function

```
void AAvaScene::OnEditorSequencerCreated(const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 300–304

```
302 Записывает в EditorSequencer значение InSequencer
303 Вызывает RebuildSequenceTree()
```

<a id="sym-828841"></a>

## AAvaScene::ScheduleRebuildSequenceTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 307 · function

```
void AAvaScene::ScheduleRebuildSequenceTree()
```

AST · строки 307–333

```
310 Если (bPendingAnimTreeUpdate)
312   Завершает вызов без значения
315 Записывает в bPendingAnimTreeUpdate значение true
317 Объявляет — TWeakObjectPtr<AAvaScene> ThisWeak(this);
319 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [ThisWeak](float InDeltaTime)->bool { AAvaScene* const This = ThisWeak.Get(); // Check if we already have Rebuilt the Animation Tree in between when this was added and when it was executed if (This && This->bPendingAnimTreeUpdate) { This->RebuildSequenceTree(); } // Return false for one time execution return false; }))
```

<a id="sym-828842"></a>

## AAvaScene::ScheduleRebuildSequenceTree::__anondf7a07b80102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 321 · function

```
bool AAvaScene::ScheduleRebuildSequenceTree::__anondf7a07b80102(float InDeltaTime)
```

Лямбда AST · строки 321–332

```
320 Захват лямбды — [ThisWeak]
322 Объявляет — AAvaScene* const This = ThisWeak.Get();
325 Если (This && This->bPendingAnimTreeUpdate)
327   Вызывает This->RebuildSequenceTree()
331 Возвращает false
```

<a id="sym-828843"></a>

## AAvaScene::RebuildSequenceTree

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 335 · function

```
void AAvaScene::RebuildSequenceTree()
```

AST · строки 335–339

```
337 Записывает в bPendingAnimTreeUpdate значение false
338 Вызывает IAvaSequenceProvider::RebuildSequenceTree()
```

<a id="sym-828844"></a>

## AAvaScene::OnValuesApplied_Implementation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 341 · function

```
void AAvaScene::OnValuesApplied_Implementation()
```

AST · строки 341–347

```
343 Если (UAvaCameraSubsystem* CameraSubsystem = UAvaCameraSubsystem::Get(this))
345   Вызывает CameraSubsystem->ConditionallyUpdateViewTarget(GetLevel())
```

<a id="sym-828845"></a>

## AAvaScene::PostActorCreated

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 349 · function

```
void AAvaScene::PostActorCreated()
```

AST · строки 349–357

```
351 Вызывает Super::PostActorCreated()
354 Вызывает GetOrCreateRemoteControlPreset()
356 Вызывает RegisterObjects()
```

<a id="sym-828846"></a>

## AAvaScene::PreInitializeComponents

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 359 · function

```
void AAvaScene::PreInitializeComponents()
```

AST · строки 359–368

```
361 Вызывает Super::PreInitializeComponents()
364 Вызывает SceneTree.SortItems()
367 Вызывает SceneTree.ResolveObjects(GetTypedOuter<UWorld>())
```

<a id="sym-828847"></a>

## AAvaScene::BeginPlay

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 370 · function

```
void AAvaScene::BeginPlay()
```

AST · строки 370–378

```
372 Вызывает Super::BeginPlay()
374 Если (UAvaCameraSubsystem* CameraSubsystem = UAvaCameraSubsystem::Get(this))
376   Вызывает CameraSubsystem->RegisterScene(GetLevel())
```

<a id="sym-828848"></a>

## AAvaScene::EndPlay

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 380 · function

```
void AAvaScene::EndPlay(const EEndPlayReason::Type InEndPlayReason)
```

AST · строки 380–388

```
382 Вызывает Super::EndPlay(InEndPlayReason)
384 Если (UAvaCameraSubsystem* CameraSubsystem = UAvaCameraSubsystem::Get(this))
386   Вызывает CameraSubsystem->UnregisterScene(GetLevel())
```

<a id="sym-828849"></a>

## AAvaScene::PostLoad

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 390 · function

```
void AAvaScene::PostLoad()
```

AST · строки 390–405

```
392 Вызывает Super::PostLoad()
394 Если (RemoteControlPreset)
396   Вызывает RemoteControlPreset->ClearFlags(RF_DefaultSubObject)
399 Вызывает RegisterObjects()
401 Если (AttributeContainer)
403   Вызывает AttributeContainer->Initialize(SceneSettings)
```

<a id="sym-828850"></a>

## AAvaScene::PostInitializeComponents

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 407 · function

```
void AAvaScene::PostInitializeComponents()
```

AST · строки 407–414

```
409 Вызывает Super::PostInitializeComponents()
410 Если (AttributeContainer)
412   Вызывает AttributeContainer->Initialize(SceneSettings)
```

<a id="sym-828851"></a>

## AAvaScene::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 416 · function

```
void AAvaScene::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

AST · строки 416–420

```
418 Вызывает Super::PostDuplicate(InDuplicateMode)
419 Вызывает RegisterObjects()
```

<a id="sym-828852"></a>

## AAvaScene::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 422 · function

```
void AAvaScene::PostEditImport()
```

AST · строки 422–426

```
424 Вызывает Super::PostEditImport()
425 Вызывает RegisterObjects()
```

<a id="sym-828853"></a>

## AAvaScene::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 429 · function

```
void AAvaScene::PostEditUndo()
```

AST · строки 429–435

```
431 Вызывает Super::PostEditUndo()
434 Вызывает FAvaRemoteControlUtils::RegisterRemoteControlPreset(RemoteControlPreset, /*bInEnsureUniqueId*/ true)
```

<a id="sym-828854"></a>

## AAvaScene::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 438 · function

```
void AAvaScene::BeginDestroy()
```

AST · строки 438–451

```
440 Вызывает Super::BeginDestroy()
442 Вызывает UnregisterObjects()
444 Ветка препроцессора — #if WITH_EDITOR
445   Вызывает FWorldDelegates::OnPreWorldRename.Remove(PreWorldRenameDelegate)
446   Вызывает PreWorldRenameDelegate.Reset()
448   Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.Remove(WorldTagGetterDelegate)
449   Вызывает WorldTagGetterDelegate.Reset()
```

<a id="sym-828855"></a>

## AAvaScene::RegisterObjects

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 453 · function

```
void AAvaScene::RegisterObjects()
```

AST · строки 453–470

```
455 Если (!HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
457   Вызывает FAvaRemoteControlUtils::RegisterRemoteControlPreset(RemoteControlPreset, /*bInEnsureUniqueId*/ true)
461 Если (UAvaSceneSubsystem* SceneSubsystem = FAvaWorldSubsystemUtils::GetWorldSubsystem<UAvaSceneSubsystem>(this))
463   Вызывает SceneSubsystem->RegisterSceneInterface(GetLevel(), this)
466 Если (UAvaSequenceSubsystem* SequenceSubsystem = FAvaWorldSubsystemUtils::GetWorldSubsystem<UAvaSequenceSubsystem>(this))
468   Вызывает SequenceSubsystem->RegisterSequenceProvider(GetLevel(), this)
```

<a id="sym-828856"></a>

## AAvaScene::UnregisterObjects

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaScene.cpp, строка 472 · function

```
void AAvaScene::UnregisterObjects()
```

AST · строки 472–483

```
474 Если (!HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
476   Вызывает FAvaRemoteControlUtils::UnregisterRemoteControlPreset(RemoteControlPreset)
479 Если (UAvaSequenceSubsystem* SequenceSubsystem = FAvaWorldSubsystemUtils::GetWorldSubsystem<UAvaSequenceSubsystem>(this))
481   Вызывает SequenceSubsystem->UnregisterSequenceProvider(GetLevel(), this)
```

<a id="sym-828857"></a>

## UE::Ava::Private::GetLevel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 21 · function

```
const ULevel * UE::Ava::Private::GetLevel(const UObject * InContextObject,const UWorld * InWorld)
```

AST · строки 21–35

```
23 Если (InContextObject)
25   Если (const ULevel* ContextLevel = Cast<ULevel>(InContextObject))
27     Возвращает ContextLevel
29   Если (const ULevel* OuterLevel = InContextObject->GetTypedOuter<ULevel>())
31     Возвращает OuterLevel
34 Возвращает InWorld ? InWorld->PersistentLevel : nullptr
```

<a id="sym-828858"></a>

## UAvaSceneSubsystem::RegisterSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 38 · function

```
void UAvaSceneSubsystem::RegisterSceneInterface(ULevel * InLevel,IAvaSceneInterface * InSceneInterface)
```

Передаёт управление SceneInterfaces.Add с аргументами InLevel, InSceneInterface. Сам вызов записан как отдельная инструкция.

AST · строки 38–42

```
41 Вызывает SceneInterfaces.Add(InLevel, InSceneInterface)
```

<a id="sym-828859"></a>

## UAvaSceneSubsystem::GetTicker

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 44 · function

```
FTSTicker & UAvaSceneSubsystem::GetTicker()
```

Границы Ctags · строки 44–47

```
46 Возвращает Ticker
```

<a id="sym-828860"></a>

## UAvaSceneSubsystem::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 49 · function

```
IAvaSceneInterface * UAvaSceneSubsystem::GetSceneInterface() const
```

AST · строки 49–56

```
51 Если (UWorld* const World = GetWorld())
53   Возвращает GetSceneInterface(World->PersistentLevel)
55 Возвращает nullptr
```

<a id="sym-828861"></a>

## UAvaSceneSubsystem::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 58 · function

```
IAvaSceneInterface * UAvaSceneSubsystem::GetSceneInterface(const ULevel * InLevel) const
```

AST · строки 58–61

```
60 Возвращает SceneInterfaces.FindRef(InLevel).Get()
```

<a id="sym-828862"></a>

## UAvaSceneSubsystem::FindSceneInterface

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 63 · function

```
IAvaSceneInterface * UAvaSceneSubsystem::FindSceneInterface(const ULevel * InLevel)
```

AST · строки 63–81

```
65 Если (!InLevel)
67   Возвращает nullptr
70 Если (const UAvaSceneSubsystem* SceneSubsystem = InLevel->OwningWorld ? InLevel->OwningWorld->GetSubsystem<UAvaSceneSubsystem>() : nullptr)
72   Если (IAvaSceneInterface* SceneInterface = SceneSubsystem->GetSceneInterface(InLevel))
74     Возвращает SceneInterface
78 Объявляет — AAvaScene* SceneActor = nullptr;
79 Вызывает InLevel->Actors.FindItemByClass(&SceneActor)
80 Возвращает SceneActor
```

<a id="sym-828863"></a>

## UAvaSceneSubsystem::IsReadyToPlay

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 83 · function

```
bool UAvaSceneSubsystem::IsReadyToPlay(const UObject * InContextObject) const
```

AST · строки 83–87

```
85 Объявляет — const IText3DBuildSystemInterface* const TextBuildSystem = UE::Text3D::Utilities::FindBuildSystem(this);
86 Возвращает !TextBuildSystem || !TextBuildSystem->IsBuildInProgress()
```

<a id="sym-828864"></a>

## UAvaSceneSubsystem::FlushBuilds

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 89 · function

```
void UAvaSceneSubsystem::FlushBuilds()
```

AST · строки 89–95

```
91 Если (IText3DBuildSystemInterface* const TextBuildSystem = UE::Text3D::Utilities::FindBuildSystem(this))
93   Вызывает TextBuildSystem->FlushBuilds()
```

<a id="sym-828865"></a>

## UAvaSceneSubsystem::GatherSceneTreeActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 97 · function

```
TArray<AActor * > UAvaSceneSubsystem::GatherSceneTreeActors(const UObject * InContextObject,const AActor * InParentActor,bool bInIncludeDescendants)
```

AST · строки 97–145

```
99 Объявляет — UWorld* const World = GEngine ? GEngine->GetWorldFromContextObject(InContextObject, EGetWorldErrorMode::LogAndReturnNull) : nullptr;
100 Если (!World)
102   Возвращает {}
105 Объявляет — const ULevel* const Level = UE::Ava::Private::GetLevel(InContextObject, World);
106 Если (!Level)
108   Возвращает {}
111 Объявляет — IAvaSceneInterface* const SceneInterface = UAvaSceneSubsystem::FindSceneInterface(Level);
112 Если (!SceneInterface)
114   Возвращает {}
117 Объявляет — FAvaSceneTree& SceneTree = SceneInterface->GetSceneTree();
119 Объявляет — TArray<AActor*> Actors;
120 Если (InParentActor)
122   Вызывает InParentActor->GetAttachedActors(Actors, /*bResetArray*/false, bInIncludeDescendants)
124 Иначе
126   Записывает в Actors значение Level->Actors
129 Если (!SceneTree.IsSorted())
131   Вызывает SceneTree.SortItems()
132   Вызывает SceneTree.ResolveObjects(World)
135 Вызывает Actors.Remove(nullptr)
136 Вызывает Actors.Sort( [&SceneTree, World](const AActor& A, const AActor& B) { const FAvaSceneTreeNode* NodeA = SceneTree.FindObjectTreeNode(&A, World); const FAvaSceneTreeNode* NodeB = SceneTree.FindObjectTreeNode(&B, World); return FAvaSceneTree::CompareTreeItemOrder(NodeA, NodeB); })
144 Возвращает Actors
```

<a id="sym-828866"></a>

## UAvaSceneSubsystem::GatherSceneTreeActors::__anonca60e6e70102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 138 · function

```
UAvaSceneSubsystem::GatherSceneTreeActors::__anonca60e6e70102(const AActor& A, const AActor& B)
```

Лямбда AST · строки 138–142

```
137 Захват лямбды — [&SceneTree, World]
139 Объявляет — const FAvaSceneTreeNode* NodeA = SceneTree.FindObjectTreeNode(&A, World);
140 Объявляет — const FAvaSceneTreeNode* NodeB = SceneTree.FindObjectTreeNode(&B, World);
141 Возвращает FAvaSceneTree::CompareTreeItemOrder(NodeA, NodeB)
```

<a id="sym-828867"></a>

## UAvaSceneSubsystem::PostInitialize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 147 · function

```
void UAvaSceneSubsystem::PostInitialize()
```

AST · строки 147–168

```
149 Вызывает Super::PostInitialize()
151 Объявляет — UWorld* const World = GetWorld();
152 Если (!World)
154   Завершает вызов без значения
158 Цикл — for (FConstLevelIterator LevelIterator = World->GetLevelIterator(); LevelIterator; ++LevelIterator)
160   Объявляет — ULevel* const Level = *LevelIterator;
162   Объявляет — AAvaScene* SceneActor = nullptr;
163   Если (Level && Level->Actors.FindItemByClass(&SceneActor))
165     Вызывает SceneActor->RegisterObjects()
```

<a id="sym-828868"></a>

## UAvaSceneSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 170 · function

```
bool UAvaSceneSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

AST · строки 170–174

```
172 Объявляет — const bool bDisallowedWorld = UE::Ava::Private::GUnsupportedWorlds.Contains(InWorldType);
173 Возвращает !bDisallowedWorld
```

<a id="sym-828869"></a>

## UAvaSceneSubsystem::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 176 · function

```
bool UAvaSceneSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–179

```
178 Возвращает true
```

<a id="sym-828870"></a>

## UAvaSceneSubsystem::Tick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 181 · function

```
void UAvaSceneSubsystem::Tick(float InDeltaTime)
```

AST · строки 181–185

```
183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaSceneSubsystem::Tick)
184 Вызывает Ticker.Tick(InDeltaTime)
```

<a id="sym-828871"></a>

## UAvaSceneSubsystem::GetStatId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/AvaSceneSubsystem.cpp, строка 187 · function

```
TStatId UAvaSceneSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAvaSceneSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAvaSceneSubsystem, STATGROUP_Tickables)
```

<a id="sym-828872"></a>

## FAvaGameInstanceEditorTicker::FAvaGameInstanceEditorTicker

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 33 · function

```
FAvaGameInstanceEditorTicker::FAvaGameInstanceEditorTicker(TDelegate<void (float)> && InDelegate)
```

AST · строки 33–36

```
34 Инициализирует — : TickDelegate(MoveTemp(InDelegate))
35 Пустое тело функции.
```

<a id="sym-828873"></a>

## FAvaGameInstanceEditorTicker::GetTickableTickType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 39 · function

```
ETickableTickType FAvaGameInstanceEditorTicker::GetTickableTickType() const
```

AST · строки 39–42

```
41 Возвращает ETickableTickType::Always
```

<a id="sym-828874"></a>

## FAvaGameInstanceEditorTicker::Tick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 44 · function

```
void FAvaGameInstanceEditorTicker::Tick(float InDeltaTime)
```

Передаёт управление TickDelegate.ExecuteIfBound с аргументами InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает TickDelegate.ExecuteIfBound(InDeltaTime)
```

<a id="sym-828875"></a>

## FAvaGameInstanceEditorTicker::GetStatId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 49 · function

```
TStatId FAvaGameInstanceEditorTicker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAvaGameInstanceEditorTicker, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAvaGameInstanceEditorTicker, STATGROUP_Tickables)
```

<a id="sym-828876"></a>

## UAvaGameInstance::UAvaGameInstance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 63 · function

```
UAvaGameInstance::UAvaGameInstance()
```

AST · строки 63–66

```
64 Инициализирует — : FTickableGameObject(ETickableTickType::Never)
65 Пустое тело функции.
```

<a id="sym-828877"></a>

## UAvaGameInstance::Create

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 68 · function

```
UAvaGameInstance * UAvaGameInstance::Create(UObject * InOuter)
```

AST · строки 68–80

```
70 Вызывает checkf(IsInGameThread(), TEXT("Motion Design Game Instance creation can only happen in Game Thread"))
72 Объявляет — UAvaGameInstance* GameInstance = NewObject<UAvaGameInstance>(InOuter ? InOuter : GEngine);
78 Вызывает GameInstance->CreateWorld()
79 Возвращает GameInstance
```

<a id="sym-828878"></a>

## UAvaGameInstance::CreateWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 82 · function

```
bool UAvaGameInstance::CreateWorld()
```

AST · строки 82–129

```
84 Если (bWorldCreated)
86   Возвращает false
89 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaGameInstance::CreateWorld)
91 Если (!EnginePreExitHandle.IsValid())
93   Записывает в EnginePreExitHandle значение FCoreDelegates::OnEnginePreExit.AddUObject(this, &UAvaGameInstance::OnEnginePreExit)
96 Объявляет — constexpr EWorldType::Type WorldType = EWorldType::Game;
99 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaGameInstance::LoadInstance::InitWorld)
101 Объявляет — const FName MotionDesignWorldName = MakeUniqueObjectName(GetOuter(), UWorld::StaticClass(), TEXT("AvaGameInstanceWorld"));
103 Записывает в PlayWorld значение NewObject<UWorld>(this, MotionDesignWorldName, RF_Transient)
104 Вызывает check(PlayWorld)
105 Записывает в PlayWorld->WorldType значение WorldType
107 Вызывает PlayWorld->InitializeNewWorld(UWorld::InitializationValues() .AllowAudioPlayback(true) .CreatePhysicsScene(true) .RequiresHitProxies(false) .CreateNavigation(true) .CreateAISystem(false) // Disabling AI System until supported in Motion Design. .ShouldSimulatePhysics(true) .SetTransactional(false) //TODO: World Settings )
119 Записывает в WorldContext значение &GEngine->CreateNewWorldContext(WorldType)
120 Вызывает check(WorldContext)
121 Записывает в WorldContext->OwningGameInstance значение this
122 Вызывает WorldContext->SetCurrentWorld(PlayWorld.Get())
124 Вызывает PlayWorld->SetGameInstance(this)
125 Вызывает PlayWorld->SetGameMode(FURL())
127 Записывает в bWorldCreated значение true
128 Возвращает true
```

<a id="sym-828879"></a>

## UAvaGameInstance::BeginPlayWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 131 · function

```
bool UAvaGameInstance::BeginPlayWorld(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

AST · строки 131–204

```
134 Вызывает CancelWorldRequests()
136 Если (bWorldPlaying)
138   Возвращает false
141 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaGameInstance::BeginPlay)
142 Вызывает TRACE_BOOKMARK(TEXT("UAvaGameInstance::BeginPlay"))
144 Записывает в ViewportClient значение NewObject<UAvaGameViewportClient>(GEngine, NAME_None, RF_Transient)
145 Вызывает check(ViewportClient)
147 Записывает в WorldContext->GameViewport значение ViewportClient
150 Вызывает ViewportClient->Init(*WorldContext, this)
151 Вызывает ViewportClient->SetRenderTarget(InWorldPlaySettings.RenderTarget)
152 Записывает в ViewportClient->bIsPlayInEditorViewport значение false
153 Объявляет — FAvaViewportQualitySettings QualitySettingsMutable = InWorldPlaySettings.QualitySettings;
154 Вызывает QualitySettingsMutable.Apply(ViewportClient->EngineShowFlags)
156 Ветка препроцессора — #if ALLOW_CONSOLE
158   Записывает в ViewportClient->ViewportConsole значение NewObject<UConsole>(ViewportClient.Get(), GEngine->ConsoleClass)
160   Вызывает GLog->AddOutputDevice(ViewportClient->ViewportConsole)
163 Объявляет — TSharedPtr<SViewport> ViewportWidget;
164 Записывает в Viewport значение ViewportClient->CreateViewport(ViewportWidget)
165 Вызывает Viewport->SetInitialSize(InWorldPlaySettings.ViewportSize)
166 Записывает в ViewportClient->Viewport значение Viewport.Get()
169 Объявляет — FString Error;
170 Записывает в LocalPlayer значение ViewportClient->SetupInitialLocalPlayer(Error)
171 Если (!LocalPlayer)
173   Вызывает UE_LOGF(LogAva, Error, "Couldn't create initial local player: %ls", *Error)
176 Вызывает PlayWorld->InitializeActorsForPlay(PlayWorld->URL)
178 Если (!LocalPlayer->SpawnPlayActor(TEXT(""), Error, PlayWorld))
180   Вызывает UE_LOGF(LogAva, Error, "Couldn't spawn play actor: %ls", *Error)
183 Ветка препроцессора — #if WITH_EDITOR
184   Если (GEditor)
186     Записывает в WorldTickerEditor значение MakePimpl<FAvaGameInstanceEditorTicker>(TDelegate<void(float)>::CreateUObject(this, &UAvaGameInstance::EditorTick))
188   Иначе
190     Вызывает WorldTickerEditor.Reset()
195 Вызывает SetTickableTickType(ETickableTickType::Always)
197 Вызывает PlayWorld->BeginPlay()
199 Вызывает FCoreDelegates::OnEndFrame.AddUObject(this, &UAvaGameInstance::OnEndFrameTick)
201 Записывает в bWorldPlaying значение true
202 Записывает в PlayingChannelName значение InWorldPlaySettings.ChannelName
203 Возвращает true
```

<a id="sym-828880"></a>

## UAvaGameInstance::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 206 · function

```
void UAvaGameInstance::RequestEndPlayWorld(bool bForceImmediate)
```

AST · строки 206–219

```
208 Если (bWorldPlaying)
210   Если (bForceImmediate)
212     Вызывает EndPlayWorld()
214   Иначе
216     Записывает в bRequestEndPlayWorld значение true
```

<a id="sym-828881"></a>

## UAvaGameInstance::RequestUnloadWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 221 · function

```
void UAvaGameInstance::RequestUnloadWorld(bool bForceImmediate)
```

AST · строки 221–234

```
223 Если (bWorldCreated)
225   Если (bForceImmediate)
227     Вызывает UnloadWorld(/*bShutdown*/true)
229   Иначе
231     Записывает в bRequestUnloadWorld значение true
```

<a id="sym-828882"></a>

## UAvaGameInstance::CancelWorldRequests

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 236 · function

```
void UAvaGameInstance::CancelWorldRequests()
```

AST · строки 236–240

```
238 Записывает в bRequestEndPlayWorld значение false
239 Записывает в bRequestUnloadWorld значение false
```

<a id="sym-828883"></a>

## UAvaGameInstance::UpdateRenderTarget

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 242 · function

```
void UAvaGameInstance::UpdateRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 242–248

```
244 Если (ViewportClient)
246   Вызывает ViewportClient->SetRenderTarget(InRenderTarget)
```

<a id="sym-828884"></a>

## UAvaGameInstance::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 250 · function

```
UTextureRenderTarget2D * UAvaGameInstance::GetRenderTarget() const
```

AST · строки 250–257

```
252 Если (ViewportClient)
254   Возвращает ViewportClient->GetRenderTarget()
256 Возвращает nullptr
```

<a id="sym-828885"></a>

## UAvaGameInstance::UpdateSceneViewportSize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 259 · function

```
void UAvaGameInstance::UpdateSceneViewportSize(const FIntPoint & InViewportSize)
```

AST · строки 259–268

```
261 Если (Viewport.IsValid() && Viewport->GetSize() != InViewportSize)
266   Вызывает Viewport->UpdateViewportRHI(false, InViewportSize.X, InViewportSize.Y, EWindowMode::Type::Windowed, PF_Unknown)
```

<a id="sym-828886"></a>

## UAvaGameInstance::EditorTick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 271 · function

```
void UAvaGameInstance::EditorTick(float InDeltaSeconds)
```

AST · строки 271–289

```
273 Если (!PlayWorld)
275   Завершает вызов без значения
278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaGameInstance::EditorTick)
279 Вызывает PlayWorld->Tick(ELevelTick::LEVELTICK_All, InDeltaSeconds)
283 Если (PlayWorld->AreAlwaysLoadedLevelsLoaded())
286   Вызывает USkyLightComponent::UpdateSkyCaptureContents(PlayWorld)
287   Вызывает UReflectionCaptureComponent::UpdateReflectionCaptureContents(PlayWorld)
```

<a id="sym-828887"></a>

## UAvaGameInstance::TickInternal

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 292 · function

```
void UAvaGameInstance::TickInternal(float InDeltaSeconds)
```

AST · строки 292–325

```
295 Если (!bWorldPlaying || TickedFrame == GFrameCounter)
297   Завершает вызов без значения
300 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaGameInstance::Tick)
301 Записывает в TickedFrame значение GFrameCounter
303 Если (!PlayWorld)
305   Вызывает RequestEndPlayWorld(/*bForceImmediate*/false)
306   Завершает вызов без значения
309 Вызывает ViewportClient->Tick(InDeltaSeconds)
310 Вызывает Viewport->Draw()
312 Если (!bIsRenderTargetReady)
314   Если (!RenderTargetFence.IsValid())
316     Записывает в RenderTargetFence значение MakeUnique<FRenderCommandFence>()
317     Вызывает RenderTargetFence->BeginFence()
319   Иначе
321     Записывает в bIsRenderTargetReady значение RenderTargetFence->IsFenceComplete()
322     Вызывает OnRenderTargetReady.Broadcast(this, PlayingChannelName)
```

<a id="sym-828888"></a>

## UAvaGameInstance::UnloadWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 327 · function

```
void UAvaGameInstance::UnloadWorld(bool bInShutdown)
```

AST · строки 327–359

```
329 Если (bWorldPlaying)
331   Вызывает EndPlayWorld()
334 Записывает в bWorldCreated значение false
335 Записывает в bRequestUnloadWorld значение false
337 Если (PlayWorld)
339   Если (FAudioDeviceHandle AudioDevice = PlayWorld->GetAudioDevice())
341     Вызывает AudioDevice->Flush(PlayWorld, false)
345   Вызывает PlayWorld->SetShouldForceUnloadStreamingLevels(true)
346   Вызывает PlayWorld->FlushLevelStreaming()
348   Вызывает GEngine->DestroyWorldContext(PlayWorld.Get())
349   Вызывает PlayWorld->DestroyWorld(true)
352 Если (bInShutdown)
354   Вызывает Shutdown()
357 Записывает в PlayWorld значение nullptr
358 Записывает в WorldContext значение nullptr
```

<a id="sym-828889"></a>

## UAvaGameInstance::EndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 361 · function

```
void UAvaGameInstance::EndPlayWorld()
```

AST · строки 361–400

```
363 Записывает в bWorldPlaying значение false
364 Записывает в bRequestEndPlayWorld значение false
366 Вызывает SetTickableTickType(ETickableTickType::Never)
368 Ветка препроцессора — #if WITH_EDITOR
369   Вызывает WorldTickerEditor.Reset()
372 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
374 Вызывает OnEndPlay.Broadcast(this, PlayingChannelName)
375 Записывает в PlayingChannelName значение NAME_None
377 Если (LocalPlayer)
379   Вызывает RemoveLocalPlayer(LocalPlayer)
380   Записывает в LocalPlayer значение nullptr
383 Если (PlayWorld)
385   Вызывает PlayWorld->EndPlay(EEndPlayReason::LevelTransition)
388 Вызывает Viewport.Reset()
389 Вызывает RenderTargetFence.Reset()
390 Записывает в bIsRenderTargetReady значение false
392 Ветка препроцессора — #if ALLOW_CONSOLE
393   Если (ViewportClient)
395     Вызывает GLog->RemoveOutputDevice(ViewportClient->ViewportConsole)
399 Записывает в ViewportClient значение nullptr
```

<a id="sym-828890"></a>

## UAvaGameInstance::OnEndFrameTick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 402 · function

```
void UAvaGameInstance::OnEndFrameTick()
```

AST · строки 402–412

```
404 Если (bRequestEndPlayWorld)
406   Вызывает EndPlayWorld()
408 Если (bRequestUnloadWorld)
410   Вызывает UnloadWorld(/*bShutdown*/true)
```

<a id="sym-828891"></a>

## UAvaGameInstance::OnEnginePreExit

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 414 · function

```
void UAvaGameInstance::OnEnginePreExit()
```

AST с фрагментами · строки 414–426

```
416 Если (PlayWorld && PlayWorld->GetAudioDevice())
420   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TGuardValue<bool> RequestExitGuard(GIsRequestingExit, false);
422   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FAudioDeviceHandle EmptyHandle;
424   Вызывает PlayWorld->SetAudioDevice(EmptyHandle)
```

<a id="sym-828892"></a>

## UAvaGameInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 428 · function

```
void UAvaGameInstance::Tick(float InDeltaSeconds)
```

Передаёт управление TickInternal с аргументами InDeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает TickInternal(InDeltaSeconds)
```

<a id="sym-828893"></a>

## UAvaGameInstance::GetStatId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 433 · function

```
TStatId UAvaGameInstance::GetStatId() const
```

Текст тела в диапазоне Ctags · строки 433–436

```
435 Строка реализации — RETURN_QUICK_DECLARE_CYCLE_STAT(UAvaGameInstance, STATGROUP_Tickables)
```

<a id="sym-828894"></a>

## UAvaGameInstance::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 438 · function

```
bool UAvaGameInstance::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 438–441

```
440 Возвращает true
```

<a id="sym-828895"></a>

## UAvaGameInstance::GetTickableGameObjectWorld

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 443 · function

```
UWorld * UAvaGameInstance::GetTickableGameObjectWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 443–447

```
446 Возвращает nullptr
```

<a id="sym-828896"></a>

## UAvaGameInstance::CreateInitialPlayer

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 449 · function

```
ULocalPlayer * UAvaGameInstance::CreateInitialPlayer(FString & OutError)
```

AST · строки 449–475

```
451 Если (!GetGameViewportClient())
453   Если (ensure(IsDedicatedServerInstance()))
455     Записывает в OutError значение FString::Printf(TEXT("Dedicated servers cannot have local players"))
456     Возвращает nullptr
460 Объявляет — const FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser();
462 Если (ULocalPlayer* ExistingLocalPlayer = FindLocalPlayerFromPlatformUserId(UserId))
464   Возвращает ExistingLocalPlayer
467 Если (LocalPlayers.IsEmpty())
469   Объявляет — ULocalPlayer* NewLocalPlayer = NewObject<ULocalPlayer>(GEngine, GEngine->LocalPlayerClass);
470   Вызывает AddLocalPlayer(NewLocalPlayer, UserId)
471   Возвращает NewLocalPlayer
474 Возвращает LocalPlayers[0]
```

<a id="sym-828897"></a>

## UAvaGameInstance::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameInstance.cpp, строка 477 · function

```
void UAvaGameInstance::BeginDestroy()
```

AST · строки 477–486

```
479 Вызывает FCoreDelegates::OnEnginePreExit.Remove(EnginePreExitHandle)
480 Вызывает EnginePreExitHandle.Reset()
482 Вызывает EndPlayWorld()
483 Вызывает UnloadWorld(/*bShutdown*/false)
485 Вызывает Super::BeginDestroy()
```

<a id="sym-828898"></a>

## GetCanvasByName

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameViewportClient.cpp, строка 34 · function

```
UCanvas * GetCanvasByName(FName CanvasName)
```

AST · строки 34–53

```
37 Объявляет — static TMap<FName, UCanvas*> CanvasMap;
38 Объявляет — UCanvas** FoundCanvas = CanvasMap.Find(CanvasName);
39 Если (!FoundCanvas)
41   Объявляет — UCanvas* CanvasObject = FindObject<UCanvas>(GetTransientPackage(), *CanvasName.ToString(), EFindObjectFlags::None);
42   Если (!CanvasObject)
44     Записывает в CanvasObject значение NewObject<UCanvas>(GetTransientPackage(), CanvasName)
45     Вызывает CanvasObject->AddToRoot()
48   Вызывает CanvasMap.Add(CanvasName, CanvasObject)
49   Возвращает CanvasObject
52 Возвращает *FoundCanvas
```

<a id="sym-828899"></a>

## UAvaGameViewportClient::Draw

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameViewportClient.cpp, строка 55 · function

```
void UAvaGameViewportClient::Draw(FViewport * InViewport,FCanvas * InCanvas)
```

AST · строки 55–318

```
57 Если (!GEngine)
59   Завершает вызов без значения
63 Если (RenderTarget.IsValid())
65   Вызывает InCanvas->SetRenderTarget_GameThread(RenderTarget->GameThread_GetRenderTargetResource())
69 Объявляет — const bool bStereoRendering = GEngine->IsStereoscopic3D(InViewport);
72 Объявляет — static FName CanvasObjectName(TEXT("CanvasObject"));
73 Объявляет — UCanvas* CanvasObject = GetCanvasByName(CanvasObjectName);
74 Записывает в CanvasObject->Canvas значение InCanvas
77 Объявляет — FCanvas* DebugCanvas = InViewport->GetDebugCanvas();
78 Объявляет — FIntPoint DebugCanvasSize = InViewport->GetSizeXY();
79 Если (bStereoRendering && GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
81   Записывает в DebugCanvasSize значение GEngine->XRSystem->GetHMDDevice()->GetIdealDebugCanvasRenderTargetSize()
84 Объявляет — static FName DebugCanvasObjectName(TEXT("DebugCanvasObject"));
85 Объявляет — UCanvas* DebugCanvasObject = GetCanvasByName(DebugCanvasObjectName);
86 Вызывает DebugCanvasObject->Init(DebugCanvasSize.X, DebugCanvasSize.Y, nullptr, DebugCanvas)
87 Если (DebugCanvas)
89   Вызывает DebugCanvas->SetScaledToRenderTarget(bStereoRendering)
90   Вызывает DebugCanvas->SetStereoRendering(bStereoRendering)
92 Вызывает InCanvas->SetScaledToRenderTarget(bStereoRendering)
93 Вызывает InCanvas->SetStereoRendering(bStereoRendering)
95 Если (!World)
97   Завершает вызов без значения
100 Объявляет — constexpr bool bCaptureNeedsSceneColor = false;
101 Объявляет — constexpr ESceneCaptureSource SceneCaptureSource = ESceneCaptureSource::SCS_FinalColorLDR;
102 Объявляет — constexpr ESceneCaptureCompositeMode SceneCaptureCompositeMode = ESceneCaptureCompositeMode::SCCM_Overwrite;
107 Объявляет — FGameTime Time = FGameTime::GetTimeSinceAppStart();
110 Объявляет — FSceneViewFamilyContext ViewFamilyContext(FSceneViewFamily::ConstructionValues(InCanvas->GetRenderTarget() , World->Scene , EngineShowFlags) .SetRealtimeUpdate(true) .SetResolveScene(!bCaptureNeedsSceneColor) .SetTime(Time));
117 Записывает в ViewFamilyContext.SceneCaptureSource значение SceneCaptureSource
118 Записывает в ViewFamilyContext.SceneCaptureCompositeMode значение SceneCaptureCompositeMode
119 Записывает в ViewFamilyContext.DebugDPIScale значение GetDPIScale()
120 Записывает в ViewFamilyContext.EngineShowFlags значение EngineShowFlags
122 Ветка препроцессора — #if WITH_EDITOR
123   Если (GIsEditor)
126     Записывает в ViewFamilyContext.EngineShowFlags.ScreenPercentage значение true
130 Если (!bStereoRendering)
133   Вызывает ViewFamilyContext.EngineShowFlags.SetScreenPercentage(false)
136 Записывает в ViewFamilyContext.ViewExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(InViewport))
138 Перебор — for (const TSharedRef<ISceneViewExtension>& ViewExt : ViewFamilyContext.ViewExtensions)
140   Вызывает ViewExt->SetupViewFamily(ViewFamilyContext)
143 Если (bStereoRendering && GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice())
146   Вызывает GEngine->XRSystem->GetHMDDevice()->UpdateScreenSettings(InViewport)
149 Записывает в ViewFamilyContext.ViewMode значение EViewModeIndex::VMI_Lit
150 Вызывает EngineShowFlagOverride(ESFIM_Game, ViewFamilyContext.ViewMode, ViewFamilyContext.EngineShowFlags, false)
152 Объявляет — bool bFinalScreenPercentageShowFlag;
153 Объявляет — bool bUsesDynamicResolution = false;
156 Вызывает checkf(ViewFamilyContext.GetScreenPercentageInterface() == nullptr, TEXT("Some code has tried to set up an alien screen percentage driver, that could be wrong if not supported very well by the RHI."))
160 Если (!ViewFamilyContext.SupportsScreenPercentage())
162   Записывает в ViewFamilyContext.EngineShowFlags.ScreenPercentage значение false
166 Если (!bStereoRendering && ViewFamilyContext.SupportsScreenPercentage())
169   Записывает в ViewFamilyContext.SecondaryViewFraction значение GetDPIDerivedResolutionFraction()
172 Записывает в bFinalScreenPercentageShowFlag значение ViewFamilyContext.EngineShowFlags.ScreenPercentage
175 Объявляет — TArray<FSceneView*> Views;
176 Объявляет — bool bAnyPlayerCameraCut = false;
178 Цикл — for (FLocalPlayerIterator PlayerIterator(GEngine, World); PlayerIterator; ++PlayerIterator)
180   Объявляет — ULocalPlayer* LocalPlayer = *PlayerIterator;
181   Если (!LocalPlayer)
183     Переходит к следующей итерации — continue;
186   Объявляет — const bool bEnableStereo = GEngine->IsStereoscopic3D(InViewport);
187   Объявляет — const int32 NumViews = bStereoRendering ? GEngine->StereoRenderingDevice->GetDesiredNumberOfViews(bStereoRendering) : 1;
189   Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
192     Объявляет — FVector ViewLocation;
193     Объявляет — FRotator ViewRotation;
195     Объявляет — FSceneView* View = LocalPlayer->CalcSceneView(&ViewFamilyContext , ViewLocation , ViewRotation , InViewport , nullptr , bStereoRendering ? ViewIndex : INDEX_NONE);
202     Если (View)
204       Вызывает Views.Add(View)
207       Если (ViewIndex == 0)
210         Записывает в LocalPlayer->LastViewLocation значение ViewLocation
213       Записывает в View->CameraConstrainedViewRect значение View->UnscaledViewRect
216       Объявляет — const float StreamingScale = 1.f / FMath::Clamp<float>(View->LODDistanceFactor, .2f, 1.f);
218       Вызывает IStreamingManager::Get().AddViewInformation(View->ViewMatrices.GetViewOrigin() , View->UnscaledViewRect.Width() , View->UnscaledViewRect.Width() * View->ViewMatrices.GetViewToClip().M[0][0] , StreamingScale)
223       Вызывает World->ViewLocationsRenderedLastFrame.Add(View->ViewMatrices.GetViewOrigin())
225       Объявляет — FWorldCachedViewInfo& WorldViewInfo = World->CachedViewInfoRenderedLastFrame.AddDefaulted_GetRef();
226       Записывает в WorldViewInfo.ViewMatrix значение View->ViewMatrices.GetWorldToView()
227       Записывает в WorldViewInfo.ProjectionMatrix значение View->ViewMatrices.GetViewToClip()
228       Записывает в WorldViewInfo.ViewProjectionMatrix значение View->ViewMatrices.GetWorldToClip()
229       Записывает в WorldViewInfo.ViewToWorld значение View->ViewMatrices.GetViewToWorld()
231       Записывает в World->LastRenderTime значение World->GetTimeSeconds()
235   Если (const APlayerController* const PlayerController = LocalPlayer->PlayerController)
237     Если (APlayerCameraManager* const CameraManager = PlayerController->PlayerCameraManager)
239       Записывает в bAnyPlayerCameraCut значение bAnyPlayerCameraCut || CameraManager->bGameCameraCutThisFrame
241       Записывает в CameraManager->bGameCameraCutThisFrame значение false
246 Вызывает InViewport->SetCameraCut(bAnyPlayerCameraCut)
248 Вызывает InCanvas->Clear(FLinearColor::Transparent)
251 Если (ViewFamilyContext.GetScreenPercentageInterface() == nullptr)
253   Объявляет — float GlobalResolutionFraction = 1.0f;
255   Если (ViewFamilyContext.EngineShowFlags.ScreenPercentage && !bDisableWorldRendering && ViewFamilyContext.Views.Num() > 0)
258     Объявляет — FStaticResolutionFractionHeuristic StaticHeuristic;
259     Вызывает StaticHeuristic.Settings.PullRunTimeRenderingSettings(GetViewStatusForScreenPercentage())
260     Вызывает StaticHeuristic.PullViewFamilyRenderingSettings(ViewFamilyContext)
261     Записывает в StaticHeuristic.DPIScale значение GetDPIScale()
263     Записывает в GlobalResolutionFraction значение StaticHeuristic.ResolveResolutionFraction()
266   Вызывает ViewFamilyContext.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( ViewFamilyContext, GlobalResolutionFraction))
270 Вызывает check(ViewFamilyContext.GetScreenPercentageInterface() != nullptr)
273 Записывает в ViewFamilyContext.EngineShowFlags.ScreenPercentage значение bFinalScreenPercentageShowFlag
275 Если (bStereoRendering && bUsesDynamicResolution)
278   Перебор — for (FSceneView* const View : Views)
280     Если (View->PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::SpatialUpscale)
282       Записывает в View->PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::RawOutput
287 Записывает в ViewFamilyContext.bIsHDR значение InViewport->IsHDRViewport()
289 Если (!bDisableWorldRendering && FSlateApplication::Get().GetPlatformApplication()->IsAllowedToRender())
291   Перебор — for (const TSharedRef<ISceneViewExtension>& ViewExt : ViewFamilyContext.ViewExtensions)
293     Перебор — for (FSceneView* const View : Views)
295       Вызывает ViewExt->SetupView(ViewFamilyContext, *View)
298   Вызывает GetRendererModule().BeginRenderingViewFamily(InCanvas, &ViewFamilyContext)
300 Иначе
302   Вызывает GetRendererModule().PerFrameCleanupIfSkipRenderer()
306 Объявляет — constexpr const UWorld::ELineBatcherType LineBatchersToFlush[] = { UWorld::ELineBatcherType::World, UWorld::ELineBatcherType::Foreground };
307 Вызывает World->FlushLineBatchers(LineBatchersToFlush)
311 Если (!Views.IsEmpty() && IAvaModule::Get().ShouldShowRuntimeStats())
313   Вызывает DrawStatsHUD( World, InViewport, InCanvas, nullptr, DebugProperties, Views[0]->ViewLocation, Views[0]->ViewRotation)
317 Вызывает InCanvas->Flush_GameThread()
```

<a id="sym-828900"></a>

## UAvaGameViewportClient::IsStatEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameViewportClient.cpp, строка 320 · function

```
bool UAvaGameViewportClient::IsStatEnabled(const FString & InName) const
```

AST · строки 320–324

```
323 Возвращает IAvaModule::Get().IsRuntimeStatEnabled(InName)
```

<a id="sym-828901"></a>

## UAvaGameViewportClient::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameViewportClient.cpp, строка 326 · function

```
void UAvaGameViewportClient::AddReferencedObjects(UObject * InThis,FReferenceCollector & InCollector)
```

AST · строки 326–337

```
328 Объявляет — UAvaGameViewportClient* This = CastChecked<UAvaGameViewportClient>(InThis);
329 Перебор — for (FSceneViewStateReference& ViewState : This->ViewStates)
331   Если (ViewState.GetReference())
333     Вызывает ViewState.GetReference()->AddReferencedObjects(InCollector)
336 Вызывает Super::AddReferencedObjects(InThis, InCollector)
```

<a id="sym-828902"></a>

## UAvaGameViewportClient::SetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGameViewportClient.cpp, строка 339 · function

```
void UAvaGameViewportClient::SetRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

Выполняет присваивание RenderTarget из InRenderTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в RenderTarget значение InRenderTarget
```

<a id="sym-828903"></a>

## UAvaGizmoComponent::UAvaGizmoComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 21 · function

```
UAvaGizmoComponent::UAvaGizmoComponent()
```

AST · строки 21–36

```
23 Записывает в PrimaryComponentTick.bCanEverTick значение true
24 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
26 Объявляет — static constexpr const TCHAR* DefaultMaterialPath = TEXT("Material'/Avalanche/M_SeeThrough.M_SeeThrough'");
27 Объявляет — static ConstructorHelpers::FObjectFinderOptional<UMaterialInterface> DefaultMaterial(DefaultMaterialPath);
28 Если (DefaultMaterial.Succeeded())
30   Записывает в Material значение DefaultMaterial.Get()
32 Иначе
34   Вызывает UE_LOGF(LogAva, Warning, "DefaultMaterial could not be loaded from path: '%ls'", DefaultMaterialPath)
```

<a id="sym-828904"></a>

## UAvaGizmoComponent::PostLoad

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 38 · function

```
void UAvaGizmoComponent::PostLoad()
```

AST · строки 38–50

```
40 Вызывает Super::PostLoad()
42 Если (!HasAnyFlags(RF_ClassDefaultObject))
44   Если (bIsGizmoEnabled && !bAreGizmoValuesApplied)
46     Вызывает StoreComponentValues()
47     Вызывает ApplyGizmoValues()
```

<a id="sym-828905"></a>

## UAvaGizmoComponent::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 53 · function

```
void UAvaGizmoComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 53–58

```
55 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
57 Вызывает ApplyGizmoValues()
```

<a id="sym-828906"></a>

## UAvaGizmoComponent::OnRegister

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 61 · function

```
void UAvaGizmoComponent::OnRegister()
```

AST · строки 61–77

```
64 Если (AActor* Owner = GetOwner(); IsValid(Owner))
67   Если (UWorld* World = Owner->GetWorld())
71     Записывает в PostRegisterComponentsHandle значение World->AddOnPostRegisterAllActorComponentsHandler( FOnPostRegisterAllActorComponents::FDelegate::CreateUObject(this, &UAvaGizmoComponent::OnPostRegisterParentComponents))
76 Вызывает Super::OnRegister()
```

<a id="sym-828907"></a>

## UAvaGizmoComponent::OnUnregister

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 79 · function

```
void UAvaGizmoComponent::OnUnregister()
```

AST · строки 79–95

```
82 Если (AActor* Owner = GetOwner(); IsValid(Owner))
85   Если (UWorld* World = Owner->GetWorld())
87     Вызывает World->RemoveOnPostRegisterAllActorComponentsHandler(PostRegisterComponentsHandle)
88     Вызывает PostRegisterComponentsHandle.Reset()
92 Вызывает Super::OnUnregister()
94 Вызывает RestoreComponentValues()
```

<a id="sym-828908"></a>

## UAvaGizmoComponent::OnComponentCreated

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 97 · function

```
void UAvaGizmoComponent::OnComponentCreated()
```

AST · строки 97–109

```
99 Вызывает Super::OnComponentCreated()
101 Если (bIsGizmoEnabled)
103   Если (!bAreGizmoValuesApplied)
105     Вызывает StoreComponentValues()
106     Вызывает ApplyGizmoValues()
```

<a id="sym-828909"></a>

## UAvaGizmoComponent::OnComponentDestroyed

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 111 · function

```
void UAvaGizmoComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 111–120

```
114 Если (!bDestroyingHierarchy)
116   Вызывает RestoreComponentValues()
119 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-828910"></a>

## UAvaGizmoComponent::ApplyGizmoValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 122 · function

```
void UAvaGizmoComponent::ApplyGizmoValues()
```

AST · строки 122–196

```
124 Если (!bIsGizmoEnabled || bIsRestoringValues)
126   Завершает вызов без значения
129 Если (AActor* Owner = GetOwner(); IsValid(Owner))
132   Записывает в bAreGizmoValuesApplied значение true
134   Вызывает ForEachPrimitiveComponent( [this](UPrimitiveComponent* InComponent) { InComponent->bVisibleInReflectionCaptures = false; InComponent->bVisibleInRealTimeSkyCaptures = false; InComponent->bVisibleInRayTracing = false; InComponent->bVisibleInReflections = false; InComponent->SetVisibleInRayTracing(false); InComponent->SetVisibleInSceneCaptureOnly(false); InComponent->SetAffectDistanceFieldLighting(false); InComponent->SetAffectDynamicIndirectLighting(false); InComponent->SetAffectIndirectLightingWhileHidden(false); InComponent->SetCastShadow(bCastShadow); InComponent->SetVisibility(bIsVisibleInEditor, true); InComponent->SetHiddenInGame(bIsHiddenInGame); InComponent->SetRenderCustomDepth(bSetStencil); InComponent->SetCustomDepthStencilValue(StencilId); InComponent->SetRenderInMainPass(bRenderInMainPass); InComponent->SetRenderInDepthPass(bRenderDepth); if (Material) { for (int32 MaterialIdx = 0; MaterialIdx < InComponent->GetNumMaterials(); ++MaterialIdx) { InComponent->SetMaterial(MaterialIdx, Material); } } if (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent)) { DynamicMeshComponent->WireframeColor = WireframeColor; DynamicMeshComponent->SetEnableWireframeRenderPass(bDrawWireframe); } })
174   Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
176     Объявляет — TArray<UActorComponent*> GizmoObjectComponents = Owner->GetComponentsByInterface(UAvaGizmoObjectInterface::StaticClass());
177     Перебор — for (UActorComponent* Component : GizmoObjectComponents)
179       Вызывает IAvaGizmoObjectInterface::Execute_ToggleGizmo(Component, this, true)
183   Ветка препроцессора — #if WITH_EDITOR
184     Если (GEditor)
187       Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
189         Вызывает LevelVC->SetIsCameraCut()
194   Вызывает Owner->MarkComponentsRenderStateDirty()
```

<a id="sym-828911"></a>

## UAvaGizmoComponent::ApplyGizmoValues::__anon83cdb3a00102

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 136 · function

```
UAvaGizmoComponent::ApplyGizmoValues::__anon83cdb3a00102(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 136–172

```
135 Захват лямбды — [this]
137 Записывает в InComponent->bVisibleInReflectionCaptures значение false
138 Записывает в InComponent->bVisibleInRealTimeSkyCaptures значение false
139 Записывает в InComponent->bVisibleInRayTracing значение false
140 Записывает в InComponent->bVisibleInReflections значение false
141 Вызывает InComponent->SetVisibleInRayTracing(false)
142 Вызывает InComponent->SetVisibleInSceneCaptureOnly(false)
144 Вызывает InComponent->SetAffectDistanceFieldLighting(false)
145 Вызывает InComponent->SetAffectDynamicIndirectLighting(false)
146 Вызывает InComponent->SetAffectIndirectLightingWhileHidden(false)
148 Вызывает InComponent->SetCastShadow(bCastShadow)
149 Вызывает InComponent->SetVisibility(bIsVisibleInEditor, true)
150 Вызывает InComponent->SetHiddenInGame(bIsHiddenInGame)
152 Вызывает InComponent->SetRenderCustomDepth(bSetStencil)
153 Вызывает InComponent->SetCustomDepthStencilValue(StencilId)
155 Вызывает InComponent->SetRenderInMainPass(bRenderInMainPass)
156 Вызывает InComponent->SetRenderInDepthPass(bRenderDepth)
158 Если (Material)
160   Цикл — for (int32 MaterialIdx = 0; MaterialIdx < InComponent->GetNumMaterials(); ++MaterialIdx)
162     Вызывает InComponent->SetMaterial(MaterialIdx, Material)
167 Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent))
169   Записывает в DynamicMeshComponent->WireframeColor значение WireframeColor
170   Вызывает DynamicMeshComponent->SetEnableWireframeRenderPass(bDrawWireframe)
```

<a id="sym-828912"></a>

## UAvaGizmoComponent::RestoreComponentValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 198 · function

```
void UAvaGizmoComponent::RestoreComponentValues()
```

AST с фрагментами · строки 198–290

```
200 Если (!bAreGizmoValuesApplied || bIsRestoringValues)
202   Завершает вызов без значения
205 Записывает в bIsRestoringValues значение true
207 Операция — ON_SCOPE_EXIT { bIsRestoringValues = false; }
212 Объявляет — AActor* Owner = GetOwner();
214 Если (IsValid(Owner) && !Owner->IsActorBeingDestroyed() && !Owner->IsUnreachable())
216   Записывает в bAreGizmoValuesApplied значение false
218   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
219   Вызывает Owner->GetComponents<UPrimitiveComponent>(PrimitiveComponents, bApplyToChildActors)
221   Перебор — for (UPrimitiveComponent* Component : PrimitiveComponents)
223     Если (!IsValid(Component) || Component->IsBeingDestroyed() || Component->IsUnreachable())
225       Переходит к следующей итерации — continue;
228     Объявляет — FSoftComponentReference ComponentReference;
229     Записывает в ComponentReference.PathToComponent значение Component->GetPathName(Owner)
231     Если (FAvaGizmoComponentPrimitiveValues* StoredComponentValues = ComponentValues.Find(ComponentReference))
233       Записывает в Component->bVisibleInReflectionCaptures значение StoredComponentValues->bVisibleInReflectionCaptures
234       Записывает в Component->bVisibleInRealTimeSkyCaptures значение StoredComponentValues->bVisibleInRealTimeSkyCaptures
235       Записывает в Component->bVisibleInRayTracing значение StoredComponentValues->bVisibleInRayTracing
236       Записывает в Component->bVisibleInReflections значение StoredComponentValues->bVisibleInReflections
238       Вызывает Component->SetAffectDistanceFieldLighting(StoredComponentValues->bAffectDistanceFieldLighting)
239       Вызывает Component->SetAffectDynamicIndirectLighting(StoredComponentValues->bAffectDynamicIndirectLighting)
240       Вызывает Component->SetAffectIndirectLightingWhileHidden(StoredComponentValues->bAffectIndirectLightingWhileHidden)
242       Записывает в Component->CastShadow значение StoredComponentValues->bCastShadow
243       Вызывает Component->SetVisibility(StoredComponentValues->bIsVisible)
244       Записывает в Component->bHiddenInGame значение StoredComponentValues->bIsHiddenInGame
246       Вызывает Component->SetRenderCustomDepth(StoredComponentValues->bRendersCustomDepth)
247       Вызывает Component->SetCustomDepthStencilValue(StoredComponentValues->CustomStencilId)
249       Вызывает Component->SetRenderInMainPass(StoredComponentValues->bRendersInMainPass)
250       Вызывает Component->SetRenderInDepthPass(StoredComponentValues->bRendersDepth)
252       Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
254         Вызывает DynamicMeshComponent->SetEnableWireframeRenderPass(StoredComponentValues->bDrawWireframe)
255         Записывает в DynamicMeshComponent->WireframeColor значение StoredComponentValues->WireframeColor
258       Объявляет — const int32 ActualNumMaterials = Component->GetNumMaterials();
259       Объявляет — const int32 ExpectedNumMaterials = StoredComponentValues->Materials.Num();
261       Если (ActualNumMaterials != ExpectedNumMaterials)
263         Вызывает UE_LOGF(LogTemp, Warning, "Material count mismatch when restoring component '%ls' - got %i, expected %i", *Component->GetName(), ActualNumMaterials, ExpectedNumMaterials)
269       Цикл — for (int32 MaterialIdx = 0; MaterialIdx < FMath::Min(ActualNumMaterials, ExpectedNumMaterials); ++MaterialIdx)
271         Вызывает Component->SetMaterial(MaterialIdx, StoredComponentValues->Materials[MaterialIdx])
276   Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
278     Объявляет — TArray<UActorComponent*> GizmoObjectComponents = Owner->GetComponentsByInterface(UAvaGizmoObjectInterface::StaticClass());
279     Перебор — for (UActorComponent* Component : GizmoObjectComponents)
281       Если (IsValid(Component) && !Component->IsBeingDestroyed() && !Component->IsUnreachable())
283         Вызывает IAvaGizmoObjectInterface::Execute_ToggleGizmo(Component, this, false)
288   Вызывает Owner->MarkComponentsRenderStateDirty()
```

<a id="sym-828913"></a>

## UAvaGizmoComponent::SetGizmoEnabled

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 292 · function

```
void UAvaGizmoComponent::SetGizmoEnabled(const bool bInIsEnabled)
```

AST · строки 292–306

```
294 Если (bIsGizmoEnabled != bInIsEnabled)
296   Записывает в bIsGizmoEnabled значение bInIsEnabled
297   Если (bIsGizmoEnabled)
299     Вызывает ApplyGizmoValues()
301   Иначе
303     Вызывает RestoreComponentValues()
```

<a id="sym-828914"></a>

## UAvaGizmoComponent::AppliesToChildActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 308 · function

```
bool UAvaGizmoComponent::AppliesToChildActors() const
```

AST · строки 308–311

```
310 Возвращает bApplyToChildActors
```

<a id="sym-828915"></a>

## UAvaGizmoComponent::SetApplyToChildActors

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 313 · function

```
void UAvaGizmoComponent::SetApplyToChildActors(bool bInValue)
```

AST · строки 313–320

```
315 Если (bApplyToChildActors != bInValue)
317   Записывает в bApplyToChildActors значение bInValue
318   Вызывает ApplyGizmoValues()
```

<a id="sym-828916"></a>

## UAvaGizmoComponent::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 322 · function

```
UMaterialInterface * UAvaGizmoComponent::GetMaterial() const
```

AST · строки 322–325

```
324 Возвращает Material
```

<a id="sym-828917"></a>

## UAvaGizmoComponent::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 327 · function

```
void UAvaGizmoComponent::SetMaterial(UMaterialInterface * InMaterial)
```

AST · строки 327–341

```
329 Если (Material != InMaterial)
331   Записывает в Material значение InMaterial
332   Вызывает ApplyToEachPrimitiveComponent( [Material = Material](UPrimitiveComponent* InComponent) { for (int32 MaterialIdx = 0; MaterialIdx < InComponent->GetNumMaterials(); ++MaterialIdx) { InComponent->SetMaterial(MaterialIdx, Material); } })
```

<a id="sym-828918"></a>

## UAvaGizmoComponent::SetMaterial::__anon83cdb3a00202

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 334 · function

```
UAvaGizmoComponent::SetMaterial::__anon83cdb3a00202(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 334–339

```
333 Захват лямбды — [Material = Material]
335 Цикл — for (int32 MaterialIdx = 0; MaterialIdx < InComponent->GetNumMaterials(); ++MaterialIdx)
337   Вызывает InComponent->SetMaterial(MaterialIdx, Material)
```

<a id="sym-828919"></a>

## UAvaGizmoComponent::SetMaterialToDefault

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 343 · function

```
void UAvaGizmoComponent::SetMaterialToDefault()
```

Передаёт управление SetMaterial с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает SetMaterial(nullptr)
```

<a id="sym-828920"></a>

## UAvaGizmoComponent::SetMaterialToSeeThrough

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 348 · function

```
void UAvaGizmoComponent::SetMaterialToSeeThrough()
```

Передаёт управление SetMaterial с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает SetMaterial(nullptr)
```

<a id="sym-828921"></a>

## UAvaGizmoComponent::CastsShadow

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 353 · function

```
bool UAvaGizmoComponent::CastsShadow() const
```

AST · строки 353–356

```
355 Возвращает bCastShadow
```

<a id="sym-828922"></a>

## UAvaGizmoComponent::SetCastShadow

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 358 · function

```
void UAvaGizmoComponent::SetCastShadow(bool bInValue)
```

AST · строки 358–369

```
360 Если (bCastShadow != bInValue)
362   Записывает в bCastShadow значение bInValue
363   Вызывает ApplyToEachPrimitiveComponent( [bCastShadow = bCastShadow](UPrimitiveComponent* InComponent) { InComponent->SetCastShadow(bCastShadow); })
```

<a id="sym-828923"></a>

## UAvaGizmoComponent::SetCastShadow::__anon83cdb3a00302

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 365 · function

```
UAvaGizmoComponent::SetCastShadow::__anon83cdb3a00302(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [bCastShadow = bCastShadow]
366 Вызывает InComponent->SetCastShadow(bCastShadow)
```

<a id="sym-828924"></a>

## UAvaGizmoComponent::IsVisibleInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 371 · function

```
bool UAvaGizmoComponent::IsVisibleInEditor() const
```

AST · строки 371–374

```
373 Возвращает bIsVisibleInEditor
```

<a id="sym-828925"></a>

## UAvaGizmoComponent::SetVisibleInEditor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 376 · function

```
void UAvaGizmoComponent::SetVisibleInEditor(bool bInValue)
```

AST · строки 376–387

```
378 Если (bIsVisibleInEditor != bInValue)
380   Записывает в bIsVisibleInEditor значение bInValue
381   Вызывает ApplyToEachPrimitiveComponent( [bIsVisibleInEditor = bIsVisibleInEditor](UPrimitiveComponent* InComponent) { InComponent->SetVisibility(bIsVisibleInEditor, true); })
```

<a id="sym-828926"></a>

## UAvaGizmoComponent::SetVisibleInEditor::__anon83cdb3a00402

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 383 · function

```
UAvaGizmoComponent::SetVisibleInEditor::__anon83cdb3a00402(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 383–385

```
382 Захват лямбды — [bIsVisibleInEditor = bIsVisibleInEditor]
384 Вызывает InComponent->SetVisibility(bIsVisibleInEditor, true)
```

<a id="sym-828927"></a>

## UAvaGizmoComponent::IsHiddenInGame

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 389 · function

```
bool UAvaGizmoComponent::IsHiddenInGame() const
```

AST · строки 389–392

```
391 Возвращает bIsHiddenInGame
```

<a id="sym-828928"></a>

## UAvaGizmoComponent::SetHiddenInGame

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 394 · function

```
void UAvaGizmoComponent::SetHiddenInGame(bool bInValue)
```

AST · строки 394–405

```
396 Если (bIsHiddenInGame != bInValue)
398   Записывает в bIsHiddenInGame значение bInValue
399   Вызывает ApplyToEachPrimitiveComponent( [bIsHiddenInGame = bIsHiddenInGame](UPrimitiveComponent* InComponent) { InComponent->SetHiddenInGame(bIsHiddenInGame); })
```

<a id="sym-828929"></a>

## UAvaGizmoComponent::SetHiddenInGame::__anon83cdb3a00502

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 401 · function

```
UAvaGizmoComponent::SetHiddenInGame::__anon83cdb3a00502(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [bIsHiddenInGame = bIsHiddenInGame]
402 Вызывает InComponent->SetHiddenInGame(bIsHiddenInGame)
```

<a id="sym-828930"></a>

## UAvaGizmoComponent::RendersInMainPass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 407 · function

```
bool UAvaGizmoComponent::RendersInMainPass() const
```

AST · строки 407–410

```
409 Возвращает bRenderInMainPass
```

<a id="sym-828931"></a>

## UAvaGizmoComponent::SetRenderInMainPass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 412 · function

```
void UAvaGizmoComponent::SetRenderInMainPass(const bool bInValue)
```

AST · строки 412–423

```
414 Если (bRenderInMainPass != bInValue)
416   Записывает в bRenderInMainPass значение bInValue
417   Вызывает ApplyToEachPrimitiveComponent( [bRenderInMainPass = bRenderInMainPass](UPrimitiveComponent* InComponent) { InComponent->SetRenderInMainPass(bRenderInMainPass); })
```

<a id="sym-828932"></a>

## UAvaGizmoComponent::SetRenderInMainPass::__anon83cdb3a00602

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 419 · function

```
UAvaGizmoComponent::SetRenderInMainPass::__anon83cdb3a00602(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [bRenderInMainPass = bRenderInMainPass]
420 Вызывает InComponent->SetRenderInMainPass(bRenderInMainPass)
```

<a id="sym-828933"></a>

## UAvaGizmoComponent::RendersDepth

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 425 · function

```
bool UAvaGizmoComponent::RendersDepth() const
```

AST · строки 425–428

```
427 Возвращает bRenderDepth
```

<a id="sym-828934"></a>

## UAvaGizmoComponent::SetRenderDepth

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 430 · function

```
void UAvaGizmoComponent::SetRenderDepth(const bool bInValue)
```

AST · строки 430–441

```
432 Если (bRenderDepth != bInValue)
434   Записывает в bRenderDepth значение bInValue
435   Вызывает ApplyToEachPrimitiveComponent( [bRenderDepth = bRenderDepth](UPrimitiveComponent* InComponent) { InComponent->SetRenderInDepthPass(bRenderDepth); })
```

<a id="sym-828935"></a>

## UAvaGizmoComponent::SetRenderDepth::__anon83cdb3a00702

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 437 · function

```
UAvaGizmoComponent::SetRenderDepth::__anon83cdb3a00702(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — [bRenderDepth = bRenderDepth]
438 Вызывает InComponent->SetRenderInDepthPass(bRenderDepth)
```

<a id="sym-828936"></a>

## UAvaGizmoComponent::ShowsWireframe

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 443 · function

```
bool UAvaGizmoComponent::ShowsWireframe() const
```

AST · строки 443–446

```
445 Возвращает bDrawWireframe
```

<a id="sym-828937"></a>

## UAvaGizmoComponent::SetShowWireframe

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 448 · function

```
void UAvaGizmoComponent::SetShowWireframe(bool bInValue)
```

AST · строки 448–462

```
450 Если (bDrawWireframe != bInValue)
452   Записывает в bDrawWireframe значение bInValue
453   Вызывает ApplyToEachPrimitiveComponent( [bDrawWireframe = bDrawWireframe](UPrimitiveComponent* InComponent) { if (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent)) { DynamicMeshComponent->SetEnableWireframeRenderPass(bDrawWireframe); } })
```

<a id="sym-828938"></a>

## UAvaGizmoComponent::SetShowWireframe::__anon83cdb3a00802

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 455 · function

```
UAvaGizmoComponent::SetShowWireframe::__anon83cdb3a00802(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 455–460

```
454 Захват лямбды — [bDrawWireframe = bDrawWireframe]
456 Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent))
458   Вызывает DynamicMeshComponent->SetEnableWireframeRenderPass(bDrawWireframe)
```

<a id="sym-828939"></a>

## UAvaGizmoComponent::SetWireframeColor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 464 · function

```
void UAvaGizmoComponent::SetWireframeColor(const FLinearColor & InColor)
```

AST · строки 464–478

```
466 Если (WireframeColor != InColor)
468   Записывает в WireframeColor значение InColor
469   Вызывает ApplyToEachPrimitiveComponent( [WireframeColor = WireframeColor](UPrimitiveComponent* InComponent) { if (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent)) { DynamicMeshComponent->WireframeColor = WireframeColor; } })
```

<a id="sym-828940"></a>

## UAvaGizmoComponent::SetWireframeColor::__anon83cdb3a00902

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 471 · function

```
UAvaGizmoComponent::SetWireframeColor::__anon83cdb3a00902(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 471–476

```
470 Захват лямбды — [WireframeColor = WireframeColor]
472 Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent))
474   Записывает в DynamicMeshComponent->WireframeColor значение WireframeColor
```

<a id="sym-828941"></a>

## UAvaGizmoComponent::SetsStencil

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 480 · function

```
bool UAvaGizmoComponent::SetsStencil() const
```

AST · строки 480–483

```
482 Возвращает bSetStencil
```

<a id="sym-828942"></a>

## UAvaGizmoComponent::SetsStencil

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 485 · function

```
void UAvaGizmoComponent::SetsStencil(const bool bInSetStencil)
```

AST · строки 485–496

```
487 Если (bSetStencil != bInSetStencil)
489   Записывает в bSetStencil значение bInSetStencil
490   Вызывает ApplyToEachPrimitiveComponent( [bSetStencil = bSetStencil](UPrimitiveComponent* InComponent) { InComponent->SetRenderCustomDepth(bSetStencil); })
```

<a id="sym-828943"></a>

## UAvaGizmoComponent::SetsStencil::__anon83cdb3a00a02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 492 · function

```
UAvaGizmoComponent::SetsStencil::__anon83cdb3a00a02(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [bSetStencil = bSetStencil]
493 Вызывает InComponent->SetRenderCustomDepth(bSetStencil)
```

<a id="sym-828944"></a>

## UAvaGizmoComponent::GetStencilId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 498 · function

```
const uint8 UAvaGizmoComponent::GetStencilId() const
```

AST · строки 498–501

```
500 Возвращает StencilId
```

<a id="sym-828945"></a>

## UAvaGizmoComponent::SetStencilId

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 503 · function

```
void UAvaGizmoComponent::SetStencilId(const uint8 InStencilId)
```

AST · строки 503–514

```
505 Если (StencilId != InStencilId)
507   Записывает в StencilId значение InStencilId
508   Вызывает ApplyToEachPrimitiveComponent( [StencilId = StencilId](UPrimitiveComponent* InComponent) { InComponent->SetCustomDepthStencilValue(StencilId); })
```

<a id="sym-828946"></a>

## UAvaGizmoComponent::SetStencilId::__anon83cdb3a00b02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 510 · function

```
UAvaGizmoComponent::SetStencilId::__anon83cdb3a00b02(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 510–512

```
509 Захват лямбды — [StencilId = StencilId]
511 Вызывает InComponent->SetCustomDepthStencilValue(StencilId)
```

<a id="sym-828947"></a>

## UAvaGizmoComponent::StoreComponentValues

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 516 · function

```
void UAvaGizmoComponent::StoreComponentValues()
```

AST · строки 516–576

```
518 Если (!HasAnyFlags(RF_ClassDefaultObject))
520   Если (const AActor* Owner = GetOwner(); IsValid(Owner))
523     Объявляет — bool bWasOneOrMorePrimitiveComponents = false;
524     Вызывает ForEachPrimitiveComponent( [this, Owner, &bWasOneOrMorePrimitiveComponents](UPrimitiveComponent* InComponent) { bWasOneOrMorePrimitiveComponents = true; FSoftComponentReference ComponentReference; ComponentReference.PathToComponent = InComponent->GetPathName(Owner); FAvaGizmoComponentPrimitiveValues& StoredComponentValues = ComponentValues.FindOrAdd(ComponentReference); StoredComponentValues.bVisibleInReflectionCaptures = InComponent->bVisibleInReflectionCaptures; StoredComponentValues.bVisibleInRealTimeSkyCaptures = InComponent->bVisibleInRealTimeSkyCaptures; StoredComponentValues.bVisibleInRayTracing = InComponent->bVisibleInRayTracing; StoredComponentValues.bVisibleInReflections = InComponent->bVisibleInReflections; StoredComponentValues.bAffectDistanceFieldLighting = InComponent->bAffectDistanceFieldLighting; StoredComponentValues.bAffectDynamicIndirectLighting = InComponent->bAffectDynamicIndirectLighting; StoredComponentValues.bAffectIndirectLightingWhileHidden = InComponent->bAffectIndirectLightingWhileHidden; StoredComponentValues.bCastShadow = InComponent->CastShadow; StoredComponentValues.bIsVisible = InComponent->IsVisible(); StoredComponentValues.bIsHiddenInGame = InComponent->bHiddenInGame; StoredComponentValues.bRendersCustomDepth = InComponent->bRenderCustomDepth > 0; StoredComponentValues.CustomStencilId = InComponent->CustomDepthStencilValue; StoredComponentValues.bRendersInMainPass = InComponent->bRenderInMainPass; StoredComponentValues.bRendersDepth = InComponent->bRenderInDepthPass; // @todo: move this impl specific stuff to a Handler/Provider subsystem if (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent)) { StoredComponentValues.bDrawWireframe = DynamicMeshComponent->GetEnableWireframeRenderPass(); StoredComponentValues.WireframeColor = DynamicMeshComponent->WireframeColor; } TArray<UMaterialInterface*> UsedMaterials; InComponent->GetUsedMaterials(UsedMaterials); StoredComponentValues.Materials.Reset(UsedMaterials.Num()); Algo::Transform(UsedMaterials, StoredComponentValues.Materials, [](UMaterialInterface* InMaterial) { return InMaterial; }); })
570     Если (!bWasOneOrMorePrimitiveComponents)
572       Вызывает UE_LOGF(LogAva, Warning, "Actor '%ls' doesn't contain any components applicable to UAvaGizmoComponent", *Owner->GetName())
```

<a id="sym-828948"></a>

## UAvaGizmoComponent::StoreComponentValues::__anon83cdb3a00c02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 526 · function

```
UAvaGizmoComponent::StoreComponentValues::__anon83cdb3a00c02(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 526–568

```
525 Захват лямбды — [this, Owner, &bWasOneOrMorePrimitiveComponents]
527 Записывает в bWasOneOrMorePrimitiveComponents значение true
529 Объявляет — FSoftComponentReference ComponentReference;
530 Записывает в ComponentReference.PathToComponent значение InComponent->GetPathName(Owner)
532 Объявляет — FAvaGizmoComponentPrimitiveValues& StoredComponentValues = ComponentValues.FindOrAdd(ComponentReference);
534 Записывает в StoredComponentValues.bVisibleInReflectionCaptures значение InComponent->bVisibleInReflectionCaptures
535 Записывает в StoredComponentValues.bVisibleInRealTimeSkyCaptures значение InComponent->bVisibleInRealTimeSkyCaptures
536 Записывает в StoredComponentValues.bVisibleInRayTracing значение InComponent->bVisibleInRayTracing
537 Записывает в StoredComponentValues.bVisibleInReflections значение InComponent->bVisibleInReflections
539 Записывает в StoredComponentValues.bAffectDistanceFieldLighting значение InComponent->bAffectDistanceFieldLighting
540 Записывает в StoredComponentValues.bAffectDynamicIndirectLighting значение InComponent->bAffectDynamicIndirectLighting
541 Записывает в StoredComponentValues.bAffectIndirectLightingWhileHidden значение InComponent->bAffectIndirectLightingWhileHidden
543 Записывает в StoredComponentValues.bCastShadow значение InComponent->CastShadow
544 Записывает в StoredComponentValues.bIsVisible значение InComponent->IsVisible()
545 Записывает в StoredComponentValues.bIsHiddenInGame значение InComponent->bHiddenInGame
547 Записывает в StoredComponentValues.bRendersCustomDepth значение InComponent->bRenderCustomDepth > 0
548 Записывает в StoredComponentValues.CustomStencilId значение InComponent->CustomDepthStencilValue
550 Записывает в StoredComponentValues.bRendersInMainPass значение InComponent->bRenderInMainPass
551 Записывает в StoredComponentValues.bRendersDepth значение InComponent->bRenderInDepthPass
554 Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent))
556   Записывает в StoredComponentValues.bDrawWireframe значение DynamicMeshComponent->GetEnableWireframeRenderPass()
557   Записывает в StoredComponentValues.WireframeColor значение DynamicMeshComponent->WireframeColor
560 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
561 Вызывает InComponent->GetUsedMaterials(UsedMaterials)
563 Вызывает StoredComponentValues.Materials.Reset(UsedMaterials.Num())
564 Вызывает Algo::Transform(UsedMaterials, StoredComponentValues.Materials, [](UMaterialInterface* InMaterial) { return InMaterial; })
```

<a id="sym-828949"></a>

## UAvaGizmoComponent::StoreComponentValues::__anon83cdb3a00c02::__anon83cdb3a00d02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 565 · function

```
UAvaGizmoComponent::StoreComponentValues::__anon83cdb3a00c02::__anon83cdb3a00d02(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — []
566 Возвращает InMaterial
```

<a id="sym-828950"></a>

## UAvaGizmoComponent::OnPostRegisterParentComponents

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 578 · function

```
void UAvaGizmoComponent::OnPostRegisterParentComponents(AActor * InActor)
```

AST · строки 578–601

```
580 Если (AActor* Owner = GetOwner(); IsValid(Owner) && Owner == InActor)
583   Если (bIsGizmoEnabled)
585     Если (!bAreGizmoValuesApplied)
587       Вызывает StoreComponentValues()
590       Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = TWeakObjectPtr<UAvaGizmoComponent>(this)]() { if (UAvaGizmoComponent* StrongThis = WeakThis.Get(); UObjectInitialized() && StrongThis) { StrongThis->ApplyGizmoValues(); } })
```

<a id="sym-828951"></a>

## UAvaGizmoComponent::OnPostRegisterParentComponents::__anon83cdb3a00e02

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 591 · function

```
UAvaGizmoComponent::OnPostRegisterParentComponents::__anon83cdb3a00e02()
```

Лямбда AST · строки 591–597

```
590 Захват лямбды — [WeakThis = TWeakObjectPtr<UAvaGizmoComponent>(this)]
592 Если (UAvaGizmoComponent* StrongThis = WeakThis.Get(); UObjectInitialized() && StrongThis)
595   Вызывает StrongThis->ApplyGizmoValues()
```

<a id="sym-828952"></a>

## UAvaGizmoComponent::ForEachPrimitiveComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 603 · function

```
void UAvaGizmoComponent::ForEachPrimitiveComponent(TFunctionRef<void (UPrimitiveComponent *)> InFunc)
```

AST · строки 603–621

```
605 Если (AActor* Owner = GetOwner(); IsValid(Owner))
608   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
609   Вызывает Owner->GetComponents<UPrimitiveComponent>(PrimitiveComponents, bApplyToChildActors)
611   Перебор — for (UPrimitiveComponent* Component : PrimitiveComponents)
613     Если (!IsValid(Component))
615       Переходит к следующей итерации — continue;
618     Вызывает InFunc(Component)
```

<a id="sym-828953"></a>

## UAvaGizmoComponent::ApplyToEachPrimitiveComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaGizmoComponent.cpp, строка 623 · function

```
void UAvaGizmoComponent::ApplyToEachPrimitiveComponent(TFunctionRef<void (UPrimitiveComponent *)> InFunc)
```

AST · строки 623–637

```
625 Если (!bIsGizmoEnabled || bIsRestoringValues)
627   Завершает вызов без значения
630 Если (AActor* Owner = GetOwner(); IsValid(Owner))
633   Записывает в bAreGizmoValuesApplied значение true
635   Вызывает ForEachPrimitiveComponent(MoveTemp(InFunc))
```

<a id="sym-828954"></a>

## AAvaNullActor::AAvaNullActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaNullActor.cpp, строка 9 · function

```
AAvaNullActor::AAvaNullActor()
```

AST · строки 9–15

```
11 Записывает в PrimaryActorTick.bCanEverTick значение false
13 Записывает в NullComponent значение CreateDefaultSubobject<UAvaNullComponent>(TEXT("NullComponent"))
14 Вызывает SetRootComponent(NullComponent)
```

<a id="sym-828955"></a>

## AAvaNullActor::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaNullActor.cpp, строка 18 · function

```
FString AAvaNullActor::GetDefaultActorLabel() const
```

Возвращает результат TEXT с аргументами "Null Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("Null Actor")
```

<a id="sym-828956"></a>

## UAvaNullComponent::UAvaNullComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaNullComponent.cpp, строка 5 · function

```
UAvaNullComponent::UAvaNullComponent()
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5–8

```
7 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-828957"></a>

## FAvaSoftAssetPath::GetAssetTypeFromClass

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaSoftAssetPtr.cpp, строка 6 · function

```
EMotionDesignAssetType FAvaSoftAssetPath::GetAssetTypeFromClass(const FSoftClassPath & InAssetClassPath,bool bInLoadIfUnknown)
```

AST · строки 6–25

```
8 Объявляет — static const FSoftClassPath WorldClassPath(UWorld::StaticClass());
10 Если (InAssetClassPath == WorldClassPath)
12   Возвращает EMotionDesignAssetType::World
16 Если (InAssetClassPath.IsValid())
18   Объявляет — const UClass* AssetClass = InAssetClassPath.ResolveClass();
19   Если (AssetClass->IsChildOf(UWorld::StaticClass()))
21     Возвращает EMotionDesignAssetType::World
24 Возвращает EMotionDesignAssetType::Unknown
```

<a id="sym-828958"></a>

## FAvaSoftAssetPtr::GetAssetType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaSoftAssetPtr.cpp, строка 27 · function

```
EMotionDesignAssetType FAvaSoftAssetPtr::GetAssetType(bool bInLoadIfUnknown) const
```

AST · строки 27–54

```
29 Объявляет — const EMotionDesignAssetType AssetTypeFromClass = FAvaSoftAssetPath::GetAssetTypeFromClass(AssetClassPath, bInLoadIfUnknown);
30 Если (AssetTypeFromClass != EMotionDesignAssetType::Unknown)
32   Возвращает AssetTypeFromClass
35 Если (bInLoadIfUnknown)
40   Объявляет — UObject* LoadedSourceAsset;
42   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAvaSoftAssetPtr::LoadSourceAsset)
43   Объявляет — const FSoftObjectPtr SourceAsset(AssetPtr.ToSoftObjectPath());
44   Записывает в LoadedSourceAsset значение SourceAsset.LoadSynchronous()
47   Если (Cast<UWorld>(LoadedSourceAsset))
49     Возвращает EMotionDesignAssetType::World
53 Возвращает EMotionDesignAssetType::Unknown
```

<a id="sym-828959"></a>

## AAvaSplineActor::AAvaSplineActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/AvaSplineActor.cpp, строка 6 · function

```
AAvaSplineActor::AAvaSplineActor()
```

AST · строки 6–16

```
8 Записывает в PrimaryActorTick.bCanEverTick значение false
10 Записывает в SplineComponent значение CreateDefaultSubobject<USplineComponent>(TEXT("SplineComponent"))
11 Вызывает SetRootComponent(SplineComponent)
14 Вызывает SplineComponent->SetLocationAtSplinePoint(0, FVector(0, -100, 0), ESplineCoordinateSpace::Local, false)
15 Вызывает SplineComponent->SetLocationAtSplinePoint(1, FVector(0, 100, 0), ESplineCoordinateSpace::Local, true)
```

<a id="sym-828960"></a>

## AAvaTickerActor::AAvaTickerActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerActor.cpp, строка 6 · function

```
AAvaTickerActor::AAvaTickerActor()
```

AST · строки 6–9

```
8 Записывает в TickerComponent значение CreateDefaultSubobject<UAvaTickerComponent>(TEXT("TickerComponent"))
```

<a id="sym-828961"></a>

## AAvaTickerActor::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerActor.cpp, строка 12 · function

```
FString AAvaTickerActor::GetDefaultActorLabel() const
```

Возвращает результат TEXT с аргументами "Motion Design Ticker Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TEXT("Motion Design Ticker Actor")
```

<a id="sym-828962"></a>

## UE::Avalanche::Private::GetSignVector

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 10 · function

```
FVector UE::Avalanche::Private::GetSignVector(const FVector & InVector)
```

AST · строки 10–14

```
13 Возвращает FVector(FMath::Sign(InVector.X), FMath::Sign(InVector.Y), FMath::Sign(InVector.Z))
```

<a id="sym-828963"></a>

## FAvaTickerElement::FAvaTickerElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 17 · function

```
FAvaTickerElement::FAvaTickerElement(AActor * InActor)
```

AST · строки 17–20

```
18 Инициализирует — : Actor(InActor)
19 Пустое тело функции.
```

<a id="sym-828964"></a>

## FAvaTickerElement::operator ==

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 22 · function

```
bool FAvaTickerElement::operator ==(const FAvaTickerElement & InOther) const
```

Результат определяет оператор == для левого операнда Actor и правого операнда InOther.Actor.

AST · строки 22–25

```
24 Возвращает Actor == InOther.Actor
```

<a id="sym-828965"></a>

## FAvaTickerElement::IsValid

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 27 · function

```
bool FAvaTickerElement::IsValid() const
```

AST · строки 27–30

```
29 Возвращает !!Actor
```

<a id="sym-828966"></a>

## FAvaTickerElement::SetVisibility

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 32 · function

```
void FAvaTickerElement::SetVisibility(bool bInVisible)
```

AST · строки 32–41

```
34 Если (Actor)
36   Вызывает Actor->SetActorHiddenInGame(!bInVisible)
37   Ветка препроцессора — #if WITH_EDITOR
38     Вызывает Actor->SetIsTemporarilyHiddenInEditor(!bInVisible)
```

<a id="sym-828967"></a>

## FAvaTickerElement::GetElementLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 43 · function

```
FVector FAvaTickerElement::GetElementLocation() const
```

AST · строки 43–50

```
45 Если (Actor)
47   Возвращает Actor->GetActorLocation()
49 Возвращает FVector::ZeroVector
```

<a id="sym-828968"></a>

## FAvaTickerElement::SetLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 52 · function

```
void FAvaTickerElement::SetLocation(const FVector & InLocation)
```

AST · строки 52–58

```
54 Если (Actor)
56   Вызывает Actor->SetActorLocation(InLocation, /*bSweep*/false, /*OutSweepHitResult*/nullptr, ETeleportType::ResetPhysics)
```

<a id="sym-828969"></a>

## FAvaTickerElement::Displace

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 60 · function

```
void FAvaTickerElement::Displace(const FVector & InDisplacement)
```

AST · строки 60–66

```
62 Если (Actor)
64   Вызывает Actor->AddActorWorldOffset(InDisplacement)
```

<a id="sym-828970"></a>

## FAvaTickerElement::Destroy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 68 · function

```
void FAvaTickerElement::Destroy()
```

AST · строки 68–74

```
70 Если (Actor)
72   Вызывает Actor->Destroy()
```

<a id="sym-828971"></a>

## FAvaTickerElement::GetBounds

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 76 · function

```
void FAvaTickerElement::GetBounds(FVector & OutOrigin,FVector & OutExtents) const
```

AST · строки 76–89

```
78 Если (Actor)
80   Объявляет — constexpr bool bOnlyCollidingComponents = false;
81   Объявляет — constexpr bool bIncludeFromChildActors = true;
82   Вызывает Actor->GetActorBounds(bOnlyCollidingComponents, OutOrigin, OutExtents, bIncludeFromChildActors)
84 Иначе
86   Записывает в OutOrigin значение FVector::ZeroVector
87   Записывает в OutExtents значение FVector::ZeroVector
```

<a id="sym-828972"></a>

## UAvaTickerComponent::UAvaTickerComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 91 · function

```
UAvaTickerComponent::UAvaTickerComponent()
```

AST · строки 91–97

```
93 Записывает в PrimaryComponentTick.bCanEverTick значение true
94 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
95 Записывает в bTickInEditor значение true
96 Записывает в bHiddenInGame значение true
```

<a id="sym-828973"></a>

## UAvaTickerComponent::CanQueueElements

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 99 · function

```
bool UAvaTickerComponent::CanQueueElements() const
```

AST · строки 99–112

```
101 Если (IsQueueFull())
103   Возвращает QueueLimitType != EAvaTickerQueueLimitType::DisableQueueing
106 Если (GetWorldVelocity().IsNearlyZero())
108   Возвращает false
111 Возвращает true
```

<a id="sym-828974"></a>

## UAvaTickerComponent::QueueActor

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 114 · function

```
bool UAvaTickerComponent::QueueActor(AActor * InActor,bool bInDestroyOnFailure)
```

AST · строки 114–117

```
116 Возвращает InActor && QueueElement(FAvaTickerElement(InActor), bInDestroyOnFailure)
```

<a id="sym-828975"></a>

## UAvaTickerComponent::SetStartLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 119 · function

```
void UAvaTickerComponent::SetStartLocation(const FVector & InStartLocation)
```

Выполняет присваивание StartLocation из InStartLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в StartLocation значение InStartLocation
```

<a id="sym-828976"></a>

## UAvaTickerComponent::SetDestroyDistance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 124 · function

```
void UAvaTickerComponent::SetDestroyDistance(double InDestroyDistance)
```

Выполняет присваивание DestroyDistance из InDestroyDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в DestroyDistance значение InDestroyDistance
```

<a id="sym-828977"></a>

## UAvaTickerComponent::SetVelocity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 129 · function

```
void UAvaTickerComponent::SetVelocity(const FVector & InVelocity)
```

Выполняет присваивание Velocity из InVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в Velocity значение InVelocity
```

<a id="sym-828978"></a>

## UAvaTickerComponent::SetPadding

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 134 · function

```
void UAvaTickerComponent::SetPadding(double InPadding)
```

Выполняет присваивание Padding из InPadding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в Padding значение InPadding
```

<a id="sym-828979"></a>

## UAvaTickerComponent::SetLimitQueue

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 139 · function

```
void UAvaTickerComponent::SetLimitQueue(bool bInLimitQueue)
```

Выполняет присваивание bLimitQueue из bInLimitQueue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в bLimitQueue значение bInLimitQueue
```

<a id="sym-828980"></a>

## UAvaTickerComponent::SetQueueLimitCount

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 144 · function

```
void UAvaTickerComponent::SetQueueLimitCount(int32 InQueueLimitCount)
```

Выполняет присваивание QueueLimitCount из InQueueLimitCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в QueueLimitCount значение InQueueLimitCount
```

<a id="sym-828981"></a>

## UAvaTickerComponent::SetQueueLimitType

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 149 · function

```
void UAvaTickerComponent::SetQueueLimitType(EAvaTickerQueueLimitType InQueueLimitType)
```

Выполняет присваивание QueueLimitType из InQueueLimitType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в QueueLimitType значение InQueueLimitType
```

<a id="sym-828982"></a>

## UAvaTickerComponent::CreateSceneProxy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 154 · function

```
FPrimitiveSceneProxy * UAvaTickerComponent::CreateSceneProxy()
```

AST · строки 154–157

```
156 Возвращает new UE::Avalanche::FTickerSceneProxy(this)
```

<a id="sym-828983"></a>

## UAvaTickerComponent::CalcBounds

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 159 · function

```
FBoxSphereBounds UAvaTickerComponent::CalcBounds(const FTransform & InLocalToWorld) const
```

AST · строки 159–163

```
161 Объявляет — const FVector HalfDestroyDisplacement = 0.5 * Velocity.GetSafeNormal() * DestroyDistance;
162 Возвращает FBoxSphereBounds(FBox::BuildAABB(StartLocation + HalfDestroyDisplacement, HalfDestroyDisplacement)).TransformBy(InLocalToWorld)
```

<a id="sym-828984"></a>

## UAvaTickerComponent::TickComponent

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 165 · function

```
void UAvaTickerComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InThisTickFunction)
```

AST · строки 165–170

```
167 Вызывает Super::TickComponent(InDeltaTime, InTickType, InThisTickFunction)
168 Вызывает TryDequeueElement()
169 Вызывает UpdateActiveElements(InDeltaTime)
```

<a id="sym-828985"></a>

## UAvaTickerComponent::IsQueueFull

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 172 · function

```
bool UAvaTickerComponent::IsQueueFull() const
```

AST · строки 172–175

```
174 Возвращает bLimitQueue && QueuedElements.Num() >= QueueLimitCount
```

<a id="sym-828986"></a>

## UAvaTickerComponent::QueueElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 177 · function

```
bool UAvaTickerComponent::QueueElement(FAvaTickerElement && InElement,bool bInDestroyOnFailure)
```

AST · строки 177–217

```
180 Если (GetWorldVelocity().IsNearlyZero())
182   Если (bInDestroyOnFailure)
184     Вызывает InElement.Destroy()
186   Возвращает false
189 Если (IsQueueFull())
191   Выбор ветви — switch (QueueLimitType)
193     Ветка EAvaTickerQueueLimitType::DisableQueueing
194       Если (bInDestroyOnFailure)
196         Вызывает InElement.Destroy()
199       Возвращает false
201     Ветка EAvaTickerQueueLimitType::DiscardOldest
202       Если (QueuedElements.Num() > 0)
204         Вызывает QueuedElements[0].Destroy()
205         Вызывает QueuedElements.RemoveAt(0)
207       Выходит из ближайшего цикла или switch — break;
209     Ветка default
210       Выходит из ближайшего цикла или switch — break;
214 Вызывает InElement.SetVisibility(/*bVisible*/false)
215 Вызывает QueuedElements.AddUnique(MoveTemp(InElement))
216 Возвращает true
```

<a id="sym-828987"></a>

## UAvaTickerComponent::GetWorldStartLocation

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 219 · function

```
FVector UAvaTickerComponent::GetWorldStartLocation() const
```

AST · строки 219–222

```
221 Возвращает GetComponentTransform().TransformPosition(StartLocation)
```

<a id="sym-828988"></a>

## UAvaTickerComponent::GetWorldDestroyDisplacement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 224 · function

```
FVector UAvaTickerComponent::GetWorldDestroyDisplacement() const
```

AST · строки 224–227

```
226 Возвращает GetComponentTransform().TransformVector(Velocity.GetSafeNormal() * DestroyDistance)
```

<a id="sym-828989"></a>

## UAvaTickerComponent::GetWorldVelocity

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 229 · function

```
FVector UAvaTickerComponent::GetWorldVelocity() const
```

AST · строки 229–233

```
232 Возвращает GetComponentTransform().TransformVectorNoScale(Velocity)
```

<a id="sym-828990"></a>

## UAvaTickerComponent::TryDequeueElement

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 235 · function

```
void UAvaTickerComponent::TryDequeueElement()
```

AST · строки 235–289

```
237 Объявляет — using namespace UE::Avalanche;
239 Если (QueuedElements.IsEmpty())
241   Завершает вызов без значения
244 Объявляет — const FVector NormalizedVelocity = GetWorldVelocity().GetSafeNormal();
245 Если (NormalizedVelocity.IsNearlyZero())
247   Завершает вызов без значения
250 Объявляет — const FAvaTickerElement& Element = QueuedElements[0];
252 Объявляет — FVector ElementOrigin;
253 Объявляет — FVector ElementExtents;
254 Вызывает Element.GetBounds(ElementOrigin, ElementExtents)
256 Объявляет — const FVector WorldStartLocation = GetWorldStartLocation();
259 Объявляет — const FVector SignedExtents = ElementExtents * Private::GetSignVector(NormalizedVelocity);
260 Объявляет — const FVector StartExtentsToOrigin = -1.0 * NormalizedVelocity * SignedExtents.ProjectOnTo(NormalizedVelocity).Length();
261 Объявляет — const FVector OriginToLocation = Element.GetElementLocation() - ElementOrigin;
264 Если (!ActiveElements.IsEmpty())
266   Объявляет — FVector TargetOrigin;
267   Объявляет — FVector TargetExtents;
268   Вызывает ActiveElements.Last().GetBounds(TargetOrigin, TargetExtents)
271   Если (FBox::BuildAABB(WorldStartLocation + StartExtentsToOrigin, ElementExtents).Overlap(FBox::BuildAABB(TargetOrigin, TargetExtents)).IsValid)
273     Завершает вызов без значения
277 Объявляет — FVector ElementStartLocation = WorldStartLocation + StartExtentsToOrigin + OriginToLocation;
280 Обновляет ElementStartLocation операцией += с -1.0 * NormalizedVelocity * Padding
282 Объявляет — FAvaTickerElement DequeuedElement = MoveTemp(QueuedElements[0]);
283 Вызывает QueuedElements.RemoveAt(0)
285 Вызывает DequeuedElement.SetLocation(ElementStartLocation)
286 Вызывает DequeuedElement.SetVisibility(/*bVisible*/true)
288 Вызывает ActiveElements.Add(MoveTemp(DequeuedElement))
```

<a id="sym-828991"></a>

## UAvaTickerComponent::UpdateActiveElements

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerComponent.cpp, строка 291 · function

```
void UAvaTickerComponent::UpdateActiveElements(float InDeltaTime)
```

AST · строки 291–350

```
293 Объявляет — using namespace UE::Avalanche;
295 Если (ActiveElements.IsEmpty())
297   Завершает вызов без значения
300 Объявляет — const FVector WorldVelocity = GetWorldVelocity();
301 Объявляет — const FVector Displacement = WorldVelocity * InDeltaTime;
303 Перебор — for (FAvaTickerElement& ActiveElement : ActiveElements)
305   Вызывает ActiveElement.Displace(Displacement)
308 Объявляет — const FVector WorldStartLocation = GetWorldStartLocation();
309 Объявляет — const FVector NormalizedVelocity = WorldVelocity.GetSafeNormal();
310 Объявляет — const double DistanceSquared = GetWorldDestroyDisplacement().SquaredLength();
312 Объявляет — int32 IndexRangeToRemove = INDEX_NONE;
315 Перебор — for (TEnumerateRef<FAvaTickerElement> ActiveElement : EnumerateRange(ActiveElements))
317   Если (!ActiveElement->IsValid())
319     Записывает в IndexRangeToRemove значение ActiveElement.GetIndex()
320     Переходит к следующей итерации — continue;
323   Объявляет — FVector ElementOrigin;
324   Объявляет — FVector ElementExtents;
325   Вызывает ActiveElement->GetBounds(ElementOrigin, ElementExtents)
328   Объявляет — const FVector SignedExtents = ElementExtents * Private::GetSignVector(NormalizedVelocity);
329   Объявляет — const FVector EndExtents = ElementOrigin + (-1.0 * NormalizedVelocity * SignedExtents.ProjectOnTo(NormalizedVelocity).Length());
333   Если (FVector::DistSquared(WorldStartLocation, EndExtents) >= DistanceSquared && FVector::DotProduct(EndExtents - WorldStartLocation, NormalizedVelocity) >= 0)
336     Записывает в IndexRangeToRemove значение ActiveElement.GetIndex()
338   Иначе
341     Выходит из ближайшего цикла или switch — break;
345 Цикл с условием — while (IndexRangeToRemove-- >= 0)
347   Вызывает ActiveElements[0].Destroy()
348   Вызывает ActiveElements.RemoveAt(0)
```

<a id="sym-828992"></a>

## UE::Avalanche::FTickerSceneProxy::FTickerSceneProxy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 14 · function

```
UE::Avalanche::FTickerSceneProxy::FTickerSceneProxy(UAvaTickerComponent * InComponent)
```

AST · строки 14–33

```
15 Инициализирует — : FPrimitiveSceneProxy(InComponent) , ArrowVertexFactory(GetScene().GetFeatureLevel(), "FAvaTickerSceneProxyArrow") , EndPlaneVertexFactory(GetScene().GetFeatureLevel(), "FAvaTickerSceneProxyEndPlane") , StartLocation(InComponent->GetStartLocation()) , Velocity(InComponent->GetVelocity()) , DestroyDistance(InComponent->GetDestroyDistance()) , DrawColor(GEngine ? GEngine->C_AddWire : FColor(127, 127, 255, 255))
23 Записывает в bWillEverBeLit значение false
25 Записывает в LocalArrowMatrix значение FRotationMatrix::MakeFromX(Velocity)
26 Вызывает LocalArrowMatrix.SetOrigin(StartLocation)
28 Записывает в LocalEndPlaneMatrix значение FRotationMatrix::MakeFromX(-Velocity)
29 Вызывает LocalEndPlaneMatrix.SetOrigin(StartLocation + Velocity.GetSafeNormal() * DestroyDistance)
31 Вызывает BuildArrowMesh()
32 Вызывает BuildEndPlaneMesh()
```

<a id="sym-828993"></a>

## UE::Avalanche::FTickerSceneProxy::~FTickerSceneProxy

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 35 · function

```
UE::Avalanche::FTickerSceneProxy::~FTickerSceneProxy()
```

AST · строки 35–48

```
37 Вызывает ArrowVertexBuffers.PositionVertexBuffer.ReleaseResource()
38 Вызывает ArrowVertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
39 Вызывает ArrowVertexBuffers.ColorVertexBuffer.ReleaseResource()
40 Вызывает ArrowIndexBuffer.ReleaseResource()
41 Вызывает ArrowVertexFactory.ReleaseResource()
43 Вызывает EndPlaneVertexBuffers.PositionVertexBuffer.ReleaseResource()
44 Вызывает EndPlaneVertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
45 Вызывает EndPlaneVertexBuffers.ColorVertexBuffer.ReleaseResource()
46 Вызывает EndPlaneIndexBuffer.ReleaseResource()
47 Вызывает EndPlaneVertexFactory.ReleaseResource()
```

<a id="sym-828994"></a>

## UE::Avalanche::FTickerSceneProxy::GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 50 · function

```
SIZE_T UE::Avalanche::FTickerSceneProxy::GetTypeHash() const
```

AST · строки 50–54

```
52 Объявляет — static SIZE_T UniquePointer;
53 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-828995"></a>

## UE::Avalanche::FTickerSceneProxy::GetDynamicMeshElements

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 56 · function

```
void UE::Avalanche::FTickerSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & InViews,const FSceneViewFamily & InViewFamily,uint32 InVisibilityMap,FMeshElementCollector & InCollector) const
```

AST · строки 56–77

```
58 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AvaTickerSceneProxy_DrawDynamicElements)
60 Объявляет — const FMatrix ArrowWorldMatrix = LocalArrowMatrix * GetLocalToWorld();
61 Объявляет — const FMatrix EndPlaneWorldMatrix = LocalEndPlaneMatrix * GetLocalToWorld();
63 Объявляет — FColoredMaterialRenderProxy* MaterialRenderProxy = new FColoredMaterialRenderProxy(GEngine->ArrowMaterial->GetRenderProxy() , DrawColor , "GizmoColor");
67 Вызывает InCollector.RegisterOneFrameMaterialProxy(MaterialRenderProxy)
69 Цикл — for (int32 ViewIndex = 0; ViewIndex < InViews.Num(); ViewIndex++)
71   Если (InVisibilityMap & (1 << ViewIndex))
73     Вызывает DrawArrowElement(InCollector, ViewIndex, ArrowWorldMatrix, MaterialRenderProxy)
74     Вызывает DrawEndPlaneElement(InCollector, ViewIndex, EndPlaneWorldMatrix, MaterialRenderProxy)
```

<a id="sym-828996"></a>

## UE::Avalanche::FTickerSceneProxy::GetViewRelevance

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 79 · function

```
FPrimitiveViewRelevance UE::Avalanche::FTickerSceneProxy::GetViewRelevance(const FSceneView * InView) const
```

AST · строки 79–88

```
81 Объявляет — FPrimitiveViewRelevance Result;
82 Записывает в Result.bDrawRelevance значение IsShown(InView) && InView->Family->EngineShowFlags.BillboardSprites
83 Записывает в Result.bDynamicRelevance значение true
84 Записывает в Result.bShadowRelevance значение IsShadowCast(InView)
85 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(InView)
86 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
87 Возвращает Result
```

<a id="sym-828997"></a>

## UE::Avalanche::FTickerSceneProxy::GetMemoryFootprint

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 90 · function

```
uint32 UE::Avalanche::FTickerSceneProxy::GetMemoryFootprint() const
```

AST · строки 90–93

```
92 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-828998"></a>

## UE::Avalanche::FTickerSceneProxy::GetAllocatedSize

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 95 · function

```
uint32 UE::Avalanche::FTickerSceneProxy::GetAllocatedSize() const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-828999"></a>

## UE::Avalanche::FTickerSceneProxy::BuildArrowMesh

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 100 · function

```
void UE::Avalanche::FTickerSceneProxy::BuildArrowMesh()
```

AST · строки 100–133

```
102 Объявляет — TArray<FDynamicMeshVertex> Vertices;
104 Объявляет — constexpr float HeadAngle = FMath::DegreesToRadians(10.f);
105 Объявляет — constexpr float HeadLength = 16.f;
106 Объявляет — constexpr float ShaftRadius = 1.f;
107 Объявляет — constexpr float TotalLength = 50.f;
108 Объявляет — constexpr float ShaftLength = TotalLength - HeadLength * 0.5;
110 Объявляет — const FVector ShaftCenter = FVector(-0.5 * ShaftLength - HeadLength, 0.0, 0.0);
112 Вызывает BuildConeVerts(HeadAngle, HeadAngle , -HeadLength , /*XOffset*/0.0 , /*Sides*/32 , Vertices , ArrowIndexBuffer.Indices)
119 Вызывает BuildCylinderVerts(ShaftCenter , /*X*/FVector(0, 0, 1) , /*Y*/FVector(0, 1, 0) , /*Z*/FVector(1, 0, 0) , ShaftRadius , 0.5f * ShaftLength , /*Sides*/16 , Vertices , ArrowIndexBuffer.Indices)
129 Вызывает ArrowVertexBuffers.InitFromDynamicVertex(&ArrowVertexFactory, Vertices)
132 Вызывает BeginInitResource(&ArrowIndexBuffer)
```

<a id="sym-829000"></a>

## UE::Avalanche::FTickerSceneProxy::BuildEndPlaneMesh

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Private/Framework/Ticker/AvaTickerSceneProxy.cpp, строка 135 · function

```
void UE::Avalanche::FTickerSceneProxy::BuildEndPlaneMesh()
```

AST · строки 135–162

```
137 Объявляет — constexpr float HalfWidth = 25.f;
138 Объявляет — constexpr float HalfHeight = 25.f;
140 Объявляет — const FVector XOffset = FVector::RightVector * HalfWidth;
141 Объявляет — const FVector YOffset = FVector::UpVector * HalfHeight;
144 Объявляет — TArray<FDynamicMeshVertex> Vertices;
145 Вызывает Vertices.SetNum(4)
147 Записывает в Vertices[0].Position значение static_cast<FVector3f>(-XOffset - YOffset)
148 Записывает в Vertices[1].Position значение static_cast<FVector3f>(XOffset - YOffset)
149 Записывает в Vertices[2].Position значение static_cast<FVector3f>(XOffset + YOffset)
150 Записывает в Vertices[3].Position значение static_cast<FVector3f>(-XOffset + YOffset)
152 Вызывает EndPlaneIndexBuffer.Indices.Reserve(12)
153 Вызывает EndPlaneIndexBuffer.Indices.Append({0, 1, 2})
154 Вызывает EndPlaneIndexBuffer.Indices.Append({0, 2, 3})
155 Вызывает EndPlaneIndexBuffer.Indices.Append({0, 2, 1})
156 Вызывает EndPlaneIndexBuffer.Indices.Append({0, 3, 2})
158 Вызывает EndPlaneVertexBuffers.InitFromDynamicVertex(&EndPlaneVertexFactory, Vertices)
161 Вызывает BeginInitResource(&EndPlaneIndexBuffer)
```

