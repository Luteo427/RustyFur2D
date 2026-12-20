# Записи 1126001–1127000

[По модулям](README.md) · [Предыдущий том](symbols-1126.md) · [Следующий том](symbols-1128.md)

<a id="sym-1126001"></a>

## FTransaction::IsObjectTransacting

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 558 · function

```
bool FTransaction::IsObjectTransacting(const UObject * Object) const
```

AST · строки 558–566

```
563 Вызывает ensure(GIsTransacting)
564 Вызывает ensure(ChangedObjects.Num() != 0)
565 Возвращает ChangedObjects.Contains(Object)
```

<a id="sym-1126002"></a>

## FTransaction::DumpObjectMap

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 571 · function

```
void FTransaction::DumpObjectMap(FOutputDevice & Ar) const
```

AST · строки 571–581

```
573 Вызывает Ar.Logf( TEXT("===== DumpObjectMap %s ==== "), *Title.ToString() )
574 Цикл — for ( auto It = ObjectRecordsMap.CreateConstIterator(); It; ++It )
576   Объявляет — const UObject* CurrentObject = It.Key().Get();
577   Объявляет — const int32 SaveCount = It.Value().SaveCount;
578   Вызывает Ar.Logf( TEXT("%i\t: %s"), SaveCount, *CurrentObject->GetPathName() )
580 Вызывает Ar.Logf( TEXT("=== EndDumpObjectMap %s === "), *Title.ToString() )
```

<a id="sym-1126003"></a>

## operator <<

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 583 · function

```
FArchive & operator <<(FArchive & Ar,FTransaction::FObjectRecord & R)
```

Границы Ctags · строки 583–592

```
585 Объявляет — FMemMark Mark(FMemStack::Get());
586 Операция — Ar << R.Object
587 Операция — Ar << R.SerializedObject.SerializedData
588 Операция — Ar << R.SerializedObject.ReferencedObjects
589 Операция — Ar << R.SerializedObject.ReferencedNames
590 Вызывает Mark.Pop()
591 Возвращает Ar
```

<a id="sym-1126004"></a>

## FTransaction::FObjectRecord::AddReferencedObjects

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 594 · function

```
void FTransaction::FObjectRecord::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 594–617

```
596 Вызывает Object.AddReferencedObjects(Collector)
598 Объявляет — auto AddSerializedObjectReferences = [&Collector](FSerializedObject& InSerializedObject) { for (UE::Transaction::FPersistentObjectRef& ReferencedObject : InSerializedObject.ReferencedObjects) { ReferencedObject.AddReferencedObjects(Collector); } if (InSerializedObject.ObjectAnnotation.IsValid()) { InSerializedObject.ObjectAnnotation->AddReferencedObjects(Collector); } };
610 Вызывает AddSerializedObjectReferences(SerializedObject)
611 Вызывает AddSerializedObjectReferences(SerializedObjectFlip)
613 Если (CustomChange.IsValid())
615   Вызывает CustomChange->AddReferencedObjects(Collector)
```

<a id="sym-1126005"></a>

## FTransaction::FObjectRecord::AddReferencedObjects::__anon358acbc20202

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 599 · function

```
FTransaction::FObjectRecord::AddReferencedObjects::__anon358acbc20202(FSerializedObject& InSerializedObject)
```

Лямбда AST · строки 599–609

```
598 Захват лямбды — [&Collector]
600 Перебор — for (UE::Transaction::FPersistentObjectRef& ReferencedObject : InSerializedObject.ReferencedObjects)
602   Вызывает ReferencedObject.AddReferencedObjects(Collector)
605 Если (InSerializedObject.ObjectAnnotation.IsValid())
607   Вызывает InSerializedObject.ObjectAnnotation->AddReferencedObjects(Collector)
```

<a id="sym-1126006"></a>

## FTransaction::FObjectRecord::ContainsPieObject

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 619 · function

```
bool FTransaction::FObjectRecord::ContainsPieObject() const
```

Границы Ctags · строки 619–651

```
622 Объявляет — const UObject* Obj = Object.Get();
623 Если (Obj && Obj->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
625   Возвращает true
629 Объявляет — auto SerializedObjectContainPieObjects = [](const FSerializedObject& InSerializedObject) -> bool { for (const UE::Transaction::FPersistentObjectRef& ReferencedObject : InSerializedObject.ReferencedObjects) { const UObject* Obj = ReferencedObject.Get(); if (Obj && Obj->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor)) { return true; } } return false; };
642 Если (SerializedObjectContainPieObjects(SerializedObject))
644   Возвращает true
646 Если (SerializedObjectContainPieObjects(SerializedObjectFlip))
648   Возвращает true
650 Возвращает false
```

<a id="sym-1126007"></a>

## FTransaction::FObjectRecord::ContainsPieObject::__anon358acbc20302

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 630 · function

```
bool FTransaction::FObjectRecord::ContainsPieObject::__anon358acbc20302(const FSerializedObject& InSerializedObject)
```

Лямбда AST · строки 630–640

```
629 Захват лямбды — []
631 Перебор — for (const UE::Transaction::FPersistentObjectRef& ReferencedObject : InSerializedObject.ReferencedObjects)
633   Объявляет — const UObject* Obj = ReferencedObject.Get();
634   Если (Obj && Obj->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
636     Возвращает true
639 Возвращает false
```

<a id="sym-1126008"></a>

## FTransaction::FObjectRecord::HasChanges

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 653 · function

```
bool FTransaction::FObjectRecord::HasChanges() const
```

Границы Ctags · строки 653–657

```
656 Возвращает bHasSerializedObjectChanges || CustomChange || SerializedObject.ObjectAnnotation || SerializedObjectFlip.ObjectAnnotation
```

<a id="sym-1126009"></a>

## FTransaction::FObjectRecord::HasExpired

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 659 · function

```
bool FTransaction::FObjectRecord::HasExpired() const
```

Границы Ctags · строки 659–666

```
661 Если (CustomChange && CustomChange->HasExpired(Object.Get()) == true)
663   Возвращает true
665 Возвращает false
```

<a id="sym-1126010"></a>

## FTransaction::AddReferencedObjects

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 668 · function

```
void FTransaction::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 668–679

```
670 Перебор — for( FObjectRecord& ObjectRecord : Records )
672   Вызывает ObjectRecord.AddReferencedObjects( Collector )
675 Перебор — for (TTuple<UE::Transaction::FPersistentObjectRef, FObjectRecords>& ObjectRecordsPair : ObjectRecordsMap)
677   Вызывает ObjectRecordsPair.Key.AddReferencedObjects(Collector)
```

<a id="sym-1126011"></a>

## FTransaction::SavePackage

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 681 · function

```
void FTransaction::SavePackage(UPackage * Package)
```

AST · строки 681–699

```
683 Вызывает check(Package)
685 Объявляет — const bool bIsTransactional = Package->HasAnyFlags(RF_Transactional);
686 Объявляет — const bool bIsTransient = Package->HasAnyFlags(RF_Transient);
687 Объявляет — const bool bIsScriptPackage = Package->HasAnyPackageFlags(PKG_ContainsScript);
689 Если (bIsTransactional && !bIsTransient && !bIsScriptPackage)
691   Объявляет — UE::Transaction::FPersistentObjectRef PackageRef(Package);
692   Если (!PackageRecordMap.Contains(PackageRef))
694     Объявляет — FPackageRecord& PackageRecord = PackageRecordMap.Add(PackageRef);
695     Записывает в PackageRecord.DirtyFenceCount значение FTransactionPackageDirtyFenceCounter::Get().GetFenceCount(Package)
696     Записывает в PackageRecord.bWasDirty значение Package->IsDirty()
```

<a id="sym-1126012"></a>

## FTransaction::SaveObject

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 701 · function

```
void FTransaction::SaveObject(UObject * Object)
```

AST · строки 701–720

```
703 Вызывает check(Object)
704 Вызывает Object->CheckDefaultSubobjects()
706 Вызывает SavePackage(Object->GetPackage())
708 Объявляет — FObjectRecords* ObjectRecords = &ObjectRecordsMap.FindOrAdd(UE::Transaction::FPersistentObjectRef(Object));
709 Если (ObjectRecords->Records.Num() == 0)
712   Объявляет — FObjectRecord* Record = new FObjectRecord(this, Object, nullptr, nullptr, 0, 0, 0, 0, 0, nullptr, nullptr, nullptr);
715   Записывает в ObjectRecords значение &ObjectRecordsMap.FindChecked(UE::Transaction::FPersistentObjectRef(Object))
716   Вызывает ObjectRecords->Records.Add(Record)
717   Вызывает Records.Add(Record)
719 Операция — ++ObjectRecords->SaveCount
```

<a id="sym-1126013"></a>

## FTransaction::SaveArray

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 722 · function

```
void FTransaction::SaveArray(UObject * Object,FScriptArray * Array,int32 Index,int32 Count,int32 Oper,int32 ElementSize,uint32 ElementAlignment,STRUCT_DC DefaultConstructor,STRUCT_AR Serializer,STRUCT_DTOR Destructor)
```

AST · строки 722–743

```
724 Вызывает check(Object)
725 Вызывает check(Array)
726 Вызывает check(ElementSize)
727 Вызывает check(ElementAlignment)
728 Вызывает check(DefaultConstructor)
729 Вызывает check(Serializer)
730 Вызывает check(Object->IsValidLowLevel())
731 Вызывает check((SIZE_T)Array>=(SIZE_T)Object)
732 Вызывает check((SIZE_T)Array+sizeof(FScriptArray)<=(SIZE_T)Object+Object->GetClass()->PropertiesSize)
733 Вызывает check(Index>=0)
734 Вызывает check(Count>=0)
735 Вызывает check(Index+Count<=Array->Num())
738 Если ( Object->HasAnyFlags(RF_Transactional) && !Object->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
741   Вызывает Records.Add(new FObjectRecord( this, Object, nullptr, Array, Index, Count, Oper, ElementSize, ElementAlignment, DefaultConstructor, Serializer, Destructor ))
```

<a id="sym-1126014"></a>

## FTransaction::StoreUndo

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 745 · function

```
void FTransaction::StoreUndo(UObject * Object,TUniquePtr<FChange> UndoChange)
```

AST · строки 745–756

```
747 Вызывает check(Object)
748 Вызывает Object->CheckDefaultSubobjects()
750 Вызывает SavePackage(Object->GetPackage())
753 Объявляет — FObjectRecords& ObjectRecords = ObjectRecordsMap.FindOrAdd(UE::Transaction::FPersistentObjectRef(Object));
754 Объявляет — FObjectRecord* UndoRecord = ObjectRecords.Records.Add_GetRef(new FObjectRecord(this, Object, MoveTemp(UndoChange), nullptr, 0, 0, 0, 0, 0, nullptr, nullptr, nullptr));
755 Вызывает Records.Add(UndoRecord)
```

<a id="sym-1126015"></a>

## FTransaction::SetPrimaryObject

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 758 · function

```
void FTransaction::SetPrimaryObject(UObject * InObject)
```

AST · строки 758–764

```
760 Если (PrimaryObject == NULL)
762   Записывает в PrimaryObject значение InObject
```

<a id="sym-1126016"></a>

## FTransaction::SnapshotObject

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 766 · function

```
void FTransaction::SnapshotObject(UObject * InObject,TArrayView<const FProperty * > Properties)
```

AST · строки 766–783

```
768 Вызывает check(InObject)
770 Если (const FObjectRecords* ObjectRecords = ObjectRecordsMap.Find(UE::Transaction::FPersistentObjectRef(InObject)))
772   Объявляет — UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache ArchetypeCache;
774   Перебор — for (FObjectRecord* Record : ObjectRecords->Records)
776     Вызывает checkSlow(Record->Object.Get() == InObject)
777     Если (!Record->CustomChange)
779       Вызывает Record->Snapshot(this, ArchetypeCache, Properties)
```

<a id="sym-1126017"></a>

## FTransaction::ContainsObject

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 785 · function

```
bool FTransaction::ContainsObject(const UObject * Object) const
```

AST · строки 785–800

```
787 Объявляет — UE::Transaction::FPersistentObjectRef PersistentObjectRef(const_cast<UObject*>(Object));
788 Если (const FObjectRecords* ObjectRecords = ObjectRecordsMap.Find(PersistentObjectRef))
790   Перебор — for (FObjectRecord* Record : ObjectRecords->Records)
792     Если (Record->Object == PersistentObjectRef)
794       Возвращает true
799 Возвращает false
```

<a id="sym-1126018"></a>

## FTransaction::BeginOperation

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 802 · function

```
void FTransaction::BeginOperation()
```

AST · строки 802–806

```
804 Вызывает check(!OperationId.IsValid())
805 Записывает в OperationId значение FGuid::NewGuid()
```

<a id="sym-1126019"></a>

## FTransaction::EndOperation

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 808 · function

```
void FTransaction::EndOperation()
```

AST · строки 808–812

```
810 Вызывает check(OperationId.IsValid())
811 Вызывает OperationId.Invalidate()
```

<a id="sym-1126020"></a>

## FTransaction::Apply

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 814 · function

```
void FTransaction::Apply()
```

AST · строки 814–1021

```
816 Вызывает checkSlow(Inc==1||Inc==-1)
819 Объявляет — const int32 Start = Inc==1 ? 0 : Records.Num()-1;
820 Объявляет — const int32 End = Inc==1 ? Records.Num() : -1;
822 Объявляет — UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache ArchetypeCache;
826 Если (bFlip)
828   Перебор — for (TTuple<UE::Transaction::FPersistentObjectRef, FPackageRecord>& PackageRecordPair : PackageRecordMap)
830     Если (UPackage* Package = Cast<UPackage>(PackageRecordPair.Key.Get()))
832       Объявляет — const int32 CurrentDirtyFenceCount = FTransactionPackageDirtyFenceCounter::Get().GetFenceCount(Package);
833       Объявляет — const bool bCurrentDirtyFlag = Package->IsDirty();
837       Объявляет — const bool bNewDirtyFlag = PackageRecordPair.Value.bWasDirty || PackageRecordPair.Value.DirtyFenceCount != CurrentDirtyFenceCount;
838       Вызывает Package->SetDirtyFlag(bNewDirtyFlag)
841       Записывает в PackageRecordPair.Value.DirtyFenceCount значение CurrentDirtyFenceCount
842       Записывает в PackageRecordPair.Value.bWasDirty значение bCurrentDirtyFlag
848 Цикл — for( int32 i=Start; i!=End; i+=Inc )
850   Объявляет — FObjectRecord& Record = Records[i];
851   Записывает в Record.bRestored значение false
855   Если (!Record.bFinalized)
857     Объявляет — TSharedPtr<ITransactionObjectAnnotation> FinalizedObjectAnnotation;
858     Вызывает Record.Finalize(this, ArchetypeCache, FinalizedObjectAnnotation)
861   Объявляет — UObject* Object = Record.Object.Get();
862   Если (Object)
864     Если (!ChangedObjects.Contains(Object))
866       Вызывает Object->CheckDefaultSubobjects()
867       Вызывает Object->PreEditUndo()
871     Если (Record.SerializedObject.PendingKillChange == FObjectRecord::FSerializedObject::EPendingKillChange::AliveToDead)
873       Вызывает Object->ClearGarbage()
875     Иначе
875       Если (Record.SerializedObject.PendingKillChange == FObjectRecord::FSerializedObject::EPendingKillChange::DeadToAlive)
877         Вызывает Object->MarkAsGarbage()
880     Вызывает ChangedObjects.Add(Object, FChangedObjectValue(i, Record.SerializedObject.ObjectAnnotation))
884 Если (bFlip)
886   Цикл — for (int32 i = Start; i != End; i += Inc)
888     Вызывает Records[i].Save(this)
890   Цикл — for (int32 i = Start; i != End; i += Inc)
892     Вызывает Records[i].Load(this)
895 Иначе
897   Цикл — for (int32 i = Start; i != End; i += Inc)
899     Вызывает Records[i].Restore(this)
905 Вызывает ChangedObjects.KeyStableSort([](UObject& A, UObject& B) { return Cast<UActorComponent>(&A) != nullptr; })
910 Объявляет — auto ObjectWasInvalidatedDuringTransaction = [](const UObject* InObject) -> bool { // skip records which point to a SKEL_ or REINST_ class // (any class that we're keeping around only to GC old instances of the class). // a previous record may have caused a blueprint compilation // which may cause the consecutive changed object to turn invalid. if(InObject != nullptr && !IsValid(InObject) && InObject->GetOutermost() == GetTransientPackage()) { if(InObject->GetClass() && InObject->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists)) { return true; } } return false; };
927 Объявляет — TArray<ULevel*> LevelsToCommitModelSurface;
928 Вызывает HistoricDiffMap.Reset()
929 Перебор — for (const TTuple<UObject*, FChangedObjectValue>& ChangedObjectIt : ChangedObjects)
931   Объявляет — UObject* ChangedObject = ChangedObjectIt.Key;
932   Если (ObjectWasInvalidatedDuringTransaction(ChangedObject))
934     Переходит к следующей итерации — continue;
937   Объявляет — UModel* Model = Cast<UModel>(ChangedObject);
938   Если (Model && Model->Nodes.Num())
940     Вызывает FBSPOps::bspBuildBounds(Model)
943   Если (UModelComponent* ModelComponent = Cast<UModelComponent>(ChangedObject))
945     Объявляет — ULevel* Level = ModelComponent->GetTypedOuter<ULevel>();
946     Вызывает check(Level)
947     Вызывает LevelsToCommitModelSurface.AddUnique(Level)
950   Объявляет — TSharedPtr<ITransactionObjectAnnotation> ChangedObjectTransactionAnnotation = ChangedObjectIt.Value.Annotation;
951   Если (ChangedObjectTransactionAnnotation.IsValid())
953     Вызывает ChangedObject->PostEditUndo(ChangedObjectTransactionAnnotation)
955   Иначе
957     Вызывает ChangedObject->PostEditUndo()
960   Объявляет — const FObjectRecord& ChangedObjectRecord = Records[ChangedObjectIt.Value.RecordIndex];
961   Объявляет — const FTransactionObjectDeltaChange& DeltaChange = ChangedObjectRecord.DeltaChange;
962   Если (DeltaChange.HasChanged() || ChangedObjectTransactionAnnotation.IsValid() || ChangedObjectRecord.bHasSerializedObjectChanges)
964     Объявляет — const FObjectRecord::FSerializedObject& InitialSerializedObject = ChangedObjectRecord.SerializedObject;
968     Объявляет — FTransactionObjectDeltaChange PrimaryDeltaChange;
969     Если (DeltaChange.bHasPendingKillChange && IsValid(ChangedObject))
971       Объявляет — UE::Transaction::FDiffableObject FakeDiffableComponent;
972       Вызывает FakeDiffableComponent.SetObject(ChangedObject)
973       Записывает в static_cast<FTransactionObjectId&>(FakeDiffableComponent.ObjectInfo) значение InitialSerializedObject.ObjectId
974       Записывает в FakeDiffableComponent.ObjectInfo.bIsPendingKill значение true
976       Объявляет — const UE::Transaction::FDiffableObject CurrentDiffableObject = ChangedObjectRecord.GetDiffableObject();
978       Записывает в PrimaryDeltaChange значение UE::Transaction::DiffUtil::GenerateObjectDiff(FakeDiffableComponent, CurrentDiffableObject, UE::Transaction::DiffUtil::FGenerateObjectDiffOptions(), &ArchetypeCache)
980     Иначе
982       Записывает в PrimaryDeltaChange значение DeltaChange
985     Объявляет — TMap<UObject*, FTransactionObjectChange> AdditionalObjectChanges;
986     Если (ChangedObjectTransactionAnnotation)
988       Вызывает ChangedObjectTransactionAnnotation->ComputeAdditionalObjectChanges(InitialSerializedObject.ObjectAnnotation.Get(), AdditionalObjectChanges)
991     Вызывает PostTransactAndSaveHistoricDiff(ChangedObject, FTransactionObjectEvent(Id, OperationId, ETransactionObjectEventType::UndoRedo, ETransactionObjectChangeCreatedBy::TransactionRecord, FTransactionObjectChange{ InitialSerializedObject.ObjectId, InitialSerializedObject.ObjectFlags, MoveTemp(PrimaryDeltaChange) }, ChangedObjectTransactionAnnotation))
992     Перебор — for (const TTuple<UObject*, FTransactionObjectChange>& AdditionalObjectChangePair : AdditionalObjectChanges)
994       Вызывает PostTransactAndSaveHistoricDiff(AdditionalObjectChangePair.Key, FTransactionObjectEvent(Id, OperationId, ETransactionObjectEventType::UndoRedo, ETransactionObjectChangeCreatedBy::TransactionAnnotation, AdditionalObjectChangePair.Value, nullptr))
1000 Перебор — for (ULevel* Level : LevelsToCommitModelSurface)
1002   Вызывает Level->CommitModelSurfaces()
1006 Если (bFlip)
1008   Обновляет Inc операцией *= с -1
1010 Перебор — for (auto ChangedObjectIt : ChangedObjects)
1012   Объявляет — UObject* ChangedObject = ChangedObjectIt.Key;
1013   Если (ObjectWasInvalidatedDuringTransaction(ChangedObject))
1015     Переходит к следующей итерации — continue;
1017   Операция — (void)ChangedObject->CheckDefaultSubobjects()
1020 Вызывает ChangedObjects.Reset()
```

<a id="sym-1126021"></a>

## FTransaction::Apply::__anon358acbc20402

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 906 · function

```
FTransaction::Apply::__anon358acbc20402(UObject& A, UObject& B)
```

Лямбда AST · строки 906–908

```
905 Захват лямбды — []
907 Возвращает Cast<UActorComponent>(&A) != nullptr
```

<a id="sym-1126022"></a>

## FTransaction::Apply::__anon358acbc20502

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 911 · function

```
bool FTransaction::Apply::__anon358acbc20502(const UObject* InObject)
```

Лямбда AST · строки 911–925

```
910 Захват лямбды — []
916 Если (InObject != nullptr && !IsValid(InObject) && InObject->GetOutermost() == GetTransientPackage())
919   Если (InObject->GetClass() && InObject->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
921     Возвращает true
924 Возвращает false
```

<a id="sym-1126023"></a>

## FTransaction::Finalize

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1023 · function

```
void FTransaction::Finalize()
```

AST · строки 1023–1082

```
1025 Объявляет — UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache ArchetypeCache;
1027 Цикл — for (int32 i = 0; i < Records.Num(); ++i)
1029   Объявляет — FObjectRecord& ObjectRecord = Records[i];
1031   Объявляет — TSharedPtr<ITransactionObjectAnnotation> FinalizedObjectAnnotation;
1032   Объявляет — TSharedPtr<ITransactionObjectAnnotation> SnapshotObjectAnnotation = ObjectRecord.ObjectAnnotationSnapshot;
1033   Вызывает ObjectRecord.Finalize(this, ArchetypeCache, FinalizedObjectAnnotation)
1035   Объявляет — UObject* Object = ObjectRecord.Object.Get();
1036   Если (Object)
1038     Если (!ChangedObjects.Contains(Object))
1040       Вызывает ChangedObjects.Add(Object, FChangedObjectValue(i, FinalizedObjectAnnotation, SnapshotObjectAnnotation))
1047 Вызывает ChangedObjects.KeyStableSort([](UObject& A, UObject& B) { return Cast<UActorComponent>(&A) != nullptr; })
1052 Вызывает HistoricDiffMap.Reset()
1053 Перебор — for (const TTuple<UObject*, FChangedObjectValue>& ChangedObjectIt : ChangedObjects)
1055   Объявляет — const FObjectRecord& ChangedObjectRecord = Records[ChangedObjectIt.Value.RecordIndex];
1056   Объявляет — TSharedPtr<ITransactionObjectAnnotation> ChangedObjectTransactionAnnotation = ChangedObjectIt.Value.Annotation;
1057   Объявляет — const FTransactionObjectDeltaChange& DeltaChange = ChangedObjectRecord.DeltaChange;
1058   Если (DeltaChange.HasChanged() || ChangedObjectTransactionAnnotation.IsValid() || ChangedObjectRecord.bHasSerializedObjectChanges)
1060     Объявляет — UObject* ChangedObject = ChangedObjectIt.Key;
1062     Объявляет — const FObjectRecord::FSerializedObject& InitialSerializedObject = ChangedObjectRecord.SerializedObject;
1064     Объявляет — TMap<UObject*, FTransactionObjectChange> AdditionalObjectChanges;
1065     Если (ChangedObjectTransactionAnnotation)
1067       Вызывает ChangedObjectTransactionAnnotation->ComputeAdditionalObjectChanges(InitialSerializedObject.ObjectAnnotation.Get(), AdditionalObjectChanges)
1069     Если (ChangedObjectTransactionAnnotation && ChangedObjectIt.Value.AnnotationSnapshot)
1071       Вызывает ChangedObjectTransactionAnnotation->ComputeAdditionalObjectChanges(ChangedObjectIt.Value.AnnotationSnapshot.Get(), AdditionalObjectChanges)
1074     Вызывает PostTransactAndSaveHistoricDiff(ChangedObject, FTransactionObjectEvent(Id, OperationId, ETransactionObjectEventType::Finalized, ETransactionObjectChangeCreatedBy::TransactionRecord, FTransactionObjectChange{ InitialSerializedObject.ObjectId, InitialSerializedObject.ObjectFlags, DeltaChange }, ChangedObjectTransactionAnnotation))
1075     Перебор — for (const TTuple<UObject*, FTransactionObjectChange>& AdditionalObjectChangePair : AdditionalObjectChanges)
1077       Вызывает PostTransactAndSaveHistoricDiff(AdditionalObjectChangePair.Key, FTransactionObjectEvent(Id, OperationId, ETransactionObjectEventType::Finalized, ETransactionObjectChangeCreatedBy::TransactionAnnotation, AdditionalObjectChangePair.Value, nullptr))
1081 Вызывает ChangedObjects.Reset()
```

<a id="sym-1126024"></a>

## FTransaction::Finalize::__anon358acbc20602

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1048 · function

```
FTransaction::Finalize::__anon358acbc20602(UObject& A, UObject& B)
```

Лямбда AST · строки 1048–1050

```
1047 Захват лямбды — []
1049 Возвращает Cast<UActorComponent>(&A) != nullptr
```

<a id="sym-1126025"></a>

## FTransaction::DataSize

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1084 · function

```
SIZE_T FTransaction::DataSize() const
```

AST · строки 1084–1094

```
1086 Объявляет — SIZE_T Result=0;
1087 Цикл — for( int32 i=0; i<Records.Num(); i++ )
1089   Объявляет — const FObjectRecord& Record = Records[i];
1090   Объявляет — const SIZE_T CustomChangeSize = Record.CustomChange ? Record.CustomChange->GetSize() : 0;
1091   Обновляет Result операцией += с Record.SerializedObject.SerializedData.Num() + CustomChangeSize
1093 Возвращает Result
```

<a id="sym-1126026"></a>

## FTransaction::GetTransactionObjects

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1100 · function

```
void FTransaction::GetTransactionObjects(TArray<UObject * > & Objects) const
```

AST · строки 1100–1112

```
1102 Вызывает Objects.Empty()
1104 Цикл — for(int32 i=0; i<Records.Num(); i++)
1106   Объявляет — UObject* Obj = Records[i].Object.Get();
1107   Если (Obj)
1109     Вызывает Objects.AddUnique(Obj)
```

<a id="sym-1126027"></a>

## FTransaction::GenerateDiff

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1114 · function

```
FTransactionDiff FTransaction::GenerateDiff() const
```

AST · строки 1114–1156

```
1116 Объявляет — FTransactionDiff TransactionDiff{Id, Title.ToString()};
1119 Если (ChangedObjects.Num() == 0)
1122   Цикл — for (int32 i = 0; i < Records.Num(); ++i)
1124     Объявляет — const FObjectRecord& ObjectRecord = Records[i];
1125     Если (UObject* TransactedObject = ObjectRecord.Object.Get())
1127       Если (ObjectRecord.DeltaChange.HasChanged() || ObjectRecord.SerializedObject.ObjectAnnotation)
1130         Объявляет — FGuid OperationGuid = FGuid::NewGuid();
1132         Вызывает TransactionDiff.DiffMap.Emplace( FName(*TransactedObject->GetPathName()), MakeShared<FTransactionObjectEvent>(this->GetId(), OperationGuid, ETransactionObjectEventType::Finalized, ETransactionObjectChangeCreatedBy::TransactionRecord, FTransactionObjectChange{ ObjectRecord.SerializedObject.ObjectId, ObjectRecord.SerializedObject.ObjectFlags, ObjectRecord.DeltaChange }, ObjectRecord.SerializedObject.ObjectAnnotation) )
1137         Если (ObjectRecord.SerializedObjectFlip.ObjectAnnotation && ObjectRecord.SerializedObject.ObjectAnnotation)
1139           Объявляет — TMap<UObject*, FTransactionObjectChange> AdditionalObjectChanges;
1140           Вызывает ObjectRecord.SerializedObjectFlip.ObjectAnnotation->ComputeAdditionalObjectChanges(ObjectRecord.SerializedObject.ObjectAnnotation.Get(), AdditionalObjectChanges)
1142           Перебор — for (const TTuple<UObject*, FTransactionObjectChange>& AdditionalObjectChangePair : AdditionalObjectChanges)
1144             Вызывает TransactionDiff.DiffMap.Emplace( FName(*AdditionalObjectChangePair.Key->GetPathName()), MakeShared<FTransactionObjectEvent>(this->GetId(), OperationGuid, ETransactionObjectEventType::Finalized, ETransactionObjectChangeCreatedBy::TransactionAnnotation, AdditionalObjectChangePair.Value, nullptr) )
1155 Возвращает TransactionDiff
```

<a id="sym-1126028"></a>

## FTransaction::GetHistoricDiff

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1158 · function

```
FTransactionDiff FTransaction::GetHistoricDiff() const
```

AST · строки 1158–1163

```
1160 Объявляет — FTransactionDiff TransactionDiff{Id, Title.ToString()};
1161 Записывает в TransactionDiff.DiffMap значение HistoricDiffMap
1162 Возвращает TransactionDiff
```

<a id="sym-1126029"></a>

## FTransaction::PostTransactAndSaveHistoricDiff

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1165 · function

```
void FTransaction::PostTransactAndSaveHistoricDiff(UObject * Obj,FTransactionObjectEvent && TransactionEvent)
```

AST · строки 1165–1169

```
1167 Вызывает Obj->PostTransacted(TransactionEvent)
1168 Вызывает HistoricDiffMap.Add(*Obj->GetPathName(), MakeShared<FTransactionObjectEvent>(MoveTemp(TransactionEvent)))
```

<a id="sym-1126030"></a>

## UTransactor::UTransactor

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1175 · function

```
UTransactor::UTransactor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1175–1178

```
1176 Инициализирует — : Super(ObjectInitializer)
1177 Пустое тело функции.
```

<a id="sym-1126031"></a>

## UTransBuffer::Initialize

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1180 · function

```
void UTransBuffer::Initialize(SIZE_T InMaxMemory)
```

AST · строки 1180–1190

```
1182 Записывает в MaxMemory значение InMaxMemory
1184 Вызывает Reset( NSLOCTEXT("UnrealEd", "Startup", "Startup") )
1185 Вызывает CheckState()
1187 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.AddUObject(this, &UTransBuffer::OnObjectsReinstanced)
1189 Вызывает UE_LOGF(LogInit, Log, "Transaction tracking system initialized" )
```

<a id="sym-1126032"></a>

## UTransBuffer::Serialize

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1193 · function

```
void UTransBuffer::Serialize(FArchive & Ar)
```

AST · строки 1193–1208

```
1195 Вызывает check( !Ar.IsPersistent() || this->HasAnyFlags(RF_ClassDefaultObject) )
1197 Вызывает CheckState()
1199 Вызывает Super::Serialize( Ar )
1201 Если ( IsObjectSerializationEnabled() || !Ar.IsObjectReferenceCollector() )
1203   Операция — Ar << UndoBuffer
1205 Операция — Ar << ResetReason << UndoCount << ActiveCount << ActiveRecordCounts
1207 Вызывает CheckState()
```

<a id="sym-1126033"></a>

## UTransBuffer::FinishDestroy

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1210 · function

```
void UTransBuffer::FinishDestroy()
```

AST · строки 1210–1218

```
1212 Если ( !HasAnyFlags(RF_ClassDefaultObject) )
1214   Вызывает CheckState()
1215   Вызывает UE_LOGF(LogExit, Log, "Transaction tracking system shut down" )
1217 Вызывает Super::FinishDestroy()
```

<a id="sym-1126034"></a>

## UTransBuffer::OnObjectsReinstanced

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1220 · function

```
void UTransBuffer::OnObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstances)
```

AST · строки 1220–1261

```
1222 Если (OldToNewInstances.Num() == 0)
1224   Завершает вызов без значения
1229 Если (IsInActualLoadingThread())
1231   Завершает вызов без значения
1234 Операция — class FReinstancingReferenceCollector : public FReferenceCollector { public: virtual bool IsIgnoringArchetypeRef() const override { return false; } virtual bool IsIgnoringTransient() const override { return false; } virtual void HandleObjectReference(UObject*& Object, const UObject* ReferencingObject, const FProperty* ReferencingProperty) override { if (UObject* NewObject = OldToNewInstancesPtr->FindRef(Object)) { Object = NewObject; } } const TMap<UObject*, UObject*>* OldToNewInstancesPtr = nullptr; }
1258 Объявляет — FReinstancingReferenceCollector Collector;
1259 Записывает в Collector.OldToNewInstancesPtr значение &OldToNewInstances
1260 Вызывает CallAddReferencedObjects(Collector)
```

<a id="sym-1126035"></a>

## UTransBuffer::OnObjectsReinstanced::FReinstancingReferenceCollector::IsIgnoringArchetypeRef

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1237 · function

```
bool UTransBuffer::OnObjectsReinstanced::FReinstancingReferenceCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1237–1240

```
1239 Возвращает false
```

<a id="sym-1126036"></a>

## UTransBuffer::OnObjectsReinstanced::FReinstancingReferenceCollector::IsIgnoringTransient

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1242 · function

```
bool UTransBuffer::OnObjectsReinstanced::FReinstancingReferenceCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1242–1245

```
1244 Возвращает false
```

<a id="sym-1126037"></a>

## UTransBuffer::OnObjectsReinstanced::FReinstancingReferenceCollector::HandleObjectReference

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1247 · function

```
void UTransBuffer::OnObjectsReinstanced::FReinstancingReferenceCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 1247–1253

```
1249 Если (UObject* NewObject = OldToNewInstancesPtr->FindRef(Object))
1251   Записывает в Object значение NewObject
```

<a id="sym-1126038"></a>

## UTransBuffer::AddReferencedObjects

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1263 · function

```
void UTransBuffer::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1263–1287

```
1265 Объявляет — UTransBuffer* This = CastChecked<UTransBuffer>(InThis);
1266 Вызывает This->CheckState()
1268 Если ( This->IsObjectSerializationEnabled() )
1272   Вызывает Collector.AllowEliminatingReferences(false)
1273   Перебор — for (const TSharedRef<FTransaction>& SharedTrans : This->UndoBuffer)
1275     Вызывает SharedTrans->AddReferencedObjects( Collector )
1277   Перебор — for (const TSharedRef<FTransaction>& SharedTrans : This->RemovedTransactions)
1279     Вызывает SharedTrans->AddReferencedObjects(Collector)
1281   Вызывает Collector.AllowEliminatingReferences(true)
1284 Вызывает This->CheckState()
1286 Вызывает Super::AddReferencedObjects( This, Collector )
```

<a id="sym-1126039"></a>

## UTransBuffer::Begin

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1289 · function

```
int32 UTransBuffer::Begin(const TCHAR * SessionContext,const FText & Description)
```

AST · строки 1289–1292

```
1291 Возвращает BeginInternal<FTransaction>(SessionContext, Description)
```

<a id="sym-1126040"></a>

## UTransBuffer::End

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1299 · function

```
int32 UTransBuffer::End()
```

AST · строки 1299–1370

```
1301 Вызывает CheckState()
1302 Объявляет — const int32 Result = ActiveCount;
1303 Объявляет — FGuid TransactionId = FGuid();
1304 Объявляет — bool bTransactionFinalized = false;
1308 Если (ActiveCount >= 1)
1310   Если (ActiveCount == 1 && GUndo != nullptr)
1312     Вызывает TransactionStateChangedDelegate.Broadcast(GUndo->GetContext(), ETransactionStateEventType::PreTransactionFinalized)
1315   Если ( --ActiveCount==0 )
1317     Если (GUndo)
1319       Если (GLog && TransBuffer::DumpTransBufferObjectMap->GetBool())
1322         Вызывает static_cast<FTransaction*>(GUndo)->DumpObjectMap( *GLog )
1326       Вызывает GUndo->Finalize()
1327       Вызывает TransactionStateChangedDelegate.Broadcast(GUndo->GetContext(), ETransactionStateEventType::TransactionFinalized)
1328       Записывает в bTransactionFinalized значение true
1329       Записывает в TransactionId значение GUndo->GetContext().TransactionId
1330       Вызывает GUndo->EndOperation()
1333       Если (GUndo->IsTransient())
1335         Вызывает check(UndoCount == 0)
1336         Вызывает UndoBuffer.Pop(EAllowShrinking::No)
1337         Вызывает UndoBuffer.Reserve(UndoBuffer.Num() + RemovedTransactions.Num())
1341         Если (PreviousUndoCount > 0)
1343           Вызывает UndoBuffer.Append(RemovedTransactions)
1345         Иначе
1347           Вызывает UndoBuffer.Insert(RemovedTransactions, 0)
1350         Вызывает RemovedTransactions.Reset()
1351         Записывает в UndoCount значение PreviousUndoCount
1353         Вызывает UndoBufferChangedDelegate.Broadcast()
1356     Записывает в GUndo значение nullptr
1357     Записывает в PreviousUndoCount значение INDEX_NONE
1358     Вызывает RemovedTransactions.Reset()
1360   Вызывает ActiveRecordCounts.Pop()
1361   Если (bTransactionFinalized)
1363     Объявляет — FTransactionContext Context;
1364     Записывает в Context.TransactionId значение TransactionId
1365     Вызывает TransactionStateChangedDelegate.Broadcast(Context, ETransactionStateEventType::PostTransactionFinalized)
1367   Вызывает CheckState()
1369 Возвращает Result
```

<a id="sym-1126041"></a>

## UTransBuffer::Reset

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1373 · function

```
void UTransBuffer::Reset(const FText & Reason)
```

AST с фрагментами · строки 1373–1408

```
1375 Если (ensure(!GIsTransacting))
1377   Вызывает CheckState()
1379   Если (ActiveCount != 0)
1381     Объявляет — FString ErrorMessage = TEXT("");
1382     Обновляет ErrorMessage операцией += с FString::Printf(TEXT("Non zero active count in UTransBuffer::Reset") LINE_TERMINATOR)
1383     Обновляет ErrorMessage операцией += с FString::Printf(TEXT("ActiveCount : %d") LINE_TERMINATOR, ActiveCount)
1384     Обновляет ErrorMessage операцией += с FString::Printf(TEXT("SessionName : %s") LINE_TERMINATOR, *GetUndoContext(false).Context)
1385     Обновляет ErrorMessage операцией += с FString::Printf(TEXT("Reason      : %s") LINE_TERMINATOR, *Reason.ToString())
1387     Обновляет ErrorMessage операцией += с FString::Printf(LINE_TERMINATOR)
1388     Обновляет ErrorMessage операцией += с FString::Printf(TEXT("Purging the undo buffer...") LINE_TERMINATOR)
1390     Вызывает UE_LOGF(LogEditorTransaction, Log, "%ls", *ErrorMessage)
1394     Вызывает Cancel(0)
1398   Вызывает UndoBuffer.Empty()
1399   Записывает в UndoCount значение 0
1400   Записывает в ResetReason значение Reason
1401   Записывает в ActiveCount значение 0
1402   Вызывает ActiveRecordCounts.Empty()
1403   Вызывает ClearUndoBarriers()
1404   Вызывает UndoBufferChangedDelegate.Broadcast()
1406   Вызывает CheckState()
```

<a id="sym-1126042"></a>

## UTransBuffer::Cancel

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1411 · function

```
void UTransBuffer::Cancel(int32 StartIndex)
```

AST · строки 1411–1462

```
1413 Вызывает CheckState()
1416 Если ( ActiveCount > 0 )
1419   Если (StartIndex != 0)
1421     Объявляет — FString TransactionTitle = GUndo ? GUndo->GetContext().Title.ToString() : FString(TEXT("Unknown"));
1422     Вызывает UE_LOGF(LogEditorTransaction, Warning, "Canceling transaction partially is unsupported. Canceling %ls entirely.", *TransactionTitle)
1423     Записывает в StartIndex значение 0
1428   Если (GUndo)
1430     Вызывает TransactionStateChangedDelegate.Broadcast(GUndo->GetContext(), ETransactionStateEventType::TransactionCanceled)
1431     Вызывает GUndo->EndOperation()
1435   Записывает в GUndo значение nullptr
1437   Вызывает UndoBuffer.Pop(EAllowShrinking::No)
1438   Вызывает UndoBuffer.Reserve(UndoBuffer.Num() + RemovedTransactions.Num())
1440   Если (PreviousUndoCount > 0)
1442     Вызывает UndoBuffer.Append(RemovedTransactions)
1444   Иначе
1446     Вызывает UndoBuffer.Insert(RemovedTransactions, 0)
1449   Вызывает RemovedTransactions.Reset()
1451   Записывает в UndoCount значение PreviousUndoCount
1452   Записывает в PreviousUndoCount значение INDEX_NONE
1453   Вызывает UndoBufferChangedDelegate.Broadcast()
1457   Записывает в ActiveCount значение StartIndex
1458   Вызывает ActiveRecordCounts.SetNum(StartIndex)
1461 Вызывает CheckState()
```

<a id="sym-1126043"></a>

## UTransBuffer::CanUndo

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1465 · function

```
bool UTransBuffer::CanUndo(FText * Text)
```

AST · строки 1465–1499

```
1467 Вызывает CheckState()
1468 Если (ActiveCount || CurrentTransaction != nullptr )
1470   Если (Text)
1472     Записывает в *Text значение GUndo ? FText::Format(NSLOCTEXT("TransactionSystem", "CantUndoDuringTransactionX", "(Can't undo while '{0}' is in progress)"), GUndo->GetContext().Title) : NSLOCTEXT("TransactionSystem", "CantUndoDuringTransaction", "(Can't undo while action is in progress)")
1474   Возвращает false
1477 Если (UndoBarrierStack.Num())
1479   Объявляет — const int32 UndoBarrier = UndoBarrierStack.Last();
1480   Если (UndoBuffer.Num() - UndoCount <= UndoBarrier)
1482     Если (Text)
1484       Записывает в *Text значение NSLOCTEXT("TransactionSystem", "HitUndoBarrier", "(Hit Undo barrier; can't undo any further)")
1486     Возвращает false
1490 Если (UndoBuffer.Num() == UndoCount)
1492   Если ( Text )
1494     Записывает в *Text значение FText::Format( NSLOCTEXT("TransactionSystem", "CantUndoAfter", "(Can't undo after: {0})"), ResetReason )
1496   Возвращает false
1498 Возвращает true
```

<a id="sym-1126044"></a>

## UTransBuffer::CanRedo

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1502 · function

```
bool UTransBuffer::CanRedo(FText * Text)
```

AST · строки 1502–1522

```
1504 Вызывает CheckState()
1505 Если ( ActiveCount || CurrentTransaction != nullptr )
1507   Если ( Text )
1509     Записывает в *Text значение GUndo ? FText::Format(NSLOCTEXT("TransactionSystem", "CantRedoDuringTransactionX", "(Can't redo while '{0}' is in progress)"), GUndo->GetContext().Title) : NSLOCTEXT("TransactionSystem", "CantRedoDuringTransaction", "(Can't redo while action is in progress)")
1511   Возвращает 0
1513 Если ( UndoCount==0 )
1515   Если ( Text )
1517     Записывает в *Text значение NSLOCTEXT("TransactionSystem", "NothingToRedo", "(Nothing to redo)")
1519   Возвращает 0
1521 Возвращает 1
```

<a id="sym-1126045"></a>

## UTransBuffer::FindTransactionIndex

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1525 · function

```
int32 UTransBuffer::FindTransactionIndex(const FGuid & TransactionId) const
```

AST · строки 1525–1535

```
1527 Цикл — for (int32 Index = 0; Index < UndoBuffer.Num(); ++Index)
1529   Если (UndoBuffer[Index]->GetId() == TransactionId)
1531     Возвращает Index
1534 Возвращает INDEX_NONE
```

<a id="sym-1126046"></a>

## UTransBuffer::GetTransaction

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1538 · function

```
const FTransaction * UTransBuffer::GetTransaction(int32 QueueIndex) const
```

AST · строки 1538–1546

```
1540 Если (UndoBuffer.Num() > QueueIndex && QueueIndex != INDEX_NONE)
1542   Возвращает &UndoBuffer[QueueIndex].Get()
1545 Возвращает NULL
```

<a id="sym-1126047"></a>

## UTransBuffer::GetUndoContext

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1549 · function

```
FTransactionContext UTransBuffer::GetUndoContext(bool bCheckWhetherUndoPossible)
```

AST · строки 1549–1566

```
1551 Объявляет — FTransactionContext Context;
1552 Объявляет — FText Title;
1553 Если ( bCheckWhetherUndoPossible && !CanUndo( &Title ) )
1555   Записывает в Context.Title значение Title
1556   Возвращает Context
1559 Если (UndoBuffer.Num() > UndoCount)
1561   Объявляет — TSharedRef<FTransaction>& Transaction = UndoBuffer[UndoBuffer.Num() - (UndoCount + 1)];
1562   Возвращает Transaction->GetContext()
1565 Возвращает Context
```

<a id="sym-1126048"></a>

## UTransBuffer::GetRedoContext

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1569 · function

```
FTransactionContext UTransBuffer::GetRedoContext()
```

AST · строки 1569–1581

```
1571 Объявляет — FTransactionContext Context;
1572 Объявляет — FText Title;
1573 Если ( !CanRedo( &Title ) )
1575   Записывает в Context.Title значение Title
1576   Возвращает Context
1579 Объявляет — TSharedRef<FTransaction>& Transaction = UndoBuffer[ UndoBuffer.Num() - UndoCount ];
1580 Возвращает Transaction->GetContext()
```

<a id="sym-1126049"></a>

## UTransBuffer::SetUndoBarrier

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1584 · function

```
void UTransBuffer::SetUndoBarrier()
```

AST · строки 1584–1587

```
1586 Вызывает UndoBarrierStack.Push(UndoBuffer.Num() - UndoCount)
```

<a id="sym-1126050"></a>

## UTransBuffer::RemoveUndoBarrier

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1590 · function

```
void UTransBuffer::RemoveUndoBarrier()
```

AST · строки 1590–1596

```
1592 Если (UndoBarrierStack.Num() > 0)
1594   Вызывает UndoBarrierStack.Pop()
```

<a id="sym-1126051"></a>

## UTransBuffer::ClearUndoBarriers

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1599 · function

```
void UTransBuffer::ClearUndoBarriers()
```

Передаёт управление UndoBarrierStack.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1599–1602

```
1601 Вызывает UndoBarrierStack.Empty()
```

<a id="sym-1126052"></a>

## UTransBuffer::GetCurrentUndoBarrier

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1604 · function

```
int32 UTransBuffer::GetCurrentUndoBarrier() const
```

AST · строки 1604–1612

```
1606 Если (UndoBarrierStack.Num() > 0)
1608   Возвращает UndoBarrierStack.Last()
1611 Возвращает INDEX_NONE
```

<a id="sym-1126053"></a>

## UTransBuffer::Undo

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1615 · function

```
bool UTransBuffer::Undo(bool bCanRedo)
```

AST · строки 1615–1680

```
1617 Вызывает CheckState()
1619 Если (!CanUndo())
1621   Вызывает UndoDelegate.Broadcast(FTransactionContext(), false)
1623   Возвращает false
1626 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTransBuffer::Undo)
1629 Записывает в GIsTransacting значение true
1635 Объявляет — bool bDoneTransacting = false;
1636 Тело цикла — do
1638   Объявляет — FTransaction& Transaction = UndoBuffer[ UndoBuffer.Num() - ++UndoCount ].Get();
1639   Если (Transaction.HasExpired() == false)
1641     Вызывает UE_LOGF(LogEditorTransaction, Log, "Undo %ls", *Transaction.GetTitle().ToString())
1642     Записывает в CurrentTransaction значение &Transaction
1643     Вызывает CurrentTransaction->BeginOperation()
1645     Объявляет — const FTransactionContext TransactionContext = CurrentTransaction->GetContext();
1646     Вызывает TransactionStateChangedDelegate.Broadcast(TransactionContext, ETransactionStateEventType::UndoRedoStarted)
1647     Вызывает BeforeRedoUndoDelegate.Broadcast(TransactionContext)
1648     Вызывает Transaction.Apply()
1649     Вызывает UndoDelegate.Broadcast(TransactionContext, true)
1650     Вызывает TransactionStateChangedDelegate.Broadcast(TransactionContext, ETransactionStateEventType::UndoRedoFinalized)
1652     Вызывает CurrentTransaction->EndOperation()
1653     Записывает в CurrentTransaction значение nullptr
1655     Записывает в bDoneTransacting значение true
1658   Если (!bCanRedo)
1660     Вызывает UndoBuffer.RemoveAt(UndoBuffer.Num() - UndoCount, UndoCount)
1661     Записывает в UndoCount значение 0
1663     Вызывает UndoBufferChangedDelegate.Broadcast()
1636 Условие продолжения — (bDoneTransacting == false && CanUndo())
1668 Записывает в GIsTransacting значение false
1671 Если (bDoneTransacting == false)
1673   Вызывает UndoDelegate.Broadcast(FTransactionContext(), false)
1674   Возвращает false
1677 Вызывает CheckState()
1679 Возвращает true
```

<a id="sym-1126054"></a>

## UTransBuffer::Redo

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1682 · function

```
bool UTransBuffer::Redo()
```

AST · строки 1682–1736

```
1684 Вызывает CheckState()
1686 Если (!CanRedo())
1688   Вызывает RedoDelegate.Broadcast(FTransactionContext(), false)
1690   Возвращает false
1693 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTransBuffer::Redo)
1696 Записывает в GIsTransacting значение true
1699 Объявляет — bool bDoneTransacting = false;
1700 Тело цикла — do
1702   Объявляет — FTransaction& Transaction = UndoBuffer[ UndoBuffer.Num() - UndoCount-- ].Get();
1703   Если (Transaction.HasExpired() == false)
1705     Вызывает UE_LOGF(LogEditorTransaction, Log, "Redo %ls", *Transaction.GetTitle().ToString())
1706     Записывает в CurrentTransaction значение &Transaction
1707     Вызывает CurrentTransaction->BeginOperation()
1709     Объявляет — const FTransactionContext TransactionContext = CurrentTransaction->GetContext();
1710     Вызывает TransactionStateChangedDelegate.Broadcast(TransactionContext, ETransactionStateEventType::UndoRedoStarted)
1711     Вызывает BeforeRedoUndoDelegate.Broadcast(TransactionContext)
1712     Вызывает Transaction.Apply()
1713     Вызывает RedoDelegate.Broadcast(TransactionContext, true)
1714     Вызывает TransactionStateChangedDelegate.Broadcast(TransactionContext, ETransactionStateEventType::UndoRedoFinalized)
1716     Вызывает CurrentTransaction->EndOperation()
1717     Записывает в CurrentTransaction значение nullptr
1719     Записывает в bDoneTransacting значение true
1700 Условие продолжения — (bDoneTransacting == false && CanRedo())
1724 Записывает в GIsTransacting значение false
1727 Если (bDoneTransacting == false)
1729   Вызывает RedoDelegate.Broadcast(FTransactionContext(), false)
1730   Возвращает false
1733 Вызывает CheckState()
1735 Возвращает true
```

<a id="sym-1126055"></a>

## UTransBuffer::EnableObjectSerialization

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1738 · function

```
bool UTransBuffer::EnableObjectSerialization()
```

AST · строки 1738–1741

```
1740 Возвращает --DisallowObjectSerialization == 0
```

<a id="sym-1126056"></a>

## UTransBuffer::DisableObjectSerialization

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1743 · function

```
bool UTransBuffer::DisableObjectSerialization()
```

AST · строки 1743–1746

```
1745 Возвращает ++DisallowObjectSerialization == 0
```

<a id="sym-1126057"></a>

## UTransBuffer::GetUndoSize

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1749 · function

```
SIZE_T UTransBuffer::GetUndoSize() const
```

AST · строки 1749–1757

```
1751 Объявляет — SIZE_T Result=0;
1752 Цикл — for( int32 i=0; i<UndoBuffer.Num(); i++ )
1754   Обновляет Result операцией += с UndoBuffer[i]->DataSize()
1756 Возвращает Result
```

<a id="sym-1126058"></a>

## UTransBuffer::CheckState

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1760 · function

```
void UTransBuffer::CheckState() const
```

AST · строки 1760–1766

```
1763 Вызывает check(UndoBuffer.Num()>=UndoCount)
1764 Вызывает check(ActiveCount>=0)
1765 Вызывает check(ActiveRecordCounts.Num() == ActiveCount)
```

<a id="sym-1126059"></a>

## UTransBuffer::SetPrimaryUndoObject

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1769 · function

```
void UTransBuffer::SetPrimaryUndoObject(UObject * PrimaryObject)
```

AST · строки 1769–1784

```
1772 Если ( PrimaryObject && PrimaryObject->HasAnyFlags( RF_Transactional ) && (PrimaryObject->GetOutermost()->HasAnyPackageFlags( PKG_PlayInEditor|PKG_ContainsScript|PKG_CompiledIn ) == false) )
1775   Объявляет — const int32 NumTransactions = UndoBuffer.Num();
1776   Объявляет — const int32 CurrentTransactionIdx = NumTransactions - (UndoCount + 1);
1778   Если ( CurrentTransactionIdx >= 0 )
1780     Объявляет — TSharedRef<FTransaction>& Transaction = UndoBuffer[ CurrentTransactionIdx ];
1781     Вызывает Transaction->SetPrimaryObject(PrimaryObject)
```

<a id="sym-1126060"></a>

## UTransBuffer::IsObjectInTransactionBuffer

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1786 · function

```
bool UTransBuffer::IsObjectInTransactionBuffer(const UObject * Object) const
```

AST · строки 1786–1802

```
1788 Объявляет — TArray<UObject*> TransactionObjects;
1789 Перебор — for( const TSharedRef<FTransaction>& Transaction : UndoBuffer )
1791   Вызывает Transaction->GetTransactionObjects(TransactionObjects)
1793   Если ( TransactionObjects.Contains(Object) )
1795     Возвращает true
1798   Вызывает TransactionObjects.Reset()
1801 Возвращает false
```

<a id="sym-1126061"></a>

## UTransBuffer::IsObjectTransacting

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1804 · function

```
bool UTransBuffer::IsObjectTransacting(const UObject * Object) const
```

AST · строки 1804–1813

```
1807 Если (ensure(CurrentTransaction))
1809   Возвращает CurrentTransaction->IsObjectTransacting(Object)
1812 Возвращает false
```

<a id="sym-1126062"></a>

## UTransBuffer::ContainsPieObjects

Source/Editor/UnrealEd/Private/EditorTransaction.cpp, строка 1815 · function

```
bool UTransBuffer::ContainsPieObjects() const
```

AST · строки 1815–1826

```
1817 Перебор — for( const TSharedRef<FTransaction>& Transaction : UndoBuffer )
1819   Если ( Transaction->ContainsPieObjects() )
1821     Возвращает true
1825 Возвращает false
```

<a id="sym-1126063"></a>

## FEditorUndoClient::~FEditorUndoClient

Source/Editor/UnrealEd/Private/EditorUndoClient.cpp, строка 6 · function

```
FEditorUndoClient::~FEditorUndoClient()
```

AST · строки 6–12

```
8 Если (GEditor)
10   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1126064"></a>

## FSelfRegisteringEditorUndoClient::FSelfRegisteringEditorUndoClient

Source/Editor/UnrealEd/Private/EditorUndoClient.cpp, строка 14 · function

```
FSelfRegisteringEditorUndoClient::FSelfRegisteringEditorUndoClient()
```

AST · строки 14–20

```
16 Если (GEditor)
18   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1126065"></a>

## GetDefaultLowDPIPreviewValue

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 137 · function

```
bool GetDefaultLowDPIPreviewValue()
```

AST · строки 137–141

```
139 Объявляет — static auto CVarEditorViewportHighDPIPtr = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Editor.Viewport.HighDPI"));
140 Возвращает CVarEditorViewportHighDPIPtr->GetInt() == 0
```

<a id="sym-1126066"></a>

## IsViewportInteractionEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 146 · function

```
bool IsViewportInteractionEnabled(const FEditorModeTools * InModeTools,FName InViewportInteraction)
```

AST · строки 146–160

```
148 Если (InModeTools)
150   Если (UViewportInteractionsBehaviorSource* InputToolsBehaviorSource = InModeTools->GetInteractiveToolsContext()->GetViewportInteractionsBehaviorSource())
152     Если (UViewportInteraction* Interaction = InputToolsBehaviorSource->FindInteraction(InViewportInteraction))
154       Возвращает Interaction->IsEnabled()
159 Возвращает false
```

<a id="sym-1126067"></a>

## IsViewportInteractionActive

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 165 · function

```
bool IsViewportInteractionActive(const FEditorModeTools * InModeTools,FName InViewportInteraction)
```

AST · строки 165–179

```
167 Если (InModeTools)
169   Если (UViewportInteractionsBehaviorSource* InputToolsBehaviorSource = InModeTools->GetInteractiveToolsContext()->GetViewportInteractionsBehaviorSource())
171     Если (UViewportInteraction* Interaction = InputToolsBehaviorSource->FindInteraction(InViewportInteraction))
173       Возвращает Interaction->IsActive()
178 Возвращает false
```

<a id="sym-1126068"></a>

## IsViewportInteractionGroupEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 184 · function

```
bool IsViewportInteractionGroupEnabled(const FEditorModeTools * InModeTools,FName InViewportInteractionGroup)
```

AST · строки 184–195

```
186 Если (InModeTools)
188   Если (UViewportInteractionsBehaviorSource* InputToolsBehaviorSource = InModeTools->GetInteractiveToolsContext()->GetViewportInteractionsBehaviorSource())
190     Возвращает InputToolsBehaviorSource->IsAnyInteractionInGroupEnabled(InViewportInteractionGroup)
194 Возвращает false
```

<a id="sym-1126069"></a>

## ComputeOrthoZoomFactor

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 197 · function

```
float ComputeOrthoZoomFactor(const float ViewportWidth)
```

AST · строки 197–211

```
199 Объявляет — float Ret = 1.0f;
201 Если (CVarAlignedOrthoZoom.GetValueOnGameThread())
207   Записывает в Ret значение ViewportWidth / 500.0f
210 Возвращает Ret
```

<a id="sym-1126070"></a>

## PixelInspectorRealtimeManagement

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 213 · function

```
void PixelInspectorRealtimeManagement(FEditorViewportClient * CurrentViewport,bool bMouseEnter)
```

AST · строки 213–222

```
215 Объявляет — FPixelInspectorModule& PixelInspectorModule = FModuleManager::LoadModuleChecked<FPixelInspectorModule>(TEXT("PixelInspectorModule"));
216 Объявляет — bool bViewportIsRealtime = CurrentViewport->IsRealtime();
217 Объявляет — bool bViewportShouldBeRealtime = PixelInspectorModule.GetViewportRealtime(CurrentViewport->ViewIndex, bViewportIsRealtime, bMouseEnter);
218 Если (bViewportIsRealtime != bViewportShouldBeRealtime)
220   Вызывает CurrentViewport->SetRealtime(bViewportShouldBeRealtime)
```

<a id="sym-1126071"></a>

## FViewportCursorLocation::FViewportCursorLocation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 282 · function

```
FViewportCursorLocation::FViewportCursorLocation(const FSceneView * View,FEditorViewportClient * InViewportClient,int32 X,int32 Y,const bool bInClampToBounds)
```

AST · строки 282–305

```
283 Инициализирует — : Origin(ForceInit), Direction(ForceInit), CursorPos(X, Y)
285 Объявляет — const FVector4 ScreenPos = View->CursorToScreen(static_cast<float>(X), static_cast<float>(Y), 0.0f, bInClampToBounds);
287 Объявляет — const FMatrix InvViewMatrix = View->ViewMatrices.GetViewToWorld();
288 Объявляет — const FMatrix InvProjMatrix = View->ViewMatrices.GetClipToView();
290 Объявляет — const double ScreenX = ScreenPos.X;
291 Объявляет — const double ScreenY = ScreenPos.Y;
293 Записывает в ViewportClient значение InViewportClient
295 Если (ViewportClient->IsPerspective())
297   Записывает в Origin значение View->ViewMatrices.GetViewOrigin()
298   Записывает в Direction значение InvViewMatrix.TransformVector(FVector(InvProjMatrix.TransformFVector4(FVector4(ScreenX * GNearClippingPlane, ScreenY * GNearClippingPlane, 0.0f, GNearClippingPlane)))).GetSafeNormal()
300 Иначе
302   Записывает в Origin значение InvViewMatrix.TransformFVector4(InvProjMatrix.TransformFVector4(FVector4(ScreenX, ScreenY, 0.5f, 1.0f)))
303   Записывает в Direction значение InvViewMatrix.TransformVector(FVector(0, 0, 1)).GetSafeNormal()
```

<a id="sym-1126072"></a>

## FViewportCursorLocation::~FViewportCursorLocation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 307 · function

```
FViewportCursorLocation::~FViewportCursorLocation()
```

AST · строки 307–309

```
308 Пустое тело функции.
```

<a id="sym-1126073"></a>

## FViewportCursorLocation::GetViewportType

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 311 · function

```
ELevelViewportType FViewportCursorLocation::GetViewportType() const
```

Возвращает результат ViewportClient->GetViewportType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает ViewportClient->GetViewportType()
```

<a id="sym-1126074"></a>

## FViewportClick::FViewportClick

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 321 · function

```
FViewportClick::FViewportClick(const FSceneView * View,FEditorViewportClient * ViewportClient,FKey InKey,EInputEvent InEvent,int32 X,int32 Y)
```

AST · строки 321–328

```
322 Инициализирует — : FViewportCursorLocation(View, ViewportClient, X, Y) , Key(InKey), Event(InEvent)
325 Записывает в ControlDown значение ViewportClient->IsCtrlPressed()
326 Записывает в ShiftDown значение ViewportClient->IsShiftPressed()
327 Записывает в AltDown значение ViewportClient->IsAltPressed()
```

<a id="sym-1126075"></a>

## FViewportClick::~FViewportClick

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 332 · function

```
FViewportClick::~FViewportClick()
```

AST · строки 332–334

```
333 Пустое тело функции.
```

<a id="sym-1126076"></a>

## FViewportCameraTransform::FViewportCameraTransform

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 336 · function

```
FViewportCameraTransform::FViewportCameraTransform()
```

AST · строки 336–345

```
337 Инициализирует — : TransitionCurve( new FCurveSequence( 0.0f, FocusConstants::TransitionTime, ECurveEaseFunction::CubicOut ) ) , ViewLocation( FVector::ZeroVector ) , ViewRotation( FRotator::ZeroRotator ) , DesiredLocation( FVector::ZeroVector ) , LookAt( FVector::ZeroVector ) , StartLocation( FVector::ZeroVector ) , OrthoZoom( DEFAULT_ORTHOZOOM ) , MaxLocation( UE_DOUBLE_HUGE_DISTANCE )
345 Пустое тело функции.
```

<a id="sym-1126077"></a>

## FViewportCameraTransform::SetLocation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 347 · function

```
void FViewportCameraTransform::SetLocation(const FVector & Position)
```

AST · строки 347–352

```
349 Объявляет — FVector ClampedPosition = Position.BoundToCube(MaxLocation);
350 Записывает в ViewLocation значение ClampedPosition
351 Записывает в DesiredLocation значение ViewLocation
```

<a id="sym-1126078"></a>

## FViewportCameraTransform::TransitionToLocation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 354 · function

```
void FViewportCameraTransform::TransitionToLocation(const FVector & InDesiredLocation,TWeakPtr<SWidget> EditorViewportWidget,bool bInstant)
```

AST · строки 354–368

```
356 Если ( bInstant || !EditorViewportWidget.IsValid() )
358   Вызывает SetLocation( InDesiredLocation )
359   Вызывает TransitionCurve->JumpToEnd()
361 Иначе
363   Записывает в DesiredLocation значение InDesiredLocation
364   Записывает в StartLocation значение ViewLocation
366   Вызывает TransitionCurve->Play(EditorViewportWidget.Pin().ToSharedRef())
```

<a id="sym-1126079"></a>

## FViewportCameraTransform::UpdateTransition

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 371 · function

```
bool FViewportCameraTransform::UpdateTransition()
```

AST · строки 371–393

```
373 Объявляет — bool bIsAnimating = false;
374 Если (TransitionCurve->IsPlaying() || ViewLocation != DesiredLocation)
376   Объявляет — float LerpWeight = TransitionCurve->GetLerp();
378   Если ( LerpWeight == 1.0f )
381     Записывает в ViewLocation значение DesiredLocation
383   Иначе
385     Записывает в ViewLocation значение FMath::Lerp( StartLocation, DesiredLocation, LerpWeight )
389   Записывает в bIsAnimating значение true
392 Возвращает bIsAnimating
```

<a id="sym-1126080"></a>

## FViewportCameraTransform::ComputeOrbitMatrix

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 395 · function

```
FMatrix FViewportCameraTransform::ComputeOrbitMatrix() const
```

AST · строки 395–404

```
397 Объявляет — FTransform Transform = FTransform( -LookAt ) * FTransform( FRotator(0,ViewRotation.Yaw,0) ) * FTransform( FRotator(0, 0, ViewRotation.Pitch) ) * FTransform( FVector(0,(ViewLocation - LookAt).Size(), 0) );
403 Возвращает Transform.ToMatrixNoScale() * FInverseRotationMatrix( FRotator(0,90.f,0) )
```

<a id="sym-1126081"></a>

## FViewportCameraTransform::IsPlaying

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 406 · function

```
bool FViewportCameraTransform::IsPlaying()
```

Возвращает результат TransitionCurve->IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает TransitionCurve->IsPlaying()
```

<a id="sym-1126082"></a>

## FEditorViewportClient::GetCameraSpeed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 414 · function

```
float FEditorViewportClient::GetCameraSpeed() const
```

AST · строки 414–417

```
416 Возвращает GetCameraSpeedSettings().GetCurrentSpeed()
```

<a id="sym-1126083"></a>

## FEditorViewportClient::GetCameraSpeedSettings

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 419 · function

```
const FEditorViewportCameraSpeedSettings & FEditorViewportClient::GetCameraSpeedSettings() const
```

Границы Ctags · строки 419–422

```
421 Возвращает CameraSpeedSettings
```

<a id="sym-1126084"></a>

## FEditorViewportClient::SetCameraSpeedSettings

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 424 · function

```
void FEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

Выполняет присваивание CameraSpeedSettings из InCameraSpeedSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–427

```
426 Записывает в CameraSpeedSettings значение InCameraSpeedSettings
```

<a id="sym-1126085"></a>

## FEditorViewportClient::GetCameraSpeed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 430 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float FEditorViewportClient::GetCameraSpeed(int32 SpeedSetting) const
```

AST · строки 430–443

```
439 Объявляет — const int32 SpeedToUse = FMath::Clamp<int32>(SpeedSetting, 1, MaxCameraSpeeds);
440 Объявляет — const float Speed[] = { 0.033f, 0.1f, 0.33f, 1.f, 3.f, 8.f, 16.f, 32.f };
442 Возвращает Speed[SpeedToUse - 1]
```

<a id="sym-1126086"></a>

## FEditorViewportClient::SetCameraSpeedSetting

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 445 · function

```
void FEditorViewportClient::SetCameraSpeedSetting(int32 SpeedSetting)
```

Выполняет присваивание CameraSpeedSetting из SpeedSetting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 445–448

```
447 Записывает в CameraSpeedSetting значение SpeedSetting
```

<a id="sym-1126087"></a>

## FEditorViewportClient::GetCameraSpeedSetting

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 450 · function

```
int32 FEditorViewportClient::GetCameraSpeedSetting() const
```

AST · строки 450–453

```
452 Возвращает CameraSpeedSetting
```

<a id="sym-1126088"></a>

## FEditorViewportClient::GetCameraSpeedScalar

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 455 · function

```
float FEditorViewportClient::GetCameraSpeedScalar() const
```

AST · строки 455–458

```
457 Возвращает CameraSpeedScalar
```

<a id="sym-1126089"></a>

## FEditorViewportClient::SetCameraSpeedScalar

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 460 · function

```
void FEditorViewportClient::SetCameraSpeedScalar(float SpeedScalar)
```

AST · строки 460–463

```
462 Записывает в CameraSpeedScalar значение FMath::Clamp<float>(SpeedScalar, 1.0f, TNumericLimits <float>::Max())
```

<a id="sym-1126090"></a>

## FEditorViewportClient::TakeOwnershipOfModeManager

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 466 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FEditorViewportClient::TakeOwnershipOfModeManager(TSharedPtr<FEditorModeTools> & ModeManagerPtr)
```

Выполняет присваивание ModeManagerPtr из ModeTools. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–469

```
468 Записывает в ModeManagerPtr значение ModeTools
```

<a id="sym-1126091"></a>

## InitViewOptionsArray

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 476 · function

```
void InitViewOptionsArray()
```

AST · строки 476–493

```
478 Вызывает ViewOptions.Empty()
480 Объявляет — ELevelViewportType Left = ELevelViewportType::LVT_OrthoLeft;
481 Объявляет — ELevelViewportType Right = ELevelViewportType::LVT_OrthoRight;
482 Объявляет — ELevelViewportType Top = ELevelViewportType::LVT_OrthoTop;
483 Объявляет — ELevelViewportType Bottom = ELevelViewportType::LVT_OrthoBottom;
484 Объявляет — ELevelViewportType Back = ELevelViewportType::LVT_OrthoBack;
485 Объявляет — ELevelViewportType Front = ELevelViewportType::LVT_OrthoFront;
487 Вызывает ViewOptions.Add(Front)
488 Вызывает ViewOptions.Add(Back)
489 Вызывает ViewOptions.Add(Top)
490 Вызывает ViewOptions.Add(Bottom)
491 Вызывает ViewOptions.Add(Left)
492 Вызывает ViewOptions.Add(Right)
```

<a id="sym-1126092"></a>

## FEditorViewportClient::FEditorViewportClient

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 495 · function

```
FEditorViewportClient::FEditorViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget)
```

AST · строки 495–656

```
496 Инициализирует — : bAllowCinematicControl(false) , CameraSpeedSetting(4) , CameraSpeedScalar(1.0f) , ImmersiveDelegate() , VisibilityDelegate() , Viewport(nullptr) , ViewportType(LVT_Perspective) , ViewState() , StereoViewStates() , EngineShowFlags(ESFIM_Editor) , LastEngineShowFlags(ESFIM_Game) , ExposureSettings() , CurrentBufferVisualizationMode(NAME_None) , CurrentNaniteVisualizationMode(NAME_None) , CurrentLumenVisualizationMode(NAME_None) , CurrentMegaLightsVisualizationMode(NAME_None) , CurrentSubstrateVisualizationMode(NAME_None) , CurrentGroomVisualizationMode(NAME_None) , CurrentVirtualShadowMapVisualizationMode(NAME_None) , CurrentVirtualTextureVisualizationMode(NAME_None) , CurrentRayTracingDebugVisualizationMode(NAME_None) , CurrentGPUSkinCacheVisualizationMode(NAME_None) , FramesSinceLastDraw(0) , ViewIndex(INDEX_NONE) , ViewFOV(EditorViewportDefs::DefaultPerspectiveFOVAngle) , FOVAngle(EditorViewportDefs::DefaultPerspectiveFOVAngle) , AspectRatio(1.777777f) , bForcingUnlitForNewMap(false) , bWidgetAxisControlledByDrag(false) , bNeedsRedraw(true) , bNeedsLinkedRedraw(false) , bNeedsInvalidateHitProxy(false) , bUsingOrbitCamera(false) , bUseNumpadCameraControl(true) , bDisableInput(false) , bDrawAxes(true) , bDrawAxesGame(false) , bSetListenerPosition(false) , LandscapeLODOverride(-1) , bDrawVertices(false) , bShouldApplyViewModifiers(true) , ModeTools(InModeTools ? InModeTools->AsShared() : TSharedPtr<FEditorModeTools>()) , Widget(new FWidget) , bShowWidget(true) , MouseDeltaTracker(new FMouseDeltaTracker) , bHasMouseMovedSinceClick(false) , CameraController(new FEditorCameraController()) , CameraUserImpulseData(new FCameraControllerUserImpulseData()) , ViewportNavigationHelper(new FViewportClientNavigationHelper()) , TimeForForceRedraw(0.0) , FlightCameraSpeedScale(1.0f) , bUseControllingActorViewInfo(false) , LastMouseX(0) , LastMouseY(0) , CachedMouseX(0) , CachedMouseY(0) , CurrentMousePos(-1, -1) , bIsTracking(false) , bDraggingByHandle(false) , CurrentGestureDragDelta(FVector::ZeroVector) , CurrentGestureRotDelta(FRotator::ZeroRotator) , GestureMoveForwardBackwardImpulse(0.0f) , bForceAudioRealtime(false) , RealTimeUntilFrameNumber(0) , bIsRealtime(false) , bShowStats(false) , bHasAudioFocus(false) , bShouldCheckHitProxy(false) , bUsesDrawHelper(true) , bIsSimulateInEditorViewport(false) , bCameraLock(false) , bIsCameraMoving(false) , bIsCameraMovingOnTick(false) , EditorViewportWidget(InEditorViewportWidget) , ViewportInteraction(NewObject<UTypedElementViewportInteraction>()) , PreviewScene(InPreviewScene) , MovingPreviewLightSavedScreenPos(ForceInitToZero) , MovingPreviewLightTimer(0.0f) , bLockFlightCamera(false) , SceneDPIMode(ESceneDPIMode::EditorDefault) , PerspViewModeIndex(DefaultPerspectiveViewMode) , OrthoViewModeIndex(DefaultOrthoViewMode) , ViewModeParam(-1) , NearPlane(-1.0f) , FarPlane(0.0f) , CachedWorldBounds(ForceInit) , bInGameViewMode(false) , bInVREditViewMode(false) , bShouldInvalidateViewportWidget(false) , DragStartView(nullptr) , DragStartViewFamily(nullptr) , bIsTrackingBeingStopped(false)
589 Вызывает InitViewOptionsArray()
590 Если (!ModeTools)
592   Записывает в ModeTools значение MakeShared<FAssetEditorModeManager>()
595 Объявляет — FSceneInterface* Scene = GetScene();
596 Вызывает ViewState.Allocate(Scene ? Scene->GetFeatureLevel() : GMaxRHIFeatureLevel)
601 Записывает в ViewIndex значение GEditor->AddViewportClients(this)
604 Записывает в RequiredCursorVisibiltyAndAppearance.bSoftwareCursorVisible значение false
605 Записывает в RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible значение true
606 Записывает в RequiredCursorVisibiltyAndAppearance.bDontResetCursor значение false
607 Записывает в RequiredCursorVisibiltyAndAppearance.bOverrideAppearance значение false
608 Записывает в RequiredCursorVisibiltyAndAppearance.RequiredCursor значение EMouseCursor::Default
611 Записывает в DrawHelper.bDrawPivot значение false
612 Записывает в DrawHelper.bDrawWorldBox значение false
613 Записывает в DrawHelper.bDrawKillZ значение false
614 Записывает в DrawHelper.bDrawGrid значение false
615 Записывает в DrawHelper.GridColorAxis значение FColor(160, 160, 160)
616 Записывает в DrawHelper.GridColorMajor значение FColor(144, 144, 144)
617 Записывает в DrawHelper.GridColorMinor значение FColor(128, 128, 128)
618 Записывает в DrawHelper.PerspectiveGridSize значение EditorViewportClient::GridSize
619 Записывает в DrawHelper.NumCells значение DrawHelper.PerspectiveGridSize / ( EditorViewportClient::CellSize * 2 )
622 Записывает в EngineShowFlags.MotionBlur значение 0
624 Вызывает EngineShowFlags.SetSnap(1)
626 Вызывает SetViewMode(IsPerspective() ? PerspViewModeIndex : OrthoViewModeIndex)
628 Вызывает ModeTools->OnEditorModeIDChanged().AddRaw(this, &FEditorViewportClient::OnEditorModeIDChanged)
630 Вызывает FCoreDelegates::StatCheckEnabled.AddRaw(this, &FEditorViewportClient::HandleViewportStatCheckEnabled)
631 Вызывает FCoreDelegates::StatEnabled.AddRaw(this, &FEditorViewportClient::HandleViewportStatEnabled)
632 Вызывает FCoreDelegates::StatDisabled.AddRaw(this, &FEditorViewportClient::HandleViewportStatDisabled)
633 Вызывает FCoreDelegates::StatDisableAll.AddRaw(this, &FEditorViewportClient::HandleViewportStatDisableAll)
635 Вызывает RegisterPrioritizedInputChord(FPrioritizedInputChord(10, InputChordName_CameraLockedToWidget, EModifierKey::Shift))
637 Вызывает RequestUpdateDPIScale()
639 Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().AddRaw(this, &FEditorViewportClient::HandleWindowDPIScaleChanged)
641 Объявляет — double MaxViewLocation = HALF_WORLD_MAX;
642 Если (GetScene() != nullptr && GetScene()->GetWorld() != nullptr)
644   Объявляет — AWorldSettings* WorldSettings = GetScene()->GetWorld()->GetWorldSettings(false);
645   Объявляет — bool bEnableWorldBoundsChecks = WorldSettings ? WorldSettings->bEnableWorldBoundsChecks : true;
646   Если (!bEnableWorldBoundsChecks)
648     Записывает в MaxViewLocation значение UE_DOUBLE_HUGE_DISTANCE
651 Вызывает ViewTransformPerspective.SetMaxLocation(MaxViewLocation)
652 Вызывает ViewTransformOrthographic.SetMaxLocation(MaxViewLocation)
654 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FEditorViewportClient::OnObjectTransacted)
655 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FEditorViewportClient::OnPostLoadMap)
```

<a id="sym-1126093"></a>

## FEditorViewportClient::~FEditorViewportClient

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 658 · function

```
FEditorViewportClient::~FEditorViewportClient()
```

AST · строки 658–698

```
660 Если (ModeTools)
662   Вызывает ModeTools->OnEditorModeIDChanged().RemoveAll(this)
665 Операция — delete Widget
666 Операция — delete MouseDeltaTracker
668 Операция — delete CameraController
669 Записывает в CameraController значение NULL
671 Операция — delete CameraUserImpulseData
672 Записывает в CameraUserImpulseData значение NULL
674 Если (Viewport)
676   Вызывает UE_LOGF(LogEditorViewport, Fatal, "Viewport != nullptr in FEditorViewportClient destructor.")
679 Если (GEditor)
681   Вызывает GEditor->RemoveViewportClients(this)
684 Вызывает FCoreDelegates::StatCheckEnabled.RemoveAll(this)
685 Вызывает FCoreDelegates::StatEnabled.RemoveAll(this)
686 Вызывает FCoreDelegates::StatDisabled.RemoveAll(this)
687 Вызывает FCoreDelegates::StatDisableAll.RemoveAll(this)
689 Если (FSlateApplication::IsInitialized())
691   Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().RemoveAll(this)
694 Вызывает ModeTools.Reset()
696 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
697 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
```

<a id="sym-1126094"></a>

## FEditorViewportClient::FColorChannelMaskParams::FColorChannelMaskParams

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 700 · function

```
FEditorViewportClient::FColorChannelMaskParams::FColorChannelMaskParams()
```

Границы Ctags · строки 700–705

```
704 Пустое тело функции.
```

<a id="sym-1126095"></a>

## FLevelEditorViewportClient::FRealtimeOverride::FRealtimeOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 707 · function

```
FLevelEditorViewportClient::FRealtimeOverride::FRealtimeOverride(bool bInIsRealtime,FText InSystemDisplayName)
```

Границы Ctags · строки 707–711

```
710 Пустое тело функции.
```

<a id="sym-1126096"></a>

## FEditorViewportClient::AddRealtimeOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 713 · function

```
void FEditorViewportClient::AddRealtimeOverride(bool bShouldBeRealtime,FText SystemDisplayName)
```

AST · строки 713–718

```
715 Вызывает RealtimeOverrides.Add(FRealtimeOverride(bShouldBeRealtime, SystemDisplayName))
717 Записывает в bShouldInvalidateViewportWidget значение true
```

<a id="sym-1126097"></a>

## FEditorViewportClient::HasRealtimeOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 720 · function

```
bool FEditorViewportClient::HasRealtimeOverride(FText SystemDisplayName) const
```

AST · строки 720–732

```
722 Объявляет — const FString SystemDisplayString = SystemDisplayName.BuildSourceString();
723 Цикл — for (int32 Index = 0; Index < RealtimeOverrides.Num(); ++Index)
725   Объявляет — const FString RealtimeOverrideSystemDisplayString = RealtimeOverrides[Index].SystemDisplayName.BuildSourceString();
726   Если (RealtimeOverrideSystemDisplayString == SystemDisplayString)
728     Возвращает true
731 Возвращает false
```

<a id="sym-1126098"></a>

## FEditorViewportClient::RemoveRealtimeOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 734 · function

```
bool FEditorViewportClient::RemoveRealtimeOverride(FText SystemDisplayName,bool bCheckMissingOverride)
```

AST · строки 734–756

```
736 Объявляет — bool bRemoved = false;
737 Объявляет — const FString SystemDisplayString = SystemDisplayName.BuildSourceString();
738 Цикл — for (int32 Index = RealtimeOverrides.Num() - 1; Index >= 0; --Index)
740   Объявляет — const FString RealtimeOverrideSystemDisplayString = RealtimeOverrides[Index].SystemDisplayName.BuildSourceString();
741   Если (RealtimeOverrideSystemDisplayString == SystemDisplayString)
743     Вызывает RealtimeOverrides.RemoveAt(Index)
744     Записывает в bRemoved значение true
745     Выходит из ближайшего цикла или switch — break;
748 Вызывает ensureMsgf(!bCheckMissingOverride || bRemoved, TEXT("No realtime override was found with %s"), *SystemDisplayString)
750 Если (bRemoved)
752   Записывает в bShouldInvalidateViewportWidget значение true
755 Возвращает bRemoved
```

<a id="sym-1126099"></a>

## FEditorViewportClient::PopRealtimeOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 758 · function

```
bool FEditorViewportClient::PopRealtimeOverride()
```

AST · строки 758–770

```
760 Если (RealtimeOverrides.Num() > 0)
762   Вызывает RealtimeOverrides.Pop()
764   Записывает в bShouldInvalidateViewportWidget значение true
766   Возвращает true
769 Возвращает false
```

<a id="sym-1126100"></a>

## FEditorViewportClient::ToggleRealtime

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 772 · function

```
bool FEditorViewportClient::ToggleRealtime()
```

AST · строки 772–776

```
774 Вызывает SetRealtime(!bIsRealtime)
775 Возвращает bIsRealtime
```

<a id="sym-1126101"></a>

## FEditorViewportClient::SetRealtime

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 778 · function

```
void FEditorViewportClient::SetRealtime(bool bInRealtime)
```

AST · строки 778–782

```
780 Записывает в bIsRealtime значение bInRealtime
781 Записывает в bShouldInvalidateViewportWidget значение true
```

<a id="sym-1126102"></a>

## FEditorViewportClient::DoRealtimeAndOverridesMatch

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 784 · function

```
bool FEditorViewportClient::DoRealtimeAndOverridesMatch(bool bInValue) const
```

AST · строки 784–787

```
786 Возвращает bIsRealtime == bInValue && (RealtimeOverrides.Num() == 0 || RealtimeOverrides.Last().bIsRealtime == bInValue)
```

<a id="sym-1126103"></a>

## FEditorViewportClient::GetRealtimeOverrideMessage

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 789 · function

```
FText FEditorViewportClient::GetRealtimeOverrideMessage() const
```

AST · строки 789–792

```
791 Возвращает RealtimeOverrides.Num() > 0 ? RealtimeOverrides.Last().SystemDisplayName : FText::GetEmpty()
```

<a id="sym-1126104"></a>

## FEditorViewportClient::SetRealtime

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 794 · function

```
void FEditorViewportClient::SetRealtime(bool bInRealtime,bool bStoreCurrentValue)
```

Передаёт управление SetRealtime с аргументами bInRealtime. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает SetRealtime(bInRealtime)
```

<a id="sym-1126105"></a>

## FEditorViewportClient::RestoreRealtime

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 799 · function

```
void FEditorViewportClient::RestoreRealtime(const bool bAllowDisable)
```

Передаёт управление PopRealtimeOverride без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 799–802

```
801 Вызывает PopRealtimeOverride()
```

<a id="sym-1126106"></a>

## FEditorViewportClient::SaveRealtimeStateToConfig

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 804 · function

```
void FEditorViewportClient::SaveRealtimeStateToConfig(bool & ConfigVar) const
```

Выполняет присваивание ConfigVar из bIsRealtime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 804–808

```
807 Записывает в ConfigVar значение bIsRealtime
```

<a id="sym-1126107"></a>

## FEditorViewportClient::SetShowStats

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 810 · function

```
void FEditorViewportClient::SetShowStats(bool bWantStats)
```

Выполняет присваивание bShowStats из bWantStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 810–813

```
812 Записывает в bShowStats значение bWantStats
```

<a id="sym-1126108"></a>

## FEditorViewportClient::InvalidateViewportWidget

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 815 · function

```
void FEditorViewportClient::InvalidateViewportWidget()
```

AST · строки 815–823

```
817 Если (EditorViewportWidget.IsValid())
820   Вызывает EditorViewportWidget.Pin()->Invalidate()
822 Записывает в bShouldInvalidateViewportWidget значение false
```

<a id="sym-1126109"></a>

## FEditorViewportClient::RedrawRequested

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 825 · function

```
void FEditorViewportClient::RedrawRequested(FViewport * InViewport)
```

Выполняет присваивание bNeedsRedraw из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 825–828

```
827 Записывает в bNeedsRedraw значение true
```

<a id="sym-1126110"></a>

## FEditorViewportClient::RequestInvalidateHitProxy

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 830 · function

```
void FEditorViewportClient::RequestInvalidateHitProxy(FViewport * InViewport)
```

Выполняет присваивание bNeedsInvalidateHitProxy из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 830–833

```
832 Записывает в bNeedsInvalidateHitProxy значение true
```

<a id="sym-1126111"></a>

## FEditorViewportClient::OnEditorModeIDChanged

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 835 · function

```
void FEditorViewportClient::OnEditorModeIDChanged(const FEditorModeID & EditorModeID,bool bIsEntering)
```

AST · строки 835–841

```
837 Если (Viewport)
839   Вызывает RequestInvalidateHitProxy(Viewport)
```

<a id="sym-1126112"></a>

## FEditorViewportClient::GetOrthoUnitsPerPixel

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 843 · function

```
float FEditorViewportClient::GetOrthoUnitsPerPixel(const FViewport * InViewport) const
```

AST · строки 843–849

```
845 Объявляет — const float SizeX = static_cast<float>(InViewport->GetSizeXY().X);
848 Возвращает (GetOrthoZoom() / (SizeX * 15.f)) * ComputeOrthoZoomFactor(SizeX)
```

<a id="sym-1126113"></a>

## FEditorViewportClient::GetForwardVector

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 851 · function

```
FVector FEditorViewportClient::GetForwardVector() const
```

AST · строки 851–874

```
853 Выбор ветви — switch (GetViewportType())
855   Ветка LVT_Perspective
856     Возвращает ViewTransformPerspective.GetRotation().Vector()
857   Ветка LVT_OrthoFreelook
858     Возвращает ViewTransformOrthographic.GetRotation().Vector()
859   Ветка LVT_OrthoTop
860     Возвращает FVector::DownVector
861   Ветка LVT_OrthoBottom
862     Возвращает FVector::UpVector
863   Ветка LVT_OrthoLeft
864     Возвращает FVector::LeftVector
865   Ветка LVT_OrthoRight
866     Возвращает FVector::RightVector
867   Ветка LVT_OrthoFront
868     Возвращает FVector::BackwardVector
869   Ветка LVT_OrthoBack
870     Возвращает FVector::ForwardVector
871   Ветка default
872     Возвращает FVector::Zero()
```

<a id="sym-1126114"></a>

## FEditorViewportClient::SetViewLocationForOrbiting

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 876 · function

```
void FEditorViewportClient::SetViewLocationForOrbiting(const FVector & LookAtPoint,float DistanceToCamera)
```

AST · строки 876–884

```
878 Объявляет — FMatrix Matrix = FTranslationMatrix(-GetViewLocation());
879 Записывает в Matrix значение Matrix * FInverseRotationMatrix(GetViewRotation())
880 Объявляет — FMatrix CamRotMat = Matrix.InverseFast();
881 Объявляет — FVector CamDir = FVector(CamRotMat.M[0][0],CamRotMat.M[0][1],CamRotMat.M[0][2]);
882 Вызывает SetViewLocation( LookAtPoint - DistanceToCamera * CamDir )
883 Вызывает SetLookAtLocation( LookAtPoint )
```

<a id="sym-1126115"></a>

## FEditorViewportClient::SetInitialViewTransform

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 886 · function

```
void FEditorViewportClient::SetInitialViewTransform(ELevelViewportType InViewportType,const FVector & ViewLocation,const FRotator & ViewRotation,float InOrthoZoom)
```

AST · строки 886–902

```
888 Вызывает check(InViewportType < LVT_MAX)
890 Объявляет — const bool bUsingLUFCoordinateSysem = AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward;
892 Объявляет — FViewportCameraTransform& ViewTransform = (InViewportType == LVT_Perspective) ? ViewTransformPerspective : ViewTransformOrthographic;
893 Вызывает ViewTransform.SetLocation(ViewLocation)
894 Вызывает ViewTransform.SetRotation(ViewRotation)
897 Объявляет — const FQuat CameraOrientation = FQuat::MakeFromEuler(ViewRotation.Euler());
898 Объявляет — FVector Direction = CameraOrientation.RotateVector( FVector(1,0,0) );
900 Вызывает ViewTransform.SetLookAt(ViewLocation + Direction * OrbitConstants::IntialLookAtDistance)
901 Вызывает ViewTransform.SetOrthoZoom(InOrthoZoom)
```

<a id="sym-1126116"></a>

## FEditorViewportClient::ToggleOrbitCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 904 · function

```
void FEditorViewportClient::ToggleOrbitCamera(bool bEnableOrbitCamera)
```

AST · строки 904–953

```
906 Если ( bUsingOrbitCamera != bEnableOrbitCamera )
908   Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
910   Записывает в bUsingOrbitCamera значение bEnableOrbitCamera
913   Объявляет — FMatrix OrbitMatrix = ViewTransform.ComputeOrbitMatrix();
914   Записывает в OrbitMatrix значение OrbitMatrix.InverseFast()
916   Если ( !bUsingOrbitCamera )
919     Вызывает ViewTransform.SetRotation(OrbitMatrix.Rotator())
921   Иначе
923     Объявляет — FRotator ViewRotation = ViewTransform.GetRotation();
925     Объявляет — bool bUpsideDown = (ViewRotation.Pitch < -90.0f || ViewRotation.Pitch > 90.0f || FMath::IsNearlyZero(FMath::Abs(ViewRotation.Roll) - 180.f, KINDA_SMALL_NUMBER));
930     Если ( bUpsideDown )
932       Объявляет — FMatrix OrbitViewMatrix = FTranslationMatrix(-ViewTransform.GetLocation());
933       Обновляет OrbitViewMatrix операцией *= с FInverseRotationMatrix(ViewRotation)
934       Обновляет OrbitViewMatrix операцией *= с FRotationMatrix( FRotator(0,90.f,0) )
936       Объявляет — FMatrix RotMat = FTranslationMatrix(-ViewTransform.GetLookAt()) * OrbitViewMatrix;
937       Объявляет — FMatrix RotMatInv = RotMat.InverseFast();
938       Объявляет — FRotator RollVec = RotMatInv.Rotator();
939       Объявляет — FMatrix YawMat = RotMatInv * FInverseRotationMatrix( FRotator(0, 0, -RollVec.Roll));
940       Объявляет — FMatrix YawMatInv = YawMat.InverseFast();
941       Объявляет — FRotator YawVec = YawMat.Rotator();
942       Объявляет — FRotator rotYawInv = YawMatInv.Rotator();
943       Вызывает ViewTransform.SetRotation(FRotator(-RollVec.Roll, YawVec.Yaw, 0))
945     Иначе
947       Вызывает ViewTransform.SetRotation(OrbitMatrix.Rotator())
951   Вызывает ViewTransform.SetLocation(OrbitMatrix.GetOrigin())
```

<a id="sym-1126117"></a>

## FEditorViewportClient::FocusViewportOnBox

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 955 · function

```
void FEditorViewportClient::FocusViewportOnBox(const FBox & BoundingBox,bool bInstant)
```

AST · строки 955–1070

```
957 Если (!Viewport)
959   Завершает вызов без значения
962 Объявляет — const FVector Position = BoundingBox.GetCenter();
963 Объявляет — float Radius = FMath::Max<FVector::FReal>(BoundingBox.GetExtent().Size(), MinimumFocusRadius);
965 Объявляет — float AspectToUse = AspectRatio;
966 Объявляет — const FIntPoint ViewportSize = Viewport->GetSizeXY();
967 Если (!bUseControllingActorViewInfo && ViewportSize.X > 0 && ViewportSize.Y > 0)
969   Записывает в AspectToUse значение Viewport->GetDesiredAspectRatio()
972 Вызывает CameraController->ResetVelocity()
974 Объявляет — const bool bEnable = false;
975 Вызывает ToggleOrbitCamera(bEnable)
978 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
980 Если (!IsOrtho())
987   Если (AspectToUse > 1.0f)
989     Обновляет Radius операцией *= с AspectToUse
999   Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians(ViewFOV / 2.0f);
1000   Объявляет — const float DistanceFromSphere = Radius / FMath::Tan(HalfFOVRadians);
1001   Объявляет — FVector CameraOffsetVector = ViewTransform.GetRotation().Vector() * -DistanceFromSphere;
1003   Вызывает ViewTransform.SetLookAt(Position)
1004   Вызывает ViewTransform.TransitionToLocation(Position + CameraOffsetVector, EditorViewportWidget, bInstant)
1007 Иначе
1009   Объявляет — const FVector StartingLocation = ViewTransform.GetLocation();
1010   Объявляет — const FVector Forward = GetForwardVector();
1013   Объявляет — const FVector LocationDelta = Position - StartingLocation;
1014   Объявляет — const FVector ForwardLocationDelta = LocationDelta.ProjectOnToNormal(Forward);
1015   Вызывает ViewTransform.SetLocation(StartingLocation + ForwardLocationDelta)
1018   Объявляет — const double ForwardDelta = ForwardLocationDelta.Dot(Forward);
1020   Если (OrthographicNearPlane.IsSet())
1022     Записывает в OrthographicNearPlane значение OrthographicNearPlane.GetValue() - ForwardDelta
1025   Если (OrthographicFarPlane.IsSet())
1027     Записывает в OrthographicFarPlane значение OrthographicFarPlane.GetValue() - ForwardDelta
1030   Если (GetClipToSelectionOnFocus())
1033     Записывает в OrthographicNearPlane значение -Radius
1036     Если (OrthographicFarPlane.IsSet())
1038       Записывает в OrthographicFarPlane значение FMath::Max(OrthographicFarPlane.GetValue(), Radius)
1044   Вызывает ViewTransform.TransitionToLocation(Position, EditorViewportWidget, bInstant)
1046   Если (!(Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl)))
1053     Объявляет — float NewOrthoZoom = DEFAULT_ORTHOZOOM;
1055     Если (ViewportSize.X > 0 && ViewportSize.Y > 0)
1057       Объявляет — uint32 MinAxisSize = (AspectToUse > 1.0f) ? ViewportSize.Y : ViewportSize.X;
1058       Объявляет — float Zoom = Radius / (MinAxisSize / 2.0f);
1059       Записывает в NewOrthoZoom значение Zoom * (MinAxisSize * 15.0f)
1062     Записывает в NewOrthoZoom значение FMath::Clamp<float>(NewOrthoZoom, GetMinimumOrthoZoom(), MAX_ORTHOZOOM)
1063     Вызывает ViewTransform.SetOrthoZoom(NewOrthoZoom)
1069 Вызывает Invalidate()
```

<a id="sym-1126118"></a>

## FEditorViewportClient::SetClipToSelectionOnFocus

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1072 · function

```
void FEditorViewportClient::SetClipToSelectionOnFocus(bool bInClipToSelection)
```

Выполняет присваивание bClipToSelectionOnFocus из bInClipToSelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1072–1075

```
1074 Записывает в bClipToSelectionOnFocus значение bInClipToSelection
```

<a id="sym-1126119"></a>

## FEditorViewportClient::CenterViewportAtPoint

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1077 · function

```
void FEditorViewportClient::CenterViewportAtPoint(const FVector & NewLookAt,bool bInstant)
```

AST · строки 1077–1095

```
1079 Объявляет — const bool bEnable = false;
1080 Вызывает ToggleOrbitCamera(bEnable)
1082 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
1083 Объявляет — FQuat Rotation(ViewTransform.GetRotation());
1084 Объявляет — FVector LookatVec = ViewTransform.GetLookAt() - ViewTransform.GetLocation();
1086 Объявляет — double LookatDist = FVector::DotProduct(Rotation.GetForwardVector(), LookatVec);
1087 Объявляет — FVector NewLocation = NewLookAt - LookatDist * Rotation.GetForwardVector();
1090 Вызывает ViewTransform.SetLookAt(NewLookAt)
1091 Вызывает ViewTransform.TransitionToLocation(NewLocation, EditorViewportWidget, bInstant)
1094 Вызывает Invalidate()
```

<a id="sym-1126120"></a>

## FEditorViewportClient::CalcSceneView

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1101 · function

```
FSceneView * FEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

AST с фрагментами · строки 1101–1654

```
1103 Объявляет — const bool bStereoRendering = StereoViewIndex != INDEX_NONE;
1105 Объявляет — FSceneViewInitOptions ViewInitOptions;
1107 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
1108 Объявляет — const ELevelViewportType EffectiveViewportType = GetViewportType();
1111 Объявляет — FEditorViewportViewModifierParams ViewModifierParams;
1113 Записывает в ViewModifierParams.ViewportClient значение this
1114 Записывает в ViewModifierParams.ViewInfo.Location значение ViewTransform.GetLocation()
1115 Записывает в ViewModifierParams.ViewInfo.Rotation значение ViewTransform.GetRotation()
1117 Если (bUseControllingActorViewInfo)
1119   Записывает в ViewModifierParams.ViewInfo.FOV значение ControllingActorViewInfo.FOV
1121 Иначе
1123   Записывает в ViewModifierParams.ViewInfo.FOV значение ViewFOV
1126 Если (bShouldApplyViewModifiers)
1128   Вызывает ViewModifiers.Broadcast(ViewModifierParams)
1131 Объявляет — const FVector ModifiedViewLocation = ViewModifierParams.ViewInfo.Location;
1132 Объявляет — FRotator ModifiedViewRotation = ViewModifierParams.ViewInfo.Rotation;
1133 Объявляет — const float ModifiedViewFOV = ViewModifierParams.ViewInfo.FOV;
1134 Если (bUseControllingActorViewInfo)
1136   Записывает в ControllingActorViewInfo.Location значение ViewModifierParams.ViewInfo.Location
1137   Записывает в ControllingActorViewInfo.Rotation значение ViewModifierParams.ViewInfo.Rotation
1138   Записывает в ControllingActorViewInfo.FOV значение ViewModifierParams.ViewInfo.FOV
1141 Записывает в ViewInitOptions.ViewOrigin значение ModifiedViewLocation
1145 Если ( bStereoRendering && GEngine->XRSystem.IsValid() && GEngine->XRSystem->IsHeadTrackingAllowed() )
1147   Объявляет — FQuat CurrentHmdOrientation;
1148   Объявляет — FVector CurrentHmdPosition;
1149   Вызывает GEngine->XRSystem->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, CurrentHmdOrientation, CurrentHmdPosition )
1151   Объявляет — const FQuat VisualRotation = ModifiedViewRotation.Quaternion() * CurrentHmdOrientation;
1152   Записывает в ModifiedViewRotation значение VisualRotation.Rotator()
1153   Вызывает ModifiedViewRotation.Normalize()
1156 Объявляет — FIntPoint ViewportSize = Viewport->GetSizeXY();
1157 Записывает в ViewportSize.X значение FMath::Max(ViewportSize.X, 1)
1158 Записывает в ViewportSize.Y значение FMath::Max(ViewportSize.Y, 1)
1159 Объявляет — FIntPoint ViewportOffset(0, 0);
1162 Если (ViewportSize.X > 50 && ViewportSize.Y > 50)
1164   Объявляет — int32 Value = CVarEditorViewportTest.GetValueOnGameThread();
1166   Если (Value)
1168     Объявляет — int InsetX = ViewportSize.X / 4;
1169     Объявляет — int InsetY = ViewportSize.Y / 4;
1172     Выбор ветви — switch (Value)
1174       Ветка 1
1174         Обновляет ViewportOffset.X операцией += с InsetX
1174         Обновляет ViewportOffset.Y операцией += с InsetY
1174         Обновляет ViewportSize.X операцией -= с InsetX * 2
1174         Обновляет ViewportSize.Y операцией -= с InsetY * 2
1174         Выходит из ближайшего цикла или switch — break;
1175       Ветка 2
1175         Обновляет ViewportOffset.Y операцией += с InsetY
1175         Обновляет ViewportSize.Y операцией -= с InsetY * 2
1175         Выходит из ближайшего цикла или switch — break;
1176       Ветка 3
1176         Обновляет ViewportOffset.X операцией += с InsetX
1176         Обновляет ViewportSize.X операцией -= с InsetX * 2
1176         Выходит из ближайшего цикла или switch — break;
1177       Ветка 4
1177         Обновляет ViewportSize.X операцией /= с 2
1177         Обновляет ViewportSize.Y операцией /= с 2
1177         Выходит из ближайшего цикла или switch — break;
1178       Ветка 5
1178         Обновляет ViewportSize.X операцией /= с 2
1178         Обновляет ViewportSize.Y операцией /= с 2
1178         Обновляет ViewportOffset.X операцией += с ViewportSize.X
1178         Выходит из ближайшего цикла или switch — break;
1179       Ветка 6
1179         Обновляет ViewportSize.X операцией /= с 2
1179         Обновляет ViewportSize.Y операцией /= с 2
1179         Обновляет ViewportOffset.Y операцией += с ViewportSize.Y
1179         Выходит из ближайшего цикла или switch — break;
1180       Ветка 7
1180         Обновляет ViewportSize.X операцией /= с 2
1180         Обновляет ViewportSize.Y операцией /= с 2
1180         Обновляет ViewportOffset.X операцией += с ViewportSize.X
1180         Обновляет ViewportOffset.Y операцией += с ViewportSize.Y
1180         Выходит из ближайшего цикла или switch — break;
1185 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(ViewportOffset, ViewportOffset + ViewportSize))
1188 Записывает в TimeForForceRedraw значение 0.0
1190 Объявляет — bool bConstrainAspectRatio = bUseControllingActorViewInfo && ControllingActorViewInfo.bConstrainAspectRatio;
1191 Если (GEditor != nullptr && GEditor->IsPreviewPlatformActive() && GEditor->GetAllowConstrainedAspectRatioInPreview())
1193   Объявляет — float PlatformAspectRatio = GEditor->PreviewPlatform.GetConstrainedAspectRatio();
1194   Если (GEditor->GetFlipConstrainedAspectRatioInPreview() && PlatformAspectRatio != 0.f)
1196     Записывает в PlatformAspectRatio значение 1 / PlatformAspectRatio
1198   Вызывает FSlateApplication::Get().OnConstrainedAspectRatioChanged.Broadcast(PlatformAspectRatio)
1200 Иначе
1202   Вызывает FSlateApplication::Get().OnConstrainedAspectRatioChanged.Broadcast(0.f)
1205 Объявляет — EAspectRatioAxisConstraint AspectRatioAxisConstraint = GetDefault<ULevelEditorViewportSettings>()->AspectRatioAxisConstraint;
1206 Если (bUseControllingActorViewInfo && ControllingActorAspectRatioAxisConstraint.IsSet())
1208   Записывает в AspectRatioAxisConstraint значение ControllingActorAspectRatioAxisConstraint.GetValue()
1211 Объявляет — AWorldSettings* WorldSettings = nullptr;
1212 Если ( GetScene() != nullptr && GetScene()->GetWorld() != nullptr )
1214   Записывает в WorldSettings значение GetScene()->GetWorld()->GetWorldSettings()
1216 Если ( WorldSettings != nullptr )
1218   Записывает в ViewInitOptions.WorldToMetersScale значение WorldSettings->WorldToMeters
1221 Если (bUseControllingActorViewInfo)
1224   Записывает в ViewInitOptions.ViewRotationMatrix значение CalcViewRotationMatrixForControllingActorView(ModifiedViewRotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
1230   Вызывает FMinimalViewInfo::CalculateProjectionMatrixGivenView(ControllingActorViewInfo, AspectRatioAxisConstraint, Viewport, /*inout*/ ViewInitOptions)
1232 Иначе
1235   Если (EffectiveViewportType == LVT_Perspective)
1239     Если ( bStereoRendering )
1241       Объявляет — int32 X = 0;
1242       Объявляет — int32 Y = 0;
1243       Объявляет — uint32 SizeX = ViewportSize.X;
1244       Объявляет — uint32 SizeY = ViewportSize.Y;
1245       Вызывает GEngine->StereoRenderingDevice->AdjustViewRect( StereoViewIndex, X, Y, SizeX, SizeY )
1246       Объявляет — const FIntRect StereoViewRect = FIntRect( X, Y, X + SizeX, Y + SizeY );
1247       Вызывает ViewInitOptions.SetViewRectangle( StereoViewRect )
1249       Вызывает GEngine->StereoRenderingDevice->CalculateStereoViewOffset( StereoViewIndex, ModifiedViewRotation, ViewInitOptions.WorldToMetersScale, ViewInitOptions.ViewOrigin )
1253     Записывает в ViewInitOptions.ViewRotationMatrix значение CalcViewRotationMatrix(ModifiedViewRotation)
1256     Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
1262     Если ( bStereoRendering )
1266       Записывает в ViewInitOptions.ProjectionMatrix значение GEngine->StereoRenderingDevice->GetStereoProjectionMatrix(StereoViewIndex)
1267       Записывает в ViewInitOptions.StereoPass значение GEngine->StereoRenderingDevice->GetViewPassForIndex(bStereoRendering, StereoViewIndex)
1269     Иначе
1271       Объявляет — const float MinZ = GetNearClipPlane();
1272       Объявляет — const float MaxZ = MinZ;
1274       Если (bConstrainAspectRatio)
1277         Объявляет — const float MatrixFOV = FMath::Max(0.001f, ModifiedViewFOV) * (float)PI / 360.0f;
1279         Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix( MatrixFOV, MatrixFOV, 1.0f, AspectRatio, MinZ, MaxZ )
1288       Иначе
1290         Объявляет — float XAxisMultiplier;
1291         Объявляет — float YAxisMultiplier;
1293         Объявляет — const bool bMaintainXFOV = (((ViewportSize.X > ViewportSize.Y) && (AspectRatioAxisConstraint == AspectRatio_MajorAxisFOV)) || (AspectRatioAxisConstraint == AspectRatio_MaintainXFOV));
1295         Если (bMaintainXFOV)
1298           Записывает в XAxisMultiplier значение 1.0f
1299           Записывает в YAxisMultiplier значение ViewportSize.X / (float)ViewportSize.Y
1301         Иначе
1304           Записывает в XAxisMultiplier значение ViewportSize.Y / (float)ViewportSize.X
1305           Записывает в YAxisMultiplier значение 1.0f
1310         Объявляет — float MatrixFOV;
1311         Если (!bMaintainXFOV && AspectRatio != 0.f)
1313           Объявляет — const float HalfXFOV = FMath::DegreesToRadians(FMath::Max(0.001f, ModifiedViewFOV) / 2.f);
1314           Объявляет — const float HalfYFOV = FMath::Atan(FMath::Tan(HalfXFOV) / AspectRatio);
1315           Записывает в MatrixFOV значение HalfYFOV
1317         Иначе
1319           Записывает в MatrixFOV значение FMath::Max(0.001f, ModifiedViewFOV) * (float)UE_PI / 360.0f
1322         Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix( MatrixFOV, MatrixFOV, XAxisMultiplier, YAxisMultiplier, MinZ, MaxZ )
1333   Иначе
1336     Объявляет — const float Zoom = GetOrthoUnitsPerPixel(Viewport);
1337     Объявляет — float OrthoWidth = FMath::Clamp(Zoom * ViewportSize.X/2.0f, 0.0f, UE_LARGE_HALF_WORLD_MAX);
1338     Объявляет — float OrthoHeight = FMath::Clamp(Zoom * ViewportSize.Y/2.0f, 0.0f, UE_LARGE_HALF_WORLD_MAX);
1341     Если (EffectiveViewportType == LVT_OrthoXY)
1343       Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(0, -1, 0, 0), FPlane(-1, 0, 0, 0), FPlane(0, 0, -1, 0), FPlane(0, 0, 0, 1))
1349     Иначе
1349       Если (EffectiveViewportType == LVT_OrthoXZ)
1351         Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 0, -1, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
1357       Иначе
1357         Если (EffectiveViewportType == LVT_OrthoYZ)
1359           Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
1365         Иначе
1365           Если (EffectiveViewportType == LVT_OrthoNegativeXY)
1367             Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(0, -1, 0, 0), FPlane(1, 0, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1))
1373           Иначе
1373             Если (EffectiveViewportType == LVT_OrthoNegativeXZ)
1375               Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(-1, 0, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
1381             Иначе
1381               Если (EffectiveViewportType == LVT_OrthoNegativeYZ)
1383                 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(0, 0, -1, 0), FPlane(-1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
1389               Иначе
1389                 Если (EffectiveViewportType == LVT_OrthoFreelook)
1391                   Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
1397                 Иначе
1400                   Вызывает check(false)
1403     Объявляет — FMatrix::FReal ZScale = 0.5f / UE_OLD_WORLD_MAX;
1404     Объявляет — FMatrix::FReal ZOffset = UE_OLD_WORLD_MAX;
1407     Объявляет — bool bShouldCalculateDepthRange = ViewFamily->ViewMode > VMI_Unlit;
1409     Объявляет — FMinimalViewInfo CalculatePlanesViewInfo;
1410     Записывает в CalculatePlanesViewInfo.Rotation значение ViewInitOptions.ViewRotationMatrix.Rotator()
1411     Записывает в CalculatePlanesViewInfo.AspectRatio значение AspectRatio
1412     Записывает в CalculatePlanesViewInfo.bConstrainAspectRatio значение false
1413     Записывает в CalculatePlanesViewInfo.ProjectionMode значение ECameraProjectionMode::Orthographic
1414     Записывает в CalculatePlanesViewInfo.OrthoWidth значение OrthoWidth
1415     Записывает в CalculatePlanesViewInfo.bAutoCalculateOrthoPlanes значение bShouldCalculateDepthRange
1416     Записывает в CalculatePlanesViewInfo.AutoPlaneShift значение 0.0f
1417     Записывает в CalculatePlanesViewInfo.bUpdateOrthoPlanes значение bShouldCalculateDepthRange
1419     Записывает в CalculatePlanesViewInfo.bUseCameraHeightAsViewTarget значение false
1420     Записывает в CalculatePlanesViewInfo.OrthoNearClipPlane значение -UE_OLD_WORLD_MAX
1421     Записывает в CalculatePlanesViewInfo.OrthoFarClipPlane значение UE_OLD_WORLD_MAX
1423     Объявляет — SDepthBar::FDepthSpace DepthSpace(GetViewLocation(), GetForwardVector(), GetWorldBounds());
1425     Если (OrthographicNearPlane.IsSet())
1427       Записывает в CalculatePlanesViewInfo.OrthoNearClipPlane значение OrthographicNearPlane.GetValue()
1429     Иначе
1429       Если (!bShouldCalculateDepthRange)
1431         Записывает в CalculatePlanesViewInfo.OrthoNearClipPlane значение DepthSpace.GetAlignedMin()
1434     Если (OrthographicFarPlane.IsSet())
1436       Записывает в CalculatePlanesViewInfo.OrthoFarClipPlane значение OrthographicFarPlane.GetValue()
1438     Иначе
1438       Если (!bShouldCalculateDepthRange)
1440         Записывает в CalculatePlanesViewInfo.OrthoFarClipPlane значение DepthSpace.GetAlignedMax()
1443     Вызывает ViewInitOptions.UpdateOrthoPlanes(CalculatePlanesViewInfo)
1444     Объявляет — const float Denominator = CalculatePlanesViewInfo.OrthoFarClipPlane - CalculatePlanesViewInfo.OrthoNearClipPlane;
1445     Если (Denominator > 0.0f)
1447       Записывает в ZScale значение 1.0f / Denominator
1448       Записывает в ZOffset значение -CalculatePlanesViewInfo.OrthoNearClipPlane
1451     Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZOrthoMatrix( OrthoWidth, OrthoHeight, ZScale, ZOffset )
1461     Если (CVarEditorDisableFogInOrthoDebugViews->GetBool())
1463       Вызывает ViewFamily->EngineShowFlags.SetFog(false)
1465   Операция — ;
1467   Если (bConstrainAspectRatio)
1469     Вызывает ViewInitOptions.SetConstrainedViewRectangle(Viewport->CalculateViewExtents(AspectRatio, ViewInitOptions.GetViewRect()))
1473 Если (!ViewInitOptions.IsValidViewRectangle())
1476   Вызывает ViewInitOptions.SetViewRectangle(FIntRect(0, 0, 1, 1))
1480 Объявляет — const int32 ViewStateIndex = (StereoViewIndex != INDEX_NONE) ? StereoViewIndex : 0;
1481 Если (bStereoRendering)
1483   Если (StereoViewStates.Num() <= ViewStateIndex)
1485     Вызывает StereoViewStates.SetNum(ViewStateIndex + 1)
1488   Если (StereoViewStates[ViewStateIndex].GetReference() == nullptr)
1490     Объявляет — FSceneInterface* Scene = GetScene();
1491     Вызывает StereoViewStates[ViewStateIndex].Allocate(Scene ? Scene->GetFeatureLevel() : GMaxRHIFeatureLevel)
1495 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
1496 Записывает в ViewInitOptions.SceneViewStateInterface значение ( (ViewStateIndex == 0) ? ViewState.GetReference() : StereoViewStates[ViewStateIndex].GetReference() )
1497 Записывает в ViewInitOptions.StereoViewIndex значение StereoViewIndex
1499 Если (CVarEditorViewGPUMirrorTest.GetValueOnGameThread())
1501   Объявляет — static TPimplPtr<FSceneViewStateSystemMemoryMirror> Mirror;
1502   Если (!Mirror)
1504     Записывает в Mirror значение FSceneViewStateInterface::SystemMemoryMirrorAllocate()
1506   Вызывает ViewInitOptions.SceneViewStateInterface->SystemMemoryMirrorBackup(Mirror.Get())
1507   Вызывает ViewInitOptions.SceneViewStateInterface->SystemMemoryMirrorRestore(Mirror.Get())
1510 Записывает в ViewInitOptions.ViewElementDrawer значение this
1512 Записывает в ViewInitOptions.BackgroundColor значение GetBackgroundColor()
1514 Операция — ViewInitOptions.EditorViewBitflag = (uint64)1 << ViewIndex, // send the bit for this view - each actor will check it's visibility bits against this ViewInitOptions.FOV = ModifiedViewFOV
1517 Если (bUseControllingActorViewInfo)
1519   Записывает в ViewInitOptions.bUseFieldOfViewForLOD значение ControllingActorViewInfo.bUseFieldOfViewForLOD
1520   Записывает в ViewInitOptions.FOV значение ControllingActorViewInfo.FOV
1521   Записывает в ViewInitOptions.FirstPersonParams значение FFirstPersonParameters(ControllingActorViewInfo.CalculateFirstPersonFOVCorrectionFactor(), ControllingActorViewInfo.FirstPersonScale, ControllingActorViewInfo.bUseFirstPersonParameters)
1522   Записывает в ViewInitOptions.OverscanResolutionFraction значение ControllingActorViewInfo.OverscanResolutionFraction
1523   Записывает в ViewInitOptions.CropFraction значение ControllingActorViewInfo.CropFraction
1524   Записывает в ViewInitOptions.AsymmetricCropFraction значение ControllingActorViewInfo.AsymmetricCropFraction
1527 Записывает в ViewInitOptions.OverrideFarClippingPlaneDistance значение FarPlane
1528 Записывает в ViewInitOptions.CursorPos значение CurrentMousePos
1530 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1532   Объявляет — static const auto CVarVSync = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Test.ConstrainedView"));
1533   Объявляет — int32 Value = CVarVSync->GetValueOnGameThread();
1535   Если (Value)
1537     Объявляет — const FIntRect& ViewRect = ViewInitOptions.GetViewRect();
1538     Объявляет — FIntRect ConstrainedViewRect = ViewInitOptions.GetConstrainedViewRect();
1540     Объявляет — int InsetX = ConstrainedViewRect.Width() / 4;
1541     Объявляет — int InsetY = ConstrainedViewRect.Height() / 4;
1544     Выбор ветви — switch (Value)
1546       Ветка 1
1547         Обновляет ConstrainedViewRect.Min.X операцией += с InsetX
1548         Обновляет ConstrainedViewRect.Min.Y операцией += с InsetY
1549         Обновляет ConstrainedViewRect.Max.X операцией -= с InsetX
1550         Обновляет ConstrainedViewRect.Max.Y операцией -= с InsetY
1551         Выходит из ближайшего цикла или switch — break;
1553       Ветка 2
1554         Обновляет ConstrainedViewRect.Min.Y операцией += с InsetY
1555         Обновляет ConstrainedViewRect.Max.Y операцией -= с InsetY
1556         Выходит из ближайшего цикла или switch — break;
1558       Ветка 3
1559         Обновляет ConstrainedViewRect.Min.X операцией += с InsetX
1560         Обновляет ConstrainedViewRect.Max.X операцией -= с InsetX
1561         Выходит из ближайшего цикла или switch — break;
1563       Ветка 4
1564         Обновляет ConstrainedViewRect.Max.X операцией -= с 2 * InsetX
1565         Обновляет ConstrainedViewRect.Max.Y операцией -= с 2 * InsetY
1566         Выходит из ближайшего цикла или switch — break;
1568       Ветка 5
1569         Обновляет ConstrainedViewRect.Min.X операцией += с 2 * InsetX
1570         Обновляет ConstrainedViewRect.Max.Y операцией -= с 2 * InsetY
1571         Выходит из ближайшего цикла или switch — break;
1573       Ветка 6
1574         Обновляет ConstrainedViewRect.Max.X операцией -= с 2 * InsetX
1575         Обновляет ConstrainedViewRect.Min.Y операцией += с 2 * InsetY
1576         Выходит из ближайшего цикла или switch — break;
1578       Ветка 7
1579         Обновляет ConstrainedViewRect.Min.X операцией += с 2 * InsetX
1580         Обновляет ConstrainedViewRect.Min.Y операцией += с 2 * InsetY
1581         Выходит из ближайшего цикла или switch — break;
1584     Вызывает ViewInitOptions.SetConstrainedViewRectangle(ConstrainedViewRect)
1589 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
1591 Записывает в View->ViewLocation значение ModifiedViewLocation
1592 Записывает в View->ViewRotation значение ModifiedViewRotation
1594 Записывает в View->SubduedSelectionOutlineColor значение GEngine->GetSubduedSelectionOutlineColor()
1595 Объявляет — const UEditorStyleSettings* EditorStyle = GetDefault<UEditorStyleSettings>();
1596 Вызывает check(View->AdditionalSelectionOutlineColors.Num() <= UE_ARRAY_COUNT(EditorStyle->AdditionalSelectionColors))
1597 Цикл — for (int OutlineColorIndex = 0; OutlineColorIndex < View->AdditionalSelectionOutlineColors.Num(); ++OutlineColorIndex)
1599   Записывает в View->AdditionalSelectionOutlineColors[OutlineColorIndex] значение EditorStyle->AdditionalSelectionColors[OutlineColorIndex]
1602 Записывает в View->CompositePrimitiveParams.OccludedDitheringPatternSize значение EditorStyle->OccludedDitheringPatternSize
1603 Записывает в View->CompositePrimitiveParams.OccludedDithering значение EditorStyle->OccludedDithering
1604 Записывает в View->CompositePrimitiveParams.OccludedBrightness значение EditorStyle->OccludedBrightness
1606 Объявляет — int32 FamilyIndex = ViewFamily->Views.Add(View);
1607 Вызывает check(FamilyIndex == View->StereoViewIndex || View->StereoViewIndex == INDEX_NONE)
1609 Вызывает View->StartFinalPostprocessSettings( View->ViewLocation )
1611 Если (bUseControllingActorViewInfo)
1614   Записывает в View->PreviousViewTransform значение ControllingActorViewInfo.PreviousViewTransform
1615   Вызывает View->OverridePostProcessSettings(ControllingActorViewInfo.PostProcessSettings, ControllingActorViewInfo.PostProcessBlendWeight)
1617   Цикл — for (int32 ExtraPPBlendIdx = 0; ExtraPPBlendIdx < ControllingActorExtraPostProcessBlends.Num(); ++ExtraPPBlendIdx)
1619     Объявляет — FPostProcessSettings const& PPSettings = ControllingActorExtraPostProcessBlends[ExtraPPBlendIdx];
1620     Объявляет — float const Weight = ControllingActorExtraPostProcessBlendWeights[ExtraPPBlendIdx];
1621     Вызывает View->OverridePostProcessSettings(PPSettings, Weight)
1624 Иначе
1626   Вызывает OverridePostProcessSettings(*View)
1629 Если (ViewModifierParams.ViewInfo.PostProcessBlendWeight > 0.f)
1631   Вызывает View->OverridePostProcessSettings(ViewModifierParams.ViewInfo.PostProcessSettings, ViewModifierParams.ViewInfo.PostProcessBlendWeight)
1633 Объявляет — const int32 PPNum = FMath::Min(ViewModifierParams.PostProcessSettings.Num(), ViewModifierParams.PostProcessBlendWeights.Num());
1634 Цикл — for (int32 PPIndex = 0; PPIndex < PPNum; ++PPIndex)
1636   Объявляет — const FPostProcessSettings& PPSettings = ViewModifierParams.PostProcessSettings[PPIndex];
1637   Объявляет — const float PPWeight = ViewModifierParams.PostProcessBlendWeights[PPIndex];
1638   Вызывает View->OverridePostProcessSettings(PPSettings, PPWeight)
1641 Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
1643 Если (RenderViewportFeedback && (StereoViewIndex == INDEX_NONE || StereoViewIndex == 0))
1645   Записывает в View->ViewportFeedback значение RenderViewportFeedback->MakeCollector()
1648 Цикл — for (int ViewExt = 0; ViewExt < ViewFamily->ViewExtensions.Num(); ViewExt++)
1650   Вызывает ViewFamily->ViewExtensions[ViewExt]->SetupView(*ViewFamily, *View)
1653 Возвращает View
```

<a id="sym-1126121"></a>

## FEditorViewportClient::ReceivedFocus

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1656 · function

```
void FEditorViewportClient::ReceivedFocus(FViewport * InViewport)
```

AST · строки 1656–1667

```
1659 Вызывает UpdateRequiredCursorVisibility()
1660 Вызывает ApplyRequiredCursorVisibility( true )
1663 Вызывает SetRequiredCursorOverride(false, EMouseCursor::Default)
1664 Вызывает FSlateApplication::Get().QueryCursor()
1666 Вызывает ModeTools->ReceivedFocus(this, Viewport)
```

<a id="sym-1126122"></a>

## FEditorViewportClient::LostFocus

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1669 · function

```
void FEditorViewportClient::LostFocus(FViewport * InViewport)
```

AST · строки 1669–1673

```
1671 Вызывает StopTracking()
1672 Вызывает ModeTools->LostFocus(this, Viewport)
```

<a id="sym-1126123"></a>

## FEditorViewportClient::Tick

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1675 · function

```
void FEditorViewportClient::Tick(float DeltaTime)
```

AST · строки 1675–1808

```
1677 Вызывает SCOPED_NAMED_EVENT(FEditorViewportClient_Tick, FColor::Red)
1679 Если (!CachedWorldBounds.IsValid)
1681   Если (UWorld* World = GetWorld(); World && !World->IsGameWorld())
1683     Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
1685       Записывает в CachedWorldBounds значение WorldPartition->GetEditorWorldBounds()
1687     Иначе
1689       Записывает в CachedWorldBounds значение FBox(ForceInitToZero)
1691       Цикл — for (int32 LevelIndex = 0; LevelIndex < World->GetNumLevels(); ++LevelIndex)
1693         Если (ULevel* Level = World->GetLevel(LevelIndex))
1695           Если (ALevelBounds* LevelBounds = Level->LevelBoundsActor.Get())
1697             Обновляет CachedWorldBounds операцией += с LevelBounds->GetComponentsBoundingBox()
1699           Иначе
1701             Обновляет CachedWorldBounds операцией += с ALevelBounds::CalculateLevelBounds(Level)
1709 Вызывает ConditionalCheckHoveredHitProxy()
1711 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
1712 Объявляет — const bool bIsAnimating = ViewTransform.UpdateTransition();
1713 Если (bIsAnimating && GetViewportType() == LVT_Perspective)
1715   Вызывает PerspectiveCameraMoved()
1718 Если ( bIsTracking )
1720   Вызывает FEditorViewportStats::BeginFrame()
1723 Если ( !bIsAnimating )
1725   Записывает в bIsCameraMovingOnTick значение bIsCameraMoving
1728   Вызывает UpdateCameraMovement( DeltaTime )
1730   Если (ModeTools && ModeTools->UsesViewportITF())
1732     Вызывает ConsumeExternalCameraMovement()
1734   Иначе
1736     Вызывает UpdateMouseDelta()
1739   Вызывает UpdateGestureDelta()
1741   Вызывает EndCameraMovement()
1744 Объявляет — const bool bStereoRendering = GEngine->XRSystem.IsValid() && GEngine->IsStereoscopic3D( Viewport );
1745 Если ( bStereoRendering )
1748   Если ( GEngine->XRSystem->IsHeadTrackingAllowed() )
1750     Объявляет — auto XRCamera = GEngine->XRSystem->GetXRCamera();
1751     Если (XRCamera.IsValid())
1753       Объявляет — FQuat PlayerOrientation = GetViewRotation().Quaternion();
1754       Объявляет — FVector PlayerLocation = GetViewLocation();
1755       Вызывает XRCamera->UseImplicitHMDPosition(false)
1756       Вызывает XRCamera->UpdatePlayerCamera(PlayerOrientation, PlayerLocation, DeltaTime)
1761 Если ( bIsTracking )
1766   Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton) ? true : false;
1767   Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton) ? true : false;
1768   Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton) ? true : false;
1769   Объявляет — const bool bMouseButtonDown = ( LeftMouseButtonDown || MiddleMouseButtonDown || RightMouseButtonDown );
1771   Объявляет — const bool AltDown = IsAltPressed();
1772   Объявляет — const bool ShiftDown = IsShiftPressed();
1773   Объявляет — const bool ControlDown = IsCtrlPressed();
1774   Объявляет — const bool bModifierDown = AltDown || ShiftDown || ControlDown;
1775   Если ( bMouseButtonDown || bModifierDown )
1777     Вызывает FEditorViewportStats::NoOpUsing()
1780   Вызывает FEditorViewportStats::EndFrame()
1784 Если ( bIsAnimating || ( TimeForForceRedraw != 0.0 && FPlatformTime::Seconds() > TimeForForceRedraw ) )
1786   Вызывает Invalidate()
1790 Если (MovingPreviewLightTimer > 0.0f)
1792   Записывает в MovingPreviewLightTimer значение FMath::Max(MovingPreviewLightTimer - DeltaTime, 0.0f)
1794   Если (MovingPreviewLightTimer == 0.0f)
1796     Вызывает Invalidate()
1801 Если (bShouldInvalidateViewportWidget)
1803   Вызывает InvalidateViewportWidget()
1807 Вызывает ModeTools->Tick(this, DeltaTime)
```

<a id="sym-1126124"></a>

## GetFilteredDelta

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1819 · function

```
float GetFilteredDelta(const float DefaultDelta,const uint32 DeadZoneType,const float StandardDeadZoneSize)
```

AST · строки 1819–1835

```
1821 Если (DeadZoneType == ViewportDeadZoneConstants::NO_DEAD_ZONE)
1823   Возвращает DefaultDelta
1825 Иначе
1828   Вызывает check(FMath::IsWithin<float>(StandardDeadZoneSize, 0.0f, 1.0f))
1830   Объявляет — float ClampedAbsValue = FMath::Clamp(FMath::Abs(DefaultDelta), StandardDeadZoneSize, 1.0f);
1831   Объявляет — float NormalizedClampedAbsValue = (ClampedAbsValue - StandardDeadZoneSize)/(1.0f-StandardDeadZoneSize);
1832   Объявляет — float ClampedSignedValue = (DefaultDelta >= 0.0f) ? NormalizedClampedAbsValue : -NormalizedClampedAbsValue;
1833   Возвращает ClampedSignedValue
```

<a id="sym-1126125"></a>

## FEditorViewportClient::UpdateCameraMovementFromJoystick

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1839 · function

```
void FEditorViewportClient::UpdateCameraMovementFromJoystick(const bool bRelativeMovement,FCameraControllerConfig & InConfig)
```

AST · строки 1839–1932

```
1841 Цикл — for(TMap<int32,FCachedJoystickState*>::TConstIterator JoystickIt(JoystickStateMap);JoystickIt;++JoystickIt)
1843   Объявляет — FCachedJoystickState* JoystickState = JoystickIt.Value();
1844   Вызывает check(JoystickState)
1845   Цикл — for(TMap<FKey,float>::TConstIterator AxisIt(JoystickState->AxisDeltaValues);AxisIt;++AxisIt)
1847     Объявляет — FKey Key = AxisIt.Key();
1848     Объявляет — float UnfilteredDelta = AxisIt.Value();
1849     Объявляет — const float StandardDeadZone = CameraController->GetConfig().ImpulseDeadZoneAmount;
1851     Если (bRelativeMovement)
1854       Если (Key == EKeys::Gamepad_LeftX)
1856         Обновляет CameraUserImpulseData->MoveRightLeftImpulse операцией += с GetFilteredDelta(UnfilteredDelta, ViewportDeadZoneConstants::STANDARD_DEAD_ZONE, StandardDeadZone) * InConfig.TranslationMultiplier
1858       Иначе
1858         Если (Key == EKeys::Gamepad_LeftY)
1860           Обновляет CameraUserImpulseData->MoveForwardBackwardImpulse операцией += с GetFilteredDelta(UnfilteredDelta, ViewportDeadZoneConstants::STANDARD_DEAD_ZONE, StandardDeadZone) * InConfig.TranslationMultiplier
1862         Иначе
1862           Если (Key == EKeys::Gamepad_RightX)
1864             Объявляет — float DeltaYawImpulse = GetFilteredDelta(UnfilteredDelta, ViewportDeadZoneConstants::STANDARD_DEAD_ZONE, StandardDeadZone) * InConfig.RotationMultiplier * (InConfig.bInvertX ? -1.0f : 1.0f);
1865             Обновляет CameraUserImpulseData->RotateYawImpulse операцией += с DeltaYawImpulse
1866             Обновляет InConfig.bForceRotationalPhysics операцией |= с (DeltaYawImpulse != 0.0f)
1868           Иначе
1868             Если (Key == EKeys::Gamepad_RightY)
1870               Объявляет — float DeltaPitchImpulse = GetFilteredDelta(UnfilteredDelta, ViewportDeadZoneConstants::STANDARD_DEAD_ZONE, StandardDeadZone) * InConfig.RotationMultiplier * (InConfig.bInvertY ? -1.0f : 1.0f);
1871               Обновляет CameraUserImpulseData->RotatePitchImpulse операцией -= с DeltaPitchImpulse
1872               Обновляет InConfig.bForceRotationalPhysics операцией |= с (DeltaPitchImpulse != 0.0f)
1874             Иначе
1874               Если (Key == EKeys::Gamepad_LeftTriggerAxis)
1876                 Обновляет CameraUserImpulseData->MoveWorldUpDownImpulse операцией -= с GetFilteredDelta(UnfilteredDelta, ViewportDeadZoneConstants::STANDARD_DEAD_ZONE, StandardDeadZone) * InConfig.TranslationMultiplier
1878               Иначе
1878                 Если (Key == EKeys::Gamepad_RightTriggerAxis)
1880                   Обновляет CameraUserImpulseData->MoveWorldUpDownImpulse операцией += с GetFilteredDelta(UnfilteredDelta, ViewportDeadZoneConstants::STANDARD_DEAD_ZONE, StandardDeadZone) * InConfig.TranslationMultiplier
1885   Если (bRelativeMovement)
1887     Цикл — for(TMap<FKey,EInputEvent>::TConstIterator KeyIt(JoystickState->KeyEventValues);KeyIt;++KeyIt)
1889       Объявляет — FKey Key = KeyIt.Key();
1890       Объявляет — EInputEvent KeyState = KeyIt.Value();
1892       Объявляет — const bool bPressed = (KeyState==IE_Pressed);
1893       Объявляет — const bool bRepeat = (KeyState == IE_Repeat);
1895       Объявляет — static const float MultiplierIncrement = 0.25f;
1896       Объявляет — static const float MaxTranslationMultiplier = 5.0f;
1897       Объявляет — static const float MaxRotationMultiplier = 3.0f;
1899       Если ((Key == EKeys::Gamepad_LeftShoulder) && (bPressed || bRepeat))
1901         Обновляет CameraUserImpulseData->ZoomOutInImpulse операцией += с InConfig.ZoomMultiplier
1903       Иначе
1903         Если ((Key == EKeys::Gamepad_RightShoulder) && (bPressed || bRepeat))
1905           Обновляет CameraUserImpulseData->ZoomOutInImpulse операцией -= с InConfig.ZoomMultiplier
1907         Иначе
1907           Если ((Key == EKeys::Gamepad_DPad_Up) && (bPressed && !bRepeat))
1909             Записывает в InConfig.TranslationMultiplier значение FMath::Clamp(InConfig.TranslationMultiplier + MultiplierIncrement, MultiplierIncrement, MaxTranslationMultiplier)
1911           Иначе
1911             Если ((Key == EKeys::Gamepad_DPad_Down) && (bPressed && !bRepeat))
1913               Записывает в InConfig.TranslationMultiplier значение FMath::Clamp(InConfig.TranslationMultiplier - MultiplierIncrement, MultiplierIncrement, MaxTranslationMultiplier)
1915             Иначе
1915               Если ((Key == EKeys::Gamepad_DPad_Right) && (bPressed && !bRepeat))
1917                 Записывает в InConfig.RotationMultiplier значение FMath::Clamp(InConfig.RotationMultiplier + MultiplierIncrement, MultiplierIncrement, MaxRotationMultiplier)
1919               Иначе
1919                 Если ((Key == EKeys::Gamepad_DPad_Left) && (bPressed && !bRepeat))
1921                   Записывает в InConfig.RotationMultiplier значение FMath::Clamp(InConfig.RotationMultiplier - MultiplierIncrement, MultiplierIncrement, MaxRotationMultiplier)
1924       Если (bPressed)
1927         Вызывает JoystickState->KeyEventValues.Add(Key, IE_Repeat)
```

<a id="sym-1126126"></a>

## FEditorViewportClient::GetCursor

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 1934 · function

```
EMouseCursor::Type FEditorViewportClient::GetCursor(FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 1934–2011

```
1936 Объявляет — EMouseCursor::Type MouseCursor = EMouseCursor::Default;
1939 Если ( UE::IsSavingPackage() )
1941   Возвращает MouseCursor
1944 Объявляет — bool bMoveCanvasMovement = !ModeTools->UsesViewportITF() && ShouldUseMoveCanvasMovement();
1946 Если (RequiredCursorVisibiltyAndAppearance.bOverrideAppearance && RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible)
1949   Записывает в MouseCursor значение RequiredCursorVisibiltyAndAppearance.RequiredCursor
1951 Иначе
1951   Если ( MouseDeltaTracker->UsingDragTool() )
1953     Записывает в MouseCursor значение EMouseCursor::Default
1955   Иначе
1955     Если (!RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible)
1957       Записывает в MouseCursor значение EMouseCursor::None
1960     Иначе
1960       Если (bMoveCanvasMovement && (Widget->GetCurrentAxis() == EAxisList::None) && bHasMouseMovedSinceClick)
1963         Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
1965       Иначе
1965         Если (bMoveCanvasMovement && bHasMouseMovedSinceClick && (GetWidgetMode() == UE::Widget::WM_Translate || GetWidgetMode() == UE::Widget::WM_TranslateRotateZ || GetWidgetMode() == UE::Widget::WM_2D))
1969           Записывает в MouseCursor значение EMouseCursor::CardinalCross
1972         Иначе
1972           Если (IsUsingAbsoluteTranslation(true) && bHasMouseMovedSinceClick)
1974             Записывает в MouseCursor значение EMouseCursor::CardinalCross
1977           Иначе
1977             Если (InViewport->IsCursorVisible() && !bWidgetAxisControlledByDrag)
1980               Объявляет — EMouseCursor::Type EditorModeCursor = EMouseCursor::Default;
1981               Если (ModeTools->GetCursor(EditorModeCursor))
1983                 Записывает в MouseCursor значение EditorModeCursor
1985               Иначе
1985                 Если (!ModeTools->HasOngoingTransform())
1987                   Объявляет — HHitProxy* HitProxy = InViewport->GetHitProxy(X,Y);
1990                   Если ( HitProxy && !IsTracking() )
1992                     Записывает в MouseCursor значение HitProxy->GetMouseCursor()
1993                     Записывает в bShouldCheckHitProxy значение true
1995                   Иначе
1998                     Если ( Widget->GetCurrentAxis() != EAxisList::None )
2000                       Вызывает SetCurrentWidgetAxis( EAxisList::None )
2001                       Вызывает Invalidate( false, false )
2007 Записывает в CachedMouseX значение X
2008 Записывает в CachedMouseY значение Y
2010 Возвращает MouseCursor
```

<a id="sym-1126127"></a>

## FEditorViewportClient::MapCursor

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2013 · function

```
TOptional<TSharedRef<SWidget>> FEditorViewportClient::MapCursor(FViewport * InViewport,const FCursorReply & CursorReply)
```

AST · строки 2013–2023

```
2016 Если (const TSharedPtr<SWidget> MappedCursor = ModeTools->MapCursor(); MappedCursor.IsValid())
2019   Возвращает MappedCursor.ToSharedRef()
2022 Возвращает FCommonViewportClient::MapCursor(InViewport, CursorReply)
```

<a id="sym-1126128"></a>

## FEditorViewportClient::IsOrtho

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2025 · function

```
bool FEditorViewportClient::IsOrtho() const
```

AST · строки 2025–2028

```
2027 Возвращает !IsPerspective()
```

<a id="sym-1126129"></a>

## FEditorViewportClient::IsPerspective

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2030 · function

```
bool FEditorViewportClient::IsPerspective() const
```

AST · строки 2030–2033

```
2032 Возвращает (GetViewportType() == LVT_Perspective)
```

<a id="sym-1126130"></a>

## FEditorViewportClient::IsAspectRatioConstrained

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2035 · function

```
bool FEditorViewportClient::IsAspectRatioConstrained() const
```

AST · строки 2035–2038

```
2037 Возвращает bUseControllingActorViewInfo && ControllingActorViewInfo.bConstrainAspectRatio
```

<a id="sym-1126131"></a>

## FEditorViewportClient::GetViewportType

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2040 · function

```
ELevelViewportType FEditorViewportClient::GetViewportType() const
```

AST · строки 2040–2052

```
2042 Объявляет — ELevelViewportType EffectiveViewportType = ViewportType;
2043 Если (EffectiveViewportType == LVT_None)
2045   Записывает в EffectiveViewportType значение LVT_Perspective
2047 Если (bUseControllingActorViewInfo)
2049   Записывает в EffectiveViewportType значение (ControllingActorViewInfo.ProjectionMode == ECameraProjectionMode::Perspective) ? LVT_Perspective : LVT_OrthoFreelook
2051 Возвращает EffectiveViewportType
```

<a id="sym-1126132"></a>

## FEditorViewportClient::SetViewportType

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2054 · function

```
void FEditorViewportClient::SetViewportType(ELevelViewportType InViewportType)
```

AST · строки 2054–2065

```
2056 Записывает в ViewportType значение InViewportType
2059 Вызывает ApplyViewMode(GetViewMode(), IsPerspective(), EngineShowFlags)
2062 Вызывает UpdateLinkedOrthoViewports(true)
2064 Вызывает Invalidate()
```

<a id="sym-1126133"></a>

## FEditorViewportClient::RotateViewportType

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2067 · function

```
void FEditorViewportClient::RotateViewportType()
```

AST · строки 2067–2087

```
2069 Записывает в ViewportType значение ViewOptions[ViewOptionIndex]
2072 Вызывает ApplyViewMode(GetViewMode(), IsPerspective(), EngineShowFlags)
2075 Вызывает UpdateLinkedOrthoViewports(true)
2077 Вызывает Invalidate()
2079 Если (ViewOptionIndex == 5)
2081   Записывает в ViewOptionIndex значение 0
2083 Иначе
2085   Операция — ViewOptionIndex++
```

<a id="sym-1126134"></a>

## FEditorViewportClient::IsActiveViewportTypeInRotation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2089 · function

```
bool FEditorViewportClient::IsActiveViewportTypeInRotation() const
```

AST · строки 2089–2092

```
2091 Возвращает GetViewportType() == ViewOptions[ViewOptionIndex]
```

<a id="sym-1126135"></a>

## FEditorViewportClient::IsActiveViewportType

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2094 · function

```
bool FEditorViewportClient::IsActiveViewportType(ELevelViewportType InViewportType) const
```

AST · строки 2094–2097

```
2096 Возвращает GetViewportType() == InViewportType
```

<a id="sym-1126136"></a>

## FEditorViewportClient::UpdateCameraMovement

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2100 · function

```
void FEditorViewportClient::UpdateCameraMovement(float DeltaTime)
```

AST · строки 2100–2408

```
2102 Объявляет — const bool bIsITFInteractions = ModeTools->UsesViewportITF();
2105 Если ( Viewport && IsPerspective() && (bIsITFInteractions ? !IsViewportInteractionActive(ModeTools.Get(), UE::Editor::ViewportInteractions::Orbit) : !ShouldOrbitCamera()))
2107   Объявляет — const bool bEnable = false;
2108   Вызывает ToggleOrbitCamera(bEnable)
2110   Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
2113   Объявляет — const bool bUsingFlightInput = (bIsITFInteractions ? ViewportNavigationHelper->bIsMouseLooking : IsFlightCameraInputModeActive()) || bIsUsingTrackpad;
2116   Записывает в CameraUserImpulseData->MoveForwardBackwardImpulse значение GestureMoveForwardBackwardImpulse
2117   Записывает в CameraUserImpulseData->MoveRightLeftImpulse значение 0.0f
2118   Записывает в CameraUserImpulseData->MoveWorldUpDownImpulse значение 0.0f
2119   Записывает в CameraUserImpulseData->MoveLocalUpDownImpulse значение 0.0f
2120   Записывает в CameraUserImpulseData->ZoomOutInImpulse значение 0.0f
2121   Записывает в CameraUserImpulseData->RotateYawImpulse значение 0.0f
2122   Записывает в CameraUserImpulseData->RotatePitchImpulse значение 0.0f
2123   Записывает в CameraUserImpulseData->RotateRollImpulse значение 0.0f
2125   Записывает в GestureMoveForwardBackwardImpulse значение 0.0f
2127   Если (bIsITFInteractions)
2129     Вызывает ViewportNavigationHelper->ConsumeImpulseData(*CameraUserImpulseData)
2131   Иначе
2134     Объявляет — const bool bUnmodifiedPress = !IsAltPressed() && !IsShiftPressed() && !IsCtrlPressed() && !IsCmdPressed();
2138     Объявляет — const bool bRemapArrowKeys = bUnmodifiedPress;
2141     Объявляет — const bool bRemapWASDKeys = (bUnmodifiedPress || (GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlExperimentalNavigation && IsShiftPressed())) && (GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlType == WASD_Always || ( bUsingFlightInput && ( GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlType == WASD_RMBOnly && (Viewport->KeyState(EKeys::RightMouseButton ) ||Viewport->KeyState(EKeys::MiddleMouseButton) || Viewport->KeyState(EKeys::LeftMouseButton) || bIsUsingTrackpad ) ) ) ) && !MouseDeltaTracker->UsingDragTool();
2148     Объявляет — bool bForwardKeyState = false;
2149     Объявляет — bool bBackwardKeyState = false;
2150     Объявляет — bool bRightKeyState = false;
2151     Объявляет — bool bLeftKeyState = false;
2153     Объявляет — bool bWorldUpKeyState = false;
2154     Объявляет — bool bWorldDownKeyState = false;
2155     Объявляет — bool bLocalUpKeyState = false;
2156     Объявляет — bool bLocalDownKeyState = false;
2157     Объявляет — bool bZoomOutKeyState = false;
2158     Объявляет — bool bZoomInKeyState = false;
2160     Объявляет — bool bRotateUpKeyState = false;
2161     Объявляет — bool bRotateDownKeyState = false;
2162     Объявляет — bool bRotateLeftKeyState = false;
2163     Объявляет — bool bRotateRightKeyState = false;
2165     Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
2167       Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex> (i);
2168       Обновляет bForwardKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Forward->GetActiveChord(ChordIndex)->Key)
2169       Обновляет bBackwardKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Backward->GetActiveChord(ChordIndex)->Key)
2170       Обновляет bRightKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Right->GetActiveChord(ChordIndex)->Key)
2171       Обновляет bLeftKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().Left->GetActiveChord(ChordIndex)->Key)
2173       Обновляет bWorldUpKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().WorldUp->GetActiveChord(ChordIndex)->Key)
2174       Обновляет bWorldDownKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().WorldDown->GetActiveChord(ChordIndex)->Key)
2175       Обновляет bLocalUpKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().LocalUp->GetActiveChord(ChordIndex)->Key)
2176       Обновляет bLocalDownKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().LocalDown->GetActiveChord(ChordIndex)->Key)
2177       Обновляет bZoomOutKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().FovZoomOut->GetActiveChord(ChordIndex)->Key)
2178       Обновляет bZoomInKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().FovZoomIn->GetActiveChord(ChordIndex)->Key)
2180       Обновляет bRotateUpKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().RotateUp->GetActiveChord(ChordIndex)->Key)
2181       Обновляет bRotateDownKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().RotateDown->GetActiveChord(ChordIndex)->Key)
2182       Обновляет bRotateLeftKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().RotateLeft->GetActiveChord(ChordIndex)->Key)
2183       Обновляет bRotateRightKeyState операцией |= с Viewport->KeyState(FViewportNavigationCommands::Get().RotateRight->GetActiveChord(ChordIndex)->Key)
2187     Если ( ( bRemapWASDKeys && bForwardKeyState ) || ( bRemapArrowKeys && Viewport->KeyState( EKeys::Up ) ) || ( bUnmodifiedPress && bUseNumpadCameraControl && Viewport->KeyState(EKeys::NumPadEight) ) )
2191       Обновляет CameraUserImpulseData->MoveForwardBackwardImpulse операцией += с 1.0f
2193     Если ( (bRemapWASDKeys && bBackwardKeyState) || ( bRemapArrowKeys && Viewport->KeyState( EKeys::Down ) ) || ( bUnmodifiedPress && bUseNumpadCameraControl && Viewport->KeyState( EKeys::NumPadTwo ) ) )
2197       Обновляет CameraUserImpulseData->MoveForwardBackwardImpulse операцией -= с 1.0f
2201     Если (( bRemapWASDKeys && bRightKeyState) || ( bRemapArrowKeys && Viewport->KeyState( EKeys::Right ) ) || ( bUnmodifiedPress && bUseNumpadCameraControl && Viewport->KeyState( EKeys::NumPadSix ) ) )
2205       Обновляет CameraUserImpulseData->MoveRightLeftImpulse операцией += с 1.0f
2207     Если ( ( bRemapWASDKeys && bLeftKeyState) || ( bRemapArrowKeys && Viewport->KeyState( EKeys::Left ) ) || ( bUnmodifiedPress && bUseNumpadCameraControl && Viewport->KeyState( EKeys::NumPadFour ) ) )
2211       Обновляет CameraUserImpulseData->MoveRightLeftImpulse операцией -= с 1.0f
2215     Если ( ( bRemapWASDKeys && bWorldUpKeyState) || ( bUnmodifiedPress && Viewport->KeyState( EKeys::PageUp ) ) || ( bUnmodifiedPress && bUseNumpadCameraControl && ( Viewport->KeyState( EKeys::NumPadNine ) || Viewport->KeyState( EKeys::Add ) ) ) )
2219       Обновляет CameraUserImpulseData->MoveWorldUpDownImpulse операцией += с 1.0f
2221     Если ( ( bRemapWASDKeys && bWorldDownKeyState) || ( bUnmodifiedPress && Viewport->KeyState( EKeys::PageDown ) ) || ( bUnmodifiedPress && bUseNumpadCameraControl && ( Viewport->KeyState( EKeys::NumPadSeven ) || Viewport->KeyState( EKeys::Subtract ) ) ) )
2225       Обновляет CameraUserImpulseData->MoveWorldUpDownImpulse операцией -= с 1.0f
2229     Если ( ( bRemapWASDKeys && bLocalUpKeyState) )
2231       Обновляет CameraUserImpulseData->MoveLocalUpDownImpulse операцией += с 1.0f
2233     Если ( ( bRemapWASDKeys && bLocalDownKeyState) )
2235       Обновляет CameraUserImpulseData->MoveLocalUpDownImpulse операцией -= с 1.0f
2239     Если ( ( bRemapWASDKeys && bZoomOutKeyState) || ( bUnmodifiedPress && bUseNumpadCameraControl && Viewport->KeyState( EKeys::NumPadOne ) ) )
2242       Обновляет CameraUserImpulseData->ZoomOutInImpulse операцией += с 1.0f
2244     Если ( ( bRemapWASDKeys && bZoomInKeyState) || ( bUnmodifiedPress && bUseNumpadCameraControl && Viewport->KeyState( EKeys::NumPadThree ) ) )
2247       Обновляет CameraUserImpulseData->ZoomOutInImpulse операцией -= с 1.0f
2251     Если (bRemapWASDKeys && bRotateUpKeyState)
2253       Обновляет CameraUserImpulseData->RotatePitchImpulse операцией += с 1.0f * CameraController->GetConfig().RotationMultiplier
2254       Записывает в CameraController->GetConfig().bForceRotationalPhysics значение true
2256     Если (bRemapWASDKeys && bRotateDownKeyState)
2258       Обновляет CameraUserImpulseData->RotatePitchImpulse операцией -= с 1.0f * CameraController->GetConfig().RotationMultiplier
2259       Записывает в CameraController->GetConfig().bForceRotationalPhysics значение true
2263     Если (bRemapWASDKeys && bRotateLeftKeyState)
2265       Обновляет CameraUserImpulseData->RotateYawImpulse операцией -= с 1.0f * CameraController->GetConfig().RotationMultiplier
2266       Записывает в CameraController->GetConfig().bForceRotationalPhysics значение true
2268     Если (bRemapWASDKeys && bRotateRightKeyState)
2270       Обновляет CameraUserImpulseData->RotateYawImpulse операцией += с 1.0f * CameraController->GetConfig().RotationMultiplier
2271       Записывает в CameraController->GetConfig().bForceRotationalPhysics значение true
2275   Если (!CameraController->IsRotating())
2277     Записывает в CameraController->GetConfig().bForceRotationalPhysics значение false
2280   Если (CameraUserImpulseData->HasRotationalImpulse())
2282     Записывает в CameraController->GetConfig().bForceRotationalPhysics значение true
2286   Если ( CameraUserImpulseData->MoveForwardBackwardImpulse != 0 || CameraUserImpulseData->MoveRightLeftImpulse != 0 )
2288     Вызывает FEditorViewportStats::Using(FEditorViewportStats::CAT_PERSPECTIVE_KEYBOARD_WASD)
2290   Иначе
2290     Если ( CameraUserImpulseData->MoveWorldUpDownImpulse != 0 || CameraUserImpulseData->MoveLocalUpDownImpulse != 0 )
2292       Вызывает FEditorViewportStats::Using(FEditorViewportStats::CAT_PERSPECTIVE_KEYBOARD_UP_DOWN)
2294     Иначе
2294       Если ( CameraUserImpulseData->ZoomOutInImpulse != 0 )
2296         Вызывает FEditorViewportStats::Using(FEditorViewportStats::CAT_PERSPECTIVE_KEYBOARD_FOV_ZOOM)
2299   Если ( GetDefault<ULevelEditorViewportSettings>()->bLevelEditorJoystickControls )
2302     Вызывает UpdateCameraMovementFromJoystick(true, CameraController->GetConfig())
2305     Вызывает UpdateCameraMovementFromJoystick(false, CameraController->GetConfig())
2308   Объявляет — FVector NewViewLocation = GetViewLocation();
2309   Объявляет — FRotator NewViewRotation = GetViewRotation();
2310   Объявляет — FVector NewViewEuler = GetViewRotation().Euler();
2311   Объявляет — float NewViewFOV = ViewFOV;
2314   Объявляет — const bool bAllowRecoilIfNoImpulse = !bUsingFlightInput;
2317   Объявляет — float EditorMovementDeltaUpperBound = 1.0f;
2319   Ветка препроцессора — #if UE_BUILD_DEBUG
2323     Записывает в EditorMovementDeltaUpperBound значение .15f
2326   Объявляет — bool bHasMovement = GetDefault<ULevelEditorViewportSettings>()->bUseLegacyCameraMovementNotifications;
2328   Если (CameraUserImpulseData->RotateYawVelocityModifier != 0.0f || CameraUserImpulseData->RotatePitchVelocityModifier != 0.0f || CameraUserImpulseData->RotateRollVelocityModifier != 0.0f || CameraUserImpulseData->MoveForwardBackwardImpulse != 0.0f || CameraUserImpulseData->MoveRightLeftImpulse != 0.0f || CameraUserImpulseData->MoveWorldUpDownImpulse != 0.0f || CameraUserImpulseData->MoveLocalUpDownImpulse != 0.0f || CameraUserImpulseData->ZoomOutInImpulse != 0.0f || CameraUserImpulseData->RotateYawImpulse != 0.0f || CameraUserImpulseData->RotatePitchImpulse != 0.0f || CameraUserImpulseData->RotateRollImpulse != 0.0f )
2341     Записывает в bHasMovement значение true
2343   Записывает в bHasMovement значение bHasMovement && (bIsITFInteractions || bIsTracking)
2345   Вызывает BeginCameraMovement(bHasMovement)
2347   Вызывает CameraController->UpdateSimulation( *CameraUserImpulseData, FMath::Min(DeltaTime, EditorMovementDeltaUpperBound), bAllowRecoilIfNoImpulse, GetCameraSpeed(), NewViewLocation, NewViewEuler, NewViewFOV )
2360   Записывает в CameraUserImpulseData->RotateYawVelocityModifier значение 0.0f
2361   Записывает в CameraUserImpulseData->RotatePitchVelocityModifier значение 0.0f
2362   Записывает в CameraUserImpulseData->RotateRollVelocityModifier значение 0.0f
2366   Если ( !GetViewRotation().GetDenormalized().Equals( FRotator::MakeFromEuler( NewViewEuler ).GetDenormalized(), SMALL_NUMBER ) )
2368     Записывает в NewViewRotation значение FRotator::MakeFromEuler( NewViewEuler )
2372   Объявляет — const bool bTransformDifferent = !NewViewLocation.Equals(GetViewLocation(), SMALL_NUMBER) || NewViewRotation != GetViewRotation();
2374   Объявляет — const bool bFOVDifferent = !FMath::IsNearlyEqual( NewViewFOV, ViewFOV, float(SMALL_NUMBER) );
2379   Если ((bTransformDifferent || bFOVDifferent) && !bDisableInput)
2382     Объявляет — constexpr bool bInvalidateChildViews=true;
2385     Объявляет — const bool bInvalidateHitProxies = bIsITFInteractions ? !ViewportNavigationHelper->bIsMouseLooking : !IsFlightCameraActive();
2388     Вызывает Invalidate(bInvalidateChildViews,bInvalidateHitProxies)
2391     Записывает в ViewFOV значение NewViewFOV
2394     Если (bTransformDifferent)
2396       Вызывает MoveViewportPerspectiveCamera( NewViewLocation - GetViewLocation(), NewViewRotation - GetViewRotation() )
2402     Если (EditorViewportWidget.IsValid())
2404       Вызывает EditorViewportWidget.Pin()->Invalidate()
```

<a id="sym-1126137"></a>

## FEditorViewportClient::ConsumeExternalCameraMovement

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2410 · function

```
bool FEditorViewportClient::ConsumeExternalCameraMovement()
```

AST · строки 2410–2477

```
2412 Если (!Viewport || !ViewportNavigationHelper || !ViewportNavigationHelper->HasTransformDelta())
2414   Возвращает false
2417 Объявляет — FVector Translation = FVector::ZeroVector;
2418 Объявляет — FRotator Rotation = FRotator::ZeroRotator;
2419 Объявляет — FVector Orbit = FVector::ZeroVector;
2421 Вызывает ViewportNavigationHelper->ConsumeTransformDelta(Translation, Rotation, Orbit)
2423 Вызывает BeginCameraMovement(!Translation.IsNearlyZero() || !Rotation.IsNearlyZero() || !Orbit.IsNearlyZero())
2425 Если (IsPerspective())
2427   Объявляет — bool bCameraHasMoved = false;
2428   Если (!FMath::IsNearlyZero(Orbit.X) || !FMath::IsNearlyZero(Orbit.Y))
2430     Объявляет — FRotator NewRotation = FRotator::ZeroRotator;
2431     Записывает в NewRotation.Yaw значение Orbit.X
2432     Записывает в NewRotation.Pitch значение Orbit.Y
2434     Вызывает OrbitPerspectiveCamera(NewRotation)
2435     Записывает в bCameraHasMoved значение true
2438   Если (!FMath::IsNearlyZero(Orbit.Z))
2440     Вызывает DollyPerspectiveCamera(Orbit.Z)
2441     Записывает в bCameraHasMoved значение true
2444   Если (!Translation.IsNearlyZero() || !Rotation.IsNearlyZero())
2446     Вызывает ToggleOrbitCamera(false)
2447     Вызывает MoveViewportPerspectiveCamera(Translation * GetCameraSpeed(), Rotation)
2448     Записывает в bCameraHasMoved значение true
2451   Если (bCameraHasMoved)
2453     Вызывает PerspectiveCameraMoved()
2456 Иначе
2458   Если (!FMath::IsNearlyZero(Orbit.Z))
2460     Объявляет — float NewOrthoRatio = 1 + (FMath::Abs(Orbit.Z) / CAMERA_ZOOM_DAMPEN);
2461     Если ( Orbit.Z < 0 )
2463       Записывает в NewOrthoRatio значение 1 / NewOrthoRatio
2466     Объявляет — const float Zoom = GetOrthoZoom() * NewOrthoRatio;
2467     Вызывает SetOrthoZoom( FMath::Clamp<float>( Zoom, GetMinimumOrthoZoom(), MAX_ORTHOZOOM ) )
2470   Если (!Translation.IsNearlyZero())
2472     Вызывает SetViewLocation(GetViewLocation() + Translation)
2476 Возвращает true
```

<a id="sym-1126138"></a>

## FEditorViewportClient::OrbitPerspectiveCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2479 · function

```
void FEditorViewportClient::OrbitPerspectiveCamera(const FRotator & InOrbit)
```

AST · строки 2479–2568

```
2482 Если (GetDefault<ULevelEditorViewportSettings>()->bOrbitCameraAroundSelection)
2484   Объявляет — FRotator NewRotation = InOrbit;
2486   Объявляет — FVector OrbitPoint;
2487   Если (GetPivotForOrbit(OrbitPoint))
2489     Записывает в DefaultOrbitLocation значение OrbitPoint
2494   Объявляет — const bool bEnable = false;
2495   Вызывает ToggleOrbitCamera(bEnable)
2497   Объявляет — const FRotator ViewRotation = GetViewRotation();
2500   Объявляет — const FVector LookAtOffset = GetLookAtLocation() - DefaultOrbitLocation;
2501   Объявляет — const FVector ViewLocationOffset = GetViewLocation() - DefaultOrbitLocation;
2504   Если (ViewRotation.Roll == 180.f)
2506     Записывает в NewRotation.Yaw значение -NewRotation.Yaw
2510   Объявляет — FRotator DeltaRotation(NewRotation);
2511   Объявляет — FRotator ViewRotationNoPitch = ViewRotation;
2512   Записывает в ViewRotationNoPitch.Pitch значение 0
2514   Объявляет — FTransform ViewRotationTransform = FTransform(ViewRotationNoPitch);
2515   Объявляет — FTransform DeltaRotationTransform = ViewRotationTransform.Inverse() * FTransform(DeltaRotation) * ViewRotationTransform;
2518   Объявляет — FRotator RotatedView = (FTransform(ViewRotation) * DeltaRotationTransform).Rotator();
2521   Если (FMath::IsNearlyEqual(FMath::Abs(RotatedView.Roll), 180.f, 1.f))
2523     Записывает в RotatedView.Roll значение 180.f
2525   Иначе
2525     Если (FMath::IsNearlyZero(RotatedView.Roll, 1.f))
2527       Записывает в RotatedView.Roll значение 0.f
2529     Иначе
2534       Объявляет — FVector ViewVector = ViewRotation.Vector();
2535       Объявляет — FVector RotatedViewVector = DeltaRotationTransform.TransformVector(ViewVector);
2536       Объявляет — FRotator RotatedViewRotator = RotatedViewVector.ToOrientationRotator();
2538       Записывает в RotatedView значение RotatedViewRotator + FRotator(0.f, -180.f, ViewRotation.Roll)
2541   Вызывает SetViewRotation(RotatedView)
2544   Объявляет — FVector RotatedLookAtOffset = DeltaRotationTransform.TransformVector(LookAtOffset);
2545   Объявляет — FVector RotatedLookAt = DefaultOrbitLocation + RotatedLookAtOffset;
2546   Вызывает SetLookAtLocation(RotatedLookAt)
2549   Объявляет — FVector RotatedViewOffset = DeltaRotationTransform.TransformVector(ViewLocationOffset);
2550   Объявляет — FVector RotatedViewLocation = DefaultOrbitLocation + RotatedViewOffset;
2551   Вызывает SetViewLocation(RotatedViewLocation)
2553 Иначе
2555   Вызывает ToggleOrbitCamera(true)
2557   Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
2559   Вызывает SetViewRotation( GetViewRotation() + FRotator( InOrbit.Pitch, -InOrbit.Yaw, InOrbit.Roll ) )
2564   Вызывает SetViewLocation(ViewTransform.ComputeOrbitMatrix().Inverse().GetOrigin())
2567 Вызывает PerspectiveCameraMoved()
```

<a id="sym-1126139"></a>

## FEditorViewportClient::DollyPerspectiveCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2570 · function

```
void FEditorViewportClient::DollyPerspectiveCamera(double InDelta)
```

AST · строки 2570–2598

```
2572 Вызывает ToggleOrbitCamera(true)
2574 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
2576 Объявляет — const FVector ViewLocation = GetViewLocation();
2577 Объявляет — const FVector LookAtLocation = GetLookAtLocation();
2578 Объявляет — const FVector DeltaToTarget = LookAtLocation - ViewLocation;
2580 Объявляет — const float DistanceToTarget = DeltaToTarget.Length();
2581 Объявляет — const float CameraSpeed = GetCameraSpeed();
2582 Объявляет — const float CameraSpeedDistanceScale = ShouldScaleCameraSpeedByDistance() ? FMath::Min(DistanceToTarget / 1000.f, 1000.f) : 1.0f;
2583 Объявляет — const float DeltaLength = InDelta * CameraSpeed * CameraSpeedDistanceScale;
2586 Объявляет — FVector DeltaLocation = FVector::UnitY() * FMath::Min(DeltaLength, DistanceToTarget);
2589 Объявляет — FMatrix RotMat = FTranslationMatrix( -LookAtLocation ) * FRotationMatrix( FRotator(0,GetViewRotation().Yaw,0) ) * FRotationMatrix( FRotator(0, 0, GetViewRotation().Pitch));
2594 Объявляет — FVector TransformedDelta = RotMat.InverseFast().TransformVector(DeltaLocation);
2596 Объявляет — FMatrix OrbitMatrix = ViewTransform.ComputeOrbitMatrix().InverseFast();
2597 Вызывает SetViewLocation(OrbitMatrix.GetOrigin() + TransformedDelta)
```

<a id="sym-1126140"></a>

## FEditorViewportClient::UpdateLightingShowFlags

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2604 · function

```
void FEditorViewportClient::UpdateLightingShowFlags(FEngineShowFlags & InOutShowFlags)
```

AST · строки 2604–2641

```
2606 Объявляет — bool bViewportNeedsRefresh = false;
2608 Если ( bForcingUnlitForNewMap && !bInGameViewMode && IsPerspective() )
2611   Если (GWorld != NULL && GetScene() != NULL && GetScene()->GetWorld() != NULL && GetScene()->GetWorld() == GWorld )
2614     Объявляет — bool bAnyLights = GetScene()->HasAnyLights();
2615     Если (bAnyLights)
2619       Если (!InOutShowFlags.Lighting)
2623         Вызывает InOutShowFlags.SetLighting(true)
2627       Записывает в bForcingUnlitForNewMap значение false
2629     Иначе
2632       Если (InOutShowFlags.Lighting)
2636         Вызывает InOutShowFlags.SetLighting(false)
```

<a id="sym-1126141"></a>

## FEditorViewportClient::CalculateEditorConstrainedViewRect

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2643 · function

```
bool FEditorViewportClient::CalculateEditorConstrainedViewRect(FSlateRect & OutSafeFrameRect,FViewport * InViewport,float DPIScale)
```

AST · строки 2643–2683

```
2645 Объявляет — const float SizeX = InViewport->GetSizeXY().X / DPIScale;
2646 Объявляет — const float SizeY = InViewport->GetSizeXY().Y / DPIScale;
2648 Записывает в OutSafeFrameRect значение FSlateRect(0, 0, SizeX, SizeY)
2649 Объявляет — float FixedAspectRatio;
2650 Объявляет — bool bSafeFrameActive = GetActiveSafeFrame(FixedAspectRatio);
2652 Если (bSafeFrameActive)
2655   Объявляет — float ActualAspectRatio = (float)SizeX / (float)SizeY;
2657   Объявляет — float SafeWidth = SizeX;
2658   Объявляет — float SafeHeight = SizeY;
2660   Если (FixedAspectRatio < ActualAspectRatio)
2663     Записывает в SafeWidth значение FixedAspectRatio * SizeY
2664     Объявляет — float CorrectedHalfWidth = SafeWidth * 0.5f;
2665     Объявляет — float CentreX = SizeX * 0.5f;
2666     Объявляет — float X1 = CentreX - CorrectedHalfWidth;
2667     Объявляет — float X2 = CentreX + CorrectedHalfWidth;
2668     Записывает в OutSafeFrameRect значение FSlateRect(X1, 0, X2, SizeY)
2670   Иначе
2673     Записывает в SafeHeight значение SizeX / FixedAspectRatio
2674     Объявляет — float CorrectedHalfHeight = SafeHeight * 0.5f;
2675     Объявляет — float CentreY = SizeY * 0.5f;
2676     Объявляет — float Y1 = CentreY - CorrectedHalfHeight;
2677     Объявляет — float Y2 = CentreY + CorrectedHalfHeight;
2678     Записывает в OutSafeFrameRect значение FSlateRect(0, Y1, SizeX, Y2)
2682 Возвращает bSafeFrameActive
```

<a id="sym-1126142"></a>

## FEditorViewportClient::DrawSafeFrames

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2685 · function

```
void FEditorViewportClient::DrawSafeFrames(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 2685–2725

```
2687 Если (EngineShowFlags.CameraAspectRatioBars || EngineShowFlags.CameraSafeFrames)
2689   Объявляет — FSlateRect SafeRect;
2690   Если (CalculateEditorConstrainedViewRect(SafeRect, &InViewport, Canvas.GetDPIScale()))
2692     Если (EngineShowFlags.CameraSafeFrames)
2694       Объявляет — FSlateRect InnerRect = SafeRect.InsetBy(FMargin(0.5f * SafePadding * SafeRect.GetSize().Size()));
2695       Объявляет — FCanvasBoxItem BoxItem(FVector2D(InnerRect.Left, InnerRect.Top), InnerRect.GetSize());
2696       Вызывает BoxItem.SetColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.5f))
2697       Вызывает Canvas.DrawItem(BoxItem)
2700     Если (EngineShowFlags.CameraAspectRatioBars)
2702       Объявляет — const int32 SizeX = InViewport.GetSizeXY().X;
2703       Объявляет — const int32 SizeY = InViewport.GetSizeXY().Y;
2704       Объявляет — FCanvasLineItem LineItem;
2705       Вызывает LineItem.SetColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.75f))
2707       Если (SafeRect.GetSize().X < SizeX)
2709         Вызывает DrawSafeFrameQuad(Canvas, FVector2D(0, SafeRect.Top), FVector2D(SafeRect.Left, SafeRect.Bottom))
2710         Вызывает DrawSafeFrameQuad(Canvas, FVector2D(SafeRect.Right, SafeRect.Top), FVector2D(SizeX, SafeRect.Bottom))
2711         Вызывает LineItem.Draw(&Canvas, FVector2D(SafeRect.Left, 0), FVector2D(SafeRect.Left, SizeY))
2712         Вызывает LineItem.Draw(&Canvas, FVector2D(SafeRect.Right, 0), FVector2D(SafeRect.Right, SizeY))
2715       Если (SafeRect.GetSize().Y < SizeY)
2717         Вызывает DrawSafeFrameQuad(Canvas, FVector2D(SafeRect.Left, 0), FVector2D(SafeRect.Right, SafeRect.Top))
2718         Вызывает DrawSafeFrameQuad(Canvas, FVector2D(SafeRect.Left, SafeRect.Bottom), FVector2D(SafeRect.Right, SizeY))
2719         Вызывает LineItem.Draw(&Canvas, FVector2D(0, SafeRect.Top), FVector2D(SizeX, SafeRect.Top))
2720         Вызывает LineItem.Draw(&Canvas, FVector2D(0, SafeRect.Bottom), FVector2D(SizeX, SafeRect.Bottom))
```

<a id="sym-1126143"></a>

## FEditorViewportClient::DrawSafeFrameQuad

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2727 · function

```
void FEditorViewportClient::DrawSafeFrameQuad(FCanvas & Canvas,FVector2D V1,FVector2D V2)
```

AST · строки 2727–2741

```
2729 Объявляет — static const FLinearColor SafeFrameColor(0.0f, 0.0f, 0.0f, 1.0f);
2730 Объявляет — FCanvasUVTri UVTriItem;
2731 Записывает в UVTriItem.V0_Pos значение FVector2D(V1.X, V1.Y)
2732 Записывает в UVTriItem.V1_Pos значение FVector2D(V2.X, V1.Y)
2733 Записывает в UVTriItem.V2_Pos значение FVector2D(V1.X, V2.Y)
2734 Объявляет — FCanvasTriangleItem TriItem( UVTriItem, GWhiteTexture );
2735 Записывает в UVTriItem.V0_Pos значение FVector2D(V2.X, V1.Y)
2736 Записывает в UVTriItem.V1_Pos значение FVector2D(V2.X, V2.Y)
2737 Записывает в UVTriItem.V2_Pos значение FVector2D(V1.X, V2.Y)
2738 Вызывает TriItem.TriangleList.Add( UVTriItem )
2739 Вызывает TriItem.SetColor( SafeFrameColor )
2740 Вызывает TriItem.Draw( &Canvas )
```

<a id="sym-1126144"></a>

## FEditorViewportClient::SetStatEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2743 · function

```
int32 FEditorViewportClient::SetStatEnabled(const TCHAR * InName,const bool bEnable,const bool bAll)
```

AST · строки 2743–2762

```
2745 Если (bEnable)
2747   Вызывает check(!bAll)
2748   Вызывает EnabledStats.AddUnique(InName)
2750 Иначе
2752   Если (bAll)
2754     Вызывает EnabledStats.Empty()
2756   Иначе
2758     Вызывает EnabledStats.Remove(InName)
2761 Возвращает EnabledStats.Num()
```

<a id="sym-1126145"></a>

## FEditorViewportClient::HandleViewportStatCheckEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2765 · function

```
void FEditorViewportClient::HandleViewportStatCheckEnabled(const TCHAR * InName,bool & bOutCurrentEnabled,bool & bOutOthersEnabled)
```

AST · строки 2765–2778

```
2768 Объявляет — const bool bEnabled = IsStatEnabled(InName);
2769 Если (GStatProcessingViewportClient == this)
2772   Записывает в bOutCurrentEnabled значение IsRealtime() && ShouldShowStats() && bEnabled
2774 Иначе
2776   Обновляет bOutOthersEnabled операцией |= с bEnabled
```

<a id="sym-1126146"></a>

## FEditorViewportClient::HandleViewportStatEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2780 · function

```
void FEditorViewportClient::HandleViewportStatEnabled(const TCHAR * InName)
```

AST · строки 2780–2789

```
2783 Если (GStatProcessingViewportClient == this)
2785   Вызывает SetShowStats(true)
2786   Вызывает AddRealtimeOverride(true, LOCTEXT("RealtimeOverrideMessage_Stats", "Stats Display"))
2787   Вызывает SetStatEnabled(InName, true)
```

<a id="sym-1126147"></a>

## FEditorViewportClient::HandleViewportStatDisabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2791 · function

```
void FEditorViewportClient::HandleViewportStatDisabled(const TCHAR * InName)
```

AST · строки 2791–2802

```
2794 Если (GStatProcessingViewportClient == this)
2796   Если (SetStatEnabled(InName, false) == 0)
2798     Вызывает SetShowStats(false)
2799     Вызывает RemoveRealtimeOverride(LOCTEXT("RealtimeOverrideMessage_Stats", "Stats Display"), /*bCheckMissingOverride*/false)
```

<a id="sym-1126148"></a>

## FEditorViewportClient::HandleViewportStatDisableAll

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2804 · function

```
void FEditorViewportClient::HandleViewportStatDisableAll(const bool bInAnyViewport)
```

AST · строки 2804–2813

```
2807 Если (bInAnyViewport || GStatProcessingViewportClient == this)
2809   Вызывает SetShowStats(false)
2810   Вызывает SetStatEnabled(NULL, false, true)
2811   Вызывает RemoveRealtimeOverride(LOCTEXT("RealtimeOverrideMessage_Stats", "Stats Display"), /*bCheckMissingOverride*/false)
```

<a id="sym-1126149"></a>

## FEditorViewportClient::HandleWindowDPIScaleChanged

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2815 · function

```
void FEditorViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> InWindow)
```

AST · строки 2815–2819

```
2817 Вызывает RequestUpdateDPIScale()
2818 Вызывает Invalidate()
```

<a id="sym-1126150"></a>

## FEditorViewportClient::UpdateMouseDelta

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2821 · function

```
void FEditorViewportClient::UpdateMouseDelta()
```

AST · строки 2821–2914

```
2824 Если (MouseDeltaTracker->UsingDragTool() || ModeTools->DisallowMouseDeltaTracking())
2826   Завершает вызов без значения
2831 Если (bIsTracking && MouseDeltaTracker->GetTrackingWidgetMode() != GetWidgetMode())
2833   Вызывает StopTracking()
2834   Завершает вызов без значения
2837 Объявляет — FVector DragDelta = MouseDeltaTracker->GetDelta();
2839 Обновляет GEditor->MouseMovement операцией += с DragDelta.GetAbs()
2841 Если ( Viewport )
2844   Если (!DragDelta.IsNearlyZero())
2846     Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
2847     Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton);
2848     Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
2849     Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
2850     Объявляет — const bool bIsNonOrbitMiddleMouse = MiddleMouseButtonDown && !IsAltPressed();
2854     Вызывает ModeTools->PreConvertMouseMovement(this)
2857     Объявляет — FVector Drag = FVector::ZeroVector;
2858     Объявляет — FRotator Rot = FRotator::ZeroRotator;
2859     Объявляет — FVector Scale = FVector::ZeroVector;
2860     Объявляет — EAxisList::Type CurrentAxis = Widget->GetCurrentAxis();
2862     Если ( IsOrtho() && ( LeftMouseButtonDown || bIsUsingTrackpad ) && RightMouseButtonDown )
2864       Записывает в bWidgetAxisControlledByDrag значение false
2865       Вызывает Widget->SetCurrentAxis( EAxisList::None )
2866       Вызывает MouseDeltaTracker->ConvertMovementDeltaToDragRot(DragStartView, this, DragDelta, Drag, Rot, Scale)
2867       Вызывает Widget->SetCurrentAxis( CurrentAxis )
2868       Записывает в CurrentAxis значение EAxisList::None
2870     Иначе
2872       Если (DragStartView == nullptr)
2875         Записывает в DragStartViewFamily значение new FSceneViewFamilyContext(FSceneViewFamily::ConstructionValues( Viewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()))
2880         Записывает в DragStartView значение CalcSceneView(DragStartViewFamily)
2883       Если (IsUsingAbsoluteTranslation(false))
2886         Вызывает MouseDeltaTracker->AbsoluteTranslationConvertMouseToDragRot(DragStartView, this, Drag, Rot, Scale)
2888       Иначе
2890         Вызывает MouseDeltaTracker->ConvertMovementDeltaToDragRot(DragStartView, this, DragDelta, Drag, Rot, Scale)
2894     Вызывает ModeTools->PostConvertMouseMovement(this)
2896     Объявляет — const bool bInputHandledByGizmos = InputWidgetDelta( Viewport, CurrentAxis, Drag, Rot, Scale );
2898     Если ( !Rot.IsZero() )
2900       Вызывает Widget->UpdateDeltaRotation()
2903     Если ( !bInputHandledByGizmos )
2905       Вызывает PeformDefaultCameraMovement(Drag, Rot, Scale)
2909     Вызывает MouseDeltaTracker->ReduceBy( DragDelta )
2911     Вызывает Invalidate( false, false )
```

<a id="sym-1126151"></a>

## FEditorViewportClient::PeformDefaultCameraMovement

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2916 · function

```
void FEditorViewportClient::PeformDefaultCameraMovement(FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST · строки 2916–2979

```
2919 Объявляет — const bool bUseITFOrbitDelta = IsViewportInteractionEnabled(ModeTools.Get(), UE::Editor::ViewportInteractions::Orbit) && !ViewportNavigationHelper->OrbitDelta.IsNearlyZero();
2922 Объявляет — FVector DragDelta;
2924 Если (bUseITFOrbitDelta)
2926   Вызывает ViewportNavigationHelper->ConsumeOrbitDelta(DragDelta)
2928 Иначе
2930   Записывает в DragDelta значение MouseDeltaTracker->GetDelta()
2933 Если (ShouldOrbitCamera())
2935   Объявляет — bool bHasMovement = !DragDelta.IsNearlyZero();
2937   Вызывает BeginCameraMovement(bHasMovement)
2939   Объявляет — FVector TempDrag;
2940   Объявляет — FRotator TempRot;
2941   Вызывает InputAxisForOrbit(Viewport, DragDelta, TempDrag, TempRot)
2943 Иначе
2946   Объявляет — const bool bEnable = false;
2947   Вызывает ToggleOrbitCamera(bEnable)
2949   Если (ShouldPanOrDollyCamera())
2951     Объявляет — bool bHasMovement = !Drag.IsNearlyZero() || !Rot.IsNearlyZero();
2953     Вызывает BeginCameraMovement(bHasMovement)
2955     Если (!IsOrtho())
2957       Объявляет — const float CameraSpeed = GetCameraSpeed();
2958       Обновляет Drag операцией *= с CameraSpeed
2960     Вызывает MoveViewportCamera(Drag, Rot)
2962     Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
2963     Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton);
2964     Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
2966     Если (IsPerspective() && LeftMouseButtonDown && !MiddleMouseButtonDown && !RightMouseButtonDown)
2968       Вызывает FEditorViewportStats::Using(FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_DOLLY)
2970     Иначе
2972       Если (!Drag.IsZero())
2974         Вызывает FEditorViewportStats::Using(IsPerspective() ? FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_PAN : FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_PAN)
```

<a id="sym-1126152"></a>

## IsOrbitRotationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2981 · function

```
bool IsOrbitRotationMode(FViewport * Viewport)
```

AST · строки 2981–2987

```
2983 Объявляет — bool LeftMouseButton = Viewport->KeyState(EKeys::LeftMouseButton), MiddleMouseButton = Viewport->KeyState(EKeys::MiddleMouseButton), RightMouseButton = Viewport->KeyState(EKeys::RightMouseButton);
2986 Возвращает LeftMouseButton && !MiddleMouseButton && !RightMouseButton
```

<a id="sym-1126153"></a>

## IsOrbitPanMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 2989 · function

```
bool IsOrbitPanMode(FViewport * Viewport)
```

AST · строки 2989–2998

```
2991 Объявляет — bool LeftMouseButton = Viewport->KeyState(EKeys::LeftMouseButton), MiddleMouseButton = Viewport->KeyState(EKeys::MiddleMouseButton), RightMouseButton = Viewport->KeyState(EKeys::RightMouseButton);
2995 Объявляет — bool bAltPressed = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt);
2997 Возвращает (MiddleMouseButton && !LeftMouseButton && !RightMouseButton) || (!bAltPressed && MiddleMouseButton )
```

<a id="sym-1126154"></a>

## IsOrbitZoomMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3000 · function

```
bool IsOrbitZoomMode(FViewport * Viewport)
```

AST · строки 3000–3007

```
3002 Объявляет — bool LeftMouseButton = Viewport->KeyState(EKeys::LeftMouseButton), MiddleMouseButton = Viewport->KeyState(EKeys::MiddleMouseButton), RightMouseButton = Viewport->KeyState(EKeys::RightMouseButton);
3006 Возвращает RightMouseButton || (LeftMouseButton && MiddleMouseButton)
```

<a id="sym-1126155"></a>

## FEditorViewportClient::GetPivotForOrbit

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3009 · function

```
bool FEditorViewportClient::GetPivotForOrbit(FVector & Pivot) const
```

Возвращает результат ModeTools->GetPivotForOrbit с аргументами Pivot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3009–3012

```
3011 Возвращает ModeTools->GetPivotForOrbit(Pivot)
```

<a id="sym-1126156"></a>

## FEditorViewportClient::InputAxisForOrbit

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3014 · function

```
void FEditorViewportClient::InputAxisForOrbit(FViewport * InViewport,const FVector & DragDelta,FVector & Drag,FRotator & Rot)
```

AST · строки 3014–3182

```
3016 Объявляет — FVector OrbitPoint;
3017 Объявляет — bool bHasCustomOrbitPivot = GetPivotForOrbit(OrbitPoint);
3019 Если ( GetDefault<ULevelEditorViewportSettings>()->bOrbitCameraAroundSelection && IsOrbitRotationMode( InViewport ))
3021   Если (bHasCustomOrbitPivot)
3023     Записывает в DefaultOrbitLocation значение OrbitPoint
3028   Объявляет — const bool bEnable = false;
3029   Вызывает ToggleOrbitCamera(bEnable)
3031   Вызывает ConvertMovementToOrbitDragRot(DragDelta, Drag, Rot)
3033   Объявляет — const FRotator ViewRotation = GetViewRotation();
3036   Объявляет — const FVector LookAtOffset = GetLookAtLocation() - DefaultOrbitLocation;
3037   Объявляет — const FVector ViewLocationOffset = GetViewLocation() - DefaultOrbitLocation;
3040   Если (ViewRotation.Roll == 180.f)
3042     Записывает в Rot.Yaw значение -Rot.Yaw
3046   Объявляет — FRotator DeltaRotation(Rot.Pitch, Rot.Yaw, Rot.Roll);
3047   Объявляет — FRotator ViewRotationNoPitch = ViewRotation;
3048   Записывает в ViewRotationNoPitch.Pitch значение 0
3050   Объявляет — FTransform ViewRotationTransform = FTransform(ViewRotationNoPitch);
3051   Объявляет — FTransform DeltaRotationTransform = ViewRotationTransform.Inverse() * FTransform(DeltaRotation) * ViewRotationTransform;
3054   Объявляет — FRotator RotatedView = (FTransform(ViewRotation) * DeltaRotationTransform).Rotator();
3057   Если (FMath::IsNearlyEqual(FMath::Abs(RotatedView.Roll), 180.f, 1.f))
3059     Записывает в RotatedView.Roll значение 180.f
3061   Иначе
3061     Если (FMath::IsNearlyZero(RotatedView.Roll, 1.f))
3063       Записывает в RotatedView.Roll значение 0.f
3065     Иначе
3070       Объявляет — FVector ViewVector = ViewRotation.Vector();
3071       Объявляет — FVector RotatedViewVector = DeltaRotationTransform.TransformVector(ViewVector);
3072       Объявляет — FRotator RotatedViewRotator = RotatedViewVector.ToOrientationRotator();
3074       Записывает в RotatedView значение RotatedViewRotator + FRotator(0.f, -180.f, ViewRotation.Roll)
3077   Вызывает SetViewRotation(RotatedView)
3080   Объявляет — FVector RotatedLookAtOffset = DeltaRotationTransform.TransformVector(LookAtOffset);
3081   Объявляет — FVector RotatedLookAt = DefaultOrbitLocation + RotatedLookAtOffset;
3082   Вызывает SetLookAtLocation(RotatedLookAt)
3085   Объявляет — FVector RotatedViewOffset = DeltaRotationTransform.TransformVector(ViewLocationOffset);
3086   Объявляет — FVector RotatedViewLocation = DefaultOrbitLocation + RotatedViewOffset;
3087   Вызывает SetViewLocation(RotatedViewLocation)
3089   Вызывает FEditorViewportStats::Using(IsPerspective() ? FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_ORBIT_ROTATION : FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ORBIT_ROTATION)
3091   Если (IsPerspective())
3093     Вызывает PerspectiveCameraMoved()
3096 Иначе
3099   Объявляет — const bool bEnable=true;
3100   Вызывает ToggleOrbitCamera(bEnable)
3102   Объявляет — FRotator TempRot = GetViewRotation();
3104   Вызывает SetViewRotation( FRotator(0,90,0) )
3105   Вызывает ConvertMovementToOrbitDragRot(DragDelta, Drag, Rot)
3106   Вызывает SetViewRotation( TempRot )
3108   Записывает в Drag.X значение DragDelta.X
3110   Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
3111   Объявляет — const float CameraSpeedDistanceScale = ShouldScaleCameraSpeedByDistance() ? FMath::Min(FVector::Dist( GetViewLocation(), GetLookAtLocation() ) / 1000.f, 1000.f) : 1.0f;
3113   Если ( IsOrbitRotationMode( InViewport ) )
3115     Вызывает SetViewRotation( GetViewRotation() + FRotator( Rot.Pitch, -Rot.Yaw, Rot.Roll ) )
3116     Вызывает FEditorViewportStats::Using(IsPerspective() ? FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_ORBIT_ROTATION : FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ORBIT_ROTATION)
3121     Вызывает SetViewLocation(ViewTransform.ComputeOrbitMatrix().Inverse().GetOrigin())
3123   Иначе
3123     Если ( IsOrbitPanMode( InViewport ) )
3125       Объявляет — const bool bInvert = GetDefault<ULevelEditorViewportSettings>()->bInvertMiddleMousePan;
3127       Объявляет — const float CameraSpeed = GetCameraSpeed();
3128       Обновляет Drag операцией *= с CameraSpeed * CameraSpeedDistanceScale
3130       Объявляет — FVector DeltaLocation = bInvert ? FVector(Drag.X, 0, -Drag.Z ) : FVector(-Drag.X, 0, Drag.Z);
3132       Объявляет — FVector LookAt = ViewTransform.GetLookAt();
3134       Объявляет — FMatrix RotMat = FTranslationMatrix( -LookAt ) * FRotationMatrix( FRotator(0,GetViewRotation().Yaw,0) ) * FRotationMatrix( FRotator(0, 0, GetViewRotation().Pitch));
3139       Объявляет — FVector TransformedDelta = RotMat.InverseFast().TransformVector(DeltaLocation);
3141       Вызывает SetLookAtLocation( GetLookAtLocation() + TransformedDelta )
3142       Вызывает SetViewLocation(ViewTransform.ComputeOrbitMatrix().Inverse().GetOrigin())
3144       Вызывает FEditorViewportStats::Using(IsPerspective() ? FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_ORBIT_PAN : FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ORBIT_PAN)
3146     Иначе
3146       Если ( IsOrbitZoomMode( InViewport ) )
3148         Объявляет — const bool bInvertY = GetDefault<ULevelEditorViewportSettings>()->bInvertRightMouseDollyYAxis;
3150         Объявляет — const float CameraSpeed = GetCameraSpeed();
3151         Обновляет Drag операцией *= с CameraSpeed * CameraSpeedDistanceScale
3153         Объявляет — const FVector ViewLocation = GetViewLocation();
3154         Объявляет — const FVector LookAtLocation = GetLookAtLocation();
3155         Объявляет — const FVector DeltaToTarget = LookAtLocation - ViewLocation;
3157         Объявляет — const float DistanceToTarget = DeltaToTarget.Length();
3158         Объявляет — const float DeltaLength = bInvertY ? Drag.X + Drag.Y : Drag.X+ -Drag.Y;
3161         Объявляет — FVector DeltaLocation = FVector::UnitY() * FMath::Min(DeltaLength, DistanceToTarget);
3164         Объявляет — FMatrix RotMat = FTranslationMatrix( -LookAtLocation ) * FRotationMatrix( FRotator(0,GetViewRotation().Yaw,0) ) * FRotationMatrix( FRotator(0, 0, GetViewRotation().Pitch));
3169         Объявляет — FVector TransformedDelta = RotMat.InverseFast().TransformVector(DeltaLocation);
3171         Объявляет — FMatrix OrbitMatrix = ViewTransform.ComputeOrbitMatrix().InverseFast();
3172         Вызывает SetViewLocation( OrbitMatrix.GetOrigin() + TransformedDelta )
3174         Вызывает FEditorViewportStats::Using(IsPerspective() ? FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_ORBIT_ZOOM : FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ORBIT_ZOOM)
3177   Если ( IsPerspective() )
3179     Вызывает PerspectiveCameraMoved()
```

<a id="sym-1126157"></a>

## FEditorViewportClient::MarkMouseMovedSinceClick

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3187 · function

```
void FEditorViewportClient::MarkMouseMovedSinceClick()
```

AST · строки 3187–3199

```
3189 Если (!bHasMouseMovedSinceClick )
3191   Записывает в bHasMouseMovedSinceClick значение true
3193   Если (Viewport->IsCursorVisible() && Viewport->HasMouseCapture())
3196     Вызывает Viewport->UpdateMouseCursor(true)
```

<a id="sym-1126158"></a>

## FEditorViewportClient::IsUsingAbsoluteTranslation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3202 · function

```
bool FEditorViewportClient::IsUsingAbsoluteTranslation(bool bAlsoCheckAbsoluteRotation) const
```

AST · строки 3202–3222

```
3204 Объявляет — bool bIsHotKeyAxisLocked = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
3205 Объявляет — bool bCameraLockedToWidget = !(Widget && Widget->GetCurrentAxis() & EAxisList::Screen) && IsPrioritizedInputChordPressed(InputChordName_CameraLockedToWidget);
3207 Объявляет — bool bScreenSpaceTransformation = Widget && (Widget->GetCurrentAxis() == EAxisList::Screen) && GetWidgetMode() != UE::Widget::WM_Rotate;
3208 Объявляет — bool bAbsoluteMovementEnabled = GetDefault<ULevelEditorViewportSettings>()->bUseAbsoluteTranslation || bScreenSpaceTransformation;
3209 Объявляет — bool bCurrentWidgetSupportsAbsoluteMovement = FWidget::AllowsAbsoluteTranslationMovement( GetWidgetMode()) || bScreenSpaceTransformation;
3210 Объявляет — EAxisList::Type AxisType = Widget ? Widget->GetCurrentAxis() : EAxisList::None;
3212 Объявляет — bool bCurrentWidgetSupportsAbsoluteRotation = bAlsoCheckAbsoluteRotation ? FWidget::AllowsAbsoluteRotationMovement(GetWidgetMode(), AxisType) : false;
3213 Объявляет — bool bWidgetActivelyTrackingAbsoluteMovement = Widget && (Widget->GetCurrentAxis() != EAxisList::None);
3215 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
3216 Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton);
3217 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
3219 Объявляет — const bool bAnyMouseButtonsDown = (LeftMouseButtonDown || MiddleMouseButtonDown || RightMouseButtonDown);
3221 Возвращает (!bCameraLockedToWidget && !bIsHotKeyAxisLocked && bAbsoluteMovementEnabled && (bCurrentWidgetSupportsAbsoluteMovement || bCurrentWidgetSupportsAbsoluteRotation) && bWidgetActivelyTrackingAbsoluteMovement && !IsOrtho() && bAnyMouseButtonsDown)
```

<a id="sym-1126159"></a>

## FEditorViewportClient::IsFlightCameraActive

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3224 · function

```
bool FEditorViewportClient::IsFlightCameraActive() const
```

AST · строки 3224–3258

```
3226 Объявляет — bool bIsFlightMovementKey = false;
3227 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
3229   Объявляет — auto ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
3230   Обновляет bIsFlightMovementKey операцией |= с (Viewport->KeyState(FViewportNavigationCommands::Get().Forward->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().Backward->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().Left->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().Right->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().WorldUp->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().WorldDown->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().LocalUp->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().LocalDown->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().FovZoomIn->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().FovZoomOut->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().RotateUp->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().RotateDown->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().RotateLeft->GetActiveChord(ChordIndex)->Key) || Viewport->KeyState(FViewportNavigationCommands::Get().RotateRight->GetActiveChord(ChordIndex)->Key))
3245 Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
3248 Обновляет bIsFlightMovementKey операцией &= с (GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlType == WASD_Always) | bIsUsingTrackpad
3251 Обновляет bIsFlightMovementKey операцией |= с IsFlightCameraInputModeActive() && (GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlType == WASD_RMBOnly )
3253 Возвращает !(Viewport->KeyState( EKeys::LeftControl ) || Viewport->KeyState( EKeys::RightControl ) ) && !(Viewport->KeyState( EKeys::LeftShift ) || Viewport->KeyState( EKeys::RightShift ) ) && !(Viewport->KeyState( EKeys::LeftAlt ) || Viewport->KeyState( EKeys::RightAlt ) ) && bIsFlightMovementKey
```

<a id="sym-1126160"></a>

## FEditorViewportClient::HandleToggleShowFlag

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3260 · function

```
void FEditorViewportClient::HandleToggleShowFlag(FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

AST · строки 3260–3273

```
3262 Объявляет — const bool bOldState = EngineShowFlags.GetSingleFlag(EngineShowFlagIndex);
3263 Вызывает EngineShowFlags.SetSingleFlag(EngineShowFlagIndex, !bOldState)
3266 Если (EngineShowFlagIndex == FEngineShowFlags::EShowFlag::SF_Collision)
3268   Вызывает UpdateHiddenCollisionDrawing()
3272 Вызывает Invalidate()
```

<a id="sym-1126161"></a>

## FEditorViewportClient::HandleIsShowFlagEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3275 · function

```
bool FEditorViewportClient::HandleIsShowFlagEnabled(FEngineShowFlags::EShowFlag EngineShowFlagIndex) const
```

Возвращает результат EngineShowFlags.GetSingleFlag с аргументами EngineShowFlagIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3275–3278

```
3277 Возвращает EngineShowFlags.GetSingleFlag(EngineShowFlagIndex)
```

<a id="sym-1126162"></a>

## FEditorViewportClient::ChangeBufferVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3280 · function

```
void FEditorViewportClient::ChangeBufferVisualizationMode(FName InName)
```

AST · строки 3280–3284

```
3282 Вызывает SetViewMode(VMI_VisualizeBuffer)
3283 Записывает в CurrentBufferVisualizationMode значение InName
```

<a id="sym-1126163"></a>

## FEditorViewportClient::IsBufferVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3286 · function

```
bool FEditorViewportClient::IsBufferVisualizationModeSelected(FName InName) const
```

AST · строки 3286–3289

```
3288 Возвращает IsViewModeEnabled( VMI_VisualizeBuffer ) && CurrentBufferVisualizationMode == InName
```

<a id="sym-1126164"></a>

## FEditorViewportClient::GetCurrentBufferVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3291 · function

```
FText FEditorViewportClient::GetCurrentBufferVisualizationModeDisplayName() const
```

AST · строки 3291–3296

```
3293 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeBuffer), TEXT("In order to call GetCurrentBufferVisualizationMode(), first you must set ViewMode to VMI_VisualizeBuffer."))
3294 Возвращает (CurrentBufferVisualizationMode.IsNone() ? FBufferVisualizationData::GetMaterialDefaultDisplayName() : GetBufferVisualizationData().GetMaterialDisplayName(CurrentBufferVisualizationMode))
```

<a id="sym-1126165"></a>

## FEditorViewportClient::ChangeNaniteVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3298 · function

```
void FEditorViewportClient::ChangeNaniteVisualizationMode(FName InName)
```

AST · строки 3298–3302

```
3300 Вызывает SetViewMode(VMI_VisualizeNanite)
3301 Записывает в CurrentNaniteVisualizationMode значение InName
```

<a id="sym-1126166"></a>

## FEditorViewportClient::IsNaniteVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3304 · function

```
bool FEditorViewportClient::IsNaniteVisualizationModeSelected(FName InName) const
```

AST · строки 3304–3307

```
3306 Возвращает IsViewModeEnabled(VMI_VisualizeNanite) && CurrentNaniteVisualizationMode == InName
```

<a id="sym-1126167"></a>

## FEditorViewportClient::GetCurrentNaniteVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3309 · function

```
FText FEditorViewportClient::GetCurrentNaniteVisualizationModeDisplayName() const
```

AST · строки 3309–3313

```
3311 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeNanite), TEXT("In order to call GetCurrentNaniteVisualizationMode(), first you must set ViewMode to VMI_VisualizeNanite."))
3312 Возвращает GetNaniteVisualizationData().GetModeDisplayName(CurrentNaniteVisualizationMode)
```

<a id="sym-1126168"></a>

## FEditorViewportClient::ChangeLumenVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3315 · function

```
void FEditorViewportClient::ChangeLumenVisualizationMode(FName InName)
```

AST · строки 3315–3319

```
3317 Вызывает SetViewMode(VMI_VisualizeLumen)
3318 Записывает в CurrentLumenVisualizationMode значение InName
```

<a id="sym-1126169"></a>

## FEditorViewportClient::IsLumenVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3321 · function

```
bool FEditorViewportClient::IsLumenVisualizationModeSelected(FName InName) const
```

AST · строки 3321–3324

```
3323 Возвращает IsViewModeEnabled(VMI_VisualizeLumen) && CurrentLumenVisualizationMode == InName
```

<a id="sym-1126170"></a>

## FEditorViewportClient::GetCurrentLumenVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3326 · function

```
FText FEditorViewportClient::GetCurrentLumenVisualizationModeDisplayName() const
```

AST · строки 3326–3330

```
3328 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeLumen), TEXT("In order to call GetCurrentLumenVisualizationMode(), first you must set ViewMode to VMI_VisualizeLumen."))
3329 Возвращает GetLumenVisualizationData().GetModeDisplayName(CurrentLumenVisualizationMode)
```

<a id="sym-1126171"></a>

## FEditorViewportClient::ChangeMegaLightsVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3332 · function

```
void FEditorViewportClient::ChangeMegaLightsVisualizationMode(FName InName)
```

AST · строки 3332–3336

```
3334 Вызывает SetViewMode(VMI_VisualizeMegaLights)
3335 Записывает в CurrentMegaLightsVisualizationMode значение InName
```

<a id="sym-1126172"></a>

## FEditorViewportClient::IsMegaLightsVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3338 · function

```
bool FEditorViewportClient::IsMegaLightsVisualizationModeSelected(FName InName) const
```

AST · строки 3338–3341

```
3340 Возвращает IsViewModeEnabled(VMI_VisualizeMegaLights) && CurrentMegaLightsVisualizationMode == InName
```

<a id="sym-1126173"></a>

## FEditorViewportClient::GetCurrentMegaLightsVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3343 · function

```
FText FEditorViewportClient::GetCurrentMegaLightsVisualizationModeDisplayName() const
```

AST · строки 3343–3347

```
3345 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeMegaLights), TEXT("In order to call GetCurrentMegaLightsVisualizationMode(), first you must set ViewMode to VMI_VisualizeMegaLights."))
3346 Возвращает GetMegaLightsVisualizationData().GetModeDisplayName(CurrentMegaLightsVisualizationMode)
```

<a id="sym-1126174"></a>

## FEditorViewportClient::ChangeVirtualShadowMapVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3349 · function

```
void FEditorViewportClient::ChangeVirtualShadowMapVisualizationMode(FName InName)
```

AST · строки 3349–3354

```
3351 Объявляет — EViewModeIndex ViewModeIndex = GetVirtualShadowMapVisualizationData().GetViewModeIndexForVisualization(InName);
3352 Вызывает SetViewMode(ViewModeIndex)
3353 Записывает в CurrentVirtualShadowMapVisualizationMode значение InName
```

<a id="sym-1126175"></a>

## FEditorViewportClient::IsVirtualShadowMapVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3356 · function

```
bool FEditorViewportClient::IsVirtualShadowMapVisualizationModeSelected(FName InName) const
```

AST · строки 3356–3359

```
3358 Возвращает GetVirtualShadowMapVisualizationData().IsVSMViewMode(GetViewMode()) && CurrentVirtualShadowMapVisualizationMode == InName
```

<a id="sym-1126176"></a>

## FEditorViewportClient::GetCurrentVirtualShadowMapVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3361 · function

```
FText FEditorViewportClient::GetCurrentVirtualShadowMapVisualizationModeDisplayName() const
```

AST · строки 3361–3365

```
3363 Вызывает checkf(GetVirtualShadowMapVisualizationData().IsVSMViewMode(GetViewMode()), TEXT("In order to call GetCurrentVirtualShadowMapVisualizationMode(), the ViewMode must first be set to VMI_VisualizeVirtualShadowMap or another compatible one."))
3364 Возвращает GetVirtualShadowMapVisualizationData().GetModeDisplayName(CurrentVirtualShadowMapVisualizationMode)
```

<a id="sym-1126177"></a>

## FEditorViewportClient::ChangeVirtualTextureVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3367 · function

```
void FEditorViewportClient::ChangeVirtualTextureVisualizationMode(FName InName)
```

AST · строки 3367–3371

```
3369 Вызывает SetViewMode(VMI_VisualizeVirtualTexture)
3370 Записывает в CurrentVirtualTextureVisualizationMode значение InName
```

<a id="sym-1126178"></a>

## FEditorViewportClient::IsVirtualTextureVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3373 · function

```
bool FEditorViewportClient::IsVirtualTextureVisualizationModeSelected(FName InName) const
```

AST · строки 3373–3376

```
3375 Возвращает IsViewModeEnabled(VMI_VisualizeVirtualTexture) && CurrentVirtualTextureVisualizationMode == InName
```

<a id="sym-1126179"></a>

## FEditorViewportClient::GetCurrentVirtualTextureVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3378 · function

```
FText FEditorViewportClient::GetCurrentVirtualTextureVisualizationModeDisplayName() const
```

AST · строки 3378–3382

```
3380 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeVirtualTexture), TEXT("In order to call GetCurrentVirtualTextureVisualizationMode(), first you must set ViewMode to VMI_VisualizeVirtualTexture."))
3381 Возвращает GetVirtualTextureVisualizationData().GetModeDisplayName(CurrentVirtualTextureVisualizationMode)
```

<a id="sym-1126180"></a>

## FEditorViewportClient::ChangeActorColorationVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3384 · function

```
void FEditorViewportClient::ChangeActorColorationVisualizationMode(FName InName)
```

AST · строки 3384–3388

```
3386 Вызывает SetViewMode(VMI_VisualizeActorColoration)
3387 Вызывает FActorPrimitiveColorHandler::Get().SetActivePrimitiveColorHandler(InName, GWorld)
```

<a id="sym-1126181"></a>

## FEditorViewportClient::IsActorColorationVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3390 · function

```
bool FEditorViewportClient::IsActorColorationVisualizationModeSelected(FName InName) const
```

AST · строки 3390–3393

```
3392 Возвращает IsViewModeEnabled(VMI_VisualizeActorColoration) && FActorPrimitiveColorHandler::Get().GetActivePrimitiveColorHandler() == InName
```

<a id="sym-1126182"></a>

## FEditorViewportClient::GetCurrentActorColorationVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3395 · function

```
FText FEditorViewportClient::GetCurrentActorColorationVisualizationModeDisplayName() const
```

AST · строки 3395–3399

```
3397 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeActorColoration), TEXT("In order to call GetCurrentActorColorationVisualizationModeDisplayName(), first you must set ViewMode to VMI_VisualizeActorColoration."))
3398 Возвращает FActorPrimitiveColorHandler::Get().GetActivePrimitiveColorHandlerDisplayName()
```

<a id="sym-1126183"></a>

## FEditorViewportClient::ChangeSubstrateVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3401 · function

```
void FEditorViewportClient::ChangeSubstrateVisualizationMode(FName InName)
```

AST · строки 3401–3405

```
3403 Вызывает SetViewMode(VMI_VisualizeSubstrate)
3404 Записывает в CurrentSubstrateVisualizationMode значение InName
```

<a id="sym-1126184"></a>

## FEditorViewportClient::IsSubstrateVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3407 · function

```
bool FEditorViewportClient::IsSubstrateVisualizationModeSelected(FName InName) const
```

AST · строки 3407–3410

```
3409 Возвращает IsViewModeEnabled(VMI_VisualizeSubstrate) && CurrentSubstrateVisualizationMode == InName
```

<a id="sym-1126185"></a>

## FEditorViewportClient::GetCurrentSubstrateVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3412 · function

```
FText FEditorViewportClient::GetCurrentSubstrateVisualizationModeDisplayName() const
```

AST · строки 3412–3416

```
3414 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeSubstrate), TEXT("In order to call GetCurrentSubstrateVisualizationMode(), first you must set ViewMode to VMI_VisualizeSubstrate."))
3415 Возвращает GetSubstrateVisualizationData().GetModeDisplayName(CurrentSubstrateVisualizationMode)
```

<a id="sym-1126186"></a>

## FEditorViewportClient::ChangeGroomVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3418 · function

```
void FEditorViewportClient::ChangeGroomVisualizationMode(FName InName)
```

AST · строки 3418–3423

```
3420 Вызывает SetViewMode(VMI_VisualizeGroom)
3421 Записывает в CurrentGroomVisualizationMode значение InName
3422 Вызывает EngineShowFlags.SetShaderPrint(true)
```

<a id="sym-1126187"></a>

## FEditorViewportClient::IsGroomVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3425 · function

```
bool FEditorViewportClient::IsGroomVisualizationModeSelected(FName InName) const
```

AST · строки 3425–3428

```
3427 Возвращает IsViewModeEnabled(VMI_VisualizeGroom) && CurrentGroomVisualizationMode == InName
```

<a id="sym-1126188"></a>

## FEditorViewportClient::GetCurrentGroomVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3430 · function

```
FText FEditorViewportClient::GetCurrentGroomVisualizationModeDisplayName() const
```

AST · строки 3430–3434

```
3432 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeGroom), TEXT("In order to call GetCurrentGroomVisualizationMode(), first you must set ViewMode to VMI_VisualizeGroom."))
3433 Возвращает GetGroomVisualizationData().GetModeDisplayName(CurrentGroomVisualizationMode)
```

<a id="sym-1126189"></a>

## FEditorViewportClient::IsVisualizeCalibrationMaterialEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3435 · function

```
bool FEditorViewportClient::IsVisualizeCalibrationMaterialEnabled() const
```

AST · строки 3435–3444

```
3438 Объявляет — const URendererSettings* Settings = GetDefault<URendererSettings>();
3439 Вызывает check(Settings)
3441 Возвращает ((EngineShowFlags.VisualizeCalibrationCustom && Settings->VisualizeCalibrationCustomMaterialPath.IsValid()) || (EngineShowFlags.VisualizeCalibrationColor && Settings->VisualizeCalibrationColorMaterialPath.IsValid()) || (EngineShowFlags.VisualizeCalibrationGrayscale && Settings->VisualizeCalibrationGrayscaleMaterialPath.IsValid()))
```

<a id="sym-1126190"></a>

## FEditorViewportClient::ChangeRayTracingDebugVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3446 · function

```
void FEditorViewportClient::ChangeRayTracingDebugVisualizationMode(FName InName)
```

AST · строки 3446–3450

```
3448 Вызывает SetViewMode(VMI_RayTracingDebug)
3449 Записывает в CurrentRayTracingDebugVisualizationMode значение InName
```

<a id="sym-1126191"></a>

## FEditorViewportClient::IsRayTracingDebugVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3452 · function

```
bool FEditorViewportClient::IsRayTracingDebugVisualizationModeSelected(FName InName) const
```

AST · строки 3452–3455

```
3454 Возвращает IsViewModeEnabled(VMI_RayTracingDebug) && CurrentRayTracingDebugVisualizationMode == InName
```

<a id="sym-1126192"></a>

## FEditorViewportClient::ChangeGPUSkinCacheVisualizationMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3457 · function

```
void FEditorViewportClient::ChangeGPUSkinCacheVisualizationMode(FName InName)
```

AST · строки 3457–3461

```
3459 Вызывает SetViewMode(VMI_VisualizeGPUSkinCache)
3460 Записывает в CurrentGPUSkinCacheVisualizationMode значение InName
```

<a id="sym-1126193"></a>

## FEditorViewportClient::IsGPUSkinCacheVisualizationModeSelected

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3463 · function

```
bool FEditorViewportClient::IsGPUSkinCacheVisualizationModeSelected(FName InName) const
```

AST · строки 3463–3466

```
3465 Возвращает IsViewModeEnabled(VMI_VisualizeGPUSkinCache) && CurrentGPUSkinCacheVisualizationMode == InName
```

<a id="sym-1126194"></a>

## FEditorViewportClient::GetCurrentGPUSkinCacheVisualizationModeDisplayName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3468 · function

```
FText FEditorViewportClient::GetCurrentGPUSkinCacheVisualizationModeDisplayName() const
```

AST · строки 3468–3472

```
3470 Вызывает checkf(IsViewModeEnabled(VMI_VisualizeGPUSkinCache), TEXT("In order to call GetCurrentGPUSkinCacheVisualizationMode(), first you must set ViewMode to VMI_VisualizeGPUSkinCache."))
3471 Возвращает GetGPUSkinCacheVisualizationData().GetModeDisplayName(CurrentGPUSkinCacheVisualizationMode)
```

<a id="sym-1126195"></a>

## FEditorViewportClient::SupportsPreviewResolutionFraction

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3474 · function

```
bool FEditorViewportClient::SupportsPreviewResolutionFraction() const
```

AST с фрагментами · строки 3474–3511

```
3477 Выбор ветви — switch (GetViewMode())
3479   Ветка VMI_BrushWireframe
3480   Ветка VMI_Wireframe
3481     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS case VMI_LightComplexity: case VMI_LightmapDensity: case VMI_LitLightmapDensity: case VMI_ReflectionOverride: case VMI_StationaryLightOverlap: case VMI_CollisionPawn: case VMI_CollisionVisibility: case VMI_LODColoration: case VMI_PrimitiveDistanceAccuracy: case VMI_MeshUVDensityAccuracy: case VMI_HLODColoration: case VMI_GroupLODColoration: case VMI_VisualizeGPUSkinCache: case VMI_ShadowCasters: return false;
3502 Если (EngineShowFlags.VisualizeBuffer || EngineShowFlags.MeshEdges || EngineShowFlags.VisualizeNanite || IsVisualizeCalibrationMaterialEnabled())
3507   Возвращает false
3510 Возвращает true
```

<a id="sym-1126196"></a>

## FEditorViewportClient::GetViewStatusForScreenPercentage

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3513 · function

```
EViewStatusForScreenPercentage FEditorViewportClient::GetViewStatusForScreenPercentage() const
```

AST · строки 3513–3535

```
3515 Если (EngineShowFlags.PathTracing)
3517   Возвращает EViewStatusForScreenPercentage::PathTracer
3519 Иначе
3519   Если (EngineShowFlags.StereoRendering || EngineShowFlags.VREditing)
3521     Возвращает EViewStatusForScreenPercentage::VR
3523   Иначе
3523     Если (!bIsRealtime)
3525       Возвращает EViewStatusForScreenPercentage::NonRealtime
3527     Иначе
3527       Если (GetWorld() && GetWorld()->GetFeatureLevel() == ERHIFeatureLevel::ES3_1)
3529         Возвращает EViewStatusForScreenPercentage::Mobile
3531       Иначе
3533         Возвращает EViewStatusForScreenPercentage::Desktop
```

<a id="sym-1126197"></a>

## FEditorViewportClient::GetDefaultPrimaryResolutionFractionTarget

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3537 · function

```
float FEditorViewportClient::GetDefaultPrimaryResolutionFractionTarget() const
```

AST · строки 3537–3550

```
3539 Объявляет — FStaticResolutionFractionHeuristic StaticHeuristic;
3540 Вызывает StaticHeuristic.Settings.PullEditorRenderingSettings(GetViewStatusForScreenPercentage())
3542 Если (SupportsLowDPIPreview() && IsLowDPIPreview())
3544   Записывает в StaticHeuristic.SecondaryViewFraction значение GetDPIDerivedResolutionFraction()
3547 Записывает в StaticHeuristic.TotalDisplayedPixelCount значение FMath::Max(Viewport->GetSizeXY().X * Viewport->GetSizeXY().Y, 1)
3548 Записывает в StaticHeuristic.DPIScale значение GetDPIScale()
3549 Возвращает StaticHeuristic.ResolveResolutionFraction()
```

<a id="sym-1126198"></a>

## FEditorViewportClient::IsPreviewingScreenPercentage

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3552 · function

```
bool FEditorViewportClient::IsPreviewingScreenPercentage() const
```

AST · строки 3552–3555

```
3554 Возвращает bIsPreviewingResolutionFraction
```

<a id="sym-1126199"></a>

## FEditorViewportClient::SetPreviewingScreenPercentage

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3557 · function

```
void FEditorViewportClient::SetPreviewingScreenPercentage(bool bIsPreviewing)
```

Выполняет присваивание bIsPreviewingResolutionFraction из bIsPreviewing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3557–3560

```
3559 Записывает в bIsPreviewingResolutionFraction значение bIsPreviewing
```

<a id="sym-1126200"></a>

## FEditorViewportClient::GetPreviewScreenPercentage

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3562 · function

```
int32 FEditorViewportClient::GetPreviewScreenPercentage() const
```

AST · строки 3562–3579

```
3564 Объявляет — float ResolutionFraction = 1.0f;
3565 Если (PreviewResolutionFraction.IsSet())
3567   Записывает в ResolutionFraction значение PreviewResolutionFraction.GetValue()
3569 Иначе
3571   Записывает в ResolutionFraction значение GetDefaultPrimaryResolutionFractionTarget()
3575 Возвращает FMath::RoundToInt(FMath::Clamp( ResolutionFraction, ISceneViewFamilyScreenPercentage::kMinTSRResolutionFraction, ISceneViewFamilyScreenPercentage::kMaxTSRResolutionFraction) * 100.0f)
```

<a id="sym-1126201"></a>

## FEditorViewportClient::SetPreviewScreenPercentage

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3581 · function

```
void FEditorViewportClient::SetPreviewScreenPercentage(int32 PreviewScreenPercentage)
```

AST · строки 3581–3587

```
3583 Записывает в PreviewResolutionFraction значение FMath::Clamp( PreviewScreenPercentage / 100.0f, ISceneViewFamilyScreenPercentage::kMinTSRResolutionFraction, ISceneViewFamilyScreenPercentage::kMaxTSRResolutionFraction)
```

<a id="sym-1126202"></a>

## FEditorViewportClient::SupportsLowDPIPreview

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3589 · function

```
bool FEditorViewportClient::SupportsLowDPIPreview() const
```

AST · строки 3589–3592

```
3591 Возвращает GetDPIDerivedResolutionFraction() < 1.0f
```

<a id="sym-1126203"></a>

## FEditorViewportClient::IsLowDPIPreview

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3594 · function

```
bool FEditorViewportClient::IsLowDPIPreview() const
```

AST · строки 3594–3601

```
3596 Если (SceneDPIMode == ESceneDPIMode::EditorDefault)
3598   Возвращает GetDefaultLowDPIPreviewValue()
3600 Возвращает SceneDPIMode == ESceneDPIMode::EmulateLowDPI
```

<a id="sym-1126204"></a>

## FEditorViewportClient::SetLowDPIPreview

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3603 · function

```
void FEditorViewportClient::SetLowDPIPreview(bool LowDPIPreview)
```

AST · строки 3603–3613

```
3605 Если (LowDPIPreview == GetDefaultLowDPIPreviewValue())
3607   Записывает в SceneDPIMode значение ESceneDPIMode::EditorDefault
3609 Иначе
3611   Записывает в SceneDPIMode значение LowDPIPreview ? ESceneDPIMode::EmulateLowDPI : ESceneDPIMode::HighDPI
```

<a id="sym-1126205"></a>

## FEditorViewportClient::ShouldScaleCameraSpeedByDistance

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3615 · function

```
bool FEditorViewportClient::ShouldScaleCameraSpeedByDistance() const
```

AST · строки 3615–3618

```
3617 Возвращает GetDefault<ULevelEditorViewportSettings>()->bUseDistanceScaledCameraSpeed
```

<a id="sym-1126206"></a>

## FEditorViewportClient::InputKey

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3620 · function

```
bool FEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

Возвращает результат Internal_InputKey с аргументами EventArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3620–3623

```
3622 Возвращает Internal_InputKey(EventArgs)
```

<a id="sym-1126207"></a>

## FEditorViewportClient::Internal_InputKey

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3625 · function

```
bool FEditorViewportClient::Internal_InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 3625–3803

```
3627 Если (bDisableInput)
3629   Возвращает true
3632 Объявляет — const FKey& Key = EventArgs.Key;
3633 Объявляет — const EInputEvent& Event = EventArgs.Event;
3634 Объявляет — const FViewport* InViewport = EventArgs.Viewport;
3636 Объявляет — bool bRouteToToolsContext = !bIsTracking || ModeTools->UsesViewportITF();
3645 Если (ModeTools->InputKey(this, Viewport, Key, Event, bRouteToToolsContext))
3647   Записывает в RequiredCursorVisibiltyAndAppearance.bDontResetCursor значение true
3648   Вызывает UpdateRequiredCursorVisibility()
3649   Вызывает ApplyRequiredCursorVisibility(true)
3651   Возвращает true
3654 Если (GetViewportNavigationHelper()->bIsMouseLooking)
3656   Возвращает true
3659 Объявляет — const FInputEventState InputState(EventArgs.Viewport, Key, Event);
3661 Объявляет — bool bHandled = false;
3663 Объявляет — const bool bEnableGizmos = UEditorInteractiveGizmoManager::AreEditorGizmosAllowed(ModeTools.Get());
3665 Если ((IsOrtho() || InputState.IsAltButtonPressed()) && (Key == EKeys::Left || Key == EKeys::Right || Key == EKeys::Up || Key == EKeys::Down) && !bEnableGizmos)
3667   Вызывает NudgeSelectedObjects(InputState)
3669   Записывает в bHandled значение true
3671 Иначе
3671   Если (Key == EKeys::Escape && Event == IE_Pressed && bIsTracking)
3674     Вызывает AbortTracking()
3675     Записывает в bHandled значение true
3679 Если (!ModeTools->UsesViewportITF())
3681   Если (!InputState.IsAltButtonPressed() && InputState.IsCtrlButtonPressed() && !InputState.IsButtonPressed(EKeys::LeftMouseButton) && !InputState.IsButtonPressed(EKeys::MiddleMouseButton) && InputState.IsButtonPressed(EKeys::RightMouseButton) && IsOrtho())
3688     Вызывает ModeTools->SetWidgetModeOverride(UE::Widget::WM_Rotate)
3690   Иначе
3692     Вызывает ModeTools->SetWidgetModeOverride(UE::Widget::WM_None)
3696 Если (FCachedJoystickState* JoystickState = GetJoystickState(EventArgs.InputDevice.GetId()))
3698   Вызывает JoystickState->KeyEventValues.Add(Key, Event)
3701 Объявляет — const bool bWasCursorVisible = InViewport->IsCursorVisible();
3702 Объявляет — const bool bWasSoftwareCursorVisible = InViewport->IsSoftwareCursorVisible();
3704 Записывает в RequiredCursorVisibiltyAndAppearance.bDontResetCursor значение false
3705 Вызывает UpdateRequiredCursorVisibility()
3707 Если ( bWasCursorVisible != RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible || bWasSoftwareCursorVisible != RequiredCursorVisibiltyAndAppearance.bSoftwareCursorVisible )
3709   Записывает в bHandled значение true
3714 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags ) .SetRealtimeUpdate( IsRealtime() ) );
3719 Объявляет — FSceneView* View = CalcSceneView( &ViewFamily );
3722 Если (!InputState.IsAnyMouseButtonDown())
3724   Записывает в bHasMouseMovedSinceClick значение false
3727 Объявляет — const bool bIsMultiMouseButtonInteractionEnabled = IsViewportInteractionEnabled(ModeTools.Get(), UE::Editor::ViewportInteractions::CameraDrag);
3730 Если (!bIsMultiMouseButtonInteractionEnabled)
3733   Если ( InputState.IsAnyMouseButtonDown() && (Event == IE_Pressed || Event == IE_Released) && (InputState.IsMouseButtonEvent() || InputState.IsCtrlButtonEvent() || InputState.IsAltButtonEvent() || InputState.IsShiftButtonEvent() ) )
3737     Вызывает StartTrackingDueToInput( InputState, *View )
3738     Возвращает true
3742 Объявляет — const bool bIsITFSingleClickEnabled = IsViewportInteractionGroupEnabled(ModeTools.Get(), UE::Editor::ViewportInteractions::ViewportClick);
3745 Если ( bIsTracking && !InputState.IsAnyMouseButtonDown() && InputState.IsMouseButtonEvent() && !bIsITFSingleClickEnabled)
3748   Вызывает ProcessClickInViewport( InputState, *View )
3751   Вызывает StopTracking()
3753   Обновляет bHandled операцией |= с true
3757 Если ( Event == IE_DoubleClick )
3759   Вызывает ProcessDoubleClickInViewport( InputState, *View )
3760   Возвращает true
3763 Если ( ( Key == EKeys::MouseScrollUp || Key == EKeys::MouseScrollDown || Key == EKeys::Add || Key == EKeys::Subtract ) && (Event == IE_Pressed || Event == IE_Repeat ) && IsOrtho() )
3765   Вызывает OnOrthoZoom( InputState )
3766   Обновляет bHandled операцией |= с true
3768   Если ( Key == EKeys::MouseScrollUp || Key == EKeys::MouseScrollDown )
3770     Вызывает FEditorViewportStats::Using(FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_SCROLL)
3773 Иначе
3773   Если ( ( Key == EKeys::MouseScrollUp || Key == EKeys::MouseScrollDown ) && Event == IE_Pressed && IsPerspective() )
3777     Если ( IsFlightCameraInputModeActive() )
3779       Вызывает OnChangeCameraSpeed( InputState )
3781     Иначе
3783       Вызывает OnDollyPerspectiveCamera( InputState )
3785       Вызывает FEditorViewportStats::Using(FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_SCROLL)
3788     Обновляет bHandled операцией |= с true
3790   Иначе
3790     Если ( IsFlightCameraActive() && Event != IE_Repeat )
3796       Вызывает MouseDeltaTracker->SetExternalMovement()
3797       Обновляет bHandled операцией |= с true
3801 Вызывает ApplyRequiredCursorVisibility( true )
3802 Возвращает bHandled
```

<a id="sym-1126208"></a>

## FEditorViewportClient::StopTracking

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3806 · function

```
void FEditorViewportClient::StopTracking()
```

AST · строки 3806–3843

```
3808 Если ( bIsTracking && !bIsTrackingBeingStopped )
3810   Записывает в bIsTrackingBeingStopped значение true
3812   Записывает в DragStartView значение nullptr
3813   Если (DragStartViewFamily != nullptr)
3815     Операция — delete DragStartViewFamily
3816     Записывает в DragStartViewFamily значение nullptr
3818   Вызывает MouseDeltaTracker->EndTracking( this )
3820   Вызывает Widget->SetCurrentAxis( EAxisList::None )
3824   Объявляет — constexpr bool bForceChildViewportRedraw = true;
3825   Объявляет — constexpr bool bInvalidateHitProxies = true;
3826   Вызывает Invalidate(bForceChildViewportRedraw, bInvalidateHitProxies)
3828   Вызывает SetRequiredCursorOverride( false )
3830   Записывает в bWidgetAxisControlledByDrag значение false
3834   Объявляет — HHitProxy* HitProxy = Viewport->GetHitProxy(CachedMouseX,CachedMouseY);
3835   Вызывает CheckHoveredHitProxy(HitProxy)
3837   Записывает в bIsTracking значение false
3838   Записывает в bIsTrackingBeingStopped значение false
3841 Записывает в bHasMouseMovedSinceClick значение false
3842 Записывает в bDraggingByHandle значение false
```

<a id="sym-1126209"></a>

## FEditorViewportClient::AbortTracking

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3845 · function

```
void FEditorViewportClient::AbortTracking()
```

Передаёт управление StopTracking без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3845–3848

```
3847 Вызывает StopTracking()
```

<a id="sym-1126210"></a>

## FEditorViewportClient::IsInImmersiveViewport

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3850 · function

```
bool FEditorViewportClient::IsInImmersiveViewport() const
```

AST · строки 3850–3853

```
3852 Возвращает ImmersiveDelegate.IsBound() ? ImmersiveDelegate.Execute() : false
```

<a id="sym-1126211"></a>

## FEditorViewportClient::StartTrackingDueToInput

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3855 · function

```
void FEditorViewportClient::StartTrackingDueToInput(const struct FInputEventState & InputState,FSceneView & View)
```

AST · строки 3855–3939

```
3859 Объявляет — EInputEvent Event = InputState.GetInputEvent();
3860 Объявляет — FViewport* InputStateViewport = InputState.GetViewport();
3861 Объявляет — FKey Key = InputState.GetKey();
3863 Объявляет — bool bIsRedundantModifierEvent = ( InputState.IsAltButtonEvent() && ( ( Event != IE_Released ) == IsAltPressed() ) ) || ( InputState.IsCtrlButtonEvent() && ( ( Event != IE_Released ) == IsCtrlPressed() ) ) || ( InputState.IsShiftButtonEvent() && ( ( Event != IE_Released ) == IsShiftPressed() ) );
3868 Если ( MouseDeltaTracker->UsingDragTool() && InputState.IsLeftMouseButtonPressed() && Event != IE_Released )
3870   Записывает в bIsRedundantModifierEvent значение true
3873 Объявляет — const int32 HitX = InputStateViewport->GetMouseX();
3874 Объявляет — const int32 HitY = InputStateViewport->GetMouseY();
3878 Записывает в LastMouseX значение HitX
3879 Записывает в LastMouseY значение HitY
3883 Если ( !bIsRedundantModifierEvent )
3885   Объявляет — const bool bWasTracking = bIsTracking;
3888   Если ( bIsTracking )
3890     Вызывает MouseDeltaTracker->EndTracking( this )
3891     Записывает в bIsTracking значение false
3892     Вызывает CheckHoveredHitProxy(Viewport->GetHitProxy(CachedMouseX, CachedMouseY))
3895   Записывает в bDraggingByHandle значение (Widget && Widget->GetCurrentAxis() != EAxisList::None)
3897   Если ( Event == IE_Pressed )
3900     Записывает в GEditor->MouseMovement значение FVector::ZeroVector
3904   Если ( Widget && ( !bDraggingByHandle && InputState.IsCtrlButtonPressed() ) )
3906     Записывает в bWidgetAxisControlledByDrag значение false
3907     Вызывает Widget->SetCurrentAxis( EAxisList::None )
3909   Объявляет — const bool bNudge = false;
3910   Вызывает MouseDeltaTracker->StartTracking( this, HitX, HitY, InputState, bNudge, !bWasTracking )
3911   Записывает в bIsTracking значение true
3914   Если ( bDraggingByHandle == true )
3917     Если ( bWidgetAxisControlledByDrag == false )
3919       Вызывает MouseDeltaTracker->ResetUsedDragModifier()
3922     Вызывает SetRequiredCursorOverride( true , EMouseCursor::CardinalCross )
3926   Если (InputState.IsAnyMouseButtonDown() && Widget)
3928     Вызывает Widget->ResetInitialTranslationOffset()
3932   Если ( InputStateViewport->HasFocus() || InputStateViewport->HasMouseCapture())
3935     Вызывает UpdateRequiredCursorVisibility()
3938 Вызывает ApplyRequiredCursorVisibility( true )
```

<a id="sym-1126212"></a>

## FEditorViewportClient::ProcessClickInViewport

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3943 · function

```
void FEditorViewportClient::ProcessClickInViewport(const FInputEventState & InputState,FSceneView & View)
```

AST · строки 3943–3974

```
3946 Если ( !MouseDeltaTracker->UsingDragTool() )
3948   Объявляет — EInputEvent Event = InputState.GetInputEvent();
3949   Объявляет — FViewport* InputStateViewport = InputState.GetViewport();
3950   Объявляет — FKey Key = InputState.GetKey();
3952   Объявляет — const int32 HitX = InputStateViewport->GetMouseX();
3953   Объявляет — const int32 HitY = InputStateViewport->GetMouseY();
3956   Объявляет — FVector RawMouseDelta = MouseDeltaTracker->GetRawDelta();
3961   Объявляет — bool bNoMouseMovment = RawMouseDelta.SizeSquared() < MOUSE_CLICK_DRAG_DELTA && GEditor->MouseMovement.SizeSquared() < MOUSE_CLICK_DRAG_DELTA;
3964   Если ( bNoMouseMovment && !MouseDeltaTracker->WasExternalMovement() )
3966     Объявляет — TRefCountPtr<HHitProxy> HitProxy = InputStateViewport->GetHitProxy(HitX,HitY);
3969     Вызывает InputStateViewport->SetPreCaptureMousePosFromSlateCursor()
3970     Вызывает ProcessClick(View,HitProxy,Key,Event,HitX,HitY)
```

<a id="sym-1126213"></a>

## FEditorViewportClient::IsAltPressed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3976 · function

```
bool FEditorViewportClient::IsAltPressed() const
```

AST · строки 3976–3979

```
3978 Возвращает Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt)
```

<a id="sym-1126214"></a>

## FEditorViewportClient::IsCtrlPressed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3981 · function

```
bool FEditorViewportClient::IsCtrlPressed() const
```

AST · строки 3981–3984

```
3983 Возвращает Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl)
```

<a id="sym-1126215"></a>

## FEditorViewportClient::IsShiftPressed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3986 · function

```
bool FEditorViewportClient::IsShiftPressed() const
```

AST · строки 3986–3989

```
3988 Возвращает Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift)
```

<a id="sym-1126216"></a>

## FEditorViewportClient::IsCmdPressed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3991 · function

```
bool FEditorViewportClient::IsCmdPressed() const
```

AST · строки 3991–3994

```
3993 Возвращает Viewport->KeyState(EKeys::LeftCommand) || Viewport->KeyState(EKeys::RightCommand)
```

<a id="sym-1126217"></a>

## FEditorViewportClient::IsCommandChordPressed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 3996 · function

```
bool FEditorViewportClient::IsCommandChordPressed(const TSharedPtr<FUICommandInfo> InCommand,FKey InOptionalKey) const
```

AST · строки 3996–4013

```
3998 Объявляет — bool bIsChordPressed = false;
4000 Цикл — for (uint32 i = 0; i < static_cast<uint32>(EMultipleKeyBindingIndex::NumChords); ++i)
4002   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex> (i);
4003   Объявляет — const FInputChord& Chord = *InCommand->GetActiveChord(ChordIndex);
4005   Обновляет bIsChordPressed операцией |= с Chord.IsValidChord() && (Chord.NeedsControl() == IsCtrlPressed()) && (Chord.NeedsAlt() == IsAltPressed()) && (Chord.NeedsShift() == IsShiftPressed()) && (Chord.NeedsCommand() == IsCmdPressed()) && (InOptionalKey.IsValid() ? (Chord.Key == InOptionalKey) : Viewport->KeyState(Chord.Key))
4012 Возвращает bIsChordPressed
```

<a id="sym-1126218"></a>

## FEditorViewportClient::RegisterPrioritizedInputChord

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4015 · function

```
void FEditorViewportClient::RegisterPrioritizedInputChord(const FPrioritizedInputChord & InInputChord)
```

AST · строки 4015–4020

```
4017 Объявляет — const int32 PreceedingElementIndex = PrioritizedInputChords.FindLastByPredicate([InInputChord](const FPrioritizedInputChord& Element) { return Element.Priority < InInputChord.Priority; });
4018 Объявляет — const int32 TargetElementIndex = (PreceedingElementIndex != INDEX_NONE) ? PreceedingElementIndex + 1 : 0;
4019 Вызывает PrioritizedInputChords.Insert(InInputChord, TargetElementIndex)
```

<a id="sym-1126219"></a>

## FEditorViewportClient::RegisterPrioritizedInputChord::__anon64d60dfb0202

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4017 · function

```
FEditorViewportClient::RegisterPrioritizedInputChord::__anon64d60dfb0202(const FPrioritizedInputChord& Element)
```

Лямбда AST · строки 4017–4017

```
4017 Захват лямбды — [InInputChord]
4017 Возвращает Element.Priority < InInputChord.Priority
```

<a id="sym-1126220"></a>

## FEditorViewportClient::UnregisterPrioritizedInputChord

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4022 · function

```
void FEditorViewportClient::UnregisterPrioritizedInputChord(const FName InInputChordName)
```

AST · строки 4022–4025

```
4024 Вызывает PrioritizedInputChords.RemoveAll([InInputChordName](const FPrioritizedInputChord& Element) { return Element.Name == InInputChordName; })
```

<a id="sym-1126221"></a>

## FEditorViewportClient::UnregisterPrioritizedInputChord::__anon64d60dfb0302

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4024 · function

```
FEditorViewportClient::UnregisterPrioritizedInputChord::__anon64d60dfb0302(const FPrioritizedInputChord& Element)
```

Лямбда AST · строки 4024–4024

```
4024 Захват лямбды — [InInputChordName]
4024 Возвращает Element.Name == InInputChordName
```

<a id="sym-1126222"></a>

## FEditorViewportClient::IsPrioritizedInputChordPressed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4027 · function

```
bool FEditorViewportClient::IsPrioritizedInputChordPressed(const FName InInputChordName) const
```

AST · строки 4027–4058

```
4029 Объявляет — EModifierKey::Type ConsumedModifiers = EModifierKey::None;
4030 Объявляет — TArray<FKey> ConsumedKeys;
4033 Перебор — for (const FPrioritizedInputChord& PrioritizedInputChord : PrioritizedInputChords)
4035   Объявляет — const FInputChord& Chord = PrioritizedInputChord.InputChord;
4037   Объявляет — bool IsPressed = true;
4038   Обновляет IsPressed операцией &= с !Chord.Key.IsValid() || (!ConsumedKeys.Contains(Chord.Key) && Viewport->KeyState(Chord.Key))
4039   Обновляет IsPressed операцией &= с !Chord.NeedsControl() || (!(ConsumedModifiers & EModifierKey::Control) && IsCtrlPressed())
4040   Обновляет IsPressed операцией &= с !Chord.NeedsAlt() || (!(ConsumedModifiers & EModifierKey::Alt) && IsAltPressed())
4041   Обновляет IsPressed операцией &= с !Chord.NeedsShift() || (!(ConsumedModifiers & EModifierKey::Shift) && IsShiftPressed())
4042   Обновляет IsPressed операцией &= с !Chord.NeedsCommand() || (!(ConsumedModifiers & EModifierKey::Command) && IsCmdPressed())
4044   Если (IsPressed)
4047     Если (Chord.Key.IsValid())
4047       Вызывает ConsumedKeys.Add(Chord.Key)
4048     Обновляет ConsumedModifiers операцией |= с EModifierKey::FromBools(Chord.NeedsControl(), Chord.NeedsAlt(), Chord.NeedsShift(), Chord.NeedsCommand())
4051   Если (PrioritizedInputChord.Name == InInputChordName)
4053     Возвращает IsPressed
4057 Возвращает false
```

<a id="sym-1126223"></a>

## FEditorViewportClient::ProcessDoubleClickInViewport

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4060 · function

```
void FEditorViewportClient::ProcessDoubleClickInViewport(const struct FInputEventState & InputState,FSceneView & View)
```

AST · строки 4060–4089

```
4063 Если ( bIsTracking )
4065   Вызывает MouseDeltaTracker->EndTracking( this )
4066   Записывает в bIsTracking значение false
4069 Объявляет — FViewport* InputStateViewport = InputState.GetViewport();
4070 Объявляет — EInputEvent Event = InputState.GetInputEvent();
4071 Объявляет — FKey Key = InputState.GetKey();
4073 Объявляет — const int32 HitX = InputStateViewport->GetMouseX();
4074 Объявляет — const int32 HitY = InputStateViewport->GetMouseY();
4076 Вызывает MouseDeltaTracker->StartTracking( this, HitX, HitY, InputState )
4077 Записывает в bIsTracking значение true
4078 Записывает в GEditor->MouseMovement значение FVector::ZeroVector
4079 Объявляет — TRefCountPtr<HHitProxy> HitProxy = InputStateViewport->GetHitProxy(HitX,HitY);
4080 Вызывает ProcessClick(View,HitProxy,Key,Event,HitX,HitY)
4081 Вызывает MouseDeltaTracker->EndTracking( this )
4082 Записывает в bIsTracking значение false
4085 Записывает в bWidgetAxisControlledByDrag значение false
4086 Вызывает MouseDeltaTracker->ResetUsedDragModifier()
4087 Вызывает SetRequiredCursor(true, false)
4088 Вызывает ApplyRequiredCursorVisibility()
```

<a id="sym-1126224"></a>

## FEditorViewportClient::ShouldUseMoveCanvasMovement

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4095 · function

```
bool FEditorViewportClient::ShouldUseMoveCanvasMovement() const
```

AST · строки 4095–4133

```
4097 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton) ? true : false;
4098 Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton) ? true : false;
4099 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton) ? true : false;
4100 Объявляет — const bool bMouseButtonDown = (LeftMouseButtonDown || MiddleMouseButtonDown || RightMouseButtonDown );
4102 Объявляет — const bool AltDown = IsAltPressed();
4103 Объявляет — const bool ShiftDown = IsShiftPressed();
4104 Объявляет — const bool ControlDown = IsCtrlPressed();
4107 Если (GetDefault<ULevelEditorViewportSettings>()->bPanMovesCanvas && IsOrtho() && bMouseButtonDown)
4110   Если ( !MouseDeltaTracker->UsingDragTool() && AltDown == false && ShiftDown == false && ControlDown == false && (Widget->GetCurrentAxis() == EAxisList::None) && (LeftMouseButtonDown ^ RightMouseButtonDown))
4112     Возвращает true
4116   Если ( ( AltDown == false && ShiftDown == false && ( LeftMouseButtonDown ^ RightMouseButtonDown ) ) && ( ( GetWidgetMode() == UE::Widget::WM_Translate && Widget->GetCurrentAxis() != EAxisList::None ) || ( GetWidgetMode() == UE::Widget::WM_TranslateRotateZ && Widget->GetCurrentAxis() != EAxisList::ZRotation && Widget->GetCurrentAxis() != EAxisList::None ) || ( GetWidgetMode() == UE::Widget::WM_2D && Widget->GetCurrentAxis() != EAxisList::Rotate2D && Widget->GetCurrentAxis() != EAxisList::None ) ) )
4121     Возвращает true
4126   Возвращает false
4128 Иначе
4131   Возвращает false
```

<a id="sym-1126225"></a>

## FEditorViewportClient::DrawAxes

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4135 · function

```
void FEditorViewportClient::DrawAxes(FViewport * InViewport,FCanvas * Canvas,const FRotator * InRotation,EAxisList::Type InAxis)
```

AST · строки 4135–4258

```
4137 Объявляет — FMatrix ViewTM = FMatrix::Identity;
4138 Если ( bUsingOrbitCamera)
4140   Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
4141   Записывает в ViewTM значение FRotationMatrix(ViewTransform.ComputeOrbitMatrix().InverseFast().Rotator())
4143 Иначе
4145   Записывает в ViewTM значение FRotationMatrix( GetViewRotation() )
4149 Если ( InRotation )
4151   Записывает в ViewTM значение FRotationMatrix( *InRotation )
4154 Объявляет — const int32 SizeY = InViewport->GetSizeXY().Y / Canvas->GetDPIScale();
4156 Объявляет — const FIntPoint AxisOrigin(45.0f, SizeY - 45.0f);
4157 Объявляет — const float AxisSize = 25.0f;
4159 Объявляет — UFont* Font = GEngine->GetSmallFont();
4160 Объявляет — int32 XL, YL;
4161 Вызывает StringSize(Font, XL, YL, TEXT("Z"))
4163 Объявляет — FVector AxisVec;
4164 Объявляет — FVector TextVec;
4165 Объявляет — FIntPoint AxisEnd;
4166 Объявляет — FIntPoint TextCenter;
4167 Объявляет — const float TextDistance = 12.0f;
4168 Объявляет — FCanvasLineItem LineItem;
4169 Записывает в LineItem.LineThickness значение 1.0f
4170 Объявляет — FCanvasTextItem TextItem( FVector2D::ZeroVector, FText::GetEmpty(), Font, FLinearColor::White );
4171 Объявляет — const FVector2D InsideCenterSize = FVector2D(2, 2);
4172 Объявляет — FCanvasTileItem InsideTileItem(FVector2D::ZeroVector, InsideCenterSize, FLinearColor(0.2f, 0.2f, 0.2f));
4173 Объявляет — const FVector2D OutsideCenterSize = FVector2D(4, 4);
4174 Объявляет — FCanvasTileItem OutsideTileItem(FVector2D::ZeroVector, OutsideCenterSize, FLinearColor(0.05f, 0.05f, 0.05f));
4176 Объявляет — auto GetShadowColor = [](const FLinearColor& Color) -> FLinearColor { FLinearColor ColorHSV = Color.LinearRGBToHSV(); ColorHSV.B *= .2f; return ColorHSV.HSVToLinearRGB(); };
4184 Объявляет — const FLinearColor XBaseColor = AxisDisplayInfo::GetAxisColor(EAxisList::Forward);
4185 Объявляет — const FLinearColor XShadowColor = GetShadowColor(XBaseColor);
4186 Объявляет — const FLinearColor YBaseColor = AxisDisplayInfo::GetAxisColor(EAxisList::Left);
4187 Объявляет — const FLinearColor YShadowColor = GetShadowColor(YBaseColor);
4188 Объявляет — const FLinearColor ZBaseColor = AxisDisplayInfo::GetAxisColor(EAxisList::Up);
4189 Объявляет — const FLinearColor ZShadowColor = GetShadowColor(ZBaseColor);
4191 Объявляет — auto GetShadowOffset = [this](FIntPoint EndPoint, FIntPoint OriginPoint) -> FIntPoint { int32 X = (FMath::Abs(EndPoint.X - OriginPoint.X) > FMath::Abs(EndPoint.Y - OriginPoint.Y)) ? 0 : 1; int32 Y = (FMath::Abs(EndPoint.X - OriginPoint.X) > FMath::Abs(EndPoint.Y - OriginPoint.Y)) ? 1 : 0; return FIntPoint(X, Y); };
4198 Если ((InAxis & EAxisList::X) == EAxisList::X || (InAxis & EAxisList::Forward) == EAxisList::Forward)
4200   Записывает в AxisVec значение AxisSize * ViewTM.InverseTransformVector( FVector(1,0,0) )
4201   Записывает в AxisEnd значение AxisOrigin + FIntPoint( AxisVec.Y, -AxisVec.Z )
4202   Записывает в TextVec значение (AxisSize + TextDistance) * ViewTM.InverseTransformVector(FVector(1, 0, 0))
4203   Записывает в TextCenter значение AxisOrigin + FIntPoint(TextVec.Y, -TextVec.Z)
4204   Вызывает LineItem.SetColor(XShadowColor)
4205   Вызывает LineItem.Draw(Canvas, AxisOrigin + GetShadowOffset(AxisEnd, AxisOrigin), AxisEnd + GetShadowOffset(AxisEnd, AxisOrigin))
4206   Вызывает LineItem.SetColor(XBaseColor)
4207   Вызывает LineItem.Draw( Canvas, AxisOrigin, AxisEnd )
4208   Записывает в TextItem.Text значение AxisDisplayInfo::GetAxisDisplayNameShort(EAxisList::Forward)
4209   Вызывает TextItem.SetColor(XBaseColor)
4210   Вызывает TextItem.EnableShadow(XShadowColor)
4211   Вызывает TextItem.Draw( Canvas, FVector2D(TextCenter.X - 0.5*XL, TextCenter.Y - 0.5*YL) )
4214 Если ((InAxis & EAxisList::Y) == EAxisList::Y || (InAxis & EAxisList::Left) == EAxisList::Left)
4217   Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
4219     Записывает в AxisVec значение AxisSize * ViewTM.InverseTransformVector(FVector(0, -1, 0))
4220     Записывает в TextVec значение (AxisSize + TextDistance) * ViewTM.InverseTransformVector(FVector(0, -1, 0))
4222   Иначе
4224     Записывает в AxisVec значение AxisSize * ViewTM.InverseTransformVector( FVector(0,1,0) )
4225     Записывает в TextVec значение (AxisSize + TextDistance) * ViewTM.InverseTransformVector(FVector(0, 1, 0))
4228   Записывает в AxisEnd значение AxisOrigin + FIntPoint( AxisVec.Y, -AxisVec.Z )
4229   Записывает в TextCenter значение AxisOrigin + FIntPoint(TextVec.Y, -TextVec.Z)
4230   Вызывает LineItem.SetColor(YShadowColor)
4231   Вызывает LineItem.Draw(Canvas, AxisOrigin + GetShadowOffset(AxisEnd, AxisOrigin), AxisEnd + GetShadowOffset(AxisEnd, AxisOrigin))
4232   Вызывает LineItem.SetColor(YBaseColor)
4233   Вызывает LineItem.Draw( Canvas, AxisOrigin, AxisEnd )
4234   Записывает в TextItem.Text значение AxisDisplayInfo::GetAxisDisplayNameShort(EAxisList::Left)
4235   Вызывает TextItem.SetColor(YBaseColor)
4236   Вызывает TextItem.EnableShadow(YShadowColor)
4237   Вызывает TextItem.Draw( Canvas, FVector2D(TextCenter.X - 0.5*XL, TextCenter.Y - 0.5*YL) )
4240 Если ((InAxis & EAxisList::Z) == EAxisList::Z || (InAxis & EAxisList::Up) == EAxisList::Up)
4242   Записывает в AxisVec значение AxisSize * ViewTM.InverseTransformVector( FVector(0,0,1) )
4243   Записывает в AxisEnd значение AxisOrigin + FIntPoint( AxisVec.Y, -AxisVec.Z )
4244   Записывает в TextVec значение (AxisSize + TextDistance) * ViewTM.InverseTransformVector(FVector(0, 0, 1))
4245   Записывает в TextCenter значение AxisOrigin + FIntPoint(TextVec.Y, -TextVec.Z)
4246   Вызывает LineItem.SetColor(ZShadowColor)
4247   Вызывает LineItem.Draw(Canvas, AxisOrigin + GetShadowOffset(AxisEnd, AxisOrigin), AxisEnd + GetShadowOffset(AxisEnd, AxisOrigin))
4248   Вызывает LineItem.SetColor(ZBaseColor)
4249   Вызывает LineItem.Draw( Canvas, AxisOrigin, AxisEnd )
4250   Записывает в TextItem.Text значение AxisDisplayInfo::GetAxisDisplayNameShort(EAxisList::Up)
4251   Вызывает TextItem.SetColor(ZBaseColor)
4252   Вызывает TextItem.EnableShadow(ZShadowColor)
4253   Вызывает TextItem.Draw( Canvas, FVector2D(TextCenter.X - 0.5*XL, TextCenter.Y - 0.5*YL) )
4256 Вызывает OutsideTileItem.Draw(Canvas, FIntPoint(AxisOrigin.X - FMath::Floor(OutsideCenterSize.X * 0.5), AxisOrigin.Y - FMath::Floor(OutsideCenterSize.Y * 0.5)))
4257 Вызывает InsideTileItem.Draw(Canvas, FIntPoint(AxisOrigin.X - FMath::Floor(InsideCenterSize.X * 0.5), AxisOrigin.Y - FMath::Floor(InsideCenterSize.Y * 0.5) ))
```

<a id="sym-1126226"></a>

## FEditorViewportClient::DrawAxes::__anon64d60dfb0402

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4177 · function

```
FLinearColor FEditorViewportClient::DrawAxes::__anon64d60dfb0402(const FLinearColor& Color)
```

Лямбда AST · строки 4177–4181

```
4176 Захват лямбды — []
4178 Объявляет — FLinearColor ColorHSV = Color.LinearRGBToHSV();
4179 Обновляет ColorHSV.B операцией *= с .2f
4180 Возвращает ColorHSV.HSVToLinearRGB()
```

<a id="sym-1126227"></a>

## FEditorViewportClient::DrawAxes::__anon64d60dfb0502

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4192 · function

```
FIntPoint FEditorViewportClient::DrawAxes::__anon64d60dfb0502(FIntPoint EndPoint, FIntPoint OriginPoint)
```

Лямбда AST · строки 4192–4196

```
4191 Захват лямбды — [this]
4193 Объявляет — int32 X = (FMath::Abs(EndPoint.X - OriginPoint.X) > FMath::Abs(EndPoint.Y - OriginPoint.Y)) ? 0 : 1;
4194 Объявляет — int32 Y = (FMath::Abs(EndPoint.X - OriginPoint.X) > FMath::Abs(EndPoint.Y - OriginPoint.Y)) ? 1 : 0;
4195 Возвращает FIntPoint(X, Y)
```

<a id="sym-1126228"></a>

## FEditorViewportClient::UnrealUnitsToSiUnits

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4261 · function

```
FString FEditorViewportClient::UnrealUnitsToSiUnits(float UnrealUnits)
```

AST · строки 4261–4310

```
4264 Обновляет UnrealUnits операцией *= с 10.f
4266 Объявляет — const int32 OrderOfMagnitude = UnrealUnits > 0 ? FMath::TruncToInt(FMath::LogX(10.0f, UnrealUnits)) : 0;
4269 Объявляет — const int32 Exponent = (OrderOfMagnitude - 6) / 3;
4270 Объявляет — const FString ExponentString = Exponent > 0 ? FString::Printf(TEXT("e+%d"), Exponent*3) : TEXT("");
4272 Объявляет — float ScaledNumber = UnrealUnits;
4275 Объявляет — const int32 OrderOfThousands = OrderOfMagnitude / 3;
4276 Если (OrderOfThousands != 0)
4279   Обновляет ScaledNumber операцией /= с FMath::Pow(1000.f, OrderOfThousands)
4283 Объявляет — const TCHAR* Approximation = TEXT("");
4285 Объявляет — const int32 ScaledOrder = OrderOfMagnitude % (FMath::Max(OrderOfThousands, 1) * 3);
4286 Объявляет — const float RoundingDivisor = FMath::Pow(10.f, ScaledOrder) / 10.f;
4287 Объявляет — const int32 Rounded = FMath::TruncToInt(ScaledNumber / RoundingDivisor) * RoundingDivisor;
4288 Если (ScaledNumber - Rounded > KINDA_SMALL_NUMBER)
4290   Записывает в ScaledNumber значение Rounded
4291   Записывает в Approximation значение TEXT("~")
4295 Если (OrderOfMagnitude <= 2)
4298   Обновляет ScaledNumber операцией /= с 10
4301 Объявляет — static const TCHAR* UnitText[] = { TEXT("cm"), TEXT("m"), TEXT("km") };
4302 Если (FMath::Fmod(ScaledNumber, 1.f) > KINDA_SMALL_NUMBER)
4304   Возвращает FString::Printf(TEXT("%s%.1f%s%s"), Approximation, ScaledNumber, *ExponentString, UnitText[FMath::Min(OrderOfThousands, 2)])
4306 Иначе
4308   Возвращает FString::Printf(TEXT("%s%d%s%s"), Approximation, FMath::TruncToInt(ScaledNumber), *ExponentString, UnitText[FMath::Min(OrderOfThousands, 2)])
```

<a id="sym-1126229"></a>

## FEditorViewportClient::DrawScaleUnits

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4312 · function

```
void FEditorViewportClient::DrawScaleUnits(FViewport * InViewport,FCanvas * Canvas,const FSceneView & InView)
```

AST · строки 4312–4348

```
4314 Объявляет — const float UnitsPerPixel = GetOrthoUnitsPerPixel(InViewport) * Canvas->GetDPIScale();
4317 Объявляет — static const int32 ApproxTargetMarkerWidthPx = 100;
4318 Объявляет — const float SegmentWidthUnits = UnitsPerPixel > 0 ? FMath::Pow(10.f, FMath::RoundToFloat(FMath::LogX(10.f, UnitsPerPixel * ApproxTargetMarkerWidthPx))) : 0.f;
4320 Объявляет — const FString DisplayText = UnrealUnitsToSiUnits(SegmentWidthUnits);
4322 Объявляет — UFont* Font = GEngine->GetTinyFont();
4323 Объявляет — int32 TextWidth, TextHeight;
4324 Вызывает StringSize(Font, TextWidth, TextHeight, *DisplayText)
4327 Объявляет — const FIntPoint StartPoint(130, InViewport->GetSizeXY().Y/Canvas->GetDPIScale() - 45);
4328 Объявляет — const FIntPoint EndPoint = StartPoint + (UnitsPerPixel != 0 ? FIntPoint(SegmentWidthUnits / UnitsPerPixel, 0) : FIntPoint(0,0));
4331 Объявляет — FLinearColor HSVBackground = InView.BackgroundColor.LinearRGBToHSV().CopyWithNewOpacity(1.f);
4332 Объявляет — const int32 Sign = (0.5f - HSVBackground.B) / FMath::Abs(HSVBackground.B - 0.5f);
4333 Записывает в HSVBackground.B значение HSVBackground.B + Sign*0.4f
4334 Объявляет — const FLinearColor SegmentColor = HSVBackground.HSVToLinearRGB();
4336 Объявляет — const FIntPoint VerticalTickOffset(0, -3);
4339 Объявляет — FCanvasLineItem LineItem;
4340 Вызывает LineItem.SetColor(SegmentColor)
4341 Вызывает LineItem.Draw(Canvas, StartPoint, StartPoint + VerticalTickOffset)
4342 Вызывает LineItem.Draw(Canvas, StartPoint, EndPoint)
4343 Вызывает LineItem.Draw(Canvas, EndPoint, EndPoint + VerticalTickOffset)
4346 Объявляет — FCanvasTextItem TextItem(EndPoint + FIntPoint(-(TextWidth + 3), -TextHeight), FText::FromString(DisplayText), Font, SegmentColor);
4347 Вызывает TextItem.Draw(Canvas)
```

<a id="sym-1126230"></a>

## FEditorViewportClient::OnOrthoZoom

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4350 · function

```
void FEditorViewportClient::OnOrthoZoom(const struct FInputEventState & InputState,float Scale)
```

AST · строки 4350–4442

```
4352 Объявляет — FViewport* InputStateViewport = InputState.GetViewport();
4353 Объявляет — FKey Key = InputState.GetKey();
4356 Объявляет — float NewOrthoRatio = 1 + ((25 * Scale) / CAMERA_ZOOM_DAMPEN);
4357 Если ( Key == EKeys::MouseScrollUp || Key == EKeys::Add )
4359   Записывает в NewOrthoRatio значение 1 / NewOrthoRatio
4363 Объявляет — int32 ViewportWidth = InputStateViewport->GetSizeXY().X;
4364 Объявляет — int32 ViewportHeight = InputStateViewport->GetSizeXY().Y;
4366 Объявляет — FVector OldOffsetFromCenter;
4368 Объявляет — const bool bCenterZoomAroundCursor = GetDefault<ULevelEditorViewportSettings>()->bCenterZoomAroundCursor && (Key == EKeys::MouseScrollDown || Key == EKeys::MouseScrollUp );
4370 Если (bCenterZoomAroundCursor)
4376   Объявляет — int32 CenterX = InputStateViewport->GetMouseX();
4377   Объявляет — int32 CenterY = InputStateViewport->GetMouseY();
4378   Если (ShouldUseMoveCanvasMovement())
4381     Записывает в CenterX значение LastMouseX
4382     Записывает в CenterY значение LastMouseY
4384   Объявляет — int32 DeltaFromCenterX = -(CenterX - (ViewportWidth>>1));
4385   Объявляет — int32 DeltaFromCenterY = (CenterY - (ViewportHeight>>1));
4387   Выбор ветви — switch( GetViewportType() )
4389     Ветка LVT_OrthoTop
4390       Вызывает OldOffsetFromCenter.Set(-DeltaFromCenterY, -DeltaFromCenterX , 0.0f)
4391       Выходит из ближайшего цикла или switch — break;
4392     Ветка LVT_OrthoLeft
4393       Вызывает OldOffsetFromCenter.Set(DeltaFromCenterX, 0.0f, DeltaFromCenterY)
4394       Выходит из ближайшего цикла или switch — break;
4395     Ветка LVT_OrthoBack
4396       Вызывает OldOffsetFromCenter.Set(0.0f, DeltaFromCenterX, DeltaFromCenterY)
4397       Выходит из ближайшего цикла или switch — break;
4398     Ветка LVT_OrthoBottom
4399       Вызывает OldOffsetFromCenter.Set(-DeltaFromCenterY, DeltaFromCenterX, 0.0f)
4400       Выходит из ближайшего цикла или switch — break;
4401     Ветка LVT_OrthoRight
4402       Вызывает OldOffsetFromCenter.Set(-DeltaFromCenterX, 0.0f, DeltaFromCenterY)
4403       Выходит из ближайшего цикла или switch — break;
4404     Ветка LVT_OrthoFront
4405       Вызывает OldOffsetFromCenter.Set(0.0f, -DeltaFromCenterX, DeltaFromCenterY)
4406       Выходит из ближайшего цикла или switch — break;
4407     Ветка LVT_OrthoFreelook
4409       Выходит из ближайшего цикла или switch — break;
4410     Ветка LVT_Perspective
4411       Выходит из ближайшего цикла или switch — break;
4416 Объявляет — const float OldUnitsPerPixel = GetOrthoUnitsPerPixel(Viewport);
4419 Объявляет — const float Zoom = GetOrthoZoom() * NewOrthoRatio;
4420 Вызывает SetOrthoZoom( FMath::Clamp<float>( Zoom, GetMinimumOrthoZoom(), MAX_ORTHOZOOM ) )
4422 Если (bCenterZoomAroundCursor)
4425   Объявляет — FVector FinalDelta = (GetOrthoUnitsPerPixel(Viewport) - OldUnitsPerPixel)*OldOffsetFromCenter;
4428   Вызывает SetViewLocation( GetViewLocation() + FinalDelta )
4431 Объявляет — const bool bInvalidateViews = true;
4434 Вызывает UpdateLinkedOrthoViewports( bInvalidateViews )
4436 Объявляет — const bool bInvalidateHitProxies = true;
4438 Вызывает Invalidate( bInvalidateViews, bInvalidateHitProxies )
4441 Вызывает MouseDeltaTracker->SetExternalMovement()
```

<a id="sym-1126231"></a>

## FEditorViewportClient::OnDollyPerspectiveCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4444 · function

```
void FEditorViewportClient::OnDollyPerspectiveCamera(const FInputEventState & InputState)
```

AST с фрагментами · строки 4444–4471

```
4446 Объявляет — FKey Key = InputState.GetKey();
4449 Объявляет — FVector Drag(0,0,0);
4451 Объявляет — const FRotator& ViewRotation = GetViewRotation();
4452 Записывает в Drag.X значение FMath::Cos( ViewRotation.Yaw * PI / 180.f ) * FMath::Cos( ViewRotation.Pitch * PI / 180.f )
4453 Записывает в Drag.Y значение FMath::Sin( ViewRotation.Yaw * PI / 180.f ) * FMath::Cos( ViewRotation.Pitch * PI / 180.f )
4454 Записывает в Drag.Z значение FMath::Sin( ViewRotation.Pitch * PI / 180.f )
4456 Если ( Key == EKeys::MouseScrollDown )
4458   Записывает в Drag значение -Drag
4461 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const float CameraSpeed = GetCameraSpeed(GetDefault<ULevelEditorViewportSettings>()->MouseScrollCameraSpeed);
4463 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Drag *= CameraSpeed * 32.f;
4466 Объявляет — const bool bDollyCamera = true;
4467 Вызывает MoveViewportCamera( Drag, FRotator::ZeroRotator, bDollyCamera )
4468 Вызывает Invalidate( true, true )
4470 Вызывает FEditorDelegates::OnDollyPerspectiveCamera.Broadcast(Drag, ViewIndex)
```

<a id="sym-1126232"></a>

## FEditorViewportClient::OnChangeCameraSpeed

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4473 · function

```
void FEditorViewportClient::OnChangeCameraSpeed(const struct FInputEventState & InputState)
```

AST · строки 4473–4490

```
4475 Объявляет — FKey Key = InputState.GetKey();
4477 Объявляет — FEditorViewportCameraSpeedSettings SpeedSettings = GetCameraSpeedSettings();
4479 Объявляет — const float Speed = SpeedSettings.GetCurrentSpeed();
4481 Объявляет — float Delta = Speed * 0.1f;
4482 Если (Key == EKeys::MouseScrollDown)
4484   Обновляет Delta операцией *= с -1.0f
4487 Вызывает SpeedSettings.SetCurrentSpeed(Speed + Delta)
4489 Вызывает SetCameraSpeedSettings(SpeedSettings)
```

<a id="sym-1126233"></a>

## FEditorViewportClient::AddReferencedObjects

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4492 · function

```
void FEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 4492–4513

```
4494 Вызывает Collector.AddReferencedObject(ViewportInteraction)
4496 Если ( PreviewScene )
4498   Вызывает PreviewScene->AddReferencedObjects( Collector )
4501 Если (ViewState.GetReference())
4503   Вызывает ViewState.GetReference()->AddReferencedObjects(Collector)
4506 Перебор — for (FSceneViewStateReference &StereoViewState : StereoViewStates)
4508   Если (StereoViewState.GetReference())
4510     Вызывает StereoViewState.GetReference()->AddReferencedObjects(Collector)
```

<a id="sym-1126234"></a>

## FEditorViewportClient::GetReferencerName

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4515 · function

```
FString FEditorViewportClient::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEditorViewportClient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4515–4518

```
4517 Возвращает TEXT("FEditorViewportClient")
```

<a id="sym-1126235"></a>

## FEditorViewportClient::ProcessClick

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4520 · function

```
void FEditorViewportClient::ProcessClick(class FSceneView & View,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 4520–4524

```
4522 Объявляет — const FViewportClick Click(&View, this, Key, Event, HitX, HitY);
4523 Вызывает ModeTools->HandleClick(this, HitProxy, Click)
```

<a id="sym-1126236"></a>

## FEditorViewportClient::InputWidgetDelta

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4526 · function

```
bool FEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST · строки 4526–4544

```
4528 Если (ModeTools->InputDelta(this, Viewport, Drag, Rot, Scale))
4530   Если (ModeTools->AllowWidgetMove())
4532     Обновляет ModeTools->PivotLocation операцией += с Drag
4533     Обновляет ModeTools->SnappedLocation операцией += с Drag
4537   Вызывает ApplyDeltaToRotateWidget(Rot)
4538   Возвращает true
4540 Иначе
4542   Возвращает false
```

<a id="sym-1126237"></a>

## FEditorViewportClient::SetWidgetMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4546 · function

```
void FEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

AST · строки 4546–4575

```
4549 Если (TSharedPtr<SEditorViewport> EditorViewportWidgetPinned = EditorViewportWidget.Pin())
4551   Если (!EditorViewportWidgetPinned->IsVisible() || EditorViewportWidgetPinned->GetVisibility() != EVisibility::Visible)
4553     Завершает вызов без значения
4556 Иначе
4558   Завершает вызов без значения
4561 Если (!ModeTools->IsTracking() && !IsFlightCameraActive())
4563   Вызывает ModeTools->SetWidgetMode(NewMode)
4567   Вызывает Viewport->InvalidateHitProxy()
4568   Записывает в bShouldCheckHitProxy значение true
4571   Вызывает ModeTools->BroadcastWidgetModeChanged(NewMode)
4574 Вызывает RedrawAllViewportsIntoThisScene()
```

<a id="sym-1126238"></a>

## FEditorViewportClient::CanSetWidgetMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4577 · function

```
bool FEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

AST · строки 4577–4580

```
4579 Возвращает ModeTools->UsesTransformWidget(NewMode) == true
```

<a id="sym-1126239"></a>

## FEditorViewportClient::GetWidgetMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4582 · function

```
UE::Widget::EWidgetMode FEditorViewportClient::GetWidgetMode() const
```

Возвращает результат ModeTools->GetWidgetMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4582–4585

```
4584 Возвращает ModeTools->GetWidgetMode()
```

<a id="sym-1126240"></a>

## FEditorViewportClient::GetWidgetLocation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4587 · function

```
FVector FEditorViewportClient::GetWidgetLocation() const
```

Возвращает результат ModeTools->GetWidgetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4587–4590

```
4589 Возвращает ModeTools->GetWidgetLocation()
```

<a id="sym-1126241"></a>

## FEditorViewportClient::GetWidgetCoordSystem

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4592 · function

```
FMatrix FEditorViewportClient::GetWidgetCoordSystem() const
```

Возвращает результат ModeTools->GetCustomInputCoordinateSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4592–4595

```
4594 Возвращает ModeTools->GetCustomInputCoordinateSystem()
```

<a id="sym-1126242"></a>

## FEditorViewportClient::GetLocalCoordinateSystem

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4597 · function

```
FMatrix FEditorViewportClient::GetLocalCoordinateSystem() const
```

Возвращает результат ModeTools->GetLocalCoordinateSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4597–4600

```
4599 Возвращает ModeTools->GetLocalCoordinateSystem()
```

<a id="sym-1126243"></a>

## FEditorViewportClient::SetWidgetCoordSystemSpace

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4602 · function

```
void FEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

AST · строки 4602–4606

```
4604 Вызывает ModeTools->SetCoordSystem(NewCoordSystem)
4605 Вызывает RedrawAllViewportsIntoThisScene()
```

<a id="sym-1126244"></a>

## FEditorViewportClient::GetWidgetCoordSystemSpace

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4608 · function

```
ECoordSystem FEditorViewportClient::GetWidgetCoordSystemSpace() const
```

Возвращает результат ModeTools->GetCoordSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4608–4611

```
4610 Возвращает ModeTools->GetCoordSystem()
```

<a id="sym-1126245"></a>

## FEditorViewportClient::ApplyDeltaToRotateWidget

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4613 · function

```
void FEditorViewportClient::ApplyDeltaToRotateWidget(const FRotator & InRot)
```

AST · строки 4613–4626

```
4616 Если (!InRot.IsZero())
4618   Объявляет — FRotator TranslateRotateWidgetRotation(0, ModeTools->TranslateRotateXAxisAngle, 0);
4619   Обновляет TranslateRotateWidgetRotation операцией += с InRot
4620   Записывает в ModeTools->TranslateRotateXAxisAngle значение TranslateRotateWidgetRotation.Yaw
4622   Объявляет — FRotator Widget2DRotation(ModeTools->TranslateRotate2DAngle, 0, 0);
4623   Обновляет Widget2DRotation операцией += с InRot
4624   Записывает в ModeTools->TranslateRotate2DAngle значение Widget2DRotation.Pitch
```

<a id="sym-1126246"></a>

## FEditorViewportClient::RedrawAllViewportsIntoThisScene

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4628 · function

```
void FEditorViewportClient::RedrawAllViewportsIntoThisScene()
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4628–4631

```
4630 Вызывает Invalidate()
```

<a id="sym-1126247"></a>

## FEditorViewportClient::GetScene

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4633 · function

```
FSceneInterface * FEditorViewportClient::GetScene() const
```

AST · строки 4633–4642

```
4635 Объявляет — UWorld* World = GetWorld();
4636 Если ( World )
4638   Возвращает World->Scene
4641 Возвращает NULL
```

<a id="sym-1126248"></a>

## FEditorViewportClient::GetWorld

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4644 · function

```
UWorld * FEditorViewportClient::GetWorld() const
```

AST · строки 4644–4657

```
4646 Объявляет — UWorld* OutWorldPtr = NULL;
4648 Если ( PreviewScene )
4650   Записывает в OutWorldPtr значение PreviewScene->GetWorld()
4652 Если ( OutWorldPtr == NULL )
4654   Записывает в OutWorldPtr значение GWorld
4656 Возвращает OutWorldPtr
```

<a id="sym-1126249"></a>

## FEditorViewportClient::DrawCanvas

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4659 · function

```
void FEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 4659–4666

```
4662 Вызывает Canvas.DrawShadowedString(4, 4, *ModeTools->InfoString, GEngine->GetSmallFont(), FColor::White)
4665 Вызывает RenderDragTool(&View, &Canvas)
```

<a id="sym-1126250"></a>

## FEditorViewportClient::SetupViewForRendering

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4668 · function

```
void FEditorViewportClient::SetupViewForRendering(FSceneViewFamily & ViewFamily,FSceneView & View)
```

AST · строки 4668–4771

```
4670 Если (ViewFamily.EngineShowFlags.Wireframe)
4673   Записывает в View.DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
4674   Записывает в View.SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
4676 Иначе
4676   Если (ViewFamily.EngineShowFlags.OverrideDiffuseAndSpecular)
4678     Записывает в View.DiffuseOverrideParameter значение FVector4f(GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f)
4679     Записывает в View.SpecularOverrideParameter значение FVector4f(.1f, .1f, .1f, 0.0f)
4681   Иначе
4681     Если (ViewFamily.EngineShowFlags.LightingOnlyOverride)
4683       Записывает в View.DiffuseOverrideParameter значение FVector4f(GEngine->LightingOnlyBrightness.R, GEngine->LightingOnlyBrightness.G, GEngine->LightingOnlyBrightness.B, 0.0f)
4684       Записывает в View.SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
4686     Иначе
4686       Если (ViewFamily.EngineShowFlags.ReflectionOverride)
4688         Записывает в View.DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
4689         Записывает в View.SpecularOverrideParameter значение FVector4f(1, 1, 1, 0.0f)
4690         Записывает в View.NormalOverrideParameter значение FVector4f(0, 0, 1, 0.0f)
4691         Записывает в View.RoughnessOverrideParameter значение FVector2f(0.0f, 0.0f)
4694 Если (!ViewFamily.EngineShowFlags.Diffuse)
4696   Записывает в View.DiffuseOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
4699 Если (!ViewFamily.EngineShowFlags.Specular)
4701   Записывает в View.SpecularOverrideParameter значение FVector4f(0.f, 0.f, 0.f, 0.f)
4704 Если (!ViewFamily.EngineShowFlags.MaterialNormal)
4706   Записывает в View.NormalOverrideParameter значение FVector4f(0.0f, 0.0f, 1.0f, 0.0f)
4709 Если (!ViewFamily.EngineShowFlags.MaterialAmbientOcclusion)
4711   Записывает в View.AmbientOcclusionOverrideParameter значение FVector2f(1.0f, 0.0f)
4714 Записывает в View.CurrentBufferVisualizationMode значение CurrentBufferVisualizationMode
4715 Записывает в View.CurrentNaniteVisualizationMode значение CurrentNaniteVisualizationMode
4716 Записывает в View.CurrentLumenVisualizationMode значение CurrentLumenVisualizationMode
4717 Записывает в View.CurrentMegaLightsVisualizationMode значение CurrentMegaLightsVisualizationMode
4718 Записывает в View.CurrentSubstrateVisualizationMode значение CurrentSubstrateVisualizationMode
4719 Записывает в View.CurrentGroomVisualizationMode значение CurrentGroomVisualizationMode
4720 Записывает в View.CurrentVirtualShadowMapVisualizationMode значение CurrentVirtualShadowMapVisualizationMode
4721 Записывает в View.CurrentVirtualTextureVisualizationMode значение CurrentVirtualTextureVisualizationMode
4722 Записывает в View.CurrentGPUSkinCacheVisualizationMode значение CurrentGPUSkinCacheVisualizationMode
4723 Записывает в View.CurrentRayTracingDebugVisualizationMode значение CurrentRayTracingDebugVisualizationMode
4726 Записывает в GetMeshEdgesViewSettings(View).Opacity значение WireframeOpacity
4729 Объявляет — FPixelInspectorModule& PixelInspectorModule = FModuleManager::LoadModuleChecked<FPixelInspectorModule>(TEXT("PixelInspectorModule"));
4730 Объявляет — bool IsInspectorActive = PixelInspectorModule.IsPixelInspectorEnable();
4731 Объявляет — FIntPoint InspectViewportPos = FIntPoint(-1, -1);
4732 Если (IsInspectorActive)
4734   Если (CurrentMousePos == FIntPoint(-1, -1))
4736     Объявляет — uint32 CoordinateViewportId = 0;
4737     Вызывает PixelInspectorModule.GetCoordinatePosition(InspectViewportPos, CoordinateViewportId)
4739     Объявляет — bool IsCoordinateInViewport = InspectViewportPos.X <= Viewport->GetSizeXY().X && InspectViewportPos.Y <= Viewport->GetSizeXY().Y;
4740     Записывает в IsInspectorActive значение IsCoordinateInViewport && (CoordinateViewportId == View.State->GetViewKey())
4741     Если (IsInspectorActive)
4743       Вызывает PixelInspectorModule.SetViewportInformation(View.State->GetViewKey(), Viewport->GetSizeXY())
4746   Иначе
4748     Записывает в InspectViewportPos значение CurrentMousePos
4749     Вызывает PixelInspectorModule.SetViewportInformation(View.State->GetViewKey(), Viewport->GetSizeXY())
4750     Вызывает PixelInspectorModule.SetCoordinatePosition(InspectViewportPos, false)
4753 Записывает в View.bUsePixelInspector значение IsInspectorActive
4755 Если (IsInspectorActive)
4758   Объявляет — FSceneInterface *SceneInterface = GetScene();
4760   Объявляет — FVector2f InspectViewportUV = FVector2f(InspectViewportPos.X + 0.5f, InspectViewportPos.Y + 0.5f);
4761   Обновляет InspectViewportUV операцией -= с FVector2f(View.UnscaledViewRect.Min)
4762   Обновляет InspectViewportUV операцией /= с FVector2f(View.UnscaledViewRect.Size())
4764   Вызывает PixelInspectorModule.CreatePixelInspectorRequest(FDeprecateSlateVector2D(InspectViewportUV), View.State->GetViewKey(), SceneInterface, bInGameViewMode, View.State->GetPreExposure())
4766 Иначе
4766   Если (!View.bUsePixelInspector && CurrentMousePos != FIntPoint(-1, -1))
4769     Вызывает PixelInspectorRealtimeManagement(this, true)
```

<a id="sym-1126251"></a>

## FEditorViewportClient::Draw

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 4773 · function

```
void FEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 4773–5079

```
4775 Объявляет — FViewport* ViewportBackup = Viewport;
4776 Записывает в Viewport значение InViewport ? InViewport : Viewport
4778 Объявляет — UWorld* World = GetWorld();
4779 Объявляет — FGameTime Time;
4780 Если (!World || (GetScene() != World->Scene) || UseAppTime())
4782   Записывает в Time значение FGameTime::GetTimeSinceAppStart()
4784 Иначе
4786   Записывает в Time значение World->GetTime()
4790 Если (World && World->IsPreparingMapChange())
4792   Завершает вызов без значения
4796 Объявляет — const bool bStereoRendering = GEngine->IsStereoscopic3D(InViewport);
4797 Если (FCanvas* DebugCanvas = Viewport->GetDebugCanvas())
4799   Вызывает DebugCanvas->SetScaledToRenderTarget(bStereoRendering)
4800   Вызывает DebugCanvas->SetStereoRendering(bStereoRendering)
4802 Вызывает Canvas->SetScaledToRenderTarget(bStereoRendering)
4803 Вызывает Canvas->SetStereoRendering(bStereoRendering)
4805 Объявляет — FEngineShowFlags UseEngineShowFlags = EngineShowFlags;
4806 Если (OverrideShowFlagsFunc)
4808   Вызывает OverrideShowFlagsFunc(UseEngineShowFlags)
4812 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Canvas->GetRenderTarget(), GetScene(), UseEngineShowFlags) .SetTime(Time) .SetRealtimeUpdate( IsRealtime() && FSlateThrottleManager::Get().IsAllowingExpensiveTasks() ) .SetViewModeParam( ViewModeParam, ViewModeParamName ) );
4820 Записывает в ViewFamily.DebugDPIScale значение GetDPIScale()
4822 Записывает в ViewFamily.EngineShowFlags значение UseEngineShowFlags
4823 Записывает в ViewFamily.ChannelMaskParams.ColorChannelMask значение ChannelMaskParams.ColorChannelMask
4824 Записывает в ViewFamily.ChannelMaskParams.bInvertAlphaChannelMask значение ChannelMaskParams.bInvertAlphaChannelMask
4825 Записывает в ViewFamily.ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение ChannelMaskParams.bDrawAlphaBlendedCheckerboard
4827 Записывает в ViewFamily.bIsHDR значение Viewport->IsHDRViewport()
4830 Вызывает ViewFamily.SetIsInFocus(GetIsCurrentLevelEditingFocus())
4832 Если ( !AllowsCinematicControl() )
4834   Если ( !UseEngineShowFlags.Game )
4838     Записывает в ViewFamily.EngineShowFlags.CameraInterpolation значение 0
4841   Если (!bStereoRendering)
4844     Вызывает ViewFamily.EngineShowFlags.SetScreenPercentage(false)
4848 Объявляет — FSceneViewExtensionContext ViewExtensionContext(InViewport);
4849 Записывает в ViewExtensionContext.bStereoEnabled значение true
4850 Записывает в ViewFamily.ViewExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(ViewExtensionContext)
4852 Перебор — for (auto ViewExt : ViewFamily.ViewExtensions)
4854   Вызывает ViewExt->SetupViewFamily(ViewFamily)
4857 Объявляет — EViewModeIndex CurrentViewMode = GetViewMode();
4858 Записывает в ViewFamily.ViewMode значение CurrentViewMode
4860 Объявляет — const bool bVisualizeBufferEnabled = CurrentViewMode == VMI_VisualizeBuffer && CurrentBufferVisualizationMode != NAME_None;
4861 Объявляет — const bool bRayTracingDebugEnabled = CurrentViewMode == VMI_RayTracingDebug && CurrentRayTracingDebugVisualizationMode != NAME_None;
4862 Объявляет — const bool bVisualizeGPUSkinCache = CurrentViewMode == VMI_VisualizeGPUSkinCache && CurrentGPUSkinCacheVisualizationMode != NAME_None;
4863 Объявляет — const bool bCanDisableTonemapper = bVisualizeBufferEnabled || bVisualizeGPUSkinCache || (bRayTracingDebugEnabled && !GetRayTracingVisualizationData().GetModeTonemapped(CurrentRayTracingDebugVisualizationMode));
4864 Объявляет — const bool bIsGeometryInspectionMode = CurrentViewMode == VMI_Clay || CurrentViewMode == VMI_Zebra || CurrentViewMode == VMI_FrontBackFace || CurrentViewMode == VMI_RandomColor;
4866 Вызывает EngineShowFlagOverride(ESFIM_Editor, ViewFamily.ViewMode, ViewFamily.EngineShowFlags, bCanDisableTonemapper)
4867 Вызывает EngineShowFlagOrthographicOverride(IsPerspective(), ViewFamily.EngineShowFlags)
4869 Если (bIsGeometryInspectionMode && bIsGeometryInspectionWireframeOn)
4871   Вызывает ViewFamily.EngineShowFlags.SetMeshEdges(true)
4874 Вызывает UpdateLightingShowFlags( ViewFamily.EngineShowFlags )
4876 Записывает в ViewFamily.ExposureSettings значение ExposureSettings
4878 Записывает в ViewFamily.LandscapeLODOverride значение LandscapeLODOverride
4880 Если (GLandscapeEditModeActive && GetDefault<ULandscapeSettings>()->ShouldDisableTemporalAntiAliasingInLandscapeMode())
4882   Вызывает ViewFamily.EngineShowFlags.SetTemporalAA(false)
4886 Если (Canvas->IsHitTesting())
4888   Вызывает ViewFamily.EngineShowFlags.SetHitProxies(1)
4893 Вызывает checkf(ViewFamily.GetScreenPercentageInterface() == nullptr, TEXT("Some code has tried to set up an alien screen percentage driver, that could be wrong if not supported very well by the RHI."))
4897 Если (!bStereoRendering && SupportsLowDPIPreview() && IsLowDPIPreview() && ViewFamily.SupportsScreenPercentage())
4899   Записывает в ViewFamily.SecondaryViewFraction значение GetDPIDerivedResolutionFraction()
4904 Если (GIsHighResScreenshot)
4906   Записывает в ViewFamily.FinalResolutionScale значение GetHighResScreenshotConfig().ResolutionMultiplier
4909 Объявляет — FSceneView* View = nullptr;
4912 Объявляет — const bool bStereoDeviceActive = bStereoRendering && GEngine->StereoRenderingDevice.IsValid();
4913 Объявляет — int32 NumViews = bStereoRendering ? GEngine->StereoRenderingDevice->GetDesiredNumberOfViews(bStereoRendering) : 1;
4914 Цикл — for( int StereoViewIndex = 0; StereoViewIndex < NumViews; ++StereoViewIndex )
4916   Записывает в View значение CalcSceneView( &ViewFamily, bStereoRendering ? StereoViewIndex : INDEX_NONE)
4918   Вызывает SetupViewForRendering(ViewFamily,*View)
4920   Объявляет — FSlateRect SafeFrame;
4921   Записывает в View->CameraConstrainedViewRect значение View->UnscaledViewRect
4922   Если (CalculateEditorConstrainedViewRect(SafeFrame, Viewport, Canvas->GetDPIScale()))
4924     Записывает в View->CameraConstrainedViewRect значение FIntRect(SafeFrame.Left, SafeFrame.Top, SafeFrame.Right, SafeFrame.Bottom)
4927   Если (World)
4929     Объявляет — FWorldCachedViewInfo& WorldViewInfo = World->CachedViewInfoRenderedLastFrame.AddDefaulted_GetRef();
4930     Записывает в WorldViewInfo.ViewMatrix значение View->ViewMatrices.GetWorldToView()
4931     Записывает в WorldViewInfo.ProjectionMatrix значение View->ViewMatrices.GetViewToClip()
4932     Записывает в WorldViewInfo.ViewProjectionMatrix значение View->ViewMatrices.GetWorldToClip()
4933     Записывает в WorldViewInfo.ViewToWorld значение View->ViewMatrices.GetViewToWorld()
4934     Записывает в World->LastRenderTime значение World->GetTimeSeconds()
4940 Если (ViewFamily.GetScreenPercentageInterface() == nullptr)
4942   Объявляет — float GlobalResolutionFraction = 1.0f;
4945   Если ((!bStereoRendering || bInVREditViewMode) && SupportsPreviewResolutionFraction() && ViewFamily.SupportsScreenPercentage())
4948     Если (PreviewResolutionFraction.IsSet() && bIsPreviewingResolutionFraction)
4950       Записывает в GlobalResolutionFraction значение PreviewResolutionFraction.GetValue()
4952     Иначе
4954       Записывает в GlobalResolutionFraction значение GetDefaultPrimaryResolutionFractionTarget()
4958     Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение (GlobalResolutionFraction != 1.0)
4962   Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( ViewFamily, GlobalResolutionFraction))
4966 Вызывает check(ViewFamily.GetScreenPercentageInterface() != nullptr)
4969 Если (IsAspectRatioConstrained())
4972   Вызывает Canvas->Clear(FLinearColor::Black)
4975 Записывает в ViewFamily.bSplitScreenDebugAllowed значение true
4976 Записывает в ViewFamily.bIsMainViewFamily значение !ViewFamily.EngineShowFlags.Wireframe
4979 Вызывает GetRendererModule().BeginRenderingViewFamily(Canvas,&ViewFamily)
4981 Если (View)
4983   Вызывает DrawCanvas( *Viewport, *View, *Canvas )
4986   Вызывает ModeTools->DrawHUD(this, Viewport, View, Canvas)
4988   Вызывает DrawSafeFrames(*Viewport, *View, *Canvas)
4993 Если (World)
4995   Объявляет — constexpr const UWorld::ELineBatcherType LineBatchersToFlush[] = { UWorld::ELineBatcherType::World, UWorld::ELineBatcherType::Foreground };
4996   Вызывает World->FlushLineBatchers(LineBatchersToFlush)
5000 Если (Widget && bShowWidget)
5002   Вызывает Widget->DrawHUD( Canvas )
5006 Объявляет — const bool bShouldDrawAxes = (bDrawAxes && !ViewFamily.EngineShowFlags.Game) || (bDrawAxesGame && ViewFamily.EngineShowFlags.Game);
5007 Объявляет — const bool bIsViewportUIHidden = ModeTools && ModeTools->IsViewportUIHidden();
5008 Объявляет — const EAxisList::Type AxisDisplayCoordinateSystem = AxisDisplayInfo::GetAxisDisplayCoordinateSystem();
5010 Объявляет — auto DrawAxesInOrthoViewport = [this, AxisDisplayCoordinateSystem, Canvas, View](FRotator Rotator, EAxisList::Type AxisType) { DrawAxes(Viewport, Canvas, &Rotator, AxisType); if (View) { DrawScaleUnits(Viewport, Canvas, *View); } };
5020 Если (bShouldDrawAxes && !bIsViewportUIHidden && !IsVisualizeCalibrationMaterialEnabled())
5022   Выбор ветви — switch (GetViewportType())
5024     Ветка LVT_OrthoXY
5026       Вызывает DrawAxesInOrthoViewport(FRotator(-90.0f, -90.0f, -90.0f), EAxisList::LF)
5027       Выходит из ближайшего цикла или switch — break;
5029     Ветка LVT_OrthoXZ
5031       Вызывает DrawAxesInOrthoViewport(FRotator(0.0f, -90.0f, 0.0f), EAxisList::UF)
5032       Выходит из ближайшего цикла или switch — break;
5034     Ветка LVT_OrthoYZ
5036       Вызывает DrawAxesInOrthoViewport(FRotator(0.0f, 0.0f, 0.0f), EAxisList::LU)
5037       Выходит из ближайшего цикла или switch — break;
5039     Ветка LVT_OrthoNegativeXY
5041       Вызывает DrawAxesInOrthoViewport(FRotator(90.0f, 90.0f, 90.0f), EAxisList::LF)
5042       Выходит из ближайшего цикла или switch — break;
5044     Ветка LVT_OrthoNegativeXZ
5046       Вызывает DrawAxesInOrthoViewport(FRotator(0.0f, 90.0f, 0.0f), EAxisList::UF)
5047       Выходит из ближайшего цикла или switch — break;
5049     Ветка LVT_OrthoNegativeYZ
5051       Вызывает DrawAxesInOrthoViewport(FRotator(0.0f, 180.0f, 0.0f), EAxisList::LU)
5052       Выходит из ближайшего цикла или switch — break;
5054     Ветка default
5056       Вызывает DrawAxes(Viewport, Canvas, nullptr, AxisDisplayCoordinateSystem)
5057       Выходит из ближайшего цикла или switch — break;
5062 Если (FCanvas* DebugCanvas = Viewport->GetDebugCanvas())
5065   Вызывает UDebugDrawService::Draw(ViewFamily.EngineShowFlags, Viewport, View, DebugCanvas)
5066   Объявляет — UCanvas* DebugCanvasObject = FindObjectChecked<UCanvas>(GetTransientPackage(), TEXT("DebugCanvasObject"));
5067   Записывает в DebugCanvasObject->Canvas значение DebugCanvas
5068   Вызывает DebugCanvasObject->Init(Viewport->GetSizeXY().X, Viewport->GetSizeXY().Y, View, DebugCanvas)
5071   Если ( IsRealtime() && ShouldShowStats() && DebugCanvas)
5073     Объявляет — TArray< FDebugDisplayProperty > EmptyPropertyArray;
5074     Вызывает DrawStatsHUD( World, Viewport, DebugCanvas, NULL, EmptyPropertyArray, GetViewLocation(), GetViewRotation() )
5078 Записывает в Viewport значение ViewportBackup
```

<a id="sym-1126252"></a>

## FEditorViewportClient::Draw::__anon64d60dfb0602

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5011 · function

```
FEditorViewportClient::Draw::__anon64d60dfb0602(FRotator Rotator, EAxisList::Type AxisType)
```

Лямбда AST · строки 5011–5018

```
5010 Захват лямбды — [this, AxisDisplayCoordinateSystem, Canvas, View]
5012 Вызывает DrawAxes(Viewport, Canvas, &Rotator, AxisType)
5014 Если (View)
5016   Вызывает DrawScaleUnits(Viewport, Canvas, *View)
```

<a id="sym-1126253"></a>

## FEditorViewportClient::Draw

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5081 · function

```
void FEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 5081–5107

```
5084 Вызывает MouseDeltaTracker->Render3DDragTool( View, PDI )
5087 Если (Widget && bShowWidget)
5089   Вызывает Widget->Render( View, PDI, this )
5092 Если ( bUsesDrawHelper )
5094   Вызывает DrawHelper.Draw( View, PDI )
5097 Вызывает ModeTools->DrawActiveModes(View, PDI)
5100 Вызывает ModeTools->Render(View, Viewport, PDI)
5103 Вызывает DrawPreviewLightVisualization(View, PDI)
5106 Записывает в FramesSinceLastDraw значение 0
```

<a id="sym-1126254"></a>

## FEditorViewportClient::DrawPreviewLightVisualization

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5109 · function

```
void FEditorViewportClient::DrawPreviewLightVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 5109–5153

```
5112 Если ((PreviewScene != nullptr) && (PreviewScene->DirectionalLight != nullptr) && (MovingPreviewLightTimer > 0.0f))
5114   Объявляет — const float A = MovingPreviewLightTimer / PreviewLightConstants::MovingPreviewLightTimerDuration;
5116   Объявляет — ULightComponent* Light = PreviewScene->DirectionalLight;
5118   Объявляет — const FLinearColor ArrowColor = Light->LightColor;
5121   Объявляет — const FTransform LightLocalToWorldRaw = Light->GetComponentToWorld();
5122   Объявляет — FTransform LightLocalToWorld = LightLocalToWorldRaw;
5123   Если (Light->IsA(UDirectionalLightComponent::StaticClass()))
5125     Вызывает LightLocalToWorld.SetTranslation(FVector::ZeroVector)
5127   Вызывает LightLocalToWorld.SetScale3D(FVector(1.0f))
5130   Объявляет — FVector LastMouseWorldPos;
5131   Объявляет — FVector LastMouseWorldDir;
5132   Вызывает View->DeprojectFVector2D(MovingPreviewLightSavedScreenPos, /*out*/ LastMouseWorldPos, /*out*/ LastMouseWorldDir)
5136   Записывает в LastMouseWorldPos значение FMath::ClosestPointOnLine(LastMouseWorldPos, LastMouseWorldPos + LastMouseWorldDir * WORLD_MAX, FVector::ZeroVector)
5139   Объявляет — const FVector LightToMousePos = LastMouseWorldPos - LightLocalToWorld.GetTranslation();
5140   Объявляет — const float LightToMouseRadius = FMath::Max<FVector::FReal>(LightToMousePos.Size(), PreviewLightConstants::MinMouseRadius);
5142   Объявляет — const float ArrowLength = FMath::Max(PreviewLightConstants::MinArrowLength, LightToMouseRadius * PreviewLightConstants::MouseLengthToArrowLengthRatio);
5143   Объявляет — const float ArrowSize = PreviewLightConstants::ArrowLengthToSizeRatio * ArrowLength;
5144   Объявляет — const float ArrowThickness = FMath::Max(PreviewLightConstants::ArrowLengthToThicknessRatio * ArrowLength, PreviewLightConstants::MinArrowThickness);
5146   Объявляет — const FVector ArrowOrigin = LightLocalToWorld.TransformPosition(FVector(-LightToMouseRadius - 0.5f * ArrowLength, 0.0f, 0.0f));
5147   Объявляет — const FVector ArrowDirection = LightLocalToWorld.TransformVector(FVector(-1.0f, 0.0f, 0.0f));
5149   Объявляет — const FQuatRotationTranslationMatrix ArrowToWorld(LightLocalToWorld.GetRotation(), ArrowOrigin);
5151   Вызывает DrawDirectionalArrow(PDI, ArrowToWorld, ArrowColor, ArrowLength, ArrowSize, SDPG_World, ArrowThickness)
```

<a id="sym-1126255"></a>

## FEditorViewportClient::RenderDragTool

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5155 · function

```
void FEditorViewportClient::RenderDragTool(const FSceneView * View,FCanvas * Canvas)
```

Передаёт управление MouseDeltaTracker->RenderDragTool с аргументами View, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 5155–5158

```
5157 Вызывает MouseDeltaTracker->RenderDragTool(View, Canvas)
```

<a id="sym-1126256"></a>

## FEditorViewportClient::GetBackgroundColor

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5160 · function

```
FLinearColor FEditorViewportClient::GetBackgroundColor() const
```

AST · строки 5160–5163

```
5162 Возвращает PreviewScene ? PreviewScene->GetBackgroundColor() : FColor(55, 55, 55)
```

<a id="sym-1126257"></a>

## FEditorViewportClient::SetCameraSetup

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5165 · function

```
void FEditorViewportClient::SetCameraSetup(const FVector & LocationForOrbiting,const FRotator & InOrbitRotation,const FVector & InOrbitZoom,const FVector & InOrbitLookAt,const FVector & InViewLocation,const FRotator & InViewRotation)
```

AST · строки 5165–5191

```
5173 Если ( bUsingOrbitCamera )
5175   Вызывает SetViewRotation( InOrbitRotation )
5176   Вызывает SetViewLocation( InViewLocation + InOrbitZoom )
5177   Вызывает SetLookAtLocation( InOrbitLookAt )
5179 Иначе
5181   Вызывает SetViewLocation( InViewLocation )
5182   Вызывает SetViewRotation( InViewRotation )
5187 Записывает в DefaultOrbitLocation значение InViewLocation
5188 Записывает в DefaultOrbitRotation значение InOrbitRotation
5189 Записывает в DefaultOrbitZoom значение InOrbitZoom
5190 Записывает в DefaultOrbitLookAt значение InOrbitLookAt
```

<a id="sym-1126258"></a>

## FEditorViewportClient::TranslateDelta

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5199 · function

```
FVector FEditorViewportClient::TranslateDelta(FKey InKey,float InDelta,bool InNudge)
```

AST · строки 5199–5306

```
5201 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
5202 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
5203 Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
5205 Объявляет — FVector vec(0.0f, 0.0f, 0.0f);
5207 Объявляет — float X = InKey == EKeys::MouseX ? InDelta : 0.f;
5208 Объявляет — float Y = InKey == EKeys::MouseY ? InDelta : 0.f;
5210 Выбор ветви — switch( GetViewportType() )
5212   Ветка LVT_OrthoXY
5213   Ветка LVT_OrthoXZ
5214   Ветка LVT_OrthoYZ
5215   Ветка LVT_OrthoNegativeXY
5216   Ветка LVT_OrthoNegativeXZ
5217   Ветка LVT_OrthoNegativeYZ
5219     Обновляет LastMouseX операцией += с X
5220     Обновляет LastMouseY операцией -= с Y
5222     Если ((X != 0.0f) || (Y!=0.0f))
5224       Вызывает MarkMouseMovedSinceClick()
5228     Если ( ShouldUseMoveCanvasMovement() )
5230       Если (Widget->GetCurrentAxis() == EAxisList::None)
5232         Записывает в X значение -X
5233         Записывает в Y значение -Y
5238     Вызывает Viewport->SetSoftwareCursorPosition( FVector2D( LastMouseX, LastMouseY ) )
5241     Вызывает SetRequiredCursorOverride( true , EMouseCursor::CardinalCross )
5243     Вызывает UpdateAndApplyCursorVisibility()
5245     Объявляет — UE::Widget::EWidgetMode WidgetMode = GetWidgetMode();
5246     Объявляет — bool bIgnoreOrthoScaling = (WidgetMode == UE::Widget::WM_Scale) && (Widget->GetCurrentAxis() != EAxisList::None);
5248     Если ( InNudge || bIgnoreOrthoScaling )
5250       Записывает в vec значение FVector( X, Y, 0.f )
5252     Иначе
5254       Объявляет — const float UnitsPerPixel = GetOrthoUnitsPerPixel(Viewport);
5255       Записывает в vec значение FVector( X * UnitsPerPixel, Y * UnitsPerPixel, 0.f )
5257       Если ( Widget->GetCurrentAxis() == EAxisList::None )
5259         Выбор ветви — switch( GetViewportType() )
5261           Ветка LVT_OrthoTop
5262             Записывает в vec значение FVector (-Y * UnitsPerPixel, -X * UnitsPerPixel, 0.0f)
5263             Выходит из ближайшего цикла или switch — break;
5264           Ветка LVT_OrthoLeft
5265             Записывает в vec значение FVector(X * UnitsPerPixel, 0.f, Y * UnitsPerPixel)
5266             Выходит из ближайшего цикла или switch — break;
5267           Ветка LVT_OrthoBack
5268             Записывает в vec значение FVector(0.f, X * UnitsPerPixel, Y * UnitsPerPixel)
5269             Выходит из ближайшего цикла или switch — break;
5270           Ветка LVT_OrthoBottom
5271             Записывает в vec значение FVector(-Y * UnitsPerPixel, X * UnitsPerPixel, 0.0f)
5272             Выходит из ближайшего цикла или switch — break;
5273           Ветка LVT_OrthoRight
5274             Записывает в vec значение FVector(-X * UnitsPerPixel, 0.f, Y * UnitsPerPixel)
5275             Выходит из ближайшего цикла или switch — break;
5276           Ветка LVT_OrthoFront
5277             Записывает в vec значение FVector(0.f, -X * UnitsPerPixel, Y * UnitsPerPixel)
5278             Выходит из ближайшего цикла или switch — break;
5279           Ветка LVT_OrthoFreelook
5280           Ветка LVT_Perspective
5281             Выходит из ближайшего цикла или switch — break;
5286     Выходит из ближайшего цикла или switch — break;
5288   Ветка LVT_OrthoFreelook
5289   Ветка LVT_Perspective
5291     Вызывает Viewport->SetSoftwareCursorPosition( FVector2D(Viewport->GetMouseX() , Viewport->GetMouseY() ) )
5292     Записывает в vec значение FVector( X, Y, 0.f )
5293     Выходит из ближайшего цикла или switch — break;
5295   Ветка default
5296     Вызывает check(0)
5297     Выходит из ближайшего цикла или switch — break;
5300 Если ( IsOrtho() && ((LeftMouseButtonDown || bIsUsingTrackpad) && RightMouseButtonDown) && Y != 0.f )
5302   Записывает в vec значение FVector(0,0,Y)
5305 Возвращает vec
```

<a id="sym-1126259"></a>

## FEditorViewportClient::InputAxis

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5308 · function

```
bool FEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 5308–5318

```
5310 Возвращает Internal_InputAxis( Args.Viewport, Args.InputDevice, Args.Key, Args.AmountDepressed, Args.DeltaTime, Args.NumSamples, Args.IsGamepad())
```

<a id="sym-1126260"></a>

## FEditorViewportClient::Internal_InputAxis

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5320 · function

```
bool FEditorViewportClient::Internal_InputAxis(FViewport * InViewport,FInputDeviceId DeviceID,FKey Key,float Delta,float DeltaTime,int32 NumSamples,bool bGamepad)
```

AST · строки 5320–5394

```
5322 Если (bDisableInput)
5324   Возвращает true
5327 Объявляет — const FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(DeviceID);
5330 Если (ModeTools->InputAxis(this, Viewport, FGenericPlatformMisc::GetUserIndexForPlatformUser(UserId), Key, Delta, DeltaTime))
5332   Возвращает true
5336 Если (GetViewportNavigationHelper()->bIsMouseLooking)
5340   Если (FCachedJoystickState* JoystickState = GetJoystickState(DeviceID.GetId()))
5342     Вызывает JoystickState->AxisDeltaValues.Add(Key, Delta)
5344   Возвращает true
5347 Объявляет — const bool bMouseButtonDown = InViewport->KeyState( EKeys::LeftMouseButton ) || InViewport->KeyState( EKeys::MiddleMouseButton ) || InViewport->KeyState( EKeys::RightMouseButton );
5348 Объявляет — const bool bLightMoveDown = InViewport->KeyState(EKeys::L);
5351 Объявляет — const float DragX = (Key == EKeys::MouseX) ? Delta : 0.f;
5352 Объявляет — const float DragY = (Key == EKeys::MouseY) ? Delta : 0.f;
5354 Объявляет — static FName LightRotationViewportInteractionName("LightRotation");
5355 Если ( bLightMoveDown && bMouseButtonDown && PreviewScene && !IsViewportInteractionActive(ModeTools.Get(), LightRotationViewportInteractionName) )
5358   Объявляет — FRotator LightDir = PreviewScene->GetLightDirection();
5360   Обновляет LightDir.Yaw операцией += с -DragX * EditorViewportClient::LightRotSpeed
5361   Обновляет LightDir.Pitch операцией += с -DragY * EditorViewportClient::LightRotSpeed
5363   Вызывает PreviewScene->SetLightDirection( LightDir )
5366   Записывает в MovingPreviewLightTimer значение PreviewLightConstants::MovingPreviewLightTimerDuration
5367   Записывает в MovingPreviewLightSavedScreenPos значение FVector2D(LastMouseX, LastMouseY)
5369   Вызывает Invalidate()
5371 Иначе
5374   Объявляет — FCachedJoystickState* JoystickState = GetJoystickState(DeviceID.GetId());
5375   Если (JoystickState)
5377     Вызывает JoystickState->AxisDeltaValues.Add(Key, Delta)
5380   Если ( bIsTracking )
5383     Вызывает MouseDeltaTracker->AddDelta( this, Key, Delta, 0 )
5388 Если ( MouseDeltaTracker->UsingDragTool() )
5390   Вызывает Invalidate( false, false )
5393 Возвращает true
```

<a id="sym-1126261"></a>

## FEditorViewportClient::AddAssociation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5396 · function

```
void FEditorViewportClient::AddAssociation(FViewport & InViewport)
```

AST · строки 5396–5402

```
5398 Если (Viewport == nullptr)
5400   Записывает в Viewport значение &InViewport
```

<a id="sym-1126262"></a>

## FEditorViewportClient::RemoveAssociation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5404 · function

```
void FEditorViewportClient::RemoveAssociation(FViewport & InViewport)
```

AST · строки 5404–5410

```
5406 Если (Viewport == &InViewport)
5408   Записывает в Viewport значение nullptr
```

<a id="sym-1126263"></a>

## AdjustGestureCameraRotation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5412 · function

```
float AdjustGestureCameraRotation(float Delta,float AdjustLimit,float DeltaCutoff)
```

AST · строки 5412–5422

```
5414 Объявляет — const float AbsDelta = FMath::Abs(Delta);
5415 Объявляет — const float Scale = AbsDelta * (1.0f / AdjustLimit);
5416 Если (AbsDelta > 0.0f && AbsDelta <= AdjustLimit)
5418   Возвращает Delta * Scale
5420 Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
5421 Возвращает bIsUsingTrackpad ? Delta : FMath::Clamp(Delta, -DeltaCutoff, DeltaCutoff)
```

<a id="sym-1126264"></a>

## FEditorViewportClient::InputGesture

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5424 · function

```
bool FEditorViewportClient::InputGesture(FViewport * InViewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

AST · строки 5424–5537

```
5426 Если (bDisableInput)
5428   Возвращает true
5431 Объявляет — const FRotator& ViewRotation = GetViewRotation();
5433 Объявляет — const bool LeftMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton);
5434 Объявляет — const bool RightMouseButtonDown = InViewport->KeyState(EKeys::RightMouseButton);
5436 Объявляет — const ELevelViewportType LevelViewportType = GetViewportType();
5438 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
5440 Выбор ветви — switch (LevelViewportType)
5442   Ветка LVT_OrthoXY
5443   Ветка LVT_OrthoXZ
5444   Ветка LVT_OrthoYZ
5445   Ветка LVT_OrthoNegativeXY
5446   Ветка LVT_OrthoNegativeXZ
5447   Ветка LVT_OrthoNegativeYZ
5449     Если (GestureType == EGestureEvent::Scroll && !LeftMouseButtonDown && !RightMouseButtonDown)
5451       Объявляет — const float UnitsPerPixel = GetOrthoUnitsPerPixel(InViewport);
5453       Объявляет — const EScrollGestureDirection DirectionSetting = GetDefault<ULevelEditorViewportSettings>()->ScrollGestureDirectionForOrthoViewports;
5454       Объявляет — const bool bUseDirectionInvertedFromDevice = DirectionSetting == EScrollGestureDirection::Natural || (DirectionSetting == EScrollGestureDirection::UseSystemSetting && bIsDirectionInvertedFromDevice);
5457       Объявляет — const FVector2D AdjustedGestureDelta = (bUseDirectionInvertedFromDevice == bIsDirectionInvertedFromDevice ? GestureDelta : -GestureDelta) * UnitsPerPixel;
5459       Выбор ветви — switch (LevelViewportType)
5461         Ветка LVT_OrthoXY
5462           Обновляет CurrentGestureDragDelta операцией += с FVector(-AdjustedGestureDelta.X, -AdjustedGestureDelta.Y, 0)
5463           Выходит из ближайшего цикла или switch — break;
5464         Ветка LVT_OrthoXZ
5465           Обновляет CurrentGestureDragDelta операцией += с FVector(-AdjustedGestureDelta.X, 0, AdjustedGestureDelta.Y)
5466           Выходит из ближайшего цикла или switch — break;
5467         Ветка LVT_OrthoYZ
5468           Обновляет CurrentGestureDragDelta операцией += с FVector(0, -AdjustedGestureDelta.X, AdjustedGestureDelta.Y)
5469           Выходит из ближайшего цикла или switch — break;
5470         Ветка LVT_OrthoNegativeXY
5471           Обновляет CurrentGestureDragDelta операцией += с FVector(AdjustedGestureDelta.X, -AdjustedGestureDelta.Y, 0)
5472           Выходит из ближайшего цикла или switch — break;
5473         Ветка LVT_OrthoNegativeXZ
5474           Обновляет CurrentGestureDragDelta операцией += с FVector(AdjustedGestureDelta.X, 0, AdjustedGestureDelta.Y)
5475           Выходит из ближайшего цикла или switch — break;
5476         Ветка LVT_OrthoNegativeYZ
5477           Обновляет CurrentGestureDragDelta операцией += с FVector(0, AdjustedGestureDelta.X, AdjustedGestureDelta.Y)
5478           Выходит из ближайшего цикла или switch — break;
5479         Ветка LVT_OrthoFreelook
5480         Ветка LVT_Perspective
5481           Выходит из ближайшего цикла или switch — break;
5484       Вызывает FEditorViewportStats::Used(FEditorViewportStats::CAT_ORTHOGRAPHIC_GESTURE_SCROLL)
5486     Иначе
5486       Если (GestureType == EGestureEvent::Magnify)
5488         Вызывает OnOrthoZoom(FInputEventState(InViewport, EKeys::MouseScrollDown, IE_Released), -10.0f * GestureDelta.X)
5489         Вызывает FEditorViewportStats::Used(FEditorViewportStats::CAT_ORTHOGRAPHIC_GESTURE_MAGNIFY)
5492     Выходит из ближайшего цикла или switch — break;
5494   Ветка LVT_Perspective
5495   Ветка LVT_OrthoFreelook
5497     Если (GestureType == EGestureEvent::Scroll)
5499       Объявляет — const EScrollGestureDirection DirectionSetting = GetDefault<ULevelEditorViewportSettings>()->ScrollGestureDirectionFor3DViewports;
5500       Объявляет — const bool bUseDirectionInvertedFromDevice = DirectionSetting == EScrollGestureDirection::Natural || (DirectionSetting == EScrollGestureDirection::UseSystemSetting && bIsDirectionInvertedFromDevice);
5501       Объявляет — const FVector2D AdjustedGestureDelta = bUseDirectionInvertedFromDevice == bIsDirectionInvertedFromDevice ? GestureDelta : -GestureDelta;
5503       Если ( LeftMouseButtonDown )
5507         Обновляет CurrentGestureDragDelta.X операцией += с AdjustedGestureDelta.X * -FMath::Sin( ViewRotation.Yaw * PI / 180.f )
5508         Обновляет CurrentGestureDragDelta.Y операцией += с AdjustedGestureDelta.X * FMath::Cos( ViewRotation.Yaw * PI / 180.f )
5509         Обновляет CurrentGestureDragDelta.Z операцией += с -AdjustedGestureDelta.Y
5511       Иначе
5515         Обновляет CurrentGestureRotDelta.Yaw операцией += с AdjustGestureCameraRotation( AdjustedGestureDelta.X, 20.0f, 35.0f ) * -0.35f
5516         Обновляет CurrentGestureRotDelta.Pitch операцией += с AdjustGestureCameraRotation( AdjustedGestureDelta.Y, 20.0f, 35.0f ) * 0.35f
5519       Вызывает FEditorViewportStats::Used(FEditorViewportStats::CAT_ORTHOGRAPHIC_GESTURE_SCROLL)
5521     Иначе
5521       Если (GestureType == EGestureEvent::Magnify)
5523         Записывает в GestureMoveForwardBackwardImpulse значение GestureDelta.X * 4.0f
5526     Выходит из ближайшего цикла или switch — break;
5528   Ветка default
5530     Возвращает false
5534 Вызывает MouseDeltaTracker->SetExternalMovement()
5536 Возвращает true
```

<a id="sym-1126265"></a>

## FEditorViewportClient::UpdateGestureDelta

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5539 · function

```
void FEditorViewportClient::UpdateGestureDelta()
```

AST · строки 5539–5550

```
5541 Если ( CurrentGestureDragDelta != FVector::ZeroVector || CurrentGestureRotDelta != FRotator::ZeroRotator )
5543   Вызывает MoveViewportCamera( CurrentGestureDragDelta, CurrentGestureRotDelta, false )
5545   Вызывает Invalidate( true, true )
5547   Записывает в CurrentGestureDragDelta значение FVector::ZeroVector
5548   Записывает в CurrentGestureRotDelta значение FRotator::ZeroRotator
```

<a id="sym-1126266"></a>

## FEditorViewportClient::ConvertMovementToDragRot

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5553 · function

```
void FEditorViewportClient::ConvertMovementToDragRot(const FVector & InDelta,FVector & InDragDelta,FRotator & InRotDelta) const
```

AST · строки 5553–5645

```
5557 Объявляет — const FRotator& ViewRotation = GetViewRotation();
5559 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
5560 Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton);
5561 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
5562 Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
5564 Записывает в InDragDelta значение FVector::ZeroVector
5565 Записывает в InRotDelta значение FRotator::ZeroRotator
5567 Выбор ветви — switch( GetViewportType() )
5569   Ветка LVT_OrthoXY
5570   Ветка LVT_OrthoXZ
5571   Ветка LVT_OrthoYZ
5572   Ветка LVT_OrthoNegativeXY
5573   Ветка LVT_OrthoNegativeXZ
5574   Ветка LVT_OrthoNegativeYZ
5576     Если ( ( LeftMouseButtonDown || bIsUsingTrackpad ) && RightMouseButtonDown )
5579       Записывает в InDragDelta значение FVector(0,0,InDelta.Z)
5581     Иначе
5581       Если ( RightMouseButtonDown )
5584         Записывает в InDragDelta значение InDelta
5586       Иначе
5586         Если ( LeftMouseButtonDown )
5589           Записывает в InDragDelta значение InDelta
5592     Выходит из ближайшего цикла или switch — break;
5594   Ветка LVT_Perspective
5595   Ветка LVT_OrthoFreelook
5597     Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
5599     Если ( LeftMouseButtonDown && !RightMouseButtonDown )
5603       Записывает в InDragDelta.X значение InDelta.Y * FMath::Cos( ViewRotation.Yaw * PI / 180.f )
5604       Записывает в InDragDelta.Y значение InDelta.Y * FMath::Sin( ViewRotation.Yaw * PI / 180.f )
5606       Записывает в InRotDelta.Yaw значение InDelta.X * ViewportSettings->MouseSensitivty
5608     Иначе
5608       Если ( MiddleMouseButtonDown || bIsUsingTrackpad || ( ( LeftMouseButtonDown || bIsUsingTrackpad ) && RightMouseButtonDown ) )
5611         Объявляет — const bool bInvert = !bIsUsingTrackpad && MiddleMouseButtonDown && GetDefault<ULevelEditorViewportSettings>()->bInvertMiddleMousePan;
5614         Если (MiddleMouseButtonDown && !ViewportSettings->bWorldSpaceVerticalPan)
5617           Записывает в InDragDelta значение FQuat(ViewRotation) * FVector( 0.0f, InDelta.X, InDelta.Y) * (bInvert ? -1.0f : 1.0f)
5619         Иначе
5621           Объявляет — float Direction = bInvert ? 1 : -1;
5622           Записывает в InDragDelta.X значение InDelta.X * Direction * FMath::Sin( ViewRotation.Yaw * PI / 180.f )
5623           Записывает в InDragDelta.Y значение InDelta.X * -Direction * FMath::Cos( ViewRotation.Yaw * PI / 180.f )
5624           Записывает в InDragDelta.Z значение -Direction * InDelta.Y
5627       Иначе
5627         Если ( RightMouseButtonDown && !LeftMouseButtonDown )
5632           Объявляет — const bool bInvertY = !ShouldOrbitCamera() && GetDefault<ULevelEditorViewportSettings>()->bInvertMouseLookYAxis;
5633           Объявляет — float Direction = bInvertY ? -1 : 1;
5635           Записывает в InRotDelta.Yaw значение InDelta.X * ViewportSettings->MouseSensitivty
5636           Записывает в InRotDelta.Pitch значение InDelta.Y * ViewportSettings->MouseSensitivty * Direction
5639     Выходит из ближайшего цикла или switch — break;
5641   Ветка default
5642     Вызывает check(0)
5643     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1126267"></a>

## FEditorViewportClient::ConvertMovementToOrbitDragRot

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5647 · function

```
void FEditorViewportClient::ConvertMovementToOrbitDragRot(const FVector & InDelta,FVector & InDragDelta,FRotator & InRotDelta) const
```

AST · строки 5647–5723

```
5651 Объявляет — const FRotator& ViewRotation = GetViewRotation();
5653 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
5654 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
5655 Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton);
5656 Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
5658 Записывает в InDragDelta значение FVector::ZeroVector
5659 Записывает в InRotDelta значение FRotator::ZeroRotator
5661 Объявляет — const float YawRadians = FMath::DegreesToRadians( ViewRotation.Yaw );
5663 Выбор ветви — switch( GetViewportType() )
5665   Ветка LVT_OrthoXY
5666   Ветка LVT_OrthoXZ
5667   Ветка LVT_OrthoYZ
5668   Ветка LVT_OrthoNegativeXY
5669   Ветка LVT_OrthoNegativeXZ
5670   Ветка LVT_OrthoNegativeYZ
5672     Если ( ( LeftMouseButtonDown || bIsUsingTrackpad ) && RightMouseButtonDown )
5675       Записывает в InDragDelta значение FVector(0,0,InDelta.Z)
5677     Иначе
5677       Если ( RightMouseButtonDown )
5680         Записывает в InDragDelta значение InDelta
5682       Иначе
5682         Если ( LeftMouseButtonDown )
5685           Записывает в InDragDelta значение InDelta
5688     Выходит из ближайшего цикла или switch — break;
5690   Ветка LVT_Perspective
5692     Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
5694     Если ( IsOrbitRotationMode( Viewport ) )
5696       Объявляет — const bool bInvertY = GetDefault<ULevelEditorViewportSettings>()->bInvertOrbitYAxis;
5697       Объявляет — float Direction = bInvertY ? -1 : 1;
5700       Записывает в InRotDelta.Yaw значение InDelta.X * ViewportSettings->MouseSensitivty
5701       Записывает в InRotDelta.Pitch значение InDelta.Y * ViewportSettings->MouseSensitivty * Direction
5703     Иначе
5703       Если ( IsOrbitPanMode( Viewport ) )
5706         Записывает в InDragDelta.X значение InDelta.X * -FMath::Sin( YawRadians )
5707         Записывает в InDragDelta.Y значение InDelta.X * FMath::Cos( YawRadians )
5708         Записывает в InDragDelta.Z значение InDelta.Y
5710       Иначе
5710         Если ( IsOrbitZoomMode( Viewport ) )
5713           Записывает в InDragDelta.X значение InDelta.Y * FMath::Cos( YawRadians )
5714           Записывает в InDragDelta.Y значение InDelta.Y* FMath::Sin( YawRadians )
5717     Выходит из ближайшего цикла или switch — break;
5719   Ветка default
5720     Вызывает check(0)
5721     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1126268"></a>

## FEditorViewportClient::ShouldPanOrDollyCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5725 · function

```
bool FEditorViewportClient::ShouldPanOrDollyCamera() const
```

AST · строки 5725–5736

```
5727 Объявляет — const bool bIsCtrlDown = IsCtrlPressed();
5729 Объявляет — const bool bLeftMouseButtonDown = Viewport->KeyState( EKeys::LeftMouseButton ) && !bLockFlightCamera;
5730 Объявляет — const bool bRightMouseButtonDown = Viewport->KeyState( EKeys::RightMouseButton );
5731 Объявляет — const bool bIsMarqueeSelect = IsOrtho() && bLeftMouseButtonDown;
5733 Объявляет — const bool bOrthoRotateObjectMode = IsOrtho() && IsCtrlPressed() && bRightMouseButtonDown && !bLeftMouseButtonDown;
5735 Возвращает !bOrthoRotateObjectMode && !bIsCtrlDown && (!bIsMarqueeSelect || (bLeftMouseButtonDown && bRightMouseButtonDown) )
```

<a id="sym-1126269"></a>

## FEditorViewportClient::MakeDragTool

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5738 · function

```
TSharedPtr<FDragTool> FEditorViewportClient::MakeDragTool(EDragTool::Type)
```

AST · строки 5738–5741

```
5740 Возвращает MakeShareable( new FDragTool(GetModeTools()) )
```

<a id="sym-1126270"></a>

## FEditorViewportClient::CanUseDragTool

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5743 · function

```
bool FEditorViewportClient::CanUseDragTool() const
```

AST · строки 5743–5746

```
5745 Возвращает !ShouldOrbitCamera() && (GetCurrentWidgetAxis() == EAxisList::None) && ((ModeTools == nullptr) || ModeTools->AllowsViewportDragTool())
```

<a id="sym-1126271"></a>

## FEditorViewportClient::ShouldOrbitCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5748 · function

```
bool FEditorViewportClient::ShouldOrbitCamera() const
```

AST · строки 5748–5769

```
5750 Если ( bCameraLock )
5752   Возвращает true
5754 Иначе
5756   Объявляет — bool bDesireOrbit = false;
5758   Если (!GetDefault<ULevelEditorViewportSettings>()->bUseUE3OrbitControls)
5760     Записывает в bDesireOrbit значение (IsAltPressed() && !ModeTools->HasOngoingTransform()) && !IsCtrlPressed() && !IsShiftPressed()
5762   Иначе
5764     Записывает в bDesireOrbit значение Viewport->KeyState(EKeys::U) || Viewport->KeyState(EKeys::L)
5767   Возвращает bDesireOrbit && !IsFlightCameraInputModeActive() && !IsOrtho()
```

<a id="sym-1126272"></a>

## FEditorViewportClient::IsFlightCameraInputModeActive

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5772 · function

```
bool FEditorViewportClient::IsFlightCameraInputModeActive() const
```

AST · строки 5772–5801

```
5774 Если ( (Viewport != nullptr ) && IsPerspective() )
5776   Если ( CameraController != NULL )
5778     Если (ModeTools->UsesViewportITF())
5780       Возвращает ViewportNavigationHelper->bIsMouseLooking
5783     Объявляет — const bool bLeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton) && !bLockFlightCamera;
5784     Объявляет — const bool bMiddleMouseButtonDown = Viewport->KeyState( EKeys::MiddleMouseButton );
5785     Объявляет — const bool bRightMouseButtonDown = Viewport->KeyState( EKeys::RightMouseButton );
5786     Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
5788     Объявляет — const bool bIsNonOrbitMiddleMouse = bMiddleMouseButtonDown && !IsAltPressed();
5790     Объявляет — const bool bIsMouseLooking = bIsTracking && Widget->GetCurrentAxis() == EAxisList::None && ( bLeftMouseButtonDown || bMiddleMouseButtonDown || bRightMouseButtonDown || bIsUsingTrackpad ) && !IsCtrlPressed() && (GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlExperimentalNavigation || !IsShiftPressed()) && !IsAltPressed();
5796     Возвращает bIsMouseLooking
5800 Возвращает false
```

<a id="sym-1126273"></a>

## FEditorViewportClient::IsMovingCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5803 · function

```
bool FEditorViewportClient::IsMovingCamera() const
```

AST · строки 5803–5806

```
5805 Возвращает bUsingOrbitCamera || IsFlightCameraActive()
```

<a id="sym-1126274"></a>

## FEditorViewportClient::DropObjectsAtCoordinates

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5808 · function

```
bool FEditorViewportClient::DropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,TArray<FTypedElementHandle> & OutNewObjects,const FDropObjectOptions & Options)
```

AST с фрагментами · строки 5808–5829

```
5813 Объявляет — TArray<AActor*> OutputActors;
5814 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bSuccess = DropObjectsAtCoordinates(MouseX, MouseY, DroppedObjects, OutputActors, Options.bOnlyDropOnTarget, Options.bCreateDropPreview, Options.bSelectOutput, Cast<UActorFactory>(Options.FactoryToUse.GetObject()));
5818 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FTypedElementHandle> OutputElements;
5822 Перебор — for (const AActor* Actor : OutputActors)
5824   Объявляет — FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor);
5825   Вызывает OutputElements.Add(Handle)
5828 Возвращает bSuccess
```

<a id="sym-1126275"></a>

## FEditorViewportClient::IsVisible

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5832 · function

```
bool FEditorViewportClient::IsVisible() const
```

AST · строки 5832–5843

```
5834 Объявляет — bool bIsVisible = false;
5836 Если ( VisibilityDelegate.IsBound() )
5839   Записывает в bIsVisible значение VisibilityDelegate.Execute()
5842 Возвращает bIsVisible
```

<a id="sym-1126276"></a>

## FEditorViewportClient::GetViewportDimensions

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5845 · function

```
void FEditorViewportClient::GetViewportDimensions(FIntPoint & OutOrigin,FIntPoint & Outize)
```

AST · строки 5845–5857

```
5847 Записывает в OutOrigin значение FIntPoint(0,0)
5848 Если ( Viewport != nullptr )
5850   Записывает в Outize.X значение Viewport->GetSizeXY().X
5851   Записывает в Outize.Y значение Viewport->GetSizeXY().Y
5853 Иначе
5855   Записывает в Outize значение FIntPoint(0,0)
```

<a id="sym-1126277"></a>

## FEditorViewportClient::UpdateAndApplyCursorVisibility

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5859 · function

```
void FEditorViewportClient::UpdateAndApplyCursorVisibility()
```

AST · строки 5859–5863

```
5861 Вызывает UpdateRequiredCursorVisibility()
5862 Вызывает ApplyRequiredCursorVisibility()
```

<a id="sym-1126278"></a>

## FEditorViewportClient::UpdateRequiredCursorVisibility

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5865 · function

```
void FEditorViewportClient::UpdateRequiredCursorVisibility()
```

AST · строки 5865–5953

```
5867 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton) ? true : false;
5868 Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton) ? true : false;
5869 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton) ? true : false;
5870 Объявляет — const bool bMouseButtonDown = (LeftMouseButtonDown || MiddleMouseButtonDown || RightMouseButtonDown );
5871 Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
5873 Объявляет — bool AltDown = IsAltPressed();
5874 Объявляет — bool ShiftDown = IsShiftPressed();
5875 Объявляет — bool ControlDown = IsCtrlPressed();
5877 Объявляет — bool bOverrideCursorVisibility = false;
5878 Объявляет — bool bHardwareCursorVisible = false;
5879 Объявляет — bool bSoftwareCursorVisible = false;
5880 Если (ModeTools->GetCursorVisibilityOverride(bOverrideCursorVisibility, bHardwareCursorVisible, bSoftwareCursorVisible))
5882   Если (bOverrideCursorVisibility)
5884     Вызывает SetRequiredCursor(bHardwareCursorVisible, bSoftwareCursorVisible)
5885     Завершает вызов без значения
5889 Если (ViewportType == LVT_None)
5891   Вызывает SetRequiredCursor(true, false)
5892   Завершает вызов без значения
5896 Если (IsOrtho() && bMouseButtonDown && !MouseDeltaTracker->UsingDragTool() && !ModeTools->UsesViewportITF())
5899   Если ( ( AltDown == false && ShiftDown == false && ( LeftMouseButtonDown ^ RightMouseButtonDown ) ) && ( ( GetWidgetMode() == UE::Widget::WM_Translate && Widget->GetCurrentAxis() != EAxisList::None ) || ( GetWidgetMode() == UE::Widget::WM_TranslateRotateZ && Widget->GetCurrentAxis() != EAxisList::ZRotation && Widget->GetCurrentAxis() != EAxisList::None ) || ( GetWidgetMode() == UE::Widget::WM_2D && Widget->GetCurrentAxis() != EAxisList::Rotate2D && Widget->GetCurrentAxis() != EAxisList::None ) ) )
5904     Вызывает SetRequiredCursor(false, true)
5905     Вызывает SetRequiredCursorOverride( true , EMouseCursor::CardinalCross )
5906     Завершает вызов без значения
5909   Если (GetDefault<ULevelEditorViewportSettings>()->bPanMovesCanvas && RightMouseButtonDown)
5911     Объявляет — bool bMovingCamera = GetCurrentWidgetAxis() == EAxisList::None;
5912     Объявляет — bool bIsZoomingCamera = bMovingCamera && ( LeftMouseButtonDown || bIsUsingTrackpad );
5914     Если ( bMovingCamera && !bIsZoomingCamera )
5918       Вызывает SetRequiredCursor(!bHasMouseMovedSinceClick, bHasMouseMovedSinceClick)
5919       Вызывает SetRequiredCursorOverride( true , EMouseCursor::GrabHand )
5920       Завершает вызов без значения
5922     Вызывает SetRequiredCursor(false, false)
5923     Завершает вызов без значения
5928 Если (IsUsingAbsoluteTranslation(true) && !MouseDeltaTracker->UsingDragTool())
5931   Вызывает SetRequiredCursor(false, true)
5932   Вызывает SetRequiredCursorOverride( true , EMouseCursor::CardinalCross )
5934 Иначе
5937   Объявляет — FVector RawMouseDelta = MouseDeltaTracker->GetRawDelta();
5939   Если (bMouseButtonDown && (RawMouseDelta.SizeSquared() >= MOUSE_CLICK_DRAG_DELTA || IsFlightCameraActive() || ShouldOrbitCamera()) && !MouseDeltaTracker->UsingDragTool())
5942     Вызывает SetRequiredCursor(false, false)
5943     Завершает вызов без значения
5946   Если ( MouseDeltaTracker->UsingDragTool() )
5948     Записывает в RequiredCursorVisibiltyAndAppearance.bOverrideAppearance значение false
5951   Вызывает SetRequiredCursor(true, false)
```

<a id="sym-1126279"></a>

## FEditorViewportClient::SetRequiredCursor

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5955 · function

```
void FEditorViewportClient::SetRequiredCursor(const bool bHardwareCursorVisible,const bool bSoftwareCursorVisible)
```

AST · строки 5955–5959

```
5957 Записывает в RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible значение bHardwareCursorVisible
5958 Записывает в RequiredCursorVisibiltyAndAppearance.bSoftwareCursorVisible значение bSoftwareCursorVisible
```

<a id="sym-1126280"></a>

## FEditorViewportClient::ApplyRequiredCursorVisibility

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5961 · function

```
void FEditorViewportClient::ApplyRequiredCursorVisibility(bool bUpdateSoftwareCursorPostion)
```

AST · строки 5961–5980

```
5963 Если ( RequiredCursorVisibiltyAndAppearance.bDontResetCursor == true )
5965   Вызывает Viewport->SetPreCaptureMousePosFromSlateCursor()
5967 Объявляет — bool bOldCursorVisibility = Viewport->IsCursorVisible();
5968 Объявляет — bool bOldSoftwareCursorVisibility = Viewport->IsSoftwareCursorVisible();
5970 Вызывает Viewport->ShowCursor( RequiredCursorVisibiltyAndAppearance.bHardwareCursorVisible )
5971 Вызывает Viewport->ShowSoftwareCursor( RequiredCursorVisibiltyAndAppearance.bSoftwareCursorVisible )
5972 Если ( bUpdateSoftwareCursorPostion == true )
5975   Если ( bOldSoftwareCursorVisibility != Viewport->IsSoftwareCursorVisible() )
5977     Вызывает Viewport->SetSoftwareCursorPosition( FVector2D(Viewport->GetMouseX() , Viewport->GetMouseY() ) )
```

<a id="sym-1126281"></a>

## FEditorViewportClient::SetRequiredCursorOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5983 · function

```
void FEditorViewportClient::SetRequiredCursorOverride(bool WantOverride,EMouseCursor::Type RequiredCursor)
```

AST · строки 5983–5987

```
5985 Записывает в RequiredCursorVisibiltyAndAppearance.bOverrideAppearance значение WantOverride
5986 Записывает в RequiredCursorVisibiltyAndAppearance.RequiredCursor значение RequiredCursor
```

<a id="sym-1126282"></a>

## FEditorViewportClient::SetWidgetModeOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5989 · function

```
void FEditorViewportClient::SetWidgetModeOverride(UE::Widget::EWidgetMode InWidgetMode)
```

Передаёт управление ModeTools->SetWidgetModeOverride с аргументами InWidgetMode. Сам вызов записан как отдельная инструкция.

AST · строки 5989–5992

```
5991 Вызывает ModeTools->SetWidgetModeOverride(InWidgetMode)
```

<a id="sym-1126283"></a>

## FEditorViewportClient::GetCurrentWidgetAxis

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5994 · function

```
EAxisList::Type FEditorViewportClient::GetCurrentWidgetAxis() const
```

Возвращает результат Widget->GetCurrentAxis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5994–5997

```
5996 Возвращает Widget->GetCurrentAxis()
```

<a id="sym-1126284"></a>

## FEditorViewportClient::SetCurrentWidgetAxis

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 5999 · function

```
void FEditorViewportClient::SetCurrentWidgetAxis(EAxisList::Type InAxis)
```

AST · строки 5999–6003

```
6001 Вызывает Widget->SetCurrentAxis(InAxis)
6002 Вызывает ModeTools->SetCurrentWidgetAxis(InAxis)
```

<a id="sym-1126285"></a>

## FEditorViewportClient::AdjustTransformWidgetSize

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6005 · function

```
void FEditorViewportClient::AdjustTransformWidgetSize(const int32 SizeDelta)
```

AST · строки 6005–6011

```
6007 Если (UTransformGizmoEditorSettings* TransformEditorSettings = GetMutableDefault<UTransformGizmoEditorSettings>())
6009   Вызывает TransformEditorSettings->SetTransformGizmoSize(FMath::Clamp(TransformEditorSettings->TransformGizmoSize + SizeDelta, -10.0f, 150.0f))
```

<a id="sym-1126286"></a>

## FEditorViewportClient::GetNearClipPlane

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6013 · function

```
float FEditorViewportClient::GetNearClipPlane() const
```

AST · строки 6013–6016

```
6015 Возвращает (NearPlane < 0.0f) ? GNearClippingPlane : NearPlane
```

<a id="sym-1126287"></a>

## FEditorViewportClient::OverrideNearClipPlane

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6018 · function

```
void FEditorViewportClient::OverrideNearClipPlane(float InNearPlane)
```

Выполняет присваивание NearPlane из InNearPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6018–6021

```
6020 Записывает в NearPlane значение InNearPlane
```

<a id="sym-1126288"></a>

## FEditorViewportClient::GetFarClipPlaneOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6023 · function

```
float FEditorViewportClient::GetFarClipPlaneOverride() const
```

AST · строки 6023–6026

```
6025 Возвращает FarPlane
```

<a id="sym-1126289"></a>

## FEditorViewportClient::OverrideFarClipPlane

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6028 · function

```
void FEditorViewportClient::OverrideFarClipPlane(const float InFarPlane)
```

Выполняет присваивание FarPlane из InFarPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6028–6031

```
6030 Записывает в FarPlane значение InFarPlane
```

<a id="sym-1126290"></a>

## FEditorViewportClient::GetOrthographicNearPlaneOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6033 · function

```
TOptional<double> FEditorViewportClient::GetOrthographicNearPlaneOverride() const
```

AST · строки 6033–6036

```
6035 Возвращает OrthographicNearPlane
```

<a id="sym-1126291"></a>

## FEditorViewportClient::SetOrthographicNearPlaneOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6038 · function

```
void FEditorViewportClient::SetOrthographicNearPlaneOverride(const TOptional<double> & InValue)
```

Выполняет присваивание OrthographicNearPlane из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6038–6041

```
6040 Записывает в OrthographicNearPlane значение InValue
```

<a id="sym-1126292"></a>

## FEditorViewportClient::GetOrthographicFarPlaneOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6043 · function

```
TOptional<double> FEditorViewportClient::GetOrthographicFarPlaneOverride() const
```

AST · строки 6043–6046

```
6045 Возвращает OrthographicFarPlane
```

<a id="sym-1126293"></a>

## FEditorViewportClient::SetOrthographicFarPlaneOverride

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6048 · function

```
void FEditorViewportClient::SetOrthographicFarPlaneOverride(const TOptional<double> & InValue)
```

Выполняет присваивание OrthographicFarPlane из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6048–6051

```
6050 Записывает в OrthographicFarPlane значение InValue
```

<a id="sym-1126294"></a>

## FEditorViewportClient::GetWorldBounds

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6053 · function

```
FBox FEditorViewportClient::GetWorldBounds() const
```

AST · строки 6053–6056

```
6055 Возвращает CachedWorldBounds
```

<a id="sym-1126295"></a>

## FEditorViewportClient::GetSceneDepthAtLocation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6058 · function

```
float FEditorViewportClient::GetSceneDepthAtLocation(int32 X,int32 Y)
```

AST · строки 6058–6062

```
6061 Возвращает 0.f
```

<a id="sym-1126296"></a>

## FEditorViewportClient::GetHitProxyObjectLocation

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6064 · function

```
FVector FEditorViewportClient::GetHitProxyObjectLocation(int32 X,int32 Y)
```

AST · строки 6064–6086

```
6068 Объявляет — HHitProxy* const HitProxy = Viewport->GetHitProxy(X, Y);
6069 Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()))
6071   Объявляет — HActor* const ActorHit = static_cast<HActor*>(HitProxy);
6074   Если (ActorHit->PrimComponent != nullptr)
6076     Возвращает ActorHit->PrimComponent->GetComponentLocation()
6079   Если (ActorHit->Actor != nullptr)
6081     Возвращает ActorHit->Actor->GetActorLocation()
6085 Возвращает FVector::ZeroVector
```

<a id="sym-1126297"></a>

## FEditorViewportClient::ShowWidget

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6089 · function

```
void FEditorViewportClient::ShowWidget(const bool bShow)
```

Выполняет присваивание bShowWidget из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6089–6092

```
6091 Записывает в bShowWidget значение bShow
```

<a id="sym-1126298"></a>

## FEditorViewportClient::MoveViewportCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6094 · function

```
void FEditorViewportClient::MoveViewportCamera(const FVector & InDrag,const FRotator & InRot,bool bDollyCamera)
```

AST · строки 6094–6159

```
6096 Объявляет — const ELevelViewportType EffectiveViewportType = GetViewportType();
6097 Выбор ветви — switch( EffectiveViewportType )
6099   Ветка LVT_OrthoXY
6100   Ветка LVT_OrthoXZ
6101   Ветка LVT_OrthoYZ
6102   Ветка LVT_OrthoNegativeXY
6103   Ветка LVT_OrthoNegativeXZ
6104   Ветка LVT_OrthoNegativeYZ
6106     Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
6107     Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
6108     Объявляет — const bool bIsUsingTrackpad = FSlateApplication::Get().IsUsingTrackpad();
6110     Если ( ( LeftMouseButtonDown || bIsUsingTrackpad ) && RightMouseButtonDown )
6112       Объявляет — float NewOrthoRatio = 1 + (FMath::Abs(InDrag.Z) / CAMERA_ZOOM_DAMPEN);
6113       Если ( InDrag.Z < 0 )
6115         Записывает в NewOrthoRatio значение 1 / NewOrthoRatio
6117       Объявляет — const float Zoom = GetOrthoZoom() * NewOrthoRatio;
6118       Вызывает SetOrthoZoom( FMath::Clamp<float>( Zoom, GetMinimumOrthoZoom(), MAX_ORTHOZOOM ) )
6120     Иначе
6122       Объявляет — const FVector ViewLocationAdjustment = InDrag;
6123       Вызывает SetViewLocation( GetViewLocation() + ViewLocationAdjustment )
6127     Вызывает UpdateLinkedOrthoViewports()
6129     Выходит из ближайшего цикла или switch — break;
6131   Ветка LVT_OrthoFreelook
6133     Выходит из ближайшего цикла или switch — break;
6135   Ветка LVT_Perspective
6139     Если ( IsFlightCameraInputModeActive() && CameraController->GetConfig().bUsePhysicsBasedRotation )
6141       Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
6145       Объявляет — const float VelModRotSpeed = 900.0f;
6146       Объявляет — const FVector RotEuler = InRot.Euler();
6148       Обновляет CameraUserImpulseData->RotateRollVelocityModifier операцией += с VelModRotSpeed * RotEuler.X / ViewportSettings->MouseSensitivty
6149       Обновляет CameraUserImpulseData->RotatePitchVelocityModifier операцией += с VelModRotSpeed * RotEuler.Y / ViewportSettings->MouseSensitivty
6150       Обновляет CameraUserImpulseData->RotateYawVelocityModifier операцией += с VelModRotSpeed * RotEuler.Z / ViewportSettings->MouseSensitivty
6152     Иначе
6152       Если (!bLockFlightCamera)
6154         Вызывает MoveViewportPerspectiveCamera( InDrag, InRot, bDollyCamera )
6157     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1126299"></a>

## FEditorViewportClient::ShouldLockPitch

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6161 · function

```
bool FEditorViewportClient::ShouldLockPitch() const
```

AST · строки 6161–6164

```
6163 Возвращает CameraController->GetConfig().bLockedPitch
```

<a id="sym-1126300"></a>

## FEditorViewportClient::CheckHoveredHitProxy

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6167 · function

```
void FEditorViewportClient::CheckHoveredHitProxy(HHitProxy * HoveredHitProxy)
```

AST · строки 6167–6222

```
6169 Объявляет — const EAxisList::Type SaveAxis = Widget->GetCurrentAxis();
6170 Объявляет — EAxisList::Type NewAxis = EAxisList::None;
6172 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton) ? true : false;
6173 Объявляет — const bool MiddleMouseButtonDown = Viewport->KeyState(EKeys::MiddleMouseButton) ? true : false;
6174 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton) ? true : false;
6175 Объявляет — const bool bMouseButtonDown = (LeftMouseButtonDown || MiddleMouseButtonDown || RightMouseButtonDown );
6178 Если ( HoveredHitProxy )
6180   Если ( HoveredHitProxy->IsA(HWidgetAxis::StaticGetType() ) && !bUsingOrbitCamera && !bMouseButtonDown )
6184     Объявляет — EAxisList::Type ProxyAxis = ((HWidgetAxis*)HoveredHitProxy)->Axis;
6185     Если ( !IsOrtho() || GetWidgetMode() != UE::Widget::WM_Rotate || ProxyAxis == EAxisList::X || ProxyAxis == EAxisList::Y || ProxyAxis == EAxisList::Z )
6188       Записывает в NewAxis значение ProxyAxis
6190     Иначе
6192       Выбор ветви — switch( GetViewportType() )
6194         Ветка LVT_OrthoXY
6195         Ветка LVT_OrthoNegativeXY
6196           Записывает в NewAxis значение EAxisList::Z
6197           Выходит из ближайшего цикла или switch — break;
6198         Ветка LVT_OrthoXZ
6199         Ветка LVT_OrthoNegativeXZ
6200           Записывает в NewAxis значение EAxisList::Y
6201           Выходит из ближайшего цикла или switch — break;
6202         Ветка LVT_OrthoYZ
6203         Ветка LVT_OrthoNegativeYZ
6204           Записывает в NewAxis значение EAxisList::X
6205           Выходит из ближайшего цикла или switch — break;
6206         Ветка default
6207           Выходит из ближайшего цикла или switch — break;
6214   Если ( NewAxis != SaveAxis )
6216     Вызывает SetCurrentWidgetAxis( NewAxis )
6218     Вызывает Invalidate( false, false )
```

<a id="sym-1126301"></a>

## FEditorViewportClient::ConditionalCheckHoveredHitProxy

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6224 · function

```
void FEditorViewportClient::ConditionalCheckHoveredHitProxy()
```

AST · строки 6224–6238

```
6227 Если ( !bShouldCheckHitProxy || bWidgetAxisControlledByDrag == true || CurrentMousePos == FIntPoint(-1, -1) )
6229   Завершает вызов без значения
6232 Объявляет — HHitProxy* HitProxy = Viewport->GetHitProxy(CachedMouseX,CachedMouseY);
6234 Вызывает CheckHoveredHitProxy( HitProxy )
6237 Записывает в bShouldCheckHitProxy значение false
```

<a id="sym-1126302"></a>

## FEditorViewportClient::TranslateViewportCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6240 · function

```
void FEditorViewportClient::TranslateViewportCamera(const FVector & InTranslation)
```

AST · строки 6240–6254

```
6242 Вызывает SetViewLocation(GetViewLocation() + InTranslation)
6244 Если (IsPerspective())
6246   Вызывает SetLookAtLocation(GetLookAtLocation() + InTranslation)
6247   Вызывает PerspectiveCameraMoved()
6249 Иначе
6249   Если (IsOrtho())
6252     Вызывает UpdateLinkedOrthoViewports()
```

<a id="sym-1126303"></a>

## FEditorViewportClient::MoveViewportPerspectiveCamera

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6257 · function

```
void FEditorViewportClient::MoveViewportPerspectiveCamera(const FVector & InDrag,const FRotator & InRot,bool bDollyCamera)
```

AST · строки 6257–6319

```
6259 Вызывает check( IsPerspective() )
6261 Объявляет — FVector ViewLocation = GetViewLocation();
6262 Объявляет — FRotator ViewRotation = GetViewRotation();
6264 Если ( ShouldLockPitch() )
6267   Обновляет ViewRotation операцией += с FRotator( InRot.Pitch, InRot.Yaw, InRot.Roll )
6270   Записывает в ViewRotation.Pitch значение FRotator::NormalizeAxis(ViewRotation.Pitch)
6272   Записывает в ViewRotation.Pitch значение FMath::Clamp( ViewRotation.Pitch, -90.f+KINDA_SMALL_NUMBER, 90.f-KINDA_SMALL_NUMBER )
6274 Иначе
6277   Объявляет — const FRotator PitchRot(InRot.Pitch, 0, 0);
6278   Объявляет — const FRotator LateralRot(0, InRot.Yaw, InRot.Roll);
6281   Обновляет ViewRotation операцией += с LateralRot
6284   Объявляет — const FQuat ViewQuat = ViewRotation.Quaternion();
6285   Объявляет — const FQuat PitchQuat = PitchRot.Quaternion();
6286   Объявляет — const FQuat ResultQuat = ViewQuat * PitchQuat;
6289   Записывает в ViewRotation значение ResultQuat.Rotator()
6292 Объявляет — const float DistanceToCurrentLookAt = FVector::Dist( GetViewLocation(), GetLookAtLocation() );
6293 Объявляет — const float CameraSpeedDistanceScale = ShouldScaleCameraSpeedByDistance() ? FMath::Min(DistanceToCurrentLookAt / 1000.f, 1000.f) : 1.f;
6296 Обновляет ViewLocation операцией += с InDrag * CameraSpeedDistanceScale
6298 Если ( !bDollyCamera )
6300   Объявляет — const FQuat CameraOrientation = FQuat::MakeFromEuler( ViewRotation.Euler() );
6301   Объявляет — FVector Direction = CameraOrientation.RotateVector( FVector(1,0,0) );
6303   Вызывает SetLookAtLocation( ViewLocation + Direction * DistanceToCurrentLookAt )
6306 Вызывает SetViewLocation(ViewLocation)
6307 Вызывает SetViewRotation(ViewRotation)
6309 Если (bUsingOrbitCamera)
6311   Объявляет — FVector LookAtPoint = GetLookAtLocation();
6312   Объявляет — const float DistanceToLookAt = FVector::Dist( ViewLocation, LookAtPoint );
6314   Вызывает SetViewLocationForOrbiting( LookAtPoint, DistanceToLookAt )
6317 Вызывает PerspectiveCameraMoved()
```

<a id="sym-1126304"></a>

## FEditorViewportClient::EnableCameraLock

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6321 · function

```
void FEditorViewportClient::EnableCameraLock(bool bEnable)
```

AST · строки 6321–6337

```
6323 Записывает в bCameraLock значение bEnable
6325 Если (bCameraLock)
6327   Вызывает SetViewLocation( DefaultOrbitLocation + DefaultOrbitZoom )
6328   Вызывает SetViewRotation( DefaultOrbitRotation )
6329   Вызывает SetLookAtLocation( DefaultOrbitLookAt )
6331 Иначе
6333   Вызывает ToggleOrbitCamera( false )
6336 Записывает в bUsingOrbitCamera значение bCameraLock
```

<a id="sym-1126305"></a>

## FEditorViewportClient::GetJoystickState

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6339 · function

```
FCachedJoystickState * FEditorViewportClient::GetJoystickState(const uint32 InControllerID)
```

AST · строки 6339–6351

```
6341 Объявляет — FCachedJoystickState* CurrentState = JoystickStateMap.FindRef(InControllerID);
6342 Если (CurrentState == NULL)
6345   Записывает в CurrentState значение new FCachedJoystickState()
6346   Записывает в CurrentState->JoystickType значение 0
6347   Вызывает JoystickStateMap.Add(InControllerID, CurrentState)
6350 Возвращает CurrentState
```

<a id="sym-1126306"></a>

## FEditorViewportClient::SetCameraLock

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6353 · function

```
void FEditorViewportClient::SetCameraLock()
```

AST · строки 6353–6357

```
6355 Вызывает EnableCameraLock(!bCameraLock)
6356 Вызывает Invalidate()
```

<a id="sym-1126307"></a>

## FEditorViewportClient::IsCameraLocked

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6359 · function

```
bool FEditorViewportClient::IsCameraLocked() const
```

AST · строки 6359–6362

```
6361 Возвращает bCameraLock
```

<a id="sym-1126308"></a>

## FEditorViewportClient::SetShowGrid

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6364 · function

```
void FEditorViewportClient::SetShowGrid()
```

AST · строки 6364–6372

```
6366 Вызывает EngineShowFlags.SetGrid(!EngineShowFlags.Grid)
6367 Если (FEngineAnalytics::IsAvailable())
6369   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("EngineShowFlags.Grid"), EngineShowFlags.Grid ? TEXT("True") : TEXT("False"))
6371 Вызывает Invalidate()
```

<a id="sym-1126309"></a>

## FEditorViewportClient::IsSetShowGridChecked

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6374 · function

```
bool FEditorViewportClient::IsSetShowGridChecked() const
```

AST · строки 6374–6377

```
6376 Возвращает EngineShowFlags.Grid
```

<a id="sym-1126310"></a>

## FEditorViewportClient::SetShowBounds

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6379 · function

```
void FEditorViewportClient::SetShowBounds(bool bShow)
```

Передаёт управление EngineShowFlags.SetBounds с аргументами bShow. Сам вызов записан как отдельная инструкция.

AST · строки 6379–6382

```
6381 Вызывает EngineShowFlags.SetBounds(bShow)
```

<a id="sym-1126311"></a>

## FEditorViewportClient::ToggleShowBounds

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6384 · function

```
void FEditorViewportClient::ToggleShowBounds()
```

AST · строки 6384–6392

```
6386 Вызывает EngineShowFlags.SetBounds(!EngineShowFlags.Bounds)
6387 Если (FEngineAnalytics::IsAvailable())
6389   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("Bounds"), FString::Printf(TEXT("%d"), EngineShowFlags.Bounds))
6391 Вызывает Invalidate()
```

<a id="sym-1126312"></a>

## FEditorViewportClient::IsSetShowBoundsChecked

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6394 · function

```
bool FEditorViewportClient::IsSetShowBoundsChecked() const
```

AST · строки 6394–6397

```
6396 Возвращает EngineShowFlags.Bounds
```

<a id="sym-1126313"></a>

## FEditorViewportClient::UpdateHiddenCollisionDrawing

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6399 · function

```
void FEditorViewportClient::UpdateHiddenCollisionDrawing()
```

AST · строки 6399–6420

```
6401 Объявляет — FSceneInterface* SceneInterface = GetScene();
6402 Если (SceneInterface != nullptr)
6404   Объявляет — UWorld* World = SceneInterface->GetWorld();
6405   Если (World != nullptr)
6408     Объявляет — bool bCollisionMode = EngineShowFlags.Collision || EngineShowFlags.CollisionVisibility || EngineShowFlags.CollisionPawn;
6411     Если (World->bCreateRenderStateForHiddenComponentsWithCollsion != bCollisionMode)
6413       Записывает в World->bCreateRenderStateForHiddenComponentsWithCollsion значение bCollisionMode
6416       Объявляет — FGlobalComponentRecreateRenderStateContext Recreate;
```

<a id="sym-1126314"></a>

## FEditorViewportClient::SetShowCollision

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6423 · function

```
void FEditorViewportClient::SetShowCollision()
```

AST · строки 6423–6428

```
6425 Вызывает EngineShowFlags.SetCollision(!EngineShowFlags.Collision)
6426 Вызывает UpdateHiddenCollisionDrawing()
6427 Вызывает Invalidate()
```

<a id="sym-1126315"></a>

## FEditorViewportClient::IsSetShowCollisionChecked

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6430 · function

```
bool FEditorViewportClient::IsSetShowCollisionChecked() const
```

AST · строки 6430–6433

```
6432 Возвращает EngineShowFlags.Collision
```

<a id="sym-1126316"></a>

## FEditorViewportClient::ToggleGeometryInspectionShowWireframe

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6435 · function

```
void FEditorViewportClient::ToggleGeometryInspectionShowWireframe()
```

AST · строки 6435–6439

```
6437 Записывает в bIsGeometryInspectionWireframeOn значение !bIsGeometryInspectionWireframeOn
6438 Вызывает Invalidate()
```

<a id="sym-1126317"></a>

## FEditorViewportClient::IsSetGeometryInspectionShowWireframe

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6441 · function

```
bool FEditorViewportClient::IsSetGeometryInspectionShowWireframe() const
```

AST · строки 6441–6444

```
6443 Возвращает bIsGeometryInspectionWireframeOn
```

<a id="sym-1126318"></a>

## FEditorViewportClient::SetChannelMask

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6446 · function

```
void FEditorViewportClient::SetChannelMask(EColorChannelMask InColorChannelMask)
```

AST · строки 6446–6459

```
6449 Если (ChannelMaskParams.ColorChannelMask == InColorChannelMask)
6451   Записывает в ChannelMaskParams.ColorChannelMask значение EColorChannelMask::All
6453 Иначе
6455   Записывает в ChannelMaskParams.ColorChannelMask значение InColorChannelMask
6458 Вызывает Invalidate()
```

<a id="sym-1126319"></a>

## FEditorViewportClient::IsChannelBeingMasked

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6461 · function

```
bool FEditorViewportClient::IsChannelBeingMasked(EColorChannelMask InColorChannelMask) const
```

Результат определяет оператор == для левого операнда ChannelMaskParams.ColorChannelMask и правого операнда InColorChannelMask.

AST · строки 6461–6464

```
6463 Возвращает ChannelMaskParams.ColorChannelMask == InColorChannelMask
```

<a id="sym-1126320"></a>

## FEditorViewportClient::SetViewMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6466 · function

```
void FEditorViewportClient::SetViewMode(EViewModeIndex InViewModeIndex)
```

AST · строки 6466–6491

```
6468 Записывает в ViewModeParam значение -1
6469 Записывает в ViewModeParamName значение NAME_None
6470 Вызывает ViewModeParamNameMap.Empty()
6472 Если (IsPerspective())
6474   Если (InViewModeIndex == VMI_MaterialTextureScaleAccuracy)
6476     Вызывает FEditorBuildUtils::UpdateTextureStreamingMaterialBindings(GetWorld())
6479   Записывает в PerspViewModeIndex значение InViewModeIndex
6480   Вызывает ApplyViewMode(PerspViewModeIndex, true, EngineShowFlags)
6481   Записывает в bForcingUnlitForNewMap значение false
6483 Иначе
6485   Записывает в OrthoViewModeIndex значение InViewModeIndex
6486   Вызывает ApplyViewMode(OrthoViewModeIndex, false, EngineShowFlags)
6489 Вызывает UpdateHiddenCollisionDrawing()
6490 Вызывает Invalidate()
```

<a id="sym-1126321"></a>

## FEditorViewportClient::SetGeometryInspectionViewMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6493 · function

```
void FEditorViewportClient::SetGeometryInspectionViewMode(EViewModeIndex ViewModeIndex)
```

AST · строки 6493–6513

```
6495 Объявляет — static const IConsoleVariable* ICNaniteVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite"));
6497 Объявляет — const bool bNanitesEnabled = (ICNaniteVar == nullptr || ICNaniteVar->GetBool());
6499 Если (bNanitesEnabled)
6501   Объявляет — const FText WarningText(LOCTEXT("GeometryInspectionViewModesDontWorkWithNanite", "Geometry Inspection view modes only display non-Nanite geometry."));
6502   Вызывает UE_LOGF(LogEditorModes, Warning, "%ls", *WarningText.ToString())
6504   Объявляет — FNotificationInfo Info(WarningText);
6505   Записывает в Info.Image значение FAppStyle::GetBrush("Icons.WarningWithColor")
6506   Записывает в Info.ExpireDuration значение 5.0f
6507   Записывает в Info.SubText значение LOCTEXT("GeometryInspectionViewModesDontWorkWithNaniteSubText", "View fallback meshes by disabling Nanite in the Details panel (Rendering -> Disallow Nanite).")
6509   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
6512 Вызывает SetViewMode(ViewModeIndex)
```

<a id="sym-1126322"></a>

## FEditorViewportClient::SetZebraViewMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6515 · function

```
void FEditorViewportClient::SetZebraViewMode(bool bHorizontalZebraMode)
```

AST · строки 6515–6525

```
6517 Если (UMaterialInstanceDynamic* MaterialInstance = Cast<UMaterialInstanceDynamic>(GEngine->ZebraMaterialInstance))
6519   Объявляет — FLinearColor Color = bHorizontalZebraMode ? FLinearColor(0, 0, 1) : FLinearColor(1, 0, 0);
6521   Вызывает MaterialInstance->SetVectorParameterValue(GeometryInspectionZebraMaterialParameterNames::Orientation, Color)
6524 Вызывает SetGeometryInspectionViewMode(VMI_Zebra)
```

<a id="sym-1126323"></a>

## FEditorViewportClient::IsZebraViewModeEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6527 · function

```
bool FEditorViewportClient::IsZebraViewModeEnabled(bool bHorizontal) const
```

AST · строки 6527–6552

```
6529 Если (IsViewModeEnabled(VMI_Zebra))
6531   Если (UMaterialInstanceDynamic* MaterialInstance = Cast<UMaterialInstanceDynamic>(GEngine->ZebraMaterialInstance))
6533     Объявляет — FLinearColor Color;
6534     Если (MaterialInstance->GetVectorParameterValue(GeometryInspectionZebraMaterialParameterNames::Orientation, Color))
6536       Если (Color.B == 1.0f && bHorizontal)
6538         Возвращает true
6541       Если (Color.R == 1.0f && !bHorizontal)
6543         Возвращает true
6546       Возвращает false
6551 Возвращает false
```

<a id="sym-1126324"></a>

## FEditorViewportClient::SetZebraViewModeStripeCount

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6554 · function

```
void FEditorViewportClient::SetZebraViewModeStripeCount(uint8 InStripeCount)
```

AST · строки 6554–6565

```
6556 Если (InStripeCount>0 && InStripeCount<=64)
6558   Если (UMaterialInstanceDynamic* MaterialInstance = Cast<UMaterialInstanceDynamic>(GEngine->ZebraMaterialInstance))
6560     Вызывает MaterialInstance->SetScalarParameterValue(GeometryInspectionZebraMaterialParameterNames::StripeCount, InStripeCount)
6562     Вызывает Invalidate()
```

<a id="sym-1126325"></a>

## FEditorViewportClient::GetZebraViewModeStripeCount

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6567 · function

```
uint8 FEditorViewportClient::GetZebraViewModeStripeCount()
```

AST · строки 6567–6580

```
6569 Если (UMaterialInstanceDynamic* MaterialInstance = Cast<UMaterialInstanceDynamic>(GEngine->ZebraMaterialInstance))
6571   Объявляет — FHashedMaterialParameterInfo ParameterInfo(GeometryInspectionZebraMaterialParameterNames::StripeCount);
6572   Объявляет — float Value;
6573   Если (MaterialInstance->GetScalarParameterValue(ParameterInfo, Value))
6575     Возвращает Value
6579 Возвращает 1
```

<a id="sym-1126326"></a>

## FEditorViewportClient::SetViewModes

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6582 · function

```
void FEditorViewportClient::SetViewModes(const EViewModeIndex InPerspViewModeIndex,const EViewModeIndex InOrthoViewModeIndex)
```

AST · строки 6582–6598

```
6584 Записывает в PerspViewModeIndex значение InPerspViewModeIndex
6585 Записывает в OrthoViewModeIndex значение InOrthoViewModeIndex
6587 Если (IsPerspective())
6589   Вызывает ApplyViewMode(PerspViewModeIndex, true, EngineShowFlags)
6591 Иначе
6593   Вызывает ApplyViewMode(OrthoViewModeIndex, false, EngineShowFlags)
6596 Вызывает UpdateHiddenCollisionDrawing()
6597 Вызывает Invalidate()
```

<a id="sym-1126327"></a>

## FEditorViewportClient::SetViewModeParam

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6600 · function

```
void FEditorViewportClient::SetViewModeParam(int32 InViewModeParam)
```

AST · строки 6600–6607

```
6602 Записывает в ViewModeParam значение InViewModeParam
6603 Объявляет — FName* BoundName = ViewModeParamNameMap.Find(ViewModeParam);
6604 Записывает в ViewModeParamName значение BoundName ? *BoundName : FName()
6606 Вызывает Invalidate()
```

<a id="sym-1126328"></a>

## FEditorViewportClient::IsViewModeParam

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6609 · function

```
bool FEditorViewportClient::IsViewModeParam(int32 InViewModeParam) const
```

AST · строки 6609–6621

```
6611 Объявляет — const FName* MappedName = ViewModeParamNameMap.Find(ViewModeParam);
6613 Если (MappedName)
6615   Возвращает ViewModeParam == InViewModeParam && ViewModeParamName == *MappedName
6617 Иначе
6619   Возвращает ViewModeParam == InViewModeParam && ViewModeParamName == NAME_None
```

<a id="sym-1126329"></a>

## FEditorViewportClient::GetViewMode

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6623 · function

```
EViewModeIndex FEditorViewportClient::GetViewMode() const
```

AST · строки 6623–6626

```
6625 Возвращает (IsPerspective()) ? PerspViewModeIndex : OrthoViewModeIndex
```

<a id="sym-1126330"></a>

## FEditorViewportClient::Invalidate

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6628 · function

```
void FEditorViewportClient::Invalidate(bool bInvalidateChildViews,bool bInvalidateHitProxies)
```

AST · строки 6628–6643

```
6630 Если ( Viewport )
6632   Если ( bInvalidateHitProxies )
6635     Вызывает Viewport->Invalidate()
6637   Иначе
6640     Вызывает Viewport->InvalidateDisplay()
```

<a id="sym-1126331"></a>

## FEditorViewportClient::MouseEnter

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6645 · function

```
void FEditorViewportClient::MouseEnter(FViewport * InViewport,int32 x,int32 y)
```

AST · строки 6645–6652

```
6647 Вызывает ModeTools->MouseEnter(this, Viewport, x, y)
6649 Вызывает MouseMove(InViewport, x, y)
6651 Вызывает PixelInspectorRealtimeManagement(this, true)
```

<a id="sym-1126332"></a>

## FEditorViewportClient::MouseMove

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6654 · function

```
void FEditorViewportClient::MouseMove(FViewport * InViewport,int32 x,int32 y)
```

AST · строки 6654–6665

```
6656 Вызывает check(IsInGameThread())
6658 Записывает в CurrentMousePos значение FIntPoint(x, y)
6661 Вызывает ModeTools->MouseMove(this, Viewport, x, y)
6663 Записывает в CachedLastMouseX значение x
6664 Записывает в CachedLastMouseY значение y
```

<a id="sym-1126333"></a>

## FEditorViewportClient::MouseLeave

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6667 · function

```
void FEditorViewportClient::MouseLeave(FViewport * InViewport)
```

AST · строки 6667–6678

```
6669 Вызывает check(IsInGameThread())
6671 Вызывает ModeTools->MouseLeave(this, Viewport)
6673 Записывает в CurrentMousePos значение FIntPoint(-1, -1)
6675 Вызывает FCommonViewportClient::MouseLeave(InViewport)
6677 Вызывает PixelInspectorRealtimeManagement(this, false)
```

<a id="sym-1126334"></a>

## FEditorViewportClient::GetCursorWorldLocationFromMousePos

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6680 · function

```
FViewportCursorLocation FEditorViewportClient::GetCursorWorldLocationFromMousePos()
```

AST · строки 6680–6698

```
6683 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
6690 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
6693 Возвращает FViewportCursorLocation(View, this, Viewport->GetMouseX(), Viewport->GetMouseY() )
```

<a id="sym-1126335"></a>

## FEditorViewportClient::CapturedMouseMove

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6700 · function

```
void FEditorViewportClient::CapturedMouseMove(FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

AST · строки 6700–6720

```
6703 Если (ModeTools->CapturedMouseMove(this, InViewport, InMouseX, InMouseY))
6705   Записывает в RequiredCursorVisibiltyAndAppearance.bDontResetCursor значение true
6706   Вызывает UpdateRequiredCursorVisibility()
6707   Вызывает ApplyRequiredCursorVisibility()
6709   Если (Viewport->IsSoftwareCursorVisible())
6711     Вызывает Viewport->SetSoftwareCursorPosition(FVector2D(InMouseX, InMouseY))
6713   Завершает вызов без значения
6716 Вызывает UpdateRequiredCursorVisibility()
6717 Вызывает ApplyRequiredCursorVisibility()
6719 Вызывает CapturedMouseMoves.Add(FIntPoint(InMouseX, InMouseY))
```

<a id="sym-1126336"></a>

## FEditorViewportClient::ProcessAccumulatedPointerInput

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6722 · function

```
void FEditorViewportClient::ProcessAccumulatedPointerInput(FViewport * InViewport)
```

AST · строки 6722–6726

```
6724 Вызывает ModeTools->ProcessCapturedMouseMoves(this, InViewport, CapturedMouseMoves)
6725 Вызывает CapturedMouseMoves.Reset()
```

<a id="sym-1126337"></a>

## FEditorViewportClient::OpenScreenshot

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6728 · function

```
void FEditorViewportClient::OpenScreenshot(FString SourceFilePath)
```

AST · строки 6728–6731

```
6730 Вызывает FPlatformProcess::ExploreFolder( *( FPaths::GetPath( SourceFilePath ) ) )
```

<a id="sym-1126338"></a>

## FEditorViewportClient::TakeScreenshot

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6733 · function

```
void FEditorViewportClient::TakeScreenshot(FViewport * InViewport,bool bInValidatViewport)
```

AST · строки 6733–6871

```
6735 Объявляет — FHighResScreenshotConfig& HighResScreenshotConfig = GetHighResScreenshotConfig();
6737 Если (!ensure(HighResScreenshotConfig.ImageWriteQueue))
6739   Завершает вызов без значения
6744 Если ( bInValidatViewport )
6747   Вызывает Invalidate( false, true )
6751 Вызывает InViewport->Draw()
6754 Объявляет — FNotificationInfo Info(FText::GetEmpty());
6755 Записывает в Info.ExpireDuration значение 5.0f
6756 Записывает в Info.bUseSuccessFailIcons значение false
6757 Записывает в Info.bUseLargeFont значение false
6759 Объявляет — TSharedPtr<SNotificationItem> SaveMessagePtr = FSlateNotificationManager::Get().AddNotification(Info);
6760 Вызывает SaveMessagePtr->SetCompletionState(SNotificationItem::CS_Fail)
6762 Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
6765 Объявляет — bool bHdrEnabled = InViewport->GetSceneHDREnabled();
6766 Объявляет — const FIntRect CaptureRect = FIntRect(0, 0, InViewport->GetRenderTargetTextureSizeXY().X, InViewport->GetRenderTargetTextureSizeXY().Y);
6768 Если (!bHdrEnabled)
6770   Объявляет — TArray<FColor> RawPixels;
6771   Вызывает RawPixels.SetNum(CaptureRect.Area())
6772   Если (!InViewport->ReadPixels(RawPixels, FReadSurfaceDataFlags(RCM_UNorm, CubeFace_MAX), CaptureRect))
6775     Вызывает SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotFailedViewport", "Screenshot failed, unable to read image from viewport" ))
6776     Завершает вызов без значения
6779   Объявляет — TUniquePtr<TImagePixelData<FColor>> PixelData = MakeUnique<TImagePixelData<FColor>>(InViewport->GetRenderTargetTextureSizeXY(), TArray64<FColor>(MoveTemp(RawPixels)));
6781   Вызывает check(PixelData->IsDataWellFormed())
6782   Записывает в ImageTask->PixelData значение MoveTemp(PixelData)
6785   Вызывает ImageTask->AddPreProcessorToSetAlphaOpaque()
6787 Иначе
6789   Объявляет — TArray<FLinearColor> RawPixels;
6790   Вызывает RawPixels.SetNum(CaptureRect.Area())
6791   Если (!InViewport->ReadLinearColorPixels(RawPixels, FReadSurfaceDataFlags(RCM_MinMax, CubeFace_MAX), CaptureRect))
6794     Вызывает SaveMessagePtr->SetText(NSLOCTEXT("UnrealEd", "ScreenshotFailedViewport", "Screenshot failed, unable to read image from viewport"))
6795     Завершает вызов без значения
6798   Вызывает ConvertPixelDataToSCRGB(RawPixels, InViewport->GetDisplayOutputFormat())
6800   Объявляет — TUniquePtr<TImagePixelData<FLinearColor>> PixelData = MakeUnique<TImagePixelData<FLinearColor>>(InViewport->GetRenderTargetTextureSizeXY(), TArray64<FLinearColor>(MoveTemp(RawPixels)));
6802   Вызывает check(PixelData->IsDataWellFormed())
6803   Записывает в ImageTask->PixelData значение MoveTemp(PixelData)
6806   Вызывает ImageTask->AddPreProcessorToSetAlphaOpaque()
6810 Объявляет — const FString& Directory = GetDefault<ULevelEditorMiscSettings>()->EditorScreenshotSaveDirectory.Path;
6811 Если ( !IFileManager::Get().MakeDirectory(*Directory, true ) )
6814   Вызывает UE_LOGF(LogEditorViewport, Warning, "Failed to create directory %ls", *FPaths::ConvertRelativePathToFull(Directory))
6815   Вызывает SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotFailedFolder", "Screenshot capture failed, unable to create save directory (see log)" ))
6816   Завершает вызов без значения
6820 Вызывает HighResScreenshotConfig.SetHDRCapture(bHdrEnabled)
6823 Записывает в ImageTask->Format значение bHdrEnabled ? EImageFormat::EXR : EImageFormat::PNG
6824 Записывает в ImageTask->CompressionQuality значение (int32)EImageCompressionQuality::Default
6826 Объявляет — const TCHAR* FileExtension = bHdrEnabled ? TEXT("exr") : TEXT("png");
6828 Объявляет — bool bGeneratedFilename = FFileHelper::GenerateNextBitmapFilename(Directory / TEXT("ScreenShot"), FileExtension, ImageTask->Filename);
6829 Если (!bGeneratedFilename)
6831   Вызывает SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotFailed_TooManyScreenshots", "Screenshot failed, too many screenshots in output directory" ))
6832   Завершает вызов без значения
6835 Объявляет — FString HyperLinkString = FPaths::ConvertRelativePathToFull(ImageTask->Filename);
6840 Записывает в ImageTask->OnCompleted значение [HyperLinkString, SaveMessagePtr](bool bCompletedSuccessfully) { if (bCompletedSuccessfully) { auto OpenScreenshotFolder = [HyperLinkString] { FPlatformProcess::ExploreFolder( *FPaths::GetPath(HyperLinkString) ); }; SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotSavedAs", "Screenshot capture saved as" )); SaveMessagePtr->SetHyperlink(FSimpleDelegate::CreateLambda(OpenScreenshotFolder), FText::FromString(HyperLinkString)); SaveMessagePtr->SetCompletionState(SNotificationItem::CS_Success); } else { SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotFailed_CouldNotSave", "Screenshot failed, unable to save" )); SaveMessagePtr->SetCompletionState(SNotificationItem::CS_Fail); } }
6861 Объявляет — TFuture<bool> CompletionFuture = HighResScreenshotConfig.ImageWriteQueue->Enqueue(MoveTemp(ImageTask));
6862 Если (CompletionFuture.IsValid())
6864   Вызывает SaveMessagePtr->SetCompletionState(SNotificationItem::CS_Pending)
6866 Иначе
6869   Вызывает SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotFailedWrite", "Screenshot failed, corrupt data captured from the viewport." ))
```

<a id="sym-1126339"></a>

## FEditorViewportClient::TakeScreenshot::__anon64d60dfb0702

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6841 · function

```
FEditorViewportClient::TakeScreenshot::__anon64d60dfb0702(bool bCompletedSuccessfully)
```

Лямбда AST · строки 6841–6859

```
6840 Захват лямбды — [HyperLinkString, SaveMessagePtr]
6842 Если (bCompletedSuccessfully)
6844   Объявляет — auto OpenScreenshotFolder = [HyperLinkString] { FPlatformProcess::ExploreFolder( *FPaths::GetPath(HyperLinkString) ); };
6849   Вызывает SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotSavedAs", "Screenshot capture saved as" ))
6851   Вызывает SaveMessagePtr->SetHyperlink(FSimpleDelegate::CreateLambda(OpenScreenshotFolder), FText::FromString(HyperLinkString))
6852   Вызывает SaveMessagePtr->SetCompletionState(SNotificationItem::CS_Success)
6854 Иначе
6856   Вызывает SaveMessagePtr->SetText(NSLOCTEXT( "UnrealEd", "ScreenshotFailed_CouldNotSave", "Screenshot failed, unable to save" ))
6857   Вызывает SaveMessagePtr->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-1126340"></a>

## FEditorViewportClient::TakeScreenshot::__anon64d60dfb0702::__anon64d60dfb0802

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6845 · function

```
FEditorViewportClient::TakeScreenshot::__anon64d60dfb0702::__anon64d60dfb0802
```

Лямбда AST · строки 6845–6847

```
6844 Захват лямбды — [HyperLinkString]
6846 Вызывает FPlatformProcess::ExploreFolder( *FPaths::GetPath(HyperLinkString) )
```

<a id="sym-1126341"></a>

## FEditorViewportClient::InputTakeScreenshot

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6876 · function

```
bool FEditorViewportClient::InputTakeScreenshot(FViewport * InViewport,FKey Key,EInputEvent Event)
```

AST · строки 6876–6901

```
6878 Объявляет — const bool F9Down = InViewport->KeyState(EKeys::F9);
6881 Объявляет — bool bHandled = false;
6883 Если ( F9Down )
6885   Если ( Key == EKeys::LeftMouseButton )
6887     Если ( Event == IE_Pressed )
6890       Вызывает Invalidate( false, true )
6892     Иначе
6892       Если ( Event == IE_Released )
6894         Вызывает TakeScreenshot(InViewport,false)
6896     Записывает в bHandled значение true
6900 Возвращает bHandled
```

<a id="sym-1126342"></a>

## FEditorViewportClient::TakeHighResScreenShot

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6903 · function

```
void FEditorViewportClient::TakeHighResScreenShot()
```

AST · строки 6903–6909

```
6905 Если (Viewport)
6907   Вызывает Viewport->TakeHighResScreenShot()
```

<a id="sym-1126343"></a>

## ClipBitmapDataScreenshotDataEditor

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6912 · function

```
void ClipBitmapDataScreenshotDataEditor(bool & bWriteAlpha,TArray<FColorType> & Bitmap,FIntPoint & BitmapSize,const FIntRect & CaptureRect,bool bCaptureAreaValid)
```

AST · строки 6912–6963

```
6914 Объявляет — FHighResScreenshotConfig& HighResScreenshotConfig = GetHighResScreenshotConfig();
6918 Объявляет — FIntRect SourceRect = FIntRect(0, 0, 0, 0);
6919 Если (GIsHighResScreenshot && bCaptureAreaValid)
6922   Записывает в SourceRect значение HighResScreenshotConfig.CaptureRegion
6925 Записывает в bWriteAlpha значение false
6929 Если (GIsHighResScreenshot && HighResScreenshotConfig.bMaskEnabled)
6931   Записывает в bWriteAlpha значение HighResScreenshotConfig.MergeMaskIntoAlpha(Bitmap, CaptureRect)
6935 Если (!SourceRect.IsEmpty())
6937   Объявляет — const int32 OldWidth = BitmapSize.X;
6938   Объявляет — const int32 OldHeight = BitmapSize.Y;
6941   Объявляет — int CaptureMinX = FMath::Clamp(SourceRect.Min.X, 0, OldWidth);
6942   Объявляет — int CaptureMinY = FMath::Clamp(SourceRect.Min.Y, 0, OldHeight);
6944   Объявляет — int CaptureMaxX = FMath::Clamp(SourceRect.Max.X, 0, OldWidth);
6945   Объявляет — int CaptureMaxY = FMath::Clamp(SourceRect.Max.Y, 0, OldHeight);
6947   Объявляет — int32 NewWidth = CaptureMaxX - CaptureMinX;
6948   Объявляет — int32 NewHeight = CaptureMaxY - CaptureMinY;
6950   Если (NewWidth > 0 && NewHeight > 0 && NewWidth != OldWidth && NewHeight != OldHeight)
6952     Объявляет — FColorType* const Data = Bitmap.GetData();
6954     Цикл — for (int32 Row = 0; Row < NewHeight; Row++)
6956       Вызывает FMemory::Memmove(Data + Row * NewWidth, Data + (Row + CaptureMinY) * OldWidth + CaptureMinX, NewWidth * sizeof(*Data))
6959     Вызывает Bitmap.RemoveAt(NewWidth * NewHeight, OldWidth * OldHeight - NewWidth * NewHeight, EAllowShrinking::No)
6960     Записывает в BitmapSize значение FIntPoint(NewWidth, NewHeight)
```

<a id="sym-1126344"></a>

## RequestSaveScreenshot

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 6966 · function

```
bool RequestSaveScreenshot(bool bWriteAlpha,TArray<FColorType> & Bitmap,FIntPoint & BitmapSize,TChannelType OpaqueAlphaValue)
```

AST · строки 6966–7014

```
6968 Объявляет — FHighResScreenshotConfig& HighResScreenshotConfig = GetHighResScreenshotConfig();
6969 Объявляет — bool bIsScreenshotSaved = false;
6970 Объявляет — bool bSuppressWritingToFile = false;
6971 Ветка препроцессора — #if UE_SCREENSHOT_TRACE_ENABLED
6972   Если (SHOULD_TRACE_SCREENSHOT())
6974     Записывает в bSuppressWritingToFile значение FTraceScreenshot::ShouldSuppressWritingToFile()
6975     Вызывает FTraceScreenshot::TraceScreenshot(BitmapSize.X, BitmapSize.Y, Bitmap, FScreenshotRequest::GetFilename())
6979 Если (!bSuppressWritingToFile)
6981   Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
6982   Записывает в ImageTask->PixelData значение MakeUnique<TImagePixelData<FColorType>>(BitmapSize, TArray64<FColorType>(MoveTemp(Bitmap)))
6985   Если (!bWriteAlpha)
6987     Вызывает ImageTask->AddPreProcessorToSetAlphaOpaque()
6990   Вызывает HighResScreenshotConfig.PopulateImageTaskParams(*ImageTask)
6991   Записывает в ImageTask->Filename значение FScreenshotRequest::GetFilename()
6995   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
6996   Объявляет — EImageFormat ImageFormat = ImageWrapperModule.GetImageFormatFromExtension(*ImageTask->Filename);
6997   Если (ImageFormat != EImageFormat::Invalid)
6999     Записывает в ImageTask->Format значение ImageFormat
7004   Объявляет — TFuture<bool> CompletionFuture = HighResScreenshotConfig.ImageWriteQueue->Enqueue(MoveTemp(ImageTask));
7005   Если (CompletionFuture.IsValid())
7009     Записывает в bIsScreenshotSaved значение CompletionFuture.Get()
7013 Возвращает bIsScreenshotSaved
```

<a id="sym-1126345"></a>

## FEditorViewportClient::ProcessScreenShots

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7016 · function

```
bool FEditorViewportClient::ProcessScreenShots(FViewport * InViewport)
```

AST · строки 7016–7110

```
7018 Объявляет — bool bIsScreenshotSaved = false;
7020 Если (GIsDumpingMovie || FScreenshotRequest::IsScreenshotRequested() || GIsHighResScreenshot)
7023   Объявляет — FIntRect CaptureRect(0, 0, 0, 0);
7025   Объявляет — FHighResScreenshotConfig& HighResScreenshotConfig = GetHighResScreenshotConfig();
7026   Объявляет — bool bCaptureAreaValid = HighResScreenshotConfig.CaptureRegion.Area() > 0;
7028   Если (!ensure(HighResScreenshotConfig.ImageWriteQueue))
7030     Возвращает false
7036   Если (GIsHighResScreenshot && !bCaptureAreaValid)
7039     Объявляет — bool bUseScreenPercentage = GEngine && GEngine->IsStereoscopic3D(InViewport);
7041     Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InViewport, GetScene(), EngineShowFlags) .SetRealtimeUpdate(IsRealtime()) .SetViewModeParam(ViewModeParam, ViewModeParamName));
7048     Вызывает ViewFamily.EngineShowFlags.SetScreenPercentage(bUseScreenPercentage)
7050     Объявляет — auto* ViewportBak = Viewport;
7051     Записывает в Viewport значение InViewport
7052     Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
7053     Записывает в Viewport значение ViewportBak
7054     Записывает в CaptureRect значение View->UnscaledViewRect
7057   Объявляет — bool bHdrEnabled = InViewport->GetSceneHDREnabled();
7060   Объявляет — FIntPoint BitmapSize = CaptureRect.Area() > 0 ? CaptureRect.Size() : InViewport->GetSizeXY();
7061   Если (!bHdrEnabled)
7063     Объявляет — TArray<FColor> Bitmap;
7064     Если (GetViewportScreenShot(InViewport, Bitmap, CaptureRect))
7066       Объявляет — bool bWriteAlpha = false;
7067       Вызывает ClipBitmapDataScreenshotDataEditor(bWriteAlpha, Bitmap, BitmapSize, CaptureRect, bCaptureAreaValid)
7069       Если (FScreenshotRequest::OnScreenshotCaptured().IsBound())
7071         Объявляет — TArray<FColor> BitmapForBroadcast(Bitmap);
7073         Если (!bWriteAlpha)
7076           Перебор — for (FColor& Pixel : BitmapForBroadcast)
7076             Записывает в Pixel.A значение 255
7079         Вызывает FScreenshotRequest::OnScreenshotCaptured().Broadcast(BitmapSize.X, BitmapSize.Y, MoveTemp(BitmapForBroadcast))
7082       Записывает в bIsScreenshotSaved значение RequestSaveScreenshot(bWriteAlpha, Bitmap, BitmapSize, 255)
7085   Иначе
7087     Объявляет — TArray<FLinearColor> BitmapHDR;
7088     Если (GetViewportScreenShotHDR(InViewport, BitmapHDR, CaptureRect))
7090       Объявляет — bool bWriteAlpha = false;
7091       Вызывает ClipBitmapDataScreenshotDataEditor(bWriteAlpha, BitmapHDR, BitmapSize, CaptureRect, bCaptureAreaValid)
7092       Записывает в bIsScreenshotSaved значение RequestSaveScreenshot(bWriteAlpha, BitmapHDR, BitmapSize, 1.0f)
7097   Вызывает FScreenshotRequest::Reset()
7098   Ветка препроцессора — #if UE_SCREENSHOT_TRACE_ENABLED
7099     Вызывает FTraceScreenshot::Reset()
7101   Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().Broadcast()
7104   Записывает в GAreScreenMessagesEnabled значение GScreenMessagesRestoreState
7106   Вызывает InViewport->InvalidateHitProxy()
7109 Возвращает bIsScreenshotSaved
```

<a id="sym-1126346"></a>

## FEditorViewportClient::DrawBoundingBox

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7112 · function

```
void FEditorViewportClient::DrawBoundingBox(FBox & Box,FCanvas * InCanvas,const FSceneView * InView,const FViewport * InViewport,const FLinearColor & InColor,const bool bInDrawBracket,const FString & InLabelText)
```

AST · строки 7112–7196

```
7114 Объявляет — FVector BoxCenter, BoxExtents;
7115 Вызывает Box.GetCenterAndExtents( BoxCenter, BoxExtents )
7118 Объявляет — const FVector4 ProjBoxCenter = InView->WorldToScreen(BoxCenter);
7121 Если ( ProjBoxCenter.W > 0.f )
7124   Объявляет — const FVector Verts[8] = { FVector( 1, 1, 1), FVector( 1, 1,-1), FVector( 1,-1, 1), FVector( 1,-1,-1), FVector(-1, 1, 1), FVector(-1, 1,-1), FVector(-1,-1, 1), FVector(-1,-1,-1) };
7133   Объявляет — const int32 HalfX = 0.5f * InViewport->GetSizeXY().X;
7134   Объявляет — const int32 HalfY = 0.5f * InViewport->GetSizeXY().Y;
7136   Объявляет — FVector2D ScreenBoxMin(1000000000, 1000000000);
7137   Объявляет — FVector2D ScreenBoxMax(-1000000000, -1000000000);
7139   Цикл — for(int32 j=0; j<8; j++)
7142     Объявляет — const FVector WorldVert = BoxCenter + (Verts[j]*BoxExtents);
7143     Объявляет — FVector2D PixelVert;
7144     Если (InView->ScreenToPixel(InView->WorldToScreen(WorldVert),PixelVert))
7147       Записывает в ScreenBoxMin.X значение FMath::Min<int32>(ScreenBoxMin.X, PixelVert.X)
7148       Записывает в ScreenBoxMin.Y значение FMath::Min<int32>(ScreenBoxMin.Y, PixelVert.Y)
7150       Записывает в ScreenBoxMax.X значение FMath::Max<int32>(ScreenBoxMax.X, PixelVert.X)
7151       Записывает в ScreenBoxMax.Y значение FMath::Max<int32>(ScreenBoxMax.Y, PixelVert.Y)
7155   Обновляет ScreenBoxMax операцией /= с InCanvas->GetDPIScale()
7156   Обновляет ScreenBoxMin операцией /= с InCanvas->GetDPIScale()
7158   Объявляет — FCanvasLineItem LineItem( FVector2D( 0.0f, 0.0f ), FVector2D( 0.0f, 0.0f ) );
7159   Вызывает LineItem.SetColor( InColor )
7160   Если ( bInDrawBracket )
7163     Объявляет — const float DeltaX = ScreenBoxMax.X - ScreenBoxMin.X;
7164     Объявляет — const float DeltaY = ScreenBoxMax.X - ScreenBoxMin.X;
7165     Объявляет — const FIntPoint Offset( DeltaX * 0.2f, DeltaY * 0.2f );
7167     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMin.X, ScreenBoxMin.Y), FVector2D(ScreenBoxMin.X + Offset.X, ScreenBoxMin.Y) )
7168     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMin.X, ScreenBoxMax.Y), FVector2D(ScreenBoxMin.X + Offset.X, ScreenBoxMax.Y) )
7170     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMax.X, ScreenBoxMin.Y), FVector2D(ScreenBoxMax.X - Offset.X, ScreenBoxMin.Y) )
7171     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMax.X, ScreenBoxMax.Y), FVector2D(ScreenBoxMax.X - Offset.X, ScreenBoxMax.Y) )
7173     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMin.X, ScreenBoxMin.Y), FVector2D(ScreenBoxMin.X, ScreenBoxMin.Y + Offset.Y) )
7174     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMax.X, ScreenBoxMin.Y), FVector2D(ScreenBoxMax.X, ScreenBoxMin.Y + Offset.Y) )
7176     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMin.X, ScreenBoxMax.Y), FVector2D(ScreenBoxMin.X, ScreenBoxMax.Y - Offset.Y) )
7177     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMax.X, ScreenBoxMax.Y), FVector2D(ScreenBoxMax.X, ScreenBoxMax.Y - Offset.Y) )
7179   Иначе
7182     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMin.X, ScreenBoxMin.Y), FVector2D(ScreenBoxMin.X, ScreenBoxMax.Y) )
7183     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMin.X, ScreenBoxMax.Y), FVector2D(ScreenBoxMax.X, ScreenBoxMax.Y) )
7184     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMax.X, ScreenBoxMax.Y), FVector2D(ScreenBoxMax.X, ScreenBoxMin.Y) )
7185     Вызывает LineItem.Draw( InCanvas, FVector2D(ScreenBoxMax.X, ScreenBoxMin.Y), FVector2D(ScreenBoxMin.X, ScreenBoxMin.Y) )
7189   Если (InLabelText.Len() > 0)
7191     Объявляет — FCanvasTextItem TextItem( FVector2D( ScreenBoxMin.X + ((ScreenBoxMax.X - ScreenBoxMin.X) * 0.5f),ScreenBoxMin.Y), FText::FromString( InLabelText ), GEngine->GetMediumFont(), InColor );
7192     Записывает в TextItem.bCentreX значение true
7193     Вызывает InCanvas->DrawItem( TextItem )
```

<a id="sym-1126347"></a>

## FEditorViewportClient::DrawActorScreenSpaceBoundingBox

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7198 · function

```
void FEditorViewportClient::DrawActorScreenSpaceBoundingBox(FCanvas * InCanvas,const FSceneView * InView,FViewport * InViewport,AActor * InActor,const FLinearColor & InColor,const bool bInDrawBracket,const FString & InLabelText)
```

AST · строки 7198–7225

```
7200 Вызывает check( InActor != NULL )
7204 Объявляет — UBillboardComponent* Sprite = InActor->FindComponentByClass<UBillboardComponent>();
7206 Объявляет — FBox ActorBox;
7207 Если ( Sprite != NULL )
7209   Записывает в ActorBox значение Sprite->Bounds.GetBox()
7211 Иначе
7213   Объявляет — const bool bNonColliding = true;
7214   Записывает в ActorBox значение InActor->GetComponentsBoundingBox( bNonColliding )
7219 Если ( !ActorBox.IsValid || ActorBox.GetExtent().GetMin() < KINDA_SMALL_NUMBER )
7221   Записывает в ActorBox значение FBox( InActor->GetActorLocation() - FVector( -20 ), InActor->GetActorLocation() + FVector( 20 ) )
7224 Вызывает DrawBoundingBox(ActorBox, InCanvas, InView, InViewport, InColor, bInDrawBracket, InLabelText)
```

<a id="sym-1126348"></a>

## FEditorViewportClient::SetGameView

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7227 · function

```
void FEditorViewportClient::SetGameView(bool bGameViewEnable)
```

AST · строки 7227–7280

```
7230 Объявляет — bool bCompositeEditorPrimitives = EngineShowFlags.CompositeEditorPrimitives;
7233 Объявляет — FEngineShowFlags GameFlags(ESFIM_Game);
7234 Объявляет — FEngineShowFlags EditorFlags(ESFIM_Editor);
7237 Если (EngineShowFlags.Game)
7239   Записывает в GameFlags значение EngineShowFlags
7240   Записывает в EditorFlags значение LastEngineShowFlags
7242 Иначе
7242   Если (LastEngineShowFlags.Game)
7244     Записывает в GameFlags значение LastEngineShowFlags
7245     Записывает в EditorFlags значение EngineShowFlags
7250 Если (bGameViewEnable)
7252   Записывает в EngineShowFlags значение GameFlags
7253   Записывает в LastEngineShowFlags значение EditorFlags
7255 Иначе
7257   Записывает в EngineShowFlags значение EditorFlags
7258   Записывает в LastEngineShowFlags значение GameFlags
7262 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(bCompositeEditorPrimitives)
7263 Вызывает LastEngineShowFlags.SetCompositeEditorPrimitives(bCompositeEditorPrimitives)
7266 Если (bGameViewEnable)
7268   Вызывает EngineShowFlags.SetModeWidgets(true)
7269   Вызывает EngineShowFlags.SetSelection(false)
7270   Вызывает ShowWidget(false)
7273 Вызывает EngineShowFlags.SetSelectionOutline(bGameViewEnable ? false : GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
7275 Вызывает ApplyViewMode(GetViewMode(), IsPerspective(), EngineShowFlags)
7277 Записывает в bInGameViewMode значение bGameViewEnable
7279 Вызывает Invalidate()
```

<a id="sym-1126349"></a>

## FEditorViewportClient::SetVREditView

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7283 · function

```
void FEditorViewportClient::SetVREditView(bool bVREditViewEnable)
```

AST · строки 7283–7334

```
7286 Объявляет — bool bCompositeEditorPrimitives = EngineShowFlags.CompositeEditorPrimitives;
7289 Объявляет — FEngineShowFlags VREditFlags(ESFIM_VREditing);
7290 Объявляет — FEngineShowFlags EditorFlags(ESFIM_Editor);
7293 Если (EngineShowFlags.VREditing)
7295   Записывает в VREditFlags значение EngineShowFlags
7296   Записывает в EditorFlags значение LastEngineShowFlags
7298 Иначе
7298   Если (LastEngineShowFlags.VREditing)
7300     Записывает в VREditFlags значение LastEngineShowFlags
7301     Записывает в EditorFlags значение EngineShowFlags
7306 Если (bVREditViewEnable)
7308   Записывает в EngineShowFlags значение VREditFlags
7309   Записывает в LastEngineShowFlags значение EditorFlags
7311 Иначе
7313   Записывает в EngineShowFlags значение EditorFlags
7314   Записывает в LastEngineShowFlags значение VREditFlags
7317 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(bCompositeEditorPrimitives)
7318 Вызывает LastEngineShowFlags.SetCompositeEditorPrimitives(bCompositeEditorPrimitives)
7321 Если (bVREditViewEnable)
7323   Вызывает EngineShowFlags.SetModeWidgets(false)
7324   Вызывает EngineShowFlags.SetBillboardSprites(false)
7327 Вызывает EngineShowFlags.SetSelectionOutline(bVREditViewEnable ? true : GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
7329 Вызывает ApplyViewMode(GetViewMode(), IsPerspective(), EngineShowFlags)
7331 Записывает в bInVREditViewMode значение bVREditViewEnable
7333 Вызывает Invalidate()
```

<a id="sym-1126350"></a>

## FEditorViewportClient::GetStatUnitData

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7336 · function

```
FStatUnitData * FEditorViewportClient::GetStatUnitData() const
```

Применяет унарный оператор & к StatUnitData и возвращает результат.

AST · строки 7336–7339

```
7338 Возвращает &StatUnitData
```

<a id="sym-1126351"></a>

## FEditorViewportClient::GetStatHitchesData

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7341 · function

```
FStatHitchesData * FEditorViewportClient::GetStatHitchesData() const
```

Применяет унарный оператор & к StatHitchesData и возвращает результат.

AST · строки 7341–7344

```
7343 Возвращает &StatHitchesData
```

<a id="sym-1126352"></a>

## FEditorViewportClient::GetEnabledStats

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7346 · function

```
const TArray<FString> * FEditorViewportClient::GetEnabledStats() const
```

Применяет унарный оператор & к EnabledStats и возвращает результат.

AST · строки 7346–7349

```
7348 Возвращает &EnabledStats
```

<a id="sym-1126353"></a>

## FEditorViewportClient::SetEnabledStats

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7351 · function

```
void FEditorViewportClient::SetEnabledStats(const TArray<FString> & InEnabledStats)
```

AST · строки 7351–7371

```
7353 Вызывает HandleViewportStatDisableAll(true)
7355 Записывает в EnabledStats значение InEnabledStats
7356 Если (EnabledStats.Num())
7358   Вызывает SetShowStats(true)
7359   Вызывает AddRealtimeOverride(true, LOCTEXT("RealtimeOverrideMessage_Stats", "Stats Display"))
7362 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
7363   Если (GEngine)
7365     Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
7367       Вызывает Audio::FAudioDebugger::ResolveDesiredStats(this)
```

<a id="sym-1126354"></a>

## FEditorViewportClient::IsStatEnabled

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7373 · function

```
bool FEditorViewportClient::IsStatEnabled(const FString & InName) const
```

Возвращает результат EnabledStats.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7373–7376

```
7375 Возвращает EnabledStats.Contains(InName)
```

<a id="sym-1126355"></a>

## FEditorViewportClient::UpdateViewportClientWindowDPIScale

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7378 · function

```
float FEditorViewportClient::UpdateViewportClientWindowDPIScale() const
```

AST · строки 7378–7391

```
7380 Объявляет — float DPIScale = 1.f;
7381 Если (EditorViewportWidget.IsValid())
7383   Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(EditorViewportWidget.Pin().ToSharedRef());
7384   Если (WidgetWindow.IsValid())
7386     Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
7390 Возвращает DPIScale
```

<a id="sym-1126356"></a>

## FEditorViewportClient::CalcViewRotationMatrixForControllingActorView

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7393 · function

```
FMatrix FEditorViewportClient::CalcViewRotationMatrixForControllingActorView(const FRotator & InViewRotation) const
```

Возвращает результат FInverseRotationMatrix с аргументами InViewRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7393–7396

```
7395 Возвращает FInverseRotationMatrix(InViewRotation)
```

<a id="sym-1126357"></a>

## FEditorViewportClient::CalcViewRotationMatrix

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7398 · function

```
FMatrix FEditorViewportClient::CalcViewRotationMatrix(const FRotator & InViewRotation) const
```

AST · строки 7398–7412

```
7400 Объявляет — const FViewportCameraTransform& ViewTransform = GetViewTransform();
7402 Если (bUsingOrbitCamera)
7405   Возвращает FTranslationMatrix(ViewTransform.GetLocation()) * ViewTransform.ComputeOrbitMatrix()
7407 Иначе
7410   Возвращает FInverseRotationMatrix(InViewRotation)
```

<a id="sym-1126358"></a>

## FEditorViewportClient::EnableOverrideEngineShowFlags

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7414 · function

```
void FEditorViewportClient::EnableOverrideEngineShowFlags(TUniqueFunction<void (FEngineShowFlags &)> OverrideFunc)
```

AST · строки 7414–7417

```
7416 Записывает в OverrideShowFlagsFunc значение MoveTemp(OverrideFunc)
```

<a id="sym-1126359"></a>

## FEditorViewportClient::DisableOverrideEngineShowFlags

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7419 · function

```
void FEditorViewportClient::DisableOverrideEngineShowFlags()
```

Выполняет присваивание OverrideShowFlagsFunc из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7419–7422

```
7421 Записывает в OverrideShowFlagsFunc значение nullptr
```

<a id="sym-1126360"></a>

## FEditorViewportClient::GetMinimumOrthoZoom

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7424 · function

```
float FEditorViewportClient::GetMinimumOrthoZoom() const
```

AST · строки 7424–7427

```
7426 Возвращает FMath::Max(GetDefault<ULevelEditorViewportSettings>()->MinimumOrthographicZoom, MIN_ORTHOZOOM)
```

<a id="sym-1126361"></a>

## FEditorViewportClient::OnObjectTransacted

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7429 · function

```
void FEditorViewportClient::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & Event)
```

AST · строки 7429–7447

```
7431 Если (Event.GetEventType() == ETransactionObjectEventType::Snapshot)
7433   Завершает вызов без значения
7437 Если (Object->HasAnyFlags(RF_ClassDefaultObject))
7439   Завершает вызов без значения
7442 Объявляет — UWorld* const World = GetWorld();
7443 Если (World && (Object->GetWorld() == World) && !World->IsGameWorld())
7445   Вызывает CachedWorldBounds.Init()
```

<a id="sym-1126362"></a>

## FEditorViewportClient::OnPostLoadMap

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7449 · function

```
void FEditorViewportClient::OnPostLoadMap(uint32 MapChangeFlags)
```

AST · строки 7449–7457

```
7451 Если (GWorld == GetWorld() && !GWorld->IsGameWorld())
7453   Вызывает CachedWorldBounds.Init()
7454   Вызывает OrthographicFarPlane.Reset()
7455   Вызывает OrthographicNearPlane.Reset()
```

<a id="sym-1126363"></a>

## FEditorViewportStats::bInitialized

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7461 · prototype

```
bool FEditorViewportStats::bInitialized(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1126364"></a>

## FEditorViewportStats::bUsingCalledThisFrame

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7462 · prototype

```
bool FEditorViewportStats::bUsingCalledThisFrame(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1126365"></a>

## FEditorViewportStats::LastUsing

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7463 · prototype

```
FEditorViewportStats::Category FEditorViewportStats::LastUsing(FEditorViewportStats::CAT_MAX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1126366"></a>

## FEditorViewportStats::Initialize

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7466 · function

```
void FEditorViewportStats::Initialize()
```

AST · строки 7466–7473

```
7468 Если ( !bInitialized )
7470   Записывает в bInitialized значение true
7471   Вызывает FMemory::Memzero(DataPoints)
```

<a id="sym-1126367"></a>

## FEditorViewportStats::Used

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7475 · function

```
void FEditorViewportStats::Used(FEditorViewportStats::Category InCategory)
```

AST · строки 7475–7479

```
7477 Вызывает Initialize()
7478 Обновляет DataPoints[InCategory] операцией += с 1
```

<a id="sym-1126368"></a>

## FEditorViewportStats::BeginFrame

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7481 · function

```
void FEditorViewportStats::BeginFrame()
```

AST · строки 7481–7485

```
7483 Вызывает Initialize()
7484 Записывает в bUsingCalledThisFrame значение false
```

<a id="sym-1126369"></a>

## FEditorViewportStats::Using

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7487 · function

```
void FEditorViewportStats::Using(Category InCategory)
```

AST · строки 7487–7498

```
7489 Вызывает Initialize()
7491 Записывает в bUsingCalledThisFrame значение true
7493 Если ( LastUsing != InCategory )
7495   Записывает в LastUsing значение InCategory
7496   Обновляет DataPoints[InCategory] операцией += с 1
```

<a id="sym-1126370"></a>

## FEditorViewportStats::NoOpUsing

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7500 · function

```
void FEditorViewportStats::NoOpUsing()
```

AST · строки 7500–7505

```
7502 Вызывает Initialize()
7504 Записывает в bUsingCalledThisFrame значение true
```

<a id="sym-1126371"></a>

## FEditorViewportStats::EndFrame

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7507 · function

```
void FEditorViewportStats::EndFrame()
```

AST · строки 7507–7515

```
7509 Вызывает Initialize()
7511 Если ( !bUsingCalledThisFrame )
7513   Записывает в LastUsing значение FEditorViewportStats::CAT_MAX
```

<a id="sym-1126372"></a>

## FEditorViewportStats::SendUsageData

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7517 · function

```
void FEditorViewportStats::SendUsageData()
```

AST · строки 7517–7554

```
7519 Вызывает Initialize()
7521 Операция — static_assert(FEditorViewportStats::CAT_MAX == 22, "If the number of categories change you need to add more entries below!");
7523 Объявляет — TArray<FAnalyticsEventAttribute> PerspectiveUsage;
7524 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Keyboard.WASD"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_KEYBOARD_WASD]))
7525 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Keyboard.UpDown"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_KEYBOARD_UP_DOWN]))
7526 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Keyboard.FovZoom"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_KEYBOARD_FOV_ZOOM]))
7527 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Dolly"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_DOLLY]))
7528 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Pan"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_PAN]))
7529 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Scroll"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_SCROLL]))
7530 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Orbit.Rotation"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_ORBIT_ROTATION]))
7531 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Orbit.Pan"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_ORBIT_PAN]))
7532 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Orbit.Zoom"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_MOUSE_ORBIT_ZOOM]))
7533 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Gesture.Scroll"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_GESTURE_SCROLL]))
7534 Вызывает PerspectiveUsage.Add(FAnalyticsEventAttribute(FString("Gesture.Magnify"), DataPoints[FEditorViewportStats::CAT_PERSPECTIVE_GESTURE_MAGNIFY]))
7536 Объявляет — TArray<FAnalyticsEventAttribute> OrthographicUsage;
7537 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Keyboard.WASD"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_KEYBOARD_WASD]))
7538 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Keyboard.UpDown"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_KEYBOARD_UP_DOWN]))
7539 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Keyboard.FovZoom"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_KEYBOARD_FOV_ZOOM]))
7540 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Zoom"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ZOOM]))
7541 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Pan"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_PAN]))
7542 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Scroll"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_SCROLL]))
7543 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Orbit.Rotation"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ORBIT_ROTATION]))
7544 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Orbit.Pan"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ORBIT_PAN]))
7545 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Mouse.Orbit.Zoom"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_MOUSE_ORBIT_ZOOM]))
7546 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Gesture.Scroll"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_GESTURE_SCROLL]))
7547 Вызывает OrthographicUsage.Add(FAnalyticsEventAttribute(FString("Gesture.Magnify"), DataPoints[FEditorViewportStats::CAT_ORTHOGRAPHIC_GESTURE_MAGNIFY]))
7549 Вызывает FEngineAnalytics::GetProvider().RecordEvent(FString("Editor.Usage.Viewport.Perspective"), PerspectiveUsage)
7550 Вызывает FEngineAnalytics::GetProvider().RecordEvent(FString("Editor.Usage.Viewport.Orthographic"), OrthographicUsage)
7553 Вызывает FMemory::Memzero(DataPoints)
```

<a id="sym-1126373"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7556 · function

```
UE_DEFINE_TCOMMANDS(FViewportNavigationCommands)
```

Границы Ctags · строки 7556–7566

```
7565 Пустое тело функции.
```

<a id="sym-1126374"></a>

## FViewportNavigationCommands::RegisterCommands

Source/Editor/UnrealEd/Private/EditorViewportClient.cpp, строка 7568 · function

```
void FViewportNavigationCommands::RegisterCommands()
```

AST · строки 7568–7587

```
7570 Вызывает UI_COMMAND(Forward, "Forward", "Moves the camera Forward", EUserInterfaceActionType::Button, FInputChord(EKeys::W))
7571 Вызывает UI_COMMAND(Backward, "Backward", "Moves the camera Backward", EUserInterfaceActionType::Button, FInputChord(EKeys::S))
7572 Вызывает UI_COMMAND(Left, "Left", "Moves the camera Left", EUserInterfaceActionType::Button, FInputChord(EKeys::A))
7573 Вызывает UI_COMMAND(Right, "Right", "Moves the camera Right", EUserInterfaceActionType::Button, FInputChord(EKeys::D))
7575 Вызывает UI_COMMAND(WorldUp, "World Up", "Moves the camera Up in world space", EUserInterfaceActionType::Button, FInputChord(EKeys::E))
7576 Вызывает UI_COMMAND(WorldDown, "World Down", "Moves the camera Down in world space", EUserInterfaceActionType::Button, FInputChord(EKeys::Q))
7577 Вызывает UI_COMMAND(LocalUp, "Local Up", "Moves the camera Up in local space", EUserInterfaceActionType::Button, FInputChord(EKeys::R))
7578 Вызывает UI_COMMAND(LocalDown, "Local Down", "Moves the camera Down in local space", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
7580 Вызывает UI_COMMAND(FovZoomIn, "FOV Zoom In", "Narrows the camers FOV", EUserInterfaceActionType::Button, FInputChord(EKeys::C))
7581 Вызывает UI_COMMAND(FovZoomOut, "FOV Zoom Out", "Widens the camera FOV", EUserInterfaceActionType::Button, FInputChord(EKeys::Z))
7583 Вызывает UI_COMMAND(RotateUp, "Rotate Up", "Rotates the camera Up", EUserInterfaceActionType::Button, FInputChord())
7584 Вызывает UI_COMMAND(RotateDown, "Rotate Down", "Rotates the camera Down", EUserInterfaceActionType::Button, FInputChord())
7585 Вызывает UI_COMMAND(RotateLeft, "Rotate Left", "Rotates the camera Left", EUserInterfaceActionType::Button, FInputChord())
7586 Вызывает UI_COMMAND(RotateRight, "Rotate Right", "Rotates the camera Right", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1126375"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 27 · function

```
UE_DEFINE_TCOMMANDS(FEditorViewportCommands)
```

Границы Ctags · строки 27–40

```
38 Вызывает AddBundle(ShowTextureScaleBundle, LOCTEXT("ShowTextureCommands_TextureScale_Bundle", "Show Texture Scale"))
39 Вызывает AddBundle(ShowTextureResolutionBundle, LOCTEXT("ShowTextureCommands_TextureResolution_Bundle", "Show Texture Resolution"))
```

<a id="sym-1126376"></a>

## FEditorViewportCommands::RegisterCommands

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 42 · function

```
void FEditorViewportCommands::RegisterCommands()
```

AST · строки 42–232

```
44 Вызывает UI_COMMAND( Perspective, "Perspective", "Switches the viewport to perspective view", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::G ) )
45 Вызывает UI_COMMAND( Front, "Front", "Switches the viewport to front view", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::H ) )
46 Вызывает UI_COMMAND( Back, "Back", "Switches the viewport to back view", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt | EModifierKey::Shift, EKeys::H ) )
47 Вызывает UI_COMMAND( Top, "Top", "Switches the viewport to top view", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::J ) )
48 Вызывает UI_COMMAND( Bottom, "Bottom", "Switches the viewport to bottom view", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt | EModifierKey::Shift, EKeys::J ) )
49 Вызывает UI_COMMAND( Left, "Left", "Switches the viewport to left view", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::K ) )
50 Вызывает UI_COMMAND( Right, "Right", "Switches the viewport to right view", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt | EModifierKey::Shift, EKeys::K ) )
51 Вызывает UI_COMMAND( Next, "Next", "Rotate through each view options", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Control | EModifierKey::Shift, EKeys::SpaceBar ) )
53 Вызывает UI_COMMAND(ViewportConfig_OnePane, "Layout One Pane", "Changes the viewport arrangement to one pane", EUserInterfaceActionType::ToggleButton, FInputChord())
54 Вызывает UI_COMMAND(ViewportConfig_TwoPanesH, "Layout Two Panes (horizontal)", "Changes the viewport arrangement to two panes, side-by-side", EUserInterfaceActionType::ToggleButton, FInputChord())
55 Вызывает UI_COMMAND(ViewportConfig_TwoPanesV, "Layout Two Panes (vertical)", "Changes the viewport arrangement to two panes, one above the other", EUserInterfaceActionType::ToggleButton, FInputChord())
56 Вызывает UI_COMMAND(ViewportConfig_ThreePanesLeft, "Layout Three Panes (one left, two right)", "Changes the viewport arrangement to three panes, one on the left, two on the right", EUserInterfaceActionType::ToggleButton, FInputChord())
57 Вызывает UI_COMMAND(ViewportConfig_ThreePanesRight, "Layout Three Panes (one right, two left)", "Changes the viewport arrangement to three panes, one on the right, two on the left", EUserInterfaceActionType::ToggleButton, FInputChord())
58 Вызывает UI_COMMAND(ViewportConfig_ThreePanesTop, "Layout Three Panes (one top, two bottom)", "Changes the viewport arrangement to three panes, one on the top, two on the bottom", EUserInterfaceActionType::ToggleButton, FInputChord())
59 Вызывает UI_COMMAND(ViewportConfig_ThreePanesBottom, "Layout Three Panes (one bottom, two top)", "Changes the viewport arrangement to three panes, one on the bottom, two on the top", EUserInterfaceActionType::ToggleButton, FInputChord())
60 Вызывает UI_COMMAND(ViewportConfig_FourPanesLeft, "Layout Four Panes (one left, three right)", "Changes the viewport arrangement to four panes, one on the left, three on the right", EUserInterfaceActionType::ToggleButton, FInputChord())
61 Вызывает UI_COMMAND(ViewportConfig_FourPanesRight, "Layout Four Panes (one right, three left)", "Changes the viewport arrangement to four panes, one on the right, three on the left", EUserInterfaceActionType::ToggleButton, FInputChord())
62 Вызывает UI_COMMAND(ViewportConfig_FourPanesTop, "Layout Four Panes (one top, three bottom)", "Changes the viewport arrangement to four panes, one on the top, three on the bottom", EUserInterfaceActionType::ToggleButton, FInputChord())
63 Вызывает UI_COMMAND(ViewportConfig_FourPanesBottom, "Layout Four Panes (one bottom, three top)", "Changes the viewport arrangement to four panes, one on the bottom, three on the top", EUserInterfaceActionType::ToggleButton, FInputChord())
64 Вызывает UI_COMMAND(ViewportConfig_FourPanes2x2, "Layout Four Panes (2x2)", "Changes the viewport arrangement to four panes, in a 2x2 grid", EUserInterfaceActionType::ToggleButton, FInputChord())
66 Вызывает UI_COMMAND( WireframeMode, "Brush Wireframe View Mode", "Renders the scene in brush wireframe", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Two ) )
67 Вызывает UI_COMMAND( UnlitMode, "Unlit View Mode", "Renders the scene with no lights", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Three ) )
68 Вызывает UI_COMMAND( LitMode, "Lit View Mode", "Renders the scene with normal lighting", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Four ) )
69 Вызывает UI_COMMAND( LitWireframeMode, "Lit Wireframe View Mode", "Renders the scene with normal lighting and a wireframe overlay", EUserInterfaceActionType::RadioButton, FInputChord())
71 Вызывает UI_COMMAND( PathTracingMode, "PathTracing View Mode", "Renders the scene using a path tracer", EUserInterfaceActionType::RadioButton, FInputChord())
72 Вызывает UI_COMMAND( RayTracingDebugMode, "Ray tracing Debug View Mode", "Renders the scene in ray tracing debug mode", EUserInterfaceActionType::RadioButton, FInputChord())
74 Вызывает UI_COMMAND( DetailLightingMode, "Detail Lighting View Mode", "Renders the scene with detailed lighting only", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Five ) )
75 Вызывает UI_COMMAND( LightingOnlyMode, "Lighting Only View Mode", "Renders the scene with lights only, no textures", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Six ) )
76 Вызывает UI_COMMAND( LightComplexityMode, "Light Complexity View Mode", "Renders the scene with light complexity visualization", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Seven ) )
77 Вызывает UI_COMMAND( ShaderComplexityMode, "Shader Complexity View Mode", "Renders the scene with shader complexity visualization", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Eight ) )
78 Вызывает UI_COMMAND( QuadOverdrawMode, "Quad Complexity View Mode", "Renders the scene with quad complexity visualization", EUserInterfaceActionType::RadioButton, FInputChord() )
79 Вызывает UI_COMMAND( ShaderComplexityWithQuadOverdrawMode, "Shader Complexity & Quads visualization", "Renders the scene with shader complexity and quad overdraw visualization", EUserInterfaceActionType::RadioButton, FInputChord() )
81 Вызывает UI_COMMAND( TexStreamAccPrimitiveDistanceMode, "Primitive Distance Accuracy View Mode", "Visualize the accuracy of the primitive distance computed for texture streaming", EUserInterfaceActionType::RadioButton, FInputChord() )
82 Вызывает UI_COMMAND( TexStreamAccMeshUVDensityMode, "Mesh UV Densities Accuracy View Mode", "Visualize the accuracy of the mesh UV densities computed for texture streaming", EUserInterfaceActionType::RadioButton, FInputChord() )
83 Вызывает UI_COMMAND( TexStreamAccMeshUVDensityAll, "All UV Channels", "Visualize the densities accuracy of all UV channels", EUserInterfaceActionType::RadioButton, FInputChord() )
85 Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < TEXSTREAM_MAX_NUM_UVCHANNELS; ++TexCoordIndex)
87   Объявляет — const FName CommandName = *FString::Printf(TEXT("ShowUVChannel%d"), TexCoordIndex);
88   Объявляет — const FText LocalizedName = FText::Format(LOCTEXT("ShowTexCoordCommands", "UV Channel {0}"), TexCoordIndex);
89   Объявляет — const FText LocalizedTooltip = FText::Format(LOCTEXT("ShowTexCoordCommands_ToolTip","Visualize the size accuracy of UV density for channel {0}"), TexCoordIndex);
91   Записывает в TexStreamAccMeshUVDensitySingle[TexCoordIndex] значение FUICommandInfoDecl(this->AsShared(), CommandName, LocalizedName, LocalizedTooltip).UserInterfaceType(EUserInterfaceActionType::RadioButton)
94 Вызывает UI_COMMAND( TexStreamAccMaterialTextureScaleMode, "Material Texture Scales Accuracy View Mode", "Visualize the accuracy of the material texture scales used for texture streaming", EUserInterfaceActionType::RadioButton, FInputChord() )
95 Вызывает UI_COMMAND( TexStreamAccMaterialTextureScaleAll, "All Textures", "Visualize the scales accuracy of all textures", EUserInterfaceActionType::RadioButton, FInputChord() )
96 Вызывает UI_COMMAND( RequiredTextureResolutionMode, "Required Texture Resolution View Mode", "Visualize the ratio between the currently streamed texture resolution and the resolution wanted by the GPU", EUserInterfaceActionType::RadioButton, FInputChord() )
98 Вызывает UI_COMMAND( StationaryLightOverlapMode, "Stationary Light Overlap View Mode", "Visualizes overlap of stationary lights", EUserInterfaceActionType::RadioButton, FInputChord() )
99 Вызывает UI_COMMAND( LightmapDensityMode, "Lightmap Density View Mode", "Renders the scene with lightmap density visualization", EUserInterfaceActionType::RadioButton, FInputChord( EModifierKey::Alt, EKeys::Zero ) )
101 Вызывает UI_COMMAND( GroupLODColorationMode, "Level of Detail Coloration View Mode", "Renders the scene using Level of Detail visualization", EUserInterfaceActionType::RadioButton, FInputChord())
102 Вызывает UI_COMMAND( LODColorationMode, "LOD Coloration View Mode", "Renders the scene using LOD color visualization", EUserInterfaceActionType::RadioButton, FInputChord() )
103 Вызывает UI_COMMAND( HLODColorationMode, "HLOD Coloration View Mode", "Renders the scene using HLOD color visualization", EUserInterfaceActionType::RadioButton, FInputChord())
105 Вызывает UI_COMMAND( GroupStreamingDeficitMode, "Streaming Deficit View Mode", "Renders the scene using streaming deficit visualization", EUserInterfaceActionType::RadioButton, FInputChord())
106 Вызывает UI_COMMAND( StreamingTextureDeficitMode, "Streaming Texture Deficit", "Colors primitives by texture streaming deficit (WantedMips vs ResidentMips)", EUserInterfaceActionType::RadioButton, FInputChord())
107 Вызывает UI_COMMAND( StreamingTextureResidencyMode, "Streaming Texture Residency", "Colors primitives by texture residency deficit (MaxLODs vs ResidentMips)", EUserInterfaceActionType::RadioButton, FInputChord())
108 Вызывает UI_COMMAND( StreamingMeshLODDeficitMode, "Streaming Mesh LOD Deficit", "Colors primitives by mesh LOD streaming deficit (WantedMips vs ResidentMips)", EUserInterfaceActionType::RadioButton, FInputChord())
109 Вызывает UI_COMMAND( StreamingMeshLODResidencyMode, "Streaming Mesh LOD Residency", "Colors primitives by mesh LOD residency deficit (MaxLODs vs ResidentLODs)", EUserInterfaceActionType::RadioButton, FInputChord())
111 Вызывает UI_COMMAND( VisualizeGPUSkinCacheMode, "Skin Cache Visualization View Mode", "Visualizes various aspects of Skin ache", EUserInterfaceActionType::RadioButton, FInputChord())
112 Вызывает FGPUSkinCacheVisualizationMenuCommands::Register()
114 Вызывает UI_COMMAND( VisualizeLWCComplexity, "LWC Complexity Visualization View Mode", "Visualizes LWC usages in materials", EUserInterfaceActionType::RadioButton, FInputChord())
116 Вызывает UI_COMMAND( VisualizeBufferMode, "Buffer Visualization View Mode", "Renders a set of selected post process materials, which visualize various intermediate render buffers (material attributes)", EUserInterfaceActionType::RadioButton, FInputChord())
117 Вызывает UI_COMMAND( VisualizeNaniteMode, "Nanite Visualization View Mode", "Visualizes various rendering aspects of Nanite.", EUserInterfaceActionType::RadioButton, FInputChord())
118 Вызывает UI_COMMAND( VisualizeLumenMode, "Lumen Visualization View Mode", "Visualizes Lumen debug views.", EUserInterfaceActionType::RadioButton, FInputChord())
119 Вызывает UI_COMMAND( VisualizeMegaLightsMode, "MegaLights Visualization View Mode", "Visualizes MegaLights debug views.", EUserInterfaceActionType::RadioButton, FInputChord())
120 Вызывает UI_COMMAND( VisualizeSubstrateMode, "Substrate Visualization View Mode", "Visualizes Substrate debug views.", EUserInterfaceActionType::RadioButton, FInputChord())
121 Вызывает UI_COMMAND( VisualizeGroomMode, "Groom Visualization View Mode", "Visualizes Groom debug views.", EUserInterfaceActionType::RadioButton, FInputChord())
122 Вызывает UI_COMMAND( VisualizeVirtualShadowMapMode, "Virtual Shadow Map Visualization View Mode", "Visualizes various rendering aspects of virtual shadow maps.", EUserInterfaceActionType::RadioButton, FInputChord())
123 Вызывает UI_COMMAND( VisualizeVirtualTextureMode, "Virtual Texture Visualization View Mode", "Visualizes various rendering aspects of virtual textures", EUserInterfaceActionType::RadioButton, FInputChord())
125 Вызывает UI_COMMAND( ReflectionOverrideMode, "Reflections View Mode", "Renders the scene with reflections only", EUserInterfaceActionType::RadioButton, FInputChord() )
126 Вызывает UI_COMMAND( CollisionPawn, "Player Collision", "Renders player collision visualization", EUserInterfaceActionType::RadioButton, FInputChord() )
127 Вызывает UI_COMMAND( CollisionVisibility, "Visibility Collision", "Renders visibility collision visualization", EUserInterfaceActionType::RadioButton, FInputChord() )
129 Вызывает UI_COMMAND( GeometryInspectionClayMode, "Geometry Inspection Clay Mode", "Displays using clay material to evaluate surface curvature and smoothness.", EUserInterfaceActionType::RadioButton, FInputChord())
130 Вызывает UI_COMMAND( GeometryInspectionZebraHorizontalMode, "Horizontal", "Displays simulated light reflections using stripes to evaluate surface curvature and smoothness.", EUserInterfaceActionType::RadioButton, FInputChord())
131 Вызывает UI_COMMAND( GeometryInspectionZebraVerticalMode, "Vertical", "Displays simulated light reflections using stripes to evaluate surface curvature and smoothness.", EUserInterfaceActionType::RadioButton, FInputChord())
132 Вызывает UI_COMMAND( GeometryInspectionFrontBackFaceMode, "Geometry Inspection Front/Back Face Mode", "Highlights front-facing and back-facing polygons differently to evaluate face normals.", EUserInterfaceActionType::RadioButton, FInputChord())
133 Вызывает UI_COMMAND( GeometryInspectionRandomColorMode, "Geometry Inspection Random Color Mode", "Assigns random colors to individual elements or components to improve visual distinction between overlapping or adjacent parts.", EUserInterfaceActionType::RadioButton, FInputChord())
134 Вызывает UI_COMMAND( GeometryInspectionShowWireframe, "Use Wireframe", "Use Wireframe in Geometry Inspection Modes.", EUserInterfaceActionType::Check, FInputChord())
136 Вызывает UI_COMMAND(AllChannelsMask, "RGB", "Show all color channels", EUserInterfaceActionType::RadioButton, FInputChord())
137 Вызывает UI_COMMAND(RedChannelMask, "Red", "Show only the red color channel", EUserInterfaceActionType::RadioButton, FInputChord())
138 Вызывает UI_COMMAND(GreenChannelMask, "Green", "Show only the green color channel", EUserInterfaceActionType::RadioButton, FInputChord())
139 Вызывает UI_COMMAND(BlueChannelMask, "Blue", "Show only the blue color channel", EUserInterfaceActionType::RadioButton, FInputChord())
140 Вызывает UI_COMMAND(AlphaChannelMask, "Alpha", "Show only the alpha color channel", EUserInterfaceActionType::RadioButton, FInputChord())
142 Вызывает UI_COMMAND( ToggleRealTime, "Realtime", "Toggles real time rendering in this viewport", EUserInterfaceActionType::ToggleButton, FInputChord( EModifierKey::Control, EKeys::R ) )
143 Вызывает UI_COMMAND( ToggleStats, "Show Stats", "Toggles the ability to show stats in this viewport (enables realtime)", EUserInterfaceActionType::ToggleButton, FInputChord( EModifierKey::Shift, EKeys::L ) )
144 Вызывает UI_COMMAND( ToggleFPS, "Show FPS", "Toggles showing frames per second in this viewport (enables realtime)", EUserInterfaceActionType::ToggleButton, FInputChord( EModifierKey::Control|EModifierKey::Shift, EKeys::H ) )
146 Вызывает UI_COMMAND( ScreenCapture, "Screen Capture", "Take a screenshot of the active viewport.", EUserInterfaceActionType::Button, FInputChord(EKeys::F9) )
147 Вызывает UI_COMMAND( ScreenCaptureForProjectThumbnail, "Update Project Thumbnail", "Take a screenshot of the active viewport for use as the project thumbnail.", EUserInterfaceActionType::Button, FInputChord() )
149 Вызывает UI_COMMAND( IncrementPositionGridSize, "Grid Size (Position): Increment", "Increases the position grid size setting by one", EUserInterfaceActionType::Button, FInputChord( EKeys::RightBracket ) )
150 Вызывает UI_COMMAND( DecrementPositionGridSize, "Grid Size (Position): Decrement", "Decreases the position grid size setting by one", EUserInterfaceActionType::Button, FInputChord( EKeys::LeftBracket ) )
151 Вызывает UI_COMMAND( IncrementRotationGridSize, "Grid Size (Rotation): Increment", "Increases the rotation grid size setting by one", EUserInterfaceActionType::Button, FInputChord( EModifierKey::Shift, EKeys::RightBracket ) )
152 Вызывает UI_COMMAND( DecrementRotationGridSize, "Grid Size (Rotation): Decrement", "Decreases the rotation grid size setting by one", EUserInterfaceActionType::Button, FInputChord( EModifierKey::Shift, EKeys::LeftBracket ) )
154 Вызывает UI_COMMAND(SelectMode, "Select Mode", "Select objects", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Q))
155 Вызывает UI_COMMAND( TranslateMode, "Translate Mode", "Select and translate objects", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::W) )
156 Вызывает UI_COMMAND( RotateMode, "Rotate Mode", "Select and rotate objects", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::E) )
157 Вызывает UI_COMMAND( ScaleMode, "Scale Mode", "Select and scale objects", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::R) )
158 Вызывает UI_COMMAND( TranslateRotateMode, "Combined Translate and Rotate Mode", "Select and translate or rotate objects", EUserInterfaceActionType::RadioButton, FInputChord() )
159 Вызывает UI_COMMAND( TranslateRotate2DMode, "2D Mode", "Select and translate or rotate objects in 2D", EUserInterfaceActionType::RadioButton, FInputChord())
161 Вызывает UI_COMMAND( ShrinkTransformWidget, "Shrink Transform Widget", "Shrink the level editor transform widget", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::LeftBracket) )
162 Вызывает UI_COMMAND( ExpandTransformWidget, "Expand Transform Widget", "Expand the level editor transform widget", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::RightBracket) )
164 Вызывает UI_COMMAND( RelativeCoordinateSystem_World, "World Space", "Move and rotate objects relative to the cardinal world axes", EUserInterfaceActionType::RadioButton, FInputChord() )
171 Вызывает UI_COMMAND( RelativeCoordinateSystem_Local, "Local Space", "Move and rotate objects relative to the object's local axes", EUserInterfaceActionType::RadioButton, FInputChord() )
178 Вызывает UI_COMMAND( RelativeCoordinateSystem_Parent, "Parent Space", "Move and rotate objects relative to the parent's axes", EUserInterfaceActionType::RadioButton, FInputChord() )
185 Вызывает UI_COMMAND( RelativeCoordinateSystem_Explicit, "Explicit Space", "Move objects relative to the parent's axes and rotate them using gimbal axes", EUserInterfaceActionType::RadioButton, FInputChord() )
193 Ветка препроцессора — #if PLATFORM_MAC
194   Вызывает UI_COMMAND( CycleTransformGizmoCoordSystem, "Cycle Transform Coordinate System", "Cycles the transform gizmo coordinate systems between world and local (object) space", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command, EKeys::Tilde))
195   Ветка препроцессора — #else
196     Вызывает UI_COMMAND( CycleTransformGizmoCoordSystem, "Cycle Transform Coordinate System", "Cycles the transform gizmo coordinate systems between world and local (object) space", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Tilde))
198 Вызывает UI_COMMAND( CycleTransformGizmos, "Cycle Between Translate, Rotate, and Scale", "Cycles the transform gizmos between translate, rotate, and scale", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar) )
200 Вызывает UI_COMMAND( IncreaseGizmoSize, "Increase Gizmo Size", "Increases the size of the translation gizmo.", EUserInterfaceActionType::Button, FInputChord(EKeys::Equals, EModifierKey::Shift) )
201 Вызывает UI_COMMAND( DecreaseGizmoSize, "Decrease Gizmo Size", "Decreases the size of the translation gizmo.", EUserInterfaceActionType::Button, FInputChord(EKeys::Hyphen, EModifierKey::Shift) )
202 Вызывает UI_COMMAND( ResetGizmoSize, "Reset Gizmo Size", "Resets the size of the translation gizmo to its default state.", EUserInterfaceActionType::Button, FInputChord(EKeys::Equals) )
204 Вызывает UI_COMMAND( FocusAllViewportsToSelection, "Frame Selected Actors in All Viewports", "Centers all open viewports on the selected actors", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Shift) )
205 Вызывает UI_COMMAND( FocusViewportToSelection, "Frame Selected", "Centers the viewport on the selected actors", EUserInterfaceActionType::Button, FInputChord( EKeys::F ) )
206 Вызывает UI_COMMAND( FocusAndClipViewportToSelection, "Frame & Clip To Selected", "Centers the viewport on the selected actors and clips the near view plane to them", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control | EModifierKey::Alt) )
207 Вызывает UI_COMMAND( FocusOutlinerToSelection, "Frame Selected in Outliner", "Focuses the selected actors in all open outliners", EUserInterfaceActionType::Button, FInputChord() )
208 Вызывает UI_COMMAND( FocusOutlinerToContextFolder, "Frame Current Folder in Outliner", "Focuses the current folder (if it's set) in the outliner", EUserInterfaceActionType::Button, FInputChord() )
210 Вызывает UI_COMMAND( UseOrthographicClippingPlanes, "Ortho Clipping Planes", "Whether or not the depth of the orthographic view should be clipped.", EUserInterfaceActionType::Check, FInputChord() )
211 Вызывает UI_COMMAND( DismissOrthographicClippingPlanes, "Dismiss Ortho Clipping Planes", "Resets the orthographic clipping planes and hides the visualization of viewport depth.", EUserInterfaceActionType::Button, FInputChord() )
213 Вызывает UI_COMMAND( Snapping, "Snapping", "Enables or disables all snapping", EUserInterfaceActionType::ToggleButton, FInputChord() )
214 Вызывает UI_COMMAND( LocationGridSnap, "Grid Snap", "Toggle whether objects snap to a grid when you move them.\nUse the submenu to choose the grid size.", EUserInterfaceActionType::ToggleButton, FInputChord() )
215 Вызывает UI_COMMAND( RotationGridSnap, "Rotation Snap", "Toggle whether objects snap to preset angles when you rotate them.\nUse the submenu to choose the angle increment.", EUserInterfaceActionType::ToggleButton, FInputChord() )
216 Вызывает UI_COMMAND( Layer2DSnap, "Layer2D Snap", "Enables or disables snapping objects to a 2D layer", EUserInterfaceActionType::ToggleButton, FInputChord())
217 Вызывает UI_COMMAND( ScaleGridSnap, "Scale Snap", "Toggle whether objects resize by a preset ratio when you scale them.\nUse the submenu to choose the scaling increment.", EUserInterfaceActionType::ToggleButton, FInputChord() )
218 Вызывает UI_COMMAND( CurrentTRSSnapToggle, "Toggle Current TRS Snap", "Temporarily enables or disables snapping for the current transform mode while held; quick-press to toggle permanently.", EUserInterfaceActionType::Button, FInputChord( EKeys::X ) )
219 Вызывает UI_COMMAND( SurfaceSnapping, "Surface Snapping", "Toggle whether objects snap to surfaces when you drag them.\nUse the submenu to set up the snapping behavior.", EUserInterfaceActionType::ToggleButton, FInputChord( EKeys::Z ) )
220 Вызывает UI_COMMAND( RotateToSurfaceNormal, "Rotate to Surface Normal", "If enabled, actors rotation will match that of their snapping surface", EUserInterfaceActionType::ToggleButton, FInputChord() )
222 Вызывает UI_COMMAND( ToggleAutoExposure, "Auto", "If enabled, enables automatic exposure", EUserInterfaceActionType::ToggleButton, FInputChord() )
223 Вызывает UI_COMMAND( ToggleInGameExposure, "Game Settings", "If enabled, uses game settings", EUserInterfaceActionType::ToggleButton, FInputChord() )
225 Вызывает UI_COMMAND(ToggleOverrideViewportScreenPercentage, "Custom Override", "Overrides the screen percentage of this viewport with custom value", EUserInterfaceActionType::ToggleButton, FInputChord())
226 Вызывает UI_COMMAND(OpenEditorPerformanceProjectSettings, "Project Settings...", "Opens the project settings for viewport performance", EUserInterfaceActionType::Button, FInputChord())
227 Вызывает UI_COMMAND(OpenEditorPerformanceEditorPreferences, "Editor Preferences...", "Opens the editor preferences for viewport performance", EUserInterfaceActionType::Button, FInputChord())
229 Вызывает UI_COMMAND(ToggleInViewportContextMenu, "In-Viewport Context Menu", "Shows a contextual menu of key properties and actions for the selected items in the viewport.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Tab))
231 Вызывает UI_COMMAND(ToggleDistanceBasedCameraSpeed, "Distance Based Camera Speed", "If enabled, scale the perspective camera speed based on the distance between the camera and its look-at position.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1126377"></a>

## GetViewModeOptionsMenuLabel

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 238 · function

```
FText GetViewModeOptionsMenuLabel(EViewModeIndex ViewModeIndex)
```

AST · строки 238–308

```
240 Если (ViewModeIndex == VMI_MeshUVDensityAccuracy)
242   Возвращает LOCTEXT("ViewParamMenuTitle_UVChannels", "UV Channels")
244 Иначе
244   Если (ViewModeIndex == VMI_MaterialTextureScaleAccuracy || ViewModeIndex == VMI_RequiredTextureResolution)
248     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
249     Объявляет — TArray<FAssetData> SelectedAssetData;
250     Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssetData)
252     Цикл — for ( auto AssetIt = SelectedAssetData.CreateConstIterator(); AssetIt; ++AssetIt )
255       Если (AssetIt->IsAssetLoaded())
257         Объявляет — const UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(AssetIt->GetAsset());
258         Если (MaterialInterface)
260           Возвращает LOCTEXT("ViewParamMenuTitle_TexturesFromContentBrowser", "Textures (Content Browser)")
268     Объявляет — TArray<UPrimitiveComponent*> SelectedComponents;
269     Вызывает GEditor->GetSelectedComponents()->GetSelectedObjects(SelectedComponents)
271     Объявляет — TArray<AActor*> SelectedActors;
272     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
273     Перебор — for (AActor* Actor : SelectedActors)
275       Перебор — for (UActorComponent* Component : Actor->GetComponents())
277         Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
279           Вызывает SelectedComponents.Add(PrimComp)
284     Перебор — for (const UPrimitiveComponent* SelectedComponent : SelectedComponents)
286       Если (SelectedComponent)
288         Объявляет — const int32 NumMaterials = SelectedComponent->GetNumMaterials();
289         Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
291           Объявляет — const UMaterialInterface* MaterialInterface = SelectedComponent->GetMaterial(MaterialIndex);
292           Если (MaterialInterface)
294             Возвращает LOCTEXT("ViewParamMenuTitle_TexturesFromSceneSelection", "Textures (Scene Selection)")
301     Возвращает LOCTEXT("ViewParamMenuTitle_Textures", "Textures")
303   Иначе
307 Возвращает LOCTEXT("ViewParamMenuTitle", "View Mode Options")
```

<a id="sym-1126378"></a>

## GetSelectedMaterials

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 310 · function

```
void GetSelectedMaterials(TArray<const UMaterialInterface * > & SelectedMaterials)
```

AST · строки 310–365

```
313 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
314 Объявляет — TArray<FAssetData> SelectedAssetData;
315 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssetData)
317 Цикл — for ( auto AssetIt = SelectedAssetData.CreateConstIterator(); AssetIt; ++AssetIt )
320   Если (AssetIt->IsAssetLoaded())
322     Объявляет — const UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(AssetIt->GetAsset());
323     Если (MaterialInterface)
325       Вызывает SelectedMaterials.AddUnique(MaterialInterface)
331 Если (!SelectedMaterials.Num())
333   Объявляет — TArray<UPrimitiveComponent*> SelectedComponents;
334   Вызывает GEditor->GetSelectedComponents()->GetSelectedObjects(SelectedComponents)
336   Объявляет — TArray<AActor*> SelectedActors;
337   Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(SelectedActors)
338   Перебор — for (AActor* Actor : SelectedActors)
340     Перебор — for (UActorComponent* Component : Actor->GetComponents())
342       Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
344         Вызывает SelectedComponents.Add(PrimComp)
349   Перебор — for (const UPrimitiveComponent* SelectedComponent : SelectedComponents)
351     Если (SelectedComponent)
353       Объявляет — const int32 NumMaterials = SelectedComponent->GetNumMaterials();
354       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
356         Объявляет — const UMaterialInterface* MaterialInterface = SelectedComponent->GetMaterial(MaterialIndex);
357         Если (MaterialInterface)
359           Вызывает SelectedMaterials.AddUnique(MaterialInterface)
```

<a id="sym-1126379"></a>

## AppendTextureStreamingInfoToMenu

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 367 · function

```
void AppendTextureStreamingInfoToMenu(const UMaterialInterface * MaterialInterface,bool bSingleMaterial,TMap<int32,TArray<FString>> & DataPerTextureIndex)
```

AST · строки 367–396

```
369 Вызывает check(MaterialInterface)
370 Перебор — for (const FMaterialTextureInfo& TextureData : MaterialInterface->GetTextureStreamingData())
372   Если (TextureData.IsValid(true))
374     Если (bSingleMaterial)
376       Вызывает DataPerTextureIndex.FindOrAdd(TextureData.TextureIndex).AddUnique(FString::Printf(TEXT("%.2f X UV%d : %s"), TextureData.SamplingScale, TextureData.UVChannelIndex, *TextureData.TextureName.ToString()))
378     Иначе
380       Вызывает DataPerTextureIndex.FindOrAdd(TextureData.TextureIndex).AddUnique(FString::Printf(TEXT("%.2f X UV%d : %s.%s"), TextureData.SamplingScale, TextureData.UVChannelIndex, *MaterialInterface->GetName(), *TextureData.TextureName.ToString()))
385 Перебор — for (const FMaterialTextureInfo& MissingEntry : MaterialInterface->TextureStreamingDataMissingEntries)
387   Если (bSingleMaterial)
389     Вызывает DataPerTextureIndex.FindOrAdd(MissingEntry.TextureIndex).AddUnique(FString::Printf(TEXT("Missing : %s"), *MissingEntry.TextureName.ToString()))
391   Иначе
393     Вызывает DataPerTextureIndex.FindOrAdd(MissingEntry.TextureIndex).AddUnique(FString::Printf(TEXT("Missing : %s.%s"), *MaterialInterface->GetName(), *MissingEntry.TextureName.ToString()))
```

<a id="sym-1126380"></a>

## AppendMaterialInfoToMenu

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 406 · function

```
void AppendMaterialInfoToMenu(const UMaterialInterface * MaterialInterface,ERHIFeatureLevel::Type FeatureLevel,const FString & MenuName,TMap<int32,TArray<FString>> & DataPerTextureIndex,TMap<FName,FMenuDataPerTexture> & DataPerTextureName)
```

AST · строки 406–442

```
408 Вызывает check(MaterialInterface)
409 Объявляет — const FMaterialResource* Material = MaterialInterface->GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(FeatureLevel));
410 Если (Material)
412   Объявляет — const FUniformExpressionSet& UniformExpressions = Material->GetUniformExpressions();
413   Объявляет — EMaterialTextureParameterType TextureTypes[] = { EMaterialTextureParameterType::Standard2D, EMaterialTextureParameterType::Virtual };
414   Перебор — for (EMaterialTextureParameterType TextureType : TextureTypes)
416     Цикл — for (int32 i = 0; i < UniformExpressions.GetNumTextures(TextureType); ++i)
418       Объявляет — UTexture* Texture = nullptr;
419       Вызывает UniformExpressions.GetGameThreadTextureValue(TextureType, i, MaterialInterface, *Material, Texture, true)
421       Объявляет — const UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
422       Если (Texture2D)
424         Объявляет — const FMaterialTextureParameterInfo& Parameter = UniformExpressions.GetTextureParameter(TextureType, i);
426         Вызывает DataPerTextureIndex.FindOrAdd(Parameter.TextureIndex).AddUnique(FString::Printf(TEXT("%s.%s"), *MaterialInterface->GetName(), *Texture2D->GetName()))
428         Объявляет — FMenuDataPerTexture& MenuData = DataPerTextureName.FindOrAdd(*Texture2D->GetName());
429         Если (MenuData.DisplayName.IsEmpty())
431           Записывает в MenuData.DisplayName значение *Texture2D->GetName()
432           Если (TextureType == EMaterialTextureParameterType::Virtual)
434             Обновляет MenuData.DisplayName операцией += с TEXT(" [VT]")
437         Вызывает MenuData.ToolTips.AddUnique(FString::Printf(TEXT("%s %d : %s"), *MenuName, Parameter.TextureIndex, *MaterialInterface->GetName()))
```

<a id="sym-1126381"></a>

## BuildViewModeOptionsMenu

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 444 · function

```
TSharedRef<SWidget> BuildViewModeOptionsMenu(TSharedPtr<FUICommandList> CommandList,EViewModeIndex ViewModeIndex,ERHIFeatureLevel::Type FeatureLevel,TMap<int32,FName> & ParamNameMap)
```

AST · строки 444–456

```
446 Объявляет — FMenuBuilder MenuBuilder( true, CommandList );
447 Объявляет — const UE::UnrealEd::FViewModeOptionsArgs ViewModeArgs { .ViewModeIndex = ViewModeIndex, .FeatureLevel = FeatureLevel, .ParamNameMap = ParamNameMap, .ViewportClient = nullptr // Use UE::UnrealEd::BuildViewModeOptionsMenu instead };
454 Вызывает BuildViewModeOptionsMenu(MenuBuilder, ViewModeArgs)
455 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1126382"></a>

## UE::UnrealEd::BuildViewModeOptionsMenu

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 458 · function

```
void UE::UnrealEd::BuildViewModeOptionsMenu(FMenuBuilder & MenuBuilder,const FViewModeOptionsArgs & InArgs)
```

Границы Ctags · строки 458–567

```
460 Объявляет — const FEditorViewportCommands& Commands = FEditorViewportCommands::Get();
461 Объявляет — const FString MenuName = LOCTEXT("TexStreamAccMaterialTextureScaleSingleDisplayName", "Texture").ToString();
463 Вызывает InArgs.ParamNameMap.Reset()
465 Если (InArgs.ViewModeIndex == VMI_MeshUVDensityAccuracy)
467   Вызывает MenuBuilder.AddMenuEntry(Commands.TexStreamAccMeshUVDensityAll, NAME_None, LOCTEXT("TexStreamAccMeshUVDensityAllDisplayName", "All UV Channels"))
468   Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < TEXSTREAM_MAX_NUM_UVCHANNELS; ++TexCoordIndex)
470     Вызывает MenuBuilder.AddMenuEntry(Commands.TexStreamAccMeshUVDensitySingle[TexCoordIndex], NAME_None, FText::FromString(FString::Printf(TEXT("%s %d"), *MenuName, TexCoordIndex)))
473 Иначе
473   Если (InArgs.ViewModeIndex == VMI_MaterialTextureScaleAccuracy || InArgs.ViewModeIndex == VMI_RequiredTextureResolution)
475     Объявляет — TArray<const UMaterialInterface*> SelectedMaterials;
476     Вызывает GetSelectedMaterials(SelectedMaterials)
478     Объявляет — TMap<int32, TArray<FString> > DataPerTextureIndex;
479     Объявляет — TMap<FName, FMenuDataPerTexture> DataPerTextureName;
481     Если (InArgs.ViewModeIndex == VMI_MaterialTextureScaleAccuracy)
483       Вызывает MenuBuilder.AddMenuEntry(Commands.TexStreamAccMaterialTextureScaleAll, NAME_None, LOCTEXT("TexStreamAccMaterialTextureScaleAllDisplayName", "All Textures"))
485       Перебор — for (const UMaterialInterface* MaterialInterface : SelectedMaterials)
487         Вызывает AppendTextureStreamingInfoToMenu(MaterialInterface, SelectedMaterials.Num() == 1, DataPerTextureIndex)
490     Иначе
492       Перебор — for (const UMaterialInterface* MaterialInterface : SelectedMaterials)
494         Вызывает AppendMaterialInfoToMenu(MaterialInterface, InArgs.FeatureLevel, MenuName, DataPerTextureIndex, DataPerTextureName)
498     Если (InArgs.ViewportClient.IsValid())
500       Объявляет — TSharedRef<FEditorViewportClient> ViewportClient = InArgs.ViewportClient.ToSharedRef();
501       Объявляет — auto GetUIAction = [&ViewportClient](int32 InViewModeIndex) { return FUIAction( FExecuteAction::CreateSP( ViewportClient, &FEditorViewportClient::SetViewModeParam, InViewModeIndex ), FCanExecuteAction(), FIsActionChecked::CreateSP( ViewportClient, &FEditorViewportClient::IsViewModeParam, InViewModeIndex ) ); };
511       Если (DataPerTextureName.Num() > 0 && DataPerTextureName.Num() < TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL)
513         Объявляет — TMap<FString, FName> SortedFNames;
514         Цикл — for (auto Ite = DataPerTextureName.CreateConstIterator(); Ite; ++Ite)
516           Вызывает SortedFNames.Add(Ite.Key().ToString(), Ite.Key())
518         Вызывает SortedFNames.KeySort(TLess<FString>())
520         Объявляет — int32 CommandIndex = 0;
521         Цикл — for (auto Ite = SortedFNames.CreateConstIterator(); Ite; ++Ite)
523           Объявляет — const FMenuDataPerTexture& MaterialInfos = DataPerTextureName.FindOrAdd(Ite.Value());
524           Объявляет — FString ToolTipOverride = MaterialInfos.ToolTips[0];
525           Цикл — for (int32 MaterialIndex = 1; MaterialIndex < MaterialInfos.ToolTips.Num(); ++MaterialIndex)
527             Записывает в ToolTipOverride значение FString::Printf(TEXT("%s\n%s"), *ToolTipOverride, *MaterialInfos.ToolTips[MaterialIndex])
530           Вызывает MenuBuilder.AddMenuEntry(FText::FromString(MaterialInfos.DisplayName), FText::FromString(ToolTipOverride), FSlateIcon(), GetUIAction(CommandIndex), NAME_None, EUserInterfaceActionType::RadioButton)
532           Вызывает InArgs.ParamNameMap.Add(CommandIndex, Ite.Value())
533           Операция — ++CommandIndex
536       Иначе
536         Если (DataPerTextureIndex.Num() > 0)
538           Цикл — for (int32 TextureIndex = 0; TextureIndex < TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL; ++TextureIndex)
540             Объявляет — const TArray<FString>* TextureDataAtIndex = DataPerTextureIndex.Find(TextureIndex);
541             Если (TextureDataAtIndex && TextureDataAtIndex->Num() > 0)
543               Объявляет — FString NameOverride = FString::Printf(TEXT("%s %d (%s)"), *MenuName, TextureIndex, *(*TextureDataAtIndex)[0]);
544               Если (TextureDataAtIndex->Num() > 1)
546                 Вызывает NameOverride.Append(TEXT(" ..."))
548               Объявляет — FString ToolTipOverride = (*TextureDataAtIndex)[0];
549               Цикл — for (int32 Index = 1; Index < (*TextureDataAtIndex).Num(); ++Index)
551                 Записывает в ToolTipOverride значение FString::Printf(TEXT("%s\n%s"), *ToolTipOverride, *(*TextureDataAtIndex)[Index])
553               Вызывает MenuBuilder.AddMenuEntry(FText::FromString(NameOverride), FText::FromString(ToolTipOverride), FSlateIcon(), GetUIAction(TextureIndex), NAME_None, EUserInterfaceActionType::RadioButton)
557         Иначе
559           Цикл — for (int32 TextureIndex = 0; TextureIndex < TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL; ++TextureIndex)
561             Объявляет — const FText Label = FText::FromString(FString::Printf(TEXT("%s %d"), *MenuName, TextureIndex));
562             Вызывает MenuBuilder.AddMenuEntry(Label, Label, FSlateIcon(), GetUIAction(TextureIndex), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1126383"></a>

## UE::UnrealEd::BuildViewModeOptionsMenu::__anone873e9ae0202

Source/Editor/UnrealEd/Private/EditorViewportCommands.cpp, строка 502 · function

```
UE::UnrealEd::BuildViewModeOptionsMenu::__anone873e9ae0202(int32 InViewModeIndex)
```

Лямбда AST · строки 502–508

```
501 Захват лямбды — [&ViewportClient]
503 Возвращает FUIAction( FExecuteAction::CreateSP( ViewportClient, &FEditorViewportClient::SetViewModeParam, InViewModeIndex ), FCanExecuteAction(), FIsActionChecked::CreateSP( ViewportClient, &FEditorViewportClient::IsViewModeParam, InViewModeIndex ) )
```

<a id="sym-1126384"></a>

## FEditorViewportLayout2x2::MakeViewportLayout

Source/Editor/UnrealEd/Private/EditorViewportLayout2x2.cpp, строка 19 · function

```
TSharedRef<SWidget> FEditorViewportLayout2x2::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

AST · строки 19–111

```
21 Объявляет — FString FrontConfigKey, PerspectiveConfigKey, RightConfigKey, TopConfigKey;
23 Объявляет — FString RightTypeName = TEXT("Default"), PerspectiveTypeName = TEXT("Default"), FrontTypeName = TEXT("Default"), TopTypeName = TEXT("Default");
25 Объявляет — TArray<FVector2D> SplitterPercentages;
27 Объявляет — FString SpecificLayoutString = GetTypeSpecificLayoutString(LayoutString);
28 Если (!SpecificLayoutString.IsEmpty())
31   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
33   Записывает в FrontConfigKey значение SpecificLayoutString + TEXT(".Viewport0")
34   Записывает в PerspectiveConfigKey значение SpecificLayoutString + TEXT(".Viewport1")
35   Записывает в RightConfigKey значение SpecificLayoutString + TEXT(".Viewport2")
36   Записывает в TopConfigKey значение SpecificLayoutString + TEXT(".Viewport3")
38   Вызывает GConfig->GetString(*IniSection, *(FrontConfigKey + TEXT(".TypeWithinLayout")), FrontTypeName, GEditorPerProjectIni)
39   Вызывает GConfig->GetString(*IniSection, *(PerspectiveConfigKey + TEXT(".TypeWithinLayout")), PerspectiveTypeName, GEditorPerProjectIni)
40   Вызывает GConfig->GetString(*IniSection, *(RightConfigKey + TEXT(".TypeWithinLayout")), RightTypeName, GEditorPerProjectIni)
41   Вызывает GConfig->GetString(*IniSection, *(TopConfigKey + TEXT(".TypeWithinLayout")), TopTypeName, GEditorPerProjectIni)
43   Цикл — for (int32 i = 0; i < 4; ++i)
45     Объявляет — FString PercentageString;
46     Объявляет — FVector2D NewPercentage = ViewportLayout2x2Defs::DefaultSplitterPercentages;
47     Если (GConfig->GetString(*IniSection, *(SpecificLayoutString + FString::Printf(TEXT(".Percentages%i"), i)), PercentageString, GEditorPerProjectIni))
49       Вызывает NewPercentage.InitFromString(PercentageString)
51     Вызывает SplitterPercentages.Add(NewPercentage)
56 Объявляет — FAssetEditorViewportConstructionArgs Args;
57 Записывает в Args.ParentLayout значение InParentLayout
60 Записывает в Args.bRealtime значение false
61 Записывает в Args.ConfigKey значение *FrontConfigKey
62 Записывает в Args.ViewportType значение LVT_OrthoFront
63 Объявляет — TSharedRef< SWidget > FrontViewport = InParentLayout->FactoryViewport(*FrontTypeName, Args);
66 Записывает в Args.bRealtime значение !FPlatformMisc::IsRemoteSession()
67 Записывает в Args.ConfigKey значение *PerspectiveConfigKey
68 Записывает в Args.ViewportType значение LVT_Perspective
69 Объявляет — TSharedRef< SWidget > PerspectiveViewport = InParentLayout->FactoryViewport(*PerspectiveTypeName, Args);
70 Записывает в PerspectiveViewportConfigKey значение *PerspectiveConfigKey
73 Записывает в Args.bRealtime значение false
74 Записывает в Args.ConfigKey значение *RightConfigKey
75 Записывает в Args.ViewportType значение LVT_OrthoRight
76 Объявляет — TSharedRef< SWidget > RightViewport = InParentLayout->FactoryViewport(*RightTypeName, Args);
79 Записывает в Args.bRealtime значение false
80 Записывает в Args.ConfigKey значение *TopConfigKey
81 Записывает в Args.ViewportType значение LVT_OrthoTop
82 Объявляет — TSharedRef< SWidget > TopViewport = InParentLayout->FactoryViewport(*TopTypeName, Args);
85 Записывает в SplitterWidget значение SNew( SSplitter2x2 ) .TopLeft() [ TopViewport ] .BottomLeft() [ FrontViewport ] .TopRight() [ PerspectiveViewport ] .BottomRight() [ RightViewport ]
104 Если (SplitterPercentages.Num() > 0)
106   Вызывает SplitterWidget->SetSplitterPercentages(SplitterPercentages)
110 Возвращает SplitterWidget.ToSharedRef()
```

<a id="sym-1126385"></a>

## FEditorViewportLayout2x2::ReplaceWidget

Source/Editor/UnrealEd/Private/EditorViewportLayout2x2.cpp, строка 113 · function

```
void FEditorViewportLayout2x2::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

AST · строки 113–143

```
115 Объявляет — bool bWasFound = false;
117 Если (SplitterWidget->GetTopLeftContent() == OriginalWidget)
119   Вызывает SplitterWidget->SetTopLeftContent(ReplacementWidget)
120   Записывает в bWasFound значение true
123 Иначе
123   Если (SplitterWidget->GetBottomLeftContent() == OriginalWidget)
125     Вызывает SplitterWidget->SetBottomLeftContent(ReplacementWidget)
126     Записывает в bWasFound значение true
129   Иначе
129     Если (SplitterWidget->GetTopRightContent() == OriginalWidget)
131       Вызывает SplitterWidget->SetTopRightContent(ReplacementWidget)
132       Записывает в bWasFound значение true
135     Иначе
135       Если (SplitterWidget->GetBottomRightContent() == OriginalWidget)
137         Вызывает SplitterWidget->SetBottomRightContent(ReplacementWidget)
138         Записывает в bWasFound значение true
142 Вызывает check(bWasFound)
```

<a id="sym-1126386"></a>

## FEditorViewportLayout2x2::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayout2x2.cpp, строка 145 · function

```
const FName & FEditorViewportLayout2x2::GetLayoutTypeName() const
```

Границы Ctags · строки 145–148

```
147 Возвращает EditorViewportConfigurationNames::FourPanes2x2
```

<a id="sym-1126387"></a>

## FEditorViewportLayout2x2::SaveLayoutString

Source/Editor/UnrealEd/Private/EditorViewportLayout2x2.cpp, строка 150 · function

```
void FEditorViewportLayout2x2::SaveLayoutString(const FString & SpecificLayoutString) const
```

AST · строки 150–160

```
152 Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
154 Объявляет — TArray<FVector2D> Percentages;
155 Вызывает SplitterWidget->GetSplitterPercentages(Percentages)
156 Цикл — for (int32 i = 0; i < Percentages.Num(); ++i)
158   Вызывает GConfig->SetString(*IniSection, *(SpecificLayoutString + FString::Printf(TEXT(".Percentages%i"), i)), *Percentages[i].ToString(), GEditorPerProjectIni)
```

<a id="sym-1126388"></a>

## FEditorViewportLayoutEntity::FEditorViewportLayoutEntity

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 12 · function

```
FEditorViewportLayoutEntity::FEditorViewportLayoutEntity(TSharedPtr<SAssetEditorViewport> & InViewport)
```

AST · строки 12–16

```
13 Инициализирует — : AssetEditorViewport(InViewport)
15 Вызывает check(AssetEditorViewport.IsValid())
```

<a id="sym-1126389"></a>

## FEditorViewportLayoutEntity::AsWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 19 · function

```
TSharedRef<SWidget> FEditorViewportLayoutEntity::AsWidget() const
```

Возвращает результат AssetEditorViewport.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает AssetEditorViewport.ToSharedRef()
```

<a id="sym-1126390"></a>

## FEditorViewportLayoutEntity::AsAssetEditorViewport

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 24 · function

```
TSharedPtr<SAssetEditorViewport> FEditorViewportLayoutEntity::AsAssetEditorViewport() const
```

AST · строки 24–27

```
26 Возвращает AssetEditorViewport
```

<a id="sym-1126391"></a>

## FEditorViewportLayoutEntity::GetType

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 29 · function

```
FName FEditorViewportLayoutEntity::GetType() const
```

AST · строки 29–33

```
31 Объявляет — static FName DefaultName("Default");
32 Возвращает DefaultName
```

<a id="sym-1126392"></a>

## FEditorViewportLayoutEntity::GetViewportClient

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 35 · function

```
TSharedPtr<FEditorViewportClient> FEditorViewportLayoutEntity::GetViewportClient() const
```

Возвращает результат AssetEditorViewport->GetViewportClient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает AssetEditorViewport->GetViewportClient()
```

<a id="sym-1126393"></a>

## FEditorViewportLayoutEntity::SetKeyboardFocus

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 40 · function

```
void FEditorViewportLayoutEntity::SetKeyboardFocus()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1126394"></a>

## FEditorViewportLayoutEntity::OnLayoutDestroyed

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 44 · function

```
void FEditorViewportLayoutEntity::OnLayoutDestroyed()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1126395"></a>

## FEditorViewportLayoutEntity::SaveConfig

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 48 · function

```
void FEditorViewportLayoutEntity::SaveConfig(const FString & ConfigSection)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1126396"></a>

## FEditorViewportLayoutEntity::TakeHighResScreenShot

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.cpp, строка 52 · function

```
void FEditorViewportLayoutEntity::TakeHighResScreenShot() const
```

AST · строки 52–55

```
54 Вызывает GetViewportClient()->TakeHighResScreenShot()
```

<a id="sym-1126397"></a>

## FEditorViewportLayoutEntity::FEditorViewportLayoutEntity

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 16 · prototype

```
FEditorViewportLayoutEntity::FEditorViewportLayoutEntity(TSharedPtr<SAssetEditorViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126388)

<a id="sym-1126398"></a>

## FEditorViewportLayoutEntity::AsWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 17 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutEntity::AsWidget() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126389)

<a id="sym-1126399"></a>

## FEditorViewportLayoutEntity::AsAssetEditorViewport

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 18 · prototype

```
TSharedPtr<SAssetEditorViewport> FEditorViewportLayoutEntity::AsAssetEditorViewport() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126390)

<a id="sym-1126400"></a>

## FEditorViewportLayoutEntity::SetKeyboardFocus

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 20 · prototype

```
void FEditorViewportLayoutEntity::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126393)

<a id="sym-1126401"></a>

## FEditorViewportLayoutEntity::OnLayoutDestroyed

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 21 · prototype

```
void FEditorViewportLayoutEntity::OnLayoutDestroyed()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126394)

<a id="sym-1126402"></a>

## FEditorViewportLayoutEntity::SaveConfig

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 22 · prototype

```
void FEditorViewportLayoutEntity::SaveConfig(const FString & ConfigSection)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126395)

<a id="sym-1126403"></a>

## FEditorViewportLayoutEntity::GetViewportClient

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 23 · prototype

```
TSharedPtr<FEditorViewportClient> FEditorViewportLayoutEntity::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126392)

<a id="sym-1126404"></a>

## FEditorViewportLayoutEntity::GetType

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 24 · prototype

```
FName FEditorViewportLayoutEntity::GetType() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126391)

<a id="sym-1126405"></a>

## FEditorViewportLayoutEntity::TakeHighResScreenShot

Source/Editor/UnrealEd/Private/EditorViewportLayoutEntity.h, строка 25 · prototype

```
void FEditorViewportLayoutEntity::TakeHighResScreenShot() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126396)

<a id="sym-1126406"></a>

## FEditorViewportLayoutFourPanes::MakeViewportLayout

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 21 · function

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanes::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

AST · строки 21–93

```
23 Объявляет — FString ViewportKey0, ViewportKey1, ViewportKey2, ViewportKey3;
24 Объявляет — FString ViewportType0 = TEXT("Default"), ViewportType1 = TEXT("Default"), ViewportType2 = TEXT("Default"), ViewportType3 = TEXT("Default");
26 Объявляет — float PrimarySplitterPercentage = ViewportLayoutFourPanesDefs::DefaultPrimarySplitterPercentage;
27 Объявляет — float SecondarySplitterPercentage0 = ViewportLayoutFourPanesDefs::DefaultSecondarySplitterPercentage;
28 Объявляет — float SecondarySplitterPercentage1 = ViewportLayoutFourPanesDefs::DefaultSecondarySplitterPercentage;
30 Объявляет — FString SpecificLayoutString = GetTypeSpecificLayoutString(LayoutString);
31 Если (!SpecificLayoutString.IsEmpty())
34   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
36   Записывает в ViewportKey0 значение SpecificLayoutString + TEXT(".Viewport0")
37   Записывает в ViewportKey1 значение SpecificLayoutString + TEXT(".Viewport1")
38   Записывает в ViewportKey2 значение SpecificLayoutString + TEXT(".Viewport2")
39   Записывает в ViewportKey3 значение SpecificLayoutString + TEXT(".Viewport3")
41   Вызывает GConfig->GetString(*IniSection, *(ViewportKey0 + TEXT(".TypeWithinLayout")), ViewportType0, GEditorPerProjectIni)
42   Вызывает GConfig->GetString(*IniSection, *(ViewportKey1 + TEXT(".TypeWithinLayout")), ViewportType1, GEditorPerProjectIni)
43   Вызывает GConfig->GetString(*IniSection, *(ViewportKey2 + TEXT(".TypeWithinLayout")), ViewportType2, GEditorPerProjectIni)
44   Вызывает GConfig->GetString(*IniSection, *(ViewportKey3 + TEXT(".TypeWithinLayout")), ViewportType3, GEditorPerProjectIni)
46   Объявляет — FString PercentageString;
47   Если (GConfig->GetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage0")), PercentageString, GEditorPerProjectIni))
49     Вызывает TTypeFromString<float>::FromString(PrimarySplitterPercentage, *PercentageString)
51   Если (GConfig->GetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage1")), PercentageString, GEditorPerProjectIni))
53     Вызывает TTypeFromString<float>::FromString(SecondarySplitterPercentage0, *PercentageString)
55   Если (GConfig->GetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage2")), PercentageString, GEditorPerProjectIni))
57     Вызывает TTypeFromString<float>::FromString(SecondarySplitterPercentage1, *PercentageString)
62 Объявляет — FAssetEditorViewportConstructionArgs Args;
63 Записывает в Args.ParentLayout значение InParentLayout
64 Записывает в Args.IsEnabled значение FSlateApplication::Get().GetNormalExecutionAttribute()
66 Записывает в Args.bRealtime значение !FPlatformMisc::IsRemoteSession()
67 Записывает в Args.ConfigKey значение *ViewportKey0
68 Записывает в Args.ViewportType значение LVT_Perspective
69 Объявляет — TSharedRef<SWidget> Viewport0 = InParentLayout->FactoryViewport(*ViewportType0, Args);
71 Записывает в Args.bRealtime значение false
72 Записывает в Args.ConfigKey значение *ViewportKey1
73 Записывает в Args.ViewportType значение LVT_OrthoXY
74 Объявляет — TSharedRef<SWidget> Viewport1 = InParentLayout->FactoryViewport(*ViewportType1, Args);
77 Записывает в Args.bRealtime значение false
78 Записывает в Args.ConfigKey значение *ViewportKey2
79 Записывает в Args.ViewportType значение LVT_OrthoXZ
80 Объявляет — TSharedRef<SWidget> Viewport2 = InParentLayout->FactoryViewport(*ViewportType2, Args);
83 Записывает в Args.bRealtime значение false
84 Записывает в Args.ConfigKey значение *ViewportKey3
85 Записывает в Args.ViewportType значение LVT_OrthoYZ
86 Объявляет — TSharedRef<SWidget> Viewport3 = InParentLayout->FactoryViewport(*ViewportType2, Args);
88 Объявляет — TSharedRef<SWidget> LayoutWidget = MakeFourPanelWidget( Viewport0, Viewport1, Viewport2, Viewport3, PrimarySplitterPercentage, SecondarySplitterPercentage0, SecondarySplitterPercentage1);
92 Возвращает LayoutWidget
```

<a id="sym-1126407"></a>

## FEditorViewportLayoutFourPanes::SaveLayoutString

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 95 · function

```
void FEditorViewportLayoutFourPanes::SaveLayoutString(const FString & SpecificLayoutString) const
```

AST · строки 95–108

```
97 Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
99 Вызывает check(PrimarySplitterWidget->GetChildren()->Num() == 2)
100 Объявляет — float PrimaryPercentage = PrimarySplitterWidget->SlotAt(0).GetSizeValue();
101 Вызывает check(SecondarySplitterWidget->GetChildren()->Num() == 3)
102 Объявляет — float SecondaryPercentage0 = SecondarySplitterWidget->SlotAt(0).GetSizeValue();
103 Объявляет — float SecondaryPercentage1 = SecondarySplitterWidget->SlotAt(1).GetSizeValue();
105 Вызывает GConfig->SetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage0")), *TTypeToString<float>::ToString(PrimaryPercentage), GEditorPerProjectIni)
106 Вызывает GConfig->SetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage1")), *TTypeToString<float>::ToString(SecondaryPercentage0), GEditorPerProjectIni)
107 Вызывает GConfig->SetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage2")), *TTypeToString<float>::ToString(SecondaryPercentage1), GEditorPerProjectIni)
```

<a id="sym-1126408"></a>

## FEditorViewportLayoutFourPanes::ReplaceWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 110 · function

```
void FEditorViewportLayoutFourPanes::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

AST · строки 110–142

```
112 Объявляет — bool bWasFound = false;
114 Цикл — for (int32 SlotIdx = 0; SlotIdx < PrimarySplitterWidget->GetChildren()->Num(); SlotIdx++)
116   Если (PrimarySplitterWidget->GetChildren()->GetChildAt(SlotIdx) == OriginalWidget)
118     Операция — PrimarySplitterWidget->SlotAt(SlotIdx) [ ReplacementWidget ]
122     Записывает в bWasFound значение true
123     Выходит из ближайшего цикла или switch — break;
127 Цикл — for (int32 SlotIdx = 0; SlotIdx < SecondarySplitterWidget->GetChildren()->Num(); SlotIdx++)
129   Если (SecondarySplitterWidget->GetChildren()->GetChildAt(SlotIdx) == OriginalWidget)
131     Операция — SecondarySplitterWidget->SlotAt(SlotIdx) [ ReplacementWidget ]
135     Записывает в bWasFound значение true
136     Выходит из ближайшего цикла или switch — break;
141 Вызывает check(bWasFound)
```

<a id="sym-1126409"></a>

## FEditorViewportLayoutFourPanesLeft::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 145 · function

```
const FName & FEditorViewportLayoutFourPanesLeft::GetLayoutTypeName() const
```

Границы Ctags · строки 145–148

```
147 Возвращает EditorViewportConfigurationNames::FourPanesLeft
```

<a id="sym-1126410"></a>

## FEditorViewportLayoutFourPanesLeft::MakeFourPanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 150 · function

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesLeft::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

AST · строки 150–185

```
154 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ Viewport0 ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(SecondarySplitterPercentage0) [ Viewport1 ] +SSplitter::Slot() .Value(SecondarySplitterPercentage1) [ Viewport2 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage0 - SecondarySplitterPercentage1) [ Viewport3 ] ];
184 Возвращает Widget
```

<a id="sym-1126411"></a>

## FEditorViewportLayoutFourPanesRight::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 189 · function

```
const FName & FEditorViewportLayoutFourPanesRight::GetLayoutTypeName() const
```

Границы Ctags · строки 189–192

```
191 Возвращает EditorViewportConfigurationNames::FourPanesRight
```

<a id="sym-1126412"></a>

## FEditorViewportLayoutFourPanesRight::MakeFourPanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 194 · function

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesRight::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

AST · строки 194–229

```
198 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(SecondarySplitterPercentage0) [ Viewport1 ] +SSplitter::Slot() .Value(SecondarySplitterPercentage1) [ Viewport2 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage0 - SecondarySplitterPercentage1) [ Viewport3 ] ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ Viewport0 ];
228 Возвращает Widget
```

<a id="sym-1126413"></a>

## FEditorViewportLayoutFourPanesTop::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 233 · function

```
const FName & FEditorViewportLayoutFourPanesTop::GetLayoutTypeName() const
```

Границы Ctags · строки 233–236

```
235 Возвращает EditorViewportConfigurationNames::FourPanesTop
```

<a id="sym-1126414"></a>

## FEditorViewportLayoutFourPanesTop::MakeFourPanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 238 · function

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesTop::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

AST · строки 238–273

```
242 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ Viewport0 ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(SecondarySplitterPercentage0) [ Viewport1 ] +SSplitter::Slot() .Value(SecondarySplitterPercentage1) [ Viewport2 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage0 - SecondarySplitterPercentage1) [ Viewport3 ] ];
272 Возвращает Widget
```

<a id="sym-1126415"></a>

## FEditorViewportLayoutFourPanesBottom::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 277 · function

```
const FName & FEditorViewportLayoutFourPanesBottom::GetLayoutTypeName() const
```

Границы Ctags · строки 277–280

```
279 Возвращает EditorViewportConfigurationNames::FourPanesBottom
```

<a id="sym-1126416"></a>

## FEditorViewportLayoutFourPanesBottom::MakeFourPanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutFourPanes.cpp, строка 282 · function

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesBottom::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

AST · строки 282–317

```
286 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(SecondarySplitterPercentage0) [ Viewport1 ] +SSplitter::Slot() .Value(SecondarySplitterPercentage1) [ Viewport2 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage0 - SecondarySplitterPercentage1) [ Viewport3 ] ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ Viewport0 ];
316 Возвращает Widget
```

<a id="sym-1126417"></a>

## FEditorViewportLayoutOnePane::MakeViewportLayout

Source/Editor/UnrealEd/Private/EditorViewportLayoutOnePane.cpp, строка 13 · function

```
TSharedRef<SWidget> FEditorViewportLayoutOnePane::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

AST · строки 13–49

```
15 Объявляет — FEngineShowFlags OrthoShowFlags(ESFIM_Editor);
16 Вызывает ApplyViewMode(VMI_Unlit, false, OrthoShowFlags)
18 Объявляет — FEngineShowFlags PerspectiveShowFlags(ESFIM_Editor);
19 Вызывает ApplyViewMode(VMI_Lit, true, PerspectiveShowFlags)
21 Объявляет — FString ViewportKey, ViewportType;
23 Объявляет — FString SpecificLayoutString = GetTypeSpecificLayoutString(LayoutString);
24 Если (!SpecificLayoutString.IsEmpty())
26   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
28   Записывает в ViewportKey значение SpecificLayoutString + TEXT(".Viewport0")
29   Вызывает GConfig->GetString(*IniSection, *(ViewportKey + TEXT(".TypeWithinLayout")), ViewportType, GEditorPerProjectIni)
33 Объявляет — FAssetEditorViewportConstructionArgs Args;
34 Записывает в Args.ParentLayout значение InParentLayout
35 Записывает в Args.bRealtime значение !FPlatformMisc::IsRemoteSession()
36 Записывает в Args.ViewportType значение LVT_Perspective
37 Записывает в Args.ConfigKey значение *ViewportKey
38 Объявляет — TSharedRef<SWidget> Viewport = InParentLayout->FactoryViewport(*ViewportType, Args);
39 Записывает в PerspectiveViewportConfigKey значение *ViewportKey
41 Записывает в ViewportBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() [ Viewport ]
48 Возвращает ViewportBox.ToSharedRef()
```

<a id="sym-1126418"></a>

## FEditorViewportLayoutOnePane::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutOnePane.cpp, строка 51 · function

```
const FName & FEditorViewportLayoutOnePane::GetLayoutTypeName() const
```

Границы Ctags · строки 51–54

```
53 Возвращает EditorViewportConfigurationNames::OnePane
```

<a id="sym-1126419"></a>

## FEditorViewportLayoutOnePane::SaveLayoutString

Source/Editor/UnrealEd/Private/EditorViewportLayoutOnePane.cpp, строка 56 · function

```
void FEditorViewportLayoutOnePane::SaveLayoutString(const FString & SpecificLayoutString) const
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1126420"></a>

## FEditorViewportLayoutOnePane::ReplaceWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutOnePane.cpp, строка 60 · function

```
void FEditorViewportLayoutOnePane::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

AST с фрагментами · строки 60–71

```
62 Вызывает check(ViewportBox->GetChildren()->Num() == 1)
63 Объявляет — TSharedRef<SWidget> ViewportWidget = ViewportBox->GetChildren()->GetChildAt(0);
65 Вызывает check(ViewportWidget == OriginalWidget)
66 Вызывает ViewportBox->RemoveSlot(OriginalWidget)
67 Операция — ViewportBox->AddSlot() [ ReplacementWidget ]
```

<a id="sym-1126421"></a>

## FEditorViewportLayoutThreePanes::MakeViewportLayout

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 20 · function

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanes::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

AST · строки 20–85

```
22 Объявляет — FEngineShowFlags OrthoShowFlags(ESFIM_Editor);
23 Вызывает ApplyViewMode(VMI_Unlit, false, OrthoShowFlags)
25 Объявляет — FEngineShowFlags PerspectiveShowFlags(ESFIM_Editor);
26 Вызывает ApplyViewMode(VMI_Lit, true, PerspectiveShowFlags)
28 Объявляет — FString ViewportKey0, ViewportKey1, ViewportKey2;
29 Объявляет — FString ViewportType0, ViewportType1, ViewportType2;
30 Объявляет — float PrimarySplitterPercentage = ViewportLayoutThreePanesDefs::DefaultSplitterPercentage;
31 Объявляет — float SecondarySplitterPercentage = ViewportLayoutThreePanesDefs::DefaultSplitterPercentage;
33 Объявляет — FString SpecificLayoutString = GetTypeSpecificLayoutString(LayoutString);
34 Если (!SpecificLayoutString.IsEmpty())
37   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
39   Записывает в ViewportKey0 значение SpecificLayoutString + TEXT(".Viewport0")
40   Записывает в ViewportKey1 значение SpecificLayoutString + TEXT(".Viewport1")
41   Записывает в ViewportKey2 значение SpecificLayoutString + TEXT(".Viewport2")
43   Вызывает GConfig->GetString(*IniSection, *(ViewportKey0 + TEXT(".TypeWithinLayout")), ViewportType0, GEditorPerProjectIni)
44   Вызывает GConfig->GetString(*IniSection, *(ViewportKey1 + TEXT(".TypeWithinLayout")), ViewportType1, GEditorPerProjectIni)
45   Вызывает GConfig->GetString(*IniSection, *(ViewportKey2 + TEXT(".TypeWithinLayout")), ViewportType2, GEditorPerProjectIni)
47   Объявляет — FString PercentageString;
48   Если (GConfig->GetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage0")), PercentageString, GEditorPerProjectIni))
50     Вызывает TTypeFromString<float>::FromString(PrimarySplitterPercentage, *PercentageString)
52   Если (GConfig->GetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage1")), PercentageString, GEditorPerProjectIni))
54     Вызывает TTypeFromString<float>::FromString(SecondarySplitterPercentage, *PercentageString)
59 Объявляет — FAssetEditorViewportConstructionArgs Args;
60 Записывает в Args.ParentLayout значение InParentLayout
61 Записывает в Args.IsEnabled значение FSlateApplication::Get().GetNormalExecutionAttribute()
63 Записывает в Args.bRealtime значение !FPlatformMisc::IsRemoteSession()
64 Записывает в Args.ConfigKey значение *ViewportKey0
65 Записывает в Args.ViewportType значение LVT_Perspective
66 Объявляет — TSharedRef<SWidget> Viewport0 = InParentLayout->FactoryViewport(*ViewportType0, Args);
67 Записывает в PerspectiveViewportConfigKey значение *ViewportKey0
69 Записывает в Args.bRealtime значение false
70 Записывает в Args.ConfigKey значение *ViewportKey1
71 Записывает в Args.ViewportType значение LVT_OrthoXY
72 Объявляет — TSharedRef<SWidget> Viewport1 = InParentLayout->FactoryViewport(*ViewportType1, Args);
75 Записывает в Args.bRealtime значение false
76 Записывает в Args.ConfigKey значение *ViewportKey2
77 Записывает в Args.ViewportType значение LVT_OrthoXZ
78 Объявляет — TSharedRef<SWidget> Viewport2 = InParentLayout->FactoryViewport(*ViewportType2, Args);
80 Объявляет — TSharedRef<SWidget> LayoutWidget = MakeThreePanelWidget( Viewport0, Viewport1, Viewport2, PrimarySplitterPercentage, SecondarySplitterPercentage);
84 Возвращает LayoutWidget
```

<a id="sym-1126422"></a>

## FEditorViewportLayoutThreePanes::SaveLayoutString

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 87 · function

```
void FEditorViewportLayoutThreePanes::SaveLayoutString(const FString & SpecificLayoutString) const
```

AST · строки 87–98

```
89 Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
91 Вызывает check(PrimarySplitterWidget->GetChildren()->Num() == 2)
92 Объявляет — float PrimaryPercentage = PrimarySplitterWidget->SlotAt(0).GetSizeValue();
93 Вызывает check(SecondarySplitterWidget->GetChildren()->Num() == 2)
94 Объявляет — float SecondaryPercentage = SecondarySplitterWidget->SlotAt(0).GetSizeValue();
96 Вызывает GConfig->SetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage0")), *TTypeToString<float>::ToString(PrimaryPercentage), GEditorPerProjectIni)
97 Вызывает GConfig->SetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage1")), *TTypeToString<float>::ToString(SecondaryPercentage), GEditorPerProjectIni)
```

<a id="sym-1126423"></a>

## FEditorViewportLayoutThreePanes::ReplaceWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 100 · function

```
void FEditorViewportLayoutThreePanes::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

AST · строки 100–132

```
102 Объявляет — bool bWasFound = false;
104 Цикл — for (int32 SlotIdx = 0; SlotIdx < PrimarySplitterWidget->GetChildren()->Num(); SlotIdx++)
106   Если (PrimarySplitterWidget->GetChildren()->GetChildAt(SlotIdx) == OriginalWidget)
108     Операция — PrimarySplitterWidget->SlotAt(SlotIdx) [ ReplacementWidget ]
112     Записывает в bWasFound значение true
113     Выходит из ближайшего цикла или switch — break;
117 Цикл — for (int32 SlotIdx = 0; SlotIdx < SecondarySplitterWidget->GetChildren()->Num(); SlotIdx++)
119   Если (SecondarySplitterWidget->GetChildren()->GetChildAt(SlotIdx) == OriginalWidget)
121     Операция — SecondarySplitterWidget->SlotAt(SlotIdx) [ ReplacementWidget ]
125     Записывает в bWasFound значение true
126     Выходит из ближайшего цикла или switch — break;
131 Вызывает check(bWasFound)
```

<a id="sym-1126424"></a>

## FEditorViewportLayoutThreePanesLeft::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 135 · function

```
const FName & FEditorViewportLayoutThreePanesLeft::GetLayoutTypeName() const
```

Границы Ctags · строки 135–138

```
137 Возвращает EditorViewportConfigurationNames::ThreePanesLeft
```

<a id="sym-1126425"></a>

## FEditorViewportLayoutThreePanesLeft::MakeThreePanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 140 · function

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesLeft::MakeThreePanelWidget(const TSharedRef<SWidget> & Viewport0,const TSharedRef<SWidget> & Viewport1,const TSharedRef<SWidget> & Viewport2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

AST · строки 140–170

```
144 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ Viewport0 ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(SecondarySplitterPercentage) [ Viewport1 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage) [ Viewport2 ] ];
169 Возвращает Widget
```

<a id="sym-1126426"></a>

## FEditorViewportLayoutThreePanesRight::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 174 · function

```
const FName & FEditorViewportLayoutThreePanesRight::GetLayoutTypeName() const
```

Границы Ctags · строки 174–177

```
176 Возвращает EditorViewportConfigurationNames::ThreePanesRight
```

<a id="sym-1126427"></a>

## FEditorViewportLayoutThreePanesRight::MakeThreePanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 179 · function

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesRight::MakeThreePanelWidget(const TSharedRef<SWidget> & Viewport0,const TSharedRef<SWidget> & Viewport1,const TSharedRef<SWidget> & Viewport2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

AST · строки 179–209

```
183 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(SecondarySplitterPercentage) [ Viewport1 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage) [ Viewport2 ] ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ Viewport0 ];
208 Возвращает Widget
```

<a id="sym-1126428"></a>

## FEditorViewportLayoutThreePanesTop::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 213 · function

```
const FName & FEditorViewportLayoutThreePanesTop::GetLayoutTypeName() const
```

Границы Ctags · строки 213–216

```
215 Возвращает EditorViewportConfigurationNames::ThreePanesTop
```

<a id="sym-1126429"></a>

## FEditorViewportLayoutThreePanesTop::MakeThreePanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 218 · function

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesTop::MakeThreePanelWidget(const TSharedRef<SWidget> & Viewport0,const TSharedRef<SWidget> & Viewport1,const TSharedRef<SWidget> & Viewport2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

AST · строки 218–248

```
222 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ Viewport0 ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(SecondarySplitterPercentage) [ Viewport1 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage) [ Viewport2 ] ];
247 Возвращает Widget
```

<a id="sym-1126430"></a>

## FEditorViewportLayoutThreePanesBottom::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 252 · function

```
const FName & FEditorViewportLayoutThreePanesBottom::GetLayoutTypeName() const
```

Границы Ctags · строки 252–255

```
254 Возвращает EditorViewportConfigurationNames::ThreePanesBottom
```

<a id="sym-1126431"></a>

## FEditorViewportLayoutThreePanesBottom::MakeThreePanelWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutThreePanes.cpp, строка 257 · function

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesBottom::MakeThreePanelWidget(const TSharedRef<SWidget> & Viewport0,const TSharedRef<SWidget> & Viewport1,const TSharedRef<SWidget> & Viewport2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

AST · строки 257–287

```
261 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( PrimarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(PrimarySplitterPercentage) [ SAssignNew( SecondarySplitterWidget, SSplitter ) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(SecondarySplitterPercentage) [ Viewport1 ] +SSplitter::Slot() .Value(1.0f - SecondarySplitterPercentage) [ Viewport2 ] ] +SSplitter::Slot() .Value(1.0f - PrimarySplitterPercentage) [ Viewport0 ];
286 Возвращает Widget
```

<a id="sym-1126432"></a>

## TEditorViewportLayoutTwoPanes::MakeViewportLayout

Source/Editor/UnrealEd/Private/EditorViewportLayoutTwoPanes.cpp, строка 19 · function

```
TSharedRef<SWidget> TEditorViewportLayoutTwoPanes::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & SpecificLayoutString)
```

AST · строки 19–74

```
21 Объявляет — FString ViewportKey0, ViewportKey1;
22 Объявляет — FString ViewportType0, ViewportType1;
23 Объявляет — float SplitterPercentage = ViewportLayoutTwoPanesDefs::DefaultSplitterPercentage;
25 Если (!SpecificLayoutString.IsEmpty())
28   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
30   Записывает в ViewportKey0 значение SpecificLayoutString + TEXT(".Viewport0")
31   Записывает в ViewportKey1 значение SpecificLayoutString + TEXT(".Viewport1")
33   Вызывает GConfig->GetString(*IniSection, *(ViewportKey0 + TEXT(".TypeWithinLayout")), ViewportType0, GEditorPerProjectIni)
34   Вызывает GConfig->GetString(*IniSection, *(ViewportKey1 + TEXT(".TypeWithinLayout")), ViewportType1, GEditorPerProjectIni)
36   Объявляет — FString PercentageString;
37   Если (GConfig->GetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage")), PercentageString, GEditorPerProjectIni))
39     Вызывает TTypeFromString<float>::FromString(SplitterPercentage, *PercentageString)
44 Объявляет — FAssetEditorViewportConstructionArgs Args;
45 Записывает в Args.ParentLayout значение InParentLayout
46 Записывает в Args.IsEnabled значение FSlateApplication::Get().GetNormalExecutionAttribute()
48 Записывает в Args.bRealtime значение false
49 Записывает в Args.ConfigKey значение *ViewportKey0
50 Записывает в Args.ViewportType значение LVT_OrthoXY
51 Объявляет — TSharedRef<SWidget> Viewport0 = InParentLayout->FactoryViewport(*ViewportType0, Args);
52 Записывает в PerspectiveViewportConfigKey значение *ViewportKey0
54 Записывает в Args.bRealtime значение !FPlatformMisc::IsRemoteSession()
55 Записывает в Args.ConfigKey значение *ViewportKey1
56 Записывает в Args.ViewportType значение LVT_Perspective
57 Объявляет — TSharedRef<SWidget> Viewport1 = InParentLayout->FactoryViewport(*ViewportType1, Args);
59 Записывает в SplitterWidget значение SNew(SSplitter) .Orientation(TOrientation) + SSplitter::Slot() .Value(SplitterPercentage) [ Viewport0 ] + SSplitter::Slot() .Value(1.0f - SplitterPercentage) [ Viewport1 ]
73 Возвращает SplitterWidget.ToSharedRef()
```

<a id="sym-1126433"></a>

## TEditorViewportLayoutTwoPanes::ReplaceWidget

Source/Editor/UnrealEd/Private/EditorViewportLayoutTwoPanes.cpp, строка 77 · function

```
void TEditorViewportLayoutTwoPanes::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

AST · строки 77–96

```
79 Объявляет — bool bWasFound = false;
81 Цикл — for (int32 SlotIdx = 0; SlotIdx < SplitterWidget->GetChildren()->Num(); SlotIdx++)
83   Если (SplitterWidget->GetChildren()->GetChildAt(SlotIdx) == OriginalWidget)
85     Операция — SplitterWidget->SlotAt(SlotIdx) [ ReplacementWidget ]
89     Записывает в bWasFound значение true
90     Выходит из ближайшего цикла или switch — break;
95 Вызывает check(bWasFound)
```

<a id="sym-1126434"></a>

## TEditorViewportLayoutTwoPanes::SaveLayoutString

Source/Editor/UnrealEd/Private/EditorViewportLayoutTwoPanes.cpp, строка 99 · function

```
void TEditorViewportLayoutTwoPanes::SaveLayoutString(const FString & SpecificLayoutString) const
```

AST · строки 99–107

```
101 Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
103 Вызывает check(SplitterWidget->GetChildren()->Num() == 2)
104 Объявляет — float Percentage = SplitterWidget->SlotAt(0).GetSizeValue();
106 Вызывает GConfig->SetString(*IniSection, *(SpecificLayoutString + TEXT(".Percentage")), *TTypeToString<float>::ToString(Percentage), GEditorPerProjectIni)
```

<a id="sym-1126435"></a>

## FEditorViewportLayoutTwoPanesVert::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutTwoPanes.cpp, строка 109 · function

```
const FName & FEditorViewportLayoutTwoPanesVert::GetLayoutTypeName() const
```

Границы Ctags · строки 109–112

```
111 Возвращает EditorViewportConfigurationNames::TwoPanesVert
```

<a id="sym-1126436"></a>

## FEditorViewportLayoutTwoPanesHoriz::GetLayoutTypeName

Source/Editor/UnrealEd/Private/EditorViewportLayoutTwoPanes.cpp, строка 114 · function

```
const FName & FEditorViewportLayoutTwoPanesHoriz::GetLayoutTypeName() const
```

Границы Ctags · строки 114–117

```
116 Возвращает EditorViewportConfigurationNames::TwoPanesHoriz
```

<a id="sym-1126437"></a>

## FEditorViewportSelectability::RegisterObjectSelectablePredicate

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 30 · function

```
FDelegateHandle FEditorViewportSelectability::RegisterObjectSelectablePredicate(const FOnIsObjectSelectableInViewport & InPredicate)
```

AST · строки 30–42

```
32 Если (!InPredicate.IsBound())
34   Возвращает FDelegateHandle()
37 Объявляет — const FDelegateHandle NewHandle(FDelegateHandle::GenerateNewHandle);
39 Вызывает GetAdditionalObjectSelectablePredicates().Add(NewHandle, InPredicate)
41 Возвращает NewHandle
```

<a id="sym-1126438"></a>

## FEditorViewportSelectability::UnregisterObjectSelectablePredicate

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 44 · function

```
void FEditorViewportSelectability::UnregisterObjectSelectablePredicate(const FDelegateHandle InHandle)
```

AST · строки 44–52

```
46 Если (!InHandle.IsValid())
48   Завершает вызов без значения
51 Вызывает GetAdditionalObjectSelectablePredicates().Remove(InHandle)
```

<a id="sym-1126439"></a>

## FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 54 · function

```
bool FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates(UObject * const InObject)
```

AST · строки 54–65

```
56 Перебор — for (const TPair<FDelegateHandle, FOnIsObjectSelectableInViewport>& Pair : GetAdditionalObjectSelectablePredicates())
58   Если (Pair.Value.IsBound() && !Pair.Value.Execute(InObject))
60     Возвращает false
64 Возвращает true
```

<a id="sym-1126440"></a>

## FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 67 · function

```
bool FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates(HHitProxy * const InHitProxy)
```

AST · строки 67–86

```
69 Объявляет — const HActor* const ActorHitProxy = HitProxyCast<HActor>(InHitProxy);
70 Если (!ActorHitProxy)
72   Возвращает true
75 Если (ActorHitProxy->Actor)
77   Возвращает PassesAdditionalObjectSelectablePredicates(ActorHitProxy->Actor)
80 Если (ActorHitProxy->PrimComponent)
82   Возвращает PassesAdditionalObjectSelectablePredicates(const_cast<UPrimitiveComponent*>(ActorHitProxy->PrimComponent.Get()))
85 Возвращает true
```

<a id="sym-1126441"></a>

## FEditorViewportSelectability::GetAdditionalObjectSelectablePredicates

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 88 · function

```
TMap<FDelegateHandle,FOnIsObjectSelectableInViewport> & FEditorViewportSelectability::GetAdditionalObjectSelectablePredicates()
```

Границы Ctags · строки 88–92

```
90 Объявляет — static TMap<FDelegateHandle, FOnIsObjectSelectableInViewport> AdditionalPredicates;
91 Возвращает AdditionalPredicates
```

<a id="sym-1126442"></a>

## FEditorViewportSelectability::FEditorViewportSelectability

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 94 · function

```
FEditorViewportSelectability::FEditorViewportSelectability(const FOnGetWorld & InOnGetWorld,const FOnIsObjectSelectableInViewport & InOnIsObjectSelectableInViewport)
```

AST · строки 94–100

```
95 Инициализирует — : OnGetWorld(InOnGetWorld) , OnIsObjectSelectableInViewportDelegate(InOnIsObjectSelectableInViewport) , DragStartPosition(FVector::ZeroVector) , DragEndPosition(FVector::ZeroVector)
99 Пустое тело функции.
```

<a id="sym-1126443"></a>

## FEditorViewportSelectability::EnableLimitedSelection

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 102 · function

```
void FEditorViewportSelectability::EnableLimitedSelection(const bool bInEnabled)
```

AST · строки 102–112

```
104 Записывает в bSelectionLimited значение bInEnabled
106 Если (bSelectionLimited)
108   Вызывает DeselectNonSelectableActors()
111 Вызывает UpdateSelectionLimitedVisuals(!bInEnabled)
```

<a id="sym-1126444"></a>

## FEditorViewportSelectability::IsObjectSelectableInViewport

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 114 · function

```
bool FEditorViewportSelectability::IsObjectSelectableInViewport(UObject * const InObject) const
```

AST · строки 114–123

```
116 Если (OnIsObjectSelectableInViewportDelegate.IsBound() && !OnIsObjectSelectableInViewportDelegate.Execute(InObject))
119   Возвращает false
122 Возвращает PassesAdditionalObjectSelectablePredicates(InObject)
```

<a id="sym-1126445"></a>

## FEditorViewportSelectability::UpdatePrimitiveVisuals

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 125 · function

```
void FEditorViewportSelectability::UpdatePrimitiveVisuals(const bool bInSelectedLimited,UPrimitiveComponent * const InPrimitive,const TOptional<FColor> & InColor)
```

AST · строки 125–139

```
127 Если (bInSelectedLimited && InColor.IsSet())
131   Вызывает InPrimitive->PushHoveredToProxy(true)
133 Иначе
137   Вызывает InPrimitive->PushHoveredToProxy(false)
```

<a id="sym-1126446"></a>

## FEditorViewportSelectability::UpdateHoveredPrimitive

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 141 · function

```
bool FEditorViewportSelectability::UpdateHoveredPrimitive(const bool bInSelectedLimited,UPrimitiveComponent * const InPrimitiveComponent,TMap<TWeakObjectPtr<UPrimitiveComponent>,TOptional<FColor>> & InOutHoveredPrimitiveComponents,const TFunctionRef<bool (UObject *)> & InSelectablePredicate)
```

AST · строки 141–191

```
146 Объявляет — bool bValid = IsValid(InPrimitiveComponent);
149 Объявляет — TMap<UPrimitiveComponent*, TOptional<FColor>> PrimitiveComponentsToAdd;
151 Если (bValid && bInSelectedLimited && InSelectablePredicate(InPrimitiveComponent))
153   Объявляет — TOptional<FColor> UnhoveredColor;
154   Если (InPrimitiveComponent->bWantsEditorEffects)
156     Записывает в UnhoveredColor значение InPrimitiveComponent->OverlayColor
158   Вызывает PrimitiveComponentsToAdd.Add(const_cast<UPrimitiveComponent*>(InPrimitiveComponent), UnhoveredColor)
160   Записывает в bValid значение true
164 Объявляет — TMap<UPrimitiveComponent*, TOptional<FColor>> PrimitiveComponentsToRemove;
165 Перебор — for (const TPair<TWeakObjectPtr<UPrimitiveComponent>, TOptional<FColor>>& HoveredPair : InOutHoveredPrimitiveComponents)
167   Объявляет — UPrimitiveComponent* const PrimitiveComponent = HoveredPair.Key.Get();
168   Если (IsValid(PrimitiveComponent) && !PrimitiveComponentsToAdd.Contains(PrimitiveComponent))
170     Вызывает PrimitiveComponentsToRemove.Add(PrimitiveComponent, HoveredPair.Value)
175 Вызывает InOutHoveredPrimitiveComponents.Empty()
177 Перебор — for (const TPair<UPrimitiveComponent*, TOptional<FColor>>& AddPair : PrimitiveComponentsToAdd)
179   Вызывает InOutHoveredPrimitiveComponents.Add(AddPair)
182   Вызывает UpdatePrimitiveVisuals(bInSelectedLimited, AddPair.Key, FColor::White)
185 Перебор — for (const TPair<UPrimitiveComponent*, TOptional<FColor>>& RemovePair : PrimitiveComponentsToRemove)
187   Вызывает UpdatePrimitiveVisuals(bInSelectedLimited, RemovePair.Key)
190 Возвращает bValid
```

<a id="sym-1126447"></a>

## FEditorViewportSelectability::UpdateHoveredActorPrimitives

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 193 · function

```
bool FEditorViewportSelectability::UpdateHoveredActorPrimitives(const bool bInSelectedLimited,AActor * const InActor,TMap<TWeakObjectPtr<UPrimitiveComponent>,TOptional<FColor>> & InOutHoveredPrimitiveComponents,const TFunctionRef<bool (UObject *)> & InSelectablePredicate)
```

AST · строки 193–254

```
198 Объявляет — bool bValid = false;
201 Объявляет — TMap<UPrimitiveComponent*, TOptional<FColor>> PrimitiveComponentsToAdd;
203 Если (IsValid(InActor) && bInSelectedLimited)
205   Если (InSelectablePredicate(InActor))
207     Записывает в bValid значение true
209   Вызывает InActor->ForEachComponent<UPrimitiveComponent>(/*bIncludeFromChildActors=*/true, [&InSelectablePredicate, &bValid, &PrimitiveComponentsToAdd](UPrimitiveComponent* const InPrimitiveComponent) { if (bValid || InSelectablePredicate(InPrimitiveComponent)) { TOptional<FColor> UnhoveredColor; if (InPrimitiveComponent->bWantsEditorEffects) { UnhoveredColor = InPrimitiveComponent->OverlayColor; } PrimitiveComponentsToAdd.Add(InPrimitiveComponent, UnhoveredColor); bValid = true; } })
227 Объявляет — TMap<UPrimitiveComponent*, TOptional<FColor>> PrimitiveComponentsToRemove;
228 Перебор — for (const TPair<TWeakObjectPtr<UPrimitiveComponent>, TOptional<FColor>>& HoveredPair : InOutHoveredPrimitiveComponents)
230   Объявляет — UPrimitiveComponent* const PrimitiveComponent = HoveredPair.Key.Get();
231   Если (IsValid(PrimitiveComponent) && !PrimitiveComponentsToAdd.Contains(PrimitiveComponent))
233     Вызывает PrimitiveComponentsToRemove.Add(PrimitiveComponent, HoveredPair.Value)
238 Вызывает InOutHoveredPrimitiveComponents.Empty()
240 Перебор — for (const TPair<UPrimitiveComponent*, TOptional<FColor>>& AddPair : PrimitiveComponentsToAdd)
242   Вызывает InOutHoveredPrimitiveComponents.Add(AddPair)
245   Вызывает UpdatePrimitiveVisuals(bInSelectedLimited, AddPair.Key, FColor::White)
248 Перебор — for (const TPair<UPrimitiveComponent*, TOptional<FColor>>& RemovePair : PrimitiveComponentsToRemove)
250   Вызывает UpdatePrimitiveVisuals(bInSelectedLimited, RemovePair.Key)
253 Возвращает bValid
```

<a id="sym-1126448"></a>

## FEditorViewportSelectability::UpdateHoveredActorPrimitives::__anon843d140a0102

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 211 · function

```
FEditorViewportSelectability::UpdateHoveredActorPrimitives::__anon843d140a0102(UPrimitiveComponent* const InPrimitiveComponent)
```

Лямбда AST · строки 211–223

```
210 Захват лямбды — [&InSelectablePredicate, &bValid, &PrimitiveComponentsToAdd]
212 Если (bValid || InSelectablePredicate(InPrimitiveComponent))
214   Объявляет — TOptional<FColor> UnhoveredColor;
215   Если (InPrimitiveComponent->bWantsEditorEffects)
217     Записывает в UnhoveredColor значение InPrimitiveComponent->OverlayColor
219   Вызывает PrimitiveComponentsToAdd.Add(InPrimitiveComponent, UnhoveredColor)
221   Записывает в bValid значение true
```

<a id="sym-1126449"></a>

## FEditorViewportSelectability::UpdateHoveredActorPrimitives

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 256 · function

```
void FEditorViewportSelectability::UpdateHoveredActorPrimitives(AActor * const InActor)
```

AST · строки 256–263

```
258 Вызывает UpdateHoveredActorPrimitives(bSelectionLimited, InActor, HoveredPrimitiveComponents, [this](UObject* const InObject) -> bool { return IsObjectSelectableInViewport(InObject); })
```

<a id="sym-1126450"></a>

## FEditorViewportSelectability::UpdateHoveredActorPrimitives::__anon843d140a0202

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 260 · function

```
bool FEditorViewportSelectability::UpdateHoveredActorPrimitives::__anon843d140a0202(UObject* const InObject)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [this]
261 Возвращает IsObjectSelectableInViewport(InObject)
```

<a id="sym-1126451"></a>

## FEditorViewportSelectability::UpdateSelectionLimitedVisuals

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 265 · function

```
void FEditorViewportSelectability::UpdateSelectionLimitedVisuals(const bool bInClearHovered)
```

AST · строки 265–288

```
267 Если (bInClearHovered)
269   Вызывает UpdateHoveredActorPrimitives(nullptr)
272 Перебор — for (const TPair<TWeakObjectPtr<UPrimitiveComponent>, TOptional<FColor>>& HoveredPair : HoveredPrimitiveComponents)
274   Объявляет — UPrimitiveComponent* const PrimitiveComponent = HoveredPair.Key.Get();
275   Если (IsValid(PrimitiveComponent))
277     Если (bSelectionLimited && (IsObjectSelectableInViewport(PrimitiveComponent) || IsObjectSelectableInViewport(PrimitiveComponent->GetOwner())))
280       Вызывает UpdatePrimitiveVisuals(bSelectionLimited, PrimitiveComponent, HoveredPair.Value)
282     Иначе
284       Вызывает UpdatePrimitiveVisuals(bSelectionLimited, PrimitiveComponent)
```

<a id="sym-1126452"></a>

## FEditorViewportSelectability::DeselectNonSelectableActors

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 290 · function

```
void FEditorViewportSelectability::DeselectNonSelectableActors()
```

AST · строки 290–314

```
292 Если (!bSelectionLimited)
294   Завершает вызов без значения
297 Объявляет — USelection* const ActorSelection = GEditor ? GEditor->GetSelectedActors() : nullptr;
298 Если (!ActorSelection || ActorSelection->Num() == 0)
300   Завершает вызов без значения
303 Объявляет — TArray<AActor*> SelectedActors;
304 Вызывает ActorSelection->GetSelectedObjects<AActor>(SelectedActors)
306 Объявляет — UWorld* const World = OnGetWorld.IsBound() ? OnGetWorld.Execute() : nullptr;
308 Вызывает SelectActorsByPredicate(World, /*bInSelect=*/true, /*bInClearSelection=*/true , [this](AActor* const InActor) -> bool { return IsObjectSelectableInViewport(InActor); } , SelectedActors)
```

<a id="sym-1126453"></a>

## FEditorViewportSelectability::DeselectNonSelectableActors::__anon843d140a0302

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 310 · function

```
bool FEditorViewportSelectability::DeselectNonSelectableActors::__anon843d140a0302(AActor* const InActor)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [this]
311 Возвращает IsObjectSelectableInViewport(InActor)
```

<a id="sym-1126454"></a>

## FEditorViewportSelectability::SelectActorsByPredicate

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 316 · function

```
bool FEditorViewportSelectability::SelectActorsByPredicate(UWorld * const InWorld,const bool bInSelect,const bool bInClearSelection,const TFunctionRef<bool (AActor *)> InPredicate,const TArray<AActor * > & InActors)
```

AST · строки 316–391

```
322 Если (!GEditor || !IsValid(InWorld))
324   Возвращает false
327 Объявляет — USelection* const ActorSelection = GEditor->GetSelectedActors();
328 Если (!ActorSelection)
330   Возвращает false
333 Объявляет — const FText TransactionText = bInSelect ? LOCTEXT("SelectActors_Internal", "Select Actor(s)") : LOCTEXT("DeselectActors_Internal", "Deselect Actor(s)");
334 Объявляет — FScopedTransaction ScopedTransaction(TransactionText, !GIsTransacting);
336 Объявляет — bool bSomethingSelected = false;
338 Вызывает ActorSelection->BeginBatchSelectOperation()
339 Вызывает ActorSelection->Modify()
341 Если (bInClearSelection)
343   Вызывает ActorSelection->DeselectAll()
347 Если (!bInSelect && bInClearSelection)
349   Вызывает ActorSelection->EndBatchSelectOperation()
350   Вызывает GEditor->NoteSelectionChange()
352   Возвращает true
355 Объявляет — auto SelectIfPossible = [bInSelect, ActorSelection, &InPredicate, &bSomethingSelected](AActor* const InActor) { if (IsValid(InActor) && ActorSelection->IsSelected(InActor) != bInSelect && InPredicate(InActor)) { bSomethingSelected = true; GEditor->SelectActor(InActor, bInSelect, true); } };
366 Если (InActors.IsEmpty())
368   Цикл — for (FActorIterator Iter(InWorld); Iter; ++Iter)
370     Объявляет — AActor* const Actor = *Iter;
371     Вызывает SelectIfPossible(Actor)
374 Иначе
376   Перебор — for (AActor* const Actor : InActors)
378     Вызывает SelectIfPossible(Actor)
382 Вызывает ActorSelection->EndBatchSelectOperation()
383 Вызывает GEditor->NoteSelectionChange()
385 Если (!bSomethingSelected)
387   Вызывает ScopedTransaction.Cancel()
390 Возвращает bSomethingSelected
```

<a id="sym-1126455"></a>

## FEditorViewportSelectability::SelectActorsByPredicate::__anon843d140a0402

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 356 · function

```
FEditorViewportSelectability::SelectActorsByPredicate::__anon843d140a0402(AActor* const InActor)
```

Лямбда AST · строки 356–364

```
355 Захват лямбды — [bInSelect, ActorSelection, &InPredicate, &bSomethingSelected]
357 Если (IsValid(InActor) && ActorSelection->IsSelected(InActor) != bInSelect && InPredicate(InActor))
361   Записывает в bSomethingSelected значение true
362   Вызывает GEditor->SelectActor(InActor, bInSelect, true)
```

<a id="sym-1126456"></a>

## FEditorViewportSelectability::IsActorSelectableClass

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 393 · function

```
bool FEditorViewportSelectability::IsActorSelectableClass(const AActor & InActor)
```

AST · строки 393–397

```
395 Объявляет — const bool bInvalidClass = InActor.IsA<AWorldSettings>();
396 Возвращает !bInvalidClass
```

<a id="sym-1126457"></a>

## FEditorViewportSelectability::IsActorInLevelHiddenLayer

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 399 · function

```
bool FEditorViewportSelectability::IsActorInLevelHiddenLayer(const AActor & InActor,FLevelEditorViewportClient * const InLevelEditorViewportClient)
```

AST · строки 399–415

```
401 Если (!InLevelEditorViewportClient)
403   Возвращает false
406 Перебор — for (const FName Layer : InActor.Layers)
408   Если (InLevelEditorViewportClient->ViewHiddenLayers.Contains(Layer))
410     Возвращает true
414 Возвращает false
```

<a id="sym-1126458"></a>

## FEditorViewportSelectability::GetTypedWorldElementFromActor

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 417 · function

```
TTypedElement<ITypedElementWorldInterface> FEditorViewportSelectability::GetTypedWorldElementFromActor(const AActor & InActor)
```

AST · строки 417–432

```
419 Объявляет — const FTypedElementHandle ActorElementHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(&InActor);
420 Если (!ActorElementHandle)
422   Возвращает TTypedElement<ITypedElementWorldInterface>()
425 Объявляет — const UTypedElementRegistry* const TypedElementRegistry = UTypedElementRegistry::GetInstance();
426 Если (!TypedElementRegistry)
428   Возвращает TTypedElement<ITypedElementWorldInterface>()
431 Возвращает TypedElementRegistry->GetElement<ITypedElementWorldInterface>(ActorElementHandle)
```

<a id="sym-1126459"></a>

## FEditorViewportSelectability::GetCursorForHovered

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 434 · function

```
bool FEditorViewportSelectability::GetCursorForHovered(EMouseCursor::Type & OutCursor) const
```

AST · строки 434–443

```
436 Если (bSelectionLimited && MouseCursor.IsSet())
438   Записывает в OutCursor значение MouseCursor.GetValue()
439   Возвращает true
442 Возвращает false
```

<a id="sym-1126460"></a>

## FEditorViewportSelectability::UpdateHoverFromHitProxy

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 445 · function

```
void FEditorViewportSelectability::UpdateHoverFromHitProxy(HHitProxy * const InHitProxy)
```

AST · строки 445–494

```
447 Объявляет — AActor* ActorHit = nullptr;
448 Объявляет — bool bIsGizmoHit = false;
449 Объявляет — bool bIsSelectableActorHit = false;
451 Если (InHitProxy)
453   Если (InHitProxy->IsA(HWidgetAxis::StaticGetType()))
455     Если (bSelectionLimited)
457       Записывает в bIsGizmoHit значение true
460   Иначе
460     Если (InHitProxy->IsA(HActor::StaticGetType()))
462       Объявляет — const HActor* const ActorHitProxy = static_cast<HActor*>(InHitProxy);
463       Если (ActorHitProxy && IsValid(ActorHitProxy->Actor))
465         Записывает в ActorHit значение ActorHitProxy->Actor
467         Если (bSelectionLimited)
469           Записывает в bIsSelectableActorHit значение IsObjectSelectableInViewport(ActorHitProxy->Actor)
475 Вызывает UpdateHoveredActorPrimitives(ActorHit)
478 Если (bIsGizmoHit)
480   Записывает в MouseCursor значение EMouseCursor::CardinalCross
482 Иначе
482   Если (bIsSelectableActorHit)
484     Записывает в MouseCursor значение EMouseCursor::Crosshairs
486   Иначе
486     Если (bSelectionLimited)
488       Записывает в MouseCursor значение EMouseCursor::Default
490     Иначе
492       Вызывает MouseCursor.Reset()
```

<a id="sym-1126461"></a>

## FEditorViewportSelectability::HandleClick

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 496 · function

```
bool FEditorViewportSelectability::HandleClick(FEditorViewportClient * const InViewportClient,HHitProxy * const InHitProxy,const FViewportClick & InClick)
```

AST · строки 496–550

```
498 Если (!InViewportClient)
500   Возвращает false
503 Объявляет — UWorld* const World = InViewportClient->GetWorld();
504 Если (!IsValid(World))
506   Возвращает false
510 Объявляет — const int32 HitX = InViewportClient->Viewport->GetMouseX();
511 Объявляет — const int32 HitY = InViewportClient->Viewport->GetMouseY();
512 Объявляет — const HHitProxy* const HitResult = InViewportClient->Viewport->GetHitProxy(HitX, HitY);
513 Если (!HitResult)
515   Возвращает false
518 Если (HitResult->IsA(HWidgetAxis::StaticGetType()) || !HitResult->IsA(HActor::StaticGetType()))
520   Возвращает false
524 Объявляет — const UEditorPerProjectUserSettings* const Settings = GetDefault<UEditorPerProjectUserSettings>();
525 Если (!Settings->bAllowSelectTranslucent && HitResult->IsA(HTranslucentActor::StaticGetType()))
528   Объявляет — const HTranslucentActor* const TranslucentActorHitProxy = static_cast<const HTranslucentActor*>(HitResult);
529   Возвращает IsValid(TranslucentActorHitProxy->Actor)
532 Объявляет — const HActor* const ActorHitProxy = static_cast<const HActor*>(HitResult);
533 Если (!ActorHitProxy || !IsValid(ActorHitProxy->Actor))
535   Возвращает false
538 Объявляет — const bool bNotSelectable = !IsObjectSelectableInViewport(ActorHitProxy->Actor);
540 Если (bNotSelectable)
542   Вызывает SelectActorsByPredicate(World, false, true , [this](AActor* const InActor) -> bool { return false; })
549 Возвращает bNotSelectable
```

<a id="sym-1126462"></a>

## FEditorViewportSelectability::HandleClick::__anon843d140a0502

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 544 · function

```
bool FEditorViewportSelectability::HandleClick::__anon843d140a0502(AActor* const InActor)
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [this]
545 Возвращает false
```

<a id="sym-1126463"></a>

## FEditorViewportSelectability::StartTracking

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 552 · function

```
void FEditorViewportSelectability::StartTracking(FEditorViewportClient * const InViewportClient,FViewport * const InViewport)
```

AST · строки 552–559

```
554 Объявляет — FIntPoint MousePosition;
555 Вызывает InViewport->GetMousePos(MousePosition)
557 Записывает в DragStartPosition значение FVector(MousePosition.X, MousePosition.Y, 0)
558 Записывает в DragEndPosition значение DragStartPosition
```

<a id="sym-1126464"></a>

## FEditorViewportSelectability::EndTracking

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 561 · function

```
void FEditorViewportSelectability::EndTracking(FEditorViewportClient * const InViewportClient,FViewport * const InViewport)
```

AST · строки 561–592

```
563 Объявляет — FIntPoint MousePosition;
564 Вызывает InViewport->GetMousePos(MousePosition)
566 Записывает в DragEndPosition значение FVector(MousePosition)
568 Если (DragStartPosition.ContainsNaN())
570   Записывает в DragStartPosition значение DragEndPosition
573 Если (DragStartPosition.X > DragEndPosition.X)
575   Вызывает Swap(DragStartPosition.X, DragEndPosition.X)
577 Если (DragStartPosition.Y > DragEndPosition.Y)
579   Вызывает Swap(DragStartPosition.Y, DragEndPosition.Y)
583 Объявляет — const int32 MinX = UE::LWC::FloatToIntCastChecked<int32>(FMath::Max<double>(0.0, DragStartPosition.X));
584 Объявляет — const int32 MinY = UE::LWC::FloatToIntCastChecked<int32>(FMath::Max<double>(0.0, DragStartPosition.Y));
585 Объявляет — const FIntPoint ViewportSize = InViewport->GetSizeXY();
586 Объявляет — const int32 MaxX = FMath::Min(ViewportSize.X, FMath::TruncToInt32(DragEndPosition.X + 1.0));
587 Объявляет — const int32 MaxY = FMath::Min(ViewportSize.Y, FMath::TruncToInt32(DragEndPosition.Y + 1.0));
589 Объявляет — const FIntPoint Min { MinX, MinY };
590 Объявляет — const FIntPoint Max { MaxX, MaxY };
591 Записывает в DragSelectionRect значение { Min, Max }
```

<a id="sym-1126465"></a>

## FEditorViewportSelectability::BoxSelectWorldActors

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 594 · function

```
bool FEditorViewportSelectability::BoxSelectWorldActors(FBox & InBox,FEditorViewportClient * const InEditorViewportClient,const bool bInSelect)
```

AST · строки 594–701

```
596 Если (!GEditor || !InEditorViewportClient || InEditorViewportClient->IsInGameView())
598   Возвращает false
601 Объявляет — UTypedElementRegistry* const TypedElementRegistry = UTypedElementRegistry::GetInstance();
602 Если (!ensure(TypedElementRegistry))
604   Возвращает false
607 Объявляет — UTypedElementSelectionSet* const SelectionSet = GetLevelEditorSelectionSet();
608 Если (!IsValid(SelectionSet))
610   Возвращает false
613 Объявляет — const ULevelEditorViewportSettings* const LevelEditorViewportSettings = GetDefault<ULevelEditorViewportSettings>();
614 Если (!IsValid(LevelEditorViewportSettings))
616   Возвращает false
619 Вызывает SelectionSet->Modify()
621 Объявляет — const bool bUseStrictSelection = LevelEditorViewportSettings->bStrictBoxSelection;
623 Объявляет — FWorldSelectionElementArgs SelectionArgs { SelectionSet, ETypedElementSelectionMethod::Primary, FTypedElementSelectionOptions(), &InEditorViewportClient->EngineShowFlags, bUseStrictSelection, false };
633 Объявляет — TArray<FTypedElementHandle> ElementsToSelect;
635 Объявляет — auto AddToElementsToSelect = [this, SelectionSet, &ElementsToSelect](const FTypedElementHandle& InElement) { if (IsTypedElementSelectable(InElement)) { ElementsToSelect.Add(SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary)); } };
643 Если (LevelEditorViewportSettings->bTransparentBoxSelection)
646   Цикл — for (FActorIterator It(InEditorViewportClient->GetWorld()); It; ++It)
648     Объявляет — AActor* const Actor = *It;
649     Вызывает GetSelectionElements(Actor, [this, &InBox, &SelectionArgs, &AddToElementsToSelect] (const TTypedElement<ITypedElementWorldInterface>& InWorldElement) { for (const FTypedElementHandle& Element : InWorldElement.GetSelectionElementsInBox(InBox, SelectionArgs)) { AddToElementsToSelect(Element); } })
659 Иначе
661   Объявляет — const FTypedElementListRef ElementList = TypedElementRegistry->CreateElementList();
662   Вызывает InEditorViewportClient->Viewport->GetElementHandlesInRect(DragSelectionRect, ElementList)
664   Если (bUseStrictSelection)
666     Вызывает ElementList->ForEachElement<ITypedElementWorldInterface>([this, bUseStrictSelection, &InBox, &AddToElementsToSelect] (const TTypedElement<ITypedElementWorldInterface>& InElement) { if (InElement.IsElementInBox(InBox, bUseStrictSelection)) { AddToElementsToSelect(InElement); } return true; })
676   Иначе
678     Вызывает ElementList->ForEachElementHandle([this, &AddToElementsToSelect] (const FTypedElementHandle& InElement) { AddToElementsToSelect(InElement); return true; })
687 Объявляет — const bool bShiftDown = InEditorViewportClient->Viewport->KeyState(EKeys::LeftShift) || InEditorViewportClient->Viewport->KeyState(EKeys::RightShift);
690 Если (!bShiftDown)
693   Вызывает SelectionSet->SetSelection(MoveTemp(ElementsToSelect), FTypedElementSelectionOptions())
695 Иначе
697   Вызывает SelectionSet->SelectElements(MoveTemp(ElementsToSelect), FTypedElementSelectionOptions())
700 Возвращает true
```

<a id="sym-1126466"></a>

## FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0602

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 636 · function

```
FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0602(const FTypedElementHandle& InElement)
```

Лямбда AST · строки 636–641

```
635 Захват лямбды — [this, SelectionSet, &ElementsToSelect]
637 Если (IsTypedElementSelectable(InElement))
639   Вызывает ElementsToSelect.Add(SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary))
```

<a id="sym-1126467"></a>

## FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0702

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 651 · function

```
FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0702(const TTypedElement<ITypedElementWorldInterface>& InWorldElement)
```

Лямбда AST · строки 651–656

```
649 Захват лямбды — [this, &InBox, &SelectionArgs, &AddToElementsToSelect]
652 Перебор — for (const FTypedElementHandle& Element : InWorldElement.GetSelectionElementsInBox(InBox, SelectionArgs))
654   Вызывает AddToElementsToSelect(Element)
```

<a id="sym-1126468"></a>

## FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0802

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 668 · function

```
FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0802(const TTypedElement<ITypedElementWorldInterface>& InElement)
```

Лямбда AST · строки 668–674

```
666 Захват лямбды — [this, bUseStrictSelection, &InBox, &AddToElementsToSelect]
669 Если (InElement.IsElementInBox(InBox, bUseStrictSelection))
671   Вызывает AddToElementsToSelect(InElement)
673 Возвращает true
```

<a id="sym-1126469"></a>

## FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0902

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 680 · function

```
FEditorViewportSelectability::BoxSelectWorldActors::__anon843d140a0902(const FTypedElementHandle& InElement)
```

Лямбда AST · строки 680–683

```
678 Захват лямбды — [this, &AddToElementsToSelect]
681 Вызывает AddToElementsToSelect(InElement)
682 Возвращает true
```

<a id="sym-1126470"></a>

## FEditorViewportSelectability::FrustumSelectWorldActors

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 703 · function

```
bool FEditorViewportSelectability::FrustumSelectWorldActors(const FConvexVolume & InFrustum,FEditorViewportClient * const InEditorViewportClient,const bool bInSelect)
```

AST · строки 703–810

```
705 Если (!GEditor || !InEditorViewportClient || InEditorViewportClient->IsInGameView())
707   Возвращает false
710 Объявляет — UTypedElementRegistry* const TypedElementRegistry = UTypedElementRegistry::GetInstance();
711 Если (!ensure(TypedElementRegistry))
713   Возвращает false
716 Объявляет — UTypedElementSelectionSet* const SelectionSet = GetLevelEditorSelectionSet();
717 Если (!IsValid(SelectionSet))
719   Возвращает false
722 Объявляет — const ULevelEditorViewportSettings* const LevelEditorViewportSettings = GetDefault<ULevelEditorViewportSettings>();
723 Если (!IsValid(LevelEditorViewportSettings))
725   Возвращает false
728 Вызывает SelectionSet->Modify()
730 Объявляет — const bool bUseStrictSelection = LevelEditorViewportSettings->bStrictBoxSelection;
732 Объявляет — FWorldSelectionElementArgs SelectionArgs { SelectionSet, ETypedElementSelectionMethod::Primary, FTypedElementSelectionOptions(), &InEditorViewportClient->EngineShowFlags, bUseStrictSelection, false };
742 Объявляет — TArray<FTypedElementHandle> ElementsToSelect;
744 Объявляет — auto AddToElementsToSelect = [this, SelectionSet, &ElementsToSelect](const FTypedElementHandle& InElement) { if (IsTypedElementSelectable(InElement)) { ElementsToSelect.Add(SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary)); } };
752 Если (LevelEditorViewportSettings->bTransparentBoxSelection)
755   Цикл — for (FActorIterator It(InEditorViewportClient->GetWorld()); It; ++It)
757     Объявляет — AActor* Actor = *It;
758     Вызывает GetSelectionElements(Actor, [this, &InFrustum, &SelectionArgs, &AddToElementsToSelect] (const TTypedElement<ITypedElementWorldInterface>& InWorldElement) { for (const FTypedElementHandle& Element : InWorldElement.GetSelectionElementsInConvexVolume(InFrustum, SelectionArgs)) { AddToElementsToSelect(Element); } })
768 Иначе
770   Объявляет — const FTypedElementListRef ElementList = TypedElementRegistry->CreateElementList();
771   Вызывает InEditorViewportClient->Viewport->GetElementHandlesInRect(DragSelectionRect, ElementList)
773   Если (bUseStrictSelection)
775     Вызывает ElementList->ForEachElement<ITypedElementWorldInterface>([this, bUseStrictSelection, &InFrustum, &AddToElementsToSelect] (const TTypedElement<ITypedElementWorldInterface>& InElement) { if (InElement.IsElementInConvexVolume(InFrustum, bUseStrictSelection)) { AddToElementsToSelect(InElement); } return true; })
785   Иначе
787     Вызывает ElementList->ForEachElementHandle([this, &AddToElementsToSelect] (const FTypedElementHandle& InElement) { AddToElementsToSelect(InElement); return true; })
796 Объявляет — const bool bShiftDown = InEditorViewportClient->Viewport->KeyState(EKeys::LeftShift) || InEditorViewportClient->Viewport->KeyState(EKeys::RightShift);
799 Если (!bShiftDown)
802   Вызывает SelectionSet->SetSelection(MoveTemp(ElementsToSelect), FTypedElementSelectionOptions())
804 Иначе
806   Вызывает SelectionSet->SelectElements(MoveTemp(ElementsToSelect), FTypedElementSelectionOptions())
809 Возвращает true
```

<a id="sym-1126471"></a>

## FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0a02

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 745 · function

```
FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0a02(const FTypedElementHandle& InElement)
```

Лямбда AST · строки 745–750

```
744 Захват лямбды — [this, SelectionSet, &ElementsToSelect]
746 Если (IsTypedElementSelectable(InElement))
748   Вызывает ElementsToSelect.Add(SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary))
```

<a id="sym-1126472"></a>

## FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0b02

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 760 · function

```
FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0b02(const TTypedElement<ITypedElementWorldInterface>& InWorldElement)
```

Лямбда AST · строки 760–765

```
758 Захват лямбды — [this, &InFrustum, &SelectionArgs, &AddToElementsToSelect]
761 Перебор — for (const FTypedElementHandle& Element : InWorldElement.GetSelectionElementsInConvexVolume(InFrustum, SelectionArgs))
763   Вызывает AddToElementsToSelect(Element)
```

<a id="sym-1126473"></a>

## FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0c02

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 777 · function

```
FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0c02(const TTypedElement<ITypedElementWorldInterface>& InElement)
```

Лямбда AST · строки 777–783

```
775 Захват лямбды — [this, bUseStrictSelection, &InFrustum, &AddToElementsToSelect]
778 Если (InElement.IsElementInConvexVolume(InFrustum, bUseStrictSelection))
780   Вызывает AddToElementsToSelect(InElement)
782 Возвращает true
```

<a id="sym-1126474"></a>

## FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0d02

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 789 · function

```
FEditorViewportSelectability::FrustumSelectWorldActors::__anon843d140a0d02(const FTypedElementHandle& InElement)
```

Лямбда AST · строки 789–792

```
787 Захват лямбды — [this, &AddToElementsToSelect]
790 Вызывает AddToElementsToSelect(InElement)
791 Возвращает true
```

<a id="sym-1126475"></a>

## FEditorViewportSelectability::DrawEnabledTextNotice

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 812 · function

```
void FEditorViewportSelectability::DrawEnabledTextNotice(FCanvas * const InCanvas,const FText & InText)
```

AST · строки 812–822

```
814 Объявляет — const FStringView HelpString = *InText.ToString();
816 Объявляет — FTextSizingParameters SizingParameters(GEngine->GetLargeFont(), 1.f, 1.f);
817 Вызывает UCanvas::CanvasStringSize(SizingParameters, HelpString)
819 Объявляет — const float ViewWidth = InCanvas->GetViewRect().Width() / InCanvas->GetDPIScale();
820 Объявляет — const float DrawX = FMath::FloorToFloat((ViewWidth - SizingParameters.DrawXL) * 0.5f);
821 Вызывает InCanvas->DrawShadowedString(DrawX, 34.f, HelpString, GEngine->GetLargeFont(), FLinearColor::White)
```

<a id="sym-1126476"></a>

## FEditorViewportSelectability::GetLimitedSelectionText

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 824 · function

```
FText FEditorViewportSelectability::GetLimitedSelectionText(const TSharedPtr<FUICommandInfo> & InToggleAction,const FText & InDefaultText)
```

AST · строки 824–843

```
826 Если (!InToggleAction.IsValid())
828   Возвращает FText()
831 Объявляет — FText HelpText = InDefaultText.IsEmpty() ? DefaultLimitedSelectionText : InDefaultText;
833 Если (InToggleAction.IsValid())
835   Объявляет — const TSharedRef<const FInputChord> ActiveChord = InToggleAction->GetFirstValidChord();
836   Если (ActiveChord->IsValidChord())
838     Записывает в HelpText значение FText::Format(LOCTEXT("LimitedSelectionActionKeyHelp", "{0}  ({1} to toggle)"), HelpText, ActiveChord->GetInputText(true))
842 Возвращает HelpText
```

<a id="sym-1126477"></a>

## FEditorViewportSelectability::GetLevelEditorSelectionSet

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 845 · function

```
UTypedElementSelectionSet * FEditorViewportSelectability::GetLevelEditorSelectionSet()
```

AST · строки 845–865

```
847 Если (!ensure(GEditor))
849   Возвращает nullptr
852 Объявляет — UTypedElementRegistry* const TypedElementRegistry = UTypedElementRegistry::GetInstance();
853 Если (!ensure(TypedElementRegistry))
855   Возвращает nullptr
858 Объявляет — ULevelEditorSubsystem* const EditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
859 Если (!ensure(IsValid(EditorSubsystem)))
861   Возвращает nullptr
864 Возвращает EditorSubsystem->GetSelectionSet()
```

<a id="sym-1126478"></a>

## FEditorViewportSelectability::IsTypedElementSelectable

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 867 · function

```
bool FEditorViewportSelectability::IsTypedElementSelectable(const FTypedElementHandle & InElementHandle) const
```

AST · строки 867–904

```
869 Объявляет — UTypedElementRegistry* const TypedElementRegistry = UTypedElementRegistry::GetInstance();
870 Если (!ensure(TypedElementRegistry))
872   Возвращает false
875 Объявляет — TTypedElement<ITypedElementObjectInterface> const ObjectInterface = TypedElementRegistry->GetElement<ITypedElementObjectInterface>(InElementHandle);
876 Если (!ObjectInterface)
878   Возвращает false
881 Объявляет — UPrimitiveComponent* const PrimitiveComponent = ObjectInterface.GetObjectAs<UPrimitiveComponent>();
882 Если (!IsValid(PrimitiveComponent))
884   Возвращает false
887 Объявляет — AActor* const Actor = PrimitiveComponent->GetOwner();
888 Если (!IsValid(Actor))
890   Возвращает false
893 Если (Actor->IsHiddenEd() || !IsActorSelectableClass(*Actor))
895   Возвращает false
898 Если (GCurrentLevelEditingViewportClient && IsActorInLevelHiddenLayer(*Actor, GCurrentLevelEditingViewportClient))
900   Возвращает false
903 Возвращает IsObjectSelectableInViewport(Actor)
```

<a id="sym-1126479"></a>

## FEditorViewportSelectability::GetSelectionElements

Source/Editor/UnrealEd/Private/EditorViewportSelectability.cpp, строка 906 · function

```
void FEditorViewportSelectability::GetSelectionElements(AActor * const InActor,const TFunctionRef<void (const TTypedElement<ITypedElementWorldInterface> &)> InPredicate)
```

AST · строки 906–935

```
908 Если (!IsValid(InActor))
910   Завершает вызов без значения
913 Если (InActor->IsA(AVolume::StaticClass()))
915   Если (!GCurrentLevelEditingViewportClient || !GCurrentLevelEditingViewportClient->IsVolumeVisibleInViewport(*InActor))
918     Завершает вызов без значения
922 Объявляет — UTypedElementRegistry* const TypedElementRegistry = UTypedElementRegistry::GetInstance();
923 Если (!ensure(TypedElementRegistry))
925   Завершает вызов без значения
928 Если (const FTypedElementHandle ElementHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(InActor))
930   Если (const TTypedElement<ITypedElementWorldInterface> WorldElement = TypedElementRegistry->GetElement<ITypedElementWorldInterface>(ElementHandle))
932     Вызывает InPredicate(WorldElement)
```

<a id="sym-1126480"></a>

## FEditorViewportSelectabilityBridge::FEditorViewportSelectabilityBridge

Source/Editor/UnrealEd/Private/EditorViewportSelectabilityBridge.cpp, строка 5 · function

```
FEditorViewportSelectabilityBridge::FEditorViewportSelectabilityBridge(const TWeakPtr<FEditorViewportClient> & InEditorViewportClientWeak)
```

AST · строки 5–8

```
6 Инициализирует — : EditorViewportClientWeak(InEditorViewportClientWeak)
7 Пустое тело функции.
```

<a id="sym-1126481"></a>

## FEditorViewportSelectabilityBridge::OnIsViewportSelectionLimited

Source/Editor/UnrealEd/Private/EditorViewportSelectabilityBridge.cpp, строка 10 · function

```
FOnIsViewportSelectionLimited & FEditorViewportSelectabilityBridge::OnIsViewportSelectionLimited()
```

Границы Ctags · строки 10–13

```
12 Возвращает IsViewportSelectionLimitedDelegate
```

<a id="sym-1126482"></a>

## FEditorViewportSelectabilityBridge::OnGetIsObjectSelectableInViewport

Source/Editor/UnrealEd/Private/EditorViewportSelectabilityBridge.cpp, строка 15 · function

```
FOnIsObjectSelectableInViewport & FEditorViewportSelectabilityBridge::OnGetIsObjectSelectableInViewport()
```

Границы Ctags · строки 15–18

```
17 Возвращает GetIsObjectSelectableInViewportDelegate
```

<a id="sym-1126483"></a>

## FEditorViewportSelectabilityBridge::OnGetViewportSelectionLimitedText

Source/Editor/UnrealEd/Private/EditorViewportSelectabilityBridge.cpp, строка 20 · function

```
FOnGetViewportSelectionLimitedText & FEditorViewportSelectabilityBridge::OnGetViewportSelectionLimitedText()
```

Границы Ctags · строки 20–23

```
22 Возвращает GetViewportSelectionLimitedTextDelegate
```

<a id="sym-1126484"></a>

## FEditorViewportSelectabilityBridge::IsViewportSelectionLimited

Source/Editor/UnrealEd/Private/EditorViewportSelectabilityBridge.cpp, строка 25 · function

```
bool FEditorViewportSelectabilityBridge::IsViewportSelectionLimited() const
```

AST · строки 25–32

```
27 Если (IsViewportSelectionLimitedDelegate.IsBound())
29   Возвращает IsViewportSelectionLimitedDelegate.Execute()
31 Возвращает false
```

<a id="sym-1126485"></a>

## FEditorViewportSelectabilityBridge::IsObjectSelectableInViewport

Source/Editor/UnrealEd/Private/EditorViewportSelectabilityBridge.cpp, строка 34 · function

```
bool FEditorViewportSelectabilityBridge::IsObjectSelectableInViewport(UObject * const InObject) const
```

AST · строки 34–41

```
36 Если (GetIsObjectSelectableInViewportDelegate.IsBound())
38   Возвращает GetIsObjectSelectableInViewportDelegate.Execute(InObject)
40 Возвращает true
```

<a id="sym-1126486"></a>

## FEditorViewportSelectabilityBridge::GetViewportSelectionLimitedText

Source/Editor/UnrealEd/Private/EditorViewportSelectabilityBridge.cpp, строка 43 · function

```
FText FEditorViewportSelectabilityBridge::GetViewportSelectionLimitedText() const
```

AST · строки 43–50

```
45 Если (GetViewportSelectionLimitedTextDelegate.IsBound())
47   Возвращает GetViewportSelectionLimitedTextDelegate.Execute()
49 Возвращает FText()
```

<a id="sym-1126487"></a>

## FEditorViewportTabContent::ConstructViewportLayoutByTypeName

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 9 · function

```
TSharedPtr<FEditorViewportLayout> FEditorViewportTabContent::ConstructViewportLayoutByTypeName(const FName & TypeName,bool bSwitchingLayouts)
```

AST · строки 9–14

```
11 Объявляет — TSharedPtr<FEditorViewportLayout> ViewportLayout = FactoryViewportLayout(bSwitchingLayouts);
12 Вызывает ViewportLayout->FactoryPaneConfigurationFromTypeName(TypeName)
13 Возвращает ViewportLayout
```

<a id="sym-1126488"></a>

## FEditorViewportTabContent::Initialize

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 16 · function

```
void FEditorViewportTabContent::Initialize(AssetEditorViewportFactoryFunction Func,TSharedPtr<SDockTab> InParentTab,const FString & InLayoutString)
```

AST · строки 16–27

```
18 Вызывает check(!InLayoutString.IsEmpty())
19 Вызывает check(Func)
21 Записывает в ParentTab значение InParentTab
22 Записывает в LayoutString значение InLayoutString
24 Объявляет — FName LayoutType = GetLayoutTypeNameFromLayoutString();
25 Вызывает ViewportCreationFactories.Add(AssetEditorViewportCreationFactories::ElementType(NAME_None, Func))
26 Вызывает SetViewportConfiguration(LayoutType)
```

<a id="sym-1126489"></a>

## FEditorViewportTabContent::CreateSlateViewport

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 29 · function

```
TSharedPtr<SAssetEditorViewport> FEditorViewportTabContent::CreateSlateViewport(FName InTypeName,const FAssetEditorViewportConstructionArgs & ConstructionArgs) const
```

AST · строки 29–39

```
31 Если (const AssetEditorViewportFactoryFunction* CreateFunc = ViewportCreationFactories.Find(InTypeName))
33   Возвращает (*CreateFunc)(ConstructionArgs)
37 Вызывает check(ViewportCreationFactories.Find(NAME_None))
38 Возвращает ViewportCreationFactories[NAME_None](ConstructionArgs)
```

<a id="sym-1126490"></a>

## FEditorViewportTabContent::SetViewportConfiguration

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 41 · function

```
void FEditorViewportTabContent::SetViewportConfiguration(const FName & ConfigurationName)
```

AST · строки 41–58

```
43 Объявляет — bool bSwitchingLayouts = ActiveViewportLayout.IsValid();
44 Вызывает OnViewportTabContentLayoutStartChangeEvent.Broadcast(bSwitchingLayouts)
46 Если (bSwitchingLayouts)
48   Вызывает SaveConfig()
49   Вызывает ActiveViewportLayout.Reset()
52 Записывает в ActiveViewportLayout значение ConstructViewportLayoutByTypeName(ConfigurationName, bSwitchingLayouts)
53 Вызывает check(ActiveViewportLayout.IsValid())
55 Вызывает UpdateViewportTabWidget()
57 Вызывает OnViewportTabContentLayoutChangedEvent.Broadcast()
```

<a id="sym-1126491"></a>

## FEditorViewportTabContent::SaveConfig

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 60 · function

```
void FEditorViewportTabContent::SaveConfig() const
```

AST · строки 60–66

```
62 Если (ActiveViewportLayout.IsValid())
64   Вызывает ActiveViewportLayout->SaveConfig(LayoutString)
```

<a id="sym-1126492"></a>

## FEditorViewportTabContent::GetFirstViewport

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 68 · function

```
TSharedPtr<SEditorViewport> FEditorViewportTabContent::GetFirstViewport()
```

AST · строки 68–83

```
70 Объявляет — const TMap< FName, TSharedPtr< IEditorViewportLayoutEntity > >& EditorViewports = ActiveViewportLayout->GetViewports();
72 Перебор — for (auto& Pair : EditorViewports)
74   Объявляет — TSharedPtr<SWidget> ViewportWidget = StaticCastSharedPtr<IEditorViewportLayoutEntity>(Pair.Value)->AsWidget();
75   Объявляет — TSharedPtr<SEditorViewport> Viewport = StaticCastSharedPtr<SEditorViewport>(ViewportWidget);
76   Если (Viewport.IsValid())
78     Возвращает Viewport
82 Возвращает nullptr
```

<a id="sym-1126493"></a>

## FEditorViewportTabContent::UpdateViewportTabWidget

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 86 · function

```
void FEditorViewportTabContent::UpdateViewportTabWidget()
```

AST · строки 86–104

```
88 Объявляет — TSharedPtr<SDockTab> ParentTabPinned = ParentTab.Pin();
89 Если (ParentTabPinned.IsValid() && ActiveViewportLayout.IsValid())
91   Объявляет — TSharedRef<SWidget> LayoutWidget = StaticCastSharedPtr<FAssetEditorViewportLayout>(ActiveViewportLayout)->BuildViewportLayout(ParentTabPinned, SharedThis(this), LayoutString);
92   Вызывает ParentTabPinned->SetContent(LayoutWidget)
94   Если (PreviouslyFocusedViewport.IsSet())
96     Объявляет — TSharedPtr<IEditorViewportLayoutEntity> ViewportToFocus = ActiveViewportLayout->GetViewports().FindRef(PreviouslyFocusedViewport.GetValue());
97     Если (ViewportToFocus.IsValid())
99       Вызывает ViewportToFocus->SetKeyboardFocus()
101     Записывает в PreviouslyFocusedViewport значение TOptional<FName>()
```

<a id="sym-1126494"></a>

## FEditorViewportTabContent::RefreshViewportConfiguration

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 106 · function

```
void FEditorViewportTabContent::RefreshViewportConfiguration()
```

AST · строки 106–126

```
108 Если (!ActiveViewportLayout.IsValid())
110   Завершает вызов без значения
113 Объявляет — FName ConfigurationName = ActiveViewportLayout->GetActivePaneConfigurationTypeName();
114 Перебор — for (auto& Pair : ActiveViewportLayout->GetViewports())
116   Если (Pair.Value->AsWidget()->HasFocusedDescendants())
118     Записывает в PreviouslyFocusedViewport значение Pair.Key
119     Выходит из ближайшего цикла или switch — break;
124 Вызывает ActiveViewportLayout.Reset()
125 Вызывает SetViewportConfiguration(ConfigurationName)
```

<a id="sym-1126495"></a>

## FEditorViewportTabContent::FindViewportCreationFactory

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 128 · function

```
const AssetEditorViewportFactoryFunction * FEditorViewportTabContent::FindViewportCreationFactory(FName InTypeName) const
```

Возвращает результат ViewportCreationFactories.Find с аргументами InTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает ViewportCreationFactories.Find(InTypeName)
```

<a id="sym-1126496"></a>

## FEditorViewportTabContent::GetLayoutTypeNameFromLayoutString

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 133 · function

```
FName FEditorViewportTabContent::GetLayoutTypeNameFromLayoutString() const
```

AST · строки 133–136

```
135 Возвращает *LayoutString
```

<a id="sym-1126497"></a>

## FEditorViewportTabContent::FactoryViewportLayout

Source/Editor/UnrealEd/Private/EditorViewportTabContent.cpp, строка 138 · function

```
TSharedPtr<FEditorViewportLayout> FEditorViewportTabContent::FactoryViewportLayout(bool bIsSwitchingLayouts)
```

Возвращает результат MakeShareable с аргументами new FAssetEditorViewportLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает MakeShareable(new FAssetEditorViewportLayout)
```

<a id="sym-1126498"></a>

## UEditorWorldExtension::UEditorWorldExtension

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 16 · function

```
UEditorWorldExtension::UEditorWorldExtension()
```

AST · строки 16–22

```
16 Инициализирует — : Super(), OwningExtensionsCollection(nullptr), bActive(true)
20 Пустое тело функции.
```

<a id="sym-1126499"></a>

## UEditorWorldExtension::~UEditorWorldExtension

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 24 · function

```
UEditorWorldExtension::~UEditorWorldExtension()
```

AST · строки 24–31

```
26 Если (OwningExtensionsCollection)
28   Вызывает OwningExtensionsCollection->RemoveExtension(this)
30 Записывает в OwningExtensionsCollection значение nullptr
```

<a id="sym-1126500"></a>

## UEditorWorldExtension::InputKey

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 33 · function

```
bool UEditorWorldExtension::InputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-1126501"></a>

## UEditorWorldExtension::InputAxis

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 38 · function

```
bool UEditorWorldExtension::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-1126502"></a>

## UEditorWorldExtension::GetWorld

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 43 · function

```
UWorld * UEditorWorldExtension::GetWorld() const
```

AST · строки 43–50

```
45 Если (OwningExtensionsCollection == nullptr)
47   Возвращает nullptr
49 Возвращает OwningExtensionsCollection->GetWorld()
```

<a id="sym-1126503"></a>

## UEditorWorldExtension::GetLastEditorWorld

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 52 · function

```
UWorld * UEditorWorldExtension::GetLastEditorWorld() const
```

Возвращает результат OwningExtensionsCollection->GetLastEditorWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает OwningExtensionsCollection->GetLastEditorWorld()
```

<a id="sym-1126504"></a>

## UEditorWorldExtension::SpawnTransientSceneActor

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 57 · function

```
AActor * UEditorWorldExtension::SpawnTransientSceneActor(TSubclassOf<AActor> ActorClass,const FString & ActorName,const bool bWithSceneComponent,const EObjectFlags InObjectFlags,const bool bValidForPIE)
```

AST · строки 57–107

```
59 Объявляет — UWorld* World = GetWorld();
60 Вызывает check(World != nullptr)
63 Если (!bValidForPIE && !GEditor->bIsSimulatingInEditor && GEditor->PlayWorld != nullptr && GEditor->PlayWorld == World)
65   Объявляет — UWorld* LastEditorWorld = GetLastEditorWorld();
66   Если (LastEditorWorld != nullptr)
68     Записывает в World значение LastEditorWorld
72 Объявляет — const bool bWasWorldPackageDirty = World->GetOutermost()->IsDirty();
74 Объявляет — FActorSpawnParameters ActorSpawnParameters;
75 Записывает в ActorSpawnParameters.Name значение MakeUniqueObjectName(World->GetCurrentLevel(), ActorClass, *ActorName)
76 Записывает в ActorSpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
77 Записывает в ActorSpawnParameters.ObjectFlags значение InObjectFlags
78 Записывает в ActorSpawnParameters.OverrideLevel значение World->GetCurrentLevel()
80 Вызывает check(ActorClass != nullptr)
81 Объявляет — AActor* NewActor = World->SpawnActor< AActor >(ActorClass, ActorSpawnParameters);
82 Вызывает NewActor->SetActorLabel(ActorName)
84 Объявляет — FEditorWorldExtensionActorData ActorData;
85 Записывает в ActorData.Actor значение NewActor
86 Записывает в ActorData.bValidForPIE значение bValidForPIE
89 Вызывает ExtensionActors.Add( ActorData )
91 Если (bWithSceneComponent)
94   Объявляет — USceneComponent* SceneComponent = NewObject<USceneComponent>(NewActor);
95   Вызывает NewActor->AddOwnedComponent(SceneComponent)
96   Вызывает NewActor->SetRootComponent(SceneComponent)
97   Вызывает SceneComponent->RegisterComponent()
101 Если (!bWasWorldPackageDirty)
103   Вызывает World->GetOutermost()->SetDirtyFlag(false)
106 Возвращает NewActor
```

<a id="sym-1126505"></a>

## UEditorWorldExtension::DestroyTransientActor

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 109 · function

```
void UEditorWorldExtension::DestroyTransientActor(AActor * Actor)
```

AST · строки 109–139

```
111 Если (Actor != nullptr)
113   Цикл — for (int32 ActorIndex = 0; ActorIndex < ExtensionActors.Num(); ++ActorIndex)
115     Объявляет — FEditorWorldExtensionActorData ActorData = ExtensionActors[ActorIndex];
116     Если (ActorData.Actor == Actor)
118       Вызывает ExtensionActors.RemoveAtSwap(ActorIndex--)
119       Выходит из ближайшего цикла или switch — break;
124 Если (Actor != nullptr)
126   Объявляет — UWorld* World = Actor->GetWorld();
127   Объявляет — const bool bWasWorldPackageDirty = World->GetOutermost()->IsDirty();
129   Объявляет — const bool bNetForce = false;
130   Объявляет — const bool bShouldModifyLevel = false;
131   Вызывает World->DestroyActor(Actor, bNetForce, bShouldModifyLevel)
134   Если (!bWasWorldPackageDirty)
136     Вызывает World->GetOutermost()->SetDirtyFlag(false)
```

<a id="sym-1126506"></a>

## UEditorWorldExtension::SetActive

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 141 · function

```
void UEditorWorldExtension::SetActive(const bool bInActive)
```

Выполняет присваивание bActive из bInActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в bActive значение bInActive
```

<a id="sym-1126507"></a>

## UEditorWorldExtension::IsActive

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 146 · function

```
bool UEditorWorldExtension::IsActive() const
```

AST · строки 146–149

```
148 Возвращает bActive
```

<a id="sym-1126508"></a>

## UEditorWorldExtension::GetOwningCollection

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 151 · function

```
UEditorWorldExtensionCollection * UEditorWorldExtension::GetOwningCollection()
```

AST · строки 151–154

```
153 Возвращает OwningExtensionsCollection
```

<a id="sym-1126509"></a>

## UEditorWorldExtension::ExecCommand

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 156 · function

```
bool UEditorWorldExtension::ExecCommand(const FString & InCommand)
```

AST · строки 156–187

```
158 Объявляет — bool bResult = false;
160 Объявляет — UWorld* World = GetWorld();
166 Если (!GIsPlayInEditorWorld && GEditor->bIsSimulatingInEditor && GEditor->PlayWorld != nullptr && GEditor->PlayWorld == World)
168   Объявляет — UWorld* OldWorld = World;
171   Записывает в OldWorld значение SetPlayInEditorWorld(OldWorld)
173   Записывает в bResult значение GUnrealEd->Exec(World, *InCommand)
176   Если (OldWorld)
178     Вызывает RestoreEditorWorld(OldWorld)
181 Иначе
183   Записывает в bResult значение GUnrealEd->Exec(World, *InCommand)
186 Возвращает bResult
```

<a id="sym-1126510"></a>

## UEditorWorldExtension::TransitionWorld

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 189 · function

```
void UEditorWorldExtension::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

AST · строки 189–210

```
191 Вызывает check(NewWorld != nullptr)
193 Цикл — for (int32 ActorIndex = 0; ActorIndex < ExtensionActors.Num(); ++ActorIndex)
195   Объявляет — FEditorWorldExtensionActorData ActorData = ExtensionActors[ ActorIndex ];
196   Если ( ActorData.Actor != nullptr)
198     Если (TransitionState == EEditorWorldExtensionTransitionState::TransitionAll || (TransitionState == EEditorWorldExtensionTransitionState::TransitionPIEOnly && ActorData.bValidForPIE) || (TransitionState == EEditorWorldExtensionTransitionState::TransitionNonPIEOnly && !ActorData.bValidForPIE))
202       Вызывает ReparentActor(ActorData.Actor, NewWorld)
205   Иначе
207     Вызывает ExtensionActors.RemoveAtSwap( ActorIndex-- )
```

<a id="sym-1126511"></a>

## UEditorWorldExtension::ReparentActor

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 212 · function

```
void UEditorWorldExtension::ReparentActor(AActor * Actor,UWorld * NewWorld)
```

AST · строки 212–251

```
215 Если (Actor->GetWorld() == NewWorld)
217   Завершает вызов без значения
220 Объявляет — ULevel* Level = NewWorld->PersistentLevel;
221 Вызывает Actor->Rename(nullptr, Level)
224 Если ( NewWorld->HasBegunPlay() )
237   Если ( Actor->GetIsReplicated() )
239     Вызывает Actor->SetReplicates( false )
240     Вызывает Actor->SetReplicates( true )
247   Вызывает Actor->PostActorConstruction()
249   Вызывает Actor->DispatchBeginPlay()
```

<a id="sym-1126512"></a>

## UEditorWorldExtension::InitInternal

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 253 · function

```
void UEditorWorldExtension::InitInternal(UEditorWorldExtensionCollection * InOwningExtensionsCollection)
```

Выполняет присваивание OwningExtensionsCollection из InOwningExtensionsCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в OwningExtensionsCollection значение InOwningExtensionsCollection
```

<a id="sym-1126513"></a>

## UEditorWorldExtensionCollection::UEditorWorldExtensionCollection

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 261 · function

```
UEditorWorldExtensionCollection::UEditorWorldExtensionCollection()
```

AST · строки 261–273

```
261 Инициализирует — : Super(), Currentworld(nullptr), LastEditorWorld(nullptr)
266 Если ( !IsTemplate() )
268   Вызывает FEditorDelegates::PostPIEStarted.AddUObject( this, &UEditorWorldExtensionCollection::PostPIEStarted )
269   Вызывает FEditorDelegates::PrePIEEnded.AddUObject( this, &UEditorWorldExtensionCollection::OnPreEndPIE )
270   Вызывает FEditorDelegates::EndPIE.AddUObject( this, &UEditorWorldExtensionCollection::OnEndPIE )
271   Вызывает FEditorDelegates::OnSwitchBeginPIEAndSIE.AddUObject(this, &UEditorWorldExtensionCollection::SwitchPIEAndSIE)
```

<a id="sym-1126514"></a>

## UEditorWorldExtensionCollection::~UEditorWorldExtensionCollection

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 275 · function

```
UEditorWorldExtensionCollection::~UEditorWorldExtensionCollection()
```

AST · строки 275–289

```
277 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll( this )
278 Вызывает FEditorDelegates::PrePIEEnded.RemoveAll( this )
279 Вызывает FEditorDelegates::EndPIE.RemoveAll( this )
280 Вызывает FEditorDelegates::OnSwitchBeginPIEAndSIE.RemoveAll( this )
282 Перебор — for (const FEditorExtensionTuple& Extension : EditorExtensions)
284   Записывает в Extension.Get<0>()->OwningExtensionsCollection значение nullptr
286 Вызывает EditorExtensions.Empty()
287 Вызывает Currentworld.Reset()
288 Вызывает LastEditorWorld.Reset()
```

<a id="sym-1126515"></a>

## UEditorWorldExtensionCollection::GetWorld

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 291 · function

```
UWorld * UEditorWorldExtensionCollection::GetWorld() const
```

AST · строки 291–294

```
293 Возвращает Currentworld.IsValid() ? Currentworld.Get() : nullptr
```

<a id="sym-1126516"></a>

## UEditorWorldExtensionCollection::GetLastEditorWorld

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 296 · function

```
UWorld * UEditorWorldExtensionCollection::GetLastEditorWorld() const
```

AST · строки 296–299

```
298 Возвращает LastEditorWorld.IsValid() ? LastEditorWorld.Get() : nullptr
```

<a id="sym-1126517"></a>

## UEditorWorldExtensionCollection::AddExtension

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 301 · function

```
UEditorWorldExtension * UEditorWorldExtensionCollection::AddExtension(TSubclassOf<UEditorWorldExtension> EditorExtensionClass)
```

AST · строки 301–316

```
303 Объявляет — UEditorWorldExtension* Extension = nullptr;
304 Объявляет — UEditorWorldExtension* FoundExtension = FindExtension(EditorExtensionClass);
305 Если (FoundExtension != nullptr)
307   Записывает в Extension значение FoundExtension
309 Иначе
311   Записывает в Extension значение NewObject<UEditorWorldExtension>(this, EditorExtensionClass)
314 Вызывает AddExtension(Extension)
315 Возвращает Extension
```

<a id="sym-1126518"></a>

## UEditorWorldExtensionCollection::AddExtension

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 318 · function

```
void UEditorWorldExtensionCollection::AddExtension(UEditorWorldExtension * EditorExtension)
```

AST · строки 318–343

```
320 Вызывает check( EditorExtension != nullptr )
322 Объявляет — const int32 ExistingExtensionIndex = EditorExtensions.IndexOfByPredicate( [ &EditorExtension ]( const FEditorExtensionTuple& Element ) -> bool { return Element.Get<0>() == EditorExtension; } );
329 Если ( ExistingExtensionIndex != INDEX_NONE )
331   Объявляет — FEditorExtensionTuple& EditorExtensionTuple = EditorExtensions[ ExistingExtensionIndex ];
332   Объявляет — int32& RefCount = EditorExtensionTuple.Get<1>();
333   Операция — ++RefCount
335 Иначе
337   Объявляет — const int32 InitialRefCount = 1;
338   Вызывает EditorExtensions.Add( FEditorExtensionTuple( EditorExtension, InitialRefCount ) )
340   Вызывает EditorExtension->InitInternal(this)
341   Вызывает EditorExtension->Init()
```

<a id="sym-1126519"></a>

## UEditorWorldExtensionCollection::AddExtension::__anon9a86a0a10102

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 324 · function

```
bool UEditorWorldExtensionCollection::AddExtension::__anon9a86a0a10102( const FEditorExtensionTuple& Element )
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [ &EditorExtension ]
325 Возвращает Element.Get<0>() == EditorExtension
```

<a id="sym-1126520"></a>

## UEditorWorldExtensionCollection::RemoveExtension

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 345 · function

```
void UEditorWorldExtensionCollection::RemoveExtension(UEditorWorldExtension * EditorExtension)
```

AST · строки 345–369

```
347 Вызывает check( EditorExtension != nullptr )
349 Объявляет — const int32 ExistingExtensionIndex = EditorExtensions.IndexOfByPredicate( [ &EditorExtension ]( const FEditorExtensionTuple& Element ) -> bool { return Element.Get<0>() == EditorExtension; } );
355 Если ( ensure( ExistingExtensionIndex != INDEX_NONE ) )
357   Вызывает check(EditorExtension->OwningExtensionsCollection == this)
358   Объявляет — FEditorExtensionTuple& EditorExtensionTuple = EditorExtensions[ ExistingExtensionIndex ];
359   Объявляет — int32& RefCount = EditorExtensionTuple.Get<1>();
360   Операция — --RefCount
362   Если ( RefCount == 0 )
364     Вызывает EditorExtensions.RemoveAt( ExistingExtensionIndex )
365     Вызывает EditorExtension->Shutdown()
366     Записывает в EditorExtension->OwningExtensionsCollection значение nullptr
```

<a id="sym-1126521"></a>

## UEditorWorldExtensionCollection::RemoveExtension::__anon9a86a0a10202

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 351 · function

```
bool UEditorWorldExtensionCollection::RemoveExtension::__anon9a86a0a10202( const FEditorExtensionTuple& Element )
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — [ &EditorExtension ]
352 Возвращает Element.Get<0>() == EditorExtension
```

<a id="sym-1126522"></a>

## UEditorWorldExtensionCollection::FindExtension

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 371 · function

```
UEditorWorldExtension * UEditorWorldExtensionCollection::FindExtension(TSubclassOf<UEditorWorldExtension> EditorExtensionClass)
```

AST · строки 371–385

```
373 Объявляет — UEditorWorldExtension* ResultExtension = nullptr;
374 Перебор — for( FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions )
376   Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
377   Если ( EditorExtension->GetClass() == EditorExtensionClass )
379     Записывает в ResultExtension значение EditorExtension
380     Выходит из ближайшего цикла или switch — break;
384 Возвращает ResultExtension
```

<a id="sym-1126523"></a>

## UEditorWorldExtensionCollection::Tick

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 387 · function

```
void UEditorWorldExtensionCollection::Tick(float DeltaSeconds)
```

AST · строки 387–397

```
389 Перебор — for (FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions)
391   Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
392   Если (EditorExtension->IsActive())
394     Вызывает EditorExtension->Tick(DeltaSeconds)
```

<a id="sym-1126524"></a>

## UEditorWorldExtensionCollection::InputKey

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 399 · function

```
bool UEditorWorldExtensionCollection::InputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 399–409

```
401 Объявляет — bool bHandled = false;
402 Перебор — for( FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions )
404   Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
405   Обновляет bHandled операцией |= с EditorExtension->InputKey( InViewportClient, Viewport, Key, Event )
408 Возвращает bHandled
```

<a id="sym-1126525"></a>

## UEditorWorldExtensionCollection::InputAxis

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 411 · function

```
bool UEditorWorldExtensionCollection::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

AST · строки 411–422

```
413 Объявляет — bool bHandled = false;
415 Перебор — for( FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions )
417   Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
418   Обновляет bHandled операцией |= с EditorExtension->InputAxis( InViewportClient, Viewport, ControllerId, Key, Delta, DeltaTime )
421 Возвращает bHandled
```

<a id="sym-1126526"></a>

## UEditorWorldExtensionCollection::ShowAllActors

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 425 · function

```
void UEditorWorldExtensionCollection::ShowAllActors(const bool bShow)
```

AST · строки 425–445

```
427 Перебор — for (FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions)
429   Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
430   Перебор — for (FEditorWorldExtensionActorData ActorData : EditorExtension->ExtensionActors)
432     Объявляет — AActor* Actor = ActorData.Actor;
433     Если (Actor != nullptr)
435       Объявляет — TInlineComponentArray<USceneComponent*> ComponentArray;
436       Вызывает Actor->GetComponents(ComponentArray)
437       Перебор — for (USceneComponent* Component : ComponentArray)
439         Вызывает Component->SetVisibility(bShow)
441       Вызывает Actor->SetActorEnableCollision(bShow)
```

<a id="sym-1126527"></a>

## UEditorWorldExtensionCollection::PostPIEStarted

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 448 · function

```
void UEditorWorldExtensionCollection::PostPIEStarted(bool bIsSimulatingInEditor)
```

AST · строки 448–475

```
450 Если ( GEditor->EditorWorld != nullptr && Currentworld.IsValid() && GEditor->EditorWorld == Currentworld.Get() && GEditor->PlayWorld != nullptr )
452   Если (bIsSimulatingInEditor)
456     Вызывает SetWorld(GEditor->PlayWorld, EEditorWorldExtensionTransitionState::TransitionAll)
458     Записывает в LastEditorWorld значение GEditor->GetEditorWorldContext().World()
460     Перебор — for (FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions)
462       Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
463       Вызывает EditorExtension->EnteredSimulateInEditor()
466   Иначе
470     Вызывает SetWorld(GEditor->PlayWorld, EEditorWorldExtensionTransitionState::TransitionPIEOnly)
472     Записывает в LastEditorWorld значение GEditor->GetEditorWorldContext().World()
```

<a id="sym-1126528"></a>

## UEditorWorldExtensionCollection::OnPreEndPIE

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 477 · function

```
void UEditorWorldExtensionCollection::OnPreEndPIE(bool bWasSimulatingInEditor)
```

AST · строки 477–491

```
479 Если (!bWasSimulatingInEditor && LastEditorWorld.IsValid() && LastEditorWorld.Get() == GEditor->EditorWorld)
481   Если (!IsEngineExitRequested())
486     Вызывает SetWorld(GEditor->EditorWorld, EEditorWorldExtensionTransitionState::TransitionPIEOnly)
488     Вызывает LastEditorWorld.Reset()
```

<a id="sym-1126529"></a>

## UEditorWorldExtensionCollection::OnEndPIE

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 493 · function

```
void UEditorWorldExtensionCollection::OnEndPIE(bool bWasSimulatingInEditor)
```

AST · строки 493–518

```
495 Если ( bWasSimulatingInEditor && LastEditorWorld.IsValid() && LastEditorWorld.Get() == GEditor->EditorWorld )
497   Если ( !IsEngineExitRequested() )
499     Объявляет — UWorld* SimulateWorld = Currentworld.Get();
504     Вызывает SetWorld(GEditor->EditorWorld, EEditorWorldExtensionTransitionState::TransitionAll)
506     Вызывает LastEditorWorld.Reset()
508     Если (SimulateWorld != nullptr)
510       Перебор — for (FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions)
512         Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
513         Вызывает EditorExtension->LeftSimulateInEditor(SimulateWorld)
```

<a id="sym-1126530"></a>

## UEditorWorldExtensionCollection::SwitchPIEAndSIE

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 520 · function

```
void UEditorWorldExtensionCollection::SwitchPIEAndSIE(bool bIsSimulatingInEditor)
```

AST · строки 520–538

```
522 Если (GEditor->EditorWorld != nullptr && LastEditorWorld.IsValid() && LastEditorWorld.Get() == GEditor->EditorWorld && GEditor->PlayWorld != nullptr && Currentworld.IsValid() && Currentworld.Get() == GEditor->PlayWorld)
525   Если (!bIsSimulatingInEditor)
529     Вызывает TransitionWorld(GEditor->EditorWorld, EEditorWorldExtensionTransitionState::TransitionNonPIEOnly)
531   Иначе
535     Вызывает TransitionWorld(GEditor->PlayWorld, EEditorWorldExtensionTransitionState::TransitionNonPIEOnly)
```

<a id="sym-1126531"></a>

## UEditorWorldExtensionCollection::TransitionWorld

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 540 · function

```
void UEditorWorldExtensionCollection::TransitionWorld(UWorld * World,EEditorWorldExtensionTransitionState TransitionState)
```

AST · строки 540–549

```
542 Вызывает check(World != nullptr)
544 Перебор — for (FEditorExtensionTuple& EditorExtensionTuple : EditorExtensions)
546   Объявляет — UEditorWorldExtension* EditorExtension = EditorExtensionTuple.Get<0>();
547   Вызывает EditorExtension->TransitionWorld(World, TransitionState)
```

<a id="sym-1126532"></a>

## UEditorWorldExtensionCollection::SetWorld

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 551 · function

```
void UEditorWorldExtensionCollection::SetWorld(UWorld * World,EEditorWorldExtensionTransitionState TransitionState)
```

AST · строки 551–562

```
553 Вызывает check(World != nullptr)
556 Если (Currentworld.IsValid() && TransitionState != EEditorWorldExtensionTransitionState::TransitionNone)
558   Вызывает TransitionWorld(World, TransitionState)
561 Записывает в Currentworld значение World
```

<a id="sym-1126533"></a>

## UEditorWorldExtensionManager::UEditorWorldExtensionManager

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 567 · function

```
UEditorWorldExtensionManager::UEditorWorldExtensionManager()
```

AST · строки 567–574

```
567 Инициализирует — : Super()
570 Если ( GEngine )
572   Вызывает GEngine->OnWorldContextDestroyed().AddUObject( this, &UEditorWorldExtensionManager::OnWorldContextRemove )
```

<a id="sym-1126534"></a>

## UEditorWorldExtensionManager::~UEditorWorldExtensionManager

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 576 · function

```
UEditorWorldExtensionManager::~UEditorWorldExtensionManager()
```

AST · строки 576–584

```
578 Если ( GEngine )
580   Вызывает GEngine->OnWorldContextDestroyed().RemoveAll( this )
583 Вызывает EditorWorldExtensionCollection.Empty()
```

<a id="sym-1126535"></a>

## UEditorWorldExtensionManager::GetEditorWorldExtensions

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 586 · function

```
UEditorWorldExtensionCollection * UEditorWorldExtensionManager::GetEditorWorldExtensions(UWorld * World,const bool bCreateIfNeeded)
```

AST · строки 586–603

```
589 Объявляет — UEditorWorldExtensionCollection* Result = nullptr;
590 Если (World)
592   Объявляет — UEditorWorldExtensionCollection* FoundExtensionCollection = FindExtensionCollection(World);
593   Если (FoundExtensionCollection != nullptr)
595     Записывает в Result значение FoundExtensionCollection
597   Иначе
597     Если (bCreateIfNeeded)
599       Записывает в Result значение OnWorldAdd(World)
602 Возвращает Result
```

<a id="sym-1126536"></a>

## UEditorWorldExtensionManager::OnWorldAdd

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 605 · function

```
UEditorWorldExtensionCollection * UEditorWorldExtensionManager::OnWorldAdd(UWorld * World)
```

AST · строки 605–616

```
607 Объявляет — UEditorWorldExtensionCollection* Result = nullptr;
608 Если (World != nullptr)
610   Объявляет — UEditorWorldExtensionCollection* ExtensionCollection = NewObject<UEditorWorldExtensionCollection>();
611   Вызывает ExtensionCollection->SetWorld(World, EEditorWorldExtensionTransitionState::TransitionAll)
612   Записывает в Result значение ExtensionCollection
613   Вызывает EditorWorldExtensionCollection.Add(Result)
615 Возвращает Result
```

<a id="sym-1126537"></a>

## UEditorWorldExtensionManager::OnWorldContextRemove

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 618 · function

```
void UEditorWorldExtensionManager::OnWorldContextRemove(FWorldContext & InWorldContext)
```

AST · строки 618–629

```
620 Объявляет — UWorld* World = InWorldContext.World();
621 Если (World)
623   Объявляет — UEditorWorldExtensionCollection* ExtensionCollection = FindExtensionCollection(World);
624   Если (ExtensionCollection)
626     Вызывает EditorWorldExtensionCollection.Remove(ExtensionCollection)
```

<a id="sym-1126538"></a>

## UEditorWorldExtensionManager::FindExtensionCollection

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 631 · function

```
UEditorWorldExtensionCollection * UEditorWorldExtensionManager::FindExtensionCollection(const UWorld * InWorld)
```

AST · строки 631–644

```
633 Объявляет — UEditorWorldExtensionCollection* ResultCollection = nullptr;
634 Перебор — for (UEditorWorldExtensionCollection* ExtensionCollection : EditorWorldExtensionCollection)
636   Если (ExtensionCollection != nullptr && ExtensionCollection->GetWorld() == InWorld)
638     Записывает в ResultCollection значение ExtensionCollection
639     Выходит из ближайшего цикла или switch — break;
643 Возвращает ResultCollection
```

<a id="sym-1126539"></a>

## UEditorWorldExtensionManager::Tick

Source/Editor/UnrealEd/Private/EditorWorldExtension.cpp, строка 646 · function

```
void UEditorWorldExtensionManager::Tick(float DeltaSeconds)
```

AST · строки 646–654

```
649 Перебор — for(UEditorWorldExtensionCollection* ExtensionCollection : EditorWorldExtensionCollection)
651   Вызывает check(ExtensionCollection != nullptr && ExtensionCollection->IsValidLowLevel())
652   Вызывает ExtensionCollection->Tick(DeltaSeconds)
```

<a id="sym-1126540"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(EditorWorldUtilsLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1126541"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 9 · function

```
FScopedEditorWorld::FScopedEditorWorld()
```

AST · строки 9–13

```
10 Инициализирует — : World(nullptr) , PrevGWorld(nullptr)
12 Пустое тело функции.
```

<a id="sym-1126542"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 15 · function

```
FScopedEditorWorld::FScopedEditorWorld(UWorld * InWorld,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType)
```

AST · строки 15–19

```
16 Инициализирует — : FScopedEditorWorld()
18 Вызывает Init(InWorld, InInitializationValues, InWorldType)
```

<a id="sym-1126543"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 21 · function

```
FScopedEditorWorld::FScopedEditorWorld(const FStringView InLongPackageName,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType)
```

AST · строки 21–24

```
22 Инициализирует — : FScopedEditorWorld(TSoftObjectPtr<UWorld>(FSoftObjectPath(InLongPackageName)), InInitializationValues, InWorldType)
23 Пустое тело функции.
```

<a id="sym-1126544"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 26 · function

```
FScopedEditorWorld::FScopedEditorWorld(const TSoftObjectPtr<UWorld> & InSoftWorld,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType)
```

AST · строки 26–44

```
27 Инициализирует — : FScopedEditorWorld()
29 Объявляет — FSoftObjectPath WorldObjectPath(InSoftWorld.ToSoftObjectPath());
31 Если (WorldObjectPath.GetAssetFName().IsNone())
33   Объявляет — FString WorldObjectPathStr = WorldObjectPath.GetLongPackageName() + TEXT(".") + FPackageName::GetShortName(WorldObjectPath.GetLongPackageName());
34   Записывает в WorldObjectPath значение FSoftObjectPath(WorldObjectPathStr)
37 Если (UPackage* WorldPackage = LoadWorldPackageForEditor(WorldObjectPath.GetLongPackageName()))
39   Если (UWorld* RuntimeWorld = UWorld::FindWorldInPackage(WorldPackage))
41     Вызывает Init(RuntimeWorld, InInitializationValues, InWorldType)
```

<a id="sym-1126545"></a>

## FScopedEditorWorld::Init

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 46 · function

```
void FScopedEditorWorld::Init(UWorld * InWorld,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType)
```

AST · строки 46–68

```
48 Вызывает check(InWorld)
49 Вызывает check(!InWorld->bIsWorldInitialized)
51 Записывает в World значение InWorld
54 Вызывает World->AddToRoot()
57 Объявляет — FWorldContext& WorldContext = GEditor->GetEditorWorldContext(true);
58 Вызывает WorldContext.SetCurrentWorld(World)
59 Записывает в PrevGWorld значение GWorld
60 Записывает в GWorld значение World
63 Записывает в World->WorldType значение InWorldType
64 Вызывает World->InitWorld(InInitializationValues)
65 Вызывает World->PersistentLevel->UpdateModelComponents()
66 Вызывает World->UpdateWorldComponents(true /*bRerunConstructionScripts*/, false /*bCurrentLevelOnly*/)
67 Вызывает World->UpdateLevelStreaming()
```

<a id="sym-1126546"></a>

## FScopedEditorWorld::GetWorld

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 70 · function

```
UWorld * FScopedEditorWorld::GetWorld() const
```

AST · строки 70–73

```
72 Возвращает World
```

<a id="sym-1126547"></a>

## FScopedEditorWorld::~FScopedEditorWorld

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 75 · function

```
FScopedEditorWorld::~FScopedEditorWorld()
```

AST · строки 75–97

```
79 Если (GEditor)
81   Объявляет — const FText TransReset = FText::FromString(TEXT("Resetting the Transaction System for ScopedEditorWorld destruction."));
82   Вызывает GEditor->Cleanse(true, true, TransReset)
84 Если (World)
87   Вызывает World->DestroyWorld(false /*bBroadcastWorldDestroyedEvent*/)
90   Вызывает World->RemoveFromRoot()
93   Объявляет — FWorldContext& WorldContext = GEditor->GetEditorWorldContext(true);
94   Вызывает WorldContext.SetCurrentWorld(PrevGWorld)
95   Записывает в GWorld значение PrevGWorld
```

<a id="sym-1126548"></a>

## LoadWorldPackageForEditor

Source/Editor/UnrealEd/Private/EditorWorldUtils.cpp, строка 99 · function

```
UPackage * LoadWorldPackageForEditor(const FStringView InLongPackageName,EWorldType::Type InWorldType,uint32 InLoadFlags)
```

AST · строки 99–111

```
101 Объявляет — FSoftObjectPath WorldPackagePath(InLongPackageName);
102 Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(WorldPackagePath)
104 Объявляет — FString LongPackageName = WorldPackagePath.GetLongPackageName();
105 Объявляет — FName WorldPackageFName(LongPackageName);
106 Записывает в UWorld::WorldTypePreLoadMap.FindOrAdd(WorldPackageFName) значение InWorldType
107 Объявляет — UPackage* WorldPackage = LoadPackage(nullptr, *LongPackageName, InLoadFlags);
108 Вызывает UWorld::WorldTypePreLoadMap.Remove(WorldPackageFName)
110 Возвращает WorldPackage
```

<a id="sym-1126549"></a>

## FActorTypedElementDetailsObject::FActorTypedElementDetailsObject

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementDetailsInterface.cpp, строка 15 · function

```
FActorTypedElementDetailsObject::FActorTypedElementDetailsObject(AActor * InActor)
```

AST · строки 15–18

```
16 Инициализирует — : ActorPtr(InActor)
17 Пустое тело функции.
```

<a id="sym-1126550"></a>

## FActorTypedElementDetailsObject::GetObject

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementDetailsInterface.cpp, строка 20 · function

```
UObject * FActorTypedElementDetailsObject::GetObject()
```

Возвращает результат ActorPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает ActorPtr.Get()
```

<a id="sym-1126551"></a>

## UActorElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementDetailsInterface.cpp, строка 29 · function

```
TUniquePtr<ITypedElementDetailsObject> UActorElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

AST · строки 29–36

```
31 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
33   Возвращает MakeUnique<FActorTypedElementDetailsObject>(Actor)
35 Возвращает nullptr
```

<a id="sym-1126552"></a>

## UActorElementEditorAssetDataInterface::GetAllReferencedAssetDatas

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorAssetDataInterface.cpp, строка 14 · function

```
TArray<FAssetData> UActorElementEditorAssetDataInterface::GetAllReferencedAssetDatas(const FTypedElementHandle & InElementHandle,const FTypedElementAssetDataReferencedOptions & InOptions)
```

AST · строки 14–71

```
16 Объявляет — TArray<FAssetData> AssetDatas;
18 Если (AActor* RawActorPtr = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
20   Объявляет — TArray<UObject*> ReferencedContentObjects;
21   Вызывает RawActorPtr->GetReferencedContentObjects(ReferencedContentObjects)
23   Если (InOptions.OnlyTopLevelAsset())
25     Объявляет — UObject** BPObject = ReferencedContentObjects.FindByPredicate([](const UObject* InObject) { if (InObject && (InObject->IsA<UBlueprint>() || InObject->IsA<UBlueprintGeneratedClass>())) { return true; } return false; });
34     Если (BPObject)
36       Вызывает AssetDatas.Add(FAssetData(*BPObject, FAssetData::ECreationFlags::SkipAssetRegistryTagsGathering))
40   Если (AssetDatas.IsEmpty())
42     Перебор — for (const UObject* ContentObject : ReferencedContentObjects)
44       Объявляет — FAssetData ObjectAssetData = FAssetData(ContentObject, FAssetData::ECreationFlags::SkipAssetRegistryTagsGathering);
45       Если (ObjectAssetData.IsValid())
47         Вызывает AssetDatas.Emplace(ObjectAssetData)
51     Объявляет — TArray<FSoftObjectPath> SoftObjects;
52     Вызывает RawActorPtr->GetSoftReferencedContentObjects(SoftObjects)
53     Если (SoftObjects.Num())
55       Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
57       Перебор — for (const FSoftObjectPath& SoftObject : SoftObjects)
59         Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(SoftObject);
61         Если (AssetData.IsValid())
63           Вызывает AssetDatas.Add(AssetData)
70 Возвращает AssetDatas
```

<a id="sym-1126553"></a>

## UActorElementEditorAssetDataInterface::GetAllReferencedAssetDatas::__anon66e1ab1e0102

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorAssetDataInterface.cpp, строка 26 · function

```
UActorElementEditorAssetDataInterface::GetAllReferencedAssetDatas::__anon66e1ab1e0102(const UObject* InObject)
```

Лямбда AST · строки 26–32

```
25 Захват лямбды — []
27 Если (InObject && (InObject->IsA<UBlueprint>() || InObject->IsA<UBlueprintGeneratedClass>()))
29   Возвращает true
31 Возвращает false
```

<a id="sym-1126554"></a>

## UActorElementsExporterT3D::UActorElementsExporterT3D

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorCopyAndPaste.cpp, строка 24 · function

```
UActorElementsExporterT3D::UActorElementsExporterT3D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–32

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в SupportedClass значение UActorElementsCopy::StaticClass()
28 Записывает в bText значение true
29 Записывает в PreferredFormatIndex значение 0
30 Вызывает FormatExtension.Add(TEXT("COPY"))
31 Вызывает FormatDescription.Add(TEXT("Unreal world text"))
```

<a id="sym-1126555"></a>

## UActorElementsExporterT3D::ExportText

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorCopyAndPaste.cpp, строка 34 · function

```
bool UActorElementsExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Out,FFeedbackContext * Warn,uint32 PortFlags)
```

AST · строки 34–106

```
37 Объявляет — UActorElementsCopy* ActorElementCopy = Cast<UActorElementsCopy>(Object);
38 Если (!ActorElementCopy)
40   Возвращает false
43 Перебор — for (AActor* Actor : ActorElementCopy->ActorsToCopy)
45   Если (!Actor->ShouldExport() || Actor->IsA<AGroupActor>())
47     Переходит к следующей итерации — continue;
51   Вызывает UBlueprintGeneratedClass::UnbindDynamicDelegates(Actor->GetClass(), Actor)
53   Объявляет — ULevel* Level = Actor->GetLevel();
54   Объявляет — AActor* ParentActor = Actor->GetAttachParentActor();
55   Объявляет — FName SocketName = Actor->GetAttachParentSocketName();
58   Объявляет — FDetachmentTransformRules DetachmentTransformRules = FDetachmentTransformRules::KeepWorldTransform;
59   Записывает в DetachmentTransformRules.bCallModify значение false
60   Вызывает Actor->DetachFromActor(DetachmentTransformRules)
62   Объявляет — FString ParentActorString = (ParentActor ? FString::Printf(TEXT(" ParentActor=%s"), *ParentActor->GetName()) : TEXT(""));
65   Объявляет — FString SocketNameString = ((ParentActor && SocketName != NAME_None) ? FString::Printf(TEXT(" SocketName=%s"), *SocketName.ToString()) : TEXT(""));
68   Объявляет — FString GroupActor = (Actor->GroupActor ? FString::Printf(TEXT(" GroupActor=%s"), *Actor->GroupActor->GetName()) : TEXT(""));
71   Объявляет — FString GroupFolder = (Actor->GroupActor ? FString::Printf( TEXT(" GroupFolder=%s"), *Actor->GroupActor->GetFolderPath().ToString()) : TEXT(""));
75   Объявляет — FString ActorFolderPath = (Level->IsUsingActorFolders() ? FString::Printf( TEXT(" ActorFolderPath=%s"), *Actor->GetFolderPath().ToString()) : TEXT(""));
79   Вызывает Out.Logf(TEXT("%sBegin Actor Class=%s Name=%s Archetype=%s%s%s%s%s%s"), FCString::Spc(TextIndent), *Actor->GetClass()->GetPathName(), *Actor->GetName(), *FObjectPropertyBase::GetExportPath(Actor->GetArchetype(), nullptr, nullptr, (PortFlags | PPF_Delimited) & ~PPF_ExportsNotFullyQualified), *ParentActorString, *SocketNameString, *GroupActor, *GroupFolder, *ActorFolderPath)
86   Если (!(PortFlags & PPF_ForDiff))
89     Вызывает Out.Logf(TEXT(" ExportPath=%s"), *FObjectPropertyBase::GetExportPath(Actor, nullptr, nullptr, (PortFlags | PPF_Delimited) & ~PPF_ExportsNotFullyQualified))
92   Вызывает Out.Logf(LINE_TERMINATOR)
94   Записывает в ExportRootScope значение Actor
95   Вызывает ExportObjectInner(Context, Actor, Out, PortFlags)
96   Записывает в ExportRootScope значение nullptr
98   Вызывает Out.Logf(TEXT("%sEnd Actor\r\n"), FCString::Spc(TextIndent))
99   Вызывает Actor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepWorldTransform, SocketName)
102   Вызывает UBlueprintGeneratedClass::BindDynamicDelegates(Actor->GetClass(), Actor)
105 Возвращает false
```

<a id="sym-1126556"></a>

## FActorElementEditorPasteImporter::Import

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorCopyAndPaste.cpp, строка 108 · function

```
void FActorElementEditorPasteImporter::Import(FContext & InContext)
```

AST · строки 108–178

```
110 Записывает в Context значение InContext
111 Объявляет — FStringView InText = Context.Text;
113 Если (!Context.World || InText.IsEmpty())
115   Завершает вызов без значения
119 Объявляет — const TCHAR* TextStart = InText.GetData();
120 Объявляет — const TCHAR** CurrentPos = &TextStart;
121 Объявляет — const TCHAR* EndPos = InText.GetData() + InText.Len();
122 Объявляет — FStringView Line;
124 Объявляет — FImportedActor* CurrentImportedActor = nullptr;
126 Объявляет — const TCHAR* StartOfCurrentActorInner = nullptr;
127 Объявляет — const TCHAR* EndOfPreviousLine = *CurrentPos;
129 Цикл с условием — while (*CurrentPos < EndPos && FParse::Line(CurrentPos, Line))
131   Объявляет — const TCHAR* LineStart = Line.GetData();
132   Объявляет — const TCHAR** LinePos = &LineStart;
133   Если (Line.GetData() + Line.Len() < EndPos)
135     Если (CurrentImportedActor)
137       Если (!StartOfCurrentActorInner)
139         Записывает в StartOfCurrentActorInner значение Line.GetData()
142       Если (GetEND(LinePos, TEXT("Actor")))
144         Записывает в CurrentImportedActor->InnerText значение FStringView(StartOfCurrentActorInner, uint32(EndOfPreviousLine - StartOfCurrentActorInner))
146         Записывает в CurrentImportedActor значение nullptr
147         Записывает в StartOfCurrentActorInner значение nullptr
150     Иначе
150       Если (GetBEGIN(LinePos, TEXT("Actor")))
152         Объявляет — UClass* ActorClass = nullptr;
153         Если (ParseObject<UClass>(*LinePos, TEXT("CLASS="), ActorClass, nullptr))
155           Записывает в CurrentImportedActor значение &(ImportedActors.AddDefaulted_GetRef())
156           Записывает в CurrentImportedActor->Class значение ActorClass
157           Вызывает FParse::Value(*LinePos, TEXT("Name="), CurrentImportedActor->Name)
158           Вызывает FParse::Value(*LinePos, TEXT("Archetype="), CurrentImportedActor->Archetype)
159           Вызывает FParse::Value(*LinePos, TEXT("ParentActor="), CurrentImportedActor->ParentActor)
160           Вызывает FParse::Value(*LinePos, TEXT("SocketName="), CurrentImportedActor->SocketNameString)
161           Вызывает FParse::Value(*LinePos, TEXT("GroupActor="), CurrentImportedActor->GroupActor)
162           Вызывает FParse::Value(*LinePos, TEXT("GroupFolder="), CurrentImportedActor->GroupFolder)
163           Вызывает FParse::Value(*LinePos, TEXT("ActorFolderPath="), CurrentImportedActor->ActorFolderPath)
164           Вызывает FParse::Value(*LinePos, TEXT("ExportPath="), CurrentImportedActor->ExportedActorFullName)
169   Записывает в EndOfPreviousLine значение Line.GetData() + Line.Len()
172 Если (CurrentImportedActor)
174   Вызывает ImportedActors.Pop()
177 Записывает в bPostImportProcessingNeeded значение true
```

<a id="sym-1126557"></a>

## FActorElementEditorPasteImporter::GetImportedElements

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorCopyAndPaste.cpp, строка 180 · function

```
TArray<FTypedElementHandle> FActorElementEditorPasteImporter::GetImportedElements()
```

AST · строки 180–210

```
182 Если (bPostImportProcessingNeeded)
184   Вызывает PostImportProcess()
186 Объявляет — TArray<FTypedElementHandle> Handles;
187 Вызывает Handles.Reserve(ImportedActors.Num())
189 Перебор — for (FImportedActor& ImportedActor : ImportedActors)
191   Объявляет — AActor* Actor = ImportedActor.ActorPtr;
192   Если (IsValid(Actor))
194     Если (FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
196       Вызывает Handles.Add(MoveTemp(Handle))
201 Перебор — for (TPair<FString, AGroupActor*>& GroupPair : NewGroups)
203   Если (FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorActorElementHandle(GroupPair.Value))
205     Вызывает Handles.Add(MoveTemp(Handle))
209 Возвращает Handles
```

<a id="sym-1126558"></a>

## FActorElementEditorPasteImporter::PostImportProcess

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorCopyAndPaste.cpp, строка 212 · function

```
void FActorElementEditorPasteImporter::PostImportProcess()
```

AST · строки 212–459

```
214 Объявляет — TMap<FSoftObjectPath, UObject*> InExportedPathToObjectCreated;
217 Объявляет — UWorld* World = Context.World;
218 Перебор — for (FImportedActor& ImportedActor : ImportedActors)
220   Объявляет — AActor* Found = nullptr;
221   Если (ImportedActor.Name != NAME_None)
224     Записывает в Found значение FindObjectFast<AActor>(World->GetCurrentLevel(), ImportedActor.Name)
228   Объявляет — bool bNeedGloballyUniqueName = (World->GetCurrentLevel()->IsUsingExternalActors() && CastChecked<AActor>( ImportedActor.Class->GetDefaultObject())->SupportsExternalPackaging()) || Found;
230   Объявляет — FName ActorUniqueName = FActorSpawnUtils::MakeUniqueActorName( World->GetCurrentLevel(), ImportedActor.Class, FActorSpawnUtils::GetBaseName(ImportedActor.Name), bNeedGloballyUniqueName);
235   Объявляет — AActor* Archetype = nullptr;
237   Объявляет — FString ObjectClass;
238   Объявляет — FString ObjectPath;
240   Если (FPackageName::ParseExportTextPath(ImportedActor.Archetype, &ObjectClass, &ObjectPath))
243     Объявляет — UClass* ArchetypeClass = UClass::TryFindTypeSlow<UClass>( ObjectClass, EFindFirstObjectOptions::EnsureIfAmbiguous);
245     Если (ArchetypeClass)
247       Если (ArchetypeClass->IsChildOf(AActor::StaticClass()))
250         Записывает в Archetype значение Cast<AActor>(StaticFindObject(ArchetypeClass, nullptr, *ObjectPath))
252       Иначе
254         Если (GWarn)
256           Вызывает GWarn->Logf(ELogVerbosity::Warning, TEXT( "Invalid archetype specified in subobject definition '%s': %s is not a child of Actor"), *(ImportedActor.Name.ToString()), *ObjectClass)
267   Если (FBlueprintEditorUtils::IsAnonymousBlueprintClass(ImportedActor.Class))
269     Объявляет — UBlueprint* NewBP = DuplicateObject(CastChecked<UBlueprint>(ImportedActor.Class->ClassGeneratedBy), World->GetCurrentLevel(), *FString::Printf(TEXT("%s_BPClass"), *ActorUniqueName.ToString()));
272     Если (NewBP)
274       Вызывает NewBP->ClearFlags(RF_Standalone)
276       Вызывает FKismetEditorUtilities::CompileBlueprint(NewBP, EBlueprintCompileOptions::SkipGarbageCollection)
278       Записывает в ImportedActor.Class значение NewBP->GeneratedClass
282       Записывает в Archetype значение nullptr
286   Если (FLevelUtils::IsLevelLocked(World->GetCurrentLevel()))
288     Если (GWarn)
291       Вызывает GWarn->Log(ELogVerbosity::Warning, TEXT( "Import actor: The requested operation could not be completed because the level is locked."))
295     Завершает вызов без значения
298   Объявляет — FActorSpawnParameters SpawnInfo;
299   Записывает в SpawnInfo.Name значение ActorUniqueName
300   Записывает в SpawnInfo.Template значение Archetype
301   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
302   Записывает в ImportedActor.ActorPtr значение World->SpawnActor(ImportedActor.Class, nullptr, nullptr, SpawnInfo)
305   Объявляет — const bool bIsMoveToStreamingLevel = false;
307   Если (ImportedActor.ActorPtr->ShouldImport(ImportedActor.InnerText, bIsMoveToStreamingLevel))
309     Если (!ImportedActor.ExportedActorFullName.IsEmpty())
311       Вызывает InExportedPathToObjectCreated.Add(ImportedActor.ExportedActorFullName, ImportedActor.ActorPtr)
314     Объявляет — EditorUtilities::FMultiStepsImportObjectParams Params;
315     Записывает в Params.DestData значение static_cast<uint8*>(static_cast<void*>(ImportedActor.ActorPtr))
316     Записывает в Params.SourceText значение ImportedActor.InnerText
317     Записывает в Params.ObjectStruct значение ImportedActor.ActorPtr->GetClass()
318     Записывает в Params.SubobjectRoot значение ImportedActor.ActorPtr
319     Записывает в Params.SubobjectOuter значение ImportedActor.ActorPtr
320     Записывает в Params.Warn значение GWarn
321     Записывает в Params.ObjectRemapper значение &InExportedPathToObjectCreated
323     Если (!EditorUtilities::ImportCreateObjectsStep(Params))
325       Вызывает ImportedActor.ActorPtr->Destroy()
326       Записывает в ImportedActor.ActorPtr значение nullptr
329   Иначе
331     Вызывает ImportedActor.ActorPtr->Destroy()
332     Записывает в ImportedActor.ActorPtr значение nullptr
338 Перебор — for (FImportedActor& ImportedActor : ImportedActors)
340   Если (!ImportedActor.ActorPtr)
342     Переходит к следующей итерации — continue;
345   Объявляет — TArray<UObject*> Objects;
346   Вызывает GetObjectsWithOuter(ImportedActor.ActorPtr, Objects)
348   Перебор — for (UObject* Object : Objects)
350     Если (IsValid(Object))
352       Вызывает Object->PreEditChange(nullptr)
357   Вызывает ImportedActor.ActorPtr->PreEditChange(nullptr)
359   Объявляет — EditorUtilities::FMultiStepsImportObjectParams Params;
360   Записывает в Params.DestData значение static_cast<uint8*>(static_cast<void*>(ImportedActor.ActorPtr))
361   Записывает в Params.SourceText значение ImportedActor.InnerText
362   Записывает в Params.ObjectStruct значение ImportedActor.ActorPtr->GetClass()
363   Записывает в Params.SubobjectRoot значение ImportedActor.ActorPtr
364   Записывает в Params.SubobjectOuter значение ImportedActor.ActorPtr
365   Записывает в Params.Warn значение GWarn
367   Записывает в Params.ObjectRemapper значение (&InExportedPathToObjectCreated)
369   Если (!EditorUtilities::ImportObjectsPropertiesStep(Params))
371     Вызывает ImportedActor.ActorPtr->Destroy()
372     Записывает в ImportedActor.ActorPtr значение nullptr
373     Переходит к следующей итерации — continue;
376   Если (!ImportedActor.ActorFolderPath.IsEmpty())
378     Вызывает ImportedActor.ActorPtr->SetFolderPath(*ImportedActor.ActorFolderPath)
381   Если (!ImportedActor.GroupActor.IsEmpty())
383     Если (AGroupActor** ActorGroup = NewGroups.Find(ImportedActor.GroupActor))
385       Вызывает (*ActorGroup)->Add(*ImportedActor.ActorPtr)
387     Иначе
389       Объявляет — AGroupActor* SpawnedGroupActor = ImportedActor.ActorPtr->GetWorld()->SpawnActor<AGroupActor>();
391       Если (!ImportedActor.GroupFolder.IsEmpty())
393         Вызывает SpawnedGroupActor->SetFolderPath(*ImportedActor.GroupFolder)
396       Вызывает SpawnedGroupActor->Add(*ImportedActor.ActorPtr)
397       Вызывает NewGroups.Add(ImportedActor.GroupActor, SpawnedGroupActor)
398       Вызывает FActorLabelUtilities::SetActorLabelUnique(SpawnedGroupActor, ImportedActor.GroupActor)
401   Вызывает NameToImportedActors.Add(ImportedActor.Name, ImportedActor.ActorPtr)
407 Перебор — for (FImportedActor& ImportedActor : ImportedActors)
409   Объявляет — AActor* Actor = ImportedActor.ActorPtr;
410   Если (IsValid(Actor))
412     Объявляет — TArray<UObject*> Objects;
413     Вызывает GetObjectsWithOuter(Actor, Objects)
415     Перебор — for (UObject* Object : Objects)
417       Если (IsValid(Object))
419         Вызывает Object->PostEditImport()
420         Вызывает Object->PostEditChange()
425     Вызывает Actor->PostEditImport()
428     Вызывает Actor->PostEditChange()
433 Перебор — for (FImportedActor& ImportedActor : ImportedActors)
435   Если (ImportedActor.ActorPtr)
438     Если (AActor** Parent = NameToImportedActors.Find(ImportedActor.ParentActor))
440       Вызывает GEditor->ParentActors(*Parent, ImportedActor.ActorPtr, ImportedActor.SocketNameString)
443     Иначе
443       Если (AActor* ParentActor = FindObject<AActor>( ImportedActor.ActorPtr->GetWorld()->GetCurrentLevel(), *ImportedActor.ParentActor.ToString() ))
445         Вызывает GEditor->ParentActors(ParentActor, ImportedActor.ActorPtr, ImportedActor.SocketNameString)
450 Перебор — for (TPair<FString, AGroupActor*>& GroupPair : NewGroups)
452   Вызывает GroupPair.Value->CenterGroupLocation()
453   Вызывает GroupPair.Value->Lock()
456 Вызывает NameToImportedActors.Empty()
457 Вызывает NewGroups.Empty()
```

<a id="sym-1126559"></a>

## FActorElementTransactedElement::CloneImpl

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 26 · function

```
TUniquePtr<ITypedElementTransactedElement> FActorElementTransactedElement::CloneImpl() const
```

AST · строки 26–29

```
28 Возвращает MakeUnique<FActorElementTransactedElement>(*this)
```

<a id="sym-1126560"></a>

## FActorElementTransactedElement::GetElementImpl

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 31 · function

```
FTypedElementHandle FActorElementTransactedElement::GetElementImpl() const
```

AST · строки 31–37

```
33 Объявляет — const AActor* Actor = ActorPtr.Get(/*bEvenIfPendingKill*/true);
34 Возвращает Actor ? UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor) : FTypedElementHandle()
```

<a id="sym-1126561"></a>

## FActorElementTransactedElement::SetElementImpl

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 39 · function

```
void FActorElementTransactedElement::SetElementImpl(const FTypedElementHandle & InElementHandle)
```

AST · строки 39–47

```
41 Объявляет — AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
42 Если (!Actor)
44   Вызывает UE_LOGF(LogTemp, Warning, "FActorElementTransactedElement::SetElementImpl: Failed to resolve actor from element handle")
46 Записывает в ActorPtr значение Actor
```

<a id="sym-1126562"></a>

## FActorElementTransactedElement::SerializeImpl

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 49 · function

```
void FActorElementTransactedElement::SerializeImpl(FArchive & InArchive)
```

AST · строки 49–52

```
51 Операция — InArchive << ActorPtr
```

<a id="sym-1126563"></a>

## UActorElementEditorSelectionInterface::SelectElement

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 57 · function

```
bool UActorElementEditorSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 57–76

```
59 Объявляет — using namespace UE::Editor::DataStorage;
61 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
63 Если (const ICompatibilityProvider* Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
65   Объявляет — RowHandle Row = Compatibility->FindRowWithCompatibleObject(Actor);
66   Если (Row != InvalidRowHandle)
68     Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
70       Вызывает DataStorage->AddColumn(Row, FTypedElementSelectionColumn{ .SelectionSet = InSelectionOptions.GetNameForTEDSIntegration() })
75 Возвращает Super::SelectElement(InElementHandle, InSelectionSet, InSelectionOptions)
```

<a id="sym-1126564"></a>

## UActorElementEditorSelectionInterface::DeselectElement

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 78 · function

```
bool UActorElementEditorSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 78–96

```
80 Объявляет — using namespace UE::Editor::DataStorage;
82 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
83 Если (const ICompatibilityProvider* Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
85   Объявляет — RowHandle Row = Compatibility->FindRowWithCompatibleObject(Actor);
86   Если (Row != InvalidRowHandle)
88     Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
90       Вызывает DataStorage->RemoveColumn(Row, FTypedElementSelectionColumn::StaticStruct())
95 Возвращает Super::DeselectElement(InElementHandle, InSelectionSet, InSelectionOptions)
```

<a id="sym-1126565"></a>

## UActorElementEditorSelectionInterface::IsElementSelected

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 98 · function

```
bool UActorElementEditorSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & SelectionSetPtr,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

AST · строки 98–102

```
100 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
101 Возвращает SelectionSetPtr && Actor && IsActorSelected(Actor, SelectionSetPtr.ToSharedRef(), InSelectionOptions)
```

<a id="sym-1126566"></a>

## UActorElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 104 · function

```
bool UActorElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

AST · строки 104–108

```
106 Объявляет — const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
107 Возвращает Actor && UObjectElementEditorSelectionInterface::ShouldObjectPreventTransactions(Actor)
```

<a id="sym-1126567"></a>

## UActorElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 110 · function

```
TUniquePtr<ITypedElementTransactedElement> UActorElementEditorSelectionInterface::CreateTransactedElementImpl()
```

AST · строки 110–113

```
112 Возвращает MakeUnique<FActorElementTransactedElement>()
```

<a id="sym-1126568"></a>

## UActorElementEditorSelectionInterface::IsActorSelected

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorSelectionInterface.cpp, строка 115 · function

```
bool UActorElementEditorSelectionInterface::IsActorSelected(const AActor * InActor,FTypedElementListConstRef InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

AST · строки 115–142

```
117 Если (InSelectionSet->Num() == 0)
119   Возвращает false
122 Если (FTypedElementHandle ActorElement = UEngineElementsLibrary::AcquireEditorActorElementHandle(InActor, /*bAllowCreate*/false))
124   Если (InSelectionSet->Contains(ActorElement))
126     Возвращает true
130 Если (InSelectionOptions.AllowIndirect())
132   Если (const AActor* RootSelectionActor = InActor->GetRootSelectionParent())
134     Если (FTypedElementHandle RootSelectionElement = UEngineElementsLibrary::AcquireEditorActorElementHandle(RootSelectionActor, /*bAllowCreate*/false))
136       Возвращает InSelectionSet->Contains(RootSelectionElement)
141 Возвращает false
```

<a id="sym-1126569"></a>

## FActorElementEditorViewportInteractionCustomization::GizmoManipulationStarted

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorViewportInteractionCustomization.cpp, строка 18 · function

```
void FActorElementEditorViewportInteractionCustomization::GizmoManipulationStarted(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 18–54

```
22 Объявляет — AActor* RootActor = ActorElementDataUtil::GetActorFromHandle(InElementWorldHandle);
23 Если (!RootActor)
25   Вызывает UE_LOGF(LogTemp, Warning, "FActorElementEditorViewportInteractionCustomization::GizmoManipulationStarted: Failed to resolve actor from element handle")
26   Завершает вызов без значения
29 Вызывает FTypedElementViewportInteractionCustomization::GizmoManipulationStarted(InElementWorldHandle, InWidgetMode)
31 Объявляет — TArray<AActor*> AffectedActors;
32 Вызывает AffectedActors.Add(RootActor)
35 Вызывает RootActor->GetAttachedActors(AffectedActors, /*bResetArray*/ false, /*bRecursivelyIncludeAttachedActors*/ true )
37 Если (GEditor->IsDeltaModificationEnabled())
39   Перебор — for (AActor* Actor : AffectedActors)
41     Вызывает Actor->Modify()
45 Если (!GIsDemoMode)
47   Перебор — for (AActor* Actor : AffectedActors)
50     Объявляет — constexpr bool bTranslationOnly = false;
51     Вызывает Actor->InvalidateLightingCacheDetailed(bTranslationOnly)
```

<a id="sym-1126570"></a>

## FActorElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorViewportInteractionCustomization.cpp, строка 56 · function

```
void FActorElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,const EAxisList::Type InDragAxis,const FInputDeviceState & InInputState,const FTransform & InDeltaTransform,const FVector & InPivotLocation)
```

AST · строки 56–206

```
58 Объявляет — AActor* RootActor = ActorElementDataUtil::GetActorFromHandle(InElementWorldHandle);
59 Если (!RootActor)
61   Вызывает UE_LOGF(LogTemp, Warning, "FActorElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate: Failed to resolve actor from element handle")
62   Завершает вызов без значения
65 Объявляет — TArray<AActor*> AffectedActors;
66 Вызывает AffectedActors.Add(RootActor)
69 Вызывает RootActor->GetAttachedActors(AffectedActors, /*bResetArray*/ false, /*bRecursivelyIncludeAttachedActors*/ true )
71 Объявляет — const FVector DeltaTranslation = InDeltaTransform.GetTranslation();
72 Объявляет — const FRotator DeltaRotation = InDeltaTransform.Rotator();
73 Объявляет — const FVector DeltaScale3D = InDeltaTransform.GetScale3D();
75 Объявляет — const bool bIsSimulatingInEditor = GEditor->IsSimulatingInEditor();
77 Объявляет — FNavigationLockContext LockNavigationUpdates(RootActor->GetWorld(), ENavigationLockReason::ContinuousEditorMove);
82 Объявляет — const bool bRotatingActor = !DeltaRotation.IsZero();
83 Если (bRotatingActor)
85   Если (USceneComponent* RootComponent = RootActor->GetRootComponent())
87     Объявляет — const FRotator OriginalRotation = RootActor->GetRootComponent()->GetComponentRotation();
89     Объявляет — auto ShouldApplyDeltaDirectly = [ToolkitHostPtr = GetToolkitHost()]() { if (ToolkitHostPtr) { const FEditorModeTools& ModeManager = ToolkitHostPtr->GetEditorModeManager(); return ModeManager.GetRotationContext().bUseExplicitRotator; } return false; };
99     Если (ShouldApplyDeltaDirectly())
101       Объявляет — const FRotator RelativeRot = RootComponent->GetRelativeRotation();
102       Вызывает RootComponent->SetRelativeRotationExact(RelativeRot + DeltaRotation)
104     Иначе
106       Вызывает RootActor->EditorApplyRotation(DeltaRotation, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown)
110     Объявляет — UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(RootComponent);
111     Если (bIsSimulatingInEditor && GIsPlayInEditorWorld && RootPrimitiveComponent)
113       Объявляет — FRotator ActorRotWind, ActorRotRem;
114       Вызывает OriginalRotation.GetWindingAndRemainder(ActorRotWind, ActorRotRem)
116       Объявляет — const FQuat ActorQ = ActorRotRem.Quaternion();
117       Объявляет — const FQuat DeltaQ = DeltaRotation.Quaternion();
118       Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
120       Объявляет — const FRotator NewActorRotRem = FRotator(ResultQ);
121       Объявляет — FRotator DeltaRot = NewActorRotRem - ActorRotRem;
122       Вызывает DeltaRot.Normalize()
125       Вызывает RootPrimitiveComponent->SetWorldRotation(OriginalRotation + DeltaRot)
129   Объявляет — FVector NewActorLocation = RootActor->GetActorLocation();
130   Обновляет NewActorLocation операцией -= с InPivotLocation
131   Записывает в NewActorLocation значение FRotationMatrix(DeltaRotation).TransformPosition(NewActorLocation)
132   Обновляет NewActorLocation операцией += с InPivotLocation
133   Обновляет NewActorLocation операцией -= с RootActor->GetActorLocation()
134   Вызывает RootActor->EditorApplyTranslation(NewActorLocation, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown)
139 Если (RootActor->GetRootComponent())
141   Объявляет — const FVector OriginalLocation = RootActor->GetRootComponent()->GetComponentLocation();
143   Вызывает RootActor->EditorApplyTranslation(DeltaTranslation, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown)
146   Объявляет — UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(RootActor->GetRootComponent());
147   Если (bIsSimulatingInEditor && GIsPlayInEditorWorld && RootPrimitiveComponent)
150     Вызывает RootPrimitiveComponent->SetWorldLocation(OriginalLocation + DeltaTranslation)
156 Объявляет — const bool bScalingActor = !DeltaScale3D.IsNearlyZero(0.000001f);
157 Если (bScalingActor)
159   Объявляет — FVector ModifiedScale = DeltaScale3D;
162   Если (GEditor->UsePercentageBasedScaling())
165     Объявляет — const FBox BoundingBox = RootActor->GetComponentsBoundingBox(true);
166     Объявляет — const FVector BoundsExtents = BoundingBox.GetExtent();
169     Объявляет — const float MinThreshold = 1.0f;
171     Цикл — for (int32 Idx = 0; Idx < 3; Idx++)
173       Если ((FMath::Pow(BoundsExtents[Idx], 2)) > BIG_NUMBER)
175         Записывает в ModifiedScale[Idx] значение 0.0f
177       Иначе
177         Если (SMALL_NUMBER < BoundsExtents[Idx])
179           Объявляет — const bool bBelowAllowableScaleThreshold = ((DeltaScale3D[Idx] + 1.0f) * BoundsExtents[Idx]) < MinThreshold;
181           Если (bBelowAllowableScaleThreshold)
183             Записывает в ModifiedScale[Idx] значение (MinThreshold / BoundsExtents[Idx]) - 1.0f
191   Записывает в AActor::bUsePercentageBasedScaling значение GEditor->UsePercentageBasedScaling()
193   Вызывает RootActor->EditorApplyScale( ModifiedScale, &InPivotLocation, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown )
202 Перебор — for (AActor* Actor : AffectedActors)
204   Вызывает Actor->PostEditMove(false)
```

<a id="sym-1126571"></a>

## FActorElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate::__anon6263168c0102

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorViewportInteractionCustomization.cpp, строка 90 · function

```
FActorElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate::__anon6263168c0102()
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — [ToolkitHostPtr = GetToolkitHost()]
91 Если (ToolkitHostPtr)
93   Объявляет — const FEditorModeTools& ModeManager = ToolkitHostPtr->GetEditorModeManager();
94   Возвращает ModeManager.GetRotationContext().bUseExplicitRotator
96 Возвращает false
```

<a id="sym-1126572"></a>

## FActorElementEditorViewportInteractionCustomization::GizmoManipulationStopped

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorViewportInteractionCustomization.cpp, строка 208 · function

```
void FActorElementEditorViewportInteractionCustomization::GizmoManipulationStopped(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,const ETypedElementViewportInteractionGizmoManipulationType InManipulationType)
```

AST · строки 208–235

```
213 Вызывает FTypedElementViewportInteractionCustomization::GizmoManipulationStopped( InElementWorldHandle, InWidgetMode, InManipulationType)
216 Объявляет — AActor* RootActor = ActorElementDataUtil::GetActorFromHandle(InElementWorldHandle);
217 Если (!RootActor)
219   Вызывает UE_LOGF(LogTemp, Warning, "FActorElementEditorViewportInteractionCustomization::GizmoManipulationStopped: Failed to resolve actor from element handle")
220   Завершает вызов без значения
223 Объявляет — TArray<AActor*> AffectedActors;
224 Вызывает AffectedActors.Add(RootActor)
227 Вызывает RootActor->GetAttachedActors(AffectedActors, /*bResetArray*/ false, /*bRecursivelyIncludeAttachedActors*/ true )
229 Вызывает InElementWorldHandle.NotifyMovementEnded()
231 Перебор — for (AActor* Actor : AffectedActors)
233   Вызывает Actor->MarkPackageDirty()
```

<a id="sym-1126573"></a>

## FActorElementEditorViewportInteractionCustomization::MirrorElement

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorViewportInteractionCustomization.cpp, строка 237 · function

```
void FActorElementEditorViewportInteractionCustomization::MirrorElement(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const FVector & InMirrorScale,const FVector & InPivotLocation)
```

AST · строки 237–261

```
239 Объявляет — AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementWorldHandle);
240 Если (!Actor)
242   Вызывает UE_LOGF(LogTemp, Warning, "FActorElementEditorViewportInteractionCustomization::MirrorElement: Failed to resolve actor from element handle")
243   Завершает вызов без значения
246 Вызывает Actor->Modify()
247 Вызывает Actor->EditorApplyMirror(InMirrorScale, InPivotLocation)
249 Если (ABrush* Brush = Cast<ABrush>(Actor))
251   Если (UBrushComponent* BrushComponent = Brush->GetBrushComponent())
253     Вызывает BrushComponent->RequestUpdateBrushCollision()
257 Вызывает Actor->InvalidateLightingCache()
258 Вызывает Actor->PostEditMove(true)
260 Вызывает Actor->MarkPackageDirty()
```

<a id="sym-1126574"></a>

## FActorElementEditorViewportInteractionCustomization::GetFocusBounds

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorViewportInteractionCustomization.cpp, строка 263 · function

```
bool FActorElementEditorViewportInteractionCustomization::GetFocusBounds(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,FBoxSphereBounds & OutBounds)
```

AST · строки 263–359

```
265 Объявляет — AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementWorldHandle);
266 Если (!Actor)
268   Возвращает false
272 Если (ADocumentationActor* DocActor = Cast<ADocumentationActor>(Actor))
274   Вызывает DocActor->OpenDocumentLink()
278 Объявляет — FBox BoundingBox(ForceInit);
280 Объявляет — const bool bActorIsEmitter = (Cast<AEmitter>(Actor) != nullptr);
282 Если (bActorIsEmitter && GEditor && GEditor->bCustomCameraAlignEmitter)
284   Объявляет — const float CustomCameraAlignEmitterDistance = GEditor->CustomCameraAlignEmitterDistance;
285   Объявляет — const FVector DefaultExtent(CustomCameraAlignEmitterDistance, CustomCameraAlignEmitterDistance, CustomCameraAlignEmitterDistance);
287   Объявляет — const FBox DefaultSizeBox(Actor->GetActorLocation() - DefaultExtent, Actor->GetActorLocation() + DefaultExtent);
288   Обновляет BoundingBox операцией += с DefaultSizeBox
290 Иначе
290   Если (USceneComponent* RootComponent = Actor->GetRootComponent())
292     Объявляет — TSet<AActor*> Actors;
293     Вызывает Actor->EditorGetUnderlyingActors(Actors)
294     Вызывает Actors.Add(Actor)
295     Объявляет — TSet<USceneComponent*> AllSceneComponents;
297     Перебор — for (AActor* CurrentActor : Actors)
299       Если (USceneComponent* CurrentRootComponent = CurrentActor->GetRootComponent())
301         Объявляет — bool bIsAlreadyInSet = false;
302         Вызывает AllSceneComponents.Add(CurrentRootComponent, &bIsAlreadyInSet)
303         Если (!bIsAlreadyInSet)
305           Объявляет — TArray<USceneComponent*> SceneComponents;
306           Вызывает CurrentRootComponent->GetChildrenComponents(true, SceneComponents)
307           Вызывает AllSceneComponents.Append(SceneComponents)
312     Объявляет — bool bHasAtLeastOnePrimitiveComponent = false;
313     Перебор — for (USceneComponent* SceneComponent : AllSceneComponents)
315       Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(SceneComponent);
317       Если (PrimitiveComponent && PrimitiveComponent->IsRegistered())
320         Объявляет — const bool bIgnore = AllSceneComponents.Num() > 1 && PrimitiveComponent->GetIgnoreBoundsForEditorFocus();
322         Если (!bIgnore)
327           Ветка препроцессора — #if WITH_EDITORONLY_DATA
328             Объявляет — const USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(PrimitiveComponent);
329             Если (SkinnedMeshComponent && SkinnedMeshComponent->HasMeshDeformer())
331               Записывает в bHasAtLeastOnePrimitiveComponent значение true
332               Переходит к следующей итерации — continue;
335           Объявляет — FBox LocalBox(ForceInit);
336           Если (GLevelEditorModeTools().ComputeBoundingBoxForViewportFocus(Actor, PrimitiveComponent, LocalBox))
338             Обновляет BoundingBox операцией += с LocalBox
340           Иначе
342             Обновляет BoundingBox операцией += с PrimitiveComponent->Bounds.GetBox()
345           Записывает в bHasAtLeastOnePrimitiveComponent значение true
350     Если (!bHasAtLeastOnePrimitiveComponent)
352       Обновляет BoundingBox операцией += с RootComponent->GetComponentLocation()
357 Записывает в OutBounds значение BoundingBox
358 Возвращает static_cast<bool>(BoundingBox.IsValid)
```

<a id="sym-1126575"></a>

## FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorViewportInteractionCustomization.cpp, строка 361 · function

```
void FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor(AActor * InActor,const bool InIsDelta,const FVector * InDeltaTranslationPtr,const FRotator * InDeltaRotationPtr,const FVector * InDeltaScalePtr,const FVector & InPivotLocation,const FInputDeviceState & InInputState)
```

AST · строки 361–545

```
363 Объявляет — const bool bIsSimulatingInEditor = GEditor->IsSimulatingInEditor();
365 Объявляет — TArray<AActor*> AffectedActors;
366 Вызывает AffectedActors.Add(InActor)
369 Вызывает InActor->GetAttachedActors(AffectedActors, /*bResetArray*/ false, /*bRecursivelyIncludeAttachedActors*/ true )
371 Если (GEditor->IsDeltaModificationEnabled())
373   Перебор — for (AActor* Actor : AffectedActors)
375     Вызывает Actor->Modify()
379 Объявляет — FNavigationLockContext LockNavigationUpdates(InActor->GetWorld(), ENavigationLockReason::ContinuousEditorMove);
381 Объявляет — bool bTranslationOnly = true;
388 Если (InDeltaRotationPtr)
390   Объявляет — const FRotator& InDeltaRot = *InDeltaRotationPtr;
391   Объявляет — const bool bRotatingActor = !InIsDelta || !InDeltaRot.IsZero();
392   Если (bRotatingActor)
394     Записывает в bTranslationOnly значение false
396     Если (InIsDelta)
398       Если (InActor->GetRootComponent())
400         Объявляет — const FRotator OriginalRotation = InActor->GetRootComponent()->GetComponentRotation();
402         Вызывает InActor->EditorApplyRotation(InDeltaRot, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown)
405         Объявляет — UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(InActor->GetRootComponent());
406         Если (bIsSimulatingInEditor && GIsPlayInEditorWorld && RootPrimitiveComponent)
408           Объявляет — FRotator ActorRotWind, ActorRotRem;
409           Вызывает OriginalRotation.GetWindingAndRemainder(ActorRotWind, ActorRotRem)
411           Объявляет — const FQuat ActorQ = ActorRotRem.Quaternion();
412           Объявляет — const FQuat DeltaQ = InDeltaRot.Quaternion();
413           Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
415           Объявляет — const FRotator NewActorRotRem = FRotator(ResultQ);
416           Объявляет — FRotator DeltaRot = NewActorRotRem - ActorRotRem;
417           Вызывает DeltaRot.Normalize()
420           Вызывает RootPrimitiveComponent->SetWorldRotation(OriginalRotation + DeltaRot)
424       Объявляет — FVector NewActorLocation = InActor->GetActorLocation();
425       Обновляет NewActorLocation операцией -= с InPivotLocation
426       Записывает в NewActorLocation значение FRotationMatrix(InDeltaRot).TransformPosition(NewActorLocation)
427       Обновляет NewActorLocation операцией += с InPivotLocation
428       Обновляет NewActorLocation операцией -= с InActor->GetActorLocation()
429       Вызывает InActor->EditorApplyTranslation(NewActorLocation, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown)
431     Иначе
433       Вызывает InActor->SetActorRotation(InDeltaRot)
440 Если (InDeltaTranslationPtr)
442   Если (InIsDelta)
444     Если (InActor->GetRootComponent())
446       Объявляет — const FVector OriginalLocation = InActor->GetRootComponent()->GetComponentLocation();
448       Вызывает InActor->EditorApplyTranslation(*InDeltaTranslationPtr, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown)
451       Объявляет — UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(InActor->GetRootComponent());
452       Если (bIsSimulatingInEditor && GIsPlayInEditorWorld && RootPrimitiveComponent)
455         Вызывает RootPrimitiveComponent->SetWorldLocation(OriginalLocation + *InDeltaTranslationPtr)
459   Иначе
461     Вызывает InActor->SetActorLocation(*InDeltaTranslationPtr, false)
467 Если (InDeltaScalePtr)
469   Объявляет — const FVector& InDeltaScale = *InDeltaScalePtr;
470   Объявляет — const bool bScalingActor = !InIsDelta || !InDeltaScale.IsNearlyZero(0.000001f);
471   Если (bScalingActor)
473     Записывает в bTranslationOnly значение false
475     Объявляет — FVector ModifiedScale = InDeltaScale;
478     Если (GEditor->UsePercentageBasedScaling())
481       Объявляет — const FBox BoundingBox = InActor->GetComponentsBoundingBox(true);
482       Объявляет — const FVector BoundsExtents = BoundingBox.GetExtent();
485       Объявляет — const float MinThreshold = 1.0f;
487       Цикл — for (int32 Idx = 0; Idx < 3; Idx++)
489         Если ((FMath::Pow(BoundsExtents[Idx], 2)) > BIG_NUMBER)
491           Записывает в ModifiedScale[Idx] значение 0.0f
493         Иначе
493           Если (SMALL_NUMBER < BoundsExtents[Idx])
495             Объявляет — const bool bBelowAllowableScaleThreshold = ((InDeltaScale[Idx] + 1.0f) * BoundsExtents[Idx]) < MinThreshold;
497             Если (bBelowAllowableScaleThreshold)
499               Записывает в ModifiedScale[Idx] значение (MinThreshold / BoundsExtents[Idx]) - 1.0f
505     Если (InIsDelta)
509       Записывает в AActor::bUsePercentageBasedScaling значение GEditor->UsePercentageBasedScaling()
511       Вызывает InActor->EditorApplyScale( ModifiedScale, &InPivotLocation, InInputState.bAltKeyDown, InInputState.bShiftKeyDown, InInputState.bCtrlKeyDown )
520     Иначе
520       Если (InActor->GetRootComponent())
522         Вызывает InActor->GetRootComponent()->SetRelativeScale3D(InDeltaScale)
528 Перебор — for (AActor* Actor : AffectedActors)
530   Вызывает Actor->MarkPackageDirty()
533 Если (!GIsDemoMode)
535   Перебор — for (AActor* Actor : AffectedActors)
537     Вызывает Actor->InvalidateLightingCacheDetailed(bTranslationOnly)
541 Перебор — for (AActor* Actor : AffectedActors)
543   Вызывает Actor->PostEditMove(false)
```

<a id="sym-1126576"></a>

## UActorElementEditorWorldInterface::GetPivotOffset

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 26 · function

```
bool UActorElementEditorWorldInterface::GetPivotOffset(const FTypedElementHandle & InElementHandle,FVector & OutPivotOffset)
```

AST · строки 26–35

```
28 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
30   Записывает в OutPivotOffset значение Actor->GetPivotOffset()
31   Возвращает true
34 Возвращает false
```

<a id="sym-1126577"></a>

## UActorElementEditorWorldInterface::SetPivotOffset

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 37 · function

```
bool UActorElementEditorWorldInterface::SetPivotOffset(const FTypedElementHandle & InElementHandle,const FVector & InPivotOffset)
```

AST · строки 37–48

```
39 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
41   Вызывает Actor->Modify()
42   Вызывает Actor->SetPivotOffset(InPivotOffset)
43   Вызывает Actor->PostEditMove(true)
44   Возвращает true
47 Возвращает false
```

<a id="sym-1126578"></a>

## UActorElementEditorWorldInterface::NotifyMovementStarted

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 50 · function

```
void UActorElementEditorWorldInterface::NotifyMovementStarted(const FTypedElementHandle & InElementHandle)
```

AST · строки 50–56

```
52 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
54   Вызывает GEditor->BroadcastBeginObjectMovement(*Actor)
```

<a id="sym-1126579"></a>

## UActorElementEditorWorldInterface::NotifyMovementOngoing

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 58 · function

```
void UActorElementEditorWorldInterface::NotifyMovementOngoing(const FTypedElementHandle & InElementHandle)
```

AST · строки 58–64

```
60 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
62   Вызывает Actor->PostEditMove(false)
```

<a id="sym-1126580"></a>

## UActorElementEditorWorldInterface::NotifyMovementEnded

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 66 · function

```
void UActorElementEditorWorldInterface::NotifyMovementEnded(const FTypedElementHandle & InElementHandle)
```

AST · строки 66–77

```
68 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
70   Вызывает GEditor->BroadcastEndObjectMovement(*Actor)
71   Вызывает Actor->PostEditMove(true)
73   Вызывает Actor->InvalidateLightingCache()
74   Вызывает Actor->UpdateComponentTransforms()
75   Вызывает Actor->MarkPackageDirty()
```

<a id="sym-1126581"></a>

## UActorElementEditorWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 79 · function

```
bool UActorElementEditorWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 79–83

```
81 Объявляет — AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
82 Возвращает Actor && (GUnrealEd->CanDeleteActor(Actor) || Actor->bIsEditorPreviewActor)
```

<a id="sym-1126582"></a>

## UActorElementEditorWorldInterface::DeleteElements

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 85 · function

```
bool UActorElementEditorWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 85–90

```
87 Объявляет — const TArray<AActor*> ActorsToDelete = ActorElementDataUtil::GetActorsFromHandles(InElementHandles);
88 Возвращает ActorsToDelete.Num() > 0 && GUnrealEd->DeleteActors(ActorsToDelete, InWorld, InSelectionSet, InDeletionOptions.VerifyDeletionCanHappen(), InDeletionOptions.WarnAboutReferences(), InDeletionOptions.WarnAboutSoftReferences())
```

<a id="sym-1126583"></a>

## UActorElementEditorWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 92 · function

```
bool UActorElementEditorWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 92–112

```
94 Объявляет — AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
96 Если (!UE::ActorElementEditorWorldInterface::Local::bEnableTemporaryActorCopy)
98   Если (Actor && Actor->GetLevel())
100     Если (UWorld* ActorWorld = Actor->GetLevel()->GetWorld())
104       Если (ActorWorld->WorldType == EWorldType::PIE && !GEditor->ObjectsThatExistInEditorWorld.Get(Actor))
106         Возвращает false
111 Возвращает Actor != nullptr
```

<a id="sym-1126584"></a>

## UActorElementEditorWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 114 · function

```
void UActorElementEditorWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

AST · строки 114–152

```
116 Объявляет — const TArray<AActor*> ActorsToDuplicate = ActorElementDataUtil::GetActorsFromHandles(InElementHandles);
118 Если (ActorsToDuplicate.Num() > 0)
120   Вызывает FEditorDelegates::OnDuplicateActorsBegin.Broadcast()
122   Объявляет — TArray<AActor*> NewActors;
123   Вызывает ABrush::SetSuppressBSPRegeneration(true)
124   Объявляет — ULevel* Level = InWorld->GetCurrentLevel();
125   Объявляет — TGuardValue DisablePrompt(Level->bPromptWhenAddingToLevelOutsideBounds, false);
126   Вызывает GUnrealEd->DuplicateActors(ActorsToDuplicate, NewActors, Level, InLocationOffset)
127   Вызывает ABrush::SetSuppressBSPRegeneration(false)
129   Вызывает FEditorDelegates::OnDuplicateActorsEnd.Broadcast()
131   Объявляет — bool bRebuildBSP = false;
132   Вызывает OutNewElements.Reserve(OutNewElements.Num() + NewActors.Num())
133   Перебор — for (AActor* NewActor : NewActors)
136     Если (!bRebuildBSP)
138       Если (ABrush* Brush = Cast<ABrush>(NewActor))
140         Записывает в bRebuildBSP значение Brush->IsStaticBrush()
144     Вызывает OutNewElements.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(NewActor))
147   Если (bRebuildBSP)
149     Вызывает GEditor->RebuildAlteredBSP()
```

<a id="sym-1126585"></a>

## UActorElementEditorWorldInterface::CanCopyElement

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 154 · function

```
bool UActorElementEditorWorldInterface::CanCopyElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 154–174

```
156 Если (!UE::ActorElementEditorWorldInterface::Local::bEnableTemporaryActorCopy)
158   Объявляет — AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle);
159   Если (Actor && Actor->GetLevel())
161     Если (UWorld* ActorWorld = Actor->GetLevel()->GetWorld())
165       Если (ActorWorld->WorldType == EWorldType::PIE && !GEditor->ObjectsThatExistInEditorWorld.Get(Actor))
167         Возвращает false
173 Возвращает true
```

<a id="sym-1126586"></a>

## UActorElementEditorWorldInterface::CopyElements

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 176 · function

```
void UActorElementEditorWorldInterface::CopyElements(TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

AST · строки 176–190

```
178 Объявляет — TArray<AActor*> Actors = ActorElementDataUtil::GetActorsFromHandles(InElementHandles);
180 Если (Actors.IsEmpty())
182   Завершает вызов без значения
185 Объявляет — UActorElementsCopy* ActorElementsCopy = NewObject<UActorElementsCopy>();
186 Записывает в ActorElementsCopy->ActorsToCopy значение Actors
188 Объявляет — constexpr int32 Indent = 3;
189 Вызывает UExporter::ExportToOutputDevice(nullptr, ActorElementsCopy, nullptr, Out, TEXT("copy"), Indent, PPF_DeepCompareInstances | PPF_ExportsNotFullyQualified)
```

<a id="sym-1126587"></a>

## UActorElementEditorWorldInterface::GetPasteImporter

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 192 · function

```
TSharedPtr<FWorldElementPasteImporter> UActorElementEditorWorldInterface::GetPasteImporter()
```

AST · строки 192–195

```
194 Возвращает MakeShared<FActorElementEditorPasteImporter>()
```

<a id="sym-1126588"></a>

## UActorElementEditorWorldInterface::IsElementInConvexVolume

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 197 · function

```
bool UActorElementEditorWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement)
```

AST · строки 197–233

```
199 Если (TTypedElement<ITypedElementHierarchyInterface> HierarchyElement = GetRegistry().GetElement<ITypedElementHierarchyInterface>(Handle))
201   Объявляет — TArray<FTypedElementHandle> ChildElementHandles;
202   Вызывает HierarchyElement.GetChildElements(ChildElementHandles)
204   Если (ChildElementHandles.IsEmpty())
206     Возвращает false
208   Перебор — for (const FTypedElementHandle& ChildHandle : ChildElementHandles)
210     Если (TTypedElement<ITypedElementWorldInterface> ChildWorldElement = GetRegistry().GetElement<ITypedElementWorldInterface>(ChildHandle))
212       Если (ChildWorldElement.IsElementInConvexVolume(InVolume, bMustEncompassEntireElement))
214         Если (!bMustEncompassEntireElement)
216           Возвращает true
219       Иначе
219         Если (bMustEncompassEntireElement)
221           Возвращает false
226 Иначе
229   Вызывает checkNoEntry()
232 Возвращает bMustEncompassEntireElement
```

<a id="sym-1126589"></a>

## UActorElementEditorWorldInterface::IsElementInBox

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 235 · function

```
bool UActorElementEditorWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement)
```

AST · строки 235–271

```
237 Если (TTypedElement<ITypedElementHierarchyInterface> HierarchyElement = GetRegistry().GetElement<ITypedElementHierarchyInterface>(Handle))
239   Объявляет — TArray<FTypedElementHandle> ChildElementHandles;
240   Вызывает HierarchyElement.GetChildElements(ChildElementHandles)
242   Если (ChildElementHandles.IsEmpty())
244     Возвращает false
246   Перебор — for (const FTypedElementHandle& ChildHandle : ChildElementHandles)
248     Если (TTypedElement<ITypedElementWorldInterface> ChildWorldElement = GetRegistry().GetElement<ITypedElementWorldInterface>(ChildHandle))
250       Если (ChildWorldElement.IsElementInBox(InBox, bMustEncompassEntireElement))
252         Если (!bMustEncompassEntireElement)
254           Возвращает true
257       Иначе
257         Если (bMustEncompassEntireElement)
259           Возвращает false
264 Иначе
267   Вызывает checkNoEntry()
270 Возвращает bMustEncompassEntireElement
```

<a id="sym-1126590"></a>

## UActorElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Editor/UnrealEd/Private/Elements/Actor/ActorElementEditorWorldInterface.cpp, строка 273 · function

```
TArray<FTypedElementHandle> UActorElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

AST · строки 273–287

```
275 Если (const AActor* Actor = ActorElementDataUtil::GetActorFromHandle(InElementHandle))
277   Если (GetOwnerWorld(InElementHandle)->IsEditorWorld())
279     Если (Actor->IsHiddenEd())
281       Возвращает {}
286 Возвращает UActorElementWorldInterface::GetSelectionElementsFromSelectionFunction(InElementHandle, SelectionArgs, SelectionFunction)
```

<a id="sym-1126591"></a>

## FComponentTypedElementDetailsObject::FComponentTypedElementDetailsObject

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementDetailsInterface.cpp, строка 15 · function

```
FComponentTypedElementDetailsObject::FComponentTypedElementDetailsObject(UActorComponent * InComponent)
```

AST · строки 15–18

```
16 Инициализирует — : ComponentPtr(InComponent)
17 Пустое тело функции.
```

<a id="sym-1126592"></a>

## FComponentTypedElementDetailsObject::GetObject

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementDetailsInterface.cpp, строка 20 · function

```
UObject * FComponentTypedElementDetailsObject::GetObject()
```

Возвращает результат ComponentPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает ComponentPtr.Get()
```

<a id="sym-1126593"></a>

## UComponentElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementDetailsInterface.cpp, строка 29 · function

```
TUniquePtr<ITypedElementDetailsObject> UComponentElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

AST · строки 29–36

```
31 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
33   Возвращает MakeUnique<FComponentTypedElementDetailsObject>(Component)
35 Возвращает nullptr
```

<a id="sym-1126594"></a>

## UE::ComponentEditorUtils::FindClosestParent

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 20 · function

```
USceneComponent * UE::ComponentEditorUtils::FindClosestParent(UActorComponent * ChildComponent,const TArray<TObjectPtr<UActorComponent>> & ComponentList)
```

AST · строки 20–34

```
23 Если (USceneComponent* ChildAsScene = Cast<USceneComponent>(ChildComponent))
25   Цикл — for (USceneComponent* Parent = ChildAsScene->GetAttachParent(); Parent != nullptr; Parent = Parent->GetAttachParent())
27     Если (ComponentList.Contains(Parent))
29       Возвращает Parent
33 Возвращает nullptr
```

<a id="sym-1126595"></a>

## UE::ElementCopyPasteUtil::ParseObjectText

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 40 · function

```
FString UE::ElementCopyPasteUtil::ParseObjectText(FStringView Text,TArray<FTransform> * OutTransforms=nullptr)
```

AST · строки 40–115

```
42 Объявляет — FString Result;
43 Объявляет — FString FoundStaticMesh;
44 Объявляет — TArray<FTransform> Transforms;
46 Объявляет — const TCHAR* Buffer = Text.GetData();
47 Объявляет — FString Line;
49 Цикл с условием — while (FParse::Line(&Buffer, Line))
51   Объявляет — const TCHAR* Str = GetData(Line);
52   Если (GetBEGIN(&Str, TEXT("Object")))
54     Объявляет — FTransform Transform;
55     Объявляет — bool bHasStaticMesh = false;
56     Тело цикла — do
58       Вызывает FParse::Line(&Buffer, Line)
59       Записывает в Str значение GetData(Line)
60       Объявляет — FString StaticMesh;
61       Если (FParse::Value(Str, TEXT("StaticMesh="), StaticMesh))
63         Если (FoundStaticMesh.IsEmpty())
65           Записывает в FoundStaticMesh значение MoveTemp(StaticMesh)
66           Записывает в bHasStaticMesh значение true
69         Иначе
69           Если (FoundStaticMesh != StaticMesh)
71             Возвращает Result
74       Если (OutTransforms)
76         Объявляет — FString Value;
77         Если (FParse::Value(Str, TEXT("RelativeLocation="), Value, /*bShouldStopOnSeparator*/false))
79           Объявляет — FVector Location;
80           Если (Location.InitFromString(Value))
82             Вызывает Transform.SetLocation(Location)
85         Если (FParse::Value(Str, TEXT("RelativeRotation="), Value))
87           Объявляет — FRotator Rotation;
88           Вызывает FParse::Value(Str, TEXT("Pitch="), Rotation.Pitch)
89           Вызывает FParse::Value(Str, TEXT("Yaw="), Rotation.Yaw)
90           Вызывает FParse::Value(Str, TEXT("Roll="), Rotation.Roll)
91           Вызывает Transform.SetRotation(FQuat::MakeFromRotator(Rotation))
93         Если (FParse::Value(Str, TEXT("RelativeScale3D="), Value, /*bShouldStopOnSeparator*/false))
95           Объявляет — FVector Scale3D;
96           Если (Scale3D.InitFromString(Value))
98             Вызывает Transform.SetScale3D(Scale3D)
56     Условие продолжения — (!GetEND(&Str, TEXT("Object")))
104     Если (bHasStaticMesh && OutTransforms)
106       Вызывает Transforms.Add(MoveTemp(Transform))
111 Вызывает OutTransforms->Append(MoveTemp(Transforms))
112 Записывает в Result значение FoundStaticMesh
114 Возвращает Result
```

<a id="sym-1126596"></a>

## UE::ElementCopyPasteUtil::TryPasteAsInstances

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 117 · function

```
bool UE::ElementCopyPasteUtil::TryPasteAsInstances(FStringView Text,UActorComponent * InComponent)
```

AST · строки 117–141

```
119 Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(InComponent))
121   Объявляет — TArray<FTransform> Transforms;
123   Объявляет — FString PastedStaticMeshExportPath = ParseObjectText(Text, &Transforms);
124   Если (PastedStaticMeshExportPath.Len())
126     Объявляет — FString PastedStaticMeshPath = FPackageName::ExportTextPathToObjectPath(PastedStaticMeshExportPath).TrimQuotes();
127     Объявляет — FString ComponentStaticMeshPath = ISMComponent->GetStaticMesh().GetPath();
129     Если (PastedStaticMeshPath == ComponentStaticMeshPath)
131       Перебор — for (const FTransform& Transform : Transforms)
134         Вызывает ISMComponent->AddInstance(Transform.GetRelativeTransform(ISMComponent->GetComponentTransform()))
136       Возвращает true
140 Возвращает false
```

<a id="sym-1126597"></a>

## UE::ElementCopyPasteUtil::GetPotentialSelection

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 149 · function

```
FPotentialSelection UE::ElementCopyPasteUtil::GetPotentialSelection(FTypedElementListConstPtr InSelection)
```

AST · строки 149–176

```
151 Объявляет — FPotentialSelection PotentialSelection;
152 Если (!InSelection->IsValidIndex(0))
154   Возвращает PotentialSelection
156 Объявляет — FTypedElementHandle FirstSelectedElement = InSelection->GetElementHandleAt(0);
158 Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(FirstSelectedElement, true))
160   Вызывает PotentialSelection.ISMComponents.Append(TInlineComponentArray<UInstancedStaticMeshComponent*>(Actor))
161   Записывает в PotentialSelection.Actor значение Actor
163 Иначе
163   Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(FirstSelectedElement, true))
165     Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(Component))
167       Вызывает PotentialSelection.ISMComponents.Add(ISMComponent)
169     Записывает в PotentialSelection.Actor значение Component->GetOwner()
171   Иначе
171     Если (FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(FirstSelectedElement, true))
173       Вызывает PotentialSelection.ISMComponents.Add(SMInstance.GetISMComponent())
175 Возвращает PotentialSelection
```

<a id="sym-1126598"></a>

## UComponentElementsExporterT3D::UComponentElementsExporterT3D

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 180 · function

```
UComponentElementsExporterT3D::UComponentElementsExporterT3D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 180–187

```
181 Инициализирует — : Super(ObjectInitializer)
183 Записывает в SupportedClass значение UComponentElementsCopy::StaticClass()
184 Записывает в bText значение true
185 Вызывает FormatExtension.Add(TEXT("COPY"))
186 Вызывает FormatDescription.Add(TEXT("Unreal world text"))
```

<a id="sym-1126599"></a>

## UComponentElementsExporterT3D::ExportText

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 189 · function

```
bool UComponentElementsExporterT3D::ExportText(const FExportObjectInnerContext * Context,UObject * Object,const TCHAR * Type,FOutputDevice & Out,FFeedbackContext * Warn,uint32 PortFlags)
```

AST · строки 189–263

```
191 Объявляет — UComponentElementsCopy* ComponentElementsCopy = Cast<UComponentElementsCopy>(Object);
192 Если (!ComponentElementsCopy)
194   Возвращает false
198 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
201 Объявляет — TMap<FName, FName> ParentMap;
202 Объявляет — TMap<FName, UActorComponent*> ObjectMap;
203 Перебор — for (UActorComponent* Component : ComponentElementsCopy->ComponentsToCopy)
206   Объявляет — UObject* DuplicatedComponent = StaticDuplicateObject(Component, GetTransientPackage(), Component->GetFName());
207   Если (DuplicatedComponent)
210     Если (USceneComponent* DuplicatedCompAsSceneComp = Cast<USceneComponent>(DuplicatedComponent))
212       Вызывает DuplicatedCompAsSceneComp->SetupAttachment(nullptr)
214       Объявляет — AActor* Owner = Component->GetOwner();
215       Если (Owner && Component == Owner->GetRootComponent())
217         Вызывает DuplicatedCompAsSceneComp->SetRelativeTransform_Direct(FTransform::Identity)
222     Объявляет — USceneComponent* ClosestSelectedParent = UE::ComponentEditorUtils::FindClosestParent(Component, ComponentElementsCopy->ComponentsToCopy);
223     Если (ClosestSelectedParent)
226       Вызывает ParentMap.Add(Component->GetFName(), ClosestSelectedParent->GetFName())
230     Вызывает ObjectMap.Add(Component->GetFName(), CastChecked<UActorComponent>(DuplicatedComponent))
235 Перебор — for (const TPair<FName, UActorComponent*>& ObjectPair : ObjectMap)
238   Объявляет — UActorComponent* ComponentToCopy = ObjectPair.Value;
239   Вызывает check(ComponentToCopy)
242   Если (ParentMap.Contains(ComponentToCopy->GetFName()))
245     Объявляет — FName ParentName = ParentMap[ComponentToCopy->GetFName()];
246     Если (ObjectMap.Contains(ParentName))
249       Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(ComponentToCopy);
250       Если (SceneComponent)
253         Вызывает SceneComponent->SetupAttachment(Cast<USceneComponent>(ObjectMap[ParentName]))
259   Вызывает ExportToOutputDevice(Context, ComponentToCopy, nullptr, Out, TEXT("copy"), TextIndent, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, ComponentToCopy->GetOuter())
262 Возвращает false
```

<a id="sym-1126600"></a>

## FComponentElementEditorPasteImporter::Import

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 265 · function

```
void FComponentElementEditorPasteImporter::Import(FContext & Context)
```

AST · строки 265–284

```
267 Объявляет — using namespace UE::ElementCopyPasteUtil;
268 Объявляет — FTypedElementHandle FirstSelectedElement = Context.CurrentSelection->GetElementHandleAt(0);
270 Объявляет — FPotentialSelection PotentialSelection = GetPotentialSelection(Context.CurrentSelection);
272 Если (PotentialSelection.ISMComponents.Num())
274   Перебор — for (UActorComponent* ISMComponent : PotentialSelection.ISMComponents)
276     Вызывает TryPasteAsInstances(Context.Text, ISMComponent)
279 Иначе
279   Если (PotentialSelection.Actor)
281     Объявляет — FString Text(Context.Text);
282     Вызывает GUnrealEd->PasteComponents(MutableView(ImportedComponents), PotentialSelection.Actor, true, &Text)
```

<a id="sym-1126601"></a>

## FComponentElementEditorPasteImporter::GetImportedElements

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorCopyAndPaste.cpp, строка 286 · function

```
TArray<FTypedElementHandle> FComponentElementEditorPasteImporter::GetImportedElements()
```

AST · строки 286–303

```
288 Объявляет — TArray<FTypedElementHandle> Handles;
289 Вызывает Handles.Reserve(ImportedComponents.Num())
291 Перебор — for (UActorComponent* Component : ImportedComponents)
293   Если (IsValid(Component))
295     Если (FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component))
297       Вызывает Handles.Add(MoveTemp(Handle))
302 Возвращает Handles
```

<a id="sym-1126602"></a>

## FComponentElementTransactedElement::CloneImpl

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 30 · function

```
TUniquePtr<ITypedElementTransactedElement> FComponentElementTransactedElement::CloneImpl() const
```

AST · строки 30–33

```
32 Возвращает MakeUnique<FComponentElementTransactedElement>(*this)
```

<a id="sym-1126603"></a>

## FComponentElementTransactedElement::GetElementImpl

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 35 · function

```
FTypedElementHandle FComponentElementTransactedElement::GetElementImpl() const
```

AST · строки 35–41

```
37 Объявляет — const UActorComponent* Component = ComponentPtr.Get(/*bEvenIfPendingKill*/true);
38 Возвращает Component ? UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component) : FTypedElementHandle()
```

<a id="sym-1126604"></a>

## FComponentElementTransactedElement::SetElementImpl

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 43 · function

```
void FComponentElementTransactedElement::SetElementImpl(const FTypedElementHandle & InElementHandle)
```

AST · строки 43–47

```
45 Объявляет — UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
46 Записывает в ComponentPtr значение Component
```

<a id="sym-1126605"></a>

## FComponentElementTransactedElement::SerializeImpl

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 49 · function

```
void FComponentElementTransactedElement::SerializeImpl(FArchive & InArchive)
```

AST · строки 49–52

```
51 Операция — InArchive << ComponentPtr
```

<a id="sym-1126606"></a>

## UComponentElementEditorSelectionInterface::IsElementSelected

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 57 · function

```
bool UComponentElementEditorSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & SelectionSetPtr,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

AST · строки 57–61

```
59 Объявляет — const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
60 Возвращает SelectionSetPtr && Component && IsComponentSelected(Component, SelectionSetPtr.ToSharedRef(), InSelectionOptions)
```

<a id="sym-1126607"></a>

## UComponentElementEditorSelectionInterface::SelectElement

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 63 · function

```
bool UComponentElementEditorSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 63–83

```
65 Объявляет — using namespace UE::Editor::DataStorage;
67 Объявляет — const UActorComponent* const Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
70 Если (const ICompatibilityProvider* const Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
72   Объявляет — const RowHandle Row = Compatibility->FindRowWithCompatibleObject(Component);
73   Если (Row != InvalidRowHandle)
75     Если (ICoreProvider* const DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
77       Вызывает DataStorage->AddColumn<FTypedElementSelectionColumn>(Row, FTypedElementSelectionColumn{ .SelectionSet = InSelectionOptions.GetNameForTEDSIntegration() })
82 Возвращает Super::SelectElement(InElementHandle, InSelectionSet, InSelectionOptions)
```

<a id="sym-1126608"></a>

## UComponentElementEditorSelectionInterface::DeselectElement

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 85 · function

```
bool UComponentElementEditorSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 85–106

```
87 Объявляет — using namespace UE::Editor::DataStorage;
89 Объявляет — const UActorComponent* const Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
91 Объявляет — const ICompatibilityProvider* const Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
92 Объявляет — ICoreProvider* const DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
94 Если (!Compatibility || !DataStorage)
96   Возвращает Super::DeselectElement(InElementHandle, InSelectionSet, InSelectionOptions)
99 Объявляет — const RowHandle Row = Compatibility->FindRowWithCompatibleObject(Component);
100 Если (DataStorage->IsRowAssigned(Row))
102   Вызывает DataStorage->RemoveColumn(Row, FTypedElementSelectionColumn::StaticStruct())
105 Возвращает Super::DeselectElement(InElementHandle, InSelectionSet, InSelectionOptions)
```

<a id="sym-1126609"></a>

## UComponentElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 108 · function

```
bool UComponentElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

AST · строки 108–112

```
110 Объявляет — const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
111 Возвращает Component && UObjectElementEditorSelectionInterface::ShouldObjectPreventTransactions(Component)
```

<a id="sym-1126610"></a>

## UComponentElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 114 · function

```
TUniquePtr<ITypedElementTransactedElement> UComponentElementEditorSelectionInterface::CreateTransactedElementImpl()
```

AST · строки 114–117

```
116 Возвращает MakeUnique<FComponentElementTransactedElement>()
```

<a id="sym-1126611"></a>

## UComponentElementEditorSelectionInterface::IsComponentSelected

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorSelectionInterface.cpp, строка 119 · function

```
bool UComponentElementEditorSelectionInterface::IsComponentSelected(const UActorComponent * InComponent,FTypedElementListConstRef InSelectionSet,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

AST · строки 119–162

```
121 Если (InSelectionSet->Num() == 0)
123   Возвращает false
126 Если (FTypedElementHandle ComponentElement = UEngineElementsLibrary::AcquireEditorComponentElementHandle(InComponent, /*bAllowCreate*/false))
128   Если (InSelectionSet->Contains(ComponentElement))
130     Возвращает true
134 Если (InSelectionOptions.AllowIndirect())
136   Объявляет — const AActor* ConsideredActor = InComponent->GetOwner();
137   Объявляет — const USceneComponent* ConsideredComponent = Cast<USceneComponent>(InComponent);
138   Если (ConsideredActor)
140     Цикл с условием — while (ConsideredActor->IsChildActor())
142       Записывает в ConsideredActor значение ConsideredActor->GetParentActor()
143       Записывает в ConsideredComponent значение ConsideredActor->GetParentComponent()
146     Цикл с условием — while (ConsideredComponent && ConsideredComponent->IsVisualizationComponent())
148       Записывает в ConsideredComponent значение ConsideredComponent->GetAttachParent()
152   Если (ConsideredComponent)
154     Если (FTypedElementHandle ConsideredElement = UEngineElementsLibrary::AcquireEditorComponentElementHandle(ConsideredComponent, /*bAllowCreate*/false))
156       Возвращает InSelectionSet->Contains(ConsideredElement)
161 Возвращает false
```

<a id="sym-1126612"></a>

## FComponentElementEditorViewportInteractionCustomization::GetGizmoPivotLocation

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorViewportInteractionCustomization.cpp, строка 16 · function

```
bool FComponentElementEditorViewportInteractionCustomization::GetGizmoPivotLocation(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,FVector & OutPivotLocation)
```

AST · строки 16–38

```
18 Объявляет — const UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementWorldHandle);
19 Если (!Component)
21   Вызывает UE_LOGF(LogTemp, Warning, "FComponentElementEditorViewportInteractionCustomization::GetGizmoPivotLocation: Failed to resolve component from element handle")
22   Возвращает false
25 Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
27   Объявляет — FVector BasePivotLocation = FVector::ZeroVector;
28   Вызывает FTypedElementViewportInteractionCustomization::GetGizmoPivotLocation(InElementWorldHandle, InWidgetMode, BasePivotLocation)
31   Объявляет — const bool bIsRootComponent = SceneComponent->GetOwner()->GetRootComponent() == SceneComponent;
32   Объявляет — const bool bIsComponentUsingAbsoluteLocation = SceneComponent->IsUsingAbsoluteLocation();
33   Записывает в OutPivotLocation значение bIsRootComponent || bIsComponentUsingAbsoluteLocation || !SceneComponent->GetAttachParent() ? BasePivotLocation : SceneComponent->GetAttachParent()->GetComponentToWorld().Inverse().TransformPosition(BasePivotLocation)
34   Возвращает true
37 Возвращает false
```

<a id="sym-1126613"></a>

## FComponentElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorViewportInteractionCustomization.cpp, строка 40 · function

```
void FComponentElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,const UE::Widget::EWidgetMode InWidgetMode,const EAxisList::Type InDragAxis,const FInputDeviceState & InInputState,const FTransform & InDeltaTransform,const FVector & InPivotLocation)
```

AST · строки 40–85

```
42 Объявляет — UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementWorldHandle);
43 Если (!Component)
45   Вызывает UE_LOGF(LogTemp, Warning, "FComponentElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate: Failed to resolve component from element handle")
46   Завершает вызов без значения
49 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
51   Объявляет — const FVector DeltaTranslation = InDeltaTransform.GetTranslation();
52   Объявляет — const FRotator DeltaRotation = InDeltaTransform.Rotator();
53   Объявляет — const FVector DeltaScale3D = InDeltaTransform.GetScale3D();
55   Объявляет — auto ShouldApplyDeltaDirectly = [ToolkitHostPtr = GetToolkitHost()]() { if (ToolkitHostPtr) { const FEditorModeTools& ModeManager = ToolkitHostPtr->GetEditorModeManager(); return ModeManager.GetRotationContext().bUseExplicitRotator; } return false; };
65   Объявляет — const FRotator* DeltaRotationPtr = &DeltaRotation;
66   Если (ShouldApplyDeltaDirectly())
69     Объявляет — const FRotator RelativeRot = SceneComponent->GetRelativeRotation();
70     Вызывает SceneComponent->SetRelativeRotationExact(RelativeRot + DeltaRotation)
73     Объявляет — FVector NewCompLocation = SceneComponent->GetRelativeLocation();
74     Обновляет NewCompLocation операцией -= с InPivotLocation
75     Записывает в NewCompLocation значение FRotationMatrix(DeltaRotation).TransformPosition(NewCompLocation)
76     Обновляет NewCompLocation операцией += с InPivotLocation
77     Вызывает SceneComponent->SetRelativeLocation(NewCompLocation)
80     Записывает в DeltaRotationPtr значение nullptr
83   Вызывает FComponentElementEditorViewportInteractionCustomization::ApplyDeltaToComponent(SceneComponent, /*bDelta*/true, &DeltaTranslation, DeltaRotationPtr, &DeltaScale3D, InPivotLocation, InInputState)
```

<a id="sym-1126614"></a>

## FComponentElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate::__anon7f61cb400102

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorViewportInteractionCustomization.cpp, строка 56 · function

```
FComponentElementEditorViewportInteractionCustomization::GizmoManipulationDeltaUpdate::__anon7f61cb400102()
```

Лямбда AST · строки 56–63

```
55 Захват лямбды — [ToolkitHostPtr = GetToolkitHost()]
57 Если (ToolkitHostPtr)
59   Объявляет — const FEditorModeTools& ModeManager = ToolkitHostPtr->GetEditorModeManager();
60   Возвращает ModeManager.GetRotationContext().bUseExplicitRotator
62 Возвращает false
```

<a id="sym-1126615"></a>

## FComponentElementEditorViewportInteractionCustomization::GetFocusBounds

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorViewportInteractionCustomization.cpp, строка 93 · function

```
bool FComponentElementEditorViewportInteractionCustomization::GetFocusBounds(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,FBoxSphereBounds & OutBounds)
```

AST · строки 93–156

```
95 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementWorldHandle))
97   Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
99     Если (!PrimitiveComponent->IsRegistered())
101       Возвращает false
106     Ветка препроцессора — #if WITH_EDITORONLY_DATA
107       Объявляет — const USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(PrimitiveComponent);
108       Если (SkinnedMeshComponent && SkinnedMeshComponent->HasMeshDeformer())
110         Возвращает false
114     Объявляет — AActor* AlignActor = Component->GetOwner();
115     Если (!AlignActor)
117       Возвращает false
120     Если (USceneComponent* RootComponent = AlignActor->GetRootComponent())
122       Объявляет — TArray<USceneComponent*> SceneComponents;
123       Вызывает RootComponent->GetChildrenComponents(true, SceneComponents)
124       Вызывает SceneComponents.Add(RootComponent)
126       Объявляет — const bool bIgnore = SceneComponents.Num() > 1 && PrimitiveComponent->GetIgnoreBoundsForEditorFocus();
128       Если (!bIgnore)
130         Объявляет — FBox LocalBox(ForceInit);
131         Если (!GLevelEditorModeTools().ComputeBoundingBoxForViewportFocus( AlignActor, PrimitiveComponent, LocalBox))
134           Записывает в LocalBox значение PrimitiveComponent->Bounds.GetBox()
135           Объявляет — FVector Center;
136           Объявляет — FVector Extents;
137           Вызывает LocalBox.GetCenterAndExtents(Center, Extents)
140           Если (Extents.SizeSquared() < EditorEngineDefs::MinComponentBoundsForZoom * EditorEngineDefs::MinComponentBoundsForZoom)
143             Объявляет — const FVector NewExtents(EditorEngineDefs::MinComponentBoundsForZoom, SMALL_NUMBER, SMALL_NUMBER);
145             Записывает в LocalBox значение FBox(Center - NewExtents, Center + NewExtents)
148         Записывает в OutBounds значение LocalBox
150         Возвращает true
155 Возвращает false
```

<a id="sym-1126616"></a>

## FComponentElementEditorViewportInteractionCustomization::GetScaleForGizmo

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorViewportInteractionCustomization.cpp, строка 158 · function

```
bool FComponentElementEditorViewportInteractionCustomization::GetScaleForGizmo(const TTypedElement<ITypedElementWorldInterface> & InElementWorldHandle,FVector & OutScale)
```

AST · строки 158–175

```
160 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementWorldHandle))
162   Если (const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
164     Если (!PrimitiveComponent->IsRegistered())
166       Возвращает false
169     Записывает в OutScale значение PrimitiveComponent->GetRelativeScale3D()
170     Возвращает true
174 Возвращает false
```

<a id="sym-1126617"></a>

## FComponentElementEditorViewportInteractionCustomization::ApplyDeltaToComponent

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorViewportInteractionCustomization.cpp, строка 177 · function

```
void FComponentElementEditorViewportInteractionCustomization::ApplyDeltaToComponent(USceneComponent * InComponent,const bool InIsDelta,const FVector * InDeltaTranslationPtr,const FRotator * InDeltaRotationPtr,const FVector * InDeltaScalePtr,const FVector & InPivotLocation,const FInputDeviceState & InInputState)
```

AST · строки 177–270

```
179 Если (GEditor->IsDeltaModificationEnabled())
181   Вызывает InComponent->Modify()
186 Если (InDeltaRotationPtr)
188   Объявляет — const FRotator& InDeltaRot = *InDeltaRotationPtr;
189   Объявляет — const bool bRotatingComp = !InIsDelta || !InDeltaRot.IsZero();
190   Если (bRotatingComp)
192     Если (InIsDelta)
194       Объявляет — const FRotator Rot = InComponent->GetRelativeRotation();
195       Объявляет — FRotator ActorRotWind, ActorRotRem;
196       Вызывает Rot.GetWindingAndRemainder(ActorRotWind, ActorRotRem)
197       Объявляет — const FQuat ActorQ = ActorRotRem.Quaternion();
198       Объявляет — const FQuat DeltaQ = InDeltaRot.Quaternion();
199       Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
201       Объявляет — FRotator NewActorRotRem = FRotator(ResultQ);
202       Вызывает ActorRotRem.SetClosestToMe(NewActorRotRem)
203       Объявляет — FRotator DeltaRot = NewActorRotRem - ActorRotRem;
204       Вызывает DeltaRot.Normalize()
205       Вызывает InComponent->SetRelativeRotationExact(Rot + DeltaRot)
207     Иначе
209       Вызывает InComponent->SetRelativeRotationExact(InDeltaRot)
212     Если (InIsDelta)
214       Объявляет — FVector NewCompLocation = InComponent->GetRelativeLocation();
215       Обновляет NewCompLocation операцией -= с InPivotLocation
216       Записывает в NewCompLocation значение FRotationMatrix(InDeltaRot).TransformPosition(NewCompLocation)
217       Обновляет NewCompLocation операцией += с InPivotLocation
218       Вызывает InComponent->SetRelativeLocation(NewCompLocation)
225 Если (InDeltaTranslationPtr)
227   Если (InIsDelta)
229     Вызывает InComponent->SetRelativeLocation(InComponent->GetRelativeLocation() + *InDeltaTranslationPtr)
231   Иначе
233     Вызывает InComponent->SetRelativeLocation(*InDeltaTranslationPtr)
239 Если (InDeltaScalePtr)
241   Объявляет — const FVector& InDeltaScale = *InDeltaScalePtr;
242   Объявляет — const bool bScalingComp = !InIsDelta || !InDeltaScale.IsNearlyZero(0.000001f);
243   Если (bScalingComp)
245     Если (InIsDelta)
247       Вызывает InComponent->SetRelativeScale3D(InComponent->GetRelativeScale3D() + InDeltaScale)
249       Объявляет — FVector NewCompLocation = InComponent->GetRelativeLocation();
250       Обновляет NewCompLocation операцией -= с InPivotLocation
251       Обновляет NewCompLocation операцией += с FScaleMatrix(InDeltaScale).TransformPosition(NewCompLocation)
252       Обновляет NewCompLocation операцией += с InPivotLocation
253       Вызывает InComponent->SetRelativeLocation(NewCompLocation)
255     Иначе
257       Вызывает InComponent->SetRelativeScale3D(InDeltaScale)
263 Вызывает InComponent->MarkPackageDirty()
265 Вызывает InComponent->PostEditComponentMove(false)
268 Вызывает FEditorSupportDelegates::RefreshPropertyWindows.Broadcast()
269 Вызывает FEditorSupportDelegates::UpdateUI.Broadcast()
```

<a id="sym-1126618"></a>

## UComponentElementEditorWorldInterface::NotifyMovementStarted

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 19 · function

```
void UComponentElementEditorWorldInterface::NotifyMovementStarted(const FTypedElementHandle & InElementHandle)
```

AST · строки 19–25

```
21 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
23   Вызывает GEditor->BroadcastBeginObjectMovement(*Component)
```

<a id="sym-1126619"></a>

## UComponentElementEditorWorldInterface::NotifyMovementOngoing

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 27 · function

```
void UComponentElementEditorWorldInterface::NotifyMovementOngoing(const FTypedElementHandle & InElementHandle)
```

AST · строки 27–36

```
29 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
31   Если (AActor* Actor = Component->GetOwner())
33     Вызывает Actor->PostEditMove(false)
```

<a id="sym-1126620"></a>

## UComponentElementEditorWorldInterface::NotifyMovementEnded

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 38 · function

```
void UComponentElementEditorWorldInterface::NotifyMovementEnded(const FTypedElementHandle & InElementHandle)
```

AST · строки 38–51

```
40 Если (UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle))
42   Вызывает GEditor->BroadcastEndObjectMovement(*Component)
43   Если (AActor* Actor = Component->GetOwner())
45     Вызывает Actor->PostEditMove(true)
46     Вызывает Actor->InvalidateLightingCache()
49   Вызывает Component->MarkPackageDirty()
```

<a id="sym-1126621"></a>

## UComponentElementEditorWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 53 · function

```
bool UComponentElementEditorWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 53–57

```
55 Объявляет — UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
56 Возвращает Component && GUnrealEd->CanDeleteComponent(Component)
```

<a id="sym-1126622"></a>

## UComponentElementEditorWorldInterface::DeleteElements

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 59 · function

```
bool UComponentElementEditorWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 59–64

```
61 Объявляет — const TArray<UActorComponent*> ComponentsToDelete = ComponentElementDataUtil::GetComponentsFromHandles(InElementHandles);
62 Возвращает ComponentsToDelete.Num() > 0 && GUnrealEd->DeleteComponents(ComponentsToDelete, InSelectionSet, InDeletionOptions.VerifyDeletionCanHappen())
```

<a id="sym-1126623"></a>

## UComponentElementEditorWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 66 · function

```
bool UComponentElementEditorWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 66–70

```
68 Объявляет — UActorComponent* Component = ComponentElementDataUtil::GetComponentFromHandle(InElementHandle);
69 Возвращает Component && FComponentEditorUtils::CanCopyComponent(Component)
```

<a id="sym-1126624"></a>

## UComponentElementEditorWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 72 · function

```
void UComponentElementEditorWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

AST · строки 72–87

```
74 Объявляет — const TArray<UActorComponent*> ComponentsToDuplicate = ComponentElementDataUtil::GetComponentsFromHandles(InElementHandles);
76 Если (ComponentsToDuplicate.Num() > 0)
78   Объявляет — TArray<UActorComponent*> NewComponents;
79   Вызывает GUnrealEd->DuplicateComponents(ComponentsToDuplicate, NewComponents)
81   Вызывает OutNewElements.Reserve(OutNewElements.Num() + NewComponents.Num())
82   Перебор — for (UActorComponent* NewComponent : NewComponents)
84     Вызывает OutNewElements.Add(UEngineElementsLibrary::AcquireEditorComponentElementHandle(NewComponent))
```

<a id="sym-1126625"></a>

## UComponentElementEditorWorldInterface::CanCopyElement

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 89 · function

```
bool UComponentElementEditorWorldInterface::CanCopyElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–92

```
91 Возвращает true
```

<a id="sym-1126626"></a>

## UComponentElementEditorWorldInterface::CopyElements

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 94 · function

```
void UComponentElementEditorWorldInterface::CopyElements(TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

AST · строки 94–108

```
96 Объявляет — TArray<UActorComponent*> Components = ComponentElementDataUtil::GetComponentsFromHandles(InElementHandles);
98 Если (Components.IsEmpty())
100   Завершает вызов без значения
103 Объявляет — UComponentElementsCopy* ActorElementsCopy = NewObject<UComponentElementsCopy>();
104 Записывает в ActorElementsCopy->ComponentsToCopy значение Components
106 Объявляет — int32 const Indent = 3;
107 Вызывает UExporter::ExportToOutputDevice(nullptr, ActorElementsCopy, nullptr, Out, TEXT("copy"), Indent, PPF_DeepCompareInstances)
```

<a id="sym-1126627"></a>

## UComponentElementEditorWorldInterface::GetPasteImporter

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 110 · function

```
TSharedPtr<FWorldElementPasteImporter> UComponentElementEditorWorldInterface::GetPasteImporter()
```

AST · строки 110–113

```
112 Возвращает MakeShared<FComponentElementEditorPasteImporter>()
```

<a id="sym-1126628"></a>

## UComponentElementEditorWorldInterface::IsElementInConvexVolume

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 115 · function

```
bool UComponentElementEditorWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement)
```

AST · строки 115–123

```
117 Если (const UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(ComponentElementDataUtil::GetComponentFromHandle(Handle)))
119   Возвращает Component->ComponentIsTouchingSelectionFrustum(InVolume, false, bMustEncompassEntireElement)
122 Возвращает ITypedElementWorldInterface::IsElementInConvexVolume(Handle, InVolume, bMustEncompassEntireElement)
```

<a id="sym-1126629"></a>

## UComponentElementEditorWorldInterface::IsElementInBox

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 125 · function

```
bool UComponentElementEditorWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement)
```

AST · строки 125–133

```
127 Если (const UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(ComponentElementDataUtil::GetComponentFromHandle(Handle)))
129   Возвращает Component->ComponentIsTouchingSelectionBox(InBox, false, bMustEncompassEntireElement)
132 Возвращает ITypedElementWorldInterface::IsElementInBox(Handle, InBox, bMustEncompassEntireElement)
```

<a id="sym-1126630"></a>

## UComponentElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Editor/UnrealEd/Private/Elements/Component/ComponentElementEditorWorldInterface.cpp, строка 135 · function

```
TArray<FTypedElementHandle> UComponentElementEditorWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

AST · строки 135–161

```
137 Если (const UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(ComponentElementDataUtil::GetComponentFromHandle(InElementHandle)))
139   Объявляет — bool bIsVisible = Component->IsRegistered();
140   Если (GetOwnerWorld(InElementHandle)->IsEditorWorld())
142     Обновляет bIsVisible операцией &= с Component->IsVisibleInEditor()
144   Иначе
146     Обновляет bIsVisible операцией &= с Component->IsVisible()
149   Если (SelectionArgs.ShowFlags)
151     Обновляет bIsVisible операцией &= с Component->IsShown(*(SelectionArgs.ShowFlags))
154   Если (bIsVisible)
156     Возвращает ITypedElementWorldInterface::GetSelectionElementsFromSelectionFunction(InElementHandle, SelectionArgs, SelectionFunction)
160 Возвращает {}
```

<a id="sym-1126631"></a>

## RegisterEditorObjectElements

Source/Editor/UnrealEd/Private/Elements/Framework/EditorElements.cpp, строка 43 · function

```
void RegisterEditorObjectElements()
```

AST · строки 43–49

```
45 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
47 Вызывает Registry->RegisterElementInterface<ITypedElementDetailsInterface>(NAME_Object, NewObject<UObjectElementDetailsInterface>())
48 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_Object, NewObject<UObjectElementEditorSelectionInterface>(), /*bAllowOverride*/true)
```

<a id="sym-1126632"></a>

## RegisterEditorActorElements

Source/Editor/UnrealEd/Private/Elements/Framework/EditorElements.cpp, строка 51 · function

```
void RegisterEditorActorElements()
```

AST · строки 51–60

```
53 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
55 Вызывает Registry->RegisterElementInterface<ITypedElementDetailsInterface>(NAME_Actor, NewObject<UActorElementDetailsInterface>())
56 Вызывает Registry->RegisterElementInterface<ITypedElementWorldInterface>(NAME_Actor, NewObject<UActorElementEditorWorldInterface>(), /*bAllowOverride*/true)
57 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_Actor, NewObject<UActorElementEditorSelectionInterface>(), /*bAllowOverride*/true)
58 Вызывает Registry->RegisterElementInterface<ITypedElementAssetDataInterface>(NAME_Actor, NewObject<UActorElementEditorAssetDataInterface>(), /*bAllowOverride*/true)
59 Вызывает Registry->RegisterElementInterface<ITedsTypedElementBridgeInterface>(NAME_Actor, NewObject<UActorElementTedsTypedElementBridgeInterface>())
```

<a id="sym-1126633"></a>

## RegisterEditorComponentElements

Source/Editor/UnrealEd/Private/Elements/Framework/EditorElements.cpp, строка 62 · function

```
void RegisterEditorComponentElements()
```

AST · строки 62–69

```
64 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
66 Вызывает Registry->RegisterElementInterface<ITypedElementDetailsInterface>(NAME_Components, NewObject<UComponentElementDetailsInterface>())
67 Вызывает Registry->RegisterElementInterface<ITypedElementWorldInterface>(NAME_Components, NewObject<UComponentElementEditorWorldInterface>(), /*bAllowOverride*/true)
68 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_Components, NewObject<UComponentElementEditorSelectionInterface>(), /*bAllowOverride*/true)
```

<a id="sym-1126634"></a>

## RegisterEditorSMInstanceElements

Source/Editor/UnrealEd/Private/Elements/Framework/EditorElements.cpp, строка 71 · function

```
void RegisterEditorSMInstanceElements()
```

AST · строки 71–81

```
73 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
75 Вызывает Registry->RegisterElementInterface<ITypedElementDetailsInterface>(NAME_SMInstance, NewObject<USMInstanceElementDetailsInterface>())
76 Вызывает Registry->RegisterElementInterface<ITypedElementWorldInterface>(NAME_SMInstance, NewObject<USMInstanceElementEditorWorldInterface>(), /*bAllowOverride*/true)
77 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_SMInstance, NewObject<USMInstanceElementEditorSelectionInterface>(), /*bAllowOverride*/true)
79 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
80 Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->RegisterObjectNameEditSink(MakeShared<FSMInstanceElementDetailsProxyObjectNameEditSink>())
```

<a id="sym-1126635"></a>

## RegisterEditorElements

Source/Editor/UnrealEd/Private/Elements/Framework/EditorElements.cpp, строка 83 · function

```
void RegisterEditorElements()
```

AST с фрагментами · строки 83–104

```
85 Вызывает RegisterEditorObjectElements()
86 Вызывает RegisterEditorActorElements()
87 Вызывает RegisterEditorComponentElements()
88 Вызывает RegisterEditorSMInstanceElements()
90 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("TypedElements.OutputRegistredTypeElementsToClipboard"), TEXT("Output a debug string to the clipboard and to the log./n\
			It contains the names of the Typed Elements registred and their Interfaces./n\
			For each Interface it also provide the path of the class that implements it."), FConsoleCommandDelegate::CreateLambda([]() { FString DebugString = UTypedElementRegistry::GetInstance()->RegistredElementTypesAndInterfacesToString(); FPlatformApplicationMisc::ClipboardCopy(*DebugString); UE_LOGF(LogTypedElementEditor, Log, "%ls", *DebugString); }) )
103 Вызывает OnRegisterEditorElementsDelegate.Broadcast()
```

<a id="sym-1126636"></a>

## RegisterEditorElements::__anon1b6ae6420102

Source/Editor/UnrealEd/Private/Elements/Framework/EditorElements.cpp, строка 96 · function

```
RegisterEditorElements::__anon1b6ae6420102()
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — []
97 Объявляет — FString DebugString = UTypedElementRegistry::GetInstance()->RegistredElementTypesAndInterfacesToString();
98 Вызывает FPlatformApplicationMisc::ClipboardCopy(*DebugString)
99 Вызывает UE_LOGF(LogTypedElementEditor, Log, "%ls", *DebugString)
```

<a id="sym-1126637"></a>

## FObjectTypedElementDetailsObject::FObjectTypedElementDetailsObject

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementDetailsInterface.cpp, строка 14 · function

```
FObjectTypedElementDetailsObject::FObjectTypedElementDetailsObject(UObject * InObject)
```

AST · строки 14–17

```
15 Инициализирует — : ObjectPtr(InObject)
16 Пустое тело функции.
```

<a id="sym-1126638"></a>

## FObjectTypedElementDetailsObject::GetObject

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementDetailsInterface.cpp, строка 19 · function

```
UObject * FObjectTypedElementDetailsObject::GetObject()
```

Возвращает результат ObjectPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ObjectPtr.Get()
```

<a id="sym-1126639"></a>

## UObjectElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementDetailsInterface.cpp, строка 28 · function

```
TUniquePtr<ITypedElementDetailsObject> UObjectElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

AST · строки 28–35

```
30 Если (UObject* Object = ObjectElementDataUtil::GetObjectFromHandle(InElementHandle))
32   Возвращает MakeUnique<FObjectTypedElementDetailsObject>(Object)
34 Возвращает nullptr
```

<a id="sym-1126640"></a>

## FObjectElementTransactedElement::CloneImpl

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementEditorSelectionInterface.cpp, строка 20 · function

```
TUniquePtr<ITypedElementTransactedElement> FObjectElementTransactedElement::CloneImpl() const
```

AST · строки 20–23

```
22 Возвращает MakeUnique<FObjectElementTransactedElement>(*this)
```

<a id="sym-1126641"></a>

## FObjectElementTransactedElement::GetElementImpl

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementEditorSelectionInterface.cpp, строка 25 · function

```
FTypedElementHandle FObjectElementTransactedElement::GetElementImpl() const
```

AST · строки 25–31

```
27 Объявляет — const UObject* Object = ObjectPtr.Get(/*bEvenIfPendingKill*/true);
28 Возвращает Object ? UEngineElementsLibrary::AcquireEditorObjectElementHandle(Object) : FTypedElementHandle()
```

<a id="sym-1126642"></a>

## FObjectElementTransactedElement::SetElementImpl

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementEditorSelectionInterface.cpp, строка 33 · function

```
void FObjectElementTransactedElement::SetElementImpl(const FTypedElementHandle & InElementHandle)
```

AST · строки 33–37

```
35 Объявляет — UObject* Object = ObjectElementDataUtil::GetObjectFromHandleChecked(InElementHandle);
36 Записывает в ObjectPtr значение Object
```

<a id="sym-1126643"></a>

## FObjectElementTransactedElement::SerializeImpl

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementEditorSelectionInterface.cpp, строка 39 · function

```
void FObjectElementTransactedElement::SerializeImpl(FArchive & InArchive)
```

AST · строки 39–42

```
41 Операция — InArchive << ObjectPtr
```

<a id="sym-1126644"></a>

## UObjectElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementEditorSelectionInterface.cpp, строка 47 · function

```
bool UObjectElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

AST · строки 47–51

```
49 Объявляет — const UObject* Object = ObjectElementDataUtil::GetObjectFromHandle(InElementHandle);
50 Возвращает Object && ShouldObjectPreventTransactions(Object)
```

<a id="sym-1126645"></a>

## UObjectElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementEditorSelectionInterface.cpp, строка 53 · function

```
TUniquePtr<ITypedElementTransactedElement> UObjectElementEditorSelectionInterface::CreateTransactedElementImpl()
```

AST · строки 53–56

```
55 Возвращает MakeUnique<FObjectElementTransactedElement>()
```

<a id="sym-1126646"></a>

## UObjectElementEditorSelectionInterface::ShouldObjectPreventTransactions

Source/Editor/UnrealEd/Private/Elements/Object/ObjectElementEditorSelectionInterface.cpp, строка 58 · function

```
bool UObjectElementEditorSelectionInterface::ShouldObjectPreventTransactions(const UObject * InObject)
```

AST · строки 58–62

```
61 Возвращает InObject->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor | PKG_ContainsScript | PKG_CompiledIn)
```

<a id="sym-1126647"></a>

## FSMInstanceTypedElementDetailsObject::FSMInstanceTypedElementDetailsObject

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsInterface.cpp, строка 14 · function

```
FSMInstanceTypedElementDetailsObject::FSMInstanceTypedElementDetailsObject(const FSMInstanceElementId & InSMInstanceElementId,const ISMInstanceManager * InInstanceManager)
```

AST · строки 14–28

```
16 Объявляет — USMInstanceProxyEditingObject* InstanceProxyObjectPtr = nullptr;
17 Если (UClass* ProxyObjectClass = InInstanceManager->GetSMInstanceEditingProxyClass())
19   Записывает в InstanceProxyObjectPtr значение NewObject<USMInstanceProxyEditingObject>((UObject*)GetTransientPackage(), ProxyObjectClass)
21 Иначе
23   Записывает в InstanceProxyObjectPtr значение NewObject<USMInstanceElementDetailsProxyObject>()
25 Вызывает InstanceProxyObjectPtr->Initialize(InSMInstanceElementId)
27 Записывает в InstanceProxyObject значение InstanceProxyObjectPtr
```

<a id="sym-1126648"></a>

## FSMInstanceTypedElementDetailsObject::~FSMInstanceTypedElementDetailsObject

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsInterface.cpp, строка 30 · function

```
FSMInstanceTypedElementDetailsObject::~FSMInstanceTypedElementDetailsObject()
```

AST · строки 30–36

```
32 Если (USMInstanceProxyEditingObject* InstanceProxyObjectPtr = InstanceProxyObject.Get())
34   Вызывает InstanceProxyObjectPtr->Shutdown()
```

<a id="sym-1126649"></a>

## FSMInstanceTypedElementDetailsObject::GetObject

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsInterface.cpp, строка 38 · function

```
UObject * FSMInstanceTypedElementDetailsObject::GetObject()
```

Возвращает результат InstanceProxyObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает InstanceProxyObject.Get()
```

<a id="sym-1126650"></a>

## FSMInstanceTypedElementDetailsObject::AddReferencedObjects

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsInterface.cpp, строка 43 · function

```
void FSMInstanceTypedElementDetailsObject::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 43–50

```
45 Если (USMInstanceProxyEditingObject* InstanceProxyObjectPtr = InstanceProxyObject.Get())
47   Вызывает Collector.AddReferencedObject(InstanceProxyObject)
48   Записывает в InstanceProxyObject значение InstanceProxyObjectPtr
```

<a id="sym-1126651"></a>

## USMInstanceElementDetailsInterface::GetDetailsObject

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsInterface.cpp, строка 56 · function

```
TUniquePtr<ITypedElementDetailsObject> USMInstanceElementDetailsInterface::GetDetailsObject(const FTypedElementHandle & InElementHandle)
```

AST · строки 56–64

```
58 Если (const FSMInstanceElementData* SMInstanceElement = InElementHandle.GetData<FSMInstanceElementData>())
60   Объявляет — FSMInstanceManager InstanceManager = SMInstanceElementDataUtil::GetSMInstanceFromHandleChecked(InElementHandle);
61   Возвращает MakeUnique<FSMInstanceTypedElementDetailsObject>(SMInstanceElement->InstanceElementId, InstanceManager.GetInstanceManager())
63 Возвращает nullptr
```

<a id="sym-1126652"></a>

## USMInstanceElementDetailsProxyObject::Initialize

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 16 · function

```
void USMInstanceElementDetailsProxyObject::Initialize(const FSMInstanceElementId & InSMInstanceElementId)
```

AST · строки 16–32

```
18 Записывает в ISMComponent значение InSMInstanceElementId.ISMComponent
19 Записывает в ISMInstanceId значение InSMInstanceElementId.InstanceId
21 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("USMInstanceElementDetailsProxyObject"), 0.1f, [this](float) { const bool bDidSyncInstance = SyncProxyStateFromInstance(); if (!bDidSyncInstance) { // The referenced instance is invalid, so mark this proxy as garbage so that the details panel stops using it MarkAsGarbage(); } return bDidSyncInstance; })
31 Вызывает SyncProxyStateFromInstance()
```

<a id="sym-1126653"></a>

## USMInstanceElementDetailsProxyObject::Initialize::__anon69fa6c830102

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 22 · function

```
USMInstanceElementDetailsProxyObject::Initialize::__anon69fa6c830102(float)
```

Лямбда AST · строки 22–30

```
21 Захват лямбды — [this]
23 Объявляет — const bool bDidSyncInstance = SyncProxyStateFromInstance();
24 Если (!bDidSyncInstance)
27   Вызывает MarkAsGarbage()
29 Возвращает bDidSyncInstance
```

<a id="sym-1126654"></a>

## USMInstanceElementDetailsProxyObject::Shutdown

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 34 · function

```
void USMInstanceElementDetailsProxyObject::Shutdown()
```

AST · строки 34–46

```
36 Если (TickHandle.IsValid())
38   Вызывает FTSTicker::RemoveTicker(TickHandle)
39   Вызывает TickHandle.Reset()
42 Вызывает ISMComponent.Reset()
43 Записывает в ISMInstanceId значение 0
45 Записывает в Transform значение FTransform::Identity
```

<a id="sym-1126655"></a>

## USMInstanceElementDetailsProxyObject::BeginDestroy

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 48 · function

```
void USMInstanceElementDetailsProxyObject::BeginDestroy()
```

AST · строки 48–53

```
50 Вызывает Super::BeginDestroy()
52 Вызывает Shutdown()
```

<a id="sym-1126656"></a>

## USMInstanceElementDetailsProxyObject::PostEditChangeChainProperty

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 55 · function

```
void USMInstanceElementDetailsProxyObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 55–96

```
57 Если (PropertyChangedEvent.Property)
59   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(USMInstanceElementDetailsProxyObject, Transform))
61     Если (FSMInstanceManager SMInstance = GetSMInstance())
63       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
65         Если (!bIsWithinInteractiveTransformEdit)
67           Вызывает SMInstance.NotifySMInstanceMovementStarted()
69         Записывает в bIsWithinInteractiveTransformEdit значение true
73       Вызывает SMInstance.SetSMInstanceTransform(Transform, /*bWorldSpace*/false, /*bMarkRenderStateDirty*/true)
75       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
77         Вызывает check(bIsWithinInteractiveTransformEdit)
78         Вызывает SMInstance.NotifySMInstanceMovementOngoing()
80       Иначе
82         Если (bIsWithinInteractiveTransformEdit)
84           Вызывает SMInstance.NotifySMInstanceMovementEnded()
86         Записывает в bIsWithinInteractiveTransformEdit значение false
89       Вызывает GUnrealEd->UpdatePivotLocationForSelection()
90       Вызывает GUnrealEd->RedrawLevelEditingViewports()
95 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1126657"></a>

## USMInstanceElementDetailsProxyObject::SyncProxyStateFromInstance

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 98 · function

```
bool USMInstanceElementDetailsProxyObject::SyncProxyStateFromInstance()
```

AST · строки 98–109

```
100 Если (FSMInstanceManager SMInstance = GetSMInstance())
103   Вызывает SMInstance.GetSMInstanceTransform(Transform, /*bWorldSpace*/false)
104   Возвращает true
107 Записывает в Transform значение FTransform::Identity
108 Возвращает false
```

<a id="sym-1126658"></a>

## USMInstanceElementDetailsProxyObject::GetSMInstance

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 111 · function

```
FSMInstanceManager USMInstanceElementDetailsProxyObject::GetSMInstance() const
```

AST · строки 111–115

```
113 Объявляет — const FSMInstanceId SMInstanceId = FSMInstanceElementIdMap::Get().GetSMInstanceIdFromSMInstanceElementId(FSMInstanceElementId{ ISMComponent.Get(), ISMInstanceId });
114 Возвращает FSMInstanceManager(SMInstanceId, SMInstanceElementDataUtil::GetSMInstanceManager(SMInstanceId))
```

<a id="sym-1126659"></a>

## FSMInstanceElementDetailsProxyObjectNameEditSink::GetSupportedClass

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 117 · function

```
UClass * FSMInstanceElementDetailsProxyObjectNameEditSink::GetSupportedClass() const
```

Возвращает результат USMInstanceElementDetailsProxyObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает USMInstanceElementDetailsProxyObject::StaticClass()
```

<a id="sym-1126660"></a>

## FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectDisplayName

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 122 · function

```
FText FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectDisplayName(UObject * Object) const
```

AST · строки 122–137

```
124 Объявляет — USMInstanceElementDetailsProxyObject* ProxyObject = CastChecked<USMInstanceElementDetailsProxyObject>(Object);
125 Если (FSMInstanceManager SMInstance = ProxyObject->GetSMInstance())
127   Объявляет — FText DisplayName = SMInstance.GetSMInstanceDisplayName();
128   Если (DisplayName.IsEmpty())
130     Объявляет — const UStaticMesh* StaticMesh = SMInstance.GetISMComponent()->GetStaticMesh();
131     Объявляет — const FText OwnerDisplayName = FText::FromString(StaticMesh ? StaticMesh->GetName() : SMInstance.GetISMComponent()->GetName());
132     Записывает в DisplayName значение FText::Format(LOCTEXT("ProxyObjectDisplayNameFmt", "{0} - Instance {1}"), OwnerDisplayName, SMInstance.GetInstanceId().InstanceIndex)
134   Возвращает DisplayName
136 Возвращает FText()
```

<a id="sym-1126661"></a>

## FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectNameTooltip

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.cpp, строка 139 · function

```
FText FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectNameTooltip(UObject * Object) const
```

AST · строки 139–153

```
141 Объявляет — USMInstanceElementDetailsProxyObject* ProxyObject = CastChecked<USMInstanceElementDetailsProxyObject>(Object);
142 Если (FSMInstanceManager SMInstance = ProxyObject->GetSMInstance())
144   Объявляет — FText Tooltip = SMInstance.GetSMInstanceTooltip();
145   Если (Tooltip.IsEmpty())
147     Объявляет — const FText OwnerDisplayPath = FText::FromString(SMInstance.GetISMComponent()->GetPathName(SMInstance.GetISMComponent()->GetWorld()));
148     Записывает в Tooltip значение FText::Format(LOCTEXT("ProxyObjectTooltipFmt", "Instance {0} on {1}"), SMInstance.GetInstanceId().InstanceIndex, OwnerDisplayPath)
150   Возвращает Tooltip
152 Возвращает FText()
```

<a id="sym-1126662"></a>

## USMInstanceElementDetailsProxyObject::Initialize

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 20 · prototype

```
void USMInstanceElementDetailsProxyObject::Initialize(const FSMInstanceElementId & InSMInstanceElementId)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126652)

<a id="sym-1126663"></a>

## USMInstanceElementDetailsProxyObject::Shutdown

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 21 · prototype

```
void USMInstanceElementDetailsProxyObject::Shutdown()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126654)

<a id="sym-1126664"></a>

## USMInstanceElementDetailsProxyObject::BeginDestroy

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 24 · prototype

```
void USMInstanceElementDetailsProxyObject::BeginDestroy()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126655)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1126665"></a>

## USMInstanceElementDetailsProxyObject::PostEditChangeChainProperty

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 25 · prototype

```
void USMInstanceElementDetailsProxyObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126656)

<a id="sym-1126666"></a>

## USMInstanceElementDetailsProxyObject::SyncProxyStateFromInstance

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 31 · prototype

```
bool USMInstanceElementDetailsProxyObject::SyncProxyStateFromInstance()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126657)

<a id="sym-1126667"></a>

## USMInstanceElementDetailsProxyObject::GetSMInstance

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 33 · prototype

```
FSMInstanceManager USMInstanceElementDetailsProxyObject::GetSMInstance() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126658)

<a id="sym-1126668"></a>

## FSMInstanceElementDetailsProxyObjectNameEditSink::GetSupportedClass

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 46 · prototype

```
UClass * FSMInstanceElementDetailsProxyObjectNameEditSink::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126659)

<a id="sym-1126669"></a>

## FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectDisplayName

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 48 · prototype

```
FText FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectDisplayName(UObject * Object) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126660)

<a id="sym-1126670"></a>

## FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectNameTooltip

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementDetailsProxyObject.h, строка 50 · prototype

```
FText FSMInstanceElementDetailsProxyObjectNameEditSink::GetObjectNameTooltip(UObject * Object) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126661)

<a id="sym-1126671"></a>

## FSMInstanceElementTransactedElement::CloneImpl

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 16 · function

```
TUniquePtr<ITypedElementTransactedElement> FSMInstanceElementTransactedElement::CloneImpl() const
```

AST · строки 16–19

```
18 Возвращает MakeUnique<FSMInstanceElementTransactedElement>(*this)
```

<a id="sym-1126672"></a>

## FSMInstanceElementTransactedElement::GetElementImpl

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 21 · function

```
FTypedElementHandle FSMInstanceElementTransactedElement::GetElementImpl() const
```

AST · строки 21–27

```
23 Объявляет — FSMInstanceId SMInstanceId = FSMInstanceElementIdMap::Get().GetSMInstanceIdFromSMInstanceElementId(FSMInstanceElementId{ ISMComponentPtr.Get(/*bEvenIfPendingKill*/true), InstanceId });
24 Возвращает SMInstanceId ? UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(SMInstanceId) : FTypedElementHandle()
```

<a id="sym-1126673"></a>

## FSMInstanceElementTransactedElement::SetElementImpl

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 29 · function

```
void FSMInstanceElementTransactedElement::SetElementImpl(const FTypedElementHandle & InElementHandle)
```

AST · строки 29–34

```
31 Объявляет — const FSMInstanceElementData& SMInstanceElementData = InElementHandle.GetDataChecked<FSMInstanceElementData>();
32 Записывает в ISMComponentPtr значение SMInstanceElementData.InstanceElementId.ISMComponent
33 Записывает в InstanceId значение SMInstanceElementData.InstanceElementId.InstanceId
```

<a id="sym-1126674"></a>

## FSMInstanceElementTransactedElement::SerializeImpl

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 36 · function

```
void FSMInstanceElementTransactedElement::SerializeImpl(FArchive & InArchive)
```

AST · строки 36–40

```
38 Операция — InArchive << ISMComponentPtr
39 Операция — InArchive << InstanceId
```

<a id="sym-1126675"></a>

## USMInstanceElementEditorSelectionInterface::IsElementSelected

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 46 · function

```
bool USMInstanceElementEditorSelectionInterface::IsElementSelected(const FTypedElementHandle & InElementHandle,const FTypedElementListConstPtr & SelectionSetPtr,const FTypedElementIsSelectedOptions & InSelectionOptions)
```

AST · строки 46–76

```
48 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
50 Если (SMInstance && SelectionSetPtr && SelectionSetPtr->Num() > 0)
53   Объявляет — bool bIsSelected = false;
54   Вызывает SMInstance.ForEachSMInstanceInSelectionGroup([&InSelectionOptions, &SelectionSetPtr, &bIsSelected](FSMInstanceId GroupSMInstance) { if (FTypedElementHandle GroupSMInstanceElement = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(GroupSMInstance, /*bAllowCreate*/false)) { if (SelectionSetPtr->Contains(GroupSMInstanceElement)) { bIsSelected = true; } else if (InSelectionOptions.AllowIndirect()) { if (FTypedElementHandle ISMComponentElement = UEngineElementsLibrary::AcquireEditorComponentElementHandle(GroupSMInstance.ISMComponent, /*bAllowCreate*/false)) { bIsSelected = SelectionSetPtr->Contains(ISMComponentElement); } } } return !bIsSelected; })
72   Возвращает bIsSelected
75 Возвращает false
```

<a id="sym-1126676"></a>

## USMInstanceElementEditorSelectionInterface::IsElementSelected::__anon28f0d7220102

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 55 · function

```
USMInstanceElementEditorSelectionInterface::IsElementSelected::__anon28f0d7220102(FSMInstanceId GroupSMInstance)
```

Лямбда AST · строки 55–71

```
54 Захват лямбды — [&InSelectionOptions, &SelectionSetPtr, &bIsSelected]
56 Если (FTypedElementHandle GroupSMInstanceElement = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(GroupSMInstance, /*bAllowCreate*/false))
58   Если (SelectionSetPtr->Contains(GroupSMInstanceElement))
60     Записывает в bIsSelected значение true
62   Иначе
62     Если (InSelectionOptions.AllowIndirect())
64       Если (FTypedElementHandle ISMComponentElement = UEngineElementsLibrary::AcquireEditorComponentElementHandle(GroupSMInstance.ISMComponent, /*bAllowCreate*/false))
66         Записывает в bIsSelected значение SelectionSetPtr->Contains(ISMComponentElement)
70 Возвращает !bIsSelected
```

<a id="sym-1126677"></a>

## USMInstanceElementEditorSelectionInterface::SelectElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 78 · function

```
bool USMInstanceElementEditorSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & SelectionSetPtr,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 78–110

```
80 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
82 Если (SMInstance && SelectionSetPtr && SelectionSetPtr->Num() > 0)
85   Объявляет — bool bIsSelected = false;
86   Вызывает SMInstance.ForEachSMInstanceInSelectionGroup([&SelectionSetPtr, &bIsSelected](FSMInstanceId GroupSMInstance) { if (FTypedElementHandle GroupSMInstanceElement = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(GroupSMInstance, /*bAllowCreate*/false)) { if (SelectionSetPtr->Contains(GroupSMInstanceElement)) { bIsSelected = true; } } return !bIsSelected; })
97   Если (bIsSelected)
99     Возвращает false
103 Если (SMInstance && SelectionSetPtr && SelectionSetPtr->Add(InElementHandle))
105   Вызывает SMInstance.NotifySMInstanceSelectionChanged(/*bIsSelected*/true)
106   Возвращает true
109 Возвращает false
```

<a id="sym-1126678"></a>

## USMInstanceElementEditorSelectionInterface::SelectElement::__anon28f0d7220202

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 87 · function

```
USMInstanceElementEditorSelectionInterface::SelectElement::__anon28f0d7220202(FSMInstanceId GroupSMInstance)
```

Лямбда AST · строки 87–96

```
86 Захват лямбды — [&SelectionSetPtr, &bIsSelected]
88 Если (FTypedElementHandle GroupSMInstanceElement = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(GroupSMInstance, /*bAllowCreate*/false))
90   Если (SelectionSetPtr->Contains(GroupSMInstanceElement))
92     Записывает в bIsSelected значение true
95 Возвращает !bIsSelected
```

<a id="sym-1126679"></a>

## USMInstanceElementEditorSelectionInterface::DeselectElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 112 · function

```
bool USMInstanceElementEditorSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & SelectionSetPtr,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 112–139

```
114 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
116 Если (SMInstance && SelectionSetPtr && SelectionSetPtr->Num() > 0)
118   Объявляет — bool bSelectionChanged = false;
121   Вызывает SMInstance.ForEachSMInstanceInSelectionGroup([&SelectionSetPtr, &bSelectionChanged](FSMInstanceId GroupSMInstance) { if (FTypedElementHandle GroupSMInstanceElement = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(GroupSMInstance, /*bAllowCreate*/false)) { bSelectionChanged |= SelectionSetPtr->Remove(GroupSMInstanceElement); } return true; })
130   Если (bSelectionChanged)
132     Вызывает SMInstance.NotifySMInstanceSelectionChanged(/*bIsSelected*/false)
135   Возвращает bSelectionChanged
138 Возвращает false
```

<a id="sym-1126680"></a>

## USMInstanceElementEditorSelectionInterface::DeselectElement::__anon28f0d7220302

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 122 · function

```
USMInstanceElementEditorSelectionInterface::DeselectElement::__anon28f0d7220302(FSMInstanceId GroupSMInstance)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [&SelectionSetPtr, &bSelectionChanged]
123 Если (FTypedElementHandle GroupSMInstanceElement = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(GroupSMInstance, /*bAllowCreate*/false))
125   Обновляет bSelectionChanged операцией |= с SelectionSetPtr->Remove(GroupSMInstanceElement)
127 Возвращает true
```

<a id="sym-1126681"></a>

## USMInstanceElementEditorSelectionInterface::ShouldPreventTransactions

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 141 · function

```
bool USMInstanceElementEditorSelectionInterface::ShouldPreventTransactions(const FTypedElementHandle & InElementHandle)
```

AST · строки 141–145

```
143 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
144 Возвращает SMInstance && UObjectElementEditorSelectionInterface::ShouldObjectPreventTransactions(SMInstance.GetISMComponent())
```

<a id="sym-1126682"></a>

## USMInstanceElementEditorSelectionInterface::CreateTransactedElementImpl

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorSelectionInterface.cpp, строка 147 · function

```
TUniquePtr<ITypedElementTransactedElement> USMInstanceElementEditorSelectionInterface::CreateTransactedElementImpl()
```

AST · строки 147–150

```
149 Возвращает MakeUnique<FSMInstanceElementTransactedElement>()
```

<a id="sym-1126683"></a>

## USMInstanceElementEditorWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 15 · function

```
bool USMInstanceElementEditorWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 15–19

```
17 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
18 Возвращает SMInstance && SMInstance.CanDeleteSMInstance()
```

<a id="sym-1126684"></a>

## USMInstanceElementEditorWorldInterface::DeleteElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 21 · function

```
bool USMInstanceElementEditorWorldInterface::DeleteElement(const FTypedElementHandle & InElementHandle,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 21–33

```
23 Если (const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
25   Если (SMInstance.CanDeleteSMInstance())
27     Вызывает InSelectionSet->DeselectElement(InElementHandle, FTypedElementSelectionOptions())
28     Возвращает SMInstance.DeleteSMInstance()
32 Возвращает false
```

<a id="sym-1126685"></a>

## USMInstanceElementEditorWorldInterface::DeleteElements

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 35 · function

```
bool USMInstanceElementEditorWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 35–68

```
37 Объявляет — const TArray<FSMInstanceManager> SMInstancesToDelete = SMInstanceElementDataUtil::GetSMInstancesFromHandles(InElementHandles);
39 Если (SMInstancesToDelete.Num() > 0)
42   Объявляет — TMap<ISMInstanceManager*, TArray<FSMInstanceId>> BatchedInstancesToDelete;
43   Перебор — for (const FSMInstanceManager& SMInstance : SMInstancesToDelete)
45     Если (SMInstance.CanDeleteSMInstance())
47       Объявляет — TArray<FSMInstanceId>& InstanceIds = BatchedInstancesToDelete.FindOrAdd(SMInstance.GetInstanceManager());
48       Вызывает InstanceIds.Add(SMInstance.GetInstanceId())
52   Объявляет — bool bDidDelete = false;
54   Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*InSelectionSet->GetElementList());
55   Перебор — for (TTuple<ISMInstanceManager*, TArray<FSMInstanceId>>& BatchedInstancesToDeletePair : BatchedInstancesToDelete)
57     Перебор — for (const FSMInstanceId& InstanceId : BatchedInstancesToDeletePair.Value)
59       Вызывает InSelectionSet->DeselectElement(UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(InstanceId), FTypedElementSelectionOptions())
61     Обновляет bDidDelete операцией |= с BatchedInstancesToDeletePair.Key->DeleteSMInstances(BatchedInstancesToDeletePair.Value)
64   Возвращает bDidDelete
67 Возвращает false
```

<a id="sym-1126686"></a>

## USMInstanceElementEditorWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 70 · function

```
bool USMInstanceElementEditorWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 70–74

```
72 Объявляет — const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle);
73 Возвращает SMInstance && SMInstance.CanDuplicateSMInstance()
```

<a id="sym-1126687"></a>

## USMInstanceElementEditorWorldInterface::DuplicateElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 76 · function

```
FTypedElementHandle USMInstanceElementEditorWorldInterface::DuplicateElement(const FTypedElementHandle & InElementHandle,UWorld * InWorld,const FVector & InLocationOffset)
```

AST · строки 76–103

```
78 Если (const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
80   Если (SMInstance.CanDuplicateSMInstance())
82     Объявляет — FSMInstanceId NewInstanceId;
83     Если (SMInstance.DuplicateSMInstance(NewInstanceId))
85       Объявляет — const bool bOffsetIsZero = InLocationOffset.IsZero();
87       Если (!bOffsetIsZero)
89         Объявляет — ISMInstanceManager* InstanceManager = SMInstance.GetInstanceManager();
91         Объявляет — FTransform NewInstanceTransform = FTransform::Identity;
92         Вызывает InstanceManager->GetSMInstanceTransform(NewInstanceId, NewInstanceTransform, /*bWorldSpace*/false)
93         Вызывает NewInstanceTransform.SetTranslation(NewInstanceTransform.GetTranslation() + InLocationOffset)
94         Вызывает InstanceManager->SetSMInstanceTransform(NewInstanceId, NewInstanceTransform, /*bWorldSpace*/false, /*bMarkRenderStateDirty*/true)
97       Возвращает UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(NewInstanceId)
102 Возвращает FTypedElementHandle()
```

<a id="sym-1126688"></a>

## USMInstanceElementEditorWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 105 · function

```
void USMInstanceElementEditorWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

AST · строки 105–145

```
107 Объявляет — const TArray<FSMInstanceManager> SMInstancesToDuplicate = SMInstanceElementDataUtil::GetSMInstancesFromHandles(InElementHandles);
109 Если (SMInstancesToDuplicate.Num() > 0)
112   Объявляет — TMap<ISMInstanceManager*, TArray<FSMInstanceId>> BatchedInstancesToDuplicate;
113   Перебор — for (const FSMInstanceManager& SMInstance : SMInstancesToDuplicate)
115     Если (SMInstance.CanDuplicateSMInstance())
117       Объявляет — TArray<FSMInstanceId>& InstanceIds = BatchedInstancesToDuplicate.FindOrAdd(SMInstance.GetInstanceManager());
118       Вызывает InstanceIds.Add(SMInstance.GetInstanceId())
122   Перебор — for (const TTuple<ISMInstanceManager*, TArray<FSMInstanceId>>& BatchedInstancesToDuplicatePair : BatchedInstancesToDuplicate)
124     Объявляет — TArray<FSMInstanceId> NewInstanceIds;
125     Если (BatchedInstancesToDuplicatePair.Key->DuplicateSMInstances(BatchedInstancesToDuplicatePair.Value, NewInstanceIds))
127       Объявляет — const bool bOffsetIsZero = InLocationOffset.IsZero();
129       Вызывает OutNewElements.Reserve(OutNewElements.Num() + NewInstanceIds.Num())
130       Перебор — for (const FSMInstanceId& NewInstanceId : NewInstanceIds)
132         Если (!bOffsetIsZero)
134           Объявляет — FTransform NewInstanceTransform = FTransform::Identity;
135           Вызывает BatchedInstancesToDuplicatePair.Key->GetSMInstanceTransform(NewInstanceId, NewInstanceTransform, /*bWorldSpace*/false)
136           Вызывает NewInstanceTransform.SetTranslation(NewInstanceTransform.GetTranslation() + InLocationOffset)
137           Вызывает BatchedInstancesToDuplicatePair.Key->SetSMInstanceTransform(NewInstanceId, NewInstanceTransform, /*bWorldSpace*/false, /*bMarkRenderStateDirty*/true)
140         Вызывает OutNewElements.Add(UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(NewInstanceId))
```

<a id="sym-1126689"></a>

## USMInstanceElementEditorWorldInterface::CanPromoteElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 147 · function

```
bool USMInstanceElementEditorWorldInterface::CanPromoteElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 147–158

```
149 Если (const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
151   Если (UWorld* ElementWorld = SMInstance.GetISMComponent()->GetWorld())
153     Возвращает !ElementWorld->IsGameWorld() && SMInstance.CanDeleteSMInstance()
157 Возвращает false
```

<a id="sym-1126690"></a>

## USMInstanceElementEditorWorldInterface::PromoteElement

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 160 · function

```
FTypedElementHandle USMInstanceElementEditorWorldInterface::PromoteElement(const FTypedElementHandle & InElementHandle,UWorld * OverrideWorld)
```

AST · строки 160–220

```
162 Объявляет — UWorld* World = OverrideWorld;
163 Если (CanPromoteElement(InElementHandle))
165   Если (const FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(InElementHandle))
167     Объявляет — UInstancedStaticMeshComponent* OldComponent = SMInstance.GetISMComponent();
168     Если (!World)
170       Записывает в World значение SMInstance.GetISMComponent()->GetWorld()
174     Объявляет — FActorSpawnParameters SpawnParams;
175     Записывает в SpawnParams.ObjectFlags значение RF_Transactional
176     Записывает в SpawnParams.OverrideLevel значение World->GetCurrentLevel()
178     Объявляет — AStaticMeshActor* StaticMeshActor = World->SpawnActor<AStaticMeshActor>(SpawnParams);
180     Объявляет — UStaticMeshComponent* NewComponent = StaticMeshActor->GetStaticMeshComponent();
183     Объявляет — FComponentReregisterContext ComponentRegisterContext(NewComponent);
184     Объявляет — FProperty* Property = UStaticMeshComponent::StaticClass()->PropertyLink;
185     Цикл с условием — while (Property)
187       Если (Property->HasAllPropertyFlags(CPF_Edit))
189         Объявляет — void* DestinationAddress = Property->ContainerPtrToValuePtr<void>(NewComponent);
190         Объявляет — void* SourceAddress = Property->ContainerPtrToValuePtr<void>(OldComponent);
191         Вызывает Property->CopyCompleteValue(DestinationAddress, SourceAddress)
194       Записывает в Property значение Property->PropertyLinkNext
198     Объявляет — FTransform WorldTransform;
199     Вызывает SMInstance.GetSMInstanceTransform(WorldTransform, /*bWorldSpace*/true)
200     Вызывает StaticMeshActor->SetActorTransform(WorldTransform)
203     Объявляет — int32 CustomDataStart = OldComponent->NumCustomDataFloats * SMInstance.GetISMInstanceIndex();
204     Цикл — for (int32 Index = 0; Index < OldComponent->NumCustomDataFloats; ++Index)
206       Объявляет — const float CustomData = OldComponent->PerInstanceSMCustomData[CustomDataStart + Index];
207       Вызывает NewComponent->SetCustomPrimitiveDataFloat(Index, CustomData)
210     Вызывает StaticMeshActor->PostEditChange()
211     Вызывает StaticMeshActor->PostEditMove(true)
213     Вызывает SMInstance.DeleteSMInstance()
215     Возвращает UEngineElementsLibrary::AcquireEditorActorElementHandle(StaticMeshActor)
219 Возвращает FTypedElementHandle()
```

<a id="sym-1126691"></a>

## USMInstanceElementEditorWorldInterface::IsElementInConvexVolume

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 222 · function

```
bool USMInstanceElementEditorWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement)
```

AST · строки 222–232

```
224 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(Handle);
226 Если (UInstancedStaticMeshComponent* Component = SMInstance.GetISMComponent())
228   Возвращает Component->IsInstanceTouchingSelectionFrustum(SMInstance.GetISMInstanceIndex(), InVolume, bMustEncompassEntireElement)
231 Возвращает false
```

<a id="sym-1126692"></a>

## USMInstanceElementEditorWorldInterface::IsElementInBox

Source/Editor/UnrealEd/Private/Elements/SMInstance/SMInstanceElementEditorWorldInterface.cpp, строка 234 · function

```
bool USMInstanceElementEditorWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement)
```

AST · строки 234–244

```
236 Объявляет — FSMInstanceManager SMInstance = SMInstanceElementDataUtil::GetSMInstanceFromHandle(Handle);
238 Если (UInstancedStaticMeshComponent* Component = SMInstance.GetISMComponent())
240   Возвращает Component->IsInstanceTouchingSelectionBox(SMInstance.GetISMInstanceIndex(), InBox, bMustEncompassEntireElement)
243 Возвращает false
```

<a id="sym-1126693"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 150 · prototype

```
DEFINE_LOG_CATEGORY(LogActorFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1126694"></a>

## FindActorAlignmentRotation

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 159 · function

```
FQuat FindActorAlignmentRotation(const FQuat & InActorRotation,const FVector & InModelAxis,const FVector & InWorldNormal,FQuat * OutDeltaRotation)
```

AST · строки 159–219

```
161 Объявляет — FVector TransformedModelAxis = InActorRotation.RotateVector(InModelAxis);
163 Объявляет — const auto InverseActorRotation = InActorRotation.Inverse();
164 Объявляет — const auto DestNormalModelSpace = InverseActorRotation.RotateVector(InWorldNormal);
166 Объявляет — FQuat DeltaRotation = FQuat::Identity;
167 Если (OutDeltaRotation)
169   Записывает в *OutDeltaRotation значение FQuat::Identity
172 Объявляет — const double VectorDot = InWorldNormal | TransformedModelAxis;
173 Если (1.f - FMath::Abs(VectorDot) <= KINDA_SMALL_NUMBER)
175   Если (VectorDot < 0.f)
178     Возвращает InActorRotation * FQuat::FindBetween(InModelAxis, DestNormalModelSpace)
181 Иначе
183   Объявляет — const FVector Z(0.f, 0.f, 1.f);
186   Объявляет — FVector PitchReferenceAxis = InverseActorRotation.RotateVector(Z);
187   Если (FMath::Abs(FVector::DotProduct(InModelAxis, PitchReferenceAxis)) > 0.7f)
189     Записывает в PitchReferenceAxis значение DestNormalModelSpace
193   Объявляет — const FVector OrthoPitchAxis = FVector::CrossProduct(PitchReferenceAxis, InModelAxis);
194   Объявляет — const double Pitch = FMath::Acos(PitchReferenceAxis | DestNormalModelSpace) - FMath::Acos(PitchReferenceAxis | InModelAxis);
196   Записывает в DeltaRotation значение FQuat(OrthoPitchAxis.GetSafeNormal(), Pitch)
197   Вызывает DeltaRotation.Normalize()
200   Записывает в TransformedModelAxis значение (InActorRotation * DeltaRotation).RotateVector(InModelAxis)
202   Объявляет — const float ParallelDotThreshold = 0.98f;
203   Если (!FVector::Coincident(InWorldNormal, TransformedModelAxis, ParallelDotThreshold))
205     Объявляет — const double Yaw = FMath::Atan2(InWorldNormal.X, InWorldNormal.Y) - FMath::Atan2(TransformedModelAxis.X, TransformedModelAxis.Y);
208     Объявляет — const FVector WorldYawAxis = (InActorRotation * DeltaRotation).Inverse().RotateVector(Z);
209     Обновляет DeltaRotation операцией *= с FQuat(WorldYawAxis, -Yaw)
212   Если (OutDeltaRotation)
214     Записывает в *OutDeltaRotation значение DeltaRotation
218 Возвращает InActorRotation * DeltaRotation
```

<a id="sym-1126695"></a>

## UActorFactory::UActorFactory

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 224 · function

```
UActorFactory::UActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 224–230

```
225 Инициализирует — : Super(ObjectInitializer)
227 Записывает в DisplayName значение LOCTEXT("DefaultName","Actor")
228 Записывает в bShowInEditorQuickMenu значение false
229 Записывает в bUsePlacementExtent значение true
```

<a id="sym-1126696"></a>

## UActorFactory::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 232 · function

```
bool UActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 232–248

```
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UActorFactory::CanCreateActorFrom)
236 Если (!AssetData.IsValid())
238   Возвращает true
241 Объявляет — UObject* DefaultActor = GetDefaultActor(AssetData);
242 Объявляет — FSoftObjectPath DefaultActorPath(DefaultActor);
243 Объявляет — FSoftObjectPath DefaultActorClassPath(DefaultActor->GetClass());
246 Возвращает AssetData.GetSoftObjectPath() == DefaultActorPath || AssetData.GetSoftObjectPath() == DefaultActorClassPath
```

<a id="sym-1126697"></a>

## UActorFactory::GetDefaultActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 250 · function

```
AActor * UActorFactory::GetDefaultActor(const FAssetData & AssetData)
```

AST · строки 250–254

```
252 Объявляет — UClass* DefaultActorClass = GetDefaultActorClass( AssetData );
253 Возвращает (DefaultActorClass ? DefaultActorClass->GetDefaultObject<AActor>() : nullptr)
```

<a id="sym-1126698"></a>

## UActorFactory::GetDefaultActorClass

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 256 · function

```
UClass * UActorFactory::GetDefaultActorClass(const FAssetData & AssetData)
```

AST · строки 256–277

```
258 Если (!NewActorClassName.IsEmpty())
260   Вызывает UE_LOGF(LogActorFactory, Log, "Loading ActorFactory Class %ls", *NewActorClassName)
261   Объявляет — UClass* NewActorClassCandidate = Cast<UClass>(StaticLoadObject(UClass::StaticClass(), nullptr, *NewActorClassName, nullptr, LOAD_NoWarn, nullptr));
262   Вызывает NewActorClassName.Empty()
263   Если (NewActorClassCandidate == nullptr)
265     Вызывает UE_LOGF(LogActorFactory, Warning, "ActorFactory Class LOAD FAILED - falling back to %ls", *GetNameSafe(*NewActorClass))
267   Иначе
267     Если (!NewActorClassCandidate->IsChildOf(AActor::StaticClass()))
269       Вызывает UE_LOGF(LogActorFactory, Warning, "ActorFactory Class loaded class %ls doesn't derive from Actor - falling back to %ls", *NewActorClassCandidate->GetName(), *GetNameSafe(*NewActorClass))
271     Иначе
273       Записывает в NewActorClass значение NewActorClassCandidate
276 Возвращает NewActorClass
```

<a id="sym-1126699"></a>

## UActorFactory::GetAssetFromActorInstance

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 279 · function

```
UObject * UActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 279–282

```
281 Возвращает nullptr
```

<a id="sym-1126700"></a>

## UActorFactory::AlignObjectToSurfaceNormal

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 284 · function

```
FQuat UActorFactory::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

AST · строки 284–295

```
286 Если (bUseSurfaceOrientation)
289   Возвращает FindActorAlignmentRotation(ActorRotation, FVector(-1.f, 0.f, 0.f), InSurfaceNormal)
291 Иначе
293   Возвращает FQuat::Identity
```

<a id="sym-1126701"></a>

## UActorFactory::CanPlaceElementsFromAssetData

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 297 · function

```
bool UActorFactory::CanPlaceElementsFromAssetData(const FAssetData & InAssetData)
```

AST · строки 297–312

```
299 Если (!InAssetData.IsValid())
301   Возвращает false
304 Объявляет — UClass* Class = InAssetData.GetClass();
305 Если (Class && (Class == GetDefaultActorClass(InAssetData)))
307   Возвращает true
310 Объявляет — FText TmpMsg;
311 Возвращает CanCreateActorFrom(InAssetData, TmpMsg)
```

<a id="sym-1126702"></a>

## UActorFactory::PrePlaceAsset

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 314 · function

```
bool UActorFactory::PrePlaceAsset(FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 314–317

```
316 Возвращает PreSpawnActor(InPlacementInfo.AssetToPlace.GetAsset(), InPlacementInfo.FinalizedTransform)
```

<a id="sym-1126703"></a>

## UActorFactory::PlaceAsset

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 319 · function

```
TArray<FTypedElementHandle> UActorFactory::PlaceAsset(const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 319–340

```
321 Объявляет — TArray<FTypedElementHandle> PlacedActorHandles;
322 Объявляет — FActorSpawnParameters SpawnParams;
323 Записывает в SpawnParams.Name значение InPlacementInfo.NameOverride
324 Записывает в SpawnParams.ObjectFlags значение InPlacementOptions.bIsCreatingPreviewElements ? EObjectFlags::RF_Transient : EObjectFlags::RF_Transactional
325 Записывает в SpawnParams.bTemporaryEditorActor значение InPlacementOptions.bIsCreatingPreviewElements
327 Объявляет — AActor* NewActor = CreateActor(InPlacementInfo.AssetToPlace.GetAsset(), InPlacementInfo.PreferredLevel.Get(), InPlacementInfo.FinalizedTransform, SpawnParams);
328 Если (NewActor)
330   Вызывает PlacedActorHandles.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(NewActor))
333   Если (InPlacementOptions.bIsCreatingPreviewElements)
335     Вызывает NewActor->SetActorEnableCollision(false)
339 Возвращает PlacedActorHandles
```

<a id="sym-1126704"></a>

## UActorFactory::PostPlaceAsset

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 342 · function

```
void UActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InElementHandles,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 342–365

```
344 Перебор — for (const FTypedElementHandle& PlacedElement : InElementHandles)
346   Если (TTypedElement<ITypedElementObjectInterface> ObjectInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementObjectInterface>(PlacedElement))
348     Если (AActor* CreatedActor = ObjectInterface.GetObjectAs<AActor>())
350       Объявляет — UObject* Asset = InPlacementInfo.AssetToPlace.GetAsset();
353       Если (InPlacementInfo.NameOverride.IsNone())
355         Вызывает FActorLabelUtilities::SetActorLabelUnique(CreatedActor, GetDefaultActorLabel(Asset))
358       Вызывает PostSpawnActor(Asset, CreatedActor)
360       Вызывает CreatedActor->PostEditChange()
361       Вызывает CreatedActor->PostEditMove(true)
```

<a id="sym-1126705"></a>

## UActorFactory::GetAssetDataFromElementHandle

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 367 · function

```
FAssetData UActorFactory::GetAssetDataFromElementHandle(const FTypedElementHandle & InHandle)
```

AST · строки 367–400

```
369 Если (!InHandle.IsSet())
371   Возвращает FAssetData()
375 Если (TTypedElement<ITypedElementObjectInterface> ElementObjectInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementObjectInterface>(InHandle))
377   Если (AActor* RawElementActorPtr = ElementObjectInterface.GetObjectAs<AActor>(GetDefaultActorClass(FAssetData())))
379     Если (UObject* WrappedAssetObject = GetAssetFromActorInstance(RawElementActorPtr))
381       Возвращает FAssetData(WrappedAssetObject)
387 Если (TTypedElement<ITypedElementAssetDataInterface> AssetDataInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementAssetDataInterface>(InHandle))
389   Объявляет — TArray<FAssetData> ContentAssetDatas = AssetDataInterface.GetAllReferencedAssetDatas();
390   Перебор — for (FAssetData& AssetData : ContentAssetDatas)
392     Если (CanPlaceElementsFromAssetData(AssetData))
394       Возвращает MoveTemp(AssetData)
399 Возвращает FAssetData()
```

<a id="sym-1126706"></a>

## UActorFactory::BeginPlacement

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 402 · function

```
void UActorFactory::BeginPlacement(const FPlacementOptions & InPlacementOptions)
```

AST · строки 402–404

```
403 Пустое тело функции.
```

<a id="sym-1126707"></a>

## UActorFactory::EndPlacement

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 406 · function

```
void UActorFactory::EndPlacement(TArrayView<const FTypedElementHandle> InPlacedElements,const FPlacementOptions & InPlacementOptions)
```

AST · строки 406–408

```
407 Пустое тело функции.
```

<a id="sym-1126708"></a>

## UActorFactory::FactorySettingsObjectForPlacement

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 410 · function

```
UInstancedPlacemenClientSettings * UActorFactory::FactorySettingsObjectForPlacement(const FAssetData & InAssetData,const FPlacementOptions & InPlacementOptions)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 410–413

```
412 Возвращает nullptr
```

<a id="sym-1126709"></a>

## UActorFactory::CreateActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 415 · function

```
AActor * UActorFactory::CreateActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 415–439

```
417 Объявляет — AActor* NewActor = nullptr;
419 Объявляет — FTransform Transform(InTransform);
420 Если (PreSpawnActor(InAsset, Transform))
422   Записывает в NewActor значение SpawnActor(InAsset, InLevel, Transform, InSpawnParams)
424   Если (NewActor)
427     Если ((InAsset != nullptr) && (InSpawnParams.Name == NAME_None))
429       Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, GetDefaultActorLabel(InAsset))
432     Вызывает PostSpawnActor(InAsset, NewActor)
433     Вызывает NewActor->PostEditChange()
434     Вызывает NewActor->PostEditMove(true)
438 Возвращает NewActor
```

<a id="sym-1126710"></a>

## UActorFactory::ValidateSpawnActorLevel

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 441 · function

```
ULevel * UActorFactory::ValidateSpawnActorLevel(ULevel * InLevel,const FActorSpawnParameters & InSpawnParams) const
```

AST · строки 441–457

```
443 Объявляет — ULevel* LocalLevel = InLevel;
444 Если (InLevel != nullptr)
447   Вызывает ensure((InSpawnParams.OverrideLevel == nullptr) || (InSpawnParams.OverrideLevel == InLevel))
449 Иначе
452   Вызывает ensure(InSpawnParams.OverrideLevel != nullptr)
453   Записывает в LocalLevel значение InSpawnParams.OverrideLevel
456 Возвращает LocalLevel
```

<a id="sym-1126711"></a>

## UActorFactory::PreSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 459 · function

```
bool UActorFactory::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

AST · строки 459–465

```
461 Вызывает UE_LOGF(LogActorFactory, Log, "Actor Factory attempting to spawn %ls", *Asset->GetFullName())
464 Возвращает true
```

<a id="sym-1126712"></a>

## UActorFactory::SpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 467 · function

```
AActor * UActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 467–497

```
470 Объявляет — TUniquePtr<FScopedOverrideSpawningLevelMountPointObject> ScopeSpawningMountPoint;
471 Если (!ULevel::GetOverrideSpawningLevelMountPointObject())
473   Записывает в ScopeSpawningMountPoint значение MakeUnique<FScopedOverrideSpawningLevelMountPointObject>(InAsset)
476 Объявляет — ULevel* LocalLevel = ValidateSpawnActorLevel(InLevel, InSpawnParams);
478 Объявляет — AActor* DefaultActor = GetDefaultActor(FAssetData(InAsset));
479 Если ((DefaultActor != nullptr) && (LocalLevel != nullptr))
481   Объявляет — FActorSpawnParameters SpawnParamsCopy(InSpawnParams);
482   Записывает в SpawnParamsCopy.OverrideLevel значение LocalLevel
484   Объявляет — const bool bIsCreatingPreviewElements = FLevelEditorViewportClient::IsDroppingPreviewActor();
485   Объявляет — bool bIsPlacementSystemCreatingPreviewElements = false;
486   Если (UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>())
488     Записывает в bIsPlacementSystemCreatingPreviewElements значение PlacementSubsystem->IsCreatingPreviewElements()
490   Обновляет SpawnParamsCopy.bTemporaryEditorActor операцией |= с bIsCreatingPreviewElements || bIsPlacementSystemCreatingPreviewElements
491   Обновляет SpawnParamsCopy.bHideFromSceneOutliner операцией |= с bIsPlacementSystemCreatingPreviewElements
493   Возвращает LocalLevel->OwningWorld->SpawnActor(DefaultActor->GetClass(), &InTransform, SpawnParamsCopy)
496 Возвращает nullptr
```

<a id="sym-1126713"></a>

## UActorFactory::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 499 · function

```
void UActorFactory::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 499–502

```
501 Вызывает UE_LOGF(LogActorFactory, Log, "Actor Factory spawned %ls as actor: %ls", *Asset->GetFullName(), *NewActor->GetFullName())
```

<a id="sym-1126714"></a>

## UActorFactory::GetDefaultActorLabel

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 504 · function

```
FString UActorFactory::GetDefaultActorLabel(UObject * Asset) const
```

AST · строки 504–522

```
506 Объявляет — UClass* PotentialActorClass = nullptr;
507 Если (UBlueprint* Blueprint = Cast<UBlueprint>(Asset))
509   Записывает в PotentialActorClass значение Blueprint->GeneratedClass
511 Иначе
513   Записывает в PotentialActorClass значение Cast<UClass>(Asset)
516 Если (PotentialActorClass && PotentialActorClass->IsChildOf<AActor>())
518   Возвращает GetDefault<AActor>(PotentialActorClass)->GetDefaultActorLabel()
521 Возвращает Asset->GetName()
```

<a id="sym-1126715"></a>

## UActorFactoryStaticMesh::UActorFactoryStaticMesh

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 528 · function

```
UActorFactoryStaticMesh::UActorFactoryStaticMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 528–534

```
529 Инициализирует — : Super(ObjectInitializer)
531 Записывает в DisplayName значение LOCTEXT("StaticMeshDisplayName", "Static Mesh")
532 Записывает в NewActorClass значение AStaticMeshActor::StaticClass()
533 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126716"></a>

## UActorFactoryStaticMesh::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 536 · function

```
bool UActorFactoryStaticMesh::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 536–545

```
538 Если ( !AssetData.IsValid() || !AssetData.IsInstanceOf( UStaticMesh::StaticClass() ) )
540   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoStaticMesh", "A valid static mesh must be specified.")
541   Возвращает false
544 Возвращает true
```

<a id="sym-1126717"></a>

## UActorFactoryStaticMesh::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 547 · function

```
void UActorFactoryStaticMesh::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 547–568

```
549 Вызывает Super::PostSpawnActor(Asset, NewActor)
551 Объявляет — UStaticMesh* StaticMesh = CastChecked<UStaticMesh>(Asset);
554 Объявляет — AStaticMeshActor* StaticMeshActor = CastChecked<AStaticMeshActor>( NewActor );
555 Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
556 Вызывает check(StaticMeshComponent)
558 Вызывает StaticMeshComponent->UnregisterComponent()
560 Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
561 Если (StaticMesh->GetRenderData())
563   Записывает в StaticMeshComponent->StaticMeshDerivedDataKey значение StaticMesh->GetRenderData()->DerivedDataKey
567 Вызывает StaticMeshComponent->RegisterComponent()
```

<a id="sym-1126718"></a>

## UActorFactoryStaticMesh::GetAssetFromActorInstance

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 570 · function

```
UObject * UActorFactoryStaticMesh::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 570–577

```
572 Вызывает check(Instance->IsA(NewActorClass))
573 Объявляет — AStaticMeshActor* SMA = CastChecked<AStaticMeshActor>(Instance);
575 Вызывает check(SMA->GetStaticMeshComponent())
576 Возвращает SMA->GetStaticMeshComponent()->GetStaticMesh()
```

<a id="sym-1126719"></a>

## UActorFactoryStaticMesh::AlignObjectToSurfaceNormal

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 579 · function

```
FQuat UActorFactoryStaticMesh::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

AST · строки 579–583

```
582 Возвращает FindActorAlignmentRotation(ActorRotation, FVector(0.f, 0.f, 1.f), InSurfaceNormal)
```

<a id="sym-1126720"></a>

## UActorFactoryBasicShape::UActorFactoryBasicShape

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 595 · function

```
UActorFactoryBasicShape::UActorFactoryBasicShape(const FObjectInitializer & ObjectInitializer)
```

AST · строки 595–601

```
596 Инициализирует — : Super(ObjectInitializer)
598 Записывает в DisplayName значение LOCTEXT("UActorFactoryBasicShapeDisplayName", "Basic Shape")
599 Записывает в NewActorClass значение AStaticMeshActor::StaticClass()
600 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126721"></a>

## UActorFactoryBasicShape::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 603 · function

```
bool UActorFactoryBasicShape::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 603–612

```
605 Объявляет — FSoftObjectPath AssetPath = AssetData.GetSoftObjectPath();
606 Если (AssetData.IsValid() && (AssetPath == BasicCube || AssetPath == BasicSphere || AssetPath == BasicCone || AssetPath == BasicCylinder || AssetPath == BasicPlane) )
608   Возвращает true
611 Возвращает false
```

<a id="sym-1126722"></a>

## UActorFactoryBasicShape::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 614 · function

```
void UActorFactoryBasicShape::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 614–639

```
620 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset))
622   Вызывает Super::PostSpawnActor(Asset, NewActor)
625   Объявляет — AStaticMeshActor* StaticMeshActor = CastChecked<AStaticMeshActor>(NewActor);
626   Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
628   Если (StaticMeshComponent)
630     Вызывает StaticMeshComponent->UnregisterComponent()
632     Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
633     Записывает в StaticMeshComponent->StaticMeshDerivedDataKey значение StaticMesh->GetRenderData()->DerivedDataKey
634     Вызывает StaticMeshComponent->SetMaterial(0, LoadObject<UMaterial>(nullptr, TEXT("/Engine/BasicShapes/BasicShapeMaterial.BasicShapeMaterial")))
636     Вызывает StaticMeshComponent->RegisterComponent()
```

<a id="sym-1126723"></a>

## UActorFactoryDeferredDecal::UActorFactoryDeferredDecal

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 645 · function

```
UActorFactoryDeferredDecal::UActorFactoryDeferredDecal(const FObjectInitializer & ObjectInitializer)
```

AST · строки 645–651

```
646 Инициализирует — : Super(ObjectInitializer)
648 Записывает в DisplayName значение LOCTEXT("DecalDisplayName", "Decal")
649 Записывает в NewActorClass значение ADecalActor::StaticClass()
650 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126724"></a>

## UActorFactoryDeferredDecal::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 653 · function

```
bool UActorFactoryDeferredDecal::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 653–711

```
656 Если ( UActorFactory::CanCreateActorFrom( AssetData, OutErrorMsg ) )
658   Возвращает true
662 Если ( !AssetData.IsInstanceOf( UMaterialInterface::StaticClass() ) )
664   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoMaterial", "A valid material must be specified.")
665   Возвращает false
668 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
669 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
671 Объявляет — uint32 SanityCheck = 0;
672 Объявляет — FAssetData CurrentAssetData = AssetData;
673 Цикл с условием — while( SanityCheck < 1000 && !CurrentAssetData.IsInstanceOf( UMaterial::StaticClass() ) )
675   Объявляет — const FString ObjectPath = CurrentAssetData.GetTagValueRef<FString>( "Parent" );
676   Если ( ObjectPath.IsEmpty() )
678     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoMaterial", "A valid material must be specified.")
679     Возвращает false
682   Записывает в CurrentAssetData значение AssetRegistry.GetAssetByObjectPath( FSoftObjectPath(ObjectPath) )
683   Если ( !CurrentAssetData.IsValid() )
685     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoMaterial", "A valid material must be specified.")
686     Возвращает false
689   Операция — ++SanityCheck
692 Если ( SanityCheck >= 1000 )
694   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "RecursiveParentMaterial", "The specified material must not have a recursive parent.")
695   Возвращает false
698 Если ( !CurrentAssetData.IsInstanceOf( UMaterial::StaticClass() ) )
700   Возвращает false
703 Объявляет — const FString MaterialDomain = CurrentAssetData.GetTagValueRef<FString>( "MaterialDomain" );
704 Если ( MaterialDomain != TEXT("MD_DeferredDecal") )
706   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NotDecalMaterial", "Only materials with a material domain of DeferredDecal can be specified.")
707   Возвращает false
710 Возвращает true
```

<a id="sym-1126725"></a>

## UActorFactoryDeferredDecal::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 713 · function

```
void UActorFactoryDeferredDecal::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 713–741

```
715 Вызывает Super::PostSpawnActor(Asset, NewActor)
717 Объявляет — UMaterialInterface* Material = GetMaterial( Asset );
719 Если (Material != nullptr )
722   Объявляет — UDecalComponent* DecalComponent = nullptr;
723   Перебор — for (UActorComponent* Component : NewActor->GetComponents())
725     Если (UDecalComponent* DecalComp = Cast<UDecalComponent>(Component))
727       Записывает в DecalComponent значение DecalComp
728       Выходит из ближайшего цикла или switch — break;
732   Вызывает check(DecalComponent)
734   Вызывает DecalComponent->UnregisterComponent()
736   Вызывает DecalComponent->SetDecalMaterial(Material)
739   Вызывает DecalComponent->RegisterComponent()
```

<a id="sym-1126726"></a>

## UActorFactoryDeferredDecal::GetMaterial

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 743 · function

```
UMaterialInterface * UActorFactoryDeferredDecal::GetMaterial(UObject * Asset) const
```

AST · строки 743–752

```
745 Объявляет — UMaterialInterface* TargetMaterial = Cast<UMaterialInterface>( Asset );
747 Возвращает TargetMaterial && TargetMaterial->GetMaterial() && TargetMaterial->GetMaterial()->MaterialDomain == MD_DeferredDecal ? TargetMaterial : nullptr
```

<a id="sym-1126727"></a>

## UActorFactoryTextRender::UActorFactoryTextRender

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 757 · function

```
UActorFactoryTextRender::UActorFactoryTextRender(const FObjectInitializer & ObjectInitializer)
```

AST · строки 757–764

```
758 Инициализирует — : Super(ObjectInitializer)
761 Записывает в DisplayName значение LOCTEXT("TextRenderDisplayName", "Text Render")
762 Записывает в NewActorClass значение ATextRenderActor::StaticClass()
763 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126728"></a>

## UActorFactoryEmitter::UActorFactoryEmitter

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 769 · function

```
UActorFactoryEmitter::UActorFactoryEmitter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 769–774

```
770 Инициализирует — : Super(ObjectInitializer)
772 Записывает в DisplayName значение LOCTEXT("EmitterDisplayName", "Emitter")
773 Записывает в NewActorClass значение AEmitter::StaticClass()
```

<a id="sym-1126729"></a>

## UActorFactoryEmitter::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 776 · function

```
bool UActorFactoryEmitter::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 776–785

```
778 Если ( !AssetData.IsValid() || !AssetData.IsInstanceOf( UParticleSystem::StaticClass() ) )
780   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoParticleSystem", "A valid particle system must be specified.")
781   Возвращает false
784 Возвращает true
```

<a id="sym-1126730"></a>

## UActorFactoryEmitter::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 787 · function

```
void UActorFactoryEmitter::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 787–812

```
789 Вызывает Super::PostSpawnActor(Asset, NewActor)
791 Объявляет — UParticleSystem* ParticleSystem = CastChecked<UParticleSystem>(Asset);
792 Объявляет — AEmitter* NewEmitter = CastChecked<AEmitter>(NewActor);
795 Вызывает NewEmitter->GetParticleSystemComponent()->UnregisterComponent()
798 Вызывает NewEmitter->SetTemplate(ParticleSystem)
801 Если (NewEmitter->GetWorld()->HasBegunPlay() && NewEmitter->GetWorld()->GetNetMode() != NM_Client)
803   Вызывает NewEmitter->SetReplicates(true)
804   Записывает в NewEmitter->bAlwaysRelevant значение true
805   Вызывает NewEmitter->SetNetUpdateFrequency(0.1f)
807   Вызывает NewEmitter->SetTemplate(ParticleSystem)
811 Вызывает NewEmitter->GetParticleSystemComponent()->RegisterComponent()
```

<a id="sym-1126731"></a>

## UActorFactoryEmitter::GetAssetFromActorInstance

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 814 · function

```
UObject * UActorFactoryEmitter::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 814–826

```
816 Вызывает check(Instance->IsA(NewActorClass))
817 Объявляет — AEmitter* Emitter = CastChecked<AEmitter>(Instance);
818 Если (Emitter->GetParticleSystemComponent())
820   Возвращает Emitter->GetParticleSystemComponent()->Template
822 Иначе
824   Возвращает nullptr
```

<a id="sym-1126732"></a>

## UActorFactoryPlayerStart::UActorFactoryPlayerStart

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 832 · function

```
UActorFactoryPlayerStart::UActorFactoryPlayerStart(const FObjectInitializer & ObjectInitializer)
```

AST · строки 832–837

```
833 Инициализирует — : Super(ObjectInitializer)
835 Записывает в DisplayName значение LOCTEXT("PlayerStartDisplayName", "Player Start")
836 Записывает в NewActorClass значение APlayerStart::StaticClass()
```

<a id="sym-1126733"></a>

## UActorFactoryTargetPoint::UActorFactoryTargetPoint

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 842 · function

```
UActorFactoryTargetPoint::UActorFactoryTargetPoint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 842–847

```
843 Инициализирует — : Super( ObjectInitializer )
845 Записывает в DisplayName значение LOCTEXT( "TargetPointDisplayName", "Target Point" )
846 Записывает в NewActorClass значение ATargetPoint::StaticClass()
```

<a id="sym-1126734"></a>

## UActorFactoryNote::UActorFactoryNote

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 852 · function

```
UActorFactoryNote::UActorFactoryNote(const FObjectInitializer & ObjectInitializer)
```

AST · строки 852–857

```
853 Инициализирует — : Super( ObjectInitializer )
855 Записывает в DisplayName значение LOCTEXT( "NoteDisplayName", "Note" )
856 Записывает в NewActorClass значение ANote::StaticClass()
```

<a id="sym-1126735"></a>

## UActorFactoryPhysicsAsset::UActorFactoryPhysicsAsset

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 862 · function

```
UActorFactoryPhysicsAsset::UActorFactoryPhysicsAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 862–867

```
863 Инициализирует — : Super(ObjectInitializer)
865 Записывает в DisplayName значение LOCTEXT("PhysicsAssetDisplayName", "Skeletal Physics")
866 Записывает в NewActorClass значение ASkeletalMeshActor::StaticClass()
```

<a id="sym-1126736"></a>

## UActorFactoryPhysicsAsset::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 869 · function

```
bool UActorFactoryPhysicsAsset::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 869–878

```
871 Если ( !AssetData.IsValid() || !AssetData.IsInstanceOf( UPhysicsAsset::StaticClass() ) )
873   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoPhysicsAsset", "A valid physics asset must be specified.")
874   Возвращает false
877 Возвращает true
```

<a id="sym-1126737"></a>

## UActorFactoryPhysicsAsset::PreSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 880 · function

```
bool UActorFactoryPhysicsAsset::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

AST · строки 880–891

```
882 Объявляет — UPhysicsAsset* PhysicsAsset = CastChecked<UPhysicsAsset>(Asset);
883 Объявляет — USkeletalMesh* UseSkelMesh = PhysicsAsset->PreviewSkeletalMesh.LoadSynchronous();
885 Если (!UseSkelMesh)
887   Возвращает false
890 Возвращает true
```

<a id="sym-1126738"></a>

## UActorFactoryPhysicsAsset::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 893 · function

```
void UActorFactoryPhysicsAsset::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 893–925

```
895 Вызывает Super::PostSpawnActor(Asset, NewActor)
897 Объявляет — UPhysicsAsset* PhysicsAsset = CastChecked<UPhysicsAsset>(Asset);
898 Объявляет — USkeletalMesh* UseSkelMesh = PhysicsAsset->PreviewSkeletalMesh.Get();
900 Объявляет — ASkeletalMeshActor* NewSkelActor = CastChecked<ASkeletalMeshActor>(NewActor);
903 Вызывает NewSkelActor->GetSkeletalMeshComponent()->UnregisterComponent()
906 Вызывает NewSkelActor->GetSkeletalMeshComponent()->SetSkeletalMeshAsset(UseSkelMesh)
907 Если (NewSkelActor->GetWorld()->IsPlayInEditor())
909   Записывает в NewSkelActor->ReplicatedMesh значение UseSkelMesh
910   Записывает в NewSkelActor->ReplicatedPhysAsset значение PhysicsAsset
912 Записывает в NewSkelActor->GetSkeletalMeshComponent()->PhysicsAssetOverride значение PhysicsAsset
915 Записывает в NewSkelActor->GetSkeletalMeshComponent()->KinematicBonesUpdateType значение EKinematicBonesUpdateToPhysics::SkipSimulatingBones
916 Записывает в NewSkelActor->GetSkeletalMeshComponent()->BodyInstance.bSimulatePhysics значение true
917 Записывает в NewSkelActor->GetSkeletalMeshComponent()->bBlendPhysics значение true
919 Записывает в NewSkelActor->bAlwaysRelevant значение true
920 Вызывает NewSkelActor->SetReplicatingMovement(true)
921 Вызывает NewSkelActor->SetReplicates(true)
924 Вызывает NewSkelActor->GetSkeletalMeshComponent()->RegisterComponent()
```

<a id="sym-1126739"></a>

## UActorFactoryAnimationAsset::UActorFactoryAnimationAsset

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 931 · function

```
UActorFactoryAnimationAsset::UActorFactoryAnimationAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 931–936

```
932 Инициализирует — : Super(ObjectInitializer)
934 Записывает в DisplayName значение LOCTEXT("SingleAnimSkeletalDisplayName", "Single Animation Skeletal")
935 Записывает в NewActorClass значение ASkeletalMeshActor::StaticClass()
```

<a id="sym-1126740"></a>

## UActorFactoryAnimationAsset::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 938 · function

```
bool UActorFactoryAnimationAsset::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 938–992

```
940 Если ( !AssetData.IsValid() || !AssetData.GetClass() || !AssetData.GetClass()->IsChildOf(UAnimSequenceBase::StaticClass()))
944   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoAnimData", "A valid anim data must be specified.")
945   Возвращает false
948 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
949 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
951 Если ( AssetData.IsInstanceOf( UAnimSequenceBase::StaticClass() ) )
953   Объявляет — const FString SkeletonPath = AssetData.GetTagValueRef<FString>("Skeleton");
954   Если ( SkeletonPath.IsEmpty() )
956     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoSkeleton", "UAnimationAssets must have a valid Skeleton.")
957     Возвращает false
960   Объявляет — FAssetData SkeletonData = AssetRegistry.GetAssetByObjectPath( FSoftObjectPath(SkeletonPath) );
962   Если ( !SkeletonData.IsValid() )
964     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoSkeleton", "UAnimationAssets must have a valid Skeleton.")
965     Возвращает false
970   Объявляет — USkeleton* Skeleton = Cast<USkeleton>(SkeletonData.GetAsset());
971   Если (Skeleton)
973     Объявляет — USkeletalMesh * PreviewMesh = Skeleton->GetPreviewMesh(true);
974     Если (PreviewMesh)
976       Возвращает true
978     Иначе
980       Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "UAnimationAssetNoSkeleton", "UAnimationAssets must have a valid Skeleton with a valid preview skeletal mesh.")
981       Возвращает false
984   Иначе
986     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoSkeleton", "UAnimationAssets must have a valid Skeleton.")
987     Возвращает false
991 Возвращает true
```

<a id="sym-1126741"></a>

## UActorFactoryAnimationAsset::GetSkeletalMeshFromAsset

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 994 · function

```
USkeletalMesh * UActorFactoryAnimationAsset::GetSkeletalMeshFromAsset(UObject * Asset)
```

AST · строки 994–1016

```
996 Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
998 Если (UAnimSequenceBase* AnimationAsset = Cast<UAnimSequenceBase>(Asset))
1001   Записывает в SkeletalMesh значение AnimationAsset->GetSkeleton() ? AnimationAsset->GetSkeleton()->GetAssetPreviewMesh(AnimationAsset) : nullptr
1003 Иначе
1003   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Asset))
1005     Записывает в SkeletalMesh значение AnimBlueprint->TargetSkeleton ? AnimBlueprint->TargetSkeleton->GetAssetPreviewMesh(AnimBlueprint) : nullptr
1009 Если ( SkeletalMesh && SkeletalMesh->HasCustomActorFactory())
1011   Записывает в SkeletalMesh значение nullptr
1014 Вызывает check( SkeletalMesh != nullptr )
1015 Возвращает SkeletalMesh
```

<a id="sym-1126742"></a>

## UActorFactoryAnimationAsset::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1018 · function

```
void UActorFactoryAnimationAsset::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1018–1048

```
1020 Вызывает Super::PostSpawnActor( Asset, NewActor )
1021 Объявляет — UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(Asset);
1023 Объявляет — ASkeletalMeshActor* NewSMActor = CastChecked<ASkeletalMeshActor>(NewActor);
1024 Объявляет — USkeletalMeshComponent* NewSASComponent = (NewSMActor->GetSkeletalMeshComponent());
1026 Если ( NewSASComponent )
1028   Если ( AnimationAsset )
1030     Вызывает NewSASComponent->SetAnimationMode(EAnimationMode::Type::AnimationSingleNode)
1031     Записывает в NewSASComponent->AnimationData.AnimToPlay значение AnimationAsset
1034     Вызывает NewSASComponent->SetAnimation(AnimationAsset)
1036     Если (UAnimSequenceBase* AnimSeq = Cast<UAnimSequenceBase>(AnimationAsset))
1039       Если (AnimSeq->RateScale < 0.f)
1041         Записывает в NewSASComponent->AnimationData.SavedPosition значение AnimSeq->GetPlayLength()
1042         Вызывает NewSASComponent->SetPosition(AnimSeq->GetPlayLength(), false)
```

<a id="sym-1126743"></a>

## UActorFactoryAnimationAsset::GetAssetFromActorInstance

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1050 · function

```
UObject * UActorFactoryAnimationAsset::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 1050–1063

```
1052 Если (ASkeletalMeshActor* SkeletalMeshActor = Cast<ASkeletalMeshActor>(ActorInstance))
1054   Если (USkeletalMeshComponent* NewSASComponent = (SkeletalMeshActor->GetSkeletalMeshComponent()))
1056     Если (NewSASComponent->GetAnimationMode() == EAnimationMode::Type::AnimationSingleNode)
1058       Возвращает NewSASComponent->AnimationData.AnimToPlay
1062 Возвращает nullptr
```

<a id="sym-1126744"></a>

## UActorFactorySkeletalMesh::UActorFactorySkeletalMesh

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1074 · function

```
UActorFactorySkeletalMesh::UActorFactorySkeletalMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1074–1081

```
1075 Инициализирует — : Super(ObjectInitializer)
1077 Записывает в DisplayName значение LOCTEXT("SkeletalMeshDisplayName", "Skeletal Mesh")
1078 Записывает в NewActorClass значение ASkeletalMeshActor::StaticClass()
1079 Записывает в bUseSurfaceOrientation значение true
1080 Записывает в ClassUsedForDelegate значение nullptr
```

<a id="sym-1126745"></a>

## UActorFactorySkeletalMesh::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1083 · function

```
bool UActorFactorySkeletalMesh::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1083–1179

```
1085 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1086 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1087 Объявляет — FAssetData SkeletalMeshData;
1089 Объявляет — UClass* AssetClass = AssetData.GetClass();
1090 Если ( AssetClass && AssetClass->IsChildOf( USkeletalMesh::StaticClass() ) )
1092   Записывает в SkeletalMeshData значение AssetData
1095 Если ( !SkeletalMeshData.IsValid() && AssetClass && (AssetClass->IsChildOf(UAnimBlueprint::StaticClass()) || AssetClass->IsChildOf(UAnimBlueprintGeneratedClass::StaticClass())))
1097   Объявляет — const FString TargetSkeletonPath = AssetData.GetTagValueRef<FString>( "TargetSkeleton" );
1098   Если ( TargetSkeletonPath.IsEmpty() )
1100     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoAnimBPTargetSkeleton", "UAnimBlueprints must have a valid Target Skeleton.")
1101     Возвращает false
1104   Объявляет — FAssetData TargetSkeleton = AssetRegistry.GetAssetByObjectPath( FSoftObjectPath(TargetSkeletonPath) );
1105   Если ( !TargetSkeleton.IsValid() )
1107     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoAnimBPTargetSkeleton", "UAnimBlueprints must have a valid Target Skeleton.")
1108     Возвращает false
1113   Объявляет — USkeleton* Skeleton = Cast<USkeleton>(TargetSkeleton.GetAsset());
1114   Если (Skeleton)
1116     Объявляет — USkeletalMesh * PreviewMesh = Skeleton->GetPreviewMesh(true);
1117     Если (PreviewMesh)
1119       Возвращает true
1121     Иначе
1123       Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoPreviewSkeletalMesh", "The Target Skeleton of the UAnimBlueprint must have a valid Preview Skeletal Mesh.")
1124       Возвращает false
1127   Иначе
1129     Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoAnimBPTargetSkeleton", "UAnimBlueprints must have a valid Target Skeleton.")
1133 Если ( !SkeletalMeshData.IsValid() && AssetClass && AssetClass->IsChildOf( USkeleton::StaticClass() ) )
1136   Объявляет — USkeleton* Skeleton = Cast<USkeleton>(AssetData.GetAsset());
1137   Если (Skeleton)
1139     Объявляет — USkeletalMesh * PreviewMesh = Skeleton->GetPreviewMesh(true);
1140     Если (PreviewMesh)
1142       Возвращает true
1144     Иначе
1146       Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoPreviewSkeletalMesh", "The Target Skeleton of the UAnimBlueprint must have a valid Preview Skeletal Mesh.")
1147       Возвращает false
1152 Если (!SkeletalMeshData.IsValid())
1154   Перебор — for (const auto& Pair : UActorFactorySkeletalMesh::GetSkeletalMeshDelegates)
1156     Если (Pair.Value.Execute(AssetData) != nullptr)
1158       Возвращает true
1163 Если ( !SkeletalMeshData.IsValid() )
1165   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoSkeletalMeshAss", "No valid skeletal mesh was found associated with the animation sequence.")
1166   Возвращает false
1169 Вызывает check(AssetClass)
1170 Если (USkeletalMesh* SkeletalMeshCDO = Cast<USkeletalMesh>(AssetClass->GetDefaultObject()))
1172   Если (SkeletalMeshCDO->HasCustomActorFactory())
1174     Возвращает false
1178 Возвращает true
```

<a id="sym-1126746"></a>

## UActorFactorySkeletalMesh::GetSkeletalMeshFromAsset

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1181 · function

```
USkeletalMesh * UActorFactorySkeletalMesh::GetSkeletalMeshFromAsset(UObject * Asset)
```

AST · строки 1181–1225

```
1183 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>( Asset );
1184 Объявляет — USkeleton* Skeleton = Cast<USkeleton>( Asset );
1186 Если (SkeletalMesh == nullptr)
1189   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Asset))
1191     Если (AnimBlueprint->TargetSkeleton)
1193       Записывает в SkeletalMesh значение AnimBlueprint->TargetSkeleton->GetPreviewMesh(true)
1196   Если (UAnimBlueprintGeneratedClass* AnimBlueprintGeneratedClass = Cast<UAnimBlueprintGeneratedClass>(Asset))
1198     Если (AnimBlueprintGeneratedClass->TargetSkeleton)
1200       Записывает в SkeletalMesh значение AnimBlueprintGeneratedClass->TargetSkeleton->GetPreviewMesh(true)
1205 Если ( SkeletalMesh == nullptr && Skeleton != nullptr )
1207   Записывает в SkeletalMesh значение Skeleton->GetPreviewMesh(true)
1210 Если (SkeletalMesh == nullptr)
1212   Перебор — for (const auto& Pair : UActorFactorySkeletalMesh::GetSkeletalMeshDelegates)
1214     Если (USkeletalMesh* SkeletalMeshFromDelegate = Pair.Value.Execute(Asset))
1216       Записывает в ClassUsedForDelegate значение Pair.Key
1217       Записывает в SkeletalMesh значение SkeletalMeshFromDelegate
1218       Выходит из ближайшего цикла или switch — break;
1223 Вызывает check( SkeletalMesh != nullptr )
1224 Возвращает SkeletalMesh
```

<a id="sym-1126747"></a>

## UActorFactorySkeletalMesh::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1227 · function

```
void UActorFactorySkeletalMesh::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1227–1260

```
1229 Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletalMeshFromAsset(Asset);
1230 Объявляет — ASkeletalMeshActor* NewSMActor = CastChecked<ASkeletalMeshActor>(NewActor);
1232 Вызывает Super::PostSpawnActor(SkeletalMesh, NewActor)
1235 Вызывает NewSMActor->GetSkeletalMeshComponent()->UnregisterComponent()
1238 Вызывает NewSMActor->GetSkeletalMeshComponent()->SetSkeletalMeshAsset(SkeletalMesh)
1239 Если (NewSMActor->GetWorld()->IsGameWorld())
1241   Записывает в NewSMActor->ReplicatedMesh значение SkeletalMesh
1245 Вызывает NewSMActor->GetSkeletalMeshComponent()->RegisterComponent()
1246 Если ( UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>( Asset ) )
1248   Вызывает NewSMActor->GetSkeletalMeshComponent()->SetAnimInstanceClass(AnimBlueprint->GeneratedClass)
1250 Иначе
1250   Если ( UAnimBlueprintGeneratedClass* AnimBlueprintGeneratedClass = Cast<UAnimBlueprintGeneratedClass>(Asset) )
1252     Вызывает NewSMActor->GetSkeletalMeshComponent()->SetAnimInstanceClass(AnimBlueprintGeneratedClass)
1255 Если (ClassUsedForDelegate != nullptr)
1257   Вызывает UActorFactorySkeletalMesh::PostSkeletalMeshActorSpawnedDelegates.FindChecked(ClassUsedForDelegate).Execute(NewSMActor, Asset)
```

<a id="sym-1126748"></a>

## UActorFactorySkeletalMesh::AlignObjectToSurfaceNormal

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1262 · function

```
FQuat UActorFactorySkeletalMesh::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

AST · строки 1262–1266

```
1265 Возвращает FindActorAlignmentRotation(ActorRotation, FVector(0.f, 0.f, 1.f), InSurfaceNormal)
```

<a id="sym-1126749"></a>

## UActorFactorySkeletalMesh::RegisterDelegatesForAssetClass

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1268 · function

```
void UActorFactorySkeletalMesh::RegisterDelegatesForAssetClass(UClass * InAssetClass,FGetSkeletalMeshFromAssetDelegate GetSkeletalMeshFromAssetDelegate,FPostSkeletalMeshActorSpawnedDelegate PostSkeletalMeshActorSpawnedDelegate)
```

AST · строки 1268–1276

```
1274 Вызывает UActorFactorySkeletalMesh::GetSkeletalMeshDelegates.Add(InAssetClass, GetSkeletalMeshFromAssetDelegate)
1275 Вызывает UActorFactorySkeletalMesh::PostSkeletalMeshActorSpawnedDelegates.Add(InAssetClass, PostSkeletalMeshActorSpawnedDelegate)
```

<a id="sym-1126750"></a>

## UActorFactorySkeletalMesh::UnregisterDelegatesForAssetClass

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1278 · function

```
void UActorFactorySkeletalMesh::UnregisterDelegatesForAssetClass(UClass * InAssetClass)
```

AST · строки 1278–1282

```
1280 Вызывает UActorFactorySkeletalMesh::GetSkeletalMeshDelegates.Remove(InAssetClass)
1281 Вызывает UActorFactorySkeletalMesh::PostSkeletalMeshActorSpawnedDelegates.Remove(InAssetClass)
```

<a id="sym-1126751"></a>

## UActorFactoryCameraActor::UActorFactoryCameraActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1288 · function

```
UActorFactoryCameraActor::UActorFactoryCameraActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1288–1293

```
1289 Инициализирует — : Super(ObjectInitializer)
1291 Записывает в DisplayName значение LOCTEXT("CameraDisplayName", "Camera")
1292 Записывает в NewActorClass значение ACameraActor::StaticClass()
```

<a id="sym-1126752"></a>

## UActorFactoryEmptyActor::UActorFactoryEmptyActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1298 · function

```
UActorFactoryEmptyActor::UActorFactoryEmptyActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1298–1304

```
1299 Инициализирует — : Super(ObjectInitializer)
1301 Записывает в DisplayName значение LOCTEXT("ActorFactoryEmptyActorDisplayName", "Empty Actor")
1302 Записывает в NewActorClass значение AActor::StaticClass()
1303 Записывает в bVisualizeActor значение true
```

<a id="sym-1126753"></a>

## UActorFactoryEmptyActor::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1306 · function

```
bool UActorFactoryEmptyActor::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1306–1309

```
1308 Возвращает AssetData.ToSoftObjectPath() == FSoftObjectPath(AActor::StaticClass())
```

<a id="sym-1126754"></a>

## UActorFactoryEmptyActor::SpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1311 · function

```
AActor * UActorFactoryEmptyActor::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 1311–1330

```
1313 Объявляет — AActor* NewActor = nullptr;
1316 Записывает в NewActor значение Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams)
1318 Объявляет — USceneComponent* RootComponent = NewObject<USceneComponent>(NewActor, USceneComponent::GetDefaultSceneRootVariableName(), RF_Transactional);
1319 Записывает в RootComponent->Mobility значение EComponentMobility::Movable
1320 Записывает в RootComponent->bVisualizeComponent значение bVisualizeActor
1321 Вызывает RootComponent->SetWorldTransform(InTransform)
1323 Вызывает NewActor->SetRootComponent(RootComponent)
1324 Вызывает NewActor->AddInstanceComponent(RootComponent)
1326 Вызывает RootComponent->RegisterComponent()
1329 Возвращает NewActor
```

<a id="sym-1126755"></a>

## UActorFactoryCharacter::UActorFactoryCharacter

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1337 · function

```
UActorFactoryCharacter::UActorFactoryCharacter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1337–1342

```
1338 Инициализирует — : Super(ObjectInitializer)
1340 Записывает в DisplayName значение LOCTEXT("ActorFactoryCharacterDisplayName", "Empty Character")
1341 Записывает в NewActorClass значение ACharacter::StaticClass()
```

<a id="sym-1126756"></a>

## UActorFactoryCharacter::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1344 · function

```
bool UActorFactoryCharacter::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1344–1347

```
1346 Возвращает AssetData.ToSoftObjectPath() == FSoftObjectPath(ACharacter::StaticClass())
```

<a id="sym-1126757"></a>

## UActorFactoryPawn::UActorFactoryPawn

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1352 · function

```
UActorFactoryPawn::UActorFactoryPawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1352–1357

```
1353 Инициализирует — : Super(ObjectInitializer)
1355 Записывает в DisplayName значение LOCTEXT("ActorFactoryPawnDisplayName", "Empty Pawn")
1356 Записывает в NewActorClass значение APawn::StaticClass()
```

<a id="sym-1126758"></a>

## UActorFactoryPawn::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1359 · function

```
bool UActorFactoryPawn::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1359–1362

```
1361 Возвращает AssetData.GetSoftObjectPath() == FSoftObjectPath(APawn::StaticClass())
```

<a id="sym-1126759"></a>

## UActorFactoryAmbientSound::UActorFactoryAmbientSound

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1367 · function

```
UActorFactoryAmbientSound::UActorFactoryAmbientSound(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1367–1372

```
1368 Инициализирует — : Super(ObjectInitializer)
1370 Записывает в DisplayName значение LOCTEXT("AmbientSoundDisplayName", "Ambient Sound")
1371 Записывает в NewActorClass значение AAmbientSound::StaticClass()
```

<a id="sym-1126760"></a>

## UActorFactoryAmbientSound::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1374 · function

```
bool UActorFactoryAmbientSound::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1374–1396

```
1377 Если (!CanImportAmbientSounds())
1379   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "AssetNotAllowed", "Ambient Sound Actors are disabled in this environment.")
1380   Возвращает false
1384 Если ( UActorFactory::CanCreateActorFrom( AssetData, OutErrorMsg ) )
1386   Возвращает true
1389 Если ( AssetData.IsValid() && !AssetData.IsInstanceOf( USoundBase::StaticClass() ) )
1391   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoSoundAsset", "A valid sound asset must be specified.")
1392   Возвращает false
1395 Возвращает true
```

<a id="sym-1126761"></a>

## UActorFactoryAmbientSound::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1398 · function

```
void UActorFactoryAmbientSound::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1398–1409

```
1400 Вызывает Super::PostSpawnActor(Asset, NewActor)
1402 Объявляет — USoundBase* AmbientSound = Cast<USoundBase>(Asset);
1404 Если ( AmbientSound != nullptr )
1406   Объявляет — AAmbientSound* NewSound = CastChecked<AAmbientSound>( NewActor );
1407   Вызывает NewSound->GetAudioComponent()->SetSound(AmbientSound)
```

<a id="sym-1126762"></a>

## UActorFactoryAmbientSound::GetAssetFromActorInstance

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1411 · function

```
UObject * UActorFactoryAmbientSound::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 1411–1418

```
1413 Вызывает check(Instance->IsA(NewActorClass))
1414 Объявляет — AAmbientSound* SoundActor = CastChecked<AAmbientSound>(Instance);
1416 Вызывает check(SoundActor->GetAudioComponent())
1417 Возвращает SoundActor->GetAudioComponent()->Sound
```

<a id="sym-1126763"></a>

## UActorFactoryAmbientSound::CanImportAmbientSounds

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1420 · function

```
bool UActorFactoryAmbientSound::CanImportAmbientSounds()
```

AST · строки 1420–1433

```
1422 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
1423 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset);
1424 Если (AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
1426   Если (!AssetClassPermissionList->PassesFilter(AAmbientSound::StaticClass()->GetPathName()))
1428     Возвращает false
1432 Возвращает true
```

<a id="sym-1126764"></a>

## UActorFactoryClass::UActorFactoryClass

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1438 · function

```
UActorFactoryClass::UActorFactoryClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1438–1442

```
1439 Инициализирует — : Super(ObjectInitializer)
1441 Записывает в DisplayName значение LOCTEXT("ClassDisplayName", "Class")
```

<a id="sym-1126765"></a>

## UActorFactoryClass::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1444 · function

```
bool UActorFactoryClass::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1444–1457

```
1446 Если ( AssetData.IsValid() && AssetData.IsInstanceOf( UClass::StaticClass() ) )
1448   Объявляет — UClass* ActualClass = Cast<UClass>(AssetData.GetAsset());
1449   Если ( (nullptr != ActualClass) && ActualClass->IsChildOf(AActor::StaticClass()) )
1451     Возвращает true
1455 Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoClass", "The specified Blueprint must be Actor based.")
1456 Возвращает false
```

<a id="sym-1126766"></a>

## UActorFactoryClass::GetDefaultActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1459 · function

```
AActor * UActorFactoryClass::GetDefaultActor(const FAssetData & AssetData)
```

AST · строки 1459–1473

```
1461 Если ( AssetData.IsValid() && AssetData.IsInstanceOf( UClass::StaticClass() ) )
1463   Объявляет — UClass* ActualClass = Cast<UClass>(StaticLoadObject(UClass::StaticClass(), nullptr, *AssetData.GetObjectPathString(), nullptr, LOAD_NoWarn, nullptr));
1466   Если ( (nullptr != ActualClass) && ActualClass->IsChildOf(AActor::StaticClass()) )
1468     Возвращает ActualClass->GetDefaultObject<AActor>()
1472 Возвращает nullptr
```

<a id="sym-1126767"></a>

## UActorFactoryClass::PreSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1475 · function

```
bool UActorFactoryClass::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

AST · строки 1475–1485

```
1477 Объявляет — UClass* ActualClass = Cast<UClass>(Asset);
1479 Если ( (nullptr != ActualClass) && ActualClass->IsChildOf(AActor::StaticClass()) )
1481   Возвращает Super::PreSpawnActor(Asset, InOutLocation)
1484 Возвращает false
```

<a id="sym-1126768"></a>

## UActorFactoryClass::SpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1487 · function

```
AActor * UActorFactoryClass::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 1487–1499

```
1489 Объявляет — UClass* ActualClass = Cast<UClass>(Asset);
1491 Если ( (nullptr != ActualClass) && ActualClass->IsChildOf(AActor::StaticClass()) )
1493   Объявляет — FActorSpawnParameters SpawnInfo(InSpawnParams);
1494   Записывает в SpawnInfo.OverrideLevel значение InLevel
1495   Возвращает InLevel->OwningWorld->SpawnActor(ActualClass, &Transform, SpawnInfo)
1498 Возвращает nullptr
```

<a id="sym-1126769"></a>

## UActorFactoryBlueprint::UActorFactoryBlueprint

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1505 · function

```
UActorFactoryBlueprint::UActorFactoryBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1505–1509

```
1506 Инициализирует — : Super(ObjectInitializer)
1508 Записывает в DisplayName значение LOCTEXT("BlueprintDisplayName", "Blueprint")
```

<a id="sym-1126770"></a>

## UActorFactoryBlueprint::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1511 · function

```
bool UActorFactoryBlueprint::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1511–1556

```
1513 Если ( !AssetData.IsValid() || !AssetData.IsInstanceOf( UBlueprint::StaticClass() ) )
1515   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoBlueprint", "No Blueprint was specified, or the specified Blueprint needs to be compiled.")
1516   Возвращает false
1519 Объявляет — const FString ParentClassPath = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
1520 Если ( ParentClassPath.IsEmpty() )
1522   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoBlueprint", "No Blueprint was specified, or the specified Blueprint needs to be compiled.")
1523   Возвращает false
1526 Объявляет — UClass* ParentClass = FindObject<UClass>(nullptr, *ParentClassPath);
1528 Объявляет — bool bIsActorBased = false;
1529 Если ( ParentClass != nullptr )
1532   Записывает в bIsActorBased значение ParentClass->IsChildOf(AActor::StaticClass())
1534 Иначе
1538   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1539   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1541   Объявляет — const FTopLevelAssetPath ObjectPath(FPackageName::ExportTextPathToObjectPath(ParentClassPath));
1542   Объявляет — const FName ParentClassPathFName = ObjectPath.GetAssetName();
1543   Объявляет — TArray<FTopLevelAssetPath> AncestorClassNames;
1544   Вызывает AssetRegistry.GetAncestorClassNames(ObjectPath, AncestorClassNames)
1546   Записывает в bIsActorBased значение AncestorClassNames.Contains(AActor::StaticClass()->GetClassPathName())
1549 Если ( !bIsActorBased )
1551   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NotActor", "The specified Blueprint must be Actor based.")
1552   Возвращает false
1555 Возвращает true
```

<a id="sym-1126771"></a>

## UActorFactoryBlueprint::GetDefaultActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1558 · function

```
AActor * UActorFactoryBlueprint::GetDefaultActor(const FAssetData & AssetData)
```

AST · строки 1558–1562

```
1560 Объявляет — UClass* GeneratedClass = GetDefaultActorClass(AssetData);
1561 Возвращает GeneratedClass ? GeneratedClass->GetDefaultObject<AActor>() : nullptr
```

<a id="sym-1126772"></a>

## UActorFactoryBlueprint::GetDefaultActorClass

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1564 · function

```
UClass * UActorFactoryBlueprint::GetDefaultActorClass(const FAssetData & AssetData)
```

AST · строки 1564–1585

```
1566 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UBlueprint::StaticClass()))
1568   Возвращает nullptr
1571 Объявляет — const FString GeneratedClassPath = AssetData.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
1572 Если (GeneratedClassPath.IsEmpty())
1574   Возвращает nullptr
1577 Объявляет — UClass* GeneratedClass = Cast<UClass>(StaticLoadObject(UClass::StaticClass(), nullptr, *GeneratedClassPath, nullptr, LOAD_NoWarn, nullptr));
1579 Если (GeneratedClass == nullptr)
1581   Возвращает nullptr
1584 Возвращает GeneratedClass
```

<a id="sym-1126773"></a>

## UActorFactoryBlueprint::PreSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1587 · function

```
bool UActorFactoryBlueprint::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

AST · строки 1587–1600

```
1589 Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(Asset);
1592 Если (Blueprint == nullptr || Blueprint->GeneratedClass == nullptr || !FBlueprintEditorUtils::IsActorBased(Blueprint))
1594   Возвращает false
1597 Вызывает UE_LOGF(LogActorFactory, Log, "Actor Factory attempting to spawn %ls", *Blueprint->GeneratedClass->GetFullName())
1599 Возвращает true
```

<a id="sym-1126774"></a>

## UActorFactoryBlueprint::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1602 · function

```
void UActorFactoryBlueprint::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1602–1613

```
1604 Вызывает Super::PostSpawnActor(Asset, NewActor)
1606 Объявляет — AVolume* VolumeActor = Cast<AVolume>(NewActor);
1607 Если ( VolumeActor != nullptr )
1609   Объявляет — const UBrushBuilder* ActorBrushBuilder = VolumeActor->GetBrushBuilder();
1610   Объявляет — UBrushBuilder* BrushBuilder = ActorBrushBuilder ? DuplicateObject<UBrushBuilder>(ActorBrushBuilder, this) : NewObject<UCubeBuilder>();
1611   Вызывает CreateBrushForVolumeActor( VolumeActor, BrushBuilder )
```

<a id="sym-1126775"></a>

## UActorFactoryDirectionalLight::UActorFactoryDirectionalLight

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1618 · function

```
UActorFactoryDirectionalLight::UActorFactoryDirectionalLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1618–1625

```
1619 Инициализирует — : Super(ObjectInitializer)
1621 Записывает в DisplayName значение LOCTEXT("DirectionalLightDisplayName", "Directional Light")
1622 Записывает в NewActorClass значение ADirectionalLight::StaticClass()
1623 Записывает в SpawnPositionOffset значение FVector(50, 0, 0)
1624 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126776"></a>

## UActorFactorySpotLight::UActorFactorySpotLight

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1630 · function

```
UActorFactorySpotLight::UActorFactorySpotLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1630–1637

```
1631 Инициализирует — : Super(ObjectInitializer)
1633 Записывает в DisplayName значение LOCTEXT("SpotLightDisplayName", "Spot Light")
1634 Записывает в NewActorClass значение ASpotLight::StaticClass()
1635 Записывает в SpawnPositionOffset значение FVector(50, 0, 0)
1636 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126777"></a>

## UActorFactoryPointLight::UActorFactoryPointLight

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1642 · function

```
UActorFactoryPointLight::UActorFactoryPointLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1642–1649

```
1643 Инициализирует — : Super(ObjectInitializer)
1645 Записывает в DisplayName значение LOCTEXT("PointLightDisplayName", "Point Light")
1646 Записывает в NewActorClass значение APointLight::StaticClass()
1647 Записывает в SpawnPositionOffset значение FVector(50, 0, 0)
1648 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126778"></a>

## UActorFactoryRectLight::UActorFactoryRectLight

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1654 · function

```
UActorFactoryRectLight::UActorFactoryRectLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1654–1661

```
1655 Инициализирует — : Super(ObjectInitializer)
1657 Записывает в DisplayName значение LOCTEXT("RectLightDisplayName", "Rect Light")
1658 Записывает в NewActorClass значение ARectLight::StaticClass()
1659 Записывает в SpawnPositionOffset значение FVector(50, 0, 0)
1660 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126779"></a>

## UActorFactorySkyLight::UActorFactorySkyLight

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1666 · function

```
UActorFactorySkyLight::UActorFactorySkyLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1666–1671

```
1667 Инициализирует — : Super( ObjectInitializer )
1669 Записывает в DisplayName значение LOCTEXT( "SkyLightDisplayName", "Sky Light" )
1670 Записывает в NewActorClass значение ASkyLight::StaticClass()
```

<a id="sym-1126780"></a>

## UActorFactorySphereReflectionCapture::UActorFactorySphereReflectionCapture

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1676 · function

```
UActorFactorySphereReflectionCapture::UActorFactorySphereReflectionCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1676–1683

```
1677 Инициализирует — : Super(ObjectInitializer)
1679 Записывает в DisplayName значение LOCTEXT("ReflectionCaptureSphereDisplayName", "Sphere Reflection Capture")
1680 Записывает в NewActorClass значение ASphereReflectionCapture::StaticClass()
1681 Записывает в SpawnPositionOffset значение FVector(50, 0, 0)
1682 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126781"></a>

## UActorFactoryBoxReflectionCapture::UActorFactoryBoxReflectionCapture

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1688 · function

```
UActorFactoryBoxReflectionCapture::UActorFactoryBoxReflectionCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1688–1695

```
1689 Инициализирует — : Super(ObjectInitializer)
1691 Записывает в DisplayName значение LOCTEXT("ReflectionCaptureBoxDisplayName", "Box Reflection Capture")
1692 Записывает в NewActorClass значение ABoxReflectionCapture::StaticClass()
1693 Записывает в SpawnPositionOffset значение FVector(50, 0, 0)
1694 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126782"></a>

## UActorFactoryPlanarReflection::UActorFactoryPlanarReflection

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1700 · function

```
UActorFactoryPlanarReflection::UActorFactoryPlanarReflection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1700–1707

```
1701 Инициализирует — : Super(ObjectInitializer)
1703 Записывает в DisplayName значение LOCTEXT("PlanarReflectionDisplayName", "Planar Reflection")
1704 Записывает в NewActorClass значение APlanarReflection::StaticClass()
1705 Записывает в SpawnPositionOffset значение FVector(0, 0, 0)
1706 Записывает в bUseSurfaceOrientation значение false
```

<a id="sym-1126783"></a>

## UActorFactoryPlaneReflectionCapture::UActorFactoryPlaneReflectionCapture

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1712 · function

```
UActorFactoryPlaneReflectionCapture::UActorFactoryPlaneReflectionCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1712–1719

```
1713 Инициализирует — : Super(ObjectInitializer)
1715 Записывает в DisplayName значение LOCTEXT("ReflectionCapturePlaneDisplayName", "Plane Reflection Capture")
1716 Записывает в NewActorClass значение APlaneReflectionCapture::StaticClass()
1717 Записывает в SpawnPositionOffset значение FVector(50, 0, 0)
1718 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1126784"></a>

## UActorFactorySkyAtmosphere::UActorFactorySkyAtmosphere

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1724 · function

```
UActorFactorySkyAtmosphere::UActorFactorySkyAtmosphere(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1724–1729

```
1725 Инициализирует — : Super(ObjectInitializer)
1727 Записывает в DisplayName значение LOCTEXT("SkyAtmosphereDisplayName", "Sky Atmosphere")
1728 Записывает в NewActorClass значение ASkyAtmosphere::StaticClass()
```

<a id="sym-1126785"></a>

## UActorFactoryVolumetricCloud::UActorFactoryVolumetricCloud

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1734 · function

```
UActorFactoryVolumetricCloud::UActorFactoryVolumetricCloud(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1734–1739

```
1735 Инициализирует — : Super(ObjectInitializer)
1737 Записывает в DisplayName значение LOCTEXT("VolumetricCloudDisplayName", "Volumetric Cloud")
1738 Записывает в NewActorClass значение AVolumetricCloud::StaticClass()
```

<a id="sym-1126786"></a>

## UActorFactoryExponentialHeightFog::UActorFactoryExponentialHeightFog

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1744 · function

```
UActorFactoryExponentialHeightFog::UActorFactoryExponentialHeightFog(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1744–1749

```
1745 Инициализирует — : Super(ObjectInitializer)
1747 Записывает в DisplayName значение LOCTEXT("ExponentialHeightFogDisplayName", "Exponential Height Fog")
1748 Записывает в NewActorClass значение AExponentialHeightFog::StaticClass()
```

<a id="sym-1126787"></a>

## UActorFactoryLocalFogVolume::UActorFactoryLocalFogVolume

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1754 · function

```
UActorFactoryLocalFogVolume::UActorFactoryLocalFogVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1754–1759

```
1755 Инициализирует — : Super(ObjectInitializer)
1757 Записывает в DisplayName значение LOCTEXT("LocalFogVolumeDisplayName", "Local Height Fog")
1758 Записывает в NewActorClass значение ALocalFogVolume::StaticClass()
```

<a id="sym-1126788"></a>

## UActorFactoryInteractiveFoliage::UActorFactoryInteractiveFoliage

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1764 · function

```
UActorFactoryInteractiveFoliage::UActorFactoryInteractiveFoliage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1764–1769

```
1765 Инициализирует — : Super(ObjectInitializer)
1767 Записывает в DisplayName значение LOCTEXT("InteractiveFoliageDisplayName", "Interactive Foliage")
1768 Записывает в NewActorClass значение AInteractiveFoliageActor::StaticClass()
```

<a id="sym-1126789"></a>

## UActorFactoryTriggerBox::UActorFactoryTriggerBox

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1774 · function

```
UActorFactoryTriggerBox::UActorFactoryTriggerBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1774–1779

```
1775 Инициализирует — : Super(ObjectInitializer)
1777 Записывает в DisplayName значение LOCTEXT("TriggerBoxDisplayName", "Box Trigger")
1778 Записывает в NewActorClass значение ATriggerBox::StaticClass()
```

<a id="sym-1126790"></a>

## UActorFactoryTriggerCapsule::UActorFactoryTriggerCapsule

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1784 · function

```
UActorFactoryTriggerCapsule::UActorFactoryTriggerCapsule(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1784–1789

```
1785 Инициализирует — : Super(ObjectInitializer)
1787 Записывает в DisplayName значение LOCTEXT("TriggerCapsuleDisplayName", "Capsule Trigger")
1788 Записывает в NewActorClass значение ATriggerCapsule::StaticClass()
```

<a id="sym-1126791"></a>

## UActorFactoryTriggerSphere::UActorFactoryTriggerSphere

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1794 · function

```
UActorFactoryTriggerSphere::UActorFactoryTriggerSphere(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1794–1799

```
1795 Инициализирует — : Super(ObjectInitializer)
1797 Записывает в DisplayName значение LOCTEXT("TriggerSphereDisplayName", "Sphere Trigger")
1798 Записывает в NewActorClass значение ATriggerSphere::StaticClass()
```

<a id="sym-1126792"></a>

## UActorFactoryVectorFieldVolume::UActorFactoryVectorFieldVolume

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1805 · function

```
UActorFactoryVectorFieldVolume::UActorFactoryVectorFieldVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1805–1810

```
1806 Инициализирует — : Super(ObjectInitializer)
1808 Записывает в DisplayName значение LOCTEXT("VectorFieldVolumeDisplayName", "Vector Field Volume")
1809 Записывает в NewActorClass значение AVectorFieldVolume::StaticClass()
```

<a id="sym-1126793"></a>

## UActorFactoryVectorFieldVolume::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1812 · function

```
bool UActorFactoryVectorFieldVolume::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1812–1821

```
1814 Если ( !AssetData.IsValid() || !AssetData.IsInstanceOf( UVectorField::StaticClass() ) )
1816   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoVectorField", "No vector field was specified.")
1817   Возвращает false
1820 Возвращает true
```

<a id="sym-1126794"></a>

## UActorFactoryVectorFieldVolume::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1823 · function

```
void UActorFactoryVectorFieldVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1823–1835

```
1825 Вызывает Super::PostSpawnActor(Asset, NewActor)
1827 Объявляет — UVectorField* VectorField = CastChecked<UVectorField>(Asset);
1828 Объявляет — AVectorFieldVolume* VectorFieldVolumeActor = CastChecked<AVectorFieldVolume>(NewActor);
1830 Если ( VectorFieldVolumeActor && VectorFieldVolumeActor->GetVectorFieldComponent() )
1832   Записывает в VectorFieldVolumeActor->GetVectorFieldComponent()->VectorField значение VectorField
1833   Вызывает VectorFieldVolumeActor->PostEditChange()
```

<a id="sym-1126795"></a>

## UActorFactory::CreateBrushForVolumeActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1841 · function

```
void UActorFactory::CreateBrushForVolumeActor(AVolume * NewActor,UBrushBuilder * BrushBuilder)
```

AST · строки 1841–1878

```
1843 Если ( NewActor != nullptr )
1846   Вызывает NewActor->PreEditChange(nullptr)
1849   Объявляет — EObjectFlags ObjectFlags = NewActor->GetFlags() & (RF_Transient | RF_Transactional);
1851   Записывает в NewActor->PolyFlags значение 0
1852   Записывает в NewActor->Brush значение NewObject<UModel>(NewActor, NAME_None, ObjectFlags)
1853   Вызывает NewActor->Brush->Initialize(nullptr, true)
1854   Записывает в NewActor->Brush->Polys значение NewObject<UPolys>(NewActor->Brush, NAME_None, ObjectFlags)
1855   Записывает в NewActor->GetBrushComponent()->Brush значение NewActor->Brush
1856   Если (BrushBuilder != nullptr)
1858     Записывает в NewActor->BrushBuilder значение DuplicateObject<UBrushBuilder>(BrushBuilder, NewActor)
1861   Вызывает BrushBuilder->Build( NewActor->GetWorld(), NewActor )
1863   Вызывает FBSPOps::csgPrepMovingBrush( NewActor )
1867   Если ( NewActor->Brush )
1869     Цикл — for ( int32 poly = 0 ; poly < NewActor->Brush->Polys->Element.Num() ; ++poly )
1871       Объявляет — FPoly* Poly = &(NewActor->Brush->Polys->Element[poly]);
1872       Записывает в Poly->Material значение nullptr
1876   Вызывает NewActor->PostEditChange()
```

<a id="sym-1126796"></a>

## UActorFactoryBoxVolume::UActorFactoryBoxVolume

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1883 · function

```
UActorFactoryBoxVolume::UActorFactoryBoxVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1883–1888

```
1884 Инициализирует — : Super(ObjectInitializer)
1886 Записывает в DisplayName значение LOCTEXT( "BoxVolumeDisplayName", "Box Volume" )
1887 Записывает в NewActorClass значение AVolume::StaticClass()
```

<a id="sym-1126797"></a>

## UActorFactoryBoxVolume::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1890 · function

```
bool UActorFactoryBoxVolume::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1890–1903

```
1892 Если ( UActorFactory::CanCreateActorFrom( AssetData, OutErrorMsg ) )
1894   Возвращает true
1897 Если ( AssetData.IsValid() && !AssetData.IsInstanceOf( AVolume::StaticClass() ) )
1899   Возвращает false
1902 Возвращает true
```

<a id="sym-1126798"></a>

## UActorFactoryBoxVolume::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1905 · function

```
void UActorFactoryBoxVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1905–1915

```
1907 Вызывает Super::PostSpawnActor(Asset, NewActor)
1909 Объявляет — AVolume* VolumeActor = CastChecked<AVolume>(NewActor);
1910 Если ( VolumeActor != nullptr )
1912   Объявляет — UCubeBuilder* Builder = NewObject<UCubeBuilder>();
1913   Вызывает CreateBrushForVolumeActor( VolumeActor, Builder )
```

<a id="sym-1126799"></a>

## UActorFactorySphereVolume::UActorFactorySphereVolume

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1920 · function

```
UActorFactorySphereVolume::UActorFactorySphereVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1920–1925

```
1921 Инициализирует — : Super(ObjectInitializer)
1923 Записывает в DisplayName значение LOCTEXT( "SphereVolumeDisplayName", "Sphere Volume" )
1924 Записывает в NewActorClass значение AVolume::StaticClass()
```

<a id="sym-1126800"></a>

## UActorFactorySphereVolume::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1927 · function

```
bool UActorFactorySphereVolume::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1927–1940

```
1929 Если ( UActorFactory::CanCreateActorFrom( AssetData, OutErrorMsg ) )
1931   Возвращает true
1934 Если ( AssetData.IsValid() && !AssetData.IsInstanceOf( AVolume::StaticClass() ) )
1936   Возвращает false
1939 Возвращает true
```

<a id="sym-1126801"></a>

## UActorFactorySphereVolume::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1942 · function

```
void UActorFactorySphereVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1942–1954

```
1944 Вызывает Super::PostSpawnActor(Asset, NewActor)
1946 Объявляет — AVolume* VolumeActor = CastChecked<AVolume>(NewActor);
1947 Если ( VolumeActor != nullptr )
1949   Объявляет — UTetrahedronBuilder* Builder = NewObject<UTetrahedronBuilder>();
1950   Записывает в Builder->SphereExtrapolation значение 2
1951   Записывает в Builder->Radius значение 192.0f
1952   Вызывает CreateBrushForVolumeActor( VolumeActor, Builder )
```

<a id="sym-1126802"></a>

## UActorFactoryCylinderVolume::UActorFactoryCylinderVolume

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1959 · function

```
UActorFactoryCylinderVolume::UActorFactoryCylinderVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1959–1964

```
1960 Инициализирует — : Super(ObjectInitializer)
1962 Записывает в DisplayName значение LOCTEXT( "CylinderVolumeDisplayName", "Cylinder Volume" )
1963 Записывает в NewActorClass значение AVolume::StaticClass()
```

<a id="sym-1126803"></a>

## UActorFactoryCylinderVolume::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1965 · function

```
void UActorFactoryCylinderVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 1965–1976

```
1967 Вызывает Super::PostSpawnActor(Asset, NewActor)
1969 Объявляет — AVolume* VolumeActor = CastChecked<AVolume>(NewActor);
1970 Если ( VolumeActor != nullptr )
1972   Объявляет — UCylinderBuilder* Builder = NewObject<UCylinderBuilder>();
1973   Записывает в Builder->OuterRadius значение 128.0f
1974   Вызывает CreateBrushForVolumeActor( VolumeActor, Builder )
```

<a id="sym-1126804"></a>

## UActorFactoryLevelSequence::UActorFactoryLevelSequence

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1981 · function

```
UActorFactoryLevelSequence::UActorFactoryLevelSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1981–1986

```
1982 Инициализирует — : Super(ObjectInitializer)
1984 Записывает в DisplayName значение LOCTEXT("LevelSequenceDisplayName", "Level Sequence")
1985 Записывает в NewActorClass значение ALevelSequenceActor::StaticClass()
```

<a id="sym-1126805"></a>

## UActorFactoryLevelSequence::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 1988 · function

```
bool UActorFactoryLevelSequence::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 1988–2015

```
1990 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
1991 Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
1992 Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
1993 Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
1995 Если (GlobalClassFilter.IsValid())
1997   Если (!GlobalClassFilter->IsClassAllowed(ClassViewerOptions, ALevelSequenceActor::StaticClass(), ClassFilterFuncs))
1999     Возвращает false
2003 Если ( UActorFactory::CanCreateActorFrom( AssetData, OutErrorMsg ) )
2005   Возвращает true
2008 Если ( AssetData.IsValid() && !AssetData.IsInstanceOf( ULevelSequence::StaticClass() ) )
2010   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoLevelSequenceAsset", "A valid sequencer asset must be specified.")
2011   Возвращает false
2014 Возвращает true
```

<a id="sym-1126806"></a>

## UActorFactoryLevelSequence::SpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 2017 · function

```
AActor * UActorFactoryLevelSequence::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 2017–2030

```
2019 Объявляет — ALevelSequenceActor* NewActor = Cast<ALevelSequenceActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams));
2021 Если (NewActor)
2023   Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(InAsset))
2025     Вызывает NewActor->SetSequence(LevelSequence)
2029 Возвращает NewActor
```

<a id="sym-1126807"></a>

## UActorFactoryLevelSequence::GetAssetFromActorInstance

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 2032 · function

```
UObject * UActorFactoryLevelSequence::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 2032–2040

```
2034 Если (ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(Instance))
2036   Возвращает LevelSequenceActor->GetSequence()
2039 Возвращает nullptr
```

<a id="sym-1126808"></a>

## UActorFactoryRuntimeVirtualTextureVolume::UActorFactoryRuntimeVirtualTextureVolume

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 2045 · function

```
UActorFactoryRuntimeVirtualTextureVolume::UActorFactoryRuntimeVirtualTextureVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2045–2051

```
2046 Инициализирует — : Super(ObjectInitializer)
2048 Записывает в DisplayName значение LOCTEXT("VirtualTextureVolume_DisplayName", "Runtime Virtual Texture Volume")
2049 Записывает в NewActorClass значение ARuntimeVirtualTextureVolume::StaticClass()
2050 Записывает в bShowInEditorQuickMenu значение 1
```

<a id="sym-1126809"></a>

## UActorFactoryRuntimeVirtualTextureVolume::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactory.cpp, строка 2053 · function

```
void UActorFactoryRuntimeVirtualTextureVolume::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 2053–2062

```
2055 Объявляет — FText ActorName = LOCTEXT("VirtualTextureVolume_DefaultActorName", "Runtime Virtual Texture Volume");
2056 Вызывает NewActor->SetActorLabel(ActorName.ToString())
2059 Вызывает NewActor->SetActorScale3D(FVector(100.f, 100.f, 1.f))
2061 Вызывает Super::PostSpawnActor(Asset, NewActor)
```

<a id="sym-1126810"></a>

## UActorFactoryLevelSequence::SpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactoryLevelSequence.h, строка 21 · prototype

```
AActor * UActorFactoryLevelSequence::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126806)

Комментарий исходника

```
Begin UActorFactory Interface
```

<a id="sym-1126811"></a>

## UActorFactoryLevelSequence::CanCreateActorFrom

Source/Editor/UnrealEd/Private/Factories/ActorFactoryLevelSequence.h, строка 22 · prototype

```
bool UActorFactoryLevelSequence::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126805)

<a id="sym-1126812"></a>

## UActorFactoryLevelSequence::GetAssetFromActorInstance

Source/Editor/UnrealEd/Private/Factories/ActorFactoryLevelSequence.h, строка 23 · prototype

```
UObject * UActorFactoryLevelSequence::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126807)

<a id="sym-1126813"></a>

## UActorFactoryPointLight::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactoryPointLight.cpp, строка 14 · function

```
void UActorFactoryPointLight::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 14–30

```
17 Объявляет — TArray<UPointLightComponent*> PointLightComponents;
18 Вызывает NewActor->GetComponents(PointLightComponents)
19 Перебор — for (UPointLightComponent* Component : PointLightComponents)
21   Если (Component && Component->CreationMethod == EComponentCreationMethod::Native)
23     Объявляет — static const auto CVarDefaultLightUnits = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.LightUnits"));
24     Объявляет — ELightUnits DefaultUnits = (ELightUnits)CVarDefaultLightUnits->GetValueOnAnyThread();
26     Обновляет Component->Intensity операцией *= с UPointLightComponent::GetUnitsConversionFactor(Component->IntensityUnits, DefaultUnits, -1.f)
27     Записывает в Component->IntensityUnits значение DefaultUnits
```

<a id="sym-1126814"></a>

## UActorFactoryRectLight::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactoryRectLight.cpp, строка 13 · function

```
void UActorFactoryRectLight::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 13–30

```
16 Объявляет — TArray<URectLightComponent*> RectLightComponents;
17 Вызывает NewActor->GetComponents(RectLightComponents)
18 Перебор — for (URectLightComponent* Component : RectLightComponents)
20   Если (Component && Component->CreationMethod == EComponentCreationMethod::Native)
22     Объявляет — static const auto CVarDefaultLightUnits = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.LightUnits"));
23     Объявляет — ELightUnits DefaultUnits = (ELightUnits)CVarDefaultLightUnits->GetValueOnAnyThread();
26     Обновляет Component->Intensity операцией *= с URectLightComponent::GetUnitsConversionFactor(Component->IntensityUnits, DefaultUnits, .5f)
27     Записывает в Component->IntensityUnits значение DefaultUnits
```

<a id="sym-1126815"></a>

## UActorFactorySpotLight::PostSpawnActor

Source/Editor/UnrealEd/Private/Factories/ActorFactorySpotLight.cpp, строка 14 · function

```
void UActorFactorySpotLight::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 14–30

```
17 Объявляет — TArray<USpotLightComponent*> SpotLightComponents;
18 Вызывает NewActor->GetComponents(SpotLightComponents)
19 Перебор — for (USpotLightComponent* Component : SpotLightComponents)
21   Если (Component && Component->CreationMethod == EComponentCreationMethod::Native)
23     Объявляет — static const auto CVarDefaultLightUnits = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.LightUnits"));
24     Объявляет — ELightUnits DefaultUnits = (ELightUnits)CVarDefaultLightUnits->GetValueOnAnyThread();
26     Обновляет Component->Intensity операцией *= с UPointLightComponent::GetUnitsConversionFactor(Component->IntensityUnits, DefaultUnits, Component->GetCosHalfConeAngle())
27     Записывает в Component->IntensityUnits значение DefaultUnits
```

<a id="sym-1126816"></a>

## UAnimBankFactory::UAnimBankFactory

Source/Editor/UnrealEd/Private/Factories/AnimBankFactory.cpp, строка 20 · function

```
UAnimBankFactory::UAnimBankFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–25

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в bCreateNew значение true
24 Записывает в SupportedClass значение UAnimBank::StaticClass()
```

<a id="sym-1126817"></a>

## UAnimBankFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimBankFactory.cpp, строка 27 · function

```
bool UAnimBankFactory::ConfigureProperties()
```

AST · строки 27–63

```
30 Записывает в TargetSkeleton значение nullptr
33 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
35 Объявляет — FAssetPickerConfig AssetPickerConfig;
38 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
39 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
42 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateUObject(this, &UAnimBankFactory::OnTargetSkeletonSelected)
45 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
47 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreateAnimBankOptions", "Pick Skeleton")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
59 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
60 Вызывает PickerWindow.Reset()
62 Возвращает TargetSkeleton != nullptr
```

<a id="sym-1126818"></a>

## UAnimBankFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimBankFactory.cpp, строка 65 · function

```
UObject * UAnimBankFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 65–80

```
67 Объявляет — UAnimBank* AnimBank = NewObject<UAnimBank>(InParent, Class, Name, Flags);
69 Если (TargetSkeleton)
71   Вызывает AnimBank->SetSkeleton(TargetSkeleton)
74 Если (PreviewSkeletalMesh)
76   Вызывает AnimBank->SetPreviewMesh(PreviewSkeletalMesh)
79 Возвращает AnimBank
```

<a id="sym-1126819"></a>

## UAnimBankFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Private/Factories/AnimBankFactory.cpp, строка 82 · function

```
void UAnimBankFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

AST · строки 82–86

```
84 Записывает в TargetSkeleton значение Cast<USkeleton>(SelectedAsset.GetAsset())
85 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-1126820"></a>

## UAnimBankDataFactory::UAnimBankDataFactory

Source/Editor/UnrealEd/Private/Factories/AnimBankFactory.cpp, строка 88 · function

```
UAnimBankDataFactory::UAnimBankDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 88–93

```
89 Инициализирует — : Super(ObjectInitializer)
91 Записывает в SupportedClass значение UAnimBankData::StaticClass()
92 Записывает в ProviderDataClass значение UAnimBankData::StaticClass()
```

<a id="sym-1126821"></a>

## UAnimBankDataFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimBankFactory.cpp, строка 95 · function

```
bool UAnimBankDataFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-1126822"></a>

## CanCreateAnimBlueprint

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 46 · function

```
bool CanCreateAnimBlueprint(const FAssetData & Skeleton,UClass const * ParentClass)
```

AST · строки 46–59

```
48 Если (Skeleton.IsValid() && ParentClass != nullptr)
50   Если (UAnimBlueprintGeneratedClass const * GeneratedParent = Cast<const UAnimBlueprintGeneratedClass>(ParentClass))
52     Если (GeneratedParent->GetTargetSkeleton() != nullptr && Skeleton.GetExportTextName() != FAssetData(GeneratedParent->GetTargetSkeleton()).GetExportTextName())
54       Возвращает false
58 Возвращает true
```

<a id="sym-1126823"></a>

## SAnimBlueprintCreateDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 67 · function

```
SAnimBlueprintCreateDialog::SLATE_BEGIN_ARGS(SAnimBlueprintCreateDialog)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1126824"></a>

## SAnimBlueprintCreateDialog::SLATE_END_ARGS

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 69 · function

```
SAnimBlueprintCreateDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 69–200

```
74 Записывает в bOkClicked значение false
75 Записывает в ParentClass значение UAnimInstance::StaticClass()
77 Объявляет — const FText TemplateDesc = LOCTEXT("TemplateDesc", "A Template Animation Blueprint has no target skeleton.\nTemplates cannot have direct references to animation assets placed inside of their animation graphs.");
79 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("ChildWindow.Background")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f) [ SNew(SBox) .Visibility(EVisibility::Visible) .WidthOverride(400.0f) .HeightOverride(400.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NewAnimBlueprintDialog.AreaBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SSegmentedControl<bool>) .UniformPadding(FMargin(25.0f,5.0f)) .OnValueChanged_Lambda([this](bool bInNewValue) { bTemplate = bInNewValue; RefreshSkeletonPicker(); }) .Value_Lambda([this](){ return bTemplate; }) +SSegmentedControl<bool>::Slot(false) [ SNew(STextBlock) .Text(LOCTEXT("SpecificSkeleton", "Specific Skeleton")) .TextStyle( FAppStyle::Get(), "NormalText" ) .ToolTipText(LOCTEXT("SpecificSkeletonTooltip", "Choose a specific skeleton to bind your new Animation Blueprint to. The Blueprint will be able to use assets that are compatible with this skeleton.")) ] +SSegmentedControl<bool>::Slot(true) [ SNew(STextBlock) .Text(LOCTEXT("Template", "Template")) .TextStyle(FAppStyle::Get(), "NormalText") .ToolTipText(TemplateDesc) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this](){ return bTemplate ? 1 : 0; }) +SWidgetSwitcher::Slot() [ MakeSkeletonPickerArea() ] +SWidgetSwitcher::Slot() .Padding(5.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .AutoWrapText(true) .Text(TemplateDesc) .TextStyle(FAppStyle::Get(), "NormalText") ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 0.0f, 10.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NewAnimBlueprintDialog.AreaBorder")) [ MakeParentClassPicker() ] ] ] // Ok/Cancel buttons +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(10.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .ToolTipText(LOCTEXT("CreateAnimBlueprintCreate_Tooltip", "Create a new animation Blueprint.\nSelect a target skeleton or whether the animation Blueprint should be a template.\nOptionally select a parent class.")) .IsEnabled_Lambda([this]() { return ParentClass.Get() != nullptr && (bTemplate || TargetSkeleton.IsValid()); }) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SAnimBlueprintCreateDialog::OkClicked) .Text(LOCTEXT("CreateAnimBlueprintCreate", "Create")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SAnimBlueprintCreateDialog::CancelClicked) .Text(LOCTEXT("CreateAnimBlueprintCancel", "Cancel")) ] ] ] ]
```

<a id="sym-1126825"></a>

## SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960102

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 110 · function

```
SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960102(bool bInNewValue)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this]
111 Записывает в bTemplate значение bInNewValue
112 Вызывает RefreshSkeletonPicker()
```

<a id="sym-1126826"></a>

## SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960202

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 114 · function

```
SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960202()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [this]
114 Возвращает bTemplate
```

<a id="sym-1126827"></a>

## SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960302

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 134 · function

```
SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960302()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Возвращает bTemplate ? 1 : 0
```

<a id="sym-1126828"></a>

## SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960402

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 181 · function

```
SAnimBlueprintCreateDialog::SLATE_END_ARGS::__anonc744c9960402()
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [this]
182 Возвращает ParentClass.Get() != nullptr && (bTemplate || TargetSkeleton.IsValid())
```

<a id="sym-1126829"></a>

## SAnimBlueprintCreateDialog::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 203 · function

```
bool SAnimBlueprintCreateDialog::ConfigureProperties(TWeakObjectPtr<UAnimBlueprintFactory> InAnimBlueprintFactory)
```

AST · строки 203–222

```
205 Записывает в AnimBlueprintFactory значение InAnimBlueprintFactory
207 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title( LOCTEXT("CreateAnimBlueprintOptions", "Create Animation Blueprint") ) .SizingRule(ESizingRule::Autosized) .SupportsMinimize(false) .SupportsMaximize(false) [ AsShared() ];
216 Записывает в PickerWindow значение Window
218 Вызывает GEditor->EditorAddModalWindow(Window)
219 Вызывает AnimBlueprintFactory.Reset()
221 Возвращает bOkClicked
```

<a id="sym-1126830"></a>

## SAnimBlueprintCreateDialog::FAnimBlueprintParentFilter::IsClassAllowed

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 231 · function

```
bool SAnimBlueprintCreateDialog::FAnimBlueprintParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 231–235

```
234 Возвращает InFilterFuncs->IfInChildOfClassesSet( AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-1126831"></a>

## SAnimBlueprintCreateDialog::FAnimBlueprintParentFilter::IsUnloadedClassAllowed

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 237 · function

```
bool SAnimBlueprintCreateDialog::FAnimBlueprintParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 237–241

```
240 Возвращает InFilterFuncs->IfInChildOfClassesSet( AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-1126832"></a>

## SAnimBlueprintCreateDialog::MakeParentClassPicker

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 245 · function

```
TSharedRef<SWidget> SAnimBlueprintCreateDialog::MakeParentClassPicker()
```

AST · строки 245–288

```
248 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
251 Объявляет — FClassViewerInitializationOptions Options;
252 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
253 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::TreeView
254 Записывает в Options.InitiallySelectedClass значение UAnimInstance::StaticClass()
257 Записывает в Options.bIsBlueprintBaseOnly значение true
259 Объявляет — TSharedPtr<FAnimBlueprintParentFilter> Filter = MakeShared<FAnimBlueprintParentFilter>();
260 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
263 Вызывает Filter->AllowedChildrenOfClasses.Add(UAnimInstance::StaticClass())
265 Возвращает SNew(SExpandableArea) .ToolTipText(LOCTEXT("ParentClass_Tooltip", "Optionally choose a parent class for your Animation Blueprint")) .Padding(10.0f) .InitiallyCollapsed(true) .MaxHeight(200) .HeaderContent() [ SNew(SBox) .Padding(5.0f) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::Format(LOCTEXT("ParentClassFormat", "Parent Class: {0}"), FText::FromString(ParentClass->GetName())); }) .TextStyle( FAppStyle::Get(), "NormalText" ) ] ] .BodyContent() [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SAnimBlueprintCreateDialog::OnClassPicked)) ]
```

<a id="sym-1126833"></a>

## SAnimBlueprintCreateDialog::MakeParentClassPicker::__anonc744c9960502

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 278 · function

```
SAnimBlueprintCreateDialog::MakeParentClassPicker::__anonc744c9960502()
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [this]
279 Возвращает FText::Format(LOCTEXT("ParentClassFormat", "Parent Class: {0}"), FText::FromString(ParentClass->GetName()))
```

<a id="sym-1126834"></a>

## SAnimBlueprintCreateDialog::OnClassPicked

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 291 · function

```
void SAnimBlueprintCreateDialog::OnClassPicked(UClass * ChosenClass)
```

AST · строки 291–295

```
293 Записывает в ParentClass значение ChosenClass
294 Вызывает RefreshSkeletonPicker()
```

<a id="sym-1126835"></a>

## SAnimBlueprintCreateDialog::RefreshSkeletonPicker

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 297 · function

```
void SAnimBlueprintCreateDialog::RefreshSkeletonPicker()
```

Передаёт управление RefreshSkeletonViewDelegate.ExecuteIfBound с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает RefreshSkeletonViewDelegate.ExecuteIfBound(true)
```

<a id="sym-1126836"></a>

## SAnimBlueprintCreateDialog::MakeSkeletonPickerArea

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 303 · function

```
TSharedRef<SWidget> SAnimBlueprintCreateDialog::MakeSkeletonPickerArea()
```

AST · строки 303–332

```
305 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
307 Объявляет — FAssetPickerConfig AssetPickerConfig;
308 Вызывает AssetPickerConfig.RefreshAssetViewDelegates.Add(&RefreshSkeletonViewDelegate)
309 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
310 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAnimBlueprintCreateDialog::OnSkeletonSelected)
311 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SAnimBlueprintCreateDialog::FilterSkeletonBasedOnParentClass)
312 Записывает в AssetPickerConfig.bAllowNullSelection значение false
313 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
314 Записывает в AssetPickerConfig.InitialAssetSelection значение TargetSkeleton
315 Записывает в AssetPickerConfig.HiddenColumnNames значение { "DiskSize", "AdditionalPreviewSkeletalMeshes", "PreviewSkeletalMesh" }
321 Записывает в AssetPickerConfig.bShowPathInColumnView значение false
322 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
323 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение false
325 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(5.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-1126837"></a>

## SAnimBlueprintCreateDialog::FilterSkeletonBasedOnParentClass

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 334 · function

```
bool SAnimBlueprintCreateDialog::FilterSkeletonBasedOnParentClass(const FAssetData & AssetData)
```

AST · строки 334–337

```
336 Возвращает ! CanCreateAnimBlueprint(AssetData, ParentClass.Get())
```

<a id="sym-1126838"></a>

## SAnimBlueprintCreateDialog::OnSkeletonSelected

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 340 · function

```
void SAnimBlueprintCreateDialog::OnSkeletonSelected(const FAssetData & AssetData)
```

Выполняет присваивание TargetSkeleton из AssetData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в TargetSkeleton значение AssetData
```

<a id="sym-1126839"></a>

## SAnimBlueprintCreateDialog::OkClicked

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 346 · function

```
FReply SAnimBlueprintCreateDialog::OkClicked()
```

AST · строки 346–369

```
348 Если (bTemplate)
350   Записывает в TargetSkeleton значение FAssetData()
353 Если ( AnimBlueprintFactory.IsValid() )
355   Записывает в AnimBlueprintFactory->BlueprintType значение BPTYPE_Normal
356   Записывает в AnimBlueprintFactory->ParentClass значение ParentClass.Get()
357   Записывает в AnimBlueprintFactory->bTemplate значение bTemplate
358   Записывает в AnimBlueprintFactory->TargetSkeleton значение Cast<USkeleton>(TargetSkeleton.GetAsset())
361 Если (! CanCreateAnimBlueprint(TargetSkeleton, ParentClass.Get()))
363   Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("NeedCompatibleSkeleton", "Selected skeleton has to be compatible with selected parent class."))
364   Возвращает FReply::Handled()
366 Вызывает CloseDialog(true)
368 Возвращает FReply::Handled()
```

<a id="sym-1126840"></a>

## SAnimBlueprintCreateDialog::CloseDialog

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 371 · function

```
void SAnimBlueprintCreateDialog::CloseDialog(bool bWasPicked=false)
```

AST · строки 371–378

```
373 Записывает в bOkClicked значение bWasPicked
374 Если ( PickerWindow.IsValid() )
376   Вызывает PickerWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1126841"></a>

## SAnimBlueprintCreateDialog::CancelClicked

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 381 · function

```
FReply SAnimBlueprintCreateDialog::CancelClicked()
```

AST · строки 381–385

```
383 Вызывает CloseDialog()
384 Возвращает FReply::Handled()
```

<a id="sym-1126842"></a>

## SAnimBlueprintCreateDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 387 · function

```
FReply SAnimBlueprintCreateDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 387–395

```
389 Если (InKeyEvent.GetKey() == EKeys::Escape)
391   Вызывает CloseDialog()
392   Возвращает FReply::Handled()
394 Возвращает SWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1126843"></a>

## UAnimBlueprintFactory::UAnimBlueprintFactory

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 431 · function

```
UAnimBlueprintFactory::UAnimBlueprintFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 431–438

```
432 Инициализирует — : Super(ObjectInitializer)
434 Записывает в bCreateNew значение true
435 Записывает в bEditAfterNew значение true
436 Записывает в SupportedClass значение UAnimBlueprint::StaticClass()
437 Записывает в ParentClass значение UAnimInstance::StaticClass()
```

<a id="sym-1126844"></a>

## UAnimBlueprintFactory::GetDisplayName

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 440 · function

```
FText UAnimBlueprintFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimationBlueprintFactoryDescription", "Animation Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает LOCTEXT("AnimationBlueprintFactoryDescription", "Animation Blueprint")
```

<a id="sym-1126845"></a>

## UAnimBlueprintFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 445 · function

```
bool UAnimBlueprintFactory::ConfigureProperties()
```

AST · строки 445–449

```
447 Объявляет — TSharedRef<SAnimBlueprintCreateDialog> Dialog = SNew(SAnimBlueprintCreateDialog);
448 Возвращает Dialog->ConfigureProperties(this)
```

<a id="sym-1126846"></a>

## UAnimBlueprintFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 451 · function

```
UObject * UAnimBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 451–503

```
454 Вызывает check(Class->IsChildOf(UAnimBlueprint::StaticClass()))
456 Если (BlueprintType != BPTYPE_Interface && ((ParentClass == nullptr) || !FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass) || !ParentClass->IsChildOf(UAnimInstance::StaticClass())))
458   Объявляет — FFormatNamedArguments Args;
459   Вызывает Args.Add( TEXT("ClassName"), (ParentClass != nullptr) ? FText::FromString( ParentClass->GetName() ) : LOCTEXT("Null", "(null)") )
460   Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("CannotCreateAnimBlueprint", "Cannot create an Anim Blueprint based on the class '{ClassName}'."), Args ) )
461   Возвращает nullptr
463 Иначе
465   Объявляет — UClass* ClassToUse = BlueprintType == BPTYPE_Interface ? UAnimLayerInterface::StaticClass() : ParentClass.Get();
466   Объявляет — UAnimBlueprint* NewBP = CastChecked<UAnimBlueprint>(FKismetEditorUtilities::CreateBlueprint(ClassToUse, InParent, Name, BlueprintType, UAnimBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), CallingContext));
469   Если (NewBP->ParentAssetOverrides.Num() > 0)
472     Вызывает FKismetEditorUtilities::CompileBlueprint(NewBP)
475   Если (bTemplate)
477     Записывает в NewBP->bIsTemplate значение true
478     Записывает в NewBP->TargetSkeleton значение nullptr
480   Иначе
482     Записывает в NewBP->bIsTemplate значение false
483     Записывает в NewBP->TargetSkeleton значение TargetSkeleton
487   Если (UAnimBlueprintGeneratedClass* TypedNewClass = Cast<UAnimBlueprintGeneratedClass>(NewBP->GeneratedClass))
489     Записывает в TypedNewClass->TargetSkeleton значение TargetSkeleton
491   Если (UAnimBlueprintGeneratedClass* TypedNewClass_SKEL = Cast<UAnimBlueprintGeneratedClass>(NewBP->SkeletonGeneratedClass))
493     Записывает в TypedNewClass_SKEL->TargetSkeleton значение TargetSkeleton
496   Если (TargetSkeleton && PreviewSkeletalMesh)
498     Вызывает NewBP->SetPreviewMesh(PreviewSkeletalMesh)
501   Возвращает NewBP
```

<a id="sym-1126847"></a>

## UAnimBlueprintFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 505 · function

```
UObject * UAnimBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-1126848"></a>

## UAnimLayerInterfaceFactory::UAnimLayerInterfaceFactory

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 514 · function

```
UAnimLayerInterfaceFactory::UAnimLayerInterfaceFactory()
```

Выполняет присваивание BlueprintType из BPTYPE_Interface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 514–517

```
516 Записывает в BlueprintType значение BPTYPE_Interface
```

<a id="sym-1126849"></a>

## UAnimLayerInterfaceFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 519 · function

```
bool UAnimLayerInterfaceFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 519–522

```
521 Возвращает true
```

<a id="sym-1126850"></a>

## UAnimLayerInterfaceFactory::GetDisplayName

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 524 · function

```
FText UAnimLayerInterfaceFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimationLayerInterfaceFactoryDescription", "Animation Layer Interface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает LOCTEXT("AnimationLayerInterfaceFactoryDescription", "Animation Layer Interface")
```

<a id="sym-1126851"></a>

## UAnimLayerInterfaceFactory::GetNewAssetThumbnailOverride

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 529 · function

```
FName UAnimLayerInterfaceFactory::GetNewAssetThumbnailOverride() const
```

Возвращает результат TEXT с аргументами "ClassThumbnail.BlueprintInterface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает TEXT("ClassThumbnail.BlueprintInterface")
```

<a id="sym-1126852"></a>

## UAnimLayerInterfaceFactory::GetMenuCategories

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 534 · function

```
uint32 UAnimLayerInterfaceFactory::GetMenuCategories() const
```

AST · строки 534–537

```
536 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-1126853"></a>

## UAnimLayerInterfaceFactory::GetToolTip

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 539 · function

```
FText UAnimLayerInterfaceFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "AnimationLayerInterfaceTooltip", "An Animation Layer Interface is a collection of one or more animation graphs - name only, no implementation - that can be added to other Animation Blueprints. These other Blueprints are then expected to implement the graphs of the Animation Layer Interface in a unique manner.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает LOCTEXT("AnimationLayerInterfaceTooltip", "An Animation Layer Interface is a collection of one or more animation graphs - name only, no implementation - that can be added to other Animation Blueprints. These other Blueprints are then expected to implement the graphs of the Animation Layer Interface in a unique manner.")
```

<a id="sym-1126854"></a>

## UAnimLayerInterfaceFactory::GetToolTipDocumentationExcerpt

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 544 · function

```
FString UAnimLayerInterfaceFactory::GetToolTipDocumentationExcerpt() const
```

Возвращает результат TEXT с аргументами "UAnimationBlueprint_LayerInterface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает TEXT("UAnimationBlueprint_LayerInterface")
```

<a id="sym-1126855"></a>

## UAnimLayerInterfaceFactory::GetDefaultNewAssetName

Source/Editor/UnrealEd/Private/Factories/AnimBlueprintFactory.cpp, строка 549 · function

```
FString UAnimLayerInterfaceFactory::GetDefaultNewAssetName() const
```

AST · строки 549–552

```
551 Возвращает FString(TEXT("NewAnimLayerInterface"))
```

<a id="sym-1126856"></a>

## UAnimBoneCompressionSettingsFactory::UAnimBoneCompressionSettingsFactory

Source/Editor/UnrealEd/Private/Factories/AnimBoneCompressionSettingsFactory.cpp, строка 18 · function

```
UAnimBoneCompressionSettingsFactory::UAnimBoneCompressionSettingsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bCreateNew значение true
22 Записывает в SupportedClass значение UAnimBoneCompressionSettings::StaticClass()
```

<a id="sym-1126857"></a>

## UAnimBoneCompressionSettingsFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimBoneCompressionSettingsFactory.cpp, строка 25 · function

```
UObject * UAnimBoneCompressionSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–28

```
27 Возвращает NewObject<UAnimBoneCompressionSettings>(InParent, Class, Name, Flags)
```

<a id="sym-1126858"></a>

## UAnimCompositeFactory::UAnimCompositeFactory

Source/Editor/UnrealEd/Private/Factories/AnimCompositeFactory.cpp, строка 26 · function

```
UAnimCompositeFactory::UAnimCompositeFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–31

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в bCreateNew значение true
30 Записывает в SupportedClass значение UAnimComposite::StaticClass()
```

<a id="sym-1126859"></a>

## UAnimCompositeFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimCompositeFactory.cpp, строка 33 · function

```
bool UAnimCompositeFactory::ConfigureProperties()
```

AST · строки 33–70

```
36 Записывает в TargetSkeleton значение NULL
37 Записывает в SourceAnimation значение NULL
40 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
42 Объявляет — FAssetPickerConfig AssetPickerConfig;
45 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
46 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
49 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateUObject(this, &UAnimCompositeFactory::OnTargetSkeletonSelected)
52 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
54 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreateAnimCompositeOptions", "Pick Skeleton")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
66 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
67 Вызывает PickerWindow.Reset()
69 Возвращает TargetSkeleton != NULL
```

<a id="sym-1126860"></a>

## UAnimCompositeFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimCompositeFactory.cpp, строка 72 · function

```
UObject * UAnimCompositeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 72–102

```
74 Если (TargetSkeleton || SourceAnimation)
76   Объявляет — UAnimComposite* AnimComposite = NewObject<UAnimComposite>(InParent, Class, Name, Flags);
78   Если (SourceAnimation)
80     Объявляет — USkeleton* SourceSkeleton = SourceAnimation->GetSkeleton();
82     Вызывает check(TargetSkeleton == NULL || TargetSkeleton == SourceSkeleton)
83     Записывает в TargetSkeleton значение SourceSkeleton
85     Объявляет — FAnimSegment NewSegment;
86     Вызывает NewSegment.SetAnimReference(SourceAnimation, true)
88     Вызывает AnimComposite->AnimationTrack.AnimSegments.Add(NewSegment)
89     Вызывает AnimComposite->SetCompositeLength(AnimComposite->AnimationTrack.GetLength())
92   Вызывает AnimComposite->SetSkeleton( TargetSkeleton )
93   Если (PreviewSkeletalMesh)
95     Вызывает AnimComposite->SetPreviewMesh(PreviewSkeletalMesh)
98   Возвращает AnimComposite
101 Возвращает NULL
```

<a id="sym-1126861"></a>

## UAnimCompositeFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Private/Factories/AnimCompositeFactory.cpp, строка 104 · function

```
void UAnimCompositeFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

AST · строки 104–108

```
106 Записывает в TargetSkeleton значение Cast<USkeleton>(SelectedAsset.GetAsset())
107 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-1126862"></a>

## UAnimCurveCompressionSettingsFactory::UAnimCurveCompressionSettingsFactory

Source/Editor/UnrealEd/Private/Factories/AnimCurveCompressionSettingsFactory.cpp, строка 13 · function

```
UAnimCurveCompressionSettingsFactory::UAnimCurveCompressionSettingsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение true
17 Записывает в SupportedClass значение UAnimCurveCompressionSettings::StaticClass()
```

<a id="sym-1126863"></a>

## UAnimCurveCompressionSettingsFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimCurveCompressionSettingsFactory.cpp, строка 20 · function

```
UObject * UAnimCurveCompressionSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–27

```
22 Объявляет — UAnimCurveCompressionSettings* Settings = NewObject<UAnimCurveCompressionSettings>(InParent, Class, Name, Flags);
23 Записывает в Settings->Codec значение NewObject<UAnimCurveCompressionCodec_CompressedRichCurve>(Settings)
24 Вызывает Settings->Codec->SetFlags(RF_Transactional)
26 Возвращает Settings
```

<a id="sym-1126864"></a>

## UAnimMontageFactory::UAnimMontageFactory

Source/Editor/UnrealEd/Private/Factories/AnimMontageFactory.cpp, строка 26 · function

```
UAnimMontageFactory::UAnimMontageFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–31

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в bCreateNew значение true
30 Записывает в SupportedClass значение UAnimMontage::StaticClass()
```

<a id="sym-1126865"></a>

## UAnimMontageFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimMontageFactory.cpp, строка 33 · function

```
bool UAnimMontageFactory::ConfigureProperties()
```

AST · строки 33–70

```
36 Записывает в TargetSkeleton значение NULL
37 Записывает в SourceAnimation значение NULL
40 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
42 Объявляет — FAssetPickerConfig AssetPickerConfig;
45 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
46 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
49 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateUObject(this, &UAnimMontageFactory::OnTargetSkeletonSelected)
52 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
54 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreateAnimMontageOptions", "Pick Skeleton")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
66 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
67 Вызывает PickerWindow.Reset()
69 Возвращает TargetSkeleton != NULL
```

<a id="sym-1126866"></a>

## UAnimMontageFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimMontageFactory.cpp, строка 72 · function

```
UObject * UAnimMontageFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 72–108

```
74 Если (TargetSkeleton || SourceAnimation)
76   Объявляет — UAnimMontage* AnimMontage = NewObject<UAnimMontage>(InParent, Class, Name, Flags);
78   Если (SourceAnimation)
80     Объявляет — USkeleton* SourceSkeleton = SourceAnimation->GetSkeleton();
82     Вызывает check(TargetSkeleton == NULL || TargetSkeleton == SourceSkeleton)
83     Записывает в TargetSkeleton значение SourceSkeleton
85     Объявляет — FAnimSegment NewSegment;
86     Вызывает NewSegment.SetAnimReference(SourceAnimation, true)
88     Объявляет — FSlotAnimationTrack& NewTrack = AnimMontage->SlotAnimTracks[0];
89     Вызывает NewTrack.AnimTrack.AnimSegments.Add(NewSegment)
91     Вызывает AnimMontage->SetCompositeLength(SourceAnimation->GetPlayLength())
93     Вызывает AnimMontage->UpdateCommonTargetFrameRate()
96   Вызывает AnimMontage->SetSkeleton(TargetSkeleton)
97   Если (PreviewSkeletalMesh)
99     Вызывает AnimMontage->SetPreviewMesh(PreviewSkeletalMesh)
102   Вызывает EnsureStartingSection(AnimMontage)
104   Возвращает AnimMontage
107 Возвращает NULL
```

<a id="sym-1126867"></a>

## UAnimMontageFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Private/Factories/AnimMontageFactory.cpp, строка 110 · function

```
void UAnimMontageFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

AST · строки 110–114

```
112 Записывает в TargetSkeleton значение Cast<USkeleton>(SelectedAsset.GetAsset())
113 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-1126868"></a>

## UAnimMontageFactory::EnsureStartingSection

Source/Editor/UnrealEd/Private/Factories/AnimMontageFactory.cpp, строка 116 · function

```
bool UAnimMontageFactory::EnsureStartingSection(UAnimMontage * Montage)
```

AST · строки 116–136

```
118 Объявляет — bool bModified = false;
119 Если (Montage->CompositeSections.Num() <= 0)
121   Объявляет — FCompositeSection NewSection;
122   Вызывает NewSection.SetTime(0.0f)
123   Записывает в NewSection.SectionName значение FName(TEXT("Default"))
124   Вызывает Montage->CompositeSections.Add(NewSection)
125   Записывает в bModified значение true
128 Вызывает check(Montage->CompositeSections.Num() > 0)
129 Если (Montage->CompositeSections[0].GetTime() > 0.0f)
131   Вызывает Montage->CompositeSections[0].SetTime(0.0f)
132   Записывает в bModified значение true
135 Возвращает bModified
```

<a id="sym-1126869"></a>

## UAnimSequenceFactory::UAnimSequenceFactory

Source/Editor/UnrealEd/Private/Factories/AnimSequenceFactory.cpp, строка 24 · function

```
UAnimSequenceFactory::UAnimSequenceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–29

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в bCreateNew значение true
28 Записывает в SupportedClass значение UAnimSequence::StaticClass()
```

<a id="sym-1126870"></a>

## UAnimSequenceFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimSequenceFactory.cpp, строка 31 · function

```
bool UAnimSequenceFactory::ConfigureProperties()
```

AST · строки 31–67

```
34 Записывает в TargetSkeleton значение nullptr
37 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
39 Объявляет — FAssetPickerConfig AssetPickerConfig;
42 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
43 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
46 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateUObject(this, &UAnimSequenceFactory::OnTargetSkeletonSelected)
49 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
51 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreateAnimSequenceOptions", "Pick Skeleton")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
63 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
64 Вызывает PickerWindow.Reset()
66 Возвращает TargetSkeleton != nullptr
```

<a id="sym-1126871"></a>

## UAnimSequenceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimSequenceFactory.cpp, строка 69 · function

```
UObject * UAnimSequenceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 69–87

```
71 Объявляет — UAnimSequence* AnimSequence = NewObject<UAnimSequence>(InParent, Class, Name, Flags);
73 Если (TargetSkeleton)
75   Вызывает AnimSequence->SetSkeleton(TargetSkeleton)
78 Вызывает AnimSequence->GetController().InitializeModel()
79 Вызывает AnimSequence->GetController().SetNumberOfFrames(1)
80 Если (PreviewSkeletalMesh)
82   Вызывает AnimSequence->SetPreviewMesh(PreviewSkeletalMesh)
84 Вызывает AnimSequence->GetController().NotifyPopulated()
86 Возвращает AnimSequence
```

<a id="sym-1126872"></a>

## UAnimSequenceFactory::OnTargetSkeletonSelected

Source/Editor/UnrealEd/Private/Factories/AnimSequenceFactory.cpp, строка 89 · function

```
void UAnimSequenceFactory::OnTargetSkeletonSelected(const FAssetData & SelectedAsset)
```

AST · строки 89–93

```
91 Записывает в TargetSkeleton значение Cast<USkeleton>(SelectedAsset.GetAsset())
92 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-1126873"></a>

## UAnimStreamableFactory::UAnimStreamableFactory

Source/Editor/UnrealEd/Private/Factories/AnimStreamableFactory.cpp, строка 25 · function

```
UAnimStreamableFactory::UAnimStreamableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–30

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в bCreateNew значение false
29 Записывает в SupportedClass значение UAnimStreamable::StaticClass()
```

<a id="sym-1126874"></a>

## UAnimStreamableFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/AnimStreamableFactory.cpp, строка 32 · function

```
bool UAnimStreamableFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–69

```
68 Возвращает true
```

<a id="sym-1126875"></a>

## UAnimStreamableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/AnimStreamableFactory.cpp, строка 71 · function

```
UObject * UAnimStreamableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 71–83

```
73 Если (SourceAnimation)
75   Объявляет — UAnimStreamable* StreamableAnim = NewObject<UAnimStreamable>(InParent, Class, Name, Flags);
77   Вызывает StreamableAnim->InitFrom(SourceAnimation)
79   Возвращает StreamableAnim
82 Возвращает NULL
```

<a id="sym-1126876"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogCSVImportFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1126877"></a>

## FCSVImportSettings::FCSVImportSettings

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 37 · function

```
FCSVImportSettings::FCSVImportSettings()
```

AST · строки 37–42

```
39 Записывает в ImportRowStruct значение nullptr
40 Записывает в ImportType значение ECSVImportType::ECSV_DataTable
41 Записывает в ImportCurveInterpMode значение ERichCurveInterpMode::RCIM_Linear
```

<a id="sym-1126878"></a>

## GetCurveClass

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 45 · function

```
UClass * GetCurveClass(ECSVImportType ImportType)
```

AST · строки 45–58

```
47 Выбор ветви — switch( ImportType )
49   Ветка ECSVImportType::ECSV_CurveFloat
50     Возвращает UCurveFloat::StaticClass()
51   Ветка ECSVImportType::ECSV_CurveVector
52     Возвращает UCurveVector::StaticClass()
53   Ветка ECSVImportType::ECSV_CurveLinearColor
54     Возвращает UCurveLinearColor::StaticClass()
55   Ветка default
56     Возвращает UCurveVector::StaticClass()
```

<a id="sym-1126879"></a>

## UCSVImportFactory::UCSVImportFactory

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 61 · function

```
UCSVImportFactory::UCSVImportFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 61–76

```
62 Инициализирует — : Super(ObjectInitializer)
65 Записывает в bCreateNew значение false
66 Записывает в bEditAfterNew значение true
67 Записывает в SupportedClass значение UDataTable::StaticClass()
69 Записывает в bEditorImport значение true
70 Записывает в bText значение true
73 Операция — --ImportPriority
75 Вызывает Formats.Add(TEXT("csv;Comma-separated values"))
```

<a id="sym-1126880"></a>

## UCSVImportFactory::IsAutomatedImport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 78 · function

```
bool UCSVImportFactory::IsAutomatedImport() const
```

AST · строки 78–82

```
80 Возвращает Super::IsAutomatedImport() || AutomatedImportSettings.bForceAutomatedImport
```

<a id="sym-1126881"></a>

## UCSVImportFactory::GetDisplayName

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 84 · function

```
FText UCSVImportFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CSVImportFactoryDescription", "Comma Separated Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает LOCTEXT("CSVImportFactoryDescription", "Comma Separated Values")
```

<a id="sym-1126882"></a>

## UCSVImportFactory::DoesSupportClass

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 89 · function

```
bool UCSVImportFactory::DoesSupportClass(UClass * Class)
```

AST · строки 89–92

```
91 Возвращает (Class == UDataTable::StaticClass() || Class == UCurveTable::StaticClass() || Class == UCurveFloat::StaticClass() || Class == UCurveVector::StaticClass() || Class == UCurveLinearColor::StaticClass() )
```

<a id="sym-1126883"></a>

## UCSVImportFactory::FactoryCanImport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 94 · function

```
bool UCSVImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 94–103

```
96 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
98 Если (Extension == TEXT("csv"))
100   Возвращает true
102 Возвращает false
```

<a id="sym-1126884"></a>

## UCSVImportFactory::GetImportSettingsParser

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 105 · function

```
IImportSettingsParser * UCSVImportFactory::GetImportSettingsParser()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 105–108

```
107 Возвращает this
```

<a id="sym-1126885"></a>

## UCSVImportFactory::CleanUp

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 110 · function

```
void UCSVImportFactory::CleanUp()
```

AST · строки 110–116

```
112 Вызывает Super::CleanUp()
114 Записывает в bImportAll значение false
115 Записывает в DataTableImportOptions значение nullptr
```

<a id="sym-1126886"></a>

## UCSVImportFactory::FactoryCreateFile

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 118 · function

```
UObject * UCSVImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 118–140

```
122 Объявляет — FString FileExtension = FPaths::GetExtension(Filename);
125 Вызывает check(bText)
127 Объявляет — FString Data;
128 Если (!FFileHelper::LoadFileToString(Data, *Filename, FFileHelper::EHashOptions::None, FILEREAD_AllowWrite))
130   Вызывает UE_LOGF(LogCSVImportFactory, Error, "Failed to load file '%ls' to string", *Filename)
131   Возвращает nullptr
134 Вызывает ParseParms(Parms)
135 Объявляет — const TCHAR* Ptr = *Data;
137 Возвращает FactoryCreateText(InClass, InParent, InName, Flags, nullptr, *FileExtension, Ptr, Ptr + Data.Len(), Warn, bOutOperationCanceled)
```

<a id="sym-1126887"></a>

## UCSVImportFactory::FactoryCreateText

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 142 · function

```
UObject * UCSVImportFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 142–414

```
144 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
146 Записывает в bOutOperationCanceled значение false
149 Объявляет — UDataTable* ExistingTable = FindObject<UDataTable>(InParent, *InName.ToString());
150 Объявляет — UCurveTable* ExistingCurveTable = FindObject<UCurveTable>(InParent, *InName.ToString());
151 Объявляет — UCurveBase* ExistingCurve = FindObject<UCurveBase>(InParent, *InName.ToString());
153 Объявляет — FCSVImportSettings ImportSettings;
155 Объявляет — bool bHaveInfo = false;
156 Объявляет — bool bReimportingCurveTable = false;
158 Если (IsAutomatedImport())
160   Записывает в ImportSettings значение AutomatedImportSettings
163   Записывает в bHaveInfo значение ImportSettings.ImportRowStruct != nullptr || ImportSettings.ImportType != ECSVImportType::ECSV_DataTable
165 Иначе
165   Если (ExistingTable != nullptr)
167     Записывает в ImportSettings.ImportType значение ECSVImportType::ECSV_DataTable
168     Записывает в ImportSettings.ImportRowStruct значение ExistingTable->RowStruct
170     Записывает в bHaveInfo значение true
172   Иначе
172     Если (ExistingCurveTable != nullptr)
174       Записывает в ImportSettings.ImportType значение ECSVImportType::ECSV_CurveTable
175       Записывает в bReimportingCurveTable значение true
177       Если (ExistingCurveTable->ImportCurveInterpMode != RCIM_None)
179         Записывает в ImportSettings.ImportCurveInterpMode значение ExistingCurveTable->ImportCurveInterpMode
180         Записывает в bHaveInfo значение true
183     Иначе
183       Если (ExistingCurve != nullptr)
185         Если (ExistingCurve->IsA(UCurveFloat::StaticClass()))
187           Записывает в ImportSettings.ImportType значение ECSVImportType::ECSV_CurveFloat
189         Иначе
189           Если (ExistingCurve->IsA(UCurveLinearColor::StaticClass()))
191             Записывает в ImportSettings.ImportType значение ECSVImportType::ECSV_CurveLinearColor
193           Иначе
195             Записывает в ImportSettings.ImportType значение ECSVImportType::ECSV_CurveVector
197         Записывает в bHaveInfo значение true
199       Иначе
199         Если (bImportAll)
201           Записывает в ImportSettings значение AutomatedImportSettings
202           Записывает в bHaveInfo значение true
205 Записывает в ImportSettings.bDataIsJson значение FString(Type).Equals(TEXT("json"), ESearchCase::IgnoreCase)
206 Объявляет — bool bDoImport = true;
209 Если (!bHaveInfo && !IsAutomatedImport())
211   Объявляет — TSharedPtr<SWindow> ParentWindow;
213   Если (FModuleManager::Get().IsModuleLoaded( "MainFrame" ))
215     Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>( "MainFrame" );
216     Записывает в ParentWindow значение MainFrame.GetParentWindow()
219   Объявляет — TSharedPtr<SCSVImportOptions> ImportOptionsWindow;
221   Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title( LOCTEXT("DataTableOptionsWindowTitle", "DataTable Options" )) .SizingRule( ESizingRule::Autosized );
225   Объявляет — FString ParentFullPath;
227   Если (InParent)
229     Записывает в ParentFullPath значение InParent->GetPathName()
232   Записывает в DataTableImportOptions значение NewObject<UDataTable>(this)
234   Вызывает Window->SetContent ( SAssignNew(ImportOptionsWindow, SCSVImportOptions) .WidgetWindow(Window) .FullPath(FText::FromString(ParentFullPath)) .TempImportDataTable(DataTableImportOptions) .bReimportingCurveTable(bReimportingCurveTable) )
243   Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
245   Записывает в ImportSettings.ImportType значение ImportOptionsWindow->GetSelectedImportType()
246   Записывает в ImportSettings.ImportRowStruct значение ImportOptionsWindow->GetSelectedRowStruct()
247   Записывает в ImportSettings.ImportCurveInterpMode значение ImportOptionsWindow->GetSelectedCurveIterpMode()
249   Записывает в bDoImport значение ImportOptionsWindow->ShouldImport()
250   Записывает в bImportAll значение ImportOptionsWindow->ShouldImportAll()
251   Записывает в bOutOperationCanceled значение !bDoImport
253   Если (bImportAll)
255     Записывает в AutomatedImportSettings значение ImportSettings
258 Иначе
258   Если (!bHaveInfo && IsAutomatedImport())
260     Если (ImportSettings.ImportType == ECSVImportType::ECSV_DataTable && !ImportSettings.ImportRowStruct)
262       Вызывает UE_LOGF(LogCSVImportFactory, Error, "A Data table row type must be specified in the import settings json file for automated import")
264     Записывает в bDoImport значение false
267 Объявляет — UObject* NewAsset = nullptr;
268 Если (bDoImport)
271   Объявляет — int32 NumChars = UE_PTRDIFF_TO_INT32(BufferEnd - Buffer);
272   Объявляет — TArray<TCHAR, FString::AllocatorType>& StringChars = ImportSettings.DataToImport.GetCharArray();
273   Вызывает StringChars.AddUninitialized(NumChars+1)
274   Вызывает FMemory::Memcpy(StringChars.GetData(), Buffer, NumChars*sizeof(TCHAR))
275   Записывает в StringChars.Last() значение 0
277   Объявляет — TArray<FString> Problems;
279   Если (ImportSettings.ImportType == ECSVImportType::ECSV_DataTable)
281     Объявляет — UDataTable* TempImportDataTable = NewObject<UDataTable>(this);
282     Если (DataTableImportOptions)
284       Вызывает TempImportDataTable->CopyImportOptions(DataTableImportOptions)
287     Объявляет — TMap<FName, TUniquePtr<uint8[]>> TempRowMap;
290     Объявляет — UDataTable::FOnDataTableChanged OldOnDataTableChanged;
291     Объявляет — UClass* DataTableClass = UDataTable::StaticClass();
292     Если (ExistingTable != nullptr)
294       Вызывает TempImportDataTable->CopyImportOptions(ExistingTable)
295       Записывает в OldOnDataTableChanged значение MoveTemp(ExistingTable->OnDataTableChanged())
296       Вызывает ExistingTable->OnDataTableChanged().Clear()
297       Записывает в DataTableClass значение ExistingTable->GetClass()
299       Объявляет — TMap<FName, uint8*> ExistingTableRowMap;
300       Записывает в ExistingTableRowMap значение ExistingTable->GetRowMap()
302       Если (ExistingTable->bPreserveExistingValues)
305         Перебор — for (const TPair<FName, uint8*>& TableRow : ExistingTableRowMap)
307           Вызывает TempRowMap.Add(TableRow.Key, CopyRow(TableRow.Value, ExistingTable->RowStruct))
311       Вызывает ExistingTable->EmptyTable()
315     Объявляет — UDataTable* NewTable = NewObject<UDataTable>(InParent, DataTableClass, InName, Flags);
316     Записывает в TempImportDataTable->RowStruct значение ImportSettings.ImportRowStruct
318     Вызывает NewTable->CopyImportOptions(TempImportDataTable)
319     Если (!CurrentFilename.IsEmpty())
321       Вызывает NewTable->AssetImportData->Update(CurrentFilename)
324     Если (NewTable->bPreserveExistingValues && ExistingTable)
326       Вызывает ensure(NewTable->RowStruct == ExistingTable->RowStruct)
328       Перебор — for (TPair<FName, TUniquePtr<uint8[]>>& Row : TempRowMap)
330         Если (const FTableRowBase* RowBase = reinterpret_cast<FTableRowBase*>(Row.Value.Get()))
332           Вызывает NewTable->AddRow(Row.Key, *RowBase)
338     Записывает в Problems значение DoImportDataTable(ImportSettings, NewTable)
341     Записывает в NewTable->OnDataTableChanged() значение MoveTemp(OldOnDataTableChanged)
342     Вызывает NewTable->OnDataTableChanged().Broadcast()
345     Вызывает UE_LOGF(LogCSVImportFactory, Log, "Imported DataTable '%ls' - %d Problems", *InName.ToString(), Problems.Num())
346     Записывает в NewAsset значение NewTable
348   Иначе
348     Если (ImportSettings.ImportType == ECSVImportType::ECSV_CurveTable)
350       Объявляет — UClass* CurveTableClass = UCurveTable::StaticClass();
353       Объявляет — UCurveTable::FOnCurveTableChanged OldOnCurveTableChanged;
354       Если (ExistingCurveTable != nullptr)
356         Записывает в OldOnCurveTableChanged значение MoveTemp(ExistingCurveTable->OnCurveTableChanged())
357         Вызывает ExistingCurveTable->OnCurveTableChanged().Clear()
358         Записывает в CurveTableClass значение ExistingCurveTable->GetClass()
359         Вызывает ExistingCurveTable->EmptyTable()
363       Объявляет — UCurveTable* NewTable = NewObject<UCurveTable>(InParent, CurveTableClass, InName, Flags);
364       Если (!CurrentFilename.IsEmpty())
366         Вызывает NewTable->AssetImportData->Update(CurrentFilename)
370       Записывает в Problems значение DoImportCurveTable(ImportSettings, NewTable)
373       Записывает в NewTable->OnCurveTableChanged() значение MoveTemp(OldOnCurveTableChanged)
374       Вызывает NewTable->OnCurveTableChanged().Broadcast()
377       Вызывает UE_LOGF(LogCSVImportFactory, Log, "Imported CurveTable '%ls' - %d Problems", *InName.ToString(), Problems.Num())
378       Записывает в NewAsset значение NewTable
380     Иначе
380       Если (ImportSettings.ImportType == ECSVImportType::ECSV_CurveFloat || ImportSettings.ImportType == ECSVImportType::ECSV_CurveVector || ImportSettings.ImportType == ECSVImportType::ECSV_CurveLinearColor)
383         Объявляет — UCurveBase* NewCurve = NewObject<UCurveBase>(InParent, GetCurveClass(ImportSettings.ImportType), InName, Flags);
384         Записывает в Problems значение DoImportCurve(ImportSettings, NewCurve)
386         Вызывает UE_LOGF(LogCSVImportFactory, Log, "Imported Curve '%ls' - %d Problems", *InName.ToString(), Problems.Num())
387         Вызывает NewCurve->AssetImportData->Update(CurrentFilename)
388         Записывает в NewAsset значение NewCurve
391   Если (Problems.Num() > 0)
393     Объявляет — FString AllProblems;
395     Цикл — for (int32 ProbIdx=0; ProbIdx<Problems.Num(); ProbIdx++)
398       Вызывает UE_LOGF(LogCSVImportFactory, Log, "%d:%ls", ProbIdx, *Problems[ProbIdx])
399       Обновляет AllProblems операцией += с Problems[ProbIdx]
400       Обновляет AllProblems операцией += с TEXT("\n")
403     Если (!IsAutomatedImport())
406       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(AllProblems))
411 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, NewAsset)
413 Возвращает NewAsset
```

<a id="sym-1126888"></a>

## UCSVImportFactory::ReimportCSV

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 416 · function

```
EReimportResult::Type UCSVImportFactory::ReimportCSV(UObject * Obj)
```

AST · строки 416–435

```
418 Объявляет — EReimportResult::Type Result = EReimportResult::Failed;
420 Если (UCurveBase* Curve = Cast<UCurveBase>(Obj))
422   Записывает в Result значение Reimport(Curve, Curve->AssetImportData->GetFirstFilename())
424 Иначе
424   Если (UCurveTable* CurveTable = Cast<UCurveTable>(Obj))
426     Записывает в Result значение Reimport(CurveTable, CurveTable->AssetImportData->GetFirstFilename())
428   Иначе
428     Если (UDataTable* DataTable = Cast<UDataTable>(Obj))
430       Вызывает FDataTableEditorUtils::BroadcastPreChange(DataTable, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
431       Записывает в Result значение Reimport(DataTable, DataTable->AssetImportData->GetFirstFilename())
432       Вызывает FDataTableEditorUtils::BroadcastPostChange(DataTable, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
434 Возвращает Result
```

<a id="sym-1126889"></a>

## UCSVImportFactory::ParseFromJson

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 437 · function

```
void UCSVImportFactory::ParseFromJson(TSharedRef<class FJsonObject> ImportSettingsJson)
```

AST · строки 437–440

```
439 Вызывает FJsonObjectConverter::JsonObjectToUStruct(ImportSettingsJson, FCSVImportSettings::StaticStruct(), &AutomatedImportSettings, 0, 0)
```

<a id="sym-1126890"></a>

## UCSVImportFactory::Reimport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 442 · function

```
EReimportResult::Type UCSVImportFactory::Reimport(UObject * Obj,const FString & Path)
```

AST · строки 442–463

```
444 Если (Path.IsEmpty() == false)
446   Объявляет — FString FilePath = IFileManager::Get().ConvertToRelativePath(*Path);
448   Объявляет — FString Data;
449   Если ( FFileHelper::LoadFileToString( Data, *FilePath, FFileHelper::EHashOptions::None, FILEREAD_AllowWrite) )
451     Объявляет — const TCHAR* Ptr = *Data;
452     Записывает в CurrentFilename значение FilePath
453     Объявляет — bool bWasCancelled = false;
454     Объявляет — UObject* Result = FactoryCreateText(Obj->GetClass(), Obj->GetOuter(), Obj->GetFName(), Obj->GetFlags(), nullptr, *FPaths::GetExtension(FilePath), Ptr, Ptr+Data.Len(), nullptr, bWasCancelled);
455     Если (bWasCancelled)
457       Возвращает EReimportResult::Cancelled
459     Возвращает Result ? EReimportResult::Succeeded : EReimportResult::Failed
462 Возвращает EReimportResult::Failed
```

<a id="sym-1126891"></a>

## UCSVImportFactory::CopyRow

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 465 · function

```
TUniquePtr<uint8[]> UCSVImportFactory::CopyRow(const uint8 * RowData,const UScriptStruct * RowStruct) const
```

AST · строки 465–472

```
467 Объявляет — const int32 RowSize = RowStruct->GetStructureSize();
468 Объявляет — TUniquePtr<uint8[]> NewRowData = MakeUnique<uint8[]>(RowSize);
469 Вызывает RowStruct->InitializeStruct(NewRowData.Get())
470 Вызывает RowStruct->CopyScriptStruct(NewRowData.Get(), RowData)
471 Возвращает NewRowData
```

<a id="sym-1126892"></a>

## UCSVImportFactory::DoImportDataTable

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 474 · function

```
TArray<FString> UCSVImportFactory::DoImportDataTable(const FCSVImportSettings & InImportSettings,UDataTable * TargetDataTable)
```

AST · строки 474–482

```
476 Если (InImportSettings.bDataIsJson)
478   Возвращает TargetDataTable->CreateTableFromJSONString(InImportSettings.DataToImport)
481 Возвращает TargetDataTable->CreateTableFromCSVString(InImportSettings.DataToImport)
```

<a id="sym-1126893"></a>

## UCSVImportFactory::DoImportCurveTable

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 484 · function

```
TArray<FString> UCSVImportFactory::DoImportCurveTable(const FCSVImportSettings & InImportSettings,UCurveTable * TargetCurveTable)
```

AST · строки 484–492

```
486 Если (InImportSettings.bDataIsJson)
488   Возвращает TargetCurveTable->CreateTableFromJSONString(InImportSettings.DataToImport, InImportSettings.ImportCurveInterpMode)
491 Возвращает TargetCurveTable->CreateTableFromCSVString(InImportSettings.DataToImport, InImportSettings.ImportCurveInterpMode)
```

<a id="sym-1126894"></a>

## UCSVImportFactory::DoImportCurve

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 494 · function

```
TArray<FString> UCSVImportFactory::DoImportCurve(const FCSVImportSettings & InImportSettings,UCurveBase * TargetCurve)
```

AST · строки 494–504

```
496 Если (InImportSettings.bDataIsJson)
498   Объявляет — TArray<FString> Result;
499   Вызывает Result.Add(LOCTEXT("Error_CannotImportCurveFromJSON", "Cannot import a curve from JSON. Please use CSV instead.").ToString())
500   Возвращает Result
503 Возвращает TargetCurve->CreateCurveFromCSVString(InImportSettings.DataToImport)
```

<a id="sym-1126895"></a>

## UReimportDataTableFactory::UReimportDataTableFactory

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 508 · function

```
UReimportDataTableFactory::UReimportDataTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 508–512

```
509 Инициализирует — : Super(ObjectInitializer)
511 Вызывает Formats.Add(TEXT("json;JavaScript Object Notation"))
```

<a id="sym-1126896"></a>

## UReimportDataTableFactory::FactoryCanImport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 514 · function

```
bool UReimportDataTableFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 514–517

```
516 Возвращает true
```

<a id="sym-1126897"></a>

## UReimportDataTableFactory::CanReimport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 519 · function

```
bool UReimportDataTableFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 519–530

```
521 Объявляет — UDataTable* DataTable = Cast<UDataTable>(Obj);
522 Если (DataTable)
524   Вызывает DataTable->AssetImportData->ExtractFilenames(OutFilenames)
527   Возвращает true
529 Возвращает false
```

<a id="sym-1126898"></a>

## UReimportDataTableFactory::SetReimportPaths

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 532 · function

```
void UReimportDataTableFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 532–539

```
534 Объявляет — UDataTable* DataTable = Cast<UDataTable>(Obj);
535 Если (DataTable && ensure(NewReimportPaths.Num() == 1))
537   Вызывает DataTable->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-1126899"></a>

## UReimportDataTableFactory::Reimport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 541 · function

```
EReimportResult::Type UReimportDataTableFactory::Reimport(UObject * Obj)
```

AST · строки 541–549

```
543 Объявляет — EReimportResult::Type Result = EReimportResult::Failed;
544 Если (UDataTable* DataTable = Cast<UDataTable>(Obj))
546   Записывает в Result значение UCSVImportFactory::ReimportCSV(DataTable) ? EReimportResult::Succeeded : EReimportResult::Failed
548 Возвращает Result
```

<a id="sym-1126900"></a>

## UReimportDataTableFactory::GetPriority

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 551 · function

```
int32 UReimportDataTableFactory::GetPriority() const
```

AST · строки 551–554

```
553 Возвращает ImportPriority
```

<a id="sym-1126901"></a>

## UReimportCurveTableFactory::UReimportCurveTableFactory

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 558 · function

```
UReimportCurveTableFactory::UReimportCurveTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 558–562

```
559 Инициализирует — : Super(ObjectInitializer)
561 Вызывает Formats.Add(TEXT("json;JavaScript Object Notation"))
```

<a id="sym-1126902"></a>

## UReimportCurveTableFactory::CanReimport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 564 · function

```
bool UReimportCurveTableFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 564–573

```
566 Объявляет — UCurveTable* CurveTable = Cast<UCurveTable>(Obj);
567 Если (CurveTable)
569   Вызывает CurveTable->AssetImportData->ExtractFilenames(OutFilenames)
570   Возвращает true
572 Возвращает false
```

<a id="sym-1126903"></a>

## UReimportCurveTableFactory::SetReimportPaths

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 575 · function

```
void UReimportCurveTableFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 575–582

```
577 Объявляет — UCurveTable* CurveTable = Cast<UCurveTable>(Obj);
578 Если (CurveTable && ensure(NewReimportPaths.Num() == 1))
580   Вызывает CurveTable->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-1126904"></a>

## UReimportCurveTableFactory::Reimport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 584 · function

```
EReimportResult::Type UReimportCurveTableFactory::Reimport(UObject * Obj)
```

AST · строки 584–591

```
586 Если (Cast<UCurveTable>(Obj))
588   Возвращает UCSVImportFactory::ReimportCSV(Obj) ? EReimportResult::Succeeded : EReimportResult::Failed
590 Возвращает EReimportResult::Failed
```

<a id="sym-1126905"></a>

## UReimportCurveTableFactory::GetPriority

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 593 · function

```
int32 UReimportCurveTableFactory::GetPriority() const
```

AST · строки 593–596

```
595 Возвращает ImportPriority
```

<a id="sym-1126906"></a>

## UReimportCurveFactory::UReimportCurveFactory

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 600 · function

```
UReimportCurveFactory::UReimportCurveFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 600–604

```
601 Инициализирует — : Super(ObjectInitializer)
603 Записывает в SupportedClass значение UCurveBase::StaticClass()
```

<a id="sym-1126907"></a>

## UReimportCurveFactory::CanReimport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 606 · function

```
bool UReimportCurveFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 606–615

```
608 Объявляет — UCurveBase* CurveBase = Cast<UCurveBase>(Obj);
609 Если (CurveBase)
611   Вызывает CurveBase->AssetImportData->ExtractFilenames(OutFilenames)
612   Возвращает true
614 Возвращает false
```

<a id="sym-1126908"></a>

## UReimportCurveFactory::SetReimportPaths

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 617 · function

```
void UReimportCurveFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 617–624

```
619 Объявляет — UCurveBase* CurveBase = Cast<UCurveBase>(Obj);
620 Если (CurveBase && ensure(NewReimportPaths.Num() == 1))
622   Вызывает CurveBase->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-1126909"></a>

## UReimportCurveFactory::Reimport

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 626 · function

```
EReimportResult::Type UReimportCurveFactory::Reimport(UObject * Obj)
```

AST · строки 626–633

```
628 Если (Cast<UCurveBase>(Obj))
630   Возвращает UCSVImportFactory::ReimportCSV(Obj) ? EReimportResult::Succeeded : EReimportResult::Failed
632 Возвращает EReimportResult::Failed
```

<a id="sym-1126910"></a>

## UReimportCurveFactory::GetPriority

Source/Editor/UnrealEd/Private/Factories/CSVImportFactory.cpp, строка 635 · function

```
int32 UReimportCurveFactory::GetPriority() const
```

AST · строки 635–638

```
637 Возвращает ImportPriority
```

<a id="sym-1126911"></a>

## UCompositeCurveTableFactory::UCompositeCurveTableFactory

Source/Editor/UnrealEd/Private/Factories/CompositeCurveTableFactory.cpp, строка 16 · function

```
UCompositeCurveTableFactory::UCompositeCurveTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в SupportedClass значение UCompositeCurveTable::StaticClass()
20 Записывает в bCreateNew значение true
21 Записывает в bEditAfterNew значение true
```

<a id="sym-1126912"></a>

## UCompositeCurveTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/CompositeCurveTableFactory.cpp, строка 24 · function

```
UObject * UCompositeCurveTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–33

```
26 Объявляет — UCurveTable* CurveTable = nullptr;
27 Если (ensure(SupportedClass == Class))
29   Вызывает ensure(0 != (RF_Public & Flags))
30   Записывает в CurveTable значение MakeNewCurveTable(InParent, Name, Flags)
32 Возвращает CurveTable
```

<a id="sym-1126913"></a>

## UCompositeCurveTableFactory::MakeNewCurveTable

Source/Editor/UnrealEd/Private/Factories/CompositeCurveTableFactory.cpp, строка 35 · function

```
UCurveTable * UCompositeCurveTableFactory::MakeNewCurveTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

AST · строки 35–38

```
37 Возвращает NewObject<UCompositeCurveTable>(InParent, Name, Flags)
```

<a id="sym-1126914"></a>

## UCompositeDataTableFactory::UCompositeDataTableFactory

Source/Editor/UnrealEd/Private/Factories/CompositeDataTableFactory.cpp, строка 13 · function

```
UCompositeDataTableFactory::UCompositeDataTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UCompositeDataTable::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
```

<a id="sym-1126915"></a>

## UCompositeDataTableFactory::MakeNewDataTable

Source/Editor/UnrealEd/Private/Factories/CompositeDataTableFactory.cpp, строка 21 · function

```
UDataTable * UCompositeDataTableFactory::MakeNewDataTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

AST · строки 21–24

```
23 Возвращает NewObject<UCompositeDataTable>(InParent, Name, Flags)
```

<a id="sym-1126916"></a>

## UCurveTableFactory::UCurveTableFactory

Source/Editor/UnrealEd/Private/Factories/CurveTableFactory.cpp, строка 12 · function

```
UCurveTableFactory::UCurveTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UCurveTable::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
```

<a id="sym-1126917"></a>

## UCurveTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/CurveTableFactory.cpp, строка 20 · function

```
UObject * UCurveTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–29

```
22 Объявляет — UCurveTable* CurveTable = nullptr;
23 Если (ensure(SupportedClass == Class))
25   Вызывает ensure(0 != (RF_Public & Flags))
26   Записывает в CurveTable значение MakeNewCurveTable(InParent, Name, Flags)
28 Возвращает CurveTable
```

<a id="sym-1126918"></a>

## UCurveTableFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/CurveTableFactory.cpp, строка 32 · function

```
bool UCurveTableFactory::ConfigureProperties()
```

AST · строки 32–63

```
35 Объявляет — ERichCurveInterpMode SelectedInterpMode = ERichCurveInterpMode::RCIM_Linear;
36 Объявляет — bool bDoCreation = false;
38 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title( LOCTEXT("NewCurveTableWindowTitle", "Curve Table Options" )) .SizingRule( ESizingRule::Autosized );
42 Вызывает Window->SetContent( SNew(SCurveTableOptions) .OnCancelClicked_Lambda([Window, &bDoCreation]() { bDoCreation = false; Window->RequestDestroyWindow(); }) .OnCreateClicked_Lambda([Window, &bDoCreation, &SelectedInterpMode] (ERichCurveInterpMode InInterpMode) { SelectedInterpMode = InInterpMode; bDoCreation = true; Window->RequestDestroyWindow(); }) )
57 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
60 Записывает в InterpMode значение SelectedInterpMode
62 Возвращает bDoCreation
```

<a id="sym-1126919"></a>

## UCurveTableFactory::ConfigureProperties::__anon3791e2a90102

Source/Editor/UnrealEd/Private/Factories/CurveTableFactory.cpp, строка 45 · function

```
UCurveTableFactory::ConfigureProperties::__anon3791e2a90102()
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [Window, &bDoCreation]
46 Записывает в bDoCreation значение false
47 Вызывает Window->RequestDestroyWindow()
```

<a id="sym-1126920"></a>

## UCurveTableFactory::ConfigureProperties::__anon3791e2a90202

Source/Editor/UnrealEd/Private/Factories/CurveTableFactory.cpp, строка 50 · function

```
UCurveTableFactory::ConfigureProperties::__anon3791e2a90202(ERichCurveInterpMode InInterpMode)
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [Window, &bDoCreation, &SelectedInterpMode]
51 Записывает в SelectedInterpMode значение InInterpMode
52 Записывает в bDoCreation значение true
53 Вызывает Window->RequestDestroyWindow()
```

<a id="sym-1126921"></a>

## UCurveTableFactory::MakeNewCurveTable

Source/Editor/UnrealEd/Private/Factories/CurveTableFactory.cpp, строка 65 · function

```
UCurveTable * UCurveTableFactory::MakeNewCurveTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

AST · строки 65–79

```
67 Объявляет — UCurveTable* NewTable = NewObject<UCurveTable>(InParent, Name, Flags);
68 Если (InterpMode != ERichCurveInterpMode::RCIM_Cubic)
70   Объявляет — FSimpleCurve& NewSimpleCurve = NewTable->AddSimpleCurve(FName("Curve"));
71   Вызывает NewSimpleCurve.SetKeyInterpMode(InterpMode)
73 Иначе
75   Объявляет — FRichCurve& NewRichCurve = NewTable->AddRichCurve(FName("Curve"));
78 Возвращает NewTable
```

<a id="sym-1126922"></a>

## UDataTableFactory::UDataTableFactory

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 24 · function

```
UDataTableFactory::UDataTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–30

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в SupportedClass значение UDataTable::StaticClass()
28 Записывает в bCreateNew значение true
29 Записывает в bEditAfterNew значение true
```

<a id="sym-1126923"></a>

## UDataTableFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 32 · function

```
bool UDataTableFactory::ConfigureProperties()
```

AST · строки 32–194

```
34 Операция — class FDataTableStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { return FDataTableEditorUtils::IsValidTableStruct(InStruct); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { // Unloaded structs are always User Defined Structs, and User Defined Structs are always allowed // They will be re-validated by IsStructAllowed once loaded during the pick return true; } }
50 Операция — class FDataTableFactoryUI : public TSharedFromThis<FDataTableFactoryUI> { public: FReply OnCreate() { check(ResultStruct); if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } return FReply::Handled(); } FReply OnCancel() { ResultStruct = nullptr; if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } return FReply::Handled(); } bool IsStructSelected() const { return ResultStruct != nullptr; } void OnPickedStruct(const UScriptStruct* ChosenStruct) { ResultStruct = ChosenStruct; StructPickerAnchor->SetIsOpen(false); } FText OnGetComboTextValue() const { return ResultStruct ? FText::AsCultureInvariant(ResultStruct->GetName()) : LOCTEXT("None", "None"); } TSharedRef<SWidget> GenerateStructPicker() { FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); // Fill in options FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.StructFilter = MakeShared<FDataTableStructFilter>(); return SNew(SBox) .WidthOverride(330.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateSP(this, &FDataTableFactoryUI::OnPickedStruct)) ] ] ]; } const UScriptStruct* OpenStructSelector() { FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); ResultStruct = nullptr; // Fill in options FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.StructFilter = MakeShared<FDataTableStructFilter>(); PickerWindow = SNew(SWindow) .Title(LOCTEXT("DataTableFactoryOptions", "Pick Row Structure")) .ClientSize(FVector2D(350, 100)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StructPickerAnchor, SComboButton) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .Text(this, &FDataTableFactoryUI::OnGetComboTextValue) ] .OnGetMenuContent(this, &FDataTableFactoryUI::GenerateStructPicker) ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .IsEnabled(this, &FDataTableFactoryUI::IsStructSelected) .OnClicked(this, &FDataTableFactoryUI::OnCreate) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &FDataTableFactoryUI::OnCancel) ] ] ] ]; GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef()); PickerWindow.Reset(); return ResultStruct; } private: TSharedPtr<SWindow> PickerWindow; TSharedPtr<SComboButton> StructPickerAnchor; const UScriptStruct* ResultStruct = nullptr; }
190 Объявляет — TSharedRef<FDataTableFactoryUI> StructSelector = MakeShareable(new FDataTableFactoryUI());
191 Записывает в Struct значение StructSelector->OpenStructSelector()
193 Возвращает Struct != nullptr
```

<a id="sym-1126924"></a>

## UDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsStructAllowed

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 37 · function

```
bool UDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат FDataTableEditorUtils::IsValidTableStruct с аргументами InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FDataTableEditorUtils::IsValidTableStruct(InStruct)
```

<a id="sym-1126925"></a>

## UDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsUnloadedStructAllowed

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 42 · function

```
bool UDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–47

```
46 Возвращает true
```

<a id="sym-1126926"></a>

## UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCreate

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 53 · function

```
FReply UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCreate()
```

AST · строки 53–61

```
55 Вызывает check(ResultStruct)
56 Если (PickerWindow.IsValid())
58   Вызывает PickerWindow->RequestDestroyWindow()
60 Возвращает FReply::Handled()
```

<a id="sym-1126927"></a>

## UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCancel

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 63 · function

```
FReply UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCancel()
```

AST · строки 63–71

```
65 Записывает в ResultStruct значение nullptr
66 Если (PickerWindow.IsValid())
68   Вызывает PickerWindow->RequestDestroyWindow()
70 Возвращает FReply::Handled()
```

<a id="sym-1126928"></a>

## UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::IsStructSelected

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 73 · function

```
bool UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::IsStructSelected() const
```

Результат определяет оператор != для левого операнда ResultStruct и правого операнда nullptr.

AST · строки 73–76

```
75 Возвращает ResultStruct != nullptr
```

<a id="sym-1126929"></a>

## UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnPickedStruct

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 78 · function

```
void UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnPickedStruct(const UScriptStruct * ChosenStruct)
```

AST · строки 78–82

```
80 Записывает в ResultStruct значение ChosenStruct
81 Вызывает StructPickerAnchor->SetIsOpen(false)
```

<a id="sym-1126930"></a>

## UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnGetComboTextValue

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 84 · function

```
FText UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnGetComboTextValue() const
```

AST · строки 84–89

```
86 Возвращает ResultStruct ? FText::AsCultureInvariant(ResultStruct->GetName()) : LOCTEXT("None", "None")
```

<a id="sym-1126931"></a>

## UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::GenerateStructPicker

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 91 · function

```
TSharedRef<SWidget> UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::GenerateStructPicker()
```

AST · строки 91–118

```
93 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
96 Объявляет — FStructViewerInitializationOptions Options;
97 Записывает в Options.Mode значение EStructViewerMode::StructPicker
98 Записывает в Options.StructFilter значение MakeShared<FDataTableStructFilter>()
100 Возвращает SNew(SBox) .WidthOverride(330.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateSP(this, &FDataTableFactoryUI::OnPickedStruct)) ] ] ]
```

<a id="sym-1126932"></a>

## UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OpenStructSelector

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 120 · function

```
const UScriptStruct * UDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OpenStructSelector()
```

AST · строки 120–182

```
122 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
123 Записывает в ResultStruct значение nullptr
126 Объявляет — FStructViewerInitializationOptions Options;
127 Записывает в Options.Mode значение EStructViewerMode::StructPicker
128 Записывает в Options.StructFilter значение MakeShared<FDataTableStructFilter>()
130 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("DataTableFactoryOptions", "Pick Row Structure")) .ClientSize(FVector2D(350, 100)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StructPickerAnchor, SComboButton) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .Text(this, &FDataTableFactoryUI::OnGetComboTextValue) ] .OnGetMenuContent(this, &FDataTableFactoryUI::GenerateStructPicker) ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .IsEnabled(this, &FDataTableFactoryUI::IsStructSelected) .OnClicked(this, &FDataTableFactoryUI::OnCreate) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &FDataTableFactoryUI::OnCancel) ] ] ] ]
178 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
179 Вызывает PickerWindow.Reset()
181 Возвращает ResultStruct
```

<a id="sym-1126933"></a>

## UDataTableFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 196 · function

```
UObject * UDataTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 196–209

```
198 Объявляет — UDataTable* DataTable = nullptr;
199 Если (Struct && ensure(SupportedClass == Class))
201   Вызывает ensure(0 != (RF_Public & Flags))
202   Записывает в DataTable значение MakeNewDataTable(InParent, Name, Flags)
203   Если (DataTable)
205     Записывает в DataTable->RowStruct значение const_cast<UScriptStruct*>(ToRawPtr(Struct))
208 Возвращает DataTable
```

<a id="sym-1126934"></a>

## UDataTableFactory::MakeNewDataTable

Source/Editor/UnrealEd/Private/Factories/DataTableFactory.cpp, строка 211 · function

```
UDataTable * UDataTableFactory::MakeNewDataTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

AST · строки 211–214

```
213 Возвращает NewObject<UDataTable>(InParent, Name, Flags)
```

<a id="sym-1126935"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 294 · prototype

```
DEFINE_LOG_CATEGORY(LogEditorFactories)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1126936"></a>

## GetReimportPathFromUser

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 308 · function

```
void GetReimportPathFromUser(const FText & TitleLabel,TArray<FString> & InOutFilenames)
```

AST · строки 308–355

```
310 Объявляет — FString FileTypes;
311 Объявляет — FString AllExtensions;
313 Объявляет — bool bAllowMultiSelect = false;
314 Вызывает InOutFilenames.Empty()
316 Записывает в FileTypes значение TEXT("FBX Files (*.fbx)|*.fbx")
318 Объявляет — FString DefaultFolder;
319 Объявляет — FString DefaultFile;
322 Объявляет — TArray<FString> OpenFilenames;
323 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
324 Объявляет — bool bOpened = false;
325 Если (DesktopPlatform)
327   Объявляет — void* ParentWindowWindowHandle = NULL;
329   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
330   Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
331   Если (MainFrameParentWindow.IsValid() && MainFrameParentWindow->GetNativeWindow().IsValid())
333     Записывает в ParentWindowWindowHandle значение MainFrameParentWindow->GetNativeWindow()->GetOSWindowHandle()
336   Объявляет — const FString Title = FString::Printf(TEXT("%s %s"), *NSLOCTEXT("FBXReimport", "ImportContentTypeDialogTitle", "Add import source file for").ToString(), *TitleLabel.ToString());
337   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, Title, *DefaultFolder, *DefaultFile, FileTypes, bAllowMultiSelect ? EFileDialogFlags::Multiple : EFileDialogFlags::None, OpenFilenames )
348 Если (bOpened)
350   Цикл — for (int32 FileIndex = 0; FileIndex < OpenFilenames.Num(); ++FileIndex)
352     Вызывает InOutFilenames.Add(OpenFilenames[FileIndex])
```

<a id="sym-1126937"></a>

## FAssetClassParentFilter::FAssetClassParentFilter

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 361 · function

```
FAssetClassParentFilter::FAssetClassParentFilter()
```

AST · строки 361–363

```
362 Инициализирует — : DisallowedClassFlags(CLASS_None), bDisallowBlueprintBase(false)
363 Пустое тело функции.
```

<a id="sym-1126938"></a>

## FAssetClassParentFilter::IsClassAllowed

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 374 · function

```
bool FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 374–389

```
376 Объявляет — bool bAllowed= !InClass->HasAnyClassFlags(DisallowedClassFlags) && InClass->CanCreateAssetOfClass() && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed;
380 Если (bAllowed && bDisallowBlueprintBase)
382   Если (FKismetEditorUtilities::CanCreateBlueprintOfClass(InClass))
384     Возвращает false
388 Возвращает bAllowed
```

<a id="sym-1126939"></a>

## FAssetClassParentFilter::IsUnloadedClassAllowed

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 391 · function

```
bool FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 391–400

```
393 Если (bDisallowBlueprintBase)
395   Возвращает false
398 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-1126940"></a>

## UE::EditorFactories::Private::CanImportClass

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 405 · function

```
bool UE::EditorFactories::Private::CanImportClass(UClass * Class)
```

AST · строки 405–414

```
407 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
408 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset);
409 Если (Class && AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
411   Возвращает AssetClassPermissionList->PassesFilter(Class->GetPathName())
413 Возвращает true
```

<a id="sym-1126941"></a>

## UTexture2DFactoryNew::UTexture2DFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 420 · function

```
UTexture2DFactoryNew::UTexture2DFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 420–429

```
421 Инициализирует — : Super(ObjectInitializer)
423 Записывает в SupportedClass значение UTexture2D::StaticClass()
424 Записывает в bCreateNew значение true
425 Записывает в bEditAfterNew значение true
427 Записывает в Width значение 256
428 Записывает в Height значение 256
```

<a id="sym-1126942"></a>

## UTexture2DFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 431 · function

```
bool UTexture2DFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 431–435

```
434 Возвращает false
```

<a id="sym-1126943"></a>

## UTexture2DFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 437 · function

```
UObject * UTexture2DFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 437–465

```
440 Если ((Width & (Width - 1)) || (Height & (Height - 1)))
442   Возвращает nullptr
445 Объявляет — UTexture2D* Object = NewObject<UTexture2D>(InParent, InClass, InName, Flags);
447 Вызывает Object->Source.Init2DWithMipChain(Width, Height, TSF_BGRA8)
450 Если ( Object->Source.IsValid() )
454   Объявляет — FTextureSource::FMipLock MipLock(FTextureSource::ELockState::ReadWrite,&Object->Source,0);
456   Если ( MipLock.IsValid() )
458     Вызывает FMemory::Memset(MipLock.Image.RawData, 255, MipLock.Image.GetImageSizeBytes())
462   Вызывает Object->PostEditChange()
464 Возвращает Object
```

<a id="sym-1126944"></a>

## UMaterialInstanceConstantFactoryNew::UMaterialInstanceConstantFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 470 · function

```
UMaterialInstanceConstantFactoryNew::UMaterialInstanceConstantFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 470–477

```
471 Инициализирует — : Super(ObjectInitializer)
474 Записывает в SupportedClass значение UMaterialInstanceConstant::StaticClass()
475 Записывает в bCreateNew значение true
476 Записывает в bEditAfterNew значение true
```

<a id="sym-1126945"></a>

## UMaterialInstanceConstantFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 479 · function

```
UObject * UMaterialInstanceConstantFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 479–494

```
481 Объявляет — auto MIC = NewObject<UMaterialInstanceConstant>(InParent, Class, Name, Flags);
483 Если ( MIC )
485   Вызывает MIC->InitResources()
487   Если ( InitialParent )
489     Вызывает MIC->SetParentEditorOnly(InitialParent)
493 Возвращает MIC
```

<a id="sym-1126946"></a>

## UMaterialInstanceConstantFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 496 · function

```
bool UMaterialInstanceConstantFactoryNew::ShouldShowInNewMenu() const
```

AST · строки 496–499

```
498 Возвращает Super::ShouldShowInNewMenu() && GetDefault<UMaterialEditorSettings>()->MaterialInstanceWizardConfiguration == nullptr
```

<a id="sym-1126947"></a>

## UMaterialFactoryNew::UMaterialFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 504 · function

```
UMaterialFactoryNew::UMaterialFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 504–511

```
505 Инициализирует — : Super(ObjectInitializer)
508 Записывает в SupportedClass значение UMaterial::StaticClass()
509 Записывает в bCreateNew значение true
510 Записывает в bEditAfterNew значение true
```

<a id="sym-1126948"></a>

## UMaterialFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 514 · function

```
UObject * UMaterialFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 514–550

```
516 Объявляет — UMaterial* NewMaterial = NewObject<UMaterial>(InParent, Class, Name, Flags);
518 Записывает в NewMaterial->bAutomaticallySetUsageInEditor значение CVarAutomaticallySetMaterialUsageInEditorDefault.GetValueOnAnyThread() != 0
520 Если ( InitialTexture != nullptr )
523   Объявляет — UMaterialExpressionTextureSample* TextureSampler = NewObject<UMaterialExpressionTextureSample>(NewMaterial);
525   Записывает в TextureSampler->MaterialExpressionEditorX значение -250
526   Записывает в TextureSampler->Texture значение InitialTexture
527   Вызывает TextureSampler->AutoSetSampleType()
530   Вызывает NewMaterial->GetExpressionCollection().AddExpression(TextureSampler)
532   Объявляет — UMaterialEditorOnlyData* NewMaterialEditorOnly = NewMaterial->GetEditorOnlyData();
534   Объявляет — FExpressionOutput& Output = TextureSampler->GetOutputs()[0];
535   Объявляет — FExpressionInput& Input = (TextureSampler->SamplerType == SAMPLERTYPE_Normal) ? (FExpressionInput&)NewMaterialEditorOnly->Normal : (FExpressionInput&)NewMaterialEditorOnly->BaseColor;
539   Записывает в Input.Expression значение TextureSampler
540   Записывает в Input.Mask значение Output.Mask
541   Записывает в Input.MaskR значение Output.MaskR
542   Записывает в Input.MaskG значение Output.MaskG
543   Записывает в Input.MaskB значение Output.MaskB
544   Записывает в Input.MaskA значение Output.MaskA
546   Вызывает NewMaterial->PostEditChange()
549 Возвращает NewMaterial
```

<a id="sym-1126949"></a>

## UMaterialFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 552 · function

```
bool UMaterialFactoryNew::ShouldShowInNewMenu() const
```

AST · строки 552–555

```
554 Возвращает Super::ShouldShowInNewMenu() && GetDefault<UMaterialEditorSettings>()->MaterialWizardConfiguration == nullptr
```

<a id="sym-1126950"></a>

## UUIMaterialFactoryNew::UUIMaterialFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 560 · function

```
UUIMaterialFactoryNew::UUIMaterialFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 560–566

```
561 Инициализирует — : Super(ObjectInitializer)
563 Записывает в SupportedClass значение UMaterial::StaticClass()
564 Записывает в bCreateNew значение true
565 Записывает в bEditAfterNew значение true
```

<a id="sym-1126951"></a>

## UUIMaterialFactoryNew::GetDisplayName

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 568 · function

```
FText UUIMaterialFactoryNew::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UIMaterialFactoryDescription", "UI Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает LOCTEXT("UIMaterialFactoryDescription", "UI Material")
```

<a id="sym-1126952"></a>

## UUIMaterialFactoryNew::GetMenuCategories

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 573 · function

```
uint32 UUIMaterialFactoryNew::GetMenuCategories() const
```

AST · строки 573–576

```
575 Возвращает EAssetTypeCategories::Type::Materials
```

<a id="sym-1126953"></a>

## UUIMaterialFactoryNew::GetToolTip

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 578 · function

```
FText UUIMaterialFactoryNew::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "UIMaterialFactoryTooltip", "Creates a new Material with the UI Material Domain and turns off Used With Static Mesh usage flag.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает LOCTEXT("UIMaterialFactoryTooltip", "Creates a new Material with the UI Material Domain and turns off Used With Static Mesh usage flag.")
```

<a id="sym-1126954"></a>

## UUIMaterialFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 583 · function

```
UObject * UUIMaterialFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 583–592

```
585 Объявляет — UMaterial* NewMaterial = NewObject<UMaterial>(InParent, Class, Name, Flags);
586 Записывает в NewMaterial->bAutomaticallySetUsageInEditor значение false
587 Записывает в NewMaterial->MaterialDomain значение EMaterialDomain::MD_UI
588 Вызывает NewMaterial->SetUsageByFlag(MATUSAGE_StaticMesh, false)
589 Вызывает NewMaterial->CacheShaders(EMaterialShaderPrecompileMode::Background)
591 Возвращает NewMaterial
```

<a id="sym-1126955"></a>

## UUIMaterialFactoryNew::ShouldShowInNewMenu

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 594 · function

```
bool UUIMaterialFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 594–597

```
596 Возвращает true
```

<a id="sym-1126956"></a>

## UUIMaterialFactoryNew::GetDefaultNewAssetName

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 599 · function

```
FString UUIMaterialFactoryNew::GetDefaultNewAssetName() const
```

AST · строки 599–602

```
601 Возвращает FString(TEXT("M_UI_Material"))
```

<a id="sym-1126957"></a>

## UMaterialFunctionFactoryNew::UMaterialFunctionFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 607 · function

```
UMaterialFunctionFactoryNew::UMaterialFunctionFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 607–613

```
608 Инициализирует — : Super(ObjectInitializer)
610 Записывает в SupportedClass значение UMaterialFunction::StaticClass()
611 Записывает в bCreateNew значение true
612 Записывает в bEditAfterNew значение true
```

<a id="sym-1126958"></a>

## UMaterialFunctionFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 615 · function

```
UObject * UMaterialFunctionFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 615–618

```
617 Возвращает NewObject<UObject>(InParent, Class, Name, Flags)
```

<a id="sym-1126959"></a>

## UMaterialFunctionMaterialLayerFactory::UMaterialFunctionMaterialLayerFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 623 · function

```
UMaterialFunctionMaterialLayerFactory::UMaterialFunctionMaterialLayerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 623–629

```
624 Инициализирует — : Super(ObjectInitializer)
626 Записывает в SupportedClass значение UMaterialFunctionMaterialLayer::StaticClass()
627 Записывает в bCreateNew значение true
628 Записывает в bEditAfterNew значение true
```

<a id="sym-1126960"></a>

## UMaterialFunctionMaterialLayerFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 631 · function

```
UObject * UMaterialFunctionMaterialLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 631–639

```
633 Объявляет — UMaterialFunctionMaterialLayer* Function = NewObject<UMaterialFunctionMaterialLayer>(InParent, UMaterialFunctionMaterialLayer::StaticClass(), Name, Flags);
634 Если (Function)
636   Вызывает Function->SetMaterialFunctionUsage(EMaterialFunctionUsage::MaterialLayer)
638 Возвращает Function
```

<a id="sym-1126961"></a>

## UMaterialFunctionMaterialLayerBlendFactory::UMaterialFunctionMaterialLayerBlendFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 644 · function

```
UMaterialFunctionMaterialLayerBlendFactory::UMaterialFunctionMaterialLayerBlendFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 644–650

```
645 Инициализирует — : Super(ObjectInitializer)
647 Записывает в SupportedClass значение UMaterialFunctionMaterialLayerBlend::StaticClass()
648 Записывает в bCreateNew значение true
649 Записывает в bEditAfterNew значение true
```

<a id="sym-1126962"></a>

## UMaterialFunctionMaterialLayerBlendFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 652 · function

```
UObject * UMaterialFunctionMaterialLayerBlendFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 652–660

```
654 Объявляет — UMaterialFunctionMaterialLayerBlend* Function = NewObject<UMaterialFunctionMaterialLayerBlend>(InParent, UMaterialFunctionMaterialLayerBlend::StaticClass(), Name, Flags);
655 Если (Function)
657   Вызывает Function->SetMaterialFunctionUsage(EMaterialFunctionUsage::MaterialLayerBlend)
659 Возвращает Function
```

<a id="sym-1126963"></a>

## UMaterialFunctionInstanceFactory::UMaterialFunctionInstanceFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 666 · function

```
UMaterialFunctionInstanceFactory::UMaterialFunctionInstanceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 666–672

```
667 Инициализирует — : Super(ObjectInitializer)
669 Записывает в SupportedClass значение UMaterialFunctionInstance::StaticClass()
670 Записывает в bCreateNew значение true
671 Записывает в bEditAfterNew значение true
```

<a id="sym-1126964"></a>

## UMaterialFunctionInstanceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 674 · function

```
UObject * UMaterialFunctionInstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 674–684

```
676 Объявляет — auto MFI = NewObject<UMaterialFunctionInstance>(InParent, Class, Name, Flags);
678 Если (MFI && InitialParent)
680   Вызывает MFI->SetParent(InitialParent)
683 Возвращает MFI
```

<a id="sym-1126965"></a>

## UMaterialFunctionMaterialLayerInstanceFactory::UMaterialFunctionMaterialLayerInstanceFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 689 · function

```
UMaterialFunctionMaterialLayerInstanceFactory::UMaterialFunctionMaterialLayerInstanceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 689–695

```
690 Инициализирует — : Super(ObjectInitializer)
692 Записывает в SupportedClass значение UMaterialFunctionMaterialLayerInstance::StaticClass()
693 Записывает в bCreateNew значение true
694 Записывает в bEditAfterNew значение true
```

<a id="sym-1126966"></a>

## UMaterialFunctionMaterialLayerInstanceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 697 · function

```
UObject * UMaterialFunctionMaterialLayerInstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 697–707

```
699 Объявляет — auto MFI = NewObject<UMaterialFunctionMaterialLayerInstance>(InParent, Class, Name, Flags);
701 Если (MFI && InitialParent)
703   Вызывает MFI->SetParent(InitialParent)
706 Возвращает MFI
```

<a id="sym-1126967"></a>

## UMaterialFunctionMaterialLayerBlendInstanceFactory::UMaterialFunctionMaterialLayerBlendInstanceFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 712 · function

```
UMaterialFunctionMaterialLayerBlendInstanceFactory::UMaterialFunctionMaterialLayerBlendInstanceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 712–718

```
713 Инициализирует — : Super(ObjectInitializer)
715 Записывает в SupportedClass значение UMaterialFunctionMaterialLayerBlendInstance::StaticClass()
716 Записывает в bCreateNew значение true
717 Записывает в bEditAfterNew значение true
```

<a id="sym-1126968"></a>

## UMaterialFunctionMaterialLayerBlendInstanceFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 720 · function

```
UObject * UMaterialFunctionMaterialLayerBlendInstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 720–730

```
722 Объявляет — auto MFI = NewObject<UMaterialFunctionMaterialLayerBlendInstance>(InParent, Class, Name, Flags);
724 Если (MFI && InitialParent)
726   Вызывает MFI->SetParent(InitialParent)
729 Возвращает MFI
```

<a id="sym-1126969"></a>

## UMaterialParameterCollectionFactoryNew::UMaterialParameterCollectionFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 735 · function

```
UMaterialParameterCollectionFactoryNew::UMaterialParameterCollectionFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 735–742

```
736 Инициализирует — : Super(ObjectInitializer)
739 Записывает в SupportedClass значение UMaterialParameterCollection::StaticClass()
740 Записывает в bCreateNew значение true
741 Записывает в bEditAfterNew значение true
```

<a id="sym-1126970"></a>

## UMaterialParameterCollectionFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 744 · function

```
UObject * UMaterialParameterCollectionFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 744–754

```
746 Объявляет — UMaterialParameterCollection* MaterialParameterCollection = NewObject<UMaterialParameterCollection>(InParent, Class, Name, Flags);
748 Если (MaterialParameterCollection)
750   Вызывает MaterialParameterCollection->SetupWorldParameterCollectionInstances()
753 Возвращает MaterialParameterCollection
```

<a id="sym-1126971"></a>

## ULevelFactory::ULevelFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 760 · function

```
ULevelFactory::ULevelFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 760–769

```
761 Инициализирует — : Super(ObjectInitializer)
763 Записывает в SupportedClass значение UWorld::StaticClass()
764 Вызывает Formats.Add(TEXT("t3d;Unreal World"))
766 Записывает в bCreateNew значение false
767 Записывает в bText значение true
768 Записывает в bEditorImport значение false
```

<a id="sym-1126972"></a>

## ULevelFactory::FactoryCreateText

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 771 · function

```
UObject * ULevelFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

Возвращает результат LevelFactoryCreateText с аргументами Class, InParent, Name, Flags, Context, Type, Buffer, BufferEnd, Warn, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–775

```
774 Возвращает LevelFactoryCreateText(Class, InParent, Name, Flags, Context, Type, Buffer, BufferEnd, Warn, nullptr)
```

<a id="sym-1126973"></a>

## ULevelFactory::LevelFactoryCreateText

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 777 · function

```
UObject * ULevelFactory::LevelFactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn,TArray<AActor * > * OutActors)
```

AST · строки 777–1526

```
791 Если (OutActors)
793   Вызывает OutActors->Reset()
795 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, Type)
797 Объявляет — UWorld* World = GWorld;
799 Ветка препроцессора — #ifdef MULTI_LEVEL_IMPORT
801   Объявляет — ULevel* OldCurrentLevel = World->GetCurrentLevel();
802   Вызывает check(OldCurrentLevel)
805 Объявляет — UPackage* RootMapPackage = Cast<UPackage>(InParent);
806 Объявляет — TMap<FString, UPackage*> MapPackages;
808 Вызывает FParse::Next( &Buffer )
809 Если (GetBEGIN(&Buffer, TEXT("MAP")))
811   Если (ULevel* Level = Cast<ULevel>(InParent))
813     Записывает в World значение Level->GetWorld()
816   Если (RootMapPackage)
818     Объявляет — FString MapName;
819     Если (FParse::Value(Buffer, TEXT("Name="), MapName))
822       Обновляет Buffer операцией += с FCString::Strlen(TEXT("Name="))
823       Обновляет Buffer операцией += с MapName.Len()
825       Если ( RootMapPackage->Rename(*MapName, nullptr, REN_Test | REN_AllowPackageLinkerMismatch) )
828         Вызывает RootMapPackage->Rename(*MapName, nullptr, REN_AllowPackageLinkerMismatch)
830       Иначе
832         Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("The Root map package name : '%s', conflicts with the existing object : '%s'"), *RootMapPackage->GetFullName(), *MapName)
833         Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr )
834         Возвращает nullptr
838       Вызывает MapPackages.Add(MapName, RootMapPackage)
842 Иначе
844   Возвращает World
847 Объявляет — bool bIsExpectingNewMapTag = false;
850 Если (GWorld == World)
852   Вызывает GEditor->SelectNone( false, false )
855   Записывает в GEditor->IsImportingT3D значение (FCString::Stricmp(Type,TEXT("paste")) != 0) && (FCString::Stricmp(Type,TEXT("move")) != 0)
856   Записывает в GIsImportingT3D значение GEditor->IsImportingT3D
866 Объявляет — bool bShouldSkipImportSpecialActors = false;
867 Объявляет — bool bHitLevelToken = false;
869 Объявляет — FString MapPackageText;
871 Объявляет — int32 ActorIndex = 0;
877 Объявляет — TMap<AActor*,FString> NewActorMap;
878 Объявляет — TMap< FString, AGroupActor* > NewGroups;
881 Объявляет — TMap<FName, AActor*> NewActorsFNames;
884 Объявляет — TMap<FSoftObjectPath, UObject*> ExistingToNewMap;
887 Операция — struct FAttachmentDetail { const FName ParentName; const FName SocketName; FAttachmentDetail(const FName InParentName, const FName InSocketName) : ParentName(InParentName), SocketName(InSocketName) {} }
893 Объявляет — TMap<AActor*,FAttachmentDetail> NewActorsAttachmentMap;
895 Объявляет — FString StrLine;
896 Цикл с условием — while( FParse::Line(&Buffer,StrLine) )
898   Объявляет — const TCHAR* Str = *StrLine;
901   Если ( bIsExpectingNewMapTag )
903     Если ( GetBEGIN( &Str, TEXT("MAP")) )
905       Записывает в bIsExpectingNewMapTag значение false
907     Иначе
912   Иначе
912     Если ( GetEND(&Str,TEXT("MAP")) )
915       Записывает в bIsExpectingNewMapTag значение true
917     Иначе
917       Если ( GetBEGIN(&Str,TEXT("LEVEL")) )
919         Записывает в bHitLevelToken значение true
920         Ветка препроцессора — #ifdef MULTI_LEVEL_IMPORT
922           Если (ParseObject<ULevel>(Str, TEXT("NAME="), World->GetCurrentLevel(), World->GetOuter()) == false)
925             Объявляет — FString LevelName;
927             Если (FParse::Value(Str, TEXT("NAME="), LevelName))
930               Вызывает World->SetCurrentLevel( new(World->GetOuter(), *LevelName)ULevel(FObjectInitializer(),FURL(nullptr)) )
935       Иначе
935         Если ( GetEND(&Str,TEXT("LEVEL")) )
937           Ветка препроцессора — #ifdef MULTI_LEVEL_IMPORT
939             Вызывает World->SetCurrentLevel( OldCurrentLevel )
942         Иначе
942           Если ( GetBEGIN(&Str,TEXT("ACTOR")) )
944             Объявляет — UClass* TempClass;
945             Если ( ParseObject<UClass>( Str, TEXT("CLASS="), TempClass, nullptr, EParseObjectLoadingPolicy::FindOrLoad ) )
948               Объявляет — FName ActorUniqueName(NAME_None);
949               Объявляет — FName ActorSourceName(NAME_None);
950               Вызывает FParse::Value( Str, TEXT("NAME="), ActorSourceName )
951               Записывает в ActorUniqueName значение ActorSourceName
952               Объявляет — AActor* Found = nullptr;
955               Объявляет — bool bNeedGloballyUniqueName = World->GetCurrentLevel()->IsUsingExternalActors() && CastChecked<AActor>(TempClass->GetDefaultObject())->SupportsExternalPackaging();
956               Записывает в ActorUniqueName значение FActorSpawnUtils::MakeUniqueActorName(World->GetCurrentLevel(), TempClass, FActorSpawnUtils::GetBaseName(ActorUniqueName), bNeedGloballyUniqueName)
959               Объявляет — FString ExportedActorFullName;
960               Вызывает FParse::Value(Str, TEXT("ExportPath="), ExportedActorFullName)
963               Объявляет — FName ActorParentName(NAME_None);
964               Вызывает FParse::Value( Str, TEXT("ParentActor="), ActorParentName )
967               Объявляет — FName ActorParentSocket(NAME_None);
968               Вызывает FParse::Value( Str, TEXT("SocketName="), ActorParentSocket )
971               Объявляет — FString ArchetypeName;
972               Объявляет — AActor* Archetype = nullptr;
973               Если (FParse::Value(Str, TEXT("Archetype="), ArchetypeName))
976                 Объявляет — FString ObjectClass;
977                 Объявляет — FString ObjectPath;
978                 Если ( FPackageName::ParseExportTextPath(ArchetypeName, &ObjectClass, &ObjectPath) )
981                   Объявляет — UClass* ArchetypeClass = UClass::TryFindTypeSlow<UClass>(ObjectClass, EFindFirstObjectOptions::EnsureIfAmbiguous);
982                   Если ( ArchetypeClass )
984                     Если ( ArchetypeClass->IsChildOf(AActor::StaticClass()) )
987                       Записывает в Archetype значение Cast<AActor>(StaticFindObject(ArchetypeClass, nullptr, *ObjectPath))
989                     Иначе
991                       Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid archetype specified in subobject definition '%s': %s is not a child of Actor"), Str, *ObjectClass)
999               Объявляет — FGuid ActorContentBundleGuid;
1000               Вызывает FParse::Value(Str, TEXT("ActorContentBundleGuid="), ActorContentBundleGuid)
1001               Объявляет — FContentBundleActivationScope Scope(ActorContentBundleGuid);
1003               Объявляет — FString ExternalDataLayerAssetPathStr;
1004               Вызывает FParse::Value(Str, TEXT("ExternalDataLayerAsset="), ExternalDataLayerAssetPathStr)
1005               Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(FSoftObjectPath(ExternalDataLayerAssetPathStr).TryLoad());
1006               Объявляет — FScopedOverrideSpawningLevelMountPointObject ScopeOverrideLevelMountPoint(ExternalDataLayerAsset);
1009               Если (FBlueprintEditorUtils::IsAnonymousBlueprintClass(TempClass))
1011                 Объявляет — UBlueprint* NewBP = DuplicateObject(CastChecked<UBlueprint>(TempClass->ClassGeneratedBy), World->GetCurrentLevel(), *FString::Printf(TEXT("%s_BPClass"), *ActorUniqueName.ToString()));
1012                 Если (NewBP)
1014                   Вызывает NewBP->ClearFlags(RF_Standalone)
1016                   Вызывает FKismetEditorUtilities::CompileBlueprint(NewBP, EBlueprintCompileOptions::SkipGarbageCollection)
1018                   Записывает в TempClass значение NewBP->GeneratedClass
1022                   Записывает в Archetype значение nullptr
1026               Если (TempClass->IsChildOf(AWorldSettings::StaticClass()))
1031                 Вызывает check(ActorIndex == 0)
1034                 Если (World->GetCurrentLevel()->Actors.Num())
1036                   Вызывает check(World->GetCurrentLevel()->Actors[0]->IsA(AWorldSettings::StaticClass()))
1039                   Записывает в bShouldSkipImportSpecialActors значение true
1044               Объявляет — FString PropText, PropertyLine;
1045               Цикл с условием — while ( GetEND( &Buffer, TEXT("ACTOR") )==0 && FParse::Line( &Buffer, PropertyLine ) )
1049                 Обновляет PropText операцией += с *PropertyLine
1050                 Обновляет PropText операцией += с TEXT("\r\n")
1055               Если ( FLevelUtils::IsLevelLocked(World->GetCurrentLevel()) )
1057                 Вызывает UE_LOGF(LogEditorFactories, Warning, "Import actor: The requested operation could not be completed because the level is locked.")
1058                 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr )
1059                 Возвращает nullptr
1061               Иначе
1061                 Если ( !(bShouldSkipImportSpecialActors && ActorIndex < 2) )
1065                   Если ( !TempClass->IsChildOf(ADefaultPhysicsVolume::StaticClass()) )
1068                     Объявляет — FActorSpawnParameters SpawnInfo;
1069                     Записывает в SpawnInfo.Name значение ActorUniqueName
1070                     Записывает в SpawnInfo.Template значение Archetype
1071                     Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1072                     Объявляет — AActor* NewActor = World->SpawnActor( TempClass, nullptr, nullptr, SpawnInfo );
1074                     Если ( NewActor )
1076                       Если ( UActorGroupingUtils::IsGroupingActive() && !Cast<AGroupActor>(NewActor) )
1078                         Объявляет — bool bGrouped = false;
1080                         Объявляет — AGroupActor** tmpNewGroup = nullptr;
1082                         Объявляет — FString GroupName;
1083                         Объявляет — FString GroupFolder;
1084                         Если (FParse::Value(Str, TEXT("GroupActor="), GroupName))
1086                           Записывает в tmpNewGroup значение NewGroups.Find(GroupName)
1087                           Записывает в bGrouped значение true
1088                           Вызывает FParse::Value(Str, TEXT("GroupFolder="), GroupFolder)
1094                         Если (NewActor->GetFolder().IsNone())
1096                           Объявляет — FString ActorFolderPath;
1097                           Если (FParse::Value(Str, TEXT("ActorFolderPath="), ActorFolderPath))
1099                             Вызывает NewActor->SetFolderPath(*ActorFolderPath)
1103                         Объявляет — uint32 CopyPasteId;
1104                         Если (FParse::Value(Str, TEXT("CopyPasteId="), CopyPasteId))
1106                           Вызывает check(CopyPasteId != INDEX_NONE)
1107                           Записывает в NewActor->CopyPasteId значение CopyPasteId
1110                           Если (ActorSourceName != NAME_None)
1112                             Перебор — for (ULevel* Level : World->GetLevels())
1114                               Если (Level && IsValid(Level))
1116                                 Если (AActor* Potential = FindObject<AActor>(Level, *ActorSourceName.ToString()))
1118                                   Если (Potential->CopyPasteId == CopyPasteId)
1120                                     Записывает в Found значение Potential
1121                                     Выходит из ближайшего цикла или switch — break;
1128                         Иначе
1128                           Если (ActorSourceName != NAME_None)
1131                             Записывает в Found значение FindObject<AActor>(World->GetCurrentLevel(), *ActorSourceName.ToString())
1135                         Если (tmpNewGroup)
1137                           Объявляет — AGroupActor* NewActorGroup = *tmpNewGroup;
1140                           Вызывает NewActorGroup->Add(*NewActor)
1142                         Иначе
1142                           Если (bGrouped)
1145                             Объявляет — AGroupActor* SpawnedGroupActor = NewActor->GetWorld()->SpawnActor<AGroupActor>();
1146                             Вызывает SpawnedGroupActor->SetFolderPath(*GroupFolder)
1147                             Вызывает SpawnedGroupActor->Add(*NewActor)
1150                             Вызывает NewGroups.Add( GroupName, SpawnedGroupActor)
1151                             Вызывает FActorLabelUtilities::SetActorLabelUnique(SpawnedGroupActor, GroupName)
1156                         Если (Found)
1158                           Объявляет — AGroupActor* FoundParent = AGroupActor::GetParentForActor(Found);
1159                           Если (FoundParent && (Found->IsA(AGroupActor::StaticClass()) || !FoundParent->IsLocked()) )
1161                             Вызывает FoundParent->Add(*NewActor)
1167                       Вызывает NewActorMap.Add( NewActor, *PropText )
1170                       Если ( ActorSourceName!=NAME_None )
1172                         Вызывает NewActorsFNames.Add( ActorSourceName, NewActor )
1173                         Если (Found)
1175                           Вызывает ExistingToNewMap.Add(Found, NewActor)
1177                         Если (!ExportedActorFullName.IsEmpty())
1179                           Вызывает ExistingToNewMap.Add(ExportedActorFullName, NewActor)
1184                       Если ( ActorParentName!=NAME_None )
1186                         Вызывает NewActorsAttachmentMap.Add( NewActor, FAttachmentDetail( ActorParentName, ActorParentSocket ) )
1193               Операция — ActorIndex++
1196           Иначе
1196             Если ( GetBEGIN(&Str,TEXT("SURFACE")) )
1198               Объявляет — UMaterialInterface* SrcMaterial = nullptr;
1199               Объявляет — FVector SrcBase, SrcTextureU, SrcTextureV, SrcNormal;
1200               Объявляет — uint32 SrcPolyFlags = PF_DefaultFlags;
1201               Объявляет — int32 SurfacePropertiesParsed = 0;
1203               Записывает в SrcBase значение FVector::ZeroVector
1204               Записывает в SrcTextureU значение FVector::ZeroVector
1205               Записывает в SrcTextureV значение FVector::ZeroVector
1206               Записывает в SrcNormal значение FVector::ZeroVector
1208               Объявляет — bool bJustParsedTextureName = false;
1209               Объявляет — bool bFoundSurfaceEnd = false;
1210               Объявляет — bool bParsedLineSuccessfully = false;
1212               Тело цикла — do
1214                 Если ( GetEND( &Buffer, TEXT("SURFACE") ) )
1216                   Записывает в bFoundSurfaceEnd значение true
1217                   Записывает в bParsedLineSuccessfully значение true
1219                 Иначе
1219                   Если ( FParse::Command(&Buffer,TEXT("TEXTURE")) )
1221                     Операция — Buffer++
1223                     Объявляет — FString TextureName;
1224                     Записывает в bParsedLineSuccessfully значение FParse::Line(&Buffer, TextureName, true)
1225                     Если ( TextureName != TEXT("None") )
1227                       Записывает в SrcMaterial значение Cast<UMaterialInterface>(StaticLoadObject( UMaterialInterface::StaticClass(), nullptr, *TextureName, nullptr, LOAD_NoWarn, nullptr ))
1229                     Записывает в bJustParsedTextureName значение true
1230                     Операция — SurfacePropertiesParsed++
1232                   Иначе
1232                     Если ( FParse::Command(&Buffer,TEXT("BASE")) )
1234                       Вызывает GetFVECTOR( Buffer, SrcBase )
1235                       Операция — SurfacePropertiesParsed++
1237                     Иначе
1237                       Если ( FParse::Command(&Buffer,TEXT("TEXTUREU")) )
1239                         Вызывает GetFVECTOR( Buffer, SrcTextureU )
1240                         Операция — SurfacePropertiesParsed++
1242                       Иначе
1242                         Если ( FParse::Command(&Buffer,TEXT("TEXTUREV")) )
1244                           Вызывает GetFVECTOR( Buffer, SrcTextureV )
1245                           Операция — SurfacePropertiesParsed++
1247                         Иначе
1247                           Если ( FParse::Command(&Buffer,TEXT("NORMAL")) )
1249                             Вызывает GetFVECTOR( Buffer, SrcNormal )
1250                             Операция — SurfacePropertiesParsed++
1252                           Иначе
1252                             Если ( FParse::Command(&Buffer,TEXT("POLYFLAGS")) )
1254                               Вызывает FParse::Value( Buffer, TEXT("="), SrcPolyFlags )
1255                               Операция — SurfacePropertiesParsed++
1262                 Если ( !bJustParsedTextureName && !bFoundSurfaceEnd )
1264                   Объявляет — FString DummyLine;
1265                   Записывает в bParsedLineSuccessfully значение FParse::Line( &Buffer, DummyLine )
1269                 Записывает в bJustParsedTextureName значение false
1212               Условие продолжения — ( !bFoundSurfaceEnd && bParsedLineSuccessfully )
1275               Если ( SurfacePropertiesParsed == 6 )
1277                 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "PasteTextureToSurface", "Paste Texture to Surface") );
1279                 Цикл — for( int32 j = 0; j < World->GetNumLevels(); ++j )
1281                   Объявляет — ULevel* CurrentLevel = World->GetLevel(j);
1282                   Цикл — for( int32 i = 0 ; i < CurrentLevel->Model->Surfs.Num() ; i++ )
1284                     Объявляет — FBspSurf* DstSurf = &CurrentLevel->Model->Surfs[i];
1286                     Если ( DstSurf->PolyFlags & PF_Selected )
1288                       Вызывает CurrentLevel->Model->ModifySurf( i, 1 )
1290                       Объявляет — const FVector DstNormal = (FVector)CurrentLevel->Model->Vectors[ DstSurf->vNormal ];
1293                       Объявляет — const FRotator SrcRot = SrcNormal.Rotation();
1294                       Объявляет — const FRotator DstRot = DstNormal.Rotation();
1295                       Объявляет — const FRotationMatrix RotMatrix( DstRot - SrcRot );
1297                       Объявляет — FVector NewBase = RotMatrix.TransformPosition( SrcBase );
1298                       Объявляет — FVector NewTextureU = RotMatrix.TransformVector( SrcTextureU );
1299                       Объявляет — FVector NewTextureV = RotMatrix.TransformVector( SrcTextureV );
1301                       Записывает в DstSurf->Material значение SrcMaterial
1302                       Записывает в DstSurf->pBase значение FBSPOps::bspAddPoint( CurrentLevel->Model, &NewBase, 1 )
1303                       Записывает в DstSurf->vTextureU значение FBSPOps::bspAddVector( CurrentLevel->Model, &NewTextureU, 0 )
1304                       Записывает в DstSurf->vTextureV значение FBSPOps::bspAddVector( CurrentLevel->Model, &NewTextureV, 0 )
1305                       Записывает в DstSurf->PolyFlags значение SrcPolyFlags
1307                       Обновляет DstSurf->PolyFlags операцией &= с ~PF_Selected
1309                       Вызывает CurrentLevel->MarkPackageDirty()
1311                       Объявляет — const bool bUpdateTexCoords = true;
1312                       Объявляет — const bool bOnlyRefreshSurfaceMaterials = false;
1313                       Если (GWorld == World)
1315                         Вызывает GEditor->polyUpdateBrush(CurrentLevel->Model, i, bUpdateTexCoords, bOnlyRefreshSurfaceMaterials)
1322             Иначе
1322               Если (GetBEGIN(&Str,TEXT("MAPPACKAGE")))
1325                 Цикл с условием — while ((GetEND(&Buffer, TEXT("MAPPACKAGE") )==0) && FParse::Line(&Buffer, StrLine))
1327                   Обновляет MapPackageText операцией += с *StrLine
1328                   Обновляет MapPackageText операцией += с TEXT("\r\n")
1335 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
1337 Если (GIsImportingT3D && (MapPackageText.Len() > 0))
1339   Объявляет — UPackageFactory* PackageFactory = NewObject<UPackageFactory>();
1340   Вызывает check(PackageFactory)
1342   Объявляет — FName NewPackageName(*(RootMapPackage->GetName()));
1344   Объявляет — const TCHAR* MapPkg_BufferStart = *MapPackageText;
1345   Объявляет — const TCHAR* MapPkg_BufferEnd = MapPkg_BufferStart + MapPackageText.Len();
1346   Вызывает PackageFactory->FactoryCreateText(UPackage::StaticClass(), nullptr, NewPackageName, RF_NoFlags, 0, TEXT("T3D"), MapPkg_BufferStart, MapPkg_BufferEnd, Warn)
1350 Объявляет — bool bIsMoveToStreamingLevel =(FCString::Stricmp(Type, TEXT("move")) == 0);
1352 Объявляет — FScopedSlowTask SlowTask(NewActorMap.Num(), LOCTEXT("Importing Actors", "Importing Actors"));
1353 Вызывает SlowTask.MakeDialogDelayed(1.f)
1355 Перебор — for (auto& ActorMapElement : NewActorMap)
1357   Объявляет — AActor* Actor = ActorMapElement.Key;
1360   Объявляет — bool bActorChanged = false;
1361   Объявляет — const FString& PropText = ActorMapElement.Value;
1362   Если ( Actor->ShouldImport(FStringView(PropText), bIsMoveToStreamingLevel) )
1364     Объявляет — const FName OldPath = Actor->GetFolderPath();
1366     Вызывает Actor->PreEditChange(nullptr)
1370     Объявляет — TMap<FSoftObjectPath, UObject*> CopyExistingToNewMap(ExistingToNewMap);
1371     Вызывает ImportObjectProperties( (uint8*)Actor, *PropText, Actor->GetClass(), Actor, Actor, Warn, 0, INDEX_NONE, NULL, &CopyExistingToNewMap)
1372     Записывает в bActorChanged значение true
1377     Если (!OldPath.IsNone())
1379       Вызывает Actor->SetFolderPath(OldPath)
1382     Если (GWorld == World)
1384       Вызывает GEditor->SelectActor( Actor, true, false, true )
1387   Иначе
1389     Вызывает Actor->Destroy()
1390     Переходит к следующей итерации — continue;
1396   Объявляет — ABrush* Brush = Cast<ABrush>(Actor);
1397   Если ( bActorChanged && Brush && Brush->Brush )
1399     Объявляет — const bool bIsStaticBrush = Brush->IsStaticBrush();
1400     Если ( !bIsStaticBrush )
1402       Вызывает FBSPOps::RebuildBrush( Brush->Brush )
1405     Вызывает FBSPOps::bspValidateBrush(Brush->Brush, true, false)
1409   Если ( Brush && bActorChanged )
1411     Если ( Brush->GetBrushComponent() )
1413       Записывает в Brush->GetBrushComponent()->Brush значение Brush->Brush
1417       Если ( Brush->IsStaticBrush() && Brush->BrushType==Brush_Default )
1419         Объявляет — bool bIsDefaultBrush = false;
1422         Цикл — for( int32 LevelIndex=0; LevelIndex<World->GetNumLevels(); LevelIndex++ )
1424           Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
1425           Если (Level->GetDefaultBrush() == Brush)
1427             Записывает в bIsDefaultBrush значение true
1428             Выходит из ближайшего цикла или switch — break;
1433         Если ( !bIsDefaultBrush )
1435           Вызывает World->DestroyActor( Brush )
1438           Переходит к следующей итерации — continue;
1445   Если ( bActorChanged )
1448     Вызывает Actor->PostEditImport()
1451     Вызывает Actor->PostEditChange()
1453   Вызывает SlowTask.EnterProgressFrame()
1458 Цикл — for( auto It = NewActorMap.CreateIterator(); It; ++It )
1460   Объявляет — AActor* const Actor = It.Key();
1463   Объявляет — FAttachmentDetail* ActorAttachmentDetail = NewActorsAttachmentMap.Find( Actor );
1464   Если ( ActorAttachmentDetail != nullptr )
1466     Объявляет — AActor* ActorParent = nullptr;
1468     Объявляет — AActor** NewActorParent = NewActorsFNames.Find( ActorAttachmentDetail->ParentName );
1469     Если ( NewActorParent != nullptr )
1471       Записывает в ActorParent значение *NewActorParent
1474     Если ( ActorParent == nullptr )
1476       Записывает в ActorParent значение FindObject<AActor>( World->GetCurrentLevel(), *ActorAttachmentDetail->ParentName.ToString() )
1479     Если ( GWorld == World && ActorParent != nullptr )
1482       Объявляет — const bool bParentWasSelected = ActorParent->IsSelected();
1483       Если (bParentWasSelected)
1485         Вызывает GEditor->SelectActor(ActorParent, false, false, true)
1488       Вызывает GEditor->ParentActors( ActorParent, Actor, ActorAttachmentDetail->SocketName )
1490       Если (bParentWasSelected)
1492         Вызывает GEditor->SelectActor(ActorParent, true, false, true)
1499 Цикл — for(TMap< FString, AGroupActor* >::TIterator It(NewGroups); It; ++It)
1501   Вызывает It.Value()->CenterGroupLocation()
1502   Вызывает It.Value()->Lock()
1506 Если (GWorld == World)
1508   Записывает в GEditor->IsImportingT3D значение 0
1509   Записывает в GIsImportingT3D значение false
1511   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, World )
1514 Если (OutActors)
1516   Вызывает OutActors->SetNumUninitialized(NewActorMap.Num())
1518   Объявляет — int32 Index = 0;
1519   Перебор — for (const TPair<AActor*, FString>& Pair : NewActorMap)
1521     Записывает в (*OutActors)[Index++] значение Pair.Key
1525 Возвращает World
```

<a id="sym-1126974"></a>

## ULevelFactory::LevelFactoryCreateText::FAttachmentDetail::FAttachmentDetail

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 891 · function

```
ULevelFactory::LevelFactoryCreateText::FAttachmentDetail::FAttachmentDetail(const FName InParentName,const FName InSocketName)
```

AST · строки 891–891

```
891 Инициализирует — : ParentName(InParentName), SocketName(InSocketName)
891 Пустое тело функции.
```

<a id="sym-1126975"></a>

## UPackageFactory::UPackageFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 1531 · function

```
UPackageFactory::UPackageFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1531–1540

```
1532 Инициализирует — : Super(ObjectInitializer)
1534 Записывает в SupportedClass значение UPackage::StaticClass()
1535 Вызывает Formats.Add(TEXT("T3DPKG;Unreal Package"))
1537 Записывает в bCreateNew значение false
1538 Записывает в bText значение true
1539 Записывает в bEditorImport значение false
```

<a id="sym-1126976"></a>

## UPackageFactory::FactoryCreateText

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 1542 · function

```
UObject * UPackageFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 1542–1710

```
1544 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, Type)
1546 Объявляет — bool bSavedImportingT3D = GIsImportingT3D;
1548 Записывает в GEditor->IsImportingT3D значение true
1549 Записывает в GIsImportingT3D значение true
1551 Если (InParent != nullptr)
1553   Возвращает nullptr
1556 Объявляет — TMap<FString, UPackage*> MapPackages;
1557 Объявляет — bool bImportingMapPackage = false;
1559 Объявляет — UPackage* TopLevelPackage = nullptr;
1560 Объявляет — UPackage* RootMapPackage = nullptr;
1561 Объявляет — UWorld* World = GWorld;
1562 Если (World)
1564   Записывает в RootMapPackage значение World->GetOutermost()
1567 Если (RootMapPackage)
1569   Если (RootMapPackage->GetName() == Name.ToString())
1572     Вызывает MapPackages.Add(RootMapPackage->GetName(), RootMapPackage)
1573     Записывает в TopLevelPackage значение RootMapPackage
1574     Записывает в bImportingMapPackage значение true
1579 Вызывает GEditor->SelectNone( false, false )
1582 Записывает в GEditor->IsImportingT3D значение FCString::Stricmp(Type,TEXT("paste")) != 0
1583 Записывает в GIsImportingT3D значение GEditor->IsImportingT3D
1586 Объявляет — TMap<UObject*,FString> NewPackageObjectMap;
1588 Объявляет — FString StrLine;
1589 Цикл с условием — while( FParse::Line(&Buffer,StrLine) )
1591   Объявляет — const TCHAR* Str = *StrLine;
1593   Если (GetBEGIN(&Str, TEXT("TOPLEVELPACKAGE")) && !bImportingMapPackage)
1596     Объявляет — UClass* TempClass;
1597     Если ( ParseObject<UClass>( Str, TEXT("CLASS="), TempClass, nullptr ) )
1600       Объявляет — FName PackageName(NAME_None);
1601       Вызывает FParse::Value( Str, TEXT("NAME="), PackageName )
1603       Если (FindObject<UPackage>(nullptr, *(PackageName.ToString())))
1605         Вызывает UE_LOGF(LogEditorFactories, Warning, "Package factory can only handle the map package or new packages!")
1606         Возвращает nullptr
1608       Записывает в TopLevelPackage значение CreatePackage( *(PackageName.ToString()))
1609       Вызывает TopLevelPackage->SetFlags(RF_Standalone|RF_Public)
1610       Вызывает MapPackages.Add(TopLevelPackage->GetName(), TopLevelPackage)
1613       Объявляет — FString ArchetypeName;
1614       Объявляет — AActor* Archetype = nullptr;
1615       Если (FParse::Value(Str, TEXT("Archetype="), ArchetypeName))
1620   Иначе
1620     Если (GetBEGIN(&Str,TEXT("PACKAGE")))
1622       Объявляет — FString ParentPackageName;
1623       Вызывает FParse::Value(Str, TEXT("PARENTPACKAGE="), ParentPackageName)
1624       Объявляет — UClass* PkgClass;
1625       Если (ParseObject<UClass>(Str, TEXT("CLASS="), PkgClass, nullptr))
1628         Объявляет — FName NewPackageName(NAME_None);
1629         Вызывает FParse::Value(Str, TEXT("NAME="), NewPackageName)
1632         Объявляет — FString ArchetypeName;
1633         Объявляет — UPackage* Archetype = nullptr;
1634         Если (FParse::Value(Str, TEXT("Archetype="), ArchetypeName))
1637           Объявляет — FString ObjectClass;
1638           Объявляет — FString ObjectPath;
1639           Если ( FPackageName::ParseExportTextPath(ArchetypeName, &ObjectClass, &ObjectPath) )
1642             Объявляет — UClass* ArchetypeClass = UClass::TryFindTypeSlow<UClass>(ObjectClass, EFindFirstObjectOptions::EnsureIfAmbiguous);
1643             Если (ArchetypeClass)
1645               Если (ArchetypeClass->IsChildOf(UPackage::StaticClass()))
1648                 Записывает в Archetype значение Cast<UPackage>(StaticFindObject(ArchetypeClass, nullptr, *ObjectPath))
1650               Иначе
1652                 Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Invalid archetype specified in subobject definition '%s': %s is not a child of Package"), Str, *ObjectClass)
1658           Объявляет — UPackage* ParentPkg = nullptr;
1659           Объявляет — UPackage** ppParentPkg = MapPackages.Find(ParentPackageName);
1660           Если (ppParentPkg)
1662             Записывает в ParentPkg значение *ppParentPkg
1664           Вызывает check(ParentPkg)
1666           Объявляет — auto NewPackage = NewObject<UPackage>(ParentPkg, NewPackageName, RF_NoFlags, Archetype);
1667           Вызывает check(NewPackage)
1668           Вызывает NewPackage->SetFlags(RF_Standalone|RF_Public)
1669           Вызывает MapPackages.Add(NewPackageName.ToString(), NewPackage)
1675 Цикл — for (FThreadSafeObjectIterator ObjIt; ObjIt; ++ObjIt)
1677   Объявляет — UObject* LoadObject = *ObjIt;
1679   Если (LoadObject)
1681     Объявляет — bool bModifiedObject = false;
1683     Объявляет — FString* PropText = NewPackageObjectMap.Find(LoadObject);
1684     Если (PropText)
1686       Вызывает LoadObject->PreEditChange(nullptr)
1687       Вызывает ImportObjectProperties((uint8*)LoadObject, **PropText, LoadObject->GetClass(), LoadObject, LoadObject, Warn, 0 )
1688       Записывает в bModifiedObject значение true
1691     Если (bModifiedObject)
1694       Вызывает LoadObject->PostEditImport()
1696       Вызывает LoadObject->PostEditChange()
1697       Вызывает LoadObject->SetFlags(RF_Standalone | RF_Public)
1698       Вызывает LoadObject->MarkPackageDirty()
1704 Записывает в GEditor->IsImportingT3D значение bSavedImportingT3D
1705 Записывает в GIsImportingT3D значение bSavedImportingT3D
1707 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, TopLevelPackage )
1709 Возвращает TopLevelPackage
```

<a id="sym-1126977"></a>

## UPolysFactory::UPolysFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 1716 · function

```
UPolysFactory::UPolysFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1716–1724

```
1717 Инициализирует — : Super(ObjectInitializer)
1720 Записывает в SupportedClass значение UPolys::StaticClass()
1721 Вызывает Formats.Add(TEXT("t3d;Unreal brush text"))
1722 Записывает в bCreateNew значение false
1723 Записывает в bText значение true
```

<a id="sym-1126978"></a>

## UPolysFactory::FactoryCreateText

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 1726 · function

```
UObject * UPolysFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 1726–1995

```
1739 Объявляет — FVector3f PointPool[4096] = {};
1740 Объявляет — int32 NumPoints = 0;
1742 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, Type)
1745 Объявляет — UPolys* Polys = Context ? CastChecked<UPolys>(Context) : NewObject<UPolys>(InParent, Name, Flags);
1748 Вызывает GetBEGIN( &Buffer, TEXT("POLYLIST") )
1751 Объявляет — int32 First=1, GotBase=0;
1752 Объявляет — FString StrLine, ExtraLine;
1753 Объявляет — FPoly Poly;
1754 Цикл с условием — while( FParse::Line( &Buffer, StrLine ) )
1756   Объявляет — const TCHAR* Str = *StrLine;
1757   Если ( GetEND(&Str,TEXT("POLYLIST")) )
1760     Выходит из ближайшего цикла или switch — break;
1767   Иначе
1767     Если ( FCString::Strstr(Str,TEXT("ENTITIES")) && First )
1769       Вызывает UE_LOGF(LogEditorFactories, Log, "Reading Autocad DXF file")
1770       Объявляет — int32 Started=0, IsFace=0;
1771       Объявляет — FPoly NewPoly;
1771       Вызывает NewPoly.Init()
1772       Записывает в NumPoints значение 0
1774       Цикл с условием — while ( FParse::Line( &Buffer, StrLine, 1 ) && FParse::Line( &Buffer, ExtraLine, 1 ) )
1779         Записывает в Str значение *ExtraLine
1780         Объявляет — int32 Code = FCString::Atoi(*StrLine);
1781         Если ( Code==0 )
1784           Если ( Started )
1786             Если ( NewPoly.Vertices.Num() == 0 )
1789               Операция — NumPoints++
1791             Иначе
1791               Если ( NewPoly.Vertices.Num()>=3 )
1794                 Если ( IsFace )
1794                   Вызывает NewPoly.Reverse()
1795                 Записывает в NewPoly.Base значение NewPoly.Vertices[0]
1796                 Вызывает NewPoly.Finalize(nullptr,0)
1797                 Операция — new(Polys->Element)FPoly( NewPoly )
1799               Иначе
1802                 Вызывает Warn->Logf( TEXT("DXF: Bad vertex count %i"), NewPoly.Vertices.Num() )
1806             Вызывает NewPoly.Init()
1808           Записывает в Started значение 0
1810           Если ( FParse::Command(&Str,TEXT("VERTEX")) )
1813             Записывает в PointPool[NumPoints] значение FVector3f::ZeroVector
1814             Записывает в Started значение 1
1815             Записывает в IsFace значение 0
1817           Иначе
1817             Если ( FParse::Command(&Str,TEXT("3DFACE")) )
1820               Записывает в Started значение 1
1821               Записывает в IsFace значение 1
1823             Иначе
1823               Если ( FParse::Command(&Str,TEXT("SEQEND")) )
1826                 Записывает в NumPoints значение 0
1828               Иначе
1828                 Если ( FParse::Command(&Str,TEXT("EOF")) )
1831                   Выходит из ближайшего цикла или switch — break;
1834         Иначе
1834           Если ( Started )
1841             Если ( Code>=10 && Code<=19 )
1844               Объявляет — int32 VertexIndex = Code-10;
1845               Если ( IsFace && VertexIndex >= NewPoly.Vertices.Num() )
1847                 Вызывает NewPoly.Vertices.AddZeroed(VertexIndex - NewPoly.Vertices.Num() + 1)
1849               Записывает в NewPoly.Vertices[VertexIndex].X значение PointPool[NumPoints].X = FCString::Atof(*ExtraLine)
1851             Иначе
1851               Если ( Code>=20 && Code<=29 )
1854                 Объявляет — int32 VertexIndex = Code-20;
1855                 Записывает в NewPoly.Vertices[VertexIndex].Y значение PointPool[NumPoints].Y = FCString::Atof(*ExtraLine)
1857               Иначе
1857                 Если ( Code>=30 && Code<=39 )
1860                   Объявляет — int32 VertexIndex = Code-30;
1861                   Записывает в NewPoly.Vertices[VertexIndex].Z значение PointPool[NumPoints].Z = FCString::Atof(*ExtraLine)
1863                 Иначе
1863                   Если ( Code>=71 && Code<=79 && (Code-71)==NewPoly.Vertices.Num() )
1865                     Объявляет — int32 iPoint = FMath::Abs(FCString::Atoi(*ExtraLine));
1866                     Если (iPoint > 0 && iPoint <= NumPoints)
1868                       Вызывает NewPoly.Vertices.Emplace(PointPool[iPoint - 1])
1870                     Иначе
1870                       Вызывает UE_LOGF(LogEditorFactories, Warning, "DXF: Invalid point index %i/%i", iPoint, NumPoints )
1880     Иначе
1880       Если ( FCString::Strstr(Str,TEXT("Tri-mesh,")) && First )
1882         Вызывает UE_LOGF(LogEditorFactories, Log, "Reading 3D Studio ASC file" )
1883         Записывает в NumPoints значение 0
1885         Операция — AscReloop: int32 TempNumPolys=0, TempVerts=0;
1887         Цикл с условием — while( FParse::Line( &Buffer, StrLine ) )
1889           Записывает в Str значение *StrLine
1891           Объявляет — FString VertText = FString::Printf( TEXT("Vertex %i:"), NumPoints );
1892           Объявляет — FString FaceText = FString::Printf( TEXT("Face %i:"), TempNumPolys );
1893           Если ( FCString::Strstr(Str,*VertText) )
1895             Записывает в PointPool[NumPoints].X значение FCString::Atof(FCString::Strstr(Str,TEXT("X:"))+2)
1896             Записывает в PointPool[NumPoints].Y значение FCString::Atof(FCString::Strstr(Str,TEXT("Y:"))+2)
1897             Записывает в PointPool[NumPoints].Z значение FCString::Atof(FCString::Strstr(Str,TEXT("Z:"))+2)
1898             Операция — NumPoints++
1899             Операция — TempVerts++
1901           Иначе
1901             Если ( FCString::Strstr(Str,*FaceText) )
1903               Вызывает Poly.Init()
1904               Операция — new(Poly.Vertices)FVector3f(PointPool[FCString::Atoi(FCString::Strstr(Str,TEXT("A:"))+2)])
1905               Операция — new(Poly.Vertices)FVector3f(PointPool[FCString::Atoi(FCString::Strstr(Str,TEXT("B:"))+2)])
1906               Операция — new(Poly.Vertices)FVector3f(PointPool[FCString::Atoi(FCString::Strstr(Str,TEXT("C:"))+2)])
1907               Записывает в Poly.Base значение Poly.Vertices[0]
1908               Вызывает Poly.Finalize(nullptr,0)
1909               Операция — new(Polys->Element)FPoly(Poly)
1910               Операция — TempNumPolys++
1912             Иначе
1912               Если ( FCString::Strstr(Str,TEXT("Tri-mesh,")) )
1913                 Переходит к метке — goto AscReloop;
1915         Вызывает UE_LOGF(LogEditorFactories, Log, "Imported %i vertices, %i faces", TempVerts, Polys->Element.Num() )
1922       Иначе
1922         Если ( GetBEGIN(&Str,TEXT("POLYGON")) )
1925           Вызывает Poly.Init()
1926           Вызывает FParse::Value( Str, TEXT("LINK="), Poly.iLink )
1927           Вызывает FParse::Value( Str, TEXT("ITEM="), Poly.ItemName )
1928           Вызывает FParse::Value( Str, TEXT("FLAGS="), Poly.PolyFlags )
1929           Вызывает FParse::Value( Str, TEXT("LightMapScale="), Poly.LightMapScale )
1930           Обновляет Poly.PolyFlags операцией &= с ~PF_NoImport
1932           Объявляет — FString TextureName;
1934           Если (FParse::Value( Str, TEXT("TEXTURE="), TextureName ))
1936             Записывает в Poly.Material значение FindFirstObject<UMaterialInterface>( *TextureName, EFindFirstObjectOptions::EnsureIfAmbiguous )
1945         Иначе
1945           Если ( FParse::Command(&Str,TEXT("PAN")) )
1947             Объявляет — int32 PanU = 0, PanV = 0;
1950             Вызывает FParse::Value( Str, TEXT("U="), PanU )
1951             Вызывает FParse::Value( Str, TEXT("V="), PanV )
1953             Обновляет Poly.Base операцией += с Poly.TextureU * PanU
1954             Обновляет Poly.Base операцией += с Poly.TextureV * PanV
1956           Иначе
1956             Если ( FParse::Command(&Str,TEXT("ORIGIN")) )
1958               Записывает в GotBase значение 1
1959               Объявляет — FVector Base;
1960               Вызывает GetFVECTOR( Str, Base )
1961               Записывает в Poly.Base значение (FVector3f)Base
1963             Иначе
1963               Если ( FParse::Command(&Str,TEXT("VERTEX")) )
1965                 Объявляет — FVector TempVertex;
1966                 Вызывает GetFVECTOR( Str, TempVertex )
1967                 Операция — new(Poly.Vertices) FVector3f(TempVertex)
1969               Иначе
1969                 Если ( FParse::Command(&Str,TEXT("TEXTUREU")) )
1971                   Объявляет — FVector TextureU;
1972                   Вызывает GetFVECTOR( Str, TextureU )
1973                   Записывает в Poly.TextureU значение (FVector3f)TextureU
1975                 Иначе
1975                   Если ( FParse::Command(&Str,TEXT("TEXTUREV")) )
1977                     Объявляет — FVector TextureV;
1978                     Вызывает GetFVECTOR(Str, TextureV)
1979                     Записывает в Poly.TextureV значение (FVector3f)TextureV
1981                   Иначе
1981                     Если ( GetEND(&Str,TEXT("POLYGON")) )
1983                       Если ( !GotBase )
1984                         Записывает в Poly.Base значение Poly.Vertices[0]
1985                       Если ( Poly.Finalize(nullptr,1)==0 )
1986                         Операция — new(Polys->Element)FPoly(Poly)
1987                       Записывает в GotBase значение 0
1991 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Polys )
1994 Возвращает Polys
```

<a id="sym-1126979"></a>

## UModelFactory::UModelFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2000 · function

```
UModelFactory::UModelFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2000–2007

```
2001 Инициализирует — : Super(ObjectInitializer)
2003 Записывает в SupportedClass значение UModel::StaticClass()
2004 Вызывает Formats.Add(TEXT("t3d;Unreal model text"))
2005 Записывает в bCreateNew значение false
2006 Записывает в bText значение true
```

<a id="sym-1126980"></a>

## UModelFactory::FactoryCreateText

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2009 · function

```
UObject * UModelFactory::FactoryCreateText(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 2009–2081

```
2022 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, Type)
2024 Объявляет — ABrush* TempOwner = (ABrush*)Context;
2025 Объявляет — UModel* Model = NewObject<UModel>(InParent, Name, Flags);
2026 Вызывает Model->Initialize(TempOwner, true)
2028 Объявляет — const TCHAR* StrPtr;
2029 Объявляет — FString StrLine;
2030 Если ( TempOwner )
2032   Вызывает TempOwner->InitPosRotScale()
2033   Вызывает GEditor->GetSelectedActors()->Deselect( TempOwner )
2035 Цикл с условием — while( FParse::Line( &Buffer, StrLine ) )
2037   Записывает в StrPtr значение *StrLine
2038   Если ( GetEND(&StrPtr,TEXT("BRUSH")) )
2040     Выходит из ближайшего цикла или switch — break;
2042   Иначе
2042     Если ( GetBEGIN (&StrPtr,TEXT("POLYLIST")) )
2044       Объявляет — UPolysFactory* PolysFactory = NewObject<UPolysFactory>();
2045       Записывает в Model->Polys значение (UPolys*)PolysFactory->FactoryCreateText(UPolys::StaticClass(),Model,NAME_None,RF_Transactional,nullptr,Type,Buffer,BufferEnd,Warn)
2046       Вызывает check(Model->Polys)
2048   Если ( TempOwner )
2050     Если (FParse::Command(&StrPtr,TEXT("PREPIVOT" )))
2052       Объявляет — FVector TempPrePivot(0.f);
2053       Вызывает GetFVECTOR (StrPtr,TempPrePivot)
2054       Вызывает TempOwner->SetPivotOffset(TempPrePivot)
2056     Иначе
2056       Если (FParse::Command(&StrPtr,TEXT("LOCATION" )))
2058         Объявляет — FVector NewLocation(0.f);
2059         Вызывает GetFVECTOR (StrPtr,NewLocation)
2060         Вызывает TempOwner->SetActorLocation(NewLocation, false)
2062       Иначе
2062         Если (FParse::Command(&StrPtr,TEXT("ROTATION" )))
2064           Объявляет — FRotator NewRotation;
2065           Вызывает GetFROTATOR (StrPtr,NewRotation,1)
2066           Вызывает TempOwner->SetActorRotation(NewRotation)
2068     Если ( FParse::Command(&StrPtr,TEXT("SETTINGS")) )
2070       Объявляет — uint8 BrushType = (uint8)TempOwner->BrushType;
2071       Вызывает FParse::Value( StrPtr, TEXT("BRUSHTYPE="), BrushType)
2072       Записывает в TempOwner->BrushType значение EBrushType(BrushType)
2073       Вызывает FParse::Value( StrPtr, TEXT("POLYFLAGS="), TempOwner->PolyFlags )
2078 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Model )
2080 Возвращает Model
```

<a id="sym-1126981"></a>

## UParticleSystemFactoryNew::UParticleSystemFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2086 · function

```
UParticleSystemFactoryNew::UParticleSystemFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2086–2093

```
2087 Инициализирует — : Super(ObjectInitializer)
2090 Записывает в SupportedClass значение UParticleSystem::StaticClass()
2091 Записывает в bCreateNew значение true
2092 Записывает в bEditAfterNew значение true
```

<a id="sym-1126982"></a>

## UParticleSystemFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2095 · function

```
UObject * UParticleSystemFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 2095–2098

```
2097 Возвращает NewObject<UObject>(InParent, Class, Name, Flags)
```

<a id="sym-1126983"></a>

## USubUVAnimationFactory::USubUVAnimationFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2100 · function

```
USubUVAnimationFactory::USubUVAnimationFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2100–2106

```
2101 Инициализирует — : Super(ObjectInitializer)
2103 Записывает в bCreateNew значение true
2104 Записывает в bEditAfterNew значение true
2105 Записывает в SupportedClass значение USubUVAnimation::StaticClass()
```

<a id="sym-1126984"></a>

## USubUVAnimationFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2108 · function

```
UObject * USubUVAnimationFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 2108–2120

```
2110 Объявляет — USubUVAnimation* NewAsset = NewObject<USubUVAnimation>(InParent, Class, Name, Flags | RF_Transactional);
2112 Если ( InitialTexture != nullptr )
2115   Записывает в NewAsset->SubUVTexture значение InitialTexture
2116   Вызывает NewAsset->PostEditChange()
2119 Возвращает NewAsset
```

<a id="sym-1126985"></a>

## USubUVAnimationFactory::GetMenuCategories

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2122 · function

```
uint32 USubUVAnimationFactory::GetMenuCategories() const
```

AST · строки 2122–2125

```
2124 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-1126986"></a>

## UPhysicalMaterialFactoryNew::UPhysicalMaterialFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2130 · function

```
UPhysicalMaterialFactoryNew::UPhysicalMaterialFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2130–2137

```
2131 Инициализирует — : Super(ObjectInitializer)
2134 Записывает в SupportedClass значение UPhysicalMaterial::StaticClass()
2135 Записывает в bCreateNew значение true
2136 Записывает в bEditAfterNew значение true
```

<a id="sym-1126987"></a>

## UPhysicalMaterialFactoryNew::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2139 · function

```
bool UPhysicalMaterialFactoryNew::ConfigureProperties()
```

AST · строки 2139–2167

```
2142 Записывает в PhysicalMaterialClass значение nullptr
2145 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
2148 Объявляет — FClassViewerInitializationOptions Options;
2149 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
2151 Объявляет — TSharedPtr<FAssetClassParentFilter> Filter = MakeShareable(new FAssetClassParentFilter);
2152 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
2154 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
2155 Вызывает Filter->AllowedChildrenOfClasses.Add(UPhysicalMaterial::StaticClass())
2157 Объявляет — const FText TitleText = LOCTEXT("CreatePhysicalMaterial", "Pick Physical Material Class");
2158 Объявляет — UClass* ChosenClass = nullptr;
2159 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UPhysicalMaterial::StaticClass());
2161 Если (bPressedOk)
2163   Записывает в PhysicalMaterialClass значение ChosenClass
2166 Возвращает bPressedOk
```

<a id="sym-1126988"></a>

## UPhysicalMaterialFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2168 · function

```
UObject * UPhysicalMaterialFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 2168–2182

```
2170 Объявляет — EObjectFlags MaterialFlags = PhysicalMaterialClass.Get() ? Flags | RF_Transactional : Flags;
2171 Объявляет — UClass* ClassToUse = PhysicalMaterialClass.Get() ? PhysicalMaterialClass.Get() : Class;
2173 Вызывает check(ClassToUse->IsChildOf(UPhysicalMaterial::StaticClass()))
2175 Объявляет — UPhysicalMaterial* NewMaterial = NewObject<UPhysicalMaterial>(InParent, ClassToUse, Name, MaterialFlags);
2177 Записывает в NewMaterial->DebugColor значение FLinearColor::MakeRandomSeededColor(GetTypeHash(NewMaterial->GetPathName()))
2180 Вызывает NewMaterial->GetPhysicsMaterial()
2181 Возвращает NewMaterial
```

<a id="sym-1126989"></a>

## UPhysicalMaterialMaskFactory::UPhysicalMaterialMaskFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2187 · function

```
UPhysicalMaterialMaskFactory::UPhysicalMaterialMaskFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2187–2199

```
2188 Инициализирует — : Super(ObjectInitializer)
2190 Записывает в SupportedClass значение UPhysicalMaterialMask::StaticClass()
2192 Записывает в bCreateNew значение true
2193 Записывает в bText значение false
2194 Записывает в bEditAfterNew значение false
2195 Записывает в bEditorImport значение true
2198 Записывает в ImportPriority значение DefaultImportPriority - 1
```

<a id="sym-1126990"></a>

## UPhysicalMaterialMaskFactory::ConfigureProperties

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2201 · function

```
bool UPhysicalMaterialMaskFactory::ConfigureProperties()
```

AST · строки 2201–2229

```
2204 Записывает в PhysicalMaterialMaskClass значение nullptr
2207 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
2210 Объявляет — FClassViewerInitializationOptions Options;
2211 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
2213 Объявляет — TSharedPtr<FAssetClassParentFilter> Filter = MakeShareable(new FAssetClassParentFilter);
2214 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
2216 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
2217 Вызывает Filter->AllowedChildrenOfClasses.Add(UPhysicalMaterialMask::StaticClass())
2219 Объявляет — const FText TitleText = LOCTEXT("CreatePhysicalMaterialMask", "Pick Physical Material Mask Class");
2220 Объявляет — UClass* ChosenClass = nullptr;
2221 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UPhysicalMaterialMask::StaticClass());
2223 Если (bPressedOk)
2225   Записывает в PhysicalMaterialMaskClass значение ChosenClass
2228 Возвращает bPressedOk
```

<a id="sym-1126991"></a>

## UPhysicalMaterialMaskFactory::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2230 · function

```
UObject * UPhysicalMaterialMaskFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 2230–2242

```
2232 Если (PhysicalMaterialMaskClass != nullptr)
2234   Возвращает NewObject<UPhysicalMaterialMask>(InParent, PhysicalMaterialMaskClass, Name, Flags | RF_Transactional)
2236 Иначе
2239   Вызывает check(Class->IsChildOf(UPhysicalMaterialMask::StaticClass()))
2240   Возвращает NewObject<UPhysicalMaterialMask>(InParent, Class, Name, Flags)
```

<a id="sym-1126992"></a>

## UPhysicalMaterialMaskFactory::CanReimport

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2244 · function

```
bool UPhysicalMaterialMaskFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 2244–2261

```
2246 Объявляет — UPhysicalMaterialMask* PhysMatMask = Cast<UPhysicalMaterialMask>(Obj);
2247 Если (PhysMatMask)
2249   Если (PhysMatMask->AssetImportData)
2251     Объявляет — FString FileExtension = FPaths::GetExtension(PhysMatMask->AssetImportData->GetFirstFilename());
2252     Если (FileExtension.Equals(TEXT("png"), ESearchCase::IgnoreCase) || FileExtension.Equals("jpg", ESearchCase::IgnoreCase))
2254       Вызывает OutFilenames.Add(PhysMatMask->AssetImportData->GetFirstFilename())
2258   Возвращает true
2260 Возвращает false
```

<a id="sym-1126993"></a>

## UPhysicalMaterialMaskFactory::SetReimportPaths

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2263 · function

```
void UPhysicalMaterialMaskFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 2263–2277

```
2265 Объявляет — UPhysicalMaterialMask* PhysMatMask = Cast<UPhysicalMaterialMask>(Obj);
2266 Если (PhysMatMask && ensure(NewReimportPaths.Num() == 1))
2268   Вызывает PhysMatMask->Modify()
2270   Если (!PhysMatMask->AssetImportData)
2272     Записывает в PhysMatMask->AssetImportData значение NewObject<UAssetImportData>(PhysMatMask, TEXT("AssetImportData"), RF_NoFlags)
2275   Вызывает PhysMatMask->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-1126994"></a>

## UPhysicalMaterialMaskFactory::Reimport

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2279 · function

```
EReimportResult::Type UPhysicalMaterialMaskFactory::Reimport(UObject * Obj)
```

AST · строки 2279–2289

```
2281 Если (!Obj || !Obj->IsA(UPhysicalMaterialMask::StaticClass()))
2283   Возвращает EReimportResult::Failed
2286 Объявляет — UPhysicalMaterialMask* PhysMatMask = Cast<UPhysicalMaterialMask>(Obj);
2288 Возвращает FPhysicalMaterialMaskImport::ReimportMaskTexture(PhysMatMask)
```

<a id="sym-1126995"></a>

## UPhysicalMaterialMaskFactory::GetPriority

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2291 · function

```
int32 UPhysicalMaterialMaskFactory::GetPriority() const
```

AST · строки 2291–2294

```
2293 Возвращает ImportPriority
```

<a id="sym-1126996"></a>

## UTextureRenderTargetFactoryNew::UTextureRenderTargetFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2300 · function

```
UTextureRenderTargetFactoryNew::UTextureRenderTargetFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2300–2311

```
2301 Инициализирует — : Super(ObjectInitializer)
2303 Записывает в SupportedClass значение UTextureRenderTarget2D::StaticClass()
2304 Записывает в bCreateNew значение true
2305 Записывает в bEditAfterNew значение true
2306 Записывает в bEditorImport значение false
2308 Записывает в Width значение 256
2309 Записывает в Height значение 256
2310 Записывает в Format значение 0
```

<a id="sym-1126997"></a>

## UTextureRenderTargetFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2314 · function

```
UObject * UTextureRenderTargetFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 2314–2321

```
2317 Объявляет — UTextureRenderTarget2D* Result = NewObject<UTextureRenderTarget2D>(InParent, Class, Name, Flags);
2319 Вызывает Result->InitAutoFormat( Width, Height )
2320 Возвращает ( Result )
```

<a id="sym-1126998"></a>

## UCanvasRenderTarget2DFactoryNew::UCanvasRenderTarget2DFactoryNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2327 · function

```
UCanvasRenderTarget2DFactoryNew::UCanvasRenderTarget2DFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2327–2338

```
2328 Инициализирует — : Super(ObjectInitializer)
2330 Записывает в SupportedClass значение UCanvasRenderTarget2D::StaticClass()
2331 Записывает в bCreateNew значение true
2332 Записывает в bEditAfterNew значение true
2333 Записывает в bEditorImport значение false
2335 Записывает в Width значение 256
2336 Записывает в Height значение 256
2337 Записывает в Format значение 0
```

<a id="sym-1126999"></a>

## UCanvasRenderTarget2DFactoryNew::FactoryCreateNew

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2341 · function

```
UObject * UCanvasRenderTarget2DFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 2341–2349

```
2344 Объявляет — UCanvasRenderTarget2D* Result = NewObject<UCanvasRenderTarget2D>(InParent, Class, Name, Flags);
2345 Вызывает check(Result)
2347 Вызывает Result->InitAutoFormat( Width, Height )
2348 Возвращает ( Result )
```

<a id="sym-1127000"></a>

## UCurveLinearColorAtlasFactory::UCurveLinearColorAtlasFactory

Source/Editor/UnrealEd/Private/Factories/EditorFactories.cpp, строка 2355 · function

```
UCurveLinearColorAtlasFactory::UCurveLinearColorAtlasFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2355–2364

```
2356 Инициализирует — : Super(ObjectInitializer)
2358 Записывает в SupportedClass значение UCurveLinearColorAtlas::StaticClass()
2359 Записывает в bCreateNew значение true
2360 Записывает в bEditAfterNew значение true
2361 Записывает в bEditorImport значение false
2363 Записывает в Width значение 64
```

